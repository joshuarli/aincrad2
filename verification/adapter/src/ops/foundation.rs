//! Foundation operations: the fixed-point, time, bounded-sequence and RNG helpers of
//! `a2_base` and the battle numeric policy, called and classified, never judged. The
//! expected answers live in `Aincrad/Oracle/Ops/Foundation.lean`.
//!
//! Not driven, because production offers no public pure entry point: the counter
//! allocation shapes (`+= 1` on private state of `World` and `Battle`) and
//! `encounters::tick_instant` / `horizon_tick` (private functions). Both are recorded
//! as gaps in `contracts/foundation.json`.

use a2_base::fixed::{
    ceil_div, ceil_div_u64, lerp, mul_div_wide_u64, mul_pm, Curve, Permille, Score, Signed,
};
use a2_base::rng::{splitmix64, stream, stream_key, Pcg32};
use a2_base::{FixedVec, SimInstant, SimTime};

use super::Op;
use crate::wire::{ErrorCode, Json, ResultClass};

// ---- argument specs -------------------------------------------------------------

#[derive(Clone, Copy)]
pub enum Kind {
    /// A decimal string within the inclusive bounds.
    Int(i128, i128),
    /// One of the listed words; the argument value is its index.
    Word(&'static [&'static str]),
}

type Spec = &'static [(&'static str, Kind)];

const I64: Kind = Kind::Int(i64::MIN as i128, i64::MAX as i128);
const U64: Kind = Kind::Int(0, u64::MAX as i128);
const I32: Kind = Kind::Int(i32::MIN as i128, i32::MAX as i128);
const U32: Kind = Kind::Int(0, u32::MAX as i128);
const U16: Kind = Kind::Int(0, u16::MAX as i128);
const I16: Kind = Kind::Int(i16::MIN as i128, i16::MAX as i128);

/// A decimal exactly as the wire writes one: `0` or `-?[1-9][0-9]*`.
fn parse_dec(s: &str, lo: i128, hi: i128) -> Result<i128, ErrorCode> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    let ok = match digits.as_bytes() {
        [b'0'] => s == "0",
        [first, rest @ ..] => (b'1'..=b'9').contains(first) && rest.iter().all(u8::is_ascii_digit),
        [] => false,
    };
    if !ok || digits.len() > 30 {
        return Err(ErrorCode::MalformedNumber);
    }
    let n: i128 = s.parse().map_err(|_| ErrorCode::MalformedNumber)?;
    if (lo..=hi).contains(&n) { Ok(n) } else { Err(ErrorCode::OutOfRange) }
}

fn keys_in_order(members: &[(String, Json)], spec: Spec) -> Result<(), ErrorCode> {
    let names: Vec<&str> = spec.iter().map(|(n, _)| *n).collect();
    crate::wire::keys_exact(members, &names)
}

fn decode_spec(spec: Spec, args: &Json) -> Result<Vec<i128>, ErrorCode> {
    let Json::Obj(members) = args else { return Err(ErrorCode::WrongType) };
    keys_in_order(members, spec)?;
    let mut out = Vec::new();
    for ((_, kind), (_, v)) in spec.iter().zip(members) {
        let Json::Str(s) = v else { return Err(ErrorCode::WrongType) };
        out.push(match kind {
            Kind::Int(lo, hi) => parse_dec(s, *lo, *hi)?,
            Kind::Word(words) => {
                words.iter().position(|w| w == s).ok_or(ErrorCode::OutOfRange)? as i128
            }
        });
    }
    Ok(out)
}

fn encode_spec(spec: Spec, vals: &[i128]) -> String {
    let body: Vec<String> = spec
        .iter()
        .zip(vals)
        .map(|((name, kind), v)| match kind {
            Kind::Int(..) => format!("\"{name}\":\"{v}\""),
            Kind::Word(words) => format!("\"{name}\":\"{}\"", words[*v as usize]),
        })
        .collect();
    format!("{{{}}}", body.join(","))
}

fn fields(pairs: &[(&str, String)]) -> ResultClass {
    ResultClass::Applied(Json::Obj(
        pairs.iter().map(|(k, v)| ((*k).to_string(), Json::Str(v.clone()))).collect(),
    ))
}

fn value(v: impl ToString) -> ResultClass {
    fields(&[("value", v.to_string())])
}

fn refused(c: &str) -> ResultClass {
    ResultClass::Refused(c.to_string())
}

macro_rules! fop {
    ($ty:ident, $name:literal, $spec:expr, |$v:ident| $call:expr, |$m:ident| $class:expr) => {
        pub struct $ty;
        impl Op for $ty {
            const NAME: &'static str = $name;
            type Args = Vec<i128>;
            fn decode(args: &Json) -> Result<Self::Args, ErrorCode> {
                decode_spec($spec, args)
            }
            fn call($v: &Self::Args) -> ResultClass {
                $call
            }
            fn panic_class($m: &str) -> Option<&'static str> {
                $class
            }
            fn encode_args(args: &Self::Args) -> String {
                encode_spec($spec, args)
            }
        }
    };
}

fn no_panic(_: &str) -> Option<&'static str> {
    None
}

// ---- fixed-point helpers --------------------------------------------------------

const ABC: Spec = &[("a", I64), ("b", I64), ("c", U64)];
const AB_I64: Spec = &[("a", I64), ("b", I64)];
const AB_U64: Spec = &[("a", U64), ("b", U64)];

fop!(MulDivWideU64, "mul-div-wide-u64", ABC,
    |v| value(mul_div_wide_u64(v[0] as i64, v[1] as i64, v[2] as u64)),
    |m| if m.contains("mul_div_wide_u64 divisor must be positive") { Some("divisor-not-positive") }
        else if m.contains("mul_div_wide_u64 quotient overflows i64") { Some("quotient-overflow") }
        else { None });

fop!(CeilDiv, "ceil-div", AB_I64, |v| value(ceil_div(v[0] as i64, v[1] as i64)),
    |m| if m.contains("ceil_div needs a non-negative dividend") { Some("domain-violated") } else { None });

fop!(CeilDivU64, "ceil-div-u64", AB_U64, |v| value(ceil_div_u64(v[0] as u64, v[1] as u64)),
    |m| if m.contains("ceil_div_u64 divisor must be positive") { Some("divisor-not-positive") } else { None });

fop!(Scaled, "scaled", &[("ticks", U32), ("rate_permille", U32)],
    |v| value(a2_battle::num::scaled(v[0] as u32, v[1] as u32)),
    |m| if m.contains("a rate must be positive") { Some("rate-not-positive") }
        else if m.contains("scaled duration fits") { Some("duration-overflow") } else { None });

fop!(Pm, "pm", &[("value", I32), ("permille", I32)],
    |v| value(a2_battle::num::pm(v[0] as i32, v[1] as i32)),
    |m| if m.contains("permille product fits") { Some("narrowing-overflow") } else { None });

fop!(Share, "share", &[("value", I32), ("whole", I32)],
    |v| value(a2_battle::num::share(v[0] as i32, v[1] as i32)),
    |m| if m.contains("share fits") { Some("narrowing-overflow") } else { None });

fop!(MulPm, "mul-pm", &[("x", I32), ("p", Kind::Int(0, 1000))],
    |v| value(mul_pm(v[0] as i32, Permille::new(v[1] as i32))),
    |m| if m.contains("fits by construction") { Some("narrowing-overflow") } else { None });

fop!(Lerp, "lerp", &[("a", I32), ("b", I32), ("t", Kind::Int(0, 1000))],
    |v| value(lerp(v[0] as i32, v[1] as i32, Permille::new(v[2] as i32))),
    |m| if m.contains("between a and b by construction") { Some("narrowing-overflow") } else { None });

// ---- bounded values --------------------------------------------------------------

fop!(PermilleNew, "permille-new", &[("v", I32)], |v| value(Permille::new(v[0] as i32).get()), |m| no_panic(m));
fop!(SignedNew, "signed-new", &[("v", I32)], |v| value(Signed::new(v[0] as i32).get()), |m| no_panic(m));

fop!(PermilleDecode, "permille-decode", &[("v", U16)],
    |v| match serde_json::from_str::<Permille>(&v[0].to_string()) {
        Ok(p) => value(p.get()),
        Err(_) => refused("out-of-range"),
    }, |m| no_panic(m));

fop!(SignedDecode, "signed-decode", &[("v", I16)],
    |v| match serde_json::from_str::<Signed>(&v[0].to_string()) {
        Ok(p) => value(p.get()),
        Err(_) => refused("out-of-range"),
    }, |m| no_panic(m));

fop!(ScoreAdd, "score-add", &[("a", I32), ("b", I32)],
    |v| value((Score(v[0] as i32) + Score(v[1] as i32)).0), |m| no_panic(m));

// ---- curve -----------------------------------------------------------------------

pub struct CurveEval;

impl Op for CurveEval {
    const NAME: &'static str = "curve-eval";
    type Args = (Vec<(i32, i32)>, i32);

    fn decode(args: &Json) -> Result<Self::Args, ErrorCode> {
        let Json::Obj(members) = args else { return Err(ErrorCode::WrongType) };
        crate::wire::keys_exact(members, &["points", "x"])?;
        let Json::Arr(items) = &members[0].1 else { return Err(ErrorCode::WrongType) };
        let mut pts = Vec::new();
        for item in items {
            let Json::Arr(pair) = item else { return Err(ErrorCode::WrongType) };
            let [Json::Str(x), Json::Str(y)] = pair.as_slice() else { return Err(ErrorCode::WrongType) };
            pts.push((
                parse_dec(x, i32::MIN as i128, i32::MAX as i128)? as i32,
                parse_dec(y, i32::MIN as i128, i32::MAX as i128)? as i32,
            ));
        }
        if pts.len() > 16 {
            return Err(ErrorCode::OutOfRange);
        }
        let Json::Str(x) = &members[1].1 else { return Err(ErrorCode::WrongType) };
        Ok((pts, parse_dec(x, i32::MIN as i128, i32::MAX as i128)? as i32))
    }

    fn call((pts, x): &Self::Args) -> ResultClass {
        match Curve::new(pts) {
            None => refused("curve-invalid"),
            Some(c) => value(c.eval(*x)),
        }
    }

    fn panic_class(message: &str) -> Option<&'static str> {
        if message.contains("mul_div") && message.contains("overflows") {
            Some("product-overflow")
        } else if message.contains("between y0 and y1") {
            Some("narrowing-overflow")
        } else {
            None
        }
    }

    fn encode_args((pts, x): &Self::Args) -> String {
        let p: Vec<String> = pts.iter().map(|(a, b)| format!("[\"{a}\",\"{b}\"]")).collect();
        format!("{{\"points\":[{}],\"x\":\"{x}\"}}", p.join(","))
    }
}

// ---- time ------------------------------------------------------------------------

fop!(PlusMinutes, "plus-minutes", &[("t", U32), ("m", U32)],
    |v| value(SimTime(v[0] as u32).plus_minutes(v[1] as u32).0),
    |m| if m.contains("simulation time overflow") { Some("simulation-time-overflow") } else { None });

fop!(SimDay, "sim-day", &[("t", U32)], |v| value(SimTime(v[0] as u32).day()), |m| no_panic(m));
fop!(SimMinuteOfDay, "sim-minute-of-day", &[("t", U32)],
    |v| value(SimTime(v[0] as u32).minute_of_day()), |m| no_panic(m));

fn instant_result(r: Result<SimInstant, String>) -> ResultClass {
    match r {
        Ok(i) => fields(&[
            ("minute", i.minute.0.to_string()),
            ("subminute_millis", i.subminute_millis.to_string()),
        ]),
        Err(m) if m.contains("must be below 60000") => refused("subminute-out-of-range"),
        Err(m) if m.contains("fine clock overflow") => refused("fine-clock-overflow"),
        Err(_) => refused("unclassified"),
    }
}

const MINUTE_SUB: Spec = &[("minute", U32), ("subminute_millis", U16)];

fop!(InstantNew, "instant-new", MINUTE_SUB,
    |v| instant_result(SimInstant::new(SimTime(v[0] as u32), v[1] as u16)), |m| no_panic(m));

// The deserializer of `SimInstant`: the fields are read, then `new` decides.
fop!(InstantDecode, "instant-decode", MINUTE_SUB,
    |v| {
        let text = format!("{{\"minute\":{},\"subminute_millis\":{}}}", v[0], v[1]);
        match serde_json::from_str::<SimInstant>(&text) {
            Ok(i) => instant_result(Ok(i)),
            Err(e) => instant_result(Err(e.to_string())),
        }
    }, |m| no_panic(m));

fop!(InstantAddMillis, "instant-add-millis",
    &[("minute", U32), ("subminute_millis", U16), ("stored", Kind::Word(&["literal", "constructed"])), ("millis", U32)],
    |v| {
        let (minute, sub) = (SimTime(v[0] as u32), v[1] as u16);
        let start = if v[2] == 0 {
            // A struct literal: the public fields allow a fraction of 60_000 and more.
            Ok(SimInstant { minute, subminute_millis: sub })
        } else {
            SimInstant::new(minute, sub)
        };
        instant_result(start.and_then(|i| i.checked_add_millis(v[3] as u32)))
    }, |m| no_panic(m));

// ---- bounded sequences -----------------------------------------------------------

/// The capacities of `FixedVec<T, N>` the adapter instantiates: the production
/// capacities and the test boundaries.
const CAPACITIES: &[i128] = &[0, 1, 2, 3, 4, 6, 7, 8, 16, 32, 47, 48, 49, 63, 64];

macro_rules! with_capacity {
    ($cap:expr, $n:ident => $body:expr) => {
        match $cap {
            0 => { const $n: usize = 0; $body }
            1 => { const $n: usize = 1; $body }
            2 => { const $n: usize = 2; $body }
            3 => { const $n: usize = 3; $body }
            4 => { const $n: usize = 4; $body }
            6 => { const $n: usize = 6; $body }
            7 => { const $n: usize = 7; $body }
            8 => { const $n: usize = 8; $body }
            16 => { const $n: usize = 16; $body }
            32 => { const $n: usize = 32; $body }
            47 => { const $n: usize = 47; $body }
            48 => { const $n: usize = 48; $body }
            49 => { const $n: usize = 49; $body }
            63 => { const $n: usize = 63; $body }
            64 => { const $n: usize = 64; $body }
            _ => unreachable!("capacity checked at decode"),
        }
    };
}

const CAP_LEN: Spec = &[("capacity", Kind::Int(0, 64)), ("length", Kind::Int(0, 65))];

fn capacity_args(args: &Json) -> Result<Vec<i128>, ErrorCode> {
    let v = decode_spec(CAP_LEN, args)?;
    if !CAPACITIES.contains(&v[0]) {
        return Err(ErrorCode::OutOfRange);
    }
    Ok(v)
}

macro_rules! vec_op {
    ($ty:ident, $name:literal, $guard:expr, |$cap:ident, $len:ident| $call:expr) => {
        pub struct $ty;
        impl Op for $ty {
            const NAME: &'static str = $name;
            type Args = Vec<i128>;
            fn decode(args: &Json) -> Result<Self::Args, ErrorCode> {
                let v = capacity_args(args)?;
                let guard: fn(i128, i128) -> bool = $guard;
                if !guard(v[0], v[1]) {
                    return Err(ErrorCode::OutOfRange);
                }
                Ok(v)
            }
            fn call(v: &Self::Args) -> ResultClass {
                let ($cap, $len) = (v[0] as usize, v[1] as usize);
                $call
            }
            fn panic_class(m: &str) -> Option<&'static str> {
                if m.contains("fixed vector capacity exceeded") { Some("capacity-exceeded") } else { None }
            }
            fn encode_args(a: &Self::Args) -> String {
                encode_spec(CAP_LEN, a)
            }
        }
    };
}

fn length_of(n: usize) -> ResultClass {
    fields(&[("length", n.to_string())])
}

vec_op!(FixedVecTryFrom, "fixed-vec-try-from", |_, _| true, |cap, len| {
    with_capacity!(cap, N => match FixedVec::<usize, N>::try_from((0..len).collect::<Vec<_>>()) {
        Ok(v) => length_of(v.len()),
        Err(_) => refused("too-long"),
    })
});

vec_op!(FixedVecPushAll, "fixed-vec-push-all", |_, _| true, |cap, len| {
    with_capacity!(cap, N => {
        let v: FixedVec<usize, N> = (0..len).collect();
        length_of(v.len())
    })
});

vec_op!(FixedVecTryPush, "fixed-vec-try-push", |cap, len| len <= cap, |cap, len| {
    with_capacity!(cap, N => {
        let mut v: FixedVec<usize, N> = (0..len).collect();
        match v.try_push(0) {
            Ok(()) => length_of(v.len()),
            Err(_) => refused("push-rejected"),
        }
    })
});

// ---- RNG -------------------------------------------------------------------------

const TUPLE: [(&str, Kind); 4] = [("seed", U64), ("tag", U64), ("a", U64), ("b", U64)];

macro_rules! rng_spec {
    ($($extra:expr),*) => {
        &[TUPLE[0], TUPLE[1], TUPLE[2], TUPLE[3] $(, $extra)*]
    };
}

fop!(Splitmix64, "splitmix64", &[("x", U64)], |v| value(splitmix64(v[0] as u64)), |m| no_panic(m));

fop!(StreamKey, "stream-key", rng_spec!(),
    |v| value(stream_key(v[0] as u64, v[1] as u64, v[2] as u64, v[3] as u64)), |m| no_panic(m));

fn draws(mut r: Pcg32, n: usize) -> Vec<String> {
    (0..n).map(|_| r.next_u32().to_string()).collect()
}

fn list(items: Vec<String>) -> Json {
    Json::Arr(items.into_iter().map(Json::Str).collect())
}

fop!(PcgSeedDraws, "pcg-seed-draws",
    &[("init_state", U64), ("init_seq", U64), ("count", Kind::Int(0, 64))],
    |v| {
        let r = Pcg32::new(v[0] as u64, v[1] as u64);
        let inc = r.state().1;
        ResultClass::Applied(Json::Obj(vec![
            ("inc".into(), Json::Str(inc.to_string())),
            ("values".into(), list(draws(r, v[2] as usize))),
        ]))
    }, |m| no_panic(m));

fop!(StreamDraws, "stream-draws", rng_spec!(("count", Kind::Int(0, 64))),
    |v| {
        let r = stream(v[0] as u64, v[1] as u64, v[2] as u64, v[3] as u64);
        ResultClass::Applied(Json::Obj(vec![("values".into(), list(draws(r, v[4] as usize)))]))
    }, |m| no_panic(m));

fop!(StreamRange, "stream-range",
    rng_spec!(("lo", U32), ("hi", U32), ("fuel", Kind::Int(0, 4096))),
    |v| {
        let mut r = stream(v[0] as u64, v[1] as u64, v[2] as u64, v[3] as u64);
        let mut probe = r.clone();
        let (value_, fraction) = r.range_with_fraction(v[4] as u32, v[5] as u32);
        // Production does not report how many raw draws it took; the clone replays them.
        let mut raw = 0usize;
        while probe.state() != r.state() {
            probe.next_u32();
            raw += 1;
            assert!(raw < 1_000_000, "range consumed an implausible number of draws");
        }
        if raw > v[6] as usize {
            ResultClass::Unsupported("range-fuel-exhausted".to_string())
        } else {
            fields(&[
                ("value", value_.to_string()),
                ("fraction", fraction.to_string()),
                ("raw_draws", raw.to_string()),
            ])
        }
    },
    |m| if m.contains("empty range") { Some("empty-range") } else { None });

fop!(StreamRoll, "stream-roll", rng_spec!(("permille", Kind::Int(0, 1000))),
    |v| {
        let mut r = stream(v[0] as u64, v[1] as u64, v[2] as u64, v[3] as u64);
        value(r.roll(Permille::new(v[4] as i32)))
    }, |m| no_panic(m));

fn battle_tag(i: i128) -> a2_battle::num::RngTag {
    use a2_battle::num::RngTag::*;
    [Aim, MarginPerturbation, WoundVariant, StatusProc, DoctrineTie, ScriptSpawn, Coverage, OpeningNotice, NerveTest]
        [(i - 1) as usize]
}

// The battle crate's own stream: `BATTLE_SPACE | tag` over the same key function.
fop!(BattleStreamDraws, "battle-stream-draws",
    &[("seed", U64), ("tag", Kind::Int(1, 9)), ("actor", U64), ("counter", U64), ("count", Kind::Int(0, 64))],
    |v| {
        let r = a2_battle::num::stream(v[0] as u64, battle_tag(v[1]), v[2] as u64, v[3] as u64);
        ResultClass::Applied(Json::Obj(vec![("values".into(), list(draws(r, v[4] as usize)))]))
    }, |m| no_panic(m));

// ---- tag tables ------------------------------------------------------------------

/// The 1-based entry of a build's tag table: its name and its discriminant, or `absent`
/// past the end. The recorded table is the model's; an entry the build has and the
/// model does not, or one whose name or number differs, is a mismatch to review.
fn battle_entries() -> [(&'static str, u64); 9] {
    use a2_battle::num::RngTag;
    // Exhaustive: a new variant breaks this build until it is listed here.
    fn name(t: RngTag) -> &'static str {
        match t {
            RngTag::Aim => "aim",
            RngTag::MarginPerturbation => "margin-perturbation",
            RngTag::WoundVariant => "wound-variant",
            RngTag::StatusProc => "status-proc",
            RngTag::DoctrineTie => "doctrine-tie",
            RngTag::ScriptSpawn => "script-spawn",
            RngTag::Coverage => "coverage",
            RngTag::OpeningNotice => "opening-notice",
            RngTag::NerveTest => "nerve-test",
        }
    }
    // Declaration order of the enum.
    let order = [
        RngTag::Aim, RngTag::MarginPerturbation, RngTag::WoundVariant, RngTag::StatusProc,
        RngTag::DoctrineTie, RngTag::ScriptSpawn, RngTag::Coverage, RngTag::OpeningNotice,
        RngTag::NerveTest,
    ];
    order.map(|t| (name(t), t as u64))
}

fop!(RngTagEntry, "rng-tag-entry",
    &[("space", Kind::Word(&["world", "battle"])), ("index", Kind::Int(1, 64))],
    |v| {
        let i = (v[1] - 1) as usize;
        let entry: Option<(String, u64)> = if v[0] == 0 {
            a2_base::rng::RngTag::ALL.get(i).map(|t| (t.name().to_string(), *t as u64))
        } else {
            battle_entries().get(i).map(|(n, d)| ((*n).to_string(), *d))
        };
        match entry {
            Some((name, d)) => fields(&[("name", name), ("discriminant", d.to_string())]),
            None => refused("absent"),
        }
    }, |m| no_panic(m));

#[cfg(test)]
mod tests {
    use super::*;

    /// F-03: the public fields let a literal hold a fraction the deserializer refuses,
    /// so a value that serializes cannot be restored. No legitimate input produces one.
    #[test]
    fn a_literal_fraction_of_sixty_thousand_serializes_but_does_not_restore() {
        let literal = SimInstant { minute: SimTime(5), subminute_millis: 60_000 };
        let text = serde_json::to_string(&literal).expect("a literal serializes");
        assert!(serde_json::from_str::<SimInstant>(&text).is_err(), "restore refused: {text}");
        // The same instant on the time axis, through the constructor, orders after it.
        let next = SimInstant::new(SimTime(6), 0).unwrap();
        assert!(literal < next);
        assert_eq!(literal.checked_add_millis(0).unwrap(), next);
    }
}
