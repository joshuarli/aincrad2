//! Subjective route milestones and saved knowledge evidence.
use super::Result;
use a2_base::{fixed::mul_div,ids::{BossId,CommitmentId,LocationId,PlayerId}};
use a2_content::runtime::{CareerName,FactName};
use a2_sim::World;
use a2_sim::state::{CPhase,Duty,OStatus};
use a2_protocol::Proposal;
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

#[derive(Default)]
struct Coordination {
    first_call:Option<u32>,first_muster:Option<u32>,calls:u64,mustered:u64,
    signers:u64,arrived:u64,pending_signers:u64,open_calls:u64,details:Vec<Value>,
}

// Attendance belongs to a particular accepted call, including its caller. A kept
// presence obligation remains an arrival even if that person later dies or leaves.
// The reading world's roster prevents later signups or outcomes leaking backward.
fn coordination(world:&World,boss:BossId,opening:u32)->Result<Coordination> {
    let calls:Vec<_>=world.standing.commitments.iter().filter(|call|call.proposal==Proposal::RaidSignup {boss}&&call.created.0>=opening&&call.created<=world.time).collect();
    let ids:BTreeSet<_>=calls.iter().map(|call|call.id).collect();let mut musters=BTreeMap::<CommitmentId,Vec<(u32,u32)>>::new();
    for event in named(world,"raid-formed",None,world.time.0) {
        let id=event.commitment.ok_or("raid-formed receipt lacks its signup commitment")?;
        let call=world.standing.commitments.get(id.index()).ok_or("raid-formed receipt names a missing signup commitment")?;
        if !matches!(call.proposal,Proposal::RaidSignup {..}) {return Err("raid-formed receipt names a non-raid commitment".into());}
        if ids.contains(&id)&&event.time.0>=opening {musters.entry(id).or_default().push((event.time.0,event.id.0));}
    }
    let mut result=Coordination::default();
    result.first_call=calls.iter().map(|call|call.created.0).min();
    result.first_muster=musters.values().flatten().map(|(minute,_)|*minute).min();
    for call in calls {
        let mut signers=BTreeSet::new();let mut arrived=BTreeSet::new();let mut pending=BTreeSet::new();let mut withdrawn=BTreeSet::new();let mut void=BTreeSet::new();let mut broken=BTreeSet::new();
        for obligation in call.obligations.iter().filter(|obligation|obligation.duty==Duty::BePresent) {
            signers.insert(obligation.who);
            match &obligation.status {
                OStatus::Met=>{arrived.insert(obligation.who);},OStatus::Pending=>{pending.insert(obligation.who);},
                OStatus::Withdrawn=>{withdrawn.insert(obligation.who);},OStatus::Void=>{void.insert(obligation.who);},OStatus::Broken(_)=>{broken.insert(obligation.who);},
            }
        }
        let formed=musters.contains_key(&call.id);
        result.calls+=1;result.mustered+=u64::from(formed);result.signers+=signers.len() as u64;result.arrived+=arrived.len() as u64;
        result.pending_signers+=pending.len() as u64;result.open_calls+=u64::from(call.phase==CPhase::Open&&!formed);
        result.details.push(json!({"call":call.id,"created_minute":call.created.0,"caller":call.created_by,"meeting_start_minute":call.window.start.0,
            "meeting_end_minute":call.window.end.0,"phase":call.phase,"signers":signers,"arrived":arrived,"pending":pending,
            "withdrawn":withdrawn,"void":void,"broken":broken,"muster_receipts":musters.get(&call.id).map(|receipts|receipts.iter().map(|(minute,receipt)|json!({"minute":minute,"receipt":receipt})).collect::<Vec<_>>())}));
    }
    Ok(result)
}

fn coordination_share(marker:&str,floor:u8,numerator:Option<u64>,denominator:Option<u64>,reason:Option<&str>,details:Value)->Value {
    let observed=reason.is_none()&&numerator.is_some()&&denominator.is_some_and(|count|count>0);
    json!({"section":ROUTE,"marker":marker,"floor":floor,"status":if observed {"observed"}else{"unobserved"},
        "numerator":numerator,"denominator":denominator,
        "value_milli":if observed {Some(mul_div(i64::try_from(numerator.unwrap()).expect("coordination count fits"),1000,i64::try_from(denominator.unwrap()).expect("coordination denominator fits")))}else{None},
        "reason":if observed {None}else{Some(reason.unwrap_or("zero denominator"))},"details":details})
}

fn readiness_samples(context:&super::balance_markers::Context<'_>,boss:BossId,opening:u32,end:&World)->Result<Vec<Value>> {
    let mut snapshots:Vec<_>=context.days.iter().map(|(_,world)|world).filter(|world|world.time.0>=opening&&world.time<=end.time).chain(std::iter::once(end)).collect();
    snapshots.sort_by_key(|world|world.time.0);snapshots.dedup_by_key(|world|world.time.0);
    let mut samples=Vec::new();
    for world in snapshots {
        let front=super::stage_health::front(world,boss);let mut fit=Vec::new();let mut routed=Vec::new();
        for id in front["fit"]["people"].as_array().ok_or("fitness observation lacks its person cohort")? {
            let id=PlayerId(u32::try_from(id.as_u64().ok_or("fitness observation has a noninteger person ID")?)?);fit.push(id);
            if a2_sim::agent::travel_minutes(&world.observe(id),&world.content,world.content.bosses[boss.index()].location).is_some() {routed.push(id);}
        }
        let calls:Vec<_>=world.standing.commitments.iter().filter(|call|call.proposal==Proposal::RaidSignup {boss}&&call.phase==CPhase::Open&&call.created<=world.time).map(|call|call.id).collect();
        let known_fitness=!front["definition"]["worst_nerve_levels_from"].is_null();let roster=world.content.bosses[boss.index()].raid_min_size;
        samples.push(json!({"minute":world.time.0,"fit_qualifiers":fit,"fit_qualifiers_with_subjective_route":routed,"open_calls":calls,"roster_ask":roster,
            "fitness_available":known_fitness,"ready_without_call":if known_fitness {Some(fit.len()>=usize::from(roster)&&!routed.is_empty()&&calls.is_empty())}else{None}}));
    }
    Ok(samples)
}

fn coordination_readings(context:&super::balance_markers::Context<'_>)->Result<Vec<Value>> {
    let saved=context.saved;let mut rows=Vec::new();
    for floor in 1..=3 {
        let definition=saved.content.floors.iter().enumerate().find(|(_,definition)|definition.number==floor);
        let boss=definition.and_then(|(_,definition)|definition.boss);
        let opening=definition.and_then(|(index,_)|saved.world.floors[index].opened).map(|opening|opening.at.0);
        let clear=saved.floors.iter().find(|clear|clear.floor==floor);let end=clear.map_or(&saved.world,|clear|&clear.world);
        let absent=if definition.is_none() {Some("floor is outside the saved pack")}
            else if boss.is_none() {Some("floor has no authored completion boss")}
            else if opening.is_none() {Some("floor never opened")}
            else if clear.is_none() {Some("no verified floor-clear snapshot")}else{None};
        let evidence=boss.zip(opening).map(|(boss,opening)|coordination(end,boss,opening)).transpose()?;
        let detail=json!({"window":{"from_minute_inclusive":opening,"through_minute_inclusive":end.time.0,"censored":clear.is_none()},
            "cohort":"accepted RaidSignup calls against this floor's completion boss; each call and each person within a call counted once; includes the caller",
            "calls":evidence.as_ref().map(|evidence|&evidence.details)});
        for (marker,minute) in [("First raid call",evidence.as_ref().and_then(|evidence|evidence.first_call)),("First muster",evidence.as_ref().and_then(|evidence|evidence.first_muster))] {
            let minutes=minute.zip(opening).map(|(minute,opening)|minute.saturating_sub(opening));
            rows.push(route_time(marker,floor,minutes.map(|minutes|(minutes,minutes)),absent.or(if minute.is_none() {Some("no matching call or muster observed in the floor window")}else{None}),detail.clone()));
        }
        let reason=absent.or_else(||evidence.as_ref().and_then(|evidence|if evidence.calls==0 {Some("no raid calls in the floor window")}
            else if evidence.open_calls>0 {Some("one or more calls have not resolved their formation by the reading")}else{None}));
        rows.push(coordination_share("Calls that muster",floor,evidence.as_ref().map(|evidence|evidence.mustered),evidence.as_ref().map(|evidence|evidence.calls),reason,detail.clone()));
        let reason=absent.or_else(||evidence.as_ref().and_then(|evidence|if evidence.signers==0 {Some("no accepted signup roster in the floor window")}
            else if evidence.pending_signers>0 {Some("one or more signers have no resolved attendance outcome by the reading")}else{None}));
        let mut arrivals=detail;arrivals["arrival_proof"]=json!("Met BePresent obligation at the reading; withdrawn, void and broken signups remain in the denominator; pending attendance censors the reading");
        rows.push(coordination_share("Signers who arrive",floor,evidence.as_ref().map(|evidence|evidence.arrived),evidence.as_ref().map(|evidence|evidence.signers),reason,arrivals));
        let samples=boss.zip(opening).map(|(boss,opening)|readiness_samples(context,boss,opening,end)).transpose()?;
        rows.push(route_time("Longest stretch with fit qualifiers enough for the boss's roster ask, a known route and no open call",floor,None,
            absent.or(Some("continuous fitness and subjective route transitions are not captured; daily samples cannot prove the longest interval")),
            json!({"window":{"from_minute_inclusive":opening,"through_minute_inclusive":end.time.0,"censored":clear.is_none()},"samples":samples,
                "predicate":"fit qualifier count meets the roster ask, at least one fit qualifier has a subjective route, and there is no open call against this boss",
                "capture_needed":"an initial readiness state plus timestamped updates at every fitness, level, route-knowledge and call-phase transition; complete coverage through the clear"})));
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
    let mut rows=route_readings(context)?;rows.extend(coordination_readings(context)?);rows.extend(knowledge_readings(context));Ok(rows)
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
        world.players[0].beliefs.push(a2_sim::Belief {learned_event:None,origin:None,evidence:Default::default(),key:a2_sim::FactKey {kind,a:u32::from(place.0),b:0},value:1,
            confidence:a2_base::Permille::new(i32::from(threshold)-1),source:a2_sim::Source::Told(PlayerId(1)),hops:1,learned:world.time,contested:false});
        assert!(!knows_place(&world,player,place));
        world.players[0].beliefs[0].confidence=a2_base::Permille::new(i32::from(threshold));assert!(knows_place(&world,player,place));
        world.players[0].beliefs.clear();world.players[0].map.show(place);assert!(knows_place(&world,player,place));
    }

    fn coordination_world()->World {
        let mut content=crate::test_support::content().clone();content.population.count=6;content.population.cast=false;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();world.time=a2_base::SimTime(200);world
    }

    fn call(world:&mut World,boss:BossId,created:u32,phase:CPhase,signers:&[(u32,OStatus)])->CommitmentId {
        let id=CommitmentId(u32::try_from(world.standing.commitments.len()).unwrap());
        world.standing.commitments.push(a2_sim::Commitment {id,created:a2_base::SimTime(created),created_by:PlayerId(signers[0].0),recipient:PlayerId(signers[0].0),
            proposal:Proposal::RaidSignup {boss},window:a2_protocol::Window {start:a2_base::SimTime(120),end:a2_base::SimTime(180)},location:Some(world.content.population.start),
            obligations:signers.iter().map(|(person,status)|a2_sim::Obligation {who:PlayerId(*person),duty:Duty::BePresent,status:status.clone()}).collect(),phase,via:None,receipt:None});
        id
    }

    fn muster(world:&mut World,call:CommitmentId,minute:u32,people:&[u32]) {
        let kind=world.content.chronicle_kinds.iter().find(|kind|kind.name=="raid-formed").unwrap().id;
        world.chronicle.push(a2_sim::ChronicleEvent {id:a2_base::ids::EventId(u32::try_from(world.chronicle.len()).unwrap()),time:a2_base::SimTime(minute),kind,
            actors:people.iter().copied().map(PlayerId).collect(),location:world.content.population.start,reasons:Vec::new(),item:None,commitment:Some(call),
            value:i32::try_from(people.len()).unwrap(),fact:None,second:None,expedition:None});
    }

    #[test]
    fn marker_knowledge_coordination_counts_calls_and_accepted_people_once() {
        let mut world=coordination_world();let boss=world.content.floors[0].boss.unwrap();let other=world.content.floors[1].boss.unwrap();
        let first=call(&mut world,boss,10,CPhase::Closed,&[(0,OStatus::Met),(1,OStatus::Met),(2,OStatus::Broken(a2_sim::BreakReason::NoShow))]);
        call(&mut world,boss,20,CPhase::Closed,&[(3,OStatus::Withdrawn)]);
        let unrelated=call(&mut world,other,30,CPhase::Closed,&[(4,OStatus::Met),(5,OStatus::Met)]);
        world.standing.commitments.get_mut(first.index()).expect("commitment remains mutable").obligations.push(a2_sim::Obligation {who:PlayerId(4),duty:Duty::Pay(5),status:OStatus::Met});
        muster(&mut world,first,120,&[0,1]);muster(&mut world,first,125,&[0,1]);muster(&mut world,unrelated,130,&[4,5]);
        world.players[0].life=a2_sim::Life::Dead {at:a2_base::SimTime(150),event:a2_base::ids::EventId(0)};
        let evidence=coordination(&world,boss,0).unwrap();
        assert_eq!((evidence.calls,evidence.mustered,evidence.signers,evidence.arrived),(2,1,4,2));
        assert_eq!((evidence.first_call,evidence.first_muster),(Some(10),Some(120)));assert_eq!(evidence.pending_signers,0);
        assert_eq!(evidence.details[0]["arrived"],json!([0,1]),"later death does not erase attendance");
        let later=coordination(&world,boss,15).unwrap();assert_eq!((later.calls,later.mustered,later.signers),(1,0,1));
    }

    #[test]
    fn marker_knowledge_coordination_rejects_unlinked_muster_receipts() {
        let mut world=coordination_world();muster(&mut world,CommitmentId(0),120,&[0,1]);
        let boss=world.content.floors[0].boss.unwrap();assert!(coordination(&world,boss,0).is_err());
    }

    fn saved_coordination(world:World,clear:Option<World>)->super::super::storage::SavedRun {
        use super::super::storage::{FloorSnapshot,RunMeta,SavedRun};
        let content=(*world.content).clone();let story=a2_story::StoryPack {world_fingerprint:content.fingerprint(),definition:a2_story::ProgramDef::default()};
        let boss=content.floors[0].boss.unwrap();
        let floors=clear.into_iter().map(|world|FloorSnapshot {floor:1,boss,time:world.time,world:world.into()}).collect();
        SavedRun {release:crate::test_support::binding(),root:std::path::PathBuf::new(),meta:RunMeta {run_mode:a2_sim::barrier::RunMode::Serial,format:super::super::storage::RUN_FORMAT,seed:world.seed,content_fingerprint:String::new(),battle_fingerprint:String::new(),code:String::new(),
            players:world.players.len() as u32,day_cap:30,end_reason:"running".into(),final_hash:String::new(),elapsed_micros:0,profile:None,floors:Vec::new()},
            battle:(*world.battle).clone(),text:a2_battle_text::NarrationPack::default(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},
            story_program:story.program().unwrap(),story,recognised:Default::default(),content,world:world.into(),inputs:Vec::new(),floors,decisions:Vec::new()}
    }

    #[test]
    fn marker_knowledge_pending_attendance_at_clear_is_not_replaced_by_later_success() {
        let mut clear=coordination_world();let boss=clear.content.floors[0].boss.unwrap();
        let formed=call(&mut clear,boss,10,CPhase::Closed,&[(0,OStatus::Met),(1,OStatus::Met)]);muster(&mut clear,formed,120,&[0,1]);
        let pending=call(&mut clear,boss,190,CPhase::Open,&[(2,OStatus::Pending)]);
        clear.standing.commitments.get_mut(pending.index()).expect("commitment remains mutable").window=a2_protocol::Window {start:a2_base::SimTime(250),end:a2_base::SimTime(280)};
        let mut later=clear.clone();later.time=a2_base::SimTime(300);later.standing.commitments.get_mut(pending.index()).expect("commitment remains mutable").phase=CPhase::Closed;
        later.standing.commitments.get_mut(pending.index()).expect("commitment remains mutable").obligations[0].status=OStatus::Met;muster(&mut later,pending,250,&[2]);
        let mut saved=saved_coordination(later,Some(clear));let progression=Value::Null;
        let context=super::super::balance_markers::Context {saved:&saved,events:None,trace_from_minute:None,passive_gate_records:false,progression:&progression,days:&[]};
        let rows=coordination_readings(&context).unwrap();
        let row=|name:&str|rows.iter().find(|row|row["marker"]==name&&row["floor"]==1).unwrap();
        assert_eq!(row("First raid call")["details"]["minute_bounds"],json!([10,10]));
        assert_eq!(row("First muster")["details"]["minute_bounds"],json!([120,120]));
        assert_eq!(row("Calls that muster")["numerator"],1);assert_eq!(row("Calls that muster")["denominator"],2);
        assert_eq!(row("Calls that muster")["status"],"unobserved");assert!(row("Calls that muster")["value_milli"].is_null());
        assert_eq!(row("Signers who arrive")["numerator"],2);assert_eq!(row("Signers who arrive")["denominator"],3);assert_eq!(row("Signers who arrive")["status"],"unobserved");
        saved.floors.clear();
        let context=super::super::balance_markers::Context {saved:&saved,events:None,trace_from_minute:None,passive_gate_records:false,progression:&progression,days:&[]};
        let rows=coordination_readings(&context).unwrap();assert!(rows.iter().filter(|row|row["floor"]==1).all(|row|row["status"]=="unobserved"&&row["reason"]=="no verified floor-clear snapshot"));
    }

    #[test]
    fn marker_knowledge_ready_snapshots_cannot_prove_continuous_readiness() {
        let mut clear=coordination_world();let boss=clear.content.floors[0].boss.unwrap();let ask=clear.content.bosses[boss.index()].raid_min_level;
        for person in &mut clear.players {person.body.level=u8::try_from(ask).unwrap();person.body.location=clear.content.bosses[boss.index()].location;person.body.hp=person.body.hp_max;person.nerve.stress=0;}
        let mut earlier=clear.clone();earlier.time=a2_base::SimTime::ZERO;clear.time=a2_base::SimTime(10000);let saved=saved_coordination(clear.clone(),Some(clear));let progression=Value::Null;let days=vec![(0,earlier)];
        let context=super::super::balance_markers::Context {saved:&saved,events:None,trace_from_minute:None,passive_gate_records:false,progression:&progression,days:&days};
        let rows=coordination_readings(&context).unwrap();let row=rows.iter().find(|row|row["marker"]=="Longest stretch with fit qualifiers enough for the boss's roster ask, a known route and no open call"&&row["floor"]==1).unwrap();
        assert_eq!(row["status"],"unobserved");assert!(row["value_milli"].is_null());
        let samples=row["details"]["evidence"]["samples"].as_array().unwrap();assert_eq!(samples.len(),2);
        assert!(samples.iter().all(|sample|sample["ready_without_call"]==true));
    }
}
