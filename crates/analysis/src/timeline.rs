//! Time as a history draws it: what a run's days held for the world, and where each life
//! was spent. Everything is read from what the run kept (the chronicle, each floor's and
//! boss's state, each person's life and the marks of their days); nothing is resolved again.
use a2_base::{SimTime,ids::{BossId,EventId,LocationId,PlayerId}};
use a2_content::Content;
use a2_sim::{World,state::{DayMark,Life}};

/// One built floor the world has opened, and when each thing that marks its climb happened.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FloorSpan {
    pub floor:u8,
    /// When the way up to it opened.
    pub opened:SimTime,
    /// When someone first stood on it, and who: nobody, for the floor everyone began on.
    pub reached:Option<(SimTime,Option<PlayerId>)>,
    /// The bosses standing in a way on this floor that have fallen, in the order they fell.
    pub field_bosses:Vec<(BossId,SimTime)>,
    /// The boss whose fall completes the floor, and when it fell.
    pub boss:Option<BossId>,pub cleared:Option<SimTime>,
}

/// How far a raid got: someone called one, a company mustered, a company went through the door.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RaidStep {Called,Mustered,Fought}
/// One step of a raid as the chronicle recorded it. `company` is how many the event names.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RaidMark {pub step:RaidStep,pub time:SimTime,pub event:EventId,pub leader:PlayerId,pub company:usize,pub location:LocationId}

/// One death: when, who, and the chronicle event that records it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Death {pub time:SimTime,pub player:PlayerId,pub event:EventId}

/// A run's days as far as the world's moment.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct WorldTimeline {
    /// The world's moment: nothing here is later.
    pub end:SimTime,
    pub people:usize,
    /// The floors opened so far, ascending.
    pub floors:Vec<FloorSpan>,
    /// Every death, in the order they happened; equal minutes by ascending player.
    pub deaths:Vec<Death>,
    /// Every step of every raid, in the order the chronicle has them.
    pub raids:Vec<RaidMark>,
}
impl WorldTimeline {
    /// How many were alive once the first `deaths` of them had died.
    pub fn living_after(&self,deaths:usize)->usize {self.people-deaths}
}

pub fn world_timeline(world:&World,content:&Content)->WorldTimeline {
    let floors=content.floors.iter().zip(&world.floors).filter_map(|(floor,state)|{
        let opened=state.opened?.at;
        let mut field_bosses:Vec<(BossId,SimTime)>=content.bosses.iter().filter(|boss|boss.field&&floor.locations.contains(&boss.location))
            .filter_map(|boss|world.bosses[boss.id.index()].fallen.map(|(at,_)|(boss.id,at))).collect();
        field_bosses.sort_by_key(|(boss,at)|(*at,*boss));
        Some(FloorSpan {floor:floor.number,opened,reached:state.reached.map(|reached|(reached.at,reached.by)),field_bosses,boss:floor.boss,
            cleared:floor.boss.and_then(|boss|world.bosses[boss.index()].fallen).map(|(at,_)|at)})
    }).collect();
    let mut deaths:Vec<Death>=world.players.iter().filter_map(|player|match player.life {Life::Dead {at,event}=>Some(Death {time:at,player:player.id,event}),Life::Alive=>None}).collect();
    deaths.sort_by_key(|death|(death.time,death.player));
    let step=|name:&str|content.chronicle_kinds.iter().find(|kind|kind.name==name).map(|kind|kind.id);
    let steps=[(step("raid-announced"),RaidStep::Called),(step("raid-formed"),RaidStep::Mustered),(step("boss-attempt"),RaidStep::Fought)];
    let raids=world.chronicle.iter().filter_map(|event|{
        let (_,step)=steps.iter().find(|(kind,_)|*kind==Some(event.kind))?;
        Some(RaidMark {step:*step,time:event.time,event:event.id,leader:*event.actors.first()?,company:event.actors.len(),location:event.location})
    }).collect();
    WorldTimeline {end:world.time,people:world.players.len(),floors,deaths,raids}
}

/// A stretch of one life spent in one place: from the minute they arrived to the minute
/// they arrived somewhere else, died, or the world's moment.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Stay {pub place:LocationId,pub from:SimTime,pub to:SimTime}
impl Stay {pub fn minutes(&self)->u32 {self.to.0-self.from.0}}

/// Where each person was through the whole of their life so far, by player: stays end to
/// end from the first minute to their death or the world's moment. A person is where they
/// began until the chronicle records them arriving somewhere.
pub fn stays(world:&World,content:&Content)->Vec<Vec<Stay>> {
    let ends:Vec<SimTime>=world.players.iter().map(|player|match player.life {Life::Dead {at,..}=>at,Life::Alive=>world.time}).collect();
    let mut lives:Vec<Vec<Stay>>=world.players.iter().map(|_|vec![Stay {place:content.population.start,from:SimTime::ZERO,to:SimTime::ZERO}]).collect();
    if let Some(arrived)=content.chronicle_kinds.iter().find(|kind|kind.name=="travel-arrived").map(|kind|kind.id) {
        for event in world.chronicle.iter().filter(|event|event.kind==arrived) {
            for actor in &event.actors {
                // Whoever died on the way is named among those who set out and arrived nowhere;
                // whoever arrived and died in the same minute is where the world has them.
                let player=&world.players[actor.index()];
                if matches!(player.life,Life::Dead {at,..} if at<event.time||player.body.location!=event.location) {continue;}
                let life=&mut lives[actor.index()];
                let last=life.last_mut().expect("a life begins somewhere");
                if last.place==event.location {continue;}
                last.to=event.time;
                // A place left in the minute it was come to leaves no stay there to tell: the first
                // place in the first minute, or one that someone came to as the company they joined
                // there walked on. Back where they were before it, that stay goes on.
                if last.to==last.from {life.pop();if life.last().is_some_and(|before|before.place==event.location) {continue;}}
                life.push(Stay {place:event.location,from:event.time,to:event.time});
            }
        }
    }
    for (life,end) in lives.iter_mut().zip(ends) {life.last_mut().expect("a life begins somewhere").to=end;}
    lives
}

/// The longest unbroken stay in one place; the earliest of equals.
pub fn longest(stays:&[Stay])->Option<Stay> {stays.iter().copied().min_by_key(|stay|(std::cmp::Reverse(stay.minutes()),stay.from))}

/// The stretches of days through which someone's marks hold a state, each as its first
/// and last marked day. A day with no mark between two that hold it is part of the stretch.
pub fn spells(marks:&[DayMark],state:u8)->Vec<(u32,u32)> {
    let mut found:Vec<(u32,u32)>=Vec::new();let mut open=false;
    for mark in marks {
        let day=u32::from(mark.day);
        if mark.holds(state) {
            if open {found.last_mut().expect("an open stretch").1=day;} else {found.push((day,day));open=true;}
        } else {open=false;}
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(day:u16,held:u8)->DayMark {DayMark {day,level:1,held,wallet:0}}

    #[test]
    fn a_state_held_through_marked_days_is_one_stretch_and_a_mark_without_it_ends_it() {
        let marks=[mark(0,0),mark(1,DayMark::HOUSED),mark(2,DayMark::HOUSED|DayMark::DRUNK),mark(5,DayMark::HOUSED),mark(6,0),mark(9,DayMark::HOUSED|DayMark::DRUNK)];
        assert_eq!(spells(&marks,DayMark::HOUSED),vec![(1,5),(9,9)],"an unmarked day between two housed ones is housed");
        assert_eq!(spells(&marks,DayMark::DRUNK),vec![(2,2),(9,9)]);
        assert!(spells(&marks,DayMark::WOUNDED).is_empty());
    }

    #[test]
    fn the_longest_stay_is_the_earliest_of_the_longest() {
        let stay=|place,from,to|Stay {place:LocationId(place),from:SimTime(from),to:SimTime(to)};
        assert_eq!(longest(&[stay(0,0,10),stay(1,10,40),stay(0,40,70)]),Some(stay(1,10,40)));
        assert_eq!(longest(&[]),None);
    }
}

#[cfg(test)]
mod run_tests {
    use super::*;
    use crate::test_run::twelve_days;

    #[test]
    fn coming_back_in_the_same_minute_continues_the_previous_stay() {
        let (content,run)=twelve_days();
        let mut world=run.clone();
        let origin=content.population.start;
        let elsewhere=content.locations.iter().find(|place|place.id!=origin).unwrap().id;
        let kind=content.runtime.chronicle(a2_content::runtime::ChronicleName::TravelArrived).unwrap();
        world.time=SimTime(300);world.players[0].life=Life::Alive;
        world.chronicle=[(100,elsewhere),(100,origin),(200,elsewhere)].into_iter().enumerate().map(|(id,(time,location))|a2_sim::state::ChronicleEvent {
            id:EventId(u32::try_from(id).unwrap()),time:SimTime(time),kind,actors:vec![PlayerId(0)],location,reasons:Vec::new(),item:None,commitment:None,value:0,expedition:None,
        fact:None,second:None}).collect();
        assert_eq!(stays(&world,content)[0],vec![Stay {place:origin,from:SimTime::ZERO,to:SimTime(200)},Stay {place:elsewhere,from:SimTime(200),to:SimTime(300)}]);
    }

    #[test]
    fn each_life_is_stays_end_to_end_that_finish_where_the_world_has_the_person() {
        let (content,world)=twelve_days();
        let lives=stays(world,content);
        assert_eq!(lives.len(),world.players.len());
        for (player,life) in world.players.iter().zip(&lives) {
            let end=match player.life {Life::Dead {at,..}=>at,Life::Alive=>world.time};
            assert_eq!((life[0].from,life.last().unwrap().to),(SimTime::ZERO,end),"a life is told from its first minute to its last");
            assert!(life.windows(2).all(|pair|pair[0].to==pair[1].from&&pair[0].place!=pair[1].place&&pair[0].minutes()>0),"stays meet end to end and each is somewhere else");
            assert_eq!(life.last().unwrap().place,player.body.location,"the last stay is where the world has them");
            assert!(life.iter().all(|stay|player.map.been(stay.place)),"every stay is in a place they have visited");
        }
        assert!(lives.iter().any(|life|life.len()>10),"people moved about in twelve days");
    }

    #[test]
    fn the_worlds_timeline_counts_the_dead_the_world_has_and_holds_nothing_later_than_its_moment() {
        let (content,world)=crate::test_run::thirty_days();
        let timeline=world_timeline(world,content);
        assert_eq!(timeline.end,world.time);
        let dead=world.players.iter().filter(|player|!player.is_alive()).count();
        assert!(dead>0,"thirty days of this seed cost lives");
        assert_eq!((timeline.deaths.len(),timeline.living_after(timeline.deaths.len())),(dead,world.players.len()-dead));
        assert!(timeline.deaths.windows(2).all(|pair|pair[0].time<=pair[1].time));
        for death in &timeline.deaths {
            let event=&world.chronicle[death.event.index()];
            assert_eq!((event.time,event.actors.first()),(death.time,Some(&death.player)),"a death is the event that records it");
        }
        // The floor everyone began on is open from the first minute; a floor nobody has opened is not drawn.
        assert_eq!((timeline.floors[0].floor,timeline.floors[0].opened),(content.floors[0].number,SimTime::ZERO));
        assert_eq!(timeline.floors.iter().map(|span|span.floor).collect::<Vec<_>>(),content.floors.iter().zip(&world.floors).filter(|(_,state)|state.opened.is_some()).map(|(floor,_)|floor.number).collect::<Vec<_>>());
        for span in &timeline.floors {
            let index=content.floors.iter().position(|floor|floor.number==span.floor).unwrap();
            let floor=&content.floors[index];let state=&world.floors[index];
            assert_eq!(span.opened,state.opened.unwrap().at);
            assert_eq!(span.reached,state.reached.map(|reached|(reached.at,reached.by)));
            assert_eq!(span.boss,floor.boss);
            assert_eq!(span.cleared,floor.boss.and_then(|boss|world.bosses[boss.index()].fallen.map(|(at,_)|at)));
            let mut field_bosses:Vec<_>=content.bosses.iter().filter(|boss|boss.field&&floor.locations.contains(&boss.location)).filter_map(|boss|world.bosses[boss.id.index()].fallen.map(|(at,_)|(boss.id,at))).collect();
            field_bosses.sort_by_key(|(boss,at)|(*at,*boss));assert_eq!(span.field_bosses,field_bosses);
            assert!(span.opened<=timeline.end&&span.reached.is_none_or(|(at,_)|at<=timeline.end)&&span.cleared.is_none_or(|at|at<=timeline.end)&&span.field_bosses.iter().all(|(_,at)|*at<=timeline.end));
        }
        assert!(timeline.deaths.iter().all(|death|death.time<=timeline.end));
        assert!(timeline.raids.iter().all(|mark|mark.time<=timeline.end&&mark.company>=1));
        let said=|step|timeline.raids.iter().filter(|mark|mark.step==step).count();
        let recorded=|name:&str|world.chronicle.iter().filter(|event|content.chronicle_kinds[event.kind.index()].name==name).count();
        assert_eq!((said(RaidStep::Called),said(RaidStep::Mustered),said(RaidStep::Fought)),(recorded("raid-announced"),recorded("raid-formed"),recorded("boss-attempt")));
    }

    #[test]
    fn day_marks_agree_with_the_person_they_are_of() {
        let (_,world)=twelve_days();
        for player in world.players.iter().filter(|player|player.is_alive()) {
            let last=player.days.last().expect("the living were asked what to do");
            assert!(last.level<=player.body.level&&u32::from(last.day)==player.last_review_day);
            let housed=spells(&player.days,DayMark::HOUSED);
            assert!(housed.iter().all(|(from,to)|from<=to&&*to<=world.time.day()));
        }
        assert!(world.players.iter().any(|player|!spells(&player.days,DayMark::HOUSED).is_empty()),"someone took a home");
    }
}
