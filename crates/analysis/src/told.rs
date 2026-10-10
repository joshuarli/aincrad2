//! Text that remembers which of its words name things in the world, so a page can make
//! them links without searching prose for names.

use std::ops::Range;

use a2_base::ids::{BossId, CareerId, ItemId, ItemKindId, LocationId, MomentId, MonsterId, PlayerId, TraitId};
use a2_battle::ids::{AbilityId, AttributeId, BodyPlanId, CapacityId, ChannelId, CueId, EquipmentId, FactKey, FamilyId, GaugeId, PartId, ProstheticId, SpeciesId, StanceId, StatId, StatusId, WoundId};
use a2_battle_text::Concept;

/// A term of the fight rules a telling can name: something the battle pack defines, or a
/// notion of the engine itself. These exist in no world; a reader asks what they mean.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Rule {
    Status(StatusId),
    Wound(WoundId),
    Part { body: BodyPlanId, part: PartId },
    Ability(AbilityId),
    Gauge(GaugeId),
    Stat(StatId),
    Channel(ChannelId),
    Family(FamilyId),
    Cue(CueId),
    Attribute(AttributeId),
    Capacity(CapacityId),
    Stance(StanceId),
    Prosthetic(ProstheticId),
    Fact(FactKey),
    /// A kind of equipment as the fight rules define it: what a piece with no counterpart
    /// in the world (a creature's jaws) is known by.
    Equipment(EquipmentId),
    /// A kind of combatant as the fight rules define it.
    Species(SpeciesId),
    Concept(Concept),
}

/// Something a reader can ask about: a thing in the world, or a term of the rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entity {
    Player(PlayerId),
    Location(LocationId),
    Monster(MonsterId),
    Boss(BossId),
    /// A kind of item, when only the kind is known.
    Kind(ItemKindId),
    /// One piece of equipment that existed in the world.
    Gear(ItemId),
    /// A way of getting by that a player chose.
    Career(CareerId),
    /// A dimension of a player's character.
    Trait(TraitId),
    /// A small wonder a person stopped to notice.
    Moment(MomentId),
    Rule(Rule),
}

/// A stretch of text, by byte range, that names an entity.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mentioned {
    pub range: Range<usize>,
    pub entity: Entity,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Told {
    pub text: String,
    /// In order, not overlapping.
    pub mentions: Vec<Mentioned>,
}

impl Told {
    /// `label` as the name of `entity`.
    pub fn naming(label: &str, entity: Entity) -> Told {
        Told { text: label.to_owned(), mentions: vec![Mentioned { range: 0..label.len(), entity }] }
    }

    /// `text` with each `{token}` replaced by its value, which keeps what it names. An "a"
    /// before a value takes the value's sound. A token with no value is a defect in the
    /// template `name`, and stops the telling.
    pub fn fill(name: &str, text: &str, values: &[(&str, Told)]) -> Told {
        let mut rest = text;
        let mut told = Told::default();
        while let Some(open) = rest.find('{') {
            let close = open + rest[open..].find('}').unwrap_or_else(|| panic!("unclosed token in template {name}"));
            let token = &rest[open..=close];
            let value = &values.iter().find(|(known, _)| *known == token).unwrap_or_else(|| panic!("unresolved token {token} in template {name}")).1;
            told.push(a2_base::prose::agree_trailing(&rest[..open], &value.text).as_str());
            told.push(value.clone());
            rest = &rest[close + 1..];
        }
        told.push(rest);
        told
    }

    pub fn push(&mut self, part: impl Into<Told>) {
        let part = part.into();
        let base = self.text.len();
        self.text.push_str(&part.text);
        self.mentions.extend(part.mentions.into_iter().map(|mention| Mentioned { range: base + mention.range.start..base + mention.range.end, entity: mention.entity }));
    }

    pub fn join(parts: impl IntoIterator<Item = Told>, separator: &str) -> Told {
        let mut joined = Told::default();
        for (index, part) in parts.into_iter().enumerate() {
            if index > 0 { joined.push(separator); }
            joined.push(part);
        }
        joined
    }
}

impl From<String> for Told {
    fn from(text: String) -> Told { Told { text, mentions: Vec::new() } }
}

impl From<&str> for Told {
    fn from(text: &str) -> Told { Told::from(text.to_owned()) }
}
