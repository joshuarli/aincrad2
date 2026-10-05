//! Inputs accepted by the subjective controller tools.

use a2_base::ids::{FactKindId, PlayerId};
use a2_base::Permille;
use serde::{Deserialize, Serialize};

use crate::Turn;

macro_rules! input {
    ($($item:item)*) => {$(
        #[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
        #[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
        #[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
        #[serde(deny_unknown_fields)]
        $item
    )*};
}

input! {
    pub struct EmptyQuery {}
    pub struct BeliefsQuery {
        pub kind: Option<FactKindId>,
        pub about: Option<u32>,
        pub min_confidence: Option<Permille>,
    }
    pub struct RelationshipsQuery { pub player: Option<PlayerId> }
    pub struct JournalQuery { pub days: Option<u32> }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct ActRequest { pub turn: Turn }
