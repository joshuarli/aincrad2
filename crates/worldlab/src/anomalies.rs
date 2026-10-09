//! Passive review candidates and hard consistency failures from captured actor histories.

use std::collections::{BTreeMap,BTreeSet};
use hashbrown::HashSet;
use a2_base::{SimTime,ids::*,time::{MINUTES_PER_DAY,T0_MINUTE_OF_DAY}};
use a2_protocol::Action;
use a2_sim::{World,bridge::FightResult,state::{DayMark,Life},tuning_trace::{TuningEvent,SkillLearningSource,EncounterOutcome}};
use serde_json::{Value,json};
use crate::Result;

// These are explicit editorial review thresholds, outside causal simulation tuning.
const WINDOW_DAYS:u32=14;
const MIN_FIGHTS:u64=100;
const WEAK_SHARE:i64=800;
const HUNT_SHARE:i64=600;
const LOCATION_SHARE:i64=800;
const MIN_IDLE_MINUTES:u64=3_360;
const MIN_REJECTIONS:u32=100;
const REJECTION_SHARE:i64=500;
const INSTANT_GAIN:u64=100;
const MIN_INSTANT_APPLICATIONS:u64=20;

#[derive(Default,Clone)]
struct Window {
    fights:u64, weak:u64, weak_wins:u64, weak_xp:u64, weak_col:u64, wounds:u64, adverse:u64,
    combat_gain:u64, search_gain:u64, waking:u64, hunt:u64, idle:u64,
    locations:BTreeMap<u16,u64>, activities:BTreeMap<&'static str,u64>, danger:BTreeMap<i32,u64>,
    encounter_days:BTreeSet<u32>,
}

// Captured lifetime counts keep their original report range while their ratio
// may fit after division even when scaling the numerator exceeds i64.
fn share(n:u64,d:u64)->Option<i64> {
    if d==0 {None} else {Some(i64::try_from((i128::from(i64::try_from(n).expect("measurement numerator fits"))*i128::from(1000)).div_euclid(i128::from(i64::try_from(d).expect("measurement denominator fits")))).expect("measurement ratio fits"))}
}

impl Window {
    fn add(&mut self,other:&Self) {
        self.fights+=other.fights;self.weak+=other.weak;self.weak_wins+=other.weak_wins;
        self.weak_xp+=other.weak_xp;self.weak_col+=other.weak_col;self.wounds+=other.wounds;self.adverse+=other.adverse;
        self.combat_gain+=other.combat_gain;self.search_gain+=other.search_gain;
        self.waking+=other.waking;self.hunt+=other.hunt;self.idle+=other.idle;
        for (&key,&count) in &other.locations {*self.locations.entry(key).or_default()+=count;}
        for (&key,&minutes) in &other.activities {*self.activities.entry(key).or_default()+=minutes;}
        for (&key,&count) in &other.danger {*self.danger.entry(key).or_default()+=count;}
        self.encounter_days.extend(other.encounter_days.iter().copied());
    }
    fn farming_candidate(&self)->bool {
        self.fights>=MIN_FIGHTS&&self.encounter_days.len()>=10
            &&share(self.weak,self.fights).is_some_and(|value|value>=WEAK_SHARE)
            &&share(self.hunt,self.waking).is_some_and(|value|value>=HUNT_SHARE)
            &&share(self.locations.values().copied().max().unwrap_or(0),self.fights).is_some_and(|value|value>=LOCATION_SHARE)
            &&self.activities.keys().filter(|&&kind|!matches!(kind,"rest"|"waiting"|"travel")).count()<=3
            &&self.weak_wins>0&&(self.weak_xp>0||self.weak_col>0||self.combat_gain>0||self.search_gain>0)
            &&share(self.adverse,self.fights).is_some_and(|value|value<=50)
            &&share(self.wounds,self.fights).is_some_and(|value|value<=100)
    }
    fn idle_candidate(&self,recovery_context:bool)->bool {
        !recovery_context&&self.idle>=MIN_IDLE_MINUTES&&share(self.idle,self.waking).is_some_and(|value|value>=900)
    }
    fn json(&self)->Value {
        json!({"encounters":self.fights,"weak_encounters":self.weak,"weak_wins":self.weak_wins,
            "weak_share_milli":share(self.weak,self.fights),"weak_encounter_xp":self.weak_xp,"weak_encounter_col":self.weak_col,
            "combat_skill_gain":self.combat_gain,"hunting_search_skill_gain":self.search_gain,
            "days_with_encounters":self.encounter_days.len(),
            "new_wounds":self.wounds,"adverse_actor_outcomes":self.adverse,
            "waking_minutes":self.waking,"hunt_minutes":self.hunt,"hunt_share_milli":share(self.hunt,self.waking),
            "idle_wait_minutes":self.idle,"idle_share_milli":share(self.idle,self.waking),
            "encounters_by_location":self.locations.iter().map(|(id,count)|json!({"location_id":id,"count":count})).collect::<Vec<_>>(),
            "effective_danger_minus_actor_level":self.danger.iter().map(|(delta,count)|json!({"delta":delta,"count":count})).collect::<Vec<_>>(),
            "activity_minutes":self.activities})
    }
}

fn weak_encounter(level:u8,danger:Option<i32>)->bool {danger.is_some_and(|danger|danger-i32::from(level)<=-2)}

fn activity_kind(action:&Action)->&'static str {
    match action {
        Action::Hunt {..}=>"hunt",Action::Rest {..}|Action::RestToHeal {..}=>"rest",Action::Wait {..}=>"waiting",
        Action::Travel {..}=>"travel",Action::FightBoss|Action::BattleMove {..}=>"boss-or-battle",
        Action::Explore=>"exploration",Action::Fish {..}=>"fishing",Action::Forage {..}=>"foraging",Action::Stalk {..}=>"stalking",
        Action::Make {..}|Action::Repair {..}=>"making",Action::Treat {..}=>"care",
        Action::WriteGuide {..}|Action::CopyGuide {..}=>"knowledge",
        Action::Picnic {..}|Action::Relax {..}|Action::HangOut {..}|Action::Confide {..}|Action::KeepWake {..}=>"social-or-leisure",
        Action::Relationship {..}=>"relationship",
        Action::CareForSpouse=>"spouse-care",
        Action::Garden {..}=>"gardening",
        Action::KeepCounter {..}=>"counter",
    }
}

#[derive(Default)]
struct Actor {
    days:BTreeMap<u32,Window>, intervals:Vec<(u32,u32,u32)>,
    fights:Vec<(u32,FightId,bool)>, instant:BTreeMap<(u16,String),(u64,u64)>,
    rank_crossings:Vec<Value>,
}

fn time_and_player(event:&TuningEvent)->(SimTime,PlayerId) {
    match event {
        TuningEvent::SkillGain {time,player,..}|TuningEvent::XpGain {time,player,..}|TuningEvent::Encounter {time,player,..}
        |TuningEvent::Consumed {time,player,..}|TuningEvent::Eaten {time,player,..}|TuningEvent::Harmed {time,player,..}|TuningEvent::SkillSlotChanged {time,player,..}|TuningEvent::SkillLost {time,player,..}=>(*time,*player),
        TuningEvent::Episode {end,player,..}=>(*end,*player),TuningEvent::EpisodeStarted {observed_from,player,..}=>(*observed_from,*player),
        TuningEvent::NerveState {time,player,..}|TuningEvent::DecisionMade {time,player,..}|TuningEvent::WaitingState {time,player,..}|TuningEvent::SleepingState {time,player,..}|TuningEvent::Slept {time,player,..}=>(*time,*player),
        TuningEvent::SupportUsed {time,recipient,..}=>(*time,*recipient),
        TuningEvent::Served {time,diner,..}=>(*time,*diner),
        TuningEvent::RoomLet {time,guest,..}=>(*time,*guest),
        TuningEvent::FoodFee {time,player,..}=>(*time,*player),
    }
}

fn context(world:&World,id:PlayerId,from:u32,to:u32)->Value {
    let p=&world.players[id.index()];
    let marks:Vec<_>=p.days.iter().filter(|mark|day_overlaps(mark.day,from,to))
        .filter(|mark|mark.holds(DayMark::WOUNDED)||mark.holds(DayMark::INFECTED)||mark.holds(DayMark::STRAINED))
        .map(|mark|json!({"day":mark.day,"wounded":mark.holds(DayMark::WOUNDED),"infected":mark.holds(DayMark::INFECTED),"strained":mark.holds(DayMark::STRAINED)})).collect();
    json!({"at_snapshot_minute":world.time.0,"alive":p.is_alive(),"level":p.body.level,"current_injuries":p.fighting.injuries,
        "current_stress":p.nerve.stress,"career_id":p.mind.career.map(|id|id.0),
        "career":p.mind.career.map(|id|&world.content.careers[id.index()].name),"career_since_minute":p.mind.career_since.0,
        "current_method_id":p.mind.intention.as_ref().map(|plan|plan.method.0),
        "current_method":p.mind.intention.as_ref().map(|plan|&world.content.methods[plan.method.index()].name),
        "recovery_day_marks":marks,"caveat":"snapshot career, method and injuries describe current state; day marks are sampled daily, not continuous injury or nerve history"})
}

fn day_overlaps(day:u16,from:u32,to:u32)->bool {
    let start=(u32::from(day)*MINUTES_PER_DAY).saturating_sub(T0_MINUTE_OF_DAY);
    let end=(u32::from(day)+1)*MINUTES_PER_DAY-T0_MINUTE_OF_DAY;
    start<=to&&end>from
}

fn recovery_context(world:&World,id:PlayerId,from:u32,to:u32)->bool {
    world.players[id.index()].days.iter().any(|mark|day_overlaps(mark.day,from,to)
        &&(mark.holds(DayMark::WOUNDED)||mark.holds(DayMark::INFECTED)||mark.holds(DayMark::STRAINED)))
}

pub(super) fn report(world:&World,events:Option<&[TuningEvent]>)->Result<Value> {
    let mut failures=Vec::new();
    if let Err(error)=world.validate_invariants() {failures.push(json!({"kind":"saved-world-invariant","minute":world.time.0,"error":error}));}
    let mut actors:Vec<Actor>=(0..world.players.len()).map(|_|Actor::default()).collect();
    let mut candidates=Vec::new();
    let rank_v=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency)
        .and_then(|id|world.content.scales[id.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some("V"))).map(|rung|rung.at);
    let f1_clear=world.content.floors.iter().find(|floor|floor.number==1).and_then(|floor|floor.boss)
        .and_then(|id|world.bosses[id.index()].fallen).map(|(time,_)|time.0);
    let mut observed_from=world.time.0;
    let mut seen_fights=HashSet::new();
    // A party shares an episode ID across members. Each actor completes it once,
    // and the episode allocator never reuses that identity for another activity.
    let mut seen_episodes=HashSet::new();
    if let Some(events)=events {
        for (index,event) in events.iter().enumerate() {
            let (time,player)=time_and_player(event);
            if player.index()>=world.players.len() {failures.push(json!({"kind":"trace-actor-reference","trace_index":index,"player_id":player.0}));continue;}
            let death=match world.players[player.index()].life {Life::Dead {at,..}=>Some(at.0),Life::Alive=>None};
            // Upkeep still changes retained corpse stress. Its observed state is
            // metadata about a dead slot, rather than an action by that person.
            let deceased_state=matches!(event,TuningEvent::NerveState {alive:false,..});
            if time.0>world.time.0||death.is_some_and(|at|time.0>at&&!deceased_state) {failures.push(json!({"kind":"trace-outside-actor-lifetime","trace_index":index,"player_id":player.0,"minute":time.0,"death_minute":death,"horizon_minute":world.time.0}));continue;}
            let actor=&mut actors[player.index()];
            match event {
                TuningEvent::EpisodeStarted {start,observed_from:from,planned_end,episode,..}=>{
                    observed_from=observed_from.min(from.0);
                    if start>from||from>planned_end {failures.push(json!({"kind":"invalid-episode-start","player_id":player.0,"episode_id":episode.0,"start":start.0,"observed_from":from.0,"planned_end":planned_end.0}));}
                }
                TuningEvent::Episode {episode,action,start,observed_from:from,end,planned_end,..}=>{
                    observed_from=observed_from.min(from.0);
                    if start>from||from>end||end>planned_end||end.0>world.time.0 {
                        failures.push(json!({"kind":"invalid-episode-interval","player_id":player.0,"episode_id":episode.0,"start":start.0,"observed_from":from.0,"end":end.0,"planned_end":planned_end.0}));continue;
                    }
                    if !seen_episodes.insert((player.0,episode.0)) {failures.push(json!({"kind":"duplicate-episode","player_id":player.0,"episode_id":episode.0}));continue;}
                    actor.intervals.push((from.0,end.0,episode.0));
                    let kind=activity_kind(action);let mut at=from.0;
                    while at<end.0 {
                        let day=at/MINUTES_PER_DAY;let until=end.0.min((day+1)*MINUTES_PER_DAY);let minutes=u64::from(until-at);
                        let row=actor.days.entry(day).or_default();*row.activities.entry(kind).or_default()+=minutes;
                        if kind!="rest" {row.waking+=minutes;}if kind=="hunt" {row.hunt+=minutes;}if kind=="waiting" {row.idle+=minutes;}at=until;
                    }
                }
                TuningEvent::Encounter {fight,starting_level,effective_danger,boss,xp,col,new_wounds,actor_outcome,result,..}=>{
                    observed_from=observed_from.min(time.0);
                    if !seen_fights.insert((player.0,fight.0)) {failures.push(json!({"kind":"duplicate-actor-encounter","player_id":player.0,"fight_id":fight.0}));continue;}
                    let weak=boss.is_none()&&weak_encounter(*starting_level,*effective_danger);
                    let row=actor.days.entry(time.0/MINUTES_PER_DAY).or_default();row.fights+=1;
                    row.encounter_days.insert(time.0/MINUTES_PER_DAY);
                    row.wounds+=new_wounds.len() as u64;
                    row.adverse+=u64::from(!matches!(actor_outcome,EncounterOutcome::Active));
                    if let Some(danger)=effective_danger {*row.danger.entry(danger-i32::from(*starting_level)).or_default()+=1;}
                    if let TuningEvent::Encounter {location,..}=event {*row.locations.entry(location.0).or_default()+=1;}
                    if weak {row.weak+=1;row.weak_wins+=u64::from(*result==FightResult::Won);row.weak_xp+=u64::from(*xp);row.weak_col+=u64::from(*col);}
                    actor.fights.push((time.0,*fight,weak));
                }
                TuningEvent::SkillGain {skill,before,after,source,practice_minutes,..}=>{
                    observed_from=observed_from.min(time.0);
                    if after<before {failures.push(json!({"kind":"negative-skill-gain","trace_index":index,"player_id":player.0,"skill_id":skill.0,"before":before,"after":after}));continue;}
                    let gain=u64::from(after-before);let row=actor.days.entry(time.0/MINUTES_PER_DAY).or_default();
                    if matches!(source,SkillLearningSource::Combat|SkillLearningSource::CombatAid) {row.combat_gain+=gain;}
                    if *source==SkillLearningSource::HuntingSearch {row.search_gain+=gain;}
                    if *practice_minutes==Some(0)&&gain>0 {let source=serde_json::to_value(source)?.as_str().expect("learning source string").to_owned();let row=actor.instant.entry((skill.0,source)).or_default();row.0+=1;row.1+=gain;}
                    if rank_v.is_some_and(|at|i32::from(*before)<at&&i32::from(*after)>=at) {
                        actor.rank_crossings.push(json!({"minute":time.0,"skill_id":skill.0,"source":source,"before":before,"after":after,"authored_rank_v_threshold":rank_v}));
                    }
                }
                TuningEvent::XpGain {..}|TuningEvent::Consumed {..}|TuningEvent::Eaten {..}|TuningEvent::Harmed {..}|TuningEvent::SkillSlotChanged {..}|TuningEvent::SkillLost {..}=>{},
                TuningEvent::NerveState {..}|TuningEvent::DecisionMade {..}|TuningEvent::WaitingState {..}|TuningEvent::SleepingState {..}|TuningEvent::Slept {..}|TuningEvent::SupportUsed {..}|TuningEvent::Served {..}|TuningEvent::RoomLet {..}|TuningEvent::FoodFee {..}=>{},
            }
        }
    }
    let mut rows=Vec::new();
    for (raw,actor) in actors.iter_mut().enumerate() {
        let player=&world.players[raw];let id=player.id;actor.intervals.sort();
        for pair in actor.intervals.windows(2) {
            if pair[1].0<pair[0].1 {failures.push(json!({"kind":"overlapping-actor-episodes","player_id":id.0,"first_episode_id":pair[0].2,"second_episode_id":pair[1].2,"first_end_minute":pair[0].1,"second_start_minute":pair[1].0}));}
        }
        let mut total=Window::default();for day in actor.days.values() {total.add(day);}
        let until=match player.life {Life::Dead {at,..}=>at.0.min(world.time.0),Life::Alive=>world.time.0};
        let first_day=observed_from.div_ceil(MINUTES_PER_DAY);let last_day=until/MINUTES_PER_DAY;
        let mut best:Option<(u32,Window)>=None;let mut farming:Option<(u32,Window)>=None;let mut idle:Option<(u32,Window)>=None;
        if events.is_some()&&last_day>=first_day+WINDOW_DAYS {
            for start in first_day..=last_day-WINDOW_DAYS {
                let mut window=Window::default();for (_,day) in actor.days.range(start..start+WINDOW_DAYS) {window.add(day);}
                if best.as_ref().is_none_or(|(_,prior)|window.weak>prior.weak) {best=Some((start,window.clone()));}
                if window.farming_candidate()&&farming.as_ref().is_none_or(|(_,prior)|window.weak>prior.weak) {farming=Some((start,window.clone()));}
                let recovering=recovery_context(world,id,start*MINUTES_PER_DAY,(start+WINDOW_DAYS)*MINUTES_PER_DAY);
                if window.idle_candidate(recovering)&&idle.as_ref().is_none_or(|(_,prior)|window.idle>prior.idle) {idle=Some((start,window));}
            }
        }
        for (kind,found) in [("sustained-low-risk-reward-farming",farming),("sustained-idle-waiting",idle)] {
            if let Some((start,window))=found {
                let from=start*MINUTES_PER_DAY;let to=(start+WINDOW_DAYS)*MINUTES_PER_DAY;
                let fights:Vec<_>=actor.fights.iter().filter(|(at,_,_)|*at>=from&&*at<to).map(|(_,id,weak)|json!({"fight_id":id.0,"weak":weak})).collect();
                candidates.push(json!({"kind":kind,"classification":"behavioral-review","player_id":id.0,"window":{"from_minute":from,"to_minute":to},"evidence":window.json(),"fights":fights,"context":context(world,id,from,to),
                    "interpretation":"review candidate; legitimate specialization and recovery can explain repetition; low risk uses effective encounter danger and observed outcomes",
                    "skill_attribution":"combat and hunting-search gains are totals in this actor/time window; they cannot be attributed exactly to weak encounters"}));
            }
        }
        let c=&player.cognition;
        if c.rejected_actions>=MIN_REJECTIONS&&share(u64::from(c.rejected_actions),u64::from(c.turn_attempts)).is_some_and(|value|value>=REJECTION_SHARE) {
            candidates.push(json!({"kind":"repeated-rejected-actions","classification":"behavioral-review","player_id":id.0,"window":{"from_minute":0,"to_minute":until},"rejected_actions":c.rejected_actions,"turn_attempts":c.turn_attempts,"rejection_share_milli":share(u64::from(c.rejected_actions),u64::from(c.turn_attempts)),"retry_fallbacks":c.retry_fallbacks,"context":context(world,id,0,until),"interpretation":"cumulative rejection pressure; counters cannot establish one exact repeated action or its timestamps"}));
        }
        for ((skill,source),(applications,gain)) in &actor.instant {
            if *applications>=MIN_INSTANT_APPLICATIONS&&*gain>=INSTANT_GAIN&&share(*gain,*applications).is_some_and(|value|value>=5_000) {
                candidates.push(json!({"kind":"high-instant-skill-learning","classification":"behavioral-review","player_id":id.0,"skill_id":skill,"source":source,"positive_gain_applications":applications,"proficiency_gain":gain,"gain_per_positive_application_milli":share(*gain,*applications),"window":{"from_minute":observed_from,"to_minute":until},"context":context(world,id,observed_from,until),"interpretation":"instantaneous learning is allowed; review reward and resource accounting; costs and zero-gain care uses are unobserved, so free practice and gain per care use are unsupported"}));
            }
        }
        for crossing in &actor.rank_crossings {
            let minute=crossing["minute"].as_u64().expect("crossing time") as u32;
            if f1_clear.is_some_and(|clear|minute<=clear)||minute<WINDOW_DAYS*MINUTES_PER_DAY {
                candidates.push(json!({"kind":if f1_clear.is_some_and(|clear|minute<=clear) {"rank-v-attained-before-floor-1-clear"} else {"early-rank-v-attainment"},"classification":"behavioral-review","player_id":id.0,"attainment":crossing,"floor_1_clear_minute":f1_clear,"context":context(world,id,minute,minute),"interpretation":"authored rank crossing; review pacing and source, rather than treating specialization as a mechanical failure"}));
            }
        }
        rows.push(json!({"player_id":id.0,"observed":events.map(|_|total.json()),
            "most_weak_encounters_window":best.map(|(start,window)|json!({"from_minute":start*MINUTES_PER_DAY,"to_minute":(start+WINDOW_DAYS)*MINUTES_PER_DAY,"evidence":window.json()})),
            "cognition":{"decisions":c.decisions,"turn_attempts":c.turn_attempts,"rejected_actions":c.rejected_actions,"retry_fallbacks":c.retry_fallbacks,"completed_intention_minutes":c.completed_intention_minutes,"waking_minutes":c.waking_minutes,"voluntary_switches":c.voluntary_switches},
            "instant_skill_learning":actor.instant.iter().map(|((skill,source),(count,gain))|json!({"skill_id":skill,"source":source,"positive_gain_applications":count,"proficiency_gain":gain})).collect::<Vec<_>>(),
            "rank_v_crossings":actor.rank_crossings}));
    }
    candidates.sort_by_key(|row|(row["kind"].as_str().unwrap_or("").to_owned(),row["player_id"].as_u64().unwrap_or(0)));
    Ok(json!({"format":1,"coverage":{"saved_world_invariants":"supported","cognition":"cumulative saved counters", "encounters":if events.is_some() {"captured"} else {"unsupported"},"actor_activity_and_learning":if events.is_some() {"captured"} else {"unsupported"},"from_minute":events.map(|_|observed_from),"to_minute":world.time.0,"trace_events":events.map(|events|events.len()),"authored_rank_v_threshold":rank_v,"floor_1_clear_minute":f1_clear},
        "detection_policy":{"scope":"tool review policy; never changes simulation behavior","window_days":WINDOW_DAYS,"window_step_days":1,"window_alignment":"elapsed minute multiples of one day; complete windows only","minimum_encounters":MIN_FIGHTS,"minimum_days_with_encounters":10,"weak_effective_danger_delta_at_most":-2,"minimum_weak_share_milli":WEAK_SHARE,"minimum_hunt_waking_share_milli":HUNT_SHARE,"minimum_location_concentration_milli":LOCATION_SHARE,"maximum_substantive_activity_families":3,"maximum_adverse_outcome_share_milli":50,"maximum_wounds_per_encounter_milli":100,"idle_minimum_minutes":MIN_IDLE_MINUTES,"idle_waking_share_milli":900,"minimum_rejected_actions":MIN_REJECTIONS,"minimum_rejection_share_milli":REJECTION_SHARE,"instant_minimum_positive_gain_applications":MIN_INSTANT_APPLICATIONS,"instant_minimum_proficiency_gain":INSTANT_GAIN,"instant_minimum_gain_per_positive_application_milli":5_000},
        "mechanical_failures":failures,"behavioral_review_candidates":candidates,"actors":rows,
        "uncovered":["universal unrealism scoring; social, market, craft and resource exploits require dedicated causal evidence","exact weak-encounter attribution of skill gains and loot vendor income","historical career and method changes; continuous injury/nerve history","free care practice and gain per all care uses: resource costs and zero-gain uses are not captured","pre-capture rank attainment and uncaptured short repeated action sequences; cumulative counters do not prove loops"]}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_sim::tuning_trace::EpisodeEnd;

    fn farmer() -> Window {
        Window { fights:120, weak:116, weak_wins:116, weak_xp:120, weak_col:500,
            waking:10_000, hunt:9_000, locations:BTreeMap::from([(0,116),(1,4)]),
            activities:BTreeMap::from([("hunt",9_000),("travel",1_000)]),encounter_days:(0..14).collect(), ..Window::default() }
    }

    #[test]
    fn repeated_rewarding_weak_hunts_are_review_candidates() {
        assert!(farmer().farming_candidate());
        let mut no_reward=farmer();no_reward.weak_xp=0;no_reward.weak_col=0;
        assert!(!no_reward.farming_candidate());
        no_reward.combat_gain=40;
        assert!(no_reward.farming_candidate());
    }

    #[test]
    fn mixed_work_and_short_exposure_are_near_misses() {
        let mut mixed=farmer();mixed.hunt=3_000;mixed.activities.insert("making",6_000);
        assert!(!mixed.farming_candidate());
        let mut short=farmer();short.fights=20;short.weak=20;short.weak_wins=20;
        assert!(!short.farming_candidate());
    }

    #[test]
    fn danger_uses_encounter_group_adjustment() {
        assert!(weak_encounter(10,Some(7)));
        assert!(!weak_encounter(10,Some(10)));
        assert!(!weak_encounter(10,None));
        let mut appropriate=farmer();appropriate.weak=0;appropriate.weak_wins=0;
        assert!(!appropriate.farming_candidate());
    }

    #[test]
    fn injured_rest_is_context_and_not_an_idle_failure() {
        let mut rest=Window {waking:4_000,idle:3_900,..Window::default()};
        assert!(rest.idle_candidate(false));
        assert!(!rest.idle_candidate(true));
        rest.idle=0;rest.activities.insert("rest",20_000);
        assert!(!rest.idle_candidate(false));
    }

    #[test]
    fn missing_capture_is_unsupported_and_mechanical_failures_stay_separate() {
        let content=crate::test_support::content();let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        let absent=report(&world,None).unwrap();
        assert_eq!(absent["coverage"]["encounters"],"unsupported");
        assert!(absent["actors"][0]["observed"].is_null());
        world.time=SimTime(20_160);
        let invalid=TuningEvent::Episode {player:PlayerId(0),episode:EpisodeId(0),action:Action::Hunt {hours:1},location:LocationId(0),
            start:SimTime(20),observed_from:SimTime(20),end:SimTime(10),planned_end:SimTime(30),end_reason:EpisodeEnd::Completed,xp:Some(0),col:Some(0)};
        let value=report(&world,Some(&[invalid])).unwrap();
        assert!(value["mechanical_failures"].as_array().unwrap().iter().any(|failure|failure["kind"]=="invalid-episode-interval"));
        assert!(value["behavioral_review_candidates"].as_array().unwrap().is_empty());
    }

    #[test]
    fn deceased_nerve_metadata_is_valid_but_later_decisions_and_live_states_are_not() {
        let content=crate::test_support::content();let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        world.time=SimTime(30);world.players[0].life=Life::Dead {at:SimTime(10),event:EventId(0)};
        let events=[
            TuningEvent::NerveState {time:SimTime(20),player:PlayerId(0),stress:84,band:4,actor_level:1,alive:false},
            TuningEvent::DecisionMade {time:SimTime(20),player:PlayerId(0),any_bindable_step:false},
            TuningEvent::NerveState {time:SimTime(20),player:PlayerId(0),stress:84,band:4,actor_level:1,alive:true},
            TuningEvent::NerveState {time:SimTime(40),player:PlayerId(0),stress:74,band:4,actor_level:1,alive:false},
        ];
        let value=report(&world,Some(&events)).unwrap();
        let indices=value["mechanical_failures"].as_array().unwrap().iter().filter_map(|failure|failure["trace_index"].as_u64()).collect::<Vec<_>>();
        assert_eq!(indices,vec![1,2,3]);
    }

    fn captured_hunts(days:u32,danger:i32,count:u16,mixed_work:bool)->(World,Vec<TuningEvent>) {
        let content=crate::test_support::content();let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        world.time=SimTime(days*MINUTES_PER_DAY);world.players[0].body.level=10;
        let adjustment=count.saturating_sub(content.tuning.encounter_group_danger_after).min(content.tuning.encounter_group_danger_cap);
        let monster=content.monsters.iter().find(|monster|i32::from(monster.level)+i32::from(adjustment)==danger).expect("fixture has authored danger").id;
        let mut events=Vec::new();
        for day in 0..days {
            let at=day*MINUTES_PER_DAY;
            let action=if mixed_work&&day%2==1 {Action::Explore} else {Action::Hunt {hours:10}};
            events.push(TuningEvent::Episode {player:PlayerId(0),episode:EpisodeId(day),action,
                location:LocationId(0),start:SimTime(at),observed_from:SimTime(at),end:SimTime(at+600),planned_end:SimTime(at+600),
                end_reason:EpisodeEnd::Completed,xp:Some(10),col:Some(20)});
            if !mixed_work||day%2==0 {
                for ordinal in 0..10 {
                    events.push(TuningEvent::Encounter {fight:FightId(day*10+ordinal),episode:Some(EpisodeId(day)),index:ordinal as u16,time:SimTime(at+300),
                        player:PlayerId(0),starting_level:10,effective_danger:Some(danger),monster:Some(monster),count,location:LocationId(0),boss:None,party_size:1,
                        result:FightResult::Won,actor_outcome:EncounterOutcome::Active,xp:1,col:2,new_wounds:Vec::new(),combat_ticks:20,nonlethal:false});
                }
            }
        }
        (world,events)
    }

    fn has_farming(value:&Value)->bool {
        value["behavioral_review_candidates"].as_array().unwrap().iter().any(|row|row["kind"]=="sustained-low-risk-reward-farming")
    }

    #[test]
    fn captured_cheese_and_normal_group_danger_near_misses() {
        let (world,events)=captured_hunts(14,7,1,false);let value=report(&world,Some(&events)).unwrap();
        assert!(has_farming(&value));
        assert_eq!(value["behavioral_review_candidates"][0]["classification"],"behavioral-review");
        assert_eq!(value["behavioral_review_candidates"][0]["evidence"]["weak_encounter_xp"],140);
        let (world,events)=captured_hunts(14,10,1,false);
        assert!(!has_farming(&report(&world,Some(&events)).unwrap()));
        // The bare creature can be weak while its authored group adjustment makes the encounter dangerous:
        // two levels below the hunter, in a group of six the tuning lifts above that.
        let tuning=&crate::test_support::content().tuning;
        let lift=6u16.saturating_sub(tuning.encounter_group_danger_after).min(tuning.encounter_group_danger_cap);assert!(lift>0);
        let (world,events)=captured_hunts(14,8+i32::from(lift),6,false);
        let monster=events.iter().find_map(|event|match event {TuningEvent::Encounter {monster,..}=>*monster,_=>None}).unwrap();
        assert!(weak_encounter(10,Some(i32::from(world.content.monsters[monster.index()].level))));
        assert!(!has_farming(&report(&world,Some(&events)).unwrap()));
        let (world,events)=captured_hunts(7,7,1,false);
        assert!(!has_farming(&report(&world,Some(&events)).unwrap()));
        let (world,events)=captured_hunts(14,7,1,true);
        assert!(!has_farming(&report(&world,Some(&events)).unwrap()));
    }

    #[test]
    fn captured_recovery_waiting_preserves_injury_context_without_idle_flag() {
        let (mut world,mut events)=captured_hunts(14,7,1,false);
        events.retain(|event|matches!(event,TuningEvent::Episode {..}));
        for event in &mut events {if let TuningEvent::Episode {action,..}=event {*action=Action::Wait {minutes:600};}}
        world.players[0].days=(0..15).map(|day|DayMark {day,level:10,held:DayMark::WOUNDED,wallet:0}).collect();
        let value=report(&world,Some(&events)).unwrap();
        assert!(!value["behavioral_review_candidates"].as_array().unwrap().iter().any(|row|row["kind"]=="sustained-idle-waiting"));
        world.players[0].days.clear();
        let value=report(&world,Some(&events)).unwrap();
        assert!(value["behavioral_review_candidates"].as_array().unwrap().iter().any(|row|row["kind"]=="sustained-idle-waiting"));
    }

    #[test]
    fn rank_attainment_before_clear_uses_authored_rung_and_trace_time() {
        let content=crate::test_support::content();let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        world.time=SimTime(40*MINUTES_PER_DAY);
        let boss=world.content.floors.iter().find(|floor|floor.number==1).unwrap().boss.unwrap();
        world.bosses[boss.index()].fallen=Some((world.time,PlayerId(0)));
        let scale=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).unwrap();
        let threshold=world.content.scales[scale.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some("V")).unwrap().at as u16;
        let event=TuningEvent::SkillGain {time:SimTime(30*MINUTES_PER_DAY),player:PlayerId(0),skill:world.content.skills[0].id,
            before:threshold-1,after:threshold,source:SkillLearningSource::Crafting,practice_minutes:Some(60)};
        let value=report(&world,Some(&[event])).unwrap();
        let flag=value["behavioral_review_candidates"].as_array().unwrap().iter().find(|flag|flag["kind"]=="rank-v-attained-before-floor-1-clear").unwrap();
        assert_eq!(flag["attainment"]["authored_rank_v_threshold"],threshold);
        assert_eq!(flag["attainment"]["minute"],30*MINUTES_PER_DAY);
        assert_eq!(flag["classification"],"behavioral-review");
    }

    #[test]
    fn overlapping_work_and_posthumous_events_are_mechanical_failures() {
        let (mut world,_)=captured_hunts(14,7,1,false);
        world.players[0].life=Life::Dead {at:SimTime(15),event:EventId(0)};
        let episode=|id,start,end|TuningEvent::Episode {player:PlayerId(0),episode:EpisodeId(id),action:Action::Hunt {hours:1},location:LocationId(0),
            start:SimTime(start),observed_from:SimTime(start),end:SimTime(end),planned_end:SimTime(end),end_reason:EpisodeEnd::Completed,xp:Some(0),col:Some(0)};
        let events=[episode(0,0,10),episode(1,5,14),TuningEvent::XpGain {time:SimTime(16),player:PlayerId(0),location:LocationId(0),xp:1,level_before:10,level_after:10}];
        let value=report(&world,Some(&events)).unwrap();
        let failures=value["mechanical_failures"].as_array().unwrap();
        assert!(failures.iter().any(|row|row["kind"]=="overlapping-actor-episodes"));
        assert!(failures.iter().any(|row|row["kind"]=="trace-outside-actor-lifetime"));
        assert!(value["behavioral_review_candidates"].as_array().unwrap().is_empty());
    }

    #[test]
    fn duplicate_actor_completion_is_rejected_without_double_counting_time() {
        let (world,mut events)=captured_hunts(14,7,1,false);
        let duplicate=events.iter().find(|event|matches!(event,TuningEvent::Episode {..})).unwrap().clone();
        events.push(duplicate);
        let value=report(&world,Some(&events)).unwrap();
        assert!(value["mechanical_failures"].as_array().unwrap().iter().any(|row|row["kind"]=="duplicate-episode"&&row["player_id"]==0));
        assert_eq!(value["actors"][0]["observed"]["hunt_minutes"],14*600);
    }

    #[test]
    fn shared_party_episode_identity_is_unique_per_actor() {
        let (world,mut events)=captured_hunts(14,7,1,false);
        let mut shared=events.iter().find(|event|matches!(event,TuningEvent::Episode {..})).unwrap().clone();
        if let TuningEvent::Episode {player,..}=&mut shared {*player=PlayerId(1);}
        events.push(shared);
        let value=report(&world,Some(&events)).unwrap();
        assert!(!value["mechanical_failures"].as_array().unwrap().iter().any(|row|row["kind"]=="duplicate-episode"));
        assert_eq!(value["actors"][1]["observed"]["hunt_minutes"],600);
    }
}
