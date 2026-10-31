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

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct UpcomingChoice {pub clock:u8,pub generation:u32,pub ready_tick:u32,pub view:CombatView}

struct Admission {observations:bool,error:Option<String>}

/// A scheduler may stop between occurrences without changing combat phase order.
/// A yield retains the next occurrence and does not advance the battle clock.
pub enum BoundedStep {
    Need(ChoiceRequest),
    Done(Box<Outcome>),
    Yield {processed:u32,next_tick:Option<u32>},
}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum BoundaryEvent {CarriedStatus {actor:ActorId,status:StatusId,stacks:u8},RejectedIntent {actor:ActorId,ability:AbilityId},MedicalDeath {actor:ActorId},PartDestroyed {actor:ActorId,part:PartId},Ground {state:u8,present:bool},Attribute {actor:ActorId,attribute:AttributeId,value:i32},FeltStress {actor:ActorId,delta:i32}}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct BoundaryReceipt {pub tick:u32,pub event_watermark:u32,pub occurrence_watermark:u32,pub event:BoundaryEvent}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleSnapshots {
    pack: std::sync::Arc<BattlePack>,
    fingerprint: [u8; 32],
}

#[derive(Debug)]
pub struct BattleSnapshotRead {
    over: bool,
    due_tick: u32,
    consumed: Vec<Vec<(crate::ItemRef,u16)>>,
}

impl BattleSnapshotRead {
    pub fn is_over(&self)->bool {self.over}
    pub fn due_tick(&self)->u32 {self.due_tick}
    pub fn consumed(&self,actor:ActorId)->Result<&[(crate::ItemRef,u16)],String> {
        self.consumed.get(actor.index()).map(Vec::as_slice).ok_or_else(||"snapshot actor is unknown".into())
    }
    pub fn resident_state_bytes(&self)->u64 {
        u64::try_from(std::mem::size_of::<Self>()+self.consumed.capacity()*std::mem::size_of::<Vec<(crate::ItemRef,u16)>>()+self.consumed.iter().map(|items|items.capacity()*std::mem::size_of::<(crate::ItemRef,u16)>()).sum::<usize>()).expect("snapshot projection bytes fit")
    }
}

impl BattleSnapshots {
    pub fn new(pack: std::sync::Arc<BattlePack>) -> Self {
        let fingerprint = pack.fingerprint();
        Self { pack, fingerprint }
    }

    pub fn uses(&self, pack: &std::sync::Arc<BattlePack>) -> bool {
        std::sync::Arc::ptr_eq(&self.pack, pack)
    }

    pub fn try_restore(&self, bytes: &[u8]) -> Result<Battle<'_>, String> {
        Battle::restore_identified(&self.pack, self.fingerprint, bytes)
    }
    pub fn read(&self,bytes:&[u8])->Result<BattleSnapshotRead,String> {
        let engine=self.try_restore(bytes)?;
        Ok(BattleSnapshotRead {over:engine.is_over(),due_tick:engine.next_tick().unwrap_or(engine.now()),consumed:engine.st.actors.iter().map(|actor|actor.items.iter().filter(|item|item.2>0).map(|item|(item.0,item.2)).collect()).collect()})
    }
}

pub struct Battle<'p> {
    admission:Option<Admission>,
    pub(crate) visual_audience:Option<(ObservationAudienceId,Option<u16>)>,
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
    pub source_part:Option<PartId>,
    pub offense:Option<FrozenOffense>,
    pub owner:Option<u32>,    pub actor: usize,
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
        Self::build(pack,setup,recorder)
    }

    pub fn new(pack: &'p BattlePack, setup: &Setup, recorder: Recorder) -> Battle<'p> {
        Self::build(pack,setup,recorder).expect("battle initialization must fit its event limit")
    }

    fn build(pack: &'p BattlePack, setup:&Setup,recorder:Recorder)->Result<Battle<'p>,String> {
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
        let st = State {origins:Vec::new(),work:Vec::new(),active_work:Vec::new(),impacts:Vec::new(),deaths:Vec::new(),phases:Vec::new(),
            tempo: crate::tempo::Tempo {escape:true,..crate::tempo::Tempo::default()}, seed: setup.seed, now: 0, limits: setup.limits, bands: setup.arena.bands.max(1),
            zones: setup.arena.zones.iter().map(|zone| ZoneState { def: zone.clone(), states: zone.states.clone() }).collect(),
            sides, actors: Vec::with_capacity(combatants.len()), queue: BinaryHeap::new(), seq: 0, next_event: 0, next_uid: 0,
            pending: None, over: false, stalled: false, recount: true,
            timed_objectives: setup.sides.iter().any(|side| matches!(side.objective, Objective::Survive(_) | Objective::BreakPart(..) | Objective::Escape | Objective::Protect(_) | Objective::FirstBlood | Objective::Half)),
            script: setup.script.iter().map(|step| (step.clone(), false)).collect(),
            social: Vec::new(), nerve_tests: Vec::new(), stress: Vec::new(), recorder, log: Log::default(), trace: Trace::default(), root: EventId(0),
        };
        let mut battle = Battle {admission:Some(Admission {observations:false,error:None}),visual_audience:None, fingerprint:std::cell::OnceCell::new(),pack, st, scratch: CombatView::default(), spare: Vec::new(), targets: Vec::new(), reads: Vec::new(), read_of: None };
        battle.st.root = battle.emit(EventKind::BattleStarted, None);
        battle.admission_result()?;
        for combatant in combatants {battle.enter(combatant);battle.admission_result()?;}
        battle.rebind_origins();
        if let Some(opening) = &setup.opening { battle.open(opening); }
        battle.orient();
        for index in 0..battle.st.script.len() {
            if let ScriptWhen::At(tick) = battle.st.script[index].0.when {
                battle.schedule(tick, OccPhase::Script, 0, What::Script(index as u16));
            }
        }
        battle.refresh_company();
        battle.admission.as_mut().expect("active admission").observations=true;
        for actor in 0..battle.st.actors.len() {battle.observe_anatomy(actor);battle.admission_result()?;}
        for actor in 0..battle.st.actors.len() {if battle.st.actors[actor].life!=LifeState::Dead&&pack.species[battle.st.actors[actor].species.index()].decisive&&battle.st.actors[actor].vitality_start>0 {battle.record_phase(actor,battle.st.actors[actor].doctrine,battle.st.root);}}
        for actor in 0..battle.st.actors.len() {battle.update_cornered(actor,battle.st.root);}
        battle.dreadful_opening();
        battle.settle(battle.st.root);
        battle.check_end();
        battle.admission_result()?;battle.admission=None;
        Ok(battle)
    }

    fn admission_result(&mut self)->Result<(),String> {self.admission.as_mut().and_then(|admission|admission.error.take()).map_or(Ok(()),Err)}
    pub(crate) fn observing_admission(&self)->bool {self.admission.as_ref().is_none_or(|admission|admission.observations&&admission.error.is_none())}
    pub(crate) fn admission_event(&mut self)->bool {
        if let Some(admission)=&mut self.admission {
            if admission.error.is_some() {return false;}
            if self.st.next_event>=self.st.limits.max_events {admission.error=Some(format!("battle initialization exceeds event limit {}",self.st.limits.max_events));return false;}
        }
        true
    }


    /// Adds a combatant to the fight and puts it on the timeline.
    pub(crate) fn enter(&mut self, setup: &CombatantSetup) -> usize {
        for &(id,source) in &setup.origins {match self.st.origins.binary_search_by_key(&id,|(id,_)|*id) {Ok(at)=>assert_eq!(self.st.origins[at].1,source,"damage origin mappings must agree"),Err(at)=>self.st.origins.insert(at,(id,source))}}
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
        let mut next_injury=setup.next_injury.max(setup.injuries.iter().map(|injury|injury.id.0.checked_add(1).expect("injury identity fits")).max().unwrap_or(0));
        let mut parts = vec![PartState::default(); body.parts.len()];
        let mut wounds = Vec::new();
        for injury in &setup.injuries {
            assert!(injury.part.index()<parts.len(),"carried injury names an existing part");
            parts[injury.part.index()].condition=parts[injury.part.index()].condition.max(injury.condition);
            parts[injury.part.index()].damage=parts[injury.part.index()].damage.max(injury.damage);
            parts[injury.part.index()].detached=injury.detached;
            if injury.wound.is_none() {parts[injury.part.index()].injury=Some(injury.id);parts[injury.part.index()].origin=injury.origin;parts[injury.part.index()].origin_event=injury.origin_event;parts[injury.part.index()].by=None;}
            match (injury.wound, injury.prosthetic) {
                (None, None) if injury.permanent => { parts[injury.part.index()].condition = Condition::Gone; parts[injury.part.index()].bound = injury.treated; }
                (None,None)=>{},
                (None, Some(prosthetic)) => {
                    let fits = pack.prosthetics[prosthetic.index()].part_tags.iter().all(|tag| body.parts[injury.part.index()].tags.contains(tag));
                    assert!(fits, "prosthetic `{}` does not fit the {}", pack.prosthetics[prosthetic.index()].name, body.parts[injury.part.index()].name);
                    parts[injury.part.index()].prosthetic = Some(prosthetic);parts[injury.part.index()].condition=Condition::Sound;parts[injury.part.index()].damage=0;parts[injury.part.index()].detached=false;parts[injury.part.index()].bound=true;
                }
                (Some(wound), _) => {if pack.wounds[wound.index()].cripples {parts[injury.part.index()].condition=parts[injury.part.index()].condition.max(Condition::Crippled);}if pack.wounds[wound.index()].destroys {parts[injury.part.index()].condition=Condition::Gone;}wounds.push(WoundState {id:injury.id,origin:injury.origin,origin_event:injury.origin_event,cause:None,care:injury.care,by:None,part:injury.part,wound,severity:injury.severity,treated:injury.treated,bled:injury.bled});},
            }
        }
        // A missing part takes everything below it, and a made part stands for everything below it.
        for _ in 0..parts.len() { for part in 0..parts.len() {
            let Some(parent) = body.parts[part].parent else { continue; };
            if parts[parent.index()].condition == Condition::Gone { parts[part].condition = Condition::Gone; }
            if parts[part].prosthetic.is_none() { parts[part].prosthetic = parts[parent.index()].prosthetic; }
        }
        }
        for part in 0..parts.len() {
            let retired=body.parts[part].parent.is_some_and(|parent|parts[parent.index()].condition==Condition::Gone||parts[parent.index()].prosthetic.is_some());
            if !retired&&(parts[part].condition!=Condition::Sound||parts[part].damage>0)&&parts[part].injury.is_none() {parts[part].injury=Some(InjuryInstanceId(next_injury));next_injury=next_injury.checked_add(1).expect("injury identity fits");}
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
        let bound=|via:Option<u8>| {let mut part=via.and_then(|index|gear[usize::from(index)].part);while let Some(current)=part {let def=&body.parts[current.index()];if let Some(source)=def.source {return Some(source);}part=def.parent;}None};
        let mut grant = |ability: AbilityId, via: Option<u8>, item: Option<ItemRef>| {
            abilities.push(Known { generation:SourceGeneration(0), ability, via, item, clock: bound(via), ready_at: 0, uses: 0 });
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
            match node.requires_family {
                None=>{for &ability in &node.abilities {grant(ability,None,None);}},
                Some(family)=>{for (piece,gear) in gear.iter().enumerate().filter(|(_,gear)|matches!(&pack.equipment[gear.def.index()].kind,EquipKind::Weapon(weapon) if weapon.family==family)) {let _=gear;for &ability in &node.abilities {grant(ability,Some(piece as u8),None);}}},
            }
        }
        for &(item, _) in &setup.consumables { if let Some(ability) = pack.items[item.index()].ability { grant(ability, None, Some(item)); } }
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
        abilities.sort_by_key(|known|known.slot_key(pack,&gear));
        abilities.dedup_by_key(|known|(known.ability,known.via,known.item));
        // Each of 256 gear slots grants at most the u16 ability domain; unbound
        // techniques and consumable identities each add at most one u16 domain.
        assert!(abilities.len()<=258*65536,"ability instance count exceeds its identity domains");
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
        self.st.actors.push(Fighter {anatomy_ready:false,next_injury,damage_origin:setup.damage_origin,last_origin:None,
            order_scope:setup.order_scope,orders:setup.orders.clone(),
            company:setup.company, bonds: setup.bonds.clone(), nerve: setup.nerve.clone(), nerve_reprieve_until: u64::from(self.st.now)+setup.nerve.as_ref().map_or(0,|nerve|nerve.reprieve_remaining), nerve_counter:0, incoming_switch:None, frozen_until:0, nerve_running:false, nerve_berserk_until:0, switching:None, covering:false,
            id: setup.id, side, species: setup.species, body: setup.body, bulk: species.bulk.max(1), life: LifeState::Active, leader: setup.leader,
            attributes, stats: vec![0; pack.stats.len()], dirty: true, mods_dirty: true, hands: 0, covered: 0, vital_lost: false, capacities: vec![0; pack.capacities.len()],
            parts, anatomy:None, wounds, drifting: (0..pack.gauges.len()).filter(|&gauge| gauges[gauge].present && (pack.gauges[gauge].regen != 0 || pack.gauges[gauge].regen_stat.is_some())).map(|gauge| GaugeId(gauge as u8)).collect(),
            gauges, statuses: Vec::new(), gear, abilities,
            items: setup.consumables.iter().map(|&(item, count)| (item, count, 0)).collect(), qualities: setup.qualities.clone(), clocks,
            band: setup.placement.band.min(self.st.bands - 1), slot: setup.placement.slot, engaged: Vec::new(), stance: None,
            doctrine: setup.doctrine,
            secondary_doctrine: setup.secondary_doctrine.or(species.secondary_doctrine),
            retreat_below: if setup.retreat_below > 0 { setup.retreat_below } else { doctrine.retreat_below },
            potion_below: if setup.potion_below > 0 { setup.potion_below } else { doctrine.potion_below },
            nodes: setup.build.nodes.clone(), proficiency: setup.build.proficiency.clone(), family_uses: Vec::new(),
            facts: Vec::new(), fact_capacity: crate::knowledge::CAPACITY, intents: Vec::new(), patterns: Vec::new(),
            moments: [0; crate::expr::MOMENTS], counter: 0, dealt: 0, mended: 0, kills: 0, assists: 0, rescues: 0, tended: 0, last_hit: false,
            morale: MoraleState::Steady, downed_for: 0, stable: false, immune_until: 0, part_immunity:Vec::new(), protecting: None, last_attacker: None,
            attackers: Vec::new(), threat: Vec::new(), reactions_this_tick: (0, 0), joined: self.st.now, vitality_start: 0,
        });
        self.st.actors[index].vital_lost = pack.core.tag_vital.is_some_and(|vital| body.parts.iter().zip(&self.st.actors[index].parts).any(|(def, state)| state.condition == Condition::Gone && def.tags.contains(&vital)));
        for fact in &setup.knowledge { crate::knowledge::remember(pack, &mut self.st.actors[index], *fact); }
        // What a combatant brought with them is part of the record of the fight they brought it to.
        if setup.stabilized_ticks>0 {
            let status=pack.core.stabilized.expect("stabilization requires its authored status");
            self.st.actors[index].stable=true;
            self.apply_status(index,crate::statuses::Applying {ticks:setup.stabilized_ticks,carried:true,..crate::statuses::Applying::new(status,None)},self.st.root);
        }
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
        for gauge in 0..pack.gauges.len() { self.gauge_thresholds(index, GaugeId(gauge as u8), self.st.root); }
        // What a combatant walks in with is on them before anything is timed, so it bears on
        // their first decision as on every later one.
        for &(status, stacks) in &setup.start_statuses {
            if Some(status)==pack.core.stabilized&&setup.stabilized_ticks>0 {continue;}
            self.apply_status(index, crate::statuses::Applying { stacks: stacks.max(1), carried: true, ..crate::statuses::Applying::new(status, Some(index)) }, self.st.root);
        }
        if pack.core.inspired_resolve.is_some_and(|status|setup.start_statuses.iter().any(|(held,_)|*held==status))&&let Some(morale)=pack.core.morale {
            let gauge=self.st.actors[index].gauges[morale.index()];
            let floor=i32::try_from(a2_base::fixed::ceil_div(i64::from(gauge.max)*i64::from(pack.rules.tempo_heartened_share),1000)).expect("inspired morale fits");
            self.change_gauge(index,morale,(floor-gauge.cur).max(0),self.st.root,true);
            self.nerve_rung(index,self.st.root);
        }
        if let Some(life)=setup.initial_life {self.st.actors[index].life=life;}
        if setup.initial_life==Some(LifeState::Downed)&&let Some(status)=pack.core.downed&&self.st.actors[index].statuses.iter().all(|held|held.status!=status) {
            self.apply_status(index,crate::statuses::Applying {held:true,carried:true,..crate::statuses::Applying::new(status,None)},self.st.root);
        }
        self.st.actors[index].anatomy_ready=true;
        self.refresh(index);
        self.st.actors[index].vitality_start = self.st.actors[index].gauges[pack.core.vitality.index()].cur;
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
        self.can_react(owner) && self.st.actors[owner].abilities.iter().enumerate().any(|(slot,known)| {
            let def = &self.pack.abilities[known.ability.index()];
            self.can_react_source(owner,known.clock.unwrap_or(0))&&def.reaction.is_some_and(|reaction| reaction.on == trigger && reaction.tag.is_none()) && self.unusable(owner, known.clock.unwrap_or(0), AbilityInstanceId(slot as u32)).is_none()
                && self.distance(owner, other) <= self.reach(owner, known.ability, known.via)
        })
    }

    // ── recording ────────────────────────────────────────────────────────────────

    /// Records a semantic event. Ids advance under every recorder so causal links and
    /// the event limit are identical whether or not anything is kept.
    pub(crate) fn emit(&mut self, kind: EventKind, cause: Option<EventId>) -> EventId {
        if !self.admission_event() {return self.st.root;}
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

    fn source_rate(&self,actor:usize,part:Option<PartId>)->u32 {u32::try_from(self.source_stat(actor,part,Some(self.pack.core.rate)).max(1)).expect("source rate is positive")}

    pub fn now(&self) -> u32 { self.st.now }
    pub fn is_over(&self) -> bool { self.st.over }
    pub fn log(&self) -> &Log { &self.st.log }
    pub fn state(&self) -> &State { &self.st }
    pub fn pack(&self) -> &'p BattlePack { self.pack }
    pub(crate) fn index_of(&self, id: ActorId) -> Option<usize> { self.st.actors.binary_search_by_key(&id, |actor| actor.id).ok() }

    /// Runs occurrences until a choice is needed or the battle is over.
    fn pump(&mut self) {
        self.pump_through(u32::MAX,u32::MAX);
    }

    fn pump_through(&mut self,horizon:u32,budget:u32)->u32 {
        let mut processed=0;
        while !self.st.over && self.st.pending.is_none() {
            if processed==budget {break;}
            if self.st.queue.peek().is_some_and(|Reverse(occ)|occ.tick>horizon) {break;}
            let Some(Reverse(occ)) = self.st.queue.pop() else { self.finish_battle(true); break; };
            processed+=1;
            if occ.tick > self.st.limits.max_ticks || self.st.next_event >= self.st.limits.max_events { self.finish_battle(true); break; }
            debug_assert!(occ.tick >= self.st.now, "time never regresses");
            self.st.now = occ.tick;
            if occ.phase==OccPhase::Resolve {
                for actor in 0..self.st.actors.len() {for clock in 0..self.st.actors[actor].clocks.len() {
                    let state=&self.st.actors[actor].clocks[clock];
                    if state.phase==Phase::Startup&&state.action.is_some_and(|action|action.resolve_at==self.st.now&&!action.released&&self.action_grips_valid(actor,&action)&&action.target.is_none_or(|target|matches!(self.st.actors[usize::from(target)].life,LifeState::Active|LifeState::Downed))&&action.via.is_none_or(|via|self.st.actors[actor].gear[usize::from(via)].usable)&&state.part.is_none_or(|part|crate::stats::effective(self.pack,&self.pack.bodies[self.st.actors[actor].body.index()],&self.st.actors[actor].parts,part.index())<crate::record::Condition::Crippled)&&action.part.is_none_or(|part|action.target.is_some_and(|target|self.part_reason_via(actor,usize::from(target),action.ability,action.via,part).is_none())))&&self.st.actors[actor].life==LifeState::Active {
                        let action=state.action.expect("due action");
                        let offense=(!matches!(self.pack.abilities[action.ability.index()].delivery,crate::pack::Delivery::Sustained {..})).then(||self.freeze_offense(actor,&action));
                        let action=self.st.actors[actor].clocks[clock].action.as_mut().expect("due action");action.released=true;action.offense=offense;
                    }
                }}
            }
            match occ.what {
                What::Script(step) => self.run_script(usize::from(step)),
                What::Expire { actor, uid } => self.expire(usize::from(actor), uid),
                What::Upkeep { actor } => self.upkeep(usize::from(actor)),
                What::Cue { actor, clock, generation, index } => self.cue(usize::from(actor), clock, generation, usize::from(index)),
                What::Work(index)=>self.resolve_work(index),
                What::Resolve { actor, clock, generation } => self.resolve_action(usize::from(actor), clock, generation),
                What::Finish { actor, clock, generation } => {
                    if self.st.actors[usize::from(actor)].clocks[usize::from(clock)].generation == generation { self.recover(usize::from(actor), clock); }
                }
                What::Ready { actor, clock, generation } => self.ready(usize::from(actor), clock, generation),
            }
            self.cancel_invalid_work();
            self.check_end();
        }
        processed
    }

    /// Runs only occurrences at or before `horizon`, at most `budget` of them.
    /// Decisions retain the engine's original phase and same-tick ordering.
    pub fn advance_through(&mut self,horizon:u32,budget:u32)->BoundedStep {
        let processed=self.pump_through(horizon,budget);
        if self.st.over {return BoundedStep::Done(Box::new(self.outcome()));}
        if self.st.pending.is_some() {return match self.advance() {Step::Need(request)=>BoundedStep::Need(request),Step::Done(_)=>unreachable!("pending battle is not over")};}
        BoundedStep::Yield {processed,next_tick:self.next_tick()}
    }

    /// Pending decisions are due at the current tick; otherwise the next occurrence
    /// remains in the same total order used by unbounded execution.
    pub fn next_tick(&self)->Option<u32> {
        if self.st.over {None} else if self.st.pending.is_some() {Some(self.st.now)} else {self.st.queue.peek().map(|Reverse(occ)|occ.tick)}
    }

    /// While combat runs, occurrences leave the queue only through pumping.
    /// This position distinguishes silent work which emits no battle event.
    pub fn occurrence_watermark(&self)->u32 {
        assert!(!self.st.over,"terminal queue clearing has no running occurrence watermark");
        self.st.seq.checked_sub(u32::try_from(self.st.queue.len()).expect("combat queue length fits its sequence domain")).expect("combat queue exceeds its issued occurrence sequence")
    }

    /// A world-owned condition changes only after earlier combat work has run.
    /// Zero stacks expires it through the ordinary status triggers.
    pub fn apply_boundary(&mut self,tick:u32,event:BoundaryEvent)->Result<(),String> {
        if self.st.over||tick<self.st.now||self.next_tick().is_some_and(|next|next<tick) {return Err("encounter boundary is outside the current combat frontier".into());}
        if let BoundaryEvent::RejectedIntent {actor,ability}=event {
            if self.index_of(actor).is_none()||ability.index()>=self.pack.abilities.len() {return Err("unknown rejected encounter intent".into());}
            self.st.now=tick;self.emit(EventKind::IntentRejected {actor,ability},None);return Ok(());
        }
        if let BoundaryEvent::MedicalDeath {actor}=event {
            let actor=self.index_of(actor).ok_or("unknown encounter actor")?;
            self.st.now=tick;self.st.actors[actor].last_attacker=None;self.st.actors[actor].last_origin=None;
            self.die(actor,self.st.root);self.check_end();return Ok(());
        }
        if let BoundaryEvent::PartDestroyed {actor,part}=event {
            let actor=self.index_of(actor).ok_or("unknown encounter actor")?;
            if part.index()>=self.st.actors[actor].parts.len() {return Err("unknown encounter body part".into());}
            self.st.now=tick;self.set_condition(actor,part.index(),Condition::Gone,None,self.st.root,0);self.settle(self.st.root);self.check_end();return Ok(());
        }
        if let BoundaryEvent::Ground {state,present}=event {
            if usize::from(state)>=self.pack.zone_tags.len() {return Err("unknown encounter ground state".into());}
            self.st.now=tick;for band in 0..self.st.bands {self.set_zone_state(band,state,present,self.st.root);}return Ok(());
        }
        if let BoundaryEvent::Attribute {actor,attribute,value}=event {
            let actor=self.index_of(actor).ok_or("unknown encounter actor")?;
            if attribute.index()>=self.pack.attributes.len() {return Err("unknown encounter attribute".into());}
            self.st.now=tick;self.st.actors[actor].attributes[attribute.index()]=value;self.st.actors[actor].dirty=true;
            self.refresh(actor);self.settle(self.st.root);self.check_end();return Ok(());
        }
        if let BoundaryEvent::FeltStress {actor,delta}=event {
            let actor=self.index_of(actor).ok_or("unknown encounter actor")?;
            let gauge=self.pack.core.stress.ok_or("encounter has no stress gauge")?;
            self.st.now=tick;
            if delta>0&&u64::from(tick)<self.st.actors[actor].nerve_reprieve_until {return Ok(());}
            // This amount has already passed the world's personal strain calculation.
            // Apply it once, while combat still owns crossing tests and their effects.
            let state=&mut self.st.actors[actor].gauges[gauge.index()];
            if !state.present {return Err("encounter actor has no stress gauge".into());}
            let from=state.cur;let to=i32::try_from((i64::from(from)+i64::from(delta)).clamp(0,i64::from(state.max))).expect("bounded stress");state.cur=to;
            if from!=to {
                let changed=self.emit(EventKind::GaugeChanged {actor:self.st.actors[actor].id,gauge,from,to},Some(self.st.root));
                self.st.stress.push(crate::setup::StressChange {actor:self.st.actors[actor].id,delta:to-from,cause:changed,tick});
                self.nerve_crossing(actor,from,to,changed);self.gauge_thresholds(actor,gauge,changed);
            }
            self.settle(self.st.root);self.check_end();return Ok(());
        }
        let BoundaryEvent::CarriedStatus {actor,status,stacks}=event else {unreachable!("rejected intent handled above")};
        let actor=self.index_of(actor).ok_or("unknown encounter actor")?;
        if status.index()>=self.pack.statuses.len() {return Err("unknown encounter status".into());}
        self.st.now=tick;
        while let Some(index)=self.st.actors[actor].statuses.iter().position(|known|known.status==status&&known.scope==crate::state::ControlScope::Body) {
            self.remove_status(actor,index,self.st.root);
        }
        if stacks>0 {self.apply_status(actor,crate::statuses::Applying {status,scope:crate::state::ControlScope::Body,owner:None,ticks:0,stacks,by:None,held:true,carried:true},self.st.root);}
        self.settle(self.st.root);self.check_end();
        Ok(())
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

    pub fn upcoming_choice(&self,actor:ActorId)->Option<UpcomingChoice> {
        if self.st.over {return None;}
        let index=self.index_of(actor)?;let fighter=&self.st.actors[index];
        if fighter.life!=LifeState::Active {return None;}
        let (ready_tick,clock)=if let Some((_,clock))=self.st.pending.filter(|(pending,_)|usize::from(*pending)==index) {
            (self.st.now,clock)
        } else {
            self.st.queue.iter().filter_map(|Reverse(occurrence)|match occurrence.what {
                What::Ready {actor,clock,generation} if usize::from(actor)==index&&fighter.clocks[usize::from(clock)].generation==generation=>Some((occurrence.tick,clock)),
                _=>None,
            }).min()?
        };
        let state=&fighter.clocks[usize::from(clock)];
        if state.part.is_some_and(|part|crate::stats::effective(self.pack,&self.pack.bodies[fighter.body.index()],&fighter.parts,part.index())>=Condition::Crippled) {return None;}
        let mut view=CombatView::default();self.build_view(index,clock,&mut view,&mut Vec::new());
        Some(UpcomingChoice {clock,generation:state.generation,ready_tick,view})
    }

    pub fn submit(&mut self, actor: ActorId, intent: ActionIntent) -> Result<(), Reject> {
        if self.st.over { return Err(Reject::BattleEnded); }
        let Some((pending, clock)) = self.st.pending else { return Err(Reject::NotYourTurn); };
        if self.st.actors[usize::from(pending)].id != actor { return Err(Reject::NotYourTurn); }
        let mut view=CombatView::default();let mut spare=Vec::new();self.build_view(usize::from(pending),clock,&mut view,&mut spare);
        let chosen = self.validate(usize::from(pending), clock, &intent, &view.legal)?;
        self.st.pending = None;
        self.begin(usize::from(pending), clock, &intent, chosen);
        Ok(())
    }

    /// Checks an intent against the offered subjective choices and resolves its primary target. An intent is legal
    /// exactly when it is one of the choices `offered` for this decision; when it is not,
    /// the reason says which rule stands in the way.
    fn validate(&self, actor: usize, clock: u8, intent: &ActionIntent, offered: &crate::perception::LegalChoices) -> Result<Option<usize>, Reject> {
        let illegal = |reason| Err(Reject::IllegalIntent(reason));
        let Some(known)=self.st.actors[actor].abilities.get(intent.instance.index()) else {return illegal(LegalityReason::UnknownInstance);};
        if known.generation!=intent.generation {return illegal(LegalityReason::StaleSource);}
        if known.ability!=intent.ability {return illegal(LegalityReason::UnknownAbility);}
        let Some(def) = self.pack.abilities.get(intent.ability.index()) else {return illegal(LegalityReason::UnknownAbility);};
        if intent.stance.is_some_and(|stance|stance.index()>=self.pack.stances.len()) {return illegal(LegalityReason::BadStance);}
        if let TargetSpec::Zone(zone)=intent.targets {if def.target==TargetKind::Zone || !self.st.zones.iter().any(|state|state.def.id==zone) {return illegal(LegalityReason::BadZone);}}
        let target = match (&intent.targets, def.target) {
            (TargetSpec::SelfOnly, TargetKind::Own) | (TargetSpec::Zone(_), TargetKind::Zone) => Some(None),
            (TargetSpec::Part {actor:target,..}, TargetKind::Enemy | TargetKind::Ally)=>self.index_of(*target).map(Some),
            (TargetSpec::Actors(ids), TargetKind::Enemy | TargetKind::Ally) if ids.len()==1 => ids.first().and_then(|id| self.index_of(*id)).map(Some),
            _ => None,
        };
        let listed=target.is_some_and(|target|offered.selected(intent.instance,intent.generation,intent.ability,target.map(|target|self.st.actors[target].id)).is_some());
        if !listed {
            if !self.st.actors[actor].abilities.iter().any(|known| known.ability == intent.ability) { return illegal(LegalityReason::UnknownAbility); }
            if let Some(reason) = self.unusable(actor, clock, intent.instance) { return illegal(reason); }
            return match target {Some(None)=>illegal(LegalityReason::Compelled),_=>illegal(LegalityReason::BadTarget)};
        }
        let target = target.expect("a listed intent has a resolved target");
        if let TargetSpec::Part {part,..}=intent.targets {
            let Some(target)=target else {return illegal(LegalityReason::BadAim);};
            if !def.aimable && def.restricted.is_none() {return illegal(LegalityReason::BadAim);}
            let mut seen=crate::perception::Perceived::default();self.perceive(actor,target,&mut seen);
            if let Some(reason)=self.sensed_part_reason(actor,intent.instance,&seen,part) {return illegal(reason);}
        }
        if let Some(aim) = intent.aim {
            let Some(target) = target else { return illegal(LegalityReason::BadAim); };
            let body = &self.pack.bodies[self.st.actors[target].body.index()];
            if matches!(intent.targets,TargetSpec::Part {part,..} if !body.parts[part.index()].tags.contains(&aim)) {return illegal(LegalityReason::BadAim);}
            if (!def.aimable && def.restricted.is_none()) || !{let mut seen=crate::perception::Perceived::default();self.perceive(actor,target,&mut seen);body.parts.iter().enumerate().any(|(part,def)|def.tags.contains(&aim)&&self.sensed_part_reason(actor,intent.instance,&seen,PartId(part as u8)).is_none())} { return illegal(LegalityReason::BadAim); }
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
                    let wait_instance=self.st.actors[usize::from(actor)].abilities.iter().position(|known|known.ability==self.pack.core.wait&&known.via.is_none()&&known.item.is_none()&&known.clock.is_none()).expect("mandatory unbound wait grant");
                    let wait = ActionIntent { instance:AbilityInstanceId(wait_instance as u32),generation:self.st.actors[usize::from(actor)].abilities[wait_instance].generation,ability: self.pack.core.wait, targets: TargetSpec::SelfOnly, aim: None, stance: None };
                    self.begin(usize::from(actor), clock, &wait, None);
                }
            }
        }
    }

    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes=b"A2BS".to_vec();bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(self.fingerprint.get_or_init(||self.pack.fingerprint()));
        postcard::to_extend(&self.st,bytes).expect("battle state serializes")
    }
    pub fn try_restore(pack: &'p BattlePack, bytes: &[u8]) -> Result<Battle<'p>, String> {
        Self::restore_identified(pack,pack.fingerprint(),bytes)
    }

    fn restore_identified(pack: &'p BattlePack,fingerprint:[u8;32],bytes:&[u8])->Result<Battle<'p>,String> {
        if bytes.get(..8)!=Some(&b"A2BS\x02\x00\x00\x00"[..]) {return Err("invalid or incompatible battle snapshot header".into());}
        if bytes.get(8..40)!=Some(fingerprint.as_slice()) {return Err("battle snapshot content mismatch".into());}
        let st:State=postcard::from_bytes(&bytes[40..]).map_err(|error|error.to_string())?;
        if st.actors.iter().any(|actor|actor.species.index()>=pack.species.len()||actor.body.index()>=pack.bodies.len()) {return Err("invalid snapshot actor definition".into());}
        crate::boundary::validate_state(pack,&st)?;
        Ok(Battle {admission:None,visual_audience:None,fingerprint:std::cell::OnceCell::from(fingerprint),pack,st,scratch:CombatView::default(),spare:Vec::new(),targets:Vec::new(),reads:Vec::new(),read_of:None})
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
        if let Some(until) = self.blocked_until(actor,clock) {
            self.st.actors[actor].clocks[usize::from(clock)].ready_at = until;
            self.schedule(until, OccPhase::Ready, self.source(actor, clock), What::Ready { actor: actor as u16, clock, generation });
            return;
        }
        self.observe_visible_defeats(actor);
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.phase = Phase::Idle;
        state.action = None;
        self.st.pending = Some((actor as u16, clock));
    }

    /// The tick a combatant under a no-action status may act again, if it is under one.
    pub(crate) fn blocked_until(&self, actor: usize,clock:u8) -> Option<u32> {
        if self.st.now<self.st.actors[actor].frozen_until {return Some(self.st.actors[actor].frozen_until);}
        self.st.actors[actor].statuses.iter().filter(|status| self.pack.statuses[status.status.index()].no_act&&self.scope_applies(actor,status.scope,self.st.actors[actor].clocks[usize::from(clock)].part))
            .map(|status| if status.until == 0 { self.st.now + self.pack.rules.upkeep_ticks } else { status.until }).max().filter(|until| *until > self.st.now)
    }

    pub(crate) fn action_source(&self,_actor:usize,clock:u8,action:&Action)->crate::record::ActionSource {
        crate::record::ActionSource {instance:action.instance,generation:action.generation,clock,part:action.source_part,hands:action.hands}
    }

    /// Commits a validated intent: pays for it, telegraphs it and schedules its resolution.
    fn begin(&mut self, actor: usize, clock: u8, intent: &ActionIntent, target: Option<usize>) {
        let pack = self.pack;
        let def = &pack.abilities[intent.ability.index()];
        let now = self.st.now;
        let grips=self.allocate_grips(actor,clock,&self.st.actors[actor].abilities[intent.instance.index()],def.hands).expect("validated grip allocation");
        let fighter = &mut self.st.actors[actor];
        fighter.counter += 1;
        let counter = fighter.counter;
        let slot = intent.instance.index();
        let (via, item) = (fighter.abilities[slot].via, fighter.abilities[slot].item);
        fighter.abilities[slot].ready_at = now + def.cooldown;
        fighter.abilities[slot].uses = fighter.abilities[slot].uses.saturating_add(1);
        if let Some(item) = item { let held = fighter.items.iter_mut().find(|held| held.0 == item).expect("carried item"); held.2 += 1; }
        for &(item, amount) in &def.ammo { let held = fighter.items.iter_mut().find(|held| held.0 == item).expect("carried ammo"); held.2 = held.2.saturating_add(amount.max(0) as u16); }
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
        let event = self.emit(EventKind::ActionStarted { source:crate::record::ActionSource {instance:intent.instance,generation:intent.generation,clock,part:via.and_then(|via|self.st.actors[actor].gear[usize::from(via)].part).or(self.st.actors[actor].clocks[usize::from(clock)].part),hands:grips.count_ones() as u8},actor: id, ability: intent.ability, target: target_id, aim: intent.aim }, self.st.actors[actor].switching.map(|(_,_,_,_,cause)|cause));
        for &(gauge,take) in paid.iter().take(def.costs.len()) {
            if take>0 {let to=self.st.actors[actor].gauges[gauge.index()].cur;self.emit(EventKind::GaugeChanged {actor:id,gauge,from:to+take,to},Some(event));}
        }
        if self.on_ground(actor,crate::tempo::Ground::Soft)&&def.startup>self.pack.rules.opening_ticks&&let Some(stamina)=self.pack.core.stamina {self.change_gauge(actor,stamina,-self.pack.rules.tempo_soft_toll,event,true);}
        if let Some(item) = item { self.emit(EventKind::ItemUsed { actor: id, item }, Some(event)); }
        for &(item, _) in &def.ammo { self.emit(EventKind::ItemUsed { actor: id, item }, Some(event)); }
        for &(gauge, _) in &def.costs { self.gauge_thresholds(actor, gauge, event); }
        if self.st.actors[actor].mods_dirty { self.refresh(actor); }
        let source_part=via.and_then(|via|self.st.actors[actor].gear[usize::from(via)].part).or(self.st.actors[actor].clocks[usize::from(clock)].part);
        let rate = self.source_rate(actor,source_part);
        let base = self.tuned_ticks_source(actor,intent.ability,via,Tuned::Startup,def.startup);
        self.st.tempo.prepared.retain(|source|!matches!(source.kind,crate::tempo::Preparation::Switch {until} if until<=now));
        let credit=self.st.tempo.prepared.iter().any(|source|source.actor==id&&source.clock==clock&&match source.kind {crate::tempo::Preparation::Opening=>true,crate::tempo::Preparation::Hunters=>def.intents.contains(&IntentKind::Damage),crate::tempo::Preparation::Switch {..}=>def.intents.contains(&IntentKind::Damage)});
        let startup=if credit {self.st.tempo.prepared.retain(|source|source.actor!=id||source.clock!=clock);0} else {scaled(base, rate)};
        if def.effects.iter().any(|effect|matches!(effect,Effect::Switch))&&let Some(partner)=target {self.st.actors[partner].incoming_switch=Some((id,now+startup));}
        self.note_tuned_source(actor, Some(intent.ability),via, Tuned::Startup, event);
        if self.tracing() { self.detail(event, Detail::Timing { base, rate: rate as i32, debt: 0, ticks: startup }); }
        let generation = self.st.actors[actor].clocks[usize::from(clock)].generation;
        let selected = match intent.targets {TargetSpec::Part {part,..}=>Some(part),_=>target.and_then(|target|def.restricted.and_then(|tag|self.eligible_parts(actor,target,intent.instance).into_iter().find(|part|{let part=&pack.bodies[self.st.actors[target].body.index()].parts[part.index()];part.tags.contains(&tag)&&intent.aim.is_none_or(|aim|part.tags.contains(&aim))})))};
        let hands=grips.count_ones() as u8;
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.phase = Phase::Startup;
        state.action = Some(Action { offense:None,instance:intent.instance,generation:intent.generation,hands,grips,source_part,released:false,part: selected, ability: intent.ability, via, item, target: target.map(|target| target as u16), aim: intent.aim, started: now, resolve_at: now + startup, event, paid, costs: def.costs.len().min(MAX_COSTS) as u8, debt, counter });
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
        let invalid_source=!self.action_grips_valid(actor,&action)||action.via.is_some_and(|via|!fighter.gear[usize::from(via)].usable)||fighter.clocks[usize::from(clock)].part.is_some_and(|part|crate::stats::effective(pack,&pack.bodies[fighter.body.index()],&fighter.parts,part.index())>=Condition::Crippled);
        let invalid_target=action.target.is_some_and(|target|!matches!(self.st.actors[usize::from(target)].life,LifeState::Active|LifeState::Downed))||action.part.is_some_and(|part|action.target.is_none_or(|target|self.part_reason_via(actor,usize::from(target),action.ability,action.via,part).is_some()));
        if !action.released&&(invalid_source||invalid_target) {self.cancel_action(actor,clock,action.event,if invalid_source {crate::record::InterruptionReason::SourceLost} else {crate::record::InterruptionReason::TargetLost});return;}
        let Some(active_until)=self.st.now.checked_add(def.active) else {self.finish_battle(true);return;};
        match def.delivery {
            crate::pack::Delivery::Contact=>self.deliver_action(actor,clock,action,None),
            crate::pack::Delivery::Projectile {travel_ticks}=>{
                assert!(travel_ticks>0,"projectile travel is positive");
                let distance = action.target.map(|target| self.st.actors[actor].band.abs_diff(self.st.actors[usize::from(target)].band) as u32).unwrap_or(0);
                let travel = travel_ticks + distance.saturating_mul(pack.rules.missile_travel_per_band);
                let travel = travel.max(1);
                let Some(impact_at)=self.st.now.checked_add(travel) else {self.finish_battle(true);return;};
                let index=u32::try_from(self.st.work.len()).expect("released work is bounded by the event limit");
                self.st.active_work.push(index);
                self.st.work.push(Some(ReleasedWork {actor:actor as u16,clock,action,until:impact_at,source_generation:generation}));
                self.emit(EventKind::ActionLaunched {actor:id,ability:action.ability,source:self.action_source(actor,clock,&action),impact_at},Some(action.event));
                self.forget_intents(id,clock);
                self.schedule(impact_at,OccPhase::Resolve,self.source(actor,clock),What::Work(index));
            },
            crate::pack::Delivery::Sustained {interval_ticks}=>{
                assert!(interval_ticks>0&&def.active>0,"sustained delivery has positive duration and interval");
                let index=u32::try_from(self.st.work.len()).expect("released work is bounded by the event limit");
                self.st.active_work.push(index);
                self.st.work.push(Some(ReleasedWork {actor:actor as u16,clock,action,until:active_until,source_generation:generation}));
                self.deliver_action(actor,clock,action,Some(index));
                if self.st.over {return;}
                self.schedule(self.st.now+interval_ticks.min(def.active),OccPhase::Resolve,self.source(actor,clock),What::Work(index));
            }
        }
        // The actor may have fallen to a reaction or a simultaneous blow while resolving.
        if self.st.over||self.st.actors[actor].clocks[usize::from(clock)].generation != generation { return; }
        if def.active > 0 {
            self.st.actors[actor].clocks[usize::from(clock)].phase = Phase::Active;
            self.schedule(active_until, OccPhase::Finish, self.source(actor, clock), What::Finish { actor: actor as u16, clock, generation });
        } else {
            self.recover(actor, clock);
        }
    }

    fn deliver_action(&mut self,actor:usize,clock:u8,action:Action,owner:Option<u32>) {
        let pack=self.pack;let def=&pack.abilities[action.ability.index()];let id=self.st.actors[actor].id;
        // Before the watching ends: who had timed this, and who had timed something else.
        // A timing read only as the blow arrives is no warning: it counts once it has been held a while.
        let (now, slack, lead) = (self.st.now, pack.rules.read_slack, pack.rules.read_lead);
        self.reads.clear();
        for (watcher, other) in self.st.actors.iter().enumerate() {
            let Some(intent) = other.intents.iter().find(|intent| intent.observed.source == id && intent.clock == clock) else { continue; };
            if let Some(eta) = intent.observed.eta && now.saturating_sub(intent.observed.timed) >= lead { self.reads.push((watcher as u16, eta.abs_diff(now) <= slack)); }
        }
        self.forget_intents(id, clock);
        let event = self.emit(EventKind::ActionResolved {source:self.action_source(actor,clock,&action), actor: id, ability: action.ability }, Some(action.event));
        self.read_of = Some(event);
        let quality = action.item.and_then(|item| self.st.actors[actor].qualities.iter().find(|held| held.0 == item)).map_or(1000, |held| held.1);
        // A practised hand does more with the same remedy, by the same measure.
        let quality=action.offense.map_or_else(||crate::num::pm(quality,(1000+self.tuned_source(actor,Some(action.ability),action.via,Tuned::Care)).max(0)),|offense|offense.quality);
        self.note_tuned_source(actor, Some(action.ability),action.via, Tuned::Care, event);
        let ctx = Ctx {source_part:action.source_part,offense:action.offense,owner, actor, ability: Some(action.ability), via: action.via, aim: action.aim, part: action.part, contact: None, cause: event, depth: 0, counter: u64::from(action.counter)<<32, quality };
        let mut targets = std::mem::take(&mut self.targets);
        targets.clear();
        if let Some(offense)=action.offense {self.expand_targets_at(actor,action.ability,action.target.map(usize::from),offense.band,offense.reach,&mut targets);} else {self.expand_targets(actor,action.ability,action.via,action.target.map(usize::from),&mut targets);}
        targets.retain(|target|crate::expr::holds(&def.target_requires,&crate::stats::TruthLens {battle:self,who:*target,actor}));
        // Words lock nobody together: only something done to an enemy within reach engages them.
        let spoken = def.intents.contains(&IntentKind::Speech);
        if def.target == TargetKind::Enemy && !spoken && let Some(&first) = targets.first() && self.distance(actor, first) == 0 { self.engage(actor, first, event); }
        if spoken {
            let target = targets.first().map(|&target| self.st.actors[target].id);
            self.emit(EventKind::SpeechAct { actor: id, ability: action.ability, target }, Some(event));
        }
        for &target in &targets {
            if self.st.over {break;}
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
    }

    fn freeze_offense(&self,actor:usize,action:&Action)->FrozenOffense {
        let fighter=&self.st.actors[actor];
        FrozenOffense {gear:action.via.map(|via|fighter.gear[usize::from(via)]),worth:action.via.map_or(1000,|via|self.gear_worth(actor,usize::from(via))),power:self.pack.core.power.map_or(1000,|stat|self.source_stat(actor,action.source_part,Some(stat))),accuracy:self.source_stat(actor,action.source_part,self.pack.core.accuracy),tuned_power:self.tuned_source(actor,Some(action.ability),action.via,Tuned::Power),tuned_accuracy:self.tuned_source(actor,Some(action.ability),action.via,Tuned::Accuracy),damage_scale:self.pack.species[fighter.species.index()].damage_scale,quality:crate::num::pm(action.item.and_then(|item|fighter.qualities.iter().find(|held|held.0==item)).map_or(1000,|held|held.1),(1000+self.tuned_source(actor,Some(action.ability),action.via,Tuned::Care)).max(0)),reach:self.reach(actor,action.ability,action.via),height:self.pack.bodies[fighter.body.index()].parts.iter().map(|part|part.height).max().unwrap_or(0),band:fighter.band}
    }

    fn action_grips_valid(&self,actor:usize,action:&Action)->bool {
        let fighter=&self.st.actors[actor];let body=&self.pack.bodies[fighter.body.index()];
        (0..body.parts.len()).all(|part|action.grips&(1u64<<part)==0||crate::stats::effective(self.pack,body,&fighter.parts,part)<Condition::Crippled&&self.pack.core.grip.is_some_and(|grip|crate::stats::local_capacity(self.pack,fighter,part,grip)>0))
    }

    fn work_source_valid(&self,work:&ReleasedWork)->bool {
        let fighter=&self.st.actors[usize::from(work.actor)];
        let def=&self.pack.abilities[work.action.ability.index()];let source=work.action.source_part;let actor=usize::from(work.actor);
        let controlled=fighter.statuses.iter().any(|status|(self.scope_applies(actor,status.scope,source)||self.scope_applies(actor,status.scope,fighter.clocks[usize::from(work.clock)].part))&&{let held=&self.pack.statuses[status.status.index()];held.no_act||held.seals.iter().any(|tag|def.tags.contains(tag))||held.no_move&&def.intents.contains(&IntentKind::Mobility)});
        !controlled&&fighter.life==LifeState::Active&&self.action_grips_valid(usize::from(work.actor),&work.action)&&fighter.clocks[usize::from(work.clock)].generation==work.source_generation&&fighter.abilities.get(work.action.instance.index()).is_some_and(|known|known.generation==work.action.generation)&&work.action.via.is_none_or(|via|fighter.gear[usize::from(via)].usable&&fighter.gear[usize::from(via)].part.or(fighter.clocks[usize::from(work.clock)].part)==work.action.source_part)&&work.action.source_part.is_none_or(|part|crate::stats::effective(self.pack,&self.pack.bodies[fighter.body.index()],&fighter.parts,part.index())<Condition::Crippled)&&self.blocked_until(usize::from(work.actor),work.clock).is_none()
    }

    fn retire_work(&mut self,index:u32) {
        if self.st.work[index as usize].take().is_none() {return;}
        if let Ok(at)=self.st.active_work.binary_search(&index) {self.st.active_work.remove(at);}
        for actor in 0..self.st.actors.len() {
            while let Some(status)=self.st.actors[actor].statuses.iter().position(|status|status.owner==Some(index)) {self.remove_status(actor,status,self.st.root);}
        }
        self.st.recount=true;
    }

    fn resolve_work(&mut self,index:u32) {
        let Some(work)=self.st.work.get(index as usize).and_then(Clone::clone) else {return;};
        match self.pack.abilities[work.action.ability.index()].delivery {
            crate::pack::Delivery::Projectile {..}=>{self.deliver_action(usize::from(work.actor),work.clock,work.action,None);self.retire_work(index);},
            crate::pack::Delivery::Sustained {interval_ticks}=>{
                if self.st.now>=work.until||!self.work_source_valid(&work) {self.retire_work(index);return;}
                let mut action=work.action;self.st.actors[usize::from(work.actor)].counter+=1;action.counter=self.st.actors[usize::from(work.actor)].counter;
                self.deliver_action(usize::from(work.actor),work.clock,action,Some(index));
                if self.st.over {return;}
                self.schedule(self.st.now+interval_ticks.min(work.until-self.st.now),OccPhase::Resolve,self.source(usize::from(work.actor),work.clock),What::Work(index));
            },
            crate::pack::Delivery::Contact=>unreachable!("contact does not own released work"),
        }
    }

    fn cancel_invalid_work(&mut self) {
        let invalid:Vec<_>=self.st.active_work.iter().copied().filter(|index|self.st.work[*index as usize].as_ref().is_some_and(|work|matches!(self.pack.abilities[work.action.ability.index()].delivery,crate::pack::Delivery::Sustained {..})&&!self.work_source_valid(work))).collect();
        for index in invalid {self.retire_work(index);}
    }

    /// Enters recovery: the punish window before the next decision.
    fn recover(&mut self, actor: usize, clock: u8) {
        let pack = self.pack;
        let Some(action) = self.st.actors[actor].clocks[usize::from(clock)].action else { return; };
        let def = &pack.abilities[action.ability.index()];
        let rate = self.source_rate(actor,action.source_part);
        // Stamina that could not be paid is paid in time.
        let debt = u32::try_from(crate::num::pm(action.debt, pack.rules.debt_ticks).max(0)).expect("debt fits");
        let ticks = scaled(def.recovery + debt, rate).max(pack.rules.recovery_floor.max(1));
        if self.tracing() { self.detail(action.event, Detail::Timing { base: def.recovery, rate: rate as i32, debt, ticks }); }
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.phase = Phase::Recovery;
        state.ready_at = self.st.now + ticks + state.reaction_delay;
        state.reaction_delay=0;
        let (at, generation) = (state.ready_at, state.generation);
        self.schedule(at, OccPhase::Ready, self.source(actor, clock), What::Ready { actor: actor as u16, clock, generation });
    }

    pub(crate) fn cancel_source(&mut self,actor:usize,clock:u8,cause:EventId) {self.cancel_action(actor,clock,cause,crate::record::InterruptionReason::SourceLost)}

    fn cancel_action(&mut self, actor: usize, clock: u8, cause: EventId,reason:crate::record::InterruptionReason) {
        let Some(action)=self.st.actors[actor].clocks[usize::from(clock)].action else {return;};
        let def=&self.pack.abilities[action.ability.index()];
        let id=self.st.actors[actor].id;
        let event=self.emit(EventKind::ActionInterrupted {reason,started:action.event,source:self.action_source(actor,clock,&action),actor:id,ability:action.ability,by:None,refund:def.interrupt.refund},Some(cause));
        if def.interrupt.refund {for &(gauge,amount) in action.paid.iter().take(usize::from(action.costs)) {self.change_gauge(actor,gauge,amount,event,true);}
            let fighter=&mut self.st.actors[actor];if let Some(item)=action.item&&let Some(held)=fighter.items.iter_mut().find(|held|held.0==item) {held.2=held.2.saturating_sub(1);}
            let ammo = self.pack.abilities[action.ability.index()].ammo.clone(); for (item, amount) in ammo { if let Some(held)=fighter.items.iter_mut().find(|held|held.0==item) {held.2=held.2.saturating_sub(amount.max(0) as u16);} }
            if let Some(known)=fighter.abilities.get_mut(action.instance.index()) {known.uses=known.uses.saturating_sub(1);known.ready_at=self.st.now;}
        }
        self.forget_intents(id,clock);
        self.reset_clock(actor,clock,self.st.now+self.pack.rules.recovery_floor.max(1));
    }

    /// Cancels whatever a clock was doing and makes it decide again at `at`.
    pub(crate) fn reset_clock(&mut self, actor: usize, clock: u8, at: u32) {
        let state = &mut self.st.actors[actor].clocks[usize::from(clock)];
        state.generation += 1;
        state.phase = Phase::Recovery;
        state.reaction_delay=0;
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
                let ammo = pack.abilities[action.ability.index()].ammo.clone(); for (item, amount) in ammo { if let Some(held) = fighter.items.iter_mut().find(|held| held.0 == item) { held.2 = held.2.saturating_sub(amount.max(0) as u16); } }
                let known = fighter.abilities.get_mut(action.instance.index()).expect("known ability");
                known.uses -= 1;
                known.ready_at = self.st.now;
            }
            let id = self.st.actors[actor].id;
            let by_id = by.map(|by| self.st.actors[by].id);
            let interrupted=self.emit(EventKind::ActionInterrupted {reason:crate::record::InterruptionReason::Interrupted,started:action.event,source:self.action_source(actor,clock as u8,&action), actor: id, ability: action.ability, by: by_id, refund: def.interrupt.refund }, Some(cause));
            for (gauge,from,to) in refunded {self.emit(EventKind::GaugeChanged {actor:id,gauge,from,to},Some(interrupted));}
            self.forget_intents(id, clock as u8);
            // The interrupted actor still pays the recovery of the action it lost.
            let ticks = scaled(def.recovery, self.rate(actor)).max(pack.rules.recovery_floor.max(1));
            self.reset_clock(actor, clock as u8, self.st.now + ticks);
        }
    }

    pub(crate) fn interrupt_scope(&mut self,actor:usize,by:Option<usize>,scope:ControlScope,force:bool,cause:EventId) {
        if scope==ControlScope::Body&&!force {self.interrupt(actor,by,true,cause);return;}
        for clock in 0..self.st.actors[actor].clocks.len() {
            let state=&self.st.actors[actor].clocks[clock];let Some(action)=state.action else {continue;};
            let part=state.part.or_else(||action.via.and_then(|via|self.st.actors[actor].gear[usize::from(via)].part));
            if state.phase==Phase::Startup&&!action.released&&(force||self.pack.abilities[action.ability.index()].interrupt.by_stagger)&&(self.scope_applies(actor,scope,part)||self.scope_applies(actor,scope,action.source_part)) {self.cancel_action(actor,clock as u8,cause,crate::record::InterruptionReason::Control(scope));}
        }
    }

    /// Reaction recovery belongs to the clock that supplied the exact grant.
    pub(crate) fn delay_reaction_source(&mut self,actor:usize,clock:u8,ticks:u32) {
        let state=&mut self.st.actors[actor].clocks[usize::from(clock)];
        if state.phase==Phase::Active {state.reaction_delay=state.reaction_delay.checked_add(ticks).expect("reaction recovery fits ticks");}
        else {let at=state.ready_at.max(self.st.now).checked_add(ticks).expect("reaction recovery fits ticks");self.reset_clock(actor,clock,at);}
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
        let stable=self.st.actors[actor].stable;
        if let Some(blood) = pack.core.blood && self.st.actors[actor].gauges[blood.index()].present {
            let mut bleed = 0;
            let mut credited=None;let mut origin=None;let mut winning_injury=None;let mut bleeding_cause=cause;let mut most=0;
            let fighter=&mut self.st.actors[actor];let parts=&fighter.parts;
            for wound in fighter.wounds.iter_mut().filter(|wound| !wound.treated && parts[wound.part.index()].condition!=Condition::Gone && parts[wound.part.index()].prosthetic.is_none()) {
                let def = &pack.wounds[wound.wound.index()];
                // Shallow wounds close by themselves; deep ones run until someone closes them.
                if !stable && !crate::stats::bleeding_controlled(pack,wound) && def.bleed > 0 && (def.clots == 0 || wound.bled < def.clots) { bleed += def.bleed;if def.bleed>most||def.bleed==most&&winning_injury.is_none_or(|id|wound.id<id) {most=def.bleed;winning_injury=Some(wound.id);credited=wound.by;origin=wound.origin;bleeding_cause=wound.cause.unwrap_or(cause);} }
                if def.clots>0||!stable {wound.bled=wound.bled.saturating_add(1);}
            }
            // A part cut off bleeds from its stump, far faster than any wound, until it is bound.
            let stump_bleed=pack.bodies[self.st.actors[actor].body.index()].stump_bleed;
            for part in crate::stats::open_stumps(pack,&self.st.actors[actor]).filter(|_|!stable) {bleed+=stump_bleed;if stump_bleed>most||stump_bleed==most&&self.st.actors[actor].parts[part].injury.is_some_and(|id|winning_injury.is_none_or(|known|id<known)) {most=stump_bleed;winning_injury=self.st.actors[actor].parts[part].injury;credited=self.st.actors[actor].parts[part].by;origin=self.st.actors[actor].parts[part].origin;bleeding_cause=self.st.actors[actor].parts[part].cause.unwrap_or(cause);}}
            if bleed > 0 {if most>0 {self.st.actors[actor].last_attacker=credited;self.st.actors[actor].last_origin=origin;}self.change_gauge(actor,blood,-bleed,bleeding_cause,false);self.settle(bleeding_cause); }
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
                    self.st.actors[actor].last_attacker = None;self.st.actors[actor].last_origin=None;
                    self.die(actor, event);
                }
            }
            ScriptAction::Spawn(setup) => {
                // Combatants stay sorted by id, so a newcomer must sort after everyone present.
                assert!(self.st.actors.last().is_none_or(|last| last.id < setup.id), "spawned combatants take ids above every existing one");
                let actor = self.enter(&setup);
                self.rebind_origins();
                for subject in 0..self.st.actors.len() {self.observe_anatomy(subject);}
                let id = self.st.actors[actor].id;
                self.emit(EventKind::Summoned { actor: id, by: None }, Some(event));
            }
            ScriptAction::Effect(id, effect) => {
                if let Some(actor) = self.index_of(id) {
                    let ctx = Ctx {source_part:None,offense:None,owner:None, actor, ability: None, via: None, aim: None, part: None, contact: None, cause: event, depth: 0, counter: self.bump(actor), quality: 1000 };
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

    // Structural source loss is permanent within a fight. Temporary control,
    // recovery and resource costs leave a source that can act again.
    fn can_still_act(&self, actor: &Fighter) -> bool {
        actor.life == LifeState::Active && actor.clocks.iter().any(|clock| clock.part.is_none_or(|part| crate::stats::effective(self.pack, &self.pack.bodies[actor.body.index()], &actor.parts, part.index()) < Condition::Crippled))
    }

    fn side_active(&self, side: usize) -> bool { self.st.actors.iter().any(|actor| usize::from(actor.side) == side && self.can_still_act(actor)) }

    /// Ends the battle once at most one side can still act, or an objective is met.
    pub(crate) fn check_end(&mut self) {
        if self.st.active_work.iter().any(|index|self.st.work[*index as usize].as_ref().is_some_and(|work|matches!(self.pack.abilities[work.action.ability.index()].delivery,crate::pack::Delivery::Projectile {..}))) {return;}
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
        for actor in &self.st.actors { if self.can_still_act(actor) { standing |= 1 << actor.side; } }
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
                || self.st.actors.iter().filter(|actor| usize::from(actor.side) == side && self.can_still_act(actor)).all(|actor| pack.doctrines[actor.doctrine.index()].mercy);
            let victor = self.st.actors.iter().position(|actor| usize::from(actor.side) == side && self.can_still_act(actor));
            for actor in 0..self.st.actors.len() {
                if self.st.actors[actor].life != LifeState::Downed { continue; }
                if usize::from(self.st.actors[actor].side) == side {
                    // Allies who hold the field reach their fallen in time.
                    if !self.st.actors[actor].stable && let Some(by) = victor && let Some(status) = pack.core.stabilized {
                        self.st.actors[actor].stable = true;
                        let (id, by_id) = (self.st.actors[actor].id, self.st.actors[by].id);
                        let event = self.emit(EventKind::Stabilized { actor: id, by: by_id }, None);
                        self.apply_status(actor, crate::statuses::Applying::new(status, Some(by)), event);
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
                    self.st.actors[actor].last_origin = victor.and_then(|victor|self.st.actors[victor].damage_origin);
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

    pub(crate) fn finish_battle(&mut self, stalled: bool) {
        if self.st.over { return; }
        while let Some(&index)=self.st.active_work.last() {self.retire_work(index);}
        self.st.queue.clear();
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
    /// Mutable body and equipment remain owned by the engine while combat is live.
    pub fn carryover(&self)->Vec<Carryover> {self.current_projection().0}

    fn current_projection(&self)->(Vec<Carryover>,Vec<Contribution>,Vec<(ActorId,KnowledgeFact)>) {
        let pack=self.pack;
        let mut carryover = Vec::with_capacity(self.st.actors.len());
        let mut contribution = Vec::with_capacity(self.st.actors.len());
        let mut learned = Vec::new();
        let dealt_by_side: Vec<i64> = (0..self.st.sides.len()).map(|side| self.st.actors.iter().filter(|actor| usize::from(actor.side) == side).map(|actor| i64::from(actor.dealt)).sum()).collect();
        let effort_by_side: Vec<i64> = (0..self.st.sides.len()).map(|side| self.st.actors.iter().filter(|actor| usize::from(actor.side) == side).map(|actor| i64::from(actor.dealt) + i64::from(actor.mended)).sum()).collect();
        for actor in &self.st.actors {
            let mut injuries: Vec<Injury> = actor.wounds.iter().map(|wound| {
                let def = &pack.wounds[wound.wound.index()];
                Injury {id:wound.id,origin:wound.origin,origin_event:wound.origin_event,bled:wound.bled,condition:if actor.parts[wound.part.index()].prosthetic.is_some() {Condition::Gone} else {actor.parts[wound.part.index()].condition},damage:actor.parts[wound.part.index()].damage,detached:actor.parts[wound.part.index()].detached,care:wound.care, part: wound.part, wound: Some(wound.wound), severity: wound.severity, permanent: def.permanent, treated: wound.treated, prosthetic: None }
            }).collect();
            let body = &pack.bodies[actor.body.index()];
            for (part, state) in actor.parts.iter().enumerate() {
                // Only the topmost lost part is an injury; what hung below it went with it. A made
                // part is still the loss it replaced, for as long as it stayed on.
                let parent = body.parts[part].parent.map(|parent| &actor.parts[parent.index()]);
                let topmost = !parent.is_some_and(|parent| parent.condition == Condition::Gone || parent.prosthetic.is_some());
                let worn = state.prosthetic.filter(|_| state.condition != Condition::Gone);
                if topmost && (state.condition == Condition::Gone || worn.is_some()) { injuries.push(Injury {id:state.injury.expect("structural injury has identity"),origin:state.origin,origin_event:state.origin_event,bled:0,condition:state.condition,damage:state.damage,detached:state.detached,care:0, part: PartId(part as u8), wound: None, severity: 3, permanent: true, treated: state.bound, prosthetic: worn }); }
            }
            // A hurt part is carried out as its own injury, unless it already went out above: a
            // struck made part is the loss it stands for, with the blow on it, and one injury.
            for (part,state) in actor.parts.iter().enumerate() {
                if state.condition!=Condition::Gone&&(state.condition!=Condition::Sound||state.damage>0)&&let Some(id)=state.injury&&!injuries.iter().any(|known|known.id==id) {injuries.push(Injury {id,origin:state.origin,origin_event:state.origin_event,bled:0,part:PartId(part as u8),condition:state.condition,damage:state.damage,detached:false,care:0,wound:None,severity:1,permanent:false,treated:true,prosthetic:None});}
            }
            injuries.sort();
            let vitality = actor.gauges[pack.core.vitality.index()].cur;
            carryover.push(Carryover {lost_equipment:actor.gear.iter().filter(|gear|gear.lost&&!pack.equipment[gear.def.index()].natural).map(|gear|Equipped {visor_open:gear.visor_open,part:gear.part,slot:gear.slot,equipment:gear.def,integrity:gear.integrity,quality:gear.quality,provenance:gear.provenance}).collect(),stabilized_ticks:if actor.life==LifeState::Dead {0}else{pack.core.stabilized.and_then(|id|actor.statuses.iter().find(|status|status.status==id)).map_or(0,|status|status.until.saturating_sub(self.st.now))},next_injury:actor.next_injury,
                equipment:actor.gear.iter().filter(|gear|!gear.lost&&!pack.equipment[gear.def.index()].natural).map(|gear|Equipped {visor_open:gear.visor_open,part:gear.part,slot:gear.slot,equipment:gear.def,integrity:gear.integrity,quality:gear.quality,provenance:gear.provenance}).collect(),
                nerve_armed:actor.nerve.as_ref().map_or(0,|nerve|nerve.armed), nerve_reprieve_ticks:actor.nerve_reprieve_until.saturating_sub(u64::from(self.st.now)),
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
        (carryover,contribution,learned)
    }

    fn outcome(&mut self) -> Outcome {
        let results: Vec<(SideId, SideResult)> = self.st.sides.iter().map(|side| (side.id, side.result.expect("ended"))).collect();
        let (carryover,contribution,learned)=self.current_projection();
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
    pub(crate) fn legal(&self, actor: usize, clock: u8, view:&CombatView,out: &mut crate::perception::LegalChoices) {
        let pack = self.pack;
        let fighter = &self.st.actors[actor];
        for (slot,known) in fighter.abilities.iter().enumerate() {
            let instance=AbilityInstanceId(u32::try_from(slot).expect("grant count fits u32"));
            let source=crate::record::ActionSource {instance,generation:known.generation,clock,part:known.via.and_then(|via|fighter.gear[usize::from(via)].part).or(fighter.clocks[usize::from(clock)].part),hands:self.allocate_grips(actor,clock,known,pack.abilities[known.ability.index()].hands).map_or(0,|grips|grips.count_ones() as u8)};
            if known.clock.is_some_and(|only|only!=clock)||known.via.is_some_and(|via|!fighter.gear[usize::from(via)].usable) {continue;}

            let def = &pack.abilities[known.ability.index()];
            // Reactions fire on their trigger, never on their owner's clock.
            if def.reaction.is_some() || self.unusable(actor, clock, instance).is_some() || !crate::expr::holds(&def.requires,&crate::perception::ViewLens {view,other:None,rules:&pack.rules,pack}) { continue; }
            match def.target {
                TargetKind::Own => out.offer(known.ability,source,vec![None]),
                TargetKind::Zone => {},
                TargetKind::Enemy | TargetKind::Ally => {
                    let mut targets:Vec<_>=view.allies.iter().chain(&view.enemies).filter(|seen|self.sensed_targetable(actor,instance,seen,view)).map(|seen|Some(seen.id)).collect();
                    if def.target==TargetKind::Ally&&self.targetable_via(actor,known.ability,known.via,actor) {targets.push(Some(fighter.id));}
                    out.offer(known.ability,source,targets);

                }
            }
        }

        if fighter.nerve_running&&let Some(flee)=pack.core.flee&&out.iter().any(|intent|intent.ability==flee) {out.retain_targets(|intent|intent.ability==flee);}
        if self.st.now<fighter.nerve_berserk_until {
            // Compulsion ranks observed proximity; unknown distances tie by actor ID.
            let closest=out.iter().filter(|intent|pack.abilities[intent.ability.index()].intents.contains(&IntentKind::Damage)).filter_map(|intent|intent.target.and_then(|target|view.other(target).map(|seen|(seen.distance,target)))).min();
            if let Some((_,target))=closest {out.retain_targets(|intent|intent.target==Some(target)&&pack.abilities[intent.ability.index()].intents.contains(&IntentKind::Damage));}
        }
        // Fear, taunts and a broken nerve narrow what is possible; they never choose.
        // Each narrowing applies only while it leaves something to do.
        for status in &fighter.statuses {
            for bias in &pack.statuses[status.status.index()].bias {
                let has = |legal: &LegalIntent, kind: IntentKind| pack.abilities[legal.ability.index()].intents.contains(&kind);
                match *bias {
                    Bias::Compel(kind) => if out.iter().any(|legal| has(&legal, kind)) { out.retain_targets(|legal| has(legal, kind)); },
                    Bias::Forbid(kind) => if out.iter().any(|legal| !has(&legal, kind)) { out.retain_targets(|legal| !has(legal, kind)); },
                    Bias::Fixate => {
                        let Some(source) = status.by.map(|by| self.st.actors[usize::from(by)].id) else { continue; };
                        let hostile = |legal: &LegalIntent| pack.abilities[legal.ability.index()].target == TargetKind::Enemy;
                        if out.iter().any(|legal| hostile(&legal) && legal.target == Some(source)) { out.retain_targets(|legal| !hostile(legal) || legal.target == Some(source)); }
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

#[cfg(test)]
#[path="privacy_tests.rs"]
mod privacy_tests;

#[path="defeat_report.rs"]
mod defeat_report;

#[cfg(test)]
#[path="tide_tests.rs"]
mod tide_tests;

#[cfg(test)]
#[path="acceptance_tests.rs"]
mod acceptance_tests;

#[cfg(test)]
mod snapshot_identity_tests {
    use super::*;

    #[test]
    fn snapshot_decoder_retains_its_immutable_pack_identity() {
        let mut pack=std::sync::Arc::new(BattlePack::default());
        let snapshots=BattleSnapshots::new(pack.clone());
        let original=pack.fingerprint();
        assert!(snapshots.uses(&pack));
        std::sync::Arc::make_mut(&mut pack).tags.push("changed".into());
        assert!(!snapshots.uses(&pack));
        assert_eq!(snapshots.fingerprint,original);
        let mut frame=b"A2BS\x02\x00\x00\x00".to_vec();
        frame.extend_from_slice(&pack.fingerprint());
        assert_eq!(snapshots.try_restore(&frame).err().unwrap(),"battle snapshot content mismatch");
        assert_eq!(snapshots.try_restore(b"bad").err().unwrap(),"invalid or incompatible battle snapshot header");
    }
}

#[cfg(test)]
mod upcoming_choice_tests {
    use super::*;

    #[test]
    fn upcoming_choice_uses_only_current_knowledge_without_executing_occurrences() {
        let (pack,setup)=super::privacy_tests::fixture(true);
        let mut battle=Battle::new(&pack,&setup,Recorder::Log);let mut doctrine=crate::Doctrine::new(&pack);
        let upcoming=loop {
            if let Some(upcoming)=battle.upcoming_choice(ActorId(0))&&upcoming.ready_tick>battle.now() {break upcoming;}
            match battle.advance_through(u32::MAX,1) {
                BoundedStep::Need(request)=>{use crate::Decider;let intent=doctrine.choose(&request.view);battle.submit(request.actor,intent).unwrap();},
                BoundedStep::Yield {..}=>{},BoundedStep::Done(_)=>panic!("fixture ended before recovery"),
            }
        };
        let before=battle.snapshot();
        assert_eq!(upcoming.view.now,battle.now());assert!(upcoming.ready_tick>upcoming.view.now);
        assert!(upcoming.view.enemies.iter().all(|enemy|!enemy.visible&&enemy.distance==u8::MAX));
        for _ in 0..3 {assert_eq!(battle.upcoming_choice(ActorId(0)).unwrap(),upcoming);assert_eq!(battle.snapshot(),before);}
        let mut expected=CombatView::default();battle.build_view(0,upcoming.clock,&mut expected,&mut Vec::new());assert_eq!(upcoming.view,expected);
        let mut changed=Battle::try_restore(&pack,&before).unwrap();
        changed.st.actors[1].gauges[0].cur=1;
        assert_eq!(changed.upcoming_choice(ActorId(0)).unwrap(),upcoming);
    }
}
