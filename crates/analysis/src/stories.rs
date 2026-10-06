use std::collections::{BTreeMap, BTreeSet};
use a2_base::ids::{EventId, PlayerId};
use a2_content::{Content, LocationKind};
use a2_content::runtime::{CareerName, ChronicleName, FactName, TraitName};
use a2_protocol::ReasonRef;
use a2_sim::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Detection {
    pub pattern: String,
    pub actors: Vec<PlayerId>,
    pub evidence: Vec<EventId>,
}

/// Recognition reads evidence without inserting desired outcomes into simulation state.
pub fn detect(world: &World, content: &Content) -> Vec<Detection> {
    let mut matches = Vec::new();
    let kind = |event: &a2_sim::state::ChronicleEvent| content.runtime.chronicle_name(event.kind);
    let mut upgraded: BTreeMap<PlayerId, (BTreeSet<PlayerId>, Vec<EventId>)> = BTreeMap::new();
    let mut sold: BTreeMap<PlayerId, (BTreeSet<PlayerId>, Vec<EventId>)> = BTreeMap::new();
    let mut joint_hunts: BTreeMap<[PlayerId;3], Vec<EventId>> = BTreeMap::new();
    let mut left_town = vec![false; world.players.len()];
    let lowest_field = content.locations.iter().filter(|location| location.kind == LocationKind::Field && !content.is_retired(location.id))
        .min_by_key(|location| (location.level_min, location.id));
    let tracked_hidden = |record: &&a2_sim::state::PropagationRecord| record.hops >= 3 && record.value > 0
        && content.runtime.fact_name(record.key.kind) == Some(FactName::LocationExists)
        && content.locations.get(record.key.a as usize).is_some_and(|location| location.hidden);
    // Only propagated hidden discoveries need learning-event evidence. Later chronicle
    // occurrences overwrite earlier ones just as a reverse search did.
    let mut learned: BTreeMap<_, Option<EventId>> = world.propagation.iter().filter(tracked_hidden)
        .map(|record| ((record.time, record.learner, record.key), None)).collect();
    for event in &world.chronicle {
        if event.time.day() > 3 && !content.locations[event.location.index()].safe
            && lowest_field.is_none_or(|field| event.location != field.id) {
            for actor in &event.actors { left_town[actor.index()] = true; }
        }
        if kind(event) == Some(ChronicleName::FactLearned) && let Some(&learner) = event.actors.first() {
            for reason in &event.reasons {
                if let ReasonRef::Belief(fact) = &reason.reference
                    && let Some(evidence) = learned.get_mut(&(event.time, learner, a2_sim::state::FactKey::from(fact))) {
                    *evidence = Some(event.id);
                }
            }
        }
        match kind(event) {
            Some(ChronicleName::PartyHunt) => {
                let mut members=event.actors.clone();members.sort();members.dedup();
                for a in 0..members.len() {for b in a+1..members.len() {for c in b+1..members.len() {
                    joint_hunts.entry([members[a],members[b],members[c]]).or_default().push(event.id);
                }}}
            }
            Some(ChronicleName::UpgradeSuccess) | Some(ChronicleName::Upgrade) if event.value > 0 && event.actors.len() >= 2 && event.actors[0] != event.actors[1] => {
                let entry = upgraded.entry(event.actors[0]).or_default();
                entry.0.insert(event.actors[1]); entry.1.push(event.id);
            }
            Some(ChronicleName::FactSold) | Some(ChronicleName::GuideSold) if event.actors.len() >= 2 && event.actors[0] != event.actors[1] => {
                let entry = sold.entry(event.actors[0]).or_default();
                entry.0.insert(event.actors[1]); entry.1.push(event.id);
            }
            Some(ChronicleName::ProposalRefused) | Some(ChronicleName::CommitmentRefused) | Some(ChronicleName::CareerChange) => {
                let chain = crate::history::causal_chain(world, event.id);
                let cause = if kind(event) == Some(ChronicleName::ProposalRefused) || kind(event) == Some(ChronicleName::CommitmentRefused) { Some(ChronicleName::CommitmentBroken) } else { Some(ChronicleName::Death) };
                if let Some(prior) = chain.iter().find(|prior| {
                    if kind(prior)!=cause || prior.time>=event.time {return false;}
                    if cause==Some(ChronicleName::Death) {return true;}
                    if event.actors.len()<2 || prior.actors.first()!=event.actors.get(1) {return false;}
                    let wronged=event.actors[0];
                    prior.actors.get(1)==Some(&wronged) || prior.commitment.and_then(|id|world.commitments.get(id.index()))
                        .is_some_and(|commitment|commitment.created_by==wronged||commitment.recipient==wronged)
                }) {
                    matches.push(Detection {pattern:if cause==Some(ChronicleName::Death) {"death-caused-career-change"}else{"broken-commitment-refusal"}.into(),
                        actors:event.actors.clone(),evidence:vec![prior.id,event.id]});
                }
            }
            _ => {}
        }
    }
    for (player, (customers, evidence)) in upgraded {
        if customers.len() >= 5 && world.players[player.index()].mind.career.as_ref().is_some_and(|career| world.content.runtime.career_name(*career) == Some(CareerName::Smith)) {
            matches.push(Detection { pattern:"specialist-smith".into(), actors:vec![player], evidence });
        }
    }
    for (player, (customers, evidence)) in sold {
        if customers.len() >= 5 { matches.push(Detection { pattern:"information-broker".into(), actors:vec![player], evidence }); }
    }
    for (members,evidence) in joint_hunts {
        if evidence.len()>=5 {matches.push(Detection {pattern:"recurring-party".into(),actors:members.to_vec(),evidence});}
    }
    for record in &world.propagation {
        if record.hops >= 3 && record.value > 0 && content.runtime.fact_name(record.key.kind) == Some(FactName::LocationExists)
            && content.locations.get(record.key.a as usize).is_some_and(|location| location.hidden) {
            let evidence=learned.get(&(record.time,record.learner,record.key)).copied().flatten().into_iter().collect();
            matches.push(Detection { pattern:"hidden-location-three-hops".into(), actors:vec![record.learner], evidence });
        }
    }
    if let Some(field) = lowest_field {
        let town_stayers: Vec<PlayerId> = world.players.iter().filter(|player| {
            let survived_day_three = match player.life { a2_sim::state::Life::Alive => world.time.day() > 3,
                a2_sim::state::Life::Dead { at, .. } => at.day() > 3 };
            survived_day_three && (content.locations[player.body.location.index()].safe || player.body.location==field.id)
                && !left_town[player.id.index()]
        }).map(|player| player.id).collect();
        if town_stayers.len() >= 5 && let Some(boldness) = content.runtime.trait_kind(TraitName::Boldness) {
            let risk = |player: PlayerId| u64::from(world.players[player.index()].traits[&boldness].get());
            let group_sum: u64 = town_stayers.iter().copied().map(risk).sum();
            let population_sum: u64 = world.players.iter().map(|player| risk(player.id)).sum();
            if group_sum * (world.players.len() as u64) < population_sum * (town_stayers.len() as u64) {
                matches.push(Detection { pattern:"low-risk-town-stayers".into(), actors:town_stayers, evidence:world.chronicle.iter().rev().find(|event|kind(event)==Some(ChronicleName::RunEnded)).map(|event|vec![event.id]).unwrap_or_default() });
            }
        }
    }
    matches.sort_by(|a,b| (&a.pattern,&a.actors,&a.evidence).cmp(&(&b.pattern,&b.actors,&b.evidence)));
    matches
}

/// Observe matches are kept outside causal world state and cannot feed agent decisions.
pub fn observe(world:&World,content:&Content)->Vec<a2_sim::state::StoryMatch> {
    use a2_sim::state::StoryMatch;
    let mut candidates=Vec::new();
    let mut definitions=BTreeMap::new();
    for definition in content.storylets.iter().filter(|definition|definition.kind==a2_content::StoryletKind::Observe&&definition.requires.len()==1) {
        definitions.entry(definition.requires[0].as_str()).or_insert(definition);
    }
    for detection in detect(world,content) {
        let Some(definition)=definitions.get(detection.pattern.as_str()) else {continue;};
        let Some(event)=detection.evidence.last().and_then(|id|world.chronicle.get(id.index()).filter(|event|event.id==*id)
            .or_else(||world.chronicle.iter().find(|event|event.id==*id))) else {continue;};
        if content.runtime.storylet(definition.id).anchor!=Some(event.kind) {continue;}
        let mut actors=detection.actors;
        if actors.len()>4 {
            let mut rng=a2_sim::rng::stream(world.seed,a2_sim::rng::RngTag::Storylet,u64::from(definition.id.0),u64::from(event.id.0));
            let representative=actors[rng.range(0,actors.len() as u32) as usize];actors=vec![representative];
        }
        candidates.push((event.time,event.id,definition.weight,definition.id,actors,definition.cooldown_minutes));
    }
    candidates.sort_by(|left,right| (left.0,left.1,std::cmp::Reverse(left.2),left.3,&left.4)
        .cmp(&(right.0,right.1,std::cmp::Reverse(right.2),right.3,&right.4)));
    let mut cooldowns=BTreeMap::new();let mut matched=BTreeSet::new();let mut matches=Vec::new();
    for (time,event,_,storylet,actors,cooldown) in candidates {
        let key=(storylet,actors.clone());
        if cooldowns.get(&key).is_some_and(|until|*until>time)||!matched.insert((storylet,event)){continue;}
        cooldowns.insert(key,time.plus_minutes(u32::from(cooldown)));
        matches.push(StoryMatch {storylet,time,actors,event});
    }
    matches
}

pub const EMERGENCE_PATTERNS: &[&str] = &["specialist-smith", "information-broker", "low-risk-town-stayers",
    "broken-commitment-refusal", "recurring-party", "death-caused-career-change"];
pub const OPTIONAL_EMERGENCE_PATTERNS: &[&str] = &["hidden-location-three-hops"];
pub const MVP_REQUIRED_PATTERNS: &[&str] = &["low-risk-town-stayers", "broken-commitment-refusal", "recurring-party"];

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille, SimTime};
    use a2_base::ids::LocationId;
    use a2_protocol::{Reason,ReasonRef};
    use a2_sim::state::{ChronicleEvent, FactKey, PropagationRecord, Source};

    fn fixture()->(Content,World) {
        let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();(content,world)
    }
    fn event(content:&Content,id:u32,name:&str,actors:Vec<PlayerId>,time:u32)->ChronicleEvent {
        ChronicleEvent {id:EventId(id),time:SimTime(time),kind:content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors,location:LocationId(0),reasons:vec![],item:None,commitment:None,value:0,expedition:None}
    }
    #[test]
    fn town_stayers_use_each_players_actual_post_day_three_attendance() {
        let (content, mut world) = fixture();
        world.time = SimTime(5 * a2_base::time::MINUTES_PER_DAY);
        let boldness = content.traits.iter().find(|trait_| trait_.name == "boldness").unwrap().id;
        let field = content.locations.iter().filter(|location| location.kind == LocationKind::Field && !content.is_retired(location.id))
            .min_by_key(|location| (location.level_min, location.id)).unwrap().id;
        let dangerous = content.locations.iter().find(|location| location.kind == LocationKind::Labyrinth).unwrap().id;
        for player in &mut world.players { player.traits.insert(boldness, if player.id.0 < 5 { Permille::ZERO } else { Permille::ONE }); }
        for player in 5..world.players.len() as u32 {
            let mut visit = event(&content, player - 5, "travel-arrived", vec![PlayerId(player)], 4 * a2_base::time::MINUTES_PER_DAY);
            visit.location = dangerous;
            world.chronicle.push(visit);
        }
        let mut earlier = event(&content, world.chronicle.len() as u32, "travel-arrived", vec![PlayerId(0)], 3 * a2_base::time::MINUTES_PER_DAY - a2_base::time::T0_MINUTE_OF_DAY);
        earlier.location = dangerous;
        world.chronicle.push(earlier);
        let mut field_visit = event(&content, world.chronicle.len() as u32, "travel-arrived", vec![PlayerId(1)], 4 * a2_base::time::MINUTES_PER_DAY);
        field_visit.location = field;
        world.chronicle.push(field_visit);
        let matches = detect(&world, &content);
        let stayers = matches.iter().find(|detection| detection.pattern == "low-risk-town-stayers").unwrap();
        assert_eq!(stayers.actors, (0..5).map(PlayerId).collect::<Vec<_>>());
    }

    #[test]
    fn propagation_evidence_keeps_the_latest_matching_learning_event() {
        let (content, mut world) = fixture();
        let location = content.locations.iter().find(|location| location.hidden).unwrap().id;
        let kind = content.facts.iter().find(|kind| kind.name == "location-exists").unwrap().id;
        let key = FactKey { kind, a: u32::from(location.0), b: 0 };
        world.propagation = vec![PropagationRecord { time: SimTime(1), learner: PlayerId(0), key, value: 1, confidence: Permille::ONE, source: Source::Told(PlayerId(1)), hops: 3 }];
        for id in 0..2 {
            let mut learned = event(&content, id, "fact-learned", vec![PlayerId(0)], 1);
            learned.reasons.push(Reason { reference: ReasonRef::Belief(key.into()), weight: 100 });
            world.chronicle.push(learned);
        }
        let matches = detect(&world, &content);
        let propagation = matches.iter().find(|detection| detection.pattern == "hidden-location-three-hops").unwrap();
        assert_eq!(propagation.evidence, vec![EventId(1)]);
    }

    #[test]
    fn recurring_party_requires_the_same_core_in_actual_hunts() {
        let (content,mut world)=fixture();
        for id in 0..5 {world.chronicle.push(event(&content,id,"party-hunt",vec![PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3+id)],id+1));}
        assert!(detect(&world,&content).iter().any(|d|d.pattern=="recurring-party"&&d.actors==vec![PlayerId(0),PlayerId(1),PlayerId(2)]&&d.evidence.len()==5));
        world.chronicle[4].actors=vec![PlayerId(0),PlayerId(1),PlayerId(9)];
        assert!(!detect(&world,&content).iter().any(|d|d.pattern=="recurring-party"));
    }
    #[test]
    fn refusal_requires_a_causal_break_between_the_same_two_players() {
        let (content,mut world)=fixture();
        let broken=event(&content,0,"commitment-broken",vec![PlayerId(1),PlayerId(0)],1);
        let mut refusal=event(&content,1,"commitment-refused",vec![PlayerId(0),PlayerId(1)],2);
        refusal.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:-420});
        world.chronicle=vec![broken,refusal];
        assert!(detect(&world,&content).iter().any(|d|d.pattern=="broken-commitment-refusal"&&d.evidence==vec![EventId(0),EventId(1)]));
        world.chronicle[0].actors=vec![PlayerId(2),PlayerId(3)];
        assert!(!detect(&world,&content).iter().any(|d|d.pattern=="broken-commitment-refusal"));
    }
}
