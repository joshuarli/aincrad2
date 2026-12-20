use crate::{Battle, ids::*, pack::*, setup::*, engine::Ctx};

// A two-person fight with one body part and one worn armor piece keeps each
// physical effect measurable without unrelated equipment or doctrine choices.
fn pack() -> BattlePack {
    BattlePack {
        rules:Rules {rate_min:1,rate_max:2000,crit_margin:2000,upkeep_ticks:10,opening_ticks:10,tempo_tide_bound:1000,tempo_tide_surging:500,tempo_tide_pressing:100,nerve_pressed_strain:5,..Default::default()},
        core:Core {vitality:GaugeId(0),stress:Some(GaugeId(1)),fleet:Some(StatId(0)),..Default::default()},
        tags:vec!["body".into()],slots:vec!["armor".into()],
        stats:vec![StatDef {base:1000,min:1,max:2000,..Default::default()}],stat_order:vec![StatId(0)],
        gauges:vec![GaugeDef {max_base:1000,start:1000,..Default::default()},GaugeDef {max_base:1000,..Default::default()}],
        bodies:vec![BodyPlanDef {parts:vec![PartDef {weight:1,integrity:10_000,vital_share:1000,tags:vec![TagId(0)],slots:vec![EquipSlot(0)],..Default::default()}],wounded_at:400,crippled_at:800,engage:1,..Default::default()}],
        species:vec![SpeciesDef {bulk:1000,gauges:vec![GaugeId(1)],..Default::default()}],
        channels:vec![ChannelDef {sever_at:1000,..Default::default()}],
        abilities:vec![AbilityDef {target:TargetKind::Own,intents:vec![IntentKind::Idle],..Default::default()}],
        doctrines:vec![DoctrineDef::default()],
        equipment:vec![EquipmentDef {name:"armor".into(),slot:EquipSlot(0),kind:EquipKind::Armor(ArmorDef {covers:vec![(TagId(0),1000)],protection:vec![(ChannelId(0),100)],..Default::default()}),integrity:100,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),natural:false,mirrors:None}],
        ..Default::default()
    }
}
fn setup() -> Setup {
    Setup {
        seed:7,limits:Limits {max_events:100,max_ticks:100},arena:Arena {bands:1,..Default::default()},
        sides:(0..2).map(|raw|SideSetup {id:SideId(raw),objective:Objective::Kill,orders:Vec::new()}).collect(),
        combatants:(0..2).map(|raw|CombatantSetup {initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
            order_scope:Default::default(),orders:Vec::new(),company:None,id:ActorId(u16::from(raw)),side:SideId(raw),species:SpeciesId(0),body:BodyPlanId(0),attributes:Vec::new(),build:Default::default(),
            equipment:if raw==1 {vec![Equipped {visor_open:false,part:None,slot:EquipSlot(0),equipment:EquipmentId(0),integrity:50,quality:1000,provenance:0}]} else {Vec::new()},
            consumables:Vec::new(),qualities:Vec::new(),injuries:Vec::new(),start_shares:Vec::new(),start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,
            doctrine:DoctrineId(0),placement:Placement {band:0,slot:0,..Default::default()},leader:false,retreat_below:0,potion_below:0,
        }).collect(),script:Vec::new(),opening:None,
    }
}
fn context(battle:&Battle<'_>) -> Ctx {
    Ctx {source_part:None,offense:None,owner:None,actor:0,ability:None,via:None,aim:None,part:None,contact:None,cause:battle.st.root,depth:0,counter:0,quality:1000}
}

#[test]
fn bounded_occurrences_and_restarts_preserve_the_complete_fight() {
    let pack=pack();let setup=setup();
    let expected=Battle::new(&pack,&setup,crate::Recorder::Full).run(&mut crate::Doctrine::new(&pack));
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Full);
    let before=battle.snapshot();
    assert!(matches!(battle.advance_through(0,0),crate::engine::BoundedStep::Yield {..}));
    assert_eq!(battle.snapshot(),before,"an exhausted budget consumes neither events nor time");
    let mut horizon=0;
    let actual=loop {
        horizon+=1;
        match battle.advance_through(horizon,1) {
            crate::engine::BoundedStep::Need(request)=>{
                assert!(request.deadline_tick<=horizon);
                let intent=crate::Decider::choose(&mut crate::Doctrine::new(&pack),&request.view);
                battle.submit(request.actor,intent).unwrap();
            },
            crate::engine::BoundedStep::Done(outcome)=>break outcome,
            crate::engine::BoundedStep::Yield {next_tick,..}=>{
                if let Some(tick)=next_tick {assert!(tick>=battle.now());}
            },
        }
        battle=Battle::try_restore(&pack,&battle.snapshot()).unwrap();
    };
    assert_eq!(actual.state_digest,expected.state_digest);
    assert_eq!(actual.log,expected.log);
    assert_eq!(actual.trace,expected.trace);
}

#[test]
fn losing_the_last_action_source_ends_the_fight_without_killing_the_injured_actor() {
    let mut pack=pack();let mut setup=setup();setup.limits.max_events=1000;
    pack.bodies[0].parts[0].source=Some(0);pack.species[0].sources=vec!["body".into()];
    pack.wounds.push(WoundDef {name:"broken-source".into(),cripples:true,..Default::default()});
    setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(1),Effect::Wound {wound:WoundId(0),part:TagId(0)})});
    let mut digest=None;
    for recorder in [crate::Recorder::Off,crate::Recorder::Log,crate::Recorder::Full] {
        let mut battle=Battle::new(&pack,&setup,recorder);let outcome=battle.run(&mut crate::Doctrine::new(&pack));
        assert!(!outcome.stalled,"a permanently disabled final source cannot keep its side fighting");
        assert_eq!(outcome.duration,1);assert_eq!(outcome.results,[(SideId(0),SideResult::Won),(SideId(1),SideResult::Lost)]);
        assert!(outcome.carryover[1].alive);assert_eq!(battle.state().actors[1].gauges[0].cur,1000);
        assert_eq!(outcome.carryover[1].injuries[0].condition,crate::Condition::Crippled);
        assert!(outcome.deaths.is_empty());
        if recorder!=crate::Recorder::Off {assert!(matches!(outcome.log.events.last().unwrap().kind,crate::EventKind::BattleEnded {stalled:false}));}
        if let Some(expected)=digest {assert_eq!(outcome.state_digest,expected);} else {digest=Some(outcome.state_digest);}
    }
}

#[test]
fn a_remaining_action_source_keeps_its_side_fighting_until_the_final_source_is_lost() {
    let mut pack=pack();let mut setup=setup();setup.limits.max_events=1000;
    pack.rules.opening_ticks=0;
    pack.tags.push("second-source".into());pack.bodies[0].parts[0].source=Some(0);
    pack.bodies[0].parts.push(PartDef {source:Some(1),tags:vec![TagId(1)],integrity:1000,..Default::default()});
    pack.species[0].sources=vec!["body".into(),"second".into()];
    pack.wounds.push(WoundDef {name:"broken-source".into(),cripples:true,..Default::default()});
    for (tick,part) in [(1,TagId(0)),(5,TagId(1))] {setup.script.push(ScriptStep {when:ScriptWhen::At(tick),action:ScriptAction::Effect(ActorId(1),Effect::Wound {wound:WoundId(0),part})});}
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Log);let outcome=battle.run(&mut crate::Doctrine::new(&pack));
    assert!(!outcome.stalled);assert_eq!(outcome.duration,5);assert!(outcome.carryover[1].alive);
    assert!(outcome.log.events.iter().any(|event|event.tick>1&&event.tick<5&&matches!(event.kind,crate::EventKind::ActionStarted {actor:ActorId(1),source,..} if source.clock==1)));
}

#[test]
fn temporary_source_control_keeps_its_side_fighting_through_recovery() {
    let mut pack=pack();let mut setup=setup();setup.limits.max_events=1000;
    pack.rules.opening_ticks=0;
    pack.bodies[0].parts[0].source=Some(0);pack.species[0].sources=vec!["body".into()];
    pack.statuses.push(StatusDef {name:"brief-control".into(),no_act:true,duration:5,..Default::default()});
    setup.sides[0].objective=Objective::Survive(10);
    setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(1),Effect::ApplyStatus {status:StatusId(0),ticks:5,stacks:1,who:Who::Target,scope:StatusScope::Body})});
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Log);let outcome=battle.run(&mut crate::Doctrine::new(&pack));
    assert!(!outcome.stalled);assert_eq!(outcome.duration,10);
    assert!(outcome.log.events.iter().any(|event|event.tick>=6&&matches!(event.kind,crate::EventKind::ActionStarted {actor:ActorId(1),..})));
}

#[test]
fn a_disabled_action_source_cannot_execute_or_decide_mercy_for_a_fallen_opponent() {
    for mercy in [false,true] {
        let mut pack=pack();let mut setup=setup();setup.limits.max_events=1000;
        pack.bodies[0].parts[0].source=Some(0);pack.species[0].sources=vec!["body".into()];pack.species[0].downed=true;
        pack.wounds.push(WoundDef {name:"broken-source".into(),cripples:true,..Default::default()});
        pack.doctrines.push(DoctrineDef {mercy,..Default::default()});
        setup.combatants[1].id=ActorId(2);
        let mut ally=setup.combatants[0].clone();ally.id=ActorId(1);ally.doctrine=DoctrineId(1);setup.combatants.push(ally);
        setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),Effect::Wound {wound:WoundId(0),part:TagId(0)})});
        setup.script.push(ScriptStep {when:ScriptWhen::At(2),action:ScriptAction::Effect(ActorId(2),Effect::Gauge {gauge:GaugeId(0),amount:crate::expr::Quantity::Const(-1000),share:false,who:Who::Target})});
        let mut battle=Battle::new(&pack,&setup,crate::Recorder::Log);let outcome=battle.run(&mut crate::Doctrine::new(&pack));
        assert!(!outcome.stalled);assert_eq!(outcome.duration,2);assert!(outcome.carryover[0].alive);
        if mercy {
            assert!(outcome.carryover[2].alive);assert!(outcome.deaths.is_empty());
            assert!(outcome.log.events.iter().any(|event|matches!(event.kind,crate::EventKind::MercyShown {actor:ActorId(1),to:ActorId(2)})));
        } else {
            assert!(!outcome.carryover[2].alive);assert_eq!(outcome.deaths[0].by,Some(ActorId(1)));
        }
    }
}

/// A made part that took a blow and stayed on comes out of the fight once, as the loss it
/// stands for with the blow on it; carried out a second time as a hurt part, the world would
/// hold the one injury twice.
#[test]
fn a_struck_made_part_is_carried_out_as_one_injury() {
    let mut pack=pack();
    pack.prosthetics=vec![ProstheticDef {name:"peg".into(),part_tags:vec![TagId(0)],capacities:Vec::new(),integrity:1000,mirrors:None}];
    let mut setup=setup();setup.limits.max_ticks=2;
    setup.combatants[0].injuries=vec![Injury {id:InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:crate::record::Condition::Gone,damage:0,detached:false,care:0,part:PartId(0),wound:None,severity:3,permanent:true,treated:true,prosthetic:Some(ProstheticId(0))}];
    setup.combatants[0].next_injury=1;
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Off);
    battle.st.actors[0].parts[0].damage=5;
    let outcome=battle.run(&mut crate::Doctrine::new(&pack));
    let carried:Vec<_>=outcome.carryover[0].injuries.iter().map(|injury|(injury.id,injury.prosthetic,injury.damage)).collect();
    assert_eq!(carried,[(InjuryInstanceId(0),Some(ProstheticId(0)),5)],"once, still worn, with the blow it took");
}

#[test]
fn equipment_that_cannot_be_worn_is_refused_naming_the_actor_the_piece_and_why() {
    let pack=pack();
    let refused=|change:&dyn Fn(&mut Equipped)|{let mut setup=setup();change(&mut setup.combatants[1].equipment[0]);Battle::try_new(&pack,&setup,crate::Recorder::Off).err().expect("refused")};
    assert_eq!(refused(&|gear|gear.integrity=-3),"invalid equipment: actor 1 () carries armor (equipment 0) in slot 0 that has negative integrity -3");
    assert_eq!(refused(&|gear|gear.part=Some(PartId(1))),"invalid equipment: actor 1 () carries armor (equipment 0) in slot 0 that names part 1 of a body with 1");
    assert!(Battle::try_new(&pack,&setup(),crate::Recorder::Off).is_ok());
}

#[test]
fn felt_world_stress_crosses_combat_nerve_once_without_scaling_again() {
    let pack=pack();let mut setup=setup();
    setup.combatants[0].nerve=Some(NerveSetup {armed:1,strain_share:500,reprieve_ticks:10,reprieve_remaining:0,levels:vec![NerveLevel {level:1,threshold:5,rearm_below:2,hold_permille:1000,entries:vec![NerveEntry {entry:0,mark:0,weight:1,held:true,effect:NerveEffect::Hold}]}]});
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Log);
    battle.apply_boundary(0,crate::engine::BoundaryEvent::FeltStress {actor:ActorId(0),delta:8}).unwrap();
    assert_eq!(battle.state().actors[0].gauges[1].cur,8);
    assert_eq!(battle.state().stress.iter().map(|line|line.delta).collect::<Vec<_>>(),vec![8]);
    assert_eq!(battle.state().nerve_tests.len(),1);
    battle=Battle::try_restore(&pack,&battle.snapshot()).unwrap();
    battle.apply_boundary(0,crate::engine::BoundaryEvent::FeltStress {actor:ActorId(0),delta:1}).unwrap();
    assert_eq!(battle.state().actors[0].gauges[1].cur,8,"a felt positive change respects the engine-owned reprieve");
    battle.apply_boundary(0,crate::engine::BoundaryEvent::FeltStress {actor:ActorId(0),delta:-7}).unwrap();
    assert_eq!(battle.state().actors[0].gauges[1].cur,1);
    assert_eq!(battle.state().nerve_tests.len(),1);
    assert_eq!(battle.state().actors[0].nerve.as_ref().unwrap().armed,1);
}

#[test]
fn nerve_reprieve_remains_exact_beyond_the_final_native_u32_tick() {
    let pack=pack();let mut setup=setup();setup.limits.max_ticks=u32::MAX;
    setup.combatants[0].nerve=Some(NerveSetup {armed:1,strain_share:1000,reprieve_ticks:10,reprieve_remaining:0,levels:vec![NerveLevel {level:1,threshold:5,rearm_below:0,hold_permille:1000,entries:vec![NerveEntry {entry:0,mark:0,weight:1,held:true,effect:NerveEffect::Hold}]}]});
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Log);battle.st.queue.clear();battle.st.now=u32::MAX;let root=battle.st.root;
    assert_eq!(battle.change_gauge(0,GaugeId(1),10,root,false),10);
    assert_eq!(u64::from(battle.st.actors[0].nerve_reprieve_until),u64::from(u32::MAX)+10);
    assert_eq!(battle.change_gauge(0,GaugeId(1),1,root,false),0,"the real window still blocks strain at the final native tick");
    let restored=Battle::try_restore(&pack,&battle.snapshot()).unwrap();assert_eq!(u64::from(restored.st.actors[0].nerve_reprieve_until),u64::from(u32::MAX)+10);
}

#[test]
fn nerve_reprieve_validates_the_full_world_clock_product_and_absolute_deadline() {
    let pack=pack();let mut setup=setup();let maximum=MAX_NERVE_REPRIEVE_TICKS;
    setup.combatants[0].nerve=Some(NerveSetup {armed:0,strain_share:1000,levels:Vec::new(),reprieve_ticks:maximum,reprieve_remaining:maximum});
    let battle=Battle::try_new(&pack,&setup,crate::Recorder::Off).unwrap();assert_eq!(battle.state().actors[0].nerve_reprieve_until,maximum);
    let mut invalid=setup.clone();invalid.combatants[0].nerve.as_mut().unwrap().reprieve_ticks=maximum+1;
    assert!(Battle::try_new(&pack,&invalid,crate::Recorder::Off).err().unwrap().contains("nerve reprieve duration"));
    let mut state=battle.state().clone();state.actors[0].nerve_reprieve_until=maximum+u64::from(u32::MAX)+1;
    let frame=postcard::to_extend(&state,battle.snapshot()[..40].to_vec()).unwrap();assert!(Battle::try_restore(&pack,&frame).err().unwrap().contains("state nerve reprieve"));
}

#[test]
fn packed_armor_wear_floor_changes_damage_through_worn_armor() {
    let mut pack=pack();
    let delivered=|pack:&BattlePack| {
        let mut battle=Battle::new(pack,&setup(),Recorder::Full);
        let spec=DamageSpec {guard_damage:0,local_tissues:Vec::new(),local_tags:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new(),power:Power::Fixed(100),scale:1000,channel:Some(ChannelId(0)),accuracy:1000,penetration:0,unavoidable:false,on_hit:Vec::new()};
        battle.strike(&spec,context(&battle),1).delivered
    };
    assert_eq!(delivered(&pack),25);
    pack.battle_physics.armor_worn_protection_floor=200;
    assert_eq!(delivered(&pack),40);
}

#[test]
fn packed_fleet_sensitivity_changes_whether_a_pursuer_catches_the_fugitive() {
    let mut pack=pack();pack.rules.flee_edge=-80;
    let leaving=|pack:&BattlePack| {
        let mut battle=Battle::new(pack,&setup(),Recorder::Log);
        battle.st.actors[0].stats[0]=1500;
        battle.st.actors[0].engaged=vec![1];battle.st.actors[1].engaged=vec![0];
        battle.apply_effect(&Effect::Leave(Leave::Flee),context(&battle),0);
        battle.st.actors[0].life
    };
    assert_eq!(leaving(&pack),LifeState::Active);
    pack.battle_physics.flee_fleet_weight=200;
    assert_eq!(leaving(&pack),LifeState::Fled);
}

#[test]
fn packed_pressed_threshold_changes_stress_from_low_vitality() {
    let mut pack=pack();
    let stressed=|pack:&BattlePack| {
        let mut battle=Battle::new(pack,&setup(),Recorder::Log);
        battle.st.actors[0].gauges[0].cur=150;
        battle.tempo_upkeep(0,battle.st.root);
        battle.st.actors[0].gauges[1].cur
    };
    assert_eq!(stressed(&pack),0);
    pack.battle_physics.pressed_stress_vitality_below=200;
    assert_eq!(stressed(&pack),5);
}

#[test]
fn packed_narrow_capacity_changes_whether_another_melee_attacker_can_join() {
    let mut pack=pack();
    pack.bodies[0].engage=3;
    pack.core.ground[crate::tempo::Ground::Narrow.index()]=Some(0);
    pack.zone_tags.push(ZoneTagDef::default());
    pack.abilities.push(AbilityDef {target:TargetKind::Enemy,reach:Some(0),intents:vec![IntentKind::Damage],..Default::default()});
    pack.species[0].abilities.push(AbilityId(1));
    let target_is_legal=|pack:&BattlePack,narrow:bool| {
        let mut setup=setup();
        let mut joining=setup.combatants[0].clone();joining.id=ActorId(2);
        setup.combatants.push(joining);
        if narrow {setup.arena.zones.push(ZoneDef {id:ZoneId(0),from:0,to:0,features:Vec::new(),states:vec![0]});}
        let mut battle=Battle::new(pack,&setup,Recorder::Log);
        battle.engage(0,1,battle.st.root);
        let mut view=crate::CombatView::default();let mut spare=Vec::new();battle.build_view(2,0,&mut view,&mut spare);let mut legal=view.legal;
        let joins=legal.iter().any(|intent|intent.ability==AbilityId(1)&&intent.target==Some(ActorId(1)));
        let mut view=crate::CombatView::default();battle.build_view(0,0,&mut view,&mut spare);legal=view.legal;
        let stays=legal.iter().any(|intent|intent.ability==AbilityId(1)&&intent.target==Some(ActorId(1)));
        (joins,stays)
    };
    pack.battle_physics.narrow_melee_capacity=1;
    assert_eq!(target_is_legal(&pack,true),(false,true));
    assert_eq!(target_is_legal(&pack,false),(true,true));
    pack.battle_physics.narrow_melee_capacity=2;
    assert_eq!(target_is_legal(&pack,true),(true,true));
    pack.bodies[0].engage=1;
    assert_eq!(target_is_legal(&pack,true),(false,true));
}


#[test]
fn a_ward_already_covered_is_not_offered_again_until_the_cover_lapses() {
    let mut pack=pack();
    pack.abilities.push(AbilityDef {target:TargetKind::Ally,effects:vec![Effect::Cover {ticks:90}],..Default::default()});
    pack.species[0].abilities.push(AbilityId(1));
    let mut setup=setup();
    let mut protector=setup.combatants[1].clone();protector.id=ActorId(2);setup.combatants.push(protector);
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);
    battle.st.actors[1].life=LifeState::Downed;
    let offered=|battle:&Battle<'_>|{let mut view=crate::CombatView::default();let mut spare=Vec::new();battle.build_view(2,0,&mut view,&mut spare);view.legal.iter().any(|intent|intent.ability==AbilityId(1)&&intent.target==Some(ActorId(1)))};
    assert!(offered(&battle),"a fallen friend may be covered");
    let now=battle.st.now;battle.st.actors[2].protecting=Some((1,now+90));
    assert!(!offered(&battle),"not again while the cover holds");
    battle.st.actors[2].protecting=Some((1,now));
    assert!(offered(&battle),"once it lapses it may be renewed");
}

#[cfg(test)]
mod completion {
    use super::*;
    use crate::{ActionIntent,TargetSpec,Step};
    use crate::record::{EventKind,InterruptionReason};

    pub(super) fn weapons(delivery:Delivery)->(BattlePack,Setup) {
        let mut pack=pack();pack.rules.opening_ticks=0;let mut setup=setup();setup.limits.max_events=5000;setup.limits.max_ticks=30;
        for actor in &mut setup.combatants {actor.equipment.clear();}
        pack.families.push(FamilyDef {name:"test-blade".into(),abilities:vec![AbilityId(1)]});
        pack.equipment.push(EquipmentDef {name:"test-blade".into(),slot:EquipSlot(0),kind:EquipKind::Weapon(WeaponDef {family:FamilyId(0),power:100,hands:0,channel:ChannelId(0),..Default::default()}),integrity:100,natural:true,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),mirrors:None});
        pack.abilities.push(AbilityDef {name:"test-strike".into(),delivery,target:TargetKind::Enemy,aimable:true,startup:1,recovery:20,cooldown:100,charges:3,interrupt:Interrupt {refund:true,..Default::default()},costs:vec![(GaugeId(0),10)],effects:vec![Effect::Damage(DamageSpec {power:Power::Weapon,scale:1000,accuracy:10000,channel:Some(ChannelId(0)),penetration:0,unavoidable:false,guard_damage:0,local_tissues:Vec::new(),local_tags:Vec::new(),on_hit:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new()})],..Default::default()});
        setup.combatants[0].equipment=vec![Equipped {visor_open:false,part:Some(PartId(0)),slot:EquipSlot(0),equipment:EquipmentId(1),integrity:100,quality:500,provenance:1},Equipped {visor_open:false,part:Some(PartId(0)),slot:EquipSlot(0),equipment:EquipmentId(1),integrity:100,quality:1500,provenance:2}];
        (pack,setup)
    }
    fn offered(battle:&mut Battle<'_>)->crate::ChoiceRequest {let Step::Need(request)=battle.advance() else {panic!("fixture awaits a decision")};request}
    fn choose(legal:crate::LegalIntent)->ActionIntent {ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:legal.target.map_or(TargetSpec::SelfOnly,|actor|TargetSpec::Actors(vec![actor])),aim:None,stance:None}}
    fn wait(battle:&mut Battle<'_>,request:crate::ChoiceRequest) {let legal=request.view.legal.iter().find(|legal|legal.ability==AbilityId(0)).unwrap();battle.submit(request.actor,choose(legal)).unwrap();}
    fn finish(battle:&mut Battle<'_>)->Outcome {loop {match battle.advance() {Step::Need(request)=>wait(battle,request),Step::Done(outcome)=>return *outcome}}}

    #[test]
    fn exact_same_clock_source_pays_resolves_and_refunds_only_its_reservation() {
        let (pack,setup)=weapons(Delivery::Contact);let mut battle=Battle::new(&pack,&setup,Recorder::Full);let request=offered(&mut battle);
        let choices:Vec<_>=request.view.legal.iter().filter(|legal|legal.ability==AbilityId(1)).collect();assert_eq!(choices.len(),2);assert_ne!(choices[0].instance,choices[1].instance);
        battle.submit(request.actor,choose(choices[1])).unwrap();assert_eq!(battle.st.actors[0].abilities[choices[0].instance.index()].uses,0);assert_eq!(battle.st.actors[0].abilities[choices[1].instance.index()].uses,1);
        let restored=Battle::restore(&pack,&battle.snapshot());assert_eq!(restored.st.actors[0].clocks[0].action.unwrap().instance,choices[1].instance);
        battle.cancel_source(0,0,battle.st.root);assert_eq!(battle.st.actors[0].abilities[choices[0].instance.index()].ready_at,0);assert_eq!(battle.st.actors[0].abilities[choices[1].instance.index()].uses,0);assert_eq!(battle.st.actors[0].gauges[0].cur,1000);
        assert!(battle.log().events.iter().any(|event|matches!(event.kind,EventKind::ActionInterrupted {source,reason:InterruptionReason::SourceLost,..} if source.instance==choices[1].instance)));
        let mut battle=Battle::new(&pack,&setup,Recorder::Off);let request=offered(&mut battle);battle.submit(request.actor,choose(choices[1])).unwrap();let outcome=finish(&mut battle);assert_eq!(outcome.impacts.len(),1);assert_eq!(outcome.impacts[0].force,150);
    }

    #[test]
    fn invalid_or_stale_source_selection_rejects_without_consuming_the_decision() {
        let (pack,setup)=weapons(Delivery::Contact);let mut battle=Battle::new(&pack,&setup,Recorder::Log);let request=offered(&mut battle);
        let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();let valid=choose(selected);let before=battle.snapshot();
        let mut cases=Vec::new();
        let mut bad=valid.clone();bad.instance=AbilityInstanceId(u32::MAX);cases.push((bad,crate::LegalityReason::UnknownInstance));
        let mut bad=valid.clone();bad.generation=SourceGeneration(1);cases.push((bad,crate::LegalityReason::StaleSource));
        let mut bad=valid.clone();bad.ability=AbilityId(0);cases.push((bad,crate::LegalityReason::UnknownAbility));
        let mut bad=valid.clone();bad.stance=Some(StanceId(u8::MAX));cases.push((bad,crate::LegalityReason::BadStance));
        let mut bad=valid.clone();bad.targets=TargetSpec::Zone(ZoneId(u8::MAX));cases.push((bad,crate::LegalityReason::BadZone));
        let mut bad=valid.clone();bad.targets=TargetSpec::Actors(vec![ActorId(u16::MAX)]);cases.push((bad,crate::LegalityReason::BadTarget));
        let mut bad=valid.clone();bad.targets=TargetSpec::Actors(vec![ActorId(1),ActorId(1)]);cases.push((bad,crate::LegalityReason::BadTarget));
        for (bad,reason) in cases {assert_eq!(battle.submit(request.actor,bad),Err(crate::Reject::IllegalIntent(reason)));assert_eq!(battle.snapshot(),before);}
        battle.submit(request.actor,valid).unwrap();assert_eq!(battle.st.actors[0].clocks[0].action.unwrap().instance,selected.instance);
    }

    #[test]
    fn restricted_startup_cancels_on_target_death_or_the_selected_parts_loss() {
        for death in [false,true] {
            let (mut pack,mut setup)=weapons(Delivery::Contact);pack.abilities[1].restricted=Some(TagId(0));pack.abilities[1].startup=3;pack.bodies[0].parts[0].severable=true;
            let mut remaining=setup.combatants[1].clone();remaining.id=ActorId(2);setup.combatants.push(remaining);
            setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:if death {ScriptAction::Remove(ActorId(1))}else {ScriptAction::Effect(ActorId(1),Effect::Sever {part:TagId(0)})}});
            let mut battle=Battle::new(&pack,&setup,Recorder::Full);let request=offered(&mut battle);let selected=request.view.legal_intent(AbilityInstanceId(0),Some(ActorId(1))).unwrap();let mut intent=choose(selected);intent.targets=TargetSpec::Part {actor:ActorId(1),part:PartId(0)};battle.submit(request.actor,intent).unwrap();
            let outcome=finish(&mut battle);assert!(outcome.impacts.is_empty());assert_eq!(battle.st.actors[0].abilities[selected.instance.index()].uses,0);assert_eq!(battle.st.actors[0].gauges[0].cur,1000);
            assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionInterrupted {source,reason:InterruptionReason::TargetLost,..} if source.instance==selected.instance)),"death={death}, events={:?}",outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::ActionInterrupted {..}|EventKind::ActionStarted {..}|EventKind::ActionResolved {..})).collect::<Vec<_>>());
        }
    }

    #[test]
    fn a_restricted_head_call_hits_the_protectors_arm_without_applying_head_control() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);pack.tags.extend(["head".into(),"arm".into()]);let mut head=pack.bodies[0].parts[0].clone();head.tags=vec![TagId(1)];pack.bodies[0].parts.push(head);pack.abilities[1].restricted=Some(TagId(1));
        pack.statuses.push(StatusDef {name:"head-contact-control".into(),no_act:true,duration:100,..Default::default()});
        let Effect::Damage(damage)=&mut pack.abilities[1].effects[0] else {panic!("damage")};damage.local_tags=vec![TagId(1)];damage.on_hit.push(Effect::ApplyStatus {status:StatusId(0),ticks:100,stacks:1,who:Who::Target,scope:StatusScope::Contact});
        let mut arm_body=pack.bodies[0].clone();arm_body.parts.truncate(1);arm_body.parts[0].tags.push(TagId(2));pack.bodies.push(arm_body);let mut guard_species=pack.species[0].clone();guard_species.body=BodyPlanId(1);pack.species.push(guard_species);
        let mut protector=setup.combatants[1].clone();protector.id=ActorId(2);protector.body=BodyPlanId(1);protector.species=SpeciesId(1);setup.combatants.push(protector);
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.st.actors[2].protecting=Some((1,100));battle.st.actors[2].covering=true;let request=offered(&mut battle);let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)&&legal.target==Some(ActorId(1))).unwrap();let mut intent=choose(selected);intent.targets=TargetSpec::Part {actor:ActorId(1),part:PartId(1)};battle.submit(request.actor,intent).unwrap();let outcome=finish(&mut battle);
        assert_eq!(outcome.impacts.len(),1);let impact=&outcome.impacts[0];assert_eq!((impact.intended,impact.intended_part,impact.target,impact.part),(ActorId(1),Some(PartId(1)),ActorId(2),Some(PartId(0))));assert_eq!(outcome.carryover[1].vitality,1000);assert!(outcome.carryover[2].vitality<1000);assert!(battle.st.actors.iter().all(|actor|actor.statuses.iter().all(|status|status.status!=StatusId(0))));
    }

    #[test]
    fn an_observed_closed_head_guard_rejects_the_restricted_call_and_the_doctrine_waits_legally() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);pack.tags.push("head".into());let mut head=pack.bodies[0].parts[0].clone();head.tags=vec![TagId(1)];pack.bodies[0].parts.push(head);pack.abilities[1].restricted=Some(TagId(1));
        let EquipKind::Armor(armor)=&mut pack.equipment[0].kind else {panic!("armor")};armor.covers=vec![(TagId(1),1000)];armor.occludes=vec![TagId(1)];setup.combatants[1].equipment.push(Equipped {visor_open:false,part:Some(PartId(1)),slot:EquipSlot(0),equipment:EquipmentId(0),integrity:100,quality:1000,provenance:1});
        pack.doctrines[0].rules.push(Rule {when:crate::expr::Predicate::True,ability:AbilityRef::Id(AbilityId(1)),target:crate::expr::Selector::Enemies,aim:None});
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);let request=offered(&mut battle);assert!(!request.view.legal.iter().any(|legal|legal.ability==AbilityId(1)));let before=battle.snapshot();
        let invalid=ActionIntent {instance:AbilityInstanceId(0),generation:SourceGeneration(0),ability:AbilityId(1),targets:TargetSpec::Part {actor:ActorId(1),part:PartId(1)},aim:None,stance:None};assert!(battle.submit(request.actor,invalid).is_err());assert_eq!(battle.snapshot(),before);
        let mut doctrine=crate::Doctrine::new(&pack);let intent=crate::Decider::choose(&mut doctrine,&request.view);assert_eq!(intent.ability,AbilityId(0));battle.submit(request.actor,intent).unwrap();assert!(!battle.log().events.iter().any(|event|matches!(event.kind,EventKind::IntentRejected {..})));
    }

    #[test]
    fn cooling_first_source_does_not_hide_ready_second_source_or_lend_its_reach() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);let mut longer=pack.equipment[1].clone();let EquipKind::Weapon(weapon)=&mut longer.kind else {panic!("weapon")};weapon.reach=1;pack.equipment.push(longer);setup.combatants[0].equipment[1].equipment=EquipmentId(2);setup.arena.bands=2;setup.combatants[1].placement.band=1;
        let mut battle=Battle::new(&pack,&setup,Recorder::Off);let request=offered(&mut battle);let choices:Vec<_>=request.view.legal.iter().filter(|legal|legal.ability==AbilityId(1)).collect();assert_eq!(choices.len(),1);assert_eq!(battle.st.actors[0].abilities[choices[0].instance.index()].via,Some(1));
        let first=battle.st.actors[0].abilities.iter().position(|known|known.ability==AbilityId(1)&&known.via==Some(0)).unwrap();let mut wrong=choose(choices[0]);wrong.instance=AbilityInstanceId(first as u32);assert!(battle.submit(request.actor,wrong).is_err());
        battle.st.actors[1].band=0;battle.st.actors[0].abilities[first].ready_at=100;let mut view=crate::CombatView::default();let mut spare=Vec::new();battle.build_view(0,0,&mut view,&mut spare);assert!(view.legal.iter().any(|legal|legal.instance==choices[0].instance));assert!(!view.legal.iter().any(|legal|legal.instance==AbilityInstanceId(first as u32)));
    }

    #[test]
    fn launched_projectile_survives_source_death_with_frozen_power_and_snapshot_work() {
        let (pack,mut setup)=weapons(Delivery::Projectile {travel_ticks:3});setup.script.push(ScriptStep {when:ScriptWhen::At(2),action:ScriptAction::Remove(ActorId(0))});
        let mut digest=None;
        for recorder in [Recorder::Off,Recorder::Log,Recorder::Full] {
            let mut battle=Battle::new(&pack,&setup,recorder);let request=offered(&mut battle);let choice=request.view.legal.iter().filter(|legal|legal.ability==AbilityId(1)).last().unwrap();battle.submit(request.actor,choose(choice)).unwrap();
            while battle.now()<1 {let request=offered(&mut battle);wait(&mut battle,request);}
            assert_eq!(battle.st.active_work.len(),1);let mut restored=Battle::restore(&pack,&battle.snapshot());
            let outcome=finish(&mut battle);let resumed=finish(&mut restored);assert_eq!(outcome.state_digest,resumed.state_digest);assert_eq!(outcome.duration,4);assert_eq!(outcome.impacts.len(),1);assert_eq!(outcome.impacts[0].force,150);assert!(!outcome.carryover[0].alive);assert!(battle.st.active_work.is_empty());assert!(battle.st.queue.is_empty());
            if let Some(before)=digest {assert_eq!(before,outcome.state_digest);}digest=Some(outcome.state_digest);
        }
    }

    #[test]
    fn ranged_shot_travels_longer_and_suffers_engaged_penalty() {
        let (mut pack, mut setup) = weapons(Delivery::Projectile { travel_ticks: 3 });
        pack.tags.push("ranged".into());
        pack.abilities[1].tags.push(TagId(1));
        pack.rules.missile_travel_per_band = 4;
        pack.abilities[1].reach = Some(2);
        pack.rules.ranged_engaged_penalty = 5000;
        pack.rules.missile_dim_penalty = 5000;
        pack.rules.graze_band = 0;
        setup.arena.bands = 3;
        setup.combatants[1].placement.band = 2;
        let mut battle = Battle::new(&pack, &setup, Recorder::Log);
        let request = offered(&mut battle);
        let selected = request.view.legal.iter().find(|legal| legal.ability==AbilityId(1)).unwrap();
        battle.submit(request.actor, choose(selected)).unwrap();
        let outcome = finish(&mut battle);
        assert_eq!(outcome.impacts.len(), 1);
        assert!(outcome.duration > 10, "travel grows with distance, got {}", outcome.duration);
        let mut close = setup.clone();
        close.combatants[1].placement.band = 0;
        let mut battle = Battle::new(&pack, &close, Recorder::Full);
        battle.st.actors[0].band = 0; battle.st.actors[1].band = 0;
        let spec = DamageSpec { power: Power::Fixed(100), scale: 1000, accuracy: 0, channel: Some(ChannelId(0)), penetration: 0, unavoidable: false, guard_damage: 0, local_tissues: Vec::new(), local_tags: Vec::new(), on_hit: Vec::new(), on_contact: Vec::new(), on_guard: Vec::new(), on_miss: Vec::new() };
        let struck = battle.strike(&spec, Ctx { ability: Some(AbilityId(1)), ..context(&battle) }, 1);
        assert_eq!(struck.degree, crate::record::Degree::Miss);
        pack.abilities[1].tags.clear();
        let mut battle = Battle::new(&pack, &close, Recorder::Full);
        battle.st.actors[0].band = 0; battle.st.actors[1].band = 0;
        let struck = battle.strike(&spec, Ctx { ability: Some(AbilityId(1)), ..context(&battle) }, 1);
        assert!(struck.degree >= crate::record::Degree::Hit);
    }

    #[test]
    fn ammo_is_spent_and_empty_quiver_forbids_the_shot() {
        let (mut pack, mut setup) = weapons(Delivery::Contact);
        pack.items.push(ItemDef { name: "arrow".into(), ability: Some(AbilityId(0)), mirrors: None });
        pack.abilities[1].ammo.push((ItemRef(0), 1));
        setup.combatants[0].consumables.push((ItemRef(0), 2));
        let mut battle = Battle::new(&pack, &setup, Recorder::Log);
        assert!(battle.unusable(0, 0, AbilityInstanceId(1)).is_none());
        let request = offered(&mut battle);
        let selected = request.view.legal.iter().find(|legal| legal.ability==AbilityId(1)).unwrap().clone();
        battle.submit(request.actor, choose(selected)).unwrap();
        assert_eq!(battle.st.actors[0].items.iter().find(|held| held.0==ItemRef(0)).unwrap().2, 1);
        let outcome = finish(&mut battle);
        assert_eq!(outcome.carryover[0].consumed, vec![(ItemRef(0), 1)]);
        let mut empty = setup.clone();
        empty.combatants[0].consumables = vec![(ItemRef(0), 0)];
        let battle = Battle::new(&pack, &empty, Recorder::Off);
        assert_eq!(battle.unusable(0, 0, AbilityInstanceId(1)), Some(crate::decide::LegalityReason::Unaffordable));
    }

    #[test]
    fn variant_scales_attributes_adds_status_ability_and_leads() {
        let (pack, mut setup) = weapons(Delivery::Contact);
        let variant = crate::pack::VariantDef { name: "alpha".into(), prefix: "Alpha".into(), chance: 10, attribute_scales: vec![(crate::ids::AttributeId(0), 1500)], gauge_scales: vec![], status: None, ability: Some(crate::ids::AbilityId(1)), commander: true };
        assert!(setup.combatants[0].attributes.is_empty());
        assert!(!setup.combatants[0].leader);
        let mut setup = setup.combatants[0].clone();
        pack.apply_variant(&mut setup, &variant);
        assert_eq!(setup.attributes, vec![(crate::ids::AttributeId(0), 1500)]);
        assert_eq!(setup.build.abilities, vec![crate::ids::AbilityId(1)]);
        assert!(setup.leader);
    }

    #[test]
    fn delivery_clock_bounds_reject_unrepresentable_travel_and_bound_sustain_interval() {        for sustained in [false,true] {
            let (mut pack,setup)=weapons(if sustained {Delivery::Sustained {interval_ticks:u32::MAX}}else {Delivery::Projectile {travel_ticks:u32::MAX}});if sustained {pack.abilities[1].active=3;}
            let mut battle=Battle::new(&pack,&setup,Recorder::Log);let request=offered(&mut battle);let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();battle.submit(request.actor,choose(selected)).unwrap();
            let outcome=finish(&mut battle);assert!(outcome.stalled);assert_eq!(outcome.impacts.len(),usize::from(sustained));assert!(battle.st.queue.is_empty());assert!(battle.st.active_work.is_empty());
            if !sustained {assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::BattleEnded {stalled:true})));}
        }
    }

    #[test]
    fn source_loss_on_the_release_tick_before_the_batch_never_launches_or_pulses() {
        for delivery in [Delivery::Contact,Delivery::Projectile {travel_ticks:3},Delivery::Sustained {interval_ticks:2}] {
            let (mut pack,mut setup)=weapons(delivery);if matches!(delivery,Delivery::Sustained {..}) {pack.abilities[1].active=10;}
            setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Remove(ActorId(0))});
            let mut battle=Battle::new(&pack,&setup,Recorder::Log);let request=offered(&mut battle);let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();battle.submit(request.actor,choose(selected)).unwrap();let outcome=finish(&mut battle);
            assert!(outcome.impacts.is_empty());assert!(battle.st.active_work.is_empty());assert!(battle.st.queue.is_empty());assert_eq!(battle.st.actors[0].life,LifeState::Dead);assert_eq!(battle.st.actors[0].abilities[selected.instance.index()].uses,0);
            assert!(!outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionLaunched {..}|EventKind::ActionResolved {ability:AbilityId(1),..})));
            assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionInterrupted {source,reason:InterruptionReason::SourceLost,..} if source.instance==selected.instance)));
        }
    }

    /// Both fighters wind up a one-tick strike against each other, so both blows come due on the
    /// same tick; each has only the vitality its strike costs plus one, so one landed blow kills. The blow that resolves first
    /// kills its target, and the dead target's own due blow must be dropped: it neither resolves,
    /// nor hits, nor leaves the first fighter dead beside it.
    #[test]
    fn a_blow_due_on_the_tick_its_source_dies_is_dropped_not_landed() {
        for delivery in [Delivery::Contact,Delivery::Sustained {interval_ticks:2}] {
            let (mut pack,mut setup)=weapons(delivery);if matches!(delivery,Delivery::Sustained {..}) {pack.abilities[1].active=10;}
            setup.combatants[1].equipment=setup.combatants[0].equipment.clone();
            let mut battle=Battle::new(&pack,&setup,Recorder::Log);for fighter in 0..2 {battle.st.actors[fighter].gauges[0].cur=11;}
            let outcome=loop {
                match battle.advance() {
                    Step::Need(request)=>{
                        let strike=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)&&legal.target.is_some());
                        if let Some(strike) = strike {battle.submit(request.actor,choose(strike.clone())).unwrap();} else {wait(&mut battle,request);}
                    },
                    Step::Done(outcome)=>break *outcome,
                }
            };
            let events=&outcome.log.events;
            let death=events.iter().position(|event|matches!(event.kind,EventKind::Died {..})).expect("a frail fighter dies to the first blow");
            let EventKind::Died {actor:dead,..}=events[death].kind else {unreachable!()};
            let after=&events[death+1..];
            assert!(!after.iter().any(|event|matches!(event.kind,EventKind::ActionResolved {actor,..}|EventKind::ActionLaunched {actor,..}|EventKind::AttackResolved {attacker:actor,..}|EventKind::DamageApplied {by:Some(actor),..} if actor==dead)),"{delivery:?}: the dead fighter acted after dying: {after:?}");
            assert!(after.iter().any(|event|matches!(event.kind,EventKind::ActionInterrupted {actor,reason:InterruptionReason::SourceLost,..} if actor==dead)),"{delivery:?}: the dropped blow is recorded as lost with its source");
            assert_eq!(outcome.impacts.len(),1,"{delivery:?}");assert_ne!(outcome.impacts[0].attacker,dead);
            assert_eq!(events.iter().filter(|event|matches!(event.kind,EventKind::Died {..})).count(),1,"{delivery:?}: no mutual kill");
        }
    }

    #[test]
    fn sustained_source_loss_stops_pulses_and_removes_only_owned_statuses() {
        let (mut pack,mut setup)=weapons(Delivery::Sustained {interval_ticks:2});pack.abilities[1].active=20;
        if let Effect::Damage(spec)=&mut pack.abilities[1].effects[0] {spec.power=Power::Fixed(1);}
        pack.statuses.push(StatusDef {name:"owned-control".into(),duration:100,lasting:true,..Default::default()});pack.abilities[1].effects.push(Effect::ApplyStatus {status:StatusId(0),ticks:100,stacks:1,who:Who::Target,scope:StatusScope::Body});setup.combatants[1].start_statuses.push((StatusId(0),100));setup.script.push(ScriptStep {when:ScriptWhen::At(5),action:ScriptAction::Remove(ActorId(0))});
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);let request=offered(&mut battle);let choice=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();battle.submit(request.actor,choose(choice)).unwrap();let outcome=finish(&mut battle);
        assert_eq!(outcome.impacts.len(),2);assert!(battle.st.active_work.is_empty());assert!(battle.st.actors[1].statuses.iter().all(|status|status.owner.is_none()));assert_eq!(battle.st.actors[1].statuses.iter().filter(|status|status.status==StatusId(0)).count(),1);assert_eq!(outcome.carryover[1].statuses,vec![StatusId(0)]);assert!(battle.st.queue.is_empty());
    }
    #[test]
    fn full_gear_domain_offers_and_submits_an_instance_above_u16() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);
        let prototype=pack.abilities[1].clone();
        pack.abilities.truncate(1);
        for id in 1..=300 {let mut ability=prototype.clone();ability.name=format!("source-{id}");ability.costs.clear();ability.charges=0;pack.abilities.push(ability);}
        pack.families[0].abilities=(1..=300).map(AbilityId).collect();
        pack.equipment[1].abilities.clear();
        let mut piece=setup.combatants[0].equipment[0];piece.quality=1000;
        setup.combatants[0].equipment=(0..256).map(|provenance|Equipped {provenance,quality:if provenance==255 {1500}else{500},..piece}).collect();
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);let request=offered(&mut battle);
        assert_eq!(request.view.legal.sources.len(),76801);
        assert_eq!(request.view.legal.groups.len(),2,"actor and self target sets are stored once");
        let selected=request.view.legal_intent(AbilityInstanceId(76799),Some(ActorId(1))).unwrap();
        assert!(selected.instance.0>u32::from(u16::MAX));
        let snapshot=battle.snapshot();let mut restored=Battle::restore(&pack,&snapshot);
        let mut invalidated=Battle::restore(&pack,&snapshot);invalidated.st.actors[0].gear[255].usable=false;
        assert_eq!(invalidated.submit(request.actor,choose(selected)),Err(crate::Reject::IllegalIntent(crate::LegalityReason::NoWeapon)),"losing the selected source cannot substitute an equal surviving piece");
        restored.submit(request.actor,choose(selected)).unwrap();
        assert_eq!(restored.st.actors[0].clocks[0].action.unwrap().instance,selected.instance);
        assert_eq!(restored.st.actors[0].abilities[selected.instance.index()].uses,1);
        assert_eq!(restored.st.actors[0].abilities[selected.instance.index()].ready_at,100);
        assert!(restored.log().events.iter().any(|event|matches!(event.kind,EventKind::ActionStarted {source,..} if source.instance==selected.instance)));
        let outcome=finish(&mut restored);assert_eq!(outcome.impacts[0].force,150,"the last mounted piece supplies the actual power");
    }

    #[test]
    fn local_control_cancels_only_its_contact_clock_and_body_control_cancels_the_other() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);
        pack.capacities=vec!["vision".into()];
        let mut other=pack.bodies[0].parts[0].clone();other.source=Some(1);other.capacities=vec![(CapacityId(0),1000)];
        pack.bodies[0].parts[0].source=Some(0);pack.bodies[0].parts[0].capacities=vec![(CapacityId(0),1000)];pack.bodies[0].parts.push(other);pack.bodies[0].capacity_full=vec![2000];pack.species[0].sources=vec!["first".into(),"second".into()];
        setup.combatants[0].equipment[1].part=Some(PartId(1));pack.abilities[1].startup=10;
        pack.statuses.push(StatusDef {name:"source-control".into(),no_act:true,duration:100,impairs:vec![(CapacityId(0),1000)],..Default::default()});
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);
        for clock in 0..2 {let request=offered(&mut battle);assert_eq!((request.actor,request.view.me.clock),(ActorId(0),clock));let choice=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();assert_eq!(choice.source.part,Some(PartId(clock)));battle.submit(request.actor,choose(choice)).unwrap();}
        battle.apply_status(0,crate::statuses::Applying {scope:crate::state::ControlScope::Part(PartId(0)),..crate::statuses::Applying::new(StatusId(0),Some(1))},battle.st.root);
        assert!(battle.st.actors[0].clocks[0].action.is_none());assert_eq!(battle.st.actors[0].clocks[1].phase,crate::state::Phase::Startup);
        assert_eq!(battle.st.actors[0].capacities[0],1000);assert!(battle.visual(0));
        assert!(battle.log().events.iter().any(|event|matches!(event.kind,EventKind::ActionInterrupted {reason:InterruptionReason::Control(crate::state::ControlScope::Part(PartId(0))),source,..} if source.part==Some(PartId(0)))));
        battle.apply_status(0,crate::statuses::Applying::new(StatusId(0),Some(1)),battle.st.root);
        assert!(battle.st.actors[0].clocks[1].action.is_none());assert_eq!(battle.st.actors[0].capacities[0],0);assert!(!battle.visual(0));
        assert_eq!(battle.st.actors[0].gauges[0].cur,1000,"each exact reservation is refunded once");
    }

    #[test]
    fn reaction_uses_the_ready_exact_source_and_delays_only_its_clock() {
        let (mut pack,setup)=weapons(Delivery::Contact);pack.species[0].sources=vec!["first".into(),"other".into()];
        pack.abilities[1].reaction=Some(Reaction {on:TriggerKind::ActionBegun,tag:None,delay:4});
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);
        let slots:Vec<_>=battle.st.actors[0].abilities.iter().enumerate().filter(|(_,known)|known.ability==AbilityId(1)).map(|(index,_)|index).collect();battle.st.actors[0].abilities[slots[0]].ready_at=100;
        battle.fire(TriggerKind::ActionBegun,0,Some(1),None,battle.st.root,0);
        assert_eq!(battle.st.actors[0].abilities[slots[0]].uses,0);assert_eq!(battle.st.actors[0].abilities[slots[1]].uses,1);
        assert_eq!(battle.st.actors[0].clocks[0].ready_at,4);assert_eq!(battle.st.actors[0].clocks[1].ready_at,0);
        assert_eq!(battle.st.impacts[0].force,150);
        assert!(battle.log().events.iter().any(|event|matches!(event.kind,EventKind::Reacted {source,..} if source.instance==AbilityInstanceId(slots[1] as u32))));
    }
    #[test]
    fn reaction_consumes_its_exact_item_and_cannot_reuse_a_spent_held_dose() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);setup.combatants[0].equipment.clear();
        pack.items.push(ItemDef {name:"reaction-dose".into(),ability:Some(AbilityId(1)),mirrors:None});setup.combatants[0].consumables=vec![(ItemRef(0),1)];
        pack.abilities[1].reaction=Some(Reaction {on:TriggerKind::ActionBegun,tag:None,delay:4});pack.abilities[1].cooldown=0;
        if let Effect::Damage(spec)=&mut pack.abilities[1].effects[0] {spec.power=Power::Fixed(10);}
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);battle.fire(TriggerKind::ActionBegun,0,Some(1),None,battle.st.root,0);
        assert_eq!(battle.st.actors[0].items[0].2,1);assert_eq!(battle.st.impacts.len(),1);
        battle.fire(TriggerKind::ActionBegun,0,Some(1),None,battle.st.root,0);assert_eq!(battle.st.impacts.len(),1);
        assert!(battle.log().events.iter().any(|event|matches!(event.kind,EventKind::ItemUsed {actor:ActorId(0),item:ItemRef(0)})));
    }

    #[test]
    fn sustained_zero_hand_source_stops_when_its_physical_part_is_controlled() {
        let (mut pack,setup)=weapons(Delivery::Sustained {interval_ticks:2});pack.abilities[1].active=20;pack.statuses.push(StatusDef {name:"physical-control".into(),no_act:true,duration:100,..Default::default()});
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);let request=offered(&mut battle);let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();battle.submit(request.actor,choose(selected)).unwrap();
        while battle.now()<1 {let request=offered(&mut battle);wait(&mut battle,request);}
        assert_eq!(battle.st.impacts.len(),1);assert_eq!(battle.st.actors[0].clocks[0].part,None,"the physical mounted part differs from the generic clock anchor");
        battle.apply_status(0,crate::statuses::Applying {scope:crate::state::ControlScope::Part(PartId(0)),..crate::statuses::Applying::new(StatusId(0),Some(1))},battle.st.root);
        let outcome=finish(&mut battle);assert_eq!(outcome.impacts.len(),1,"control of the actual source stops later pulses");assert!(battle.st.active_work.is_empty());
    }

    #[test]
    fn local_power_modifier_follows_only_the_selected_physical_source() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);pack.stats.push(StatDef {base:1000,min:1,max:2000,..Default::default()});pack.stat_order.push(StatId(1));pack.core.power=Some(StatId(1));pack.species[0].sources=vec!["first".into(),"second".into()];
        pack.bodies[0].parts[0].source=Some(0);let mut second=pack.bodies[0].parts[0].clone();second.source=Some(1);pack.bodies[0].parts.push(second);
        setup.combatants[0].equipment[0].quality=1000;setup.combatants[0].equipment[1].quality=1000;setup.combatants[0].equipment[1].part=Some(PartId(1));
        pack.statuses.push(StatusDef {name:"weak-source".into(),duration:100,modifiers:vec![Modifier {stat:StatId(1),kind:ModKind::Flat,amount:-500,category:0,per_stack:false}],..Default::default()});
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);battle.apply_status(0,crate::statuses::Applying {scope:crate::state::ControlScope::Part(PartId(0)),..crate::statuses::Applying::new(StatusId(0),Some(1))},battle.st.root);
        assert_eq!(battle.st.actors[0].stats[1],1000,"a local modifier does not change the other source's body stat");
        for clock in 0..2 {let request=offered(&mut battle);assert_eq!(request.view.me.clock,clock);let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();battle.submit(request.actor,choose(selected)).unwrap();}
        let outcome=finish(&mut battle);assert_eq!(outcome.impacts.iter().map(|impact|impact.force).collect::<Vec<_>>(),vec![50,100]);
    }

    #[test]
    fn local_stat_dependencies_follow_the_selected_source_without_affecting_its_sibling() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);pack.species[0].sources=vec!["first".into(),"second".into()];pack.bodies[0].parts[0].source=Some(0);
        let mut second=pack.bodies[0].parts[0].clone();second.source=Some(1);pack.bodies[0].parts.push(second);setup.combatants[0].equipment[1].part=Some(PartId(1));
        pack.stats.push(StatDef {base:0,min:0,max:2000,terms:vec![StatTerm {source:StatSource::Stat(StatId(0)),permille:1000}],..Default::default()});pack.stat_order.push(StatId(1));pack.core.power=Some(StatId(1));
        pack.statuses.push(StatusDef {name:"scoped-input".into(),duration:100,modifiers:vec![Modifier {stat:StatId(0),kind:ModKind::Flat,amount:-500,category:0,per_stack:false}],..Default::default()});
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.apply_status(0,crate::statuses::Applying {scope:crate::state::ControlScope::Part(PartId(0)),..crate::statuses::Applying::new(StatusId(0),Some(1))},battle.st.root);
        for _ in 0..2 {let request=offered(&mut battle);let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();battle.submit(request.actor,choose(selected)).unwrap();}
        let outcome=finish(&mut battle);assert_eq!(outcome.impacts.iter().find(|impact|impact.source==Some(PartId(0))).unwrap().force,25);assert_eq!(outcome.impacts.iter().find(|impact|impact.source==Some(PartId(1))).unwrap().force,150);
    }

    #[test]
    fn mounted_descendant_uses_its_nearest_authored_source_clock() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);pack.species[0].sources=vec!["main".into(),"head".into()];pack.bodies[0].parts[0].source=Some(1);
        let mut child=pack.bodies[0].parts[0].clone();child.parent=Some(PartId(0));child.source=None;pack.bodies[0].parts.push(child);setup.combatants[0].equipment.truncate(1);setup.combatants[0].equipment[0].part=Some(PartId(1));
        let mut battle=Battle::new(&pack,&setup,Recorder::Off);let first=offered(&mut battle);assert_eq!(first.view.me.clock,0);assert!(!first.view.legal.iter().any(|legal|legal.ability==AbilityId(1)));wait(&mut battle,first);
        let second=offered(&mut battle);assert_eq!(second.view.me.clock,1);let selected=second.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();assert_eq!((selected.source.clock,selected.source.part),(1,Some(PartId(1))));battle.submit(second.actor,choose(selected)).unwrap();
    }
    #[test]
    fn local_rate_modifier_changes_only_its_sources_startup_and_recovery() {
        let (mut pack,mut setup)=weapons(Delivery::Contact);pack.species[0].sources=vec!["first".into(),"second".into()];pack.bodies[0].parts[0].source=Some(0);
        let mut second=pack.bodies[0].parts[0].clone();second.source=Some(1);pack.bodies[0].parts.push(second);setup.combatants[0].equipment[1].part=Some(PartId(1));
        pack.statuses.push(StatusDef {name:"slow-source".into(),duration:100,modifiers:vec![Modifier {stat:StatId(0),kind:ModKind::Flat,amount:-500,category:0,per_stack:false}],..Default::default()});
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);battle.apply_status(0,crate::statuses::Applying {scope:crate::state::ControlScope::Part(PartId(0)),..crate::statuses::Applying::new(StatusId(0),Some(1))},battle.st.root);
        for clock in 0..2 {let request=offered(&mut battle);assert_eq!(request.view.me.clock,clock);let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)).unwrap();battle.submit(request.actor,choose(selected)).unwrap();}
        assert_eq!(battle.st.actors[0].clocks[0].action.unwrap().resolve_at,2);assert_eq!(battle.st.actors[0].clocks[1].action.unwrap().resolve_at,1);
        let outcome=finish(&mut battle);assert_eq!(battle.st.actors[0].clocks[0].ready_at,42);assert!(outcome.log.events.iter().any(|event|event.tick==1&&matches!(event.kind,EventKind::ActionResolved {source,..} if source.clock==1)),"events={:?}",outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::ActionInterrupted {..}|EventKind::ActionStarted {..}|EventKind::ActionResolved {..})).collect::<Vec<_>>());
    }

}

#[test]
fn carried_vitality_modifiers_do_not_satisfy_first_blood_until_actual_harm() {
    let mut pack=pack();pack.gauges[0].max_base=0;pack.gauges[0].max_stat=Some(StatId(0));
    pack.statuses.push(StatusDef {name:"lowered-vitality".into(),duration:1000,max_stacks:1,modifiers:vec![Modifier {stat:StatId(0),kind:ModKind::Flat,amount:-500,category:0,per_stack:false}],..Default::default()});
    let mut setup=setup();for side in &mut setup.sides {side.objective=Objective::FirstBlood;}setup.combatants[0].start_statuses.push((StatusId(0),1));
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);
    assert!(!battle.state().over,"carried physiology does not satisfy the objective before any harm");
    assert_eq!((battle.state().actors[0].vitality_start,battle.state().actors[0].gauges[0].cur),(500,500));
    let mut ctx=context(&battle);ctx.actor=1;
    battle.wound(0,Some(0),1,0,ChannelId(0),crate::record::Degree::Hit,Some(1),ctx.cause,ctx,1);
    let crate::Step::Done(outcome)=battle.advance() else {panic!("actual contact satisfies first blood");};
    assert_eq!(outcome.results,vec![(SideId(0),SideResult::Lost),(SideId(1),SideResult::Won)]);
    assert_eq!(outcome.carryover[0].vitality,499);
}

#[test]
fn an_unbound_weapon_power_grant_cannot_offer_or_borrow_another_pieces_weapon() {
    let (mut pack,mut setup)=completion::weapons(Delivery::Contact);
    setup.combatants[0].equipment.clear();setup.combatants[0].build.abilities=vec![AbilityId(1)];
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Off);
    let crate::Step::Need(request)=battle.advance() else {panic!("actor chooses")};
    assert!(!request.view.legal.iter().any(|legal|legal.ability==AbilityId(1)),"weapon power needs an exact granting weapon");
    let instance=battle.st.actors[0].abilities.iter().position(|known|known.ability==AbilityId(1)).unwrap();
    assert_eq!(battle.unusable(0,0,AbilityInstanceId(instance as u32)),Some(crate::LegalityReason::NoWeapon));
    pack.abilities[1].effects.clear();let mut fixed=Battle::new(&pack,&setup,crate::Recorder::Off);let crate::Step::Need(request)=fixed.advance() else {panic!("actor chooses")};assert!(request.view.legal.iter().any(|legal|legal.ability==AbilityId(1)),"unbound non-weapon techniques remain real grants");
}

#[test]
fn initialization_rejects_its_event_budget_before_returning_partial_observations() {
    let pack=pack();let mut setup=setup();setup.limits.max_events=1000;
    let events=Battle::try_new(&pack,&setup,Recorder::Log).unwrap().state().next_event;
    for recorder in [Recorder::Off,Recorder::Log,Recorder::Full] {
        for limit in [0,1,events-1] {
            setup.limits.max_events=limit;
            let result=Battle::try_new(&pack,&setup,recorder);
            assert!(matches!(result,Err(ref error) if error.contains("initialization exceeds event limit")),"a rejected initialization cannot expose a partial audience or actor roster");
        }
        setup.limits.max_events=events;
        assert_eq!(Battle::try_new(&pack,&setup,recorder).unwrap().state().next_event,events);
    }
}

#[test]
fn initial_anatomy_uses_one_shared_cohort_and_preserves_full_actor_identity() {
    let pack=pack();let mut setup=setup();let template=setup.combatants[0].clone();setup.combatants.clear();setup.limits.max_events=1000;
    for raw in 0..32 {let mut actor=template.clone();actor.id=ActorId(if raw==31 {u16::MAX}else {raw});actor.side=SideId((raw%2) as u8);setup.combatants.push(actor);}
    let off=Battle::try_new(&pack,&setup,Recorder::Off).unwrap();let log=Battle::try_new(&pack,&setup,Recorder::Log).unwrap();let full=Battle::try_new(&pack,&setup,Recorder::Full).unwrap();
    assert_eq!(off.state().next_event,log.state().next_event);assert_eq!(log.state().next_event,full.state().next_event);assert_eq!(log.log(),full.log());
    assert!(off.log().audiences.is_empty());assert_eq!(log.log().audiences.len(),1);assert_eq!(log.log().audiences[0].len(),32);assert_eq!(log.log().audiences[0].last(),Some(&ActorId(u16::MAX)));
    let observations=log.log().events.iter().filter(|event|matches!(event.kind,crate::record::EventKind::AnatomyObserved {..})).count();assert_eq!(observations,64,"public and private observations grow once per subject");
    let restored=Battle::try_restore(&pack,&log.snapshot()).unwrap();assert_eq!(restored.log(),log.log());
}

#[test]
fn summoning_after_the_last_actor_identity_records_a_limit_instead_of_overflowing() {
    let pack=pack();let mut setup=setup();setup.combatants[1].id=ActorId(u16::MAX);
    let mut battle=Battle::try_new(&pack,&setup,Recorder::Log).unwrap();battle.apply_effect(&Effect::Summon {species:SpeciesId(0),count:1},context(&battle),0);
    assert!(battle.state().over&&battle.state().stalled);assert_eq!(battle.state().actors.len(),2);assert!(battle.log().events.iter().any(|event|event.cause.is_none()&&matches!(event.kind,crate::record::EventKind::BattleEnded {stalled:true})));
    assert!(battle.state().queue.is_empty());
}

#[test]
fn a_fight_joined_late_by_someone_without_nerve_restores() {
    let pack=pack();let mut battle=Battle::try_new(&pack,&setup(),Recorder::Log).unwrap();battle.st.now=5;
    battle.apply_effect(&Effect::Summon {species:SpeciesId(0),count:1},context(&battle),0);
    assert_eq!(battle.state().actors.len(),3);let restored=Battle::try_restore(&pack,&battle.snapshot()).unwrap();assert_eq!(restored.snapshot(),battle.snapshot());
}

#[test]
fn anatomy_audience_changes_when_a_seeing_actor_falls_rouses_or_leaves() {
    let pack=pack();let mut battle=Battle::new(&pack,&setup(),Recorder::Log);
    let latest=|battle:&Battle<'_>|battle.log().events.iter().rev().find_map(|event|match event.kind {crate::record::EventKind::AnatomyObserved {audience:crate::record::ObservationAudience::Set(id),..}=>Some(id),_=>None}).unwrap();
    assert!(battle.log().observes(crate::record::ObservationAudience::Set(latest(&battle)),ActorId(0)));
    battle.down(0,battle.st.root);battle.observe_anatomy(1);let down=latest(&battle);
    assert!(!battle.log().observes(crate::record::ObservationAudience::Set(down),ActorId(0)));assert!(battle.st.actors[0].anatomy.unwrap().4,"falling need not change sight capacity");
    battle.st.actors[0].stable=true;battle.apply_effect(&Effect::Rouse {vitality:100},context(&battle),0);battle.observe_anatomy(1);let roused=latest(&battle);assert!(battle.log().observes(crate::record::ObservationAudience::Set(roused),ActorId(0)));
    battle.depart(0,Leave::Flee,battle.st.root);battle.observe_anatomy(1);assert!(!battle.log().observes(crate::record::ObservationAudience::Set(latest(&battle)),ActorId(0)));
    assert!(battle.log().observes(crate::record::ObservationAudience::Set(roused),ActorId(0)),"later departure cannot rewrite the historical audience");
}

fn contact_fixture()->(BattlePack,Setup,DamageSpec) {
    let mut pack=pack();pack.tags.push("head".into());let mut head=pack.bodies[0].parts[0].clone();head.vital_share=0;head.tags.push(TagId(1));pack.bodies[0].parts.push(head);pack.rules.graze_band=10;pack.rules.graze_damage=500;
    for name in ["contact-marker","head-hit-marker","guard-marker"] {pack.statuses.push(StatusDef {name:name.into(),duration:100,..Default::default()});}
    let apply=|status,scope|Effect::ApplyStatus {status:StatusId(status),ticks:100,stacks:1,who:Who::Target,scope};
    let damage=DamageSpec {power:Power::Fixed(100),scale:1000,accuracy:1000,channel:Some(ChannelId(0)),penetration:0,unavoidable:false,guard_damage:100,local_tissues:Vec::new(),local_tags:vec![TagId(1)],on_hit:vec![apply(1,StatusScope::Contact)],on_contact:vec![apply(0,StatusScope::Contact)],on_guard:vec![apply(2,StatusScope::Body)],on_miss:Vec::new()};
    let mut setup=setup();setup.limits.max_events=1000;setup.combatants[1].equipment.clear();(pack,setup,damage)
}

#[test]
fn local_followups_distinguish_torso_head_graze_armor_and_transferred_force() {
    for case in 0..5 {
        let (mut pack,mut setup,mut damage)=contact_fixture();let part=PartId(if case==0 {0}else {1});
        if case>=3 {let EquipKind::Armor(armor)=&mut pack.equipment[0].kind else {panic!("armor")};armor.protection[0].1=1000;setup.combatants[1].equipment.push(Equipped {visor_open:false,part:None,slot:EquipSlot(0),equipment:EquipmentId(0),integrity:100,quality:1000,provenance:1});}
        if case==2 {damage.accuracy=-1;}if case==4 {pack.channels[0].transfer=1000;}
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);let ctx=Ctx {part:Some(part),..context(&battle)};battle.apply_effect(&Effect::Damage(damage),ctx,1);
        let impact=&battle.st.impacts[0];assert_eq!(impact.part,Some(part));assert_eq!(impact.structural,if case>=3 {0}else if case==2 {50}else {100});assert_eq!(impact.vitality,if case==0||case==4 {100}else {0});
        assert!(battle.st.actors[1].statuses.iter().any(|status|status.status==StatusId(0)&&status.scope==crate::state::ControlScope::Part(part)));
        assert_eq!(battle.st.actors[1].statuses.iter().any(|status|status.status==StatusId(1)),case==1||case==4,"only a head hit with transmitted force receives the head followup");
        assert!(!battle.st.actors[1].statuses.iter().any(|status|status.status==StatusId(2)));assert_eq!(impact.transfer,if case==4 {100}else {0});
    }
}

#[test]
fn on_miss_recoil_hits_only_the_attacker_on_a_miss() {
    let (mut pack, setup, _) = contact_fixture();
    pack.statuses.push(StatusDef { name: "recoil-mark".into(), duration: 100, ..Default::default() });
    let recoil = Effect::ApplyStatus { status: StatusId(3), ticks: 10, stacks: 1, who: Who::Target, scope: StatusScope::Body };
    let present = |battle: &Battle<'_>, index: usize| battle.st.actors[index].statuses.iter().any(|status| status.status == StatusId(3));
    let mut missed = DamageSpec { power: Power::Fixed(100), scale: 1000, accuracy: -100000, channel: Some(ChannelId(0)), penetration: 0, unavoidable: false, guard_damage: 0, local_tissues: Vec::new(), local_tags: Vec::new(), on_hit: Vec::new(), on_contact: Vec::new(), on_guard: Vec::new(), on_miss: vec![recoil.clone()] };
    let mut battle = Battle::new(&pack, &setup, Recorder::Log);
    battle.apply_effect(&Effect::Damage(missed.clone()), Ctx { part: Some(PartId(0)), ..context(&battle) }, 1);
    assert!(present(&battle, 0), "a miss marks the attacker");
    assert!(!present(&battle, 1), "a miss never marks the target");
    missed.accuracy = 100000; missed.on_hit = vec![Effect::ApplyStatus { status: StatusId(0), ticks: 10, stacks: 1, who: Who::Target, scope: StatusScope::Body }];
    let mut battle = Battle::new(&pack, &setup, Recorder::Log);
    battle.apply_effect(&Effect::Damage(missed), Ctx { part: Some(PartId(0)), ..context(&battle) }, 1);
    assert!(!present(&battle, 0), "a hit never runs the miss follow-up");
    assert!(battle.st.actors[1].statuses.iter().any(|status| status.status == StatusId(0)));
}

#[test]
fn shield_breaking_requires_actual_guard_contact_and_never_invents_a_body_hit() {    let (mut pack,setup,damage)=contact_fixture();pack.stats.push(StatDef {base:100,min:100,max:100,..Default::default()});pack.stat_order.push(StatId(1));pack.core.guard=Some(StatId(1));
    pack.families.push(FamilyDef::default());pack.equipment.push(EquipmentDef {name:"held-shield".into(),slot:EquipSlot(0),kind:EquipKind::Weapon(WeaponDef {family:FamilyId(0),block:1000,hands:0,channel:ChannelId(0),..Default::default()}),integrity:100,natural:false,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),mirrors:None});
    pack.statuses.push(StatusDef {name:"held-block".into(),duration:100,defend:Some(Defend {kind:GuardKind::Block,bonus:0,stamina:0,poise:0}),..Default::default()});
    for shield in [false,true] {
        let mut setup=setup.clone();setup.combatants[1].start_statuses.push((StatusId(3),100));if shield {setup.combatants[1].equipment.push(Equipped {visor_open:false,part:Some(PartId(0)),slot:EquipSlot(0),equipment:EquipmentId(1),integrity:100,quality:1000,provenance:1});}
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.apply_effect(&Effect::Damage(damage.clone()),Ctx {part:Some(PartId(1)),..context(&battle)},1);let impact=&battle.st.impacts[0];
        assert_eq!(impact.guarded,shield);assert_eq!(battle.log().events.iter().any(|event|matches!(event.kind,crate::record::EventKind::ArmorDamaged {equipment:EquipmentId(1),broken:true,..})),shield);
        assert_eq!(battle.st.actors[1].statuses.iter().any(|status|status.status==StatusId(2)),shield);
        if shield {assert_eq!((impact.part,impact.structural,impact.vitality),(None,0,0));assert!(!battle.st.actors[1].statuses.iter().any(|status|status.status==StatusId(0)||status.status==StatusId(1)));}else {assert_eq!(impact.part,Some(PartId(1)));assert_eq!(impact.structural,100);}
    }
}

#[test]
fn interception_redirects_local_wounds_and_control_to_the_actual_contact() {
    let (mut pack,mut setup,mut damage)=contact_fixture();let mut body=pack.bodies[0].clone();body.parts.truncate(1);pack.bodies.push(body);let mut protector=setup.combatants[1].clone();protector.id=ActorId(2);protector.body=BodyPlanId(1);setup.combatants.push(protector);
    pack.wounds.push(WoundDef {name:"contact-wound".into(),part_tags:vec![TagId(0)],severity:1,..Default::default()});damage.on_contact.push(Effect::Wound {wound:WoundId(0),part:TagId(0)});
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);battle.st.actors[2].protecting=Some((1,100));battle.st.actors[2].covering=true;
    battle.apply_effect(&Effect::Damage(damage),Ctx {part:Some(PartId(1)),..context(&battle)},1);let impact=&battle.st.impacts[0];assert_eq!((impact.intended,impact.intended_part,impact.target,impact.part),(ActorId(1),Some(PartId(1)),ActorId(2),Some(PartId(0))));
    assert!(battle.st.actors[1].statuses.is_empty());assert!(battle.st.actors[1].wounds.is_empty());assert_eq!(battle.st.actors[2].wounds[0].part,PartId(0));assert_eq!(battle.st.actors[2].wounds[0].by,Some(0));
    assert!(battle.st.actors[2].statuses.iter().any(|status|status.status==StatusId(0)&&status.scope==crate::state::ControlScope::Part(PartId(0))));assert!(!battle.st.actors[2].statuses.iter().any(|status|status.status==StatusId(1)));
    let wound=battle.log().events.iter().find(|event|matches!(event.kind,crate::record::EventKind::WoundCreated {target:ActorId(2),part:PartId(0),..})).unwrap();assert_eq!(wound.cause,Some(impact.cause));
}

#[test]
fn every_eligible_armor_layer_absorbs_and_wears_after_the_fourth_layer() {
    let mut pack=pack();let EquipKind::Armor(armor)=&mut pack.equipment[0].kind else {panic!("armor")};armor.protection[0].1=10;pack.channels[0].ablation=1000;
    let mut setup=setup();setup.limits.max_events=1000;setup.combatants[1].equipment=(0..8).map(|raw|Equipped {visor_open:false,part:Some(PartId(0)),slot:EquipSlot(0),equipment:EquipmentId(0),integrity:100,quality:1000,provenance:raw}).collect();
    let mut battle=Battle::new(&pack,&setup,Recorder::Full);let damage=DamageSpec {power:Power::Fixed(100),scale:1000,accuracy:1000,channel:Some(ChannelId(0)),penetration:0,unavoidable:false,guard_damage:0,local_tissues:Vec::new(),local_tags:Vec::new(),on_hit:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new()};battle.apply_effect(&Effect::Damage(damage),Ctx {part:Some(PartId(0)),..context(&battle)},1);
    assert_eq!((battle.st.impacts[0].penetration,battle.st.impacts[0].vitality),(20,20));assert!(battle.st.actors[1].gear.iter().all(|gear|gear.integrity==90));assert_eq!(battle.log().events.iter().filter(|event|matches!(event.kind,crate::record::EventKind::ArmorDamaged {amount:10,..})).count(),8);
}

#[test]
fn eligible_wounds_use_the_full_u8_definition_domain() {
    let mut pack=pack();pack.wounds=(0..=u8::MAX).map(|raw|WoundDef {name:format!("eligible-wound-{raw}"),weight:1,depth_min:0,depth_max:1000,severity:1,part_tags:vec![TagId(0)],..Default::default()}).collect();let mut late=false;
    for seed in 1..=32 {
        let mut setup=setup();setup.seed=seed;let mut battle=Battle::new(&pack,&setup,Recorder::Log);let ctx=context(&battle);battle.wound(1,Some(0),100,0,ChannelId(0),crate::record::Degree::Hit,Some(0),ctx.cause,ctx,100);
        let selected=battle.st.actors[1].wounds[0].wound;late|=selected.0>=200;
        assert!(battle.log().events.iter().any(|event|matches!(event.kind,crate::record::EventKind::WoundCreated {target:ActorId(1),part:PartId(0),kind,..} if kind==selected)));
        let restored=Battle::restore(&pack,&battle.snapshot());assert_eq!(restored.st.actors[1].wounds,battle.st.actors[1].wounds);
    }
    assert!(late,"eligible definitions beyond a small candidate buffer remain selectable");
}

#[test]
fn attack_trace_uses_the_physical_sources_accuracy_and_its_actual_contributors() {
    let mut pack=pack();pack.core.accuracy=Some(StatId(0));
    pack.statuses.push(StatusDef {name:"impaired-source".into(),duration:100,modifiers:vec![Modifier {stat:StatId(0),kind:ModKind::Flat,amount:-500,category:0,per_stack:false}],..Default::default()});
    let mut battle=Battle::new(&pack,&setup(),Recorder::Full);battle.apply_status(0,crate::statuses::Applying {scope:crate::state::ControlScope::Part(PartId(0)),..crate::statuses::Applying::new(StatusId(0),Some(1))},battle.st.root);
    let spec=DamageSpec {power:Power::Fixed(100),scale:1000,accuracy:1000,channel:Some(ChannelId(0)),penetration:0,unavoidable:false,guard_damage:0,local_tags:Vec::new(),local_tissues:Vec::new(),on_hit:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new()};
    battle.strike(&spec,Ctx {source_part:Some(PartId(0)),..context(&battle)},1);
    assert_eq!(battle.st.actors[0].stats[0],1000,"body aggregate remains unchanged");
    let detail=battle.st.trace.records.iter().find_map(|record|match &record.detail {crate::record::Detail::Stat {actor:ActorId(0),stat:StatId(0),value,parts}=>Some((*value,parts)),_=>None}).expect("full trace describes attack accuracy");
    assert_eq!(detail.0,500);assert!(detail.1.contains(&crate::record::StatPart::Status(StatusId(0),-500)));
    let frozen=crate::state::FrozenOffense {gear:None,worth:1000,power:1000,accuracy:500,tuned_power:0,tuned_accuracy:0,damage_scale:1000,quality:1000,reach:0,height:0,band:0};
    battle.st.actors[0].statuses.clear();battle.st.actors[0].mods_dirty=true;battle.refresh(0);
    battle.strike(&spec,Ctx {source_part:Some(PartId(0)),offense:Some(frozen),..context(&battle)},1);
    let detail=battle.st.trace.records.iter().rev().find_map(|record|match &record.detail {crate::record::Detail::Stat {actor:ActorId(0),stat:StatId(0),value,parts}=>Some((*value,parts)),_=>None}).unwrap();
    assert_eq!(detail.0,500,"a released payload retains its measured accuracy");assert!(detail.1.is_empty(),"current modifiers cannot explain a previous release snapshot");
}

#[cfg(test)]
mod literal_acceptance {
    use super::*;
    use crate::{ActionIntent,TargetSpec,Step};
    use crate::record::{Condition,Degree,EventKind};

    fn intent(legal:crate::LegalIntent)->ActionIntent {
        ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:legal.target.map_or(TargetSpec::SelfOnly,|actor|TargetSpec::Actors(vec![actor])),aim:None,stance:None}
    }
    fn wait(battle:&mut Battle<'_>,request:crate::ChoiceRequest) {
        let legal=request.view.legal.iter().find(|legal|legal.ability==AbilityId(0)).expect("every live clock can wait");
        battle.submit(request.actor,intent(legal)).unwrap();
    }
    fn finish(battle:&mut Battle<'_>)->Outcome {
        loop {match battle.advance() {Step::Need(request)=>wait(battle,request),Step::Done(outcome)=>return *outcome}}
    }
    fn contact(power:i32,channel:ChannelId)->DamageSpec {
        DamageSpec {power:Power::Fixed(power),scale:1000,accuracy:1000,channel:Some(channel),penetration:0,unavoidable:false,guard_damage:0,local_tissues:Vec::new(),local_tags:Vec::new(),on_hit:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new()}
    }

    #[test]
    fn part_63_on_clock_255_is_offered_submitted_restored_and_delivers_contact() {
        let (mut pack,mut setup)=super::completion::weapons(Delivery::Contact);
        pack.abilities[0].active=1;pack.abilities[1].costs.clear();pack.abilities[1].effects=vec![Effect::Damage(contact(100,ChannelId(0)))];
        pack.rules.crit_margin=i32::MAX;setup.limits.max_events=100_000;setup.limits.max_ticks=3;
        let prototype=pack.bodies[0].parts[0].clone();
        pack.bodies[0].parts=(0..64).map(|part|PartDef {source:if part==63 {Some(255)}else if part==0 {Some(0)}else {None},..prototype.clone()}).collect();
        pack.species[0].sources=(0..256).map(|clock|format!("source-{clock}")).collect();
        let mut piece=setup.combatants[0].equipment[0];piece.part=Some(PartId(63));piece.quality=1000;setup.combatants[0].equipment=vec![piece];
        let mut battle=Battle::new(&pack,&setup,Recorder::Full);
        assert_eq!(battle.st.actors[0].parts.len(),64);assert_eq!(battle.st.actors[0].clocks.len(),256);
        let mut earlier=0;
        let (actor,selected)=loop {
            let Step::Need(request)=battle.advance() else {panic!("the last clock must receive its ordinary decision")};
            if request.actor==ActorId(0)&&request.view.me.clock==255 {
                let selected=request.view.legal.iter().find(|legal|legal.ability==AbilityId(1)&&legal.target==Some(ActorId(1))).expect("last physical source offers its strike");
                assert_eq!((selected.source.clock,selected.source.part),(255,Some(PartId(63))));break (request.actor,selected);
            }
            assert!(!request.view.legal.iter().any(|legal|legal.ability==AbilityId(1)),"a bound strike cannot leak onto an earlier clock");
            earlier+=1;wait(&mut battle,request);
        };
        assert_eq!(earlier,255);
        let mut strike=intent(selected);strike.targets=TargetSpec::Part {actor:ActorId(1),part:PartId(0)};
        battle.submit(actor,strike).unwrap();let mut restored=Battle::restore(&pack,&battle.snapshot());
        let original=finish(&mut battle);let resumed=finish(&mut restored);
        assert_eq!(original.state_digest,resumed.state_digest);assert_eq!(original.log_digest,resumed.log_digest);assert_eq!(original.impacts,resumed.impacts);
        assert_eq!(resumed.impacts.len(),1);let impact=&resumed.impacts[0];
        assert_eq!((impact.attacker,impact.source,impact.target,impact.part),(ActorId(0),Some(PartId(63)),ActorId(1),Some(PartId(0))));
        assert_eq!((impact.degree,impact.structural,impact.vitality),(Degree::Hit,100,100));
        let resolved=resumed.log.events.iter().find(|event|matches!(event.kind,EventKind::ActionResolved {actor:ActorId(0),ability:AbilityId(1),source} if source==selected.source)).expect("the exact last source resolves");
        let attack=&resumed.log.events[impact.cause.index()];assert_eq!(attack.cause,Some(resolved.id));
        assert_eq!(restored.st.actors[0].parts[63].condition,Condition::Sound);
    }

    #[test]
    fn height_zero_and_one_profiles_contact_standing_prone_and_low_bodies() {
        for (name,prone,low,allowed_height) in [("standing-human",false,false,1u8),("prone-human-torso",true,false,0u8),("low-creature-head",false,true,0u8)] {
            let (mut pack,mut setup)=super::completion::weapons(Delivery::Contact);
            pack.rules.crit_margin=i32::MAX;pack.abilities[0].active=1;setup.limits.max_ticks=3;
            pack.tags.extend(["torso".into(),"head".into(),"leg".into()]);
            let prototype=pack.bodies[0].parts[0].clone();
            pack.bodies[0].parts=vec![PartDef {height:1,tags:vec![TagId(1)],..prototype.clone()},PartDef {height:2,tags:vec![TagId(2)],..prototype.clone()},PartDef {height:0,tags:vec![TagId(3)],..prototype.clone()}];
            if low {
                let mut body=pack.bodies[0].clone();body.parts=vec![PartDef {height:0,tags:vec![TagId(2)],..prototype}];pack.bodies.push(body);
                let mut species=pack.species[0].clone();species.body=BodyPlanId(1);pack.species.push(species);
                setup.combatants[1].body=BodyPlanId(1);setup.combatants[1].species=SpeciesId(1);
            }
            if prone {pack.statuses.push(StatusDef {name:"prone".into(),helpless:true,duration:100,..Default::default()});setup.combatants[1].start_statuses.push((StatusId(0),100));}
            let restricted=if low {TagId(2)}else{TagId(1)};
            pack.abilities[1].height=Some(0);pack.abilities[1].restricted=Some(restricted);pack.abilities[1].costs.clear();pack.abilities[1].effects=vec![Effect::Damage(contact(100,ChannelId(0)))];
            let mut middle=pack.abilities[1].clone();middle.name="middle-profile".into();middle.height=Some(1);pack.abilities.push(middle);pack.families[0].abilities.push(AbilityId(2));
            setup.combatants[0].equipment.truncate(1);setup.combatants[0].equipment[0].quality=1000;
            let mut battle=Battle::new(&pack,&setup,Recorder::Full);let Step::Need(request)=battle.advance() else {panic!("{name}: attacker must decide")};
            assert_eq!(request.actor,ActorId(0));let allowed=AbilityId(1+u16::from(allowed_height));let forbidden=AbilityId(2-u16::from(allowed_height));
            assert!(!request.view.legal.iter().any(|legal|legal.ability==forbidden&&legal.target==Some(ActorId(1))),"{name}: wrong height cannot be offered");
            let index=battle.st.actors[0].abilities.iter().position(|known|known.ability==forbidden).unwrap();
            let bad=ActionIntent {instance:AbilityInstanceId(index as u32),generation:battle.st.actors[0].abilities[index].generation,ability:forbidden,targets:TargetSpec::Part {actor:ActorId(1),part:PartId(0)},aim:None,stance:None};
            let before=battle.snapshot();assert!(battle.submit(request.actor,bad).is_err(),"{name}");assert_eq!(battle.snapshot(),before,"{name}: invalid profile cannot spend or advance");
            let selected=request.view.legal.iter().find(|legal|legal.ability==allowed&&legal.target==Some(ActorId(1))).expect("matching height is offered");
            let mut strike=intent(selected);strike.targets=TargetSpec::Part {actor:ActorId(1),part:PartId(0)};battle.submit(request.actor,strike).unwrap();let outcome=finish(&mut battle);
            assert_eq!(outcome.impacts.len(),1,"{name}");let impact=&outcome.impacts[0];
            assert_eq!((impact.ability,impact.target,impact.part,impact.degree),(Some(allowed),ActorId(1),Some(PartId(0)),Degree::Hit),"{name}");
            assert_eq!((impact.structural,impact.vitality),(100,100),"{name}: legal height must deliver real contact");
            assert_eq!(outcome.carryover[1].vitality,900,"{name}");
            assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionResolved {actor:ActorId(0),ability,source} if ability==allowed&&source==selected.source)),"{name}");
        }
    }

    #[test]
    fn fresh_cutting_depth_distinguishes_ruin_from_severance_after_blunt_weakening() {
        for (cut,severed) in [(100,false),(400,true)] {
            let mut pack=pack();let mut setup=setup();pack.rules.opening_ticks=0;pack.rules.crit_margin=i32::MAX;pack.abilities[0].active=1;setup.limits.max_events=5000;setup.limits.max_ticks=10;
            pack.tags.extend(["attachment".into(),"vital".into()]);pack.core.tag_vital=Some(TagId(2));pack.bodies[0].engage=2;
            pack.bodies[0].parts=vec![PartDef {integrity:1000,vital_share:0,severable:true,source:Some(0),tags:vec![TagId(1)],weight:1,..Default::default()},PartDef {integrity:1000,vital_share:0,parent:Some(PartId(0)),tags:vec![TagId(2)],weight:1,..Default::default()}];
            pack.channels[0].name="blunt".into();pack.channels.push(ChannelDef {name:"slash".into(),sever_at:1000,..Default::default()});
            for (name,power,channel) in [("blunt-weakening",900,ChannelId(0)),("fresh-cut",cut,ChannelId(1))] {
                pack.abilities.push(AbilityDef {name:name.into(),target:TargetKind::Enemy,aimable:true,restricted:Some(TagId(1)),startup:1,recovery:100,effects:vec![Effect::Damage(contact(power,channel))],..Default::default()});
            }
            // The core keeps the target fighting after its attachment source is
            // crippled, so the fresh cut can test destruction versus severance.
            let mut target_body=pack.bodies[0].clone();target_body.parts[1].source=Some(1);pack.bodies.push(target_body);
            let mut target_species=pack.species[0].clone();target_species.body=BodyPlanId(1);target_species.sources=vec!["attachment".into(),"core".into()];pack.species.push(target_species);
            let mut target=setup.combatants[1].clone();target.id=ActorId(2);target.body=BodyPlanId(1);target.species=SpeciesId(1);target.equipment.clear();setup.combatants[1].side=SideId(0);setup.combatants.push(target);
            for (index,actor) in setup.combatants.iter_mut().enumerate() {actor.equipment.clear();actor.damage_origin=Some(DamageOriginId(index as u32));actor.origins=vec![(DamageOriginId(index as u32),Some(actor.id))];}
            setup.combatants[0].build.abilities=vec![AbilityId(1)];setup.combatants[1].build.abilities=vec![AbilityId(2)];
            let mut battle=Battle::new(&pack,&setup,Recorder::Full);let mut committed=[false;2];let mut selected=[None;2];
            let outcome=loop {
                match battle.advance() {
                    Step::Done(outcome)=>break *outcome,
                    Step::Need(request)=>{
                        let actor=request.actor.index();
                        if actor<2&&!committed[actor]&&(actor==0||request.view.now>=2) {
                            if actor==1 {assert_eq!(battle.st.actors[2].parts[0].damage,900);assert_eq!(battle.st.actors[2].parts[0].condition,Condition::Crippled);assert_eq!(battle.st.actors[2].parts[1].condition,Condition::Sound);assert_eq!(battle.st.actors[2].life,LifeState::Active);}
                            let choice=request.view.legal.iter().find(|legal|legal.ability==AbilityId(actor as u16+1)&&legal.target==Some(ActorId(2))).unwrap_or_else(||panic!("the weakened attachment must be targetable: actor={actor}, tick={}, offers={:?}, enemies={:?}, target_engaged={:?}, actor_engaged={:?}, capacity={}",request.view.now,request.view.legal.iter().collect::<Vec<_>>(),request.view.enemies,battle.st.actors[2].engaged,battle.st.actors[actor].engaged,pack.bodies[0].engage));
                            selected[actor]=Some(choice.source);let mut strike=intent(choice);strike.targets=TargetSpec::Part {actor:ActorId(2),part:PartId(0)};battle.submit(request.actor,strike).unwrap();committed[actor]=true;
                        } else {wait(&mut battle,request);}
                    }
                }
            };
            assert_eq!(committed,[true,true]);assert_eq!(outcome.impacts.len(),2);
            for (index,force) in [900,cut].into_iter().enumerate() {let impact=&outcome.impacts[index];assert_eq!((impact.attacker,impact.source,impact.part,impact.degree,impact.structural,impact.vitality),(ActorId(index as u16),Some(PartId(0)),Some(PartId(0)),Degree::Hit,force,0));let attack=&outcome.log.events[impact.cause.index()];let resolved=&outcome.log.events[attack.cause.expect("contact belongs to a resolved action").index()];assert!(matches!(resolved.kind,EventKind::ActionResolved {actor,source,..} if actor==ActorId(index as u16)&&Some(source)==selected[index]));}
            let damage=outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::DamageApplied {target:ActorId(2),by:Some(ActorId(1)),part:Some(PartId(0)),channel:ChannelId(1),amount,..} if amount==cut)).unwrap();
            assert_eq!(damage.cause,Some(outcome.impacts[1].cause));
            let change=outcome.log.events.iter().find(|event|matches!(event.kind,EventKind::PartConditionChanged {actor:ActorId(2),part:PartId(0),from:Condition::Crippled,to:Condition::Gone})).unwrap();assert_eq!(change.cause,Some(damage.id));
            let terminal=outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::PartSevered {actor:ActorId(2),part:PartId(0),..}|EventKind::PartDestroyed {actor:ActorId(2),part:PartId(0),..})).collect::<Vec<_>>();assert_eq!(terminal.len(),1);assert_eq!(terminal[0].cause,Some(change.id));
            assert_eq!(matches!(terminal[0].kind,EventKind::PartSevered {by:Some(ActorId(1)),..}),severed);
            if !severed {assert!(matches!(terminal[0].kind,EventKind::PartDestroyed {by:Some(ActorId(1)),..}));}
            assert_eq!(outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::PartConditionChanged {actor:ActorId(2),part:PartId(1),to:Condition::Gone,..})&&event.cause==Some(change.id)).count(),1);
            assert!(battle.st.actors[2].parts.iter().all(|part|part.condition==Condition::Gone&&part.detached==severed));
            assert_eq!(battle.st.actors[2].parts[0].origin,Some(DamageOriginId(1)));assert_eq!(battle.st.actors[2].parts[0].cause,Some(damage.id));assert_eq!(battle.st.actors[2].life,LifeState::Dead);
            assert_eq!(outcome.deaths.len(),1);assert_eq!((outcome.deaths[0].target,outcome.deaths[0].by,outcome.deaths[0].origin),(ActorId(2),Some(ActorId(1)),Some(DamageOriginId(1))));
            let deaths=outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::Died {actor:ActorId(2),by:Some(ActorId(1))})).collect::<Vec<_>>();assert_eq!(deaths.len(),1);assert_eq!(deaths[0].id,outcome.deaths[0].cause);assert_eq!(deaths[0].cause,Some(damage.id));
        }
    }
}

// A ground state set on a band no zone covers makes a one-band zone. The next free
// identity is one past the largest; with the largest at 255 that is not an identity.
#[test]
fn a_ground_state_on_an_uncovered_band_takes_a_free_zone_identity_when_the_next_overflows() {
    let mut pack=pack();pack.zone_tags.push(ZoneTagDef::default());
    let mut setup=setup();
    setup.arena=Arena {bands:2,zones:vec![ZoneDef {id:ZoneId(255),from:0,to:0,features:Vec::new(),states:Vec::new()}]};
    assert!(setup.validate(&pack).is_ok(),"the arena is a legitimate input");
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Log);
    battle.apply_boundary(0,crate::engine::BoundaryEvent::Ground {state:0,present:true}).unwrap();
    let ids:Vec<_>=battle.state().zones.iter().map(|zone|zone.def.id).collect();
    assert_eq!(ids,[ZoneId(255),ZoneId(0)]);
}

#[test]
fn a_ground_state_fails_loudly_when_every_zone_identity_is_used_elsewhere() {
    let mut pack=pack();pack.zone_tags.push(ZoneTagDef::default());
    let mut setup=setup();
    setup.arena=Arena {bands:2,zones:(0..=u8::MAX).map(|raw|ZoneDef {id:ZoneId(raw),from:0,to:0,features:Vec::new(),states:Vec::new()}).collect()};
    assert!(setup.validate(&pack).is_ok(),"the arena is a legitimate input");
    let mut battle=Battle::new(&pack,&setup,crate::Recorder::Log);
    let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        battle.apply_boundary(0,crate::engine::BoundaryEvent::Ground {state:0,present:true}).unwrap();
    })).expect_err("the uncovered band must not silently lose its requested ground state");
    let message=panic.downcast_ref::<String>().map(String::as_str)
        .or_else(||panic.downcast_ref::<&str>().copied());
    assert_eq!(message,Some("zone identity exhausted while creating an uncovered ground zone"));
}

// `Battle::new` trusts its setup: where `try_new` returns the refusal, `new` stops at an
// assertion. Every world fight is built with `new`, from setups the bridge writes.
#[test]
fn new_stops_at_an_assertion_on_a_setup_try_new_refuses() {
    let pack=pack();let mut setup=setup();setup.combatants[1].id=ActorId(0);
    assert!(Battle::try_new(&pack,&setup,crate::Recorder::Log).is_err());
    let built=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{Battle::new(&pack,&setup,crate::Recorder::Log);}));
    assert!(built.is_err());
}
