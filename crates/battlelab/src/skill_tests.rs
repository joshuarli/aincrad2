//! Behavior of the skill vocabulary: triggers, statuses, items and telegraphed skills.

use a2_battle::pack::TriggerKind;
use a2_battle::record::Detail;
use a2_battle::{ActorId, Battle, Condition, Decider, Doctrine, EventKind, LifeState, Recorder, ScriptAction, ScriptStep, ScriptWhen, Step};

use crate::lab::Lab;
use crate::tests::{Single, ability, doctrine, human, intent, lab, setup};

fn of_species(lab: &Lab, name: &str, id: u16, side: u8) -> a2_battle::CombatantSetup {
    let species = lab.pack.species.iter().position(|def| def.name == name).unwrap();
    let mut fighter = human(lab, id, side);
    fighter.species = a2_battle::SpeciesId(species as u16);
    fighter.body = lab.pack.species[species].body;
    fighter.doctrine = lab.pack.species[species].doctrine;
    fighter.equipment.clear();
    fighter
}

fn status(lab: &Lab, name: &str) -> a2_battle::StatusId { a2_battle::StatusId(lab.pack.statuses.iter().position(|def| def.name == name).unwrap() as u16) }
fn item(lab: &Lab, name: &str) -> a2_battle::ItemRef { a2_battle::ItemRef(lab.pack.items.iter().position(|def| def.name == name).unwrap() as u16) }
fn gauge(lab: &Lab, name: &str) -> a2_battle::GaugeId { a2_battle::GaugeId(lab.pack.gauges.iter().position(|def| def.name == name).unwrap() as u8) }
fn wound(lab: &Lab, name: &str) -> a2_battle::WoundId { a2_battle::WoundId(lab.pack.wounds.iter().position(|def| def.name == name).unwrap() as u8) }

/// Applies a status to a combatant from the game layer at a tick.
fn afflict(lab: &Lab, who: u16, name: &str, at: u32, ticks: u32) -> ScriptStep {
    ScriptStep { when: ScriptWhen::At(at), action: ScriptAction::Effect(ActorId(who), a2_battle::pack::Effect::ApplyStatus { scope:a2_battle::pack::StatusScope::Body,status: status(lab, name), ticks, stacks: 1, who: a2_battle::pack::Who::Target }) }
}

#[test]
fn mutual_retaliation_stops_at_the_depth_cap_and_says_so() {
    let lab = lab();
    let thorned = doctrine(&lab, "thorned");
    let mut capped = 0;
    for seed in 1..=20 {
        let (mut a, mut b) = (of_species(&lab, "brawler", 0, 0), of_species(&lab, "brawler", 1, 1));
        (a.doctrine, b.doctrine) = (thorned, thorned);
        let outcome = a2_battle::resolve(&lab.pack, &setup(vec![a, b], seed), &mut Doctrine::new(&lab.pack), Recorder::Log);
        assert!(!outcome.stalled, "seed {seed}: thorns against thorns must still end");
        capped += outcome.log.events.iter().filter(|event| matches!(event.kind, EventKind::TriggerCapped { .. })).count();
        // No blow sets off a chain longer than the cap allows: walk each causal chain of thorn damage.
        for event in &outcome.log.events {
            let mut depth = 0;
            let mut at = event;
            while let Some(cause) = at.cause.and_then(|cause| outcome.log.get(cause)) {
                if matches!(at.kind, EventKind::AttackResolved { .. }) && matches!(cause.kind, EventKind::AttackResolved { .. }) { depth += 1; }
                at = cause;
            }
            assert!(depth <= usize::from(a2_battle::engine::TRIGGER_DEPTH) + 1, "seed {seed}: a retaliation chain ran {depth} deep");
        }
    }
    assert!(capped > 0, "two thorned fighters hit the cap, and the log records it");
}

#[test]
fn a_stun_cancels_what_was_being_wound_up_and_holds_off_the_next_decision() {
    let lab = lab();
    let stunned = status(&lab, "stunned");
    let mut fight = setup(vec![human(&lab, 0, 0), human(&lab, 1, 1)], 3);
    // The first blows start at tick 10 and land at 22: the stun arrives in between.
    fight.script = vec![afflict(&lab, 0, "stunned", 15, 0)];
    let outcome = a2_battle::resolve(&lab.pack, &fight, &mut Doctrine::new(&lab.pack), Recorder::Log);
    let events = &outcome.log.events;
    let applied = events.iter().find(|event| matches!(event.kind, EventKind::StatusApplied { actor, status, .. } if actor.0 == 0 && status == stunned)).expect("the stun lands");
    assert_eq!(applied.tick, 15);
    assert!(events.iter().any(|event| event.cause == Some(applied.id) && matches!(event.kind, EventKind::ActionInterrupted { actor, .. } if actor.0 == 0)), "the cut being wound up is lost to the stun");
    let lifted = events.iter().find(|event| matches!(event.kind, EventKind::StatusExpired { actor, status, .. } if actor.0 == 0 && status == stunned)).expect("the stun ends").tick;
    assert_eq!(lifted, 15 + lab.pack.statuses[stunned.index()].duration);
    assert!(!events.iter().any(|event| (applied.tick..lifted).contains(&event.tick) && event.id > applied.id && matches!(event.kind, EventKind::ActionStarted { actor, .. } | EventKind::ActionResolved { actor, .. } if actor.0 == 0)), "nothing is begun or finished while stunned");
    assert!(events.iter().any(|event| event.tick >= lifted && matches!(event.kind, EventKind::ActionStarted { actor, .. } if actor.0 == 0)), "the fighter acts again once it lifts");
}

#[test]
fn slow_and_haste_lengthen_and_shorten_every_duration_by_the_one_rounding_rule() {
    let lab = lab();
    for (name, rate) in [("slowed", 700u32), ("hasted", 1300)] {
        let mut fight = setup(vec![human(&lab, 0, 0), human(&lab, 1, 1)], 5);
        fight.script = vec![afflict(&lab, 0, name, 1, 2000)];
        let outcome = a2_battle::resolve(&lab.pack, &fight, &mut Doctrine::new(&lab.pack), Recorder::Full);
        let trace = outcome.trace.as_ref().unwrap();
        let mut timed = 0;
        for event in &outcome.log.events {
            let EventKind::ActionStarted { actor, .. } = event.kind else { continue; };
            if actor.0 != 0 || event.tick < 2 { continue; }
            for detail in trace.for_event(event.id) {
                let Detail::Timing { base, rate: used, debt, ticks } = detail else { continue; };
                // Wounds may slow the fighter further; whatever the rate, the duration is the rule applied to it.
                if *used == rate as i32 { timed += 1; }
                let expected = a2_battle::scaled(base + debt, *used as u32);
                assert!(*ticks == expected || (*ticks == lab.pack.rules.recovery_floor && expected < *ticks), "{name}: {base}+{debt} ticks at {used} took {ticks}, not {expected}");
            }
            // The log agrees with the trace: resolution comes exactly the scaled startup after the start.
            let resolved = outcome.log.events.iter().find(|later| later.cause == Some(event.id) && matches!(later.kind, EventKind::ActionResolved { .. }));
            let startup = trace.for_event(event.id).find_map(|detail| match detail { Detail::Timing { ticks, .. } => Some(*ticks), _ => None }).unwrap();
            if let Some(resolved) = resolved { assert_eq!(resolved.tick - event.tick, startup); }
        }
        assert!(timed > 0, "{name}: at least one action was timed at rate {rate}");
    }
    assert_eq!(a2_battle::scaled(12, 700), 18);
    assert_eq!(a2_battle::scaled(12, 1300), 10);
}

#[test]
fn a_barrier_takes_the_blow_before_the_body_does() {
    let lab = lab();
    let barrier = gauge(&lab, "barrier");
    let mut warded = of_species(&lab, "mage", 0, 0);
    warded.start_gauges = vec![(barrier, 30)];
    warded.doctrine = doctrine(&lab, "idle");
    let outcome = a2_battle::resolve(&lab.pack, &setup(vec![warded, human(&lab, 1, 1)], 2), &mut Doctrine::new(&lab.pack), Recorder::Full);
    let trace = outcome.trace.as_ref().unwrap();
    let mut absorbed = 0;
    let mut first_harm = None;
    for event in &outcome.log.events {
        for detail in trace.for_event(event.id) { if let Detail::Barrier { absorbed: taken } = detail { assert!(first_harm.is_none() || absorbed >= 30, "the barrier absorbs only until it is spent"); absorbed += taken; } }
        if let EventKind::DamageApplied { target, vitality, .. } = event.kind && target.0 == 0 && vitality > 0 && first_harm.is_none() { first_harm = Some(absorbed); }
    }
    assert_eq!(absorbed, 30, "all thirty points of barrier were spent on blows");
    assert!(first_harm.is_some_and(|spent| spent >= 16), "no blow reached the body while the barrier could still take a whole one: {first_harm:?}");
}

#[test]
fn silence_seals_spells_and_nothing_else() {
    let lab = lab();
    let spell = lab.pack.tag("spell").unwrap();
    let mut fight = setup(vec![of_species(&lab, "mage", 0, 0), human(&lab, 1, 1)], 1);
    fight.script = vec![afflict(&lab, 0, "silenced", 1, 500)];
    let mut battle = Battle::new(&lab.pack, &fight, Recorder::Off);
    let mut seen = 0;
    while let Step::Need(request) = battle.advance() {
        if request.actor.0 == 0 && request.view.now > 1 {
            let spells = request.view.legal.iter().filter(|legal| lab.pack.abilities[legal.ability.index()].tags.contains(&spell)).count();
            assert_eq!(spells, 0, "a silenced caster is offered no spell");
            for name in ["guard", "flee", "wait"] { assert!(request.view.legal.iter().any(|legal| legal.ability == ability(&lab, name)), "silence leaves {name} alone"); }
            // Asking anyway is refused with the reason.
            let refused = battle.submit(request.actor, intent(&battle,request.actor,ability(&lab, "ward"), None));
            assert_eq!(refused, Err(a2_battle::Reject::IllegalIntent(a2_battle::LegalityReason::Sealed)));
            seen += 1;
            if seen >= 3 { break; }
        }
        battle.submit(request.actor, intent(&battle,request.actor,lab.pack.core.wait, None)).unwrap();
    }
    assert!(seen > 0);
    // Unsilenced, the same caster is offered its spells.
    let mut free = Battle::new(&lab.pack, &setup(vec![of_species(&lab, "mage", 0, 0), human(&lab, 1, 1)], 1), Recorder::Off);
    loop {
        let Step::Need(request) = free.advance() else { panic!("the fight ended before the caster chose") };
        if request.actor.0 == 0 { assert!(request.view.legal.iter().any(|legal| lab.pack.abilities[legal.ability.index()].tags.contains(&spell))); break; }
        free.submit(request.actor, intent(&free,request.actor,lab.pack.core.wait, None)).unwrap();
    }
}

#[test]
fn stuns_cannot_be_chained_past_the_immunity_that_follows_each_one() {
    let lab = lab();
    let stunned = status(&lab, "stunned");
    let (duration, immunity) = (lab.pack.statuses[stunned.index()].duration, lab.pack.statuses[stunned.index()].immunity);
    let (mut total_stunned, mut total_ticks, mut stuns) = (0u64, 0u64, 0);
    for seed in 1..=200 {
        // The brawler does nothing but try to stun; the victim only waits, so the fight is as long as it can be.
        let mut victim = human(&lab, 1, 1);
        victim.doctrine = doctrine(&lab, "idle");
        let mut fight = setup(vec![of_species(&lab, "brawler", 0, 0), victim], seed);
        fight.limits.max_ticks = 1500;
        let outcome = a2_battle::resolve(&lab.pack, &fight, &mut Doctrine::new(&lab.pack), Recorder::Log);
        let mut last_end: Option<u32> = None;
        let mut open: Option<u32> = None;
        for event in &outcome.log.events {
            match event.kind {
                EventKind::StatusApplied { actor, status, .. } if actor.0 == 1 && status == stunned => {
                    if let Some(end) = last_end { assert!(event.tick >= end + immunity, "seed {seed}: stunned again {} ticks after the last stun ended", event.tick - end); }
                    assert!(open.is_none(), "seed {seed}: a stun was refreshed while it lasted");
                    open = Some(event.tick);
                    stuns += 1;
                }
                EventKind::StatusExpired { actor, status, .. } if actor.0 == 1 && status == stunned => {
                    let began = open.take().expect("an expiry follows an application");
                    assert_eq!(event.tick - began, duration);
                    total_stunned += u64::from(event.tick - began);
                    last_end = Some(event.tick);
                }
                _ => {}
            }
        }
        total_ticks += u64::from(outcome.duration);
    }
    assert!(stuns > 400, "the scenario really is stun spam: {stuns} stuns");
    // At most one stun's length in every stun-plus-immunity window.
    let cap = total_ticks * u64::from(duration) / u64::from(duration + immunity) + 200 * u64::from(duration);
    assert!(total_stunned <= cap, "stunned for {total_stunned} of {total_ticks} ticks; the cap is {cap}");
}

#[test]
fn a_draught_restores_strength_and_never_structure() {
    let lab = lab();
    let draught = item(&lab, "herbal-draught");
    let body = &lab.pack.bodies[human(&lab, 0, 0).body.index()];
    let part = |name: &str| a2_battle::PartId(body.parts.iter().position(|part| part.name == name).unwrap() as u8);
    for seed in 1..=50 {
        let mut drinker = human(&lab, 0, 0);
        drinker.consumables = vec![(draught, 1)];
        drinker.start_gauges = vec![(lab.pack.core.vitality, 30)];
        drinker.injuries = vec![
            a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0, part: part("left-arm"), wound: Some(wound(&lab, "fracture")), severity: 2, permanent: false, treated: false, prosthetic: None },
            a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0, part: part("left-hand"), wound: None, severity: 3, permanent: true, treated: false, prosthetic: None },
        ];
        // The other fighter stands far off and idle: nothing interrupts the drinking.
        let mut bystander = human(&lab, 1, 1);
        bystander.doctrine = doctrine(&lab, "idle");
        bystander.placement.band = 3;
        let mut fight = setup(vec![drinker, bystander], seed);
        fight.arena.bands = 4;
        fight.limits.max_ticks = 200;
        let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
        let mut drinks = Single { want: ability(&lab, "drink-draught"), wait: lab.pack.core.wait };
        let outcome = loop {
            match battle.advance() {
                Step::Done(outcome) => break outcome,
                Step::Need(request) => { let choice = if request.actor.0 == 0 { drinks.choose(&request.view) } else { intent(&battle,request.actor,lab.pack.core.wait, None) }; battle.submit(request.actor, choice).unwrap(); }
            }
        };
        let after = outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap();
        assert_eq!(after.vitality, 70, "seed {seed}: the draught gave back forty");
        assert_eq!(after.consumed, vec![(draught, 1)]);
        assert!(after.injuries.iter().any(|injury| injury.part == part("left-arm") && injury.wound == Some(wound(&lab, "fracture")) && !injury.treated), "seed {seed}: the fracture is still a fracture");
        assert!(after.injuries.iter().any(|injury| injury.part == part("left-hand") && injury.wound.is_none()), "seed {seed}: the hand is still gone");
        assert_eq!(battle.state().actors[0].parts[part("left-hand").index()].condition, Condition::Gone);
        assert_eq!(battle.state().actors[0].parts[part("left-arm").index()].condition, Condition::Crippled, "a draught sets no bone and changes no part's condition");
    }
}

#[test]
fn a_bandage_stops_the_bleeding_it_is_put_on() {
    let lab = lab();
    let (bandage, blood) = (item(&lab, "bandage"), lab.pack.core.blood.unwrap());
    let mut bleeder = human(&lab, 0, 0);
    bleeder.consumables = vec![(bandage, 1)];
    bleeder.injuries = vec![a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0, part: a2_battle::PartId(0), wound: Some(wound(&lab, "deep-cut")), severity: 2, permanent: false, treated: false, prosthetic: None }];
    let mut bystander = human(&lab, 1, 1);
    bystander.doctrine = doctrine(&lab, "idle");
    bystander.placement.band = 3;
    let mut fight = setup(vec![bleeder, bystander], 1);
    fight.arena.bands = 4;
    fight.limits.max_ticks = 300;
    let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
    let mut binds = Single { want: ability(&lab, "bind-wound"), wait: lab.pack.core.wait };
    let (mut before, mut after): (Vec<i32>, Vec<i32>) = (Vec::new(), Vec::new());
    let outcome = loop {
        match battle.advance() {
            Step::Done(outcome) => break outcome,
            Step::Need(request) => {
                let fighter = &battle.state().actors[0];
                if fighter.wounds[0].treated { after.push(fighter.gauges[blood.index()].cur); } else { before.push(fighter.gauges[blood.index()].cur); }
                // Wait a few moments first so the wound is seen to bleed.
                let choice = if request.actor.0 == 0 && request.view.now >= 40 { binds.choose(&request.view) } else { intent(&battle,request.actor,lab.pack.core.wait, None) };
                battle.submit(request.actor, choice).unwrap();
            }
        }
    };
    assert!(before.windows(2).any(|pair| pair[1] < pair[0]), "an open deep cut bleeds");
    assert!(after.len() > 3 && after.windows(2).all(|pair| pair[1] == pair[0]), "bound, it bleeds no more: {after:?}");
    assert!(outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::Treated { actor, by, wound: Some(_), .. } if actor.0 == 0 && by.0 == 0)));
    let carry = outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap();
    assert!(carry.injuries[0].treated && carry.injuries[0].wound == Some(wound(&lab, "deep-cut")), "the wound is closed, not gone");
    assert_eq!(carry.vitality, battle.state().actors[0].gauges[lab.pack.core.vitality.index()].max, "treatment restores no vitality");
}

#[test]
fn a_drinker_struck_mid_draught_loses_the_draught_and_gets_nothing_for_it() {
    let lab = lab();
    let draught = item(&lab, "herbal-draught");
    let mut wasted = 0;
    for seed in 1..=30 {
        let mut drinker = human(&lab, 0, 0);
        drinker.consumables = vec![(draught, 1)];
        drinker.start_gauges = vec![(lab.pack.core.vitality, 60)];
        let mut battle = Battle::new(&lab.pack, &setup(vec![drinker, human(&lab, 1, 1)], seed), Recorder::Log);
        let mut drinks = Single { want: ability(&lab, "drink-draught"), wait: lab.pack.core.wait };
        let mut enemy = Doctrine::new(&lab.pack);
        let outcome = loop {
            match battle.advance() {
                Step::Done(outcome) => break outcome,
                Step::Need(request) => { let choice = if request.actor.0 == 0 { drinks.choose(&request.view) } else { enemy.choose(&request.view) }; battle.submit(request.actor, choice).unwrap(); }
            }
        };
        let interrupted = outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::ActionInterrupted { actor, ability: lost, refund: false, .. } if actor.0 == 0 && lost == ability(&lab, "drink-draught")));
        let healed = outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::GaugeChanged { actor, gauge, from, to } if actor.0 == 0 && gauge == lab.pack.core.vitality && to > from));
        let carry = outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap();
        // The opponent strikes within the twenty ticks the draught takes: it is always lost.
        assert!(interrupted && !healed, "seed {seed}: struck while drinking, yet the draught worked");
        assert_eq!(carry.consumed, vec![(draught, 1)], "seed {seed}: the wasted draught is still spent");
        wasted += 1;
    }
    assert_eq!(wasted, 30);
}

#[test]
fn no_draught_brings_back_the_dead_and_the_dead_strike_no_one() {
    let lab = lab();
    let draught = item(&lab, "herbal-draught");
    let (vitality, mut deaths) = (lab.pack.core.vitality, 0);
    for seed in 1..=120 {
        // Two against one, the one hurt and carrying draughts they mean to drink.
        let mut drinker = human(&lab, 0, 0);
        drinker.consumables = vec![(draught, 3)];
        drinker.doctrine = doctrine(&lab, "skilled");
        drinker.potion_below = 900;
        drinker.start_gauges = vec![(vitality, 40)];
        let outcome = a2_battle::resolve(&lab.pack, &setup(vec![drinker, human(&lab, 1, 1), human(&lab, 2, 1)], seed), &mut Doctrine::new(&lab.pack), Recorder::Log);
        let Some(died) = outcome.log.events.iter().position(|event| matches!(event.kind, EventKind::Died { actor, .. } if actor.0 == 0)) else { continue; };
        deaths += 1;
        for event in &outcome.log.events[died..] {
            match event.kind {
                EventKind::ActionStarted { actor, .. } | EventKind::ItemUsed { actor, .. } | EventKind::Reacted { actor, .. } if actor.0 == 0 => panic!("seed {seed}: the dead acted: {:?}", event.kind),
                EventKind::AttackResolved { attacker, .. } if attacker.0 == 0 => panic!("seed {seed}: the dead struck"),
                EventKind::GaugeChanged { actor, gauge, from, to } if actor.0 == 0 && gauge == vitality && to > from => panic!("seed {seed}: the dead were healed"),
                _ => {}
            }
        }
        let carry = outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap();
        assert!(!carry.alive && carry.status == a2_battle::LifeState::Dead, "seed {seed}: death is final");
    }
    assert!(deaths >= 10, "the hurt fighter died in only {deaths} of 120 fights");
}

#[test]
fn a_skill_can_be_broken_only_while_it_is_being_wound_up() {
    let lab = lab();
    let slant = ability(&lab, "slant");
    let sword = a2_battle::FamilyId(lab.pack.families.iter().position(|def| def.name == "sword").unwrap() as u8);
    // Slant: startup 16, then 24 of recovery. It starts at tick 10, lands at 26 and recovers until 50.
    for (at, expect_broken) in [(18u32, true), (30, false)] {
        let mut veteran = human(&lab, 0, 0);
        veteran.doctrine = doctrine(&lab, "skilled");
        veteran.build.proficiency = vec![(sword, 600)];
        let mut dummy = human(&lab, 1, 1);
        dummy.doctrine = doctrine(&lab, "idle");
        let mut fight = setup(vec![veteran, dummy], 4);
        fight.script = vec![afflict(&lab, 0, "staggered", at, 0)];
        let outcome = a2_battle::resolve(&lab.pack, &fight, &mut Doctrine::new(&lab.pack), Recorder::Log);
        let started = outcome.log.events.iter().find(|event| matches!(event.kind, EventKind::ActionStarted { actor, ability, .. } if actor.0 == 0 && ability == slant)).expect("the veteran opens with the skill");
        assert_eq!(started.tick, 10);
        let broken = outcome.log.events.iter().any(|event| event.tick == at && matches!(event.kind, EventKind::ActionInterrupted { actor, ability, .. } if actor.0 == 0 && ability == slant));
        let landed = outcome.log.events.iter().any(|event| event.cause == Some(started.id) && matches!(event.kind, EventKind::ActionResolved { .. }));
        assert_eq!(broken, expect_broken, "a stagger at tick {at}");
        assert_eq!(landed, !expect_broken, "a stagger at tick {at}");
    }
}

#[test]
fn recovery_is_a_punish_window_a_blow_into_it_lands_far_more_often_than_into_a_ready_guard() {
    let lab = lab();
    let scenario = lab.scenario("duel-doctrine-matrix").unwrap();
    let rules = &lab.pack.rules;
    // Blows aimed at a cautious fighter: by what the target was doing when the blow arrived.
    let (mut neutral, mut recovering) = ((0u32, 0u32), (0u32, 0u32));
    for cell in scenario.cells().iter().filter(|cell| scenario.cell_label(cell).contains("right=cautious")) {
        for seed in 1..=150 {
            let (instance, outcome) = lab.fight(scenario, seed, cell, Recorder::Full);
            let trace = outcome.trace.as_ref().unwrap();
            let cautious = instance.setup.combatants.iter().find(|combatant| combatant.side == instance.sides[1].1).unwrap().id;
            for event in &outcome.log.events {
                let EventKind::AttackResolved { target, degree, .. } = event.kind else { continue; };
                if target != cautious { continue; }
                let Some(posture) = trace.for_event(event.id).find_map(|detail| match detail { Detail::Margin { posture, helpless: false, .. } => Some(*posture), _ => None }) else { continue; };
                // The blow succeeds if it lands solidly and nothing was held in its way.
                let blocked = outcome.log.events.iter().any(|later| later.cause == Some(event.id) && matches!(later.kind, EventKind::GuardResolved { held: true, .. }));
                let success = degree >= a2_battle::Degree::Hit && !blocked;
                let bucket = if posture == rules.evasion_recovery { &mut recovering } else if posture == 1000 { &mut neutral } else { continue; };
                bucket.0 += u32::from(success);
                bucket.1 += 1;
            }
        }
    }
    assert!(neutral.1 >= 200 && recovering.1 >= 200, "both situations arose often: {neutral:?} {recovering:?}");
    // success_recovering / n_recovering >= 2 * success_neutral / n_neutral
    assert!(u64::from(recovering.0) * u64::from(neutral.1) >= 2 * u64::from(neutral.0) * u64::from(recovering.1), "into recovery {recovering:?}, into a ready fighter {neutral:?}");
}

#[test]
fn a_coated_blade_poisons_what_it_cuts_and_a_sidearm_must_be_drawn_before_it_is_used() {
    let lab = lab();
    let (phial, poisoned) = (item(&lab, "venom-phial"), status(&lab, "poisoned"));
    let dagger = lab.pack.equipment.iter().position(|def| def.name == "dagger").unwrap();
    let mut poisoner = human(&lab, 0, 0);
    poisoner.consumables = vec![(phial, 1)];
    poisoner.equipment.push(a2_battle::Equipped {visor_open:false,part:None, slot: lab.pack.equipment[dagger].slot, equipment: a2_battle::EquipmentId(dagger as u16), integrity: 60, quality: 1000, provenance: 0 });
    let mut victim = human(&lab, 1, 1);
    victim.doctrine = doctrine(&lab, "idle");
    let mut battle = Battle::new(&lab.pack, &setup(vec![poisoner, victim], 2), Recorder::Log);
    let (coat, draw, stab, slash) = (ability(&lab, "coat-blade"), ability(&lab, "draw-sidearm"), ability(&lab, "stab"), ability(&lab, "slash"));
    let mut step = 0;
    let outcome = loop {
        match battle.advance() {
            Step::Done(outcome) => break outcome,
            Step::Need(request) if request.actor.0 == 0 => {
                let offered = |wanted| request.view.legal.iter().any(|legal| legal.ability == wanted);
                if step == 0 { assert!(offered(slash) && !offered(stab), "the dagger at the belt is carried, not wielded"); }
                if step == 2 { assert!(offered(stab) && !offered(slash), "drawn, the dagger is in hand and the sword is at the belt"); }
                let choice = match step { 0 => intent(&battle,request.actor,coat, None), 1 => intent(&battle,request.actor,draw, None), _ => intent(&battle,request.actor,stab, Some(1)) };
                step += 1;
                battle.submit(request.actor, choice).unwrap();
            }
            Step::Need(request) => battle.submit(request.actor, intent(&battle,request.actor,lab.pack.core.wait, None)).unwrap(),
        }
    };
    assert!(outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::WeaponDrawn { actor, equipment, .. } if actor.0 == 0 && equipment.index() == dagger)), "drawing the sidearm is recorded");
    assert!(outcome.log.events.iter().any(|event| matches!(event.kind, EventKind::StatusApplied { actor, status, by: Some(by), .. } if actor.0 == 1 && status == poisoned && by.0 == 0)), "the coated blade carried the venom in");
    assert!(outcome.carryover.iter().find(|carry| carry.actor.0 == 0).unwrap().consumed.contains(&(phial, 1)));
}

#[test]
fn fire_on_oiled_ground_sets_it_alight_and_catches_everyone_standing_there() {
    let lab = lab();
    let (flask, burning) = (item(&lab, "fire-flask"), status(&lab, "burning"));
    let state = |name: &str| lab.pack.zone_tags.iter().position(|def| def.name == name).unwrap() as u8;
    let mut thrower = human(&lab, 0, 0);
    thrower.consumables = vec![(flask, 1)];
    let place = |id: u16, side: u8, band: u8| { let mut fighter = human(&lab, id, side); fighter.doctrine = doctrine(&lab, "idle"); fighter.placement.band = band; fighter };
    let mut fight = setup(vec![thrower, place(1, 1, 1), place(2, 1, 1), place(3, 1, 2)], 9);
    fight.arena = a2_battle::Arena { bands: 3, zones: vec![a2_battle::ZoneDef { id: a2_battle::ZoneId(0), from: 1, to: 1, features: vec![], states: vec![state("oil")] }] };
    let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
    let mut thrown = false;
    let mut alight = false;
    while let Step::Need(request) = battle.advance() {
        let choice = if request.actor.0 == 0 && !thrown { thrown = true; intent(&battle,request.actor,ability(&lab, "throw-flask"), Some(1)) } else { intent(&battle,request.actor,lab.pack.core.wait, None) };
        battle.submit(request.actor, choice).unwrap();
        let zone = &battle.state().zones[0];
        if zone.states.contains(&state("burning-ground")) { alight = true; assert!(!zone.states.contains(&state("oil")), "the oil has become the fire"); }
        if alight && battle.now() > 60 { break; }
    }
    assert!(alight, "the flask lit the oil");
    let log = battle.log();
    assert!(log.events.iter().any(|event| matches!(event.kind, EventKind::ZoneChanged { state: changed, present: true, .. } if changed == state("burning-ground"))));
    for who in [1u16, 2] { assert!(log.events.iter().any(|event| matches!(event.kind, EventKind::StatusApplied { actor, status, .. } if actor.0 == who && status == burning)), "fighter {who} stood in the oil"); }
    assert!(!log.events.iter().any(|event| matches!(event.kind, EventKind::StatusApplied { actor, status, .. } if actor.0 == 3 && status == burning)), "the fighter one band back is not caught");
    assert!(battle.state().actors[3].life == LifeState::Active);
    let _ = TriggerKind::HitTaken;
}

#[test]
fn a_feint_staggers_whoever_set_themselves_to_answer_it_and_nobody_else() {
    let lab = lab();
    let sword = a2_battle::FamilyId(lab.pack.families.iter().position(|def| def.name == "sword").unwrap() as u8);
    let staggered = lab.pack.core.staggered.unwrap();
    let caught = |defends: bool| -> (u32, u32) {
        let (mut landed, mut wrong_footed) = (0, 0);
        for seed in 1..=40 {
            let mut feinter = human(&lab, 0, 0);
            feinter.build.proficiency = vec![(sword, 600)];
            let mut battle = Battle::new(&lab.pack, &setup(vec![feinter, human(&lab, 1, 1)], seed), Recorder::Log);
            let mut feints = Single { want: ability(&lab, "feint"), wait: lab.pack.core.wait };
            let mut answer = Single { want: if defends { ability(&lab, "guard") } else { lab.pack.core.wait }, wait: lab.pack.core.wait };
            // Long enough for a few feints, not a whole fight.
            while battle.state().now < 60 {
                match battle.advance() {
                    Step::Done(_) => break,
                    Step::Need(request) => { let choice = if request.actor.0 == 0 { feints.choose(&request.view) } else { answer.choose(&request.view) }; battle.submit(request.actor, choice).unwrap(); }
                }
            }
            for event in &battle.log().events {
                match event.kind {
                    EventKind::AttackResolved { attacker, degree, .. } if attacker.0 == 0 && degree >= a2_battle::Degree::Graze => landed += 1,
                    EventKind::StatusApplied { actor, status, .. } if actor.0 == 1 && status == staggered => wrong_footed += 1,
                    _ => {}
                }
            }
        }
        (landed, wrong_footed)
    };
    let (landed, wrong_footed) = caught(true);
    assert!(landed > 20 && wrong_footed * 2 >= landed, "a guard set against a feint is a guard caught out: {wrong_footed} of {landed}");
    let (landed, wrong_footed) = caught(false);
    assert!(landed > 20 && wrong_footed == 0, "someone who did not commit to answering is not thrown by it: {wrong_footed} of {landed}");
}

#[test]
fn a_tempo_credit_hands_an_ally_an_early_decision_only_where_the_rules_allow_it() {
    let species = |lab: &Lab, name: &str| lab.pack.species.iter().position(|def| def.name == name).unwrap();
    let early = |lab: &Lab| -> (bool, u32) {
        let mut caller = human(lab, 0, 0);
        caller.species = a2_battle::SpeciesId(species(lab, "caller") as u16);
        caller.equipment.clear();
        let mut battle = Battle::new(&lab.pack, &setup(vec![caller, human(lab, 1, 0), human(lab, 2, 1)], 3), Recorder::Log);
        let mut calls = Single { want: ability(lab, "call-opening"), wait: lab.pack.core.wait };
        // The companion fights: a credit cuts short the recovery after each cut.
        let mut slow = Single { want: ability(lab, "slash"), wait: lab.pack.core.wait };
        let mut decisions = 0;let mut finished=None;
        while battle.state().now < 120 {
            match battle.advance() {
                Step::Done(outcome) => {finished=Some(outcome.log);break;},
                Step::Need(request) => {
                    if request.actor.0 == 1 { decisions += 1; }
                    // The call is for the companion; a call to oneself hands over nothing.
                    let choice = if request.actor.0 == 0 { let mut call = calls.choose(&request.view); if call.ability == calls.want { call.targets = a2_battle::TargetSpec::Actors(vec![ActorId(1)]); } call } else { slow.choose(&request.view) };
                    battle.submit(request.actor, choice).unwrap();
                }
            }
        }
        let log=finished.as_ref().unwrap_or_else(||battle.log());(log.events.iter().any(|event|matches!(event.kind,EventKind::TempoGranted {actor,by} if actor.0==1&&by.0==0)),decisions)
    };
    let with = lab();
    let (granted, decisions_with) = early(&with);
    assert!(granted, "the call hands the ally the moment");
    let (dir, without) = crate::tests::variant("no-tempo", "tempo-credits #true", "tempo-credits #false");
    let (granted, decisions_without) = early(&without);
    assert!(!granted, "where the rules allow no credits the call hands over nothing");
    assert!(decisions_with > decisions_without, "an early decision is a decision more: {decisions_with} against {decisions_without}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_made_hand_closes_on_a_hilt_again_but_not_as_a_hand_does_and_can_be_knocked_off() {
    let lab = lab();
    let body = &lab.pack.bodies[lab.pack.species.iter().find(|def| def.name == "human").unwrap().body.index()];
    let hand = a2_battle::PartId(body.parts.iter().position(|part| part.name == "left-hand").unwrap() as u8);
    let grip = lab.pack.core.grip.unwrap();
    let iron = a2_battle::ids::ProstheticId(lab.pack.prosthetics.iter().position(|def| def.name == "iron-hand").unwrap() as u8);
    let lost = |prosthetic| a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0, part: hand, wound: None, severity: 3, permanent: true, treated: true, prosthetic };
    let with = |injury: Option<a2_battle::Injury>| { let mut fighter = human(&lab, 0, 0); fighter.injuries = injury.into_iter().collect(); fighter };
    let closes = |fighter: a2_battle::CombatantSetup| Battle::new(&lab.pack, &setup(vec![fighter, human(&lab, 1, 1)], 1), Recorder::Off).state().actors[0].capacities[grip.index()];
    let (whole, fitted, bare) = (closes(with(None)), closes(with(Some(lost(Some(iron))))), closes(with(Some(lost(None)))));
    assert!(bare < fitted && fitted < whole, "a made hand gives back some of the grip, never all: {bare} < {fitted} < {whole}");
    assert_eq!(fitted - bare, a2_battle::num::pm(whole - bare, 600), "it restores exactly what it was built to restore");

    // Fought with: it has no flesh to wound or sever, it can be struck, and a hard enough blow takes it off.
    let (mut struck, mut knocked_off, mut kept) = (0, 0, 0);
    for seed in 1..=300 {
        let fight = setup(vec![with(Some(lost(Some(iron)))), human(&lab, 1, 1)], seed);
        let outcome = a2_battle::resolve(&lab.pack, &fight, &mut Doctrine::new(&lab.pack), Recorder::Log);
        for event in &outcome.log.events {
            match event.kind {
                EventKind::WoundCreated { target, part, .. } => assert!(!(target == ActorId(0) && part == hand), "seed {seed}: a made hand was wounded"),
                EventKind::PartSevered { actor, part, .. } => assert!(!(actor == ActorId(0) && part == hand), "seed {seed}: a made hand was severed like a living one"),
                EventKind::DamageApplied { target, part: Some(part), vitality, .. } if target == ActorId(0) && part == hand => { struck += 1; assert_eq!(vitality, 0, "seed {seed}: a blow to a made hand cost blood"); }
                _ => {}
            }
        }
        // It comes out of the fight as the loss it replaced, worn or not.
        let carried: Vec<_> = outcome.carryover[0].injuries.iter().filter(|injury| injury.part == hand).collect();
        // Unless the arm above it went this time: then the arm is the loss, and what it wore went with it.
        let arm = body.parts[hand.index()].parent.unwrap();
        if outcome.carryover[0].injuries.iter().any(|injury| injury.part == arm && injury.condition == a2_battle::Condition::Gone && injury.wound.is_none()) { assert!(carried.is_empty(), "seed {seed}"); continue; }
        assert_eq!(carried.len(), 1, "seed {seed}: the lost hand is one injury going out as it was coming in");
        assert_eq!(carried[0].wound, None);
        match carried[0].prosthetic { Some(worn) => { assert_eq!(worn, iron); kept += 1; } None => knocked_off += 1 }
    }
    assert!(struck > 0 && knocked_off > 0 && kept > knocked_off, "struck {struck} times, knocked off in {knocked_off} fights, kept in {kept}");
}

#[test]
fn what_a_combatant_walks_in_with_is_on_them_from_the_first_tick_and_wears_off_by_its_own_time() {
    let lab = lab();
    let status = |name: &str| a2_battle::StatusId(lab.pack.statuses.iter().position(|def| def.name == name).unwrap() as u16);
    let (rough, hungry, netted) = (status("slept-rough"), status("hungry"), status("netted"));
    let (lasts, wind, rate) = (lab.pack.statuses[rough.index()].duration, lab.pack.stats.iter().position(|stat| stat.name == "wind").unwrap(), lab.pack.core.rate.index());
    assert!(lasts > 0 && lab.pack.statuses[hungry.index()].duration == 0, "one that wears off and one that is there for the whole fight");
    let fight = |carried: Vec<(a2_battle::StatusId, u8)>| {
        let mut burdened = human(&lab, 0, 0);
        burdened.start_statuses = carried;
        // The other stands far off and idle, so nothing but time touches what was carried in.
        let mut bystander = human(&lab, 1, 1);
        bystander.doctrine = doctrine(&lab, "idle");
        bystander.placement.band = 3;
        let mut fight = setup(vec![burdened, bystander], 21);
        fight.arena.bands = 4;
        fight.limits.max_ticks = lasts + 40;
        fight
    };
    let (plain, carried) = (fight(vec![]), fight(vec![(rough, 1), (hungry, 1)]));
    let (unburdened, burdened) = (Battle::new(&lab.pack, &plain, Recorder::Off), Battle::new(&lab.pack, &carried, Recorder::Off));
    let (before, after) = (&unburdened.state().actors[0], &burdened.state().actors[0]);
    assert!(before.statuses.is_empty());
    assert_eq!(after.statuses.iter().map(|held| (held.status, held.until, held.by)).collect::<Vec<_>>(), [(rough, lasts, Some(0)), (hungry, 0, Some(0))], "held before anything is timed, each its own doing");
    assert!(after.stats[wind] < before.stats[wind] && after.stats[rate] < before.stats[rate], "and already telling");
    assert!(after.clocks[0].ready_at >= before.clocks[0].ready_at, "the first decision is timed by the fighter as they are");
    let outcome = a2_battle::resolve(&lab.pack, &carried, &mut Doctrine::new(&lab.pack), Recorder::Log);
    let on: Vec<_> = outcome.log.events.iter().filter_map(|event| match event.kind { EventKind::StatusApplied { actor: ActorId(0), status, stacks, by, .. } => Some((event.tick, status, stacks, by)), _ => None }).filter(|(_, status, ..)| [rough, hungry].contains(status)).collect();
    assert_eq!(on, [(0, rough, 1, Some(ActorId(0))), (0, hungry, 1, Some(ActorId(0)))]);
    let off: Vec<_> = outcome.log.events.iter().filter_map(|event| match event.kind { EventKind::StatusExpired { actor: ActorId(0), status, .. } => Some((event.tick, status)), _ => None }).filter(|(_, status)| [rough, hungry].contains(status)).collect();
    assert_eq!(off, [(lasts, rough)], "the stiffness works itself out; the hunger does not");
    assert_eq!(a2_battle::resolve(&lab.pack, &carried, &mut Doctrine::new(&lab.pack), Recorder::Off).state_digest, outcome.state_digest, "the same fight twice");
    // Control protection soaks what is done to a fighter in a fight. What they brought in is not done to them.
    let mut lord = of_species(&lab, "illfang", 0, 0);
    lord.start_statuses = vec![(netted, 1)];
    let mut bystander = human(&lab, 1, 1);
    bystander.placement.band = 3;
    let mut caught = setup(vec![lord, bystander], 21);
    caught.arena.bands = 4;
    let battle = Battle::new(&lab.pack, &caught, Recorder::Off);
    let (lord, control) = (&battle.state().actors[0], lab.pack.core.control.unwrap());
    assert!(lab.pack.statuses[netted.index()].control && lord.gauges[control.index()].present && lord.gauges[control.index()].cur == lord.gauges[control.index()].max);
    assert_eq!(lord.statuses.iter().map(|held| held.status).collect::<Vec<_>>(), [netted]);
}
