//! Time made visible: the run's days as lanes under the masthead, and one life's days on
//! its sheet. Both are rows of small inline drawings on one scale, from the first minute
//! to the history's moment, so that a floor's fall, a death and a month in one town sit
//! where they happened. A mark that stands for something with a sheet is a link to it and
//! is named by the page's own tooltip; every other mark carries its figures as a title.
use minijinja::{context,Value};
use std::collections::BTreeMap;
use hashbrown::HashMap;
use std::fmt::Write;
use a2_analysis::timeline::{self,RaidStep,Stay,WorldTimeline};
use a2_base::fixed::mul_div;
use a2_base::time::{MINUTES_PER_DAY,T0_MINUTE_OF_DAY};
use a2_base::{SimTime,ids::{LocationId,PlayerId}};
use a2_content::LocationKind;
use super::sheets::{Ctx,Ref};
use super::works::Shelf;
use super::grouped;

mod sheet;

/// A plot's width in its own units: the page scales the world's to the reading column and
/// a life's to its sheet.
const WORLD_WIDTH:i64=580;
pub(super) const LIFE_WIDTH:i64=470;
/// The rows marks sharing a day stand in: the fights and the finds.
const FIGHT_ROWS:usize=2;
const FIND_ROWS:usize=3;
/// The height of the row of daggers above a strip's kept fights.
const DAGGER_ROW:i64=12;
/// How close a numbered day may stand to the day a floor fell before it gives way, in a plot's own units.
const FELL_CLEARANCE:i64=24;


/// The first minute of a day.
pub(super) fn day_start(day:u32)->SimTime {SimTime((day*MINUTES_PER_DAY).saturating_sub(T0_MINUTE_OF_DAY))}

/// What the ground of a place is called where a drawing tints by it: safe ground, then
/// each deeper kind of danger.
pub(super) fn ground(kind:LocationKind)->&'static str {
    match kind {LocationKind::Town|LocationKind::Village=>"haven",LocationKind::Field=>"field",LocationKind::Labyrinth=>"labyrinth",LocationKind::Boss=>"boss"}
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
/// `fells` are the days a floor fell, each at its place on the scale: a day the page marks in its accent is numbered once,
/// and the tick numbers close beside it give way.
pub(super) fn axis(scale:&Scale,days:u32,fells:&[(i64,u32)])->Value {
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
        if fells.iter().any(|(at,_)|(at-x).abs()<FELL_CLEARANCE) {continue;}
        labels.push(context! {x,day,anchor=>if x<8 {"start"} else if x>scale.width-8 {"end"} else {"middle"}});
    }
    if last {labels.push(context! {x=>scale.width,day=>days,anchor=>"end"});}
    let fells:Vec<_>=fells.iter().map(|(x,day)|context! {x,day}).collect();
    context! {first,last=>days,width=>scale.width,ticks,labels,fells}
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
        // The strip sets each floor's bar lower under its name, so that the name and the bar read as two things.
        let bar=if compact {28} else {15};
        let floors_height=if compact {40} else {floor_rows*28};let mut said=Vec::new();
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
                top=>if compact {0} else {i64::try_from(row).expect("floors fit")*28},bar,label,label_x,anchor,open=>floor.cleared.is_none(),from,to,wide=>(to-from).max(2),fall,
                // On the strip the floors share one row, so a floor first stood on at the fall of the one below has its ring under that
                // fall's disc: the disc says it.
                reached=>match floor.reached {Some((at,Some(by))) if !(compact&&told_floors.iter().any(|other|other.cleared.is_some_and(|fell|scale.x(fell)==scale.x(at)))) =>Some(context! {x=>scale.x(at),said=>self.say_plain("timeline-floor-first",&[("{day}",at.day().to_string()),("{who}",name(by)),("{floor}",floor.floor.to_string())])}),_=>None},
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
                    // The strip draws what happened: a call that no company answered is a count the lane's figure leaves out.
                    RaidStep::Called=>if !compact {write!(calls,"M{x} 6v8").expect("string write");},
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
        // Marks that share a day stand in rows: two for the fights, three for the finds.
        const PITCH:i64=9;
        let lane_height=|rows:usize|i64::try_from(rows).expect("rows fit")*PITCH+1;
        let row_y=|seen:&mut HashMap<u32,usize>,day:u32,rows:usize|{let count=seen.entry(day).or_default();let y=lane_height(rows)/2+stacked(*count,rows)*PITCH;*count+=1;y};
        let kept:Vec<_>=world.fights.iter().filter(|fight|within(fight.time)&&self.fight_budget().granted.contains(&fight.id)).collect();
        // Of all the fights fought in the stretch: the ones before it are the previous floor's.
        let fought_before=self.before.as_ref().map_or(0,|before|before.fought);
        let fought=u64::from(world.fight_count)-fought_before;
        let fights={
            let mut seen=HashMap::new();
            // The strip tells each death as a dagger at the day it fell, above the fights, in place of a lane of its own.
            let daggers:Vec<_>=if compact {told.deaths.iter().skip(before).map(|death|{
                let (key,kind,result)=self.opens(Ref::Death(death.player),"death");
                context! {key,kind,result,x=>scale.midday(death.time.day()),said=>format!("{}, day {}",name(death.player),death.time.day())}
            }).collect()} else {Vec::new()};
            let above=if compact {DAGGER_ROW} else {0};
            let marks:Vec<_>=kept.iter().map(|fight|{let (key,kind,result)=self.opens_fight(Ref::Fight(fight.id));context! {key,kind,result,x=>scale.x(fight.time),y=>above+row_y(&mut seen,fight.time.day(),FIGHT_ROWS)}}).collect();
            context! {
                height=>lane_height(FIGHT_ROWS)+above,marks,daggers,falls=>self.guides(&scale,lane_height(FIGHT_ROWS)+above),
                figure=>format!("{} of {}",kept.len(),grouped(fought)),
                said=>self.say_counted("timeline-fights-kept",fought,&[("{kept}",kept.len().to_string())]),
            }
        };
        let lane=|shelves:&[Shelf]|{
            // The lane's words say each shelf it holds by its own count.
            let held:Vec<Vec<_>>=shelves.iter().map(|shelf|self.listed_works(*shelf).into_iter().filter(|(_,time)|within(*time)).collect()).collect();
            let said=shelves.iter().zip(&held).map(|(shelf,listed)|self.say_counted(match shelf {Shelf::Events=>"timeline-lane-events",Shelf::Works=>"timeline-lane-works"},listed.len(),&[])).collect::<Vec<_>>().join("; ");
            let mut seen=HashMap::new();
            let count=held.iter().map(Vec::len).sum::<usize>();
            let marks:Vec<_>=held.iter().flatten().map(|(work,time)|{let (key,kind,result)=self.opens(Ref::Work(*work),"work");context! {key,kind,result,x=>scale.x(*time),y=>row_y(&mut seen,time.day(),FIND_ROWS)}}).collect();
            context! {height=>lane_height(FIND_ROWS),marks,falls=>self.guides(&scale,lane_height(FIND_ROWS)),figure=>if compact {String::new()} else {count.to_string()},said}
        };
        let (events,works,notable)=(lane(&[Shelf::Events]),lane(&[Shelf::Works]),lane(&[Shelf::Events,Shelf::Works]));
        let col=compact.then(||self.col_lane(&scale));
        // The days a floor fell inside the stretch, which the strip's axis numbers in its accent.
        let fells:Vec<(i64,u32)>=if compact {told.floors.iter().filter_map(|floor|floor.cleared).filter(|at|i64::from(at.0)>i64::from(from.0)).map(|at|(scale.x(at),at.day())).collect()} else {Vec::new()};
        self.assets.render("timeline.html",context! {anchor,compact,col,width=>WORLD_WIDTH,floors,falls=>self.guides(&scale,34),alive,deaths,raids,fights,events,works,notable,days=>axis(&scale,days,&fells),since=>(from.0>0).then(||from.day())})
    }

    /// The col the purses held at each day the run kept, as one line on the strip's own days, with a rule at each round figure
    /// from nothing up to the most the purses held.
    fn col_lane(&self,scale:&Scale)->Value {
        const HEIGHT:i64=52;const PAD:i64=6;
        let held:Vec<(u32,u64)>=self.economy_moments().iter().map(|moment|(moment.minute,moment.economy.held)).collect();
        let most=held.iter().map(|(_,col)|*col).max().unwrap_or(0).max(1);
        // The smallest round step (1, 2 or 5 of a power of ten) that puts no more than two rules above nothing within the most held.
        let mut step=1u64;
        'step: loop {for round in [1,2,5] {if most/(step*round)<=2 {step*=round;break 'step;}}step*=10;}
        let y=|col:u64|HEIGHT-PAD-mul_div(i64::try_from(col).expect("col fits"),HEIGHT-2*PAD,i64::try_from(most).expect("col fits"));
        let mut line=String::new();
        for (at,(minute,col)) in held.iter().enumerate() {write!(line,"{}{} {}",if at==0 {"M"} else {"L"},scale.x(SimTime(*minute)),y(*col)).expect("string write");}
        let last=held.last().copied().unwrap_or((0,0));
        context! {
            height=>HEIGHT,falls=>self.guides(scale,HEIGHT),line,end_x=>scale.x(SimTime(last.0)),end_y=>y(last.1),
            said=>format!("Col in the purses: {} on day {}",grouped(last.1),SimTime(last.0).day()),
            rules=>(0..=most/step).map(|at|context! {y=>y(at*step),col=>grouped(at*step)}).collect::<Vec<_>>(),
        }
    }
}
