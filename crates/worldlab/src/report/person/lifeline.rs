//! A life as lanes on one scale of days: level, purse, karma, fame and stress, each a line in the color of
//! what it measures, ruled where a floor fell and where the sheet turns. A lane says its peak only where the
//! peak is not the figure the sheet already gives.
use std::fmt::Write;
use minijinja::{context,Value};
use a2_base::fixed::mul_div;
use a2_base::ids::PlayerId;
use a2_base::SimTime;
use a2_sim::state::Life;
use super::super::{grouped,renown::fame_until,sheets::Ctx,timeline::{day_start,Scale,LIFE_WIDTH}};

/// How tall a lane's line is: level and purse are a line alone; the others have room above and below it.
const LINE_HEIGHT:i64=18;
const COURSE_HEIGHT:i64=26;

/// Where a value falls in a lane `height` tall, `pad` in from each edge: the highest at the top, and mid-lane where all are one.
fn lane_y(value:i64,low:i64,high:i64,height:i64,pad:i64)->i64 {if high==low {height/2} else {pad+mul_div(high-value,height-2*pad,high-low)}}

/// A value that changes at moments, as steps: each held until the next, the last to `end`.
fn steps(scale:&Scale,points:&[(SimTime,i64)],y:impl Fn(i64)->i64,end:SimTime)->String {
    let mut drawn:Vec<(i64,i64)>=Vec::new();
    for (time,value) in points {
        let (x,height)=(scale.x(*time),y(*value));
        // Two steps at one place draw only the second.
        let several=drawn.len()>1;
        match drawn.last_mut() {Some(last) if last.0==x&&several=>last.1=height,_=>drawn.push((x,height))}
    }
    drawn.dedup_by(|later,earlier|later.1==earlier.1);
    let mut path=String::new();
    for (index,(x,height)) in drawn.iter().enumerate() {
        if index==0 {write!(path,"M{x} {height}").expect("string write");} else {write!(path,"H{x}V{height}").expect("string write");}
    }
    write!(path,"H{}",scale.x(end)).expect("string write");
    path
}

/// A lane's own part of the drawing: what it is, what its line is drawn in and where it runs.
struct Lane {name:&'static str,note:String,class:String,said:String,height:i64,zero:Option<i64>,path:String}

/// The days numbered along the foot of a life of `last` days: every few, the last always, and the day the sheet turns on
/// (`mark`, flagged) in the accent. A number gives way to the turning day when the two would touch; a number is about
/// a thirteenth of the axis wide, so those within two twenty-sevenths of the run's length of it give way.
fn axis_days(last:u32,mark:Option<u32>)->Vec<(u32,bool)> {
    let step=match last {0..=20=>2,21..=60=>5,61..=150=>10,_=>30};
    let mut shown:Vec<u32>=(0..=last).step_by(step as usize).filter(|day|last.abs_diff(*day)>=step/2||*day==last).collect();
    if shown.last()!=Some(&last) {shown.push(last);}
    shown.into_iter().filter(|day|*day==last||mark.is_none_or(|turn|turn.abs_diff(*day)*27>=last*2)).map(|day|(day,false))
        .chain(mark.map(|day|(day,true))).collect()
}

impl Ctx<'_> {
    /// The lanes of one life, with the day the sheet turns on (`mark`) ruled through each and numbered on the axis.
    pub(in crate::report) fn person_lifeline(&self,id:PlayerId,mark:Option<u32>)->String {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let player=&world.players[id.index()];
        let scale=Scale::new(world.time,LIFE_WIDTH);
        let end=match player.life {Life::Dead {at,..}=>at,Life::Alive=>world.time};
        let marks=&player.days;
        let mut lanes=Vec::new();
        // Level and purse close at the end of the life with what the person holds then: the figures the sheet gives.
        let held=|value:&dyn Fn(&a2_sim::state::DayMark)->i64,last:i64|{
            let points:Vec<(SimTime,i64)>=marks.iter().map(|mark|(day_start(u32::from(mark.day)),value(mark))).chain([(end,last)]).collect();
            let (low,high)=points.iter().fold((last,last),|(low,high),(_,value)|(low.min(*value),high.max(*value)));
            (steps(&scale,&points,|value|lane_y(value,low,high,LINE_HEIGHT,2),end),high)
        };
        if !marks.is_empty() {
            let (path,_)=held(&|mark|i64::from(mark.level),i64::from(player.body.level));
            lanes.push(Lane {name:"Level",note:String::new(),class:"s-xp".into(),said:"Level over the run".into(),height:LINE_HEIGHT,zero:None,path});
            let (path,peak)=held(&|mark|i64::from(mark.wallet),i64::from(player.wallet));
            let note=if peak>i64::from(player.wallet) {format!("peak {} col",grouped(peak.unsigned_abs()))} else {String::new()};
            lanes.push(Lane {name:"Purse",note,class:"s-col".into(),said:"Purse over the run".into(),height:LINE_HEIGHT,zero:None,path});
        }
        let limit=i64::from(content.renown.karma_limit);
        // The lane is the world's own course where it is exact. A killing's cost and a duel's righteousness are no judgments of the
        // chronicle, so what draws it is that the course moved, or that the person killed or died: a person whose gauge is
        // drawn has their lane.
        let course:Vec<(SimTime,i64)>=self.karma_course(id,end).into_iter().map(|(time,karma)|(time,i64::from(karma))).collect();
        let killer=i64::from(player.renown.ceiling)<limit;
        let moved=course.iter().any(|(_,karma)|*karma!=0);
        if !content.deeds.is_empty()&&limit>0&&self.karma_course_exact(id,end)&&(moved||killer||!player.is_alive()) {
            let y=|value:i64|lane_y(value,-limit,limit,COURSE_HEIGHT,4);
            lanes.push(Lane {name:"Karma",note:String::new(),class:"s-karma".into(),said:"Hidden karma over the run".into(),height:COURSE_HEIGHT,zero:Some(y(0)),path:steps(&scale,&course,y,end)});
        }
        // Fame goes on changing in other people's minds after a death, but a life's lanes stop where it did.
        let fame=fame_until(self.fame_course(id),end);
        if !content.deeds.is_empty()&&fame.iter().any(|day|day.fame>0) {
            let at=|day:u32|day_start(day+1).min(end);
            let points:Vec<(SimTime,i64)>=fame.iter().map(|day|(at(day.day),i64::try_from(day.fame).expect("fame fits a chart"))).collect();
            let (last,peak)=(fame.last().map_or(0,|day|day.fame),fame.iter().map(|day|day.fame).max().unwrap_or(0));
            let y=|value:i64|lane_y(value,0,i64::try_from(peak.max(1)).expect("fame fits a chart"),COURSE_HEIGHT,4);
            let note=if peak>last {format!("peak {}",grouped(u64::from(peak)))} else {String::new()};
            lanes.push(Lane {name:"Fame",note,class:format!("s-tier t{}",self.standings.players[id.index()].strength),said:"Fame over the run".into(),height:COURSE_HEIGHT,zero:None,path:steps(&scale,&points,y,end)});
        }
        let history=&self.nerve_histories()[id.index()];
        let changes:Vec<(SimTime,i64)>=history.changes.iter().filter(|change|SimTime(change.minute)<=end).map(|change|(SimTime(change.minute),i64::from(change.after.min(100)))).collect();
        if let Some(&(_,last))=changes.last() {
            let peak=changes.iter().map(|(_,value)|*value).max().unwrap_or(0);
            let points:Vec<(SimTime,i64)>=std::iter::once((SimTime(0),0)).chain(changes).collect();
            let note=if peak>last {format!("peak {peak}")} else {String::new()};
            lanes.push(Lane {name:"Stress",note,class:"s-stress".into(),said:"Stress over the run".into(),height:COURSE_HEIGHT,zero:None,path:steps(&scale,&points,|value|lane_y(value,0,100,COURSE_HEIGHT,4),end)});
        }
        if lanes.is_empty() {return String::new();}
        // A faint rule down each lane at every floor's fall, so every lane shows where the climb turned.
        let falls:Vec<i64>=self.world_timeline().floors.iter().filter_map(|floor|floor.cleared).map(|at|scale.x(at)).filter(|x|*x>0&&*x<LIFE_WIDTH).collect();
        let rule=|height:i64|falls.iter().fold(String::new(),|mut rules,x|{write!(rules,"M{x} 0V{height}").expect("string write");rules});
        let lanes:Vec<Value>=lanes.into_iter().map(|lane|context! {
            name=>lane.name,note=>lane.note,class=>lane.class,said=>lane.said,height=>lane.height,zero=>lane.zero,path=>lane.path,guides=>rule(lane.height),
        }).collect();
        let left=|day:u32|{let x=scale.x(day_start(day));format!("{}.{:02}%",x*100/LIFE_WIDTH,x*10_000/LIFE_WIDTH%100)};
        let labels:Vec<Value>=axis_days(world.time.day(),mark).into_iter().map(|(day,accent)|context! {day,left=>left(day),accent}).collect();
        self.assets.render("lifeline.html",context! {width=>LIFE_WIDTH,lanes,labels,mark=>mark.map(|day|scale.x(day_start(day)))})
    }
}

#[cfg(test)]
mod tests {
    use super::axis_days;

    #[test]
    fn a_number_beside_the_turning_day_gives_way_to_it_and_the_last_day_stays() {
        // Thirty days: the fifth-day numbers are eight pixels apart, so one a day from the turn would be printed over it.
        let days=axis_days(30,Some(26));
        assert!(days.contains(&(26,true))&&!days.iter().any(|(day,_)|*day==25),"{days:?}");
        assert!(days.contains(&(30,false))&&days.contains(&(20,false)),"{days:?}");
        // Ninety days: the number beside the turn goes, its neighbours stay.
        let days=axis_days(90,Some(71));
        assert!(days.contains(&(71,true))&&!days.contains(&(70,false))&&days.contains(&(60,false))&&days.contains(&(80,false)),"{days:?}");
        // No turning day, every number.
        assert_eq!(axis_days(30,None).iter().map(|(day,_)|*day).collect::<Vec<_>>(),[0,5,10,15,20,25,30]);
    }
}
