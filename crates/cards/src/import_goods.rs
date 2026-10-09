//! The half of a life import that is things: what is gathered, made, eaten, drunk,
//! read, sold and lived in.
//!
//! Every holdable thing becomes an ordinary world item and an entry in the table for
//! its kind, keyed by the item's name. What belongs to no floor is written under
//! `larder/` and `rules/world/`; what a floor adds is written in that floor's directory.
//! A card refers to other things by id and the world pack by name, so every reference is
//! turned into the name the world knows the thing by: the card's own, or the name of the
//! item the tree already had under that id.
//!
//! Where a card leaves out something the world pack has to be told (what a thing with
//! no price is worth, how long a cup takes to make), the rule that fills it is stated
//! where it is applied and said once in the import's notes.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::import::{MARK, Written};
use crate::import_life::Life;
use crate::life::{ArmorClass, ArmorSlot, Book, Brewing, Card, Channel, Chest, Dish, Drink, DrinkKind, Dwelling, Errand, FeastDay, Fish, FloorLife, Furnishing, Gear, GearArmor, GearWeapon, Hearth, How, Ingredient, Key, Kind, Material, Portion, Recipe, Source, Tenure, Tool, Town, Vista, Water};
use crate::life_check::PARTS;

/// The name of the file each kind of thing is written in, under its floor's directory
/// or, for what belongs to no floor, under the directory given with it.
const WATERS: &str = "waters.kdl";
const LARDER: &str = "larder.kdl";
const WORKSHOP: &str = "workshop.kdl";
const LIBRARY: &str = "library.kdl";
const DWELLINGS: &str = "dwellings.kdl";
const TOWN: &str = "town.kdl";
/// The files of a floor's directory a life pack writes.
pub const FLOOR_FILES: [&str; 6] = [WATERS, LARDER, WORKSHOP, LIBRARY, DWELLINGS, TOWN];
/// The files a life pack writes for what belongs to no floor, beside the rules.
pub const SHARED_FILES: [&str; 7] = ["larder/staples.kdl", "larder/dishes.kdl", "larder/drinks.kdl", "rules/world/furnishings.kdl", "rules/world/parts.kdl", "rules/world/library.kdl", "rules/world/calendar.kdl"];

/// One file as it is being written: each pack's part of it.
#[derive(Default)]
struct Draft {
    world: String,
    battle: String,
    text: String,
}

impl Draft {
    /// The file, if anything was written into it: all the world pack's where nothing
    /// else is in it, and a block for each pack otherwise.
    fn file(self, path: String, about: &str) -> Option<Written> {
        if self.world.is_empty() && self.battle.is_empty() && self.text.is_empty() { return None; }
        if self.battle.is_empty() && self.text.is_empty() { return Some(Written { path, text: format!("pack \"world\"\n\n{MARK}\n// {about}\n\n{}", self.world) }); }
        let block = |name: &str, body: &str| {
            let inner: String = body.lines().map(|line| if line.is_empty() { "\n".to_owned() } else { format!("    {line}\n") }).collect();
            format!("\n{name} {{\n{inner}}}\n")
        };
        let mut text = format!("{MARK}\n// {about}\n{}", block("world", &self.world));
        if !self.battle.is_empty() { text.push_str(&block("battle", &self.battle)); }
        if !self.text.is_empty() { text.push_str(&block("text", &self.text)); }
        Some(Written { path, text })
    }
}

/// Starts a declaration: a blank line after whatever came before, then its opening line.
fn open(out: &mut String, category: &str, name: &str) {
    if !out.is_empty() { out.push('\n'); }
    let _ = writeln!(out, "{category} {name:?} {{");
}

fn close(out: &mut String) { out.push_str("}\n"); }

/// One field with a string value.
fn word(out: &mut String, field: &str, value: &str) { let _ = writeln!(out, "    {field} {value:?}"); }

/// One field with a number.
fn number(out: &mut String, field: &str, value: u32) { let _ = writeln!(out, "    {field} {value}"); }

/// What a vendor pays for a thing: a quarter of what it costs, as for everything the
/// first floor's shops already sell.
fn resale(price: u32) -> u32 { price / 4 }

const RANKS: [&str; 5] = ["poor", "common", "uncommon", "rare", "epic"];

/// Where a rarity stands among the rarities, lowest first.
fn rank(rarity: &str) -> usize { RANKS.iter().position(|known| *known == rarity).unwrap_or(1) }

/// A holdable thing as the world's item table has it. `fields` are what its kind adds.
struct Thing<'t> {
    id: &'t str,
    name: &'t str,
    rarity: &'t str,
    kind: &'t str,
    fields: &'t [(&'t str, u32)],
    price: u32,
    sells: u32,
}

/// The things of one part of the pack: of one floor, or of none.
struct Goods<'a, 'b> {
    life: &'b Life<'a>,
    /// The cards of this part, in the order they are written.
    cards: Vec<&'a Card>,
    /// The recipes already written, each beside what it makes.
    written: BTreeSet<&'a str>,
    notes: &'b mut Vec<String>,
}

impl<'a> Goods<'a, '_> {

    /// The world's name for a thing, or its id where nothing has it: the note says so,
    /// and the world pack then refuses the name it does not know.
    fn named(&mut self, kinds: &[Kind], id: &str, by: &str) -> String {
        self.life.called(kinds, id).unwrap_or_else(|| { self.notes.push(format!("{by}: `{id}` is nothing the pack or the tree has; written as it is")); id.to_owned() })
    }

    fn zone(&mut self, id: &str, by: &str) -> String {
        self.life.have.zones.iter().find(|zone| zone.id == id).map(|zone| zone.name.clone()).unwrap_or_else(|| { self.notes.push(format!("{by}: zone `{id}` is not in the tree; written as it is")); id.to_owned() })
    }

    /// An ordinary item of the world, unless the tree already has one under this id.
    fn item(&self, out: &mut String, thing: Thing<'_>) {
        if self.life.exists(thing.id) { return; }
        open(out, "item", thing.name);
        word(out, "rarity", thing.rarity);
        word(out, "kind", thing.kind);
        for (field, value) in thing.fields { number(out, field, *value); }
        number(out, "buy-price", thing.price);
        number(out, "sell-price", thing.sells);
        close(out);
    }

    /// The recipe that makes a thing, written straight after it.
    fn recipe_for(&mut self, id: &str, out: &mut String) {
        let recipes: Vec<&'a Recipe> = self.cards.iter().filter_map(|card| match card { Card::Recipe(recipe) if recipe.makes == id => Some(recipe), _ => None }).collect();
        for recipe in recipes { self.recipe(recipe, out); }
    }

    /// Where a thing comes from, as a table's `from` says it.
    fn from(&mut self, out: &mut String, source: &Source, by: &str) {
        let id = source.id.as_deref().map(|id| match source.how {
            How::Drop | How::BossPart => self.life.have.creatures.iter().find(|creature| creature.id == id).map(|creature| creature.name.clone()),
            How::Forage | How::Find => self.life.have.zones.iter().find(|zone| zone.id == id).map(|zone| zone.name.clone()),
            How::Shop => self.life.have.shops.iter().find(|shop| shop.id == id).map(|shop| shop.name.clone()),
            How::Fish => self.life.cards().find_map(|card| match card { Card::Water(water) if water.id == id => Some(water.name.clone()), _ => None }),
            // A chest and an errand are known to the world by their ids.
            How::Quest | How::Chest => Some(id.to_owned()),
        }.unwrap_or_else(|| { self.notes.push(format!("{by}: its source `{id}` is nothing the pack or the tree has; written as it is")); id.to_owned() }));
        match id { Some(id) => { let _ = writeln!(out, "    from how={:?} id={id:?}", source.how.name()); } None => { let _ = writeln!(out, "    from how={:?}", source.how.name()); } }
    }

    fn ingredient(&mut self, card: &Ingredient, out: &mut String) {
        self.item(out, Thing { id: &card.id, name: &card.name, rarity: &card.rarity, kind: "ingredient", fields: &[], price: card.price, sells: resale(card.price) });
        open(out, "ingredient", &card.name);
        word(out, "group", &card.group);
        self.from(out, &card.from, &format!("ingredient {}", card.id));
        if let Some(risk) = &card.raw_risk { word(out, "raw-risk", risk); }
        close(out);
    }

    /// A fish's price is what it sells for, so it sells for all of it.
    fn fish(&mut self, card: &Fish, out: &mut String) {
        self.item(out, Thing { id: &card.id, name: &card.name, rarity: &card.rarity, kind: "ingredient", fields: &[], price: card.price, sells: card.price });
        open(out, "fish", &card.name);
        if card.named { out.push_str("    named #true\n"); }
        if let Some(strength) = card.strength { number(out, "strength", strength); }
        if let Some(lore) = &card.lore { word(out, "lore", lore); }
        close(out);
    }

    fn water(&mut self, card: &Water, out: &mut String) {
        let by = format!("water {}", card.id);
        open(out, "water", &card.name);
        let zone = self.zone(&card.zone, &by);
        word(out, "location", &zone);
        if card.hidden { out.push_str("    hidden #true\n"); }
        word(out, "describe", &card.describe);
        number(out, "stock-per-day", card.stock_per_day);
        if let Some(fish) = &card.named_fish { let name = self.named(&[Kind::Fish], fish, &by); word(out, "named-fish", &name); }
        for entry in &card.catch {
            let _ = write!(out, "    catch {:?} weight={} min-proficiency={}", self.named(&[Kind::Fish], &entry.fish, &by), entry.weight, entry.min_proficiency);
            if let Some((from, to)) = entry.hours { let _ = write!(out, " from-hour={from} to-hour={to}"); }
            if let Some(weather) = &entry.weather { let _ = write!(out, " weather={weather:?}"); }
            if let Some(bait) = &entry.bait { let _ = write!(out, " bait={:?}", self.named(&[Kind::Ingredient], bait, &by)); }
            out.push('\n');
        }
        close(out);
    }

    /// What a dish or a drink is made from, in the order its card lists it.
    fn portions(&mut self, portions: &[Portion], by: &str, out: &mut String) {
        for portion in portions {
            match (&portion.id, &portion.group) {
                (Some(id), _) => { let _ = writeln!(out, "    ingredient {:?} {}", self.named(&[Kind::Ingredient, Kind::Fish, Kind::Key], id, by), portion.qty); }
                (None, Some(group)) => { let _ = writeln!(out, "    ingredient-of {group:?} {}", portion.qty); }
                (None, None) => self.notes.push(format!("{by}: one of its ingredients names nothing and is left out")),
            }
        }
    }

    /// The book that teaches a recipe, a dish or a drink, where one does.
    fn in_book(&mut self, id: &str, out: &mut String) {
        let book = self.life.cards().find_map(|card| match card { Card::Book(book) if book.teaches.iter().any(|taught| taught == id) => Some(book.title.clone()), _ => None });
        if let Some(book) = book { word(out, "in-book", &book); }
    }

    /// A dish: the thing on the plate, what it does, and how it is cooked.
    fn dish(&mut self, card: &Dish, out: &mut String) {
        let price = card.price.unwrap_or(0);
        self.item(out, Thing { id: &card.id, name: &card.name, rarity: &card.rarity, kind: "food", fields: &[], price, sells: resale(price) });
        open(out, "dish", &card.name);
        word(out, "savour", &card.savour);
        if let Some(price) = card.price { number(out, "price", price); }
        if let Some(home) = &card.home_food { word(out, "home-food", home); }
        close(out);
        open(out, "recipe", &card.id);
        word(out, "craft", "cooking");
        word(out, "station", match card.station { Hearth::Kitchen => "kitchen", Hearth::Campfire => "campfire" });
        word(out, "tier", &card.rarity);
        let _ = writeln!(out, "    makes {:?} qty=1", card.name);
        number(out, "difficulty", card.difficulty);
        number(out, "minutes", card.minutes);
        self.portions(&card.ingredients, &format!("dish {}", card.id), out);
        number(out, "servings", card.servings);
        self.in_book(&card.id, out);
        close(out);
    }

    /// A drink: the thing in the cup, what it is, and how it is made. A draught that
    /// heals is a quick draught of the apothecary's shelf: a consumable with a remedy
    /// entry in place of a drink's, and its counterpart in a fight.
    fn drink(&mut self, card: &Drink, draft: &mut Draft) {
        let name = self.named(&[Kind::Drink], &card.id, &format!("drink {}", card.id));
        match card.heals {
            Some(heals) => {
                if !self.life.exists(&card.id) { let _ = writeln!(draft.battle, "item {:?} ability=\"drink-draught\" mirrors-item={name:?}", card.id); }
                self.item(&mut draft.world, Thing { id: &card.id, name: &name, rarity: &card.rarity, kind: "consumable", fields: &[], price: card.price, sells: resale(card.price) });
                let out = &mut draft.world;
                open(out, "remedy", &name);
                word(out, "kind", "quick-draught");
                number(out, "heals", heals);
                close(out);
            }
            None => self.item(&mut draft.world, Thing { id: &card.id, name: &name, rarity: &card.rarity, kind: "drink", fields: &[], price: card.price, sells: resale(card.price) }),
        }
        let out = &mut draft.world;
        if card.heals.is_none() {
        open(out, "drink", &name);
        word(out, "kind", match card.kind { DrinkKind::Soft => "soft", DrinkKind::Stimulant => "stimulant", DrinkKind::Ale => "ale", DrinkKind::Cider => "cider", DrinkKind::Wine => "wine", DrinkKind::Mead => "mead", DrinkKind::Spirit => "spirit", DrinkKind::Draught => "draught" });
        number(out, "strength", card.strength);
        close(out);
        }
        open(out, "recipe", &card.id);
        word(out, "craft", "mixing");
        word(out, "station", match card.station { Brewing::Kitchen => "kitchen", Brewing::Still => "still", Brewing::Cellar => "cellar" });
        word(out, "tier", &card.rarity);
        let _ = writeln!(out, "    makes {name:?} qty=1");
        number(out, "difficulty", card.difficulty);
        number(out, "minutes", brewing_minutes(card.station));
        self.portions(&card.ingredients, &format!("drink {}", card.id), out);
        if card.batch_days > 0 { number(out, "batch-days", card.batch_days); }
        if card.ages { out.push_str("    ages #true\n"); }
        if card.needs_cask { out.push_str("    needs-cask #true\n"); }
        self.in_book(&card.id, out);
        close(out);
    }

    fn material(&mut self, card: &Material, out: &mut String) {
        let name = self.named(&[Kind::Material], &card.id, &format!("material {}", card.id));
        open(out, "material", &name);
        word(out, "stock", &card.stock);
        number(out, "worth", card.worth);
        close(out);
    }

    fn key(&mut self, card: &Key, out: &mut String) {
        let by = format!("key {}", card.id);
        let name = self.named(&[Kind::Key], &card.id, &by);
        self.item(out, Thing { id: &card.id, name: &name, rarity: card.rarity.name(), kind: "key", fields: &[], price: 0, sells: 0 });
        open(out, "key", &name);
        self.from(out, &card.from, &by);
        if let Some(harvest) = &card.harvest { let _ = writeln!(out, "    harvest part={:?} state={:?}", harvest.part, harvest.state); }
        number(out, "chance", card.chance);
        close(out);
    }

    /// A made weapon. The world's attack follows the card's power as every imported
    /// weapon's does: 14 and 8 more a point, so a first-floor shop weapon's 2 is its 30.
    /// It can be tempered two steps further for each point. In a fight it starts from
    /// the dearest weapon of its type its floor's shops sell, or else the nearest floor
    /// below that sells one, and gains two points of power for each point of the card's
    /// above that weapon's own. Where no shop so far up sells the type it starts from the
    /// plain weapon of the type, taken for a shop weapon of the card's floor: one point
    /// of power above the floor's number.
    fn weapon(&mut self, card: &Gear, weapon: &GearWeapon, draft: &mut Draft) {
        open(&mut draft.world, "item", &card.name);
        let out = &mut draft.world;
        word(out, "rarity", card.rarity.name());
        word(out, "kind", "weapon");
        word(out, "weapon-type", &weapon.weapon_type);
        number(out, "attack", 14 + 8 * weapon.power);
        number(out, "per-plus", 4);
        number(out, "max-plus", 2 + 2 * weapon.power);
        number(out, "durability", weapon.durability);
        number(out, "buy-price", 0);
        number(out, "sell-price", 0);
        close(out);
        let of_type = || self.life.have.arms.iter().filter(|arm| arm.weapon_type == weapon.weapon_type);
        let Some(arm) = of_type().filter(|arm| arm.floor.is_some_and(|floor| floor <= card.floor)).max_by_key(|arm| arm.floor).or_else(|| of_type().find(|arm| arm.floor.is_none())) else {
            self.notes.push(format!("gear {}: the tree has no weapon of type {} to measure it against; it has no counterpart in a fight", card.id, weapon.weapon_type));
            return;
        };
        let shop = arm.rank.unwrap_or(i32::from(card.floor) + 1);
        let power = arm.power + 2 * (i32::try_from(weapon.power).unwrap_or(shop) - shop);
        let channel = match weapon.channel { Channel::Slash => "slash", Channel::Pierce => "pierce", Channel::Blunt => "blunt" };
        if !draft.battle.is_empty() { draft.battle.push('\n'); }
        let _ = writeln!(draft.battle, "equipment {:?} slot=\"main-hand\" integrity={} encumbrance={}{} mirrors-item={:?} {{", card.id, weapon.durability, weapon.encumbrance, if arm.parries { " tags=\"able-to-parry\"" } else { "" }, card.name);
        let _ = writeln!(draft.battle, "    weapon family={:?} power={power} channel={channel:?} penetration={} reach={} hands={} block={}", weapon.weapon_type, weapon.penetration, arm.reach, arm.hands, arm.block);
        if weapon.accuracy != 0 { let _ = writeln!(draft.battle, "    modifier stat=\"accuracy\" kind=\"flat\" amount={}", weapon.accuracy); }
        draft.battle.push_str("}\n");
        let _ = writeln!(draft.text, "term \"equipment\" {:?} {:?}", card.id, card.name);
    }

    /// A made piece of armor, by the rules every imported armor follows: the world's
    /// defense is three times its best protection, it covers the part its slot names by
    /// its coverage, and its class says how deep in the layers it lies.
    fn armor(&mut self, card: &Gear, armor: &GearArmor, draft: &mut Draft) {
        let best = [armor.protection.slash, armor.protection.pierce, armor.protection.blunt].into_iter().max().unwrap_or(0);
        let (slot, covers) = match armor.slot { ArmorSlot::Head => ("head", "head"), ArmorSlot::Torso => ("torso", "torso"), ArmorSlot::Arms => ("arms", "arm"), ArmorSlot::Legs => ("legs", "leg") };
        if !self.life.exists(&card.id) {
            open(&mut draft.world,"item",&card.name);
            word(&mut draft.world,"rarity",card.rarity.name());
            word(&mut draft.world,"kind","armor");
            word(&mut draft.world,"armor-slot",slot);
            number(&mut draft.world,"defense",3*best);
            number(&mut draft.world,"durability",armor.durability);
            number(&mut draft.world,"buy-price",0);
            number(&mut draft.world,"sell-price",0);
            close(&mut draft.world);
        }
        let layer = match armor.class { ArmorClass::Cloth | ArmorClass::Leather => 1, ArmorClass::Mail | ArmorClass::Scale => 2, ArmorClass::Plate => 3 };
        if !draft.battle.is_empty() { draft.battle.push('\n'); }
        let _ = write!(draft.battle, "equipment {:?} slot={slot:?} integrity={} encumbrance={} mirrors-item={:?} {{\n    armor layer={layer} {{\n        covers {covers:?} {}\n", card.id, armor.durability.max(1), armor.encumbrance, card.name, armor.coverage);
        for (name, value) in [("slash", armor.protection.slash), ("pierce", armor.protection.pierce), ("blunt", armor.protection.blunt), ("fire", armor.protection.fire)] {
            if value > 0 { let _ = writeln!(draft.battle, "        protection {name:?} {value}"); }
        }
        draft.battle.push_str("    }\n}\n");
        let _ = writeln!(draft.text, "term \"equipment\" {:?} {:?}", card.id, card.name);
    }

    fn gear(&mut self, card: &Gear, draft: &mut Draft) {
        match (&card.weapon, &card.armor) {
            (Some(weapon), None) => self.weapon(card, weapon, draft),
            (None, Some(armor)) => self.armor(card, armor, draft),
            _ => self.notes.push(format!("gear {}: is neither one weapon nor one piece of armor and is left out", card.id)),
        }
        self.recipe_for(&card.id, &mut draft.world);
    }

    fn tool(&mut self, card: &Tool, out: &mut String) {
        self.item(out, Thing { id: &card.id, name: &card.name, rarity: &card.rarity, kind: "tool", fields: &[], price: 0, sells: 0 });
        open(out, "tool", &card.name);
        word(out, "kind", "rod");
        number(out, "grade-shift", card.grade_shift);
        for fish in &card.opens { let name = self.named(&[Kind::Fish], fish, &format!("tool {}", card.id)); word(out, "opens", &name); }
        close(out);
        self.recipe_for(&card.id, out);
    }

    /// A furnishing is as rare as the recipe that makes it says.
    fn furnishing(&mut self, card: &Furnishing, out: &mut String) {
        let tier = self.life.cards().find_map(|other| match other { Card::Recipe(recipe) if recipe.makes == card.id => Some(recipe.tier.clone()), _ => None }).unwrap_or_else(|| "common".to_owned());
        self.item(out, Thing { id: &card.id, name: &card.name, rarity: &tier, kind: "furnishing", fields: &[], price: 0, sells: 0 });
        open(out, "furnishing", &card.name);
        word(out, "kind", &card.kind);
        number(out, "comfort", card.comfort);
        close(out);
        self.recipe_for(&card.id, out);
    }

    fn recipe(&mut self, card: &'a Recipe, out: &mut String) {
        if !self.written.insert(&card.id) { return; }
        let by = format!("recipe {}", card.id);
        open(out, "recipe", &card.id);
        word(out, "craft", &card.craft);
        word(out, "station", &card.station);
        word(out, "tier", &card.tier);
        if PARTS.contains(&card.makes.as_str()) { let _ = writeln!(out, "    makes-part {:?} qty={}", card.makes, card.makes_qty); }
        else { let _ = writeln!(out, "    makes {:?} qty={}", self.named(&[Kind::Gear, Kind::Tool, Kind::Furnishing], &card.makes, &by), card.makes_qty); }
        number(out, "difficulty", card.difficulty);
        number(out, "minutes", card.minutes);
        for fuel in &card.fuel { let _ = writeln!(out, "    fuel {:?} {}", fuel.stock, fuel.amount); }
        for part in &card.parts { let _ = writeln!(out, "    part {:?} {}", part.id, part.qty); }
        for key in &card.keys { let _ = writeln!(out, "    key {:?} {}", self.named(&[Kind::Key], &key.id, &by), key.qty); }
        self.in_book(&card.id, out);
        close(out);
    }

    /// A book is as rare as the rarest thing it teaches, and a book of facts is common.
    fn book(&mut self, card: &Book, out: &mut String) {
        let by = format!("book {}", card.id);
        let taught = |id: &str| self.life.cards().find_map(|other| match other {
            Card::Recipe(recipe) if recipe.id == id => Some(rank(&recipe.tier)), Card::Dish(dish) if dish.id == id => Some(rank(&dish.rarity)), Card::Drink(drink) if drink.id == id => Some(rank(&drink.rarity)), _ => None,
        });
        let rarity = RANKS[card.teaches.iter().filter_map(|id| taught(id)).max().unwrap_or(1).max(1)];
        let price = card.price.unwrap_or(0);
        self.item(out, Thing { id: &card.id, name: &card.title, rarity, kind: "book", fields: &[], price, sells: resale(price) });
        open(out, "book", &card.title);
        if let Some(craft) = &card.craft { word(out, "craft", craft); }
        for taught in &card.teaches { word(out, "teaches", taught); }
        for fact in &card.facts { word(out, "fact", fact); }
        number(out, "min-proficiency", card.min_proficiency);
        self.from(out, &card.source, &by);
        if let Some(copies) = card.copies { number(out, "copies", copies); }
        if let Some(price) = card.price { number(out, "price", price); }
        close(out);
    }

    fn chest(&mut self, card: &Chest, out: &mut String) {
        let by = format!("chest {}", card.id);
        open(out, "chest", &card.id);
        let zone = self.zone(&card.zone, &by);
        word(out, "location", &zone);
        word(out, "describe", &card.describe);
        number(out, "searching-min", card.searching_min);
        if let Some(book) = &card.loot.book { let name = self.named(&[Kind::Book], book, &by); word(out, "book", &name); }
        if let Some(key) = &card.loot.key { let name = self.named(&[Kind::Key], key, &by); word(out, "key", &name); }
        if let Some(gear) = &card.loot.gear { let name = self.named(&[Kind::Gear], gear, &by); word(out, "gear", &name); }
        number(out, "col", card.loot.col);
        close(out);
    }

    fn dwelling(&mut self, card: &Dwelling, out: &mut String) {
        open(out, "dwelling", &card.name);
        let zone = self.zone(&card.zone, &format!("dwelling {}", card.id));
        word(out, "location", &zone);
        word(out, "rung", match card.rung { Tenure::LetRoom => "let-room", Tenure::Lease => "lease", Tenure::Deed => "deed" });
        if let Some(rent) = card.rent_weekly { number(out, "rent-weekly", rent); }
        if let Some(price) = card.price { number(out, "price", price); }
        number(out, "beds", card.beds);
        number(out, "comfort", card.comfort);
        for feature in &card.features { word(out, "feature", feature); }
        number(out, "furnish-slots", card.furnish_slots);
        word(out, "describe", &card.describe);
        word(out, "drawback", &card.drawback);
        close(out);
    }

    fn vista(&mut self, card: &Vista, out: &mut String) {
        open(out, "vista", &card.name);
        let zone = self.zone(&card.zone, &format!("vista {}", card.id));
        word(out, "location", &zone);
        word(out, "describe", &card.describe);
        word(out, "best-at", &card.best_at);
        close(out);
    }

    fn floor_life(&mut self, card: &FloorLife, out: &mut String) {
        open(out, "floor-life", &card.floor.to_string());
        for weather in &card.weather { let _ = writeln!(out, "    weather {:?} {}", weather.kind, weather.weight); }
        word(out, "weather-note", &card.weather_note);
        if let Some(scarce) = &card.scarce { word(out, "scarce", scarce); }
        for key in &card.tempering_keys { let name = self.named(&[Kind::Key], key, &format!("floor-life {}", card.floor)); word(out, "tempering-key", &name); }
        close(out);
    }

    fn town(&mut self, card: &Town, out: &mut String) {
        let by = format!("town {}", card.zone);
        let zone = self.zone(&card.zone, &by);
        open(out, "town", &zone);
        word(out, "tavern", &card.tavern);
        word(out, "describe", &card.describe);
        let dish = self.named(&[Kind::Dish], &card.house_dish, &by);
        word(out, "house-dish", &dish);
        let drink = self.named(&[Kind::Drink], &card.house_drink, &by);
        word(out, "house-drink", &drink);
        if let Some(fee) = card.bathhouse_fee { number(out, "bathhouse-fee", fee); }
        if card.has_brewhouse { out.push_str("    brewhouse #true\n"); }
        number(out, "kitchen-fee", card.kitchen_fee);
        if let Some(day) = card.market_day { number(out, "market-day", day); }
        for lacked in &card.grocer_lacks { let name = self.named(&[Kind::Ingredient], lacked, &by); word(out, "grocer-lacks", &name); }
        close(out);
    }

    fn errand(&mut self, card: &Errand, out: &mut String) {
        let by = format!("errand {}", card.id);
        open(out, "errand", &card.id);
        word(out, "title", &card.name);
        let zone = self.zone(&card.giver, &by);
        word(out, "giver", &zone);
        word(out, "summary", &card.summary);
        for need in &card.needs { let _ = writeln!(out, "    needs {:?} {}", self.named(&[Kind::Material, Kind::Ingredient, Kind::Fish, Kind::Key], &need.id, &by), need.qty); }
        if let Some(book) = &card.reward.book { let name = self.named(&[Kind::Book], book, &by); word(out, "reward-book", &name); }
        if let Some(ingredient) = &card.reward.ingredient { let name = self.named(&[Kind::Ingredient], ingredient, &by); word(out, "reward-ingredient", &name); }
        if let Some(key) = &card.reward.key { let name = self.named(&[Kind::Key], key, &by); word(out, "reward-key", &name); }
        if card.reward.col > 0 { number(out, "reward-col", card.reward.col); }
        close(out);
    }

    fn feast_day(&mut self, card: &FeastDay, out: &mut String) {
        open(out, "feast-day", &card.id);
        word(out, "title", &card.name);
        number(out, "day-of-year", card.day_of_year);
        word(out, "describe", &card.describe);
        let served = self.named(&[Kind::Dish, Kind::Drink], &card.served, &format!("feast-day {}", card.id));
        word(out, "served", &served);
        close(out);
    }

    /// The counters of a floor's towns. Each town's tavern sells what every tavern does
<<<<<<< HEAD
    /// (the drinks of no floor that have a price, but for draughts and for what a feast day
    /// is kept with) and its own house drink; no shop sells a cooked dish. Each
||||||| parent of 8b985760 (Preserve authored cooking on reimport and qualify the merged battle review)
    /// (the dishes and drinks of no floor that have a price, but for draughts and for
    /// what a feast day is kept with) and its own house dish and house drink. Each
=======
    /// (the drinks of no floor, but for draughts and for what a feast day is kept with)
    /// and its own house drink. Dishes are made by cooks, never stocked by vendors. Each
>>>>>>> 8b985760 (Preserve authored cooking on reimport and qualify the merged battle review)
    /// town's grocer sells every staple the town does not lack, and every book that is
    /// sold everywhere. What a card says one vendor sells goes on that vendor's shelf.
    fn shops(&mut self, out: &mut String) {
        let life = self.life;
        let towns: Vec<&Town> = self.cards.iter().filter_map(|card| match card { Card::Town(town) => Some(town), _ => None }).collect();
        if towns.is_empty() { return; }
        let shared = life.of(None);
        let feast: BTreeSet<&str> = shared.iter().filter_map(|card| match card { Card::FeastDay(day) => Some(day.served.as_str()), _ => None }).collect();
        let fare: Vec<(String, u32)> = shared.iter().filter_map(|card| match card {
            Card::Drink(drink) if !feast.contains(drink.id.as_str()) && drink.kind != DrinkKind::Draught => Some((drink.name.clone(), drink.price)),
            _ => None,
        }).collect();
        let everywhere = Source { how: How::Shop, id: None };
        let staples: Vec<&Ingredient> = shared.iter().filter_map(|card| match card { Card::Ingredient(card) if card.from == everywhere => Some(card), _ => None }).collect();
        let primers: Vec<(String, u32)> = shared.iter().filter_map(|card| match card { Card::Book(book) if book.source == everywhere => book.price.map(|price| (book.title.clone(), price)), _ => None }).collect();
        for town in &towns {
            let by = format!("town {}", town.zone);
            let zone = self.zone(&town.zone, &by);
            open(out, "vendor", &format!("{}-tavern", town.zone));
            word(out, "location", &zone);
            out.push_str("    smith #false\n");
            for (name, price) in &fare { let _ = writeln!(out, "    stock {name:?} price={price}"); }
<<<<<<< HEAD
            // A house dish is cooked by a person and never stocked; only the house drink is sold.
            let id = &town.house_drink;
            match life.cards().find_map(|card| match card { Card::Drink(drink) if drink.id == *id => Some(drink.price), _ => None }) {
                Some(price) => { let _ = writeln!(out, "    stock {:?} price={price}", self.named(&[Kind::Drink], id, &by)); }
                None => self.notes.push(format!("{by}: its house drink `{id}` has no price, so its tavern does not sell it")),
||||||| parent of 8b985760 (Preserve authored cooking on reimport and qualify the merged battle review)
            let house: [(Kind, &str); 2] = [(Kind::Dish, &town.house_dish), (Kind::Drink, &town.house_drink)];
            for (kind, id) in house {
                let price = life.cards().find_map(|card| match card { Card::Dish(dish) if kind == Kind::Dish && dish.id == id => dish.price, Card::Drink(drink) if kind == Kind::Drink && drink.id == id => Some(drink.price), _ => None });
                match price {
                    Some(price) => { let _ = writeln!(out, "    stock {:?} price={price}", self.named(&[kind], id, &by)); }
                    None => self.notes.push(format!("{by}: its house {} `{id}` has no price, so its tavern does not sell it", kind.name())),
                }
=======
            let id=&town.house_drink;
            let price=life.cards().find_map(|card|match card {Card::Drink(drink) if drink.id==*id=>Some(drink.price),_=>None});
            match price {
                Some(price)=>{let _=writeln!(out,"    stock {:?} price={price}",self.named(&[Kind::Drink],id,&by));}
                None=>self.notes.push(format!("{by}: its house drink `{id}` has no price, so its tavern does not sell it")),
>>>>>>> 8b985760 (Preserve authored cooking on reimport and qualify the merged battle review)
            }
            self.notes.push(format!("{by}: its house dish `{}` remains a cooking recipe and town speciality, not vendor stock",town.house_dish));
            close(out);
            open(out, "vendor", &format!("{}-grocer", town.zone));
            word(out, "location", &zone);
            out.push_str("    smith #false\n");
            for staple in staples.iter().filter(|staple| !town.grocer_lacks.contains(&staple.id)) { let _ = writeln!(out, "    stock {:?} price={}", staple.name, staple.price); }
            for (title, price) in &primers { let _ = writeln!(out, "    stock {title:?} price={price}"); }
            close(out);
        }
        // What one vendor is said to sell, in the order the tree's vendors are written.
        let named = |source: &Source, vendor: &str| source.how == How::Shop && source.id.as_deref() == Some(vendor);
        for shop in &life.have.shops {
            let shelf: Vec<(String, u32)> = self.cards.iter().filter_map(|card| match card {
                Card::Ingredient(card) if named(&card.from, &shop.id) => Some((card.name.clone(), card.price)),
                Card::Book(book) if named(&book.source, &shop.id) => book.price.map(|price| (book.title.clone(), price)),
                _ => None,
            }).collect();
            if shelf.is_empty() { continue; }
            open(out, "shelf", &shop.name);
            for (name, price) in &shelf { let _ = writeln!(out, "    stock {name:?} price={price}"); }
            close(out);
        }
    }
}

/// A drink's card does not say how long it takes to make. A cup made in a kitchen takes
/// ten minutes; a brew or a still's run takes an hour of work before it stands.
fn brewing_minutes(station: Brewing) -> u32 { match station { Brewing::Kitchen => 10, Brewing::Still | Brewing::Cellar => 60 } }

/// Writes the things of the pack: those of no floor, then each floor's.
pub(crate) fn import(life: &Life<'_>, files: &mut Vec<Written>, notes: &mut Vec<String>) {
    let floors: BTreeSet<Option<u8>> = life.parts.iter().map(|part| crate::life_check::floor_of(&part.part)).collect();
    for floor in floors {
        let mut goods = Goods { life, cards: life.of(floor), written: BTreeSet::new(), notes: &mut *notes };
        let (mut waters, mut larder, mut dishes, mut drinks, mut workshop) = (Draft::default(), Draft::default(), Draft::default(), Draft::default(), Draft::default());
        let (mut parts, mut library, mut dwellings, mut town, mut calendar) = (Draft::default(), Draft::default(), Draft::default(), Draft::default(), Draft::default());
        // A thing is written before what refers to it, so a file reads downward: a fish
        // before its water, an ingredient before a dish, a book before its chest.
        for card in goods.cards.clone() {
            match card {
                Card::Ingredient(card) => goods.ingredient(card, &mut larder.world),
                Card::Fish(card) => goods.fish(card, &mut waters.world),
                Card::Material(card) => goods.material(card, &mut workshop.world),
                Card::Key(card) => goods.key(card, &mut workshop.world),
                Card::Tool(card) => goods.tool(card, &mut workshop.world),
                Card::Gear(card) => goods.gear(card, &mut workshop),
                Card::Furnishing(card) => goods.furnishing(card, &mut workshop.world),
                Card::Book(card) => goods.book(card, &mut library.world),
                Card::Dwelling(card) => goods.dwelling(card, &mut dwellings.world),
                Card::FloorLife(card) => goods.floor_life(card, &mut town.world),
                Card::FeastDay(card) => goods.feast_day(card, &mut calendar.world),
                _ => {}
            }
        }
        for card in goods.cards.clone() {
            match card {
                Card::Water(card) => goods.water(card, &mut waters.world),
                Card::Dish(card) => goods.dish(card, if floor.is_some() { &mut larder.world } else { &mut dishes.world }),
                Card::Drink(card) => goods.drink(card, if floor.is_some() { &mut larder } else { &mut drinks }),
                // What is left of the recipes: the made parts, and what makes a thing the tree already had.
                Card::Recipe(card) => goods.recipe(card, if floor.is_none() && PARTS.contains(&card.makes.as_str()) { &mut parts.world } else { &mut workshop.world }),
                Card::Chest(card) => goods.chest(card, &mut library.world),
                Card::Town(card) => goods.town(card, &mut town.world),
                Card::Vista(card) => goods.vista(card, &mut town.world),
                Card::Errand(card) => goods.errand(card, &mut town.world),
                _ => {}
            }
        }
        goods.shops(&mut town.world);
        let written = match floor {
            Some(number) => {
                let at = |file: &str| format!("floors/{number}/{file}");
                vec![
                    waters.file(at(WATERS), &format!("The fish of floor {number} and the waters they are caught in.")),
                    larder.file(at(LARDER), &format!("What floor {number} adds to the larder: its meat, forage and bait, and its dishes and drinks with how each is made.")),
                    workshop.file(at(WORKSHOP), &format!("What is made on floor {number}: what its drops are worth as stock, its keys, and its made gear, rods and furniture with the recipe for each.")),
                    library.file(at(LIBRARY), &format!("The books of floor {number} and the chests it hides.")),
                    dwellings.file(at(DWELLINGS), &format!("The rooms, houses and shops of floor {number} that can be lived in.")),
                    town.file(at(TOWN), &format!("The life of floor {number}: its weather, what each town has, its views and errands, and who sells what.")),
                ]
            }
            None => vec![
                larder.file(SHARED_FILES[0].to_owned(), "The staples: what every grocer has, floor after floor."),
                dishes.file(SHARED_FILES[1].to_owned(), "The dishes of no floor: plain fare, attempts at the food of home, and what the feast days are kept with, each with how it is cooked."),
                drinks.file(SHARED_FILES[2].to_owned(), "The drinks of no floor, each with how it is made."),
                workshop.file(SHARED_FILES[3].to_owned(), "The furnishings anyone can make, each with its recipe."),
                parts.file(SHARED_FILES[4].to_owned(), "The made parts one craft makes for another: hafts, grips, fittings, casks and pots."),
                library.file(SHARED_FILES[5].to_owned(), "The primers: the books of plain recipes and plain facts that are sold everywhere."),
                calendar.file(SHARED_FILES[6].to_owned(), "The days of the year people keep."),
            ],
        };
        files.extend(written.into_iter().flatten());
    }
    let has = |kind: Kind| life.cards().any(|card| card.kind() == kind);
    if [Kind::Ingredient, Kind::Fish, Kind::Dish, Kind::Drink, Kind::Key, Kind::Tool, Kind::Furnishing, Kind::Book].into_iter().any(has) {
        notes.push("descriptions: what a card says of an ingredient, a fish, a dish, a drink, a key, a tool, a furnishing or a book is not imported; the world pack holds no description of an item, and the codex pack's are written from the floor's book".to_owned());
    }
    if [Kind::Ingredient, Kind::Fish, Kind::Dish, Kind::Drink, Kind::Key, Kind::Gear, Kind::Tool, Kind::Furnishing, Kind::Book].into_iter().any(has) {
        notes.push("items: one whose card gives a price costs that and sells back for a quarter of it, and a fish sells for the whole of its price; one whose card gives none (a key, made gear, a rod, a furnishing, a book no shop sells, a dish no tavern serves) is written with no price".to_owned());
    }
    if has(Kind::Drink) { notes.push("drink cards say no minutes: a cup made in a kitchen is written at 10 minutes, and a brew or a still's run at 60 minutes of work before it stands".to_owned()); }
    if has(Kind::Gear) { notes.push("gear: a made weapon's attack is 14 and 8 more for each point of its card's power, and it tempers two steps for each point and two more; in a fight it starts from the dearest weapon of its type a shop of its floor sells, or of the nearest floor below that sells one (the plain weapon of the type where none does), and has two points of power more for each point above that weapon's own; made armor follows the rules every imported armor does".to_owned()); }
    if has(Kind::Town) { notes.push("towns: each town's tavern is a vendor selling the dishes and drinks of no floor that have a price (no draughts, and nothing a feast day is kept with) and its house dish and house drink; each town's grocer sells every staple the town does not lack and every book sold everywhere; an ingredient or a book whose card names one vendor goes on that vendor's shelf; no tool is sold, since no tool's card says a shop sells it".to_owned()); }
}

#[cfg(test)]
mod armor_slot_tests {
    use super::*;

    #[test]
    fn imported_armor_slots_from_life_cards_survive_pack_loading_and_match_battle() {
        let have=crate::cards::Inventory::default();let life=Life {parts:&[],have:&have};
        let mut notes=Vec::new();let mut goods=Goods {life:&life,cards:Vec::new(),written:BTreeSet::new(),notes:&mut notes};
        let mut draft=Draft::default();let mut expected=Vec::new();
        for (slot,world_slot) in [(ArmorSlot::Head,a2_content::ArmorSlot::Head),(ArmorSlot::Torso,a2_content::ArmorSlot::Torso),(ArmorSlot::Arms,a2_content::ArmorSlot::Arms),(ArmorSlot::Legs,a2_content::ArmorSlot::Legs)] {
            let armor=GearArmor {slot,class:ArmorClass::Mail,protection:crate::life::Protection {slash:6,pierce:3,blunt:3,fire:1},coverage:800,encumbrance:1,durability:100};
            let card=Gear {id:format!("imported-life-{}",world_slot.name()),name:format!("Imported life {}",world_slot.name()),floor:1,rarity:crate::life::Rank::Uncommon,describe:String::new(),weapon:None,armor:Some(armor.clone())};
            goods.armor(&card,&armor,&mut draft);expected.push((card.name,world_slot));
        }
        crate::import::tests::check_imported_armor_slots("life-armor-slots",draft.file("unused.kdl".into(),"Imported armor").unwrap(),&expected);
    }
}
