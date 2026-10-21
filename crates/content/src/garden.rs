//! Gardens: the rules a crop grows by, the kinds of ground, what is sown and where it
//! can stand. A crop is named for what it yields; a plot is a dwelling's garden, a town's
//! allotment, or a piece of common ground, with an area in beds and a soil.

use a2_base::ids::*;
use a2_base::Weather;
use serde::{Deserialize, Serialize};
use crate::{Content, ItemKind, DAYS_PER_YEAR};

spelled!(
    /// The four seasons of the year, each beginning on a day of the year the rules name.
    Season { Winter => "winter", Spring => "spring", Summer => "summer", Autumn => "autumn" }
);

spelled!(
    /// Why a crop came to nothing.
    CropLoss { Frost => "frost", Drought => "drought", Neglect => "neglect", Blight => "blight", Lost => "lost" }
);

impl CropLoss {
    /// What a crop was lost to, as a sentence says it.
    pub const fn words(self)->&'static str {match self {Self::Frost=>"frost",Self::Drought=>"drought",Self::Neglect=>"neglect",Self::Blight=>"blight",Self::Lost=>"the loss of the plot"}}
}

/// What every garden grows by. `tend_every` is how many days a crop goes without tending
/// before it suffers for it, after which it loses `neglect` of its care (permille) each
/// day; below `lost_below` it is lost. A ripe crop stands `ripe_days` before it goes over.
/// Of the weathers, `dry` adds a day of thirst, `wet` quenches it, `blight` may blight a
/// crop and `frost` kills one that is not hardy. A harvest at `seed_back_grade` or better
/// gives `seed_back` seeds back; care at `care_grade` or more makes it a grade better.
/// `urgency` is what an hour in the garden weighs in a day's choices.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct GardenDef {
    pub sow_minutes:u16, pub tend_minutes:u16, pub harvest_minutes:u16,
    pub tend_every:u8, pub neglect:u16, pub lost_below:u16, pub ripe_days:u8,
    pub dry:Vec<Weather>, pub wet:Vec<Weather>, pub blight:Vec<Weather>, pub frost:Vec<Weather>,
    pub seed_back_grade:u8, pub seed_back:u8, pub care_grade:u16, pub skill_gain:u16, pub urgency:u16,
    /// The day of the year each season begins, ascending by day. Empty in a pack with no gardens.
    pub seasons:Vec<(u16,Season)>,
    pub soils:Vec<SoilDef>,
    pub crops:Vec<CropDef>,
    pub plots:Vec<PlotDef>,
}

/// A kind of ground: what share of a crop it bears (permille), how it shifts the grade of
/// what grows in it, and how many more dry days it holds water through.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SoilDef { pub id:SoilId, pub name:String, pub yield_share:u16, pub grade:i8, pub holds:u8 }

/// Something sown and grown, named for the item it yields. `per_bed` is what one bed of
/// it bears at full care; `seasons` the seasons it may be sown in, each with the share of
/// that it bears when sown then (permille). A crop that is not `hardy` dies on a frost day.
/// `thirst` is the dry days it bears untended; `blight` its chance (permille) of blight on
/// a blight day at middling care. `stray` is what can come up in its place.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CropDef { pub id:CropId, pub item:ItemKindId, pub seed:ItemKindId, pub days:u8, pub per_bed:u8, pub seasons:Vec<(Season,u16)>, pub hardy:bool, pub thirst:u8, pub blight:u16, pub stray:Option<StrayDef> }

/// A look-alike double of a countryside find that comes up among a crop: `chance`
/// (permille) that a harvest has some of it. Whether it is known for what it is is
/// the double's own difficulty, read as the countryside reads it.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StrayDef { pub item:ItemKindId, pub chance:u16 }

/// Whose ground a plot is: a dwelling's garden, worked by its household or guild; a town
/// allotment, open to anyone for `rent` col per crop; or common ground open to anyone at
/// its location without rent.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PlotHolder { Dwelling(DwellingId), Town { rent:u16 }, Commons }

/// A bed of ground a crop can stand in: where, whose, how many beds and what soil.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PlotDef { pub id:PlotId, pub name:String, pub location:LocationId, pub holder:PlotHolder, pub area:u8, pub soil:SoilId }

/// The most beds one plot has.
pub const MAX_PLOT_AREA:u8=8;

impl Content {
    /// The season a day of the run falls in, by the day of the year; none in a pack with no gardens.
    pub fn season(&self,day:u32)->Option<Season> {
        let seasons=&self.garden.seasons;
        let of_year=u16::try_from(day%DAYS_PER_YEAR).expect("a day of the year fits");
        seasons.iter().rev().find(|(from,_)|*from<=of_year).or_else(||seasons.last()).map(|(_,season)|*season)
    }
    /// The crop a seed is sown for.
    pub fn crop_of_seed(&self,seed:ItemKindId)->Option<&CropDef> {self.garden.crops.iter().find(|crop|crop.seed==seed)}
    /// The garden of a dwelling, if it has one.
    pub fn plot_of_dwelling(&self,dwelling:DwellingId)->Option<&PlotDef> {self.garden.plots.iter().find(|plot|plot.holder==PlotHolder::Dwelling(dwelling))}
    /// What sowing a crop now bears of its full yield, permille: nothing out of its seasons.
    pub fn sown_share(&self,crop:&CropDef,day:u32)->u16 {
        self.season(day).and_then(|season|crop.seasons.iter().find(|(sown,_)|*sown==season)).map_or(0,|(_,share)|*share)
    }

    /// Holds the gardens to themselves: every reference in range, every crop sown from a
    /// seed of its own and yielding an ingredient, every stray a look-alike double, every
    /// garden dwelling with one plot and every plot of a dwelling on a dwelling with a garden.
    pub fn validate_garden(&self)->Result<(),String> {
        let garden=&self.garden;
        // A pack that grows nothing has no gardens to hold to anything: its garden dwellings are for the pastime alone.
        if garden.crops.is_empty()&&garden.plots.is_empty()&&garden.soils.is_empty() {return Ok(());}
        if garden.seasons.len()!=Season::ALL.len()||garden.seasons.windows(2).any(|pair|pair[0].0>=pair[1].0)||garden.seasons.iter().any(|(from,_)|u32::from(*from)>=DAYS_PER_YEAR)
            ||Season::ALL.iter().any(|season|!garden.seasons.iter().any(|(_,held)|held==season)) {return Err("the garden rules name each season once, on ascending days of the year".into());}
        if garden.tend_every==0||garden.ripe_days==0||garden.neglect>1000||garden.lost_below>1000||garden.care_grade>1000||!(1..=5).contains(&garden.seed_back_grade)||garden.sow_minutes==0||garden.tend_minutes==0||garden.harvest_minutes==0 {return Err("invalid garden rules".into());}
        for (index,soil) in garden.soils.iter().enumerate() {if soil.id.index()!=index||soil.yield_share==0||soil.yield_share>2000 {return Err(format!("soil {} is invalid",soil.name));}}
        let mut seeds=std::collections::BTreeSet::new();let mut yields=std::collections::BTreeSet::new();
        for (index,crop) in garden.crops.iter().enumerate() {
            let name=self.items.get(crop.item.index()).map_or("?",|item|item.name.as_str());
            if crop.id.index()!=index||crop.days==0||crop.per_bed==0||crop.blight>1000||crop.seasons.is_empty()||crop.seasons.iter().any(|(_,share)|*share==0||*share>1000) {return Err(format!("crop {name} is invalid"));}
            if crop.seasons.iter().enumerate().any(|(at,(season,_))|crop.seasons[..at].iter().any(|(other,_)|other==season)) {return Err(format!("crop {name} names a season twice"));}
            if self.items.get(crop.seed.index()).is_none_or(|item|item.kind!=ItemKind::Seed)||!seeds.insert(crop.seed) {return Err(format!("crop {name} is sown from a seed of its own"));}
            if !self.ingredients.iter().any(|ingredient|ingredient.item==crop.item)||!yields.insert(crop.item) {return Err(format!("crop {name} yields an ingredient, and no other crop yields it"));}
            if let Some(stray)=&crop.stray {
                if stray.chance>1000||!self.countryside.finds.iter().any(|find|find.lookalike.as_ref().is_some_and(|double|double.item==stray.item)) {return Err(format!("crop {name}: a stray is a look-alike double of a countryside find"));}
            }
        }
        for item in self.items.iter().filter(|item|item.kind==ItemKind::Seed) {if !seeds.contains(&item.id) {return Err(format!("seed {} sows no crop",item.name));}}
        for ingredient in self.ingredients.iter().filter(|ingredient|ingredient.from==crate::Origin::Garden) {if !yields.contains(&ingredient.item)&&!garden.crops.iter().any(|crop|crop.stray.as_ref().is_some_and(|stray|stray.item==ingredient.item)) {return Err(format!("{} is grown in a garden but no crop yields or carries it",self.items[ingredient.item.index()].name));}}
        let mut gardens=std::collections::BTreeSet::new();
        for (index,plot) in garden.plots.iter().enumerate() {
            if plot.id.index()!=index||plot.location.index()>=self.locations.len()||plot.soil.index()>=garden.soils.len()||plot.area==0||plot.area>MAX_PLOT_AREA {return Err(format!("plot {} is invalid",plot.name));}
            match plot.holder {
                PlotHolder::Dwelling(dwelling)=>{
                    let def=self.dwellings.get(dwelling.index()).ok_or_else(||format!("plot {} names no dwelling",plot.name))?;
                    if def.location!=plot.location||!def.features.contains(&crate::DwellingFeature::Garden)||!gardens.insert(dwelling) {return Err(format!("plot {} is the one garden of a dwelling with a garden, where it stands",plot.name));}
                }
                PlotHolder::Town {rent}=>if self.town(plot.location).is_none()||rent==0 {return Err(format!("allotment {} must name a town and charge rent",plot.name));},
                PlotHolder::Commons=>{},
            }
        }
        for dwelling in self.dwellings.iter().filter(|dwelling|dwelling.features.contains(&crate::DwellingFeature::Garden)) {if !gardens.contains(&dwelling.id) {return Err(format!("dwelling {} has a garden and no plot",dwelling.name));}}
        Ok(())
    }
}
