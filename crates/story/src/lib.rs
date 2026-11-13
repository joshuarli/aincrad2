//! A small, deterministic observer for authored patterns over immutable events.
//!
//! This crate deliberately knows nothing about the world or its controllers. A caller
//! supplies a checked program and a chronologically ordered event stream; recognition
//! returns derived matches that can be discarded and rebuilt.

mod build;
mod card;
mod episode;
mod expr;
mod lint;
mod model;
mod recognize;
#[cfg(test)]
mod episode_tests;
#[cfg(test)]
mod tests;

pub use build::{HistoryLine, Program, ToldLine};
pub use card::{CardPlan, Guard, OutcomeAt, Part, PlannedWhy, StageWhat};
pub use episode::{CardBeat, CardSegs, CardWhy, Facts, Record, Seg, Standing, plain};
pub use model::*;
pub use recognize::{EventSource, WhyNot, recognise, recognise_source, recognise_source_deferred_validation};

/// Why a program was refused, or a chronicle was not one it can read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryError(pub String);

impl core::fmt::Display for StoryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for StoryError {}

pub const STORY_FORMAT: u32 = 9;
const STORY_MAGIC: [u8; 4] = *b"A2ST";

impl StoryPack {
    /// Encodes a program with its world-pack compatibility fingerprint.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&STORY_MAGIC);
        bytes.extend_from_slice(&STORY_FORMAT.to_le_bytes());
        bytes.extend_from_slice(&self.world_fingerprint);
        bytes.extend_from_slice(&postcard::to_allocvec(&self.definition).expect("story pack serialization is infallible"));
        bytes
    }

    /// Decodes only the current story format. Programs are rebuilt against their schemas
    /// after loading so invalid authored data cannot enter recognition.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, StoryLoadError> {
        Self::from_bytes_bounded(bytes, &mut a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED))
    }

    /// Decodes one complete pack while charging the caller's shared allocation budget.
    pub fn from_bytes_bounded(bytes: &[u8], budget: &mut a2_base::decode::DecodeBudget) -> Result<Self, StoryLoadError> {
        if bytes.get(..4) != Some(&STORY_MAGIC) { return Err(StoryLoadError::NotAStoryPack); }
        let version = bytes.get(4..8).and_then(|slice| slice.try_into().ok()).map(u32::from_le_bytes).ok_or(StoryLoadError::Truncated)?;
        if version != STORY_FORMAT { return Err(StoryLoadError::Format { found: version, expected: STORY_FORMAT }); }
        let world_fingerprint = bytes.get(8..40).ok_or(StoryLoadError::Truncated)?.try_into().map_err(|_| StoryLoadError::Truncated)?;
        let mut decoder = postcard::Deserializer::from_bytes(&bytes[40..]);
        let definition = a2_base::decode::bounded(&mut decoder, budget).map_err(|_| match budget.failure() {
            Some(limit) => StoryLoadError::Limit(limit),
            None => StoryLoadError::Decode,
        })?;
        let remaining = decoder.finalize().map_err(|_| StoryLoadError::Decode)?;
        if !remaining.is_empty() { return Err(StoryLoadError::TrailingBytes { remaining: remaining.len() }); }
        Ok(Self { world_fingerprint, definition })
    }

    /// The pack's program, checked and planned. A pack that was compiled builds; one read
    /// from disk may have been written by anything.
    pub fn program(&self) -> Result<Program, StoryError> { Program::build(self.definition.clone()) }

    pub fn fingerprint(&self) -> [u8; 32] { *blake3::hash(&self.to_bytes()).as_bytes() }

    pub fn check_world(&self, fingerprint: &[u8; 32]) -> Result<(), StoryLoadError> {
        if &self.world_fingerprint == fingerprint { Ok(()) } else { Err(StoryLoadError::WorldFingerprint) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoryLoadError {
    NotAStoryPack,
    Truncated,
    Decode,
    Limit(a2_base::decode::LimitExceeded),
    TrailingBytes { remaining: usize },
    Format { found: u32, expected: u32 },
    WorldFingerprint,
}

impl core::fmt::Display for StoryLoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotAStoryPack => write!(f, "not an aincrad2 story pack (bad magic)"),
            Self::Truncated => write!(f, "story pack header is truncated"),
            Self::Limit(error) => write!(f, "pack decode limit: {error}"),
            Self::TrailingBytes { remaining } => write!(f, "pack has {remaining} trailing bytes"),
            Self::Decode => write!(f, "story pack decode error"),
            Self::Format { found, expected } => write!(f, "story pack format {found}, expected {expected}"),
            Self::WorldFingerprint => write!(f, "story pack was compiled against a different world pack fingerprint"),
        }
    }
}

impl std::error::Error for StoryLoadError {}

#[cfg(test)]
mod strict_decode_tests {
    use super::*;

    #[test]
    fn trailing_pack_bytes_are_rejected() {
        let pack = StoryPack { world_fingerprint: [0; 32], definition: ProgramDef::default() };
        let mut bytes = pack.to_bytes();
        bytes.push(0);
        assert!(matches!(StoryPack::from_bytes(&bytes), Err(StoryLoadError::TrailingBytes { remaining: 1 })));
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(matches!(StoryPack::from_bytes_bounded(&bytes, &mut budget), Err(StoryLoadError::TrailingBytes { remaining: 1 })));
    }
    #[test]
    fn bounded_pack_decoding_enforces_limits() {
        let bytes = StoryPack { world_fingerprint: [0; 32], definition: ProgramDef::default() }.to_bytes();
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(StoryPack::from_bytes_bounded(&bytes, &mut budget).is_ok());
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits { max_depth: 0, ..a2_base::decode::DecodeLimits::UNLIMITED });
        assert!(matches!(StoryPack::from_bytes_bounded(&bytes, &mut budget), Err(StoryLoadError::Limit(limit)) if limit.kind == a2_base::decode::LimitKind::Depth));
    }

}
