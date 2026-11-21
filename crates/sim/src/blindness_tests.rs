//! A person cannot know what nothing they perceived, were told or remember says. Each test here
//! changes something one named person has no way to know and requires that person's observation
//! and decision to stay exactly as they were, at every wake, through both views of the world.
use a2_base::ids::*;
use a2_protocol::{Bundle,Good,Turn};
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

#[derive(serde::Deserialize)]
struct HiddenTruth {
    route_to:LocationId,
    monster:MonsterId,
    rumor_value:i32,
}

#[derive(serde::Deserialize)]
struct PairedHiddenFixture {
    protocol:u32,
    save_format:u32,
    actor:PlayerId,
    hidden_truths:[HiddenTruth;2],
    pre_action:Turn,
    observation:a2_protocol::Observation,
}

#[test]
fn paired_hidden_worlds_preserve_observation_and_decision_after_restore() {
    use a2_content::{EdgeDef,EncounterGroupDef,EncounterTableDef,LocationKind};
    let fixture:PairedHiddenFixture=serde_json::from_str(include_str!("../../../tests/conformance/paired-hidden-worlds-v43.json")).unwrap();
    assert_eq!((fixture.protocol,fixture.save_format),(43,77));
    let make_world=|route_offset:usize,rumor:i32| {
        let base=town_world();
        let town=base.players[0].body.location;
        let mut content=(*base.content).clone();
        let table_base=content.encounter_tables.len();
        let location_base=content.locations.len();
        let location_ids=[LocationId(u16::try_from(location_base).unwrap()),LocationId(u16::try_from(location_base+1).unwrap())];
        for (offset,(id,name)) in location_ids.into_iter().zip(["Hidden Hollow","Hidden Den"]).enumerate() {
            let mut location=content.locations[1].clone();
            location.id=id;location.name=name.into();location.kind=LocationKind::Field;location.safe=false;location.hidden=true;location.encounter_table=Some(EncounterTableId(u16::try_from(table_base+offset).unwrap()));
            content.locations.push(location);
        }
        let route=location_ids[route_offset];
        let edge_id=EdgeId(u16::try_from(content.edges.len()).unwrap());
        content.edges.push(EdgeDef {id:edge_id,from:town,to:route,minutes:40,hidden:true,encounter_rate:0,difficulty:0,opens:Default::default()});
        let monsters=[content.monsters[0].id,content.monsters[1].id];
        content.encounter_tables.extend([
            EncounterTableDef {id:EncounterTableId(u16::try_from(table_base).unwrap()),name:"Hollow".into(),groups:vec![EncounterGroupDef {monster:monsters[0],count:1,weight:1}]},
            EncounterTableDef {id:EncounterTableId(u16::try_from(table_base+1).unwrap()),name:"Den".into(),groups:vec![EncounterGroupDef {monster:monsters[1],count:1,weight:1}]},
        ]);
        content.resolve_runtime().unwrap();
        let mut world=World::new_shared(std::sync::Arc::new(content),base.battle.clone(),71);
        for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;}
        let kind=world.content.runtime.fact(a2_content::runtime::FactName::Reputation).unwrap();
        world.players[1].beliefs=vec![crate::state::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::state::FactKey {kind,a:0,b:0},value:rumor,confidence:a2_base::Permille::ONE,source:crate::state::Source::Told(PlayerId(0)),hops:1,learned:world.time,contested:false}];
        world
    };
    let worlds=[make_world(0,700),make_world(1,-700)];
    let observer=fixture.actor;
    let expected_truths=fixture.hidden_truths;
    for (world,truth) in worlds.iter().zip(expected_truths.iter()) {
        let edge=world.content.edges.last().unwrap();
        assert!(edge.hidden);
        assert_eq!(edge.to,truth.route_to);
        let table=world.content.locations[edge.to.index()].encounter_table.unwrap();
        assert_eq!(world.content.encounter_tables[table.index()].groups[0].monster,truth.monster);
        assert_eq!(world.players[1].beliefs[0].value,truth.rumor_value);
    }
    let mut expected=fixture.observation;
    expected.protocol=a2_protocol::PROTOCOL_VERSION;
    let observation=worlds[0].observe(observer);
    assert_eq!(observation,worlds[1].observe(observer));
    assert_eq!(observation,expected);
    let action=crate::agent::decide(&observation,&worlds[0].content);
    assert_eq!(action,fixture.pre_action);
    assert_eq!(action,crate::agent::decide(&worlds[1].observe(observer),&worlds[1].content));
    for world in &worlds {
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(expected,restored.observe(observer));
    }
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

/// What somebody else makes of people, the observer among them, is theirs: it shows in nothing the
/// observer perceives, and holding an impression moves nothing else of its holder's.
#[test]
fn another_persons_impressions_are_unknown_to_a_bystander_and_to_whoever_they_are_of() {
    use crate::impressions::tests::{first_hand,held,town_world as people};
    let (holder,them,bystander)=(PlayerId(5),PlayerId(2),PlayerId(1));
    for observer in [them,bystander] {
        assert_blind(people(None),observer,3,|world|{
            let day=world.time.day();
            // One person comes to hold that another failed them twice, and a third that the same one stood by them.
            for name in ["broke-word","abandoned"] {first_hand(world,holder,name,them,Some(holder),day);}
            for name in ["kept-word","treated"] {first_hand(world,PlayerId(6),name,them,Some(PlayerId(6)),day);}
            assert_eq!(held(world,holder),[(them,"let-me-down")]);assert_eq!(held(world,PlayerId(6)),[(them,"stood-by-me")]);
        });
    }
    // An impression changed by hand, with the incidents behind it untouched, shows no more.
    let mut world=people(None);let day=world.time.day();
    for name in ["broke-word","abandoned"] {first_hand(&mut world,holder,name,them,Some(holder),day);}
    assert_blind(world,them,3,|world|world.players[holder.index()].impressions.clear());
}

/// What somebody else presumes of a third person, and how others have answered them, is theirs: it
/// shows in nothing the observer perceives, whether it is of the observer or of someone else.
#[test]
fn another_persons_presumed_entries_and_answer_counts_are_unknown_to_a_bystander_and_to_whoever_they_are_of() {
    use a2_protocol::{AnswerCount,Presumed,PresumedWhat};
    let (holder,other,them,bystander)=(PlayerId(5),PlayerId(6),PlayerId(2),PlayerId(1));
    for observer in [them,bystander] {
        let mut world=town_world();
        // Who knows whom is the same in both worlds; only what is presumed and answered differs.
        // What the observer presumes and has been answered is the observer's own, and is shown to them.
        let ties:Vec<_>=[(holder,them),(holder,other),(other,holder),(other,them),(them,holder),(bystander,holder)].into_iter().filter(|(from,_)|*from!=observer).collect();
        for &(from,to) in &ties {world.ensure_relationship(from,to);}
        let key=world.content.facts.iter().find(|kind|kind.name=="zone-danger").unwrap().id;
        assert_blind(world,observer,3,|world|{
            let now=world.time;
            for (from,to) in ties {
                let at=a2_model::state::tie(&world.players[from.index()].relations,to).unwrap();
                let edge=&mut world.players[from.index()].relations[at];
                edge.presumed=vec![Presumed {what:PresumedWhat::Fact {fact:a2_protocol::FactRef {kind:key,a:1,b:0},value:2},when:now}];
                edge.answers.commercial=AnswerCount {accepted:0,refused:3,unanswered:1};edge.answers.social.accepted=4;
            }
        });
    }
}

/// What the observer has been answered by two people is theirs and moves their turn; what the others
/// were answered by third parties moves nothing of it, with the expected answer weighing in both worlds.
#[test]
fn another_persons_answer_counts_toward_a_third_party_do_not_move_what_the_observer_expects_or_does() {
    use a2_protocol::{AnswerCount,Presumed,PresumedWhat};
    let (observer,first,second,other)=(PlayerId(1),PlayerId(2),PlayerId(3),PlayerId(6));
    let mut world=town_world();
    for (from,to) in [(observer,first),(observer,second),(other,first),(other,observer),(first,second),(second,other)] {world.ensure_relationship(from,to);}
    // The observer has been refused four times by the first and accepted twice by the second, in each class.
    for (to,counts) in [(first,AnswerCount {accepted:0,refused:4,unanswered:0}),(second,AnswerCount {accepted:2,refused:0,unanswered:0})] {
        let at=a2_model::state::tie(&world.players[observer.index()].relations,to).unwrap();
        let answers=&mut world.players[observer.index()].relations[at].answers;
        (answers.commercial,answers.practical,answers.social,answers.information,answers.command)=(counts,counts,counts,counts,counts);
    }
    let key=world.content.facts.iter().find(|kind|kind.name=="zone-danger").unwrap().id;
    assert_blind(world,observer,6,|world|{
        let now=world.time;
        for (from,to) in [(other,first),(other,observer),(first,second),(second,other)] {
            let at=a2_model::state::tie(&world.players[from.index()].relations,to).unwrap();
            let edge=&mut world.players[from.index()].relations[at];
            edge.answers.commercial=AnswerCount {accepted:5,refused:0,unanswered:0};edge.answers.social=AnswerCount {accepted:0,refused:9,unanswered:3};
            edge.presumed=vec![Presumed {what:PresumedWhat::Fact {fact:a2_protocol::FactRef {kind:key,a:1,b:0},value:2},when:now}];
        }
    });
}

/// A boss's pattern known to somebody the observer has no relationship with is that person's: it shows
/// in nothing the observer perceives or decides on.
#[test]
fn a_boss_pattern_known_to_someone_the_observer_has_no_relationship_with_is_unknown_to_them() {
    let (knower,observer)=(PlayerId(5),PlayerId(2));
    let world=town_world();
    let pattern=world.content.facts.iter().find(|kind|world.content.runtime.fact_name(kind.id)==Some(a2_content::runtime::FactName::BossPattern)).expect("the pack has boss patterns").id;
    let boss=world.content.bosses[0].id;
    assert!(world.players[observer.index()].relations.iter().all(|tie|tie.to!=knower)&&world.players[knower.index()].relations.iter().all(|tie|tie.to!=observer));
    assert_blind(world,observer,3,|world|{
        let key=crate::state::FactKey {kind:pattern,a:u32::from(boss.0),b:1};
        let at=world.time;
        world.learn(knower,crate::state::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:a2_base::Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:at,contested:false});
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

/// Whether a hearer went on to find a told thing false is theirs to know. The teller said it and
/// walked on; nothing shows them what the hearer later saw.
#[test]
fn that_a_hearer_found_a_told_fact_wrong_is_unknown_to_its_teller() {
    let mut world=town_world();let (teller,hearer)=(PlayerId(2),PlayerId(5));
    let kind=world.content.runtime.fact(a2_content::runtime::FactName::Reputation).unwrap();
    let key=crate::FactKey {kind,a:6,b:0};
    world.learn(teller,crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:300,confidence:a2_base::Permille::ONE,source:crate::Source::Observed,hops:0,learned:world.time,contested:false});
    let report=world.apply(teller,a2_protocol::Turn {acts:vec![a2_protocol::Act::Tell {to:hearer,facts:vec![a2_protocol::Assertion {cite_source:true,fact:key.into(),value:None}],incidents:Vec::new(),via:None}],action:a2_protocol::Action::Rest {hours:1}});
    assert!(report.act_failures.is_empty()&&report.action_failure.is_none(),"{report:?}");
    assert_eq!(world.knowledge_of(hearer,&key).map(|held|(held.value,held.hops)),Some((300,1)));
    let found_wrong=|world:&World|world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="misinformed").count();
    assert_blind(world,teller,3,|world|{
        // The hearer sees for themself that it is otherwise, while the teller is still about what they were doing.
        let seen=crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:-300,confidence:a2_base::Permille::ONE,source:crate::Source::Observed,hops:0,learned:world.time,contested:false};
        world.learn(hearer,seen);
        assert_eq!(found_wrong(world),1,"the hearer found the teller wrong");
    });
}

/// The same of a particular act: the teller laid a theft at someone's door, and whether the hearer had
/// seen who really did it, and so disbelieved them and thinks the less of them, is the hearer's to know.
#[test]
fn that_a_hearer_disbelieved_a_told_incident_is_unknown_to_its_teller() {
    let (teller,hearer,thief,victim,framed)=(PlayerId(2),PlayerId(5),PlayerId(3),PlayerId(4),PlayerId(6));
    let stole=|world:&World|world.content.incidents.iter().find(|kind|kind.name=="stole").unwrap().id;
    let saw=|world:&mut World,holder:PlayerId|{
        let incident=a2_protocol::Incident {kind:stole(world),doer:thief,target:Some(victim),day:world.time.day(),place:None,source:a2_protocol::IncidentSource::Saw,evidence:a2_protocol::EvidenceStatus {known_origin:Some(a2_protocol::EvidenceId {actor:holder,at:world.time}),observed_at:Some(world.time),..Default::default()},confidence:a2_base::Permille::ONE,hops:0,learned:world.time,status:a2_protocol::IncidentStatus::Held};
        world.hold_incident(holder,incident.clone(),None);incident
    };
    let told_falsely=|hearer_saw:bool|{
        let mut world=town_world();
        let truth=saw(&mut world,teller);if hearer_saw {saw(&mut world,hearer);}
        let lie=a2_protocol::IncidentAssertion {incident:truth.reference(),doer:Some(framed)};
        let report=world.apply(teller,a2_protocol::Turn {acts:vec![a2_protocol::Act::Tell {to:hearer,facts:Vec::new(),incidents:vec![lie],via:None}],action:a2_protocol::Action::Rest {hours:1}});
        assert!(report.act_failures.is_empty()&&report.action_failure.is_none(),"{report:?}");
        world
    };
    let (believed,disbelieved)=(told_falsely(false),told_falsely(true));
    let status=|world:&World|world.players[hearer.index()].incidents.held().iter().find(|held|held.doer==framed).map(|held|held.status);
    assert_eq!((status(&believed),status(&disbelieved)),(Some(a2_protocol::IncidentStatus::Held),Some(a2_protocol::IncidentStatus::Withdrawn)));
    let blamed=|world:&World|world.players[hearer.index()].relations.iter().find(|tie|tie.to==teller).map(|tie|tie.reliability[0]);
    assert!(blamed(&disbelieved)<blamed(&believed),"the hearer who saw otherwise relies less on the teller");
    assert_blind_between(believed,disbelieved,teller,3);
}

/// After tellings, what another holds on whose word is still theirs: the same talk happened, and what
/// the hearer already held, kept or let go does not show.
#[test]
fn another_persons_incidents_after_tellings_are_unknown_to_a_bystander_and_to_the_teller() {
    let (teller,hearer,bystander)=(PlayerId(2),PlayerId(5),PlayerId(1));
    let after_telling=|hearer_holds:usize|{
        let mut world=town_world();
        let kind=world.content.incidents.iter().find(|kind|kind.name=="attacked").unwrap().id;
        let own=|holder:PlayerId,doer:PlayerId,world:&World|a2_protocol::Incident {kind,doer,target:Some(PlayerId(7)),day:world.time.day(),place:None,source:a2_protocol::IncidentSource::Saw,evidence:a2_protocol::EvidenceStatus {known_origin:Some(a2_protocol::EvidenceId {actor:holder,at:world.time}),observed_at:Some(world.time),..Default::default()},confidence:a2_base::Permille::ONE,hops:0,learned:world.time,status:a2_protocol::IncidentStatus::Held};
        let said=own(teller,PlayerId(3),&world);world.hold_incident(teller,said.clone(),None);
        // What the hearer held beforehand differs: nothing, the same act, or acts of other people.
        for doer in [PlayerId(3),PlayerId(4),PlayerId(6)].into_iter().take(hearer_holds) {let held=own(hearer,doer,&world);world.hold_incident(hearer,held,None);}
        let report=world.apply(teller,a2_protocol::Turn {acts:vec![a2_protocol::Act::Tell {to:hearer,facts:Vec::new(),incidents:vec![a2_protocol::IncidentAssertion {incident:said.reference(),doer:None}],via:None}],action:a2_protocol::Action::Rest {hours:1}});
        assert!(report.act_failures.is_empty()&&report.action_failure.is_none(),"{report:?}");
        world
    };
    assert_ne!(after_telling(0).players[hearer.index()].incidents,after_telling(1).players[hearer.index()].incidents);
    for observer in [teller,bystander] {for held in [1,3] {assert_blind_between(after_telling(0),after_telling(held),observer,3);}}
}

/// The helper itself must be able to fail: the observer's own purse is known to them.
#[test]
#[should_panic(expected = "the owned observation moved")]
fn the_helper_catches_a_change_the_observer_can_know() {
    assert_blind(town_world(),PlayerId(2),1,|world|world.players[2].wallet+=500);
}

/// The other order, and the longer one: the hearer believed the teller, the teller took to the road, and
/// only then did the hearer see for themself who had done it. A journey is told, when it ends, by the
/// events of its whole length that its traveller knows of, and what the hearer found is none of them.
#[test]
fn that_a_hearer_later_saw_a_told_incident_to_be_false_is_unknown_to_its_teller_mid_episode() {
    let (teller,hearer,thief,victim,framed)=(PlayerId(2),PlayerId(5),PlayerId(3),PlayerId(4),PlayerId(6));
    let mut world=town_world();world.live_encounters=true;
    world.lift(thief,victim,Bundle {goods:vec![Good::Col {amount:10}]}).unwrap();
    let theft=world.crimes.ledger[0].event;assert!(world.crimes.ledger[0].witnesses.is_empty(),"nobody noticed");
    // The teller holds the theft as the thief's and lays it at another's door.
    let stole=world.content.incidents.iter().find(|kind|kind.name=="stole").unwrap().id;
    let truth=a2_protocol::Incident {kind:stole,doer:thief,target:Some(victim),day:world.time.day(),place:None,source:a2_protocol::IncidentSource::Saw,evidence:a2_protocol::EvidenceStatus {known_origin:Some(a2_protocol::EvidenceId {actor:teller,at:world.time}),observed_at:Some(world.time),..Default::default()},confidence:a2_base::Permille::ONE,hops:0,learned:world.time,status:a2_protocol::IncidentStatus::Held};
    world.hold_incident(teller,truth.clone(),None);
    let lie=a2_protocol::IncidentAssertion {incident:truth.reference(),doer:Some(framed)};
    let town=world.players[teller.index()].body.location;
    let road=world.content.edges.iter().filter(|edge|edge.minutes>0&&!edge.hidden&&world.edge_open(edge)).find_map(|edge|if edge.from==town {Some(edge.to)} else if edge.to==town {Some(edge.from)} else {None}).expect("a way out of town");
    let report=world.apply(teller,a2_protocol::Turn {acts:vec![a2_protocol::Act::Tell {to:hearer,facts:Vec::new(),incidents:vec![lie],via:None}],action:a2_protocol::Action::Travel {to:road}});
    assert!(report.act_failures.is_empty()&&report.action_failure.is_none(),"{report:?}");
    let journey=world.players[teller.index()].activity.as_ref().expect("the teller is on the road when it is found out").id;
    assert!(world.live_episodes.iter().any(|episode|episode.activity.id==journey&&episode.before.iter().any(|before|before.id==teller)),"the journey's events are gathered from its start");
    let status=|world:&World|world.players[hearer.index()].incidents.held().iter().find(|held|held.doer==framed).map(|held|held.status);
    assert_eq!(status(&world),Some(a2_protocol::IncidentStatus::Held));
    let found_wrong=|world:&World|world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="misinformed"&&event.actors==[hearer,teller]).count();
    assert_blind(world,teller,3,|world|{
        // While the teller rests, the hearer comes to have seen the theft with their own eyes.
        world.witness_incidents(theft,&[hearer]);
        assert_eq!(status(world),Some(a2_protocol::IncidentStatus::Withdrawn));
        assert_eq!(found_wrong(world),1,"the hearer found the teller wrong, in an event that names the teller");
    });
}

/// A raid call the observer knows of and stands in sight of its caller's company for: whoever else
/// has put their name to it is the caller's and the signers' to know, not the observer's.
#[test]
fn who_else_signed_to_a_call_is_unknown_to_someone_who_only_knows_of_it() {
    use crate::state::{Duty,OStatus,Obligation};
    let observer=PlayerId(2);
    let mut world=town_world();
    let town=world.players[0].body.location;let boss=world.content.bosses[0].id;
    for person in &mut world.players {person.body.level=30;}
    world.join_party(PlayerId(0),PlayerId(3)).unwrap();
    let window=a2_protocol::Window {start:a2_base::SimTime(600),end:a2_base::SimTime(900)};
    world.announce_raid(PlayerId(0),boss,town,window).unwrap();
    for (name,value) in [(a2_content::runtime::FactName::RaidMeeting,600),(a2_content::runtime::FactName::RaidMeetingLocation,i32::from(town.0))] {
        let kind=world.content.runtime.fact(name).unwrap();
        world.learn(observer,crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind,a:u32::from(boss.0),b:0},value,confidence:a2_base::Permille::ONE,source:crate::Source::Observed,hops:0,learned:world.time,contested:false});
    }
    let call=world.standing.commitments.iter().position(|held|matches!(held.proposal,a2_protocol::Proposal::RaidSignup {..})).expect("the call is a commitment");
    let seen=world.observe(observer);
    assert!(seen.here.players.iter().any(|person|person.player==PlayerId(0)&&person.party.is_some()),"the caller is seen with company");
    assert!(seen.commitments.is_empty(),"the observer holds no part of the call");
    assert_blind(world,observer,3,|world|{
        for signer in [PlayerId(5),PlayerId(6)] {
            world.standing.commitments.get_mut(call).expect("commitment remains mutable").obligations.push(Obligation {who:signer,duty:Duty::BePresent,status:OStatus::Pending});
            let id=world.standing.commitments.get(call).expect("commitment ID is valid").id;world.players[signer.index()].standing.commitments.push(id);
        }
    });
}

#[test]
fn raid_board_is_read_at_the_muster_but_not_at_a_non_hub() {
    use a2_content::runtime::FactName;
    let (reader,stranger)=(PlayerId(2),PlayerId(3));
    let mut world=town_world();
    let town=world.players[0].body.location;let boss=world.content.bosses[0].id;
    let afield=world.content.locations.iter().find(|place|place.id!=town).unwrap().id;
    for person in &mut world.players {person.body.level=30;}
    world.players[stranger.index()].body.location=afield;
    let window=a2_protocol::Window {start:a2_base::SimTime(600),end:a2_base::SimTime(900)};
    world.announce_raid(PlayerId(0),boss,town,window).unwrap();
    let key=|world:&World,name|crate::FactKey {kind:world.content.runtime.fact(name).unwrap(),a:u32::from(boss.0),b:0};
    for person in [reader,stranger] {
        assert!(world.knowledge_of(person,&key(&world,FactName::RaidMeeting)).is_none(),"nobody knows of the call before they look");
    }
    world.read_raid_board(reader);world.read_raid_board(stranger);
    let held=|world:&World,person,name|world.knowledge_of(person,&key(world,name)).map(|belief|belief.value);
    assert_eq!(held(&world,reader,FactName::RaidMeeting),Some(600));
    assert_eq!(held(&world,reader,FactName::RaidMeetingLocation),Some(i32::from(town.0)));
    assert_eq!(held(&world,stranger,FactName::RaidMeeting),None);
    assert_eq!(held(&world,stranger,FactName::RaidMeetingLocation),None);
}

#[test]
fn raid_board_at_the_previous_gate_posts_live_floor_boss_calls() {
    use a2_content::runtime::FactName;
    let mut world=town_world();
    let (caller,lower,far,later)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3));
    let gate=|floor|world.content.floor_hub(floor).unwrap();
    let (far_hub,lower_hub,muster)=(gate(1),gate(2),gate(3));
    let floor=world.content.floors.iter().position(|floor|floor.number==3).unwrap();
    let boss=world.content.floors[floor].boss.unwrap();
    world.floors[floor].opened=Some(crate::state::Opening {at:world.time,by:Some(caller)});
    world.floors[floor-1].opened=Some(crate::state::Opening {at:world.time,by:Some(caller)});
    world.players[caller.index()].body.location=muster;
    world.players[lower.index()].body.location=lower_hub;
    world.players[far.index()].body.location=far_hub;
    world.players[later.index()].body.location=lower_hub;
    let window=a2_protocol::Window {start:a2_base::SimTime(600),end:a2_base::SimTime(900)};
    world.announce_raid(caller,boss,muster,window.clone()).unwrap();
    let held=|world:&World,person,name|world.knowledge_of(person,&crate::FactKey {
        kind:world.content.runtime.fact(name).unwrap(),a:u32::from(boss.0),b:caller.0
    }).map(|belief|belief.value);
    assert_eq!(held(&world,lower,FactName::RaidMeeting),None);
    world.read_raid_board(lower);
    world.read_raid_board(far);
    assert_eq!(held(&world,lower,FactName::RaidMeeting),Some(600));
    assert_eq!(held(&world,lower,FactName::RaidMeetingLocation),Some(i32::from(muster.0)));
    assert_eq!(held(&world,far,FactName::RaidMeeting),None);
    world.time=window.start;
    world.read_raid_board(later);
    assert_eq!(held(&world,later,FactName::RaidMeeting),None);
}

#[test]
fn raid_board_does_not_mirror_field_boss_calls_or_meetings_away_from_the_gate() {
    use a2_content::runtime::FactName;
    for field in [false,true] {
        let mut world=town_world();
        let (caller,lower,local)=(PlayerId(0),PlayerId(1),PlayerId(2));
        let floor=world.content.floors.iter().position(|floor|floor.number==3).unwrap();
        let hub=world.content.floor_hub(3).unwrap();
        let boss=if field {world.content.bosses.iter().find(|boss|boss.field&&world.content.runtime.floor_of(boss.location)==3).unwrap().id}
            else {world.content.floors[floor].boss.unwrap()};
        let muster=if field {hub} else {
            let at=world.content.floors[floor].locations.iter().copied().find(|&at|at!=hub).unwrap();
            std::sync::Arc::make_mut(&mut world.content).locations[at.index()].safe=true;
            at
        };
        world.floors[floor].opened=Some(crate::state::Opening {at:world.time,by:Some(caller)});
        world.floors[floor-1].opened=Some(crate::state::Opening {at:world.time,by:Some(caller)});
        world.players[caller.index()].body.location=muster;
        world.players[lower.index()].body.location=world.content.floor_hub(2).unwrap();
        world.players[local.index()].body.location=muster;
        world.announce_raid(caller,boss,muster,a2_protocol::Window {start:a2_base::SimTime(600),end:a2_base::SimTime(900)}).unwrap();
        world.read_raid_board(lower);
        world.read_raid_board(local);
        let key=crate::FactKey {kind:world.content.runtime.fact(FactName::RaidMeetingLocation).unwrap(),a:u32::from(boss.0),b:caller.0};
        assert!(world.knowledge_of(lower,&key).is_none());
        assert_eq!(world.knowledge_of(local,&key).map(|held|held.value),Some(i32::from(muster.0)));
    }
}

#[test]
fn a_call_is_read_when_an_episode_ends_where_it_musters() {
    use a2_content::runtime::FactName;
    let reader=PlayerId(2);
    let mut world=town_world();
    let town=world.players[0].body.location;let boss=world.content.bosses[0].id;
    for person in &mut world.players {person.body.level=30;}
    let window=a2_protocol::Window {start:a2_base::SimTime(600),end:a2_base::SimTime(900)};
    world.announce_raid(PlayerId(0),boss,town,window).unwrap();
    let key=crate::FactKey {kind:world.content.runtime.fact(FactName::RaidMeeting).unwrap(),a:u32::from(boss.0),b:0};
    assert!(world.knowledge_of(reader,&key).is_none(),"a resident does not know a call before standing through an episode");
    let report=world.apply(reader,a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:30}});
    assert_eq!(report.action_failure,None);
    world.time=world.players[reader.index()].activity.as_ref().expect("the wait is under way").ends;
    world.complete_episode(reader);
    assert_eq!(world.knowledge_of(reader,&key).map(|belief|belief.value),Some(600));
}

/// Someone coming home from the field to the place a call musters reads it as a person at home, not as
/// part of the outing they have just ended: the learning is no line in the outing's log.
#[test]
fn a_call_read_on_coming_home_from_an_outing_belongs_to_nobody_s_outing() {
    use a2_content::runtime::FactName;
    let walker=PlayerId(2);
    let mut world=town_world();
    let town=world.players[0].body.location;let boss=world.content.bosses[0].id;
    let afield=world.content.locations.iter().find(|place|!place.safe&&world.edge_between(place.id,town).is_some()).expect("a field joins the town").id;
    for person in &mut world.players {person.body.level=30;}
    world.players[walker.index()].body.location=afield;
    world.begin_expedition(walker,&[walker],town);
    let window=a2_protocol::Window {start:a2_base::SimTime(5000),end:a2_base::SimTime(5300)};
    world.announce_raid(PlayerId(0),boss,town,window).unwrap();
    assert_eq!(world.apply(walker,a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Travel {to:town}}).action_failure,None);
    world.queue.clear();
    world.time=world.players[walker.index()].activity.as_ref().expect("the walk is under way").ends;
    world.complete_episode(walker);
    assert_eq!(world.players[walker.index()].body.location,town);
    assert_eq!(world.players[walker.index()].expedition,None,"the outing is over");
    let key=crate::FactKey {kind:world.content.runtime.fact(FactName::RaidMeeting).unwrap(),a:u32::from(boss.0),b:0};
    assert_eq!(world.knowledge_of(walker,&key).map(|belief|belief.value),Some(5000));
    let learned=world.content.runtime.chronicle(a2_content::runtime::ChronicleName::FactLearned).expect("learning is chronicled");
    let reading=world.chronicle.iter().filter(|event|event.kind==learned&&event.actors.contains(&walker)).last().expect("reading the call was chronicled");
    assert_eq!(reading.expedition,None,"the reading is not a line of the outing");
}

/// What the teller said stays what they take the hearer to hold, whatever the hearer did with it: the
/// hearer lost it, or was told otherwise by someone else, and the teller saw neither. The teller's
/// own decision is the same, and so is what they still presume of the hearer.
#[test]
fn that_a_hearer_lost_or_was_told_otherwise_of_a_told_fact_is_unknown_to_its_teller() {
    let (teller,hearer,third)=(PlayerId(2),PlayerId(5),PlayerId(6));
    let mut world=town_world();
    let kind=world.content.runtime.fact(a2_content::runtime::FactName::Reputation).unwrap();
    let key=crate::FactKey {kind,a:6,b:0};
    let hold=|value:i32,source:crate::Source,hops:u8,world:&World|crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:a2_base::Permille::ONE,source,hops,learned:world.time,contested:false};
    let said=hold(300,crate::Source::Observed,0,&world);world.learn(teller,said);
    let report=world.apply(teller,a2_protocol::Turn {acts:vec![a2_protocol::Act::Tell {to:hearer,facts:vec![a2_protocol::Assertion {cite_source:true,fact:key.into(),value:None}],incidents:Vec::new(),via:None}],action:a2_protocol::Action::Rest {hours:1}});
    assert!(report.act_failures.is_empty()&&report.action_failure.is_none(),"{report:?}");
    let ring=|world:&World|{let edges=&world.players[teller.index()].relations;edges[a2_model::state::tie(edges,hearer).unwrap()].presumed.clone()};
    assert_eq!(ring(&world).len(),1,"the teller takes the hearer to hold what they said");
    assert_blind(world.clone(),teller,3,|world|world.players[hearer.index()].beliefs.retain(|held|held.key!=key));
    assert_blind(world.clone(),teller,3,|world|{
        let other=hold(-300,crate::Source::Told(third),1,world);world.learn(hearer,other);
        assert_eq!(world.knowledge_of(hearer,&key).map(|held|held.value),Some(-300));
    });
    let mut forgot=world.clone();forgot.players[hearer.index()].beliefs.retain(|held|held.key!=key);
    assert_eq!(ring(&forgot),ring(&world),"nothing the hearer did reaches the teller's entry");
}

/// A pattern of the boss's phases held by someone the holder has no relationship with is no part of what the
/// holder can tell or ask, so it leaves their observation and turn as they were.
#[test]
fn a_boss_pattern_known_to_someone_the_holder_has_no_relationship_with_is_unknown_to_the_holder() {
    let (holder,stranger)=(PlayerId(2),PlayerId(6));
    let mut world=town_world();
    let kind=world.content.runtime.fact(a2_content::runtime::FactName::BossPattern).unwrap();
    let key=crate::FactKey {kind,a:0,b:1};
    let hold=|value:i32,world:&World|crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:a2_base::Permille::ONE,source:crate::Source::Observed,hops:0,learned:world.time,contested:false};
    let own=hold(0,&world);world.learn(holder,own);
    assert!(world.players[holder.index()].relations.iter().all(|tie|tie.to!=stranger),"the holder has no relationship with them");
    assert_blind(world,holder,3,|world|{let known=hold(1,world);world.learn(stranger,known);});
}

/// A journal entry shows its reader the reasons of the events they are first of. A reason that
/// points at another event is a pointer into the record: it may name only an event the reader
/// knows of, or the number alone shows how much happened elsewhere.
#[test]
fn a_journal_reason_cites_only_events_its_reader_knows() {
    let mut world=town_world();
    world.run_until(a2_base::SimTime(0).plus_minutes(a2_base::time::MINUTES_PER_DAY*6));
    // The record holds causal pointers to events their readers are not party to, so the check has something to refuse.
    let pointed:usize=world.chronicle.iter().map(|event|event.reasons.iter().filter(|reason|matches!(&reason.reference,a2_protocol::ReasonRef::Event(cause) if event.actors.first().is_some_and(|reader|!world.event_known(&world.chronicle[cause.index()],*reader)))).count()).sum();
    assert!(pointed>0,"the run recorded no reason that cites an event its reader does not know");
    let mut unknown=Vec::new();
    for person in world.players.iter().map(|person|person.id) {
        for entry in world.journal(person) {
            for reason in &entry.reasons {
                if let a2_protocol::ReasonRef::Event(event)=&reason.reference {
                    if !world.event_known(&world.chronicle[event.index()],person) {unknown.push((person,entry.event,*event));}
                }
            }
        }
    }
    assert!(unknown.is_empty(),"journal reasons cite events their reader does not know of: {unknown:?}");
}
