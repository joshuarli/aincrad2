//! The battle as a resumable state machine: the occurrence loop, action phases and
//! the outcome. `advance` runs until a combatant must choose; `submit` validates the
//! choice against truth and commits it. Simulated fights and the human use the same path.

use std::collections::BTreeSet;

use crate::decide::{ActionIntent, ChoiceRequest, Deciders, Reject, LegalityReason, Step, TargetSpec};
use crate::expr::Moment;
use crate::ids::*;
use crate::num::scaled;
use crate::pack::*;
use crate::perception::{CombatView, LegalIntent};
use crate::record::*;
use crate::setup::*;
use crate::state::*;

/// Reactions and triggers nested deeper than this are cut off and recorded.
pub const TRIGGER_DEPTH: u8 = 4;
/// Reactions one combatant may make on a single tick.
pub const REACTIONS_PER_TICK: u8 = 2;

pub struct Battle<'p> {
    pub(crate) pack: &'p BattlePack,
    pub(crate) st: State,
    /// Reused between decisions so routine fights do not allocate a view each time.
    scratch: CombatView,
}

/// What an effect list is being applied on behalf of.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ctx {
    pub actor: usize,
    pub ability: Option<AbilityId>,
    pub via: Option<u8>,
    pub aim: Option<PartTag>,
    pub cause: EventId,
    pub depth: u8,
    /// Keys this action's random streams together with the actor.
    pub counter: u32,
}

impl<'p> Battle<'p> {
    pub fn new(pack: &'p BattlePack, setup: &Setup, recorder: Recorder) -> Battle<'p> {
        let mut sides: Vec<Side> = setup.sides.iter().map(|side| Side { id: side.id, objective: side.objective, orders: side.orders.clone(), cohesion: 1000, result: None }).collect();
        sides.sort_by_key(|side| side.id);
        assert!(sides.windows(2).all(|pair| pair[0].id != pair[1].id), "side ids must be unique");
        let mut combatants: Vec<&CombatantSetup> = setup.combatants.iter().collect();
        // Results never depend on the order combatants were listed in.
        combatants.sort_by_key(|combatant| combatant.id);
        assert!(combatants.windows(2).all(|pair| pair[0].id != pair[1].id), "combatant ids must be unique");
        let st = State {
            seed: setup.seed, now: 0, limits: setup.limits, bands: setup.arena.bands.max(1),
            zones: setup.arena.zones.iter().map(|zone| ZoneState { def: zone.clone(), states: zone.states.clone() }).collect(),
            sides, actors: Vec::with_capacity(combatants.len()), queue: BTreeSet::new(), seq: 0, next_event: 0, next_uid: 0,
            pending: None, over: false, stalled: false,
            script: setup.script.iter().map(|step| (step.clone(), false)).collect(),
            social: Vec::new(), recorder, log: Log::default(), trace: Trace::default(), root: EventId(0),
        };
        let mut battle = Battle { pack, st, scratch: CombatView::default() };
        battle.st.root = battle.emit(EventKind::BattleStarted, None);
        for combatant in combatants { battle.enter(combatant); }
        for index in 0..battle.st.script.len() {
            if let ScriptWhen::At(tick) = battle.st.script[index].0.when {
                battle.schedule(tick, OccPhase::Script, 0, What::Script(index as u16));
            }
        }
        battle.settle(battle.st.root);
        battle.check_end();
        battle
    }

    /// Adds a combatant to the fight and puts it on the timeline.
    pub(crate) fn enter(&mut self, setup: &CombatantSetup) -> usize {
        let pack = self.pack;
        let species = &pack.species[setup.species.index()];
        let body = &pack.bodies[setup.body.index()];
        let side = self.st.sides.iter().position(|side| side.id == setup.side).expect("combatant side is declared") as u8;
        let mut attributes = species.attributes.clone();
        attributes.resize(pack.attributes.len(), 0);
        for &(attribute, value) in &setup.attributes { attributes[attribute.index()] = value; }
        let mut parts = vec![PartState::default(); body.parts.len()];
        let mut wounds = Vec::new();
        for injury in &setup.injuries {
            match injury.wound {
                None => parts[injury.part.index()].condition = Condition::Gone,
                Some(wound) => wounds.push(WoundState { part: injury.part, wound, severity: injury.severity, treated: injury.treated, old: true }),
            }
        }
        // A missing part takes everything below it.
        for part in 0..parts.len() {
            if let Some(parent) = body.parts[part].parent && parts[parent.index()].condition == Condition::Gone { parts[part].condition = Condition::Gone; }
        }
        let mount = |slot: EquipSlot| body.parts.iter().position(|part| part.slots.contains(&slot)).map(|part| PartId(part as u8));
        let mut gear: Vec<Gear> = Vec::new();
        for &equipment in &species.equipment {
            let def = &pack.equipment[equipment.index()];
            gear.push(Gear { slot: def.slot, def: equipment, integrity: def.integrity, part: mount(def.slot), lost: false, provenance: 0 });
        }
        for equipped in &setup.equipment {
            gear.push(Gear { slot: equipped.slot, def: equipped.equipment, integrity: equipped.integrity, part: mount(equipped.slot), lost: false, provenance: equipped.provenance });
        }
        for piece in &mut gear {
            if piece.part.is_some_and(|part| parts[part.index()].condition == Condition::Gone) { piece.lost = true; }
        }
        let mut abilities: Vec<Known> = Vec::new();
        let mut grant = |ability: AbilityId, via: Option<u8>, item: Option<ItemRef>| {
            if !abilities.iter().any(|known| known.ability == ability) { abilities.push(Known { ability, via, item, clock: None, ready_at: 0, uses: 0 }); }
        };
        // Carried weapons come before natural ones so a shared technique uses the better tool.
        let mut order: Vec<usize> = (0..gear.len()).collect();
        order.sort_by_key(|&index| (pack.equipment[gear[index].def.index()].natural, index));
        for index in order {
            let def = &pack.equipment[gear[index].def.index()];
            for &ability in &def.abilities { grant(ability, Some(index as u8), None); }
            if let EquipKind::Weapon(weapon) = &def.kind {
                for &ability in &pack.families[weapon.family.index()].abilities { grant(ability, Some(index as u8), None); }
            }
        }
        for &ability in &species.abilities { grant(ability, None, None); }
        for &ability in &setup.build.abilities { grant(ability, None, None); }
        for node in &setup.build.nodes { for &ability in &pack.spec_nodes[node.index()].abilities { grant(ability, None, None); } }
        for &(item, _) in &setup.consumables { grant(pack.items[item.index()].ability, None, Some(item)); }
        grant(pack.core.wait, None, None);
        if let Some(flee) = pack.core.flee { grant(flee, None, None); }
        if let Some(surrender) = pack.core.surrender { grant(surrender, None, None); }
        abilities.sort_by_key(|known| known.ability);
        let mut gauges = vec![GaugeState::default(); pack.gauges.len()];
        gauges[pack.core.vitality.index()].present = true;
        for gauge in &species.gauges { gauges[gauge.index()].present = true; }
        let clocks = (0..species.sources.len().max(1)).map(|clock| Clock {
            part: body.parts.iter().position(|part| part.source == Some(clock as u8)).map(|part| PartId(part as u8)),
            ..Clock::default()
        }).collect();
        let doctrine = &pack.doctrines[setup.doctrine.index()];
        let index = self.st.actors.len();
        self.st.actors.push(Fighter {
            id: setup.id, side, species: setup.species, body: setup.body, life: LifeState::Active, leader: setup.leader,
            attributes, stats: vec![0; pack.stats.len()], dirty: true, capacities: vec![0; pack.capacities.len()],
            parts, wounds, gauges, statuses: Vec::new(), gear, abilities,
            items: setup.consumables.iter().map(|&(item, count)| (item, count, 0)).collect(), clocks,
            band: setup.placement.band.min(self.st.bands - 1), slot: setup.placement.slot, engaged: Vec::new(), stance: None,
            doctrine: setup.doctrine,
            retreat_below: if setup.retreat_below > 0 { setup.retreat_below } else { doctrine.retreat_below },
            potion_below: if setup.potion_below > 0 { setup.potion_below } else { doctrine.potion_below },
            nodes: setup.build.nodes.clone(), proficiency: setup.build.proficiency.clone(), family_uses: Vec::new(),
            facts: Vec::new(), fact_capacity: crate::knowledge::CAPACITY, intents: Vec::new(), patterns: Vec::new(),
            moments: [0; crate::expr::MOMENTS], counter: 0, dealt: 0, kills: 0, assists: 0, rescues: 0, last_hit: false,
            morale: MoraleState::Steady, downed_for: 0, stable: false, immune_until: 0, protecting: None, last_attacker: None,
            attackers: Vec::new(), reactions_this_tick: (0, 0), joined: self.st.now,
        });
        for fact in &setup.knowledge { crate::knowledge::remember(pack, &mut self.st.actors[index], *fact); }
        self.st.actors[index].moments[Moment::BattleStart as usize] = self.st.now + 1;
        self.refresh(index);
        for gauge in 0..pack.gauges.len() {
            if !self.st.actors[index].gauges[gauge].present { continue; }
            let max = self.gauge_max(index, GaugeId(gauge as u8));
            let state = &mut self.st.actors[index].gauges[gauge];
            state.max = max;
            state.cur = crate::num::pm(max, pack.gauges[gauge].start);
        }
        for &(gauge, value) in &setup.start_gauges {
            let state = &mut self.st.actors[index].gauges[gauge.index()];
            if state.present { state.cur = value.clamp(0, state.max); }
        }
        for gauge in 0..pack.gauges.len() { self.gauge_thresholds(index, GaugeId(gauge as u8), self.st.root); }
        self.refresh(index);
        let source = self.source(index, 0);
        self.schedule(self.st.now + pack.rules.upkeep_ticks, OccPhase::Upkeep, source, What::Upkeep { actor: index as u16 });
        // Quicker combatants reach their first decision sooner.
        let rate = self.rate(index);
        for clock in 0..self.st.actors[index].clocks.len() {
            let at = self.st.now + scaled(pack.rules.opening_ticks, rate);
            self.st.actors[index].clocks[clock].ready_at = at;
            self.schedule(at, OccPhase::Ready, self.source(index, clock as u8), What::Ready { actor: index as u16, clock: clock as u8, generation: 0 });
        }
        index
    }

    // ── recording ────────────────────────────────────────────────────────────────

    /// Records a semantic event. Ids advance under every recorder so causal links and
    /// the event limit are identical whether or not anything is kept.
    pub(crate) fn emit(&mut self, kind: EventKind, cause: Option<EventId>) -> EventId {
        let id = EventId(self.st.next_event);
        self.st.next_event += 1;
        if self.st.recorder != Recorder::Off { self.st.log.events.push(Event { id, tick: self.st.now, cause, kind }); }
        id
    }

    #[inline]
    pub(crate) fn tracing(&self) -> bool { self.st.recorder == Recorder::Full }

    pub(crate) fn detail(&mut self, event: EventId, detail: Detail) {
        if self.tracing() { self.st.trace.records.push(TraceRecord { event, detail }); }
    }

    // ── timeline ─────────────────────────────────────────────────────────────────

    pub(crate) fn source(&self, actor: usize, clock: u8) -> u32 { (u32::from(self.st.actors[actor].id.0) << 8) | u32::from(clock) }

    pub(crate) fn schedule(&mut self, tick: u32, phase: OccPhase, source: u32, what: What) {
        let seq = self.st.seq;
        self.st.seq += 1;
        self.st.queue.insert(Occ { tick, phase, source, seq, what });
    }

    /// The effective action rate, never below the smallest rate the pack allows.
    pub(crate) fn rate(&self, actor: usize) -> u32 {
        u32::try_from(self.st.actors[actor].stats[self.pack.core.rate.index()].max(1)).expect("rate is positive")
    }

    pub fn now(&self) -> u32 { self.st.now }
    pub fn is_over(&self) -> bool { self.st.over }
    pub fn log(&self) -> &Log { &self.st.log }
    pub fn state(&self) -> &State { &self.st }
    pub fn pack(&self) -> &'p BattlePack { self.pack }
    pub(crate) fn index_of(&self, id: ActorId) -> Option<usize> { self.st.actors.binary_search_by_key(&id, |actor| actor.id).ok() }

    /// Runs occurrences until a choice is needed or the battle is over.
    fn pump(&mut self) {
        while !self.st.over && self.st.pending.is_none() {
            let Some(occ) = self.st.queue.pop_first() else { self.finish_battle(true); break; };
            if occ.tick > self.st.limits.max_ticks || self.st.next_event >= self.st.limits.max_events { self.finish_battle(true); break; }
            debug_assert!(occ.tick >= self.st.now, "time never regresses");
            self.st.now = occ.tick;
            match occ.what {
                What::Script(step) => self.run_script(usize::from(step)),
                What::Expire { actor, uid } => self.expire(usize::from(actor), uid),
                What::Upkeep { actor } => self.upkeep(usize::from(actor)),
                What::Cue { actor, clock, generation, index } => self.cue(usize::from(actor), clock, generation, usize::from(index)),
                What::Resolve { actor, clock, generation } => self.resolve_action(usize::from(actor), clock, generation),
                What::Finish { actor, clock, generation } => {
                    if self.st.actors[usize::from(actor)].clocks[usize::from(clock)].generation == generation { self.recover(usize::from(actor), clock); }
                }
                What::Ready { actor, clock, generation } => self.ready(usize::from(actor), clock, generation),
            }
            self.check_end();
        }
    }

    pub fn advance(&mut self) -> Step {
        self.pump();
        if self.st.over { return Step::Done(Box::new(self.outcome())); }
        let (actor, clock) = self.st.pending.expect("a running battle awaits a choice");
        let mut view = std::mem::take(&mut self.scratch);
        self.build_view(usize::from(actor), clock, &mut view);
        let request = ChoiceRequest { actor: self.st.actors[usize::from(actor)].id, view: view.clone(), deadline_tick: self.st.now };
        self.scratch = view;
        Step::Need(request)
    }

    pub fn submit(&mut self, actor: ActorId, intent: ActionIntent) -> Result<(), Reject> {
        if self.st.over { return Err(Reject::BattleEnded); }
        let Some((pending, clock)) = self.st.pending else { return Err(Reject::NotYourTurn); };
        if self.st.actors[usize::from(pending)].id != actor { return Err(Reject::NotYourTurn); }
        let chosen = self.validate(usize::from(pending), clock, &intent)?;
        self.st.pending = None;
        self.begin(usize::from(pending), clock, &intent, chosen);
        Ok(())
    }

    /// Checks an intent against truth and resolves its primary target. An intent is legal
    /// exactly when it is one of the choices the view offered.
    fn validate(&self, actor: usize, clock: u8, intent: &ActionIntent) -> Result<Option<usize>, Reject> {
        let illegal = |reason| Err(Reject::IllegalIntent(reason));
        if !self.st.actors[actor].abilities.iter().any(|known| known.ability == intent.ability) { return illegal(LegalityReason::UnknownAbility); }
        let def = &self.pack.abilities[intent.ability.index()];
        if let Some(reason) = self.unusable(actor, clock, intent.ability) { return illegal(reason); }
        let target = match (&intent.targets, def.target) {
            (TargetSpec::SelfOnly, TargetKind::Own) | (TargetSpec::Zone(_), TargetKind::Zone) => None,
            (TargetSpec::Actors(ids), TargetKind::Enemy | TargetKind::Ally) => {
                let Some(target) = ids.first().and_then(|id| self.index_of(*id)) else { return illegal(LegalityReason::BadTarget); };
                if !self.targetable(actor, intent.ability, target) { return illegal(LegalityReason::BadTarget); }
                Some(target)
            }
            _ => return illegal(LegalityReason::BadTarget),
        };
        let mut offered = Vec::new();
        self.legal(actor, clock, &mut offered);
        if !offered.contains(&LegalIntent { ability: intent.ability, target: target.map(|target| self.st.actors[target].id) }) { return illegal(LegalityReason::Compelled); }
        if let Some(aim) = intent.aim {
            let Some(target) = target else { return illegal(LegalityReason::BadAim); };
            let body = &self.pack.bodies[self.st.actors[target].body.index()];
            if !def.aimable || !body.parts.iter().any(|part| part.tags.contains(&aim)) { return illegal(LegalityReason::BadAim); }
        }
        Ok(target)
    }

    /// Runs the battle to its end, asking `deciders` for every choice.
    pub fn run(&mut self, deciders: &mut dyn Deciders) -> Outcome {
        loop {
            self.pump();
            if self.st.over { return self.outcome(); }
            let (actor, clock) = self.st.pending.expect("a running battle awaits a choice");
            let mut view = std::mem::take(&mut self.scratch);
            self.build_view(usize::from(actor), clock, &mut view);
            let id = self.st.actors[usize::from(actor)].id;
            let intent = deciders.decider(id).choose(&view);
            self.scratch = view;
            if self.submit(id, intent.clone()).is_err() {
                // A decider that asks for something impossible loses the moment, visibly.
                self.emit(EventKind::IntentRejected { actor: id, ability: intent.ability }, None);
                let wait = ActionIntent { ability: self.pack.core.wait, targets: TargetSpec::SelfOnly, aim: None, stance: None };
                self.submit(id, wait).expect("waiting is always legal");
            }
        }
    }

    pub fn snapshot(&self) -> Vec<u8> { postcard::to_allocvec(&self.st).expect("battle state serializes") }

    pub fn restore(pack: &'p BattlePack, bytes: &[u8]) -> Battle<'p> {
        Battle { pack, st: postcard::from_bytes(bytes).expect("a snapshot taken from this engine version"), scratch: CombatView::default() }
    }

    // ── occurrences ──────────────────────────────────────────────────────────────

    fn ready(&mut self, actor: usize, clock: u8, generation: u32) {
        let fighter = &self.st.actors[actor];
        if fighter.clocks[usize::from(clock)].generation != generation || fighter.life != LifeState::Active { return; }
        // A clock anchored on a lost part never acts again.
        if fighter.clocks[usize::from(clock)].part.is_some_and(|part| fighter.parts[part.index()].condition >= Condition::Crippled) { return; }
        if let Some(until) = self.blocked_until(actor) {
            self.st.actors[actor].clocks[usize::from(clock)].ready_at = until;
            self.schedule(until, OccPhase::Ready, self.source(actor, clock), What::Ready { actor: actor as u16, clock, generation });
            return;
        }
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.phase = Phase::Idle;
        state.action = None;
        self.st.pending = Some((actor as u16, clock));
    }

    /// The tick a combatant under a no-action status may act again, if it is under one.
    fn blocked_until(&self, actor: usize) -> Option<u32> {
        self.st.actors[actor].statuses.iter().filter(|status| self.pack.statuses[status.status.index()].no_act)
            .map(|status| if status.until == 0 { self.st.now + self.pack.rules.upkeep_ticks } else { status.until }).max().filter(|until| *until > self.st.now)
    }

    /// Commits a validated intent: pays for it, telegraphs it and schedules its resolution.
    fn begin(&mut self, actor: usize, clock: u8, intent: &ActionIntent, target: Option<usize>) {
        let pack = self.pack;
        let def = &pack.abilities[intent.ability.index()];
        let now = self.st.now;
        let fighter = &mut self.st.actors[actor];
        fighter.counter += 1;
        let counter = fighter.counter;
        let slot = fighter.abilities.iter().position(|known| known.ability == intent.ability).expect("validated ability");
        let (via, item) = (fighter.abilities[slot].via, fighter.abilities[slot].item);
        fighter.abilities[slot].ready_at = now + def.cooldown;
        fighter.abilities[slot].uses = fighter.abilities[slot].uses.saturating_add(1);
        if let Some(item) = item { let held = fighter.items.iter_mut().find(|held| held.0 == item).expect("carried item"); held.2 += 1; }
        if let Some(stance) = intent.stance.or(def.stance) && fighter.stance != Some(stance) { fighter.stance = Some(stance); fighter.dirty = true; }
        let mut paid = Vec::new();
        let mut debt = 0;
        for &(gauge, amount) in &def.costs {
            let state = &mut fighter.gauges[gauge.index()];
            let take = amount.min(state.cur.max(0));
            state.cur -= take;
            debt += amount - take;
            paid.push((gauge, take));
        }
        let id = fighter.id;
        let target_id = target.map(|target| self.st.actors[target].id);
        let event = self.emit(EventKind::ActionStarted { actor: id, ability: intent.ability, target: target_id, aim: intent.aim }, None);
        if let Some(item) = item { self.emit(EventKind::ItemUsed { actor: id, item }, Some(event)); }
        for &(gauge, _) in &def.costs { self.gauge_thresholds(actor, gauge, event); }
        if self.st.actors[actor].dirty { self.refresh(actor); }
        let rate = self.rate(actor);
        let startup = scaled(def.startup, rate);
        if self.tracing() { self.detail(event, Detail::Timing { base: def.startup, rate: rate as i32, debt: 0, ticks: startup }); }
        let generation = self.st.actors[actor].clocks[usize::from(clock)].generation;
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.phase = Phase::Startup;
        state.action = Some(Action { ability: intent.ability, via, item, targets: target.map(|target| target as u16).into_iter().collect(), aim: intent.aim, started: now, resolve_at: now + startup, event, paid, debt, counter });
        let source = self.source(actor, clock);
        for (index, telegraph) in def.telegraph.iter().enumerate() {
            let at = now + scaled(telegraph.at, rate).min(startup);
            if at == now { self.observe_cue(actor, clock, index); } else {
                self.schedule(at, OccPhase::Cue, source, What::Cue { actor: actor as u16, clock, generation, index: index as u8 });
            }
        }
        self.schedule(now + startup, OccPhase::Resolve, source, What::Resolve { actor: actor as u16, clock, generation });
        self.st.actors[actor].moments[Moment::Acted as usize] = now + 1;
        if let Some(target) = target && def.target == TargetKind::Enemy { self.react_to_action(actor, target, intent.ability, event); }
    }

    fn cue(&mut self, actor: usize, clock: u8, generation: u32, index: usize) {
        if self.st.actors[actor].clocks[usize::from(clock)].generation == generation { self.observe_cue(actor, clock, index); }
    }

    fn resolve_action(&mut self, actor: usize, clock: u8, generation: u32) {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        if fighter.clocks[usize::from(clock)].generation != generation { return; }
        let Some(action) = fighter.clocks[usize::from(clock)].action.clone() else { return; };
        let def = &pack.abilities[action.ability.index()];
        let id = fighter.id;
        self.forget_intents(id);
        let event = self.emit(EventKind::ActionResolved { actor: id, ability: action.ability }, Some(action.event));
        let ctx = Ctx { actor, ability: Some(action.ability), via: action.via, aim: action.aim, cause: event, depth: 0, counter: action.counter };
        let mut targets = Vec::new();
        self.expand_targets(actor, action.ability, action.via, action.targets.first().map(|target| usize::from(*target)), &mut targets);
        if def.target == TargetKind::Enemy && let Some(&first) = targets.first() && self.distance(actor, first) == 0 { self.engage(actor, first, event); }
        if pack.abilities[action.ability.index()].intents.contains(&IntentKind::Speech) {
            let target = targets.first().map(|&target| self.st.actors[target].id);
            self.emit(EventKind::SpeechAct { actor: id, ability: action.ability, target }, Some(event));
        }
        for (nth, target) in targets.into_iter().enumerate() {
            // Each target gets its own draws: the counter's low bits number the strikes of one action.
            let ctx = Ctx { counter: (action.counter << 6) | (nth as u32 & 63), ..ctx };
            self.apply_effects(&def.effects, ctx, target);
        }
        self.settle(event);
        if let Some(gear) = action.via && let EquipKind::Weapon(weapon) = &pack.equipment[self.st.actors[actor].gear[usize::from(gear)].def.index()].kind {
            let uses = &mut self.st.actors[actor].family_uses;
            match uses.iter_mut().find(|(family, _)| *family == weapon.family) { Some(entry) => entry.1 = entry.1.saturating_add(1), None => uses.push((weapon.family, 1)) }
        }
        // The actor may have fallen to a reaction or a simultaneous blow while resolving.
        if self.st.actors[actor].clocks[usize::from(clock)].generation != generation { return; }
        if def.active > 0 {
            self.st.actors[actor].clocks[usize::from(clock)].phase = Phase::Active;
            self.schedule(self.st.now + def.active, OccPhase::Finish, self.source(actor, clock), What::Finish { actor: actor as u16, clock, generation });
        } else {
            self.recover(actor, clock);
        }
    }

    /// Enters recovery: the punish window before the next decision.
    fn recover(&mut self, actor: usize, clock: u8) {
        let pack = self.pack;
        let Some(action) = self.st.actors[actor].clocks[usize::from(clock)].action.clone() else { return; };
        let def = &pack.abilities[action.ability.index()];
        let rate = self.rate(actor);
        // Stamina that could not be paid is paid in time.
        let debt = u32::try_from(crate::num::pm(action.debt, pack.rules.debt_ticks).max(0)).expect("debt fits");
        let ticks = scaled(def.recovery + debt, rate).max(pack.rules.recovery_floor.max(1));
        if self.tracing() { self.detail(action.event, Detail::Timing { base: def.recovery, rate: rate as i32, debt, ticks }); }
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.phase = Phase::Recovery;
        state.ready_at = self.st.now + ticks;
        let (at, generation) = (state.ready_at, state.generation);
        self.schedule(at, OccPhase::Ready, self.source(actor, clock), What::Ready { actor: actor as u16, clock, generation });
    }

    /// Cancels whatever a clock was doing and makes it decide again at `at`.
    pub(crate) fn reset_clock(&mut self, actor: usize, clock: u8, at: u32) {
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.generation += 1;
        state.phase = Phase::Recovery;
        state.action = None;
        state.ready_at = at;
        let generation = state.generation;
        self.schedule(at, OccPhase::Ready, self.source(actor, clock), What::Ready { actor: actor as u16, clock, generation });
    }

    /// Interrupts actions still in startup. Actions landing on this very tick are past
    /// the point of interruption, so simultaneous blows both land.
    pub(crate) fn interrupt(&mut self, actor: usize, by: Option<usize>, stagger: bool, cause: EventId) {
        let pack = self.pack;
        for clock in 0..self.st.actors[actor].clocks.len() {
            let state = &self.st.actors[actor].clocks[clock];
            let Some(action) = &state.action else { continue; };
            if state.phase != Phase::Startup || action.resolve_at <= self.st.now { continue; }
            let def = &pack.abilities[action.ability.index()];
            if !(stagger && def.interrupt.by_stagger || !stagger && def.interrupt.by_damage) { continue; }
            let action = action.clone();
            if def.interrupt.refund {
                let fighter = &mut self.st.actors[actor];
                for &(gauge, amount) in &action.paid { let state = &mut fighter.gauges[gauge.index()]; state.cur = (state.cur + amount).min(state.max); }
                if let Some(item) = action.item { let held = fighter.items.iter_mut().find(|held| held.0 == item).expect("carried item"); held.2 -= 1; }
                let known = fighter.abilities.iter_mut().find(|known| known.ability == action.ability).expect("known ability");
                known.uses -= 1;
                known.ready_at = self.st.now;
            }
            let id = self.st.actors[actor].id;
            let by_id = by.map(|by| self.st.actors[by].id);
            self.emit(EventKind::ActionInterrupted { actor: id, ability: action.ability, by: by_id, refund: def.interrupt.refund }, Some(cause));
            self.forget_intents(id);
            // The interrupted actor still pays the recovery of the action it lost.
            let ticks = scaled(def.recovery, self.rate(actor)).max(pack.rules.recovery_floor.max(1));
            self.reset_clock(actor, clock as u8, self.st.now + ticks);
        }
    }

    /// Pushes every pending decision of a combatant back (positive) or forward (negative).
    pub(crate) fn shift_time(&mut self, actor: usize, ticks: i32) {
        for clock in 0..self.st.actors[actor].clocks.len() {
            let state = &self.st.actors[actor].clocks[clock];
            if !matches!(state.phase, Phase::Recovery | Phase::Idle) || self.st.pending == Some((actor as u16, clock as u8)) { continue; }
            let at = if ticks >= 0 { state.ready_at + ticks.unsigned_abs() } else { state.ready_at.saturating_sub(ticks.unsigned_abs()).max(self.st.now) };
            self.reset_clock(actor, clock as u8, at);
        }
    }

    fn upkeep(&mut self, actor: usize) {
        let pack = self.pack;
        let life = self.st.actors[actor].life;
        if !matches!(life, LifeState::Active | LifeState::Downed) { return; }
        let cause = self.st.root;
        // Untreated wounds bleed whether or not their bearer is still standing.
        if let Some(blood) = pack.core.blood && self.st.actors[actor].gauges[blood.index()].present && !self.st.actors[actor].stable {
            let bleed: i32 = self.st.actors[actor].wounds.iter().filter(|wound| !wound.treated).map(|wound| pack.wounds[wound.wound.index()].bleed).sum();
            if bleed > 0 { self.change_gauge(actor, blood, -bleed, cause, false); }
        }
        if life == LifeState::Active {
            for gauge in 0..pack.gauges.len() {
                let def = &pack.gauges[gauge];
                let state = self.st.actors[actor].gauges[gauge];
                if !state.present || (def.regen == 0 && def.regen_stat.is_none()) { continue; }
                let step = def.regen + def.regen_stat.map_or(0, |stat| self.st.actors[actor].stats[stat.index()]);
                let rest = crate::num::pm(state.max, def.rest);
                // A gauge drifts toward its resting share and never past it.
                let delta = if state.cur < rest { step.abs().min(rest - state.cur) } else { -(step.abs().min(state.cur - rest)) };
                if delta != 0 { self.change_gauge(actor, GaugeId(gauge as u8), delta, cause, false); }
            }
            self.status_upkeep(actor);
        } else if !self.st.actors[actor].stable {
            let fighter = &mut self.st.actors[actor];
            fighter.downed_for = fighter.downed_for.saturating_add(1);
        }
        for index in 0..self.st.script.len() {
            let (step, done) = &self.st.script[index];
            if *done { continue; }
            if let ScriptWhen::Once(who, when) = &step.when && *who == self.st.actors[actor].id {
                let holds = crate::expr::holds(when, &crate::stats::TruthLens { battle: self, who: actor, actor });
                if holds { self.run_script(index); }
            }
        }
        self.settle(cause);
        if matches!(self.st.actors[actor].life, LifeState::Active | LifeState::Downed) {
            self.schedule(self.st.now + pack.rules.upkeep_ticks, OccPhase::Upkeep, self.source(actor, 0), What::Upkeep { actor: actor as u16 });
        }
    }

    fn run_script(&mut self, index: usize) {
        if std::mem::replace(&mut self.st.script[index].1, true) { return; }
        let action = self.st.script[index].0.action.clone();
        let named = match &action { ScriptAction::Remove(actor) | ScriptAction::Effect(actor, _) | ScriptAction::Doctrine(actor, _) => Some(*actor), ScriptAction::Spawn(setup) => Some(setup.id) };
        let event = self.emit(EventKind::ScriptEvent { step: index as u16, actor: named }, None);
        match action {
            ScriptAction::Remove(id) => {
                if let Some(actor) = self.index_of(id) && matches!(self.st.actors[actor].life, LifeState::Active | LifeState::Downed) {
                    self.st.actors[actor].last_attacker = None;
                    self.die(actor, event);
                }
            }
            ScriptAction::Spawn(setup) => {
                // Combatants stay sorted by id, so a newcomer must sort after everyone present.
                assert!(self.st.actors.last().is_none_or(|last| last.id < setup.id), "spawned combatants take ids above every existing one");
                let actor = self.enter(&setup);
                let id = self.st.actors[actor].id;
                self.emit(EventKind::Summoned { actor: id, by: None }, Some(event));
            }
            ScriptAction::Effect(id, effect) => {
                if let Some(actor) = self.index_of(id) {
                    let ctx = Ctx { actor, ability: None, via: None, aim: None, cause: event, depth: 0, counter: self.bump(actor) };
                    self.apply_effect(&effect, ctx, actor);
                }
            }
            ScriptAction::Doctrine(id, doctrine) => { if let Some(actor) = self.index_of(id) { self.st.actors[actor].doctrine = doctrine; } }
        }
        self.settle(event);
    }

    /// Advances a combatant's draw counter and returns a key for one more keyed stream.
    pub(crate) fn bump(&mut self, actor: usize) -> u32 {
        let fighter = &mut self.st.actors[actor];
        fighter.counter += 1;
        fighter.counter << 6
    }

    // ── ending ───────────────────────────────────────────────────────────────────

    fn side_active(&self, side: usize) -> bool { self.st.actors.iter().any(|actor| usize::from(actor.side) == side && actor.life == LifeState::Active) }

    /// Ends the battle once at most one side can still act, or an objective is met.
    pub(crate) fn check_end(&mut self) {
        if self.st.over { return; }
        let sides = self.st.sides.len();
        let mut winner = None;
        for side in 0..sides {
            let met = match self.st.sides[side].objective {
                Objective::Survive(ticks) => self.st.now >= ticks && self.side_active(side),
                Objective::BreakPart(actor, part) => self.index_of(actor).is_some_and(|actor| self.st.actors[actor].parts[part.index()].condition == Condition::Gone),
                Objective::Escape => self.st.actors.iter().filter(|actor| usize::from(actor.side) == side).all(|actor| actor.life != LifeState::Active)
                    && self.st.actors.iter().any(|actor| usize::from(actor.side) == side && actor.life == LifeState::Fled),
                _ => false,
            };
            if met && winner.is_none() { winner = Some(side); }
        }
        let standing: Vec<usize> = (0..sides).filter(|&side| self.side_active(side)).collect();
        // A protected combatant's death ends the fight for their protectors.
        let failed = (0..sides).find(|&side| matches!(self.st.sides[side].objective, Objective::Protect(actor) if self.index_of(actor).is_none_or(|actor| self.st.actors[actor].life == LifeState::Dead)));
        if winner.is_none() && standing.len() > 1 && failed.is_none() { return; }
        if let Some(side) = winner { let id = self.st.sides[side].id; self.emit(EventKind::ObjectiveMet { side: id }, None); }
        let winner = winner.or(match (standing.as_slice(), failed) {
            (&[only], None) => Some(only),
            (&[first, second], Some(lost)) => Some(if first == lost { second } else { first }),
            _ => None,
        });
        self.conclude(winner);
    }

    fn conclude(&mut self, winner: Option<usize>) {
        let pack = self.pack;
        // Whoever holds the field decides what happens to those who can no longer fight.
        if let Some(side) = winner {
            let merciful = matches!(self.st.sides[side].objective, Objective::Capture | Objective::Incapacitate | Objective::Rout | Objective::Escape)
                || self.st.actors.iter().filter(|actor| usize::from(actor.side) == side && actor.life == LifeState::Active).all(|actor| pack.doctrines[actor.doctrine.index()].mercy);
            let victor = self.st.actors.iter().position(|actor| usize::from(actor.side) == side && actor.life == LifeState::Active);
            for actor in 0..self.st.actors.len() {
                if self.st.actors[actor].life != LifeState::Downed { continue; }
                if usize::from(self.st.actors[actor].side) == side {
                    // Allies who hold the field reach their fallen in time.
                    if !self.st.actors[actor].stable && let Some(by) = victor {
                        self.st.actors[actor].stable = true;
                        let (id, by_id) = (self.st.actors[actor].id, self.st.actors[by].id);
                        let event = self.emit(EventKind::Stabilized { actor: id, by: by_id }, None);
                        self.st.actors[by].rescues += 1;
                        self.st.social.push(SocialEvent { kind: SocialKind::AllyRescued, subject: by_id, object: Some(id), cause: event });
                    }
                } else if merciful {
                    if let Some(by) = victor {
                        let (id, by_id) = (self.st.actors[actor].id, self.st.actors[by].id);
                        let event = self.emit(EventKind::MercyShown { actor: by_id, to: id }, None);
                        self.st.social.push(SocialEvent { kind: SocialKind::MercyShown, subject: by_id, object: Some(id), cause: event });
                    }
                } else {
                    let cause = self.st.root;
                    self.st.actors[actor].last_attacker = victor.map(|victor| victor as u16);
                    self.die(actor, cause);
                }
            }
        }
        for side in 0..self.st.sides.len() {
            let members = || self.st.actors.iter().filter(move |actor| usize::from(actor.side) == side);
            let result = if winner == Some(side) { SideResult::Won }
                else if members().any(|actor| actor.life == LifeState::Active) { SideResult::Lost }
                else if members().any(|actor| actor.life == LifeState::Fled) && !members().any(|actor| matches!(actor.life, LifeState::Surrendered)) { SideResult::Fled }
                else if members().any(|actor| actor.life == LifeState::Surrendered) { SideResult::Surrendered }
                else { SideResult::Lost };
            self.st.sides[side].result = Some(result);
        }
        // Those who fled while allies fought on, and lost them, abandoned them.
        for actor in 0..self.st.actors.len() {
            if self.st.actors[actor].life != LifeState::Fled { continue; }
            let side = self.st.actors[actor].side;
            let left_behind = self.st.actors.iter().position(|other| other.side == side && matches!(other.life, LifeState::Dead | LifeState::Downed) && other.joined <= self.st.now);
            if let Some(other) = left_behind && !self.st.social.iter().any(|event| event.kind == SocialKind::AllyAbandoned && event.subject == self.st.actors[actor].id) {
                let (id, other_id) = (self.st.actors[actor].id, self.st.actors[other].id);
                let cause = self.st.root;
                self.st.social.push(SocialEvent { kind: SocialKind::AllyAbandoned, subject: id, object: Some(other_id), cause });
            }
        }
        self.finish_battle(false);
    }

    fn finish_battle(&mut self, stalled: bool) {
        if self.st.over { return; }
        if stalled {
            for side in &mut self.st.sides {
                side.result = Some(if matches!(side.objective, Objective::Stall) { SideResult::Won } else { SideResult::Stalemate });
            }
        }
        for side in 0..self.st.sides.len() {
            let (id, result) = (self.st.sides[side].id, self.st.sides[side].result.expect("every side has a result"));
            self.emit(EventKind::SideResolved { side: id, result }, None);
        }
        self.st.stalled = stalled;
        self.st.over = true;
        self.st.pending = None;
        self.emit(EventKind::BattleEnded { stalled }, None);
    }

    /// The canonical final state hashed into `state_digest`: what happened to whom, with
    /// nothing that depends on whether the fight was recorded.
    fn outcome(&mut self) -> Outcome {
        let pack = self.pack;
        let results: Vec<(SideId, SideResult)> = self.st.sides.iter().map(|side| (side.id, side.result.expect("ended"))).collect();
        let mut carryover = Vec::with_capacity(self.st.actors.len());
        let mut contribution = Vec::with_capacity(self.st.actors.len());
        let mut learned = Vec::new();
        let dealt_by_side: Vec<i64> = (0..self.st.sides.len()).map(|side| self.st.actors.iter().filter(|actor| usize::from(actor.side) == side).map(|actor| i64::from(actor.dealt)).sum()).collect();
        for actor in &self.st.actors {
            let mut injuries: Vec<Injury> = actor.wounds.iter().map(|wound| {
                let def = &pack.wounds[wound.wound.index()];
                Injury { part: wound.part, wound: Some(wound.wound), severity: wound.severity, permanent: def.permanent, treated: wound.treated }
            }).collect();
            let body = &pack.bodies[actor.body.index()];
            for (part, state) in actor.parts.iter().enumerate() {
                // Only the topmost lost part is an injury; what hung below it went with it.
                let parent_gone = body.parts[part].parent.is_some_and(|parent| actor.parts[parent.index()].condition == Condition::Gone);
                if state.condition == Condition::Gone && !parent_gone { injuries.push(Injury { part: PartId(part as u8), wound: None, severity: 3, permanent: true, treated: false }); }
            }
            injuries.sort();
            let vitality = actor.gauges[pack.core.vitality.index()].cur;
            carryover.push(Carryover {
                actor: actor.id, vitality, blood: pack.core.blood.map_or(0, |blood| actor.gauges[blood.index()].cur),
                gauges: pack.gauges.iter().enumerate().filter(|(gauge, def)| def.persistent && actor.gauges[*gauge].present).map(|(gauge, _)| (GaugeId(gauge as u8), actor.gauges[gauge].cur)).collect(),
                injuries,
                integrity: actor.gear.iter().filter(|gear| !pack.equipment[gear.def.index()].natural).map(|gear| (gear.slot, if gear.lost { 0 } else { gear.integrity })).collect(),
                consumed: actor.items.iter().filter(|item| item.2 > 0).map(|item| (item.0, item.2)).collect(),
                proficiency: actor.family_uses.iter().map(|&(family, uses)| (family, i32::from(uses))).collect(),
                alive: actor.life != LifeState::Dead, status: actor.life,
                statuses: actor.statuses.iter().filter(|status| pack.statuses[status.status.index()].lasting).map(|status| status.status).collect(),
                kills: actor.kills,
            });
            let total = dealt_by_side[usize::from(actor.side)];
            contribution.push(Contribution {
                actor: actor.id,
                damage_share: if total > 0 { u16::try_from(i64::from(actor.dealt) * 1000 / total).expect("share fits") } else { 0 },
                assists: actor.assists, rescues: actor.rescues, last_hit: actor.last_hit,
            });
            for fact in actor.facts.iter().filter(|fact| fact.provenance == Provenance::Observed && fact.last_confirmed > 0) { learned.push((actor.id, *fact)); }
        }
        let digest = postcard::to_allocvec(&(&results, self.st.now, &carryover, &self.st.social, &contribution, &learned, self.st.stalled, self.st.next_event)).expect("outcome serializes");
        let log = std::mem::take(&mut self.st.log);
        let trace = std::mem::take(&mut self.st.trace);
        let recorder = self.st.recorder;
        Outcome {
            results, duration: self.st.now, carryover, social: self.st.social.clone(), contribution, learned,
            log_digest: (recorder != Recorder::Off).then(|| *blake3::hash(&postcard::to_allocvec(&log).expect("log serializes")).as_bytes()),
            log, trace: (recorder == Recorder::Full).then_some(trace),
            state_digest: *blake3::hash(&digest).as_bytes(), stalled: self.st.stalled,
        }
    }

    /// Fills `out` with what `actor` may choose now, in ascending `(ability, target)` order.
    pub(crate) fn legal(&self, actor: usize, clock: u8, out: &mut Vec<LegalIntent>) {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        for known in &fighter.abilities {
            if out.len() >= crate::perception::LEGAL_CAP { break; }
            let def = &pack.abilities[known.ability.index()];
            // Reactions fire on their trigger, never on their owner's clock.
            if def.reaction.is_some() || self.unusable(actor, clock, known.ability).is_some() { continue; }
            match def.target {
                TargetKind::Own | TargetKind::Zone => out.push(LegalIntent { ability: known.ability, target: None }),
                TargetKind::Enemy | TargetKind::Ally => {
                    for target in 0..self.st.actors.len() {
                        if out.len() >= crate::perception::LEGAL_CAP { break; }
                        if self.targetable(actor, known.ability, target) { out.push(LegalIntent { ability: known.ability, target: Some(self.st.actors[target].id) }); }
                    }
                }
            }
        }
        // Fear, taunts and a broken nerve narrow what is possible; they never choose.
        // Each narrowing applies only while it leaves something to do.
        for status in &fighter.statuses {
            for bias in &pack.statuses[status.status.index()].bias {
                let has = |legal: &LegalIntent, kind: IntentKind| pack.abilities[legal.ability.index()].intents.contains(&kind);
                match *bias {
                    Bias::Compel(kind) => if out.iter().any(|legal| has(legal, kind)) { out.retain(|legal| has(legal, kind)); },
                    Bias::Forbid(kind) => if out.iter().any(|legal| !has(legal, kind)) { out.retain(|legal| !has(legal, kind)); },
                    Bias::Fixate => {
                        let Some(source) = status.by.map(|by| self.st.actors[usize::from(by)].id) else { continue; };
                        let hostile = |legal: &LegalIntent| pack.abilities[legal.ability.index()].target == TargetKind::Enemy;
                        if out.iter().any(|legal| hostile(legal) && legal.target == Some(source)) { out.retain(|legal| !hostile(legal) || legal.target == Some(source)); }
                    }
                    Bias::Confuse => {}
                }
            }
        }
    }
}

/// Resolves a whole battle with the given deciders.
pub fn resolve(pack: &BattlePack, setup: &Setup, deciders: &mut dyn Deciders, recorder: Recorder) -> Outcome {
    Battle::new(pack, setup, recorder).run(deciders)
}
