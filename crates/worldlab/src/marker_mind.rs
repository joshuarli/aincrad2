//! Read-only soundness and life-history measurements with explicit evidence gaps.

use super::Result;
use super::balance_markers::Context;
use a2_base::SimTime;
use a2_content::runtime::FactName;
use a2_protocol::ReasonRef;
use a2_sim::{World,state::Life,tuning_trace::TuningEvent};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

// A full run can retain enough voluntary switches that scaling the daily
// actor-time rate needs a wider product than its final integer reading.
fn reading(section:&str,marker:&str,day:u32,numerator:u64,denominator:u64)->Value {
    json!({"section":section,"marker":marker,"day":day,
        "status":if denominator>0 {"observed"}else{"unobserved"},
        "numerator":numerator,"denominator":denominator,
        "value_milli":if denominator>0 {Some(i64::try_from((i128::from(i64::try_from(numerator).expect("marker count fits"))*i128::from(1000)).div_euclid(i128::from(i64::try_from(denominator).expect("marker denominator fits")))).expect("mind rate fits"))}else{None},
        "reason":if denominator>0 {None}else{Some("zero denominator")}})
}
fn missing(section:&str,marker:&str,day:u32,reason:&str)->Value {
    json!({"section":section,"marker":marker,"day":day,"status":"unobserved","numerator":null,"denominator":null,"value_milli":null,"reason":reason})
}
fn put(rows:&mut Vec<Value>,row:Value) {
    if let Some(old)=rows.iter_mut().find(|old|old["section"]==row["section"]&&old["marker"]==row["marker"]&&old["day"]==row["day"]) {*old=row;}else{rows.push(row);}
}

// Capture and death censor the interval; a later decision cannot erase an earlier
// full day in which a living actor received none. Each actor contributes once.
fn decision_gaps(deaths:&[Option<u32>],decisions:&[(u32,u32)],from:u32,through:u32)->Vec<(u32,u32,u32)> {
    let mut times=vec![Vec::new();deaths.len()];
    for &(time,player) in decisions {
        if time>=from&&time<=through&&let Some(held)=times.get_mut(player as usize) {held.push(time);}
    }
    let mut gaps=Vec::new();
    for (raw,held) in times.iter_mut().enumerate() {
        let end=deaths[raw].unwrap_or(through).min(through);
        if end<from {continue;}
        held.sort_unstable();held.dedup();
        let mut prior=from;
        for &time in held.iter().filter(|time|**time<=end) {
            if time-prior>=1440 {gaps.push((raw as u32,prior,time));break;}
            prior=time;
        }
        if gaps.last().is_none_or(|gap|gap.0!=raw as u32)&&end-prior>=1440 {gaps.push((raw as u32,prior,end));}
    }
    gaps
}

fn decisions_reading(world:&World,events:Option<&[TuningEvent]>,from:Option<u32>,supported:bool,day:u32)->Value {
    let Some(events)=events.filter(|_|supported&&from==Some(0)) else {
        return missing(SOUND,SOUND_ROWS[1],day,"complete decision-made history from login unavailable");
    };
    let deaths:Vec<_>=world.players.iter().map(|player|match player.life {Life::Alive=>None,Life::Dead {at,..}=>Some(at.0)}).collect();
    let decisions:Vec<_>=events.iter().filter_map(|event|if let TuningEvent::DecisionMade {time,player,..}=event {Some((time.0,player.0))}else{None}).collect();
    let gaps=decision_gaps(&deaths,&decisions,0,world.time.0);
    let mut row=reading(SOUND,SOUND_ROWS[1],day,gaps.len() as u64,1);
    row["details"]=json!({"gaps":gaps.iter().map(|(player,from,to)|json!({"player":player,"from_minute":from,"to_minute":to})).collect::<Vec<_>>(),"through_minute":world.time.0,"cohort":"actors alive throughout the gap, including those who died later; each counted once"});
    row
}

// A checkpoint cannot condemn valid events from later in the saved run. The
// elapsed prefix of an ongoing episode is retained without its later rewards.
fn prefix_events(events:&[TuningEvent],through:u32)->Vec<TuningEvent> {
    events.iter().filter_map(|event|match event {
        TuningEvent::Episode {observed_from,end,..} if observed_from.0<=through&&end.0>through=>{
            let mut clipped=event.clone();
            if let TuningEvent::Episode {end,end_reason,xp,col,..}=&mut clipped {*end=SimTime(through);*end_reason=a2_sim::tuning_trace::EpisodeEnd::Censored;*xp=None;*col=None;}
            Some(clipped)
        },
        event if event.time().0<=through=>Some(event.clone()),
        _=>None,
    }).collect()
}

const SOUND:&str="Soundness";
const SOUND_ROWS:&[&str]=&["Mechanical failures and invariant breaks","Living people who went a day without a decision","Turns the world refused","Living people at their belief limit","People in sustained waiting that health flags"];
const MIND:&str="Minds and lives";
const MIND_ROWS:&[&str]=&["Voluntary changes of intention, per person per day","Waking time on an intention that serves the career","Length of a finished intention, median","Career changes per person, at a 30-day rate","Career changes that follow a shock","Goals that ended finished, of goals that ended","Goals dropped after three failures","Plan steps that failed","Proposals accepted","People whose temper has visibly drifted","Have earned a way of life","Any one way of life, of those earned","Any one background's share of the front, against its share of everyone","Any one fighting style's deaths per fight, against the average","Most common run of five methods, of all people"];
const RENOWN:&str="Renown";
const RENOWN_ROWS:&[&str]=&["Know a deed of at least one other person","Have any fame at all","Fame held by the ten most famous","Accepted proposals whose reasons cite a deed","Those who cleared a floor who are known for it in a town they have not stood in, a week after"];
const WHIMSY:&str="Whimsy";
const WHIMSY_ROWS:&[&str]=&["Have had a moment","Person-days spent inspired","Each of the six flavours, of all moments","The inspired whose flavour was spent on what it lifts before it faded"];
const TELLING:&str="The telling";
const TELLING_ROWS:&[&str]=&["Authored story shapes recognised at least once","People cast in at least one recognised story","People with at least three weighty events to their name","Weighty events with a recorded cause","Any one kind of event, of all weighty events"];
const BREADTH:&str="Breadth";
const BREADTH_ROWS:&[&str]=&["Every such list","Entries reachable on the open floors that no world of twenty ever saw","Feast days that fell, kept by at least a third of those in a town"];
const QUESTS:&str="Quests";
const QUEST_ROWS:&[&str]=&["Have finished at least one quest","Quests of an open floor finished by somebody within a week of its opening","Quests taken up and abandoned","Quest rewards worn, wielded, used or sold within a week"];

fn soundness(context:&Context<'_>,world:&World,day:u32,rows:&mut Vec<Value>)->Result<()> {
    let through=world.time.0;
    let prefix=context.events.map(|events|prefix_events(events,through));
    let report=super::anomalies::report(world,prefix.as_deref())?;
    let mut failures=report["mechanical_failures"].as_array().expect("anomaly failures are an array").clone();
    for (_,snapshot) in context.days.iter().filter(|(_,snapshot)|snapshot.time.0<=through&&snapshot.time!=world.time) {
        if let Err(error)=snapshot.validate_invariants() {failures.push(json!({"kind":"verified-checkpoint-invariant","minute":snapshot.time.0,"error":error}));}
    }
    let coverage=context.events.is_some()&&context.trace_from_minute==Some(0);
    let mut row=if coverage||!failures.is_empty() {reading(SOUND,SOUND_ROWS[0],day,failures.len() as u64,1)}else{missing(SOUND,SOUND_ROWS[0],day,"complete passive trace from login unavailable; verified snapshots alone do not establish historical mechanical soundness")};
    row["details"]=json!({"failures":failures,"through_minute":through,"checks":"saved snapshot invariants and supported passive-trace anomalies; this does not prove every intermediate causal state"});put(rows,row);

    put(rows,decisions_reading(world,context.events,context.trace_from_minute,context.passive_gate_records,day));

    let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()).collect();
    put(rows,reading(SOUND,SOUND_ROWS[3],day,living.iter().filter(|player|player.beliefs.len()>=world.belief_limit(player.id)).count() as u64,living.len() as u64));
    if coverage&&through>=14*1440 {
        let candidates=report["behavioral_review_candidates"].as_array().expect("anomaly candidates are an array");
        let people:BTreeSet<_>=candidates.iter().filter(|row|row["kind"]=="sustained-idle-waiting").filter_map(|row|row["player_id"].as_u64()).filter(|raw|world.players.get(*raw as usize).is_some_and(|person|person.is_alive())).collect();
        let mut row=reading(SOUND,SOUND_ROWS[4],day,people.len() as u64,living.len() as u64);
        row["details"]=json!({"detector_window_days":report["detection_policy"]["window_days"],"people":people,"through_minute":through});put(rows,row);
    } else if coverage {put(rows,missing(SOUND,SOUND_ROWS[4],day,"health's sustained waiting detector requires a complete fourteen-day window"));}
    let attempts:u64=world.players.iter().map(|player|u64::from(player.cognition.turn_attempts)).sum();
    let rejected:u64=world.players.iter().map(|player|u64::from(player.cognition.rejected_actions)).sum();
    let mut refused=missing(SOUND,SOUND_ROWS[2],day,"unique turns with any refused act are not recorded; action refusals alone are a lower bound");
    refused["details"]=json!({"action_refusals":rejected,"turn_attempts":attempts,"rejected_acts":world.players.iter().map(|player|u64::from(player.cognition.rejected_acts)).sum::<u64>()});put(rows,refused);
    Ok(())
}

fn named<'a>(world:&'a World,name:&str)->impl Iterator<Item=&'a a2_sim::state::ChronicleEvent> {
    let name=name.to_owned();world.chronicle.iter().filter(move|event|world.content.chronicle_kinds[event.kind.index()].name==name)
}

fn minds(world:&World,day:u32,rows:&mut Vec<Value>) {
    let living:Vec<_>=world.players.iter().filter(|person|person.is_alive()).collect();
    let actor_minutes:u64=world.players.iter().map(|person|match person.life {Life::Alive=>world.time.0,Life::Dead {at,..}=>at.0.min(world.time.0)}).map(u64::from).sum();
    let switches:u64=world.players.iter().map(|person|u64::from(person.cognition.voluntary_switches)).sum();
    let mut row=reading(MIND,MIND_ROWS[0],day,switches*1440,actor_minutes);row["details"]=json!({"switches":switches,"alive_actor_minutes":actor_minutes});put(rows,row);
    let waking:u64=world.players.iter().map(|person|person.cognition.waking_minutes).sum();
    let aligned:u64=world.players.iter().map(|person|person.cognition.career_aligned_minutes).sum();
    let mut row=reading(MIND,MIND_ROWS[1],day,aligned,waking);row["details"]=json!({"coverage":"completed actor episodes; unfinished activity time is excluded"});put(rows,row);
    // The duration ring records replacements and abandonment as well as successful
    // completion, so it cannot identify the duration of a finished plan alone.
    let durations:u64=world.players.iter().map(|person|u64::from(person.cognition.intentions_completed)).sum();
    let mut row=missing(MIND,MIND_ROWS[2],day,"intention duration counters include replacements and abandonment; successful finish is not distinguished");row["details"]=json!({"recorded_intention_exits":durations});put(rows,row);
    let changes:Vec<_>=named(world,"career-change").collect();
    put(rows,reading(MIND,MIND_ROWS[3],day,changes.len() as u64*30*1440,actor_minutes));
    put(rows,reading(MIND,MIND_ROWS[4],day,changes.iter().filter(|event|event.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::Event(_)))).count() as u64,changes.len() as u64));
    let achieved=named(world,"goal-achieved").count() as u64;let abandoned=named(world,"goal-abandoned").count() as u64;
    put(rows,reading(MIND,MIND_ROWS[5],day,achieved,achieved+abandoned));
    let mut row=missing(MIND,MIND_ROWS[9],day,"visible temper drift has no authored reading threshold");row["details"]=json!({"living_with_any_nonzero_drift":living.iter().filter(|person|person.trait_drift.values().any(|value|value.get()!=0)).count(),"living":living.len()});put(rows,row);
    // A way can fade and later return. Its retained earning receipt preserves
    // lifetime attainment; raising the same way does not earn a different one.
    let earned_pairs:BTreeSet<_>=named(world,"way-earned").filter_map(|event|event.actors.first().filter(|person|world.players[person.index()].is_alive()).map(|person|(person.0,event.value))).collect();
    let holders:BTreeSet<_>=earned_pairs.iter().map(|(person,_)|*person).collect();
    put(rows,reading(MIND,MIND_ROWS[10],day,holders.len() as u64,living.len() as u64));
    let mut ways=BTreeMap::new();let earned=earned_pairs.len() as u64;
    for (_,way) in earned_pairs {*ways.entry(way).or_insert(0u64)+=1;}
    let mut row=reading(MIND,MIND_ROWS[11],day,ways.values().copied().max().unwrap_or(0),earned);row["details"]=json!({"counts_by_trait_id":ways});put(rows,row);
    let answered:Vec<_>=world.standing.commitments.iter().filter(|promise|matches!(promise.phase,a2_sim::state::CPhase::Refused|a2_sim::state::CPhase::Open|a2_sim::state::CPhase::Closed)).collect();
    // Shared raid calls are not a proposal acceptance, and a closed promise does
    // not say whether it was accepted or voided before a response.
    let mut row=missing(MIND,MIND_ROWS[8],day,"commitment phase does not preserve every accepted response, including applicants on shared raid calls");row["details"]=json!({"retained_answered_or_closed_commitments":answered.len()});put(rows,row);
    let mut sequences=vec![Vec::<u16>::new();world.players.len()];
    for event in named(world,"intention-change") {if let (Some(person),Some(method))=(event.actors.first(),event.second)&&let Ok(method)=u16::try_from(method) {sequences[person.index()].push(method);}}
    let mut grams=BTreeMap::<[u16;5],BTreeSet<u32>>::new();
    for (raw,sequence) in sequences.iter().enumerate() {if world.players[raw].is_alive() {for gram in sequence.windows(5) {grams.entry(gram.try_into().expect("five methods")).or_default().insert(raw as u32);}}}
    let mut row=if grams.is_empty() {missing(MIND,MIND_ROWS[14],day,"no living person has five recorded chosen methods")}else{reading(MIND,MIND_ROWS[14],day,grams.values().map(|people|people.len()).max().unwrap_or(0) as u64,living.len() as u64)};row["details"]=json!({"distinct_sequences":grams.len(),"living":living.len(),"observation":"recorded intention-change methods, unique living people per sequence"});put(rows,row);
}

fn renown_and_whimsy(world:&World,day:u32,rows:&mut Vec<Value>) {
    let living:Vec<_>=world.players.iter().filter(|person|person.is_alive()).collect();let total=living.len() as u64;
    if let Some(kind)=world.content.runtime.fact(FactName::Deed) {
        put(rows,reading(RENOWN,RENOWN_ROWS[0],day,living.iter().filter(|person|person.beliefs.iter().any(|belief|belief.key.kind==kind&&belief.key.a!=person.id.0&&belief.value>0&&belief.confidence>a2_base::Permille::ZERO)).count() as u64,total));
    }
    let mut fame:Vec<_>=living.iter().map(|person|world.fame(person.id)).collect();fame.sort_unstable_by(|a,b|b.cmp(a));
    put(rows,reading(RENOWN,RENOWN_ROWS[1],day,fame.iter().filter(|fame|**fame>0).count() as u64,total));
    put(rows,reading(RENOWN,RENOWN_ROWS[2],day,fame.iter().take(10).map(|fame|u64::from(*fame)).sum(),fame.iter().map(|fame|u64::from(*fame)).sum()));
    put(rows,reading(WHIMSY,WHIMSY_ROWS[0],day,living.iter().filter(|person|person.whimsy.journal.iter().any(|first|matches!(first.first,a2_sim::life::whimsy::First::Moment(_)))).count() as u64,total));
    let mut flavours=BTreeMap::<String,u64>::new();
    for flavour in a2_content::Inspiration::ALL {flavours.insert(flavour.name().into(),0);}
    for person in &world.players {for first in &person.whimsy.journal {if let a2_sim::life::whimsy::First::Moment(moment)=first.first {*flavours.entry(world.content.moments[moment.index()].flavour.name().into()).or_default()+=1;}}}
    let mut row=missing(WHIMSY,WHIMSY_ROWS[2],day,"marker names six flavours, but the authored inspiration type defines three; first moments are retained while echoes are not in the journal");row["details"]=json!({"first_moments_by_flavour":flavours,"cohort":"initial population's retained first moments, including casualties; echoes excluded"});put(rows,row);
    put(rows,reading(QUESTS,QUEST_ROWS[0],day,living.iter().filter(|person|!person.completed_quests.is_empty()).count() as u64,total));
    let mut open_quests=Vec::new();let mut finished=0u64;
    for (floor,state) in world.content.floors.iter().zip(&world.floors) {
        let Some(opening)=&state.opened else {continue;};
        for quest in &floor.quests {open_quests.push(quest.0);
            if named(world,"quest-completed").any(|event|event.value==i32::from(quest.0)&&event.time.0>=opening.at.0&&event.time.0<=opening.at.0.saturating_add(7*1440)) {finished+=1;}
        }
    }
    let mut row=reading(QUESTS,QUEST_ROWS[1],day,finished,open_quests.len() as u64);row["details"]=json!({"open_floor_quest_ids":open_quests,"window":"floor opening through seven elapsed days, censored at reading"});put(rows,row);
}

fn telling(context:&Context<'_>,world:&World,day:u32,rows:&mut Vec<Value>) {
    let matches:Vec<_>=context.saved.recognised.matches.iter().filter(|found|!found.repeat&&world.chronicle.get(found.completed.index()).is_some_and(|event|event.time<=world.time)).collect();
    let patterns:BTreeSet<_>=matches.iter().map(|found|found.pattern).collect();
    put(rows,reading(TELLING,TELLING_ROWS[0],day,patterns.len() as u64,context.saved.story.definition.patterns.len() as u64));
    let mut cast=BTreeSet::new();
    for found in &matches {for value in &found.cast {match value {
        a2_story::Value::Entity(person) if person.domain.0==a2_content::ChronicleDomain::Person as u16=>{cast.insert(person.id);},
        a2_story::Value::Group(people)=>{cast.extend(people.iter().filter(|person|person.domain.0==a2_content::ChronicleDomain::Person as u16).map(|person|person.id));},_=>{},
    }}}
    let count=world.players.iter().filter(|person|person.is_alive()&&cast.contains(&person.id.0)).count();
    let mut row=reading(TELLING,TELLING_ROWS[1],day,count as u64,world.players.iter().filter(|person|person.is_alive()).count() as u64);row["details"]=json!({"recognition":"saved matches completed by this verified checkpoint; living cast"});put(rows,row);
}

pub(super) fn observe(context:&Context<'_>)->Result<Vec<Value>> {
    let mut rows=Vec::new();
    for day in [7,14,30] {
        for (section,names) in [(SOUND,SOUND_ROWS),(MIND,MIND_ROWS),(RENOWN,RENOWN_ROWS),(WHIMSY,WHIMSY_ROWS),(TELLING,TELLING_ROWS),(BREADTH,BREADTH_ROWS),(QUESTS,QUEST_ROWS)] {
            for name in names {rows.push(missing(section,name,day,"required historical attribution or authored measurement policy is unavailable"));}
        }
        let Some(world)=context.day(day) else {
            for row in rows.iter_mut().filter(|row|row["day"]==day) {row["reason"]=json!("verified day checkpoint unavailable");}continue;
        };
        soundness(context,world,day,&mut rows)?;minds(world,day,&mut rows);renown_and_whimsy(world,day,&mut rows);telling(context,world,day,&mut rows);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::PlayerId;

    #[test]
    fn a_full_living_day_without_a_decision_is_retained_after_activity_resumes() {
        let gaps=decision_gaps(&[None],&[(0,0),(1440,0),(1500,0)],0,1600);
        assert_eq!(gaps,vec![(0,0,1440)]);
    }

    #[test]
    fn death_censors_the_gap_and_does_not_create_posthumous_failure() {
        assert!(decision_gaps(&[Some(1000)],&[(0,0)],0,3000).is_empty());
        assert_eq!(decision_gaps(&[Some(2000)],&[(0,0)],0,3000),vec![(0,0,2000)]);
    }

    #[test]
    fn trailing_gaps_and_partial_capture_keep_their_actual_bounds() {
        assert_eq!(decision_gaps(&[None],&[(100,0)],0,1540),vec![(0,100,1540)]);
        assert!(decision_gaps(&[None],&[],1000,2000).is_empty());
    }

    #[test]
    fn an_unobserved_marker_cannot_be_reported_as_zero() {
        let row=missing("Soundness","Living people who went a day without a decision",7,"decision history unavailable");
        assert_eq!(row["status"],"unobserved");
        assert!(row["value_milli"].is_null());
        assert!(row["numerator"].is_null());
    }

    #[test]
    fn zero_failures_is_an_observed_scalar_and_empty_shares_are_unobserved() {
        assert_eq!(reading("Soundness","Mechanical failures and invariant breaks",7,0,1)["value_milli"],0);
        assert_eq!(reading("Renown","Have any fame at all",7,0,0)["status"],"unobserved");
    }

    #[test]
    fn a_prefix_does_not_include_future_or_negative_learning() {
        let good=TuningEvent::SkillGain {time:SimTime(10),player:PlayerId(0),skill:a2_base::ids::SkillId(0),before:0,after:1,
            source:a2_sim::tuning_trace::SkillLearningSource::Combat,practice_minutes:None};
        let mut future=good.clone();
        if let TuningEvent::SkillGain {time,before,after,..}=&mut future {*time=SimTime(100);*before=10;*after=0;}
        assert_eq!(prefix_events(&[good.clone(),future],20),vec![good]);
    }

    #[test]
    fn an_empty_new_capture_is_a_failure_and_an_empty_legacy_capture_is_unknown() {
        let mut world=World::new(super::super::test_support::content(),&a2_battle::BattlePack::default(),1);
        world.time=SimTime(1440);
        let new=decisions_reading(&world,Some(&[]),Some(0),true,7);
        assert_eq!(new["status"],"observed");
        assert_eq!(new["numerator"],world.players.len());
        assert_eq!(decisions_reading(&world,Some(&[]),Some(0),false,7)["status"],"unobserved");
        assert_eq!(decisions_reading(&world,None,None,true,7)["status"],"unobserved");
    }

    #[test]
    fn malformed_past_learning_is_a_mechanical_failure_at_the_checkpoint() {
        let mut world=World::new(super::super::test_support::content(),&a2_battle::BattlePack::default(),1);
        world.time=SimTime(20);
        let events=[TuningEvent::SkillGain {time:SimTime(10),player:PlayerId(0),skill:a2_base::ids::SkillId(0),before:10,after:0,
            source:a2_sim::tuning_trace::SkillLearningSource::Combat,practice_minutes:None}];
        let report=super::super::anomalies::report(&world,Some(&prefix_events(&events,20))).unwrap();
        assert!(report["mechanical_failures"].as_array().unwrap().iter().any(|failure|failure["kind"]=="negative-skill-gain"));
    }

    #[test]
    fn ongoing_episode_rewards_cannot_leak_into_an_earlier_reading() {
        let event=TuningEvent::Episode {player:PlayerId(0),episode:a2_base::ids::EpisodeId(0),action:a2_protocol::Action::Explore,
            location:a2_base::ids::LocationId(0),start:SimTime(10),observed_from:SimTime(10),end:SimTime(100),planned_end:SimTime(100),
            end_reason:a2_sim::tuning_trace::EpisodeEnd::Completed,xp:Some(20),col:Some(30)};
        assert!(matches!(&prefix_events(&[event],50)[0],TuningEvent::Episode {end:SimTime(50),xp:None,col:None,..}));
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn switches_per_actor_day_support_full_population_and_counter_ranges() {
        let actor_count=u64::from(u16::MAX)*u64::from(u32::MAX);
        let row=reading("mind","switches",7,actor_count*1440,actor_count);
        assert_eq!(row["value_milli"],1440000);
        assert_eq!(row["numerator"],actor_count*1440);
    }

}
