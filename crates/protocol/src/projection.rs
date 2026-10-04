//! The renderer's view of the world: flat `u32` rows the simulation writes and
//! the browser reads directly out of WASM memory (zero-copy typed-array views),
//! then uploads to GPU buffers.
//!
//! This layout is a contract. `make codegen` emits the same constants as
//! TypeScript (`web/packages/protocol/src/generated/projection.ts`). Append new
//! fields at the end and bump [`PROJECTION_VERSION`]; never reorder.

/// Version of the projection layout.
pub const PROJECTION_VERSION: u32 = 1;

/// One row per player, `PLAYER_STRIDE` `u32`s wide.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum PlayerField {
    /// `PlayerId`
    Id = 0,
    /// `LocationId` the player is at, or departed from while travelling.
    Location = 1,
    /// `LocationId` being travelled to, or `NONE`.
    Destination = 2,
    /// Index of the current action verb in the content verb table, or `NONE`.
    Verb = 3,
    /// `SimTime` the current episode started.
    EpisodeStart = 4,
    /// `SimTime` the current episode ends.
    EpisodeEnd = 5,
    /// `PartyId` or `NONE`.
    Party = 6,
    /// Bit flags: see [`flags`].
    Flags = 7,
}

pub const PLAYER_FIELDS: [(&str, PlayerField); 8] = [
    ("id", PlayerField::Id),
    ("location", PlayerField::Location),
    ("destination", PlayerField::Destination),
    ("verb", PlayerField::Verb),
    ("episodeStart", PlayerField::EpisodeStart),
    ("episodeEnd", PlayerField::EpisodeEnd),
    ("party", PlayerField::Party),
    ("flags", PlayerField::Flags),
];

pub const PLAYER_STRIDE: usize = PLAYER_FIELDS.len();

/// Sentinel for "no value".
pub const NONE: u32 = u32::MAX;

/// Bits of [`PlayerField::Flags`].
pub mod flags {
    pub const ALIVE: u32 = 1 << 0;
    pub const EXTERNAL: u32 = 1 << 1;
    pub const IN_RAID: u32 = 1 << 2;
    /// Bits 8..=10: HP band 0 (critical) ..= 4 (full).
    pub const HP_BAND_SHIFT: u32 = 8;
    pub const HP_BAND_MASK: u32 = 0b111 << HP_BAND_SHIFT;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_dense_and_ordered() {
        for (i, (_, f)) in PLAYER_FIELDS.iter().enumerate() {
            assert_eq!(*f as usize, i);
        }
    }
}
