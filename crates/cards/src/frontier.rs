//! A frontier pack: what floors that already exist still lack before they can be climbed.
//!
//! It rewrites creatures, bosses and zones of an arsenal pack under their ids, and adds
//! what that pack had no card for: a field boss to a floor, the labyrinth as a chain of
//! levels, what the ground of a place is and what kind of thing each creature is, the
//! remedies and field tools of a floor's shelf, and more places to live. Its parts are
//! named for a floor and one of three halves (`floor-02-bestiary`, `floor-02-country`,
//! `floor-02-places`), which is how a directory of them is told from an arsenal pack's.
//! It is always read beside the arsenal pack it rewrites: that pack's cards are what
//! existed before it.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

use crate::cards::{ArmorCard, BossCard, Card as Arsenal, Connection, Encounter, MonsterCard, MoveCard, PackPart, SourceKind, Stock, WeaponCard, ZoneCard, ZoneKind};
use crate::life::{Dwelling, Fuel, Need};

/// A field that may be `null` but may not be left out.
fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> { Option::<T>::deserialize(deserializer) }

/// The three halves of a floor a frontier pack is written in, as a part's name ends.
pub const HALVES: [&str; 3] = ["bestiary", "country", "places"];

pub const NO_RESISTANCE: &str = "`resists` and `weak_to` are not carried into the battle pack, which has no place for either; leave both empty and give the creature's `hide` or its armor the difference";

pub fn saying_resistance(parts: &[Part]) -> Vec<String> {
    let mut found = Vec::new();
    for part in parts {
        let Some((floor, _)) = part_of(&part.part) else { continue; };
        if !crate::frontier_scale::LADDER_FLOORS.contains(&floor) { continue; }
        for card in &part.cards {
            let creature = match card { Card::Monster(card) => card, Card::Boss(card) => &card.creature, _ => continue };
            if !creature.resists.is_empty() || !creature.weak_to.is_empty() { found.push(format!("{} / {} {}", part.part, card.kind(), card.id())); }
        }
    }
    found
}

/// The floor and half a part of this name is of, if it is a frontier part's name.
pub fn part_of(name: &str) -> Option<(u8, &str)> {
    let (floor, half) = name.strip_prefix("floor-")?.split_once('-')?;
    let number: u8 = floor.parse().ok()?;
    (HALVES.contains(&half) && floor == format!("{number:02}")).then_some((number, half))
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub part: String,
    pub cards: Vec<Card>,
    /// The fields its cards were owed and leave out, found when the part's text was read.
    #[serde(skip)]
    pub lacking: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "card", rename_all = "kebab-case")]
pub enum Card {
    Move(MoveCard),
    Monster(MonsterCard),
    Boss(BossCard),
    Weapon(WeaponCard),
    Armor(ArmorCard),
    Zone(ZoneCard),
    Level(LevelCard),
    ZoneGround(ZoneGroundCard),
    CreatureKinds(CreatureKindsCard),
    Remedy(RemedyCard),
    FieldTool(FieldToolCard),
    Dwelling(Dwelling),
}

impl Card {
    /// The kind as a card spells it in its `card` field.
    pub fn kind(&self) -> &'static str {
        match self {
            Card::Move(_) => "move", Card::Monster(_) => "monster", Card::Boss(_) => "boss", Card::Weapon(_) => "weapon", Card::Armor(_) => "armor", Card::Zone(_) => "zone", Card::Level(_) => "level",
            Card::ZoneGround(_) => "zone-ground", Card::CreatureKinds(_) => "creature-kinds", Card::Remedy(_) => "remedy", Card::FieldTool(_) => "field-tool", Card::Dwelling(_) => "dwelling",
        }
    }

    /// What the card is called where a problem with it is reported. A zone's ground is
    /// known by its zone and a floor's creature kinds by the floor.
    pub fn id(&self) -> String {
        match self {
            Card::Move(card) => card.id.clone(), Card::Monster(card) => card.id.clone(), Card::Boss(card) => card.id.clone(), Card::Weapon(card) => card.id.clone(), Card::Armor(card) => card.id.clone(), Card::Zone(card) => card.id.clone(),
            Card::Level(card) => card.id.clone(), Card::ZoneGround(card) => card.zone.clone(), Card::CreatureKinds(card) => format!("floor-{:02}", card.floor), Card::Remedy(card) => card.id.clone(), Card::FieldTool(card) => card.id.clone(), Card::Dwelling(card) => card.id.clone(),
        }
    }
}

/// One level of a labyrinth. The first takes the id of the zone the labyrinth was.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LevelCard {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub labyrinth: String,
    /// From 1.
    pub order: u8,
    pub level_min: u8,
    pub level_max: u8,
    /// To find the way on from here; the last level's finds the boss room.
    pub stair_difficulty: u16,
    /// The field boss that must fall before anyone enters this level.
    #[serde(deserialize_with = "nullable")]
    pub barred_by: Option<String>,
    pub describe: String,
    pub ground: Vec<String>,
    pub encounters: Vec<Encounter>,
    pub encounters_per_hour: u8,
    pub chests: Vec<String>,
    pub holds: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZoneGroundCard {
    pub zone: String,
    pub ground: Vec<String>,
    pub note: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindsOf {
    pub creature: String,
    pub kinds: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureKindsCard {
    pub floor: u8,
    pub of: Vec<KindsOf>,
}

/// Something a remedy is mixed from: one ingredient, or anything of a food group.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mix {
    #[serde(deserialize_with = "nullable")]
    pub id: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub group: Option<String>,
    pub qty: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Making {
    pub craft: String,
    pub station: String,
    pub difficulty: u32,
    pub minutes: u32,
    pub makes_qty: u32,
    pub ingredients: Vec<Mix>,
    pub fuel: Vec<Fuel>,
    pub parts: Vec<Need>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemedyCard {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub rarity: String,
    pub kind: String,
    pub describe: String,
    #[serde(deserialize_with = "nullable")]
    pub heals: Option<u32>,
    #[serde(deserialize_with = "nullable")]
    pub over_ticks: Option<u32>,
    /// The status it ends.
    #[serde(deserialize_with = "nullable")]
    pub treats: Option<String>,
    /// The status it puts on whoever takes it.
    #[serde(deserialize_with = "nullable")]
    pub gives: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub lasts_ticks: Option<u32>,
    pub price: u32,
    pub sold_by: Vec<String>,
    pub making: Making,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldToolCard {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub rarity: String,
    pub kind: String,
    pub describe: String,
    /// The status it puts on what it catches.
    pub puts: String,
    pub lasts_ticks: u32,
    pub price: u32,
    pub sold_by: Vec<String>,
    pub making: Making,
}

/// The fields each kind of card has, as the request lists them. A card is read strictly
/// for what it holds; this is what says a field that may be `null` was not left out.
pub const FIELDS: [(&str, &[&str]); 12] = [
    ("move", &["card", "id", "name", "known_as", "user", "kind", "channel", "damage", "accuracy", "startup", "active", "recovery", "stamina", "cooldown", "aimable", "area", "min_proficiency", "interruptible", "effects", "tells", "lookalike_of", "verbs", "description"]),
    ("monster", &["card", "id", "name", "plural", "floor", "zones", "level", "role", "body", "bulk", "attributes", "natural_weapons", "wears", "hide", "moves", "behavior", "group_min", "group_max", "resists", "weak_to", "breakable", "drops", "col_min", "col_max", "world", "lore", "tell", "verbs"]),
    ("boss", &["card", "id", "title", "floor", "room", "creature", "phases", "rumor", "reward", "recommended_party", "recommended_level"]),
    ("weapon", &["card", "id", "name", "type", "floor", "rarity", "power", "channel", "accuracy", "penetration", "durability", "encumbrance", "upgrade_cap", "buy_price", "sell_price", "sources", "flavor"]),
    ("armor", &["card", "id", "name", "floor", "rarity", "slot", "class", "protection", "coverage", "encumbrance", "durability", "buy_price", "sell_price", "sources", "flavor"]),
    ("zone", &["card", "id", "floor", "name", "kind", "safe", "hidden", "level_min", "level_max", "description", "connects", "encounters", "encounters_per_hour", "inn_price"]),
    ("level", &["card", "id", "name", "floor", "labyrinth", "order", "level_min", "level_max", "stair_difficulty", "barred_by", "describe", "ground", "encounters", "encounters_per_hour", "chests", "holds"]),
    ("zone-ground", &["card", "zone", "ground", "note"]),
    ("creature-kinds", &["card", "floor", "of"]),
    ("remedy", &["card", "id", "name", "floor", "rarity", "kind", "describe", "heals", "over_ticks", "treats", "gives", "lasts_ticks", "price", "sold_by", "making"]),
    ("field-tool", &["card", "id", "name", "floor", "rarity", "kind", "describe", "puts", "lasts_ticks", "price", "sold_by", "making"]),
    ("dwelling", &["card", "id", "name", "floor", "zone", "rung", "rent_weekly", "price", "beds", "comfort", "features", "furnish_slots", "describe", "drawback"]),
];

/// The fields a part's cards leave out, each as `part / kind id: what`. Reading a card
/// refuses a field it does not know; this refuses one it was owed, which a field that
/// may be `null` would otherwise pass for.
pub fn missing_fields(text: &str) -> Vec<String> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else { return Vec::new(); };
    let part = value.get("part").and_then(serde_json::Value::as_str).unwrap_or_default();
    let mut problems = Vec::new();
    for card in value.get("cards").and_then(serde_json::Value::as_array).into_iter().flatten() {
        let Some(kind) = card.get("card").and_then(serde_json::Value::as_str) else { continue; };
        let Some((_, fields)) = FIELDS.iter().find(|(known, _)| *known == kind) else { continue; };
        let id = card.get("id").or_else(|| card.get("zone")).and_then(serde_json::Value::as_str).unwrap_or_default();
        let mut lacks = |object: &serde_json::Value, fields: &[&str], of: &str| for field in fields.iter().filter(|field| object.get(**field).is_none()) { problems.push(format!("{part} / {kind} {id}: {of}has no `{field}`; every field is written, `null` or `[]` where its shape allows")); };
        lacks(card, fields, "");
        // A boss holds its creature whole, as a monster card without its `card`.
        if let Some(creature) = card.get("creature").filter(|_| kind == "boss") { lacks(creature, &FIELDS[1].1[1..], "its creature "); }
    }
    problems
}

/// What a frontier pack says about one floor, in the order written.
#[derive(Default)]
pub struct Floor<'a> {
    pub moves: Vec<&'a MoveCard>,
    pub monsters: Vec<&'a MonsterCard>,
    pub bosses: Vec<&'a BossCard>,
    pub weapons: Vec<&'a WeaponCard>,
    pub armor: Vec<&'a ArmorCard>,
    pub zones: Vec<&'a ZoneCard>,
    /// In the order of the climb.
    pub levels: Vec<&'a LevelCard>,
    pub grounds: Vec<&'a ZoneGroundCard>,
    pub kinds: Vec<&'a KindsOf>,
    pub remedies: Vec<&'a RemedyCard>,
    pub tools: Vec<&'a FieldToolCard>,
    pub dwellings: Vec<&'a Dwelling>,
}

/// The pack by floor. A card is of the floor its part is named for.
pub fn by_floor(parts: &[Part]) -> BTreeMap<u8, Floor<'_>> {
    let mut floors: BTreeMap<u8, Floor<'_>> = BTreeMap::new();
    for part in parts {
        let Some((number, _)) = part_of(&part.part) else { continue; };
        let floor = floors.entry(number).or_default();
        for card in &part.cards {
            match card {
                Card::Move(card) => floor.moves.push(card), Card::Monster(card) => floor.monsters.push(card), Card::Boss(card) => floor.bosses.push(card), Card::Weapon(card) => floor.weapons.push(card), Card::Armor(card) => floor.armor.push(card),
                Card::Zone(card) => floor.zones.push(card), Card::Level(card) => floor.levels.push(card), Card::ZoneGround(card) => floor.grounds.push(card), Card::CreatureKinds(card) => floor.kinds.extend(&card.of),
                Card::Remedy(card) => floor.remedies.push(card), Card::FieldTool(card) => floor.tools.push(card), Card::Dwelling(card) => floor.dwellings.push(card),
            }
        }
        floor.levels.sort_by_key(|level| level.order);
    }
    floors
}

/// How long a stair between two levels takes to climb, in minutes: what each stair of
/// the first floor's labyrinth takes.
pub const STAIR_MINUTES: u16 = 30;

/// A level as the zone it is: a labyrinth place joined to the level before it and the
/// one after. `before` and `after` are the places on either side with the minutes to each.
fn level_zone(level: &LevelCard, before: Option<Connection>, after: Option<Connection>) -> ZoneCard {
    ZoneCard {
        id: level.id.clone(), floor: level.floor, name: level.name.clone(), kind: ZoneKind::Labyrinth, safe: false, hidden: false, level_min: level.level_min, level_max: level.level_max,
        description: level.describe.clone(), connects: before.into_iter().chain(after).collect(), encounters: level.encounters.clone(), encounters_per_hour: level.encounters_per_hour, inn_price: None,
    }
}

/// Whether the frontier pack alone describes a floor: it is above the tenth and no arsenal part describes it with a `floor` card.
pub fn alone(number: u8, arsenal: &[PackPart]) -> bool {
    crate::frontier_scale::LADDER_FLOORS.contains(&number) && !arsenal.iter().any(|part| part.part == format!("floor-{number:02}") && part.cards.iter().any(|card| matches!(card, Arsenal::Floor(_))))
}

fn alone_part(number: u8, floor: &Floor) -> PackPart {
    let lord = crate::frontier_scale::bounds(number).and_then(|bounds| floor.bosses.iter().find(|boss| boss.creature.level == bounds.lord_level.0));
    let mut cards: Vec<Arsenal> = Vec::new();
    cards.extend(floor.moves.iter().map(|card| Arsenal::Move((*card).clone())));
    cards.extend(floor.zones.iter().map(|card| Arsenal::Zone((*card).clone())));
    for (order, level) in floor.levels.iter().enumerate() {
        let before = order.checked_sub(1).map(|below| Connection { to: floor.levels[below].id.clone(), minutes: STAIR_MINUTES });
        let after = floor.levels.get(order + 1).map(|next| Connection { to: next.id.clone(), minutes: STAIR_MINUTES }).or_else(|| lord.map(|lord| Connection { to: lord.room.clone(), minutes: STAIR_MINUTES }));
        cards.push(Arsenal::Zone(level_zone(level, before, after)));
    }
    cards.extend(floor.monsters.iter().map(|card| Arsenal::Monster((*card).clone())));
    cards.extend(floor.bosses.iter().map(|card| Arsenal::Boss((*card).clone())));
    cards.extend(floor.weapons.iter().map(|card| Arsenal::Weapon((*card).clone())));
    cards.extend(floor.armor.iter().map(|card| Arsenal::Armor((*card).clone())));
    PackPart { part: format!("floor-{number:02}"), cards }
}

/// The arsenal pack as the frontier pack leaves it: each floor that pack describes whole
/// (with its `floor` card) with its creatures, bosses and zones rewritten under their
/// ids, its field boss a boss and no longer a creature, its labyrinth a chain of level
/// zones in place of the one zone, the new gear among its gear and on its shops'
/// counters, and the items that are now remedies gone from its items. A floor the arsenal
/// pack only adds to is left as it is: what a frontier pack brings such a floor is
/// written apart. A floor above the tenth that the frontier pack alone describes is added
/// as the floor its cards make.
pub fn merge(arsenal: &[PackPart], frontier: &[Part]) -> Vec<PackPart> {
    let mut merged = arsenal.to_vec();
    for (number, floor) in by_floor(frontier) {
        if alone(number, arsenal) { merged.push(alone_part(number, &floor)); continue; }
        let Some(part) = merged.iter_mut().find(|part| part.part == format!("floor-{number:02}") && part.cards.iter().any(|card| matches!(card, Arsenal::Floor(_)))) else { continue; };
        let cards = &mut part.cards;
        // A technique or a creature under an id the floor has takes its place; any other is new to the floor.
        for card in &floor.moves {
            match cards.iter_mut().find(|known| matches!(known, Arsenal::Move(known) if known.id == card.id)) { Some(known) => *known = Arsenal::Move((*card).clone()), None => cards.push(Arsenal::Move((*card).clone())) }
        }
        for card in &floor.monsters {
            match cards.iter_mut().find(|known| matches!(known, Arsenal::Monster(known) if known.id == card.id)) { Some(known) => *known = Arsenal::Monster((*card).clone()), None => cards.push(Arsenal::Monster((*card).clone())) }
        }
        for card in &floor.bosses {
            // A field boss was a creature of the floor, and is one no longer.
            cards.retain(|known| !matches!(known, Arsenal::Monster(known) if known.id == card.id));
            match cards.iter_mut().find(|known| matches!(known, Arsenal::Boss(known) if known.id == card.id)) { Some(known) => *known = Arsenal::Boss((*card).clone()), None => cards.push(Arsenal::Boss((*card).clone())) }
        }
        for card in &floor.zones {
            if let Some(known) = cards.iter_mut().find(|known| matches!(known, Arsenal::Zone(known) if known.id == card.id)) { *known = Arsenal::Zone((*card).clone()); }
        }
        // The labyrinth was one zone between the country and the boss room. Its levels
        // stand in its place, in a line, and the boss room is reached from the last.
        if let Some(first) = floor.levels.first() && let Some(at) = cards.iter().position(|known| matches!(known, Arsenal::Zone(known) if known.id == first.id)) {
            let Arsenal::Zone(old) = cards[at].clone() else { unreachable!("found as a zone") };
            let room = cards.iter().find_map(|known| match known { Arsenal::Zone(zone) if zone.kind == ZoneKind::BossRoom && old.connects.iter().any(|way| way.to == zone.id) => Some(zone.id.clone()), _ => None });
            let outside: Vec<Connection> = old.connects.iter().filter(|way| Some(&way.to) != room.as_ref()).cloned().collect();
            let up = old.connects.iter().find(|way| Some(&way.to) == room.as_ref()).cloned();
            let mut zones = Vec::new();
            for (order, level) in floor.levels.iter().enumerate() {
                let before = order.checked_sub(1).map(|below| Connection { to: floor.levels[below].id.clone(), minutes: STAIR_MINUTES });
                let after = floor.levels.get(order + 1).map(|next| Connection { to: next.id.clone(), minutes: STAIR_MINUTES }).or_else(|| up.clone());
                let mut zone = level_zone(level, before, after);
                if order == 0 { zone.connects.splice(0..0, outside.iter().cloned()); }
                zones.push(Arsenal::Zone(zone));
            }
            if let (Some(room), Some(last), Some(up)) = (&room, floor.levels.last(), &up) {
                for known in cards.iter_mut() { if let Arsenal::Zone(zone) = known && zone.id == *room { for way in zone.connects.iter_mut().filter(|way| way.to == old.id) { *way = Connection { to: last.id.clone(), minutes: up.minutes }; } } }
            }
            cards.splice(at..=at, zones);
        }
        // What a shop sells is on its counter, at the price its card gives.
        let shelve = |cards: &mut Vec<Arsenal>, vendor: &str, sells: &str, price: u32| {
            for known in cards.iter_mut() { if let Arsenal::Vendor(known) = known && known.id == vendor { known.stock.retain(|stock| stock.sells != sells); known.stock.push(Stock { sells: sells.to_owned(), price }); } }
        };
        for card in &floor.weapons {
            cards.push(Arsenal::Weapon((*card).clone()));
            for source in card.sources.iter().filter(|source| source.how == SourceKind::Shop) { if let (Some(vendor), Some(price)) = (&source.from, card.buy_price) { shelve(cards, vendor, &card.id, price); } }
        }
        for card in &floor.armor {
            cards.push(Arsenal::Armor((*card).clone()));
            for source in card.sources.iter().filter(|source| source.how == SourceKind::Shop) { if let (Some(vendor), Some(price)) = (&source.from, card.buy_price) { shelve(cards, vendor, &card.id, price); } }
        }
        // A remedy or a field tool under the id of an item the floor had is that thing, said properly.
        let shelf: Vec<(&str, u32, &[String])> = floor.remedies.iter().map(|card| (card.id.as_str(), card.price, &card.sold_by[..])).chain(floor.tools.iter().map(|card| (card.id.as_str(), card.price, &card.sold_by[..]))).collect();
        for (id, price, sold_by) in shelf {
            cards.retain(|known| !matches!(known, Arsenal::Item(known) if known.id == id));
            for known in cards.iter_mut() { if let Arsenal::Vendor(known) = known { known.stock.retain(|stock| stock.sells != id); } }
            for vendor in sold_by { shelve(cards, vendor, id, price); }
        }
    }
    merged
}
