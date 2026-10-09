//! The battle as a resumable state machine: the occurrence loop, action phases and
//! the outcome. `advance` runs until a combatant must choose; `submit` validates the
//! choice against truth and commits it. Simulated fights and the human use the same path.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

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
    fingerprint:std::cell::OnceCell<[u8;32]>,
    pub(crate) st: State,
    /// Reused between decisions so routine fights do not allocate a view each time.
    scratch: CombatView,
    /// Perceptions retired from the last view, kept for their buffers.
    pub(crate) spare: Vec<crate::perception::Perceived>,
    pub(crate) targets: Vec<usize>,
    /// How well each watcher had timed the action now resolving: `(watcher, whether their
    /// timing was right)`, for the action whose resolution is the event `read_of`. Rebuilt
    /// for every action, so nothing of it outlives the resolution it describes.
    pub(crate) reads: Vec<(u16, bool)>,
    pub(crate) read_of: Option<EventId>,
}

/// What an effect list is being applied on behalf of.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ctx {
    pub actor: usize,
    pub ability: Option<AbilityId>,
    pub via: Option<u8>,
    pub aim: Option<PartTag>,
    pub part: Option<PartId>,
    pub contact: Option<PartId>,
    pub cause: EventId,
    pub depth: u8,
    /// Keys this action's random streams together with the actor.
    pub counter: u64,
    /// How good the thing being used is, permille of a plain one: what an item restores,
    /// how long what it puts on lasts and how hard it hits scale by it. 1000 without an item.
    pub quality: i32,
}

impl<'p> Battle<'p> {
    pub fn try_new(pack: &'p BattlePack,setup:&Setup,recorder:Recorder)->Result<Battle<'p>,String> {
        crate::boundary::validate_setup(pack,setup)?;
        Ok(Self::new(pack,setup,recorder))
    }

    pub fn new(pack: &'p BattlePack, setup: &Setup, recorder: Recorder) -> Battle<'p> {
        let mut sides: Vec<Side> = setup.sides.iter().map(|side| Side { id: side.id, objective: side.objective, orders: side.orders.clone(), home: 0, result: None }).collect();
        sides.sort_by_key(|side| side.id);
        assert!(sides.windows(2).all(|pair| pair[0].id != pair[1].id), "side ids must be unique");
        let mut combatants: Vec<&CombatantSetup> = setup.combatants.iter().collect();
        // Results never depend on the order combatants were listed in.
        combatants.sort_by_key(|combatant| combatant.id);
        assert!(combatants.windows(2).all(|pair| pair[0].id != pair[1].id), "combatant ids must be unique");
        for actor in &combatants {
            assert!(actor.orders.len()<=combatants.len()&&actor.orders.windows(2).all(|pair|pair[0].by<pair[1].by),"scoped commands have at most one sorted command per issuer");
            for command in &actor.orders {
            assert!((0..=1000).contains(&command.authority),"command authority is a bounded share");
            assert!(combatants.iter().any(|issuer|issuer.id==command.by&&issuer.side==actor.side&&issuer.order_scope==OrderScope::Recipients),"a scoped command names a declared issuer on the same side");
            if let Order::RetreatAt(share)=command.order {assert!((0..=1000).contains(&share),"ordered retreat is a bounded share");}
        }}
        let st = State {impacts:Vec::new(),deaths:Vec::new(),phases:Vec::new(),
            tempo: crate::tempo::Tempo {escape:true,..crate::tempo::Tempo::default()}, seed: setup.seed, now: 0, limits: setup.limits, bands: setup.arena.bands.max(1),
            zones: setup.arena.zones.iter().map(|zone| ZoneState { def: zone.clone(), states: zone.states.clone() }).collect(),
            sides, actors: Vec::with_capacity(combatants.len()), queue: BinaryHeap::new(), seq: 0, next_event: 0, next_uid: 0,
            pending: None, over: false, stalled: false, recount: true,
            timed_objectives: setup.sides.iter().any(|side| matches!(side.objective, Objective::Survive(_) | Objective::BreakPart(..) | Objective::Escape | Objective::Protect(_) | Objective::FirstBlood | Objective::Half)),
            script: setup.script.iter().map(|step| (step.clone(), false)).collect(),
            social: Vec::new(), nerve_tests: Vec::new(), stress: Vec::new(), recorder, log: Log::default(), trace: Trace::default(), root: EventId(0),
        };
        let mut battle = Battle { fingerprint:std::cell::OnceCell::new(),pack, st, scratch: CombatView::default(), spare: Vec::new(), targets: Vec::new(), reads: Vec::new(), read_of: None };
        battle.st.root = battle.emit(EventKind::BattleStarted, None);
        for combatant in combatants { battle.enter(combatant); }
        if let Some(opening) = &setup.opening { battle.open(opening); }
        battle.orient();
        for index in 0..battle.st.script.len() {
            if let ScriptWhen::At(tick) = battle.st.script[index].0.when {
                battle.schedule(tick, OccPhase::Script, 0, What::Script(index as u16));
            }
        }
        battle.refresh_company();
        for actor in 0..battle.st.actors.len() {if pack.species[battle.st.actors[actor].species.index()].decisive&&battle.st.actors[actor].vitality_start>0 {battle.record_phase(actor,battle.st.actors[actor].doctrine,battle.st.root);}}
        for actor in 0..battle.st.actors.len() {battle.update_cornered(actor,battle.st.root);}
        battle.dreadful_opening();
        battle.settle(battle.st.root);
        battle.check_end();
        battle
    }

    /// Adds a combatant to the fight and puts it on the timeline.
    pub(crate) fn enter(&mut self, setup: &CombatantSetup) -> usize {
        if let Some(nerve)=&setup.nerve {
            assert!(self.pack.core.stress.is_some(),"a nerve setup requires the carried stress gauge");
            assert!(nerve.armed&!31==0&&nerve.strain_share>=0,"nerve arming and strain share are bounded");
            assert!(nerve.levels.windows(2).all(|pair|pair[0].level<pair[1].level&&pair[0].threshold<=pair[1].threshold),"nerve levels and thresholds ascend");
            for level in &nerve.levels {
                assert!((1..=5).contains(&level.level)&&level.hold_permille<=1000&&level.rearm_below<=level.threshold,"nerve level bounds");
                for entry in &level.entries {assert_eq!(entry.held,matches!(entry.effect,NerveEffect::Hold),"holding has no break effect");}
            }
        }
        assert!(setup.bonds.iter().all(|bond|bond.other!=setup.id&&(0..=1000).contains(&bond.strength)),"bonds name companions and have bounded strength");
        assert!(setup.bonds.windows(2).all(|pair|pair[0].other<pair[1].other),"bonds are sorted by unique companion IDs");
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
            assert!(injury.part.index()<parts.len(),"carried injury names an existing part");
            parts[injury.part.index()].condition=parts[injury.part.index()].condition.max(injury.condition);
            parts[injury.part.index()].damage=parts[injury.part.index()].damage.max(injury.damage);
            parts[injury.part.index()].detached=injury.detached;
            match (injury.wound, injury.prosthetic) {
                (None, None) if injury.permanent => { parts[injury.part.index()].condition = Condition::Gone; parts[injury.part.index()].bound = injury.treated; }
                (None,None)=>{},
                (None, Some(prosthetic)) => {
                    let fits = pack.prosthetics[prosthetic.index()].part_tags.iter().all(|tag| body.parts[injury.part.index()].tags.contains(tag));
                    assert!(fits, "prosthetic `{}` does not fit the {}", pack.prosthetics[prosthetic.index()].name, body.parts[injury.part.index()].name);
                    parts[injury.part.index()].prosthetic = Some(prosthetic);parts[injury.part.index()].condition=Condition::Sound;parts[injury.part.index()].damage=0;parts[injury.part.index()].detached=false;parts[injury.part.index()].bound=true;
                }
                (Some(wound), _) => {if pack.wounds[wound.index()].cripples {parts[injury.part.index()].condition=parts[injury.part.index()].condition.max(Condition::Crippled);}if pack.wounds[wound.index()].destroys {parts[injury.part.index()].condition=Condition::Gone;}wounds.push(WoundState {cause:None,care:injury.care,by:None,part:injury.part,wound,severity:injury.severity,treated:injury.treated,bled:0});},
            }
        }
        // A missing part takes everything below it, and a made part stands for everything below it.
        for _ in 0..parts.len() { for part in 0..parts.len() {
            let Some(parent) = body.parts[part].parent else { continue; };
            if parts[parent.index()].condition == Condition::Gone { parts[part].condition = Condition::Gone; }
            if parts[part].prosthetic.is_none() { parts[part].prosthetic = parts[parent.index()].prosthetic; }
        }
        }
        let mount = |slot: EquipSlot| body.parts.iter().position(|part| part.slots.contains(&slot)).map(|part| PartId(part as u8));
        let mut gear: Vec<Gear> = Vec::new();
        for &equipment in &species.equipment {
            let def = &pack.equipment[equipment.index()];
            let mounts:Vec<Option<PartId>>=if def.natural && matches!(def.kind,EquipKind::Weapon(_)) {let found:Vec<_>=body.parts.iter().enumerate().filter(|(_,part)|part.slots.contains(&def.slot)).map(|(part,_)|Some(PartId(part as u8))).collect();if found.is_empty() {vec![None]} else {found}} else {vec![mount(def.slot)]};
            for part in mounts {gear.push(Gear {visor_open:false,grips:0,dropped_at:None,slot:def.slot,def:equipment,integrity:def.integrity,quality:1000,part,lost:false,usable:true,provenance:0});}
        }
        for equipped in &setup.equipment {
            gear.push(Gear {visor_open:equipped.visor_open,grips:0,dropped_at:None, slot: equipped.slot, def: equipped.equipment, integrity: equipped.integrity, quality: equipped.quality, part: equipped.part.or_else(||mount(equipped.slot)), lost: false, usable: true, provenance: equipped.provenance });
        }
        for piece in &mut gear {
            if piece.part.is_some_and(|part| parts[part.index()].condition == Condition::Gone) { piece.lost = true; }
        }
        let mut abilities: Vec<Known> = Vec::new();
        // What a part with a clock of its own carries is used on that clock and no other: a
        // tail's lash is the tail's to throw, and goes when the tail does.
        let bound = |via: Option<u8>| via.and_then(|index| gear[usize::from(index)].part).and_then(|part| body.parts[part.index()].source);
        let mut grant = |ability: AbilityId, via: Option<u8>, item: Option<ItemRef>| {
            if !abilities.iter().any(|known| known.ability == ability && known.via == via && known.item == item) { abilities.push(Known { ability, via, item, clock: bound(via), ready_at: 0, uses: 0 }); }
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
        for (index, held) in setup.build.nodes.iter().enumerate() {
            let node = &pack.spec_nodes[held.node.index()];
            assert!((1..=node.levels.max(1)).contains(&held.level), "spec node `{}` is held at level {}, outside 1..={}", node.name, held.level, node.levels.max(1));
            assert!(!setup.build.nodes[..index].iter().any(|earlier| earlier.node == held.node), "spec node `{}` is held twice", node.name);
            // A node that asks for a weapon family teaches techniques of that weapon: they are
            // used through the carried piece of the family, and without one there is nothing
            // to use them with.
            let via = match node.requires_family {
                None => None,
                Some(family) => match gear.iter().position(|piece| matches!(&pack.equipment[piece.def.index()].kind, EquipKind::Weapon(weapon) if weapon.family == family)) { Some(piece) => Some(piece as u8), None => continue },
            };
            for &ability in &node.abilities { grant(ability, via, None); }
        }
        for &(item, _) in &setup.consumables { grant(pack.items[item.index()].ability, None, Some(item)); }
        grant(pack.core.wait, None, None);
        if let Some(flee) = pack.core.flee { grant(flee, None, None); }
        if let Some(surrender) = pack.core.surrender { grant(surrender, None, None); }
        // Proficiency does not change inside a fight, so a technique out of reach now stays out
        // of reach: dropping it here keeps every later decision from weighing it.
        let proficiency = |family: FamilyId| setup.build.proficiency.iter().find(|(known, _)| *known == family).map_or(0, |(_, value)| *value);
        abilities.retain(|known| {
            let needed = pack.abilities[known.ability.index()].proficiency;
            needed == 0 || known.via.is_some_and(|index| match &pack.equipment[gear[usize::from(index)].def.index()].kind { EquipKind::Weapon(weapon) => proficiency(weapon.family) >= needed, EquipKind::Armor(_) => false })
        });
        // What is in hand comes before what the body has, and that before what anyone can
        // do: a rule that asks for "a basic attack" means the weapon, not the fist, whatever
        // order the pack happens to define them in.
        let held = |known: &Known| match known.via { Some(index) => u8::from(pack.equipment[gear[usize::from(index)].def.index()].natural), None => 2 };
        abilities.sort_by_key(|known| (held(known), known.ability));
        let mut gauges = vec![GaugeState::default(); pack.gauges.len()];
        gauges[pack.core.vitality.index()].present = true;
        for gauge in &species.gauges { gauges[gauge.index()].present = true; }
        assert!(gear.len()<=256,"at most 256 gear instances");
        let clocks = (0..species.sources.len().max(1)).map(|clock| Clock {
            part: body.parts.iter().position(|part| part.source == Some(clock as u8)).map(|part| PartId(part as u8)),
            ..Clock::default()
        }).collect();
        let doctrine = &pack.doctrines[setup.doctrine.index()];
        let index = self.st.actors.len();
        self.st.actors.push(Fighter {
            order_scope:setup.order_scope,orders:setup.orders.clone(),
            company:setup.company, bonds: setup.bonds.clone(), nerve: setup.nerve.clone(), nerve_reprieve_until: self.st.now+setup.nerve.as_ref().map_or(0,|nerve|nerve.reprieve_remaining), nerve_counter:0, incoming_switch:None, frozen_until:0, nerve_running:false, nerve_berserk_until:0, switching:None, covering:false,
            id: setup.id, side, species: setup.species, body: setup.body, bulk: species.bulk.max(1), life: LifeState::Active, leader: setup.leader,
            attributes, stats: vec![0; pack.stats.len()], dirty: true, mods_dirty: true, hands: 0, covered: 0, vital_lost: false, capacities: vec![0; pack.capacities.len()],
            parts, wounds, drifting: (0..pack.gauges.len()).filter(|&gauge| gauges[gauge].present && (pack.gauges[gauge].regen != 0 || pack.gauges[gauge].regen_stat.is_some())).map(|gauge| GaugeId(gauge as u8)).collect(),
            gauges, statuses: Vec::new(), gear, abilities,
            items: setup.consumables.iter().map(|&(item, count)| (item, count, 0)).collect(), qualities: setup.qualities.clone(), clocks,
            band: setup.placement.band.min(self.st.bands - 1), slot: setup.placement.slot, engaged: Vec::new(), stance: None,
            doctrine: setup.doctrine,
            retreat_below: if setup.retreat_below > 0 { setup.retreat_below } else { doctrine.retreat_below },
            potion_below: if setup.potion_below > 0 { setup.potion_below } else { doctrine.potion_below },
            nodes: setup.build.nodes.clone(), proficiency: setup.build.proficiency.clone(), family_uses: Vec::new(),
            facts: Vec::new(), fact_capacity: crate::knowledge::CAPACITY, intents: Vec::new(), patterns: Vec::new(),
            moments: [0; crate::expr::MOMENTS], counter: 0, dealt: 0, mended: 0, kills: 0, assists: 0, rescues: 0, tended: 0, last_hit: false,
            morale: MoraleState::Steady, downed_for: 0, stable: false, immune_until: 0, protecting: None, last_attacker: None,
            attackers: Vec::new(), threat: Vec::new(), reactions_this_tick: (0, 0), joined: self.st.now, vitality_start: 0,
        });
        self.st.actors[index].vital_lost = pack.core.tag_vital.is_some_and(|vital| body.parts.iter().zip(&self.st.actors[index].parts).any(|(def, state)| state.condition == Condition::Gone && def.tags.contains(&vital)));
        for fact in &setup.knowledge { crate::knowledge::remember(pack, &mut self.st.actors[index], *fact); }
        // What a combatant brought with them is part of the record of the fight they brought it to.
        for injury in &setup.injuries { self.emit(EventKind::EnteredHurt { actor: setup.id, part: injury.part, wound: injury.wound, prosthetic: injury.prosthetic }, Some(self.st.root)); }
        self.st.actors[index].moments[Moment::BattleStart as usize] = self.st.now + 1;
        self.st.recount = true;
        self.refresh(index);
        if let Some(frame) = pack.core.frame { self.st.actors[index].bulk = crate::num::pm(species.bulk, self.st.actors[index].stats[frame.index()]).max(1); }
        for gauge in 0..pack.gauges.len() {
            if !self.st.actors[index].gauges[gauge].present { continue; }
            let max = self.gauge_max(index, GaugeId(gauge as u8));
            let state = &mut self.st.actors[index].gauges[gauge];
            state.max = max;
            state.cur = crate::num::pm(max, pack.gauges[gauge].start);
        }
        for &(gauge, share) in &setup.start_shares {
            let state = &mut self.st.actors[index].gauges[gauge.index()];
            if state.present { state.cur = crate::num::pm(state.max, share.clamp(0, 1000)); }
        }
        for &(gauge, value) in &setup.start_gauges {
            let state = &mut self.st.actors[index].gauges[gauge.index()];
            if state.present { state.cur = value.clamp(0, state.max); }
        }
        if let Some(stress)=pack.core.stress {let value=self.st.actors[index].gauges[stress.index()].cur;self.nerve_crossing(index,value,value,self.st.root);}
        self.st.actors[index].vitality_start = self.st.actors[index].gauges[pack.core.vitality.index()].cur;
        for gauge in 0..pack.gauges.len() { self.gauge_thresholds(index, GaugeId(gauge as u8), self.st.root); }
        // What a combatant walks in with is on them before anything is timed, so it bears on
        // their first decision as on every later one.
        for &(status, stacks) in &setup.start_statuses {
            self.apply_status(index, crate::statuses::Applying { stacks: stacks.max(1), carried: true, ..crate::statuses::Applying::new(status, Some(index)) }, self.st.root);
        }
        if pack.core.inspired_resolve.is_some_and(|status|setup.start_statuses.iter().any(|(held,_)|*held==status))&&let Some(morale)=pack.core.morale {
            let gauge=self.st.actors[index].gauges[morale.index()];
            let floor=i32::try_from(a2_base::fixed::ceil_div(i64::from(gauge.max)*i64::from(pack.rules.tempo_heartened_share),1000)).expect("inspired morale fits");
            self.change_gauge(index,morale,(floor-gauge.cur).max(0),self.st.root,true);
            self.nerve_rung(index,self.st.root);
        }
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

    /// Works out which end of the line each side calls home, from where it started
    /// relative to everyone else. A side in the middle of its enemies has no home.
    fn orient(&mut self) {
        for side in 0..self.st.sides.len() {
            let mean = |own: bool| -> Option<i64> {
                let bands: Vec<i64> = self.st.actors.iter().filter(|actor| (usize::from(actor.side) == side) == own).map(|actor| i64::from(actor.band)).collect();
                if bands.is_empty() { None } else { Some(bands.iter().sum::<i64>() * 1000 / bands.len() as i64) }
            };
            self.st.sides[side].home = match (mean(true), mean(false)) { (Some(ours), Some(theirs)) if ours < theirs => -1, (Some(ours), Some(theirs)) if ours > theirs => 1, _ => 0 };
        }
    }

    /// Whether `actor` would answer `trigger` set off by `against` right now: up, uncommitted
    /// and holding a reaction it can afford and reach with. For audits; rules use `fire`.
    pub fn would_react(&self, actor: ActorId, trigger: TriggerKind, against: ActorId) -> bool {
        let (Some(owner), Some(other)) = (self.index_of(actor), self.index_of(against)) else { return false; };
        self.can_react(owner) && self.st.actors[owner].abilities.iter().any(|known| {
            let def = &self.pack.abilities[known.ability.index()];
            def.reaction.is_some_and(|reaction| reaction.on == trigger && reaction.tag.is_none()) && self.unusable(owner, 0, known.ability).is_none()
                && self.distance(owner, other) <= self.reach(owner, known.ability, known.via)
        })
    }

    // ── recording ────────────────────────────────────────────────────────────────

    /// Records a semantic event. Ids advance under every recorder so causal links and
    /// the event limit are identical whether or not anything is kept.
    pub(crate) fn emit(&mut self, kind: EventKind, cause: Option<EventId>) -> EventId {
        let id = EventId(self.st.next_event);
        self.st.next_event += 1;
        if self.st.recorder != Recorder::Off { self.st.log.events.push(Event { id, tick: self.st.now, cause, kind }); }
        self.see_deed(kind, id, cause);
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
        self.st.queue.push(Reverse(Occ { tick, phase, source, seq, what }));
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
            let Some(Reverse(occ)) = self.st.queue.pop() else { self.finish_battle(true); break; };
            if occ.tick > self.st.limits.max_ticks || self.st.next_event >= self.st.limits.max_events { self.finish_battle(true); break; }
            debug_assert!(occ.tick >= self.st.now, "time never regresses");
            self.st.now = occ.tick;
            if occ.phase==OccPhase::Resolve {
                for actor in 0..self.st.actors.len() {for clock in 0..self.st.actors[actor].clocks.len() {
                    let state=&self.st.actors[actor].clocks[clock];
                    if state.phase==Phase::Startup&&state.action.is_some_and(|action|action.resolve_at==self.st.now&&!action.released&&action.via.is_none_or(|via|self.st.actors[actor].gear[usize::from(via)].usable)&&state.part.is_none_or(|part|crate::stats::effective(self.pack,&self.pack.bodies[self.st.actors[actor].body.index()],&self.st.actors[actor].parts,part.index())<crate::record::Condition::Crippled)&&action.part.is_none_or(|part|action.target.is_some_and(|target|self.part_reason(actor,usize::from(target),action.ability,part).is_none())))&&self.st.actors[actor].life==LifeState::Active {
                        self.st.actors[actor].clocks[clock].action.as_mut().expect("due action").released=true;
                    }
                }}
            }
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
        let mut spare = std::mem::take(&mut self.spare);
        self.build_view(usize::from(actor), clock, &mut view, &mut spare);
        self.spare = spare;
        let request = ChoiceRequest { actor: self.st.actors[usize::from(actor)].id, view: view.clone(), deadline_tick: self.st.now };
        self.scratch = view;
        Step::Need(request)
    }

    pub fn submit(&mut self, actor: ActorId, intent: ActionIntent) -> Result<(), Reject> {
        if self.st.over { return Err(Reject::BattleEnded); }
        let Some((pending, clock)) = self.st.pending else { return Err(Reject::NotYourTurn); };
        if self.st.actors[usize::from(pending)].id != actor { return Err(Reject::NotYourTurn); }
        let mut offered = Vec::new();
        self.legal(usize::from(pending), clock, &mut offered);
        let chosen = self.validate(usize::from(pending), clock, &intent, &offered)?;
        self.st.pending = None;
        self.begin(usize::from(pending), clock, &intent, chosen);
        Ok(())
    }

    /// Checks an intent against truth and resolves its primary target. An intent is legal
    /// exactly when it is one of the choices `offered` for this decision; when it is not,
    /// the reason says which rule stands in the way.
    fn validate(&self, actor: usize, clock: u8, intent: &ActionIntent, offered: &[LegalIntent]) -> Result<Option<usize>, Reject> {
        let illegal = |reason| Err(Reject::IllegalIntent(reason));
        let Some(def) = self.pack.abilities.get(intent.ability.index()) else {return illegal(LegalityReason::UnknownAbility);};
        if intent.stance.is_some_and(|stance|stance.index()>=self.pack.stances.len()) {return illegal(LegalityReason::BadStance);}
        if let TargetSpec::Zone(zone)=intent.targets {if def.target==TargetKind::Zone || !self.st.zones.iter().any(|state|state.def.id==zone) {return illegal(LegalityReason::BadZone);}}
        let target = match (&intent.targets, def.target) {
            (TargetSpec::SelfOnly, TargetKind::Own) | (TargetSpec::Zone(_), TargetKind::Zone) => Some(None),
            (TargetSpec::Part {actor:target,..}, TargetKind::Enemy | TargetKind::Ally)=>self.index_of(*target).map(Some),
            (TargetSpec::Actors(ids), TargetKind::Enemy | TargetKind::Ally) if ids.len()==1 => ids.first().and_then(|id| self.index_of(*id)).map(Some),
            _ => None,
        };
        let listed = target.is_some_and(|target| offered.contains(&LegalIntent { ability: intent.ability, target: target.map(|target| self.st.actors[target].id) }));
        if !listed {
            if !self.st.actors[actor].abilities.iter().any(|known| known.ability == intent.ability) { return illegal(LegalityReason::UnknownAbility); }
            if let Some(reason) = self.unusable(actor, clock, intent.ability) { return illegal(reason); }
            return match target { Some(Some(target)) if self.targetable(actor, intent.ability, target) => illegal(LegalityReason::Compelled), Some(None) => illegal(LegalityReason::Compelled), _ => illegal(LegalityReason::BadTarget) };
        }
        let target = target.expect("a listed intent has a resolved target");
        if let TargetSpec::Part {part,..}=intent.targets {
            let Some(target)=target else {return illegal(LegalityReason::BadAim);};
            if !def.aimable && def.restricted.is_none() {return illegal(LegalityReason::BadAim);}
            if let Some(reason)=self.part_reason(actor,target,intent.ability,part) {return illegal(reason);}
        }
        if let Some(aim) = intent.aim {
            let Some(target) = target else { return illegal(LegalityReason::BadAim); };
            let body = &self.pack.bodies[self.st.actors[target].body.index()];
            if matches!(intent.targets,TargetSpec::Part {part,..} if !body.parts[part.index()].tags.contains(&aim)) {return illegal(LegalityReason::BadAim);}
            if (!def.aimable && def.restricted.is_none()) || !self.eligible_parts(actor,target,intent.ability).iter().any(|part| body.parts[part.index()].tags.contains(&aim)) { return illegal(LegalityReason::BadAim); }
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
            let mut spare = std::mem::take(&mut self.spare);
            self.build_view(usize::from(actor), clock, &mut view, &mut spare);
            self.spare = spare;
            let id = self.st.actors[usize::from(actor)].id;
            let intent = deciders.decider(id).choose(&view);
            // The view's legal list is exactly what was offered, so it is not derived twice.
            let chosen = self.validate(usize::from(actor), clock, &intent, &view.legal);
            self.scratch = view;
            self.st.pending = None;
            match chosen {
                Ok(target) => self.begin(usize::from(actor), clock, &intent, target),
                Err(_) => {
                    // A decider that asks for something impossible loses the moment, visibly.
                    self.emit(EventKind::IntentRejected { actor: id, ability: intent.ability }, None);
                    let wait = ActionIntent { ability: self.pack.core.wait, targets: TargetSpec::SelfOnly, aim: None, stance: None };
                    self.begin(usize::from(actor), clock, &wait, None);
                }
            }
        }
    }

    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes=b"A2BS".to_vec();bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(self.fingerprint.get_or_init(||self.pack.fingerprint()));
        postcard::to_extend(&self.st,bytes).expect("battle state serializes")
    }
    pub fn try_restore(pack: &'p BattlePack, bytes: &[u8]) -> Result<Battle<'p>, String> {
        if bytes.get(..8)!=Some(&b"A2BS\x01\x00\x00\x00"[..]) {return Err("invalid or incompatible battle snapshot header".into());}
        let fingerprint=pack.fingerprint();
        if bytes.get(8..40)!=Some(fingerprint.as_slice()) {return Err("battle snapshot content mismatch".into());}
        let st:State=postcard::from_bytes(&bytes[40..]).map_err(|error|error.to_string())?;
        if st.actors.iter().any(|actor|actor.species.index()>=pack.species.len()||actor.body.index()>=pack.bodies.len()) {return Err("invalid snapshot actor definition".into());}
        crate::boundary::validate_state(pack,&st)?;
        Ok(Battle {fingerprint:std::cell::OnceCell::from(fingerprint),pack,st,scratch:CombatView::default(),spare:Vec::new(),targets:Vec::new(),reads:Vec::new(),read_of:None})
    }

    pub fn restore(pack: &'p BattlePack, bytes: &[u8]) -> Battle<'p> {
        Self::try_restore(pack,bytes).expect("a compatible battle snapshot")
    }

    // ── occurrences ──────────────────────────────────────────────────────────────

    fn ready(&mut self, actor: usize, clock: u8, generation: u32) {
        let fighter = &self.st.actors[actor];
        if fighter.clocks[usize::from(clock)].generation != generation || fighter.life != LifeState::Active { return; }
        // A clock anchored on a lost part never acts again.
        if fighter.clocks[usize::from(clock)].part.is_some_and(|part| crate::stats::effective(self.pack, &self.pack.bodies[fighter.body.index()], &fighter.parts, part.index()) >= Condition::Crippled) { return; }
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
        if self.st.now<self.st.actors[actor].frozen_until {return Some(self.st.actors[actor].frozen_until);}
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
        let slot = fighter.abilities.iter().position(|known| known.ability == intent.ability && known.clock.is_none_or(|only|only==clock) && known.via.is_none_or(|via|fighter.gear[usize::from(via)].usable)).expect("validated ability");
        let (via, item) = (fighter.abilities[slot].via, fighter.abilities[slot].item);
        fighter.abilities[slot].ready_at = now + def.cooldown;
        fighter.abilities[slot].uses = fighter.abilities[slot].uses.saturating_add(1);
        if let Some(item) = item { let held = fighter.items.iter_mut().find(|held| held.0 == item).expect("carried item"); held.2 += 1; }
        if let Some(stance) = intent.stance.or(def.stance) && fighter.stance != Some(stance) { fighter.stance = Some(stance); fighter.mods_dirty = true; }
        let mut paid = [(GaugeId(0), 0); MAX_COSTS];
        let mut debt = 0;
        for (slot, &(gauge, amount)) in paid.iter_mut().zip(&def.costs) {
            let state = &mut fighter.gauges[gauge.index()];
            let take = amount.min(state.cur.max(0));
            state.cur -= take;
            debt += amount - take;
            *slot = (gauge, take);
        }
        let id = fighter.id;
        let target_id = target.map(|target| self.st.actors[target].id);
        let event = self.emit(EventKind::ActionStarted { actor: id, ability: intent.ability, target: target_id, aim: intent.aim }, self.st.actors[actor].switching.map(|(_,_,_,_,cause)|cause));
        for &(gauge,take) in paid.iter().take(def.costs.len()) {
            if take>0 {let to=self.st.actors[actor].gauges[gauge.index()].cur;self.emit(EventKind::GaugeChanged {actor:id,gauge,from:to+take,to},Some(event));}
        }
        if self.on_ground(actor,crate::tempo::Ground::Soft)&&def.startup>self.pack.rules.opening_ticks&&let Some(stamina)=self.pack.core.stamina {self.change_gauge(actor,stamina,-self.pack.rules.tempo_soft_toll,event,true);}
        if let Some(item) = item { self.emit(EventKind::ItemUsed { actor: id, item }, Some(event)); }
        for &(gauge, _) in &def.costs { self.gauge_thresholds(actor, gauge, event); }
        if self.st.actors[actor].mods_dirty { self.refresh(actor); }
        let rate = self.rate(actor);
        let base = self.tuned_ticks(actor, intent.ability, Tuned::Startup, def.startup);
        self.st.tempo.prepared.retain(|source|!matches!(source.kind,crate::tempo::Preparation::Switch {until} if until<=now));
        let credit=self.st.tempo.prepared.iter().any(|source|source.actor==id&&source.clock==clock&&match source.kind {crate::tempo::Preparation::Opening=>true,crate::tempo::Preparation::Hunters=>def.intents.contains(&IntentKind::Damage),crate::tempo::Preparation::Switch {..}=>def.intents.contains(&IntentKind::Damage)});
        let startup=if credit {self.st.tempo.prepared.retain(|source|source.actor!=id||source.clock!=clock);0} else {scaled(base, rate)};
        if def.effects.iter().any(|effect|matches!(effect,Effect::Switch))&&let Some(partner)=target {self.st.actors[partner].incoming_switch=Some((id,now+startup));}
        self.note_tuned(actor, Some(intent.ability), Tuned::Startup, event);
        if self.tracing() { self.detail(event, Detail::Timing { base, rate: rate as i32, debt: 0, ticks: startup }); }
        let generation = self.st.actors[actor].clocks[usize::from(clock)].generation;
        let selected = match intent.targets {TargetSpec::Part {part,..}=>Some(part),_=>target.and_then(|target|def.restricted.and_then(|tag|self.eligible_parts(actor,target,intent.ability).into_iter().find(|part|{let part=&pack.bodies[self.st.actors[target].body.index()].parts[part.index()];part.tags.contains(&tag)&&intent.aim.is_none_or(|aim|part.tags.contains(&aim))})))};
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.phase = Phase::Startup;
        state.action = Some(Action { released:false,part: selected, ability: intent.ability, via, item, target: target.map(|target| target as u16), aim: intent.aim, started: now, resolve_at: now + startup, event, paid, costs: def.costs.len().min(MAX_COSTS) as u8, debt, counter });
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
        let Some(action) = fighter.clocks[usize::from(clock)].action else { return; };
        let def = &pack.abilities[action.ability.index()];
        let id = fighter.id;
        let invalid_source=action.via.is_some_and(|via|!fighter.gear[usize::from(via)].usable)||fighter.clocks[usize::from(clock)].part.is_some_and(|part|crate::stats::effective(pack,&pack.bodies[fighter.body.index()],&fighter.parts,part.index())>=Condition::Crippled);
        let invalid_target=action.part.is_some_and(|part|action.target.is_none_or(|target|self.part_reason(actor,usize::from(target),action.ability,part).is_some()));
        if !action.released&&(invalid_source||invalid_target) {self.cancel_source(actor,clock,action.event);return;}
        // Before the watching ends: who had timed this, and who had timed something else.
        // A timing read only as the blow arrives is no warning: it counts once it has been held a while.
        let (now, slack, lead) = (self.st.now, pack.rules.read_slack, pack.rules.read_lead);
        self.reads.clear();
        for (watcher, other) in self.st.actors.iter().enumerate() {
            let Some(intent) = other.intents.iter().find(|intent| intent.source == id && intent.clock == clock) else { continue; };
            if let Some(eta) = intent.eta && now.saturating_sub(intent.timed) >= lead { self.reads.push((watcher as u16, eta.abs_diff(now) <= slack)); }
        }
        self.forget_intents(id, clock);
        let event = self.emit(EventKind::ActionResolved { actor: id, ability: action.ability }, Some(action.event));
        self.read_of = Some(event);
        let quality = action.item.and_then(|item| self.st.actors[actor].qualities.iter().find(|held| held.0 == item)).map_or(1000, |held| held.1);
        // A practised hand does more with the same remedy, by the same measure.
        let quality = crate::num::pm(quality, (1000 + self.tuned(actor, Some(action.ability), Tuned::Care)).max(0));
        self.note_tuned(actor, Some(action.ability), Tuned::Care, event);
        let ctx = Ctx { actor, ability: Some(action.ability), via: action.via, aim: action.aim, part: action.part, contact: None, cause: event, depth: 0, counter: u64::from(action.counter)<<32, quality };
        let mut targets = std::mem::take(&mut self.targets);
        targets.clear();
        self.expand_targets(actor, action.ability, action.via, action.target.map(usize::from), &mut targets);
        // Words lock nobody together: only something done to an enemy within reach engages them.
        let spoken = def.intents.contains(&IntentKind::Speech);
        if def.target == TargetKind::Enemy && !spoken && let Some(&first) = targets.first() && self.distance(actor, first) == 0 { self.engage(actor, first, event); }
        if spoken {
            let target = targets.first().map(|&target| self.st.actors[target].id);
            self.emit(EventKind::SpeechAct { actor: id, ability: action.ability, target }, Some(event));
        }
        for &target in &targets {
            // Stable actor identity, not area ordinal: all 65,536 target IDs have separate streams.
            let ctx = Ctx { counter: (u64::from(action.counter)<<32)|(u64::from(self.st.actors[target].id.0)<<16), part:if action.target==Some(target as u16) {action.part} else {None}, ..ctx };
            self.apply_effects(&def.effects, ctx, target);
        }
        self.targets = targets;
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
        let Some(action) = self.st.actors[actor].clocks[usize::from(clock)].action else { return; };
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

    pub(crate) fn cancel_source(&mut self, actor: usize, clock: u8, cause: EventId) {
        let Some(action)=self.st.actors[actor].clocks[usize::from(clock)].action else {return;};
        let def=&self.pack.abilities[action.ability.index()];
        let id=self.st.actors[actor].id;
        let event=self.emit(EventKind::ActionInterrupted {actor:id,ability:action.ability,by:None,refund:def.interrupt.refund},Some(cause));
        if def.interrupt.refund {for &(gauge,amount) in action.paid.iter().take(usize::from(action.costs)) {self.change_gauge(actor,gauge,amount,event,true);}
            let fighter=&mut self.st.actors[actor];if let Some(item)=action.item&&let Some(held)=fighter.items.iter_mut().find(|held|held.0==item) {held.2=held.2.saturating_sub(1);}
            if let Some(known)=fighter.abilities.iter_mut().find(|known|known.ability==action.ability&&known.via==action.via&&known.item==action.item&&known.clock.is_none_or(|source|source==clock)) {known.uses=known.uses.saturating_sub(1);known.ready_at=self.st.now;}
        }
        self.forget_intents(id,clock);
        self.reset_clock(actor,clock,self.st.now+self.pack.rules.recovery_floor.max(1));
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
            let action = *action;
            let mut refunded=Vec::new();
            if def.interrupt.refund {
                let fighter = &mut self.st.actors[actor];
                for &(gauge, amount) in &action.paid[..usize::from(action.costs)] { let state = &mut fighter.gauges[gauge.index()];let from=state.cur;state.cur = (state.cur + amount).min(state.max);if from!=state.cur {refunded.push((gauge,from,state.cur));} }
                if let Some(item) = action.item { let held = fighter.items.iter_mut().find(|held| held.0 == item).expect("carried item"); held.2 -= 1; }
                let known = fighter.abilities.iter_mut().find(|known| known.ability == action.ability&&known.via==action.via&&known.item==action.item&&known.clock.is_none_or(|source|usize::from(source)==clock)).expect("known ability");
                known.uses -= 1;
                known.ready_at = self.st.now;
            }
            let id = self.st.actors[actor].id;
            let by_id = by.map(|by| self.st.actors[by].id);
            let interrupted=self.emit(EventKind::ActionInterrupted { actor: id, ability: action.ability, by: by_id, refund: def.interrupt.refund }, Some(cause));
            for (gauge,from,to) in refunded {self.emit(EventKind::GaugeChanged {actor:id,gauge,from,to},Some(interrupted));}
            self.forget_intents(id, clock as u8);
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
            let mut bleed = 0;
            let mut credited=None;let mut bleeding_cause=cause;let mut most=0;
            let parts=self.st.actors[actor].parts.clone();
            for wound in self.st.actors[actor].wounds.iter_mut().filter(|wound| !wound.treated && parts[wound.part.index()].condition!=Condition::Gone && parts[wound.part.index()].prosthetic.is_none()) {
                let def = &pack.wounds[wound.wound.index()];
                // Shallow wounds close by themselves; deep ones run until someone closes them.
                if !crate::stats::bleeding_controlled(pack,wound) && def.bleed > 0 && (def.clots == 0 || wound.bled < def.clots) { bleed += def.bleed;if def.bleed>most {most=def.bleed;credited=wound.by;bleeding_cause=wound.cause.unwrap_or(cause);} wound.bled = wound.bled.saturating_add(1); }
            }
            // A part cut off bleeds from its stump, far faster than any wound, until it is bound.
            let stump_bleed=pack.bodies[self.st.actors[actor].body.index()].stump_bleed;
            for part in crate::stats::open_stumps(pack,&self.st.actors[actor]) {bleed+=stump_bleed;if stump_bleed>most {most=stump_bleed;credited=self.st.actors[actor].parts[part].by;bleeding_cause=self.st.actors[actor].parts[part].cause.unwrap_or(cause);}}
            if bleed > 0 {if most>0 {self.st.actors[actor].last_attacker=credited;}self.change_gauge(actor,blood,-bleed,bleeding_cause,false);self.settle(bleeding_cause); }
        }
        if self.st.actors[actor].life == LifeState::Active {
            for slot in 0..self.st.actors[actor].drifting.len() {
                let gauge = self.st.actors[actor].drifting[slot];
                let def = &pack.gauges[gauge.index()];
                let state = self.st.actors[actor].gauges[gauge.index()];
                // A body that holds more of a gauge also gets it back in proportion: the share that returns each moment is the same for a boar and a lord.
                let step = crate::num::pm(def.regen + def.regen_stat.map_or(0, |stat| self.st.actors[actor].stats[stat.index()]), pack.species[self.st.actors[actor].species.index()].gauge_scale(gauge));
                let rest = crate::num::pm(state.max, def.rest);
                // A gauge drifts toward its resting share and never past it.
                let delta = if state.cur < rest { step.abs().min(rest - state.cur) } else { -(step.abs().min(state.cur - rest)) };
                if delta != 0 { self.change_gauge(actor, gauge, delta, cause, false); }
            }
            self.tempo_upkeep(actor,cause);
            self.status_upkeep(actor);
            self.zone_upkeep(actor, cause);
        } else if !self.st.actors[actor].stable {
            let fighter = &mut self.st.actors[actor];
            fighter.downed_for = fighter.downed_for.saturating_add(1);
        }
        for index in 0..self.st.script.len() {
            let (step, done) = &self.st.script[index];
            if *done || self.st.actors[actor].life!=LifeState::Active || self.st.actors[actor].gauges[pack.core.vitality.index()].cur<=0 { continue; }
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
                    let ctx = Ctx { actor, ability: None, via: None, aim: None, part: None, contact: None, cause: event, depth: 0, counter: self.bump(actor), quality: 1000 };
                    self.apply_effect(&effect, ctx, actor);
                }
            }
            ScriptAction::Doctrine(id, doctrine) => { if let Some(actor) = self.index_of(id) && self.st.actors[actor].life==LifeState::Active && self.st.actors[actor].gauges[self.pack.core.vitality.index()].cur>0 {self.record_phase(actor,doctrine,event);self.see_phase(actor,doctrine,event);self.st.actors[actor].doctrine=doctrine;} }
        }
        self.settle(event);
    }

    /// Advances a combatant's draw counter and returns a key for one more keyed stream.
    pub(crate) fn bump(&mut self, actor: usize) -> u64 {
        let fighter = &mut self.st.actors[actor];
        fighter.counter += 1;
        u64::from(fighter.counter)<<32
    }

    // ── ending ───────────────────────────────────────────────────────────────────

    fn side_active(&self, side: usize) -> bool { self.st.actors.iter().any(|actor| usize::from(actor.side) == side && actor.life == LifeState::Active) }

    /// Ends the battle once at most one side can still act, or an objective is met.
    pub(crate) fn check_end(&mut self) {
        if self.st.queue.iter().any(|occurrence|occurrence.0.tick==self.st.now&&occurrence.0.phase==OccPhase::Resolve) {return;}
        // Most occurrences change nobody's standing; the ending is only weighed when one did.
        if self.st.over || !(self.st.recount || self.st.timed_objectives) { return; }
        self.st.recount = false;
        let sides = self.st.sides.len();
        assert!(sides <= 64, "a battle has at most 64 sides");
        let mut winner = None;
        for side in 0..sides {
            let met = match self.st.sides[side].objective {
                Objective::Kill | Objective::Incapacitate | Objective::Rout | Objective::Capture | Objective::Stall | Objective::Seize(_) | Objective::Protect(_) => continue,
                Objective::Survive(ticks) => self.st.now >= ticks && self.side_active(side),
                Objective::BreakPart(actor, part) => self.index_of(actor).is_some_and(|actor| self.st.actors[actor].parts[part.index()].condition == Condition::Gone),
                Objective::FirstBlood => self.st.actors.iter().any(|actor|usize::from(actor.side)!=side&&actor.gauges[self.pack.core.vitality.index()].cur<actor.vitality_start),
                Objective::Half => self.st.actors.iter().any(|actor|usize::from(actor.side)!=side&&i64::from(actor.gauges[self.pack.core.vitality.index()].cur)*2<=i64::from(actor.gauges[self.pack.core.vitality.index()].max)),
                Objective::Escape => self.st.actors.iter().filter(|actor| usize::from(actor.side) == side).all(|actor| actor.life != LifeState::Active)
                    && self.st.actors.iter().any(|actor| usize::from(actor.side) == side && actor.life == LifeState::Fled),
            };
            if met && winner.is_none() { winner = Some(side); }
        }
        // Which sides can still act: a bit per side, so the common case allocates nothing.
        let mut standing = 0u64;
        for actor in &self.st.actors { if actor.life == LifeState::Active { standing |= 1 << actor.side; } }
        // A protected combatant's death ends the fight for their protectors.
        let failed = (0..sides).find(|&side| matches!(self.st.sides[side].objective, Objective::Protect(actor) if self.index_of(actor).is_none_or(|actor| self.st.actors[actor].life == LifeState::Dead)));
        if winner.is_none() && standing.count_ones() > 1 && failed.is_none() { return; }
        if let Some(side) = winner { let id = self.st.sides[side].id; self.emit(EventKind::ObjectiveMet { side: id }, None); }
        let first = standing.trailing_zeros() as usize;
        let winner = winner.or(match (standing.count_ones(), failed) {
            (1, None) => Some(first),
            (2, Some(lost)) => Some(if first == lost { (standing & !(1 << first)).trailing_zeros() as usize } else { first }),
            _ => None,
        });
        self.conclude(winner);
    }

    fn conclude(&mut self, winner: Option<usize>) {
        let pack = self.pack;
        // Whoever holds the field decides what happens to those who can no longer fight.
        if let Some(side) = winner {
            let merciful = matches!(self.st.sides[side].objective, Objective::Capture | Objective::Incapacitate | Objective::Rout | Objective::Escape | Objective::FirstBlood | Objective::Half)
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
                        if let Some(status) = pack.core.stabilized { self.apply_status(actor, crate::statuses::Applying { held: true, ..crate::statuses::Applying::new(status, Some(by)) }, event); }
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
        self.nerve_aftermath();
        self.tempo_aftermath();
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
        let effort_by_side: Vec<i64> = (0..self.st.sides.len()).map(|side| self.st.actors.iter().filter(|actor| usize::from(actor.side) == side).map(|actor| i64::from(actor.dealt) + i64::from(actor.mended)).sum()).collect();
        for actor in &self.st.actors {
            let mut injuries: Vec<Injury> = actor.wounds.iter().map(|wound| {
                let def = &pack.wounds[wound.wound.index()];
                Injury {condition:if actor.parts[wound.part.index()].prosthetic.is_some() {Condition::Gone} else {actor.parts[wound.part.index()].condition},damage:actor.parts[wound.part.index()].damage,detached:actor.parts[wound.part.index()].detached,care:wound.care, part: wound.part, wound: Some(wound.wound), severity: wound.severity, permanent: def.permanent, treated: wound.treated, prosthetic: None }
            }).collect();
            let body = &pack.bodies[actor.body.index()];
            for (part, state) in actor.parts.iter().enumerate() {
                // Only the topmost lost part is an injury; what hung below it went with it. A made
                // part is still the loss it replaced, for as long as it stayed on.
                let parent = body.parts[part].parent.map(|parent| &actor.parts[parent.index()]);
                let topmost = !parent.is_some_and(|parent| parent.condition == Condition::Gone || parent.prosthetic.is_some());
                let worn = state.prosthetic.filter(|_| state.condition != Condition::Gone);
                if topmost && (state.condition == Condition::Gone || worn.is_some()) { injuries.push(Injury {condition:state.condition,damage:state.damage,detached:state.detached,care:0, part: PartId(part as u8), wound: None, severity: 3, permanent: true, treated: state.bound, prosthetic: worn }); }
            }
            for (part,state) in actor.parts.iter().enumerate() {
                if state.condition!=Condition::Gone&&(state.condition!=Condition::Sound||state.damage>0)&&!injuries.iter().any(|injury|injury.part.index()==part) {injuries.push(Injury {part:PartId(part as u8),condition:state.condition,damage:state.damage,detached:false,care:0,wound:None,severity:1,permanent:false,treated:true,prosthetic:None});}
            }
            injuries.sort();
            let vitality = actor.gauges[pack.core.vitality.index()].cur;
            carryover.push(Carryover {
                equipment:actor.gear.iter().filter(|gear|!gear.lost&&!pack.equipment[gear.def.index()].natural).map(|gear|Equipped {visor_open:gear.visor_open,part:gear.part,slot:if matches!(pack.equipment[gear.def.index()].kind,EquipKind::Weapon(_)) {gear.part.and_then(|part|body.parts[part.index()].slots.first().copied()).unwrap_or(gear.slot)} else {gear.slot},equipment:gear.def,integrity:gear.integrity,quality:gear.quality,provenance:gear.provenance}).collect(),
                nerve_armed:actor.nerve.as_ref().map_or(0,|nerve|nerve.armed), nerve_reprieve_ticks:actor.nerve_reprieve_until.saturating_sub(self.st.now),
                actor: actor.id, vitality, vitality_max: actor.gauges[pack.core.vitality.index()].max, vitality_start: actor.vitality_start, blood: pack.core.blood.map_or(0, |blood| actor.gauges[blood.index()].cur),
                gauges: pack.gauges.iter().enumerate().filter(|(gauge, def)| def.persistent && actor.gauges[*gauge].present).map(|(gauge, _)| (GaugeId(gauge as u8), actor.gauges[gauge].cur)).collect(),
                injuries,
                integrity: actor.gear.iter().filter(|gear| !pack.equipment[gear.def.index()].natural).map(|gear| (gear.slot, gear.integrity)).collect(),
                dropped: actor.gear.iter().filter(|gear| gear.lost && !pack.equipment[gear.def.index()].natural).map(|gear| gear.slot).collect(),
                broken: actor.parts.iter().enumerate().filter(|(_, state)| state.condition >= Condition::Crippled).map(|(part, _)| PartId(part as u8)).collect(),
                consumed: actor.items.iter().filter(|item| item.2 > 0).map(|item| (item.0, item.2)).collect(),
                proficiency: actor.family_uses.iter().map(|&(family, uses)| (family, i32::from(uses))).collect(),
                alive: actor.life != LifeState::Dead, status: actor.life,
                statuses: actor.statuses.iter().filter(|status| pack.statuses[status.status.index()].lasting).map(|status| status.status).collect(),
                kills: actor.kills,
            });
            let total = dealt_by_side[usize::from(actor.side)];
            let effort = effort_by_side[usize::from(actor.side)];
            contribution.push(Contribution {
                actor: actor.id,
                damage_share: if total > 0 { u16::try_from(i64::from(actor.dealt) * 1000 / total).expect("share fits") } else { 0 },
                effort_share: if effort > 0 { u16::try_from((i64::from(actor.dealt) + i64::from(actor.mended)) * 1000 / effort).expect("share fits") } else { 0 },
                assists: actor.assists, rescues: actor.rescues, last_hit: actor.last_hit, mended: actor.mended, tended: actor.tended,
            });
            for fact in actor.facts.iter().filter(|fact| fact.provenance == Provenance::Observed && fact.last_confirmed > 0) { learned.push((actor.id, *fact)); }
        }
        let digest = postcard::to_allocvec(&(&results, self.st.now, &carryover, &self.st.social, &self.st.nerve_tests, &self.st.stress, &contribution, &learned, &self.st.tempo, &self.st.deaths, &self.st.phases, &self.st.impacts,self.st.stalled, self.st.next_event)).expect("outcome serializes");
        let log = std::mem::take(&mut self.st.log);
        let trace = std::mem::take(&mut self.st.trace);
        let recorder = self.st.recorder;
        Outcome {impacts:self.st.impacts.clone(),deaths:self.st.deaths.clone(),phases:self.st.phases.clone(),
            nerve_tests:self.st.nerve_tests.clone(), stress:self.st.stress.clone(), tempo:self.st.tempo.clone(), results, duration: self.st.now, carryover, social: self.st.social.clone(), contribution, learned,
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
            if known.clock.is_some_and(|only|only!=clock)||known.via.is_some_and(|via|!fighter.gear[usize::from(via)].usable) {continue;}

            let def = &pack.abilities[known.ability.index()];
            // Reactions fire on their trigger, never on their owner's clock.
            if def.reaction.is_some() || self.unusable(actor, clock, known.ability).is_some() { continue; }
            match def.target {
                TargetKind::Own | TargetKind::Zone => out.push(LegalIntent { ability: known.ability, target: None }),
                TargetKind::Enemy | TargetKind::Ally => {
                    for target in 0..self.st.actors.len() {

                        if self.targetable_via(actor, known.ability, known.via, target) { out.push(LegalIntent { ability: known.ability, target: Some(self.st.actors[target].id) }); }
                    }
                }
            }
        }
        out.sort();out.dedup();
        if fighter.nerve_running&&let Some(flee)=pack.core.flee&&out.iter().any(|intent|intent.ability==flee) {out.retain(|intent|intent.ability==flee);}
        if self.st.now<fighter.nerve_berserk_until {
            let closest=out.iter().filter(|intent|pack.abilities[intent.ability.index()].intents.contains(&IntentKind::Damage)).filter_map(|intent|intent.target.and_then(|target|self.index_of(target).map(|index|(self.distance(actor,index),target)))).min();
            if let Some((_,target))=closest {out.retain(|intent|intent.target==Some(target)&&pack.abilities[intent.ability.index()].intents.contains(&IntentKind::Damage));}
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
