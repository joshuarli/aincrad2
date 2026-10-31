//! Scenarios: authored fixtures that turn a seed into a `Setup`. Cardinal compiles
//! them from KDL; tools load the compiled pack.
//!
//! A scenario may be a family of related fights: a `vary` ladder and any number of
//! `matrix` axes span a set of cells, and every cell is run with the same seeds so
//! differences between cells are not noise (common random numbers).

use serde::{Deserialize, Serialize};

use crate::ids::*;
use crate::pack::{BattlePack, LoadError, frame, unframe};
use crate::setup::*;

pub const SCENARIO_FORMAT: u32 = 7;
pub const SCENARIO_MAGIC: [u8; 4] = *b"A2BS";

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ScenarioPack {
    /// Fingerprint of the battle pack the ids in here belong to.
    pub battle: [u8; 32],
    pub scenarios: Vec<Scenario>,
}

impl ScenarioPack {
    pub fn to_bytes(&self) -> Vec<u8> { frame(SCENARIO_MAGIC, SCENARIO_FORMAT, self) }
    pub fn from_bytes(bytes: &[u8]) -> Result<ScenarioPack, LoadError> { unframe(SCENARIO_MAGIC, SCENARIO_FORMAT, bytes) }
    pub fn get(&self, name: &str) -> Option<&Scenario> { self.scenarios.iter().find(|scenario| scenario.name == name) }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    /// Included in the repeated-process determinism run.
    pub determinism: bool,
    /// Inclusive seed range sweeps use.
    pub seeds: (u64, u64),
    /// Combatant ids are handed out in reverse side order on odd seeds, so whatever
    /// advantage a lower id carries is shared evenly.
    pub swap_sides: bool,
    pub vary: Option<Vary>,
    pub matrices: Vec<Matrix>,
    pub limits: Limits,
    pub opening: Option<crate::tempo::Opening>,
    pub bands: u8,
    pub zones: Vec<ZoneDef>,
    pub sides: Vec<ScenarioSide>,
    pub script: Vec<ScenarioScript>,
    /// Permille of seeds allowed to end at a structural limit.
    pub timeouts_below: u16,
    pub metrics: Vec<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Vary {
    pub name: String,
    pub values: Vec<i32>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Matrix {
    /// Name of the side or combatant the axis applies to.
    pub target: String,
    pub options: Vec<(String, MatrixOption)>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MatrixOption {
    /// Replaces whatever is carried in the equipment's slot.
    Equip(Vec<EquipmentId>),
    Doctrine(DoctrineId),
    Knowledge(Vec<KnowledgeFact>),
    BondFights { other: String, fights: u16 },
    Nothing,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ScenarioSide {
    pub name: String,
    pub objective: ScenarioObjective,
    pub orders: Vec<Order>,
    pub combatants: Vec<ScenarioCombatant>,
}

/// An objective whose combatant references are still names.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ScenarioObjective {
    Plain(Objective),
    Protect(String),
    BreakPart(String, PartId),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ScenarioCombatant {
    pub company: Option<CompanyId>,
    pub bonds: Vec<(String,i32,u16)>,
    pub name: String,
    pub species: SpeciesId,
    pub doctrine: DoctrineId,
    pub secondary_doctrine: Option<DoctrineId>,
    pub attributes: Vec<(AttributeId, i32)>,
    pub equipment: Vec<EquipmentId>,
    pub consumables: Vec<(ItemRef, u16)>,
    /// The quality of each carried thing written with one, permille.
    pub qualities: Vec<(ItemRef, i32)>,
    pub knowledge: Vec<KnowledgeFact>,
    pub injuries: Vec<Injury>,
    pub start_gauges: Vec<(GaugeId, i32)>,
    pub build: Build,
    pub placement: Placement,
    pub leader: bool,
    pub retreat_below: i32,
    pub potion_below: i32,
    /// How many copies of this combatant take the field.
    pub count: u8,
    /// A world level: attributes follow the pack's bridge mapping for a player of that level.
    pub level: Option<u8>,
    /// The boss of the pack's bridge this combatant fights as: its phases, company and
    /// lasting statuses are scripted into the fight exactly as the world's bridge would.
    pub boss: Option<u16>,
    pub bindings: Vec<Binding>,
}

/// How the scenario's `vary` value changes a combatant.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Binding {
    /// Wears the first `value` pieces of the list.
    Ladder(Vec<EquipmentId>),
    Attribute(AttributeId),
    /// Fields `value` copies.
    Count,
    /// Takes the field only when the value is nonzero.
    Present,
    /// Is a player of world level `value`.
    Level,
    /// Starts the gauge at `value`.
    Gauge(GaugeId),
    /// Knows the fact with `value` as its confidence.
    Confidence(KnowledgeFact),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ScenarioScript {
    pub at: u32,
    pub action: ScenarioAction,
    /// Happens only in cells where the scenario's vary value is nonzero.
    pub bound: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ScenarioAction {
    Remove(String),
}

/// One point in a scenario's family: an index into `vary` and one option per matrix.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub struct Cell {
    pub vary: Option<usize>,
    pub matrix: Vec<usize>,
}

/// A scenario turned into a fight, with the names its combatants and sides were given.
pub struct Instance {
    pub setup: Setup,
    pub actors: Vec<(String, ActorId)>,
    pub sides: Vec<(String, SideId)>,
}

impl Scenario {
    /// Every cell, the vary ladder outermost, in authored order.
    pub fn cells(&self) -> Vec<Cell> {
        let varies: Vec<Option<usize>> = match &self.vary { Some(vary) => (0..vary.values.len()).map(Some).collect(), None => vec![None] };
        let mut cells = Vec::new();
        for vary in varies {
            let mut choice = vec![0usize; self.matrices.len()];
            loop {
                cells.push(Cell { vary, matrix: choice.clone() });
                let mut axis = self.matrices.len();
                loop {
                    if axis == 0 { break; }
                    axis -= 1;
                    choice[axis] += 1;
                    if choice[axis] < self.matrices[axis].options.len() { break; }
                    choice[axis] = 0;
                    if axis == 0 { axis = usize::MAX; break; }
                }
                if self.matrices.is_empty() || axis == usize::MAX { break; }
            }
        }
        cells
    }

    pub fn cell_label(&self, cell: &Cell) -> String {
        let mut parts = Vec::new();
        if let (Some(vary), Some(index)) = (&self.vary, cell.vary) { parts.push(format!("{}={}", vary.name, vary.values[index])); }
        for (matrix, &choice) in self.matrices.iter().zip(&cell.matrix) { parts.push(format!("{}={}", matrix.target, matrix.options[choice].0)); }
        parts.join(" ")
    }

    /// Builds the fight for one seed and cell.
    pub fn instantiate(&self, pack: &BattlePack, seed: u64, cell: &Cell) -> Instance {
        let value = match (&self.vary, cell.vary) { (Some(vary), Some(index)) => Some(vary.values[index]), _ => None };
        let swapped = self.swap_sides && seed % 2 == 1;
        let order: Vec<usize> = if swapped { (0..self.sides.len()).rev().collect() } else { (0..self.sides.len()).collect() };
        let mut combatants = Vec::new();
        let mut actors = Vec::new();
        let mut bonds = Vec::new();
        let mut next = 0u16;
        let mut bosses: Vec<(String, u16, SideId)> = Vec::new();
        for side_index in order {
            let side = &self.sides[side_index];
            for template in &side.combatants {
                let mut combatant = template.clone();
                for (matrix, &choice) in self.matrices.iter().zip(&cell.matrix) {
                    if matrix.target != side.name && matrix.target != template.name { continue; }
                    match &matrix.options[choice].1 {
                        MatrixOption::Equip(pieces) => {
                            for &piece in pieces {
                                let slot = pack.equipment[piece.index()].slot;
                                combatant.equipment.retain(|worn| pack.equipment[worn.index()].slot != slot);
                                combatant.equipment.push(piece);
                            }
                        }
                        MatrixOption::Doctrine(doctrine) => combatant.doctrine = *doctrine,
                        MatrixOption::Knowledge(facts) => combatant.knowledge.extend_from_slice(facts),
                        MatrixOption::BondFights {other,fights}=>{
                            match combatant.bonds.iter_mut().find(|(known,_,_)|known==other) {Some((_,_,count))=>*count=*fights,None=>combatant.bonds.push((other.clone(),0,*fights))}
                        }
                        MatrixOption::Nothing => {}
                    }
                }
                let mut count = combatant.count.max(1);
                if let Some(value) = value {
                    for binding in &template.bindings {
                        match binding {
                            Binding::Ladder(pieces) => combatant.equipment.extend(pieces.iter().take(usize::try_from(value.max(0)).expect("ladder step fits"))),
                            Binding::Attribute(attribute) => { combatant.attributes.retain(|(id, _)| id != attribute); combatant.attributes.push((*attribute, value)); }
                            Binding::Count => count = u8::try_from(value.clamp(0, 255)).expect("clamped"),
                            Binding::Present => if value == 0 { count = 0; },
                            Binding::Level => combatant.level = Some(u8::try_from(value.clamp(1, 255)).expect("clamped")),
                            Binding::Gauge(gauge) => combatant.start_gauges.push((*gauge, value)),
                            Binding::Confidence(fact) => if value > 0 { combatant.knowledge.push(KnowledgeFact { confidence: u8::try_from(value.clamp(0, 255)).expect("clamped"), ..*fact }); },
                        }
                    }
                }
                // A level stands for the attributes the world bridge would give a player of that level.
                if let (Some(level), Some(bridge)) = (combatant.level, &pack.bridge) {
                    for &(attribute, base, per_level) in &bridge.attributes {
                        if combatant.attributes.iter().any(|(id, _)| *id == attribute) { continue; }
                        combatant.attributes.push((attribute, base + crate::num::pm(i32::from(level) - 1, per_level)));
                    }
                }
                // Nothing said about gear: the species comes as it usually does.
                if combatant.equipment.is_empty() { combatant.equipment.extend_from_slice(&pack.species[combatant.species.index()].loadout); }
                if let Some(boss) = template.boss { bosses.push((template.name.clone(), boss, SideId(side_index as u8))); }
                for copy in 0..count {
                    let id = ActorId(next);
                    next += 1;
                    actors.push((if count > 1 { format!("{}-{}", template.name, copy + 1) } else { template.name.clone() }, id));
                    bonds.push((id,combatant.bonds.clone()));
                    combatants.push(CombatantSetup {initial_life:None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
                        order_scope:crate::setup::OrderScope::Side,orders:Vec::new(),company:combatant.company,
                        id, side: SideId(side_index as u8), species: combatant.species, body: pack.species[combatant.species.index()].body,
                        attributes: combatant.attributes.clone(), build: combatant.build.clone(),
                        equipment: combatant.equipment.iter().map(|&equipment| Equipped {visor_open:false,part:None, slot: pack.equipment[equipment.index()].slot, equipment, integrity: pack.equipment[equipment.index()].integrity, quality: 1000, provenance: 0 }).collect(),
                        consumables: combatant.consumables.clone(), qualities: combatant.qualities.clone(), injuries: combatant.injuries.clone(), start_shares: Vec::new(), start_gauges: combatant.start_gauges.clone(), start_statuses: Vec::new(),
                        bonds: Vec::new(), nerve: None, knowledge: combatant.knowledge.clone(), doctrine: combatant.doctrine, secondary_doctrine: combatant.secondary_doctrine, placement: combatant.placement, leader: combatant.leader,
                        retreat_below: combatant.retreat_below, potion_below: combatant.potion_below,
                    });
                }
            }
        }
        let id_of = |name: &str| actors.iter().find(|(known, _)| known == name).map(|(_, id)| *id);
        for (actor,bindings) in bonds {
            let index=combatants.iter().position(|combatant|combatant.id==actor).expect("a bond bearer exists");
            for (name,strength,fights) in bindings {
                let other=id_of(&name).expect("a bond names a combatant in this cell");
                assert!(other!=actor,"a bond names a companion");
                assert_eq!(combatants[index].side,combatants.iter().find(|combatant|combatant.id==other).expect("bond companion").side,"bonds remain on one side");
                combatants[index].bonds.push(Bond {other,strength,fights});
            }
            combatants[index].bonds.sort_by_key(|bond|bond.other);
        }
        let sides = self.sides.iter().enumerate().map(|(index, side)| SideSetup {
            id: SideId(index as u8),
            objective: match &side.objective {
                ScenarioObjective::Plain(objective) => *objective,
                // A ward or quarry the cell left out leaves nothing to protect or break.
                ScenarioObjective::Protect(name) => id_of(name).map_or(Objective::Kill, Objective::Protect),
                ScenarioObjective::BreakPart(name, part) => id_of(name).map_or(Objective::Kill, |id| Objective::BreakPart(id, *part)),
            },
            orders: side.orders.clone(),
        }).collect();
        let mut script: Vec<ScriptStep> = self.script.iter().filter(|step| !step.bound || value.is_some_and(|value| value != 0)).filter_map(|step| match &step.action {
            ScenarioAction::Remove(name) => id_of(name).map(|id| ScriptStep { when: ScriptWhen::At(step.at), action: ScriptAction::Remove(id) }),
        }).collect();
        // A boss brings its own script: what arrives with its phases takes the ids after everyone named.
        for (name, boss, side) in &bosses {
            let (Some(id), Some(mapping)) = (id_of(name), pack.bridge.as_ref().and_then(|bridge| bridge.bosses.get(usize::from(*boss)))) else { continue; };
            let against = combatants.iter().filter(|combatant| combatant.side != *side).count();
            let steps = mapping.script(pack, id, *side, next, against);
            next += steps.iter().filter(|step| matches!(step.action, ScriptAction::Spawn(_))).count() as u16;
            script.extend(steps);
        }
        Instance {
            setup: Setup { opening: self.opening.clone(), seed, limits: self.limits, arena: Arena { zones: self.zones.clone(), bands: self.bands }, sides, combatants, script },
            actors,
            sides: self.sides.iter().enumerate().map(|(index, side)| (side.name.clone(), SideId(index as u8))).collect(),
        }
    }
}
