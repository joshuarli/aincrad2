//! Daily life: making, the larder, a home and leisure. Each has one file here, which
//! holds what a person and the world keep for it, the helpers and verbs that are its
//! own, and how what it keeps is counted and checked. This file is only where the four
//! meet the rest of the world, so that each can grow without touching the others.

use a2_base::ids::{EpisodeId, LocationId, PlayerId};
use a2_protocol::LocalLife;
use crate::state::{calendar_week, Player};
use crate::World;

pub mod making;
pub mod larder;
pub mod water;
pub mod home;
pub mod leisure;
pub use making::{Batch, ChestState, Making};
pub use larder::{Graded, Larder, Tally, WaterState, MAX_PANTRY};
pub use water::{Angling, Record, WaterTally, MAX_RECORDS};
pub use home::{DwellingState, Home, StationAccess};
pub use leisure::Leisure;

impl World {
    /// What each part of daily life does when a day begins. The order is part of the
    /// result: a later part sees what an earlier one did.
    pub(crate) fn life_day(&mut self) {
        self.day_making();
        self.day_larder();
        self.day_water();
        self.day_home();
        self.day_leisure();
    }
    /// What daily life gives a person as they enter the world, once everyone is in it.
    pub(crate) fn life_spawn(&mut self,player:PlayerId) {
        self.spawn_making(player);
        self.spawn_larder(player);
        self.spawn_home(player);
        self.spawn_leisure(player);
    }
    /// What becomes of what daily life kept for someone who has died. The home goes
    /// first, so that what follows finds it settled.
    pub(crate) fn life_death(&mut self,dead:PlayerId) {
        self.death_home(dead);
        self.death_leisure(dead);
        self.death_making(dead);
    }
    /// What exploring a place turns up for daily life, for one living member of the
    /// group that explored it.
    pub(crate) fn life_explore(&mut self,player:PlayerId,location:LocationId,episode:EpisodeId) {
        self.explore_making(player,location,episode);
        self.explore_larder(player,location,episode);
        self.explore_leisure(player,location,episode);
    }
    /// Whether today is the first day of a calendar week.
    pub fn week_begins(&self)->bool {self.time.day()==calendar_week(self.time)*7}
    /// What daily life shows of a place to someone standing in it.
    pub(crate) fn observe_life_here(&self,player:&Player)->LocalLife {LocalLife {weather:self.weather,waters:self.observe_waters(player)}}
    pub(crate) fn validate_life(&self)->Result<(),String> {
        self.validate_making()?;
        self.validate_larder()?;
        self.validate_water()?;
        self.validate_home()?;
        self.validate_leisure()
    }
}

#[cfg(test)]
mod tests {
    use a2_base::SimTime;
    use a2_base::ids::*;
    use a2_base::{Part, Stock};
    use a2_content::{DwellingDef, DwellingRung};
    use a2_protocol::{Act, Action, Bundle, Failure, Proposal, Turn, Window};
    use crate::World;

    fn world()->World {World::new(&crate::tests::fixture(),&a2_battle::BattlePack::default(),7)}

    #[test]
    fn a_week_begins_every_seventh_day() {
        let mut world=world();
        let begins:Vec<_>=(0..15u32).filter(|day|{world.time=SimTime(day*1440+5);world.week_begins()}).collect();
        assert_eq!(begins,[0,7,14]);
    }

    #[test]
    fn a_snapshot_keeps_stocks_a_pantry_and_a_home() {
        let mut content=crate::tests::fixture();
        content.dwellings.push(DwellingDef {id:DwellingId(0),name:"Loft".into(),location:LocationId(0),rung:DwellingRung::LetRoom,rent_weekly:Some(300),price:None,beds:2,comfort:2,features:Vec::new(),furnish_slots:2,describe:String::new(),drawback:String::new()});
        let battle=a2_battle::BattlePack::default();
        let mut world=World::new(&content,&battle,7);
        let (me,other)=(PlayerId(0),PlayerId(1));
        world.add_stock(me,Stock::Metal,18).unwrap();world.add_parts(me,Part::Haft,2).unwrap();
        world.add_graded(me,ItemKindId(1),3,4).unwrap();
        world.players[me.index()].home.dwelling=Some(DwellingId(0));world.players[me.index()].home.heir=Some(other);
        world.dwellings[0].tenants.push(me);world.dwellings[0].paid_through_day=6;
        world.validate_invariants().unwrap();
        let restored=World::restore(&content,&battle,&world.snapshot()).unwrap();
        assert_eq!(restored.hash(),world.hash());
        let (kept,held)=(&restored.players[me.index()],&world.players[me.index()]);
        assert_eq!((&kept.making,&kept.larder,&kept.home),(&held.making,&held.larder,&held.home));
        assert_eq!((kept.making.stocks[Stock::Metal.index()],kept.making.parts[Part::Haft.index()],kept.larder.pantry.len(),kept.home.dwelling),(18,2,1,Some(DwellingId(0))));
        assert_eq!(restored.dwellings,world.dwellings);
        // A controller is told the same of them.
        let seen=restored.observe(me).me;
        assert_eq!((seen.making.stocks[Stock::Metal.index()],seen.larder.pantry[0].qty,seen.heir),(18,4,Some(other)));
        let home=seen.home.expect("someone with a home is told of it");
        assert_eq!((home.dwelling,home.housemates,home.paid_through_day),(DwellingId(0),Vec::new(),6));
        // A home someone does not live in is refused.
        world.dwellings[0].tenants.clear();
        assert!(world.validate_invariants().unwrap_err().contains("home"));
    }

    #[test]
    fn every_verb_of_daily_life_is_refused_until_it_is_given_meaning() {
        let mut world=world();let me=PlayerId(0);
        world.queue.clear();
        let window=Window {start:SimTime(world.time.0+60),end:SimTime(world.time.0+120)};
        let nothing=||Bundle {goods:Vec::new()};
        for action in [Action::Make {recipe:RecipeId(0),item:None,commission:None},Action::Relax {pastime:PastimeId(0),hours:1}] {
            let report=world.apply(me,Turn {acts:Vec::new(),action:action.clone()});
            assert_eq!(report.action_failure,Some(Failure::NotAllowedHere),"{action:?}");
            assert!(world.players[me.index()].activity.is_none());
        }
        let acts=vec![Act::Consume {kind:ItemKindId(1),grade:2},Act::Rent {dwelling:DwellingId(0)},Act::MoveOut,Act::Furnish {item:ItemId(0)},Act::Stow {goods:nothing()},Act::Take {goods:nothing()},Act::NameHeir {heir:Some(PlayerId(1))},Act::Collect {batch:0},
            Act::Propose {to:PlayerId(1),proposal:Proposal::Lesson {recipe:RecipeId(0),fee:10,at:LocationId(0),window:window.clone()},via:None},
            Act::Propose {to:PlayerId(1),proposal:Proposal::Outing {pastime:PastimeId(0),at:LocationId(0),window:window.clone()},via:None},
            Act::Propose {to:PlayerId(1),proposal:Proposal::Spar {at:LocationId(0),window},via:None},
            Act::Propose {to:PlayerId(1),proposal:Proposal::Tenancy {dwelling:DwellingId(0)},via:None}];
        let count=acts.len();
        let before=(world.players.clone(),world.commitments.len(),world.messages.len());
        let report=world.apply(me,Turn {acts,action:Action::Wait {minutes:30}});
        assert_eq!(report.act_failures,(0..count).map(|index|(u8::try_from(index).unwrap(),Failure::NotAllowedHere)).collect::<Vec<_>>());
        assert_eq!((world.commitments.len(),world.messages.len()),(before.1,before.2));
        assert_eq!((&world.players[1],&world.players[me.index()].making,&world.players[me.index()].home),(&before.0[1],&before.0[me.index()].making,&before.0[me.index()].home));
    }
}
