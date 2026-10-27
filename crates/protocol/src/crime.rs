//! Public crimes are postings and visible possessions; private crimes are never projected.
use a2_base::ids::{DwellingId,GroupId,LocationId,PlayerId,PostingId};
use serde::{Deserialize,Serialize};
use crate::{FactRef,Good};

#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum Mark {#[default] Clear,Orange,Red}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum TheftTarget {Person(PlayerId),Home(DwellingId),Group(GroupId)}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum StoreTarget {Home(DwellingId),Group(GroupId)}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum BribePurpose {
    Silence {fact:FactRef},
    FalseWitness {fact:FactRef,value:i32},
    Vote {group:GroupId,candidate:PlayerId},
    BlindEye {group:GroupId},
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
/// One thing within reach that could be taken, and from whom or where.
pub struct TheftChoice {pub target:TheftTarget,pub good:Good}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrimePosting {pub id:PostingId,pub person:PlayerId,pub location:LocationId,pub accusers:Vec<PlayerId>,pub weight:u32}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WantedEntry {pub person:PlayerId,pub mark:Mark,pub bounty:u32}
#[derive(Clone,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrimeBoard {pub accused:Vec<FactRef>,pub attempted_today:bool,pub postings:Vec<CrimePosting>,pub wanted:std::sync::Arc<[WantedEntry]>,pub thefts:Vec<TheftChoice>}
