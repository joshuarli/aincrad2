//! Gardens: the one block of rules, the kinds of ground, what is sown, and the plots a
//! crop can stand in. Whether everything named is what it must be is held by the pack's
//! own garden check once every table is full.
use super::*;
use a2_content::{CropDef, GardenDef, PlotDef, PlotHolder, Season, SoilDef, StrayDef};

/// The categories with dense ids of their own.
pub(super) const NAMED:&[&str]=&["soil","crop","plot"];
/// The one block of rules, written under this name.
const RULES:&str="rules";

const GARDEN:&[Field]=&[req("sow-minutes",W),req("tend-minutes",W),req("harvest-minutes",W),req("tend-every",W),req("neglect",W),req("lost-below",W),req("ripe-days",W),
    many("dry",T),many("wet",T),many("blight",T),many("frost",T),req("seed-back-grade",W),req("seed-back",W),req("care-grade",W),req("skill-gain",W),req("urgency",W),
    many("season",T).with(&[("from",Is::Whole,true)])];
const SOIL:&[Field]=&[req("yield",W),req("grade",W),req("holds",W)];
const CROP:&[Field]=&[req("seed",T),req("days",W),req("yield",W),many("season",T).with(&[("yield",Is::Whole,true)]),opt("hardy",F),req("thirst",W),req("blight",W),opt("stray",T).with(&[("chance",Is::Whole,true)])];
const PLOT:&[Field]=&[opt("dwelling",T),opt("location",T),opt("rent",W),opt("commons",F),req("area",W),req("soil",T)];

pub(super) fn owns(category:&str)->bool {NAMED.contains(&category)||category=="garden"}
pub(super) fn shape(category:&str)->Option<&'static [Field]> {Some(match category {"garden"=>GARDEN,"soil"=>SOIL,"crop"=>CROP,"plot"=>PLOT,_=>return None})}

pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    let source=d.source;
    let weathers=|field:&str|d.all(field).map(|node|d.listed("weather",value(node,0),Weather::parse)).collect::<Result<Vec<_>>>();
    match source.category() {
        "garden"=>{
            if name!=RULES||!pack.garden.seasons.is_empty() {return Err(source.error("a pack has one garden block, named rules"));}
            let mut seasons=d.all("season").map(|node|Ok((d.need::<u16>(node,"from")?,d.listed("season",value(node,0),Season::parse)?))).collect::<Result<Vec<_>>>()?;
            seasons.sort_unstable();
            let (soils,crops,plots)=(std::mem::take(&mut pack.garden.soils),std::mem::take(&mut pack.garden.crops),std::mem::take(&mut pack.garden.plots));
            pack.garden=GardenDef {sow_minutes:d.whole("sow-minutes")?,tend_minutes:d.whole("tend-minutes")?,harvest_minutes:d.whole("harvest-minutes")?,tend_every:d.whole("tend-every")?,neglect:d.whole("neglect")?,lost_below:d.whole("lost-below")?,ripe_days:d.whole("ripe-days")?,
                dry:weathers("dry")?,wet:weathers("wet")?,blight:weathers("blight")?,frost:weathers("frost")?,seed_back_grade:d.whole("seed-back-grade")?,seed_back:d.whole("seed-back")?,care_grade:d.whole("care-grade")?,skill_gain:d.whole("skill-gain")?,urgency:d.whole("urgency")?,
                seasons,soils,crops,plots};
            if pack.garden.seasons.is_empty() {return Err(source.error("the garden rules name the seasons"));}
        }
        "soil"=>pack.garden.soils.push(SoilDef {id:SoilId(d.own()?),name:name.into(),yield_share:d.whole("yield")?,grade:d.whole("grade")?,holds:d.whole("holds")?}),
        "crop"=>{
            let seasons=d.all("season").map(|node|Ok((d.listed("season",value(node,0),Season::parse)?,d.need::<u16>(node,"yield")?))).collect::<Result<Vec<_>>>()?;
            let stray=d.one("stray").map(|node|Ok::<_,Error>(StrayDef {item:d.item(value(node,0))?,chance:d.need(node,"chance")?})).transpose()?;
            pack.garden.crops.push(CropDef {id:CropId(d.own()?),item:d.item(name)?,seed:d.item(&d.text("seed"))?,days:d.whole("days")?,per_bed:d.whole("yield")?,seasons,hardy:d.flag("hardy"),thirst:d.whole("thirst")?,blight:d.whole("blight")?,stray});
        }
        "plot"=>{
            let (dwelling,location,rent)=(d.opt_text("dwelling"),d.opt_text("location"),d.opt_whole::<u16>("rent")?);
            let commons=d.flag("commons");
            let holder=match (dwelling,location.as_ref(),rent,commons) {
                (Some(dwelling),None,None,false)=>PlotHolder::Dwelling(DwellingId(d.id("dwelling",&dwelling)?)),
                (None,Some(_),Some(rent),false)=>PlotHolder::Town {rent},
                (None,Some(_),None,true)=>PlotHolder::Commons,
                _=>return Err(source.error("a plot is a dwelling garden, a town allotment with rent, or common ground at a location")),
            };
            let location=match holder {PlotHolder::Dwelling(_)=>None,PlotHolder::Town {..}|PlotHolder::Commons=>Some(d.location("location")?)};
            pack.garden.plots.push(PlotDef {id:PlotId(d.own()?),name:name.into(),location:location.unwrap_or(LocationId(u16::MAX)),holder,area:d.whole("area")?,soil:SoilId(d.id("soil",&d.text("soil"))?)});
        }
        _=>unreachable!("garden owns only its own categories"),
    }
    Ok(())
}

/// A dwelling's garden stands where the dwelling does, which is known only once every
/// dwelling has been read.
pub(super) fn settle(pack:&mut Content) {
    for plot in &mut pack.garden.plots {
        if let PlotHolder::Dwelling(dwelling)=plot.holder && let Some(def)=pack.dwellings.get(dwelling.index()) {plot.location=def.location;}
    }
}
