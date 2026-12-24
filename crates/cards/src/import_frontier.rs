//! What a frontier pack adds to a floor beyond rewriting what an arsenal pack wrote: the
//! labyrinth as a chain of levels with the ground of each place, the floor's shelf of
//! remedies and field tools, how the new things are made, and more places to live.
//!
//! A floor the arsenal pack describes whole is written whole, rewrites and all. A floor
//! the tree keeps by hand is being played as it is: it gets its new places to live, which
//! stand by themselves, and its field boss, new creatures and levels only when asked,
//! each in a file of its own beside the files kept by hand.

use std::collections::{BTreeMap, BTreeSet};
use hashbrown::HashMap;
use std::fmt::Write as _;

use a2_content::{Content, ItemKind, ItemRarity, LocationKind, Made, Origin};

use crate::cards::{hyphenated, Encounter, Kind, SourceKind};
use crate::frontier::{self, FieldToolCard, LevelCard, Making, RemedyCard, STAIR_MINUTES, UtilityToolCard};
use crate::import::{Written, MARK};
use crate::import_floors::{Floor, Writer};
use crate::life::Tenure;

/// What a frontier pack brings, and what the import needs to know of the tree to write it.
pub struct Rewrites<'a> {
    pub floors: BTreeMap<u8, frontier::Floor<'a>>,
    /// The floors the tree keeps by hand whose field boss, creatures and levels are to be written all the same.
    pub deepen: BTreeSet<u8>,
    /// The tree's world pack used to write floor gear and remedy recipes.
    pub world: Option<&'a Content>,
    /// The ways between places the tree declares: each one's name and the two places it joins.
    pub ways: Vec<(String, String, String)>,
}

impl<'a> Rewrites<'a> {
    /// No frontier pack: an arsenal pack read by itself.
    pub fn none() -> Rewrites<'a> { Rewrites { floors: BTreeMap::new(), deepen: BTreeSet::new(), world: None, ways: Vec::new() } }

    /// What each thing the pack writes is called, by the kind a card refers to it as.
    pub(crate) fn names(&self) -> Vec<(Kind, &'a str, &'a str)> {
        let mut names = Vec::new();
        for floor in self.floors.values() {
            names.extend(floor.zones.iter().map(|card| (Kind::Zone, card.id.as_str(), card.name.as_str())));
            names.extend(floor.levels.iter().map(|card| (Kind::Zone, card.id.as_str(), card.name.as_str())));
            names.extend(floor.monsters.iter().map(|card| (Kind::Monster, card.id.as_str(), card.name.as_str())));
            names.extend(floor.bosses.iter().map(|card| (Kind::Boss, card.id.as_str(), card.title.as_str())));
            names.extend(floor.weapons.iter().map(|card| (Kind::Weapon, card.id.as_str(), card.name.as_str())));
            names.extend(floor.armor.iter().map(|card| (Kind::Armor, card.id.as_str(), card.name.as_str())));
            names.extend(floor.remedies.iter().map(|card| (Kind::Item, card.id.as_str(), card.name.as_str())));
            names.extend(floor.tools.iter().map(|card| (Kind::Item, card.id.as_str(), card.name.as_str())));
            names.extend(floor.utility_tools.iter().map(|card| (Kind::Item, card.id.as_str(), card.name.as_str())));
        }
        names
    }

    /// What kind of thing each creature is, by its id.
    pub(crate) fn kinds(&self) -> HashMap<&'a str, &'a [String]> {
        self.floors.values().flat_map(|floor| floor.kinds.iter()).map(|of| (of.creature.as_str(), &of.kinds[..])).collect()
    }
}

/// What a way that touches a level is to the labyrinth.
pub(crate) enum Way {
    /// The way in from the country, to the first level.
    Door,
    /// The way on from the level of this order, counted from 1: to the next level, or from the last to the boss room.
    Stair,
    External,
}

/// What the way between two zones is to a labyrinth of these levels, if it touches one.
pub(crate) fn way(levels: &[&LevelCard], a: &str, b: &str, barred: bool) -> Option<Way> {
    let at = |id: &str| levels.iter().position(|level| level.id == id);
    match (at(a), at(b)) {
        (Some(_), Some(_)) => Some(Way::Stair),
        (Some(level), None) | (None, Some(level)) => Some(if barred { Way::External } else if level == 0 { Way::Door } else { Way::Stair }),
        (None, None) => None,
    }
}

/// The names the door of a floor's labyrinth and the stair on from each of its levels are declared under.
pub(crate) fn door(number: u8) -> String { format!("floor-{number}-labyrinth-door") }
pub(crate) fn stair(number: u8, order: usize) -> String { format!("floor-{number}-level-{order}-stair") }
/// What a stair is looked for at: nobody finds it whose searching is not past what the card says, and past it the chance is a thousandth for each point.
fn looked_for(level: &frontier::LevelCard) -> u16 { 1000 + level.stair_difficulty }

/// Weapon types with a haft: making one asks for a haft as well as a grip.
const HAFTED: [&str; 8] = ["spear", "mace", "hammer", "staff", "hand-axe", "greataxe", "halberd", "war-pick"];

fn ability(kind: &str) -> Option<&'static str> {
    use a2_content::RemedyKind;

    let kind = RemedyKind::parse(kind).expect("a remedy card has a known shelf kind");
    match kind {
        RemedyKind::QuickDraught => Some("drink-draught"),
        RemedyKind::SlowDraught => Some("drink-slow-draught"),
        RemedyKind::Bandage | RemedyKind::Medkit => Some("bind-wound"),
        RemedyKind::Antidote => Some("drink-antidote"),
        RemedyKind::Tonic => Some("drink-tonic"),
        RemedyKind::NerveDraught => Some("drink-nerve"),
        RemedyKind::Salve | RemedyKind::Poultice | RemedyKind::SleepingDraught => None,
        RemedyKind::SmokePot => Some("throw-smoke"),
        RemedyKind::Net => Some("throw-net"),
        RemedyKind::FireFlask => Some("throw-flask"),
        RemedyKind::Arrow | RemedyKind::SlingStone => None,
        RemedyKind::VenomPhial => Some("coat-blade"),
    }
}

/// A table of wandering groups as the world pack writes one. Smaller groups are met more
/// often than larger ones of the same creature, and a group a card makes larger than the
/// world meets is met at the world's largest.
pub(crate) fn groups(out: &mut String, name: &str, encounters: &[Encounter], called: impl Fn(&str) -> String, notes: &mut Vec<String>) {
    if encounters.is_empty() { return; }
    let _ = writeln!(out, "encounter-table {name:?} {{");
    for encounter in encounters {
        let largest = crate::frontier_scale::LARGEST_GROUP;
        let most = encounter.count_max.min(largest);
        let least = encounter.count_min.min(most);
        if most < encounter.count_max { notes.push(format!("{name}: meets up to {} of {} at once; the world meets no more than {largest} of a creature, so it is met as {least} to {most}", encounter.count_max, encounter.monster)); }
        let sizes = u16::from(most - least) + 1;
        for count in least..=most {
            let weight = (encounter.weight * (sizes - u16::from(count - least)) * 2 / (sizes * (sizes + 1))).max(1);
            let _ = writeln!(out, "    group {:?} count={count} weight={weight}", called(&encounter.monster));
        }
    }
    let _ = writeln!(out, "}}\n");
}

/// Everything of one floor that only a frontier pack writes. `whole` says the floor's
/// own files are the import's, rewritten with it; otherwise they are kept by hand.
pub(crate) fn floor<'a>(writer: &mut Writer<'a, '_>, rewrites: &Rewrites<'a>, number: u8, more: &frontier::Floor<'a>, whole: bool, final_room: Option<String>, files: &mut Vec<Written>) {
    if !more.dwellings.is_empty() { files.push(lodgings(writer, number, more)); }
    if !whole {
        if !rewrites.deepen.contains(&number) {
            let left = more.bosses.len() + more.monsters.len() + more.moves.len() + more.weapons.len() + more.armor.len() + more.levels.len() + more.remedies.len() + more.tools.len() + more.utility_tools.len();
            if left > 0 { writer.importer.notes.push(format!("floor {number}: its field boss, new creatures and levels ({left} cards) are not written, because the floor is kept by hand and is played as it is; --deepen {number} writes them")); }
            return;
        }
        for monster in &more.monsters { files.push(writer.bestiary(number, monster)); }
        for boss in &more.bosses { files.push(writer.boss(number, boss, None, false)); }
        if !more.weapons.is_empty() || !more.armor.is_empty() {
            let mut trophies = Floor::default();
            (trophies.weapons, trophies.armor) = (more.weapons.clone(), more.armor.clone());
            files.push(writer.owned(&trophies, format!("floors/{number}/trophy.kdl"), &format!("What the field boss of floor {number} leaves whoever strikes the last blow.")));
        }
    }
    if !more.levels.is_empty() || !more.grounds.is_empty() { files.push(labyrinth(writer, rewrites, number, more, whole, final_room)); }
    if !more.remedies.is_empty() || !more.tools.is_empty() || !more.utility_tools.is_empty() { files.push(shelf(writer, rewrites, number, more)); }
    if whole && let Some(world) = rewrites.world { files.extend(making(writer, world, number, more)); }
}

fn labyrinth<'a>(writer: &mut Writer<'a, '_>, rewrites: &Rewrites<'a>, number: u8, more: &frontier::Floor<'a>, whole: bool, final_room: Option<String>) -> Written {
    let called = |writer: &Writer<'a, '_>, id: &str| writer.names.of(&[Kind::Zone], id);
    let mut out = String::new();
    let levels = &more.levels;
    let mut stairs: Vec<String> = (1..=levels.len()).map(|order| stair(number, order)).collect();
    let mut entrance = door(number);
    let known = |id: &str| writer.importer.have.zones.iter().any(|zone| zone.id == id);
    let joining = |a: &str, b: &str| rewrites.ways.iter().find(|(_, from, to)| (from == a && to == b) || (from == b && to == a)).map(|(name, ..)| name.clone());
    if let Some(first) = levels.first() {
        let room = final_room.or_else(|| {
            rewrites.world.and_then(|world| {
                world.floors.iter().find(|floor| floor.number == number).and_then(|floor| {
                    floor.locations.iter().map(|place| &world.locations[place.index()]).find(|place| place.kind == LocationKind::Boss)
                })
            }).map(|place| place.name.clone())
        });
        let first_name = called(writer, &first.id);
        match rewrites.ways.iter().find(|(_, from, to)| (*from == first_name || *to == first_name) && !levels.iter().any(|level| { let name = called(writer, &level.id); name != first_name && (*from == name || *to == name) })) {
            Some((name, ..)) => entrance = name.clone(),
            None if whole => {},
            None => writer.importer.notes.push(format!("floor {number}: no way the tree declares leads into {first_name}; the labyrinth names a door that has to be written")),
        }
        for level in levels.iter().filter(|level| whole || !known(&level.id)) {
            let spawn = if level.encounters.is_empty() { "    spawn-pool 0\n    respawn-per-hour 0\n".to_owned() } else { format!("    spawn-pool 24\n    respawn-per-hour 6\n    encounter-table {:?}\n", level.name) };
            let _ = writeln!(out, "// {}\nlocation {:?} {{\n    kind \"labyrinth\"\n    safe #false\n    level-min {}\n    level-max {}\n    inn-price 0\n    encounters-per-hour {}\n{spawn}}}\n", level.describe, level.name, level.level_min, level.level_max, level.encounters_per_hour);
        }
        for (order, level) in levels.iter().enumerate() {
            let here = called(writer, &level.id);
            let Some(next) = levels.get(order + 1).map(|next| called(writer, &next.id)).or_else(|| room.clone()) else { continue; };
            match joining(&here, &next) {
                Some(name) => {
                    stairs[order] = name;
                    if whole { let _ = writeln!(out, "edge {:?} {{\n    from {here:?}\n    to {next:?}\n    minutes {STAIR_MINUTES}\n    hidden #true\n    encounter-rate 0\n    difficulty {}\n}}\n", stairs[order], looked_for(level)); }
                }
                None => { let _ = writeln!(out, "edge {:?} {{\n    from {here:?}\n    to {next:?}\n    minutes {STAIR_MINUTES}\n    hidden #true\n    encounter-rate 0\n    difficulty {}\n}}\n", stairs[order], looked_for(level)); }
            }
        }
        if !whole {
            let chain: Vec<String> = levels.iter().map(|level| called(writer, &level.id)).chain(room.clone()).collect();
            for (at, from) in chain.iter().enumerate() {
                for (later, to) in chain.iter().enumerate().skip(at + 2) {
                    let Some(stale) = joining(from, to) else { continue; };
                    writer.importer.notes.push(format!("floor {number}: the way {stale:?} from {from} to {to} is kept by hand and is taken out of the file that declares it: {} lie between them now", chain[at + 1..later].join(", ")));
                    writer.importer.removes.push(stale);
                }
            }
        }
        for level in levels.iter().filter(|level| (whole || !known(&level.id)) && !level.encounters.is_empty()) {
            let names = &writer.names;
            groups(&mut out, &level.name, &level.encounters, |id| names.of(&[Kind::Monster], id), &mut writer.importer.notes);
        }
    }
    if let Some(first) = levels.first() {
        let _ = writeln!(out, "labyrinth {:?} {{\n    entrance {entrance:?}", called(writer, &first.id));
        for (order, level) in levels.iter().enumerate() {
            let barred = level.barred_by.as_ref().map(|boss| format!(" barred-by={:?}", writer.names.of(&[Kind::Boss], boss))).unwrap_or_default();
            let _ = writeln!(out, "    level {:?} stair={:?} difficulty={}{barred} {{\n        describe {:?}\n        holds {:?}\n    }}", called(writer, &level.id), stairs[order], level.stair_difficulty, level.describe, level.holds);
        }
        let _ = writeln!(out, "}}\n");
    }
    let mut ground = |place: String, words: &[String], note: Option<&str>| {
        let _ = writeln!(out, "ground {place:?} {{");
        for word in words { let _ = writeln!(out, "    is {word:?}"); }
        if let Some(note) = note { let _ = writeln!(out, "    note {note:?}"); }
        let _ = writeln!(out, "}}\n");
    };
    for card in &more.grounds { ground(called(writer, &card.zone), &card.ground, Some(&card.note)); }
    for level in levels { ground(called(writer, &level.id), &level.ground, None); }
    Written { path: format!("floors/{number}/labyrinth.kdl"), text: format!("pack \"world\"\n\n{MARK}\n// The labyrinth of floor {number} as the chain of levels it is climbed by, and what the\n// ground of each of the floor's places is.\n\n{out}") }
}

fn shelf<'a>(writer: &mut Writer<'a, '_>, rewrites: &Rewrites<'a>, number: u8, more: &frontier::Floor<'a>) -> Written {
    let (mut world, mut battle) = (String::new(), String::new());
    let outside = |kind: &str| rewrites.world.and_then(|content| content.remedies.iter().find(|def| def.kind.name() == kind && def.potency == 1000 && (def.condition.is_some() || def.eases > 0)).map(|def| (def.eases, def.condition.map(|held| content.conditions[held.index()].name.clone()))));
    let mut thing = |id: &str, name: &str, rarity: &str, kind: &str, price: u32, heals: Option<u32>| {
        let _ = writeln!(world, "    item {name:?} {{\n        rarity {rarity:?}\n        kind \"consumable\"\n        buy-price {price}\n        sell-price {}\n    }}\n", price / 4);
        let _ = writeln!(world, "    remedy {name:?} {{\n        kind {kind:?}");
        if let Some(heals) = heals { let _ = writeln!(world, "        heals {heals}"); }
        if let Some((eases, condition)) = outside(kind) {
            if eases > 0 { let _ = writeln!(world, "        eases {eases}"); }
            if let Some(condition) = condition { let _ = writeln!(world, "        condition {condition:?}"); }
        }
        let _ = writeln!(world, "    }}\n");
        if let Some(ability) = ability(kind) { let _ = writeln!(battle, "    item {id:?} ability={ability:?} mirrors-item={name:?}"); }
    };
    for card in &more.remedies { thing(&card.id, &card.name, &card.rarity, &card.kind, card.price, card.heals); }
    for card in &more.tools { thing(&card.id, &card.name, &card.rarity, &card.kind, card.price, None); }
    for card in &more.utility_tools { utility_thing(card, &mut world); }
    let timed = more.remedies.iter().filter(|card| card.over_ticks.is_some() || card.lasts_ticks.is_some() || card.gives.is_some()).count() + more.tools.len();
    if timed > 0 { writer.importer.notes.push(format!("floor {number}: {timed} remedies and field tools say how long they last or which status they give; in a fight a thing does what its kind does, so those numbers are not carried over")); }
    let battle = if battle.is_empty() { String::new() } else { format!("\nbattle {{\n{battle}}}\n") };
    Written { path: format!("floors/{number}/shelf.kdl"), text: format!("{MARK}\n\nworld {{\n{world}}}{battle}") }
}

fn utility_thing(card: &UtilityToolCard, out: &mut String) {
    let _ = writeln!(out, "    item {:?} {{\n        rarity {:?}\n        kind \"tool\"\n        buy-price {}\n        sell-price {}\n    }}\n", card.name, card.rarity, card.price, card.price / 4);
}

/// How the floor's new things are made: its remedies and field tools as their cards
/// say, and the plain gear its shops now sell as the floor's plain gear is made already.
/// Each recipe goes into the floor's book of its craft, on pages added to that book.
fn making<'a>(writer: &mut Writer<'a, '_>, world: &Content, number: u8, more: &frontier::Floor<'a>) -> Option<Written> {
    let floor = world.floors.iter().find(|floor| floor.number == number);
    let title = |book: &a2_content::BookDef| world.items[book.item.index()].name.clone();
    // A recipe is taught by the floor's book of its craft: a shop's if the floor has one, else an errand's, else a chest's.
    let book_of = |craft: &str| {
        let floor = floor?;
        let rank = |book: &&a2_content::BookDef| match book.from { Origin::Shop(_) => 0, Origin::Quest(_) => 1, _ => 2 };
        world.books.iter().filter(|book| floor.items.contains(&book.item) && book.craft.is_some_and(|skill| world.skills[skill.index()].name == craft)).min_by_key(rank).map(title)
    };
    let mut out = String::new();
    let mut pages: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let taught = |pages: &mut BTreeMap<String, Vec<String>>, out: &mut String, recipe: &str, book: Option<String>, notes: &mut Vec<String>| {
        match book {
            Some(book) => { let _ = writeln!(out, "    in-book {book:?}\n}}\n"); pages.entry(book).or_default().push(recipe.to_owned()); }
            None => { let _ = writeln!(out, "}}\n"); notes.push(format!("recipe {recipe}: no book of its craft is in the import context for floor {number}, so nothing teaches it and it is only worked out")); }
        }
    };
    let shelf: Vec<(&str, &str, &str, &Making)> = more.remedies.iter().map(|card: &&RemedyCard| (card.id.as_str(), card.name.as_str(), card.rarity.as_str(), &card.making)).chain(more.tools.iter().map(|card: &&FieldToolCard| (card.id.as_str(), card.name.as_str(), card.rarity.as_str(), &card.making))).chain(more.utility_tools.iter().map(|card: &&UtilityToolCard| (card.id.as_str(), card.name.as_str(), card.rarity.as_str(), &card.making))).collect();
    for (id, name, rarity, how) in shelf {
        let _ = writeln!(out, "recipe {id:?} {{\n    craft {:?}\n    station {:?}\n    tier {rarity:?}\n    makes {name:?} qty={}\n    difficulty {}\n    minutes {}", how.craft, how.station, how.makes_qty, how.difficulty, how.minutes);
        for mix in &how.ingredients {
            match (&mix.id, &mix.group) { (Some(named), _) => { let _ = writeln!(out, "    ingredient {:?} {}", writer.names.of(&[Kind::Item], named), mix.qty); } (None, Some(group)) => { let _ = writeln!(out, "    ingredient-of {group:?} {}", mix.qty); } (None, None) => {} }
        }
        for fuel in &how.fuel { let _ = writeln!(out, "    fuel {:?} {}", fuel.stock, fuel.amount); }
        for need in &how.parts { let _ = writeln!(out, "    part {:?} {}", need.id, need.qty); }
        taught(&mut pages, &mut out, id, book_of(&how.craft), &mut writer.importer.notes);
    }
    // A plain thing a shop sells is made as the floor's plain thing of its sort is made: a
    // weapon as the common shop weapon with or without a haft, as it has one; armor of
    // leather, hide or cloth as the common shop armor. It is taught by the same book.
    let plain = |weapon: bool, hafted: bool| floor.and_then(|floor| world.recipes.iter().filter(|recipe| recipe.tier == ItemRarity::Common).find(|recipe| match recipe.makes {
        Made::Item(item) if floor.items.contains(&item) => { let made = &world.items[item.index()]; if weapon { made.kind == ItemKind::Weapon && recipe.parts.iter().any(|(part, _)| part.name() == "haft") == hafted } else { made.kind == ItemKind::Armor } }
        _ => false,
    }));
    let gear: Vec<(&str, &str, bool, bool)> = more.weapons.iter().filter(|card| card.buy_price.is_some()).map(|card| (card.id.as_str(), card.name.as_str(), true, HAFTED.contains(&card.weapon_type.as_str())))
        .chain(more.armor.iter().filter(|card| card.buy_price.is_some()).map(|card| (card.id.as_str(), card.name.as_str(), false, false))).collect();
    for (id, name, weapon, hafted) in gear {
        let Some(model) = plain(weapon, hafted).or_else(|| plain(weapon, !hafted)) else { writer.importer.notes.push(format!("recipe make-{id}: floor {number} has no plain {} whose making it could follow; none is written", if weapon { "weapon" } else { "armor" })); continue; };
        let recipe = format!("make-{id}");
        let _ = writeln!(out, "recipe {recipe:?} {{\n    craft {:?}\n    station {:?}\n    tier \"common\"\n    makes {name:?} qty=1\n    difficulty {}\n    minutes {}", world.skills[model.craft.index()].name, model.station.name(), model.difficulty, model.minutes);
        for (stock, amount) in &model.fuel { let _ = writeln!(out, "    fuel {:?} {amount}", stock.name()); }
        // What it is fitted with follows what it is: a haft where the type has one.
        let has_haft = model.parts.iter().any(|(part, _)| part.name() == "haft");
        if weapon && hafted && !has_haft { let _ = writeln!(out, "    part \"haft\" 1"); }
        for (part, count) in model.parts.iter().filter(|(part, _)| !(weapon && !hafted && part.name() == "haft")) { let _ = writeln!(out, "    part {:?} {count}", part.name()); }
        taught(&mut pages, &mut out, &recipe, world.books.iter().find(|book| book.teaches.contains(&model.id)).map(title), &mut writer.importer.notes);
    }
    if out.is_empty() { return None; }
    for (book, recipes) in &pages {
        let _ = writeln!(out, "pages {book:?} {{");
        for recipe in recipes { let _ = writeln!(out, "    teaches {recipe:?}"); }
        let _ = writeln!(out, "}}\n");
    }
    Some(Written { path: format!("floors/{number}/making.kdl"), text: format!("pack \"world\"\n\n{MARK}\n// How the shelf tools and plain gear that floor {number} gained are made, and the\n// pages that put each recipe in the floor's book of its craft.\n\n{out}") })
}

pub(crate) fn stock<'a>(writer: &Writer<'a, '_>, number: u8, more: &frontier::Floor<'a>) -> Option<Written> {
    let mut counters: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
    let mut shelve = |vendor: &str, name: &str, price: u32| counters.entry(writer.names.of(&[Kind::Vendor], vendor)).or_default().push((name.to_owned(), price));
    for card in &more.weapons { for source in card.sources.iter().filter(|source| source.how == SourceKind::Shop) { if let (Some(vendor), Some(price)) = (&source.from, card.buy_price) { shelve(vendor, &card.name, price); } } }
    for card in &more.armor { for source in card.sources.iter().filter(|source| source.how == SourceKind::Shop) { if let (Some(vendor), Some(price)) = (&source.from, card.buy_price) { shelve(vendor, &card.name, price); } } }
    for card in &more.remedies { for vendor in &card.sold_by { shelve(vendor, &card.name, card.price); } }
    for card in &more.tools { for vendor in &card.sold_by { shelve(vendor, &card.name, card.price); } }
    for card in &more.utility_tools { for vendor in &card.sold_by { shelve(vendor, &card.name, card.price); } }
    if counters.is_empty() { return None; }
    let mut out = String::new();
    for (vendor, goods) in &counters {
        let _ = writeln!(out, "shelf {vendor:?} {{");
        for (name, price) in goods { let _ = writeln!(out, "    stock {name:?} price={price}"); }
        let _ = writeln!(out, "}}\n");
    }
    Some(Written { path: format!("floors/{number}/stock.kdl"), text: format!("pack \"world\"\n\n{MARK}\n// What the shops of floor {number} sell of the weapons, armor, remedies and tools the cards bring.\n\n{out}") })
}

/// The floor's further places to live.
fn lodgings<'a>(writer: &mut Writer<'a, '_>, number: u8, more: &frontier::Floor<'a>) -> Written {
    let mut out = String::new();
    for card in &more.dwellings {
        let zone = writer.importer.have.zones.iter().find(|zone| zone.id == card.zone || hyphenated(&zone.name) == card.zone).map_or_else(|| writer.names.of(&[Kind::Zone], &card.zone), |zone| zone.name.clone());
        let _ = writeln!(out, "dwelling {:?} {{\n    location {zone:?}\n    rung {:?}", card.name, match card.rung { Tenure::LetRoom => "let-room", Tenure::Lease => "lease", Tenure::Deed => "deed" });
        if let Some(rent) = card.rent_weekly { let _ = writeln!(out, "    rent-weekly {rent}"); }
        if let Some(price) = card.price { let _ = writeln!(out, "    price {price}"); }
        let _ = writeln!(out, "    beds {}\n    comfort {}", card.beds, card.comfort);
        for feature in &card.features { let _ = writeln!(out, "    feature {feature:?}"); }
        let _ = writeln!(out, "    furnish-slots {}\n    describe {:?}\n    drawback {:?}\n}}\n", card.furnish_slots, card.describe, card.drawback);
    }
    Written { path: format!("floors/{number}/lodgings.kdl"), text: format!("pack \"world\"\n\n{MARK}\n// More rooms, houses and shops of floor {number} that can be lived in, for a world twice the\n// size the floor's first dwellings were written for.\n\n{out}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::tests::{builds, root, tree};
    use a2_content::{Ground, RemedyKind};

    #[test]
    fn remedies_without_a_fight_use_have_no_battle_ability() {
        assert_eq!(ability("salve"), None);
        assert_eq!(ability("poultice"), None);
        assert_eq!(ability("sleeping-draught"), None);
        assert_eq!(ability("antidote"), Some("drink-antidote"));
        assert_eq!(ability("medkit"), Some("bind-wound"));
    }

    #[test]
    fn utility_tools_write_world_items_without_battle_items() {
        let card = UtilityToolCard { id: "eye-ring-probe".into(), name: "Eye-Ring Probe".into(), floor: 88, rarity: "common".into(), describe: "Tests the crust over brine.".into(), price: 175_000, sold_by: vec!["lipside-apothecary".into()], making: Making { craft: "carpentry".into(), station: "bench".into(), difficulty: 500, minutes: 35, makes_qty: 1, ingredients: Vec::new(), fuel: vec![crate::life::Fuel { stock: "bone".into(), amount: 2 }], parts: Vec::new() } };
        let mut world = String::new();
        utility_thing(&card, &mut world);
        assert!(world.contains("item \"Eye-Ring Probe\""));
        assert!(world.contains("kind \"tool\""));
        assert!(!world.contains("battle"));
    }

    #[test]
    fn shelf_cards_write_making_without_their_floor_in_the_import_context() {
        let (dir, parts, mut frontier) = crate::import::tests::alone("frontier-making-without-floor-context");
        frontier.iter_mut().find(|part| part.part == "floor-11-places").unwrap().cards.push(serde_json::from_str(r#"{"card":"remedy","id":"test-remedy","name":"Test Remedy","floor":11,"rarity":"common","kind":"tonic","describe":"A test remedy.","heals":1,"over_ticks":null,"treats":null,"gives":null,"lasts_ticks":null,"price":10,"sold_by":[],"making":{"craft":"mixing","station":"kitchen","difficulty":1,"minutes":1,"makes_qty":1,"ingredients":[],"fuel":[],"parts":[]}}"#).unwrap());
        let preview = crate::import::into(&dir, &parts, &frontier, &[], true).unwrap().0;
        let making = preview.files.iter().find(|file| file.path == "floors/11/making.kdl").unwrap();
        assert!(making.text.contains("recipe \"test-remedy\""), "{}", making.text);
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn empty_encounters_do_not_write_an_empty_table() {
        let mut out=String::new();let mut notes=Vec::new();
        super::groups(&mut out,"quiet-level",&[],|id|id.to_owned(),&mut notes);
        assert!(out.is_empty());
        assert!(notes.is_empty());
    }

    #[test]
    fn floor_98_import_writes_the_tiger_gate_on_the_winch_loft_route() {
        let root = crate::import::tests::root();
        let crate::pack::Pack::Arsenal(parts, frontier) = crate::pack::read(&[root.join("content/cards/pack-98")]).unwrap() else { panic!("floor 98 is a frontier pack") };
        let imported = crate::import::into(&root.join("content"), &parts, &frontier, &[], true).unwrap().0;
        let world = imported.files.iter().find(|file| file.path == "floors/98/world.kdl").unwrap();
        assert!(world.text.contains("    from \"Winch Loft\"\n    to \"Keeper's Gallery\"\n    minutes 30\n    hidden #false\n    encounter-rate 0\n    barred-by \"Longpace The Gallery Tiger\""), "{}", world.text);
    }

    #[test]
    fn floor_90_import_keeps_the_tower_and_its_first_room_distinct() {
        let root = crate::import::tests::root();
        let crate::pack::Pack::Arsenal(parts, frontier) = crate::pack::read(&[root.join("content/cards/pack-90")]).unwrap() else { panic!("floor 90 is a frontier pack") };
        let imported = crate::import::into(&root.join("content"), &parts, &frontier, &[], true).unwrap().0;
        let world = imported.files.iter().find(|file| file.path == "floors/90/world.kdl").unwrap();
        let labyrinth = imported.files.iter().find(|file| file.path == "floors/90/labyrinth.kdl").unwrap();
        assert!(world.text.contains("location \"The Last Ridge\""));
        assert!(world.text.contains("edge \"floor-90-labyrinth-door\" {\n    from \"The Last Ridge\"\n    to \"The Whistling Hall\"\n    minutes 15"));
        assert!(labyrinth.text.contains("labyrinth \"The Whistling Hall\""));
        assert_eq!(labyrinth.text.matches("ground \"The Whistling Hall\"").count(), 1);
    }

    #[test]
    fn floor_93_import_writes_card_equipment_to_gear() {
        let root = crate::import::tests::root();
        let crate::pack::Pack::Arsenal(parts, frontier) = crate::pack::read(&[root.join("content/cards/pack-93")]).unwrap() else { panic!("floor 93 is a frontier pack") };
        let imported = crate::import::into(&root.join("content"), &parts, &frontier, &[], true).unwrap().0;
        let gear = imported.files.iter().find(|file| file.path == "floors/93/gear.kdl").unwrap();
        assert!(gear.text.contains("item \"Pale-Bill\""));
        assert!(gear.text.contains("equipment \"pale-bill\""));
        assert!(!gear.text.contains("Steam Cress Soup"));
        assert!(!imported.files.iter().any(|file| file.path == "floors/93/items.kdl"));
    }

    fn packs() -> (Vec<crate::cards::PackPart>, Vec<crate::frontier::Part>) {
        let crate::pack::Pack::Arsenal(parts, frontier) = crate::pack::read(&["content/cards/pack-01", "content/cards/pack-04/corrected", "content/cards/pack-05/corrected"].map(|dir| root().join(dir))).unwrap() else { panic!("packs 01, 04 and 05 are an arsenal pack") };
        (parts, frontier)
    }

    #[test]
    fn floors_one_to_three_build_together_with_their_labyrinths_field_bosses_and_shelves() {
        let dir = tree("frontier-floors");
        builds(&dir, "1 2 3");
        let world = a2_cardinal::compile(&dir).unwrap();
        let battle = a2_cardinal::battle::compile_battle_unlocked(&dir).unwrap().0;
        assert_eq!(world.floors.iter().map(|floor| floor.number).collect::<Vec<_>>(), [1, 2, 3]);
        let place = |name: &str| world.locations.iter().find(|def| def.name == name).unwrap_or_else(|| panic!("the place {name}")).id;
        let boss = |name: &str| world.bosses.iter().find(|def| def.name == name).unwrap_or_else(|| panic!("the boss {name}")).id;
        // The first floor is played as it is: no chain of levels, no field boss, and twelve more places to live.
        assert!(world.labyrinth(1).is_none() && world.bosses.iter().all(|def| def.name != "Rusk the Chain Captain"));
        let beds = |floor: u8| world.dwellings.iter().filter(|def| world.floors[usize::from(floor) - 1].locations.contains(&def.location)).map(|def| u32::from(def.beds)).sum::<u32>();
        // Each floor's own dwellings, the beds the request counts beside them, and the one bed of
        // each cookshop written by hand: two on the first floor, one on each of the others.
        assert_eq!((beds(1), beds(2), beds(3)), (106 + 40 + 2, 24 + 42 + 1, 24 + 42 + 1));
        for (floor, name, first, last, room, field_boss, lord, den) in [
            (2, "Lapis Labyrinth", "Lapis Labyrinth", "Throne Approach", "Taurus Throne", "Bullbous Bow", "Asterius The Taurus King", "Bullbous Den"),
            (3, "Mist Labyrinth", "Mist Labyrinth", "Sanctum Stair", "Treant Sanctum", "Nephila Regina", "Nerius The Evil Treant", "Queen Spider Cave"),
        ] {
            // The shipped climb is kept by hand at half the depth the cards asked: the entrance,
            // a middle level and the final approach.
            let tower = world.labyrinth(floor).unwrap_or_else(|| panic!("floor {floor} has a labyrinth"));
            assert_eq!((tower.name.as_str(), tower.levels.len(), tower.levels[0].location, tower.levels[2].location), (name, 3, place(first), place(last)));
            // The field boss bars the door, is met in the country, and leaves the floor its own boss.
            assert_eq!(tower.levels.iter().map(|level| level.barred_by).collect::<Vec<_>>(), [Some(boss(field_boss)), None, None]);
            assert_eq!((world.bars(boss(field_boss)), world.bars(boss(lord))), (Some(tower.entrance), None));
            assert_eq!((world.bosses[boss(field_boss).index()].location, world.bosses[boss(lord).index()].location), (place(den), place(room)));
            assert_eq!(world.floors[usize::from(floor) - 1].boss, Some(boss(lord)));
            // The door is in plain sight and each stair has to be found, harder than the one before; the last ends in the boss room.
            assert!(tower.levels.iter().all(|level| world.edges[level.stair.index()].hidden && world.edges[level.stair.index()].difficulty == 1000 + level.stair_difficulty) && !world.edges[tower.entrance.index()].hidden);
            assert!(tower.levels.windows(2).all(|pair| pair[1].stair_difficulty > pair[0].stair_difficulty));
            let top = &world.edges[tower.levels[2].stair.index()];
            assert!([top.from, top.to].contains(&place(room)));
            assert!(tower.levels.iter().all(|level| !world.ground(level.location).is_empty() && world.locations[level.location.index()].encounter_table.is_some()));
        }
        // Ground is on the places, a chest stands on the level its card names, and a fear of heights is of the mesa's ledges.
        assert_eq!((world.ground(place("South Pasture")), world.ground(place("Windcut Shelf"))), (&[Ground::Open][..], &[Ground::Narrow, Ground::Heights][..]));
        assert_eq!(world.chests_on(place("Throne Approach")).map(|chest| chest.name.as_str()).collect::<Vec<_>>(), ["throneward-supply-box"]);
        let heights = world.traits.iter().find(|def| def.name == "afraid-of-heights").unwrap().id;
        assert_eq!((world.fear_at([(heights, 2)].into_iter(), place("Windcut Shelf")), world.fear_at([(heights, 2)].into_iter(), place("South Pasture"))), (2, 0));
        // What kind of thing a creature is is a tag of its species, where a fear looks for it.
        let tags = |species: &str| battle.species.iter().find(|def| def.name == species).unwrap().tags.iter().map(|tag| battle.tags[tag.index()].as_str()).collect::<Vec<_>>();
        assert!(tags("taurus-ironguard").contains(&"taurus") && tags("taurus-ironguard").contains(&"humanoid") && tags("glassweb-spider").contains(&"spider") && tags("nephila-regina").contains(&"spider"));
        // The shelf is remedies of kinds, sold where the cards say, and everything new is in a book of the floor.
        let item = |name: &str| world.items.iter().find(|def| def.name == name).unwrap_or_else(|| panic!("the item {name}")).id;
        assert_eq!((world.remedy_kind(item("Sting Salve")), world.remedy_kind(item("Wind Tonic")), world.remedy_kind(item("Hornet Smoke"))), (Some(RemedyKind::Antidote), Some(RemedyKind::Tonic), Some(RemedyKind::SmokePot)));
        let apothecary = world.vendors.iter().find(|def| def.name == "urbus-apothecary").unwrap();
        assert!(apothecary.stock.iter().any(|stock| stock.item == item("Sting Salve") && stock.price == 160));
        for (book, recipe) in [("The Herdsman's Workshop", "make-mesa-plain-sword"), ("Casks Above the Grass", "sting-salve"), ("Four Corners in Leather", "make-mesa-hide-bracers")] {
            let taught = world.recipes.iter().find(|def| def.name == recipe).unwrap_or_else(|| panic!("the recipe {recipe}")).id;
            assert!(world.books.iter().find(|def| def.item == item(book)).unwrap().teaches.contains(&taught), "{book} teaches {recipe}");
        }
        // The scenarios the two floors are swept with are written against them, built or not.
        let scenarios = a2_cardinal::battle::compile_scenarios(&root().join("tests/battle/floors"), &battle).unwrap_or_else(|error| panic!("the scenarios of floors 2 and 3 compile: {error:?}"));
        assert_eq!(scenarios.scenarios.len(), 30, "thirteen creatures and two bosses a floor");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    #[test]
    fn the_first_floor_takes_its_field_boss_and_eight_levels_when_asked() {
        let dir = tree("frontier-deepen");
        let (parts, frontier) = packs();
        let (imported, _) = crate::import::into(&dir, &parts, &frontier, &[1], false).unwrap_or_else(|error| panic!("the import lands: {error}"));
        for path in ["floors/1/field-boss.kdl", "floors/1/trophy.kdl", "floors/1/labyrinth.kdl", "floors/1/bestiary/gutter-mastiff.kdl", "floors/1/bestiary/drowned-weaver.kdl", "floors/1/lodgings.kdl"] { assert!(imported.files.iter().any(|file| file.path == path), "{path} is written"); }
        // The shipped floor keeps two of the cards' tiers by hand, joined to each other and the
        // second to the boss room. Both ways would walk past the levels now written between
        // them, and are the one thing of a file kept by hand the import takes out.
        let floor_one: Vec<&String> = imported.notes.iter().filter(|note| note.starts_with("floor 1")).collect();
        for way in ["the way \"route-8\" from Town Watch Beat to Burrow Depths is kept by hand and is taken out", "the way \"route-11\" from Burrow Depths to Illfang's Chamber is kept by hand and is taken out"] {
            assert!(floor_one.iter().any(|note| note.contains(way)), "`{way}` among {floor_one:#?}");
        }
        assert_eq!(imported.removes, ["route-8", "route-11"]);
        let shipped = std::fs::read_to_string(root().join("content/floors/1/world.kdl")).unwrap();
        let block = |name: &str, from: &str, to: &str| {
            let start = shipped.find(&format!("edge {name:?} {{\n")).unwrap_or_else(|| panic!("the shipped floor declares {name}"));
            let end = start + shipped[start..].find("\n}\n\n").unwrap() + 4;
            assert!(shipped[start..end].contains(&format!("from {from:?}\n    to {to:?}\n")), "{name} joins {from} to {to}");
            shipped[start..end].to_owned()
        };
        let stale = [block("route-8", "Town Watch Beat", "Burrow Depths"), block("route-11", "Burrow Depths", "Illfang's Chamber")];
        assert_eq!(std::fs::read_to_string(dir.join("floors/1/world.kdl")).unwrap(), shipped.replace(&stale[0], "").replace(&stale[1], ""));
        builds(&dir, "1");
        let world = a2_cardinal::compile(&dir).unwrap();
        let place = |name: &str| world.locations.iter().find(|def| def.name == name).unwrap_or_else(|| panic!("the place {name}")).id;
        let boss = |name: &str| world.bosses.iter().find(|def| def.name == name).unwrap_or_else(|| panic!("the boss {name}")).id;
        let tower = world.labyrinth(1).expect("the first floor has a labyrinth");
        assert_eq!(tower.levels.iter().map(|level| world.locations[level.location.index()].name.as_str()).collect::<Vec<_>>(), ["Town Watch Beat", "Kobold Warrens", "Sunken Spider Den", "Burrow Depths", "Drowned Gallery", "Chain Store Vault", "Sunless Kennels", "Illfang's Approach"]);
        // The captain holds the first level and bars the stair down from it; the floor is still Illfang's.
        let rusk = boss("Rusk the Chain Captain");
        assert_eq!((world.bosses[rusk.index()].location, tower.levels[1].barred_by, world.bars(rusk)), (place("Town Watch Beat"), Some(rusk), Some(tower.levels[0].stair)));
        assert_eq!(world.floors[0].boss, Some(boss("Illfang the Kobold Lord")));
        let top = &world.edges[tower.levels[7].stair.index()];
        assert!([top.from, top.to].contains(&place("Illfang's Chamber")));
        assert!(world.monsters.iter().any(|def| def.name == "Gutter Mastiff") && world.items.iter().any(|def| def.name == "Rusk Sigil Blade"));
        assert_eq!(world.ground(place("Illfang's Approach")), [Ground::Narrow, Ground::Heights]);
        // Asked again without the floor, the import takes its field boss and levels back out and leaves the places to live.
        let (again, _) = crate::import::into(&dir, &parts, &frontier, &[], true).unwrap();
        assert!(again.files.iter().any(|file| file.path == "floors/1/lodgings.kdl") && !again.files.iter().any(|file| file.path == "floors/1/labyrinth.kdl"));
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }
    #[test]
    fn upper_floors_build_with_gated_climbs_boss_keys_and_guild_halls() {
        let dir = tree("upper-frontier");
        builds(&dir, "1 2 3 4 5 6 7 8 9 10");
        let world = a2_cardinal::compile(&dir).unwrap();
        let (_, frontier) = packs();
        let cards = crate::frontier::by_floor(&frontier);
        for number in 4..=10 {
            let authored = &cards[&number];
            let floor = world.floors.iter().find(|floor| floor.number == number).unwrap();
            // The climb is kept by hand at three of the six levels the cards describe.
            let labyrinth = world.labyrinth(number).unwrap();
            assert_eq!(labyrinth.levels.len(), 3);
            let field = labyrinth.levels[0].barred_by.expect("the field boss bars the entrance");
            assert_ne!(floor.boss, Some(field));
            assert_eq!(world.bars(field), Some(labyrinth.entrance));
            assert!(labyrinth.levels[1..].iter().all(|level| level.barred_by.is_none()));
            let key = world.keys.iter().find(|key| key.from == a2_content::Origin::BossPart(field)).expect("the field boss yields its key");
            assert_eq!(key.chance.get(), 1000);
            assert_eq!(key.harvest.as_ref().unwrap().state, a2_content::HarvestState::Broken);
            // A chest of a level taken out stands on a level that was kept: every chest the
            // cards put in the climb is still in it.
            for chest in authored.levels.iter().flat_map(|level| &level.chests) {
                let stands = world.chests.iter().find(|found| found.name == *chest).unwrap_or_else(|| panic!("floor {number} has the chest {chest}")).location;
                assert!(labyrinth.levels.iter().any(|level| level.location == stands), "floor {number}: the chest {chest} stands on a level of the climb");
            }
            let dwellings: Vec<_> = world.dwellings.iter().filter(|dwelling| authored.dwellings.iter().any(|card| card.name == dwelling.name)).collect();
            assert_eq!(dwellings.len(), 12);
            assert_eq!(dwellings.iter().map(|dwelling| u32::from(dwelling.beds)).sum::<u32>(), 42);
            assert!(authored.dwellings.iter().any(|card| card.beds == 6 && card.features.iter().any(|feature| feature == "kitchen") && card.features.iter().any(|feature| matches!(feature.as_str(), "forge" | "cellar"))));
        }
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

}
