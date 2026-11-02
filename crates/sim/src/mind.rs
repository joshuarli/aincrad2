//! Owned decision state; a causal receipt lives only with its active plan.

use a2_base::{FixedVec, SimTime};
use a2_base::ids::{CareerId, EventId, MethodId};
use a2_protocol::{GoalStatus, IntentionStatus, MindStatus, ShockStatus, TraitStatus};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct ActiveIntention {status:IntentionStatus, receipt:Option<EventId>}

#[derive(Clone, Copy)]
pub(crate) struct DecisionReceipt {goal:u8, method:MethodId, started:SimTime, event:EventId}

/// The receipt and plan are one owned value. Clearing the plan cannot leave a
/// decision cause behind for subsequent actions.
///
/// ```compile_fail
/// use a2_sim::mind::Mind;
/// let mut mind=Mind::default();
/// mind.intention.as_mut().unwrap().step=1;
/// ```
#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Intention {active:Option<ActiveIntention>}
a2_base::holds_ids!(Intention { active });
a2_base::holds_ids!(ActiveIntention { status, receipt });

impl Intention {
    pub fn as_ref(&self)->Option<&IntentionStatus> {self.active.as_ref().map(|active|&active.status)}
    pub fn iter(&self)->impl Iterator<Item=&IntentionStatus> {self.as_ref().into_iter()}
    pub fn is_none(&self)->bool {self.active.is_none()}
    pub fn receipt(&self)->Option<EventId> {self.active.as_ref().and_then(|active|active.receipt)}
    pub(crate) fn recorded(&self)->Option<DecisionReceipt> {let active=self.active.as_ref()?;Some(DecisionReceipt {goal:active.status.goal,method:active.status.method,started:active.status.started,event:active.receipt?})}
    pub(crate) fn record_adoption(&mut self,event:EventId) {self.active.as_mut().expect("only an active intention has an adoption receipt").receipt=Some(event);}
    pub(crate) fn into_status(self)->Option<IntentionStatus> {self.active.map(|active|active.status)}
}

impl From<Option<IntentionStatus>> for Intention {
    fn from(status:Option<IntentionStatus>)->Self {Self {active:status.map(|status|ActiveIntention {status,receipt:None})}}
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Mind {
    pub traits:Vec<TraitStatus>,
    pub career:Option<CareerId>,
    pub career_since:SimTime,
    pub candidate_career:Option<CareerId>,
    pub candidate_reviews:u8,
    pub last_review_day:Option<u32>,
    pub recent_shock:Option<ShockStatus>,
    pub unproductive_training:Vec<a2_protocol::UnproductiveTrainingStatus>,
    pub goals:FixedVec<GoalStatus,3>,
    pub intention:Intention,
}

impl Mind {
    pub fn status(&self)->MindStatus {self.clone().into_status()}
    pub fn into_status(self)->MindStatus {
        let Self {traits,career,career_since,candidate_career,candidate_reviews,last_review_day,recent_shock,unproductive_training,goals,intention}=self;
        MindStatus {traits,career,career_since,candidate_career,candidate_reviews,last_review_day,recent_shock,unproductive_training,goals,intention:intention.into_status()}
    }
    /// A review may advance steps without adopting a different plan. Preserve its
    /// receipt only when the plan's identity is unchanged.
    pub(crate) fn reviewed(status:MindStatus,previous:Option<DecisionReceipt>)->Self {
        let receipt=previous.filter(|previous|status.intention.as_ref().is_some_and(|plan|(plan.goal,plan.method,plan.started)==(previous.goal,previous.method,previous.started))).map(|previous|previous.event);
        let mut mind=Self::from(status);
        if let Some(receipt)=receipt {mind.intention.record_adoption(receipt);}
        mind
    }
}

impl From<MindStatus> for Mind {
    fn from(status:MindStatus)->Self {
        let MindStatus {traits,career,career_since,candidate_career,candidate_reviews,last_review_day,recent_shock,unproductive_training,goals,intention}=status;
        Self {traits,career,career_since,candidate_career,candidate_reviews,last_review_day,recent_shock,unproductive_training,goals,intention:intention.into()}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn training_memory_roundtrips_through_native_owned_and_serialized_minds() {
        use a2_base::ids::LocationId;
        let mut status=MindStatus::default();
        status.unproductive_training=vec![a2_protocol::UnproductiveTrainingStatus {location:LocationId(1),day:3}];
        let mind=Mind::from(status.clone());
        assert_eq!(mind.status(),status);
        assert_eq!(postcard::from_bytes::<Mind>(&postcard::to_allocvec(&mind).unwrap()).unwrap(),mind);
        assert_eq!(mind.into_status(),status);
    }

    fn planning()->Mind {
        Mind::from(MindStatus {intention:Some(IntentionStatus {goal:0,method:MethodId(0),step:0,steps:FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:FixedVec::new(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:FixedVec::new()}),..MindStatus::default()})
    }
    #[test]
    fn interrupting_a_plan_removes_its_receipt_and_projection_together() {
        let mut mind=planning();mind.intention.record_adoption(EventId(3));
        assert_eq!(mind.intention.receipt(),Some(EventId(3)));mind.intention=Intention::default();
        assert!(mind.intention.receipt().is_none());assert!(mind.status().intention.is_none());
        mind.intention=Intention::default();
        assert_eq!(postcard::from_bytes::<Mind>(&postcard::to_allocvec(&mind).unwrap()).unwrap(),mind);
    }
    #[test]
    fn reviewing_steps_keeps_the_adoption_but_a_different_plan_does_not() {
        let mut mind=planning();mind.intention.record_adoption(EventId(3));
        let receipt=mind.intention.recorded();
        let mut status=mind.status();status.intention.as_mut().unwrap().step=1;
        let advanced=Mind::reviewed(status,receipt);assert_eq!(advanced.intention.receipt(),Some(EventId(3)));
        let restored=postcard::from_bytes::<Mind>(&postcard::to_allocvec(&advanced).unwrap()).unwrap();
        assert_eq!(restored,advanced);
        let mut status=advanced.status();status.intention.as_mut().unwrap().method=MethodId(1);
        assert!(Mind::reviewed(status,receipt).intention.receipt().is_none());
        let mut status=advanced.status();status.intention=None;
        assert!(Mind::reviewed(status,receipt).intention.receipt().is_none());
    }
}
