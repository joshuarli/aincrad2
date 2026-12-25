//! Passive decision metrics. Controllers never read these counters.

use a2_base::ids::MethodId;
use a2_base::time::{MINUTES_PER_DAY, T0_MINUTE_OF_DAY};
use a2_base::SimTime;
use a2_content::Content;
use a2_protocol::{Action, MindStatus, Observation};
use serde::{Deserialize, Serialize};

use crate::state::Activity;

const INTENTION_DURATION_GROWTH:usize=32;
/// Room is made for a month of days at a time. Doubling it would leave up to half of a long life's days empty.
const DAY_GROWTH:usize=32;

#[derive(Clone,PartialEq,Eq,Debug,Default)]
pub struct IntentionDurationCounts {counts:Vec<(u32,u32)>}

impl IntentionDurationCounts {
    pub fn record_completed_intention(&mut self,duration:u32) {
        match self.counts.binary_search_by_key(&duration,|(known,_)|*known) {
            Ok(index)=>self.counts[index].1=self.counts[index].1.checked_add(1).expect("intention duration frequency overflow"),
            Err(index)=>{
                if self.counts.len()==self.counts.capacity(){self.counts.reserve_exact(INTENTION_DURATION_GROWTH);}
                self.counts.insert(index,(duration,1));
            }
        }
    }
    pub fn iter(&self)->impl Iterator<Item=(&u32,&u32)> {self.counts.iter().map(|(duration,count)|(duration,count))}
    pub(crate) fn backing_bytes(&self)->u64 {u64::try_from(self.counts.capacity().checked_mul(std::mem::size_of::<(u32,u32)>()).expect("intention duration allocation fits")).expect("intention duration allocation fits")}
}

impl Serialize for IntentionDurationCounts {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {
        use serde::ser::SerializeMap;
        let mut map=serializer.serialize_map(Some(self.counts.len()))?;
        for (duration,count) in &self.counts {map.serialize_entry(duration,count)?;}
        map.end()
    }
}

impl<'de> Deserialize<'de> for IntentionDurationCounts {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        struct Counts;
        impl<'de> serde::de::Visitor<'de> for Counts {
            type Value=IntentionDurationCounts;
            fn expecting(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.write_str("intention duration counts")}
            fn visit_map<M:serde::de::MapAccess<'de>>(self,mut map:M)->Result<Self::Value,M::Error> {
                let mut entries=Vec::new();
                while let Some(entry)=map.next_entry()? {entries.push(entry);}
                entries.sort_by_key(|(duration,_)|*duration);
                let mut counts:Vec<(u32,u32)>=Vec::with_capacity(entries.len());
                for (duration,count) in entries {
                    if counts.last().is_some_and(|(known,_)|*known==duration) {counts.last_mut().expect("duration count exists").1=count;}
                    else {counts.push((duration,count));}
                }
                counts.shrink_to_fit();
                Ok(IntentionDurationCounts {counts})
            }
        }
        deserializer.deserialize_map(Counts)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct CognitionMetrics {
    pub decisions: u32,
    pub turn_attempts: u32,
    pub rejected_actions: u32,
    pub rejected_acts: u32,
    pub retry_fallbacks: u32,
    pub voluntary_switches: u32,
    pub intentions_started: u32,
    pub intentions_completed: u32,
    pub completed_intention_minutes: u64,
    pub intention_durations: IntentionDurationCounts,
    pub waking_minutes: u64,
    pub career_aligned_minutes: u64,
    pub days: Vec<DayPersistence>,
    pub current_day: Option<u32>,
    pub current_intentions: Vec<(MethodId, SimTime, u32)>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DayPersistence {
    pub day: u16,
    pub waking_minutes: u16,
    pub longest_intention_minutes: u16,
}

pub fn record_review(metrics: &mut CognitionMetrics, before: &Observation, after: &MindStatus, time: SimTime, voluntary: bool) {
    metrics.decisions = metrics.decisions.checked_add(1).expect("decision count overflow");
    let previous = before.mind.intention.as_ref().map(|intention| (intention.method, intention.started));
    let next = after.intention.as_ref().map(|intention| (intention.method, intention.started));
    if previous == next { return; }
    if let Some((_, started)) = previous {
        metrics.intentions_completed = metrics.intentions_completed.checked_add(1).expect("intention count overflow");
        metrics.completed_intention_minutes = metrics.completed_intention_minutes.checked_add(u64::from(time.0 - started.0)).expect("intention time overflow");
        metrics.intention_durations.record_completed_intention(time.0 - started.0);
    }
    if next.is_some() { metrics.intentions_started = metrics.intentions_started.checked_add(1).expect("intention count overflow"); }
    if voluntary && previous.is_some() && next.is_some() {
        metrics.voluntary_switches = metrics.voluntary_switches.checked_add(1).expect("switch count overflow");
    }
}

/// Rest is sleep; waiting, recovery travel and social episodes remain waking time.
pub fn record_episode(metrics: &mut CognitionMetrics, activity: &Activity, end: SimTime, mind: &crate::mind::Mind, content: &Content) {
    if matches!(activity.action, Action::Rest { .. }) { return; }
    let aligned = mind.intention.as_ref().and_then(|intention| mind.goals.get(usize::from(intention.goal)))
        .zip(mind.career.as_ref()).is_some_and(|(goal, career)| content.careers[career.index()].goals.iter().any(|(kind, _)| *kind == goal.kind));
    let mut start = activity.started;
    while start < end {
        let day = start.day();
        let boundary = (u64::from(day) + 1) * u64::from(MINUTES_PER_DAY) - u64::from(T0_MINUTE_OF_DAY);
        let until = u32::try_from(boundary.min(u64::from(end.0))).expect("episode clock fits");
        let duration = until - start.0;
        record_waking(metrics, day, duration, mind.intention.as_ref().map(|intention| (intention.method, intention.started)), aligned);
        start = SimTime(until);
    }
}

fn record_waking(metrics: &mut CognitionMetrics, day: u32, minutes: u32, intention: Option<(MethodId, SimTime)>, aligned: bool) {
    metrics.waking_minutes = metrics.waking_minutes.checked_add(u64::from(minutes)).expect("waking time overflow");
    if aligned { metrics.career_aligned_minutes = metrics.career_aligned_minutes.checked_add(u64::from(minutes)).expect("aligned time overflow"); }
    if metrics.current_day != Some(day) {
        metrics.current_day = Some(day);
        metrics.current_intentions.clear();
        if metrics.days.len() == metrics.days.capacity() { metrics.days.reserve_exact(DAY_GROWTH); }
        metrics.days.push(DayPersistence { day: u16::try_from(day).expect("a life is short of 180 years"), waking_minutes: 0, longest_intention_minutes: 0 });
    }
    let daily = metrics.days.last_mut().expect("day added");
    daily.waking_minutes = u16::try_from(minutes).ok().and_then(|minutes| daily.waking_minutes.checked_add(minutes)).expect("daily time overflow");
    if let Some((method, started)) = intention {
        let index = metrics.current_intentions.iter().position(|&(candidate, at, _)| candidate == method && at == started);
        let total = if let Some(index) = index {
            let total = &mut metrics.current_intentions[index].2;
            *total = total.checked_add(minutes).expect("daily intention time overflow");
            *total
        } else {
            metrics.current_intentions.push((method, started, minutes));
            minutes
        };
        daily.longest_intention_minutes = daily.longest_intention_minutes.max(u16::try_from(total).expect("an intention holds no more of a day than there is"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn intention_duration_counts_keep_sorted_postcard_map_bytes() {
        let original:BTreeMap<u32,u32>=(0..128).map(|duration|(duration,(duration%4)+1)).collect();
        let mut counts=IntentionDurationCounts::default();
        for (&duration,&frequency) in &original {for _ in 0..frequency {counts.record_completed_intention(duration);}}
        let bytes=postcard::to_allocvec(&original).unwrap();
        assert_eq!(postcard::to_allocvec(&counts).unwrap(),bytes);
        let restored:IntentionDurationCounts=postcard::from_bytes(&bytes).unwrap();
        assert_eq!(restored.iter().map(|(duration,count)|(*duration,*count)).collect::<BTreeMap<_,_>>(),original);
        assert_eq!(counts.backing_bytes(),u64::try_from(counts.counts.capacity()*std::mem::size_of::<(u32,u32)>()).unwrap());
    }

    #[test]
    fn recovery_time_counts_toward_the_preserved_intention_and_days_reset() {
        let mut metrics = CognitionMetrics::default();
        let intention = Some((MethodId(2), SimTime::ZERO));
        record_waking(&mut metrics, 0, 120, intention, true);
        record_waking(&mut metrics, 0, 30, intention, false);
        record_waking(&mut metrics, 0, 60, Some((MethodId(3), SimTime(150))), true);
        assert_eq!(metrics.days[0].waking_minutes, 210);
        assert_eq!(metrics.days[0].longest_intention_minutes, 150);
        assert_eq!(metrics.career_aligned_minutes, 180);
        record_waking(&mut metrics, 1, 10, intention, true);
        assert_eq!(metrics.days[1].longest_intention_minutes, 10);
        assert_eq!(metrics.current_intentions.len(), 1);
    }
}
