//! A group's outing beyond a safe place, as one record: who went and under whom, where
//! they got to, how it ended and what it came to, and while it is worth telling the
//! places it passed and an ordered log of what happened on it.
//!
//! Everything else that happens out there points here: a chronicle event, a kept fight,
//! an action and a person each name the expedition they belong to.

use crate::receipt::Receipt;
use a2_base::ids::*;
use a2_base::SimTime;
use a2_content::runtime::ChronicleName;
use serde::{Deserialize, Serialize};
use crate::bridge::FightResult;
use crate::World;

/// What an expedition set out as: one person, a party, or a raid against a boss.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Band { Alone, Party(PartyId), Raid {raid:RaidId,boss:BossId} }

/// What sent an expedition home before it was done.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Why {
    /// A fight was won and left someone too hurt to go on.
    Hurt,
    /// Someone's pack would hold nothing more.
    PackFull,
    /// A belt was reached for and had nothing on it.
    RemediesGone,
    /// Someone of the group died, and the rest came back.
    LostSomeone,
    /// A trap was sprung on them.
    Trapped,
    Nerve,
}

/// How an expedition ended. While it is out, this is how it would end if everyone
/// turned for home now.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Ending { Home, TurnedBack(Why), Fled, WipedOut, BossFell(BossId) }

/// What an expedition came to, kept for every one of them for the whole run.
///
/// Fights are counted by how they ended, `kept` being those of them the run kept a
/// record of when they were fought. `harm` is the hit points its people lost in fights
/// and to traps, and `xp` and `col` what its fights and chests paid them all together.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    pub won:u16,pub fled:u16,pub lost:u16,pub stalled:u16,pub kept:u16,
    pub harm:u32,pub remedies:u16,pub xp:u32,pub col:u32,
    pub chests:u8,pub finds:u8,pub sprung:u8,pub spotted:u8,pub disarmed:u8,pub chance:u8,pub wounds:u8,pub left:u8,pub reached:u8,
}
impl Tally {
    pub fn fights(&self)->u32 {u32::from(self.won)+u32::from(self.fled)+u32::from(self.lost)+u32::from(self.stalled)}
}

/// What kind of thing a line of the log is. The chronicle event it points at holds the
/// rest: who, where, and the number that says which.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mark {
    /// Some of the group came to stand in a place.
    Came,
    /// The same, in a place one of them had never stood in.
    Reached,
    /// The first anyone stood on a floor.
    Floor,
    Chest,ChestEmpty,
    /// A hidden way, a water, a view or a book come upon.
    Found,
    RoomFound,TrapSprung,TrapSpotted,TrapDisarmed,Chance,
    /// A rest taken in a hidden room.
    Rested,
    Wound,Dressed,Remedy,NearDeath,Death,Flight,Retreat,Saved,Abandoned,
    LeftBehind,PackFull,Foraged,Loot,
    /// Someone left the group while it was out.
    Parted,
    BossAttempt,BossSurprise,BossFell,BossRetreat,
}

/// One line of an expedition's log. A fight carries what it came to, because most
/// fights are not kept; anything else is a chronicle event and says only which.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Logged {
    Fight {fight:FightId,place:LocationId,monster:MonsterId,count:u16,boss:Option<BossId>,result:FightResult,harm:u32,remedies:u16,xp:u32,col:u32},
    Event {mark:Mark,event:EventId},
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LogEntry {pub time:SimTime,pub what:Logged}

/// The part of an expedition kept while it is out and afterwards only if it is worth
/// telling: each place it came to and when, and what happened, in order. `unlogged`
/// counts what happened after the log was full.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NerveStage {pub time:SimTime,pub player:PlayerId,pub stress:u16}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct MemberNerve {pub player:PlayerId,pub entered:u16,pub after:u16,pub strain:u32,pub eased:u32}
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Detail {pub nerve:Vec<NerveStage>,pub path:Vec<(SimTime,LocationId)>,pub log:Vec<LogEntry>,pub unlogged:u32}

/// One group's outing, from leaving a safe place together until each of them is home or dead.
/// The run holds every one that is out; of those that are over it holds the ones that
/// weighed something, as far as there is room, and only counts the rest.
///
/// `members` is ascending and `lost` is in the order they died; whoever is in the first
/// and not the second came back, once `ended` says it is over. `deepest` is the place
/// furthest in that it reached and `depth` how many labyrinth levels down that is, 0 for
/// one that never went into a labyrinth.
///
/// `purpose` is the method of the leader's intention at the moment the group set out: what
/// put them on the road, in the leader's own plan. It is none when the leader had no plan
/// then (an external controller, or a walk nobody planned). Nothing in the world reads it;
/// it is kept so that an outing can be told for what it was meant to be.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Expedition {
    pub id:ExpeditionId,pub started:SimTime,pub ended:Option<SimTime>,
    pub origin:LocationId,pub deepest:LocationId,pub depth:u8,
    pub leader:PlayerId,pub purpose:Option<MethodId>,pub company:Band,pub members:Vec<PlayerId>,pub lost:Vec<PlayerId>,
    pub ending:Ending,pub tally:Tally,pub nerve:Vec<MemberNerve>,
    /// What it weighs against the others for keeping its log, set when it ends.
    pub significance:u32,
    pub detail:Option<Box<Detail>>,
}
impl Expedition {
    pub fn open(&self)->bool {self.ended.is_none()}
    /// Who came back from it: nobody is back from one that is still out.
    pub fn returned(&self)->impl Iterator<Item=PlayerId>+'_ {self.members.iter().copied().filter(|member|self.ended.is_some()&&!self.lost.contains(member))}
    pub fn raid(&self)->Option<(RaidId,BossId)> {match self.company {Band::Raid {raid,boss}=>Some((raid,boss)),_=>None}}
    /// The fights in its log, in order.
    pub fn fights(&self)->impl Iterator<Item=FightId>+'_ {self.detail.iter().flat_map(|detail|&detail.log).filter_map(|entry|match entry.what {Logged::Fight {fight,..}=>Some(fight),Logged::Event {..}=>None})}
    pub(crate) fn backing(&self)->u64 {
        let Expedition {id:_,started:_,ended:_,origin:_,deepest:_,depth:_,leader:_,purpose:_,company:_,members,lost,ending:_,tally:_,nerve,significance:_,detail}=self;
        let held=|count:usize,width:usize|u64::try_from(count.checked_mul(width).expect("backing fits")).expect("backing fits");
        held(nerve.capacity(),size_of::<MemberNerve>())+held(members.capacity(),size_of::<PlayerId>())+held(lost.capacity(),size_of::<PlayerId>())
            +detail.as_ref().map_or(0,|detail|{let Detail {nerve,path,log,unlogged:_}=&**detail;held(nerve.capacity(),size_of::<NerveStage>())+held(1,size_of::<Detail>())+held(path.capacity(),size_of::<(SimTime,LocationId)>())+held(log.capacity(),size_of::<LogEntry>())})
    }
}

/// Every expedition that has ended, counted: how many, and of them how many of each
/// size, depth and ending, with their fights, their dead, the minutes they were out
/// and the col they took. An outing that weighed nothing is here and nowhere else once
/// it is over.
///
/// `sizes` are one person, two, three or four, and five or more; `depths` are the
/// labyrinth levels got down to, 0 for none and the last for seven or more; `endings`
/// are home, turned back, driven off, nobody back, and a boss brought down.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct OutingCounts {pub ended:u32,pub sizes:[u32;4],pub depths:[u32;8],pub endings:[u32;5],pub fights:u32,pub lost:u32,pub minutes:u32,pub col:u32}
impl OutingCounts {
    fn count(&mut self,expedition:&Expedition) {
        let add=|counter:&mut u32,by:u32|*counter=counter.saturating_add(by);
        add(&mut self.ended,1);
        add(&mut self.sizes[match expedition.members.len() {1=>0,2=>1,3|4=>2,_=>3}],1);
        add(&mut self.depths[usize::from(expedition.depth).min(7)],1);
        add(&mut self.endings[match expedition.ending {Ending::Home=>0,Ending::TurnedBack(_)=>1,Ending::Fled=>2,Ending::WipedOut=>3,Ending::BossFell(_)=>4}],1);
        add(&mut self.fights,expedition.tally.fights());add(&mut self.lost,u32::try_from(expedition.lost.len()).unwrap_or(u32::MAX));
        add(&mut self.minutes,expedition.ended.map_or(0,|ended|ended.0-expedition.started.0));add(&mut self.col,expedition.tally.col);
    }
}

/// What a fight came to for the people in it, as its expedition logs it.
pub(crate) struct Fought {pub fight:FightId,pub place:LocationId,pub monster:MonsterId,pub count:u16,pub boss:Option<BossId>,pub result:FightResult,pub harm:u32,pub remedies:u16,pub xp:u32,pub col:u32,pub kept:bool}

/// The line a chronicle kind makes in the log of the expedition it happened on, for the
/// kinds that make one.
pub fn mark_of(name:ChronicleName)->Option<Mark> {
    Some(match name {
        ChronicleName::ChestOpened=>Mark::Chest,
        ChronicleName::TrapSpotted=>Mark::TrapSpotted,
        ChronicleName::TrapDisarmed=>Mark::TrapDisarmed,
        ChronicleName::TrapSprung=>Mark::TrapSprung,
        ChronicleName::RoomFound=>Mark::RoomFound,
        ChronicleName::TurnedBack|ChronicleName::PushedOn|ChronicleName::LevelReached|ChronicleName::Broke|ChronicleName::Held=>Mark::Retreat,
        ChronicleName::RoomRested=>Mark::Rested,
        ChronicleName::ChanceStranger|ChronicleName::ChanceCollapse|ChronicleName::ChanceSpring|ChronicleName::ChanceCache|ChronicleName::ChanceMeeting=>Mark::Chance,
        ChronicleName::ChestEmpty=>Mark::ChestEmpty,
        ChronicleName::Discovery|ChronicleName::HiddenWaterFound|ChronicleName::VistaFound|ChronicleName::BookFound=>Mark::Found,
        ChronicleName::TravelArrived=>Mark::Came,
        ChronicleName::FloorReached=>Mark::Floor,
        ChronicleName::LastingInjury=>Mark::Wound,
        ChronicleName::Treated|ChronicleName::TendedSelf|ChronicleName::BleedingStopped|ChronicleName::BleedingStoppedBy|ChronicleName::MedicSaved=>Mark::Dressed,
        ChronicleName::RemedySaved|ChronicleName::RemedyRanOut|ChronicleName::ToolTurnedFight=>Mark::Remedy,
        ChronicleName::NearDeath=>Mark::NearDeath,
        ChronicleName::Death=>Mark::Death,
        ChronicleName::Flight=>Mark::Flight,
        ChronicleName::Retreated=>Mark::Retreat,
        ChronicleName::Saved=>Mark::Saved,
        ChronicleName::Abandoned=>Mark::Abandoned,
        ChronicleName::LeftBehind=>Mark::LeftBehind,
        ChronicleName::PackFull=>Mark::PackFull,
        ChronicleName::ForageFound=>Mark::Foraged,
        ChronicleName::LootAfterDeath|ChronicleName::LootClaim|ChronicleName::LastAttack|ChronicleName::KeyTaken=>Mark::Loot,
        ChronicleName::PartyLeft|ChronicleName::RaidLeft=>Mark::Parted,
        ChronicleName::BossAttempt=>Mark::BossAttempt,
        ChronicleName::BossSurprise=>Mark::BossSurprise,
        ChronicleName::BossCleared=>Mark::BossFell,
        ChronicleName::BossRetreat=>Mark::BossRetreat,
        _=>return None,
    })
}

impl World {
    /// Where a kept expedition stands in the table, which is ascending by id.
    fn kept_at(&self,id:ExpeditionId)->Option<usize> {self.expeditions.binary_search_by_key(&id,|expedition|expedition.id).ok()}
    /// An expedition the run still holds: every one that is out, and of those that are
    /// over the ones that weighed something, as far as there is room for them.
    pub fn expedition(&self,id:ExpeditionId)->Option<&Expedition> {self.kept_at(id).map(|at|&self.expeditions[at])}
    /// The record of an expedition that is out. Nothing is done to one that is over.
    fn out(&mut self,id:ExpeditionId)->&mut Expedition {self.touch_expedition(id);let at=self.kept_at(id).expect("an expedition that is out is kept");&mut self.expeditions[at]}
    /// Notes that a company's copy changed this expedition's row, so its merge reads only the rows it touched.
    pub(crate) fn touch_expedition(&mut self,id:ExpeditionId) {if let Some(company)=self.company_work.as_mut() {company.touched_expeditions.push(id);}}
    /// Each time a raid set out, in order.
    pub fn expeditions_of_raid(&self,raid:RaidId)->impl Iterator<Item=&Expedition>+'_ {self.expeditions.iter().filter(move |expedition|matches!(expedition.company,Band::Raid {raid:of,..} if of==raid))}
    /// The expedition a fight was fought on: the one its record names if it was kept,
    /// and otherwise the one whose log still holds it.
    pub fn expedition_of_fight(&self,fight:FightId)->Option<&Expedition> {
        if let Ok(at)=self.fights.binary_search_by_key(&fight,|kept|kept.id) {return self.fights[at].expedition.and_then(|id|self.expedition(id));}
        self.expeditions.iter().find(|expedition|expedition.fights().any(|logged|logged==fight))
    }
    /// The expedition a chronicle event happened on, if the run still holds it.
    pub(crate) fn outing_of_event(&self,outings:&[(ExpeditionId,usize)],event:EventId)->Option<ExpeditionId> {
        let actors=&self.chronicle[event.index()].actors;
        outings.iter().map(|(id,_)|*id).find(|id|self.expedition(*id).is_some_and(|expedition|actors.iter().any(|actor|expedition.members.contains(actor))))
    }
    pub fn expedition_of_event(&self,event:EventId)->Option<&Expedition> {self.chronicle.get(event.index())?.expedition.and_then(|id|self.expedition(id))}

    /// How many labyrinth levels down a place is: 1 for a first level, one more than the
    /// last level for the room of the floor's boss, 0 for anywhere outside a labyrinth. A
    /// floor that declares no chain of levels has its labyrinth places as its levels, in
    /// the order the pack lists them.
    pub fn depth_of(&self,location:LocationId)->u8 {
        let content=&self.content;
        let depth=|levels:usize|u8::try_from(levels).unwrap_or(u8::MAX);
        if let Some((_,order))=content.level(location) {return depth(order+1);}
        let place=&content.locations[location.index()];
        let floor=content.runtime.floor_of(location);
        let tiers=||content.locations.iter().filter(move |other|other.kind==a2_content::LocationKind::Labyrinth&&content.runtime.floor_of(other.id)==floor&&!content.is_retired(other.id));
        match place.kind {
            a2_content::LocationKind::Labyrinth=>depth(tiers().take_while(|other|other.id!=location).count()+1),
            // The room at the top of the climb, not a boss that stands in the open before it.
            a2_content::LocationKind::Boss if content.bosses.iter().any(|boss|boss.location==location&&!boss.field)=>depth(tiers().count()+1),
            _=>0,
        }
    }
    /// How far in a place is, for saying which of two an expedition got furthest to:
    /// higher floors over lower, deeper levels over shallower, and outside a labyrinth
    /// the place meant for the stronger.
    fn farness(&self,location:LocationId)->(u8,u8,u16) {(self.content.runtime.floor_of(location),self.depth_of(location),self.content.locations[location.index()].level_min)}

    /// The distinct expeditions the living of `members` are on, in the order of `members`.
    pub(crate) fn outings_of(&self,members:&[PlayerId])->Vec<ExpeditionId> {
        let mut outings=Vec::new();
        for member in members {if let Some(id)=self.players[member.index()].expedition&&!outings.contains(&id) {outings.push(id);}}
        outings
    }
    /// The expeditions the living of `members` are on as a fight begins, each with where
    /// in its log the fight's line belongs: before whatever the fight goes on to cause.
    pub(crate) fn outings_entering(&self,members:&[PlayerId])->Vec<(ExpeditionId,usize)> {
        self.outings_of(members).into_iter().map(|id|(id,self.expedition(id).and_then(|expedition|expedition.detail.as_ref()).map_or(0,|detail|detail.log.len()))).collect()
    }

    /// A group led by `leader` sets out from the safe place `origin`.
    pub(crate) fn begin_expedition(&mut self,leader:PlayerId,members:&[PlayerId],origin:LocationId) {
        // Whoever is somehow still counted out on an earlier one is home: they are standing in a safe place.
        for &member in members {self.expedition_home(member);}
        let id=ExpeditionId(self.expedition_count);self.expedition_count=self.expedition_count.checked_add(1).expect("expeditions fit");
        let raid=self.players[leader.index()].raid.filter(|raid|self.raids[raid.index()].active);
        let party=self.players[leader.index()].party.filter(|party|self.parties[party.index()].active&&!self.parties[party.index()].suspended);
        let company=match (raid,party) {(Some(raid),_)=>Band::Raid {raid,boss:self.raids[raid.index()].boss},(None,Some(party)) if members.len()>1=>Band::Party(party),_=>Band::Alone};
        let mut members=members.to_vec();members.sort();members.dedup();
        // The plan that put the leader on the road, if they had one; it is recorded and never consulted.
        let purpose=self.players[leader.index()].mind.intention.as_ref().map(|intention|intention.method);
        for member in &members {self.players[member.index()].expedition=Some(id);}
        // The newest id is the greatest: the table stays ascending.
        let nerve=members.iter().map(|&player|MemberNerve {player,entered:self.players[player.index()].nerve.stress,after:self.players[player.index()].nerve.stress,strain:0,eased:0}).collect();
        self.touch_expedition(id);
        self.expeditions.push(Expedition {nerve,id,started:self.time,ended:None,origin,deepest:origin,depth:0,leader,purpose,company,members,lost:Vec::new(),ending:Ending::Home,tally:Tally::default(),significance:0,detail:Some(Box::default())});
    }

    /// The group's living members have come to stand at `location`: each expedition
    /// among them has it on its path, and has it as its furthest if it is.
    pub(crate) fn expedition_arrived(&mut self,members:&[PlayerId],location:LocationId) {
        let far=self.farness(location);let depth=self.depth_of(location);
        let wild=!self.content.locations[location.index()].safe;
        for id in self.outings_of(members) {
            // Anywhere wild is further than where it set out from; a safe place is never where it got to.
            let (deepest,origin)={let from=self.out(id);(from.deepest,from.origin)};
            let further=wild&&(deepest==origin||far>self.farness(deepest));
            let time=self.time;
            let expedition=self.out(id);
            if further {expedition.deepest=location;}
            expedition.depth=expedition.depth.max(depth);
            if let Some(detail)=&mut expedition.detail {detail.path.push((time,location));}
        }
    }

    fn log(&mut self,id:ExpeditionId,at:Option<usize>,what:Logged) {
        let (limit,time)=(usize::from(self.content.expeditions.log_entries),self.time);
        let Some(detail)=&mut self.out(id).detail else {return;};
        if detail.log.len()>=limit {detail.unlogged=detail.unlogged.saturating_add(1);return;}
        let at=at.unwrap_or(detail.log.len()).min(detail.log.len()).max(detail.log.partition_point(|entry|entry.time<time));
        detail.log.insert(at,LogEntry {time,what});
    }

    /// A chronicle event has been recorded on an expedition. `value` is the event's own.
    pub(crate) fn expedition_event(&mut self,id:ExpeditionId,name:ChronicleName,event:EventId,value:i32) {
        let Some(mark)=mark_of(name) else {return;};
        self.expedition_mark(id,mark,event);
        let expedition=self.out(id);
        match name {
            // Driven off: by a fight that was not won, or by what a won one cost.
            ChronicleName::TurnedBack=>{expedition.ending=Ending::TurnedBack(Why::Nerve);},
            ChronicleName::Retreated=>if expedition.ending==Ending::Home {expedition.ending=Ending::TurnedBack(Why::Hurt);},
            ChronicleName::PackFull=>if matches!(expedition.ending,Ending::Home|Ending::TurnedBack(_)) {expedition.ending=Ending::TurnedBack(Why::PackFull);},
            ChronicleName::RemedyRanOut=>if expedition.ending==Ending::Home {expedition.ending=Ending::TurnedBack(Why::RemediesGone);},
            ChronicleName::TrapSprung=>if expedition.ending==Ending::Home {expedition.ending=Ending::TurnedBack(Why::Trapped);},
            ChronicleName::BossCleared=>if let Ok(boss)=u16::try_from(value) {expedition.ending=Ending::BossFell(BossId(boss));},
            _=>{},
        }
    }

    /// Logs a line of a kind, pointing at its chronicle event, and counts it.
    pub(crate) fn expedition_mark(&mut self,id:ExpeditionId,mark:Mark,event:EventId) {
        let tally=&mut self.out(id).tally;
        let counter=match mark {
            Mark::Chest=>Some(&mut tally.chests),Mark::Found|Mark::RoomFound=>Some(&mut tally.finds),
            Mark::TrapSprung=>Some(&mut tally.sprung),Mark::TrapSpotted=>Some(&mut tally.spotted),Mark::TrapDisarmed=>Some(&mut tally.disarmed),
            Mark::Chance=>Some(&mut tally.chance),Mark::Wound=>Some(&mut tally.wounds),Mark::LeftBehind=>Some(&mut tally.left),
            _=>None,
        };
        if let Some(counter)=counter {*counter=counter.saturating_add(1);}
        self.log(id,None,Logged::Event {mark,event});
    }

    /// The arrival just logged was somewhere one of the arrivals had never stood: it is told and counted as that.
    pub(crate) fn expedition_first_steps(&mut self,id:ExpeditionId,arrival:EventId) {
        let expedition=self.out(id);
        expedition.tally.reached=expedition.tally.reached.saturating_add(1);
        if let Some(entry)=expedition.detail.as_mut().and_then(|detail|detail.log.last_mut())&&entry.what==(Logged::Event {mark:Mark::Came,event:arrival}) {entry.what=Logged::Event {mark:Mark::Reached,event:arrival};}
    }

    /// A fight is over for the expeditions that were in it as it began.
    pub(crate) fn expedition_fought(&mut self,outings:&[(ExpeditionId,usize)],fought:Fought) {
        for &(id,at) in outings {
            let expedition=self.out(id);let tally=&mut expedition.tally;
            let counter=match fought.result {FightResult::Won=>&mut tally.won,FightResult::Fled=>&mut tally.fled,FightResult::Defeated=>&mut tally.lost,FightResult::Stalemate=>&mut tally.stalled};
            *counter=counter.saturating_add(1);
            tally.kept=tally.kept.saturating_add(u16::from(fought.kept));
            tally.harm=tally.harm.saturating_add(fought.harm);tally.remedies=tally.remedies.saturating_add(fought.remedies);
            tally.xp=tally.xp.saturating_add(fought.xp);tally.col=tally.col.saturating_add(fought.col);
            // A fight won clears what an earlier one that was not left standing; one that was not won is a flight until something says otherwise.
            match (fought.result,expedition.ending) {
                (FightResult::Won,Ending::Fled|Ending::TurnedBack(Why::Hurt))=>expedition.ending=Ending::Home,
                (FightResult::Won,_)|(_,Ending::BossFell(_))=>{},
                _=>expedition.ending=Ending::Fled,
            }
            self.log(id,Some(at),Logged::Fight {fight:fought.fight,place:fought.place,monster:fought.monster,count:fought.count,boss:fought.boss,result:fought.result,harm:fought.harm,remedies:fought.remedies,xp:fought.xp,col:fought.col});
            self.expedition_settle(id);
        }
    }

    /// Experience and col that came to `member` for a fight after it was logged: what a
    /// boss's fall pays is settled around the fight, not in it.
    pub(crate) fn expedition_gain(&mut self,member:PlayerId,fight:FightId,xp:u32,col:u32) {
        let Some(id)=self.players[member.index()].expedition else {return;};
        let expedition=self.out(id);
        expedition.tally.xp=expedition.tally.xp.saturating_add(xp);expedition.tally.col=expedition.tally.col.saturating_add(col);
        let entry=expedition.detail.iter_mut().flat_map(|detail|detail.log.iter_mut().rev()).find_map(|entry|match &mut entry.what {Logged::Fight {fight:logged,xp,col,..} if *logged==fight=>Some((xp,col)),_=>None});
        if let Some((logged_xp,logged_col))=entry {*logged_xp=logged_xp.saturating_add(xp);*logged_col=logged_col.saturating_add(col);}
    }

    /// Hit points a trap or anything else that is not a fight cost someone on an expedition.
    pub(crate) fn expedition_harm(&mut self,member:PlayerId,harm:u32) {
        if let Some(id)=self.players[member.index()].expedition {let tally=&mut self.out(id).tally;tally.harm=tally.harm.saturating_add(harm);}
    }

    /// Col that came to someone on an expedition from something that is not a fight.
    pub(crate) fn expedition_takings(&mut self,member:PlayerId,col:u32) {
        if let Some(id)=self.players[member.index()].expedition {let tally=&mut self.out(id).tally;tally.col=tally.col.saturating_add(col);}
    }

    /// Someone has died. Their expedition counts them lost; whoever killed them says
    /// when it can be judged over, since a fight is logged only after its dead are counted.
    pub(crate) fn expedition_lost(&mut self,member:PlayerId)->Option<ExpeditionId> {
        let id=self.players[member.index()].expedition.take()?;
        let expedition=self.out(id);
        expedition.lost.push(member);
        if expedition.ending==Ending::Home {expedition.ending=Ending::TurnedBack(Why::LostSomeone);}
        Some(id)
    }

    /// Someone stands in a safe place: they are no longer out, on whatever they were out on.
    pub(crate) fn expedition_home(&mut self,member:PlayerId) {
        self.players[member.index()].nerve.course.asked_turnback=false;self.players[member.index()].nerve.course.ignored_by=None;
        if let Some(id)=self.players[member.index()].expedition.take() {self.expedition_settle(id);}
    }

    /// Ends an expedition nobody is out on any more. It is counted; if it weighs nothing
    /// that is all that is kept of it, and otherwise its record stays while there is room
    /// and its log while there is room for that.
    pub(crate) fn expedition_settle(&mut self,id:ExpeditionId) {
        let Some(at)=self.kept_at(id) else {return;};
        let expedition=&self.expeditions[at];
        if expedition.ended.is_some()||expedition.members.iter().any(|member|self.players[member.index()].expedition==Some(id)) {return;}
        let (rules,weigh,time)=(self.content.expeditions,self.content.expeditions.weigh,self.time);
        self.touch_expedition(id);
        let expedition=&mut self.expeditions[at];
        expedition.ended=Some(time);
        if expedition.lost.len()==expedition.members.len() {expedition.ending=Ending::WipedOut;}
        let tally=&expedition.tally;
        let counted=[(expedition.lost.len(),weigh.death),(usize::from(expedition.raid().is_some()),weigh.raid),(usize::from(matches!(expedition.ending,Ending::BossFell(_))),weigh.boss),(usize::from(tally.kept),weigh.fight),
            (usize::from(tally.finds),weigh.find),(usize::from(tally.sprung)+usize::from(tally.spotted)+usize::from(tally.disarmed),weigh.trap),(usize::from(tally.chance),weigh.chance),(usize::from(tally.chests),weigh.chest),(usize::from(expedition.depth),weigh.depth)];
        expedition.significance=counted.iter().fold(0u32,|sum,&(count,weight)|sum.saturating_add(u32::try_from(count).expect("counts fit").saturating_mul(weight)));
        self.outings.count(&self.expeditions[at]);
        // An outing that weighs nothing is its count and no more.
        if self.expeditions[at].significance==0||rules.kept==0 {self.expeditions.remove(at);return;}
        // One that weighs something is told as over: its people, its leader first, where the last of them came in or fell.
        if self.content.runtime.chronicle(ChronicleName::ExpeditionEnded).is_some() {
            let expedition=&self.expeditions[at];
            let mut people=vec![expedition.leader];people.extend(expedition.members.iter().copied().filter(|member|*member!=expedition.leader));
            let place=expedition.detail.as_ref().and_then(|detail|detail.path.last()).map_or(expedition.deepest,|(_,place)|*place);
            let event=self.record({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(people).into_iter();let receipt=Receipt::ExpeditionEnded {leader:receipt_actors.next().expect("receipt requires leader"),members:receipt_actors.by_ref().collect(),expedition:id};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},place);
            // Nobody is out on it any more, so nobody's being out says whose event this is.
            self.chronicle[event.index()].expedition=Some(id);
        }
        let expedition=&mut self.expeditions[at];
        expedition.members.shrink_to_fit();expedition.lost.shrink_to_fit();
        if rules.told==0 {expedition.detail=None;}
        if let Some(detail)=&mut expedition.detail {
            detail.path.shrink_to_fit();detail.log.shrink_to_fit();
            let place=self.told.binary_search(&id).expect_err("an expedition ends once");
            self.told.insert(place,id);
            if self.told.len()>usize::from(rules.told) {
                let least=self.told.iter().enumerate().min_by_key(|(_,told)|(self.expedition(**told).expect("a told expedition is kept").significance,**told)).map(|(at,_)|at).expect("expeditions are told");
                let dropped=self.told.remove(least);
                self.out(dropped).detail=None;
            }
        }
        // Past the room for records, what weighs least goes, the oldest first: its count stays.
        let over=self.expeditions.iter().filter(|expedition|expedition.ended.is_some()).count();
        if over>usize::from(rules.kept) {
            let least=self.expeditions.iter().enumerate().filter(|(_,expedition)|expedition.ended.is_some()).min_by_key(|(_,expedition)|(expedition.significance,expedition.id)).map(|(at,_)|at).expect("ended expeditions are kept");
            let dropped=self.expeditions.remove(least);
            self.touch_expedition(dropped.id);
            self.told.retain(|told|*told!=dropped.id);
        }
    }

    pub(crate) fn validate_expeditions(&self)->Result<(),String> {
        let rules=self.content.expeditions;
        if self.told.len()>usize::from(rules.told)||self.told.windows(2).any(|pair|pair[0]>=pair[1]) {return Err("told expeditions exceed their budget or are out of order".into());}
        if self.expeditions.windows(2).any(|pair|pair[0].id>=pair[1].id)||self.expeditions.iter().any(|expedition|expedition.id.0>=self.expedition_count) {return Err("expeditions are out of order or ahead of their count".into());}
        if self.expeditions.iter().filter(|expedition|expedition.ended.is_some()).count()>usize::from(rules.kept) {return Err("more ended expeditions are kept than there is room for".into());}
        if u64::from(self.outings.ended)+self.expeditions.iter().filter(|expedition|expedition.ended.is_none()).count() as u64!=u64::from(self.expedition_count) {return Err("expeditions begun are not the ones ended and the ones out".into());}
        for expedition in &self.expeditions {
            let id=expedition.id;
            if expedition.members.is_empty()||expedition.members.windows(2).any(|pair|pair[0]>=pair[1])||expedition.members.iter().any(|member|member.index()>=self.players.len())
                ||expedition.lost.iter().any(|lost|!expedition.members.contains(lost)||self.players[lost.index()].is_alive())||!expedition.members.contains(&expedition.leader)
                ||expedition.started>self.time||expedition.ended.is_some_and(|ended|ended<expedition.started||ended>self.time)
                ||expedition.origin.index()>=self.locations.len()||expedition.deepest.index()>=self.locations.len() {return Err("expedition identity violated".into());}
            let out=expedition.members.iter().any(|member|self.players[member.index()].expedition==Some(id));
            if expedition.ended.is_some()&&out {return Err("someone is out on an expedition that is over".into());}
            let told=self.told.binary_search(&id).is_ok();
            if expedition.ended.is_some()&&expedition.detail.is_some()!=told||expedition.ended.is_none()&&told {return Err("the logs kept of ended expeditions are not the ones given room".into());}
            if expedition.ended.is_some()&&expedition.significance==0 {return Err("an ended expedition that weighs nothing is kept".into());}
            if expedition.ended.is_none()&&expedition.detail.is_none() {return Err("an expedition that is out keeps no log".into());}
            if expedition.ending==Ending::WipedOut&&expedition.lost.len()!=expedition.members.len() {return Err("an expedition wiped out has someone left".into());}
            if let Some(detail)=&expedition.detail {
                if detail.nerve.len()>usize::from(rules.log_entries)||detail.log.len()>usize::from(rules.log_entries)||detail.log.windows(2).any(|pair|pair[0].time>pair[1].time)||detail.path.windows(2).any(|pair|pair[0].0>pair[1].0)||detail.path.iter().any(|(_,place)|place.index()>=self.locations.len()) {return Err("expedition log bound or order violated".into());}
                for entry in &detail.log {
                    let sound=match entry.what {
                        Logged::Fight {fight,place,monster,..}=>fight.0<self.fight_count&&place.index()<self.locations.len()&&monster.index()<self.content.monsters.len(),
                        // What happened to people of two outings at once is stamped with the first's and is a line in both.
                        Logged::Event {event,..}=>self.chronicle.get(event.index()).is_some_and(|recorded|recorded.time==entry.time&&recorded.expedition.is_some()&&recorded.actors.iter().any(|actor|expedition.members.contains(actor))),
                    };
                    if !sound||entry.time<expedition.started||expedition.ended.is_some_and(|ended|entry.time>ended) {return Err("expedition log entry violated".into());}
                }
            }
        }
        if self.told.iter().any(|told|self.expedition(*told).is_none()) {return Err("a told expedition is not kept".into());}
        for player in &self.players {
            if let Some(id)=player.expedition&&!(player.is_alive()&&self.expedition(id).is_some_and(|expedition|expedition.ended.is_none()&&expedition.members.contains(&player.id)&&!expedition.lost.contains(&player.id))) {return Err("a person is out on an expedition that does not have them".into());}
            if let Some(activity)=&player.activity&&activity.expedition.is_some_and(|id|id.0>=self.expedition_count) {return Err("an action names an expedition that never began".into());}
        }
        for fight in &self.fights {
            let Some(id)=fight.expedition else {continue;};
            if id.0>=self.expedition_count {return Err("a kept fight names an expedition that never began".into());}
            if let Some(expedition)=self.expedition(id)&&!(fight.time>=expedition.started&&expedition.ended.is_none_or(|ended|fight.time<=ended)&&fight.players.iter().any(|player|expedition.members.contains(player))) {return Err("a kept fight names an expedition it was not fought on".into());}
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;

#[cfg(test)]
mod numeric_ingress_tests {
    use super::*;
    #[test]
    fn restored_nerve_history_obeys_the_authored_expedition_log_capacity() {
        let content=super::tests::outing_content(1);
        let mut world=crate::combat::tests::world_of(&content);
        let report=world.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Travel {to:super::tests::FIELD}});
        assert_eq!(report.action_failure,None);
        let entries=usize::from(content.expeditions.log_entries)+1;
        world.expeditions[0].detail.as_mut().unwrap().nerve=vec![NerveStage {time:SimTime::ZERO,player:PlayerId(0),stress:0};entries];
        assert!(World::restore(&content,&world.battle,&world.snapshot()).unwrap_err().contains("expedition log bound"));
    }
}
