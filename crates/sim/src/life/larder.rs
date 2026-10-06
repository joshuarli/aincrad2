//! The larder: what a person has to eat and drink, and the waters it is fished from.

use a2_base::ids::*;
use a2_content::Content;
use a2_protocol::{Failure, LarderStatus};
use serde::{Deserialize, Serialize};
use crate::state::Player;
use crate::World;

/// Made or caught things of one kind and one grade, 1..=5.
pub use a2_protocol::Graded;
/// The most kind-and-grade entries one pantry holds.
pub const MAX_PANTRY:usize=24;

/// Ascending by kind and then grade, one entry for each pair, none of them empty.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Larder { pub pantry:Vec<Graded> }
impl Larder {
    pub(crate) fn backing(&self)->u64 {
        let Larder {pantry}=self;
        crate::memory::vec_backing(pantry)
    }
}
/// What is left in a water of the day's fish.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WaterState { pub stock:u16 }

/// Every water the pack has, holding a day's stock.
pub(crate) fn waters(content:&Content)->Vec<WaterState> {content.waters.iter().map(|water|WaterState {stock:water.stock_per_day}).collect()}
pub(crate) fn waters_backing(waters:&Vec<WaterState>)->u64 {crate::memory::vec_backing(waters)}

impl World {
    /// Puts graded things in someone's pantry, beside what they have of that kind and
    /// grade. Refused whole if the pantry has no room for another entry or the count
    /// would not fit.
    pub fn add_graded(&mut self,id:PlayerId,kind:ItemKindId,grade:u8,qty:u16)->Result<(),Failure> {
        if !(1..=5).contains(&grade)||qty==0||kind.index()>=self.content.items.len() {return Err(Failure::InvalidParams);}
        let pantry=&mut self.players[id.index()].larder.pantry;
        match pantry.binary_search_by_key(&(kind,grade),|held|(held.kind,held.grade)) {
            Ok(at)=>pantry[at].qty=pantry[at].qty.checked_add(qty).ok_or(Failure::InvalidParams)?,
            Err(_) if pantry.len()>=MAX_PANTRY=>return Err(Failure::InvalidParams),
            Err(at)=>pantry.insert(at,Graded {kind,grade,qty}),
        }
        Ok(())
    }
    /// Takes graded things out of someone's pantry, or nothing if they are short.
    pub fn take_graded(&mut self,id:PlayerId,kind:ItemKindId,grade:u8,qty:u16)->Result<(),Failure> {
        if qty==0 {return Err(Failure::InvalidParams);}
        let pantry=&mut self.players[id.index()].larder.pantry;
        let at=pantry.binary_search_by_key(&(kind,grade),|held|(held.kind,held.grade)).map_err(|_|Failure::MissingItems)?;
        pantry[at].qty=pantry[at].qty.checked_sub(qty).ok_or(Failure::MissingItems)?;
        if pantry[at].qty==0 {pantry.remove(at);}
        Ok(())
    }
    pub(crate) fn observe_larder(&self,player:&Player)->LarderStatus {LarderStatus {pantry:player.larder.pantry.clone()}}
    pub(crate) fn day_larder(&mut self) {}
    pub(crate) fn spawn_larder(&mut self,_player:PlayerId) {}
    /// What grows wild in the place, and the waters hidden in it.
    pub(crate) fn explore_larder(&mut self,_player:PlayerId,_location:LocationId,_episode:EpisodeId) {}
    pub(crate) fn validate_larder(&self)->Result<(),String> {
        for player in &self.players {
            let pantry=&player.larder.pantry;
            if pantry.len()>MAX_PANTRY||pantry.windows(2).any(|pair|(pair[0].kind,pair[0].grade)>=(pair[1].kind,pair[1].grade))||pantry.iter().any(|held|held.qty==0||!(1..=5).contains(&held.grade)||held.kind.index()>=self.content.items.len()) {return Err("pantry violated".into());}
        }
        if self.waters.len()!=self.content.waters.len() {return Err("water state violated".into());}
        Ok(())
    }
    /// Checks that `id` can begin fishing now and says how many minutes it takes.
    pub(crate) fn start_fish(&self,_id:PlayerId,_water:WaterId,_hours:u8)->Result<u32,Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn complete_fish(&mut self,_id:PlayerId,_water:WaterId,_minutes:u32)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    /// Eats or drinks one serving of a graded thing in the pantry.
    pub(crate) fn eat_or_drink(&mut self,_id:PlayerId,_kind:ItemKindId,_grade:u8)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world()->World {World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7)}

    #[test]
    fn a_pantry_keeps_one_entry_for_each_kind_and_grade_in_order() {
        let mut world=world();let me=PlayerId(0);
        let (blade,draught)=(ItemKindId(0),ItemKindId(1));
        world.add_graded(me,draught,3,2).unwrap();world.add_graded(me,blade,5,1).unwrap();world.add_graded(me,draught,1,4).unwrap();world.add_graded(me,draught,3,5).unwrap();
        let held=|world:&World|world.players[me.index()].larder.pantry.iter().map(|held|(held.kind,held.grade,held.qty)).collect::<Vec<_>>();
        assert_eq!(held(&world),[(blade,5,1),(draught,1,4),(draught,3,7)]);
        world.validate_larder().unwrap();
        assert_eq!(world.take_graded(me,draught,3,8),Err(Failure::MissingItems));
        assert_eq!(world.take_graded(me,draught,2,1),Err(Failure::MissingItems));
        world.take_graded(me,draught,3,3).unwrap();world.take_graded(me,blade,5,1).unwrap();
        assert_eq!(held(&world),[(draught,1,4),(draught,3,4)],"an entry that is emptied is gone");
        for (kind,grade,qty) in [(draught,0,1),(draught,6,1),(draught,3,0),(ItemKindId(999),3,1)] {assert_eq!(world.add_graded(me,kind,grade,qty),Err(Failure::InvalidParams));}
        assert_eq!(world.add_graded(me,draught,3,u16::MAX),Err(Failure::InvalidParams));
        assert_eq!(world.take_graded(me,draught,3,0),Err(Failure::InvalidParams));
        assert_eq!(held(&world),[(draught,1,4),(draught,3,4)],"a refusal changes nothing");
    }

    #[test]
    fn a_pantry_is_full_at_its_bound() {
        let mut world=world();let me=PlayerId(0);
        let content=std::sync::Arc::make_mut(&mut world.content);
        let fill=u16::try_from(MAX_PANTRY).unwrap();
        while content.items.len()<MAX_PANTRY {let mut item=content.items[1].clone();item.id=ItemKindId(u16::try_from(content.items.len()).unwrap());content.items.push(item);}
        for kind in 0..fill {world.add_graded(me,ItemKindId(kind),1+u8::try_from(kind%5).unwrap(),1).unwrap();}
        assert_eq!(world.players[me.index()].larder.pantry.len(),MAX_PANTRY);
        assert_eq!(world.add_graded(me,ItemKindId(0),5,1),Err(Failure::InvalidParams),"no room for another kind and grade");
        world.add_graded(me,ItemKindId(0),1,9).unwrap();
        world.validate_larder().unwrap();
        world.players[me.index()].larder.pantry[0].qty=0;
        assert_eq!(world.validate_larder(),Err("pantry violated".into()));
    }
}
