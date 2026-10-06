//! A journal contains firsts, each once, with the day it broadened a life.
use a2_base::{SimTime, ids::*};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum First { Moment(MomentId), Dish(ItemKindId), Fish(ItemKindId), Plant(ItemKindId), Place(LocationId), Song(a2_base::ids::MomentId), Keepsake(MomentId) }
impl First {
    pub fn domain(self)->a2_content::JournalDomain { use a2_content::JournalDomain as D; match self {Self::Moment(_)=>D::Moment,Self::Dish(_)=>D::Dish,Self::Fish(_)=>D::Fish,Self::Plant(_)=>D::Plant,Self::Place(_)=>D::Place,Self::Song(_)=>D::Song,Self::Keepsake(_)=>D::Keepsake} }
    pub fn id(self)->u16 {match self {Self::Moment(id)|Self::Keepsake(id)|Self::Song(id)=>id.0,Self::Dish(id)|Self::Fish(id)|Self::Plant(id)=>id.0,Self::Place(id)=>id.0}}
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct JournalFirst { pub first:First, pub day:u32 }
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Whimsy { pub journal:Vec<JournalFirst>, pub ways:Vec<(TraitId,u8)>, pub last_moment:Option<SimTime> }
impl Whimsy {
    pub fn has(&self,first:First)->bool {self.journal.binary_search_by_key(&first,|row|row.first).is_ok()}
    pub fn note(&mut self,first:First,day:u32)->bool {match self.journal.binary_search_by_key(&first,|row|row.first) {Ok(_)=>false,Err(at)=>{self.journal.insert(at,JournalFirst {first,day});true}}}
    pub fn breadth(&self,way:a2_content::Way)->(usize,Option<u32>) {
        use a2_content::{JournalDomain as D,Way};
        let relevant=|domain|match way {Way::Cultured=>true,Way::Naturalist=>matches!(domain,D::Plant|D::Fish),Way::Gourmand=>domain==D::Dish,Way::Rambler=>matches!(domain,D::Place|D::Moment),Way::Collector=>domain==D::Keepsake};
        let rows=||self.journal.iter().filter(|row|relevant(row.first.domain()));
        (rows().count(),rows().map(|row|row.day).max())
    }
}
