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
    pub(crate) fn rebind_origins(&mut self) {
        let ids:Vec<_>=self.st.actors.iter().map(|actor|actor.id).collect();
        let origins=&self.st.origins;
        let by=|origin:Option<DamageOriginId>|origin.and_then(|origin|origins.binary_search_by_key(&origin,|(id,_)|*id).ok().and_then(|at|origins[at].1)).and_then(|id|ids.iter().position(|known|*known==id)).map(|index|u16::try_from(index).expect("actor index fits"));
        for actor in &mut self.st.actors {
            for wound in &mut actor.wounds {if wound.origin.is_some() {wound.by=by(wound.origin);}}
            for part in &mut actor.parts {if part.origin.is_some() {part.by=by(part.origin);}}
        }
    }

    pub(crate) fn allocate_injury(&mut self,actor:usize)->InjuryInstanceId {let next=&mut self.st.actors[actor].next_injury;let id=InjuryInstanceId(*next);*next=next.checked_add(1).expect("injury identity fits");id}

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
        // A made part has no flesh: a blow to it costs no blood and leaves no wound, only what
        // the force behind it carries into the body and what it does to the part itself.
        let made = part.and_then(|part| self.st.actors[target].parts[part].prosthetic);
        let vital_share = if made.is_some() { 0 } else { part.map_or(1000, |part| body.parts[part].vital_share) };
        let loss = pm(delivered.max(0), vital_share) + transfer;
        let event = self.emit(EventKind::DamageApplied { target: target_id, by: by_id, part: part.map(|part| PartId(part as u8)), channel, amount: delivered.max(0), vitality: loss }, Some(cause));
        self.detail(event, Detail::Penetration { power: force, delivered, part_damage: if part.is_some() { delivered.max(0) } else { 0 }, vitality: loss, transfer });
        let vitality_max = self.st.actors[target].gauges[pack.core.vitality.index()].max;
        let lost = -self.change_gauge(target, pack.core.vitality, -loss, event, false);
        let mut shock = if made.is_some() { 0 } else { pm(delivered.max(0), channel_def.shock) };
        if let Some(part) = part && delivered > 0 {
            let def = &body.parts[part];
            let integrity = pm(def.integrity, self.st.actors[target].bulk).max(1);
            let integrity = made.map_or(integrity, |made| pm(integrity, pack.prosthetics[made.index()].integrity).max(1));
            if self.st.actors[target].parts[part].injury.is_none() {let injury=self.allocate_injury(target);self.st.actors[target].parts[part].injury=Some(injury);}
            self.st.actors[target].parts[part].origin=by.and_then(|by|self.st.actors[by].damage_origin);self.st.actors[target].parts[part].origin_event=Some(event);
            self.st.actors[target].parts[part].damage += delivered;
            // The wound is chosen by how deep this one blow went into the part.
            let depth = share(delivered, integrity);
            let depth = if degree == Degree::Precise { pm(depth, rules.precise_depth) } else { depth };
            // All eligible wound kinds, in stable content-ID order.
            let mut buffer = Vec::new();
            for (index, wound) in pack.wounds.iter().enumerate() {
                if made.is_none() && wound.tissues.iter().all(|tag|def.tissues.contains(tag)) && (wound.channels.is_empty() || wound.channels.contains(&channel)) && (wound.depth_min..=wound.depth_max).contains(&depth) && wound.part_tags.iter().all(|tag| def.tags.contains(tag)) { buffer.push(index); }
            }
            let candidates = &buffer[..];
            let mut cripples = false;
            let mut destroys = false;
            if !candidates.is_empty() {
                // Equally valid variants are chosen by a named stream, and only when several remain.
                let (chosen, roll) = if candidates.len() == 1 { (candidates[0], None) } else {
                    let total: u32 = candidates.iter().map(|&wound| u32::from(pack.wounds[wound].weight.max(1))).sum();
                    let roll = stream(self.st.seed, RngTag::WoundVariant, u64::from(target_id.0), ctx.counter).range(0, total);
                    let mut cumulative = 0;
                    (*candidates.iter().find(|&&wound| { cumulative += u32::from(pack.wounds[wound].weight.max(1)); roll < cumulative }).expect("roll is below the total"), Some(roll))
                };
                let wound = &pack.wounds[chosen];
                cripples = wound.cripples;
                destroys = wound.destroys;
                shock += wound.shock;
                let injury=self.allocate_injury(target);let origin=by.and_then(|by|self.st.actors[by].damage_origin);
                self.st.actors[target].wounds.push(crate::state::WoundState {id:injury,origin,origin_event:Some(event),cause:Some(event),care:0,by:by.map(|by|by as u16), part: PartId(part as u8), wound: WoundId(chosen as u8), severity: wound.severity, treated: false, bled: 0 });
                // Only a wound that impairs the part changes what the body can do.
                if wound.penalty != 0 { self.st.actors[target].dirty = true; }
                let wound_event = self.emit(EventKind::WoundCreated { target: target_id, part: PartId(part as u8), kind: WoundId(chosen as u8), severity: wound.severity }, Some(event));
                self.detail(wound_event, Detail::Wound { depth, candidates: candidates.len() as u16, roll });
                self.st.actors[target].moments[Moment::Wounded as usize] = self.st.now + 1;
            }
            let portion = share(self.st.actors[target].parts[part].damage, integrity);
            // Any blow hard enough knocks a made part off; only some channels take a living one.
            let sever_at = if made.is_some() { 1000 } else { channel_def.sever_at };
            // Structural ruin is distinct from detachment: a fresh cutting contribution
            // must meet the wounded threshold to finish a weakened attachment.
            if portion>=sever_at && (made.is_some() || def.severable && channel_def.name=="slash" && depth>=body.wounded_at) {self.st.actors[target].parts[part].detached=true;}
            let (to, threshold) = if destroys || portion >= sever_at { (Condition::Gone, sever_at) }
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
        if let Some(gauge) = pack.core.stress { self.change_gauge(target, gauge, pm(share(lost, vitality_max), rules.stress_hurt), event, false); }
        self.st.actors[target].last_origin=by.and_then(|by|self.st.actors[by].damage_origin);self.st.actors[target].last_attacker=by.filter(|by|*by!=target).map(|by|by as u16);
        if let Some(by) = by && by != target {
            self.st.actors[by].dealt += lost;
            let fighter = &mut self.st.actors[target];
            fighter.last_attacker = Some(by as u16);
            match fighter.threat.iter_mut().find(|(enemy, _)| usize::from(*enemy) == by) { Some(entry) => entry.1 += lost, None => fighter.threat.push((by as u16, lost)) }
            if let Err(at) = fighter.attackers.binary_search(&(by as u16)) { fighter.attackers.insert(at, by as u16); }
        }
        // What the damage did to the body takes effect now, as its consequence: collapse
        // and death belong to the blow, not to whatever happens next on the timeline.
        self.settle(event);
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
        if self.st.actors[actor].parts[part].injury.is_none() {let injury=self.allocate_injury(actor);self.st.actors[actor].parts[part].injury=Some(injury);}
        self.st.actors[actor].parts[part].origin=by.and_then(|by|self.st.actors[by].damage_origin);self.st.actors[actor].parts[part].origin_event=Some(cause);
        if to==Condition::Gone {self.st.actors[actor].last_origin=by.and_then(|by|self.st.actors[by].damage_origin);self.st.actors[actor].last_attacker=by.filter(|by|*by!=actor).map(|by|by as u16);}
        self.st.actors[actor].parts[part].condition = to;
        self.st.actors[actor].parts[part].by=by.map(|by|by as u16);self.st.actors[actor].parts[part].cause=Some(cause);
        if to == Condition::Gone && pack.core.tag_vital.is_some_and(|vital| body.parts[part].tags.contains(&vital)) { self.st.actors[actor].vital_lost = true; }
        // A lost part takes its armor and whatever it held; stats that read gear follow.
        self.st.actors[actor].mods_dirty = true;
        let event = self.emit(EventKind::PartConditionChanged { actor: id, part: PartId(part as u8), from, to }, Some(cause));
        if to>=Condition::Crippled && from<Condition::Crippled && let Some(by)=by {self.emit(EventKind::Deed {actor:self.st.actors[by].id,target:id,kind:crate::tempo::Deed::PartBroken},Some(event));}
        // Everything that hangs from the part shares its fate: gone with it, or useless below a break.
        let mut below = vec![part];
        for _ in 0..body.parts.len() {for (child,def) in body.parts.iter().enumerate() {
            if !below.contains(&child)&&def.parent.is_some_and(|parent|below.contains(&parent.index())) {below.push(child);}
        }}
        if to == Condition::Gone {
            if self.st.actors[actor].parts[part].detached && body.parts[part].severable && self.st.actors[actor].parts[part].prosthetic.is_none() {
                let by_id = by.map(|by| self.st.actors[by].id);
                self.emit(EventKind::PartSevered { actor: id, part: PartId(part as u8), by: by_id }, Some(event));
            } else {self.emit(EventKind::PartDestroyed {actor:id,part:PartId(part as u8),by:by.map(|by|self.st.actors[by].id)},Some(event));}
            for &child in &below[1..] {
                let old=self.st.actors[actor].parts[child].condition;
                self.st.actors[actor].parts[child].condition=Condition::Gone;
                self.st.actors[actor].parts[child].detached=self.st.actors[actor].parts[part].detached;
                if old!=Condition::Gone {self.emit(EventKind::PartConditionChanged {actor:id,part:PartId(child as u8),from:old,to:Condition::Gone},Some(event));}
            }
            self.st.actors[actor].vital_lost=self.survival_lost(actor);
        }
        // A side can lose its last action source while its bearer remains alive.
        if to >= Condition::Crippled { self.st.recount = true; }
        // A hand that cannot close drops what it held; worn gear leaves only with a part that is gone.
        for index in 0..self.st.actors[actor].gear.len() {
            let gear = self.st.actors[actor].gear[index];
            let def = &pack.equipment[gear.def.index()];
            let Some(mount) = gear.part else { continue; };
            if gear.lost || !below.contains(&mount.index()) { continue; }
            let held_weapon = matches!(def.kind, EquipKind::Weapon(_)) && !def.natural;
            let fighter = &self.st.actors[actor];
            let cannot_grip = crate::stats::effective(pack, body, &fighter.parts, mount.index()) >= Condition::Crippled;
            if fighter.parts[mount.index()].condition == Condition::Gone || (held_weapon && cannot_grip) {
                self.st.actors[actor].gear[index].lost = true;
                self.st.actors[actor].gear[index].dropped_at=Some(self.st.actors[actor].band);
                if !def.natural { self.emit(EventKind::ItemDropped { actor: id, equipment: gear.def, slot: gear.slot }, Some(event)); }
            }
        }
        self.refresh(actor);
        for clock in 0..self.st.actors[actor].clocks.len() {
            let state=&self.st.actors[actor].clocks[clock];
            if state.phase==crate::state::Phase::Startup&&state.action.is_some_and(|action|!action.released&&(action.via.is_some_and(|via|!self.st.actors[actor].gear[usize::from(via)].usable)||state.part.is_some_and(|part|crate::stats::effective(pack,body,&self.st.actors[actor].parts,part.index())>=Condition::Crippled))) {self.cancel_source(actor,clock as u8,event);}
        }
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
                let vital_gone = self.survival_lost(actor);
                let bled_out = pack.core.blood.is_some_and(|blood| fighter.gauges[blood.index()].present && fighter.gauges[blood.index()].cur == 0);
                let faded = fighter.life == LifeState::Downed && !fighter.stable && pack.rules.downed_upkeeps > 0 && fighter.downed_for >= pack.rules.downed_upkeeps.saturating_add(if self.standard(actor,crate::guild::Standard::NoOneLeftBehind) {pack.rules.guild_rescue_upkeeps} else {0});
                if vital_gone || bled_out || faded {
                    self.die(actor, cause);
                    changed = true;
                } else if fighter.life == LifeState::Active && fighter.gauges[pack.core.vitality.index()].cur == 0 {
                    if pack.species[fighter.species.index()].downed { self.down(actor, cause); } else { self.die(actor, cause); }
                    changed = true;
                } else {
                    if fighter.dirty || fighter.mods_dirty { self.refresh(actor); }
                    changed |= self.mark_disarmed(actor, cause);
                }
            }
            if !changed { break; }
        }
    }

    /// The dropped weapon `actor` could take back up, and the hand it would go in.
    pub(crate) fn recoverable(&self, actor: usize) -> Option<(usize, usize)> {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        let body = &pack.bodies[fighter.body.index()];
        let grip = pack.core.grip?;
        let occupied=fighter.gear.iter().filter(|gear|!gear.lost&&gear.usable).fold(0u64,|mask,gear|mask|gear.grips);
        let hands = self.usable_hands(actor).saturating_sub(occupied.count_ones() as u8);
        let gear = fighter.gear.iter().position(|gear| gear.lost && gear.dropped_at==Some(fighter.band) && match &pack.equipment[gear.def.index()].kind {
            EquipKind::Weapon(weapon) => !pack.equipment[gear.def.index()].natural && weapon.hands <= hands,
            EquipKind::Armor(_) => false,
        })?;
        let holding = |part: usize| occupied&(1u64<<part)!=0;
        let hand = (0..body.parts.len()).find(|&part| body.parts[part].capacities.iter().any(|(capacity, amount)| *capacity == grip && *amount > 0) && crate::stats::effective(pack, body, &fighter.parts, part) < Condition::Crippled && crate::stats::local_capacity(pack,fighter,part,grip)>0 && !holding(part))?;
        Some((gear, hand))
    }

    /// Keeps the disarmed status in step with whether there is a weapon to take back up.
    fn mark_disarmed(&mut self, actor: usize, cause: EventId) -> bool {
        let Some(status) = self.pack.core.disarmed else { return false; };
        // Nothing dropped is the common case and needs no search for a free hand.
        let dropped = self.st.actors[actor].gear.iter().any(|gear| gear.lost);
        let held = self.st.actors[actor].statuses.iter().position(|state| state.status == status);
        if !dropped && held.is_none() { return false; }
        let wanted = dropped && self.st.actors[actor].life == LifeState::Active && self.recoverable(actor).is_some();
        match (wanted, held) {
            (true, None) => { self.apply_status(actor, crate::statuses::Applying { held: true, ..crate::statuses::Applying::new(status, None) }, cause); true }
            (false, Some(index)) => { self.remove_status(actor, index, cause); true }
            _ => false,
        }
    }

    /// Takes a combatant off the timeline and out of every engagement.
    fn remove_from_fight(&mut self, actor: usize,cause:EventId) {
        self.visual_audience=None;
        self.st.recount = true;
        let id = self.st.actors[actor].id;
        // Whatever was being watched from any part of it is over, and counts as watched.
        for clock in 0..self.st.actors[actor].clocks.len() { self.forget_intents(id, clock as u8); }
        // Every action still in startup is dropped, including one already released for this very tick:
        // a combatant that has left the fight lands no blow, whatever order the tick's blows resolve in.
        for clock in 0..self.st.actors[actor].clocks.len() {if self.st.actors[actor].clocks[clock].phase==crate::state::Phase::Startup&&self.st.actors[actor].clocks[clock].action.is_some() {self.cancel_source(actor,clock as u8,cause);}}
        for clock in &mut self.st.actors[actor].clocks {clock.generation += 1;clock.action=None;clock.reaction_delay=0;clock.phase=crate::state::Phase::Idle;}
        if self.st.pending.is_some_and(|(pending, _)| usize::from(pending) == actor) { self.st.pending = None; }
        self.disengage_all(actor);
        self.st.actors[actor].protecting = None;
        self.refresh_company();
    }

    /// What a combatant's fall does to those on its side.
    fn allies_see_fall(&mut self, actor: usize, loss: i32, cause: EventId, by: Option<usize>) {
        let pack = self.pack;
        let side = self.st.actors[actor].side;
        let leader = self.st.actors[actor].leader||pack.species[self.st.actors[actor].species.index()].commander;
        for ally in 0..self.st.actors.len() {
            if ally == actor || self.st.actors[ally].side != side || self.st.actors[ally].life != LifeState::Active { continue; }
            self.st.actors[ally].moments[Moment::AllyFell as usize] = self.st.now + 1;
            if (by.is_none()||pack.rules.tempo_tide_bound==0)&&let Some(morale) = pack.core.morale {
                // Leaders steady those who can see them, so their loss is felt on top of the death itself.
                let steadied = self.st.actors.iter().enumerate().filter(|(index, other)| *index != ally && other.side == side && other.leader && other.life == LifeState::Active).map(|(index, _)| self.stat(index, pack.core.leadership)).max().unwrap_or(0);
                let hit = pm(loss + if leader { pack.rules.morale_leader_fell } else { 0 }, (1000 - steadied).max(0));
                self.change_gauge(ally, morale, -hit, cause, false);
            }
            if let Some(rage) = pack.core.rage { self.change_gauge(ally, rage, pm(pack.rules.rage_ally_fell,self.bond_scale(ally,self.st.actors[actor].id)), cause, false); }
            if let Some(stress) = pack.core.stress { self.change_gauge(ally, stress, pm(pack.rules.stress_ally_fell,self.bond_scale(ally,self.st.actors[actor].id)), cause, false); }
            self.fire(TriggerKind::AllyDown, ally, by, None, cause, 1);
        }
    }

    pub(crate) fn die(&mut self, actor: usize, cause: EventId) {
        if self.st.actors[actor].life == LifeState::Dead { return; }
        let witnesses=if self.pack.core.defeat.is_some()&&self.pack.species[self.st.actors[actor].species.index()].decisive {self.st.actors.iter().enumerate().filter(|(who,fighter)|*who!=actor&&fighter.life==LifeState::Active&&!self.surprised(*who)&&self.sees_deed(*who,actor)).map(|(who,_)|who).collect()}else {Vec::new()};
        let was_down = self.st.actors[actor].life == LifeState::Downed;
        self.st.actors[actor].life = LifeState::Dead;
        let id = self.st.actors[actor].id;
        let killer = self.st.actors[actor].last_attacker.map(usize::from);
        let event = self.emit(EventKind::Died { actor: id, by: killer.map(|killer| self.st.actors[killer].id) }, Some(cause));
        self.st.deaths.push(crate::setup::DeathRecord {target:id,by:killer.map(|killer|self.st.actors[killer].id),origin:self.st.actors[actor].last_origin,cause:event});
        self.record_anatomy(actor);
        if self.pack.species[self.st.actors[actor].species.index()].decisive&&self.st.actors[actor].vitality_start>0 {
            let side=self.st.actors[actor].side;
            let milestone=self.emit(EventKind::BossDefeated {actor:id,by:killer.map(|killer|self.st.actors[killer].id),side:self.st.sides[usize::from(side)].id},Some(event));
            if self.pack.core.defeat.is_some() {self.observe_defeat(actor,&witnesses,event);}
            // Encounter significance is objective, independent of witnesses and attribution.
            let sign=match side {0=>-1,1=>1,_=>0};
            if sign!=0 {let relative=self.st.tempo.tide*sign;let after=(relative+self.pack.rules.tempo_tide_step).max(self.pack.rules.tempo_tide_surging).min(self.pack.rules.tempo_tide_bound);self.move_tide((after-relative)*sign,id,milestone);}
        }
        self.remove_from_fight(actor,event);
        if let Some(killer) = killer && self.st.actors[killer].side!=self.st.actors[actor].side {
            self.st.actors[killer].kills += 1;
            self.st.actors[killer].last_hit = true;
            for helper in self.st.actors[actor].attackers.clone() { if usize::from(helper) != killer { self.st.actors[usize::from(helper)].assists += 1; } }
        }
        // Allies already felt the fall when the combatant went down.
        if !was_down { self.allies_see_fall(actor, self.pack.rules.morale_ally_fell, event, killer); }
        if let Some(killer) = killer && self.st.actors[killer].side!=self.st.actors[actor].side { self.fire(TriggerKind::Kill, killer, Some(actor), None, event, 1); }
    }

    pub(crate) fn down(&mut self, actor: usize, cause: EventId) {
        self.st.actors[actor].life = LifeState::Downed;
        let id = self.st.actors[actor].id;
        let by = self.st.actors[actor].last_attacker.map(usize::from);
        let event = self.emit(EventKind::Downed { actor: id, by: by.map(|by| self.st.actors[by].id) }, Some(cause));
        self.remove_from_fight(actor,event);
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
        if how==Leave::Flee&&self.standard(actor,crate::guild::Standard::NoOneLeftBehind)&&self.st.actors.iter().any(|other|other.company==self.st.actors[actor].company&&other.side==self.st.actors[actor].side&&other.life==LifeState::Downed)&&let Some(stress)=pack.core.stress {
            for member in 0..self.st.actors.len() {if self.st.actors[member].company==self.st.actors[actor].company&&self.st.actors[member].side==self.st.actors[actor].side&&self.st.actors[member].life!=LifeState::Dead {self.change_gauge(member,stress,pack.rules.guild_abandon_strain,event,true);}}
        }
        if how == Leave::Surrender { self.st.social.push(crate::setup::SocialEvent { kind: crate::setup::SocialKind::Surrendered, subject: id, object: None, cause: event }); }
        self.remove_from_fight(actor,event);
        let side = self.st.actors[actor].side;
        // Seeing an ally leave is itself an event.
        if let Some(morale) = pack.core.morale {
            for ally in 0..self.st.actors.len() {
                if ally != actor && self.st.actors[ally].side == side && self.st.actors[ally].life == LifeState::Active { self.change_gauge(ally, morale, -pack.rules.morale_ally_fled, event, false); }
            }
        }
    }
}
