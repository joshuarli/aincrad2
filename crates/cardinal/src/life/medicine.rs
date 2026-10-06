//! Medicine: what a wound is dressed with, and the rules of dressing, infection, bleeding
//! out, paid care and foraging.

use super::*;
use a2_content::stats::ConditionSlot;
use a2_content::{CarePlace, DressingDef, FoulDef, MedicineDef, QUALITIES};

/// Categories keyed by something that already has a name: a dressing by its item, and
/// the one block of rules.
pub(super) const KEYED:&[&str]=&["dressing","medicine"];
/// The one name the rules block is written under.
const RULES:&str="rules";

const WHOLE:Is=Is::Whole;
const BY_DRESSING:&[Is]=&[WHOLE;QUALITIES];
const DRESSING:&[Field]=&[req("points",W),req("uses",W)];
const MEDICINE:&[Field]=&[req("quality",&[]).with(&[("hand",WHOLE,true),("step",WHOLE,true),("per-grade",WHOLE,true)]),many("place",TW),
    req("mends",BY_DRESSING),req("close-days",W),req("chance",BY_DRESSING),req("rise",BY_DRESSING),req("severity",&[WHOLE,WHOLE,WHOLE]),
    many("foul",&[]).with(&[("creature",Is::Text,false),("place",Is::Text,false),("share",WHOLE,true),("word",Is::Text,true)]),
    many("stage",T).with(&[("throws-off",WHOLE,true),("cures-at",WHOLE,true),("fee",WHOLE,true)]),req("poultice-cures",W),req("rot-limb",W),
    req("bleeding-out",T).with(&[("minutes",WHOLE,true),("floor",WHOLE,true),("heavy",WHOLE,true)]),
    req("town-healer",&[]).with(&[("quality",WHOLE,true),("visit",WHOLE,true),("staunch",WHOLE,true)]),req("practice",&[]).with(&[("share",WHOLE,true),("level",WHOLE,true)]),
    req("forage",&[]).with(&[("per-hour",WHOLE,true),("skill",WHOLE,true),("aid",WHOLE,true),("gain",WHOLE,true),("encounters",WHOLE,true),("discovery",WHOLE,true)])];

pub(super) fn shape(category:&str)->Option<&'static [Field]> {Some(match category {"dressing"=>DRESSING,"medicine"=>MEDICINE,_=>return None})}

pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    let source=d.source;
    match source.category() {
        "dressing"=>{
            let (points,uses):(u8,u8)=(d.whole("points")?,d.whole("uses")?);
            if uses==0 {return Err(source.error("a dressing holds at least one use"));}
            pack.medicine.dressings.push(DressingDef {item:d.item(name)?,points,uses});
        }
        "medicine"=>{
            if name!=RULES || pack.medicine.quality_step!=0 {return Err(source.error("a pack has one medicine block, named rules"));}
            let whole=|node:&Node,index:usize|node.arg(index).and_then(|value|value.as_integer()).expect(CHECKED);
            let by_dressing=|field:&str|->Result<[u16;QUALITIES]> {let node=d.one(field).expect(CHECKED);let mut out=[0;QUALITIES];for (at,slot) in out.iter_mut().enumerate() {*slot=d.fit(field,whole(node,at))?;}Ok(out)};
            let permille=|field:&str,found:u16|if found>1000 {Err(source.error(format!("{field} must be 0..1000")))}else{Ok(found)};
            let quality=d.one("quality").expect(CHECKED);
            let quality_step:u8=d.need(quality,"step")?;
            if quality_step==0 {return Err(source.error("quality: step is at least 1"));}
            let mut place_points=[0i8;4];let mut placed=[false;4];
            for node in d.all("place") {
                let place=d.listed("place of care",value(node,0),CarePlace::parse)?;
                if std::mem::replace(&mut placed[place as usize],true) {return Err(source.error(format!("place {} is written twice",place.name())));}
                place_points[place as usize]=d.fit("place",whole(node,1))?;
            }
            if placed.contains(&false) {return Err(source.error("place is written once for each of fight, road, town and practice"));}
            let severity=d.one("severity").expect(CHECKED);
            let fouls=d.all("foul").map(|node|{
                let text=|prop:&str|node.prop(prop).and_then(|value|value.as_string()).map(str::to_owned);
                let (creature,place)=(text("creature"),text("place"));
                if creature.is_some()==place.is_some() {return Err(source.error("a foul is of a creature or of a place, one of them"));}
                Ok(FoulDef {creature,place:place.map(|place|d.id("location",&place).map(LocationId)).transpose()?,share:d.need(node,"share")?,word:text("word").expect(CHECKED)})
            }).collect::<Result<Vec<_>>>()?;
            let (mut stages,mut throws_off,mut cures_at,mut cure_fees)=(Vec::new(),Vec::new(),Vec::new(),Vec::new());
            for node in d.all("stage") {
                stages.push(d.condition(value(node,0))?);throws_off.push(permille("throws-off",d.need(node,"throws-off")?)?);
                let needed:u8=d.need(node,"cures-at")?;
                if !(1..=5).contains(&needed) {return Err(source.error("cures-at is the quality of dressing that ends the stage, 1..5"));}
                cures_at.push(needed);cure_fees.push(d.need(node,"fee")?);
            }
            if stages.is_empty() {return Err(source.error("an infection has at least one stage"));}
            let (bleed,healer,practice,forage)=(d.one("bleeding-out").expect(CHECKED),d.one("town-healer").expect(CHECKED),d.one("practice").expect(CHECKED),d.one("forage").expect(CHECKED));
            let town_quality:u8=d.need(healer,"quality")?;
            if town_quality>5 {return Err(source.error("town-healer: quality is 1..5, or 0 for towns with no healer"));}
            let poultice_cures:u8=d.whole("poultice-cures")?;
            if usize::from(poultice_cures)>stages.len() {return Err(source.error("poultice-cures counts stages of the infection"));}
            pack.medicine=MedicineDef {hand_points:d.need(quality,"hand")?,place_points,quality_step,kit_per_grade:d.need(quality,"per-grade")?,dressings:std::mem::take(&mut pack.medicine.dressings),
                mend_share:by_dressing("mends")?,close_days:d.whole("close-days")?,chance:by_dressing("chance")?,rise:by_dressing("rise")?,
                severity_share:[d.fit("severity",whole(severity,0))?,d.fit("severity",whole(severity,1))?,d.fit("severity",whole(severity,2))?],fouls,
                stages,throws_off,cures_at,poultice_cures,rot_limb:permille("rot-limb",d.whole("rot-limb")?)?,
                bleeding_out:Some(d.condition(value(bleed,0))?),bleed_minutes:d.need(bleed,"minutes")?,bleed_floor:d.need(bleed,"floor")?,heavy_bleed:d.need(bleed,"heavy")?,
                town_quality,visit_fee:d.need(healer,"visit")?,staunch_fee:d.need(healer,"staunch")?,cure_fees,practice_share:d.need(practice,"share")?,practice_level:d.need(practice,"level")?,
                forage_per_hour:d.need(forage,"per-hour")?,forage_skill:d.need(forage,"skill")?,forage_aid:d.need(forage,"aid")?,forage_gain:d.need(forage,"gain")?,forage_encounters:d.need(forage,"encounters")?,forage_discovery:d.need(forage,"discovery")?};
            let rules=&pack.medicine;
            if rules.mend_share.contains(&0) || rules.bleed_minutes==0 {return Err(source.error("mends is the permille of a wound's days by how it is dressed, and a bleed has some minutes: neither is nothing"));}
            if rules.mend_share.windows(2).any(|pair|pair[0]<pair[1]) || rules.chance.windows(2).any(|pair|pair[0]<pair[1]) {return Err(source.error("mends and chance are written from undressed to the finest dressing, and a better dressing is never worse for the wound"));}
        }
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

/// What medicine's tables say of the rest of the pack: every dressing is a remedy written
/// once; each stage of an infection becomes the next and the last becomes nothing; and
/// those conditions and the bleed each hold the slot that is theirs, so that nothing
/// else can take their place.
pub(super) fn validate(pack:&Content)->Result<()> {
    let fail=|message:String|Err(Error::new(format!("content: {message}")));
    let rules=&pack.medicine;
    if !rules.on() {
        if !rules.dressings.is_empty() {return fail("a pack with dressings needs a medicine block to say what dressing a wound does".into());}
        return Ok(());
    }
    for (at,kit) in rules.dressings.iter().enumerate() {
        let item=&pack.items[kit.item.index()];
        if pack.remedy(kit.item).is_none() {return fail(format!("dressing {}: what a wound is dressed with is a remedy of the shelf",item.name));}
        if rules.dressings[..at].iter().any(|earlier|earlier.item==kit.item) {return fail(format!("dressing {} is written twice",item.name));}
    }
    for (at,stage) in rules.stages.iter().enumerate() {
        let def=&pack.conditions[stage.index()];
        if def.slot!=Some(ConditionSlot::Infection) {return fail(format!("condition {} is a stage of infection and holds the infection slot",def.name));}
        if def.then!=rules.stages.get(at+1).copied() {return fail(format!("condition {}: each stage of infection becomes the next, and the last becomes nothing",def.name));}
    }
    let bleed=&pack.conditions[rules.bleeding_out.expect("a medicine block names the bleed").index()];
    if bleed.slot!=Some(ConditionSlot::Bleeding) || bleed.then.is_some() {return fail(format!("condition {} is bleeding out: it holds the bleeding slot and becomes nothing",bleed.name));}
    if let Some(other)=pack.conditions.iter().find(|def|matches!(def.slot,Some(ConditionSlot::Infection)) && rules.stage(def.id).is_none() || def.slot==Some(ConditionSlot::Bleeding) && rules.bleeding_out!=Some(def.id)) {return fail(format!("condition {} holds a slot that is medicine's and is not named by the medicine block",other.name));}
    Ok(())
}
