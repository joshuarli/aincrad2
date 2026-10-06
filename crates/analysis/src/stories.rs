use std::collections::{BTreeMap, BTreeSet};
use a2_base::ids::{EventId, PlayerId};
use a2_content::Content;
use a2_content::runtime::{CareerName, ChronicleName, FactName};
use a2_protocol::ReasonRef;
use a2_sim::World;
use serde::{Deserialize, Serialize};
use core::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryBridgeError(pub String);

impl fmt::Display for StoryBridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for StoryBridgeError {}

/// Converts the stored chronicle to the observer's typed events. The adapter is the only
/// place that interprets legacy actor slots, numeric payloads and cause references.
pub fn typed_events(world: &World, content: &Content, program: &a2_story::Program) -> Result<Vec<a2_story::Event>, StoryBridgeError> {
        let causes = recorded_causes(world)?;
    world.chronicle.iter().enumerate().map(|(chronicle_index, event)| {
        let kind_name = content.chronicle_kinds.get(event.kind.index()).ok_or_else(|| StoryBridgeError(format!("event {} has an unknown chronicle kind", event.id.0)))?.name.as_str();
        let kind = program.kind_id(kind_name).ok_or_else(|| StoryBridgeError(format!("story pack has no schema for chronicle kind `{kind_name}`")))?;
        let schema = program.schema_def(kind_name).ok_or_else(|| StoryBridgeError(format!("story pack has no schema for chronicle kind `{kind_name}`")))?;
        let mut roles = std::collections::BTreeMap::new();
        let mut actor = 0usize;
        for role in &schema.roles {
            let value = match &role.value_type {
                a2_story::ValueType::Group { domain, max } => {
                    let domain = domain_id(program, domain)?;
                    let mut members = event.actors[actor..].iter().map(|id| a2_story::EntityId { domain, id: id.0 }).collect::<Vec<_>>();
                    members.sort();
                    if members.windows(2).any(|pair| pair[0] == pair[1]) { return Err(StoryBridgeError(format!("event {} repeats a member of group role `{}`", event.id.0, role.name))); }
                    if members.len() > usize::from(*max) { return Err(StoryBridgeError(format!("event {} exceeds the {} member bound for role `{}`", event.id.0, max, role.name))); }
                    actor = event.actors.len();
                    Some(a2_story::Value::Group(members))
                }
                a2_story::ValueType::Id(domain) if domain == "person" => {
                    if let Some(id) = event.actors.get(actor) {
                        actor += 1;
                        Some(a2_story::Value::Entity(a2_story::EntityId { domain: domain_id(program, domain)?, id: id.0 }))
                    } else if role.optional { None }
                    else { return Err(StoryBridgeError(format!("event {} has no actor for role `{}`", event.id.0, role.name))); }
                }
                _ => return Err(StoryBridgeError(format!("schema `{kind_name}` role `{}` is not a player role", role.name))),
            };
            if let Some(value) = value { roles.insert(role.name.clone(), value); }
        }
        if actor != event.actors.len() { return Err(StoryBridgeError(format!("event {} has {} actor slots beyond schema `{kind_name}`", event.id.0, event.actors.len() - actor))); }

        let mut fields = std::collections::BTreeMap::new();
        for field in &schema.fields {
            if let Some(value) = event_field_value(world, content, program, event, &field.name, &field.value_type)? {
                fields.insert(field.name.clone(), value);
            } else if !field.optional {
                return Err(StoryBridgeError(format!("event {} has no value for required field `{}` in schema `{kind_name}`", event.id.0, field.name)));
            }
        }
        let place = a2_story::EntityId { domain: domain_id(program, "location")?, id: u32::from(event.location.0) };
        let direct_causes = if schema.caused { causes[chronicle_index].clone() } else { Vec::new() };
        Ok(a2_story::Event { id: event.id, time: event.time, kind, place, roles, fields, direct_causes })
    }).collect()
}

/// Returns matches with their typed casts, completion events and ordered evidence.
pub fn recognise(program: &a2_story::Program, world: &World, content: &Content) -> Result<Vec<a2_story::StoryMatch>, StoryBridgeError> {
    let events = typed_events(world, content, program)?;
    a2_story::recognise(program, &events).map_err(|error| StoryBridgeError(error.to_string()))
}

/// A compatibility view for reports that only list player participants.
pub fn detections(program: &a2_story::Program, world: &World, content: &Content) -> Result<Vec<Detection>, StoryBridgeError> {
    let person = domain_id(program, "person")?;
    Ok(recognise(program, world, content)?.into_iter().map(|matched| Detection {
        pattern: matched.name,
        actors: matched.cast.into_iter().filter_map(|value| match value {
            a2_story::Value::Entity(entity) if entity.domain == person => Some(PlayerId(entity.id)),
            _ => None,
        }).collect(),
        evidence: matched.evidence,
    }).collect())
}

/// Direct causes use only event and commitment references captured on the event. Memory
/// ring slots are deliberately not consulted because their contents can change later.
pub fn recorded_causes(world: &World) -> Result<Vec<Vec<EventId>>, StoryBridgeError> {
    let mut by_commitment = BTreeMap::<a2_base::ids::CommitmentId, Vec<(u32, EventId)>>::new();
    let mut ids = BTreeMap::<EventId, (u32, usize)>::new();
    for (index, event) in world.chronicle.iter().enumerate() {
        if ids.insert(event.id, (event.time.0, index)).is_some() { return Err(StoryBridgeError(format!("chronicle event id {} is duplicated", event.id.0))); }
    }
    let mut result = Vec::with_capacity(world.chronicle.len());
    for event in &world.chronicle {
        let mut causes = Vec::new();
        for reason in &event.reasons {
            match &reason.reference {
                ReasonRef::Event(cause) => {
                    if let Some((time, _)) = ids.get(cause) && (*time, *cause) < (event.time.0, event.id) { causes.push(*cause); }
                }
                ReasonRef::Commitment(commitment) => {
                    causes.extend(by_commitment.get(commitment).into_iter().flatten().filter(|(time, id)| (*time, *id) < (event.time.0, event.id)).map(|(_, id)| *id));
                }
                _ => {}
            }
        }
        causes.sort();
        causes.dedup();
        result.push(causes);
        if let Some(commitment) = event.commitment { by_commitment.entry(commitment).or_default().push((event.time.0, event.id)); }
    }
    Ok(result)
}

fn domain_id(program: &a2_story::Program, name: &str) -> Result<a2_story::DomainId, StoryBridgeError> {
    program.domain_id(name).ok_or_else(|| StoryBridgeError(format!("story program has no `{name}` value domain")))
}

fn event_field_value(world: &World, content: &Content, program: &a2_story::Program, event: &a2_sim::state::ChronicleEvent, name: &str, ty: &a2_story::ValueType) -> Result<Option<a2_story::Value>, StoryBridgeError> {
    use a2_story::Value;
    let entity = |domain: &str, id: u32| -> Result<Value, StoryBridgeError> { Ok(Value::Entity(a2_story::EntityId { domain: domain_id(program, domain)?, id })) };
    if let Some(item) = event.item {
        if matches!(ty, a2_story::ValueType::Id(domain) if domain == "item") { return Ok(Some(entity("item", item.0)?)); }
        if matches!(ty, a2_story::ValueType::Id(domain) if domain == "item-kind") && (name.ends_with("-kind") || name == "item-kind") {
            let kind = world.items.get(item.index()).ok_or_else(|| StoryBridgeError(format!("event {} names unknown item {}", event.id.0, item.0)))?.kind;
            return Ok(Some(entity("item-kind", u32::from(kind.0))?));
        }
    }
    if matches!(ty, a2_story::ValueType::Id(domain) if domain == "commitment") {
        return event.commitment.map(|id| entity("commitment", id.0)).transpose();
    }
    if matches!(ty, a2_story::ValueType::Fact) {
        let fact = subject_fact(event);
        return fact.map(|fact| fact_value(content, program, fact)).transpose().map(|fact| fact.map(Value::Fact));
    }
    let raw = if name == "hops" { propagation_for(world, event)?.map(|record| i32::from(record.hops)) }
        else if matches!(ty, a2_story::ValueType::Number | a2_story::ValueType::Bool)
            || matches!(ty, a2_story::ValueType::Id(domain) if !matches!(domain.as_str(), "item" | "item-kind" | "commitment")) { Some(event.value) }
        else { None };
    let Some(raw) = raw else { return Ok(None); };
    let value = match ty {
        a2_story::ValueType::Number => Value::Number(raw),
        a2_story::ValueType::Bool => Value::Bool(raw != 0),
        a2_story::ValueType::Id(domain) => {
            let id = u32::try_from(raw).map_err(|_| StoryBridgeError(format!("event {} has a negative id in `{name}`", event.id.0)))?;
            entity(domain, id)?
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
}

/// Fact-learning and fact-sale writers append their subject after copied intention reasons.
fn subject_fact(event: &a2_sim::state::ChronicleEvent) -> Option<&a2_protocol::FactRef> {
    event.reasons.iter().rev().find_map(|reason| match &reason.reference { ReasonRef::Belief(fact) => Some(fact), _ => None })
}

fn propagation_for<'a>(world: &'a World, event: &a2_sim::state::ChronicleEvent) -> Result<Option<&'a a2_sim::state::PropagationRecord>, StoryBridgeError> {
    let learner = event.actors.first().copied();
    let fact = subject_fact(event);
    let (Some(learner), Some(fact)) = (learner, fact) else { return Ok(None); };
    let record = world.propagation.iter().find(|record| record.time == event.time && record.learner == learner && record.key.kind.0 == fact.kind.0 && record.key.a == fact.a && record.key.b == fact.b);
    Ok(record)
}

fn fact_value(content: &Content, program: &a2_story::Program, fact: &a2_protocol::FactRef) -> Result<a2_story::FactValue, StoryBridgeError> {
    let definition = content.facts.get(fact.kind.index()).ok_or_else(|| StoryBridgeError(format!("fact kind {} is outside the world pack", fact.kind.0)))?;
    let values = [fact.a, fact.b];
    let mut arguments = Vec::with_capacity(definition.args.len());
    for (position, kind) in definition.args.iter().enumerate() {
        let value = values.get(position).copied().ok_or_else(|| StoryBridgeError(format!("fact `{}` has too many arguments", definition.name)))?;
        let number = || i32::try_from(value).map(a2_story::Atom::Number).map_err(|_| StoryBridgeError(format!("fact `{}` argument does not fit the story number range", definition.name)));
        let domain = match kind {
            a2_content::FactType::Location => Some("location"), a2_content::FactType::Item => Some("item-kind"), a2_content::FactType::Boss => Some("boss"), a2_content::FactType::Player => Some("person"),
            a2_content::FactType::Skill => Some("skill"), a2_content::FactType::Quest => Some("quest"), a2_content::FactType::Pattern => Some("pattern"), a2_content::FactType::Monster => Some("monster"),
            a2_content::FactType::Water => Some("water"), a2_content::FactType::Chest => Some("chest"), a2_content::FactType::Dwelling => Some("dwelling"), a2_content::FactType::Trap => Some("trap"), a2_content::FactType::Room => Some("hidden-room"), a2_content::FactType::Occupation => Some("career"),
            a2_content::FactType::Bool => { arguments.push(a2_story::Atom::Bool(value != 0)); continue; }
            a2_content::FactType::Phase | a2_content::FactType::Aspect | a2_content::FactType::Minutes | a2_content::FactType::Level | a2_content::FactType::Yield | a2_content::FactType::Col | a2_content::FactType::Time | a2_content::FactType::Opinion | a2_content::FactType::Power | a2_content::FactType::Proficiency | a2_content::FactType::Stock => { arguments.push(number()?); continue; }
        };
        let domain = domain.expect("fact argument types are exhaustive");
        arguments.push(a2_story::Atom::Entity(a2_story::EntityId { domain: domain_id(program, domain)?, id: value }));
    }
    Ok(a2_story::FactValue { kind: a2_story::EntityId { domain: domain_id(program, "fact")?, id: u32::from(fact.kind.0) }, arguments })
}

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
    let tracked_hidden = |record: &&a2_sim::state::PropagationRecord| record.hops >= 3 && record.value > 0
        && content.runtime.fact_name(record.key.kind) == Some(FactName::LocationExists)
        && content.locations.get(record.key.a as usize).is_some_and(|location| location.hidden);
    // Only propagated hidden discoveries need learning-event evidence. Later chronicle
    // occurrences overwrite earlier ones just as a reverse search did.
    let mut learned: BTreeMap<_, Option<EventId>> = world.propagation.iter().filter(tracked_hidden)
        .map(|record| ((record.time, record.learner, record.key), None)).collect();
    for event in &world.chronicle {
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

pub const EMERGENCE_PATTERNS: &[&str] = &["specialist-smith", "information-broker",
    "broken-commitment-refusal", "recurring-party", "death-caused-career-change"];
pub const OPTIONAL_EMERGENCE_PATTERNS: &[&str] = &["hidden-location-three-hops"];
pub const MVP_REQUIRED_PATTERNS: &[&str] = &["recurring-party"];
pub const MVP_REQUIRED_METRICS: &[&str] = &["town_stayers"];

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Permille, SimTime};
    use a2_base::ids::LocationId;
    use a2_content::LocationKind;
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
        assert_eq!(crate::metrics::low_risk_town_stayers(&world, &content), (0..5).map(PlayerId).collect::<Vec<_>>());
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
    fn learned_fact_payload_ignores_inherited_belief_reasons() {
        let (content, mut world) = fixture();
        let location = content.locations.iter().find(|location| location.hidden).unwrap().id;
        let other = content.locations.iter().find(|candidate| candidate.id != location).unwrap().id;
        let kind = content.facts.iter().find(|kind| kind.name == "location-exists").unwrap().id;
        let learned = FactKey { kind, a: u32::from(location.0), b: 0 };
        let inherited = FactKey { kind, a: u32::from(other.0), b: 0 };
        world.propagation.push(PropagationRecord {
            time: SimTime(1), learner: PlayerId(0), key: learned, value: 1,
            confidence: Permille::ONE, source: Source::Told(PlayerId(1)), hops: 3,
        });
        let mut event = event(&content, 0, "fact-learned", vec![PlayerId(0)], 1);
        event.reasons.push(Reason { reference: ReasonRef::Belief(inherited.into()), weight: 500 });
        event.reasons.push(Reason { reference: ReasonRef::Belief(learned.into()), weight: 1000 });
        world.chronicle.push(event);

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let pack = a2_cardinal::story::compile(&root, &[], &content).unwrap();
        let program = a2_story::Program::build(pack.definition).unwrap();
        let typed = typed_events(&world, &content, &program).unwrap();
        let a2_story::Value::Fact(fact) = &typed[0].fields["what"] else { panic!("fact-learned exposes its subject fact"); };
        assert_eq!(fact.arguments, vec![a2_story::Atom::Entity(a2_story::EntityId {
            domain: program.domain_id("location").unwrap(), id: u32::from(location.0),
        })]);
        assert_eq!(typed[0].fields["hops"], a2_story::Value::Number(3));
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
