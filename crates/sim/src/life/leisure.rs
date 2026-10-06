//! Leisure: what a person does to ease, and the weather it is done in.

use a2_base::ids::*;
use a2_base::Weather;
use a2_content::stats::StressCause;
use a2_protocol::{Failure, LeisureStatus, Window};
use serde::{Deserialize, Serialize};
use crate::state::Player;
use crate::World;

/// What a person's leisure has been. Nothing is kept yet.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Leisure {}
impl Leisure {
    pub(crate) fn backing(&self)->u64 {
        let Leisure {}=self;
        0
    }
}
/// The weather a world begins under, until a day draws its own.
pub(crate) const FIRST_WEATHER:Weather=Weather::Clear;

impl World {
    pub(crate) fn observe_leisure(&self,_player:&Player)->LeisureStatus {LeisureStatus {}}
    pub(crate) fn day_leisure(&mut self) {}
    pub(crate) fn spawn_leisure(&mut self,_player:PlayerId) {}
    pub(crate) fn death_leisure(&mut self,_dead:PlayerId) {}
    /// The vistas a search of the place may find.
    pub(crate) fn explore_leisure(&mut self,_player:PlayerId,_location:LocationId,_episode:EpisodeId) {}
    /// Says that something put stress on someone. Every part of the world says so here
    /// and nowhere else; no cause weighs anything yet.
    pub fn strain(&mut self,_player:PlayerId,_cause:StressCause) {}
    /// Whether today is market day in a town. Nowhere holds one yet.
    pub fn is_market_day(&self,_location:LocationId)->bool {false}
    /// Today's weather, the same everywhere.
    pub fn weather(&self)->Weather {self.weather}
    pub(crate) fn validate_leisure(&self)->Result<(),String> {Ok(())}
    /// Checks that `id` can begin the pastime now and says how many minutes it takes.
    pub(crate) fn start_relax(&self,_id:PlayerId,_pastime:PastimeId,_hours:u8)->Result<u32,Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn complete_relax(&mut self,_id:PlayerId,_pastime:PastimeId,_minutes:u32)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn propose_outing(&mut self,_from:PlayerId,_to:PlayerId,_pastime:PastimeId,_at:LocationId,_window:&Window)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
    pub(crate) fn propose_spar(&mut self,_from:PlayerId,_to:PlayerId,_at:LocationId,_window:&Window)->Result<(),Failure> {Err(Failure::NotAllowedHere)}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_begins_under_a_clear_sky_and_shows_it_to_everyone() {
        let mut world=World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7);
        let before=world.players[0].stress;world.strain(PlayerId(0),StressCause::Unfed);assert_eq!(world.players[0].stress,before);
        assert_eq!((world.weather,world.weather()),(Weather::Clear,Weather::Clear));
        assert!(!world.is_market_day(LocationId(0)));
        assert_eq!(world.observe(PlayerId(0)).here.life.weather,Weather::Clear);
        assert_eq!(world.observe(PlayerId(0)).me.leisure,LeisureStatus {});
    }
}
