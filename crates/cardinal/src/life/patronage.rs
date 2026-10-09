//! A house's dealings beyond its menu: the one block of rules they run by.
use super::*;
use a2_content::PatronageDef;

/// The one block of rules, written under this name.
const RULES:&str="rules";

const PATRONAGE:&[Field]=&[req("want-days",W),req("want-markup",W),req("alms-below",W),req("alms-wait",W),req("out-of-season",W),
    req("review-days",W),req("review-stands",W),req("praise-stars",W),req("pan-stars",W),req("praise-deed",T),req("pan-deed",T),req("critic-curiosity",W)];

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
    let (review_days,praise_stars,pan_stars):(u8,u8,u8)=(d.whole("review-days")?,d.whole("praise-stars")?,d.whole("pan-stars")?);
    if review_days==0||!(1..=5).contains(&praise_stars)||!(1..=5).contains(&pan_stars)||pan_stars>=praise_stars {return Err(source.error("review-days is at least one day, and pan-stars and praise-stars are stars, 1 to 5, a pan below a praise"));}
    let critic_curiosity:u16=d.whole("critic-curiosity")?;
    if critic_curiosity>1000 {return Err(source.error("critic-curiosity is a temperament, 0..1000"));}
    let deed=|field:&str|d.id("deed",&d.text(field)).map(DeedKindId);
    pack.patronage=PatronageDef {want_days,want_markup:d.whole("want-markup")?,alms_below:d.whole("alms-below")?,alms_wait,out_of_season,
        review_days,review_stands:d.whole("review-stands")?,praise_stars,pan_stars,praise_deed:Some(deed("praise-deed")?),pan_deed:Some(deed("pan-deed")?),critic_curiosity};
    Ok(())
}
