//! Crafting: the one verb by which anything is made. A recipe says what goes in, where
//! and how long; this says who may follow it, how good what comes out is, and where it
//! is kept: a thing in the hand, parts, servings in the pantry, or a batch that stands.
//! Tempering a weapon, making a limb for someone and taking a made thing apart to learn
//! it are the same verb with a piece or a person named.

use a2_base::ids::*;
use a2_base::fixed::{ceil_div, mul_div};
use a2_base::{Part, Permille, SimTime, Station, Stock};
use a2_content::making::{Output, PLAIN};
use a2_content::runtime::{ChronicleName, RelRuleName, SkillName};
use a2_content::stats::Stat;
use a2_content::{IngredientNeed, ItemKind, ItemRarity, Made, RecipeDef};
use a2_protocol::{BatchStatus, Bundle, Failure, Good, Graded, StationQuote};
use serde::{Deserialize, Serialize};
use crate::life::{Batch, StationAccess, MAX_PANTRY};
use crate::rng::{stream, RngTag};
use crate::state::*;
use crate::World;

/// The five crafts, in the order a person's tally of work is kept.
pub const CRAFTS:[SkillName;5]=[SkillName::Smithing,SkillName::Tailoring,SkillName::Carpentry,SkillName::Cooking,SkillName::Mixing];
/// The most batches one person may have standing at once.
pub const MAX_BATCHES:usize=4;

/// What a person has made, counted where nothing else keeps it: finished pieces of work
/// by craft (as [`CRAFTS`] orders them) and then by grade, and the healing draughts they
/// have made and have bought.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Works { pub made:[[u16;5];5], pub draughts_made:u16, pub draughts_bought:u16 }

/// How a piece of work is done, which follows from the recipe and from what is named with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Work {
    /// Make what the recipe makes. `unknown` is someone working out a recipe nobody taught them.
    Make {unknown:bool},
    Temper {item:ItemId,plus:u8,success:Permille},
    /// Make a limb and fit it where `patient` lost the part their injuries name `part`.
    Limb {patient:PlayerId,part:u8},
    TakeApart {item:ItemId},
}

/// Everything a piece of work was checked to need, so that doing it cannot fail halfway.
struct Plan {work:Work,craft:SkillId,minutes:u32,fee:u32,grade:u8,taken:Vec<Graded>,stacks:Vec<(ItemKindId,u16)>}

/// What a recipe's ingredient lines would take from a pantry and from what is carried,
/// and the grade of the main ingredient: the first line's, at the worst of what is taken
/// for it. The main line is filled from the best there is and every other from the
/// worst, so a fine thing is spent where it shows.
#[allow(clippy::type_complexity)]
pub(crate) fn ingredients_from(content:&a2_content::Content,held:&[Graded],carried:&dyn Fn(ItemKindId)->u16,recipe:&RecipeDef)->Result<(Vec<Graded>,Vec<(ItemKindId,u16)>,Option<u8>),Failure> {
    let mut pantry=held.to_vec();
    let (mut taken,mut stacks,mut main)=(Vec::<Graded>::new(),Vec::<(ItemKindId,u16)>::new(),None);
    for (line,&(need,qty)) in recipe.ingredients.iter().enumerate() {
        // A key asked for as an ingredient is carried, not kept in the pantry.
        if let IngredientNeed::Item(kind)=need && content.items[kind.index()].kind==ItemKind::Key {
            let pledged:u16=stacks.iter().filter(|(held,_)|*held==kind).map(|(_,count)|*count).sum();
            if carried(kind)<pledged.checked_add(qty).ok_or(Failure::InvalidParams)? {return Err(Failure::MissingItems);}
            stacks.push((kind,qty));continue;
        }
        let fits=|held:&Graded|match need {IngredientNeed::Item(kind)=>held.kind==kind,IngredientNeed::AnyOf(group)=>content.food_group(held.kind)==Some(group)};
        let mut left=qty;
        while left>0 {
            let candidates=pantry.iter().enumerate().filter(|(_,held)|held.qty>0&&fits(held));
            let Some((at,_))=(if line==0 {candidates.max_by_key(|(_,held)|(held.grade,std::cmp::Reverse(held.kind)))}else{candidates.min_by_key(|(_,held)|(held.grade,held.kind))}) else {return Err(Failure::MissingItems);};
            let take=left.min(pantry[at].qty);
            pantry[at].qty-=take;left-=take;
            if line==0 {main=Some(main.map_or(pantry[at].grade,|worst:u8|worst.min(pantry[at].grade)));}
            match taken.iter_mut().find(|held|(held.kind,held.grade)==(pantry[at].kind,pantry[at].grade)) {Some(held)=>held.qty+=take,None=>taken.push(Graded {kind:pantry[at].kind,grade:pantry[at].grade,qty:take})}
        }
    }
    Ok((taken,stacks,main))
}

impl World {
    /// Whether someone can work at a station where they are, and on what terms: at their
    /// own if they have one there, and otherwise at one that is nobody's.
    pub fn station_access(&self,id:PlayerId,station:Station)->Option<StationAccess> {
        self.station(id,station).or_else(||self.content.public_station(self.players[id.index()].body.location,station).map(|fee|StationAccess {fee,shift:0}))
    }
    pub(crate) fn observe_stations(&self,player:&Player)->Vec<StationQuote> {
        Station::ALL.iter().filter_map(|&station|self.station_access(player.id,station).map(|access|StationQuote {station,fee:access.fee,shift:access.shift})).collect()
    }
    pub(crate) fn observe_batches(&self,player:&Player)->Vec<BatchStatus> {
        self.batches.iter().enumerate().filter(|(_,batch)|batch.owner==player.id).map(|(index,batch)|BatchStatus {batch:u32::try_from(index).expect("batches fit"),recipe:batch.recipe,at:batch.at,grade:self.batch_grade(batch),ready:batch.ready}).collect()
    }
    /// What a batch would be taken at now: what it was laid down at, and where its recipe
    /// says it ages, a grade more for each stretch it has been left since it was ready.
    /// Age never carries a batch past the cap, and never lowers one made better than it.
    fn batch_grade(&self,batch:&Batch)->u8 {
        let rules=&self.content.crafting;
        if !self.content.recipes[batch.recipe.index()].ages||self.time<batch.ready {return batch.grade;}
        let aged=(self.time.0-batch.ready.0)/(1440*u32::from(rules.age_days.max(1)));
        u8::try_from((u32::from(batch.grade)+aged).min(u32::from(rules.age_cap.max(batch.grade)))).expect("a grade fits")
    }

    /// How much of a stock someone could pay out now. Bulk still carried as the thing it
    /// dropped as counts for the stock it feeds: it is rendered down when work asks for it.
    pub fn stock_on_hand(&self,id:PlayerId,stock:Stock)->u32 {
        let player=&self.players[id.index()];
        u32::from(player.making.stocks[stock.index()])+self.content.materials.iter().filter(|def|def.stock==stock).map(|def|u32::from(player.inventory.get(&def.item).copied().unwrap_or(0))*u32::from(def.worth)).sum::<u32>()
    }
    /// Pays out of a stock, rendering down carried bulk that feeds it, lowest kind first,
    /// only as far as the holding falls short. Nothing changes if it cannot be paid.
    pub fn draw_stock(&mut self,id:PlayerId,stock:Stock,amount:u16)->Result<(),Failure> {
        if self.stock_on_hand(id,stock)<u32::from(amount) {return Err(Failure::MissingItems);}
        let feeds:Vec<_>=self.content.materials.iter().filter(|def|def.stock==stock&&def.worth>0).map(|def|(def.item,def.worth)).collect();
        for (item,worth) in feeds {
            while self.players[id.index()].making.stocks[stock.index()]<amount&&self.players[id.index()].inventory.get(&item).copied().unwrap_or(0)>0 {
                self.consume(id,item,1)?;self.add_stock(id,stock,worth)?;
            }
        }
        self.spend_stock(id,stock,amount)
    }

    fn craft_proficiency(&self,id:PlayerId,craft:SkillId)->Option<u16> {
        let player=&self.players[id.index()];
        player.slots.contains(&Some(craft)).then(||player.proficiency.get(&craft).map_or(0,|held|held.get()))
    }
    /// A craft's proficiency as far as it reaches for this person in what it makes.
    fn craft_reach(&self,id:PlayerId,craft:SkillId,proficiency:u16)->u16 {
        u16::try_from(mul_div(i64::from(proficiency),self.rate(id,Stat::Reach(craft)),1000).min(1000)).expect("a proficiency fits")
    }
    /// The first key tempering may ask for that someone holds.
    fn tempering_key_held(&self,id:PlayerId)->Option<ItemKindId> {
        self.content.tempering_keys().into_iter().find(|key|self.players[id.index()].inventory.get(key).copied().unwrap_or(0)>0)
    }

    /// Checks a piece of work through and says what doing it takes.
    fn plan_make(&self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<Plan,Failure> {
        let content=&self.content;
        let def=content.recipes.get(recipe.index()).ok_or(Failure::InvalidParams)?;
        let output=content.output(def).ok_or(Failure::InvalidParams)?;
        let player=&self.players[id.index()];
        let proficiency=self.craft_proficiency(id,def.craft).ok_or(Failure::MissingSkill)?;
        let known=self.knows_recipe(id,recipe)||content.trade_recipe(def);
        let owned=|item:ItemId|self.items.get(item.index()).filter(|held|held.owner==ItemOwner::Player(id)).ok_or(Failure::MissingItems);
        let limb=matches!(output,Output::Unique(kind) if content.items[kind.index()].kind==ItemKind::Prosthetic);
        if patient.is_some()&&!limb {return Err(Failure::InvalidParams);}
        let work=match (output,item) {
            (Output::Tempering {plus},Some(item))=>{
                let piece=owned(item)?;
                let Made::Tempering {success,..}=def.makes else {unreachable!("a tempering recipe tempers")};
                if content.items[piece.kind.index()].kind!=ItemKind::Weapon||u16::from(plus)!=u16::from(piece.plus)+1||u16::from(plus)>content.max_plus(piece.kind,piece.grade) {return Err(Failure::InvalidParams);}
                Work::Temper {item,plus,success}
            }
            (Output::Tempering {..},None)=>return Err(Failure::InvalidParams),
            (Output::Unique(kind),None) if limb=>{
                let patient=patient.unwrap_or(id);
                let other=self.players.get(patient.index()).ok_or(Failure::TargetUnavailable)?;
                if !other.is_alive()||other.body.location!=player.body.location {return Err(Failure::TargetUnavailable);}
                let part=other.injuries.iter().find(|injury|injury.bare_loss()&&self.links.prosthetic_for(&self.battle,injury.part)==Some(kind)).ok_or(Failure::InvalidParams)?.part;
                if other.unique_items.len()>=16 {return Err(Failure::InvalidParams);}
                Work::Limb {patient,part}
            }
            (Output::Unique(kind),Some(item)) if !limb=>{
                let piece=owned(item)?;
                // Only what is not already known is learned by taking its work apart.
                if piece.kind!=kind||known||commission.is_some()||player.weapon==Some(item)||player.armor==Some(item) {return Err(Failure::InvalidParams);}
                Work::TakeApart {item}
            }
            (_,Some(_))=>return Err(Failure::InvalidParams),
            (_,None)=>{
                if !known&&i32::from(proficiency)<i32::from(def.difficulty)+i32::from(content.crafting.work_out_margin) {return Err(Failure::MissingSkill);}
                Work::Make {unknown:!known}
            }
        };
        if !known&&commission.is_some() {return Err(Failure::MissingSkill);}
        // What stands for days is its maker's to collect, so nothing that stands is made to order.
        if commission.is_some()&&def.batch_days>0 {return Err(Failure::InvalidParams);}
        if let Some(cid)=commission {self.validate_commission(id,cid,recipe,item)?;}
        let access=self.station_access(id,def.station).ok_or(Failure::NotAllowedHere)?;
        let speed=self.rate(id,Stat::Speed(def.craft)).max(1);
        let slowed=if matches!(work,Work::Make {unknown:true}) {i64::from(content.crafting.work_out_minutes.max(1000))}else{1000};
        let minutes=u32::try_from(ceil_div(i64::from(def.minutes)*slowed,speed).max(1)).expect("a paced duration fits");
        let fee=access.fee.checked_mul(u32::try_from(ceil_div(i64::from(minutes),60)).expect("hours fit")).ok_or(Failure::InvalidParams)?;
        if player.wallet<fee {return Err(Failure::InsufficientCol);}
        if matches!(work,Work::TakeApart {..}) {return Ok(Plan {work,craft:def.craft,minutes,fee,grade:1,taken:Vec::new(),stacks:Vec::new()});}

        for &(stock,amount) in &def.fuel {if self.stock_on_hand(id,stock)<u32::from(amount) {return Err(Failure::MissingItems);}}
        let cask=u16::from(def.needs_cask);
        for part in Part::ALL {
            let asked:u16=def.parts.iter().filter(|(needed,_)|needed==part).map(|(_,qty)|*qty).sum::<u16>()+if *part==Part::Cask {cask}else{0};
            if u16::from(player.making.parts[part.index()])<asked {return Err(Failure::MissingItems);}
        }
        let (taken,mut stacks,main)=ingredients_from(content,&player.larder.pantry,&|kind|player.inventory.get(&kind).copied().unwrap_or(0),def)?;
        stacks.extend(def.keys.iter().copied());
        if content.asks_tempering_key(def) {stacks.push((self.tempering_key_held(id).ok_or(Failure::MissingItems)?,1));}
        let mut asked=std::collections::BTreeMap::<ItemKindId,u32>::new();
        for &(kind,qty) in &stacks {*asked.entry(kind).or_default()+=u32::from(qty);}
        if asked.iter().any(|(kind,qty)|u32::from(player.inventory.get(kind).copied().unwrap_or(0))<*qty) {return Err(Failure::MissingItems);}

        let reach=content.reach_grade(self.craft_reach(id,def.craft,proficiency),def.difficulty,access.shift);
        let grade=main.map_or(reach,|main|reach.min(main.saturating_add(content.crafting.input_bonus))).clamp(1,5);
        // What comes out has to have somewhere to go before anything is spent on it.
        let count=self.output_count(id,def);
        match output {
            Output::Unique(_) if limb=>{}
            Output::Unique(_)=>if player.unique_items.len()+usize::from(def.quantity)>16 {return Err(Failure::InvalidParams);},
            Output::Graded(kind)=>if def.batch_days==0 {
                let entries=player.larder.pantry.iter().filter(|held|!taken.iter().any(|gone|(gone.kind,gone.grade,gone.qty)==(held.kind,held.grade,held.qty))).count();
                let held=player.larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
                if (held==0&&entries>=MAX_PANTRY)||held.checked_add(count).is_none() {return Err(Failure::InvalidParams);}
            },
            Output::Stack(kind)=>{
                let held=player.inventory.get(&kind).copied().unwrap_or(0);
                if held.checked_add(count).is_none()||(held==0&&player.inventory.len()>=crate::conditions::stack_kinds(content,player)) {return Err(Failure::InvalidParams);}
            }
            Output::Part(part)=>if u16::from(player.making.parts[part.index()])+count>u16::from(u8::MAX) {return Err(Failure::InvalidParams);},
            Output::Tempering {..}=>{}
        }
        if def.batch_days>0&&self.batches.iter().filter(|batch|batch.owner==id).count()>=MAX_BATCHES {return Err(Failure::InvalidParams);}
        Ok(Plan {work,craft:def.craft,minutes,fee,grade,taken,stacks})
    }
    /// How many of a counted thing one making gives this person: what the recipe makes,
    /// each serving counted, more or fewer by how much comes of their work.
    fn output_count(&self,id:PlayerId,def:&RecipeDef)->u16 {
        let written=i64::from(def.quantity)*i64::from(def.servings.unwrap_or(1));
        u16::try_from(mul_div(written,self.rate(id,Stat::Yield(def.craft)),1000).clamp(1,i64::from(u16::MAX))).expect("clamped to fit")
    }
    pub(crate) fn validate_commission(&self,id:PlayerId,cid:CommitmentId,recipe:RecipeId,item:Option<ItemId>)->Result<(),Failure> {
        let commitment=self.commitments.get(cid.index()).ok_or(Failure::InvalidParams)?;
        if commitment.phase!=CPhase::Open||!commitment.obligations.iter().any(|duty|duty.who==id&&duty.status==OStatus::Pending&&duty.duty==(Duty::Make {recipe,item})) {return Err(Failure::InvalidParams);}
        Ok(())
    }

    /// Checks that `id` can begin this work now and says how many minutes it takes.
    pub(crate) fn begin_make(&self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<u32,Failure> {
        self.plan_make(id,recipe,item,patient,commission).map(|plan|plan.minutes)
    }

    /// Does the work: pays for the station, spends what the recipe asks, and puts what
    /// comes of it where it is kept. Everything is checked again first, so a piece of
    /// work that can no longer be done changes nothing.
    pub(crate) fn finish_make(&mut self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<(),Failure> {
        let plan=self.plan_make(id,recipe,item,patient,commission)?;
        let def=self.content.recipes[recipe.index()].clone();
        let location=self.players[id.index()].body.location;
        self.pay_sink(id,plan.fee)?;
        if let Work::TakeApart {item}=plan.work {return self.take_apart(id,&def,item,location);}
        for &(stock,amount) in &def.fuel {self.draw_stock(id,stock,amount)?;}
        for &(part,qty) in &def.parts {self.take_parts(id,part,u8::try_from(qty).map_err(|_|Failure::InvalidParams)?)?;}
        if def.needs_cask {self.take_parts(id,Part::Cask,1)?;}
        for held in &plan.taken {self.take_graded(id,held.kind,held.grade,held.qty)?;}
        for &(kind,qty) in &plan.stacks {self.consume(id,kind,qty)?;}
        match plan.work {
            Work::Temper {item,plus,success}=>return self.temper(id,item,plus,success,commission,Some(id)),
            Work::Limb {patient,part}=>self.fit_limb(id,patient,part,&def,plan.grade,location),
            Work::Make {unknown}=>self.put_made(id,&def,plan.grade,unknown,commission,location)?,
            Work::TakeApart {..}=>unreachable!("returned above"),
        }
        self.practise(id,plan.craft,&def,plan.grade);
        Ok(())
    }

    /// An hour's making teaches what an hour's making teaches, whatever was made; the
    /// piece is counted in the maker's tally at its grade.
    fn practise(&mut self,id:PlayerId,craft:SkillId,def:&RecipeDef,grade:u8) {
        let gain=mul_div(i64::from(self.content.crafting.practice_gain),i64::from(def.minutes),60).clamp(1,1000);
        self.grow_skill_id(id,craft,u16::try_from(gain).expect("clamped to fit"));
        if let Some(at)=CRAFTS.iter().position(|name|self.content.runtime.skill(*name)==Some(craft)) {
            let made=&mut self.players[id.index()].making.works.made[at][usize::from(grade.clamp(1,5))-1];
            *made=made.saturating_add(1);
        }
    }

    /// Puts what an ordinary making made where it is kept, tells what of it is worth
    /// telling, and hands on what was made to order.
    fn put_made(&mut self,id:PlayerId,def:&RecipeDef,grade:u8,unknown:bool,commission:Option<CommitmentId>,location:LocationId)->Result<(),Failure> {
        let output=self.content.output(def).expect("planned work makes something");
        let count=self.output_count(id,def);
        let customer=commission.map(|cid|self.commitments[cid.index()].created_by).filter(|customer|*customer!=id);
        let mut actors=vec![id];actors.extend(customer);
        let value=i32::from(def.id.0);
        if unknown {self.learn_recipe(id,def.id);self.record(ChronicleName::RecipeWorkedOut,vec![id],location,None,None,value);}
        let (mut first,mut delivered)=(None,None);
        if def.batch_days>0 {
            let ready=SimTime(self.time.0.checked_add(u32::from(def.batch_days)*1440).expect("time fits"));
            self.batches.push(Batch {owner:id,recipe:def.id,at:location,grade,ready});
            self.record(ChronicleName::BatchLaid,vec![id],location,None,None,value);
        } else {
            match output {
                Output::Unique(kind)=>for _ in 0..def.quantity {
                    let made=self.create_item(kind,id);
                    self.items[made.index()].grade=grade;self.items[made.index()].maker=Some(id);
                    first.get_or_insert(made);
                },
                Output::Graded(kind)=>{self.add_graded(id,kind,grade,count)?;delivered=Some(Good::Graded {kind,grade,qty:count});}
                Output::Stack(kind)=>{
                    let held=self.players[id.index()].inventory.entry(kind).or_default();
                    *held=held.checked_add(count).ok_or(Failure::InvalidParams)?;
                    delivered=Some(Good::Items {kind,qty:count});
                }
                Output::Part(part)=>{let qty=u8::try_from(count).map_err(|_|Failure::InvalidParams)?;self.add_parts(id,part,qty)?;delivered=Some(Good::Parts {part,qty});}
                Output::Tempering {..}=>unreachable!("tempering is its own work"),
            }
            if let Output::Graded(kind)|Output::Stack(kind)=output && self.content.is_draught(kind) {
                let made=&mut self.players[id.index()].making.works.draughts_made;*made=made.saturating_add(count);
            }
        }
        if let Err(at)=self.first_made.binary_search(&def.id) {
            self.first_made.insert(at,def.id);
            self.record(ChronicleName::RecipeFirst,vec![id],location,first,None,value);
        }
        if let Some(made)=first {
            if def.tier>=ItemRarity::Rare {self.record(ChronicleName::MadeRare,actors.clone(),location,Some(made),commission,i32::from(grade));}
            if grade==5 {self.record(ChronicleName::Masterwork,vec![id],location,Some(made),None,value);}
        }
        if let Some(cid)=commission {
            // What was made is now what the maker owes: the thing itself, or the count of it.
            let due=match (first,delivered) {(Some(made),_)=>Duty::ReturnItem(made),(None,Some(good))=>Duty::Give(Bundle {goods:vec![good]}),(None,None)=>unreachable!("nothing that stands is made to order")};
            self.work_done(id,cid,def.id,None,Some(due));
            self.record(ChronicleName::MadeToOrder,actors,location,first,Some(cid),value);
        }
        Ok(())
    }

    /// The work an order asked of its maker is done: that duty is met, and the duty to
    /// hand over what was made becomes the handing over of this thing.
    fn work_done(&mut self,id:PlayerId,cid:CommitmentId,recipe:RecipeId,item:Option<ItemId>,due:Option<Duty>) {
        let obligations=&mut self.commitments[cid.index()].obligations;
        if let Some(due)=due && let Some(owed)=obligations.iter_mut().find(|duty|duty.who==id&&duty.status==OStatus::Pending&&duty.duty==Duty::Deliver) {owed.duty=due;}
        let met:Vec<_>=obligations.iter().enumerate().filter(|(_,duty)|duty.who==id&&duty.status==OStatus::Pending&&duty.duty==(Duty::Make {recipe,item})).map(|(index,_)|index).collect();
        for index in met {self.terminal_obligation(cid,index,OStatus::Met);}
        self.settle_commitments(id);
    }

    /// One attempt to temper a weapon to `plus`, by `smith` or by a shop when there is
    /// none. It is the one work that can fail: what went in is spent either way.
    // A gain of one whole proficiency already saturates every starting value.
    // Widen authored products before that cap so large valid multipliers remain safe.
    fn temper(&mut self,id:PlayerId,item:ItemId,plus:u8,success:Permille,commission:Option<CommitmentId>,smith:Option<PlayerId>)->Result<(),Failure> {
        let tuning=&self.content.tuning;
        let multiplier=match smith {None=>i64::from(tuning.npc_success_multiplier),Some(smith)=>i64::from(tuning.player_upgrade_success_base)+mul_div(i64::from(self.skill(smith,SkillName::Smithing)),1,i64::from(tuning.player_upgrade_skill_divisor))};
        let chance=Permille::new(i32::try_from(mul_div(i64::from(success.get()),multiplier,1000)).expect("chance fits"));
        let won=stream(self.seed,RngTag::Upgrade,u64::from(item.0),u64::from(self.next_episode)).roll(chance);
        let piece=&mut self.items[item.index()];
        if won {piece.plus=plus;if let Some(smith)=smith && piece.maker.is_none() {piece.maker=Some(smith);}}
        if piece.upgrades.len()>=16 {piece.upgrades.remove(0);}
        piece.upgrades.push((self.time,id,plus,won));
        if let Some(smith)=smith {
            let gain=u64::from(tuning.smithing_skill_gain)*u64::from(plus)*u64::from(if won {tuning.smithing_success_gain_multiplier}else{1});
            self.grow_skill(smith,SkillName::Smithing,u16::try_from(gain.min(1000)).expect("bounded proficiency gain"));
        }
        let mut actors=vec![id];
        if let Some(cid)=commission {let customer=self.commitments[cid.index()].created_by;if customer!=id {actors.push(customer);}}
        self.record(if smith.is_some() {ChronicleName::Upgrade}else{ChronicleName::NpcUpgrade},actors,self.players[id.index()].body.location,Some(item),commission,if won {i32::from(plus)}else{-i32::from(plus)});
        if let Some(cid)=commission {
            let recipe=self.content.tempering(plus).expect("the work was by a tempering recipe").id;
            self.work_done(id,cid,recipe,Some(item),None);
        }
        Ok(())
    }

    /// What a shop's smith asks to temper a piece of the customer's once more: the
    /// recipe it would follow. It does no rare work.
    pub(crate) fn shop_tempering(&self,id:PlayerId,item:ItemId,plus:u8)->Result<&RecipeDef,Failure> {
        let content=&self.content;
        let piece=self.items.get(item.index()).filter(|held|held.owner==ItemOwner::Player(id)).ok_or(Failure::MissingItems)?;
        if content.items[piece.kind.index()].kind!=ItemKind::Weapon||u16::from(plus)!=u16::from(piece.plus)+1||u16::from(plus)>content.max_plus(piece.kind,piece.grade) {return Err(Failure::InvalidParams);}
        let def=content.tempering(plus).ok_or(Failure::InvalidParams)?;
        if content.crafting.npc_tier.is_some_and(|tier|def.tier>=tier)||content.asks_tempering_key(def) {return Err(Failure::NotAllowedHere);}
        Ok(def)
    }
    /// A shop's smith tempers a piece from what the customer brings, for its fee.
    pub(crate) fn temper_at_shop(&mut self,id:PlayerId,item:ItemId,plus:u8)->Result<(),Failure> {
        let def=self.shop_tempering(id,item,plus)?.clone();
        let Made::Tempering {success,..}=def.makes else {unreachable!("a tempering recipe tempers")};
        let player=&self.players[id.index()];
        if def.fuel.iter().any(|&(stock,amount)|self.stock_on_hand(id,stock)<u32::from(amount))||def.keys.iter().any(|(kind,qty)|player.inventory.get(kind).copied().unwrap_or(0)<*qty)||def.parts.iter().any(|&(part,qty)|u16::from(player.making.parts[part.index()])<qty) {return Err(Failure::MissingItems);}
        self.pay_sink(id,u32::from(self.content.tuning.npc_upgrade_fee))?;
        for &(stock,amount) in &def.fuel {self.draw_stock(id,stock,amount)?;}
        for &(part,qty) in &def.parts {self.take_parts(id,part,u8::try_from(qty).map_err(|_|Failure::InvalidParams)?)?;}
        for &(kind,qty) in &def.keys {self.consume(id,kind,qty)?;}
        self.temper(id,item,plus,success,None,None)
    }

    /// Fits the limb just made where the patient lost the part, and takes the fee, or as
    /// much of it as the patient has: a smith does not leave someone one-handed over what
    /// they cannot pay. The thing made is the patient's, and remembers its maker.
    fn fit_limb(&mut self,smith:PlayerId,patient:PlayerId,part:u8,def:&RecipeDef,grade:u8,location:LocationId) {
        let Made::Item(kind)=def.makes else {unreachable!("a limb is a thing")};
        if smith!=patient {
            let fee=u32::from(self.content.tuning.prosthetic_fee).min(self.players[patient.index()].wallet);
            self.players[patient.index()].wallet-=fee;self.players[smith.index()].wallet=self.players[smith.index()].wallet.checked_add(fee).expect("wallet fits");
        }
        let item=self.create_item(kind,patient);
        self.items[item.index()].maker=Some(smith);self.items[item.index()].grade=grade;
        let worn=self.players[patient.index()].injuries.iter_mut().find(|injury|injury.part==part&&injury.bare_loss()).expect("the plan found the loss");
        worn.prosthetic=Some(item);
        let actors=if smith==patient {vec![smith]}else{vec![smith,patient]};
        let event=self.record(ChronicleName::ProstheticMade,actors,location,Some(item),None,i32::from(part));
        if smith!=patient {self.relation_effect(patient,smith,RelRuleName::MadeMyLimb,event,None);}
    }

    /// Destroys a made thing for a chance to learn how it was made: better the further
    /// the hand is over the recipe's difficulty, and never less than the floor.
    fn take_apart(&mut self,id:PlayerId,def:&RecipeDef,item:ItemId,location:LocationId)->Result<(),Failure> {
        let rules=self.content.crafting.clone();
        let proficiency=self.craft_proficiency(id,def.craft).ok_or(Failure::MissingSkill)?;
        let chance=(i32::from(rules.take_apart_base)+i32::from(proficiency)-i32::from(def.difficulty)).clamp(i32::from(rules.take_apart_floor).min(1000),1000);
        let learned=stream(self.seed,RngTag::Making,u64::from(item.0),u64::from(self.next_episode)).roll(Permille::new(chance));
        self.transfer_item(item,ItemOwner::Destroyed);
        if learned {self.learn_recipe(id,def.id);}
        self.record(ChronicleName::TakenApart,vec![id],location,Some(item),None,i32::from(learned));
        let gain=mul_div(i64::from(rules.practice_gain),i64::from(def.minutes),60).clamp(1,1000);
        self.grow_skill_id(id,def.craft,u16::try_from(gain).expect("clamped to fit"));
        Ok(())
    }

    /// Takes what a finished batch of the actor's made, where it stands.
    pub(crate) fn open_batch(&mut self,id:PlayerId,batch:u32)->Result<(),Failure> {
        let index=usize::try_from(batch).map_err(|_|Failure::InvalidParams)?;
        let held=self.batches.get(index).ok_or(Failure::InvalidParams)?.clone();
        if held.owner!=id {return Err(Failure::TargetUnavailable);}
        if held.at!=self.players[id.index()].body.location {return Err(Failure::NotAtLocation);}
        if self.time<held.ready {return Err(Failure::NotAllowedHere);}
        let def=self.content.recipes[held.recipe.index()].clone();
        let grade=self.batch_grade(&held);
        let count=self.output_count(id,&def);
        let player=&self.players[id.index()];
        match self.content.output(&def).ok_or(Failure::InvalidParams)? {
            Output::Graded(kind)=>self.add_graded(id,kind,grade,count)?,
            Output::Stack(kind)=>{
                let carried=player.inventory.get(&kind).copied().unwrap_or(0);
                if carried==0&&player.inventory.len()>=crate::conditions::stack_kinds(&self.content,player) {return Err(Failure::InvalidParams);}
                let total=carried.checked_add(count).ok_or(Failure::InvalidParams)?;
                self.players[id.index()].inventory.insert(kind,total);
            }
            Output::Part(part)=>self.add_parts(id,part,u8::try_from(count).map_err(|_|Failure::InvalidParams)?)?,
            Output::Unique(kind)=>{
                if player.unique_items.len()+usize::from(def.quantity)>16 {return Err(Failure::InvalidParams);}
                for _ in 0..def.quantity {let made=self.create_item(kind,id);self.items[made.index()].grade=grade;self.items[made.index()].maker=Some(id);}
            }
            Output::Tempering {..}=>return Err(Failure::InvalidParams),
        }
        if let Output::Graded(kind)|Output::Stack(kind)=self.content.output(&def).expect("checked above") && self.content.is_draught(kind) {
            let made=&mut self.players[id.index()].making.works.draughts_made;*made=made.saturating_add(count);
        }
        self.batches.remove(index);
        // The cask the batch stood in comes back with it; one too many to carry is left behind.
        if def.needs_cask {let casks=&mut self.players[id.index()].making.parts[Part::Cask.index()];*casks=casks.saturating_add(1);}
        self.record(ChronicleName::BatchOpened,vec![id],held.at,None,None,i32::from(grade));
        Ok(())
    }

    /// How good a made piece is in a fight against a plain one of its kind, permille.
    pub(crate) fn grade_quality(&self,grade:u8)->i64 {
        if grade==0 {return 1000;}
        (1000+(i64::from(grade)-i64::from(PLAIN))*i64::from(self.content.crafting.quality_per_grade)).max(1)
    }
    pub(crate) fn validate_crafting(&self)->Result<(),String> {
        if self.first_made.windows(2).any(|pair|pair[0]>=pair[1])||self.first_made.iter().any(|recipe|recipe.index()>=self.content.recipes.len()) {return Err("recipes first made violated".into());}
        for player in &self.players {if self.batches.iter().filter(|batch|batch.owner==player.id).count()>MAX_BATCHES {return Err("batches of one person violated".into());}}
        Ok(())
    }
}
