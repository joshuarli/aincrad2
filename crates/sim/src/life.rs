//! Daily life: making, the larder, a home, leisure and the apothecary. Each has one file here, which
//! holds what a person and the world keep for it, the helpers and verbs that are its
//! own, and how what it keeps is counted and checked. This file is only where the four
//! meet the rest of the world, so that each can grow without touching the others.

use a2_base::ids::{EpisodeId, LocationId, PlayerId};
use a2_protocol::LocalLife;
use crate::state::{calendar_week, Player};
use crate::World;

pub mod making;
pub mod crafting;
pub mod larder;
pub mod water;
pub mod game;
pub mod home;
pub mod leisure;
pub mod whimsy;
pub mod countryside;
pub mod rituals;
pub mod nerve;
pub mod apothecary;
pub mod lots;
pub mod sitting;
pub mod garden;
pub mod tavern;
pub use tavern::{Regular, Tavern};
pub use sitting::Sitting;
pub use apothecary::{Apothecary, Shelf};
pub mod medicine;
pub mod counter;
pub mod songs;
pub mod served;
pub mod houses;
pub mod bad_servings;
pub use counter::{Counter, CounterTally};
pub mod patronage;
pub use medicine::{Casebook, Medicine};
pub use making::{Batch, ChestState, Dealings, Making, ITEM_KINDS};
pub use larder::{Graded, Larder, Tally, WaterState, MAX_PANTRY};
pub use water::{Angling, Record, WaterTally, MAX_RECORDS};
pub use home::{places, places_of, DwellingState, Home, StationAccess};
pub use leisure::{leisure_words, Earning, Had, Leisure, RECENT_PASTIMES};
pub use lots::{Lot, LotHeld, MAX_LOTS_HELD};

impl World {
    /// What each part of daily life does when a day begins. The order is part of the
    /// result: a later part sees what an earlier one did.
    pub(crate) fn life_day(&mut self) {
        self.day_making();
        self.day_larder();
        self.day_water();
        self.day_game();
        self.day_home();
        self.day_taverns();
        self.day_leisure();
        // After the day's weather is drawn: what it does to the crops standing.
        self.day_garden();
        self.day_medicine();
        self.day_whimsy();
        self.day_counters();
        self.day_feasts();
        self.day_patronage();
    }
    /// What daily life gives a person as they enter the world, once everyone is in it.
    pub(crate) fn life_spawn(&mut self,player:PlayerId) {
        self.spawn_making(player);
        self.spawn_larder(player);
        self.spawn_home(player);
        self.spawn_leisure(player);
        self.spawn_apothecary(player);
    }
    /// What becomes of what daily life kept for someone who has died. The home goes
    /// first, so that what follows finds it settled.
    pub(crate) fn life_death(&mut self,dead:PlayerId) {
        // The table is left empty: a cooked serving goes to no heir.
        self.end_sitting(dead);
        // A term ends before anything of the dead is settled: nothing of either is held in it.
        self.apprenticeships_after_death(dead);
        self.close_counter(dead,counter::Closed::Died);
        if self.players[dead.index()].group.is_some() {self.leave_group(dead,a2_protocol::GroupLeaveReason::Death).expect("death ends membership");}
        self.death_home(dead);
        self.death_tavern(dead);
        self.death_making(dead);
        self.death_garden(dead);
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
    pub(crate) fn observe_life_here(&self,player:&Player)->LocalLife {LocalLife {weather:self.weather,waters:self.observe_waters(player),market:self.observe_market(player),housing:self.observe_housing(player),stations:self.observe_stations(player),leisure:self.observe_leisure_here(player),care:self.observe_care_here(player),game:self.observe_game(player),counters:self.observe_counters_here(player),tavern:self.observe_tavern_here(player),songs:self.observe_songs_here(player),soup_kitchens:self.observe_soup_kitchens(player)}}
    pub(crate) fn validate_life(&self)->Result<(),String> {self.validate_life_with_chronicle(&crate::world::ValidationChronicle::resident(&self.chronicle))}
    pub(crate) fn validate_life_with_chronicle(&self,chronicle:&crate::world::ValidationChronicle<'_>)->Result<(),String> {
        self.validate_making_with_len(chronicle.len())?;
        self.validate_crafting()?;
        self.validate_larder_with_len(chronicle.len())?;
        self.validate_sittings()?;
        self.validate_cook_offs()?;
        self.validate_countryside_state()?;
        self.validate_game()?;
        self.validate_water()?;
        self.validate_home()?;
        self.validate_taverns()?;
        self.validate_apothecary()?;
        self.validate_lots_with_len(chronicle.len())?;
        self.validate_garden_state()?;
        self.validate_medicine()?;
        self.validate_counters()?;
        self.validate_songs()?;
        self.validate_served()?;
        self.validate_houses()?;
        self.validate_bad_servings()?;
        self.validate_patronage_with_len(chronicle.len())?;
        self.validate_whimsy()?;
        self.validate_leisure_with_chronicle(chronicle)
    }
}

#[cfg(test)]
mod tests {
    use a2_base::SimTime;
    use a2_base::ids::*;
    use a2_base::{Part, Stock};
    use a2_content::{DwellingDef, DwellingRung};
    use a2_protocol::{Act, Action, Failure, Turn};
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
        world.add_stock(me,Stock::Metal,18, Some(crate::ledger::Source::Birth)).unwrap();world.add_parts(me,Part::Haft,2, Some(crate::ledger::Source::Birth)).unwrap();
        world.add_graded(me,ItemKindId(1),3,4, Some(crate::ledger::Source::Birth)).unwrap();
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
    fn eating_is_refused_where_a_pack_has_no_rules_for_it() {
        let mut world=world();let me=PlayerId(0);
        world.queue.clear();
        let acts=vec![Act::Consume {kind:ItemKindId(1),grade:2}];
        let count=acts.len();
        let before=(world.players.clone(),world.standing.commitments.len(),world.standing.messages.len());
        let report=world.apply(me,Turn {acts,action:Action::Wait {minutes:30}});
        assert_eq!(report.act_failures,(0..count).map(|index|(u8::try_from(index).unwrap(),Failure::NotAllowedHere)).collect::<Vec<_>>());
        assert_eq!((world.standing.commitments.len(),world.standing.messages.len()),(before.1,before.2));
        assert_eq!((&world.players[1],&world.players[me.index()].making,&world.players[me.index()].home),(&before.0[1],&before.0[me.index()].making,&before.0[me.index()].home));
    }
}
