//! A guild is passive state; these are the terms its members can see and change.
use a2_base::{ids::*, SimTime};
use serde::{Serialize,Deserialize};
macro_rules! choices {($name:ident {$($variant:ident),*})=>{
    #[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
    #[serde(rename_all="kebab-case")]
    pub enum $name {$($variant),*}
};}
choices!(GuildPower {Treasurer,Quartermaster,Recruiter,Marshal,Loremaster,Steward});
choices!(GuildRank {Leader,Officer,Captain,Member,Recruit});
choices!(GuildRule {Founder,Council,Assembly,Blade});
choices!(GuildWork {Mess,Dormitory,Bathhouse,Infirmary,Forge,Workshop,Kitchen,StillRoom,Library,Yard,Vault,WarRoom,Memorial,TrophyHall,Cellar});
choices!(GuildStandard {ShieldWall,SwitchDrill,NoOneLeftBehind,ScoutsEyes,OneVoice,Quartermaster,IronDiscipline,Fellowship,Hunters,LongRoad,OpenHand,BloodOath});
choices!(GuildStance {Neutral,Pact,Feud,Merger});
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum GuildAim {Boss(BossId),Chart(LocationId),Purse(u32),Recruits(u8)}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildOfficer {pub person:PlayerId,pub power:GuildPower}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildBuiltWork {pub kind:GuildWork,pub hall:DwellingId,pub built:SimTime,pub lit:bool}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildSquad {pub captain:PlayerId,pub members:Vec<PlayerId>}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildStanding {pub legitimacy:i16,pub dependency:i16,pub coercion:i16,pub outside_option:Option<LocationId>,pub total:i16,pub benefits:i16,pub costs:i16,pub leader:i16,pub grievances:i16,pub name:i16}
impl Default for GuildStanding {fn default()->Self {Self {legitimacy:0,dependency:0,coercion:0,outside_option:None,total:0,benefits:0,costs:0,leader:0,grievances:0,name:0}}}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildRelation {pub group:GroupId,pub stance:GuildStance,pub until:SimTime,pub promise:Option<CommitmentId>}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildMeeting {pub proposed_rule:Option<GuildRule>,pub challenger:PlayerId,pub opened:SimTime,pub until:SimTime,pub votes:Vec<(PlayerId,bool)>}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildStatus {
    pub level:u8,pub capacity:u8,pub prestige:u32,pub registration_shortfall:u32,
    pub registration_members:u8,pub registration_fee:u32,pub rule:GuildRule,
    pub officers:Vec<GuildOfficer>,pub halls:Vec<DwellingId>,pub works:Vec<GuildBuiltWork>,
    pub combat_commands:Vec<GuildCombatCommand>,pub standards:Vec<GuildStandard>,pub standards_changed:Option<SimTime>,pub squads:Vec<GuildSquad>,pub aim:Option<GuildAim>,
    pub probation_days:u16,pub open_admission:bool,pub shelter:bool,pub red:bool,
    pub rank:GuildRank,pub attack_order:Option<(PlayerId,PlayerId)>,pub knowledge_day:u32,pub standing:GuildStanding,pub backing:Option<PlayerId>,
    pub grievances:Vec<(SimTime,u8)>,pub meeting:Option<GuildMeeting>,pub stances:Vec<GuildRelation>,
    pub pool_count:u8,pub missed_fees:u8,pub next_level_fee:Option<u32>,pub next_level_mark:Option<u32>,
}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildRegistryEntry {pub leader:Option<PlayerId>,pub group:GroupId,pub name:String,pub level:u8,pub prestige:u32,pub red:bool}

#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum GuildCombatOrder {FocusTarget,HoldRear,RetreatAt(a2_base::Permille)}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildCombatCommand {pub issuer:PlayerId,pub order:GuildCombatOrder,pub expires:SimTime,pub squad:Option<PlayerId>}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn bounty_and_rank_badges_use_the_shared_controller_wire_contract() {
        let act=crate::Act::GuildBounty {target:PlayerId(7),amount:25};
        let encoded=serde_json::to_string(&act).unwrap();
        assert_eq!(encoded,r#"{"guild-bounty":{"target":7,"amount":25}}"#);
        assert_eq!(serde_json::from_str::<crate::Act>(&encoded).unwrap(),act);
        assert_eq!(serde_json::to_string(&GuildRank::Captain).unwrap(),r#""captain""#);
        assert!(serde_json::from_str::<crate::Act>(r#"{"guild-bounty":{"target":7,"amount":25,"treasurer":true}}"#).is_err());
    }
}
