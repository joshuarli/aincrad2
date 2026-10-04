//! What a controller sees at a decision point: the serialized `AgentView`.
//!
//! This is the M0 skeleton; it grows with M2–M8 (location perception, last
//! outcome, inbox, commitments). See `docs/mvp/protocol.md` §2 for the target.

use a2_base::ids::{LocationId, PlayerId};
use serde::{Deserialize, Serialize};

use crate::turn::Failure;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(ts_rs::TS, schemars::JsonSchema))]
pub struct Clock {
    pub day: u32,
    pub minute_of_day: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(ts_rs::TS, schemars::JsonSchema))]
pub struct SelfStatus {
    pub id: PlayerId,
    pub name: String,
    pub level: u8,
    pub hp: u32,
    pub hp_max: u32,
    pub fatigue: u16,
    pub col: u32,
    pub location: LocationId,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(ts_rs::TS, schemars::JsonSchema))]
pub struct Observation {
    pub protocol: u32,
    pub time: Clock,
    #[serde(rename = "self")]
    pub me: SelfStatus,
    pub failures: Vec<Failure>,
}
