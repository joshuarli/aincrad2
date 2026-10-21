//! Everything wrong with a life pack, each as `part / kind id: what`.
//!
//! The rules are the request's: ids and references, the closed lists, the number
//! scales, how many of each kind a part holds, the tier rule for recipes, the economy
//! closing on itself, cast sheets adding up to their budgets, and no text being a
//! near-copy of another. A scale the request gives for the first floor is carried to
//! the others the way the request says it grows.
//!
//! The world pack does not say which floor a thing of its own belongs to, so the rules
//! that every bulk material, rare material, boss part and town of a floor has its card
//! are held against everything the built tree defines at once, and what is missing is
//! reported under `floors`. That is exact while the tree builds the floors the pack
//! describes, so a pack is checked against the tree with those floors built, whether or
//! not the tree's manifest lists them.

use std::collections::{BTreeMap, BTreeSet};
use hashbrown::{HashMap, HashSet};
use std::fmt::Display;

use crate::cards::{GoodKind, Ground, Inventory};
use crate::life::{ArmorSlot, Background, Book, Brewing, Card, CastMember, CastTier, Chest, Condition, Dish, Drink, DrinkKind, Dwelling, Errand, Family, FeastDay, Fish, FloorLife, Furnishing, Gear, Habit, How, Ingredient, Key, Kind, Material, Modifier, ModifierKind, Part, Pastime, Portion, Rank, Recipe, Scale, Source, Tenure, Tool, Town, Trait, Vista, Water};

fn life_food_group(name: &str) -> bool {
    a2_content::FoodGroup::parse(name).is_some_and(|group| group != a2_content::FoodGroup::Game)
}

pub const STOCKS: [&str; 5] = ["hide", "metal", "wood", "fibre", "bone"];
pub const CRAFTS: [&str; 5] = ["smithing", "tailoring", "carpentry", "cooking", "mixing"];
pub const SKILLS: [&str; 12] = ["smithing", "tailoring", "carpentry", "cooking", "mixing", "fishing", "searching", "combat", "first-aid", "foraging", "stalking", "gardening"];
/// The made parts other recipes ask for.
pub const PARTS: [&str; 5] = ["haft", "grip", "fittings", "cask", "pot"];
pub const RARITIES: [&str; 5] = ["poor", "common", "uncommon", "rare", "epic"];
pub const CONDITION_SLOTS: [&str; 7] = ["meal", "drink", "stimulant", "mood", "sleep", "bleeding", "infection"];
pub const FEATURES: [&str; 14] = ["bath", "kitchen", "larder", "cellar", "forge", "bench", "loom", "still", "curing-rack", "garden", "shopfront", "dock", "view", "stable"];
pub const FURNISHING_KINDS: [&str; 12] = ["bed", "bedding", "table", "chairs", "lamp", "rug", "shelf", "stove", "tub", "curtains", "chest", "mantel-piece"];
pub const WEATHER: [&str; 7] = ["clear", "overcast", "rain", "fog", "snow", "wind", "heat"];
pub const HARVEST_STATES: [&str; 3] = ["intact", "broken", "severed"];
pub const STRESS_CAUSES: [&str; 11] = ["friend-died", "saw-death", "near-death", "betrayed", "debt", "slept-rough", "unfed", "craving", "homesick", "fear", "alone"];
/// The person stats that take no argument.
pub const PLAIN_STATS: [&str; 17] = ["fatigue-rate", "rest-rate", "mending-rate", "hp-recovery", "alcohol-tolerance", "carry", "stress-gain", "stress-fade", "shaken-at", "steadiness", "leisure-need", "xp-gain", "belief-capacity", "haggle", "warmth-gain", "persuasion", "comfort-need"];
/// The person stats that are a fighter's attributes.
pub const FIGHT_STATS: [&str; 5] = ["might", "agility", "endurance", "perception", "will"];
/// The weapon types a person can hold, as the request listed them. The battle pack's
/// weapon families also count what creatures are born with, which nobody has an aptitude for.
pub const WEAPON_TYPES: [&str; 15] = ["curved-sword", "greataxe", "greatsword", "halberd", "hammer", "hand-axe", "katana", "knife", "mace", "rapier", "spear", "staff", "sword", "unarmed", "war-pick"];
/// What a pastime may need beyond a feature of a dwelling.
const PASTIME_NEEDS: [&str; 4] = ["water", "tavern", "vista", "partner"];
/// What a craft is worked at. Dishes and drinks name their own station and have no recipe card.
const CRAFT_STATIONS: [(&str, &[&str]); 3] = [("smithing", &["forge"]), ("carpentry", &["bench"]), ("tailoring", &["loom", "curing-rack"])];
/// What levels I to V of a trait cost, times its weight.
const LEVEL_COSTS: [i32; 5] = [1, 3, 6, 10, 15];
/// The fourteen cast members every world has, and the two of them built from forty points.
const CORE_CAST: [&str; 14] = ["kirito", "asuna", "klein", "agil", "argo", "diavel", "kibaou", "lind", "coper", "lisbeth", "silica", "sachi", "nishida", "sasha"];
const LEADS: [&str; 2] = ["kirito", "asuna"];
/// The fields of a cast sheet the source may leave unsettled.
const GUESSABLE: [&str; 11] = ["handle", "real_name", "age", "background", "budget", "temperament", "traits", "weapon", "comfort_food", "friends", "starts"];
/// What one common and one uncommon bulk drop is worth, lowest and highest, on each floor.
const WORTH: [(u32, u32, u32, u32); 10] = [(1, 2, 3, 4), (2, 3, 5, 6), (3, 4, 7, 9), (4, 6, 10, 13), (6, 9, 15, 20), (9, 13, 22, 30), (13, 20, 33, 45), (20, 30, 50, 68), (30, 45, 75, 100), (45, 68, 110, 150)];
/// Two texts this alike, in permille, are one text written twice.
const NEAR_COPY: usize = 720;
/// Prose no longer than this is a word or a phrase, and alike by accident.
const SHORTEST_PROSE: usize = 25;

/// A place where a pack knowingly leaves the request. Its problem is kept out of the
/// list by its exact words, so a card or a count that changes loses the allowance, and
/// `why` says what is let stand and for what reason.
struct Allowance {
    problem: &'static str,
    why: &'static str,
}

/// Every place the pack of the ten floors' life leaves the request on purpose. Nothing
/// here loosens a rule: each names one problem of one card or one part.
const ALLOWANCES: &[Allowance] = &[
    Allowance { problem: "shared-rules: 92 trait cards where the request asks 70 to 90",
        why: "the least the request asks of each family comes to 92 by itself: 7 axes, 16 gifts, 14 flaws, 5 fears, 24 aptitudes (one for each weapon type and each skill, first aid among them), 8 knacks, 4 of appetite and keeping, 14 of lifestyle" },
    Allowance { problem: "shared-cast: 35 cast-member cards where the request asks 22 to 28",
        why: "the request's own roster is fourteen core and sixteen extended names and Klein's five friends, and all five could be named" },
    Allowance { problem: "shared-larder / drink herbal-draught: is the id of an item that exists; refer to it, do not define it again",
        why: "the card is how the Herbal Draught that exists is brewed, not a second draught, so it carries that thing's id" },
    Allowance { problem: "shared-larder: 9 attempts at the food of home where the request asks 4 to 5",
        why: "five plain dishes are attempts at the food of home, and so are the four dishes the feast days are kept with: Christmas cake, ozoni, hanami dango and sekihan" },
    Allowance { problem: "shared-larder / ingredient hops: is in no dish, only in drinks",
        why: "hops are a staple the request itself lists, and they are brewed, not cooked" },
    Allowance { problem: "shared-larder / ingredient coffee-beans: is in no dish, only in drinks",
        why: "coffee beans are a staple the request itself lists, and they are brewed, not cooked" },
    Allowance { problem: "floor-01 / ingredient crab-apples: is in no dish, only in drinks",
        why: "the floor's crab apples are pressed for its cider and too sour for any dish" },
    Allowance { problem: "floor-01 / fish pond-carp: no dish names it",
        why: "it reaches a table as any fish, in Fish on a Stick" },
    Allowance { problem: "floor-01 / fish river-dace: no dish names it",
        why: "it reaches a table as any fish, in Fish on a Stick" },
    Allowance { problem: "floor-01 / fish speckled-char: no dish names it",
        why: "it reaches a table as any fish, in Fish on a Stick" },
    Allowance { problem: "floor-01 / fish millrace-widow: no dish names it",
        why: "the floor's second named fish is a trophy and a price: no key comes from her and no dish is hers" },
    Allowance { problem: "floor-01 / key hollow-amber: chance 60 from a find, which the scales give no chance for",
        why: "the amber is found in the Hidden Hollow and not dropped; with no scale for a find it is put on a creature's" },
    Allowance { problem: "floor-01 / book lake-and-pan: is a book of carpentry and teaches 6 dishes; a dish is taught by a book of cooking",
        why: "the fisher's book teaches the pike rod and the staff, which are carpentry, and what to do with the catch beside them" },
    Allowance { problem: "shared-larder / book the-joiners-rule: belongs to no floor and teaches `make-trout-rod`, a recipe of floor-01",
        why: "the plain rod is in the carpentry primer so that a rod can be made wherever the primer is sold; it is the one recipe of a floor a primer teaches" },
    Allowance { problem: "shared-rules: 0 aptitudes for `foraging` where the request asks 1",
        why: "foraging became a skill after the pack was written, and its aptitude is not carded yet" },
    Allowance { problem: "shared-rules: 0 aptitudes for `stalking` where the request asks 1",
        why: "stalking became a skill after the pack was written, and its aptitude is not carded yet" },
    Allowance { problem: "shared-rules: 0 aptitudes for `gardening` where the request asks 1",
        why: "gardening became a skill after the pack was written, and its aptitude is not carded yet" },
    Allowance { problem: "floor-01: 3 let rooms nearly free, under the scale of rents where the request asks 1",
        why: "a week of the inn's bunks in the Town of Beginnings is 70 col, and a bed no better than a bunk is let for less than that: the garret and the lodging house beside the dormitory" },
    Allowance { problem: "floor-01 / dwelling the-church-dormitory: beds 24 is outside 1..6",
        why: "the place for those with nothing holds as many as end with nothing in the first town, in a world of two hundred as in one of a hundred" },
    Allowance { problem: "floor-01 / dwelling the-lamplighters-hall: beds 28 is outside 1..6",
        why: "a lodging house is the common run of beds in its town: a third of two hundred people cannot have an address in rooms of six" },
    Allowance { problem: "floor-01 / dwelling the-woodcutters-bunkhouse: beds 12 is outside 1..6",
        why: "a lodging house is the common run of beds in its town: a third of two hundred people cannot have an address in rooms of six" },
    Allowance { problem: "floor-01 / dwelling the-carters-yard: beds 22 is outside 1..6",
        why: "a lodging house is the common run of beds in its town: a third of two hundred people cannot have an address in rooms of six" },
    Allowance { problem: "floor-01: 13 dwelling cards where the request asks 9 to 12",
        why: "each of the floor's three towns has a lodging house beside the ten named places the request counted" },
    Allowance { problem: "floor-01: 9 let rooms where the request asks 6 to 8",
        why: "the three lodging houses are let by the bed, as a let room is" },
    Allowance { problem: "floor-01: 16 fish cards where the request asks 11 to 14",
        why: "the first floor's fish were settled as sixteen before the request was written" },
    Allowance { problem: "floor-01: 3 rare fish where the request asks 2",
        why: "the first floor's fish were settled with three rare among them before the request was written" },
    Allowance { problem: "floor-01: 0 draughts where the request asks at least 2",
        why: "the first floor's healing draught is the Herbal Draught that exists, so it and the strong draught are brewed from shared-larder cards" },
    Allowance { problem: "floor-01: 2 attempts at the food of home where the request asks 1",
        why: "the floor's catch makes two dishes of home, eel over rice and salted salmon with rice, and neither is less of an attempt than the other" },
    Allowance { problem: "floor-01: 14 gear cards where the request asks 7 to 10",
        why: "the first floor's kobold-iron weapons are five uncommon made things beside the nine rare and epic ones the request counts" },
    Allowance { problem: "floor-01: 34 recipe cards where the request asks 24 to 32",
        why: "the first floor's shops sell a weapon of each of eleven types and each has its plain recipe, where the request counted on ten plain recipes in all" },
    Allowance { problem: "floor-05: 2 creature families giving ingredients where the request asks 3 to 4",
        why: "the floor's meat is a jackal's, a scorpion's and a beetle's: three kinds of creature, the last two built on one body plan" },
    Allowance { problem: "floor-07: 2 creature families giving ingredients where the request asks 3 to 4",
        why: "the floor's meat is a crocodile's, a crab's and a turtle's: three kinds of creature, and the crab is built on the turtle's body plan" },
    Allowance { problem: "floor-08 / water hollow-trunk-backwater: is hidden and its zone `hollow-trunk` is open: a hidden water is in a hidden zone and only there",
        why: "the floor's hidden place is a nest in the canopy and holds no water; its hidden water is a backwater inside the Hollow Trunk, found by searching there" },
    // Each floor from the fourth up had its hidden place opened by hand when the ten floors
    // were made easier to climb. The water there is still hidden and found only by looking,
    // and a key is still in the chest that stands there; only the place is no longer hidden.
    Allowance { problem: "floor-04 / water chapel-step-pool: is hidden and its zone `sunken-chapel` is open: a hidden water is in a hidden zone and only there",
        why: "the Sunken Chapel was the floor's hidden place until it was opened by hand; its pool is still found only by searching there" },
    Allowance { problem: "floor-05 / water ossuary-sump: is hidden and its zone `sealed-ossuary` is open: a hidden water is in a hidden zone and only there",
        why: "the Sealed Ossuary was the floor's hidden place until it was opened by hand; its sump is still found only by searching there" },
    Allowance { problem: "floor-06 / water gale-cleft-underpool: is hidden and its zone `gale-cleft` is open: a hidden water is in a hidden zone and only there",
        why: "the Gale Cleft was the floor's hidden place until it was opened by hand; its underpool is still found only by searching there" },
    Allowance { problem: "floor-07 / water smugglers-red-pool: is hidden and its zone `smuggler-s-cove` is open: a hidden water is in a hidden zone and only there",
        why: "the Smugglers' Cove was the floor's hidden place until it was opened by hand; its pool is still found only by searching there" },
    Allowance { problem: "floor-09 / water queen-s-road-water: is hidden and its zone `queen-s-way` is open: a hidden water is in a hidden zone and only there",
        why: "the Queen's Way was the floor's hidden place until it was opened by hand; its water is still found only by searching there" },
    Allowance { problem: "floor-10 / water hidden-forge-spring-pool: is hidden and its zone `hidden-forge` is open: a hidden water is in a hidden zone and only there",
        why: "the Hidden Forge was the floor's hidden place until it was opened by hand; its spring is still found only by searching there" },
    Allowance { problem: "floor-04: 0 keys found in the hidden place where the request asks at least 1", why: "a key of the floor is in a chest in the Sunken Chapel, its hidden place until it was opened by hand" },
    Allowance { problem: "floor-05: 0 keys found in the hidden place where the request asks at least 1", why: "a key of the floor is in a chest in the Sealed Ossuary, its hidden place until it was opened by hand" },
    Allowance { problem: "floor-06: 0 keys found in the hidden place where the request asks at least 1", why: "a key of the floor is in a chest in the Gale Cleft, its hidden place until it was opened by hand" },
    Allowance { problem: "floor-07: 0 keys found in the hidden place where the request asks at least 1", why: "a key of the floor is in a chest in the Smugglers' Cove, its hidden place until it was opened by hand" },
    Allowance { problem: "floor-08: 0 keys found in the hidden place where the request asks at least 1", why: "a key of the floor is in a chest in the High Nest, its hidden place until it was opened by hand" },
    Allowance { problem: "floor-09: 0 keys found in the hidden place where the request asks at least 1", why: "a key of the floor is in a chest in the Queen's Way, its hidden place until it was opened by hand" },
    Allowance { problem: "floor-10: 0 keys found in the hidden place where the request asks at least 1", why: "a key of the floor is in a chest in the Hidden Forge, its hidden place until it was opened by hand" },
    Allowance { problem: "floor-03 / key regina-silk-heart: is not what breaking that part of `nephila-regina` yields",
        why: "the queen is the floor's field boss, and her silk heart is had only if her spinnerets are whole when she dies: the opposite of what a broken part yields, and what the key has asked since it was written" },
    Allowance { problem: "floor-10: 2 attempts at the food of home where the request asks 1",
        why: "the eastern floor's kitchen makes two dishes of home, a cutlet bowl and buckwheat noodles, and neither is less of an attempt than the other" },
];

/// What a check found: the problems, and those set aside by a named allowance, each
/// with its reason.
pub struct Checked {
    pub problems: Vec<String>,
    pub allowed: Vec<String>,
    /// Where a card differs from what the tree has since taken over by hand: the import
    /// leaves the tree's version as it is, so the card is superseded, not mistaken.
    pub superseded: Vec<String>,
}

#[derive(Clone, Copy)]
struct At<'a> {
    part: &'a str,
    kind: Kind,
    id: &'a str,
}

#[derive(Default)]
struct Report {
    problems: Vec<String>,
    superseded: Vec<String>,
}

impl Report {
    fn at(&mut self, at: At<'_>, what: impl Display) { self.problems.push(format!("{} / {} {}: {what}", at.part, at.kind.name(), at.id)); }
    /// A card differs from what the tree keeps by hand (`held`), or is wrong.
    fn differs(&mut self, held: bool, at: At<'_>, what: impl Display) {
        let line = format!("{} / {} {}: {what}", at.part, at.kind.name(), at.id);
        if held { self.superseded.push(line); } else { self.problems.push(line); }
    }
    fn part(&mut self, part: &str, what: impl Display) { self.problems.push(format!("{part}: {what}")); }
    /// Something the world has that no card of any floor part answers.
    fn missing(&mut self, kind: Kind, id: &str, what: impl Display) { self.problems.push(format!("floors / {} {id}: {what}", kind.name())); }
}

/// How many of something the request asks a part to hold.
#[derive(Clone, Copy)]
enum Asked { Exactly(usize), Between(usize, usize), AtLeast(usize), AtMost(usize) }

impl Asked {
    fn met(self, count: usize) -> bool {
        match self { Asked::Exactly(want) => count == want, Asked::Between(low, high) => (low..=high).contains(&count), Asked::AtLeast(low) => count >= low, Asked::AtMost(high) => count <= high }
    }
}

impl Display for Asked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Asked::Exactly(want) => write!(f, "{want}"), Asked::Between(low, high) => write!(f, "{low} to {high}"), Asked::AtLeast(low) => write!(f, "at least {low}"), Asked::AtMost(high) => write!(f, "at most {high}") }
    }
}

/// A card and the part it was written in.
struct Found<'a, T> {
    part: &'a str,
    card: &'a T,
}

type Table<'a, T> = BTreeMap<&'a str, Found<'a, T>>;

/// Every card of the pack by kind and id. Where an id is written twice the first stands.
#[derive(Default)]
struct Pack<'a> {
    conditions: Table<'a, Condition>,
    habits: Table<'a, Habit>,
    traits: Table<'a, Trait>,
    backgrounds: Table<'a, Background>,
    pastimes: Table<'a, Pastime>,
    ingredients: Table<'a, Ingredient>,
    fish: Table<'a, Fish>,
    waters: Table<'a, Water>,
    dishes: Table<'a, Dish>,
    drinks: Table<'a, Drink>,
    materials: Table<'a, Material>,
    keys: Table<'a, Key>,
    gear: Table<'a, Gear>,
    tools: Table<'a, Tool>,
    furnishings: Table<'a, Furnishing>,
    recipes: Table<'a, Recipe>,
    books: Table<'a, Book>,
    chests: Table<'a, Chest>,
    towns: Table<'a, Town>,
    errands: Table<'a, Errand>,
    cast: Table<'a, CastMember>,
}

impl<'a> Pack<'a> {
    fn of(parts: &'a [Part]) -> Pack<'a> {
        let mut pack = Pack::default();
        for part in parts {
            let part_name = part.part.as_str();
            macro_rules! keep { ($table:ident, $key:expr, $card:expr) => { { pack.$table.entry($key.as_str()).or_insert(Found { part: part_name, card: $card }); } }; }
            for card in &part.cards {
                match card {
                    Card::Condition(card) => keep!(conditions, card.id, card), Card::Habit(card) => keep!(habits, card.id, card), Card::Trait(card) => keep!(traits, card.id, card),
                    Card::Background(card) => keep!(backgrounds, card.id, card), Card::Pastime(card) => keep!(pastimes, card.id, card), Card::Ingredient(card) => keep!(ingredients, card.id, card),
                    Card::Fish(card) => keep!(fish, card.id, card), Card::Water(card) => keep!(waters, card.id, card), Card::Dish(card) => keep!(dishes, card.id, card), Card::Drink(card) => keep!(drinks, card.id, card),
                    Card::Material(card) => keep!(materials, card.id, card), Card::Key(card) => keep!(keys, card.id, card), Card::Gear(card) => keep!(gear, card.id, card), Card::Tool(card) => keep!(tools, card.id, card),
                    Card::Furnishing(card) => keep!(furnishings, card.id, card), Card::Recipe(card) => keep!(recipes, card.id, card), Card::Book(card) => keep!(books, card.id, card), Card::Chest(card) => keep!(chests, card.id, card),
                    Card::Town(card) => keep!(towns, card.zone, card), Card::Errand(card) => keep!(errands, card.id, card), Card::CastMember(card) => keep!(cast, card.id, card),
                    Card::Scale(_) | Card::FeastDay(_) | Card::FloorLife(_) | Card::Dwelling(_) | Card::Vista(_) => {}
                }
            }
        }
        pack
    }

    /// An ingredient the grocers sell everywhere: one that belongs to no floor.
    fn staple(&self, id: &str) -> bool { self.ingredients.get(id).is_some_and(|found| found.card.floor.is_none()) }

    /// The recipes that ask for a key.
    fn asking(&self, key: &str) -> BTreeSet<&'a str> {
        self.recipes.iter().filter(|(_, found)| found.card.keys.iter().any(|need| need.id == key)).map(|(id, _)| *id).collect()
    }

    /// The books that teach a recipe, dish or drink.
    fn teaching(&self, id: &str) -> Vec<&'a str> {
        self.books.iter().filter(|(_, found)| found.card.teaches.iter().any(|taught| taught == id)).map(|(id, _)| *id).collect()
    }
}

const LIFE_FLOORS: std::ops::RangeInclusive<u8> = 1..=10;

/// The floor a part is of: `floor-03` is 3. The shared parts are of none.
pub(crate) fn floor_of(part: &str) -> Option<u8> {
    let floor: u8 = part.strip_prefix("floor-")?.parse().ok()?;
    (LIFE_FLOORS.contains(&floor) && part == format!("floor-{floor:02}")).then_some(floor)
}

/// How many floors above the first a part's scales sit. What belongs to no floor is
/// held to the first floor's.
fn above(part: &str) -> u32 { floor_of(part).map_or(0, |floor| u32::from(floor) - 1) }

/// A first-floor price that many floors up: about 1.6 times a floor, a low bound
/// rounded down and a high bound up.
fn priced(first: u32, above: u32, up: bool) -> u32 {
    let (mut over, mut under) = (u64::from(first), 1u64);
    for _ in 0..above { over *= 16; under *= 10; }
    u32::try_from(if up { over.div_ceil(under) } else { over / under }).expect("a price ten floors up fits")
}

fn price_range(low: u32, high: u32, above: u32) -> std::ops::RangeInclusive<u32> { priced(low, above, false)..=priced(high, above, true) }

/// What a let room costs a week that many floors up. A room let for less is the floor's
/// nearly free one, for those with nothing.
fn let_room_rents(above: u32) -> std::ops::RangeInclusive<u32> { price_range(150, 450, above) }

/// The proficiency a recipe, dish or drink of a rarity asks: the first floor's range,
/// forty higher a floor, never above 950.
fn difficulty(rarity: &str, above: u32) -> Option<std::ops::RangeInclusive<u32>> {
    let (low, high) = match rarity { "poor" | "common" => (0, 150), "uncommon" => (200, 350), "rare" => (400, 550), "epic" => (600, 650), _ => return None };
    Some((low + 40 * above).min(950)..=(high + 40 * above).min(950))
}

/// The proficiency a fish of a rarity asks of whoever would catch it: thirty higher a
/// floor, never above 950. A poor fish is what anyone lands, so on any floor it may
/// still ask nothing.
fn catching(rarity: &str, above: u32) -> Option<std::ops::RangeInclusive<u32>> {
    let (low, high) = match rarity { "poor" => (0, 0), "common" => (0, 100), "uncommon" => (150, 350), "rare" => (400, 650), "epic" => (750, 900), _ => return None };
    let low = if rarity == "poor" { 0 } else { low + 30 * above };
    Some(low.min(950)..=(high + 30 * above).min(950))
}

fn listed(list: &[&str], value: &str) -> bool { list.contains(&value) }

fn kebab(id: &str) -> bool {
    !id.is_empty() && id.split('-').all(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()))
}

/// Whether a stat is one a card may name: `Ok(true)` for a fight attribute.
fn stat(spelling: &str, pack: &Pack<'_>) -> Result<bool, String> {
    let Some((family, argument)) = spelling.split_once(':') else {
        return if listed(&FIGHT_STATS, spelling) { Ok(true) } else if listed(&PLAIN_STATS, spelling) { Ok(false) } else { Err(format!("there is no person stat `{spelling}`")) };
    };
    let (known, what) = match family {
        "stress-gain" => (listed(&STRESS_CAUSES, argument), "a stress cause"),
        "proficiency-gain" | "reach" | "yield" | "speed" => (listed(&SKILLS, argument), "a skill"),
        "family-gain" => (listed(&WEAPON_TYPES, argument), "a weapon type"),
        "enjoys" => (pack.pastimes.contains_key(argument) || life_food_group(argument), "a pastime of the pack or a food group"),
        "habit-gain" => (pack.habits.contains_key(argument), "a habit of the pack"),
        _ => return Err(format!("there is no person stat `{spelling}`")),
    };
    if known { Ok(false) } else { Err(format!("stat `{spelling}`: `{argument}` is not {what}")) }
}

fn modifiers(at: At<'_>, modifiers: &[Modifier], pack: &Pack<'_>, report: &mut Report) {
    for modifier in modifiers {
        let fight = match stat(&modifier.stat, pack) { Ok(fight) => fight, Err(problem) => { report.at(at, problem); continue; } };
        let size = modifier.amount.unsigned_abs();
        let kind = match modifier.kind { ModifierKind::Flat => "flat", ModifierKind::Scale => "scale" };
        if size == 0 { report.at(at, format!("its modifier on `{}` changes nothing", modifier.stat)); }
        else if fight { if modifier.kind != ModifierKind::Flat || size > 2 { report.at(at, format!("`{}` is a fight stat and takes flat 1 or 2, not {kind} {}", modifier.stat, modifier.amount)); } }
        else if modifier.per_level {
            let on_scale = match modifier.kind { ModifierKind::Flat => (1..=3).contains(&size), ModifierKind::Scale => (10..=60).contains(&size) };
            if !on_scale { report.at(at, format!("`{}` at {kind} {} per level is off the scale (flat 1 to 3, scale 10 to 60)", modifier.stat, modifier.amount)); }
        }
    }
}

/// Where a thing comes from has to be somewhere. Only what belongs to no floor may come
/// from the shop without naming a vendor.
fn source(at: At<'_>, source: &Source, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    let how = source.how.name();
    let Some(id) = source.id.as_deref() else {
        match source.how {
            How::Garden => return,
            How::Shop => if floor_of(at.part).is_some() { report.at(at, "is of a floor and sold by no vendor: only what belongs to no floor is sold everywhere"); },
            _ => report.at(at, format!("its source {how} names nothing")),
        }
        return;
    };
    let zone = |id: &str| have.zones.iter().find(|zone| zone.id == id);
    let (found, what) = match source.how {
        How::Drop => (have.creatures.iter().any(|creature| creature.id == id), "a creature that exists"),
        How::Forage => (zone(id).is_some_and(|zone| zone.ground == Ground::Field), "a field that exists"),
        How::Shop => (have.vendors.iter().any(|vendor| vendor == id), "a vendor that exists"),
        How::Fish => (pack.waters.contains_key(id), "a water of the pack"),
        How::Find => (zone(id).is_some(), "a zone that exists"),
        How::BossPart => (have.creatures.iter().any(|creature| creature.id == id && creature.boss), "a boss that exists"),
        How::Quest => (pack.errands.contains_key(id), "an errand of the pack"),
        How::Chest => (pack.chests.contains_key(id), "a chest of the pack"),
        How::Game => (have.games.iter().any(|game| game.id == id), "a game animal that exists"),
        How::Garden => (false, "a garden source without an id"),
    };
    if !found { report.at(at, format!("its source {how} `{id}` is not {what}")); }
}

fn scale(at: At<'_>, card: &Scale, report: &mut Report) {
    if !(5..=6).contains(&card.rungs.len()) { report.at(at, format!("has {} rungs; a scale has five or six", card.rungs.len())); }
    for (index, rung) in card.rungs.iter().enumerate() {
        if rung.at > 1000 { report.at(at, format!("rung `{}` at {} is outside 0 to 1000", rung.word, rung.at)); }
        if index > 0 && rung.at <= card.rungs[index - 1].at { report.at(at, format!("rung `{}` at {} does not come after `{}` at {}", rung.word, rung.at, card.rungs[index - 1].word, card.rungs[index - 1].at)); }
        if let Some(rank) = &rung.rank && !["I", "II", "III", "IV", "V"].contains(&rank.as_str()) { report.at(at, format!("rank `{rank}` is not I to V")); }
    }
    if card.rungs.iter().any(|rung| rung.rank.is_some()) && card.rungs.iter().any(|rung| rung.rank.is_none()) { report.at(at, "ranks some of its rungs and not others"); }
}

fn condition(at: At<'_>, card: &Condition, pack: &Pack<'_>, report: &mut Report) {
    if let Some(slot) = &card.slot && !listed(&CONDITION_SLOTS, slot) { report.at(at, format!("slot `{slot}` is not on the list")); }
    if !(30..=1440).contains(&card.lasts_minutes) { report.at(at, format!("lasts {} minutes; 30 to 1440", card.lasts_minutes)); }
    modifiers(at, &card.modifiers, pack, report);
    let Some(then) = &card.then else { return; };
    if !pack.conditions.contains_key(then.as_str()) { report.at(at, format!("`then` names `{then}`, which is no condition of the pack")); return; }
    // A chain of what becomes what may be any length, but it has to stop.
    let (mut next, mut steps) = (Some(then.as_str()), 0);
    while let Some(id) = next {
        steps += 1;
        if steps > pack.conditions.len() { report.at(at, "leads through `then` into a circle that never ends"); break; }
        next = pack.conditions.get(id).and_then(|found| found.card.then.as_deref());
    }
}

fn habit(at: At<'_>, card: &Habit, pack: &Pack<'_>, report: &mut Report) {
    if !(1..=1000).contains(&card.gain_per_use) { report.at(at, format!("gains {} a use; a habit runs from 0 to 1000", card.gain_per_use)); }
    if card.tolerance_at == 0 || card.tolerance_at >= card.dependence_at || card.dependence_at > 1000 { report.at(at, "tolerance comes before dependence, and both within 1 to 1000"); }
    if card.dry_days_to_clear == 0 { report.at(at, "clears after no dry days at all"); }
    if !pack.conditions.contains_key(card.without.as_str()) { report.at(at, format!("`without` names `{}`, which is no condition of the pack", card.without)); }
}

fn trait_card(at: At<'_>, card: &Trait, pack: &Pack<'_>, report: &mut Report) {
    let weights = match card.family { Family::Temperament | Family::Lifestyle | Family::Innate => 0..=0, Family::Flaw | Family::Fear => -3..=-1, Family::Gift | Family::Aptitude | Family::Knack | Family::Appetite | Family::Keeping => 1..=3 };
    if !weights.contains(&card.weight) { report.at(at, format!("weight {} is outside {}..{} for a {}", card.weight, weights.start(), weights.end(), card.family.name())); }
    if card.family==Family::Innate&&(card.levels.len()!=1||!card.modifiers.is_empty()||card.opposite.is_some()) {report.at(at,"an innate nature has one name, no stat benefit and no purchased opposite");}
    if card.levels.len() != 5 && card.levels.len() != 1 { report.at(at, format!("names {} levels; five, or one for a trait without levels", card.levels.len())); }
    match (&card.low, card.family) {
        (Some(low), Family::Temperament) => if low.len() != 5 { report.at(at, format!("names {} levels for its low end; five", low.len())); },
        (None, Family::Temperament) => report.at(at, "is a temperament axis and names no low end"),
        (Some(_), _) => report.at(at, "names a low end, which only a temperament axis has"),
        (None, _) => {}
    }
    if let Some(opposite) = &card.opposite {
        match pack.traits.get(opposite.as_str()) {
            None => report.at(at, format!("its opposite `{opposite}` is no trait of the pack")),
            Some(_) if *opposite == card.id => report.at(at, "is its own opposite"),
            Some(other) => if other.card.opposite.as_deref() != Some(card.id.as_str()) { report.at(at, format!("its opposite `{opposite}` does not name it back")); },
        }
    }
    match (card.family, &card.about) {
        (Family::Aptitude, Some(about)) => if !listed(&WEAPON_TYPES, about) && !listed(&SKILLS, about) { report.at(at, format!("is an aptitude for `{about}`, which is not a weapon type or a skill")); },
        (Family::Knack | Family::Fear, Some(about)) => if about.trim().is_empty() { report.at(at, "says nothing in `about`"); },
        (Family::Aptitude | Family::Knack | Family::Fear, None) => report.at(at, format!("is a {} and does not say what it is about", card.family.name())),
        (_, Some(_)) => report.at(at, format!("says what it is about, which a {} does not", card.family.name())),
        (_, None) => {}
    }
    if (card.family == Family::Lifestyle) != card.earned_by.is_some() { report.at(at, "a lifestyle trait, and only one, says how it is earned"); }
    modifiers(at, &card.modifiers, pack, report);
}

fn background(at: At<'_>, card: &Background, pack: &Pack<'_>, report: &mut Report) {
    if card.age_min > card.age_max { report.at(at, "age_min is above age_max"); }
    if card.cost > 6 { report.at(at, format!("costs {}; 0 to 6", card.cost)); }
    if !(2..=4).contains(&card.comfort_foods.len()) { report.at(at, format!("names {} comfort foods; two to four", card.comfort_foods.len())); }
    if !card.first_line.contains("{age}") { report.at(at, "its first line has no {age} in it"); }
    for grant in &card.grants {
        match pack.traits.get(grant.held.as_str()) {
            None => report.at(at, format!("grants `{}`, which is no trait of the pack", grant.held)),
            Some(found) if found.card.weight <= 0 => report.at(at, format!("grants `{}`, which is not a trait that is bought", grant.held)),
            Some(_) => if !(1..=5).contains(&grant.level) { report.at(at, format!("grants `{}` at level {}; 1 to 5", grant.held, grant.level)); },
        }
    }
}

fn pastime(at: At<'_>, card: &Pastime, pack: &Pack<'_>, report: &mut Report) {
    if let Some(needs) = &card.needs && !listed(&FEATURES, needs) && !listed(&PASTIME_NEEDS, needs) { report.at(at, format!("needs `{needs}`, which is not a dwelling feature, water, tavern, vista or partner")); }
    if !(4..=18).contains(&card.eases_per_hour) { report.at(at, format!("eases {} an hour; 4 to 18", card.eases_per_hour)); }
    if let Some(leaves) = &card.leaves && !pack.conditions.contains_key(leaves.as_str()) { report.at(at, format!("leaves `{leaves}`, which is no condition of the pack")); }
    for liking in &card.liked_by {
        if !pack.traits.contains_key(liking.liker.as_str()) { report.at(at, format!("is liked by `{}`, which is no trait of the pack", liking.liker)); }
        if !(1..=1000).contains(&liking.amount) { report.at(at, format!("is liked {} permille more by `{}`; 1 to 1000", liking.amount, liking.liker)); }
    }
}

/// A price no scale bounds still has to be one the world can hold: an item's price is
/// kept in sixteen bits. A dish and a drink are held well under that by their own scales.
fn dear(at: At<'_>, price: u32, report: &mut Report) {
    if price > u32::from(u16::MAX) { report.at(at, format!("price {price} is more than {}, the most the world holds a thing's price to be", u16::MAX)); }
}

fn rarity(at: At<'_>, rarity: &str, report: &mut Report) -> bool {
    let known = listed(&RARITIES, rarity);
    if !known { report.at(at, format!("rarity `{rarity}` is not on the list")); }
    known
}

fn ingredient(at: At<'_>, card: &Ingredient, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    rarity(at, &card.rarity, report);
    if !life_food_group(&card.group) { report.at(at, format!("food group `{}` is not on the list", card.group)); }
    source(at, &card.from, pack, have, report);
    if floor_of(at.part).is_none() && card.from != (Source { how: How::Shop, id: None }) { report.at(at, "belongs to no floor, so it is a staple: it comes from the shop and names no vendor"); }
    if card.price == 0 { report.at(at, "costs nothing"); }
    dear(at, card.price, report);
    if let Some(risk) = &card.raw_risk && !pack.conditions.contains_key(risk.as_str()) { report.at(at, format!("its raw risk `{risk}` is no condition of the pack")); }
}

fn fish(at: At<'_>, card: &Fish, report: &mut Report) {
    rarity(at, &card.rarity, report);
    if card.named != (card.rarity == "epic") { report.at(at, "a named fish is epic, and an epic fish named"); }
    if card.price == 0 { report.at(at, "sells for nothing"); }
    dear(at, card.price, report);
    if !card.named {
        if card.strength.is_some() || card.lore.is_some() { report.at(at, "only a named fish has a strength and a lore"); }
        return;
    }
    // 600 on the first floor rising evenly to 950 on the tenth, and fifty either way.
    let middle = 600 + above(at.part) * 350 / 9;
    match card.strength {
        Some(strength) if (middle - 50..=middle + 50).contains(&strength) => {}
        Some(strength) => report.at(at, format!("strength {strength} is outside {}..{} for a named fish of its floor", middle - 50, middle + 50)),
        None => report.at(at, "is named and has no strength"),
    }
    if card.lore.as_deref().is_none_or(|lore| lore.trim().is_empty()) { report.at(at, "is named and has no lore"); }
}

fn water(at: At<'_>, card: &Water, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    match have.zones.iter().find(|zone| zone.id == card.zone) {
        None => report.at(at, format!("zone `{}` does not exist", card.zone)),
        Some(zone) => if zone.hidden != card.hidden { report.at(at, format!("is {} and its zone `{}` is {}: a hidden water is in a hidden zone and only there", if card.hidden { "hidden" } else { "open" }, card.zone, if zone.hidden { "hidden" } else { "open" })); },
    }
    if !(20..=200).contains(&card.stock_per_day) { report.at(at, format!("stocks {} a day; 20 to 200", card.stock_per_day)); }
    let total: u32 = card.catch.iter().map(|entry| entry.weight).sum();
    if total != 1000 { report.at(at, format!("its catch weights add to {total}, not 1000")); }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut named: Vec<&str> = Vec::new();
    for entry in &card.catch {
        if !seen.insert(&entry.fish) { report.at(at, format!("lists `{}` twice", entry.fish)); }
        if entry.weight == 0 { report.at(at, format!("`{}` has no weight in its table", entry.fish)); }
        if let Some((from, to)) = entry.hours && (from > 23 || to > 23) { report.at(at, format!("`{}` bites from {from} to {to}; hours run 0 to 23", entry.fish)); }
        if let Some(weather) = &entry.weather && !listed(&WEATHER, weather) { report.at(at, format!("weather `{weather}` is not on the list")); }
        if let Some(bait) = &entry.bait && pack.ingredients.get(bait.as_str()).is_none_or(|found| found.card.group != "bait") && !pack.materials.contains_key(bait.as_str()) { report.at(at, format!("bait `{bait}` is neither a bait ingredient nor a material")); }
        let Some(fish) = pack.fish.get(entry.fish.as_str()) else { report.at(at, format!("fish `{}` is no fish of the pack", entry.fish)); continue; };
        if fish.card.named { named.push(&entry.fish); }
        if let Some(range) = catching(&fish.card.rarity, above(at.part)) && !range.contains(&entry.min_proficiency) { report.at(at, format!("`{}` asks proficiency {}; a {} fish of its floor asks {}..{}", entry.fish, entry.min_proficiency, fish.card.rarity, range.start(), range.end())); }
    }
    if named.len() > 1 || named.first().copied() != card.named_fish.as_deref() { report.at(at, format!("its named fish is {:?} and the named fish in its table {named:?}", card.named_fish.as_deref().unwrap_or("none"))); }
}

/// What a dish or drink is made from. What belongs to no floor names only staples.
fn portions(at: At<'_>, portions: &[Portion], pack: &Pack<'_>, report: &mut Report) {
    if portions.is_empty() { report.at(at, "is made of nothing"); }
    for portion in portions {
        if portion.qty == 0 { report.at(at, "asks for none of an ingredient"); }
        match (&portion.id, &portion.group) {
            (Some(id), None) => {
                if !pack.ingredients.contains_key(id.as_str()) && !pack.fish.contains_key(id.as_str()) && !pack.keys.contains_key(id.as_str()) { report.at(at, format!("ingredient `{id}` is no ingredient, fish or key of the pack")); }
                else if floor_of(at.part).is_none() && !pack.staple(id) { report.at(at, format!("belongs to no floor and names `{id}`, which is not a staple")); }
            }
            (None, Some(group)) => if !life_food_group(group) { report.at(at, format!("food group `{group}` is not on the list")); },
            _ => report.at(at, "an ingredient is one thing by id or any of one food group, never both and never neither"),
        }
    }
}

fn dish(at: At<'_>, card: &Dish, pack: &Pack<'_>, report: &mut Report) {
    let above = above(at.part);
    if rarity(at, &card.rarity, report) && let Some(range) = difficulty(&card.rarity, above) && !range.contains(&card.difficulty) { report.at(at, format!("difficulty {} is outside {}..{} for a {} dish of its floor", card.difficulty, range.start(), range.end(), card.rarity)); }
    if !a2_content::FoodGroup::parse(&card.savour).is_some_and(|group| group.is_savour()) { report.at(at, format!("savour `{}` is not on the list", card.savour)); }
    if !(20..=90).contains(&card.minutes) { report.at(at, format!("takes {} minutes; a dish takes 20 to 90", card.minutes)); }
    if !(1..=12).contains(&card.servings) { report.at(at, format!("serves {}; 1 to 12", card.servings)); }
    // From plain fare to a fine dish: what a tavern charges lies between the two.
    if let Some(price) = card.price && !price_range(3, 200, above).contains(&price) { report.at(at, format!("price {price} is outside {:?} for a dish of its floor", price_range(3, 200, above))); }
    portions(at, &card.ingredients, pack, report);
}

fn drink(at: At<'_>, card: &Drink, pack: &Pack<'_>, report: &mut Report) {
    let above = above(at.part);
    if rarity(at, &card.rarity, report) && let Some(range) = difficulty(&card.rarity, above) && !range.contains(&card.difficulty) { report.at(at, format!("difficulty {} is outside {}..{} for a {} drink of its floor", card.difficulty, range.start(), range.end(), card.rarity)); }
    let strength = match card.kind { DrinkKind::Soft | DrinkKind::Stimulant | DrinkKind::Draught => 0..=0, DrinkKind::Ale => 100..=300, DrinkKind::Cider => 300..=320, DrinkKind::Wine => 400..=420, DrinkKind::Mead => 450..=470, DrinkKind::Spirit => 800..=820 };
    if !strength.contains(&card.strength) { report.at(at, format!("strength {} is outside {strength:?} for its kind", card.strength)); }
    match (card.kind == DrinkKind::Draught, card.heals) {
        (true, Some(heals)) => {
            // 150 on the first floor and about half again a floor; a strong draught double.
            // The first floor's is a thing that exists, so there it is exact.
            let mut base = 150u32;
            for _ in 0..above { base = base * 3 / 2; }
            let slack = if above == 0 { 0 } else { base / 10 };
            if ![base, base * 2].iter().any(|want| (want - slack..=want + slack).contains(&heals)) { report.at(at, format!("heals {heals}; a draught of its floor heals about {base}, a strong one {}", base * 2)); }
        }
        (true, None) => report.at(at, "is a draught and heals nothing"),
        (false, Some(_)) => report.at(at, "heals, which only a draught does"),
        (false, None) => {}
    }
    if card.batch_days != 0 && !(2..=14).contains(&card.batch_days) { report.at(at, format!("stands {} days; a batch stands 2 to 14, or is made at once", card.batch_days)); }
    if card.ages && card.batch_days == 0 { report.at(at, "ages, but is made at once"); }
    if card.needs_cask != (card.station == Brewing::Cellar || card.kind == DrinkKind::Spirit) { report.at(at, "what stands in a cellar and every spirit needs a cask, and nothing else does"); }
    if !price_range(3, 150, above).contains(&card.price) { report.at(at, format!("price {} is outside {:?} for a drink of its floor", card.price, price_range(3, 150, above))); }
    portions(at, &card.ingredients, pack, report);
}

fn feast_day(at: At<'_>, card: &FeastDay, pack: &Pack<'_>, report: &mut Report) {
    if card.day_of_year > 364 { report.at(at, format!("falls on day {}; 0 to 364", card.day_of_year)); }
    let part = pack.dishes.get(card.served.as_str()).map(|found| found.part).or(pack.drinks.get(card.served.as_str()).map(|found| found.part));
    if part != Some("shared-larder") { report.at(at, format!("serves `{}`, which is no dish or drink of shared-larder", card.served)); }
}

fn material(at: At<'_>, card: &Material, have: &Inventory, report: &mut Report) {
    if !listed(&STOCKS, &card.stock) { report.at(at, format!("stock `{}` is not on the list", card.stock)); }
    let Some(good) = have.goods.iter().find(|good| good.id == card.id && good.kind == GoodKind::Material && matches!(good.rarity.as_str(), "poor" | "common" | "uncommon")) else { report.at(at, "is not a bulk material that exists"); return; };
    let (common_low, common_high, uncommon_low, uncommon_high) = WORTH[above(at.part) as usize];
    let (low, high) = if good.rarity == "uncommon" { (uncommon_low, uncommon_high) } else { (common_low, common_high) };
    if !(low..=high).contains(&card.worth) { report.at(at, format!("worth {} is outside {low}..{high} for {} {} drop of its floor", card.worth, if good.rarity == "uncommon" { "an" } else { "a" }, good.rarity)); }
}

fn key(at: At<'_>, card: &Key, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    source(at, &card.from, pack, have, report);
    match card.from.how {
        How::Drop => if !(40..=200).contains(&card.chance) { report.at(at, format!("chance {} is outside 40..200 for a key from a creature", card.chance)); },
        How::BossPart | How::Fish | How::Quest | How::Chest => if card.chance != 1000 { report.at(at, format!("chance {}: a key from a {} is certain, 1000", card.chance, card.from.how.name())); },
        How::Find | How::Forage | How::Shop | How::Game | How::Garden => report.at(at, format!("chance {} from a {}, which the scales give no chance for", card.chance, card.from.how.name())),
    }
    let creature = card.from.id.as_deref().and_then(|id| have.creatures.iter().find(|creature| creature.id == id));
    if let Some(harvest) = &card.harvest {
        if !listed(&HARVEST_STATES, &harvest.state) { report.at(at, format!("harvest state `{}` is not on the list", harvest.state)); }
        match creature.and_then(|creature| creature.plan.as_deref()).and_then(|plan| have.plans.iter().find(|known| known.id == plan)) {
            None => report.at(at, "has a harvest condition and comes from nothing with a body"),
            Some(plan) => match plan.parts.iter().find(|(part, _)| *part == harvest.part) {
                None => report.at(at, format!("part `{}` is not on the body plan `{}` of `{}`", harvest.part, plan.id, card.from.id.as_deref().unwrap_or_default())),
                Some((_, severable)) => if harvest.state == "severed" && !severable { report.at(at, format!("part `{}` cannot be severed", harvest.part)); },
            },
        }
    }
    if card.from.how == How::BossPart && let Some(boss) = creature {
        let yields = card.harvest.as_ref().is_some_and(|harvest| harvest.state == "broken" && have.part_drops.iter().any(|drop| drop.boss == boss.id && drop.part == harvest.part && drop.item == card.id));
        if !yields { report.at(at, format!("is not what breaking that part of `{}` yields", boss.id)); }
    }
    let asking = pack.asking(&card.id);
    if asking.is_empty() { report.at(at, "no recipe asks for it"); }
    let wanted: BTreeSet<&str> = card.wanted_for.iter().map(String::as_str).collect();
    if wanted != asking { report.at(at, format!("says it is wanted for {wanted:?}; the recipes that ask for it are {asking:?}")); }
}

fn gear(at: At<'_>, card: &Gear, report: &mut Report) {
    match (&card.weapon, &card.armor) {
        (Some(weapon), None) => {
            if !listed(&WEAPON_TYPES, &weapon.weapon_type) { report.at(at, format!("weapon type `{}` is not on the list", weapon.weapon_type)); }
            // A floor's shop weapons are one above its number, and so is an uncommon made one; a rare is one more, an epic two more.
            let power = above(at.part) + 2 + match card.rarity { Rank::Uncommon => 0, Rank::Rare => 1, Rank::Epic => 2 };
            if weapon.power != power { report.at(at, format!("power {}: {} {} weapon of its floor has {power}", weapon.power, if card.rarity == Rank::Rare { "a" } else { "an" }, card.rarity.name())); }
            if !(-10..=10).contains(&weapon.accuracy) { report.at(at, format!("accuracy {} is outside -10..10", weapon.accuracy)); }
            if weapon.penetration > 1000 { report.at(at, format!("penetration {} is outside 0..1000", weapon.penetration)); }
            if weapon.encumbrance > 12 { report.at(at, format!("encumbrance {} is outside 0..12", weapon.encumbrance)); }
            if weapon.durability == 0 { report.at(at, "has no durability"); }
        }
        (None, Some(armor)) => {
            let protection = [armor.protection.slash, armor.protection.pierce, armor.protection.blunt, armor.protection.fire];
            if protection.iter().any(|value| *value > 12) { report.at(at, "protection runs from 0 to 12"); }
            if !(1..=1000).contains(&armor.coverage) { report.at(at, format!("coverage {} is outside 1..1000", armor.coverage)); }
            if armor.durability == 0 { report.at(at, "has no durability"); }
        }
        _ => report.at(at, "is a weapon or an armor: exactly one of the two is written"),
    }
}

fn tool(at: At<'_>, card: &Tool, pack: &Pack<'_>, report: &mut Report) {
    rarity(at, &card.rarity, report);
    if card.grade_shift > 2 { report.at(at, format!("grade shift {} is outside 0..2", card.grade_shift)); }
    for fish in &card.opens { if !pack.fish.contains_key(fish.as_str()) { report.at(at, format!("opens `{fish}`, which is no fish of the pack")); } }
}

fn furnishing(at: At<'_>, card: &Furnishing, report: &mut Report) {
    if !listed(&FURNISHING_KINDS, &card.kind) { report.at(at, format!("furnishing kind `{}` is not on the list", card.kind)); }
    if !(1..=2).contains(&card.comfort) { report.at(at, format!("comfort {}: a card gives 1 or 2, and nothing gives 3 below grade 5", card.comfort)); }
}

/// What a recipe makes, as far as its scales care.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Made { Part, Furniture, Weapon, Armor }

/// What a recipe's `makes` names and, where the thing has one, its rarity. A rod is
/// made on a weapon's scale.
fn made<'a>(id: &str, pack: &'a Pack<'_>, have: &'a Inventory) -> Option<(Made, Option<&'a str>)> {
    if listed(&PARTS, id) { return Some((Made::Part, None)); }
    if pack.furnishings.contains_key(id) { return Some((Made::Furniture, None)); }
    if let Some(found) = pack.tools.get(id) { return Some((Made::Weapon, Some(&found.card.rarity))); }
    if let Some(found) = pack.gear.get(id) { return Some((if found.card.weapon.is_some() { Made::Weapon } else { Made::Armor }, Some(found.card.rarity.name()))); }
    let good = have.goods.iter().find(|good| good.id == id)?;
    match good.kind { GoodKind::Weapon => Some((Made::Weapon, Some(&good.rarity))), GoodKind::Armor => Some((Made::Armor, Some(&good.rarity))), GoodKind::Material | GoodKind::Key | GoodKind::Other => None }
}

fn recipe(at: At<'_>, card: &Recipe, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    let above = above(at.part);
    match CRAFT_STATIONS.iter().find(|(craft, _)| *craft == card.craft) {
        None => report.at(at, format!("craft `{}`: a recipe is a smith's, a tailor's or a carpenter's; dishes and drinks carry their own making", card.craft)),
        Some((_, stations)) => if !stations.contains(&card.station.as_str()) { report.at(at, format!("station `{}` is not where {} is done", card.station, card.craft)); },
    }
    match card.book.as_deref().map(|name| (name, pack.books.get(name))) {
        // A craft's own trade is what a beginner practises on: a plain part, and nothing a book is needed for.
        None => if !PARTS.contains(&card.makes.as_str()) || !matches!(card.tier.as_str(), "poor" | "common") { report.at(at, "is in no book: only a common recipe for one of the five parts is a craft's own trade"); },
        Some((name, None)) => report.at(at, format!("its book `{name}` is no book of the pack")),
        Some((name, Some(book))) => {
            if !book.card.teaches.contains(&card.id) { report.at(at, format!("its book `{name}` does not teach it")); }
            if book.card.craft.as_deref() != Some(card.craft.as_str()) { report.at(at, format!("is {} in `{name}`, a book of {}", card.craft, book.card.craft.as_deref().unwrap_or("facts"))); }
        }
    }
    if card.fuel.is_empty() { report.at(at, "asks for no fuel"); }
    for (index, fuel) in card.fuel.iter().enumerate() {
        if !listed(&STOCKS, &fuel.stock) { report.at(at, format!("stock `{}` is not on the list", fuel.stock)); }
        if fuel.amount == 0 { report.at(at, format!("asks for no {}", fuel.stock)); }
        if card.fuel[..index].iter().any(|earlier| earlier.stock == fuel.stock) { report.at(at, format!("asks for {} twice", fuel.stock)); }
    }
    for need in &card.parts {
        if !listed(&PARTS, &need.id) { report.at(at, format!("part `{}` is not on the list", need.id)); }
        if need.qty == 0 { report.at(at, format!("asks for no `{}`", need.id)); }
        if need.id == card.makes { report.at(at, "needs what it makes"); }
    }
    for need in &card.keys {
        if !pack.keys.contains_key(need.id.as_str()) { report.at(at, format!("key `{}` is no key of the pack", need.id)); }
        if need.qty != 1 { report.at(at, format!("asks for {} of the key `{}`; one", need.qty, need.id)); }
    }
    if floor_of(at.part).is_none() && !card.keys.is_empty() { report.at(at, "belongs to no floor and asks for a key"); }
    if !rarity_of_tier(at, card, report) { return; }
    // The tier rule: plain things ask for fuel and parts, a rare thing for one key, an epic
    // thing for two with one of them from the floor's lord or its named fish.
    let keys = match card.tier.as_str() { "rare" => 1, "epic" => 2, _ => 0 };
    if card.keys.len() != keys { report.at(at, format!("is {} and asks for {} keys; the tier rule says {keys}", card.tier, card.keys.len())); }
    if card.tier == "epic" && !card.keys.iter().any(|need| pack.keys.get(need.id.as_str()).is_some_and(|key| matches!(key.card.from.how, How::BossPart | How::Fish))) { report.at(at, "is epic and none of its keys is from the boss or the named fish"); }
    if let Some(range) = difficulty(&card.tier, above) && !range.contains(&card.difficulty) { report.at(at, format!("difficulty {} is outside {}..{} for a {} recipe of its floor", card.difficulty, range.start(), range.end(), card.tier)); }
    let Some((what, rarity)) = made(&card.makes, pack, have) else { report.at(at, format!("makes `{}`, which is no gear, tool, furnishing or part of the pack and no weapon or armor that exists", card.makes)); return; };
    if let Some(rarity) = rarity && rarity != card.tier { report.at(at, format!("is {} and `{}` is {rarity}", card.tier, card.makes)); }
    if floor_of(at.part).is_none() && !matches!(what, Made::Part | Made::Furniture) { report.at(at, "belongs to no floor and makes more than a part or a furnishing"); }
    if !(1..=4).contains(&card.makes_qty) || (card.makes_qty > 1 && what != Made::Part) { report.at(at, format!("makes {} at once; one, or up to four of a part", card.makes_qty)); }
    let (minutes, pace) = match (what, card.tier.as_str()) { (Made::Part, _) => (30..=60, "a part"), (_, "rare") => (180..=360, "a rare thing"), (_, "epic") => (360..=600, "an epic thing"), _ => (60..=180, "a plain thing") };
    if !minutes.contains(&card.minutes) { report.at(at, format!("takes {} minutes; {pace} takes {}..{}", card.minutes, minutes.start(), minutes.end())); }
    // Fuel is counted in the least a common drop of the floor is worth; a rare thing
    // asks half again and an epic thing double. Twice the amounts keeps the half whole.
    let (low, high) = match what { Made::Part => (3, 6), Made::Weapon => (10, 16), Made::Armor => (14, 26), Made::Furniture => (8, 20) };
    let scaled = WORTH[above as usize].0 * card.makes_qty * match card.tier.as_str() { "rare" => 3, "epic" => 4, _ => 2 };
    let total: u32 = card.fuel.iter().map(|fuel| fuel.amount).sum();
    if !(low * scaled..=high * scaled).contains(&(total * 2)) { report.at(at, format!("asks for {total} fuel; what it makes asks {}..{}", (low * scaled).div_ceil(2), high * scaled / 2)); }
}

/// A recipe's tier is a rarity; nothing that follows from the tier can be judged otherwise.
fn rarity_of_tier(at: At<'_>, card: &Recipe, report: &mut Report) -> bool {
    let known = listed(&RARITIES, &card.tier);
    if !known { report.at(at, format!("tier `{}` is not a rarity", card.tier)); }
    known
}

fn book(at: At<'_>, card: &Book, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    if let Some(craft) = &card.craft && !listed(&CRAFTS, craft) { report.at(at, format!("craft `{craft}` is not on the list")); }
    match &card.craft {
        None => if !card.teaches.is_empty() || !(5..=10).contains(&card.facts.len()) { report.at(at, "a book of facts holds five to ten facts and teaches nothing"); },
        Some(_) => if card.teaches.is_empty() || !card.facts.is_empty() { report.at(at, "a craft's book teaches and holds no facts"); },
    }
    if card.min_proficiency > 950 { report.at(at, format!("asks proficiency {}; never above 950", card.min_proficiency)); }
    if let Some(price) = card.price { dear(at, price, report); }
    let (mut dishes, mut tiers) = (0, BTreeSet::new());
    for (index, taught) in card.teaches.iter().enumerate() {
        if card.teaches[..index].contains(taught) { report.at(at, format!("teaches `{taught}` twice")); }
        let floor_thing = |part: &str| floor_of(at.part).is_none() && floor_of(part).is_some();
        if let Some(recipe) = pack.recipes.get(taught.as_str()) {
            tiers.insert(recipe.card.tier.as_str());
            if recipe.card.book.as_deref() != Some(card.id.as_str()) { report.at(at, format!("teaches `{taught}`, whose book is `{}`", recipe.card.book.as_deref().unwrap_or("none: it is the craft's own trade"))); }
            if floor_thing(recipe.part) { report.at(at, format!("belongs to no floor and teaches `{taught}`, a recipe of {}", recipe.part)); }
        } else if let Some(dish) = pack.dishes.get(taught.as_str()) {
            if card.craft.as_deref() != Some("cooking") { dishes += 1; }
            if floor_thing(dish.part) { report.at(at, format!("belongs to no floor and teaches `{taught}`, a dish of {}", dish.part)); }
        } else if let Some(drink) = pack.drinks.get(taught.as_str()) {
            if card.craft.as_deref() != Some("mixing") { report.at(at, format!("teaches the drink `{taught}` and is not a book of mixing")); }
            if floor_thing(drink.part) { report.at(at, format!("belongs to no floor and teaches `{taught}`, a drink of {}", drink.part)); }
        } else { report.at(at, format!("teaches `{taught}`, which is no recipe, dish or drink of the pack")); }
    }
    if dishes > 0 { report.at(at, format!("is a book of {} and teaches {dishes} dishes; a dish is taught by a book of cooking", card.craft.as_deref().unwrap_or("facts"))); }
    source(at, &card.source, pack, have, report);
    let how = card.source.how;
    match how {
        How::Shop => {
            if card.copies.is_some() || card.price.is_none_or(|price| price == 0) { report.at(at, "a shop's book has a price and any number of copies"); }
        }
        How::Chest => {
            if !card.copies.is_some_and(|copies| (1..=3).contains(&copies)) || card.price.is_some() { report.at(at, "a chest's book has one to three copies and no price"); }
            if let Some(chest) = card.source.id.as_deref().and_then(|id| pack.chests.get(id)) && chest.card.loot.book.as_deref() != Some(card.id.as_str()) { report.at(at, format!("its chest `{}` does not hold it", chest.card.id)); }
        }
        How::Quest => {
            if card.copies.is_some() || card.price.is_some() { report.at(at, "an errand's book has no copies and no price"); }
            if let Some(errand) = card.source.id.as_deref().and_then(|id| pack.errands.get(id)) && errand.card.reward.book.as_deref() != Some(card.id.as_str()) { report.at(at, format!("its errand `{}` does not reward it", errand.card.id)); }
        }
        How::Find => {
            if card.copies != Some(1) || card.price.is_some() { report.at(at, "a boss's book is one copy and has no price"); }
            if let Some(zone) = card.source.id.as_deref().and_then(|id| have.zones.iter().find(|zone| zone.id == id)) && zone.ground != Ground::BossRoom { report.at(at, format!("is found in `{}`, which is not a boss's room", zone.id)); }
        }
        How::Drop | How::Forage | How::Fish | How::BossPart | How::Game | How::Garden => report.at(at, format!("comes by {}; a book is sold, found in a chest, given for an errand or found in the boss's room", how.name())),
    }
    if tiers.contains("epic") && how != How::Find { report.at(at, "teaches an epic recipe; those are in the boss's book"); }
    if tiers.contains("rare") && !matches!(how, How::Chest | How::Quest) { report.at(at, "teaches a rare recipe; those are in a chest's or an errand's book"); }
}

/// `held` says the tree keeps the chest by hand, wherever it now stands.
fn chest(at: At<'_>, card: &Chest, pack: &Pack<'_>, have: &Inventory, held: bool, report: &mut Report) {
    match have.zones.iter().find(|zone| zone.id == card.zone) {
        None => report.differs(held, at, format!("zone `{}` does not exist", card.zone)),
        Some(zone) => if !zone.hidden && !matches!(zone.ground, Ground::Labyrinth | Ground::Field) { report.differs(held, at, format!("zone `{}` is not a labyrinth, field or hidden place", card.zone)); },
    }
    let deepest = 800 + 30 * above(at.part);
    if card.searching_min > deepest { report.at(at, format!("asks searching {}; 0 to {deepest} on its floor", card.searching_min)); }
    if let Some(book) = &card.loot.book && pack.books.get(book.as_str()).is_none_or(|found| found.card.source != (Source { how: How::Chest, id: Some(card.id.clone()) })) { report.at(at, format!("holds the book `{book}`, which does not say it comes from this chest")); }
    if let Some(key) = &card.loot.key && !pack.keys.contains_key(key.as_str()) { report.at(at, format!("holds `{key}`, which is no key of the pack")); }
    if let Some(gear) = &card.loot.gear && !pack.gear.contains_key(gear.as_str()) { report.at(at, format!("holds `{gear}`, which is no gear of the pack")); }
    let mut items = BTreeSet::new();
    for item in &card.loot.items {
        if item.qty == 0 || item.qty > u32::from(u16::MAX) { report.at(at, format!("item `{}` has quantity {}; chest item rewards require 1..={}", item.id, item.qty, u16::MAX)); }
        if !items.insert(item.id.as_str()) { report.at(at, format!("repeats item reward `{}`", item.id)); }
        if !pack.materials.contains_key(item.id.as_str()) { report.at(at, format!("item `{}` is not a material", item.id)); }
    }
}

fn floor_life(at: At<'_>, card: &FloorLife, pack: &Pack<'_>, report: &mut Report) {
    for (index, weather) in card.weather.iter().enumerate() {
        if !listed(&WEATHER, &weather.kind) { report.at(at, format!("weather `{}` is not on the list", weather.kind)); }
        if card.weather[..index].iter().any(|earlier| earlier.kind == weather.kind) { report.at(at, format!("has {} weather twice", weather.kind)); }
    }
    let total: u32 = card.weather.iter().map(|weather| weather.weight).sum();
    if total != 1000 { report.at(at, format!("its weather weights add to {total}, not 1000")); }
    if let Some(scarce) = &card.scarce && !listed(&STOCKS, scarce) { report.at(at, format!("stock `{scarce}` is not on the list")); }
    let fed: BTreeSet<&str> = pack.materials.values().filter(|found| found.part == at.part).map(|found| found.card.stock.as_str()).collect();
    if fed.len() < 4 && card.scarce.as_deref().is_none_or(|scarce| fed.contains(scarce)) { report.at(at, format!("its materials feed {} of the five stocks and `scarce` names none of the others", fed.len())); }
    if !(2..=3).contains(&card.tempering_keys.len()) { report.at(at, format!("names {} tempering keys; two or three", card.tempering_keys.len())); }
    for key in &card.tempering_keys { if pack.keys.get(key.as_str()).is_none_or(|found| found.part != at.part) { report.at(at, format!("tempering key `{key}` is no key of this floor")); } }
}

/// Whether a zone is somewhere people live.
fn settled(have: &Inventory, zone: &str) -> bool { have.zones.iter().any(|known| known.id == zone && matches!(known.ground, Ground::Town | Ground::Village)) }

fn town(at: At<'_>, card: &Town, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    if !settled(have, &card.zone) { report.at(at, "is no town or village that exists"); }
    if pack.dishes.get(card.house_dish.as_str()).is_none_or(|found| found.part != at.part || found.card.price.is_none()) { report.at(at, format!("house dish `{}` is no dish of this floor with a tavern's price", card.house_dish)); }
    if pack.drinks.get(card.house_drink.as_str()).is_none_or(|found| found.part != at.part) { report.at(at, format!("house drink `{}` is no drink of this floor", card.house_drink)); }
    for (other, found) in &pack.towns {
        if *other >= card.zone.as_str() { continue; }
        if found.card.house_dish == card.house_dish { report.at(at, format!("shares its house dish `{}` with {other}", card.house_dish)); }
        if found.card.house_drink == card.house_drink { report.at(at, format!("shares its house drink `{}` with {other}", card.house_drink)); }
    }
    if card.bathhouse_fee == Some(0) || card.kitchen_fee == 0 { report.at(at, "a fee is more than nothing"); }
    if let Some(day) = card.market_day && day > 6 { report.at(at, format!("market day {day} is outside 0..6")); }
    for lacked in &card.grocer_lacks { if !pack.staple(lacked) { report.at(at, format!("its grocer lacks `{lacked}`, which is not a staple")); } }
}

fn dwelling(at: At<'_>, card: &Dwelling, have: &Inventory, report: &mut Report) {
    let above = above(at.part);
    if !settled(have, &card.zone) { report.at(at, format!("zone `{}` is no town or village that exists", card.zone)); }
    for (index, feature) in card.features.iter().enumerate() {
        if !listed(&FEATURES, feature) { report.at(at, format!("feature `{feature}` is not on the list")); }
        if card.features[..index].contains(feature) { report.at(at, format!("has the feature `{feature}` twice")); }
    }
    if !(1..=6).contains(&card.beds) { report.at(at, format!("beds {} is outside 1..6", card.beds)); }
    if !(1..=5).contains(&card.comfort) { report.at(at, format!("comfort {} is outside 1..5", card.comfort)); }
    if !(2..=8).contains(&card.furnish_slots) { report.at(at, format!("furnish_slots {} is outside 2..8", card.furnish_slots)); }
    match (card.rung, card.rent_weekly, card.price) {
        (Tenure::Deed, None, Some(price)) => if !price_range(40_000, 120_000, above).contains(&price) { report.at(at, format!("price {price} is outside {:?} for a deed of its floor", price_range(40_000, 120_000, above))); },
        (Tenure::Deed, _, _) => report.at(at, "a deed has a price and no rent"),
        (Tenure::LetRoom | Tenure::Lease, Some(rent), None) => {
            let (range, what) = if card.rung == Tenure::LetRoom { (let_room_rents(above), "a let room") } else { (price_range(900, 2400, above), "a lease") };
            // A floor's one nearly free room is under the scale on purpose; `counts` holds a floor to one of them.
            let nearly_free = card.rung == Tenure::LetRoom && rent < *range.start();
            if !range.contains(&rent) && !nearly_free { report.at(at, format!("rent {rent} is outside {range:?} for {what} of its floor")); }
        }
        (Tenure::LetRoom | Tenure::Lease, _, _) => report.at(at, "a rented place has a rent and no price"),
    }
}

fn vista(at: At<'_>, card: &Vista, have: &Inventory, report: &mut Report) {
    if !have.zones.iter().any(|zone| zone.id == card.zone) { report.at(at, format!("zone `{}` does not exist", card.zone)); }
    if card.best_at.trim().is_empty() { report.at(at, "does not say when it is at its best"); }
}

fn errand(at: At<'_>, card: &Errand, pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    if !settled(have, &card.giver) { report.at(at, format!("giver `{}` is no town or village that exists", card.giver)); }
    for need in &card.needs {
        let id = need.id.as_str();
        if !pack.ingredients.contains_key(id) && !pack.fish.contains_key(id) && !pack.materials.contains_key(id) && !pack.keys.contains_key(id) { report.at(at, format!("needs `{id}`, which is no ingredient, fish, material or key of the pack")); }
        if need.qty == 0 { report.at(at, format!("needs none of `{id}`")); }
    }
    let reward = &card.reward;
    if reward.book.is_none() && reward.ingredient.is_none() && reward.key.is_none() { report.at(at, "rewards only col; an errand gives a book, a staple found nowhere else, or a key"); }
    if let Some(book) = &reward.book && pack.books.get(book.as_str()).is_none_or(|found| found.card.source != (Source { how: How::Quest, id: Some(card.id.clone()) })) { report.at(at, format!("rewards the book `{book}`, which does not say it comes from this errand")); }
    if let Some(key) = &reward.key && !pack.keys.contains_key(key.as_str()) { report.at(at, format!("rewards `{key}`, which is no key of the pack")); }
    if let Some(ingredient) = &reward.ingredient {
        match pack.ingredients.get(ingredient.as_str()) {
            None => report.at(at, format!("rewards `{ingredient}`, which is no ingredient of the pack")),
            // A staple is found nowhere else on the floor only if none of its grocers has it.
            Some(_) if pack.staple(ingredient) => if pack.towns.values().any(|town| town.part == at.part && !town.card.grocer_lacks.contains(ingredient)) { report.at(at, format!("rewards `{ingredient}`, which a grocer of the floor sells")); },
            // What is no staple no grocer has; it is the errand's own if it says the errand is where it comes from.
            Some(found) => if found.card.from != (Source { how: How::Quest, id: Some(card.id.clone()) }) { report.at(at, format!("rewards the ingredient `{ingredient}`, which does not say it comes from this errand")); },
        }
    }
}

/// What a trait held at a level costs, or gives back if its weight is below nothing.
fn cost(weight: i32, level: u32) -> i32 { LEVEL_COSTS[level as usize - 1] * weight }

fn cast_member(at: At<'_>, card: &CastMember, pack: &Pack<'_>, report: &mut Report) {
    if (card.tier == CastTier::Core) != listed(&CORE_CAST, &card.id) { report.at(at, "the core of the cast is the fourteen the request names, and nobody else"); }
    let budget = if listed(&LEADS, &card.id) { 40 } else { 30 };
    if card.budget != budget { report.at(at, format!("budget {}: this sheet is built from {budget} points", card.budget)); }
    if card.handle.trim().is_empty() || card.comfort_food.trim().is_empty() || card.real_name.as_deref().is_some_and(|name| name.trim().is_empty()) { report.at(at, "a handle, a comfort food and a real name, where one is given, are words"); }
    if !listed(&WEAPON_TYPES, &card.weapon) { report.at(at, format!("weapon type `{}` is not on the list", card.weapon)); }
    // One sentence: it ends once, at its end.
    let letters: Vec<char> = card.starts.chars().collect();
    let again = letters.windows(3).any(|window| matches!(window[0], '.' | '!' | '?') && window[1].is_whitespace() && window[2].is_uppercase());
    if !card.starts.ends_with('.') || again { report.at(at, "`starts` is one sentence"); }
    for (index, friend) in card.friends.iter().enumerate() {
        if card.friends[..index].contains(friend) { report.at(at, format!("lists the friend `{friend}` twice")); }
        match pack.cast.get(friend.as_str()) {
            _ if *friend == card.id => report.at(at, "is their own friend"),
            None => report.at(at, format!("friend `{friend}` is no cast member of the pack")),
            Some(other) => if !other.card.friends.contains(&card.id) { report.at(at, format!("friend `{friend}` does not list them back")); },
        }
    }
    for (index, field) in card.guessed.iter().enumerate() {
        if !listed(&GUESSABLE, field) { report.at(at, format!("`guessed` names `{field}`, which is no field of a sheet")); }
        if card.guessed[..index].contains(field) { report.at(at, format!("`guessed` names `{field}` twice")); }
    }
    for (index, leaning) in card.temperament.iter().enumerate() {
        if pack.traits.get(leaning.axis.as_str()).is_none_or(|found| found.card.family != Family::Temperament) { report.at(at, format!("`{}` is no temperament axis of the pack", leaning.axis)); }
        if !(1..=5).contains(&leaning.level) { report.at(at, format!("leans {} on `{}`; 1 to 5", leaning.level, leaning.axis)); }
        if card.temperament[..index].iter().any(|earlier| earlier.axis == leaning.axis) { report.at(at, format!("leans on `{}` twice", leaning.axis)); }
    }
    let Some(background) = pack.backgrounds.get(card.background.as_str()) else { report.at(at, format!("background `{}` is no background of the pack", card.background)); return; };
    let background = background.card;
    if !(background.age_min..=background.age_max).contains(&card.age) { report.at(at, format!("age {} is outside {}..{} for a {}", card.age, background.age_min, background.age_max, background.id)); }
    // The sheet lists every trait held, the background's grants among them, each at its
    // final level. Temperament and lifestyle weigh nothing and so cost nothing.
    let mut held: BTreeMap<&str, (u32, &Trait)> = BTreeMap::new();
    let mut whole = true;
    for holding in &card.traits {
        let Some(found) = pack.traits.get(holding.held.as_str()) else { report.at(at, format!("trait `{}` is no trait of the pack", holding.held)); whole = false; continue; };
        if found.card.family == Family::Temperament { report.at(at, format!("holds the temperament axis `{}` as a trait", holding.held)); whole = false; }
        if !(1..=5).contains(&holding.level) { report.at(at, format!("holds `{}` at level {}; 1 to 5", holding.held, holding.level)); whole = false; continue; }
        if held.insert(&holding.held, (holding.level, found.card)).is_some() { report.at(at, format!("holds `{}` twice", holding.held)); whole = false; }
    }
    for (id, (_, held_trait)) in &held {
        if let Some(opposite) = &held_trait.opposite && held.contains_key(opposite.as_str()) && *id < opposite.as_str() { report.at(at, format!("holds `{id}` and its opposite `{opposite}`")); }
    }
    for grant in &background.grants {
        if held.get(grant.held.as_str()).is_none_or(|(level, _)| *level < grant.level) { report.at(at, format!("its background grants `{}` at level {}, and the sheet holds it lower or not at all", grant.held, grant.level)); whole = false; }
    }
    // A sheet that does not hold together has no sum worth reporting.
    if !whole || background.grants.iter().any(|grant| !(1..=5).contains(&grant.level)) { return; }
    let (mut spent, mut refund) = (i32::try_from(background.cost).unwrap_or(i32::MAX), 0);
    for (id, (level, held_trait)) in &held {
        if held_trait.weight < 0 { refund -= cost(held_trait.weight, *level); continue; }
        // A grant is free at the level granted; raising it pays the difference.
        let granted = background.grants.iter().find(|grant| grant.held == *id).map_or(0, |grant| cost(held_trait.weight, grant.level));
        spent += cost(held_trait.weight, *level) - granted;
    }
    let (budget, cap) = (i32::try_from(card.budget).unwrap_or(i32::MAX), i32::try_from(card.budget / 3).unwrap_or(i32::MAX));
    if refund > cap { report.at(at, format!("flaws and fears give back {refund}, over the cap of {cap}: a third of the budget")); }
    if spent - refund != budget { report.at(at, format!("the sheet comes to {} of a budget of {budget}", spent - refund)); }
}

/// The ids a part's cards carry: well formed, written once, and not those of things that
/// exist. A thing the tree keeps by hand in a file of this pack's (`kept_items`, by id) is
/// the card itself, superseded.
fn ids(parts: &[Part], have: &Inventory, kept_items: &BTreeSet<String>, report: &mut Report) {
    let mut defined: HashMap<(Kind, String), &str> = HashMap::new();
    let mut names: HashMap<(Kind, String), String> = HashMap::new();
    let mut strange: HashSet<&str> = HashSet::new();
    for part in parts {
        let floor = floor_of(&part.part);
        let asked: &[Kind] = match (part.part.as_str(), floor) {
            ("shared-rules", _) => &[Kind::Scale, Kind::Condition, Kind::Habit, Kind::Trait, Kind::Background, Kind::Pastime],
            ("shared-larder", _) => &[Kind::Ingredient, Kind::Dish, Kind::Drink, Kind::Furnishing, Kind::Recipe, Kind::Book, Kind::FeastDay],
            ("shared-cast", _) => &[Kind::CastMember],
            // A floor is asked for furniture in its own materials, and a recipe can only make a furnishing that has a card.
            (_, Some(_)) => &[Kind::FloorLife, Kind::Material, Kind::Key, Kind::Ingredient, Kind::Fish, Kind::Water, Kind::Dish, Kind::Drink, Kind::Town, Kind::Gear, Kind::Tool, Kind::Furnishing, Kind::Recipe, Kind::Book, Kind::Chest, Kind::Dwelling, Kind::Vista, Kind::Errand],
            _ => { if strange.insert(&part.part) { report.part(&part.part, "a part is `shared-rules`, `shared-larder`, `shared-cast`, or `floor-01` to `floor-10`"); } &Kind::ALL }
        };
        for card in &part.cards {
            let (kind, id) = (card.kind(), card.id());
            let at = At { part: &part.part, kind, id: &id };
            if !kebab(&id) { report.at(at, "ids are lowercase words joined by hyphens"); }
            if let Some(first) = defined.insert((kind, id.clone()), &part.part) { report.at(at, format!("also defined in {first}")); }
            if let Some(name) = card.label() && let Some(other) = names.insert((kind, name.to_lowercase()), id.clone()) && other != id { report.at(at, format!("shares the name \"{name}\" with {other}")); }
            // A material card is about a drop that exists, and a key may be one of the
            // world's keys or rare materials under its own id. A town is its zone; a floor's life has no id.
            let reuses = match kind { Kind::Material | Kind::Town | Kind::FloorLife => true, Kind::Key => have.goods.iter().any(|good| good.id == id && matches!(good.kind, GoodKind::Material | GoodKind::Key)), _ => false };
            if !reuses && let Some(what) = have.exists(&id) { report.differs(what == "item" && kept_items.contains(&id), at, format!("is the id of {} {what} that exists; refer to it, do not define it again", if what == "item" { "an" } else { "a" })); }
            match (card.floor(), floor) {
                (Some(Some(said)), Some(floor)) => if said != floor { report.at(at, format!("is of floor {said} but written in {}", part.part)); },
                (Some(None), Some(_)) => report.at(at, format!("says it belongs to no floor but is written in {}", part.part)),
                (Some(Some(said)), None) => report.at(at, format!("is of floor {said} but written in {}, which belongs to none", part.part)),
                (Some(None) | None, _) => {}
            }
        }
        for kind in Kind::ALL {
            let count = part.cards.iter().filter(|card| card.kind() == kind).count();
            if count > 0 && !asked.contains(&kind) { report.part(&part.part, format!("holds {count} {} cards, a kind the request does not ask of this part", kind.name())); }
        }
    }
}

/// The economy closes: nothing is made that cannot be learned, nothing is asked for that
/// cannot be had, and nothing is had that nothing wants.
fn closes(parts: &[Part], pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    let in_dish: BTreeSet<&str> = pack.dishes.values().flat_map(|found| &found.card.ingredients).filter_map(|portion| portion.id.as_deref()).collect();
    let in_drink: BTreeSet<&str> = pack.drinks.values().flat_map(|found| &found.card.ingredients).filter_map(|portion| portion.id.as_deref()).collect();
    let baits: BTreeSet<&str> = pack.waters.values().flat_map(|found| &found.card.catch).filter_map(|entry| entry.bait.as_deref()).collect();
    let caught: BTreeSet<&str> = pack.waters.values().flat_map(|found| &found.card.catch).map(|entry| entry.fish.as_str()).collect();
    for (id, found) in &pack.ingredients {
        let at = At { part: found.part, kind: Kind::Ingredient, id };
        if found.card.group == "bait" { if !baits.contains(id) { report.at(at, "is a bait no water asks for"); } }
        else if !in_dish.contains(id) { report.at(at, if in_drink.contains(id) { "is in no dish, only in drinks" } else { "is in no dish or drink" }); }
    }
    for (id, found) in &pack.fish {
        let at = At { part: found.part, kind: Kind::Fish, id };
        if !caught.contains(id) { report.at(at, "is in no water"); }
        if found.card.rarity != "poor" && !in_dish.contains(id) { report.at(at, "no dish names it"); }
    }
    let makers = |id: &str| pack.recipes.values().filter(|found| found.card.makes == id).count();
    for (kind, made) in pack.gear.iter().map(|(id, found)| (Kind::Gear, (*id, found.part))).chain(pack.tools.iter().map(|(id, found)| (Kind::Tool, (*id, found.part)))).chain(pack.furnishings.iter().map(|(id, found)| (Kind::Furnishing, (*id, found.part)))) {
        let (id, part) = made;
        if makers(id) != 1 { report.at(At { part, kind, id }, format!("{} recipes make it; exactly one does", makers(id))); }
    }
    for (id, found) in &pack.recipes {
        let books = pack.teaching(id);
        if found.card.book.is_none() { if !books.is_empty() { report.at(At { part: found.part, kind: Kind::Recipe, id }, format!("is a craft's own trade and {} books teach it; none does", books.len())); } }
        else if books.len() != 1 { report.at(At { part: found.part, kind: Kind::Recipe, id }, format!("is taught by {} books; exactly one teaches a recipe", books.len())); }
    }
    for (kind, taught) in pack.dishes.iter().map(|(id, found)| (Kind::Dish, (*id, found.part))).chain(pack.drinks.iter().map(|(id, found)| (Kind::Drink, (*id, found.part)))) {
        let (id, part) = taught;
        let books = pack.teaching(id);
        if books.len() > 1 { report.at(At { part, kind, id }, format!("is taught by {books:?}; one book teaches a thing")); }
    }
    for (id, found) in &pack.books {
        if found.card.source.how == How::Chest && !pack.chests.values().any(|chest| chest.card.loot.book.as_deref() == Some(id)) { report.at(At { part: found.part, kind: Kind::Book, id }, "is a chest's book and in no chest"); }
    }
    let names: BTreeSet<&str> = parts.iter().map(|part| part.part.as_str()).collect();
    for name in names.iter().copied() {
        if name == "shared-larder" {
            for made in PARTS {
                let recipes = pack.recipes.values().filter(|found| found.part == name && found.card.makes == made).count();
                let asked = if matches!(made, "haft" | "fittings") { 2 } else { 1 };
                if recipes < asked { report.part(name, format!("{recipes} recipes make the part `{made}`; at least {asked}")); }
            }
        }
        if floor_of(name).is_none() { continue; }
        // Crafts need each other, on every floor.
        let needs = |craft: &str, wanted: &[&str]| pack.recipes.values().any(|found| found.part == name && found.card.craft == craft && found.card.parts.iter().any(|need| wanted.contains(&need.id.as_str())));
        if !needs("smithing", &["haft", "grip"]) { report.part(name, "no smith's recipe of the floor needs a haft or a grip"); }
        if !needs("tailoring", &["fittings"]) { report.part(name, "no tailor's recipe of the floor needs fittings"); }
        if !pack.drinks.values().any(|found| found.part == name && found.card.needs_cask) { report.part(name, "no drink of the floor needs a cask"); }
        let keys_in_chests: BTreeSet<&str> = pack.chests.values().filter(|found| found.part == name).filter_map(|found| found.card.loot.key.as_deref()).collect();
        if keys_in_chests.len() < 2 { report.part(name, format!("{} keys are in its chests; at least two", keys_in_chests.len())); }
    }
    // What the world has that a floor part must answer with a card.
    if !names.iter().any(|name| floor_of(name).is_some()) { return; }
    for good in have.goods.iter().filter(|good| good.kind == GoodKind::Material) {
        let bulk = matches!(good.rarity.as_str(), "poor" | "common" | "uncommon");
        // Bulk is what creatures leave. What the tree holds as a material for want of a
        // better word (a salve, a token an errand asks for) is nobody's fuel and needs no card.
        if bulk && good.dropped && !pack.materials.contains_key(good.id.as_str()) { report.missing(Kind::Material, &good.id, format!("is {} {} material that exists and has no card", if good.rarity == "uncommon" { "an" } else { "a" }, good.rarity)); }
        if !bulk && !pack.keys.contains_key(good.id.as_str()) { report.missing(Kind::Key, &good.id, format!("is {} {} material that exists and is not a key", if good.rarity == "epic" { "an" } else { "a" }, good.rarity)); }
    }
    for good in have.goods.iter().filter(|good| good.kind == GoodKind::Key) {
        if !pack.keys.contains_key(good.id.as_str()) { report.missing(Kind::Key, &good.id, "is a key that exists and has no card"); }
    }
    for drop in &have.part_drops { if !pack.keys.contains_key(drop.item.as_str()) { report.missing(Kind::Key, &drop.item, format!("is what breaking `{}` of `{}` yields and is not a key", drop.part, drop.boss)); } }
    for zone in &have.zones { if matches!(zone.ground, Ground::Town | Ground::Village) && !pack.towns.contains_key(zone.id.as_str()) { report.missing(Kind::Town, &zone.id, "is a town or village that exists and has no card"); } }
}

/// How many of each kind a part holds, against what the request asks of it. A number
/// the request gives is held as given; where it only says a kind must include something
/// (a sweet dish, a bath, a key from the named fish) one is the least.
fn counts(parts: &[Part], pack: &Pack<'_>, have: &Inventory, report: &mut Report) {
    let names: BTreeSet<&str> = parts.iter().map(|part| part.part.as_str()).collect();
    for name in names {
        let cards = || parts.iter().filter(|part| part.part == name).flat_map(|part| &part.cards);
        let of = |kind: Kind| cards().filter(|card| card.kind() == kind).count();
        let mut want = |count: usize, asked: Asked, what: &str| if !asked.met(count) { report.part(name, format!("{count} {what} where the request asks {asked}")); };
        match name {
            "shared-rules" => {
                want(of(Kind::Scale), Asked::Exactly(13), "scale cards");
                want(of(Kind::Condition), Asked::Between(24, 32), "condition cards");
                want(of(Kind::Habit), Asked::Exactly(3), "habit cards");
                want(of(Kind::Trait), Asked::Between(70, 90), "trait cards");
                want(of(Kind::Background), Asked::Between(14, 18), "background cards");
                want(of(Kind::Pastime), Asked::Between(12, 16), "pastime cards");
                let family = |families: &[Family]| cards().filter(|card| matches!(card, Card::Trait(card) if families.contains(&card.family))).count();
                want(family(&[Family::Temperament]), Asked::Exactly(7), "temperament axes");
                want(family(&[Family::Gift]), Asked::Between(16, 20), "gifts");
                want(family(&[Family::Flaw]), Asked::Between(14, 18), "flaws");
                want(family(&[Family::Fear]), Asked::Between(5, 7), "fears");
                want(family(&[Family::Knack]), Asked::Exactly(8), "knacks");
                want(family(&[Family::Appetite, Family::Keeping]), Asked::Exactly(4), "appetite and keeping traits");
                want(family(&[Family::Lifestyle]), Asked::Between(14, 18), "lifestyle traits");
                for about in WEAPON_TYPES.iter().chain(&SKILLS) {
                    let aptitudes = cards().filter(|card| matches!(card, Card::Trait(card) if card.family == Family::Aptitude && card.about.as_deref() == Some(*about))).count();
                    want(aptitudes, Asked::Exactly(1), &format!("aptitudes for `{about}`"));
                }
            }
            "shared-larder" => {
                want(of(Kind::Ingredient), Asked::Between(14, 20), "ingredient cards");
                want(of(Kind::Dish), Asked::Between(10, 14), "dish cards");
                want(cards().filter(|card| matches!(card, Card::Dish(card) if card.home_food.is_some())).count(), Asked::Between(4, 5), "attempts at the food of home");
                want(of(Kind::Drink), Asked::Between(10, 14), "drink cards");
                want(of(Kind::Furnishing), Asked::Between(16, 22), "furnishing cards");
                want(of(Kind::Recipe), Asked::Between(30, 40), "recipe cards");
                want(of(Kind::Book), Asked::Exactly(6), "book cards");
                want(of(Kind::FeastDay), Asked::Between(4, 6), "feast-day cards");
                let furnishings = |kind: &str| cards().filter(|card| matches!(card, Card::Furnishing(card) if card.kind == kind)).count();
                for kind in FURNISHING_KINDS { want(furnishings(kind), Asked::AtLeast(1), &format!("furnishings of kind `{kind}`")); }
                // Most kinds come plain and fine, and most furnishings give the least comfort.
                want(FURNISHING_KINDS.iter().filter(|kind| furnishings(kind) >= 2).count(), Asked::AtLeast(FURNISHING_KINDS.len() / 2 + 1), "furnishing kinds in more than one version");
                want(cards().filter(|card| matches!(card, Card::Furnishing(card) if card.comfort == 1)).count(), Asked::AtLeast(of(Kind::Furnishing) / 2 + 1), "furnishings of comfort 1");
                for craft in CRAFTS.iter().map(|craft| Some(*craft)).chain([None]) {
                    let books = cards().filter(|card| matches!(card, Card::Book(card) if card.craft.as_deref() == craft)).count();
                    want(books, Asked::Exactly(1), &craft.map_or("books of facts".to_owned(), |craft| format!("primers of {craft}")));
                }
            }
            "shared-cast" => {
                want(of(Kind::CastMember), Asked::Between(22, 28), "cast-member cards");
                for core in CORE_CAST { want(usize::from(pack.cast.contains_key(core)), Asked::Exactly(1), &format!("sheets for `{core}`")); }
            }
            _ if floor_of(name).is_some() => {
                want(of(Kind::FloorLife), Asked::Exactly(1), "floor-life cards");
                want(of(Kind::Key), Asked::Between(7, 9), "key cards");
                want(cards().filter(|card| matches!(card, Card::Key(card) if card.harvest.is_some())).count(), Asked::AtLeast(4), "keys with a harvest condition");
                want(cards().filter(|card| matches!(card, Card::Key(card) if card.from.how == How::Fish)).count(), Asked::AtLeast(1), "keys from the named fish");
                let hidden = |zone: Option<&str>| have.zones.iter().any(|known| Some(known.id.as_str()) == zone && known.hidden);
                // Found lying in the hidden place, or in a chest that stands there.
                let found = |from: &Source| match from.how { How::Find => hidden(from.id.as_deref()), How::Chest => from.id.as_deref().and_then(|id| pack.chests.get(id)).is_some_and(|chest| hidden(Some(&chest.card.zone))), _ => false };
                want(cards().filter(|card| matches!(card, Card::Key(card) if found(&card.from))).count(), Asked::AtLeast(1), "keys found in the hidden place");
                want(of(Kind::Ingredient), Asked::Between(9, 13), "ingredient cards");
                want(cards().filter(|card| matches!(card, Card::Ingredient(card) if card.group == "bait")).count(), Asked::Exactly(2), "baits");
                want(cards().filter(|card| matches!(card, Card::Ingredient(card) if card.from.how == How::Forage)).count(), Asked::Between(5, 6), "foraged ingredients");
                let families: BTreeSet<&str> = cards().filter_map(|card| match card { Card::Ingredient(card) if card.from.how == How::Drop => have.creatures.iter().find(|creature| Some(creature.id.as_str()) == card.from.id.as_deref()).and_then(|creature| creature.plan.as_deref()), _ => None }).collect();
                want(families.len(), Asked::Between(3, 4), "creature families giving ingredients");
                want(of(Kind::Fish), Asked::Between(11, 14), "fish cards");
                let fish = |rarity: &str| cards().filter(|card| matches!(card, Card::Fish(card) if card.rarity == rarity)).count();
                want(fish("poor"), Asked::Exactly(2), "poor fish");
                want(fish("common"), Asked::Between(4, 5), "common fish");
                want(fish("uncommon"), Asked::Between(3, 4), "uncommon fish");
                want(fish("rare"), Asked::Exactly(2), "rare fish");
                want(fish("epic"), Asked::Between(1, 2), "named fish");
                want(of(Kind::Water), Asked::Between(3, 4), "water cards");
                want(cards().filter(|card| matches!(card, Card::Water(card) if card.hidden)).count(), Asked::Exactly(1), "hidden waters");
                want(of(Kind::Dish), Asked::Between(11, 14), "dish cards");
                let grand = |portion: &Portion| portion.id.as_deref().is_some_and(|id| pack.fish.get(id).is_some_and(|fish| fish.card.named) || pack.ingredients.get(id).is_some_and(|ingredient| ingredient.card.from.how == How::Drop && have.creatures.iter().any(|creature| creature.boss && Some(creature.id.as_str()) == ingredient.card.from.id.as_deref())));
                want(cards().filter(|card| matches!(card, Card::Dish(card) if card.servings == 12 && card.ingredients.iter().any(grand))).count(), Asked::Exactly(1), "feast dishes for twelve of a named fish or a boss's meat");
                want(cards().filter(|card| matches!(card, Card::Dish(card) if card.home_food.is_some())).count(), Asked::Exactly(1), "attempts at the food of home");
                want(cards().filter(|card| matches!(card, Card::Dish(card) if card.savour == "sweet")).count(), Asked::AtLeast(1), "sweet dishes");
                want(of(Kind::Drink), Asked::Between(5, 8), "drink cards");
                want(cards().filter(|card| matches!(card, Card::Drink(card) if card.kind == DrinkKind::Draught)).count(), Asked::AtLeast(2), "draughts");
                want(cards().filter(|card| matches!(card, Card::Drink(card) if card.kind == DrinkKind::Soft)).count(), Asked::AtLeast(1), "drinks for those who do not drink");
                want(of(Kind::Gear), Asked::Between(7, 10), "gear cards");
                want(cards().filter(|card| matches!(card, Card::Gear(card) if card.rarity == Rank::Rare)).count(), Asked::Between(5, 7), "rare gear");
                want(cards().filter(|card| matches!(card, Card::Gear(card) if card.rarity == Rank::Epic)).count(), Asked::Between(1, 2), "epic gear");
                let recipes = || pack.recipes.values().filter(|found| found.part == name);
                let crafts: BTreeSet<&str> = recipes().filter(|found| pack.gear.contains_key(found.card.makes.as_str())).map(|found| found.card.craft.as_str()).collect();
                want(crafts.len(), Asked::AtLeast(3), "crafts making its gear");
                let shapes: BTreeSet<(Option<&str>, Option<ArmorSlot>)> = cards().filter_map(|card| match card { Card::Gear(card) => Some((card.weapon.as_ref().map(|weapon| weapon.weapon_type.as_str()), card.armor.as_ref().map(|armor| armor.slot))), _ => None }).collect();
                want(shapes.len(), Asked::AtLeast(4), "weapon types and armor slots among its gear");
                want(of(Kind::Tool), Asked::Between(2, 3), "tool cards");
                want(recipes().filter(|found| pack.tools.contains_key(found.card.makes.as_str()) && !found.card.keys.is_empty()).count(), Asked::AtLeast(1), "rods that ask for a key");
                want(of(Kind::Recipe), Asked::Between(24, 32), "recipe cards");
                want(recipes().filter(|found| have.goods.iter().any(|good| good.id == found.card.makes && matches!(good.kind, GoodKind::Weapon | GoodKind::Armor))).count(), Asked::AtLeast(10), "recipes that make gear that exists");
                want(recipes().filter(|found| pack.furnishings.contains_key(found.card.makes.as_str())).count(), Asked::Between(2, 3), "recipes for furniture");
                want(of(Kind::Book), Asked::Between(8, 10), "book cards");
                let books = |how: How, craft: bool| cards().filter(|card| matches!(card, Card::Book(card) if card.source.how == how && card.craft.is_some() == craft)).count();
                want(books(How::Shop, true), Asked::Between(2, 3), "shop books of a craft");
                want(books(How::Quest, true), Asked::Exactly(1), "errand books");
                want(books(How::Chest, true), Asked::Between(3, 4), "chest books");
                want(books(How::Find, true), Asked::Exactly(1), "boss books");
                want(cards().filter(|card| matches!(card, Card::Book(card) if card.craft.is_none())).count(), Asked::Exactly(1), "books of facts");
                want(of(Kind::Chest), Asked::Between(6, 8), "chest cards");
                want(of(Kind::Dwelling), Asked::Between(9, 12), "dwelling cards");
                let rung = |rung: Tenure| cards().filter(|card| matches!(card, Card::Dwelling(card) if card.rung == rung)).count();
                want(rung(Tenure::LetRoom), Asked::Between(6, 8), "let rooms");
                let cheapest = *let_room_rents(above(name)).start();
                want(cards().filter(|card| matches!(card, Card::Dwelling(card) if card.rung == Tenure::LetRoom && card.rent_weekly.is_some_and(|rent| rent < cheapest))).count(), Asked::Exactly(1), "let rooms nearly free, under the scale of rents");
                want(rung(Tenure::Lease), Asked::Between(2, 3), "leases");
                want(rung(Tenure::Deed), Asked::AtMost(1), "deeds");
                for features in [&["bath"][..], &["forge"], &["kitchen", "cellar"], &["shopfront"]] {
                    want(cards().filter(|card| matches!(card, Card::Dwelling(card) if features.iter().all(|feature| card.features.iter().any(|has| has == feature)))).count(), Asked::AtLeast(1), &format!("dwellings with a {}", features.join(" and a ")));
                }
                want(of(Kind::Vista), Asked::Between(1, 2), "vista cards");
                want(of(Kind::Errand), Asked::Between(2, 3), "errand cards");
            }
            _ => {}
        }
    }
}

/// No text of the pack is a near-copy of another: every piece of prose against every other.
fn near_copies(parts: &[Part], report: &mut Report) {
    let ids: Vec<(&str, Kind, String)> = parts.iter().flat_map(|part| part.cards.iter().map(|card| (part.part.as_str(), card.kind(), card.id()))).collect();
    let mut prose: Vec<(usize, String, &str)> = Vec::new();
    for (index, card) in parts.iter().flat_map(|part| &part.cards).enumerate() {
        prose.extend(card.prose().into_iter().filter(|(_, text)| text.chars().count() > SHORTEST_PROSE).map(|(field, text)| (index, field, text)));
    }
    let texts = crate::near::prepare(&prose.iter().map(|(_, _, text)| *text).collect::<Vec<_>>());
    for later in 0..texts.len() {
        for earlier in 0..later {
            let Some(alike) = crate::near::likeness(&texts[earlier], &texts[later], NEAR_COPY) else { continue; };
            let ((part, kind, id), (_, other_kind, other)) = (&ids[prose[later].0], &ids[prose[earlier].0]);
            report.at(At { part, kind: *kind, id }, format!("its {} is a near-copy of the {} of {} {other} ({}.{:03} alike)", prose[later].1, prose[earlier].1, other_kind.name(), alike / 1000, alike % 1000));
        }
    }
}

/// Everything wrong with a life pack. An empty list of problems means the pack is whole,
/// stays on its scales and lists, closes on itself and repeats nothing.
///
/// `kept` is what the tree keeps by hand in files a life pack writes, by pack, category
/// and name. The import leaves those files as they are, so where a card of one of those
/// things is held to the tree, a difference is the card superseded, not a mistake in it.
pub fn check(parts: &[Part], have: &Inventory, kept: &[(String, String, String)]) -> Checked {
    let mut report = Report::default();
    let pack = Pack::of(parts);
    let held = |category: &str| -> BTreeSet<String> { kept.iter().filter(|(facet, kind, _)| facet == "world" && kind == category).map(|(_, _, name)| crate::cards::hyphenated(name)).collect() };
    let (kept_items, kept_chests) = (held("item"), held("chest"));
    ids(parts, have, &kept_items, &mut report);
    for part in parts {
        for card in &part.cards {
            let id = card.id();
            let at = At { part: &part.part, kind: card.kind(), id: &id };
            match card {
                Card::Scale(card) => scale(at, card, &mut report),
                Card::Condition(card) => condition(at, card, &pack, &mut report),
                Card::Habit(card) => habit(at, card, &pack, &mut report),
                Card::Trait(card) => trait_card(at, card, &pack, &mut report),
                Card::Background(card) => background(at, card, &pack, &mut report),
                Card::Pastime(card) => pastime(at, card, &pack, &mut report),
                Card::Ingredient(card) => ingredient(at, card, &pack, have, &mut report),
                Card::Fish(card) => fish(at, card, &mut report),
                Card::Water(card) => water(at, card, &pack, have, &mut report),
                Card::Dish(card) => dish(at, card, &pack, &mut report),
                Card::Drink(card) => drink(at, card, &pack, &mut report),
                Card::FeastDay(card) => feast_day(at, card, &pack, &mut report),
                Card::Material(card) => material(at, card, have, &mut report),
                Card::Key(card) => key(at, card, &pack, have, &mut report),
                Card::Gear(card) => gear(at, card, &mut report),
                Card::Tool(card) => tool(at, card, &pack, &mut report),
                Card::Furnishing(card) => furnishing(at, card, &mut report),
                Card::Recipe(card) => recipe(at, card, &pack, have, &mut report),
                Card::Book(card) => book(at, card, &pack, have, &mut report),
                Card::Chest(card) => chest(at, card, &pack, have, kept_chests.contains(&card.id), &mut report),
                Card::FloorLife(card) => floor_life(at, card, &pack, &mut report),
                Card::Town(card) => town(at, card, &pack, have, &mut report),
                Card::Dwelling(card) => dwelling(at, card, have, &mut report),
                Card::Vista(card) => vista(at, card, have, &mut report),
                Card::Errand(card) => errand(at, card, &pack, have, &mut report),
                Card::CastMember(card) => cast_member(at, card, &pack, &mut report),
            }
        }
    }
    closes(parts, &pack, have, &mut report);
    counts(parts, &pack, have, &mut report);
    near_copies(parts, &mut report);
    let (mut problems, mut allowed) = (Vec::new(), Vec::new());
    for problem in report.problems {
        match ALLOWANCES.iter().find(|allowance| allowance.problem == problem) { Some(allowance) => allowed.push(format!("{problem} ({})", allowance.why)), None => problems.push(problem) }
    }
    Checked { problems, allowed, superseded: report.superseded }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{Catch, Loot, Need};

    /// What the shipped packs hold apart from what an import of this pack wrote into
    /// them: the pack is checked against that, as `check-cards` checks it.
    fn inventory() -> &'static Inventory {
        static HAVE: std::sync::OnceLock<Inventory> = std::sync::OnceLock::new();
        HAVE.get_or_init(|| {
            let tree = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
            crate::cards::tests::inventory().clone().without(&crate::import::brought(&tree, crate::import_life::owns).unwrap())
        })
    }

    const SHIPPED: [&str; 5] = [
        include_str!("../../../content/cards/pack-02/floor-01.json"), include_str!("../../../content/cards/pack-02/shared-cast.json"), include_str!("../../../content/cards/pack-02/shared-larder.json"),
        include_str!("../../../content/cards/pack-02/shared-rules-1.json"), include_str!("../../../content/cards/pack-02/shared-rules-2.json"),
    ];

    /// The rules, the larder, the cast and the first floor, with one edit made to the text
    /// of the part that has `find`. They are held against the first floor alone, which is
    /// what `inventory` builds.
    fn edited(find: &str, replace: &str) -> Result<Vec<Part>, String> {
        assert_eq!(SHIPPED.iter().filter(|text| text.contains(find)).count(), 1, "exactly one part has `{find}`");
        SHIPPED.iter().map(|text| serde_json::from_str(&text.replacen(find, replace, 1)).map_err(|error| error.to_string())).collect()
    }

    /// The floors above the first, which arrived later and lie in a directory of their own.
    const UPPER: [&str; 9] = [
        include_str!("../../../content/cards/pack-03/corrected/floor-02.json"), include_str!("../../../content/cards/pack-03/corrected/floor-03.json"), include_str!("../../../content/cards/pack-03/corrected/floor-04.json"),
        include_str!("../../../content/cards/pack-03/corrected/floor-05.json"), include_str!("../../../content/cards/pack-03/corrected/floor-06.json"), include_str!("../../../content/cards/pack-03/corrected/floor-07.json"),
        include_str!("../../../content/cards/pack-03/corrected/floor-08.json"), include_str!("../../../content/cards/pack-03/corrected/floor-09.json"), include_str!("../../../content/cards/pack-03/corrected/floor-10.json"),
    ];

    /// The whole life of the shipped tree: every part of both directories.
    fn shipped() -> Vec<Part> { SHIPPED.iter().chain(&UPPER).map(|text| serde_json::from_str(text).unwrap_or_else(|error| panic!("the shipped pack parses: {error}"))).collect() }

    /// What the shipped tree holds with every floor built, apart from what an import of
    /// this pack wrote into it, and what it keeps by hand in files this pack writes: a floor
    /// the manifest leaves out is checked against all the same.
    fn every_floor() -> (Inventory, Vec<(String, String, String)>) {
        let dir = crate::import::tests::tree("life-check-every-floor");
        let whole = crate::import::Reading::whole(&dir).unwrap();
        let (world, battle) = (a2_cardinal::compile(whole.path()).unwrap(), a2_cardinal::battle::compile_battle_unlocked(whole.path()).unwrap().0);
        let found = (Inventory::of(&world, &battle).without(&crate::import::brought(whole.path(), crate::import_life::owns).unwrap()), crate::import::taken_over(whole.path(), crate::import_life::owns).unwrap());
        drop(whole);
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
        found
    }

    #[test]
    fn the_shipped_pack_is_whole_but_for_what_is_allowed_by_name() {
        let (have, kept) = every_floor();
        let parts=shipped();let checked = check(&parts, &have, &kept);
        assert_eq!(checked.problems, Vec::<String>::new());
        // Differences are superseded only for the actual item or chest declarations kept by hand.
        let held:std::collections::BTreeSet<_>=kept.iter().filter(|(facet,category,_)|facet=="world"&&matches!(category.as_str(),"item"|"chest")).map(|(_,_,name)|crate::cards::hyphenated(name)).collect();
        let prefixes:Vec<_>=parts.iter().flat_map(|part|part.cards.iter().filter(|card|held.contains(&card.id())).map(|card|format!("{} / {} {}:",part.part,card.kind().name(),card.id()))).collect();
        assert!(!checked.superseded.is_empty());
        for difference in &checked.superseded {assert!(prefixes.iter().any(|prefix|difference.starts_with(prefix)),"no manual declaration supports {difference}");}
        // Every allowance is still needed: one that matches nothing has outlived its reason.
        for allowance in ALLOWANCES { assert!(checked.allowed.iter().any(|allowed| allowed.starts_with(allowance.problem)), "nothing needs the allowance for `{}`", allowance.problem); }
        assert_eq!(checked.allowed.len(), ALLOWANCES.len());
    }

    #[test]
    fn harvested_sources_use_compiled_fields_games_and_crop_output_rules() {
        let at = At { part: "floor-91", kind: Kind::Ingredient, id: "harvest" };
        let mut have = Inventory::default();
        have.zones.push(crate::cards::Zone { id: "pack-field".to_owned(), name: "Pack Field".to_owned(), ground: crate::cards::Ground::Field, hidden: false });
        have.games.push(crate::cards::GameAnimal { id: "pack-game".to_owned(), name: "Pack Game".to_owned() });
        let pack = Pack::of(&[]);
        let mut report = Report::default();
        for source_card in [
            Source { how: How::Forage, id: Some("pack-field".to_owned()) },
            Source { how: How::Game, id: Some("pack-game".to_owned()) },
            Source { how: How::Garden, id: None },
        ] {
            source(at, &source_card, &pack, &have, &mut report);
        }
        assert!(report.problems.is_empty(), "{:#?}", report.problems);

        let mut report = Report::default();
        source(at, &Source { how: How::Forage, id: Some("missing-field".to_owned()) }, &pack, &have, &mut report);
        source(at, &Source { how: How::Game, id: Some("missing-game".to_owned()) }, &pack, &have, &mut report);
        source(at, &Source { how: How::Garden, id: Some("named-garden".to_owned()) }, &pack, &have, &mut report);
        assert_eq!(report.problems.len(), 3);
        assert!(report.problems.iter().any(|problem| problem.contains("forage `missing-field` is not a field that exists")));
        assert!(report.problems.iter().any(|problem| problem.contains("game `missing-game` is not a game animal that exists")));
        assert!(report.problems.iter().any(|problem| problem.contains("garden `named-garden` is not a garden source without an id")));
    }

    #[test]
    fn field_chests_can_hold_counted_material_rewards() {
        let at = At { part: "floor-01", kind: Kind::Chest, id: "west-field-cache" };
        let card = Chest { id: at.id.to_owned(), floor: 1, zone: "west-field".to_owned(), describe: "A box in the field.".to_owned(), searching_min: 0,
            loot: Loot { book: None, key: None, gear: None, items: vec![Need { id: "boar-hide".to_owned(), qty: 2 }], col: 0 } };
        let have = Inventory { zones: vec![crate::cards::Zone { id: card.zone.clone(), name: "West Field".to_owned(), ground: crate::cards::Ground::Field, hidden: false }], ..Inventory::default() };
        let material = Material { id: "boar-hide".to_owned(), floor: 1, stock: "hide".to_owned(), worth: 1 };
        let mut pack = Pack::default();
        pack.materials.insert(material.id.as_str(), Found { part: at.part, card: &material });
        let mut report = Report::default();
        chest(at, &card, &pack, &have, false, &mut report);
        assert!(report.problems.is_empty(), "{:#?}", report.problems);
    }

    #[test]
    fn water_cards_can_use_a_material_as_bait() {
        let at = At { part: "floor-99", kind: Kind::Water, id: "the-spout-pool" };
        let material = Material { id: "roof-pheasant-feather".to_owned(), floor: 99, stock: "fibre".to_owned(), worth: 453 };
        let fish = Fish { id: "spout-rudd".to_owned(), name: "Spout Rudd".to_owned(), floor: 99, rarity: "common".to_owned(), describe: "A rudd.".to_owned(), price: 1, named: false, strength: None, lore: None };
        let mut pack = Pack::default();
        pack.materials.insert(material.id.as_str(), Found { part: at.part, card: &material });
        pack.fish.insert(fish.id.as_str(), Found { part: at.part, card: &fish });
        let card = Water { id: at.id.to_owned(), name: "The Spout Pool".to_owned(), floor: 99, zone: "the-spout-court".to_owned(), hidden: false,
            describe: "A roof pool.".to_owned(), stock_per_day: 100, named_fish: None,
            catch: vec![Catch { fish: fish.id.clone(), weight: 1000, min_proficiency: 0, hours: None, weather: None, bait: Some(material.id.clone()) }] };
        let have = Inventory { zones: vec![crate::cards::Zone { id: card.zone.clone(), name: "The Spout Court".to_owned(), ground: crate::cards::Ground::Field, hidden: false }], ..Inventory::default() };
        let mut report = Report::default();
        water(at, &card, &pack, &have, &mut report);
        assert!(report.problems.is_empty(), "{:#?}", report.problems);
    }

    #[test]
    fn every_kind_of_mistake_is_named_where_it_is() {
        for (find, replace, expected) in [
            // Stats off the closed list, and arguments off theirs.
            ("\"modifiers\": [{\"stat\": \"fatigue-rate\", \"kind\": \"scale\", \"amount\": -15", "\"modifiers\": [{\"stat\": \"luck\", \"kind\": \"scale\", \"amount\": -15", "shared-rules / condition well-fed: there is no person stat `luck`"),
            ("\"stat\": \"speed:carpentry\", \"kind\": \"scale\", \"amount\": -20", "\"stat\": \"speed:brewing\", \"kind\": \"scale\", \"amount\": -20", "shared-rules / condition jittery: stat `speed:brewing`: `brewing` is not a skill"),
            ("\"stat\":\"enjoys:fishing\"", "\"stat\":\"enjoys:golf\"", "shared-rules / trait angler: stat `enjoys:golf`: `golf` is not a pastime of the pack or a food group"),
            ("\"stat\":\"habit-gain:dice\"", "\"stat\":\"habit-gain:tea\"", "shared-rules / trait dice-regular: stat `habit-gain:tea`: `tea` is not a habit of the pack"),
            ("\"stat\":\"family-gain:katana\"", "\"stat\":\"family-gain:beak\"", "shared-rules / trait aptitude-katana: stat `family-gain:beak`: `beak` is not a weapon type"),
            ("\"stat\": \"stress-gain:unfed\", \"kind\": \"scale\", \"amount\": 10", "\"stat\": \"stress-gain:boredom\", \"kind\": \"scale\", \"amount\": 10", "shared-rules / condition peckish: stat `stress-gain:boredom`: `boredom` is not a stress cause"),
            // The other closed lists.
            ("\"id\": \"well-fed\", \"name\": \"Well fed\", \"slot\": \"meal\"", "\"id\": \"well-fed\", \"name\": \"Well fed\", \"slot\": \"snack\"", "shared-rules / condition well-fed: slot `snack` is not on the list"),
            ("\"id\": \"flour\", \"name\": \"Flour\", \"floor\": null, \"rarity\": \"common\"", "\"id\": \"flour\", \"name\": \"Flour\", \"floor\": null, \"rarity\": \"legendary\"", "shared-larder / ingredient flour: rarity `legendary` is not on the list"),
            ("\"id\": \"boar-hide\", \"floor\": 1, \"stock\": \"hide\"", "\"id\": \"boar-hide\", \"floor\": 1, \"stock\": \"leather\"", "floor-01 / material boar-hide: stock `leather` is not on the list"),
            ("\"features\": [\"bath\", \"larder\"]", "\"features\": [\"bath\", \"sauna\"]", "floor-01 / dwelling the-dairy-loft: feature `sauna` is not on the list"),
            ("\"harvest\": {\"part\": \"right-digger\", \"state\": \"severed\"}", "\"harvest\": {\"part\": \"right-digger\", \"state\": \"plucked\"}", "floor-01 / key burrowers-claw: harvest state `plucked` is not on the list"),
            // References that lead nowhere.
            ("\"graded\": true, \"modifiers\": [{\"stat\": \"fatigue-rate\", \"kind\": \"scale\", \"amount\": -15, \"per_level\": true}, {\"stat\": \"hp-recovery\", \"kind\": \"scale\", \"amount\": 15, \"per_level\": true}], \"in_a_fight\": null, \"then\": \"peckish\"", "\"graded\": true, \"modifiers\": [], \"in_a_fight\": null, \"then\": \"famished\"", "shared-rules / condition well-fed: `then` names `famished`, which is no condition of the pack"),
            ("\"harvest\": {\"part\": \"right-digger\", \"state\": \"severed\"}", "\"harvest\": {\"part\": \"left-wing\", \"state\": \"severed\"}", "floor-01 / key burrowers-claw: part `left-wing` is not on the body plan `burrower` of `warren-burrower`"),
            ("\"id\": \"the-mere\", \"name\": \"The Mere\", \"floor\": 1, \"zone\": \"west-field\"", "\"id\": \"the-mere\", \"name\": \"The Mere\", \"floor\": 1, \"zone\": \"west-fields\"", "floor-01 / water the-mere: zone `west-fields` does not exist"),
            ("\"source\": {\"how\": \"shop\", \"id\": \"tolbana-smith\"}", "\"source\": {\"how\": \"shop\", \"id\": \"tolbana-cutler\"}", "floor-01 / book the-apprentices-hammer: its source shop `tolbana-cutler` is not a vendor that exists"),
            ("\"id\": \"mud-minnow\", \"name\": \"Mud Minnow\"", "\"id\": \"frenzy-boar\", \"name\": \"Mud Minnow\"", "floor-01 / fish frenzy-boar: is the id of a creature that exists; refer to it, do not define it again"),
            // Numbers off their scales.
            ("{\"at\": 200, \"rank\": \"II\", \"word\": \"Journeyman\"}", "{\"at\": 900, \"rank\": \"II\", \"word\": \"Journeyman\"}", "shared-rules / scale skill-proficiency: rung `Adept` at 400 does not come after `Journeyman` at 900"),
            ("\"stat\": \"endurance\", \"kind\": \"flat\", \"amount\": 1, \"per_level\": true", "\"stat\": \"endurance\", \"kind\": \"flat\", \"amount\": 3, \"per_level\": true", "shared-rules / condition red-meat-savour: `endurance` is a fight stat and takes flat 1 or 2, not flat 3"),
            ("{\"fish\": \"silver-sardine\", \"weight\": 300, \"min_proficiency\": 0, \"hours\": null, \"weather\": null, \"bait\": null}, {\"fish\": \"pond-carp\", \"weight\": 200", "{\"fish\": \"silver-sardine\", \"weight\": 310, \"min_proficiency\": 0, \"hours\": null, \"weather\": null, \"bait\": null}, {\"fish\": \"pond-carp\", \"weight\": 200", "floor-01 / water the-mere: its catch weights add to 1010, not 1000"),
            ("{\"kind\": \"clear\", \"weight\": 380}", "{\"kind\": \"clear\", \"weight\": 400}", "floor-01 / floor-life floor-01: its weather weights add to 1020, not 1000"),
            ("\"id\": \"boar-hide\", \"floor\": 1, \"stock\": \"hide\", \"worth\": 1", "\"id\": \"boar-hide\", \"floor\": 1, \"stock\": \"hide\", \"worth\": 3", "floor-01 / material boar-hide: worth 3 is outside 1..2 for a common drop of its floor"),
            ("\"type\": \"rapier\", \"power\": 3", "\"type\": \"rapier\", \"power\": 5", "floor-01 / gear amber-set-rapier: power 5: a rare weapon of its floor has 3"),
            ("\"fuel\": [{\"stock\": \"wood\", \"amount\": 4}]", "\"fuel\": [{\"stock\": \"wood\", \"amount\": 40}]", "shared-larder / recipe make-ash-haft: asks for 40 fuel; what it makes asks 3..6"),
            ("\"tier\": \"common\", \"makes\": \"tolbana-iron-sword\"", "\"tier\": \"uncommon\", \"makes\": \"tolbana-iron-sword\"", "floor-01 / recipe make-tolbana-iron-sword: is uncommon and `tolbana-iron-sword` is common"),
            ("\"rent_weekly\": 420", "\"rent_weekly\": 4200", "floor-01 / dwelling the-dairy-loft: rent 4200 is outside 150..=450 for a let room of its floor"),
            ("\"rent_weekly\": 160", "\"rent_weekly\": 16", "floor-01: 4 let rooms nearly free, under the scale of rents where the request asks 1"),
            ("\"price\": 140, \"named\": false", "\"price\": 70000, \"named\": false", "price 70000 is more than 65535, the most the world holds a thing's price to be"),
            ("\"id\": \"hollow-root-cache\", \"floor\": 1, \"zone\": \"hidden-hollow\"", "\"id\": \"hollow-root-cache\", \"floor\": 1, \"zone\": \"tolbana\"", "floor-01 / chest hollow-root-cache: zone `tolbana` is not a labyrinth, field or hidden place"),
            ("\"house_dish\": \"sardines-on-toast\"", "\"house_dish\": \"black-bread\"", "floor-01 / town town-of-beginnings: house dish `black-bread` is no dish of this floor with a tavern's price"),
            ("\"named\": true, \"strength\": 620", "\"named\": true, \"strength\": 900", "strength 900 is outside 550..650 for a named fish of its floor"),
            ("\"reward\": {\"book\": null, \"ingredient\": \"cream\"", "\"reward\": {\"book\": null, \"ingredient\": \"flour\"", "rewards `flour`, which a grocer of the floor sells"),
            ("\"reward\": {\"book\": null, \"ingredient\": \"cream\"", "\"reward\": {\"book\": null, \"ingredient\": \"boar-loin\"", "rewards the ingredient `boar-loin`, which does not say it comes from this errand"),
            ("\"id\": \"kibaou\", \"tier\": \"core\", \"handle\": \"Kibaou\", \"real_name\": null, \"age\": 24", "\"id\": \"kibaou\", \"tier\": \"core\", \"handle\": \"Kibaou\", \"real_name\": null, \"age\": 64", "shared-cast / cast-member kibaou: age 64 is outside 13..45 for a hardcore-gamer"),
            // The tier rule, and the economy closing.
            ("\"keys\": [{\"id\": \"lord-s-tail-spine\", \"qty\": 1}, {\"id\": \"hollow-amber\", \"qty\": 1}]", "\"keys\": [{\"id\": \"hollow-amber\", \"qty\": 1}]", "floor-01 / recipe make-the-lords-edge: is epic and asks for 1 keys; the tier rule says 2"),
            ("\"keys\": [{\"id\": \"lord-s-tail-spine\", \"qty\": 1}, {\"id\": \"hollow-amber\", \"qty\": 1}]", "\"keys\": [{\"id\": \"alpha-fang\", \"qty\": 1}, {\"id\": \"hollow-amber\", \"qty\": 1}]", "floor-01 / recipe make-the-lords-edge: is epic and none of its keys is from the boss or the named fish"),
            ("\"keys\": [{\"id\": \"queens-sting\", \"qty\": 1}]", "\"keys\": [{\"id\": \"alpha-fang\", \"qty\": 1}]", "floor-01 / key queens-sting: no recipe asks for it"),
            ("\"teaches\": [\"make-fittings-by-the-set\", ", "\"teaches\": [", "shared-larder / recipe make-fittings-by-the-set: is taught by 0 books; exactly one teaches a recipe"),
            // A craft's own trade is in no book, and is nothing but a plain part.
            ("\"teaches\": [\"make-fittings-by-the-set\", ", "\"teaches\": [\"make-plain-fittings\", \"make-fittings-by-the-set\", ", "shared-larder / recipe make-plain-fittings: is a craft's own trade and 1 books teach it; none does"),
            ("\"makes\": \"pot\", \"makes_qty\": 1, \"difficulty\": 60, \"minutes\": 50, \"fuel\": [{\"stock\": \"metal\", \"amount\": 5}], \"parts\": [], \"keys\": [], \"book\": \"hoops-and-hinges\"", "\"makes\": \"pot\", \"makes_qty\": 1, \"difficulty\": 60, \"minutes\": 50, \"fuel\": [{\"stock\": \"metal\", \"amount\": 5}], \"parts\": [], \"keys\": [], \"book\": null", "shared-larder / recipe make-pot: is a craft's own trade and 1 books teach it; none does"),
            ("\"id\": \"make-tallow-lamp\", \"craft\": \"smithing\", \"station\": \"forge\", \"tier\": \"common\", \"makes\": \"tallow-lamp\", \"makes_qty\": 1, \"difficulty\": 30, \"minutes\": 60, \"fuel\": [{\"stock\": \"metal\", \"amount\": 8}], \"parts\": [], \"keys\": [], \"book\": \"hoops-and-hinges\"", "\"id\": \"make-tallow-lamp\", \"craft\": \"smithing\", \"station\": \"forge\", \"tier\": \"common\", \"makes\": \"tallow-lamp\", \"makes_qty\": 1, \"difficulty\": 30, \"minutes\": 60, \"fuel\": [{\"stock\": \"metal\", \"amount\": 8}], \"parts\": [], \"keys\": [], \"book\": null", "shared-larder / recipe make-tallow-lamp: is in no book: only a common recipe for one of the five parts is a craft's own trade"),
            ("\"loot\": {\"book\": \"the-hollow-notebook\", \"key\": null", "\"loot\": {\"book\": null, \"key\": null", "floor-01 / book the-hollow-notebook: is a chest's book and in no chest"),
            ("\"difficulty\": 30, \"minutes\": 90, \"servings\": 4, \"ingredients\": [{\"id\": \"flour\", \"group\": null, \"qty\": 2}, {\"id\": \"yeast\"", "\"difficulty\": 30, \"minutes\": 90, \"servings\": 4, \"ingredients\": [{\"id\": \"flour\", \"group\": null, \"qty\": 2}, {\"id\": \"boar-loin\"", "shared-larder / dish black-bread: belongs to no floor and names `boar-loin`, which is not a staple"),
            // Cast sheets.
            ("{\"trait\": \"aptitude-sword\", \"level\": 5}, {\"trait\": \"knack-parry\", \"level\": 1}", "{\"trait\": \"aptitude-sword\", \"level\": 5}, {\"trait\": \"knack-parry\", \"level\": 2}", "shared-cast / cast-member kirito: the sheet comes to 42 of a budget of 40"),
            ("{\"trait\": \"weak-nerve\", \"level\": 2}, {\"trait\": \"restless-sleeper\", \"level\": 1}, {\"trait\": \"aptitude-spear\"", "{\"trait\": \"weak-nerve\", \"level\": 3}, {\"trait\": \"restless-sleeper\", \"level\": 1}, {\"trait\": \"aptitude-spear\"", "shared-cast / cast-member sachi: flaws and fears give back 19, over the cap of 10: a third of the budget"),
            ("{\"trait\": \"field-sense\", \"level\": 3}, {\"trait\": \"tongue-tied\", \"level\": 2}, {\"trait\": \"slight-build\", \"level\": 1}", "{\"trait\": \"persuasive\", \"level\": 3}, {\"trait\": \"tongue-tied\", \"level\": 2}, {\"trait\": \"slight-build\", \"level\": 1}", "shared-cast / cast-member kirito: holds `persuasive` and its opposite `tongue-tied`"),
            ("\"comfort_food\": \"curry rice made hot enough to sting\", \"friends\": [\"klein\"]", "\"comfort_food\": \"curry rice made hot enough to sting\", \"friends\": []", "shared-cast / cast-member klein: friend `kirito` does not list them back"),
            ("\"id\": \"kirito\", \"tier\": \"core\", \"handle\": \"Kirito\", \"real_name\": \"Kazuto Kirigaya\", \"age\": 14, \"background\": \"kendo-club-member\", \"budget\": 40", "\"id\": \"kirito\", \"tier\": \"core\", \"handle\": \"Kirito\", \"real_name\": \"Kazuto Kirigaya\", \"age\": 14, \"background\": \"kendo-club-member\", \"budget\": 30", "shared-cast / cast-member kirito: budget 30: this sheet is built from 40 points"),
            // Text written twice with the nouns changed.
            ("\"describe\": \"Four posts, a frame and six boards. It keeps a sleeper off the floor and tells them about every knot in the wood.\"", "\"describe\": \"A dense dark slab with a crust that has to be sawn. Every inn sells it by the quarter, and most people in the castle slept on little else in their first week.\"", "shared-larder / furnishing plank-bed: its describe is a near-copy of the describe of dish black-bread"),
            // How many a part holds.
            ("\"id\": \"silver-sardine\", \"name\": \"Silver Sardine\", \"floor\": 1, \"rarity\": \"common\"", "\"id\": \"silver-sardine\", \"name\": \"Silver Sardine\", \"floor\": 1, \"rarity\": \"uncommon\"", "floor-01: 5 uncommon fish where the request asks 3 to 4"),
            ("\"id\": \"sasha\", \"tier\": \"core\"", "\"id\": \"sasha\", \"tier\": \"extended\"", "shared-cast / cast-member sasha: the core of the cast is the fourteen the request names, and nobody else"),
            ("\"part\": \"shared-cast\"", "\"part\": \"shared-people\"", "shared-people: a part is `shared-rules`, `shared-larder`, `shared-cast`, or `floor-01` to `floor-10`"),
        ] {
            let pack = edited(find, replace).unwrap_or_else(|error| panic!("`{replace}` still parses: {error}"));
            let problems = check(&pack, inventory(), &[]).problems;
            assert!(problems.iter().any(|problem| problem.contains(expected)), "wanted `{expected}` among {problems:#?}");
        }
    }

    #[test]
    fn a_stray_field_a_missing_field_or_a_value_off_a_spelled_list_is_refused_when_read() {
        for (find, replace, expected) in [
            ("\"card\": \"habit\", \"id\": \"alcohol\", \"name\": \"Alcohol\",", "\"card\": \"habit\", \"id\": \"alcohol\", \"name\": \"Alcohol\", \"proof\": 40,", "unknown field `proof`"),
            // Null may be written; nothing may be left out.
            ("\"in_a_fight\": null, \"then\": \"peckish\"", "\"then\": \"peckish\"", "missing field `in_a_fight`"),
            ("\"id\":\"courage\",\"family\":\"temperament\"", "\"id\":\"courage\",\"family\":\"humour\"", "unknown variant `humour`"),
            ("{\"stat\": \"fatigue-rate\", \"kind\": \"scale\", \"amount\": -15, \"per_level\": true}, {\"stat\": \"hp-recovery\"", "{\"stat\": \"fatigue-rate\", \"kind\": \"stage\", \"amount\": -15, \"per_level\": true}, {\"stat\": \"hp-recovery\"", "unknown variant `stage`"),
            ("\"from\": {\"how\": \"find\", \"id\": \"hidden-hollow\"}", "\"from\": {\"how\": \"gift\", \"id\": \"hidden-hollow\"}", "unknown variant `gift`"),
            ("\"worth\": 1}", "\"worth\": 1.5}", "invalid type"),
        ] {
            let error = edited(find, replace).err().unwrap_or_else(|| panic!("`{replace}` was read"));
            assert!(error.contains(expected), "wanted `{expected}` in `{error}`");
        }
    }

    #[test]
    fn the_closed_lists_are_the_games_own_words() {
        use a2_content::stats::{ConditionSlot, FightAttribute, StressCauseName};
        assert_eq!(STRESS_CAUSES.to_vec(), StressCauseName::ALL.iter().map(|cause| cause.name()).collect::<Vec<_>>());
        assert_eq!(CONDITION_SLOTS.to_vec(), ConditionSlot::ALL.iter().map(|slot| slot.name()).collect::<Vec<_>>());
        assert_eq!(FIGHT_STATS.to_vec(), FightAttribute::ALL.iter().map(|attribute| attribute.name()).collect::<Vec<_>>());
        let have = inventory();
        for held in WEAPON_TYPES { assert!(have.has(crate::cards::Kind::WeaponType, held), "the battle pack has the weapon type {held}"); }
        for skill in &have.skills { assert!(SKILLS.contains(&skill.as_str()), "the world's skill {skill} is one a card may name"); }
        // What a life card refers to is spelled its own way, and is there.
        assert_eq!(have.exists("illfang-s-chamber"), Some("zone"));
        assert_eq!(have.exists("illfangs-chamber"), None);
        assert!(have.creatures.iter().any(|creature| creature.id == "illfang-the-kobold-lord" && creature.boss && creature.plan.as_deref() == Some("kobold-lord")));
        assert!(have.part_drops.iter().any(|drop| drop.boss == "illfang-the-kobold-lord" && drop.part == "tail" && drop.item == "lord-s-tail-spine"));
        for group in a2_content::FoodGroup::ALL { assert_eq!(life_food_group(group.name()), *group != a2_content::FoodGroup::Game, "life cards follow a2_content::FoodGroup except game meat"); }
    }

    #[test]
    fn scales_follow_the_request_up_the_floors() {
        assert_eq!((floor_of("floor-03"), floor_of("floor-3"), floor_of("floor-11"), floor_of("shared-larder")), (Some(3), None, None, None));
        assert_eq!((above("shared-larder"), above("floor-01"), above("floor-10")), (0, 0, 9));
        assert_eq!(difficulty("rare", 0), Some(400..=550));
        assert_eq!(difficulty("rare", 2), Some(480..=630));
        assert_eq!(difficulty("epic", 9), Some(950..=950));
        assert_eq!(catching("uncommon", 1), Some(180..=380));
        assert_eq!((catching("poor", 0), catching("poor", 3)), (Some(0..=0), Some(0..=90)));
        assert_eq!(price_range(150, 450, 0), 150..=450);
        assert_eq!(price_range(150, 450, 1), 240..=720);
        assert_eq!(price_range(3, 8, 2), 7..=21);
        assert_eq!(cost(2, 4), 20);
        assert_eq!(cost(-3, 2), -9);
    }
}
