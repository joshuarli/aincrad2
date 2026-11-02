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

        impl HoldsIds for $name {
            #[inline]
            fn rewrite_ids<R: Rewrite>(&mut self, _: &R) {}
        }
    };
}

thread_local! { static EVENTS_HELD: std::cell::RefCell<Option<Vec<u32>>> = const { std::cell::RefCell::new(None) }; }
/// Whether this thread is walking a world to find the events its state holds: every `EventId` serialized then is
/// collected, and the chronicle itself serializes as nothing.
pub fn events_held_walk() -> bool { EVENTS_HELD.with(|held| held.borrow().is_some()) }
/// The ids of every `EventId` that `walk` serializes on this thread, with repeats.
pub fn events_held(walk: impl FnOnce()) -> Vec<u32> {
    EVENTS_HELD.with(|held| assert!(held.replace(Some(Vec::new())).is_none(), "a walk for held events does not nest"));
    walk();
    EVENTS_HELD.with(|held| held.take()).expect("the walk's collection is still in place")
}

/// An event ID: a bare integer to every serializer, and collected by a walk for the events a world holds.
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
        EVENTS_HELD.with(|held| if let Some(found) = held.borrow_mut().as_mut() { found.push(self.0) });
        note_minted(*self);
        serializer.serialize_u32(self.0)
    }
}

/// The kinds of runtime id a company mints inside its copy of the world, which the barrier places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Minted { Event, Episode, Fight, Expedition, Item, Lot, WorkBout }
impl Minted { pub const COUNT: usize = 7; }

const PROVISIONAL: u32 = 1 << 31;

/// An id a company may mint in its copy of the world. A provisional one has the top bit set and
/// counts from zero; it is valid only in that copy, until the barrier places it.
pub trait MintedId: Copy + std::fmt::Debug {
    const KIND: Minted;
    fn bits(self) -> u32;
    fn from_bits(bits: u32) -> Self;
    fn provisional(local: u32) -> Self {
        assert!(local < PROVISIONAL, "a company mints fewer than 2^31 {:?} ids in a minute", Self::KIND);
        Self::from_bits(local | PROVISIONAL)
    }
    fn is_provisional(self) -> bool { self.bits() & PROVISIONAL != 0 }
}
impl MintedId for EventId {
    const KIND: Minted = Minted::Event;
    fn bits(self) -> u32 { self.0 }
    fn from_bits(bits: u32) -> Self { Self(bits) }
}

thread_local! { static MINTED_WALK: std::cell::Cell<Option<(u64, u64)>> = const { std::cell::Cell::new(None) }; }
fn note_minted<I: MintedId>(id: I) {
    match MINTED_WALK.with(std::cell::Cell::get) {
        Some((seen, provisional)) => MINTED_WALK.with(|walk| walk.set(Some((seen + 1, provisional + u64::from(id.is_provisional()))))),
        None => assert!(!id.is_provisional(), "provisional {id:?} outlived its minute"),
    }
}
/// Counts the minted ids `walk` serializes on this thread, and how many of them are provisional;
/// outside such a walk, serializing a provisional id panics.
pub fn minted_walk(walk: impl FnOnce()) -> (u64, u64) {
    MINTED_WALK.with(|state| assert!(state.replace(Some((0, 0))).is_none(), "minted walks do not nest"));
    walk();
    MINTED_WALK.with(|state| state.take()).expect("the walk's count is still in place")
}
/// The minted ids the walk on this thread has seen so far, and how many were provisional.
pub fn minted_so_far() -> (u64, u64) { MINTED_WALK.with(std::cell::Cell::get).unwrap_or((0, 0)) }

/// A mapping of minted ids: the barrier's placement of one company's provisional ids, or a test's.
pub trait Rewrite { fn id<I: MintedId>(&self, id: I) -> I; }

/// Where the barrier puts the ids one company minted in its copy of the world: its `n`th
/// provisional id of a kind becomes `first[kind] + n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement { pub first: [u32; Minted::COUNT] }
impl Rewrite for Placement {
    fn id<I: MintedId>(&self, id: I) -> I {
        if !id.is_provisional() { return id; }
        let placed = self.first[I::KIND as usize].checked_add(id.bits() & !PROVISIONAL).filter(|bits| *bits < PROVISIONAL);
        I::from_bits(placed.unwrap_or_else(|| panic!("{:?} ids stay under 2^31", I::KIND)))
    }
}

/// State that may hold minted ids, which the barrier rewrites from provisional to placed.
/// Map keys are not rewritten by the container impls; a map keyed by minted ids rewrites them itself.
pub trait HoldsIds {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R);
}
impl HoldsIds for EventId {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { *self = rewrite.id(*self); }
}
impl<T: HoldsIds> HoldsIds for Option<T> {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { if let Some(value) = self { value.rewrite_ids(rewrite); } }
}
impl<T: HoldsIds> HoldsIds for Vec<T> {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { for value in self { value.rewrite_ids(rewrite); } }
}
impl<T: HoldsIds> HoldsIds for std::collections::VecDeque<T> {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { for value in self { value.rewrite_ids(rewrite); } }
}
impl<T: HoldsIds, const N: usize> HoldsIds for [T; N] {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { for value in self { value.rewrite_ids(rewrite); } }
}
impl<T: HoldsIds> HoldsIds for Box<T> {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { (**self).rewrite_ids(rewrite); }
}
impl<K, V: HoldsIds> HoldsIds for std::collections::BTreeMap<K, V> {
    fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { for value in self.values_mut() { value.rewrite_ids(rewrite); } }
}
/// Implements `HoldsIds` for a struct by rewriting the named fields, the ones that may hold minted ids.
#[macro_export]
macro_rules! holds_ids {
    ($kind:ty { $($field:ident),* $(,)? }) => {
        impl $crate::ids::HoldsIds for $kind {
            fn rewrite_ids<R: $crate::ids::Rewrite>(&mut self, rewrite: &R) {
                $($crate::ids::HoldsIds::rewrite_ids(&mut self.$field, rewrite);)*
            }
        }
    };
}
macro_rules! holds_no_ids {
    ($($kind:ty),* $(,)?) => { $(impl HoldsIds for $kind { #[inline] fn rewrite_ids<R: Rewrite>(&mut self, _: &R) {} })* };
}
holds_no_ids!(bool, u8, u16, u32, u64, i8, i16, i32, i64, usize, String, crate::SimTime);
macro_rules! tuple_holds_ids {
    ($($name:ident),+) => {
        impl<$($name: HoldsIds),+> HoldsIds for ($($name,)+) {
            #[allow(non_snake_case)]
            fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { let ($($name,)+) = self; $($name.rewrite_ids(rewrite);)+ }
        }
    };
}
tuple_holds_ids!(A, B);
tuple_holds_ids!(A, B, C);
tuple_holds_ids!(A, B, C, D);

/// Declares a runtime id a company may mint: like `define_id!`, but serializing a provisional one
/// outside a minted walk panics, and the barrier rewrites it.
macro_rules! define_minted_id {
    ($(#[$meta:meta])* $name:ident, $kind:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, serde::Deserialize)]
        #[serde(transparent)]
        #[repr(transparent)]
        pub struct $name(pub u32);
        impl $name {
            /// Index into the entity table this ID belongs to.
            #[inline]
            pub const fn index(self) -> usize { self.0 as usize }
        }
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                note_minted(*self);
                serializer.serialize_u32(self.0)
            }
        }
        impl MintedId for $name {
            const KIND: Minted = Minted::$kind;
            fn bits(self) -> u32 { self.0 }
            fn from_bits(bits: u32) -> Self { Self(bits) }
        }
        impl HoldsIds for $name {
            fn rewrite_ids<R: Rewrite>(&mut self, rewrite: &R) { *self = rewrite.id(*self); }
        }
    };
}

// ── content IDs (u16, from ids.lock) ──────────────────────────────────────────
define_id!(LocationId(u16));
define_id!(SceneId(u16));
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
define_minted_id!(ItemId, Item);
define_id!(GroupId(u32));
define_id!(PartyId(u32));
define_id!(RaidId(u32));
define_id!(CommitmentId(u32));
define_id!(MarriageId(u32));
define_id!(MessageId(u32));
define_minted_id!(EpisodeId, Episode);
define_minted_id!(FightId, Fight);
define_minted_id!(WorkBoutId, WorkBout);
define_minted_id!(
    /// One group's outing beyond a safe place.
    ExpeditionId, Expedition
);
define_minted_id!(LotId, Lot);
