//! Typed identifiers of the battle engine. Content ids are dense within one battle
//! pack; actor ids are chosen by whoever builds the `Setup` and only need to be unique.

macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident($repr:ty)) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default,
                 serde::Serialize, serde::Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub $repr);
        impl $name {
            #[inline]
            pub const fn index(self) -> usize { self.0 as usize }
        }
    };
}

define_id!(ActorId(u16));
define_id!(CompanyId(u32));
define_id!(SideId(u8));
define_id!(AttributeId(u8));
define_id!(CapacityId(u8));
define_id!(StatId(u8));
define_id!(GaugeId(u8));
define_id!(ChannelId(u8));
define_id!(BodyPlanId(u16));
define_id!(
    /// Index of a part within its body plan.
    PartId(u8)
);
define_id!(WoundId(u8));
define_id!(ProstheticId(u8));
define_id!(EquipSlot(u8));
define_id!(FamilyId(u8));
define_id!(EquipmentId(u16));
define_id!(
    /// A consumable item kind.
    ItemRef(u16)
);
define_id!(AbilityId(u16));
// Slots remain stable after setup. The supported gear and definition bounds allow
// more than 65,536 grants on one actor, so a definition ID cannot identify a grant.
define_id!(AbilityInstanceId(u32));
define_id!(SourceGeneration(u32));
define_id!(InjuryInstanceId(u32));
define_id!(DamageOriginId(u32));
define_id!(StatusId(u16));
define_id!(StanceId(u8));
define_id!(CueId(u16));
define_id!(FactKey(u16));
define_id!(DoctrineId(u16));
define_id!(SpeciesId(u16));
define_id!(WorkProfileId(u16));
define_id!(TagId(u16));
define_id!(ZoneId(u8));
define_id!(SpecNodeId(u16));
define_id!(EventId(u32));

/// Part tags are ordinary tags; the alias marks where a tag must name body parts.
pub type PartTag = TagId;

define_id!(ObservationAudienceId(u32));
