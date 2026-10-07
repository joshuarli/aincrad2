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
    let id=CommitmentId(0);world.standing.commitments[id.index()].phase=CPhase::Open;
    let before:Vec<_>=world.players.iter().map(|player|player.body.hp).collect();
    world.settle_duel(id);
    assert_eq!(world.violence.fights.len(),1);
    assert!(world.players.iter().take(2).enumerate().any(|(index,player)|player.body.hp<before[index]));
    assert!(world.players.iter().all(|player|player.renown.mark==Mark::Clear));
    assert_eq!(world.standing.commitments[id.index()].phase,CPhase::Closed);
    let record=world.fights.last().unwrap();assert_eq!(record.resolve(&world.battle,a2_battle::Recorder::Off).state_digest,record.digest);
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
    // The fatal engine effect follows the first requested choice, so the
    // snapshot retains both guild identities before either body is settled.
    let fatal_at=world.pending_battle.as_ref().unwrap().view.now+1;let vitality=world.battle.core.vitality;let blood=world.battle.core.blood.unwrap();
    world.violence.pending.as_mut().unwrap().battle.setup.script.push(a2_battle::ScriptStep {when:a2_battle::ScriptWhen::At(fatal_at),action:a2_battle::ScriptAction::Effect(a2_battle::ActorId(0),a2_battle::pack::Effect::Repeat {times:1,effects:vec![
        a2_battle::pack::Effect::Gauge {gauge:vitality,amount:a2_battle::expr::Quantity::Const(-1000),share:true,who:a2_battle::pack::Who::Target},
        a2_battle::pack::Effect::Gauge {gauge:blood,amount:a2_battle::expr::Quantity::Const(-1000),share:true,who:a2_battle::pack::Who::Target},
    ]})});
    let bytes=world.snapshot();world=World::restore(&world.content,&world.battle,&bytes).unwrap();assert_eq!(world.snapshot(),bytes);
    for _ in 0..10_000 {
        if world.violence.pending.is_none() {break;}
        let waiting=world.pending_battle.take().unwrap();let intent=a2_battle::Decider::choose(&mut a2_battle::Doctrine::new(&world.battle),&waiting.view);
        world.battle_inputs.push(crate::state::BattleInput {episode:waiting.episode,index:waiting.index,actor:waiting.actor,intent});world.resume_player_violence();
    }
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
    world.players[0].relations.push(crate::state::Relationship {fights:0,to:friend,familiarity:Permille::ONE,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(400),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
    world.players[friend.index()].body.hp=0;world.die(friend,at,&[],&[],&[],crate::state::DeathCause::Unknown);world.learn_death(actor,friend);
    let key=FactKey {kind:world.content.runtime.fact(FactName::PlayerKilled).unwrap(),a:friend.0,b:target.0};
    world.learn_with_causes(actor,Belief {key,value:1,confidence:Permille::ONE,source:Source::Told(target),hops:1,learned:world.time,contested:false},&[]);
    let heard=world.chronicle.iter().rev().find(|event|event.fact==Some(key)&&event.actors.first()==Some(&actor)).unwrap().id;
    world.attack_player(actor,target,AttackSituation::Vengeance).unwrap();
    let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="attacked-player").unwrap();
    assert!(event.reasons.iter().any(|reason|reason.reference==ReasonRef::Belief(key.into())));
    assert!(event.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(heard)));
}

#[test]
fn a_nerve_strike_requires_a_present_provoker_and_uses_the_shared_attack_resolver() {
    let mut world=world();let person=PlayerId(0);let target=PlayerId(1);
    let row=world.content.nerve_entries.iter().find(|row|row.effect==a2_content::NerveEffect::Strike).unwrap().clone();
    assert!(!world.nerve_eligible(person,&row));
    world.acquaint(person,target).affinity=a2_base::Signed::new(-400);
    assert!(world.nerve_eligible(person,&row));
    let location=world.players[person.index()].body.location;
    let strain=world.content.stress_causes.iter().find(|cause|cause.name=="fight").unwrap().id;
    let event=world.record(Receipt::Broke {who:person,entry:row.id,strain},location);
    world.nerve_outcome(person,&row,event);
    assert_eq!(world.violence.fights.len(),1);
    assert!(matches!(world.violence.fights[0].kind,ViolenceKind::Attack {attacker,situation:AttackSituation::Break,..} if attacker==person));
    assert!(world.violence.strikes.is_empty());
    let town=world.content.locations.iter().find(|place|place.safe).unwrap().id;
    for player in &mut world.players {player.body.location=town;}
    assert!(!world.nerve_eligible(person,&row));
}
