//! Verification wire v2: records of state-bearing domains. The rules are in
//! `verification/protocol/SPEC.md`; the Lean oracle implements them independently.
//!
//! A record carries a case identity, a semantic profile, a domain, opaque versioned
//! projections owned by the domain, a normalized input, a result class, ordered events
//! and the random draws a step made. Nothing here decides what an input means.

use crate::profiles::Profile;
use crate::wire::{
    ErrorCode, Json, ResultClass, V2_LIMITS, encode_json, encode_result, keys_exact,
    parse_record_with, valid_id,
};

pub const VERSION: u32 = 2;

type Parsed<T> = Result<T, ErrorCode>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Build the initial state of a domain from its parameters.
    Init,
    /// State whether a state projection satisfies the domain's validity rules.
    Validate,
    /// Apply one normalized input to a state projection.
    Transition,
}

impl Kind {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Init => "init",
            Self::Validate => "validate",
            Self::Transition => "transition",
        }
    }

    fn of_id(s: &str) -> Option<Self> {
        match s {
            "init" => Some(Self::Init),
            "validate" => Some(Self::Validate),
            "transition" => Some(Self::Transition),
            _ => None,
        }
    }

    fn request_keys(self) -> &'static [&'static str] {
        match self {
            Self::Init => &["v", "kind", "id", "profile", "domain", "params"],
            Self::Validate => &["v", "kind", "id", "profile", "domain", "state"],
            Self::Transition => {
                &["v", "kind", "id", "profile", "domain", "pre", "input", "random"]
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Init { params: Json },
    Validate { state: Json },
    /// `random` is the ordered supply of values the step may draw.
    Transition { pre: Json, input: Json, random: Vec<u64> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: String,
    pub profile: Profile,
    pub domain: String,
    pub body: Body,
}

impl Request {
    pub fn kind(&self) -> Kind {
        match self.body {
            Body::Init { .. } => Kind::Init,
            Body::Validate { .. } => Kind::Validate,
            Body::Transition { .. } => Kind::Transition,
        }
    }
}

/// One draw a step made: the request the domain described, and the value returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw {
    pub request: Json,
    pub value: u64,
}

/// The complete selected result of one call, as either side states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub kind: Kind,
    pub id: String,
    pub profile: Profile,
    pub implementation: String,
    pub domain: String,
    /// The state the call started from; `null` for `init`.
    pub pre: Json,
    /// The input as the side understood it, normalized; `null` for `validate`.
    pub input: Json,
    pub result: ResultClass,
    pub events: Vec<Json>,
    pub random: Vec<Draw>,
    /// The state after the call; `null` when the call left no state (integrity failure,
    /// unsupported, validate).
    pub post: Json,
}

/// True when every object at any depth lists its keys in strictly ascending byte order.
fn canonical(v: &Json) -> bool {
    match v {
        Json::Obj(ms) => {
            ms.windows(2).all(|w| w[0].0 < w[1].0) && ms.iter().all(|(_, m)| canonical(m))
        }
        Json::Arr(items) => items.iter().all(canonical),
        _ => true,
    }
}

fn valid_schema(s: &str) -> bool {
    let Some((name, version)) = s.split_once('/') else { return false };
    s.len() <= 64
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
        && matches!(version.as_bytes(), [b'1'..=b'9', rest @ ..] if rest.iter().all(u8::is_ascii_digit))
}

/// A versioned projection: an object with canonical key order and a `schema` member
/// `<name>/<version>`. Its other members are the domain's.
pub fn check_projection(v: &Json) -> Parsed<()> {
    let Json::Obj(ms) = v else { return Err(ErrorCode::WrongType) };
    if !canonical(v) {
        return Err(ErrorCode::KeyOrder);
    }
    match ms.iter().find(|(k, _)| k == "schema") {
        None => Err(ErrorCode::MissingKey),
        Some((_, Json::Str(s))) if valid_schema(s) => Ok(()),
        Some((_, Json::Str(_))) => Err(ErrorCode::BadSchema),
        Some(_) => Err(ErrorCode::WrongType),
    }
}

/// A normalized input: a one-key object `{name: {args}}`, canonical throughout.
pub fn check_input(v: &Json) -> Parsed<()> {
    let Json::Obj(ms) = v else { return Err(ErrorCode::WrongType) };
    let [(_, body)] = ms.as_slice() else { return Err(ErrorCode::WrongType) };
    if !matches!(body, Json::Obj(_)) {
        return Err(ErrorCode::WrongType);
    }
    if canonical(v) { Ok(()) } else { Err(ErrorCode::KeyOrder) }
}

/// Exact decimal u64: `0` or `[1-9][0-9]*`.
pub fn parse_u64(s: &str) -> Parsed<u64> {
    let well_formed = match s.as_bytes() {
        [b'0'] => true,
        [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
        _ => false,
    };
    if !well_formed {
        return Err(ErrorCode::MalformedNumber);
    }
    s.parse::<u64>().map_err(|_| ErrorCode::OutOfRange)
}

fn domain_token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Strictly parses one version 2 request. `known_domain` answers whether a domain is
/// registered.
pub fn parse_request(line: &str, known_domain: impl Fn(&str) -> bool) -> Parsed<Request> {
    let Json::Obj(top) = parse_record_with(line, V2_LIMITS)? else {
        return Err(ErrorCode::WrongType);
    };
    match top.iter().find(|(k, _)| k == "v") {
        None => return Err(ErrorCode::MissingKey),
        Some((_, Json::Num(n))) if n == "2" => {}
        Some((_, Json::Num(_))) => return Err(ErrorCode::UnknownVersion),
        Some(_) => return Err(ErrorCode::WrongType),
    }
    let kind = match top.iter().find(|(k, _)| k == "kind") {
        None => return Err(ErrorCode::MissingKey),
        Some((_, Json::Str(s))) => Kind::of_id(s).ok_or(ErrorCode::UnknownKind)?,
        Some(_) => return Err(ErrorCode::WrongType),
    };
    keys_exact(&top, kind.request_keys())?;
    let Json::Str(id) = &top[2].1 else { return Err(ErrorCode::WrongType) };
    if !valid_id(id) {
        return Err(ErrorCode::BadId);
    }
    let Json::Str(profile) = &top[3].1 else { return Err(ErrorCode::WrongType) };
    let profile = Profile::of_id(profile).ok_or(ErrorCode::UnknownProfile)?;
    let Json::Str(domain) = &top[4].1 else { return Err(ErrorCode::WrongType) };
    if !domain_token(domain) || !known_domain(domain) {
        return Err(ErrorCode::UnknownDomain);
    }
    let body = match kind {
        Kind::Init => {
            check_projection(&top[5].1)?;
            Body::Init { params: top[5].1.clone() }
        }
        Kind::Validate => {
            check_projection(&top[5].1)?;
            Body::Validate { state: top[5].1.clone() }
        }
        Kind::Transition => {
            check_projection(&top[5].1)?;
            check_input(&top[6].1)?;
            let Json::Arr(items) = &top[7].1 else { return Err(ErrorCode::WrongType) };
            let mut random = Vec::with_capacity(items.len());
            for item in items {
                let Json::Str(s) = item else { return Err(ErrorCode::WrongType) };
                random.push(parse_u64(s)?);
            }
            Body::Transition { pre: top[5].1.clone(), input: top[6].1.clone(), random }
        }
    };
    Ok(Request { id: id.clone(), profile, domain: domain.clone(), body })
}

pub fn encode_request(r: &Request) -> String {
    let head = format!(
        "{{\"v\":{VERSION},\"kind\":\"{}\",\"id\":\"{}\",\"profile\":\"{}\",\"domain\":\"{}\"",
        r.kind().id(),
        r.id,
        r.profile.id(),
        r.domain
    );
    match &r.body {
        Body::Init { params } => format!("{head},\"params\":{}}}", encode_json(params)),
        Body::Validate { state } => format!("{head},\"state\":{}}}", encode_json(state)),
        Body::Transition { pre, input, random } => format!(
            "{head},\"pre\":{},\"input\":{},\"random\":[{}]}}",
            encode_json(pre),
            encode_json(input),
            random.iter().map(|v| format!("\"{v}\"")).collect::<Vec<_>>().join(",")
        ),
    }
}

fn encode_draw(d: &Draw) -> String {
    format!("{{\"request\":{},\"value\":\"{}\"}}", encode_json(&d.request), d.value)
}

pub fn encode_record(r: &Record) -> String {
    format!(
        "{{\"v\":{VERSION},\"kind\":\"{}\",\"id\":\"{}\",\"profile\":\"{}\",\"impl\":\"{}\",\
         \"domain\":\"{}\",\"pre\":{},\"input\":{},\"result\":{},\"events\":[{}],\"random\":[{}],\
         \"post\":{}}}",
        r.kind.id(),
        r.id,
        r.profile.id(),
        r.implementation,
        r.domain,
        encode_json(&r.pre),
        encode_json(&r.input),
        encode_result(&r.result),
        r.events.iter().map(encode_json).collect::<Vec<_>>().join(","),
        r.random.iter().map(encode_draw).collect::<Vec<_>>().join(","),
        encode_json(&r.post),
    )
}

/// The record without the producer's name: what two sides must agree on.
pub fn comparable(r: &Record) -> String {
    let mut c = r.clone();
    c.implementation = String::new();
    encode_record(&c)
}

/// What a peer sent back: a record, or a protocol error naming the faulty line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Record(Box<Record>),
    Error { code: String, line: u64 },
}

fn parse_result(v: &Json) -> Parsed<ResultClass> {
    let Json::Obj(r) = v else { return Err(ErrorCode::WrongType) };
    let [(variant, body)] = r.as_slice() else { return Err(ErrorCode::WrongType) };
    let Json::Obj(fields) = body else { return Err(ErrorCode::WrongType) };
    let token = |key: &str| -> Parsed<String> {
        keys_exact(fields, &[key])?;
        match &fields[0].1 {
            Json::Str(s) if domain_token(s) || s == "unclassified" => Ok(s.clone()),
            Json::Str(_) => Err(ErrorCode::UnknownKey),
            _ => Err(ErrorCode::WrongType),
        }
    };
    Ok(match variant.as_str() {
        "applied" => ResultClass::Applied(body.clone()),
        "refused" => ResultClass::Refused(token("class")?),
        "integrity-failure" => ResultClass::IntegrityFailure(token("class")?),
        "unsupported" => ResultClass::Unsupported(token("feature")?),
        "yielded" => {
            keys_exact(fields, &[])?;
            ResultClass::Yielded
        }
        "ended" => {
            keys_exact(fields, &[])?;
            ResultClass::Ended
        }
        _ => return Err(ErrorCode::UnknownKey),
    })
}

/// Strictly parses one response line of version 2 (or the common error record).
pub fn parse_reply(line: &str) -> Parsed<Reply> {
    let Json::Obj(top) = parse_record_with(line, V2_LIMITS)? else {
        return Err(ErrorCode::WrongType);
    };
    match top.iter().find(|(k, _)| k == "v") {
        Some((_, Json::Num(n))) if n == "1" && top.len() == 2 => {
            keys_exact(&top, &["v", "error"])?;
            let Json::Obj(e) = &top[1].1 else { return Err(ErrorCode::WrongType) };
            keys_exact(e, &["code", "line"])?;
            let (Json::Str(code), Json::Num(n)) = (&e[0].1, &e[1].1) else {
                return Err(ErrorCode::WrongType);
            };
            let line = n.parse::<u64>().map_err(|_| ErrorCode::OutOfRange)?;
            return Ok(Reply::Error { code: code.clone(), line });
        }
        Some((_, Json::Num(n))) if n == "2" => {}
        Some((_, Json::Num(_))) => return Err(ErrorCode::UnknownVersion),
        _ => return Err(ErrorCode::WrongType),
    }
    keys_exact(
        &top,
        &[
            "v", "kind", "id", "profile", "impl", "domain", "pre", "input", "result", "events",
            "random", "post",
        ],
    )?;
    let (Json::Str(kind), Json::Str(id), Json::Str(profile), Json::Str(implementation)) =
        (&top[1].1, &top[2].1, &top[3].1, &top[4].1)
    else {
        return Err(ErrorCode::WrongType);
    };
    let Json::Str(domain) = &top[5].1 else { return Err(ErrorCode::WrongType) };
    let kind = Kind::of_id(kind).ok_or(ErrorCode::UnknownKind)?;
    let profile = Profile::of_id(profile).ok_or(ErrorCode::UnknownProfile)?;
    let Json::Arr(events) = &top[9].1 else { return Err(ErrorCode::WrongType) };
    let Json::Arr(draws) = &top[10].1 else { return Err(ErrorCode::WrongType) };
    let mut random = Vec::with_capacity(draws.len());
    for d in draws {
        let Json::Obj(fields) = d else { return Err(ErrorCode::WrongType) };
        keys_exact(fields, &["request", "value"])?;
        let Json::Str(value) = &fields[1].1 else { return Err(ErrorCode::WrongType) };
        random.push(Draw { request: fields[0].1.clone(), value: parse_u64(value)? });
    }
    Ok(Reply::Record(Box::new(Record {
        kind,
        id: id.clone(),
        profile,
        implementation: implementation.clone(),
        domain: domain.clone(),
        pre: top[6].1.clone(),
        input: top[7].1.clone(),
        result: parse_result(&top[8].1)?,
        events: events.clone(),
        random,
        post: top[11].1.clone(),
    })))
}
