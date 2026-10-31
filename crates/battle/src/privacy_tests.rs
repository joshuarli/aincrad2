use crate::{Battle,CombatView,ids::*,pack::*,setup::*};

pub(super) fn fixture(blind:bool)->(BattlePack,Setup) {
    let pack=BattlePack {
        rules:Rules {rate_min:1,rate_max:2000,upkeep_ticks:10,..Default::default()},
        core:Core {vitality:GaugeId(0),..Default::default()},capacities:vec!["vision".into(),"hearing".into()],
        stats:vec![StatDef {base:1000,min:1,max:2000,..Default::default()}],stat_order:vec![StatId(0)],
        gauges:vec![GaugeDef {max_base:1000,start:1000,..Default::default()}],
        bodies:vec![BodyPlanDef {parts:vec![PartDef {weight:1,integrity:1000,vital_share:1000,capacities:vec![(CapacityId(0),1000),(CapacityId(1),1000)],..Default::default()}],capacity_full:vec![1000,1000],engage:3,..Default::default()}],
        species:vec![SpeciesDef {bulk:1000,abilities:vec![AbilityId(1)],..Default::default()}],
        statuses:vec![StatusDef {name:"blinded".into(),duration:1000,..Default::default()}],
        abilities:vec![AbilityDef {target:TargetKind::Own,intents:vec![IntentKind::Idle],..Default::default()},AbilityDef {target:TargetKind::Enemy,reach:Some(2),intents:vec![IntentKind::Damage],..Default::default()}],
        doctrines:vec![DoctrineDef::default()],..Default::default()
    };
    let setup=Setup {
        seed:7,limits:Limits {max_events:100,max_ticks:100},arena:Arena {bands:2,..Default::default()},
        sides:(0..2).map(|raw|SideSetup {id:SideId(raw),objective:Objective::Kill,orders:Vec::new()}).collect(),
        combatants:(0..3).map(|raw|CombatantSetup {
            initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
            order_scope:Default::default(),orders:Vec::new(),company:None,id:ActorId(raw),side:SideId(u8::from(raw!=0)),species:SpeciesId(0),body:BodyPlanId(0),
            attributes:Vec::new(),build:Default::default(),equipment:Vec::new(),consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),
            start_shares:Vec::new(),start_gauges:Vec::new(),start_statuses:if raw==0&&blind {vec![(StatusId(0),1)]} else {Vec::new()},knowledge:Vec::new(),bonds:Vec::new(),nerve:None,
            doctrine:DoctrineId(0),placement:Placement {band:u8::from(raw==2),slot:0,..Default::default()},leader:false,retreat_below:0,potion_below:0
        }).collect(),script:Vec::new(),opening:None
    };
    (pack,setup)
}

fn view(battle:&Battle<'_>)->CombatView {
    let mut view=CombatView::default();battle.build_view(0,0,&mut view,&mut Vec::new());view
}

#[test]
fn berserk_uses_actor_order_when_hearing_does_not_reveal_distance() {
    let (pack,setup)=fixture(true);let mut twin=setup.clone();twin.combatants[1].placement.band=1;twin.combatants[2].placement.band=0;
    let mut first=Battle::new(&pack,&setup,Recorder::Log);let mut second=Battle::new(&pack,&twin,Recorder::Log);
    let before=view(&first);assert_eq!(before,view(&second));assert_eq!(before.enemies.len(),2);
    assert!(before.enemies.iter().all(|enemy|!enemy.visible&&enemy.distance==u8::MAX&&!enemy.engaged_with_me));
    first.st.actors[0].nerve_berserk_until=10;second.st.actors[0].nerve_berserk_until=10;
    let offered=view(&first);assert!(offered.validate(&pack).is_ok());assert_eq!(offered,view(&second),"berserk offers cannot distinguish unobserved target geometry");
    let targets:Vec<_>=offered.legal.iter().filter_map(|intent|intent.target).collect();assert_eq!(targets,vec![ActorId(1)]);
}

#[test]
fn berserk_prefers_known_proximity_before_actor_order() {
    for blind in [false,true] {
        let (pack,mut setup)=fixture(blind);setup.combatants[1].placement.band=1;setup.combatants[2].placement.band=0;
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);
        if blind {battle.engage(0,2,battle.st.root);}
        battle.st.actors[0].nerve_berserk_until=10;
        let offered=view(&battle);assert!(offered.validate(&pack).is_ok());assert_eq!(offered.legal.iter().filter_map(|intent|intent.target).collect::<Vec<_>>(),vec![ActorId(2)]);
    }
}

#[test]
fn malformed_foreign_cue_body_is_rejected_before_its_part_is_indexed() {
    let (mut pack,setup)=fixture(false);pack.cues.push(CueDef {name:"swing".into()});
    let battle=Battle::new(&pack,&setup,Recorder::Log);let mut state=battle.state().clone();
    state.actors[1].body=BodyPlanId(u16::MAX);
    state.actors[0].intents.push(crate::perception::TrackedIntent {clock:0,observed:crate::perception::ObservedIntent {
        source:ActorId(1),detail:Some(crate::record::ObservedActionSource {clock:0,part:Some(PartId(0)),hands:0}),
        clock:Some(0),cue:CueId(0),specificity:0,ability:None,at_me:false,eta:None,timed:0,seen:0,
    }});
    let frame=postcard::to_extend(&state,battle.snapshot()[..40].to_vec()).unwrap();
    let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||Battle::try_restore(&pack,&frame)));
    assert!(result.is_ok(),"a cue cannot index a later actor's body before that body is validated");
    assert!(result.unwrap().is_err());
}

#[test]
fn every_late_ability_and_target_is_offered_and_the_last_pair_submits() {
    use std::collections::BTreeSet;
    use crate::{ActionIntent,Step,TargetSpec};
    let (mut pack,mut setup)=fixture(false);
    pack.abilities.push(pack.abilities[1].clone());
    pack.species[0].abilities=vec![AbilityId(1),AbilityId(2)];
    setup.arena.bands=1;setup.limits.max_events=20_000;
    let enemy=setup.combatants[1].clone();
    setup.combatants.truncate(1);
    for raw in 1..=70 {
        let mut actor=enemy.clone();actor.id=ActorId(raw);actor.placement.band=0;
        setup.combatants.push(actor);
    }
    let mut battle=Battle::try_new(&pack,&setup,Recorder::Log).unwrap();
    let request=match battle.advance() {Step::Need(request)=>request,Step::Done(_)=>panic!("intact opponents need a decision")};
    assert_eq!(request.actor,ActorId(0));
    let expected:BTreeSet<_>=std::iter::once((AbilityId(0),None))
        .chain([AbilityId(1),AbilityId(2)].into_iter().flat_map(|ability|(1..=70).map(move |raw|(ability,Some(ActorId(raw)))))).collect();
    let actual:BTreeSet<_>=request.view.legal.iter().map(|choice|(choice.ability,choice.target)).collect();
    assert_eq!(request.view.legal.len(),141);
    assert_eq!(actual,expected,"every authored enemy technique can choose every visible in-range opponent");
    let selected=request.view.legal.iter().find(|choice|choice.ability==AbilityId(2)&&choice.target==Some(ActorId(70))).unwrap();
    let mut restored=Battle::try_restore(&pack,&battle.snapshot()).unwrap();
    assert_eq!(view(&restored).legal,request.view.legal);
    let intent=ActionIntent {instance:selected.instance,generation:selected.generation,ability:selected.ability,targets:TargetSpec::Actors(vec![ActorId(70)]),aim:None,stance:None};
    for current in [&mut battle,&mut restored] {
        current.submit(request.actor,intent.clone()).unwrap();
        assert!(current.log().events.iter().any(|event|matches!(&event.kind,crate::EventKind::ActionStarted {actor:ActorId(0),ability:AbilityId(2),target:Some(ActorId(70)),..})));
    }
    assert_eq!(battle.snapshot(),restored.snapshot());
    assert_eq!(battle.log(),restored.log());
}
