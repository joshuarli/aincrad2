//! Crafting: the one verb by which anything is made. A recipe says what goes in, where
//! and how long; this says who may follow it, how good what comes out is, and where it
//! is kept: a thing in the hand, parts, servings in the pantry, or a batch that stands.
//! Tempering a weapon, making a limb for someone and taking a made thing apart to learn
//! it are the same verb with a piece or a person named.
use crate::tuning_trace::SkillLearningSource;

use crate::receipt::Receipt;
use crate::rng::RngTag;
use a2_base::ids::*;
use a2_base::fixed::{ceil_div, mul_div};
use a2_base::{Part, Permille, SimTime, Station, Stock};
use a2_content::making::{Output, PLAIN};
use a2_content::runtime::{CurveName, RelRuleName, SkillName};
use a2_content::stats::Stat;
use a2_content::{IngredientNeed, ItemKind, ItemRarity, Made, RecipeDef};
use a2_protocol::{BatchStatus, Bundle, Failure, Good, Graded, StationQuote};
use serde::{Deserialize, Serialize};
use crate::life::lots::Figures;
use crate::life::{Batch, StationAccess, MAX_PANTRY};
use a2_content::DrawKind;
use crate::chance::Odds;
use crate::state::*;
use crate::World;
pub use a2_model::reckon::{ingredients_from, MAX_BATCHES};

/// The five crafts, in the order a person's tally of work is kept.
pub const CRAFTS:[SkillName;5]=[SkillName::Smithing,SkillName::Tailoring,SkillName::Carpentry,SkillName::Cooking,SkillName::Mixing];
/// What a person has made, counted where nothing else keeps it: finished pieces of work
/// by craft (as [`CRAFTS`] orders them) and then by grade, and the healing draughts they
/// have made and have bought.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Works { pub made:[[u16;5];5] }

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
/// `reach` is how far the maker's craft reaches in this work and `main` the grade of the main
/// ingredient: what the grade came of, kept for the telling. `cask` is where the cask a
/// recipe asks for comes from, for a recipe that asks for one.
struct Plan {work:Work,craft:SkillId,minutes:u32,fee:u32,grade:u8,taken:Vec<Graded>,stacks:Vec<(ItemKindId,u16)>,reach:u16,main:Option<u8>,cask:Option<Cask>}

/// Where the cask a recipe asks for comes from. A cask the maker carries is used first and
/// comes back to them when what stood in it is opened. What stands in a cellar of the
/// maker's own (their home's or their guild's) stands in that cellar's cask, and at a
/// brewhouse the house lets one of its own for a fee by the day: neither is the maker's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cask {Carried,Cellar,Hired {fee:u32}}

impl World {
    /// Whether someone can work at a station where they are, and on what terms: at their
    /// own if they have one there, and otherwise at one that is nobody's.
    pub fn station_access(&self,id:PlayerId,station:Station)->Option<StationAccess> {
        self.station(id,station).or_else(||self.content.public_station(self.players[id.index()].body.location,station).map(|fee|StationAccess {fee,shift:0}))
    }
    /// The best grade a meal can come out at where someone cooks: the open fire, a town's
    /// public kitchen, or the kitchen of a home or a guild hall, whichever they stand at.
    /// Nothing but a meal's station is capped.
    pub fn kitchen_cap(&self,id:PlayerId,station:Station)->u8 {
        if !matches!(station,Station::Kitchen|Station::Campfire) {return 5;}
        let rules=&self.content.crafting;
        let person=&self.players[id.index()];
        let own=self.guild_station(id,station).is_some()||person.home.dwelling.is_some_and(|dwelling|{let def=&self.content.dwellings[dwelling.index()];def.location==person.body.location&&def.features.iter().any(|feature|feature.station()==Some(station))});
        // A house kept in a home with a kitchen and a shopfront is a restaurant, and its kitchen the best.
        if own&&self.keeps_house_here(id) {self.content.counters.restaurant_kitchen_cap.max(rules.home_kitchen_cap)} else if own {rules.home_kitchen_cap} else if self.content.town(person.body.location).is_some() {rules.public_kitchen_cap} else {rules.campfire_cap}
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
    /// A drink that does not age keeps for its days once ready and then goes flat, a grade
    /// for each stretch it is left after, down to the lowest.
    fn batch_grade(&self,batch:&Batch)->u8 {
        let rules=&self.content.crafting;
        if self.time<batch.ready {return batch.grade;}
        let stretch=1440*u32::from(rules.age_days.max(1));
        if !self.content.recipes[batch.recipe.index()].ages {
            let kept=batch.ready.0.checked_add(1440*u32::from(self.content.brewing.keeps_days)).expect("time fits");
            let drink=matches!(self.content.recipes[batch.recipe.index()].makes,Made::Item(kind) if self.content.drinks.iter().any(|drink|drink.item==kind));
            if !drink||self.time.0<kept {return batch.grade;}
            let flat=(self.time.0-kept)/stretch+1;
            return u8::try_from(u32::from(batch.grade).saturating_sub(flat).max(1)).expect("a grade fits");
        }
        let aged=(self.time.0-batch.ready.0)/stretch;
        u8::try_from((u32::from(batch.grade)+aged).min(u32::from(rules.age_cap.max(batch.grade)))).expect("a grade fits")
    }
    /// Whether a batch has gone wrong in its cask, found when it is opened: each fault in
    /// turn with the pack's chance for it, less as far as its maker's craft reached when it
    /// was laid down, so a master's never does. Only a drink that stood in a cask can.
    fn batch_fault(&self,batch:&Batch)->Option<crate::life::making::Fault> {
        use crate::life::making::Fault;
        let def=&self.content.recipes[batch.recipe.index()];
        if !def.needs_cask {return None;}
        let rules=&self.content.brewing;
        let short=i64::from(1000-batch.reach.min(1000));
        Fault::ALL.into_iter().find(|fault|{
            let chance=mul_div(i64::from(match fault {Fault::BadCask=>rules.bad_cask,Fault::Spoiled=>rules.spoil,Fault::Stuck=>rules.stuck}),short,1000);
            if chance<=0 {return false;}
            let sound=Permille::new(i32::try_from(1000-chance.min(1000)).expect("a chance fits"));
            // Keyed by the batch itself (whose, of what, when it was ready) and the fault, so a batch has one fate however it is looked at.
            let drawn=self.chance(DrawKind::Making,batch.owner,0xB4E0_0000_0000_0000|u64::from(batch.owner.0)<<16|u64::from(batch.recipe.0),u64::from(batch.ready.0)<<2|u64::try_from(fault.value()).expect("a fault is small"),Odds::roll(sound));
            !drawn.happened()
        })
    }

    /// Whether someone holds the fuel a recipe burns: two lines of one stock are owed together.
    pub(crate) fn holds_fuel(&self,id:PlayerId,fuel:&[(Stock,u16)])->bool {
        let mut owed=[0u32;5];
        for &(stock,amount) in fuel {owed[stock.index()]+=u32::from(amount);}
        owed.iter().zip(&self.players[id.index()].making.stocks).all(|(owed,held)|*owed<=u32::from(*held))
    }
    /// Burns a recipe's fuel out of someone's stocks, or nothing if they are short of any of it.
    pub(crate) fn pay_fuel(&mut self,id:PlayerId,fuel:&[(Stock,u16)])->Result<(),Failure> {
        if !self.holds_fuel(id,fuel) {return Err(Failure::MissingItems);}
        for &(stock,amount) in fuel {self.spend_stock(id,stock,amount, Some(crate::ledger::Loss::Recipe))?;}
        Ok(())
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
    fn plan_make(&self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<Plan,Failure> {self.plan_work(id,recipe,item,patient,commission,false)}
    /// Checks a piece of work through and says what doing it takes. Work done `at_counter`
    /// is done across a counter the worker keeps, which is its station: it is paid to
    /// nobody, and is fitted as a restaurant's kitchen is for what the counter serves.
    fn plan_work(&self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>,at_counter:bool)->Result<Plan,Failure> {
        let content=&self.content;
        let def=content.recipes.get(recipe.index()).ok_or(Failure::InvalidParams)?;
        let output=content.output(def).ok_or(Failure::InvalidParams)?;
        let player=&self.players[id.index()];
        // Plain fare, and a home recipe family handed down, ask no slotted craft: whoever has what it
        // asks and a fire to cook at makes it at a beginner's hand, and a craft that is not slotted
        // learns nothing from it.
        let proficiency=match self.craft_proficiency(id,def.craft) {Some(held)=>held,None if content.plain_fare(def)||self.handed_down(id,recipe)=>0,None=>return Err(Failure::MissingSkill)};
        // Skilled work is past someone who is drunk: nothing is begun, and what was begun sober and is finished drunk comes to nothing.
        if self.too_drunk_to_work(id) {return Err(Failure::NotAllowedHere);}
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
                let part=other.fighting.injuries.iter().find(|injury|injury.bare_loss()&&self.links.prosthetic_for(&self.battle,injury.part)==Some(kind)).ok_or(Failure::InvalidParams)?.part;
                if other.unique_items.len()>=16 {return Err(Failure::InvalidParams);}
                Work::Limb {patient,part}
            }
            (Output::Unique(kind),Some(item)) if !limb=>{
                let piece=owned(item)?;
                // Only what is not already known is learned by taking its work apart.
                if piece.kind!=kind||known||commission.is_some()||player.weapon==Some(item)||player.armor.contains(item) {return Err(Failure::InvalidParams);}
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
        let access=if at_counter {StationAccess {fee:0,shift:0}} else {self.station_access(id,def.station).ok_or(Failure::NotAllowedHere)?};
        let speed=self.rate(id,Stat::Speed(def.craft)).max(1);
        let slowed=if matches!(work,Work::Make {unknown:true}) {i64::from(content.crafting.work_out_minutes.max(1000))}else{1000};
        let minutes=u32::try_from(ceil_div(i64::from(def.minutes)*slowed,speed).max(1)).expect("a paced duration fits");
        let fee=access.fee.checked_mul(u32::try_from(ceil_div(i64::from(minutes),60)).expect("hours fit")).ok_or(Failure::InvalidParams)?;
        if player.wallet<fee&&commission.map_or(0,|cid|self.order_advance(id,cid))<fee-player.wallet {return Err(Failure::InsufficientCol);}
        if matches!(work,Work::TakeApart {..}) {return Ok(Plan {work,craft:def.craft,minutes,fee,grade:1,taken:Vec::new(),stacks:Vec::new(),reach:0,main:None,cask:None});}

        if !self.holds_fuel(id,&def.fuel)||!self.holds_bill(id,&def.keys) {return Err(Failure::MissingItems);}
        let cask=self.cask_for(id,def)?;
        let fee=match cask {Some(Cask::Hired {fee:hire})=>fee.checked_add(hire).ok_or(Failure::InvalidParams)?,_=>fee};
        if player.wallet<fee&&commission.map_or(0,|cid|self.order_advance(id,cid))<fee-player.wallet {return Err(Failure::InsufficientCol);}
        for part in Part::ALL {
            let asked:u16=def.parts.iter().filter(|(needed,_)|needed==part).map(|(_,qty)|*qty).sum::<u16>()+u16::from(*part==Part::Cask&&cask==Some(Cask::Carried));
            if u16::from(player.making.parts[part.index()])<asked {return Err(Failure::MissingItems);}
        }
        // What the maker knows to harm is not cooked with, and a dish that asks for it by name is not made.
        // A remedy is not food: someone who knows a poison for what it is may make medicine of it.
        let avoided=if content.made_to_swallow(def.id) {self.avoided_kinds(id)} else {Vec::new()};
        if def.ingredients.iter().any(|(need,_)|matches!(need,IngredientNeed::Item(asked) if avoided.contains(asked))) {return Err(Failure::HarmfulFood);}
        let pantry=if avoided.is_empty() {std::borrow::Cow::Borrowed(&player.larder.pantry[..])} else {std::borrow::Cow::Owned(player.larder.pantry.iter().filter(|held|!avoided.contains(&held.kind)).cloned().collect::<Vec<_>>())};
        let (taken,mut stacks,main)=ingredients_from(content,&pantry,&|kind|player.inventory.get(&kind).copied().unwrap_or(0),def)?;
        stacks.extend(def.keys.iter().copied());
        if content.asks_tempering_key(def) {stacks.push((self.tempering_key_held(id).ok_or(Failure::MissingItems)?,1));}
        let mut asked=std::collections::BTreeMap::<ItemKindId,u32>::new();
        for &(kind,qty) in &stacks {*asked.entry(kind).or_default()+=u32::from(qty);}
        if asked.iter().any(|(kind,qty)|u32::from(player.inventory.get(kind).copied().unwrap_or(0))<*qty) {return Err(Failure::MissingItems);}

        let reached=self.craft_reach(id,def.craft,proficiency);
        let grade=self.work_grade(id,def,reached,main,access.shift,at_counter);
        // What comes out has to have somewhere to go before anything is spent on it.
        let count=self.output_count(id,def);
        match output {
            Output::Unique(_) if limb=>{}
            Output::Unique(_)=>if player.unique_items.len()+usize::from(def.quantity)>16 {return Err(Failure::InvalidParams);},
            Output::Graded(kind)=>if def.batch_days==0 {
                // A meal cooked to be eaten at once is cooked where there is a table to eat it at.
                if content.cooked_dish(kind)&&!content.seat_at(player.body.location) {return Err(Failure::NotAllowedHere);}
                let entries=player.larder.pantry.iter().filter(|held|!taken.iter().any(|gone|(gone.kind,gone.grade,gone.qty)==(held.kind,held.grade,held.qty))).count();
                let held=player.larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
                if (held==0&&entries>=MAX_PANTRY)||held.checked_add(count).is_none() {return Err(Failure::InvalidParams);}
            },
            Output::Part(part)=>if u16::from(player.making.parts[part.index()])+count>u16::from(u8::MAX) {return Err(Failure::InvalidParams);},
            Output::Tempering {..}=>{}
        }
        if def.batch_days>0&&self.batches.iter().filter(|batch|batch.owner==id).count()>=MAX_BATCHES {return Err(Failure::InvalidParams);}
        Ok(Plan {work,craft:def.craft,minutes,fee,grade,taken,stacks,reach:reached,main,cask})
    }
    /// The grade a piece of work comes out at for a hand that reaches `reached`, with `main`
    /// the grade of its main making and `shift` its station's: one more than the main
    /// making at most, no better than the kitchen it is cooked at (a counter's for work at
    /// a counter), and for a drink, as the town's cellars make it.
    fn work_grade(&self,id:PlayerId,def:&RecipeDef,reached:u16,main:Option<u8>,shift:i8,at_counter:bool)->u8 {
        let content=&self.content;
        let reach=content.reach_grade(reached,def.difficulty,shift);
        let grade=main.map_or(reach,|main|reach.min(main.saturating_add(content.crafting.input_bonus))).clamp(1,5);
        let cap=if at_counter {content.counters.restaurant_kitchen_cap} else {self.kitchen_cap(id,def.station)};
        let grade=grade.min(cap).max(1);
        // A town's water, grain and fruit make a drink laid down there better or worse than the hand alone would.
        u8::try_from((i16::from(grade)+i16::from(content.cellar_character(self.players[id.index()].body.location,def))).clamp(1,5)).expect("clamped to a grade")
    }

    /// The grade a drink mixed to order by `recipe` would come out at in `keeper`'s hands
    /// across their counter now, or why it could not be mixed: as any making is checked, with
    /// what the named finds among its makings do to it and the grade a nerve has cost their
    /// next piece of work.
    pub(crate) fn mix_grade(&self,keeper:PlayerId,recipe:RecipeId)->Result<u8,Failure> {
        let plan=self.plan_work(keeper,recipe,None,None,None,true)?;
        let grade=self.countryside_grade(&plan.taken,plan.grade);
        Ok(if self.players[keeper.index()].nerve.course.next_grade_loss {grade.saturating_sub(1).max(1)} else {grade})
    }
    /// How many of `kind`, a drink mixed to order, `keeper` could mix one after another from
    /// what they hold, at the grade the first would come out at, up to `most`: its recipe, that
    /// grade and the count. Each takes its makings from what the ones before it left, and a
    /// mix that would come out at another grade ends the count. Nothing when not one can be mixed.
    pub(crate) fn mixable(&self,keeper:PlayerId,kind:ItemKindId,most:u16)->Option<(RecipeId,u8,u16)> {
        let def=self.content.mixed_to_order(kind)?;
        let grade=self.mix_grade(keeper,def.id).ok()?;
        let player=&self.players[keeper.index()];
        // A nerve's cost falls on the first piece of work only, so the next would come out at another grade.
        let most=if player.nerve.course.next_grade_loss {most.min(1)} else {most};
        let avoided=self.avoided_kinds(keeper);
        let mut pantry:Vec<Graded>=player.larder.pantry.iter().filter(|held|!avoided.contains(&held.kind)).cloned().collect();
        let mut carried=player.inventory.clone();
        let reached=self.craft_proficiency(keeper,def.craft).map_or(0,|held|self.craft_reach(keeper,def.craft,held));
        let mut count=0u16;
        while count<most {
            let Ok((taken,stacks,main))=ingredients_from(&self.content,&pantry,&|kind|carried.get(&kind).copied().unwrap_or(0),def) else {break;};
            let next=self.countryside_grade(&taken,self.work_grade(keeper,def,reached,main,0,true));
            if count>0&&next!=grade {break;}
            for gone in &taken {if let Some(held)=pantry.iter_mut().find(|held|(held.kind,held.grade)==(gone.kind,gone.grade)) {held.qty-=gone.qty;}}
            pantry.retain(|held|held.qty>0);
            for (kind,qty) in &stacks {if let Some(held)=carried.get_mut(kind) {*held=held.saturating_sub(*qty);}}
            count+=1;
        }
        (count>0).then_some((def.id,grade,count))
    }
    /// `keeper` mixes one drink to order by `recipe` across the counter they keep: what goes
    /// into it is spent, it is put in their hands to be served at once, and it is work of their
    /// craft like any other, so they practise and an apprentice at hand has their lesson. The
    /// counter is its station, so nothing is paid for it and there is no bout. A step of
    /// preparation cannot go wrong here: what has to be prepared never goes into a recipe that
    /// does not prepare it, and no drink mixed to order prepares anything.
    pub(crate) fn mix_to_order(&mut self,keeper:PlayerId,recipe:RecipeId)->Result<(),Failure> {
        let plan=self.plan_work(keeper,recipe,None,None,None,true)?;
        let def=self.content.recipes[recipe.index()].clone();
        let Work::Make {unknown}=plan.work else {return Err(Failure::InvalidParams);};
        let location=self.players[keeper.index()].body.location;
        let figures=Figures {reach:Some(plan.reach),main:plan.main,of:self.main_lot(keeper,&def,&plan.taken)};
        self.garden.making=Some(self.garden_use(recipe));
        let taken=plan.taken.iter().try_for_each(|held|self.take_graded(keeper,held.kind,held.grade,held.qty, Some(crate::ledger::Loss::Recipe)));
        self.garden.making=None;taken?;
        for &(kind,qty) in &plan.stacks {self.consume(keeper,kind,qty, Some(crate::ledger::Loss::Recipe))?;}
        let grade=self.countryside_grade(&plan.taken,plan.grade);
        self.put_made(keeper,&def,grade,unknown,None,location,figures,false,None)?;
        self.practise(keeper,plan.craft,&def,grade);
        self.apprentice_lesson(keeper,plan.craft,&def,self.training_tier(&def));
        self.tuning_recipe_used(keeper,recipe);
        Ok(())
    }
    /// Where the cask a recipe asks for would come from for this person where they stand:
    /// one they carry, or for what is laid down to stand, the cask of a cellar of their own
    /// or one a brewhouse lets for as many days as the batch stands. Nothing for a recipe
    /// that asks for no cask; refused where none is to be had.
    fn cask_for(&self,id:PlayerId,def:&RecipeDef)->Result<Option<Cask>,Failure> {
        if !def.needs_cask {return Ok(None);}
        if self.players[id.index()].making.parts[Part::Cask.index()]>0 {return Ok(Some(Cask::Carried));}
        if def.brings_cask() {return Err(Failure::MissingItems);}
        if self.station(id,def.station).is_some() {return Ok(Some(Cask::Cellar));}
        let location=self.players[id.index()].body.location;
        if self.content.public_station(location,def.station).is_some()&&self.content.town(location).is_some_and(|town|town.brewhouse) {
            return Ok(Some(Cask::Hired {fee:u32::from(self.content.brewing.cask_hire)*u32::from(def.batch_days)}));
        }
        Err(Failure::MissingItems)
    }
    /// How many of a counted thing one making gives this person: what the recipe makes,
    /// each serving counted, more or fewer by how much comes of their work.
    fn output_count(&self,id:PlayerId,def:&RecipeDef)->u16 {
        let written=i64::from(def.quantity)*i64::from(def.servings.unwrap_or(1));
        u16::try_from(mul_div(written,self.rate(id,Stat::Yield(def.craft)),1000).clamp(1,i64::from(u16::MAX))).expect("clamped to fit")
    }
    /// The col an order's customer has still to pay its maker and holds: what the hours
    /// at a station for the work may be advanced out of when the maker cannot find them.
    fn order_advance(&self,maker:PlayerId,cid:CommitmentId)->u32 {
        let Some(order)=self.standing.commitments.get(cid.index()).filter(|order|order.phase==CPhase::Open&&order.recipient==maker) else {return 0;};
        let owed:u32=order.obligations.iter().filter(|duty|duty.who==order.created_by&&duty.status==OStatus::Pending).filter_map(|duty|match &duty.duty {Duty::Give(bundle)=>Some(bundle),_=>None})
            .flat_map(|bundle|&bundle.goods).filter_map(|good|match good {Good::Col {amount}=>Some(*amount),_=>None}).sum();
        owed.min(self.players[order.created_by.index()].wallet)
    }
    /// Advances `amount` of what an order's customer has still to pay to its maker now,
    /// and takes it off what is owed when the work is handed back.
    fn advance_from_order(&mut self,maker:PlayerId,cid:CommitmentId,amount:u32) {
        assert!(self.order_advance(maker,cid)>=amount,"an advance is no more than is owed and held");
        let customer=self.standing.commitments.get(cid.index()).expect("commitment ID is valid").created_by;
        let mut left=amount;
        for duty in self.standing.commitments.get_mut(cid.index()).expect("commission remains mutable").obligations.iter_mut().filter(|duty|duty.who==customer&&duty.status==OStatus::Pending) {
            let Duty::Give(bundle)=&mut duty.duty else {continue;};
            for good in &mut bundle.goods {if let Good::Col {amount:owed}=good {let taken=left.min(*owed);*owed-=taken;left-=taken;}}
            bundle.goods.retain(|good|!matches!(good,Good::Col {amount:0}));
        }
        self.players[customer.index()].wallet-=amount;
        self.players[maker.index()].wallet=self.players[maker.index()].wallet.checked_add(amount).expect("wallet fits");self.note_group_earnings(maker,amount);
    }
    pub(crate) fn validate_commission(&self,id:PlayerId,cid:CommitmentId,recipe:RecipeId,item:Option<ItemId>)->Result<(),Failure> {
        let commitment=self.standing.commitments.get(cid.index()).ok_or(Failure::InvalidParams)?;
        if commitment.phase!=CPhase::Open||!commitment.obligations.iter().any(|duty|duty.who==id&&duty.status==OStatus::Pending&&duty.duty==(Duty::Make {recipe,item})) {return Err(Failure::InvalidParams);}
        Ok(())
    }

    /// Checks that `id` can begin this work now and says how many minutes it takes.
    /// An apprentice at hand takes time off it; the station is still paid for the work's hours.
    pub(crate) fn begin_make(&self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<u32,Failure> {
        self.plan_make(id,recipe,item,patient,commission).map(|plan|self.with_apprentice_labour(id,plan.craft,plan.minutes))
    }

    /// Does the work: pays for the station, spends what the recipe asks, and puts what
    /// comes of it where it is kept. Everything is checked again first, so a piece of
    /// work that can no longer be done changes nothing.
    pub(crate) fn finish_make(&mut self,id:PlayerId,recipe:RecipeId,item:Option<ItemId>,patient:Option<PlayerId>,commission:Option<CommitmentId>)->Result<(),Failure> {
        let plan=self.plan_make(id,recipe,item,patient,commission)?;
        let mut def=self.content.recipes[recipe.index()].clone();
        // Heat does not take a double's harm out of food or drink; a remedy made of one is the remedy.
        if self.content.made_to_swallow(recipe)&&let Some(cooked)=self.countryside_output(&plan.taken) {def.makes=Made::Item(cooked);}
        let location=self.players[id.index()].body.location;
        let bout=self.prepare_cooking_bout(id,recipe,commission.is_some());
        let grade=bout.as_ref().map_or(plan.grade,|bout|bout.grade.min(plan.grade));
        let grade=self.countryside_grade(&plan.taken,grade);
        if let Some(Output::Graded(kind))=self.content.output(&def) {
            let pantry=&self.players[id.index()].larder.pantry;
            let entries=pantry.iter().filter(|held|!plan.taken.iter().any(|gone|(gone.kind,gone.grade,gone.qty)==(held.kind,held.grade,held.qty))).count();
            let held=pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
            if def.batch_days==0&&((held==0&&entries>=MAX_PANTRY)||held.checked_add(self.output_count(id,&def)).is_none()) {return Err(Failure::InvalidParams);}
        }
        let short=plan.fee.saturating_sub(self.players[id.index()].wallet);
        if short>0&&let Some(cid)=commission {self.advance_from_order(id,cid,short);}
        self.pay_sink(id,plan.fee, crate::ledger::MoneySink::Station)?;self.ledger.service(crate::ledger::Service::Station,u64::from(plan.fee));
        if plan.fee>0&&self.tuning_trace.is_some()&&matches!(def.makes,Made::Item(kind) if self.content.items[kind.index()].kind==a2_content::ItemKind::Food) {
            self.tuning_event(crate::tuning_trace::TuningEvent::FoodFee {time:self.time,player:id,col:plan.fee,fee:crate::tuning_trace::FoodFee::Kitchen});
        }
        if let Work::TakeApart {item}=plan.work {return self.take_apart(id,&def,item,location);}
        self.pay_fuel(id,&def.fuel)?;
        for &(part,qty) in &def.parts {self.take_parts(id,part,u8::try_from(qty).map_err(|_|Failure::InvalidParams)?, Some(crate::ledger::Loss::Recipe))?;}
        // A carried cask goes into what stands in it and comes back with it; one that holds nothing that stands is spent.
        if plan.cask==Some(Cask::Carried) {let reserved=matches!(plan.work,Work::Make {..})&&def.batch_days>0;self.take_parts(id,Part::Cask,1,if reserved {None}else{Some(crate::ledger::Loss::Recipe)})?;}
        let figures=Figures {reach:Some(plan.reach),main:plan.main,of:self.main_lot(id,&def,&plan.taken)};
        self.garden.making=Some(self.garden_use(recipe));
        let taken=plan.taken.iter().try_for_each(|held|self.take_graded(id,held.kind,held.grade,held.qty, Some(crate::ledger::Loss::Recipe)));
        self.garden.making=None;taken?;
        for &(kind,qty) in &plan.stacks {self.consume(id,kind,qty, Some(crate::ledger::Loss::Recipe))?;}
        // A step of preparation gone wrong. What keeps and what is drunk shows it at the making: the
        // batch is spoiled and the cook sickened, the work done and spent. A pot to be eaten at once
        // looks as it should, and every serving of it is bad: whoever eats one is made ill.
        let mut bad=None;
        if matches!(plan.work,Work::Make {..})&&let Some((kind,condition))=self.preparation_slips(id,&def,&plan) {
            self.players[id.index()].larder.countryside.tally.slipped+=1;
            if !matches!(self.content.output(&def),Some(Output::Graded(made)) if self.content.cooked_dish(made)) {
                self.apply_condition(id,condition,1);
                self.tuning_harmed(id,kind,crate::tuning_trace::HarmCause::Slip,false);
                return Ok(());
            }
            bad=Some(condition);
        }
        let produced_grade=if self.players[id.index()].nerve.course.next_grade_loss {grade.saturating_sub(1).max(1)}else{grade};
        match plan.work {
            Work::Temper {item,plus,success}=>{
                self.temper(id,item,plus,success,commission,Some(id))?;
                self.apprentice_lesson(id,plan.craft,&def,self.training_tier(&def));
                return Ok(());
            }
            Work::Limb {patient,part}=>self.fit_limb(id,patient,part,&def,plan.grade,location,figures),
            Work::Make {unknown}=>self.put_made(id,&def,grade,unknown,commission,location,figures,plan.cask==Some(Cask::Carried),bad)?,
            Work::TakeApart {..}=>unreachable!("returned above"),
        }
        if let Some(mut bout)=bout {if let Some(Output::Graded(kind))=self.content.output(&def) {bout.product=Some(Graded {kind,grade:produced_grade,qty:self.output_count(id,&def)});}self.keep_work_record(bout);}
        self.practise(id,plan.craft,&def,grade);
        self.apprentice_lesson(id,plan.craft,&def,self.training_tier(&def));
        Ok(())
    }

    /// Whether a step that something being cooked has to be put through goes wrong: for each such
    /// ingredient in what a making took, the chance is the hazard's own, less as far as the maker's craft
    /// reaches, so a master never fails and a beginner fails as often as the thing itself would harm.
    /// Returns the ingredient and the condition it brings on. Nothing is asked of a recipe that is not
    /// for something eaten or drunk.
    fn preparation_slips(&mut self,id:PlayerId,def:&RecipeDef,plan:&Plan)->Option<(ItemKindId,ConditionId)> {
        if !self.content.made_to_swallow(def.id) {return None;}
        let content=std::sync::Arc::clone(&self.content);
        let mut needing:Vec<ItemKindId>=plan.taken.iter().map(|held|held.kind).chain(plan.stacks.iter().map(|(kind,_)|*kind)).filter(|kind|content.hazard(*kind).is_some_and(|hazard|hazard.prepare.is_some())).collect();
        needing.sort_unstable();needing.dedup();
        for kind in needing {
            let hazard=content.hazard(kind).expect("filtered to what has a hazard");
            let chance=mul_div(i64::from(content.hazard_chance(hazard)),i64::from(1000-plan.reach.min(1000)),1000);
            let mut rng=self.chance_stream(RngTag::Fare,u64::from(id.0)<<32|u64::from(kind.0)<<16|0xFFFF,u64::from(self.time.0)<<8|0xFF);
            if i64::from(rng.range(self,DrawKind::RawRisk,id,0,1000))<chance {return Some((kind,hazard.condition));}
        }
        None
    }
    /// How far work of a training tier can take anyone in its craft.
    pub(crate) fn craft_ceiling(&self,tier:ItemRarity)->u16 {
        let ceiling=self.content.curves[self.content.runtime.curve(CurveName::CraftTrainingCeilingByTier).expect("craft training curve exists").index()].curve.eval(tier as i32);
        u16::try_from(ceiling).ok().filter(|ceiling|*ceiling<=1000).expect("craft ceiling is a proficiency")
    }
    /// The item's rarity bounds its recipe's training tier. Parts use the authored
    /// work tier; tempering also checks the existing piece before learning.
    pub(crate) fn training_tier(&self,def:&RecipeDef)->ItemRarity {match self.content.output(def).expect("a making has a validated output") {Output::Unique(kind)|Output::Graded(kind)=>def.tier.min(self.content.items[kind.index()].rarity),Output::Part(_)|Output::Tempering {..}=>def.tier}}
    /// Cheap work teaches beginners but cannot replace advanced practice. Only new
    /// learning is bounded: a skilled maker never loses proficiency by doing simple
    /// work. Shared fractional rounding still lets a beginner learn from a small gain.
    pub(crate) fn grow_craft(&mut self,id:PlayerId,craft:SkillId,tier:ItemRarity,gain:u16,source:SkillLearningSource,practice_minutes:Option<u32>) {
        let Some(proficiency)=self.craft_proficiency(id,craft) else {return;};
        let shaped=|name|self.content.curves[self.content.runtime.curve(name).expect("craft training curve exists").index()].curve.eval(tier as i32);
        let ceiling=shaped(CurveName::CraftTrainingCeilingByTier);assert!((0..=1000).contains(&ceiling),"craft ceiling is a proficiency");
        if i32::from(proficiency)>=ceiling {return;}
        let rate=shaped(CurveName::CraftPracticeByTier);assert!(rate>=0,"craft practice multiplier is nonnegative");
        let gain=mul_div(i64::from(gain),i64::from(rate),1000).clamp(0,1000);self.grow_skill_capped(id,craft,u16::try_from(gain).expect("bounded craft gain"),source,practice_minutes,u16::try_from(ceiling).expect("bounded ceiling"));
    }
    /// Completed work teaches by its hours and training tier; the piece is counted
    /// in the maker's tally at its grade even when it teaches nothing new.
    fn practise(&mut self,id:PlayerId,craft:SkillId,def:&RecipeDef,grade:u8) {
        let gain=mul_div(i64::from(self.content.crafting.practice_gain),i64::from(def.minutes),60).clamp(0,1000);
        self.grow_craft(id,craft,self.training_tier(def),u16::try_from(gain).expect("bounded craft gain"),SkillLearningSource::Crafting,self.tuning_craft_minutes(id));
        if let Some(at)=CRAFTS.iter().position(|name|self.content.runtime.skill(*name)==Some(craft)) {
            // Work better than a shop's plain, and better than anyone's of the craft so far, is
            // told: everyone's tally of the craft says what the best so far was.
            let best=self.players.iter().filter_map(|player|player.making.works.made[at].iter().rposition(|count|*count>0)).max().map_or(0,|best|best+1);
            if grade>PLAIN&&usize::from(grade)>best {
                self.record(Receipt::FinestYet {maker:id,recipe_and_grade:crate::life::making::finest_value(def.id,grade)},self.players[id.index()].body.location);
            }
            let made=&mut self.players[id.index()].making.works.made[at][usize::from(grade.clamp(1,5))-1];
            *made=made.saturating_add(1);
        }
    }

    /// Puts what an ordinary making made where it is kept, tells what of it is worth
    /// telling, and hands on what was made to order.
    #[allow(clippy::too_many_arguments)]
    /// `bad` is the condition every serving of a pot brings on whoever eats it, when its step of
    /// preparation went wrong.
    fn put_made(&mut self,id:PlayerId,def:&RecipeDef,grade:u8,unknown:bool,commission:Option<CommitmentId>,location:LocationId,figures:Figures,own_cask:bool,bad:Option<ConditionId>)->Result<(),Failure> {
        let grade=if std::mem::take(&mut self.players[id.index()].nerve.course.next_grade_loss) {grade.saturating_sub(1).max(1)} else {grade};
        let output=self.content.output(def).expect("planned work makes something");
        let count=self.output_count(id,def);
        let customer=commission.map(|cid|self.standing.commitments.get(cid.index()).expect("commitment ID is valid").created_by).filter(|customer|*customer!=id);
        let mut actors=vec![id];actors.extend(customer);
        if unknown {self.learn_recipe(id,def.id);self.record(Receipt::RecipeWorkedOut {maker:id,recipe:def.id},location);}
        let (mut first,mut delivered)=(None,None);
        if def.batch_days>0 {
            let ready=SimTime(self.time.0.checked_add(u32::from(def.batch_days)*1440).expect("time fits"));
            let drink=matches!(output,Output::Graded(kind) if self.content.drinks.iter().any(|drink|drink.item==kind));
            // The first drink someone lays down at a place is where their brewery is.
            if drink&&self.players[id.index()].making.brewery!=Some(location) {
                self.players[id.index()].making.brewery=Some(location);
                self.record(Receipt::BreweryOpened {brewer:id,recipe:def.id},location);
            }
            self.record(Receipt::BatchLaid {maker:id,recipe:def.id},location);
            // What ages is a vintage, named for the day it was laid down.
            let vintage=def.ages.then(||self.record(Receipt::VintageLaid {maker:id,recipe:def.id,weather:i32::try_from(self.weather.index()).expect("a weather fits")},location));
            self.batches.push(Batch {owner:id,recipe:def.id,at:location,grade,ready,reach:figures.reach.unwrap_or(0),cask:own_cask,vintage});
        } else {
            match output {
                Output::Unique(kind)=>for _ in 0..def.quantity {
                    let made=self.create_item(kind,id, crate::ledger::Source::Made);
                    self.items[made.index()].grade=grade;self.items[made.index()].maker=Some(id);
                    self.note_made(id,customer,location,Some(made),commission,def.id,figures);
                    first.get_or_insert(made);
                },
                Output::Graded(kind)=>{
                    self.add_graded(id,kind,grade,count, Some(crate::ledger::Source::Made))?;if self.content.cooked_dish(kind) {self.tag_meal(id);self.cooked_handed_down(id,def.id);}
                    if let Some(condition)=bad {self.mark_bad(id,kind,grade,count,condition);}
                    self.made_count(id,customer,location,commission,def.id,Graded {kind,grade,qty:count},figures);delivered=Some(Good::Graded {kind,grade,qty:count});
                }
                Output::Part(part)=>{let qty=u8::try_from(count).map_err(|_|Failure::InvalidParams)?;self.add_parts(id,part,qty, Some(crate::ledger::Source::Made))?;delivered=Some(Good::Parts {part,qty});}
                Output::Tempering {..}=>unreachable!("tempering is its own work"),
            }
            if let Output::Graded(kind)=output {self.count_remedies_made(id,kind,count);}
        }
        if let Err(at)=self.first_made.binary_search(&def.id) {
            self.first_made.insert(at,def.id);
            self.record(Receipt::RecipeFirst {maker:id,piece:(first),recipe:def.id},location);
        }
        if let Some(made)=first {
            if def.tier>=ItemRarity::Rare {self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors.clone()).into_iter();let receipt=Receipt::MadeRare {maker:receipt_actors.next().expect("receipt requires maker"),customer:receipt_actors.next(),piece:made,order:(commission),grade:i32::from(grade)};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);}
            if grade==5&&self.content.items[self.items[made.index()].kind.index()].rarity>=ItemRarity::Rare {self.record(Receipt::Masterwork {maker:id,piece:made,recipe:def.id},location);}
        }
        if let Some(cid)=commission {
            // What was made is now what the maker owes: the thing itself, or the count of it.
            let due=match (first,delivered) {(Some(made),_)=>Duty::ReturnItem(made),(None,Some(good))=>Duty::Give(Bundle {goods:vec![good]}),(None,None)=>unreachable!("nothing that stands is made to order")};
            self.work_done(id,cid,def.id,None,Some(due));
            self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::MadeToOrder {maker:receipt_actors.next().expect("receipt requires maker"),customer:receipt_actors.next(),piece:(first),order:cid,recipe:def.id};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);
        }
        Ok(())
    }

    /// The work an order asked of its maker is done: that duty is met, and the duty to
    /// hand over what was made becomes the handing over of this thing.
    fn work_done(&mut self,id:PlayerId,cid:CommitmentId,recipe:RecipeId,item:Option<ItemId>,due:Option<Duty>) {
        let obligations=&mut self.standing.commitments.get_mut(cid.index()).expect("commission remains mutable").obligations;
        if let Some(due)=due && let Some(owed)=obligations.iter_mut().find(|duty|duty.who==id&&duty.status==OStatus::Pending&&duty.duty==Duty::Deliver) {owed.duty=due;}
        let met:Vec<_>=obligations.iter().enumerate().filter(|(_,duty)|duty.who==id&&duty.status==OStatus::Pending&&duty.duty==(Duty::Make {recipe,item})).map(|(index,_)|index).collect();
        for index in met {self.terminal_obligation(cid,index,OStatus::Met);}
        self.settle_commitments(id);
    }

    /// One attempt to temper a weapon to `plus`, by `smith` or by a shop when there is
    /// none. It is the one work that can fail: what went in is spent either way.
    // Widen authored products before bounding the gain so large valid multipliers
    // remain safe when the item's training policy is applied.
    fn temper(&mut self,id:PlayerId,item:ItemId,plus:u8,success:Permille,commission:Option<CommitmentId>,smith:Option<PlayerId>)->Result<(),Failure> {
        let tuning=&self.content.tuning;
        let multiplier=match smith {None=>i64::from(tuning.npc_success_multiplier),Some(smith)=>i64::from(tuning.player_upgrade_success_base)+mul_div(i64::from(self.skill(smith,SkillName::Smithing)),1,i64::from(tuning.player_upgrade_skill_divisor))};
        let chance=Permille::new(i32::try_from(mul_div(i64::from(success.get()),multiplier,1000)).expect("chance fits"));
        let won=self.chance(DrawKind::Upgrade,id,u64::from(item.0),u64::from(self.next_episode),Odds::roll(chance)).happened();
        let piece=&mut self.items[item.index()];
        if won {piece.plus=plus;if let Some(smith)=smith && piece.maker.is_none() {piece.maker=Some(smith);}}
        if piece.upgrades.len()>=16 {piece.upgrades.remove(0);}
        piece.upgrades.push((self.time,id,plus,won));
        if let Some(smith)=smith {
            let gain=u64::from(tuning.smithing_skill_gain)*u64::from(plus)*u64::from(if won {tuning.smithing_success_gain_multiplier}else{1});
            let recipe=self.content.tempering(plus).expect("tempering work has a recipe");let (craft,tier)=(recipe.craft,recipe.tier.min(self.content.items[self.items[item.index()].kind.index()].rarity));
            self.grow_craft(smith,craft,tier,u16::try_from(gain.min(1000)).expect("bounded proficiency gain"),SkillLearningSource::Tempering,self.tuning_craft_minutes(smith));
        }
        let mut actors=vec![id];
        if let Some(cid)=commission {let customer=self.standing.commitments.get(cid.index()).expect("commitment ID is valid").created_by;if customer!=id {actors.push(customer);}}
        let mut actors=actors.into_iter();let maker=actors.next().expect("upgrade has its maker");let customer=actors.next();assert!(actors.next().is_none(),"upgrade names only its maker and customer");
        let changed=if won {i32::from(plus)}else{-i32::from(plus)};
        let receipt=if smith.is_some() {Receipt::Upgrade {smith:maker,customer,piece:item,commission,plus:changed}}else{assert!(commission.is_none()&&customer.is_none(),"a shop upgrade has no commission or second customer");Receipt::NpcUpgrade {customer:maker,piece:item,plus:changed}};
        self.record(receipt,self.players[id.index()].body.location);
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
        if !self.holds_fuel(id,&def.fuel)||!self.holds_bill(id,&def.keys)||def.parts.iter().any(|&(part,qty)|u16::from(player.making.parts[part.index()])<qty) {return Err(Failure::MissingItems);}
        let fee=u32::from(self.content.tuning.npc_upgrade_fee);self.pay_sink(id,fee, crate::ledger::MoneySink::Tempering)?;self.ledger.service(crate::ledger::Service::Tempering,u64::from(fee));
        self.pay_fuel(id,&def.fuel)?;
        for &(part,qty) in &def.parts {self.take_parts(id,part,u8::try_from(qty).map_err(|_|Failure::InvalidParams)?, Some(crate::ledger::Loss::Recipe))?;}
        self.pay_bill(id,&def.keys, crate::ledger::Loss::Recipe)?;
        self.temper(id,item,plus,success,None,None)
    }

    /// Fits the limb just made where the patient lost the part, and takes the fee, or as
    /// much of it as the patient has: a smith does not leave someone one-handed over what
    /// they cannot pay. The thing made is the patient's, and remembers its maker.
    #[allow(clippy::too_many_arguments)]
    fn fit_limb(&mut self,smith:PlayerId,patient:PlayerId,part:u8,def:&RecipeDef,grade:u8,location:LocationId,figures:Figures) {
        let Made::Item(kind)=def.makes else {unreachable!("a limb is a thing")};
        if smith!=patient {
            let fee=u32::from(self.content.tuning.prosthetic_fee).min(self.players[patient.index()].wallet);
            self.ledger.service(crate::ledger::Service::Prosthetics,u64::from(fee));self.players[patient.index()].wallet-=fee;self.players[smith.index()].wallet=self.players[smith.index()].wallet.checked_add(fee).expect("wallet fits");self.note_group_earnings(smith,fee);
        }
        let item=self.create_item(kind,patient, crate::ledger::Source::Made);
        self.items[item.index()].maker=Some(smith);self.items[item.index()].grade=grade;
        self.note_made(smith,Some(patient),location,Some(item),None,def.id,figures);
        let worn=self.players[patient.index()].fighting.injuries.iter_mut().find(|injury|injury.part==part&&injury.bare_loss()).expect("the plan found the loss");
        worn.prosthetic=Some(item);
        let actors=if smith==patient {vec![smith]}else{vec![smith,patient]};
        let event=self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(actors).into_iter();let receipt=Receipt::ProstheticMade {maker:receipt_actors.next().expect("receipt requires maker"),patient:receipt_actors.next(),prosthetic:item,part:i32::from(part)};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location);
        if smith!=patient {self.relation_effect(patient,smith,RelRuleName::MadeMyLimb,event,None);}
    }

    /// Destroys a made thing for a chance to learn how it was made: better the further
    /// the hand is over the recipe's difficulty, and never less than the floor.
    fn take_apart(&mut self,id:PlayerId,def:&RecipeDef,item:ItemId,location:LocationId)->Result<(),Failure> {
        let rules=self.content.crafting.clone();
        let proficiency=self.craft_proficiency(id,def.craft).ok_or(Failure::MissingSkill)?;
        let chance=(i32::from(rules.take_apart_base)+i32::from(proficiency)-i32::from(def.difficulty)).clamp(i32::from(rules.take_apart_floor).min(1000),1000);
        let learned=self.chance(DrawKind::Making,id,u64::from(item.0),u64::from(self.next_episode),Odds::roll(Permille::new(chance))).happened();
        self.destroy_item(item,crate::ledger::Loss::Destroyed);
        if learned {self.learn_recipe(id,def.id);}
        self.record(Receipt::TakenApart {maker:id,piece:item,learned:i32::from(learned)},location);
        let gain=mul_div(i64::from(rules.practice_gain),i64::from(def.minutes),60).clamp(0,1000);
        self.grow_craft(id,def.craft,self.training_tier(def),u16::try_from(gain).expect("bounded craft gain"),SkillLearningSource::Crafting,self.tuning_craft_minutes(id));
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
        let fault=self.batch_fault(&held);
        if matches!(fault,Some(crate::life::making::Fault::BadCask|crate::life::making::Fault::Spoiled)) {
            return self.lose_batch(id,index,&held,fault.expect("matched a fault"));
        }
        let stuck=fault.is_some();
        let grade=if stuck {1} else {self.batch_grade(&held)};
        // A cask is drawn off by the cup, and a stuck ferment gives half of it.
        let count=self.output_count(id,&def);
        let count=if def.needs_cask {count.saturating_mul(u16::from(self.content.brewing.cask_cups))} else {count};
        let count=if stuck {count.div_ceil(2)} else {count};
        let player=&self.players[id.index()];
        match self.content.output(&def).ok_or(Failure::InvalidParams)? {
            Output::Graded(kind)=>{
                let pantry=&player.larder.pantry;
                let held_now=pantry.iter().find(|stack|(stack.kind,stack.grade)==(kind,grade)).map_or(0,|stack|stack.qty);
                if (held_now==0&&pantry.len()>=MAX_PANTRY)||held_now.checked_add(count).is_none() {return Err(Failure::NoRoom);}
                self.add_graded(id,kind,grade,count, Some(crate::ledger::Source::Made))?;
                match held.vintage {
                    Some(origin)=>self.follow_vintage(id,kind,grade,count,origin),
                    None=>self.made_count(id,None,held.at,None,def.id,Graded {kind,grade,qty:count},Figures::default()),
                }
            },
            Output::Part(part)=>self.add_parts(id,part,u8::try_from(count).map_err(|_|Failure::InvalidParams)?, Some(crate::ledger::Source::Made))?,
            Output::Unique(kind)=>{
                if player.unique_items.len()+usize::from(def.quantity)>16 {return Err(Failure::InvalidParams);}
                for _ in 0..def.quantity {let made=self.create_item(kind,id, crate::ledger::Source::Made);self.items[made.index()].grade=grade;self.items[made.index()].maker=Some(id);self.note_made(id,None,held.at,Some(made),None,def.id,Figures::default());}
            }
            Output::Tempering {..}=>return Err(Failure::InvalidParams),
        }
        if let Output::Graded(kind)=self.content.output(&def).expect("checked above") {self.count_remedies_made(id,kind,count);}
        self.batches.remove(index);
        self.return_cask(id,&held);
        if stuck {self.record(Receipt::BatchSpoiled {maker:id,recipe:def.id,fault:crate::life::making::Fault::Stuck.value()},held.at);}
        self.record(Receipt::BatchOpened {maker:id,grade:i32::from(grade)},held.at);
        Ok(())
    }
    /// The cask a batch stood in comes back to whoever owned it; one too many to carry is
    /// left behind. A cellar's own cask stays in the cellar.
    fn return_cask(&mut self,id:PlayerId,held:&Batch) {
        if !held.cask {return;}
        let casks=&mut self.players[id.index()].making.parts[Part::Cask.index()];
        if *casks==u8::MAX {self.ledger.part_loss(Part::Cask,crate::ledger::Loss::Discarded,1);}
        *casks=casks.saturating_add(1);
    }
    /// A batch found gone wrong past saving is poured away: nothing of it is had, the work
    /// and what went into it are spent, and a bad cask is thrown out with it.
    fn lose_batch(&mut self,id:PlayerId,index:usize,held:&Batch,fault:crate::life::making::Fault)->Result<(),Failure> {
        self.batches.remove(index);
        if fault==crate::life::making::Fault::BadCask {
            if held.cask {self.ledger.part_loss(Part::Cask,crate::ledger::Loss::Destroyed,1);}
        } else {self.return_cask(id,held);}
        self.record(Receipt::BatchSpoiled {maker:id,recipe:held.recipe,fault:fault.value()},held.at);
        Ok(())
    }

    /// What someone who has died left standing goes to the heir they named, as far as the
    /// heir may have more standing, and is otherwise nobody's: it spoils where it stands.
    pub(crate) fn batches_after_death(&mut self,dead:PlayerId) {
        let heir=self.players[dead.index()].home.heir.filter(|heir|self.players[heir.index()].is_alive());
        let mut held=heir.map_or(0,|heir|self.batches.iter().filter(|batch|batch.owner==heir).count());
        let mut inherited=Vec::new();
        let ledger=&mut self.ledger;
        self.batches.retain_mut(|batch|{
            if batch.owner!=dead {return true;}
            match heir {Some(heir) if held<MAX_BATCHES=>{batch.owner=heir;held+=1;inherited.push((heir,batch.recipe,batch.at));true},_=>{if batch.cask {ledger.part_loss(Part::Cask,crate::ledger::Loss::Lost,1);}false}}
        });
        for (heir,recipe,at) in inherited {self.record(Receipt::BatchInherited {heir,deceased:dead,recipe},at);}
    }
    /// How good a made piece is in a fight against a plain one of its kind, permille.
    pub(crate) fn grade_quality(&self,grade:u8)->i64 {
        if grade==0 {return 1000;}
        (1000+(i64::from(grade)-i64::from(PLAIN))*i64::from(self.content.crafting.quality_per_grade)).max(1)
    }
    pub(crate) fn validate_crafting(&self)->Result<(),String> {
        if self.first_made.windows(2).any(|pair|pair[0]>=pair[1])||self.first_made.iter().any(|recipe|recipe.index()>=self.content.recipes.len()) {return Err("recipes first made violated".into());}
        for player in &self.players {if self.batches.iter().filter(|batch|batch.owner==player.id).count()>if player.is_alive() {MAX_BATCHES}else{0} {return Err("batches of one person violated".into());}}
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use a2_content::{Content, IngredientNeed, DrinkDef, DrinkKind, FloorLifeDef, FoodGroup, IngredientDef, ItemKindDef, MaterialDef, Origin, SkillDef};
    use a2_protocol::{Act, Action, NpcService, Proposal, Turn, Window};

    pub(crate) const TOWN:LocationId=LocationId(0);
    pub(crate) const FIELD:LocationId=LocationId(1);
    pub(crate) const SMITHING:SkillId=SkillId(1);
    pub(crate) const COOKING:SkillId=SkillId(3);
    pub(crate) const MIXING:SkillId=SkillId(4);
    pub(crate) const ME:PlayerId=PlayerId(0);
    pub(crate) const OTHER:PlayerId=PlayerId(1);
    pub(crate) const POTION:ItemKindId=ItemKindId(1);
    pub(crate) const SPEAR:ItemKindId=ItemKindId(2);
    pub(crate) const RAPIER:ItemKindId=ItemKindId(3);
    pub(crate) const AMBER:ItemKindId=ItemKindId(4);
    pub(crate) const ORE:ItemKindId=ItemKindId(5);
    pub(crate) const TROUT:ItemKindId=ItemKindId(6);
    pub(crate) const GREENS:ItemKindId=ItemKindId(7);
    pub(crate) const STEW:ItemKindId=ItemKindId(8);
    pub(crate) const ALE:ItemKindId=ItemKindId(9);

    /// One recipe of each kind of thing that is made: a spear and a rare rapier, hafts, a
    /// stew and a skewer for the fire, an ale that stands and ages, a draught, and two
    /// temperings, the second of them rare work. Every station is free in the town.
    pub(crate) fn pack()->Content {
        let mut c=crate::tests::fixture();
        crate::tests::workshop(&mut c,TOWN);
        c.vendors[0].smith=true;
        c.skills.push(SkillDef {id:COOKING,name:"cooking".into()});c.skills.push(SkillDef {id:MIXING,name:"mixing".into()});
        for (name,kind,rarity,max_plus,buy_price) in [("Spear",ItemKind::Weapon,ItemRarity::Common,2,120),("Rapier",ItemKind::Weapon,ItemRarity::Rare,6,0),("Amber",ItemKind::Key,ItemRarity::Rare,0,0),("Ore",ItemKind::Material,ItemRarity::Common,0,20),
            ("Trout",ItemKind::Ingredient,ItemRarity::Common,0,8),("Greens",ItemKind::Ingredient,ItemRarity::Common,0,4),("Stew",ItemKind::Food,ItemRarity::Common,0,0),("Ale",ItemKind::Drink,ItemRarity::Common,0,0)] {
            let id=ItemKindId(u16::try_from(c.items.len()).unwrap());
            c.items.push(ItemKindDef {id,name:name.into(),kind,rarity,attack:if kind==ItemKind::Weapon {24}else{0},defense:0,per_plus:4,max_plus,durability:if kind==ItemKind::Weapon {100}else{0},heal:0,buy_price,sell_price:buy_price/4,weapon_type:None, armor_slot:if kind==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}});
        }
        c.materials.push(MaterialDef {item:ORE,stock:Stock::Metal,worth:4});
        for (item,group) in [(TROUT,FoodGroup::Fish),(GREENS,FoodGroup::Greens)] {c.ingredients.push(IngredientDef {item,group:Some(group),from:Origin::Shop(None)});}
        c.drinks.push(DrinkDef {item:ALE,kind:DrinkKind::Ale,strength:200,heals:None});
        c.drinks.push(DrinkDef {item:POTION,kind:DrinkKind::Draught,strength:0,heals:Some(150)});
        c.floor_lives.push(FloorLifeDef {floor:1,weather:Vec::new(),weather_note:String::new(),scarce:None,tempering_keys:vec![AMBER]});
        // Everything but tempering is in a book, so that it has to be learned.
        c.items.push(ItemKindDef {id:ItemKindId(10),name:"Primer".into(),kind:ItemKind::Book,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None, armor_slot:None});
        c.books.push(a2_content::BookDef {item:ItemKindId(10),craft:None,teaches:(0..7).map(RecipeId).collect(),facts:Vec::new(),min_proficiency:0,from:Origin::Shop(None),copies:None,price:None});
        // An order kept is remembered between the two it was between.
        for name in ["commitment-kept","commitment-broken"] {
            c.rel_rules.push(a2_content::RelRuleDef {id:RelRuleId(u16::try_from(c.rel_rules.len()).unwrap()),name:name.into(),trust:40,affinity:0,respect:0,familiarity:10,memory:true});
            c.memory_kinds.push(a2_content::MemoryKindDef {id:MemoryKindId(u16::try_from(c.memory_kinds.len()).unwrap()),name:name.into()});
        }
        #[allow(clippy::too_many_arguments)]
        fn recipe<'a>(c:&'a mut Content,name:&str,craft:SkillId,station:Station,tier:ItemRarity,makes:Made,quantity:u16,difficulty:u16,minutes:u16)->&'a mut RecipeDef {
            let id=RecipeId(u16::try_from(c.recipes.len()).unwrap());
            c.recipes.push(RecipeDef {id,name:name.into(),craft,station,tier,makes,quantity,difficulty,minutes,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});
            c.recipes.last_mut().unwrap()
        }
        let spear=recipe(&mut c,"spear",SMITHING,Station::Forge,ItemRarity::Common,Made::Item(SPEAR),1,100,90);spear.fuel=vec![(Stock::Metal,6)];spear.parts=vec![(Part::Haft,1)];
        let rapier=recipe(&mut c,"rapier",SMITHING,Station::Forge,ItemRarity::Rare,Made::Item(RAPIER),1,300,120);rapier.fuel=vec![(Stock::Metal,8)];rapier.keys=vec![(AMBER,1)];
        recipe(&mut c,"hafts",SMITHING,Station::Bench,ItemRarity::Common,Made::Part(Part::Haft),2,0,30).fuel=vec![(Stock::Wood,4)];
        let stew=recipe(&mut c,"stew",COOKING,Station::Kitchen,ItemRarity::Common,Made::Item(STEW),1,150,60);stew.ingredients=vec![(IngredientNeed::Item(TROUT),2),(IngredientNeed::AnyOf(FoodGroup::Greens),1)];stew.servings=Some(4);
        recipe(&mut c,"skewer",COOKING,Station::Campfire,ItemRarity::Common,Made::Item(STEW),1,0,30).ingredients=vec![(IngredientNeed::Item(TROUT),1)];
        let ale=recipe(&mut c,"ale",MIXING,Station::Still,ItemRarity::Common,Made::Item(ALE),4,0,60);ale.ingredients=vec![(IngredientNeed::AnyOf(FoodGroup::Greens),2)];ale.batch_days=2;ale.ages=true;ale.needs_cask=true;
        recipe(&mut c,"draught",MIXING,Station::Still,ItemRarity::Common,Made::Item(POTION),2,0,30).ingredients=vec![(IngredientNeed::AnyOf(FoodGroup::Greens),1)];
        // A cask of the ale gives one measure for each the recipe makes, and nothing goes wrong in it.
        c.brewing=a2_content::BrewingDef {cask_cups:1,cask_hire:0,bad_cask:0,spoil:0,stuck:0,keeps_days:0};
        recipe(&mut c,"temper-1",SMITHING,Station::Forge,ItemRarity::Common,Made::Tempering {plus:1,success:Permille::ONE},1,0,60).fuel=vec![(Stock::Metal,4)];
        recipe(&mut c,"temper-2",SMITHING,Station::Forge,ItemRarity::Rare,Made::Tempering {plus:2,success:Permille::ONE},1,0,60).fuel=vec![(Stock::Metal,4)];
        c
    }
    /// A world of two in the town in which nobody decides anything, and the first of them
    /// follows `craft` at `proficiency` and knows every recipe.
    pub(crate) fn world(craft:SkillId,proficiency:i32)->World {
        let mut world=World::new(&pack(),&a2_battle::BattlePack::default(),7);
        world.queue.clear();
        follow(&mut world,ME,craft,proficiency);
        for recipe in 0..world.content.recipes.len() {world.learn_recipe(ME,RecipeId(u16::try_from(recipe).unwrap()));}
        world
    }
    pub(crate) fn follow(world:&mut World,id:PlayerId,craft:SkillId,proficiency:i32) {
        let player=&mut world.players[id.index()];
        player.slots[1]=Some(craft);player.proficiency.insert(craft,Permille::new(proficiency));
    }
    pub(crate) fn recipe(world:&World,name:&str)->RecipeId {world.content.recipes.iter().find(|recipe|recipe.name==name).unwrap().id}
    pub(crate) fn make(recipe:RecipeId)->Action {Action::Make {recipe,item:None,patient:None,commission:None}}
    /// Begins a piece of work and sees it through, or says why it could not be begun.
    pub(crate) fn work(world:&mut World,id:PlayerId,action:Action)->Result<(),Failure> {
        let report=world.apply(id,Turn {acts:Vec::new(),action});
        if let Some(failure)=report.action_failure {return Err(failure);}
        let ends=world.players[id.index()].activity.as_ref().expect("the work began").ends;
        // Moving the clock by hand skips the daily roll that samples fame, so the fixture catches up.
        world.time=ends;world.sync_fame_fixture();world.complete_episode(id);world.queue.retain(|&(time,_),_|time>ends);
        world.validate_invariants().unwrap();
        Ok(())
    }
    pub(crate) fn events<'a>(world:&'a World,name:&str)->Vec<&'a ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).collect()}
    fn pantry(world:&World,id:PlayerId)->Vec<(ItemKindId,u8,u16)> {world.players[id.index()].larder.pantry.iter().map(|held|(held.kind,held.grade,held.qty)).collect()}
    fn made_pieces(world:&World,kind:ItemKindId)->Vec<&ItemInstance> {world.items.iter().filter(|item|item.kind==kind&&item.grade>0).collect()}

    #[test]
    fn the_finest_work_of_a_craft_yet_is_told_and_told_again_only_when_it_is_bettered() {
        use crate::life::making::finest_of_value;
        let mut world=world(SMITHING,250);
        let spear=recipe(&world,"spear");
        let stocked=|world:&mut World,id:PlayerId|{world.add_stock(id,Stock::Metal,6, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(id,Part::Haft,1, Some(crate::ledger::Source::Birth)).unwrap();};
        let told=|world:&World|events(world,"finest-yet").iter().map(|event|(event.actors.clone(),finest_of_value(event.value))).collect::<Vec<_>>();
        // Plain work is what a shop sells, and being the first of its craft does not make it news.
        stocked(&mut world,ME);work(&mut world,ME,make(spear)).unwrap();
        assert!(told(&world).is_empty());
        world.players[ME.index()].proficiency.insert(SMITHING,Permille::new(450));
        stocked(&mut world,ME);work(&mut world,ME,make(spear)).unwrap();
        let fine=made_pieces(&world,SPEAR).iter().map(|item|item.grade).max().unwrap();
        assert!(fine>a2_content::making::PLAIN);
        assert_eq!(told(&world),[(vec![ME],(spear,fine))]);
        // As good again is nobody's news, whoever makes it.
        stocked(&mut world,ME);work(&mut world,ME,make(spear)).unwrap();
        follow(&mut world,OTHER,SMITHING,450);world.learn_recipe(OTHER,spear);
        stocked(&mut world,OTHER);work(&mut world,OTHER,make(spear)).unwrap();
        assert_eq!(told(&world).len(),1);
        // Better than anyone has done is.
        world.players[OTHER.index()].proficiency.insert(SMITHING,Permille::new(800));
        stocked(&mut world,OTHER);work(&mut world,OTHER,make(spear)).unwrap();
        let finer=made_pieces(&world,SPEAR).iter().map(|item|item.grade).max().unwrap();
        assert!(finer>fine);
        assert_eq!(told(&world),[(vec![ME],(spear,fine)),(vec![OTHER],(spear,finer))]);
        // The telling names what was made and how good it was.
        let last=events(&world,"finest-yet")[1];
        let words=world.making_words(last,"{finest}, {finest-grade}".into());
        assert_eq!(words,format!("{}, {}",crate::life::making::recipe_words(&world.content,spear),world.content.grade_word(a2_content::runtime::ScaleName::GearGrade,i32::from(finer))));
    }
    #[test]
    fn gear_is_made_at_the_makers_grade_from_what_the_recipe_asks_and_the_station_is_paid_by_the_hour() {
        let mut world=world(SMITHING,250);
        std::sync::Arc::make_mut(&mut world.content).crafting.stations.iter_mut().find(|rule|rule.station==Station::Forge).unwrap().fee=Some(10);
        let spear=recipe(&world,"spear");
        world.add_stock(ME,Stock::Metal,8, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Haft,1, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.observe(ME).here.life.stations.iter().find(|quote|quote.station==Station::Forge).map(|quote|quote.fee),Some(10));
        let (wallet,proficiency)=(world.players[ME.index()].wallet,world.players[ME.index()].proficiency[&SMITHING]);
        let started=world.time;
        work(&mut world,ME,make(spear)).unwrap();
        assert_eq!(world.time.0-started.0,90,"the recipe's time");
        let made=made_pieces(&world,SPEAR);
        assert_eq!(made.iter().map(|item|(item.grade,item.maker,item.owner.clone())).collect::<Vec<_>>(),[(2,Some(ME),ItemOwner::Player(ME))],"one grade for every 150 over the difficulty");
        let me=&world.players[ME.index()];
        // Six of the eight units of metal are burned, and the haft is in the spear.
        assert_eq!((me.making.stocks[Stock::Metal.index()],me.making.parts[Part::Haft.index()]),(2,0));
        assert_eq!(wallet-me.wallet,20,"two hours begun at ten col an hour");
        assert!(me.proficiency[&SMITHING]>proficiency,"making teaches the craft");
        assert_eq!(me.making.works.made[0],[0,1,0,0,0]);
        assert_eq!(events(&world,"recipe-first").iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![ME],i32::from(spear.0))]);
        // A second is no longer the first, and a common piece at a plain grade is told nowhere.
        world.add_stock(ME,Stock::Metal,6, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Haft,1, Some(crate::ledger::Source::Birth)).unwrap();
        work(&mut world,ME,make(spear)).unwrap();
        assert_eq!((made_pieces(&world,SPEAR).len(),events(&world,"recipe-first").len(),events(&world,"made-rare").len(),events(&world,"masterwork").len()),(2,1,0,0));
    }

    #[test]
    fn work_that_cannot_be_done_is_refused_and_changes_nothing() {
        let mut world=world(SMITHING,250);
        let spear=recipe(&world,"spear");
        let refused=|world:&mut World,action:Action|{
            let kept=|world:&World|{let me=&world.players[ME.index()];(me.making.clone(),me.larder.clone(),me.wallet,me.inventory.clone(),me.unique_items.clone(),me.activity.clone(),me.proficiency.clone(),world.items.len(),world.chronicle.len(),world.batches.len())};
            let before=kept(world);
            let failure=world.apply(ME,Turn {acts:Vec::new(),action}).action_failure;
            assert_eq!(kept(world),before);
            failure
        };
        assert_eq!(refused(&mut world,make(spear)),Some(Failure::MissingItems),"nothing to make it from");
        world.add_stock(ME,Stock::Metal,6, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(refused(&mut world,make(spear)),Some(Failure::MissingItems),"metal and no haft");
        world.add_parts(ME,Part::Haft,1, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(refused(&mut world,make(RecipeId(99))),Some(Failure::InvalidParams));
        assert_eq!(refused(&mut world,Action::Make {recipe:spear,item:None,patient:Some(OTHER),commission:None}),Some(Failure::InvalidParams),"only a limb is made for someone");
        world.players[ME.index()].body.location=FIELD;
        assert_eq!(refused(&mut world,make(spear)),Some(Failure::NotAllowedHere),"no forge in a field");
        world.players[ME.index()].body.location=TOWN;
        std::sync::Arc::make_mut(&mut world.content).crafting.stations.iter_mut().find(|rule|rule.station==Station::Forge).unwrap().fee=Some(200);
        assert_eq!(refused(&mut world,make(spear)),Some(Failure::InsufficientCol),"two hours at the forge cost more than is in the purse");
        std::sync::Arc::make_mut(&mut world.content).crafting.stations.iter_mut().find(|rule|rule.station==Station::Forge).unwrap().fee=Some(0);
        world.players[ME.index()].slots[1]=Some(COOKING);
        assert_eq!(refused(&mut world,make(spear)),Some(Failure::MissingSkill),"the craft is not slotted");
        world.players[ME.index()].slots[1]=Some(SMITHING);
        world.players[ME.index()].making.recipes.clear();
        assert_eq!(refused(&mut world,make(spear)),Some(Failure::MissingSkill),"a recipe nobody taught, and a hand not far enough over it to work it out");
        // What was begun and can no longer be finished fails when it ends, and spends nothing.
        world.learn_recipe(ME,spear);
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(spear)}).action_failure,None);
        world.players[ME.index()].making.parts[Part::Haft.index()]=0;
        let ends=world.players[ME.index()].activity.as_ref().unwrap().ends;world.time=ends;world.complete_episode(ME);
        assert_eq!((world.players[ME.index()].failures.last(),world.players[ME.index()].making.stocks[Stock::Metal.index()],made_pieces(&world,SPEAR).len()),(Some(&Failure::MissingItems),6,0));
    }

    #[test]
    fn the_generic_top_quality_word_does_not_claim_a_masterwork() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");let exported=std::env::temp_dir().join(format!("aincrad-craft-quality-{}",std::process::id()));
        if exported.exists() {std::fs::remove_dir_all(&exported).unwrap();}a2_cardinal::export_facet(&directory,"world",&exported).unwrap();let content=a2_cardinal::compile(&exported).unwrap();std::fs::remove_dir_all(&exported).unwrap();
        assert_eq!(content.grade_word(a2_content::runtime::ScaleName::GearGrade,5),"superb");
    }
    #[test]
    fn invalid_craft_training_values_are_refused_when_compiling_and_loading() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");let exported=std::env::temp_dir().join(format!("aincrad-craft-validation-{}",std::process::id()));let overlay=exported.with_extension("kdl");
        if exported.exists() {std::fs::remove_dir_all(&exported).unwrap();}a2_cardinal::export_facet(&directory,"world",&exported).unwrap();let content=a2_cardinal::compile(&exported).unwrap();
        for (name,bad) in [(CurveName::CraftPracticeByTier,-1),(CurveName::CraftTrainingCeilingByTier,-1),(CurveName::CraftTrainingCeilingByTier,1001)] {
            for &tier in ItemRarity::ALL {
                let points=ItemRarity::ALL.iter().map(|&at|(at as i32,if at==tier {bad}else{1000})).collect::<Vec<_>>();
                let mut malformed=content.clone();let curve=malformed.runtime.curve(name).unwrap();malformed.curves[curve.index()].curve=a2_base::Curve::new(&points).unwrap();
                let error=Content::from_bytes(&malformed.to_bytes()).err().expect("a pack refuses an invalid craft training value").to_string();assert!(error.contains(name.name())&&error.contains(tier.name()),"{error}");
                let points=points.iter().map(|(at,value)|format!("    point {at} {value}\n")).collect::<String>();std::fs::write(&overlay,format!("patch curve \"{}\" {{\n{points}}}\n",name.name())).unwrap();
                let error=a2_cardinal::compile_with_overlays(&exported,std::slice::from_ref(&overlay)).err().expect("compilation refuses an invalid craft training value").to_string();assert!(error.contains(name.name())&&error.contains(tier.name()),"{error}");
            }
        }
        std::fs::remove_file(&overlay).unwrap();std::fs::remove_dir_all(&exported).unwrap();
    }
    #[test]
    fn top_quality_common_items_are_not_masterworks_even_from_a_rare_recipe() {
        for tier in [ItemRarity::Common,ItemRarity::Rare] {
            let mut world=world(SMITHING,1000);let spear=recipe(&world,"spear");std::sync::Arc::make_mut(&mut world.content).recipes[spear.index()].tier=tier;
            world.add_stock(ME,Stock::Metal,6,Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Haft,1,Some(crate::ledger::Source::Birth)).unwrap();work(&mut world,ME,make(spear)).unwrap();
            assert_eq!(made_pieces(&world,SPEAR)[0].grade,5);assert!(events(&world,"masterwork").is_empty(),"the actual common item remains common at top quality");
        }
    }
    #[test]
    fn simple_repairs_disassembly_and_tempering_do_not_bypass_the_item_training_ceiling() {
        for operation in 0..3 {
            let mut world=world(SMITHING,450);let content=std::sync::Arc::make_mut(&mut world.content);content.tuning.repair_minutes=60;content.tuning.smithing_skill_gain=30;let weapon=world.players[ME.index()].weapon.unwrap();
            let action=match operation {
                0=>{world.items[weapon.index()].durability=1;Action::Repair {item:weapon}},
                1=>{let spear=recipe(&world,"spear");world.players[ME.index()].making.recipes.retain(|known|*known!=spear);let item=world.create_item(SPEAR,ME,crate::ledger::Source::Birth);world.items[item.index()].grade=3;Action::Make {recipe:spear,item:Some(item),patient:None,commission:None}},
                _=>{let temper=recipe(&world,"temper-1");std::sync::Arc::make_mut(&mut world.content).recipes[temper.index()].tier=ItemRarity::Rare;world.add_stock(ME,Stock::Metal,4,Some(crate::ledger::Source::Birth)).unwrap();world.players[ME.index()].inventory.insert(AMBER,1);world.ledger.item_source(AMBER,crate::ledger::Source::Birth,1);Action::Make {recipe:temper,item:Some(weapon),patient:None,commission:None}},
            };
            work(&mut world,ME,action).unwrap_or_else(|failure|panic!("work operation {operation} was refused: {failure:?}"));assert_eq!(world.skill(ME,SkillName::Smithing),450);
        }
    }
    #[test]
    fn common_work_teaches_beginners_and_adepts_but_cannot_train_a_master() {
        for (proficiency,expected) in [(0,None),(200,None),(399,Some(400)),(400,Some(400)),(800,Some(800))] {
            let mut world=world(SMITHING,proficiency);let spear=recipe(&world,"spear");let content=std::sync::Arc::make_mut(&mut world.content);content.crafting.practice_gain=8;content.recipes[spear.index()].minutes=30;content.recipes[spear.index()].tier=ItemRarity::Rare;
            world.add_stock(ME,Stock::Metal,6,Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Haft,1,Some(crate::ledger::Source::Birth)).unwrap();work(&mut world,ME,make(spear)).unwrap();
            let after=world.skill(ME,SkillName::Smithing);if let Some(expected)=expected {assert_eq!(after,expected);}else{assert!(i32::from(after)>proficiency,"work still teaches someone below its ceiling");}
        }
    }
    #[test]
    fn the_same_hour_of_common_work_teaches_far_less_than_rare_work() {
        let mut common=world(SMITHING,0);let mut rare=common.clone();let spear=recipe(&common,"spear");let rapier=recipe(&rare,"rapier");
        std::sync::Arc::make_mut(&mut common.content).recipes[spear.index()].minutes=rare.content.recipes[rapier.index()].minutes;
        common.add_stock(ME,Stock::Metal,6,Some(crate::ledger::Source::Birth)).unwrap();common.add_parts(ME,Part::Haft,1,Some(crate::ledger::Source::Birth)).unwrap();
        rare.add_stock(ME,Stock::Metal,8,Some(crate::ledger::Source::Birth)).unwrap();rare.players[ME.index()].inventory.insert(AMBER,1);rare.ledger.item_source(AMBER,crate::ledger::Source::Birth,1);
        work(&mut common,ME,make(spear)).unwrap();work(&mut rare,ME,make(rapier)).unwrap();assert!(common.skill(ME,SkillName::Smithing)>0);assert!(common.skill(ME,SkillName::Smithing)*2<rare.skill(ME,SkillName::Smithing));
    }
    #[test]
    fn a_rare_thing_asks_for_its_key_and_is_told_and_a_masterwork_is_told_again() {
        let mut world=world(SMITHING,1000);
        let rapier=recipe(&world,"rapier");
        world.add_stock(ME,Stock::Metal,16, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(rapier)}).action_failure,Some(Failure::MissingItems),"metal alone does not make it");
        world.players[ME.index()].inventory.insert(AMBER,2);world.ledger.item_source(AMBER,crate::ledger::Source::Birth,2);
        work(&mut world,ME,make(rapier)).unwrap();
        let piece=made_pieces(&world,RAPIER)[0];
        assert_eq!((piece.grade,world.players[ME.index()].inventory.get(&AMBER).copied()),(5,Some(1)),"a hand 700 over the difficulty reaches the top grade, and one key is spent");
        assert_eq!(events(&world,"made-rare").iter().map(|event|(event.actors.clone(),event.item,event.value)).collect::<Vec<_>>(),[(vec![ME],Some(piece.id),5)]);
        assert_eq!(events(&world,"masterwork").iter().map(|event|event.item).collect::<Vec<_>>(),[Some(piece.id)]);
        // A hand that only just follows the recipe makes the same thing crudely: it is never nothing.
        world.players[ME.index()].proficiency.insert(SMITHING,Permille::new(0));
        work(&mut world,ME,make(rapier)).unwrap();
        assert_eq!(made_pieces(&world,RAPIER).iter().map(|item|item.grade).collect::<Vec<_>>(),[5,1]);
        assert_eq!((events(&world,"made-rare").len(),events(&world,"masterwork").len()),(2,1));
    }

    #[test]
    fn a_grade_is_what_enters_a_fight_and_how_far_a_piece_can_be_tempered() {
        let world=world(SMITHING,250);
        assert_eq!([0,1,2,3,5].map(|grade|world.grade_quality(grade)),[1000,940,1000,1060,1180],"a thing that was not made and a plain one are as their kind is");
        assert_eq!([0,2,3,5].map(|grade|world.content.max_plus(SPEAR,grade)),[2,2,3,5]);
        // In a fight a made weapon is its kind at that quality.
        let mut fight=crate::combat::tests::fixture(1);
        let content=std::sync::Arc::make_mut(&mut fight.content);content.crafting.quality_per_grade=60;
        let weapon=fight.players[0].weapon.expect("armed");
        let quality=|fight:&World|fight.encounter_setup(&[PlayerId(0)],MonsterId(0),1,EpisodeId(0),0).combatants[0].equipment[0].quality;
        let plain=quality(&fight);
        fight.items[weapon.index()].grade=4;
        assert_eq!((plain,quality(&fight)),(1000,1120));
    }

    #[test]
    fn a_dish_is_no_better_than_its_cook_and_only_one_grade_better_than_its_main_ingredient() {
        let mut world=world(COOKING,600);
        let stew=recipe(&world,"stew");
        // A cook who could reach an excellent stew, with poor fish: cooked is one better than raw.
        world.add_graded(ME,TROUT,1,2, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,GREENS,4,1, Some(crate::ledger::Source::Birth)).unwrap();
        work(&mut world,ME,make(stew)).unwrap();
        assert_eq!(pantry(&world,ME),[(STEW,2,4)],"four servings, and everything that went in is gone");
        assert_eq!(world.players[ME.index()].making.works.made[3],[0,1,0,0,0],"a pot is one piece of work");
        // The main ingredient is filled from the best there is and the rest from the worst.
        for held in std::mem::take(&mut world.players[ME.index()].larder.pantry) {world.ledger.item_loss(held.kind,crate::ledger::Loss::Discarded,u64::from(held.qty));}
        for (kind,grade,qty) in [(TROUT,5,1),(TROUT,3,1),(TROUT,1,4),(GREENS,1,1),(GREENS,5,1)] {world.add_graded(ME,kind,grade,qty, Some(crate::ledger::Source::Birth)).unwrap();}
        work(&mut world,ME,make(stew)).unwrap();
        assert_eq!(pantry(&world,ME),[(TROUT,1,4),(GREENS,5,1),(STEW,4,4)],"the worst fish taken for it was good, so the stew may be excellent, which this cook can reach");
        // What is carried as it was bought counts as plain, and goes in after what the pantry has at that grade.
        for held in std::mem::take(&mut world.players[ME.index()].larder.pantry) {world.ledger.item_loss(held.kind,crate::ledger::Loss::Discarded,u64::from(held.qty));}
        world.add_graded(ME,TROUT,2,1, Some(crate::ledger::Source::Birth)).unwrap();world.players[ME.index()].inventory.insert(TROUT,3);world.players[ME.index()].inventory.insert(GREENS,1);world.ledger.item_source(TROUT,crate::ledger::Source::Birth,3);world.ledger.item_source(GREENS,crate::ledger::Source::Birth,1);
        work(&mut world,ME,make(stew)).unwrap();
        assert_eq!((pantry(&world,ME),world.players[ME.index()].inventory.get(&TROUT).copied(),world.players[ME.index()].inventory.get(&GREENS)),(vec![(STEW,3,4)],Some(2),None));
        // A trophy fish in a novice's hands is spent on a poor dish.
        let mut world=self::world(COOKING,150);
        world.add_graded(ME,TROUT,5,2, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,GREENS,5,1, Some(crate::ledger::Source::Birth)).unwrap();
        work(&mut world,ME,make(stew)).unwrap();
        assert_eq!(pantry(&world,ME),[(STEW,1,4)]);
        assert!(events(&world,"masterwork").is_empty()&&events(&world,"made-rare").is_empty());
    }

    #[test]
    fn a_fire_serves_outside_a_town_and_a_kitchen_serves_for_one_inside() {
        let mut world=world(COOKING,300);
        let (stew,skewer)=(recipe(&world,"stew"),recipe(&world,"skewer"));
        world.add_graded(ME,TROUT,2,4, Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(ME,GREENS,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        world.players[ME.index()].body.location=FIELD;
        assert_eq!(world.observe(ME).here.life.stations.iter().map(|quote|quote.station).collect::<Vec<_>>(),[Station::Campfire]);
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(stew)}).action_failure,Some(Failure::NotAllowedHere),"a stew wants a kitchen");
        work(&mut world,ME,make(skewer)).unwrap();
        world.players[ME.index()].body.location=TOWN;
        work(&mut world,ME,make(skewer)).unwrap();
        assert_eq!(pantry(&world,ME),[(TROUT,2,2),(GREENS,2,1),(STEW,3,2)]);
    }

    #[test]
    fn parts_are_made_into_the_makers_parts() {
        let mut world=world(SMITHING,0);
        world.add_stock(ME,Stock::Wood,9, Some(crate::ledger::Source::Birth)).unwrap();
        let hafts=recipe(&world,"hafts");
        work(&mut world,ME,make(hafts)).unwrap();work(&mut world,ME,make(hafts)).unwrap();
        let me=&world.players[ME.index()];
        assert_eq!((me.making.parts[Part::Haft.index()],me.making.stocks[Stock::Wood.index()],me.unique_items.len()),(4,1,1),"two to a making, and nothing to carry but the weapon they came with");
    }

    #[test]
    fn a_dead_makers_discarded_batch_removes_its_reserved_cask() {
        let mut world=world(MIXING,300);let ale=recipe(&world,"ale");
        let content=std::sync::Arc::make_mut(&mut world.content);content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:"last-reader-died".into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema("last-reader-died"),consequences:crate::tests::shipped_consequences("last-reader-died")});content.resolve_runtime().unwrap();
        world.add_graded(ME,GREENS,2,2,Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Cask,1,Some(crate::ledger::Source::Birth)).unwrap();
        world.finish_make(ME,ale,None,None,None).unwrap();world.ledger.validate(&world.ledger_holdings()).unwrap();
        let purse=world.players[ME.index()].wallet;world.die(ME,TOWN,&[ME],&[],&[],crate::state::DeathCause::Unknown);
        assert!(world.batches.is_empty());assert_eq!(world.ledger_holdings().estates_col,u64::from(purse));
        world.ledger.validate(&world.ledger_holdings()).unwrap();assert_eq!(world.ledger.parts[Part::Cask.index()].losses[crate::ledger::Loss::Lost as usize],1);
    }
    #[test]
    fn a_batch_stands_where_it_was_laid_until_its_maker_takes_it_and_is_better_for_waiting() {
        let mut world=world(MIXING,300);
        let ale=recipe(&world,"ale");
        world.add_graded(ME,GREENS,2,9, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(ale)}).action_failure,Some(Failure::MissingItems),"it stands in a cask");
        world.add_parts(ME,Part::Cask,1, Some(crate::ledger::Source::Birth)).unwrap();
        work(&mut world,ME,make(ale)).unwrap();
        let laid=world.time;
        let vintage=events(&world,"vintage-laid").first().map(|event|event.id);assert!(vintage.is_some(),"what ages is a vintage");
        assert_eq!(world.batches,[Batch {owner:ME,recipe:ale,at:TOWN,grade:3,ready:SimTime(laid.0+2*1440),reach:300,cask:true,vintage}]);
        assert_eq!((pantry(&world,ME),world.players[ME.index()].making.parts[Part::Cask.index()],events(&world,"batch-laid").len()),(vec![(GREENS,2,7)],0,1));
        let seen=world.observe(ME).me.making.batches;
        assert_eq!(seen.iter().map(|batch|(batch.batch,batch.recipe,batch.at,batch.grade,batch.ready)).collect::<Vec<_>>(),[(0,ale,TOWN,3,SimTime(laid.0+2*1440))]);
        assert!(world.observe(OTHER).me.making.batches.is_empty());
        let collect=|world:&mut World,id:PlayerId|world.apply(id,Turn {acts:vec![Act::Collect {batch:0}],action:Action::Wait {minutes:1}}).act_failures.first().map(|(_,failure)|failure.clone());
        assert_eq!(collect(&mut world,ME),Some(Failure::NotAllowedHere),"not before it is ready");
        world.time=SimTime(laid.0+2*1440);world.players[ME.index()].activity=None;
        assert_eq!(collect(&mut world,OTHER),Some(Failure::TargetUnavailable),"it is its maker's");
        world.players[ME.index()].body.location=FIELD;
        assert_eq!(collect(&mut world,ME),Some(Failure::NotAtLocation));
        world.players[ME.index()].body.location=TOWN;world.players[ME.index()].activity=None;
        // Left a week it has aged, and age alone takes it no further than the cap.
        world.time=SimTime(laid.0+2*1440+3*1440-1);assert_eq!(world.observe(ME).me.making.batches[0].grade,3);
        world.time=SimTime(laid.0+2*1440+3*1440);assert_eq!(world.observe(ME).me.making.batches[0].grade,4);
        world.time=SimTime(laid.0+60*1440);assert_eq!(world.observe(ME).me.making.batches[0].grade,4);
        assert_eq!(collect(&mut world,ME),None);
        assert_eq!((pantry(&world,ME),world.players[ME.index()].making.parts[Part::Cask.index()],world.batches.len()),(vec![(GREENS,2,7),(ALE,4,4)],1,0),"four measures, and the cask comes back");
        assert_eq!(events(&world,"batch-opened").iter().map(|event|event.value).collect::<Vec<_>>(),[4]);
        world.queue.clear();for player in &mut world.players {player.activity=None;}
        world.sync_fame_fixture();world.validate_invariants().unwrap();
        // One laid down better than the cap is not made worse by standing.
        world.batches.push(Batch {owner:ME,recipe:ale,at:TOWN,grade:5,ready:laid,reach:300,cask:false,vintage:None});
        assert_eq!(world.observe(ME).me.making.batches[0].grade,5);
        // Nobody has more standing than a person can keep track of.
        while world.batches.len()<MAX_BATCHES {world.batches.push(Batch {owner:ME,recipe:ale,at:TOWN,grade:1,ready:laid,reach:300,cask:false,vintage:None});}
        world.players[ME.index()].activity=None;
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(ale)}).action_failure,Some(Failure::InvalidParams));
    }

    /// Makes the town a brewhouse that brews by `rules`, with the cellars `cellars` says.
    fn brewhouse(world:&mut World,rules:a2_content::BrewingDef,cellars:Vec<a2_content::CellarDef>) {
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.towns.iter_mut().find(|town|town.location==TOWN).unwrap().brewhouse=true;
        content.brewing=rules;content.cellars=cellars;
    }
    fn rules(bad_cask:u16,spoil:u16,stuck:u16)->a2_content::BrewingDef {a2_content::BrewingDef {cask_cups:12,cask_hire:2,bad_cask,spoil,stuck,keeps_days:2}}
    /// Lays down an ale from what is given for it, leaves it until it is ready and opens it.
    fn brew_and_open(world:&mut World,ale:RecipeId)->Option<Failure> {
        idle(world);
        world.add_graded(ME,GREENS,2,2,Some(crate::ledger::Source::Birth)).unwrap();
        work(world,ME,make(ale)).unwrap();
        world.time=world.batches.last().unwrap().ready;world.players[ME.index()].activity=None;
        let index=u32::try_from(world.batches.len()-1).unwrap();
        world.apply(ME,Turn {acts:vec![Act::Collect {batch:index}],action:Action::Wait {minutes:1}}).act_failures.first().map(|(_,failure)|failure.clone())
    }
    fn faults(world:&World)->Vec<i32> {events(world,"batch-spoiled").iter().map(|event|event.second.unwrap()).collect()}
    /// Ends whatever anyone was doing, so that the next turn is taken at once.
    fn idle(world:&mut World) {world.queue.clear();for player in &mut world.players {player.activity=None;}}
    /// Gives the pack a kind of chronicle event the bare fixture lacks.
    fn tells(world:&mut World,name:&str) {
        let content=std::sync::Arc::make_mut(&mut world.content);
        if content.chronicle_kinds.iter().any(|kind|kind.name==name) {return;}
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:10,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
        content.resolve_runtime().unwrap();
    }

    #[test]
    fn a_brewhouse_lets_a_cask_for_what_stands_and_a_cask_is_drawn_off_by_the_cup() {
        let mut world=world(MIXING,300);let ale=recipe(&world,"ale");
        brewhouse(&mut world,rules(0,0,0),Vec::new());
        let purse=world.players[ME.index()].wallet;
        world.add_graded(ME,GREENS,2,2,Some(crate::ledger::Source::Birth)).unwrap();
        work(&mut world,ME,make(ale)).unwrap();
        assert_eq!(purse-world.players[ME.index()].wallet,4,"a let cask for the two days it stands, and the still is free here");
        assert!(!world.batches[0].cask,"the cask is the house's");
        world.time=world.batches[0].ready;world.players[ME.index()].activity=None;
        assert!(world.apply(ME,Turn {acts:vec![Act::Collect {batch:0}],action:Action::Wait {minutes:1}}).act_failures.is_empty());
        assert_eq!((pantry(&world,ME),world.players[ME.index()].making.parts[Part::Cask.index()]),(vec![(ALE,3,48)],0),"four casks' worth of cups, and the house keeps its cask");
        world.ledger.validate(&world.ledger_holdings()).unwrap();
        // The first drink laid down at a place is where a brewery is, and only the first.
        assert_eq!(brew_and_open(&mut world,ale),None);
        assert_eq!(events(&world,"brewery-opened").iter().map(|event|event.actors.clone()).collect::<Vec<_>>(),[vec![ME]]);
        // Somewhere that is no brewhouse lets no cask.
        std::sync::Arc::make_mut(&mut world.content).towns.iter_mut().find(|town|town.location==TOWN).unwrap().brewhouse=false;
        world.add_graded(ME,GREENS,2,2,Some(crate::ledger::Source::Birth)).unwrap();idle(&mut world);
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(ale)}).action_failure,Some(Failure::MissingItems));
    }

    #[test]
    fn a_batch_laid_by_an_unskilled_hand_can_be_lost_and_a_masters_never_is() {
        let mut world=world(MIXING,0);let ale=recipe(&world,"ale");
        // Soured: nothing of it is had, and the brewer's own cask comes back.
        brewhouse(&mut world,rules(0,1000,0),Vec::new());
        world.add_parts(ME,Part::Cask,1,Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(brew_and_open(&mut world,ale),None);
        assert!(world.batches.is_empty()&&!pantry(&world,ME).iter().any(|(kind,..)|*kind==ALE));
        assert_eq!((faults(&world),world.players[ME.index()].making.parts[Part::Cask.index()]),(vec![2],1));
        assert!(events(&world,"batch-opened").is_empty(),"nothing was had of it");
        // A bad cask is thrown out with what it tainted.
        brewhouse(&mut world,rules(1000,0,0),Vec::new());
        assert_eq!(brew_and_open(&mut world,ale),None);
        assert_eq!((faults(&world),world.players[ME.index()].making.parts[Part::Cask.index()]),(vec![2,1],0));
        world.ledger.validate(&world.ledger_holdings()).unwrap();
        assert_eq!(world.ledger.parts[Part::Cask.index()].losses[crate::ledger::Loss::Destroyed as usize],1);
        // A stuck ferment comes out thin: the lowest grade and half the cups.
        brewhouse(&mut world,rules(0,0,1000),Vec::new());
        assert_eq!(brew_and_open(&mut world,ale),None);
        assert_eq!((faults(&world),pantry(&world,ME).into_iter().filter(|(kind,..)|*kind==ALE).collect::<Vec<_>>()),(vec![2,1,3],vec![(ALE,1,24)]));
        // A master's batches never go wrong, however likely it is for anyone else.
        brewhouse(&mut world,rules(1000,1000,1000),Vec::new());
        world.players[ME.index()].proficiency.insert(MIXING,Permille::new(1000));
        assert_eq!(brew_and_open(&mut world,ale),None);
        assert_eq!(faults(&world).len(),3,"nothing more went wrong");
        assert!(pantry(&world,ME).iter().any(|(kind,grade,qty)|*kind==ALE&&*grade>1&&*qty==48));
        world.queue.clear();for player in &mut world.players {player.activity=None;}
        world.sync_fame_fixture();world.validate_invariants().unwrap();
    }

    #[test]
    fn a_vintage_is_named_for_its_day_and_what_is_drawn_from_it_is_followed_to_its_sale() {
        let mut world=world(MIXING,300);let ale=recipe(&world,"ale");
        brewhouse(&mut world,rules(0,0,0),Vec::new());
        for name in ["made","lot-passed","lot-used","lot-sold"] {tells(&mut world,name);}
        world.weather=a2_base::Weather::Snow;
        assert_eq!(brew_and_open(&mut world,ale),None);
        let laid=events(&world,"vintage-laid")[0].clone();
        assert_eq!((laid.actors.clone(),laid.value,laid.second),(vec![ME],i32::from(ale.0),Some(i32::try_from(a2_base::Weather::Snow.index()).unwrap())));
        assert!(crate::life::making::vintage_words(&laid).starts_with("the snow laying of day"));
        let lots=world.players[ME.index()].larder.lots.clone();
        assert_eq!((lots.len(),lots[0].qty,world.lots[lots[0].lot.index()].origin),(1,48,laid.id),"every cup is of the vintage, though ale is common");
        idle(&mut world);
        assert!(world.apply(ME,Turn {acts:vec![Act::Sell {vendor:VendorId(0),item:ALE,qty:10}],action:Action::Wait {minutes:1}}).act_failures.is_empty());
        let sold=events(&world,"lot-sold");
        assert_eq!(sold.len(),1);
        let mut told=String::from("{lot}");crate::life::lots::lot_words(&world,sold[0],&mut told);
        assert!(told.starts_with("10 of ")&&told.contains("of the snow laying of day"),"{told}");
        // What is not of an ageing recipe is no vintage.
        std::sync::Arc::make_mut(&mut world.content).recipes[ale.index()].ages=false;
        assert_eq!(brew_and_open(&mut world,ale),None);
        assert_eq!(events(&world,"vintage-laid").len(),1);
    }

    #[test]
    fn the_same_recipe_laid_down_in_two_towns_comes_out_differently() {
        let laid=|cellars:Vec<a2_content::CellarDef>|{
            let mut world=world(MIXING,300);let ale=recipe(&world,"ale");
            brewhouse(&mut world,rules(0,0,0),cellars);
            world.add_graded(ME,GREENS,2,2,Some(crate::ledger::Source::Birth)).unwrap();
            work(&mut world,ME,make(ale)).unwrap();
            world.batches[0].grade
        };
        let cellar=|town:LocationId,favours:DrinkKind,grade:i8|a2_content::CellarDef {town,favours,grade,says:"hard well water".into()};
        assert_eq!(laid(Vec::new()),3);
        assert_eq!(laid(vec![cellar(TOWN,DrinkKind::Ale,1)]),4,"this town's water suits an ale");
        assert_eq!(laid(vec![cellar(TOWN,DrinkKind::Ale,-1)]),2,"and this one's does not");
        assert_eq!(laid(vec![cellar(TOWN,DrinkKind::Cider,1),cellar(FIELD,DrinkKind::Ale,1)]),3,"what a town favours is its own, and of its own kind of drink");
    }

    #[test]
    fn a_drink_that_does_not_age_goes_flat_when_it_is_left_and_one_left_standing_goes_to_the_heir() {
        let mut world=world(MIXING,300);let ale=recipe(&world,"ale");
        brewhouse(&mut world,rules(0,0,0),Vec::new());
        std::sync::Arc::make_mut(&mut world.content).recipes[ale.index()].ages=false;
        world.add_graded(ME,GREENS,2,2,Some(crate::ledger::Source::Birth)).unwrap();
        work(&mut world,ME,make(ale)).unwrap();
        let ready=world.batches[0].ready;
        let at=|world:&mut World,days:u32|{world.time=SimTime(ready.0+days*1440);world.observe(ME).me.making.batches[0].grade};
        assert_eq!((at(&mut world,0),at(&mut world,1),at(&mut world,2),at(&mut world,5),at(&mut world,60)),(3,3,2,1,1),"it keeps two days, then loses a grade every three");
        world.players[ME.index()].home.heir=Some(OTHER);
        tells(&mut world,"last-reader-died");
        world.die(ME,TOWN,&[ME],&[],&[],crate::state::DeathCause::Unknown);
        assert_eq!(world.batches.iter().map(|batch|batch.owner).collect::<Vec<_>>(),[OTHER]);
        assert_eq!(events(&world,"batch-inherited").iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![OTHER,ME],i32::from(ale.0))]);
    }

    #[test]
    fn draughts_made_and_draughts_bought_are_counted_apart() {
        let mut world=world(MIXING,300);
        let draught=recipe(&world,"draught");
        std::sync::Arc::make_mut(&mut world.content).remedies.push(a2_content::RemedyDef {item:POTION,kind:a2_content::RemedyKind::QuickDraught,potency:1000,heals:150,eases:0,condition:None});
        world.add_graded(ME,GREENS,2,1, Some(crate::ledger::Source::Birth)).unwrap();
        let carried=|world:&World|world.players[ME.index()].larder.pantry.iter().filter(|held|held.kind==POTION).map(|held|held.qty).sum::<u16>();
        let before=carried(&world);
        work(&mut world,ME,make(draught)).unwrap();
        assert_eq!(carried(&world),before+2,"a made draught is carried at its grade, beside any bought one");
        assert!(world.apply(ME,Turn {acts:vec![Act::Buy {vendor:VendorId(0),item:POTION,qty:3}],action:Action::Wait {minutes:1}}).act_failures.is_empty());
        let (shelf,works)=(world.players[ME.index()].apothecary.shelf,&world.players[ME.index()].making.works);
        assert_eq!((shelf.made,shelf.bought,works.made[4]),(2,3,[0,0,1,0,0]));
    }

    #[test]
    fn tempering_is_a_recipe_and_rare_tempering_asks_for_a_key_no_shop_works() {
        let mut world=world(SMITHING,1000);
        let (first,second)=(recipe(&world,"temper-1"),recipe(&world,"temper-2"));
        let weapon=world.players[ME.index()].weapon.unwrap();
        let temper=|recipe|Action::Make {recipe,item:Some(weapon),patient:None,commission:None};
        world.add_stock(ME,Stock::Metal,12, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(first)}).action_failure,Some(Failure::InvalidParams),"tempering is work on a piece");
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:temper(second)}).action_failure,Some(Failure::InvalidParams),"one plus at a time");
        work(&mut world,ME,temper(first)).unwrap();
        assert_eq!((world.items[weapon.index()].plus,world.players[ME.index()].making.stocks[Stock::Metal.index()],events(&world,"upgrade").iter().map(|event|event.value).collect::<Vec<_>>()),(1,8,vec![1]));
        // Anyone with the craft knows the trade: nothing has to be learned for it.
        world.players[ME.index()].making.recipes.clear();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:temper(second)}).action_failure,Some(Failure::MissingItems),"rare work wants one of the floor's keys");
        // The shop quotes and does only plain work.
        assert!(world.observe(ME).here.vendors[0].services.iter().all(|quote|!matches!(quote,a2_protocol::NpcServiceQuote::Upgrade {..})));
        assert_eq!(world.apply(ME,Turn {acts:vec![Act::NpcService {vendor:VendorId(0),service:NpcService::Upgrade {plus:2},item:weapon}],action:Action::Wait {minutes:1}}).act_failures,[(0,Failure::NotAllowedHere)]);
        world.players[ME.index()].activity=None;
        world.players[ME.index()].inventory.insert(AMBER,1);world.ledger.item_source(AMBER,crate::ledger::Source::Birth,1);
        work(&mut world,ME,temper(second)).unwrap();
        assert_eq!((world.items[weapon.index()].plus,world.players[ME.index()].inventory.get(&AMBER),world.players[ME.index()].making.stocks[Stock::Metal.index()]),(2,None,4));
        // A piece takes no more than its kind allows, and one more for each grade it was made above plain.
        world.add_stock(ME,Stock::Metal,4, Some(crate::ledger::Source::Birth)).unwrap();
        let spear=world.create_item(SPEAR,ME, crate::ledger::Source::Birth);world.items[spear.index()].plus=2;world.items[spear.index()].grade=2;
        let third=RecipeDef {id:RecipeId(9),name:"temper-3".into(),makes:Made::Tempering {plus:3,success:Permille::ONE},tier:ItemRarity::Common,..world.content.recipes[first.index()].clone()};
        std::sync::Arc::make_mut(&mut world.content).recipes.push(third);
        let further=Action::Make {recipe:RecipeId(9),item:Some(spear),patient:None,commission:None};
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:further.clone()}).action_failure,Some(Failure::InvalidParams));
        world.items[spear.index()].grade=3;
        work(&mut world,ME,further).unwrap();
        assert_eq!(world.items[spear.index()].plus,3);
    }

    #[test]
    fn a_shop_tempers_plain_work_from_what_the_customer_brings() {
        let mut world=world(COOKING,0);
        std::sync::Arc::make_mut(&mut world.content).tuning.npc_success_multiplier=1000;
        std::sync::Arc::make_mut(&mut world.content).tuning.npc_upgrade_fee=30;
        let weapon=world.players[ME.index()].weapon.unwrap();
        let service=|world:&mut World|world.apply(ME,Turn {acts:vec![Act::NpcService {vendor:VendorId(0),service:NpcService::Upgrade {plus:1},item:weapon}],action:Action::Wait {minutes:1}}).act_failures;
        assert_eq!(service(&mut world),[(0,Failure::MissingItems)]);
        world.players[ME.index()].activity=None;
        world.add_stock(ME,Stock::Metal,4, Some(crate::ledger::Source::Birth)).unwrap();
        let wallet=world.players[ME.index()].wallet;
        assert_eq!(service(&mut world),[]);
        assert_eq!((world.items[weapon.index()].plus,world.items[weapon.index()].maker,world.players[ME.index()].making.stocks[Stock::Metal.index()],wallet-world.players[ME.index()].wallet,events(&world,"npc-upgrade").len()),(1,None,0,30,1));
    }

    #[test]
    fn a_recipe_nobody_taught_is_worked_out_by_a_hand_far_over_it_and_learned_by_making_it() {
        let mut world=world(SMITHING,399);
        let spear=recipe(&world,"spear");
        world.players[ME.index()].making.recipes.clear();
        world.add_stock(ME,Stock::Metal,6, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Haft,1, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(spear)}).action_failure,Some(Failure::MissingSkill),"not two grades clear of it");
        world.players[ME.index()].proficiency.insert(SMITHING,Permille::new(400));
        std::sync::Arc::make_mut(&mut world.content).verbs.clear();
        let started=world.time;
        work(&mut world,ME,make(spear)).unwrap();
        assert_eq!((world.time.0-started.0,world.knows_recipe(ME,spear),made_pieces(&world,SPEAR).len()),(270,true,1),"three times the time, and it is known after");
        assert_eq!(events(&world,"recipe-worked-out").iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![ME],i32::from(spear.0))]);
    }

    #[test]
    fn a_made_thing_is_destroyed_for_a_chance_to_learn_how_it_was_made() {
        let mut world=world(SMITHING,1000);
        let spear=recipe(&world,"spear");
        let take_apart=|item|Action::Make {recipe:spear,item:Some(item),patient:None,commission:None};
        let piece=world.create_item(SPEAR,ME, crate::ledger::Source::Birth);world.items[piece.index()].grade=3;world.items[piece.index()].maker=Some(OTHER);
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:take_apart(piece)}).action_failure,Some(Failure::InvalidParams),"nothing is learned from what is already known");
        world.players[ME.index()].making.recipes.clear();
        let own=world.players[ME.index()].weapon.unwrap();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:take_apart(own)}).action_failure,Some(Failure::InvalidParams),"a thing of another kind teaches nothing of this one");
        // A hand this far over the recipe always learns it.
        work(&mut world,ME,take_apart(piece)).unwrap();
        assert_eq!((world.items[piece.index()].owner.clone(),world.knows_recipe(ME,spear),world.players[ME.index()].unique_items.contains(&piece)),(ItemOwner::Destroyed,true,false));
        assert_eq!(events(&world,"taken-apart").iter().map(|event|(event.item,event.value)).collect::<Vec<_>>(),[(Some(piece),1)]);
        // With no chance at all the thing is gone and nothing is learned.
        let rules=&mut std::sync::Arc::make_mut(&mut world.content).crafting;rules.take_apart_base=0;rules.take_apart_floor=0;
        world.players[ME.index()].making.recipes.clear();world.players[ME.index()].proficiency.insert(SMITHING,Permille::new(100));
        let second=world.create_item(SPEAR,ME, crate::ledger::Source::Birth);world.items[second.index()].grade=2;
        work(&mut world,ME,take_apart(second)).unwrap();
        assert_eq!((world.items[second.index()].owner.clone(),world.knows_recipe(ME,spear),events(&world,"taken-apart").last().unwrap().value),(ItemOwner::Destroyed,false,0));
    }

    #[test]
    fn a_thing_made_to_order_is_made_from_what_the_customer_hands_over_and_handed_back_for_its_price() {
        let mut world=world(SMITHING,400);
        let spear=recipe(&world,"spear");
        world.add_stock(OTHER,Stock::Metal,6, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(OTHER,Part::Haft,1, Some(crate::ledger::Source::Birth)).unwrap();
        let window=Window {start:SimTime(world.time.0+10),end:SimTime(world.time.0+600)};
        let order=Proposal::Commission {recipe:spear,item:None,materials:Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:6},Good::Parts {part:Part::Haft,qty:1}]},payment:Bundle {goods:vec![Good::Col {amount:90}]},at:TOWN,window};
        world.propose(OTHER,ME,order,None).unwrap();
        let message=*world.players[ME.index()].standing.inbox.last().unwrap();world.reply(ME,message,true).unwrap();
        world.time=SimTime(world.time.0+10);world.settle_commitments(OTHER);
        assert_eq!((world.players[ME.index()].making.stocks[Stock::Metal.index()],world.players[ME.index()].making.parts[Part::Haft.index()],world.players[OTHER.index()].making.stocks[Stock::Metal.index()]),(6,1,0),"the customer's metal and haft are the maker's to work");
        let (maker,customer)=(world.players[ME.index()].wallet,world.players[OTHER.index()].wallet);
        work(&mut world,ME,Action::Make {recipe:spear,item:None,patient:None,commission:Some(CommitmentId(0))}).unwrap();
        let piece=made_pieces(&world,SPEAR)[0];
        assert_eq!((piece.grade,piece.maker,piece.owner.clone()),(3,Some(ME),ItemOwner::Player(OTHER)),"it bears its maker's mark in the customer's hands");
        assert_eq!((world.players[ME.index()].wallet-maker,customer-world.players[OTHER.index()].wallet,world.standing.commitments.get(0).expect("commitment ID is valid").phase.clone()),(90,90,CPhase::Closed));
        assert_eq!(events(&world,"made-to-order").iter().map(|event|(event.actors.clone(),event.value)).collect::<Vec<_>>(),[(vec![ME,OTHER],i32::from(spear.0))]);
        // What stands for days is its maker's to collect, so nobody orders it.
        let ale=recipe(&world,"ale");
        let window=Window {start:SimTime(world.time.0+10),end:SimTime(world.time.0+600)};
        assert_eq!(world.propose(OTHER,ME,Proposal::Commission {recipe:ale,item:None,materials:Bundle {goods:Vec::new()},payment:Bundle {goods:Vec::new()},at:TOWN,window},None),Err(Failure::InvalidParams));
    }

    /// An order to temper the customer's weapon, taken and handed over: the weapon and four of metal are with the smith.
    fn tempering_order(world:&mut World)->(ItemId,Window) {
        let temper=recipe(world,"temper-1");
        let weapon=world.players[OTHER.index()].weapon.unwrap();
        world.add_stock(OTHER,Stock::Metal,4, Some(crate::ledger::Source::Birth)).unwrap();
        let window=Window {start:SimTime(world.time.0+10),end:SimTime(world.time.0+600)};
        let order=Proposal::Commission {recipe:temper,item:Some(weapon),materials:Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:4}]},payment:Bundle {goods:vec![Good::Col {amount:30}]},at:TOWN,window:window.clone()};
        world.propose(OTHER,ME,order,None).unwrap();
        let message=*world.players[ME.index()].standing.inbox.last().unwrap();world.reply(ME,message,true).unwrap();
        world.time=SimTime(world.time.0+10);world.settle_commitments(OTHER);
        assert_eq!((world.items[weapon.index()].owner.clone(),world.players[ME.index()].making.stocks[Stock::Metal.index()]),(ItemOwner::Player(ME),4),"the piece and the metal are handed over");
        (weapon,window)
    }

    #[test]
    fn what_was_handed_over_for_work_never_done_goes_back_when_the_order_ends() {
        let mut world=world(SMITHING,400);
        let (weapon,window)=tempering_order(&mut world);
        let (maker,customer)=(world.players[ME.index()].wallet,world.players[OTHER.index()].wallet);
        // The smith never gets to the forge, and the day agreed runs out.
        world.time=window.end;world.deadline(CommitmentId(0));
        assert_eq!(world.items[weapon.index()].owner,ItemOwner::Player(OTHER),"the customer has their weapon again");
        assert_eq!((world.players[ME.index()].making.stocks[Stock::Metal.index()],world.players[OTHER.index()].making.stocks[Stock::Metal.index()]),(0,4),"and the metal that was not burned");
        assert_eq!((world.players[ME.index()].wallet,world.players[OTHER.index()].wallet),(maker,customer),"nothing is paid for work that was not done");
        let order=&world.standing.commitments.get(0).expect("commitment ID is valid");
        assert_eq!(order.phase,CPhase::Closed);
        assert!(matches!(order.obligations[1].status,OStatus::Broken(_)),"the smith broke their word: {:?}",order.obligations);
        let now=world.time;world.queue.retain(|&(time,_),_|time>now);
        world.sync_fame_fixture();world.validate_invariants().unwrap();
    }

    #[test]
    fn work_done_for_a_customer_who_is_not_there_when_the_order_ends_is_left_for_them_and_paid_for() {
        let mut world=world(SMITHING,1000);
        let (weapon,window)=tempering_order(&mut world);
        let (maker,customer)=(world.players[ME.index()].wallet,world.players[OTHER.index()].wallet);
        // The customer goes off before the work is done and is not back in time.
        world.players[OTHER.index()].body.location=FIELD;
        let temper=recipe(&world,"temper-1");
        work(&mut world,ME,Action::Make {recipe:temper,item:Some(weapon),patient:None,commission:Some(CommitmentId(0))}).unwrap();
        assert_eq!(world.items[weapon.index()].owner,ItemOwner::Player(ME),"it waits with the smith while the customer is away");
        world.time=window.end;world.deadline(CommitmentId(0));
        assert_eq!((world.items[weapon.index()].owner.clone(),world.items[weapon.index()].plus),(ItemOwner::Player(OTHER),1),"the tempered weapon is the customer's");
        assert_eq!((world.players[ME.index()].wallet-maker,customer-world.players[OTHER.index()].wallet),(30,30),"and the work is paid for");
        assert!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().skip(1).all(|duty|duty.status==OStatus::Met),"the smith kept their side: {:?}",world.standing.commitments.get(0).expect("commitment ID is valid").obligations);
        let now=world.time;world.queue.retain(|&(time,_),_|time>now);
        world.sync_fame_fixture();world.validate_invariants().unwrap();
    }

    #[test]
    fn the_hours_at_the_station_for_ordered_work_are_advanced_out_of_what_the_customer_owes() {
        let mut world=world(SMITHING,1000);
        std::sync::Arc::make_mut(&mut world.content).crafting.stations.iter_mut().find(|rule|rule.station==Station::Forge).unwrap().fee=Some(10);
        let (weapon,_)=tempering_order(&mut world);
        let temper=recipe(&world,"temper-1");
        let order=Action::Make {recipe:temper,item:Some(weapon),patient:None,commission:Some(CommitmentId(0))};
        // A smith with nothing in their purse could not pay for the forge on their own account.
        let purse=std::mem::take(&mut world.players[ME.index()].wallet);world.players[OTHER.index()].wallet+=purse;
        let own=world.players[ME.index()].weapon.unwrap();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:Action::Make {recipe:temper,item:Some(own),patient:None,commission:None}}).action_failure,Some(Failure::InsufficientCol));
        let customer=world.players[OTHER.index()].wallet;
        work(&mut world,ME,order).unwrap();
        assert_eq!((world.items[weapon.index()].owner.clone(),world.items[weapon.index()].plus),(ItemOwner::Player(OTHER),1));
        assert_eq!((world.players[ME.index()].wallet,customer-world.players[OTHER.index()].wallet),(20,30),"the customer pays what was agreed and no more; the forge's ten came out of it");
        assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);
        assert!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().all(|duty|duty.status==OStatus::Met));
        // An order whose customer could not advance it leaves the smith where they were.
        let mut world=self::world(SMITHING,1000);
        std::sync::Arc::make_mut(&mut world.content).crafting.stations.iter_mut().find(|rule|rule.station==Station::Forge).unwrap().fee=Some(10);
        let (weapon,_)=tempering_order(&mut world);
        world.players[ME.index()].wallet=0;world.players[OTHER.index()].wallet=5;
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:Action::Make {recipe:temper,item:Some(weapon),patient:None,commission:Some(CommitmentId(0))}}).action_failure,Some(Failure::InsufficientCol));
    }

    #[test]
    fn someone_drunk_does_no_skilled_work() {
        let mut content=pack();
        let table=crate::life::larder::fixture::lay(&mut content);
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
        // Nobody decides anything, and nobody arrives holding anything that would have to end.
        world.queue.clear();
        for player in &mut world.players {player.conditions.clear();}
        follow(&mut world,ME,SMITHING,250);
        let hafts=recipe(&world,"hafts");world.learn_recipe(ME,hafts);
        world.add_stock(ME,Stock::Wood,8, Some(crate::ledger::Source::Birth)).unwrap();
        world.apply_condition(ME,table.drunk,1);
        let held=world.players[ME.index()].making.clone();
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(hafts)}).action_failure,Some(Failure::NotAllowedHere));
        assert_eq!(world.players[ME.index()].making,held,"nothing is spent on work that is not begun");
        // Sober again, the same hands do it.
        world.players[ME.index()].conditions.retain(|known|known.kind!=table.drunk);
        work(&mut world,ME,make(hafts)).unwrap();
        // What was begun sober and is finished drunk comes to nothing, and spends nothing.
        assert_eq!(world.apply(ME,Turn {acts:Vec::new(),action:make(hafts)}).action_failure,None);
        world.apply_condition(ME,table.drunk,1);
        let ends=world.players[ME.index()].activity.as_ref().unwrap().ends;world.time=ends;world.complete_episode(ME);
        assert_eq!((world.players[ME.index()].failures.last(),world.players[ME.index()].making.stocks[Stock::Wood.index()],world.players[ME.index()].making.parts[Part::Haft.index()]),(Some(&Failure::NotAllowedHere),4,2));
    }

    #[test]
    fn what_the_dead_left_standing_goes_to_their_heir_and_otherwise_spoils() {
        let mut world=world(MIXING,300);
        let ale=recipe(&world,"ale");
        world.add_graded(ME,GREENS,2,9, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Cask,2, Some(crate::ledger::Source::Birth)).unwrap();
        work(&mut world,ME,make(ale)).unwrap();work(&mut world,ME,make(ale)).unwrap();
        assert_eq!(world.batches.iter().map(|batch|batch.owner).collect::<Vec<_>>(),[ME,ME]);
        // With an heir named, the casks are the heir's to open.
        let mut left=world.clone();
        left.players[ME.index()].home.heir=Some(OTHER);left.players[ME.index()].life=Life::Dead {at:left.time,event:EventId(0)};
        left.batches_after_death(ME);
        assert_eq!(left.batches.iter().map(|batch|(batch.owner,batch.recipe)).collect::<Vec<_>>(),[(OTHER,ale),(OTHER,ale)]);
        left.validate_crafting().unwrap();
        // With nobody named they are nobody's, and stand for nothing.
        world.players[ME.index()].life=Life::Dead {at:world.time,event:EventId(0)};
        world.batches_after_death(ME);
        assert!(world.batches.is_empty());
        world.validate_crafting().unwrap();
    }

    #[test]
    fn a_quick_hand_finishes_sooner_and_a_long_reach_makes_better() {
        use a2_content::stats::{ModifierDef, ModifierKind};
        use a2_content::ConditionDef;
        let mut world=world(SMITHING,250);
        let spear=recipe(&world,"spear");
        let content=std::sync::Arc::make_mut(&mut world.content);
        for (name,stat) in [("quick",Stat::Speed(SMITHING)),("sure",Stat::Reach(SMITHING)),("fruitful",Stat::Yield(SMITHING))] {
            let id=ConditionId(u16::try_from(content.conditions.len()).unwrap());
            content.conditions.push(ConditionDef {id,name:name.into(),title:name.into(),slot:None,describe:String::new(),lasts_minutes:6000,graded:false,modifiers:vec![ModifierDef {stat,kind:ModifierKind::Scale,amount:if name=="fruitful" {1000}else{600},per_level:false}],in_a_fight:None,then:None});
        }
        let (quick,sure,fruitful)=(ConditionId(0),ConditionId(1),ConditionId(2));
        world.add_stock(ME,Stock::Metal,6, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(ME,Part::Haft,1, Some(crate::ledger::Source::Birth)).unwrap();world.add_stock(ME,Stock::Wood,4, Some(crate::ledger::Source::Birth)).unwrap();
        assert_eq!(world.start_make(ME,spear,None,None,None),Ok(90));
        world.apply_condition(ME,quick,1);
        assert_eq!(world.start_make(ME,spear,None,None,None),Ok(57),"ninety minutes at sixteen tenths the pace, rounded up");
        world.apply_condition(ME,sure,1);
        work(&mut world,ME,make(spear)).unwrap();
        assert_eq!(made_pieces(&world,SPEAR)[0].grade,3,"a proficiency of 250 that reaches as 400 does");
        world.apply_condition(ME,fruitful,1);
        let hafts=recipe(&world,"hafts");
        work(&mut world,ME,make(hafts)).unwrap();
        assert_eq!(world.players[ME.index()].making.parts[Part::Haft.index()],4,"twice as much comes of the same work");
    }
}
