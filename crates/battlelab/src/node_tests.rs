//! Spec nodes in the engine: what a held node gives, how its level counts, and when it
//! gives nothing. The nodes here are fixtures; the shipped knacks are measured in
//! `tournament`.

use a2_battle::pack::Tuned;
use a2_battle::record::{Detail, EventKind};
use a2_battle::{Battle, Decider, Doctrine, HeldNode, Recorder, SpecNodeId, Step};

use crate::lab::Lab;
use crate::tests::{Single, ability, extended, human, setup};

const FIXTURE: &str = r#"ability "drill-thrust" tags="melee drill pointed" {
    intent "damage" "single"
    phases startup=10 resolve=1 recovery=10
    selector "enemy"
    effect "damage" scale=1000
}
spec "spear-drill" family="spear" levels=3 {
    ability "drill-thrust"
    modifier stat="accuracy" kind="flat" amount=5 per-stack=#true
    modifier stat="guard" kind="flat" amount=7
}
spec "all-tunes" levels=5 {
    tune "basic" accuracy=6 power=100 startup=-100 per-level=#true
    tune "basic" accuracy=1
    tune "basic" power=500 when="cmp(ticks-since(battle-start), le, const(30))"
    tune "defensive" guard=4 evasion=3 toll=-100 per-level=#true
}
"#;

fn node(lab: &Lab, name: &str, level: u8) -> HeldNode { HeldNode { node: SpecNodeId(lab.pack.spec_nodes.iter().position(|def| def.name == name).unwrap() as u16), level } }

fn armed(lab: &Lab, id: u16, side: u8, weapon: &str) -> a2_battle::CombatantSetup {
    let mut fighter = human(lab, id, side);
    let piece = lab.pack.equipment.iter().position(|def| def.name == weapon).unwrap();
    fighter.equipment = vec![a2_battle::Equipped {visor_open:false,part:None, slot: lab.pack.equipment[piece].slot, equipment: a2_battle::EquipmentId(piece as u16), integrity: lab.pack.equipment[piece].integrity, quality: 1000, provenance: 0 }];
    fighter
}

/// Runs a duel in which combatant 0 does `first` whenever it can and combatant 1 does `second`.
fn scripted(lab: &Lab, fight: &a2_battle::Setup, first: &str, second: &str) -> a2_battle::Outcome {
    let mut battle = Battle::new(&lab.pack, fight, Recorder::Full);
    let mut deciders = [Single { want: ability(lab, first), wait: lab.pack.core.wait }, Single { want: ability(lab, second), wait: lab.pack.core.wait }];
    loop {
        match battle.advance() {
            Step::Done(outcome) => return *outcome,
            Step::Need(request) => { let intent = deciders[usize::from(request.actor.0)].choose(&request.view); battle.submit(request.actor, intent).unwrap(); }
        }
    }
}

/// One `Tuned` record of a trace: the tick of the event it explains, what was changed and by how much.
type Noted = (u32, Tuned, i32);

/// Every `Tuned` record of the trace attached to an event `pick` accepts.
fn tuned(outcome: &a2_battle::Outcome, pick: impl Fn(&EventKind) -> bool) -> Vec<Noted> {
    let trace = outcome.trace.as_ref().unwrap();
    outcome.log.events.iter().filter(|event| pick(&event.kind)).flat_map(|event| trace.for_event(event.id).filter_map(move |detail| match detail { Detail::Tuned { what, amount, .. } => Some((event.tick, *what, *amount)), _ => None })).collect()
}

#[test]
fn a_node_gives_its_modifiers_by_level_and_its_techniques_through_the_weapon_it_asks_for() {
    let (dir, lab) = extended("node-family", FIXTURE);
    std::fs::remove_dir_all(dir).unwrap();
    let (accuracy, guard) = (lab.pack.core.accuracy.unwrap(), lab.pack.core.guard.unwrap());
    let drill = ability(&lab, "drill-thrust");
    let stats = |weapon: &str, level: Option<u8>| {
        let mut fighter = armed(&lab, 0, 0, weapon);
        fighter.build.nodes.extend(level.map(|level| node(&lab, "spear-drill", level)));
        let battle = Battle::new(&lab.pack, &setup(vec![fighter, human(&lab, 1, 1)], 1), Recorder::Off);
        let me = &battle.state().actors[0];
        (me.stats[accuracy.index()], me.stats[guard.index()], me.abilities.iter().find(|known| known.ability == drill).map(|known| known.via))
    };
    let plain = stats("spear", None);
    assert_eq!(plain.2, None, "nobody has the drilled thrust without the node");
    for level in 1..=3 {
        let held = stats("spear", Some(level));
        assert_eq!((held.0 - plain.0, held.1 - plain.1), (5 * i32::from(level), 7), "level {level}: the marked modifier counts once a level, the other once");
        assert!(matches!(held.2, Some(Some(_))), "the technique is used through the spear");
    }
    // The same node in the hands of someone with a sword: nothing of it.
    assert_eq!(stats("longsword", Some(3)), stats("longsword", None));
}

#[test]
fn a_tune_changes_the_tagged_technique_of_its_holder_by_level_and_nothing_else() {
    let (dir, lab) = extended("node-tunes", FIXTURE);
    std::fs::remove_dir_all(dir).unwrap();
    for level in [1u8, 4] {
        let mut holder = human(&lab, 0, 0);
        holder.build.nodes.push(node(&lab, "all-tunes", level));
        let outcome = scripted(&lab, &setup(vec![holder.clone(), human(&lab, 1, 1)], 3), "slash", "wait");
        let level = i32::from(level);
        // A plain cut is tagged `basic`: its startup is shortened as it begins, and its blow is truer and heavier.
        let begun = tuned(&outcome, |kind| matches!(kind, EventKind::ActionStarted { actor, .. } if actor.0 == 0));
        assert!(!begun.is_empty() && begun.iter().all(|&(_, what, amount)| (what, amount) == (Tuned::Startup, -100 * level)), "{begun:?}");
        let timing = outcome.log.events.iter().find(|event| matches!(event.kind, EventKind::ActionStarted { actor, .. } if actor.0 == 0)).and_then(|event| outcome.trace.as_ref().unwrap().for_event(event.id).find_map(|detail| match detail { Detail::Timing { base, .. } => Some(*base), _ => None })).unwrap();
        assert_eq!(timing, (12 * (1000 - 100 * level as u32)) / 1000, "ten ticks of wind-up and two of delivery, less a tenth a level");
        let struck = tuned(&outcome, |kind| matches!(kind, EventKind::AttackResolved { attacker, .. } if attacker.0 == 0));
        let (early, late): (Vec<Noted>, Vec<Noted>) = struck.into_iter().partition(|(tick, _, _)| *tick <= 30);
        assert!(early.contains(&(early[0].0, Tuned::Accuracy, 6 * level + 1)) && early.contains(&(early[0].0, Tuned::Power, 100 * level + 500)), "the opening blow has the conditional share too: {early:?}");
        assert!(late.iter().any(|&(_, what, amount)| (what, amount) == (Tuned::Power, 100 * level)) && !late.iter().any(|&(_, what, amount)| what == Tuned::Power && amount != 100 * level), "after the first moments the condition no longer holds: {late:?}");
        // A measured cut is not `basic`, and the other fighter holds no node: neither is touched.
        let measured = scripted(&lab, &setup(vec![holder, human(&lab, 1, 1)], 3), "aimed-cut", "slash");
        assert!(tuned(&measured, |kind| matches!(kind, EventKind::ActionStarted { .. } | EventKind::AttackResolved { .. })).is_empty());
    }
}

#[test]
fn a_guard_and_a_dodge_are_tuned_while_they_are_held() {
    let (dir, lab) = extended("node-held", FIXTURE);
    std::fs::remove_dir_all(dir).unwrap();
    let level = 3;
    let mut holder = human(&lab, 0, 0);
    holder.build.nodes.push(node(&lab, "all-tunes", level));
    let level = i32::from(level);
    let guarded = scripted(&lab, &setup(vec![holder.clone(), human(&lab, 1, 1)], 5), "guard", "slash");
    let trace = guarded.trace.as_ref().unwrap();
    let blocked = guarded.log.events.iter().find(|event| matches!(event.kind, EventKind::GuardResolved { defender, held: true, .. } if defender.0 == 0)).expect("a held guard meets a cut");
    let EventKind::GuardResolved { absorbed, .. } = blocked.kind else { unreachable!() };
    let plain = scripted(&lab, &setup(vec![human(&lab, 0, 0), human(&lab, 1, 1)], 5), "guard", "slash");
    let score = |outcome: &a2_battle::Outcome| outcome.log.events.iter().find(|event| matches!(event.kind, EventKind::GuardResolved { defender, .. } if defender.0 == 0)).and_then(|event| outcome.trace.as_ref().unwrap().for_event(event.id).find_map(|detail| match detail { Detail::Guard { guard, .. } => Some(*guard), _ => None })).unwrap();
    assert_eq!(score(&guarded) - score(&plain), 4 * level, "the guard score rises by the tune");
    let paid = trace.for_event(blocked.id).find_map(|detail| match detail { Detail::Guard { stamina, poise, .. } => Some((*stamina, *poise)), _ => None }).unwrap();
    let price = |permille: i32| absorbed * permille / 1000 * (1000 - 100 * level) / 1000;
    assert_eq!(paid, (price(900), price(2500)), "what the guard costs falls by the tune: {absorbed} stopped");
    let noted: Vec<(Tuned, i32)> = trace.for_event(blocked.id).filter_map(|detail| match detail { Detail::Tuned { what, amount, .. } => Some((*what, *amount)), _ => None }).collect();
    assert_eq!(noted, vec![(Tuned::Guard, 4 * level), (Tuned::Toll, -100 * level)]);
    // A dodge under way is slipped by more; a cut landing on someone doing anything else is not.
    let slipped = scripted(&lab, &setup(vec![holder, human(&lab, 1, 1)], 5), "dodge", "slash");
    let evasions = tuned(&slipped, |kind| matches!(kind, EventKind::AttackResolved { target, .. } if target.0 == 0));
    assert!(!evasions.is_empty() && evasions.iter().all(|&(_, what, amount)| (what, amount) == (Tuned::Evasion, 3 * level)), "{evasions:?}");
    let dodging = lab.pack.statuses.iter().position(|def| def.name == "dodging").unwrap();
    let under_way = |tick: u32| slipped.log.events.iter().any(|event| matches!(event.kind, EventKind::StatusApplied { actor, status, .. } if actor.0 == 0 && status.index() == dodging) && event.tick <= tick && tick <= event.tick + 6);
    assert!(evasions.iter().all(|&(tick, _, _)| under_way(tick)), "only blows that land while the dodge lasts");
}

#[test]
#[should_panic(expected = "outside 1..=3")]
fn a_node_cannot_be_held_above_its_levels() {
    let (dir, lab) = extended("node-level", FIXTURE);
    std::fs::remove_dir_all(dir).unwrap();
    let mut holder = armed(&lab, 0, 0, "spear");
    holder.build.nodes.push(node(&lab, "spear-drill", 4));
    a2_battle::resolve(&lab.pack, &setup(vec![holder, human(&lab, 1, 1)], 1), &mut Doctrine::new(&lab.pack), Recorder::Off);
}

#[test]
#[should_panic(expected = "held twice")]
fn a_node_cannot_be_held_twice() {
    let (dir, lab) = extended("node-twice", FIXTURE);
    std::fs::remove_dir_all(dir).unwrap();
    let mut holder = human(&lab, 0, 0);
    holder.build.nodes = vec![node(&lab, "all-tunes", 1), node(&lab, "all-tunes", 2)];
    a2_battle::resolve(&lab.pack, &setup(vec![holder, human(&lab, 1, 1)], 1), &mut Doctrine::new(&lab.pack), Recorder::Off);
}
