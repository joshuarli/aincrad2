//! Life cards: the second kind of content pack, which says how the people of the ten
//! floors live rather than how they fight.
//!
//! A life card describes a scale, a condition, a habit, a trait, a background, a pastime,
//! a cast member, or something of the larder, the workshop and the town: ingredients and
//! fish, dishes and drinks, materials and keys, made gear, recipes and the books that
//! teach them, chests, dwellings, vistas and errands. The shapes here are exactly what a
//! part may hold: a field that is not named is refused, and so is one left out, even
//! where it may be `null`. The one omitted-field default is `loot.items`, which means no
//! counted material rewards; nullable fields still spell `null` when they have no value.
//!
//! Where the request for these cards closes a list by spelling out its values in the
//! shape itself, the list is an enum and a stray value is refused when the part is read.
//! Where it closes a list in a table of its own and writes `string` in the shape, the
//! field is a string and `life_check` says which card went off the list.

// A card's shape is its contract with whoever writes the pack: every field is read so
// that a stray one is refused and a missing one noticed, whether or not a rule or an
// importer looks at its value yet.
#![allow(dead_code)]

use serde::{Deserialize, Deserializer};

/// A field that may be `null` but may not be left out.
fn nullable<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Option<T>, D::Error> { Option::<T>::deserialize(deserializer) }

/// One file of a life pack. A part too long for one file continues in another of the same name.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// `shared-rules`, `shared-larder`, `shared-cast`, or `floor-01` to `floor-10`.
    pub part: String,
    pub cards: Vec<Card>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "card", rename_all = "kebab-case")]
pub enum Card {
    Scale(Scale),
    Condition(Condition),
    Habit(Habit),
    Trait(Trait),
    Background(Background),
    Pastime(Pastime),
    Ingredient(Ingredient),
    Fish(Fish),
    Water(Water),
    Dish(Dish),
    Drink(Drink),
    FeastDay(FeastDay),
    Material(Material),
    Key(Key),
    Gear(Gear),
    Tool(Tool),
    Furnishing(Furnishing),
    Recipe(Recipe),
    Book(Book),
    Chest(Chest),
    FloorLife(FloorLife),
    Town(Town),
    Dwelling(Dwelling),
    Vista(Vista),
    Errand(Errand),
    CastMember(CastMember),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind { Scale, Condition, Habit, Trait, Background, Pastime, Ingredient, Fish, Water, Dish, Drink, FeastDay, Material, Key, Gear, Tool, Furnishing, Recipe, Book, Chest, FloorLife, Town, Dwelling, Vista, Errand, CastMember }

impl Kind {
    pub const ALL: [Kind; 26] = [Kind::Scale, Kind::Condition, Kind::Habit, Kind::Trait, Kind::Background, Kind::Pastime, Kind::Ingredient, Kind::Fish, Kind::Water, Kind::Dish, Kind::Drink, Kind::FeastDay, Kind::Material, Kind::Key, Kind::Gear, Kind::Tool, Kind::Furnishing, Kind::Recipe, Kind::Book, Kind::Chest, Kind::FloorLife, Kind::Town, Kind::Dwelling, Kind::Vista, Kind::Errand, Kind::CastMember];

    /// The kind as a card spells it in its `card` field.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Scale => "scale", Kind::Condition => "condition", Kind::Habit => "habit", Kind::Trait => "trait", Kind::Background => "background", Kind::Pastime => "pastime",
            Kind::Ingredient => "ingredient", Kind::Fish => "fish", Kind::Water => "water", Kind::Dish => "dish", Kind::Drink => "drink", Kind::FeastDay => "feast-day",
            Kind::Material => "material", Kind::Key => "key", Kind::Gear => "gear", Kind::Tool => "tool", Kind::Furnishing => "furnishing", Kind::Recipe => "recipe", Kind::Book => "book", Kind::Chest => "chest",
            Kind::FloorLife => "floor-life", Kind::Town => "town", Kind::Dwelling => "dwelling", Kind::Vista => "vista", Kind::Errand => "errand", Kind::CastMember => "cast-member",
        }
    }
}

impl Card {
    pub fn kind(&self) -> Kind {
        match self {
            Card::Scale(_) => Kind::Scale, Card::Condition(_) => Kind::Condition, Card::Habit(_) => Kind::Habit, Card::Trait(_) => Kind::Trait, Card::Background(_) => Kind::Background, Card::Pastime(_) => Kind::Pastime,
            Card::Ingredient(_) => Kind::Ingredient, Card::Fish(_) => Kind::Fish, Card::Water(_) => Kind::Water, Card::Dish(_) => Kind::Dish, Card::Drink(_) => Kind::Drink, Card::FeastDay(_) => Kind::FeastDay,
            Card::Material(_) => Kind::Material, Card::Key(_) => Kind::Key, Card::Gear(_) => Kind::Gear, Card::Tool(_) => Kind::Tool, Card::Furnishing(_) => Kind::Furnishing, Card::Recipe(_) => Kind::Recipe, Card::Book(_) => Kind::Book, Card::Chest(_) => Kind::Chest,
            Card::FloorLife(_) => Kind::FloorLife, Card::Town(_) => Kind::Town, Card::Dwelling(_) => Kind::Dwelling, Card::Vista(_) => Kind::Vista, Card::Errand(_) => Kind::Errand, Card::CastMember(_) => Kind::CastMember,
        }
    }

    /// What the card is called where a problem with it is reported. A town is known by
    /// its zone and a floor's life by its floor: neither has an id of its own.
    pub fn id(&self) -> String {
        match self {
            Card::Scale(card) => card.id.clone(), Card::Condition(card) => card.id.clone(), Card::Habit(card) => card.id.clone(), Card::Trait(card) => card.id.clone(), Card::Background(card) => card.id.clone(), Card::Pastime(card) => card.id.clone(),
            Card::Ingredient(card) => card.id.clone(), Card::Fish(card) => card.id.clone(), Card::Water(card) => card.id.clone(), Card::Dish(card) => card.id.clone(), Card::Drink(card) => card.id.clone(), Card::FeastDay(card) => card.id.clone(),
            Card::Material(card) => card.id.clone(), Card::Key(card) => card.id.clone(), Card::Gear(card) => card.id.clone(), Card::Tool(card) => card.id.clone(), Card::Furnishing(card) => card.id.clone(), Card::Recipe(card) => card.id.clone(), Card::Book(card) => card.id.clone(), Card::Chest(card) => card.id.clone(),
            Card::FloorLife(card) => format!("floor-{:02}", card.floor), Card::Town(card) => card.zone.clone(), Card::Dwelling(card) => card.id.clone(), Card::Vista(card) => card.id.clone(), Card::Errand(card) => card.id.clone(), Card::CastMember(card) => card.id.clone(),
        }
    }

    /// The name people know the thing by, where its kind has one.
    pub fn label(&self) -> Option<&str> {
        match self {
            Card::Condition(card) => Some(&card.name), Card::Habit(card) => Some(&card.name), Card::Trait(card) => Some(&card.name), Card::Background(card) => Some(&card.name), Card::Pastime(card) => Some(&card.name),
            Card::Ingredient(card) => Some(&card.name), Card::Fish(card) => Some(&card.name), Card::Water(card) => Some(&card.name), Card::Dish(card) => Some(&card.name), Card::Drink(card) => Some(&card.name), Card::FeastDay(card) => Some(&card.name),
            Card::Key(card) => Some(&card.name), Card::Gear(card) => Some(&card.name), Card::Tool(card) => Some(&card.name), Card::Furnishing(card) => Some(&card.name), Card::Book(card) => Some(&card.title),
            Card::Dwelling(card) => Some(&card.name), Card::Vista(card) => Some(&card.name), Card::Errand(card) => Some(&card.name), Card::CastMember(card) => Some(&card.handle),
            Card::Scale(_) | Card::Material(_) | Card::Recipe(_) | Card::Chest(_) | Card::FloorLife(_) | Card::Town(_) => None,
        }
    }

    /// The floor the card says it is of: `None` where its kind has no such field, and
    /// `Some(None)` where the card says it belongs to no floor.
    pub fn floor(&self) -> Option<Option<u8>> {
        match self {
            Card::Ingredient(card) => Some(card.floor), Card::Dish(card) => Some(card.floor), Card::Drink(card) => Some(card.floor), Card::Furnishing(card) => Some(card.floor), Card::Book(card) => Some(card.floor),
            Card::Fish(card) => Some(Some(card.floor)), Card::Water(card) => Some(Some(card.floor)), Card::Material(card) => Some(Some(card.floor)), Card::Key(card) => Some(Some(card.floor)), Card::Gear(card) => Some(Some(card.floor)), Card::Tool(card) => Some(Some(card.floor)),
            Card::Chest(card) => Some(Some(card.floor)), Card::FloorLife(card) => Some(Some(card.floor)), Card::Dwelling(card) => Some(Some(card.floor)), Card::Vista(card) => Some(Some(card.floor)), Card::Errand(card) => Some(Some(card.floor)),
            Card::Scale(_) | Card::Condition(_) | Card::Habit(_) | Card::Trait(_) | Card::Background(_) | Card::Pastime(_) | Card::FeastDay(_) | Card::Recipe(_) | Card::Town(_) | Card::CastMember(_) => None,
        }
    }

    /// Every piece of prose on the card that describes it, with the field it is in. These
    /// are what must be true of this card and no other.
    pub fn prose(&self) -> Vec<(String, &str)> {
        fn field<'a>(name: &str, text: &'a str) -> (String, &'a str) { (name.to_owned(), text) }
        let mut prose: Vec<(String, &str)> = Vec::new();
        match self {
            Card::Scale(card) => prose.push(field("describe", &card.describe)),
            Card::Condition(card) => { prose.push(field("describe", &card.describe)); prose.extend(card.in_a_fight.as_deref().map(|text| field("in_a_fight", text))); }
            Card::Habit(card) => prose.push(field("describe", &card.describe)),
            Card::Trait(card) => { prose.push(field("describe", &card.describe)); prose.extend(card.earned_by.as_deref().map(|text| field("earned_by", text))); }
            Card::Background(card) => prose.push(field("first_line", &card.first_line)),
            Card::Pastime(card) => prose.push(field("describe", &card.describe)),
            Card::Ingredient(card) => prose.push(field("describe", &card.describe)),
            Card::Fish(card) => { prose.push(field("describe", &card.describe)); prose.extend(card.lore.as_deref().map(|text| field("lore", text))); }
            Card::Water(card) => prose.push(field("describe", &card.describe)),
            Card::Dish(card) => prose.push(field("describe", &card.describe)),
            Card::Drink(card) => prose.push(field("describe", &card.describe)),
            Card::FeastDay(card) => prose.push(field("describe", &card.describe)),
            Card::Key(card) => prose.push(field("describe", &card.describe)),
            Card::Gear(card) => prose.push(field("describe", &card.describe)),
            Card::Tool(card) => prose.push(field("describe", &card.describe)),
            Card::Furnishing(card) => prose.push(field("describe", &card.describe)),
            Card::Book(card) => { prose.push(field("describe", &card.describe)); prose.extend(card.facts.iter().enumerate().map(|(index, fact)| (format!("fact {}", index + 1), fact.as_str()))); }
            Card::Chest(card) => prose.push(field("describe", &card.describe)),
            Card::FloorLife(card) => prose.push(field("weather_note", &card.weather_note)),
            Card::Town(card) => prose.push(field("describe", &card.describe)),
            Card::Dwelling(card) => { prose.push(field("describe", &card.describe)); prose.push(field("drawback", &card.drawback)); }
            Card::Vista(card) => prose.push(field("describe", &card.describe)),
            Card::Errand(card) => prose.push(field("summary", &card.summary)),
            Card::CastMember(card) => prose.push(field("starts", &card.starts)),
            Card::Material(_) | Card::Recipe(_) => {}
        }
        prose
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModifierKind { Flat, Scale }

/// One change to one person stat. `amount` is points when flat and permille when a
/// scale; with `per_level` it counts once for each level of the trait or grade of the condition.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Modifier {
    pub stat: String,
    pub kind: ModifierKind,
    pub amount: i32,
    pub per_level: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum How { Drop, Forage, Shop, Fish, Find, BossPart, Quest, Chest, Game, Garden }

impl How {
    pub fn name(self) -> &'static str {
        match self { How::Drop => "drop", How::Forage => "forage", How::Shop => "shop", How::Fish => "fish", How::Find => "find", How::BossPart => "boss-part", How::Quest => "quest", How::Chest => "chest", How::Game => "game", How::Garden => "garden" }
    }
}

/// Where a thing comes from: a creature, zone, vendor, water, boss, errand or chest.
/// Only a shop staple, sold everywhere, names nothing.
#[derive(Clone, PartialEq, Eq, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub how: How,
    #[serde(deserialize_with = "nullable")]
    pub id: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fuel {
    pub stock: String,
    pub amount: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub id: String,
    pub qty: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rung {
    pub at: u32,
    /// `I` to `V` where the scale has ranks.
    #[serde(deserialize_with = "nullable")]
    pub rank: Option<String>,
    pub word: String,
}

/// Turns a number into a word for the reader.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    pub id: String,
    pub quantity: String,
    pub describe: String,
    /// The word under the first rung.
    pub below: String,
    pub rungs: Vec<Rung>,
}

/// A timed state a person is in.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub id: String,
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub slot: Option<String>,
    pub describe: String,
    pub lasts_minutes: u32,
    /// Its strength follows the grade of what caused it.
    pub graded: bool,
    pub modifiers: Vec<Modifier>,
    #[serde(deserialize_with = "nullable")]
    pub in_a_fight: Option<String>,
    /// The condition it becomes when it ends.
    #[serde(deserialize_with = "nullable")]
    pub then: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Habit {
    pub id: String,
    pub name: String,
    pub describe: String,
    pub gain_per_use: u32,
    pub fade_per_day: u32,
    pub tolerance_at: u32,
    pub dependence_at: u32,
    /// The condition of someone dependent who goes without.
    pub without: String,
    pub dry_days_to_clear: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Family { Temperament, Gift, Flaw, Fear, Aptitude, Knack, Appetite, Keeping, Lifestyle, Innate }

impl Family {
    pub fn name(self) -> &'static str {
        match self { Family::Temperament => "temperament", Family::Gift => "gift", Family::Flaw => "flaw", Family::Fear => "fear", Family::Aptitude => "aptitude", Family::Knack => "knack", Family::Appetite => "appetite", Family::Keeping => "keeping", Family::Lifestyle => "lifestyle", Family::Innate=>"innate" }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trait {
    pub id: String,
    pub family: Family,
    pub name: String,
    /// Temperament only: five names for the low end of the axis.
    #[serde(deserialize_with = "nullable")]
    pub low: Option<Vec<String>>,
    /// Five names, I to V, or one for a trait with no levels.
    pub levels: Vec<String>,
    pub weight: i32,
    pub describe: String,
    pub modifiers: Vec<Modifier>,
    /// A trait it cannot be held with.
    #[serde(deserialize_with = "nullable")]
    pub opposite: Option<String>,
    /// Aptitude: a weapon type or skill. Knack: the technique, in words. Fear: what is feared.
    #[serde(deserialize_with = "nullable")]
    pub about: Option<String>,
    /// Lifestyle only: what a person must have done.
    #[serde(deserialize_with = "nullable")]
    pub earned_by: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    #[serde(rename = "trait")]
    pub held: String,
    pub level: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Background {
    pub id: String,
    pub name: String,
    pub age_min: u32,
    pub age_max: u32,
    pub cost: u32,
    pub grants: Vec<Held>,
    pub comfort_foods: Vec<String>,
    /// How a biography opens, with `{age}` in it.
    pub first_line: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Company { Alone, Together, Either }

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Liking {
    #[serde(rename = "trait")]
    pub liker: String,
    /// Permille more enjoyed per level.
    pub amount: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pastime {
    pub id: String,
    pub name: String,
    pub describe: String,
    /// A dwelling feature, `water`, `tavern`, `vista` or `partner`.
    #[serde(deserialize_with = "nullable")]
    pub needs: Option<String>,
    pub fee: u32,
    pub eases_per_hour: u32,
    #[serde(deserialize_with = "nullable")]
    pub leaves: Option<String>,
    pub company: Company,
    pub liked_by: Vec<Liking>,
    #[serde(deserialize_with = "nullable")]
    pub also_gives: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ingredient {
    pub id: String,
    pub name: String,
    /// Absent for a staple, which belongs to no floor.
    #[serde(deserialize_with = "nullable")]
    pub floor: Option<u8>,
    pub rarity: String,
    pub group: String,
    pub from: Source,
    pub price: u32,
    /// The condition eating it raw can bring on.
    #[serde(deserialize_with = "nullable")]
    pub raw_risk: Option<String>,
    pub describe: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fish {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub rarity: String,
    pub describe: String,
    pub price: u32,
    pub named: bool,
    #[serde(deserialize_with = "nullable")]
    pub strength: Option<u32>,
    #[serde(deserialize_with = "nullable")]
    pub lore: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catch {
    pub fish: String,
    pub weight: u32,
    pub min_proficiency: u32,
    /// From and to, each an hour of the day.
    #[serde(deserialize_with = "nullable")]
    pub hours: Option<(u32, u32)>,
    #[serde(deserialize_with = "nullable")]
    pub weather: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub bait: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Water {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub zone: String,
    pub hidden: bool,
    pub describe: String,
    pub stock_per_day: u32,
    #[serde(deserialize_with = "nullable")]
    pub named_fish: Option<String>,
    pub catch: Vec<Catch>,
}

/// One thing a dish or drink is made from: a named fish, ingredient or key, or any of a food group.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Portion {
    #[serde(deserialize_with = "nullable")]
    pub id: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub group: Option<String>,
    pub qty: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hearth { Kitchen, Campfire }

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dish {
    pub id: String,
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub floor: Option<u8>,
    pub rarity: String,
    pub savour: String,
    pub describe: String,
    pub station: Hearth,
    pub difficulty: u32,
    pub minutes: u32,
    pub servings: u32,
    pub ingredients: Vec<Portion>,
    /// What a tavern charges, if a tavern serves it.
    #[serde(deserialize_with = "nullable")]
    pub price: Option<u32>,
    /// The dish of home it is an attempt at.
    #[serde(deserialize_with = "nullable")]
    pub home_food: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DrinkKind { Soft, Stimulant, Ale, Cider, Wine, Mead, Spirit, Draught }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Brewing { Kitchen, Still, Cellar }

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drink {
    pub id: String,
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub floor: Option<u8>,
    pub rarity: String,
    pub kind: DrinkKind,
    pub strength: u32,
    /// Hit points a draught gives back.
    #[serde(deserialize_with = "nullable")]
    pub heals: Option<u32>,
    pub describe: String,
    pub price: u32,
    pub station: Brewing,
    pub difficulty: u32,
    /// 0 for what is made at once.
    pub batch_days: u32,
    /// Gains a grade if left.
    pub ages: bool,
    pub ingredients: Vec<Portion>,
    pub needs_cask: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeastDay {
    pub id: String,
    pub name: String,
    /// Day 0 is the sixth of November, when the game began.
    pub day_of_year: u32,
    pub describe: String,
    pub served: String,
}

/// What a bulk drop that already exists is worth as fuel.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub id: String,
    pub floor: u8,
    pub stock: String,
    pub worth: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fine { Rare, Epic }

impl Fine {
    pub fn name(self) -> &'static str { match self { Fine::Rare => "rare", Fine::Epic => "epic" } }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Harvest {
    pub part: String,
    pub state: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub rarity: Fine,
    pub describe: String,
    pub from: Source,
    /// How the creature has to be left for the key to be had.
    #[serde(deserialize_with = "nullable")]
    pub harvest: Option<Harvest>,
    pub chance: u32,
    pub wanted_for: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Channel { Slash, Pierce, Blunt }

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearWeapon {
    #[serde(rename = "type")]
    pub weapon_type: String,
    pub power: u32,
    pub channel: Channel,
    pub accuracy: i32,
    pub penetration: u32,
    pub durability: u32,
    pub encumbrance: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArmorSlot { Head, Torso, Arms, Legs }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ArmorClass { Cloth, Leather, Mail, Scale, Plate }

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Protection {
    pub slash: u32,
    pub pierce: u32,
    pub blunt: u32,
    pub fire: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearArmor {
    pub slot: ArmorSlot,
    pub class: ArmorClass,
    pub protection: Protection,
    pub coverage: u32,
    pub encumbrance: u32,
    pub durability: u32,
}

/// How rare a made thing is: nothing made is plainer than uncommon.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rank { Uncommon, Rare, Epic }

impl Rank {
    pub fn name(self) -> &'static str { match self { Rank::Uncommon => "uncommon", Rank::Rare => "rare", Rank::Epic => "epic" } }
}

/// A made thing no shop sells. Exactly one of `weapon` and `armor` is written.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gear {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub rarity: Rank,
    pub describe: String,
    #[serde(deserialize_with = "nullable")]
    pub weapon: Option<GearWeapon>,
    #[serde(deserialize_with = "nullable")]
    pub armor: Option<GearArmor>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToolKind { Rod }

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub rarity: String,
    pub kind: ToolKind,
    pub grade_shift: u32,
    /// Fish only this rod can hold.
    pub opens: Vec<String>,
    pub describe: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Furnishing {
    pub id: String,
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub floor: Option<u8>,
    pub kind: String,
    pub comfort: u32,
    pub describe: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub id: String,
    pub craft: String,
    pub station: String,
    /// The rarity of what it makes.
    pub tier: String,
    /// A gear, tool or furnishing of the pack, one of the five parts, or a weapon or armor that exists.
    pub makes: String,
    pub makes_qty: u32,
    pub difficulty: u32,
    pub minutes: u32,
    pub fuel: Vec<Fuel>,
    pub parts: Vec<Need>,
    pub keys: Vec<Need>,
    /// The one book that teaches it. None for a craft's own trade, which whoever takes
    /// the craft up knows: the plainest of the five parts.
    pub book: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub id: String,
    pub title: String,
    #[serde(deserialize_with = "nullable")]
    pub floor: Option<u8>,
    /// Absent for a book of facts.
    #[serde(deserialize_with = "nullable")]
    pub craft: Option<String>,
    pub describe: String,
    /// Recipes, dishes and drinks.
    pub teaches: Vec<String>,
    pub facts: Vec<String>,
    pub min_proficiency: u32,
    pub source: Source,
    #[serde(deserialize_with = "nullable")]
    pub copies: Option<u32>,
    #[serde(deserialize_with = "nullable")]
    pub price: Option<u32>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loot {
    #[serde(deserialize_with = "nullable")]
    pub book: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub key: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub gear: Option<String>,
    #[serde(default)]
    pub items: Vec<Need>,
    pub col: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chest {
    pub id: String,
    pub floor: u8,
    pub zone: String,
    pub describe: String,
    pub searching_min: u32,
    pub loot: Loot,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weather {
    pub kind: String,
    pub weight: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FloorLife {
    pub floor: u8,
    pub weather: Vec<Weather>,
    pub weather_note: String,
    /// A stock this floor is short of.
    #[serde(deserialize_with = "nullable")]
    pub scarce: Option<String>,
    pub tempering_keys: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Town {
    pub zone: String,
    pub tavern: String,
    pub describe: String,
    pub house_dish: String,
    pub house_drink: String,
    #[serde(deserialize_with = "nullable")]
    pub bathhouse_fee: Option<u32>,
    pub has_brewhouse: bool,
    pub kitchen_fee: u32,
    #[serde(deserialize_with = "nullable")]
    pub market_day: Option<u32>,
    /// Staples this town's grocer never has.
    pub grocer_lacks: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tenure { LetRoom, Lease, Deed }

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dwelling {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub zone: String,
    pub rung: Tenure,
    #[serde(deserialize_with = "nullable")]
    pub rent_weekly: Option<u32>,
    #[serde(deserialize_with = "nullable")]
    pub price: Option<u32>,
    pub beds: u32,
    pub comfort: u32,
    pub features: Vec<String>,
    pub furnish_slots: u32,
    pub describe: String,
    /// The reason not to take it.
    pub drawback: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vista {
    pub id: String,
    pub name: String,
    pub floor: u8,
    pub zone: String,
    pub describe: String,
    pub best_at: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reward {
    #[serde(deserialize_with = "nullable")]
    pub book: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub ingredient: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub key: Option<String>,
    pub col: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Errand {
    pub id: String,
    pub name: String,
    pub floor: u8,
    /// The zone it is taken in.
    pub giver: String,
    pub summary: String,
    pub needs: Vec<Need>,
    pub reward: Reward,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CastTier { Core, Extended }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum End { Low, High }

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leaning {
    pub axis: String,
    pub end: End,
    pub level: u32,
}

/// A recognisable person's character sheet and who they know on day one.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastMember {
    pub id: String,
    pub tier: CastTier,
    pub handle: String,
    #[serde(deserialize_with = "nullable")]
    pub real_name: Option<String>,
    pub age: u32,
    pub background: String,
    pub budget: u32,
    pub temperament: Vec<Leaning>,
    pub traits: Vec<Held>,
    pub weapon: String,
    pub comfort_food: String,
    pub friends: Vec<String>,
    /// Their state on day one, in one sentence.
    pub starts: String,
    /// Fields the source does not settle.
    pub guessed: Vec<String>,
}
