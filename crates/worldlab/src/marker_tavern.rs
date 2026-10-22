//! Saved observations of taverns: who keeps them, the beds they let, the tabs they stand,
//! the nights they hold, and the feuding guilds' members who meet at neutral houses.
use super::Result;
use a2_sim::World;
use a2_sim::state::{OStatus, Player};
use a2_sim::tuning_trace::TuningEvent;
use serde_json::{json,Value};
use std::collections::BTreeSet;

pub(super) const SECTION:&str="Taverns";
pub(super) const ROWS:&[&str]=&[
    "Taverns with a keeper, of those in a town where somebody is",
    "Tavern beds a keeper let to travellers, of the beds they let in the week",
    "Tabs that fell due in the week and were paid",
    "Living people who sat in on a house night in the week",
    "Members of guilds at feud who met at a neutral tavern",
];

fn reading(marker:&str,day:u32,numerator:Option<u64>,denominator:Option<u64>,reason:Option<&str>)->Value {
    let valid=reason.is_none()&&numerator.is_some()&&denominator.is_some_and(|count|count>0);
    let reason=if valid {None}else{Some(reason.unwrap_or("zero denominator"))};
    let value=valid.then(||i64::try_from(numerator.unwrap()*1000/denominator.unwrap()).expect("a tavern rate fits"));
    json!({"section":SECTION,"marker":marker,"day":day,"status":if valid {"observed"}else{"unobserved"},"numerator":numerator,"denominator":denominator,"value_milli":value,"reason":reason})
}
fn count(marker:&str,day:u32,numerator:usize,denominator:usize)->Value {reading(marker,day,Some(numerator as u64),Some(denominator as u64),None)}

/// The minutes of the week ending with `day`.
fn week(day:u32)->(u32,u32) {let end=day*a2_base::time::MINUTES_PER_DAY;(end.saturating_sub(7*a2_base::time::MINUTES_PER_DAY),end)}
fn told<'a>(world:&'a World,name:&'a str,(from,to):(u32,u32))->impl Iterator<Item=&'a a2_sim::state::ChronicleEvent>+'a {
    world.chronicle.iter().filter(move|event|event.time.0>from&&event.time.0<=to&&world.content.chronicle_kinds[event.kind.index()].name==name)
}

fn at_day(world:&World,events:Option<&[TuningEvent]>,from:Option<u32>,day:u32)->Vec<Value> {
    let span=week(day);
    let occupied=|location:a2_base::ids::LocationId|world.players.iter().any(|person|person.is_alive()&&person.body.location==location);
    let houses:Vec<usize>=(0..world.taverns.len()).filter(|index|occupied(world.content.towns[*index].location)).collect();
    let kept=houses.iter().filter(|index|world.taverns[**index].keeper.is_some()).count();
    let beds=match (events,from) {
        (Some(events),Some(from)) if from<=span.0=>{
            let lets:Vec<_>=events.iter().filter_map(|event|match event {TuningEvent::RoomLet {time,location,home,..} if time.0>span.0&&time.0<=span.1=>Some((*location,*home)),_=>None}).collect();
            count(ROWS[1],day,lets.iter().filter(|(at,home)|*home!=Some(*at)).count(),lets.len())
        },
        _=>reading(ROWS[1],day,None,None,Some("the tuning trace does not cover the week")),
    };
    // A tab is the commitment its running names; it fell due when its window closed.
    let due:Vec<OStatus>=world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="tab-run-up").filter_map(|event|event.commitment)
        .map(|tab|world.standing.commitments.get(tab.index()).expect("commitment ID is valid")).filter(|tab|tab.window.end.0>span.0&&tab.window.end.0<=span.1).map(|tab|tab.obligations[0].status.clone()).collect();
    let paid=due.iter().filter(|status|**status==OStatus::Met).count();
    let sat_in:BTreeSet<_>=told(world,"house-event-held",span).flat_map(|event|event.actors.iter().skip(1).copied()).collect();
    let living=world.players.iter().filter(|person|person.is_alive()).count();
    let feuding=|person:&Player|person.is_alive()&&person.group.is_some_and(|member|world.groups.iter().any(|other|other.id!=member.group&&world.feuding(member.group,other.id)));
    let at_feud=world.players.iter().filter(|person|feuding(person)).count();
    let met:BTreeSet<_>=told(world,"met-on-neutral-ground",(0,span.1)).flat_map(|event|event.actors.iter().copied()).filter(|person|feuding(&world.players[person.index()])).collect();
    vec![count(ROWS[0],day,kept,houses.len()),beds,count(ROWS[2],day,paid,due.len()),count(ROWS[3],day,sat_in.len(),living),count(ROWS[4],day,met.len(),at_feud)]
}

pub(super) fn observe(context:&super::balance_markers::Context<'_>)->Result<Vec<Value>> {
    let mut rows=Vec::new();
    for day in [7,14,30] {
        match context.day(day) {
            Some(world)=>rows.extend(at_day(world,context.events,context.trace_from_minute,day)),
            None=>rows.extend(ROWS.iter().map(|marker|reading(marker,day,None,None,Some("no verified snapshot at the requested day")))),
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tavern_reading_is_unobserved_without_a_denominator_and_a_rate_otherwise() {
        let none=count(ROWS[2],7,0,0);
        assert_eq!((none["status"].as_str(),none["value_milli"].is_null()),(Some("unobserved"),true));
        let half=count(ROWS[0],14,1,2);
        assert_eq!((half["status"].as_str(),half["value_milli"].as_i64(),half["section"].as_str()),(Some("observed"),Some(500),Some(SECTION)));
        assert_eq!(week(7),(0,7*1440));
    }
}
