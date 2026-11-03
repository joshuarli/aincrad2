//! The water: the waters of the world and what is fished from them, how a line is
//! worked hour by hour, and what an angler keeps of the time spent.
use crate::tuning_trace::SkillLearningSource;

use crate::receipt::Receipt;
use std::sync::Arc;
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_base::fixed::mul_div;
use a2_content::{CatchDef, Content, ItemKind, ItemRarity, Origin, PastimeNeed, ToolDef, ToolKind};
use a2_content::runtime::{FactName, SkillName, VerbName};
use a2_content::stats::Stat;
use a2_protocol::{Failure, WaterHere};
use serde::{Deserialize, Serialize};
use crate::rng::RngTag;
use a2_content::DrawKind;
use crate::chance::Odds;
use crate::state::*;
use crate::World;
pub(crate) use a2_model::reckon::{graded_worth, bites_at, has_a_secret, wants_a_rod};

/// The most kinds of fish one angler keeps a best catch of.
pub const MAX_RECORDS:usize=12;
/// The best an angler has done with one kind of fish: the highest grade landed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Record { pub fish:ItemKindId, pub grade:u8 }
/// What a person's time by the water comes to: hours with a line, fish landed, fish
/// passed to someone else in trade and how many of those went to someone who cooks, fish
/// sold to a vendor and the col that brought, and the catches worth remembering,
/// ascending by fish. Only a fish that is rare, or one landed at the best grade there
/// is, is remembered.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Angling { pub hours:u16, pub caught:u16, pub traded:u16, pub to_cooks:u16, pub sold:u16, pub earned:u32, pub records:Vec<Record> }
impl Angling {
    pub(crate) fn backing(&self)->u64 {
        let Angling {hours:_,caught:_,traded:_,to_cooks:_,sold:_,earned:_,records}=self;
        crate::memory::vec_backing(records)
    }
}
/// What a water has given since the world began, kept for the telling and read by no
/// rule: hours fished and hours that brought nothing, fish landed by rarity and then by
/// grade, and how often its named fish was hooked, lost and landed.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct WaterTally { pub hours:u32, pub empty:u32, pub caught:[[u32;5];6], pub hooked:u16, pub lost:u16, pub landed:u16 }
impl WaterTally {
    pub(crate) fn accumulate_delta(&mut self,before:&Self,after:&Self)->Result<(),()> {
        let Self {hours,empty,caught,hooked,lost,landed}=self;
        macro_rules! add {($held:expr,$before:expr,$after:expr)=>{*$held=($held).checked_add(($after).checked_sub($before).ok_or(())?).ok_or(())?;};}
        add!(hours,before.hours,after.hours);add!(empty,before.empty,after.empty);
        add!(hooked,before.hooked,after.hooked);add!(lost,before.lost,after.lost);add!(landed,before.landed,after.landed);
        for ((held,before),after) in caught.iter_mut().zip(&before.caught).zip(&after.caught) {
            for ((held,before),after) in held.iter_mut().zip(before).zip(after) {add!(held,*before,*after);}
        }
        Ok(())
    }
}

fn rarity_of(content:&Content,fish:ItemKindId)->ItemRarity {content.items[fish.index()].rarity}
/// Draws for the search of a place sit past every hour an episode could hold.
const SEARCH_DRAW:u64=1<<32;

impl World {
    fn hidden_water_key(&self,water:WaterId)->Option<FactKey> {self.content.runtime.fact(FactName::HiddenWater).map(|kind|FactKey {kind,a:u32::from(water.0),b:0})}
    /// Whether a water is somewhere this person could go and fish: it is plain to
    /// anyone, or they have found it or been told of it.
    pub(crate) fn knows_water(&self,player:&Player,water:WaterId)->bool {
        !self.content.waters[water.index()].hidden||self.hidden_water_key(water).is_some_and(|key|player.beliefs.binary_search_by_key(&key,|belief|belief.key).is_ok_and(|at|player.beliefs[at].value!=0))
    }
    /// The rods someone holds, carried loose or as things of their own.
    fn rods_held(&self,player:&Player)->impl Iterator<Item=&ToolDef> {
        self.content.tools.iter().filter(move |tool|tool.kind==ToolKind::Rod&&(player.inventory.contains_key(&tool.item)||player.unique_items.iter().any(|item|self.items[item.index()].kind==tool.item)))
    }
    /// What the best rod someone holds adds to the grade of a catch; nothing, with a bare line.
    pub(crate) fn rod_shift(&self,player:&Player)->u8 {self.rods_held(player).map(|tool|tool.grade_shift).max().unwrap_or(0)}
    fn rod_holds(&self,player:&Player,fish:ItemKindId)->bool {!wants_a_rod(&self.content,fish)||self.rods_held(player).any(|tool|tool.opens.contains(&fish))}
    /// Bait is whatever of its kind the angler has by them, in the pantry or carried loose.
    fn holds_bait(&self,player:&Player,bait:ItemKindId)->bool {player.larder.pantry.iter().any(|held|held.kind==bait)||player.inventory.contains_key(&bait)}
    /// Spends one bait, the poorest in the pantry first and then what is carried loose.
    fn spend_bait(&mut self,id:PlayerId,bait:ItemKindId) {
        let poorest=self.players[id.index()].larder.pantry.iter().find(|held|held.kind==bait).map(|held|held.grade);
        match poorest {
            Some(grade)=>self.take_graded(id,bait,grade,1, Some(crate::ledger::Loss::Used)).expect("the bait was seen in the pantry"),
            None=>self.consume(id,bait,1, Some(crate::ledger::Loss::Used)).expect("a line that was baited had bait"),
        }
    }
    /// The waters of the place a person is in that they could fish, and what is left in each today.
    pub(crate) fn observe_waters(&self,player:&Player)->Vec<WaterHere> {
        self.content.waters.iter().filter(|water|water.location==player.body.location&&self.knows_water(player,water.id)).map(|water|WaterHere {water:water.id,stock:self.waters[water.id.index()].stock}).collect()
    }
    /// Each water begins the day with its whole stock.
    pub(crate) fn day_water(&mut self) {
        for (state,water) in self.waters.iter_mut().zip(&self.content.waters) {state.stock=water.stock_per_day;}
    }
    /// The hidden waters of a place, for one person who searched it. Searching finds
    /// them, and so does an eye for water.
    pub(crate) fn explore_waters(&mut self,id:PlayerId,location:LocationId,episode:EpisodeId) {
        let content=Arc::clone(&self.content);
        for water in content.waters.iter().filter(|water|water.hidden&&water.location==location) {
            let Some(key)=self.hidden_water_key(water.id) else {return;};
            if self.knows_water(&self.players[id.index()],water.id) {continue;}
            let chance=i32::from(content.angling.find_base)+i32::from(self.reach(id,SkillName::Searching).max(self.reach(id,SkillName::Fishing)));
            if !self.chance(DrawKind::HiddenWater,id,u64::from(id.0)<<32|u64::from(episode.0),SEARCH_DRAW|u64::from(water.id.0),Odds::roll(Permille::new(chance))).happened() {continue;}
            self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
            self.record(Receipt::HiddenWaterFound {finder:id,water:water.id},location);
        }
    }
    /// Checks that `id` can begin fishing now and says how many minutes it takes.
    pub(crate) fn start_fish(&self,id:PlayerId,water:WaterId,hours:u8)->Result<u32,Failure> {
        let player=&self.players[id.index()];
        let def=self.content.waters.get(water.index()).ok_or(Failure::TargetUnavailable)?;
        // A hidden water is nowhere to someone who has neither found it nor been told of it.
        if !self.knows_water(player,water) {return Err(Failure::TargetUnavailable);}
        if def.location!=player.body.location {return Err(Failure::NotAtLocation);}
        if hours==0 {return Err(Failure::InvalidParams);}
        Ok(u32::from(hours)*60)
    }
    /// Works the line for the time spent: a draw for each whole hour, for everyone of the
    /// company who could fish this water, and the small tiredness of the time. The time is
    /// the pastime that needs a water, had as any pastime is: it eases by how this person
    /// takes to it, how fresh it is to them and who is by them, and it is remembered and
    /// counted toward the way of life it earns. It is not counted as leisure taken: for
    /// some it is the day's work.
    pub(crate) fn complete_fish(&mut self,id:PlayerId,water:WaterId,minutes:u32)->Result<(),Failure> {
        self.start_fish(id,water,1)?;
        let (episode,started)=self.players[id.index()].activity.as_ref().map(|activity|(activity.id,activity.started)).expect("an episode that ends was under way");
        let content=Arc::clone(&self.content);
        let hours=u32::try_from(mul_div(i64::from(minutes),1,60)).expect("hours fit");
        let tiring=content.runtime.verb(VerbName::Fish).map_or(0,|verb|content.verbs[verb.index()].fatigue_per_hour);
        let pastime=content.pastimes.iter().find(|pastime|pastime.needs==Some(PastimeNeed::Water));
        for member in self.group_members(id) {
            if !self.players[member.index()].is_alive()||!self.knows_water(&self.players[member.index()],water) {continue;}
            for hour in 0..hours {self.fish_hour(id,member,water,episode,SimTime(started.0+hour*60),hour);}
            // What a bout taught is known when it is over, and counted once: an hour's gain alone is too small to count against what is already known.
            self.grow_skill(member,SkillName::Fishing,u16::try_from(u32::from(content.angling.skill_gain)*hours).expect("a bout's gain fits"),SkillLearningSource::Fishing,Some(minutes));
            self.fatigue(member,minutes,tiring);
            if let Some(pastime)=pastime {
                let with=self.company_at(member,pastime.id,started);
                self.had(member,pastime,minutes,0,with,false);
            }
        }
        Ok(())
    }
    /// One hour of one person's line. The draws are the person's, the episode's and the
    /// hour's alone, so the same hour always brings the same thing.
    fn fish_hour(&mut self,leader:PlayerId,id:PlayerId,water:WaterId,episode:EpisodeId,at:SimTime,hour:u32) {
        let content=Arc::clone(&self.content);
        let (def,rules)=(&content.waters[water.index()],&content.angling);
        let mut rng=self.chance_stream(RngTag::Fishing,u64::from(id.0)<<32|u64::from(episode.0),u64::from(hour));
        let proficiency=i64::from(self.reach(id,SkillName::Fishing));
        let location=def.location;
        let spent=&mut self.players[id.index()].larder.angling.hours;*spent=spent.checked_add(1).expect("hours by the water fit");
        self.waters[water.index()].tally.hours+=1;
        let stock=self.begin_fishing_claims(leader,id,water,episode,hour);
        let empty=i64::from(rules.empty_at_novice)-mul_div(i64::from(rules.empty_at_novice)-i64::from(rules.empty_at_master),proficiency,1000);
        let comes=content.runtime.skill(SkillName::Fishing).map_or(1000,|skill|self.rate(id,Stat::Yield(skill)));
        let skilled=mul_div(1000-empty,comes,1000).clamp(0,1000);
        let bite=mul_div(skilled,i64::from(stock.min(def.stock_per_day)),i64::from(def.stock_per_day.max(1)));
        let player=&self.players[id.index()];
        let (hour_of_day,weather)=(at.minute_of_day()/60,self.weather());
        let biting:Vec<(&CatchDef,u32)>=if rng.roll(self,DrawKind::Bite,id,Permille::new(i32::try_from(bite).expect("a chance fits"))) {
            def.catches.iter().filter(|line|proficiency>=i64::from(line.min_proficiency)&&bites_at(line,hour_of_day)&&line.weather.is_none_or(|wanted|wanted==weather)&&line.bait.is_none_or(|bait|self.holds_bait(player,bait))&&self.rod_holds(player,line.fish))
                // Skill moves the draw toward the rare end: each step of rarity counts for more.
                .map(|line|(line,u32::try_from(i64::from(line.weight)*1000+mul_div(i64::from(line.weight)*i64::from(rules.rare_shift)*(rarity_of(&content,line.fish) as i64),proficiency,1000)).expect("a catch weight fits"))).collect()
        } else {Vec::new()};
        let biting:Vec<_>=biting.into_iter().map(|(line,weight)|(line,self.chance_weight(DrawKind::FishKind,id,weight,i32::try_from(mul_div(rarity_of(&content,line.fish) as i64,1000,(a2_content::ItemRarity::ALL.len()-1) as i64)).expect("relative rarity fits")))).collect();
        let total:u32=biting.iter().map(|(_,weight)|*weight).sum();
        if total==0 {self.waters[water.index()].tally.empty+=1;return;}
        let (mut roll,mut drawn)=(rng.range(self,DrawKind::FishKind,id,0,total),None);
        for (line,weight) in &biting {
            if roll<*weight {drawn=Some(*line);break;}
            roll-=*weight;
        }
        let line=drawn.expect("a roll under the total falls on a line");
        let shift=self.rod_shift(player);
        if stock>0&&!self.take_water_claim(leader,id,water,episode,hour) {return;}
        if let Some(bait)=line.bait {self.spend_bait(id,bait);}
        let named=def.named_fish==Some(line.fish);
        if named {
            // Hooking the water's one great fish is not landing it: every round is a chance to lose it.
            let tally=&mut self.waters[water.index()].tally;tally.hooked=tally.hooked.checked_add(1).expect("hookings fit");
            let strength=content.fish.iter().find(|fish|fish.item==line.fish).and_then(|fish|fish.strength).unwrap_or(0);
            let pull=proficiency+i64::from(shift)*i64::from(rules.rod_pull);
            let hold=(i64::from(rules.contest_even)+pull-i64::from(strength)).clamp(i64::from(rules.contest_floor),i64::from(rules.contest_cap));
            let hold=Permille::new(i32::try_from(hold).expect("a chance fits"));
            let mut held=true;
            if let Some(landed)=self.named_fish_bout(id,line.fish) {held=landed;} else {for _ in 0..rules.contest_rounds {held&=rng.roll(self,DrawKind::FishContest,id,hold);}}
            if !held {
                let tally=&mut self.waters[water.index()].tally;tally.lost=tally.lost.checked_add(1).expect("losses fit");
                self.record(Receipt::NamedFishLost {angler:id,fish:line.fish},location);
                return;
            }
        }
        // Skill and a rod bring a fish to prime and no further. A trophy is luck on top of
        // that: no angler lands them as a matter of course.
        let lucky=i64::from(rng.roll(self,DrawKind::FishGrade,id,Permille::new(i32::from(rules.grade_luck))));
        let earned=(1+mul_div(proficiency-i64::from(line.min_proficiency),1,i64::from(rules.grade_step))+i64::from(shift)).clamp(1,4);
        let grade=u8::try_from(earned+lucky).expect("a grade fits");
        self.note_first(id,a2_model::whimsy::First::Fish(line.fish));
        // A fish there is no room for goes back, and the water keeps it.
        let edible=content.items[line.fish.index()].kind==ItemKind::Ingredient;
        let kept=if edible {self.add_graded(id,line.fish,grade,1,Some(crate::ledger::Source::Found)).is_ok()} else {true};
        if edible&&!kept {self.ledger.item_source(line.fish,crate::ledger::Source::Found,1);self.ledger.item_loss(line.fish,crate::ledger::Loss::Discarded,1);}
        if kept {
            let state=&mut self.waters[water.index()];
            state.stock=state.stock.saturating_sub(1);state.tally.caught[rarity_of(&content,line.fish) as usize][usize::from(grade)-1]+=1;
            let caught=&mut self.players[id.index()].larder.angling.caught;*caught=caught.checked_add(1).expect("a catch count fits");
        }
        if kept&&stock>0 {self.note_water_catch(leader,id,water,episode,hour);}
        if has_a_secret(line) && let Some(kind)=content.runtime.fact(FactName::FishRises) {
            self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(water.0),b:u32::from(line.fish.0)},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
        }
        if named {
            let tally=&mut self.waters[water.index()].tally;tally.landed=tally.landed.checked_add(1).expect("landings fit");
            let landed=self.record(Receipt::NamedFishLanded {angler:id,fish:line.fish},location);
            if edible&&kept {self.follow_catch(id,line.fish,grade,landed);}
            // What the great fish of a water leaves with whoever lands it.
            for key in content.keys.iter().filter(|key|key.from==Origin::Fish(water)) {
                if !rng.roll(self,DrawKind::FishKey,id,key.chance) {continue;}
                let player=&mut self.players[id.index()];
                // It is carried whatever else is: only the bound on what anyone can carry stops it.
                let room=player.inventory.contains_key(&key.item)||i64::try_from(player.inventory.len()).expect("stacks fit")<MAX_STACK_KINDS;
                if room {let held=player.inventory.entry(key.item).or_default();*held=held.checked_add(1).expect("keys fit");}if room {self.tuning_good_added(id,crate::tuning_trace::TraceGood::Items(key.item),1,Some(crate::ledger::Source::Found));}self.ledger.item_source(key.item,crate::ledger::Source::Found,1);if !room {self.ledger.item_loss(key.item,crate::ledger::Loss::Discarded,1);}
            }
        }
        if !kept {return;}
        self.remember_catch(id,location,line.fish,grade,named);
    }
    /// Keeps the best an angler has done with a fish worth remembering, and tells what a
    /// life story would: the first trophy of a life, the first trophy of each rare kind,
    /// and otherwise the first of a rare kind. A master's every minnow is a trophy, and
    /// past the first none of them is news.
    fn remember_catch(&mut self,id:PlayerId,location:LocationId,fish:ItemKindId,grade:u8,named:bool) {
        let rare=rarity_of(&self.content,fish)>=ItemRarity::Rare;
        if !rare&&grade<5 {return;}
        let records=&mut self.players[id.index()].larder.angling.records;
        let had_trophy=records.iter().any(|record|record.grade==5);
        let (first,best_before)=match records.binary_search_by_key(&fish,|record|record.fish) {
            Ok(at)=>{let before=records[at].grade;records[at].grade=before.max(grade);(false,before)},
            Err(_) if records.len()>=MAX_RECORDS=>return,
            Err(at)=>{records.insert(at,Record {fish,grade});(true,0)},
        };
        // The great fish of a water is told by its landing, which says all of this.
        if named {return;}
        let told=if grade==5&&best_before<5&&(rare||!had_trophy) {Some(self.record(Receipt::TrophyCatch {angler:id,fish},location))}
        else if first&&rare {Some(self.record(Receipt::RareCatch {angler:id,fish},location))} else {None};
        // A catch that is told is followed to whoever eats it, cooks it or sells it.
        if let Some(catch)=told {self.follow_catch(id,fish,grade,catch);}
    }
    /// Sells graded things of one kind from the pantry to a vendor of the place, the
    /// poorest first, each for what the vendor pays for its grade. A day's catch sold is
    /// an everyday thing and is not told; an angler's own count keeps what it came to.
    pub(crate) fn sell_graded(&mut self,id:PlayerId,vendor:VendorId,item:ItemKindId,qty:u16)->Result<(),Failure> {
        if qty==0 {return Err(Failure::InvalidParams);}
        let location=self.players[id.index()].body.location;
        let stall=self.content.vendors.get(vendor.index()).ok_or(Failure::TargetUnavailable)?;
        if stall.location!=location {return Err(Failure::NotAtLocation);}
        let mut sold:Vec<(u8,u16)>=Vec::new();let (mut wanted,mut price)=(qty,0u32);
        for held in self.players[id.index()].larder.pantry.iter().filter(|held|held.kind==item) {
            let taken=held.qty.min(wanted);
            if taken==0 {break;}
            price=u32::from(taken).checked_mul(self.vendor_payment(id,graded_worth(&self.content,item,held.grade))).and_then(|part|price.checked_add(part)).filter(|price|*price<=i32::MAX as u32).ok_or(Failure::InvalidParams)?;
            sold.push((held.grade,taken));wanted-=taken;
        }
        if wanted>0 {return Err(Failure::MissingItems);}
        let balance=self.players[id.index()].wallet.checked_add(price).ok_or(Failure::InvalidParams)?;
        for (grade,taken) in sold {let cut=self.lots_cut(id,item,grade,taken);self.take_graded(id,item,grade,taken, Some(crate::ledger::Loss::Sold)).expect("what was counted is held");self.note_lots_sold(id,&cut);}
        self.players[id.index()].wallet=balance;self.money_sources+=u64::from(price);self.ledger.money_source(crate::ledger::MoneySource::ItemSales,u64::from(price));self.ledger.item_sold(item,u64::from(price));self.note_group_earnings(id,price);
        self.tallies.note_amount(crate::instrumentation::Stage::ItemsSold,None,Ok(()),u64::from(qty));
        self.note_earned(id,self.content.items[item.index()].kind,price);
        self.note_game_sold(id,item,qty,price);
        if self.content.fish.iter().any(|fish|fish.item==item) {
            let angling=&mut self.players[id.index()].larder.angling;
            angling.sold=angling.sold.saturating_add(qty);angling.earned=angling.earned.saturating_add(price);
        }
        Ok(())
    }
    /// Counts fish that passed from one person to another in trade, and those that went
    /// to someone who cooks.
    pub(crate) fn note_graded_given(&mut self,from:PlayerId,to:PlayerId,kind:ItemKindId,qty:u16) {
        if !self.content.fish.iter().any(|fish|fish.item==kind) {return;}
        let cooks=self.has_skill(to,SkillName::Cooking);
        let angling=&mut self.players[from.index()].larder.angling;
        angling.traded=angling.traded.saturating_add(qty);
        if cooks {angling.to_cooks=angling.to_cooks.saturating_add(qty);}
    }
    /// Tells of a hidden water's whereabouts changing hands for col.
    pub(crate) fn note_fact_sold(&mut self,seller:PlayerId,buyer:PlayerId,fact:&a2_protocol::FactRef,commitment:CommitmentId,payment:i32) {
        if self.content.runtime.fact(FactName::HiddenWater)!=Some(fact.kind) {return;}
        let location=self.players[seller.index()].body.location;
        self.record(Receipt::WaterSecretSold {seller,buyer,sale:commitment,what:fact.into(),price:payment},location);
    }
    pub(crate) fn validate_water(&self)->Result<(),String> {
        if self.waters.len()!=self.content.waters.len() {return Err("water state violated".into());}
        for player in &self.players {
            let records=&player.larder.angling.records;
            if records.len()>MAX_RECORDS||records.windows(2).any(|pair|pair[0].fish>=pair[1].fish)||records.iter().any(|record|!(1..=5).contains(&record.grade)||record.fish.index()>=self.content.items.len()) {return Err("angling records violated".into());}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::Weather;
    use a2_content::*;
    use a2_protocol::{Act, Action, Bundle, Good, Proposal, Turn, Window};

    const FIELD:LocationId=LocationId(1);
    const TOWN:LocationId=LocationId(0);
    const BANK:WaterId=WaterId(0);
    const POOL:WaterId=WaterId(1);
    const ME:PlayerId=PlayerId(0);
    const OTHER:PlayerId=PlayerId(1);
    const FISHING:SkillId=SkillId(3);
    const COOKING:SkillId=SkillId(4);

    /// The fixture's things, each after the two the shared fixture begins with.
    fn kind(name:&str)->ItemKindId {
        let at=["minnow","trout","char","koi","king","worm","rod","scale"].iter().position(|known|*known==name).expect("a fixture item");
        ItemKindId(u16::try_from(at+2).unwrap())
    }
    /// Two waters at the field: a plain bank with a great fish at the top of its table,
    /// and a hidden pool. A minnow anyone can take; a trout of the evening; a char only a
    /// rod holds; the king, who wants a worm; and a koi only the pool has.
    fn pack()->Content {
        let mut content=crate::tests::fixture();
        content.tuning.hop_decay=1000;
        let mut item=|name:&str,of:ItemKind,rarity:ItemRarity,sell:u32|{let id=ItemKindId(u16::try_from(content.items.len()).unwrap());content.items.push(ItemKindDef {id,name:name.into(),kind:of,rarity,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:sell*2,sell_price:sell,weapon_type:None, armor_slot:if of==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}});id};
        let (minnow,trout,char,koi,king)=(item("minnow",ItemKind::Ingredient,ItemRarity::Poor,2),item("trout",ItemKind::Ingredient,ItemRarity::Uncommon,20),item("char",ItemKind::Ingredient,ItemRarity::Uncommon,30),item("koi",ItemKind::Ingredient,ItemRarity::Rare,100),item("king",ItemKind::Ingredient,ItemRarity::Epic,2000));
        let (worm,rod,scale)=(item("worm",ItemKind::Ingredient,ItemRarity::Common,1),item("rod",ItemKind::Tool,ItemRarity::Uncommon,40),item("scale",ItemKind::Key,ItemRarity::Epic,0));
        for (fish,named) in [(minnow,false),(trout,false),(char,false),(koi,false),(king,true)] {content.fish.push(FishDef {item:fish,named,strength:named.then_some(600),lore:None});}
        content.ingredients.push(IngredientDef {item:worm,group:Some(FoodGroup::Bait),from:Origin::Shop(None)});
        content.tools.push(ToolDef {fuel:None,burn_minutes:0,item:rod,kind:ToolKind::Rod,grade_shift:1,opens:vec![char]});
        content.keys.push(KeyDef {item:scale,from:Origin::Fish(BANK),harvest:None,chance:Permille::ONE});
        let line=|fish,weight,min_proficiency|CatchDef {fish,weight,min_proficiency,hours:None,weather:None,bait:None};
        content.waters.push(WaterDef {id:BANK,name:"Bank".into(),location:FIELD,hidden:false,describe:String::new(),stock_per_day:10_000,named_fish:Some(king),
            catches:vec![line(minnow,600,0),CatchDef {hours:Some((17,20)),..line(trout,200,100)},line(char,100,100),CatchDef {bait:Some(worm),..line(king,100,500)}]});
        content.waters.push(WaterDef {id:POOL,name:"Pool".into(),location:FIELD,hidden:true,describe:String::new(),stock_per_day:5,named_fish:None,catches:vec![CatchDef {weather:Some(Weather::Clear),..line(koi,1000,0)}]});
        content.angling=AnglingDef {skill_gain:12,empty_at_novice:550,empty_at_master:150,rare_shift:400,grade_step:150,grade_luck:150,contest_rounds:3,contest_even:500,contest_floor:50,contest_cap:950,rod_pull:60,find_base:1000,
            worth_by_grade:[700,1000,1300,1700,2500],cook_premium:1500,ask_premium:1200,bait_stock:6,creel:12};
        for name in ["commitment-kept","fair-trade"] {content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});}
        content.skills.push(SkillDef {id:FISHING,name:"fishing".into()});content.skills.push(SkillDef {id:COOKING,name:"cooking".into()});
        content.pastimes.push(PastimeDef {id:PastimeId(0),name:"fishing".into(),title:"Fishing".into(),describe:String::new(),needs:Some(PastimeNeed::Water),fee:0,eases_per_hour:8,leaves:None,company:Company::Either,liked_by:Vec::new(),also_gives:Some(PastimeGift::Skill(FISHING))});
        content.verbs.push(VerbDef {id:VerbId(0),name:"fish".into(),kind:VerbKind::Action,resolver:"fish".into(),describe:"Fish".into(),min_minutes:60,max_minutes:360,fatigue_per_hour:15,learns:Vec::new(),chronicles:Vec::new()});
        let fact=|id,name:&str,args,track|FactKindDef {id:FactKindId(id),name:name.into(),args,value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::new(300),decay_per_day:0,price:80,lie_allowed:false,truth:None,track,floor:100,cap:6};
        content.facts.push(fact(0,"hidden-water",vec![FactType::Water],true));content.facts.push(fact(1,"fish-rises",vec![FactType::Water,FactType::Item],false));
        for name in ["hidden-water-found","rare-catch","trophy-catch","named-fish-lost","named-fish-landed","water-secret-sold","fact-learned"] {let id=ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap());content.chronicle_kinds.push(ChronicleKindDef {id,name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        content
    }
    /// A world at the field under a clear noon sky, with nothing else due to happen.
    fn world_of(content:&Content)->World {
        let mut world=World::new(content,&a2_battle::BattlePack::default(),7);
        world.queue.clear();
        for player in &mut world.players {player.body.location=FIELD;}
        world.time=SimTime(18*60);
        assert_eq!((world.time.minute_of_day()/60,world.weather()),(12,Weather::Clear),"the fixture's noon");
        world
    }
    fn world()->World {world_of(&pack())}
    fn skilled(world:&mut World,id:PlayerId,proficiency:i32) {world.players[id.index()].slots[1]=Some(FISHING);world.players[id.index()].proficiency.insert(FISHING,Permille::new(proficiency));}
    /// Fishes one bout to its end, as its episode would end.
    fn fish(world:&mut World,id:PlayerId,water:WaterId,hours:u8)->Result<(),Failure> {
        let report=world.apply(id,Turn {acts:Vec::new(),action:Action::Fish {water,hours}});
        if let Some(failure)=report.action_failure {return Err(failure);}
        // Moving the clock by hand skips the daily roll that samples fame, so the fixture catches up.
        world.time=world.players[id.index()].activity.as_ref().expect("a bout was begun").ends;world.sync_fame_fixture();
        world.complete_episode(id);world.queue.clear();world.decision_queue.clear();
        Ok(())
    }
    #[test]
    fn a_lucky_catch_from_an_empty_water_claims_nothing() {
        let mut caught=0;
        for seed in 0..8 {
            let mut content=pack();
            content.curves=crate::tests::shipped_pack().curves.clone();
            content.waters[BANK.index()].catches.truncate(1);
            content.waters[BANK.index()].catches[0].weight=1000;content.waters[BANK.index()].catches[0].bait=None;
            content.waters[BANK.index()].named_fish=None;
            content.angling.empty_at_novice=0;content.angling.empty_at_master=0;
            content.renown.karma_limit=100;
            let bite=content.chance_rules.iter().position(|rule|rule.kind==DrawKind::Bite).expect("fishing has a bite rule");
            content.chance_rules[bite].lean=50;
            content.resolve_runtime().unwrap();
            let mut serial=World::new(&content,&a2_battle::BattlePack::default(),seed);
            serial.queue.clear();serial.decision_queue.clear();
            serial.players[ME.index()].body.location=FIELD;serial.players[ME.index()].renown.karma=100;
            serial.waters[BANK.index()].stock=0;
            assert_eq!(serial.apply(ME,Turn {acts:Vec::new(),action:Action::Fish {water:BANK,hours:6}}).action_failure,None);
            let mut barrier=serial.clone();barrier.enable_barrier_with(4).unwrap();
            serial.run_until(SimTime(360));barrier.run_until(SimTime(360));
            caught+=held(&serial,ME,"minnow");
            assert_eq!(serial.waters[BANK.index()].stock,0);
            assert_eq!(*serial.waters,*barrier.waters);
            assert!(serial.players.iter().eq(barrier.players.iter()));
            assert_eq!((barrier.barrier.claims,barrier.barrier.claim_refusals),(0,0),"nothing is taken from an empty water");
        }
        assert!(caught>0,"luck lands a fish where the water has none to spare");
    }

    #[test]
    fn isolated_failed_fishing_keeps_serial_bait_and_stock_behavior() {
        let mut content=pack();
        content.curves=crate::tests::shipped_pack().curves.clone();
        content.waters[BANK.index()].stock_per_day=1;
        content.waters[BANK.index()].catches=vec![CatchDef {fish:kind("king"),weight:1000,min_proficiency:0,hours:None,weather:None,bait:Some(kind("worm"))}];
        content.angling.empty_at_novice=0;content.angling.empty_at_master=0;
        content.angling.contest_floor=0;content.angling.contest_cap=0;
        content.resolve_runtime().unwrap();
        let mut serial=World::new(&content,&a2_battle::BattlePack::default(),7);
        serial.queue.clear();serial.decision_queue.clear();
        serial.players[ME.index()].body.location=FIELD;
        serial.add_graded(ME,kind("worm"),1,10,Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(serial.apply(ME,Turn {acts:Vec::new(),action:Action::Fish {water:BANK,hours:6}}).action_failure,None);
        let mut barrier=serial.clone();barrier.enable_barrier_with(4).unwrap();
        serial.run_until(SimTime(360));barrier.run_until(SimTime(360));
        assert_eq!(serial.waters[BANK.index()].stock,1);
        assert_eq!(serial.waters[BANK.index()].tally.lost,6);
        assert_eq!(held(&serial,ME,"worm"),4);
        assert_eq!(*serial.waters,*barrier.waters);
        assert!(serial.players.iter().eq(barrier.players.iter()));
    }

    #[test]
    fn a_refused_fishing_leader_waits_before_its_company_decides() {
        let third=PlayerId(2);
        let mut company_refusals=0;
        for seed in 0..8 {
            let mut content=pack();content.population.count=3;content.names.push("Three".into());
            content.curves=crate::tests::shipped_pack().curves.clone();
            content.waters[BANK.index()].stock_per_day=1;content.waters[BANK.index()].catches.truncate(1);
            content.waters[BANK.index()].catches[0].weight=1000;content.waters[BANK.index()].named_fish=None;
            content.angling.empty_at_novice=0;content.angling.empty_at_master=0;
            content.resolve_runtime().unwrap();
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),seed);
            for person in [ME,OTHER,third] {world.players[person.index()].body.location=FIELD;}
            world.join_party(ME,OTHER).unwrap();world.queue.clear();world.decision_queue.clear();
            for person in [ME,third] {assert_eq!(world.apply(person,Turn {acts:Vec::new(),action:Action::Fish {water:BANK,hours:1}}).action_failure,None);}
            world.enable_barrier_with(4).unwrap();world.run_until(SimTime(60));
            assert_eq!(world.waters[BANK.index()].stock,0);
            assert_eq!(world.barrier.claims,2);assert_eq!(world.barrier.claim_refusals,1);
            if held(&world,third,"minnow")==1 {
                company_refusals+=1;
                assert_eq!(world.players[ME.index()].failures,vec![Failure::TargetUnavailable]);
                assert!(world.players[ME.index()].activity.is_none());
                assert!(world.players[OTHER.index()].activity.is_none());
                assert_eq!(world.players[OTHER.index()].party,world.players[ME.index()].party);
                assert!(world.players[ME.index()].party.is_some()&&world.decision_queue.contains(&OTHER));
                world.run_until(SimTime(61));
                let leader=world.players[ME.index()].activity.as_ref().unwrap();
                assert_eq!(leader.started,SimTime(61));
                assert_eq!(leader.action,Action::Wait {minutes:world.content.world_physics.rejected_turn_wait_minutes});
            }
        }
        assert!(company_refusals>0);
    }

    #[test]
    fn the_last_fish_has_one_keyed_angler_and_one_counted_refusal() {
        let mut winners=std::collections::BTreeSet::new();
        for (seed,hours) in (0..8).flat_map(|seed|[1,2].map(move |hours|(seed,hours))) {
            let mut content=pack();
            content.curves=crate::tests::shipped_pack().curves.clone();
            content.waters[BANK.index()].stock_per_day=1;
            content.waters[BANK.index()].catches.truncate(1);
            content.waters[BANK.index()].catches[0].weight=1000;
            content.waters[BANK.index()].catches[0].bait=Some(kind("worm"));
            content.waters[BANK.index()].named_fish=None;
            content.angling.empty_at_novice=0;content.angling.empty_at_master=0;
            content.resolve_runtime().unwrap();
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),seed);
            world.queue.clear();world.decision_queue.clear();
            for person in [ME,OTHER] {
                world.players[person.index()].body.location=FIELD;
                world.add_graded(person,kind("worm"),1,2,Some(crate::ledger::Source::Birth)).unwrap();
                assert_eq!(world.apply(person,Turn {acts:Vec::new(),action:Action::Fish {water:BANK,hours}}).action_failure,None);
            }
            let mut other=world.clone();
            world.enable_barrier_with(1).unwrap();other.enable_barrier_with(4).unwrap();
            let until=SimTime(u32::from(hours)*60);
            world.run_until(until);other.run_until(until);
            assert_eq!(world.hash(),other.hash());
            assert_eq!(world.waters[BANK.index()].stock,0);
            assert_eq!(held(&world,ME,"minnow")+held(&world,OTHER,"minnow"),1);
            assert_eq!(world.barrier.claims,2);assert_eq!(world.barrier.claim_refusals,1);
            let winner=if held(&world,ME,"minnow")==1 {ME}else {OTHER};
            let expected=[ME,OTHER].into_iter().min_by_key(|person|crate::place_claims::place_claim_order(seed,until,FIELD,*person)).unwrap();
            assert_eq!(winner,expected);winners.insert(winner);
            let loser=if winner==ME {OTHER}else {ME};
            assert_eq!(world.players[loser.index()].failures,vec![Failure::TargetUnavailable]);
            assert_eq!(world.players[loser.index()].cognition.retry_fallbacks,1);
            assert_eq!(held(&world,loser,"worm"),2);
            assert_eq!(held(&world,winner,"worm"),1);
            assert!(world.players[loser.index()].activity.is_none());
            let ready=SimTime(until.0+1);world.run_until(ready);
            let wait=world.players[loser.index()].activity.as_ref().unwrap();
            assert_eq!(wait.started,ready);
            assert_eq!(wait.action,Action::Wait {minutes:world.content.world_physics.rejected_turn_wait_minutes});
        }
        assert_eq!(winners.len(),2);
    }

    #[test]
    fn tuning_trace_records_actual_fishing_practice_and_actor_episode() {
        let mut world=world();skilled(&mut world,ME,0);world.enable_tuning_trace().unwrap();fish(&mut world,ME,BANK,2).unwrap();
        let events=world.take_tuning_trace();
        assert!(events.iter().any(|event|matches!(event,crate::tuning_trace::TuningEvent::SkillGain {player,skill,before:0,after,source:SkillLearningSource::Fishing,practice_minutes:Some(120),..} if *player==ME&&*skill==FISHING&&*after>0)));
        assert_eq!(events.iter().filter(|event|matches!(event,crate::tuning_trace::TuningEvent::Episode {player,action:Action::Fish {..},..} if *player==ME)).count(),1);
    }
    fn held(world:&World,id:PlayerId,name:&str)->u32 {world.players[id.index()].larder.pantry.iter().filter(|entry|entry.kind==kind(name)).map(|entry|u32::from(entry.qty)).sum()}
    fn events(world:&World,name:&str)->usize {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).count()}
    /// Fishes the bank from the same hour of the day over and over, and says what came of it.
    fn bouts(world:&mut World,id:PlayerId,count:u32)->WaterTally {
        let (start,before)=(world.time,world.waters[BANK.index()].tally.clone());
        for _ in 0..count {world.time=start;world.players[id.index()].larder.pantry.clear();world.players[id.index()].body.fatigue=0;fish(world,id,BANK,1).unwrap();}
        world.time=start;
        let after=&world.waters[BANK.index()].tally;
        let mut gained=after.clone();gained.hours-=before.hours;gained.empty-=before.empty;gained.hooked-=before.hooked;gained.lost-=before.lost;gained.landed-=before.landed;
        for (row,was) in gained.caught.iter_mut().zip(before.caught) {for (count,was) in row.iter_mut().zip(was) {*count-=was;}}
        gained
    }

    #[test]
    fn a_line_is_refused_away_from_its_water_at_one_nobody_showed_and_for_no_time_or_too_long() {
        let mut world=world();
        assert_eq!(fish(&mut world,ME,WaterId(9),1),Err(Failure::TargetUnavailable));
        assert_eq!(fish(&mut world,ME,POOL,1),Err(Failure::TargetUnavailable),"a hidden water is nowhere to someone who was never shown it");
        assert_eq!(fish(&mut world,ME,BANK,0),Err(Failure::InvalidParams));
        assert_eq!(fish(&mut world,ME,BANK,7),Err(Failure::InvalidParams),"the verb is for six hours at most");
        world.players[ME.index()].body.location=TOWN;
        assert_eq!(fish(&mut world,ME,BANK,1),Err(Failure::NotAtLocation));
        assert!(world.players[ME.index()].activity.is_none()&&world.players[ME.index()].larder.angling==Angling::default());
        world.players[ME.index()].body.location=FIELD;
        fish(&mut world,ME,BANK,2).unwrap();
        assert_eq!((world.players[ME.index()].larder.angling.hours,world.waters[BANK.index()].tally.hours),(2,2));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn the_same_person_episode_and_hour_always_draw_the_same_fish() {
        let run=|seed|{
            let mut world=World::new(&pack(),&a2_battle::BattlePack::default(),seed);
            world.queue.clear();world.time=SimTime(18*60);
            for player in &mut world.players {player.body.location=FIELD;}
            skilled(&mut world,ME,400);
            for _ in 0..8 {fish(&mut world,ME,BANK,6).unwrap();}
            (world.players[ME.index()].larder.clone(),world.waters.clone(),world.hash())
        };
        assert_eq!(run(7),run(7));
        assert_ne!(run(7).0,run(8).0,"another world draws other fish");
    }

    #[test]
    fn a_fish_bites_only_at_its_least_proficiency_in_its_hours_with_its_bait_and_on_a_rod_that_holds_it() {
        let rarity=|tally:&WaterTally,rarity:ItemRarity|tally.caught[rarity as usize].iter().sum::<u32>();
        // A beginner at noon takes minnows and nothing else.
        let mut world=world();
        let novice=bouts(&mut world,ME,300);
        assert!(rarity(&novice,ItemRarity::Poor)>0);
        assert_eq!((rarity(&novice,ItemRarity::Uncommon),novice.hooked),(0,0));
        // Skill alone opens nothing that wants an hour, a rod or a baited hook.
        skilled(&mut world,ME,1000);
        let bare=bouts(&mut world,ME,300);
        assert_eq!((rarity(&bare,ItemRarity::Uncommon),bare.hooked),(0,0));
        // A rod holds the char.
        world.players[ME.index()].inventory.insert(kind("rod"),1);
        let rodded=bouts(&mut world,ME,300);
        assert!(rarity(&rodded,ItemRarity::Uncommon)>0);assert_eq!(rodded.hooked,0);
        world.players[ME.index()].inventory.clear();
        // The trout rises in the evening.
        world.time=SimTime(24*60);
        assert_eq!(world.time.minute_of_day()/60,18);
        let evening=bouts(&mut world,ME,300);
        assert!(rarity(&evening,ItemRarity::Uncommon)>0);
        // The king takes a worm, and each time he is hooked a worm is gone.
        world.time=SimTime(18*60);
        world.players[ME.index()].inventory.insert(kind("worm"),200);
        let baited=bouts(&mut world,ME,300);
        assert!(baited.hooked>0);
        assert_eq!(u32::from(world.players[ME.index()].inventory[&kind("worm")]),200-u32::from(baited.hooked),"bait is spent when it is taken, and only then");
        assert_eq!(baited.hooked,baited.lost+baited.landed);
    }

    #[test]
    fn skill_brings_fewer_empty_hours_better_grades_and_more_of_the_rare_end() {
        let mut world=world();
        // Everything the bank holds is open to both: the evening, a rod and bait.
        let table=std::sync::Arc::make_mut(&mut world.content);
        for line in &mut table.waters[BANK.index()].catches {line.min_proficiency=0;line.bait=None;line.hours=None;}
        table.waters[BANK.index()].named_fish=None;
        world.players[ME.index()].inventory.insert(kind("rod"),1);
        let grade_sum=|tally:&WaterTally|tally.caught.iter().flat_map(|row|row.iter().zip(1u32..).map(|(count,grade)|count*grade)).sum::<u32>();
        let count=|tally:&WaterTally|tally.caught.iter().flatten().sum::<u32>();
        let better=|tally:&WaterTally|tally.caught[ItemRarity::Uncommon as usize..].iter().flatten().sum::<u32>();
        let novice=bouts(&mut world,ME,400);
        skilled(&mut world,ME,1000);
        let master=bouts(&mut world,ME,400);
        assert_eq!((novice.hours,master.hours),(400,400));
        assert!(master.empty*2<novice.empty,"{} empty hours against {}",master.empty,novice.empty);
        assert!(grade_sum(&master)*count(&novice)*2>grade_sum(&novice)*count(&master)*3,"a master's catch is far better graded");
        assert!(better(&master)*count(&novice)>better(&novice)*count(&master),"and more of it is from the rare end");
        assert_eq!(novice.caught.iter().flat_map(|row|&row[3..]).sum::<u32>(),0,"a beginner with a rod lands nothing past good");
        // Skill and a rod bring a fish to prime and no further: a trophy is luck on top, about one catch in seven.
        let by_grade=|grade:usize|master.caught.iter().map(|row|row[grade-1]).sum::<u32>();
        assert_eq!(by_grade(4)+by_grade(5),count(&master),"a master's every fish is prime at the least");
        assert!(by_grade(5)*10>count(&master)&&by_grade(5)*5<count(&master),"{} trophies of {}",by_grade(5),count(&master));
    }

    #[test]
    fn a_water_fished_down_yields_less_until_the_day_refills_it() {
        let mut content=pack();content.waters[BANK.index()].stock_per_day=4;
        let mut world=world_of(&content);
        skilled(&mut world,ME,300);
        let start=world.time;
        for _ in 0..60 {world.time=start;fish(&mut world,ME,BANK,6).unwrap();}
        assert_eq!((world.waters[BANK.index()].stock,world.players[ME.index()].larder.angling.caught),(0,4),"four fish were there to take");
        assert_eq!(world.observe(ME).here.life.waters,[a2_protocol::WaterHere {water:BANK,stock:0}]);
        world.day_water();
        assert_eq!((world.waters[BANK.index()].stock,world.waters[POOL.index()].stock),(4,5));
        // With half the day's fish gone, a bite is half as likely.
        let (mut full,mut half)=(world_of(&pack()),world_of(&pack()));
        half.waters[BANK.index()].stock=5_000;
        let (whole,thinned)=(bouts(&mut full,ME,400),bouts(&mut half,ME,400));
        assert!(thinned.empty>whole.empty&&(400-thinned.empty)*3<(400-whole.empty)*2,"{} bites against {}",400-thinned.empty,400-whole.empty);
    }

    #[test]
    fn the_great_fish_is_landed_or_lost_and_landing_it_gives_its_key() {
        let hooked=|floor:u16,cap:u16|{
            let mut content=pack();
            content.angling.contest_floor=floor;content.angling.contest_cap=cap;
            content.waters[BANK.index()].catches=vec![CatchDef {fish:kind("king"),weight:1000,min_proficiency:500,hours:None,weather:None,bait:Some(kind("worm"))}];
            let mut world=world_of(&content);
            skilled(&mut world,ME,900);world.add_graded(ME,kind("worm"),1,40, Some(crate::ledger::Source::Birth)).unwrap();
            for _ in 0..4 {fish(&mut world,ME,BANK,6).unwrap();}
            world
        };
        // Held through every round.
        let world=hooked(1000,1000);
        let tally=world.waters[BANK.index()].tally.clone();
        assert!(tally.hooked>0);
        assert_eq!((tally.landed,tally.lost),(tally.hooked,0));
        assert_eq!((events(&world,"named-fish-landed"),events(&world,"named-fish-lost")),(usize::from(tally.hooked),0));
        assert_eq!((held(&world,ME,"king"),world.players[ME.index()].inventory.get(&kind("scale")).copied()),(u32::from(tally.hooked),Some(tally.hooked)),"the fish and its scale are the angler's");
        assert_eq!(held(&world,ME,"worm"),40-u32::from(tally.hooked));
        assert_eq!((events(&world,"rare-catch"),events(&world,"trophy-catch")),(0,0),"its landing is its telling");
        assert_eq!(world.players[ME.index()].larder.angling.records.iter().map(|record|record.fish).collect::<Vec<_>>(),[kind("king")]);
        // Whoever lands him knows what he rises to.
        let rises=FactKey {kind:FactKindId(1),a:u32::from(BANK.0),b:u32::from(kind("king").0)};
        assert!(world.players[ME.index()].beliefs.iter().any(|belief|belief.key==rises&&belief.source==Source::Observed));
        world.validate_invariants().unwrap();
        // Lost in the first round.
        let world=hooked(0,0);
        let tally=world.waters[BANK.index()].tally.clone();
        assert!(tally.hooked>0);
        assert_eq!((tally.landed,tally.lost),(0,tally.hooked));
        assert_eq!((events(&world,"named-fish-landed"),events(&world,"named-fish-lost")),(0,usize::from(tally.hooked)));
        assert_eq!((held(&world,ME,"king"),world.players[ME.index()].inventory.get(&kind("scale"))),(0,None));
        assert_eq!(held(&world,ME,"worm"),40-u32::from(tally.hooked),"the bait went with him");
        assert_eq!((world.players[ME.index()].larder.angling.caught,world.players[ME.index()].larder.angling.records.len()),(0,0));
        assert!(world.players[ME.index()].beliefs.is_empty(),"and nothing was learned of him");
        // Between the two, the angler's pull against his strength decides: a better angler lands more of them.
        let landed=|proficiency:i32|{
            let mut content=pack();
            content.waters[BANK.index()].catches=vec![CatchDef {fish:kind("king"),weight:1000,min_proficiency:0,hours:None,weather:None,bait:None}];
            content.angling.skill_gain=0;
            let mut world=world_of(&content);skilled(&mut world,ME,proficiency);
            let start=world.time;
            for _ in 0..80 {world.time=start;world.players[ME.index()].larder.pantry.clear();fish(&mut world,ME,BANK,6).unwrap();}
            let tally=world.waters[BANK.index()].tally.clone();(u32::from(tally.landed),u32::from(tally.hooked))
        };
        let ((weak,weak_hooked),(strong,strong_hooked))=(landed(300),landed(900));
        assert!(strong*weak_hooked>weak*strong_hooked*3,"{strong} of {strong_hooked} against {weak} of {weak_hooked}");
        assert!(weak<weak_hooked&&strong<strong_hooked,"hooking him is never landing him");
    }

    #[test]
    fn a_key_fish_is_carried_as_a_key_and_not_kept_as_food() {
        let mut content=pack();
        let key_fish=kind("king");
        content.items[key_fish.index()].kind=ItemKind::Key;
        content.items[key_fish.index()].buy_price=0;
        content.items[key_fish.index()].sell_price=0;
        content.keys=vec![KeyDef {item:key_fish,from:Origin::Fish(BANK),harvest:None,chance:Permille::ONE}];
        content.angling.contest_floor=1000;
        content.angling.contest_cap=1000;
        content.waters[BANK.index()].catches=vec![CatchDef {fish:key_fish,weight:1000,min_proficiency:500,hours:None,weather:None,bait:None}];
        let mut world=world_of(&content);
        skilled(&mut world,ME,900);
        for _ in 0..4 {fish(&mut world,ME,BANK,6).unwrap();}
        let landed=world.waters[BANK.index()].tally.landed;
        assert!(landed>0);
        assert_eq!(held(&world,ME,"king"),0);
        assert_eq!(world.players[ME.index()].inventory.get(&key_fish).copied(),Some(landed));
        assert!(!world.players[ME.index()].larder.pantry.iter().any(|held|held.kind==key_fish));
    }

    #[test]
    fn a_hidden_water_is_found_by_searching_its_place_and_can_be_told_and_sold() {
        let mut world=world();
        let secret=FactKey {kind:FactKindId(0),a:u32::from(POOL.0),b:0};
        assert_eq!(world.observe(ME).here.life.waters.iter().map(|seen|seen.water).collect::<Vec<_>>(),[BANK]);
        // A search elsewhere finds nothing of it.
        world.explore_waters(ME,TOWN,EpisodeId(0));
        assert!(world.players[ME.index()].beliefs.is_empty());
        world.explore_waters(ME,FIELD,EpisodeId(0));
        assert!(world.players[ME.index()].beliefs.iter().any(|belief|belief.key==secret&&belief.value==1&&belief.source==Source::Observed));
        assert_eq!(events(&world,"hidden-water-found"),1);
        assert_eq!(world.observe(ME).here.life.waters.iter().map(|seen|seen.water).collect::<Vec<_>>(),[BANK,POOL]);
        assert_eq!(world.observe(OTHER).here.life.waters.iter().map(|seen|seen.water).collect::<Vec<_>>(),[BANK],"nobody else is shown it");
        world.explore_waters(ME,FIELD,EpisodeId(1));
        assert_eq!(events(&world,"hidden-water-found"),1,"it is found once");
        // What the finder catches there teaches what the fish rises to.
        skilled(&mut world,ME,300);
        for _ in 0..3 {fish(&mut world,ME,POOL,6).unwrap();}
        assert!(held(&world,ME,"koi")>0);
        assert!(world.players[ME.index()].beliefs.iter().any(|belief|belief.key==FactKey {kind:FactKindId(1),a:u32::from(POOL.0),b:u32::from(kind("koi").0)}));
        assert_eq!(events(&world,"rare-catch"),1,"the first koi of a life is told once");
        // Sold, it is the buyer's to fish too.
        assert_eq!(fish(&mut world,OTHER,POOL,1),Err(Failure::TargetUnavailable));
        let window=Window {start:SimTime(world.time.0+10),end:SimTime(world.time.0+60)};
        world.propose(ME,OTHER,Proposal::Exchange {give:Bundle {goods:vec![Good::Fact {fact:secret.into()}]},want:Bundle {goods:vec![Good::Col {amount:50}]},at:FIELD,window:window.clone()},None).unwrap();
        let message=*world.players[OTHER.index()].standing.inbox.last().unwrap();world.reply(OTHER,message,true).unwrap();
        world.time=window.start;world.open_commitment(CommitmentId(0));
        assert_eq!((events(&world,"water-secret-sold"),world.players[ME.index()].wallet,world.players[OTHER.index()].wallet),(1,350,250));
        assert!(world.players[OTHER.index()].beliefs.iter().any(|belief|belief.key==secret&&belief.source==Source::Told(ME)));
        world.day_water();
        fish(&mut world,OTHER,POOL,1).unwrap();
        world.validate_invariants().unwrap();
    }

    #[test]
    fn an_hour_by_the_water_eases_tires_a_little_and_teaches_only_who_has_the_skill() {
        let mut world=world();
        for id in [ME,OTHER] {world.players[id.index()].nerve.stress=40;}
        skilled(&mut world,ME,0);
        fish(&mut world,ME,BANK,3).unwrap();fish(&mut world,OTHER,BANK,3).unwrap();
        let (me,other)=(&world.players[ME.index()],&world.players[OTHER.index()]);
        assert_eq!((me.nerve.stress,other.nerve.stress),(16,16),"eight an hour for three hours");
        assert_eq!((me.body.fatigue,other.body.fatigue),(45,45),"fifteen an hour");
        assert_eq!((me.proficiency[&FISHING].get(),other.proficiency.get(&FISHING)),(36,None),"twelve an hour for someone who knew nothing");
        assert_eq!(me.body.hp,me.body.hp_max,"and nothing by the water bites back");
        fish(&mut world,ME,BANK,3).unwrap();
        assert_eq!(world.players[ME.index()].proficiency[&FISHING].get(),71,"a second bout teaches a little less, for what is already known");
        // Someone who takes to it is eased the more for it.
        let mut content=pack();
        content.traits.push(TraitDef {family:TraitFamily::Lifestyle,levels:vec!["Angler".into()],modifiers:vec![a2_content::stats::ModifierDef {stat:Stat::Enjoys(PastimeId(0)),kind:a2_content::stats::ModifierKind::Scale,amount:500,per_level:false}],..TraitDef::axis(TraitId(0),"angler")});
        let mut world=world_of(&content);
        world.players[ME.index()].nerve.stress=40;world.players[ME.index()].sheet.traits.push((TraitId(0),1));
        fish(&mut world,ME,BANK,2).unwrap();
        assert_eq!(world.players[ME.index()].nerve.stress,16,"half again as much: twelve an hour");
    }

    #[test]
    fn a_line_in_the_water_is_the_fishing_pastime_had_remembered_and_counted() {
        let mut content=pack();
        content.leisure.stale_per_repeat=500;content.leisure.fresh_days=3;content.leisure.stale_floor=500;content.leisure.company_from=300;content.leisure.company_bonus=500;
        content.traits.push(TraitDef {family:TraitFamily::Lifestyle,levels:vec!["Angler".into()],..TraitDef::axis(TraitId(0),"angler")});
        content.lifestyles.push(LifestyleDef {earns:TraitId(0),source:LifestyleSource::Pastime(PastimeId(0)),unit:LifestyleUnit::Hours,first:3,each:3,fades:false,lost_by:None});
        content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"lifestyle-earned".into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema("lifestyle-earned"),consequences:crate::tests::shipped_consequences("lifestyle-earned")});
        let mut world=world_of(&content);
        world.players[ME.index()].nerve.stress=60;
        fish(&mut world,ME,BANK,2).unwrap();
        let me=&world.players[ME.index()];
        assert_eq!((me.nerve.stress,me.nerve.leisure.recent.len(),me.nerve.leisure.minutes,me.nerve.leisure.level(TraitId(0))),(44,1,(0,0),0),"eight an hour, remembered as the pastime; it may have been a day's work, and is none of the day's leisure");
        fish(&mut world,ME,BANK,2).unwrap();
        let me=&world.players[ME.index()];
        assert_eq!((me.nerve.stress,me.nerve.leisure.level(TraitId(0))),(36,1),"a second bout the same day is half as fresh, and four hours by the water are an angler's");
        assert_eq!(events(&world,"lifestyle-earned"),1);
        // Someone warm fishing the same bank is company.
        world.players[OTHER.index()].nerve.stress=60;
        world.players[OTHER.index()].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:ME,familiarity:Permille::ONE,trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(400),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        fish(&mut world,ME,BANK,1).unwrap();
        fish(&mut world,OTHER,BANK,1).unwrap();
        assert_eq!(world.players[OTHER.index()].nerve.stress,48,"eight an hour and half again for the company");
        // The line is worked with its own verb: nobody idles a session by the water without one.
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:Action::Relax {pastime:PastimeId(0),hours:1}}).action_failure,Some(Failure::NotAllowedHere));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_catch_is_sold_from_the_pantry_the_poorest_first_at_the_price_of_its_grade() {
        let mut world=world();
        for id in [ME,OTHER] {world.players[id.index()].body.location=TOWN;}
        let trout=kind("trout");
        world.add_graded(ME,trout,1,2, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,trout,3,1, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,trout,5,1, Some(crate::ledger::Source::Birth)).unwrap();
        let sell=|world:&mut World,item,qty|{world.players[ME.index()].activity=None;world.apply(ME,Turn {acts:vec![Act::Sell {vendor:VendorId(0),item,qty}],action:Action::Wait {minutes:1}}).act_failures};
        assert_eq!(sell(&mut world,trout,5),[(0,Failure::MissingItems)]);
        assert_eq!(sell(&mut world,trout,0),[(0,Failure::InvalidParams)]);
        assert_eq!(world.players[ME.index()].wallet,300,"a refusal changes nothing");
        assert!(sell(&mut world,trout,3).is_empty());
        // Two scrawny at 14 and one good at 26: seven tenths and thirteen tenths of twenty.
        assert_eq!((world.players[ME.index()].wallet,world.money_sources),(354,54));
        assert_eq!(world.players[ME.index()].larder.pantry.iter().map(|entry|(entry.grade,entry.qty)).collect::<Vec<_>>(),[(5,1)],"the trophy is kept for last");
        assert!(sell(&mut world,trout,1).is_empty());
        assert_eq!(world.players[ME.index()].wallet,404,"a trophy fetches two and a half times the price");
        let angling=&world.players[ME.index()].larder.angling;
        assert_eq!((angling.sold,angling.earned,angling.traded),(4,104,0),"what a vendor took is counted apart from what went to people");
        assert!(world.chronicle.is_empty(),"and a catch sold is an everyday thing nobody tells of");
        world.queue.clear();world.players[ME.index()].activity=None;world.sync_fame_fixture();world.validate_invariants().unwrap();
    }

    #[test]
    fn fish_change_hands_by_exchange_and_are_counted_where_they_go() {
        let mut world=world();
        let trout=kind("trout");
        world.add_graded(ME,trout,2,3, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,kind("worm"),1,2, Some(crate::ledger::Source::Birth)).unwrap();
        world.players[OTHER.index()].slots[1]=Some(COOKING);world.players[OTHER.index()].proficiency.insert(COOKING,Permille::ZERO);
        let offer=|grade,qty|Proposal::Exchange {give:Bundle {goods:vec![Good::Graded {kind:trout,grade,qty},Good::Graded {kind:kind("worm"),grade:1,qty:1}]},want:Bundle {goods:vec![Good::Col {amount:60}]},at:FIELD,window:Window {start:SimTime(1100),end:SimTime(1200)}};
        assert_eq!(world.propose(ME,OTHER,offer(2,4),None),Err(Failure::MissingItems),"more than the pantry holds is not promised");
        assert_eq!(world.propose(ME,OTHER,offer(3,1),None),Err(Failure::MissingItems));
        assert_eq!(world.propose(ME,OTHER,offer(0,1),None),Err(Failure::InvalidParams));
        world.propose(ME,OTHER,offer(2,2),None).unwrap();
        let message=*world.players[OTHER.index()].standing.inbox.last().unwrap();world.reply(OTHER,message,true).unwrap();
        world.time=SimTime(1100);world.open_commitment(CommitmentId(u32::try_from(world.standing.commitments.len()-1).unwrap()));
        assert_eq!((held(&world,ME,"trout"),held(&world,OTHER,"trout"),held(&world,OTHER,"worm")),(1,2,1));
        assert_eq!((world.players[ME.index()].wallet,world.players[OTHER.index()].wallet),(360,240));
        let angling=&world.players[ME.index()].larder.angling;
        assert_eq!((angling.traded,angling.to_cooks),(2,2),"the fish are counted, to a cook, and the bait is not fish");
        world.sync_fame_fixture();world.validate_invariants().unwrap();
    }

    #[test]
    fn the_first_trophy_of_a_life_is_told_then_only_a_rare_kinds_and_a_snapshot_keeps_an_anglers_time() {
        let only=|fish:&str|vec![CatchDef {fish:kind(fish),weight:1000,min_proficiency:0,hours:None,weather:None,bait:None}];
        let mut content=pack();
        content.waters[BANK.index()].catches=only("minnow");
        let mut world=world_of(&content);
        skilled(&mut world,ME,1000);
        for _ in 0..12 {fish(&mut world,ME,BANK,6).unwrap();}
        let angling=world.players[ME.index()].larder.angling.clone();
        assert!(angling.caught>20);
        assert_eq!((events(&world,"trophy-catch"),events(&world,"rare-catch")),(1,0),"a master lands a trophy minnow now and then, and the first is told");
        assert_eq!(angling.records,[Record {fish:kind("minnow"),grade:5}]);
        assert_eq!(held(&world,ME,"minnow"),u32::from(angling.caught));
        world.validate_invariants().unwrap();
        // A trophy of another everyday kind is remembered and is no longer news; a rare kind's is, and is told as the trophy it is.
        let mut later=world.clone();
        std::sync::Arc::make_mut(&mut later.content).waters[BANK.index()].catches=only("trout");
        for _ in 0..12 {fish(&mut later,ME,BANK,6).unwrap();}
        assert_eq!(later.players[ME.index()].larder.angling.records,[Record {fish:kind("minnow"),grade:5},Record {fish:kind("trout"),grade:5}]);
        assert_eq!((events(&later,"trophy-catch"),events(&later,"rare-catch")),(1,0));
        std::sync::Arc::make_mut(&mut later.content).waters[BANK.index()].catches=only("koi");
        for _ in 0..2 {fish(&mut later,ME,BANK,6).unwrap();}
        assert!(held(&later,ME,"koi")>1);
        assert_eq!((events(&later,"trophy-catch"),events(&later,"rare-catch")),(2,1),"the first koi is told as the rare catch it is, and the trophy koi that follows as a trophy");
        let restored=World::restore(&content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap();
        assert_eq!(restored.hash(),world.hash());
        assert_eq!((&restored.players[ME.index()].larder.angling,&restored.waters),(&angling,&world.waters));
        world.players[ME.index()].larder.angling.records.push(Record {fish:kind("minnow"),grade:5});
        assert_eq!(world.validate_water(),Err("angling records violated".into()));
    }

    #[test]
    fn a_trophy_of_a_plain_kind_is_told_but_not_followed() {
        let mut content=pack();
        content.waters[BANK.index()].catches=vec![CatchDef {fish:kind("minnow"),weight:1000,min_proficiency:0,hours:None,weather:None,bait:None}];
        assert!(!content.items[kind("minnow").index()].rarity.is_followed());
        let mut world=world_of(&content);
        skilled(&mut world,ME,1000);
        for _ in 0..40 {if events(&world,"trophy-catch")>0 {break;} fish(&mut world,ME,BANK,6).unwrap();}
        assert!(events(&world,"trophy-catch")>0,"a master's trophy is still told");
        assert!(world.lots.is_empty()&&world.players[ME.index()].larder.lots.is_empty(),"but a plain kind's catch is only counted");
    }

    #[test]
    fn a_catch_that_is_told_is_followed_until_a_shop_has_it() {
        let mut content=pack();
        // Only a rare kind is followed.
        content.items[kind("minnow").index()].rarity=a2_content::ItemRarity::Rare;
        content.waters[BANK.index()].catches=vec![CatchDef {fish:kind("minnow"),weight:1000,min_proficiency:0,hours:None,weather:None,bait:None}];
        content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"lot-sold".into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema("lot-sold"),consequences:crate::tests::shipped_consequences("lot-sold")});
        let mut world=world_of(&content);
        skilled(&mut world,ME,1000);
        // A trophy is luck on top of skill, so the line goes in until one comes.
        for _ in 0..40 {if events(&world,"trophy-catch")>0 {break;} fish(&mut world,ME,BANK,6).unwrap();}
        // Of a master's trophies only the first is told, and that one is followed, as is the rare catch that may have come before it.
        let caught=u16::try_from(held(&world,ME,"minnow")).unwrap();
        let trophy=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="trophy-catch").unwrap().id;
        assert!(caught>1);
        let followed=world.lots.len();
        assert!((1..=2).contains(&followed));
        assert_eq!(world.lots.last(),Some(&crate::life::Lot {kind:kind("minnow"),grade:5,count:1,origin:trophy,of:None}));
        assert_eq!(world.players[ME.index()].larder.lots,(0..followed).map(|lot|crate::life::LotHeld {lot:LotId(u32::try_from(lot).unwrap()),qty:1}).collect::<Vec<_>>());
        world.validate_invariants().unwrap();
        // The trophy is the last of them to go, and each one's going to a shop is told.
        world.players[ME.index()].body.location=TOWN;
        let sell=|world:&mut World,qty|{world.players[ME.index()].activity=None;world.apply(ME,Turn {acts:vec![Act::Sell {vendor:VendorId(0),item:kind("minnow"),qty}],action:Action::Wait {minutes:1}}).act_failures};
        assert!(sell(&mut world,caught-1).is_empty());
        assert_eq!((events(&world,"lot-sold"),world.players[ME.index()].larder.lots.len()),(followed-1,1));
        assert!(sell(&mut world,1).is_empty());
        let sold=world.chronicle.last().unwrap();
        assert_eq!((events(&world,"lot-sold"),sold.actors.clone(),crate::life::lots::lot_of_value(sold.value)),(followed,vec![ME],(LotId(u32::try_from(followed-1).unwrap()),1)));
        assert!(world.players[ME.index()].larder.lots.is_empty());
        world.validate_invariants().unwrap();
    }
}
