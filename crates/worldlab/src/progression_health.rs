//! Passive progression milestones and losses between a floor opening and its clear.
use super::*;
use a2_base::ids::{BossId,LocationId};
use a2_content::runtime::FactName;
use a2_protocol::{Observation,Proposal};
use a2_sim::tuning_trace::TuningEvent;
use serde_json::{Value,json};

#[derive(Clone,Debug,Serialize,Deserialize)]
struct Milestone {
    from_minute:u32,
    to_minute:u32,
    exact:bool,
    actors:Vec<PlayerId>,
    receipt:Option<EventId>,
}
impl Milestone {
    fn sampled(from:u32,to:u32,actors:Vec<PlayerId>)->Self {Self {from_minute:from,to_minute:to,exact:from==to,actors,receipt:None}}
    fn receipt(event:&a2_sim::ChronicleEvent)->Self {Self {from_minute:event.time.0,to_minute:event.time.0,exact:true,actors:event.actors.clone(),receipt:Some(event.id)}}
}

#[derive(Clone,Debug,Serialize,Deserialize)]
struct BossMilestones {
    boss:BossId,
    floor:u8,
    room:LocationId,
    required_level:u16,
    opened_minute:Option<u32>,
    cleared_minute:Option<u32>,
    first_any_eligible:Option<Milestone>,
    first_on_floor_eligible:Option<Milestone>,
    first_room_known:Option<Milestone>,
    first_eligible_room_known:Option<Milestone>,
    first_eligible_route:Option<Milestone>,
    first_usable_route:Option<Milestone>,
    first_half_front_route:Option<Milestone>,
    route_samples:Vec<RouteSample>,
    first_discovery:Option<Milestone>,
    first_raid_call:Option<Milestone>,
}

#[derive(Default)]
struct Candidates {
    eligible:Vec<PlayerId>,on_floor:Vec<PlayerId>,known:Vec<PlayerId>,eligible_known:Vec<PlayerId>,route:Vec<PlayerId>,
    usable:Vec<PlayerId>,front:usize,front_route:Vec<PlayerId>,
}
impl Candidates {
    fn append(&mut self,mut later:Self) {
        self.eligible.append(&mut later.eligible);self.on_floor.append(&mut later.on_floor);self.known.append(&mut later.known);
        self.eligible_known.append(&mut later.eligible_known);self.route.append(&mut later.route);self.usable.append(&mut later.usable);
        self.front+=later.front;self.front_route.append(&mut later.front_route);
    }
}

#[derive(Clone,Debug,Serialize,Deserialize)]
struct RouteSample {from_minute:u32,to_minute:u32,front:usize,front_route:usize}

/// First occurrences and route diffusion counts are passive samples, with no world snapshots.
#[derive(Clone,Debug,Serialize,Deserialize)]
pub(super) struct Recorder {
    initial_minute:u32,
    sampled_through_minute:u32,
    chronicle_cursor:usize,
    location_floors:Vec<u8>,
    bosses:Vec<BossMilestones>,
}
impl Recorder {
    pub(super) fn new(world:&World)->Self {
        let bosses=world.content.bosses.iter().filter_map(|boss|{
            let floor=world.content.runtime.floor_of(boss.location);
            (floor>0&&!world.content.is_retired(boss.id)).then_some(BossMilestones {boss:boss.id,floor,room:boss.location,required_level:boss.raid_min_level,
                opened_minute:None,cleared_minute:None,first_any_eligible:None,first_on_floor_eligible:None,first_room_known:None,
                first_eligible_room_known:None,first_eligible_route:None,first_usable_route:None,first_half_front_route:None,route_samples:Vec::new(),first_discovery:None,first_raid_call:None})
        }).collect();
        let location_floors=world.content.locations.iter().map(|location|world.content.runtime.floor_of(location.id)).collect();
        let mut recorder=Self {initial_minute:world.time.0,sampled_through_minute:world.time.0,chronicle_cursor:0,location_floors,bosses};
        recorder.sample(world);recorder
    }

    pub(super) fn consume_events(&mut self,events:&[TuningEvent]) {
        for event in events {
            if let TuningEvent::XpGain {time,player,location,level_before,level_after,..}=event {
                for boss in &mut self.bosses {
                    if u16::from(*level_before)<boss.required_level&&u16::from(*level_after)>=boss.required_level&&boss.cleared_minute.is_none_or(|clear|time.0<=clear) {
                        if boss.first_any_eligible.as_ref().is_none_or(|mark|time.0<mark.to_minute) {boss.first_any_eligible=Some(Milestone::sampled(time.0,time.0,vec![*player]));}
                        // A crossing proves this actor qualified here; someone already
                        // eligible could have arrived since the last floor observation.
                        if self.location_floors[location.index()]==boss.floor&&boss.first_on_floor_eligible.as_ref().is_none_or(|mark|time.0<mark.to_minute) {boss.first_on_floor_eligible=Some(Milestone::sampled(self.sampled_through_minute,time.0,vec![*player]));}
                    }
                }
            }
        }
    }

    pub(super) fn sample(&mut self,world:&World) {
        assert!(world.time.0>=self.sampled_through_minute,"progression samples must be chronological");
        assert!(world.chronicle.len()>=self.chronicle_cursor,"progression chronicle cannot shrink");
        let from=self.sampled_through_minute;let to=world.time.0;
        for boss in &mut self.bosses {
            boss.opened_minute=world.content.floors.iter().position(|floor|floor.number==boss.floor)
                .and_then(|index|world.floors[index].opened).map(|opening|opening.at.0);
            boss.cleared_minute=world.bosses[boss.boss.index()].fallen.map(|(time,_)|time.0);
            if let Some(clear)=boss.cleared_minute {
                for mark in [&mut boss.first_any_eligible,&mut boss.first_on_floor_eligible] {if mark.as_ref().is_some_and(|mark|mark.to_minute>clear) {*mark=None;}}
            }
        }
        // Each new event is classified once rather than once per boss: a run's day holds tens of
        // thousands of events and the pack many bosses.
        for event in world.chronicle.range(self.chronicle_cursor..) {
            let kind=world.content.chronicle_kinds[event.kind.index()].name.as_str();
            if kind!="discovery"&&kind!="raid-announced" {continue;}
            for boss in &mut self.bosses {
                if boss.first_discovery.is_none()&&kind=="discovery"&&event.location==boss.room {boss.first_discovery=Some(Milestone::receipt(event));}
                if boss.first_raid_call.is_none()&&kind=="raid-announced"&&event.commitment.and_then(|id|world.standing.commitments.get(id.index()))
                    .is_some_and(|commitment|matches!(commitment.proposal,Proposal::RaidSignup {boss:target} if target==boss.boss)) {boss.first_raid_call=Some(Milestone::receipt(event));}
            }
        }
        // Observing a person is independent of observing another, so living people are read in
        // consecutive runs on the tools' workers and each run's finds are appended in run order,
        // which is the order one pass over the people would have found them in.
        let living:Vec<&a2_sim::state::Player>=world.players.iter().filter(|player|player.is_alive()).collect();
        let runs:Vec<&[&a2_sim::state::Player]>=living.chunks(living.len().div_ceil(16).max(1)).collect();
        let bosses=&self.bosses;
        let mut candidates:Vec<Candidates>=(0..bosses.len()).map(|_|Candidates::default()).collect();
        for found_by_run in a2_base::native_parallel::map(&runs,|people|{
            let mut candidates:Vec<Candidates>=(0..bosses.len()).map(|_|Candidates::default()).collect();
            for player in people.iter().copied() {
            // One temporary subjective view serves every boss; it is dropped before
            // observing the next actor, keeping sampling work and memory bounded.
            let mut observed=None;
            for (boss,found) in bosses.iter().zip(&mut candidates) {
                if boss.cleared_minute.is_some_and(|clear|clear<to) {continue;}
                let qualifies=u16::from(player.body.level)>=boss.required_level;
                let here=world.content.runtime.floor_of(player.body.location)==boss.floor;
                if qualifies {if boss.first_any_eligible.is_none() {found.eligible.push(player.id);}if here&&boss.first_on_floor_eligible.is_none() {found.on_floor.push(player.id);}}
                if boss.opened_minute.is_none() {continue;}
                if qualifies {found.front+=1;}
                // Building a view is the sample's main cost, so a person is observed only when this
                // boss still has a milestone this person could set, or the front count needs the route.
                let wants_known=boss.first_room_known.is_none()||(qualifies&&here&&boss.first_eligible_room_known.is_none());
                let wants_route=qualifies||boss.first_usable_route.is_none();
                if !wants_known&&!wants_route {continue;}
                let view=observed.get_or_insert_with(||world.observe(player.id));
                if wants_known&&knows_room(view,&world.content,boss.room) {if boss.first_room_known.is_none() {found.known.push(player.id);}if qualifies&&here&&boss.first_eligible_room_known.is_none() {found.eligible_known.push(player.id);}}
                if wants_route&&a2_sim::agent::travel_minutes(view,&world.content,boss.room).is_some() {
                    if boss.first_usable_route.is_none() {found.usable.push(player.id);}
                    if qualifies {found.front_route.push(player.id);if here&&boss.first_eligible_route.is_none() {found.route.push(player.id);}}
                }
            }
            }
            candidates
        }) {
            for (total,found) in candidates.iter_mut().zip(found_by_run) {total.append(found);}
        }
        for (boss,found) in self.bosses.iter_mut().zip(candidates) {
            for (slot,actors) in [(&mut boss.first_any_eligible,found.eligible),(&mut boss.first_on_floor_eligible,found.on_floor),(&mut boss.first_room_known,found.known),
                (&mut boss.first_eligible_room_known,found.eligible_known),(&mut boss.first_eligible_route,found.route),(&mut boss.first_usable_route,found.usable)] {
                if slot.is_none()&&!actors.is_empty() {*slot=Some(Milestone::sampled(from,to,actors));}
            }
            if boss.opened_minute.is_some()&&boss.cleared_minute.is_none_or(|clear|clear>=to) {
                boss.route_samples.push(RouteSample {from_minute:from,to_minute:to,front:found.front,front_route:found.front_route.len()});
                if boss.first_half_front_route.is_none()&&found.front>0&&found.front_route.len()*2>=found.front {
                    boss.first_half_front_route=Some(Milestone::sampled(from,to,found.front_route));
                }
            }
        }
        self.chronicle_cursor=world.chronicle.len();self.sampled_through_minute=to;
    }

    pub(super) fn report(&self)->Value {
        json!({"format":2,"available":true,"initial_minute":self.initial_minute,"sampled_through_minute":self.sampled_through_minute,
            "observation":"first sampled qualifying state; bounds are previous sample through current sample, and transient states between samples may be missed; receipt milestones are exact",
            "criteria":{"eligibility":"living and level >= authored raid_min_level; no gear, readiness or willingness requirement",
                "on_floor":"current location belongs to boss floor", "room_known":"subjective map, perception or confident location/route belief",
                "route":"agent travel_minutes from own observation; subjective usable route from current location",
                "front_route":"all living people at or above this boss's authored level ask, wherever they currently stand"},
            "bosses":self.bosses.iter().map(|boss|json!({"boss_id":boss.boss,"floor":boss.floor,"room":boss.room,"required_level":boss.required_level,
                "opened_minute":boss.opened_minute,"cleared_minute":boss.cleared_minute,"censored_at_minute":if boss.cleared_minute.is_none(){Some(self.sampled_through_minute)}else{None},
                "first_any_eligible":boss.first_any_eligible,"first_on_floor_eligible":boss.first_on_floor_eligible,"first_room_known":boss.first_room_known,
                "first_eligible_room_known":boss.first_eligible_room_known,"first_eligible_route":boss.first_eligible_route,
                "first_usable_route":boss.first_usable_route,"first_half_front_route":boss.first_half_front_route,"route_samples":boss.route_samples,
                "first_discovery":boss.first_discovery,"first_raid_call":boss.first_raid_call,
                "eligible_to_discovery_delay":delay(boss.first_on_floor_eligible.as_ref(),boss.first_discovery.as_ref()),
                "eligible_to_room_knowledge_delay":delay(boss.first_on_floor_eligible.as_ref(),boss.first_eligible_room_known.as_ref()),
                "eligible_to_subjective_route_delay":delay(boss.first_on_floor_eligible.as_ref(),boss.first_eligible_route.as_ref())})).collect::<Vec<_>>()})
    }
}

fn knows_room(view:&Observation,content:&Content,room:LocationId)->bool {
    let id=u32::from(room.0);let threshold=content.tuning.assumption_confidence;
    room==view.me.location||view.here.routes.iter().any(|route|route.to==room)||view.map.places.contains(&room)
        ||view.map.ways.iter().any(|way|way.from==room||way.to==room)
        ||content.runtime.fact(FactName::LocationExists).and_then(|kind|view.beliefs.iter().find(|belief|belief.fact.kind==kind&&belief.fact.a==id&&belief.fact.b==0))
            .is_some_and(|belief|belief.value!=0&&belief.confidence.get()>=threshold)
        ||content.runtime.fact(FactName::Route).is_some_and(|kind|view.beliefs.iter().any(|belief|belief.fact.kind==kind&&belief.value>0&&belief.confidence.get()>=threshold&&(belief.fact.a==id||belief.fact.b==id)))
}

fn delay(start:Option<&Milestone>,end:Option<&Milestone>)->Value {
    match (start,end) {
        (Some(start),Some(end))=>json!({"available":true,"min_minutes":i64::from(end.from_minute)-i64::from(start.to_minute),
            "max_minutes":i64::from(end.to_minute)-i64::from(start.from_minute),"unit":"elapsed minutes; negative discovery delay means discovery preceded eligibility"}),
        _=>json!({"available":false,"reason":"one or both milestones were not observed"}),
    }
}

fn in_window(minute:u32,from:u32,to:u32)->bool {minute>from&&minute<=to}

fn receipts(world:&World,kind:&str,from:u32,to:u32)->Vec<Value> {
    world.chronicle.iter().filter(|event|in_window(event.time.0,from,to)&&world.content.chronicle_kinds[event.kind.index()].name==kind)
        .map(|event|json!({"receipt":event.id,"minute":event.time.0,"actors":event.actors,"location":event.location,"value":event.value})).collect()
}

fn deaths(world:&World,from:u32,to:u32)->Vec<Value> {
    world.players.iter().filter_map(|player|match player.life {a2_sim::Life::Dead {at,event} if in_window(at.0,from,to)=>Some(json!({"player":player.id,"minute":at.0,"receipt":event})),_=>None}).collect()
}

fn injury_delta(before:Option<&World>,after:&World,from:u32)->Value {
    let initial=from==0;
    if before.is_none()&&!initial {return json!({"available":false,"reason":"no verified snapshot at floor opening"});}
    let a=&after.combat_metrics.injuries;let b=before.map(|world|&world.combat_metrics.injuries);
    let diff=|end:u32,start:u32|end.checked_sub(start).expect("cumulative injury counter cannot shrink");
    json!({"available":true,"permanent":diff(a.permanent,b.map_or(0,|counts|counts.permanent)),"serious":diff(a.serious,b.map_or(0,|counts|counts.serious)),
        "light":diff(a.light,b.map_or(0,|counts|counts.light)),"unit":"new injuries carried out alive from combat, including players who died later; excludes dungeon-only injury and healing"})
}

fn clipped_minutes(start:u32,end:u32,from:u32,to:u32)->u32 {end.min(to).saturating_sub(start.max(from))}

fn exposed(content:&Content,action:&a2_protocol::Action,location:LocationId)->bool {
    use a2_protocol::Action;
    match action {
        Action::Hunt {..}|Action::Explore=>content.locations[location.index()].encounter_table.is_some()&&content.locations[location.index()].encounters_per_hour>0,
        Action::Forage {..}=>content.locations[location.index()].encounter_table.is_some()&&content.locations[location.index()].encounters_per_hour>0&&content.medicine.forage_encounters>0,
        Action::Travel {to}=>content.edges.iter().any(|edge|((edge.from==location&&edge.to==*to)||(edge.from==*to&&edge.to==location))&&edge.encounter_rate>0),
        Action::FightBoss=>true,
        _=>false,
    }
}

fn actor_minutes(spans:&[(PlayerId,u32,u32)])->u64 {
    let mut sorted=spans.to_vec();sorted.sort_unstable();
    let mut total=0u64;let mut last=None;
    for (player,start,end) in sorted {
        let from=match last {Some((actor,until)) if actor==player=>start.max(until),_=>start};
        total+=u64::from(end.saturating_sub(from));last=Some((player,end.max(from)));
    }
    total
}

fn episode_costs(content:&Content,events:Option<&[TuningEvent]>,from:u32,to:u32)->(Value,Value) {
    let Some(events)=events else {return (json!({"available":false,"reason":"run has no typed episode observation"}),json!({"available":false,"reason":"run has no typed episode observation"}));};
    let mut recovery=BTreeMap::<&str,Vec<(PlayerId,u32,u32)>>::new();let mut combat=Vec::new();let mut seen=hashbrown::HashSet::new();
    let mut combat_ticks=0u64;let mut encounters=0usize;
    for event in events {
        match event {
            TuningEvent::Episode {player,episode,action,location,observed_from,end,..}=>{
                assert!(seen.insert((*player,*episode)),"duplicate actor episode observation");
                let start=observed_from.0.max(from);let finish=end.0.min(to);
                if clipped_minutes(observed_from.0,end.0,from,to)==0 {continue;}
                let category=match action {a2_protocol::Action::Treat {..}=>Some("treatment"),a2_protocol::Action::RestToHeal {..}=>Some("rest_to_heal"),_=>None};
                if let Some(category)=category {recovery.entry(category).or_default().push((*player,start,finish));}
                if exposed(content,action,*location) {combat.push((*player,start,finish));}
            }
            TuningEvent::Encounter {time,combat_ticks:ticks,..} if in_window(time.0,from,to)=>{combat_ticks+=u64::from(*ticks);encounters+=1;}
            _=>{},
        }
    }
    let spans:Vec<_>=recovery.values().flatten().copied().collect();
    (json!({"available":true,"actor_minutes":actor_minutes(&spans),"by_action_actor_minutes":recovery.iter().map(|(name,spans)|(*name,actor_minutes(spans))).collect::<BTreeMap<_,_>>(),
        "cohort":"all observed actor episodes; treatment labor belongs to the acting person, rest_to_heal to the patient", "unit":"observed actor minutes, clipped to the floor window; overlapping spans per actor counted once"}),
    json!({"available":true,"actor_minutes":actor_minutes(&combat),"actor_hours_milli":a2_base::fixed::mul_div(i64::try_from(actor_minutes(&combat)).expect("exposure fits"),1000,60),
        "actor_encounters":encounters,"actor_combat_ticks":combat_ticks,
        "cohort":"all observed actor episodes: hunt, explore and forage at encounter locations, travel on encounter-bearing edges, and fight-boss",
        "unit":"exposed activity time in actor minutes, including time without an encounter; engine combat ticks are separate and have no world-minute conversion"}))
}

pub(super) fn observe(saved:&SavedRun,history:Option<&Value>,events:Option<&[TuningEvent]>)->Result<Value> {
    let world=&saved.world;
    let floors:Vec<_>=saved.content.floors.iter().enumerate().map(|(index,floor)|{
        let Some(opened)=world.floors[index].opened else {return json!({"floor":floor.number,"available":false,"reason":"floor never opened"});};
        let clear=saved.floors.iter().find(|snapshot|snapshot.floor==floor.number);
        let end=clear.map_or(world,|snapshot|&snapshot.world);let from=opened.at.0;let to=end.time.0;
        let before=saved.floors.iter().find(|snapshot|snapshot.time.0==from).map(|snapshot|&*snapshot.world);
        let deaths=deaths(world,from,to);
        let lasting=receipts(world,"lasting-injury",from,to);
        let (recovery,exposure)=episode_costs(&saved.content,events,from,to);
        let denominator=exposure["actor_minutes"].as_i64();
        let death_rate=denominator.filter(|minutes|*minutes>0).map(|minutes|a2_base::fixed::mul_div(deaths.len() as i64,60_000,minutes));
        json!({"floor":floor.number,"available":true,"window":{"from_minute":from,"to_minute":to,"bounds":"(opening, clear or horizon]","censored":clear.is_none()},
            "cohort":"all initial players in the run, regardless of current floor; incidents during the preparation window",
            "deaths":{"count":deaths.len(),"receipts":deaths},"lasting_injuries":{"count":lasting.len(),"receipts":lasting,"unit":"lasting-injury chronicle receipts; not all injuries"},
            "combat_injury_incidence":injury_delta(before,end,from),"recovery_time":recovery,"combat_exposure":exposure,
            "deaths_per_exposed_actor_hour":{"numerator":deaths.len(),"denominator_actor_minutes":denominator,"value_milli":death_rate,
                "unit":"all preparation-window deaths per combat-exposed actor hour", "unavailable":if death_rate.is_some(){None}else{Some(if denominator==Some(0){"zero denominator"}else{"missing exposure observation"})}}})
    }).collect();
    Ok(json!({"route_discovery":history.cloned().unwrap_or_else(||json!({"available":false,"reason":"run has no progression sampling sidecar; terminal truth cannot reconstruct subjective milestones"})),"preparation_losses":floors}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world()->World {World::new(crate::test_support::content(),&a2_battle::BattlePack::default(),1)}

    #[test]
    fn truth_room_discovery_does_not_create_a_subjective_route() {
        let mut world=world();let boss=world.content.bosses.iter().find(|boss|!boss.field&&!world.content.is_retired(boss.id)).unwrap().clone();
        let floor=world.content.runtime.floor_of(boss.location);
        let start=world.content.locations.iter().find(|location|world.content.runtime.floor_of(location.id)==floor&&location.id!=boss.location).unwrap().id;
        for player in &mut world.players {player.body.level=u8::try_from(boss.raid_min_level).unwrap();player.body.location=start;player.map=a2_sim::map::Map::default().into();player.beliefs.clear();}
        world.locations[boss.location.index()].discovered=true;
        let recorder=Recorder::new(&world);let report=recorder.report();
        let row=report["bosses"].as_array().unwrap().iter().find(|row|row["boss_id"]==json!(boss.id)).unwrap();
        assert!(!row["first_on_floor_eligible"].is_null());assert!(row["first_eligible_route"].is_null());assert!(row["first_room_known"].is_null());
    }

    #[test]
    fn route_diffusion_uses_living_qualifiers_and_records_uncertain_sample_bounds() {
        let mut world=world();let boss=world.content.bosses[world.content.floors[0].boss.unwrap().index()].clone();
        // Level 1 is the least a person has, and below what the lord asks.
        assert!(boss.raid_min_level>1);
        for player in &mut world.players {player.body.level=1;player.map=a2_sim::map::Map::default().into();player.beliefs.clear();}
        world.players[0].body.location=boss.location;
        for index in [1,2,3] {world.players[index].body.level=u8::try_from(boss.raid_min_level).unwrap();}
        world.players[3].life=a2_sim::Life::Dead {at:SimTime::ZERO,event:EventId(0)};
        let hash=world.hash();let mut recorder=Recorder::new(&world);assert_eq!(world.hash(),hash);
        let report=recorder.report();let row=report["bosses"].as_array().unwrap().iter().find(|row|row["boss_id"]==json!(boss.id)).unwrap();
        assert_eq!(row["first_usable_route"]["actors"],json!([0]));assert!(row["first_half_front_route"].is_null());
        assert_eq!(row["route_samples"][0]["front"],2);assert_eq!(row["route_samples"][0]["front_route"],0);
        world.time=SimTime(100);world.players[1].body.location=boss.location;
        let hash=world.hash();recorder.sample(&world);assert_eq!(world.hash(),hash);
        let report=recorder.report();let row=report["bosses"].as_array().unwrap().iter().find(|row|row["boss_id"]==json!(boss.id)).unwrap();
        assert_eq!(row["first_half_front_route"]["actors"],json!([1]));
        assert_eq!(row["first_half_front_route"]["from_minute"],0);assert_eq!(row["first_half_front_route"]["to_minute"],100);
        assert_eq!(row["route_samples"][1]["front"],2);assert_eq!(row["route_samples"][1]["front_route"],1);
    }

    #[test]
    fn first_sample_bounds_preserve_eligibility_and_discovery_order() {
        let mut world=world();let boss=world.content.bosses.iter().find(|boss|!boss.field&&!world.content.is_retired(boss.id)).unwrap().clone();
        // Level 1 is the least a person has, and below what the lord asks.
        assert!(boss.raid_min_level>1);
        for player in &mut world.players {player.body.level=1;}
        let mut recorder=Recorder::new(&world);world.time=SimTime(100);
        world.players[0].body.level=u8::try_from(boss.raid_min_level).unwrap();world.players[0].body.location=boss.location;
        let kind=world.content.chronicle_kinds.iter().find(|kind|kind.name=="discovery").unwrap().id;
        world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(world.chronicle.len() as u32),time:SimTime(75),kind,actors:vec![PlayerId(0)],location:boss.location,reasons:Vec::new(),item:None,commitment:None,fact:None,value:0,second:None,expedition:None});
        recorder.sample(&world);let report=recorder.report();let row=report["bosses"].as_array().unwrap().iter().find(|row|row["boss_id"]==json!(boss.id)).unwrap();
        assert_eq!(row["first_on_floor_eligible"]["from_minute"],0);assert_eq!(row["first_on_floor_eligible"]["to_minute"],100);
        assert_eq!(row["first_discovery"]["from_minute"],75);assert_eq!(row["eligible_to_discovery_delay"]["min_minutes"],-25);assert_eq!(row["eligible_to_discovery_delay"]["max_minutes"],75);
        world.time=SimTime(200);recorder.sample(&world);let later=recorder.report();let later=later["bosses"].as_array().unwrap().iter().find(|row|row["boss_id"]==json!(boss.id)).unwrap();
        assert_eq!(later["first_on_floor_eligible"],row["first_on_floor_eligible"]);assert_eq!(later["first_discovery"],row["first_discovery"]);
    }

    #[test]
    fn incidents_at_a_clear_belong_only_to_the_floor_that_closed() {
        assert!(!in_window(10,10,20));assert!(in_window(20,10,20));assert!(!in_window(20,20,30));assert!(in_window(21,20,30));
        let before=world();let mut after=before.clone();after.combat_metrics.injuries.permanent=2;after.combat_metrics.injuries.light=3;
        assert_eq!(injury_delta(Some(&before),&after,20)["permanent"],2);assert_eq!(injury_delta(Some(&before),&after,20)["light"],3);
        assert_eq!(injury_delta(None,&after,20)["available"],false);
        let kind=after.content.chronicle_kinds.iter().find(|kind|kind.name=="lasting-injury").unwrap().id;
        for (actor,at) in [(0,20),(1,21)] {
            after.players[actor].life=a2_sim::Life::Dead {at:SimTime(at),event:EventId(actor as u32)};
            after.chronicle.push(a2_sim::ChronicleEvent {id:EventId(actor as u32),time:SimTime(at),kind,actors:vec![PlayerId(actor as u32)],location:after.content.population.start,reasons:Vec::new(),item:None,commitment:None,fact:None,value:0,second:None,expedition:None});
        }
        assert_eq!(deaths(&after,10,20),vec![json!({"player":0,"minute":20,"receipt":0})]);
        assert_eq!(deaths(&after,20,30),vec![json!({"player":1,"minute":21,"receipt":1})]);
        assert_eq!(receipts(&after,"lasting-injury",10,20).len(),1);assert_eq!(receipts(&after,"lasting-injury",20,30)[0]["actors"],json!([1]));
    }

    #[test]
    fn healing_spans_are_clipped_and_actor_overlaps_count_once() {
        let content=crate::test_support::content();
        let event=|player,episode,start,end|TuningEvent::Episode {player:PlayerId(player),episode:a2_base::ids::EpisodeId(episode),action:a2_protocol::Action::RestToHeal {hours:1},location:content.population.start,
            start:SimTime(start),observed_from:SimTime(start),end:SimTime(end),planned_end:SimTime(end),end_reason:a2_sim::tuning_trace::EpisodeEnd::Completed,xp:Some(0),col:Some(0)};
        let events=[event(0,0,5,25),event(0,1,15,35),event(1,0,10,30)];
        let (recovery,exposure)=episode_costs(content,Some(&events),10,30);
        assert_eq!(recovery["actor_minutes"],40);assert_eq!(recovery["by_action_actor_minutes"]["rest_to_heal"],40);
        assert_eq!(exposure["actor_minutes"],0);
        assert_eq!(episode_costs(content,None,10,30).0["available"],false);
    }

    #[test]
    fn xp_crossing_records_exact_eligibility_without_changing_route_bounds() {
        let mut world=world();let boss=world.content.bosses.iter().find(|boss|!boss.field&&!world.content.is_retired(boss.id)&&boss.raid_min_level>0).unwrap().clone();
        // Level 1 is the least a person has, and below what the lord asks.
        assert!(boss.raid_min_level>1);
        for player in &mut world.players {player.body.level=1;}
        let mut recorder=Recorder::new(&world);
        let level=u8::try_from(boss.raid_min_level).unwrap();
        recorder.consume_events(&[TuningEvent::XpGain {time:SimTime(75),player:PlayerId(1),location:boss.location,xp:1,level_before:level-1,level_after:level}]);
        world.time=SimTime(100);world.players[1].body.level=level;world.players[1].body.location=boss.location;recorder.sample(&world);
        let report=recorder.report();let row=report["bosses"].as_array().unwrap().iter().find(|row|row["boss_id"]==json!(boss.id)).unwrap();
        assert_eq!(row["first_any_eligible"]["from_minute"],75);assert_eq!(row["first_any_eligible"]["exact"],true);assert_eq!(row["first_on_floor_eligible"]["actors"],json!([1]));
        assert_eq!(row["first_eligible_route"]["from_minute"],0);assert_eq!(row["first_eligible_route"]["to_minute"],100);
    }
}
