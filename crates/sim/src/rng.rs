//! Random streams for the simulation: [`a2_base::rng`] keyed by purpose.

use a2_base::rng::Pcg32;

pub use a2_base::rng::RngTag;

/// Opens the stream for `(seed, tag, a, b)`; `a`/`b` are usually entity and episode IDs.
#[inline]
pub fn stream(seed: u64, tag: RngTag, a: u64, b: u64) -> Pcg32 {
    a2_base::rng::stream(seed, tag as u64, a, b)
}
