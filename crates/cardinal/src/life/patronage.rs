//! A house's dealings beyond its menu: the one block of rules they run by.
use super::*;
use a2_content::PatronageDef;

/// The one block of rules, written under this name.
const RULES:&str="rules";

const PATRONAGE:&[Field]=&[req("want-days",W),req("want-markup",W),req("alms-below",W),req("alms-wait",W),req("out-of-season",W)];

pub(super) fn owns(category:&str)->bool {category=="patronage"}
pub(super) fn shape(category:&str)->Option<&'static [Field]> {Some(match category {"patronage"=>PATRONAGE,_=>return None})}

pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    let source=d.source;
    if name!=RULES||pack.patronage!=PatronageDef::default() {return Err(source.error("a pack has one patronage block, named rules"));}
    let want_days:u8=d.whole("want-days")?;
    if want_days==0 {return Err(source.error("want-days is at least one day: what is asked for has still to be gathered"));}
    let alms_wait:u16=d.whole("alms-wait")?;
    if u32::from(alms_wait)>a2_base::time::MINUTES_PER_DAY {return Err(source.error("alms-wait is minutes of one day"));}
    let out_of_season:u16=d.whole("out-of-season")?;
    if out_of_season<1000 {return Err(source.error("out-of-season is at least 1000 per mille: what is out of season is never cheaper"));}
    pack.patronage=PatronageDef {want_days,want_markup:d.whole("want-markup")?,alms_below:d.whole("alms-below")?,alms_wait,out_of_season};
    Ok(())
}
