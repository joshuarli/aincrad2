//! A person's standing marriage and the relationship history they actually know.
use a2_base::{Permille,SimTime};
use a2_base::ids::{CommitmentId,EventId,MarriageId,PlayerId};
use serde::{Deserialize,Serialize};

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum MarriageEnd {Separation,Death}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarriageStatus {pub id:MarriageId,pub husband:PlayerId,pub wife:PlayerId,pub began:SimTime,pub ended:Option<(SimTime,MarriageEnd)>}
impl MarriageStatus {pub fn other(&self,who:PlayerId)->Option<PlayerId> {if who==self.husband {Some(self.wife)} else if who==self.wife {Some(self.husband)} else {None}}}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CourtshipStatus {pub partner:PlayerId,pub dates:u16,pub last_date:SimTime,pub last_intimacy:Option<SimTime>}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum AffairSource {Participant,Observation {event:EventId},Disclosure {speaker:PlayerId,event:EventId},Rumor {speaker:PlayerId,event:EventId}}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AffairBelief {pub accused:PlayerId,pub lover:PlayerId,pub claim:bool,pub confidence:Permille,pub source:AffairSource,pub learned:SimTime,pub confronted:bool,pub answered:bool,pub forgiven:bool,pub disclosed:bool}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RomanceStatus {pub marriage:Option<MarriageStatus>,pub previous:Vec<MarriageStatus>,pub courtships:Vec<CourtshipStatus>,pub evidence:Vec<AffairBelief>,pub episode:Option<CommitmentId>,pub asked_day:Option<u32>,pub last_care:Option<SimTime>}
