//! The dossier: the narrator's only view of who the combatants are. The bridge fills
//! it from the world; tools supply synthetic ones.

use a2_battle::ids::ActorId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Pronouns {
    /// The default: pronouns are never inferred from a name.
    #[default]
    They,
    She,
    He,
    It,
}

/// Something known of a person's past that a fight can be told against.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum History {
    /// Carries something from an earlier fight that will never mend.
    Scarred,
    /// Came through an earlier fight that was worth remembering.
    Survivor,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PersonCard {
    pub actor: ActorId,
    /// A proper name, or empty for a creature called by its kind ("the dire wolf").
    pub name: String,
    pub pronouns: Pronouns,
    pub traits: Vec<String>,
    /// What is known of their past, as of this fight.
    pub history: Vec<History>,
}

/// A person outside the fight who comes into its telling, such as whoever made a weapon.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Outsider {
    pub name: String,
    /// An opaque key the world resolves back to who this is; the narration only carries it.
    pub key: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ItemCard {
    /// The provenance key an equipped item carries in the setup.
    pub provenance: u32,
    pub name: Option<String>,
    pub maker: Option<Outsider>,
    pub material: Option<String>,
    /// Who has mended it, oldest first; the last is whose work it now is.
    pub repairs: Vec<Outsider>,
}

/// What the first of two combatants is to the second, as of this fight.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Relation {
    /// The first counts the second a friend.
    Friend,
    /// The second once saved the first's life.
    SavedBy,
}

/// One thing a sentence drew from the dossier or from what a combatant carried in.
/// A narration can be checked against its source by these alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Citation {
    Relation(ActorId, ActorId, Relation),
    /// The maker of the piece with this provenance key.
    Maker(u32),
    /// The last mender of the piece with this provenance key.
    Mender(u32),
    History(ActorId, History),
    /// An injury the combatant brought into the fight, by part.
    CarriedWound(ActorId, a2_battle::ids::PartId),
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Dossier {
    pub people: Vec<PersonCard>,
    pub relations: Vec<(ActorId, ActorId, Relation)>,
    pub items: Vec<ItemCard>,
}

impl Dossier {
    pub fn person(&self, actor: ActorId) -> Option<&PersonCard> { self.people.iter().find(|card| card.actor == actor) }
    pub fn item(&self, provenance: u32) -> Option<&ItemCard> { if provenance == 0 { None } else { self.items.iter().find(|card| card.provenance == provenance) } }
    pub fn related(&self, from: ActorId, to: ActorId, how: Relation) -> bool { self.relations.contains(&(from, to, how)) }
    /// Whether the dossier, with what `setup` says each combatant carried in, bears out a citation.
    pub fn bears_out(&self, setup: &a2_battle::Setup, citation: Citation) -> bool {
        match citation {
            Citation::Relation(from, to, how) => self.related(from, to, how) && self.person(from).is_some_and(|card| !card.name.is_empty()) && self.person(to).is_some_and(|card| !card.name.is_empty()),
            Citation::Maker(provenance) => self.item(provenance).is_some_and(|card| card.maker.is_some()),
            Citation::Mender(provenance) => self.item(provenance).is_some_and(|card| !card.repairs.is_empty()),
            Citation::History(actor, what) => self.person(actor).is_some_and(|card| card.history.contains(&what)),
            Citation::CarriedWound(actor, part) => setup.combatants.iter().any(|combatant| combatant.id == actor && combatant.injuries.iter().any(|injury| injury.part == part)),
        }
    }
}

impl Pronouns {
    pub fn they(self) -> &'static str { match self { Pronouns::They => "they", Pronouns::She => "she", Pronouns::He => "he", Pronouns::It => "it" } }
    pub fn them(self) -> &'static str { match self { Pronouns::They => "them", Pronouns::She => "her", Pronouns::He => "him", Pronouns::It => "it" } }
    pub fn their(self) -> &'static str { match self { Pronouns::They => "their", Pronouns::She => "her", Pronouns::He => "his", Pronouns::It => "its" } }
    pub fn theirs(self) -> &'static str { match self { Pronouns::They => "theirs", Pronouns::She => "hers", Pronouns::He => "his", Pronouns::It => "its" } }
    pub fn themself(self) -> &'static str { match self { Pronouns::They => "themselves", Pronouns::She => "herself", Pronouns::He => "himself", Pronouns::It => "itself" } }
}
