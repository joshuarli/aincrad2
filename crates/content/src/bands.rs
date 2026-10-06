//! Authored terms for persistent travelling bands.
use serde::{Deserialize,Serialize};
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct BandRules {
    pub loot:a2_base::GroupLoot, pub names:Vec<String>, pub dues:u8, pub store_places:u16,
    pub invitation_affinity:i16, pub leave_affinity:i16, pub reserve_col:u32,
}
