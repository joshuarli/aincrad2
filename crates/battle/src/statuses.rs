//! Gauges, statuses and the triggers they own. A status is the one way anything
//! lasting attaches to a combatant: a guard held, a stagger, a poison, a broken nerve.

use crate::engine::{Battle, Ctx, REACTIONS_PER_TICK, TRIGGER_DEPTH};
use crate::ids::*;
use crate::pack::*;
use crate::record::{EventKind, MoraleState};
use crate::setup::LifeState;
use crate::state::{OccPhase, Phase, StatusState, What};

/// One application of a status: how long, how many stacks, who caused it, and whether
/// a gauge threshold (rather than a duration) holds it in place.
#[derive(Clone, Copy)]
pub(crate) struct Applying {
    pub status: StatusId,
    pub scope: crate::state::ControlScope,
    pub owner:Option<u32>,
    /// 0 takes the status's authored duration.
    pub ticks: u32,
    pub stacks: u8,
    pub by: Option<usize>,
    pub held: bool,
    /// Something the bearer brought into the fight rather than something done to them
    /// in it: control protection has nothing to resist.
    pub carried: bool,
}

impl Applying {
    pub fn new(status: StatusId, by: Option<usize>) -> Applying { Applying { owner:None,scope:crate::state::ControlScope::Body, status, ticks: 0, stacks: 1, by, held: false, carried: false } }
}

impl Battle<'_> {
    /// Counts vitality `by` gave back to `to` as part of what `by` did for their side.
    /// What a fighter restores to themself is not counted: it keeps them in the fight and
    /// their blows say what that was worth.
    pub(crate) fn mended(&mut self, by: usize, to: usize, amount: i32) {
        if by != to && amount > 0 && self.st.actors[by].side == self.st.actors[to].side { self.st.actors[by].mended += amount; }
    }

    /// Changes a gauge within its bounds and applies whatever thresholds it crossed.
    /// Returns the change that actually happened.
    pub(crate) fn change_gauge(&mut self, actor: usize, gauge: GaugeId, delta: i32, cause: EventId, announce: bool) -> i32 {
        if Some(gauge)==self.pack.core.stress&&delta>0&&u64::from(self.st.now)<self.st.actors[actor].nerve_reprieve_until {return 0;}
        let delta=if Some(gauge)==self.pack.core.stress&&delta>0&&self.discipline(actor) {crate::num::pm(delta,self.pack.rules.guild_discipline_strain_share)} else {delta};
        let delta=if Some(gauge)==self.pack.core.stress&&delta>0 {crate::num::pm(delta,self.st.actors[actor].nerve.as_ref().map_or(1000,|nerve|nerve.strain_share))} else {delta};
        let delta=if Some(gauge)==self.pack.core.stress&&delta>0&&matches!(self.st.actors[actor].morale,MoraleState::Heartened|MoraleState::Exultant) {crate::num::pm(delta,self.pack.rules.tempo_heartened_stress)} else {delta};
        let floor=if Some(gauge)==self.pack.core.morale&&(self.cornered(actor)||self.discipline(actor)) {self.cornered_floor(actor)} else {0};
        let state = &mut self.st.actors[actor].gauges[gauge.index()];
        if !state.present || delta == 0 { return 0; }
        let from = state.cur;
        state.cur = (state.cur + delta).clamp(floor, state.max);
        let to = state.cur;
        if to == from { return 0; }
        let changed=if announce || gauge != self.pack.core.vitality { let id = self.st.actors[actor].id; self.emit(EventKind::GaugeChanged { actor: id, gauge, from, to }, Some(cause)) } else {cause};
        if Some(gauge)==self.pack.core.stress {
            self.st.stress.push(crate::setup::StressChange {actor:self.st.actors[actor].id,delta:to-from,cause:changed,tick:self.st.now});
            self.nerve_crossing(actor,from,to,changed);
        }
        self.gauge_thresholds(actor, gauge, cause);
        if Some(gauge)==self.pack.core.morale {self.nerve_rung(actor,cause);}
        to - from
    }

    /// Applies and lifts the statuses a gauge's thresholds hold.
    pub(crate) fn gauge_thresholds(&mut self, actor: usize, gauge: GaugeId, cause: EventId) {
        let pack = self.pack;
        let def = &pack.gauges[gauge.index()];
        if def.thresholds.is_empty() || !self.st.actors[actor].gauges[gauge.index()].present { return; }
        for threshold in &def.thresholds {
            if Some(threshold.status)==pack.core.broken&&self.nerve_at_five(actor) {continue;}
            let state = self.st.actors[actor].gauges[gauge.index()];
            let portion = crate::num::share(state.cur, state.max);
            let slack = pack.rules.threshold_slack;
            let (crossed, cleared) = if threshold.below { (portion < threshold.share, portion >= threshold.share + slack) } else { (portion >= threshold.share, portion < threshold.share - slack) };
            let held = self.st.actors[actor].statuses.iter().position(|status| status.status == threshold.status && status.held);
            match held {
                None if crossed => { self.apply_status(actor, Applying { held: true, ..Applying::new(threshold.status, None) }, cause); }
                Some(index) if cleared => self.remove_status(actor, index, cause),
                _ => {}
            }
        }
    }

    /// Applies a status. Control effects are resisted during post-control immunity and
    /// while control protection lasts. Returns whether it took hold.
    pub(crate) fn apply_status(&mut self, actor: usize, applying: Applying, cause: EventId) -> bool {
        let Applying { owner,scope, status, ticks, stacks, by, held, carried } = applying;
        let pack = self.pack;
        let def = &pack.statuses[status.index()];
        let now = self.st.now;
        if !matches!(self.st.actors[actor].life, LifeState::Active | LifeState::Downed) { return false; }
        let ticks = if ticks == 0 { def.duration } else { ticks };
        if def.control && !held && !carried {
            // Control cannot be topped up while it lasts: it runs its course, and then the
            // immunity it leaves behind runs its own. Otherwise refreshing is the stun-lock.
            if now < self.st.actors[actor].immune_until || matches!(scope,crate::state::ControlScope::Part(part) if self.st.actors[actor].part_immunity.iter().any(|(known,until)|*known==part&&now<*until)) || self.st.actors[actor].statuses.iter().any(|state| state.status == status&&state.scope==scope&&state.owner==owner) { return false; }
            // Control protection is a pool that soaks control time before any takes hold.
            if let Some(control) = pack.core.control && self.st.actors[actor].gauges[control.index()].present && self.st.actors[actor].gauges[control.index()].cur > 0 {
                self.change_gauge(actor, control, -i32::try_from(ticks.max(1)).expect("duration fits"), cause, false);
                return false;
            }
        }
        let until = if ticks == 0 { 0 } else { now + ticks };
        let uid = self.st.next_uid;
        self.st.next_uid += 1;
        let cap = def.max_stacks.max(1);
        let fighter = &mut self.st.actors[actor];
        let total = match fighter.statuses.iter_mut().find(|state| state.status == status&&state.scope==scope&&state.owner==owner) {
            Some(existing) => {
                match def.stacking {
                    Stacking::Refresh => { existing.until = until; existing.uid = uid; }
                    Stacking::Add => { existing.stacks = existing.stacks.saturating_add(stacks).min(cap); existing.until = until; existing.uid = uid; }
                    Stacking::Replace => { if until == 0 || (existing.until != 0 && until > existing.until) { existing.until = until; existing.uid = uid; } }
                }
                existing.held |= held;
                existing.by = by.map(|by| by as u16).or(existing.by);
                existing.stacks
            }
            None => {
                fighter.statuses.push(StatusState { owner,scope,status, stacks: stacks.clamp(1, cap), until, by: by.map(|by| by as u16), next_tick: now + def.interval, uid, held });
                stacks.clamp(1, cap)
            }
        };
        fighter.dirty=true;fighter.mods_dirty=true;
        let id = fighter.id;
        if until != 0 { self.schedule(until, OccPhase::Expire, self.source(actor, 0), What::Expire { actor: actor as u16, uid }); }
        let by_id = by.map(|by| self.st.actors[by].id);
        let event = self.emit(EventKind::StatusApplied {scope,until, actor: id, status, stacks: total, by: by_id }, Some(cause));
        if Some(status) == pack.core.shaken || Some(status) == pack.core.broken {
            let state = if Some(status) == pack.core.broken { MoraleState::Broken } else { MoraleState::Shaken };
            if self.st.actors[actor].morale != state && (state == MoraleState::Broken || self.st.actors[actor].morale != MoraleState::Broken) {
                self.st.actors[actor].morale = state;
                self.emit(EventKind::MoraleStateChanged { actor: id, state }, Some(event));
                if state == MoraleState::Broken { self.emit(EventKind::Routed { actor: id }, Some(event)); }
            }
        }
        if def.no_act || def.open { self.interrupt_scope(actor, by, scope,def.no_act,event); }
        if self.pack.core.guild_standards[0].is_some_and(|tag|def.tags.contains(&tag)) {self.refresh_company();}
        if self.st.actors[actor].mods_dirty { self.refresh(actor); }
        self.fire_status(actor, status, TriggerKind::Applied, by, event, 0);
        true
    }

    pub(crate) fn remove_status(&mut self, actor: usize, index: usize, cause: EventId) {
        let pack = self.pack;
        let state = self.st.actors[actor].statuses.remove(index);
        if Some(state.status)==pack.core.stabilized {self.st.actors[actor].stable=false;}
        let def = &pack.statuses[state.status.index()];
        let id = self.st.actors[actor].id;
        let event = self.emit(EventKind::StatusExpired {scope:state.scope, actor: id, status: state.status }, Some(cause));
        if def.control { match state.scope {crate::state::ControlScope::Body=>self.st.actors[actor].immune_until=self.st.now+def.immunity,crate::state::ControlScope::Part(part)=>{let until=self.st.now+def.immunity;if let Some(entry)=self.st.actors[actor].part_immunity.iter_mut().find(|(known,_)|*known==part) {entry.1=until;} else {self.st.actors[actor].part_immunity.push((part,until));self.st.actors[actor].part_immunity.sort();}}}}
        if Some(state.status) == pack.core.staggered && let Some(poise) = pack.core.poise {
            // Footing regained: poise comes back so one stagger does not chain into the next.
            let gauge = &mut self.st.actors[actor].gauges[poise.index()];
            let from=gauge.cur;
            gauge.cur = gauge.cur.max(crate::num::pm(gauge.max, pack.rules.poise_reset));
            let to=gauge.cur;
            if from!=to {self.emit(EventKind::GaugeChanged {actor:id,gauge:poise,from,to},Some(event));}
        }
        if Some(state.status) == pack.core.shaken || Some(state.status) == pack.core.broken {
            let fighter = &self.st.actors[actor];
            let has = |status: Option<StatusId>| status.is_some_and(|status| fighter.statuses.iter().any(|state| state.status == status));
            let morale = if has(pack.core.broken) { MoraleState::Broken } else if has(pack.core.shaken) { MoraleState::Shaken } else { MoraleState::Steady };
            if morale != fighter.morale { self.st.actors[actor].morale = morale; self.emit(EventKind::MoraleStateChanged { actor: id, state: morale }, Some(event)); }
        }
        if self.pack.core.guild_standards[0].is_some_and(|tag|def.tags.contains(&tag)) {self.refresh_company();}
        self.st.actors[actor].dirty=true;self.st.actors[actor].mods_dirty=true;self.refresh(actor);
        self.fire_effects(actor, state.by.map(usize::from), def.triggers.iter().filter(|(kind, _)| *kind == TriggerKind::Expired).map(|(_, effects)| effects.as_slice()), event, 0);
    }

    pub(crate) fn expire(&mut self, actor: usize, uid: u32) {
        if let Some(index) = self.st.actors[actor].statuses.iter().position(|status| status.uid == uid) {
            let cause = self.st.root;
            self.remove_status(actor, index, cause);
            self.settle(cause);
        }
    }

    /// Runs the periodic effects of every status that has come due.
    pub(crate) fn status_upkeep(&mut self, actor: usize) {
        let pack = self.pack;
        let due: Vec<(StatusId, u32, Option<u16>)> = self.st.actors[actor].statuses.iter()
            .filter(|status| pack.statuses[status.status.index()].interval > 0 && status.next_tick <= self.st.now)
            .map(|status| (status.status, status.uid, status.by)).collect();
        for (status, uid, by) in due {
            let def = &pack.statuses[status.index()];
            let Some(state) = self.st.actors[actor].statuses.iter_mut().find(|state| state.uid == uid) else { continue; };
            state.next_tick += def.interval;
            let source = by.map_or(actor, usize::from);
            let cause = self.st.root;
            let ctx = Ctx {source_part:None,offense:None,owner:None, actor: source, ability: None, via: None, aim: None, part: None, contact: None, cause, depth: 1, counter: self.bump(actor), quality: 1000 };
            self.apply_effects(&def.periodic, ctx, actor);
        }
    }

    fn fire_status(&mut self, actor: usize, status: StatusId, kind: TriggerKind, other: Option<usize>, cause: EventId, depth: u8) {
        let def = &self.pack.statuses[status.index()];
        self.fire_effects(actor, other, def.triggers.iter().filter(|(on, _)| *on == kind).map(|(_, effects)| effects.as_slice()), cause, depth);
    }

    fn fire_effects<'a>(&mut self, owner: usize, other: Option<usize>, lists: impl Iterator<Item = &'a [Effect]>, cause: EventId, depth: u8) {
        for effects in lists {
            if depth >= TRIGGER_DEPTH { let id = self.st.actors[owner].id; self.emit(EventKind::TriggerCapped { actor: id }, Some(cause)); return; }
            let ctx = Ctx {source_part:None,offense:None,owner:None, actor: owner, ability: None, via: None, aim: None, part: None, contact: None, cause, depth: depth + 1, counter: self.bump(owner), quality: 1000 };
            self.apply_effects(effects, ctx, other.unwrap_or(owner));
        }
    }

    /// Fires everything `owner` has subscribed to `kind`: its statuses' triggers first, in
    /// the order they were applied, then the first reaction ability it can afford.
    /// `other` is whoever set the trigger off.
    pub(crate) fn fire(&mut self, kind: TriggerKind, owner: usize, other: Option<usize>, tag: Option<&[TagId]>, cause: EventId, depth: u8) {
        let pack = self.pack;
        if !matches!(self.st.actors[owner].life, LifeState::Active | LifeState::Downed) { return; }
        let held: Vec<StatusId> = self.st.actors[owner].statuses.iter().map(|status| status.status).filter(|status| pack.statuses[status.index()].triggers.iter().any(|(on, _)| *on == kind)).collect();
        for status in held { self.fire_status(owner, status, kind, other, cause, depth); }
        if !self.can_react(owner) { return; }
        let candidates: Vec<(AbilityInstanceId,AbilityId, Option<u8>,u8)> = self.st.actors[owner].abilities.iter().enumerate()
            .filter(|(_,known)| pack.abilities[known.ability.index()].reaction.is_some_and(|reaction| reaction.on == kind && reaction.tag.is_none_or(|wanted| tag.is_some_and(|tags| tags.contains(&wanted)))))
            .map(|(slot,known)| (AbilityInstanceId(slot as u32),known.ability, known.via,known.clock.unwrap_or(0))).collect();
        for (instance,ability, via,clock) in candidates {
            let def = &pack.abilities[ability.index()];
            if !self.can_react_source(owner,clock)||self.unusable(owner, clock, instance).is_some() { continue; }
            if let Some(other) = other && def.target == TargetKind::Enemy && self.distance(owner, other) > self.reach(owner, ability, via) { continue; }
            if depth >= TRIGGER_DEPTH { let id = self.st.actors[owner].id; self.emit(EventKind::TriggerCapped { actor: id }, Some(cause)); return; }
            let grips=self.allocate_grips(owner,clock,&self.st.actors[owner].abilities[instance.index()],def.hands).expect("usable reaction grip allocation");
            let now = self.st.now;
            let fighter = &mut self.st.actors[owner];
            fighter.reactions_this_tick = if fighter.reactions_this_tick.0 == now { (now, fighter.reactions_this_tick.1 + 1) } else { (now, 1) };
            let before:Vec<_>=def.costs.iter().map(|&(gauge,_)|(gauge,fighter.gauges[gauge.index()].cur)).collect();
            for &(gauge, amount) in &def.costs { let state = &mut fighter.gauges[gauge.index()]; state.cur = (state.cur - amount).max(0); }
            let known = fighter.abilities.get_mut(instance.index()).expect("known reaction");
            known.ready_at = now + def.cooldown;
            known.uses = known.uses.saturating_add(1);
            let item=known.item;
            if let Some(item)=item {let held=fighter.items.iter_mut().find(|held|held.0==item).expect("usable exact reaction item");held.2=held.2.checked_add(1).expect("used count remains within the held item count");}
            let id = fighter.id;
            let against = other.map_or(id, |other| self.st.actors[other].id);
            let event = self.emit(EventKind::Reacted {source:crate::record::ActionSource {instance,generation:self.st.actors[owner].abilities[instance.index()].generation,clock,part:via.and_then(|via|self.st.actors[owner].gear[usize::from(via)].part).or(self.st.actors[owner].clocks[usize::from(clock)].part),hands:grips.count_ones() as u8}, actor: id, ability, against }, Some(cause));
            if let Some(item)=item {self.emit(EventKind::ItemUsed {actor:id,item},Some(event));}
            for (gauge,from) in before {let to=self.st.actors[owner].gauges[gauge.index()].cur;if from!=to {self.emit(EventKind::GaugeChanged {actor:id,gauge,from,to},Some(event));}}
            for &(gauge, _) in &def.costs { self.gauge_thresholds(owner, gauge, event); }
            let quality=crate::num::pm(item.and_then(|item|self.st.actors[owner].qualities.iter().find(|held|held.0==item)).map_or(1000,|held|held.1),(1000+self.tuned_source(owner,Some(ability),via,crate::pack::Tuned::Care)).max(0));
            let ctx = Ctx {source_part:via.and_then(|via|self.st.actors[owner].gear[usize::from(via)].part).or(self.st.actors[owner].clocks[usize::from(clock)].part),offense:None,owner:None, actor: owner, ability: Some(ability), via, aim: None, part: None, contact: None, cause: event, depth: depth + 1, counter: self.bump(owner), quality };
            self.apply_effects(&def.effects, ctx, other.unwrap_or(owner));
            // A reaction costs ready time like any action.
            let delay = def.reaction.map_or(0, |reaction| reaction.delay);
            if delay > 0 { self.delay_reaction_source(owner,clock,delay); }
            return;
        }
    }

    pub(crate) fn can_react_source(&self,actor:usize,clock:u8)->bool {
        self.can_react(actor)&&matches!(self.st.actors[actor].clocks[usize::from(clock)].phase,Phase::Idle|Phase::Active)&&self.blocked_until(actor,clock).is_none()
    }

    /// Reactions need a combatant who is up, in command of its body and not committed
    /// to the startup or recovery of its own action.
    pub(crate) fn can_react(&self, actor: usize) -> bool {
        let fighter = &self.st.actors[actor];
        fighter.life == LifeState::Active && !self.surprised(actor) && !self.helpless(actor)
            && !(fighter.reactions_this_tick.0 == self.st.now && fighter.reactions_this_tick.1 >= REACTIONS_PER_TICK)
            && !self.has_flag(actor, |def| def.no_act)
    }
}
