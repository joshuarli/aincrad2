//! Checks a frontier pack against the request it answers: every card in its shape and on
//! its scales, every id it names in the tree, in the arsenal pack it rewrites or in the
//! pack itself, each part holding what was asked, and nothing of what is already
//! imported left pointing at something a rewrite took away.

use std::collections::BTreeSet;
use hashbrown::HashMap;

use a2_content::{Content, FoodGroup, HarvestState, ItemKind, ItemRarity, LocationKind, Origin};

use crate::cards::{hyphenated, ArmorCard, ArmorClass, ArmorSlot, BehaviorTrigger, BossCard, Card as Arsenal, Channel, Encounter, Inventory, Kind, MonsterCard, MoveCard, MoveEffect, MoveKind, PackPart, Rarity, Role, SourceKind, VendorKind, WeaponCard, ZoneCard, ZoneKind};
use crate::frontier::{by_floor, part_of, Card, Floor, Making, MaterialOrigin, Part, HALVES};
use crate::frontier_scale::{self, bounds, BedsIn, Bounds, HP_PER_LEVEL};
use crate::life::{Dwelling, Tenure};

const GAUGES: [&str; 5] = ["stamina", "poise", "shock", "focus", "morale"];
const AFFLICTIONS: [&str; 18] = ["bleeding", "poisoned", "burning", "staggered", "stunned", "slowed", "off-balance", "pinned", "dazed", "disarmed", "armor-cracked", "hamstrung", "constricted", "netted", "shaken", "taunted", "winded", "smoke-blind"];
const BOONS: [&str; 3] = ["hasted", "braced", "berserk"];
const TOPICAL_TREATMENTS: [&str; 8] = ["bruise", "burn", "chest-dust", "cracked-hand", "graze", "nauseated", "sting", "thumb-mark"];
const GROUND: [&str; 10] = ["open", "wooded", "narrow", "overlooked", "loose-footing", "dark", "deep-water", "heights", "broken", "slick"];
const STOCKS: [&str; 5] = ["hide", "metal", "wood", "fibre", "bone"];
const PARTS: [&str; 5] = ["fittings", "pot", "cask", "grip", "haft"];
fn frontier_food_group(name: &str) -> bool {
    FoodGroup::parse(name).is_some_and(|group| !matches!(group, FoodGroup::Bait | FoodGroup::Game))
}
const FEATURES: [&str; 14] = ["bath", "kitchen", "larder", "cellar", "forge", "bench", "loom", "still", "curing-rack", "garden", "shopfront", "dock", "view", "stable"];
/// Remedy and field tool ids the first floor's shelf has, which no floor's may take.
const SHELF_TAKEN: [&str; 8] = ["herbal-draught", "strong-draught", "bandage", "quickening-tonic", "smoke-pot", "weighted-net", "fire-flask", "venom-phial"];
/// A field tool's kind, the status it puts on what it catches, and how long that may last.
const TOOLS: [(&str, &str, (u32, u32)); 4] = [("smoke-pot", "smoke-blind", (300, 600)), ("net", "netted", (150, 300)), ("fire-flask", "burning", (60, 200)), ("venom-phial", "poisoned", (300, 600))];
const CRAFTS: [(&str, &[&str]); 4] = [("mixing", &["still", "kitchen"]), ("tailoring", &["loom"]), ("smithing", &["forge"]), ("carpentry", &["bench"])];

/// How far a card's hit points may stand from a creature's for its level, permille.
const HP_SLACK: u32 = 100;
/// Texts at least this alike, permille, are near-copies; shorter prose than this many characters is not compared.
const NEAR_COPY: usize = 720;
const SHORTEST_PROSE: usize = 25;

/// What a floor held before this pack, as the cards name things: from the arsenal pack's
/// cards where it describes the floor whole, and from the tree where the floor is kept by hand.
#[derive(Default)]
struct Before<'a> {
    monsters: Vec<&'a MonsterCard>,
    bosses: Vec<&'a BossCard>,
    zones: Vec<&'a ZoneCard>,
    labyrinth: String,
    lord: String,
    smiths: Vec<String>,
    armorers: Vec<String>,
    apothecaries: Vec<String>,
    /// What each shop of the floor sells, with its price.
    stock: Vec<(String, String, u32)>,
    /// Weapons of the floor by id, with their type.
    weapons: Vec<(String, String)>,
    items: Vec<String>,
    alone: bool,
}

struct Check<'a> {
    frontier: &'a [Part],
    arsenal: &'a [PackPart],
    /// Everything the tree holds, and the tree without what the arsenal import wrote into it.
    tree: &'a Inventory,
    authored: &'a Inventory,
    world: &'a Content,
    /// The names of what the arsenal import declared in the world pack, by category.
    own: &'a [(String, String, String)],
    /// What the tree keeps by hand, by pack, category and name: an import leaves it as it is.
    kept: &'a [(String, String, String)],
    problems: std::cell::RefCell<Vec<String>>,
    superseded: std::cell::RefCell<Vec<String>>,
}

fn within<T: PartialOrd + Copy>(value: T, range: (T, T)) -> bool { value >= range.0 && value <= range.1 }

impl<'a> Check<'a> {
    fn at(&self, part: &str, kind: &str, id: &str, what: String) { self.problems.borrow_mut().push(format!("{part} / {kind} {id}: {what}")); }

    /// Whether the tree keeps a thing of the world pack by hand.
    fn held(&self, category: &str, name: &str) -> bool { self.kept.iter().any(|(facet, kind, known)| facet == "world" && kind == category && known == name) }

    fn world_vendors(&self, floor: u8, before: &mut Before<'a>) {
        let Some(def) = self.world.floors.iter().find(|def| def.number == floor) else { return; };
        for id in &def.vendors {
            let vendor = &self.world.vendors[id.index()];
            let name = hyphenated(&vendor.name);
            if vendor.smith { before.smiths.push(name.clone()); }
            before.armorers.push(name.clone());
            before.apothecaries.push(name.clone());
            for stock in &vendor.stock {
                let item = &self.world.items[stock.item.index()];
                if self.own.iter().any(|(facet, category, known)| facet == "world" && category == "item" && *known == item.name) { continue; }
                before.stock.push((name.clone(), hyphenated(&item.name), stock.price));
                if let (ItemKind::Weapon, Some(kind)) = (item.kind, item.weapon_type) { before.weapons.push((hyphenated(&item.name), self.world.weapon_types[kind.index()].name.clone())); }
            }
        }
    }

    /// Where a card differs from what the tree holds: a problem with the card, or, where the
    /// tree keeps the thing by hand, a card the tree has superseded.
    fn differs(&self, held: bool, part: &str, kind: &str, id: &str, what: String) {
        let line = format!("{part} / {kind} {id}: {what}");
        if held { self.superseded.borrow_mut().push(line); } else { self.problems.borrow_mut().push(line); }
    }

    fn before(&self, floor: u8) -> Before<'a> {
        let mut before = Before::default();
        let Some(part) = self.arsenal.iter().find(|part| part.part == format!("floor-{floor:02}") && part.cards.iter().any(|card| matches!(card, Arsenal::Floor(_)))) else { return before; };
        for card in &part.cards {
            match card {
                Arsenal::Floor(card) => { before.labyrinth = card.labyrinth.clone(); before.lord = card.boss.clone(); }
                Arsenal::Monster(card) => before.monsters.push(card),
                Arsenal::Boss(card) => before.bosses.push(card),
                Arsenal::Zone(card) => before.zones.push(card),
                Arsenal::Weapon(card) => before.weapons.push((card.id.clone(), card.weapon_type.clone())),
                Arsenal::Item(card) => before.items.push(card.id.clone()),
                Arsenal::Vendor(card) => {
                    match card.kind { VendorKind::Smith => before.smiths = vec![card.id.clone()], VendorKind::Armorer => before.armorers = vec![card.id.clone()], VendorKind::Apothecary => before.apothecaries = vec![card.id.clone()], VendorKind::General => {} }
                    before.stock.extend(card.stock.iter().map(|stock| (card.id.clone(), stock.sells.clone(), stock.price)));
                }
                _ => {}
            }
        }
        if !self.arsenal.iter().any(|part| part.part == format!("floor-{floor:02}") && part.cards.iter().any(|card| matches!(card, Arsenal::Vendor(_)))) {
            self.world_vendors(floor, &mut before);
        }
        before
    }

    fn standing(&self, number: u8, floor: &Floor, bounds: &Bounds) -> Before<'a> {
        let mut before = Before { alone: true, ..Before::default() };
        before.lord = floor.bosses.iter().find(|boss| boss.creature.level == bounds.lord_level.0).map(|boss| boss.id.clone()).unwrap_or_default();
        before.labyrinth = floor.levels.first().map(|level| level.labyrinth.clone()).unwrap_or_default();
        self.world_vendors(number, &mut before);
        before
    }

    fn places(&self, number: u8) -> Vec<&'a a2_content::LocationDef> {
        self.world.floors.iter().find(|def| def.number == number).into_iter().flat_map(|def| &def.locations).map(|place| &self.world.locations[place.index()]).collect()
    }

    /// Whether anything outside this pack already has the id: a thing the tree holds apart
    /// from what the arsenal import wrote, or a card of the arsenal pack.
    fn taken(&self, id: &str) -> Option<&'static str> {
        if let Some(what) = self.authored.exists(id) { return Some(what); }
        if self.world.game.iter().any(|game| hyphenated(&game.name) == id) { return Some("game species"); }
        if self.world.dwellings.iter().any(|def| hyphenated(&def.name) == id && !self.own.iter().any(|(facet, category, name)| facet == "world" && category == "dwelling" && *name == def.name)) { return Some("dwelling"); }
        self.arsenal.iter().flat_map(|part| &part.cards).find_map(|card| match card {
            Arsenal::Zone(card) if card.id == id => Some("zone"), Arsenal::Monster(card) if card.id == id => Some("creature"), Arsenal::Boss(card) if card.id == id => Some("boss"),
            Arsenal::Weapon(card) if card.id == id => Some("weapon"), Arsenal::Armor(card) if card.id == id => Some("armor"), Arsenal::Item(card) if card.id == id || hyphenated(&card.name) == id => Some("item"),
            Arsenal::Vendor(card) if card.id == id => Some("vendor"), Arsenal::Quest(card) if card.id == id => Some("quest"), Arsenal::Move(card) if card.id == id => Some("move"), Arsenal::BodyPlan(card) if card.id == id => Some("body plan"), _ => None,
        })
    }

    fn cards(&self) -> impl Iterator<Item = &'a Arsenal> { self.arsenal.iter().flat_map(|part| &part.cards) }

    fn plan(&self, body: &str) -> Option<Vec<(String, bool)>> {
        self.tree.plans.iter().find(|plan| plan.id == body).map(|plan| plan.parts.clone())
            .or_else(|| self.cards().find_map(|card| match card { Arsenal::BodyPlan(plan) if plan.id == body => Some(plan.parts.iter().map(|part| (part.id.clone(), part.severable)).collect()), _ => None }))
            .or_else(|| self.frontier.iter().flat_map(|part| &part.cards).find_map(|card| match card { Card::BodyPlan(plan) if plan.id == body => Some(plan.parts.iter().map(|part| (part.id.clone(), part.severable)).collect()), _ => None }))
    }

    fn weapon_type(&self, id: &str) -> bool { self.tree.has(Kind::WeaponType, id) || self.cards().any(|card| matches!(card, Arsenal::WeaponType(kind) if kind.id == id)) }

    fn held_type(&self, id: &str) -> bool {
        let moves: Vec<&MoveCard> = self.cards().filter_map(|card| match card { Arsenal::Move(card) => Some(card), _ => None }).collect();
        self.tree.arms.iter().any(|arm| arm.weapon_type == id) || self.cards().any(|card| matches!(card, Arsenal::WeaponType(kind) if kind.id == id && crate::import::held(kind, &moves)))
    }

    fn creature_kind(&self, word: &str) -> bool {
        self.tree.creature_kinds.iter().any(|known| known == word) || self.tree.has(Kind::BodyPlan, word) || self.cards().any(|card| matches!(card, Arsenal::BodyPlan(plan) if plan.id == word)) || self.frontier.iter().flat_map(|part| &part.cards).any(|card| matches!(card, Card::BodyPlan(plan) if plan.id == word))
    }

    fn frontier_creature_floor(&self, id: &str) -> Option<u8> {
        self.frontier.iter().find_map(|part| {
            let (floor, _) = part_of(&part.part)?;
            part.cards.iter().any(|card| matches!(card, Card::Monster(monster) if monster.id == id)).then_some(floor)
        })
    }

    fn frontier_stray(&self, floor: u8, id: &str) -> bool {
        self.frontier_creature_floor(id).is_some_and(|source_floor| source_floor > floor)
    }

    fn cue(&self, cue: &str) -> bool {
        self.tree.has(Kind::Cue, cue) || self.cards().any(|card| matches!(card, Arsenal::Move(card) if card.tells.iter().any(|tell| tell.cue == cue)))
    }

    fn status_harms(&self, id: &str) -> Option<bool> {
        self.cards().find_map(|card| match card { Arsenal::Status(status) if status.id == id => Some(status.control || status.damage_over_time > 0 || status.modifiers.iter().any(|modifier| modifier.amount < 0)), _ => None })
            .or_else(|| self.tree.has(Kind::Status, id).then(|| self.tree.harmful_statuses.iter().any(|known| known == id)))
    }

    fn afflicts(&self, id: &str) -> bool { AFFLICTIONS.contains(&id) || (!BOONS.contains(&id) && self.status_harms(id) == Some(true)) }

    fn boon(&self, id: &str) -> bool { BOONS.contains(&id) || (!AFFLICTIONS.contains(&id) && self.status_harms(id) == Some(false)) }

    /// The world's own thing of a hyphenated id, among items.
    fn item(&self, id: &str) -> Option<&'a a2_content::ItemKindDef> { self.world.items.iter().find(|item| hyphenated(&item.name) == id) }

    fn has_material_origin(&self, floor: u8, id: &str) -> bool {
        self.cards().any(|card| matches!(card, Arsenal::Item(item) if item.floor <= floor && item.id == id && !item.sources.is_empty()))
            || self.frontier.iter().any(|part| part_of(&part.part).is_some_and(|(of, _)| of == floor) && part.cards.iter().any(|card| matches!(card, Card::MaterialSource(source) if source.item == id && !source.sources.is_empty())))
    }

    fn material_sources_needed(&self, floor: u8, cards: Option<&Floor<'_>>) -> usize {
        let Some(definition) = self.world.floors.iter().find(|definition| definition.number == floor) else { return 0; };
        self.world.materials.iter().filter(|material| definition.items.contains(&material.item)).filter(|material| {
            let id = hyphenated(&self.world.items[material.item.index()].name);
            let combat_drop = cards.is_some_and(|cards| cards.monsters.iter().any(|monster| monster.drops.iter().any(|drop| drop.item == id)) || cards.bosses.iter().any(|boss| boss.creature.drops.iter().any(|drop| drop.item == id)));
            let arsenal_origin = self.cards().any(|card| matches!(card, Arsenal::Item(item) if item.floor <= floor && item.id == id && !item.sources.is_empty()));
            !combat_drop && !arsenal_origin
        }).count()
    }

    fn material_is_on_floor(&self, floor: u8, id: &str) -> bool {
        self.world.floors.iter().find(|definition| definition.number == floor).is_some_and(|definition| definition.items.iter().any(|item| self.world.materials.iter().any(|material| material.item == *item && hyphenated(&self.world.items[material.item.index()].name) == id)))
    }

    fn forage_source_is_at_or_below(&self, floor: u8, id: &str) -> bool {
        self.world.floors.iter().filter(|definition| definition.number <= floor).any(|definition| definition.locations.iter().any(|location| {
            matches!(self.world.locations[location.index()].kind, LocationKind::Field | LocationKind::Labyrinth) && hyphenated(&self.world.locations[location.index()].name) == id
        }))
            || self.frontier.iter().any(|part| part_of(&part.part).is_some_and(|(of, _)| of <= floor) && part.cards.iter().any(|card| matches!(card, Card::Zone(zone) if matches!(zone.kind.world_ground(), crate::cards::Ground::Field | crate::cards::Ground::Labyrinth) && zone.id == id) || matches!(card, Card::Level(level) if level.id == id)))
    }

    fn trade_source_is_at_or_below(&self, floor: u8, id: &str) -> bool {
        self.world.floors.iter().filter(|definition| definition.number <= floor).any(|definition| definition.vendors.iter().any(|vendor| hyphenated(&self.world.vendors[vendor.index()].name) == id))
    }

    fn game_source_is_at_or_below(&self, floor: u8, id: &str) -> bool {
        self.world.floors.iter().filter(|definition| definition.number <= floor).any(|definition| self.world.game.iter().any(|game| {
            hyphenated(&game.name) == id && definition.locations.contains(&game.location)
        }))
    }

    fn boss_part_source_is_at_or_below(&self, floor: u8, id: &str) -> bool {
        self.cards().any(|card| matches!(card, Arsenal::Boss(boss) if boss.floor <= floor && boss.id == id && boss.creature.breakable.iter().any(|part| part.drop.is_some())))
            || self.frontier.iter().filter(|part| part_of(&part.part).is_some_and(|(of, _)| of <= floor)).any(|part| part.cards.iter().any(|card| matches!(card, Card::Boss(boss) if boss.id == id && boss.creature.breakable.iter().any(|part| part.drop.is_some()))))
    }

    fn garden_source_is_at_or_below(&self, floor: u8, item: &str) -> bool {
        let Some(item) = self.item(item) else { return false; };
        self.world.garden.crops.iter().any(|crop| crop.item == item.id && self.world.garden.plots.iter().any(|plot| self.world.floors.iter().any(|definition| definition.number <= floor && definition.locations.contains(&plot.location))))
    }

    fn shop_source_has_item_at_or_below(&self, floor: u8, vendor_id: &str, item: &str) -> bool {
        let Some(item) = self.item(item) else { return false; };
        self.world.floors.iter().filter(|definition| definition.number <= floor).any(|definition| definition.vendors.iter().any(|id| {
            let vendor = &self.world.vendors[id.index()];
            hyphenated(&vendor.name) == vendor_id && vendor.stock.iter().any(|stock| stock.item == item.id)
        }))
    }
}

/// The creature a move belongs to: its id, or a word of it (a family's name), begins the move's id.
fn begins_with_name(id: &str, creature: &str) -> bool {
    id.starts_with(&format!("{creature}-")) || creature.split('-').filter(|word| word.len() > 3).any(|word| id.starts_with(&format!("{word}-")))
}

fn broken_key(check: &Check, creature: &str, part: &str, item: &str) -> bool {
    check.world.keys.iter().any(|key| {
        let Origin::Drop(monster) = key.from else { return false; };
        let Some(harvest) = &key.harvest else { return false; };
        check.world.monsters[monster.index()].name == creature
            && hyphenated(&check.world.items[key.item.index()].name) == item
            && harvest.part == part
            && harvest.state != HarvestState::Intact
    })
}

fn same_meeting(a: &[Encounter], b: &[Encounter]) -> bool {
    if a.is_empty() || b.is_empty() { return false; }
    let key = |list: &[Encounter]| { let mut key: Vec<(String, u8, u8)> = list.iter().map(|each| (each.monster.clone(), each.count_min, each.count_max)).collect(); key.sort(); key };
    key(a) == key(b)
}

fn repeated_labyrinth_meeting(kind: &str, labyrinth: Option<&str>, other_kind: &str, other_labyrinth: Option<&str>) -> bool {
    kind == "level" && other_kind == "level" && labyrinth.is_some() && labyrinth == other_labyrinth
}

fn book_backed_shared_meeting(floor: u8, kind: &str, id: &str, other_kind: &str, other_id: &str) -> bool {
    let pair = if (kind, id) <= (other_kind, other_id) { ((kind, id), (other_kind, other_id)) } else { ((other_kind, other_id), (kind, id)) };
    match floor {
        96 => pair == (("level", "pike-hall"), ("zone", "rack-walk")),
        99 => pair == (("zone", "the-cote-leads"), ("zone", "the-hutch-court")),
        _ => false,
    }
}

fn expected_boss_moves(floor: u8, lord: bool) -> usize {
    match (floor, lord) {
        (87, true) => 5,
        (92 | 93 | 94 | 99, true) => 4,
        (98, true) => 5,
        (92, false) => 4,
        (93, false) => 3,
        (94, false) => 2,
        (98, false) => 3,
        (99, false) => 4,
        (_, true) => 9,
        (_, false) => 5,
    }
}

fn expected_boss_phases(floor: u8, lord: bool) -> usize {
    2 + usize::from(lord && !matches!(floor, 90 | 93 | 98 | 99))
}

/// Where the pack leaves the request and is taken as it is: one problem each, by its
/// exact words, with the reason. Mending either would mean writing content the pack does
/// not hold.
const ALLOWED: [(&str, &str); 1] = [
    ("floor-03-places / level fogbound-ascent: meets the new creature mist-moth below the fourth level", "the level meets two kinds of creature and a level meets at least two, so the moth cannot be taken out without choosing what replaces it"),
];

/// What a check found: the problems, the places the pack leaves the request that are
/// allowed, each with its reason, and where a card differs from what the tree has since
/// taken over by hand, which the tree's version supersedes.
pub struct Checked {
    pub problems: Vec<String>,
    pub allowed: Vec<String>,
    pub superseded: Vec<String>,
}

/// Everything wrong with a frontier pack, each as `part / kind id: what`.
///
/// `arsenal` is the pack it rewrites, `tree` everything the content tree holds with the
/// floors the pack describes built, `authored` the same without what an arsenal import
/// wrote into it, `world` the compiled world pack of that tree, `own` the declarations
/// the arsenal import wrote, and `kept` the declarations of the tree's files that carry
/// no import's mark. Where a card is held to the tree and the tree keeps that thing by
/// hand, a difference is the card superseded, not a mistake in it.
pub fn check(parts: &[Part], arsenal: &[PackPart], tree: &Inventory, authored: &Inventory, world: &Content, own: &[(String, String, String)], kept: &[(String, String, String)]) -> Checked {
    let check = Check { frontier: parts, arsenal, tree, authored, world, own, kept, problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) };
    for part in parts { check.problems.borrow_mut().extend(part.lacking.iter().cloned()); }
    asked(&check, parts);
    ids(&check, parts);
    body_plans(&check, parts);
    let floors = by_floor(parts);
    for (number, floor) in &floors {
        let Some(bounds) = bounds(*number) else { check.problems.borrow_mut().push(format!("floor-{number:02}: floor {number} is outside the castle's floors, 1 to {}", a2_content::ladder::LAST_FLOOR)); continue; };
        let alone = crate::frontier::alone(*number, arsenal);
        let before = if alone { check.standing(*number, floor, &bounds) } else { check.before(*number) };
        let fresh_zones = before.alone || (*number > 10 && before.zones.is_empty());
        if alone && !check.world.floors.iter().any(|def| def.number == *number) { check.problems.borrow_mut().push(format!("floor-{number:02}: the tree holds no floor {number}: write its towns, vendors, materials and the room of its floor boss in floors/{number}/ first, since the cards cover the rest")); continue; }
        if !alone && *number != 1 && before.lord.is_empty() { check.problems.borrow_mut().push(format!("floor-{number:02}: no part of the arsenal pack describes floor {number} whole, with a `floor` card; a frontier pack rewrites a floor of an arsenal pack and is given beside it")); continue; }
        bestiary(&check, *number, floor, &before, &bounds);
        country(&check, *number, floor, &before, &bounds);
        if fresh_zones { connected(&check, *number, floor); }
        climb(&check, *number, floor, &before, &bounds);
        shelf(&check, *number, floor, &before, &bounds);
        lodgings(&check, *number, floor, &bounds, alone);
        imported(&check, *number, floor);
    }
    near_copies(&check, parts);
    let (allowed, problems): (Vec<String>, Vec<String>) = check.problems.into_inner().into_iter().partition(|problem| ALLOWED.iter().any(|(known, _)| known == problem));
    Checked { problems, allowed: allowed.into_iter().map(|problem| { let why = ALLOWED.iter().find(|(known, _)| *known == problem).map_or("", |(_, why)| why); format!("{problem} ({why})") }).collect(), superseded: check.superseded.into_inner() }
}

/// Each part holds what the request asks of it and nothing else, and no part is missing.
fn asked(check: &Check, parts: &[Part]) {
    let floors = by_floor(parts);
    for part in parts {
        let Some(mut wanted) = frontier_scale::asked_of(&part.part) else { check.problems.borrow_mut().push(format!("{}: is no part the request asks for", part.part)); continue; };
        if parts.iter().filter(|other| other.part == part.part).count() > 1 { check.problems.borrow_mut().push(format!("{}: is written more than once", part.part)); }
        let Some((floor, half)) = part_of(&part.part) else { continue; };
        if half == "bestiary" && floor > 10 {
            let count = check.material_sources_needed(floor, floors.get(&floor));
            if count > 0 { wanted.push(("material-source", count)); }
        }
        let alone = crate::frontier::alone(floor, check.arsenal);
        let fresh_zones = alone || (floor > 10 && check.before(floor).zones.is_empty());
        for (kinds, count) in &wanted {
            let found = part.cards.iter().filter(|card| kinds.split(' ').any(|kind| kind == card.kind()) && !(fresh_zones && is_boss_room(card))).count();
            if found != *count { check.problems.borrow_mut().push(format!("{}: has {found} {} cards; the request asks for {count}", part.part, kinds.replace(' ', " or "))); }
        }
        for card in &part.cards {
            if !wanted.iter().any(|(kinds, _)| kinds.split(' ').any(|kind| kind == card.kind())) { check.at(&part.part, card.kind(), &card.id(), "is not a kind of card this part holds".to_owned()); }
            let of = match card { Card::Monster(card) => Some(card.floor), Card::Boss(card) => Some(card.floor), Card::GameSpecies(card) => Some(card.floor), Card::MaterialSource(card) => Some(card.floor), Card::Weapon(card) => Some(card.floor), Card::Armor(card) => Some(card.floor), Card::Zone(card) => Some(card.floor), Card::Level(card) => Some(card.floor), Card::CreatureKinds(card) => Some(card.floor), Card::Remedy(card) => Some(card.floor), Card::FieldTool(card) => Some(card.floor), Card::UtilityTool(card) => Some(card.floor), Card::Dwelling(card) => Some(card.floor), Card::Move(_) | Card::BodyPlan(_) | Card::ZoneGround(_) => None };
            if let Card::GameSpecies(species) = card && species.name.trim().is_empty() { check.at(&part.part, card.kind(), &card.id(), "has no name".to_owned()); }
            if let Some(of) = of && of != floor { check.at(&part.part, card.kind(), &card.id(), format!("is of floor {of} but written in {}", part.part)); }
        }
    }
    let place = |part: &Part| part_of(&part.part).filter(|_| frontier_scale::asked_of(&part.part).is_some()).and_then(|(floor, half)| HALVES.iter().position(|known| *known == half).map(|half| (floor, half)));
    let order: Vec<(u8, usize)> = parts.iter().filter_map(place).collect();
    if order.windows(2).any(|pair| pair[0] > pair[1]) { check.problems.borrow_mut().push("the parts are not in the order the request gives them".to_owned()); }
    let floors: BTreeSet<u8> = parts.iter().filter_map(|part| part_of(&part.part).map(|(floor, _)| floor)).collect();
    for floor in floors {
        for (name, _) in frontier_scale::asked(floor).unwrap_or_default() { if !parts.iter().any(|part| part.part == name) { check.problems.borrow_mut().push(format!("{name}: the part is missing")); } }
    }
}

fn is_boss_room(card: &Card) -> bool { matches!(card, Card::Zone(zone) if zone.kind == ZoneKind::BossRoom) }

fn body_plans(check: &Check, parts: &[Part]) {
    for part in parts {
        for card in &part.cards {
            let Card::BodyPlan(plan) = card else { continue; };
            let ids: Vec<&str> = plan.parts.iter().map(|part| part.id.as_str()).collect();
            let wrong = |what: String| check.at(&part.part, "body-plan", &plan.id, what);
            if plan.parts.iter().filter(|part| part.parent.is_none()).count() != 1 { wrong("exactly one part has no parent".to_owned()); }
            if !plan.parts.iter().any(|part| part.tags.iter().any(|tag| tag == "vital")) { wrong("nothing on it is vital".to_owned()); }
            for (index, body_part) in plan.parts.iter().enumerate() {
                if ids[..index].contains(&body_part.id.as_str()) { wrong(format!("part {} appears twice", body_part.id)); }
                if let Some(parent) = &body_part.parent && !ids[..index].contains(&parent.as_str()) { wrong(format!("part {} hangs from `{parent}`, which does not come before it", body_part.id)); }
                if body_part.weight == 0 || body_part.integrity == 0 || body_part.vital_share > 2000 { wrong(format!("part {} needs a weight, an integrity and a vital share of at most 2000", body_part.id)); }
            }
        }
    }
}

/// Every id is lower-case words joined by hyphens and is one thing in the document. One
/// written under an id that exists is a rewrite the request asked for; any other is new,
/// and is nobody else's.
fn ids(check: &Check, parts: &[Part]) {
    let mut seen: HashMap<(&'static str, String), &str> = HashMap::new();
    let floors = by_floor(parts);
    let shared_labyrinth_places: BTreeSet<(u8, String)> = floors.iter().filter_map(|(number, floor)| {
        let first = floor.levels.first()?;
        (first.id == first.labyrinth && floor.zones.iter().any(|zone| zone.id == first.id)).then(|| (*number, first.id.clone()))
    }).collect();
    for part in parts {
        let Some((floor, _)) = part_of(&part.part) else { continue; };
        let before = check.before(floor);
        for card in &part.cards {
            if matches!(card, Card::ZoneGround(_) | Card::CreatureKinds(_)) { continue; }
            let (kind, id) = (card.kind(), card.id());
            if id.is_empty() || hyphenated(&id) != id { check.at(&part.part, kind, &id, "ids are lower-case words joined by hyphens".to_owned()); }
            let family = match card { Card::Monster(_) | Card::Boss(_) | Card::GameSpecies(_) => "creature", Card::MaterialSource(_) => "material source", Card::Zone(_) | Card::Level(_) => "place", Card::Weapon(_) | Card::Armor(_) | Card::Remedy(_) | Card::FieldTool(_) | Card::UtilityTool(_) => "thing", Card::Move(_) => "move", Card::BodyPlan(_) => "body plan", _ => "dwelling" };
            let shared_labyrinth_place = matches!(card, Card::Level(level) if level.order == 1 && shared_labyrinth_places.contains(&(floor, id.clone())));
            if !shared_labyrinth_place && let Some(first) = seen.insert((family, id.clone()), &part.part) { check.at(&part.part, kind, &id, format!("is also written in {first}")); }
            let rewrite = match card {
                Card::Monster(monster) => before.monsters.iter().any(|known| known.id == id) || before.bosses.iter().any(|known| known.id == id)
                    || check.authored.creatures.iter().any(|known| !known.boss && known.id == id && known.name == monster.name),
                Card::Boss(boss) => before.monsters.iter().any(|known| known.id == id) || before.bosses.iter().any(|known| known.id == id)
                    || check.authored.creatures.iter().any(|known| known.boss && known.id == id && known.name == boss.creature.name),
                Card::Zone(_) => before.zones.iter().any(|known| known.id == id),
                Card::Level(level) => before.labyrinth == id || before.zones.iter().any(|zone| zone.id == id && zone.kind == crate::cards::ZoneKind::Labyrinth)
                    || check.places(floor).iter().any(|place| place.kind == LocationKind::Labyrinth && hyphenated(&place.name) == id)
                    || (floor == 1 && check.authored.zones.iter().any(|zone| zone.id == id && zone.ground == crate::cards::Ground::Labyrinth) && level.order <= 4),
                Card::Remedy(_) | Card::FieldTool(_) | Card::UtilityTool(_) => before.items.contains(&id),
                _ => false,
            };
            if rewrite || shared_labyrinth_place { continue; }
            if matches!(card, Card::MaterialSource(_)) { continue; }
            if let Some(what) = check.taken(&id) { check.at(&part.part, kind, &id, format!("the id is already a {what}'s; a new thing takes a new id")); }
            if matches!(card, Card::Remedy(_) | Card::FieldTool(_) | Card::UtilityTool(_)) && SHELF_TAKEN.contains(&id.as_str()) { check.at(&part.part, kind, &id, "the id is taken on every floor by the first floor's shelf".to_owned()); }
        }
    }
}

/// The techniques of one creature, on their scales.
fn techniques(check: &Check, part: &str, floor: &Floor, creature: &MonsterCard) {
    for id in &creature.moves {
        let Some(card) = floor.moves.iter().copied().find(|card| card.id == *id) else { check.at(part, "monster", &creature.id, format!("its move `{id}` is not a move written in this part")); continue; };
        technique(check, part, floor, creature, card);
    }
}

fn technique(check: &Check, part: &str, floor: &Floor, creature: &MonsterCard, card: &MoveCard) {
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / move {}: {what}", card.id));
    if !begins_with_name(&card.id, &creature.id) { wrong(format!("its id does not begin with the name of {}, which uses it", creature.id)); }
    if card.known_as.is_some() || card.user != "natural" || card.min_proficiency != 0 { wrong("a creature's move has `known_as` null, `user` natural and `min_proficiency` 0".to_owned()); }
    if card.damage > 0 && card.channel.is_none() { wrong("does damage and names no channel".to_owned()); }
    let damage = match card.kind { MoveKind::Basic => Some((1000, 1000)), MoveKind::Skill => Some((1300, 1800)), MoveKind::Heavy => Some((2400, 3600)), MoveKind::Area => Some((900, 1500)), MoveKind::Defensive | MoveKind::Mobility | MoveKind::Utility | MoveKind::Ultimate => None };
    if card.kind == MoveKind::Ultimate { wrong("an ultimate is a held weapon's last word, not a creature's".to_owned()); }
    if let Some(range) = damage && card.damage != 0 && !within(card.damage, range) { wrong(format!("damage {} is outside {}..{} for its kind", card.damage, range.0, range.1)); }
    for (what, value, range) in [("startup", card.startup, (6, 36)), ("active", card.active, (1, 3)), ("recovery", card.recovery, (12, 44)), ("stamina", card.stamina, (0, 30)), ("cooldown", card.cooldown, (0, 600))] {
        if !within(value, range) { wrong(format!("{what} {value} is outside {}..{}", range.0, range.1)); }
    }
    if !within(card.accuracy, (-20, 20)) { wrong(format!("accuracy {} is outside -20..20", card.accuracy)); }
    if matches!(card.kind, MoveKind::Heavy | MoveKind::Area) && !within(card.cooldown, (200, 400)) { wrong(format!("a heavy or area move has a cooldown of 200..400, not {}", card.cooldown)); }
    if card.damage >= 1500 && card.tells.is_empty() { wrong("does 1500 or more and has no tell".to_owned()); }
    if card.verbs.len() < 3 { wrong("needs at least three verbs".to_owned()); }
    if card.description.trim().is_empty() { wrong("has no description".to_owned()); }
    let mut last = 0;
    for tell in &card.tells {
        if tell.at >= card.startup || tell.at < last { wrong(format!("cue {} at tick {} is out of order or not before the move lands", tell.cue, tell.at)); }
        last = tell.at;
        if !(1..=3).contains(&tell.specificity) { wrong(format!("cue {} has specificity {}; 1 to 3", tell.cue, tell.specificity)); }
        if hyphenated(&tell.cue) != tell.cue { wrong(format!("cue `{}` is not lower-case words joined by hyphens", tell.cue)); }
        else if !check.cue(&tell.cue) && !begins_with_name(&tell.cue, &creature.id) { wrong(format!("its new cue `{}` does not begin with the creature's name", tell.cue)); }
        if tell.looks_like.trim().is_empty() { wrong(format!("cue {} does not say what it looks like", tell.cue)); }
    }
    for effect in &card.effects {
        match effect {
            MoveEffect::ApplyStatus { status, ticks, on_self, chance } => {
                if check.status_harms(status).is_none() { wrong(format!("`{status}` is no status the tree or the pack defines")); }
                else if !(if *on_self { check.boon(status) } else { check.afflicts(status) }) { wrong(format!("`{status}` is not a status a move can put on its {}", if *on_self { "user" } else { "target" })); }
                if !within(*ticks, (20, 240)) { wrong(format!("an effect lasts 20..240 ticks, not {ticks}")); }
                if !within(*chance, (1, 1000)) { wrong(format!("a status chance is 1..1000, not {chance}")); }
            }
            MoveEffect::Drain { gauge, .. } => if !GAUGES.contains(&gauge.as_str()) || !check.tree.gauges.contains(gauge) { wrong(format!("there is no gauge `{gauge}` to drain")); },
            MoveEffect::Summon { monster, count } => if *count == 0 || !(floor.monsters.iter().any(|known| known.id == *monster) || check.tree.creatures.iter().any(|known| known.id == *monster)) { wrong(format!("summons `{monster}`, which is no creature, or none of it")); },
            MoveEffect::Heal { amount } => if *amount > 1000 { wrong(format!("heals {amount} permille of its own vitality")); },
            MoveEffect::Push { .. } => {}
        }
    }
    if let Some(other) = &card.lookalike_of {
        match floor.moves.iter().find(|known| known.id == *other) {
            None => wrong(format!("is a look-alike of `{other}`, which is not a move written in this part")),
            Some(real) => {
                if !creature.moves.contains(other) { wrong(format!("is a look-alike of `{other}`, which is another creature's")); }
                if card.tells.first().map(|tell| &tell.cue) != real.tells.first().map(|tell| &tell.cue) || card.tells.is_empty() { wrong(format!("does not share its first cue with `{other}`, which it is a look-alike of")); }
            }
        }
    }
}

/// One creature as a card states it, whether an ordinary one or a boss's.
#[allow(clippy::too_many_arguments)]
fn creature(check: &Check, part: &str, kind: &str, number: u8, floor: &Floor, before: &Before, bounds: &Bounds, card: &MonsterCard, boss: Option<bool>) {
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / {kind} {}: {what}", card.id));
    if card.floor != number { wrong(format!("is of floor {} in its card", card.floor)); }
    if card.name.trim().is_empty() || card.plural.trim().is_empty() || card.lore.trim().is_empty() || card.tell.trim().is_empty() || card.behavior.notes.trim().is_empty() { wrong("its name, plural, lore, tell and behavior notes are all written".to_owned()); }
    if card.verbs.len() < 3 { wrong("needs at least three verbs".to_owned()); }
    let old = before.monsters.iter().find(|known| known.id == card.id).map(|known| (known.name.as_str(), known.level)).or_else(|| before.bosses.iter().find(|known| known.id == card.id).map(|known| (known.creature.name.as_str(), known.creature.level)));
    if let Some((name, _)) = old && name != card.name { wrong(format!("is named \"{}\"; it is rewritten under its name, \"{name}\"", card.name)); }
    let level = match (boss, old) {
        (Some(true), _) => bounds.lord_level,
        (Some(false), _) => bounds.field_boss_level,
        (None, Some((_, level))) => (level.saturating_sub(1), level + 1),
        (None, None) => bounds.new_level,
    };
    if !within(card.level, level) { wrong(format!("level {} is outside {}..{}", card.level, level.0, level.1)); }
    let attributes = [card.attributes.might, card.attributes.agility, card.attributes.endurance, card.attributes.perception, card.attributes.will, card.attributes.experience];
    if attributes.iter().any(|value| !(1..=20).contains(value)) { wrong("attributes run from 1 to 20".to_owned()); }
    match (boss, card.role) {
        (Some(_), Role::FieldBoss) | (None, Role::Fodder | Role::Skirmisher | Role::Bruiser | Role::PackHunter | Role::Ambusher | Role::Guardian | Role::Swarm | Role::Elite) => {}
        (Some(_), _) => wrong("a boss's creature has the role field-boss".to_owned()),
        (None, _) => wrong("its role is not one an ordinary creature has".to_owned()),
    }
    match boss { Some(true) => if !within(card.bulk, (9000, 14_000)) { wrong(format!("a floor boss's bulk is 9000..14000, not {}", card.bulk)); }, Some(false) => if !within(card.bulk, (1800, 5500)) { wrong(format!("a field boss's bulk is 1800..5500, not {}", card.bulk)); }, None => if card.bulk == 0 { wrong("has no bulk".to_owned()); } }
    let parts = check.plan(&card.body);
    if parts.is_none() { wrong(format!("body plan `{}` is not one that exists", card.body)); }
    if !check.tree.has(Kind::Doctrine, &card.behavior.doctrine) { wrong(format!("doctrine `{}` is not defined by the tree", card.behavior.doctrine)); }
    if card.behavior.boldness > 1000 || card.behavior.retreat_below > 1000 { wrong("boldness and retreat_below are permille".to_owned()); }
    if card.natural_weapons.len() > 2 { wrong(format!("has {} natural weapons; at most two", card.natural_weapons.len())); }
    for weapon in &card.natural_weapons {
        let kind = weapon.weapon_type.as_str();
        if !check.weapon_type(kind) { wrong(format!("weapon type `{kind}` is defined by neither the tree nor the pack")); }
        if !weapon.id.starts_with(&format!("{}-", card.id)) { wrong(format!("its weapon `{}` does not begin with the creature's name", weapon.id)); }
        if !within(weapon.power, (1, 10)) || !within(weapon.accuracy, (-10, 10)) || weapon.penetration > 400 { wrong(format!("its weapon {} is off its scales: power 1..10, accuracy -10..10, penetration 0..400", weapon.id)); }
    }
    for id in &card.wears { if !check.tree.has(Kind::Armor, id) { wrong(format!("wears `{id}`, which is no armor that exists")); } }
    match (&card.hide, card.wears.is_empty()) {
        (None, true) => wrong("wears nothing and has no hide".to_owned()),
        (Some(_), false) => wrong("wears armor, so its hide is null".to_owned()),
        (Some(hide), true) => if [hide.slash, hide.pierce, hide.blunt, hide.fire].iter().any(|value| *value > 12) { wrong("hide runs from 0 to 12".to_owned()); },
        (None, false) => {}
    }
    let (group, moves) = match boss {
        Some(lord) => ((1, 1), expected_boss_moves(number, lord)),
        None if card.behavior.trigger == Some(BehaviorTrigger::Interaction) => ((1, 1), 1),
        None if matches!(number, 92 | 98) => ((1, frontier_scale::largest_group_of_creature(number)), 1),
        None => ((1, frontier_scale::largest_group_of_creature(number)), 2),
    };
    if card.group_min == 0 || card.group_min > card.group_max || !within(card.group_min, group) || !within(card.group_max, group) { wrong(format!("group size {}..{} is not within {}..{}", card.group_min, card.group_max, group.0, group.1)); }
    if card.moves.len() != moves { wrong(format!("has {} moves; the request asks for {moves}", card.moves.len())); }
    if frontier_scale::LADDER_FLOORS.contains(&number) && !(card.resists.is_empty() && card.weak_to.is_empty()) { wrong(crate::frontier::NO_RESISTANCE.to_owned()); }
    if card.resists.iter().chain(&card.weak_to).any(|share| share.share > 1000) { wrong("resistances and weaknesses are permille".to_owned()); }
    for breakable in &card.breakable {
        if let Some(parts) = &parts && !parts.iter().any(|(name, _)| *name == breakable.part) { wrong(format!("its body plan `{}` has no part `{}`", card.body, breakable.part)); }
        if let Some(lost) = breakable.disables.iter().find(|id| !card.moves.contains(id)) { wrong(format!("breaking its {} disables `{lost}`, which is not one of its moves", breakable.part)); }
        else if frontier_scale::LADDER_FLOORS.contains(&number) && !breakable.disables.is_empty() { wrong(format!("its {} says breaking it disables {:?}; a technique is lost only with the equipment that grants it, and the import grants every technique of a creature through its first natural weapon, so `disables` is `[]` here", breakable.part, breakable.disables)); }
        if let Some(drop) = &breakable.drop {
            if !check.item(drop).is_some_and(|item| item.kind == ItemKind::Key) { wrong(format!("its {} drops `{drop}`, which is no key that exists", breakable.part)); }
            if boss.is_none() && !broken_key(check, &card.name, &breakable.part, drop) { wrong(format!("its {} key `{drop}` has no broken-part source from this creature", breakable.part)); }
        }
    }
    if boss.is_some() { if !card.drops.is_empty() || card.col_min != 0 || card.col_max != 0 { wrong("a boss leaves no bulk and carries no col".to_owned()); } }
    else {
        if card.drops.len() > 3 { wrong(format!("leaves {} kinds of material; at most three", card.drops.len())); }
        let most = if card.role == Role::Elite { bounds.col.1 * 3 / 2 } else { bounds.col.1 };
        if card.col_min > card.col_max || card.col_min < bounds.col.0 || card.col_max > most { wrong(format!("col {}..{} is outside {}..{most}", card.col_min, card.col_max, bounds.col.0)); }
    }
    for drop in &card.drops {
        let material = check.item(&drop.item).filter(|item| item.kind == ItemKind::Material && check.world.floors.iter().any(|def| def.number == number && def.items.contains(&item.id)));
        match material {
            None => wrong(format!("leaves `{}`, which is no material item of floor {number}", drop.item)),
            Some(item) => {
                let chance = if item.rarity == ItemRarity::Common { (400, 700) } else { (150, 400) };
                if !within(drop.chance, chance) { wrong(format!("leaves {} at {}; a {} material falls at {}..{}", drop.item, drop.chance, item.rarity.name(), chance.0, chance.1)); }
            }
        }
        if drop.quantity != 1 { wrong(format!("leaves {} of {}; one at a time", drop.quantity, drop.item)); }
    }
    let each = HP_PER_LEVEL * u32::from(card.level);
    let hp = match boss { Some(true) => (each * 8, each * 10), Some(false) => (each * 3, each * 4), None => { let each = if card.role == Role::Elite { each * 3 / 2 } else { each }; (each * (1000 - HP_SLACK) / 1000, each * (1000 + HP_SLACK) / 1000) } };
    if !within(card.world.hp, hp) { wrong(format!("hit points {} are outside {}..{} for its level", card.world.hp, hp.0, hp.1)); }
    if card.world.attack != 0 || card.world.defense != 0 { wrong("the world's attack and defense are 0".to_owned()); }
    techniques(check, part, floor, card);
}

fn material_sources(check: &Check, floor: u8, cards: &Floor<'_>) {
    let part = format!("floor-{floor:02}-bestiary");
    for card in &cards.material_sources {
        let wrong = |what: String| check.at(&part, "material-source", &card.item, what);
        if !check.material_is_on_floor(floor, &card.item) { wrong(format!("does not name a bulk material of floor {floor}")); }
        if card.sources.is_empty() { wrong("has no source".to_owned()); }
        for (index, source) in card.sources.iter().enumerate() {
            if card.sources[..index].contains(source) { wrong("names one source twice".to_owned()); }
            match source {
                MaterialOrigin::Shop(from) if from.is_empty() || hyphenated(from) != *from || !check.shop_source_has_item_at_or_below(floor, from, &card.item) => wrong(format!("shop source `{from}` does not sell {} on floor {floor} or below", card.item)),
                MaterialOrigin::Trade(from) if from.is_empty() || hyphenated(from) != *from || !check.trade_source_is_at_or_below(floor, from) => wrong(format!("trade source `{from}` is not a vendor on floor {floor} or below")),
                MaterialOrigin::Forage(from) if from.is_empty() || hyphenated(from) != *from || !check.forage_source_is_at_or_below(floor, from) => wrong(format!("forage source `{from}` is not a field, labyrinth, or labyrinth level of floor {floor} or below")),
                MaterialOrigin::Game(from) if from.is_empty() || hyphenated(from) != *from || !check.game_source_is_at_or_below(floor, from) => wrong(format!("game source `{from}` is not found on floor {floor} or below")),
                MaterialOrigin::BossPart(from) if from.is_empty() || hyphenated(from) != *from || !check.boss_part_source_is_at_or_below(floor, from) => wrong(format!("boss-part source `{from}` has no broken-part reward on floor {floor} or below")),
                MaterialOrigin::Garden if !check.garden_source_is_at_or_below(floor, &card.item) => wrong(format!("garden does not grow {} on floor {floor} or below", card.item)),
                _ => {}
            }
        }
    }
}

/// A floor's creatures and bosses: each on its scales, every creature the floor had
/// written again, and each boss a fight in phases with a part worth breaking and a false story.
fn bestiary(check: &Check, number: u8, floor: &Floor, before: &Before, bounds: &Bounds) {
    let part = format!("floor-{number:02}-bestiary");
    material_sources(check, number, floor);
    for card in &floor.monsters {
        creature(check, &part, "monster", number, floor, before, bounds, card, None);
        // Where it says it is met is where the zones and levels meet it.
        let mut met: BTreeSet<&str> = floor.zones.iter().filter(|zone| zone.encounters.iter().any(|each| each.monster == card.id)).map(|zone| zone.id.as_str()).collect();
        if let Some(level) = floor.levels.iter().find(|level| level.encounters.iter().any(|each| each.monster == card.id)) { met.insert(level.labyrinth.as_str()); }
        let said: BTreeSet<&str> = card.zones.iter().map(String::as_str).collect();
        let reinforces = floor.bosses.iter().any(|boss| boss.phases.iter().any(|phase| phase.adds.iter().any(|adds| adds.monster == card.id)));
        if card.behavior.trigger == Some(BehaviorTrigger::Interaction) {
            if !met.is_empty() { check.at(&part, "monster", &card.id, format!("is triggered by interaction but also appears in wandering encounters {:?}", met.iter().collect::<Vec<_>>())); }
            if said.is_empty() || said.iter().any(|id| !floor.zones.iter().any(|zone| zone.id == *id)) { check.at(&part, "monster", &card.id, format!("its interaction zones {:?} do not name a country zone", card.zones)); }
        } else {
            if met.is_empty() && !reinforces { check.at(&part, "monster", &card.id, "is met nowhere: no zone, no level and no boss's reinforcements have it".to_owned()); }
            if !met.is_empty() && met != said { check.at(&part, "monster", &card.id, format!("its zones are {:?} and it is met in {:?}", card.zones, met.iter().collect::<Vec<_>>())); }
        }
    }
    for known in &before.monsters {
        if !floor.monsters.iter().any(|card| card.id == known.id) && !floor.bosses.iter().any(|card| card.id == known.id) { check.problems.borrow_mut().push(format!("{part}: the floor's {} is not written again", known.id)); }
    }
    let fresh = floor.monsters.iter().filter(|card| !before.monsters.iter().any(|known| known.id == card.id)).count();
    if !before.alone && fresh != bounds.fresh_creatures { check.problems.borrow_mut().push(format!("{part}: has {fresh} new creatures; the request asks for {}", bounds.fresh_creatures)); }
    if (!before.monsters.is_empty() || before.alone) && let Some(placed) = check.world.floors.iter().find(|def| def.number == number) {
        for id in check.world.materials.iter().filter(|def| placed.items.contains(&def.item)).map(|def| hyphenated(&check.world.items[def.item.index()].name)) {
            let combat_drop = floor.monsters.iter().any(|card| card.drops.iter().any(|drop| drop.item == id)) || floor.bosses.iter().any(|card| card.creature.drops.iter().any(|drop| drop.item == id));
            if !check.has_material_origin(number, &id) && !combat_drop { check.problems.borrow_mut().push(format!("{part}: has no source for the floor's bulk material {id}")); }
        }
    }
    let shared: Vec<&String> = floor.monsters.iter().map(|card| *card).chain(floor.bosses.iter().map(|card| &card.creature)).flat_map(|card| &card.moves).collect();
    for card in &floor.moves {
        match shared.iter().filter(|id| ***id == card.id).count() { 0 => check.at(&part, "move", &card.id, "no creature of the part has it".to_owned()), 1 => {}, users => check.at(&part, "move", &card.id, format!("{users} creatures list it; a move is written for one")) }
    }
    for card in &floor.bosses {
        let lord = card.id == before.lord;
        let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / boss {}: {what}", card.id));
        if card.creature.id != card.id || card.title != card.creature.name { wrong("a boss and its creature share one id, and its title is the creature's name".to_owned()); }
        if card.floor != number { wrong(format!("is of floor {} in its card", card.floor)); }
        let room = if lord { before.bosses.iter().find(|known| known.id == card.id).map(|known| known.room.clone()) } else { (number == 1).then(|| "town-watch-beat".to_owned()) };
        if room.as_ref().is_some_and(|room| *room != card.room) { wrong(format!("is fought in `{}`; its room is `{}`", card.room, room.unwrap_or_default())); }
        if lord && before.alone && !floor.zones.iter().any(|zone| zone.id == card.room && zone.kind == ZoneKind::BossRoom) { wrong(format!("is fought in `{}`, which is no boss-room zone of the floor's country part", card.room)); }
        // A field boss is met in the country, in a zone the pack peoples; its creature is of that place and no other.
        if !lord && number != 1 && !floor.zones.iter().any(|zone| zone.id == card.room) { wrong(format!("is fought in `{}`, which is no zone of the floor's country", card.room)); }
        if card.creature.zones != [card.room.clone()] { wrong(format!("its creature's zones are {:?}; a boss is of its room, `{}`", card.creature.zones, card.room)); }
        let phases = expected_boss_phases(number, lord);
        if card.phases.len() != phases { wrong(format!("has {} phases; a {} has {phases}", card.phases.len(), if lord { "floor boss" } else { "field boss" })); }
        if card.phases.first().is_none_or(|phase| phase.below != 1000) || card.phases.windows(2).any(|pair| pair[1].below >= pair[0].below) { wrong("phases start at 1000 and each begins lower than the one before".to_owned()); }
        if !lord && card.phases.get(1).is_some_and(|phase| !within(phase.below, (400, 500))) { wrong("a field boss's second phase begins at 400..500".to_owned()); }
        let reinforcement_phases = card.phases.iter().filter(|phase| !phase.adds.is_empty()).count();
        if reinforcement_phases > 1 { wrong("at most one phase has reinforcements".to_owned()); }
        let mut patterns = BTreeSet::new();
        for phase in &card.phases {
            if ["Opening Measure", "Broken Rhythm", "Last Gate"].contains(&phase.pattern.as_str()) { wrong(format!("phase \"{}\" keeps a generic draft name", phase.pattern)); }
            if phase.pattern.trim().is_empty() || !patterns.insert(phase.pattern.as_str()) { wrong(format!("the pattern \"{}\" is empty or named twice", phase.pattern)); }
            if phase.behavior.trim().is_empty() || phase.moves.is_empty() { wrong(format!("phase \"{}\" says how its fighting changes and has moves", phase.pattern)); }
            for id in &phase.moves { if !card.creature.moves.contains(id) { wrong(format!("phase \"{}\" uses `{id}`, which the creature does not have", phase.pattern)); } }
            if let Some(status) = &phase.status && !check.boon(status) { wrong(format!("phase \"{}\" puts `{status}` on it, which is no status a phase can", phase.pattern)); }
            let mut reinforcements = BTreeSet::new();
            for adds in &phase.adds {
                let known = floor.monsters.iter().any(|known| known.id == adds.monster) || (number == 1 && check.authored.creatures.iter().any(|known| known.id == adds.monster && !known.boss));
                if !known || adds.count == 0 { wrong(format!("phase \"{}\" calls `{}`, which is no creature of the floor, or none of it", phase.pattern, adds.monster)); }
                if !reinforcements.insert(adds.monster.as_str()) { wrong(format!("phase \"{}\" calls `{}` more than once", phase.pattern, adds.monster)); }
            }
        }
        match card.phases.get(usize::from(card.rumor.phase).wrapping_sub(1)) {
            None => wrong("the rumor is about a phase the boss does not have".to_owned()),
            Some(about) => {
                if card.rumor.believed.trim().is_empty() || patterns.contains(card.rumor.believed.as_str()) { wrong("the rumor names a pattern the boss really uses, or none".to_owned()); }
                for id in &card.rumor.moves {
                    if !card.creature.moves.contains(id) { wrong(format!("the rumor's `{id}` is not one of its moves")); }
                    let is_phase_move = about.moves.contains(id);
                    let is_decoy = !card.phases.iter().any(|phase| phase.moves.contains(id)) && floor.moves.iter().find(|known| known.id == *id).and_then(|known| known.lookalike_of.as_ref()).is_some_and(|real| about.moves.contains(real));
                    if !is_phase_move && !is_decoy { wrong(format!("the rumor's `{id}` is neither used in the phase it is about nor a look-alike of one of its moves")); }
                }
            }
        }
        let party = if number == 97 { (1, 1) } else if lord { bounds.lord_party } else { (6, 12) };
        if !within(card.recommended_party, party) { wrong(format!("recommended_party {} is outside {}..{}", card.recommended_party, party.0, party.1)); }
        let recommended_level = if number == 97 && !lord { bounds.field_boss_level.0 } else { bounds.top };
        if card.recommended_level != recommended_level { wrong(format!("recommended_level is {}; the request asks for {recommended_level}", card.recommended_level)); }
        if lord {
            if let Some(known) = before.bosses.iter().find(|known| known.id == card.id) && known.reward != card.reward { wrong(format!("its reward is `{}`; it was `{}`", card.reward, known.reward)); }
            if before.alone && check.item(&card.reward).is_none() && !floor.weapons.iter().any(|weapon| weapon.id == card.reward) && !floor.armor.iter().any(|armor| armor.id == card.reward) { wrong(format!("its reward `{}` is no item of the tree and no weapon or armor of the pack", card.reward)); }
        } else {
            let trophy = floor.weapons.iter().find(|weapon| weapon.id == card.reward).map(|weapon| &weapon.sources).or_else(|| floor.armor.iter().find(|armor| armor.id == card.reward).map(|armor| &armor.sources));
            let key = check.world.keys.iter().any(|key| {
                let Origin::BossPart(boss) = key.from else { return false; };
                hyphenated(&check.world.items[key.item.index()].name) == card.reward
                    && check.world.bosses[boss.index()].name == card.creature.name
            });
            let trophy = trophy.is_some_and(|sources| sources.len() == 1 && sources[0].how == SourceKind::BossReward && sources[0].from.as_deref() == Some(card.id.as_str()));
            if !trophy && !key { wrong(format!("its reward `{}` is not a trophy or key of this boss", card.reward)); }
        }
        if card.creature.breakable.is_empty() { wrong("has no part worth breaking".to_owned()); }
        if !lord && number == 1 && card.creature.breakable.iter().any(|part| part.drop.is_some()) { wrong("the first floor's field boss yields no key".to_owned()); }
        creature(check, &part, "boss", number, floor, before, bounds, &card.creature, Some(lord));
    }
    if before.alone {
        let at_level = floor.bosses.iter().filter(|card| card.creature.level == bounds.lord_level.0).count();
        if at_level != 1 { check.problems.borrow_mut().push(format!("{part}: {at_level} bosses are fought at level {}; the floor boss is the one fought there", bounds.lord_level.0)); }
    }
    else if before.lord.is_empty() { if floor.bosses.len() == 1 && !floor.bosses[0].creature.zones.iter().all(|zone| zone == "town-watch-beat") { check.at(&part, "boss", &floor.bosses[0].id, "the first floor's field boss holds the Town Watch Beat".to_owned()); } }
    else if !floor.bosses.iter().any(|card| card.id == before.lord) { check.problems.borrow_mut().push(format!("{part}: the floor boss {} is not written again", before.lord)); }
    for weapon in floor.weapons.iter().filter(|weapon| weapon.sources.iter().any(|source| source.how == SourceKind::BossReward)) { weapon_card(check, &part, weapon, before, bounds, true); }
    for armor in floor.armor.iter().filter(|armor| armor.sources.iter().any(|source| source.how == SourceKind::BossReward)) { armor_card(check, &part, armor, before, bounds, true); }
}

fn weapon_card(check: &Check, part: &str, card: &WeaponCard, before: &Before, bounds: &Bounds, trophy: bool) {
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / weapon {}: {what}", card.id));
    if !check.held_type(&card.weapon_type) { wrong(format!("`{}` is not a held weapon type", card.weapon_type)); }
    if card.channel == Channel::Fire { wrong("a weapon cuts, pierces or crushes".to_owned()); }
    if !within(card.accuracy, (-10, 10)) || card.penetration > 350 || !within(card.encumbrance, (2, 12)) || card.upgrade_cap != 5 { wrong("is off its scales: accuracy -10..10, penetration 0..350, encumbrance 2..12, upgrade_cap 5".to_owned()); }
    if !within(card.durability, bounds.weapon_durability) { wrong(format!("durability {} is outside {}..{}", card.durability, bounds.weapon_durability.0, bounds.weapon_durability.1)); }
    if card.flavor.trim().is_empty() || card.name.trim().is_empty() { wrong("has a name and a flavor".to_owned()); }
    if card.sources.len() != 1 { wrong(format!("has {} sources; exactly one", card.sources.len())); }
    if trophy {
        if card.rarity != Rarity::Rare || card.buy_price.is_some() || card.power != bounds.trophy_power || !within(card.sell_price, bounds.trophy_sell) { wrong(format!("a trophy is rare, is bought nowhere, has power {} and sells for {}..{}", bounds.trophy_power, bounds.trophy_sell.0, bounds.trophy_sell.1)); }
    } else {
        if card.rarity != Rarity::Common || card.power != bounds.shop_power { wrong(format!("a shop weapon of this floor is common and of power {}", bounds.shop_power)); }
        match card.buy_price { Some(price) if within(price, bounds.shop_price) => if price.abs_diff(card.sell_price.saturating_mul(3)) > 2 { wrong(format!("sells for {}; a shop thing sells for a third of its price, {price}", card.sell_price)); }, _ => wrong(format!("its buy_price is outside {}..{}", bounds.shop_price.0, bounds.shop_price.1)) }
        if !card.sources.iter().all(|source| source.how == SourceKind::Shop && source.from.as_ref().is_some_and(|from| before.smiths.contains(from))) { wrong(format!("is sold by the floor's smith, {}", before.smiths.join(" or "))); }
        let sold = |weapon: &str| before.stock.iter().any(|(vendor, sells, _)| before.smiths.contains(vendor) && sells == weapon);
        if before.weapons.iter().any(|(id, kind)| *kind == card.weapon_type && sold(id)) { wrong(format!("the smith already sells a {}; one plain weapon for each type the smith lacks", card.weapon_type)); }
    }
}

fn armor_card(check: &Check, part: &str, card: &ArmorCard, before: &Before, bounds: &Bounds, trophy: bool) {
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / armor {}: {what}", card.id));
    let coverage = if card.slot == ArmorSlot::OuterTorso { (400, 850) } else { (700, 850) };
    let encumbrance = if card.slot == ArmorSlot::Head { (2, 7) } else { (3, 7) };
    if !within(card.coverage, coverage) || !within(card.encumbrance, encumbrance) { wrong(format!("is off its scales: coverage {}..{}, encumbrance {}..{}", coverage.0, coverage.1, encumbrance.0, encumbrance.1)); }
    if card.flavor.trim().is_empty() || card.name.trim().is_empty() { wrong("has a name and a flavor".to_owned()); }
    if card.sources.len() != 1 { wrong(format!("has {} sources; exactly one", card.sources.len())); }
    let edges = [card.protection.slash, card.protection.pierce, card.protection.blunt];
    if trophy {
        if card.rarity != Rarity::Rare || card.buy_price.is_some() || !within(card.sell_price, bounds.trophy_sell) || edges.iter().any(|value| !within(*value, bounds.trophy_protection)) { wrong(format!("a trophy is rare, is bought nowhere, sells for {}..{} and stops {}..{} of each kind of blow", bounds.trophy_sell.0, bounds.trophy_sell.1, bounds.trophy_protection.0, bounds.trophy_protection.1)); }
    } else {
        if card.rarity != Rarity::Common || !matches!(card.class, ArmorClass::Leather | ArmorClass::Hide | ArmorClass::Cloth | ArmorClass::Wood) || !matches!(card.slot, ArmorSlot::Head | ArmorSlot::Arms | ArmorSlot::Legs | ArmorSlot::Torso | ArmorSlot::OuterTorso | ArmorSlot::Shield) { wrong("the plain armor asked for is common, of cloth, leather, hide or wood, for head, arms, legs, torso, outer torso or shield".to_owned()); }
        let protection_least = if matches!(card.slot, ArmorSlot::Head | ArmorSlot::OuterTorso) { bounds.armor_protection.0.saturating_sub(1) } else { bounds.armor_protection.0 };
        if edges.iter().any(|value| !within(*value, (protection_least, bounds.armor_protection.1))) || card.protection.fire > 1 { wrong(format!("protection is {protection_least}..{} a channel and fire 0..1", bounds.armor_protection.1)); }
        if !within(card.durability, bounds.armor_durability) { wrong(format!("durability {} is outside {}..{}", card.durability, bounds.armor_durability.0, bounds.armor_durability.1)); }
        match card.buy_price { Some(price) if within(price, bounds.armor_price) => if price.abs_diff(card.sell_price.saturating_mul(3)) > 2 { wrong(format!("sells for {}; a shop thing sells for a third of its price, {price}", card.sell_price)); }, _ => wrong(format!("its buy_price is outside {}..{}", bounds.armor_price.0, bounds.armor_price.1)) }
        if !card.sources.iter().all(|source| source.how == SourceKind::Shop && source.from.as_ref().is_some_and(|from| before.armorers.contains(from))) { wrong(format!("is sold by the floor's armorer, {}", before.armorers.join(" or "))); }
    }
}

/// The wandering groups of a zone or a level.
fn meetings(check: &Check, part: &str, kind: &str, id: &str, floor: &Floor, list: &[Encounter], per_hour: u8, entries: (usize, usize)) {
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / {kind} {id}: {what}"));
    if list.is_empty() && per_hour == 0 { return; }
    if !within(list.len(), entries) { wrong(format!("has {} wandering groups; {}..{}", list.len(), entries.0, entries.1)); }
    if list.iter().map(|each| u32::from(each.weight)).sum::<u32>() != 100 { wrong("its encounter weights do not add to 100".to_owned()); }
    if !within(per_hour, (1, 4)) { wrong(format!("encounters_per_hour {per_hour} is outside 1..4")); }
    for each in list {
        let most = frontier_scale::largest_meeting(part_of(part).map_or(0, |(number, _)| number));
        if each.count_min == 0 || each.count_min > each.count_max || each.count_max > most { wrong(format!("the group of {} is {}..{}; within 1..{most}", each.monster, each.count_min, each.count_max)); }
        if floor.bosses.iter().any(|boss| boss.id == each.monster) { wrong(format!("meets the boss {}; a boss is in no wandering group", each.monster)); }
        else if !floor.monsters.iter().any(|known| known.id == each.monster) && !check.authored.creatures.iter().any(|known| known.id == each.monster && !known.boss) && !part_of(part).is_some_and(|(number, _)| check.frontier_stray(number, &each.monster)) { wrong(format!("meets `{}`, which is no creature of the floor", each.monster)); }
    }
}

fn sessions(check: &Check, part: &str, card: &ZoneCard) {
    let Some(sessions) = &card.tavern_sessions else { return; };
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / zone {}: {what}", card.id));
    let settlement = matches!(card.kind, ZoneKind::Town | ZoneKind::Village);
    if !settlement || !card.safe || card.inn_price.is_none() { wrong("custom tavern hours require a safe town or village with an inn".to_owned()); }
    if sessions.is_empty() { wrong("has no custom tavern hours; omit them for the usual sessions".to_owned()); }
    for session in sessions {
        if session.opens_at >= session.closes_at || session.closes_at > 1440 { wrong(format!("tavern session {}..{} is outside one day or has no duration", session.opens_at, session.closes_at)); }
    }
    if sessions.windows(2).any(|pair| pair[1].opens_at < pair[0].closes_at) { wrong("tavern sessions overlap or are out of order".to_owned()); }
}

/// The open country: the floor's zones as they were, re-peopled; the plain gear its shops lacked.
fn country(check: &Check, number: u8, floor: &Floor, before: &Before, bounds: &Bounds) {
    let part = format!("floor-{number:02}-country");
    for card in &floor.zones {
        let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / zone {}: {what}", card.id));
        match before.zones.iter().find(|known| known.id == card.id) {
            None if before.alone || (number > 10 && before.zones.is_empty()) => fresh_zone(check, &part, number, floor, card, bounds),
            None => wrong("is no zone the floor has; a zone is rewritten under its id".to_owned()),
            Some(known) => {
                if known.name != card.name || known.kind != card.kind || known.hidden != card.hidden { wrong("its name, kind and whether it is hidden are as they were".to_owned()); }
                // A rewritten zone keeps the ways the arsenal pack gave it. A card of that pack names a
                // way from one of its ends, so they are read as its import writes them: each way once,
                // from whichever end names it first. The tree is not asked, since it may since have
                // changed its ways by hand.
                let had: BTreeSet<(String, u16, Option<String>)> = crate::import_floors::ways(&before.zones).into_iter().filter_map(|((one, other), minutes, barred_by)| if one == card.id { Some((other.to_owned(), minutes, barred_by.map(str::to_owned))) } else if other == card.id { Some((one.to_owned(), minutes, barred_by.map(str::to_owned))) } else { None }).collect();
                let has: BTreeSet<(String, u16, Option<String>)> = card.connects.iter().map(|way| (way.to.clone(), way.minutes, way.barred_by.clone())).collect();
                if had != has { wrong(format!("its ways out are {:?}; the ways it had are {:?}", has, had)); }
                if card.level_min.abs_diff(known.level_min) > 1 || card.level_max.abs_diff(known.level_max) > 1 || card.level_min > card.level_max { wrong(format!("its levels {}..{} are more than one from the {}..{} it had", card.level_min, card.level_max, known.level_min, known.level_max)); }
            }
        }
        let quiet = card.encounters.is_empty() && card.encounters_per_hour == 0;
        let settlement = matches!(card.kind, ZoneKind::Town | ZoneKind::Village);
        if card.safe && (!settlement || !quiet) { wrong("a safe zone is a quiet town or village".to_owned()); }
        if card.inn_price.is_some() && !settlement { wrong("an inn belongs to a town or village".to_owned()); }
        if card.description.trim().is_empty() { wrong("has no description".to_owned()); }
        sessions(check, &part, card);
        if card.kind == ZoneKind::BossRoom { if !quiet { wrong("a boss room meets nothing".to_owned()); } }
        else { meetings(check, &part, "zone", &card.id, floor, &card.encounters, card.encounters_per_hour, if number == 91 && card.id == "home-ground" { (1, 5) } else { (1, 4) }); }
    }
    let places: Vec<(&str, &str, Option<&str>, &[Encounter])> = floor.zones.iter().map(|zone| ("zone", zone.id.as_str(), None, &zone.encounters[..])).chain(floor.levels.iter().map(|level| ("level", level.id.as_str(), Some(level.labyrinth.as_str()), &level.encounters[..]))).collect();
    for (at, (kind, id, labyrinth, list)) in places.iter().enumerate() {
        if let Some((_, other, _, _)) = places[..at].iter().find(|(other_kind, other, other_labyrinth, earlier)| same_meeting(earlier, list) && !repeated_labyrinth_meeting(kind, *labyrinth, other_kind, *other_labyrinth) && !book_backed_shared_meeting(number, kind, id, other_kind, other)) { let part = if *kind == "zone" { part.clone() } else { format!("floor-{number:02}-places") }; check.at(&part, kind, id, format!("meets exactly what {other} meets")); }
    }
    let plain: Vec<&&WeaponCard> = floor.weapons.iter().filter(|weapon| !weapon.sources.iter().any(|source| source.how == SourceKind::BossReward)).collect();
    for (at, card) in plain.iter().enumerate() {
        weapon_card(check, &part, card, before, bounds, false);
        let book_named_second_spear = number == 98 && card.id == "keepers-hay-fork" && card.weapon_type == "spear";
        if plain[..at].iter().any(|earlier| earlier.weapon_type == card.weapon_type) && !book_named_second_spear { check.at(&part, "weapon", &card.id, format!("is a second {}; one plain weapon a type", card.weapon_type)); }
    }
    let plain: Vec<&&ArmorCard> = floor.armor.iter().filter(|armor| !armor.sources.iter().any(|source| source.how == SourceKind::BossReward)).collect();
    for (at, card) in plain.iter().enumerate() {
        armor_card(check, &part, card, before, bounds, false);
        if plain[..at].iter().any(|earlier| earlier.slot == card.slot) { check.at(&part, "armor", &card.id, "is a second piece for its slot".to_owned()); }
    }
}

fn fresh_zone(check: &Check, part: &str, number: u8, floor: &Floor, card: &ZoneCard, bounds: &Bounds) {
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / zone {}: {what}", card.id));
    let (least, most) = (bounds.new_level.0, bounds.top);
    if card.level_min > card.level_max || card.level_min < least || card.level_max > most { wrong(format!("its levels {}..{} are outside the floor's {least}..{most}", card.level_min, card.level_max)); }
    let places = check.places(number);
    if card.kind == ZoneKind::BossRoom && !card.connects.is_empty() { wrong("a boss room has no way written; the stair from the last level of the labyrinth is".to_owned()); }
    for way in &card.connects {
        if way.minutes == 0 { wrong(format!("its way to `{}` takes no time", way.to)); }
        if let Some(other) = floor.zones.iter().find(|zone| zone.id == way.to) {
            if !other.connects.iter().any(|back| back.to == card.id && back.minutes == way.minutes && back.barred_by == way.barred_by) { wrong(format!("its way to `{}` is not written from `{}` with the same minutes and boss barrier", way.to, way.to)); }
        } else if let Some(level) = floor.levels.iter().find(|level| level.id == way.to) {
            if level.order == 1 && way.barred_by.is_some() { wrong(format!("the way to `{}` is barred; the first level's `barred_by` controls the labyrinth entrance", way.to)); }
            if level.order != 1 {
                if !way.barred_by.as_ref().is_some_and(|barred| floor.bosses.iter().any(|boss| boss.id == *barred)) { wrong(format!("leads to `{}`, a later level, and must be barred by a boss of floor {number}", way.to)); }
            }
        } else {
            if way.barred_by.is_some() { wrong(format!("its way to `{}` is barred by a boss; only a route to a later labyrinth level can be barred", way.to)); }
            if !places.iter().any(|place| hyphenated(&place.name) == way.to) { wrong(format!("leads to `{}`, which is no place of floor {number}", way.to)); }
        }
    }
}

fn connected(check: &Check, number: u8, floor: &Floor) {
    let part = format!("floor-{number:02}-country");
    let places = check.places(number);
    let towns: Vec<String> = places.iter().filter(|place| matches!(place.kind, LocationKind::Town | LocationKind::Village)).map(|place| hyphenated(&place.name)).collect();
    if towns.is_empty() { check.problems.borrow_mut().push(format!("{part}: the tree holds no town or village of floor {number} to walk in from")); return; }
    let mut ways: Vec<(String, String)> = Vec::new();
    for zone in &floor.zones { for way in &zone.connects { ways.push((zone.id.clone(), way.to.clone())); ways.push((way.to.clone(), zone.id.clone())); } }
    for pair in floor.levels.windows(2) { ways.push((pair[0].id.clone(), pair[1].id.clone())); ways.push((pair[1].id.clone(), pair[0].id.clone())); }
    if let (Some(last), Some(lord)) = (floor.levels.last(), bounds(number).and_then(|bounds| floor.bosses.iter().find(|boss| boss.creature.level == bounds.lord_level.0))) { ways.push((last.id.clone(), lord.room.clone())); ways.push((lord.room.clone(), last.id.clone())); }
    for edge in &check.world.edges {
        let (from, to) = (hyphenated(&check.world.locations[edge.from.index()].name), hyphenated(&check.world.locations[edge.to.index()].name));
        if places.iter().any(|place| hyphenated(&place.name) == from) && places.iter().any(|place| hyphenated(&place.name) == to) { ways.push((from.clone(), to.clone())); ways.push((to, from)); }
    }
    let mut seen: BTreeSet<String> = towns.into_iter().collect();
    let mut frontier: Vec<String> = seen.iter().cloned().collect();
    while let Some(here) = frontier.pop() {
        for (_, there) in ways.iter().filter(|(from, _)| *from == here) { if seen.insert(there.clone()) { frontier.push(there.clone()); } }
    }
    for zone in &floor.zones { if !seen.contains(&zone.id) { check.at(&part, "zone", &zone.id, format!("cannot be walked to from a town of floor {number}")); } }
    if let Some(first) = floor.levels.first() {
        if !seen.contains(&first.id) { check.at(&format!("floor-{number:02}-places"), "level", &first.id, format!("cannot be walked to from a town of floor {number}")); }
        let doors = if floor.zones.iter().any(|zone| zone.id == first.id) { 1 } else { floor.zones.iter().filter(|zone| zone.connects.iter().any(|way| way.to == first.id)).count() };
        if doors != 1 { check.problems.borrow_mut().push(format!("floor-{number:02}-places: the labyrinth is entered from {doors} zones; it is entered from one")); }
    }
}

fn grounds(check: &Check, part: &str, kind: &str, id: &str, ground: &[String]) {
    if !(1..=3).contains(&ground.len()) || ground.iter().any(|word| !GROUND.contains(&word.as_str())) || ground.iter().collect::<BTreeSet<_>>().len() != ground.len() { check.at(part, kind, id, format!("its ground {ground:?} is not one to three different words of the request's list")); }
}

fn ordinal(order: u8) -> &'static str {
    match order { 2 => "second", 3 => "third", 4 => "fourth", _ => unreachable!("a labyrinth admits new creatures from its second to its fourth level") }
}

/// The labyrinth as levels, what the ground of each place is, and what kind of thing each creature is.
fn climb(check: &Check, number: u8, floor: &Floor, before: &Before, bounds: &Bounds) {
    let part = format!("floor-{number:02}-places");
    let labyrinth = if before.labyrinth.is_empty() { "town-watch-beat" } else { before.labyrinth.as_str() };
    let field_boss = floor.bosses.iter().find(|boss| boss.id != before.lord).map(|boss| boss.id.as_str());
    if !floor.levels.is_empty() && floor.levels.len() != bounds.levels { check.problems.borrow_mut().push(format!("{part}: the labyrinth has {} levels; the request asks for {}", floor.levels.len(), bounds.levels)); }
    let fresh: Vec<&str> = if before.alone { Vec::new() } else { floor.monsters.iter().filter(|card| !before.monsters.iter().any(|known| known.id == card.id)).map(|card| card.id.as_str()).collect() };
    let mut stood: HashMap<&str, &str> = HashMap::new();
    for (at, level) in floor.levels.iter().enumerate() {
        let order = usize::from(level.order);
        let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / level {}: {what}", level.id));
        if order != at + 1 { wrong(format!("is of order {}; levels are numbered from 1 with none missing", level.order)); }
        if level.labyrinth != labyrinth { wrong(format!("is of the labyrinth `{}`; the floor's is `{labyrinth}`", level.labyrinth)); }
        if at == 0 && level.id != labyrinth { wrong(format!("the first level takes the labyrinth's id, `{labyrinth}`")); }
        if level.name.trim().is_empty() || level.describe.trim().is_empty() || level.holds.trim().is_empty() { wrong("has a name, a describe and a holds".to_owned()); }
        if level.level_min > level.level_max || !within(level.level_max - level.level_min.min(level.level_max), (1, 2)) { wrong(format!("its band {}..{} is not two or three levels wide", level.level_min, level.level_max)); }
        // The first floor's tiers keep the bands and the wandering groups they have; every level the pack adds lies in the deep band.
        let is_tier = number == 1 && level.order < bounds.new_from;
        let tier = is_tier.then(|| check.world.locations.iter().find(|place| hyphenated(&place.name) == level.id)).flatten();
        match (is_tier, tier) {
            (_, Some(place)) => {
                let held = check.held("location", &place.name);
                if (u16::from(level.level_min), u16::from(level.level_max)) != (place.level_min, place.level_max) { check.differs(held, &part, "level", &level.id, format!("its band is {}..{}; the tier's is {}..{}", level.level_min, level.level_max, place.level_min, place.level_max)); }
                let kept = place.encounter_table.map(|table| &check.world.encounter_tables[table.index()].groups).is_some_and(|groups| level.encounters.iter().all(|each| groups.iter().any(|group| hyphenated(&check.world.monsters[group.monster.index()].name) == each.monster)) && groups.iter().all(|group| level.encounters.iter().any(|each| hyphenated(&check.world.monsters[group.monster.index()].name) == each.monster && within(group.count, (u16::from(each.count_min), u16::from(each.count_max))))));
                if !kept { check.differs(held, &part, "level", &level.id, "its wandering groups are not the ones the tier has".to_owned()); }
            }
            // A tier the tree no longer has was taken out by hand if the tree keeps the floor's
            // first tier by hand; otherwise the card names a tier that never was.
            (true, None) => {
                let held = check.world.locations.iter().find(|place| hyphenated(&place.name) == labyrinth).is_some_and(|first| check.held("location", &first.name));
                check.differs(held, &part, "level", &level.id, "is a tier of the first floor that the tree does not have".to_owned());
            }
            (false, None) => if !within(level.level_min, bounds.deep_band) || !within(level.level_max, bounds.deep_band) { wrong(format!("its band {}..{} is outside {}..{}", level.level_min, level.level_max, bounds.deep_band.0, bounds.deep_band.1)); },
        }
        if let Some(below) = at.checked_sub(1).map(|below| floor.levels[below]) {
            if level.level_min < below.level_min || level.level_max < below.level_max { wrong("its band falls below the level before it".to_owned()); }
            if !within(i32::from(level.stair_difficulty) - i32::from(below.stair_difficulty), (30, 50)) { wrong(format!("its stair is found at {}; 30..50 above the {} of the level before", level.stair_difficulty, below.stair_difficulty)); }
        } else if !within(level.stair_difficulty, bounds.first_stair) { wrong(format!("the first stair is found at {}; {}..{}", level.stair_difficulty, bounds.first_stair.0, bounds.first_stair.1)); }
        let barred = if number == 1 { level.order == 2 } else { level.order == 1 && frontier_scale::has_field_boss(number) };
        match (&level.barred_by, barred) {
            (Some(boss), true) => if Some(boss.as_str()) != field_boss { wrong(format!("is barred by `{boss}`; the floor's field boss is `{}`", field_boss.unwrap_or_default())); },
            (None, true) => wrong("is the level the field boss bars, and says nobody bars it".to_owned()),
            (Some(_), false) => wrong("is barred; one level a floor is".to_owned()),
            (None, false) => {}
        }
        grounds(check, &part, "level", &level.id, &level.ground);
        meetings(check, &part, "level", &level.id, floor, &level.encounters, level.encounters_per_hour, if is_tier { (1, 1) } else { (1, 4) });
        if number != 1 && level.order < bounds.fresh_from && let Some(early) = level.encounters.iter().find(|each| fresh.contains(&each.monster.as_str())) { check.at(&part, "level", &level.id, format!("meets the new creature {} below the {} level", early.monster, ordinal(bounds.fresh_from))); }
        if number == 1 && level.order >= bounds.new_from && (!level.chests.is_empty() || level.encounters.iter().any(|each| !fresh.contains(&each.monster.as_str()) && each.monster != "ruin-kobold-sentinel")) { check.at(&part, "level", &level.id, "a new level of the first floor has no chest and meets the two new creatures or the sentinel".to_owned()); }
        for id in &level.chests {
            if let Some(first) = stood.insert(id, &level.id) { check.at(&part, "level", &level.id, format!("the chest {id} also stands on {first}")); }
            match check.world.chests.iter().find(|chest| hyphenated(&chest.name) == *id) {
                None => check.at(&part, "level", &level.id, format!("its chest `{id}` is no chest that exists")),
                Some(chest) => { let stands = hyphenated(&check.world.locations[chest.location.index()].name); if stands != level.id { check.differs(check.held("chest", &chest.name), &part, "level", &level.id, format!("its chest {id} stands in {stands} in the tree; a chest is where the life of its floor puts it")); } }
            }
        }
    }
    // The harder a chest is to find, the higher it stands.
    let found: Vec<(u8, u16)> = floor.levels.iter().flat_map(|level| level.chests.iter().filter_map(|id| check.world.chests.iter().find(|chest| hyphenated(&chest.name) == *id).map(|chest| (level.order, chest.searching_min)))).collect();
    if number != 1 && found.windows(2).any(|pair| pair[1].1 < pair[0].1) { check.problems.borrow_mut().push(format!("{part}: a chest that is easier to find stands above one that is harder")); }
    // A chest the life of the floor puts on a level is on that level's card, the first level's apart: what stood in the one zone the labyrinth was stays there unless a card moves it.
    for level in floor.levels.iter().skip(1) {
        for chest in check.world.chests.iter().filter(|chest| hyphenated(&check.world.locations[chest.location.index()].name) == level.id) { if !level.chests.contains(&hyphenated(&chest.name)) { check.differs(check.held("chest", &chest.name), &part, "level", &level.id, format!("the chest {} stands on it in the tree and its card does not list it", hyphenated(&chest.name))); } }
    }
    for card in &floor.grounds {
        if !floor.zones.iter().any(|zone| zone.id == card.zone) { check.at(&part, "zone-ground", &card.zone, "is the ground of no zone the pack rewrites".to_owned()); }
        if floor.grounds.iter().filter(|other| other.zone == card.zone).count() > 1 { check.at(&part, "zone-ground", &card.zone, "is written twice".to_owned()); }
        if card.note.trim().is_empty() { check.at(&part, "zone-ground", &card.zone, "has no note".to_owned()); }
        grounds(check, &part, "zone-ground", &card.zone, &card.ground);
    }
    let fresh_zones = before.alone || (number > 10 && before.zones.is_empty());
    for zone in floor.zones.iter().filter(|zone| zone.kind != ZoneKind::Labyrinth && !(fresh_zones && zone.kind == ZoneKind::BossRoom)) { if !floor.grounds.iter().any(|card| card.zone == zone.id) { check.problems.borrow_mut().push(format!("{part}: nothing says what the ground of {} is", zone.id)); } }
    let mut creatures: BTreeSet<&str> = floor.monsters.iter().map(|card| card.id.as_str()).chain(floor.bosses.iter().map(|card| card.id.as_str())).collect();
    for encounter in floor.zones.iter().flat_map(|zone| &zone.encounters).chain(floor.levels.iter().flat_map(|level| &level.encounters)) {
        if check.frontier_stray(number, &encounter.monster) { creatures.insert(&encounter.monster); }
    }
    for of in &floor.kinds {
        let id = format!("floor-{number:02}");
        if !creatures.contains(of.creature.as_str()) { check.at(&part, "creature-kinds", &id, format!("`{}` is no creature or boss of the floor's bestiary part", of.creature)); }
        if floor.kinds.iter().filter(|other| other.creature == of.creature).count() > 1 { check.at(&part, "creature-kinds", &id, format!("{} is written twice", of.creature)); }
        if !(1..=3).contains(&of.kinds.len()) || of.kinds.iter().any(|word| !check.creature_kind(word)) || of.kinds.iter().collect::<BTreeSet<_>>().len() != of.kinds.len() { check.at(&part, "creature-kinds", &id, format!("the kinds of {} are not one to three different words of the kinds the tree and the pack define", of.creature)); }
    }
    if !floor.kinds.is_empty() { for id in creatures { if !floor.kinds.iter().any(|of| of.creature == id) { check.problems.borrow_mut().push(format!("{part}: nothing says what kind of thing {id} is")); } } }
}

/// How a remedy or a field tool is made.
fn making(check: &Check, part: &str, kind: &str, id: &str, number: u8, rarity: &str, making: &Making, bounds: &Bounds) {
    let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / {kind} {id}: {what}"));
    if !CRAFTS.iter().any(|(craft, stations)| *craft == making.craft && stations.contains(&making.station.as_str())) { wrong(format!("is made by {} at a {}, which is no craft at its station", making.craft, making.station)); }
    let difficulty = match rarity { "common" => bounds.making_common, "uncommon" => bounds.making_uncommon, _ => { wrong(format!("rarity `{rarity}` is not common or uncommon")); return; } };
    if !within(making.difficulty, difficulty) { wrong(format!("making difficulty {} is outside {}..{} for a {rarity} thing", making.difficulty, difficulty.0, difficulty.1)); }
    if !within(making.minutes, (20, 120)) || !within(making.makes_qty, (1, 4)) { wrong("making takes 20..120 minutes and makes 1..4".to_owned()); }
    if making.ingredients.is_empty() && making.fuel.is_empty() && making.parts.is_empty() { wrong("is made from nothing".to_owned()); }
    for mix in &making.ingredients {
        match (&mix.id, &mix.group) {
            (Some(named), None) => {
                // An ingredient of the floor, or a staple, which is of no floor.
                let item = check.item(named).filter(|item| check.world.ingredients.iter().any(|def| def.item == item.id));
                let placed = |item: &a2_content::ItemKindDef| check.world.floors.iter().find(|floor| floor.items.contains(&item.id)).map(|floor| floor.number);
                if !item.is_some_and(|item| placed(item).is_none_or(|floor| floor <= number)) { wrong(format!("is made from `{named}`, which is no ingredient of floor {number} or below and no staple")); }
            }
            (None, Some(group)) => if !frontier_food_group(group) { wrong(format!("`{group}` is no food group")); },
            _ => wrong("an ingredient is one thing by id or any of a group, exactly one of the two".to_owned()),
        }
        if mix.qty == 0 { wrong("asks for none of an ingredient".to_owned()); }
    }
    for fuel in &making.fuel { if !STOCKS.contains(&fuel.stock.as_str()) || fuel.amount == 0 { wrong(format!("its fuel `{}` is no stock, or none of it", fuel.stock)); } }
    for need in &making.parts { if !PARTS.contains(&need.id.as_str()) || need.qty == 0 { wrong(format!("its part `{}` is no part, or none of it", need.id)); } }
}

fn shelf(check: &Check, number: u8, floor: &Floor, before: &Before, bounds: &Bounds) {
    let part = format!("floor-{number:02}-places");
    let sold = |id: &str, sold_by: &[String]| {
        if sold_by.is_empty() { !before.stock.iter().any(|(_, sells, _)| sells == id) }
        else { sold_by.len() == 1 && before.apothecaries.contains(&sold_by[0]) }
    };
    for card in &floor.remedies {
        let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / remedy {}: {what}", card.id));
        let nothing = |fields: &[bool]| fields.iter().all(|set| !set);
        let (heals, over, treats, gives, lasts) = (card.heals.is_some(), card.over_ticks.is_some(), card.treats.as_deref(), card.gives.as_deref(), card.lasts_ticks);
        let fits = match card.kind.as_str() {
            "slow-draught" => card.heals == Some(bounds.slow_heals) && card.over_ticks.is_some_and(|ticks| within(ticks, (1200, 3600))) && treats.is_none() && gives.is_none() && lasts.is_none(),
            "bandage" => treats.is_some_and(|status| check.afflicts(status)) && nothing(&[heals, over, gives.is_some(), lasts.is_some()]),
            "antidote" => treats.is_some_and(|status| check.afflicts(status)) && nothing(&[heals, over, gives.is_some()]) && lasts.is_none_or(|ticks| within(ticks, (300, 1200))),
            "tonic" => {
                let treatment = treats.is_some_and(|status| check.afflicts(status) || TOPICAL_TREATMENTS.contains(&status));
                let timed = matches!(gives, Some("hasted" | "braced")) && lasts.is_some_and(|ticks| within(ticks, (400, 900))) && matches!(treats, None | Some("winded" | "dazed" | "smoke-blind"));
                let treatment_only = treatment && gives.is_none() && lasts.is_none();
                (timed || treatment_only) && nothing(&[heals, over])
            }
            "nerve-draught" => treats == Some("shaken") && nothing(&[heals, over, gives.is_some(), lasts.is_some()]),
            "salve" | "poultice" => treats.is_some_and(|target| TOPICAL_TREATMENTS.contains(&target)) && nothing(&[heals, over, gives.is_some(), lasts.is_some()]),
            other => { wrong(format!("`{other}` is no kind of remedy the request lists")); true }
        };
        if !fits { wrong(format!("does not set the fields a {} sets, and only those, on their scales", card.kind)); }
        let old_kind = match (number, card.id.as_str()) {
            (4, "marsh-antivenom") | (7, "salt-bite-salve") | (8, "venom-leaf-paste") | (10, "viper-antidote") => Some("antidote"),
            (5, "shock-salts") => Some("nerve-draught"), (9, "wyvern-burn-salve") => Some("slow-draught"),
            (4, "boatmans-tonic") | (5, "stoneguard-tonic") | (6, "dust-eye-wash" | "surefoot-tonic") | (7, "riverwind-tonic") | (8, "bridgewalker-tonic") | (9, "ridge-tonic") | (10, "steady-hand-tonic") => Some("tonic"),
            _ => None,
        };
        if old_kind.is_some_and(|kind| card.kind != kind) { wrong(format!("its old shelf kind is {}; found {}", old_kind.unwrap(), card.kind)); }
        if number == 6 && ((card.id == "dust-eye-wash" && treats != Some("smoke-blind")) || (card.id == "surefoot-tonic" && treats.is_some())) { wrong("the eye wash treats smoke-blind and the surefoot tonic treats nothing".to_owned()); }
        if card.name.trim().is_empty() || card.describe.trim().is_empty() { wrong("has a name and a describe".to_owned()); }
        if !within(card.price, bounds.shelf_price) { wrong(format!("price {} is outside {}..{}", card.price, bounds.shelf_price.0, bounds.shelf_price.1)); }
        if let Some((_, _, price)) = before.stock.iter().find(|(_, sells, _)| *sells == card.id) && *price != card.price { wrong(format!("costs {}; it is rewritten at its price, {price}", card.price)); }
        if !sold(&card.id, &card.sold_by) { wrong(format!("is sold by the floor's apothecary, {}, and nobody else", before.apothecaries.join(" or "))); }
        making(check, &part, "remedy", &card.id, number, &card.rarity, &card.making, bounds);
    }
    let rewritten: Vec<&str> = floor.remedies.iter().filter(|card| before.items.contains(&card.id)).map(|card| card.kind.as_str()).collect();
    let fresh: Vec<&str> = floor.remedies.iter().filter(|card| !before.items.contains(&card.id)).map(|card| card.kind.as_str()).collect();
    if !before.alone && !floor.remedies.is_empty() {
        let mut kinds = rewritten.clone(); kinds.sort();
        let expected = match number { 5 => ["nerve-draught", "tonic"], 6 => ["tonic", "tonic"], 9 => ["slow-draught", "tonic"], _ => ["antidote", "tonic"] };
        if frontier_scale::RETIRED_FLOORS.contains(&number) && kinds != expected { check.problems.borrow_mut().push(format!("{part}: the floor's two remedies that did nothing must be {expected:?}; found {rewritten:?}")); }
        if fresh.len() != 2 || fresh[0] == fresh[1] || fresh.iter().any(|kind| rewritten.contains(kind)) { check.problems.borrow_mut().push(format!("{part}: the two new remedies are of two other kinds; found {fresh:?}")); }
    }
    for card in &floor.tools {
        let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / field-tool {}: {what}", card.id));
        match TOOLS.iter().find(|(kind, _, _)| *kind == card.kind) {
            None => wrong(format!("`{}` is no kind of field tool", card.kind)),
            Some((_, puts, lasts)) => if card.puts != *puts || !within(card.lasts_ticks, *lasts) { wrong(format!("a {} puts {puts} for {}..{} ticks", card.kind, lasts.0, lasts.1)); },
        }
        if card.name.trim().is_empty() || card.describe.trim().is_empty() { wrong("has a name and a describe".to_owned()); }
        if !within(card.price, bounds.shelf_price) { wrong(format!("price {} is outside {}..{}", card.price, bounds.shelf_price.0, bounds.shelf_price.1)); }
        if !sold(&card.id, &card.sold_by) { wrong(format!("is sold by the floor's apothecary, {}, and nobody else", before.apothecaries.join(" or "))); }
        making(check, &part, "field-tool", &card.id, number, &card.rarity, &card.making, bounds);
    }
    if floor.tools.len() == 2 && floor.tools[0].kind == floor.tools[1].kind { check.problems.borrow_mut().push(format!("{part}: the two field tools are of one kind")); }
    for card in &floor.utility_tools {
        let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / utility-tool {}: {what}", card.id));
        if card.name.trim().is_empty() || card.describe.trim().is_empty() { wrong("has a name and a describe".to_owned()); }
        if !within(card.price, bounds.shelf_price) { wrong(format!("price {} is outside {}..{}", card.price, bounds.shelf_price.0, bounds.shelf_price.1)); }
        if !sold(&card.id, &card.sold_by) { wrong(format!("is sold by the floor's apothecary, {}, and nobody else", before.apothecaries.join(" or "))); }
        making(check, &part, "utility-tool", &card.id, number, &card.rarity, &card.making, bounds);
    }
}

fn lodgings(check: &Check, number: u8, floor: &Floor, bounds: &Bounds, alone: bool) {
    let part = format!("floor-{number:02}-places");
    if floor.dwellings.is_empty() { return; }
    let locations: Vec<String> = check.world.floors.iter().filter(|def| def.number == number).flat_map(|def| &def.locations).map(|place| &check.world.locations[place.index()]).filter(|place| number >= 91 || matches!(place.kind, LocationKind::Town | LocationKind::Village)).map(|place| hyphenated(&place.name)).collect();
    for card in &floor.dwellings {
        let card: &Dwelling = card;
        let wrong = |what: String| check.problems.borrow_mut().push(format!("{part} / dwelling {}: {what}", card.id));
        if !locations.contains(&card.zone) { wrong(format!("is in `{}`, which is no valid lodging location of floor {number}", card.zone)); }
        let rent = match card.rung { Tenure::LetRoom => bounds.let_rent, Tenure::Lease => bounds.lease_rent, Tenure::Deed => { wrong("is a deed; the request asks for let rooms and leases".to_owned()); (0, u32::MAX) } };
        if !card.rent_weekly.is_some_and(|weekly| within(weekly, rent)) || card.price.is_some() { wrong(format!("its weekly rent is {}..{} and it has no price", rent.0, rent.1)); }
        if !within(card.beds, (1, 6)) || !within(card.comfort, (1, 5)) || !within(card.furnish_slots, (2, 8)) { wrong("is off its scales: beds 1..6, comfort 1..5, furnish_slots 2..8".to_owned()); }
        if card.features.iter().any(|feature| !FEATURES.contains(&feature.as_str())) || card.features.iter().collect::<BTreeSet<_>>().len() != card.features.len() { wrong("its features are of the request's list, none twice".to_owned()); }
        if alone && card.features.iter().any(|feature| feature == "garden") { wrong("has a garden, whose plot the tree cannot hold before the dwelling exists; take lodgings.kdl over by hand to add one".to_owned()); }
        if card.name.trim().is_empty() || card.describe.trim().is_empty() || card.drawback.trim().is_empty() { wrong("has a name, a describe and a drawback".to_owned()); }
    }
    if floor.dwellings.len() != bounds.dwellings { check.problems.borrow_mut().push(format!("{part}: has {} dwellings; the request asks for exactly {}", floor.dwellings.len(), bounds.dwellings)); }
    let beds = |zone: Option<&str>| floor.dwellings.iter().filter(|card| zone.is_none_or(|zone| card.zone == zone)).map(|card| card.beds).sum::<u32>();
    if let Some((total, distribution)) = bounds.bed_distribution {
        if beds(None) != total { check.problems.borrow_mut().push(format!("{part}: its dwellings have {} beds; the request asks for exactly {total}", beds(None))); }
        let spread: Vec<(&str, u32)> = match distribution {
            BedsIn::Named(named) => named.to_vec(),
            BedsIn::EachSettlement => locations.iter().map(|location| (location.as_str(), BedsIn::least_each(total, locations.len()))).collect(),
        };
        for (zone, least) in spread { if beds(Some(zone)) < least { check.problems.borrow_mut().push(format!("{part}: {} of the new beds are in {zone}; at least {least}", beds(Some(zone)))); } }
    }
    if (4..=90).contains(&number) && !floor.dwellings.iter().any(|card| card.rung == Tenure::Lease && card.beds == 6 && card.features.iter().any(|feature| feature == "kitchen") && card.features.iter().any(|feature| matches!(feature.as_str(), "forge" | "cellar"))) { check.problems.borrow_mut().push(format!("{part}: no six-bed lease has a kitchen and a forge or cellar for a guild hall")); }
}

/// What is already imported still finds what it names: a key its creature and the part
/// of the body it is taken from, an ingredient the creature that leaves it.
fn imported(check: &Check, number: u8, floor: &Floor) {
    let part = format!("floor-{number:02}-bestiary");
    let named = |item: &a2_content::ItemKindDef| hyphenated(&item.name);
    let card_of = |id: &str| floor.monsters.iter().copied().find(|card| card.id == id).or_else(|| floor.bosses.iter().find(|card| card.id == id).map(|card| &card.creature));
    let mut problems = Vec::new();
    for key in &check.world.keys {
        let (creature, boss) = match key.from { Origin::Drop(monster) => (hyphenated(&check.world.monsters[monster.index()].name), false), Origin::BossPart(boss) => (hyphenated(&check.world.bosses[boss.index()].name), true), _ => continue };
        let Some(card) = card_of(&creature) else { continue; };
        let is_boss = floor.bosses.iter().any(|known| known.id == creature);
        if is_boss != boss { problems.push(format!("{part} / {} {creature}: the key {} is imported as {} and this is {}", if is_boss { "boss" } else { "monster" }, named(&check.world.items[key.item.index()]), if boss { "a part of a boss" } else { "a drop from a creature" }, if is_boss { "a boss" } else { "a creature" })); }
        let Some(harvest) = &key.harvest else { continue; };
        let found = check.plan(&card.body).and_then(|parts| parts.into_iter().find(|(name, _)| *name == harvest.part));
        match found {
            None => problems.push(format!("{part} / monster {creature}: the key {} is taken from its `{}`, which its body plan `{}` does not have", named(&check.world.items[key.item.index()]), harvest.part, card.body)),
            Some((_, severable)) => if harvest.state == HarvestState::Severed && !severable { problems.push(format!("{part} / monster {creature}: the key {} wants its `{}` severed, and that part of a `{}` cannot be", named(&check.world.items[key.item.index()]), harvest.part, card.body)); },
        }
        let listed = card.breakable.iter().find(|breakable| breakable.part == harvest.part);
        if frontier_scale::LADDER_FLOORS.contains(&number) && harvest.state != HarvestState::Intact {
            if listed.and_then(|breakable| breakable.drop.as_deref()) != Some(named(&check.world.items[key.item.index()]).as_str()) { problems.push(format!("{part} / {} {creature}: breaking its `{}` should drop the key {}", if is_boss { "boss" } else { "monster" }, harvest.part, named(&check.world.items[key.item.index()]))); }
        }
    }
    for ingredient in &check.world.ingredients {
        let Origin::Drop(monster) = ingredient.from else { continue; };
        let creature = hyphenated(&check.world.monsters[monster.index()].name);
        if floor.bosses.iter().any(|known| known.id == creature) { problems.push(format!("{part} / boss {creature}: the ingredient {} is imported as a drop from it, and it is a boss now", named(&check.world.items[ingredient.item.index()]))); }
    }
    check.problems.borrow_mut().extend(problems);
}

/// No text of the pack is a near-copy of another: every piece of prose against every other.
fn near_copies<'a>(check: &Check, parts: &'a [Part]) {
    let mut prose: Vec<(&str, &'static str, String, &'static str, &str)> = Vec::new();
    for part in parts {
        for card in &part.cards {
            let (kind, id) = (card.kind(), card.id());
            let mut say = |field: &'static str, text: &'a str| prose.push((&part.part, kind, id.clone(), field, text));
            match card {
                Card::Move(card) => say("description", &card.description),
                Card::Monster(card) => { say("lore", &card.lore); say("tell", &card.tell); say("behavior notes", &card.behavior.notes); }
                Card::Boss(card) => { say("lore", &card.creature.lore); say("tell", &card.creature.tell); say("behavior notes", &card.creature.behavior.notes); for phase in &card.phases { say("phase behavior", &phase.behavior); } }
                Card::Weapon(card) => say("flavor", &card.flavor),
                Card::Armor(card) => say("flavor", &card.flavor),
                Card::Zone(card) => say("description", &card.description),
                Card::Level(card) => { say("describe", &card.describe); say("holds", &card.holds); }
                Card::ZoneGround(card) => say("note", &card.note),
                Card::Remedy(card) => say("describe", &card.describe),
                Card::FieldTool(card) => say("describe", &card.describe),
                Card::UtilityTool(card) => say("describe", &card.describe),
                Card::Dwelling(card) => { say("describe", &card.describe); say("drawback", &card.drawback); }
                Card::BodyPlan(_) | Card::CreatureKinds(_) | Card::GameSpecies(_) | Card::MaterialSource(_) => {}
            }
        }
    }
    prose.retain(|(.., text)| text.chars().count() > SHORTEST_PROSE);
    let texts = crate::near::prepare(&prose.iter().map(|(.., text)| *text).collect::<Vec<_>>());
    for later in 0..texts.len() {
        for earlier in 0..later {
            let Some(alike) = crate::near::likeness(&texts[earlier], &texts[later], NEAR_COPY) else { continue; };
            let ((part, kind, id, field, _), (_, other_kind, other, other_field, _)) = (&prose[later], &prose[earlier]);
            check.problems.borrow_mut().push(format!("{part} / {kind} {id}: its {field} is a near-copy of the {other_field} of {other_kind} {other} ({}.{:03} alike)", alike / 1000, alike % 1000));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::TavernSession;
    use crate::import::tests::{root, replaceable_tree};

    #[test]
    fn frontier_food_groups_follow_content_groups_except_bait_and_game_meat() {
        for group in FoodGroup::ALL {
            assert_eq!(frontier_food_group(group.name()), !matches!(*group, FoodGroup::Bait | FoodGroup::Game), "frontier cards follow a2_content::FoodGroup except bait and game meat");
        }
    }

    #[test]
    fn built_in_control_statuses_can_be_applied_to_a_target() {
        let check = probe();
        assert!(check.afflicts("disarmed"));
        assert!(check.afflicts("taunted"));
    }

    #[test]
    fn a_floor_card_without_old_zones_accepts_new_country_zones() {
        let crate::pack::Pack::Arsenal(arsenal, frontier) = crate::pack::read(&[root().join("content/cards/crown"), root().join("content/cards/pack-93")]).unwrap() else { panic!("floor 93 is an arsenal and frontier pack") };
        let have = shipped();
        let result = check(&frontier, &arsenal, &have.tree, &have.authored, &have.world, &have.own, &have.kept);
        assert!(!result.problems.iter().any(|problem| problem.contains("floor-93-country: has 7 zone cards")), "{:#?}", result.problems);
        assert!(!result.problems.iter().any(|problem| problem.contains("is no zone the floor has; a zone is rewritten under its id")), "{:#?}", result.problems);
    }

    #[test]
    fn later_frontier_creatures_can_be_met_as_strays_without_becoming_kinds() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-92")]).unwrap() else { panic!("floor 92 is a frontier pack") };
        let base = probe();
        let check = Check { frontier: &frontier, arsenal: &[], tree: base.tree, authored: base.authored, world: base.world, own: &[], kept: &[], problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) };
        assert!(!check.creature_kind("pruner-hob"));
        assert!(!check.frontier_stray(92, "pruner-hob"));
        assert!(check.frontier_stray(91, "pruner-hob"));
        let encounter = Encounter { monster: "pruner-hob".to_owned(), count_min: 1, count_max: 1, weight: 100 };
        meetings(&check, "floor-91-country", "zone", "tower", &Floor::default(), &[encounter], 1, (1, 4));
        assert!(said(&check, "which is no creature of the floor").is_empty());
    }

    #[test]
    fn material_sources_need_a_floor_material_and_a_local_harvest_origin() {
        let check = probe();
        let definition = check.world.floors.iter().find(|floor| floor.number == 2).unwrap();
        let material = check.world.materials.iter().find(|material| definition.items.contains(&material.item)).unwrap();
        let item = hyphenated(&check.world.items[material.item.index()].name);
        let field = check.places(2).into_iter().find(|place| place.kind == LocationKind::Field).unwrap();
        let source = crate::frontier::MaterialSourceCard { item: item.clone(), floor: 2, sources: vec![MaterialOrigin::Forage(hyphenated(&field.name))] };
        let floor = Floor { material_sources: vec![&source], ..Floor::default() };
        material_sources(&check, 2, &floor);
        assert!(check.problems.borrow().is_empty(), "{:#?}", check.problems.borrow());
        assert!(check.material_sources_needed(2, Some(&Floor::default())) > 0);

        check.problems.borrow_mut().clear();
        let invalid = crate::frontier::MaterialSourceCard { item, floor: 2, sources: vec![MaterialOrigin::Game("no-game".to_owned())] };
        let floor = Floor { material_sources: vec![&invalid], ..Floor::default() };
        material_sources(&check, 2, &floor);
        assert!(said(&check, "game source `no-game` is not found").len() == 1);
    }

    #[test]
    fn a_recipe_may_use_an_ingredient_from_a_lower_floor() {
        let check = probe();
        let definition = check.world.floors.iter().find(|floor| floor.number == 2).unwrap();
        let item = check.world.items.iter().find(|item| definition.items.contains(&item.id) && check.world.ingredients.iter().any(|ingredient| ingredient.item == item.id)).unwrap();
        let making_card = Making { craft: "mixing".to_owned(), station: "kitchen".to_owned(), difficulty: 100, minutes: 40, makes_qty: 1, ingredients: vec![crate::frontier::Mix { id: Some(hyphenated(&item.name)), group: None, qty: 1 }], fuel: Vec::new(), parts: Vec::new() };
        making(&check, "floor-03-places", "remedy", "lower-floor-recipe", 3, "common", &making_card, &bounds(3).unwrap());
        assert!(said(&check, "no ingredient of floor 3 or below").is_empty(), "{:#?}", check.problems.borrow());
    }

    /// The replaceable arsenal import with its first three floors built, and what it keeps by hand.
    struct Shipped { arsenal: Vec<PackPart>, tree: Inventory, authored: Inventory, world: Content, own: Vec<(String, String, String)>, kept: Vec<(String, String, String)> }

    fn shipped() -> &'static Shipped {
        static SHIPPED: std::sync::OnceLock<Shipped> = std::sync::OnceLock::new();
        SHIPPED.get_or_init(|| {
            let dir = replaceable_tree("frontier-check");
            let reading = crate::import::Reading::of(&dir, &[1, 2, 3].into()).unwrap();
            let world = a2_cardinal::compile(reading.path()).unwrap();
            let tree = Inventory::of(&world, &a2_cardinal::battle::compile_battle_unlocked(reading.path()).unwrap().0);
            let own = crate::import::brought(reading.path(), crate::import::owns).unwrap();
            let kept = crate::import::taken_over(reading.path(), crate::import::any_path).unwrap();
            let crate::pack::Pack::Arsenal(arsenal, _) = crate::pack::read(&[root().join("content/cards/pack-01")]).unwrap() else { panic!("pack 01 is an arsenal pack") };
            std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
            Shipped { arsenal, authored: tree.clone().without(&own), tree, world, own, kept }
        })
    }

    /// Pack 04 as received (`parts`) or as imported (`corrected`).
    fn pack(dir: &str) -> Vec<Part> {
        crate::cards::files(&root().join("content/cards/pack-04").join(dir)).unwrap().iter().map(|path| {
            let text = std::fs::read_to_string(path).unwrap();
            let mut part: Part = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            part.lacking = crate::frontier::missing_fields(&text);
            part
        }).collect()
    }

    fn checked(parts: &[Part]) -> Checked { let have = shipped(); check(parts, &have.arsenal, &have.tree, &have.authored, &have.world, &have.own, &have.kept) }

    /// Checked as though the tree kept nothing by hand, so that every rule that holds a
    /// card to the tree names a difference as a mistake.
    fn checked_as_imported(parts: &[Part]) -> Checked { let have = shipped(); check(parts, &have.arsenal, &have.tree, &have.authored, &have.world, &have.own, &[]) }

    fn quiet_zone(kind: ZoneKind, safe: bool) -> ZoneCard {
        ZoneCard {
            id: "quiet-place".into(), floor: 11, name: "Quiet Place".into(), kind, safe, hidden: false, level_min: 11, level_max: 12,
            description: "A sheltered place with no combat encounters.".into(), connects: Vec::new(), encounters: Vec::new(), encounters_per_hour: 0,
            inn_price: None, tavern_sessions: None,
        }
    }

    #[test]
    fn a_sparse_habitat_can_have_one_encounter_group() {
        let parts = pack("corrected");
        let floors = crate::frontier::by_floor(&parts);
        let floor = floors.values().find(|floor| !floor.monsters.is_empty()).unwrap();
        let check = isolated_check();
        let encounter = crate::cards::Encounter { monster: floor.monsters[0].id.clone(), count_min: 1, count_max: 1, weight: 100 };
        meetings(&check, "floor-96-country", "zone", "the-rack-walk", floor, &[encounter], 1, (1, 4));
        assert!(check.problems.borrow().is_empty());
    }

    fn isolated_check() -> Check<'static> {
        let have = shipped();
        Check { frontier: &[], arsenal: &have.arsenal, tree: &have.tree, authored: &have.authored, world: &have.world, own: &have.own, kept: &have.kept, problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) }
    }

    #[test]
    fn broken_is_an_accepted_frontier_ground() {
        let check = isolated_check();
        grounds(&check, "floor-89-places", "zone-ground", "net-valley", &["broken".to_owned()]);
        assert!(check.problems.borrow().is_empty(), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn slick_is_an_accepted_frontier_ground() {
        let check = isolated_check();
        grounds(&check, "floor-97-places", "zone-ground", "middle-court", &["slick".to_owned()]);
        assert!(check.problems.borrow().is_empty(), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn explicit_quiet_zones_and_safe_settlements_have_no_encounter_rate() {
        let mut zone = quiet_zone(ZoneKind::Field, false);
        let mut other = quiet_zone(ZoneKind::Field, false);
        other.id = "other-quiet-place".into();
        other.name = "Other Quiet Place".into();
        let floor = Floor { zones: vec![&zone, &other], ..Floor::default() };
        let before = Before { alone: true, ..Before::default() };
        let check = isolated_check();
        country(&check, 11, &floor, &before, &bounds(11).unwrap());
        assert!(check.problems.borrow().is_empty(), "{:#?}", check.problems.borrow());

        let same_encounters = [Encounter { monster: "quiet-creature".into(), count_min: 1, count_max: 1, weight: 100 }];
        assert!(same_meeting(&same_encounters, &same_encounters));
        assert!(!same_meeting(&[], &[]));

        zone.kind = ZoneKind::Town;
        zone.safe = true;
        zone.inn_price = Some(900_000);
        zone.tavern_sessions = Some(vec![
            TavernSession { opens_at: 450, closes_at: 540 },
            TavernSession { opens_at: 1050, closes_at: 1230 },
        ]);
        let floor = Floor { zones: vec![&zone], ..Floor::default() };
        let check = isolated_check();
        country(&check, 11, &floor, &before, &bounds(11).unwrap());
        assert!(check.problems.borrow().is_empty(), "{:#?}", check.problems.borrow());

        zone.tavern_sessions = Some(vec![
            TavernSession { opens_at: 450, closes_at: 700 },
            TavernSession { opens_at: 600, closes_at: 800 },
        ]);
        let floor = Floor { zones: vec![&zone], ..Floor::default() };
        let check = isolated_check();
        country(&check, 11, &floor, &before, &bounds(11).unwrap());
        assert!(check.problems.borrow().iter().any(|problem| problem.contains("tavern sessions overlap or are out of order")), "{:#?}", check.problems.borrow());

        zone.kind = ZoneKind::Field;
        let floor = Floor { zones: vec![&zone], ..Floor::default() };
        let check = isolated_check();
        country(&check, 11, &floor, &before, &bounds(11).unwrap());
        assert!(check.problems.borrow().iter().any(|problem| problem.contains("a safe zone is a quiet town or village")), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn identical_encounters_can_repeat_inside_one_labyrinth() {
        let encounters = [Encounter { monster: "stair-guard".into(), count_min: 1, count_max: 4, weight: 100 }];
        assert!(same_meeting(&encounters, &encounters));
        assert!(repeated_labyrinth_meeting("level", Some("ruby-stair"), "level", Some("ruby-stair")));
        assert!(!repeated_labyrinth_meeting("level", Some("ruby-stair"), "level", Some("the-mews")));
        assert!(!repeated_labyrinth_meeting("zone", None, "level", Some("ruby-stair")));
    }

    #[test]
    fn quiet_places_have_no_meeting_signature_and_need_zero_rate() {
        let have = shipped();
        let check = Check { frontier: &[], arsenal: &have.arsenal, tree: &have.tree, authored: &have.authored, world: &have.world, own: &have.own, kept: &have.kept, problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) };
        let floor = Floor::default();
        meetings(&check, "floor-93-country", "zone", "park-pale", &floor, &[], 0, (2, 4));
        assert!(check.problems.borrow().is_empty());
        meetings(&check, "floor-93-country", "zone", "park-pale", &floor, &[], 1, (2, 4));
        assert!(check.problems.borrow().iter().any(|problem| problem.contains("has 0 wandering groups; 2..4")));
        assert!(!same_meeting(&[], &[]));
    }

    #[test]
    fn field_boss_key_rewards_must_belong_to_the_boss() {
        let mut parts = pack("corrected");
        let valid = checked(&parts);
        assert!(valid.problems.is_empty(), "{:#?}", valid.problems);
        let boss_name = "Nephila Regina";
        let key = shipped().world.keys.iter().find(|key| {
            let Origin::BossPart(boss) = key.from else { return false; };
            shipped().world.bosses[boss.index()].name == boss_name
        }).unwrap();
        let reward = hyphenated(&shipped().world.items[key.item.index()].name);
        let boss_id = hyphenated(boss_name);
        {
            let Card::Boss(boss) = parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| matches!(card, Card::Boss(card) if card.id == boss_id)).unwrap() else { unreachable!() };
            boss.reward = reward;
        }
        let found = checked(&parts).problems;
        assert!(!found.iter().any(|problem| problem.contains("its reward") && problem.contains("not a trophy or key")), "{found:#?}");

        {
            let Card::Boss(boss) = parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| matches!(card, Card::Boss(card) if card.id == boss_id)).unwrap() else { unreachable!() };
            boss.reward = "nerius-black-heartwood".to_owned();
        }
        let found = checked(&parts).problems;
        assert!(found.iter().any(|problem| problem.contains("its reward `nerius-black-heartwood` is not a trophy or key of this boss")), "{found:#?}");

        {
            let Card::Boss(boss) = parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| matches!(card, Card::Boss(card) if card.id == boss_id)).unwrap() else { unreachable!() };
            boss.reward = "nerius-cleaver".to_owned();
        }
        let found = checked(&parts).problems;
        assert!(found.iter().any(|problem| problem.contains("its reward `nerius-cleaver` is not a trophy or key of this boss")), "{found:#?}");
    }

    #[test]
    fn field_boss_key_rewards_accept_a_leading_article() {
        let have = shipped();
        let mut world = have.world.clone();
        let boss_name = "Nephila Regina";
        let (boss, reward) = world.keys.iter().find_map(|key| {
            let Origin::BossPart(boss) = key.from else { return None; };
            (world.bosses[boss.index()].name == boss_name).then(|| (boss, hyphenated(&world.items[key.item.index()].name)))
        }).unwrap();
        let boss_id = hyphenated(boss_name);
        world.bosses[boss.index()].name = format!("The {boss_name}");
        let mut parts = pack("corrected");
        {
            let Card::Boss(card) = parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| matches!(card, Card::Boss(card) if card.id == boss_id)).unwrap() else { unreachable!() };
            card.title = world.bosses[boss.index()].name.clone();
            card.creature.name = card.title.clone();
            card.reward = reward;
        }
        let found = check(&parts, &have.arsenal, &have.tree, &have.authored, &world, &have.own, &have.kept).problems;
        assert!(!found.iter().any(|problem| problem.contains("its reward") && problem.contains("not a trophy or key")), "{found:#?}");
    }

    #[test]
    fn harvested_bulk_materials_do_not_need_creature_drops() {
        let have = shipped();
        let field = have.world.locations.iter().find(|location| location.kind == LocationKind::Field).unwrap();
        let game = have.world.game.first().unwrap();
        for source in [
            crate::cards::Source { how: SourceKind::Forage, from: Some(hyphenated(&field.name)) },
            crate::cards::Source { how: SourceKind::Game, from: Some(hyphenated(&game.name)) },
            crate::cards::Source { how: SourceKind::Garden, from: None },
        ] {
            let mut parts = pack("corrected");
            for monster in parts.iter_mut().flat_map(|part| &mut part.cards).filter_map(|card| match card { Card::Monster(monster) => Some(monster), _ => None }) {
                monster.drops.retain(|drop| drop.item != "windwasp-wing");
            }
            let mut arsenal = have.arsenal.clone();
            arsenal.push(PackPart { part: "floor-02".into(), cards: vec![Arsenal::Item(crate::cards::ItemCard {
                id: "windwasp-wing".into(), name: "Windwasp Wing".into(), floor: 2, kind: crate::cards::ItemKind::Material,
                rarity: Rarity::Common, buy_price: None, sell_price: 1, effect: None, sources: vec![source], used_for: "test material".into(),
            })] });
            let result = check(&parts, &arsenal, &have.tree, &have.authored, &have.world, &have.own, &have.kept);
            assert!(!result.problems.iter().any(|problem| problem.contains("has no source for the floor's bulk material windwasp-wing")), "{:#?}", result.problems);
        }
    }

    #[test]
    fn intact_keys_from_ordinary_creatures_need_a_real_body_part_not_a_breakable() {
        let mut parts = pack("corrected");
        let have = shipped();
        let check = Check { frontier: &[], arsenal: &have.arsenal, tree: &have.tree, authored: &have.authored, world: &have.world, own: &have.own, kept: &have.kept, problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) };
        let (number, creature, body_part) = check.world.keys.iter().find_map(|key| {
            let Origin::Drop(monster) = key.from else { return None; };
            let harvest = key.harvest.as_ref()?;
            if harvest.state != HarvestState::Intact { return None; }
            let monster = &check.world.monsters[monster.index()];
            let id = hyphenated(&monster.name);
            let card = parts.iter().flat_map(|part| &part.cards).find_map(|card| match card { Card::Monster(card) if card.id == id => Some(card), _ => None })?;
            let part_exists = check.plan(&card.body).is_some_and(|parts| parts.iter().any(|(part, _)| *part == harvest.part));
            (part_exists && card.breakable.iter().any(|part| part.part == harvest.part)).then_some((card.floor, id, harvest.part.clone()))
        }).expect("a shipped intact creature key has a frontier monster card");
        let Card::Monster(monster) = parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| matches!(card, Card::Monster(card) if card.id == creature)).unwrap() else { unreachable!() };
        monster.breakable.retain(|breakable| breakable.part != body_part);
        let mut floor = Floor::default();
        let Card::Monster(monster) = parts.iter().flat_map(|part| &part.cards).find(|card| matches!(card, Card::Monster(card) if card.id == creature)).unwrap() else { unreachable!() };
        floor.monsters.push(monster);
        imported(&check, number, &floor);
        assert!(said(&check, "not listed in `breakable`").is_empty(), "{:#?}", check.problems.borrow());
        assert!(said(&check, "which its body plan").is_empty(), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn broken_part_keys_from_ordinary_creatures_match_their_harvest() {
        let have = shipped();
        let check = Check { frontier: &[], arsenal: &have.arsenal, tree: &have.tree, authored: &have.authored, world: &have.world, own: &have.own, kept: &have.kept, problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) };
        let (creature, part, item) = check.world.keys.iter().find_map(|key| {
            let Origin::Drop(monster) = key.from else { return None; };
            let harvest = key.harvest.as_ref()?;
            (harvest.state != HarvestState::Intact).then(|| (
                check.world.monsters[monster.index()].name.clone(),
                harvest.part.clone(),
                hyphenated(&check.world.items[key.item.index()].name),
            ))
        }).expect("a shipped ordinary creature has a broken-part key");

        assert!(broken_key(&check, &creature, &part, &item));
        assert!(!broken_key(&check, &creature, &part, "not-that-key"));
    }

    #[test]
    fn bosses_may_have_no_reinforcement_phase_but_not_two() {
        let mut parts = pack("corrected");
        for boss in parts.iter_mut().flat_map(|part| &mut part.cards).filter_map(|card| match card { Card::Boss(boss) => Some(boss), _ => None }) {
            for phase in &mut boss.phases { phase.adds.clear(); }
        }
        assert!(checked(&parts).problems.iter().all(|problem| !problem.contains("phase has reinforcements")));

        let mut parts = pack("corrected");
        let Card::Boss(boss) = parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| matches!(card, Card::Boss(card) if card.id == "nephila-regina")).unwrap() else { unreachable!() };
        let adds = vec![crate::cards::Reinforcement { monster: "mist-moth".to_owned(), count: 1, per_raiders: 0 }];
        boss.phases[0].adds = adds.clone();
        boss.phases[1].adds = adds;
        assert!(checked(&parts).problems.iter().any(|problem| problem.contains("at most one phase has reinforcements")));
    }

    #[test]
    fn floor_90_ball_beetle_keeps_its_two_booked_phases() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-90")]).unwrap() else { panic!("floor 90 is a frontier pack") };
        let floors = by_floor(&frontier);
        let floor = floors.get(&90).unwrap();
        let boss = floor.bosses.iter().find(|boss| boss.id == "pugroll-the-ball-beetle").unwrap();
        assert_eq!(boss.phases.len(), 2);
        let before = Before { lord: boss.id.clone(), ..Before::default() };
        let check = probe();
        bestiary(&check, 90, floor, &before, &bounds(90).unwrap());
        assert!(!said(&check, "has 2 phases; a floor boss has 3").iter().any(|problem| problem.contains("pugroll-the-ball-beetle")));
    }

    #[test]
    fn floor_90_last_ridge_leads_to_the_whistling_hall_entry() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-90")]).unwrap() else { panic!("floor 90 is a frontier pack") };
        let floors = by_floor(&frontier);
        let floor = floors.get(&90).unwrap();
        let first = floor.levels.first().unwrap();
        assert_eq!((first.id.as_str(), first.labyrinth.as_str()), ("the-whistling-hall", "the-whistling-hall"));
        assert!(floor.zones.iter().any(|zone| zone.id == "the-last-ridge" && zone.connects.iter().any(|way| way.to == first.id && way.minutes == 15)));
        let check = probe();
        ids(&check, &frontier);
        connected(&check, 90, floor);
        assert!(!said(&check, "entered from 2 zones").iter().any(|problem| problem.contains("entered from 2 zones")));
    }

    #[test]
    fn a_later_labyrinth_connection_is_opened_by_a_floor_boss() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-98")]).unwrap() else { panic!("floor 98 is a frontier pack") };
        let floors = by_floor(&frontier);
        let floor = floors.get(&98).unwrap();
        let gallery = floor.zones.iter().find(|zone| zone.id == "keeper-gallery").unwrap();
        let way = gallery.connects.iter().find(|way| way.to == "feed-tower-level-3").unwrap();
        assert_eq!(way.barred_by.as_deref(), Some("the-gallery-tiger"));
        let check = isolated_check();
        fresh_zone(&check, "floor-98-country", 98, floor, gallery, &bounds(98).unwrap());
        assert!(!said(&check, "a later level").iter().any(|problem| problem.contains("keeper-gallery")), "{:#?}", check.problems.borrow());

        let mut open = (*gallery).clone();
        open.connects.iter_mut().find(|way| way.to == "feed-tower-level-3").unwrap().barred_by = None;
        check.problems.borrow_mut().clear();
        fresh_zone(&check, "floor-98-country", 98, floor, &open, &bounds(98).unwrap());
        assert!(said(&check, "a later level").iter().any(|problem| problem.contains("keeper-gallery") && problem.contains("boss of floor 98")));
    }

    #[test]
    fn floor_93_bosses_keep_their_booked_move_and_phase_counts() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-93")]).unwrap() else { panic!("floor 93 is a frontier pack") };
        let floors = by_floor(&frontier);
        let floor = floors.get(&93).unwrap();
        let check = probe();
        bestiary(&check, 93, floor, &Before { lord: "unhunted-stag".to_owned(), ..Before::default() }, &bounds(93).unwrap());
        assert!(!said(&check, "has 3 moves; the request asks for").iter().any(|problem| problem.contains("head-parker")));
        assert!(!said(&check, "has 4 moves; the request asks for").iter().any(|problem| problem.contains("unhunted-stag")));
        assert!(!said(&check, "has 2 phases; a floor boss has 3").iter().any(|problem| problem.contains("unhunted-stag")));
    }

    #[test]
    fn crown_boss_move_and_phase_counts_follow_the_books() {
        for (floor, lord, moves, phases) in [(94, false, 2, 2), (94, true, 4, 3), (98, false, 3, 2), (98, true, 5, 2), (99, false, 4, 2), (99, true, 4, 2)] {
            assert_eq!((expected_boss_moves(floor, lord), expected_boss_phases(floor, lord)), (moves, phases), "floor {floor}, lord {lord}");
        }
    }

    #[test]
    fn floor_98_keeps_both_book_named_forks_as_spears() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-98")]).unwrap() else { panic!("floor 98 is a frontier pack") };
        let floors = by_floor(&frontier);
        let check = isolated_check();
        country(&check, 98, floors.get(&98).unwrap(), &Before::default(), &bounds(98).unwrap());
        assert!(said(&check, "is a second spear").is_empty(), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn book_backed_zones_may_share_an_encounter_roster() {
        assert!(book_backed_shared_meeting(96, "level", "pike-hall", "zone", "rack-walk"));
        assert!(book_backed_shared_meeting(99, "zone", "the-hutch-court", "zone", "the-cote-leads"));
        assert!(!book_backed_shared_meeting(97, "zone", "lantern-stair", "zone", "core-mausoleum"));
    }

    #[test]
    fn floor_93_shop_cards_use_the_kept_tack_room_as_their_source() {
        let crate::pack::Pack::Arsenal(arsenal, _) = crate::pack::read(&[root().join("content/cards/pack-93")]).unwrap() else { panic!("floor 93 is a frontier pack") };
        let have = shipped();
        let reading = crate::import::Reading::whole(&root().join("content")).unwrap();
        let world = a2_cardinal::compile(reading.path()).unwrap();
        let own = crate::import::brought(reading.path(), crate::import::owns).unwrap();
        let check = Check { frontier: &[], arsenal: &arsenal, tree: &have.tree, authored: &have.authored, world: &world, own: &own, kept: &have.kept, problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) };
        let before = check.before(93);
        assert_eq!(before.smiths, ["park-lodge-tack-room"]);
        assert!(before.armorers.iter().any(|vendor| vendor == "park-lodge-tack-room"));
        assert!(!before.stock.iter().any(|(_, item, _)| item == "pale-bill"));
    }

    #[test]
    fn floor_91_home_ground_keeps_its_five_booked_species() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-91")]).unwrap() else { panic!("floor 91 is a frontier pack") };
        let floors = by_floor(&frontier);
        let floor = floors.get(&91).unwrap();
        let check = probe();
        country(&check, 91, floor, &Before::default(), &bounds(91).unwrap());
        assert!(!said(&check, "home-ground: has 5 wandering groups").iter().any(|problem| problem.contains("has 5 wandering groups")));
    }

    #[test]
    fn floor_92_false_stories_have_separate_lookalike_moves() {
        let crate::pack::Pack::Arsenal(_, frontier) = crate::pack::read(&[root().join("content/cards/pack-92")]).unwrap() else { panic!("floor 92 is a frontier pack") };
        let floors = by_floor(&frontier);
        let floor = floors.get(&92).unwrap();
        assert_eq!(floor.moves.len(), 12);
        for (boss_id, phase_move, rumor_move) in [
            ("the-prize-marrow", "prize-marrow-pulp-spray", "prize-marrow-hollow-knock"),
            ("the-larder-hob", "larder-hob-garlic-smoke", "larder-hob-garlic-ruse"),
        ] {
            let boss = floor.bosses.iter().find(|boss| boss.id == boss_id).unwrap();
            assert_eq!(boss.rumor.moves, [rumor_move]);
            assert!(boss.phases.iter().any(|phase| phase.moves.iter().any(|id| id == phase_move)));
            assert!(boss.phases.iter().all(|phase| !phase.moves.iter().any(|id| id == rumor_move)));
            let lookalike = floor.moves.iter().find(|card| card.id == rumor_move).unwrap();
            assert_eq!(lookalike.lookalike_of.as_deref(), Some(phase_move));
        }
        let larder_mouse = floor.monsters.iter().find(|monster| monster.id == "larder-mouse").unwrap();
        let plum_hornet = floor.monsters.iter().find(|monster| monster.id == "plum-hornet").unwrap();
        assert!(larder_mouse.hide.is_some_and(|hide| [hide.slash, hide.pierce, hide.blunt, hide.fire] == [0; 4]));
        assert!(plum_hornet.hide.is_some_and(|hide| [hide.slash, hide.pierce, hide.blunt, hide.fire] == [0; 4]));
        assert_eq!(floor.bosses.iter().find(|boss| boss.id == "the-larder-hob").unwrap().creature.breakable[0].part, "torso");
    }

    #[test]
    fn upper_floor_scales_keep_their_own_prices_and_level_bands() {
        for (floor, top, price, band) in [
            (4, 23, (614, 768), (21, 24)), (5, 27, (983, 1229), (25, 28)),
            (6, 31, (1573, 1966), (29, 32)), (7, 35, (2517, 3146), (33, 36)),
            (8, 39, (4027, 5033), (37, 40)), (9, 43, (6442, 8053), (41, 44)),
            (10, 48, (10308, 12885), (46, 49)),
        ] {
            let bounds = bounds(floor).unwrap_or_else(|| panic!("floor {floor} has bounds"));
            assert_eq!((bounds.top, bounds.shop_price, bounds.deep_band), (top, price, band));
            assert_eq!(bounds.bed_distribution.map(|(beds, _)| beds), Some(42));
        }
    }

    #[test]
    fn the_pack_as_imported_passes_and_the_pack_as_received_names_what_was_mended() {
        let passed = checked(&pack("corrected"));
        assert_eq!(passed.problems, Vec::<String>::new(), "{:#?}", passed.problems);
        assert_eq!(passed.allowed.len(), ALLOWED.len());
        // The tree has since taken the first floor's tiers and every floor's chests over by
        // hand, halving the climbs; where the cards still say otherwise the tree's stand.
        assert!(passed.superseded.iter().any(|card| card.starts_with("floor-01-places / level kobold-warrens: is a tier of the first floor that the tree does not have")), "{:#?}", passed.superseded);
        assert!(passed.superseded.iter().all(|card| card.starts_with("floor-01-places / level ") || card.contains("chest")), "{:#?}", passed.superseded);
        let received = pack("parts");
        assert_eq!((received.len(), received.iter().map(|part| part.cards.len()).sum::<usize>()), (8, 238));
        // What a correction mended is all that is wrong with it. The four chests that stood
        // elsewhere and the two keys that were a creature's were mended in the life of the floors.
        assert_eq!(checked(&received).problems, [
            "floor-02-places / level blue-ramp-approach: its chest `lower-horn-store` is no chest that exists",
            "floor-03-bestiary / monster dark-elf-sentinel: hit points 1080 are outside 1166..1425 for its level",
            "floor-03-places / level frontier-chapel: its chest `lower-mist-iron-chest` is no chest that exists",
        ]);
    }

    #[test]
    fn every_kind_of_mistake_is_named_where_it_is() {
        fn card<'a>(parts: &'a mut [Part], kind: &str, id: &str) -> &'a mut Card { parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| card.kind() == kind && card.id() == id).unwrap_or_else(|| panic!("the pack has the {kind} {id}")) }
        macro_rules! of { ($parts:expr, $variant:ident, $kind:literal, $id:literal) => { match card($parts, $kind, $id) { Card::$variant(card) => card, _ => unreachable!() } }; }
        let cases: Vec<(&str, Box<dyn Fn(&mut Vec<Part>)>)> = vec![
            ("floor-02-bestiary / monster rocky-cow: level 12 is outside 8..10", Box::new(|parts| of!(parts, Monster, "monster", "rocky-cow").level = 12)),
            ("floor-02-bestiary / monster rocky-cow: is named \"Stony Cow\"; it is rewritten under its name, \"Rocky Cow\"", Box::new(|parts| of!(parts, Monster, "monster", "rocky-cow").name = "Stony Cow".to_owned())),
            ("floor-02-bestiary / monster trembling-ox: the key uncracked-ox-horn is taken from its `horns`, which its body plan `quadruped` does not have", Box::new(|parts| of!(parts, Monster, "monster", "trembling-ox").body = "quadruped".to_owned())),
            ("floor-02-bestiary / monster windwasp: leaves `ox-tail`, which is no material item of floor 2", Box::new(|parts| of!(parts, Monster, "monster", "windwasp").drops[0].item = "ox-tail".to_owned())),
            ("floor-02-bestiary: has no source for the floor's bulk material windwasp-wing", Box::new(|parts| { of!(parts, Monster, "monster", "windwasp").drops[0].item = "highland-hide".to_owned(); of!(parts, Monster, "monster", "storm-hornet").drops.retain(|drop| drop.item != "windwasp-wing"); })),
            ("floor-02-bestiary / monster jagged-worm: is met nowhere", Box::new(|parts| for part in parts.iter_mut() { for card in &mut part.cards { match card { Card::Zone(zone) => zone.encounters.retain(|each| each.monster != "jagged-worm"), Card::Level(level) => level.encounters.retain(|each| each.monster != "jagged-worm"), _ => {} } } })),
            ("startup 50 is outside 6..36", Box::new(|parts| { let Some(Card::Move(found)) = parts[2].cards.iter_mut().find(|card| matches!(card, Card::Move(_))) else { unreachable!() }; found.startup = 50; })),
            ("floor-02-bestiary / boss bullbous-bow: the rumor names a pattern the boss really uses, or none", Box::new(|parts| { let boss = of!(parts, Boss, "boss", "bullbous-bow"); boss.rumor.believed = boss.phases[0].pattern.clone(); })),
            ("floor-02-bestiary / boss bullbous-bow: a field boss's second phase begins at 400..500", Box::new(|parts| of!(parts, Boss, "boss", "bullbous-bow").phases[1].below = 700)),
            ("floor-02-bestiary / boss asterius-the-taurus-king: its body plan `giant` has no part `tail`", Box::new(|parts| of!(parts, Boss, "boss", "asterius-the-taurus-king").creature.breakable[0].part = "tail".to_owned())),
            ("floor-02-bestiary / boss asterius-the-taurus-king: its reward is `bullbous-horn-maul`; it was `kingbreaker-axe`", Box::new(|parts| of!(parts, Boss, "boss", "asterius-the-taurus-king").reward = "bullbous-horn-maul".to_owned())),
            ("floor-02-country / zone south-pasture: its encounter weights do not add to 100", Box::new(|parts| of!(parts, Zone, "zone", "south-pasture").encounters[0].weight += 5)),
            ("floor-02-country / zone south-pasture: its ways out are", Box::new(|parts| of!(parts, Zone, "zone", "south-pasture").connects[0].minutes = 25)),
            ("floor-02-country / weapon mesa-plain-sword: a shop weapon of this floor is common and of power 3", Box::new(|parts| of!(parts, Weapon, "weapon", "mesa-plain-sword").power = 9)),
            ("floor-02-country / weapon mesa-plain-sword: the smith already sells a rapier", Box::new(|parts| of!(parts, Weapon, "weapon", "mesa-plain-sword").weapon_type = "rapier".to_owned())),
            ("floor-02-places / level blue-ramp-approach: its stair is found at 500; 30..50 above the 300 of the level before", Box::new(|parts| of!(parts, Level, "level", "blue-ramp-approach").stair_difficulty = 500)),
            ("floor-02-places / level lapis-labyrinth: is the level the field boss bars, and says nobody bars it", Box::new(|parts| of!(parts, Level, "level", "lapis-labyrinth").barred_by = None)),
            ("floor-02-places / level horned-gallery: its chest throneward-supply-box stands in throne-approach in the tree", Box::new(|parts| { of!(parts, Level, "level", "throne-approach").chests.clear(); of!(parts, Level, "level", "horned-gallery").chests.push("throneward-supply-box".to_owned()); })),
            ("floor-02-places / level horned-gallery: its ground [\"boggy\"] is not one to three different words", Box::new(|parts| of!(parts, Level, "level", "horned-gallery").ground = vec!["boggy".to_owned()])),
            ("floor-02-places / zone-ground south-pasture: its ground", Box::new(|parts| of!(parts, ZoneGround, "zone-ground", "south-pasture").ground.clear())),
            ("floor-02-places / creature-kinds floor-02: the kinds of rocky-cow are not one to three different words", Box::new(|parts| of!(parts, CreatureKinds, "creature-kinds", "floor-02").of[0].kinds = vec!["dragon".to_owned()])),
            ("floor-02-places / remedy sting-salve: costs 170; it is rewritten at its price, 160", Box::new(|parts| of!(parts, Remedy, "remedy", "sting-salve").price = 170)),
            ("floor-02-places / remedy mesa-slow-draught: does not set the fields a slow-draught sets", Box::new(|parts| of!(parts, Remedy, "remedy", "mesa-slow-draught").heals = Some(300))),
            ("floor-02-places / remedy mesa-slow-draught: is made from `rowan-fruit`, which is no ingredient of floor 2 or below and no staple", Box::new(|parts| of!(parts, Remedy, "remedy", "mesa-slow-draught").making.ingredients[0].id = Some("rowan-fruit".to_owned()))),
            ("floor-02-places / field-tool hornet-smoke: a smoke-pot puts smoke-blind for 300..600 ticks", Box::new(|parts| of!(parts, FieldTool, "field-tool", "hornet-smoke").lasts_ticks = 1000)),
            ("floor-02-places / dwelling the-cream-room: the id is already a dwelling's",Box::new(|parts| of!(parts, Dwelling, "dwelling", "the-blue-vein-room").id = "the-cream-room".to_owned())),
            ("floor-02-places: its dwellings have 43 beds; the request asks for exactly 42", Box::new(|parts| of!(parts, Dwelling, "dwelling", "the-blue-vein-room").beds += 1)),
            ("floor-03-places: the part is missing", Box::new(|parts| { parts.pop(); })),
            ("floor-01-places / level town-watch-beat: its band is 5..8; the tier's is 2..2", Box::new(|parts| of!(parts, Level, "level", "town-watch-beat").level_min = 5)),
            ("floor-01-bestiary / boss rusk-the-chain-captain: phase \"Slack Chain\" calls `taurus-ironguard`, which is no creature of the floor", Box::new(|parts| of!(parts, Boss, "boss", "rusk-the-chain-captain").phases[1].adds[0].monster = "taurus-ironguard".to_owned())),
        ];
        let whole = pack("corrected");
        for (expected, mutate) in cases {
            let mut parts = whole.clone();
            mutate(&mut parts);
            let problems = checked_as_imported(&parts).problems;
            assert!(problems.iter().any(|problem| problem.contains(expected)), "wanted `{expected}` among {problems:#?}");
        }
        // A tier's wandering groups are the tree's: a card that says them passes, and one creature changed is named.
        let mut parts = whole.clone();
        let world = &shipped().world;
        let place = world.locations.iter().find(|place| place.name == "Town Watch Beat").expect("the first floor's first tier");
        let groups = &world.encounter_tables[place.encounter_table.expect("the tier has wandering groups").index()].groups;
        let mut said: Vec<crate::cards::Encounter> = Vec::new();
        for group in groups {
            let (monster, count) = (hyphenated(&world.monsters[group.monster.index()].name), u8::try_from(group.count).unwrap());
            match said.iter_mut().find(|each| each.monster == monster) { Some(each) => { each.count_min = each.count_min.min(count); each.count_max = each.count_max.max(count); } None => said.push(crate::cards::Encounter { monster, count_min: count, count_max: count, weight: 0 }) }
        }
        of!(&mut parts, Level, "level", "town-watch-beat").encounters = said;
        let groups_differ = "floor-01-places / level town-watch-beat: its wandering groups are not the ones the tier has";
        assert!(!checked_as_imported(&parts).problems.iter().any(|problem| problem == groups_differ));
        of!(&mut parts, Level, "level", "town-watch-beat").encounters[0].monster = "ruin-kobold-sentinel".to_owned();
        assert!(checked_as_imported(&parts).problems.iter().any(|problem| problem == groups_differ));
        // Where the tree keeps the thing by hand, the same difference is the card superseded.
        assert!(checked(&parts).superseded.iter().any(|card| card == groups_differ) && !checked(&parts).problems.iter().any(|problem| problem == groups_differ));
        let mut parts = whole.clone();
        of!(&mut parts, Level, "level", "throne-approach").chests.clear();
        of!(&mut parts, Level, "level", "horned-gallery").chests.push("throneward-supply-box".to_owned());
        let moved = checked(&parts);
        assert!(moved.superseded.iter().any(|card| card.contains("its chest throneward-supply-box stands in throne-approach")) && !moved.problems.iter().any(|problem| problem.contains("throneward-supply-box")), "{:#?}", moved.problems);
        // A field that may be null is still owed, and a near-copy is refused wherever it is.
        let lacking = crate::frontier::missing_fields("{ \"part\": \"floor-02-places\", \"cards\": [{ \"card\": \"level\", \"id\": \"ring-court\", \"name\": \"Ring Court\" }] }");
        assert!(lacking.iter().any(|problem| problem == "floor-02-places / level ring-court: has no `barred_by`; every field is written, `null` or `[]` where its shape allows"), "{lacking:#?}");
        let mut parts = whole.clone();
        let copied = of!(&mut parts, Dwelling, "dwelling", "the-blue-vein-room").describe.clone();
        let Some(Card::Dwelling(other)) = parts[7].cards.iter_mut().find(|card| matches!(card, Card::Dwelling(_))) else { unreachable!() };
        other.describe = copied;
        assert!(checked(&parts).problems.iter().any(|problem| problem.contains("its describe is a near-copy of the describe of dwelling the-blue-vein-room")));
    }
    #[test]
    fn upper_floor_cards_keep_their_shelf_gates_and_missing_weapon_counts() {
        let crate::pack::Pack::Arsenal(arsenal, original) = crate::pack::read(&["content/cards/pack-01", "content/cards/pack-05/corrected"].map(|dir| root().join(dir))).unwrap() else { panic!("arsenal and upper frontier") };
        let dir = replaceable_tree("upper-frontier-check");
        let reading = crate::import::Reading::whole(&dir).unwrap();
        let world = a2_cardinal::compile(reading.path()).unwrap();
        let tree = Inventory::of(&world, &a2_cardinal::battle::compile_battle_unlocked(reading.path()).unwrap().0);
        let own = crate::import::brought(reading.path(), crate::import::owns).unwrap();
        let kept = crate::import::taken_over(reading.path(), crate::import::any_path).unwrap();
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
        let authored = tree.clone().without(&own);
        let problems = |parts: &[Part]| check(parts, &arsenal, &tree, &authored, &world, &own, &kept).problems;
        assert_eq!((original.len(), original.iter().map(|part| part.cards.len()).sum::<usize>()), (21, 716));
        assert!(problems(&original).is_empty(), "{:#?}", problems(&original));
        let mut parts = original.clone();
        for card in parts.iter_mut().flat_map(|part| &mut part.cards) {
            match card {
                Card::Zone(card) if card.floor == 4 => card.encounters[0].count_max = 5,
                Card::Boss(card) if card.floor == 4 => card.phases[0].pattern = "Opening Measure".to_owned(),
                Card::Dwelling(card) if card.floor == 4 => card.features.retain(|feature| feature != "kitchen"),
                Card::Remedy(card) if card.id == "dust-eye-wash" => card.treats = None,
                Card::Remedy(card) if card.id == "karn-nerve-draught" => card.id = "blackland-draught".to_owned(),
                Card::Monster(card) if card.floor == 9 => card.natural_weapons[0].weapon_type = "glaive".to_owned(),
                _ => {}
            }
        }
        parts.iter_mut().find(|part| part.part == "floor-10-country").unwrap().cards.retain(|card| !matches!(card, Card::Weapon(card) if card.weapon_type == "war-pick"));
        let found = problems(&parts);
        for expected in ["within 1..4", "keeps a generic draft name", "no six-bed lease", "eye wash treats smoke-blind", "weapon type `glaive` is defined by neither the tree nor the pack", "has 8 weapon cards; the request asks for 9", "remedy blackland-draught: the id is already a item's"] {
            assert!(found.iter().any(|problem| problem.contains(expected)), "wanted {expected} among {found:#?}");
        }
        // A received run may cover the lower or upper stage by itself; each floor still owes all three parts.
        for band in [4..=6, 7..=10] {
            let selected: Vec<Part> = original.iter().filter(|part| part_of(&part.part).is_some_and(|(floor, _)| band.contains(&floor))).cloned().collect();
            assert!(problems(&selected).is_empty(), "{:#?}", problems(&selected));
        }
        let mut incomplete = original;
        incomplete.retain(|part| part.part != "floor-07-places");
        assert!(problems(&incomplete).iter().any(|problem| problem == "floor-07-places: the part is missing"));
    }

    fn floor_ten(half: &str) -> Vec<Card> {
        let text = std::fs::read_to_string(root().join(format!("content/cards/pack-05/corrected/floor-10-{half}.json"))).unwrap();
        serde_json::from_str::<Part>(&text).unwrap().cards
    }

    fn probe() -> Check<'static> {
        static WORLD: std::sync::OnceLock<Content> = std::sync::OnceLock::new();
        static EMPTY: std::sync::OnceLock<Inventory> = std::sync::OnceLock::new();
        Check { frontier: &[], arsenal: &[], tree: EMPTY.get_or_init(Inventory::default), authored: EMPTY.get_or_init(Inventory::default), world: WORLD.get_or_init(|| a2_cardinal::compile(&root().join("content")).unwrap()), own: &[], kept: &[], problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) }
    }

    fn said(check: &Check, word: &str) -> Vec<String> { check.problems.borrow().iter().filter(|problem| problem.contains(word)).cloned().collect() }

    fn ordinary() -> MonsterCard {
        floor_ten("bestiary").into_iter().find_map(|card| match card { Card::Monster(card) if card.role != Role::Elite => Some(card), _ => None }).unwrap()
    }

    #[test]
    fn a_frontier_card_rewrites_a_matching_creature_kept_in_the_world_tree() {
        let mut authored = Inventory::default();
        authored.entries.entry(Kind::Monster).or_default().push(("held-fox".to_owned(), "Held Fox".to_owned()));
        authored.creatures.push(crate::cards::Creature { id: "held-fox".to_owned(), name: "Held Fox".to_owned(), plan: None, boss: false });
        let mut card = ordinary();
        card.id = "held-fox".to_owned();
        card.name = "Held Fox".to_owned();
        let part = Part { part: "floor-42-bestiary".to_owned(), cards: vec![Card::Monster(card.clone())], lacking: Vec::new() };
        let base = probe();
        let check = Check { authored: &authored, ..base };
        ids(&check, std::slice::from_ref(&part));
        assert!(!said(&check, "already a creature's").iter().any(|problem| problem.contains("held-fox")));

        card.name = "Different Fox".to_owned();
        let part = Part { cards: vec![Card::Monster(card)], ..part };
        let base = probe();
        let check = Check { authored: &authored, ..base };
        ids(&check, &[part]);
        assert!(said(&check, "already a creature's").iter().any(|problem| problem.contains("held-fox")));
    }

    #[test]
    fn labyrinth_levels_rewrite_their_existing_zone_ids() {
        let root = root();
        let dirs = ["content/cards/pack-01", "content/cards/pack-04/corrected", "content/cards/pack-05/corrected"].map(|path| root.join(path));
        let crate::pack::Pack::Arsenal(arsenal, frontier) = crate::pack::read(&dirs).unwrap() else { panic!("retired floors are an arsenal and frontier pack") };
        let base = probe();
        let check = Check { arsenal: &arsenal, ..base };
        let levels: Vec<_> = frontier.iter().flat_map(|part| &part.cards).filter_map(|card| match card { Card::Level(level) => Some(level), _ => None }).collect();
        assert!(!levels.is_empty());
        assert!(levels.iter().any(|level| level.floor == 4 && level.id == "floodgate-labyrinth-level-2"));
        assert!(check.places(4).iter().any(|place| place.kind == LocationKind::Labyrinth && hyphenated(&place.name) == "floodgate-labyrinth-level-2"));
        ids(&check, &frontier);
        assert!(said(&check, "the id is already a zone's").is_empty(), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn an_ordinary_creature_may_leave_no_bulk_material() {
        let check = probe();
        let mut card = ordinary();
        card.drops.clear();
        creature(&check, "floor-10-bestiary", "monster", 10, &Floor::default(), &Before::default(), &bounds(10).unwrap(), &card, None);
        assert!(said(&check, "leaves 0 kinds of bulk").is_empty());
    }

    #[test]
    fn an_interaction_trigger_does_not_claim_a_wandering_encounter() {
        let root = root();
        let text = std::fs::read_to_string(root.join("content/cards/pack-87/floor-87-bestiary.json")).unwrap();
        let part: Part = serde_json::from_str(&text).unwrap();
        let card = part.cards.iter().find_map(|card| match card { Card::Monster(card) if card.id == "nest-swiftlet" => Some(card), _ => None }).unwrap();
        let country_text = std::fs::read_to_string(root.join("content/cards/pack-87/floor-87-country.json")).unwrap();
        let country: Part = serde_json::from_str(&country_text).unwrap();
        let zones: Vec<&ZoneCard> = country.cards.iter().filter_map(|card| match card { Card::Zone(card) => Some(card), _ => None }).collect();
        let moves: Vec<&MoveCard> = part.cards.iter().filter_map(|card| match card { Card::Move(card) => Some(card), _ => None }).collect();
        let floor = Floor { monsters: vec![card], moves: moves.clone(), zones: zones.clone(), ..Floor::default() };
        let check = probe();
        bestiary(&check, 87, &floor, &Before::default(), &bounds(87).unwrap());
        assert!(said(&check, "is met nowhere").is_empty());
        assert!(said(&check, "triggered by interaction").is_empty());

        let mut wandering = card.clone();
        wandering.behavior.trigger = None;
        let floor = Floor { monsters: vec![&wandering], moves, zones, ..Floor::default() };
        let check = probe();
        bestiary(&check, 87, &floor, &Before::default(), &bounds(87).unwrap());
        assert_eq!(said(&check, "is met nowhere").len(), 1);
    }

    #[test]
    fn floor_87_thread_spider_uses_its_booked_moves() {
        let root = root();
        let text = std::fs::read_to_string(root.join("content/cards/pack-87/floor-87-bestiary.json")).unwrap();
        let part: Part = serde_json::from_str(&text).unwrap();
        let Card::Boss(boss) = part.cards.iter().find(|card| matches!(card, Card::Boss(boss) if boss.id == "hushline-the-thread-spider")).unwrap() else { unreachable!() };
        let moves: Vec<&MoveCard> = part.cards.iter().filter_map(|card| match card { Card::Move(card) => Some(card), _ => None }).collect();
        let floor = Floor { bosses: vec![boss], moves, ..Floor::default() };
        let check = probe();
        creature(&check, "floor-87-bestiary", "boss", 87, &floor, &Before::default(), &bounds(87).unwrap(), &boss.creature, Some(true));
        assert!(said(&check, "has 5 moves; the request asks for 9").is_empty());
        assert!(said(&check, "has 5 moves; the request asks for 5").is_empty());
    }

    #[test]
    fn a_creature_with_its_own_moves_may_have_no_natural_weapon() {
        let check = probe();
        let mut card = ordinary();
        card.natural_weapons.clear();
        creature(&check, "floor-10-bestiary", "monster", 10, &Floor::default(), &Before::default(), &bounds(10).unwrap(), &card, None);
        assert!(said(&check, "natural weapons").is_empty());
    }

    fn at_level_and_col(floor: u8, level: u8, col: (u32, u32), boss: Option<bool>) -> Vec<String> {
        let check = probe();
        let mut card = ordinary();
        (card.level, card.col_min, card.col_max) = (level, col.0, col.1);
        if boss.is_some() { (card.col_min, card.col_max) = (0, 0); }
        let bounds = bounds(floor).unwrap();
        creature(&check, "floor-x-bestiary", "monster", floor, &Floor::default(), &Before::default(), &bounds, &card, boss);
        let mut found = said(&check, "level ");
        found.extend(said(&check, "col "));
        found
    }

    #[test]
    fn a_ladder_floors_creatures_are_held_to_the_ladders_levels_and_pay() {
        for floor in [11, 50, 100] {
            let rung = a2_content::ladder::rung(floor).unwrap();
            let (low, high) = (rung.new_levels.least, rung.new_levels.most);
            let pay = rung.prices.unwrap().kill_pay;
            assert_eq!(at_level_and_col(floor, low, (pay.least, pay.most), None), Vec::<String>::new(), "floor {floor}");
            assert_eq!(at_level_and_col(floor, high, (pay.least, pay.most), None), Vec::<String>::new(), "floor {floor}");
            assert_eq!(at_level_and_col(floor, low - 1, (pay.least, pay.most), None).len(), 1, "floor {floor} below its levels");
            assert_eq!(at_level_and_col(floor, high + 1, (pay.least, pay.most), None).len(), 1, "floor {floor} above its levels");
            assert_eq!(at_level_and_col(floor, low, (pay.least - 1, pay.most), None).len(), 1, "floor {floor} paying under the ladder");
            assert_eq!(at_level_and_col(floor, low, (pay.least, pay.most + 1), None).len(), 1, "floor {floor} paying over the ladder");
            assert!(at_level_and_col(floor, low, (pay.least, pay.most + 1), None)[0].contains(&format!("{}..{}", pay.least, pay.most)));
        }
    }

    #[test]
    fn the_two_bosses_of_a_ladder_floor_are_fought_at_the_levels_it_names() {
        for floor in [11, 50, 100] {
            let rung = a2_content::ladder::rung(floor).unwrap();
            assert!(at_level_and_col(floor, rung.field_boss_level, (0, 0), Some(false)).is_empty(), "floor {floor} field boss");
            assert!(at_level_and_col(floor, rung.lord_level, (0, 0), Some(true)).is_empty(), "floor {floor} floor boss");
            assert_eq!(at_level_and_col(floor, rung.field_boss_level + 1, (0, 0), Some(false)).len(), 1, "floor {floor} field boss a level over");
            assert_eq!(at_level_and_col(floor, rung.lord_level - 1, (0, 0), Some(true)).len(), 1, "floor {floor} floor boss a level under");
        }
    }

    fn plain_weapon(floor: u8, price: u32) -> Vec<String> {
        let check = probe();
        let Some(Card::Weapon(mut card)) = floor_ten("country").into_iter().find(|card| matches!(card, Card::Weapon(card) if card.rarity == Rarity::Common)) else { panic!("floor 10 has a plain weapon") };
        (card.buy_price, card.sell_price) = (Some(price), price / 3);
        weapon_card(&check, "floor-x-country", &card, &Before::default(), &bounds(floor).unwrap(), false);
        said(&check, "buy_price")
    }

    fn plain_armor(floor: u8, price: u32) -> Vec<String> {
        let check = probe();
        let Some(Card::Armor(mut card)) = floor_ten("country").into_iter().find(|card| matches!(card, Card::Armor(_))) else { panic!("floor 10 has plain armor") };
        (card.buy_price, card.sell_price) = (Some(price), price / 3);
        armor_card(&check, "floor-x-country", &card, &Before::default(), &bounds(floor).unwrap(), false);
        said(&check, "buy_price")
    }

    #[test]
    fn plain_armor_accepts_head_torso_outer_torso_and_shield_slots() {
        for slot in [ArmorSlot::Head, ArmorSlot::Torso, ArmorSlot::OuterTorso, ArmorSlot::Shield] {
            let check = probe();
            let Some(Card::Armor(mut card)) = floor_ten("country").into_iter().find(|card| matches!(card, Card::Armor(_))) else { panic!("floor 10 has plain armor") };
            card.slot = slot;
            card.class = ArmorClass::Cloth;
            let least = if matches!(slot, ArmorSlot::Head | ArmorSlot::OuterTorso) { 3 } else { 4 };
            card.protection = crate::cards::Protection { slash: least, pierce: least, blunt: least, fire: 0 };
            card.buy_price = Some(bounds(88).unwrap().armor_price.0);
            card.sell_price = card.buy_price.unwrap() / 3;
            let before = Before { armorers: vec!["sazanka-armorer".to_owned()], ..Before::default() };
            armor_card(&check, "floor-88-country", &card, &before, &bounds(88).unwrap(), false);
            assert!(check.problems.borrow().is_empty(), "{slot:?}: {:#?}", check.problems.borrow());
        }
        let check = probe();
        let Some(Card::Armor(mut card)) = floor_ten("country").into_iter().find(|card| matches!(card, Card::Armor(_))) else { panic!("floor 10 has plain armor") };
        card.slot = ArmorSlot::Head;
        card.class = ArmorClass::Cloth;
        card.protection = crate::cards::Protection { slash: 2, pierce: 2, blunt: 2, fire: 0 };
        card.buy_price = Some(bounds(88).unwrap().armor_price.0);
        card.sell_price = card.buy_price.unwrap() / 3;
        armor_card(&check, "floor-88-country", &card, &Before::default(), &bounds(88).unwrap(), false);
        assert!(check.problems.borrow().iter().any(|problem| problem.contains("protection is 3..6")), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn floor_92_outer_torso_apron_keeps_its_booked_coverage_and_protection() {
        let root = root();
        let text = std::fs::read_to_string(root.join("content/cards/pack-92/floor-92-country.json")).unwrap();
        let part: Part = serde_json::from_str(&text).unwrap();
        let Some(Card::Armor(apron)) = part.cards.iter().find(|card| matches!(card, Card::Armor(armor) if armor.id == "waxed-still-room-apron")) else { panic!("floor 92 has its waxed apron") };
        let before = Before { armorers: vec!["still-room-armorer".to_owned()], ..Before::default() };
        let check = probe();
        armor_card(&check, "floor-92-country", apron, &before, &bounds(92).unwrap(), false);
        assert!(check.problems.borrow().is_empty(), "{:#?}", check.problems.borrow());
    }

    #[test]
    fn plain_wooden_shield_is_accepted() {
        let check = probe();
        let Some(Card::Armor(mut card)) = floor_ten("country").into_iter().find(|card| matches!(card, Card::Armor(_))) else { panic!("floor 10 has plain armor") };
        card.slot = ArmorSlot::Shield;
        card.class = ArmorClass::Wood;
        card.protection = crate::cards::Protection { slash: 4, pierce: 4, blunt: 4, fire: 0 };
        card.buy_price = Some(bounds(88).unwrap().armor_price.0);
        card.sell_price = card.buy_price.unwrap() / 3;
        let before = Before { armorers: vec!["sazanka-armorer".to_owned()], ..Before::default() };
        armor_card(&check, "floor-88-country", &card, &before, &bounds(88).unwrap(), false);
        assert!(check.problems.borrow().is_empty(), "{:#?}", check.problems.borrow());
    }

    fn trophy(floor: u8, sells: u32) -> Vec<String> {
        let check = probe();
        let bounds = bounds(floor).unwrap();
        let Some(Card::Weapon(mut card)) = floor_ten("bestiary").into_iter().find(|card| matches!(card, Card::Weapon(_))) else { panic!("floor 10's bestiary has a trophy") };
        (card.rarity, card.buy_price, card.power, card.sell_price) = (Rarity::Rare, None, bounds.trophy_power, sells);
        weapon_card(&check, "floor-x-bestiary", &card, &Before::default(), &bounds, true);
        said(&check, "a trophy is rare")
    }

    fn shelf_tool(floor: u8, price: u32) -> Vec<String> {
        let check = probe();
        let Some(Card::FieldTool(mut card)) = floor_ten("places").into_iter().find(|card| matches!(card, Card::FieldTool(_))) else { panic!("floor 10 has a field tool") };
        card.price = price;
        let held = Floor { tools: vec![&card], ..Floor::default() };
        shelf(&check, floor, &held, &Before::default(), &bounds(floor).unwrap());
        said(&check, "price ")
    }

    fn room(floor: u8, rung: Tenure, rent: u32) -> Vec<String> {
        let check = probe();
        let Some(Card::Dwelling(mut card)) = floor_ten("places").into_iter().find(|card| matches!(card, Card::Dwelling(card) if card.rung == rung)) else { panic!("floor 10 has such a dwelling") };
        (card.rent_weekly, card.price) = (Some(rent), None);
        let held = Floor { dwellings: vec![&card], ..Floor::default() };
        lodgings(&check, floor, &held, &bounds(floor).unwrap(), false);
        said(&check, "weekly rent")
    }

    #[test]
    fn a_dwelling_of_a_floor_the_frontier_pack_describes_alone_has_no_garden() {
        let Some(Card::Dwelling(card)) = floor_ten("places").into_iter().find(|card| matches!(card, Card::Dwelling(card) if card.features.iter().any(|feature| feature == "garden"))) else { panic!("floor 10 has a dwelling with a garden") };
        let held = Floor { dwellings: vec![&card], ..Floor::default() };
        for (alone, refused) in [(true, 1), (false, 0)] {
            let check = probe();
            lodgings(&check, 11, &held, &bounds(11).unwrap(), alone);
            assert_eq!(said(&check, "has a garden").len(), refused, "alone: {alone}");
        }
    }

    #[test]
    fn a_ladder_floors_gear_and_rooms_are_priced_by_the_ladder() {
        type Case = (&'static str, fn(u8) -> (u32, u32), fn(u8, u32) -> Vec<String>);
        let cases: [Case; 6] = [
            ("shop weapon", |floor| bounds(floor).unwrap().shop_price, plain_weapon),
            ("shop armor", |floor| bounds(floor).unwrap().armor_price, plain_armor),
            ("trophy", |floor| bounds(floor).unwrap().trophy_sell, trophy),
            ("shelf thing", |floor| bounds(floor).unwrap().shelf_price, shelf_tool),
            ("let room", |floor| bounds(floor).unwrap().let_rent, |floor, rent| room(floor, Tenure::LetRoom, rent)),
            ("lease", |floor| bounds(floor).unwrap().lease_rent, |floor, rent| room(floor, Tenure::Lease, rent)),
        ];
        for floor in [11, 50, 100] {
            for (what, range, problems) in cases {
                let (least, most) = range(floor);
                assert_eq!(problems(floor, least), Vec::<String>::new(), "floor {floor}: the least a {what} may ask");
                assert_eq!(problems(floor, most), Vec::<String>::new(), "floor {floor}: the most a {what} may ask");
                for out in [least - 1, most + 1] {
                    let found = problems(floor, out);
                    assert!(found.len() == 1 && found[0].contains(&format!("{least}..{most}")), "floor {floor}: a {what} at {out}: {found:?}");
                }
            }
        }
    }

    #[test]
    fn a_creature_of_a_ladder_floor_is_met_in_groups_of_four_at_most() {
        let met_in = |floor: u8, most: u8| {
            let check = probe();
            let mut card = ordinary();
            (card.group_min, card.group_max) = (1, most);
            creature(&check, "floor-x-bestiary", "monster", floor, &Floor::default(), &Before::default(), &bounds(floor).unwrap(), &card, None);
            said(&check, "group size")
        };
        assert!(met_in(11, 4).is_empty() && met_in(50, 4).is_empty());
        for floor in [11, 50, 100] {
            let found = met_in(floor, 5);
            assert!(found.len() == 1 && found[0].contains("within 1..4"), "floor {floor}: {found:?}");
        }
        assert!(met_in(10, 5).is_empty() && met_in(10, 6).is_empty(), "floors 1 to 10 keep the groups their cards were written to");
    }

    #[test]
    fn a_part_of_a_ladder_creature_cannot_say_which_techniques_breaking_it_takes_away() {
        let says = |floor: u8, disables: &[&str]| {
            let check = probe();
            let mut card = ordinary();
            let moves = card.moves.clone();
            card.breakable = vec![crate::cards::Breakable { part: "head".to_owned(), drop: None, disables: disables.iter().map(|index| moves[index.parse::<usize>().unwrap()].clone()).collect() }];
            creature(&check, "floor-x-bestiary", "monster", floor, &Floor::default(), &Before::default(), &bounds(floor).unwrap(), &card, None);
            said(&check, "disables")
        };
        for floor in [11, 50, 100] {
            assert!(says(floor, &[]).is_empty(), "floor {floor}");
            let found = says(floor, &["0"]);
            assert!(found.len() == 1 && found[0].contains("first natural weapon"), "floor {floor}: {found:?}");
        }
        assert!(says(10, &["0"]).is_empty(), "floors 1 to 10 keep saying what a part takes away");
    }

    #[test]
    fn an_elite_of_a_ladder_floor_carries_half_again() {
        for floor in [11, 50, 100] {
            let bounds = bounds(floor).unwrap();
            let mut card = ordinary();
            card.role = Role::Elite;
            let carries = |most: u32| { let check = probe(); let mut card = card.clone(); (card.col_min, card.col_max) = (bounds.col.0, most); creature(&check, "floor-x-bestiary", "monster", floor, &Floor::default(), &Before::default(), &bounds, &card, None); said(&check, "col ") };
            assert!(carries(bounds.col.1 * 3 / 2).is_empty(), "floor {floor}");
            assert_eq!(carries(bounds.col.1 * 3 / 2 + 1).len(), 1, "floor {floor}");
        }
    }

    #[test]
    fn ladder_floors_are_asked_their_own_parts_and_no_floor_past_the_hundredth_is_asked_anything() {
        let parts = |names: &[&str]| -> Vec<Part> { names.iter().map(|name| Part { part: (*name).to_owned(), cards: Vec::new(), lacking: Vec::new() }).collect() };
        let problems = |names: &[&str]| { let check = probe(); asked(&check, &parts(names)); check.problems.into_inner() };
        let found = problems(&["floor-11-bestiary", "floor-100-bestiary", "floor-50-places"]);
        for expected in ["floor-11-bestiary: has 0 monster cards; the request asks for 13", "floor-11-bestiary: has 0 move cards; the request asks for 40", "floor-100-bestiary: has 0 monster cards; the request asks for 3", "floor-100-bestiary: has 0 boss cards; the request asks for 1", "floor-100-bestiary: has 0 move cards; the request asks for 15", "floor-50-places: has 0 level cards; the request asks for 3", "floor-50-places: has 0 dwelling cards; the request asks for 12", "floor-11-country: the part is missing", "floor-50-bestiary: the part is missing", "floor-100-places: the part is missing"] {
            assert!(found.iter().any(|problem| problem == expected), "wanted `{expected}` among {found:#?}");
        }
        assert!(problems(&["floor-101-bestiary"]).iter().any(|problem| problem == "floor-101-bestiary: is no part the request asks for"));
        assert!(problems(&["floor-50-places", "floor-11-bestiary"]).iter().any(|problem| problem == "the parts are not in the order the request gives them"));
        let have = shipped();
        for floor in [0, 101, 255] {
            let outside = check(&parts(&[&format!("floor-{floor:02}-bestiary")]), &have.arsenal, &have.tree, &have.authored, &have.world, &have.own, &have.kept).problems;
            assert!(outside.iter().any(|problem| problem == &format!("floor-{floor:02}: floor {floor} is outside the castle's floors, 1 to 100")), "{outside:#?}");
        }
    }

    fn shared_example() -> Vec<PackPart> {
        let crate::pack::Pack::Arsenal(parts, _) = crate::pack::read(&[root().join("docs/content/prompt-example")]).unwrap() else { panic!("the example is an arsenal pack") };
        parts.into_iter().filter(|part| part.part == "shared").collect()
    }

    fn beside<'a>(arsenal: &'a [PackPart], tree: &'a Inventory) -> Check<'a> {
        let have = shipped();
        Check { frontier: &[], arsenal, tree, authored: &have.authored, world: &have.world, own: &have.own, kept: &have.kept, problems: std::cell::RefCell::new(Vec::new()), superseded: std::cell::RefCell::new(Vec::new()) }
    }

    fn judged(check: &Check, card: &MonsterCard) -> Vec<String> {
        let floor = Floor::default();
        creature(check, "floor-x-bestiary", "monster", 10, &floor, &Before::default(), &bounds(10).unwrap(), card, None);
        check.problems.borrow().clone()
    }

    #[test]
    fn a_creature_may_use_what_the_tree_or_the_shared_part_defines_and_nothing_else() {
        let (have, shared) = (shipped(), shared_example());
        let mut card = ordinary();
        card.natural_weapons[0].weapon_type = "antler".to_owned();
        card.body = "elk".to_owned();
        card.behavior.doctrine = "never-written-doctrine".to_owned();
        let found = judged(&beside(&[], &have.tree), &card);
        for expected in ["weapon type `antler` is defined by neither the tree nor the pack", "body plan `elk` is not one that exists", "doctrine `never-written-doctrine` is not defined by the tree"] {
            assert!(found.iter().any(|problem| problem.contains(expected)), "wanted {expected} among {found:#?}");
        }
        let mut tree = have.tree.clone();
        tree.entries.entry(Kind::Doctrine).or_default().push(("never-written-doctrine".to_owned(), "never-written-doctrine".to_owned()));
        let found = judged(&beside(&shared, &tree), &card);
        assert!(!found.iter().any(|problem| problem.contains("antler") || problem.contains("`elk`") || problem.contains("never-written-doctrine")), "{found:#?}");
        card.natural_weapons[0].weapon_type = "glaive".to_owned();
        assert!(judged(&beside(&shared, &tree), &card).iter().any(|problem| problem.contains("weapon type `glaive` is defined by neither")), "a name defined nowhere is still refused");
    }

    #[test]
    fn a_weapon_may_be_of_a_type_the_tree_or_the_shared_part_makes_held_and_of_no_other() {
        let (have, shared) = (shipped(), shared_example());
        let (without, with) = (beside(&[], &have.tree), beside(&shared, &have.tree));
        for kind in ["katana", "war-pick"] { assert!(without.held_type(kind), "the tree's {kind} is held"); }
        assert!(!without.held_type("estoc") && with.held_type("estoc"), "a type the shared part gives a skill is held");
        assert!(!with.held_type("antler") && !with.held_type("horn") && !with.held_type("unarmed"), "a creature's weapon is not held");
        assert!(with.weapon_type("antler") && with.weapon_type("kobold-spear") && !with.weapon_type("glaive"));
    }

    #[test]
    fn a_move_may_use_a_status_by_what_it_does_and_a_kind_is_a_word_the_tree_or_the_shared_part_has() {
        let (have, shared) = (shipped(), shared_example());
        let (without, with) = (beside(&[], &have.tree), beside(&shared, &have.tree));
        assert!(without.status_harms("example-chilled").is_none() && with.status_harms("example-chilled") == Some(true) && with.status_harms("hasted") == Some(false));
        assert!(with.afflicts("example-chilled") && !with.boon("example-chilled") && with.boon("hasted") && !with.afflicts("hasted") && with.afflicts("poisoned"));
        assert!(!without.afflicts("example-chilled") && !with.afflicts("never-defined") && !with.boon("never-defined"));
        for word in ["beast", "humanoid", "taurus"] { assert!(without.creature_kind(word), "{word}"); }
        assert!(!without.creature_kind("elk") && with.creature_kind("elk") && !with.creature_kind("dragon"));
    }

    fn move_with_cue(cue: &str) -> MoveCard {
        let Some(Card::Move(mut card)) = floor_ten("bestiary").into_iter().find(|card| matches!(card, Card::Move(card) if !card.tells.is_empty())) else { panic!("floor 10 has a move with a tell") };
        card.tells.truncate(1);
        card.tells[0].cue = cue.to_owned();
        card.id = "elk-gore".to_owned();
        card
    }

    fn cue_problems(check: &Check, cue: &str) -> Vec<String> {
        let mut creature = ordinary();
        creature.id = "elk".to_owned();
        technique(check, "floor-x-bestiary", &Floor::default(), &creature, &move_with_cue(cue));
        check.problems.borrow().iter().filter(|problem| problem.contains("new cue")).cloned().collect()
    }

    #[test]
    fn a_new_cue_may_reuse_a_cue_the_tree_or_the_shared_part_defines() {
        let (have, shared) = (shipped(), shared_example());
        let imported = have.own.iter().find_map(|(facet, category, name)| (facet == "battle" && category == "cue" && !have.authored.has(Kind::Cue, name)).then_some(name.as_str())).expect("the arsenal import wrote a cue");
        assert!(have.tree.has(Kind::Cue, imported));
        assert_eq!(cue_problems(&beside(&[], &have.tree), imported), Vec::<String>::new());
        assert_eq!(cue_problems(&beside(&shared, &Inventory::default()), "estoc-glow"), Vec::<String>::new());
        assert_eq!(cue_problems(&beside(&shared, &have.tree), "elk-lowers-its-head"), Vec::<String>::new());
        let refused = cue_problems(&beside(&shared, &have.tree), "hoof-scrape-of-nobody");
        assert_eq!(refused.len(), 1, "{refused:#?}");
        assert!(refused[0].contains("does not begin with the creature's name"));
    }

    #[test]
    fn only_a_ladder_floors_creature_is_refused_for_saying_what_it_resists() {
        for (floor, refused) in [(10, 0), (11, 1), (100, 1)] {
            let check = probe();
            let mut card = ordinary();
            (card.resists, card.weak_to) = (vec![crate::cards::ChannelShare { channel: Channel::Slash, share: 200 }], Vec::new());
            creature(&check, "floor-x-bestiary", "monster", floor, &Floor::default(), &Before::default(), &bounds(floor).unwrap(), &card, None);
            assert_eq!(said(&check, "`hide`").len(), refused, "floor {floor}");
        }
    }

    fn remedies_of(kinds: &[&str], number: u8, before: &Before) -> Vec<String> {
        let check = probe();
        let Some(Card::Remedy(first)) = floor_ten("places").into_iter().find(|card| matches!(card, Card::Remedy(_))) else { panic!("floor 10 has a remedy") };
        let cards: Vec<_> = kinds.iter().enumerate().map(|(index, kind)| { let mut card = first.clone(); card.floor = number; card.id = format!("remedy-{index}"); card.kind = (*kind).to_owned(); card }).collect();
        let held = Floor { remedies: cards.iter().collect(), ..Floor::default() };
        shelf(&check, number, &held, before, &bounds(number).unwrap());
        said(&check, "different kinds").into_iter().chain(said(&check, "other kinds")).collect()
    }

    fn remedy_count_problems(cards: Vec<Card>) -> Vec<String> {
        let check = probe();
        let part = Part { part: "floor-82-places".to_owned(), cards, lacking: Vec::new() };
        asked(&check, &[part]);
        said(&check, "remedy cards")
    }

    #[test]
    fn floor_82_accepts_three_remedies_with_repeated_kinds_and_rejects_a_wrong_count() {
        let kinds = ["bandage", "antidote", "tonic"];
        assert_eq!(remedies_of(&kinds, 82, &Before { alone: true, ..Before::default() }), Vec::<String>::new());
        assert_eq!(remedies_of(&["bandage", "antidote", "antidote"], 82, &Before { alone: true, ..Before::default() }), Vec::<String>::new());

        let Some(Card::Remedy(first)) = floor_ten("places").into_iter().find(|card| matches!(card, Card::Remedy(_))) else { panic!("floor 10 has a remedy") };
        let three: Vec<Card> = kinds.iter().enumerate().map(|(index, kind)| {
            let mut card = first.clone();
            card.floor = 82;
            card.id = format!("floor-82-remedy-{index}");
            card.kind = (*kind).to_owned();
            Card::Remedy(card)
        }).collect();
        assert!(remedy_count_problems(three.clone()).is_empty());
        assert!(remedy_count_problems(three[..2].to_vec()).iter().any(|problem| problem.contains("has 2 remedy cards; the request asks for 3")));
    }

    #[test]
    fn book_backed_remedies_can_share_a_kind() {
        let alone = Before { alone: true, ..Before::default() };
        assert_eq!(remedies_of(&["bandage", "slow-draught", "antidote", "tonic"], 11, &alone), Vec::<String>::new());
        assert_eq!(remedies_of(&["bandage", "antidote", "antidote", "tonic"], 11, &alone), Vec::<String>::new());
    }

    #[test]
    fn floor_88_remedies_match_their_booked_effects() {
        let places = std::fs::read_to_string(root().join("content/cards/pack-88/floor-88-places.json")).unwrap();
        let parts = [serde_json::from_str::<Part>(&places).unwrap()];
        let floors = by_floor(&parts);
        let floor = floors.get(&88).unwrap();
        let check = probe();
        let bounds = bounds(88).unwrap();
        let before = check.standing(88, floor, &bounds);
        shelf(&check, 88, floor, &before, &bounds);
        let treatment_problems: Vec<_> = check.problems.borrow().iter().filter(|problem| problem.contains("does not set the fields a ")).cloned().collect();
        assert!(treatment_problems.is_empty(), "{treatment_problems:#?}");
    }

    #[test]
    fn a_floor_rewriting_an_old_shelf_adds_two_remedies_of_two_other_kinds() {
        let old = Before { items: vec!["remedy-0".to_owned(), "remedy-1".to_owned()], ..Before::default() };
        assert_eq!(remedies_of(&["antidote", "tonic", "bandage", "slow-draught"], 11, &old), Vec::<String>::new());
        assert_eq!(remedies_of(&["antidote", "tonic", "tonic", "slow-draught"], 11, &old).len(), 1);
    }

    #[test]
    fn what_the_import_wrote_is_no_part_of_what_a_floors_smith_sold_before() {
        let held = |own: &[(String, String, String)]| {
            let world = on_floor_eighty_five_world();
            let check = Check { world, own, ..probe() };
            let before = check.standing(85, &Floor::default(), &bounds(11).unwrap());
            (before.stock, before.weapons)
        };
        let (stock, weapons) = held(&[]);
        let sold: Vec<String> = stock.iter().map(|(_, item, _)| item.clone()).collect();
        assert!(!sold.is_empty() && !weapons.is_empty());
        let imported: Vec<(String, String, String)> = on_floor_eighty_five_world().items.iter().filter(|item| sold.contains(&hyphenated(&item.name))).map(|item| ("world".to_owned(), "item".to_owned(), item.name.clone())).collect();
        let (stock, weapons) = held(&imported);
        assert!(stock.is_empty() && weapons.is_empty(), "{stock:?}");
    }

    struct Alone { arsenal: Vec<PackPart>, tree: Inventory, authored: Inventory, world: Content, own: Vec<(String, String, String)>, kept: Vec<(String, String, String)>, floor: Vec<Part> }

    fn alone() -> &'static Alone {
        static ALONE: std::sync::OnceLock<Alone> = std::sync::OnceLock::new();
        ALONE.get_or_init(|| {
            let (dir, arsenal, frontier) = crate::import::tests::alone("alone-check");
            let reading = crate::import::Reading::whole(&dir).unwrap();
            let world = a2_cardinal::compile(reading.path()).unwrap();
            let tree = Inventory::of(&world, &a2_cardinal::battle::compile_battle_unlocked(reading.path()).unwrap().0);
            let own = crate::import::brought(reading.path(), crate::import::owns).unwrap();
            let kept = crate::import::taken_over(reading.path(), crate::import::any_path).unwrap();
            drop(reading);
            std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
            let floor = frontier.into_iter().filter(|part| part_of(&part.part).is_some_and(|(floor, _)| floor == 11)).collect();
            Alone { arsenal, authored: tree.clone().without(&own), tree, world, own, kept, floor }
        })
    }

    fn alone_problems(mutate: impl Fn(&mut Vec<Part>)) -> Vec<String> {
        let have = alone();
        let mut parts = have.floor.clone();
        mutate(&mut parts);
        check(&parts, &have.arsenal, &have.tree, &have.authored, &have.world, &have.own, &have.kept).problems
    }

    fn found<'a>(parts: &'a mut [Part], kind: &str, id: &str) -> &'a mut Card {
        parts.iter_mut().flat_map(|part| &mut part.cards).find(|card| card.kind() == kind && card.id() == id).unwrap_or_else(|| panic!("floor 11 has the {kind} {id}"))
    }

    fn about_the_floor_alone(problems: Vec<String>) -> Vec<String> {
        const OF_IT: [&str; 11] = ["describes floor", "tree holds no floor", "boss-room zone", "boss room", "walked to", "entered from", "bosses are fought at", "is no zone the floor has", "leads to", "is not written from", "outside the floor's"];
        problems.into_iter().filter(|problem| OF_IT.iter().any(|word| problem.contains(word))).collect()
    }

    #[test]
    fn a_floor_above_the_tenth_is_checked_against_the_files_of_its_own_in_the_tree() {
        assert_eq!(about_the_floor_alone(alone_problems(|_| {})), Vec::<String>::new());
        let refused = |expected: &str, mutate: fn(&mut Vec<Part>)| { let problems = about_the_floor_alone(alone_problems(mutate)); assert!(problems.iter().any(|problem| problem.contains(expected)), "wanted `{expected}` among {problems:#?}"); };
        refused("floor-11-bestiary / boss asterius-the-elk-king: is fought in `tallow-heath`, which is no boss-room zone", |parts| { let Card::Boss(boss) = found(parts, "boss", "asterius-the-elk-king") else { unreachable!() }; boss.room = "tallow-heath".to_owned(); });
        refused("floor-11-bestiary: 2 bosses are fought at level 12", |parts| { let Card::Boss(boss) = found(parts, "boss", "elk-warden") else { unreachable!() }; boss.creature.level = 12; });
        refused("floor-11-country / zone tallow-heath: leads to `nowhere`, which is no place of floor 11", |parts| { let Card::Zone(zone) = found(parts, "zone", "tallow-heath") else { unreachable!() }; zone.connects.push(crate::cards::Connection { to: "nowhere".to_owned(), minutes: 5, barred_by: None }); });
        refused("floor-11-country / zone tallow-heath: cannot be walked to from a town of floor 11", |parts| { let Card::Zone(zone) = found(parts, "zone", "tallow-heath") else { unreachable!() }; zone.connects.retain(|way| way.to != "quillmere"); });
        refused("floor-11-places: the labyrinth is entered from 0 zones", |parts| { let Card::Zone(zone) = found(parts, "zone", "tallow-heath") else { unreachable!() }; zone.connects.retain(|way| way.to != "elk-king-labyrinth"); });
        refused("floor-11-country / zone elk-king-hall: a boss room has no way written", |parts| { let Card::Zone(zone) = found(parts, "zone", "elk-king-hall") else { unreachable!() }; zone.connects.push(crate::cards::Connection { to: "tallow-heath".to_owned(), minutes: 5, barred_by: None }); });
        refused("floor-11-country / zone tallow-heath: its levels 3..4 are outside the floor's 11..12", |parts| { let Card::Zone(zone) = found(parts, "zone", "tallow-heath") else { unreachable!() }; (zone.level_min, zone.level_max) = (3, 4); });
    }

    #[test]
    fn a_floor_above_the_tenth_is_refused_by_name_where_the_tree_holds_none_of_it() {
        let (have, held) = (shipped(), alone());
        let problems = check(&held.floor, &held.arsenal, &have.tree, &have.authored, &have.world, &have.own, &have.kept).problems;
        assert!(problems.iter().any(|problem| problem.starts_with("floor-11: the tree holds no floor 11")), "{problems:#?}");
        assert!(!problems.iter().any(|problem| problem.contains("describes floor 11 whole")), "a floor above the tenth needs no arsenal part");
        let part = Part { part: "floor-05-bestiary".to_owned(), cards: Vec::new(), lacking: Vec::new() };
        let problems = check(&[part], &[], &have.tree, &have.authored, &have.world, &have.own, &have.kept).problems;
        assert!(problems.iter().any(|problem| problem.starts_with("floor-05: no part of the arsenal pack describes floor 5 whole")), "a floor of the first ten still needs its arsenal part: {problems:#?}");
    }

    fn climb_of(floor: u8, levels: &[crate::frontier::LevelCard], fresh: &[&str]) -> Vec<String> {
        let check = probe();
        let mut creatures: Vec<MonsterCard> = Vec::new();
        for id in fresh { let mut card = ordinary(); card.id = (*id).to_owned(); card.floor = floor; creatures.push(card); }
        let held = Floor { levels: levels.iter().collect(), monsters: creatures.iter().collect(), ..Floor::default() };
        let before = Before { labyrinth: levels[0].id.clone(), ..Before::default() };
        climb(&check, floor, &held, &before, &bounds(floor).unwrap());
        check.problems.into_inner()
    }

    fn tower(floor: u8, levels: u8) -> Vec<crate::frontier::LevelCard> {
        let Some(Card::Level(first)) = floor_ten("places").into_iter().find(|card| matches!(card, Card::Level(_))) else { panic!("floor 10 has a level") };
        let rung = a2_content::ladder::rung(floor).unwrap();
        (1..=levels).map(|order| {
            let mut level = first.clone();
            level.id = if order == 1 { "lantern-labyrinth".to_owned() } else { format!("lantern-labyrinth-level-{order}") };
            level.labyrinth = "lantern-labyrinth".to_owned();
            (level.floor, level.order, level.level_min, level.level_max, level.stair_difficulty) = (floor, order, rung.new_levels.least, rung.new_levels.most, 470 + 40 * u16::from(order - 1));
            level.barred_by = (order == 1 && floor != 100).then(|| "field-lord".to_owned());
            level.chests.clear();
            level
        }).collect()
    }

    #[test]
    fn a_ladder_floor_has_a_labyrinth_of_three_levels_on_the_floors_levels() {
        for floor in [11, 50, 100] {
            let found = climb_of(floor, &tower(floor, 3), &[]);
            assert!(!found.iter().any(|problem| problem.contains("the labyrinth has") || problem.contains("band") || problem.contains("stair")), "floor {floor}: {found:#?}");
            let six = climb_of(floor, &tower(floor, 6), &[]);
            assert!(six.iter().any(|problem| problem.ends_with("the labyrinth has 6 levels; the request asks for 3")), "floor {floor}: {six:#?}");
            let mut low = tower(floor, 3);
            (low[1].level_min, low[1].level_max) = (low[1].level_min - 2, low[1].level_max - 2);
            assert!(climb_of(floor, &low, &[]).iter().any(|problem| problem.contains("level lantern-labyrinth-level-2: its band")), "floor {floor}");
        }
    }

    #[test]
    fn new_creatures_of_a_three_level_labyrinth_are_met_from_its_second_level() {
        let mut levels = tower(11, 3);
        let meets = |level: &mut crate::frontier::LevelCard| { level.encounters = ordinary_groups("fresh-one", "fresh-two"); };
        meets(&mut levels[0]);
        let found = climb_of(11, &levels, &["fresh-one", "fresh-two"]);
        assert!(found.iter().any(|problem| problem.contains("meets the new creature fresh-one below the second level")), "{found:#?}");
        let mut levels = tower(11, 3);
        meets(&mut levels[1]);
        assert!(!climb_of(11, &levels, &["fresh-one", "fresh-two"]).iter().any(|problem| problem.contains("below the")));
    }

    fn ordinary_groups(first: &str, second: &str) -> Vec<crate::cards::Encounter> {
        vec![crate::cards::Encounter { monster: first.to_owned(), count_min: 1, count_max: 2, weight: 60 }, crate::cards::Encounter { monster: second.to_owned(), count_min: 1, count_max: 2, weight: 40 }]
    }

    #[test]
    fn the_palace_has_no_field_boss_to_bar_its_first_level() {
        let mut levels = tower(100, 3);
        assert!(!climb_of(100, &levels, &[]).iter().any(|problem| problem.contains("bars") || problem.contains("is barred")));
        levels[0].barred_by = Some("field-lord".to_owned());
        assert!(climb_of(100, &levels, &[]).iter().any(|problem| problem.contains("is barred; one level a floor is")));
        let mut levels = tower(50, 3);
        levels[0].barred_by = None;
        assert!(climb_of(50, &levels, &[]).iter().any(|problem| problem.contains("is the level the field boss bars, and says nobody bars it")));
    }

    fn on_floor_eighty_five_world() -> &'static Content {
        static WORLD: std::sync::OnceLock<Content> = std::sync::OnceLock::new();
        WORLD.get_or_init(|| { let mut world = probe().world.clone(); world.floors.iter_mut().find(|floor| floor.number == 10).unwrap().number = 85; world })
    }

    fn on_floor_eighty_five() -> Check<'static> { Check { world: on_floor_eighty_five_world(), ..probe() } }

    fn beds_of(beds_in: [(&str, u8, u8); 6]) -> Vec<String> {
        let check = on_floor_eighty_five();
        let bounds = bounds(85).unwrap();
        let cards: Vec<Dwelling> = floor_ten("places").into_iter().filter_map(|card| match card { Card::Dwelling(card) => Some(card), _ => None }).collect();
        let mut chosen: Vec<Dwelling> = Vec::new();
        for ((zone, beds, rung), card) in beds_in.iter().zip(cards.iter().filter(|card| card.rung == Tenure::LetRoom).take(4).chain(cards.iter().filter(|card| card.rung == Tenure::Lease).take(2))) {
            let mut card = card.clone();
            (card.zone, card.beds, card.price) = ((*zone).to_owned(), u32::from(*beds), None);
            card.rent_weekly = Some(if *rung == 0 { bounds.let_rent.0 } else { bounds.lease_rent.0 });
            chosen.push(card);
        }
        let held = Floor { dwellings: chosen.iter().collect(), ..Floor::default() };
        lodgings(&check, 85, &held, &bounds, false);
        said(&check, "beds")
    }

    #[test]
    fn a_floors_beds_are_spread_over_the_settlements_it_has() {
        let spread = [("sazanka", 6, 0), ("kuroe", 5, 0), ("sazanka", 4, 0), ("kuroe", 3, 0), ("sazanka", 2, 1), ("kuroe", 1, 1)];
        assert_eq!(beds_of(spread), Vec::<String>::new());
        let found = beds_of([("sazanka", 6, 0), ("sazanka", 5, 0), ("sazanka", 4, 0), ("sazanka", 3, 0), ("sazanka", 2, 1), ("kuroe", 1, 1)]);
        assert_eq!(found, ["floor-85-places: 1 of the new beds are in kuroe; at least 7"]);
        let found = beds_of([("sazanka", 6, 0), ("kuroe", 5, 0), ("sazanka", 4, 0), ("kuroe", 3, 0), ("sazanka", 2, 1), ("kuroe", 2, 1)]);
        assert_eq!(found, ["floor-85-places: its dwellings have 22 beds; the request asks for exactly 21"]);
    }
}
