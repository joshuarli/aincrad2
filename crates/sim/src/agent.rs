//! Subjective utility planning with persistent careers, goals and intentions.

use a2_base::fixed::{mul_div, mul_pm};
use a2_base::ids::*;
use a2_base::time::{MINUTES_PER_DAY, MINUTES_PER_HOUR, T0_MINUTE_OF_DAY};
use a2_base::{Permille, SimTime};
use a2_content::registry::MAX_INTENTION_STEPS;
use a2_content::runtime::*;
use a2_content::{ConsiderationArgument, Content, ItemKind, StepDef, StepOperator, WeightedConsideration};
use a2_protocol::*;
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;
use crate::view::{AgentView, MemoryView};
use crate::life::making::materials::{bill_short, bulk_price, deals_in_bulk, good_for, stock_needed, stock_spare, stock_to_part_with, stock_worth};

mod routes;
mod scoring;
mod careers;
mod social;
mod methods;
mod actions;
mod life;
pub(crate) mod craft;
use routes::*;
use scoring::*;
use careers::*;
use social::*;
use methods::*;
use actions::*;
use craft::*;
pub use routes::travel_minutes_view;
pub use careers::{career_reasons_view,goal_reasons_view,trace_view,review_view,review_with_cause_view,review_with_transitions_view};
pub use actions::{decide_view,decide_with_evidence_view};
pub use life::Candidate;
pub(crate) use routes::{willing_to_party_view,can_announce_raid,standing_boss};
pub(crate) use scoring::input;
pub(crate) use careers::review_in_view;
pub(crate) use social::reply_evidence_view;
pub(crate) use careers::recent_career_shock;
pub(crate) use careers::career_reasons_for_change_view;
#[cfg(test)] mod fixtures;

pub const MAX_DECISION_BELIEF_USES: usize = 4;

/// Only facts used by an executed decision branch are eligible causal evidence.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DecisionBeliefUse {
    pub decision_maker: PlayerId,
    pub fact: FactRef,
    pub value: i32,
}

/// A decision trace is regenerated from the subjective observation; it stores no world state.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DecisionTrace {
    pub careers: Vec<CandidateScore>,
    pub methods: Vec<CandidateScore>,
    pub proposals: Vec<ProposalScore>,
    pub obligations: Vec<ObligationScore>,
    pub retention: Option<RetentionScore>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CandidateScore {
    pub id: u16,
    pub goal: Option<u8>,
    pub utility: i32,
    pub allowed: bool,
    pub terms: Vec<Reason>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ProposalScore {
    pub message: MessageId,
    pub utility: i32,
    pub accept: bool,
    pub terms: Vec<Reason>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ObligationScore {
    pub commitment: CommitmentId,
    pub keep: i32,
    pub alternative: i32,
    pub due: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RetentionScore {
    pub method: MethodId,
    pub current: i32,
    pub best_alternative: i32,
    pub inertia: i32,
    pub protected: bool,
    pub assumptions_valid: bool,
    pub retained: bool,
}

/// What one deliberation has already worked out about its own observation.
///
/// A review or decision asks the same subjective questions over and over: how far is
/// that place, do I know it exists, how dangerous do I believe it is, where would I
/// train. Each answer depends only on the observation and the pack, and both are
/// borrowed here for as long as the answers are kept, so nothing kept can go stale and
/// nothing has to be invalidated. It is working memory for one call: never stored, never
/// part of any state, and it reads nothing an observation does not hold.
pub(crate) struct Deliberation<'a, 'v> {
    observation: &'a AgentView<'v>,
    content: &'a Content,
    routes: OnceCell<Vec<Option<(u32, LocationId)>>>,
    known: OnceCell<Vec<bool>>,
    dangers: OnceCell<Vec<Option<i32>>>,
    risks: OnceCell<Vec<OnceCell<i32>>>,
    frontier: OnceCell<Option<LocationId>>,
    training_zone: OnceCell<Option<LocationId>>,
    /// By whether the safest zone was asked for.
    hunting_zone: [OnceCell<Option<LocationId>>; 2],
    /// By whether the town must hold tavern sessions.
    safe_town: [OnceCell<Option<LocationId>>; 2],
}

impl<'a, 'v> Deliberation<'a, 'v> {
    pub(crate) fn new(observation: &'a AgentView<'v>, content: &'a Content) -> Self {
        Deliberation { observation, content, routes: OnceCell::new(), known: OnceCell::new(), dangers: OnceCell::new(), risks: OnceCell::new(),
            frontier: OnceCell::new(), training_zone: OnceCell::new(), hunting_zone: [OnceCell::new(), OnceCell::new()], safe_town: [OnceCell::new(), OnceCell::new()] }
    }
    /// Answers are kept for the pack the deliberation was opened with and no other.
    fn same_pack(&self, content: &Content) { assert!(std::ptr::eq(self.content, content), "a deliberation answers for one pack"); }
    fn shortest_routes(&self, content: &Content) -> &[Option<(u32, LocationId)>] { self.same_pack(content); self.routes.get_or_init(|| shortest_routes(self.observation, content)) }
    fn known_locations(&self, content: &Content) -> &[bool] { self.same_pack(content); self.known.get_or_init(|| known_locations_table(self.observation, content)) }
    fn zone_dangers(&self, content: &Content) -> &[Option<i32>] { self.same_pack(content); self.dangers.get_or_init(|| zone_dangers_table(self.observation, content)) }
    fn risks(&self, content: &Content) -> &[OnceCell<i32>] { self.same_pack(content); self.risks.get_or_init(|| vec![OnceCell::new(); content.locations.len()]) }
}

impl<'v> std::ops::Deref for Deliberation<'_, 'v> {
    type Target = AgentView<'v>;
    fn deref(&self) -> &AgentView<'v> { self.observation }
}

fn assumptions_valid(view: &AgentView<'_>, intention: &IntentionStatus) -> bool {
    intention.assumptions.iter().all(|a| view.beliefs.iter().any(|b| b.fact == a.fact && b.value == a.value && b.confidence >= a.confidence_min))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ReviewCause {
    Retained,
    Initial,
    CareerChanged,
    Failure,
    AssumptionBroken,
    GoalCompleted,
    MethodCompleted,
    Voluntary,
    Emergency,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum GoalTransition {
    Adopted(GoalStatus),
    Achieved(GoalStatus),
    Abandoned(GoalStatus),
}

fn now(view: &AgentView<'_>) -> SimTime {
    SimTime(view.time.day.checked_mul(MINUTES_PER_DAY).expect("simulation clock overflow")
        .checked_add(view.time.minute_of_day).expect("simulation clock overflow")
        .checked_sub(T0_MINUTE_OF_DAY).expect("clock precedes simulation start"))
}

fn trait_value(view: &AgentView<'_>, content: &Content, name: TraitName) -> i32 {
    let kind = content.runtime.trait_kind(name);
    view.mind.traits.iter().find(|t| Some(t.kind) == kind)
        .map_or(0, |t| i32::from(t.value.get()))
}

fn fact_kind(content: &Content, name: FactName) -> Option<FactKindId> { content.runtime.fact(name) }

/// What the observer holds that `player` does: of themself their own career, and of
/// anyone else what their relationship with them records.
fn occupation_of(view: &AgentView<'_>, player: PlayerId) -> Option<CareerId> {
    if player == view.me.id { return view.mind.career; }
    view.relationships.with(player).and_then(|known| known.occupation)
}

/// Whether the observer knows `player` to be dead. Of someone they have no relationship with they know nothing.
fn known_dead(view: &AgentView<'_>, player: PlayerId) -> bool { view.relationships.with(player).is_some_and(|known| known.dead) }

/// Where the observer last saw `player`, or last heard they were.
fn last_seen(view: &AgentView<'_>, player: PlayerId) -> Option<LocationId> { view.relationships.with(player).and_then(|known| known.seen).map(|seen| seen.at) }

fn belief(view: &AgentView<'_>, content: &Content, name: FactName, a: u32, b: u32) -> Option<BeliefStatus> {
    let kind = fact_kind(content, name)?;
    view.beliefs.of(&FactRef { kind, a, b })
}


pub fn travel_minutes(view: &Observation, content: &Content, target: LocationId) -> Option<u32> { travel_minutes_view(&AgentView::from_observation(view),content,target) }
pub fn career_reasons(view: &Observation, content: &Content, career: CareerId) -> Vec<Reason> { career_reasons_view(&AgentView::from_observation(view),content,career) }
pub fn goal_reasons(view: &Observation, content: &Content, goal: &GoalStatus) -> Vec<Reason> { goal_reasons_view(&AgentView::from_observation(view),content,goal) }
pub(crate) fn reply_evidence(view:&Observation,content:&Content,message:MessageId)->(Vec<Reason>,Vec<Reason>) { reply_evidence_view(&AgentView::from_observation(view),content,message) }
pub fn trace(view: &Observation, content: &Content) -> DecisionTrace { trace_view(&AgentView::from_observation(view),content) }
pub fn review(view: &Observation, content: &Content) -> MindStatus { review_view(&AgentView::from_observation(view),content) }
pub fn review_with_cause(view: &Observation, content: &Content) -> (MindStatus, ReviewCause) { review_with_cause_view(&AgentView::from_observation(view),content) }
pub fn review_with_transitions(view: &Observation, content: &Content) -> (MindStatus, ReviewCause, Vec<GoalTransition>) { review_with_transitions_view(&AgentView::from_observation(view),content) }
pub fn decide(view: &Observation, content: &Content) -> Turn { decide_view(&AgentView::from_observation(view),content) }
pub fn decide_with_evidence(view: &Observation, content: &Content) -> (Turn, Vec<DecisionBeliefUse>) { decide_with_evidence_view(&AgentView::from_observation(view),content) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_observations_find_the_same_beliefs_in_any_order() {
        let content = fixtures::prepared(&fixtures::pack());
        let mut observation = fixtures::view();
        for locations in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
            observation.beliefs = locations.into_iter().map(|location| fixtures::zone_belief(location, i32::try_from(location + 2).unwrap())).collect();
            let view = AgentView::from_observation(&observation);
            for location in 0..3 {
                assert_eq!(belief(&view, &content, FactName::ZoneDanger, location, 0).map(|held| held.value), Some(i32::try_from(location + 2).unwrap()));
            }
            assert_eq!(belief(&view, &content, FactName::ZoneDanger, 3, 0), None);
        }
    }
}
