//! One reckoning of what is worth telling.
//!
//! Every surface that chooses among events (a life, a floor's chapters, a list of works)
//! used to weigh them its own way. This weighs each event once, in integers, and keeps the
//! parts so that a sheet can say why a line was kept and a tool can say what was cut:
//!
//! | part | asks |
//! |---|---|
//! | rarity | how many events of this kind are there in this world: a kind that happened to everyone is no news about anyone |
//! | consequence | did anything recorded follow from it, each follower counting by its own weight |
//! | stakes | a life, a limb, a share of a purse, a tie that turned, a boss |
//! | novelty | the first of its kind, and the last |
//! | closure | does it complete something an earlier event opened |
//!
//! Everything is read from the chronicle and the words' stakes; nothing is resolved again.

use a2_base::fixed::mul_div;
use a2_content::Content;
use a2_protocol::ReasonRef;
use a2_sim::{World,state::Life};
use crate::history::Causes;
use std::collections::BTreeSet;

pub const RECALL_TOP_PERMILLE:usize=30;
pub const RECALL_STAKES:u16=500;

/// A thing is rare while it has happened no more than once for every this many people.
pub const PEOPLE_PER_RARE: usize = 10;
/// A following event counts for what came before by this share of its own rarity-weighted
/// weight, permille, and a follower's own consequences by half that again.
const FOLLOWER_SHARE: i64 = 250;
/// What follows an event counts for it by no more, in all, than this many times its own weight.
const CONSEQUENCE_CAP: i64 = 2;
/// The most that being well known adds to what is at stake in one event.
const RENOWN_CAP: i64 = 300;
/// Kinds that close what an earlier event opened: a promise kept or broken, a proposal turned down or taken back.
const CLOSING: [&str; 5] = ["commitment-kept", "commitment-broken", "commitment-refused", "commitment-withdrawn", "commitment-void"];

/// Kinds that note the run itself and are worth telling to no one: they score nothing, so no list of the notable holds them.
const NOT_A_HAPPENING: [&str; 1] = ["run-ended"];

/// The rarity threshold for a roster in the u16 population domain.
pub fn rare_limit(people: usize) -> i64 {
    assert!(people<=usize::from(u16::MAX),"population exceeds the birth domain");
    i64::try_from((people/PEOPLE_PER_RARE).max(1)).expect("a population fits")
}

/// A weight as far as its rarity keeps it: all of it for a thing that has happened no more
/// than `limit` times, and less as it happens more.
/// Weights come from u16 significance plus an i32 curve; counts come from EventId,
/// and the rarity limit comes from a u16 roster divided by PEOPLE_PER_RARE.
pub fn kept(weight: i64, times: i64, limit: i64) -> i64 {
    assert!((0..=i64::from(i32::MAX)+i64::from(u16::MAX)).contains(&weight),"rarity weight exceeds event significance and curve domain");
    assert!((1..=i64::from(u32::MAX)+1).contains(&times),"rarity count exceeds chronicle identity domain");
    assert!((1..=rare_limit(usize::from(u16::MAX))).contains(&limit),"rarity limit exceeds population domain");
    mul_div(weight,limit+1,limit+times)
}

/// Why an event is worth what it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts { pub rarity: i64, pub consequence: i64, pub stakes: i64, pub novelty: i64, pub closure: i64 }
impl Parts {
    pub fn total(&self) -> i64 { self.rarity + self.consequence + self.stakes + self.novelty + self.closure }
}

/// The parts of every event of a chronicle, in chronicle order.
pub struct Reckoning { parts: Vec<Parts> }

impl Reckoning {
    pub fn new(world: &World, content: &Content) -> Self {
        let events = &world.chronicle;
        let limit = rare_limit(world.players.len());
        let mut times = vec![0i64; content.chronicle_kinds.len()];
        let mut last = vec![usize::MAX; content.chronicle_kinds.len()];
        for (position, event) in events.held(..).enumerate() { times[event.kind.index()] += 1; last[event.kind.index()] = position; }
        // How many people know each person, for the weight of what happens to someone known.
        let mut known_by = vec![0i64; world.players.len()];
        for player in &world.players { for edge in &player.relations { if edge.familiarity.get() > 0 { known_by[edge.to.index()] += 1; } } }
        let tuning = &content.tuning;
        let mut seen_kind = vec![false; content.chronicle_kinds.len()];
        let mut seen_actor = vec![false; world.players.len()];
        let mut parts: Vec<Parts> = Vec::with_capacity(events.len());
        let mut weights: Vec<i64> = Vec::with_capacity(events.len());
        for (position, event) in events.held(..).enumerate() {
            let kind = &content.chronicle_kinds[event.kind.index()];
            // The record closing is the tool's note on the run, not something that happened to anyone.
            if NOT_A_HAPPENING.contains(&kind.name.as_str()) { weights.push(0); parts.push(Parts::default()); continue; }
            let mut weight = i64::from(kind.significance);
            if let Some(curve) = kind.magnitude_curve { weight += i64::from(content.curves[curve.index()].curve.eval(event.value)); }
            let weight = weight.max(0);
            let mut part = Parts { rarity: kept(weight, times[event.kind.index()], limit), ..Parts::default() };
            // What is at stake is worth what it is as far as it is rare: a thousand broken promises are not a thousand lives.
            part.stakes = kept(i64::from(world.telling.stakes(event.kind)), times[event.kind.index()], limit);
            if !std::mem::replace(&mut seen_kind[event.kind.index()], true) { part.novelty += i64::from(tuning.significance_rarity_bonus); }
            if last[event.kind.index()] == position && times[event.kind.index()] > 1 { part.novelty += i64::from(tuning.significance_rarity_bonus) / 2; }
            // The first time a person is in the record, how well known they are counts for it, up to a cap:
            // a crowd arriving together is no more at stake than its best known member.
            let mut renown = 0;
            for actor in &event.actors { if !std::mem::replace(&mut seen_actor[actor.index()], true) { renown = renown.max(known_by[actor.index()] * i64::from(tuning.significance_participant_weight)); } }
            part.stakes += renown.min(RENOWN_CAP);
            // A turn against someone's own memory of the other is a tie that turned.
            if event.reasons.iter().any(|reason| reason.weight < 0 && matches!(reason.reference, ReasonRef::Memory { .. })) { part.stakes += i64::from(tuning.significance_reversal_bonus); }
            if event.commitment.is_some() && CLOSING.contains(&kind.name.as_str()) { part.closure = mul_div(part.rarity, FOLLOWER_SHARE, 1000); }
            weights.push(weight);
            parts.push(part);
        }
        // What followed: every event counts for its causes by a share of its own worth, and
        // what followed that by half. Later events are visited first, so each is whole when it is counted.
        let causes = Causes::new(world);
        let mut followed = vec![0i64; events.len()];
        let mut reader = events.reader();
        for position in (0..events.len()).rev() {
            let own = mul_div(parts[position].rarity, FOLLOWER_SHARE, 1000) + followed[position] / 2;
            if own == 0 { continue; }
            for cause in causes.direct(reader.get(position).expect("a chronicle event is recorded")) {
                if let Some(at) = causes.position_of(cause) { followed[at] += own; }
            }
        }
        for (position, part) in parts.iter_mut().enumerate() { part.consequence = followed[position].min(weights[position] * CONSEQUENCE_CAP); }
        Self { parts }
    }
    /// The parts of the event at that place in the chronicle.
    pub fn parts(&self, position: usize) -> Parts { self.parts[position] }
    /// Every event's total, in chronicle order.
    pub fn scores(&self) -> Vec<i64> { self.parts.iter().map(Parts::total).collect() }
    pub fn len(&self) -> usize { self.parts.len() }
    pub fn is_empty(&self) -> bool { self.parts.is_empty() }
}

/// Every event's total notability, in chronicle order.
pub fn scores(world: &World, content: &Content) -> Vec<i64> { Reckoning::new(world, content).scores() }

pub(crate) enum RecallActorOrder { Sorted, FirstSeen }
pub(crate) struct RecallEvents {people:Vec<Vec<(a2_base::ids::EventId,usize,bool)>>,len:usize}
impl RecallEvents {
    pub(crate) fn new(people:usize,len:usize)->Self {Self {people:vec![Vec::new();people],len}}
    pub(crate) fn push(&mut self,world:&World,content:&Content,position:usize,event:&a2_sim::state::ChronicleEvent,order:RecallActorOrder) {
        match order {
            RecallActorOrder::Sorted=>{
                let mut actors=event.actors.clone();actors.sort_unstable();actors.dedup();
                self.push_actors(world,content,position,event,actors.into_iter());
            },
            RecallActorOrder::FirstSeen=>self.push_actors(world,content,position,event,event.actors.iter().enumerate().filter(|(at,actor)|!event.actors[..*at].contains(actor)).map(|(_,actor)|*actor)),
        }
    }
    fn push_actors(&mut self,world:&World,content:&Content,position:usize,event:&a2_sim::state::ChronicleEvent,actors:impl Iterator<Item=a2_base::ids::PlayerId>) {
        for actor in actors {
            let died_before=matches!(world.players[actor.index()].life,Life::Dead {at,..} if at<event.time);
            let heard_of_others=content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::AffairDiscovered)&&event.actors.first()==Some(&actor);
            let eligible=world.telling.stakes(event.kind)>=RECALL_STAKES&&!died_before&&!heard_of_others;
            self.people[actor.index()].push((event.id,position,eligible));
        }
    }
    pub(crate) fn finish(self,scores:&[i64])->Vec<BTreeSet<a2_base::ids::EventId>> {
        assert_eq!(scores.len(),self.len,"one notability score per chronicle event");
        self.people.into_iter().map(|mut events| {
            events.sort_by_key(|(id,position,_)|(std::cmp::Reverse(scores[*position]),*id));
            let top=(events.len()*RECALL_TOP_PERMILLE/1000).max(usize::from(!events.is_empty()));
            events.into_iter().take(top).filter_map(|(id,_,eligible)|eligible.then_some(id)).collect()
        }).collect()
    }
}

pub fn top_stakes_events_by_person(world:&World,content:&Content,scores:&[i64])->Vec<BTreeSet<a2_base::ids::EventId>> {
    assert_eq!(scores.len(),world.chronicle.len(),"one notability score per chronicle event");
    let mut events=RecallEvents::new(world.players.len(),world.chronicle.len());
    for (position,event) in world.chronicle.held(..).enumerate() {events.push(world,content,position,&event,RecallActorOrder::Sorted);}
    events.finish(scores)
}

#[cfg(test)]
pub(crate) fn previous_top_stakes_events_by_person(world:&World,content:&Content,scores:&[i64])->Vec<BTreeSet<a2_base::ids::EventId>> {
    assert_eq!(scores.len(),world.chronicle.len(),"one notability score per chronicle event");
    let mut events=vec![Vec::new();world.players.len()];
    for (event,score) in world.chronicle.held(..).zip(scores) {
        let mut actors=event.actors.clone();actors.sort_unstable();actors.dedup();
        for actor in actors {
            let died_before=matches!(world.players[actor.index()].life,Life::Dead {at,..} if at<event.time);
            let heard_of_others=content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::AffairDiscovered)
                &&event.actors.first()==Some(&actor);
            let eligible=world.telling.stakes(event.kind)>=RECALL_STAKES&&!died_before&&!heard_of_others;
            events[actor.index()].push((event.id,*score,eligible));
        }
    }
    events.into_iter().map(|mut events|{
        events.sort_by_key(|(id,score,_)|(std::cmp::Reverse(*score),*id));
        let top=(events.len()*RECALL_TOP_PERMILLE/1000).max(usize::from(!events.is_empty()));
        events.into_iter().take(top).filter_map(|(id,_,eligible)|eligible.then_some(id)).collect()
    }).collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weight_is_kept_as_far_as_the_thing_is_rare() {
        assert_eq!(kept(1000, 1, 20), 1000, "one of its kind keeps all of it");
        assert_eq!(kept(1000, 20, 20), 1000 * 21 / 40);
        assert!(kept(1000, 4000, 20) < 10, "what happened to everyone is news about no one");
        assert_eq!(rare_limit(200), 20);
        assert_eq!(rare_limit(5), 1);
    }

    #[test]
    fn a_real_run_is_reckoned_once_with_its_parts_kept_and_what_followed_capped() {
        let (content, world) = crate::test_run::twelve_days();
        let reckoning = Reckoning::new(world, content);
        assert_eq!(reckoning.len(), world.chronicle.len());
        let mut followed = 0;
        for (at, event) in world.chronicle.iter().enumerate() {
            let parts = reckoning.parts(at);
            assert!(parts.rarity >= 0 && parts.consequence >= 0 && parts.stakes >= 0);
            assert!(parts.consequence <= i64::from(content.chronicle_kinds[event.kind.index()].significance).max(0) * CONSEQUENCE_CAP + 2000, "what followed is capped by the event's own weight");
            followed += i64::from(parts.consequence > 0);
        }
        assert!(followed > 0, "a real run has causes with consequences");
        assert_eq!(reckoning.scores(), scores(world, content), "one reckoning, however it is asked");
        let death = world.chronicle.iter().position(|event| content.chronicle_kinds[event.kind.index()].name == "death");
        if let Some(death) = death {
            // A life at stake is worth all of it while deaths are rare and less as they are not.
            let deaths = world.chronicle.iter().filter(|event| content.chronicle_kinds[event.kind.index()].name == "death").count();
            let whole = kept(1500, i64::try_from(deaths).unwrap(), rare_limit(world.players.len()));
            assert!(reckoning.parts(death).stakes >= whole, "a death puts a life at stake as far as deaths are rare");
        }
    }

    #[test]
    fn the_record_closing_is_worth_nothing_to_tell() {
        let (content, world) = crate::test_run::twelve_days();
        let mut world = world.clone();
        let kind = |name: &str| content.chronicle_kinds.iter().find(|kind| kind.name == name).unwrap().id;
        let mut closing = world.chronicle[0].clone();
        closing.kind = kind("run-ended");
        closing.actors.clear();
        closing.id = a2_base::ids::EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(closing);
        let reckoning = Reckoning::new(&world, content);
        assert_eq!(reckoning.parts(world.chronicle.len() - 1), Parts::default());
        assert!((0..world.chronicle.len() - 1).any(|at| reckoning.parts(at).total() > 0), "the rest of the record is still reckoned");
    }
}

#[cfg(test)]
mod rarity_numeric_tests {
    use super::kept;
    #[test]
    fn retained_weight_keeps_the_complete_game_weight_and_rarity_domain() {
        for (weight,times,limit) in [(i64::from(i32::MAX)+i64::from(u16::MAX),2,6553),(999,4000,20),(0,1,1)] {
            let exact=(i128::from(weight)*i128::from(limit+1)).div_euclid(i128::from(limit+times));
            assert_eq!(i128::from(kept(weight,times,limit)),exact);
        }
    }
}

#[cfg(test)]
mod rarity_ingress_tests {
    use super::{kept,rare_limit};
    #[test]
    fn rarity_requires_event_weights_counts_and_population_limits() {
        for (weight,times,limit) in [(-1,1,1),(i64::from(i32::MAX)+i64::from(u16::MAX)+1,1,1),(1,0,1),(1,i64::from(u32::MAX)+2,1),(1,1,0),(1,1,6554)] {
            assert!(std::panic::catch_unwind(||kept(weight,times,limit)).is_err());
        }
        assert!(std::panic::catch_unwind(||rare_limit(usize::from(u16::MAX)+1)).is_err());
    }
}
