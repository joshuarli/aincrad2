//! Typed identifiers. Every persistent thing has one; nothing is identified by
//! a string at runtime.
//!
//! - **Content IDs** (`u16`) are dense within a pack, assigned by Cardinal in
//!   deterministic source order and valid only for that content fingerprint.
//! - **Runtime IDs** (`u32`) are allocated from monotonic counters in the world
//!   and never reused.

/// Declares a transparent, ordered newtype ID. Local to this crate on purpose:
/// all IDs live here so every crate shares them.
///
/// IDs serialize as their bare integer (JSON `17`).
macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident($repr:ty)) => {
        $(#[$meta])*
        #[derive(
            Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
            serde::Serialize, serde::Deserialize,
        )]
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

thread_local! { static EVENTS_HELD_WALK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Whether this thread is walking a world to find the events its state holds: an `EventId` then serializes as a newtype
/// named `EventId`, so a walker can tell it from any other integer, and the chronicle itself serializes as nothing.
pub fn events_held_walk() -> bool { EVENTS_HELD_WALK.with(|walking| walking.get()) }
pub fn walking_events_held<R>(walk: impl FnOnce() -> R) -> R {
    EVENTS_HELD_WALK.with(|walking| walking.set(true));
    let result = walk();
    EVENTS_HELD_WALK.with(|walking| walking.set(false));
    result
}

/// An event ID: a bare integer to every serializer except a walk for the events a world holds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, serde::Deserialize)]
#[serde(transparent)]
#[repr(transparent)]
pub struct EventId(pub u32);
impl EventId {
    /// Index into the entity table this ID belongs to.
    #[inline]
    pub const fn index(self) -> usize { self.0 as usize }
}
impl serde::Serialize for EventId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if events_held_walk() { serializer.serialize_newtype_struct("EventId", &self.0) } else { serializer.serialize_u32(self.0) }
    }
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
define_id!(DeedKindId(u16));
define_id!(IncidentKindId(u16));
define_id!(ImpressionId(u16));
define_id!(FortuneKindId(u16));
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
define_id!(MomentId(u16));
define_id!(ConditionId(u16));
define_id!(HabitId(u16));
define_id!(ScaleId(u16));
define_id!(BackgroundId(u16));
define_id!(WeaponTypeId(u16));
define_id!(ComfortFoodId(u16));
define_id!(CastId(u16));
define_id!(WaterId(u16));
define_id!(GameId(u16));
define_id!(RecipeId(u16));
define_id!(ChestId(u16));
define_id!(
    /// One trap set in a place.
    TrapId(u16)
);
define_id!(
    /// One hidden room off a place.
    RoomId(u16)
);
define_id!(DwellingId(u16));
define_id!(VistaId(u16));
define_id!(FeastDayId(u16));
define_id!(ErrandId(u16));
define_id!(PastimeId(u16));
define_id!(GroupNameId(u16));
define_id!(StressCauseId(u16));
define_id!(NerveEntryId(u16));
define_id!(
    /// One kind of thing that is sown and grown in a garden, named for what it yields.
    CropId(u16)
);
define_id!(
    /// One bed of ground that a crop can stand in: a dwelling's garden or a town allotment.
    PlotId(u16)
);
define_id!(
    /// One kind of ground a plot can be.
    SoilId(u16)
);

// ── runtime IDs (u32, monotonic, never reused) ────────────────────────────────
define_id!(PlayerId(u32));
define_id!(PostingId(u32));
define_id!(ItemId(u32));
define_id!(GroupId(u32));
define_id!(PartyId(u32));
define_id!(RaidId(u32));
define_id!(CommitmentId(u32));
define_id!(MarriageId(u32));
define_id!(MessageId(u32));
define_id!(EpisodeId(u32));
define_id!(FightId(u32));
define_id!(WorkBoutId(u32));
define_id!(
    /// One group's outing beyond a safe place.
    ExpeditionId(u32)
);
define_id!(LotId(u32));
