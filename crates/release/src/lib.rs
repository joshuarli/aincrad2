//! Validated immutable release artifacts shared by compilers and consumers.
mod error;
mod diff;
pub use diff::{diff, Change, DefinitionChanges, ReleaseDiff};
mod json;
mod links;
mod loader;
mod presentation;
mod schema;
#[cfg(test)]
mod tests;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../tools/engine_identity.rs"]
mod engine_identity_tests;

pub use error::ReleaseError;
pub use links::{check_world_battle_links, validate_world_battle};
pub use loader::{inspect, load, DecodeUsage, InspectedRelease, LoadedPacks, LoadedRelease};
pub use schema::*;
pub(crate) use json::strict_json;
#[cfg(test)]
pub(crate) use loader::{check_roster, read_payload};
pub use json::{canonical_json, decode_json};

pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
pub const MAX_JSON_PAYLOAD_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_PACK_BYTES: u64 = 32 * 1024 * 1024;
pub const MAX_TOTAL_PAYLOAD_BYTES: u64 = 128 * 1024 * 1024;
pub const DECODE_LIMITS: a2_base::decode::DecodeLimits = a2_base::decode::DecodeLimits {
    max_container_items: 65_536,
    max_total_items: 2_000_000,
    max_string_bytes: 64 * 1024 * 1024,
    max_depth: 128,
};
pub(crate) fn payload_limit(role: PayloadRole) -> u64 {
    match role { PayloadRole::BuildInputs | PayloadRole::EffectiveCalibration => MAX_JSON_PAYLOAD_BYTES, _ => MAX_PACK_BYTES }
}
