//! What combatants, kinds and equipment are called in text, shared by the prose and the
//! explanation of a blow so that one thing has one name wherever it appears. Each name
//! comes back as marked text: the words that name the thing are a mention, and the
//! grammar around them ("the", "the second", a possessive) is not.

use a2_battle::ids::*;

use crate::mention::{Marked, Mention, marked};
use crate::pack::TermKind;
use crate::reading::Source;

/// A pack key said as words: `iron-sword` is "iron sword".
pub(crate) fn plain(key: &str) -> String { key.replace('-', " ") }

/// The authored term for something, or its pack key said as words.
pub(crate) fn term(source: Source<'_>, kind: TermKind, id: u16, fallback: &str) -> String {
    source.text.term(kind, id).map_or_else(|| plain(fallback), |term| term.text.clone())
}

pub(crate) fn species_term(source: Source<'_>, species: SpeciesId, plural: bool) -> String {
    let name = &source.pack.species[species.index()].name;
    match source.text.term(TermKind::Species, species.0) {
        Some(term) if plural => term.plural.clone().unwrap_or_else(|| format!("{}s", term.text)),
        Some(term) => term.text.clone(),
        None if plural => format!("{}s", plain(name)),
        None => plain(name),
    }
}

/// Whether the combatant has a proper name in the dossier.
pub(crate) fn named(source: Source<'_>, actor: ActorId) -> bool { source.dossier.person(actor).is_some_and(|card| !card.name.is_empty()) }

/// A name, or "the <kind>"; several unnamed of one kind are told apart by order. Only the
/// name or the kind is the mention: "the second great wolf" mentions the wolf.
pub(crate) fn combatant(source: Source<'_>, actor: ActorId) -> Marked {
    if let Some(card) = source.dossier.person(actor) && !card.name.is_empty() { return Marked::mention(&card.name, Mention::Combatant(actor)); }
    let Some(species) = source.species(actor) else { return "someone".into(); };
    let mut alike: Vec<ActorId> = source.setup.combatants.iter().filter(|combatant| combatant.species == species && !named(source, combatant.id)).map(|combatant| combatant.id).collect();
    let kind = Marked::mention(&species_term(source, species, false), Mention::Combatant(actor));
    if alike.len() <= 1 { return marked!("the ", kind); }
    const ORDINALS: [&str; 8] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"];
    alike.sort();
    let place = alike.iter().position(|id| *id == actor).unwrap_or(0);
    match ORDINALS.get(place) { Some(ordinal) => marked!("the ", *ordinal, " ", kind), None => marked!("another ", kind) }
}

/// The key a combatant's setup carried for a piece of equipment, or zero.
pub(crate) fn provenance(source: Source<'_>, owner: ActorId, equipment: EquipmentId) -> u32 {
    source.setup.combatants.iter().find(|combatant| combatant.id == owner).and_then(|combatant| combatant.equipment.iter().find(|equipped| equipped.equipment == equipment)).map_or(0, |equipped| equipped.provenance)
}

/// A piece of equipment by the name the world knows that very piece by, else by its kind's term.
pub(crate) fn equipment(source: Source<'_>, equipment: EquipmentId, provenance: u32) -> Marked {
    let name = match source.dossier.item(provenance).and_then(|card| card.name.as_ref()) {
        Some(name) => name.clone(),
        None => term(source, TermKind::Equipment, equipment.0, &source.pack.equipment[equipment.index()].name),
    };
    Marked::mention(&name, Mention::Equipment { equipment, provenance })
}
