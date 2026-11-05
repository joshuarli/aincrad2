use super::*;
use a2_content::runtime::TraitName;

fn world()->World {
    world_with_population(3)
}
fn world_with_population(count:u16)->World {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    static CONTENT:std::sync::OnceLock<a2_content::Content>=std::sync::OnceLock::new();
    let mut content=CONTENT.get_or_init(||a2_cardinal::compile(&root).expect("world content compiles")).clone();
    content.population.count=count;content.population.friend_count=0;content.cast.clear();
    let battle=crate::combat::tests::battle_pack();
    let mut world=World::new(&content,battle,9);
    let field=content.locations.iter().find(|location|!location.safe).expect("a field").id;
    for player in &mut world.players {player.body.location=field;player.policy.fights=a2_protocol::FightMode::Habit;}
    world
}

fn evil(world:&mut World,person:PlayerId) {let kind=world.content.runtime.trait_kind(TraitName::Evil).unwrap();world.players[person.index()].sheet.hold(kind,1);}

#[test]
fn ordinary_people_cannot_attack_without_a_subjective_trigger() {
    let mut world=world();let before=world.snapshot();
    assert_eq!(world.attack_player(PlayerId(0),PlayerId(1),AttackSituation::Vengeance),Err(Failure::InvalidParams));
    assert_eq!(world.snapshot(),before);
}

#[test]
fn safe_places_reject_attacks_even_for_the_innately_evil() {
    let mut world=world();evil(&mut world,PlayerId(0));
    let town=world.content.locations.iter().find(|location|location.safe).unwrap().id;
    for player in &mut world.players {player.body.location=town;}
    let before=world.snapshot();
    assert_eq!(world.attack_player(PlayerId(0),PlayerId(1),AttackSituation::Evil),Err(Failure::NotAllowedHere));
    assert_eq!(world.snapshot(),before);
}

#[test]
fn an_agreed_first_blood_duel_leaves_real_harm_and_no_mark() {
    let mut world=world();let at=world.players[0].body.location;
    let window=Window {start:world.time,end:world.time.plus_minutes(60)};
    world.propose_duel(PlayerId(0),PlayerId(1),DuelTerms::FirstBlood,false,at,&window,None).unwrap();
    let id=CommitmentId(0);world.standing.commitments.get_mut(id.index()).expect("commitment remains mutable").phase=CPhase::Open;
    let before:Vec<_>=world.players.iter().map(|player|player.body.hp).collect();
    world.settle_duel(id);
    assert_eq!(world.violence.fights.len(),1);
    assert!(world.players.iter().take(2).enumerate().any(|(index,player)|player.body.hp<before[index]));
    assert!(world.players.iter().all(|player|player.renown.mark==Mark::Clear));
    assert_eq!(world.standing.commitments.get(id.index()).expect("commitment ID is valid").phase,CPhase::Closed);
    let regard=|from:usize,to:u32|world.players[from].relations.iter().find(|tie|tie.to==PlayerId(to)).map_or(0,|tie|tie.affinity.get());
    assert!(regard(0,1)>0&&regard(1,0)>0,"a duel fought out settles the quarrel behind it, both ways");
    let record=world.fights.last().unwrap();assert_eq!(record.resolve(&world.battle,a2_battle::Recorder::Off).state_digest,record.digest);
}

#[test]
fn a_duel_won_is_worth_the_losers_name_but_not_the_duels_they_have_won() {
    let mut world=world();
    let kind=world.content.runtime.fact(FactName::Deed).unwrap();
    let duel_won=world.content.deeds.iter().find(|deed|deed.name=="duel-won").unwrap().id;
    let other=world.content.deeds.iter().find(|deed|deed.name!="duel-won"&&deed.weight>0).unwrap().id;
    let now=world.time;
    let held=|deed:a2_base::ids::DeedKindId,value|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:1,b:u32::from(deed.0)},value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:now,contested:false};
    world.players[0].beliefs.retain(|belief|belief.key.kind!=kind);
    world.players[0].beliefs.push(held(duel_won,1_000_000));world.players[0].beliefs.sort_by_key(|belief|belief.key);
    let event=world.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},world.players[0].body.location);
    world.duel_deed(event,PlayerId(0),PlayerId(1),DuelTerms::FirstBlood,false,&[]);
    assert_eq!(world.players[0].renown.deeds[duel_won.index()],1,"a rival's own duel wins add nothing to beating them");
    world.players[0].beliefs.push(held(other,1_000_000));world.players[0].beliefs.sort_by_key(|belief|belief.key);
    world.duel_deed(event,PlayerId(0),PlayerId(1),DuelTerms::FirstBlood,false,&[]);
    assert!(world.players[0].renown.deeds[duel_won.index()]>2,"their other deeds still make a win over them worth more");
}

#[test]
fn a_refused_public_challenge_records_the_terms_it_was_made_on() {
    for terms in [DuelTerms::FirstBlood,DuelTerms::Half] {
        let mut world=world();let at=world.players[0].body.location;
        let window=Window {start:world.time,end:world.time.plus_minutes(60)};
        world.propose_duel(PlayerId(0),PlayerId(1),terms,true,at,&window,None).unwrap();
        world.refused_duel(CommitmentId(0));
        let refused=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="duel-refused").expect("an equal's public challenge is refused in the open");
        assert_eq!((refused.actors.clone(),refused.value),(vec![PlayerId(1),PlayerId(0)],terms.value()));
    }
}

#[test]
fn delayed_bleed_keeps_original_law_context_and_only_teaches_joint_witnesses() {
    for dead_source in [false,true] {
        let mut world=world_with_population(4);let (killer,victim,current,unbriefed)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3));
        let field=world.players[0].body.location;let remote=world.content.locations.iter().find(|location|location.id!=field).unwrap().id;
        world.players[unbriefed.index()].body.location=remote;evil(&mut world,killer);evil(&mut world,current);
        let pack=std::sync::Arc::make_mut(&mut world.battle);
        for wound in &mut pack.wounds {if wound.name=="deep-cut" {wound.channels.clear();wound.part_tags.clear();wound.depth_min=0;wound.depth_max=1000;} else {wound.depth_min=10000;wound.depth_max=10000;}}
        world.battle_fp=world.battle.fingerprint();world.setup_external(killer,0).unwrap();world.players[killer.index()].policy.fights=a2_protocol::FightMode::ByHand;
        world.attack_player(killer,victim,AttackSituation::Evil).unwrap();
        let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);
        let first=world.violence.pending.as_mut().unwrap();for side in &mut first.battle.setup.sides {side.objective=a2_battle::Objective::FirstBlood;}first.battle.setup.combatants[1].doctrine=idle;
        finish_with_offered_choices(&mut world,true);
        assert!(world.players[victim.index()].is_alive());assert!(!world.players[victim.index()].fighting.injuries.is_empty(),"first contact actions: {:?}",world.fights[0].resolve(&world.battle,a2_battle::Recorder::Log).log.events.iter().filter(|event|matches!(event.kind,a2_battle::EventKind::ActionStarted {..}|a2_battle::EventKind::ActionResolved {..}|a2_battle::EventKind::AttackResolved {..}|a2_battle::EventKind::ActionInterrupted {..}|a2_battle::EventKind::DamageApplied {..})).take(20).collect::<Vec<_>>());
        assert_eq!(world.players[killer.index()].renown.mark,Mark::Orange);
        let source_episode=world.violence.fights[0].episode;
        world.players[killer.index()].body.location=remote;
        if dead_source {world.players[killer.index()].body.hp=0;world.die(killer,remote,&[],&[],&[],crate::state::DeathCause::Unknown);}
        let saved=world.snapshot();let restored=World::restore(&world.content,&world.battle,&saved).unwrap();assert_eq!(restored.snapshot(),saved);world=restored;
        world.players[unbriefed.index()].body.location=field;world.players[killer.index()].policy.fights=a2_protocol::FightMode::Habit;
        world.setup_external(current,1).unwrap();world.players[current.index()].policy.fights=a2_protocol::FightMode::ByHand;
        world.attack_player(current,victim,AttackSituation::Evil).unwrap();
        let pending=world.violence.pending.as_mut().unwrap();for actor in &mut pending.battle.setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}pending.battle.setup.combatants[0].start_gauges.push((world.battle.core.blood.unwrap(),1));
        finish_with_offered_choices(&mut world,false);
        assert!(!world.players[victim.index()].is_alive());assert_eq!(world.players[killer.index()].renown.mark,Mark::Red);
        assert_eq!(world.players[current.index()].renown.mark,Mark::Clear,"the current opponent caused no injury");
        let latest=world.violence.fights.last().unwrap();assert_eq!(latest.killers[0],Some(killer));assert_ne!(latest.episode,source_episode);
        let killed=world.content.runtime.fact(FactName::PlayerKilled).unwrap();let key=FactKey {kind:killed,a:victim.0,b:killer.0};
        assert!(world.knowledge_of(current,&key).is_some(),"the witness saw both the original harm and the later fall");
        assert!(world.knowledge_of(unbriefed,&key).is_none(),"seeing only the later bleed cannot reveal its hidden source");
    }
}

#[test]
fn a_party_whose_leader_is_killed_by_a_player_still_finishes_its_wait() {
    let mut world=world();let (killer,leader,follower)=(PlayerId(0),PlayerId(1),PlayerId(2));
    evil(&mut world,killer);world.setup_external(killer,0).unwrap();world.players[killer.index()].policy.fights=a2_protocol::FightMode::ByHand;
    world.join_party(leader,follower).unwrap();
    assert_eq!(world.apply(leader,a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:60}}).action_failure,None);
    assert!(world.players[follower.index()].activity.is_some());
    world.attack_player(killer,leader,AttackSituation::Evil).unwrap();
    let blood=world.battle.core.blood.unwrap();
    let pending=world.violence.pending.as_mut().unwrap();pending.battle.setup.combatants[1].start_gauges.push((blood,1));
    finish_with_offered_choices(&mut world,true);
    assert!(!world.players[leader.index()].is_alive());
    loop {
        world.run_until(SimTime(61));
        let Some(pending)=world.pending_decision() else {break};
        assert_eq!(world.submit_external(pending.player,a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:300}}).action_failure,None);
    }
    assert_eq!(world.time,SimTime(61));
    world.validate_invariants().unwrap();
}

fn finish_with_offered_choices(world:&mut World,attack:bool) {
    for _ in 0..10000 {
        if world.violence.pending.is_none() {return;}
        let waiting=world.pending_battle.take().unwrap();
        let legal=(attack.then(||waiting.view.legal.iter().find(|legal|legal.target.is_some_and(|target|waiting.view.enemy(target).is_some())&&world.battle.abilities[legal.ability.index()].effects.iter().any(|effect|matches!(effect,a2_battle::pack::Effect::Damage(_))))).flatten())
            .or_else(||attack.then(||waiting.view.legal.iter().find(|legal|world.battle.abilities[legal.ability.index()].name=="advance")).flatten())
            .or_else(||waiting.view.legal.iter().find(|legal|world.battle.abilities[legal.ability.index()].name=="wait")).expect("the controlled attacker closes distance before striking, while idle sources wait");
        let intent=a2_battle::ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:legal.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target])),aim:None,stance:None};
        world.battle_inputs.push(crate::state::BattleInput {episode:waiting.episode,index:waiting.index,actor:waiting.actor,intent});world.resume_player_violence();
    }
    panic!("the bounded player fight must finish");
}

#[test]
fn an_unprovoked_attack_counts_as_the_attackers_crime_for_the_day() {
    let mut world=world();evil(&mut world,PlayerId(0));
    let today=world.time.day();
    assert_eq!(world.crimes.attempted.get(&PlayerId(0)),None);
    world.attack_player(PlayerId(0),PlayerId(1),AttackSituation::Evil).unwrap();
    assert_eq!(world.crimes.attempted.get(&PlayerId(0)),Some(&today));
    assert_eq!(world.crimes.attempted.get(&PlayerId(1)),None);
}

#[test]
fn by_hand_player_fights_wait_without_applying_a_blow_twice() {
    let mut world=world();evil(&mut world,PlayerId(0));
    world.setup_external(PlayerId(0),0).unwrap();world.players[0].policy.fights=a2_protocol::FightMode::ByHand;
    let hp:Vec<_>=world.players.iter().map(|player|player.body.hp).collect();
    world.attack_player(PlayerId(0),PlayerId(1),AttackSituation::Evil).unwrap();
    assert!(world.pending_battle.is_some());assert!(world.violence.fights.is_empty());
    assert_eq!(world.players.iter().map(|player|player.body.hp).collect::<Vec<_>>(),hp);
    let bytes=world.snapshot();let restored=World::restore(&world.content,&world.battle,&bytes).unwrap();assert_eq!(restored.snapshot(),bytes);
    for _ in 0..10_000 {
        if world.violence.pending.is_none() {break;}
        let waiting=world.pending_battle.take().unwrap();
        let intent=a2_battle::Decider::choose(&mut a2_battle::Doctrine::new(&world.battle),&waiting.view);
        world.battle_inputs.push(crate::state::BattleInput {episode:waiting.episode,index:waiting.index,actor:waiting.actor,intent});
        world.resume_player_violence();
    }
    assert!(world.violence.pending.is_none());assert_eq!(world.violence.fights.len(),1);
}

#[test]
fn malformed_factorized_pending_offers_reject_before_world_resume() {
    let mut world=world();evil(&mut world,PlayerId(0));world.setup_external(PlayerId(0),0).unwrap();world.players[0].policy.fights=a2_protocol::FightMode::ByHand;
    world.attack_player(PlayerId(0),PlayerId(1),AttackSituation::Evil).unwrap();
    let mut corrupt=world.clone();corrupt.pending_battle.as_mut().unwrap().view.legal.sources[0].group=u32::MAX;
    assert!(World::restore(&corrupt.content,&corrupt.battle,&corrupt.snapshot()).unwrap_err().contains("pending battle view: invalid subjective battle offer layout"));
    let mut corrupt=world.clone();corrupt.pending_battle.as_mut().unwrap().actor=u16::MAX;
    assert_eq!(World::restore(&corrupt.content,&corrupt.battle,&corrupt.snapshot()).unwrap_err(),"pending battle identity violated");
    let mut corrupt=world.clone();corrupt.pending_battle.as_mut().unwrap().party[0]=PlayerId(u32::MAX);
    assert_eq!(World::restore(&corrupt.content,&corrupt.battle,&corrupt.snapshot()).unwrap_err(),"pending battle identity violated");
}

#[test]
fn a_resumed_fatal_attack_keeps_its_guilds_and_only_teaches_its_frozen_witnesses() {
    let mut world=world_with_population(4);let (victim,attacker,witness,absent)=(PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3));
    for (founder,member) in [(victim,witness),(attacker,absent)] {
        world.propose_membership(founder,member,None).unwrap();let message=*world.players[member.index()].standing.inbox.last().unwrap();world.reply(member,message,true).unwrap();
    }
    let victim_group=world.players[victim.index()].group.unwrap().group;let attacker_group=world.players[attacker.index()].group.unwrap().group;
    let remote=world.content.locations.iter().find(|location|location.id!=world.players[attacker.index()].body.location).unwrap().id;world.players[absent.index()].body.location=remote;
    evil(&mut world,attacker);world.players[victim.index()].policy.retreat_below=Permille::ZERO;world.players[victim.index()].apothecary.belt.clear();world.players[victim.index()].nerve.stress=0;
    world.setup_external(attacker,0).unwrap();world.players[attacker.index()].policy.fights=a2_protocol::FightMode::ByHand;
    world.attack_player(attacker,victim,AttackSituation::Evil).unwrap();let pending=world.violence.pending.as_ref().unwrap();
    assert_eq!(pending.groups,[Some(victim_group),Some(attacker_group)]);assert!(!pending.witnesses.contains(&absent));
    // An actual attacker-owned blow follows admission so the saved pending attack
    // retains both guild identities before the victim's body is settled.
    let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);
    world.violence.pending.as_mut().unwrap().battle.setup.combatants[0].doctrine=idle;
    let pack=std::sync::Arc::make_mut(&mut world.battle);
    for ability in &mut pack.abilities {
        for effect in &mut ability.effects {if let a2_battle::pack::Effect::Damage(hit)=effect {hit.power=a2_battle::pack::Power::Fixed(10000);hit.unavoidable=true;}}
    }
    world.battle_fp=world.battle.fingerprint();
    let bytes=world.snapshot();world=World::restore(&world.content,&world.battle,&bytes).unwrap();assert_eq!(world.snapshot(),bytes);
    finish_with_offered_choices(&mut world,true);
    assert!(world.violence.pending.is_none());assert!(!world.players[victim.index()].is_alive());assert!(world.players[victim.index()].group.is_none());
    let fact=world.content.facts.iter().find(|fact|fact.name=="guild-attacked").unwrap().id;let key=FactKey {kind:fact,a:victim_group.0,b:attacker_group.0};
    assert!(world.knowledge_of(witness,&key).is_some());assert!(world.knowledge_of(absent,&key).is_none());
    let event=world.violence.fights.last().unwrap().event;let learned=world.chronicle.iter().find(|event|event.actors.first()==Some(&witness)&&event.fact==Some(key)).unwrap();
    assert!(learned.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(event)));
}

#[test]
fn killer_cursor_is_permanent_and_orange_needs_both_time_and_restitution() {
    let mut world=world();world.mark_criminal(PlayerId(0),Mark::Orange);world.mark_criminal(PlayerId(1),Mark::Red);
    world.time=world.time.plus_minutes(u32::from(world.content.crime.penance_days)*1440+1);
    let purse=world.players[0].wallet;world.pay_sink(PlayerId(0),purse,crate::ledger::MoneySink::Goods).unwrap();world.crime_day();assert_eq!(world.players[0].renown.mark,Mark::Orange);
    world.players[0].renown.restitution=0;world.crime_day();assert_eq!(world.players[0].renown.mark,Mark::Clear);assert_eq!(world.players[1].renown.mark,Mark::Red);
}

#[test]
fn a_vengeful_attack_records_the_held_account_that_admitted_it() {
    let mut world=world();let actor=PlayerId(0);let target=PlayerId(1);let friend=PlayerId(2);let at=world.players[0].body.location;
    world.players[0].relations.push(crate::state::Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:friend,familiarity:Permille::ONE,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(400),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
    world.players[friend.index()].body.hp=0;world.die(friend,at,&[],&[],&[],crate::state::DeathCause::Unknown);world.learn_death(actor,friend);
    let key=FactKey {kind:world.content.runtime.fact(FactName::PlayerKilled).unwrap(),a:friend.0,b:target.0};
    world.learn_with_causes(actor,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Told(target),hops:1,learned:world.time,contested:false},&[]);
    let heard=world.chronicle.iter().rev().find(|event|event.fact==Some(key)&&event.actors.first()==Some(&actor)).unwrap().id;
    world.attack_player(actor,target,AttackSituation::Vengeance).unwrap();
    let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="attacked-player").unwrap();
    assert!(event.reasons.iter().any(|reason|reason.reference==ReasonRef::Belief(key.into())));
    assert!(event.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(heard)));
}

#[test]
fn a_stress_response_does_not_execute_an_unowned_attack() {
    let mut world=world();let person=PlayerId(0);let target=PlayerId(1);
    let row=world.content.nerve_entries.iter().find(|row|row.effect==a2_content::NerveEffect::Strike).unwrap().clone();
    assert!(!world.nerve_eligible(person,&row));
    world.acquaint(person,target).affinity=a2_base::Signed::new(-400);
    assert!(world.nerve_eligible(person,&row));
    let location=world.players[person.index()].body.location;
    let strain=world.content.stress_causes.iter().find(|cause|cause.name=="fight").unwrap().id;
    let event=world.record(Receipt::Broke {who:person,entry:row.id,strain},location);
    world.nerve_outcome(person,&row,event);
    assert!(world.violence.fights.is_empty());
    assert!(world.violence.strikes.is_empty());
    let town=world.content.locations.iter().find(|place|place.safe).unwrap().id;
    for player in &mut world.players {player.body.location=town;}
    assert!(!world.nerve_eligible(person,&row));
}

#[test]
fn barrier_handoff_discards_the_turn_suffix_after_combat_starts() {
    let mut world=world();world.live_encounters=true;evil(&mut world,PlayerId(0));
    world.players[0].nerve.course.support_available=false;
    let turn=a2_protocol::Turn {acts:vec![a2_protocol::Act::AttackPlayer {target:PlayerId(1),situation:AttackSituation::Evil},a2_protocol::Act::SetSupportAvailability {available:true}],action:a2_protocol::Action::FightBoss};
    let mut serial=world.clone();assert_eq!(serial.apply(PlayerId(0),turn.clone()).action_failure,None);
    let mut copy=world.company_copy_for(PlayerId(0));assert_eq!(copy.apply(PlayerId(0),turn).action_failure,None);
    let effects=copy.finish_company_work();drop(copy);world.settle_copies();world.deliver_company_effects(*effects);
    assert!(world.encounter_for(PlayerId(0)).is_some());
    assert!(world.continuations[0].is_none());
    assert!(!world.players[0].nerve.course.support_available);
    for stage in [crate::instrumentation::Stage::ResolverAction,crate::instrumentation::Stage::BossFightReady] {assert_eq!(world.tallies.count(stage),serial.tallies.count(stage));}
}

#[test]
fn live_player_attack_retains_the_same_engine_across_every_occurrence() {
    let mut world=world();world.live_encounters=true;world.queue.retain(|_,event|matches!(event,crate::state::EventKind::ConditionEnd {..}));evil(&mut world,PlayerId(0));
    world.setup_external(PlayerId(0),0).unwrap();world.players[0].policy.fights=a2_protocol::FightMode::ByHand;
    world.attack_player(PlayerId(0),PlayerId(1),AttackSituation::Evil).unwrap();
    assert!(world.violence.pending.is_none(),"live violence never installs a global waiting fight");
    assert!(world.pending_battle.is_none());assert_eq!(world.active_encounters.len(),1);
    let id=world.active_encounters[0].id;
    let setup=world.active_encounters[0].owner.setup().clone();
    let expected=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),a2_battle::Recorder::Log);
    let content=world.content.clone();let battle=world.battle.clone();
    while world.next_encounter_instant().is_some() {
        let next=world.next_encounter_instant().unwrap();world.advance_encounters_through(next,1).unwrap();
        world=World::restore(&content,&battle,&world.snapshot()).unwrap();
    }
    assert_eq!(world.violence.fights.len(),1);
    let record=world.fights.iter().find(|record|record.episode==id.episode).unwrap();
    assert_eq!(record.digest,expected.state_digest);assert_eq!(record.resolve(&battle,a2_battle::Recorder::Log).state_digest,expected.state_digest);
    assert_eq!(world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="attacked-player").count(),1);
    let settled=world.hash();assert_eq!(world.advance_encounters_through(world.time.plus_minutes(5).into(),1000).unwrap(),0);assert_eq!(world.hash(),settled);
}

#[test]
fn two_live_duels_own_disjoint_bodies_and_do_not_block_an_unrelated_actor() {
    let mut world=world_with_population(5);world.live_encounters=true;world.queue.retain(|_,event|matches!(event,crate::state::EventKind::ConditionEnd {..}));
    for pair in [[PlayerId(0),PlayerId(1)],[PlayerId(2),PlayerId(3)]] {
        let at=world.players[pair[0].index()].body.location;let window=Window {start:world.time,end:world.time.plus_minutes(60)};
        world.propose_duel(pair[0],pair[1],DuelTerms::Half,false,at,&window,None).unwrap();
        let id=CommitmentId(u32::try_from(world.standing.commitments.len()-1).unwrap());world.standing.commitments.get_mut(id.index()).expect("commitment remains mutable").phase=CPhase::Open;world.settle_duel(id);
    }
    assert_eq!(world.active_encounters.len(),2);assert!(world.violence.pending.is_none());
    let trader=PlayerId(4);let purse=world.players[trader.index()].wallet;
    let (vendor,stock)=world.content.vendors.iter().find_map(|vendor|vendor.stock.iter().find(|stock|stock.price>0&&u32::from(stock.price)<=purse&&world.content.items[stock.item.index()].kind==a2_content::ItemKind::Consumable).map(|stock|(vendor.clone(),stock.clone()))).expect("an affordable shop remedy");
    world.players[trader.index()].body.location=vendor.location;
    let before=world.players[trader.index()].larder.pantry.iter().filter(|held|held.kind==stock.item).map(|held|u32::from(held.qty)).sum::<u32>();
    let report=world.apply(trader,a2_protocol::Turn {acts:vec![a2_protocol::Act::Buy {vendor:vendor.id,item:stock.item,qty:1}],action:a2_protocol::Action::Wait {minutes:60}});
    assert!(report.action_failure.is_none());assert!(report.act_failures.is_empty());assert!(world.players[trader.index()].wallet<purse);
    let after=world.players[trader.index()].larder.pantry.iter().filter(|held|held.kind==stock.item).map(|held|u32::from(held.qty)).sum::<u32>();assert_eq!(after,before+1);
    assert_eq!(world.active_encounters.iter().filter(|encounter|!encounter.settled).count(),2);
    let mut unsliced=world.clone();unsliced.advance_encounters_through(world.time.plus_minutes(60).into(),u32::MAX).unwrap();
    while world.next_encounter_instant().is_some() {let next=world.next_encounter_instant().unwrap();world.advance_encounters_through(next,1).unwrap();}
    assert_eq!(world.snapshot(),unsliced.snapshot(),"batching preserves the complete PvP root");
    assert_eq!(world.violence.fights.len(),2);assert!(world.players[4].activity.is_some());world.validate_invariants().unwrap();
}

#[test]
fn a_live_attack_restores_bindings_when_the_attacker_has_the_higher_id() {
    let mut world=world();world.live_encounters=true;evil(&mut world,PlayerId(1));
    world.attack_player(PlayerId(1),PlayerId(0),AttackSituation::Evil).unwrap();
    let attacker=world.encounter_owners[1].unwrap();let victim=world.encounter_owners[0].unwrap();assert_eq!(attacker.id,victim.id);assert_ne!(attacker.actor,victim.actor);
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.snapshot(),world.snapshot());
    assert_eq!(restored.active_encounters[0].participants[attacker.actor.index()],PlayerId(1));assert_eq!(restored.active_encounters[0].participants[victim.actor.index()],PlayerId(0));
}
