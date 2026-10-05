//! Typed identifiers. Every persistent thing has one; nothing is identified by
//! a string at runtime.
//!
//! - **Content IDs** (`u16`) are dense within a pack, assigned by Cardinal in
//!   deterministic source order and valid only for that content fingerprint.
//! - **Runtime IDs** (`u32`) are allocated from monotonic counters in the world
//!   and never reused.

/// Declares a transparent, ordered newtype ID. Local to this crate on purpose:
/// all IDs live here so every crate shares them, and the macro's `codegen`
/// feature gate only means something inside `a2-base`.
///
/// IDs serialize as their bare integer (JSON `17`, TypeScript branded `number`).
macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident($repr:ty)) => {
        $(#[$meta])*
        #[derive(
            Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
            serde::Serialize, serde::Deserialize,
        )]
        #[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        #[serde(transparent)]
        #[repr(transparent)]
        pub struct $name(pub $repr);

        impl $name {
            /// Index into the entity table this ID belongs to.
            #[inline]
            pub const fn index(self) -> usize {
                self.0 as usize
            }
        }
    };
}

// ── content IDs (u16, from ids.lock) ──────────────────────────────────────────
define_id!(LocationId(u16));
define_id!(EdgeId(u16));
define_id!(MonsterId(u16));
define_id!(EncounterTableId(u16));
define_id!(BossId(u16));
define_id!(ItemKindId(u16));
define_id!(VerbId(u16));
define_id!(QuestId(u16));
define_id!(SkillId(u16));
define_id!(FactKindId(u16));
define_id!(GoalKindId(u16));
define_id!(CareerId(u16));
define_id!(MethodId(u16));
define_id!(ConsiderationId(u16));
define_id!(CurveId(u16));
define_id!(ChronicleKindId(u16));
define_id!(NameId(u16));
define_id!(TraitId(u16));
define_id!(MemoryKindId(u16));
define_id!(PatternId(u16));
define_id!(VendorId(u16));
define_id!(TavernId(u16));
define_id!(RelRuleId(u16));
define_id!(DriftRuleId(u16));
define_id!(StoryletId(u16));

// ── runtime IDs (u32, monotonic, never reused) ────────────────────────────────
define_id!(PlayerId(u32));
define_id!(ItemId(u32));
define_id!(PartyId(u32));
define_id!(RaidId(u32));
define_id!(CommitmentId(u32));
define_id!(MessageId(u32));
define_id!(EpisodeId(u32));
define_id!(EventId(u32));
define_id!(FightId(u32));
