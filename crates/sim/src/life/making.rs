//! Making: what a person has to make things from and knows how to make, the chests that
//! hold what nobody can make, and what stands somewhere until it is ready.

use a2_base::ids::*;
use a2_base::{Part, SimTime, Stock};
use a2_content::Content;
use a2_protocol::{Failure, MakingStatus, Window};
use serde::{Deserialize, Serialize};
use crate::state::{ChronicleEvent, Player};
use crate::World;

pub mod materials;
pub mod books;
pub mod apprenticeship;
mod family;

/// Bulk holdings by stock and made parts by part, each indexed as its list is, and the
/// recipes known, ascending. `taken` is the bulk that fell to them in the episode they
/// are in, by the name each piece had and how many: it is all that is left of the names,
/// kept so that the episode can be told, and emptied when the next one begins.
/// `dealings` is what they have paid shops and had from them, and `graduates` how many
/// apprentices have finished a term under them. `brewery` is the place
/// they last laid a drink down to stand: where their brewery is, once they have one.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Making { pub stocks:[u16;5], pub parts:[u8;5], pub recipes:Vec<RecipeId>, pub taken:Vec<(ItemKindId,u16)>, pub works:crate::life::crafting::Works, pub dealings:Dealings, pub graduates:u16, pub brewery:Option<LocationId>,
    /// The home recipes family handed down to the person, in the order they were taught, at most `MAX_HANDED_DOWN`.
    pub handed:Vec<a2_protocol::HandedDown> }
/// How many recipes family may hand down to one person: each is followed without the craft.
pub const MAX_HANDED_DOWN:usize=8;
/// How many kinds of item there are: a tally by kind holds one count for each.
pub const ITEM_KINDS:usize=a2_content::ItemKind::ALL.len();
/// The col a person has paid shops and the col shops have paid them, by the kind of thing
/// it was for, each in the order of the kinds of item. Bulk bought and sold by the unit
/// is material. It is the only record of what a purse went on: a purchase of something
/// that is not one of a kind is told without saying what it was.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Dealings { pub spent:[u32;ITEM_KINDS], pub earned:[u32;ITEM_KINDS] }
impl Dealings {
    pub fn spent_on(&self,kind:a2_content::ItemKind)->u32 {self.spent[kind as usize]}
    pub fn earned_from(&self,kind:a2_content::ItemKind)->u32 {self.earned[kind as usize]}
}
impl Making {
    pub(crate) fn backing(&self)->u64 {
        let Making {stocks:_,parts:_,recipes,taken,works:_,dealings:_,graduates:_,brewery:_,handed}=self;
        crate::memory::vec_backing(recipes)+crate::memory::vec_backing(taken)+crate::memory::vec_backing(handed)
    }
}
/// A chest is opened once in a world, by whoever found it.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ChestState { pub opened_by:Option<PlayerId> }
/// Something made that stands until `ready`: whose it is, by which recipe, where it
/// stands and how good it will be. `reach` is how far its maker's craft reached when it
/// was laid down, which is what says how likely it is to have gone wrong when it is
/// opened. `cask` says the cask it stands in is its owner's, which comes back to them;
/// otherwise a cellar's own cask holds it. `vintage` is the telling of its laying down,
/// for a batch that ages, which names what is drawn from it wherever it goes.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Batch { pub owner:PlayerId, pub recipe:RecipeId, pub at:LocationId, pub grade:u8, pub ready:SimTime, pub reach:u16, pub cask:bool, pub vintage:Option<EventId> }

/// The chronicle value of the finest work of a craft yet: the recipe it was made by and
/// the grade it came out at, which the telling needs both of.
pub fn finest_value(recipe:RecipeId,grade:u8)->i32 {i32::from(recipe.0)|i32::from(grade)<<16}
/// The recipe and the grade a value written by [`finest_value`] names.
pub fn finest_of_value(value:i32)->(RecipeId,u8) {
    (RecipeId(u16::try_from(value&0xffff).expect("masked to a recipe")),u8::try_from(value>>16).expect("a finest work's value holds a grade"))
}
/// The name a vintage goes by: the weather of the day it was laid down and that day,
/// from the event that tells of its laying down.
pub fn vintage_words(event:&ChronicleEvent)->String {
    let weather=event.second.and_then(|second|usize::try_from(second).ok()).and_then(|at|a2_base::Weather::ALL.get(at)).map_or("unremarked",|weather|match weather {
        a2_base::Weather::Clear=>"clear-sky",a2_base::Weather::Overcast=>"grey-sky",a2_base::Weather::Rain=>"rain",a2_base::Weather::Fog=>"fog",
        a2_base::Weather::Snow=>"snow",a2_base::Weather::Wind=>"high-wind",a2_base::Weather::Heat=>"heat",
    });
    format!("the {weather} laying of day {}",event.time.day()+1)
}
/// How a batch that has gone wrong is told, by the fault [`Fault::value`] records.
pub fn fault_words(value:i32)->&'static str {
    match Fault::from_value(value) {Some(Fault::BadCask)=>"the cask bad and all of it tainted",Some(Fault::Spoiled)=>"it soured and fit for nothing",Some(Fault::Stuck)=>"the ferment stuck and the drink thin",None=>"something wrong with it"}
}
/// The ways a standing batch can be found gone wrong when it is opened, in the order
/// they are looked for: the cask, then the brew, then the ferment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault { BadCask, Spoiled, Stuck }
impl Fault {
    pub const ALL:[Self;3]=[Self::BadCask,Self::Spoiled,Self::Stuck];
    /// The number a `batch-spoiled` event records the fault as.
    pub fn value(self)->i32 {match self {Self::BadCask=>1,Self::Spoiled=>2,Self::Stuck=>3}}
    pub fn from_value(value:i32)->Option<Self> {Self::ALL.into_iter().find(|fault|fault.value()==value)}
}
/// A chest as it is told: its name is written as an id, so it is said as the words the id is made of.
pub fn chest_words(content:&Content,chest:ChestId)->String {let words=content.chests[chest.index()].name.replace('-'," ");if words.starts_with("the ") {words} else {format!("the {words}")}}
/// A recipe as it is told: by the thing it makes, since its own name is only an id.
pub fn recipe_words(content:&Content,recipe:RecipeId)->&str {
    match content.recipes[recipe.index()].makes {a2_content::Made::Item(kind)=>&content.items[kind.index()].name,a2_content::Made::Part(part)=>part.name(),a2_content::Made::Tempering {..}=>"tempering"}
}
/// Every chest the pack has, unopened.
pub(crate) fn chests(content:&Content)->Vec<ChestState> {vec![ChestState::default();content.chests.len()]}
pub(crate) fn chests_backing(chests:&Vec<ChestState>)->u64 {crate::memory::vec_backing(chests)}
pub(crate) fn batches_backing(batches:&Vec<Batch>)->u64 {crate::memory::vec_backing(batches)}

impl World {
    /// Adds to what someone holds of a stock. Refused whole if the holding would not fit
    /// or their pack has no room for it.
    pub fn add_stock(&mut self,id:PlayerId,stock:Stock,amount:u16,source:Option<crate::ledger::Source>)->Result<(),Failure> {
        if self.bulk_room(id,stock)<u32::from(amount) {return Err(Failure::NoRoom);}
        let held=&mut self.players[id.index()].making.stocks[stock.index()];
        *held=held.checked_add(amount).ok_or(Failure::InvalidParams)?;
        self.tuning_good_added(id,crate::tuning_trace::TraceGood::Stock(stock),u16::from(amount),source);
        if let Some(source)=source {self.ledger.stock_source(stock,source,u64::from(amount));}
        Ok(())
    }
    /// Takes from what someone holds of a stock, or nothing if they are short.
    pub fn spend_stock(&mut self,id:PlayerId,stock:Stock,amount:u16,loss:Option<crate::ledger::Loss>)->Result<(),Failure> {
        let held=&mut self.players[id.index()].making.stocks[stock.index()];
        *held=held.checked_sub(amount).ok_or(Failure::MissingItems)?;
        self.tuning_good_removed(id,crate::tuning_trace::TraceGood::Stock(stock),u16::from(amount),loss);
        if let Some(loss)=loss {self.ledger.stock_loss(stock,loss,u64::from(amount));}
        Ok(())
    }
    pub fn add_parts(&mut self,id:PlayerId,part:Part,qty:u8,source:Option<crate::ledger::Source>)->Result<(),Failure> {
        let held=&mut self.players[id.index()].making.parts[part.index()];
        *held=held.checked_add(qty).ok_or(Failure::InvalidParams)?;
        self.tuning_good_added(id,crate::tuning_trace::TraceGood::Parts(part),u16::from(qty),source);
        if let Some(source)=source {self.ledger.part_source(part,source,u64::from(qty));}
        Ok(())
    }
    pub fn take_parts(&mut self,id:PlayerId,part:Part,qty:u8,loss:Option<crate::ledger::Loss>)->Result<(),Failure> {
        let held=&mut self.players[id.index()].making.parts[part.index()];
        *held=held.checked_sub(qty).ok_or(Failure::MissingItems)?;
        self.tuning_good_removed(id,crate::tuning_trace::TraceGood::Parts(part),u16::from(qty),loss);
        if let Some(loss)=loss {self.ledger.part_loss(part,loss,u64::from(qty));}
        Ok(())
    }
    /// Counts col paid to a shop for things of a kind into the buyer's dealings.
    pub(crate) fn note_spent(&mut self,id:PlayerId,kind:a2_content::ItemKind,col:u32) {
        let spent=&mut self.players[id.index()].making.dealings.spent[kind as usize];*spent=spent.saturating_add(col);
    }
    /// Counts col a shop paid for things of a kind into the seller's dealings.
    pub(crate) fn note_earned(&mut self,id:PlayerId,kind:a2_content::ItemKind,col:u32) {
        let earned=&mut self.players[id.index()].making.dealings.earned[kind as usize];*earned=earned.saturating_add(col);
    }
    pub fn knows_recipe(&self,id:PlayerId,recipe:RecipeId)->bool {self.players[id.index()].making.recipes.binary_search(&recipe).is_ok()}
    /// Teaches someone a recipe of the pack. Says whether it was new to them.
    pub fn learn_recipe(&mut self,id:PlayerId,recipe:RecipeId)->bool {
        assert!(recipe.index()<self.content.recipes.len(),"a recipe that is learned is one the pack has");
        let known=&mut self.players[id.index()].making.recipes;
        match known.binary_search(&recipe) {Ok(_)=>false,Err(at)=>{known.insert(at,recipe);true}}
    }
    pub(crate) fn observe_making(&self,player:&Player)->MakingStatus {
        MakingStatus {stocks:player.making.stocks,parts:player.making.parts,recipes:player.making.recipes.clone(),batches:self.observe_batches(player),plots:self.observe_plots(player),apprenticeships:self.observe_apprenticeships(player.id),handed_down:player.making.handed.clone()}
    }
    /// Fills in what a chronicle template says of making: `{held}` is the one item the
    /// event is about, and `{thing}`, `{chest}` and `{recipe}` the kind of item, the chest
    /// and the recipe its value names.
    pub fn making_words(&self,event:&ChronicleEvent,mut text:String)->String {
        if text.contains("{finest}") {
            let (recipe,grade)=finest_of_value(event.value);
            // Food and drink are graded in their own words, as a maker's life says them.
            let craft=self.content.recipes[recipe.index()].craft;
            let fare=[a2_content::runtime::SkillName::Cooking,a2_content::runtime::SkillName::Mixing].iter().any(|name|self.content.runtime.skill(*name)==Some(craft));
            text=text.replace("{finest-grade}",self.content.grade_word(if fare {a2_content::runtime::ScaleName::FareGrade} else {a2_content::runtime::ScaleName::GearGrade},i32::from(grade))).replace("{finest}",recipe_words(&self.content,recipe));
        }
        let named=|what:&str|usize::try_from(event.value).unwrap_or_else(|_|panic!("an event told with {what} names one by its value"));
        if text.contains("{held}") {text=text.replace("{held}",&self.content.items[self.items[event.item.expect("an event told with {held} is about an item").index()].kind.index()].name);}
        if text.contains("{thing}") {text=text.replace("{thing}",&self.content.items[named("{thing}")].name);}
        if text.contains("{chest}") {text=text.replace("{chest}",&chest_words(&self.content,ChestId(u16::try_from(named("{chest}")).expect("a chest fits an id"))));}
        if text.contains("{recipe}") {text=text.replace("{recipe}",recipe_words(&self.content,RecipeId(u16::try_from(named("{recipe}")).expect("a recipe fits an id"))));}
        if text.contains("{vintage}") {text=text.replace("{vintage}",&vintage_words(event));}
        if text.contains("{fault}") {text=text.replace("{fault}",fault_words(event.second.expect("an event told with {fault} records one")));}
        text
    }
    pub(crate) fn day_making(&mut self) {self.smiths_say_what_a_tempering_needs();self.day_apprenticeships();}
    pub(crate) fn spawn_making(&mut self,_player:PlayerId) {}
    pub(crate) fn death_making(&mut self,dead:PlayerId) {self.books_after_death(dead);self.batches_after_death(dead);}
    /// The chests a search of the place may find, and whatever else lies about it.
    pub(crate) fn explore_making(&mut self,player:PlayerId,location:LocationId,episode:EpisodeId) {self.search_place(player,location,episode);}
    #[cfg(test)]
    pub(crate) fn validate_making(&self)->Result<(),String> {self.validate_making_with_len(self.chronicle.len())}
    pub(crate) fn validate_making_with_len(&self,chronicle_len:usize)->Result<(),String> {
        for player in &self.players {
            let known=&player.making.recipes;
            if known.windows(2).any(|pair|pair[0]>=pair[1])||known.iter().any(|recipe|recipe.index()>=self.content.recipes.len()) {return Err("known recipes violated".into());}
            if player.making.taken.iter().any(|(kind,count)|*count==0||self.content.material(*kind).is_none()) {return Err("bulk holdings violated".into());}
            // What family handed down is a known home recipe, once each, told in the chronicle, within the bound.
            let handed=&player.making.handed;
            if handed.len()>MAX_HANDED_DOWN||handed.iter().enumerate().any(|(at,entry)|entry.hands==0||entry.from.index()>=self.players.len()||entry.event.index()>=chronicle_len
                ||known.binary_search(&entry.recipe).is_err()||!self.content.home_recipe(&self.content.recipes[entry.recipe.index()])||handed[..at].iter().any(|earlier|earlier.recipe==entry.recipe)) {return Err("handed-down recipes violated".into());}
        }
        if self.chests.len()!=self.content.chests.len()||self.chests.iter().any(|chest|chest.opened_by.is_some_and(|finder|finder.index()>=self.players.len())) {return Err("chest state violated".into());}
        if self.batches.iter().any(|batch|batch.owner.index()>=self.players.len()||batch.recipe.index()>=self.content.recipes.len()||batch.at.index()>=self.locations.len()||!(1..=5).contains(&batch.grade)||batch.reach>1000||(batch.cask&&!self.content.recipes[batch.recipe.index()].needs_cask)||batch.vintage.is_some_and(|event|event.index()>=chronicle_len||!self.content.recipes[batch.recipe.index()].ages)) {return Err("batch state violated".into());}
        self.validate_apprenticeships()
    }
    /// Checks that `id` can begin making now and says how many minutes it takes.
    pub(crate) fn start_make(&self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<u32,Failure> {self.begin_make(id,recipe,item,patient,commission)}
    pub(crate) fn complete_make(&mut self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<(),Failure> {self.finish_make(id,recipe,item,patient,commission)}
    pub(crate) fn collect(&mut self,id:PlayerId,batch:u32)->Result<(),Failure> {self.open_batch(id,batch)}
    pub(crate) fn propose_lesson(&mut self,from:PlayerId,to:PlayerId,recipe:RecipeId,fee:u32,at:LocationId,window:&Window)->Result<(),Failure> {self.lesson_proposal(from,to,recipe,fee,at,window)}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world()->World {World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7)}

    #[test]
    fn a_stock_is_added_and_spent_whole_or_not_at_all() {
        let mut world=world();let me=PlayerId(0);
        assert_eq!(world.players[me.index()].making,Making::default(),"nobody starts with anything to make from");
        world.add_stock(me,Stock::Metal,18, Some(crate::ledger::Source::Birth)).unwrap();world.add_stock(me,Stock::Hide,2, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.spend_stock(me,Stock::Metal,19, Some(crate::ledger::Loss::Used)),Err(Failure::MissingItems));
        assert_eq!(world.spend_stock(me,Stock::Wood,1, Some(crate::ledger::Loss::Used)),Err(Failure::MissingItems));
        world.spend_stock(me,Stock::Metal,10, Some(crate::ledger::Loss::Used)).unwrap();
        assert_eq!(world.players[me.index()].making.stocks,[2,8,0,0,0]);
        assert_eq!(world.add_stock(me,Stock::Metal,u16::MAX, Some(crate::ledger::Source::Birth)),Err(Failure::InvalidParams));
        assert_eq!(world.players[me.index()].making.stocks[Stock::Metal.index()],8,"a refusal changes nothing");
        assert_eq!(world.players[1].making,Making::default());
    }

    #[test]
    fn parts_are_added_and_taken_whole_or_not_at_all() {
        let mut world=world();let me=PlayerId(0);
        world.add_parts(me,Part::Fittings,3, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.take_parts(me,Part::Fittings,4, Some(crate::ledger::Loss::Used)),Err(Failure::MissingItems));
        assert_eq!(world.take_parts(me,Part::Haft,1, Some(crate::ledger::Loss::Used)),Err(Failure::MissingItems));
        world.take_parts(me,Part::Fittings,2, Some(crate::ledger::Loss::Used)).unwrap();
        assert_eq!(world.players[me.index()].making.parts,[0,0,1,0,0]);
        assert_eq!(world.add_parts(me,Part::Fittings,u8::MAX, Some(crate::ledger::Source::Birth)),Err(Failure::InvalidParams));
    }

    #[test]
    fn a_recipe_is_learned_once_and_kept_in_order() {
        let mut world=world();let me=PlayerId(0);
        let content=std::sync::Arc::make_mut(&mut world.content);
        for id in 0..4 {content.recipes.push(a2_content::RecipeDef {id:RecipeId(id),name:format!("recipe-{id}"),craft:SkillId(0),station:a2_content::Station::Forge,tier:a2_content::ItemRarity::Common,makes:a2_content::Made::Part(Part::Haft),quantity:1,difficulty:0,minutes:30,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});}
        assert!(!world.knows_recipe(me,RecipeId(2)));
        assert!(world.learn_recipe(me,RecipeId(2))&&world.learn_recipe(me,RecipeId(0))&&world.learn_recipe(me,RecipeId(3)));
        assert!(!world.learn_recipe(me,RecipeId(2)),"it was not new");
        assert_eq!(world.players[me.index()].making.recipes,[RecipeId(0),RecipeId(2),RecipeId(3)]);
        assert!(world.knows_recipe(me,RecipeId(3))&&!world.knows_recipe(me,RecipeId(1))&&!world.knows_recipe(PlayerId(1),RecipeId(2)));
        world.validate_making().unwrap();
        world.players[me.index()].making.recipes.push(RecipeId(9));
        assert_eq!(world.validate_making(),Err("known recipes violated".into()));
    }
}
