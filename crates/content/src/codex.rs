//! The codex pack: what is said of the world's things, and what its living things eat.
//!
//! Nothing in the simulation reads it. It is compiled apart from the world pack so
//! that rewriting a description never changes the fingerprint a run is replayed
//! under, and it carries the fingerprint of the world pack its names were resolved
//! against, since ids differ from one world pack to the next.

use a2_base::ids::{ItemKindId, LocationId, MonsterId};
use serde::{Deserialize, Serialize};

pub const CODEX_FORMAT: u32 = 4;
const CODEX_MAGIC: [u8; 4] = *b"A2CX";

/// Something a creature eats that the world pack has no entry for: a grass, a reed bed,
/// the mice of a hedge, a farm's sheep, what a kill leaves.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FodderDef { pub name: String, pub says: String }

/// What a creature feeds on.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Eaten {
    Creature(MonsterId),
    /// A thing of the world pack that is also food in the wild: a fish, a fruit, a root.
    Item(ItemKindId),
    /// An index into [`Lore::fodder`].
    Fodder(u16),
}

/// `says` is how the kind looks and lives; `sign` is what it leaves that a careful
/// person could read before meeting it. `eats_nothing` is said of a made or dead thing
/// that feeds on nothing, to tell it from a creature whose food nobody has written
/// down; it is never set beside a nonempty `eats`.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CreatureLore { pub monster: MonsterId, pub says: String, pub sign: Option<String>, pub eats: Vec<Eaten>, pub eats_nothing: bool }

/// The small pictures of things and creatures: static WebP files, each held once however
/// many things share it. `items` and `creatures` list, in ascending id order, the things
/// that have a picture and the index into `images` of theirs; a thing with no file has none.
/// `images` is in the order the lists first use them.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Icons {
    pub images: Vec<IconImage>,
    pub items: Vec<(ItemKindId, u16)>,
    pub creatures: Vec<(MonsterId, u16)>,
}

/// One WebP file. The bytes are written as a byte string, not a list of numbers, so that
/// decoding charges them to the byte budget and not to the item budget.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct IconImage { #[serde(with = "byte_string")] pub webp: Vec<u8> }

mod byte_string {
    use serde::{Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> { serializer.serialize_bytes(bytes) }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        struct Bytes;
        impl de::Visitor<'_> for Bytes {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str("a byte string") }
            fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Vec<u8>, E> { Ok(value.to_vec()) }
            fn visit_byte_buf<E: de::Error>(self, value: Vec<u8>) -> Result<Vec<u8>, E> { Ok(value) }
        }
        deserializer.deserialize_byte_buf(Bytes)
    }
}

/// Each list is in ascending id order and holds an id at most once; `fodder` is in
/// source order.
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Lore {
    pub items: Vec<(ItemKindId, String)>,
    pub places: Vec<(LocationId, String)>,
    pub creatures: Vec<CreatureLore>,
    pub fodder: Vec<FodderDef>,
    pub icons: Icons,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CodexPack { pub world_fingerprint: [u8; 32], pub lore: Lore }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodexLoadError {
    NotACodexPack,
    Truncated,
    Decode,
    Limit(a2_base::decode::LimitExceeded),
    TrailingBytes { remaining: usize },
    Format { found: u32, expected: u32 },
    WorldFingerprint,
}

impl core::fmt::Display for CodexLoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotACodexPack => write!(f, "not an aincrad2 codex pack (bad magic)"),
            Self::Truncated => write!(f, "codex pack header is truncated"),
            Self::Limit(error) => write!(f, "pack decode limit: {error}"),
            Self::TrailingBytes { remaining } => write!(f, "pack has {remaining} trailing bytes"),
            Self::Decode => write!(f, "codex pack decode error"),
            Self::Format { found, expected } => write!(f, "codex pack format {found}, expected {expected}"),
            Self::WorldFingerprint => write!(f, "codex pack was compiled against a different world pack fingerprint"),
        }
    }
}

impl std::error::Error for CodexLoadError {}

impl CodexPack {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&CODEX_MAGIC);
        bytes.extend_from_slice(&CODEX_FORMAT.to_le_bytes());
        bytes.extend_from_slice(&self.world_fingerprint);
        bytes.extend_from_slice(&postcard::to_allocvec(&self.lore).expect("codex pack serialization is infallible"));
        bytes
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CodexLoadError> {
        Self::from_bytes_bounded(bytes, &mut a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED))
    }

    /// Decodes one complete pack while charging the caller's shared allocation budget.
    pub fn from_bytes_bounded(bytes: &[u8], budget: &mut a2_base::decode::DecodeBudget) -> Result<Self, CodexLoadError> {
        if bytes.get(..4) != Some(&CODEX_MAGIC) { return Err(CodexLoadError::NotACodexPack); }
        let version = bytes.get(4..8).and_then(|slice| slice.try_into().ok()).map(u32::from_le_bytes).ok_or(CodexLoadError::Truncated)?;
        if version != CODEX_FORMAT { return Err(CodexLoadError::Format { found: version, expected: CODEX_FORMAT }); }
        let world_fingerprint = bytes.get(8..40).ok_or(CodexLoadError::Truncated)?.try_into().map_err(|_| CodexLoadError::Truncated)?;
        let mut decoder = postcard::Deserializer::from_bytes(&bytes[40..]);
        let lore = a2_base::decode::bounded(&mut decoder, budget).map_err(|_| match budget.failure() {
            Some(limit) => CodexLoadError::Limit(limit),
            None => CodexLoadError::Decode,
        })?;
        let remaining = decoder.finalize().map_err(|_| CodexLoadError::Decode)?;
        if !remaining.is_empty() { return Err(CodexLoadError::TrailingBytes { remaining: remaining.len() }); }
        Ok(Self { world_fingerprint, lore })
    }

    pub fn fingerprint(&self) -> [u8; 32] { *blake3::hash(&self.to_bytes()).as_bytes() }

    pub fn check_world(&self, fingerprint: &[u8; 32]) -> Result<(), CodexLoadError> {
        if &self.world_fingerprint == fingerprint { Ok(()) } else { Err(CodexLoadError::WorldFingerprint) }
    }

    pub fn item(&self, item: ItemKindId) -> Option<&str> {
        self.lore.items.binary_search_by_key(&item, |(id, _)| *id).ok().map(|at| self.lore.items[at].1.as_str())
    }

    pub fn place(&self, place: LocationId) -> Option<&str> {
        self.lore.places.binary_search_by_key(&place, |(id, _)| *id).ok().map(|at| self.lore.places[at].1.as_str())
    }

    pub fn creature(&self, monster: MonsterId) -> Option<&CreatureLore> {
        self.lore.creatures.binary_search_by_key(&monster, |lore| lore.monster).ok().map(|at| &self.lore.creatures[at])
    }

    /// The index into [`Icons::images`] of an item's picture.
    pub fn item_icon(&self, item: ItemKindId) -> Option<u16> {
        self.lore.icons.items.binary_search_by_key(&item, |(id, _)| *id).ok().map(|at| self.lore.icons.items[at].1)
    }

    /// The index into [`Icons::images`] of a creature's picture.
    pub fn creature_icon(&self, monster: MonsterId) -> Option<u16> {
        self.lore.icons.creatures.binary_search_by_key(&monster, |(id, _)| *id).ok().map(|at| self.lore.icons.creatures[at].1)
    }

    /// The creatures that feed on `prey`, in ascending id order.
    pub fn eaters(&self, prey: Eaten) -> impl Iterator<Item = MonsterId> + '_ {
        self.lore.creatures.iter().filter(move |lore| lore.eats.contains(&prey)).map(|lore| lore.monster)
    }
}

#[cfg(test)]
mod strict_decode_tests {
    use super::*;

    #[test]
    fn trailing_pack_bytes_are_rejected() {
        let pack = CodexPack { world_fingerprint: [0; 32], lore: Lore::default() };
        let mut bytes = pack.to_bytes();
        bytes.push(0);
        assert!(matches!(CodexPack::from_bytes(&bytes), Err(CodexLoadError::TrailingBytes { remaining: 1 })));
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(matches!(CodexPack::from_bytes_bounded(&bytes, &mut budget), Err(CodexLoadError::TrailingBytes { remaining: 1 })));
    }
    #[test]
    fn bounded_pack_decoding_enforces_limits() {
        let bytes = CodexPack { world_fingerprint: [0; 32], lore: Lore::default() }.to_bytes();
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(CodexPack::from_bytes_bounded(&bytes, &mut budget).is_ok());
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits { max_depth: 0, ..a2_base::decode::DecodeLimits::UNLIMITED });
        assert!(matches!(CodexPack::from_bytes_bounded(&bytes, &mut budget), Err(CodexLoadError::Limit(limit)) if limit.kind == a2_base::decode::LimitKind::Depth));
    }

}
