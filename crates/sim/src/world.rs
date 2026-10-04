//! The single owner of all causal state.

use a2_base::SimTime;
use a2_content::Content;
use serde::{Deserialize, Serialize};

/// M0 skeleton: identity of the run and the clock. Entities, the event queue
/// and the chronicle arrive with M0's scheduler work (architecture.md §2–3).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    pub content_fp: [u8; 32],
    pub time: SimTime,
    pub seq: u64,
}

impl World {
    pub fn new(content: &Content, seed: u64) -> World {
        World {
            seed,
            content_fp: content.fingerprint(),
            time: SimTime::ZERO,
            seq: 0,
        }
    }

    /// `blake3(postcard(World))` — the determinism fingerprint of a run state.
    pub fn hash(&self) -> [u8; 32] {
        let bytes = postcard::to_allocvec(self).expect("world serialization cannot fail");
        *blake3::hash(&bytes).as_bytes()
    }
}

/// Lowercase hex, for logs and golden files.
pub fn hex(bytes: &[u8; 32]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(64);
    for b in bytes {
        s.push(char::from(DIGITS[usize::from(b >> 4)]));
        s.push(char::from(DIGITS[usize::from(b & 0xf)]));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_hash() {
        let c = Content::empty("test");
        assert_eq!(World::new(&c, 42).hash(), World::new(&c, 42).hash());
        assert_ne!(World::new(&c, 42).hash(), World::new(&c, 43).hash());
    }
}
