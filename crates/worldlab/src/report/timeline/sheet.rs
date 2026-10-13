//! The timeline as a sheet: one claim in a sentence, then the run's days as lanes in HTML, a lane for each floor, one for the living with
//! its dead, one for the raids, the kept fights and the notable events and works. Marks that stand for something with a sheet are links to it.
use std::collections::BTreeSet;
use hashbrown::HashMap;
use minijinja::{context,Value};
use a2_analysis::timeline::RaidStep;
use a2_base::ids::PlayerId;
use a2_base::SimTime;
use super::{axis,stacked,Scale,WORLD_WIDTH};
use crate::report::sheets::{Ctx,Ref};
use crate::report::works::Shelf;
use crate::report::grouped;

/// How far down a lane a mark stands, in pixels, when several of one lane fall on one day.
const ROW_PITCH:i64=9;
/// The most rows of marks a lane stacks a day's marks in.
const STACKED_ROWS:usize=3;

/// A place on a lane as a share of its width, in hundredths of a percent as a decimal: `x` of `width`.
fn percent(x:i64,width:i64)->String {
    let hundredths=(x*10_000/width.max(1)).max(0);
    format!("{}.{:02}",hundredths/100,hundredths%100)
}

/// "one", "two" ... for a count in a sentence's opening, as a capital.
fn capital_count(count:usize)->String {
    let word=a2_base::prose::number_word(count);
    let mut letters=word.chars();
    letters.next().map_or_else(String::new,|first|first.to_uppercase().chain(letters).collect())
}

/// Days as a list in a sentence: "18", "18 and 19", "18, 19 and 24".
fn days_list(days:&[u32])->String {
    match days {
        []=>String::new(),
        [one]=>one.to_string(),
        [rest@..,last]=>format!("{} and {last}",rest.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")),
    }
}

impl Ctx<'_> {
    /// What the days say, in a sentence or two: which floors fell and when, who died and on what days, and how many are alive.
    fn timeline_claim(&self,fells:&[(u8,u32)],standing:Option<u8>,deaths:&[u32],people:usize,alive:usize)->String {
        let fell=match fells {
            // A floor's own tab says that floor stands; the world's says that none has fallen.
            []=>match standing {Some(floor)=>format!("Floor {floor} is standing."),None=>"No floor has fallen.".to_owned()},
            [(floor,day)]=>format!("Floor {floor} fell on day {day}."),
            [(floor,day),rest@..]=>format!("Floor {floor} fell on day {day}, {}.",rest.iter().enumerate().map(|(at,(floor,day))|{
                let said=format!("floor {floor} on day {day}");
                if at+1==rest.len() {format!("and {said}")} else {said}
            }).collect::<Vec<_>>().join(", ").replace(", and ", " and ")),
        };
        let died=if deaths.is_empty() {format!("Nobody died; all {} are alive.",grouped(people as u64))} else {
            let on:BTreeSet<u32>=deaths.iter().copied().collect();
            let days=on.into_iter().collect::<Vec<_>>();
            let when=if days.len()<=6 {format!("on days {}",days_list(&days))} else {format!("over {} days",days.len())};
            let who=if deaths.len()==1 {"One person died".to_owned()} else {format!("{} people died",capital_count(deaths.len()))};
            format!("{who}, {when}; {} of {} are alive.",grouped(alive as u64),grouped(people as u64))
        };
        format!("{fell} {died}")
    }

    /// The run's days laid out as a sheet: the claim, then a lane of marks for each kind of thing.
    pub(in crate::report) fn timeline_sheet(&self,anchor:&str)->String {
        let saved=self.saved;let world=&saved.world;let told=self.world_timeline();
        let from=self.since.unwrap_or(SimTime(0));
        let scale=Scale::between(from,told.end,WORLD_WIDTH);
        let at=|time:SimTime|percent(scale.x(time),WORLD_WIDTH);
        let name=|id:PlayerId|a2_analysis::history::player_name(world,&saved.content,id).to_owned();
        let place=|id:a2_base::ids::LocationId|self.label(Ref::Location(id));
        let link=|(key,kind,result):(String,String,&'static str)|context! {key,kind,result};

        // Floors: a bar for as long as each stood open, a mark where it fell and the name of each lord met in the field.
        let told_floors:Vec<_>=told.floors.iter().filter(|floor|self.floor.is_none_or(|told|floor.floor==told)).collect();
        let floors:Vec<Value>=told_floors.iter().map(|floor|{
            let (begin,end)=(scale.x(floor.opened),scale.x(floor.cleared.unwrap_or(told.end)));
            let state=match floor.cleared {Some(day)=>self.say_plain("timeline-floor-fell",&[("{day}",day.day().to_string())]),None=>self.say_plain("timeline-floor-standing",&[])};
            let fall=floor.boss.zip(floor.cleared).map(|(boss,cleared)|{
                let clear=a2_analysis::floors::clears(world,&saved.content).into_iter().find(|clear|clear.boss==boss);
                let key=link(match clear.and_then(|clear|self.fight_of(clear.event)) {Some(fight)=>self.opens_fight(fight),None=>self.opens(Ref::Boss(boss),"boss")});
                context! {link=>key,at=>at(cleared)}
            });
            let lords:Vec<Value>=floor.field_bosses.iter().map(|(boss,time)|context! {key=>self.key(Ref::Boss(*boss)),name=>self.label(Ref::Boss(*boss)),at=>at(*time)}).collect();
            let first=match floor.reached {Some((_,Some(by)))=>Some(self.say_plain("timeline-floor-first",&[("{day}",floor.reached.map_or(0,|(time,_)|time.day()).to_string()),("{who}",name(by)),("{floor}",floor.floor.to_string())])),_=>None};
            context! {
                number=>floor.floor,said=>format!("opened day {} · {state}",floor.opened.day()),open=>floor.cleared.is_none(),
                from=>percent(begin,WORLD_WIDTH),wide=>percent((end-begin).max(2),WORLD_WIDTH),fall,lords,first,
            }
        }).collect();

        // The living, a line that steps down at each death, and the dead as daggers on it.
        let before=told.deaths.iter().filter(|death|death.time<=from).count();
        let (people,dead)=(told.people,told.deaths.len());
        const HEIGHT:i64=28;
        let step=i64::try_from(dead-before).expect("deaths fit").max(1);
        let y=|gone:usize|4+i64::try_from(gone-before).expect("deaths fit")*(HEIGHT-10)/step;
        let mut line=format!("M0 {}",y(before));
        for (index,death) in told.deaths.iter().enumerate().skip(before) {line.push_str(&format!("H{}V{}",scale.x(death.time),y(index+1)));}
        line.push_str(&format!("H{WORLD_WIDTH}"));
        let daggers:Vec<Value>=told.deaths.iter().skip(before).map(|death|{
            let (key,kind,result)=self.opens(Ref::Death(death.player),"death");
            context! {key,kind,result,at=>at(death.time),said=>name(death.player)}
        }).collect();
        let alive=context! {
            said=>format!("{} → {}",told.living_after(before),told.living_after(dead)),line,height=>HEIGHT,daggers,
            label=>self.say_plain("timeline-alive",&[("{first}",told.living_after(before).to_string()),("{from}",from.day().to_string()),("{last}",told.living_after(dead).to_string()),("{to}",told.end.day().to_string())]),
        };

        // Raids: every call as a tick, every muster as a ring, every time a company went in as a mark that opens its outing or its fight.
        let within=|time:SimTime|from.0==0||time>from;
        let raided:Vec<_>=told.raids.iter().filter(|mark|within(mark.time)).collect();
        let raids={
            let count=|step|raided.iter().filter(|mark|mark.step==step).count();
            let (called,mustered,fought)=(count(RaidStep::Called),count(RaidStep::Mustered),count(RaidStep::Fought));
            let mut calls=String::new();let mut rings=Vec::new();let mut went=Vec::new();
            for mark in raided.iter().copied() {
                let x=scale.x(mark.time);
                match mark.step {
                    RaidStep::Called=>calls.push_str(&format!("M{x} 6v8")),
                    RaidStep::Mustered=>rings.push(context! {at=>at(mark.time),said=>self.say_counted("timeline-mustered",mark.company,&[("{day}",mark.time.day().to_string()),("{place}",place(mark.location)),("{leader}",name(mark.leader))])}),
                    RaidStep::Fought=>went.push(match (world.expedition_of_event(mark.event),self.fight_of(mark.event)) {
                        (Some(outing),_)=>context! {at=>at(mark.time),key=>self.key(Ref::Expedition(outing.id)),kind=>"expedition",result=>self.expedition_result(outing.id)},
                        (None,Some(fight))=>{let (key,kind,result)=self.opens_fight(fight);context! {at=>at(mark.time),key,kind,result}},
                        (None,None)=>context! {at=>at(mark.time),key=>"",kind=>"",result=>""},
                    }),
                }
            }
            context! {said=>format!("{mustered} mustered · {fought} fought"),label=>self.say_plain("timeline-raids",&[("{called}",called.to_string()),("{mustered}",mustered.to_string()),("{fought}",fought.to_string())]),calls,rings,went}
        };

        // Kept fights, a dot where each happened, and the notable events and works as diamonds in rows by the day they fell on.
        let kept:Vec<_>=world.fights.iter().filter(|fight|within(fight.time)&&self.fight_budget().granted.contains(&fight.id)).collect();
        let fought=u64::from(world.fight_count)-self.before.as_ref().map_or(0,|before|before.fought);
        let fights={
            let mut seen=HashMap::<u32,usize>::new();
            let marks:Vec<Value>=kept.iter().map(|fight|{
                let (key,kind,result)=self.opens_fight(Ref::Fight(fight.id));
                let count=seen.entry(fight.time.day()).or_default();let row=stacked(*count,2);*count+=1;
                context! {key,kind,result,at=>at(fight.time),row}
            }).collect();
            context! {said=>format!("{} of {}",kept.len(),grouped(fought)),label=>self.say_counted("timeline-fights-kept",fought,&[("{kept}",kept.len().to_string())]),marks}
        };
        let lane=|shelf:Shelf|{
            let listed:Vec<_>=self.listed_works(shelf).into_iter().filter(|(_,time)|within(*time)).collect();
            let mut seen=HashMap::<u32,usize>::new();
            let marks:Vec<Value>=listed.iter().map(|(work,time)|{
                let (key,kind,result)=self.opens(Ref::Work(*work),"work");
                let count=seen.entry(time.day()).or_default();let row=stacked(*count,STACKED_ROWS);*count+=1;
                context! {key,kind,result,at=>at(*time),row}
            }).collect();
            let most=marks.iter().filter_map(|mark|mark.get_attr("row").ok().and_then(|row|i64::try_from(row).ok())).map(i64::abs).max().unwrap_or(0);
            context! {said=>listed.len().to_string(),label=>self.say_counted(match shelf {Shelf::Events=>"timeline-lane-events",Shelf::Works=>"timeline-lane-works"},listed.len(),&[]),marks,height=>(most*2+1)*ROW_PITCH+15}
        };
        let (events,works)=(lane(Shelf::Events),lane(Shelf::Works));

        // The days along the foot, numbered where a day begins.
        let days=axis(&scale,told.end.day(),&[]);
        let labels=days.get_attr("labels").expect("an axis has its labels");
        let ticks:Vec<Value>=labels.try_iter().expect("the labels are a list").map(|label|{
            let x=i64::try_from(label.get_attr("x").expect("a label has its place")).expect("a place is a number");
            let day=u32::try_from(label.get_attr("day").expect("a label has its day")).expect("a day is a number");
            context! {at=>percent(x,WORLD_WIDTH),day}
        }).collect();
        let fells:Vec<(u8,u32)>=told_floors.iter().filter_map(|floor|floor.cleared.map(|at|(floor.floor,at.day()))).collect();
        let dead_days:Vec<u32>=told.deaths.iter().skip(before).map(|death|death.time.day()).collect();
        let standing=self.floor.and_then(|_|told_floors.iter().find(|floor|floor.cleared.is_none()).map(|floor|floor.floor));
        let claim=self.timeline_claim(&fells,standing,&dead_days,people,told.living_after(dead));
        let (first_day,last_day)=(days.get_attr("first").expect("an axis has its first day"),days.get_attr("last").expect("an axis has its last day"));
        self.assets.render("timeline-sheet.html",context! {anchor,claim,floors,alive,raids,fights,events,works,ticks,first_day,last_day})
    }
}
