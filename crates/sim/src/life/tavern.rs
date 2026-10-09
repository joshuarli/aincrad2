//! A town's tavern as a place with a character of its own: the person who keeps it and
//! pays the town its rent, the regular crowd its evenings gather, the standing those
//! evenings make it, and the beds it lets, whose price goes to its keeper while the keeper
//! is in the town to let them.
//!
//! The house's name, its look, its dish and its drink are the town's in content. What is
//! kept here is what the run makes of the house: one `Tavern` for each town, in the order
//! of the pack's towns.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_base::{Permille, SimTime};
use a2_content::Content;
use a2_content::runtime::FactName;
use a2_protocol::{Failure, KeptTavern, RegularStatus, TavernHere};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::{Belief, FactKey, Player, Source};
use crate::World;
use super::home::{night_of, Night};

/// The days a week's rent covers.
const WEEK:u32=7;

/// One of a house's regular crowd: who, the evenings they have spent in it, and the day
/// of the last.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Regular { pub patron:PlayerId, pub evenings:u8, pub last_day:u32 }

/// What a town's tavern is in this run. `keeper` keeps it from `since` and has paid the
/// town through `paid_through_day`; `takings` are what its rooms brought the keeper this
/// week and the week before, and `short_weeks` the weeks in a row they fell short of the
/// rent. `standing` (per mille) is what its evenings have made of it, and `regulars` the
/// crowd those evenings gathered, ascending by person, at most the pack's bound.
/// `let_tonight` is the night its beds were last let and how many were let that night.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Tavern {
    pub keeper:Option<PlayerId>, pub since:SimTime, pub paid_through_day:u32,
    pub takings:[u32;2], pub short_weeks:u8,
    pub standing:u16,
    pub regulars:Vec<Regular>,
    pub let_tonight:Option<(Night,u8)>,
}
impl Tavern {
    pub(crate) fn backing(&self)->u64 {
        let Tavern {keeper:_,since:_,paid_through_day:_,takings:_,short_weeks:_,standing:_,regulars,let_tonight:_}=self;
        u64::try_from(regulars.capacity()*std::mem::size_of::<Regular>()).expect("size fits")
    }
}

/// Every town's tavern as a run begins: kept by nobody, standing where the pack starts it.
pub(crate) fn taverns(content:&Content)->Vec<Tavern> {
    content.towns.iter().map(|_|Tavern {standing:content.world_physics.tavern_standing_start,..Tavern::default()}).collect()
}

impl World {
    /// The tavern of the town at `location`, by its place among the pack's towns.
    pub(crate) fn tavern_at(&self,location:LocationId)->Option<usize> {self.content.towns.iter().position(|town|town.location==location)}
    /// The tavern someone keeps.
    pub(crate) fn kept_by(&self,id:PlayerId)->Option<usize> {self.taverns.iter().position(|tavern|tavern.keeper==Some(id))}
    /// What the town asks each week of whoever keeps its tavern: so many nights of its bunk.
    pub(crate) fn tavern_rent(&self,index:usize)->u32 {
        u32::from(self.content.locations[self.content.towns[index].location.index()].inn_price)*u32::from(self.content.world_physics.tavern_rent_nights)
    }
    /// The keeper of a tavern, while they are alive and in its town to keep it.
    pub(crate) fn keeper_here(&self,index:usize)->Option<PlayerId> {
        let keeper=self.taverns[index].keeper?;
        let person=&self.players[keeper.index()];
        (person.is_alive()&&person.body.location==self.content.towns[index].location).then_some(keeper)
    }
    fn let_tonight(&self,index:usize)->u8 {
        let night=night_of(self.time);
        self.taverns[index].let_tonight.filter(|(at,_)|*at==night).map_or(0,|(_,count)|count)
    }

    /// `keep-tavern`: the actor takes on the tavern of the town they stand in, which nobody
    /// keeps, and pays the town its first week's rent. A person keeps one house.
    pub(crate) fn keep_tavern(&mut self,id:PlayerId)->Result<(),Failure> {
        let location=self.players[id.index()].body.location;
        let index=self.tavern_at(location).ok_or(Failure::NotAllowedHere)?;
        if self.kept_by(id).is_some() {return Err(Failure::InvalidParams);}
        if self.taverns[index].keeper.is_some() {return Err(Failure::TargetUnavailable);}
        let rent=self.tavern_rent(index);
        self.pay_sink(id,rent,crate::ledger::MoneySink::Rent)?;
        self.ledger.service(crate::ledger::Service::Rent,u64::from(rent));
        let (now,today)=(self.time,self.time.day());
        let tavern=&mut self.taverns[index];
        tavern.keeper=Some(id);tavern.since=now;tavern.paid_through_day=today+WEEK-1;tavern.takings=[0,0];tavern.short_weeks=0;
        self.record(Receipt::TavernKept {keeper:id},location);
        Ok(())
    }
    /// `leave-tavern`: the keeper gives the house up, wherever they are.
    pub(crate) fn leave_tavern(&mut self,id:PlayerId)->Result<(),Failure> {
        let index=self.kept_by(id).ok_or(Failure::InvalidParams)?;
        self.end_keep(index);
        self.record(Receipt::TavernGivenUp {keeper:id},self.content.towns[index].location);
        Ok(())
    }
    /// The house has no keeper any more: what the keeper kept of it goes with them.
    fn end_keep(&mut self,index:usize) {
        let tavern=&mut self.taverns[index];
        tavern.keeper=None;tavern.paid_through_day=0;tavern.takings=[0,0];tavern.short_weeks=0;
    }
    /// As a day begins, each keeper whose paid week has run out closes the week's takings
    /// and pays the next week's rent, or loses the house.
    pub(crate) fn day_taverns(&mut self) {
        let today=self.time.day();
        for index in 0..self.taverns.len() {
            let Some(keeper)=self.taverns[index].keeper else {continue;};
            if today<=self.taverns[index].paid_through_day {continue;}
            let rent=self.tavern_rent(index);
            let tavern=&mut self.taverns[index];
            tavern.short_weeks=if tavern.takings[0]<rent {tavern.short_weeks.saturating_add(1)} else {0};
            tavern.takings=[0,tavern.takings[0]];
            let location=self.content.towns[index].location;
            if self.pay_sink(keeper,rent,crate::ledger::MoneySink::Rent).is_err() {
                self.end_keep(index);
                self.record(Receipt::TavernLost {keeper},location);
                continue;
            }
            self.ledger.service(crate::ledger::Service::Rent,u64::from(rent));
            self.taverns[index].paid_through_day+=WEEK;
        }
    }
    /// A keeper's death ends their keeping, and nobody counts among a crowd once dead.
    pub(crate) fn death_tavern(&mut self,dead:PlayerId) {
        if let Some(index)=self.kept_by(dead) {self.end_keep(index);}
        for tavern in &mut self.taverns {tavern.regulars.retain(|regular|regular.patron!=dead);}
    }

    /// The tavern whose keeper takes the price of an inn bed `sleeper` pays for at
    /// `location` tonight: a house with a bed still to let, whose keeper is in the town to
    /// let it and is not the sleeper. Otherwise the town's lodging takes it, as it always has.
    pub(crate) fn room_keeper(&self,location:LocationId,sleeper:PlayerId)->Option<usize> {
        let index=self.tavern_at(location)?;
        let rooms=self.content.towns[index].rooms;
        let keeper=self.keeper_here(index)?;
        (rooms>0&&keeper!=sleeper&&self.let_tonight(index)<rooms).then_some(index)
    }
    /// The keeper is paid `fee` for a bed of the house let tonight.
    pub(crate) fn let_room(&mut self,index:usize,sleeper:PlayerId,fee:u32) {
        let keeper=self.keeper_here(index).expect("a room is let by a keeper in the town");
        let night=night_of(self.time);
        let count=self.let_tonight(index).checked_add(1).expect("rooms fit");
        self.players[keeper.index()].wallet=self.players[keeper.index()].wallet.checked_add(fee).expect("wallet overflow");
        let tavern=&mut self.taverns[index];
        tavern.takings[0]=tavern.takings[0].saturating_add(fee);tavern.let_tonight=Some((night,count));
        self.note_group_earnings(keeper,fee);
        self.tuning_room_let(keeper,sleeper,fee);
    }

    /// An evening at a town's tavern has ended. Its patrons count among its crowd, the
    /// evening moves how the house stands toward what it was (how many sat in it, whether
    /// its keeper sat in), and everyone who was there sees how it stands now.
    pub(crate) fn tavern_evening(&mut self,location:LocationId,attendees:&[PlayerId]) {
        let Some(index)=self.tavern_at(location) else {return;};
        if attendees.is_empty() {return;}
        let physics=self.content.world_physics;
        let keeper=self.taverns[index].keeper.filter(|keeper|attendees.contains(keeper));
        let today=self.time.day();
        let patrons:Vec<PlayerId>=attendees.iter().copied().filter(|patron|Some(*patron)!=keeper).collect();
        for &patron in &patrons {self.count_regular(index,patron,today);}
        let made=i64::try_from(patrons.len()).expect("a crowd fits")*i64::from(physics.tavern_standing_patron)+if keeper.is_some() {i64::from(physics.tavern_standing_keeper)} else {0};
        let was=i64::from(self.taverns[index].standing);
        let now=was+mul_div(made.min(1000)-was,i64::from(physics.tavern_standing_weight),1000);
        self.taverns[index].standing=u16::try_from(now.clamp(0,1000)).expect("standing fits");
        self.see_tavern(index,attendees);
    }
    /// Those who were in a house see how it stands.
    fn see_tavern(&mut self,index:usize,who:&[PlayerId]) {
        let Some(kind)=self.content.runtime.fact(FactName::TavernStanding) else {return;};
        let key=FactKey {kind,a:u32::from(self.content.towns[index].location.0),b:0};
        let value=i32::from(self.taverns[index].standing);
        for &person in who {self.learn(person,Belief {origin:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
    }
    /// One more evening of `patron`'s at the house, counted once a day. A full crowd makes
    /// room by forgetting whoever has the fewest evenings and came least lately.
    fn count_regular(&mut self,index:usize,patron:PlayerId,today:u32) {
        let bound=usize::from(self.content.world_physics.tavern_regulars);
        let regulars=&mut self.taverns[index].regulars;
        match regulars.binary_search_by_key(&patron,|regular|regular.patron) {
            Ok(at)=>{let regular=&mut regulars[at];if regular.last_day!=today {regular.evenings=regular.evenings.saturating_add(1);regular.last_day=today;}},
            Err(_) if bound==0=>{},
            Err(_)=>{
                if regulars.len()>=bound {
                    let (weakest,_)=regulars.iter().enumerate().min_by_key(|(_,regular)|(regular.evenings,regular.last_day,std::cmp::Reverse(regular.patron))).expect("a full crowd has someone");
                    regulars.remove(weakest);
                }
                let at=regulars.binary_search_by_key(&patron,|regular|regular.patron).expect_err("a newcomer is not yet counted");
                regulars.insert(at,Regular {patron,evenings:1,last_day:today});
            },
        }
    }

    /// The truth of a house's standing, for the fact that tells of it.
    pub(crate) fn tavern_standing(&self,location:LocationId)->Option<i32> {self.tavern_at(location).map(|index|i32::from(self.taverns[index].standing))}

    /// What someone standing in a town sees of its tavern.
    pub(crate) fn observe_tavern_here(&self,player:&Player)->Option<TavernHere> {
        let index=self.tavern_at(player.body.location)?;
        let tavern=&self.taverns[index];
        let rooms=self.content.towns[index].rooms;
        Some(TavernHere {keeper:tavern.keeper,guild:None,rent:self.tavern_rent(index),standing:tavern.standing,rooms,rooms_free:rooms.saturating_sub(self.let_tonight(index)),events:Vec::new(),credit:0,barred:false})
    }
    /// What a keeper knows of the house they keep.
    pub(crate) fn observe_kept_tavern(&self,player:&Player)->Option<KeptTavern> {
        let index=self.kept_by(player.id)?;
        let tavern=&self.taverns[index];
        let mut regulars:Vec<RegularStatus>=tavern.regulars.iter().map(|regular|RegularStatus {patron:regular.patron,evenings:regular.evenings}).collect();
        regulars.sort_by_key(|regular|(std::cmp::Reverse(regular.evenings),regular.patron));
        Some(KeptTavern {town:self.content.towns[index].location,since:tavern.since,rent:self.tavern_rent(index),paid_through_day:tavern.paid_through_day,takings:tavern.takings,short_weeks:tavern.short_weeks,credit:Vec::new(),regulars})
    }

    /// Each town has one tavern; a living person keeps at most one, the dead none; a crowd
    /// is ascending, of the living, within its bound.
    pub(crate) fn validate_taverns(&self)->Result<(),String> {
        if self.taverns.len()!=self.content.towns.len() {return Err(format!("{} taverns for {} towns",self.taverns.len(),self.content.towns.len()));}
        let bound=usize::from(self.content.world_physics.tavern_regulars);
        for (index,tavern) in self.taverns.iter().enumerate() {
            if let Some(keeper)=tavern.keeper {
                if !self.players[keeper.index()].is_alive() {return Err(format!("tavern {index} is kept by the dead {}",keeper.0));}
                if self.taverns.iter().filter(|other|other.keeper==Some(keeper)).count()>1 {return Err(format!("{} keeps two taverns",keeper.0));}
            }
            if tavern.standing>1000 {return Err(format!("tavern {index} stands at {}",tavern.standing));}
            if tavern.regulars.len()>bound||!tavern.regulars.windows(2).all(|pair|pair[0].patron<pair[1].patron) {return Err(format!("tavern {index} has an unordered or overfull crowd"));}
            if let Some(dead)=tavern.regulars.iter().find(|regular|!self.players[regular.patron.index()].is_alive()) {return Err(format!("tavern {index} counts the dead {} among its crowd",dead.patron.0));}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
