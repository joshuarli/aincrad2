//! Quality bounds shared by world and battle narration checks.

/// A summary of a party fight runs to at most this many sentences.
pub const PARTY_SUMMARY_SENTENCES: usize = 12;

/// Summaries of the fights a world keeps recall something known from before the fight
/// (a companion, a maker, an old wound) in at least this share of them, permille.
pub const CALLBACK_SHARE: u64 = 300;

/// The summaries account for at least this share of the events that belong to beats at
/// or above the pack's beat threshold, permille over the corpus.
pub const SUMMARY_COVERAGE: u64 = 900;

/// Distinct beat kinds (phrase keys, a storylet's `present` key among them) the corpus must show.
pub const BEAT_KINDS: usize = 8;

/// Sentences of one full-tier narration that repeat an earlier one stay under this share, permille.
pub const REPEATED_SHARE: usize = 100;

