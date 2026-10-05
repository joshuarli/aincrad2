use std::collections::{BTreeMap, BTreeSet};
use a2_base::ids::{EventId, PlayerId};
use a2_content::{Content, LocationKind};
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
    let kind = |event: &a2_sim::state::ChronicleEvent| content.chronicle_kinds[event.kind.index()].name.as_str();
    let mut upgraded: BTreeMap<PlayerId, (BTreeSet<PlayerId>, Vec<EventId>)> = BTreeMap::new();
    let mut sold: BTreeMap<PlayerId, (BTreeSet<PlayerId>, Vec<EventId>)> = BTreeMap::new();
    let mut joint_hunts: BTreeMap<[PlayerId;3], Vec<EventId>> = BTreeMap::new();
    for event in &world.chronicle {
        match kind(event) {
            "party-hunt" => {
                let mut members=event.actors.clone();members.sort();members.dedup();
                for a in 0..members.len() {for b in a+1..members.len() {for c in b+1..members.len() {
                    joint_hunts.entry([members[a],members[b],members[c]]).or_default().push(event.id);
                }}}
            }
            "upgrade-success" | "upgrade" if event.value > 0 && event.actors.len() >= 2 && event.actors[0] != event.actors[1] => {
                let entry = upgraded.entry(event.actors[0]).or_default();
                entry.0.insert(event.actors[1]); entry.1.push(event.id);
            }
            "fact-sold" | "guide-sold" if event.actors.len() >= 2 && event.actors[0] != event.actors[1] => {
                let entry = sold.entry(event.actors[0]).or_default();
                entry.0.insert(event.actors[1]); entry.1.push(event.id);
            }
            "proposal-refused" | "commitment-refused" | "career-change" => {
                let chain = crate::history::causal_chain(world, event.id);
                let cause = if kind(event) == "proposal-refused" || kind(event) == "commitment-refused" { "commitment-broken" } else { "death" };
                if let Some(prior) = chain.iter().find(|prior| {
                    if kind(prior)!=cause || prior.time>=event.time {return false;}
                    if cause=="death" {return true;}
                    if event.actors.len()<2 || prior.actors.first()!=event.actors.get(1) {return false;}
                    let wronged=event.actors[0];
                    prior.actors.get(1)==Some(&wronged) || prior.commitment.and_then(|id|world.commitments.get(id.index()))
                        .is_some_and(|commitment|commitment.created_by==wronged||commitment.recipient==wronged)
                }) {
                    matches.push(Detection {pattern:if cause=="death" {"death-caused-career-change"}else{"broken-commitment-refusal"}.into(),
                        actors:event.actors.clone(),evidence:vec![prior.id,event.id]});
                }
            }
            "death" if matches!(content.locations[event.location.index()].kind, LocationKind::Labyrinth | LocationKind::Boss) => {
                let causes=crate::history::causal_chain(world,event.id);
                let stale=if content.locations[event.location.index()].kind==LocationKind::Boss {
                    causes.iter().filter(|cause|kind(cause)=="boss-surprise").any(|cause|cause.reasons.iter().any(|reason| {
                        if let ReasonRef::Belief(fact)=&reason.reference {
                            reason.weight>0&&cause.actors.iter().any(|actor|stale_origin(world,content,*actor,a2_sim::state::FactKey::from(fact),cause.time))
                        }else{false}
                    }))
                }else{event.reasons.iter().any(|reason| {
                    if let ReasonRef::Belief(fact)=&reason.reference {
                        event.actors.first().is_some_and(|actor|stale_origin(world,content,*actor,a2_sim::state::FactKey::from(fact),event.time))
                    }else{false}
                })};
                if stale { matches.push(Detection { pattern: "stale-beta-belief-death".into(), actors:event.actors.clone(), evidence:vec![event.id] }); }
            }
            _ => {}
        }
    }
    for (player, (customers, evidence)) in upgraded {
        if customers.len() >= 5 && world.players[player.index()].mind.career.as_ref().is_some_and(|career| world.content.careers[career.id.index()].name == "smith") {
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
        if record.hops >= 3 && record.value > 0 && content.facts[record.key.kind.index()].name == "location-exists"
            && content.locations.get(record.key.a as usize).is_some_and(|location| location.hidden) {
            let evidence=world.chronicle.iter().rev().find(|event|kind(event)=="fact-learned"&&event.time==record.time&&event.actors.first()==Some(&record.learner)
                &&event.reasons.iter().any(|reason|matches!(&reason.reference,ReasonRef::Belief(fact) if a2_sim::state::FactKey::from(fact)==record.key))).map(|event|vec![event.id]).unwrap_or_default();
            matches.push(Detection { pattern:"hidden-location-three-hops".into(), actors:vec![record.learner], evidence });
        }
    }
    let lowest_field = content.locations.iter().filter(|location| location.kind == LocationKind::Field && !content.is_retired(location.id))
        .min_by_key(|location| (location.level_min, location.id));
    if let Some(field) = lowest_field {
        let town_stayers: Vec<PlayerId> = world.players.iter().filter(|player| {
            let survived_day_three = match player.life { a2_sim::state::Life::Alive => world.time.day() > 3,
                a2_sim::state::Life::Dead { at, .. } => at.day() > 3 };
            survived_day_three && (content.locations[player.body.location.index()].safe || player.body.location==field.id) && !world.chronicle.iter().any(|event| event.time.day() > 3
                && event.actors.contains(&player.id)
                && !content.locations[event.location.index()].safe && event.location != field.id)
        }).map(|player| player.id).collect();
        if town_stayers.len() >= 5 && let Some(boldness) = content.traits.iter().find(|trait_| trait_.name == "boldness") {
            let risk = |player: PlayerId| u64::from(world.players[player.index()].traits[&boldness.id].get());
            let group_sum: u64 = town_stayers.iter().copied().map(risk).sum();
            let population_sum: u64 = world.players.iter().map(|player| risk(player.id)).sum();
            if group_sum * (world.players.len() as u64) < population_sum * (town_stayers.len() as u64) {
                matches.push(Detection { pattern:"low-risk-town-stayers".into(), actors:town_stayers, evidence:world.chronicle.iter().rev().find(|event|kind(event)=="run-ended").map(|event|vec![event.id]).unwrap_or_default() });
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
    for detection in detect(world,content) {
        let Some(definition)=content.storylets.iter().find(|storylet|storylet.kind==a2_content::StoryletKind::Observe&&storylet.requires.len()==1&&storylet.requires[0]==detection.pattern) else {continue;};
        let Some(event)=detection.evidence.last().and_then(|id|world.chronicle.iter().find(|event|event.id==*id)) else {continue;};
        if content.chronicle_kinds[event.kind.index()].name!=definition.anchor {continue;}
        let mut actors=detection.actors;
        if actors.len()>4 {
            let mut rng=a2_sim::rng::stream(world.seed,a2_sim::rng::RngTag::Storylet,u64::from(definition.id.0),u64::from(event.id.0));
            let representative=actors[rng.range(0,actors.len() as u32) as usize];actors=vec![representative];
        }
        candidates.push((event.time,event.id,definition.weight,definition.id,actors,definition.cooldown_minutes));
    }
    candidates.sort_by_key(|(time,event,weight,storylet,actors,_)|(*time,*event,std::cmp::Reverse(*weight),*storylet,actors.clone()));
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
    "stale-beta-belief-death", "broken-commitment-refusal", "recurring-party", "death-caused-career-change"];
pub const OPTIONAL_EMERGENCE_PATTERNS: &[&str] = &["hidden-location-three-hops"];
pub const MVP_REQUIRED_PATTERNS: &[&str] = &["low-risk-town-stayers", "broken-commitment-refusal", "recurring-party"];

fn stale_origin(world:&World,content:&Content,learner:PlayerId,key:a2_sim::state::FactKey,at:a2_base::SimTime)->bool {
    use a2_sim::state::{PropagationRecord, Source};
    fn walk(world:&World,content:&Content,record:&PropagationRecord,before:usize,visited:&mut BTreeSet<(usize,PlayerId,a2_base::SimTime,u8,u32)>)->bool {
        let channel=match record.source {Source::Innate=>(0,0),Source::Observed=>(1,0),Source::Told(player)=>(2,player.0),Source::Book(item)=>(3,item.0)};
        if !visited.insert((before,record.learner,record.time,channel.0,channel.1)){return false;}
        match &record.source {
            Source::Innate=>world.players[record.learner.index()].is_beta && content.beta_pack.iter().any(|beta|beta.stale&&beta.kind==record.key.kind&&beta.a==record.key.a&&beta.b==record.key.b&&beta.value==record.value),
            Source::Observed=>false,
            Source::Told(source)=>world.propagation.iter().enumerate().take(before).rev().find(|(_,prior)|prior.learner==*source&&prior.key==record.key&&prior.value==record.value&&prior.time<=record.time).is_some_and(|(index,prior)|walk(world,content,prior,index,visited)),
            Source::Book(item)=>world.items.get(item.index()).is_some_and(|book| {
                book.author.is_some_and(|author|book.facts.iter().find(|belief|belief.key==record.key&&belief.value==record.value).is_some_and(|belief| {
                    let prior=PropagationRecord {time:belief.learned,learner:author,key:belief.key,value:belief.value,confidence:belief.confidence,source:belief.source.clone(),hops:belief.hops};
                    walk(world,content,&prior,before,visited)
                }))
            }),
        }
    }
    let truth=match content.facts[key.kind.index()].name.as_str() {
        "boss-pattern"=>content.bosses.get(key.a as usize).and_then(|boss|key.b.checked_sub(1).and_then(|phase|boss.phases.get(phase as usize))).map(|phase|i32::from(phase.pattern.0)),
        "zone-danger"=>content.locations.get(key.a as usize).map(|location|i32::from(location.level_max)),
        _=>None,
    };
    world.propagation.iter().enumerate().rev().find(|(_,record)|record.learner==learner&&record.key==key&&record.time<=at)
        .is_some_and(|(index,record)|truth.is_some_and(|truth|record.value!=truth)&&walk(world,content,record,index,&mut BTreeSet::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille,SimTime};
    use a2_base::ids::LocationId;
    use a2_protocol::{Reason,ReasonRef};
    use a2_sim::state::{ChronicleEvent,FactKey,PropagationRecord,Source};

    fn fixture()->(Content,World) {
        let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();(content,world)
    }
    fn event(content:&Content,id:u32,name:&str,actors:Vec<PlayerId>,time:u32)->ChronicleEvent {
        ChronicleEvent {id:EventId(id),time:SimTime(time),kind:content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id,actors,location:LocationId(0),reasons:vec![],item:None,commitment:None,value:0}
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
    fn nonbeta_victim_stale_belief_requires_a_stale_innate_origin() {
        let (content,mut world)=fixture();
        let stale=content.beta_pack.iter().find(|fact|fact.stale).unwrap();
        let key=FactKey {kind:stale.kind,a:stale.a,b:stale.b};
        world.players[0].is_beta=true;world.players[3].is_beta=false;world.propagation.clear();
        for learner in 0..4 {world.propagation.push(PropagationRecord {time:SimTime(learner),learner:PlayerId(learner),key,value:stale.value,confidence:Permille::ONE,source:if learner==0 {Source::Innate}else{Source::Told(PlayerId(learner-1))},hops:learner as u8});}
        let mut surprise=event(&content,0,"boss-surprise",vec![PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3)],4);
        surprise.reasons.push(Reason {reference:ReasonRef::Belief(key.into()),weight:850});world.chronicle.push(surprise);
        let mut death=event(&content,1,"death",vec![PlayerId(3)],4);
        death.location=content.locations.iter().find(|location|location.kind==LocationKind::Boss).unwrap().id;
        death.reasons.push(Reason {reference:ReasonRef::Belief(key.into()),weight:-100});
        death.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:1000});world.chronicle.push(death);
        assert!(detect(&world,&content).iter().any(|d|d.pattern=="stale-beta-belief-death"));
        world.propagation[0].source=Source::Observed;
        assert!(!detect(&world,&content).iter().any(|d|d.pattern=="stale-beta-belief-death"));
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
