//! The Records destination as one ledger: the deaths of the stretch on its days, the notable events and works as titles with
//! their days, what the kitchen and the line kept, and the outings that stood out. Each part is an index of titles that open
//! the sheet where the telling is.
use minijinja::{context,Value};
use a2_analysis::expeditions::{self,Note};
use a2_base::{ids::EventId,SimTime};
use a2_base::time::{MINUTES_PER_DAY,T0_MINUTE_OF_DAY};
use a2_sim::bridge::work::{Record,Subject};
use a2_sim::expedition::Ending;
use super::{Scope,Tab,assets::html,grouped,sheets::{Ctx,Ref},works::{self,Shelf},things};

/// How many dishes or catches a side of the kitchen names before it counts the rest, and how many outings the ledger names.
const DISHES:usize=6;
const OUTINGS:usize=4;
/// How many columns a death's name may be set on before the strip says no more: names that would overlap go up a level.
const LEVELS:i64=3;
const GRADES:u8=5;

/// A day of the run as tenths of a day from its first: the strip's own unit, which puts a death inside its day.
fn tenths(time:SimTime)->i64 {(i64::from(time.0)+i64::from(T0_MINUTE_OF_DAY))*10/i64::from(MINUTES_PER_DAY)}

impl Ctx<'_> {
    /// The ledger of the destination, or nothing for a stretch that has none of its parts. `chapter` is the Records chapter the
    /// story tells of the same stretch, whose opening sentences lead the ledger.
    pub(super) fn records_destination(&self,tab:&Tab,anchor:&str,title:&str,chapter:Option<&Value>)->Option<String> {
        let tells=|time:SimTime|tab.tells(time);
        let deaths=tab.events("death");
        // The notable events and outings are listed once, on the world's tab: a floor's tab holds none of them.
        let on_the_world=tab.floor.is_none();
        let events=if on_the_world {self.shelf_rows(Shelf::Events,tells,|id|!tab.claimed(id))} else {Vec::new()};
        let works=self.shelf_rows(Shelf::Works,tells,|id|!tab.claimed(id));
        let kept=self.kept_bouts(tab.scope());
        let (outings,told)=if on_the_world {self.outing_rows(tells)} else {(Vec::new(),0)};
        let things=things::listed(self,tells);
        if deaths.is_empty()&&events.is_empty()&&works.is_empty()&&kept.is_empty()&&outings.is_empty()&&things.is_empty()&&chapter.is_none() {return None;}
        let (lede,remarks)=chapter.map_or((String::new(),Vec::new()),chapter_lede);
        let monument=super::monument::any(self,tab.scope());
        let counted=|rows:&[(String,Vec<Value>)]|rows.iter().map(|(_,rows)|rows.len()).sum::<usize>();
        let (event_count,work_count)=(counted(&events),counted(&works));
        // The works are one list where they are all of one field, and sets of rows under their titles otherwise.
        let flat=if works.len()==1 {works.first().map(|(_,rows)|rows.clone())} else {None};
        Some(self.assets.render("records.html",context! {
            anchor,title,lede=>html(lede),remarks=>remarks.into_iter().map(html).collect::<Vec<_>>(),
            deaths=>deaths.len(),event_count,work_count,outing_count=>outings.len(),outings_of=>grouped(told as u64),
            strip=>self.deaths_on_days(tab,&deaths),
            monument=>(monument&&!deaths.is_empty()).then(||context! {
                said=>if deaths.len()==1 {"The Monument holds how it came about".to_owned()} else {format!("The Monument holds all {}, and how each came about",a2_base::prose::number_word(deaths.len()))},
                key=>super::front::opens("monument"),
            }),
            events=>columns(events),
            works_flat=>flat.clone(),works_columns=>if flat.is_some() {Vec::new()} else {columns(works)},
            kitchen=>kept,
            outings=>outings.iter().take(OUTINGS).cloned().collect::<Vec<_>>(),
            more_outings=>outings.len().saturating_sub(OUTINGS),
            things,
        }))
    }

    /// The notable events or works a tab tells, each field's under its title: a link that opens the work and its day.
    pub(super) fn shelf_rows(&self,shelf:Shelf,tells:impl Fn(SimTime)->bool,untold:impl Fn(EventId)->bool)->Vec<(String,Vec<Value>)> {
        let shown=a2_analysis::works::shown(&self.works.works,|work|work.is_tangible()==(shelf==Shelf::Works)&&tells(self.chronicled(work.event).time)&&untold(work.event),works::PER_FIELD,works::PER_KIND);
        let mut lists:Vec<(a2_analysis::works::Field,Vec<Value>)>=Vec::new();
        for work in shown {
            if lists.last().is_none_or(|(last,_)|*last!=work.field) {lists.push((work.field,Vec::new()));}
            let event=self.chronicled(work.event);
            lists.last_mut().expect("a list was begun").1.push(context! {opens=>html(self.mention(Ref::Work(work.event))),day=>event.time.day()});
        }
        lists.into_iter().map(|(field,rows)|(field.title().to_owned(),rows)).collect()
    }

    /// The deaths of the stretch on a strip of its days: a dot for each at its moment with the name above it, set to the left or the
    /// right by turns and raised where names would meet, and a diamond where a floor's boss fell.
    fn deaths_on_days(&self,tab:&Tab,deaths:&[&a2_sim::state::ChronicleEvent])->Option<Value> {
        let world=&self.saved.world;
        if deaths.is_empty() {return None;}
        let from=tab.since.map_or(0,|fall|i64::from(fall.time.day()));
        let end=i64::from(world.time.day()).max(from+1);
        let span=(end-from)*10;
        // Names are set at 6.6px a letter and a dot's width, against the 800px the strip runs over.
        let reach=|at:i64,left:bool,name:&str|{let width=(name.chars().count() as i64)*7+24;let x=(at-from*10)*800/span;if left {(x-width,x)} else {(x,x+width)}};
        let mut placed:Vec<Vec<(i64,i64)>>=vec![Vec::new();LEVELS as usize];
        let marks:Vec<Value>=deaths.iter().enumerate().map(|(turn,event)| {
            let who=event.actors[0];
            let at=tenths(event.time)-from*10;
            // Names go to the left and the right by turns, and to the left where the right would run past the strip's end.
            let mut left=turn%2==0;
            let name=self.label(Ref::Player(who));
            if !left&&reach(at+from*10,false,&name).1>800 {left=true;}
            let (a,b)=reach(at+from*10,left,&name);
            let level=(0..LEVELS).find(|level|placed[*level as usize].iter().all(|(x,y)|b<*x||a>*y)).unwrap_or(LEVELS-1);
            placed[level as usize].push((a,b));
            context! {at=>format!("{}.{}",at/10,at%10),side=>if left {"l"} else {"r"},raise=>24+level*20,name=>html(self.mention(Ref::Player(who)))}
        }).collect();
        let clears:Vec<Value>=a2_analysis::floors::clears(world,&self.saved.content).into_iter()
            .filter(|clear|tab.tells(clear.time)&&tab.scope().holds(self.saved.content.bosses[clear.boss.index()].location))
            .map(|clear|{
                let raid=world.expeditions.iter().find(|outing|matches!(outing.ending,Ending::BossFell(boss) if boss==clear.boss)).map(|outing|outing.id);
                let at=tenths(clear.time)-from*10;
                context! {at=>format!("{}.{}",at/10,at%10),opens=>html(match raid {Some(id)=>self.mention(Ref::Expedition(id)),None=>self.mention(Ref::Boss(clear.boss))})}
            }).collect();
        let step=[1i64,2,5,10,20,50,100].into_iter().find(|step|(end-from)/step<=6).unwrap_or(100);
        let ticks:Vec<Value>=(0..=(end-from)).filter(|day|day%step==0).map(|day|context! {at=>day,day=>from+day}).collect();
        // The strip is as tall as its highest name: a dot's own height, and a line a name for each level used.
        let raised=placed.iter().rposition(|level|!level.is_empty()).unwrap_or(0) as i64;
        Some(context! {marks,clears,ticks,max=>end-from,tall=>24+raised*20+28})
    }

    /// What the kitchen and the line kept: for each side, its kept bouts by grade, how many were played and slipped, and a
    /// bar for each dish or catch it was for.
    pub(super) fn kept_bouts(&self,scope:Scope)->Vec<Value> {
        let work=&self.saved.world.work;
        let bouts:Vec<&Record>=work.records.iter().filter(|record|scope.tells(record.time)).collect();
        if bouts.is_empty() {return Vec::new();}
        // The run's count of bouts played is not kept by day, so a part of the run does not claim one.
        let (cooking,fishing)=if scope.is_partial() {(None,None)} else {(Some(work.cooking),Some(work.fishing))};
        let side=|name:&str,title:&str,thing:(&str,&str),held:Option<u32>,on_side:fn(Subject)->bool|->Option<Value> {
            let kept:Vec<&&Record>=bouts.iter().filter(|record|on_side(record.subject)).collect();
            if kept.is_empty() {return None;}
            let by_grade:Vec<usize>=(1..=GRADES).map(|grade|kept.iter().filter(|record|record.grade==grade).count()).collect();
            let slips=kept.iter().filter(|record|!a2_analysis::work_bouts::reading(&self.saved.battle,record).slips.is_empty()).count();
            let mut stations:Vec<(Subject,usize)>=Vec::new();
            for record in &kept {
                match stations.iter_mut().find(|(subject,_)|*subject==record.subject) {Some((_,count))=>*count+=1,None=>stations.push((record.subject,1))}
            }
            // The most kept first; the first kept bout breaks ties.
            stations.sort_by_key(|(subject,count)|(std::cmp::Reverse(*count),kept.iter().find(|record|record.subject==*subject).map(|record|record.id)));
            let busiest=stations.first().map_or(1,|(_,count)|*count).max(1);
            let folded=stations.split_off(stations.len().min(DISHES));
            let said=match (held,slips) {
                (Some(held),_) if slips==kept.len() =>format!("In the {name} {held} bouts were played and {} kept; all {} slipped.",kept.len(),kept.len()),
                (Some(held),0)=>format!("In the {name} {held} bouts were played and {} kept; none slipped.",kept.len()),
                (Some(held),slips)=>format!("In the {name} {held} bouts were played and {} kept; {slips} slipped.",kept.len()),
                (None,_) if slips==kept.len()=>format!("All {} slipped.",kept.len()),
                (None,0)=>"None slipped.".to_owned(),
                (None,slips)=>format!("{slips} of them slipped."),
            };
            Some(context! {
                title,kept=>kept.len(),said,grades=>by_grade.iter().enumerate().map(|(at,count)|context! {count,share=>count*100/by_grade.iter().copied().max().unwrap_or(1).max(1),end=>match (at,GRADES) {(0,_)=>"worst",(at,top) if at+1==usize::from(top)=>"best",_=>""}}).collect::<Vec<_>>(),
                dishes=>stations.iter().map(|(subject,count)|context! {name=>html(self.work_subject(*subject)),count,share=>count*100/busiest}).collect::<Vec<_>>(),
                folded=>(!folded.is_empty()).then(||{let bouts:usize=folded.iter().map(|(_,count)|*count).sum();format!("and {} more {}, {bouts} {}",folded.len(),if folded.len()==1 {thing.0} else {thing.1},if bouts==1 {"bout"} else {"bouts"})}),
            })
        };
        [side("kitchen","The kitchen",("dish","dishes"),cooking,|subject|matches!(subject,Subject::Recipe(_))),
         side("line","The line",("catch","catches"),fishing,|subject|matches!(subject,Subject::Fish(_)))].into_iter().flatten().collect()
    }

    /// The outings that stood out, one line each: how it is listed (a boss brought down, the furthest, the richest), the outing's
    /// own name and a day with what listed it. The count of every outing the stretch told comes with them.
    pub(super) fn outing_rows(&self,tells:impl Fn(SimTime)->bool)->(Vec<Value>,usize) {
        let world=&self.saved.world;
        let listed=expeditions::notable(world,&self.saved.content,self.outings.chronicled(),&tells,super::expedition::PER_NOTE);
        let told=world.expeditions.iter().filter(|expedition|tells(expedition.started)).count();
        let rows=listed.into_iter().map(|(note,id)| {
            let expedition=self.expedition(id);
            let facet=self.outings.facet(note,expedition);
            // The heading of a list says what the facet leads with; a boss's fall has no lead and is a clause on its own.
            let (lead,rest)=match (note,facet.text.split_once(": ")) {
                (Note::Raid,_)|(_,None)=>(None,facet.text.as_str()),
                (note,Some((_,rest)))=>(Some(note.title()),rest),
            };
            let rest=rest.trim_end_matches('.');
            let rest=if note==Note::Raid {lowered(rest)} else {rest.to_owned()};
            context! {lead,opens=>html(self.mention(Ref::Expedition(id))),day=>expedition.started.day(),detail=>html(self.told(&rest,&facet.mentions))}
        }).collect();
        (rows,told)
    }
}

/// The two columns the events fall into: the first title, the third and so on at the left, the rest at the right.
fn columns(lists:Vec<(String,Vec<Value>)>)->Vec<Value> {
    if lists.is_empty() {return Vec::new();}
    let mut sides=vec![Vec::new(),Vec::new()];
    for (at,(title,rows)) in lists.into_iter().enumerate() {sides[at%2].push(context! {title,rows});}
    sides.into_iter().map(|lists|context! {lists}).collect()
}

/// A sentence's first letter in lower case, for a clause that follows another's words.
fn lowered(text:&str)->String {
    let mut letters=text.chars();
    match letters.next() {Some(first) if letters.clone().next().is_some_and(char::is_lowercase)=>first.to_lowercase().chain(letters).collect(),_=>text.to_owned()}
}

/// The Records chapter's opening as the ledger's lede: its headline and its first paragraph, and the paragraphs that carry a
/// heading of their own (what was explored) as short lines under the figures. A paragraph with no heading says where the
/// deaths are kept, which the ledger's own link says.
fn chapter_lede(chapter:&Value)->(String,Vec<String>) {
    let attr=|name:&str|chapter.get_attr(name).ok().filter(|value|!value.is_undefined()&&!value.is_none());
    let mut lede=attr("headline").map(|value|value.to_string()).unwrap_or_default();
    let paragraphs:Vec<String>=attr("paragraphs").and_then(|value|value.try_iter().ok().map(|items|items.map(|item|item.to_string()).collect())).unwrap_or_default();
    let inner=|paragraph:&str|->Option<(Option<String>,String)> {
        let (before,rest)=paragraph.split_once("<p>")?;
        // The paragraph's words, without the chips that follow them: the ledger lists the outings itself.
        let text=rest.split_once("</p>").map_or(rest,|(text,_)|text);
        let chips=["<span class=\"fights\"","<p class=\"fights\"","<div class=\"fights\"","<a class=\"chip"].into_iter().filter_map(|marker|text.find(marker)).min();
        let text=chips.map_or(text,|at|text[..at].trim_end());
        let head=before.strip_prefix("<h3>").and_then(|rest|rest.split_once("</h3>")).map(|(head,_)|head.to_owned());
        Some((head,text.to_owned()))
    };
    let mut remarks=Vec::new();
    for (at,paragraph) in paragraphs.iter().enumerate() {
        let Some((head,text))=inner(paragraph) else {continue;};
        if at==0 {if !lede.is_empty() {lede.push(' ');}lede.push_str(&text);}
        else if let Some(head)=head {remarks.push(format!("<strong>{head}</strong> {text}"));}
    }
    (lede,remarks)
}
