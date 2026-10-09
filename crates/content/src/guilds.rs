//! Authored guild thresholds, costs and effects.
use a2_base::{ids::*,Station};
use serde::{Serialize,Deserialize};
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct GuildLevel {pub members:u8,pub officers:u8,pub standards:u8,pub works:u8,pub prestige:u32,pub fee:u32,pub weekly:u32}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct GuildWorkDef {pub name:String,pub cost:u32,pub upkeep:u32,pub effect:i16,pub station:Option<Station>}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct GuildStandardDef {pub name:String,pub cost:u32,pub cooldown_days:u16,pub condition:Option<ConditionId>,pub effect:i16}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct GuildRules {pub dismissal_cost:u32,
 pub registration_members:u8,pub registration_fame:u32,pub registration_fee:u32,pub probation_days:u16,
 pub levels:Vec<GuildLevel>,pub works:Vec<GuildWorkDef>,pub standards:Vec<GuildStandardDef>,
 pub mess_minute:u16,pub aim_weight:u16,pub member_weight:i16,pub standing_benefit:i16,pub standing_cost:i16,pub grievance_weight:i16,pub leave_standing:i16,
 pub meeting_minutes:u16,pub backing_threshold:i16,pub prestige_shelter_penalty:u32,pub pool_capacity:u8,
}

