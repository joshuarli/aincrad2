//! Gardens: plots that crops stand in while their owners are elsewhere. A crop is laid
//! down like a batch, ready on a day; what happens to it meanwhile is read from the one
//! weather of each day as the day turns, so nothing schedules a crop. Sowing, tending
//! and bringing in a harvest are the one verb `garden`.
//!
//! What came of a harvest is also counted as it leaves a pantry, so a reading can say
//! where the gardens' produce went: into a cook's pot, a brewer's vat, an apothecary's
//! remedy, a mouth raw, a shop, or another's hands. That count is kept for the reading
//! and no rule reads it.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::SimTime;
use a2_content::making::PLAIN;
use a2_content::runtime::SkillName;
use a2_content::stats::Stat;
use a2_content::{CropLoss, IngredientNeed, ItemKind, PlotDef, PlotHolder};
use a2_protocol::{CropStatus, Failure, GardenWork, PlotStatus};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::rng::{stream, RngTag};
use crate::state::Player;
use crate::World;

/// The most kinds of harvested produce one person's pantry is followed for at once.
pub const MAX_GROWN_KINDS:usize=8;
/// The most one harvest brings in: a structural bound well past any plot's beds.
const MAX_HARVEST:u16=999;

/// A crop standing in a plot: whose, what, when sown and ripe, when last tended, how well
/// it has been kept (permille) and how many dry days it has stood through untended.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Crop { pub owner:PlayerId, pub crop:CropId, pub sown:SimTime, pub ready:SimTime, pub tended:SimTime, pub care:u16, pub dry:u8 }

/// One plot of the pack: the crop in it, how many times it has been sown and when last.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PlotState { pub crop:Option<Crop>, pub sowings:u16, pub last_sown:Option<SimTime> }

/// How many of a kind in someone's pantry came of a harvest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Grown { pub player:PlayerId, pub kind:ItemKindId, pub qty:u16 }

/// Where produce that came of a harvest went when it left a pantry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum GardenUse { Cooked, Brewed, Remedy, Made }

/// What the world's gardens have come to, counted for the reading. `lost` and
/// `recovered` are by [`CropLoss`]: crops lost, and people who brought in a harvest after
/// losing their last crop to that.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct GardenTally {
    pub sown:u32, pub tended:u32, pub harvests:u32, pub produce:u32, pub lost:[u32;5], pub recovered:[u32;5],
    pub strays_spotted:u32, pub strays_taken:u32, pub strays_kept:u32, pub seed_saved:u32,
    pub cooked:u32, pub brewed:u32, pub remedies:u32, pub made:u32, pub eaten:u32, pub sold:u32,
    pub passed_to_cooks:u32, pub passed_to_mixers:u32, pub passed_to_others:u32,
}

/// What the world keeps of its gardens: one state for each plot of the pack, the produce
/// followed in pantries (ascending by person and kind), the people whose last crop was
/// lost (ascending), and the counts.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Gardens {
    pub plots:Vec<PlotState>, pub grown:Vec<Grown>, pub after_loss:Vec<(PlayerId,CropLoss)>, pub tally:GardenTally,
    /// What a making in hand is, while its ingredients are taken; nothing otherwise.
    #[serde(skip)] pub(crate) making:Option<GardenUse>,
}
impl Gardens {
    pub(crate) fn backing(&self)->u64 {crate::memory::vec_backing(&self.plots)+crate::memory::vec_backing(&self.grown)+crate::memory::vec_backing(&self.after_loss)}
}
/// One state for each plot of the pack, nothing standing.
pub(crate) fn gardens(content:&a2_content::Content)->Gardens {Gardens {plots:vec![PlotState::default();content.garden.plots.len()],..Default::default()}}

impl World {
    /// Whether someone may work a plot: a town allotment is anyone's, a dwelling's garden its
    /// tenants' and, where a guild holds the dwelling as its hall, its members'.
    pub(crate) fn plot_usable(&self,id:PlayerId,plot:&PlotDef)->bool {
        match plot.holder {
            PlotHolder::Town {..}|PlotHolder::Commons=>true,
            PlotHolder::Dwelling(dwelling)=>{
                let person=&self.players[id.index()];
                person.home.dwelling==Some(dwelling)||person.group.is_some_and(|member|self.groups[member.group.index()].guild.halls.contains(&dwelling))
            }
        }
    }
    /// What an allotment costs for one crop's growing; a garden of one's own costs nothing.
    fn plot_rent(plot:&PlotDef)->u32 {match plot.holder {PlotHolder::Town {rent}=>u32::from(rent),PlotHolder::Dwelling(_)|PlotHolder::Commons=>0}}
    /// Checks that a piece of garden work can be done now and says how long it takes.
    pub(crate) fn start_garden(&self,id:PlayerId,plot:PlotId,work:GardenWork)->Result<u32,Failure> {
        self.check_garden(id,plot,work)?;
        let rules=&self.content.garden;
        Ok(u32::from(match work {GardenWork::Sow {..}=>rules.sow_minutes,GardenWork::Tend=>rules.tend_minutes,GardenWork::Harvest=>rules.harvest_minutes}))
    }
    fn check_garden(&self,id:PlayerId,plot:PlotId,work:GardenWork)->Result<(),Failure> {
        let def=self.content.garden.plots.get(plot.index()).ok_or(Failure::InvalidParams)?;
        let person=&self.players[id.index()];
        if person.body.location!=def.location {return Err(Failure::NotAtLocation);}
        let standing=self.garden.plots[plot.index()].crop;
        match work {
            GardenWork::Sow {seed}=>{
                let crop=self.content.crop_of_seed(seed).ok_or(Failure::InvalidParams)?;
                if !self.plot_usable(id,def) {return Err(Failure::NotAllowedHere);}
                if standing.is_some() {return Err(Failure::TargetUnavailable);}
                // Nothing is sown out of its seasons.
                if self.content.sown_share(crop,self.time.day())==0 {return Err(Failure::NotAllowedHere);}
                if person.inventory.get(&seed).copied().unwrap_or(0)==0 {return Err(Failure::MissingItems);}
                if person.wallet<Self::plot_rent(def) {return Err(Failure::InsufficientCol);}
            }
            GardenWork::Tend=>{if standing.is_none_or(|crop|crop.owner!=id) {return Err(Failure::TargetUnavailable);}}
            GardenWork::Harvest=>{
                let crop=standing.filter(|crop|crop.owner==id).ok_or(Failure::TargetUnavailable)?;
                if self.time<crop.ready {return Err(Failure::NotAllowedHere);}
                // What is brought in has somewhere to go before anything is pulled: room for the
                // crop and for what may have come up among it.
                if person.larder.pantry.len()+2>crate::life::MAX_PANTRY {return Err(Failure::NoRoom);}
            }
        }
        Ok(())
    }
    /// Does the garden work at its end. Everything is checked again first, so work that can
    /// no longer be done changes nothing.
    pub(crate) fn complete_garden(&mut self,id:PlayerId,plot:PlotId,work:GardenWork,minutes:u32)->Result<(),Failure> {
        self.check_garden(id,plot,work)?;
        let gain=u16::try_from(mul_div(i64::from(self.content.garden.skill_gain),i64::from(minutes),60).clamp(0,1000)).expect("bounded gain");
        match work {
            GardenWork::Sow {seed}=>self.sow(id,plot,seed)?,
            GardenWork::Tend=>{
                let crop=self.garden.plots[plot.index()].crop.as_mut().expect("checked");
                crop.tended=self.time;crop.dry=0;crop.care=crop.care.saturating_add(self.content.garden.neglect.max(1).saturating_mul(2)).min(1000);
                self.garden.tally.tended+=1;
                // An hour among the beds is the gardener's pastime as well as their work.
                if let Some(pastime)=self.content.pastimes.iter().find(|pastime|pastime.needs==Some(a2_content::PastimeNeed::Feature(a2_content::DwellingFeature::Garden))).map(|pastime|pastime.id) {self.count_pastime(id,pastime,minutes);}
            }
            GardenWork::Harvest=>self.harvest(id,plot)?,
        }
        self.grow_skill(id,SkillName::Gardening,gain,crate::tuning_trace::SkillLearningSource::Gardening,Some(minutes));
        Ok(())
    }
    fn sow(&mut self,id:PlayerId,plot:PlotId,seed:ItemKindId)->Result<(),Failure> {
        let content=std::sync::Arc::clone(&self.content);
        let crop=content.crop_of_seed(seed).expect("checked");
        let rent=Self::plot_rent(&content.garden.plots[plot.index()]);
        if rent>0 {self.pay_sink(id,rent,crate::ledger::MoneySink::Rent)?;}
        self.consume(id,seed,1,Some(crate::ledger::Loss::Used))?;
        let ready=SimTime(self.time.0.checked_add(u32::from(crop.days)*1440).expect("time fits"));
        let state=&mut self.garden.plots[plot.index()];
        state.crop=Some(Crop {owner:id,crop:crop.id,sown:self.time,ready,tended:self.time,care:1000,dry:0});
        state.sowings=state.sowings.saturating_add(1);state.last_sown=Some(self.time);
        self.garden.tally.sown+=1;
        Ok(())
    }
    /// What a ripe crop gives its owner: so many of its produce at a grade, as the soil, the
    /// season it was sown in, the care it had and the owner's gardening make it; seed back
    /// from a good one; and, by the crop's stray chance, some of it the look-alike that
    /// came up among it, known for what it is or taken for the crop.
    fn harvest(&mut self,id:PlayerId,plot:PlotId)->Result<(),Failure> {
        let content=std::sync::Arc::clone(&self.content);
        let rules=&content.garden;
        let state=self.garden.plots[plot.index()];
        let crop=state.crop.expect("checked");
        let (def,place)=(&content.garden.crops[crop.crop.index()],&content.garden.plots[plot.index()]);
        let soil=&rules.soils[place.soil.index()];
        let reach=self.reach(id,SkillName::Gardening);
        let season=i64::from(content.sown_share(def,crop.sown.day()).max(1));
        let written=i64::from(def.per_bed)*i64::from(place.area);
        let shares=mul_div(mul_div(mul_div(written,i64::from(soil.yield_share),1000),season,1000),i64::from(crop.care),1000);
        let count=u16::try_from(mul_div(shares,1000+i64::from(reach)/2,1000).clamp(1,i64::from(MAX_HARVEST))).expect("clamped");
        let grade=(i32::from(PLAIN)+i32::from(soil.grade)+i32::from(crop.care>=rules.care_grade)+i32::from(reach>=500)+i32::from(reach>=900)).clamp(1,5);
        let grade=u8::try_from(grade).expect("clamped grade");
        let mut rng=stream(self.seed,RngTag::Garden,u64::from(plot.0)<<32|u64::from(id.0),u64::from(self.time.0));
        let strayed=def.stray.as_ref().filter(|stray|rng.range(0,1000)<u32::from(stray.chance));
        let stray_count=strayed.map_or(0,|_|(count/4).max(1).min(count.saturating_sub(1)));
        let crop_count=count-stray_count;
        self.garden.plots[plot.index()].crop=None;
        if crop_count>0 {self.add_graded(id,def.item,grade,crop_count,Some(crate::ledger::Source::Found))?;self.add_grown(id,def.item,crop_count);}
        if let Some(stray)=strayed.filter(|_|stray_count>0) {self.stray_comes_up(id,stray.item,grade,stray_count,place.location);}
        if grade>=rules.seed_back_grade&&rules.seed_back>0 {
            let held=self.players[id.index()].inventory.entry(def.seed).or_default();*held=held.saturating_add(u16::from(rules.seed_back));
            self.ledger.item_source(def.seed,crate::ledger::Source::Found,u64::from(rules.seed_back));
            self.garden.tally.seed_saved+=u32::from(rules.seed_back);
        }
        let tally=&mut self.garden.tally;tally.harvests+=1;tally.produce+=u32::from(crop_count);
        if let Ok(at)=self.garden.after_loss.binary_search_by_key(&id,|(who,_)|*who) {let (_,cause)=self.garden.after_loss.remove(at);self.garden.tally.recovered[cause as usize]+=1;}
        self.record(Receipt::CropHarvested {gardener:id,produce:def.item,count:i32::from(crop_count)},place.location);
        Ok(())
    }
    /// A look-alike came up among a crop. Someone who knows it, or whose gardening and eye
    /// are a match for it, pulls it, and keeps it only if it is the makings of a remedy;
    /// anyone else brings it in with the crop and holds it to be what it looks like.
    fn stray_comes_up(&mut self,id:PlayerId,double:ItemKindId,grade:u8,qty:u16,at:LocationId) {
        let Some(difficulty)=self.double_of(double).map(|def|def.difficulty) else {return;};
        let (reach,notice)=(self.reach(id,SkillName::Gardening),self.stat(id,Stat::Notice,0));
        if self.knows_harm(id,double)||i32::from(reach)+notice>=i32::from(difficulty) {
            self.garden.tally.strays_spotted+=1;
            self.record(Receipt::LookAlikeSpotted {finder:id,ingredient_kind:double},at);
            self.learn_harm(id,double);
            let medicine=self.content.recipes.iter().any(|recipe|!self.content.made_to_swallow(recipe.id)&&recipe.ingredients.iter().any(|(need,_)|*need==IngredientNeed::Item(double)));
            if medicine&&self.add_graded(id,double,grade,qty,Some(crate::ledger::Source::Found)).is_ok() {self.garden.tally.strays_kept+=u32::from(qty);}
        } else if self.add_graded(id,double,grade,qty,Some(crate::ledger::Source::Found)).is_ok() {
            self.garden.tally.strays_taken+=1;
            self.players[id.index()].larder.countryside.tally.mistakes+=1;
            self.record(Receipt::LookAlikeTaken {finder:id,ingredient_kind:double},at);
            self.take_for_harmless(id,double);
        }
    }

    /// The day turns over every plot: what the day's weather does to each crop standing,
    /// how it fares untended, and whether it is still its owner's to keep.
    pub(crate) fn day_garden(&mut self) {
        if self.garden.plots.is_empty() {return;}
        let content=std::sync::Arc::clone(&self.content);
        let rules=&content.garden;
        let weather=self.weather;
        let (dry,wet,blight,frost)=(rules.dry.contains(&weather),rules.wet.contains(&weather),rules.blight.contains(&weather),rules.frost.contains(&weather));
        let today=self.time.day();
        for index in 0..self.garden.plots.len() {
            let Some(mut crop)=self.garden.plots[index].crop else {continue;};
            let (def,place)=(&content.garden.crops[crop.crop.index()],&content.garden.plots[index]);
            let soil=&rules.soils[place.soil.index()];
            let alive=self.players[crop.owner.index()].is_alive();
            let lost=if !alive||!self.plot_usable(crop.owner,place) {Some(CropLoss::Lost)}
                else if frost&&!def.hardy {Some(CropLoss::Frost)}
                else {
                    if wet {crop.dry=0;} else if dry {crop.dry=crop.dry.saturating_add(1);}
                    let untended=today.saturating_sub(crop.tended.day());
                    if untended>u32::from(rules.tend_every) {crop.care=crop.care.saturating_sub(rules.neglect);}
                    let over=self.time>crop.ready&&today.saturating_sub(crop.ready.day())>u32::from(rules.ripe_days);
                    let reach=i64::from(self.reach(crop.owner,SkillName::Gardening));
                    // Poor care lays a crop open to blight; a gardener's reach keeps half of it off.
                    let chance=mul_div(mul_div(i64::from(def.blight),2000-i64::from(crop.care),1000),1000-reach/2,1000);
                    let mut rng=stream(self.seed,RngTag::Garden,u64::from(u32::try_from(index).expect("plots fit"))<<32|0xFFFF_FFFF,u64::from(today));
                    if crop.dry>def.thirst.saturating_add(soil.holds) {Some(CropLoss::Drought)}
                    else if crop.care<rules.lost_below||over {Some(CropLoss::Neglect)}
                    else if blight&&i64::from(rng.range(0,1000))<chance {Some(CropLoss::Blight)}
                    else {None}
                };
            match lost {
                Some(cause)=>self.crop_lost(index,crop,cause),
                None=>self.garden.plots[index].crop=Some(crop),
            }
        }
    }
    fn crop_lost(&mut self,index:usize,crop:Crop,cause:CropLoss) {
        self.garden.plots[index].crop=None;
        self.garden.tally.lost[cause as usize]+=1;
        if !self.players[crop.owner.index()].is_alive() {return;}
        match self.garden.after_loss.binary_search_by_key(&crop.owner,|(who,_)|*who) {Ok(at)=>self.garden.after_loss[at].1=cause,Err(at)=>self.garden.after_loss.insert(at,(crop.owner,cause))}
        let (produce,at)=(self.content.garden.crops[crop.crop.index()].item,self.content.garden.plots[index].location);
        self.record(Receipt::CropLost {gardener:crop.owner,produce,cause:i32::from(cause as u8)},at);
    }
    /// What someone who has died had standing goes to the heir they named, where it is the
    /// heir's to work, and is otherwise lost as the day turns; what of their pantry was
    /// followed is forgotten.
    pub(crate) fn death_garden(&mut self,dead:PlayerId) {
        let heir=self.players[dead.index()].home.heir.filter(|heir|self.players[heir.index()].is_alive());
        for index in 0..self.garden.plots.len() {
            let Some(crop)=self.garden.plots[index].crop.filter(|crop|crop.owner==dead) else {continue;};
            let kept=heir.filter(|heir|self.plot_usable(*heir,&self.content.garden.plots[index]));
            match kept {Some(heir)=>{if let Some(crop)=self.garden.plots[index].crop.as_mut() {crop.owner=heir;}},None=>self.crop_lost(index,crop,CropLoss::Lost)}
        }
        self.garden.grown.retain(|held|held.player!=dead);
        self.garden.after_loss.retain(|(who,_)|*who!=dead);
    }
    /// The plots someone may work: their home's, their guild's halls', each one their crop
    /// stands in, and the allotments where they stand. Ascending by plot.
    pub(crate) fn observe_plots(&self,player:&Player)->Vec<PlotStatus> {
        // What is open to them here, what goes with their home and their guild's halls, and wherever a crop of theirs stands.
        let fixtures=self.fixtures();
        let homes=player.home.dwelling.iter().chain(player.group.iter().flat_map(|member|&self.groups[member.group.index()].guild.halls));
        let mut plots:Vec<PlotId>=fixtures.commons[player.body.location.index()].iter().chain(homes.flat_map(|home|&fixtures.gardens[home.index()])).copied().collect();
        plots.extend(self.garden.plots.iter().zip(&self.content.garden.plots).filter(|(state,_)|state.crop.is_some_and(|crop|crop.owner==player.id)).map(|(_,plot)|plot.id));
        plots.sort_unstable();plots.dedup();
        plots.into_iter().map(|id|&self.content.garden.plots[id.index()]).map(|plot|{
            let rent=match plot.holder {PlotHolder::Town {rent}=>rent,PlotHolder::Dwelling(_)|PlotHolder::Commons=>0};
            let crop=self.garden.plots[plot.id.index()].crop.map(|crop|CropStatus {crop:crop.crop,owner:crop.owner,sown:crop.sown,ready:crop.ready,tended:crop.tended,care:a2_base::Permille::new(i32::from(crop.care))});
            PlotStatus {plot:plot.id,at:plot.location,area:plot.area,soil:plot.soil,rent,crop}
        }).collect()
    }

    // ── What came of a harvest, followed for the reading ─────────────────────

    fn grown_at(&self,id:PlayerId,kind:ItemKindId)->Result<usize,usize> {self.garden.grown.binary_search_by_key(&(id,kind),|held|(held.player,held.kind))}
    /// How many of a kind in someone's pantry came of a harvest.
    pub(crate) fn grown_of(&self,id:PlayerId,kind:ItemKindId)->u16 {self.grown_at(id,kind).map_or(0,|at|self.garden.grown[at].qty)}
    fn add_grown(&mut self,id:PlayerId,kind:ItemKindId,qty:u16) {
        match self.grown_at(id,kind) {
            Ok(at)=>self.garden.grown[at].qty=self.garden.grown[at].qty.saturating_add(qty),
            Err(at) if self.garden.grown.iter().filter(|held|held.player==id).count()<MAX_GROWN_KINDS=>self.garden.grown.insert(at,Grown {player:id,kind,qty}),
            Err(_)=>{},
        }
        self.clamp_grown(id,kind);
    }
    /// How many of `qty` of a kind taken from someone's pantry would be of what they grew:
    /// what is of no harvest goes first, as it does for followed lots.
    pub(crate) fn grown_cut(&self,id:PlayerId,kind:ItemKindId,qty:u16)->u16 {
        let grown=self.grown_of(id,kind);
        if grown==0 {return 0;}
        let held:u32=self.players[id.index()].larder.pantry.iter().filter(|stack|stack.kind==kind).map(|stack|u32::from(stack.qty)).sum();
        let plain=held.saturating_sub(u32::from(grown));
        u16::try_from(u32::from(qty).saturating_sub(plain).min(u32::from(grown))).expect("bounded by what was grown")
    }
    /// Keeps what is followed of a kind to what the pantry holds of it, and returns how much
    /// that let go.
    fn clamp_grown(&mut self,id:PlayerId,kind:ItemKindId)->u16 {
        let Ok(at)=self.grown_at(id,kind) else {return 0;};
        let held:u32=self.players[id.index()].larder.pantry.iter().filter(|stack|stack.kind==kind).map(|stack|u32::from(stack.qty)).sum();
        let kept=u16::try_from(u32::from(self.garden.grown[at].qty).min(held)).expect("bounded by what was followed");
        let gone=self.garden.grown[at].qty-kept;
        if kept==0 {self.garden.grown.remove(at);} else {self.garden.grown[at].qty=kept;}
        gone
    }
    /// Something left someone's pantry: what of it they grew is counted by where it went.
    pub(crate) fn grown_taken(&mut self,id:PlayerId,kind:ItemKindId,loss:Option<crate::ledger::Loss>) {
        let gone=u32::from(self.clamp_grown(id,kind));
        if gone==0 {return;}
        let making=self.garden.making;let tally=&mut self.garden.tally;
        match (loss,making) {
            (Some(crate::ledger::Loss::Recipe),Some(GardenUse::Cooked))=>tally.cooked+=gone,
            (Some(crate::ledger::Loss::Recipe),Some(GardenUse::Brewed))=>tally.brewed+=gone,
            (Some(crate::ledger::Loss::Recipe),Some(GardenUse::Remedy))=>tally.remedies+=gone,
            (Some(crate::ledger::Loss::Recipe),_)=>tally.made+=gone,
            (Some(crate::ledger::Loss::Eaten),_)=>tally.eaten+=gone,
            (Some(crate::ledger::Loss::Sold),_)=>tally.sold+=gone,
            _=>{},
        }
    }
    /// What a recipe makes, as the reading counts produce that goes into it.
    pub(crate) fn garden_use(&self,recipe:RecipeId)->GardenUse {
        match self.content.output(&self.content.recipes[recipe.index()]) {
            Some(a2_content::making::Output::Graded(kind)|a2_content::making::Output::Unique(kind))=>match self.content.items[kind.index()].kind {ItemKind::Food=>GardenUse::Cooked,ItemKind::Drink=>GardenUse::Brewed,ItemKind::Consumable=>GardenUse::Remedy,_=>GardenUse::Made},
            _=>GardenUse::Made,
        }
    }
    /// Produce that came of a harvest passed from one person to another: it is the
    /// taker's now, and counted by who they are: a cook, a mixer of drinks and remedies, or neither.
    pub(crate) fn grown_passed(&mut self,from:PlayerId,to:PlayerId,kind:ItemKindId,qty:u16) {
        if qty==0||from==to {return;}
        self.add_grown(to,kind,qty);
        let slotted=|name:SkillName|self.content.runtime.skill(name).is_some_and(|skill|self.players[to.index()].slots.contains(&Some(skill)));
        let tally=&mut self.garden.tally;
        if slotted(SkillName::Cooking) {tally.passed_to_cooks+=u32::from(qty);} else if slotted(SkillName::Mixing) {tally.passed_to_mixers+=u32::from(qty);} else {tally.passed_to_others+=u32::from(qty);}
    }

    pub(crate) fn validate_garden_state(&self)->Result<(),String> {
        let plots=&self.content.garden.plots;
        if self.garden.plots.len()!=plots.len() {return Err("garden plots violated".into());}
        for state in &self.garden.plots {
            if let Some(crop)=state.crop && (crop.owner.index()>=self.players.len()||crop.crop.index()>=self.content.garden.crops.len()||crop.sown>crop.ready||crop.tended<crop.sown||crop.care>1000||crop.sown>self.time) {return Err("a crop violated".into());}
        }
        if self.garden.grown.windows(2).any(|pair|(pair[0].player,pair[0].kind)>=(pair[1].player,pair[1].kind))||self.garden.grown.iter().any(|held|held.qty==0||held.player.index()>=self.players.len()) {return Err("grown produce violated".into());}
        for held in &self.garden.grown {
            let pantry:u32=self.players[held.player.index()].larder.pantry.iter().filter(|stack|stack.kind==held.kind).map(|stack|u32::from(stack.qty)).sum();
            if u32::from(held.qty)>pantry {return Err("grown produce exceeds the pantry".into());}
        }
        if self.garden.after_loss.windows(2).any(|pair|pair[0].0>=pair[1].0) {return Err("garden losses violated".into());}
        Ok(())
    }
}

#[cfg(test)]
mod tests;
