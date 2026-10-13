//! The front page of a tab: the one claim the stretch makes, the few figures under it, and the
//! stories, finds and losses worth reading first. Everything else a tab holds is a destination
//! the guide opens, so the page stays the length of a screen or two.
//!
//! The words here are the page's own and not the telling pack's: a run saved before a template
//! was written carries the pack it was made with, and the front page must still be told.
use std::collections::{BTreeMap,BTreeSet};
use minijinja::{context,Value};
use a2_analysis::{floors,timeline::RaidStep};
use a2_base::SimTime;
use a2_base::ids::{EventId,LocationId};
use super::assets::html;
use super::sheets::{Ctx,Ref};
use super::works::{capital,Shelf};
use super::{escape,rich_in,Chapter,FloorState,Tab};

/// The most stories told by their headings under the lead, finds listed and losses listed.
const ALSO_TOLD:usize=3;
const WORTH_NOTING:usize=5;
const LOSSES:usize=5;
/// The most places listed under a floor's account before the rest are counted.
const PLACES:usize=5;
/// The most lines of how a floor fell.
const THE_FALL:usize=5;

/// The key of the sheet a destination of the tab opens as: the script builds it from the destination's section.
pub(super) fn opens(destination:&str)->String {format!("section-{destination}")}

/// A number as the title says it: in words up to twelve, in figures past that.
fn count(number:usize)->String {a2_base::prose::number_word(number)}

/// A story of the tab: its chapter, and where and when it happened as the events it rests on say.
pub(super) struct Story<'c> {pub(super) index:usize,pub(super) chapter:&'c Chapter,pub(super) place:Option<LocationId>,pub(super) first:u32,pub(super) last:u32}

impl Ctx<'_> {
    /// The place most of a chapter's events happened at, and the first and last day among them.
    pub(super) fn span_of(&self,chapter:&Chapter)->(Option<LocationId>,u32,u32) {
        let events:Vec<EventId>=chapter.paragraphs.iter().flat_map(|paragraph|paragraph.evidence.iter().copied()).collect();
        let world=&self.saved.world;
        let events:Vec<_>=events.into_iter().filter(|id|id.index()<world.chronicle.len()).map(|id|&world.chronicle[id.index()]).collect();
        let mut at:BTreeMap<LocationId,usize>=BTreeMap::new();
        for event in &events {*at.entry(event.location).or_default()+=1;}
        let place=at.into_iter().max_by_key(|(place,seen)|(*seen,std::cmp::Reverse(*place))).map(|(place,_)|place);
        let first=events.iter().map(|event|event.time.day()).min().unwrap_or(0);
        let last=events.iter().map(|event|event.time.day()).max().unwrap_or(0);
        (place,first,last)
    }
    /// Where and when a story was, as its heading's detail: "Tolbana · days 33 to 52".
    pub(super) fn where_and_when(&self,story:&Story,with_floor:bool)->String {
        let mut parts=Vec::new();
        if let Some(place) = story.place {
            parts.push(self.mention(Ref::Location(place)));
            if with_floor&&let Some(floor)=floors::of_location(&self.saved.content,place) {parts.push(format!("floor {}",floor.number));}
        }
        if story.last>story.first {parts.push(format!("days {} to {}",story.first,story.last));} else if story.first>0 {parts.push(format!("day {}",story.first));}
        parts.join(" · ")
    }
}

/// What the stretch claims, as the one sentence the page is titled by.
fn claim(ctx:&Ctx,tab:&Tab)->String {
    let (world,content)=(&ctx.saved.world,&ctx.saved.content);
    let clears=floors::clears(world,content);
    let fallen:Vec<_>=clears.iter().filter(|clear|tab.floor.is_none_or(|floor|clear.floor==floor)).collect();
    let dead=ctx.deaths_in(tab.scope()).len();
    let days=match tab.since {Some(since)=>world.time.day().saturating_sub(since.time.day()),None=>world.time.day()};
    let died=if dead==0 {"nobody died".to_owned()} else {format!("{} died",count(dead))};
    let floors_said=match fallen.len() {0=>"No floor fell".to_owned(),1=>"One floor fell".to_owned(),number=>format!("{} floors fell",capital(&count(number)))};
    format!("{floors_said} in {}, and {died}",super::works::plural(i64::from(days),"day","days"))
}

/// A fact under the title: a label and its value, which is markup.
fn fact(label:&str,value:impl Into<String>)->Value {context! {k=>label,v=>html(value.into())}}

/// The chapters of the tab that tell a story, in the order the tab tells them.
pub(super) fn stories(tab:&Tab,chapters:&[Chapter])->Vec<usize> {
    let telling=&tab.saved.world.telling;
    let kept:Vec<String>=["front-title","records-title","gazette-title","meanwhile-title"].iter().filter_map(|name|telling.template(name).map(|template|template.text.clone())).collect();
    chapters.iter().enumerate().filter(|(_,chapter)|!kept.contains(&chapter.title)&&!matches!(chapter.title.as_str(),"Overview"|"Ending")).map(|(index,_)|index).collect()
}

/// Whether a chapter tells nothing the lead does not: every event it rests on is one the lead rests on too.
/// A chapter that rests on nothing is not a retelling.
pub(super) fn restates(lead:&Chapter,other:&Chapter)->bool {
    let held:BTreeSet<EventId>=lead.paragraphs.iter().flat_map(|paragraph|paragraph.evidence.iter().copied()).collect();
    let mut evidence=other.paragraphs.iter().flat_map(|paragraph|paragraph.evidence.iter()).peekable();
    evidence.peek().is_some()&&evidence.all(|id|held.contains(id))
}

/// The lead story, the others as headings, and how many more there are; and who died in the lead, whom the list of losses leaves to it.
/// The lead is the story of the clearest loss, the one with the most mourners, and else the first story told.
fn told(ctx:&Ctx,tab:&Tab,chapters:&[Chapter],link:&dyn Fn(usize)->Option<String>)->(Value,Value,Vec<a2_base::ids::PlayerId>) {
    let order=stories(tab,chapters);
    let all:Vec<Story>=order.iter().map(|&index|{let chapter=&chapters[index];let (place,first,last)=ctx.span_of(chapter);Story {index,chapter,place,first,last}}).collect();
    let dead_in=|story:&Story|{
        let world=&ctx.saved.world;
        let mut dead:Vec<_>=story.chapter.paragraphs.iter().flat_map(|paragraph|paragraph.evidence.iter()).filter(|id|id.index()<world.chronicle.len()).map(|id|&world.chronicle[id.index()])
            .filter(|event|ctx.saved.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::Death)).filter_map(|event|event.actors.first().copied()).collect::<Vec<_>>();
        dead.sort();dead.dedup();dead
    };
    let told=ctx.run();
    // The clearest loss is a story that ends in a death, told most fully, and among those the one most mourned.
    let weight=|story:&Story|(!dead_in(story).is_empty(),story.chapter.paragraphs.iter().filter(|paragraph|!paragraph.evidence.is_empty()).count(),dead_in(story).iter().filter_map(|id|told.cards.get(id)).map(|card|card.mourners).max().unwrap_or(0));
    let Some(lead_at)=(0..all.len()).max_by_key(|at|(weight(&all[*at]),std::cmp::Reverse(*at))) else {return (Value::from(()),Value::from(()),Vec::new());};
    let lead=&all[lead_at];
    // A paragraph that rests on nothing is the chapter's own account of where and who, which the line above the title says.
    let told_paragraphs:Vec<_>=lead.chapter.paragraphs.iter().filter(|paragraph|!paragraph.evidence.is_empty()&&!paragraph.text.starts_with('\0')).collect();
    let told_paragraphs=if told_paragraphs.is_empty() {lead.chapter.paragraphs.iter().take(1).collect()} else {told_paragraphs};
    let paragraphs:Vec<String>=told_paragraphs.into_iter().take(4).map(|paragraph|format!("<p>{}</p>",rich_in(ctx,&paragraph.text,link))).collect();
    let lead_value=context! {
        kind=>html(ctx.where_and_when(lead,true)),title=>lead.chapter.title.clone(),key=>opens(&format!("chapter-{}",lead.index)),
        paragraphs=>paragraphs.into_iter().map(html).collect::<Vec<_>>(),
    };
    let rest:Vec<&Story>=all.iter().enumerate().filter(|(at,story)|*at!=lead_at&&!restates(lead.chapter,story.chapter)).map(|(_,story)|story).collect();
    let rows:Vec<Value>=rest.iter().take(ALSO_TOLD).map(|story|context! {title=>story.chapter.title.clone(),key=>opens(&format!("chapter-{}",story.index)),detail=>html(ctx.where_and_when(story,false))}).collect();
    let left=rest.len().saturating_sub(ALSO_TOLD);
    let more=(left>0).then(||context! {said=>format!("and {left} more {}",if left==1 {"story"} else {"stories"}),key=>opens("stories")});
    // The people the lead names are told in it; so are those who struck a floor's last blow, whom the floor's tab tells.
    let mut spared=dead_in(lead);
    for paragraph in lead.chapter.paragraphs.iter().take(4) {
        for token in paragraph.text.split('\0').skip(1).step_by(2) {
            if let Some(id)=token.strip_prefix('P').and_then(|id|id.parse().ok()) {spared.push(a2_base::ids::PlayerId(id));}
        }
    }
    for clear in floors::clears(&ctx.saved.world,&ctx.saved.content) {
        if let Some((striker,_))=a2_analysis::episodes::fall_at(&ctx.saved.world,&ctx.saved.content,clear.event.index()).and_then(|fall|fall.struck) {spared.push(striker);}
    }
    (lead_value,context! {rows,more},spared)
}

/// The finds worth noting: the best of each field, events and works together, by the day they happened.
fn noting(ctx:&Ctx,tab:&Tab)->Value {
    let within=|time:SimTime|tab.since.is_none_or(|since|time>since.time);
    // The finds that name gear come first, the rarest gear first and the most notable among equals; the five chosen are told by day.
    let mut ranked:Vec<(bool,bool,std::cmp::Reverse<Option<usize>>,std::cmp::Reverse<i64>,SimTime,EventId,String)>=Vec::new();
    for shelf in [Shelf::Events,Shelf::Works] {
        for (event,time) in ctx.listed_works(shelf).into_iter().filter(|(_,time)|within(*time)) {
            let told=ctx.told_event(ctx.chronicled(event));
            // The rarity of the gear the event is of, the rarest first: a rare find is worth more of a reader's notice than a plain one.
            let rarity=ctx.chronicled(event).item.map(|item|{
                let kind=ctx.saved.world.items[item.index()].kind;
                a2_content::ItemRarity::ALL.iter().position(|known|*known==ctx.saved.content.items[kind.index()].rarity).expect("every rarity is listed")
            });
            ranked.push((rarity.is_none(),false,std::cmp::Reverse(rarity),std::cmp::Reverse(ctx.work_score(event)),time,event,told));
        }
    }
    ranked.sort();
    let left=ranked.len().saturating_sub(WORTH_NOTING);
    let mut chosen:Vec<(SimTime,EventId,String)>=ranked.into_iter().take(WORTH_NOTING).map(|(_,_,_,_,time,event,told)|(time,event,told)).collect();
    chosen.sort();
    if chosen.is_empty() {return Value::from(());}
    let rows:Vec<Value>=chosen.iter().map(|(time,event,told)|context! {
        when=>format!("Day {}",time.day()),told=>html(told.clone()),tag=>ctx.work_label(*event),
    }).collect();
    let more=(left>0).then(||context! {said=>format!("and {left} more"),key=>opens("records")});
    context! {rows,more}
}

/// The people who fell with the most mourning, in the order they fell.
fn losses(ctx:&Ctx,tab:&Tab,spared:&[a2_base::ids::PlayerId])->Value {
    let dead=ctx.deaths_in(tab.scope());
    let told=ctx.run();
    let mut ranked:Vec<_>=dead.iter().filter(|(_,id)|!spared.contains(id)).collect();
    ranked.sort_by_key(|(at,id)|(std::cmp::Reverse(told.cards[id].mourners),*at,*id));
    let shown:Vec<_>={let mut top:Vec<_>=ranked.into_iter().take(LOSSES).collect();top.sort();top};
    if shown.is_empty() {return Value::from(());}
    let rows:Vec<Value>=shown.iter().map(|(at,id)| {
        let card=&told.cards[id];
        // The row is dated, so the headline's own clock and day are not said again.
        let headline=without_when(&card.headline);
        let tag=(card.mourners>0).then(||format!("mourned by {}",card.mourners));
        context! {when=>format!("Day {}",at.day()),told=>html(rich_in(ctx,&headline,&|_|None)),tag}
    }).collect();
    let left=dead.len().saturating_sub(rows.len());
    let more=(left>0).then(||context! {said=>format!("and {left} more on the Monument"),key=>opens("monument")});
    context! {rows,more}
}

/// A death's headline without the clock and the day it ends on: "X fell to Y in Z at 14:05 on day 25." is dated by its row.
pub(super) fn without_when(headline:&str)->String {
    let Some(at)=headline.find(" at ") else {return headline.to_owned();};
    let Some(on)=headline[at..].find(" on day ") else {return headline.to_owned();};
    let after=&headline[at+on+" on day ".len()..];
    let digits=after.chars().take_while(char::is_ascii_digit).count();
    format!("{}{}",&headline[..at],&after[digits..])
}

/// The front page of the world: the claim, the figures, the stories, the finds, the losses and the days drawn once.
pub(super) fn world(ctx:&Ctx,tab:&Tab,chapters:&[Chapter],link:&dyn Fn(usize)->Option<String>,ending:Option<String>,strip:String,flow:String)->Value {
    let (world,content)=(&ctx.saved.world,&ctx.saved.content);
    let clears=floors::clears(world,content);
    let mut facts=Vec::new();
    // The next floor's boss is the one thing the run has still to do.
    // Where the page has already said that the run stopped short with a boss behind its door, the boss is not said again.
    if let Some(boss)=floors::frontier(content,&clears).and_then(|floor|floor.boss) {facts.push(fact("Still to fall",ctx.mention(Ref::Boss(boss))));}
    let bands=ctx.scoped_bands(tab.scope()).len();
    if bands>0 {facts.push(fact("Bands founded",bands.to_string()));}
    let crime=super::crime::tally(ctx,tab.scope());
    if crime.thefts>0 {facts.push(fact("Thefts",if crime.got_away>0 {format!("{}, {} got away",crime.thefts,crime.got_away)} else {crime.thefts.to_string()}));}
    if crime.duels>0 {facts.push(fact("Duels",crime.duels.to_string()));}
    // The lead's own dead are told in the lead.
    let (lead,also,spared)=told(ctx,tab,chapters,link);
    context! {
        kind=>format!("The world · seed {}",tab.saved.meta.seed),title=>html(claim(ctx,tab)),facts,lead,also,ending=>ending.map(html),noting=>noting(ctx,tab),losses=>losses(ctx,tab,&spared),
        strip=>html(strip),flow=>html(flow),
    }
}

/// How a floor's boss stands: fallen on a day by a blow and a company, or not yet.
pub(super) fn floor(ctx:&Ctx,tab:&Tab,link:&dyn Fn(usize)->Option<String>,ending:Option<String>,map:String)->Value {
    let (world,content)=(&ctx.saved.world,&ctx.saved.content);
    let number=tab.floor.expect("a floor's front page is of a floor");
    let definition=tab.definition();
    let boss=definition.and_then(|floor|floor.boss);
    let boss_link=boss.map(|boss|ctx.mention(Ref::Boss(boss)));
    let timeline=ctx.world_timeline();
    let on_floor=|place:LocationId|definition.is_some_and(|floor|floor.locations.contains(&place));
    let marches=|step:RaidStep|timeline.raids.iter().filter(|mark|mark.step==step&&on_floor(mark.location)&&tab.tells(mark.time)).count();
    let (mustered,went_in)=(marches(RaidStep::Mustered),marches(RaidStep::Fought));
    let mut facts=Vec::new();
    let (title,rows)=match (tab.state,boss) {
        (FloorState::Cleared {boss},_)=>{
            let clear=floors::clears(world,content).into_iter().find(|clear|clear.boss==boss).expect("a cleared floor has its clear");
            let fall=a2_analysis::episodes::fall_at(world,content,clear.event.index());
            if let Some(fall)=&fall {
                if let Some((striker,_))=fall.struck {facts.push(fact("Last blow",ctx.mention(Ref::Player(striker))));}
                facts.push(fact("Led by",ctx.mention(Ref::Player(fall.leader))));
            }
            if mustered>0 {facts.push(fact("Marches mustered",format!("{mustered}, {}",match went_in {0=>"none went in".to_owned(),1=>"one went in".to_owned(),n=>format!("{} went in",count(n))})));}
            let rows:Vec<Value>=fall.map(|fall|{
                let said=super::told::fall_said(&ctx.saved,&fall);
                sentences(&said).into_iter().take(THE_FALL).map(|sentence|context! {when=>format!("Day {}",clear.time.day()),told=>html(rich_in(ctx,&sentence,link))}).collect()
            }).unwrap_or_default();
            (format!("{} fell on day {}",boss_link.unwrap_or_default(),clear.time.day()),rows)
        },
        (FloorState::Unfinished,_)=>{
            // What the boss asks of those who go in, who guards its door and what it holds.
            if let Some(def)=boss.map(|boss|&content.bosses[boss.index()]) {
                if def.raid_min_level>0||def.raid_min_size>0 {facts.push(fact("The boss asks",format!("level {}, a raid of {}",def.raid_min_level,def.raid_min_size)));}
                facts.push(fact("Guarded by",ctx.mention(Ref::Monster(def.sentinel))));
                facts.push(fact("Reward",ctx.mention(Ref::Kind(def.reward))));
            }
            facts.push(fact("Marches mustered",format!("{mustered}, {}",match went_in {0=>"none went in".to_owned(),1=>"one went in".to_owned(),n=>format!("{} went in",count(n))})));
            let said=match (boss_link,went_in) {(Some(boss),0)=>format!("Nobody has fought {boss}"),(Some(boss),_)=>format!("{boss} still stands"),(None,_)=>format!("Floor {number} still stands")};
            (said,Vec::new())
        },
    };
    // The places of the floor, the busiest first, each with what lives there and how often it was hunted by the tab's moment: the
    // place's own sheet and the map read the same figures.
    let figures=ctx.place_figures();
    let mut places:Vec<(u32,LocationId)>=definition.map(|floor|floor.locations.iter().filter(|place|content.locations[place.index()].encounter_table.is_some()).map(|place|(figures[place.index()].hunts,*place)).collect()).unwrap_or_default();
    places.sort_by_key(|(hunts,place)|(std::cmp::Reverse(*hunts),*place));
    let left=places.len().saturating_sub(PLACES);
    let listed:Vec<Value>=places.iter().take(PLACES).map(|(hunts,place)| {
        let table=content.locations[place.index()].encounter_table.expect("listed places have encounters");
        let groups=&content.encounter_tables[table.index()].groups;
        // A creature meets in more than one group is named once.
        let mut kinds:Vec<_>=groups.iter().map(|group|group.monster).collect();
        let mut seen=std::collections::BTreeSet::new();
        kinds.retain(|kind|seen.insert(*kind));
        let creatures=kinds.iter().take(2).map(|kind|ctx.mention(Ref::Monster(*kind))).collect::<Vec<_>>().join(" ");
        let rest=kinds.len().saturating_sub(2);
        let creatures=if rest>0 {format!("{creatures} and {rest} more")} else {creatures};
        context! {name=>html(ctx.mention(Ref::Location(*place))),creatures=>html(creatures),hunts=>super::works::plural(i64::from(*hunts),"hunt","hunts")}
    }).collect();
    context! {
        kind=>format!("Floor {number}"),title=>html(title),ending=>ending.map(html),facts,map=>html(map),
        fall=>rows,places=>listed,places_more=>(left>0).then(||format!("and {left} more {}",if left==1 {"place"} else {"places"})),places_key=>opens("places"),
    }
}

/// A told paragraph as its sentences, which a token's own words never split.
fn sentences(text:&str)->Vec<String> {
    let mut out=Vec::new();let mut current=String::new();let mut token=false;
    let mut chars=text.chars().peekable();
    while let Some(letter)=chars.next() {
        current.push(letter);
        if letter=='\0' {token= !token;}
        if !token&&matches!(letter,'.'|'!'|'?')&&chars.peek().is_none_or(|next|next.is_whitespace()) {
            out.push(current.trim().to_owned());current.clear();
        }
    }
    if !current.trim().is_empty() {out.push(current.trim().to_owned());}
    out.retain(|sentence|!escape(sentence).is_empty());
    out
}
