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

fn battle_armor_world(count:u16) -> World {
    static PACK:std::sync::OnceLock<a2_content::Content>=std::sync::OnceLock::new();
    let pack=PACK.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap());
    let mut content=crate::combat::tests::fixture_content(count);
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

/// Someone who owns a shield and a weapon for both hands fights with the weapon. Held, the
/// shield would keep a hand from it, and they would fight bare-handed for the whole fight.
#[test]
fn a_shield_stays_on_the_back_of_whoever_fights_with_both_hands() {
    static PACK:std::sync::OnceLock<a2_content::Content>=std::sync::OnceLock::new();
    let pack=PACK.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap());
    let mut content=crate::combat::tests::fixture_content(1);content.tuning.max_episode_minutes=360;
    for name in ["Mesa Guard","Recruit's Practice Greatsword"] {
        let mut definition=pack.items.iter().find(|item|item.name==name).unwrap().clone();
        definition.id=ItemKindId(u16::try_from(content.items.len()).unwrap());content.items.push(definition);
    }
    let mut world=crate::combat::tests::world_of(&content);let me=PlayerId(0);
    world.players[0].controller=Controller::External(0);
    let shield=world.create_item(ItemKindId(4),me,crate::ledger::Source::Birth);equip(&mut world,shield);
    let one_handed=world.players[0].weapon;
    let held=|world:&World|world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0).combatants[0].equipment.iter().map(|gear|ItemId(gear.provenance-1)).collect::<Vec<_>>();
    assert!(one_handed.is_some()&&held(&world).contains(&shield),"beside a weapon for one hand the shield is held");
    let great=world.create_item(ItemKindId(5),me,crate::ledger::Source::Birth);equip(&mut world,great);
    assert_eq!(world.players[0].weapon,Some(great));
    assert!(held(&world).contains(&great)&&!held(&world).contains(&shield));
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    let entered=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Off);
    let gear=entered.state().actors[0].gear.iter().find(|gear|gear.provenance==great.0+1).unwrap();
    assert!(gear.usable&&gear.grips.count_ones()==2,"both hands close on the weapon: {gear:?}");
    let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    world.wear_equipment(me,world.players[0].body.location,&outcome.carryover[0],&setup.combatants[0]);
    assert_eq!((world.players[0].armor.shield,world.items[shield.index()].owner.clone()),(Some(shield),ItemOwner::Player(me)),"what stayed on the back is still theirs");
    let body=world.battle.species[world.bridge().player_species.index()].body;
    let off=world.battle.bodies[body.index()].parts.iter().position(|part|part.slots.iter().any(|slot|world.battle.slots[slot.index()]=="off-hand")).unwrap() as u8;
    let mut loss=crate::bridge::Wounding::fresh(off,None,3,true,true,world.time,None);loss.detached=true;world.add_wounding(me,loss);
    assert!(!world.fights_two_handed(me),"with one hand left the weapon cannot be used at all");
}

#[test]
fn all_five_armor_slots_enter_battle_and_arm_coverage_protects_both_hands() {
    let world=battle_armor_world(1);let me=PlayerId(0);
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
    let mut world=battle_armor_world(1);let me=PlayerId(0);
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let pieces:Vec<_>=world.players[0].armor.iter().map(|&item| {
        let piece=setup.combatants[0].equipment.iter().find(|piece|piece.provenance==item.0+1).unwrap();
        let integrity=carry.integrity.iter_mut().find(|(slot,_)|*slot==piece.slot).unwrap();
        integrity.1=piece.integrity-20;
        carry.equipment.iter_mut().find(|gear|gear.provenance==item.0+1).unwrap().integrity=piece.integrity-20;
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
        battle.submit(request.actor,ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:if attack {TargetSpec::Actors(vec![ActorId(0)])} else {TargetSpec::SelfOnly},aim:attack.then_some(aim),stance:None}).unwrap();
    }
    panic!("the aimed blow did not resolve");
}

#[test]
fn authored_armor_reduces_actual_first_blow_injuries_to_head_hands_and_legs() {
    let world=battle_armor_world(1);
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
    let mut world=battle_armor_world(1);let me=PlayerId(0);let location=world.players[0].body.location;
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let item=world.players[0].armor.iter().copied().next().unwrap();let piece=setup.combatants[0].equipment.iter().find(|piece|piece.provenance==item.0+1).unwrap();
    carry.dropped.push(piece.slot);let mut lost=*carry.equipment.iter().find(|gear|gear.provenance==item.0+1).unwrap();lost.integrity=piece.integrity-20;carry.lost_equipment.push(lost);carry.equipment.retain(|gear|gear.provenance!=item.0+1);
    world.wear_equipment(me,location,&carry,&setup.combatants[0]);
    assert_eq!(world.items[item.index()].owner,ItemOwner::Location(location));assert!(world.items[item.index()].durability<world.content.items[world.items[item.index()].kind.index()].durability);assert!(!world.players[0].armor.iter().any(|worn|*worn==item));
    let next=world.combatant(me,a2_battle::ActorId(0),false,&[]);assert!(!next.equipment.iter().any(|gear|gear.provenance==item.0+1));world.validate_invariants().unwrap();
}

#[test]
fn audit_carried_descendant_injury_retires_as_history_when_its_tissue_is_gone() {
    let mut world=battle_armor_world(1);let me=PlayerId(0);let entered=world.combatant(me,a2_battle::ActorId(0),false,&[]);
    let hand=world.battle.bodies[entered.body.index()].parts.iter().position(|part|part.name=="left-hand").unwrap() as u8;
    let fracture=world.battle.wounds.iter().position(|wound|wound.name=="fracture").unwrap() as u8;
    let mut old=crate::bridge::Wounding::fresh(hand,Some(fracture),3,false,false,world.time,None);old.open_until=Some(a2_base::SimTime(world.time.0+1000));old.infected=true;world.add_wounding(me,old);
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let history=carry.injuries.iter_mut().find(|injury|injury.part.0==hand&&injury.wound.is_some_and(|wound|wound.0==fracture)).unwrap();history.condition=a2_battle::record::Condition::Gone;history.detached=true;
    world.retain_carried_injuries(me,&carry,&[]);let kept=world.players[0].fighting.injuries.iter().find(|injury|injury.part==hand&&injury.wound==Some(fracture)).unwrap();
    assert_eq!(kept.condition,a2_battle::record::Condition::Gone);assert!(!kept.open(world.time)&&!kept.untended(&world.battle)&&!kept.infected);
}

#[test]
fn world_equipment_retains_an_open_visor_through_exit_save_and_reentry() {
    let mut world=battle_armor_world(1);let me=PlayerId(0);let item=world.players[0].armor.head.unwrap();
    let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);setup.limits.max_ticks=1;
    setup.combatants[0].equipment.iter_mut().find(|gear|gear.provenance==item.0+1).unwrap().visor_open=true;
    let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    world.wear_equipment(me,world.players[0].body.location,&outcome.carryover[0],&setup.combatants[0]);
    let resumed=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    assert_eq!(resumed.hash(),world.hash());
    assert!(resumed.encounter_setup(&[me],MonsterId(0),1,EpisodeId(1),0).combatants[0].equipment.iter().find(|gear|gear.provenance==item.0+1).unwrap().visor_open);
}

#[test]
fn world_draw_moves_the_unique_weapon_to_the_surviving_hand_and_retains_it() {
    for occupied in [false,true] {
        let mut world=battle_armor_world(1);let me=PlayerId(0);let item=world.players[0].weapon.unwrap();
        if !occupied {let shield=world.players[0].armor.shield.unwrap();world.transfer_item(shield,ItemOwner::Location(world.players[0].body.location));}
        let body=world.battle.species[world.bridge().player_species.index()].body;
        let main=a2_battle::EquipSlot(world.battle.slots.iter().position(|name|name=="main-hand").unwrap() as u8);
        let off=a2_battle::EquipSlot(world.battle.slots.iter().position(|name|name=="off-hand").unwrap() as u8);
        let belt=a2_battle::EquipSlot(world.battle.slots.iter().position(|name|name=="belt").unwrap() as u8);
        let main_part=world.battle.bodies[body.index()].parts.iter().position(|part|part.slots.contains(&main)).unwrap() as u8;
        let mut loss=crate::bridge::Wounding::fresh(main_part,None,3,true,true,world.time,None);loss.detached=true;world.add_wounding(me,loss);
        world.players[0].fighting.equipment.push((item,crate::fighting::EquippedMount {slot:belt,part:None,visor_open:false}));
        let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);setup.limits.max_ticks=2;
        let kind=world.links.equipment[world.items[item.index()].kind.index()].unwrap();
        setup.script.push(a2_battle::setup::ScriptStep {when:a2_battle::setup::ScriptWhen::At(1),action:a2_battle::setup::ScriptAction::Effect(a2_battle::ActorId(0),a2_battle::pack::Effect::Draw {equipment:kind})});
        let entered=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Log);
        if occupied {let shield=world.players[0].armor.shield.unwrap();let gear=entered.state().actors[0].gear.iter().find(|gear|gear.provenance==shield.0+1).unwrap();assert_ne!(gear.grips,0,"the held shield must occupy its mounting hand: {gear:?}");}
        let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Log);
        let weapon=outcome.carryover[0].equipment.iter().find(|gear|gear.provenance==item.0+1).unwrap();
        assert_eq!(weapon.slot,if occupied {belt}else{off});
        assert_eq!(outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::WeaponDrawn {actor:a2_battle::ActorId(0),..})),!occupied);
        world.wear_equipment(me,world.players[0].body.location,&outcome.carryover[0],&setup.combatants[0]);
        let resumed=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        let next=resumed.encounter_setup(&[me],MonsterId(0),1,EpisodeId(1),0);
        let returned=next.combatants[0].equipment.iter().find(|gear|gear.provenance==item.0+1).unwrap();
        assert_eq!((returned.slot,returned.part),(weapon.slot,weapon.part));
        assert_eq!(resumed.players[0].weapon,(!occupied).then_some(item));
    }
}

#[test]
fn equal_weapons_keep_independent_durability_and_departing_mounts_are_retired() {
    let mut world=battle_armor_world(2);let me=PlayerId(0);let first=world.players[0].weapon.unwrap();
    let second=world.create_item(world.items[first.index()].kind,me,crate::ledger::Source::Birth);
    let shield=world.players[0].armor.shield.unwrap();world.transfer_item(shield,ItemOwner::Location(world.players[0].body.location));
    let off=a2_battle::EquipSlot(world.battle.slots.iter().position(|name|name=="off-hand").unwrap() as u8);
    world.players[0].fighting.equipment.push((second,crate::fighting::EquippedMount {slot:off,part:None,visor_open:false}));
    let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);setup.limits.max_ticks=1;
    let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let before=[world.items[first.index()].durability,world.items[second.index()].durability];
    for (item,spent) in [(first,10),(second,30)] {let old=setup.combatants[0].equipment.iter().find(|gear|gear.provenance==item.0+1).unwrap();carry.equipment.iter_mut().find(|gear|gear.provenance==item.0+1).unwrap().integrity=old.integrity-spent;}
    world.wear_equipment(me,world.players[0].body.location,&carry,&setup.combatants[0]);
    assert!(before[1]-world.items[second.index()].durability>before[0]-world.items[first.index()].durability);
    world.transfer_item(second,ItemOwner::Player(PlayerId(1)));
    assert!(!world.players[0].fighting.equipment.iter().any(|(item,_)|*item==second));
    assert!(!world.combatant(me,a2_battle::ActorId(0),false,&[]).equipment.iter().any(|gear|gear.provenance==second.0+1));
}

#[test]
fn world_retreat_keeps_only_a_weapon_recovered_at_its_ground_position() {
    for return_to_weapon in [false,true] {
        let mut world=battle_armor_world(1);let me=PlayerId(0);let item=world.players[0].weapon.unwrap();let location=world.players[0].body.location;
        let shield=world.players[0].armor.shield.unwrap();world.transfer_item(shield,ItemOwner::Location(location));
        let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);setup.arena.bands=3;setup.limits.max_ticks=6;setup.combatants[1].placement.band=2;
        setup.combatants[0].placement.band=1;
        let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut setup.combatants {actor.doctrine=idle;}
        let step=|tick,effect|a2_battle::setup::ScriptStep {when:a2_battle::setup::ScriptWhen::At(tick),action:a2_battle::setup::ScriptAction::Effect(a2_battle::ActorId(0),effect)};
        setup.script.push(step(1,a2_battle::pack::Effect::Rearm));
        if return_to_weapon {setup.script.push(step(2,a2_battle::pack::Effect::Move {dir:a2_battle::pack::MoveDir::Away,bands:1,careful:true}));setup.script.push(step(3,a2_battle::pack::Effect::Rearm));}
        setup.script.push(step(4,a2_battle::pack::Effect::Leave(a2_battle::pack::Leave::Flee)));
        let engine=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Log);let mut state=engine.state().clone();
        let weapon=state.actors[0].gear.iter_mut().find(|gear|gear.provenance==item.0+1).unwrap();weapon.lost=true;weapon.dropped_at=Some(0);state.actors[0].mods_dirty=true;
        let frame=postcard::to_extend(&state,engine.snapshot()[..40].to_vec()).unwrap();let mut engine=a2_battle::Battle::restore(&world.battle,&frame);
        let outcome=engine.run(&mut a2_battle::Doctrine::new(&world.battle));
        assert_eq!(outcome.carryover[0].status,a2_battle::LifeState::Fled);
        let recovered:Vec<_>=outcome.log.events.iter().filter(|event|matches!(event.kind,a2_battle::EventKind::ItemRecovered {actor:a2_battle::ActorId(0),..})).collect();
        assert_eq!(recovered.len(),usize::from(return_to_weapon));assert!(recovered.iter().all(|event|event.tick>=3),"the distant first recovery attempt cannot reach the weapon");
        world.wear_equipment(me,location,&outcome.carryover[0],&setup.combatants[0]);
        assert_eq!(world.items[item.index()].owner,if return_to_weapon {ItemOwner::Player(me)}else{ItemOwner::Location(location)});
        assert_eq!(world.combatant(me,a2_battle::ActorId(0),false,&[]).equipment.iter().any(|gear|gear.provenance==item.0+1),return_to_weapon);
    }
}

/// With the hand that holds it ruined, a dropped weapon is taken up again in the other. It
/// is held there in a slot that hand has, so the next fight can be set up from what this one
/// left: a weapon kept in the main-hand slot on the left hand is equipment no fight accepts.
#[test]
fn a_weapon_taken_up_again_in_the_other_hand_is_held_in_a_slot_that_hand_has() {
    let mut world=battle_armor_world(1);let me=PlayerId(0);let item=world.players[0].weapon.unwrap();let location=world.players[0].body.location;
    let shield=world.players[0].armor.shield.unwrap();world.transfer_item(shield,ItemOwner::Location(location));
    let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);setup.arena.bands=3;setup.limits.max_ticks=6;setup.combatants[1].placement.band=2;setup.combatants[0].placement.band=0;
    let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut setup.combatants {actor.doctrine=idle;}
    let step=|tick,effect|a2_battle::setup::ScriptStep {when:a2_battle::setup::ScriptWhen::At(tick),action:a2_battle::setup::ScriptAction::Effect(a2_battle::ActorId(0),effect)};
    setup.script.push(step(1,a2_battle::pack::Effect::Rearm));setup.script.push(step(2,a2_battle::pack::Effect::Leave(a2_battle::pack::Leave::Flee)));
    let engine=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Log);let mut state=engine.state().clone();
    let body=&world.battle.bodies[setup.combatants[0].body.index()];
    let main_hand=body.parts.iter().position(|part|part.slots.iter().any(|slot|world.battle.slots[slot.index()]=="main-hand")).expect("a body with a main hand");
    let weapon=state.actors[0].gear.iter_mut().find(|gear|gear.provenance==item.0+1).unwrap();weapon.lost=true;weapon.dropped_at=Some(0);
    state.actors[0].parts[main_hand].condition=a2_battle::record::Condition::Crippled;state.actors[0].mods_dirty=true;
    let frame=postcard::to_extend(&state,engine.snapshot()[..40].to_vec()).unwrap();let mut engine=a2_battle::Battle::restore(&world.battle,&frame);
    let outcome=engine.run(&mut a2_battle::Doctrine::new(&world.battle));
    let taken_up=outcome.log.events.iter().find_map(|event|match event.kind {a2_battle::EventKind::ItemRecovered {actor:a2_battle::ActorId(0),part,..}=>Some(part),_=>None}).expect("the weapon is taken up again");
    assert_ne!(taken_up.index(),main_hand,"in the other hand");
    let carried=outcome.carryover[0].equipment.iter().find(|gear|gear.provenance==item.0+1).expect("the weapon is carried out");
    assert!(body.parts[taken_up.index()].slots.contains(&carried.slot),"held in {} on {}, which has no such slot",world.battle.slots[carried.slot.index()],body.parts[taken_up.index()].name);
    world.wear_equipment(me,location,&outcome.carryover[0],&setup.combatants[0]);
    world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(1),0).validate(&world.battle).expect("the next fight takes the weapon as it was left");
}

fn persistence_world(players:u16)->World {
    let content=crate::combat::tests::fixture_content(players);
    World::new(&content,crate::combat::tests::battle_pack(),1)
}

#[test]
fn equal_wounds_keep_their_identity_and_separate_care_through_world_reentry() {
    let mut world=persistence_world(1);let me=PlayerId(0);
    let body=world.battle.species[world.bridge().player_species.index()].body;
    let hand=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="left-hand").unwrap() as u8;
    let fracture=world.battle.wounds.iter().position(|wound|wound.name=="fracture").unwrap() as u8;
    for _ in 0..2 {world.add_wounding(me,crate::bridge::Wounding::fresh(hand,Some(fracture),3,false,false,world.time,None));}
    let ids:Vec<_>=world.players[0].fighting.injuries.iter().map(|wound|wound.id).collect();assert_ne!(ids[0],ids[1]);
    let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);setup.limits.max_ticks=1;
    let mut carry=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off).carryover.remove(0);
    let cared=carry.injuries.iter_mut().find(|injury|injury.id==ids[1]).unwrap();cared.care=1;cared.treated=true;
    carry.injuries.reverse();world.retain_carried_injuries(me,&carry,&[]);
    assert!(!world.players[0].fighting.injuries[0].treated);assert_eq!(world.players[0].fighting.injuries[1].care,1);
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    let next=restored.encounter_setup(&[me],MonsterId(0),1,EpisodeId(1),0);
    assert_eq!(next.combatants[0].injuries.iter().map(|injury|injury.id).collect::<Vec<_>>(),ids);
    assert!(!next.combatants[0].injuries[0].treated);assert!(next.combatants[0].injuries[1].treated);
    let mut later=restored;later.players[0].fighting.injuries.clear();later.add_wounding(me,crate::bridge::Wounding::fresh(hand,Some(fracture),3,false,false,later.time,None));
    assert!(later.players[0].fighting.injuries[0].id>ids[1],"recovery cannot recycle a wound identity");
}

#[test]
fn carried_bleeding_credits_the_stable_world_source_after_roster_changes() {
    for source in [crate::bridge::WorldDamageSource::Player(PlayerId(1)),crate::bridge::WorldDamageSource::Environment] {
        let mut world=persistence_world(3);let victim=PlayerId(2);
        let body=world.battle.species[world.bridge().player_species.index()].body;
        let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;
        let deep=world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8;
        let mut wound=crate::bridge::Wounding::fresh(torso,Some(deep),2,false,false,world.time,None);
        wound.origin=Some(crate::bridge::WoundOrigin {source,episode:EpisodeId(8),index:2});wound.origin_event=Some(a2_battle::EventId(9999));world.add_wounding(victim,wound);
        let blood=world.battle.core.blood.unwrap();
        for dead_source in [false,true] {
            let mut trial=world.clone();if dead_source {let location=trial.players[1].body.location;trial.die(PlayerId(1),location,&[],&[],&[],crate::state::DeathCause::Player(PlayerId(0)));}
            let mut fight=trial.player_battle(PlayerId(0),victim,None);
            let idle=a2_battle::DoctrineId(trial.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);
            for actor in &mut fight.setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}
            fight.setup.combatants[1].start_gauges.push((blood,1));fight.setup.limits.max_ticks=100;
            let origins=trial.prepare_damage_origins(&mut fight.setup,&fight.pair,None,fight.episode,0);
            for recorder in [a2_battle::Recorder::Off,a2_battle::Recorder::Log,a2_battle::Recorder::Full] {
                let outcome=a2_battle::resolve(&trial.battle,&fight.setup,&mut a2_battle::Doctrine::new(&trial.battle),recorder);
                let death=outcome.deaths.iter().find(|death|death.target==a2_battle::ActorId(1)).expect("the carried wound bleeds out");
                assert_eq!(death.by,None,"the absent source must not become the person in its old actor slot");
                assert_eq!(origins[death.origin.unwrap().index()].source,source);
                assert!(!outcome.log.events.iter().any(|event|event.cause==Some(a2_battle::EventId(9999))),"historic event IDs are never current causal parents");
            }
        }
    }
}

#[test]
fn actual_contact_keeps_its_world_attacker_and_receipt_across_reordered_reentry() {
    let mut world=persistence_world(3);let attacker=PlayerId(1);let victim=PlayerId(2);
    let slash=world.battle.channels.iter().position(|channel|channel.name=="slash").unwrap();
    let other=world.battle.channels.iter().position(|channel|channel.name!="slash").unwrap();
    let pack=std::sync::Arc::make_mut(&mut world.battle);
    for wound in &mut pack.wounds {wound.channels=vec![a2_battle::ChannelId((if wound.name=="deep-cut" {slash}else{other}) as u8)];if wound.name=="deep-cut" {wound.depth_min=0;wound.depth_max=1000;wound.part_tags.clear();}}
    world.battle_fp=world.battle.fingerprint();
    let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);
    let swing=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="swing").unwrap() as u16);
    let (first,outcome,origins)=(0..20).find_map(|seed| {
        let mut first=world.player_battle(attacker,victim,None);first.setup.seed=seed;first.setup.opening=None;first.setup.limits.max_ticks=40;
        first.setup.combatants[0].doctrine=swing;first.setup.combatants[1].doctrine=idle;
        let origins=world.prepare_damage_origins(&mut first.setup,&first.pair,None,first.episode,0);
        let outcome=a2_battle::resolve(&world.battle,&first.setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
        (outcome.carryover[1].alive&&outcome.carryover[1].injuries.iter().any(|injury|injury.wound.is_some()&&injury.origin.is_some()&&outcome.carryover[1].injuries.iter().any(|structural|structural.wound.is_none()&&structural.part==injury.part))).then_some((first,outcome,origins))
    }).expect("an actual surviving contact leaves a wound");
    let wounded=outcome.carryover[1].injuries.iter().find(|injury|injury.wound.is_some()&&outcome.carryover[1].injuries.iter().any(|structural|structural.wound.is_none()&&structural.part==injury.part)).unwrap();
    let structural=outcome.carryover[1].injuries.iter().find(|injury|injury.wound.is_none()&&injury.part==wounded.part).expect("physical damage keeps its own identity alongside the wound");
    assert_ne!(structural.id,wounded.id);let structural_id=structural.id;
    let fresh=world.aftermath(victim,&outcome.carryover[1],&first.setup.combatants[1],&origins).fresh;
    assert!(fresh.iter().any(|wound|wound.origin.is_some_and(|origin|origin.source==crate::bridge::WorldDamageSource::Player(attacker))&&wound.origin_event.is_some()));
    world.retain_carried_injuries(victim,&outcome.carryover[1],&origins);world.players[victim.index()].fighting.injuries.extend(fresh);
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.hash(),world.hash());
    let mut world=restored;let mut second=world.player_battle(PlayerId(0),victim,None);
    for actor in &mut second.setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}
    second.setup.combatants[1].start_gauges.push((world.battle.core.blood.unwrap(),1));second.setup.limits.max_ticks=100;
    let origins=world.prepare_damage_origins(&mut second.setup,&second.pair,None,second.episode,0);
    assert!(second.setup.combatants[1].injuries.iter().any(|injury|injury.id==structural_id&&injury.wound.is_none()),"structural injury identity survives world save and reentry");
    let outcome=a2_battle::resolve(&world.battle,&second.setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    let death=outcome.deaths.iter().find(|death|death.target==a2_battle::ActorId(1)).unwrap();assert_eq!(death.by,None);
    assert_eq!(origins[death.origin.unwrap().index()].source,crate::bridge::WorldDamageSource::Player(attacker));
}

#[test]
fn elapsed_clotting_and_closed_skin_survive_world_save_and_reentry() {
    let mut world=persistence_world(1);let me=PlayerId(0);
    let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;
    let cut=world.battle.wounds.iter().position(|wound|wound.name=="cut").unwrap() as u8;
    let deep=world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8;
    world.add_wounding(me,crate::bridge::Wounding::fresh(torso,Some(cut),1,false,false,world.time,None));
    let mut closed=crate::bridge::Wounding::fresh(torso,Some(deep),2,false,false,world.time,None);closed.open_until=Some(a2_base::SimTime(5));world.add_wounding(me,closed);
    world.queue.clear();world.decision_queue.clear();world.time=a2_base::SimTime(100);
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    let setup=restored.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    assert!(setup.combatants[0].injuries[0].bled>=restored.battle.wounds[usize::from(cut)].clots);
    let second=&setup.combatants[0].injuries[1];
    let dimension=restored.battle.wounds[usize::from(deep)].treat_tags.iter().position(|tag|restored.battle.tags[tag.index()]=="treat:bleed").unwrap();
    assert_ne!(second.care&(1u64<<dimension),0);
    assert_eq!(world.hash(),restored.hash());
}

#[test]
fn a_closed_lost_part_without_an_open_wound_enters_without_new_bleeding() {
    let mut world=persistence_world(1);let me=PlayerId(0);let body=world.battle.species[world.bridge().player_species.index()].body;
    let hand=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="left-hand").unwrap() as u8;
    world.add_wounding(me,crate::bridge::Wounding::fresh(hand,None,3,true,false,world.time,None));
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    assert!(setup.combatants[0].injuries[0].treated,"a retained loss with no open stump has no new blood loss on admission");
}

#[test]
fn stabilization_expires_in_world_time_while_an_untreated_wound_remains_open() {
    let mut world=persistence_world(1);let me=PlayerId(0);
    let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;
    let deep=world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8;
    let mut wound=crate::bridge::Wounding::fresh(torso,Some(deep),2,false,false,world.time,None);wound.open_until=Some(a2_base::SimTime(1000));world.add_wounding(me,wound);
    let status=world.battle.core.stabilized.unwrap();world.players[0].fighting.stabilized_ticks=world.battle.statuses[status.index()].duration;world.players[0].fighting.life=Some(a2_battle::LifeState::Downed);world.players[0].fighting.blood=Some(7);
    assert!(world.players[0].fighting.stabilized_ticks>0);
    let before=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);assert!(a2_battle::Battle::new(&world.battle,&before,a2_battle::Recorder::Off).state().actors[0].stable);
    world.queue.clear();world.decision_queue.clear();world.time=a2_base::SimTime(100);let resumed=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    let after=resumed.encounter_setup(&[me],MonsterId(0),1,EpisodeId(1),0);let engine=a2_battle::Battle::new(&resumed.battle,&after,a2_battle::Recorder::Off);let actor=&engine.state().actors[0];
    assert!(!actor.stable);assert!(resumed.players[0].fighting.injuries[0].open(resumed.time));assert_eq!(after.combatants[0].injuries[0].care,0,"temporary stabilization never closes the wound");
}

#[test]
fn actual_stabilization_window_expires_and_restores_identically_mid_rescue() {
    let mut world=persistence_world(2);let me=PlayerId(0);
    let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;
    let deep=world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8;
    world.add_wounding(me,crate::bridge::Wounding::fresh(torso,Some(deep),2,false,false,world.time,None));
    let cut=world.battle.wounds.iter().position(|wound|wound.name=="cut").unwrap() as u8;
    world.add_wounding(me,crate::bridge::Wounding::fresh(torso,Some(cut),1,false,false,world.time,None));
    let duration=world.battle.statuses[world.battle.core.stabilized.unwrap().index()].duration;assert!(duration>0);
    let mut setup=world.encounter_setup(&[me,PlayerId(1)],MonsterId(0),1,EpisodeId(0),0);
    let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}
    setup.combatants[0].start_gauges.extend([(world.battle.core.vitality,0),(world.battle.core.blood.unwrap(),1)]);setup.limits.max_ticks=duration+50;
    setup.script.push(a2_battle::setup::ScriptStep {when:a2_battle::setup::ScriptWhen::At(1),action:a2_battle::setup::ScriptAction::Effect(a2_battle::ActorId(0),a2_battle::pack::Effect::Stabilize)});
    let mut engine=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Log);let mut decisions=a2_battle::Doctrine::new(&world.battle);
    while engine.state().now<duration/2 {match engine.advance() {a2_battle::Step::Need(request)=>{let intent=a2_battle::Deciders::decider(&mut decisions,request.actor).choose(&request.view);engine.submit(request.actor,intent).unwrap();},a2_battle::Step::Done(_)=>panic!("the rescue window must still be running")}}
    assert!(engine.state().actors[0].stable);let snapshot=engine.snapshot();let direct=engine.run(&mut decisions);
    let mut restored=a2_battle::Battle::restore(&world.battle,&snapshot);let resumed=restored.run(&mut a2_battle::Doctrine::new(&world.battle));assert_eq!(direct.state_digest,resumed.state_digest);
    let expired=direct.log.events.iter().find(|event|matches!(event.kind,a2_battle::EventKind::StatusExpired {actor:a2_battle::ActorId(0),status,..} if Some(status)==world.battle.core.stabilized)).expect("temporary stabilization expires");
    let death=direct.log.events.iter().find(|event|matches!(event.kind,a2_battle::EventKind::Died {actor:a2_battle::ActorId(0),..})).expect("the still-open wound resumes bleeding");
    assert!(death.tick>=expired.tick);assert_eq!(direct.carryover[0].stabilized_ticks,0);assert!(!direct.carryover[0].alive);
    assert!(direct.carryover[0].injuries.iter().find(|injury|injury.wound==Some(a2_battle::WoundId(cut))).unwrap().bled>=world.battle.wounds[usize::from(cut)].clots,"natural clotting consumes time during temporary stabilization");
}

#[test]
fn world_healing_draught_restores_vitality_without_restoring_a_destroyed_eye() {
    let mut world=persistence_world(1);let me=PlayerId(0);
    let body=world.battle.species[world.bridge().player_species.index()].body;
    let eye=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="left-eye").unwrap() as u8;
    let lost=a2_battle::WoundId(world.battle.wounds.iter().position(|wound|wound.name=="lost-eye").unwrap() as u8);
    let eye_tag=world.battle.bodies[body.index()].parts[usize::from(eye)].tags.iter().copied().find(|tag|world.battle.tags[tag.index()]=="eye").unwrap();
    let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);
    let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut setup.combatants {actor.doctrine=idle;}
    setup.script.push(a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(1),action:a2_battle::ScriptAction::Effect(a2_battle::ActorId(0),a2_battle::pack::Effect::Wound {wound:lost,part:eye_tag})});setup.limits.max_ticks=20;
    let origins=world.prepare_damage_origins(&mut setup,&[me],None,EpisodeId(0),0);
    let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    let fresh=world.aftermath(me,&outcome.carryover[0],&setup.combatants[0],&origins).fresh;
    assert!(fresh.iter().any(|wound|wound.part==eye&&wound.wound==Some(lost.0)));
    assert!(fresh.iter().any(|wound|wound.part==eye&&wound.wound.is_none()&&wound.condition==a2_battle::Condition::Gone));
    world.retain_carried_injuries(me,&outcome.carryover[0],&origins);world.players[0].fighting.injuries.extend(fresh);
    world.after_fight_bleeding(me,&[],&outcome.carryover[0]);assert!(!world.bleeding_out(&world.players[0]),"a destroyed nonseverable eye never becomes a phantom severed stump");
    let identities:Vec<_>=world.players[0].fighting.injuries.iter().map(|wound|wound.id).collect();
    world.players[0].body.hp=1;world.use_remedy(me,ItemKindId(1),a2_content::making::PLAIN,None).unwrap();assert!(world.players[0].body.hp>1);
    world.queue.clear();world.decision_queue.clear();world.move_clock(world.time.plus_minutes(30*1440));world.mend();assert_eq!(world.players[0].fighting.injuries.iter().map(|wound|wound.id).collect::<Vec<_>>(),identities,"permanent categorical and structural eye loss both survive mending");
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    let setup=restored.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);let engine=a2_battle::Battle::new(&restored.battle,&setup,a2_battle::Recorder::Off);
    assert_eq!(engine.state().actors[0].parts[usize::from(eye)].condition,a2_battle::Condition::Gone);
    assert!(restored.players[0].fighting.injuries[0].permanent);
}

#[test]
fn executed_positive_blood_and_stabilized_downed_bodies_keep_their_life_on_reentry() {
    let mut world=persistence_world(2);let me=PlayerId(0);
    let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);
    let pack=std::sync::Arc::make_mut(&mut world.battle);for doctrine in &mut pack.doctrines {doctrine.mercy=false;}world.battle_fp=world.battle.fingerprint();
    let mut duel=world.player_battle(me,PlayerId(1),None);duel.setup.opening=None;
    for actor in &mut duel.setup.combatants {actor.doctrine=idle;}
    duel.setup.combatants[0].start_gauges.extend([(world.battle.core.vitality,0),(world.battle.core.blood.unwrap(),7)]);
    let origins=world.prepare_damage_origins(&mut duel.setup,&duel.pair,None,duel.episode,0);
    let executed=a2_battle::resolve(&world.battle,&duel.setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    assert_eq!((executed.carryover[0].status,executed.carryover[0].blood),(a2_battle::LifeState::Dead,7));
    world.retain_carried_injuries(me,&executed.carryover[0],&origins);world.players[0].body.hp=0;
    let location=world.players[0].body.location;world.die(me,location,&[],&[],&[],crate::state::DeathCause::Player(PlayerId(1)));
    let mut restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();let again=restored.player_battle(me,PlayerId(1),None);
    let engine=a2_battle::Battle::new(&restored.battle,&again.setup,a2_battle::Recorder::Log);
    assert_eq!((engine.state().actors[0].life,engine.state().actors[0].gauges[world.battle.core.blood.unwrap().index()].cur),(a2_battle::LifeState::Dead,7));
    assert!(!engine.state().deaths.iter().any(|death|death.target==a2_battle::ActorId(0)),"an existing corpse does not die again");

    let mut world=persistence_world(2);let mut setup=world.encounter_setup(&[me,PlayerId(1)],MonsterId(0),1,EpisodeId(0),0);
    for actor in &mut setup.combatants {actor.doctrine=idle;}
    setup.combatants[0].start_gauges.extend([(world.battle.core.vitality,0),(world.battle.core.blood.unwrap(),7)]);
    setup.combatants[2].start_gauges.extend([(world.battle.core.vitality,0),(world.battle.core.blood.unwrap(),0)]);
    let origins=world.prepare_damage_origins(&mut setup,&[me,PlayerId(1)],None,EpisodeId(0),0);
    let rescued=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    assert_eq!((rescued.carryover[0].status,rescued.carryover[0].blood),(a2_battle::LifeState::Downed,7));assert!(rescued.carryover[0].stabilized_ticks>0);
    world.retain_carried_injuries(me,&rescued.carryover[0],&origins);world.players[0].body.hp=1;world.queue.clear();world.decision_queue.clear();world.time=world.time.plus_minutes(1);
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();let setup=restored.encounter_setup(&[me,PlayerId(1)],MonsterId(0),1,EpisodeId(1),0);
    let engine=a2_battle::Battle::new(&restored.battle,&setup,a2_battle::Recorder::Off);let actor=&engine.state().actors[0];
    assert_eq!((actor.life,actor.gauges[world.battle.core.blood.unwrap().index()].cur),(a2_battle::LifeState::Downed,7));assert!(actor.stable);
    assert_eq!(setup.combatants[0].stabilized_ticks,rescued.carryover[0].stabilized_ticks-world.battle.rules.nerve_ticks_per_minute);
}

fn world_with_an_actually_rescued_person()->World {
    static CONTENT:std::sync::OnceLock<a2_content::Content>=std::sync::OnceLock::new();let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=CONTENT.get_or_init(||a2_cardinal::compile(&root).unwrap()).clone();content.population.count=2;content.population.friend_count=0;content.cast.clear();
    // What sleep gives back of the blood has a test of its own; here it stays as the rescue left it.
    content.tuning.rest_full_blood_minutes=0;
    let mut world=World::new(&content,crate::combat::tests::battle_pack(),1);let town=world.content.locations.iter().find(|place|place.safe&&place.kind==a2_content::LocationKind::Town).expect("a safe town for recovery").id;
    for person in &mut world.players {person.body.location=town;person.conditions.clear();person.nerve.stress=0;person.body.hp=person.body.hp_max;}
    let mut setup=world.encounter_setup(&[PlayerId(0),PlayerId(1)],MonsterId(0),1,EpisodeId(0),0);let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut setup.combatants {actor.doctrine=idle;}
    setup.combatants[0].start_gauges.push((world.battle.core.blood.unwrap(),7));
    setup.script.extend([a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(1),action:a2_battle::ScriptAction::Effect(a2_battle::ActorId(0),a2_battle::pack::Effect::Gauge {gauge:world.battle.core.vitality,amount:a2_battle::expr::Quantity::Const(-1000),share:true,who:a2_battle::pack::Who::Target})},a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(2),action:a2_battle::ScriptAction::Remove(a2_battle::ActorId(2))}]);
    let origins=world.prepare_damage_origins(&mut setup,&[PlayerId(0),PlayerId(1)],None,EpisodeId(0),0);let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    assert_eq!((outcome.carryover[0].status,outcome.carryover[0].blood),(a2_battle::LifeState::Downed,7));assert!(outcome.carryover[0].stabilized_ticks>0);
    world.players[0].body.hp=world.aftermath(PlayerId(0),&outcome.carryover[0],&setup.combatants[0],&origins).hp;world.retain_carried_injuries(PlayerId(0),&outcome.carryover[0],&origins);world
}

#[test]
fn explicit_world_vitality_recovery_wakes_only_a_viable_living_downed_body() {
    for recovery in 0..3 {
        for incapacity in 0..3 {
            let mut world=world_with_an_actually_rescued_person();let me=PlayerId(0);let before=world.players[0].body.hp;
            if incapacity==1 {world.players[0].fighting.blood=Some(0);}
            if incapacity==2 {let body=world.battle.species[world.bridge().player_species.index()].body;let head=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="head").unwrap() as u8;let mut trauma=crate::bridge::Wounding::fresh(head,None,2,false,false,world.time,None);trauma.condition=a2_battle::Condition::Crippled;world.add_wounding(me,trauma);}
            let turn=if recovery==0 {let kind=world.content.remedies.iter().find(|remedy|remedy.kind==a2_content::RemedyKind::QuickDraught&&remedy.heals>0).unwrap().item;world.add_graded(me,kind,a2_content::making::PLAIN,1,Some(crate::ledger::Source::Birth)).unwrap();Turn {acts:vec![Act::Use {kind,grade:a2_content::making::PLAIN,on:None}],action:Action::Wait {minutes:1}}}else{Turn {acts:Vec::new(),action:if recovery==1 {Action::Rest {hours:6}}else{Action::RestToHeal {hours:6}}}};
            let result=world.apply(me,turn);assert!(result.act_failures.is_empty(),"{result:?}");assert_eq!(result.action_failure,None);
            if recovery!=0 {let ends=world.players[0].activity.as_ref().unwrap().ends;world.time=ends;world.complete_episode(me);world.queue.retain(|(time,_),_|*time>=ends);world.decision_queue.clear();}
            assert!(world.players[0].body.hp>before,"the existing recovery actually increases vitality");
            assert_eq!(world.players[0].fighting.life,Some(if incapacity==0 {a2_battle::LifeState::Active}else{a2_battle::LifeState::Downed}),"recovery={recovery} incapacity={incapacity}");
            assert_eq!(world.players[0].fighting.blood,Some(if incapacity==1 {0}else{7}),"awakening never replenishes blood");
            if incapacity==0||recovery!=0 {assert_eq!(world.players[0].fighting.stabilized_ticks,0,"awakening grants no new safety window");}
        }
    }
    let mut world=world_with_an_actually_rescued_person();world.players[0].body.hp_max+=20;world.players[0].body.hp+=20;
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();let setup=restored.encounter_setup(&[PlayerId(0),PlayerId(1)],MonsterId(0),1,EpisodeId(1),0);let engine=a2_battle::Battle::new(&restored.battle,&setup,a2_battle::Recorder::Off);
    assert_eq!(engine.state().actors[0].life,a2_battle::LifeState::Downed,"a maximum-vitality change and readmission never awaken a body");
}

#[test]
fn a_world_healing_draught_cannot_wake_a_dead_body_with_remaining_blood() {
    let mut world=world_with_an_actually_rescued_person();let (patient,healer)=(PlayerId(0),PlayerId(1));let location=world.players[0].body.location;
    world.die(patient,location,&[],&[],&[],crate::state::DeathCause::Unknown);let before=world.players[0].body.hp;
    let kind=world.content.remedies.iter().find(|remedy|remedy.kind==a2_content::RemedyKind::QuickDraught&&remedy.heals>0).unwrap().item;
    world.add_graded(healer,kind,a2_content::making::PLAIN,1,Some(crate::ledger::Source::Birth)).unwrap();
    assert_eq!(world.use_remedy(healer,kind,a2_content::making::PLAIN,Some(patient)),Err(a2_protocol::Failure::TargetUnavailable));
    assert_eq!((world.players[0].fighting.life,world.players[0].fighting.blood,world.players[0].body.hp),(Some(a2_battle::LifeState::Dead),Some(7),before));
}

#[test]
fn a_closed_wound_does_not_kill_at_its_old_world_bleeding_deadline() {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=1;content.population.friend_count=0;content.cast.clear();
    let mut world=World::new(&content,crate::combat::tests::battle_pack(),1);let me=PlayerId(0);let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;let deep=world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8;
    let mut wound=crate::bridge::Wounding::fresh(torso,Some(deep),2,false,false,world.time,None);wound.open_until=Some(world.time.plus_minutes(1));world.add_wounding(me,wound);
    let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);setup.limits.max_ticks=1;
    let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
    world.after_fight_bleeding(me,&[],&outcome.carryover[0]);assert!(world.bleeding_out(&world.players[0]));
    let condition=world.players[0].conditions.iter().find(|held|Some(held.kind)==world.content.medicine.bleeding_out).unwrap().clone();world.time=condition.until;world.end_condition(me,condition.kind,condition.until);
    assert!(world.players[0].is_alive());assert!(!world.bleeding_out(&world.players[0]));assert!(!world.players[0].fighting.injuries[0].treated,"skin closure never completes unrelated care");
}

#[test]
fn a_later_unattributed_blood_drain_does_not_inherit_the_old_wound_source() {
    let mut world=persistence_world(2);let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;
    let deep=world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8;
    let mut wound=crate::bridge::Wounding::fresh(torso,Some(deep),2,false,false,world.time,None);wound.origin=Some(crate::bridge::WoundOrigin {source:crate::bridge::WorldDamageSource::Player(PlayerId(1)),episode:EpisodeId(0),index:0});world.add_wounding(PlayerId(0),wound);
    let mut setup=world.encounter_setup(&[PlayerId(0)],MonsterId(0),1,EpisodeId(1),0);let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}
    setup.combatants[0].start_gauges.push((world.battle.core.blood.unwrap(),world.battle.wounds[usize::from(deep)].bleed+1));
    setup.script.push(a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(world.battle.rules.upkeep_ticks+1),action:a2_battle::ScriptAction::Effect(a2_battle::ActorId(0),a2_battle::pack::Effect::Gauge {gauge:world.battle.core.blood.unwrap(),amount:a2_battle::expr::Quantity::Const(-1000),share:true,who:a2_battle::pack::Who::Target})});setup.limits.max_ticks=world.battle.rules.upkeep_ticks*3;
    let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Log);
    assert!(outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::GaugeChanged {actor:a2_battle::ActorId(0),gauge,to:1,..} if Some(gauge)==world.battle.core.blood)));
    let death=outcome.deaths.iter().find(|death|death.target==a2_battle::ActorId(0)).unwrap();assert_eq!((death.by,death.origin),(None,None));
}

#[test]
fn carried_origin_rebinds_when_its_declared_source_enters_later() {
    let world=persistence_world(1);let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=a2_battle::PartId(world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8);
    let deep=a2_battle::WoundId(world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8);
    let mut setup=world.encounter_setup(&[PlayerId(0)],MonsterId(0),1,EpisodeId(0),0);
    let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}
    let source=a2_battle::DamageOriginId(99);let entrant=a2_battle::ActorId(2);
    setup.combatants[0].injuries.push(a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:Some(source),origin_event:Some(a2_battle::EventId(9999)),bled:0,condition:a2_battle::Condition::Sound,damage:0,detached:false,care:0,part:torso,wound:Some(deep),severity:2,permanent:false,treated:false,prosthetic:None});
    setup.combatants[0].next_injury=1;setup.combatants[0].origins.push((source,Some(entrant)));setup.combatants[0].start_gauges.push((world.battle.core.blood.unwrap(),1));
    let mut spawned=setup.combatants[1].clone();spawned.id=entrant;spawned.damage_origin=Some(source);spawned.origins=vec![(source,Some(entrant))];
    setup.script.push(a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(1),action:a2_battle::ScriptAction::Spawn(Box::new(spawned))});setup.limits.max_ticks=40;
    setup.validate(&world.battle).unwrap();
    let mut engine=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Log);assert_eq!(engine.state().actors[0].wounds[0].by,None);
    let bytes=engine.snapshot();engine=a2_battle::Battle::try_restore(&world.battle,&bytes).unwrap();
    let outcome=engine.run(&mut a2_battle::Doctrine::new(&world.battle));let death=outcome.deaths.iter().find(|death|death.target==a2_battle::ActorId(0)).unwrap();
    assert_eq!((death.by,death.origin),(Some(entrant),Some(source)));
    assert!(!outcome.log.events.iter().any(|event|event.cause==Some(a2_battle::EventId(9999))));
}

#[test]
fn inherited_subtree_loss_does_not_allocate_new_injuries_on_each_admission() {
    let mut world=persistence_world(1);let me=PlayerId(0);let body=world.battle.species[world.bridge().player_species.index()].body;
    let arm=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="left-arm").unwrap() as u8;
    let hand=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="left-hand").unwrap() as u8;
    world.add_wounding(me,crate::bridge::Wounding::fresh(arm,None,3,true,true,world.time,None));let next=world.players[0].fighting.next_injury;
    for episode in 0..3 {
        let mut setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(episode),0);setup.limits.max_ticks=1;
        let engine=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Off);let actor=&engine.state().actors[0];
        assert_eq!((actor.parts[usize::from(hand)].condition,actor.parts[usize::from(hand)].injury),(a2_battle::Condition::Gone,None),"the hand shares its parent's loss without another physical injury");
        assert_eq!(actor.next_injury,next);
        let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);
        let origins=world.prepare_damage_origins(&mut setup,&[me],None,EpisodeId(episode),0);world.retain_carried_injuries(me,&outcome.carryover[0],&origins);
        assert_eq!(world.players[0].fighting.next_injury,next);assert_eq!(world.players[0].fighting.injuries.len(),1);
        world=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    }
}

#[test]
fn elapsed_clotting_admission_accepts_maximum_clock_and_tick_rate() {
    let mut world=world_with_an_actually_rescued_person();let me=PlayerId(0);let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;let cut=world.battle.wounds.iter().position(|wound|wound.name=="cut"&&wound.clots>0).unwrap() as u8;
    world.add_wounding(me,crate::bridge::Wounding::fresh(torso,Some(cut),1,false,false,world.time,None));
    std::sync::Arc::make_mut(&mut world.battle).rules.nerve_ticks_per_minute=u32::MAX;world.time=a2_base::SimTime(u32::MAX);world.queue.clear();world.decision_queue.clear();
    let actor=world.combatant(me,a2_battle::ActorId(0),false,&[]);
    assert_eq!(actor.injuries[0].bled,u16::MAX,"the bounded clot counter saturates after exact elapsed upkeep division");
}

#[test]
fn world_bleeding_checks_accept_maximum_clock_and_tick_rate() {
    let mut world=world_with_an_actually_rescued_person();let me=PlayerId(0);let mut setup=world.encounter_setup(&[me,PlayerId(1)],MonsterId(0),1,EpisodeId(1),0);setup.limits.max_ticks=1;
    let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Off);let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;let cut=world.battle.wounds.iter().position(|wound|wound.name=="cut"&&wound.clots>0&&wound.bleed>0).unwrap() as u8;
    world.add_wounding(me,crate::bridge::Wounding::fresh(torso,Some(cut),1,false,false,world.time,None));
    std::sync::Arc::make_mut(&mut world.battle).rules.nerve_ticks_per_minute=u32::MAX;world.time=a2_base::SimTime(u32::MAX);world.queue.clear();world.decision_queue.clear();
    world.after_fight_bleeding(me,&[],&outcome.carryover[0]);assert!(!world.bleeding_out(&world.players[0]),"a naturally clotted cut grants no bleeding deadline");
}

#[test]
fn stat_derived_blood_restores_exactly_and_rejects_values_above_the_admitted_maximum() {
    let mut world=world_with_an_actually_rescued_person();let blood=world.battle.core.blood.unwrap();let pack=std::sync::Arc::make_mut(&mut world.battle);let vitality=pack.gauges[pack.core.vitality.index()].max_stat.expect("vitality uses the body's attributes");pack.gauges[blood.index()].max_base=0;pack.gauges[blood.index()].max_stat=Some(vitality);world.battle_fp=world.battle.fingerprint();
    let setup=world.encounter_setup(&[PlayerId(0),PlayerId(1)],MonsterId(0),1,EpisodeId(1),0);let engine=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Off);let maximum=engine.state().actors[0].gauges[blood.index()].max;
    assert!(maximum>0);world.players[0].fighting.blood=Some(maximum);assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_ok(),"the actual admitted maximum remains legal");
    world.players[0].fighting.blood=Some(maximum.checked_add(1).unwrap());assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"malformed retained blood must be rejected before admission can clamp it");
}

#[test]
fn stat_derived_blood_rejects_a_malformed_wound_before_constructing_its_body() {
    let mut world=world_with_an_actually_rescued_person();let blood=world.battle.core.blood.unwrap();let pack=std::sync::Arc::make_mut(&mut world.battle);pack.gauges[blood.index()].max_stat=pack.gauges[pack.core.vitality.index()].max_stat;world.battle_fp=world.battle.fingerprint();
    world.add_wounding(PlayerId(0),crate::bridge::Wounding::fresh(0,Some(u8::MAX),1,false,false,world.time,None));world.players[0].fighting.injuries[0].open_until=Some(world.time);
    assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"restore rejects malformed wound identity without indexing it in the physiology probe");
}

#[test]
fn stat_derived_blood_rejects_a_malformed_prosthetic_before_constructing_its_body() {
    let mut world=world_with_an_actually_rescued_person();let blood=world.battle.core.blood.unwrap();let pack=std::sync::Arc::make_mut(&mut world.battle);pack.gauges[blood.index()].max_stat=pack.gauges[pack.core.vitality.index()].max_stat;world.battle_fp=world.battle.fingerprint();
    world.add_wounding(PlayerId(0),crate::bridge::Wounding::fresh(0,None,3,true,false,world.time,None));world.players[0].fighting.injuries[0].prosthetic=Some(ItemId(u32::MAX));
    assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"restore rejects malformed prosthetic identity without indexing it in the physiology probe");
}

#[test]
fn an_absent_blood_gauge_restores_only_its_actual_zero_measurement() {
    let mut world=world_with_an_actually_rescued_person();let blood=world.battle.core.blood.unwrap();let species=world.bridge().player_species;std::sync::Arc::make_mut(&mut world.battle).species[species.index()].gauges.retain(|gauge|*gauge!=blood);world.battle_fp=world.battle.fingerprint();
    world.players[0].fighting.blood=Some(0);assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_ok());
    world.players[0].fighting.blood=Some(1);assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"an undeclared gauge must not gain a blood supply through restoration");
}

#[test]
fn a_retained_life_state_cannot_restore_with_unmeasured_blood() {
    let mut world=persistence_world(1);world.players[0].fighting.life=Some(a2_battle::LifeState::Downed);
    assert!(World::restore(&world.content,&world.battle,&world.snapshot()).err().is_some_and(|error|error.contains("physiology")),"a missing retained blood measurement must never be refilled on admission");
}

#[test]
fn persistent_equipment_rejects_a_mount_outside_its_declared_body_slots() {
    let mut world=persistence_world(1);let me=PlayerId(0);let kind=world.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Weapon).unwrap().id;let item=world.create_item(kind,me,crate::ledger::Source::Birth);world.players[0].weapon=Some(item);
    let equipment=world.links.equipment[kind.index()].unwrap();let slot=world.battle.equipment[equipment.index()].slot;
    world.players[0].fighting.equipment.push((item,crate::fighting::EquippedMount {slot,part:Some(a2_battle::PartId(u8::MAX)),visor_open:false}));
    assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"a retained mount must belong to the person's actual body");
    let body=world.battle.species[world.bridge().player_species.index()].body;let foreign=world.battle.bodies[body.index()].parts.iter().position(|part|!part.slots.contains(&slot)).unwrap();world.players[0].fighting.equipment[0].1.part=Some(a2_battle::PartId(foreign as u8));
    assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"a retained holding part must declare the piece's exact slot");
}

#[test]
fn persisted_wound_identity_and_origin_registry_reject_malformed_state() {
    eprintln!("persistent layouts: carry={} wound={} mount={} violence={} injury={} boss={} equipped={} nerve_setup={} native_fighter={} native_carry={} combatant_setup={}",std::mem::size_of::<crate::fighting::FightingCarry>(),std::mem::size_of::<crate::bridge::Wounding>(),std::mem::size_of::<(ItemId,crate::fighting::EquippedMount)>(),std::mem::size_of::<crate::violence::ViolenceRecord>(),std::mem::size_of::<a2_battle::Injury>(),std::mem::size_of::<crate::state::BossState>(),std::mem::size_of::<a2_battle::Equipped>(),std::mem::size_of::<a2_battle::setup::NerveSetup>(),std::mem::size_of::<a2_battle::state::Fighter>(),std::mem::size_of::<a2_battle::Carryover>(),std::mem::size_of::<a2_battle::CombatantSetup>());
    let mut world=persistence_world(1);let me=PlayerId(0);
    let body=world.battle.species[world.bridge().player_species.index()].body;
    let torso=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8;
    let deep=world.battle.wounds.iter().position(|wound|wound.name=="deep-cut").unwrap() as u8;
    for _ in 0..2 {world.add_wounding(me,crate::bridge::Wounding::fresh(torso,Some(deep),2,false,false,world.time,None));}
    let mut duplicate=world.clone();duplicate.players[0].fighting.injuries[1].id=duplicate.players[0].fighting.injuries[0].id;
    let refused=World::restore(&duplicate.content,&duplicate.battle,&duplicate.snapshot()).unwrap_err();
    assert!(refused.contains("persistent injury identity")&&refused.contains(&format!("{} (0)'s injury 0 is held twice",world.player_name(me))),"the refusal names whose injury and why: {refused}");
    let mut wrong_source=world.clone();wrong_source.players[0].fighting.injuries[0].origin=Some(crate::bridge::WoundOrigin {source:crate::bridge::WorldDamageSource::Player(PlayerId(u32::MAX)),episode:EpisodeId(0),index:0});
    let refused=World::restore(&wrong_source.content,&wrong_source.battle,&wrong_source.snapshot()).unwrap_err();
    assert!(refused.contains("persistent injury identity")&&refused.contains("names an unknown origin"),"{refused}");
    let setup=world.encounter_setup(&[me],MonsterId(0),1,EpisodeId(0),0);let engine=a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Off);let mut state=engine.state().clone();state.actors[0].wounds[0].origin=Some(a2_battle::DamageOriginId(u32::MAX));
    let frame=postcard::to_extend(&state,engine.snapshot()[..40].to_vec()).unwrap();
    assert!(a2_battle::Battle::try_restore(&world.battle,&frame).err().expect("malformed origin must reject").contains("invalid state damage origin"));
    let mut state=engine.state().clone();let source=state.actors[0].damage_origin.unwrap();state.origins.iter_mut().find(|(id,_)|*id==source).unwrap().1=Some(state.actors[1].id);
    let frame=postcard::to_extend(&state,engine.snapshot()[..40].to_vec()).unwrap();
    assert!(a2_battle::Battle::try_restore(&world.battle,&frame).err().expect("altered source association must reject").contains("invalid state damage source"));
    let mut malformed=setup.clone();malformed.combatants[0].origins.push((a2_battle::DamageOriginId(u32::MAX),Some(a2_battle::ActorId(u16::MAX))));
    assert!(malformed.validate(&world.battle).unwrap_err().contains("damage origin names an absent actor"));
}

#[test]
fn rest_makes_blood_again_as_far_as_whole_and_never_for_a_pack_that_says_nothing_of_it() {
    let mut world=world_with_an_actually_rescued_person();let me=PlayerId(0);
    world.players[0].fighting.blood=Some(20);
    world.make_blood(me,480,1000);
    assert_eq!(world.players[0].fighting.blood,Some(20),"nothing said, nothing made");
    std::sync::Arc::make_mut(&mut world.content).tuning.rest_full_blood_minutes=1920;
    world.make_blood(me,480,1000);
    assert_eq!(world.players[0].fighting.blood,Some(70),"a night is a quarter of it");
    world.make_blood(me,480,2000);
    assert_eq!(world.players[0].fighting.blood,Some(170),"and half for whoever recovers twice as fast");
    world.make_blood(me,480,1000);
    assert_eq!(world.players[0].fighting.blood,Some(200),"but nobody holds more than they can");
    std::sync::Arc::make_mut(&mut world.content).tuning.rest_full_blood_minutes=0;
    let saved=World::restore(&world.content,&world.battle,&world.snapshot());
    assert!(saved.is_ok(),"and it is a world that can be saved: {:?}",saved.err());
    std::sync::Arc::make_mut(&mut world.content).tuning.rest_full_blood_minutes=1920;
    world.players[0].fighting.blood=None;world.make_blood(me,480,1000);
    assert_eq!(world.players[0].fighting.blood,None,"whoever was never hurt has nothing to make");
}
