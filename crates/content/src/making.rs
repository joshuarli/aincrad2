//! What the tables say about making that a resolver and a decision both ask: which
//! recipe tempers a weapon, where a station stands for anyone, what an item feeds or is
//! a food of, and how good a thing a given hand can make.

use a2_base::fixed::mul_div;
use a2_base::ids::{ItemKindId, LocationId, RecipeId};
use crate::{Content, FoodGroup, ItemKind, ItemRarity, Made, RecipeDef, Station, StationPlace};

/// Where what a recipe makes is kept once it is made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Output {
    /// One thing with a grade and a maker: gear, a tool, a furnishing, a made limb.
    Unique(ItemKindId),
    /// Counted at a grade with what is carried: a dish, a drink, an ingredient, a remedy
    /// or a field tool.
    Graded(ItemKindId),
    Part(a2_base::Part),
    Tempering { plus: u8 },
}

impl Content {
    /// The recipe that tempers a weapon to `plus`.
    pub fn tempering(&self, plus: u8) -> Option<&RecipeDef> {
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(found) = self.runtime.tempering_at(plus, self.recipes.len()) && found.is_none_or(|at| matches!(self.recipes[at].makes, Made::Tempering { plus: to, .. } if to == plus)) {
            return found.map(|at| &self.recipes[at]);
        }
        self.recipes.iter().find(|recipe| matches!(recipe.makes, Made::Tempering { plus: to, .. } if to == plus))
    }
    /// The food group an edible ingredient or fish counts as when a recipe asks for any of one.
    pub fn food_group(&self, item: ItemKindId) -> Option<FoodGroup> {
        if let Some(group) = self.runtime.food_group_of(item, self.ingredients.len(), self.fish.len()) { return group; }
        if let Some(def)=self.ingredients.iter().find(|def|def.item==item) {return def.group;}
        (self.items.get(item.index()).is_some_and(|def| def.kind == ItemKind::Ingredient)
            && self.fish.iter().any(|def| def.item == item)).then_some(FoodGroup::Fish)
    }
    /// What eating the item raw may bring on, if it may bring anything.
    pub fn hazard(&self, item: ItemKindId) -> Option<&crate::HazardDef> {
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(found)=self.runtime.hazard_position(item,self.items.len())&&found.is_none_or(|at|self.hazards.get(at).is_some_and(|hazard|hazard.item==item)) {
            return found.map(|at|&self.hazards[at]);
        }
        self.hazards.iter().find(|def| def.item == item)
    }
    /// The harmful double an item is, or is a dish of, if it is either.
    pub fn double_of(&self, item: ItemKindId) -> Option<&crate::LookAlikeDef> {
        let is_it = |double: &&crate::LookAlikeDef| double.item == item || double.cooked_dish() == Some(item);
        let found = |at: usize| self.countryside.finds.get(at).and_then(|find| find.lookalike.as_ref()).filter(is_it);
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(at) = self.runtime.double_position(item, self.items.len()) && at.is_none_or(|at| found(at).is_some()) { return at.and_then(found); }
        self.countryside.finds.iter().filter_map(|find| find.lookalike.as_ref()).find(is_it)
    }
    /// The chance, in permille, that a serving of the item eaten raw brings on its hazard.
    pub fn hazard_chance(&self, hazard: &crate::HazardDef) -> u16 { hazard.chance.unwrap_or_else(|| self.fare.as_ref().map_or(0, |fare| fare.raw_risk)) }
    /// Whether a recipe performs a preparation step.
    pub fn performs(&self, recipe: RecipeId, step: crate::Preparation) -> bool {
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(performed)=self.runtime.recipe_performs(recipe,step,self.recipes.len()) {return performed;}
        self.recipe_steps.iter().any(|row| row.recipe == recipe && row.step == step)
    }
    /// Whether an item has a poisonous look-alike that cooking does not make safe.
    fn poisonous_lookalike(&self, item: ItemKindId) -> bool {
        if let Some(poisonous)=self.runtime.poisonous_lookalike(item,self.items.len()) {return poisonous;}
        self.countryside.finds.iter().any(|find|find.lookalike.as_ref().is_some_and(|double|double.item==item&&matches!(double.outcome,crate::LookAlikeOutcome::Poisonous)))
    }
    /// Whether an ingredient may be put into a recipe at all: a preparation hazard needs its
    /// step, and a poisonous look-alike is left out of anything swallowed.
    pub fn sound_in(&self, recipe: RecipeId, item: ItemKindId) -> bool {
        if !self.made_to_swallow(recipe) {return true;}
        if self.poisonous_lookalike(item) {return false;}
        let Some(step) = self.hazard(item).and_then(|hazard| hazard.prepare) else { return true };
        self.performs(recipe, step)
    }
    /// Whether a recipe makes something to be eaten or drunk, which is what a hazard in an
    /// ingredient matters to: a net woven of shoots or a salve is not swallowed.
    pub fn made_to_swallow(&self, recipe: RecipeId) -> bool {
        self.recipes.get(recipe.index()).is_some_and(|def| matches!(def.makes, Made::Item(kind) if self.items.get(kind.index()).is_some_and(|item| matches!(item.kind, ItemKind::Food | ItemKind::Drink))))
    }
    /// What an hour at a station nobody owns costs at a place, if the place has one.
    /// A kitchen serves for a campfire wherever there is a kitchen.
    pub fn public_station(&self, location: LocationId, station: Station) -> Option<u32> {
        let town = self.town(location);
        let offered = |wanted: Station| self.crafting.stations.iter().find(|rule| rule.station == wanted && match rule.place {
            StationPlace::Town => town.is_some(),
            StationPlace::Brewhouse => town.is_some_and(|town| town.brewhouse),
            StationPlace::Wild => town.is_none(),
        }).map(|rule| rule.fee.map_or_else(|| town.map_or(0, |town| u32::from(town.kitchen_fee)), u32::from));
        offered(station).or_else(|| if station == Station::Campfire { offered(Station::Kitchen) } else { None })
    }
    /// The dish an item is, if it is one.
    pub fn dish(&self, item: ItemKindId) -> Option<&crate::DishDef> {
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(found) = self.runtime.dish_position(item) && self.runtime.dish_table_len() == Some(self.items.len()) && found.is_none_or(|at| self.dishes.get(at).is_some_and(|dish| dish.item == item)) {
            return found.map(|at| &self.dishes[at]);
        }
        self.dishes.iter().find(|dish| dish.item == item)
    }
    /// Whether an item is a dish cooked to be eaten at the sitting it was made for: a food
    /// that neither keeps nor is the genuine dish of someone's home, which is only found.
    pub fn cooked_dish(&self, item: ItemKindId) -> bool {
        self.items.get(item.index()).is_some_and(|def| def.kind == ItemKind::Food) && self.dish(item).is_some_and(|dish| !dish.keeps && !dish.genuine)
    }
    /// Whether an item is a dish that keeps, so that it travels.
    pub fn nonperishable(&self, item: ItemKindId) -> bool {
        self.items.get(item.index()).is_some_and(|def| def.kind == ItemKind::Food) && self.dish(item).is_some_and(|dish| dish.keeps)
    }
    /// Whether a recipe makes a dish of the kind asked for: cooked to be eaten at once, or that keeps.
    pub fn makes_dish(&self, recipe: &RecipeDef, keeps: bool) -> bool {
        matches!(self.output(recipe), Some(Output::Graded(kind)) if self.items[kind.index()].kind == ItemKind::Food && !self.dish(kind).is_none_or(|dish| dish.genuine) && self.nonperishable(kind) == keeps)
    }
    /// Whether a recipe is plain fare, which anyone who has what it asks for and a fire to
    /// cook it at may make without the craft slotted: a dish that is the craft's own trade
    /// (no book teaches it), of the common tier or below, and no harder than the pack's
    /// plain difficulty. It stands for a day's work, not a batch left to stand.
    pub fn plain_fare(&self, recipe: &RecipeDef) -> bool {
        let Some(fare) = self.fare.as_ref() else { return false; };
        matches!(recipe.makes, Made::Item(kind) if self.items[kind.index()].kind == ItemKind::Food && self.dish(kind).is_some_and(|dish| !dish.genuine))
            && matches!(recipe.station, Station::Kitchen | Station::Campfire) && recipe.batch_days == 0
            && recipe.tier <= ItemRarity::Common && recipe.difficulty <= fare.plain_difficulty && self.trade_recipe(recipe)
    }
    /// Whether a cooked meal may be eaten at a place: there is a long table by the public
    /// kitchen of a town, a table in a home, or a fire in the open, as the pack's seats say.
    pub fn seat_at(&self, location: LocationId) -> bool {
        let Some(fare) = self.fare.as_ref() else { return true; };
        fare.seats.iter().any(|seat| match seat {
            crate::SeatPlace::Town => self.town(location).is_some(),
            crate::SeatPlace::Home => self.dwellings.iter().any(|dwelling| dwelling.location == location),
            crate::SeatPlace::Wild => self.town(location).is_none(),
        })
    }
    /// Whether a recipe is one a household cooks and may hand down to its own: a dish cooked to be
    /// eaten at once, at a kitchen or a campfire, standing no days, of common tier or below, and not
    /// already plain fare, which needs no handing down.
    pub fn home_recipe(&self, recipe: &RecipeDef) -> bool {
        matches!(recipe.makes, Made::Item(kind) if self.cooked_dish(kind))
            && matches!(recipe.station, Station::Kitchen | Station::Campfire) && recipe.batch_days == 0
            && recipe.tier <= ItemRarity::Common && !self.plain_fare(recipe)
    }
    /// Whether a meal eaten at a place may be a comfort: a town's table, under a roof among
    /// people, and not a fire in the open.
    pub fn comfort_table(&self, location: LocationId) -> bool { self.town(location).is_some() }
    /// The nerve responses a dish soothes, by their marks, with what each eases.
    pub fn soothes(&self, dish: ItemKindId) -> impl Iterator<Item = &crate::SoothingDef> + '_ { self.soothing.iter().filter(move |row| row.dish == dish) }
    /// Where what a recipe makes is kept, or nothing for a thing that is never made.
    pub fn output(&self, recipe: &RecipeDef) -> Option<Output> {
        Some(match recipe.makes {
            Made::Part(part) => Output::Part(part),
            Made::Tempering { plus, .. } => Output::Tempering { plus },
            Made::Item(kind) => match self.items[kind.index()].kind {
                ItemKind::Weapon | ItemKind::Armor | ItemKind::Tool | ItemKind::Furnishing | ItemKind::Prosthetic => Output::Unique(kind),
                ItemKind::Food | ItemKind::Drink | ItemKind::Ingredient | ItemKind::Consumable => Output::Graded(kind),
                ItemKind::Keepsake | ItemKind::Material | ItemKind::Key | ItemKind::Page | ItemKind::Guide | ItemKind::Book | ItemKind::Seed => return None,
            },
        })
    }
    /// Whether a recipe is the craft's own trade, known to whoever has the craft slotted:
    /// one that no book teaches. Tempering, a made limb and the plainest things of each
    /// craft are.
    #[inline]
    pub fn trade_recipe(&self, recipe: &RecipeDef) -> bool { !self.books.iter().any(|book| book.teaches.contains(&recipe.id)) }
    /// Whether a recipe is work on a piece or for a person, which nobody does for stock:
    /// tempering a weapon, and making a limb for whoever is to wear it.
    pub fn bespoke(&self, recipe: &RecipeDef) -> bool {
        match recipe.makes { Made::Tempering { .. } => true, Made::Item(kind) => self.items[kind.index()].kind == ItemKind::Prosthetic, Made::Part(_) => false }
    }
    /// The recipe by which a bar mixes a drink to order, if the drink is one that is: a
    /// drink of the mixing craft made at once at a kitchen, with no cask, so it can be made
    /// across the counter while the drinker waits. What stands for days is stocked, never
    /// mixed to order.
    pub fn mixed_to_order(&self, kind: ItemKindId) -> Option<&RecipeDef> {
        if let Some(found)=self.runtime.mixed_to_order_recipe(kind,self.items.len())
            && found.is_none_or(|id| self.recipes.get(id.index()).is_some_and(|recipe| recipe.makes==Made::Item(kind))) {
            return found.map(|id| &self.recipes[id.index()]);
        }
        let mixing = self.runtime.skill(crate::runtime::SkillName::Mixing)?;
        if self.items.get(kind.index())?.kind != ItemKind::Drink { return None; }
        self.recipes.iter().find(|recipe| recipe.makes == Made::Item(kind) && recipe.craft == mixing && recipe.batch_days == 0 && !recipe.needs_cask && recipe.station == Station::Kitchen)
    }
    /// Whether a recipe asks, besides what it lists, for one of the keys tempering may
    /// ask for: every tempering that is rare work or better does.
    pub fn asks_tempering_key(&self, recipe: &RecipeDef) -> bool { matches!(recipe.makes, Made::Tempering { .. }) && recipe.tier >= ItemRarity::Rare }
    /// The keys tempering may ask for, ascending, each once.
    pub fn tempering_keys(&self) -> Vec<ItemKindId> {
        let mut keys: Vec<_> = self.floor_lives.iter().flat_map(|life| life.tempering_keys.iter().copied()).collect();
        keys.sort(); keys.dedup(); keys
    }
    /// The least of those keys that will do.
    pub fn least_tempering_key(&self, will_do: impl Fn(ItemKindId) -> bool) -> Option<ItemKindId> {
        self.floor_lives.iter().flat_map(|life| life.tempering_keys.iter().copied()).filter(|key| will_do(*key)).min()
    }
    /// How good a thing a hand of `proficiency` makes by a recipe of `difficulty`, before
    /// its inputs are counted: one grade, and one more for each step over the difficulty,
    /// shifted by where it is made and held to 1..=5.
    pub fn reach_grade(&self, proficiency: u16, difficulty: u16, shift: i8) -> u8 {
        let step = i64::from(self.crafting.grade_step);
        assert!(step > 0, "a pack that makes things says what a grade is worth");
        let reach = (1 + mul_div(i64::from(proficiency) - i64::from(difficulty), 1, step)).clamp(1, 5) + i64::from(shift);
        u8::try_from(reach.clamp(1, 5)).expect("a grade fits")
    }
    /// How far a piece may be tempered: what its kind allows, and one more for each
    /// grade it was made above plain.
    pub fn max_plus(&self, kind: ItemKindId, grade: u8) -> u16 { self.items[kind.index()].max_plus + u16::from(grade.saturating_sub(PLAIN)) }
    /// What a recipe makes, as a sentence names it: the thing, the part, or the plus a tempering gives.
    pub fn made_name(&self, recipe: &RecipeDef) -> String {
        match recipe.makes { Made::Item(kind) => self.items[kind.index()].name.clone(), Made::Part(part) => part.name().to_owned(), Made::Tempering { plus, .. } => format!("a +{plus} tempering") }
    }
    /// What a chronicle line says for `{recipe}` when the event's value names one.
    pub fn recipe_word(&self, value: i32) -> String {
        usize::try_from(value).ok().and_then(|id| self.recipes.get(id)).map_or_else(|| "something".to_owned(), |recipe| self.made_name(recipe))
    }
    /// The word a scale of grades has for one grade.
    pub fn grade_word(&self, scale: crate::runtime::ScaleName, grade: i32) -> &str { self.runtime.scale(scale).map_or("", |id| self.scales[id.index()].read(grade).1) }
}

/// The grade of an ordinary thing: what a shop sells and what quality is measured from.
pub const PLAIN: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CraftingDef, StationRule, TownDef};

    #[test]
    fn a_grade_is_one_and_one_more_for_each_step_over_the_difficulty_held_to_five() {
        let mut content = Content::empty("grades");
        content.crafting = CraftingDef { grade_step: 150, ..CraftingDef::default() };
        for (proficiency, difficulty, shift, grade) in [(0, 0, 0, 1), (149, 0, 0, 1), (150, 0, 0, 2), (300, 0, 0, 3), (600, 0, 0, 5), (1000, 0, 0, 5), (0, 520, 0, 1), (520, 520, 0, 1), (670, 520, 0, 2), (300, 0, 1, 4), (1000, 0, 1, 5), (0, 0, -1, 1), (450, 0, -2, 2)] {
            assert_eq!(content.reach_grade(proficiency, difficulty, shift), grade, "{proficiency} against {difficulty} shifted {shift}");
        }
    }

    #[test]
    fn a_station_nobody_owns_stands_where_its_rule_says() {
        let mut content = Content::empty("stations");
        let town = |location: u16, brewhouse| TownDef { location: LocationId(location), tavern: String::new(), describe: String::new(), house_dish: ItemKindId(0), house_drink: ItemKindId(0), bathhouse_fee: None, brewhouse, kitchen_fee: 6 + location, market_day: None, grocer_lacks: Vec::new(), rooms: 0 };
        content.towns = vec![town(0, false), town(1, true)];
        content.crafting.stations = vec![StationRule { station: Station::Forge, place: StationPlace::Town, fee: Some(10) }, StationRule { station: Station::Kitchen, place: StationPlace::Town, fee: None },
            StationRule { station: Station::Still, place: StationPlace::Brewhouse, fee: Some(12) }, StationRule { station: Station::Campfire, place: StationPlace::Wild, fee: None }];
        let at = |location: u16, station| content.public_station(LocationId(location), station);
        assert_eq!((at(0, Station::Forge), at(1, Station::Forge), at(2, Station::Forge)), (Some(10), Some(10), None));
        assert_eq!((at(0, Station::Kitchen), at(1, Station::Kitchen), at(2, Station::Kitchen)), (Some(6), Some(7), None), "a town says what its own kitchen costs");
        assert_eq!((at(0, Station::Still), at(1, Station::Still)), (None, Some(12)));
        assert_eq!((at(2, Station::Campfire), at(0, Station::Campfire)), (Some(0), Some(6)), "a fire is free outside a town, and in one a kitchen does its work");
        assert_eq!(at(0, Station::Loom), None);
    }

    #[test]
    fn a_key_fish_has_no_food_group() {
        let mut content = Content::empty("key-fish");
        content.items.push(crate::ItemKindDef { id: ItemKindId(0), name: "Key Fish".into(), kind: ItemKind::Key, rarity: ItemRarity::Epic,
            attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 0, sell_price: 0, weapon_type: None, armor_slot: None });
        content.fish.push(crate::FishDef { item: ItemKindId(0), named: true, strength: Some(950), lore: None });
        assert_eq!(content.food_group(ItemKindId(0)), None);
        content.resolve_runtime().unwrap();
        assert_eq!(content.food_group(ItemKindId(0)), None);
    }
}
