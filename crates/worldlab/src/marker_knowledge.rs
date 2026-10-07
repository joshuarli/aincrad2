//! Subjective route milestones and saved knowledge evidence.
use super::Result;
use a2_base::{fixed::mul_div,ids::{BossId,LocationId,PlayerId}};
use a2_content::runtime::{CareerName,FactName};
use a2_sim::World;
use a2_sim::tuning_trace::{SupportKind,TuningEvent};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

const ROUTE:&str="The way to the boss";
const KNOWLEDGE:&str="Knowledge";
const KNOWLEDGE_ROWS:&[&str]=&[
    "Fights outside begun in a place the person held a danger belief about",
    "Paid sales of knowledge in the week, per 100 living",
    "Scouts and brokers who sold or told something used that week",
    "Hops a useful fact took to reach the front, median",
    "Hidden places of the open floors found by someone",
    "People who know a given hidden place, a week after its finding",
    "Tellings that were lies",
    "Have read a book",
    "Recipes and facts learned from a book and then used",
    "Useful facts that died with the only person who held them",
];

fn rate(marker:&str,day:u32,numerator:Option<u64>,denominator:Option<u64>,scale:i64,reason:Option<&str>,details:Value)->Value {
    let observed=reason.is_none()&&numerator.is_some()&&denominator.is_some_and(|count|count>0);
    json!({"section":KNOWLEDGE,"marker":marker,"day":day,"status":if observed {"observed"}else{"unobserved"},
        "numerator":numerator,"denominator":denominator,"value_milli":if observed {Some(mul_div(i64::try_from(numerator.unwrap()).expect("knowledge count fits"),scale,i64::try_from(denominator.unwrap()).expect("knowledge denominator fits")))}else{None},
        "reason":if observed {None}else{Some(reason.unwrap_or("zero denominator"))},"details":details})
}

fn bounds(mark:&Value)->Result<Option<(u32,u32)>> {
    if mark.is_null() {return Ok(None);}
    let from=u32::try_from(mark["from_minute"].as_u64().ok_or("route milestone lacks its lower minute")?)?;
    let to=u32::try_from(mark["to_minute"].as_u64().ok_or("route milestone lacks its upper minute")?)?;
    if to<from {return Err("route milestone bounds run backward".into());}
    Ok(Some((from,to)))
}

// A sampled timestamp can straddle a deadline. The conservative upper bound is
// the scalar reading; both bounds remain visible so certainty is never invented.
fn route_time(marker:&str,floor:u8,minutes:Option<(u32,u32)>,reason:Option<&str>,details:Value)->Value {
    let observed=minutes.is_some()&&reason.is_none();
    json!({"section":ROUTE,"marker":marker,"floor":floor,"status":if observed {"observed"}else{"unobserved"},
        "numerator":if observed {minutes.map(|(_,to)|to)}else{None},"denominator":if observed {Some(1440)}else{None},
        "value_milli":if observed {minutes.map(|(_,to)|mul_div(i64::from(to),1000,1440))}else{None},
        "reason":if observed {None}else{Some(reason.unwrap_or("milestone was not observed before the clear"))},
        "details":{"unit":"elapsed days","minute_bounds":minutes,"evidence":details}})
}

fn route_counts(world:&World,boss:BossId)->(Vec<PlayerId>,usize,Vec<PlayerId>) {
    let definition=&world.content.bosses[boss.index()];let mut usable=Vec::new();let mut front=0;let mut front_route=Vec::new();
    for person in world.players.iter().filter(|person|person.is_alive()) {
        let qualifies=u16::from(person.body.level)>=definition.raid_min_level;
        if qualifies {front+=1;}
        if a2_sim::agent::travel_minutes(&world.observe(person.id),&world.content,definition.location).is_some() {
            usable.push(person.id);if qualifies {front_route.push(person.id);}
        }
    }
    (usable,front,front_route)
}

// A verified clear is an extra observation between daily samples. Read only the
// subjective views in those saved states; global discovery cannot stand in for
// someone's route knowledge, and an unseen interval stays an interval.
fn checkpoint_routes(context:&super::balance_markers::Context<'_>,boss:BossId,clear:&World,opening:u32)->(Value,Value,Vec<Value>) {
    let mut samples:Vec<_>=context.days.iter().map(|(_,world)|world).filter(|world|world.time.0>=opening&&world.time<=clear.time).chain(std::iter::once(clear)).collect();
    samples.sort_by_key(|world|world.time.0);samples.dedup_by_key(|world|world.time.0);
    let mut first=Value::Null;let mut half=Value::Null;let mut counts=Vec::new();let mut previous=opening;
    for sample in samples {
        let (usable,front,front_route)=route_counts(sample,boss);
        let mark=|actors:Vec<PlayerId>|json!({"from_minute":previous,"to_minute":sample.time.0,"exact":previous==sample.time.0,"actors":actors,"source":"verified checkpoint or floor-clear snapshot"});
        if first.is_null()&&!usable.is_empty() {first=mark(usable);}
        if half.is_null()&&front>0&&front_route.len()*2>=front {half=mark(front_route.clone());}
        counts.push(json!({"from_minute":previous,"to_minute":sample.time.0,"front":front,"front_route":front_route.len(),"source":"verified checkpoint or floor-clear snapshot"}));
        previous=sample.time.0;
    }
    (first,half,counts)
}

fn route_readings(context:&super::balance_markers::Context<'_>)->Result<Vec<Value>> {
    let saved=context.saved;let history=&context.progression["route_discovery"];
    let mut rows=Vec::new();
    for floor in 1..=3 {
        let definition=saved.content.floors.iter().find(|definition|definition.number==floor);
        let boss=definition.and_then(|definition|definition.boss);
        let clear=saved.floors.iter().find(|clear|clear.floor==floor);
        let opening=definition.and_then(|definition|saved.content.floors.iter().position(|held|held.number==definition.number))
            .and_then(|index|saved.world.floors[index].opened).map(|opening|opening.at.0);
        let recorded=boss.and_then(|boss|history["bosses"].as_array().and_then(|bosses|bosses.iter().find(|row|row["boss_id"].as_u64()==Some(u64::from(boss.0)))));
        let mut usable=recorded.map(|row|row["first_usable_route"].clone()).unwrap_or(Value::Null);
        let mut half=recorded.map(|row|row["first_half_front_route"].clone()).unwrap_or(Value::Null);
        let mut checkpoint_counts=Vec::new();
        if (usable.is_null()||half.is_null())&&let Some(((boss,clear),opening))=boss.zip(clear).zip(opening) {
            let (sampled_usable,sampled_half,counts)=checkpoint_routes(context,boss,&clear.world,opening);
            if usable.is_null() {usable=sampled_usable;}if half.is_null() {half=sampled_half;}checkpoint_counts=counts;
        }
        let absent=if definition.is_none() {Some("floor is outside the saved pack")}
            else if clear.is_none() {Some("no verified floor-clear snapshot")}
            else if opening.is_none() {Some("floor opening was not observed")}
            else {None};
        for (marker,key) in [("First person meets the level ask","first_any_eligible"),("First usable route to the boss room known","first_usable_route")] {
            let mark=if key=="first_usable_route" {(!usable.is_null()).then_some(&usable)}else{recorded.map(|row|&row[key])};
            let minute=mark.map(bounds).transpose()?.flatten().zip(opening).map(|((from,to),opening)|(from.saturating_sub(opening),to.saturating_sub(opening)));
            let reason=absent.or_else(||if key=="first_usable_route"&&minute.is_some() {None}
                else if history["available"]!=true {Some("run has no subjective route sampling")}
                else if recorded.is_none_or(|row|row.get(key).is_none()) {Some("passive route history lacks this milestone; recapture the run")}
                else if minute.is_none() {Some("milestone was not observed before the clear")}else{None});
            rows.push(route_time(marker,floor,minute,reason,json!({"opened_minute":opening,"milestone":mark,"censored_at_minute":recorded.map(|row|&row["censored_at_minute"])})));
        }
        let delay=bounds(&usable)?.zip(bounds(&half)?).map(|((first_from,first_to),(half_from,half_to))|(half_from.saturating_sub(first_to),half_to.saturating_sub(first_from)));
        let reason=absent.or_else(||if delay.is_some() {None}
            else if recorded.is_none_or(|row|row.get("first_half_front_route").is_none()) {Some("passive route history lacks front diffusion samples; recapture the run")}
            else if delay.is_none() {Some("half of the living level-qualified front was not observed with the route before the clear")}else{None});
        rows.push(route_time("Half the front knows that route",floor,delay,reason,json!({"first_usable_route":usable,
            "first_half_front_route":half,"route_samples":recorded.map(|row|&row["route_samples"]),"verified_checkpoint_samples":checkpoint_counts,
            "cohort":"all living people at or above this floor boss's authored level ask; no location or willingness filter"})));
        let elapsed=clear.zip(opening).map(|(clear,opening)|clear.time.0.saturating_sub(opening));
        rows.push(route_time("The floor falls",floor,elapsed.map(|minutes|(minutes,minutes)),absent,json!({"opened_minute":opening,"clear_minute":clear.map(|clear|clear.time.0)})));
    }
    Ok(rows)
}

fn named<'a>(world:&'a World,name:&'a str,from:Option<u32>,to:u32)->impl Iterator<Item=&'a a2_sim::ChronicleEvent> {
    world.chronicle.iter().filter(move|event|from.is_none_or(|from|event.time.0>from)&&event.time.0<=to&&world.content.chronicle_kinds[event.kind.index()].name==name)
}

fn knows_place(world:&World,player:PlayerId,place:LocationId)->bool {
    let person=&world.players[player.index()];let threshold=world.content.tuning.assumption_confidence;
    person.body.location==place||person.map.shows(place)||person.beliefs.iter().any(|belief|belief.confidence.get()>=threshold&&match world.content.runtime.fact_name(belief.key.kind) {
        Some(FactName::LocationExists)=>belief.key.a==u32::from(place.0)&&belief.key.b==0&&belief.value!=0,
        Some(FactName::Route)=>belief.value>0&&(belief.key.a==u32::from(place.0)||belief.key.b==u32::from(place.0)),_=>false,
    })
}

fn hidden_diffusion(context:&super::balance_markers::Context<'_>,world:&World,day:u32)->Value {
    let mut findings=BTreeMap::new();
    for event in named(&context.saved.world,"discovery",None,world.time.0) {
        if context.saved.content.locations[event.location.index()].hidden {findings.entry(event.location).or_insert(event.time.0);}
    }
    let mut places=Vec::new();let mut known=0u64;let mut total=0u64;let mut missing=false;
    for (place,found) in findings {
        let target=found.checked_add(10080).expect("knowledge week fits");
        if target>world.time.0 {continue;}
        let sample=context.days.iter().map(|(_,sample)|sample).chain(std::iter::once(world))
            .filter(|sample|sample.time.0>=target&&sample.time.0<=target.saturating_add(1440)&&sample.time<=world.time).min_by_key(|sample|sample.time.0);
        let Some(sample)=sample else {missing=true;places.push(json!({"place":place,"found_minute":found,"target_minute":target,"reason":"no verified daily snapshot at a week after discovery"}));continue;};
        let living:Vec<_>=sample.players.iter().filter(|person|person.is_alive()).collect();
        let holders=living.iter().filter(|person|knows_place(sample,person.id,place)).count();
        known+=holders as u64;total+=living.len() as u64;
        places.push(json!({"place":place,"found_minute":found,"target_minute":target,"sampled_minute":sample.time.0,"numerator":holders,"denominator":living.len()}));
    }
    let reason=if missing {Some("one or more hidden places lack a verified week-after-discovery snapshot")}
        else if places.is_empty() {Some("no hidden-place discovery has a complete week of follow-up")}else{None};
    rate(KNOWLEDGE_ROWS[5],day,Some(known),Some(total),1000,reason,json!({"unit":"share of living people pooled across eligible hidden places","places":places,"sampling":"first verified daily snapshot at or within a day after each discovery's seven-day anniversary"}))
}

fn knowledge_readings(context:&super::balance_markers::Context<'_>)->Vec<Value> {
    let mut rows=Vec::new();
    let gaps=[(0,"before-fight held danger beliefs are not captured; need actor/fight/held value and confidence at fight start"),
        (3,"useful-fact arrival at the fixed stage front is not captured; need holder, key, hops, use and attainment timestamps"),
        (6,"all tell attempts and false assertions are not captured; lie receipts alone have no telling denominator"),
        (8,"book lesson identities and subsequent recipe/fact applications are not joined by observer records"),
        (9,"historical useful-fact holder losses are not captured; terminal holdings cannot establish sole-holder extinction")];
    for day in [7,14,30] {
        let Some(world)=context.day(day) else {
            for marker in KNOWLEDGE_ROWS {rows.push(rate(marker,day,None,None,1000,Some("no verified snapshot at the requested day"),Value::Null));}
            continue;
        };
        for (index,reason) in gaps {rows.push(rate(KNOWLEDGE_ROWS[index],day,None,None,1000,Some(reason),json!({"sampled_minute":world.time.0})));}
        let total=world.players.iter().filter(|person|person.is_alive()).count() as u64;
        let from=world.time.0.saturating_sub(10080);
        let sales=named(world,"fact-sold",Some(from),world.time.0).chain(named(world,"guide-sold",Some(from),world.time.0)).count() as u64;
        rows.push(rate(KNOWLEDGE_ROWS[1],day,Some(sales),Some(total),100_000,None,json!({"unit":"paid knowledge-sale receipts per 100 living people","window":{"from_minute_exclusive":from,"through_minute_inclusive":world.time.0},"one_receipt_per_sold_fact_or_guide":true})));
        let careers:Vec<_>=[CareerName::Scout,CareerName::Broker].into_iter().filter_map(|name|world.content.runtime.career(name)).collect();
        let cohort:BTreeSet<_>=world.players.iter().filter(|person|person.is_alive()&&person.mind.career.is_some_and(|career|careers.contains(&career))).map(|person|person.id).collect();
        let capture=context.events.zip(context.trace_from_minute).filter(|(_,capture)|*capture<=from);
        let providers=capture.map(|(events,_)|events.iter().filter_map(|event|match event {
            TuningEvent::SupportUsed {time,provider,provider_action_at,kind:SupportKind::Told,..} if time.0>from&&time.0<=world.time.0&&provider_action_at.0>from&&provider_action_at.0<=time.0&&cohort.contains(provider)=>Some(*provider),_=>None,
        }).collect::<BTreeSet<_>>());
        rows.push(rate(KNOWLEDGE_ROWS[2],day,providers.as_ref().map(|providers|providers.len() as u64),Some(cohort.len() as u64),1000,
            if capture.is_some() {None}else{Some("typed fact-support capture does not cover the complete weekly window")},
            json!({"unit":"share of living current scouts and brokers","source":"typed Told support-use records, including paid facts conveyed by telling","window":{"from_minute_exclusive":from,"through_minute_inclusive":world.time.0},"telling_and_use_both_in_window":true})));
        let hidden:Vec<_>=world.content.locations.iter().filter(|place|place.hidden&&!world.content.is_retired(place.id))
            .filter(|place|world.content.floors.iter().enumerate().any(|(index,floor)|floor.locations.contains(&place.id)&&world.floors[index].opened.is_some())).collect();
        let discovered=hidden.iter().filter(|place|world.locations[place.id.index()].discovered).count();
        rows.push(rate(KNOWLEDGE_ROWS[4],day,Some(discovered as u64),Some(hidden.len() as u64),1000,None,json!({"unit":"share of authored hidden locations on open floors","sampled_minute":world.time.0})));
        rows.push(hidden_diffusion(context,world,day));
        let readers:BTreeSet<_>=named(world,"book-read",None,world.time.0)
            .flat_map(|event|event.actors.first().copied()).filter(|actor|world.players[actor.index()].is_alive()).collect();
        rows.push(rate(KNOWLEDGE_ROWS[7],day,Some(readers.len() as u64),Some(total),1000,None,json!({"unit":"share of living people with a retained successful authored book-read receipt","sampled_minute":world.time.0})));
    }
    rows
}

pub(super) fn observe(context:&super::balance_markers::Context<'_>)->Result<Vec<Value>> {
    let mut rows=route_readings(context)?;rows.extend(knowledge_readings(context));Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_knowledge_rates_keep_units_and_denominators() {
        let row=rate(KNOWLEDGE_ROWS[1],7,Some(3),Some(100),100_000,None,Value::Null);
        assert_eq!(row["status"],"observed");assert_eq!(row["value_milli"],3000);
        let empty=rate(KNOWLEDGE_ROWS[1],7,Some(0),Some(0),100_000,None,Value::Null);
        assert_eq!(empty["status"],"unobserved");assert!(empty["value_milli"].is_null());
    }

    #[test]
    fn marker_knowledge_route_sample_bounds_do_not_claim_exact_deadlines() {
        let row=route_time("First usable route to the boss room known",1,Some((3*1440,5*1440)),None,Value::Null);
        assert_eq!(row["value_milli"],5000);assert_eq!(row["details"]["minute_bounds"],json!([4320,7200]));
        let uncleared=route_time("The floor falls",1,None,Some("no verified floor-clear snapshot"),Value::Null);
        assert_eq!(uncleared["status"],"unobserved");assert!(uncleared["value_milli"].is_null());
    }

    #[test]
    fn marker_knowledge_rejects_corrupt_milestone_bounds() {
        assert!(bounds(&json!({"from_minute":20,"to_minute":10})).is_err());
        assert!(bounds(&json!({"from_minute":20})).is_err());assert_eq!(bounds(&Value::Null).unwrap(),None);
    }

    #[test]
    fn marker_knowledge_hidden_place_knowledge_is_subjective_and_confident() {
        let mut world=World::new(crate::test_support::content(),&a2_battle::BattlePack::default(),1);
        let place=world.content.locations.iter().find(|place|place.hidden&&!world.content.is_retired(place.id)).unwrap().id;
        let player=PlayerId(0);world.players[0].map=a2_sim::map::Map::default();world.players[0].beliefs.clear();world.locations[place.index()].discovered=true;
        assert!(!knows_place(&world,player,place),"global discovery does not give an actor knowledge");
        let kind=world.content.runtime.fact(FactName::LocationExists).unwrap();let threshold=world.content.tuning.assumption_confidence;
        world.players[0].beliefs.push(a2_sim::Belief {key:a2_sim::FactKey {kind,a:u32::from(place.0),b:0},value:1,
            confidence:a2_base::Permille::new(i32::from(threshold)-1),source:a2_sim::Source::Told(PlayerId(1)),hops:1,learned:world.time,contested:false});
        assert!(!knows_place(&world,player,place));
        world.players[0].beliefs[0].confidence=a2_base::Permille::new(i32::from(threshold));assert!(knows_place(&world,player,place));
        world.players[0].beliefs.clear();world.players[0].map.show(place);assert!(knows_place(&world,player,place));
    }
}
