//! Time made visible: the run's days as lanes under the masthead, and one life's days on
//! its sheet. Both are rows of small inline drawings on one scale, from the first minute
//! to the history's moment, so that a floor's fall, a death and a month in one town sit
//! where they happened. A mark that stands for something with a sheet is a link to it and
//! is named by the page's own tooltip; every other mark carries its figures as a title.
use minijinja::{context,Value};
use super::assets::html;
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

/// The days along the foot of a timeline, for a template to draw: where the ticks fall and which days are numbered.
pub(super) fn axis(scale:&Scale,days:u32)->Value {
    let first=scale.first_day();
    let step:u32=match days-first {0..=20=>2,21..=60=>5,61..=150=>10,_=>30};
    let mut ticks=String::new();let mut labels=Vec::new();
    // The last day is always said; a tick whose number would sit under it gives way.
    let last=days%step!=0;
    // Ticks fall on the same days whatever stretch is drawn: the multiples of the step.
    for day in (first.div_ceil(step)*step..=days).step_by(step as usize) {
        let x=scale.x(day_start(day));
        write!(ticks,"M{x} 0v4").expect("string write");
        if last&&scale.width-x<34 {continue;}
        labels.push(context! {x,day,anchor=>if x<8 {"start"} else if x>scale.width-8 {"end"} else {"middle"}});
    }
    if last {labels.push(context! {x=>scale.width,day=>days,anchor=>"end"});}
    context! {first,last=>days,width=>scale.width,ticks,labels}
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

    /// What a mark opens, for a template to draw as a link: an entry by its key, styled by its kind.
    fn opens(&self,target:Ref,kind:&str)->(String,String,&'static str) {(self.key(target),kind.to_owned(),"")}
    /// A kept fight as what its mark opens, tinted by how it came out.
    fn opens_fight(&self,fight:Ref)->(String,String,&'static str) {
        let Ref::Fight(id)=fight else {unreachable!("only a fight is marked as one")};
        (self.key(fight),"battle".to_owned(),super::fight::result_name(self.fight(id).result).1)
    }
    /// A faint line down a lane at each floor's fall, so every lane shows where the climb turned.
    fn guides(&self,scale:&Scale,height:i64)->String {
        self.world_timeline().floors.iter().filter_map(|floor|floor.cleared).map(|at|format!("M{} 0V{height}",scale.x(at))).collect()
    }

    /// The run's days under the masthead: the floors, the living, the dead, the raids, and
    /// the kept fights and notable works, each in a lane of its own on one scale of days.
    pub(super) fn timeline_figure(&self,anchor:&str)->String {
        let saved=self.saved;let world=&saved.world;let told=self.world_timeline();
        let scale=Scale::new(told.end,WORLD_WIDTH);let days=told.end.day();
        let name=|id:PlayerId|a2_analysis::history::player_name(world,&saved.content,id).to_owned();
        let place=|id:LocationId|self.label(Ref::Location(id));
        let link=|(key,kind,result):(String,String,&'static str)|context! {key,kind,result};

        // Floors: a bar for as long as each stood open, and a mark for each turn of its climb.
        let floors_height=i64::try_from(told.floors.len()).expect("floors fit")*28;let mut said=Vec::new();
        let rows:Vec<_>=told.floors.iter().enumerate().map(|(row,floor)| {
            let (from,to)=(scale.x(floor.opened),scale.x(floor.cleared.unwrap_or(told.end)));
            let state=match floor.cleared {Some(at)=>format!("fell day {}",at.day()),None=>"standing".into()};
            let label=format!("Floor {} · opened day {} · {state}",floor.floor,floor.opened.day());
            let (label_x,anchor)=if from>scale.width-170 {(scale.width,"end")} else {(from,"start")};
            said.push(label.clone());
            // The fall opens the fight that won it where the run kept it, and the boss's own sheet otherwise.
            let fall=floor.boss.zip(floor.cleared).map(|(boss,_)| {
                let clear=a2_analysis::floors::clears(world,&saved.content).into_iter().find(|clear|clear.boss==boss);
                link(match clear.and_then(|clear|self.fight_of(clear.event)) {Some(fight)=>self.opens_fight(fight),None=>self.opens(Ref::Boss(boss),"boss")})
            });
            context! {
                top=>i64::try_from(row).expect("floors fit")*28,label,label_x,anchor,open=>floor.cleared.is_none(),from,to,wide=>(to-from).max(2),fall,
                reached=>match floor.reached {Some((at,Some(by)))=>Some(context! {x=>scale.x(at),said=>format!("Day {} · {} was the first to stand on floor {}",at.day(),name(by),floor.floor)}),_=>None},
                field_bosses=>floor.field_bosses.iter().map(|(boss,at)|{let (key,kind,result)=self.opens(Ref::Boss(*boss),"boss");context! {key,kind,result,x=>scale.x(*at)}}).collect::<Vec<_>>(),
            }
        }).collect();
        // The stretch this tab tells is set on a faint ground, so what came before it reads as before.
        let floors=context! {height=>floors_height,said=>said.join("; "),rows,falls=>self.guides(&scale,floors_height),
            stretch=>self.since.map(|since|{let from=scale.x(since);context! {x=>from,width=>(scale.width-from).max(1)}})};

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
        let alive=context! {
            figure=>format!("{} of {people}",told.living_after(dead)),height,line,
            said=>format!("{} alive on day {}, {} on day {days}",told.living_after(before),from.day(),told.living_after(dead)),
            first=>told.living_after(before),first_y=>y(before)+13,last=>(dead>0).then(||told.living_after(dead)),last_y=>y(dead)-5,
        };

        // Deaths: one square for each, stacked by the day it fell on.
        let deaths=(dead>before).then(|| {
            let mut by_day=BTreeMap::<u32,Vec<PlayerId>>::new();
            for death in told.deaths.iter().skip(before) {by_day.entry(death.time.day()).or_default().push(death.player);}
            let most=by_day.values().map(Vec::len).max().expect("someone died");
            let height=i64::try_from(most).expect("deaths fit")*5+1;
            let marks:Vec<_>=by_day.iter().flat_map(|(day,fallen)| {
                let x=(scale.midday(*day)-2).clamp(0,scale.width-4);
                fallen.iter().enumerate().map(move |(index,player)|(x,height-5*(i64::try_from(index).expect("deaths fit")+1),*player))
            }).map(|(x,y,player)|{let (key,kind,result)=self.opens(Ref::Death(player),"death");context! {key,kind,result,x,y}}).collect();
            let (worst_day,worst)=by_day.iter().min_by_key(|(day,fallen)|(std::cmp::Reverse(fallen.len()),**day)).expect("someone died");
            let dead=dead-before;
            context! {figure=>dead,height,marks,falls=>self.guides(&scale,height),said=>format!("{dead} deaths on {} days; the most on one day was {} on day {worst_day}",by_day.len(),worst.len())}
        });

        // Raids: every call as a tick, every muster as a ring, every time a company went in as a mark that opens the outing it went in on, or the fight.
        // What happened in the minute the stretch began belongs to the floor before: its fall.
        let within=|time:SimTime|from.0==0||time>from;
        let raided:Vec<_>=told.raids.iter().filter(|mark|within(mark.time)).collect();
        let raids=(!raided.is_empty()).then(|| {
            let count=|step|raided.iter().filter(|mark|mark.step==step).count();
            let (called,mustered,fought)=(count(RaidStep::Called),count(RaidStep::Mustered),count(RaidStep::Fought));
            let mut calls=String::new();let mut marks=Vec::new();
            for mark in raided.iter().copied() {
                let x=scale.x(mark.time);
                match mark.step {
                    RaidStep::Called=>write!(calls,"M{x} 6v8").expect("string write"),
                    RaidStep::Mustered=>marks.push(context! {step=>"mustered",x,said=>format!("Day {} · a company of {} mustered at {} under {}",mark.time.day(),mark.company,place(mark.location),name(mark.leader))}),
                    // The outing tells the raid whole and opens its fight; where the run no longer holds it the mark opens the fight itself.
                    RaidStep::Fought=>marks.push(match (world.expedition_of_event(mark.event),self.fight_of(mark.event)) {
                        (Some(outing),_)=>context! {step=>"fought",x,key=>self.key(Ref::Expedition(outing.id)),kind=>"expedition",result=>self.expedition_result(outing.id)},
                        (None,Some(fight))=>{let (key,kind,result)=self.opens_fight(fight);context! {step=>"fought",x,key,kind,result}},
                        (None,None)=>context! {step=>"fought",x,key=>"",kind=>"",result=>""},
                    }),
                }
            }
            context! {figure=>format!("{mustered} mustered · {fought} fought"),said=>format!("{called} called, {mustered} mustered, {fought} fought"),calls,called,marks,falls=>self.guides(&scale,20)}
        });

        // Kept fights and the notable works, each a mark where it happened.
        let rows=3;let pitch=9;let height=i64::try_from(rows).expect("rows fit")*pitch+1;
        let row_y=|seen:&mut HashMap<u32,usize>,day:u32|{let count=seen.entry(day).or_default();let y=height/2+stacked(*count,rows)*pitch;*count+=1;y};
        let kept:Vec<_>=world.fights.iter().filter(|fight|within(fight.time)).collect();
        let fights=(!kept.is_empty()).then(|| {
            let mut seen=HashMap::new();
            let marks:Vec<_>=kept.iter().map(|fight|{let (key,kind,result)=self.opens_fight(Ref::Fight(fight.id));context! {key,kind,result,x=>scale.x(fight.time),y=>row_y(&mut seen,fight.time.day())}}).collect();
            context! {
                height,marks,falls=>self.guides(&scale,height),
                figure=>if from.0>0 {kept.len().to_string()} else {format!("{} of {}",kept.len(),grouped(u64::from(world.fight_count)))},
                said=>if before>0||from.0>0 {format!("{} kept fights in this stretch",kept.len())} else {format!("{} fights kept of {} fought",kept.len(),world.fight_count)},
            }
        });
        let listed:Vec<_>=self.listed_works().into_iter().filter(|(_,time)|within(*time)).collect();
        let works=(!listed.is_empty()).then(|| {
            let mut seen=HashMap::new();
            let marks:Vec<_>=listed.iter().map(|(work,time)|{let (key,kind,result)=self.opens(Ref::Work(*work),"work");context! {key,kind,result,x=>scale.x(*time),y=>row_y(&mut seen,time.day())}}).collect();
            context! {height,marks,falls=>self.guides(&scale,height),figure=>listed.len(),said=>format!("{} notable works",listed.len())}
        });
        self.assets.render("timeline.html",context! {anchor,width=>WORLD_WIDTH,floors,falls=>self.guides(&scale,34),alive,deaths,raids,fights,works,days=>axis(&scale,days),since=>(from.0>0).then(||from.day())})
    }

    /// One life on the scale of the run: where it was spent as bands tinted by the kind of
    /// ground, level and purse as two lines, a bar for each state held, and a marker for
    /// each line of the life story, which carries the same number as its line.
    pub(super) fn lifeline(&self,id:PlayerId,lines:&[BiographyLine])->String {
        let saved=self.saved;let world=&saved.world;let player=&world.players[id.index()];
        let scale=Scale::new(world.time,LIFE_WIDTH);let stays=self.stays(id);
        let end=match player.life {Life::Dead {at,..}=>at,Life::Alive=>world.time};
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
        // A place passed through in less than half a day leaves no band, and is still counted in the figures.
        let bands:Vec<_>=places.iter().filter(|(_,(path,..))|!path.is_empty()).map(|(place,(path,minutes,times))|context! {
            key=>self.key(Ref::Location(*place)),ground=>ground(saved.content.locations[place.index()].kind),path,
            note=>format!("{} here over {}",span_said(*minutes),if *times==1 {"one stay".to_owned()} else {format!("{times} stays")}),
        }).collect();
        let where_=context! {
            figure=>super::works::plural(i64::try_from(places.len()).expect("places fit"),"place","places"),said=>format!("Where {} was, day by day",self.label(Ref::Player(id))),bands,
            died=>match player.life {Life::Dead {at,..}=>Some(context! {x=>scale.x(at).min(scale.width-1),day=>at.day()}),Life::Alive=>None},
        };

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
        let mut courses=Vec::new();
        if let (Some(first),Some(last))=(marks.first(),marks.last()) {
            let level=|mark:&DayMark|i64::from(mark.level);let purse=|mark:&DayMark|i64::from(mark.wallet);
            courses.push(context! {name=>"Level",figure=>format!("{} → {}",first.level,last.level),path=>line(&level,18),said=>format!("Level {} on day {}, {} on day {}",first.level,first.day,last.level,last.day)});
            let most=marks.iter().map(|mark|mark.wallet).max().expect("a mark");
            courses.push(context! {name=>"Purse",figure=>format!("{} col",grouped(u64::from(last.wallet))),path=>line(&purse,18),said=>format!("{} col on day {}, {} on day {}; the most was {}",grouped(u64::from(first.wallet)),first.day,grouped(u64::from(last.wallet)),last.day,grouped(u64::from(most)))});
        }

        // What they held: a bar through each stretch of days a state lasted.
        let held:Vec<_>=[(DayMark::HOUSED,"Housed"),(DayMark::WOUNDED,"Wounded"),(DayMark::INFECTED,"Infected"),(DayMark::STRAINED,"Nerve broken"),(DayMark::DRUNK,"Drunk")].into_iter().filter_map(|(state,name)| {
            let spells=timeline::spells(marks,state);
            if spells.is_empty() {return None;}
            let days:u32=spells.iter().map(|(from,to)|to-from+1).sum();
            let path:String=spells.iter().map(|(from,to)|{let (x0,x1)=(scale.x(day_start(*from)),scale.x(day_start(to+1).min(end)));format!("M{x0} 3h{}",(x1-x0).max(2))}).collect();
            Some(context! {name,figure=>format!("{days} d"),path,said=>format!("{name} on {days} day{}: {}",if days==1 {""} else {"s"},spells.iter().map(|(from,to)|if from==to {format!("day {from}")} else {format!("days {from}–{to}")}).collect::<Vec<_>>().join(", "))})
        }).collect();

        // The life story: a row for each line in the order the story tells them.
        let story=(!lines.is_empty()).then(|| {
            let height=i64::try_from(lines.len()).expect("lines fit")*STORY_PITCH+2;
            context! {
                figure=>super::works::plural(i64::try_from(lines.len()).expect("lines fit"),"line","lines"),height,falls=>self.guides(&scale,height),
                lines=>lines.iter().enumerate().map(|(index,line)|context! {
                    from=>scale.x(line.from),to=>scale.x(line.to),y=>i64::try_from(index).expect("lines fit")*STORY_PITCH+STORY_PITCH/2+1,
                    days=>if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())},
                }).collect::<Vec<_>>(),
            }
        });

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
        self.assets.render("lifeline.html",context! {
            width=>LIFE_WIDTH,falls14=>self.guides(&scale,14),falls18=>self.guides(&scale,18),where=>where_,courses,held,story,days=>axis(&scale,world.time.day()),
            notes=>notes.into_iter().map(html).collect::<Vec<_>>(),
        })
    }
}
