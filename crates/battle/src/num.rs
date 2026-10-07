//! The engine's numeric policy: integers only, one rounding rule for durations,
//! and keyed random streams that never share draws between purposes.

use a2_base::fixed::{ceil_div, mul_div};
use a2_base::rng::Pcg32;

/// A duration at a rate: `ceil(ticks * 1000 / rate)`. Every haste, slow, injury or
/// stamina-debt adjustment goes through this one rule, so a positive duration never
/// becomes zero and two paths can never round differently.
#[inline]
pub fn scaled(ticks: u32, rate_permille: u32) -> u32 {
    assert!(rate_permille > 0, "a rate must be positive");
    u32::try_from(ceil_div(i64::from(ticks) * 1000, i64::from(rate_permille))).expect("scaled duration fits")
}

/// `floor(value * permille / 1000)`.
#[inline]
pub fn pm(value: i32, permille: i32) -> i32 {
    i32::try_from(mul_div(i64::from(value), i64::from(permille), 1000)).expect("permille product fits")
}

/// `floor(value * 1000 / whole)`, or 0 when there is no whole to be a share of.
#[inline]
pub fn share(value: i32, whole: i32) -> i32 {
    if whole <= 0 { 0 } else { i32::try_from(mul_div(i64::from(value), 1000, i64::from(whole))).expect("share fits") }
}

/// What a random draw decides. Part of every stream key, so discriminants are
/// append-only: renumbering one changes every battle that uses it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u64)]
pub enum RngTag {
    Aim = 1,
    MarginPerturbation = 2,
    WoundVariant = 3,
    StatusProc = 4,
    DoctrineTie = 5,
    ScriptSpawn = 6,
    Coverage = 7,
    OpeningNotice = 8,
    NerveTest = 9,
}

/// Battle streams live in their own key space so they can never collide with a
/// world stream derived from the same seed.
const BATTLE_SPACE: u64 = 0xBA77_1E00;

/// Opens the stream for one decision: `(battle seed, tag, actor, that actor's counter)`.
#[inline]
pub fn stream(seed: u64, tag: RngTag, actor: u64, counter: u64) -> Pcg32 {
    a2_base::rng::stream(seed, BATTLE_SPACE | tag as u64, actor, counter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_matches_the_ceiling_table_and_never_returns_zero_for_positive_input() {
        let table = [(12, 500, 24), (12, 700, 18), (12, 1000, 12), (12, 1400, 9), (12, 2000, 6), (1, 2000, 1), (7, 1300, 6), (18, 900, 20)];
        for (ticks, rate, expected) in table { assert_eq!(scaled(ticks, rate), expected, "{ticks} at {rate}"); }
        for rate in 500..=2000 {
            for ticks in 1..40 {
                let got = scaled(ticks, rate);
                assert!(got >= 1);
                // ceil: the smallest duration whose work at this rate covers the base ticks
                assert!(u64::from(got) * u64::from(rate) >= u64::from(ticks) * 1000);
                assert!(u64::from(got - 1) * u64::from(rate) < u64::from(ticks) * 1000);
            }
        }
        assert_eq!(scaled(0, 1000), 0);
    }

    #[test]
    fn a_draw_in_one_stream_leaves_every_other_stream_unchanged() {
        let untouched: Vec<u32> = { let mut s = stream(9, RngTag::Aim, 3, 4); (0..8).map(|_| s.next_u32()).collect() };
        let mut other = stream(9, RngTag::MarginPerturbation, 3, 4);
        for _ in 0..100 { other.next_u32(); }
        let again: Vec<u32> = { let mut s = stream(9, RngTag::Aim, 3, 4); (0..8).map(|_| s.next_u32()).collect() };
        assert_eq!(untouched, again);
        assert_ne!(stream(9, RngTag::Aim, 3, 4).next_u32(), stream(9, RngTag::Aim, 3, 5).next_u32());
        assert_ne!(stream(9, RngTag::Aim, 3, 4).next_u32(), stream(9, RngTag::WoundVariant, 3, 4).next_u32());
    }
}
