//! The tables of nerve and leisure: the rules stress and pastimes run by, what each
//! pastime is to a person beyond its card, and how each lifestyle trait is earned.

use super::*;
#[cfg(test)]
use a2_content::stats::StressCauseName;

/// `leisure` is declared once, under the name `rules`. `pastime-taste` says more of a
/// pastime and `lifestyle` of a trait, each once for the thing it names.
pub(super) const KEYED:&[&str]=&["leisure","pastime-taste","lifestyle"];
/// The one name a `leisure` block goes by: a pack has one set of rules.
const RULES:&str="rules";

const fn props(name:&'static str,props:&'static [(&'static str,Is,bool)])->Field {opt(name,&[]).with(props)}
const WHOLE:Is=Is::Whole;
const LEISURE:&[Field]=&[many("strain",TW),many("daily",T).with(&[("cause",Is::Text,true)]),
    opt("grief",T).with(&[("from",WHOLE,true),("days",WHOLE,true),("warmest",WHOLE,true)]),opt("homesick",T).with(&[("first-day",WHOLE,false),("every-days",WHOLE,true),("from",WHOLE,true)]),
    opt("good-spirits",T).with(&[("below",WHOLE,true)]),opt("worn-down",T).with(&[("at",WHOLE,true)]),opt("broken",T).with(&[("at",WHOLE,true),("days",WHOLE,true)]),
    many("unfed",T),many("unrested",T),
    props("freshness",&[("per-repeat",WHOLE,true),("days",WHOLE,true),("floor",WHOLE,true)]),props("company",&[("from",WHOLE,true),("bonus",WHOLE,true)]),
    props("comfort",&[("step",WHOLE,true),("town",WHOLE,true)]),opt("feast-bonus",W),opt("practice-per-hour",W),props("daylight",&[("from",WHOLE,true),("to",WHOLE,true)]),
    props("weather",&[("clear-eases",WHOLE,true),("rain-indoors",WHOLE,true),("fog-danger",WHOLE,true)]),opt("lifestyle-fade-days",W),
    props("seek",&[("relax-from",WHOLE,true),("urge-per-stress",WHOLE,true),("evening-from",WHOLE,true),("evening-urge",WHOLE,true),("hours",WHOLE,true),("daily-minutes",WHOLE,true),("travel-from",WHOLE,true),("walk-minutes",WHOLE,true)]),
    props("outing",&[("notice-minutes",WHOLE,true),("window-minutes",WHOLE,true)]),opt("spar-below",W),opt("returns-days",W),
    props("day",&[("wake",WHOLE,true),("night-from",WHOLE,true),("late-per-level",WHOLE,true),("night-urge",WHOLE,true),("work-urge",WHOLE,true),("keep-days",WHOLE,true),("meals",WHOLE,true)])];
const PASTIME_TASTE:&[Field]=&[many("liked-by-temperament",T).with(&[("end",Is::Text,true),("amount",WHOLE,true)]),many("wants",T),opt("outdoors",F),opt("rests",F),opt("feast",F),opt("min-age",W),opt("house-night",W),opt("gathering",F)];
const LIFESTYLE:&[Field]=&[opt("pastime",T),opt("event",T),req("counts",T),req("first",W),req("each",W),opt("fades",F),opt("lost-by",T)];

pub(super) fn shape(category:&str)->Option<&'static [Field]> {Some(match category {"leisure"=>LEISURE,"pastime-taste"=>PASTIME_TASTE,"lifestyle"=>LIFESTYLE,_=>return None})}

pub(super) fn compile(d:&Decl,name:&str,pack:&mut Content)->Result<()> {
    let source=d.source;
    let chronicle=|kind:&str|d.id("chronicle",kind).map(ChronicleKindId);
    match source.category() {
        "leisure"=>{
            if name!=RULES {return Err(source.error(format!("a pack has one set of leisure rules, declared as leisure {RULES:?}")));}
            let cause=|spelled:&str|d.id("stress-cause",spelled).map(StressCauseId);
            let own=|field:&str,property:&str|->Result<u16> {d.one(field).map_or(Ok(0),|node|d.need(node,property))};
            let state=|field:&str,at:&str,days:bool|->Result<Option<NerveStateDef>> {d.one(field).map(|node|Ok(NerveStateDef {condition:d.condition(value(node,0))?,at:d.need(node,at)?,days:if days {d.need(node,"days")?} else {0}})).transpose()};
            let conditions=|field:&str|d.all(field).map(|node|d.condition(value(node,0))).collect::<Result<Vec<_>>>();
            let strain=d.counted("strain",cause)?;
            if let Some((twice,_))=strain.iter().enumerate().find_map(|(at,(known,_))|strain[..at].iter().any(|(earlier,_)|earlier==known).then_some((known,at))) {return Err(source.error(format!("strain {} is weighed twice",d.all("strain").find(|node|d.id("stress-cause",value(node,0)).ok()==Some(twice.0)).map(|node|value(node,0)).expect("duplicate cause has a declaration"))));}
            pack.leisure=LeisureDef {strain,
                daily:d.all("daily").map(|node|Ok((d.condition(value(node,0))?,cause(node.prop("cause").and_then(|value|value.as_string()).expect(CHECKED))?))).collect::<Result<_>>()?,
                grief:d.one("grief").map(|node|->Result<GriefDef> {Ok(GriefDef {condition:d.condition(value(node,0))?,from:d.need(node,"from")?,days:d.need(node,"days")?,warmest:d.need(node,"warmest")?})}).transpose()?,
                homesick:d.one("homesick").map(|node|->Result<HomesickDef> {let every_days=d.need(node,"every-days")?;Ok(HomesickDef {condition:d.condition(value(node,0))?,first_day:if node.prop("first-day").is_some() {d.need(node,"first-day")?} else {every_days},every_days,from:d.need(node,"from")?})}).transpose()?,
                good_spirits:state("good-spirits","below",false)?,worn_down:state("worn-down","at",false)?,broken:state("broken","at",true)?,unfed:conditions("unfed")?,unrested:conditions("unrested")?,
                stale_per_repeat:own("freshness","per-repeat")?,fresh_days:d.one("freshness").map_or(Ok(0),|node|d.need(node,"days"))?,stale_floor:own("freshness","floor")?,
                company_from:d.one("company").map_or(Ok(0),|node|d.need(node,"from"))?,company_bonus:own("company","bonus")?,comfort_step:own("comfort","step")?,town_comfort:d.one("comfort").map_or(Ok(0),|node|d.need(node,"town"))?,
                feast_bonus:d.opt_whole("feast-bonus")?.unwrap_or(0),practice_per_hour:d.opt_whole("practice-per-hour")?.unwrap_or(0),daylight:(own("daylight","from")?,own("daylight","to")?),
                clear_eases:own("weather","clear-eases")?,rain_indoors:own("weather","rain-indoors")?,fog_danger:own("weather","fog-danger")?,lifestyle_fade_days:d.opt_whole("lifestyle-fade-days")?.unwrap_or(0),
                relax_from:own("seek","relax-from")?,urge_per_stress:own("seek","urge-per-stress")?,evening_from:own("seek","evening-from")?,evening_urge:own("seek","evening-urge")?,
                session_hours:d.one("seek").map_or(Ok(0),|node|d.need(node,"hours"))?,daily_minutes:own("seek","daily-minutes")?,travel_from:own("seek","travel-from")?,walk_minutes:own("seek","walk-minutes")?,
                outing_notice_minutes:own("outing","notice-minutes")?,outing_window_minutes:own("outing","window-minutes")?,spar_below:d.opt_whole("spar-below")?.unwrap_or(0),returns_days:d.opt_whole("returns-days")?.unwrap_or(0),
                day:DayDef {wake:own("day","wake")?,night_from:own("day","night-from")?,late_per_level:own("day","late-per-level")?,night_urge:own("day","night-urge")?,work_urge:own("day","work-urge")?,
                    keep_days:d.one("day").map_or(Ok(0),|node|d.need(node,"keep-days"))?,meals_a_day:d.one("day").map_or(Ok(0),|node|d.need(node,"meals"))?}};
        }
        "pastime-taste"=>{
            let temperament=d.all("liked-by-temperament").map(|node|{
                let high=match node.prop("end").and_then(|value|value.as_string()).expect(CHECKED) {"high"=>true,"low"=>false,other=>return Err(source.error(format!("a temperament axis has a low end and a high end, not {other}")))};
                Ok((TraitId(d.id("trait",value(node,0))?),high,d.need(node,"amount")?))
            }).collect::<Result<_>>()?;
            pack.pastime_tastes.push(PastimeTasteDef {pastime:PastimeId(d.id("pastime",name)?),temperament,wants:d.all("wants").map(|node|d.listed("pastime want",value(node,0),PastimeWant::parse)).collect::<Result<_>>()?,
                outdoors:d.flag("outdoors"),rests:d.flag("rests"),feast:d.flag("feast"),min_age:d.opt_whole("min-age")?.unwrap_or(0),house_night:d.opt_whole("house-night")?,gathering:d.flag("gathering")});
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

fn at_taste<'a>(nodes:&'a [SourceNode],pack:&Content,taste:&PastimeTasteDef)->&'a SourceNode {
    nodes.iter().find(|source|source.category()=="pastime-taste"&&source.name().is_ok_and(|name|name==pack.pastimes[taste.pastime.index()].name)).expect("compiled declaration")
}

pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let at=|category:&str,found:&dyn Fn(&str)->bool|nodes.iter().find(|source|source.category()==category && source.name().is_ok_and(found)).expect("compiled declaration");
    for taste in &pack.pastime_tastes {
        let source=at("pastime-taste",&|name|name==pack.pastimes[taste.pastime.index()].name);
        if let Some((axis,..))=taste.temperament.iter().find(|(axis,..)|pack.traits[axis.index()].family!=TraitFamily::Temperament) {return Err(source.error(format!("{} is not a temperament axis",pack.traits[axis.index()].name)));}
        if taste.house_night.is_some_and(|day|day>6) {return Err(source.error("a house night is a day of the week, 0..6"));}
        let tavern=matches!(pack.pastimes[taste.pastime.index()].needs,Some(PastimeNeed::Tavern|PastimeNeed::HouseEvent));
        if (taste.house_night.is_some()||taste.gathering)&&!tavern {return Err(source.error("only a pastime had at a tavern is held as its house event"));}
        if pack.pastimes[taste.pastime.index()].needs==Some(PastimeNeed::HouseEvent)&&taste.house_night.is_none()&&!taste.gathering {return Err(source.error("a pastime had only as a house event is held on a house night or as the feast-day gathering"));}
    }
    // Each night of the week holds at most one event, and the feast day one gathering.
    for (at,taste) in pack.pastime_tastes.iter().enumerate() {
        let twice=pack.pastime_tastes[..at].iter().any(|earlier|earlier.house_night.is_some()&&earlier.house_night==taste.house_night||earlier.gathering&&taste.gathering);
        if twice {return Err(at_taste(nodes,pack,taste).error("another house event is already held that night"));}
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Fixture;

    #[test]
    fn the_shipped_tree_says_how_leisure_runs_what_each_pastime_is_and_how_each_way_of_life_is_earned() {
        let fixture=Fixture::new();let pack=crate::compile(&fixture.dir).unwrap();
        let named=|name:&str|pack.traits.iter().find(|def|def.name==name).unwrap_or_else(||panic!("trait {name}")).id;
        let pastime=|name:&str|pack.pastimes.iter().find(|def|def.name==name).unwrap_or_else(||panic!("pastime {name}")).id;
        let rules=&pack.leisure;
        assert_eq!((rules.strain_of(a2_base::ids::StressCauseId(StressCauseName::SawDeath as u16)),rules.strain_of(a2_base::ids::StressCauseId(StressCauseName::Fear as u16)),rules.strain.len()),(25,5,pack.stress_causes.len()),"every cause is weighed");
        assert_eq!(rules.grief.as_ref().map(|grief|(pack.conditions[grief.condition.index()].name.as_str(),grief.from,grief.days,grief.warmest)),Some(("grieving",300,3,45)));
        assert_eq!([&rules.good_spirits,&rules.worn_down,&rules.broken].map(|state|state.as_ref().map(|state|(pack.conditions[state.condition.index()].name.as_str(),state.at,state.days))),
            [Some(("in-good-spirits",20,0)),Some(("worn-down",80,0)),Some(("broken-nerve",100,3))]);
        assert_eq!((rules.daylight,rules.session_hours,rules.returns_days),((360,1080),2,3));
        // Every pastime has its taste and its regular; the four ways of life nobody chooses are read from what happened.
        assert_eq!((pack.pastime_tastes.len(),pack.lifestyles.len()),(pack.pastimes.len(),pack.pastimes.len()+4));
        assert!(pack.pastime_tastes.windows(2).all(|pair|pair[0].pastime<pair[1].pastime)&&pack.lifestyles.windows(2).all(|pair|pair[0].earns<pair[1].earns));
        let bath=pack.taste(pastime("bath")).unwrap();
        assert_eq!(bath.temperament,[(named("boldness"),false,60),(named("longing"),true,30)]);
        let nap=pack.taste(pastime("nap-in-grass")).unwrap();
        assert_eq!((&nap.wants[..],nap.outdoors,nap.rests,nap.feast,nap.min_age),(&[PastimeWant::Field,PastimeWant::Daylight][..],true,true,false,0));
        assert_eq!(pack.taste(pastime("evening-drinking")).unwrap().min_age,20);
        let rule=|name:&str|pack.lifestyles.iter().find(|rule|rule.earns==named(name)).unwrap();
        assert_eq!(*rule("reader"),LifestyleDef {earns:named("reader"),source:LifestyleSource::Pastime(pastime("reading")),unit:LifestyleUnit::Hours,first:20,each:40,fades:true,lost_by:None});
        let chronicle=|name:&str|pack.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
        assert_eq!(*rule("oathkeeper"),LifestyleDef {earns:named("oathkeeper"),source:LifestyleSource::Event(chronicle("commitment-kept")),unit:LifestyleUnit::Times,first:20,each:20,fades:false,lost_by:Some(chronicle("commitment-broken"))});
        assert!(pack.lifestyles.iter().all(|rule|pack.traits[rule.earns.index()].family==TraitFamily::Lifestyle));
        assert!(pack.traits.iter().filter(|def|def.family==TraitFamily::Lifestyle).all(|def|pack.lifestyles.iter().any(|rule|rule.earns==def.id)||pack.nerve_entries.iter().any(|entry|entry.mark==def.id)||pack.ways_of_life.iter().any(|way|way.trait_kind==def.id)),"every lifestyle is earned through a rule, a permanent crossing mark or a way of life");
        assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
    }

    #[test]
    fn the_tables_of_leisure_are_refused_for_each_rule_they_break() {
        for (file,from,to,message) in [
            ("leisure.kdl","leisure \"rules\" {","leisure \"more-rules\" {","a pack has one set of leisure rules"),
            ("leisure.kdl","strain \"alone\" 6","strain \"debt\" 6","strain debt is weighed twice"),
            ("leisure.kdl","strain \"alone\" 6","strain \"boredom\" 6","boredom"),
            ("leisure.kdl","freshness per-repeat=150 days=3 floor=400","freshness per-repeat=150 days=3 floor=1400","a freshness floor is 0..1000"),
            ("leisure.kdl","hours=2 daily-minutes","hours=7 daily-minutes","a session is six hours at most"),
            ("pastime-tastes.kdl","liked-by-temperament \"boldness\" end=\"low\" amount=60","liked-by-temperament \"hardy\" end=\"low\" amount=60","hardy is not a temperament axis"),
            ("pastime-tastes.kdl","liked-by-temperament \"boldness\" end=\"low\" amount=60","liked-by-temperament \"boldness\" end=\"middle\" amount=60","a low end and a high end, not middle"),
            ("pastime-tastes.kdl","wants \"daylight\"","wants \"moonlight\"","moonlight"),
            ("pastime-tastes.kdl","    house-night 2\n","    house-night 9\n","a house night is a day of the week"),
            ("pastime-tastes.kdl","    house-night 4\n","    house-night 2\n","another house event is already held that night"),
            ("pastime-tastes.kdl","    feast #true\n    gathering #true\n","    feast #true\n","held on a house night or as the feast-day gathering"),
            ("pastime-tastes.kdl","    wants \"market-day\"\n","    wants \"market-day\"\n    house-night 5\n","only a pastime had at a tavern is held as its house event"),
            ("ways-of-life.kdl","lifestyle \"reader\" {","lifestyle \"hardy\" {","hardy is not a lifestyle trait"),
            ("ways-of-life.kdl","    pastime \"reading\"\n","    pastime \"reading\"\n    event \"death\"\n","earned at one thing"),
            ("ways-of-life.kdl","    event \"near-death\"\n    counts \"times\"","    event \"near-death\"\n    counts \"hours\"","counted in times"),
            ("ways-of-life.kdl","    first 13\n","    first 0\n","first and each are at least 1"),
        ] {
            let fixture=Fixture::new();
            let path=fixture.dir.join("rules/world").join(file);
            let text=std::fs::read_to_string(&path).unwrap();
            assert!(text.contains(from),"{file} holds {from}");
            std::fs::write(&path,text.replace(from,to)).unwrap();
            let error=crate::compile(&fixture.dir).expect_err(message).to_string();
            assert!(error.contains(&format!("{file}:"))&&error.contains(message),"{message}: {error}");
        }
    }
}
