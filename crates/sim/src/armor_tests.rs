use a2_base::{ArmorSlot, ids::*};
use a2_content::{ItemKind, ItemKindDef, ItemRarity};
use a2_protocol::{Act, Action, Turn};
use crate::{Controller, ItemOwner, World};

fn armor_world() -> World {
    let mut content=crate::tests::fixture();
    for &slot in ArmorSlot::ALL {
        let id=ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef {id,name:format!("{} armor",slot.name()),kind:ItemKind::Armor,rarity:ItemRarity::Common,armor_slot:Some(slot),attack:0,defense:10,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:0,sell_price:0,weapon_type:None});
    }
    let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
    for player in &mut world.players {player.controller=Controller::External(0);}
    world
}

fn equip(world:&mut World,item:ItemId) {
    world.players[0].activity=None;
    let report=world.apply(PlayerId(0),Turn {acts:vec![Act::Equip {item}],action:Action::Wait {minutes:1}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    assert_eq!(report.action_failure,None);
}

#[test]
fn armor_slots_coexist_and_replacing_one_keeps_every_other_piece() {
    let mut world=armor_world();
    let pieces:Vec<_>=ArmorSlot::ALL.iter().enumerate().map(|(index,&slot)| {
        let piece=world.create_item(ItemKindId(u16::try_from(index+2).unwrap()),PlayerId(0),crate::ledger::Source::Birth);
        equip(&mut world,piece);(slot,piece)
    }).collect();
    assert_eq!(world.players[0].armor.slots().collect::<Vec<_>>(),pieces);
    let helmet=world.create_item(ItemKindId(2),PlayerId(0),crate::ledger::Source::Birth);
    equip(&mut world,helmet);
    for &(slot,piece) in &pieces {assert_eq!(world.players[0].armor.get(slot),Some(if slot==ArmorSlot::Head {helmet}else{piece}));}
    assert!(world.players[0].unique_items.contains(&pieces[0].1));
    assert!(!world.players[0].armor.contains(pieces[0].1));
    world.validate_invariants().unwrap();
}

#[test]
fn armor_transfer_drop_and_destruction_clear_only_the_departing_slot() {
    let mut world=armor_world();
    let pieces:Vec<_>=ArmorSlot::ALL.iter().enumerate().map(|(index,&slot)| {
        let piece=world.create_item(ItemKindId(u16::try_from(index+2).unwrap()),PlayerId(0),crate::ledger::Source::Birth);
        equip(&mut world,piece);(slot,piece)
    }).collect();
    world.transfer_item(pieces[0].1,ItemOwner::Player(PlayerId(1)));
    world.transfer_item(pieces[2].1,ItemOwner::Location(LocationId(0)));
    world.destroy_item(pieces[4].1,crate::ledger::Loss::Destroyed);
    for &(slot,piece) in &pieces {assert_eq!(world.players[0].armor.get(slot),if matches!(slot,ArmorSlot::Head|ArmorSlot::Arms|ArmorSlot::Shield) {None}else{Some(piece)});}
    assert!(world.players[1].unique_items.contains(&pieces[0].1));
    assert_eq!(world.players[1].armor.get(ArmorSlot::Head),None);
    world.validate_invariants().unwrap();
}

#[test]
fn every_armor_slot_is_projected_identically_for_owned_and_borrowed_observations() {
    let mut world=armor_world();
    for index in 0..5 {
        let piece=world.create_item(ItemKindId(index+2),PlayerId(0),crate::ledger::Source::Birth);
        equip(&mut world,piece);
    }
    let owned=world.observe(PlayerId(0));
    let borrowed=world.observe_view_minding(PlayerId(0),world.players[0].mind.status());
    assert_eq!(borrowed.me.armor,owned.me.armor);
    assert_eq!(owned.me.armor.iter().count(),5);
    for &slot in ArmorSlot::ALL {assert_eq!(owned.me.armor.get(slot).unwrap().item,world.players[0].armor.get(slot).unwrap());}
}

fn battle_armor_world() -> World {
    static PACK:std::sync::OnceLock<a2_content::Content>=std::sync::OnceLock::new();
    let pack=PACK.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap());
    let mut content=crate::combat::tests::fixture_content(1);
    content.tuning.max_episode_minutes=360;
    for name in ["Windward Cap","Highland Jerkin","Taurus Mail Sleeves","Redstone Greaves","Mesa Guard"] {
        let mut definition=pack.items.iter().find(|item|item.name==name).unwrap().clone();
        definition.id=ItemKindId(u16::try_from(content.items.len()).unwrap());content.items.push(definition);
    }
    let mut world=crate::combat::tests::world_of(&content);
    world.players[0].controller=Controller::External(0);
    for raw in 4..9 {
        let item=world.create_item(ItemKindId(raw),PlayerId(0),crate::ledger::Source::Birth);
        equip(&mut world,item);
    }
    world
}

#[test]
fn all_five_armor_slots_enter_battle_and_arm_coverage_protects_both_hands() {
    let world=battle_armor_world();let me=PlayerId(0);
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    let entered=&setup.combatants[0];
    assert_eq!(entered.equipment.len(),6);
    for (slot,item) in world.players[0].armor.slots() {
        let piece=entered.equipment.iter().find(|piece|piece.provenance==item.0+1).unwrap();
        assert_eq!(world.battle.slots[piece.slot.index()],if slot==ArmorSlot::Shield {"off-hand"}else{slot.name()});
    }
    let arms=world.players[0].armor.arms.unwrap();
    let mut with_arms=setup.clone();
    with_arms.combatants[0].equipment.retain(|piece|piece.provenance==arms.0+1||piece.provenance==world.players[0].weapon.unwrap().0+1);
    let engine=a2_battle::Battle::new(&world.battle,&with_arms,a2_battle::Recorder::Off);
    let body=&world.battle.bodies[entered.body.index()];
    for part in ["left-hand","right-hand","left-arm","right-arm"] {
        let index=body.parts.iter().position(|defined|defined.name==part).unwrap();
        assert_ne!(engine.state().actors[0].covered&(1<<index),0,"{part} is protected by arm coverage");
    }
    let mut bare=with_arms.clone();bare.combatants[0].equipment.retain(|piece|piece.provenance!=arms.0+1);
    let engine=a2_battle::Battle::new(&world.battle,&bare,a2_battle::Recorder::Off);
    for part in ["left-hand","right-hand"] {
        let index=body.parts.iter().position(|defined|defined.name==part).unwrap();
        assert_eq!(engine.state().actors[0].covered&(1<<index),0);
    }
}

#[test]
fn battle_integrity_loss_wears_each_equipped_armor_piece_and_the_next_setup_keeps_it() {
    let mut world=battle_armor_world();let me=PlayerId(0);
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let pieces:Vec<_>=world.players[0].armor.iter().map(|&item| {
        let piece=setup.combatants[0].equipment.iter().find(|piece|piece.provenance==item.0+1).unwrap();
        let integrity=carry.integrity.iter_mut().find(|(slot,_)|*slot==piece.slot).unwrap();
        integrity.1=piece.integrity-20;
        let full=world.items[item.index()].durability;
        let spent=a2_base::fixed::ceil_div(20*i64::from(full)*i64::from(world.bridge().wear),i64::from(world.battle.equipment[piece.equipment.index()].integrity)*1000);
        assert!(spent>0);(item,full-u16::try_from(spent).unwrap())
    }).collect();
    world.wear_equipment(me,world.players[me.index()].body.location,&carry,&setup.combatants[0]);
    let next=world.combatant(me,a2_battle::ActorId(0),false,&[]);
    for (item,left) in pieces {
        assert_eq!(world.items[item.index()].durability,left);
        let piece=next.equipment.iter().find(|piece|piece.provenance==item.0+1).unwrap();
        assert_eq!(i64::from(piece.integrity),a2_base::fixed::ceil_div(i64::from(world.battle.equipment[piece.equipment.index()].integrity)*i64::from(left),i64::from(world.content.items[world.items[item.index()].kind.index()].durability)));
    }
    world.validate_invariants().unwrap();
}

#[test]
fn selling_spare_armor_preserves_equipped_armor_in_every_slot() {
    let mut world=armor_world();
    let mut worn=Vec::new();
    for raw in 2..7 {
        let item=world.create_item(ItemKindId(raw),PlayerId(0),crate::ledger::Source::Birth);
        equip(&mut world,item);worn.push(item);
    }
    let spare=world.create_item(ItemKindId(2),PlayerId(0),crate::ledger::Source::Birth);
    world.players[0].activity=None;
    let report=world.apply(PlayerId(0),Turn {acts:vec![Act::Sell {vendor:VendorId(0),item:ItemKindId(2),qty:1}],action:Action::Wait {minutes:1}});
    assert!(report.act_failures.is_empty());assert_eq!(report.action_failure,None);
    assert_eq!(world.items[spare.index()].owner,ItemOwner::Destroyed);
    assert_eq!(world.players[0].armor.iter().copied().collect::<Vec<_>>(),worn);
    for raw in 2..7 {
        world.players[0].activity=None;
        let report=world.apply(PlayerId(0),Turn {acts:vec![Act::Sell {vendor:VendorId(0),item:ItemKindId(raw),qty:1}],action:Action::Wait {minutes:1}});
        assert_eq!(report.act_failures,[(0,a2_protocol::Failure::MissingItems)]);
    }
    world.validate_invariants().unwrap();
}

// Stop after the first incoming blow so longer survival cannot change exposure.
fn first_aimed_blow(pack:&a2_battle::BattlePack,setup:&a2_battle::Setup,aim:a2_battle::PartTag)->(u32,u32,u32) {
    use a2_battle::{ActionIntent,ActorId,EventKind,Step,TargetSpec};
    let mut battle=a2_battle::Battle::new(pack,setup,a2_battle::Recorder::Log);
    for _ in 0..100 {
        let step=battle.advance();
        if battle.log().events.iter().any(|event|matches!(event.kind,EventKind::AttackResolved {attacker:ActorId(1),target:ActorId(0),..})) {
            let mut damage=0;let mut wounds=0;let mut serious=0;
            for event in &battle.log().events {match event.kind {
                EventKind::DamageApplied {target:ActorId(0),amount,..}=>damage+=u32::try_from(amount).unwrap(),
                EventKind::WoundCreated {target:ActorId(0),severity,..}=>{wounds+=1;serious+=u32::from(severity>=2);},
                _=>{},
            }}
            return (damage,wounds,serious);
        }
        let Step::Need(request)=step else {panic!("the fight ended before the aimed blow");};
        let attack=request.actor==ActorId(1);
        let legal=request.view.legal.iter().find(|legal| {
            let ability=&pack.abilities[legal.ability.index()];
            if attack {legal.target==Some(ActorId(0))&&ability.aimable&&ability.intents.contains(&a2_battle::pack::IntentKind::Damage)} else {ability.name=="wait"}
        }).expect("the fixture offers an aimed attack and waiting");
        battle.submit(request.actor,ActionIntent {ability:legal.ability,targets:if attack {TargetSpec::Actors(vec![ActorId(0)])} else {TargetSpec::SelfOnly},aim:attack.then_some(aim),stance:None}).unwrap();
    }
    panic!("the aimed blow did not resolve");
}

#[test]
fn authored_armor_reduces_actual_first_blow_injuries_to_head_hands_and_legs() {
    let world=battle_armor_world();
    let mut setup=world.encounter_setup(&[PlayerId(0)],MonsterId(0),1,EpisodeId(0),0);
    let opposing_side=setup.combatants[1].side;
    setup.combatants[1]=setup.combatants[0].clone();
    setup.combatants[1].id=a2_battle::ActorId(1);setup.combatants[1].side=opposing_side;
    setup.combatants[1].equipment.retain(|piece|matches!(world.battle.equipment[piece.equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_)));
    let body=&world.battle.bodies[setup.combatants[0].body.index()];
    for name in ["head","left-hand","right-hand","left-leg","right-leg"] {
        let aim=body.parts.iter().find(|part|part.name==name).unwrap().name_tag;
        let mut bare_total=(0,0,0);let mut armored_total=(0,0,0);
        for seed in 1..=128 {
            setup.seed=seed;let mut bare=setup.clone();
            bare.combatants[0].equipment.retain(|piece|matches!(world.battle.equipment[piece.equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_)));
            let without=first_aimed_blow(&world.battle,&bare,aim);let with=first_aimed_blow(&world.battle,&setup,aim);
            bare_total.0+=without.0;bare_total.1+=without.1;bare_total.2+=without.2;
            armored_total.0+=with.0;armored_total.1+=with.1;armored_total.2+=with.2;
        }
        eprintln!("{name}: bare damage/wounds/serious {bare_total:?}; armored {armored_total:?}");
        assert!(bare_total.1>0,"{name}: the control must actually injure");
        assert!(armored_total.0<bare_total.0,"{name}: armor must reduce damage reaching the body");
        assert!(armored_total.1<bare_total.1,"{name}: armor must reduce actual wounds");
        assert!(armored_total.2<=bare_total.2,"{name}: armor must not increase serious wounds");
    }
}

#[test]
fn audit_dropped_gear_stays_in_the_world_instead_of_reappearing_on_its_owner() {
    let mut world=battle_armor_world();let me=PlayerId(0);let location=world.players[0].body.location;
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let item=world.players[0].armor.iter().copied().next().unwrap();let piece=setup.combatants[0].equipment.iter().find(|piece|piece.provenance==item.0+1).unwrap();
    carry.dropped.push(piece.slot);carry.equipment.retain(|gear|gear.provenance!=item.0+1);
    world.wear_equipment(me,location,&carry,&setup.combatants[0]);
    assert_eq!(world.items[item.index()].owner,ItemOwner::Location(location));assert!(!world.players[0].armor.iter().any(|worn|*worn==item));
    let next=world.combatant(me,a2_battle::ActorId(0),false,&[]);assert!(!next.equipment.iter().any(|gear|gear.provenance==item.0+1));world.validate_invariants().unwrap();
}

#[test]
fn audit_carried_descendant_injury_retires_as_history_when_its_tissue_is_gone() {
    let mut world=battle_armor_world();let me=PlayerId(0);let entered=world.combatant(me,a2_battle::ActorId(0),false,&[]);
    let hand=world.battle.bodies[entered.body.index()].parts.iter().position(|part|part.name=="left-hand").unwrap() as u8;
    let fracture=world.battle.wounds.iter().position(|wound|wound.name=="fracture").unwrap() as u8;
    let mut old=crate::bridge::Wounding::fresh(hand,Some(fracture),3,false,false,world.time,None);old.open_until=Some(a2_base::SimTime(world.time.0+1000));old.infected=true;world.players[0].fighting.injuries.push(old);
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let history=carry.injuries.iter_mut().find(|injury|injury.part.0==hand&&injury.wound.is_some_and(|wound|wound.0==fracture)).unwrap();history.condition=a2_battle::record::Condition::Gone;history.detached=true;
    world.retain_carried_injuries(me,&carry);let kept=world.players[0].fighting.injuries.iter().find(|injury|injury.part==hand&&injury.wound==Some(fracture)).unwrap();
    assert_eq!(kept.condition,a2_battle::record::Condition::Gone);assert!(!kept.open(world.time)&&!kept.untended(&world.battle)&&!kept.infected);
}
