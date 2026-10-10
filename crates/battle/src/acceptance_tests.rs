use super::{Battle,privacy_tests};
use crate::{ids::*,pack::*,setup::*,record::{Condition,EventKind},state::ControlScope,statuses::Applying};

fn anatomy()->(BattlePack,Setup) {
    let (mut pack,mut setup)=privacy_tests::fixture(false);
    setup.combatants.truncate(2);
    pack.tags=vec!["head".into(),"eye".into(),"vital".into(),"heads".into()];
    pack.core.tag_vital=Some(TagId(2));
    pack.rules.tempo_tide_bound=1000;pack.rules.tempo_tide_surging=500;
    pack.species[0].decisive=true;
    // Children precede their parents so removal must follow ancestry, not row order.
    pack.bodies[0].parts=vec![
        PartDef {name:"left-eye".into(),parent:Some(PartId(2)),tags:vec![TagId(1)],integrity:1000,capacities:vec![(CapacityId(0),500)],..Default::default()},
        PartDef {name:"right-eye".into(),parent:Some(PartId(3)),tags:vec![TagId(1)],integrity:1000,capacities:vec![(CapacityId(0),500)],..Default::default()},
        PartDef {name:"left-head".into(),parent:Some(PartId(4)),tags:vec![TagId(0)],survival:Some(TagId(3)),integrity:1000,severable:true,..Default::default()},
        PartDef {name:"right-head".into(),parent:Some(PartId(4)),tags:vec![TagId(0)],survival:Some(TagId(3)),integrity:1000,severable:true,..Default::default()},
        PartDef {name:"core".into(),tags:vec![TagId(2)],weight:1,integrity:1000,vital_share:1000,capacities:vec![(CapacityId(1),1000)],..Default::default()},
    ];
    (pack,setup)
}

#[test]
fn temporary_eye_impairment_expires_locally_and_never_restores_a_destroyed_eye() {
    let (pack,setup)=anatomy();let mut battle=Battle::new(&pack,&setup,Recorder::Full);
    let root=battle.st.root;
    let local=Applying {scope:ControlScope::Part(PartId(0)),ticks:5,..Applying::new(StatusId(0),Some(1))};
    assert!(battle.apply_status(0,local,root));
    assert_eq!(battle.st.actors[0].capacities[0],500);
    assert_eq!(battle.st.actors[0].anatomy.unwrap().3,1);
    let uid=battle.st.actors[0].statuses[0].uid;
    let mut restored=Battle::try_restore(&pack,&battle.snapshot()).unwrap();
    for current in [&mut battle,&mut restored] {current.st.now=5;current.expire(0,uid);assert_eq!(current.st.actors[0].capacities[0],1000);assert_eq!(current.st.actors[0].anatomy.unwrap().3,2);}
    assert_eq!(battle.snapshot(),restored.snapshot());
    assert!(battle.apply_status(0,local,root));
    let uid=battle.st.actors[0].statuses[0].uid;
    battle.set_condition(0,0,Condition::Gone,Some(1),root,0);
    assert_eq!(battle.st.actors[0].capacities[0],500);
    battle.st.now=10;battle.expire(0,uid);
    assert_eq!(battle.st.actors[0].parts[0].condition,Condition::Gone);
    assert_eq!(battle.st.actors[0].capacities[0],500);
    assert_eq!(battle.st.actors[0].anatomy.unwrap().2,1);
    assert_eq!(battle.st.actors[0].anatomy.unwrap().3,1);
    assert!(battle.log().events.iter().any(|event|matches!(event.kind,EventKind::StatusExpired {actor:ActorId(0),scope:ControlScope::Part(PartId(0)),..})));
}

#[test]
fn redundant_heads_destroy_and_sever_differ_but_final_loss_dies_once() {
    for detached in [false,true] {
        let (pack,setup)=anatomy();let mut battle=Battle::new(&pack,&setup,Recorder::Log);let root=battle.st.root;
        for head in [2usize,3] {
            battle.st.actors[0].parts[head].detached=detached;
            battle.set_condition(0,head,Condition::Gone,Some(1),root,0);battle.settle(root);
            assert_eq!(battle.st.actors[0].parts[head-2].condition,Condition::Gone);
            assert_eq!(battle.st.actors[0].parts[head-2].detached,detached);
            assert_eq!(battle.st.actors[0].life,if head==2 {LifeState::Active}else {LifeState::Dead});
        }
        let count=|severed|battle.log().events.iter().filter(|event|match event.kind {EventKind::PartSevered {actor:ActorId(0),..}=>severed,EventKind::PartDestroyed {actor:ActorId(0),..}=>!severed,_=>false}).count();
        assert_eq!(count(true),if detached {2}else {0});assert_eq!(count(false),if detached {0}else {2});
        assert_eq!(battle.st.deaths.len(),1);
        let tide=battle.st.tempo.tide;let deaths=battle.st.deaths.clone();
        let mut restored=Battle::try_restore(&pack,&battle.snapshot()).unwrap();
        restored.set_condition(0,4,Condition::Gone,Some(1),root,0);restored.settle(root);restored.settle(root);
        assert_eq!(restored.st.deaths,deaths);assert_eq!(restored.st.tempo.tide,tide);
        assert_eq!(restored.log().events.iter().filter(|event|matches!(event.kind,EventKind::Died {actor:ActorId(0),..})).count(),1);
        assert_eq!(restored.log().events.iter().filter(|event|matches!(event.kind,EventKind::BossDefeated {actor:ActorId(0),..})).count(),1);
    }
}

#[test]
fn construct_heads_are_optional_but_its_body_core_is_required() {
    let (mut pack,setup)=anatomy();
    for part in &mut pack.bodies[0].parts {part.survival=None;}
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);let root=battle.st.root;
    for head in [2,3] {battle.set_condition(0,head,Condition::Gone,Some(1),root,0);battle.settle(root);assert_eq!(battle.st.actors[0].life,LifeState::Active);}
    assert_eq!(battle.st.actors[0].capacities[0],0);
    battle.set_condition(0,4,Condition::Gone,Some(1),root,0);battle.settle(root);
    assert_eq!(battle.st.actors[0].life,LifeState::Dead);
    assert_eq!(battle.log().events.iter().filter(|event|matches!(event.kind,EventKind::Died {actor:ActorId(0),..})).count(),1);
}

fn equipped(slot:u8,equipment:u16,part:u8)->Equipped {
    Equipped {slot:EquipSlot(slot),equipment:EquipmentId(equipment),part:Some(PartId(part)),visor_open:false,integrity:100,quality:1000,provenance:u32::from(equipment)+1}
}

fn hands_and_jaw()->(BattlePack,Setup) {
    let (mut pack,mut setup)=anatomy();
    pack.capacities.push("grip".into());pack.core.grip=Some(CapacityId(2));pack.bodies[0].capacity_full.push(2000);
    pack.slots=vec!["main-hand".into(),"off-hand".into(),"belt".into(),"jaw".into()];
    pack.bodies[0].parts[4].slots.push(EquipSlot(2));
    for (name,slot) in [("right-hand",0),("left-hand",1)] {pack.bodies[0].parts.push(PartDef {name:name.into(),parent:Some(PartId(4)),integrity:1000,capacities:vec![(CapacityId(2),1000)],slots:vec![EquipSlot(slot)],..Default::default()});}
    pack.bodies[0].parts.push(PartDef {name:"jaw".into(),parent:Some(PartId(2)),integrity:1000,slots:vec![EquipSlot(3)],..Default::default()});
    pack.families=vec![FamilyDef {name:"blade".into(),abilities:vec![AbilityId(2)]},FamilyDef {name:"teeth".into(),abilities:vec![AbilityId(3)]}];
    pack.abilities[1].name="ram".into();
    for name in ["slash","bite"] {pack.abilities.push(AbilityDef {name:name.into(),target:TargetKind::Enemy,startup:5,recovery:10,intents:vec![IntentKind::Damage],..Default::default()});}
    let weapon=|name:&str,slot,hands,family,natural|EquipmentDef {name:name.into(),slot:EquipSlot(slot),kind:EquipKind::Weapon(WeaponDef {hands,family:FamilyId(family),power:100,..Default::default()}),integrity:100,natural,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),mirrors:None};
    pack.equipment=vec![weapon("blade",0,1,0,false),weapon("great-blade",2,2,0,false),EquipmentDef {name:"shield".into(),slot:EquipSlot(1),kind:EquipKind::Armor(ArmorDef::default()),integrity:100,natural:false,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),mirrors:None},weapon("teeth",3,0,1,true)];
    setup.combatants[0].equipment=vec![equipped(0,0,5),equipped(2,1,4)];
    (pack,setup)
}

fn own_view(battle:&Battle<'_>)->crate::CombatView {
    let mut view=crate::CombatView::default();battle.build_view(0,0,&mut view,&mut Vec::new());view
}

#[test]
fn occupied_offhand_blocks_a_two_hand_draw_without_moving_any_equipment() {
    let (pack,mut setup)=hands_and_jaw();setup.combatants[0].equipment.push(equipped(1,2,6));
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);let before=battle.st.actors[0].gear.clone();
    assert_eq!(battle.st.actors[0].gear[2].grips.count_ones(),1);
    assert!(!battle.draw_equipment(0,EquipmentId(1),battle.st.root));assert_eq!(battle.st.actors[0].gear,before);
    assert!(!battle.log().events.iter().any(|event|matches!(event.kind,EventKind::WeaponDrawn {..})));
    let view=own_view(&battle);assert!(view.legal.iter().any(|legal|legal.ability==AbilityId(2)&&legal.source.part==Some(PartId(5))));
}

#[test]
fn an_attached_disabled_jaw_cancels_its_bite_and_leaves_a_legal_body_fallback() {
    for condition in [Condition::Crippled,Condition::Gone] {
        let (pack,mut setup)=hands_and_jaw();setup.combatants[0].equipment=vec![equipped(3,3,7)];
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);
        let request=loop {match battle.advance() {crate::Step::Need(request) if request.actor==ActorId(0)=>break request,crate::Step::Need(request)=>{let wait=request.view.legal.iter().find(|legal|legal.ability==pack.core.wait).unwrap();battle.submit(request.actor,crate::ActionIntent {instance:wait.instance,generation:wait.generation,ability:wait.ability,targets:crate::TargetSpec::SelfOnly,aim:None,stance:None}).unwrap();},_=>panic!("fixture must offer a bite")}};
        let bite=request.view.legal.iter().find(|legal|legal.ability==AbilityId(3)&&legal.target==Some(ActorId(1))).unwrap();
        assert_eq!(bite.source.part,Some(PartId(7)));assert_eq!(bite.source.hands,0);
        battle.submit(request.actor,crate::ActionIntent {instance:bite.instance,generation:bite.generation,ability:bite.ability,targets:crate::TargetSpec::Actors(vec![ActorId(1)]),aim:None,stance:None}).unwrap();
        battle.set_condition(0,7,condition,Some(1),battle.st.root,0);battle.settle(battle.st.root);
        assert_eq!(battle.st.actors[0].life,LifeState::Active);
        assert!(battle.log().events.iter().any(|event|matches!(event.kind,EventKind::ActionInterrupted {source,..} if source.part==Some(PartId(7)))));
        let view=own_view(&battle);assert!(!view.legal.iter().any(|legal|legal.ability==AbilityId(3)));assert!(view.legal.iter().any(|legal|legal.ability==AbilityId(1)));
        assert!(battle.st.active_work.is_empty());
        if condition==Condition::Crippled {assert!(!battle.st.actors[0].parts[7].detached,"the disabled jaw remains attached");}
    }
}

#[test]
fn nerve_disarm_before_a_scheduled_draw_keeps_the_reserve_and_dropped_ground_position() {
    let (mut pack,mut setup)=hands_and_jaw();pack.core.stress=Some(GaugeId(1));pack.gauges.push(GaugeDef {max_base:1000,..Default::default()});pack.species[0].gauges.push(GaugeId(1));
    setup.combatants[0].nerve=Some(NerveSetup {armed:1,strain_share:1000,reprieve_ticks:0,reprieve_remaining:0,levels:vec![NerveLevel {level:1,threshold:5,rearm_below:0,hold_permille:0,entries:vec![NerveEntry {entry:0,mark:0,weight:1,held:false,effect:NerveEffect::Drop}]}]});
    setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),Effect::Draw {equipment:EquipmentId(1)})});
    let mut battle=Battle::new(&pack,&setup,Recorder::Log);let root=battle.st.root;
    battle.change_gauge(0,GaugeId(1),10,root,true);
    assert!(battle.st.actors[0].gear[0].lost);assert_eq!(battle.st.actors[0].gear[0].dropped_at,Some(0));
    assert!(!battle.st.actors[0].gear[1].lost);assert_eq!(battle.st.actors[0].gear[1].part,Some(PartId(4)));
    assert_eq!(battle.recoverable(0),Some((0,5)),"nerve-dropped blade remains at the actual ground band");
    let mut restored=Battle::try_restore(&pack,&battle.snapshot()).unwrap();
    for current in [&mut battle,&mut restored] {
        while current.now()<1 {match current.advance() {crate::Step::Need(request)=>{let wait=request.view.legal.iter().find(|legal|legal.ability==pack.core.wait).unwrap();current.submit(request.actor,crate::ActionIntent {instance:wait.instance,generation:wait.generation,ability:wait.ability,targets:crate::TargetSpec::SelfOnly,aim:None,stance:None}).unwrap();},_=>panic!("draw must occur before the fight ends")}}
        assert!(current.st.actors[0].gear[0].lost);assert_eq!(current.st.actors[0].gear[1].grips.count_ones(),2);
        assert!(current.log().events.iter().any(|event|matches!(event.kind,EventKind::WeaponDrawn {actor:ActorId(0),equipment:EquipmentId(1),..})));
        assert!(own_view(current).legal.iter().any(|legal|legal.ability==AbilityId(2)&&legal.source.hands==2));
    }
    assert_eq!(battle.snapshot(),restored.snapshot());
}
