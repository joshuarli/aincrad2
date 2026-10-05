//! Simulation time: minutes since t0 (day 0, 18:00 — right after the announcement).

use serde::{Deserialize, Serialize};

pub const MINUTES_PER_HOUR: u32 = 60;
pub const MINUTES_PER_DAY: u32 = 24 * MINUTES_PER_HOUR;
/// Clock offset of t0 within day 0.
pub const T0_MINUTE_OF_DAY: u32 = 18 * MINUTES_PER_HOUR;

#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct SimTime(pub u32);

impl SimTime {
    pub const ZERO: SimTime = SimTime(0);

    #[inline]
    pub const fn day(self) -> u32 {
        ((self.0 as u64 + T0_MINUTE_OF_DAY as u64) / MINUTES_PER_DAY as u64) as u32
    }

    #[inline]
    pub const fn minute_of_day(self) -> u32 {
        ((self.0 as u64 + T0_MINUTE_OF_DAY as u64) % MINUTES_PER_DAY as u64) as u32
    }

    #[inline]
    pub const fn plus_minutes(self, m: u32) -> SimTime {
        SimTime(self.0.saturating_add(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t0_is_day0_1800() {
        assert_eq!(SimTime::ZERO.day(), 0);
        assert_eq!(SimTime::ZERO.minute_of_day(), 18 * 60);
    }

    #[test]
    fn midnight_rolls_the_day() {
        let midnight = SimTime(6 * 60);
        assert_eq!(midnight.day(), 1);
        assert_eq!(midnight.minute_of_day(), 0);
    }
}
