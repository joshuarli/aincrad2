//! Quality bounds shared by world and battle narration checks.

/// Tellings of the fights a world keeps recall something known from before the fight
/// (a companion, a maker, an old wound) in at least this share of them, permille.
pub const CALLBACK_SHARE: u64 = 300;

/// Distinct beat kinds (phrase keys, a storylet's `present` key among them) the corpus must show.
pub const BEAT_KINDS: usize = 8;

/// Sentences of one full-tier narration that repeat an earlier one stay under this share, permille.
pub const REPEATED_SHARE: usize = 100;
