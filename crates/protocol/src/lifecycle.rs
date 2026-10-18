use a2_base::ids::{EpisodeId,PlayerId};
use a2_base::SimInstant;
use serde::{Deserialize,Serialize};
use crate::{ActionOutcome,AuthorityGeneration,TurnReport};

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifecycleEvent {
    pub sequence:u32,
    pub normalized_order:u32,
    pub actor:PlayerId,
    pub generation:AuthorityGeneration,
    pub opportunity:u32,
    pub at:SimInstant,
    pub outcome:LifecycleOutcome,
}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum LifecycleOutcome {
    Started {episode:EpisodeId,participants:Vec<PlayerId>,report:TurnReport},
    Completed {episode:EpisodeId,participants:Vec<PlayerId>,report:TurnReport,evidence:ActionOutcome},
    Interrupted {episode:EpisodeId,participants:Vec<PlayerId>,report:TurnReport,reason:LifecycleInterruption},
    Immediate {episode:Option<EpisodeId>,report:TurnReport},
    Refused {reason:LifecycleRefusal},
}

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum LifecycleInterruption {ActivityInterrupted,Death}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum LifecycleRefusal {Input {reason:String},Turn {report:TurnReport},Superseded,CombatFallback {reason:String}}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifecyclePage {
    pub events:Vec<LifecycleEvent>,
    pub oldest_sequence:u32,
    pub next_sequence:u32,
}

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum LifecycleHistoryError {
    HistoryUnavailable {after:u32,oldest_sequence:u32},
    FutureCursor {after:u32,latest_sequence:u32},
    UnknownActor {actor:PlayerId},
    InvalidLimit {limit:u32},
}

pub const MAX_EVENT_PAGE:u32=64;
pub const MAX_RETAINED_LIFECYCLE_EVENTS:u32=4096;
