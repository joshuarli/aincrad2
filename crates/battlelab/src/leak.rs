//! The view-leak harness: two battles that differ only in what a combatant cannot
//! observe must show that combatant byte-identical views and draw identical decisions.

use a2_battle::state::State;
use a2_battle::{ActorId, Battle, BattlePack, CombatView, Decider, Doctrine, Recorder, Setup, Step};

/// Two fights that are the same to `viewer` and different underneath.
pub struct Twin {
    pub a: Setup,
    pub b: Setup,
    pub viewer: ActorId,
    /// Hidden changes to make to the second battle's opening state.
    pub edit: fn(&BattlePack, &mut State),
}

/// A foreign hidden status or clock is not a reason to stop checking. Only the
/// viewer's own state, current sensed geometry, visible injury and timed cues can
/// establish the first observation boundary. Legal choices remain under test.
fn same_observables(a: &CombatView, b: &CombatView) -> bool {
    let observed=|others:&[a2_battle::perception::Perceived]|others.iter().map(|other| {
        let mut seen=other.clone();
        seen.postures.retain(|(_,part,_)|part.is_none_or(|part|!other.concealed.contains(&part)));
        seen.injuries.retain(|(part,_)|!other.concealed.contains(part));
        seen.exposed.retain(|part|!other.concealed.contains(part));
        seen.posture=seen.postures.iter().find(|(_,_,phase)|*phase==a2_battle::state::Phase::Startup).or_else(||seen.postures.first()).map_or(a2_battle::state::Phase::Idle,|(_,_,phase)|*phase);
        if !seen.visible {
            seen.health=0;seen.life=None;seen.posture=a2_battle::state::Phase::Idle;seen.postures.clear();seen.injuries.clear();seen.exposed.clear();seen.weapon=None;seen.armor.clear();seen.guarding=false;seen.open=false;seen.helpless=false;seen.morale=a2_battle::record::MoraleState::Steady;seen.leader=false;seen.pressed_by=0;seen.slot=0;seen.band=0;seen.distance=if seen.engaged_with_me {0}else{u8::MAX};
        }
        // Concealment masks an inventory; its true hidden part ids are not a sensed fact.
        seen.concealed.clear();
        seen
    }).collect::<Vec<_>>();
    a.now==b.now&&a.me==b.me&&a.environment==b.environment&&a.intents==b.intents&&a.facts==b.facts
        &&observed(&a.allies)==observed(&b.allies)&&observed(&a.enemies)==observed(&b.enemies)
}

/// Runs the twins in lockstep with the doctrine AI. Returns how many of the viewer's
/// decisions were compared before the fights observably diverged, or the leak.
pub fn compare(pack: &BattlePack, twin: &Twin) -> Result<usize, String> {
    let mut a = Battle::new(pack, &twin.a, Recorder::Log);
    let original=Battle::new(pack,&twin.b,Recorder::Log);let header=original.snapshot()[..40].to_vec();let mut state=original.state().clone();
    (twin.edit)(pack, &mut state);
    let mut b = Battle::restore(pack, &postcard::to_extend(&state,header).map_err(|error| error.to_string())?);
    let mut doctrine = Doctrine::new(pack);
    let mut compared = 0;
    loop {
        let (Step::Need(first), Step::Need(second)) = (a.advance(), b.advance()) else { return Ok(compared); };
        if first.actor != second.actor { return Ok(compared); }
        let (chosen_a, chosen_b) = (doctrine.choose(&first.view), doctrine.choose(&second.view));
        if first.actor == twin.viewer {
            let (bytes_a, bytes_b) = (postcard::to_allocvec(&first.view).map_err(|error| error.to_string())?, postcard::to_allocvec(&second.view).map_err(|error| error.to_string())?);
            // Decisions consume this view alone. Internal history can differ while
            // the complete subjective input remains identical, so those choices count.
            if bytes_a != bytes_b {
                if !same_observables(&first.view, &second.view) { return Ok(compared); }
                return Err(format!("at tick {} the viewer's views differ although nothing observable does:\n  a: {:?}\n  b: {:?}", first.view.now, first.view, second.view));
            }
            if chosen_a != chosen_b { return Err(format!("at tick {} identical views drew different decisions", first.view.now)); }
            compared += 1;
        }
        a.submit(first.actor, chosen_a).map_err(|reject| format!("{reject:?}"))?;
        b.submit(second.actor, chosen_b).map_err(|reject| format!("{reject:?}"))?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stowed_weapon_does_not_reveal_private_source_ordinals_in_a_visible_startup() {
        let lab=crate::tests::lab();let mut pack=lab.pack.clone();
        let shown=a2_battle::AbilityId(pack.abilities.iter().position(|ability|ability.name=="aimed-cut").unwrap() as u16);
        pack.rules.read_thresholds=vec![0,0,0];pack.abilities[shown.index()].telegraph[0].specificity=3;
        let viewer=crate::tests::human(&lab,0,0);let enemy=crate::tests::human(&lab,1,1);
        let mut stowed=pack.equipment[enemy.equipment[0].equipment.index()].clone();
        stowed.name="hidden stowed sword".into();stowed.slot=a2_battle::EquipSlot(pack.slots.iter().position(|slot|slot=="torso").unwrap() as u8);stowed.encumbrance=0;stowed.modifiers.clear();
        let stored=a2_battle::EquipmentId(pack.equipment.len() as u16);let stored_slot=stowed.slot;pack.equipment.push(stowed);
        let a=crate::tests::setup(vec![viewer,enemy],11);let mut b=a.clone();
        b.combatants[1].equipment.push(a2_battle::Equipped {equipment:stored,slot:stored_slot,part:None,visor_open:false,integrity:100,quality:1000,provenance:0});
        let observe=|fight:&a2_battle::Setup| {
            let mut battle=Battle::new(&pack,fight,Recorder::Log);
            let hidden=battle.state().actors[1].gear.iter().find(|gear|gear.def==stored);
            if let Some(hidden)=hidden {assert!(!hidden.usable&&hidden.grips==0,"the added inventory is genuinely stowed");}
            for _ in 0..8 {
                let Step::Need(request)=battle.advance() else {panic!("the fixture must reach the observed startup")};
                if request.actor==ActorId(0)&&request.view.intents.iter().any(|intent|intent.ability==Some(shown)&&intent.detail.is_some()) {return (request.view,battle.log().clone());}
                let wanted=if request.actor==ActorId(1) {shown}else {pack.core.wait};
                let legal=request.view.legal.iter().find(|choice|choice.ability==wanted).expect("the scripted visible action is offered");
                battle.submit(request.actor,a2_battle::ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:legal.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target])),aim:None,stance:None}).unwrap();
            }
            panic!("the visible cue must precede impact");
        };
        let (first,first_log)=observe(&a);let (second,second_log)=observe(&b);
        let committed=|log:&a2_battle::record::Log|log.events.iter().find_map(|event|match event.kind {a2_battle::record::EventKind::ActionStarted {actor:ActorId(1),ability,source,..} if ability==shown=>Some(source),_=>None}).unwrap();
        assert_ne!(committed(&first_log).instance,committed(&second_log).instance,"private inventory changes the authoritative stable slot");
        assert_eq!((committed(&first_log).clock,committed(&first_log).part,committed(&first_log).hands),(committed(&second_log).clock,committed(&second_log).part,committed(&second_log).hands));
        assert!(first.intents.iter().any(|intent|intent.detail.is_some()),"this checks a fully identified startup");
        let mut public_first=first.clone();let mut public_second=second.clone();for intent in &mut public_first.intents {intent.detail=None;}for intent in &mut public_second.intents {intent.detail=None;}
        assert_eq!(public_first,public_second,"the fixture differs only in the distinguished source detail");
        assert_eq!(first,second,"identical visible startups cannot disclose another actor's private inventory ordering");
    }

    #[test]
    fn a_concealed_source_clock_is_not_part_of_a_vague_cue() {
        use a2_battle::pack::{ArmorDef,EquipKind,EquipmentDef};
        let lab=crate::tests::lab();let mut pack=lab.pack.clone();let mut enemy=crate::tests::human(&lab,1,1);
        let species=pack.species.iter().position(|species|species.name=="two-headed-drake").unwrap();enemy.species=a2_battle::SpeciesId(species as u16);enemy.body=pack.species[species].body;enemy.doctrine=pack.species[species].doctrine;enemy.equipment.clear();
        let bite=a2_battle::AbilityId(pack.abilities.iter().position(|ability|ability.name=="bite").unwrap() as u16);pack.abilities[bite.index()].startup=30;pack.abilities[bite.index()].telegraph.truncate(1);pack.abilities[bite.index()].telegraph[0].specificity=1;
        let head=pack.tag("head").unwrap();let slot=a2_battle::EquipSlot(pack.slots.iter().position(|slot|slot=="torso").unwrap() as u8);let cover=a2_battle::EquipmentId(pack.equipment.len() as u16);
        pack.equipment.push(EquipmentDef {name:"source hiding cover".into(),slot,kind:EquipKind::Armor(ArmorDef {occludes:vec![head],covers:vec![(head,1000)],..ArmorDef::default()}),integrity:100,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),natural:false,mirrors:None});
        enemy.equipment.push(a2_battle::Equipped {equipment:cover,slot,part:Some(a2_battle::PartId(0)),visor_open:false,integrity:100,quality:1000,provenance:0});
        let fight=crate::tests::setup(vec![crate::tests::human(&lab,0,0),enemy],11);
        let observe=|active_clock:u8,covered:bool| {
            let mut observed_fight=fight.clone();if !covered {observed_fight.combatants[1].equipment.clear();}
            let mut battle=Battle::new(&pack,&observed_fight,Recorder::Log);
            for _ in 0..12 {
                let Step::Need(request)=battle.advance() else {panic!("the fixture reaches a concealed source cue")};
                if request.actor==ActorId(0)&&!request.view.intents.is_empty() {return request.view;}
                let wanted=if request.actor==ActorId(1)&&request.view.me.clock==active_clock {bite}else {pack.core.wait};
                let legal=request.view.legal.iter().find(|choice|choice.ability==wanted).expect("the selected head can supply its bite");
                battle.submit(request.actor,a2_battle::ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:legal.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target])),aim:None,stance:None}).unwrap();
            }
            panic!("the vague cue must precede impact");
        };
        let first=observe(1,true);let second=observe(2,true);
        assert!(first.intents.iter().all(|intent|intent.detail.is_none()&&intent.specificity==1),"the clue does not identify its emitting source");
        assert!(first.enemies[0].postures.iter().all(|(clock,_,_)|*clock==0),"both anatomical source clocks are covered");
        assert_eq!(first,second,"a vague cue cannot reveal which hidden head's clock supplied it");
        assert!(first.intents.iter().all(|intent|intent.clock.is_none()));
        let visible_first=observe(1,false);let visible_second=observe(2,false);
        assert_eq!(visible_first.intents[0].clock,Some(1));
        assert_eq!(visible_second.intents[0].clock,Some(2));
        assert_ne!(visible_first,visible_second,"visible independently acting heads remain distinguishable");
    }

    #[test]
    fn hidden_eye_and_source_changes_do_not_end_the_observation_window() {
        use a2_battle::{Condition,PartId};
        use a2_battle::perception::Perceived;
        use a2_battle::state::Phase;
        let mut a=CombatView::default();
        a.enemies.push(Perceived {id:ActorId(1),side:a2_battle::SideId(1),visible:true,concealed:vec![PartId(2)],postures:vec![(0,None,Phase::Idle),(1,Some(PartId(2)),Phase::Idle)],..Perceived::default()});
        let mut b=a.clone();
        b.enemies[0].postures[1].2=Phase::Startup;
        b.enemies[0].injuries.push((PartId(2),Condition::Gone));
        assert_ne!(a,b,"the synthetic projection contains an actual leak to detect");
        assert!(same_observables(&a,&b),"a concealed eye or source does not justify ending comparison");
        b.enemies[0].injuries.push((PartId(3),Condition::Wounded));
        assert!(!same_observables(&a,&b),"a visible injury is a legitimate observation boundary");
    }

    #[test]
    fn unseen_health_and_source_changes_are_not_observations_but_seen_death_is() {
        use a2_battle::perception::Perceived;
        use a2_battle::{LifeState,PartId};
        use a2_battle::state::Phase;
        let mut a=CombatView::default();a.enemies.push(Perceived {id:ActorId(1),side:a2_battle::SideId(1),..Perceived::default()});
        let mut b=a.clone();b.enemies[0].health=3;b.enemies[0].life=Some(LifeState::Dead);b.enemies[0].postures.push((1,Some(PartId(2)),Phase::Startup));
        assert!(same_observables(&a,&b),"blindness cannot expose true health bands or action clocks");
        a.enemies[0].visible=true;b.enemies[0].visible=true;
        assert!(!same_observables(&a,&b),"a visibly changed health or life state can end comparison");
    }

    #[test]
    fn a_covered_eye_loss_stays_private_at_the_first_viewer_decision() {
        use a2_battle::{Condition,EquipmentId,EquipSlot,Injury,InjuryInstanceId,PartId};
        use a2_battle::pack::{ArmorDef,EquipKind,EquipmentDef};
        let lab=crate::tests::lab();let mut pack=lab.pack.clone();
        let mut actor=crate::tests::human(&lab,1,1);let body=&pack.bodies[actor.body.index()];
        let eye=PartId(body.parts.iter().position(|part|part.tags.contains(&pack.tag("eye").unwrap())).unwrap() as u8);
        let head=PartId(body.parts.iter().position(|part|part.tags.contains(&pack.tag("head").unwrap())).unwrap() as u8);
        let slot=EquipSlot(pack.slots.iter().position(|slot|slot=="head").unwrap() as u8);
        let visor=EquipmentId(pack.equipment.len() as u16);
        pack.equipment.push(EquipmentDef {name:"closed test visor".into(),slot,kind:EquipKind::Armor(ArmorDef {occludes:vec![pack.tag("eye").unwrap()],covers:vec![(pack.tag("head").unwrap(),1000)],..ArmorDef::default()}),integrity:100,encumbrance:0,abilities:Vec::new(),modifiers:Vec::new(),tags:Vec::new(),natural:false,mirrors:None});
        actor.equipment.push(a2_battle::Equipped {visor_open:false,part:Some(head),slot,equipment:visor,integrity:100,quality:1000,provenance:0});
        let a=crate::tests::setup(vec![crate::tests::human(&lab,0,0),actor],11);
        let mut b=a.clone();b.combatants[1].injuries.push(Injury {id:InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:Condition::Gone,damage:0,detached:false,care:0,part:eye,wound:None,severity:0,permanent:true,treated:false,prosthetic:None});
        let twin=Twin {a,b,viewer:ActorId(0),edit:|_,_|{}};
        let mut first=Battle::new(&pack,&twin.a,Recorder::Log);let mut second=Battle::new(&pack,&twin.b,Recorder::Log);
        let (Step::Need(a),Step::Need(b))=(first.advance(),second.advance()) else {panic!("the twins reach the viewer's first choice")};
        assert_eq!(a.actor,twin.viewer);assert_eq!(a.view,b.view,"the visor hides the finite eye inventory difference");
        assert_ne!(first.log(),second.log(),"authoritative anatomy differs before that observation");
        assert!(compare(&pack,&twin).unwrap()>0,"private anatomy records do not waive the viewer comparison");
    }

    #[test]
    fn hearing_without_vision_does_not_reveal_near_or_far_target_geometry() {
        let lab=crate::tests::lab();let mut viewer=crate::tests::human(&lab,0,0);
        let eye=lab.pack.tag("eye").unwrap();
        viewer.injuries=lab.pack.bodies[viewer.body.index()].parts.iter().enumerate().filter(|(_,part)|part.tags.contains(&eye)).enumerate().map(|(injury,(part,_))|a2_battle::Injury {id:a2_battle::InjuryInstanceId(injury as u32),origin:None,origin_event:None,bled:0,condition:a2_battle::Condition::Gone,damage:0,detached:false,care:0,part:a2_battle::PartId(part as u8),wound:None,severity:0,permanent:true,treated:false,prosthetic:None}).collect();
        let mut a=crate::tests::setup(vec![viewer,crate::tests::human(&lab,1,1)],11);a.arena.bands=3;
        let mut b=a.clone();b.combatants[1].placement.band=1;
        let twin=Twin {a,b,viewer:ActorId(0),edit:|_,_|{}};
        let mut first=Battle::new(&lab.pack,&twin.a,Recorder::Log);let mut second=Battle::new(&lab.pack,&twin.b,Recorder::Log);
        let (Step::Need(a),Step::Need(b))=(first.advance(),second.advance()) else {panic!("the twins reach the viewer's first choice")};
        assert_eq!(a.actor,twin.viewer);assert_eq!(a.view,b.view,"unseen range and geometry stay unknown to the listener");
        assert_eq!(a.view.enemies.len(),1,"both distances are within hearing reach");
        assert!(!a.view.enemies[0].engaged_with_me,"no prior contact supplies exact proximity");
        let hearing=lab.pack.capacities.iter().position(|capacity|capacity=="hearing").unwrap();
        assert!(a.view.me.capacities[hearing]>0,"the fixture retains hearing");
        assert!(a.view.intents.is_empty(),"hearing with zero visual reading supplies no exact source or timing");
        assert!(compare(&lab.pack,&twin).unwrap()>0,"the listener reaches a compared choice before a legitimate contact boundary");
    }

    #[test]
    fn a_foreign_local_control_is_private_until_its_consequence_is_seen() {
        let lab=crate::tests::lab();
        let a=crate::tests::setup(vec![crate::tests::human(&lab,0,0),crate::tests::human(&lab,1,1)],11);
        let twin=Twin {b:a.clone(),a,viewer:ActorId(0),edit:|pack,state| {
            let fighter=&mut state.actors[1];let body=&pack.bodies[fighter.body.index()];
            let head=a2_battle::PartId(body.parts.iter().position(|part|part.tags.contains(&pack.tag("head").unwrap())).unwrap() as u8);
            let stunned=a2_battle::StatusId(pack.statuses.iter().position(|status|status.name=="stunned").unwrap() as u16);
            fighter.statuses.push(a2_battle::state::StatusState {scope:a2_battle::state::ControlScope::Part(head),owner:None,status:stunned,stacks:1,until:0,by:None,next_tick:0,uid:0,held:false});
            fighter.mods_dirty=true;fighter.dirty=true;
        }};
        assert!(compare(&lab.pack,&twin).unwrap()>0,"a hidden scoped status is not itself an observation boundary");
    }

    #[test]
    fn private_gauge_drift_does_not_end_comparison_before_the_viewer_chooses() {
        let lab = crate::tests::lab();
        let twin = crate::check::hidden_twin(&lab, 1).unwrap();
        let mut a = Battle::new(&lab.pack, &twin.a, Recorder::Log);
        let mut b = Battle::new(&lab.pack, &twin.b, Recorder::Log);
        let (Step::Need(first), Step::Need(second)) = (a.advance(), b.advance()) else { panic!("the twins must reach a choice") };
        assert_eq!(first.actor, twin.viewer);
        assert_eq!(first.view, second.view);
        for gauge in [lab.pack.core.poise.unwrap(), lab.pack.core.stamina.unwrap()] {
            assert_ne!(a.state().actors[1].gauges[gauge.index()].cur, b.state().actors[1].gauges[gauge.index()].cur, "private gauges still differ when the viewer chooses");
        }
        assert_ne!(a.log().events, b.log().events, "private gauge regeneration is recorded internally");
        assert!(compare(&lab.pack, &twin).unwrap() > 0, "private records cannot end comparison of identical views");
    }

    #[test]
    fn private_gauge_variations_leave_enough_choices_to_check_for_leaks() {
        let lab = crate::tests::lab();
        let seeds = 40;
        let compared: usize = (1..=seeds).map(|seed| compare(&lab.pack, &crate::check::hidden_twin(&lab, seed).unwrap()).unwrap()).sum();
        assert!(compared >= crate::bounds::LEAK_MIN_VIEWS * seeds as usize, "only {compared} choices stayed comparable across {seeds} twins");
    }

    #[test]
    fn a_fighters_own_gauge_drift_is_observable_to_them() {
        let lab = crate::tests::lab();
        let mut twin = crate::check::hidden_twin(&lab, 1).unwrap();
        twin.b = twin.a.clone();
        twin.edit = |_, _| {};
        let poise = lab.pack.core.poise.unwrap();
        twin.b.combatants.iter_mut().find(|actor| actor.id == twin.viewer).unwrap().start_gauges.push((poise, 41));
        assert_eq!(compare(&lab.pack, &twin).unwrap(), 0, "the fighter can feel their own changed poise");
    }
}
