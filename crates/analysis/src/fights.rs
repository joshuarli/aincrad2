//! Kept fights, read back: who was in them for the narrator, and what an injury is called.

use a2_battle::{BattlePack, Outcome, Recorder};
use a2_battle_text::{Dossier, History, ItemCard, Outsider, PersonCard, Pronouns, Relation};
use a2_base::ids::{BossId, ItemId, ItemKindId, MonsterId, PlayerId};
use a2_battle_text::Mention;
use crate::told::{Entity, Mentioned, Rule, Told};
use a2_content::Content;
use a2_sim::World;
use a2_sim::bridge::{FightRecord, injury_of_value};

use crate::history::player_name;

/// Resolves a kept fight again, this time writing everything down. The record holds
/// what went into the fight and every choice made in it, so this is the fight itself,
/// not a retelling of it.
pub fn replay(pack: &BattlePack, fight: &FightRecord) -> Outcome {
    fight.resolve(pack, Recorder::Full)
}

/// Who the narrator is told the combatants are: people by name, what they met by its
/// kind, each carried piece by the name and maker the world knows it by, and what was
/// already true of them when the fight began. Nothing that happened after it is included:
/// a fight is told as it was fought, not as hindsight would have it. A maker or mender
/// outside the fight is keyed by their player id, so a page can link them.
pub fn dossier(world: &World, content: &Content, fight: &FightRecord) -> Dossier {
    let mut dossier = Dossier::default();
    for (index, combatant) in fight.setup.combatants.iter().enumerate() {
        let player = fight.players.get(index).copied();
        let mut history = Vec::new();
        if player.is_some() && combatant.injuries.iter().any(|injury| injury.permanent) { history.push(History::Scarred); }
        if player.is_some_and(|id| world.fights.iter().any(|earlier| earlier.id < fight.id && earlier.players.contains(&id))) { history.push(History::Survivor); }
        dossier.people.push(PersonCard {
            actor: combatant.id,
            name: player.map_or_else(String::new, |id| player_name(world, content, id).to_owned()),
            pronouns: if player.is_some() { Pronouns::They } else { Pronouns::It },
            traits: Vec::new(),
            history,
        });
        for equipped in &combatant.equipment {
            // The bridge keys a carried piece by its world item, offset so zero means none.
            let Some(item) = equipped.provenance.checked_sub(1).and_then(|id| world.items.get(id as usize)) else { continue };
            // Whoever last worked it successfully before the fight made it what it was then.
            let maker = item.upgrades.iter().rev().find(|(time, _, _, succeeded)| *succeeded && *time <= fight.time).map(|(_, smith, _, _)| *smith);
            // Only the last mending is remembered; one made after the fight says nothing about the piece that was fought with.
            let mender = item.mended.filter(|mend| mend.time <= fight.time).and_then(|mend| mend.by);
            dossier.items.push(ItemCard {
                provenance: equipped.provenance,
                name: Some(content.items[item.kind.index()].name.clone()),
                maker: maker.map(|maker| outsider(world, content, maker)),
                material: None,
                repairs: mender.map(|mender| outsider(world, content, mender)).into_iter().collect(),
            });
        }
    }
    if fight.players.len() > 1 {
        let kind = |name: &str| content.chronicle_kinds.iter().find(|kind| kind.name == name).map(|kind| kind.id);
        let (friended, saved) = (kind("friend-added"), kind("saved"));
        let actor = |player| fight.actor(player);
        for event in world.chronicle.iter().take_while(|event| event.time <= fight.time) {
            let [first, second] = event.actors[..] else { continue; };
            let (Some(a), Some(b)) = (actor(first), actor(second)) else { continue; };
            // A friendship is told from both sides; a rescue from the side of whoever was pulled out.
            let known: &[(a2_battle::ActorId, a2_battle::ActorId, Relation)] = if Some(event.kind) == friended { &[(a, b, Relation::Friend), (b, a, Relation::Friend)] } else if Some(event.kind) == saved { &[(a, b, Relation::SavedBy)] } else { continue; };
            for relation in known { if !dossier.relations.contains(relation) { dossier.relations.push(*relation); } }
        }
        dossier.relations.sort();
    }
    dossier
}

fn outsider(world: &World, content: &Content, player: PlayerId) -> Outsider {
    Outsider { name: player_name(world, content, player).to_owned(), key: player.0 }
}

/// An injury as the chronicle stores it, in words: "a broken bone in the left arm",
/// "the loss of the right hand". Parts are named as a person's are, since only people
/// carry injuries between fights.
pub fn injury_text(world: &World, value: i32) -> String { injury_told(world, value).text }

/// The same words, knowing which of them name the wound and the part.
pub fn injury_told(world: &World, value: i32) -> Told {
    let pack = &world.battle;
    let (part, wound) = injury_of_value(value);
    let Some(bridge) = &pack.bridge else { return "an injury".into() };
    let plan = pack.species[bridge.player_species.index()].body;
    let part = match pack.bodies[plan.index()].parts.get(usize::from(part)) {
        Some(def) => Told::naming(&def.name.replace('-', " "), Entity::Rule(Rule::Part { body: plan, part: a2_battle::PartId(part) })),
        None => "body".into(),
    };
    let mut told = Told::default();
    match wound.filter(|wound| usize::from(*wound) < pack.wounds.len()) {
        Some(wound) => {
            let name = pack.wounds[usize::from(wound)].name.replace('-', " ");
            told.push(article(&name));
            told.push(Told::naming(&name, Entity::Rule(Rule::Wound(a2_battle::WoundId(wound)))));
            told.push(" in the ");
        }
        None => told.push("the loss of the "),
    }
    told.push(part);
    told
}

/// The article a noun takes, with the space after it: "a " for a fracture, "an " for an
/// abrasion, and none for "nerve damage" and "cracked ribs", which are said as they are.
fn article(noun: &str) -> &'static str {
    if noun.ends_with("damage") || noun.ends_with('s') { return ""; }
    if noun.starts_with(['a', 'e', 'i', 'o', 'u']) { "an " } else { "a " }
}

/// How the kept fights of a run are remembered in the telling: how many there are, and
/// in how many the summary recalls something known from before the fight.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Recollection {
    pub kept: u32,
    pub citing: u32,
}

/// Tells every kept fight in summary and counts the ones that cite the past. A citation
/// the dossier does not bear out is an error in the narrator, and is returned as one.
pub fn recollection(world: &World, content: &Content, text: &a2_battle_text::NarrationPack) -> Result<Recollection, String> {
    use a2_battle_text::{Reading, Source, Tier, Viewpoint, narrate};
    let pack = &world.battle;
    let mut found = Recollection::default();
    for fight in &world.fights {
        let outcome = fight.resolve(pack, Recorder::Log);
        let dossier = dossier(world, content, fight);
        let reading = Reading::new(Source { pack, text, setup: &fight.setup, dossier: &dossier, log: &outcome.log, trace: None });
        let summary = narrate(&reading, Tier::Summary, Viewpoint::Omniscient);
        let mut cited = false;
        for sentence in &summary.sentences {
            let Some(citation) = sentence.cites else { continue; };
            if !dossier.bears_out(&fight.setup, citation) { return Err(format!("fight {}: `{}` cites {citation:?}, which the dossier does not hold", fight.id.0, sentence.text)); }
            cited = true;
        }
        found.kept += 1;
        found.citing += u32::from(cited);
    }
    Ok(found)
}

/// What a narration's mention of a kept fight refers to. Players and the creatures they
/// met are known by the fight; a carried piece by the world item the bridge keyed it
/// with, else by the kind of item the equipment stands for. Whatever exists only in the
/// battle rules (a creature's natural weapons, a status, a wound, a notion of the engine)
/// is the rule it is. Only a combatant the fight does not hold refers to nothing, and a
/// figure, which is a number and not a thing.
pub fn entity(world: &World, fight: &FightRecord, mention: Mention) -> Option<Entity> {
    let creature = |species: a2_battle::ids::SpeciesId| {
        if let Some(monster) = world.links.monsters.iter().position(|mirrored| *mirrored == Some(species)) {
            return Entity::Monster(MonsterId(u16::try_from(monster).expect("monsters fit")));
        }
        let boss = world.battle.bridge.as_ref().and_then(|bridge| bridge.bosses.iter().position(|boss| boss.species == species))
            .and_then(|mapped| world.links.bosses.iter().position(|known| *known == Some(u16::try_from(mapped).expect("bosses fit"))));
        match boss { Some(boss) => Entity::Boss(BossId(u16::try_from(boss).expect("bosses fit"))), None => Entity::Rule(Rule::Species(species)) }
    };
    Some(match mention {
        Mention::Combatant(actor) => match fight.player(actor) {
            Some(player) => Entity::Player(player),
            None => creature(entrants(fight).find(|combatant| combatant.id == actor)?.species),
        },
        Mention::Species(species) => creature(species),
        // The bridge keys a carried piece by its world item, offset so zero means none.
        Mention::Equipment { equipment, provenance } => match provenance.checked_sub(1).filter(|item| (*item as usize) < world.items.len()) {
            Some(item) => Entity::Gear(ItemId(item)),
            None => world.links.equipment.iter().position(|mirrored| *mirrored == Some(equipment)).map_or(Entity::Rule(Rule::Equipment(equipment)), |kind| Entity::Kind(ItemKindId(u16::try_from(kind).expect("item kinds fit")))),
        },
        Mention::Consumable(item) => match world.links.consumables.iter().position(|mirrored| *mirrored == Some(item)) {
            Some(kind) => Entity::Kind(ItemKindId(u16::try_from(kind).expect("item kinds fit"))),
            None => return None,
        },
        // The dossier keys whoever made or mended a piece by player id.
        Mention::Outsider(key) => Entity::Player(PlayerId(key)),
        Mention::Status(id) => Entity::Rule(Rule::Status(id)),
        Mention::Wound(id) => Entity::Rule(Rule::Wound(id)),
        Mention::Part { body, part } => Entity::Rule(Rule::Part { body, part }),
        Mention::Ability(id) => Entity::Rule(Rule::Ability(id)),
        Mention::Gauge(id) => Entity::Rule(Rule::Gauge(id)),
        Mention::Stat(id) => Entity::Rule(Rule::Stat(id)),
        Mention::Channel(id) => Entity::Rule(Rule::Channel(id)),
        Mention::Family(id) => Entity::Rule(Rule::Family(id)),
        Mention::Cue(id) => Entity::Rule(Rule::Cue(id)),
        Mention::Attribute(id) => Entity::Rule(Rule::Attribute(id)),
        Mention::Capacity(id) => Entity::Rule(Rule::Capacity(id)),
        Mention::Stance(id) => Entity::Rule(Rule::Stance(id)),
        Mention::Prosthetic(id) => Entity::Rule(Rule::Prosthetic(id)),
        Mention::Fact(key) => Entity::Rule(Rule::Fact(key)),
        Mention::Concept(concept) => Entity::Rule(Rule::Concept(concept)),
        // A figure is only a number: there is nothing behind it to open.
        Mention::Damage { .. } => return None,
    })
}

/// Everyone who is ever in a kept fight: those there at the start, then those its script brings in.
pub fn entrants(fight: &FightRecord) -> impl Iterator<Item = &a2_battle::CombatantSetup> {
    fight.setup.combatants.iter().chain(fight.setup.script.iter().filter_map(|step| match &step.action { a2_battle::ScriptAction::Spawn(combatant) => Some(&**combatant), _ => None }))
}

/// A story shape found in a kept fight, as a line in the life of someone who was in it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Promoted {
    pub player: a2_base::ids::PlayerId,
    pub fight: a2_base::ids::FightId,
    pub time: a2_base::SimTime,
    /// The narrator's own sentence for the shape.
    pub text: String,
    /// Which words of `text` name something in the world.
    pub mentions: Vec<Mentioned>,
    /// The storylet's authored weight.
    pub weight: i32,
    /// The chronicle events the fight left, for whoever asks why the line is there.
    pub evidence: Vec<a2_base::ids::EventId>,
}

/// The story shapes in a run's kept fights that weigh enough to belong in a life: one
/// line for each person cast in each. Recognizing them reads the fights and changes
/// nothing; the same run and the same narration pack always promote the same lines.
pub fn promoted(world: &World, content: &Content, text: &a2_battle_text::NarrationPack) -> Vec<Promoted> {
    use a2_battle_text::{Reading, Source, Tier, Viewpoint, narrate};
    let pack = &world.battle;
    let mut lines = Vec::new();
    for fight in &world.fights {
        let outcome = fight.resolve(pack, Recorder::Log);
        let dossier = dossier(world, content, fight);
        let reading = Reading::new(Source { pack, text, setup: &fight.setup, dossier: &dossier, log: &outcome.log, trace: None });
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        for beat in reading.beats.iter().filter(|beat| beat.storylet.is_some() && beat.significance >= text.promote_threshold) {
            let Some(sentence) = full.sentences.iter().find(|sentence| sentence.beat == beat.id && sentence.storylet == beat.storylet) else { continue; };
            let roles = text.storylets[usize::from(beat.storylet.expect("filtered"))].roles.len();
            let cast = [beat.features.actor, beat.features.target, beat.features.other, beat.features.fourth];
            for player in cast.into_iter().take(roles).flatten().filter_map(|actor| fight.player(actor)) {
                let mentions = sentence.spans.iter().filter_map(|span| Some(Mentioned { range: span.range.clone(), entity: entity(world, fight, span.mention)? })).collect();
                lines.push(Promoted { player, fight: fight.id, time: fight.time, text: sentence.text.clone(), mentions, weight: beat.significance, evidence: fight.events.clone() });
            }
        }
    }
    lines
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_injury_reads_in_a_history_as_it_does_in_a_journal() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let world=World::new(&a2_cardinal::compile(&directory).unwrap(),&a2_cardinal::battle::compile_battle_unlocked(&directory).unwrap().0,0);
        let pack=&world.battle;
        let parts=pack.bodies[pack.species[pack.bridge.as_ref().unwrap().player_species.index()].body.index()].parts.len();
        assert!(parts>1&&pack.wounds.len()>1);
        // Every part with every wound, each part lost, and a part and a wound nobody has.
        for part in 0..=parts {for wound in 0..=pack.wounds.len()+1 {
            let value=i32::try_from(part|(wound<<8)).unwrap();
            assert_eq!(injury_text(&world,value),a2_sim::bridge::injury_words(pack,value),"part {part}, wound {wound}");
        }}
    }
}
