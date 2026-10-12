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
use super::works::Shelf;
use super::{grouped,readable};
use super::renown::{deed_words,fame_level};

/// A plot's width in its own units: the page scales the world's to the reading column and
/// a life's to its sheet.
const WORLD_WIDTH:i64=580;
pub(super) const LIFE_WIDTH:i64=470;
/// How many days of nothing a lifeline says in words as well as shows: a week.
const QUIET_DAYS:u32=7;
/// How tall a lifeline's line of level or purse is, and how tall a course that carries dots:
/// the dots need room above and below the line.
const LINE_HEIGHT:i64=18;
const TRACE_HEIGHT:i64=26;
/// How many of the changes in a course a lifeline marks with a dot: the largest.
pub(super) const NOTABLE:usize=3;


/// The first minute of a day.
pub(super) fn day_start(day:u32)->SimTime {SimTime((day*MINUTES_PER_DAY).saturating_sub(T0_MINUTE_OF_DAY))}

/// What the ground of a place is called where a drawing tints by it: safe ground, then
/// each deeper kind of danger.
pub(super) fn ground(kind:LocationKind)->&'static str {
    match kind {LocationKind::Town|LocationKind::Village=>"haven",LocationKind::Field=>"field",LocationKind::Labyrinth=>"labyrinth",LocationKind::Boss=>"boss"}
}

/// A length of time as a lifeline counts it: days to the nearest once there is one, else hours.
pub(super) fn span_said(telling:&a2_content::telling::TellingPack,minutes:u32)->String {
    let days=if minutes<MINUTES_PER_DAY {0} else {(minutes+MINUTES_PER_DAY/2)/MINUTES_PER_DAY};
    match days {0=>super::told::say_counted(telling,"timeline-span-hours",u64::from((minutes/60).max(1)),&[]),days=>super::told::say_counted(telling,"timeline-span-days",u64::from(days),&[])}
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
pub(super) fn spark(assets:&super::Assets,values:&[i64],said:&str)->String {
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
    assets.render_inline("spark-line.html",&[("said",said),("points",&points),("x",&x.to_string()),("y",&y.to_string())])
}

/// Where a value falls in a lane `height` tall, `pad` in from each edge: the highest at the top, and mid-lane where all are one value.
fn lane_y(value:i64,low:i64,high:i64,height:i64,pad:i64)->i64 {if high==low {height/2} else {pad+mul_div(high-value,height-2*pad,high-low)}}

/// A value that changes at moments, as steps: each held until the next, the last to `end`.
fn steps(scale:&Scale,points:impl IntoIterator<Item=(SimTime,i64)>,y:impl Fn(i64)->i64,end:SimTime)->String {
    // A step that lands on the height already held draws nothing, and two steps at one place draw only the second.
    let mut drawn:Vec<(i64,i64)>=Vec::new();
    for (time,value) in points {
        let (x,height)=(scale.x(time),y(value));
        let several=drawn.len()>1;
        match drawn.last_mut() {
            Some(last) if last.0==x&&several => last.1=height,
            _ => drawn.push((x,height)),
        }
    }
    drawn.dedup_by(|later,earlier|later.1==earlier.1);
    let mut path=String::new();
    for (index,(x,height)) in drawn.iter().enumerate() {
        if index==0 {write!(path,"M{x} {height}").expect("string write");} else {write!(path,"H{x}V{height}").expect("string write");}
    }
    write!(path,"H{}",scale.x(end)).expect("string write");path
}

/// One course of a lifeline: a value over the run on a scale between `low` and `high`, with a
/// dot at each moment worth a word, given as when, the value it left, what it says when pointed at, and the
/// key of the event it opens when clicked.
struct Trace {name:&'static str,figure:String,said:String,points:Vec<(SimTime,i64)>,low:i64,high:i64,zero:Option<i64>,dots:Vec<(SimTime,i64,String,Option<String>)>}
fn trace(scale:&Scale,end:SimTime,trace:Trace)->Value {
    let y=|value:i64|lane_y(value,trace.low,trace.high,TRACE_HEIGHT,4);
    context! {
        name=>trace.name,figure=>trace.figure,said=>trace.said,path=>steps(scale,trace.points.iter().copied(),y,end),zero=>trace.zero.map(y),
        dots=>trace.dots.iter().map(|(time,value,said,opens)|context! {x=>scale.x(*time),y=>y(*value),said,opens}).collect::<Vec<_>>(),
    }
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
    /// A faint line down a lane at each floor's fall inside the scale, so every lane shows where the climb turned.
    fn guides(&self,scale:&Scale,height:i64)->String {
        self.world_timeline().floors.iter().filter_map(|floor|floor.cleared).filter(|at|i64::from(at.0)>scale.start).map(|at|format!("M{} 0V{height}",scale.x(at))).collect()
    }

    /// The run's days under the masthead: the floors, the living, the dead, the raids, and
    /// the kept fights and notable works, each in a lane of its own on one scale of days.
    /// A floor's tab draws its own floor and the days it was told in; the world draws the
    /// whole run. Every tab has every lane, so that turning between them changes the
    /// figures and not the shape: a lane with nothing in it says so.
    pub(super) fn timeline_figure(&self,anchor:&str,compact:bool)->String {
        let saved=self.saved;let world=&saved.world;let told=self.world_timeline();
        // Every lane is drawn over the stretch this tab tells and no more, so that a late floor
        // of a long run is not a sliver at the right of each.
        let from=self.since.unwrap_or(SimTime(0));
        let scale=Scale::between(from,told.end,WORLD_WIDTH);let days=told.end.day();
        let name=|id:PlayerId|a2_analysis::history::player_name(world,&saved.content,id).to_owned();
        let place=|id:LocationId|self.label(Ref::Location(id));
        let link=|(key,kind,result):(String,String,&'static str)|context! {key,kind,result};

        // Floors: a bar for as long as each stood open, and a mark for each turn of its climb.
        let told_floors:Vec<_>=told.floors.iter().filter(|floor|self.floor.is_none_or(|told|floor.floor==told)).collect();
        // The front page's strip lays the floors end to end on one row; the full timeline staggers them so each is named in full.
        let floor_rows=if compact {1} else {i64::try_from(told_floors.len()).expect("floors fit")};
        let floors_height=floor_rows*28;let mut said=Vec::new();
        let rows:Vec<_>=told_floors.iter().enumerate().map(|(row,floor)| {
            let (from,to)=(scale.x(floor.opened),scale.x(floor.cleared.unwrap_or(told.end)));
            let state=match floor.cleared {Some(at)=>self.say_plain("timeline-floor-fell",&[("{day}",at.day().to_string())]),None=>self.say_plain("timeline-floor-standing",&[])};
            let label=self.say_plain("timeline-floor-label",&[("{floor}",floor.floor.to_string()),("{opened}",floor.opened.day().to_string()),("{state}",state)]);
            let (label_x,anchor)=if from>scale.width-170 {(scale.width,"end")} else {(from,"start")};
            said.push(label.clone());
            let label=if compact {format!("Floor {}",floor.floor)} else {label};
            // The fall opens the fight that won it where the run kept it, and the boss's own sheet otherwise.
            let fall=floor.boss.zip(floor.cleared).map(|(boss,_)| {
                let clear=a2_analysis::floors::clears(world,&saved.content).into_iter().find(|clear|clear.boss==boss);
                link(match clear.and_then(|clear|self.fight_of(clear.event)) {Some(fight)=>self.opens_fight(fight),None=>self.opens(Ref::Boss(boss),"boss")})
            });
            context! {
                top=>if compact {0} else {i64::try_from(row).expect("floors fit")*28},label,label_x,anchor,open=>floor.cleared.is_none(),from,to,wide=>(to-from).max(2),fall,
                reached=>match floor.reached {Some((at,Some(by)))=>Some(context! {x=>scale.x(at),said=>self.say_plain("timeline-floor-first",&[("{day}",at.day().to_string()),("{who}",name(by)),("{floor}",floor.floor.to_string())])}),_=>None},
                field_bosses=>floor.field_bosses.iter().map(|(boss,at)|{let (key,kind,result)=self.opens(Ref::Boss(*boss),"boss");context! {key,kind,result,x=>scale.x(*at)}}).collect::<Vec<_>>(),
            }
        }).collect();
        let floors=context! {height=>floors_height,said=>said.join("; "),rows,falls=>self.guides(&scale,floors_height)};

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
            said=>self.say_plain("timeline-alive",&[("{first}",told.living_after(before).to_string()),("{from}",from.day().to_string()),("{last}",told.living_after(dead).to_string()),("{to}",days.to_string())]),
            first=>told.living_after(before),first_y=>y(before)+13,last=>(dead>0).then(||told.living_after(dead)),last_y=>y(dead)-5,
        };

        // Deaths: one square for each, stacked by the day it fell on.
        let deaths={
            let mut by_day=BTreeMap::<u32,Vec<PlayerId>>::new();
            for death in told.deaths.iter().skip(before) {by_day.entry(death.time.day()).or_default().push(death.player);}
            let most=by_day.values().map(Vec::len).max().unwrap_or(1);
            let height=i64::try_from(most).expect("deaths fit")*5+1;
            let marks:Vec<_>=by_day.iter().flat_map(|(day,fallen)| {
                let x=(scale.midday(*day)-2).clamp(0,scale.width-4);
                fallen.iter().enumerate().map(move |(index,player)|(x,height-5*(i64::try_from(index).expect("deaths fit")+1),*player))
            }).map(|(x,y,player)|{let (key,kind,result)=self.opens(Ref::Death(player),"death");context! {key,kind,result,x,y}}).collect();
            let dead=dead-before;
            let said=match by_day.iter().min_by_key(|(day,fallen)|(std::cmp::Reverse(fallen.len()),**day)) {
                Some((worst_day,_)) if dead==1=>self.say_plain("timeline-deaths-one",&[("{day}",worst_day.to_string())]),
                Some((worst_day,_)) if by_day.len()==1=>self.say_counted("timeline-deaths-one-day",dead,&[("{day}",worst_day.to_string())]),
                Some((worst_day,worst))=>self.say_counted("timeline-deaths-spread",dead,&[("{days}",by_day.len().to_string()),("{most}",worst.len().to_string()),("{day}",worst_day.to_string())]),
                None=>self.say_plain("timeline-deaths-none",&[]),
            };
            context! {figure=>if compact {String::new()} else {dead.to_string()},height,marks,falls=>self.guides(&scale,height),said}
        };

        // Raids: every call as a tick, every muster as a ring, every time a company went in as a mark that opens the outing it went in on, or the fight.
        // What happened in the minute the stretch began belongs to the floor before: its fall.
        let within=|time:SimTime|from.0==0||time>from;
        let raided:Vec<_>=told.raids.iter().filter(|mark|within(mark.time)).collect();
        let raids={
            let count=|step|raided.iter().filter(|mark|mark.step==step).count();
            let (called,mustered,fought)=(count(RaidStep::Called),count(RaidStep::Mustered),count(RaidStep::Fought));
            let mut calls=String::new();let mut marks=Vec::new();
            for mark in raided.iter().copied() {
                let x=scale.x(mark.time);
                match mark.step {
                    RaidStep::Called=>write!(calls,"M{x} 6v8").expect("string write"),
                    RaidStep::Mustered=>marks.push(context! {step=>"mustered",x,said=>self.say_counted("timeline-mustered",mark.company,&[("{day}",mark.time.day().to_string()),("{place}",place(mark.location)),("{leader}",name(mark.leader))])}),
                    // The outing tells the raid whole and opens its fight; where the run no longer holds it the mark opens the fight itself.
                    RaidStep::Fought=>marks.push(match (world.expedition_of_event(mark.event),self.fight_of(mark.event)) {
                        (Some(outing),_)=>context! {step=>"fought",x,key=>self.key(Ref::Expedition(outing.id)),kind=>"expedition",result=>self.expedition_result(outing.id)},
                        (None,Some(fight))=>{let (key,kind,result)=self.opens_fight(fight);context! {step=>"fought",x,key,kind,result}},
                        (None,None)=>context! {step=>"fought",x,key=>"",kind=>"",result=>""},
                    }),
                }
            }
            context! {figure=>format!("{mustered} mustered · {fought} fought"),said=>self.say_plain("timeline-raids",&[("{called}",called.to_string()),("{mustered}",mustered.to_string()),("{fought}",fought.to_string())]),calls,called,marks,falls=>self.guides(&scale,20)}
        };

        // Kept fights and the notable works, each a mark where it happened.
        let rows=3;let pitch=9;let height=i64::try_from(rows).expect("rows fit")*pitch+1;
        let row_y=|seen:&mut HashMap<u32,usize>,day:u32|{let count=seen.entry(day).or_default();let y=height/2+stacked(*count,rows)*pitch;*count+=1;y};
        let kept:Vec<_>=world.fights.iter().filter(|fight|within(fight.time)&&self.fight_budget().granted.contains(&fight.id)).collect();
        // Of all the fights fought in the stretch: the ones before it are the previous floor's.
        let fought_before=self.before.as_ref().map_or(0,|before|before.fought);
        let fought=u64::from(world.fight_count)-fought_before;
        let fights={
            let mut seen=HashMap::new();
            let marks:Vec<_>=kept.iter().map(|fight|{let (key,kind,result)=self.opens_fight(Ref::Fight(fight.id));context! {key,kind,result,x=>scale.x(fight.time),y=>row_y(&mut seen,fight.time.day())}}).collect();
            context! {
                height,marks,falls=>self.guides(&scale,height),
                figure=>format!("{} of {}",kept.len(),grouped(fought)),
                said=>self.say_counted("timeline-fights-kept",fought,&[("{kept}",kept.len().to_string())]),
            }
        };
        let lane=|shelf:Shelf|{
            let listed:Vec<_>=self.listed_works(shelf).into_iter().filter(|(_,time)|within(*time)).collect();
            let mut seen=HashMap::new();
            let marks:Vec<_>=listed.iter().map(|(work,time)|{let (key,kind,result)=self.opens(Ref::Work(*work),"work");context! {key,kind,result,x=>scale.x(*time),y=>row_y(&mut seen,time.day())}}).collect();
            context! {height,marks,falls=>self.guides(&scale,height),figure=>if compact {String::new()} else {listed.len().to_string()},said=>self.say_counted(match shelf {Shelf::Events=>"timeline-lane-events",Shelf::Works=>"timeline-lane-works"},listed.len(),&[])}
        };
        let (events,works)=(lane(Shelf::Events),lane(Shelf::Works));
        let col=compact.then(||self.col_lane(&scale));
        self.assets.render("timeline.html",context! {anchor,compact,col,width=>WORLD_WIDTH,floors,falls=>self.guides(&scale,34),alive,deaths,raids,fights,events,works,days=>axis(&scale,days),since=>(from.0>0).then(||from.day())})
    }

    /// The col the purses held at each day the run kept, as one line on the strip's own days, with a rule at each round figure
    /// from nothing up to the most the purses held.
    fn col_lane(&self,scale:&Scale)->Value {
        const HEIGHT:i64=64;const PAD:i64=6;
        let held:Vec<(u32,u64)>=self.economy_moments().iter().map(|moment|(moment.minute,moment.economy.held)).collect();
        let most=held.iter().map(|(_,col)|*col).max().unwrap_or(0).max(1);
        // The smallest round step (1, 2 or 5 of a power of ten) that puts the most within three steps.
        let mut step=1u64;
        'step: loop {for round in [1,2,5] {if most.div_ceil(step*round)<=3 {step*=round;break 'step;}}step*=10;}
        let top=most.div_ceil(step)*step;
        let y=|col:u64|HEIGHT-PAD-mul_div(i64::try_from(col).expect("col fits"),HEIGHT-2*PAD,i64::try_from(top).expect("col fits"));
        let mut line=String::new();
        for (at,(minute,col)) in held.iter().enumerate() {write!(line,"{}{} {}",if at==0 {"M"} else {"L"},scale.x(SimTime(*minute)),y(*col)).expect("string write");}
        let last=held.last().copied().unwrap_or((0,0));
        context! {
            height=>HEIGHT,falls=>self.guides(scale,HEIGHT),line,end_x=>scale.x(SimTime(last.0)),end_y=>y(last.1),
            said=>format!("Col in the purses: {} on day {}",grouped(last.1),SimTime(last.0).day()),
            rules=>(0..=top/step).map(|at|context! {y=>y(at*step),col=>grouped(at*step)}).collect::<Vec<_>>(),
        }
    }

    /// A day or a run of days, as a caption names them.
    fn days_said(&self,from:u32,to:u32)->String {
        if from==to {self.say_plain("timeline-day",&[("{day}",from.to_string())])} else {self.say_plain("timeline-days",&[("{from}",from.to_string()),("{to}",to.to_string())])}
    }

    /// One life on the scale of the run: level and purse as two lines, a bar for each state
    /// held, and then the courses of stress, karma and fame, each marked where it moved most.
    pub(super) fn lifeline(&self,id:PlayerId,lines:&[BiographyLine])->String {
        let saved=self.saved;let world=&saved.world;let content=&saved.content;let player=&world.players[id.index()];
        let scale=Scale::new(world.time,LIFE_WIDTH);let stays=self.stays(id);
        let end=match player.life {Life::Dead {at,..}=>at,Life::Alive=>world.time};
        let marks=&player.days;

        // Level and purse: one small line each, on its own scale, with where it began and stands.
        // A day mark is taken as the day begins, so the last one is the morning of the last day;
        // the line closes at the end of the life with what the person holds then, the figures
        // the sheet heads with, or a day's earnings and spending after its mark would go untold.
        let closing=(end,i64::from(player.body.level),i64::from(player.wallet));
        let line=|value:&dyn Fn(&DayMark)->i64,last:i64|{
            let (low,high)=marks.iter().map(value).fold((last,last),|(low,high),value|(low.min(value),high.max(value)));
            steps(&scale,marks.iter().map(|mark|(day_start(u32::from(mark.day)),value(mark))).chain([(closing.0,last)]),|value|lane_y(value,low,high,LINE_HEIGHT,2),end)
        };
        let mut courses=Vec::new();
        if let Some(first)=marks.first() {
            let level=|mark:&DayMark|i64::from(mark.level);let purse=|mark:&DayMark|i64::from(mark.wallet);
            // The end of a life is ruled through its first line.
            let died=match player.life {Life::Dead {at,..}=>Some(context! {x=>scale.x(at).min(scale.width-1),day=>at.day()}),Life::Alive=>None};
            let last_day=end.day().to_string();
            courses.push(context! {name=>"Level",figure=>"",path=>line(&level,closing.1),died,said=>self.say_plain("timeline-level-said",&[("{first}",first.level.to_string()),("{first_day}",first.day.to_string()),("{last}",player.body.level.to_string()),("{last_day}",last_day.clone())])});
            let most=marks.iter().map(|mark|mark.wallet).chain([player.wallet]).max().expect("a closing purse");
            courses.push(context! {name=>"Purse",died=>None::<Value>,figure=>format!("most {} col",grouped(u64::from(most))),path=>line(&purse,closing.2),said=>self.say_plain("timeline-purse-said",&[("{first}",grouped(u64::from(first.wallet))),("{first_day}",first.day.to_string()),("{last}",grouped(u64::from(player.wallet))),("{last_day}",last_day),("{most}",grouped(u64::from(most)))])});
        }

        // What they held: a bar through each stretch of days a state lasted. A nerve broken is last, with the course of stress under it.
        let held:Vec<_>=[(DayMark::HOUSED,"Housed"),(DayMark::WOUNDED,"Wounded"),(DayMark::INFECTED,"Infected"),(DayMark::DRUNK,"Drunk"),(DayMark::STRAINED,"Nerve broken")].into_iter().filter_map(|(state,name)| {
            let spells=timeline::spells(marks,state);
            if spells.is_empty() {return None;}
            let days:u32=spells.iter().map(|(from,to)|to-from+1).sum();
            let path:String=spells.iter().map(|(from,to)|{let (x0,x1)=(scale.x(day_start(*from)),scale.x(day_start(to+1).min(end)));format!("M{x0} 3h{}",(x1-x0).max(2))}).collect();
            Some(context! {name,figure=>format!("{days} d"),path,said=>self.say_counted("timeline-held-said",days,&[("{name}",name.to_owned()),("{spells}",spells.iter().map(|(from,to)|self.days_said(*from,*to)).collect::<Vec<_>>().join(", "))])})
        }).collect();

        // The courses of stress, karma and fame: each a line with a dot at the few changes that moved it most.
        let mut traces=Vec::new();
        let up_to_end=|time:SimTime|time<=end;
        let history=&self.nerve_histories()[id.index()];
        let changes:Vec<_>=history.changes.iter().zip(&history.events).filter(|(change,_)|up_to_end(SimTime(change.minute))).collect();
        if let Some((last,_))=changes.last() {
            let mut largest=changes.clone();largest.sort_by_key(|(change,_)|(std::cmp::Reverse(change.change.unsigned_abs()),change.minute));
            let peak=changes.iter().map(|(change,_)|change).max_by_key(|change|(change.after,std::cmp::Reverse(change.minute))).expect("a change");
            traces.push(trace(&scale,end,Trace {
                name:"Stress",figure:format!("{} of 100",last.after.min(100)),zero:None,low:0,high:100,
                said:self.say_plain("timeline-stress-said",&[("{last}",last.after.min(100).to_string()),("{day}",end.day().to_string()),("{peak}",peak.after.min(100).to_string()),("{peak_day}",(peak.minute/MINUTES_PER_DAY).to_string())]),
                points:std::iter::once((SimTime(0),0)).chain(changes.iter().map(|(change,_)|(SimTime(change.minute),i64::from(change.after.min(100))))).collect(),
                dots:largest.into_iter().take(NOTABLE).map(|(change,event)|(SimTime(change.minute),i64::from(change.after.min(100)),self.say_plain("timeline-stress-dot",&[("{day}",SimTime(change.minute).day().to_string()),("{cause}",change.cause.map_or_else(||self.say_plain("timeline-relief",&[]),|cause|content.stress_causes[cause.index()].title.clone())),("{change}",format!("{:+}",change.change)),("{after}",change.after.to_string())]),self.why_key(*event))).collect(),
            }));
        }
        if !content.deeds.is_empty() {
            let limit=i64::from(content.renown.karma_limit);
            let judged=self.karma_judgments(id,end);
            if limit>0&&!judged.is_empty() {
                let course=self.karma_course(id,end);
                let after=|time:SimTime|i64::from(course[course.partition_point(|(at,_)|*at<=time)-1].1);
                let (lowest,highest)=course.iter().fold((0,0),|(low,high),(_,karma)|(low.min(*karma),high.max(*karma)));
                let mut largest=judged.clone();largest.sort_by_key(|judged|(std::cmp::Reverse(judged.amount.unsigned_abs()),judged.time));
                traces.push(trace(&scale,end,Trace {
                    name:"Karma",figure:format!("{:+}",course.last().expect("a start").1),zero:Some(0),low:-limit,high:limit,
                    said:self.say_plain("timeline-karma-said",&[("{karma}",format!("{:+}",course.last().expect("a start").1)),("{day}",end.day().to_string()),("{low}",format!("{lowest:+}")),("{high}",format!("{highest:+}")),("{limit}",limit.to_string())]),
                    points:course.iter().map(|(time,karma)|(*time,i64::from(*karma))).collect(),
                    dots:largest.into_iter().take(NOTABLE).map(|judged|(judged.time,after(judged.time),self.say_plain("timeline-karma-dot",&[("{day}",judged.time.day().to_string()),("{kind}",readable(&content.chronicle_kinds[judged.kind.index()].name)),("{amount}",format!("{:+}",judged.amount)),("{karma}",format!("{:+}",after(judged.time))),("{limit}",limit.to_string())]),self.why_key(judged.event))).collect(),
                }));
            }
            // A life's lanes all end where it ended. Fame goes on changing in other people's minds after a death, but the
            // lifeline stops with the person, as the other lanes do.
            let fame=super::renown::fame_until(self.fame_course(id),end);
            if fame.iter().any(|day|day.fame>0) {
                // Completed days are sampled at their closing midnight; the last day ends at the end of the life or the snapshot.
                let at=|day:u32|day_start(day+1).min(end);
                let points:Vec<_>=fame.iter().map(|day|(at(day.day),i64::from(day.fame))).collect();
                let last=fame.last().expect("a recorded day").fame;let highest=fame.iter().map(|day|day.fame).max().expect("a recorded day");
                let mut rises:Vec<_>=fame.windows(2).filter(|days|days[1].fame>days[0].fame)
                    .map(|days|(days[1].day,days[1].fame-days[0].fame,days[1].fame)).collect();
                // Equal daily rises are marked in ascending calendar day order.
                rises.sort_by_key(|(day,rise,_)|(std::cmp::Reverse(*rise),*day));
                traces.push(trace(&scale,end,Trace {
                    name:"Fame",figure:grouped(u64::from(last)),zero:None,low:0,high:i64::from(highest.max(1)),
                    said:self.say_plain("timeline-fame-said",&[("{fame}",last.to_string()),("{level}",fame_level(last).to_owned()),("{day}",end.day().to_string()),("{highest}",highest.to_string())]),
                    points,
                    dots:rises.into_iter().take(NOTABLE).map(|(day,rise,value)| {
                        let heard=self.fame_deed_on_day(id,day).map_or(String::new(),|deed|self.say_plain("timeline-fame-heard",&[("{deed}",deed_words(&content.deeds[deed.index()]).to_string())]));
                        (at(day),i64::from(value),self.say_plain("timeline-fame-dot",&[("{day}",day.to_string()),("{rise}",format!("{rise:+}")),("{before}",(day-1).to_string()),("{value}",value.to_string()),("{heard}",heard)]),self.fame_deed_event(id,day).and_then(|event|self.why_key(event)))
                    }).collect(),
                }));
            }
        }

        // What the drawing shows, in figures: the longest stay, a level that stopped rising,
        // and the longest stretch of days no line of the story covers.
        let mut notes=Vec::new();
        if let Some(stay)=timeline::longest(stays) {
            notes.push(self.say_plain("timeline-longest-stay",&[("{span}",span_said(&self.saved.world.telling,stay.minutes())),("{place}",self.mention(Ref::Location(stay.place))),("{days}",self.days_said(stay.from.day(),stay.to.day()))]));
        }
        if let Some(reached)=marks.iter().find(|mark|mark.level==player.body.level)&&player.body.level>1&&end.day()-u32::from(reached.day)>=QUIET_DAYS {
            notes.push(self.say_counted("timeline-level-since",end.day()-u32::from(reached.day),&[("{level}",player.body.level.to_string()),("{day}",reached.day.to_string())]));
        }
        let mut spans:Vec<(u32,u32)>=lines.iter().map(|line|(line.from.day(),line.to.day())).collect();
        spans.sort_unstable();
        let (mut covered,mut silent)=(0,(0,0));
        for (from,to) in spans.into_iter().chain(std::iter::once((end.day(),end.day()))) {
            if from>covered&&from-covered>silent.1-silent.0 {silent=(covered,from);}
            covered=covered.max(to);
        }
        if silent.1-silent.0>=QUIET_DAYS {notes.push(self.say_counted("timeline-silent",silent.1-silent.0,&[("{from}",silent.0.to_string()),("{to}",silent.1.to_string())]));}
        self.assets.render("lifeline.html",context! {
            width=>LIFE_WIDTH,falls=>self.guides(&scale,LINE_HEIGHT),falls_trace=>self.guides(&scale,TRACE_HEIGHT),courses,held,traces,days=>axis(&scale,world.time.day()),
            notes=>notes.into_iter().map(html).collect::<Vec<_>>(),
        })
    }
}
