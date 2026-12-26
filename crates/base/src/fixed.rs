//! Fixed-point and integer helpers. All rounding is floor rounding.
//!
//! There are no floats anywhere in the simulation. Non-linear shapes are
//! authored as piecewise-linear [`Curve`]s in content.

use serde::{Deserialize, Serialize};

/// 0..=1000. Probabilities, confidence, trait values, skill proficiency.
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize,
)]
#[serde(transparent)]
pub struct Permille(u16);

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
#[serde(transparent)]
pub struct Signed(i16);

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
#[serde(transparent)]
pub struct Score(pub i32);

impl core::ops::Add for Score {
    type Output = Score;
    #[inline]
    fn add(self, rhs: Score) -> Score {
        Score(self.0.saturating_add(rhs.0))
    }
}

/// `floor(a * b / c)` for an i64 product and a positive divisor.
/// Panics if the product exceeds i64 or the divisor is not positive.
#[inline]
pub fn mul_div(a: i64, b: i64, c: i64) -> i64 {
    assert!(c > 0, "mul_div divisor must be positive");
    // div_euclid with a positive divisor is floor division
    a.checked_mul(b).expect("mul_div product overflows i64").div_euclid(c)
}

/// `floor(a * b / c)` with a full signed 64-bit input product.
/// Panics unless the divisor is positive and the quotient fits i64.
#[inline]
pub fn mul_div_wide(a:i64,b:i64,c:i64)->i64 {
    try_mul_div_wide(a,b,c).expect("mul_div_wide quotient overflows i64")
}

/// The wide floor quotient with a checked result for fallible report generation.
/// Panics unless the divisor is positive; returns an error if the quotient exceeds i64.
#[inline]
pub fn try_mul_div_wide(a:i64,b:i64,c:i64)->Result<i64,core::num::TryFromIntError> {
    assert!(c>0,"mul_div_wide divisor must be positive");
    // Every i64 product fits i128, including MIN * MIN; positive division cannot overflow.
    i64::try_from((i128::from(a)*i128::from(b)).div_euclid(i128::from(c)))
}

/// A wide floor quotient whose positive divisor can use the complete u64 domain.
/// Population-weighted wallet sums exceed i64 while their inequality ratio fits.
/// Panics if the divisor is zero or the quotient exceeds i64.
#[inline]
pub fn mul_div_wide_u64(a:i64,b:i64,c:u64)->i64 {
    assert!(c>0,"mul_div_wide_u64 divisor must be positive");
    i64::try_from((i128::from(a)*i128::from(b)).div_euclid(i128::from(c))).expect("mul_div_wide_u64 quotient overflows i64")
}

/// `ceil(a / b)` for a non-negative `a` and a positive `b`. Durations use this so
/// a positive amount of work never rounds down to zero time.
#[inline]
pub fn ceil_div(a: i64, b: i64) -> i64 {
    assert!(a >= 0 && b > 0, "ceil_div needs a non-negative dividend and a positive divisor");
    a.div_euclid(b) + i64::from(a.rem_euclid(b) != 0)
}

/// Unsigned durations round upward without forming the overflowing sum `a + b - 1`.
#[inline]
pub fn ceil_div_u64(a:u64,b:u64)->u64 {
    assert!(b>0,"ceil_div_u64 divisor must be positive");
    a/b+u64::from(a%b!=0)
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
/// clamped at both ends. Every interior interpolation product must fit in i64.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub struct Curve {
    points: [(i32, i32); Curve::MAX_POINTS],
    len: u8,
}

impl<'de> Deserialize<'de> for Curve {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        #[derive(Deserialize)]
        struct EncodedCurve {points:[(i32,i32);Curve::MAX_POINTS],len:u8}
        let encoded=EncodedCurve::deserialize(deserializer)?;
        let len=usize::from(encoded.len);
        if len>Curve::MAX_POINTS||!Curve::valid_points(&encoded.points[..len]) {
            return Err(serde::de::Error::custom("curve needs 2..=8 ascending points and i64 interior segment products"));
        }
        Ok(Self {points:encoded.points,len:encoded.len})
    }
}

impl Curve {
    pub const MAX_POINTS: usize = 8;

    // Only interior x values multiply a segment's slope; endpoint queries clamp.
    fn valid_points(points:&[(i32,i32)])->bool {
        (2..=Self::MAX_POINTS).contains(&points.len())&&points.windows(2).all(|pair| {
            let span=i64::from(pair[1].0)-i64::from(pair[0].0);
            let rise=i64::from(pair[1].1)-i64::from(pair[0].1);
            span>0&&rise.checked_mul(span-1).is_some()
        })
    }

    /// Returns `None` unless 2..=8 ascending points have i64 interior products.
    pub fn new(pts: &[(i32, i32)]) -> Option<Curve> {
        if !Self::valid_points(pts) {
            return None;
        }
        let mut points = [(0, 0); Self::MAX_POINTS];
        points[..pts.len()].copy_from_slice(pts);
        Some(Curve {
            points,
            len: pts.len() as u8,
        })
    }

    /// Authored points, in ascending input order, excluding unused storage.
    pub fn points(&self) -> &[(i32, i32)] {
        &self.points[..usize::from(self.len)]
    }

    /// The least the curve gives anywhere.
    pub fn least(&self) -> i32 { self.points[..usize::from(self.len)].iter().map(|(_, y)| *y).min().expect("a curve has points") }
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
mod wide_quotient_tests {
    use super::{mul_div_wide, mul_div_wide_u64, try_mul_div_wide};

    #[test]
    fn wide_products_keep_exact_signed_floor_and_quotient_boundaries() {
        let edges=[i64::MIN,i64::MIN+1,-1_000_001,-1000,-7,-1,0,1,7,1000,1_000_001,i64::MAX-1,i64::MAX];
        for a in edges {for b in edges {for c in [1,2,3,1000,i64::MAX] {
            let exact=(i128::from(a)*i128::from(b)).div_euclid(i128::from(c));
            match i64::try_from(exact) {
                Ok(value)=>assert_eq!(mul_div_wide(a,b,c),value,"{a} * {b} / {c}"),
                Err(_)=>assert!(try_mul_div_wide(a,b,c).is_err(),"{a} * {b} / {c}"),
            }
        }}}
        assert_eq!(mul_div_wide(i64::MIN,i64::MAX,i64::MAX),i64::MIN);
        assert_eq!(mul_div_wide(i64::MAX,i64::MAX,i64::MAX),i64::MAX);
    }

    #[test]
    fn unsigned_wide_divisors_keep_the_full_gini_domain_and_signed_floor() {
        for a in [i64::MIN,-7,-1,0,1,7,i64::MAX] {for b in [-1000,-1,0,1,1000] {for c in [1,2,i64::MAX as u64,i64::MAX as u64+1,u64::MAX] {
            let exact=(i128::from(a)*i128::from(b)).div_euclid(i128::from(c));
            if let Ok(value)=i64::try_from(exact) {assert_eq!(mul_div_wide_u64(a,b,c),value,"{a} * {b} / {c}");}
        }}}
        let n=u64::from(u16::MAX);let sum=n*u64::from(u32::MAX);
        assert_eq!(mul_div_wide_u64(0,1000,n*sum),0);
    }

    #[test]
    fn wide_quotients_reject_nonpositive_divisors() {
        for divisor in [0,-1,i64::MIN] {
            assert!(std::panic::catch_unwind(||mul_div_wide(0,0,divisor)).is_err());
        }
        assert!(std::panic::catch_unwind(||mul_div_wide_u64(0,0,0)).is_err());
    }

    #[test]
    #[should_panic(expected="mul_div_wide quotient overflows i64")]
    fn signed_wide_quotient_rejects_a_result_above_i64() {mul_div_wide(i64::MIN,-1,1);}

    #[test]
    #[should_panic(expected="mul_div_wide_u64 quotient overflows i64")]
    fn unsigned_divisor_rejects_a_result_below_i64() {mul_div_wide_u64(i64::MIN,2,1);}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul_div_agrees_with_the_wide_oracle_for_checked_products() {
        let wide = |a: i64, b: i64, c: i64| i64::try_from((i128::from(a) * i128::from(b)).div_euclid(i128::from(c))).unwrap();
        let edges = [0, 1, -1, 2, -2, 7, -7, 999, 1000, -1000, 1 << 31, -(1 << 31), (1 << 32) + 1, i64::MAX / 3, -(i64::MAX / 3), i64::MAX, i64::MIN + 1];
        let mut compared = 0;
        for a in edges {
            for b in edges {
                for c in [1, 2, 3, 1000, 1 << 33, i64::MAX] {
                    if a.checked_mul(b).is_some() {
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
        assert_eq!(mul_div(i64::MAX, 1, 2), i64::MAX / 2);
        assert_eq!(mul_div(i64::MIN, 1, 1), i64::MIN);
    }

    #[test]
    #[should_panic(expected="mul_div product overflows i64")]
    fn mul_div_rejects_a_product_outside_the_checked_domain() {
        mul_div(i64::MAX,2,2);
    }

    #[test]
    fn mul_div_rejects_nonpositive_divisors() {
        for divisor in [0,-1,i64::MIN] {
            assert!(std::panic::catch_unwind(||mul_div(1,1,divisor)).is_err());
        }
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
    fn unsigned_ceil_div_preserves_the_full_duration_domain() {
        let values=[0,1,2,7,u64::from(u32::MAX),u64::from(u32::MAX)*u64::from(u32::MAX),u64::MAX-1,u64::MAX];
        for a in values {for b in values.into_iter().filter(|b|*b>0) {
            let expected=(u128::from(a)+u128::from(b)-1)/u128::from(b);
            assert_eq!(ceil_div_u64(a,b),u64::try_from(expected).unwrap());
        }}
    }

    #[test]
    #[should_panic(expected="ceil_div_u64 divisor must be positive")]
    fn unsigned_ceil_div_rejects_zero_divisor() {ceil_div_u64(1,0);}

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

#[cfg(test)]
mod curve_product_tests {
    use super::Curve;
    #[test]
    fn constructor_checks_the_largest_interior_product_and_keeps_extreme_endpoints() {
        assert!(Curve::new(&[(i32::MIN,i32::MIN),(i32::MAX,i32::MAX)]).is_none());
        assert!(Curve::new(&[(i32::MIN,-3),(i32::MAX,i32::MAX)]).is_none());
        assert!(Curve::new(&[(i32::MIN,2),(i32::MAX,i32::MIN)]).is_none());
        for points in [[(i32::MIN,-2),(i32::MAX,i32::MAX)],[(i32::MIN,1),(i32::MAX,i32::MIN)],[(i32::MIN,17),(i32::MAX,17)],[(0,i32::MIN),(1,i32::MAX)]] {
            let curve=Curve::new(&points).unwrap();
            assert_eq!(curve.eval(i32::MIN),points[0].1);
            assert_eq!(curve.eval(i32::MAX),points[1].1);
            for x in [points[0].0.saturating_add(1),points[1].0.saturating_sub(1)] {
                if x>points[0].0&&x<points[1].0 {
                    // The oracle floors negative slopes just as interpolation does.
                    let exact=i128::from(points[0].1)+((i128::from(points[1].1)-i128::from(points[0].1))*(i128::from(x)-i128::from(points[0].0))).div_euclid(i128::from(points[1].0)-i128::from(points[0].0));
                    assert_eq!(i128::from(curve.eval(x)),exact);
                }
            }
        }
    }
}
