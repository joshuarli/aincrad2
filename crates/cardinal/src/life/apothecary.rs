//! The apothecary's shelf and the rules of the pack and the belt.

use super::*;
use a2_content::{ApothecaryDef, RemedyDef, RemedyKind, MAX_BELT};

/// Categories keyed by something that already has a name: a remedy by its item, and the
/// one block of rules.
pub(super) const KEYED:&[&str]=&["remedy","apothecary"];
/// The one name the rules block is written under.
const RULES:&str="rules";

const WHOLE:Is=Is::Whole;
const REMEDY:&[Field]=&[req("kind",T),opt("potency",W),opt("heals",W),opt("eases",W),opt("condition",T),req("describe",T)];
const APOTHECARY:&[Field]=&[req("pack",&[]).with(&[("places",WHOLE,true),("per-carry",WHOLE,true)]),req("belt",&[]).with(&[("places",WHOLE,true)]),
    req("draught-sick",T).with(&[("share",WHOLE,true)]),opt("sleep-habit",T),req("per-grade",W),req("kit",&[]).with(&[("places",WHOLE,true),("units",WHOLE,true),("units-per-danger",WHOLE,true),("far-minutes",WHOLE,true)]),req("loot-room",W),
    req("spend-share",W),many("carries",T),many("against-venom",T),req("drink-below",W),req("shelf-stock",W),req("saved-below",W),
    opt("first-aid",&[]).with(&[("node",Is::Text,true),("step",WHOLE,true),("care",WHOLE,true),("mends",WHOLE,true),("speed",WHOLE,true),("gain",WHOLE,true),("devotion",WHOLE,true)])];

pub(super) fn shape(category:&str)->Option<&'static [Field]> {Some(match category {"remedy"=>REMEDY,"apothecary"=>APOTHECARY,_=>return None})}

pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    let source=d.source;
    let kinds=|field:&str|d.all(field).map(|node|d.listed("remedy kind",value(node,0),RemedyKind::parse)).collect::<Result<Vec<_>>>();
    match source.category() {
        "remedy"=>{
            let potency:u16=d.opt_whole("potency")?.unwrap_or(1000);
            if potency==0 {return Err(source.error("a remedy's potency is the permille of a plain one's effect, and is not nothing"));}
            pack.remedies.push(RemedyDef {item:d.item(name)?,kind:d.listed("remedy kind",&d.text("kind"),RemedyKind::parse)?,potency,heals:d.opt_whole("heals")?.unwrap_or(0),eases:d.opt_whole("eases")?.unwrap_or(0),
                condition:d.opt_text("condition").map(|held|d.condition(&held)).transpose()?,describe:d.text("describe")});
        }
        "apothecary"=>{
            if name!=RULES || pack.apothecary!=ApothecaryDef::default() {return Err(source.error("a pack has one apothecary block, named rules"));}
            let permille=|field:&str,found:u16|if found>1000 {Err(source.error(format!("{field} must be 0..1000")))}else{Ok(found)};
            let (pack_node,belt,sick,kit)=(d.one("pack").expect(CHECKED),d.one("belt").expect(CHECKED),d.one("draught-sick").expect(CHECKED),d.one("kit").expect(CHECKED));
            let (pack_places,belt_places):(u16,u8)=(d.need(pack_node,"places")?,d.need(belt,"places")?);
            if pack_places==0 || belt_places==0 || usize::from(belt_places)>MAX_BELT {return Err(source.error(format!("a pack has at least one place and a belt one to {MAX_BELT}")));}
            let (carries,against_venom)=(kinds("carries")?,kinds("against-venom")?);
            if let Some(kind)=carries.iter().chain(&against_venom).find(|kind|!kind.fought_with()) {return Err(source.error(format!("a belt holds what is used in a fight, and {} is not",kind.name())));}
            pack.apothecary=ApothecaryDef {pack_places,pack_per_carry:d.need(pack_node,"per-carry")?,belt_places,
                draught_sick:Some(d.condition(value(sick,0))?),sick_share:permille("share",d.need(sick,"share")?)?,
                sleep_habit:d.opt_text("sleep-habit").map(|habit|d.id("habit",&habit).map(HabitId)).transpose()?,
                per_grade:d.whole("per-grade")?,kit_places:d.need(kit,"places")?,kit_units:d.need(kit,"units")?,units_per_danger:d.need(kit,"units-per-danger")?,far_minutes:d.need(kit,"far-minutes")?,loot_room:d.whole("loot-room")?,spend_share:permille("spend-share",d.whole("spend-share")?)?,
                carries,against_venom,drink_below:permille("drink-below",d.whole("drink-below")?)?,shelf_stock:d.whole("shelf-stock")?,saved_below:permille("saved-below",d.whole("saved-below")?)?,
                aid_node:None,aid_step:0,aid_care:0,aid_mends:0,aid_speed:0,aid_gain:0,aid_devotion:0};
            if let Some(aid)=d.one("first-aid") {
                let rules=&mut pack.apothecary;
                rules.aid_node=Some(aid.prop("node").and_then(|value|value.as_string()).expect(CHECKED).to_owned());
                (rules.aid_step,rules.aid_care,rules.aid_mends,rules.aid_speed,rules.aid_gain,rules.aid_devotion)=(d.need(aid,"step")?,d.need(aid,"care")?,d.need(aid,"mends")?,d.need(aid,"speed")?,d.need(aid,"gain")?,d.need(aid,"devotion")?);
                if rules.aid_step==0 || rules.aid_speed>=200 {return Err(source.error("first-aid: step is at least 1, and speed under 200 so that five levels still leave a setting some time"));}
            }
        }
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

/// What the shelf's tables say of the rest of the pack: every remedy is a consumable
/// and every consumable a remedy, each once; what is used outside a fight does something
/// there; and a pack with a shelf says how a pack and a belt are kept.
pub(super) fn validate(pack:&Content)->Result<()> {
    let fail=|message:String|Err(Error::new(format!("content: {message}")));
    for (at,remedy) in pack.remedies.iter().enumerate() {
        let item=&pack.items[remedy.item.index()];
        if item.kind!=ItemKind::Consumable {return fail(format!("remedy {}: its item is of kind {}, and the shelf is for consumable",item.name,item.kind.name()));}
        if pack.remedies[..at].iter().any(|earlier|earlier.item==remedy.item) {return fail(format!("remedy {} is written twice",item.name));}
        if item.heal!=0 {return fail(format!("remedy {}: what it gives back is written as heals on the remedy, not heal on the item",item.name));}
        if !remedy.kind.fought_with() && remedy.heals==0 && remedy.eases==0 && remedy.condition.is_none() && remedy.kind!=RemedyKind::Poultice {return fail(format!("remedy {} is not for a fight and does nothing outside one",item.name));}
    }
    if let Some(item)=pack.items.iter().find(|item|item.kind==ItemKind::Consumable && !pack.is_retired(item.id) && pack.remedy(item.id).is_none()) {return fail(format!("item {} is a consumable and has no remedy entry to say what it is for",item.name));}
    if !pack.remedies.is_empty() {
        if pack.apothecary==ApothecaryDef::default() {return fail("a pack with remedies needs an apothecary block to say how a pack and a belt are kept".into());}
        if pack.household.places.remedy==0 {return fail("a pack with remedies says how many go to a place: remedy= on the household block's places".into());}
        if pack.remedies.iter().any(|remedy|remedy.kind==RemedyKind::SleepingDraught) && pack.apothecary.sleep_habit.is_none() {return fail("a pack with a sleeping draught names the habit it feeds: sleep-habit".into());}
    }
    for style in &pack.styles {
        if let Some(kind)=style.carries.iter().find(|kind|!kind.fought_with()) {return fail(format!("fighting-style {}: a belt holds what is used in a fight, and {} is not",style.name,kind.name()));}
    }
    for &(item,count) in &pack.population.kit {
        if count==0 || !matches!(pack.items[item.index()].kind,ItemKind::Consumable|ItemKind::Food|ItemKind::Drink|ItemKind::Ingredient) {return fail(format!("population kit {}: a kit is so many of something carried at a grade",pack.items[item.index()].name));}
    }
    Ok(())
}
