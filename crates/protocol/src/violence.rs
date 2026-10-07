//! Terms agreed before a duel and the exceptional causes of an attack.
use serde::{Deserialize,Serialize};

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum DuelTerms {FirstBlood,Half,Death}
impl DuelTerms {
    pub const fn value(self)->i32 {match self {Self::FirstBlood=>0,Self::Half=>1,Self::Death=>2}}
}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum AttackSituation {Defense,Vengeance,Witness,Desperation,Order,Break,Bounty,Evil}
impl AttackSituation {
    pub const fn value(self)->i32 {match self {Self::Defense=>0,Self::Vengeance=>1,Self::Witness=>2,Self::Desperation=>3,Self::Order=>4,Self::Break=>5,Self::Bounty=>6,Self::Evil=>7}}
}
