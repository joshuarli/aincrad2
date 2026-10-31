//! Random small battles built from whatever a pack contains, for property suites.
//! Generation is keyed by the seed alone, so a failing case is a number to rerun.

use a2_base::rng::Pcg32;
use a2_battle::pack::{BattlePack, EquipKind};
use a2_battle::*;

/// Distinct from every engine stream tag so fuzz draws never mirror a battle's.
const FUZZ_STREAM: u64 = 0xF022;

fn pick(rng: &mut Pcg32, count: usize) -> usize { rng.range(0, count as u32) as usize }

/// A random fight of two or three sides with one to three combatants each.
pub fn random_setup(pack: &BattlePack, seed: u64) -> Setup {
    let mut rng = a2_base::rng::stream(seed, FUZZ_STREAM, 0, 0);
    let sides = 2 + pick(&mut rng, 2);
    let bands = 1 + pick(&mut rng, 3) as u8;
    let carried: Vec<usize> = (0..pack.equipment.len()).filter(|&index| !pack.equipment[index].natural).collect();
    let mut combatants = Vec::new();
    let mut ids: Vec<u16> = (0..12).collect();
    for side in 0..sides {
        for _ in 0..1 + pick(&mut rng, 3) {
            let species = pick(&mut rng, pack.species.len());
            let def = &pack.species[species];
            let body = &pack.bodies[def.body.index()];
            // Ids are drawn without replacement so listing order and id order are unrelated.
            let id = ids.remove(pick(&mut rng, ids.len()));
            let mut equipment: Vec<Equipped> = Vec::new();
            for _ in 0..pick(&mut rng, 5) {
                if carried.is_empty() { break; }
                let choice = carried[pick(&mut rng, carried.len())];
                let piece = &pack.equipment[choice];
                // One piece per slot, and only on bodies that have somewhere to carry it.
                if equipment.iter().any(|worn| worn.slot == piece.slot) || !body.parts.iter().any(|part| part.slots.contains(&piece.slot)) { continue; }
                let integrity = if matches!(piece.kind, EquipKind::Armor(_)) { 1 + pick(&mut rng, piece.integrity.max(1) as usize) as i32 } else { piece.integrity };
                equipment.push(Equipped {visor_open:false,part:None, slot: piece.slot, equipment: EquipmentId(choice as u16), integrity, quality: 1000, provenance: 0 });
            }
            let mut attributes = Vec::new();
            for (attribute, &base) in def.attributes.iter().enumerate() {
                if rng.range(0, 2) == 0 { attributes.push((AttributeId(attribute as u8), (base + rng.range(0, 7) as i32 - 3).max(1))); }
            }
            let mut consumables = Vec::new();
            for item in 0..pack.items.len() {
                if rng.range(0, 3) == 0 { consumables.push((ItemRef(item as u16), 1 + rng.range(0, 2) as u16)); }
            }
            combatants.push(CombatantSetup {initial_life:None,secondary_doctrine: None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
                id: ActorId(id), side: SideId(side as u8), species: SpeciesId(species as u16), body: def.body, attributes, build: Build::default(), equipment, consumables, qualities: Vec::new(),
                injuries: Vec::new(), start_shares: Vec::new(), start_gauges: Vec::new(), start_statuses: Vec::new(), order_scope:a2_battle::OrderScope::Side, orders: Vec::new(), company: None, bonds: Vec::new(), nerve: None, knowledge: Vec::new(), doctrine: DoctrineId(pick(&mut rng, pack.doctrines.len()) as u16),
                placement: Placement { band: pick(&mut rng, usize::from(bands)) as u8, slot: pick(&mut rng, 3) as u8, zone: None }, leader: rng.range(0, 4) == 0,
                retreat_below: 0, potion_below: 0,
            });
        }
    }
    Setup { opening: None,
        seed, limits: Limits { max_events: 6000, max_ticks: 3000 }, arena: Arena { zones: Vec::new(), bands },
        sides: (0..sides).map(|side| SideSetup { id: SideId(side as u8), objective: Objective::Kill, orders: Vec::new() }).collect(),
        combatants, script: Vec::new(),
    }
}

/// The same fight with its combatants listed in another order.
pub fn shuffled(setup: &Setup, seed: u64) -> Setup {
    let mut rng = a2_base::rng::stream(seed, FUZZ_STREAM, 1, 0);
    let mut shuffled = setup.clone();
    for index in (1..shuffled.combatants.len()).rev() { shuffled.combatants.swap(index, pick(&mut rng, index + 1)); }
    shuffled.sides.reverse();
    shuffled
}
