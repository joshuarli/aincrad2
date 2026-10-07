//! Authored costs, thresholds and consequences of adult consensual relationships.
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct RelationshipRules {
    pub date_minutes: u16,
    pub wedding_minutes: u16,
    pub intimacy_minutes: u16,
    pub reconcile_minutes: u16,
    pub care_minutes: u16,
    pub care_eases: u16,
    pub care_recovers: u16,
    pub faithfulness: u16,
    pub affair_interest: u16,
    pub accusation_confidence: u16,
    pub grief_strain: u16,
    pub guilt_strain: u16,
    pub date_affinity: i16,
    pub marriage_affinity: i16,
    pub marriage_trust: i16,
    pub intimacy_affinity: i16,
    pub company_affinity: i16,
    pub company_trust: i16,
    pub betrayal_trust: i16,
    pub separation_trust: i16,
    /// Reconciliation restores trust gradually; it never resets earlier losses.
    pub forgive_trust: i16,
    pub recovery_trust: i16,
    pub familiarity: u16,
    pub dates_before_marriage: u8,
    pub evidence_cap: u8,
    pub courtship_cap: u8,
    pub invitation_days: u8,
    pub cooldown_days: u8,
    pub date_cost: u32,
    pub wedding_cost: u32,
}
