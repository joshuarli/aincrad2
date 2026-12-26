//! Native run storage shared by command-line controller adapters.
/// The Cargo profile that built this crate (`release`, `iteration`, `dev`, …). Timing is
/// acceptance evidence only from `release`.
pub const BUILD_PROFILE: &str = env!("A2_BUILD_PROFILE");

// Copies in the static x86-64 build: crabc's in place of musl's, which are slow for a few bytes.
use crabc_memory as _;

/// What the tool commands return: one line of text is all anyone does with an error.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub mod storage;
#[cfg(feature="presentation")]
pub mod report;
pub mod story_cards;
#[cfg(feature="presentation")]
pub mod decisions;
#[cfg(feature="authoring")]
pub mod tuning_catalogue;
pub mod ready;
pub mod research;
pub mod weekly;

#[cfg(test)]
pub(crate) mod test_support;

#[cfg(test)]
mod recruitment_tests;

// The build script cannot run its own tests; they run with this crate's.
#[cfg(test)]
#[path = "../build_profile.rs"]
mod build_profile;

#[cfg(test)]
mod copies {
    //! The static x86-64 build takes its `memcpy` and `memmove` from `crabc-memory`.
    use std::hint::black_box;

    fn pattern(len: usize) -> Vec<u8> { (0..len).map(|at| (at * 31 + at / 256) as u8).collect() }

    #[test]
    fn a_copy_of_any_length_moves_exactly_its_bytes() {
        let source = pattern(700);
        for len in (0..=600).chain([4095, 4096, 4097]) {
            let source = if len > 600 { &pattern(len + 64) } else { &source };
            for (from, to) in [(0, 0), (1, 0), (0, 1), (7, 33)] {
                let mut target = vec![0xAA; len + 70];
                target[to..to + black_box(len)].copy_from_slice(&source[from..from + len]);
                assert!(target[..to].iter().chain(&target[to + len..]).all(|byte| *byte == 0xAA), "{len} bytes from {from} to {to} spill");
                assert_eq!(target[to..to + len], source[from..from + len], "{len} bytes from {from} to {to}");
            }
        }
    }

    #[test]
    fn a_move_onto_itself_reads_before_it_writes() {
        for len in (0..=600).chain([4095, 4096, 4097]) {
            for shift in [1, 3, 8, 17, 31, 32, 33, 64, 100, 127, 128, 129, 300] {
                let before = pattern(len + shift);
                let mut up = before.clone();
                up.copy_within(..black_box(len), shift);
                assert_eq!(up[shift..], before[..len], "{len} bytes up by {shift}");
                let mut down = before.clone();
                down.copy_within(shift..shift + black_box(len), 0);
                assert_eq!(down[..len], before[shift..], "{len} bytes down by {shift}");
            }
        }
    }
}
