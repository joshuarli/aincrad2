//! Campaign regressions exercise the public selection, resolution and carryover paths.
use a2_battle::{ActorId,PartId,AbilityId,Injury,Recorder,Battle,Step,ActionIntent,TargetSpec,Doctrine,CombatantSetup};
use a2_battle::pack::{Effect,Who};
use a2_battle::record::{Condition,EventKind};
use a2_battle::setup::{ScriptStep,ScriptWhen,ScriptAction};
use crate::tests::{lab,human,setup,ability};
fn named_actor(lab:&crate::lab::Lab,name:&str,id:u16,side:u8)->CombatantSetup {
    let mut actor=human(lab,id,side);let species=lab.pack.species.iter().position(|species|species.name==name).unwrap();actor.species=a2_battle::SpeciesId(species as u16);actor.body=lab.pack.species[species].body;actor.doctrine=lab.pack.species[species].doctrine;actor.equipment=lab.pack.species[species].loadout.iter().map(|&equipment|{let def=&lab.pack.equipment[equipment.index()];a2_battle::Equipped {visor_open:false,part:None,slot:def.slot,equipment,integrity:def.integrity,quality:1000,provenance:0}}).collect();actor
}
fn lord_axe_actor(lab:&crate::lab::Lab,id:u16,side:u8)->CombatantSetup {
    let mut actor=human(lab,id,side);let gear=a2_battle::EquipmentId(lab.pack.equipment.iter().position(|gear|gear.name=="lord-axe").unwrap() as u16);let def=&lab.pack.equipment[gear.index()];
    actor.equipment=vec![a2_battle::Equipped {equipment:gear,slot:def.slot,integrity:def.integrity,..actor.equipment[0]}];
    let a2_battle::pack::EquipKind::Weapon(weapon)=&def.kind else {panic!("the granting axe is a weapon")};actor.build.proficiency.push((weapon.family,1000));actor
}
fn part(lab:&crate::lab::Lab,actor:&CombatantSetup,name:&str)->PartId {PartId(lab.pack.bodies[actor.body.index()].parts.iter().position(|part|part.name==name).unwrap() as u8)}
fn loss(part:PartId)->Injury {Injury {id:a2_battle::InjuryInstanceId(u32::from(part.0)),origin:None,origin_event:None,bled:0,part,wound:None,severity:3,permanent:true,treated:true,prosthetic:None,condition:Condition::Gone,damage:0,detached:true,care:0}}
fn wait_to(battle:&mut Battle<'_>,id:ActorId)->a2_battle::ChoiceRequest {
    loop {match battle.advance() {Step::Need(request) if request.actor==id=>return request,Step::Need(request)=>{battle.submit(request.actor,ActionIntent {instance:request.view.legal.iter().find(|legal|legal.ability==battle.pack().core.wait).unwrap().instance,generation:a2_battle::SourceGeneration(0),ability:battle.pack().core.wait,targets:TargetSpec::SelfOnly,aim:None,stance:None}).unwrap();},Step::Done(_)=>panic!("fight ended before requested decision")}}
}
fn idle(lab:&mut crate::lab::Lab) {let idle=lab.pack.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap();for species in &mut lab.pack.species {species.doctrine=a2_battle::DoctrineId(idle as u16);}}
#[test]
fn audit_same_clock_weapon_grants_remain_distinct_offers() {
    let lab=lab();let mut actor=human(&lab,0,0);
    let mut second=actor.equipment[0];second.slot=a2_battle::EquipSlot(lab.pack.slots.iter().position(|slot|slot=="off-hand").unwrap() as u8);second.part=None;second.provenance=2;actor.equipment.push(second);
    let mut battle=Battle::new(&lab.pack,&setup(vec![actor,human(&lab,1,1)],1),Recorder::Off);
    let request=wait_to(&mut battle,ActorId(0));let slash=ability(&lab,"slash");
    let grants=battle.state().actors[0].abilities.iter().filter(|known|known.ability==slash&&known.via.is_some_and(|via|battle.state().actors[0].gear[usize::from(via)].usable)).count();
    assert_eq!(grants,2,"fixture needs independently held weapons");
    assert_eq!(request.view.legal.iter().filter(|choice|choice.ability==slash&&choice.target==Some(ActorId(1))).count(),2,"every usable grant needs an exact offer");
}
#[test]
fn audit_skull_splitter_rejects_leg_override_and_names_its_head() {
    let lab=lab();let attacker=lord_axe_actor(&lab,0,0);let skull=ability(&lab,"skull-splitter");let victim=human(&lab,1,1);let head=part(&lab,&victim,"head");let leg=part(&lab,&victim,"left-leg");
    let setup=setup(vec![attacker,victim],1);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Full);let request=wait_to(&mut battle,ActorId(0));
    assert!(request.view.legal.iter().filter(|choice|choice.ability==skull).any(|choice|request.view.part_choices(choice.instance,ActorId(1))==[head]));
    let bad=ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),skull,None).instance,ability:skull,targets:TargetSpec::Part {actor:ActorId(1),part:leg},aim:None,stance:None};assert!(battle.submit(ActorId(0),bad).is_err());
    let good=ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),skull,None).instance,ability:skull,targets:TargetSpec::Part {actor:ActorId(1),part:head},aim:None,stance:None};battle.submit(ActorId(0),good).unwrap();
    assert_eq!(battle.state().actors[0].clocks[0].action.unwrap().part,Some(head));
}
#[test]
fn audit_headless_target_has_no_skull_splitter_choice() {
    let lab=lab();let attacker=lord_axe_actor(&lab,0,0);let skull=ability(&lab,"skull-splitter");let victim=named_actor(&lab,"headless-gel",1,1);let setup=setup(vec![attacker,victim],2);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);let request=wait_to(&mut battle,ActorId(0));assert!(!request.view.legal.iter().any(|choice|choice.ability==skull));
}
#[test]
fn audit_bad_external_ids_reject_without_panicking() {
    let lab=lab();let setup=setup(vec![human(&lab,0,0),human(&lab,1,1)],1);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);wait_to(&mut battle,ActorId(0));
    assert!(battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:a2_battle::AbilityInstanceId(0),ability:AbilityId(u16::MAX),targets:TargetSpec::SelfOnly,aim:None,stance:None}).is_err());
    assert!(battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),lab.pack.core.wait,None).instance,ability:lab.pack.core.wait,targets:TargetSpec::SelfOnly,aim:None,stance:Some(a2_battle::StanceId(u8::MAX))}).is_err());
}
#[test]
fn audit_choices_do_not_starve_later_abilities_after_48_targets() {
    let lab=lab();let mut actors=vec![human(&lab,0,0)];actors.extend((1..=70).map(|id|human(&lab,id,1)));let setup=setup(actors,1);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Off);let request=wait_to(&mut battle,ActorId(0));assert!(request.view.legal.len()>48);assert!(request.view.legal.iter().any(|choice|choice.target==Some(ActorId(70))));
}
#[test]
fn audit_duplicate_bites_have_independent_sources_and_redundant_survival() {
    let lab=lab();let actor=named_actor(&lab,"two-headed-drake",0,0);let left=part(&lab,&actor,"left-head");let right=part(&lab,&actor,"right-head");let mut setup=setup(vec![actor,human(&lab,1,1)],1);setup.combatants[0].injuries.push(loss(left));let battle=Battle::new(&lab.pack,&setup,Recorder::Full);
    let bite=ability(&lab,"bite");let sources:Vec<_>=battle.state().actors[0].abilities.iter().filter(|known|known.ability==bite).map(|known|known.clock).collect();assert_eq!(sources,vec![Some(1),Some(2)]);assert_eq!(battle.state().actors[0].life,a2_battle::LifeState::Active);
    setup.combatants[0].injuries.push(loss(right));let battle=Battle::new(&lab.pack,&setup,Recorder::Full);assert_eq!(battle.state().actors[0].life,a2_battle::LifeState::Dead);
}
#[test]
fn audit_nonvital_neck_carries_away_vital_head_despite_part_order() {
    let lab=lab();let mut victim=human(&lab,0,0);let neck=part(&lab,&victim,"neck");assert!(neck.index()>part(&lab,&victim,"head").index());victim.injuries.push(loss(neck));let setup=setup(vec![victim,human(&lab,1,1)],1);let battle=Battle::new(&lab.pack,&setup,Recorder::Log);assert_eq!(battle.state().actors[0].life,a2_battle::LifeState::Dead);
}
#[test]
fn audit_eye_inventory_and_casting_are_independent() {
    let lab=lab();let mut victim=human(&lab,0,0);let left=part(&lab,&victim,"left-eye");let right=part(&lab,&victim,"right-eye");let vision=lab.pack.capacities.iter().position(|name|name=="vision").unwrap();let casting=lab.pack.capacities.iter().position(|name|name=="casting").unwrap();victim.injuries.push(loss(left));let mut setup=setup(vec![victim,human(&lab,1,1)],1);let battle=Battle::new(&lab.pack,&setup,Recorder::Log);assert_eq!(battle.state().actors[0].capacities[vision],500);assert_eq!(battle.state().actors[0].capacities[casting],1000);
    setup.combatants[0].injuries.push(loss(right));let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);let view=wait_to(&mut battle,ActorId(0)).view;assert_eq!(view.me.capacities[vision],0);assert!(view.enemies.iter().all(|enemy|!enemy.visible&&enemy.life.is_none()));assert!(view.anatomy.iter().all(|choice|choice.targets.iter().all(|target|target.parts.is_empty())));
}
#[test]
fn audit_carried_fracture_reenters_with_disabled_grip() {
    let lab=lab();let mut victim=human(&lab,0,0);let arm=part(&lab,&victim,"left-arm");let fracture=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="fracture").unwrap() as u8);let mut injury=loss(arm);injury.wound=Some(fracture);injury.permanent=false;injury.condition=Condition::Crippled;victim.injuries.push(injury);let setup=setup(vec![victim,human(&lab,1,1)],1);let battle=Battle::new(&lab.pack,&setup,Recorder::Log);assert_eq!(battle.state().actors[0].parts[arm.index()].condition,Condition::Crippled);assert_eq!(battle.state().actors[0].hands,1);
}
#[test]
fn audit_bandage_does_not_complete_fracture_treatment() {
    let mut lab=lab();idle(&mut lab);let mut victim=human(&lab,0,0);let arm=part(&lab,&victim,"left-arm");let wound=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="hewn-bone").unwrap() as u8);let mut injury=loss(arm);injury.wound=Some(wound);injury.condition=Condition::Crippled;injury.treated=false;injury.permanent=false;victim.injuries.push(injury);let mut setup=setup(vec![victim,human(&lab,1,1)],1);setup.limits.max_ticks=60;let bleed=lab.pack.tags.iter().position(|tag|tag=="treat:bleed").unwrap();setup.script.push(ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(0),Effect::Treat {class:a2_battle::TagId(bleed as u16),who:Who::Target})});let mut doctrine=Doctrine::new(&lab.pack);let outcome=a2_battle::resolve(&lab.pack,&setup,&mut doctrine,Recorder::Log);let injury=outcome.carryover[0].injuries.iter().find(|injury|injury.wound==Some(wound)).unwrap();assert!(!injury.treated);assert_eq!(injury.care,1);
}
#[test]
fn audit_boss_defeat_is_decisive_without_killer_and_preserves_guards() {
    let mut lab=lab();idle(&mut lab);let boss=named_actor(&lab,"illfang",1,1);let mut setup=setup(vec![human(&lab,0,0),boss,human(&lab,2,1)],1);setup.limits.max_ticks=20;setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Remove(ActorId(1))});let mut battle=Battle::new(&lab.pack,&setup,Recorder::Full);let outcome=battle.run(&mut Doctrine::new(&lab.pack));assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::TideChanged {to,..} if to>=lab.pack.rules.tempo_tide_surging)));assert_eq!(outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::BossDefeated {actor:ActorId(1),by:None,..})).count(),1);assert!(outcome.carryover[2].alive);assert_eq!(outcome.deaths[0].target,ActorId(1));
}
#[test]
fn audit_snapshots_reject_other_content_and_malformed_frames() {
    let lab=lab();let setup=setup(vec![human(&lab,0,0),human(&lab,1,1)],1);let battle=Battle::new(&lab.pack,&setup,Recorder::Log);let bytes=battle.snapshot();assert!(Battle::try_restore(&lab.pack,&bytes).is_ok());assert!(Battle::try_restore(&lab.pack,&bytes[..10]).is_err());let mut other=lab.pack.clone();other.rules.aim_penalty+=1;assert!(Battle::try_restore(&other,&bytes).is_err());
}

fn controlled(lab:&mut crate::lab::Lab)->AbilityId {
    idle(lab);let id=ability(lab,"skull-splitter");let channel=lab.pack.channels.iter().position(|channel|channel.name=="blunt").unwrap();
    let def=&mut lab.pack.abilities[id.index()];def.restricted=None;def.height=None;def.aimable=true;def.costs.clear();def.proficiency=0;def.startup=10;def.telegraph.clear();def.active=0;def.recovery=1000;def.cooldown=1000;
    let a2_battle::pack::Effect::Damage(spec)=&mut def.effects[0] else {panic!("damage")};spec.power=a2_battle::pack::Power::Fixed(8);spec.accuracy=10000;spec.channel=Some(a2_battle::ChannelId(channel as u8));spec.on_hit.clear();spec.on_contact.clear();spec.on_guard.clear();spec.local_tags.clear();id
}
fn hit_part(lab:&crate::lab::Lab,id:AbilityId,name:&str)->a2_battle::Outcome {
    let mut actor=human(lab,0,0);actor.build.abilities.push(id);let victim=human(lab,1,1);let part=part(lab,&victim,name);let mut setup=setup(vec![actor,victim],11);setup.limits.max_ticks=25;
    let mut battle=Battle::new(&lab.pack,&setup,Recorder::Full);wait_to(&mut battle,ActorId(0));battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),id,None).instance,ability:id,targets:TargetSpec::Part {actor:ActorId(1),part},aim:None,stance:None}).unwrap();battle.run(&mut Doctrine::new(&lab.pack))
}
#[test]
fn audit_local_followup_uses_actual_contact_not_a_move_name() {
    let mut lab=lab();let id=controlled(&mut lab);let hamstrung=lab.pack.statuses.iter().position(|status|status.name=="hamstrung").unwrap();let leg=lab.pack.tags.iter().position(|tag|tag=="leg").unwrap();
    let Effect::Damage(spec)=&mut lab.pack.abilities[id.index()].effects[0] else {panic!("damage")};spec.local_tags=vec![a2_battle::TagId(leg as u16)];spec.on_hit=vec![Effect::ApplyStatus {scope:a2_battle::pack::StatusScope::Body,status:a2_battle::StatusId(hamstrung as u16),ticks:100,stacks:1,who:Who::Target}];
    let hand=hit_part(&lab,id,"left-hand");assert!(!hand.log.events.iter().any(|event|matches!(event.kind,EventKind::StatusApplied {status,..} if status.index()==hamstrung)));
    let leg=hit_part(&lab,id,"left-leg");assert!(leg.log.events.iter().any(|event|matches!(event.kind,EventKind::StatusApplied {status,..} if status.index()==hamstrung)));
    let impact=&leg.impacts[0];assert!(impact.penetration>0);assert!(impact.structural>0);assert_eq!(impact.part,impact.intended_part);
}
#[test]
fn audit_row_secondary_target_must_be_in_reach() {
    let mut lab=lab();let id=controlled(&mut lab);lab.pack.abilities[id.index()].shape=a2_battle::expr::Selector::Row(0);
    let mut actor=human(&lab,0,0);actor.build.abilities.push(id);let near=human(&lab,1,1);let mut distant=human(&lab,2,1);distant.placement.band=2;let mut setup=setup(vec![actor,near,distant],3);setup.arena.bands=3;setup.limits.max_ticks=25;
    let mut battle=Battle::new(&lab.pack,&setup,Recorder::Full);wait_to(&mut battle,ActorId(0));battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),id,None).instance,ability:id,targets:TargetSpec::Actors(vec![ActorId(1)]),aim:None,stance:None}).unwrap();let outcome=battle.run(&mut Doctrine::new(&lab.pack));assert!(outcome.impacts.iter().all(|impact|impact.target!=ActorId(2)));
}
#[test]
fn audit_area_70_targets_have_distinct_rng_keys() {
    let mut lab=lab();let id=controlled(&mut lab);lab.pack.abilities[id.index()].shape=a2_battle::expr::Selector::Enemies;let mut actor=human(&lab,0,0);actor.build.abilities.push(id);let mut actors=vec![actor];actors.extend((1..=70).map(|id|human(&lab,id,1)));let mut setup=setup(actors,9);setup.limits.max_ticks=25;
    let mut battle=Battle::new(&lab.pack,&setup,Recorder::Full);wait_to(&mut battle,ActorId(0));battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),id,None).instance,ability:id,targets:TargetSpec::Actors(vec![ActorId(1)]),aim:None,stance:None}).unwrap();let outcome=battle.run(&mut Doctrine::new(&lab.pack));let mut keys:Vec<_>=outcome.trace.unwrap().records.iter().filter_map(|entry|if let a2_battle::record::Detail::Margin {stream,..}=entry.detail {Some(stream.2)} else {None}).collect();let count=keys.len();assert_eq!(count,70);keys.sort();keys.dedup();assert_eq!(keys.len(),count);
}
#[test]
fn audit_lethal_same_tick_trade_drops_the_fallen_sources_blow() {
    let mut lab=lab();let id=controlled(&mut lab);let Effect::Damage(spec)=&mut lab.pack.abilities[id.index()].effects[0] else {panic!("damage")};spec.power=a2_battle::pack::Power::Fixed(10000);
    let mut actors=vec![human(&lab,0,0),human(&lab,1,1)];for actor in &mut actors {actor.build.abilities.push(id);}let setup=setup(actors,5);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Full);
    for who in [0u16,1] {wait_to(&mut battle,ActorId(who));battle.submit(ActorId(who),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(who),id,None).instance,ability:id,targets:TargetSpec::Part {actor:ActorId(1-who),part:part(&lab,&setup.combatants[usize::from(1-who)],"torso")},aim:None,stance:None}).unwrap();}
    // The blow that resolves first kills; the fallen fighter's own due blow is dropped, not landed.
    let outcome=battle.run(&mut Doctrine::new(&lab.pack));assert_eq!(outcome.carryover.iter().filter(|actor|!actor.alive).count(),1);assert_eq!(outcome.impacts.len(),1);assert!(outcome.carryover[0].alive&&!outcome.carryover[1].alive);
}
#[test]
fn audit_tail_lost_during_startup_cancels_without_stagger() {
    let mut lab=lab();idle(&mut lab);let boss=named_actor(&lab,"illfang",0,0);let tail=part(&lab,&boss,"tail");let mut setup=setup(vec![boss,human(&lab,1,1)],1);setup.limits.max_ticks=40;
    let tag=lab.pack.tags.iter().position(|tag|tag=="tail").unwrap();setup.script.push(ScriptStep {when:ScriptWhen::At(15),action:ScriptAction::Effect(ActorId(0),Effect::Sever {part:a2_battle::TagId(tag as u16)})});
    let mut battle=Battle::new(&lab.pack,&setup,Recorder::Full);loop {let request=wait_to(&mut battle,ActorId(0));if request.view.me.clock==1 {break;}battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),lab.pack.core.wait,None).instance,ability:lab.pack.core.wait,targets:TargetSpec::SelfOnly,aim:None,stance:None}).unwrap();}
    let sweep=ability(&lab,"tail-sweep");battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),sweep,None).instance,ability:sweep,targets:TargetSpec::Actors(vec![ActorId(1)]),aim:None,stance:None}).unwrap();let outcome=battle.run(&mut Doctrine::new(&lab.pack));assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionInterrupted {ability,..} if ability==sweep)));assert!(!outcome.impacts.iter().any(|impact|impact.ability==Some(sweep)));assert!(outcome.carryover[0].injuries.iter().any(|injury|injury.part==tail&&injury.detached));
}
#[test]
fn audit_bad_snapshot_indices_are_rejected_before_execution() {
    let lab=lab();let setup=setup(vec![human(&lab,0,0),human(&lab,1,1)],1);let battle=Battle::new(&lab.pack,&setup,Recorder::Log);let mut state=battle.state().clone();state.actors[0].abilities[0].ability=AbilityId(u16::MAX);let frame=postcard::to_extend(&state,battle.snapshot()[..40].to_vec()).unwrap();assert!(Battle::try_restore(&lab.pack,&frame).is_err());
    let mut invalid=setup;invalid.combatants[0].injuries.push(loss(PartId(u8::MAX)));assert!(Battle::try_new(&lab.pack,&invalid,Recorder::Off).is_err());
}
#[test]
fn audit_inventory_is_complete_and_versioned() {
    let lab=lab();let inventory=crate::audit::inventory(&lab.pack,&lab.text);assert_eq!(inventory["schema"],2);for (name,count) in [("abilities",lab.pack.abilities.len()),("body_plans",lab.pack.bodies.len()),("species",lab.pack.species.len()),("statuses",lab.pack.statuses.len())] {assert_eq!(inventory[name].as_array().unwrap().len(),count);}
}
#[test]
fn audit_headless_alternative_sense_does_not_reveal_precise_anatomy() {
    let lab=lab();let actor=named_actor(&lab,"headless-gel",0,0);let setup=setup(vec![actor,human(&lab,1,1)],1);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);let view=wait_to(&mut battle,ActorId(0)).view;assert_eq!(view.enemies.len(),1);let enemy=&view.enemies[0];assert!(!enemy.visible);assert!(enemy.injuries.is_empty());assert!(enemy.exposed.is_empty());assert!(view.intents.is_empty());assert!(view.anatomy.iter().all(|choice|choice.targets.iter().all(|target|target.parts.is_empty())));
}
#[test]
fn audit_closed_visor_hides_eye_and_open_state_survives_carryover() {
    let mut lab=lab();idle(&mut lab);let eye=lab.pack.tag("eye").unwrap();let helm=lab.pack.equipment.iter().position(|gear|gear.name=="plate-helm").unwrap();let a2_battle::pack::EquipKind::Armor(armor)=&mut lab.pack.equipment[helm].kind else {panic!("armor")};armor.occludes=vec![eye];
    let mut attacker=human(&lab,0,0);let shot=controlled(&mut lab);attacker.build.abilities.push(shot);let mut victim=human(&lab,1,1);let left=part(&lab,&victim,"left-eye");victim.equipment.push(a2_battle::Equipped {visor_open:false,part:None,slot:lab.pack.equipment[helm].slot,equipment:a2_battle::EquipmentId(helm as u16),integrity:160,quality:1000,provenance:0});
    let mut setup=setup(vec![attacker,victim],1);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);let view=wait_to(&mut battle,ActorId(0)).view;assert!(!view.legal.iter().filter(|choice|choice.ability==shot&&choice.target==Some(ActorId(1))).any(|choice|view.part_choices(choice.instance,ActorId(1)).contains(&left)));
    setup.combatants[1].equipment.last_mut().unwrap().visor_open=true;setup.limits.max_ticks=25;let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);let view=wait_to(&mut battle,ActorId(0)).view;assert!(view.legal.iter().filter(|choice|choice.ability==shot&&choice.target==Some(ActorId(1))).any(|choice|view.part_choices(choice.instance,ActorId(1)).contains(&left)));let outcome=battle.run(&mut Doctrine::new(&lab.pack));assert!(outcome.carryover[1].equipment.iter().any(|gear|gear.equipment.index()==helm&&gear.visor_open));
}
#[test]
fn audit_giant_head_requires_reach_or_a_lowered_opening() {
    let mut lab=lab();idle(&mut lab);let attacker=lord_axe_actor(&lab,0,0);let skull=ability(&lab,"skull-splitter");let victim=named_actor(&lab,"asterius-the-taurus-king",1,1);let mut setup=setup(vec![attacker,victim],1);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);let view=wait_to(&mut battle,ActorId(0)).view;assert!(!view.legal.iter().any(|choice|choice.ability==skull));
    let prone=lab.pack.statuses.iter().position(|status|status.helpless).unwrap();setup.combatants[1].start_statuses.push((a2_battle::StatusId(prone as u16),1));let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);let view=wait_to(&mut battle,ActorId(0)).view;assert!(view.legal.iter().any(|choice|choice.ability==skull));
}
#[test]
fn audit_draw_is_a_real_two_hand_transition_and_missing_hand_prevents_it() {
    let mut lab=lab();idle(&mut lab);let boss=named_actor(&lab,"illfang",0,0);let nodachi=lab.pack.equipment.iter().position(|gear|gear.name=="lord-nodachi").or_else(||lab.pack.equipment.iter().position(|gear|gear.name=="nodachi")).unwrap();let nodachi=a2_battle::EquipmentId(nodachi as u16);let hand=part(&lab,&boss,"left-hand");let mut setup=setup(vec![boss,human(&lab,1,1)],1);setup.limits.max_ticks=5;setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),Effect::Draw {equipment:nodachi})});
    let outcome=a2_battle::resolve(&lab.pack,&setup,&mut Doctrine::new(&lab.pack),Recorder::Log);assert!(outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::WeaponDrawn {equipment,..} if equipment==nodachi)));let carried=outcome.carryover[0].equipment.iter().find(|gear|gear.equipment==nodachi).unwrap();assert!(carried.part.is_some_and(|part|lab.pack.bodies[setup.combatants[0].body.index()].parts[part.index()].name.contains("hand")));
    let mut retry=setup.clone();retry.limits.max_ticks=40;retry.script.clear();retry.combatants[0].equipment=outcome.carryover[0].equipment.clone();retry.validate(&lab.pack).unwrap();let mut entered=Battle::new(&lab.pack,&retry,Recorder::Log);let request=wait_to(&mut entered,ActorId(0));assert!(request.view.legal.iter().any(|legal|lab.pack.abilities[legal.ability.index()].name=="gengetsu"),"the drawn weapon must grant an attack after reentry");
    setup.combatants[0].injuries.push(loss(hand));let outcome=a2_battle::resolve(&lab.pack,&setup,&mut Doctrine::new(&lab.pack),Recorder::Log);assert!(!outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::WeaponDrawn {equipment,..} if equipment==nodachi)));
}
#[test]
fn audit_restricted_call_selects_the_named_head_instance() {
    let lab=lab();let attacker=lord_axe_actor(&lab,0,0);let skull=ability(&lab,"skull-splitter");let victim=named_actor(&lab,"two-headed-drake",1,1);let right=part(&lab,&victim,"right-head");let aim=lab.pack.bodies[victim.body.index()].parts[right.index()].name_tag;let setup=setup(vec![attacker,victim],1);let mut battle=Battle::new(&lab.pack,&setup,Recorder::Log);wait_to(&mut battle,ActorId(0));battle.submit(ActorId(0),ActionIntent {generation:a2_battle::SourceGeneration(0),instance:crate::tests::intent(&battle,ActorId(0),skull,None).instance,ability:skull,targets:TargetSpec::Actors(vec![ActorId(1)]),aim:Some(aim),stance:None}).unwrap();assert_eq!(battle.state().actors[0].clocks[0].action.unwrap().part,Some(right));
}
#[test]
fn audit_snapshot_script_and_duplicate_sides_reject_safely() {
    let lab=lab();let mut setup=setup(vec![human(&lab,0,0),human(&lab,1,1)],1);setup.sides.push(setup.sides[0].clone());assert!(Battle::try_new(&lab.pack,&setup,Recorder::Off).is_err());setup.sides.pop();setup.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),Effect::Trigger {ability:AbilityId(u16::MAX)})});assert!(Battle::try_new(&lab.pack,&setup,Recorder::Off).is_err());
}

#[test]
fn audit_removed_tissue_retires_bleeding_without_erasing_history() {
    let mut lab=lab();idle(&mut lab);let mut victim=human(&lab,0,0);let arm=part(&lab,&victim,"left-arm");let wound=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="hewn-bone").unwrap() as u8);let mut stump=loss(arm);stump.treated=false;victim.injuries.push(stump);
    let mut fight=setup(vec![victim,human(&lab,1,1)],1);fight.limits.max_ticks=40;let plain=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    let mut old=loss(arm);old.wound=Some(wound);old.treated=false;fight.combatants[0].injuries.push(old);let hurt=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    assert_eq!(hurt.carryover[0].blood,plain.carryover[0].blood,"removed tissue cannot add ongoing bleeding to its stump");assert!(hurt.carryover[0].injuries.iter().any(|injury|injury.wound==Some(wound)),"the prior injury remains historical evidence");
}
#[test]
fn audit_active_injuries_are_not_evicted_at_twelve() {
    let mut lab=lab();idle(&mut lab);let mut victim=human(&lab,0,0);let arm=part(&lab,&victim,"left-arm");let wound=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="fracture").unwrap() as u8);
    for index in 0..20 {victim.injuries.push(Injury {id:a2_battle::InjuryInstanceId(index),origin:None,origin_event:None,bled:0,part:arm,wound:Some(wound),severity:1,permanent:false,treated:true,prosthetic:None,condition:Condition::Crippled,damage:10,detached:false,care:u64::MAX});}
    let mut fight=setup(vec![victim,human(&lab,1,1)],1);fight.limits.max_ticks=20;let outcome=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Off);assert_eq!(outcome.carryover[0].injuries.iter().filter(|injury|injury.wound==Some(wound)).count(),20);
}
#[test]
fn audit_inorganic_tissue_rejects_an_organic_wound_effect() {
    let mut lab=lab();idle(&mut lab);let wound=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="concussion").unwrap() as u8);let head=lab.pack.tag("head").unwrap();
    for name in ["quarry-golem","dust-skeleton","walking-sapling","headless-gel"] {
        let victim=named_actor(&lab,name,1,1);let mut fight=setup(vec![human(&lab,0,0),victim],1);fight.limits.max_ticks=20;fight.script.push(ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(1),Effect::Wound {wound,part:head})});let outcome=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);assert!(!outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::WoundCreated {kind,..} if kind==wound)),"{name} has no organic brain injury mechanism");
    }
}
#[test]
fn audit_bad_items_and_duplicate_specializations_reject_at_boundary() {
    let lab=lab();let mut duplicate=setup(vec![human(&lab,0,0),human(&lab,1,1)],1);duplicate.combatants[0].build.nodes=vec![a2_battle::HeldNode {node:a2_battle::SpecNodeId(0),level:1};2];assert!(Battle::try_new(&lab.pack,&duplicate,Recorder::Off).is_err());let mut fight=setup(vec![human(&lab,0,0),human(&lab,1,1)],1);fight.combatants[0].consumables.push((a2_battle::ItemRef(u16::MAX),1));assert!(Battle::try_new(&lab.pack,&fight,Recorder::Off).is_err());
    let battle=Battle::new(&lab.pack,&setup(vec![human(&lab,0,0),human(&lab,1,1)],1),Recorder::Off);let mut state=battle.state().clone();state.actors[0].items.push((a2_battle::ItemRef(u16::MAX),1,0));let frame=postcard::to_extend(&state,battle.snapshot()[..40].to_vec()).unwrap();assert!(Battle::try_restore(&lab.pack,&frame).is_err());
}

#[test]
fn audit_focus_order_selects_an_exact_live_part() {
    use a2_battle::Decider;
    let lab=lab();let scenario=lab.scenario("boss-floor1-tail").unwrap();let cell=scenario.cells().remove(0);let instance=scenario.instantiate(&lab.pack,1,&cell);
    let raider=instance.actors.iter().find(|(name,_)|name.starts_with("raider")).unwrap().1;
    let lord=instance.actors.iter().find(|(name,_)|name=="illfang").unwrap().1;
    let mut battle=Battle::new(&lab.pack,&instance.setup,Recorder::Off);
    for _ in 0..20 {
        let request=wait_to(&mut battle,raider);let intent=Doctrine::new(&lab.pack).choose(&request.view);
        if intent.aim==lab.pack.tag("tail") && intent.aim.is_some() {
            let TargetSpec::Part {actor,part}=intent.targets else {panic!("a called tail must select its offered instance")};assert_eq!(actor,lord);
            assert!(request.view.part_choices(intent.instance,lord).contains(&part));
            let body=instance.setup.combatants.iter().find(|actor|actor.id==lord).unwrap().body;
            assert_eq!(lab.pack.bodies[body.index()].parts[part.index()].name,"tail");return;
        }
        battle.submit(raider,intent).unwrap();
    }
    panic!("the tail order never selected its live target");
}

#[test]
fn audit_prosthetic_retires_old_tissue_injury_without_erasing_history() {
    let mut lab=lab();idle(&mut lab);let mut victim=human(&lab,0,0);let hand=part(&lab,&victim,"left-hand");let prosthetic=a2_battle::ProstheticId(lab.pack.prosthetics.iter().position(|made|made.name=="iron-hand").unwrap() as u8);
    let wound=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="hewn-bone").unwrap() as u8);
    let mut old=loss(hand);old.wound=Some(wound);old.treated=false;victim.injuries.push(old);
    let mut made=loss(hand);made.prosthetic=Some(prosthetic);victim.injuries.push(made);
    let mut fight=setup(vec![victim,human(&lab,1,1)],1);fight.limits.max_ticks=40;
    let blood=lab.pack.core.blood.unwrap();let grip=lab.pack.core.grip.unwrap();let battle=Battle::new(&lab.pack,&fight,Recorder::Log);let initial=battle.state().actors[0].gauges[blood.index()].cur;
    // The hand contributes its authored 600 grip, alongside the uninjured hand's 1000.
    assert_eq!(battle.state().actors[0].capacities[grip.index()],1600);
    fight.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),Effect::Wound {wound,part:lab.pack.tag("hand").unwrap()})});
    let outcome=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    assert_eq!(outcome.carryover[0].blood,initial);assert!(!outcome.log.events.iter().any(|event|matches!(event.kind,EventKind::WoundCreated {part,..} if part==hand)));
    assert!(outcome.carryover[0].injuries.iter().any(|injury|injury.wound==Some(wound)),"replacement preserves the old injury as history");
}

#[test]
fn audit_maximum_parts_and_sources_work_and_excess_rejects() {
    let mut lab=lab();let actor=human(&lab,0,0);let species=actor.species;let body=actor.body;
    lab.pack.species[species.index()].sources=(0..256).map(|i|format!("source-{i}")).collect();
    let extra=lab.pack.bodies[body.index()].parts.last().unwrap().clone();lab.pack.bodies[body.index()].parts.resize(64,extra.clone());
    let fight=setup(vec![actor,human(&lab,1,1)],1);let battle=Battle::try_new(&lab.pack,&fight,Recorder::Off).unwrap();assert_eq!(battle.state().actors[0].parts.len(),64);assert_eq!(battle.state().actors[0].clocks.len(),256);Battle::try_restore(&lab.pack,&battle.snapshot()).unwrap();
    lab.pack.species[species.index()].sources.push("overflow".into());assert!(Battle::try_new(&lab.pack,&fight,Recorder::Off).is_err());lab.pack.species[species.index()].sources.pop();
    lab.pack.bodies[body.index()].parts.push(extra);assert!(Battle::try_new(&lab.pack,&fight,Recorder::Off).is_err());
}

#[test]
fn audit_one_many_and_multihead_eyes_are_finite_across_reentry() {
    let mut lab=lab();idle(&mut lab);let human_species=human(&lab,0,0).species;lab.pack.species[human_species.index()].sources=vec!["body".into(),"left".into(),"right".into()];
    let eye=lab.pack.tag("eye").unwrap();let vision=lab.pack.capacities.iter().position(|capacity|capacity=="vision").unwrap();let lost=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="lost-eye").unwrap() as u8);
    for name in ["cyclops","insect","spider","two-headed-drake"] {
        let body=a2_battle::BodyPlanId(lab.pack.bodies.iter().position(|body|body.name==name).unwrap() as u16);let organs=lab.pack.bodies[body.index()].parts.iter().filter(|part|part.tags.contains(&eye)).count();assert!(organs>0);
        let mut victim=human(&lab,0,0);victim.body=body;let mut fight=setup(vec![victim,human(&lab,1,1)],1);fight.limits.max_ticks=10;
        for tick in 0..organs+2 {fight.script.push(ScriptStep {when:ScriptWhen::At(tick as u32),action:ScriptAction::Effect(ActorId(0),Effect::Wound {wound:lost,part:eye})});}
        let outcome=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
        assert_eq!(outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::WoundCreated {target:ActorId(0),kind,..} if kind==lost)).count(),organs,"{name} must not grow extra lost eyes");
        let carry=outcome.carryover.iter().find(|carry|carry.actor==ActorId(0)).unwrap();assert!(carry.alive);fight.script.clear();fight.combatants[0].injuries=carry.injuries.clone();
        let entered=Battle::new(&lab.pack,&fight,Recorder::Off);assert_eq!(entered.state().actors[0].capacities[vision],0,"{name} cannot regain sight on reentry");assert_eq!(Battle::try_restore(&lab.pack,&entered.snapshot()).unwrap().snapshot(),entered.snapshot());
    }
}

#[test]
fn audit_fists_require_a_surviving_free_mounted_hand() {
    let lab=lab();let punch=ability(&lab,"punch");
    for lost in [0usize,1,2] {
        let mut actor=human(&lab,0,0);actor.equipment.clear();
        let hands=[part(&lab,&actor,"left-hand"),part(&lab,&actor,"right-hand")];
        actor.injuries.extend(hands[..lost].iter().copied().map(loss));
        let mut battle=Battle::new(&lab.pack,&setup(vec![actor,human(&lab,1,1)],5),Recorder::Off);
        let request=wait_to(&mut battle,ActorId(0));
        let offers:Vec<_>=request.view.legal.iter().filter(|choice|choice.ability==punch&&choice.target==Some(ActorId(1))).collect();
        assert_eq!(offers.len(),2-lost,"each surviving free hand supplies its own punch");
        for offer in offers {assert!(offer.source.part.is_some_and(|part|hands[lost..].contains(&part)));assert_eq!(offer.source.hands,1);}
    }
}
#[test]
fn audit_gel_pseudopod_is_a_handless_source_and_loss_retires_it() {
    let lab=lab();let lash=ability(&lab,"pseudopod-lash");let punch=ability(&lab,"punch");
    for removed in [false,true] {
        let mut actor=named_actor(&lab,"headless-gel",0,0);let pseudopod=part(&lab,&actor,"pseudopod");
        if removed {actor.injuries.push(loss(pseudopod));}
        let mut battle=Battle::new(&lab.pack,&setup(vec![actor,human(&lab,1,1)],5),Recorder::Off);
        let request=wait_to(&mut battle,ActorId(0));assert!(!request.view.legal.iter().any(|choice|choice.ability==punch));
        let offers:Vec<_>=request.view.legal.iter().filter(|choice|choice.ability==lash).collect();assert_eq!(!offers.is_empty(),!removed);
        for offer in offers {assert_eq!(offer.source.part,Some(pseudopod));assert!(offer.source.hands==0);}
    }
}

#[test]
fn audit_fist_cannot_borrow_the_other_hands_grip() {
    let mut lab=lab();let punch=ability(&lab,"punch");
    let wound=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name=="scarred-hand").unwrap() as u8);
    lab.pack.wounds[wound.index()].penalty=1000;
    let mut actor=human(&lab,0,0);actor.equipment.clear();let left=part(&lab,&actor,"left-hand");let right=part(&lab,&actor,"right-hand");
    let mut injury=loss(left);injury.wound=Some(wound);injury.condition=Condition::Sound;injury.detached=false;actor.injuries.push(injury);
    let mut battle=Battle::new(&lab.pack,&setup(vec![actor,human(&lab,1,1)],5),Recorder::Off);
    let request=wait_to(&mut battle,ActorId(0));let offers:Vec<_>=request.view.legal.iter().filter(|choice|choice.ability==punch&&choice.target==Some(ActorId(1))).collect();
    assert_eq!(offers.len(),1);assert_eq!(offers[0].source.part,Some(right));assert_eq!(offers[0].source.hands,1);
}

#[test]
fn audit_giant_brain_control_stops_its_actual_arm_weapon() {
    let mut lab=lab();idle(&mut lab);let giant=a2_battle::BodyPlanId(lab.pack.bodies.iter().position(|body|body.name=="giant").unwrap() as u16);
    let head=a2_battle::PartId(lab.pack.bodies[giant.index()].parts.iter().position(|part|part.name=="head").unwrap() as u8);
    assert_eq!(lab.pack.bodies[giant.index()].parts[head.index()].source,Some(0));
    for part in &mut lab.pack.bodies[giant.index()].parts {part.weight=if part.name=="head" {100}else{0};}
    let stunned=a2_battle::StatusId(lab.pack.statuses.iter().position(|status|status.name=="stunned").unwrap() as u16);
    let swing=a2_battle::DoctrineId(lab.pack.doctrines.iter().position(|doctrine|doctrine.name=="swing").unwrap() as u16);
    let axe=lord_axe_actor(&lab,0,0);let mut attacker=named_actor(&lab,"asterius-the-taurus-king",0,0);attacker.equipment=axe.equipment;attacker.build.proficiency=axe.build.proficiency;attacker.doctrine=swing;
    let arm=part(&lab,&attacker,"right-arm");let mut fight=setup(vec![attacker,human(&lab,1,1)],7);fight.limits.max_ticks=80;
    let ready=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    assert!(ready.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionStarted {actor:ActorId(0),target:Some(ActorId(1)),source,..} if source.part==Some(arm))),"a real arm weapon must act without control");
    let channel=a2_battle::ChannelId(lab.pack.channels.iter().position(|channel|channel.name=="blunt").unwrap() as u8);
    fight.script.push(ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),Effect::Damage(a2_battle::pack::DamageSpec {power:a2_battle::pack::Power::Fixed(8),scale:1000,accuracy:10000,channel:Some(channel),penetration:1000,unavoidable:false,guard_damage:0,local_tags:Vec::new(),local_tissues:Vec::new(),on_hit:Vec::new(),on_contact:vec![Effect::ApplyStatus {status:stunned,ticks:100,stacks:1,who:Who::Target,scope:a2_battle::pack::StatusScope::Contact}],on_guard:Vec::new(),on_miss:Vec::new()}))});
    let controlled=a2_battle::resolve(&lab.pack,&fight,&mut Doctrine::new(&lab.pack),Recorder::Log);
    assert!(controlled.log.events.iter().any(|event|matches!(event.kind,EventKind::StatusApplied {scope:a2_battle::state::ControlScope::Part(part),..} if part==head)),"control must bind actual head contact");
    assert!(!controlled.log.events.iter().any(|event|matches!(event.kind,EventKind::ActionStarted {actor:ActorId(0),target:Some(ActorId(1)),..})),"head dependency must stop the arm action while control lasts");
    assert!(controlled.carryover[0].alive);
}

fn material_wound_case(lab:&crate::lab::Lab,victim:CombatantSetup,part_name:&str,wound_name:&str,term:Option<&str>)->a2_battle::Outcome {
    let contact=part(lab,&victim,part_name);let tag=lab.pack.tag(part_name).unwrap();let wound=a2_battle::WoundId(lab.pack.wounds.iter().position(|wound|wound.name==wound_name).unwrap() as u8);
    let mut fight=setup(vec![human(lab,0,0),victim],11);fight.limits.max_ticks=65;
    fight.script.push(ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(1),Effect::Wound {wound,part:tag})});
    let mut battle=Battle::new(&lab.pack,&fight,Recorder::Log);let initial_blood=battle.state().actors[1].gauges[lab.pack.core.blood.unwrap().index()].cur;let outcome=battle.run(&mut Doctrine::new(&lab.pack));
    let created:Vec<_>=outcome.log.events.iter().enumerate().filter(|(_,event)|matches!(event.kind,EventKind::WoundCreated {target:ActorId(1),part,kind,..} if part==contact&&kind==wound)).collect();
    let carried:Vec<_>=outcome.carryover[1].injuries.iter().filter(|injury|injury.part==contact&&injury.wound==Some(wound)).collect();
    assert_eq!(created.len(),usize::from(term.is_some()),"{wound_name} eligibility at {part_name}");assert_eq!(carried.len(),created.len(),"retained injury agrees with the actual wound event");
    if let Some(term)=term {
        let (index,event)=created[0];assert!(carried[0].origin_event.is_some_and(|origin|outcome.log.get(origin).is_some()),"the retained material injury has a recorded origin");
        let dossier=a2_battle_text::Dossier::default();let reading=a2_battle_text::reading::Reading::new(a2_battle_text::reading::Source {pack:&lab.pack,text:&lab.text,setup:&fight,dossier:&dossier,log:&outcome.log,trace:None});
        let beat=&reading.beats[reading.owner[index].expect("the wound event has a narration beat") as usize];let mut narrator=a2_battle_text::Narrator::new(&reading,a2_battle_text::reading::Viewpoint::Omniscient);
        let saying=a2_battle_text::narrate::Saying {beat:beat.id,evidence:vec![event.id],storylet:None,essential:true};
        let (sentence,_)=narrator.realize("wound-created",&beat.features,index,saying).expect("a real material injury has a truthful injury sentence");
        assert!(sentence.text.contains(term),"{} must name {term}",sentence.text);assert!(sentence.text.contains(&part_name.replace('-'," ")),"{} must name the actual contacted part",sentence.text);assert!(sentence.evidence.contains(&event.id));
        if lab.pack.wounds[wound.index()].bleed>0 {assert!(outcome.carryover[1].blood<initial_blood,"blood-bearing injury actually bleeds");}else{assert_eq!(outcome.carryover[1].blood,initial_blood,"a nonbleeding injury does not invent blood loss");}
    }else{assert_eq!(outcome.carryover[1].blood,initial_blood,"an ineligible wound causes no bleeding");}
    outcome
}

#[test]
fn audit_plant_vines_burn_without_bones_and_calcification_permits_a_true_fracture() {
    let mut lab=lab();idle(&mut lab);
    for wound in ["fracture","cut"] {material_wound_case(&lab,named_actor(&lab,"walking-sapling",1,1),"left-vine",wound,None);}
    material_wound_case(&lab,named_actor(&lab,"walking-sapling",1,1),"left-vine","burn",Some("burn"));
    let vine=named_actor(&lab,"walking-sapling",1,1);let left=part(&lab,&vine,"left-vine");let bone=lab.pack.tag("bone").unwrap();lab.pack.bodies[vine.body.index()].parts[left.index()].tissues.push(bone);
    material_wound_case(&lab,vine,"left-vine","fracture",Some("broken bone"));
}

#[test]
fn audit_gel_pseudopod_material_rejects_organic_injuries_and_names_its_real_burn() {
    let mut lab=lab();idle(&mut lab);let gel=named_actor(&lab,"headless-gel",1,1);let pseudopod=part(&lab,&gel,"pseudopod");
    let definition=&lab.pack.bodies[gel.body.index()].parts[pseudopod.index()];
    assert!(definition.tags.contains(&lab.pack.tag("limb").unwrap()),"the actual contacted pseudopod satisfies the limb role required by fracture and sprain");
    assert!(definition.tissues.contains(&lab.pack.tag("gel").unwrap()));
    for absent in ["bone","blood","tendon"] {assert!(!definition.tissues.contains(&lab.pack.tag(absent).unwrap()),"the pseudopod does not invent {absent}");}
    for wound in ["fracture","cut","sprain"] {
        let rejected=material_wound_case(&lab,gel.clone(),"pseudopod",wound,None);
        assert!(!rejected.log.events.iter().any(|event|matches!(event.kind,EventKind::WoundCreated {target:ActorId(1),..})),"an ineligible {wound} does not substitute another injury");
        assert!(rejected.carryover[1].injuries.is_empty());
    }
    let burned=material_wound_case(&lab,gel,"pseudopod","burn",Some("burn"));
    assert_eq!(burned.carryover[1].injuries.len(),1);
    assert_eq!(burned.log.events.iter().filter(|event|matches!(event.kind,EventKind::WoundCreated {target:ActorId(1),..})).count(),1);
}

#[test]
fn audit_bony_wing_chitin_wing_and_carapace_use_their_actual_injury_material() {
    let mut lab=lab();idle(&mut lab);
    let bird_name=lab.pack.species.iter().find(|species|lab.pack.bodies[species.body.index()].name=="bird").unwrap().name.clone();
    material_wound_case(&lab,named_actor(&lab,&bird_name,1,1),"left-wing","fracture",Some("broken bone"));
    material_wound_case(&lab,named_actor(&lab,"tomb-beetle",1,1),"left-wing","fracture",None);
    material_wound_case(&lab,named_actor(&lab,"tomb-beetle",1,1),"left-wing","bruise",Some("bruise"));
    material_wound_case(&lab,named_actor(&lab,"tomb-beetle",1,1),"thorax","fracture",None);
    material_wound_case(&lab,named_actor(&lab,"tomb-beetle",1,1),"thorax","bruise",Some("bruise"));
}

#[test]
fn audit_bone_only_and_flesh_bearing_undead_do_not_share_wound_or_blood_rules() {
    let mut lab=lab();idle(&mut lab);
    material_wound_case(&lab,named_actor(&lab,"dust-skeleton",1,1),"left-arm","fracture",Some("broken bone"));
    material_wound_case(&lab,named_actor(&lab,"dust-skeleton",1,1),"left-arm","cut",None);
    // The second subtype deliberately authors retained flesh and blood; its name does not supply those tissues.
    let skeleton=named_actor(&lab,"dust-skeleton",1,1);let mut definition=lab.pack.species[skeleton.species.index()].clone();definition.name="flesh-bearing-undead-fixture".into();definition.body=human(&lab,1,1).body;let species=a2_battle::SpeciesId(lab.pack.species.len() as u16);lab.pack.species.push(definition);
    let mut fleshy=skeleton;fleshy.species=species;fleshy.body=lab.pack.species[species.index()].body;
    material_wound_case(&lab,fleshy,"left-arm","cut",Some("shallow cut"));
}
#[test]
fn a_hamstring_cut_is_aimed_at_the_leg() {
    let lab=lab();let leg=lab.pack.tags.iter().position(|tag|tag=="leg").unwrap();
    let id=ability(&lab,"hamstring");
    let Effect::Damage(spec)=&lab.pack.abilities[id.index()].effects[0] else {panic!("damage")};
    assert_eq!(spec.local_tags,vec![a2_battle::TagId(leg as u16)],"a hamstring cut lands on a leg, never an eye");
}
