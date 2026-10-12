#[test]
fn low_acute_response_expires_without_deleting_its_history() {
    let mut world=world(false);cross(&mut world,21);world.ease_nerve(P,100);
    assert!(!world.players[0].nerve.course.marks.is_empty());assert!(world.players[0].nerve.course.marks.iter().all(|mark|mark.until.is_some()));
    let history=world.chronicle.len();world.time=SimTime(30*1440);world.daily_nerve(P);
    assert!(world.players[0].nerve.course.marks.is_empty());assert!(world.players[0].nerve.leisure.lifestyle.is_empty());
    assert!(world.chronicle[history..].iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::NerveRecovered)));
}
#[test]
fn severe_adaptation_can_persist_after_acute_recovery() {
    let mut world=world(false);cross(&mut world,100);world.ease_nerve(P,100);world.time=SimTime(30*1440);world.daily_nerve(P);
    assert!(world.players[0].nerve.course.marks.iter().any(|mark|mark.until.is_none()));
    assert!(world.players[0].nerve.course.marks.iter().all(|mark|world.content.nerve_entries[mark.entry.index()].persistent));
}
#[test]
fn beneficial_hold_has_no_generic_mark_count_failure_penalty() {
    let mut world=world(true);let before=world.nerve_hold_odds(P);cross(&mut world,21);
    assert!(!world.players[0].nerve.course.marks.is_empty());assert!(world.nerve_hold_odds(P)>=before);
}
#[test]
fn breakdown_never_deletes_or_reorders_learned_skills() {
    let mut world=world(false);let skill=world.content.skills[1].id;world.players[0].proficiency.insert(skill,Permille::new(371));
    let before=world.players[0].proficiency.clone();let slots=world.players[0].slots.clone();
    let row=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::LoseSkill).unwrap().clone();let source=cause(&world);
    let event=world.record(Receipt::Broke {who:P,entry:row.id,strain:source},world.players[0].body.location);world.nerve_outcome(P,&row,event);
    assert_eq!(world.players[0].proficiency,before);assert_eq!(world.players[0].slots,slots);
}
#[test]
fn stress_drink_matches_one_ordinary_habit_exposure() {
    let mut stressed=world(true);let mut ordinary=stressed.clone();let habit=stressed.content.fare.as_ref().unwrap().alcohol;
    ordinary.use_habit(P,habit);let row=stressed.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::Drink).unwrap().clone();let source=cause(&stressed);
    let event=stressed.record(Receipt::Broke {who:P,entry:row.id,strain:source},stressed.players[0].body.location);stressed.nerve_outcome(P,&row,event);
    assert_eq!(stressed.habit_level(P,habit),ordinary.habit_level(P,habit));
    assert_eq!(stressed.players[0].habits,ordinary.players[0].habits);
}
#[test]
fn support_has_differentiated_recipient_provider_effects_and_refusal() {
    let mut world=world(true);friendly(&mut world);world.players[0].nerve.stress=50;world.players[1].nerve.stress=20;
    let fatigue=world.players[1].body.fatigue;world.complete_confide(P,Q).unwrap();
    assert!(world.players[0].nerve.stress<50);assert_eq!(world.players[1].nerve.stress,20);assert!(world.players[1].body.fatigue>fatigue);
    let before=world.snapshot();assert!(world.complete_confide(P,Q).is_err());assert_eq!(world.snapshot(),before);
}
#[test]
fn unowned_stress_social_outcomes_do_not_select_bystanders_or_break_groups() {
    let mut world=world(true);friendly(&mut world);let relations=world.players[0].relations.clone();let standing=world.players[0].standing.clone();
    for effect in [NerveEffect::Snap,NerveEffect::Quarrel,NerveEffect::Accuse,NerveEffect::LetDown,NerveEffect::WalkOut,NerveEffect::Cling] {
        let row=world.content.nerve_entries.iter().find(|row|row.effect==effect).unwrap().clone();let source=cause(&world);
        let event=world.record(Receipt::Broke {who:P,entry:row.id,strain:source},world.players[0].body.location);world.nerve_outcome(P,&row,event);
    }
    assert_eq!(world.players[0].relations,relations);assert_eq!(world.players[0].standing,standing);
}
#[test]
fn acquired_creature_fear_requires_accessible_evidence() {
    let mut world=world(false);world.players[0].beliefs.clear();world.players[0].fighting.injuries.clear();
    let row=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::Fear&&matches!(&world.content.traits[row.mark.index()].about,a2_content::TraitAbout::Feared(fear) if !fear.creatures.is_empty()&&fear.places.is_empty()&&fear.ground.is_empty())).unwrap().clone();
    assert!(!world.nerve_eligible(P,&row));
    for table in &mut std::sync::Arc::make_mut(&mut world.content).encounter_tables {table.groups.clear();}
    assert!(!world.nerve_eligible(P,&row));
    let monster=world.links.monster_fears.iter().position(|fears|fears.contains(&row.mark)).unwrap();
    let kind=world.content.runtime.fact(a2_content::runtime::FactName::MonsterTechnique).unwrap();
    world.learn(P,crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind,a:monster as u32,b:0},value:1,confidence:Permille::ONE,source:crate::Source::Told(Q),hops:1,learned:world.time,contested:false});
    assert!(world.nerve_eligible(P,&row));
}
#[test]
fn temporary_retrieval_impairment_retains_evidence_and_recovers_access() {
    let mut world=world(false);let kind=world.content.runtime.fact(a2_content::runtime::FactName::MonsterTechnique).unwrap();
    world.players[0].beliefs.clear();world.learn(P,crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind,a:0,b:0},value:1,confidence:Permille::ONE,source:crate::Source::Observed,hops:0,learned:world.time,contested:false});
    let retained=world.players[0].beliefs.clone();let before=world.retrieval_share(P);cross(&mut world,100);
    assert!(world.retrieval_share(P)<before);assert_eq!(world.players[0].beliefs,retained);
    let held=world.observe(P).beliefs.into_iter().find(|belief|belief.fact.kind==kind).unwrap();assert_eq!(held.retained_confidence,Permille::ONE);assert!(held.confidence<held.retained_confidence);
    // Remove the acquired response as well as acute strain: neither operation recreates any facts.
    world.players[0].nerve.course.marks.clear();world.players[0].nerve.leisure.lifestyle.clear();world.ease_nerve(P,100);
    assert_eq!(world.players[0].beliefs,retained);assert_eq!(world.retrieval_share(P),before);
}
#[test]
fn wake_support_is_loss_specific_and_does_not_clear_other_grief() {
    let mut world=world(true);friendly(&mut world);let dead=PlayerId(2);let at=world.players[0].body.location;
    let event=world.record(Receipt::Death {who:dead,cause:DeathCause::Unknown,danger:None,believed_danger:None},at);world.players[2].life=crate::Life::Dead {at:world.time,event};
    for who in [P,Q] {world.acquaint(who,dead);let tie=world.players[who.index()].relations.iter_mut().find(|tie|tie.to==dead).unwrap();tie.affinity=Signed::new(700);tie.dead=true;world.known_loss(who,dead);}
    let loss=world.players[0].nerve.course.losses[0].clone();world.players[0].nerve.course.losses.push(a2_protocol::LossStatus {deceased:Q,supported:None,..loss});
    let until=world.players[0].nerve.leisure.mourning_until;world.complete_wake(P,dead).unwrap();
    assert!(world.players[0].nerve.course.losses.iter().find(|loss|loss.deceased==dead).unwrap().supported.is_some());
    assert!(world.players[0].nerve.course.losses.iter().find(|loss|loss.deceased==Q).unwrap().supported.is_none());assert_eq!(world.players[0].nerve.leisure.mourning_until,until);
}
/// The cause edges of a loss: the death cites the fight that dealt it, and the grief and the wake that follow cite the death.
#[test]
fn a_death_in_a_fight_is_cited_by_the_grief_and_the_wake_that_follow() {
    let mut world=world(true);friendly(&mut world);let dead=PlayerId(2);let at=world.players[0].body.location;
    let fight=world.record(Receipt::FightFought {members:std::iter::once(dead).collect()},at);
    world.time=world.time.plus_minutes(1);world.players[2].body.hp=0;
    world.die(dead,at,&[],&[],&[crate::receipt::event_reason(fight)],DeathCause::Unknown);
    let crate::Life::Dead {event:death,..}=world.players[2].life else {panic!("they died");};
    let causes=|world:&World,event:EventId|world.chronicle[event.index()].reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(cause)=>Some(cause),_=>None}).collect::<Vec<_>>();
    assert_eq!(causes(&world,death),vec![fight]);
    world.time=world.time.plus_minutes(1);
    for who in [P,Q] {world.acquaint(who,dead);let tie=world.players[who.index()].relations.iter_mut().find(|tie|tie.to==dead).unwrap();tie.affinity=Signed::new(700);tie.dead=true;world.known_loss(who,dead);}
    let griefs:Vec<_>=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Grief)).map(|event|event.id).collect();
    assert_eq!(griefs.len(),2);
    for grief in griefs {assert_eq!(causes(&world,grief),vec![death],"a grief follows the death it mourns and nothing else");}
    world.complete_wake(P,dead).unwrap();
    let wake=world.chronicle.iter().rev().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::WakeKept)).unwrap().id;
    assert_eq!(causes(&world,wake),vec![death]);
}
/// A host who keeps the same wake again the same night pays and eases the guests again, but the chronicle tells it once.
#[test]
fn a_wake_kept_again_the_same_night_costs_and_eases_as_before_and_is_told_once() {
    let mut world=world(true);friendly(&mut world);let dead=PlayerId(2);let at=world.players[0].body.location;
    let death=world.record(Receipt::Death {who:dead,cause:DeathCause::Unknown,danger:None,believed_danger:None},at);world.players[2].life=crate::Life::Dead {at:world.time,event:death};world.players[2].body.hp=0;
    for who in [P,Q] {world.acquaint(who,dead);let tie=world.players[who.index()].relations.iter_mut().find(|tie|tie.to==dead).unwrap();tie.affinity=Signed::new(700);tie.dead=true;world.known_loss(who,dead);}
    let wakes=|world:&World|world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::WakeKept)).map(|event|event.id).collect::<Vec<_>>();
    let cost=u32::from(world.content.nerve.wake_cost);
    {let wallet=&mut world.players[0].wallet;world.money_initial=world.money_initial-u64::from(*wallet)+u64::from(10*cost);*wallet=10*cost;world.ledger.money_sources[crate::ledger::MoneySource::Birth as usize]=world.money_initial;}
    world.players[0].nerve.stress=90;world.players[1].nerve.stress=90;
    world.complete_wake(P,dead).unwrap();
    let (guest,purse)=(world.players[1].nerve.stress,world.players[0].wallet);
    assert!(guest<90,"the first wake eases the guest");
    world.complete_wake(P,dead).unwrap();
    assert!(world.players[1].nerve.stress<guest,"the second eases them again");
    assert_eq!(world.players[0].wallet,purse-cost,"and costs again");
    let first=wakes(&world);
    assert_eq!(first.len(),1,"but the night holds one wake of theirs for this friend");
    assert_eq!(world.players[1].nerve.course.losses[0].supported,Some(first[0]),"the loss is supported by that record");
    world.validate_invariants().unwrap();
    // The next night is another wake, and another friend's the same night is another.
    world.time=world.time.plus_minutes(1440);world.complete_wake(P,dead).unwrap();
    assert_eq!(wakes(&world).len(),2);
}
#[test]
fn support_provider_can_decline_without_a_betrayal_or_mirrored_relief() {
    let mut world=world(true);friendly(&mut world);let ties=world.players[0].relations.clone();
    world.players[1].nerve.course.support_available=false;let before=world.snapshot();
    assert!(world.complete_confide(P,Q).is_err());assert_eq!(world.snapshot(),before);assert_eq!(world.players[0].relations,ties);
}
#[test]
fn recovery_between_distinct_episodes_rearms_without_merging_their_causes() {
    let mut world=world(false);cross(&mut world,21);assert_eq!(world.players[0].nerve.course.breaks[0],1);
    world.ease_nerve(P,100);world.time=SimTime(30*1440);world.daily_nerve(P);let historical=world.chronicle.len();
    cross(&mut world,21);assert_eq!(world.players[0].nerve.course.breaks[0],2);
    assert!(world.players[0].nerve.course.marks.iter().all(|mark|mark.event.is_some_and(|event|event.index()>=historical)));
}
#[test]
fn snapshot_preserves_nonempty_evidence_loss_and_response_lifecycle_and_rejects_legacy() {
    let mut world=world(false);let dead=PlayerId(2);world.acquaint(P,dead).affinity=Signed::new(700);let at=world.players[dead.index()].body.location;
    world.players[dead.index()].body.hp=0;world.die(dead,at,&[],&[],&[],DeathCause::Unknown);world.learn_death(P,dead);cross(&mut world,21);
    let kind=world.content.runtime.fact(a2_content::runtime::FactName::MonsterTechnique).unwrap();world.learn(P,crate::Belief {learned_event:None,origin:None,evidence:Default::default(),key:crate::FactKey {kind,a:0,b:0},value:1,confidence:Permille::ONE,source:crate::Source::Observed,hops:0,learned:world.time,contested:false});
    world.players[0].nerve.course.support_available=false;
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.hash(),world.hash());assert_eq!(restored.observe(P),world.observe(P));
    let mut legacy=world.snapshot();legacy[4..8].copy_from_slice(&46u32.to_le_bytes());assert!(World::restore(&world.content,&world.battle,&legacy).unwrap_err().contains("snapshot format 46"));
}

#[test]
fn loss_overflow_keeps_eight_identities_and_anonymous_burden_without_clearing_history() {
    let mut world=world(true);let at=world.players[0].body.location;
    for raw in 1..=10 {let dead=PlayerId(raw);if dead.index()>=world.players.len() {let mut player=world.players[1].clone();player.id=dead;world.players.push(player);}
        let event=world.record(Receipt::Death {who:dead,cause:DeathCause::Unknown,danger:None,believed_danger:None},at);world.players[dead.index()].life=crate::Life::Dead {at:world.time,event};
        let tie=world.acquaint(P,dead);tie.affinity=Signed::new(700);tie.dead=true;world.known_loss(P,dead);
    }
    assert_eq!(world.players[0].nerve.course.losses.len(),8);assert!(world.players[0].nerve.course.background_loss_until>0);
    assert_eq!(world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Grief)).count(),10);
}
