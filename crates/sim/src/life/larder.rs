//! The larder: what a person has to eat and drink, and the waters it is fished from.

use crate::receipt::Receipt;
use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::stats::{ConditionSlot, Stat, StressCauseName};
use a2_content::{Content, DishDef, DrinkDef, DrinkKind, FareDef, ItemKind, ItemRarity, MAX_LAST_MEALS};
use a2_protocol::{Failure, LarderStatus, Proposal, ShareMode};
use serde::{Deserialize, Serialize};
use crate::rng::RngTag;
use a2_content::DrawKind;
use crate::state::{Belief, Player};
use crate::World;

/// Made or caught things of one kind and one grade, 1..=5.
pub use a2_protocol::Graded;
pub use a2_model::reckon::{sold_grade, drunk_at, MAX_PANTRY};
/// The most people a slip of the tongue is recorded as having been said in front of.
/// Everyone at the table hears it; these are the ones the telling names.
const MAX_SLIP_WITNESSES:usize=4;

/// What a person's eating and drinking have come to, counted for the telling and never
/// read by any rule: proper meals and the days that had one of the days lived, cups,
/// drinks and the days that ended drunk, the cooked servings lost uneaten, the departures from
/// a safe place and how many of them were fed or carried food that keeps, and what was paid
/// for food and for drink; and the meals of their cooking served to a guest at their table, the
/// meals eaten as someone's guest, and the meals eaten at a guild hall's table from a member's pot;
/// and the bad servings eaten, each of which made them ill.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Tally { pub meals:u16, pub fed_days:u16, pub days:u16, pub cups:u16, pub drinks:u16, pub drunk_days:u16, pub wasted:u16, pub departures:u16, pub departed_fed:u16, pub departed_packed:u16, pub spent_food:u32, pub spent_drink:u32, pub hosted:u16, pub guested:u16, pub hall_meals:u16, pub sickened:u16 }

/// `pantry` is ascending by kind and then grade, one entry for each pair, none of them
/// empty. `last_meals` are the dishes of the last meals, the latest first. `drunk_today`
/// is the strength of what has been drunk since midnight, and `ate_today` whether a
/// proper meal was eaten since then. The three firsts are told once in a life. Someone
/// `hooked` has been dependent on drink, or on the cup, and it has not yet lifted.
/// `angling` is what the person's time by the water has come to. `lots` are the lots the
/// pantry holds some of, ascending, each with how many: never more of a kind and grade
/// than the pantry holds of it.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Larder {
    pub pantry:Vec<Graded>, pub angling:super::water::Angling, pub stalking:super::game::Stalking, pub last_meals:[Option<ItemKindId>;MAX_LAST_MEALS], pub drunk_today:u16, pub ate_today:bool,
    pub had_fine_meal:bool, pub tasted_home:bool, pub been_drunk:bool,
    pub hooked_on_drink:bool, pub hooked_on_cups:bool,
    pub tally:Tally,
    pub lots:Vec<super::lots::LotHeld>,
    pub countryside:super::countryside::Countryside,
    /// The table where the cooked servings in the pantry were made or served, if there are any.
    pub sitting:Option<super::sitting::Sitting>,
    /// The few meals the person remembers, the newest first, with no gap before the oldest.
    pub remembered:[Option<a2_protocol::RememberedMeal>;MAX_REMEMBERED],
    /// The boss whose fall the person took part in since the last meal they cooked.
    pub after_boss:Option<BossId>,
    /// The dish the person's cooking is called by, if any, and the praise the dishes they
    /// served others have had: at most [`super::served::MAX_PRAISED`], ascending by dish.
    pub signature:Option<ItemKindId>, pub praise:Vec<super::served::Praise>,
    /// The counters the person has been served at: at most [`super::houses::MAX_HOUSES`],
    /// ascending by keeper.
    pub houses:Vec<super::houses::HouseVisits>,
    /// How many of the cooked servings in the pantry are bad, of each kind and grade: nobody can
    /// tell them from the rest, and each makes whoever eats it ill.
    pub bad:Vec<super::bad_servings::BadServing>,
}
/// How many meals a person remembers: the bound that keeps a memory from becoming every meal.
pub const MAX_REMEMBERED:usize=3;
impl Larder {
    pub(crate) fn backing(&self)->u64 {
        let Larder {pantry,angling,stalking:_,last_meals:_,drunk_today:_,ate_today:_,had_fine_meal:_,tasted_home:_,been_drunk:_,hooked_on_drink:_,hooked_on_cups:_,tally:_,lots,countryside:_,sitting:_,remembered:_,after_boss:_,signature:_,praise,houses,bad}=self;
        crate::memory::vec_backing(pantry)+angling.backing()+crate::memory::vec_backing(lots)+crate::memory::vec_backing(praise)+crate::memory::vec_backing(houses)+crate::memory::vec_backing(bad)
    }
}

/// Whether someone who shares as `share` does keeps this to themself at a tavern table.
pub(crate) fn withheld(content:&Content,share:&ShareMode,fact:&Belief)->bool {withheld_kind(content,share,fact.key.kind)}
/// The same, of anything told as a fact of `kind` would be.
pub(crate) fn withheld_kind(content:&Content,share:&ShareMode,kind:a2_base::ids::FactKindId)->bool {
    use a2_content::runtime::FactName;
    let kind=&content.facts[kind.index()];
    match share {
        ShareMode::Open=>false,
        ShareMode::Guarded=>kind.secrecy.get()>=content.world_physics.guarded_sharing_secrecy,
        ShareMode::Secretive=>content.runtime.fact_name(kind.id)!=Some(FactName::Reputation),
    }
}
/// What is left in a water of the day's fish, and what it has given since the world began.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WaterState { pub stock:u16, pub tally:super::water::WaterTally }

/// Every water the pack has, holding a day's stock.
pub(crate) fn waters(content:&Content)->Vec<WaterState> {content.waters.iter().map(|water|WaterState {stock:water.stock_per_day,tally:Default::default()}).collect()}
pub(crate) fn waters_backing(waters:&Vec<WaterState>)->u64 {crate::memory::vec_backing(waters)}

impl World {
    /// Puts graded things in someone's pantry, beside what they have of that kind and
    /// grade. Refused whole if the pantry has no room for another entry or the count
    /// would not fit.
    pub fn add_graded(&mut self,id:PlayerId,kind:ItemKindId,grade:u8,qty:u16,source:Option<crate::ledger::Source>)->Result<(),Failure> {
        if !(1..=5).contains(&grade)||qty==0||kind.index()>=self.content.items.len() {return Err(Failure::InvalidParams);}
        // A cooked serving is made for a sitting: it is held only while one is open where its holder stands.
        let cooked=self.content.cooked_dish(kind);
        if cooked&&!self.content.seat_at(self.players[id.index()].body.location) {return Err(Failure::NotAllowedHere);}
        let pantry=&mut self.players[id.index()].larder.pantry;
        match pantry.binary_search_by_key(&(kind,grade),|held|(held.kind,held.grade)) {
            Ok(at)=>pantry[at].qty=pantry[at].qty.checked_add(qty).ok_or(Failure::InvalidParams)?,
            Err(_) if pantry.len()>=MAX_PANTRY=>return Err(Failure::InvalidParams),
            Err(at)=>pantry.insert(at,Graded {kind,grade,qty}),
        }
        if cooked {self.open_sitting(id).expect("the seat was checked");}
        self.tuning_good_added(id,crate::tuning_trace::TraceGood::Graded(kind,grade),qty,source);
        if let Some(source)=source {self.ledger.item_source(kind,source,u64::from(qty));}Ok(())
    }
    /// Takes graded things out of someone's pantry, or nothing if they are short.
    pub fn take_graded(&mut self,id:PlayerId,kind:ItemKindId,grade:u8,qty:u16,loss:Option<crate::ledger::Loss>)->Result<(),Failure> {
        if qty==0 {return Err(Failure::InvalidParams);}
        let pantry=&mut self.players[id.index()].larder.pantry;
        let at=pantry.binary_search_by_key(&(kind,grade),|held|(held.kind,held.grade)).map_err(|_|Failure::MissingItems)?;
        pantry[at].qty=pantry[at].qty.checked_sub(qty).ok_or(Failure::MissingItems)?;
        if pantry[at].qty==0 {pantry.remove(at);}
        self.tuning_good_removed(id,crate::tuning_trace::TraceGood::Graded(kind,grade),qty,loss);
        self.trim_lots(id,kind,grade);
        self.trim_bad(id,kind,grade,qty);
        self.grown_taken(id,kind,loss);
        if let Some(loss)=loss {self.ledger.item_loss(kind,loss,u64::from(qty));}
        // The last cooked serving gone, there is no sitting.
        if self.content.cooked_dish(kind)&&self.cooked_held(id)==0 {self.players[id.index()].larder.sitting=None;}
        Ok(())
    }
    pub(crate) fn observe_larder(&self,player:&Player)->LarderStatus {LarderStatus {pantry:player.larder.pantry.clone(),last_meals:player.larder.last_meals.iter().flatten().copied().collect(),drunk_today:player.larder.drunk_today,remembered:player.larder.remembered.iter().flatten().cloned().collect(),signature:player.larder.signature,houses:player.larder.houses.clone(),last_counter:self.observe_visit(player)}}
    /// Someone sets out from a safe place: counted, with whether they go fed and whether they pack food that keeps.
    pub(crate) fn departed_fed(&mut self,id:PlayerId) {
        let Some(fare)=self.content.fare.as_ref() else {return;};
        let fed=self.players[id.index()].conditions.iter().any(|held|held.kind==fare.fed&&held.until>self.time);
        let packed=self.players[id.index()].larder.pantry.iter().any(|held|self.content.nonperishable(held.kind));
        let tally=&mut self.players[id.index()].larder.tally;
        tally.departures=tally.departures.saturating_add(1);tally.departed_fed=tally.departed_fed.saturating_add(u16::from(fed));tally.departed_packed=tally.departed_packed.saturating_add(u16::from(packed));
    }
    /// Midnight. Yesterday is counted, whoever ate nothing proper in it feels it, whoever
    /// has gone without is hungry and stays hungry, and a habit that has lifted is told.
    pub(crate) fn day_larder(&mut self) {
        let content=std::sync::Arc::clone(&self.content);
        let Some(fare)=content.fare.as_ref() else {return;};
        for raw in 0..self.players.len() {
            if !self.players[raw].is_alive() {continue;}
            let id=self.players[raw].id;
            // Nothing cooked outlasts the day it was cooked for.
            self.end_sitting(id);
            let larder=&mut self.players[raw].larder;
            let ate=std::mem::take(&mut larder.ate_today);
            larder.drunk_today=0;
            larder.tally.days=larder.tally.days.saturating_add(1);larder.tally.fed_days=larder.tally.fed_days.saturating_add(u16::from(ate));
            // Hunger is the floor: it does not pass by being waited out.
            let meal=self.players[raw].conditions.iter().find(|held|content.conditions[held.kind.index()].slot==Some(ConditionSlot::Meal)).map(|held|held.kind);
            if meal.is_none_or(|kind|kind==fare.floor) {self.apply_condition(id,fare.floor,1);}
            if !ate {self.strain(id,StressCauseName::Unfed);}
            for habit in [fare.alcohol,fare.caffeine] {
                let lifted=!self.players[raw].habits.iter().any(|known|known.kind==habit);
                let hooked=hooked(&mut self.players[raw].larder,fare,habit);
                if *hooked&&lifted {
                    *hooked=false;
                    self.record(Receipt::GotOut {user:id,habit},self.players[raw].body.location);
                }
            }
        }
    }
    /// Everyone arrives having eaten.
    pub(crate) fn spawn_larder(&mut self,player:PlayerId) {
        let Some((fed,grade))=self.content.fare.as_ref().map(|fare|(fare.fed,fare.arrive_grade)) else {return;};
        self.apply_condition(player,fed,grade);
        self.players[player.index()].larder.ate_today=true;
    }
    /// What a creature that fell leaves for the table: each ingredient the pack says
    /// comes from its kind, by the pack's chance, into the pantry of whoever of those who
    /// felled it has the turn and the room.
    pub(crate) fn game_drops(&mut self,winners:&[PlayerId],monster:MonsterId,rng:&mut crate::chance::ChanceStream) {
        let content=std::sync::Arc::clone(&self.content);
        let Some(chance)=content.fare.as_ref().map(|fare|fare.game_chance).filter(|chance|*chance>0) else {return;};
        for game in content.ingredients.iter().filter(|raw|raw.from==a2_content::Origin::Drop(monster)) {
            if rng.roll(self,DrawKind::DropItem,winners[0],a2_base::fixed::Permille::new(i32::from(chance))) {self.store_drop(winners,game.item);}
        }
    }
    /// What grows wild in the place, and the waters hidden in it.
    pub(crate) fn explore_larder(&mut self,player:PlayerId,location:LocationId,episode:EpisodeId) {self.explore_waters(player,location,episode);}
    #[cfg(test)]
    pub(crate) fn validate_larder(&self)->Result<(),String> {self.validate_larder_with_len(self.chronicle.len())}
    pub(crate) fn validate_larder_with_len(&self,chronicle_len:usize)->Result<(),String> {
        for player in &self.players {
            let pantry=&player.larder.pantry;
            if pantry.len()>MAX_PANTRY||pantry.windows(2).any(|pair|(pair[0].kind,pair[0].grade)>=(pair[1].kind,pair[1].grade))||pantry.iter().any(|held|held.qty==0||!(1..=5).contains(&held.grade)||held.kind.index()>=self.content.items.len()) {return Err("pantry violated".into());}
            // The meals remembered are dishes of the pack, with no gap before the oldest.
            let meals=&player.larder.last_meals;
            if meals.iter().flatten().any(|meal|meal.index()>=self.content.items.len())||meals.windows(2).any(|pair|pair[0].is_none()&&pair[1].is_some()) {return Err("last meals violated".into());}
            let tally=&player.larder.tally;
            if tally.fed_days>tally.days||tally.drunk_days>tally.drinks {return Err("larder tally violated".into());}
            // Remembered meals are dishes of the pack told in the chronicle, with no gap before the oldest and no memory twice.
            let remembered=&player.larder.remembered;
            if remembered.windows(2).any(|pair|pair[0].is_none()&&pair[1].is_some())||remembered.iter().flatten().any(|meal|meal.dish.index()>=self.content.items.len()||meal.event.index()>=chronicle_len)
                ||remembered.iter().flatten().enumerate().any(|(at,meal)|remembered.iter().flatten().skip(at+1).any(|other|(other.dish,other.memory)==(meal.dish,meal.memory))) {return Err("remembered meals violated".into());}
        }
        Ok(())
    }
    /// Eats or drinks one serving of a graded thing in the pantry. A dish feeds, an
    /// ingredient eaten raw only stops the hunger, and a drink does what its kind does.
    /// Alcohol is refused to anyone under the drinking age.
    pub(crate) fn eat_or_drink(&mut self,id:PlayerId,kind:ItemKindId,grade:u8)->Result<(),Failure> {
        let content=std::sync::Arc::clone(&self.content);
        let Some(fare)=content.fare.as_ref() else {return Err(Failure::NotAllowedHere);};
        let item=content.items.get(kind.index()).ok_or(Failure::InvalidParams)?;
        self.refuse_harm_to_company(id,kind)?;
        let had=self.lots_cut(id,kind,grade,1);
        let tuning_before=self.tuning_benefit_before(id);
        match item.kind {
            ItemKind::Food=>{
                if self.time.day()<self.players[id.index()].nerve.course.unfed_until {return Err(Failure::NotAllowedHere);}
                let dish=content.dishes.iter().find(|dish|dish.item==kind).ok_or(Failure::InvalidParams)?;
                // What made the cooking one to remember is read before the last serving closes the sitting.
                let memory=self.players[id.index()].larder.sitting.and_then(|sitting|sitting.memory).filter(|_|content.cooked_dish(kind));
                // Whether the serving eaten is one of a pot whose step of preparation went wrong: the bad are taken first.
                let bad=self.bad_cut(id,kind,grade,1).first().copied();
                self.take_graded(id,kind,grade,1, Some(crate::ledger::Loss::Eaten))?;
                self.eat_dish(id,fare,dish,item.rarity,grade);
                if let Some(memory)=memory {self.remember_meal(id,kind,memory);}
                self.recall_meal(id,kind);
                self.note_first(id,a2_model::whimsy::First::Dish(kind));
                if let Some(bad)=bad {
                    self.apply_condition(id,bad.condition,1);
                    let tally=&mut self.players[id.index()].larder.tally;tally.sickened=tally.sickened.saturating_add(1);
                    self.tuning_harmed(id,kind,crate::tuning_trace::HarmCause::Slip,false);
                }
            }
            ItemKind::Ingredient=>{
                self.take_graded(id,kind,grade,1, Some(crate::ledger::Loss::Eaten))?;
                let risk=content.hazard(kind);
                // One draw for each serving: what is left of the kind and grade tells two eaten in a minute apart.
                let left=self.players[id.index()].larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
                let mut rng=self.chance_stream(RngTag::Fare,u64::from(id.0)<<32|u64::from(kind.0)<<16|u64::from(left),u64::from(self.time.0)<<8|u64::from(grade));
                let struck=risk.filter(|hazard|rng.range(self,DrawKind::RawRisk,id,0,1000)<u32::from(content.hazard_chance(hazard)));
                self.apply_condition(id,struck.map_or(fare.raw,|hazard|hazard.condition),1);
                if struck.is_some() {self.tuning_harmed(id,kind,crate::tuning_trace::HarmCause::Raw,true);}
            }
            ItemKind::Drink=>{
                let drink=content.drinks.iter().find(|drink|drink.item==kind).ok_or(Failure::InvalidParams)?;
                if drink.strength>0&&self.players[id.index()].sheet.age<fare.drinking_age {return Err(Failure::NotAllowedHere);}
                self.take_graded(id,kind,grade,1, Some(crate::ledger::Loss::Eaten))?;
                self.drink(id,fare,drink);
            }
            _=>return Err(Failure::InvalidParams),
        }
        self.consume_named_food(id,kind,grade);
        self.tallies.note(crate::instrumentation::Stage::ItemsUsed,None,Ok(()));
        self.note_lots_used(id,&had);
        self.tuning_consumed(id,kind,grade,&had,tuning_before);
        Ok(())
    }
    fn eat_dish(&mut self,id:PlayerId,fare:&FareDef,dish:&DishDef,rarity:ItemRarity,grade:u8) {
        // Their own favourite, the genuine dish of home, is worth many times an ordinary meal.
        let loved=dish.genuine&&dish.home_food==Some(self.players[id.index()].sheet.comfort_food)&&grade>=fare.comfort_grade;
        let times=if loved {u32::from(fare.favourite_multiple)} else {1};
        // A dish that keeps feeds for less of a meal's time, and no better than the pack's best ration.
        let grade=if dish.keeps {grade.min(fare.ration_grade)} else {grade};
        let fed_for=if grade==1 {u32::try_from(mul_div(i64::from(self.content.conditions[fare.fed.index()].lasts_minutes),self.rate(id,Stat::PlainFood),1000)).expect("meal duration fits")} else {u32::from(self.content.conditions[fare.fed.index()].lasts_minutes)};
        let fed_for=if dish.keeps {u32::try_from(mul_div(i64::from(fed_for),i64::from(fare.ration_fed),1000)).expect("ration duration fits")} else {fed_for};
        self.apply_condition_lasting(id,fare.fed,grade,fed_for.checked_mul(times).expect("meal duration fits"));
        let location=self.players[id.index()].body.location;
        let larder=&mut self.players[id.index()].larder;
        let repeated=larder.last_meals.iter().take(usize::from(fare.last_meals)).any(|meal|*meal==Some(dish.item));
        larder.last_meals.rotate_right(1);larder.last_meals[0]=Some(dish.item);
        larder.ate_today=true;larder.tally.meals=larder.tally.meals.saturating_add(1);
        let company=self.players[id.index()].relations.iter().any(|tie|tie.affinity.get()>=self.content.leisure.company_from&&self.players[tie.to.index()].is_alive()&&self.players[tie.to.index()].body.location==location);
        if company&&grade>=fare.fine_grade {self.ease_nerve_from(id,self.content.nerve.camp_eases,self.cause_named("meal"));}
        if dish.home_food==Some(self.players[id.index()].sheet.comfort_food)&&grade>=fare.comfort_grade {self.ease_nerve_from(id,self.content.nerve.camp_eases.saturating_mul(u16::try_from(times).unwrap_or(u16::MAX)),self.cause_named("meal"));}
        // The right dish at a town's table is a comfort for the passing response it soothes.
        if self.content.cooked_dish(dish.item)&&self.content.comfort_table(location) {self.soothe(id,dish.item);}
        let tasted=u8::try_from(mul_div(i64::from(grade),self.rate(id,Stat::EnjoysFood(dish.savour)),1000).clamp(1,5)).expect("savour grade fits");
        let tasted=if dish.keeps {u8::try_from(mul_div(i64::from(tasted),i64::from(fare.ration_savour),1000)).expect("ration savour fits")} else {tasted};
        let savoured=if repeated {fare.repeated_grade(tasted)}else{tasted};
        if savoured>0&&let Some(savour)=fare.savour(dish.savour) {
            let lasts=u32::from(self.content.conditions[savour.index()].lasts_minutes);
            self.apply_condition_lasting(id,savour,savoured,lasts.checked_mul(times).expect("savour duration fits"));
        }
        if dish.home_food==Some(self.players[id.index()].sheet.comfort_food)&&grade>=fare.comfort_grade {
            let held=&mut self.players[id.index()].conditions;
            let longing=held.iter().position(|known|known.kind==fare.homesick);
            // Its scheduled end finds nothing to end.
            if let Some(at)=longing {held.remove(at);self.tuning_nerve_state(id);}
            let first=!std::mem::replace(&mut self.players[id.index()].larder.tasted_home,true);
            if first||longing.is_some() {self.record(Receipt::TasteOfHome {diner:id,dish_kind:dish.item},location);}
        }
        if (grade>=fare.fine_grade||rarity>=ItemRarity::Rare)&&!std::mem::replace(&mut self.players[id.index()].larder.had_fine_meal,true) {
            self.record(Receipt::FineMeal {diner:id,dish_kind:dish.item},location);
        }
    }
    fn drink(&mut self,id:PlayerId,fare:&FareDef,drink:&DrinkDef) {
        let location=self.players[id.index()].body.location;
        if let Some(heals)=drink.heals {let body=&mut self.players[id.index()].body;body.hp=body.hp.saturating_add(u32::from(heals)).min(body.hp_max);}
        if drink.kind==DrinkKind::Stimulant {
            let again=self.holds(id,fare.alert)||self.holds(id,fare.jittery);
            self.apply_condition(id,if again {fare.jittery}else{fare.alert},1);
            self.feed_habit(id,fare,fare.caffeine);
            let tally=&mut self.players[id.index()].larder.tally;tally.cups=tally.cups.saturating_add(1);
        }
        if drink.strength>0 {
            // A drink taken where there is a tavern is a day of the pastime that is an evening's
            // drinking, for whoever comes to be known as a regular; it eases nothing of itself.
            if self.content.town(location).is_some()&&let Some(evening)=self.content.pastimes.iter().find(|pastime|pastime.also_gives==Some(a2_content::PastimeGift::Habit(fare.alcohol))).map(|pastime|pastime.id) {self.count_pastime(id,evening,0);}
            self.feed_habit(id,fare,fare.alcohol);
            let larder=&mut self.players[id.index()].larder;
            larder.drunk_today=larder.drunk_today.saturating_add(drink.strength);larder.tally.drinks=larder.tally.drinks.saturating_add(1);
            let had=i64::from(larder.drunk_today);
            let measure=drunk_at(&self.content,fare,self.stat(id,Stat::AlcoholTolerance,i32::from(fare.tolerance)),self.habit_level(id,fare.alcohol));
            let already=self.holds(id,fare.drunk);
            if had>=measure {
                self.apply_condition(id,fare.drunk,1);
                if !already {
                    let larder=&mut self.players[id.index()].larder;
                    larder.tally.drunk_days=larder.tally.drunk_days.saturating_add(1);
                    if !std::mem::replace(&mut larder.been_drunk,true) {self.record(Receipt::FirstDrunk {drinker:id},location);}
                    self.mark_drunk(id);
                }
            } else if !already&&had>=fare.tipsy_at(measure) {self.apply_condition(id,fare.tipsy,1);}
        }
    }
    /// One more use of a habit of the cup. Crossing into dependence is told once, until it lifts.
    fn feed_habit(&mut self,id:PlayerId,fare:&FareDef,habit:HabitId) {
        let dependence=self.content.habits[habit.index()].dependence_at;
        let before=self.habit_level(id,habit);
        self.use_habit(id,habit);
        if before<dependence&&self.habit_level(id,habit)>=dependence&&!std::mem::replace(hooked(&mut self.players[id.index()].larder,fare,habit),true) {
            self.record(Receipt::BecameDependent {user:id,habit},self.players[id.index()].body.location);
        }
    }
    pub(in crate::life) fn holds(&self,id:PlayerId,condition:ConditionId)->bool {self.players[id.index()].conditions.iter().any(|held|held.kind==condition)}
    /// Whether someone is too drunk for work that takes skill.
    pub fn too_drunk_to_work(&self,id:PlayerId)->bool {self.content.fare.as_ref().is_some_and(|fare|self.holds(id,fare.drunk))}

    /// Buys food, drink or an ingredient from a shop into the pantry, at the grade the
    /// shop sells it at. `None` for anything else, which is bought as it always was. A
    /// meal is routine: it is counted and not chronicled.
    pub(crate) fn buy_fare(&mut self,id:PlayerId,vendor:VendorId,item:ItemKindId,qty:u16)->Option<Result<(),Failure>> {
        let kind=self.content.items.get(item.index())?.kind;
        if self.content.fare.is_none()||!matches!(kind,ItemKind::Food|ItemKind::Drink|ItemKind::Ingredient) {return None;}
        Some(self.buy_graded(id,vendor,item,qty,kind==ItemKind::Drink))
    }
    fn buy_graded(&mut self,id:PlayerId,vendor:VendorId,item:ItemKindId,qty:u16,drink:bool)->Result<(),Failure> {
        if qty==0 {return Err(Failure::InvalidParams);}
        let content=std::sync::Arc::clone(&self.content);
        let fare=content.fare.as_ref().expect("fare is bought under a pack's fare rules");
        let shop=content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;
        let location=self.players[id.index()].body.location;
        if shop.location!=location {return Err(Failure::NotAtLocation);}
        let price=shop.stock.iter().find(|stock|stock.item==item).ok_or(Failure::MissingItems)?.price;
        let cost=self.vendor_charge(id,self.shelf_price(item,u32::from(price))).checked_mul(u32::from(qty)).filter(|cost|*cost<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
        if self.players[id.index()].wallet<cost {return Err(Failure::InsufficientCol);}
        self.add_graded(id,item,sold_grade(&content,fare,location,item),qty, Some(crate::ledger::Source::Bought))?;
        let player=&mut self.players[id.index()];
        player.wallet-=cost;
        let spent=if drink {&mut player.larder.tally.spent_drink}else{&mut player.larder.tally.spent_food};
        *spent=spent.saturating_add(cost);
        self.money_sinks+=u64::from(cost);self.ledger.money_sink(if drink {crate::ledger::MoneySink::Drink}else{crate::ledger::MoneySink::Food},u64::from(cost));self.ledger.item_bought(item,u64::from(cost));
        self.note_spent(id,content.items[item.index()].kind,cost);
        Ok(())
    }

    /// A tavern session is ending. Before anyone talks, each of those at it who is drunk
    /// may say one thing they keep to themself, to everyone at the table: an ordinary
    /// telling, which they did not choose.
    pub(crate) fn slips(&mut self,location:LocationId,attendees:&[PlayerId]) {
        let Some((drunk,chance))=self.content.fare.as_ref().map(|fare|(fare.drunk,fare.slip_chance)) else {return;};
        if attendees.len()<2 {return;}
        for &speaker in attendees {
            if !self.holds(speaker,drunk) {continue;}
            let mut rng=self.chance_stream(RngTag::Fare,u64::from(speaker.0),u64::from(self.time.0)<<8);
            if rng.range(self,DrawKind::SecretSlip,speaker,0,1000)>=u32::from(chance) {continue;}
            let player=&self.players[speaker.index()];
            let kept:Vec<&Belief>=player.beliefs.iter().filter(|fact|withheld(&self.content,&player.policy.share,fact)).collect();
            if kept.is_empty() {continue;}
            let slipped=kept[rng.range(self,DrawKind::SlippedSecret,speaker,0,u32::try_from(kept.len()).expect("beliefs fit")) as usize].clone();
            let kind=slipped.key.kind;
            let mut actors=vec![speaker];
            for &listener in attendees.iter().filter(|listener|**listener!=speaker) {
                self.tell_fact(speaker,listener,slipped.clone());
                if actors.len()<=MAX_SLIP_WITNESSES {actors.push(listener);}
            }
            self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::SecretSlipped {speaker:receipt_actors.next().expect("receipt requires speaker"),listeners:receipt_actors.by_ref().collect(),secret_kind:kind};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);
        }
    }
    /// A loose berry releases one kept belief to actual company. It does not make
    /// the speaker drunk or create an unseen listener.
    pub(crate) fn slip_named_food_secret(&mut self,speaker:PlayerId) {
        let location=self.players[speaker.index()].body.location;
        let listeners:Vec<_>=self.group_members(speaker).into_iter().filter(|listener|*listener!=speaker&&self.players[listener.index()].is_alive()&&self.players[listener.index()].body.location==location).collect();
        if listeners.is_empty() {return;}
        let player=&self.players[speaker.index()];
        let Some(slipped)=player.beliefs.iter().find(|fact|withheld(&self.content,&player.policy.share,fact)).cloned() else {return;};
        let kind=slipped.key.kind;
        for &listener in &listeners {self.tell_fact(speaker,listener,slipped.clone());}
        self.record(Receipt::SecretSlipped {speaker,listeners:listeners.into_iter().take(MAX_SLIP_WITNESSES).collect(),secret_kind:kind},location);
    }
    /// `id` has just agreed to what `message` proposed. Agreed drunk, it is a promise
    /// made drunk, and it binds like any other. A friendship is no promise; and where a
    /// raid's organizer takes someone on, the promise is the one who signed up's.
    pub(crate) fn promised(&mut self,id:PlayerId,message:MessageId) {
        let Some(drunk)=self.content.fare.as_ref().map(|fare|fare.drunk) else {return;};
        let (from,commitment)=(self.standing.messages[message.index()].from,self.standing.messages[message.index()].commitment);
        let (promiser,to)=match self.standing.commitments.get(commitment.index()).expect("commitment ID is valid").proposal {Proposal::Friend=>return,Proposal::RaidSignup {..}=>(from,id),_=>(id,from)};
        if !self.holds(promiser,drunk) {return;}
        self.record(Receipt::DrunkPromise {promiser,recipient:to,promise:commitment},self.players[promiser.index()].body.location);
    }
}
/// Whether this habit of the cup has had the person dependent and has not yet lifted.
fn hooked<'a>(larder:&'a mut Larder,fare:&FareDef,habit:HabitId)->&'a mut bool {if habit==fare.alcohol {&mut larder.hooked_on_drink}else{&mut larder.hooked_on_cups}}

mod remember;
pub mod feast;
#[cfg(test)]
pub(crate) mod provisions;
#[cfg(test)]
mod hazards;
#[cfg(test)]
mod comfort;

/// A table laid on any small pack: a meal chain, the cup's conditions and habits, a few
/// dishes, drinks and ingredients, and a tavern in the first place that sells them.
#[cfg(test)]
pub(crate) mod fixture {
    use a2_base::ids::*;
    use a2_content::stats::ConditionSlot;
    use a2_content::*;

    pub(crate) struct Table {
        pub fed:ConditionId, pub peckish:ConditionId, pub hungry:ConditionId, pub poisoned:ConditionId, pub fish_savour:ConditionId, pub grain_savour:ConditionId,
        pub alert:ConditionId, pub jittery:ConditionId, pub withdrawal:ConditionId, pub tipsy:ConditionId, pub drunk:ConditionId, pub hungover:ConditionId, pub craving:ConditionId, pub homesick:ConditionId,
        pub alcohol:HabitId, pub caffeine:HabitId,
        /// Plain grain fare; the house's fish dish, which is also the dish of home; a rare dish.
        pub bread:ItemKindId, pub chowder:ItemKindId, pub feast:ItemKindId,
        /// A stimulant, an ale of strength 250 and the house's cider of strength 300.
        pub coffee:ItemKindId, pub ale:ItemKindId, pub cider:ItemKindId,
        /// An ingredient that is a risk raw, and one that is not.
        pub loin:ItemKindId, pub cress:ItemKindId,
        pub tavern:VendorId,
    }
    pub(crate) const PRICES:[(u16,u32);7]=[(0,4),(1,20),(2,90),(3,10),(4,12),(5,14),(7,3)];

    /// What a tavern laid in `at` sells, and two ingredients it does not.
    pub(crate) struct Served { pub bread:ItemKindId, pub chowder:ItemKindId, pub feast:ItemKindId, pub coffee:ItemKindId, pub ale:ItemKindId, pub cider:ItemKindId, pub loin:ItemKindId, pub cress:ItemKindId, pub tavern:VendorId }
    /// Adds the food and drink and the tavern in `at` that sells them, under whatever
    /// rules for eating the pack has. `risk` is what the loin may bring on eaten raw.
    pub(crate) fn serve(content:&mut Content,at:LocationId,risk:Option<ConditionId>)->Served {
        let first=u16::try_from(content.items.len()).unwrap();
        for (index,(name,kind,rarity)) in [("Bread",ItemKind::Food,ItemRarity::Common),("Chowder",ItemKind::Food,ItemRarity::Uncommon),("Feast",ItemKind::Food,ItemRarity::Rare),("Coffee",ItemKind::Drink,ItemRarity::Common),("Ale",ItemKind::Drink,ItemRarity::Common),("Cider",ItemKind::Drink,ItemRarity::Common),("Loin",ItemKind::Ingredient,ItemRarity::Common),("Cress",ItemKind::Ingredient,ItemRarity::Common)].into_iter().enumerate() {
            content.items.push(ItemKindDef {id:ItemKindId(first+u16::try_from(index).unwrap()),name:name.into(),kind,rarity,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None, armor_slot:if kind==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}});
        }
        let item=|index:u16|ItemKindId(first+index);
        let (bread,chowder,feast,coffee,ale,cider,loin,cress)=(item(0),item(1),item(2),item(3),item(4),item(5),item(6),item(7));
        if content.comfort_foods.is_empty() {content.comfort_foods.push("rice".into());}
        content.dishes.extend([(bread,FoodGroup::Grain,None),(chowder,FoodGroup::Fish,Some(ComfortFoodId(0))),(feast,FoodGroup::RedMeat,None)].map(|(item,savour,home_food)|DishDef {item,savour,price:None,home_food,genuine:false,keeps:false}));
        content.drinks.extend([(coffee,DrinkKind::Stimulant,0),(ale,DrinkKind::Ale,250),(cider,DrinkKind::Cider,300)].map(|(item,kind,strength)|DrinkDef {item,kind,strength,heals:None}));
        content.ingredients.extend([(loin,FoodGroup::RedMeat),(cress,FoodGroup::Greens)].map(|(item,group)|IngredientDef {item,group:Some(group),from:Origin::Shop(None)}));
        content.hazards.extend(risk.map(|condition|a2_content::HazardDef {item:loin,condition,chance:None,prepare:None}));
        let tavern=VendorId(u16::try_from(content.vendors.len()).unwrap());
        content.vendors.push(VendorDef {id:tavern,name:"Tavern".into(),location:at,smith:false,stock:PRICES.iter().map(|&(index,price)|VendorStockDef {item:item(index),price}).collect()});
        content.towns.push(TownDef {location:at,tavern:"The Table".into(),describe:String::new(),house_dish:chowder,house_drink:cider,bathhouse_fee:None,brewhouse:false,kitchen_fee:0,market_day:None,grocer_lacks:Vec::new(),rooms:0});
        Served {bread,chowder,feast,coffee,ale,cider,loin,cress,tavern}
    }

    pub(crate) fn lay(content:&mut Content)->Table {
        let mut condition=|name:&str,slot:Option<ConditionSlot>,lasts_minutes:u16,graded:bool,then:Option<ConditionId>|{
            let id=ConditionId(u16::try_from(content.conditions.len()).unwrap());
            content.conditions.push(ConditionDef {id,name:name.into(),title:name.into(),slot,describe:name.into(),lasts_minutes,graded,modifiers:Vec::new(),in_a_fight:None,then});
            id
        };
        let hungry=condition("hungry",Some(ConditionSlot::Meal),1440,false,None);
        let peckish=condition("peckish",Some(ConditionSlot::Meal),240,false,Some(hungry));
        let fed=condition("well-fed",Some(ConditionSlot::Meal),600,true,Some(peckish));
        let poisoned=condition("food-poisoned",Some(ConditionSlot::Meal),360,false,None);
        let fish_savour=condition("fish-savour",None,600,true,None);
        let grain_savour=condition("grain-savour",None,600,true,None);
        let alert=condition("alert",Some(ConditionSlot::Stimulant),240,false,None);
        let jittery=condition("jittery",Some(ConditionSlot::Stimulant),180,false,None);
        let withdrawal=condition("caffeine-withdrawal",Some(ConditionSlot::Stimulant),480,false,None);
        let hungover=condition("hungover",Some(ConditionSlot::Drink),480,false,None);
        let drunk=condition("drunk",Some(ConditionSlot::Drink),240,false,Some(hungover));
        let tipsy=condition("tipsy",Some(ConditionSlot::Drink),180,false,None);
        let craving=condition("craving",Some(ConditionSlot::Mood),360,false,None);
        let homesick=condition("homesick",Some(ConditionSlot::Mood),720,false,None);
        let mut habit=|name:&str,gain_per_use:u16,without:ConditionId,dry_days_to_clear:u16|{
            let id=HabitId(u16::try_from(content.habits.len()).unwrap());
            content.habits.push(HabitDef {id,name:name.into(),title:name.into(),describe:name.into(),gain_per_use,fade_per_day:10,tolerance_at:400,dependence_at:700,without,dry_days_to_clear});
            id
        };
        let alcohol=habit("alcohol",50,craving,3);
        let caffeine=habit("caffeine",100,withdrawal,3);
        let Served {bread,chowder,feast,coffee,ale,cider,loin,cress,tavern}=serve(content,LocationId(0),Some(poisoned));
        content.fare=Some(FareDef {fed,arrive_grade:2,ration_fed:600,ration_grade:3,ration_savour:500,plain_difficulty:0,seats:vec![a2_content::SeatPlace::Town,a2_content::SeatPlace::Home,a2_content::SeatPlace::Wild],floor:hungry,raw:peckish,savours:vec![(FoodGroup::Fish,fish_savour),(FoodGroup::Grain,grain_savour)],last_meals:3,repeat_savour:500,raw_risk:250,game_chance:0,shop_grade:2,house_grade:3,homesick,comfort_grade:3,fine_grade:5,favourite_multiple:10,favourite_odds:0,
            alert,jittery,caffeine,tipsy,drunk,alcohol,drinking_age:20,tolerance:1000,tipsy_share:250,habit_tolerance:1500,slip_chance:1000,loose_proposals:200,
            eat_score:600,cup_score:300,drink_score:400,fed_margin:120,departure_margin:480,meal_budget:50,cup_budget:20,drink_budget:100,reserve_meals:2,cup_from:360,cup_until:720,cup_habit:300,cup_ambition:600,evening_from:1140,drink_sociability:600,drink_stress:40});
        for name in ["fine-meal","taste-of-home","first-drunk","secret-slipped","drunk-promise","became-dependent","got-out"] {
            let id=ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap());
            content.chronicle_kinds.push(ChronicleKindDef {id,name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
        }
        Table {fed,peckish,hungry,poisoned,fish_savour,grain_savour,alert,jittery,withdrawal,tipsy,drunk,hungover,craving,homesick,alcohol,caffeine,bread,chowder,feast,coffee,ale,cider,loin,cress,tavern}
    }
}

#[cfg(test)]
mod table_tests {
    use super::*;
    use super::fixture::Table;
    use a2_base::{Permille, SimTime};
    use a2_content::{FactKindDef, FactType, VerbDef, VerbKind};
    use a2_protocol::{Act, Action, Turn, Window};
    use crate::state::{EventKind, FactKey, HabitState, Source};

    const P:PlayerId=PlayerId(0);
    const Q:PlayerId=PlayerId(1);

    fn laid()->(Content,Table) {let mut content=crate::tests::fixture();let table=fixture::lay(&mut content);(content,table)}
    /// A world with nothing scheduled and nobody fed, so each test sees only what it does.
    fn blank(content:&Content)->World {
        let mut world=World::new(content,&a2_battle::BattlePack::default(),7);
        world.queue.clear();for player in &mut world.players {player.conditions.clear();player.larder.ate_today=false;}
        world
    }
    fn world()->(World,Table) {let (content,table)=laid();(blank(&content),table)}
    fn held(world:&World,id:PlayerId)->Vec<(ConditionId,u8)> {world.players[id.index()].conditions.iter().map(|held|(held.kind,held.grade)).collect()}
    /// One act through the shared resolver, whatever the person was doing.
    fn act(world:&mut World,id:PlayerId,act:Act)->Result<(),Failure> {
        world.players[id.index()].activity=None;
        let report=world.apply(id,Turn {acts:vec![act],action:Action::Wait {minutes:30}});
        assert_eq!(report.action_failure,None);
        report.act_failures.into_iter().next().map_or(Ok(()),|(_,failure)|Err(failure))
    }
    fn told(world:&World,name:&str)->Vec<(Vec<PlayerId>,i32)> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).map(|event|(event.actors.clone(),event.value)).collect()}

    #[test]
    fn everyone_arrives_fed_and_a_pack_without_rules_for_eating_feeds_nobody() {
        let (content,table)=laid();
        let world=World::new(&content,&a2_battle::BattlePack::default(),7);
        for id in [P,Q] {assert_eq!(held(&world,id),[(table.fed,2)]);}
        world.validate_invariants().unwrap();
        let mut bare=World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7);
        assert!(bare.players.iter().all(|player|player.conditions.is_empty()));
        assert_eq!(bare.eat_or_drink(P,ItemKindId(1),2),Err(Failure::NotAllowedHere));
        assert!(!bare.too_drunk_to_work(P));
    }

    #[test]
    fn a_drink_taken_where_there_is_a_tavern_counts_toward_being_known_as_a_regular_there() {
        use a2_content::{Company, LifestyleDef, LifestyleSource, LifestyleUnit, PastimeDef, PastimeGift, PastimeNeed, TraitDef, TraitFamily};
        let (mut content,table)=laid();
        let regular=TraitId(u16::try_from(content.traits.len()).unwrap());
        content.traits.push(TraitDef {family:TraitFamily::Lifestyle,levels:vec!["Tavern regular".into()],..TraitDef::axis(regular,"tavern-regular")});
        content.pastimes.push(PastimeDef {id:PastimeId(0),name:"evening-drinking".into(),title:"An evening's drinking".into(),describe:String::new(),needs:Some(PastimeNeed::Tavern),fee:24,eases_per_hour:12,leaves:None,company:Company::Together,liked_by:Vec::new(),also_gives:Some(PastimeGift::Habit(table.alcohol))});
        content.lifestyles.push(LifestyleDef {earns:regular,source:LifestyleSource::Pastime(PastimeId(0)),unit:LifestyleUnit::Days,first:2,each:2,fades:false,lost_by:None});
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"lifestyle-earned".into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema("lifestyle-earned"),consequences:crate::tests::shipped_consequences("lifestyle-earned")});
        let mut world=blank(&content);
        world.players[0].sheet.age=30;
        world.add_graded(P,table.ale,2,3, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(P,table.coffee,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        world.eat_or_drink(P,table.ale,2).unwrap();world.eat_or_drink(P,table.ale,2).unwrap();world.eat_or_drink(P,table.coffee,2).unwrap();
        assert_eq!(world.players[0].nerve.leisure.level(regular),0,"two ales and a coffee in one day are one day's drinking");
        world.time=world.time.plus_minutes(1440);
        world.eat_or_drink(P,table.ale,2).unwrap();
        assert_eq!((world.players[0].nerve.leisure.level(regular),told(&world,"lifestyle-earned").len()),(1,1),"a second day of it makes a regular");
        // Out in the fields a drink is only a drink.
        let mut afield=blank(&content);
        afield.players[0].sheet.age=30;afield.players[0].body.location=LocationId(1);
        afield.add_graded(P,table.ale,2,1, Some(crate::ledger::Source::Birth)).unwrap();afield.eat_or_drink(P,table.ale,2).unwrap();
        assert!(afield.players[0].nerve.leisure.earning.is_empty());
    }

    #[test]
    fn a_creature_that_falls_leaves_the_ingredients_the_pack_says_come_from_it() {
        let (mut content,table)=laid();
        content.ingredients.iter_mut().find(|raw|raw.item==table.cress).unwrap().from=a2_content::Origin::Drop(MonsterId(0));
        content.materials_rules.game_grades=[0,0,1000,0,0];
        let mut world=blank(&content);
        let mut rng=world.chance_stream(RngTag::Drop,1,2);
        world.game_drops(&[P],MonsterId(0),&mut rng);
        assert!(world.players[0].larder.pantry.is_empty(),"nothing falls where the pack gives game no chance");
        std::sync::Arc::make_mut(&mut world.content).fare.as_mut().unwrap().game_chance=1000;
        world.game_drops(&[P],MonsterId(1),&mut rng);
        assert!(world.players[0].larder.pantry.is_empty(),"nor from a creature the pack names for nothing");
        world.game_drops(&[P],MonsterId(0),&mut rng);world.game_drops(&[P],MonsterId(0),&mut rng);
        assert_eq!(world.players[0].larder.pantry,[Graded {kind:table.cress,grade:3,qty:2}],"into the pantry of whoever felled it, at the grade it fell at");
    }

    #[test]
    fn a_dish_feeds_at_its_grade_and_gives_its_savour_at_half_when_it_was_eaten_lately() {
        let (mut world,table)=world();
        world.add_graded(P,table.chowder,4,3, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(P,table.bread,2,4, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(P,table.bread,1,1, Some(crate::ledger::Source::Birth)).unwrap();
        world.eat_or_drink(P,table.chowder,4).unwrap();
        assert_eq!(held(&world,P),[(table.fed,4),(table.fish_savour,4)]);
        world.eat_or_drink(P,table.chowder,4).unwrap();
        assert_eq!(held(&world,P),[(table.fed,4),(table.fish_savour,2)],"the same dish again: fed as well, savoured half as much");
        world.eat_or_drink(P,table.bread,2).unwrap();
        assert_eq!(held(&world,P),[(table.fed,2),(table.fish_savour,2),(table.grain_savour,2)],"another dish: its own savour whole, beside the one still held");
        // Three other meals later the first dish is fresh again; a crude dish repeated has no savour left to give.
        world.eat_or_drink(P,table.bread,2).unwrap();world.eat_or_drink(P,table.bread,2).unwrap();
        world.players[0].conditions.retain(|held|held.kind==table.fed);
        world.eat_or_drink(P,table.bread,1).unwrap();
        assert_eq!(held(&world,P),[(table.fed,1)]);
        world.eat_or_drink(P,table.chowder,4).unwrap();
        assert_eq!(held(&world,P),[(table.fed,4),(table.fish_savour,4)]);
        let larder=&world.players[0].larder;
        assert_eq!(larder.last_meals,[Some(table.chowder),Some(table.bread),Some(table.bread),Some(table.bread)]);
        assert_eq!((larder.tally.meals,larder.ate_today,larder.pantry.len()),(7,true,1));
        // Not in the pantry at that grade, not a thing to eat, not a grade: nothing happens.
        assert_eq!(world.eat_or_drink(P,table.chowder,4),Err(Failure::MissingItems));
        assert_eq!(world.eat_or_drink(P,table.bread,3),Err(Failure::MissingItems));
        assert_eq!(world.eat_or_drink(P,ItemKindId(0),2),Err(Failure::InvalidParams));
        assert_eq!(world.eat_or_drink(P,ItemKindId(999),2),Err(Failure::InvalidParams));
        assert_eq!(world.players[0].larder.tally.meals,7);
        assert_eq!((world.chronicle.len(),told(&world,"taste-of-home").len()),(1,1),"a meal is routine: only the first taste of home was told");
        world.validate_invariants().unwrap();
        // The observation says what was eaten lately, the latest first.
        assert_eq!(world.observe(P).me.larder.last_meals,[table.chowder,table.bread,table.bread,table.bread]);
    }

    #[test]
    fn something_raw_stops_the_hunger_gives_nothing_and_may_bring_on_its_risk() {
        let struck=|chance:u16,kind:fn(&Table)->ItemKindId|{
            let (mut content,table)=laid();content.fare.as_mut().unwrap().raw_risk=chance;
            let mut world=blank(&content);
            world.apply_condition(P,table.hungry,1);world.add_graded(P,kind(&table),2,1, Some(crate::ledger::Source::Birth)).unwrap();
            world.eat_or_drink(P,kind(&table),2).unwrap();
            assert!(!world.players[0].larder.ate_today&&world.players[0].larder.tally.meals==0,"it is no proper meal");
            (held(&world,P),table)
        };
        let (after,table)=struck(1000,|table|table.loin);assert_eq!(after,[(table.poisoned,1)]);
        let (after,table)=struck(0,|table|table.loin);assert_eq!(after,[(table.peckish,1)]);
        let (after,table)=struck(1000,|table|table.cress);assert_eq!(after,[(table.peckish,1)],"what carries no risk never brings one on");
        // At the authored chance some servings strike and some do not, each on its own draw.
        let (mut world,table)=world();
        world.add_graded(P,table.loin,2,40, Some(crate::ledger::Source::Birth)).unwrap();
        let mut sick=0;
        for _ in 0..40 {world.eat_or_drink(P,table.loin,2).unwrap();sick+=u32::from(held(&world,P)==[(table.poisoned,1)]);}
        assert!((3..=20).contains(&sick),"{sick} of 40 at one in four");
    }

    #[test]
    fn a_shop_sells_food_into_the_pantry_at_its_grade_and_the_house_dish_a_grade_better() {
        let (mut world,table)=world();
        let report=world.apply(P,Turn {acts:vec![Act::Buy {vendor:table.tavern,item:table.bread,qty:3},Act::Buy {vendor:table.tavern,item:table.chowder,qty:1},Act::Buy {vendor:table.tavern,item:table.cider,qty:1},Act::Buy {vendor:table.tavern,item:table.cress,qty:2},Act::Consume {kind:table.chowder,grade:3}],action:Action::Wait {minutes:30}});
        assert_eq!((report.act_failures,report.action_failure),(Vec::new(),None));
        assert_eq!(world.players[0].larder.pantry.iter().map(|held|(held.kind,held.grade,held.qty)).collect::<Vec<_>>(),[(table.bread,2,3),(table.cider,3,1),(table.cress,2,2)]);
        assert_eq!(held(&world,P),[(table.fed,3),(table.fish_savour,3)]);
        let tally=world.players[0].larder.tally;
        assert_eq!((world.players[0].wallet,tally.spent_food,tally.spent_drink,world.money_sinks),(300-12-20-14-6,38,14,52));
        assert!(told(&world,"buy").is_empty(),"what is bought to eat is counted, not chronicled");
        assert!(world.players[0].inventory.keys().all(|kind|*kind==ItemKindId(1)),"none of it is carried as a stack");
        world.validate_invariants().unwrap();
        // Refused whole: not sold here, not enough col, none asked for, and from somewhere else.
        for (refused,failure) in [(Act::Buy {vendor:table.tavern,item:table.loin,qty:1},Failure::MissingItems),(Act::Buy {vendor:table.tavern,item:table.feast,qty:9},Failure::InsufficientCol),(Act::Buy {vendor:table.tavern,item:table.bread,qty:0},Failure::InvalidParams)] {
            let before=world.players[0].clone();
            assert_eq!(act(&mut world,P,refused),Err(failure));
            assert_eq!((world.players[0].wallet,&world.players[0].larder),(before.wallet,&before.larder));
        }
        world.players[0].body.location=LocationId(1);
        assert_eq!(act(&mut world,P,Act::Buy {vendor:table.tavern,item:table.bread,qty:1}),Err(Failure::NotAtLocation));
        // The potion on the same shelf is bought as it always was.
        world.players[0].body.location=LocationId(0);
        act(&mut world,P,Act::Buy {vendor:VendorId(0),item:ItemKindId(1),qty:1}).unwrap();
        assert_eq!((world.players[0].larder.pantry.iter().find(|held|held.kind==ItemKindId(1)).map(|held|(held.grade,held.qty)),told(&world,"buy").len()),(Some((a2_content::making::PLAIN,1)),1),"plain, as a shop's are");
        world.validate_invariants().unwrap();
        // A snapshot keeps all of it.
        let restored=World::restore(&world.content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap();
        assert_eq!((restored.hash(),&restored.players[0].larder),(world.hash(),&world.players[0].larder));
    }

    #[test]
    fn what_a_tavern_sells_to_eat_and_drink_is_seen_there_and_not_remembered() {
        let (mut content,table)=laid();
        content.facts.push(FactKindDef {id:FactKindId(0),name:"vendor-price".into(),args:vec![FactType::Location,FactType::Item],value:FactType::Col,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("vendor-price".into()),track:false,floor:1,cap:40});
        let mut world=blank(&content);
        world.players[0].inventory.insert(ItemKindId(1),1);
        world.observe_facts(P);
        let priced:Vec<u32>=world.players[0].beliefs.iter().map(|belief|belief.key.b).collect();
        assert_eq!(priced,[1],"the price of the potion they carry is worth knowing elsewhere; the board is read where it hangs");
        let board:Vec<ItemKindId>=world.observe(P).here.vendors.iter().find(|vendor|vendor.vendor==table.tavern).unwrap().stock.iter().map(|stock|stock.kind).collect();
        assert_eq!(board,fixture::PRICES.map(|(index,_)|ItemKindId(table.bread.0+index)));
    }

    #[test]
    fn a_cup_wakes_a_second_jangles_and_each_feeds_the_habit() {
        let (mut world,table)=world();
        world.add_graded(P,table.coffee,2,3, Some(crate::ledger::Source::Birth)).unwrap();
        world.eat_or_drink(P,table.coffee,2).unwrap();
        assert_eq!((held(&world,P),world.habit_level(P,table.caffeine)),(vec![(table.alert,1)],100));
        world.eat_or_drink(P,table.coffee,2).unwrap();
        assert_eq!((held(&world,P),world.habit_level(P,table.caffeine)),(vec![(table.jittery,1)],200));
        world.eat_or_drink(P,table.coffee,2).unwrap();
        assert_eq!(held(&world,P),[(table.jittery,1)]);
        // Once it has worn off a cup wakes again; and it is what ends going without.
        world.players[0].conditions.clear();world.apply_condition(P,table.withdrawal,1);
        world.add_graded(P,table.coffee,2,1, Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(P,table.coffee,2).unwrap();
        assert_eq!(held(&world,P),[(table.alert,1)]);
        assert_eq!((world.players[0].larder.tally.cups,world.players[0].larder.drunk_today,world.habit_level(P,table.alcohol)),(4,0,0));
    }

    #[test]
    fn drink_makes_tipsy_then_drunk_against_a_persons_own_measure_and_drunk_ends_hungover() {
        let (mut world,table)=world();
        world.add_graded(P,table.ale,2,12, Some(crate::ledger::Source::Birth)).unwrap();
        let mut states=Vec::new();
        for _ in 0..4 {world.eat_or_drink(P,table.ale,2).unwrap();states.push(held(&world,P));}
        assert_eq!(states,[vec![(table.tipsy,1)],vec![(table.tipsy,1)],vec![(table.tipsy,1)],vec![(table.drunk,1)]],"the first ale and the fourth");
        assert!(world.too_drunk_to_work(P)&&!world.too_drunk_to_work(Q));
        assert_eq!(told(&world,"first-drunk"),[(vec![P],0)]);
        let tally=world.players[0].larder.tally;
        assert_eq!((tally.drinks,tally.drunk_days,world.players[0].larder.drunk_today,world.habit_level(P,table.alcohol)),(4,1,1000,200));
        // Drunk runs out into the morning after, by the condition's own chain.
        world.run_until(SimTime(240));
        assert_eq!(held(&world,P),[(table.hungover,1)]);
        // With the habit at its tolerance threshold, the same four ales another day are not enough.
        world.players[0].larder.drunk_today=0;world.players[0].conditions.clear();world.players[0].habits[0].level=400;
        for _ in 0..4 {world.eat_or_drink(P,table.ale,2).unwrap();}
        assert_eq!(held(&world,P),[(table.tipsy,1)]);
        for _ in 0..2 {world.eat_or_drink(P,table.ale,2).unwrap();}
        assert_eq!(held(&world,P),[(table.drunk,1)],"half as much again");
        assert_eq!((told(&world,"first-drunk").len(),world.players[0].larder.tally.drunk_days),(1,2),"drunk again is counted and not told again");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn nobody_under_the_drinking_age_is_served_alcohol() {
        let (mut world,table)=world();
        world.players[0].sheet.age=19;
        for kind in [table.ale,table.coffee] {world.add_graded(P,kind,2,1, Some(crate::ledger::Source::Birth)).unwrap();}
        assert_eq!(world.eat_or_drink(P,table.ale,2),Err(Failure::NotAllowedHere));
        assert_eq!((world.players[0].larder.pantry.len(),world.habit_level(P,table.alcohol),held(&world,P)),(2,0,Vec::new()),"and the ale is still theirs");
        world.eat_or_drink(P,table.coffee,2).unwrap();
        world.players[0].sheet.age=20;world.eat_or_drink(P,table.ale,2).unwrap();
        assert_eq!(held(&world,P),[(table.alert,1),(table.tipsy,1)]);
    }

    #[test]
    fn hunger_is_the_floor_and_a_day_is_fed_when_a_dish_was_eaten_in_it() {
        let (content,table)=laid();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        // Nobody decides anything: only the days turn and the conditions run.
        world.queue.retain(|_,event|!matches!(event,EventKind::Wake {..}));
        // Midnight is at minute 360. P eats on the second day and Q never does.
        world.run_until(SimTime(360+600));
        world.add_graded(P,table.bread,2,1, Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(P,table.bread,2).unwrap();
        world.run_until(SimTime(360+2*1440+1));
        assert_eq!((world.players[0].larder.tally.days,world.players[0].larder.tally.fed_days),(3,2),"the day of arrival and the day of the bread");
        assert_eq!((world.players[1].larder.tally.days,world.players[1].larder.tally.fed_days),(3,1));
        // Five more days of nothing: both are hungry at every hour, and both are alive.
        for hour in 0..5*24 {
            world.run_until(SimTime(360+2*1440+1+hour*60));
            for id in [P,Q] {assert_eq!(held(&world,id),[(table.hungry,1)],"hour {hour}");}
        }
        assert!(world.players.iter().all(|player|player.is_alive()&&player.body.hp==player.body.hp_max));
        world.validate_invariants().unwrap();
        // One meal and it is over.
        world.add_graded(Q,table.bread,2,1, Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(Q,table.bread,2).unwrap();
        assert_eq!(held(&world,Q),[(table.fed,2),(table.grain_savour,2)]);
    }

    #[test]
    fn left_to_themselves_people_of_the_shipped_world_buy_their_meals_and_eat_them() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();
        content.population.count=12;
        let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
        let mut world=World::new(&content,&battle,42);
        world.run_until(SimTime(360+3*1440+1));
        let tallies:Vec<Tally>=world.players.iter().map(|player|player.larder.tally).collect();
        let sum=|of:fn(&Tally)->u32|tallies.iter().map(of).sum::<u32>();
        let (days,fed,meals,spent)=(sum(|tally|u32::from(tally.days)),sum(|tally|u32::from(tally.fed_days)),sum(|tally|u32::from(tally.meals)),sum(|tally|tally.spent_food));
        assert!(fed*4>=days*3,"{fed} of {days} person-days had a proper meal");
        assert!(meals>=fed&&spent>0&&u64::from(spent)<=world.money_sinks);
        assert!(world.players.iter().any(|player|player.larder.pantry.iter().any(|held|content.items[held.kind.index()].kind==ItemKind::Food)),"somebody keeps a meal by for the road");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn the_genuine_dish_of_ones_own_home_does_many_times_what_a_meal_does_and_nobody_elses_does_not() {
        let (mut content,table)=laid();content.comfort_foods.push("another dish".into());
        content.dishes.iter_mut().find(|dish|dish.item==table.chowder).unwrap().genuine=true;
        let mut world=blank(&content);
        for id in [P,Q] {world.add_graded(id,table.chowder,4,1, Some(crate::ledger::Source::Found)).unwrap();}
        world.players[1].sheet.comfort_food=ComfortFoodId(1);
        let lasts=|world:&World,id:PlayerId,condition:ConditionId|world.players[id.index()].conditions.iter().find(|held|held.kind==condition).map(|held|held.until.0-world.time.0);
        world.eat_or_drink(P,table.chowder,4).unwrap();world.eat_or_drink(Q,table.chowder,4).unwrap();
        let multiple=u32::from(content.fare.as_ref().unwrap().favourite_multiple);
        assert_eq!((lasts(&world,P,table.fed),lasts(&world,P,table.fish_savour)),(Some(600*multiple),Some(600*multiple)),"their own favourite lasts many times as long");
        assert_eq!((lasts(&world,Q,table.fed),lasts(&world,Q,table.fish_savour)),(Some(600),Some(600)),"another's favourite is a good meal and no more");
    }

    #[test]
    fn a_chest_now_and_then_also_holds_a_genuine_dish_of_home_and_never_a_plain_one() {
        let (mut content,table)=laid();
        let odds=|content:&mut Content,odds:u16|content.fare.as_mut().unwrap().favourite_odds=odds;
        let open=|world:&mut World|{let mut rng=world.chance_stream(crate::rng::RngTag::Chest,0,1);world.find_favourite_in_chest(P,&mut rng);};
        let pantry=|world:&World|world.players[0].larder.pantry.iter().map(|held|(held.kind,held.grade,held.qty)).collect::<Vec<_>>();
        // No genuine dish in the pack, however good the odds: nothing is found.
        odds(&mut content,1000);
        let mut world=blank(&content);open(&mut world);assert!(pantry(&world).is_empty());
        // One that is, at odds of nothing: nothing; at certain odds: it, at the grade of a meal to remember.
        content.dishes.iter_mut().find(|dish|dish.item==table.chowder).unwrap().genuine=true;
        odds(&mut content,0);let mut world=blank(&content);open(&mut world);assert!(pantry(&world).is_empty());
        odds(&mut content,1000);let mut world=blank(&content);open(&mut world);
        assert_eq!(pantry(&world),[(table.chowder,content.fare.as_ref().unwrap().fine_grade,1)]);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn the_food_of_home_well_made_lifts_homesickness_and_a_rare_dish_is_remembered_once() {
        let (mut content,table)=laid();content.comfort_foods.push("another dish".into());
        let mut world=blank(&content);
        for id in [P,Q] {world.apply_condition(id,table.homesick,1);world.add_graded(id,table.chowder,3,2, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(id,table.chowder,2,1, Some(crate::ledger::Source::Birth)).unwrap();}
        // Made plainly it is only a meal.
        world.eat_or_drink(P,table.chowder,2).unwrap();
        assert!(held(&world,P).contains(&(table.homesick,1))&&told(&world,"taste-of-home").is_empty());
        world.eat_or_drink(P,table.chowder,3).unwrap();
        assert!(!held(&world,P).contains(&(table.homesick,1)));
        assert_eq!(told(&world,"taste-of-home"),[(vec![P],i32::from(table.chowder.0))]);
        // Again, with nothing to lift: not told twice. Someone whose home is another dish is only fed.
        world.eat_or_drink(P,table.chowder,3).unwrap();
        world.players[1].sheet.comfort_food=ComfortFoodId(1);world.eat_or_drink(Q,table.chowder,3).unwrap();
        assert_eq!(told(&world,"taste-of-home").len(),1);assert!(held(&world,Q).contains(&(table.homesick,1)));
        // The end the lifted condition had scheduled comes and goes.
        // The sitting is over before the day turns.
        for id in [P,Q] {world.end_sitting(id);}
        world.validate_invariants().unwrap();world.run_until(SimTime(720));world.validate_invariants().unwrap();
        world.add_graded(P,table.feast,2,2, Some(crate::ledger::Source::Birth)).unwrap();
        world.eat_or_drink(P,table.feast,2).unwrap();world.eat_or_drink(P,table.feast,2).unwrap();
        assert_eq!(told(&world,"fine-meal"),[(vec![P],i32::from(table.feast.0))]);
    }

    #[test]
    fn dependence_is_told_when_it_is_crossed_and_getting_out_when_the_habit_lifts() {
        let (mut world,table)=world();
        world.add_graded(P,table.ale,2,20, Some(crate::ledger::Source::Birth)).unwrap();
        world.eat_or_drink(P,table.ale,2).unwrap();world.players[0].habits[0].level=600;world.eat_or_drink(P,table.ale,2).unwrap();
        assert!(told(&world,"became-dependent").is_empty());
        world.eat_or_drink(P,table.ale,2).unwrap();
        assert_eq!((world.habit_level(P,table.alcohol),told(&world,"became-dependent")),(700,vec![(vec![P],i32::from(table.alcohol.0))]));
        // Fading under the threshold and drinking back over it is the same dependence.
        world.players[0].habits[0].level=650;world.eat_or_drink(P,table.ale,2).unwrap();
        assert_eq!(told(&world,"became-dependent").len(),1);
        // Dry for its three days, the habit lifts at the third midnight, and that is told.
        world.players[0].habits[0].level=760;
        world.schedule(SimTime(360),EventKind::DayStart);
        world.run_until(SimTime(360+1440));
        assert!(world.players[0].larder.hooked_on_drink&&told(&world,"got-out").is_empty());
        assert!(held(&world,P).contains(&(table.craving,1)),"a day without is felt");
        world.run_until(SimTime(360+2*1440));
        assert_eq!((world.players[0].habits.clone(),told(&world,"got-out")),(Vec::<HabitState>::new(),vec![(vec![P],i32::from(table.alcohol.0))]));
        assert!(!world.players[0].larder.hooked_on_drink);
        world.run_until(SimTime(360+3*1440));assert_eq!(told(&world,"got-out").len(),1);
        world.validate_invariants().unwrap();
    }

    /// Both at the evening session of a tavern, each deciding for themself, with `speaker`
    /// keeping one thing a guarded person keeps.
    fn session(share:ShareMode)->(World,Table,FactKey) {
        let (mut content,table)=laid();
        content.locations[0].tavern_sessions=vec![(1140,1260)];content.tuning.hop_decay=1000;
        content.verbs.push(VerbDef {id:VerbId(0),name:"hang-out".into(),kind:VerbKind::Action,resolver:"hang-out".into(),describe:"Hang out".into(),min_minutes:1,max_minutes:360,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        for (name,secrecy) in [("kept",300),("open",0)] {
            let id=FactKindId(u16::try_from(content.facts.len()).unwrap());
            content.facts.push(FactKindDef {id,name:name.into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::new(secrecy),news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:40});
        }
        let mut world=blank(&content);
        for (slot,id) in [P,Q].into_iter().enumerate() {world.setup_external(id,u16::try_from(slot).unwrap()).unwrap();}
        let secret=FactKey {kind:FactKindId(0),a:1,b:0};
        for key in [secret,FactKey {kind:FactKindId(1),a:1,b:0}] {world.players[0].beliefs.push(Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:3,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});}
        world.players[0].policy.share=share;
        (world,table,secret)
    }
    fn sit(world:&mut World) {
        for id in [P,Q] {assert_eq!(world.apply(id,Turn {acts:Vec::new(),action:Action::HangOut {slot:0}}).action_failure,None);}
        world.run_until(SimTime(180));
    }

    #[test]
    fn someone_drunk_at_a_tavern_session_lets_slip_what_they_keep_to_those_there() {
        let (mut world,table,secret)=session(ShareMode::Guarded);
        world.apply_condition(P,table.drunk,1);
        sit(&mut world);
        let heard=world.players[1].beliefs.iter().find(|belief|belief.key==secret).expect("the table heard it");
        assert_eq!((heard.value,heard.source.clone(),heard.hops),(3,Source::Told(P),1),"an ordinary telling");
        assert_eq!(told(&world,"secret-slipped"),[(vec![P,Q],0)]);
        assert_eq!(world.players[1].beliefs.len(),1,"only the one thing");
        world.validate_invariants().unwrap();
        // Sober, the same person at the same table keeps it.
        let (mut world,_,secret)=session(ShareMode::Guarded);
        sit(&mut world);
        assert!(!world.players[1].beliefs.iter().any(|belief|belief.key==secret)&&told(&world,"secret-slipped").is_empty());
        // Someone who keeps nothing has nothing to let slip.
        let (mut world,table,_)=session(ShareMode::Open);
        world.apply_condition(P,table.drunk,1);
        sit(&mut world);
        assert!(told(&world,"secret-slipped").is_empty());
        // And it is a chance: at none, nothing is said.
        let (mut world,table,secret)=session(ShareMode::Guarded);
        std::sync::Arc::make_mut(&mut world.content).fare.as_mut().unwrap().slip_chance=0;
        world.apply_condition(P,table.drunk,1);
        sit(&mut world);
        assert!(!world.players[1].beliefs.iter().any(|belief|belief.key==secret));
    }

    #[test]
    fn what_is_agreed_drunk_is_a_promise_made_drunk_and_binds_like_any_other() {
        let agreed=|drunk:bool|{
            let (mut world,table)=world();
            if drunk {world.apply_condition(Q,table.drunk,1);}
            world.propose(P,Q,Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(60),end:SimTime(120)}},None).unwrap();
            let message=*world.players[1].standing.inbox.last().unwrap();
            let report=world.apply(Q,Turn {acts:vec![Act::Reply {message,accept:true}],action:Action::Wait {minutes:30}});
            assert_eq!((report.act_failures,report.action_failure),(Vec::new(),None));
            let commitment=world.standing.messages[message.index()].commitment;
            assert_eq!(world.standing.commitments.get(commitment.index()).expect("commitment ID is valid").phase,crate::state::CPhase::Open);
            let promises:Vec<_>=world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="drunk-promise").map(|event|(event.actors.clone(),event.commitment)).collect();
            (promises,commitment)
        };
        let (promises,commitment)=agreed(true);
        assert_eq!(promises,[(vec![Q,P],Some(commitment))],"the one who agreed, then the one they agreed with");
        assert!(agreed(false).0.is_empty());
        // A refusal promises nothing.
        let (mut content,table)=laid();
        content.rel_rules.push(a2_content::RelRuleDef {id:RelRuleId(1),name:"refused-my-proposal".into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});
        let mut world=blank(&content);
        world.apply_condition(Q,table.drunk,1);
        world.propose(P,Q,Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(60),end:SimTime(120)}},None).unwrap();
        let message=*world.players[1].standing.inbox.last().unwrap();
        act(&mut world,Q,Act::Reply {message,accept:false}).unwrap();
        assert!(told(&world,"drunk-promise").is_empty());
    }
    #[test]
    fn economy_shipped_quotes_pay_cooks_without_an_instant_resale_loop() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content=a2_cardinal::compile(&directory).unwrap();
        let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
        let town=content.locations.iter().find(|location|location.name=="Town of Beginnings").unwrap().id;
        let pepper=content.items.iter().find(|item|item.name=="Black Pepper").unwrap().id;
        let fish_names=["Mud Minnow","Pond Loach","Silver Sardine","River Dace","Brown Perch","Pond Carp","Crayfish"];
        let ordinary:Vec<_>=content.items.iter().filter(|item|fish_names.contains(&item.name.as_str())).map(|item|item.id).collect();
        assert_eq!(ordinary.len(),fish_names.len());
        assert!(content.vendors.iter().all(|vendor|vendor.stock.iter().all(|stock|!ordinary.contains(&stock.item))),"ordinary fish have no authored or generated NPC purchase source");
        let mut world=World::new(&content,&battle,1);
        let neutral=world.players.iter().find(|player|player.body.location==town&&world.stat(player.id,a2_content::stats::Stat::Haggle,0)==0).unwrap().id;
        let observed=world.observe(neutral);
        // No shop sells a cooked dish: what can be eaten for the least is the plainest thing a grocer sells to be cooked.
        let cheapest=observed.here.vendors.iter().flat_map(|vendor|&vendor.stock).filter(|quote|content.ingredient(quote.kind).is_some_and(|raw|raw.group.is_some_and(|group|!matches!(group,a2_content::FoodGroup::Bait|a2_content::FoodGroup::Spice)))&&quote.buy_price>0).map(|quote|quote.buy_price).min().unwrap();
        assert_eq!(cheapest,3,"basic food remains at its actual public price");
        assert_eq!(cheapest*2+observed.here.inn.as_ref().unwrap().fee,16);
        for place in content.towns.iter().filter(|place|content.runtime.floor_of(place.location)==1) {
            world.players[neutral.index()].body.location=place.location;
            let observed=world.observe(neutral);
            assert!(observed.here.vendors.iter().flat_map(|vendor|&vendor.stock).all(|quote|!ordinary.contains(&quote.kind)),"no local quote manufactures a raw-fish shelf");
            let cheapest=observed.here.vendors.iter().flat_map(|vendor|&vendor.stock).filter(|quote|content.ingredient(quote.kind).is_some_and(|raw|raw.group.is_some_and(|group|!matches!(group,a2_content::FoodGroup::Bait|a2_content::FoodGroup::Spice)))&&quote.buy_price>0).map(|quote|quote.buy_price).min().unwrap();
            assert_eq!(cheapest,3,"each first-floor town retains the basic public makings of a meal");
        }
        world.players[neutral.index()].body.location=town;
        let sharp=content.traits.iter().find(|trait_|trait_.name=="sharp-dealer").unwrap().id;
        let easy=content.traits.iter().find(|trait_|trait_.name=="easy-mark").unwrap().id;
        let regular=content.traits.iter().find(|trait_|trait_.name=="market-regular").unwrap().id;
        let trader=world.players.iter().find(|player|player.body.location==town&&!content.backgrounds[player.sheet.background.index()].grants.iter().any(|(kind,_)|*kind==easy)).unwrap().id;
        let player=&mut world.players[trader.index()];
        player.sheet.traits.retain(|(kind,_)|*kind!=easy);
        player.sheet.hold(sharp,5);
        player.sheet.budget=u8::try_from(a2_content::sheet::cost(&content,&player.sheet)).unwrap();
        a2_content::sheet::validate(&content,&player.sheet).unwrap();
        player.nerve.leisure.lifestyle.retain(|(kind,_)|*kind!=regular);
        player.nerve.leisure.lifestyle.push((regular,5));player.nerve.leisure.lifestyle.sort_by_key(|(kind,_)|*kind);
        let (rule_index,rule)=content.lifestyles.iter().enumerate().find(|(_,rule)|rule.earns==regular).unwrap();
        let count=u32::from(rule.first)+4*u32::from(rule.each);
        let count=if rule.unit==a2_content::LifestyleUnit::Hours {count*60} else {count};
        let rule_index=u8::try_from(rule_index).unwrap();
        player.nerve.leisure.earning.retain(|entry|entry.rule!=rule_index);
        player.nerve.leisure.earning.push(crate::life::leisure::Earning {rule:rule_index,days:32,count:u16::try_from(count).unwrap(),last_day:world.time.day()});
        player.nerve.leisure.earning.sort_by_key(|entry|entry.rule);
        assert_eq!(world.stat(trader,a2_content::stats::Stat::Haggle,0),10,"both authored positive modifiers at their legal maximum");
        let observed=world.observe(trader);
        let (vendor,quote)=observed.here.vendors.iter().find_map(|vendor|vendor.stock.iter().find(|quote|quote.kind==pepper).map(|quote|(vendor.vendor,quote))).unwrap();
        let listed=content.vendors[vendor.index()].stock.iter().find(|stock|stock.item==pepper).unwrap().price;
        assert!(quote.buy_price<u32::from(listed),"a sharp dealer is quoted under the listed price");
        let before=world.players[trader.index()].wallet;
        act(&mut world,trader,Act::Buy {vendor,item:pepper,qty:1}).unwrap();
        let bought=world.players[trader.index()].larder.pantry.iter().find(|held|held.kind==pepper).unwrap();
        assert_eq!((bought.grade,bought.qty),(content.fare.as_ref().unwrap().shop_grade,1),"the purchase is at the shop's plain grade, never a crafted trophy");
        let after_buy=world.players[trader.index()].wallet;
        assert_eq!(before-after_buy,quote.buy_price);
        act(&mut world,trader,Act::Sell {vendor,item:pepper,qty:1}).unwrap();
        let after_sell=world.players[trader.index()].wallet;
        assert!(after_sell-after_buy<quote.buy_price);
        assert!(after_sell<=before,"buying and immediately reselling cannot mint col");
        world.validate_invariants().unwrap();
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn world()->World {World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7)}

    #[test]
    fn a_pantry_keeps_one_entry_for_each_kind_and_grade_in_order() {
        let mut world=world();let me=PlayerId(0);
        let (blade,draught)=(ItemKindId(0),ItemKindId(1));
        world.add_graded(me,draught,3,2, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(me,blade,5,1, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(me,draught,1,4, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(me,draught,3,5, Some(crate::ledger::Source::Birth)).unwrap();
        let held=|world:&World|world.players[me.index()].larder.pantry.iter().map(|held|(held.kind,held.grade,held.qty)).collect::<Vec<_>>();
        assert_eq!(held(&world),[(blade,5,1),(draught,1,4),(draught,3,7)]);
        world.validate_larder().unwrap();
        assert_eq!(world.take_graded(me,draught,3,8, Some(crate::ledger::Loss::Used)),Err(Failure::MissingItems));
        assert_eq!(world.take_graded(me,draught,2,1, Some(crate::ledger::Loss::Used)),Err(Failure::MissingItems));
        world.take_graded(me,draught,3,3, Some(crate::ledger::Loss::Used)).unwrap();world.take_graded(me,blade,5,1, Some(crate::ledger::Loss::Used)).unwrap();
        assert_eq!(held(&world),[(draught,1,4),(draught,3,4)],"an entry that is emptied is gone");
        for (kind,grade,qty) in [(draught,0,1),(draught,6,1),(draught,3,0),(ItemKindId(999),3,1)] {assert_eq!(world.add_graded(me,kind,grade,qty, Some(crate::ledger::Source::Birth)),Err(Failure::InvalidParams));}
        assert_eq!(world.add_graded(me,draught,3,u16::MAX, Some(crate::ledger::Source::Birth)),Err(Failure::InvalidParams));
        assert_eq!(world.take_graded(me,draught,3,0, Some(crate::ledger::Loss::Used)),Err(Failure::InvalidParams));
        assert_eq!(held(&world),[(draught,1,4),(draught,3,4)],"a refusal changes nothing");
    }

    #[test]
    fn a_pantry_is_full_at_its_bound() {
        let mut world=world();let me=PlayerId(0);
        let content=std::sync::Arc::make_mut(&mut world.content);
        let fill=u16::try_from(MAX_PANTRY).unwrap();
        while content.items.len()<MAX_PANTRY {let mut item=content.items[1].clone();item.id=ItemKindId(u16::try_from(content.items.len()).unwrap());content.items.push(item);}
        world.ledger.items.resize(world.content.items.len(),crate::ledger::Flow::default());
        for kind in 0..fill {world.add_graded(me,ItemKindId(kind),1+u8::try_from(kind%5).unwrap(),1, Some(crate::ledger::Source::Birth)).unwrap();}
        assert_eq!(world.players[me.index()].larder.pantry.len(),MAX_PANTRY);
        assert_eq!(world.add_graded(me,ItemKindId(0),5,1, Some(crate::ledger::Source::Birth)),Err(Failure::InvalidParams),"no room for another kind and grade");
        world.add_graded(me,ItemKindId(0),1,9, Some(crate::ledger::Source::Birth)).unwrap();
        world.validate_larder().unwrap();
        world.players[me.index()].larder.pantry[0].qty=0;
        assert_eq!(world.validate_larder(),Err("pantry violated".into()));
    }

}
