//! The floor half of a card import: one directory per floor, holding its places, its
//! gear, its quests, a bestiary entry per creature and its boss, each written with its
//! world side, its fighting side and its words together.
//!
//! Numbers a card states on a design scale (a weapon's tier, a creature's weapon "for
//! its level") are turned into the engine's by rules stated where they are applied. They
//! are a place to start: a floor is tuned with `battlelab sweep` before it is built.

use std::collections::{BTreeMap, BTreeSet};
use hashbrown::HashMap;
use std::fmt::Write as _;

use crate::cards::{ArmorCard, ArmorClass, ArmorSlot, BattleGround, BodyPlanCard, BossCard, Card, FloorCard, ItemCard, ItemKind, ItemUse, Kind, MonsterCard, MoveCard, MoveKind, PackPart, Protection, QuestCard, Rarity, Reach, VendorCard, VendorKind, WeaponCard, WeaponTypeCard, ZoneCard, ZoneKind};
use crate::frontier::LevelCard;
use crate::frontier_scale::{BossBudget, LordMeasure};
use crate::import::{Importer, MARK, Written, channel, held};

/// Everything a pack says about one floor.
#[derive(Default)]
pub(crate) struct Floor<'a> {
    card: Option<&'a FloorCard>,
    zones: Vec<&'a ZoneCard>,
    monsters: Vec<&'a MonsterCard>,
    bosses: Vec<&'a BossCard>,
    pub(crate) weapons: Vec<&'a WeaponCard>,
    pub(crate) armor: Vec<&'a ArmorCard>,
    items: Vec<&'a ItemCard>,
    quests: Vec<&'a QuestCard>,
    vendors: Vec<&'a VendorCard>,
}

/// What things are called in the world, by card id: the world pack knows names, not ids.
pub(crate) struct Names<'a> {
    names: BTreeMap<(Kind, &'a str), &'a str>,
    have: &'a crate::cards::Inventory,
}

impl Names<'_> {
    pub(crate) fn of(&self, kinds: &[Kind], id: &str) -> String {
        let exact = kinds.iter().find_map(|kind| self.names.get(&(*kind, id)).map(|name| (*name).to_owned())
            .or_else(|| self.have.entries.get(kind).and_then(|list| list.iter().find(|(known, _)| known == id)).map(|(_, name)| name.clone())));
        // A pack that names a thing of another pack spells its id from its name, whatever id that pack gave it.
        let spelled = |name: &str| crate::cards::hyphenated(name) == id;
        exact.or_else(|| kinds.iter().find_map(|kind| self.names.iter().find(|((known, _), name)| known == kind && spelled(name)).map(|(_, name)| (*name).to_owned())
            .or_else(|| self.have.entries.get(kind).and_then(|list| list.iter().find(|(_, name)| spelled(name))).map(|(_, name)| name.clone()))))
            .unwrap_or_else(|| id.to_owned())
    }
}

const KINDS_A_DOCTRINE_ASKS_FOR: [&str; 5] = ["basic", "aimed", "skill", "heavy", "area"];

fn move_kinds(card: &MoveCard, kind: &WeaponTypeCard) -> Vec<String> {
    let mut kinds = vec![crate::import::place(card, kind).to_owned()];
    if card.area && kinds[0] != "area" { kinds.push("area".to_owned()); }
    kinds
}

fn rarity(rarity: Rarity) -> &'static str {
    match rarity { Rarity::Common => "common", Rarity::Uncommon => "uncommon", Rarity::Rare => "rare", Rarity::Epic | Rarity::Unique => "epic" }
}

fn place(kind: ZoneKind) -> &'static str {
    match kind.world_ground() { crate::cards::Ground::Town => "town", crate::cards::Ground::Village => "village", crate::cards::Ground::Field => "field", crate::cards::Ground::Labyrinth => "labyrinth", crate::cards::Ground::BossRoom => "boss" }
}

fn protection(out: &mut String, indent: &str, protection: &Protection) {
    for (name, value) in [("slash", protection.slash), ("pierce", protection.pierce), ("blunt", protection.blunt), ("fire", protection.fire)] {
        if value > 0 { let _ = writeln!(out, "{indent}protection {name:?} {value}"); }
    }
}

/// A plain weapon's power for a weapon type. A slower weapon hits harder, but not in
/// proportion: armor and toughness take the same from every blow, so power that only
/// kept pace with the swing would make the slow weapon best at everything. A sword's
/// swing of 28 ticks gives its 14; a hand more on the haft adds one.
pub(crate) fn stock_power(kind: &WeaponTypeCard, moves: &[&MoveCard]) -> u32 {
    let basic = moves.iter().find(|card| card.id == kind.basic_move);
    let swing = basic.map_or(28, |card| u32::from(card.startup) + u32::from(card.recovery));
    10 + swing / 7 + u32::from(kind.hands == 2)
}

/// Every way between two of a floor's zones once, as the import writes it: each pair of
/// ids in order, with the minutes of whichever zone names it first, in the order the
/// zones and their ways are written.
pub(crate) fn ways<'a>(zones: &[&'a ZoneCard]) -> Vec<((&'a str, &'a str), u16, Option<&'a str>)> {
    let mut seen: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut out = Vec::new();
    for zone in zones {
        for way in &zone.connects {
            let pair = if zone.id.as_str() <= way.to.as_str() { (zone.id.as_str(), way.to.as_str()) } else { (way.to.as_str(), zone.id.as_str()) };
            if seen.insert(pair) { out.push((pair, way.minutes, way.barred_by.as_deref())); }
        }
    }
    out
}

pub(crate) struct Writer<'a, 'b> {
    pub(crate) importer: &'b mut Importer<'a>,
    pub(crate) names: Names<'a>,
    types: &'b [&'a WeaponTypeCard],
    plans: &'b [&'a BodyPlanCard],
    /// Techniques a weapon type grants: defined with the type, not with a creature.
    owned: &'b BTreeSet<&'a str>,
    /// Statuses the shared part already carries.
    shared: &'b BTreeSet<&'a str>,
    /// Techniques and statuses already written by an earlier floor or creature.
    written: BTreeSet<String>,
    /// What kind of thing a creature is, where a card says: tags a fear may be of.
    kinds: HashMap<&'a str, &'a [String]>,
    tuning: Option<&'b a2_content::TuningDef>,
}

const UNTUNED_BOSS_XP: u32 = 2000;

impl<'a> Writer<'a, '_> {
    /// The slots a body plan's parts carry, whether the engine has the plan or the pack brings it.
    fn slots(&self, body: &str) -> Vec<String> {
        if let Some((_, slots)) = self.importer.engine.bodies.iter().find(|(name, _)| name == body) { return slots.clone(); }
        let Some(plan) = self.plans.iter().find(|plan| plan.id == body) else { return Vec::new(); };
        let has = |tag: &str| plan.parts.iter().any(|part| part.tags.iter().any(|known| known == tag));
        [("head", "jaws"), ("horn", "horns"), ("tail", "tail"), ("wing", "wings"), ("leg", "claws")].iter().filter(|(tag, _)| has(tag)).map(|(_, slot)| (*slot).to_owned())
            .chain(["natural".to_owned(), "hide".to_owned()]).collect()
    }

    /// The tag a weapon held in the main hand carries when its type has a technique that
    /// turns a blow. A way of fighting waits on a blow only with something in hand to turn
    /// it, and knows that by this tag and not by the techniques, so a weapon written
    /// without it is fought with as if it could not parry.
    fn turner(&self, weapon_type: &str) -> &'static str {
        if self.importer.have.arms.iter().any(|arm| arm.weapon_type == weapon_type && arm.parries) { " tags=\"able-to-parry\"" } else { "" }
    }

    /// Where on a body a natural weapon of a type sits: the slot meant for it if the
    /// body has one, or else the body's catch-all.
    fn mount(&self, body: &str, weapon_type: &str, taken: &[String]) -> Option<String> {
        let slots = self.slots(body);
        let wanted: &[&str] = match weapon_type {
            "horn" => &["horns", "jaws"], "tail" | "lord-tail" => &["tail"], "claw" => &["claws"], "sting" => &["stinger", "tail"], "tusk" => &["tusks", "jaws"],
            "lash" => &["vines"], "slam" | "unarmed" => &["natural"], _ => &["jaws"],
        };
        wanted.iter().map(|slot| (*slot).to_owned()).chain(["natural".to_owned()]).chain(slots.iter().filter(|slot| !matches!(slot.as_str(), "hide" | "belt")).cloned())
            .find(|slot| slots.contains(slot) && !taken.contains(slot))
    }

    /// The techniques of a weapon type, each with the tags a doctrine's rules can ask for.
    fn family_moves(&self, weapon_type: &str) -> Vec<(String, Vec<String>)> {
        if let Some(kind) = self.types.iter().copied().find(|kind| kind.id == weapon_type) {
            return kind.moves.iter().filter_map(|id| self.importer.moves.iter().copied().find(|known| known.id == *id)).map(|known| (known.id.clone(), move_kinds(known, kind))).collect();
        }
        self.importer.have.families.iter().find(|family| family.name == weapon_type).map(|family| family.moves.clone()).unwrap_or_default()
    }

    /// A rule of a doctrine that asks for a tag takes the lowest ability id among the legal moves
    /// that carry it, and what a weapon type grants is written before what a creature has of its
    /// own, so the creature's own move of that kind comes out only when the family's is not ready.
    fn name_shadowed_moves(&mut self, card: &MonsterCard, own: &[&MoveCard]) {
        let Some(asked) = self.importer.have.doctrines.iter().find(|doctrine| doctrine.name == card.behavior.doctrine).map(|doctrine| doctrine.tags.clone()) else { return; };
        let stand_in = WeaponTypeCard { id: String::new(), name: String::new(), plural: String::new(), hands: 1, reach: Reach::Short, channels: Vec::new(), identity: String::new(), basic_move: String::new(), moves: Vec::new(), first_floor: card.floor };
        for known in own {
            let kinds = move_kinds(known, &stand_in);
            for weapon in &card.natural_weapons {
                let first = self.family_moves(&weapon.weapon_type).into_iter().find_map(|(id, tags)| KINDS_A_DOCTRINE_ASKS_FOR.iter().copied().find(|kind| kinds.iter().any(|own| own == kind) && tags.iter().any(|tag| tag == kind) && asked.iter().any(|tag| tag == kind)).map(|kind| (id, kind)));
                if let Some((family_move, kind)) = first {
                    self.importer.notes.push(format!("creature {}: its own {kind} move {} comes out second under the doctrine {}: the {kind} move {family_move} of its weapon type {} comes out first, and is thrown whenever it is ready; give the creature a weapon type of its own, or a move of a kind that family has none of", card.id, known.id, card.behavior.doctrine, weapon.weapon_type));
                    break;
                }
            }
        }
    }

    /// A creature as the three packs hold it. A boss comes with the budget its life is
    /// scaled by, where an ordinary creature's is the engine's own.
    fn creature(&mut self, card: &'a MonsterCard, floor: u8, budget: Option<BossBudget>, measure: Option<LordMeasure>, patterns: &BTreeMap<&str, Vec<String>>, mirror_monster: bool, world: &mut String, battle: &mut String, text: &mut String) {
        let boss = budget.is_some();
        // The world's view: its level, the Col it carries and what it leaves.
        if !boss {
            let _ = writeln!(world, "    monster {:?} {{\n        level {}\n        col-min {}\n        col-max {}", card.name, card.level, card.col_min, card.col_max);
            let mut seen = BTreeSet::new();
            for drop in card.drops.iter().filter(|drop| seen.insert(drop.item.as_str())) {
                let _ = writeln!(world, "        drop {:?} chance={} quantity={}", self.names.of(&[Kind::Item, Kind::Weapon, Kind::Armor], &drop.item), drop.chance, drop.quantity);
            }
            let _ = writeln!(world, "    }}");
        }
        // Its own techniques: those no weapon type grants, written once where first met.
        let mine: Vec<&MoveCard> = card.moves.iter().filter(|id| !self.owned.contains(id.as_str())).filter_map(|id| self.importer.moves.iter().copied().find(|known| known.id == *id)).collect();
        if budget.is_none() && crate::frontier_scale::LADDER_FLOORS.contains(&floor) { self.name_shadowed_moves(card, &mine); }
        let fresh: Vec<&MoveCard> = mine.iter().copied().filter(|known| self.written.insert(known.id.clone())).collect();
        let causes: Vec<&str> = fresh.iter().flat_map(|known| &known.effects).filter_map(|effect| match effect { crate::cards::MoveEffect::ApplyStatus { status, .. } => Some(status.as_str()), _ => None }).collect();
        for status in causes {
            if self.shared.contains(status) || self.importer.have.has(Kind::Status, status) || !self.written.insert(format!("status:{status}")) { continue; }
            if let Some(found) = self.importer.statuses.iter().copied().find(|known| known.id == status) { self.importer.status(found, battle, text); battle.push('\n'); }
        }
        let mut cues = String::new();
        for tell in fresh.iter().flat_map(|known| &known.tells) {
            if self.importer.have.has(Kind::Cue, &tell.cue) || !self.importer.cues.insert(tell.cue.clone()) { continue; }
            let _ = writeln!(cues, "    cue {:?}", tell.cue);
            let wording=self.importer.reviewed_word(&tell.cue,&tell.looks_like);
            let _ = writeln!(text, "    term \"cue\" {:?} {:?}", tell.cue, wording);
        }
        if !cues.is_empty() { battle.push_str(&cues); battle.push('\n'); }
        // A technique of its own is thrown with whatever it fights with: a stand-in type says so.
        let first = card.natural_weapons.first();
        let stand_in = WeaponTypeCard { id: String::new(), name: String::new(), plural: String::new(), hands: 1, reach: Reach::Short, channels: first.map(|weapon| vec![weapon.channel]).unwrap_or_default(), identity: String::new(), basic_move: String::new(), moves: Vec::new(), first_floor: floor };
        for known in &fresh {
            self.importer.ability(known, &stand_in, true, patterns.get(known.id.as_str()).map_or(&[], Vec::as_slice), battle);
            battle.push('\n');
            let _ = writeln!(text, "    term \"ability\" {:?} {:?}", known.id, known.name);
        }
        // What it fights with. The card's power is "for its level" on 1 to 10 with 5
        // ordinary; the engine's natural weapons run 2 to 8 with 4 ordinary, and a
        // creature's blows start from -50 accuracy as the first floor's do.
        let mut taken: Vec<String> = Vec::new();
        let (mut natural, mut carried) = (Vec::new(), Vec::new());
        for (index, weapon) in card.natural_weapons.iter().enumerate() {
            let kind = self.types.iter().copied().find(|kind| kind.id == weapon.weapon_type);
            let moves: Vec<&MoveCard> = kind.map(|kind| kind.moves.iter().filter_map(|id| self.importer.moves.iter().copied().find(|known| known.id == *id)).collect()).unwrap_or_default();
            let in_hand = matches!(weapon.weapon_type.as_str(), "sword" | "spear" | "hammer" | "knife") || kind.is_some_and(|kind| held(kind, &moves));
            let power = (u32::from(weapon.power) * 4 + 2) / 5;
            let penetration = if weapon.penetration > 0 { format!(" penetration={}", weapon.penetration) } else { String::new() };
            let grants: String = if index == 0 { mine.iter().map(|known| format!("        grants {:?}\n", known.id)).collect() } else { String::new() };
            if in_hand {
                let (hands, block) = kind.map_or((1, 6), |kind| (kind.hands, if kind.hands == 2 { 5 } else { 6 }));
                let _ = write!(battle, "    equipment {:?} slot=\"main-hand\" integrity=100{} {{\n        weapon family={:?} power={} channel={:?}{penetration} hands={hands} block={block}\n        modifier stat=\"accuracy\" kind=\"flat\" amount={}\n{grants}    }}\n\n", weapon.id, self.turner(&weapon.weapon_type), weapon.weapon_type, power.clamp(2, 8), channel(weapon.channel), -50 + i32::from(weapon.accuracy));
                carried.push(weapon.id.clone());
            } else {
                let Some(slot) = self.mount(&card.body, &weapon.weapon_type, &taken) else {
                    self.importer.notes.push(format!("creature {}: its body has nowhere left to carry {}; left out", card.id, weapon.id));
                    continue;
                };
                let _ = write!(battle, "    equipment {:?} slot={slot:?} natural=#true {{\n        weapon family={:?} power={} channel={:?}{penetration} hands=0\n        modifier stat=\"accuracy\" kind=\"flat\" amount={}\n{grants}    }}\n\n", weapon.id, weapon.weapon_type, power.clamp(2, 8), channel(weapon.channel), -50 + i32::from(weapon.accuracy));
                taken.push(slot);
                natural.push(weapon.id.clone());
            }
            let _ = writeln!(text, "    term \"equipment\" {:?} {:?}", weapon.id, weapon.name);
        }
        // Its own hide, if it wears nothing: armor it is born in, over the whole of it.
        if let Some(hide) = card.hide.filter(|_| card.wears.is_empty()) && [hide.slash, hide.pierce, hide.blunt, hide.fire].iter().any(|value| *value > 0) && self.slots(&card.body).iter().any(|slot| slot == "hide") {
            let id = format!("{}-hide", card.id);
            let _ = write!(battle, "    equipment {id:?} slot=\"hide\" natural=#true {{\n        armor layer=1 {{\n            covers \"vital\" 900\n            covers \"limb\" 700\n");
            protection(battle, "            ", &hide);
            battle.push_str("        }\n    }\n\n");
            natural.push(id);
        }
        for id in &card.wears { if !carried.contains(id) { carried.push(id.clone()); } }
        let humanoid = matches!(card.body.as_str(), "humanoid" | "giant");
        let role = format!("{:?}", card.role).to_lowercase();
        let mirrors = if boss&&!mirror_monster { String::new() } else { format!(" mirrors-monster={:?}", card.name) };
        let _ = writeln!(battle, "    // {}", card.tell);
        // What it is to someone afraid of such things comes first, then what it is built like.
        let kinds: String = self.kinds.get(card.id.as_str()).into_iter().flat_map(|kinds| kinds.iter()).filter(|kind| **kind != card.body).map(|kind| format!("{kind} ")).collect();
        let force = measure.map_or(String::new(), |measure| format!(" damage-scale={}", measure.force));
        let bulk = measure.map_or(card.bulk, |measure| card.bulk * measure.bulk / 1000);
        let _ = writeln!(battle, "    species {:?} body={:?} doctrine={:?}{force} bulk={bulk} tags={:?}{mirrors} {{", card.id, card.body, card.behavior.doctrine, format!("{kinds}{}{} {role}", card.body, if boss { " boss" } else { "" }));
        let own = card.attributes;
        let experience = measure.map_or(u32::from(own.experience), |measure| measure.experience);
        for (name, value) in [("might", u32::from(own.might)), ("agility", u32::from(own.agility)), ("endurance", u32::from(own.endurance)), ("perception", u32::from(own.perception)), ("experience", experience), ("will", u32::from(own.will))] {
            let _ = writeln!(battle, "        attribute {name:?} {value}");
        }
        let _ = writeln!(battle, "        gauges \"blood\" \"stamina\" \"shock\" \"poise\"");
        if let Some(budget) = budget {
            let (scale, staying) = (budget.vitality, measure.map_or(1, |measure| measure.staying));
            let _ = writeln!(battle, "        scale \"vitality\" {}\n        scale \"blood\" {}\n        scale \"shock\" {}\n        scale \"poise\" {}", scale * staying, scale * 3 / 4 * staying, scale / 2 * staying, scale / 2 * staying);
        }
        for id in &natural { let _ = writeln!(battle, "        natural {id:?}"); }
        if humanoid && carried.iter().all(|id| self.importer.have.has(Kind::Armor, id) || card.wears.contains(id)) { let _ = writeln!(battle, "        natural \"fists\""); }
        for id in &carried { let _ = writeln!(battle, "        carries {id:?}"); }
        let _ = writeln!(battle, "        ability \"advance\"");
        if humanoid { let _ = writeln!(battle, "        ability \"guard\""); }
        let _ = writeln!(battle, "    }}");
        let _ = writeln!(text, "    term \"species\" {:?} {:?} plural={:?}", card.id, card.name.to_lowercase(), card.plural.to_lowercase());
        if !card.resists.is_empty() || !card.weak_to.is_empty() { self.importer.notes.push(format!("creature {}: what it resists and is weak to is not carried over; give its hide or armor the difference", card.id)); }
        for part in card.breakable.iter().filter(|part| part.drop.is_some() && !boss) { self.importer.notes.push(format!("creature {}: its {} key needs a matching broken-part source in the floor's world content", card.id, part.part)); }
    }

    pub(crate) fn bestiary(&mut self, floor: u8, card: &'a MonsterCard) -> Written {
        let (mut world, mut battle, mut text) = (String::new(), String::new(), String::new());
        self.creature(card, floor, None, None, &BTreeMap::new(), false, &mut world, &mut battle, &mut text);
        Written { path: format!("floors/{floor}/bestiary/{}.kdl", card.id), text: format!("{MARK}\n// {}. {}\n\nworld {{\n{world}}}\n\nbattle {{\n{battle}}}\n\ntext {{\n{text}}}\n", card.name, card.lore) }
    }

    /// A boss as the three packs hold it. `lord` is the one whose fall completes the
    /// floor; any other is a field boss, written in a file of its own.
    pub(crate) fn boss(&mut self, floor: u8, card: &'a BossCard, fallback: Option<&'a MonsterCard>, lord: bool) -> Written {
        let (mut world, mut battle, mut text) = (String::new(), String::new(), String::new());
        let creature = &card.creature;
        let budget = crate::frontier_scale::boss_budget(floor, lord, creature.world.hp, creature.level);
        // The world knows patterns by name, and two bosses may not share one: a name already
        // taken is told apart by whose it is.
        let mut own = |pattern: &str| if self.written.insert(format!("pattern:{pattern}")) { pattern.to_owned() } else { format!("{pattern} ({})", card.title) };
        let named: Vec<String> = card.phases.iter().map(|phase| phase.pattern.as_str()).chain([card.rumor.believed.as_str()]).map(&mut own).collect();
        let patterns: Vec<&str> = named.iter().map(String::as_str).collect();
        let mut seen = BTreeSet::new();
        for pattern in patterns.iter().filter(|pattern| seen.insert(**pattern)) { let _ = writeln!(world, "    pattern {pattern:?} {{\n    }}\n"); }
        let sentinel = card.phases.iter().find_map(|phase| phase.adds.first().map(|adds| adds.monster.as_str())).or(fallback.map(|monster| monster.id.as_str())).or(Some(creature.id.as_str()));
        let mirror_monster = fallback.is_none() && card.phases.iter().all(|phase| phase.adds.is_empty());
        if mirror_monster { let _ = writeln!(world, "    monster {:?} {{\n        level {}\n        col-min 0\n        col-max 0\n    }}\n", creature.name, creature.level); }
        let _ = writeln!(world, "    boss {:?} {{\n        location {:?}", card.title, self.names.of(&[Kind::Zone], &card.room));
        let sentinel_name=if mirror_monster {creature.name.clone()} else {self.names.of(&[Kind::Monster],sentinel.expect("a boss has a sentinel"))};
        let _ = writeln!(world, "        sentinel {sentinel_name:?}");
        let power = u32::from(card.recommended_party) * u32::from(card.recommended_level) * 20;
        let pay = if crate::frontier_scale::LADDER_FLOORS.contains(&floor) { crate::frontier_scale::boss_pay(floor, lord, self.tuning.expect("a ladder floor's boss is paid over the tree's tuning")) } else { None };
        let (xp, col) = pay.map_or((UNTUNED_BOSS_XP, power * 4), |pay| (pay.xp, pay.col));
        let _ = writeln!(world, "        reward {:?}\n        recommended-power {power}\n        xp {xp}\n        col {col}", self.names.of(&[Kind::Weapon, Kind::Armor, Kind::Item], &card.reward));
        let _ = writeln!(world, "        raid-min-level {}\n        raid-min-size {}", crate::frontier_scale::raid_min_level(floor, creature.level, card.recommended_level, lord), crate::frontier_scale::boss_raid_min_size(floor, lord));
        for (index, phase) in card.phases.iter().enumerate() {
            let next = card.phases.get(index + 1).map_or(0, |next| u32::from(next.below));
            let hp = budget.hit_points * (u32::from(phase.below) - next) / 1000;
            let _ = writeln!(world, "        phase {} below-hp={} pattern={:?} hp={}", index + 1, phase.below, patterns[index], hp.max(1));
        }
        let _ = writeln!(world, "    }}");
        let mut tagged: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let phase_moves = card.phases.iter().map(|phase| phase.moves.as_slice()).chain([card.rumor.moves.as_slice()]);
        for (moves, pattern) in phase_moves.zip(&patterns) {
            for id in moves { tagged.entry(id.as_str()).or_default().push(crate::cards::slug(pattern)); }
        }
        let measure = if lord { crate::frontier_scale::lord_measure(floor, creature.level) } else { None };
        self.creature(creature, floor, Some(budget), measure, &tagged, mirror_monster, &mut world, &mut battle, &mut text);
        // How it fights in each phase: its phase's techniques when it can, its plain blow when it cannot.
        for (index, phase) in card.phases.iter().enumerate() {
            let _ = write!(battle, "\n    // {}\n    doctrine \"{}-phase-{}\" {{\n        rule do=\"advance\" target=\"nearest\" when=\"not(in-range(engaged))\"\n", phase.behavior, card.id, index + 1);
            let mut ordered: Vec<&MoveCard> = phase.moves.iter().filter_map(|id| self.importer.moves.iter().copied().find(|known| known.id == *id)).collect();
            ordered.sort_by_key(|known| std::cmp::Reverse(known.damage));
            for known in ordered.iter().filter(|known| !matches!(known.kind, MoveKind::Basic | MoveKind::Defensive)) {
                let target = if known.area { String::new() } else { " target=\"highest(threat)\"".to_owned() };
                let _ = writeln!(battle, "        rule do={:?}{target}", known.id);
            }
            let _ = write!(battle, "        rule do=\"tag:basic\" target=\"highest(threat)\"\n        utility damage=1000 defense={} mobility=300 idle=10\n        boldness 1000\n    }}\n", if index == 0 { 400 } else { 200 });
        }
        let guard = format!(" sentinel={:?}", sentinel.expect("a boss has a sentinel"));
        let _ = writeln!(battle, "\n    boss mirrors-boss={:?} species={:?}{guard} {{", card.title, creature.id);
        for (index, phase) in card.phases.iter().enumerate() {
            let status = phase.status.as_ref().map(|status| format!(" status={status:?}")).unwrap_or_default();
            let ground = phase.ground.map(|ground| format!(" ground=\"{}\"", match ground { BattleGround::Soft => "soft", BattleGround::Dim => "dim" })).unwrap_or_default();
            let _ = writeln!(battle, "        phase below={} doctrine=\"{}-phase-{}\"{status}{ground} {{", phase.below, card.id, index + 1);
            for adds in &phase.adds {
                let per = if adds.per_raiders > 0 { format!(" per={}", adds.per_raiders) } else { String::new() };
                let _ = writeln!(battle, "            reinforcement species={:?} count={}{}", adds.monster, adds.count, per);
            }
            let _ = writeln!(battle, "        }}");
        }
        for pattern in patterns.iter().filter(|pattern| seen.remove(**pattern)) { let _ = writeln!(battle, "        pattern {pattern:?} tag={:?}", crate::cards::slug(pattern)); }
        for part in &creature.breakable { if let Some(drop) = &part.drop { let _ = writeln!(battle, "        drop part={:?} item={:?}", part.part, self.names.of(&[Kind::Item], drop)); } }
        let _ = writeln!(battle, "    }}");
        let carried = |slug: &str| battle.lines().filter(|line| line.trim_start().starts_with("ability ")).filter_map(|line| line.split("tags=\"").nth(1)).any(|tags| tags.split('"').next().unwrap_or_default().split(' ').any(|tag| tag == slug));
        for pattern in patterns.iter().filter(|pattern| !carried(&crate::cards::slug(pattern))) { self.importer.notes.push(format!("boss {}: no technique written in its file carries the tag of the pattern {pattern}, so a briefing about it teaches nothing; the techniques its phases share with another creature are written with that creature", card.id)); }
        let (file, what) = if lord { ("boss.kdl", format!("lord of floor {floor}")) } else { ("field-boss.kdl", format!("the field boss of floor {floor}, whose fall opens the way into its labyrinth")) };
        Written { path: format!("floors/{floor}/{file}"), text: format!("{MARK}\n// {}, {what}. {}\n\nworld {{\n{world}}}\n\nbattle {{\n{battle}}}\n\ntext {{\n{text}}}\n", card.title, creature.lore) }
    }

    fn world(&mut self, number: u8, floor: &Floor<'a>, below: Option<String>, levels: &[&'a LevelCard], prior_ways: &[(String, String, String)]) -> Written {
        let mut out = String::new();
        let level = |id: &str| levels.iter().position(|level| level.id == id);
        for zone in floor.zones.iter().filter(|zone| level(&zone.id).is_none()) {
            let _ = writeln!(out, "// {}\nlocation {:?} {{\n    kind {:?}\n    safe #{}\n    level-min {}\n    level-max {}", zone.description, zone.name, place(zone.kind), zone.safe, zone.level_min, zone.level_max);
            if zone.hidden { let _ = writeln!(out, "    hidden #true"); }
            let wild = !zone.safe && !zone.encounters.is_empty();
            let (pool, respawn) = if !wild { (0, 0) } else if level(&zone.id).is_some() { (24, 6) } else { (60, 15) };
            let ladder_inn_price = zone.inn_price.map_or(0, |price| a2_content::ladder::rung(number).map_or(price, |rung| rung.bed_price));
            let _ = writeln!(out, "    inn-price {}\n    encounters-per-hour {}\n    spawn-pool {pool}\n    respawn-per-hour {respawn}", ladder_inn_price, zone.encounters_per_hour);
            match &zone.tavern_sessions {
                Some(sessions) => for session in sessions { let _ = writeln!(out, "    tavern-session {} {}", session.opens_at, session.closes_at); },
                None if zone.safe && zone.inn_price.is_some() => { let _ = writeln!(out, "    tavern-session 720 780\n    tavern-session 1140 1260\n    tavern-session 1260 1380"); }
                None => {}
            }
            if wild { let _ = writeln!(out, "    encounter-table {:?}", zone.name); }
            let _ = writeln!(out, "}}\n");
        }
        let mut route = 0;
        let mut entrance_written = false;
        for (pair, minutes, barred_by) in ways(&floor.zones) {
            let hidden = floor.zones.iter().any(|other| (other.id == pair.0 || other.id == pair.1) && other.hidden);
            let from = self.names.of(&[Kind::Zone], pair.0);
            let to = self.names.of(&[Kind::Zone], pair.1);
            let existing = prior_ways.iter().find(|(_, known_from, known_to)| (known_from == &from && known_to == &to) || (known_from == &to && known_to == &from)).map(|(name, _, _)| name.clone());
            let (name, hidden) = match crate::import_frontier::way(levels, pair.0, pair.1, barred_by.is_some()) {
                Some(crate::import_frontier::Way::Door) => match existing {
                    Some(name) => { entrance_written = true; (name, hidden) }
                    None if !entrance_written => { entrance_written = true; (crate::import_frontier::door(number), hidden) }
                    None => { route += 1; (format!("floor-{number}-route-{}", route - 1), hidden) }
                },
                Some(crate::import_frontier::Way::Stair) => continue,
                Some(crate::import_frontier::Way::External) => match existing {
                    Some(name) => (name, hidden),
                    None => { route += 1; (format!("floor-{number}-route-{}", route - 1), hidden) }
                },
                None => match existing {
                    Some(name) => (name, hidden),
                    None => { route += 1; (format!("floor-{number}-route-{}", route - 1), hidden) }
                }
            };
            let barred = barred_by.map(|boss| format!("    barred-by {:?}\n", self.names.of(&[Kind::Boss], boss))).unwrap_or_default();
            let _ = writeln!(out, "edge {name:?} {{\n    from {from:?}\n    to {to:?}\n    minutes {minutes}\n    hidden #{hidden}\n    encounter-rate 0\n{barred}}}\n");
        }
        if let (Some(below), Some(town)) = (below, floor.card.and_then(|card| card.towns.first())) {
            let _ = writeln!(out, "edge \"floor-{number}-stair\" {{\n    from {below:?}\n    to {:?}\n    minutes 30\n    hidden #false\n    encounter-rate 0\n}}\n", self.names.of(&[Kind::Zone], town));
        }
        for vendor in &floor.vendors {
            let _ = writeln!(out, "vendor {:?} {{\n    location {:?}\n    smith #{}", vendor.id, self.names.of(&[Kind::Zone], &vendor.zone), vendor.kind == VendorKind::Smith);
            for stock in &vendor.stock { let _ = writeln!(out, "    stock {:?} price={}", self.names.of(&[Kind::Weapon, Kind::Armor, Kind::Item], &stock.sells), stock.price); }
            let _ = writeln!(out, "}}\n");
        }
        for zone in floor.zones.iter().filter(|zone| level(&zone.id).is_none() && !zone.safe && !zone.encounters.is_empty()) {
            let names = &self.names;
            crate::import_frontier::groups(&mut out, &zone.name, &zone.encounters, |id| names.of(&[Kind::Monster], id), &mut self.importer.notes);
        }
        let about = floor.card.map_or(String::new(), |card| format!("// {}: {}\n// {}\n", card.name, card.theme.environment, card.summary));
        Written { path: format!("floors/{number}/world.kdl"), text: format!("pack \"world\"\n\n{MARK}\n{about}\n{out}") }
    }

    /// What can be owned: the world's item, and for what is carried into a fight, the
    /// piece it is there and what it is called.
    fn gear(&mut self, number: u8, floor: &Floor<'a>, alone: bool) -> Written {
        if number > 10 && !alone {
            let equipment = Floor { weapons: floor.weapons.clone(), armor: floor.armor.clone(), ..Floor::default() };
            return self.owned(&equipment, format!("floors/{number}/gear.kdl"), &format!("The weapons and armor of floor {number}: the world's items, and for what is carried into a\n// fight, the piece it is there and what it is called."));
        }
        let (file, what) = if alone { ("gear", format!("The weapons and armor of floor {number}")) } else { ("items", format!("What can be owned on floor {number}")) };
        self.owned(floor, format!("floors/{number}/{file}.kdl"), &format!("{what}: the world's items, and for what is carried into a\n// fight, the piece it is there and what it is called."))
    }

    /// The things of `floor` that can be owned, as the file at `path`.
    pub(crate) fn owned(&mut self, floor: &Floor<'a>, path: String, about: &str) -> Written {
        let (mut world, mut battle, mut text) = (String::new(), String::new(), String::new());
        for item in &floor.items {
            // A trophy is taken from one creature and nothing stands in for it, which is what
            // the world calls a key: a recipe asks for it by name and it is never stock.
            let (kind, heal) = match (&item.kind, &item.effect) { (ItemKind::Consumable, Some(ItemUse::Heal { amount })) => ("consumable", Some(*amount)), (ItemKind::Trophy, _) => ("key", None), _ => ("material", None) };
            let _ = writeln!(world, "    // {}\n    item {:?} {{\n        rarity {:?}\n        kind {kind:?}", item.used_for, item.name, rarity(item.rarity));
            let _ = writeln!(world, "        buy-price {}\n        sell-price {}\n    }}\n", item.buy_price.unwrap_or(0), item.sell_price);
            // A floor's healing draught is a quick draught of the apothecary's shelf.
            if let Some(heal) = heal { let _ = writeln!(world, "    remedy {:?} {{\n        kind \"quick-draught\"\n        heals {heal}\n    }}\n", item.name); }
            if heal.is_some() { let _ = writeln!(battle, "    item {:?} ability=\"drink-draught\" mirrors-item={:?}", item.id, item.name); }
            if item.kind == ItemKind::Consumable && heal.is_none() { self.importer.notes.push(format!("item {}: what it does when used is not carried over; only a draught that heals is a consumable to the world yet, so it is carried as a material", item.id)); }
        }
        for weapon in &floor.weapons {
            // The world's attack number follows the tier as the first floor's does: 22 at tier 1, 8 more a tier.
            let _ = writeln!(world, "    // {}\n    item {:?} {{\n        rarity {:?}\n        kind \"weapon\"\n        weapon-type {:?}\n        attack {}\n        per-plus 4\n        max-plus {}\n        durability {}\n        buy-price {}\n        sell-price {}\n    }}\n", weapon.flavor, weapon.name, rarity(weapon.rarity), weapon.weapon_type, 14 + 8 * u32::from(weapon.power), weapon.upgrade_cap, weapon.durability, weapon.buy_price.unwrap_or(0), weapon.sell_price);
            let kind = self.types.iter().copied().find(|kind| kind.id == weapon.weapon_type);
            let moves: Vec<&MoveCard> = kind.map(|kind| kind.moves.iter().filter_map(|id| self.importer.moves.iter().copied().find(|known| known.id == *id)).collect()).unwrap_or_default();
            // In a fight a tier is two points of power, around what the plain weapon of its type has.
            let base = kind.map_or(14, |kind| stock_power(kind, &moves));
            let power = (base + 2 * u32::from(weapon.power)).saturating_sub(5);
            let (reach, hands, block) = kind.map_or((0, 1, 7), |kind| (u8::from(kind.reach == Reach::Long), kind.hands, match kind.reach { Reach::Short => 4, Reach::Medium => 7, Reach::Long => 5 }));
            let _ = write!(battle, "\n    equipment {:?} slot=\"main-hand\" integrity={} encumbrance={}{} mirrors-item={:?} {{\n        weapon family={:?} power={power} channel={:?} penetration={} reach={reach} hands={hands} block={block}\n", weapon.id, weapon.durability, weapon.encumbrance, self.turner(&weapon.weapon_type), weapon.name, weapon.weapon_type, channel(weapon.channel), weapon.penetration);
            if weapon.accuracy != 0 { let _ = writeln!(battle, "        modifier stat=\"accuracy\" kind=\"flat\" amount={}", weapon.accuracy); }
            battle.push_str("    }\n");
            let _ = writeln!(text, "    term \"equipment\" {:?} {:?}", weapon.id, weapon.name);
        }
        for armor in &floor.armor {
            let best = [armor.protection.slash, armor.protection.pierce, armor.protection.blunt].into_iter().max().unwrap_or(0);
            let (slot, covers): (&str, &[(&str, u16)]) = match armor.slot {
                ArmorSlot::Head => ("head", &[("head", 1000)]), ArmorSlot::Torso | ArmorSlot::OuterTorso => ("torso", &[("torso", 1000)]), ArmorSlot::Arms => ("arms", &[("arm", 1000)]),
                ArmorSlot::Legs => ("legs", &[("leg", 1000)]), ArmorSlot::Shield => ("off-hand", &[("arm", 500), ("torso", 400)]), ArmorSlot::Cloak => ("torso", &[("torso", 700), ("arm", 400)]),
            };
            let _ = writeln!(world, "    // {}\n    item {:?} {{\n        rarity {:?}\n        kind \"armor\"\n        armor-slot {:?}\n        defense {}\n        durability {}\n        buy-price {}\n        sell-price {}\n    }}\n", armor.flavor, armor.name, rarity(armor.rarity), if slot=="off-hand" {"shield"}else{slot}, 3 * u32::from(best), armor.durability, armor.buy_price.unwrap_or(0), armor.sell_price);
            let layer = if armor.slot == ArmorSlot::OuterTorso { 2 } else { match armor.class { ArmorClass::Cloth | ArmorClass::Leather | ArmorClass::Hide | ArmorClass::Wood => 1, ArmorClass::Mail | ArmorClass::Scale => 2, ArmorClass::Plate => 3 } };
            let _ = write!(battle, "\n    equipment {:?} slot={slot:?} integrity={} encumbrance={} mirrors-item={:?} {{\n        armor layer={layer} {{\n", armor.id, armor.durability.max(1), armor.encumbrance, armor.name);
            for (tag, share) in covers { let _ = writeln!(battle, "            covers {tag:?} {}", u32::from(*share) * u32::from(armor.coverage) / 1000); }
            protection(&mut battle, "            ", &armor.protection);
            battle.push_str("        }\n    }\n");
            let _ = writeln!(text, "    term \"equipment\" {:?} {:?}", armor.id, armor.name);
        }
        Written { path, text: format!("{MARK}\n// {about}\n\nworld {{\n{world}}}\n\nbattle {{{battle}}}\n\ntext {{\n{text}}}\n") }
    }

    fn quests(&mut self, number: u8, floor: &Floor<'a>) -> Option<Written> {
        let mut out = String::new();
        for quest in &floor.quests {
            let (Some(need), Some(reward)) = (quest.needs.first(), quest.reward_item.as_ref()) else {
                self.importer.notes.push(format!("quest {}: the world's quests ask for one thing and give one thing; this one lacks {} and is left out", quest.id, if quest.needs.is_empty() { "something to bring" } else { "an item to give" }));
                continue;
            };
            if quest.needs.len() > 1 { self.importer.notes.push(format!("quest {}: asks for {} things; only the first is carried over", quest.id, quest.needs.len())); }
            let _ = writeln!(out, "// {}\nquest {:?} {{\n    location {:?}\n    needs {:?}\n    quantity {}\n    reward {:?}\n}}\n", quest.summary, quest.name, self.names.of(&[Kind::Zone], &quest.giver), self.names.of(&[Kind::Item], &need.item), need.quantity, self.names.of(&[Kind::Weapon, Kind::Armor, Kind::Item], reward));
        }
        (!out.is_empty()).then(|| Written { path: format!("floors/{number}/quests.kdl"), text: format!("pack \"world\"\n\n{MARK}\n\n{out}") })
    }
}

/// Writes every floor a pack describes whole (with its `floor` card). A part that only
/// adds to a floor the tree already has by hand is named in the notes and left for a
/// person: what it adds has to be weighed against a floor that is already tuned.
#[allow(clippy::too_many_arguments)]
pub(crate) fn floors<'a>(parts: &'a [PackPart], frontier: &'a crate::import_frontier::Rewrites<'a>, importer: &mut Importer<'a>, types: &[&'a WeaponTypeCard], plans: &[&'a BodyPlanCard], owned: &BTreeSet<&'a str>, shared: &BTreeSet<&'a str>, files: &mut Vec<Written>) {
    let mut by_floor: BTreeMap<u8, Floor<'a>> = BTreeMap::new();
    let mut names: BTreeMap<(Kind, &'a str), &'a str> = BTreeMap::new();
    for card in parts.iter().flat_map(|part| &part.cards) {
        match card {
            Card::Floor(card) => by_floor.entry(card.floor).or_default().card = Some(card),
            Card::Zone(card) => { names.insert((Kind::Zone, &card.id), &card.name); by_floor.entry(card.floor).or_default().zones.push(card); }
            Card::Monster(card) => { names.insert((Kind::Monster, &card.id), &card.name); by_floor.entry(card.floor).or_default().monsters.push(card); }
            Card::Boss(card) => { names.insert((Kind::Boss, &card.id), &card.title); by_floor.entry(card.floor).or_default().bosses.push(card); }
            Card::Weapon(card) => { names.insert((Kind::Weapon, &card.id), &card.name); by_floor.entry(card.floor).or_default().weapons.push(card); }
            Card::Armor(card) => { names.insert((Kind::Armor, &card.id), &card.name); by_floor.entry(card.floor).or_default().armor.push(card); }
            Card::Item(card) => { names.insert((Kind::Item, &card.id), &card.name); by_floor.entry(card.floor).or_default().items.push(card); }
            Card::Quest(card) => by_floor.entry(card.floor).or_default().quests.push(card),
            Card::Vendor(card) => by_floor.entry(card.floor).or_default().vendors.push(card),
            Card::WeaponType(_) | Card::Move(_) | Card::Status(_) | Card::BodyPlan(_) => {}
        }
    }
    // The world's attack and defense on a card are accepted as received but nothing in the world reads them; saying so keeps a pack's writer from tuning them.
    if by_floor.values().filter(|floor| floor.card.is_some()).flat_map(|floor| &floor.monsters).any(|monster| monster.world.attack > 0 || monster.world.defense > 0) {
        importer.notes.push("monster cards: the world's attack and defense are not used; the world's hit points only set how much more killing a floor lord takes and how its phases divide it".to_owned());
    }
    let have = importer.have;
    // What a frontier pack brings is named as it names it, whichever floor it is of.
    for (kind, id, name) in frontier.names() { names.entry((kind, id)).or_insert(name); }
    let mut writer = Writer { importer, names: Names { names, have }, types, plans, owned, shared, written: BTreeSet::new(), kinds: frontier.kinds(), tuning: frontier.world.map(|world| &world.tuning) };
    // The room a floor's stair is climbed from: the boss room of the floor below.
    let mut below: Option<String> = have.entries.get(&Kind::Boss).and_then(|_| have.entries.get(&Kind::Zone)).and_then(|zones| zones.iter().find(|(id, _)| id.contains("chamber")).map(|(_, name)| name.clone()));
    for (number, floor) in &by_floor {
        let alone = crate::frontier::alone(*number, parts);
        if floor.card.is_none() && !alone {
            let count = floor.monsters.len() + floor.weapons.len() + floor.armor.len() + floor.items.len() + floor.quests.len() + floor.vendors.len() + floor.zones.len();
            writer.importer.notes.push(format!("floor {number}: {count} cards add to a floor the tree already has; they are not imported, because a tuned floor is changed by hand"));
            continue;
        }
        let more = frontier.floors.get(number);
        let levels: &[&LevelCard] = more.map_or(&[], |more| &more.levels[..]);
        files.push(writer.world(*number, floor, below.take(), levels, &frontier.ways));
        files.push(writer.gear(*number, floor, alone));
        files.extend(writer.quests(*number, floor));
        for monster in &floor.monsters { files.push(writer.bestiary(*number, monster)); }
        let fallback = floor.monsters.first().copied();
        // The floor's own boss is the one its card names, or the only one it has.
        let lord_level = crate::frontier_scale::bounds(*number).map(|bounds| bounds.lord_level.0);
        let lord = |boss: &BossCard| match floor.card { Some(card) => boss.id == card.boss || floor.bosses.len() == 1, None => Some(boss.creature.level) == lord_level };
        for boss in &floor.bosses { files.push(writer.boss(*number, boss, fallback, lord(boss))); }
        below = floor.bosses.iter().copied().find(|boss| lord(boss)).map(|boss| writer.names.of(&[Kind::Zone], &boss.room));
        if let Some(more) = more {
            let final_boss = floor.card.and_then(|card| floor.bosses.iter().find(|boss| boss.id == card.boss)).or_else(|| floor.bosses.iter().max_by_key(|boss| boss.creature.level));
            let final_room = final_boss.map(|boss| writer.names.of(&[Kind::Zone], &boss.room));
            crate::import_frontier::floor(&mut writer, frontier, *number, more, true, final_room, files);
            if alone { files.extend(crate::import_frontier::stock(&writer, *number, more)); }
        }
    }
    // A floor the tree keeps by hand gets what stands by itself, and the rest only when asked.
    for (number, more) in frontier.floors.iter().filter(|(number, _)| by_floor.get(number).is_none_or(|floor| floor.card.is_none()) && !crate::frontier::alone(**number, parts)) {
        crate::import_frontier::floor(&mut writer, frontier, *number, more, false, None, files);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imported_armor_slots_from_floor_cards_survive_pack_loading_and_match_battle() {
        let mut cards=Vec::new();
        let have=crate::cards::Inventory::default();let engine=crate::import::Engine {slots:Vec::new(),bodies:Vec::new()};
        let mut importer=Importer {have:&have,engine:&engine,moves:Vec::new(),statuses:Vec::new(),cues:BTreeSet::new(),notes:Vec::new(),removes:Vec::new()};
        let empty=BTreeSet::new();
        let mut writer=Writer {importer:&mut importer,names:Names {names:BTreeMap::new(),have:&have},types:&[],plans:&[],owned:&empty,shared:&empty,written:BTreeSet::new(),kinds:HashMap::new(),tuning:None};
        let mut expected=Vec::new();
        for (index,(slot,world_slot)) in [(ArmorSlot::Head,a2_content::ArmorSlot::Head),(ArmorSlot::Torso,a2_content::ArmorSlot::Torso),(ArmorSlot::OuterTorso,a2_content::ArmorSlot::Torso),(ArmorSlot::Arms,a2_content::ArmorSlot::Arms),(ArmorSlot::Legs,a2_content::ArmorSlot::Legs),(ArmorSlot::Shield,a2_content::ArmorSlot::Shield),(ArmorSlot::Cloak,a2_content::ArmorSlot::Torso)].into_iter().enumerate() {
            let class = if slot == ArmorSlot::OuterTorso { ArmorClass::Cloth } else { ArmorClass::Mail };
            let card=ArmorCard {id:format!("imported-floor-{index}"),name:format!("Imported floor {index}"),floor:1,rarity:Rarity::Common,slot,class,protection:Protection {slash:6,pierce:3,blunt:3,fire:1},coverage:800,encumbrance:1,durability:100,buy_price:None,sell_price:0,sources:Vec::new(),flavor:String::new()};
            expected.push((card.name.clone(),world_slot));cards.push(card);
        }
        let floor=Floor {armor:cards.iter().collect(),..Floor::default()};
        let file=writer.owned(&floor,"unused.kdl".into(),"Imported armor");
        assert!(file.text.contains("equipment \"imported-floor-2\" slot=\"torso\" integrity=100 encumbrance=1 mirrors-item=\"Imported floor 2\" {\n        armor layer=2 {\n            covers \"torso\" 800"));
        crate::import::tests::check_imported_armor_slots("floor-armor-slots",file,&expected);
    }

    #[test]
    fn imported_zone_cards_keep_custom_tavern_hours() {
        let have = crate::cards::Inventory::default();
        let engine = crate::import::Engine { slots: Vec::new(), bodies: Vec::new() };
        let mut importer = Importer { have: &have, engine: &engine, moves: Vec::new(), statuses: Vec::new(), cues: BTreeSet::new(), notes: Vec::new(), removes: Vec::new() };
        let empty = BTreeSet::new();
        let zone = ZoneCard {
            id: "the-still-room".into(), floor: 92, name: "The Still-Room".into(), kind: ZoneKind::Town, safe: true, hidden: false,
            level_min: 96, level_max: 97, description: "The Court stands behind the Wall Door.".into(), connects: Vec::new(), encounters: Vec::new(),
            encounters_per_hour: 0, inn_price: Some(900_000), tavern_sessions: Some(vec![
                crate::cards::TavernSession { opens_at: 450, closes_at: 540 },
                crate::cards::TavernSession { opens_at: 1050, closes_at: 1230 },
            ]),
        };
        let floor = Floor { zones: vec![&zone], ..Floor::default() };
        let mut writer = Writer { importer: &mut importer, names: Names { names: BTreeMap::new(), have: &have }, types: &[], plans: &[], owned: &empty, shared: &empty, written: BTreeSet::new(), kinds: HashMap::new(), tuning: None };
        let text = writer.world(92, &floor, None, &[], &[]).text;
        assert!(text.contains("tavern-session 450 540"), "{text}");
        assert!(text.contains("tavern-session 1050 1230"), "{text}");
        assert!(!text.contains("tavern-session 720 780"), "{text}");
    }

    fn boss_written(floor: u8, level: u8, recommended: u8, lord: bool) -> String { boss_written_with_hp(floor, level, recommended, lord, None) }

    fn boss_written_with_hp(floor: u8, level: u8, recommended: u8, lord: bool, hp: Option<u32>) -> String {
        let text = std::fs::read_to_string(crate::import::tests::root().join("content/cards/pack-05/corrected/floor-10-bestiary.json")).unwrap();
        let part: crate::frontier::Part = serde_json::from_str(&text).unwrap();
        let Some(crate::frontier::Card::Boss(mut boss)) = part.cards.into_iter().find(|card| matches!(card, crate::frontier::Card::Boss(_))) else { panic!("floor 10 has a boss") };
        (boss.floor, boss.creature.level, boss.recommended_level) = (floor, level, recommended);
        if let Some(hp) = hp { boss.creature.world.hp = hp; }
        let have = crate::cards::Inventory::default();
        let engine = crate::import::Engine { slots: Vec::new(), bodies: Vec::new() };
        let mut importer = Importer { have: &have, engine: &engine, moves: Vec::new(), statuses: Vec::new(), cues: BTreeSet::new(), notes: Vec::new(), removes: Vec::new() };
        let empty = BTreeSet::new();
        let tuning = a2_content::TuningDef { xp_first_level: 1000, xp_growth: 1150, ..a2_content::TuningDef::default() };
        let mut writer = Writer { importer: &mut importer, names: Names { names: BTreeMap::new(), have: &have }, types: &[], plans: &[], owned: &empty, shared: &empty, written: BTreeSet::new(), kinds: HashMap::new(), tuning: Some(&tuning) };
        writer.boss(floor, &boss, None, lord).text
    }

    fn line_written(text: &str, word: &str) -> String {
        text.lines().find(|line| line.trim_start().starts_with(word)).unwrap_or_else(|| panic!("a boss file has {word}")).trim().to_owned()
    }

    #[test]
    fn imported_boss_phases_write_each_reinforcement_as_a_species_child() {
        let text=std::fs::read_to_string(crate::import::tests::root().join("content/cards/pack-05/corrected/floor-10-bestiary.json")).unwrap();
        let part:crate::frontier::Part=serde_json::from_str(&text).unwrap();
        let Some(crate::frontier::Card::Boss(mut boss))=part.cards.into_iter().find(|card|matches!(card,crate::frontier::Card::Boss(_))) else {panic!("floor 10 has a boss")};
        boss.phases[0].adds=["plough-team","bell-hound","hurdle-kobold"].into_iter().map(|monster|crate::cards::Reinforcement {monster:monster.into(),count:1,per_raiders:0}).collect();
        let have=crate::cards::Inventory::default();let engine=crate::import::Engine {slots:Vec::new(),bodies:Vec::new()};
        let mut importer=Importer {have:&have,engine:&engine,moves:Vec::new(),statuses:Vec::new(),cues:BTreeSet::new(),notes:Vec::new(),removes:Vec::new()};
        let empty=BTreeSet::new();let tuning=a2_content::TuningDef::default();
        let mut writer=Writer {importer:&mut importer,names:Names {names:BTreeMap::new(),have:&have},types:&[],plans:&[],owned:&empty,shared:&empty,written:BTreeSet::new(),kinds:HashMap::new(),tuning:Some(&tuning)};
        let text=writer.boss(10,&boss,None,true).text;
        for monster in ["plough-team","bell-hound","hurdle-kobold"] {assert!(text.contains(&format!("reinforcement species=\"{monster}\" count=1")));}
        assert!(text.contains("sentinel=\"plough-team\""));
    }

    #[test]
    fn imported_boss_phases_write_dim_ground() {
        let text = std::fs::read_to_string(crate::import::tests::root().join("content/cards/pack-05/corrected/floor-10-bestiary.json")).unwrap();
        let part: crate::frontier::Part = serde_json::from_str(&text).unwrap();
        let Some(crate::frontier::Card::Boss(mut boss)) = part.cards.into_iter().find(|card| matches!(card, crate::frontier::Card::Boss(_))) else { panic!("floor 10 has a boss") };
        boss.phases[0].ground = Some(BattleGround::Dim);
        let have = crate::cards::Inventory::default();
        let engine = crate::import::Engine { slots: Vec::new(), bodies: Vec::new() };
        let mut importer = Importer { have: &have, engine: &engine, moves: Vec::new(), statuses: Vec::new(), cues: BTreeSet::new(), notes: Vec::new(), removes: Vec::new() };
        let empty = BTreeSet::new();
        let tuning = a2_content::TuningDef::default();
        let mut writer = Writer { importer: &mut importer, names: Names { names: BTreeMap::new(), have: &have }, types: &[], plans: &[], owned: &empty, shared: &empty, written: BTreeSet::new(), kinds: HashMap::new(), tuning: Some(&tuning) };
        let text = writer.boss(10, &boss, None, true).text;
        assert!(text.contains("ground=\"dim\""), "{text}");
    }

    fn raid_min_level_written(floor: u8, level: u8, recommended: u8, lord: bool) -> String { line_written(&boss_written(floor, level, recommended, lord), "raid-min-level") }

    #[test]
    fn a_boss_of_a_ladder_floor_is_paid_by_the_ladder_and_one_of_the_first_ten_floors_as_before() {
        let (lord, field) = (boss_written(11, 12, 12, true), boss_written(11, 11, 12, false));
        let tuning = a2_content::TuningDef { xp_first_level: 1000, xp_growth: 1150, ..a2_content::TuningDef::default() };
        let (due_lord, due_field) = (crate::frontier_scale::boss_pay(11, true, &tuning).unwrap(), crate::frontier_scale::boss_pay(11, false, &tuning).unwrap());
        assert_eq!((line_written(&lord, "xp "), line_written(&lord, "col ")), (format!("xp {}", due_lord.xp), format!("col {}", due_lord.col)));
        assert_eq!((line_written(&field, "xp "), line_written(&field, "col ")), (format!("xp {}", due_field.xp), format!("col {}", due_field.col)));
        assert!(due_lord.col > 115_200 && due_field.col * 5 == due_lord.col * 2, "{due_lord:?} {due_field:?}");
        let old = boss_written(10, 11, 11, true);
        assert_eq!(line_written(&old, "xp "), "xp 2000");
        let power: u32 = line_written(&old, "recommended-power").trim_start_matches("recommended-power ").parse().unwrap();
        assert_eq!(line_written(&old, "col "), format!("col {}", power * 4));
    }

    #[test]
    fn a_boss_of_a_ladder_floor_asks_the_level_it_is_fought_at_of_a_raid() {
        assert_eq!(raid_min_level_written(11, 12, 12, true), "raid-min-level 12");
        assert_eq!(raid_min_level_written(11, 11, 12, false), "raid-min-level 11");
        assert_eq!(raid_min_level_written(100, 101, 101, true), "raid-min-level 101");
    }

    fn vitality_written(text: &str) -> u32 { line_written(text, "scale \"vitality\"").trim_start_matches("scale \"vitality\"").trim().parse().unwrap() }

    fn phase_hit_points_written(text: &str) -> Vec<u32> {
        text.lines().filter(|line| line.trim_start().starts_with("phase ") && line.contains(" below-hp=")).map(|line| line.rsplit("hp=").next().unwrap().trim().parse().unwrap()).collect()
    }

    #[test]
    fn a_boss_of_a_ladder_floor_is_as_hard_to_kill_as_the_tuned_floors_make_theirs() {
        let (lord, field) = (boss_written_with_hp(11, 12, 12, true, Some(5400)), boss_written_with_hp(11, 11, 12, false, Some(1920)));
        assert_eq!(vitality_written(&lord), 3 * 4687, "{lord}");
        assert_eq!(vitality_written(&field), 1136, "{field}");
        assert_eq!(phase_hit_points_written(&lord).iter().sum::<u32>(), 2700);
        assert_eq!(phase_hit_points_written(&field).iter().sum::<u32>(), 600);
        let old = boss_written_with_hp(10, 50, 48, true, Some(21000));
        assert_eq!(vitality_written(&old), 8750, "a floor of the first ten is written as before");
        assert_eq!(phase_hit_points_written(&old).iter().sum::<u32>(), 21000);
    }

    #[test]
    fn a_field_boss_admits_one_person_and_a_floor_boss_a_company_of_three_or_on_the_ladder_a_party_or_two() {
        for (floor, company) in [(10, 3), (11, 6), (24, 6), (25, 12), (50, 12)] {
            assert_eq!(line_written(&boss_written(floor, 12, 12, true), "raid-min-size"), format!("raid-min-size {company}"));
            assert_eq!(line_written(&boss_written(floor, 11, 12, false), "raid-min-size"), "raid-min-size 1");
        }
    }

    #[test]
    fn a_lord_of_the_ladder_has_the_measure_of_a_company_and_nobody_else_does() {
        for floor in [11, 24, 25, 100] {
            let (measure, text) = (crate::frontier_scale::lord_measure(floor, 30).unwrap(), boss_written(floor, 30, 30, true));
            assert_eq!(line_written(&text, "attribute \"experience\""), "attribute \"experience\" 117");
            assert!(text.contains(&format!(" damage-scale={} bulk=", measure.force)), "{text}");
        }
        for text in [boss_written(11, 30, 30, false), boss_written(10, 30, 30, true)] {
            assert!(!text.contains("damage-scale") && line_written(&text, "attribute \"experience\"") != "attribute \"experience\" 117", "{text}");
        }
    }

    #[test]
    fn a_boss_of_a_retired_floor_asks_what_it_always_did() {
        assert_eq!(raid_min_level_written(10, 50, 48, true), "raid-min-level 46");
        assert_eq!(raid_min_level_written(10, 48, 48, false), "raid-min-level 44");
    }

    #[test]
    fn a_floor_above_the_tenth_is_built_from_its_frontier_parts_alone_over_the_files_of_its_own() {
        let (dir, parts, frontier) = crate::import::tests::alone("alone-import");
        let (imported, kept) = crate::import::into(&dir, &parts, &frontier, &[], false).unwrap_or_else(|error| panic!("the import lands: {error}"));
        assert!(kept.iter().all(|path| !path.starts_with("floors/11/") && !path.starts_with("rules/")), "{kept:?}");
        let paths: Vec<&str> = imported.files.iter().map(|file| file.path.as_str()).filter(|path| path.starts_with("floors/11/")).collect();
        assert_eq!(paths, ["floors/11/bestiary/trembling-elk.kdl", "floors/11/boss.kdl", "floors/11/field-boss.kdl", "floors/11/gear.kdl", "floors/11/labyrinth.kdl", "floors/11/stock.kdl", "floors/11/world.kdl"]);
        assert!(dir.join("floors/11/town.kdl").is_file() && dir.join("rules/statuses/example-chilled.kdl").is_file(), "what is written by hand stays, and the shared part is written beside it");
        crate::import::tests::builds(&dir, "1 2 3 4 5 6 7 8 9 10 11");
        let world = a2_cardinal::compile(&dir).unwrap();
        let place = |name: &str| world.locations.iter().find(|def| def.name == name).unwrap_or_else(|| panic!("the place {name}")).id;
        let boss = |name: &str| world.bosses.iter().find(|def| def.name == name).unwrap_or_else(|| panic!("the boss {name}")).id;
        let tower = world.labyrinth(11).expect("floor 11 has a labyrinth");
        assert_eq!((tower.levels.len(), tower.levels[0].location, world.locations[tower.levels[0].location.index()].name.as_str()), (3, place("Labyrinth of the Elk King"), "Labyrinth of the Elk King"));
        let (lord, field) = (boss("Asterius the Elk King"), boss("Elk Warden"));
        assert_eq!((world.floors.iter().find(|floor| floor.number == 11).unwrap().boss, world.bars(field), world.bars(lord)), (Some(lord), Some(tower.entrance), None));
        assert_eq!((world.bosses[lord.index()].location, world.bosses[field.index()].location), (place("Hall of the Elk King"), place("Tallow Heath")));
        let last = &world.edges[tower.levels[2].stair.index()];
        assert!([last.from, last.to].contains(&place("Hall of the Elk King")), "the last level's stair ends in the floor boss's room");
        let walked = |from: &str, to: &str| world.edges.iter().any(|edge| (edge.from == place(from) && edge.to == place(to)) || (edge.to == place(from) && edge.from == place(to)));
        assert!(walked("Quillmere", "Tallow Heath") && walked("Tallow Heath", "Labyrinth of the Elk King"), "the country is joined to the town the tree holds and to the labyrinth");
        let smith = world.vendors.iter().find(|vendor| vendor.name == "quillmere-smith").unwrap();
        let sells = |item: &str| smith.stock.iter().find(|stock| world.items[stock.item.index()].name == item).map(|stock| stock.price);
        assert_eq!((sells("Wind Fleuret"), sells("Oxhide Jerkin")), (Some(11001), Some(38001)), "the cards put what the tree's own smith sells on its counter");
        let once = std::fs::read_to_string(dir.join("floors/11/world.kdl")).unwrap();
        crate::import::into(&dir, &parts, &frontier, &[], false).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("floors/11/world.kdl")).unwrap(), once, "importing again writes the same floor");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn a_bosss_own_techniques_carry_the_tag_of_the_pattern_of_each_phase_that_throws_them() {
        let (dir, mut parts, mut frontier) = crate::import::tests::alone("alone-patterns");
        let shared = parts.iter_mut().find(|part| part.cards.iter().any(|card| matches!(card, Card::Move(card) if card.id == "elk-rush"))).expect("the fixture's shared part has the elk's rush");
        let Some(Card::Move(rush)) = shared.cards.iter().find(|card| matches!(card, Card::Move(card) if card.id == "elk-rush")).cloned() else { unreachable!() };
        let own = crate::cards::MoveCard { id: "asterius-the-elk-king-crown-strike".to_owned(), ..rush };
        shared.cards.push(Card::Move(own.clone()));
        let part = frontier.iter_mut().find(|part| part.part == "floor-11-bestiary").unwrap();
        let mut seen = Vec::new();
        for card in &mut part.cards {
            if let crate::frontier::Card::Boss(boss) = card && boss.id == "asterius-the-elk-king" {
                boss.creature.moves.push(own.id.clone());
                boss.phases[0].moves.push(own.id.clone());
                boss.phases[2].moves.push(own.id.clone());
                seen = boss.phases.iter().map(|phase| crate::cards::slug(&phase.pattern)).collect();
            }
        }
        let (imported, _) = crate::import::into(&dir, &parts, &frontier, &[], true).unwrap();
        let lord = imported.files.iter().find(|file| file.path == "floors/11/boss.kdl").unwrap();
        let line = lord.text.lines().find(|line| line.trim_start().starts_with("ability \"asterius-the-elk-king-crown-strike\"")).expect("the boss writes its own technique");
        let tags: Vec<&str> = line.split("tags=\"").nth(1).unwrap().split('"').next().unwrap().split(' ').collect();
        assert!(tags.contains(&seen[0].as_str()) && tags.contains(&seen[2].as_str()) && !tags.contains(&seen[1].as_str()), "{line}");
        assert!(lord.text.contains(&format!("pattern \"Antlers\" tag=\"{}\"", seen[0])));
        assert!(imported.notes.iter().any(|note| note.contains("boss asterius-the-elk-king") && note.contains("The Bellow")), "a pattern no written technique carries is named: {:#?}", imported.notes);
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn a_creatures_own_move_is_named_when_its_weapons_family_has_a_move_of_the_same_kind_that_comes_out_first() {
        let (dir, mut parts, mut frontier) = crate::import::tests::alone("alone-shadow");
        let shared = parts.iter_mut().find(|part| part.cards.iter().any(|card| matches!(card, Card::Move(card) if card.id == "elk-rush"))).expect("the fixture's shared part has the elk's rush");
        let Some(Card::Move(rush)) = shared.cards.iter().find(|card| matches!(card, Card::Move(card) if card.id == "elk-rush")).cloned() else { unreachable!() };
        let heavy = crate::cards::MoveCard { id: "trembling-elk-crown-strike".to_owned(), ..rush.clone() };
        let skill = crate::cards::MoveCard { id: "trembling-elk-lowered-glare".to_owned(), kind: MoveKind::Skill, ..rush };
        shared.cards.extend([Card::Move(heavy), Card::Move(skill)]);
        for card in frontier.iter_mut().flat_map(|part| &mut part.cards) {
            if let crate::frontier::Card::Monster(monster) = card && monster.id == "trembling-elk" { monster.moves.extend(["trembling-elk-crown-strike".to_owned(), "trembling-elk-lowered-glare".to_owned()]); }
        }
        let (imported, _) = crate::import::into(&dir, &parts, &frontier, &[], true).unwrap();
        let named: Vec<&String> = imported.notes.iter().filter(|note| note.contains("trembling-elk") && note.contains("comes out first")).collect();
        assert_eq!(named.len(), 1, "{:#?}", imported.notes);
        assert!(named[0].contains("trembling-elk-crown-strike") && named[0].contains("elk-rush") && named[0].contains("mob") && !named[0].contains("lowered-glare"), "{}", named[0]);
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn a_creature_of_a_ladder_floor_that_says_what_it_resists_is_refused_where_the_first_ten_floors_are_not() {
        let (dir, parts, mut frontier) = crate::import::tests::alone("alone-resists");
        let share = || vec![crate::cards::ChannelShare { channel: crate::cards::Channel::Slash, share: 300 }];
        fn first(frontier: &mut [crate::frontier::Part]) -> &mut crate::cards::MonsterCard {
            frontier.iter_mut().filter(|part| part.part == "floor-11-bestiary").flat_map(|part| &mut part.cards).find_map(|card| match card { crate::frontier::Card::Monster(card) => Some(card), _ => None }).unwrap()
        }
        first(&mut frontier).resists = share();
        let id = first(&mut frontier).id.clone();
        let refused = crate::import::into(&dir, &parts, &frontier, &[], true).err().expect("a ladder floor's creature may not carry a field that does nothing").to_string();
        assert!(refused.contains("`hide`") && refused.contains(&format!("floor-11-bestiary / monster {id}")), "{refused}");
        let creature = first(&mut frontier);
        (creature.resists, creature.weak_to) = (Vec::new(), share());
        assert!(crate::import::into(&dir, &parts, &frontier, &[], true).is_err());
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
        let old = crate::pack::read(&["content/cards/pack-01", "content/cards/pack-05/corrected"].map(|dir| crate::import::tests::root().join(dir))).unwrap();
        let crate::pack::Pack::Arsenal(_, old) = old else { panic!("the shipped floors are an arsenal pack") };
        assert!(old.iter().flat_map(|part| &part.cards).any(|card| matches!(card, crate::frontier::Card::Monster(card) if !card.resists.is_empty())), "floors 4 to 10 still say what a creature resists");
        assert!(crate::frontier::saying_resistance(&old).is_empty());
    }

    #[test]
    fn a_floor_above_the_tenth_is_written_beside_the_floors_below_it() {
        let dir = crate::import::tests::tree("ladder-floor");
        let root = crate::import::tests::root();
        let crate::pack::Pack::Arsenal(parts, frontier) = crate::pack::read(&["content/cards/pack-01", "docs/content/prompt-example", "content/cards/pack-04/corrected", "content/cards/pack-05/corrected"].map(|name| root.join(name))).unwrap() else { panic!("the shipped packs and the example floor are an arsenal pack") };
        let (imported, _) = crate::import::into(&dir, &parts, &frontier, &[], true).unwrap();
        let paths: Vec<&str> = imported.files.iter().map(|file| file.path.as_str()).filter(|path| path.starts_with("floors/11/")).collect();
        assert_eq!(paths, ["floors/11/bestiary/trembling-elk.kdl", "floors/11/boss.kdl", "floors/11/gear.kdl", "floors/11/quests.kdl", "floors/11/world.kdl"]);
        let lord = imported.files.iter().find(|file| file.path == "floors/11/boss.kdl").unwrap();
        assert!(lord.text.lines().any(|line| line.trim() == "raid-min-level 12"), "{}", lord.text);
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }
}
