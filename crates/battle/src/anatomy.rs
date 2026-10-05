//! What a blow does to a body: part damage, categorical wounds, the condition ladder,
//! severing, and the state-based checks that turn injuries into consequences.

use crate::engine::{Battle, Ctx};
use crate::expr::Moment;
use crate::ids::*;
use crate::num::{RngTag, pm, share, stream};
use crate::pack::*;
use crate::record::{Condition, Degree, Detail, EventKind};
use crate::setup::LifeState;

impl Battle<'_> {
    /// Applies damage that got past every defense. Returns the vitality lost.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn wound(&mut self, target: usize, part: Option<usize>, delivered: i32, transfer: i32, channel: ChannelId, degree: Degree, by: Option<usize>, cause: EventId, ctx: Ctx, force: i32) -> i32 {
        let pack = self.pack;
        let rules = &pack.rules;
        if delivered <= 0 && transfer <= 0 { return 0; }
        let channel_def = &pack.channels[channel.index()];
        let target_id = self.st.actors[target].id;
        let by_id = by.map(|by| self.st.actors[by].id);
        let body = &pack.bodies[self.st.actors[target].body.index()];
        let vital_share = part.map_or(1000, |part| body.parts[part].vital_share);
        let loss = pm(delivered.max(0), vital_share) + transfer;
        let event = self.emit(EventKind::DamageApplied { target: target_id, by: by_id, part: part.map(|part| PartId(part as u8)), channel, amount: delivered.max(0), vitality: loss }, Some(cause));
        self.detail(event, Detail::Penetration { power: force, delivered, part_damage: if part.is_some() { delivered.max(0) } else { 0 }, vitality: loss, transfer });
        let vitality_max = self.st.actors[target].gauges[pack.core.vitality.index()].max;
        let lost = -self.change_gauge(target, pack.core.vitality, -loss, event, false);
        let mut shock = pm(delivered.max(0), channel_def.shock);
        if let Some(part) = part && delivered > 0 {
            let def = &body.parts[part];
            self.st.actors[target].parts[part].damage += delivered;
            // The wound is chosen by how deep this one blow went into the part.
            let depth = share(delivered, def.integrity);
            let depth = if degree == Degree::Precise { pm(depth, rules.precise_depth) } else { depth };
            let candidates: Vec<usize> = (0..pack.wounds.len()).filter(|&wound| {
                let wound = &pack.wounds[wound];
                (wound.channels.is_empty() || wound.channels.contains(&channel)) && (wound.depth_min..=wound.depth_max).contains(&depth) && wound.part_tags.iter().all(|tag| def.tags.contains(tag))
            }).collect();
            let mut cripples = false;
            if !candidates.is_empty() {
                // Equally valid variants are chosen by a named stream, and only when several remain.
                let (chosen, roll) = if candidates.len() == 1 { (candidates[0], None) } else {
                    let total: u32 = candidates.iter().map(|&wound| u32::from(pack.wounds[wound].weight.max(1))).sum();
                    let roll = stream(self.st.seed, RngTag::WoundVariant, u64::from(target_id.0), u64::from(ctx.counter) ^ (u64::from(self.st.next_event) << 32)).range(0, total);
                    let mut cumulative = 0;
                    (*candidates.iter().find(|&&wound| { cumulative += u32::from(pack.wounds[wound].weight.max(1)); roll < cumulative }).expect("roll is below the total"), Some(roll))
                };
                let wound = &pack.wounds[chosen];
                cripples = wound.cripples;
                shock += wound.shock;
                self.st.actors[target].wounds.push(crate::state::WoundState { part: PartId(part as u8), wound: WoundId(chosen as u8), severity: wound.severity, treated: false, old: false });
                self.st.actors[target].dirty = true;
                let wound_event = self.emit(EventKind::WoundCreated { target: target_id, part: PartId(part as u8), kind: WoundId(chosen as u8), severity: wound.severity }, Some(event));
                self.detail(wound_event, Detail::Wound { depth, candidates: candidates.len() as u16, roll });
                self.st.actors[target].moments[Moment::Wounded as usize] = self.st.now + 1;
            }
            let portion = share(self.st.actors[target].parts[part].damage, def.integrity);
            let (to, threshold) = if portion >= channel_def.sever_at { (Condition::Gone, channel_def.sever_at) }
                else if portion >= body.crippled_at || cripples { (Condition::Crippled, body.crippled_at) }
                else if portion >= body.wounded_at { (Condition::Wounded, body.wounded_at) }
                else { (Condition::Sound, 0) };
            if to > self.st.actors[target].parts[part].condition {
                self.detail(event, Detail::Threshold { part: PartId(part as u8), share: portion, threshold });
                self.set_condition(target, part, to, by, event, ctx.depth);
            }
        }
        if let Some(gauge) = pack.core.shock { self.change_gauge(target, gauge, shock, event, false); }
        if let Some(gauge) = pack.core.morale { self.change_gauge(target, gauge, -pm(share(lost, vitality_max), rules.morale_hurt), event, false); }
        if let Some(gauge) = pack.core.rage { self.change_gauge(target, gauge, pm(lost, rules.rage_hurt), event, false); }
        if let Some(by) = by && by != target {
            self.st.actors[by].dealt += lost;
            let fighter = &mut self.st.actors[target];
            fighter.last_attacker = Some(by as u16);
            if let Err(at) = fighter.attackers.binary_search(&(by as u16)) { fighter.attackers.insert(at, by as u16); }
        }
        lost
    }

    /// Moves a part down the condition ladder and applies what follows from it.
    pub(crate) fn set_condition(&mut self, actor: usize, part: usize, to: Condition, by: Option<usize>, cause: EventId, depth: u8) {
        let pack = self.pack;
        let body = &pack.bodies[self.st.actors[actor].body.index()];
        let from = self.st.actors[actor].parts[part].condition;
        if to <= from { return; }
        let id = self.st.actors[actor].id;
        let before: Vec<i32> = if self.tracing() { self.st.actors[actor].capacities.clone() } else { Vec::new() };
        self.st.actors[actor].parts[part].condition = to;
        self.st.actors[actor].dirty = true;
        let event = self.emit(EventKind::PartConditionChanged { actor: id, part: PartId(part as u8), from, to }, Some(cause));
        let mut dropped = vec![part];
        if to == Condition::Gone {
            if body.parts[part].severable {
                let by_id = by.map(|by| self.st.actors[by].id);
                self.emit(EventKind::PartSevered { actor: id, part: PartId(part as u8), by: by_id }, Some(event));
            }
            // Everything that hung from the part goes with it. Parents precede children in a plan.
            for child in part + 1..body.parts.len() {
                if body.parts[child].parent.is_some_and(|parent| self.st.actors[actor].parts[parent.index()].condition == Condition::Gone) {
                    self.st.actors[actor].parts[child].condition = Condition::Gone;
                    dropped.push(child);
                }
            }
        }
        // A hand that cannot close drops what it held; gear leaves with a part that is gone.
        for index in 0..self.st.actors[actor].gear.len() {
            let gear = self.st.actors[actor].gear[index];
            let def = &pack.equipment[gear.def.index()];
            let Some(mount) = gear.part else { continue; };
            if gear.lost || !dropped.contains(&mount.index()) { continue; }
            let held_weapon = matches!(def.kind, EquipKind::Weapon(_)) && !def.natural;
            if to == Condition::Gone || held_weapon {
                self.st.actors[actor].gear[index].lost = true;
                if !def.natural { self.emit(EventKind::ItemDropped { actor: id, equipment: gear.def, slot: gear.slot }, Some(event)); }
            }
        }
        self.refresh(actor);
        if self.tracing() {
            for (capacity, &old) in before.iter().enumerate() {
                let new = self.st.actors[actor].capacities[capacity];
                if new != old { self.detail(event, Detail::Capacity { capacity: CapacityId(capacity as u8), from: old, to: new }); }
            }
        }
        if to == Condition::Gone { self.fire(TriggerKind::PartLost, actor, by, None, event, depth); }
    }

    /// State-based checks, repeated until nothing changes: death, collapse and
    /// everything those set off in turn.
    pub(crate) fn settle(&mut self, cause: EventId) {
        let pack = self.pack;
        loop {
            let mut changed = false;
            for actor in 0..self.st.actors.len() {
                let fighter = &self.st.actors[actor];
                if !matches!(fighter.life, LifeState::Active | LifeState::Downed) { continue; }
                let body = &pack.bodies[fighter.body.index()];
                let vital_gone = pack.core.tag_vital.is_some_and(|vital| body.parts.iter().zip(&fighter.parts).any(|(def, state)| state.condition == Condition::Gone && def.tags.contains(&vital)));
                let bled_out = pack.core.blood.is_some_and(|blood| fighter.gauges[blood.index()].present && fighter.gauges[blood.index()].cur == 0);
                let faded = fighter.life == LifeState::Downed && !fighter.stable && pack.rules.downed_upkeeps > 0 && fighter.downed_for >= pack.rules.downed_upkeeps;
                if vital_gone || bled_out || faded {
                    self.die(actor, cause);
                    changed = true;
                } else if fighter.life == LifeState::Active && fighter.gauges[pack.core.vitality.index()].cur == 0 {
                    if pack.species[fighter.species.index()].downed { self.down(actor, cause); } else { self.die(actor, cause); }
                    changed = true;
                } else if fighter.dirty {
                    self.refresh(actor);
                }
            }
            if !changed { break; }
        }
    }

    /// Takes a combatant off the timeline and out of every engagement.
    fn remove_from_fight(&mut self, actor: usize) {
        for clock in &mut self.st.actors[actor].clocks { clock.generation += 1; clock.action = None; clock.phase = crate::state::Phase::Idle; }
        if self.st.pending.is_some_and(|(pending, _)| usize::from(pending) == actor) { self.st.pending = None; }
        let id = self.st.actors[actor].id;
        self.forget_intents(id);
        self.disengage_all(actor);
        self.st.actors[actor].protecting = None;
    }

    /// What a combatant's fall does to those on its side.
    fn allies_see_fall(&mut self, actor: usize, loss: i32, cause: EventId, by: Option<usize>) {
        let pack = self.pack;
        let side = self.st.actors[actor].side;
        let leader = self.st.actors[actor].leader;
        self.st.sides[usize::from(side)].cohesion = (self.st.sides[usize::from(side)].cohesion - pack.rules.cohesion_loss).max(0);
        for ally in 0..self.st.actors.len() {
            if ally == actor || self.st.actors[ally].side != side || self.st.actors[ally].life != LifeState::Active { continue; }
            self.st.actors[ally].moments[Moment::AllyFell as usize] = self.st.now + 1;
            if let Some(morale) = pack.core.morale {
                // Leaders steady those who can see them, so their loss is felt on top of the death itself.
                let steadied = self.st.actors.iter().enumerate().filter(|(index, other)| *index != ally && other.side == side && other.leader && other.life == LifeState::Active).map(|(index, _)| self.stat(index, pack.core.leadership)).max().unwrap_or(0);
                let hit = pm(loss + if leader { pack.rules.morale_leader_fell } else { 0 }, (1000 - steadied).max(0));
                self.change_gauge(ally, morale, -hit, cause, false);
            }
            if let Some(rage) = pack.core.rage { self.change_gauge(ally, rage, pack.rules.rage_ally_fell, cause, false); }
            self.fire(TriggerKind::AllyDown, ally, by, None, cause, 1);
        }
    }

    pub(crate) fn die(&mut self, actor: usize, cause: EventId) {
        if self.st.actors[actor].life == LifeState::Dead { return; }
        let was_down = self.st.actors[actor].life == LifeState::Downed;
        self.st.actors[actor].life = LifeState::Dead;
        let id = self.st.actors[actor].id;
        let killer = self.st.actors[actor].last_attacker.map(usize::from);
        let event = self.emit(EventKind::Died { actor: id, by: killer.map(|killer| self.st.actors[killer].id) }, Some(cause));
        self.remove_from_fight(actor);
        if let Some(killer) = killer {
            self.st.actors[killer].kills += 1;
            self.st.actors[killer].last_hit = true;
            for helper in self.st.actors[actor].attackers.clone() { if usize::from(helper) != killer { self.st.actors[usize::from(helper)].assists += 1; } }
        }
        // Allies already felt the fall when the combatant went down.
        if !was_down { self.allies_see_fall(actor, self.pack.rules.morale_ally_fell, event, killer); }
        if let Some(killer) = killer { self.fire(TriggerKind::Kill, killer, Some(actor), None, event, 1); }
    }

    pub(crate) fn down(&mut self, actor: usize, cause: EventId) {
        self.st.actors[actor].life = LifeState::Downed;
        let id = self.st.actors[actor].id;
        let by = self.st.actors[actor].last_attacker.map(usize::from);
        let event = self.emit(EventKind::Downed { actor: id, by: by.map(|by| self.st.actors[by].id) }, Some(cause));
        self.remove_from_fight(actor);
        if let Some(downed) = self.pack.core.downed { self.apply_status(actor, crate::statuses::Applying { held: true, ..crate::statuses::Applying::new(downed, by) }, event); }
        self.allies_see_fall(actor, self.pack.rules.morale_ally_fell, event, by);
    }

    /// A combatant leaves the field by its own feet or by yielding.
    pub(crate) fn depart(&mut self, actor: usize, how: Leave, cause: EventId) {
        let pack = self.pack;
        let id = self.st.actors[actor].id;
        self.st.actors[actor].life = match how { Leave::Flee => LifeState::Fled, Leave::Surrender => LifeState::Surrendered };
        let event = self.emit(match how { Leave::Flee => EventKind::Fled { actor: id }, Leave::Surrender => EventKind::Surrendered { actor: id } }, Some(cause));
        self.emit(EventKind::Left { actor: id, how }, Some(event));
        if how == Leave::Surrender { self.st.social.push(crate::setup::SocialEvent { kind: crate::setup::SocialKind::Surrendered, subject: id, object: None, cause: event }); }
        self.remove_from_fight(actor);
        let side = self.st.actors[actor].side;
        self.st.sides[usize::from(side)].cohesion = (self.st.sides[usize::from(side)].cohesion - pack.rules.cohesion_loss).max(0);
        // Seeing an ally leave is itself an event.
        if let Some(morale) = pack.core.morale {
            for ally in 0..self.st.actors.len() {
                if ally != actor && self.st.actors[ally].side == side && self.st.actors[ally].life == LifeState::Active { self.change_gauge(ally, morale, -pack.rules.morale_ally_fled, event, false); }
            }
        }
    }
}
