//! Fixed-point and integer helpers. All rounding is floor rounding.
//!
//! There are no floats anywhere in the simulation. Non-linear shapes are
//! authored as piecewise-linear [`Curve`]s in content.

use serde::{Deserialize, Serialize};

/// 0..=1000. Probabilities, confidence, trait values, skill proficiency.
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize,
)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Permille(#[cfg_attr(feature = "schema", schemars(range(min = 0, max = 1000)))] u16);

impl<'de> Deserialize<'de> for Permille {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = u16::deserialize(deserializer)?;
        if value > 1000 {
            return Err(serde::de::Error::custom("permille must be in 0..=1000"));
        }
        Ok(Self(value))
    }
}

impl Permille {
    pub const ZERO: Permille = Permille(0);
    pub const ONE: Permille = Permille(1000);

    /// Clamps into 0..=1000.
    #[inline]
    pub const fn new(v: i32) -> Permille {
        if v < 0 {
            Permille(0)
        } else if v > 1000 {
            Permille(1000)
        } else {
            Permille(v as u16)
        }
    }

    #[inline]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// -1000..=1000. Relationship dimensions, trait drift.
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize,
)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Signed(#[cfg_attr(feature = "schema", schemars(range(min = -1000, max = 1000)))] i16);

impl<'de> Deserialize<'de> for Signed {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = i16::deserialize(deserializer)?;
        if !(-1000..=1000).contains(&value) {
            return Err(serde::de::Error::custom("signed value must be in -1000..=1000"));
        }
        Ok(Self(value))
    }
}

impl Signed {
    #[inline]
    pub const fn new(v: i32) -> Signed {
        if v < -1000 {
            Signed(-1000)
        } else if v > 1000 {
            Signed(1000)
        } else {
            Signed(v as i16)
        }
    }

    #[inline]
    pub const fn get(self) -> i16 {
        self.0
    }
}

/// Utility score, ×1000 scale. Saturating.
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Score(pub i32);

impl core::ops::Add for Score {
    type Output = Score;
    #[inline]
    fn add(self, rhs: Score) -> Score {
        Score(self.0.saturating_add(rhs.0))
    }
}

/// `floor(a * b / c)`, exact for every product: `c` must be positive.
///
/// Almost every product fits in 64 bits, and those divide in one instruction. The
/// 128-bit intermediate is kept for the products that do not, where the division is a
/// library call many times slower. Both paths floor, so which one runs is not observable.
#[inline]
pub fn mul_div(a: i64, b: i64, c: i64) -> i64 {
    assert!(c > 0, "mul_div divisor must be positive");
    // div_euclid with a positive divisor is floor division
    if let Some(p) = a.checked_mul(b) {
        return p.div_euclid(c);
    }
    let p = i128::from(a) * i128::from(b);
    i64::try_from(p.div_euclid(i128::from(c))).expect("mul_div result overflows i64")
}

/// `ceil(a / b)` for a non-negative `a` and a positive `b`. Durations use this so
/// a positive amount of work never rounds down to zero time.
#[inline]
pub fn ceil_div(a: i64, b: i64) -> i64 {
    assert!(a >= 0 && b > 0, "ceil_div needs a non-negative dividend and a positive divisor");
    a.div_euclid(b) + i64::from(a.rem_euclid(b) != 0)
}

/// `floor(x * p / 1000)`.
#[inline]
pub fn mul_pm(x: i32, p: Permille) -> i32 {
    // |x * p / 1000| <= |x|, so this always fits
    i32::try_from(mul_div(i64::from(x), i64::from(p.get()), 1000)).expect("fits by construction")
}

/// Linear interpolation from `a` to `b` by `t`.
#[inline]
pub fn lerp(a: i32, b: i32, t: Permille) -> i32 {
    let d = mul_div(i64::from(b) - i64::from(a), i64::from(t.get()), 1000);
    i32::try_from(i64::from(a) + d).expect("between a and b by construction")
}

/// Piecewise-linear curve: up to 8 points with strictly ascending x,
/// clamped at both ends. Validated by Cardinal at content build time.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Curve {
    points: [(i32, i32); Curve::MAX_POINTS],
    len: u8,
}

impl Curve {
    pub const MAX_POINTS: usize = 8;

    /// Returns `None` unless there are 2..=8 points with strictly ascending x.
    pub fn new(pts: &[(i32, i32)]) -> Option<Curve> {
        if pts.len() < 2 || pts.len() > Self::MAX_POINTS {
            return None;
        }
        if pts.windows(2).any(|w| w[0].0 >= w[1].0) {
            return None;
        }
        let mut points = [(0, 0); Self::MAX_POINTS];
        points[..pts.len()].copy_from_slice(pts);
        Some(Curve {
            points,
            len: pts.len() as u8,
        })
    }

    pub fn eval(&self, x: i32) -> i32 {
        let pts = &self.points[..usize::from(self.len)];
        let (first, last) = (pts[0], pts[pts.len() - 1]);
        if x <= first.0 {
            return first.1;
        }
        if x >= last.0 {
            return last.1;
        }
        for w in pts.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            if x < x1 {
                let dy = i64::from(y1) - i64::from(y0);
                let dx = i64::from(x) - i64::from(x0);
                let y = i64::from(y0) + mul_div(dy, dx, i64::from(x1) - i64::from(x0));
                return i32::try_from(y).expect("between y0 and y1 by construction");
            }
        }
        last.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul_div_agrees_with_the_wide_division_on_both_sides_of_64_bits() {
        let wide = |a: i64, b: i64, c: i64| i64::try_from((i128::from(a) * i128::from(b)).div_euclid(i128::from(c))).unwrap();
        let edges = [0, 1, -1, 2, -2, 7, -7, 999, 1000, -1000, 1 << 31, -(1 << 31), (1 << 32) + 1, i64::MAX / 3, -(i64::MAX / 3), i64::MAX, i64::MIN + 1];
        let mut compared = 0;
        for a in edges {
            for b in edges {
                for c in [1, 2, 3, 1000, 1 << 33, i64::MAX] {
                    let exact = (i128::from(a) * i128::from(b)).div_euclid(i128::from(c));
                    if i64::try_from(exact).is_ok() {
                        assert_eq!(mul_div(a, b, c), wide(a, b, c), "{a} * {b} / {c}");
                        compared += 1;
                    }
                }
            }
        }
        assert!(compared > 1000);
    }

    #[test]
    fn mul_div_floors_toward_negative_infinity() {
        assert_eq!(mul_div(7, 1, 2), 3);
        assert_eq!(mul_div(-7, 1, 2), -4);
        assert_eq!(mul_div(i64::MAX, 2, 2), i64::MAX);
    }

    #[test]
    fn ceil_div_rounds_up_and_keeps_exact_quotients() {
        assert_eq!(ceil_div(0, 7), 0);
        assert_eq!(ceil_div(1, 7), 1);
        assert_eq!(ceil_div(14, 7), 2);
        assert_eq!(ceil_div(15, 7), 3);
        assert_eq!(ceil_div(i64::MAX, 1), i64::MAX);
    }

    #[test]
    fn permille_clamps() {
        assert_eq!(Permille::new(-5).get(), 0);
        assert_eq!(Permille::new(1234).get(), 1000);
        assert_eq!(mul_pm(250, Permille::new(500)), 125);
    }

    #[test]
    fn deserialization_preserves_numeric_invariants() {
        use serde::de::value::{Error, I16Deserializer, U16Deserializer};
        assert!(Permille::deserialize(U16Deserializer::<Error>::new(1001)).is_err());
        assert_eq!(Permille::deserialize(U16Deserializer::<Error>::new(1000)).unwrap(), Permille::ONE);
        assert!(Signed::deserialize(I16Deserializer::<Error>::new(-1001)).is_err());
        assert!(Signed::deserialize(I16Deserializer::<Error>::new(1001)).is_err());
        assert_eq!(Signed::deserialize(I16Deserializer::<Error>::new(-1000)).unwrap().get(), -1000);
    }

    #[test]
    fn curve_interpolates_and_clamps() {
        let c = Curve::new(&[(-300, 1000), (0, 800), (200, 100), (400, 0)]).unwrap();
        assert_eq!(c.eval(-1000), 1000);
        assert_eq!(c.eval(0), 800);
        assert_eq!(c.eval(100), 450);
        assert_eq!(c.eval(1000), 0);
    }

    #[test]
    fn curve_rejects_bad_points() {
        assert!(Curve::new(&[(0, 0)]).is_none());
        assert!(Curve::new(&[(0, 0), (0, 1)]).is_none());
    }
}
