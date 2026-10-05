//! Kept fights, read back: who was in them for the narrator, and what an injury is called.

use a2_battle::{BattlePack, Doctrine, Outcome, Recorder};
use a2_battle_text::{Dossier, History, ItemCard, PersonCard, Pronouns, Relation};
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
/// kind, each carried piece by the name and maker the world knows it by, and what was
/// already true of them when the fight began. Nothing that happened after it is included:
/// a fight is told as it was fought, not as hindsight would have it.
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
                maker: maker.map(|maker| player_name(world, content, maker).to_owned()),
                material: None,
                repairs: mender.map(|mender| player_name(world, content, mender).to_owned()).into_iter().collect(),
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
        let outcome = a2_battle::resolve(pack, &fight.setup, &mut Doctrine::new(pack), Recorder::Log);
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

/// A story shape found in a kept fight, as a line in the life of someone who was in it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Promoted {
    pub player: a2_base::ids::PlayerId,
    pub fight: a2_base::ids::FightId,
    pub time: a2_base::SimTime,
    /// The narrator's own sentence for the shape.
    pub text: String,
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
        let outcome = a2_battle::resolve(pack, &fight.setup, &mut Doctrine::new(pack), Recorder::Log);
        let dossier = dossier(world, content, fight);
        let reading = Reading::new(Source { pack, text, setup: &fight.setup, dossier: &dossier, log: &outcome.log, trace: None });
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        for beat in reading.beats.iter().filter(|beat| beat.storylet.is_some() && beat.significance >= text.promote_threshold) {
            let Some(sentence) = full.sentences.iter().find(|sentence| sentence.beat == beat.id && sentence.storylet == beat.storylet) else { continue; };
            let roles = text.storylets[usize::from(beat.storylet.expect("filtered"))].roles.len();
            let cast = [beat.features.actor, beat.features.target, beat.features.other, beat.features.fourth];
            for player in cast.into_iter().take(roles).flatten().filter_map(|actor| fight.player(actor)) {
                lines.push(Promoted { player, fight: fight.id, time: fight.time, text: sentence.text.clone(), weight: beat.significance, evidence: fight.events.clone() });
            }
        }
    }
    lines
}

