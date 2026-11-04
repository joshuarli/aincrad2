//! Bulk, keys, books and chests: what a town charges for a unit of each stock, the
//! numbers these run on, and how the tables keyed by an item are asked about one.

use a2_base::ids::*;
use a2_base::Stock;
use serde::{Deserialize, Serialize};
use crate::{BookDef, Content, ErrandDef, IngredientDef, KeyDef, MaterialDef, Origin};

/// What a town's shops charge for one unit of each stock in an ordinary week, in the
/// order of the stocks. A town without one neither buys nor sells bulk.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StockMarketDef { pub location:LocationId, pub prices:[u16;5] }

/// The numbers bulk, keys, books and chests run on. All zero in a pack that has none of
/// them.
///
/// A shop pays `1000 - stock_spread` permille of what it
/// charges for a unit, and its price moves by up to `stock_swing` permille either way
/// from week to week. `game_grades` are the shares, in permille, by which an ingredient
/// that falls from a creature is of each grade from 1 to 5. `third_slot_level` is the
/// level at which a third skill slot opens. `chest_notice` is the chance, in permille,
/// that a search of a place notices a chest that is there. A lesson takes
/// `lesson_minutes` and is offered to a stranger for `lesson_fee`; a loan is to be
/// returned within `loan_minutes`; an order for a key is due after `order_days` and
/// offers `order_markup` permille of what the key is priced at, and never less than
/// `order_offer` col for each: most keys are sold by no shop and have no price.
/// `book_resale` is the permille of a shop book's price that a reader asks of another
/// reader for it, and `purchase_share` the permille of what someone has to spare that
/// they will put into a book or into the bulk their next tempering lacks. Someone hunting
/// a key to order hunts `hunt_hours` at a time. `leaning` is the temperament, in permille,
/// past which an inclination decides what is done with a book. `errand_grade` is the
/// grade of what an errand pays for the pantry.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct MaterialsDef {
    pub stock_spread:u16, pub stock_swing:u16, pub game_grades:[u16;5],
    pub third_slot_level:u8, pub chest_notice:u16, pub lesson_minutes:u16, pub lesson_fee:u16, pub loan_minutes:u16,
    pub order_days:u8, pub order_markup:u16, pub order_offer:u16, pub book_resale:u16, pub purchase_share:u16, pub hunt_hours:u8, pub leaning:u16, pub errand_grade:u8,
    pub apprenticeship:ApprenticeshipDef,
}

/// What an apprenticeship runs on. A master asks `fee` a lesson, below a one-off
/// lesson's, for a term of `days`; no term is longer than `max_days`. A master's work
/// begun with the apprentice at hand takes `labour` permille less time, and a lesson
/// teaches the apprentice `lesson_gain` points of the skill, before their own learning
/// rate and the room left to learn, as far as the master's work can take anyone. A
/// term whose days run out with `graduation_lessons` lessons given is graduated, and a
/// master is known for their pupils once `pupils_for_name` have graduated. `crafts` are
/// the skills whose masters take apprentices of their own accord, ascending: the
/// arrangement itself serves any skill.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ApprenticeshipDef {
    pub fee:u16, pub days:u16, pub max_days:u16, pub labour:u16, pub lesson_gain:u16, pub graduation_lessons:u16, pub pupils_for_name:u16, pub crafts:Vec<a2_base::ids::SkillId>,
}

/// What a need for some count of an item comes to: so much of a stock, where the item
/// is bulk, and otherwise that many of the thing itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Need { Stock(Stock,u16), Items(ItemKindId,u16) }

impl Content {
    /// The waters at `place`, ascending by id, from the resolved index when it matches the pack.
    pub fn waters_at(&self, place: LocationId) -> std::borrow::Cow<'_, [a2_base::ids::WaterId]> {
        match self.runtime.waters_at(place, (self.locations.len(), self.waters.len(), self.game.len(), self.quests.len(), self.errands.len())) {
            Some(ids) => std::borrow::Cow::Borrowed(ids),
            None => std::borrow::Cow::Owned(self.waters.iter().filter(|water| water.location == place).map(|water| water.id).collect()),
        }
    }
    /// The errands given at `place`, ascending by id, from the resolved index when it matches the pack.
    pub fn errands_at(&self, place: LocationId) -> std::borrow::Cow<'_, [a2_base::ids::ErrandId]> {
        match self.runtime.errands_at(place, (self.locations.len(), self.waters.len(), self.game.len(), self.quests.len(), self.errands.len())) {
            Some(ids) => std::borrow::Cow::Borrowed(ids),
            None => std::borrow::Cow::Owned(self.errands.iter().filter(|errand| errand.giver == place).map(|errand| errand.id).collect()),
        }
    }
    /// The quests given at `place`, ascending by id, from the resolved index when it matches the pack.
    pub fn quests_at(&self, place: LocationId) -> std::borrow::Cow<'_, [a2_base::ids::QuestId]> {
        match self.runtime.quests_at(place, (self.locations.len(), self.waters.len(), self.game.len(), self.quests.len(), self.errands.len())) {
            Some(ids) => std::borrow::Cow::Borrowed(ids),
            None => std::borrow::Cow::Owned(self.quests.iter().filter(|quest| quest.location == place).map(|quest| quest.id).collect()),
        }
    }
    /// The game at `place`, ascending by id, from the resolved index when it matches the pack.
    pub fn game_at(&self, place: LocationId) -> std::borrow::Cow<'_, [a2_base::ids::GameId]> {
        match self.runtime.game_at(place, (self.locations.len(), self.waters.len(), self.game.len(), self.quests.len(), self.errands.len())) {
            Some(ids) => std::borrow::Cow::Borrowed(ids),
            None => std::borrow::Cow::Owned(self.game.iter().filter(|game| game.location == place).map(|game| game.id).collect()),
        }
    }
    pub fn material(&self,item:ItemKindId)->Option<&MaterialDef> {
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(found)=self.runtime.material_position(item,self.items.len())&&found.is_none_or(|at|self.materials.get(at).is_some_and(|def|def.item==item)) {
            return found.map(|at|&self.materials[at]);
        }
        self.materials.iter().find(|def|def.item==item)
    }
    pub fn key(&self,item:ItemKindId)->Option<&KeyDef> { self.keys.iter().find(|def|def.item==item) }
    pub fn ingredient(&self,item:ItemKindId)->Option<&IngredientDef> { self.ingredients.iter().find(|def|def.item==item) }
    pub fn book(&self,item:ItemKindId)->Option<&BookDef> {
        // The runtime table answers in one step; a pack edited since it was resolved is read the long way.
        if let Some(found)=self.runtime.book_of_item(item,self.books.len())&&found.is_none_or(|at|self.books[at].item==item) {return found.map(|at|&self.books[at]);}
        self.books.iter().find(|def|def.item==item)
    }
    pub fn stock_market(&self,location:LocationId)->Option<&StockMarketDef> { self.stock_markets.iter().find(|def|def.location==location) }
    /// What `qty` of `item` is asked for as. Bulk is asked for by its worth, so anything
    /// of the same stock pays it.
    pub fn need(&self,item:ItemKindId,qty:u16)->Need {
        match self.material(item) { Some(def)=>Need::Stock(def.stock,def.worth.saturating_mul(qty)), None=>Need::Items(item,qty) }
    }
    /// The errand a quest id names. Errands are taken and turned in as quests are, under
    /// the ids that follow the quests'.
    pub fn errand(&self,quest:QuestId)->Option<&ErrandDef> { quest.index().checked_sub(self.quests.len()).and_then(|index|self.errands.get(index)) }
    pub fn errand_quest(&self,errand:ErrandId)->QuestId { QuestId(u16::try_from(self.quests.len()+errand.index()).expect("quests and errands fit an id")) }
    /// The one thing of its own an errand gives: its book, else its key, else its ingredient.
    pub fn errand_reward(errand:&ErrandDef)->Option<ItemKindId> { errand.reward_book.or(errand.reward_key).or(errand.reward_ingredient) }
    /// The books a shop sells: those it is named for, and those every shop has.
    pub fn books_sold(&self,vendor:VendorId)->impl Iterator<Item=(&BookDef,u32)> {
        self.books.iter().filter_map(move |book|match (book.from,book.price) {(Origin::Shop(seller),Some(price)) if seller.is_none_or(|seller|seller==vendor)=>Some((book,price)),_=>None})
    }
    /// The recipes nobody can be taught but by this book.
    pub fn book_of(&self,recipe:RecipeId)->Option<&BookDef> {
        if let Some(found)=self.runtime.book_teaching(recipe,self.books.len())&&found.is_none_or(|at|self.books[at].teaches.contains(&recipe)) {return found.map(|at|&self.books[at]);}
        self.books.iter().find(|book|book.teaches.contains(&recipe))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ItemKind, ItemKindDef, ItemRarity, QuestDef};

    fn item(id:u16,kind:ItemKind)->ItemKindDef {ItemKindDef {id:ItemKindId(id),name:format!("item-{id}"),kind,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None, armor_slot:if kind==crate::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}}}

    #[test]
    fn bulk_is_asked_for_by_its_worth_and_anything_else_by_the_count() {
        let mut content=Content::empty("needs");
        content.items=vec![item(0,ItemKind::Material),item(1,ItemKind::Key)];
        content.materials.push(MaterialDef {item:ItemKindId(0),stock:Stock::Metal,worth:4});
        assert_eq!(content.need(ItemKindId(0),6),Need::Stock(Stock::Metal,24));
        assert_eq!(content.need(ItemKindId(1),2),Need::Items(ItemKindId(1),2));
    }

    #[test]
    fn errands_are_named_by_the_quest_ids_that_follow_the_quests() {
        let mut content=Content::empty("errands");
        content.quests.push(QuestDef {id:QuestId(0),name:"quest".into(),location:LocationId(0),needs:ItemKindId(0),quantity:1,reward:ItemKindId(0),teaches:Vec::new()});
        for id in 0..2 {content.errands.push(ErrandDef {id:ErrandId(id),name:format!("errand-{id}"),title:String::new(),giver:LocationId(0),summary:String::new(),needs:Vec::new(),reward_book:None,reward_ingredient:Some(ItemKindId(3)),reward_key:(id==1).then_some(ItemKindId(2)),reward_col:0});}
        assert!(content.errand(QuestId(0)).is_none());
        assert_eq!(content.errand(QuestId(2)).map(|errand|errand.id),Some(ErrandId(1)));
        assert!(content.errand(QuestId(3)).is_none());
        assert_eq!(content.errand_quest(ErrandId(1)),QuestId(2));
        assert_eq!((Content::errand_reward(&content.errands[0]),Content::errand_reward(&content.errands[1])),(Some(ItemKindId(3)),Some(ItemKindId(2))));
    }
}
