//! Speech acts: words change their authored gauges, knowledge or intent, including the
//! morale states that follow a gauge threshold. Each test compares their effects with a
//! twin fight in which the word was not said.

use a2_battle::pack::{Effect, IntentKind};
use a2_battle::state::{Fighter, State};
use a2_battle::{AbilityId, ActionIntent, ActorId, Battle, CombatantSetup, Decider, Doctrine, Event, EventId, EventKind, KnowledgeFact, Log, Order, Provenance, Recorder, Setup, Step, Subject};

use crate::lab::Lab;
use crate::tests::{Single, ability, doctrine, human, lab, setup};

fn gauge(lab: &Lab, name: &str) -> a2_battle::GaugeId { a2_battle::GaugeId(lab.pack.gauges.iter().position(|def| def.name == name).unwrap() as u8) }
fn status(lab: &Lab, name: &str) -> a2_battle::StatusId { a2_battle::StatusId(lab.pack.statuses.iter().position(|def| def.name == name).unwrap() as u16) }

/// A person who fights by the named doctrine.
fn person(lab: &Lab, id: u16, side: u8, by: &str) -> CombatantSetup {
    let mut fighter = human(lab, id, side);
    fighter.doctrine = doctrine(lab, by);
    fighter
}

/// Sure knowledge of how a technique looks as it starts, as training would give it.
fn knows_the_look(lab: &Lab, of: AbilityId) -> KnowledgeFact {
    KnowledgeFact { key: lab.pack.core.signature.unwrap(), subject: Subject::Ability(of), value: 1, confidence: 255, provenance: Provenance::Trained, last_confirmed: 0 }
}

/// Whether an ability is a speech act: tagged as one, or meant as one.
fn spoken(lab: &Lab, ability: AbilityId) -> bool {
    let def = &lab.pack.abilities[ability.index()];
    def.intents.contains(&IntentKind::Speech) || lab.pack.tag("speech").is_some_and(|tag| def.tags.contains(&tag))
}

/// Runs a fight with everyone deciding by doctrine except where `instead` answers, until
/// `until` says to stop at a decision. Returns the state and log as they then stand.
fn run(lab: &Lab, fight: &Setup, mut instead: impl FnMut(&a2_battle::ChoiceRequest) -> Option<ActionIntent>, mut until: impl FnMut(&a2_battle::ChoiceRequest, &Log) -> bool) -> (State, Log) {
    let mut battle = Battle::new(&lab.pack, fight, Recorder::Log);
    let mut minds = Doctrine::new(&lab.pack);
    loop {
        match battle.advance() {
            Step::Done(outcome) => return (battle.state().clone(),outcome.log),
            Step::Need(request) => {
                if until(&request, battle.log()) { break; }
                let choice = instead(&request).unwrap_or_else(|| minds.choose(&request.view));
                battle.submit(request.actor, choice).unwrap();
            }
        }
    }
    (battle.state().clone(), battle.log().clone())
}

/// Everything that followed from `root`, however indirectly, in log order.
fn caused_by(log: &Log, root: EventId) -> Vec<&Event> {
    let mut reached = vec![root];
    let mut out = Vec::new();
    for event in &log.events {
        if event.cause.is_some_and(|cause| reached.contains(&cause)) { reached.push(event.id); out.push(event); }
    }
    out
}

/// The resolutions of `ability` by `actor`, in order.
fn resolved(log: &Log, actor: u16, ability: AbilityId) -> Vec<&Event> {
    log.events.iter().filter(|event| matches!(event.kind, EventKind::ActionResolved { actor: by, ability: done, .. } if by.0 == actor && done == ability)).collect()
}

/// What a word must leave alone in whoever heard it: body, breath, footing, gear.
fn untouched(lab: &Lab, a: &Fighter, b: &Fighter, but: &[a2_battle::GaugeId]) -> Result<(), String> {
    for (index, (left, right)) in a.gauges.iter().zip(&b.gauges).enumerate() {
        if !but.iter().any(|gauge| gauge.index() == index) && left != right { return Err(format!("gauge {} differs: {left:?} against {right:?}", lab.pack.gauges[index].name)); }
    }
    if a.wounds != b.wounds { return Err("wounds differ".into()); }
    if a.parts != b.parts { return Err("parts differ".into()); }
    if a.gear != b.gear { return Err("gear differs".into()); }
    if (a.band, a.slot, &a.engaged, a.life) != (b.band, b.slot, &b.engaged, b.life) { return Err("place or state in the fight differs".into()); }
    Ok(())
}

#[test]
fn a_rally_lifts_morale_and_eases_stress_for_everyone_in_earshot() {
    let lab = lab();
    let (rally, morale) = (ability(&lab, "rally"), gauge(&lab, "morale"));
    let def = &lab.pack.abilities[rally.index()];
    let [Effect::Gauge { gauge: lifted, amount: a2_battle::expr::Quantity::Const(lift), .. },Effect::Ease {amount:_,who:_}] = def.effects[..] else { panic!("a rally restores morale and eases stress") };
    assert_eq!(lifted, morale);
    let earshot = def.reach.expect("a rally has an authored range");
    let mut heard = 0;
    for seed in 1..=40u64 {
        // The speaker stands in band 1; by seed the others stand nearer or farther, with nerve somewhere short of whole.
        let bands = [1u8, (seed % 2) as u8, 2, 3, 1, 3];
        let mut fight = setup(vec![person(&lab, 0, 2, "idle"), person(&lab, 1, 2, "idle"), person(&lab, 2, 2, "idle"), person(&lab, 3, 2, "idle"), person(&lab, 4, 1, "idle"), person(&lab, 5, 1, "idle")], seed);
        fight.arena.bands = 4;
        for (fighter, band) in fight.combatants.iter_mut().zip(bands) {
            fighter.placement.band = band;
            // Above the share at which nerve starts to show, so nothing else is in play.
            fighter.start_shares = vec![(morale, 410 + ((seed * 37 + u64::from(fighter.id.0) * 91) % 25) as i32)];
        }
        // One listener is already steady: there is nothing to lift.
        fight.combatants[2].start_shares.clear();
        let far_side = |request: &a2_battle::ChoiceRequest, _: &Log| request.actor.0 == 5 && request.view.now >= 40;
        let (mut says, mut silent) = (Single { want: rally, wait: lab.pack.core.wait }, Single { want: lab.pack.core.wait, wait: lab.pack.core.wait });
        let (with, log) = run(&lab, &fight, |request| (request.actor.0 == 0).then(|| says.choose(&request.view)), far_side);
        let (without, _) = run(&lab, &fight, |request| (request.actor.0 == 0).then(|| silent.choose(&request.view)), far_side);
        assert_eq!(with.now, without.now, "seed {seed}: the twins are compared at the same moment");

        let said = resolved(&log, 0, rally);
        assert!(!said.is_empty(), "seed {seed}: the rally was given");
        for event in caused_by(&log, said[0].id) {
            match event.kind {
                EventKind::SpeechAct { actor, ability, .. } => assert_eq!((actor.0, ability), (0, rally)),
                EventKind::Deed { actor, target, kind: a2_battle::tempo::Deed::Rallied } => {
                    assert_eq!(actor.0, 0);
                    let listener = &with.actors[usize::from(target.0)];
                    assert!(listener.side == with.actors[0].side && listener.band.abs_diff(with.actors[0].band) <= earshot, "seed {seed}: rally recorded an out-of-range listener");
                }
                EventKind::TideChanged { .. } => {}
                EventKind::StatusApplied { actor, status, .. } | EventKind::StatusExpired { actor, status, .. } => {
                    assert!(Some(status) == lab.pack.core.heartened || Some(status) == lab.pack.core.exultant, "seed {seed}: rally changed unrelated status {}", lab.pack.statuses[status.index()].name);
                    let listener = &with.actors[usize::from(actor.0)];
                    assert!(listener.side == with.actors[0].side && listener.band.abs_diff(with.actors[0].band) <= earshot, "seed {seed}: rally changed an out-of-range morale state");
                }
                EventKind::MoraleStateChanged { actor, .. } => {
                    let listener = &with.actors[usize::from(actor.0)];
                    assert!(listener.side == with.actors[0].side && listener.band.abs_diff(with.actors[0].band) <= earshot, "seed {seed}: rally changed an out-of-range morale state");
                }
                EventKind::GaugeChanged { actor, gauge, from, to } => {
                    assert_eq!(gauge, morale, "seed {seed}: a rally moved {}", lab.pack.gauges[gauge.index()].name);
                    assert!(to > from && to - from <= lift, "seed {seed}: nerve rose by at most what the rally gives: {from} to {to}");
                    let listener = &with.actors[usize::from(actor.0)];
                    assert!(listener.side == with.actors[0].side && listener.band.abs_diff(with.actors[0].band) <= earshot, "seed {seed}: {actor:?} was out of earshot or on the other side");
                    heard += 1;
                }
                other => panic!("seed {seed}: a rally caused {other:?}"),
            }
        }
        let stamina = lab.pack.core.stamina.unwrap();
        for (index, (a, b)) in with.actors.iter().zip(&without.actors).enumerate() {
            let changed_by_the_word = if index == 0 { vec![morale, stamina] } else { vec![morale] };
            untouched(&lab, a, b, &changed_by_the_word).unwrap_or_else(|error| panic!("seed {seed}, combatant {index}: {error}"));
            let moral_statuses = [lab.pack.core.heartened, lab.pack.core.exultant];
            let unrelated_statuses = |fighter: &Fighter| fighter.statuses.iter().filter(|status| !moral_statuses.contains(&Some(status.status))).map(|status| status.status).collect::<Vec<_>>();
            assert_eq!(unrelated_statuses(a), unrelated_statuses(b), "seed {seed}, combatant {index}");
            // An enemy may have watched the breath drawn and know that sign a little better, as with anything telegraphed; a listener learns nothing from being steadied.
            if a.side == with.actors[0].side { assert_eq!((&a.facts, &a.intents), (&b.facts, &b.intents), "seed {seed}, combatant {index}"); }
            let (nerve, plain) = (a.gauges[morale.index()], b.gauges[morale.index()]);
            let listening = a.side == with.actors[0].side && a.band.abs_diff(with.actors[0].band) <= earshot;
            if listening { assert!(nerve.cur >= plain.cur && nerve.cur - plain.cur <= lift && (nerve.cur > plain.cur || plain.cur == plain.max), "seed {seed}, combatant {index}: {} against {} unrallied", nerve.cur, plain.cur); }
            // The causal log above is the measure of who heard it. Later upkeep can
            // shift passive recovery between the two fights at the same global tick.
        }
    }
    assert!(heard >= 80, "the rally reached people: {heard} times");
}

#[test]
fn a_taunt_turns_one_enemy_on_the_speaker_and_touches_nothing() {
    let lab = lab();
    let (taunt, taunted) = (ability(&lab, "taunt"), status(&lab, "taunted"));
    // Where the enemy's blows were aimed while the taunt held: `(at the speaker, at the companion)`.
    let aimed = |seed: u64, speaks: bool| -> (u32, u32) {
        // The enemy would go for the lower id; the one who taunts is the higher.
        let fight = setup(vec![person(&lab, 0, 0, "idle"), person(&lab, 1, 0, "idle"), person(&lab, 2, 1, "swing")], seed);
        let mut says = Single { want: if speaks { taunt } else { lab.pack.core.wait }, wait: lab.pack.core.wait };
        let (state, log) = run(&lab, &fight, |request| (request.actor.0 == 1).then(|| says.choose(&request.view)), |request, _| request.view.now >= 90);
        let window = if speaks {
            let said = resolved(&log, 1, taunt);
            assert_eq!(said.len(), 1, "seed {seed}: one taunt inside its own cooldown");
            let caused = caused_by(&log, said[0].id);
            assert_eq!(caused.len(), 2, "seed {seed}: a taunt is the word and what it did to its hearer: {:?}", caused.iter().map(|event| event.kind.key()).collect::<Vec<_>>());
            assert!(matches!(caused[0].kind, EventKind::SpeechAct { actor, ability, target: Some(target) } if (actor.0, ability, target.0) == (1, taunt, 2)));
            assert!(matches!(caused[1].kind, EventKind::StatusApplied { actor, status, by: Some(by), .. } if (actor.0, status, by.0) == (2, taunted, 1)));
            // Being shouted at is not being fought: nobody is locked with anybody because of it.
            assert!(!log.events.iter().any(|event| event.tick == said[0].tick && matches!(event.kind, EventKind::Engaged { actor, .. } if actor.0 == 1)), "seed {seed}");
            (said[0].tick, said[0].tick + lab.pack.statuses[taunted.index()].duration)
        } else {
            assert!(!state.actors[2].statuses.iter().any(|held| held.status == taunted) && !log.events.iter().any(|event| matches!(event.kind, EventKind::SpeechAct { .. })));
            (0, u32::MAX)
        };
        let mut at = (0, 0);
        for event in &log.events {
            if let EventKind::ActionStarted { actor, target: Some(target), .. } = event.kind && actor.0 == 2 && event.tick > window.0 && event.tick < window.1 { if target.0 == 1 { at.0 += 1; } else { at.1 += 1; } }
        }
        at
    };
    let (mut goaded, mut plain) = ((0, 0), (0, 0));
    for seed in 1..=60 {
        let (with, without) = (aimed(seed, true), aimed(seed, false));
        goaded = (goaded.0 + with.0, goaded.1 + with.1);
        plain = (plain.0 + without.0, plain.1 + without.1);
    }
    assert!(plain.0 == 0 && plain.1 >= 60, "left alone the enemy goes for the companion: {plain:?}");
    assert!(goaded.0 >= 60 && goaded.1 == 0, "goaded, every blow it begins is at the one who goaded it: {goaded:?}");
}

/// A side in which everyone has something to say, against three who keep throwing the same skill.
fn chorus(lab: &Lab, seed: u64) -> Setup {
    let slant = ability(lab, "slant");
    let sword = a2_battle::FamilyId(lab.pack.families.iter().position(|def| def.name == "sword").unwrap() as u8);
    let mut voices = vec![person(lab, 0, 0, "marshal"), person(lab, 1, 0, "provoker"), person(lab, 2, 0, "lookout"), person(lab, 3, 0, "herald"), person(lab, 4, 0, "steadier"), person(lab, 5, 0, "soldier")];
    voices[0].leader = true;
    voices[0].build.abilities.push(ability(lab, "order-limbs"));
    voices[2].knowledge.push(knows_the_look(lab, slant));
    voices[3].knowledge.push(knows_the_look(lab, slant));
    voices[4].start_shares = vec![(gauge(lab, "morale"), 800)];
    for id in 6..9 {
        let mut enemy = person(lab, id, 1, "one-trick");
        enemy.build.proficiency = vec![(sword, 600)];
        voices.push(enemy);
    }
    setup(voices, seed)
}

#[test]
fn no_word_wounds_or_mends_in_the_pack_or_in_any_fight() {
    let lab = lab();
    // In the pack: nothing a speech act is made of can reach a body.
    fn bodily(lab: &Lab, effect: &Effect, morale: a2_battle::GaugeId) -> Option<&'static str> {
        match effect {
            Effect::Damage(_) => Some("damage"),
            Effect::Gauge { gauge, .. } if *gauge != morale && Some(*gauge)!=lab.pack.core.stress => Some("a bodily gauge"),
            Effect::Treat { .. } | Effect::Stabilize | Effect::Rouse { .. } => Some("treatment"),
            Effect::Wound { .. } | Effect::Sever { .. } => Some("a wound"),
            Effect::Push { .. } | Effect::Pull { .. } | Effect::Summon { .. } => Some("force"),
            Effect::Trigger { ability } => lab.pack.abilities[ability.index()].effects.iter().find_map(|inner| bodily(lab, inner, morale)),
            Effect::If { then, otherwise, .. } => then.iter().chain(otherwise).find_map(|inner| bodily(lab, inner, morale)),
            Effect::Repeat { effects, .. } => effects.iter().find_map(|inner| bodily(lab, inner, morale)),
            _ => None,
        }
    }
    let morale = gauge(&lab, "morale");
    let mut words = 0;
    for (index, def) in lab.pack.abilities.iter().enumerate() {
        if !spoken(&lab, AbilityId(index as u16)) { continue; }
        words += 1;
        if let Some(what) = def.effects.iter().find_map(|effect| bodily(&lab, effect, morale)) { panic!("the speech act `{}` carries {what}", def.name); }
    }
    assert!(words >= 6, "the pack has its speech acts: {words}");

    // A word moves morale and stress. An independently started action or reaction
    // may follow the word, but the word itself never harms or heals a body.
    let mut said = 0;
    for seed in 1..=200 {
        let outcome = a2_battle::resolve(&lab.pack, &chorus(&lab, seed), &mut Doctrine::new(&lab.pack), Recorder::Log);
        for event in &outcome.log.events {
            let EventKind::ActionResolved { ability, .. } = event.kind else { continue; };
            if !spoken(&lab, ability) { continue; }
            said += 1;
            let mut independent=Vec::new();
            for caused in caused_by(&outcome.log, event.id) {
                if matches!(caused.kind,EventKind::ActionStarted {..}|EventKind::Reacted {..})||caused.cause.is_some_and(|cause|independent.contains(&cause)) {independent.push(caused.id);continue;}
                match caused.kind {
                    EventKind::GaugeChanged { gauge, from, to, .. } => assert!((gauge == morale && to > from)||(Some(gauge)==lab.pack.core.stress&&to!=from), "seed {seed}: `{}` moved {} from {from} to {to}", lab.pack.abilities[ability.index()].name, lab.pack.gauges[gauge.index()].name),
                    EventKind::DamageApplied { .. } | EventKind::WoundCreated { .. } | EventKind::PartConditionChanged { .. } | EventKind::PartSevered { .. } | EventKind::ArmorDamaged { .. } | EventKind::Downed { .. }
                    | EventKind::Died { .. } | EventKind::Treated { .. } | EventKind::Stabilized { .. } | EventKind::AttackResolved { .. } | EventKind::Moved { .. } | EventKind::Engaged { .. } => panic!("seed {seed}: `{}` caused {}", lab.pack.abilities[ability.index()].name, caused.kind.key()),
                    _ => {}
                }
            }
        }
    }
    assert!(said >= 600, "words were said in those fights: {said}");
}

#[test]
fn speech_acts_are_chosen_by_doctrine_like_anything_else() {
    let lab = lab();
    // Who is expected to say what: the doctrine with the rule, and nobody else.
    let expected = [("order", 0u16), ("order-limbs", 0), ("taunt", 1), ("warning", 2), ("call-out", 3), ("rally", 4)];
    let mut heard = [0u32; 6];
    for seed in 1..=60 {
        // Nothing but the doctrine AI decides: no hand picks a word.
        let outcome = a2_battle::resolve(&lab.pack, &chorus(&lab, seed), &mut Doctrine::new(&lab.pack), Recorder::Log);
        for event in &outcome.log.events {
            let EventKind::SpeechAct { actor, ability, .. } = event.kind else { continue; };
            let name = lab.pack.abilities[ability.index()].name.as_str();
            let at = expected.iter().position(|(word, _)| *word == name).unwrap_or_else(|| panic!("seed {seed}: nobody here has a rule for `{name}`"));
            assert_eq!(actor.0, expected[at].1, "seed {seed}: `{name}` came from someone whose doctrine does not say it");
            // A word is an action like any other: begun on the speaker's own clock, then resolved.
            let done = outcome.log.get(event.cause.unwrap()).unwrap();
            assert!(matches!(done.kind, EventKind::ActionResolved { actor: by, ability: what, .. } if by == actor && what == ability));
            assert!(matches!(outcome.log.get(done.cause.unwrap()).unwrap().kind, EventKind::ActionStarted { actor: by, ability: what, .. } if by == actor && what == ability));
            heard[at] += 1;
        }
    }
    for ((word, _), count) in expected.iter().zip(heard) { assert!(count > 0, "`{word}` was never said in sixty fights"); }
}

/// The first slant thrown at the listener (combatant 0) by the enemy (combatant 2): the
/// sharpest reading the listener had of it, whether they set a dodge against it, and how it ended.
fn first_slant(lab: &Lab, log: &Log) -> Option<(u8, bool, a2_battle::Degree)> {
    let (slant, dodge) = (ability(lab, "slant"), ability(lab, "dodge"));
    let started = log.events.iter().find(|event| matches!(event.kind, EventKind::ActionStarted { actor, ability, target: Some(target), .. } if (actor.0, ability, target.0) == (2, slant, 0)))?;
    let landed = log.events.iter().find(|event| event.id > started.id && matches!(event.kind, EventKind::AttackResolved { attacker, ability, .. } if attacker.0 == 2 && ability == slant))?;
    let EventKind::AttackResolved { degree, .. } = landed.kind else { unreachable!() };
    let during = || log.events.iter().filter(|event| event.id > started.id && event.id < landed.id);
    let read = during().filter_map(|event| match event.kind { EventKind::ActionIntentObserved { observer, source, specificity, .. } if (observer.0, source.0) == (0, 2) => Some(specificity), _ => None }).max().unwrap_or(0);
    let dodged = during().any(|event| matches!(event.kind, EventKind::ActionStarted { actor, ability, .. } if actor.0 == 0 && ability == dodge));
    Some((read, dodged, degree))
}

/// Someone who only moves for a blow they can time, a companion, and an enemy with one skill.
fn watched_duel(lab: &Lab, companion: &str, seed: u64) -> Setup {
    let sword = a2_battle::FamilyId(lab.pack.families.iter().position(|def| def.name == "sword").unwrap() as u8);
    let mut fight = setup(vec![person(lab, 0, 0, "reader"), person(lab, 1, 0, companion), person(lab, 2, 1, "one-trick")], seed);
    fight.combatants[1].knowledge.push(knows_the_look(lab, ability(lab, "slant")));
    fight.combatants[2].build.proficiency = vec![(sword, 600)];
    fight
}

#[test]
fn a_warning_gives_the_listener_the_speakers_timing_and_only_that() {
    let lab = lab();
    let warning = ability(&lab, "warning");
    let (mut warned, mut alone, mut fights) = ((0u32, 0u32), (0u32, 0u32), 0);
    for seed in 1..=100 {
        let fight = watched_duel(&lab, "lookout", seed);
        let mut battle = Battle::new(&lab.pack, &fight, Recorder::Log);
        let mut minds = Doctrine::new(&lab.pack);
        // A timed cue need not reveal its primary target. This speaker warns from
        // its own reading without waiting to know the blow is aimed elsewhere.
        let outcome = loop {
            match battle.advance() {
                Step::Done(outcome) => break outcome,
                Step::Need(request) => {
                    let choice = if request.actor == ActorId(1) && request.view.intents.iter().any(|intent| intent.specificity >= 2 && intent.eta.is_some()) {
                        Single { want: warning, wait: lab.pack.core.wait }.choose(&request.view)
                    } else { minds.choose(&request.view) };
                    battle.submit(request.actor, choice).unwrap();
                }
            }
        };
        let log = &outcome.log;
        for said in resolved(log, 1, warning) {
            // What the speaker had read when they spoke is the most the listener can be handed.
            let sharpest = log.events.iter().filter(|event| event.id < said.id).filter_map(|event| match event.kind { EventKind::ActionIntentObserved { observer, specificity, .. } if observer.0 == 1 => Some(specificity), _ => None }).max().unwrap_or(0);
            for event in caused_by(log, said.id) {
                match event.kind {
                    EventKind::SpeechAct { actor, ability, .. } => assert_eq!((actor.0, ability), (1, warning)),
                    EventKind::ActionIntentObserved { observer, source, specificity, eta, .. } => {
                        assert_eq!((observer.0, source.0), (0, 2), "seed {seed}: the warning is for the companion and about the enemy");
                        assert!(specificity >= 2 && specificity <= sharpest && eta.is_some(), "seed {seed}: the listener is told when, no better than the speaker knew: {specificity} of {sharpest}");
                    }
                    other => panic!("seed {seed}: a warning caused {}", other.key()),
                }
            }
        }
        let control = a2_battle::resolve(&lab.pack, &watched_duel(&lab, "idle", seed), &mut Doctrine::new(&lab.pack), Recorder::Log);
        let (Some(with), Some(without)) = (first_slant(&lab, log), first_slant(&lab, &control.log)) else { continue; };
        fights += 1;
        // Alone, someone who has never seen the skill cannot time it and so does not move.
        assert!(without.0 < 2 && !without.1, "seed {seed}: unwarned, the listener read it at {} and dodged: {}", without.0, without.1);
        warned = (warned.0 + u32::from(with.0 >= 2), warned.1 + u32::from(with.1));
        alone = (alone.0 + u32::from(without.0 >= 2), alone.1 + u32::from(without.1));
    }
    assert!(fights >= 90, "the skill was thrown at the listener in {fights} fights");
    assert_eq!(alone, (0, 0));
    assert!(warned.0 * 2 >= fights && warned.1 * 3 >= fights, "warned in time to know when in {} of {fights} fights, and to move in {}", warned.0, warned.1);
}

#[test]
fn a_call_out_shares_what_the_speaker_is_sure_of_about_the_enemy_in_front_of_them_and_only_that() {
    let lab = lab();
    let (call, slant, firebolt) = (ability(&lab, "call-out"), ability(&lab, "slant"), ability(&lab, "firebolt"));
    let signature = lab.pack.core.signature.unwrap();
    let prisoners = a2_battle::FactKey(lab.pack.facts.iter().position(|def| def.name == "takes-prisoners").unwrap() as u16);
    let [Effect::Tell { share }] = lab.pack.abilities[call.index()].effects[..] else { panic!("a call-out is one telling") };
    let (mut told, mut fights) = (0, 0);
    for seed in 1..=100 {
        let mut fight = watched_duel(&lab, "herald", seed);
        if seed%2==0 {for actor in &mut fight.combatants[..2] {actor.company=Some(a2_battle::CompanyId(3));actor.start_statuses.push((status(&lab,"guild-one-voice"),1));}}
        let kind = Subject::Species(fight.combatants[2].species);
        // Beside the look of the skill: something sure about the enemy's kind, something half-known about it, and something sure about a thing nobody here can do.
        fight.combatants[1].knowledge.push(KnowledgeFact { key: prisoners, subject: kind, value: 1, confidence: 200, provenance: Provenance::Observed, last_confirmed: 0 });
        fight.combatants[1].knowledge.push(KnowledgeFact { key: lab.pack.facts.iter().position(|def| def.name == "weak-to").map(|index| a2_battle::FactKey(index as u16)).unwrap(), subject: kind, value: 0, confidence: 60, provenance: Provenance::Rumor, last_confirmed: 0 });
        fight.combatants[1].knowledge.push(knows_the_look(&lab, firebolt));
        // Stop at the first decision after the call was heard, to read the listener's mind as the words left it.
        let (state, log) = run(&lab, &fight, |_| None, |_, log| !resolved(log, 1, call).is_empty());
        let said = resolved(&log, 1, call);
        let caused = caused_by(&log, said[0].id);
        assert!(matches!(caused[0].kind, EventKind::SpeechAct { actor, ability, .. } if (actor.0, ability) == (1, call)));
        assert!(caused[1..].is_empty(),"a rumour must not produce a sure-learning event");
        let listener=&state.actors[0];
        let mut learned:Vec<_>=listener.facts.iter().map(|fact|(fact.key,fact.subject)).collect();learned.sort();
        let mut expected=vec![(signature,Subject::Ability(slant)),(prisoners,kind)];expected.sort();
        assert_eq!(learned,expected,"seed {seed}: only what was sure and about an opponent was heard");
        for fact in &listener.facts {
            let source=fight.combatants[1].knowledge.iter().find(|known|(known.key,known.subject)==(fact.key,fact.subject)).unwrap();
            assert_eq!((fact.value,fact.provenance,i32::from(fact.confidence)),(source.value,Provenance::Briefed,a2_battle::num::pm(i32::from(source.confidence),share)),"guild speech keeps the authored rumour share");
            assert!(fact.confidence<lab.pack.rules.known_confidence,"words alone cannot establish certainty");
        }
        // The speaker keeps what they knew, and nobody on the other side heard anything.
        assert_eq!(state.actors[1].facts.len(), 4);
        assert!(state.actors[2].facts.iter().all(|fact| fact.provenance == Provenance::Observed), "seed {seed}");
        told += 1;

        // Even uncertain knowledge may improve a reading; it never makes it worse.
        let outcome = a2_battle::resolve(&lab.pack, &fight, &mut Doctrine::new(&lab.pack), Recorder::Log);
        let control = a2_battle::resolve(&lab.pack, &watched_duel(&lab, "idle", seed), &mut Doctrine::new(&lab.pack), Recorder::Log);
        let (Some(with), Some(without)) = (first_slant(&lab, &outcome.log), first_slant(&lab, &control.log)) else { continue; };
        fights += 1;
        assert!(without.0 < 2 && !without.1, "seed {seed}");
        assert!(with.0>=without.0,"seed {seed}: hearing the rumour did not worsen the first reading");
    }
    assert_eq!(told, 100);
    assert!(fights>=90,"the rumour was compared against {fights} first skills");
}

#[test]
fn an_order_is_a_leaders_word_and_changes_only_what_the_side_goes_for() {
    let mut lab = lab();
    // Keep the target preference experiment independent of structural lethality.
    for ability in &mut lab.pack.abilities {for effect in &mut ability.effects {if let Effect::Damage(spec)=effect {spec.power=a2_battle::pack::Power::Fixed(0);spec.on_hit.clear();spec.on_contact.clear();}}}
    let (order, limbs) = (ability(&lab, "order"), ability(&lab, "order-limbs"));
    let limb = lab.pack.tag("limb").unwrap();
    // A leader or not, two who weigh for themselves, and two enemies standing still: the nearer to hand already hurt.
    let field = |leads: bool, seed: u64| {
        let mut fight = setup(vec![person(&lab, 0, 0, "marshal"), person(&lab, 1, 0, "soldier"), person(&lab, 2, 0, "soldier"), person(&lab, 3, 1, "idle"), person(&lab, 4, 1, "idle")], seed);
        fight.combatants[0].leader = leads;
        fight.combatants[0].build.abilities.push(limbs);
        fight.combatants[3].start_shares = vec![(lab.pack.core.vitality, 600)];
        fight
    };
    // Whom the two began blows at, `(the hurt one, the whole one)`, from `after` on.
    let aimed = |log: &Log, after: u32| {
        let mut at = (0, 0);
        for event in &log.events { if let EventKind::ActionStarted { actor, target: Some(target), .. } = event.kind && matches!(actor.0, 1 | 2) && event.tick > after { if target.0 == 3 { at.0 += 1; } else { at.1 += 1; } } }
        at
    };
    for seed in 1..=30 {
        let stop = |request: &a2_battle::ChoiceRequest, _: &Log| request.view.now >= 70;
        let (state, log) = run(&lab, &field(true, seed), |_| None, stop);
        let said = resolved(&log, 0, order);
        assert_eq!(said.len(), 1, "seed {seed}");
        let caused = caused_by(&log, said[0].id);
        assert!(caused.len() == 1 && matches!(caused[0].kind, EventKind::SpeechAct { actor, ability, target: Some(target) } if (actor.0, ability, target.0) == (0, order, 4)), "seed {seed}: an order is the word and nothing else in the log");
        // Both orders stand side by side: who, and where.
        assert_eq!(resolved(&log, 0, limbs).len(), 1, "seed {seed}");
        assert_eq!(state.sides[0].orders, [Order::FocusTarget(ActorId(4)), Order::FocusPart(limb)], "seed {seed}");
        assert!(state.sides[1].orders.is_empty());
        let obeyed = aimed(&log, said[0].tick);
        assert!(obeyed.1 >= 2 && obeyed.0 == 0, "seed {seed}: once named, the whole one is who they go for: {obeyed:?}");

        // The same people with nobody leading: the word is not theirs to give, and the two do as they would.
        let (state, log) = run(&lab, &field(false, seed), |_| None, stop);
        assert!(state.sides[0].orders.is_empty() && !log.events.iter().any(|event| matches!(event.kind, EventKind::SpeechAct { .. })), "seed {seed}");
        let unled = aimed(&log, 0);
        assert!(unled.0 >= 2 && unled.1 == 0, "seed {seed}: unled, they go for the one already hurt: {unled:?}");
    }
    // Said by someone who does not lead, through no doctrine at all, it is noise.
    let mut fight = field(false, 1);
    fight.script = vec![a2_battle::ScriptStep { when: a2_battle::ScriptWhen::At(5), action: a2_battle::ScriptAction::Effect(ActorId(1), Effect::Order { part: None }) }];
    let (state, _) = run(&lab, &fight, |_| None, |request, _| request.view.now >= 20);
    assert!(state.sides.iter().all(|side| side.orders.is_empty()));
}
