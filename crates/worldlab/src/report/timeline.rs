//! Time made visible: the run's days as lanes under the masthead, and one life's days on
//! its sheet. Both are rows of small inline drawings on one scale, from the first minute
//! to the history's moment, so that a floor's fall, a death and a month in one town sit
//! where they happened. A mark that stands for something with a sheet is a link to it and
//! is named by the page's own tooltip; every other mark carries its figures as a title.
use std::collections::BTreeMap;
use hashbrown::HashMap;
use std::fmt::Write;
use a2_analysis::biography::BiographyLine;
use a2_analysis::timeline::{self,RaidStep,Stay,WorldTimeline};
use a2_base::fixed::mul_div;
use a2_base::time::{MINUTES_PER_DAY,T0_MINUTE_OF_DAY};
use a2_base::{SimTime,ids::{LocationId,PlayerId}};
use a2_content::LocationKind;
use a2_sim::state::{DayMark,Life};
use super::sheets::{Ctx,Ref};
use super::{escape,grouped};

/// A plot's width in its own units: the page scales the world's to the reading column and
/// a life's to its sheet.
const WORLD_WIDTH:i64=580;
pub(super) const LIFE_WIDTH:i64=470;
/// How long a stretch of a life one column of its place band stands for.
const BAND_MINUTES:u32=MINUTES_PER_DAY/2;
/// How many days of nothing a lifeline says in words as well as shows: a week.
const QUIET_DAYS:u32=7;
/// How far apart the rows of a lifeline's story lane sit.
const STORY_PITCH:i64=8;


/// The first minute of a day.
pub(super) fn day_start(day:u32)->SimTime {SimTime((day*MINUTES_PER_DAY).saturating_sub(T0_MINUTE_OF_DAY))}

/// What the ground of a place is called where a drawing tints by it: safe ground, then
/// each deeper kind of danger.
pub(super) fn ground(kind:LocationKind)->&'static str {
    match kind {LocationKind::Town|LocationKind::Village=>"haven",LocationKind::Field=>"field",LocationKind::Labyrinth=>"labyrinth",LocationKind::Boss=>"boss"}
}

/// A length of time as a lifeline counts it: days to the nearest once there is one, else hours.
pub(super) fn span_said(minutes:u32)->String {
    let days=if minutes<MINUTES_PER_DAY {0} else {(minutes+MINUTES_PER_DAY/2)/MINUTES_PER_DAY};
    match days {0=>{let hours=(minutes/60).max(1);format!("{hours} hour{}",if hours==1 {""} else {"s"})},1=>"1 day".into(),days=>format!("{days} days")}
}

/// The run's minutes laid across a plot, from the first to the history's moment.
pub(super) struct Scale {start:i64,end:i64,pub(super) width:i64}
impl Scale {
    pub(super) fn new(end:SimTime,width:i64)->Self {Self {start:0,end:i64::from(end.0).max(1),width}}
    /// The minutes from `start` to `end` and no others: a stretch of the run across the whole plot.
    pub(super) fn between(start:SimTime,end:SimTime,width:i64)->Self {let start=i64::from(start.0);Self {start,end:i64::from(end.0).max(start+1),width}}
    pub(super) fn x(&self,time:SimTime)->i64 {mul_div(i64::from(time.0).clamp(self.start,self.end)-self.start,self.width,self.end-self.start)}
    /// The first day any of which is on the scale.
    fn first_day(&self)->u32 {SimTime(u32::try_from(self.start).expect("a scale starts within the run")).day()}
    /// The middle of a day, or of as much of it as the history holds.
    fn midday(&self,day:u32)->i64 {(self.x(day_start(day))+self.x(day_start(day+1)))/2}
}

/// One row of a timeline: what it is, a figure under the name, and its drawing. `said`
/// is the drawing in words: its name for a reader who cannot see it.
pub(super) fn lane(class:&str,name:&str,figure:&str,scale:&Scale,height:i64,said:&str,body:&str)->String {
    format!("<div class=\"tl-lane{class}\"><span class=\"tl-name\">{name}<small>{figure}</small></span><svg class=\"tl-plot\" viewBox=\"0 0 {} {height}\" role=\"img\" aria-label=\"{}\">{body}</svg></div>",scale.width,escape(said))
}
/// A lane that is one drawing with nothing in it to open: its words are its title, which
/// names it for every reader and shows under a resting pointer.
fn plain_lane(class:&str,name:&str,figure:&str,scale:&Scale,height:i64,said:&str,body:&str)->String {
    format!("<div class=\"tl-lane{class}\"><span class=\"tl-name\">{name}<small>{figure}</small></span><svg class=\"tl-plot\" viewBox=\"0 0 {} {height}\" role=\"img\"><title>{}</title>{body}</svg></div>",scale.width,escape(said))
}

/// The days along the foot of a timeline: a rule, a tick at every few days and the day's number under it.
pub(super) fn axis(scale:&Scale,days:u32)->String {
    let first=scale.first_day();
    let step:u32=match days-first {0..=20=>2,21..=60=>5,61..=150=>10,_=>30};
    let mut ticks=String::new();let mut labels=String::new();
    // The last day is always said; a tick whose number would sit under it gives way.
    let last=days%step!=0;
    // Ticks fall on the same days whatever stretch is drawn: the multiples of the step.
    for day in (first.div_ceil(step)*step..=days).step_by(step as usize) {
        let x=scale.x(day_start(day));
        write!(ticks,"M{x} 0v4").expect("string write");
        if last&&scale.width-x<34 {continue;}
        let anchor=if x<8 {"start"} else if x>scale.width-8 {"end"} else {"middle"};
        write!(labels,"<text x=\"{x}\" y=\"14\" text-anchor=\"{anchor}\">{day}</text>").expect("string write");
    }
    if last {write!(labels,"<text x=\"{}\" y=\"14\" text-anchor=\"end\">{days}</text>",scale.width).expect("string write");}
    lane(" tl-axis","Day","",scale,16,&format!("Days {first} to {days}"),&format!("<path class=\"tl-rule\" d=\"M0 .5H{}{ticks}\"/>{labels}",scale.width))
}

/// A course in the space of a word: the values in order as one line on their own scale,
/// with a dot on the last. `said` names it for whoever cannot see it and under a resting
/// pointer. Nothing where there are not two values to join.
pub(super) fn spark(values:&[i64],said:&str)->String {
    if values.len()<2 {return String::new();}
    // A long course is read at even steps, always with its last value.
    let step=values.len().div_ceil(48);
    let mut read:Vec<i64>=values.iter().copied().step_by(step).collect();
    if (values.len()-1)%step!=0 {read.push(values[values.len()-1]);}
    let (low,high)=read.iter().fold((i64::MAX,i64::MIN),|(low,high),value|(low.min(*value),high.max(*value)));
    let last=i64::try_from(read.len()-1).expect("values fit");
    let at=|index:usize,value:i64|(2+mul_div(i64::try_from(index).expect("values fit"),56,last),if high==low {7} else {2+mul_div(high-value,10,high-low)});
    let points=read.iter().enumerate().map(|(index,value)|{let (x,y)=at(index,*value);format!("{x},{y}")}).collect::<Vec<_>>().join(" ");
    let (x,y)=at(read.len()-1,read[read.len()-1]);
    format!("<svg class=\"spark-line\" viewBox=\"0 0 60 14\" role=\"img\"><title>{}</title><polyline points=\"{points}\"/><circle cx=\"{x}\" cy=\"{y}\" r=\"1.75\"/></svg>",escape(said))
}

/// Marks that share a day sit in rows: the first on the lane's middle line, the rest above and below it by turns.
fn stacked(count:usize,rows:usize)->i64 {
    let slot=i64::try_from(count%rows).expect("rows fit");
    if slot%2==1 {-(slot+1)/2} else {slot/2}
}

impl Ctx<'_> {
    pub(super) fn world_timeline(&self)->&WorldTimeline {self.timeline.get_or_init(||timeline::world_timeline(&self.saved.world,&self.saved.content))}
    pub(super) fn stays(&self,player:PlayerId)->&[Stay] {&self.stays.get_or_init(||timeline::stays(&self.saved.world,&self.saved.content))[player.index()]}

    /// A link drawn as a mark: it opens `target` and is named by its entry. `kind` and `attrs` style it.
    fn mark(&self,target:Ref,kind:&str,attrs:&str,shape:&str)->String {
        let key=self.key(target);
        format!("<a class=\"tl-mark\" data-ref=\"{key}\" data-kind=\"{kind}\"{attrs}>{shape}</a>")
    }
    /// A kept fight as a mark tinted by how it came out.
    fn fight_mark(&self,fight:Ref,shape:&str)->String {
        let Ref::Fight(id)=fight else {unreachable!("only a fight is marked as one")};
        self.mark(fight,"battle",&format!(" data-result=\"{}\"",super::fight::result_name(self.fight(id).result).1),shape)
    }
    /// A faint line down a lane at each floor's fall, so every lane shows where the climb turned.
    fn guides(&self,scale:&Scale,height:i64)->String {
        let falls:String=self.world_timeline().floors.iter().filter_map(|floor|floor.cleared).map(|at|format!("M{} 0V{height}",scale.x(at))).collect();
        if falls.is_empty() {String::new()} else {format!("<path class=\"tl-guide\" d=\"{falls}\"/>")}
    }

    /// The same for a lane of the world's own timeline, where the stretch this tab tells is
    /// also set on a faint ground, so what came before it reads as before. A person's
    /// lifeline has no such ground: their sheet is the same in every tab that can share it.
    fn world_guides(&self,scale:&Scale,height:i64)->String {
        let stretch=self.since.map_or(String::new(),|since|{let from=scale.x(since);format!("<rect class=\"tl-stretch\" x=\"{from}\" y=\"0\" width=\"{}\" height=\"{height}\"/>",(scale.width-from).max(1))});
        format!("{stretch}{}",self.guides(scale,height))
    }

    /// The run's days under the masthead: the floors, the living, the dead, the raids, and
    /// the kept fights and notable works, each in a lane of its own on one scale of days.
    pub(super) fn timeline_figure(&self,anchor:&str)->String {
        let saved=self.saved;let world=&saved.world;let told=self.world_timeline();
        let scale=Scale::new(told.end,WORLD_WIDTH);let days=told.end.day();
        let name=|id:PlayerId|a2_analysis::history::player_name(world,&saved.content,id).to_owned();
        let place=|id:LocationId|self.label(Ref::Location(id));
        let mut out=format!("<figure id=\"{anchor}\" class=\"timeline\" aria-label=\"Timeline\">");

        // Floors: a bar for as long as each stood open, and a mark for each turn of its climb.
        let mut body=self.world_guides(&scale,i64::try_from(told.floors.len()).expect("floors fit")*28);let mut said=Vec::new();
        for (row,floor) in told.floors.iter().enumerate() {
            let top=i64::try_from(row).expect("floors fit")*28;
            let (from,to)=(scale.x(floor.opened),scale.x(floor.cleared.unwrap_or(told.end)));
            let state=match floor.cleared {Some(at)=>format!("fell day {}",at.day()),None=>"standing".into()};
            let label=format!("Floor {} · opened day {} · {state}",floor.floor,floor.opened.day());
            let (x,anchor)=if from>scale.width-170 {(scale.width,"end")} else {(from,"start")};
            write!(body,"<text x=\"{x}\" y=\"{}\" text-anchor=\"{anchor}\">{label}</text><rect class=\"tl-floor\"{} x=\"{from}\" y=\"{}\" width=\"{}\" height=\"8\" rx=\"4\"/>",top+10,if floor.cleared.is_none() {" data-open"} else {""},top+15,(to-from).max(2)).expect("string write");
            if let Some((at,Some(by)))=floor.reached {
                write!(body,"<circle class=\"tl-reached\" cx=\"{}\" cy=\"{}\" r=\"3.5\"><title>Day {} · {} was the first to stand on floor {}</title></circle>",scale.x(at),top+19,at.day(),escape(&name(by)),floor.floor).expect("string write");
            }
            for (boss,at) in &floor.field_bosses {
                let x=scale.x(*at);
                body.push_str(&self.mark(Ref::Boss(*boss),"boss","",&format!("<path class=\"tl-boss\" d=\"M{} {}l4-8l4 8z\"/>",x-4,top+23)));
            }
            if let (Some(boss),Some(_))=(floor.boss,floor.cleared) {
                // The fall opens the fight that won it where the run kept it, and the boss's own sheet otherwise.
                let clear=a2_analysis::floors::clears(world,&saved.content).into_iter().find(|clear|clear.boss==boss);
                let shape=format!("<circle class=\"tl-boss\" cx=\"{to}\" cy=\"{}\" r=\"5\"/>",top+19);
                body.push_str(&match clear.and_then(|clear|self.fight_of(clear.event)) {Some(fight)=>self.fight_mark(fight,&shape),None=>self.mark(Ref::Boss(boss),"boss","",&shape)});
            }
            said.push(label);
        }
        out.push_str(&lane("","Floors","",&scale,i64::try_from(told.floors.len()).expect("floors fit")*28,&said.join("; "),&body));

        // Every lane under the floors is drawn over the stretch this tab tells and no more, so
        // that a late floor of a long run is not a sliver at the right of each.
        let from=self.since.unwrap_or(SimTime(0));
        let scale=Scale::between(from,told.end,WORLD_WIDTH);
        // The dead before the stretch began are counted and not drawn.
        let before=told.deaths.iter().filter(|death|death.time<=from).count();
        // The living: a line that steps down at each death.
        let (people,dead)=(told.people,told.deaths.len());
        let height=34;let fall=i64::try_from(dead).expect("deaths fit").max(1);
        let y=|gone:usize|6+mul_div(i64::try_from(gone).expect("deaths fit"),height-12,fall);
        let mut line=format!("M0 {}",y(before));
        for (index,death) in told.deaths.iter().enumerate().skip(before) {write!(line,"H{}V{}",scale.x(death.time),y(index+1)).expect("string write");}
        write!(line,"H{}",scale.width).expect("string write");
        let said=format!("{} alive on day {}, {} on day {days}",told.living_after(before),from.day(),told.living_after(dead));
        let mut body=format!("{}<path class=\"tl-living\" d=\"{line}\"/><text x=\"0\" y=\"{}\">{}</text>",self.guides(&scale,height),y(before)+13,told.living_after(before));
        if dead>0 {write!(body,"<text x=\"{}\" y=\"{}\" text-anchor=\"end\">{}</text>",scale.width,y(dead)-5,told.living_after(dead)).expect("string write");}
        out.push_str(&plain_lane("","Alive",&format!("{} of {people}",told.living_after(dead)),&scale,height,&said,&body));

        // Deaths: one square for each, stacked by the day it fell on.
        if dead>before {
            let mut by_day=BTreeMap::<u32,Vec<PlayerId>>::new();
            for death in told.deaths.iter().skip(before) {by_day.entry(death.time.day()).or_default().push(death.player);}
            let most=by_day.values().map(Vec::len).max().expect("someone died");
            let height=i64::try_from(most).expect("deaths fit")*5+1;
            let mut body=self.guides(&scale,height);
            for (day,fallen) in &by_day {
                let x=(scale.midday(*day)-2).clamp(0,scale.width-4);
                for (index,player) in fallen.iter().enumerate() {
                    body.push_str(&self.mark(Ref::Death(*player),"death","",&format!("<rect class=\"tl-death\" x=\"{x}\" y=\"{}\" width=\"4\" height=\"4\"/>",height-5*(i64::try_from(index).expect("deaths fit")+1))));
                }
            }
            let (worst_day,worst)=by_day.iter().min_by_key(|(day,fallen)|(std::cmp::Reverse(fallen.len()),**day)).expect("someone died");
            let dead=dead-before;
            out.push_str(&lane("","Deaths",&dead.to_string(),&scale,height,&format!("{dead} deaths on {} days; the most on one day was {} on day {worst_day}",by_day.len(),worst.len()),&body));
        }

        // Raids: every call as a tick, every muster as a ring, every time a company went in as a mark that opens the outing it went in on, or the fight.
        // What happened in the minute the stretch began belongs to the floor before: its fall.
        let within=|time:SimTime|from.0==0||time>from;
        let raids:Vec<_>=told.raids.iter().filter(|mark|within(mark.time)).collect();
        if !raids.is_empty() {
            let count=|step|raids.iter().filter(|mark|mark.step==step).count();
            let (called,mustered,fought)=(count(RaidStep::Called),count(RaidStep::Mustered),count(RaidStep::Fought));
            let height=20;let mut body=self.guides(&scale,height);let mut calls=String::new();
            for mark in raids.iter().copied() {
                let x=scale.x(mark.time);
                match mark.step {
                    RaidStep::Called=>write!(calls,"M{x} 6v8").expect("string write"),
                    RaidStep::Mustered=>write!(body,"<circle class=\"tl-muster\" cx=\"{x}\" cy=\"10\" r=\"4\"><title>Day {} · a company of {} mustered at {} under {}</title></circle>",mark.time.day(),mark.company,escape(&place(mark.location)),escape(&name(mark.leader))).expect("string write"),
                    RaidStep::Fought=>{
                        let shape=format!("<path class=\"tl-fought\" d=\"M{x} 4l6 6l-6 6l-6-6z\"/>");
                        // The outing tells the raid whole and opens its fight; where the run no longer holds it the mark opens the fight itself.
                        match (world.expedition_of_event(mark.event),self.fight_of(mark.event)) {
                            (Some(outing),_)=>body.push_str(&self.mark(Ref::Expedition(outing.id),"expedition",&format!(" data-result=\"{}\"",self.expedition_result(outing.id)),&shape)),
                            (None,Some(fight))=>body.push_str(&self.fight_mark(fight,&shape)),
                            (None,None)=>write!(body,"{shape}").expect("string write"),
                        }
                    },
                }
            }
            if !calls.is_empty() {body=format!("<path class=\"tl-call\" d=\"{calls}\"><title>{called} calls to a raid</title></path>{body}");}
            out.push_str(&lane("","Raids",&format!("{mustered} mustered · {fought} fought"),&scale,height,&format!("{called} called, {mustered} mustered, {fought} fought"),&body));
        }

        // Kept fights and the notable works, each a mark where it happened.
        let rows=3;let pitch=9;let height=i64::try_from(rows).expect("rows fit")*pitch+1;
        let row_y=|seen:&mut HashMap<u32,usize>,day:u32|{let count=seen.entry(day).or_default();let y=height/2+stacked(*count,rows)*pitch;*count+=1;y};
        let fights:Vec<_>=world.fights.iter().filter(|fight|within(fight.time)).collect();
        if !fights.is_empty() {
            let mut body=self.guides(&scale,height);let mut seen=HashMap::new();
            for fight in fights.iter().copied() {
                let (x,y)=(scale.x(fight.time),row_y(&mut seen,fight.time.day()));
                body.push_str(&self.fight_mark(Ref::Fight(fight.id),&format!("<circle class=\"tl-fight\" cx=\"{x}\" cy=\"{y}\" r=\"4\"/>")));
            }
            let said=if before>0||from.0>0 {format!("{} kept fights in this stretch",fights.len())} else {format!("{} fights kept of {} fought",fights.len(),world.fight_count)};
            out.push_str(&lane("","Kept fights",&if from.0>0 {fights.len().to_string()} else {format!("{} of {}",fights.len(),grouped(u64::from(world.fight_count)))},&scale,height,&said,&body));
        }
        let works:Vec<_>=self.listed_works().into_iter().filter(|(_,time)|within(*time)).collect();
        if !works.is_empty() {
            let mut body=self.guides(&scale,height);let mut seen=HashMap::new();
            for (work,time) in &works {
                let (x,y)=(scale.x(*time),row_y(&mut seen,time.day()));
                body.push_str(&self.mark(Ref::Work(*work),"work","",&format!("<path class=\"tl-work\" d=\"M{x} {}l4 4l-4 4l-4-4z\"/>",y-4)));
            }
            out.push_str(&lane("","Notable works",&works.len().to_string(),&scale,height,&format!("{} notable works",works.len()),&body));
        }
        out.push_str(&axis(&scale,days));
        write!(out,"<figcaption class=\"note\">{} A square is one death, a dot a kept fight tinted by how it came out, a diamond a notable work; a ring is a raid mustered and each tick before it a call that mustered nobody. Hover names a mark and a click opens it.</figcaption></figure>",if from.0>0 {format!("The floors run across the whole history, with the stretch this tab tells shaded; every lane under them is that stretch alone, from day {}.",from.day())} else {"Every lane runs from the first day to this history's moment.".to_owned()}).expect("string write");
        out
    }

    /// One life on the scale of the run: where it was spent as bands tinted by the kind of
    /// ground, level and purse as two lines, a bar for each state held, and a marker for
    /// each line of the life story, which carries the same number as its line.
    pub(super) fn lifeline(&self,id:PlayerId,lines:&[BiographyLine])->String {
        let saved=self.saved;let world=&saved.world;let player=&world.players[id.index()];
        let scale=Scale::new(world.time,LIFE_WIDTH);let stays=self.stays(id);
        let end=match player.life {Life::Dead {at,..}=>at,Life::Alive=>world.time};
        let mut out=String::from("<div class=\"timeline life\">");

        // Where: each half day belongs to the place most of it was spent in.
        let mut places=BTreeMap::<LocationId,(String,u32,u32)>::new();
        for stay in stays {let entry=places.entry(stay.place).or_default();entry.1+=stay.minutes();entry.2+=1;}
        let columns=end.0.div_ceil(BAND_MINUTES).max(1);
        let mut at=0;let mut run:Option<(LocationId,u32)>=None;
        let close=|run:Option<(LocationId,u32)>,until:u32,places:&mut BTreeMap<LocationId,(String,u32,u32)>|{
            if let Some((place,from))=run {
                let (x0,x1)=(scale.x(SimTime(from*BAND_MINUTES)),scale.x(SimTime((until*BAND_MINUTES).min(end.0))));
                write!(places.get_mut(&place).expect("a stay's place").0,"M{x0} 7h{}",(x1-x0).max(1)).expect("string write");
            }
        };
        for column in 0..columns {
            let (from,to)=(column*BAND_MINUTES,((column+1)*BAND_MINUTES).min(end.0));
            while stays[at].to.0<=from&&at+1<stays.len() {at+=1;}
            // The stay that covers the most of this column; the earlier of equals.
            let mut best=(stays[at].place,0);let mut look=at;
            while look<stays.len()&&stays[look].from.0<to {
                let covered=stays[look].to.0.min(to).saturating_sub(stays[look].from.0.max(from));
                if covered>best.1 {best=(stays[look].place,covered);}
                look+=1;
            }
            if run.map(|(place,_)|place)!=Some(best.0) {close(run,column,&mut places);run=Some((best.0,column));}
        }
        close(run,columns,&mut places);
        let mut body=self.guides(&scale,14);
        for (place,(path,minutes,times)) in &places {
            // A place passed through in less than half a day leaves no band, and is still counted in the figures.
            if path.is_empty() {continue;}
            let note=format!("{} here over {}",span_said(*minutes),if *times==1 {"one stay".to_owned()} else {format!("{times} stays")});
            body.push_str(&self.mark(Ref::Location(*place),"location",&format!(" data-ground=\"{}\" data-note=\"{}\"",ground(saved.content.locations[place.index()].kind),escape(&note)),&format!("<path class=\"tl-band\" d=\"{path}\"/>")));
        }
        if let Life::Dead {at,..}=player.life {write!(body,"<path class=\"tl-died\" d=\"M{} 0v14\"><title>Died day {}</title></path>",scale.x(at).min(scale.width-1),at.day()).expect("string write");}
        out.push_str(&lane("","Where",&super::works::plural(i64::try_from(places.len()).expect("places fit"),"place","places"),&scale,14,&format!("Where {} was, day by day",self.label(Ref::Player(id))),&body));

        // Level and purse: one small line each, on its own scale, with where it began and stands.
        let marks=&player.days;
        let line=|value:&dyn Fn(&DayMark)->i64,height:i64|{
            let (low,high)=marks.iter().map(value).fold((i64::MAX,i64::MIN),|(low,high),value|(low.min(value),high.max(value)));
            let y=|value:i64|if high==low {height/2} else {2+mul_div(high-value,height-4,high-low)};
            let mut path=String::new();
            for (index,mark) in marks.iter().enumerate() {
                let x=scale.x(day_start(u32::from(mark.day)));
                if index==0 {write!(path,"M{x} {}",y(value(mark))).expect("string write");} else {write!(path,"H{x}V{}",y(value(mark))).expect("string write");}
            }
            write!(path,"H{}",scale.x(end)).expect("string write");path
        };
        if let (Some(first),Some(last))=(marks.first(),marks.last()) {
            let level=|mark:&DayMark|i64::from(mark.level);let purse=|mark:&DayMark|i64::from(mark.wallet);
            let said=format!("Level {} on day {}, {} on day {}",first.level,first.day,last.level,last.day);
            out.push_str(&plain_lane("","Level",&format!("{} → {}",first.level,last.level),&scale,18,&said,&format!("{}<path class=\"tl-line\" d=\"{}\"/>",self.guides(&scale,18),line(&level,18))));
            let most=marks.iter().map(|mark|mark.wallet).max().expect("a mark");
            let said=format!("{} col on day {}, {} on day {}; the most was {}",grouped(u64::from(first.wallet)),first.day,grouped(u64::from(last.wallet)),last.day,grouped(u64::from(most)));
            out.push_str(&plain_lane("","Purse",&format!("{} col",grouped(u64::from(last.wallet))),&scale,18,&said,&format!("{}<path class=\"tl-line\" d=\"{}\"/>",self.guides(&scale,18),line(&purse,18))));
        }

        // What they held: a bar through each stretch of days a state lasted.
        for (state,name) in [(DayMark::HOUSED,"Housed"),(DayMark::WOUNDED,"Wounded"),(DayMark::INFECTED,"Infected"),(DayMark::STRAINED,"Nerve broken"),(DayMark::DRUNK,"Drunk")] {
            let spells=timeline::spells(marks,state);
            if spells.is_empty() {continue;}
            let days:u32=spells.iter().map(|(from,to)|to-from+1).sum();
            let path:String=spells.iter().map(|(from,to)|{let (x0,x1)=(scale.x(day_start(*from)),scale.x(day_start(to+1).min(end)));format!("M{x0} 3h{}",(x1-x0).max(2))}).collect();
            let said=format!("{name} on {days} day{}: {}",if days==1 {""} else {"s"},spells.iter().map(|(from,to)|if from==to {format!("day {from}")} else {format!("days {from}–{to}")}).collect::<Vec<_>>().join(", "));
            out.push_str(&plain_lane(" tl-held",name,&format!("{days} d"),&scale,6,&said,&format!("<path class=\"tl-spell\" d=\"{path}\"/>")));
        }

        // The life story: a row for each line in the order the story tells them, with a
        // marker where the line begins and a rule through the days it spans.
        if !lines.is_empty() {
            let height=i64::try_from(lines.len()).expect("lines fit")*STORY_PITCH+2;
            let mut body=self.guides(&scale,height);
            for (index,line) in lines.iter().enumerate() {
                let (x0,x1)=(scale.x(line.from),scale.x(line.to));
                let y=i64::try_from(index).expect("lines fit")*STORY_PITCH+STORY_PITCH/2+1;
                let days=if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())};
                // The whole row answers the pointer, so a line can be found from anywhere along it.
                // Its title is its days alone: the line itself is told once, in the story below.
                write!(body,"<a class=\"tl-told\" href=\"#told-{index}\" data-told=\"{index}\"><title>{days}</title><path class=\"tl-row\" d=\"M0 {y}H{}\"/>{}<circle cx=\"{x0}\" cy=\"{y}\" r=\"3\"/></a>",scale.width,if x1-x0>=3 {format!("<path d=\"M{x0} {y}H{x1}\"/>")} else {String::new()}).expect("string write");
            }
            out.push_str(&lane("","Story",&super::works::plural(i64::try_from(lines.len()).expect("lines fit"),"line","lines"),&scale,height,"The lines of the life story, each where it happened",&body));
        }
        out.push_str(&axis(&scale,world.time.day()));

        // What the drawing shows, in figures: the longest stay, a level that stopped rising,
        // and the longest stretch of days no line of the story covers.
        let mut notes=Vec::new();
        if let Some(stay)=timeline::longest(stays) {
            notes.push(format!("Longest in one place: {} in {}, {}.",span_said(stay.minutes()),self.mention(Ref::Location(stay.place)),if stay.from.day()==stay.to.day() {format!("day {}",stay.from.day())} else {format!("days {}–{}",stay.from.day(),stay.to.day())}));
        }
        if let Some(reached)=marks.iter().find(|mark|mark.level==player.body.level)&&player.body.level>1&&end.day()-u32::from(reached.day)>=QUIET_DAYS {
            notes.push(format!("Level {} since day {}: {} days without another.",player.body.level,reached.day,end.day()-u32::from(reached.day)));
        }
        let mut spans:Vec<(u32,u32)>=lines.iter().map(|line|(line.from.day(),line.to.day())).collect();
        spans.sort_unstable();
        let (mut covered,mut silent)=(0,(0,0));
        for (from,to) in spans.into_iter().chain(std::iter::once((end.day(),end.day()))) {
            if from>covered&&from-covered>silent.1-silent.0 {silent=(covered,from);}
            covered=covered.max(to);
        }
        if silent.1-silent.0>=QUIET_DAYS {notes.push(format!("Nothing is told of days {}–{}: {} days.",silent.0,silent.1,silent.1-silent.0));}
        if !notes.is_empty() {write!(out,"<p class=\"note\">{}</p>",notes.join(" ")).expect("string write");}
        out.push_str("</div>");
        out
    }
}
