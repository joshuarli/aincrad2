//! The tables of nerve and leisure: the rules stress and pastimes run by, what each
//! pastime is to a person beyond its card, and how each lifestyle trait is earned.

use super::*;
use a2_content::stats::StressCause;

/// `leisure` is declared once, under the name `rules`. `pastime-taste` says more of a
/// pastime and `lifestyle` of a trait, each once for the thing it names.
pub(super) const KEYED:&[&str]=&["leisure","pastime-taste","lifestyle"];
/// The one name a `leisure` block goes by: a pack has one set of rules.
const RULES:&str="rules";

const fn props(name:&'static str,props:&'static [(&'static str,Is,bool)])->Field {opt(name,&[]).with(props)}
const WHOLE:Is=Is::Whole;
const LEISURE:&[Field]=&[many("strain",TW),many("daily",T).with(&[("cause",Is::Text,true)]),
    opt("grief",T).with(&[("from",WHOLE,true),("days",WHOLE,true),("warmest",WHOLE,true)]),opt("homesick",T).with(&[("every-days",WHOLE,true),("from",WHOLE,true)]),
    opt("good-spirits",T).with(&[("below",WHOLE,true)]),opt("worn-down",T).with(&[("at",WHOLE,true)]),opt("broken",T).with(&[("at",WHOLE,true),("days",WHOLE,true)]),
    many("unfed",T),many("unrested",T),
    props("freshness",&[("per-repeat",WHOLE,true),("days",WHOLE,true),("floor",WHOLE,true)]),props("company",&[("from",WHOLE,true),("bonus",WHOLE,true)]),
    props("comfort",&[("step",WHOLE,true),("town",WHOLE,true)]),opt("feast-bonus",W),opt("practice-per-hour",W),props("daylight",&[("from",WHOLE,true),("to",WHOLE,true)]),
    props("weather",&[("clear-eases",WHOLE,true),("rain-indoors",WHOLE,true),("fog-danger",WHOLE,true)]),opt("lifestyle-fade-days",W),
    props("seek",&[("relax-from",WHOLE,true),("urge-per-stress",WHOLE,true),("evening-from",WHOLE,true),("evening-urge",WHOLE,true),("hours",WHOLE,true),("daily-minutes",WHOLE,true),("travel-from",WHOLE,true),("walk-minutes",WHOLE,true)]),
    props("outing",&[("notice-minutes",WHOLE,true),("window-minutes",WHOLE,true)]),opt("spar-below",W),opt("returns-days",W)];
const PASTIME_TASTE:&[Field]=&[many("liked-by-temperament",T).with(&[("end",Is::Text,true),("amount",WHOLE,true)]),many("wants",T),opt("outdoors",F),opt("rests",F),opt("feast",F),opt("min-age",W)];
const LIFESTYLE:&[Field]=&[opt("pastime",T),opt("event",T),req("counts",T),req("first",W),req("each",W),opt("fades",F),opt("lost-by",T)];

pub(super) fn shape(category:&str)->Option<&'static [Field]> {Some(match category {"leisure"=>LEISURE,"pastime-taste"=>PASTIME_TASTE,"lifestyle"=>LIFESTYLE,_=>return None})}

pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    let source=d.source;
    let chronicle=|kind:&str|d.id("chronicle",kind).map(ChronicleKindId);
    match source.category() {
        "leisure"=>{
            if name!=RULES {return Err(source.error(format!("a pack has one set of leisure rules, declared as leisure {RULES:?}")));}
            let cause=|spelled:&str|d.listed("stress cause",spelled,StressCause::parse);
            let own=|field:&str,property:&str|->Result<u16> {d.one(field).map_or(Ok(0),|node|d.need(node,property))};
            let state=|field:&str,at:&str,days:bool|->Result<Option<NerveStateDef>> {d.one(field).map(|node|Ok(NerveStateDef {condition:d.condition(value(node,0))?,at:d.need(node,at)?,days:if days {d.need(node,"days")?} else {0}})).transpose()};
            let conditions=|field:&str|d.all(field).map(|node|d.condition(value(node,0))).collect::<Result<Vec<_>>>();
            let strain=d.counted("strain",cause)?;
            if let Some((twice,_))=strain.iter().enumerate().find_map(|(at,(known,_))|strain[..at].iter().any(|(earlier,_)|earlier==known).then_some((known.name(),at))) {return Err(source.error(format!("strain {twice} is weighed twice")));}
            pack.leisure=LeisureDef {strain,
                daily:d.all("daily").map(|node|Ok((d.condition(value(node,0))?,cause(node.prop("cause").and_then(|value|value.as_string()).expect(CHECKED))?))).collect::<Result<_>>()?,
                grief:d.one("grief").map(|node|->Result<GriefDef> {Ok(GriefDef {condition:d.condition(value(node,0))?,from:d.need(node,"from")?,days:d.need(node,"days")?,warmest:d.need(node,"warmest")?})}).transpose()?,
                homesick:d.one("homesick").map(|node|->Result<HomesickDef> {Ok(HomesickDef {condition:d.condition(value(node,0))?,every_days:d.need(node,"every-days")?,from:d.need(node,"from")?})}).transpose()?,
                good_spirits:state("good-spirits","below",false)?,worn_down:state("worn-down","at",false)?,broken:state("broken","at",true)?,unfed:conditions("unfed")?,unrested:conditions("unrested")?,
                stale_per_repeat:own("freshness","per-repeat")?,fresh_days:d.one("freshness").map_or(Ok(0),|node|d.need(node,"days"))?,stale_floor:own("freshness","floor")?,
                company_from:d.one("company").map_or(Ok(0),|node|d.need(node,"from"))?,company_bonus:own("company","bonus")?,comfort_step:own("comfort","step")?,town_comfort:d.one("comfort").map_or(Ok(0),|node|d.need(node,"town"))?,
                feast_bonus:d.opt_whole("feast-bonus")?.unwrap_or(0),practice_per_hour:d.opt_whole("practice-per-hour")?.unwrap_or(0),daylight:(own("daylight","from")?,own("daylight","to")?),
                clear_eases:own("weather","clear-eases")?,rain_indoors:own("weather","rain-indoors")?,fog_danger:own("weather","fog-danger")?,lifestyle_fade_days:d.opt_whole("lifestyle-fade-days")?.unwrap_or(0),
                relax_from:own("seek","relax-from")?,urge_per_stress:own("seek","urge-per-stress")?,evening_from:own("seek","evening-from")?,evening_urge:own("seek","evening-urge")?,
                session_hours:d.one("seek").map_or(Ok(0),|node|d.need(node,"hours"))?,daily_minutes:own("seek","daily-minutes")?,travel_from:own("seek","travel-from")?,walk_minutes:own("seek","walk-minutes")?,
                outing_notice_minutes:own("outing","notice-minutes")?,outing_window_minutes:own("outing","window-minutes")?,spar_below:d.opt_whole("spar-below")?.unwrap_or(0),returns_days:d.opt_whole("returns-days")?.unwrap_or(0)};
        }
        "pastime-taste"=>{
            let temperament=d.all("liked-by-temperament").map(|node|{
                let high=match node.prop("end").and_then(|value|value.as_string()).expect(CHECKED) {"high"=>true,"low"=>false,other=>return Err(source.error(format!("a temperament axis has a low end and a high end, not {other}")))};
                Ok((TraitId(d.id("trait",value(node,0))?),high,d.need(node,"amount")?))
            }).collect::<Result<_>>()?;
            pack.pastime_tastes.push(PastimeTasteDef {pastime:PastimeId(d.id("pastime",name)?),temperament,wants:d.all("wants").map(|node|d.listed("pastime want",value(node,0),PastimeWant::parse)).collect::<Result<_>>()?,
                outdoors:d.flag("outdoors"),rests:d.flag("rests"),feast:d.flag("feast"),min_age:d.opt_whole("min-age")?.unwrap_or(0)});
        }
        "lifestyle"=>{
            let watched=match (d.opt_text("pastime"),d.opt_text("event")) {
                (Some(pastime),None)=>LifestyleSource::Pastime(PastimeId(d.id("pastime",&pastime)?)),
                (None,Some(event))=>LifestyleSource::Event(chronicle(&event)?),
                _=>return Err(source.error("a lifestyle trait is earned at one thing: a pastime or an event")),
            };
            pack.lifestyles.push(LifestyleDef {earns:TraitId(d.id("trait",name)?),source:watched,unit:d.listed("lifestyle unit",&d.text("counts"),LifestyleUnit::parse)?,first:d.whole("first")?,each:d.whole("each")?,
                fades:d.flag("fades"),lost_by:d.opt_text("lost-by").map(|event|chronicle(&event)).transpose()?});
        }
        _=>return Err(source.error("unsupported category")),
    }
    Ok(())
}

/// Puts the two keyed tables in the order they are searched in.
pub(super) fn finish(pack:&mut Content) {
    pack.pastime_tastes.sort_by_key(|taste|taste.pastime);
    pack.lifestyles.sort_by_key(|rule|rule.earns);
}

pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let at=|category:&str,found:&dyn Fn(&str)->bool|nodes.iter().find(|source|source.category()==category && source.name().is_ok_and(found)).expect("compiled declaration");
    for taste in &pack.pastime_tastes {
        let source=at("pastime-taste",&|name|name==pack.pastimes[taste.pastime.index()].name);
        if let Some((axis,..))=taste.temperament.iter().find(|(axis,..)|pack.traits[axis.index()].family!=TraitFamily::Temperament) {return Err(source.error(format!("{} is not a temperament axis",pack.traits[axis.index()].name)));}
    }
    for rule in &pack.lifestyles {
        let earned=&pack.traits[rule.earns.index()];
        let source=at("lifestyle",&|name|name==earned.name);
        if earned.family!=TraitFamily::Lifestyle {return Err(source.error(format!("{} is not a lifestyle trait",earned.name)));}
        if rule.first==0 || rule.each==0 {return Err(source.error("first and each are at least 1"));}
        if matches!(rule.source,LifestyleSource::Event(_)) && rule.unit!=LifestyleUnit::Times {return Err(source.error("what happened to someone is counted in times"));}
    }
    let rules=&pack.leisure;
    if rules.stale_floor>1000 || u32::from(rules.daylight.0)>=1440 || u32::from(rules.daylight.1)>1440 || rules.daylight.0>rules.daylight.1 || u32::from(rules.evening_from)>=1440 || rules.session_hours>6 {
        return Err(at("leisure",&|name|name==RULES).error("a freshness floor is 0..1000, daylight and evening are minutes of a day, and a session is six hours at most"));
    }
    Ok(())
}
