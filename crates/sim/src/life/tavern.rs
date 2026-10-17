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
use a2_base::{Lodging, Permille, SimTime};
use a2_content::Content;
use a2_content::runtime::FactName;
use a2_protocol::{Failure, HouseEventHere, KeptTavern, Proposal, RegularStatus, TavernHere, Window};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::{Belief, CPhase, Commitment, Duty, EventKind, FactKey, OStatus, Obligation, Player, Source};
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
    /// Whom the keeper lets run a tab, ascending, at most the pack's bound.
    pub credit:Vec<PlayerId>,
    /// The guild the house belongs to, which its keeper belongs to; none is neutral ground.
    pub guild:Option<GroupId>,
}
impl Tavern {
    pub(crate) fn backing(&self)->u64 {
        let Tavern {keeper:_,since:_,paid_through_day:_,takings:_,short_weeks:_,standing:_,regulars,let_tonight:_,credit,guild:_}=self;
        u64::try_from(regulars.capacity()*std::mem::size_of::<Regular>()+credit.capacity()*std::mem::size_of::<PlayerId>()).expect("size fits")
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
        self.content.locations[self.content.towns[index].location.index()].inn_price.checked_mul(u32::from(self.content.world_physics.tavern_rent_nights)).expect("tavern rent fits")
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
        tavern.keeper=None;tavern.paid_through_day=0;tavern.takings=[0,0];tavern.short_weeks=0;tavern.credit.clear();tavern.guild=None;
    }
    /// As a day begins, each keeper whose paid week has run out closes the week's takings
    /// and pays the next week's rent, or loses the house.
    pub(crate) fn day_taverns(&mut self) {
        let today=self.time.day();
        for index in 0..self.taverns.len() {
            let Some(keeper)=self.taverns[index].keeper else {continue;};
            // A house is a guild's only while its keeper belongs to that guild.
            if let Some(house)=self.taverns[index].guild&&(self.players[keeper.index()].group.is_none_or(|member|member.group!=house)||self.groups[house.index()].dissolved.is_some()) {self.taverns[index].guild=None;}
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
        for tavern in &mut self.taverns {tavern.regulars.retain(|regular|regular.patron!=dead);tavern.credit.retain(|patron|*patron!=dead);}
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

    /// The house event a tavern holds at session `slot` today, if that is its evening
    /// session (the first to begin from the evening on): the feast-day gathering on a feast
    /// day, otherwise the pastime whose night of the week it is. A pack with no such
    /// pastime holds none.
    pub(crate) fn house_event(&self,location:LocationId,slot:u8)->Option<PastimeId> {
        let evening_from=u32::from(self.content.leisure.evening_from);
        let evening=self.content.locations[location.index()].tavern_sessions.iter().position(|(start,_)|u32::from(*start)>=evening_from)?;
        if usize::from(slot)!=evening {return None;}
        let today=self.time.day();
        let weekday=u8::try_from(today%7).expect("a day of the week");
        let nightly=self.content.pastime_tastes.iter().find(|taste|taste.house_night==Some(weekday)).map(|taste|taste.pastime);
        if self.content.feast_on(today).is_some() {self.content.pastime_tastes.iter().find(|taste|taste.gathering).map(|taste|taste.pastime).or(nightly)} else {nightly}
    }
    /// An evening at a town's tavern has ended. Its patrons count among its crowd; where
    /// the keeper sat in on the house's evening session, the night's house event was held
    /// and had by everyone in the room; the evening moves how the house stands toward what
    /// it was (how many sat in it, whether its keeper sat in, whether it held its night);
    /// and everyone who was there sees how it stands now.
    pub(crate) fn tavern_evening(&mut self,location:LocationId,slot:u8,attendees:&[PlayerId]) {
        let Some(index)=self.tavern_at(location) else {return;};
        if attendees.is_empty() {return;}
        let physics=self.content.world_physics;
        let keeper=self.taverns[index].keeper.filter(|keeper|attendees.contains(keeper));
        let today=self.time.day();
        let patrons:Vec<PlayerId>=attendees.iter().copied().filter(|patron|Some(*patron)!=keeper).collect();
        for &patron in &patrons {self.count_regular(index,patron,today);}
        let held=keeper.and_then(|keeper|self.house_event(location,slot).map(|pastime|(keeper,pastime)));
        if let Some((keeper,pastime))=held {self.hold_event(index,keeper,pastime,slot,&patrons);}
        let made=i64::try_from(patrons.len()).expect("a crowd fits")*i64::from(physics.tavern_standing_patron)+if keeper.is_some() {i64::from(physics.tavern_standing_keeper)} else {0}+if held.is_some() {i64::from(physics.tavern_standing_event)} else {0};
        let was=i64::from(self.taverns[index].standing);
        let now=was+mul_div(made.min(1000)-was,i64::from(physics.tavern_standing_weight),1000);
        self.taverns[index].standing=u16::try_from(now.clamp(0,1000)).expect("standing fits");
        self.see_tavern(index,attendees);
    }
    /// The house held its night: each patron pays the pastime's fee to the keeper if their
    /// purse holds it (the room is open to whoever cannot) and has the session's length of
    /// the pastime, in the company of anyone warm to them in the room, at a town's comfort:
    /// it eases them, leaves what it leaves, and counts toward its way of life as any
    /// pastime does.
    fn hold_event(&mut self,index:usize,keeper:PlayerId,pastime:PastimeId,slot:u8,patrons:&[PlayerId]) {
        let content=self.content.clone();
        let def=&content.pastimes[pastime.index()];
        let location=content.towns[index].location;
        let (start,end)=content.locations[location.index()].tavern_sessions[usize::from(slot)];
        let (minutes,fee,comfort)=(u32::from(end-start),u32::from(def.fee),content.leisure.town_comfort);
        for &patron in patrons {
            if fee>0&&self.players[patron.index()].wallet>=fee {
                self.players[patron.index()].wallet-=fee;
                self.players[keeper.index()].wallet=self.players[keeper.index()].wallet.checked_add(fee).expect("wallet overflow");
                self.ledger.service(crate::ledger::Service::Pastime,u64::from(fee));
                self.taverns[index].takings[0]=self.taverns[index].takings[0].saturating_add(fee);
                self.note_group_earnings(keeper,fee);
            }
            let from=content.leisure.company_from;
            let with=self.players[patron.index()].relations.iter().filter(|tie|tie.friend||tie.affinity.get()>=from).map(|tie|tie.to).find(|other|*other==keeper||patrons.contains(other));
            self.had(patron,def,minutes,comfort,with,true);
        }
        self.record(Receipt::HouseEventHeld {keeper,pastime,patrons:patrons.iter().copied().take(16).collect()},location);
    }
    /// Those who were in a house see how it stands.
    fn see_tavern(&mut self,index:usize,who:&[PlayerId]) {
        let Some(kind)=self.content.runtime.fact(FactName::TavernStanding) else {return;};
        let key=FactKey {kind,a:u32::from(self.content.towns[index].location.0),b:0};
        let value=i32::from(self.taverns[index].standing);
        for &person in who {self.learn(person,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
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

    /// `tavern-credit`: whom the keeper lets run a tab at the house, in place of whom they
    /// let before; wherever the keeper is. Nobody is let twice, the keeper is not their own
    /// debtor, and the dead are let nothing.
    pub(crate) fn tavern_credit(&mut self,id:PlayerId,patrons:Vec<PlayerId>)->Result<(),Failure> {
        let index=self.kept_by(id).ok_or(Failure::InvalidParams)?;
        let mut let_run=patrons.clone();let_run.sort_unstable();let_run.dedup();
        let bound=usize::from(self.content.world_physics.tab_patrons);
        if let_run.len()!=patrons.len()||let_run.len()>bound||let_run.contains(&id)||let_run.iter().any(|patron|self.players.get(patron.index()).is_none_or(|person|!person.is_alive())) {return Err(Failure::InvalidParams);}
        self.taverns[index].credit=let_run;
        Ok(())
    }
    /// The tab `patron` runs at a house and has not yet settled.
    pub(crate) fn open_tab(&self,index:usize,patron:PlayerId)->Option<CommitmentId> {
        let (at,keeper)=(self.content.towns[index].location,self.taverns[index].keeper?);
        self.players[patron.index()].standing.commitments.iter().copied().find(|id|{
            let tab=&self.standing.commitments[id.index()];
            tab.phase==CPhase::Open&&tab.created_by==patron&&tab.recipient==keeper&&matches!(tab.proposal,Proposal::Pay {at:place,..} if place==at)
        })
    }
    /// What `patron` may run up on the tab at a house now: so many nights of its town's
    /// bunk, while its keeper is in the town, lets them, and is owed nothing by them yet.
    pub(crate) fn tab_credit(&self,index:usize,patron:PlayerId)->u32 {
        let Some(keeper)=self.keeper_here(index) else {return 0;};
        if keeper==patron||self.taverns[index].credit.binary_search(&patron).is_err()||self.open_tab(index,patron).is_some() {return 0;}
        self.bed_fee(self.content.towns[index].location,Lodging::Bunk).saturating_mul(u32::from(self.content.world_physics.tab_nights))
    }
    /// `run-tab`: the keeper of the house here stands the actor `amount` col now, and the
    /// actor owes it back at the house. The debt is an ordinary promise to pay: a `pay`
    /// agreement, open from the start, due from the next morning until the tab's days run
    /// out; it is settled as any payment is, when debtor and keeper stand in the house's
    /// town together with the col, and a debt not paid by then is a broken promise with
    /// the consequences of one.
    pub(crate) fn run_tab(&mut self,id:PlayerId,amount:u32)->Result<(),Failure> {
        let location=self.players[id.index()].body.location;
        let index=self.tavern_at(location).ok_or(Failure::NotAllowedHere)?;
        let keeper=self.keeper_here(index).ok_or(Failure::TargetUnavailable)?;
        let limit=self.tab_credit(index,id);
        if limit==0 {return Err(Failure::NotAllowedHere);}
        if amount==0||amount>limit {return Err(Failure::InvalidParams);}
        if self.players[keeper.index()].wallet<amount {return Err(Failure::TargetUnavailable);}
        self.validate_commitment_capacity(id)?;self.validate_commitment_capacity(keeper)?;
        self.players[keeper.index()].wallet-=amount;
        self.players[id.index()].wallet=self.players[id.index()].wallet.checked_add(amount).expect("wallet overflow");
        let start=self.time.plus_minutes(a2_base::time::MINUTES_PER_DAY-self.time.minute_of_day());
        let window=Window {start,end:self.time.plus_minutes(u32::from(self.content.world_physics.tab_days)*a2_base::time::MINUTES_PER_DAY)};
        let tab=CommitmentId(u32::try_from(self.standing.commitments.len()).expect("commitments fit"));
        crate::world::room_for_one(&mut self.standing.commitments);
        self.standing.commitments.push(Commitment {receipt:None,id:tab,created:self.time,created_by:id,recipient:keeper,proposal:Proposal::Pay {amount,at:location,window:window.clone()},window:window.clone(),location:Some(location),
            obligations:vec![Obligation {who:id,duty:Duty::Pay(amount),status:OStatus::Pending}],phase:CPhase::Open,via:None});
        self.compact_commitment_refs(id);self.compact_commitment_refs(keeper);
        self.players[id.index()].standing.commitments.push(tab);self.players[keeper.index()].standing.commitments.push(tab);
        self.schedule(window.start,EventKind::CommitmentWindowOpen {id:tab});
        self.schedule(window.end,EventKind::CommitmentDeadline {id:tab});
        self.record(Receipt::CommitmentProposed {proposer:id,recipient:keeper,promise:tab,expected_answer:None},location);
        self.record(Receipt::TabRunUp {keeper,patron:id,tab,amount:i32::try_from(amount).expect("a tab fits a receipt")},location);
        Ok(())
    }

    /// Whether two groups feud: either holds a feud with the other that has not run out.
    pub fn feuding(&self,a:GroupId,b:GroupId)->bool {
        let holds=|from:GroupId,to:GroupId|self.groups.get(from.index()).is_some_and(|group|group.dissolved.is_none()&&group.guild.stances.iter().any(|relation|relation.group==to&&relation.stance==a2_protocol::GuildStance::Feud&&relation.until>self.time));
        a!=b&&(holds(a,b)||holds(b,a))
    }
    /// Whether a guild's house turns `player` away: they belong to a guild that feuds with
    /// the house's. A house of no guild is neutral ground and turns nobody away.
    pub(crate) fn barred_from(&self,index:usize,player:PlayerId)->bool {
        let Some(house)=self.taverns[index].guild else {return false;};
        self.players[player.index()].group.is_some_and(|member|self.feuding(member.group,house))
    }
    /// `tavern-guild`: the keeper gives the house to the guild they belong to, or with
    /// `guild` false makes it neutral ground again.
    pub(crate) fn tavern_guild(&mut self,id:PlayerId,guild:bool)->Result<(),Failure> {
        let index=self.kept_by(id).ok_or(Failure::InvalidParams)?;
        let owner=if guild {
            let group=self.players[id.index()].group.map(|member|member.group).ok_or(Failure::InvalidParams)?;
            if self.groups[group.index()].guild.level==0 {return Err(Failure::InvalidParams);}
            Some(group)
        } else {None};
        if self.taverns[index].guild==owner {return Err(Failure::InvalidParams);}
        self.taverns[index].guild=owner;
        let location=self.content.towns[index].location;
        match owner {
            Some(group)=>{self.record(Receipt::TavernGivenToGuild {keeper:id,guild:group},location);},
            None=>{self.record(Receipt::TavernMadeNeutral {keeper:id},location);},
        }
        Ok(())
    }
    /// Two who belong to feuding guilds sat and talked at a house of no guild: they met on
    /// neutral ground.
    pub(crate) fn met_on_neutral_ground(&mut self,location:LocationId,a:PlayerId,b:PlayerId) {
        let Some(index)=self.tavern_at(location) else {return;};
        if self.taverns[index].guild.is_some() {return;}
        let (Some(first),Some(second))=(self.players[a.index()].group,self.players[b.index()].group) else {return;};
        if self.feuding(first.group,second.group) {self.record(Receipt::MetOnNeutralGround {first:a,second:b},location);}
    }

    /// A house of no guild is plain to anyone standing in its town: what they believed of
    /// whose it was is forgotten.
    pub(crate) fn forget_neutral_tavern(&mut self,player:PlayerId,location:LocationId) {
        let (Some(kind),Some(index))=(self.content.runtime.fact(FactName::TavernGuild),self.tavern_at(location)) else {return;};
        if self.taverns[index].guild.is_some() {return;}
        let key=FactKey {kind,a:u32::from(location.0),b:0};
        let beliefs=&mut self.players[player.index()].beliefs;
        if let Ok(held)=beliefs.binary_search_by_key(&key,|belief|belief.key) {beliefs.remove(held);}
    }

    /// Today's house events of a kept house, by session: what will be held if the keeper
    /// sits in.
    fn house_events(&self,index:usize)->Vec<HouseEventHere> {
        if self.taverns[index].keeper.is_none() {return Vec::new();}
        let location=self.content.towns[index].location;
        let sessions=u8::try_from(self.content.locations[location.index()].tavern_sessions.len()).expect("a tavern has few sessions");
        (0..sessions).filter_map(|slot|self.house_event(location,slot).map(|pastime|HouseEventHere {slot,pastime})).collect()
    }

    /// The truth of a house's standing, for the fact that tells of it.
    pub(crate) fn tavern_standing(&self,location:LocationId)->Option<i32> {self.tavern_at(location).map(|index|i32::from(self.taverns[index].standing))}

    /// What someone standing in a town sees of its tavern.
    pub(crate) fn observe_tavern_here(&self,player:&Player)->Option<TavernHere> {
        let index=self.tavern_at(player.body.location)?;
        let tavern=&self.taverns[index];
        let rooms=self.content.towns[index].rooms;
        Some(TavernHere {keeper:tavern.keeper,guild:tavern.guild,rent:self.tavern_rent(index),standing:tavern.standing,rooms,rooms_free:rooms.saturating_sub(self.let_tonight(index)),events:self.house_events(index),credit:self.tab_credit(index,player.id),barred:self.barred_from(index,player.id)})
    }
    /// What a keeper knows of the house they keep.
    pub(crate) fn observe_kept_tavern(&self,player:&Player)->Option<KeptTavern> {
        let index=self.kept_by(player.id)?;
        let tavern=&self.taverns[index];
        let mut regulars:Vec<RegularStatus>=tavern.regulars.iter().map(|regular|RegularStatus {patron:regular.patron,evenings:regular.evenings}).collect();
        regulars.sort_by_key(|regular|(std::cmp::Reverse(regular.evenings),regular.patron));
        Some(KeptTavern {town:self.content.towns[index].location,since:tavern.since,rent:self.tavern_rent(index),paid_through_day:tavern.paid_through_day,takings:tavern.takings,short_weeks:tavern.short_weeks,credit:tavern.credit.clone(),guild:tavern.guild,regulars})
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
            if tavern.guild.is_some()&&tavern.keeper.is_none() {return Err(format!("tavern {index} belongs to a guild without a keeper"));}
            if tavern.credit.len()>usize::from(self.content.world_physics.tab_patrons)||!tavern.credit.windows(2).all(|pair|pair[0]<pair[1])||tavern.keeper.is_none()&&!tavern.credit.is_empty() {return Err(format!("tavern {index} lets an unordered, overfull or keeperless tab"));}
            if tavern.regulars.len()>bound||!tavern.regulars.windows(2).all(|pair|pair[0].patron<pair[1].patron) {return Err(format!("tavern {index} has an unordered or overfull crowd"));}
            if let Some(dead)=tavern.regulars.iter().find(|regular|!self.players[regular.patron.index()].is_alive()) {return Err(format!("tavern {index} counts the dead {} among its crowd",dead.patron.0));}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
