//! Simulation time: minutes since t0 (day 0, 18:00 — right after the announcement).

use serde::{Deserialize, Serialize};

pub const MINUTES_PER_HOUR: u32 = 60;
pub const MINUTES_PER_DAY: u32 = 24 * MINUTES_PER_HOUR;
/// Clock offset of t0 within day 0.
pub const T0_MINUTE_OF_DAY: u32 = 18 * MINUTES_PER_HOUR;

#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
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

    /// Advancing beyond the representable clock is an integrity failure, not a
    /// deadline that may silently stop advancing at the last minute.
    #[inline]
    pub const fn plus_minutes(self, m: u32) -> SimTime {
        match self.0.checked_add(m) {
            Some(time) => SimTime(time),
            None => panic!("simulation time overflow"),
        }
    }
}

/// Fine simulation time uses exact JSON integers and rejects noncanonical fractions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize)]
pub struct SimInstant { pub minute: SimTime, pub subminute_millis: u16 }

impl SimInstant {
    pub const ZERO: Self = Self { minute: SimTime::ZERO, subminute_millis: 0 };
    pub fn new(minute: SimTime, subminute_millis: u16) -> Result<Self, String> {
        if subminute_millis >= 60_000 {return Err("subminute milliseconds must be below 60000".into());}
        Ok(Self {minute,subminute_millis})
    }
    pub fn checked_add_millis(self, millis: u32) -> Result<Self, String> {
        let total=u64::from(self.subminute_millis)+u64::from(millis);
        let minutes=u32::try_from(total/60_000).map_err(|_|"fine clock overflow")?;
        let minute=self.minute.0.checked_add(minutes).ok_or("fine clock overflow")?;
        Self::new(SimTime(minute),u16::try_from(total%60_000).expect("fraction fits"))
    }
    /// Exact milliseconds from an earlier instant to this one. Callers order the two.
    pub fn millis_since(self, earlier: Self) -> u64 {
        let total=|at:Self| u64::from(at.minute.0)*60_000+u64::from(at.subminute_millis);
        total(self).saturating_sub(total(earlier))
    }
}
impl From<SimTime> for SimInstant {
    fn from(minute:SimTime)->Self {Self {minute,subminute_millis:0}}
}
impl<'de> Deserialize<'de> for SimInstant {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        #[derive(Deserialize)] struct Fields {minute:SimTime,subminute_millis:u16}
        let fields=Fields::deserialize(deserializer)?;
        Self::new(fields.minute,fields.subminute_millis).map_err(serde::de::Error::custom)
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

    #[test]
    fn plus_minutes_supports_the_full_clock() {
        const MAX: SimTime = SimTime::ZERO.plus_minutes(u32::MAX);
        const UNCHANGED_MAX: SimTime = MAX.plus_minutes(0);
        const EXACT_END: SimTime = SimTime(u32::MAX - 1).plus_minutes(1);
        assert_eq!(MAX, SimTime(u32::MAX));
        assert_eq!(UNCHANGED_MAX, MAX);
        assert_eq!(EXACT_END, MAX);
        assert_eq!(SimTime::ZERO.plus_minutes(0), SimTime::ZERO);
    }

    #[test]
    #[should_panic(expected = "simulation time overflow")]
    fn plus_minutes_rejects_clock_overflow() {
        SimTime(u32::MAX).plus_minutes(1);
    }

    #[test]
    #[should_panic(expected = "simulation time overflow")]
    fn plus_minutes_rejects_max_increment_after_zero() {
        SimTime(1).plus_minutes(u32::MAX);
    }
}
