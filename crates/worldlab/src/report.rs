//! A read-only world history with inspectable entities and no external assets.
use std::cell::Cell;
use std::collections::{BTreeMap,BTreeSet};
use std::fmt::Write;
use std::sync::Arc;
use std::time::{Duration,Instant};
use a2_analysis::{biography::BiographyIndex,floors::{self,Clear},history,stories::{Recognised,Teller},told::{Entity,Told}};
use a2_base::{SimTime,ids::{BossId,EventId,ExpeditionId,LocationId,PlayerId}};
use a2_content::FloorDef;
use a2_sim::{World,state::{ChronicleEvent,EndReason}};
use crate::storage::SavedRun;
mod assets;
mod anchors;
mod bands;
mod cards;
mod craft;
mod crime;
mod effects;
mod folds;
mod lives;
mod board;
mod whimsy;
mod work_bouts;
mod nerve;
mod panels;
mod person;
mod codex;
mod icons;
mod economy;
mod expedition;
mod fight;
mod sheets;
mod livelihood;
mod works;
mod things;
mod ties;
mod timeline;
mod facts;
mod why;
mod knowledge;
mod renown;
mod places;
mod strata;
mod presentation;
mod monument;
mod threads;
pub mod prose;
pub use assets::Assets;
use assets::html;
use minijinja::context;
use codex::{Term,Word};
use sheets::{Ctx,Moment,Ref,Template};

/// `counts` says the paragraph is a count over the whole run, which rests on no one event.
struct ChapterParagraph {text:String,evidence:Vec<EventId>,counts:bool}
/// `set` is where and when a chapter's story began, for the chapters that are one story among several told alike.
struct Chapter {title:String,paragraphs:Vec<ChapterParagraph>,set:Option<(LocationId,u32)>}
/// The chips one section of the page (a chapter, a paragraph of a life) has offered so far, so that each fight, notable
/// work and outing is offered once there however many of its lines rest on the same events.
#[derive(Default)]
pub(in crate::report) struct Shown {fights:BTreeSet<usize>,works:BTreeSet<EventId>,outings:BTreeSet<ExpeditionId>}
impl Shown {
    /// An outing the section has told in its own words, which a chip would only say again.
    pub(in crate::report) fn told_outing(&mut self,outing:ExpeditionId) {self.outings.insert(outing);}
}
impl Ctx<'_> {
    /// Chips for what some evidence rests on that this section has not offered yet: kept fights, notable works, then outings.
    pub(in crate::report) fn chips(&self,evidence:&[EventId],shown:&mut Shown)->String {
        self.fights(evidence,&mut shown.fights)+&self.work_chips_new(evidence,&mut shown.works)+&self.expedition_chips(evidence,&mut shown.outings)
    }
}
impl Chapter {
    fn new(title:impl Into<String>)->Self {Self {title:title.into(),paragraphs:vec![],set:None}}
    fn add(&mut self,text:String,events:impl IntoIterator<Item=EventId>) {
        self.paragraphs.push(ChapterParagraph {text,evidence:events.into_iter().collect(),counts:false});
    }
    fn add_counts(&mut self,text:String) {self.paragraphs.push(ChapterParagraph {text,evidence:Vec::new(),counts:true});}
}
fn escape(text:&str)->String {
    let mut out=String::with_capacity(text.len());
    assets::escape_into(&mut out,text).expect("string write");
    out
}
/// Digits in groups of three, so experience totals scan at a glance.
fn grouped(value:u64)->String {
    let digits=value.to_string();
    digits.as_bytes().rchunks(3).rev().map(|group|std::str::from_utf8(group).expect("ASCII digits")).collect::<Vec<_>>().join(",")
}
fn readable(text:&str)->String {text.replace('-'," ")}
fn proper_name(text:&str)->String {
    readable(text).split_whitespace().enumerate().map(|(index,word)| {
        if index>0&&matches!(word,"of"|"the"|"and") {return word.to_owned();}
        let mut letters=word.chars();let first=letters.next().expect("nonempty word");
        first.to_uppercase().chain(letters).collect::<String>()
    }).collect::<Vec<_>>().join(" ")
}
/// How many whole days without a death make the first one a premise ("Nobody died for 26 days. Then Lind did.") and not an opening detail.
const QUIET_DAYS_A_PREMISE:u32=4;
/// A telling-pack template with its tokens put in.
fn told_template(tab:&Tab,name:&str,values:&[(&str,String)])->String {
    let mut text=tab.saved.world.telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text.clone();
    for (token,value) in values {text=text.replace(token,value);}
    text
}
fn names(_saved:&SavedRun,actors:&[PlayerId])->String {
    let pills:Vec<_>=actors.iter().map(|id|ptok(*id)).collect();
    match pills.as_slice() {[]=>"the players".into(),[one]=>one.clone(),[first,second]=>format!("{first} and {second}"),_=>format!("{} and {}",pills[..pills.len()-1].join(", "),pills.last().expect("nonempty cast"))}
}
fn ptok(id:PlayerId)->String {format!("\0P{}\0",id.0)}
fn ltok(id:LocationId)->String {format!("\0L{}\0",id.0)}
fn btok(id:BossId)->String {format!("\0B{}\0",id.0)}
/// A word of the chapter's own that is a term of the game: `label` is what the sentence
/// says, and the term is what it opens.
fn wtok(word:Word,label:&str)->String {format!("\0W{}:{label}\0",Word::ALL.iter().position(|known|*known==word).expect("every word is listed"))}
fn ctok(career:a2_base::ids::CareerId,label:&str)->String {format!("\0C{}:{label}\0",career.0)}
// Inline tokens (`\0P3\0`, `\0W0:level\0`) become links in `rich`; text segments are
// escaped there and tokens never pass through `escape`. A token may carry the words the
// sentence uses after a colon; without them the link reads as the thing's own name.
fn token_ref(token:&str)->(Ref,Option<&str>) {
    let (kind,rest)=token.split_at(1);
    let (raw,label)=match rest.split_once(':') {Some((raw,label))=>(raw,Some(label)),None=>(rest,None)};
    let target=match kind {
        "P"=>Ref::Player(PlayerId(raw.parse().expect("player token carries an ID"))),
        "L"=>Ref::Location(LocationId(raw.parse().expect("location token carries an ID"))),
        "B"=>Ref::Boss(BossId(raw.parse().expect("boss token carries an ID"))),
        "W"=>Ref::Term(Term::Word(Word::ALL[raw.parse::<usize>().expect("word token carries an index")])),
        "C"=>Ref::Term(Term::Career(a2_base::ids::CareerId(raw.parse().expect("career token carries an ID")))),
        _=>panic!("unknown entity token {token}"),
    };
    (target,label)
}
fn rich(ctx:&Ctx,text:&str)->String {
    let mut out=String::new();let mut token=false;
    for part in text.split('\0') {
        if token {
            let (target,label)=token_ref(part);
            out.push_str(&match label {Some(label)=>ctx.mention_as(target,label),None=>ctx.mention(target)});
        } else {out.push_str(&escape(part));}
        token= !token;
    }
    out
}
fn gear_name(saved:&SavedRun,item:a2_base::ids::ItemId)->String {
    let instance=&saved.world.items[item.index()];
    let kind=&saved.content.items[instance.kind.index()].name;
    if instance.plus>0 {format!("{} +{}",proper_name(kind),instance.plus)} else {proper_name(kind)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Standing {rank:usize,xp:u64,strength:u8}
struct Standings {order:Vec<PlayerId>,players:Vec<Standing>}
impl Standings {
    fn new(saved:&SavedRun)->Self {
        let xp:Vec<_>=saved.world.players.iter().map(|player| {
            saved.content.tuning.total_xp(player.body.level,player.body.xp)
        }).collect();
        let mut order:Vec<_>=saved.world.players.iter().map(|player|player.id).collect();
        order.sort_by_key(|id|(std::cmp::Reverse(xp[id.index()]),*id));
        let highest=xp.iter().copied().max().unwrap_or(0);
        let mut players=vec![Standing {rank:0,xp:0,strength:0};xp.len()];
        for (index,id) in order.iter().enumerate() {
            // Presentation tiers express experience relative to this population.
            let strength=(xp[id.index()]*4).checked_div(highest).map_or(0,|share|u8::try_from(share).expect("strength is at most four"));
            players[id.index()]=Standing {rank:index+1,xp:xp[id.index()],strength};
        }
        Self {order,players}
    }
}
fn rarity_name(rarity:a2_content::ItemRarity)->&'static str {
    match rarity {
        a2_content::ItemRarity::Poor=>"poor",a2_content::ItemRarity::Common=>"common",
        a2_content::ItemRarity::Uncommon=>"uncommon",a2_content::ItemRarity::Rare=>"rare",
        a2_content::ItemRarity::Epic=>"epic",a2_content::ItemRarity::Legendary=>"legendary",
    }
}
fn kind<'a>(saved:&'a SavedRun,event:&ChronicleEvent)->&'a str {&saved.content.chronicle_kinds[event.kind.index()].name}
fn events<'a>(saved:&'a SavedRun,name:&str)->Vec<&'a ChronicleEvent> {
    saved.world.chronicle.iter().filter(|event|kind(saved,event)==name).collect()
}
/// Told words as a chapter writes them: what they name as the tokens `rich` makes links of.
fn tokens(told:&Told)->String {
    let mut text=String::new();let mut at=0;
    for mention in &told.mentions {
        text.push_str(&told.text[at..mention.range.start]);at=mention.range.end;
        let label=&told.text[mention.range.clone()];
        text.push_str(&match mention.entity {Entity::Player(id)=>ptok(id),Entity::Location(id)=>ltok(id),Entity::Boss(id)=>btok(id),Entity::Career(id)=>ctok(id,label),_=>label.to_owned()});
    }
    text.push_str(&told.text[at..]);text
}
/// What the story pack's storylets say in one chapter of a tab. Each line is said of the
/// one match of its storylet that rests on the most significant events, among those some
/// of whose evidence happened in the stretch the tab tells. Says how many lines it added.
fn recognised(tab:&Tab,scores:&[i64],chapter:a2_story::Chapter,into:&mut Chapter)->usize {
    let saved=&tab.saved;let teller=Teller {program:&saved.story_program,world:&saved.world,content:&saved.content};
    let weight=|matched:&a2_story::StoryMatch|matched.evidence.iter().take(8).map(|id|scores[id.index()]).sum::<i64>();
    let mut added=0;
    // The weightiest story leads its chapter, so a page that has room for few tells the ones that rest on the most.
    let mut best=Vec::new();
    for pattern in 0..saved.story.definition.patterns.len() {
        let pattern=u16::try_from(pattern).expect("a story pack's storylets fit their index");
        let Some(matched)=saved.recognised.matches.iter().filter(|matched|matched.pattern==pattern&&!matched.repeat&&matched.evidence.iter().any(|id|tab.tells(saved.world.chronicle[id.index()].time)))
            .min_by_key(|matched|(std::cmp::Reverse(weight(matched)),matched.completed,matched.cast.clone())) else{continue;};
        best.push((pattern,matched));
    }
    best.sort_by_key(|(pattern,matched)|(std::cmp::Reverse(weight(matched)),*pattern));
    for (pattern,matched) in best {
        for line in saved.story_program.history(pattern).iter().filter(|line|line.chapter==chapter) {
            into.add(tokens(&teller.say(matched,&line.pieces,&[])),matched.evidence.iter().take(8).copied());added+=1;
        }
    }
    added
}

/// The title of the chapter that holds the counts the threads leave out.
fn threads_title(tab:&Tab)->String {tab.saved.world.telling.template("records-title").map_or_else(||"Records".to_owned(),|template|template.text.clone())}

/// How a tab's floor stood at the tab's moment.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum FloorState {Cleared {boss:BossId},Unfinished}

/// One tab of the history: the run as it stood at one moment, and the stretch of it the
/// tab tells. A completed floor's tab stands at the minute its boss fell and tells what
/// happened since the floor below fell. A floor the run stopped on without completing
/// stands at the end of the run. The world tab stands at the end of the run too and tells
/// all of it, whatever floors it climbed.
struct Tab {
    /// The tab's name in the page's address and on the panels it shows.
    key:String,
    /// The one floor told, or none for the world tab: the whole run, in a pack with floors
    /// or without.
    floor:Option<u8>,
    /// The highest floor the run had reached at the tab's moment. It bounds the floors the
    /// tab's maps and guide know of; a floor's tab reaches that floor and no higher.
    reached:Option<u8>,
    state:FloorState,
    /// The fall of the floor the tab before this one tells; nothing before the first floor
    /// and nothing for the world.
    since:Option<Clear>,
    /// The world tab is last: it stands at the end of the run, is the one shown first, and
    /// the one a bare name in the address means.
    last:bool,
    /// The run's packs with the world of this tab's moment.
    saved:SavedRun,
}
/// What one tab tells: the stretch of time it covers and, for a floor, the places that are its
/// own. A tab holds the whole world as it stood at its moment, so a section that lists
/// history asks the scope what belongs to the tab rather than listing everything.
#[derive(Clone,Copy)]
pub(super) struct Scope<'a> {since:Option<SimTime>,places:Option<&'a [LocationId]>}
impl Scope<'_> {
    /// The whole run, every place: a history that is not one floor's.
    pub(super) const WHOLE:Scope<'static>=Scope {since:None,places:None};
    /// Whether something recorded at `time` is in the stretch told.
    pub(super) fn tells(&self,time:SimTime)->bool {self.since.is_none_or(|since|time>since)}
    /// Whether `place` is one of the floor's own, or any place is when no floor is told.
    pub(super) fn holds(&self,place:LocationId)->bool {self.places.is_none_or(|places|places.contains(&place))}
    /// The minute the stretch told begins after, where it does not begin with the run.
    pub(super) fn since(&self)->Option<SimTime> {self.since}
    /// Whether the stretch told is only part of the run, so counts of the whole run do not fit it.
    pub(super) fn is_partial(&self)->bool {self.since.is_some()}
}
impl Tab {
    fn scope(&self)->Scope<'_> {Scope {since:self.since.map(|fall|fall.time),places:self.definition().map(|floor|&floor.locations[..])}}
    /// Whether something recorded at `time` is in the stretch this tab tells.
    fn tells(&self,time:SimTime)->bool {self.since.is_none_or(|since|time>since.time)}
    fn events(&self,name:&str)->Vec<&ChronicleEvent> {events(&self.saved,name).into_iter().filter(|event|self.tells(event.time)).collect()}
    fn definition(&self)->Option<&FloorDef> {self.floor.and_then(|number|self.saved.content.floors.iter().find(|floor|floor.number==number))}
    /// What the tab is called on the tab bar, and the line under it.
    fn label(&self)->(String,String) {
        let day=self.saved.world.time.day();
        let name=match self.floor {Some(floor)=>format!("Floor {floor}"),None=>"World".into()};
        (name,match self.state {FloorState::Cleared {..}=>format!("cleared day {day}"),FloorState::Unfinished if self.floor.is_some()=>format!("unfinished · day {day}"),FloorState::Unfinished=>format!("day {day}")})
    }
    /// A floor's tab stands where its boss fell, unless the run stopped on it; the world stands at the end.
    fn moment(&self)->Moment {match (self.state,self.floor) {(FloorState::Cleared {..},Some(floor))=>Moment::FloorFell(floor),_=>Moment::End}}
    /// The page address of a chapter of this tab. The last tab's names stand bare; an
    /// earlier tab's are under the tab's own.
    fn anchor(&self,chapter:usize)->String {self.anchor_of(&format!("chapter-{chapter}"))}
    /// The page address of a named part of this tab, on the same terms.
    fn anchor_of(&self,part:&str)->String {if self.last {part.to_owned()} else {format!("{}/{part}",self.key)}}
}

/// The run's packs with another moment's world: the run as it stood then.
fn standing(saved:&SavedRun,world:&World)->SavedRun {
    // A match rests only on events up to the one that completed it, so the matches of an earlier moment are those completed by then.
    let matches=saved.recognised.matches.iter().filter(|matched|matched.completed.index()<world.chronicle.len()).cloned().collect();
    let recognised=Recognised::from_matches(&saved.story_program,world,&saved.content,matches);
    SavedRun {release:saved.release.clone(),decisions:saved.decisions.clone(),root:saved.root.clone(),meta:saved.meta.clone(),content:saved.content.clone(),battle:saved.battle.clone(),text:saved.text.clone(),story:saved.story.clone(),codex:saved.codex.clone(),story_program:saved.story_program.clone(),recognised,world:world.clone(),inputs:Vec::new(),floors:Vec::new()}
}

/// The tabs of a run, in order: one for each floor completed, the floor the run was on when
/// it stopped if anything was recorded after the last completion, and last the world.
pub(crate) fn tabs(saved:&SavedRun)->Vec<Tab> {
    let content=&saved.content;let completed=floors::clears(&saved.world,content);
    let mut tabs=Vec::new();let mut since=None;
    for (index,clear) in completed.iter().enumerate() {
        // A run saved inside the minute of a clear has no settled world for it but its last.
        let world=match saved.floors.get(index) {
            Some(stored)=>{assert_eq!((stored.floor,stored.time),(clear.floor,clear.time),"the stored floors are the completed floors in order");&stored.world},
            None=>{assert_eq!(saved.world.time,clear.time,"floor {}'s world at its completion is stored with the run",clear.floor);&saved.world},
        };
        tabs.push(Tab {key:format!("floor-{}",clear.floor),floor:Some(clear.floor),reached:Some(clear.floor),state:FloorState::Cleared {boss:clear.boss},since,last:false,saved:standing(saved,world)});
        since=Some(*clear);
    }
    let frontier=floors::frontier(content,&completed).map(|floor|floor.number);
    if let Some(floor)=frontier&&since.is_none_or(|last|saved.world.time>last.time) {
        tabs.push(Tab {key:format!("floor-{floor}"),floor:Some(floor),reached:Some(floor),state:FloorState::Unfinished,since,last:false,saved:standing(saved,&saved.world)});
    }
    tabs.push(current_tab(saved));
    tabs
}

/// Current-world prose can read a projected tab without historical floor snapshots.
/// Building all floor tabs is only needed when rendering the complete saved history.
fn current_tab(saved:&SavedRun)->Tab {
    let completed=floors::clears(&saved.world,&saved.content);
    let reached=floors::frontier(&saved.content,&completed).map(|floor|floor.number)
        .or(completed.last().map(|clear|clear.floor));
    Tab {key:"world".into(),floor:None,reached,state:FloorState::Unfinished,since:None,last:true,saved:standing(saved,&saved.world)}
}

/// The life stories of one moment of a run, as its page tells them.
fn biographies(saved:&SavedRun,scores:&[i64])->BiographyIndex {
    BiographyIndex::with(&saved.world,&saved.content,scores,&saved.recognised.lines,&a2_analysis::fights::promoted(&saved.world,&saved.content,&saved.text))
}

/// The events a page of this run opens a why on: in every tab, the event behind each line
/// of each life story, each notable work the tab lists, and what each of the dead was set
/// on when they died.
pub fn explained(saved:&SavedRun)->Vec<EventId> {
    let mut events=BTreeSet::new();
    for tab in tabs(saved) {
        let (world,content)=(&tab.saved.world,&tab.saved.content);
        let scores=a2_analysis::notability::scores(world,content);
        let told=biographies(&tab.saved,&scores);
        let none=a2_analysis::why::Decisions::new(world.players.len(),&[]);
        let notable=a2_analysis::works::notable(world,content);
        events.extend(a2_analysis::works::shown(&notable,|work|tab.tells(world.chronicle[work.event.index()].time),works::PER_FIELD,works::PER_KIND).into_iter().map(|work|work.event).filter(|event|why::explains(world,&world.chronicle[event.index()])));
        for player in &world.players {
            events.extend(told.lines(player.id).iter().filter_map(|line|why::line_event(world,player.id,line)));
            events.extend(a2_analysis::why::death_story(world,content,&none,player.id).and_then(|story|story.pursuing).map(|(_,taken)|taken));
        }
    }
    events.into_iter().collect()
}

/// Rendering consumes the completed run only; it neither advances nor replays it.
pub fn render(saved:&SavedRun)->String {render_with(saved,Assets::built_in())}

/// The same page made of another set of assets.
pub fn render_with(saved:&SavedRun,assets:&Assets)->String {
    render_report(saved,assets).0
}

/// Passive wall-clock costs of preparing and rendering a report. Daily snapshots,
/// templates and fight telling are nested costs; the other phases do not overlap.
#[derive(Clone,Copy,Debug,Default)]
pub struct RenderTimings {
    pub total:Duration,
    pub tabs:Duration,
    pub progression:Duration,
    pub chapters:Duration,
    pub pages:Duration,
    pub daily_snapshots:Duration,
    pub templates:Duration,
    pub fight_telling:Duration,
    pub library:Duration,
    pub document:Duration,
    pub fragments:Duration,
}

#[derive(Clone,Copy)]
struct NestedRenderTimings {active:bool,templates:Duration,fights:Duration}
thread_local! {
    static RENDER_TIMING:Cell<NestedRenderTimings>=const {Cell::new(NestedRenderTimings {active:false,templates:Duration::ZERO,fights:Duration::ZERO})};
}

/// Ordinary renders do not read the wall clock. A measured render owns its
/// counters until it returns or unwinds, then restores any enclosing measurement.
struct RenderTimingScope {before:NestedRenderTimings}
impl RenderTimingScope {
    fn new()->Self {
        let before=RENDER_TIMING.with(|state|state.replace(NestedRenderTimings {active:true,templates:Duration::ZERO,fights:Duration::ZERO}));
        Self {before}
    }
}
impl Drop for RenderTimingScope {
    fn drop(&mut self) {RENDER_TIMING.with(|state|state.set(self.before));}
}

struct RenderClock(Option<Instant>);
impl RenderClock {
    fn start()->Self {Self(RENDER_TIMING.with(|state|state.get().active).then(Instant::now))}
    fn elapsed(&self)->Duration {self.0.map_or(Duration::ZERO,|started|started.elapsed())}
}

pub(super) fn timed_template<R>(render:impl FnOnce()->R)->R {
    let started=RenderClock::start();let result=render();
    if started.0.is_some() {RENDER_TIMING.with(|state|{let mut measured=state.get();measured.templates+=started.elapsed();state.set(measured);});}
    result
}

pub(super) fn timed_fight<R>(tell:impl FnOnce()->R)->R {
    let started=RenderClock::start();let result=tell();
    if started.0.is_some() {RENDER_TIMING.with(|state|{let mut measured=state.get();measured.fights+=started.elapsed();state.set(measured);});}
    result
}

/// Render the same report while returning its preparation and rendering costs.
/// Measurements are tool metadata and never enter the report or saved history.
pub fn render_with_timings(saved:&SavedRun,assets:&Assets)->(String,RenderTimings) {
    let _scope=RenderTimingScope::new();
    let started=RenderClock::start();
    let (out,mut timings)=render_report(saved,assets);
    let nested=RENDER_TIMING.with(Cell::get);
    timings.templates=nested.templates;timings.fight_telling=nested.fights;
    timings.total=started.elapsed();
    (out,timings)
}

fn render_report(saved:&SavedRun,assets:&Assets)->(String,RenderTimings) {
    let mut timings=RenderTimings::default();
    let phase=RenderClock::start();
    let tabs=tabs(saved);
    timings.tabs=phase.elapsed();
    let phase=RenderClock::start();
    let (moments,moment_of)=board::progression(&tabs);
    let progression=Arc::new(moments);
    timings.progression=phase.elapsed();
    let snapshots=Arc::new(economy::DailyEconomies::default());
    let pages:Vec<Page>=tabs.iter().enumerate().map(|(index,tab)|{
        let phase=RenderClock::start();
        let scores=a2_analysis::notability::scores(&tab.saved.world,&tab.saved.content);
        let chapters=chapters(tab,&scores);
        timings.chapters+=phase.elapsed();
        let phase=RenderClock::start();
        let page=page(tab,index.checked_sub(1).map(|before|&tabs[before]),tabs.len()>1,&chapters,&scores,progression.clone(),moment_of[index],snapshots.clone(),assets);
        timings.pages+=phase.elapsed();
        page
    }).collect();
    timings.daily_snapshots=snapshots.elapsed();
    let out=document(saved,pages,assets,&mut timings);
    (out,timings)
}

/// The chapters of one tab and how its floor ended. Standing facts (who lives, who holds
/// what) are the tab's moment's; what happened is what happened in the stretch it tells.
fn chapters(tab:&Tab,scores:&[i64])->Vec<Chapter> {
    let saved=&tab.saved;let world=&saved.world;let content=&saved.content;
    // What the story program recognised is told inside the threads it belongs to, and the rest of what was counted is the records.
    let mut stories=Chapter::new("Stories");let mut records=Chapter::new("Records");
    let deaths=tab.events("death");
    let floor=tab.definition();
    // With one floor "the floor" says which; with more, each is named by its number.
    let several=content.floors.len()>1;
    let the_floor=|capital:bool|match tab.floor {Some(number) if several=>format!("{} {number}",if capital {"Floor"} else {"floor"}),None if several=>if capital {"The world".into()} else {"the world".into()},_=>if capital {"The floor".into()} else {"the floor".into()}};
    // An earlier tab stands at its floor's fall, where the last stands at the ending.
    let fell=match tab.moment() {Moment::End=>None,Moment::FloorFell(number)=>Some(number)};
    let mut chapters=Vec::new();
    let mut opening=Chapter::new("Overview");
    match tab.since {
        None=>opening.add_counts(format!("{} players began in {}. The shared objective was to defeat the {boss}; the paths toward it passed through hunting grounds, workshops, markets and meetings between players. Some lives stayed close to the opening town; others reached the farthest paths.",world.players.len(),ltok(content.population.start),boss=wtok(Word::FloorBoss,"floor boss")),),
        Some(before)=>{
            let alive=world.players.iter().filter(|player|match player.life {a2_sim::state::Life::Alive=>true,a2_sim::state::Life::Dead {at,..}=>at>before.time}).count();
            let objective=match floor.and_then(|floor|floor.boss) {Some(boss)=>format!("The objective that followed was {}, the {} of {}",btok(boss),wtok(Word::FloorBoss,"floor boss"),the_floor(false)),None=>"No floor stood above it to clear".into()};
            opening.add(format!("{alive} of {} players were alive when floor {} fell on day {}. {objective}; the paths from there passed through hunting grounds, workshops, markets and meetings between players.",world.players.len(),before.floor,before.time.day()),[before.event]);
        },
    }
    chapters.push(opening);

    let mut beginnings=Chapter::new("Beginnings");
    let visited:BTreeSet<_>=world.players.iter().flat_map(|p|p.map.places()).collect();
    let highest=world.players.iter().map(|p|p.body.level).max().unwrap_or(0);
    let mut careers=BTreeMap::new();
    for player in &world.players {if let Some(career)=&player.mind.career {*careers.entry((readable(&world.content.careers[career.index()].name),career)).or_insert(0usize)+=1;}}
    let mut roles:Vec<_>=careers.into_iter().collect();roles.sort_by_key(|(role,count)|(std::cmp::Reverse(*count),role.clone()));
    let roles=roles.iter().take(3).map(|((role,id),count)|format!("{count} {}",ctok(**id,&format!("{role}{}",if *count==1 {""}else{"s"})))).collect::<Vec<_>>().join(", ");
    let roles=if roles.is_empty(){"no settled careers"}else{&roles};
    beginnings.add_counts(match fell {
        None=>format!("Across the run, players visited {} different places, and the highest {level} reached was {}. Their careers at the ending included {}.",visited.len(),highest,roles,level=wtok(Word::Level,"level")),
        Some(number)=>format!("By the time floor {number} fell, players had visited {} different places, and the highest {level} reached was {}. Their careers then included {}.",visited.len(),highest,roles,level=wtok(Word::Level,"level")),
    });
    if let Some(first)=deaths.first() {
        // How long nobody died is the fact that sets the first death apart; it is told as a premise once it is long enough to be one.
        let since=tab.since.map_or(0,|before|before.time.0);
        let quiet=first.time.0.saturating_sub(since)/a2_base::time::MINUTES_PER_DAY;
        let floor=tab.since.map_or(0,|before|before.floor);
        let name=match (tab.since.is_some(),quiet>=QUIET_DAYS_A_PREMISE) {(false,false)=>"records-first-death",(false,true)=>"records-first-death-after-quiet",(true,false)=>"records-first-death-on-floor",(true,true)=>"records-first-death-on-floor-after-quiet"};
        beginnings.add(told_template(tab,name,&[("{who}",names(saved,&first.actors)),("{day}",first.time.day().to_string()),("{where}",ltok(first.location)),("{days}",quiet.to_string()),("{floor}",floor.to_string())]),[first.id]);
    }
    records.paragraphs.extend(beginnings.paragraphs);

    let mut society=Chapter::new("Parties");
    if recognised(tab,scores,a2_story::Chapter::Company,&mut stories)==0 {
        let formed=tab.events("party-formed");
        if let Some(first)=formed.first() {society.add(format!("There {} recorded {party} {}. One early meeting joined {} on day {}. Forming a party and sustaining it are different achievements: in this stretch, no group is recorded returning to the hunt together often enough to be told as one.",if formed.len()==1 {"was 1".to_owned()} else {format!("were {}",formed.len())},if formed.len()==1 {"formation"} else {"formations"},names(saved,&first.actors),first.time.day(),party=wtok(Word::Party,"party")),[first.id]);}
    }
    records.paragraphs.extend(society.paragraphs);

    let mut work=Chapter::new("Work and trade");
    let commissions:Vec<_>=world.standing.commitments.iter().filter(|c|tab.tells(c.created)&&matches!(c.proposal,a2_protocol::Proposal::Commission{..})).collect();
    let kept=commissions.iter().filter(|c|c.phase==a2_sim::state::CPhase::Closed&&c.obligations.iter().all(|o|o.status==a2_sim::state::OStatus::Met)).count();
    let upgrades:Vec<_>=world.chronicle.iter().filter(|e|tab.tells(e.time)&&kind(saved,e)=="upgrade"&&e.value>0&&e.actors.len()>=2&&e.actors[0]!=e.actors[1]).collect();
    if !commissions.is_empty(){
        let (asked,done)=(commissions.len(),kept);
        let upgraded=upgrades.len();
        work.add(format!("Players proposed {asked} {commissions} for equipment work; {done} {were} completed through the return and payment. An {upgrade} could fail even when the promised work was done. There {were_upgrades} {upgraded} recorded successful {upgrades_noun} for another player.",
            commissions=wtok(Word::Commission,if asked==1 {"commission"} else {"commissions"}),were=if done==1 {"was"} else {"were"},upgrade=wtok(Word::Upgrade,"upgrade"),were_upgrades=if upgraded==1 {"was"} else {"were"},upgrades_noun=if upgraded==1 {"upgrade"} else {"upgrades"}),upgrades.iter().take(3).map(|e|e.id));
    }
    if recognised(tab,scores,a2_story::Chapter::Work,&mut stories)==0 {
        if let Some(upgrade)=upgrades.iter().max_by_key(|e|(scores[e.id.index()],std::cmp::Reverse(e.id))) {
            work.add(format!("One completed piece of work joined {}: on day {}, {} successfully brought the customer's weapon to +{}.",names(saved,&upgrade.actors[..2]),upgrade.time.day(),names(saved,&upgrade.actors[..1]),upgrade.value),[upgrade.id]);
        }
        let sales:Vec<_>=world.chronicle.iter().filter(|e|tab.tells(e.time)&&matches!(kind(saved,e),"fact-sold"|"guide-sold")).collect();
        let customers:BTreeSet<_>=sales.iter().filter_map(|e|e.actors.get(1)).collect();
        if let Some(first)=sales.first(){work.add(format!("The recorded information sales reached {}. One exchange involved {} on day {}.",works::plural(i64::try_from(customers.len()).expect("buyers fit"),"different buyer","different buyers"),names(saved,&first.actors),first.time.day()),[first.id]);}
    }
    if let Some(wealthiest)=world.players.iter().filter(|p|p.is_alive()).min_by_key(|p|(std::cmp::Reverse(p.wallet),p.id)) {
        // The purse is the moment's; the dealings behind it are the whole of the life so far.
        let trades:Vec<_>=world.chronicle.iter().filter(|e|matches!(kind(saved,e),"buy"|"sell"|"fair-trade")&&e.actors.first()==Some(&wealthiest.id)).collect();
        if !trades.is_empty(){
            let career=wealthiest.mind.career.as_ref().map(|c|ctok(*c,&readable(&world.content.careers[c.index()].name))).unwrap_or_else(||"no settled profession".into());
            let partners:BTreeSet<_>=world.standing.commitments.iter().filter(|c|c.created_by==wealthiest.id||c.recipient==wealthiest.id).filter(|c|matches!(c.proposal,a2_protocol::Proposal::Exchange{..})).map(|c|if c.created_by==wealthiest.id {c.recipient}else{c.created_by}).collect();
            let (at,held)=match fell {None=>("at the ending".to_owned(),"final profession was"),Some(number)=>(format!("when floor {number} fell"),"profession then was")};
            work.add(format!("The largest surviving purse belonged to {}, with {} {col} {at}. This player's {held} {}, and the history includes {}, alongside exchange proposals involving {}.",names(saved,&[wealthiest.id]),grouped(u64::try_from(i64::from(wealthiest.wallet).max(0)).expect("a purse is not negative")),career,works::plural(i64::try_from(trades.len()).expect("trades fit"),"purchase, sale or completed trade","purchases, sales and completed trades"),works::plural(i64::try_from(partners.len()).expect("partners fit"),"other player","other players"),col=wtok(Word::Col,"col")),trades.iter().rev().take(2).map(|e|e.id));
        }
    }
    records.paragraphs.extend(work.paragraphs);

    let mut consequences=Chapter::new("Consequences");
    recognised(tab,scores,a2_story::Chapter::Consequences,&mut stories);
    if consequences.paragraphs.is_empty()&&let Some(last)=deaths.last() {
        consequences.add(match tab.since {
            None=>format!("By day {}, the chronicle had recorded {}. Its last recorded loss was {} in {}.",last.time.day(),works::plural(i64::try_from(deaths.len()).expect("deaths fit"),"death","deaths"),names(saved,&last.actors),ltok(last.location)),
            Some(before)=>format!("Between the fall of floor {} and day {}, the chronicle recorded {} death{}. The last was {} in {}.",before.floor,last.time.day(),deaths.len(),if deaths.len()==1 {""} else {"s"},names(saved,&last.actors),ltok(last.location)),
        },[last.id]);
    }
    if let Some(inherited)=tab.events("loot-after-death").first()&&inherited.actors.len()>=2 {
        consequences.add(format!("Possessions outlasted their owners too. On day {}, {} received an item after {} died.",inherited.time.day(),names(saved,&inherited.actors[..1]),names(saved,&inherited.actors[1..2])),[inherited.id]);
    }
    records.paragraphs.extend(consequences.paragraphs);

    let mut nerve=Chapter::new("Nerve");
    // Storylets tell only the notable nerve stories; without one, the plain counts of breaks and holds still say how the stretch went.
    if recognised(tab,scores,a2_story::Chapter::Nerve,&mut stories)==0 {
        let breaks=tab.events("broke");let holds=tab.events("held");
        let plural=|count:usize|if count==1 {""}else{"s"};
        if let Some(first)=breaks.first() {
            let broken:BTreeSet<_>=breaks.iter().filter_map(|event|event.actors.first()).collect();
            nerve.add(format!("Nerve gave out {} time{} among {} player{}. The first break was {}'s on day {}, in {}.",breaks.len(),plural(breaks.len()),broken.len(),plural(broken.len()),names(saved,&first.actors[..first.actors.len().min(1)]),first.time.day(),ltok(first.location)),breaks.iter().take(3).map(|e|e.id));
        }
        if let Some(first)=holds.first() {
            nerve.add(format!("{} time{} a player pushed to breaking held instead, the first being {} on day {}.",holds.len(),plural(holds.len()),names(saved,&first.actors[..first.actors.len().min(1)]),first.time.day()),holds.iter().take(3).map(|e|e.id));
        }
        if nerve.paragraphs.is_empty() {nerve.add(format!("No one's nerve is recorded giving out or holding in {}.",if tab.since.is_some() {"this stretch"} else {"the run"}),[]);}
    }
    records.paragraphs.extend(nerve.paragraphs);

    let mut frontier=Chapter::new("Exploration");
    let discoveries=tab.events("discovery");
    if let Some(discovery)=discoveries.first() {
        frontier.add(format!("On day {}, {} discovered {}. {} new place{} {} discovered during {}.",discovery.time.day(),names(saved,&discovery.actors),ltok(discovery.location),discoveries.len(),if discoveries.len()==1 {""}else{"s"},if discoveries.len()==1 {"was"}else{"were"},if tab.since.is_some() {"this stretch"} else {"the run"}),[discovery.id]);
    }
    recognised(tab,scores,a2_story::Chapter::Reach,&mut stories);
    // The deep places are this floor's own: its labyrinth and its boss room.
    let deep:Vec<_>=content.locations.iter().filter(|place|floor.is_none_or(|floor|floor.locations.contains(&place.id))&&matches!(place.kind,a2_content::LocationKind::Labyrinth|a2_content::LocationKind::Boss)).collect();
    if let Some(place)=deep.iter().filter(|place|world.players.iter().any(|p|p.map.been(place.id))).max_by_key(|place|(place.level_max,std::cmp::Reverse(place.id))) {
        let visitors:Vec<_>=world.players.iter().filter(|p|p.map.been(place.id)).collect();
        let casualties=deaths.iter().filter(|e|e.location==place.id).count();
        let arrivals:Vec<_>=world.chronicle.iter().filter(|e|kind(saved,e)=="travel-arrived"&&e.location==place.id).collect();
        let losses=match casualties {0=>String::new(),1=>" One player died there.".into(),count=>format!(" {count} players died there.")};
        frontier.add(format!("{} reached {}, one of the deepest places visited in this run.{} The routes into this part of the floor brought a smaller cast beyond the opening fields: {} {} among its visitors.",works::plural(i64::try_from(visitors.len()).expect("visitors fit"),"player","players"),ltok(place.id),losses,names(saved,&visitors.iter().take(3).map(|p|p.id).collect::<Vec<_>>()),if visitors.len()==1 {"was"} else {"were"}),arrivals.iter().take(2).map(|e|e.id));
    }
    // An attempt records which boss it was on as its value; this floor's are the ones told here.
    let own_boss=floor.and_then(|floor|floor.boss);
    let on_this_boss=|event:&&ChronicleEvent|own_boss.is_none_or(|boss|event.value==i32::from(boss.0));
    let attempts:Vec<_>=tab.events("boss-attempt").into_iter().filter(on_this_boss).collect();
    if let Some(first)=attempts.first() {
        let challenges=if attempts.len()==1 {"once".into()}else{format!("{} times",attempts.len())};
        let retreats=match tab.events("boss-retreat").into_iter().filter(on_this_boss).count() {0=>String::new(),1=>" The expedition retreated from one attempt.".into(),count=>format!(" The expedition retreated from {count} attempts.")};
        frontier.add(format!("The floor boss was challenged {challenges}. The first recorded attempt came on day {}, with {} among the participants.{retreats}",first.time.day(),names(saved,&first.actors.iter().take(3).copied().collect::<Vec<_>>())),attempts.iter().take(3).map(|e|e.id));
    }else{frontier.add(match tab.since {
        None=>"No boss attempt appears in this run's chronicle. The journeys, commissions and meetings above stopped short of a challenge to the floor's final enemy.".into(),
        Some(_)=>format!("No attempt on the boss of {} appears in the chronicle. The journeys, commissions and meetings above stopped short of a challenge to the floor's final enemy.",the_floor(false)),
    },[]);}
    records.paragraphs.extend(frontier.paragraphs);

    let reckoning=a2_analysis::notability::Reckoning::new(world,content);
    let told:Vec<threads::Story>=stories.paragraphs.into_iter().map(|paragraph|threads::Story {text:paragraph.text,evidence:paragraph.evidence}).collect();
    chapters.extend(threads::chapters(tab,&reckoning,told));
    threads::tell_apart(tab,&mut chapters);
    if !records.paragraphs.is_empty() {records.title=threads_title(tab);chapters.push(records);}
    chapters.extend(threads::gazette(tab,&reckoning));
    let mut ending_chapter=Chapter::new("Ending");
    let end_text=match (tab.state,&world.ended) {
        (FloorState::Cleared {boss},_)=>{
            let mut text=format!("On day {}, the players defeated {} and cleared {}.",world.time.day(),btok(boss),the_floor(false));
            let alive=world.players.iter().filter(|player|player.is_alive()).count();
            write!(text," {alive} of {} players were alive to go on.",world.players.len()).expect("string write");
            text
        },
        // The world's ending names the floor whose boss fell last, if the pack has several: the last of its floors fell, whether or not the run recorded why it stopped.
        (FloorState::Unfinished,_) if tab.floor.is_none()&&floors::frontier(content,&floors::clears(world,content)).is_none()&&!floors::clears(world,content).is_empty()=>{
            let clears=floors::clears(world,content);let last=clears.last().expect("a floor fell");
            let cleared=if several {format!("floor {}",last.floor)} else {"the floor".into()};
            let mut text=format!("On day {}, the players defeated {} and cleared {cleared}.",last.time.day(),btok(last.boss));
            if several {text.push_str(" No floor of this world was left standing.");}
            text
        },
        // A pack that names no floors still records that its run ended in a clear.
        (FloorState::Unfinished,Some(EndReason::FloorCleared{boss}))=>format!("On day {}, the players defeated {} and cleared the floor.",world.time.day(),btok(*boss)),
        (FloorState::Unfinished,Some(EndReason::AllDead))=>format!("By day {}, every player had died. {} remained uncleared.",world.time.day(),the_floor(true)),
        (FloorState::Unfinished,Some(EndReason::Stalled))=>format!("{} remained uncleared when this run stopped at its {}-day limit.",the_floor(true),saved.meta.day_cap),
        (FloorState::Unfinished,None)=>format!("This saved history stops on day {} while the run is still in progress.",world.time.day()),
    };
    let clear_events:Vec<EventId>=tab.events("boss-cleared").into_iter().filter(on_this_boss).map(|event|event.id).collect();
    ending_chapter.add(end_text,tab.events("run-ended").iter().map(|event|event.id).chain(clear_events));chapters.push(ending_chapter);
    chapters
}

/// One tab's part of the world guide: its chapters and the figures of its moment, as three
/// lists of links into the page.
fn guide(ctx:&Ctx,tab:&Tab,chapters:&[Chapter])->String {
    // The sidebar's world shortcut opens the floor guide without a mention, so the sheet joins
    // this tab's library here: the script finds it in every tab to read each tab's standings.
    ctx.key(Ref::Directory(sheets::Directory::Floor));
    let story=chapters.iter().enumerate().map(|(index,chapter)|context! {anchor=>tab.anchor(index),title=>chapter.title.clone()}).collect::<Vec<_>>();
    // Three short lists and not one long one: the run at a glance, its story, and its records.
    let glance:Vec<_>=panels::nav(ctx,tab,panels::Place::Header).into_iter().chain(panels::nav(ctx,tab,panels::Place::BeforeChapters)).collect();
    ctx.assets.render("sidebar.html",context! {
        lists=>[context! {title=>"At a glance",links=>glance},context! {title=>"Story",links=>story},context! {title=>"Records",links=>panels::nav(ctx,tab,panels::Place::AfterChapters)}],
    })
}

/// One tab, rendered: its name on the tab bar, its part of the guide, its story, and the
/// entries its mentions open.
struct Page {
    key:String,label:(String,String),last:bool,guide:String,story:String,entries:BTreeMap<String,Template>,icons:BTreeSet<icons::Used>,
    /// The moment the page stands at, said as the note a sheet carries when this page's body is the one kept for its key.
    asof:String,
}

/// `shared` says the page has other tabs.
/// `before` is the tab told before this one, where there is one.
fn page(tab:&Tab,before:Option<&Tab>,shared:bool,chapters:&[Chapter],scores:&[i64],progression:Arc<Vec<board::FieldMoment>>,progression_index:usize,snapshots:Arc<economy::DailyEconomies>,assets:&Assets)->Page {
    let saved=&tab.saved;let world=&saved.world;
    // One moment's snapshot gives every repeated mention the same link and the
    // same sheet; each is rendered once and the sheets live in the library.
    let ctx=Ctx::new(saved,Standings::new(saved),biographies(saved,scores)).made_of(assets).with_field_progression(progression,progression_index).with_economy_snapshots(snapshots)
        .standing(tab.moment(),tab.reached,tab.floor,shared).telling_since(tab.since.map(|fall|fall.time))
        .after(before.zip(tab.since).map(|(before,_)|{
            let then=&before.saved;
            let mut famous:Vec<_>=then.world.players.iter().map(|person|(then.world.fame_series(person.id).last().expect("every person has an initial fame sample").fame,person.id)).filter(|(fame,_)|*fame>0).collect();
            famous.sort_by_key(|(fame,id)|(std::cmp::Reverse(*fame),*id));
            sheets::Before {famous:famous.into_iter().map(|(_,id)|id).collect(),fought:u64::from(then.world.fight_count),economy:a2_analysis::economy::economy(&then.world,&then.content)}
        }));
    let guide=guide(&ctx,tab,chapters);
    // With one floor the day says it all; with more, the dek says which floor this is the history of.
    let dek=match (saved.content.floors.len()>1,tab.floor,tab.state) {
        (true,Some(floor),FloorState::Cleared {..})=>format!("A history of {} players as it stood when floor {floor} fell, on day {}.",world.players.len(),world.time.day()),
        (true,Some(floor),FloorState::Unfinished)=>format!("A history of {} players through day {}, with floor {floor} still standing.",world.players.len(),world.time.day()),
        _=>format!("A history of {} players, through day {}.",world.players.len(),world.time.day()),
    };
    let told:Vec<_>=chapters.iter().enumerate().map(|(index,chapter)| {
        // A fight, a work or an outing a chapter has already opened is not offered again by a later paragraph of it.
        let mut shown=Shown::default();
        let paragraphs:Vec<_>=chapter.paragraphs.iter().map(|paragraph|html(rich(&ctx,&paragraph.text)+&ctx.chips(&paragraph.evidence,&mut shown))).collect();
        context! {anchor=>tab.anchor(index),title=>chapter.title.clone(),paragraphs}
    }).collect();
    let story=assets.render("story.html",context! {
        dek,
        header=>html(panels::render(&ctx,tab,panels::Place::Header)),before=>html(panels::render(&ctx,tab,panels::Place::BeforeChapters)),
        chapters=>told,after=>html(panels::render(&ctx,tab,panels::Place::AfterChapters)),
    });
    let story=cards::apply(&story,&cards::Policy {subject:None,chips:cards::ChipReach::Section});
    let asof=assets.render("asof.html",context! {said=>format!("Told so far: day {}, {}.",world.time.day(),tab.moment().when())});
    Page {key:tab.key.clone(),label:tab.label(),last:tab.last,guide,story,entries:ctx.entries(),icons:ctx.icons.take(),asof}
}

/// A one-tab page of the run as it ended, telling the chapters given.
#[cfg(test)]
fn one_tab(saved:&SavedRun,chapters:&[Chapter],scores:&[i64])->String {
    let tab=tabs(saved).pop().expect("a run has at least one tab");
    let progression=Arc::new(board::progression(std::slice::from_ref(&tab)).0);
    document(saved,vec![page(&tab,None,false,chapters,scores,progression,0,Arc::default(),Assets::built_in())],Assets::built_in(),&mut RenderTimings::default())
}

/// The page: one guide and one reading column, each holding a panel for every tab, then
/// the library every tab's mentions open into. The script expands shared fragments before
/// the reader can open a tab or an entry.
fn document(saved:&SavedRun,pages:Vec<Page>,assets:&Assets,timings:&mut RenderTimings)->String {
    let phase=RenderClock::start();
    let library=library(&pages,assets);
    timings.library+=phase.elapsed();
    let phase=RenderClock::start();
    let icons=icons::defs(assets,&saved.codex.lore.icons,&pages.iter().flat_map(|page|page.icons.iter().copied()).collect());
    let out=assets.render("document.html",context! {
        seed=>saved.meta.seed,
        style=>html(assets.style.as_str()),
        // The world leads the pager and the floors follow in the order they were climbed.
        bar=>pages.iter().filter(|page|page.last).chain(pages.iter().filter(|page|!page.last)).map(|page|context! {key=>&page.key,name=>&page.label.0,note=>&page.label.1,last=>page.last}).collect::<Vec<_>>(),
        pages=>pages.into_iter().map(|page|context! {key=>page.key,last=>page.last,guide=>html(page.guide),story=>html(page.story)}).collect::<Vec<_>>(),
        icons=>html(icons),
        library=>html(library),
        anchor_kinds=>anchors::table(),
        script=>html(assets.script.as_str()),
    });
    timings.document+=phase.elapsed();
    let phase=RenderClock::start();
    let out=fragments::compact(assets,&anchors::shorten(&out));
    timings.fragments+=phase.elapsed();
    out
}

/// A sheet as the page stores it, and the tabs it serves: none named means every tab.
struct Stored {key:String,template:Template,serves:Option<Vec<String>>}

/// The entries as the page stores them. A sheet about a thing is stored once under its key, as
/// the last tab that has it wrote it, since that is the fullest account of it; it serves the
/// tabs that mention it, and every tab that serves it serves what it opens, so that no link in it
/// is dead in a tab. A key whose body differs from tab to tab is told once, with a note that it
/// is told so far, as of the moment of the tab it came from. The guide to a tab's floor is no sheet
/// about a thing but that tab's own view, so each tab keeps its own.
fn stored_sheets(pages:&[Page])->Vec<Stored> {
    let keys:BTreeSet<&String>=pages.iter().flat_map(|page|page.entries.keys()).collect();
    let named=|tabs:&BTreeSet<usize>|(tabs.len()!=pages.len()).then(||tabs.iter().map(|tab|pages[*tab].key.clone()).collect::<Vec<_>>());
    let mut stored=Vec::new();
    let mut things=Vec::<(String,Template,BTreeSet<usize>)>::new();
    for key in keys {
        let holders:Vec<(usize,&Template)>=pages.iter().enumerate().filter_map(|(at,page)|page.entries.get(key).map(|entry|(at,entry))).collect();
        if sheets::is_view(key) {
            let mut distinct:Vec<(&Template,BTreeSet<usize>)>=Vec::new();
            for (at,entry) in &holders {
                match distinct.iter_mut().find(|(known,_)|known==entry) {Some((_,tabs))=>{tabs.insert(*at);},None=>distinct.push((entry,BTreeSet::from([*at])))}
            }
            stored.extend(distinct.into_iter().map(|(entry,tabs)|Stored {key:key.clone(),template:entry.clone(),serves:named(&tabs)}));
        } else {
            let (last,entry)=*holders.last().expect("a key comes from a page that has it");
            let differs=holders.iter().any(|(_,known)|known!=&entry);
            let template=if differs {entry.told_as_of(&pages[last].asof)} else {entry.clone()};
            things.push((key.clone(),template,holders.iter().map(|(at,_)|*at).collect()));
        }
    }
    // What a sheet opens is there in every tab that has the sheet.
    let at:BTreeMap<String,usize>=things.iter().enumerate().map(|(at,(key,..))|(key.clone(),at)).collect();
    loop {
        let mut grew=false;
        for from in 0..things.len() {
            let (opened,tabs)=(things[from].1.opens().into_iter().filter_map(|key|at.get(key).copied()).collect::<Vec<_>>(),things[from].2.clone());
            for to in opened {
                for tab in &tabs {grew|=things[to].2.insert(*tab);}
            }
        }
        if !grew {break;}
    }
    stored.extend(things.into_iter().map(|(key,template,tabs)|Stored {key,template,serves:named(&tabs)}));
    stored.sort_by(|a,b|a.key.cmp(&b.key));
    stored
}

/// Every tab's entries as inert templates.
fn library(pages:&[Page],assets:&Assets)->String {
    stored_sheets(pages).iter().map(|sheet|sheet.template.html(assets,sheet.serves.as_ref().map(|tabs|tabs.join(" ")).as_deref())).collect()
}
mod fragments;


#[cfg(test)]
mod tests;
