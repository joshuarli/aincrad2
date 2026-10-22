use a2_base::{Permille, SimTime, ids::PlayerId};
use a2_protocol::{Action, Act, BoundStep, GoalOrigin, GoalStatus, IntentionStatus, Proposal, Turn, Window};
use a2_sim::{Belief, FactKey, Source, World};

#[test]
fn playable_raid_facts_reject_incompatible_argument_schemas_on_load() {
    let valid=crate::test_support::content().clone();
    for name in ["raid-meeting","raid-meeting-location"] {
        let mut content=valid.clone();let definition=content.facts.iter_mut().find(|fact|fact.name==name).unwrap();
        definition.args=vec![a2_content::FactType::Boss,a2_content::FactType::Location];content.resolve_runtime().unwrap();
        assert!(content.validate_runtime().unwrap_err().contains("requires boss/player"));
        assert!(matches!(a2_content::Content::from_bytes(&content.to_bytes()),Err(a2_content::LoadError::Runtime(error)) if error.contains("requires boss/player")));
    }
}

#[test]
fn the_authored_tavern_sales_plan_offers_a_paid_fact_after_its_social_episode() {
    let mut content = crate::test_support::content().clone();
    content.population.count = 2;
    let mut world = World::new(&content,&a2_battle::BattlePack::default(),1);
    world.queue.clear();
    let seller = PlayerId(0);
    world.setup_external(seller, 0).unwrap();
    let method = content.methods.iter().find(|method| method.name == "offer-facts-at-tavern").unwrap();
    let proposal_step = method.steps.iter().position(|step| matches!(step.operator, a2_content::StepOperator::Verb(id) if content.verbs[id.index()].name == "propose")).expect("the selling plan must offer a paid exchange");
    let goal = content.goals.iter().find(|goal| goal.name == "sell-knowledge").unwrap();
    let goal_id = goal.id;
    let method_id = method.id;
    let career = content.careers.iter().find(|career| career.name == "broker").unwrap();
    world.players[0].mind.career = Some(career.id);
    world.players[0].mind.last_review_day = Some(world.time.day());
    world.players[0].mind.goals = [GoalStatus { kind: goal_id, origin: GoalOrigin::Career(world.players[0].mind.career.unwrap()), target: 1, priority: 900, progress: Permille::ZERO, failures: 0, abandonment: vec![], created: world.time }].into();
    let sessions = &content.locations[world.players[0].body.location.index()].tavern_sessions;
    let slot = sessions.iter().position(|(_, end)| u32::from(*end) > world.time.minute_of_day()).unwrap();
    let session_start = u32::from(sessions[slot].0);
    world.time = world.time.plus_minutes(session_start.saturating_sub(world.time.minute_of_day()));
    let action = Action::HangOut { slot: u8::try_from(slot).unwrap() };
    world.players[0].mind.intention = Some(IntentionStatus { goal: 0, method: method_id, step: 0,
        steps: [BoundStep::Action(action.clone()), BoundStep::Pending { method: method_id, step: u8::try_from(proposal_step).unwrap(), goal: goal_id, target: 1 }].into(),
        last_step_at: world.time, assumptions: [].into(), utility: 1000, started: world.time, protected_until: world.time.plus_minutes(360), failures: 0, reasons: [].into() }).into();
    assert_eq!(world.apply(seller, Turn { acts: vec![], action }).action_failure, None);
    let end = world.players[0].activity.as_ref().unwrap().ends;
    world.run_until(end);
    let mut view = world.observe(seller);
    view.mind = a2_sim::agent::review(&view, &content);
    let turn = a2_sim::agent::decide(&view, &content);
    assert!(turn.acts.iter().any(|act| matches!(act, Act::Propose { to, proposal: Proposal::Exchange { give, want, .. }, .. }
        if *to == PlayerId(1) && give.goods.iter().any(|good| matches!(good, a2_protocol::Good::Fact { .. })) && want.goods.iter().any(|good| matches!(good, a2_protocol::Good::Col { amount } if *amount > 0)))));
}

#[test]
fn authored_boss_attempt_is_accepted_by_the_shared_action_resolver() {
    let mut content = crate::test_support::content().clone();
    content.population.count = 1;
    // Nobody arrives fed: clearing the queue below would lose the meal's end.
    content.fare = None;
    let mut world = World::new(&content,&a2_battle::BattlePack::default(),1);
    world.queue.clear();
    let player = PlayerId(0);
    world.setup_external(player, 0).unwrap();
    world.players[0].body.location = content.bosses[0].location;
    let report = world.apply(player, Turn { acts: vec![], action: Action::FightBoss });
    assert_eq!(report.action_failure, None);
    assert_eq!(world.bosses[0].attempts, 1);
    let activity = world.players[0].activity.as_ref().unwrap();
    let verb = content.verbs.iter().find(|verb| verb.name == "fight-boss").unwrap();
    let minutes = activity.ends.0 - activity.started.0;
    assert!(minutes >= u32::from(verb.min_minutes) && minutes <= u32::from(verb.max_minutes));
    assert!(minutes <= u32::from(content.tuning.max_episode_minutes));
    world.validate_invariants().unwrap();
}

#[test]
fn explicit_recruitment_works_without_gossip_through_the_shared_controller_verbs() {
    let mut content = crate::test_support::content().clone();
    content.tuning.gossip_facts = 0; // This fixture isolates explicit recruitment from live gossip.
    content.population.count = 6;
    // The six are anybody and arrive unfed. An authored person may begin with a condition
    // and everyone with a meal, and clearing the queue below would lose their ends.
    content.population.cast = false;
    content.fare = None;
    let mut world = World::new(&content,&a2_battle::BattlePack::default(),1);
    for id in 0..6 { world.setup_external(PlayerId(id), u16::try_from(id).unwrap()).unwrap(); world.players[id as usize].body.level = 8; }
    // Only the controlled episodes drive this fixture; unrelated initial wakes
    // are removed so NPC plans cannot change the announcement being inspected.
    world.queue.clear();
    let organizer = PlayerId(0);
    let boss = content.bosses.iter().find(|boss|!content.is_retired(boss.id)).expect("an active boss exists").clone();
    let exists = content.facts.iter().find(|fact| fact.name == "location-exists").unwrap().id;
    world.players[0].beliefs.push(Belief {learned_event:None,origin:None,evidence:Default::default(), key: FactKey { kind: exists, a: u32::from(boss.location.0), b: 0 }, value: 1, confidence: Permille::ONE, source: Source::Observed, hops: 0, learned: world.time, contested: false });
    world.players[0].beliefs.sort_by_key(|belief| belief.key);
    let start = world.time.plus_minutes(360);
    let announcement = world.apply(organizer, Turn { acts: vec![Act::AnnounceRaid { boss: boss.id, at: world.players[0].body.location, window: Window { start, end: start.plus_minutes(60) } }], action: Action::Wait { minutes: 1 } });
    assert!(announcement.act_failures.is_empty());
    assert_eq!(announcement.action_failure, None);
    world.run_until(world.time.plus_minutes(1));
    let goal = content.goals.iter().find(|goal| goal.name == "clear-boss").unwrap();
    let goal_id = goal.id;
    // An announcement is an explicit invitation even when it came from an
    // opportunistic offer rather than the actor's current career plan.
    world.players[0].mind.intention = None.into();
    let recruitment = a2_sim::agent::decide(&world.observe(organizer), &content);
    let tells: Vec<_> = recruitment.acts.into_iter().filter(|act| matches!(act, Act::Tell { .. })).collect();
    assert_eq!(tells.len(), 5);
    let report = world.submit_external(organizer, Turn { acts: tells, action: Action::Wait { minutes: 1 } });
    assert!(report.act_failures.is_empty());
    assert_eq!(report.action_failure, None);
    world.run_until(world.time.plus_minutes(1));
    let learner = PlayerId(1);
    let view = world.observe(learner);
    let meeting_kind = content.facts.iter().find(|fact| fact.name == "raid-meeting").unwrap().id;
    let place_kind = content.facts.iter().find(|fact| fact.name == "raid-meeting-location").unwrap().id;
    let meeting = view.beliefs.iter().find(|belief| belief.fact.kind == meeting_kind);
    assert!(meeting.is_some());
    let place_fact = view.beliefs.iter().find(|belief| belief.fact.kind == place_kind).unwrap();
    assert_eq!(place_fact.value, i32::from(world.players[organizer.index()].body.location.0));
    assert_eq!(place_fact.fact.b, organizer.0);
    assert_eq!(meeting.unwrap().fact.b, organizer.0);
    assert!(place_fact.confidence.get() >= content.tuning.assumption_confidence);
    let request = world.apply(learner, Turn { acts: vec![Act::Propose { to: organizer, proposal: Proposal::RaidSignup { boss: boss.id }, via: None }], action: Action::Wait { minutes: 1 } });
    assert!(request.act_failures.is_empty());
    assert_eq!(request.action_failure, None);
    let message = world.observe(organizer).inbox.iter().find(|message| message.from == learner).unwrap().id;
    let accepted = world.submit_external(organizer, Turn { acts: vec![Act::Reply { message, accept: true }], action: Action::Wait { minutes: 1 } });
    assert!(accepted.act_failures.is_empty());
    assert_eq!(accepted.action_failure, None);
    assert!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().any(|obligation| obligation.who == learner));
    let join_method = content.methods.iter().find(|method| method.name == "join-raid").unwrap();
    let mut joined = world.observe(learner);
    let career = content.careers.iter().find(|career| career.name == "frontliner").unwrap();
    joined.mind.career = Some(career.id);
    joined.mind.last_review_day = Some(joined.time.day);
    joined.mind.goals = [GoalStatus { kind: goal_id, origin: GoalOrigin::Event(a2_base::ids::EventId(0)), target: 1, priority: 1000, progress: Permille::ZERO, failures: 0, abandonment: vec![], created: world.time }].into();
    joined.mind.intention = Some(IntentionStatus { goal: 0, method: (join_method.id), step: 0,
        steps: [BoundStep::Act(Act::Propose { to: organizer, proposal: Proposal::RaidSignup { boss: boss.id }, via: None }), BoundStep::Attend { commitment: world.standing.commitments.get(0).expect("commitment ID is valid").id }].into(),
        last_step_at: world.time, assumptions: [].into(), utility: 1000, started: world.time, protected_until: start, failures: 0, reasons: [].into() });
    joined.mind = a2_sim::agent::review(&joined, &content);
    assert_eq!(joined.mind.intention.as_ref().unwrap().step, 1, "{:?}", joined.mind.intention);
    assert!(!a2_sim::agent::decide(&joined, &content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::RaidSignup { .. }, .. } | Act::AnnounceRaid { .. })));
    assert_eq!(world.content.tuning.gossip_facts, 0);
    assert!(world.time > SimTime::ZERO);
    world.validate_invariants().unwrap();
}
