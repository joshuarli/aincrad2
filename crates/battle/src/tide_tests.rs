use crate::{Battle,CombatView,ActionIntent,TargetSpec,Step,ids::*,pack::*,record::EventKind,setup::*,tempo::{Deed,NerveProfile}};

fn fixture(swapped:bool)->(BattlePack,Setup) {
    let normal=SpeciesDef {bulk:1000,gauges:vec![GaugeId(1)],abilities:vec![AbilityId(1)],..Default::default()};
    let pack=BattlePack {
        rules:Rules {rate_min:1,rate_max:2000,upkeep_ticks:10,known_confidence:100,tempo_tide_bound:1000,tempo_tide_surging:500,tempo_tide_step:100,tempo_fell_deed:50,tempo_fallen_leader_share:2000,tempo_favourite_deed_share:1000,tempo_underdog_deed_share:1000,tempo_witness_watch:1,..Default::default()},
        core:Core {vitality:GaugeId(0),morale:Some(GaugeId(1)),perception:Some(StatId(0)),defeat:Some(FactKey(0)),..Default::default()},
        capacities:vec!["hearing".into()],
        stats:vec![StatDef {base:1000,min:1,max:2000,..Default::default()}],stat_order:vec![StatId(0)],
        gauges:vec![GaugeDef {max_base:1000,start:1000,..Default::default()},GaugeDef {max_base:1000,start:500,..Default::default()}],
        bodies:vec![BodyPlanDef {parts:vec![PartDef {weight:1,integrity:1000,vital_share:1000,capacities:vec![(CapacityId(0),1000)],..Default::default()}],capacity_full:vec![1000],engage:3,..Default::default()}],
        species:vec![normal.clone(),SpeciesDef {decisive:true,commander:true,..normal.clone()},normal],
        statuses:vec![StatusDef {name:"blinded".into(),duration:1000,..Default::default()}],
        facts:vec![FactDef {name:"decisive-defeat".into(),salience:40,contradicts:None}],
        abilities:vec![AbilityDef {target:TargetKind::Own,intents:vec![IntentKind::Idle],recovery:1,..Default::default()},AbilityDef {target:TargetKind::Own,intents:vec![IntentKind::Speech],effects:vec![Effect::ReportDefeat {share:1000}],recovery:1,..Default::default()}],
        doctrines:vec![DoctrineDef::default(),DoctrineDef::default()],..Default::default()
    };
    let setup=Setup {
        seed:7,limits:Limits {max_events:1000,max_ticks:100},arena:Arena {bands:3,..Default::default()},
        sides:(0..2).map(|raw|SideSetup {id:SideId(raw),objective:Objective::Kill,orders:Vec::new()}).collect(),
        combatants:(0..4).map(|raw|CombatantSetup {
            initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
            order_scope:Default::default(),orders:Vec::new(),company:None,id:ActorId(raw),side:SideId(u8::from((raw==1||raw==2)^swapped)),species:SpeciesId(if raw==1 {1}else if raw==2 {2}else {0}),body:BodyPlanId(0),
            attributes:Vec::new(),build:Default::default(),equipment:Vec::new(),consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),
            start_shares:Vec::new(),start_gauges:Vec::new(),start_statuses:if raw==3 {vec![(StatusId(0),1)]}else {Vec::new()},knowledge:Vec::new(),bonds:Vec::new(),nerve:None,
            doctrine:DoctrineId(0),placement:Placement {band:0,slot:0,..Default::default()},leader:false,retreat_below:0,potion_below:0
        }).collect(),script:Vec::new(),opening:None
    };(pack,setup)
}
fn milestones(battle:&Battle<'_>)->usize {battle.log().events.iter().filter(|event|matches!(event.kind,EventKind::BossDefeated {..})).count()}
fn reports(battle:&Battle<'_>)->usize {battle.log().events.iter().filter(|event|matches!(event.kind,EventKind::DefeatReported {..})).count()}
fn view(battle:&Battle<'_>,actor:usize)->CombatView {let mut view=CombatView::default();battle.build_view(actor,0,&mut view,&mut Vec::new());view}
fn knows(battle:&Battle<'_>,actor:usize)->bool {battle.st.actors[actor].facts.iter().any(|fact|fact.key==FactKey(0)&&fact.subject==Subject::Actor(ActorId(1))&&fact.value==1&&fact.confidence>=battle.pack.rules.known_confidence)}

#[test]
fn decisive_death_reverses_neutral_and_maximum_opposition_under_swapped_sides_and_dead_or_absent_killers() {
    for swapped in [false,true] {for opposing in [false,true] {for killer in [None,Some(false),Some(true)] {for unseen in [false,true] {
        let (pack,mut setup)=fixture(swapped);if unseen {for actor in &mut setup.combatants {actor.start_statuses=vec![(StatusId(0),1)];}}
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);let sign=if swapped {-1}else {1};
        if killer==Some(true) {battle.die(0,battle.st.root);}battle.st.actors[1].last_attacker=killer.map(|_|0);
        battle.st.tempo.tide=if opposing {-sign*pack.rules.tempo_tide_bound}else {0};battle.die(1,battle.st.root);
        assert!(battle.st.tempo.tide*sign>=pack.rules.tempo_tide_surging);assert_eq!(milestones(&battle),1);assert_eq!(battle.st.actors[2].life,LifeState::Active);
        let event=battle.log().events.iter().find(|event|matches!(event.kind,EventKind::BossDefeated {..})).unwrap();
        assert!(matches!(event.kind,EventKind::BossDefeated {by,side,..} if by==killer.map(|_|ActorId(0))&&side==setup.combatants[1].side));
        assert!(matches!(battle.log().get(event.cause.unwrap()).unwrap().kind,EventKind::Died {actor:ActorId(1),..}));
        let tide=battle.st.tempo.tide;let deaths=battle.st.deaths.len();battle.die(1,battle.st.root);assert_eq!(milestones(&battle),1);assert_eq!(battle.st.deaths.len(),deaths);assert_eq!(battle.st.tempo.tide,tide);
    }}}}
}

#[test]
fn several_decisive_bodies_and_down_then_die_keep_one_milestone_each_across_restore() {
    let (pack,mut setup)=fixture(false);let mut second=setup.combatants[1].clone();second.id=ActorId(4);setup.combatants.push(second);
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.down(1,battle.st.root);assert_eq!(milestones(&battle),0);
    let bytes=battle.snapshot();let mut twin=Battle::restore(&pack,&bytes);
    for fight in [&mut battle,&mut twin] {fight.die(1,fight.st.root);fight.die(4,fight.st.root);fight.die(1,fight.st.root);assert_eq!(milestones(fight),2);assert_eq!(fight.st.deaths.len(),2);assert!(fight.st.tempo.tide>=pack.rules.tempo_tide_surging);assert_eq!(fight.st.actors[2].life,LifeState::Active);}
    assert_eq!(battle.snapshot(),twin.snapshot());
}

#[test]
fn a_phase_or_unconfirmed_fall_is_not_a_decisive_death_and_allied_kills_are_not_foe_deeds() {
    let (pack,mut setup)=fixture(false);setup.combatants[3].start_statuses.clear();
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.record_phase(1,DoctrineId(1),battle.st.root);assert_eq!(milestones(&battle),0);
    battle.emit(EventKind::Died {actor:ActorId(1),by:Some(ActorId(0))},Some(battle.st.root));
    assert_eq!(battle.st.actors[1].life,LifeState::Active);assert_eq!(milestones(&battle),0);
    assert!(!battle.st.tempo.fallen.contains(&ActorId(1)),"an unconfirmed fall cannot become a rewarding enemy deed");
    battle.st.actors[3].last_attacker=Some(0);let tide=battle.st.tempo.tide;battle.die(3,battle.st.root);
    assert!(!battle.log().events.iter().any(|event|matches!(event.kind,EventKind::Deed {target:ActorId(3),kind:Deed::FoeFelled,..})));assert_eq!(battle.st.tempo.tide,tide);
}

#[test]
fn implacable_and_mindless_guards_keep_fighting_without_erasing_the_objective_reversal() {
    for nerve in [NerveProfile::Undaunted,NerveProfile::EnragedByParts] {for mindless in [false,true] {
        let (mut pack,setup)=fixture(false);pack.species[2].nerve=nerve;if mindless {pack.species[2].gauges.clear();}
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);let morale=battle.st.actors[2].gauges[1];battle.st.actors[1].last_attacker=Some(0);battle.die(1,battle.st.root);
        assert!(battle.st.tempo.tide>=pack.rules.tempo_tide_surging);assert_eq!(battle.st.actors[2].life,LifeState::Active);assert_eq!(battle.st.actors[2].gauges[1],morale);
    }}
}

#[test]
fn a_witness_can_report_through_an_ordinary_offer_and_submission_without_repaying_news_or_tide() {
    let (pack,setup)=fixture(false);let mut battle=Battle::new(&pack,&setup,Recorder::Log);
    assert!(!view(&battle,0).legal.iter().any(|intent|intent.ability==AbilityId(1)));battle.die(1,battle.st.root);
    assert!(knows(&battle,0));assert!(!knows(&battle,3));let tide=battle.st.tempo.tide;let before=battle.st.actors[3].gauges[1].cur;
    let Step::Need(request)=battle.advance() else {panic!("a witness can choose its report")};assert_eq!(request.actor,ActorId(0));
    let offered=request.view.legal.iter().find(|intent|intent.ability==AbilityId(1)).unwrap();
    battle.submit(request.actor,ActionIntent {instance:offered.instance,generation:offered.generation,ability:offered.ability,targets:TargetSpec::SelfOnly,aim:None,stance:None}).unwrap();
    while reports(&battle)==0 {match battle.advance() {Step::Need(request)=>{let wait=request.view.legal.iter().find(|intent|intent.ability==AbilityId(0)).unwrap();battle.submit(request.actor,ActionIntent {instance:wait.instance,generation:wait.generation,ability:wait.ability,targets:TargetSpec::SelfOnly,aim:None,stance:None}).unwrap();},Step::Done(_)=>panic!("the report resolves before the guarded field ends")}}
    assert!(knows(&battle,3));assert_eq!(battle.st.actors[3].gauges[1].cur-before,pack.rules.tempo_fell_deed);assert_eq!(battle.st.tempo.tide,tide);assert_eq!(milestones(&battle),1);
    let report=battle.log().events.iter().find(|event|matches!(event.kind,EventKind::DefeatReported {..})).unwrap();
    if let EventKind::DefeatReported {defeat,audience,..}=report.kind {
        println!("actual report example: report={report:?}; receipt={:?}; sender-heard={}; listener-heard={}",battle.log().get(defeat).unwrap(),battle.log().observes(audience,ActorId(0)),battle.log().observes(audience,ActorId(3)));
    }
    let boosted=battle.st.actors[3].gauges[1].cur;battle.report_defeats(0,1000,battle.st.root);assert_eq!(reports(&battle),1);assert_eq!(battle.st.actors[3].gauges[1].cur,boosted);
    assert!(!view(&battle,0).legal.iter().any(|intent|intent.ability==AbilityId(1)));Battle::try_restore(&pack,&battle.snapshot()).unwrap();
}

#[test]
fn reports_require_owned_knowledge_and_hearing_and_false_beliefs_do_not_manufacture_a_death() {
    for heard in [false,true] {
        let (pack,mut setup)=fixture(false);setup.combatants[3].placement.band=if heard {1}else {2};
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.die(1,battle.st.root);battle.report_defeats(0,1000,battle.st.root);
        assert_eq!(knows(&battle,3),heard);let report=battle.log().events.iter().find(|event|matches!(event.kind,EventKind::DefeatReported {..})).unwrap();
        if let EventKind::DefeatReported {audience,..}=report.kind {assert_eq!(battle.log().observes(audience,ActorId(3)),heard);assert!(battle.log().observes(audience,ActorId(0)));}
    }
    let (pack,mut setup)=fixture(false);setup.combatants[0].start_statuses=vec![(StatusId(0),1)];
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.die(1,battle.st.root);assert!(!knows(&battle,0));battle.report_defeats(0,1000,battle.st.root);assert_eq!(reports(&battle),0);
    let (pack,setup)=fixture(false);let mut battle=Battle::new(&pack,&setup,Recorder::Log);
    battle.st.actors[0].facts.push(KnowledgeFact {key:FactKey(0),subject:Subject::Actor(ActorId(1)),value:1,confidence:255,provenance:Provenance::Briefed,last_confirmed:0});
    assert!(!view(&battle,0).legal.iter().any(|intent|intent.ability==AbilityId(1)));battle.report_defeats(0,1000,battle.st.root);assert_eq!(reports(&battle),0);assert!(!knows(&battle,3));assert_eq!(milestones(&battle),0);
}

#[test]
fn an_unattested_belief_cannot_repeat_a_report_or_query_hidden_death_and_a_later_sighting_enables_it() {
    let (pack,setup)=fixture(false);
    for hidden_dead in [false,true] {
        let mut changed=setup.clone();changed.combatants[0].start_statuses=vec![(StatusId(0),1)];
        let mut battle=Battle::new(&pack,&changed,Recorder::Log);
        battle.st.actors[0].facts.push(KnowledgeFact {key:FactKey(0),subject:Subject::Actor(ActorId(1)),value:1,confidence:255,provenance:Provenance::Briefed,last_confirmed:0});
        if hidden_dead {battle.die(1,battle.st.root);}
        for _ in 0..3 {assert!(!view(&battle,0).legal.iter().any(|intent|intent.ability==AbilityId(1)));battle.report_defeats(0,1000,battle.st.root);}
        assert_eq!(reports(&battle),0);assert_eq!(battle.st.actors[0].facts[0].value,1,"unconfirmed confidence remains a belief, not a truth probe");
        let blind=battle.st.actors[0].statuses.iter().position(|status|status.status==StatusId(0)).unwrap();battle.remove_status(0,blind,battle.st.root);
        if !hidden_dead {battle.die(1,battle.st.root);}
        let Step::Need(request)=battle.advance() else {panic!("later sight confirms the actual death")};assert_eq!(request.actor,ActorId(0));
        assert!(request.view.legal.iter().any(|intent|intent.ability==AbilityId(1)));battle.report_defeats(0,1000,battle.st.root);assert_eq!(reports(&battle),1);
    }
}

#[test]
fn deafness_and_insufficient_credibility_do_not_grant_news_rewards_and_relays_do_not_repeat_them() {
    for deaf in [false,true] {for share in [100,1000] {
        let (mut pack,mut setup)=fixture(false);
        if deaf {let mut body=pack.bodies[0].clone();body.parts[0].capacities[0].1=0;body.capacity_full[0]=0;pack.bodies.push(body);setup.combatants[3].body=BodyPlanId(1);}
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.die(1,battle.st.root);let before=battle.st.actors[3].gauges[1].cur;
        battle.report_defeats(0,share,battle.st.root);assert_eq!(knows(&battle,3),!deaf&&share==1000);
        assert_eq!(battle.st.actors[3].gauges[1].cur-before,if !deaf&&share==1000 {pack.rules.tempo_fell_deed}else {0});
        if !deaf&&share==1000 {let morale=battle.st.actors[0].gauges[1].cur;let tide=battle.st.tempo.tide;battle.report_defeats(3,1000,battle.st.root);assert_eq!(reports(&battle),2);assert_eq!(battle.st.actors[0].gauges[1].cur,morale);assert_eq!(battle.st.tempo.tide,tide);assert_eq!(milestones(&battle),1);}
    }}
}

#[test]
fn reports_and_news_receipts_resume_identically_under_off_log_and_full_recording() {
    let (pack,setup)=fixture(false);let mut canonical=None;
    for recorder in [Recorder::Off,Recorder::Log,Recorder::Full] {
        let mut battle=Battle::new(&pack,&setup,recorder);battle.die(1,battle.st.root);
        let mut resumed=Battle::restore(&pack,&battle.snapshot());
        for fight in [&mut battle,&mut resumed] {fight.report_defeats(0,1000,fight.st.root);fight.report_defeats(0,1000,fight.st.root);fight.report_defeats(3,1000,fight.st.root);}
        assert_eq!(battle.snapshot(),resumed.snapshot());
        let output=battle.run(&mut crate::Doctrine::new(&pack));let twin=resumed.run(&mut crate::Doctrine::new(&pack));
        assert_eq!(output.state_digest,twin.state_digest);assert_eq!(output.log,twin.log);
        if let Some(expected)=canonical {assert_eq!(output.state_digest,expected);}else {canonical=Some(output.state_digest);}
    }
}

#[test]
fn restored_reports_reject_missing_or_wrong_actual_death_evidence_and_audiences() {
    let (pack,setup)=fixture(false);let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.die(1,battle.st.root);battle.report_defeats(0,1000,battle.st.root);
    for wrong in [0,1,2] {
        let mut changed=Battle::restore(&pack,&battle.snapshot());let event=changed.st.log.events.iter_mut().find(|event|matches!(event.kind,EventKind::DefeatReported {..})).unwrap();
        if let EventKind::DefeatReported {defeat,defeated,audience,..}=&mut event.kind {match wrong {0=>*defeat=EventId(0),1=>*defeated=ActorId(2),_=>*audience=crate::record::ObservationAudience::Set(ObservationAudienceId(u32::MAX))}}
        assert!(Battle::try_restore(&pack,&changed.snapshot()).is_err());
    }
}

#[test]
fn restored_news_attestations_require_an_actual_decisive_dead_body() {
    let (pack,setup)=fixture(false);
    for recorder in [Recorder::Off,Recorder::Log,Recorder::Full] {
        let battle=Battle::new(&pack,&setup,recorder);
        let mut state=battle.state().clone();state.tempo.informed_defeats.insert((ActorId(0),ActorId(1)));
        let frame=postcard::to_extend(&state,battle.snapshot()[..40].to_vec()).unwrap();
        assert!(Battle::try_restore(&pack,&frame).is_err(),"a private receipt cannot be fabricated for a living body");
        let mut actual=Battle::new(&pack,&setup,recorder);actual.die(2,actual.st.root);
        actual.st.tempo.informed_defeats.insert((ActorId(0),ActorId(2)));
        assert!(Battle::try_restore(&pack,&actual.snapshot()).is_err(),"an ordinary guard death is not a decisive receipt");
        let mut actual=Battle::new(&pack,&setup,recorder);actual.die(1,actual.st.root);
        actual.st.tempo.reported_defeats.insert((ActorId(3),ActorId(1)));
        assert!(Battle::try_restore(&pack,&actual.snapshot()).is_err(),"a reported topic must already be attested by its speaker");
    }
}
