//! Strict readers for discoveries and ways of life.
use super::*;
const MOMENT:&[Field]=&[req("title",T),req("describe",T),req("location",T),req("occasion",T),req("flavour",T),req("condition",T),opt("weather",T),req("hours",&[Is::Whole,Is::Whole]),req("days",&[Is::Whole,Is::Whole]),req("notice",W),opt("song",F),opt("temperament",T).with(&[("at",Is::Whole,true)]),opt("keepsake",T)];
const WHIMSY:&[Field]=&[req("notice",W),req("chance",W),req("echo-chance",W),req("cooldown-minutes",W),req("first-grade",W),req("echo-grade",W),req("keepsake-comfort",W)];
const WAY:&[Field]=&[req("trait",T),req("first",W),req("step",W),req("fade-days",W)];
pub(super) fn owns(category:&str)->bool {matches!(category,"moment"|"whimsy"|"way-of-life")}
pub(super) fn shape(category:&str)->Option<&'static [Field]> {match category {"moment"=>Some(MOMENT),"whimsy"=>Some(WHIMSY),"way-of-life"=>Some(WAY),_=>None}}
pub(super) fn compile(d:&Decl<'_>,name:&str,pack:&mut Content)->Result<()> {
    match d.source.category() {
        "moment"=>{
            let hours=d.one("hours").expect(CHECKED);let days=d.one("days").expect(CHECKED);
            let hours=(d.at(hours,0)?,d.at(hours,1)?);let days=(d.at(days,0)?,d.at(days,1)?);
            if hours.0>=24||hours.1>=24||days.0>days.1 {return Err(d.source.error("hours are 0..23 and days ascend"));}
            let temperament=d.one("temperament").map(|node|Ok::<_,Error>((TraitId(d.id("trait",value(node,0))?),d.need::<u16>(node,"at")?))).transpose()?;
            let notice=d.whole::<u16>("notice")?;
            if notice>1000||temperament.is_some_and(|(_,at)|at>1000) {return Err(d.source.error("notice and temperament are 0..1000"));}
            pack.moments.push(MomentDef {id:MomentId(d.own()?),name:name.into(),title:d.text("title"),describe:d.text("describe"),location:d.location("location")?,occasion:d.listed("occasion",&d.text("occasion"),MomentOccasion::parse)?,flavour:d.listed("flavour",&d.text("flavour"),Inspiration::parse)?,condition:d.condition(&d.text("condition"))?,weather:d.opt_text("weather").map(|name|d.listed("weather",&name,Weather::parse)).transpose()?,hours,days,song:d.flag("song"),notice,temperament,keepsake:d.opt_item("keepsake")?});
        },
        "whimsy"=>{
            if name!="rules"||pack.whimsy!=WhimsyDef::default() {return Err(d.source.error("one whimsy block named rules"));}
            pack.whimsy=WhimsyDef {notice:d.whole("notice")?,chance:d.whole("chance")?,echo_chance:d.whole("echo-chance")?,cooldown_minutes:d.whole("cooldown-minutes")?,first_grade:d.whole("first-grade")?,echo_grade:d.whole("echo-grade")?,keepsake_comfort:d.whole("keepsake-comfort")?};
            let w=&pack.whimsy;
            if w.notice>1000||w.chance>1000||w.echo_chance>1000||w.cooldown_minutes==0||!(1..=5).contains(&w.first_grade)||!(1..=5).contains(&w.echo_grade)||w.echo_grade>=w.first_grade||w.echo_chance>w.chance {return Err(d.source.error("invalid whimsy odds, duration or grade"));}
        },
        "way-of-life"=>{
            let way=d.listed("way of life",name,Way::parse)?;
            if pack.ways_of_life.iter().any(|row|row.way==way) {return Err(d.source.error("duplicate way of life"));}
            let row=WayDef {way,trait_kind:TraitId(d.id("trait",&d.text("trait"))?),first:d.whole("first")?,step:d.whole("step")?,fade_days:d.whole("fade-days")?};
            if row.first==0||row.step==0||row.fade_days==0 {return Err(d.source.error("way thresholds and fade duration must be positive"));}
            pack.ways_of_life.push(row);
        },_=>unreachable!(),
    }Ok(())
}
pub(super) fn validate(pack:&Content)->Result<()> {
    for moment in &pack.moments {
        let condition=&pack.conditions[moment.condition.index()];
        if condition.slot!=Some(a2_content::stats::ConditionSlot::Mood)||!condition.graded||condition.name!=format!("inspired-{}",moment.flavour.name()) {return Err(Error::new(format!("moment {} needs a graded mood condition",moment.name)));}
        if moment.keepsake.is_some_and(|kind|pack.items[kind.index()].kind!=ItemKind::Keepsake) {return Err(Error::new(format!("moment {} keepsake must have keepsake kind",moment.name)));}
    }
    if !pack.moments.is_empty()&&pack.whimsy.cooldown_minutes==0 {return Err(Error::new("moments require whimsy rules"));}
    let mut traits=BTreeSet::new();
    for row in &pack.ways_of_life {if !traits.insert(row.trait_kind) {return Err(Error::new("each way of life has its own trait"));}if pack.traits[row.trait_kind.index()].family!=TraitFamily::Lifestyle {return Err(Error::new("a way of life uses a lifestyle trait"));}}
    Ok(())
}
