//! Public World encounter admission, terminal settlement and retained-fight replay.
//! Private medical and condition callbacks are not callable from this adapter.

use a2_base::{Permille, SimTime};
use a2_base::ids::{BossId, PlayerId};
use a2_battle::{Battle, Recorder};
use a2_protocol::{Action, EncounterPolicy, Turn};
use a2_sim::World;

/// Advance only retained encounters: no ordinary episode completion or new decision
/// is hidden in the check. Restore uses the complete canonical world snapshot.
pub fn settle_retained(world: &mut World, restore_each: bool) -> Result<u32, String> {
    let mut work = 0u32;
    while let Some(next) = world.next_encounter_instant() {
        if work >= 100_000 { return Err("settlement occurrence budget exhausted".into()); }
        let used = world.advance_encounters_through(next, 1)?;
        if used != 1 { return Err("due retained encounter made no progress".into()); }
        work += used;
        world.item_ownership()?;
        world.money_conservation()?;
        if restore_each {
            *world = World::restore(&world.content, &world.battle, &world.snapshot())?;
        }
    }
    Ok(work)
}

fn admit(boss: bool, level: u8) -> Result<World, String> {
    let mut world = super::world::fresh(2);
    // Isolate encounter advancement from voluntary wakes while preserving the
    // condition-end entries required by the admitted world snapshot.
    world.queue.retain(|_, event| !matches!(event, a2_sim::state::EventKind::Wake { .. }));
    world.live_encounters = true;
    let location = if boss {
        world.content.bosses[0].location
    } else {
        world.content.locations.iter().find(|location| !location.safe && location.encounter_table.is_some()
            && location.encounters_per_hour > 0 && world.locations[location.id.index()].pool > 0)
            .ok_or("shipped pack has no populated hunt ground")?.id
    };
    let player = &mut world.players[0];
    player.body.location = location;
    player.body.level = level;
    player.body.hp = player.body.hp_max;
    player.policy.encounters = EncounterPolicy::AlwaysFight;
    player.policy.retreat_below = Permille::ZERO;
    let report = world.apply(PlayerId(0), Turn {
        acts: Vec::new(), action: if boss { Action::FightBoss } else { Action::Hunt { hours: 1 } },
    });
    if report.action_failure.is_some() || !report.act_failures.is_empty() {
        return Err(format!("encounter admission failed: {report:?}"));
    }
    world.validate_invariants()?;
    Ok(world)
}

/// The item's world identity is carried as provenance + 1 in the battle loadout.
pub fn check_import(world: &World) -> Result<(), String> {
    world.item_ownership()?;
    for encounter in world.active_encounters.iter().filter(|encounter| !encounter.settled) {
        for (slot, &player) in encounter.participants.iter().enumerate() {
            let binding = world.encounter_owners[player.index()].ok_or("missing body owner")?;
            if binding.id != encounter.id || binding.actor.index() != slot {
                return Err("body owner identity mismatch".into());
            }
            for gear in &encounter.owner_setup().combatants[slot].equipment {
                if gear.provenance == 0 { continue; }
                let item = world.items.get(usize::try_from(gear.provenance - 1).map_err(|_| "item provenance overflow")?)
                    .ok_or("equipment provenance names no world item")?;
                if item.owner != a2_sim::ItemOwner::Player(player)
                    || !world.players[player.index()].unique_items.contains(&item.id) {
                    return Err("equipment provenance has another owner".into());
                }
            }
        }
    }
    Ok(())
}

pub fn check_carried_bodies(world: &World) -> Result<(), String> {
    for encounter in world.active_encounters.iter().filter(|encounter| encounter.settled) {
        let engine = Battle::try_restore(&world.battle, &encounter.engine_snapshot)?;
        let carries = engine.carryover();
        for (slot, &player) in encounter.participants.iter().enumerate() {
            // Later encounters can replace this projection; compare the latest one.
            if world.active_encounters.iter().any(|later| later.settled && later.id > encounter.id
                && later.participants.contains(&player)) { continue; }
            let body = &world.players[player.index()].fighting;
            let carry = &carries[slot];
            if body.life != Some(carry.status) || body.blood != Some(carry.blood)
                || body.next_injury != carry.next_injury {
                return Err("settled body physiology or injury cursor differs from carryover".into());
            }
            for injury in &carry.injuries {
                let known = body.injuries.iter().find(|known| known.id == injury.id)
                    .ok_or("settled body lost an injury identity")?;
                if known.part != injury.part.0 || known.wound != injury.wound.map(|wound| wound.0)
                    || known.condition != injury.condition || known.damage != injury.damage
                    || known.detached != injury.detached || known.care != injury.care
                    || known.treated != injury.treated || known.bled != injury.bled {
                    return Err("settled body injury state differs from carryover".into());
                }
            }
        }
    }
    Ok(())
}

/// Replay compares causal state and typed carryover; presentation trace is excluded.
pub fn check_replay(world: &World) -> Result<(), String> {
    for record in &world.fights {
        let log = record.resolve(&world.battle, Recorder::Log);
        let full = record.resolve(&world.battle, Recorder::Full);
        let off = record.resolve(&world.battle, Recorder::Off);
        if log.state_digest != record.digest || full.state_digest != record.digest
            || off.state_digest != record.digest || log.carryover != full.carryover
            || log.carryover != off.carryover || log.log != full.log
            || log.deaths != full.deaths || log.phases != full.phases
            || log.impacts != full.impacts || log.contribution != full.contribution {
            return Err("retained fight replay or recorder changes causal result".into());
        }
        if let Some(encounter) = world.active_encounters.iter().find(|encounter|
            encounter.id.episode == record.episode && encounter.id.index == record.encounter_index) {
            let engine = Battle::try_restore(&world.battle, &encounter.engine_snapshot)?;
            if engine.carryover() != log.carryover { return Err("terminal frame differs from replay carryover".into()); }
        }
    }
    Ok(())
}

/// Unremarkable hunts may have no retained FightRecord. Their real retained
/// execution frame still supplies the original setup, choices and terminal state.
pub fn check_terminal_frames(world: &World) -> Result<(), String> {
    for encounter in world.active_encounters.iter().filter(|encounter| encounter.settled) {
        if !encounter.boundaries.is_empty() { return Err("unrecorded boundary replay is outside this frame slice".into()); }
        let mut engine = Battle::try_restore(&world.battle, &encounter.engine_snapshot)?;
        let a2_battle::engine::BoundedStep::Done(expected) = engine.advance_through(u32::MAX, 1)
            else { return Err("settled frame is not terminal".into()); };
        let replay = |recorder| {
            let mut actors: Vec<_> = encounter.choices.iter().map(|(actor, _)| *actor).collect();
            actors.sort(); actors.dedup();
            let mut chosen = a2_sim::bridge::Chosen::new(&world.battle, &actors, encounter.choices.iter().cloned());
            let outcome = a2_battle::resolve(&world.battle, encounter.owner_setup(), &mut chosen, recorder);
            if chosen.waiting.is_some() { return Err("terminal frame omits a replay choice".to_string()); }
            Ok(outcome)
        };
        let log = replay(Recorder::Log)?;
        let full = replay(Recorder::Full)?;
        let off = replay(Recorder::Off)?;
        for outcome in [&log, &full, &off] {
            if outcome.state_digest != expected.state_digest || outcome.carryover != expected.carryover
                || outcome.deaths != expected.deaths || outcome.impacts != expected.impacts
                || outcome.phases != expected.phases || outcome.results != expected.results
                || outcome.contribution != expected.contribution || outcome.learned != expected.learned
                || outcome.social != expected.social || outcome.duration != expected.duration {
                return Err("terminal frame replay changes selected causal semantics".into());
            }
        }
        // Producing Done drains the engine log before the world stores its terminal
        // snapshot. That frame still retains causal state, not the returned log.
        if log.log != full.log { return Err("recorder changes the replayed causal log".into()); }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hunt_settlement_restore_and_terminal_retry_preserve_complete_world() {
        let mut world = admit(false, 30).unwrap();
        let next = world.next_encounter_instant().expect("hunt admits real work");
        assert_eq!(world.advance_encounters_through(next, 1).unwrap(), 1);
        assert!(!world.active_encounters.is_empty());
        check_import(&world).unwrap();
        let mut uninterrupted = world.clone();
        assert!(settle_retained(&mut world, true).unwrap() > 0);
        settle_retained(&mut uninterrupted, false).unwrap();
        assert_eq!(world.snapshot(), uninterrupted.snapshot());
        assert!(world.fight_count > 0);
        assert!(world.active_encounters.iter().any(|encounter| encounter.settled),
            "a real terminal execution frame must witness the comparison");
        check_terminal_frames(&world).unwrap();
        check_carried_bodies(&world).unwrap();
        assert!(world.encounter_owners.iter().all(Option::is_none));
        let snapshot = world.snapshot();
        assert_eq!(world.advance_encounters_through(SimTime(360).into(), 100).unwrap(), 0);
        assert_eq!(world.snapshot(), snapshot, "retry preserves clock, bodies, inventory, money and receipts");
        let mut restored = World::restore(&world.content, &world.battle, &snapshot).unwrap();
        assert_eq!(restored.advance_encounters_through(SimTime(360).into(), 100).unwrap(), 0);
        assert_eq!(restored.snapshot(), snapshot);
    }

    #[test]
    fn boss_reward_has_one_causal_fight_and_survives_terminal_retry() {
        let mut world = admit(true, 100).unwrap();
        let boss = BossId(0);
        let starting_items = world.items.len();
        settle_retained(&mut world, true).unwrap();
        assert!(world.bosses[boss.index()].fallen.is_some(), "control must defeat the real boss");
        assert_eq!(world.bosses[boss.index()].hp, 0);
        assert_eq!(world.bosses[boss.index()].engaged_by, None);
        assert_eq!(world.fight_count, 1);
        let names: Vec<_> = world.chronicle.iter().map(|event| world.content.chronicle_kinds[event.kind.index()].name.as_str()).collect();
        assert_eq!(names.iter().filter(|name| **name == "boss-cleared").count(), 1);
        assert_eq!(names.iter().filter(|name| **name == "last-attack").count(), 1);
        let reward = world.content.bosses[boss.index()].reward;
        assert_eq!(world.items[starting_items..].iter().filter(|item| item.kind == reward).count(), 1);
        assert!(world.money_sources > 0);
        check_replay(&world).unwrap();
        check_carried_bodies(&world).unwrap();
        let snapshot = world.snapshot();
        assert_eq!(world.advance_encounters_through(SimTime(360).into(), 100).unwrap(), 0);
        assert_eq!(world.snapshot(), snapshot);
    }

    #[test]
    fn duplicated_body_owner_and_changed_identity_are_rejected_on_restore() {
        let mut world = admit(false, 30).unwrap();
        let next = world.next_encounter_instant().unwrap();
        world.advance_encounters_through(next, 1).unwrap();
        let mut duplicate = world.clone();
        let mut second = duplicate.active_encounters[0].clone();
        second.id.index += 1;
        duplicate.active_encounters.push(second);
        assert!(World::restore(&duplicate.content, &duplicate.battle, &duplicate.snapshot()).is_err());
        let mut changed = world.clone();
        changed.encounter_owners[0].as_mut().unwrap().id.index += 1;
        assert!(World::restore(&changed.content, &changed.battle, &changed.snapshot()).is_err());
        assert!(World::restore(&world.content, &world.battle, &world.snapshot()).is_ok());
    }

    #[test]
    fn admitted_supply_cap_controls_real_consumption_and_survives_restore() {
        let mut world = admit(false, 30).unwrap();
        let kind = world.content.items.iter().find(|item|
            world.content.remedy_kind(item.id) == Some(a2_content::RemedyKind::QuickDraught))
            .expect("shipped pack has a quick draught").id;
        world.gain_graded(PlayerId(0), kind, 2, 2, Some(a2_sim::ledger::Source::Dropped)).unwrap();
        world.players[0].apothecary.belt = vec![(kind, 2)];
        world.players[0].body.hp = (world.players[0].body.hp_max / 10).max(1);
        let next = world.next_encounter_instant().unwrap();
        world.advance_encounters_through(next, 1).unwrap();
        let id = world.active_encounters[0].id;
        let mut capped = world.clone();
        capped.cap_encounter_supplies(id, PlayerId(0), &[]).unwrap();
        assert!(!world.active_encounters[0].owner_setup().combatants[0].consumables.is_empty());
        assert!(capped.active_encounters[0].owner_setup().combatants[0].consumables.is_empty());
        settle_retained(&mut world, true).unwrap();
        settle_retained(&mut capped, true).unwrap();
        assert!(world.encounter_consumed(id, PlayerId(0)).unwrap().iter().any(|(item, quantity)|
            *item == kind && *quantity > 0), "positive control must consume the actual draught");
        assert!(capped.encounter_consumed(id, PlayerId(0)).unwrap().is_empty());
        let snapshot = world.snapshot();
        assert_eq!(world.advance_encounters_through(SimTime(360).into(), 100).unwrap(), 0);
        assert_eq!(world.snapshot(), snapshot, "retry cannot charge the draught again");
    }

    #[test]
    fn carried_injury_keeps_its_identity_through_live_settlement_and_restore() {
        let mut world = admit(false, 30).unwrap();
        let mut injury = a2_sim::bridge::Wounding::fresh(0, None, 1, false, false, world.time, None);
        injury.id = a2_battle::InjuryInstanceId(42);
        injury.condition = a2_battle::Condition::Wounded;
        injury.damage = 1;
        world.players[0].fighting.injuries.push(injury);
        world.players[0].fighting.next_injury = 43;
        world.validate_invariants().unwrap();
        let next = world.next_encounter_instant().unwrap();
        world.advance_encounters_through(next, 1).unwrap();
        let imported = &world.active_encounters[0].owner_setup().combatants[0];
        assert!(imported.injuries.iter().any(|injury| injury.id.0 == 42));
        assert_eq!(imported.next_injury, 43);
        settle_retained(&mut world, true).unwrap();
        assert!(world.players[0].fighting.injuries.iter().any(|injury| injury.id.0 == 42));
        assert!(world.players[0].fighting.next_injury >= 43);
        check_carried_bodies(&world).unwrap();
    }
}
