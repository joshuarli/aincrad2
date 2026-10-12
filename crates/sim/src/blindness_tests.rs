//! A person cannot know what nothing they perceived, were told or remember says. Each test here
//! changes something one named person has no way to know and requires that person's observation
//! and decision to stay exactly as they were, at every wake, through both views of the world.
use a2_base::ids::*;
use a2_protocol::{Bundle,Good};
use crate::{Controller,World};

/// Runs `original` and `mutated` side by side while `observer` wakes `wakes` times, and requires
/// the observer's `Observation` and `Turn` to be equal in the two at every wake. Both views are
/// held to it: the owned `Observation` an external controller gets, and the borrowed `AgentView`
/// native decisions read. The two views are not compared with each other: only the owned one
/// carries the storylet offers. The turn the
/// original world's observer chose is applied to both, so the two worlds stay in step.
///
/// The worlds differ in what the observer cannot know and in nothing else; whatever follows from
/// that difference in the rest of the world (the others act on it) is part of the test, and a
/// difference that reaches the observer is the leak it exists to find.
#[track_caller]
pub(crate) fn assert_blind_between(mut original:World,mut mutated:World,observer:PlayerId,wakes:usize) {
    for world in [&mut original,&mut mutated] {world.players[observer.index()].controller=Controller::External(0);}
    for wake in 0..wakes {
        let (here,there)=(original.advance_until_external(),mutated.advance_until_external());
        assert_eq!(here,Some(observer),"wake {wake}: the original world does not wake the observer");
        assert_eq!(there,Some(observer),"wake {wake}: the mutated world does not wake the observer");
        let seen=|world:&World|(world.observe(observer),world.observe_view_minding(observer,world.players[observer.index()].mind.status()).into_observation());
        let ((owned,projected),(owned_mutated,projected_mutated))=(seen(&original),seen(&mutated));
        assert_eq!(owned,owned_mutated,"wake {wake}: the owned observation moved");
        assert_eq!(projected,projected_mutated,"wake {wake}: the borrowed view moved");
        let (turn,turn_mutated)=(crate::agent::decide(&original.observe(observer),&original.content),crate::agent::decide(&mutated.observe(observer),&mutated.content));
        assert_eq!(turn,turn_mutated,"wake {wake}: the turn from the owned observation moved");
        let borrowed=|world:&World|crate::agent::decide_view(&world.observe_view_minding(observer,world.players[observer.index()].mind.status()),&world.content);
        assert_eq!(borrowed(&original),borrowed(&mutated),"wake {wake}: the turn from the borrowed view moved");
        let chosen=turn;
        original.apply(observer,chosen.clone());mutated.apply(observer,chosen);
    }
}

/// `mutate` changes something `observer` has no way to know in a copy of `world`.
#[track_caller]
pub(crate) fn assert_blind(world:World,observer:PlayerId,wakes:usize,mutate:impl FnOnce(&mut World)) {
    let mut mutated=world.clone();mutate(&mut mutated);
    assert_blind_between(world,mutated,observer,wakes);
}

fn town_world()->World {
    let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=8;content.population.cast=false;content.resolve_runtime().unwrap();
    let mut world=World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),71);
    let town=world.content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Town).unwrap().id;
    std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=0;
    for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;}
    world
}

/// Everyone is in the same town, so nobody's sight of anyone changes with who lifted.
fn theft_by(thief:PlayerId,victim:PlayerId)->World {
    let mut world=town_world();
    world.lift(thief,victim,Bundle {goods:vec![Good::Col {amount:10}]}).unwrap();
    world
}

#[test]
fn who_did_an_unnoticed_theft_is_unknown_to_a_bystander() {
    assert!(theft_by(PlayerId(0),PlayerId(1)).crimes.ledger[0].witnesses.is_empty(),"nobody noticed");
    // The thief alone holds the theft as an incident, in each world, and it reaches nobody else's view.
    for thief in [PlayerId(0),PlayerId(3)] {
        let world=theft_by(thief,PlayerId(1));assert!(world.content.tuning.incident_limit>0);
        assert_eq!(world.players.iter().filter(|person|!person.incidents.is_empty()).map(|person|person.id).collect::<Vec<_>>(),[thief]);
    }
    assert_blind_between(theft_by(PlayerId(0),PlayerId(1)),theft_by(PlayerId(3),PlayerId(1)),PlayerId(2),3);
}

#[test]
fn who_did_an_unnoticed_theft_is_unknown_to_the_victim() {
    assert_blind_between(theft_by(PlayerId(0),PlayerId(1)),theft_by(PlayerId(3),PlayerId(1)),PlayerId(1),3);
}

#[test]
fn another_persons_purse_is_unknown_to_a_bystander() {
    assert_blind(town_world(),PlayerId(2),3,|world|world.players[5].wallet+=500);
}

/// What somebody else holds of a particular act, even one said to be the observer's own, is theirs.
#[test]
fn another_persons_incidents_are_unknown_to_a_bystander() {
    let observer=PlayerId(2);
    assert_blind(town_world(),observer,3,|world|{
        let stole=world.content.incidents.iter().find(|kind|kind.name=="stole").unwrap().id;
        let told=|doer:PlayerId,target:PlayerId,by:PlayerId,world:&World|a2_protocol::Incident {kind:stole,doer,target:Some(target),day:world.time.day(),place:None,source:a2_protocol::IncidentSource::Told {by},evidence:a2_protocol::EvidenceStatus {known_origin:Some(a2_protocol::EvidenceId {actor:by,at:world.time}),..Default::default()},confidence:a2_base::Permille::new(700),hops:1,learned:world.time,status:a2_protocol::IncidentStatus::Held};
        for (holder,doer,target,by) in [(PlayerId(5),observer,PlayerId(1),PlayerId(4)),(PlayerId(4),PlayerId(6),observer,PlayerId(5)),(PlayerId(1),observer,PlayerId(1),PlayerId(1))] {
            let incident=told(doer,target,by,world);
            assert_eq!(world.hold_incident(holder,incident,None),a2_model::incident::Kept::New);
        }
    });
}

/// The event an incident was learned at is the simulation's bookkeeping, as it is for a belief: the
/// holder's own view shows the incident and not the record.
#[test]
fn the_event_an_incident_was_learned_at_is_unknown_to_its_holder() {
    let mut world=town_world();let holder=PlayerId(2);
    let stole=world.content.incidents.iter().find(|kind|kind.name=="stole").unwrap().id;
    let talk=world.record(crate::receipt::Receipt::Conversation {speaker:PlayerId(0),partner:holder},world.players[holder.index()].body.location);
    let told=a2_protocol::Incident {kind:stole,doer:PlayerId(5),target:Some(PlayerId(1)),day:world.time.day(),place:None,source:a2_protocol::IncidentSource::Told {by:PlayerId(0)},evidence:Default::default(),confidence:a2_base::Permille::new(700),hops:1,learned:world.time,status:a2_protocol::IncidentStatus::Held};
    let mut mutated=world.clone();
    world.hold_incident(holder,told.clone(),Some(talk));mutated.hold_incident(holder,told,None);
    assert_ne!(world.players[2].incidents,mutated.players[2].incidents);assert_eq!(world.observe(holder).me.incidents.len(),1);
    assert_blind_between(world,mutated,holder,3);
}

/// The event a belief was learned at is the simulation's bookkeeping: a person holds the belief, not the record.
#[test]
fn the_event_a_belief_was_learned_at_is_unknown_to_its_holder() {
    let mut world=town_world();let holder=PlayerId(2);
    let kind=world.content.runtime.fact(a2_content::runtime::FactName::Reputation).unwrap();
    let talk=world.record(crate::receipt::Receipt::Conversation {speaker:PlayerId(0),partner:holder},world.players[holder.index()].body.location);
    world.learn_with_causes(holder,crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind,a:5,b:0},value:300,confidence:a2_base::Permille::new(800),source:crate::Source::Told(PlayerId(0)),hops:1,learned:world.time,contested:false},&[talk]);
    assert!(world.players[holder.index()].beliefs.iter().any(|belief|belief.learned_event.is_some()),"the belief is held with its learning");
    assert_blind(world,holder,3,|world|for belief in &mut world.players[2].beliefs {belief.learned_event=None;});
}

/// The helper itself must be able to fail: the observer's own purse is known to them.
#[test]
#[should_panic(expected = "the owned observation moved")]
fn the_helper_catches_a_change_the_observer_can_know() {
    assert_blind(town_world(),PlayerId(2),1,|world|world.players[2].wallet+=500);
}
