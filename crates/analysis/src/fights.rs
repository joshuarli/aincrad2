//! Kept fights, read back: who was in them for the narrator, and what an injury is called.

use a2_battle::{BattlePack, Outcome, Recorder};
use a2_battle_text::{Dossier, History, ItemCard, Outsider, PersonCard, Pronouns, Relation};
use a2_base::{SimTime,ids::{BossId, FightId, ItemId, ItemKindId, MonsterId, PlayerId}};
use a2_battle_text::Mention;
use crate::told::{Entity, Mentioned, Rule, Told};
use a2_content::Content;
use a2_sim::World;
use a2_sim::bridge::{FightRecord, injury_of_value};

use crate::history::player_name;

/// Resolves a kept fight again, this time writing everything down. The record holds
/// what went into the fight and every choice made in it, so this is the fight itself,
/// not a retelling of it.
pub fn replay(pack: &BattlePack, fight: &FightRecord) -> std::rc::Rc<Outcome> {
    crate::frozen::resolved(pack, fight, Recorder::Full)
}

struct PriorRelation {through:SimTime,first:PlayerId,second:PlayerId,relation:Relation}
/// Shared prior history for every fight narrated from one frozen world. Borrowing the
/// world prevents the index from surviving a mutation of its source history.
pub struct DossierIndex<'a> {world:&'a World,content:&'a Content,first_fights:Vec<Option<FightId>>,relations:Vec<PriorRelation>}
impl<'a> DossierIndex<'a> {
    pub fn new(world:&'a World,content:&'a Content)->Self {
        let mut first_fights:Vec<Option<FightId>>=vec![None;world.players.len()];
        for fight in &world.fights {
            for player in &fight.players {first_fights[player.index()]=Some(first_fights[player.index()].map_or(fight.id,|first|first.min(fight.id)));}
        }
        let kind=|name:&str|content.chronicle_kinds.iter().find(|kind|kind.name==name).map(|kind|kind.id);
        let (friended,saved)=(kind("friend-added"),kind("saved"));
        let mut relations=Vec::new();let mut through=SimTime(0);
        for event in world.chronicle.held(..) {
            // The scalar reading stops at the first future event, including events
            // unrelated to these players. The prefix maximum retains that cutoff.
            through=through.max(event.time);
            let [first,second]=event.actors[..] else {continue;};
            let relation=if Some(event.kind)==friended {Relation::Friend} else if Some(event.kind)==saved {Relation::SavedBy} else {continue;};
            relations.push(PriorRelation {through,first,second,relation});
        }
        Self {world,content,first_fights,relations}
    }

    /// Who the narrator is told the combatants are: people by name, what they met by its
    /// kind, each carried piece by the name and maker the world knows it by, and what was
    /// already true of them when the fight began. Nothing that happened after it is included:
    /// a fight is told as it was fought, not as hindsight would have it. A maker or mender
    /// outside the fight is keyed by their player id, so a page can link them.
    pub fn dossier(&self, fight: &FightRecord) -> Dossier {
        let (world,content)=(self.world,self.content);
        let mut dossier = Dossier::default();
        for (index, combatant) in fight.setup.combatants.iter().enumerate() {
            let player = fight.players.get(index).copied();
            let mut history = Vec::new();
            if player.is_some() && combatant.injuries.iter().any(|injury| injury.permanent) { history.push(History::Scarred); }
            if player.is_some_and(|id| self.first_fights[id.index()].is_some_and(|first|first<fight.id)) { history.push(History::Survivor); }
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
            let actor = |player| fight.actor(player);
            for record in self.relations.iter().take_while(|record|record.through<=fight.time) {
                let (Some(a), Some(b)) = (actor(record.first), actor(record.second)) else { continue; };
                // A friendship is told from both sides; a rescue from the side of whoever was pulled out.
                let known: &[(a2_battle::ActorId, a2_battle::ActorId, Relation)] = if record.relation==Relation::Friend { &[(a, b, Relation::Friend), (b, a, Relation::Friend)] } else { &[(a, b, Relation::SavedBy)] };
                for relation in known { if !dossier.relations.contains(relation) { dossier.relations.push(*relation); } }
            }
            dossier.relations.sort();
        }
        dossier
    }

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
    let part_name = pack.bodies[plan.index()].parts.get(usize::from(part)).map(|def| def.name.replace('-', " "));
    let part = match pack.bodies[plan.index()].parts.get(usize::from(part)) {
        Some(def) => Told::naming(&def.name.replace('-', " "), Entity::Rule(Rule::Part { body: plan, part: a2_battle::PartId(part) })),
        None => "body".into(),
    };
    let mut told = Told::default();
    match wound.filter(|wound| usize::from(*wound) < pack.wounds.len()) {
        Some(wound) => {
            let name = pack.wounds[usize::from(wound)].name.replace('-', " ");
            let rule = Entity::Rule(Rule::Wound(a2_battle::WoundId(wound)));
            // A wound that already names the part ("scarred hand") takes the side the part adds: "a scarred right hand".
            match name.rsplit_once(' ').filter(|(_, last)| part_name.as_deref().is_some_and(|part| part.ends_with(last))) {
                Some((kind, _)) => {
                    told.push(article(&name));
                    told.push(Told::naming(kind, rule));
                    told.push(" ");
                }
                None => {
                    told.push(article(&name));
                    told.push(Told::naming(&name, rule));
                    told.push(" in the ");
                }
            }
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
/// in how many the telling recalls something known from before the fight.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Recollection {
    pub kept: u32,
    pub citing: u32,
}

/// Tells every kept fight in full and counts the ones that cite the past. A citation
/// the dossier does not bear out is an error in the narrator, and is returned as one.
pub fn recollection(world: &World, content: &Content, text: &a2_battle_text::NarrationPack) -> Result<Recollection, String> {
    use a2_battle_text::{Reading, Source, Tier, Viewpoint, narrate};
    let pack = &world.battle;
    let mut found = Recollection::default();
    let dossiers=DossierIndex::new(world,content);
    for fight in &world.fights {
        let outcome = crate::frozen::resolved(pack, fight, Recorder::Log);
        let dossier = dossiers.dossier(fight);
        let reading = Reading::new(Source { pack, text, setup: &fight.setup, dossier: &dossier, log: &outcome.log, trace: None });
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        let mut cited = false;
        for sentence in &full.sentences {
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
    let pack = &world.battle;
    let mut lines = Vec::new();
    let dossiers=DossierIndex::new(world,content);
    for fight in &world.fights {
        let dossier = dossiers.dossier(fight);
        for beat in crate::frozen::narrated(fight.id, &dossier, || promotable(pack, text, fight, &dossier)).iter() {
            for player in &beat.cast {
                let mentions = beat.sentence.spans.iter().filter_map(|span| Some(Mentioned { range: span.range.clone(), entity: entity(world, fight, span.mention)? })).collect();
                lines.push(Promoted { player: *player, fight: fight.id, time: fight.time, text: beat.sentence.text.clone(), mentions, weight: beat.weight, evidence: fight.events.clone() });
            }
        }
    }
    lines
}

/// A story shape of a kept fight that weighs enough to belong in a life: what the narrator said of it and the people it is of.
pub(crate) struct PromotableBeat { cast: Vec<a2_base::ids::PlayerId>, sentence: a2_battle_text::Sentence, weight: i32 }

/// The shapes of a kept fight that belong in the lives of those cast in them, as the narrator tells them with this dossier.
fn promotable(pack: &BattlePack, text: &a2_battle_text::NarrationPack, fight: &FightRecord, dossier: &Dossier) -> Vec<PromotableBeat> {
    use a2_battle_text::{Reading, Source, Tier, Viewpoint, narrate};
    let outcome = crate::frozen::resolved(pack, fight, Recorder::Log);
    let reading = Reading::new(Source { pack, text, setup: &fight.setup, dossier, log: &outcome.log, trace: None });
    let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
    let mut found = Vec::new();
    for beat in reading.beats.iter().filter(|beat| beat.storylet.is_some() && beat.significance >= text.promote_threshold) {
        let Some(sentence) = full.sentences.iter().find(|sentence| sentence.beat == beat.id && sentence.storylet == beat.storylet) else { continue; };
        let roles = text.storylets[usize::from(beat.storylet.expect("filtered"))].roles.len();
        let cast = [beat.features.actor, beat.features.target, beat.features.other, beat.features.fourth];
        let cast: Vec<_> = cast.into_iter().take(roles).flatten().filter_map(|actor| fight.player(actor)).collect();
        found.push(PromotableBeat { cast, sentence: sentence.clone(), weight: beat.significance });
    }
    found
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_fight_replay_regenerates_complete_observation_audiences() {
        use a2_base::ids::EpisodeId;
        use a2_battle::{ActorId,InjuryInstanceId,PartId};
        use a2_battle::record::{Condition,EventKind,ObservationAudience};
        use a2_sim::bridge::FightResult;
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=2;
        let pack=a2_cardinal::battle::compile_battle_unlocked(&directory).unwrap().0;
        let world=crate::test_run::told_world(&content,&pack,1);
        let players=vec![PlayerId(0),PlayerId(1)];let monster=content.monsters[0].id;
        let mut setup=world.encounter_setup(&players,monster,1,EpisodeId(0),0);
        let body=&pack.bodies[setup.combatants[0].body.index()];
        let eyes:Vec<_>=body.parts.iter().enumerate().filter(|(_,part)|part.tags.iter().any(|tag|pack.tags[tag.index()]=="eye")).map(|(part,_)|PartId(u8::try_from(part).unwrap())).collect();
        assert!(!eyes.is_empty());
        for part in eyes {
            let actor=&mut setup.combatants[0];let id=InjuryInstanceId(actor.next_injury);actor.next_injury+=1;
            actor.injuries.push(a2_battle::Injury {id,origin:None,origin_event:None,bled:0,condition:Condition::Gone,damage:0,detached:false,care:0,part,wound:None,severity:1,permanent:true,treated:true,prosthetic:None});
        }
        let original=a2_battle::resolve(&pack,&setup,&mut a2_battle::Doctrine::new(&pack),Recorder::Full);
        let survivors=original.carryover.iter().take(players.len()).any(|carry|matches!(carry.status,a2_battle::LifeState::Active|a2_battle::LifeState::Downed));
        let won=survivors&&original.results.iter().any(|(side,result)|*side==a2_battle::SideId(0)&&*result==a2_battle::SideResult::Won);
        let result=if won {FightResult::Won}else if !survivors {FightResult::Defeated}else if original.stalled {FightResult::Stalemate}else {FightResult::Fled};
        let fight=FightRecord {boundaries:Vec::new(),id:FightId(0),started:SimTime::ZERO,time:SimTime::ZERO,episode:EpisodeId(0),encounter_index:0,location:content.population.start,raid:None,expedition:None,monster,count:1,boss:None,players,setup,result,events:Vec::new(),significance:1,digest:original.state_digest,choices:Vec::new(),rewards:Vec::new()};
        let bytes=postcard::to_allocvec(&fight).unwrap();let saved:FightRecord=postcard::from_bytes(&bytes).unwrap();
        let full=replay(&pack,&saved);let logged=saved.resolve(&pack,Recorder::Log);
        assert_eq!(saved,fight);assert_eq!(full.state_digest,fight.digest);assert_eq!(logged.state_digest,fight.digest);
        assert_eq!(full.log,original.log);assert_eq!(logged.log,original.log);
        let blind=ActorId(0);let mut public=false;let mut private=false;
        for event in full.log.events.iter().filter(|event|event.tick==0) {if let EventKind::AnatomyObserved {audience,..}=event.kind {
            match audience {
                ObservationAudience::Set(_)=>{public=true;assert!(!full.log.observes(audience,blind));assert!(full.log.observes(audience,ActorId(1)));},
                ObservationAudience::One(actor) if actor==blind=>{private=true;assert!(full.log.observes(audience,blind));assert!(!full.log.observes(audience,ActorId(1)));},
                _=>{}
            }
        }}
        assert!(public&&private,"replay retains both public sightings and private knowledge of one's own body");
    }

    fn scalar_dossier(world: &World, content: &Content, fight: &FightRecord) -> Dossier {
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


    #[test]
    fn indexed_dossiers_preserve_chronicle_cutoffs_and_minimum_fight_ids() {
        use a2_base::{SimTime,ids::{EpisodeId,EventId,FightId,LocationId}};
        use a2_sim::{bridge::FightResult,state::{ChronicleEvent,Life}};
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=4;
        let pack=a2_cardinal::battle::compile_battle_unlocked(&directory).unwrap().0;
        let mut world=crate::test_run::told_world(&content,&pack,1);
        let players=vec![PlayerId(0),PlayerId(1)];let monster=content.monsters[0].id;
        let setup=world.encounter_setup(&players,monster,1,EpisodeId(0),0);
        let mut fight=FightRecord {boundaries:Vec::new(),id:FightId(10),started:SimTime(10),time:SimTime(10),episode:EpisodeId(0),encounter_index:0,location:content.population.start,raid:None,expedition:None,monster,count:1,boss:None,players,setup,result:FightResult::Defeated,events:vec![],significance:1,digest:[0;32],choices:vec![],rewards:vec![]};
        fight.setup.combatants[0].injuries.push(a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0,part:a2_battle::PartId(0),wound:None,severity:1,permanent:true,treated:false,prosthetic:None});
        world.fights=[(100,vec![PlayerId(0)]),(2,vec![PlayerId(0),PlayerId(0)]),(60,vec![PlayerId(1)])].into_iter().map(|(id,players)|{let mut previous=fight.clone();previous.id=FightId(id);previous.players=players;previous}).collect();
        world.players[1].life=Life::Dead {at:SimTime(40),event:EventId(0)};
        world.chronicle.clear();
        for (time,name,actors) in [(0,"friend-added",vec![0,1]),(30,"near-death",vec![2]),(2,"saved",vec![0,1]),(3,"friend-added",vec![0,1]),(4,"friend-added",vec![0,0]),(5,"friend-added",vec![0,1,2]),(6,"friend-added",vec![2,3])] {
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            world.chronicle.push(ChronicleEvent {id,time:SimTime(time),kind:content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors:actors.into_iter().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:None,value:0,expedition:None,fact:None,second:None});
        }
        for item in &mut world.items {
            item.upgrades=vec![(SimTime(1),PlayerId(2),1,true),(SimTime(8),PlayerId(3),2,false),(SimTime(20),PlayerId(3),2,true)];
            item.mended=Some(a2_sim::state::Mend {time:SimTime(20),by:Some(PlayerId(3)),quality:1,count:1});
        }
        let index=DossierIndex::new(&world,&content);
        let before=index.dossier(&fight);assert_eq!(before,scalar_dossier(&world,&content,&fight));
        assert_eq!(before.people[0].history,vec![History::Scarred,History::Survivor]);
        assert!(before.people[1].history.is_empty());
        assert_eq!(before.relations.len(),2,"the unrelated future event cuts off every later relation");
        assert!(!before.items.is_empty(),"the fixture carries world items");
        assert!(before.items.iter().all(|item|item.maker.as_ref().is_some_and(|maker|maker.key==2)&&item.repairs.is_empty()));
        fight.time=SimTime(40);
        let after=index.dossier(&fight);assert_eq!(after,scalar_dossier(&world,&content,&fight));
        assert_eq!(after.relations.len(),4,"friendship is symmetric, duplicate actors add one self relation, rescue is directed");
        assert!(after.items.iter().all(|item|item.maker.as_ref().is_some_and(|maker|maker.key==3)&&item.repairs.iter().map(|repair|repair.key).collect::<Vec<_>>()==[3]));
        assert!(after.relations.contains(&(fight.actor(PlayerId(0)).unwrap(),fight.actor(PlayerId(1)).unwrap(),Relation::SavedBy)));
        fight.players=vec![PlayerId(2),PlayerId(3)];
        assert_eq!(index.dossier(&fight),scalar_dossier(&world,&content,&fight));
        fight.players.clear();
        assert_eq!(index.dossier(&fight),scalar_dossier(&world,&content,&fight));
        fight.players=vec![PlayerId(0),PlayerId(1)];
        drop(index);
        world.chronicle.seal(5,|event|event.id==EventId(1));
        assert!(world.chronicle.sealed_bytes()>0);
        assert!(!world.chronicle.iter().any(|event|event.id==EventId(0)));
        let index=DossierIndex::new(&world,&content);
        assert_eq!(index.dossier(&fight),after);
        fight.time=SimTime(10);
        assert_eq!(index.dossier(&fight),before);
        fight.time=SimTime(40);
        fight.players=vec![PlayerId(2),PlayerId(3)];
        assert!(index.dossier(&fight).people.iter().all(|person|!person.history.contains(&History::Survivor)));
        fight.players.clear();
        assert!(index.dossier(&fight).people.iter().all(|person|person.name.is_empty()&&person.history.is_empty()));
    }

    #[test]
    fn an_injury_reads_in_a_history_as_it_does_in_a_journal() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let world=crate::test_run::told_world(&a2_cardinal::compile(&directory).unwrap(),&a2_cardinal::battle::compile_battle_unlocked(&directory).unwrap().0,0);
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
