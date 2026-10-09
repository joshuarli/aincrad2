//! Space without a grid: a line of range bands, formation slots, and bounded
//! engagements that decide who can fight whom.

use crate::decide::LegalityReason;
use crate::engine::Battle;
use crate::ids::*;
use crate::pack::*;
use crate::record::EventKind;
use crate::expr::Selector;
use crate::setup::LifeState;

/// How a combatant comes to change bands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Travel {
    /// On its own feet, turning its back on whoever it is locked with.
    Free,
    /// On its own feet, slowly enough to give nobody an opening.
    Careful,
    /// Shoved or dragged.
    Forced,
}

impl Battle<'_> {
    pub(crate) fn distance(&self, a: usize, b: usize) -> u8 { self.st.actors[a].band.abs_diff(self.st.actors[b].band) }

    /// Farthest band distance an ability strikes at when used through `via`.
    pub(crate) fn reach(&self, actor: usize, ability: AbilityId, via: Option<u8>) -> u8 {
        let def = &self.pack.abilities[ability.index()];
        def.reach.unwrap_or_else(|| via.map_or(0, |gear| match &self.pack.equipment[self.st.actors[actor].gear[usize::from(gear)].def.index()].kind {
            EquipKind::Weapon(weapon) => weapon.reach,
            EquipKind::Armor(_) => 0,
        }))
    }

    /// Locks two combatants in melee. Both sides of the link are kept sorted.
    pub(crate) fn engage(&mut self, a: usize, b: usize, cause: EventId) {
        if a == b || self.st.actors[a].engaged.binary_search(&(b as u16)).is_ok() { return; }
        for (one, other) in [(a, b), (b, a)] {
            let list = &mut self.st.actors[one].engaged;
            let at = list.binary_search(&(other as u16)).unwrap_or_else(|at| at);
            list.insert(at, other as u16);
        }
        let (id, with) = (self.st.actors[a].id, self.st.actors[b].id);
        self.emit(EventKind::Engaged { actor: id, with }, Some(cause));
    }

    pub(crate) fn disengage(&mut self, a: usize, b: usize) {
        for (one, other) in [(a, b), (b, a)] {
            let list = &mut self.st.actors[one].engaged;
            if let Ok(at) = list.binary_search(&(other as u16)) { list.remove(at); }
        }
    }

    pub(crate) fn disengage_all(&mut self, actor: usize) {
        for other in std::mem::take(&mut self.st.actors[actor].engaged) { self.disengage(usize::from(other), actor); }
    }

    /// Whether `target` may be the primary target of `ability` used by `actor` now.
    pub(crate) fn targetable(&self, actor: usize, ability: AbilityId, target: usize) -> bool {
        let via = self.st.actors[actor].abilities.iter().find(|known| known.ability == ability).and_then(|known| known.via);
        self.targetable_via(actor, ability, via, target)
    }

    pub(crate) fn targetable_via(&self, actor: usize, ability: AbilityId, via: Option<u8>, target: usize) -> bool {
        let pack = self.pack;
        let def = &pack.abilities[ability.index()];
        let (me, other) = (&self.st.actors[actor], &self.st.actors[target]);
        if !self.detects(actor,target) {return false;}
        if !matches!(other.life, LifeState::Active | LifeState::Downed) { return false; }
        if def.effects.iter().any(|effect|matches!(effect,Effect::Cover {..}))&&(target==actor||other.life!=LifeState::Downed||me.protecting.is_some_and(|(ward,until)|usize::from(ward)==target&&until>self.st.now)) {return false;}
        if def.effects.iter().any(|effect|matches!(effect,Effect::Switch))&&(target==actor||other.life!=LifeState::Active||self.helpless(target)||!self.switch_ready(target)||!self.st.actors.iter().any(|enemy|enemy.side!=me.side&&enemy.life==LifeState::Active&&enemy.band==me.band&&enemy.statuses.iter().any(|status|self.pack.statuses[status.status.index()].open&&status.until>self.st.now))) {return false;}
        if def.target==TargetKind::Ally&&def.effects.iter().all(|effect|matches!(effect,Effect::Ease {..}))&&target==actor {return false;}
        if def.restricted.is_some() && self.eligible_parts(actor,target,ability).is_empty() {return false;}
        let reach = self.reach(actor, ability, via);
        if me.band.abs_diff(other.band) > reach { return false; }
        if !matches!(def.target_requires, crate::expr::Predicate::True) && !crate::expr::holds(&def.target_requires, &crate::stats::TruthLens { battle: self, who: target, actor }) { return false; }
        match def.target {
            TargetKind::Enemy => {
                let confused = self.st.now<me.nerve_berserk_until||me.statuses.iter().any(|status| pack.statuses[status.status.index()].bias.contains(&Bias::Confuse));
                if (other.side == me.side && !confused) || target == actor { return false; }
                // A body can only be pressed by so many at once: latecomers must wait for room.
                let melee = reach == 0;
                let capacity=if self.on_ground(target,crate::tempo::Ground::Narrow) {pack.bodies[other.body.index()].engage.max(1).min(pack.battle_physics.narrow_melee_capacity)} else {pack.bodies[other.body.index()].engage.max(1)};
                let room = other.engaged.len() < usize::from(capacity);
                !melee || room || me.engaged.binary_search(&(target as u16)).is_ok()
            }
            TargetKind::Ally => other.side == me.side,
            TargetKind::Own | TargetKind::Zone => false,
        }
    }

    /// Why `actor` cannot begin `ability` now, if it cannot.
    pub(crate) fn unusable(&self, actor: usize, clock: u8, ability: AbilityId) -> Option<LegalityReason> {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        if Some(ability)==pack.core.flee&&!self.st.tempo.escape {return Some(LegalityReason::Requirement);}
        let known = fighter.abilities.iter().filter(|known| known.ability == ability).find(|known| known.clock.is_none_or(|only|only==clock) && known.via.is_none_or(|via|fighter.gear[usize::from(via)].usable)).or_else(||fighter.abilities.iter().find(|known|known.ability==ability))?;
        let def = &pack.abilities[ability.index()];
        if known.clock.is_some_and(|only| only != clock) { return Some(LegalityReason::WrongClock); }
        // A clock that belongs to a part acts only with what that part carries, or waits.
        if known.clock.is_none() && fighter.clocks[usize::from(clock)].part.is_some() && ability != pack.core.wait { return Some(LegalityReason::WrongClock); }
        if known.ready_at > self.st.now { return Some(LegalityReason::Cooldown); }
        if def.charges > 0 && known.uses >= def.charges { return Some(LegalityReason::Spent); }
        if let Some(item) = known.item && fighter.items.iter().find(|held| held.0 == item).is_none_or(|held| held.2 >= held.1) { return Some(LegalityReason::Spent); }
        if !def.overdraw && def.costs.iter().any(|&(gauge, amount)| fighter.gauges[gauge.index()].cur < amount) { return Some(LegalityReason::Unaffordable); }
        if let Some(gear) = known.via {
            let gear = &fighter.gear[usize::from(gear)];
            let equipment = &pack.equipment[gear.def.index()];
            if !gear.usable { return Some(LegalityReason::NoWeapon); }
            if let EquipKind::Weapon(weapon) = &equipment.kind {
                if !equipment.natural && self.usable_hands(actor).saturating_sub(fighter.gear.iter().enumerate().filter(|(index,_)|*index!=usize::from(known.via.expect("via"))).fold(0u64,|used,(_,gear)|used|gear.grips).count_ones() as u8) < weapon.hands.max(def.hands) { return Some(LegalityReason::NoGrip); }
                if def.proficiency > 0 && self.proficiency(actor, weapon.family) < def.proficiency { return Some(LegalityReason::Unskilled); }
            }
        } else if def.hands > 0 && self.usable_hands(actor).saturating_sub(fighter.gear.iter().fold(0u64,|used,gear|used|gear.grips).count_ones() as u8) < def.hands { return Some(LegalityReason::NoGrip); }
        for status in &fighter.statuses {
            let held = &pack.statuses[status.status.index()];
            if held.seals.iter().any(|tag| def.tags.contains(tag)) { return Some(LegalityReason::Sealed); }
            if held.no_move && def.intents.contains(&IntentKind::Mobility) { return Some(LegalityReason::Sealed); }
        }
        if !matches!(def.requires, crate::expr::Predicate::True) && !crate::expr::holds(&def.requires, &crate::stats::TruthLens { battle: self, who: actor, actor }) { return Some(LegalityReason::Requirement); }
        None
    }

    /// Everyone an ability lands on, given its primary target: the primary first, then
    /// the rest in ascending id. A primary target that is gone or out of reach fizzles.
    pub(crate) fn expand_targets(&self, actor: usize, ability: AbilityId, via: Option<u8>, primary: Option<usize>, out: &mut Vec<usize>) {
        let def = &self.pack.abilities[ability.index()];
        let me = &self.st.actors[actor];
        let present = |index: usize| matches!(self.st.actors[index].life, LifeState::Active | LifeState::Downed);
        let reach = self.reach(actor, ability, via);
        if matches!(def.target, TargetKind::Own) && !matches!(def.shape, Selector::Allies | Selector::Enemies) { out.push(actor); return; }
        if let TargetKind::Zone = def.target { return; }
        let primary = primary.filter(|&target| present(target) && self.distance(actor, target) <= reach);
        let others = |keep: &dyn Fn(usize) -> bool, out: &mut Vec<usize>| {
            for index in 0..self.st.actors.len() { if Some(index) != primary && index != actor && present(index) && self.distance(actor,index)<=reach && keep(index) { out.push(index); } }
        };
        match &def.shape {
            Selector::Allies => { for index in 0..self.st.actors.len() { if present(index) && self.st.actors[index].side == me.side && self.distance(actor, index) <= reach { out.push(index); } } }
            Selector::Enemies => { for index in 0..self.st.actors.len() { if present(index) && self.st.actors[index].side != me.side && self.distance(actor, index) <= reach { out.push(index); } } }
            shape => {
                let Some(first) = primary else { return; };
                if matches!(def.shape,Selector::Row(slot) if self.st.actors[first].slot!=slot) {return;}
                out.push(first);
                let target = &self.st.actors[first];
                match shape {
                    Selector::Row(slot) => others(&|index| self.st.actors[index].side == target.side && self.st.actors[index].slot == *slot, out),
                    Selector::Lane(_) => others(&|index| self.st.actors[index].band == target.band, out),
                    Selector::Cone(width) => {
                        let (near, far) = if target.band >= me.band { (target.band, target.band.saturating_add(*width)) } else { (target.band.saturating_sub(*width), target.band) };
                        others(&|index| (near..=far).contains(&self.st.actors[index].band), out);
                    }
                    Selector::Line => {
                        let (low, high) = (me.band.min(target.band), me.band.max(target.band));
                        // The actor's own band is behind the blow; everything from the next band to the target is in it.
                        others(&|index| { let band = self.st.actors[index].band; band != me.band && (low..=high).contains(&band) }, out);
                    }
                    Selector::Chain(hops) => {
                        let mut last = first;
                        for _ in 0..*hops {
                            let next = (0..self.st.actors.len()).filter(|&index| present(index) && self.distance(actor,index)<=reach && index != actor && !out.contains(&index) && self.st.actors[index].side == target.side)
                                .min_by_key(|&index| (self.distance(last, index), index));
                            let Some(next) = next else { break; };
                            out.push(next);
                            last = next;
                        }
                    }
                    Selector::Zone(zone) => {
                        if let Some(zone) = self.st.zones.iter().find(|state| state.def.id == *zone) { others(&|index| (zone.def.from..=zone.def.to).contains(&self.st.actors[index].band), out); }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Moves a combatant along the line. Leaving enemies it is locked with gives each of
    /// them their reaction first unless the move is forced or careful, and a blow that
    /// drops the mover stops the move. Advancing, a mover is stopped and engaged by the
    /// first enemy front-liner with room to hold it: that is what a front line is.
    pub(crate) fn relocate(&mut self, actor: usize, to: u8, how: Travel, cause: EventId, depth: u8) -> bool {
        let from = self.st.actors[actor].band;
        let to = to.min(self.st.bands - 1);
        if from == to {
            // Driven against the edge of the field: nowhere to go, and the footing pays.
            if how == Travel::Forced { self.shake(actor, self.pack.rules.collision_poise, None, cause); }
            return false;
        }
        if how == Travel::Free {
            for engager in self.st.actors[actor].engaged.clone() {
                let tags = self.pack.species[self.st.actors[actor].species.index()].tags.as_slice();
                self.fire(TriggerKind::LeavesReach, usize::from(engager), Some(actor), Some(tags), cause, depth);
                if self.st.actors[actor].life != LifeState::Active || self.helpless(actor) { return false; }
            }
        }
        let step: i16 = if to > from { 1 } else { -1 };
        // Advancing means moving away from the end of the line the mover's side started at.
        let advancing = how != Travel::Forced && i16::from(self.st.sides[usize::from(self.st.actors[actor].side)].home) == -step;
        let mut band = from;
        let mut held = if advancing { self.holder(actor, from) } else { None };
        while held.is_none() && band != to {
            band = (i16::from(band) + step) as u8;
            if advancing { held = self.holder(actor, band); }
        }
        if band != from {
            self.disengage_all(actor);
            self.st.actors[actor].band = band;
            self.refresh_company();
            let id = self.st.actors[actor].id;
            let event = self.emit(EventKind::Moved { actor: id, from, to: band, forced: how == Travel::Forced }, Some(cause));
            if let Some(holder) = held { self.engage(holder, actor, event); }
        } else if let Some(holder) = held { self.engage(holder, actor, cause); }
        band != from
    }

    /// The lowest-id enemy in `band` that stands in front, is free to act and has room to engage `mover`.
    fn holder(&self, mover: usize, band: u8) -> Option<usize> {
        let side = self.st.actors[mover].side;
        self.st.actors.iter().enumerate().find(|(index, other)| {
            other.side != side && other.life == LifeState::Active && other.band == band && other.slot == 0 && !self.helpless(*index)
                && (other.engaged.binary_search(&(mover as u16)).is_ok() || other.engaged.len() < usize::from(self.pack.bodies[other.body.index()].engage.max(1)))
        }).map(|(index, _)| index)
    }

    /// Whoever stands on ground in some state is under that state's status for as long as they stay.
    pub(crate) fn zone_upkeep(&mut self, actor: usize, cause: EventId) {
        let pack = self.pack;
        let band = self.st.actors[actor].band;
        let mut held = Vec::new();
        for zone in self.st.zones.iter().filter(|zone| (zone.def.from..=zone.def.to).contains(&band)) {
            for &state in &zone.states {
                if let Some(status) = pack.zone_tags[usize::from(state)].status { held.push(status); }
            }
        }
        // Refreshed every upkeep and lasting just past the next one, so it lifts on leaving.
        let ticks = pack.rules.upkeep_ticks + 1;
        for status in held { self.apply_status(actor, crate::statuses::Applying { ticks, ..crate::statuses::Applying::new(status, None) }, cause); }
    }

    /// Sets or clears an environment state on the ground at `band`, making a one-band zone if none covers it.
    pub(crate) fn set_zone_state(&mut self, band: u8, state: u8, present: bool, cause: EventId) {
        let index = match self.st.zones.iter().position(|zone| (zone.def.from..=zone.def.to).contains(&band)) {
            Some(index) => index,
            None if !present => return,
            None => {
                let id = ZoneId(self.st.zones.iter().map(|zone| zone.def.id.0 + 1).max().unwrap_or(0));
                self.st.zones.push(crate::state::ZoneState { def: crate::setup::ZoneDef { id, from: band, to: band, features: Vec::new(), states: Vec::new() }, states: Vec::new() });
                self.st.zones.len() - 1
            }
        };
        let zone = &mut self.st.zones[index];
        let had = zone.states.contains(&state);
        if had == present { return; }
        if present { zone.states.push(state); zone.states.sort_unstable(); } else { zone.states.retain(|held| *held != state); }
        let id = zone.def.id;
        self.emit(EventKind::ZoneChanged { zone: id, state, present }, Some(cause));
    }

    /// A blow of some channel landing on ground in some state may change the ground and
    /// catch everyone standing on it. The table is authored and tiny, and a reaction's own
    /// effects never set off another.
    pub(crate) fn zone_reactions(&mut self, band: u8, channel: ChannelId, ctx: crate::engine::Ctx) {
        let pack = self.pack;
        if pack.reactions.is_empty() || ctx.depth > 0 { return; }
        let Some(index) = self.st.zones.iter().position(|zone| (zone.def.from..=zone.def.to).contains(&band)) else { return; };
        let (from, to) = (self.st.zones[index].def.from, self.st.zones[index].def.to);
        for reaction in &pack.reactions {
            if reaction.channel != channel || !self.st.zones[index].states.contains(&reaction.state) { continue; }
            self.set_zone_state(from, reaction.state, false, ctx.cause);
            if let Some(becomes) = reaction.becomes { self.set_zone_state(from, becomes, true, ctx.cause); }
            let caught: Vec<usize> = (0..self.st.actors.len()).filter(|&actor| (from..=to).contains(&self.st.actors[actor].band) && matches!(self.st.actors[actor].life, LifeState::Active | LifeState::Downed)).collect();
            for actor in caught { let counter = self.bump(ctx.actor); self.apply_effects(&reaction.effects, crate::engine::Ctx { depth: crate::engine::TRIGGER_DEPTH, counter, ..ctx }, actor); }
        }
    }

    /// The direction along the line that takes `actor` away from its enemies.
    pub(crate) fn away(&self, actor: usize) -> i16 {
        let me = &self.st.actors[actor];
        let nearest = self.st.actors.iter().filter(|other| other.side != me.side && other.life == LifeState::Active).min_by_key(|other| (other.band.abs_diff(me.band), other.id));
        match nearest {
            Some(enemy) if enemy.band > me.band => -1,
            Some(enemy) if enemy.band < me.band => 1,
            // Shoulder to shoulder with the enemy: break toward the nearer edge.
            _ => if u16::from(me.band) * 2 < u16::from(self.st.bands) { -1 } else { 1 },
        }
    }
}
