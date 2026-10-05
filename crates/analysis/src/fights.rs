//! Kept fights, read back: who was in them for the narrator, and what an injury is called.

use a2_battle::{BattlePack, Doctrine, Outcome, Recorder};
use a2_battle_text::{Dossier, ItemCard, PersonCard, Pronouns};
use a2_content::Content;
use a2_sim::World;
use a2_sim::bridge::{FightRecord, injury_of_value};

use crate::history::player_name;

/// Resolves a kept fight again, this time writing everything down. The record holds
/// what went into the fight, so this is the fight itself, not a retelling of it.
pub fn replay(pack: &BattlePack, fight: &FightRecord) -> Outcome {
    a2_battle::resolve(pack, &fight.setup, &mut Doctrine::new(pack), Recorder::Full)
}

/// Who the narrator is told the combatants are: people by name, what they met by its
/// kind, and each carried piece by the name and maker the world knows it by.
pub fn dossier(world: &World, content: &Content, fight: &FightRecord) -> Dossier {
    let mut dossier = Dossier::default();
    for (index, combatant) in fight.setup.combatants.iter().enumerate() {
        let player = fight.players.get(index).copied();
        dossier.people.push(PersonCard {
            actor: combatant.id,
            name: player.map_or_else(String::new, |id| player_name(world, content, id).to_owned()),
            pronouns: if player.is_some() { Pronouns::They } else { Pronouns::It },
            traits: Vec::new(),
            history: Vec::new(),
        });
        for equipped in &combatant.equipment {
            // The bridge keys a carried piece by its world item, offset so zero means none.
            let Some(item) = equipped.provenance.checked_sub(1).and_then(|id| world.items.get(id as usize)) else { continue };
            dossier.items.push(ItemCard {
                provenance: equipped.provenance,
                name: Some(content.items[item.kind.index()].name.clone()),
                maker: item.maker.map(|maker| player_name(world, content, maker).to_owned()),
                material: None,
                repairs: Vec::new(),
            });
        }
    }
    dossier
}

/// An injury as the chronicle stores it, in words: "a broken bone in the left arm",
/// "the loss of the right hand". Parts are named as a person's are, since only people
/// carry injuries between fights.
pub fn injury_text(world: &World, value: i32) -> String {
    let pack = &world.battle;
    let (part, wound) = injury_of_value(value);
    let Some(bridge) = &pack.bridge else { return "an injury".into() };
    let body = &pack.bodies[pack.species[bridge.player_species.index()].body.index()];
    let part = body.parts.get(usize::from(part)).map_or_else(|| "body".to_owned(), |part| part.name.replace('-', " "));
    match wound.and_then(|wound| pack.wounds.get(usize::from(wound))) {
        Some(wound) => format!("{} in the {part}", article(&wound.name.replace('-', " "))),
        None => format!("the loss of the {part}"),
    }
}

/// "a fracture", "an ...", but "nerve damage" and "cracked ribs" as they are.
fn article(noun: &str) -> String {
    if noun.ends_with("damage") || noun.ends_with('s') { return noun.to_owned(); }
    let an = noun.starts_with(['a', 'e', 'i', 'o', 'u']);
    format!("{} {noun}", if an { "an" } else { "a" })
}
