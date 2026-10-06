//! A home: where a person lives and who it goes to, and what each dwelling holds.

use a2_base::ids::*;
use a2_content::{Content, Station};
use a2_protocol::{Bundle, Failure, HomeStatus};
use serde::{Deserialize, Serialize};
use crate::state::{ItemOwner, Player};
use crate::World;

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Home { pub dwelling:Option<DwellingId>, pub heir:Option<PlayerId> }
impl Home {
    pub(crate) fn backing(&self)->u64 {
        let Home {dwelling:_,heir:_}=self;
        0
    }
}
/// Who lives in a dwelling, ascending; the last day its rent is paid for; and the
/// furnishings standing in it.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct DwellingState { pub tenants:Vec<PlayerId>, pub paid_through_day:u32, pub furnishings:Vec<ItemId> }
/// What using a station costs someone and how it shifts the grade of what they make there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StationAccess { pub fee:u32, pub shift:i8 }

/// Every dwelling the pack has, empty.
pub(crate) fn dwellings(content:&Content)->Vec<DwellingState> {vec![DwellingState::default();content.dwellings.len()]}
pub(crate) fn dwellings_backing(dwellings:&Vec<DwellingState>)->u64 {
    crate::memory::vec_backing(dwellings)+dwellings.iter().map(|DwellingState {tenants,paid_through_day:_,furnishings}|crate::memory::vec_backing(tenants)+crate::memory::vec_backing(furnishings)).sum::<u64>()
}

impl World {
    /// Whether someone can work at a station where they are, and on what terms. Nobody can
    /// yet: nothing in the world is a station.
    pub fn station(&self,_player:PlayerId,_station:Station)->Option<StationAccess> {None}
    pub(crate) fn observe_home(&self,player:&Player)->Option<HomeStatus> {
        let dwelling=player.home.dwelling?;
        let state=&self.dwellings[dwelling.index()];
        Some(HomeStatus {dwelling,housemates:state.tenants.iter().copied().filter(|tenant|*tenant!=player.id).collect(),paid_through_day:state.paid_through_day})
    }
    pub(crate) fn day_home(&mut self) {}
    pub(crate) fn spawn_home(&mut self,_player:PlayerId) {}
    pub(crate) fn death_home(&mut self,_dead:PlayerId) {}
    /// How comfortable someone's home is, 0 for someone without one.
    pub fn home_comfort(&self,_player:PlayerId)->u8 {0}
    pub(crate) fn validate_home(&self)->Result<(),String> {
        if self.dwellings.len()!=self.content.dwellings.len() {return Err("dwelling state violated".into());}
        for player in &self.players {
            if player.home.dwelling.is_some_and(|dwelling|!self.dwellings.get(dwelling.index()).is_some_and(|state|state.tenants.contains(&player.id))) {return Err("home is not a dwelling its tenant lives in".into());}
            if player.home.heir.is_some_and(|heir|heir==player.id||heir.index()>=self.players.len()) {return Err("home heir violated".into());}
        }
        for (index,state) in self.dwellings.iter().enumerate() {
            let id=DwellingId(u16::try_from(index).expect("dwellings fit"));
            if state.tenants.windows(2).any(|pair|pair[0]>=pair[1])||state.tenants.iter().any(|tenant|!self.players.get(tenant.index()).is_some_and(|player|player.home.dwelling==Some(id))) {return Err("dwelling tenants violated".into());}
            if state.furnishings.iter().any(|item|!self.items.get(item.index()).is_some_and(|held|held.owner==ItemOwner::Dwelling(id))) {return Err("dwelling furnishings violated".into());}
        }
        Ok(())
    }
    pub(crate) fn rent(&mut self,_id:PlayerId,_dwelling:DwellingId)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn move_out(&mut self,_id:PlayerId)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn furnish(&mut self,_id:PlayerId,_item:ItemId)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn stow(&mut self,_id:PlayerId,_goods:&Bundle)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn take_stowed(&mut self,_id:PlayerId,_goods:&Bundle)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn name_heir(&mut self,_id:PlayerId,_heir:Option<PlayerId>)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn propose_tenancy(&mut self,_from:PlayerId,_to:PlayerId,_dwelling:DwellingId)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_has_a_home_or_a_station_at_the_start() {
        let world=World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7);
        assert!(world.players.iter().all(|player|player.home==Home::default()&&world.observe_home(player).is_none()));
        for &station in Station::ALL {assert_eq!(world.station(PlayerId(0),station),None);}
        assert_eq!(world.home_comfort(PlayerId(0)),0);
        assert!(world.dwellings.is_empty());
        world.validate_home().unwrap();
    }
}
