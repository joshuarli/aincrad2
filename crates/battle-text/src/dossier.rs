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

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PersonCard {
    pub actor: ActorId,
    /// A proper name, or empty for a creature called by its kind ("the dire wolf").
    pub name: String,
    pub pronouns: Pronouns,
    pub traits: Vec<String>,
    /// Things known of their past ("survivor of the Burrow").
    pub history: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ItemCard {
    /// The provenance key an equipped item carries in the setup.
    pub provenance: u32,
    pub name: Option<String>,
    pub maker: Option<String>,
    pub material: Option<String>,
    pub repairs: Vec<String>,
}

pub type RelationTag = String;

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Dossier {
    pub people: Vec<PersonCard>,
    pub relations: Vec<(ActorId, ActorId, RelationTag)>,
    pub items: Vec<ItemCard>,
}

impl Dossier {
    pub fn person(&self, actor: ActorId) -> Option<&PersonCard> { self.people.iter().find(|card| card.actor == actor) }
    pub fn item(&self, provenance: u32) -> Option<&ItemCard> { if provenance == 0 { None } else { self.items.iter().find(|card| card.provenance == provenance) } }
    pub fn relation(&self, from: ActorId, to: ActorId) -> Option<&str> {
        self.relations.iter().find(|(a, b, _)| *a == from && *b == to).map(|(_, _, tag)| tag.as_str())
    }
}

impl Pronouns {
    pub fn they(self) -> &'static str { match self { Pronouns::They => "they", Pronouns::She => "she", Pronouns::He => "he", Pronouns::It => "it" } }
    pub fn them(self) -> &'static str { match self { Pronouns::They => "them", Pronouns::She => "her", Pronouns::He => "him", Pronouns::It => "it" } }
    pub fn their(self) -> &'static str { match self { Pronouns::They => "their", Pronouns::She => "her", Pronouns::He => "his", Pronouns::It => "its" } }
    pub fn theirs(self) -> &'static str { match self { Pronouns::They => "theirs", Pronouns::She => "hers", Pronouns::He => "his", Pronouns::It => "its" } }
    pub fn themself(self) -> &'static str { match self { Pronouns::They => "themself", Pronouns::She => "herself", Pronouns::He => "himself", Pronouns::It => "itself" } }
}
