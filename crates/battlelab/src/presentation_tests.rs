//! Recorder-independent anatomy and knowledge-limited presentation of source facts.
use a2_battle::{ActorId, Battle, Doctrine, Recorder};
use a2_battle::record::EventKind;
use a2_battle_text::reading::{Reading, Source, Viewpoint};
use crate::tests::{human, lab, setup};

#[test]
fn event_only_multihead_reading_matches_full_trace_and_recorder_off_outcome() {
    let lab = lab();
    let mut drake = human(&lab, 1, 1);
    let species = lab.pack.species.iter().position(|species| species.name == "two-headed-drake").unwrap();
    drake.species = a2_battle::SpeciesId(species as u16);
    drake.body = lab.pack.species[species].body;
    drake.doctrine = lab.pack.species[species].doctrine;
    drake.equipment.clear();
    let fight = setup(vec![human(&lab, 0, 0), drake], 11);
    let mut outcomes = Vec::new();
    for recorder in [Recorder::Off, Recorder::Log, Recorder::Full] {
        let mut battle = Battle::new(&lab.pack, &fight, recorder);
        outcomes.push(battle.run(&mut Doctrine::new(&lab.pack)));
    }
    for outcome in &outcomes[1..] {
        assert_eq!(outcomes[0].state_digest, outcome.state_digest);
        assert_eq!(outcomes[0].carryover, outcome.carryover);
        assert_eq!(outcomes[0].deaths, outcome.deaths);
        assert_eq!(outcomes[0].results, outcome.results);
    }
    assert_eq!(outcomes[1].log, outcomes[2].log);
    assert!(!outcomes[1].deaths.is_empty(), "the fixture must exercise a terminal function change");
    for death in &outcomes[1].deaths {
        let died = outcomes[1].log.events.iter().position(|event| matches!(event.kind, EventKind::Died { actor, .. } if actor == death.target)).expect("each recorded death has a semantic event");
        let prior=outcomes[1].log.events[..died].iter().rev().find_map(|event|match event.kind {EventKind::AnatomyChanged {actor,working_heads,working_eyes,sight,..} if actor==death.target=>Some((working_heads,working_eyes,sight)),_=>None});
        if prior!=Some((0,0,false)) {
            assert!(outcomes[1].log.events[died + 1..].iter().any(|event| matches!(event.kind, EventKind::AnatomyChanged { actor, working_heads: 0, working_eyes: 0, sight: false, .. } if actor == death.target)), "a changed terminal function tuple follows the recorded death");
        }
        let final_tuple=outcomes[1].log.events.iter().rev().find_map(|event|match event.kind {EventKind::AnatomyChanged {actor,working_heads,working_eyes,sight,..} if actor==death.target=>Some((working_heads,working_eyes,sight)),_=>None});
        assert_eq!(final_tuple,Some((0,0,false)),"event-only reading records every terminal function change");
    }
    let dossier = a2_battle_text::Dossier::default();
    let source = Source { pack: &lab.pack, text: &lab.text, setup: &fight, dossier: &dossier, log: &outcomes[1].log, trace: None };
    let log_reading = Reading::new(source);
    let full_reading = Reading::new(Source { log: &outcomes[2].log, trace: outcomes[2].trace.as_ref(), ..source });
    assert_eq!(log_reading.beats.iter().map(|beat| &beat.features).collect::<Vec<_>>(), full_reading.beats.iter().map(|beat| &beat.features).collect::<Vec<_>>());
    for death in &outcomes[1].deaths {
        let died=outcomes[1].log.events.iter().position(|event|matches!(event.kind,EventKind::Died {actor,..} if actor==death.target)).unwrap();
        let Some(offset)=outcomes[1].log.events[died+1..].iter().position(|event|matches!(event.kind,EventKind::AnatomyChanged {actor,..} if actor==death.target)) else {continue;};
        let terminal=died+1+offset;
        let beat=&log_reading.beats[log_reading.owner[terminal].unwrap() as usize];
        for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(death.target)] {
            let mut narrator=a2_battle_text::Narrator::new(&log_reading,viewpoint);
            let saying=a2_battle_text::narrate::Saying {beat:beat.id,evidence:beat.evidence.clone(),storylet:None,essential:true};
            assert!(narrator.realize("anatomy-changed",&beat.features,terminal,saying).is_none(),"death does not add a redundant blindness sentence");
        }
    }
    let initial = outcomes[1].log.events.iter().position(|event| matches!(event.kind, EventKind::AnatomyChanged { actor: ActorId(1), live_heads: 2, live_eyes: 2, .. })).expect("multiheaded anatomy is recorded at entry");
    let features = &log_reading.beats[log_reading.owner[initial].unwrap() as usize].features;
    assert_eq!((features.live_heads, features.live_eyes), (Some(2), Some(2)));
    let observer = outcomes[1].log.events.iter().position(|event| matches!(event.kind, EventKind::AnatomyObserved { audience, actor: ActorId(1), .. } if outcomes[1].log.observes(audience,ActorId(0)))).expect("visible structure is recorded for the participant");
    let participant = log_reading.projected_features(features, Viewpoint::Participant(ActorId(0)), observer);
    assert_eq!((participant.live_heads, participant.live_eyes), (Some(2), Some(2)));
    assert_eq!((participant.working_heads, participant.working_eyes, participant.sight), (None, None, None));
    assert!(outcomes[1].log.events.iter().any(|event| matches!(event.kind, EventKind::AnatomyObserved { audience, actor: ActorId(0), live_heads: Some(1), live_eyes: Some(2), .. } if outcomes[1].log.observes(audience,ActorId(1)))), "later entrants observe the unchanged earlier entrant too");
    assert!(outcomes[1].log.events.iter().any(|event| matches!(event.kind, EventKind::ActionStarted { actor: ActorId(1), source, .. } if source.part.is_some())), "the fixture exercises an exact anatomical action source");
}

#[test]
fn focused_head_failure_cancels_its_source_and_untargeted_twin_lacks_that_change() {
    let lab=lab();
    let scenario=lab.scenario("audit-two-headed-drake-heads").unwrap();
    let focused=scenario.instantiate(&lab.pack,1,&scenario.cells()[0]).setup;
    let drake=focused.combatants.last().unwrap().id;
    let run=|fight:&a2_battle::Setup|a2_battle::resolve(&lab.pack,fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    let outcome=run(&focused);
    let changed=outcome.log.events.iter().position(|event|matches!(event.kind,EventKind::AnatomyChanged {actor,working_heads:1,sight:true,..} if actor==drake)).expect("focused blows disable one living head");
    assert!(!outcome.log.events[..changed].iter().any(|event|matches!(event.kind,EventKind::Died {actor,..} if actor==drake)));
    let source_lost=outcome.log.events[changed..].iter().position(|event|matches!(event.kind,EventKind::ActionInterrupted {actor,source,reason:a2_battle::record::InterruptionReason::SourceLost,..} if actor==drake&&source.clock==1)).expect("head failure cancels that head's committed bite")+changed;
    let (other_source,other_started)=outcome.log.events[source_lost+1..].iter().find_map(|event|match event.kind {EventKind::ActionInterrupted {actor,source,started,reason:a2_battle::record::InterruptionReason::Control(a2_battle::state::ControlScope::Body),..} if actor==drake&&source.clock==2=>Some((source,started)),_=>None}).expect("separate body control stops the other committed head");
    assert!(outcome.log.events[..changed].iter().any(|event|event.id==other_started&&matches!(event.kind,EventKind::ActionStarted {actor,source,..} if actor==drake&&source==other_source)),"the body control names the other head's exact committed action");
    let mut untargeted=focused.clone();untargeted.sides[0].orders.clear();
    let near_miss=run(&untargeted);
    assert!(!near_miss.log.events.iter().any(|event|matches!(event.kind,EventKind::AnatomyChanged {actor,working_heads:1,sight:true,..} if actor==drake)),"the same roster and seed without head targeting lack the living head failure");
    assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::AnatomyObserved {audience,actor,working_heads:None,working_eyes:None,sight:None,..} if actor==drake&&outcome.log.observes(audience,ActorId(0)))),"foreign observers do not receive aggregate functional truth");
}

#[test]
fn finite_eye_damage_is_harmful_without_vitality_loss_and_foreign_sight_stays_unknown() {
    let lab=lab();let scenario=lab.scenario("audit-two-headed-drake-eyes").unwrap();
    let fight=scenario.instantiate(&lab.pack,1,&scenario.cells()[0]).setup;
    let drake=fight.combatants.last().unwrap().id;
    let outcome=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    let one_eye=outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::AnatomyObserved {audience,actor,live_eyes:Some(1),working_eyes:None,sight:None,..} if actor==drake&&outcome.log.observes(audience,ActorId(0)))).expect("the participant sees one finite eye remain").id;
    let no_eyes=outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::AnatomyObserved {audience,actor,live_eyes:Some(0),working_eyes:None,sight:None,..} if actor==drake&&outcome.log.observes(audience,ActorId(0)))).expect("the participant sees the finite eye inventory exhausted").id;
    let blind=outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::AnatomyChanged {actor,live_eyes:0,sight:false,..} if actor==drake)).expect("loss of the last eye records actual sight failure").id;
    let harmed:Vec<_>=outcome.log.events.iter().filter_map(|event|matches!(event.kind,EventKind::DamageApplied {target,part:Some(_),amount:1..,vitality:0,..} if target==drake).then_some(event.id)).collect();
    assert!(!harmed.is_empty(),"the fixture exercises structural harm with no vitality loss");
    let dossier=a2_battle_text::Dossier::default();
    let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&fight,dossier:&dossier,log:&outcome.log,trace:None});
    for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(ActorId(0))] {
        let narration=a2_battle_text::narrate(&reading,a2_battle_text::Tier::Full,viewpoint);
        let harm_sentences:Vec<_>=narration.sentences.iter().filter(|sentence|sentence.evidence.iter().any(|event|harmed.contains(event))).collect();
        assert!(!harm_sentences.is_empty(),"structural hits appear in the telling");
        for sentence in harm_sentences {
            assert!(!sentence.text.contains("no harm")&&!sentence.text.contains("any harm")&&!sentence.text.contains("cost it nothing"),"a damaged eye is not narrated as harmless: {}",sentence.text);
        }
        match viewpoint {
            Viewpoint::Omniscient=>assert!(narration.sentences.iter().any(|sentence|sentence.evidence.contains(&blind)&&["could not see","went dark","see nothing"].iter().any(|words|sentence.text.contains(words))),"blindness is told, in whichever of its wordings was chosen"),
            Viewpoint::Participant(_)=>{
                assert!(narration.sentences.iter().any(|sentence|sentence.evidence.contains(&one_eye)&&sentence.text.contains("one eye")),"visible inventory change is told from observer evidence");
                assert!(narration.sentences.iter().any(|sentence|sentence.evidence.contains(&no_eyes)&&sentence.text.contains("no eyes")),"the consequential eye count is not replaced by an unchanged head count");
                assert!(!narration.sentences.iter().any(|sentence|sentence.evidence.contains(&blind)),"foreign authoritative sight does not appear in a participant telling");
            }
        }
    }
}

#[test]
fn retained_dead_positive_blood_starts_with_one_terminal_anatomy_baseline() {
    let lab=lab();let mut corpse=human(&lab,1,1);
    corpse.initial_life=Some(a2_battle::LifeState::Dead);
    corpse.start_gauges=vec![(lab.pack.core.vitality,0),(lab.pack.core.blood.unwrap(),51)];
    let fight=setup(vec![human(&lab,0,0),corpse],11);
    let outcome=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    let tuples:Vec<_>=outcome.log.events.iter().filter_map(|event|match event.kind {EventKind::AnatomyChanged {actor:ActorId(1),live_heads,working_heads,live_eyes,working_eyes,sight}=>Some((live_heads,working_heads,live_eyes,working_eyes,sight)),_=>None}).collect();
    assert_eq!(tuples,vec![(1,0,2,0,false)],"a retained corpse never projects a transient living baseline");
    assert!(outcome.deaths.is_empty(),"restoring death does not kill the same body again");
    assert!(!outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionStarted {actor:ActorId(1),..})));
    let dossier=a2_battle_text::Dossier::default();
    let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&fight,dossier:&dossier,log:&outcome.log,trace:None});
    assert!(reading.beats.iter().filter(|beat|matches!(beat.key,"anatomy-changed"|"anatomy-observed")).all(|beat|!beat.features.anatomy_change),"the completed initial projection is a baseline");
    for viewpoint in [Viewpoint::Omniscient,Viewpoint::Participant(ActorId(0))] {
        let narration=a2_battle_text::narrate(&reading,a2_battle_text::Tier::Full,viewpoint);
        assert!(!narration.sentences.iter().any(|sentence|sentence.text.contains("could not see")),"admission of a corpse does not invent a new blindness episode");
    }
}

#[test]
fn carried_control_starts_with_one_correct_anatomy_baseline() {
    let lab=lab();let mut controlled=human(&lab,1,1);
    let status=a2_battle::StatusId(lab.pack.statuses.iter().position(|status|status.name=="stunned").unwrap() as u16);
    controlled.start_statuses.push((status,1));
    let fight=setup(vec![human(&lab,0,0),controlled],11);
    let battle=Battle::new(&lab.pack,&fight,Recorder::Log);
    let tuples:Vec<_>=battle.log().events.iter().filter_map(|event|match event.kind {EventKind::AnatomyChanged {actor:ActorId(1),live_heads,working_heads,live_eyes,working_eyes,sight}=>Some((live_heads,working_heads,live_eyes,working_eyes,sight)),_=>None}).collect();
    assert_eq!(tuples,vec![(1,0,2,0,false)],"carried control precedes the first physiological snapshot");
}

#[test]
fn participants_do_not_recover_foreign_carried_eye_injuries_from_opening_setup() {
    use a2_battle::{Condition,EquipmentId,EquipSlot,Injury,InjuryInstanceId,PartId};
    use a2_battle::pack::{ArmorDef,EquipKind,EquipmentDef};
    let lab=lab();let mut pack=lab.pack.clone();let mut hurt=human(&lab,1,1);
    let body=&pack.bodies[hurt.body.index()];let eye_tag=pack.tag("eye").unwrap();
    let eye=PartId(body.parts.iter().position(|part|part.tags.contains(&eye_tag)).unwrap() as u8);
    let head=PartId(body.parts.iter().position(|part|part.tags.contains(&pack.tag("head").unwrap())).unwrap() as u8);
    let slot=EquipSlot(pack.slots.iter().position(|slot|slot=="head").unwrap() as u8);
    let visor=EquipmentId(pack.equipment.len() as u16);
    pack.equipment.push(EquipmentDef {name:"closed eye visor".into(),slot,kind:EquipKind::Armor(ArmorDef {occludes:vec![eye_tag],covers:vec![(pack.tag("head").unwrap(),1000)],..ArmorDef::default()}),integrity:100,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),natural:false,mirrors:None});
    hurt.injuries.push(Injury {id:InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:Condition::Gone,damage:0,detached:false,care:0,part:eye,wound:None,severity:0,permanent:true,treated:false,prosthetic:None});
    hurt.equipment.push(a2_battle::Equipped {visor_open:false,part:Some(head),slot,equipment:visor,integrity:100,quality:1000,provenance:0});
    let (text,_)=a2_cardinal::battle::text::compile_text_unlocked(&crate::tests::sources().text,&pack).unwrap();
    for visible in [false,true] {
        hurt.equipment.last_mut().unwrap().visor_open=visible;
        let fight=setup(vec![human(&lab,0,0),hurt.clone()],11);
        let battle=Battle::new(&pack,&fight,Recorder::Log);
        let log=battle.log();let dossier=a2_battle_text::Dossier::default();
        let reading=Reading::new(Source {pack:&pack,text:&text,setup:&fight,dossier:&dossier,log,trace:None});
        let lead=log.events.iter().position(|event|matches!(event.kind,EventKind::EnteredHurt {actor:ActorId(1),..})).unwrap();
        let beat=&reading.beats[reading.owner[lead].unwrap() as usize];
        for (viewpoint,told) in [(Viewpoint::Participant(ActorId(0)),false),(Viewpoint::Participant(ActorId(1)),true),(Viewpoint::Omniscient,true)] {
            let mut narrator=a2_battle_text::Narrator::new(&reading,viewpoint);
            let saying=a2_battle_text::narrate::Saying {beat:beat.id,evidence:beat.evidence.clone(),storylet:None,essential:true};
            assert_eq!(narrator.realize("entered-hurt",&beat.features,lead,saying).is_some(),told,"foreign named injury perception is not recorded, even when the eye is visible={visible}");
        }
    }
}
