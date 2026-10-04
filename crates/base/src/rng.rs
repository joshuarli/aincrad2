//! Deterministic, keyed random streams.
//!
//! Every draw comes from a stream keyed by `(seed, purpose, a, b)`, so adding a
//! draw in one system never shifts the draws of another (common random numbers
//! for A/B experiments). The generator is PCG32 (O'Neill), implemented here so
//! its output can never change under a dependency upgrade.

use crate::fixed::Permille;

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 finalizer applied to `x + GOLDEN`: the first output of a
/// SplitMix64 generator whose state is `x`.
#[inline]
pub const fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(GOLDEN);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Derives the key of a stream. `tag` names the purpose (the simulation's
/// `RngTag` enum, as an integer); `a` and `b` are usually entity and episode IDs.
#[inline]
pub const fn stream_key(seed: u64, tag: u64, a: u64, b: u64) -> u64 {
    seed ^ splitmix64(tag) ^ splitmix64(a).rotate_left(17) ^ splitmix64(b).rotate_left(41)
}

/// Opens a stream.
#[inline]
pub fn stream(seed: u64, tag: u64, a: u64, b: u64) -> Pcg32 {
    let key = stream_key(seed, tag, a, b);
    Pcg32::new(key, splitmix64(key))
}

/// PCG-XSH-RR 64/32.
#[derive(Clone, Debug)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    const MULT: u64 = 6_364_136_223_846_793_005;

    /// Same seeding procedure as the reference `pcg32_srandom_r`.
    pub fn new(init_state: u64, init_seq: u64) -> Pcg32 {
        let mut rng = Pcg32 {
            state: 0,
            inc: (init_seq << 1) | 1,
        };
        rng.next_u32();
        rng.state = rng.state.wrapping_add(init_state);
        rng.next_u32();
        rng
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(Self::MULT).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// True with probability `p / 1000`.
    #[inline]
    pub fn roll(&mut self, p: Permille) -> bool {
        ((u64::from(self.next_u32()) * 1000) >> 32) < u64::from(p.get())
    }

    /// Uniform in `lo..hi` (Lemire's method with rejection). `lo < hi`.
    pub fn range(&mut self, lo: u32, hi: u32) -> u32 {
        assert!(lo < hi, "empty range");
        let span = hi - lo;
        let threshold = span.wrapping_neg() % span;
        loop {
            let m = u64::from(self.next_u32()) * u64::from(span);
            if (m as u32) >= threshold {
                return lo + (m >> 32) as u32;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_reference_vector() {
        assert_eq!(splitmix64(0), 0xe220_a839_7b1d_cdaf);
    }

    #[test]
    fn pcg32_reference_vector() {
        // pcg32-demo: srandom(42, 54)
        let mut r = Pcg32::new(42, 54);
        let got: Vec<u32> = (0..6).map(|_| r.next_u32()).collect();
        assert_eq!(
            got,
            [
                0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e
            ]
        );
    }

    #[test]
    fn streams_are_independent_and_stable() {
        let a1 = stream(1, 3, 10, 0).next_u32();
        let a2 = stream(1, 3, 10, 0).next_u32();
        let b = stream(1, 3, 11, 0).next_u32();
        assert_eq!(a1, a2);
        assert_ne!(a1, b);
    }

    #[test]
    fn range_stays_in_bounds() {
        let mut r = stream(7, 1, 2, 3);
        for _ in 0..10_000 {
            let v = r.range(5, 12);
            assert!((5..12).contains(&v));
        }
    }
}
