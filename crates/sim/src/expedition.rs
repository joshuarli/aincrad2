//! A group's outing beyond a safe place, as one record: who went and under whom, where
//! they got to, how it ended and what it came to, and while it is worth telling the
//! places it passed and an ordered log of what happened on it.
//!
//! Everything else that happens out there points here: a chronicle event, a kept fight,
//! an action and a person each name the expedition they belong to.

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
    /// A place someone of the group stood in for the first time.
    Reached,
    Chest,ChestEmpty,
    /// A hidden way, a water, a view or a book come upon.
    Found,
    RoomFound,TrapSprung,TrapSpotted,TrapDisarmed,Chance,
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
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Detail {pub path:Vec<(SimTime,LocationId)>,pub log:Vec<LogEntry>,pub unlogged:u32}

/// One group's outing, from leaving a safe place together until each of them is home or dead.
///
/// `members` is ascending and `lost` is in the order they died; whoever is in the first
/// and not the second came back, once `ended` says it is over. `deepest` is the place
/// furthest in that it reached and `depth` how many labyrinth levels down that is, 0 for
/// one that never went into a labyrinth.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Expedition {
    pub id:ExpeditionId,pub started:SimTime,pub ended:Option<SimTime>,
    pub origin:LocationId,pub deepest:LocationId,pub depth:u8,
    pub leader:PlayerId,pub company:Band,pub members:Vec<PlayerId>,pub lost:Vec<PlayerId>,
    pub ending:Ending,pub tally:Tally,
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
        let Expedition {id:_,started:_,ended:_,origin:_,deepest:_,depth:_,leader:_,company:_,members,lost,ending:_,tally:_,significance:_,detail}=self;
        let held=|count:usize,width:usize|u64::try_from(count.checked_mul(width).expect("backing fits")).expect("backing fits");
        held(members.capacity(),size_of::<PlayerId>())+held(lost.capacity(),size_of::<PlayerId>())
            +detail.as_ref().map_or(0,|detail|{let Detail {path,log,unlogged:_}=&**detail;held(1,size_of::<Detail>())+held(path.capacity(),size_of::<(SimTime,LocationId)>())+held(log.capacity(),size_of::<LogEntry>())})
    }
}

/// What a fight came to for the people in it, as its expedition logs it.
pub(crate) struct Fought {pub fight:FightId,pub place:LocationId,pub monster:MonsterId,pub count:u16,pub boss:Option<BossId>,pub result:FightResult,pub harm:u32,pub remedies:u16,pub xp:u32,pub col:u32,pub kept:bool}

/// The line a chronicle kind makes in the log of the expedition it happened on, for the
/// kinds that make one.
fn mark_of(name:ChronicleName)->Option<Mark> {
    Some(match name {
        ChronicleName::ChestOpened=>Mark::Chest,
        ChronicleName::ChestEmpty=>Mark::ChestEmpty,
        ChronicleName::Discovery|ChronicleName::HiddenWaterFound|ChronicleName::VistaFound|ChronicleName::BookFound=>Mark::Found,
        ChronicleName::FloorReached=>Mark::Reached,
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
    /// The expedition a raid marched as, if it ever left where it mustered.
    pub fn expedition_of_raid(&self,raid:RaidId)->Option<&Expedition> {self.expeditions.iter().find(|expedition|matches!(expedition.company,Band::Raid {raid:of,..} if of==raid))}
    /// The expedition a fight was fought on: the one its record names if it was kept,
    /// and otherwise the one whose log still holds it.
    pub fn expedition_of_fight(&self,fight:FightId)->Option<&Expedition> {
        if let Ok(at)=self.fights.binary_search_by_key(&fight,|kept|kept.id) {return self.fights[at].expedition.map(|id|&self.expeditions[id.index()]);}
        self.expeditions.iter().find(|expedition|expedition.fights().any(|logged|logged==fight))
    }
    /// The expedition a chronicle event happened on.
    pub fn expedition_of_event(&self,event:EventId)->Option<&Expedition> {self.chronicle.get(event.index())?.expedition.map(|id|&self.expeditions[id.index()])}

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

    /// A group led by `leader` sets out from the safe place `origin`.
    pub(crate) fn begin_expedition(&mut self,leader:PlayerId,members:&[PlayerId],origin:LocationId) {
        // Whoever is somehow still counted out on an earlier one is home: they are standing in a safe place.
        for &member in members {self.expedition_home(member);}
        let id=ExpeditionId(u32::try_from(self.expeditions.len()).expect("expeditions fit"));
        let raid=self.players[leader.index()].raid.filter(|raid|self.raids[raid.index()].active);
        let party=self.players[leader.index()].party.filter(|party|self.parties[party.index()].active&&!self.parties[party.index()].suspended);
        let company=match (raid,party) {(Some(raid),_)=>Band::Raid {raid,boss:self.raids[raid.index()].boss},(None,Some(party)) if members.len()>1=>Band::Party(party),_=>Band::Alone};
        let mut members=members.to_vec();members.sort();members.dedup();
        for member in &members {self.players[member.index()].expedition=Some(id);}
        crate::world::room_for_one(&mut self.expeditions);
        self.expeditions.push(Expedition {id,started:self.time,ended:None,origin,deepest:origin,depth:0,leader,company,members,lost:Vec::new(),ending:Ending::Home,tally:Tally::default(),significance:0,detail:Some(Box::default())});
    }

    /// The group's living members have come to stand at `location`: each expedition
    /// among them has it on its path, and has it as its furthest if it is.
    pub(crate) fn expedition_arrived(&mut self,members:&[PlayerId],location:LocationId) {
        let far=self.farness(location);let depth=self.depth_of(location);
        let wild=!self.content.locations[location.index()].safe;
        for id in self.outings_of(members) {
            // Anywhere wild is further than where it set out from; a safe place is never where it got to.
            let from=&self.expeditions[id.index()];
            let further=wild&&(from.deepest==from.origin||far>self.farness(from.deepest));
            let expedition=&mut self.expeditions[id.index()];
            if further {expedition.deepest=location;}
            expedition.depth=expedition.depth.max(depth);
            if let Some(detail)=&mut expedition.detail {detail.path.push((self.time,location));}
        }
    }

    /// The expeditions the living of `members` are on as a fight begins, each with where
    /// in its log the fight's line belongs: before whatever the fight goes on to cause.
    pub(crate) fn outings_entering(&self,members:&[PlayerId])->Vec<(ExpeditionId,usize)> {
        self.outings_of(members).into_iter().map(|id|(id,self.expeditions[id.index()].detail.as_ref().map_or(0,|detail|detail.log.len()))).collect()
    }

    /// Adds a line to an expedition's log at `at`, or at its end, if it has a log and there is room.
    fn log(&mut self,id:ExpeditionId,at:Option<usize>,what:Logged) {
        let limit=usize::from(self.content.expeditions.log_entries);
        let Some(detail)=&mut self.expeditions[id.index()].detail else {return;};
        if detail.log.len()>=limit {detail.unlogged=detail.unlogged.saturating_add(1);return;}
        let at=at.unwrap_or(detail.log.len()).min(detail.log.len());
        detail.log.insert(at,LogEntry {time:self.time,what});
    }

    /// A chronicle event has been recorded on an expedition. `value` is the event's own.
    pub(crate) fn expedition_event(&mut self,id:ExpeditionId,name:ChronicleName,event:EventId,value:i32) {
        let Some(mark)=mark_of(name) else {return;};
        self.expedition_mark(id,mark,event);
        let expedition=&mut self.expeditions[id.index()];
        match name {
            // Driven off: by a fight that was not won, or by what a won one cost.
            ChronicleName::Retreated=>if expedition.ending==Ending::Home {expedition.ending=Ending::TurnedBack(Why::Hurt);},
            ChronicleName::PackFull=>if matches!(expedition.ending,Ending::Home|Ending::TurnedBack(_)) {expedition.ending=Ending::TurnedBack(Why::PackFull);},
            ChronicleName::RemedyRanOut=>if expedition.ending==Ending::Home {expedition.ending=Ending::TurnedBack(Why::RemediesGone);},
            ChronicleName::BossCleared=>if let Ok(boss)=u16::try_from(value) {expedition.ending=Ending::BossFell(BossId(boss));},
            _=>{},
        }
    }

    /// Logs a line of a kind, pointing at its chronicle event, and counts it.
    pub(crate) fn expedition_mark(&mut self,id:ExpeditionId,mark:Mark,event:EventId) {
        let tally=&mut self.expeditions[id.index()].tally;
        let counter=match mark {
            Mark::Chest=>Some(&mut tally.chests),Mark::Found|Mark::RoomFound=>Some(&mut tally.finds),
            Mark::TrapSprung=>Some(&mut tally.sprung),Mark::TrapSpotted=>Some(&mut tally.spotted),Mark::TrapDisarmed=>Some(&mut tally.disarmed),
            Mark::Chance=>Some(&mut tally.chance),Mark::Wound=>Some(&mut tally.wounds),Mark::LeftBehind=>Some(&mut tally.left),Mark::Reached=>Some(&mut tally.reached),
            _=>None,
        };
        if let Some(counter)=counter {*counter=counter.saturating_add(1);}
        self.log(id,None,Logged::Event {mark,event});
    }

    /// A fight is over for the expeditions that were in it as it began.
    pub(crate) fn expedition_fought(&mut self,outings:&[(ExpeditionId,usize)],fought:Fought) {
        for &(id,at) in outings {
            let expedition=&mut self.expeditions[id.index()];let tally=&mut expedition.tally;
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
        let expedition=&mut self.expeditions[id.index()];
        expedition.tally.xp=expedition.tally.xp.saturating_add(xp);expedition.tally.col=expedition.tally.col.saturating_add(col);
        let entry=expedition.detail.iter_mut().flat_map(|detail|detail.log.iter_mut().rev()).find_map(|entry|match &mut entry.what {Logged::Fight {fight:logged,xp,col,..} if *logged==fight=>Some((xp,col)),_=>None});
        if let Some((logged_xp,logged_col))=entry {*logged_xp=logged_xp.saturating_add(xp);*logged_col=logged_col.saturating_add(col);}
    }

    /// Hit points a trap or anything else that is not a fight cost someone on an expedition.
    pub(crate) fn expedition_harm(&mut self,member:PlayerId,harm:u32) {
        if let Some(id)=self.players[member.index()].expedition {let tally=&mut self.expeditions[id.index()].tally;tally.harm=tally.harm.saturating_add(harm);}
    }

    /// Col that came to someone on an expedition from something that is not a fight.
    pub(crate) fn expedition_takings(&mut self,member:PlayerId,col:u32) {
        if let Some(id)=self.players[member.index()].expedition {let tally=&mut self.expeditions[id.index()].tally;tally.col=tally.col.saturating_add(col);}
    }

    /// Someone has died. Their expedition counts them lost; whoever killed them says
    /// when it can be judged over, since a fight is logged only after its dead are counted.
    pub(crate) fn expedition_lost(&mut self,member:PlayerId)->Option<ExpeditionId> {
        let id=self.players[member.index()].expedition.take()?;
        let expedition=&mut self.expeditions[id.index()];
        expedition.lost.push(member);
        if expedition.ending==Ending::Home {expedition.ending=Ending::TurnedBack(Why::LostSomeone);}
        Some(id)
    }

    /// Someone stands in a safe place: they are no longer out, on whatever they were out on.
    pub(crate) fn expedition_home(&mut self,member:PlayerId) {
        if let Some(id)=self.players[member.index()].expedition.take() {self.expedition_settle(id);}
    }

    /// Ends an expedition nobody is out on any more, and decides whether its log is kept.
    pub(crate) fn expedition_settle(&mut self,id:ExpeditionId) {
        let expedition=&self.expeditions[id.index()];
        if expedition.ended.is_some()||expedition.members.iter().any(|member|self.players[member.index()].expedition==Some(id)) {return;}
        let (rules,weigh)=(self.content.expeditions,self.content.expeditions.weigh);
        let expedition=&mut self.expeditions[id.index()];
        expedition.ended=Some(self.time);
        if expedition.lost.len()==expedition.members.len() {expedition.ending=Ending::WipedOut;}
        let tally=&expedition.tally;
        let counted=[(expedition.lost.len(),weigh.death),(usize::from(expedition.raid().is_some()),weigh.raid),(usize::from(matches!(expedition.ending,Ending::BossFell(_))),weigh.boss),(usize::from(tally.kept),weigh.fight),
            (usize::from(tally.finds),weigh.find),(usize::from(tally.sprung)+usize::from(tally.spotted)+usize::from(tally.disarmed),weigh.trap),(usize::from(tally.chance),weigh.chance),(usize::from(tally.chests),weigh.chest),(usize::from(expedition.depth),weigh.depth)];
        expedition.significance=counted.iter().fold(0u32,|sum,&(count,weight)|sum.saturating_add(u32::try_from(count).expect("counts fit").saturating_mul(weight)));
        if expedition.significance==0||rules.told==0 {expedition.detail=None;return;}
        if let Some(detail)=&mut expedition.detail {detail.path.shrink_to_fit();detail.log.shrink_to_fit();}
        let at=self.told.binary_search(&id).expect_err("an expedition ends once");
        self.told.insert(at,id);
        if self.told.len()>usize::from(rules.told) {
            let least=self.told.iter().enumerate().min_by_key(|(_,told)|(self.expeditions[told.index()].significance,**told)).map(|(at,_)|at).expect("expeditions are told");
            let dropped=self.told.remove(least);
            self.expeditions[dropped.index()].detail=None;
        }
    }

    pub(crate) fn validate_expeditions(&self)->Result<(),String> {
        let rules=self.content.expeditions;
        if self.told.len()>usize::from(rules.told)||self.told.windows(2).any(|pair|pair[0]>=pair[1]) {return Err("told expeditions exceed their budget or are out of order".into());}
        for (index,expedition) in self.expeditions.iter().enumerate() {
            let id=expedition.id;
            if id.index()!=index||expedition.members.is_empty()||expedition.members.windows(2).any(|pair|pair[0]>=pair[1])||expedition.members.iter().any(|member|member.index()>=self.players.len())
                ||expedition.lost.iter().any(|lost|!expedition.members.contains(lost)||self.players[lost.index()].is_alive())||!expedition.members.contains(&expedition.leader)
                ||expedition.started>self.time||expedition.ended.is_some_and(|ended|ended<expedition.started||ended>self.time)
                ||expedition.origin.index()>=self.locations.len()||expedition.deepest.index()>=self.locations.len() {return Err("expedition identity violated".into());}
            let out=expedition.members.iter().any(|member|self.players[member.index()].expedition==Some(id));
            if expedition.ended.is_some()&&out {return Err("someone is out on an expedition that is over".into());}
            let told=self.told.binary_search(&id).is_ok();
            if expedition.ended.is_some()&&expedition.detail.is_some()!=told||expedition.ended.is_none()&&told {return Err("the logs kept of ended expeditions are not the ones given room".into());}
            if expedition.ended.is_none()&&expedition.detail.is_none() {return Err("an expedition that is out keeps no log".into());}
            if expedition.ending==Ending::WipedOut&&expedition.lost.len()!=expedition.members.len() {return Err("an expedition wiped out has someone left".into());}
            if let Some(detail)=&expedition.detail {
                if detail.log.len()>usize::from(rules.log_entries)||detail.log.windows(2).any(|pair|pair[0].time>pair[1].time)||detail.path.windows(2).any(|pair|pair[0].0>pair[1].0)||detail.path.iter().any(|(_,place)|place.index()>=self.locations.len()) {return Err("expedition log bound or order violated".into());}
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
        for player in &self.players {
            if let Some(id)=player.expedition&&!(player.is_alive()&&self.expeditions.get(id.index()).is_some_and(|expedition|expedition.ended.is_none()&&expedition.members.contains(&player.id)&&!expedition.lost.contains(&player.id))) {return Err("a person is out on an expedition that does not have them".into());}
            if let Some(activity)=&player.activity&&activity.expedition.is_some_and(|id|id.index()>=self.expeditions.len()) {return Err("an action names an expedition that does not exist".into());}
        }
        for fight in &self.fights {
            if let Some(id)=fight.expedition&&!self.expeditions.get(id.index()).is_some_and(|expedition|fight.time>=expedition.started&&expedition.ended.is_none_or(|ended|fight.time<=ended)&&fight.players.iter().any(|player|expedition.members.contains(player))) {return Err("a kept fight names an expedition it was not fought on".into());}
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
