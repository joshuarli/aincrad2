//! A read-only world history with inspectable entities and no external assets.
use std::cell::Cell;
use std::collections::{BTreeMap,BTreeSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration,Instant};
use a2_analysis::{biography::BiographyIndex,floors::{self,Clear},stories::{Recognised,Teller},told::{Entity,Told}};
#[cfg(test)] use a2_analysis::history;
use a2_base::{SimTime,ids::{BossId,EventId,ExpeditionId,ItemId,LocationId,MonsterId,PlayerId}};
use a2_content::FloorDef;
use a2_sim::state::{ChronicleEvent,EndReason};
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
mod front;
mod person;
mod codex;
mod icons;
mod economy;
mod expedition;
mod fight;
mod sheets;
mod skeleton;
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
mod story_cards;
mod deaths;
mod told;
pub use told::diagnose;
pub mod prose;
pub use assets::Assets;
use assets::html;
use minijinja::{context,Value};
use codex::{Term,Word};
use sheets::{Ctx,Moment,Ref,Template};

/// `counts` says the paragraph is a count over the whole run, which rests on no one event. `label` is the word that leads it.
struct ChapterParagraph {text:String,evidence:Vec<EventId>,counts:bool,label:Option<&'static str>}
/// A chapter: its title, its paragraphs, and how the page lays it out beyond them. `headline` is one sentence over the paragraphs that says what
/// they come to, `heads` the sub-heads that stand before the paragraphs at the places given, and `table` that the paragraphs are rows of a
/// table when each reads as a day, a place and what was said there.
struct Chapter {title:String,paragraphs:Vec<ChapterParagraph>,headline:Option<String>,heads:Vec<(usize,String)>,table:bool}
/// The chips one section of the page (a chapter, a paragraph of a life) has offered so far, so that each fight, notable
/// work and outing is offered once there however many of its lines rest on the same events.
#[derive(Default)]
pub(in crate::report) struct Shown {fights:BTreeSet<usize>,works:BTreeSet<EventId>,outings:BTreeSet<ExpeditionId>}
impl Shown {
    /// An outing the section has told in its own words, which a chip would only say again.
    pub(in crate::report) fn told_outing(&mut self,outing:ExpeditionId) {self.outings.insert(outing);}
}
impl Ctx<'_> {
    /// Chips for what some evidence rests on that this section has not offered yet: kept fights, notable works, then outings. A fight
    /// fought on an outing the section offers is not offered as well: the outing's chip says how it ended and its sheet tells the fight.
    pub(in crate::report) fn chips(&self,evidence:&[EventId],shown:&mut Shown)->String {
        let outings=self.offered_outings(evidence,&mut shown.outings);
        let world=&self.saved.world;
        let fights=self.fights_except(evidence,&mut shown.fights,|fight|world.expedition_of_fight(fight).is_some_and(|outing|shown.outings.contains(&outing.id)));
        fights+&self.work_chips_new(evidence,&mut shown.works)+&self.outing_chips(&outings)
    }
}
impl Chapter {
    fn new(title:impl Into<String>)->Self {Self {title:title.into(),paragraphs:vec![],headline:None,heads:Vec::new(),table:false}}
    fn add(&mut self,text:String,events:impl IntoIterator<Item=EventId>) {
        self.paragraphs.push(ChapterParagraph {text,evidence:events.into_iter().collect(),counts:false,label:None});
    }
    fn add_counts(&mut self,text:String) {self.paragraphs.push(ChapterParagraph {text,evidence:Vec::new(),counts:true,label:None});}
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
/// Words run together as a list: "a", "a and b", "a, b and c".
fn list_and(telling:&a2_content::telling::TellingPack,parts:&[String])->String {
    match parts {[]=>String::new(),[one]=>one.clone(),[rest@..,last]=>told::say(telling,"list-and",&[("{rest}",rest.join(", ")),("{last}",last.clone())])}
}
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
/// A counting template of the telling pack: its `many` wording unless the count is one, `{count}` the grouped figure.
fn told_counted(tab:&Tab,name:&str,count:usize,values:&[(&str,String)])->String {
    let template=tab.saved.world.telling.template(name).unwrap_or_else(||panic!("missing template {name}"));
    let mut text=if count==1 {&template.text} else {template.many.as_ref().unwrap_or(&template.text)}.replace("{count}",&grouped(u64::try_from(count).expect("a count fits")));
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
/// A creature under the words a sentence uses for it ("a Storm Hornet").
fn mtok(id:MonsterId,label:&str)->String {format!("\0M{}:{label}\0",id.0)}
/// A piece of gear under its name.
fn gtok(id:ItemId)->String {format!("\0G{}\0",id.0)}
/// A person's death sheet under the words a sentence uses for it ("49 people").
fn dtok(id:PlayerId,label:&str)->String {format!("\0D{}:{label}\0",id.0)}
/// The why of an event, offered after the sentence that tells it where that has anything to say.
fn ytok(id:a2_base::ids::EventId)->String {format!("\0Y{}\0",id.0)}
/// What the motive digest of an event says it was done for, where it says anything; nothing where it does not.
fn vtok(id:a2_base::ids::EventId)->String {format!("\0V{}\0",id.0)}
/// A chapter of the same tab, by its place among the tab's chapters, under the words a sentence uses for it.
fn htok(chapter:usize,label:&str)->String {format!("\0H{chapter}:{label}\0")}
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
        "M"=>Ref::Monster(MonsterId(raw.parse().expect("creature token carries an ID"))),
        "G"=>Ref::Gear(ItemId(raw.parse().expect("gear token carries an ID"))),
        "D"=>Ref::Death(PlayerId(raw.parse().expect("death token carries an ID"))),
        "W"=>Ref::Term(Term::Word(Word::ALL[raw.parse::<usize>().expect("word token carries an index")])),
        "C"=>Ref::Term(Term::Career(a2_base::ids::CareerId(raw.parse().expect("career token carries an ID")))),
        _=>panic!("unknown entity token {token}"),
    };
    (target,label)
}
fn rich(ctx:&Ctx,text:&str)->String {rich_in(ctx,text,&|_|None)}
/// As `rich`, where `chapter_link` gives the page address of a chapter of the tab being written; a chapter it knows no address for is
/// named in plain words.
fn rich_in(ctx:&Ctx,text:&str,chapter_link:&dyn Fn(usize)->Option<String>)->String {
    let mut out=String::new();let mut token=false;
    for part in text.split('\0') {
        if token {
            if let Some(event)=part.strip_prefix('V') {
                let digest=ctx.digest(ctx.event(a2_base::ids::EventId(event.parse().expect("a motive token carries an event ID"))));
                // Its first word on why: what drove them, or else what began it.
                if let Some(line) = digest.speaks().then(||digest.lines.iter().find(|line|line.slot==a2_analysis::motive::Slot::Want).or(digest.lines.first())).flatten() {out.push_str(&ctx.told(&line.told.text,&line.told.mentions));}
            } else if let Some(event)=part.strip_prefix('Y') {
                let link=ctx.mention(Ref::Why(a2_base::ids::EventId(event.parse().expect("a why token carries an event ID"))));
                if !link.is_empty() {out.push(' ');out.push_str(&link);}
            } else if let Some(rest)=part.strip_prefix('H') {
                let (chapter,label)=rest.split_once(':').expect("a chapter token carries its words");
                match chapter.parse().ok().and_then(chapter_link) {
                    Some(anchor)=>out.push_str(&format!("<a class=\"thread-link\" href=\"#{anchor}\" data-chapter=\"{anchor}\">{}</a>",escape(label))),
                    None=>out.push_str(&escape(label)),
                }
            } else {
                let (target,label)=token_ref(part);
                out.push_str(&match label {Some(label)=>ctx.mention_as(target,label),None=>ctx.mention(target)});
            }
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
    let named=kinds_named(saved,name);
    saved.world.chronicle.iter().filter(|event|named.contains(&event.kind)).collect()
}
/// The kinds of chronicle event the pack calls `name`, which a pass over the chronicle compares by number and not by their words.
fn kinds_named(saved:&SavedRun,name:&str)->Vec<a2_base::ids::ChronicleKindId> {
    saved.content.chronicle_kinds.iter().filter(|known|known.name==name).map(|known|known.id).collect()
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
/// What the story pack's storylets say of a tab's stretch. Each line is said of the one match of its storylet that rests on the most
/// significant events, among those some of whose evidence happened in the stretch the tab tells; a story is weighed by the
/// reckoning of the events it rests on.
fn recognised(tab:&Tab)->Vec<threads::Story> {
    let saved=&tab.saved;let teller=Teller {program:&saved.story_program,world:&saved.world,content:&saved.content};
    let reckoning=&tab.told.reckoning;
    let weight=|matched:&a2_story::StoryMatch|matched.evidence.iter().take(8).map(|id|reckoning.parts(id.index()).total()).sum::<i64>();
    let mut best=Vec::new();
    for pattern in 0..saved.story.definition.patterns.len() {
        let pattern=u16::try_from(pattern).expect("a story pack's storylets fit their index");
        // A storylet with an episode is told as cards, below, and not as the one line of its best match.
        if saved.story_program.has_card(pattern) {continue;}
        let Some(matched)=saved.recognised.matches.iter().filter(|matched|matched.pattern==pattern&&!matched.repeat&&matched.evidence.iter().all(|id|id.index()<saved.world.chronicle.len())&&matched.evidence.iter().any(|id|tab.tells(saved.world.chronicle[id.index()].time)))
            .min_by_key(|matched|(std::cmp::Reverse(weight(matched)),matched.completed,matched.cast.clone())) else{continue;};
        best.push((pattern,matched));
    }
    best.sort_by_key(|(pattern,matched)|(std::cmp::Reverse(weight(matched)),*pattern));
    let mut out=Vec::new();
    for (pattern,matched) in best {
        let lines:Vec<String>=saved.story_program.history(pattern).iter().map(|line|tokens(&teller.say(matched,&line.pieces,&[]))).collect();
        if lines.is_empty() {continue;}
        out.push(threads::Story {text:lines.join(" "),evidence:matched.evidence.clone(),weight:weight(matched)});
    }
    // The cards of tier C are a line each; the cards that are chapters are told by the chapters.
    let ranked=story_cards::ranked(tab);
    out.extend(story_cards::lines(tab,&ranked,threads::chapter_room(tab)));
    out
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
pub(crate) struct Tab {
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
    /// The run's stories, grouped once from its final world and shared by every tab.
    told:Arc<told::Told>,
    /// The events the tab's cards and front page have told, set when its chapters are made: a list that comes after them leaves those out.
    claimed:std::cell::OnceCell<hashbrown::HashSet<EventId>>,
    /// The cards of the tab's moment, ranked once.
    ranked:std::cell::OnceCell<Arc<a2_analysis::cards::Ranked>>,
    /// What is derived from the tab's world alone, shared with every other tab that stands on the same world.
    share:Rc<Share>,
    /// How many hunts the run has recorded at each place by its end: a place's hunts are the run's, not the tab's moment's.
    hunts:Arc<Vec<u32>>,
}
/// What is derived from one world alone and so is read once for every tab that stands on it: the last floor's tab and the world's tab
/// stand on the same final world.
struct Share {
    /// How notable each event of the world is.
    reckoning:std::cell::OnceCell<Arc<a2_analysis::notability::Reckoning>>,
    /// The cause relation of the chronicle, read once for the cards, the why sheets and the life stories alike.
    causes:std::cell::OnceCell<Rc<a2_analysis::motive::CauseIndexParts>>,
    /// The life stories of the world as a page tells them.
    biographies:std::cell::OnceCell<Rc<BiographyIndex>>,
}
impl Share {
    fn new(reckoning:Option<Arc<a2_analysis::notability::Reckoning>>)->Self {
        Self {reckoning:reckoning.map(std::cell::OnceCell::from).unwrap_or_default(),causes:Default::default(),biographies:Default::default()}
    }
}
/// What one tab tells: the stretch of time it covers and, for a floor, the places that are its
/// own. A tab holds the whole world as it stood at its moment, so a section that lists
/// history asks the scope what belongs to the tab rather than listing everything.
#[derive(Clone,Copy)]
pub(super) struct Scope<'a> {since:Option<SimTime>,places:Option<&'a [LocationId]>}
impl Scope<'_> {
    /// The whole run, every place: a history that is not one floor's.
    #[cfg(test)]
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
    fn cause_parts(&self)->&a2_analysis::motive::CauseIndexParts {self.share.causes.get_or_init(||a2_analysis::frozen::memo(&self.saved.world,||a2_analysis::motive::CauseIndexParts::of(&self.saved.world)))}
    fn reckoning(&self)->&Arc<a2_analysis::notability::Reckoning> {
        self.share.reckoning.get_or_init(||Arc::clone(&a2_analysis::frozen::memo(&self.saved.world,||Arc::new(a2_analysis::notability::Reckoning::new(&self.saved.world,&self.saved.content)))))
    }
    /// The life stories of the tab's world. `scores` are the world's own reckoning, which is what the first tab to ask builds them from.
    fn biographies(&self,scores:&[i64])->Rc<BiographyIndex> {
        self.share.biographies.get_or_init(||a2_analysis::frozen::memo(&self.saved.world,||life_stories(&self.saved,scores,self.cause_parts().shape())))
        .clone()
    }
    fn scope(&self)->Scope<'_> {Scope {since:self.since.map(|fall|fall.time),places:self.definition().map(|floor|&floor.locations[..])}}
    /// Whether something recorded at `time` is in the stretch this tab tells.
    fn tells(&self,time:SimTime)->bool {self.since.is_none_or(|since|time>since.time)}
    /// Whether a card or the front page of this tab has told an event, so that a list does not tell it again.
    fn claimed(&self,id:EventId)->bool {self.claimed.get().is_some_and(|claimed|claimed.contains(&id))}
    fn events(&self,name:&str)->Vec<&ChronicleEvent> {events(&self.saved,name).into_iter().filter(|event|self.tells(event.time)).collect()}
    fn definition(&self)->Option<&FloorDef> {self.floor.and_then(|number|self.saved.content.floors.iter().find(|floor|floor.number==number))}
    /// What the tab is called on the tab bar, and the line under it.
    fn label(&self)->(String,String) {
        let day=self.saved.world.time.day();
        let name=match self.floor {Some(floor)=>format!("Floor {floor}"),None=>"Front page".into()};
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
fn standing(saved:&SavedRun,world:&crate::storage::SharedWorld)->SavedRun {
    // A match is of an earlier moment only when everything it rests on had happened by
    // then. Completion alone is not enough: an episode folds later events of its last
    // stage into its evidence, past the event that completed it.
    let matches=saved.recognised.matches.iter().filter(|matched|matched.evidence.iter().chain(std::iter::once(&matched.completed)).all(|id|id.index()<world.chronicle.len())).cloned().collect();
    let recognised=Recognised::from_matches(&saved.story_program,world,&saved.content,matches);
    SavedRun {release:saved.release.clone(),decisions:saved.decisions.clone(),root:saved.root.clone(),meta:saved.meta.clone(),content:saved.content.clone(),battle:saved.battle.clone(),text:saved.text.clone(),story:saved.story.clone(),codex:saved.codex.clone(),story_program:saved.story_program.clone(),recognised,world:world.clone(),inputs:Vec::new(),floors:Vec::new()}
}

/// The tabs of a run, in order: one for each floor completed, the floor the run was on when
/// it stopped if anything was recorded after the last completion, and last the world.
pub(crate) fn tabs(saved:&SavedRun)->Vec<Tab> {
    let content=&saved.content;let completed=floors::clears(&saved.world,content);
    let mut tabs=Vec::new();let mut since=None;
    let told=Arc::clone(&a2_analysis::frozen::memo(&saved.world,||Arc::new(told::Told::new(saved))));
    let hunts=Arc::new(hunts_by_place(saved));
    // Tabs standing on the same world share what is read from it alone.
    let mut shares:Vec<(*const a2_sim::World,Rc<Share>)>=Vec::new();
    let final_reckoning=told.reckoning.clone();
    let mut share_of=|stands_on:&SavedRun|->Rc<Share> {
        let world:*const a2_sim::World=&*stands_on.world;
        if let Some((_,share))=shares.iter().find(|(known,_)|*known==world) {return share.clone();}
        // The final world's reckoning is the one the run's stories were already scored by.
        let share=Rc::new(Share::new(std::ptr::eq(world,&*saved.world).then(||final_reckoning.clone())));
        shares.push((world,share.clone()));
        share
    };
    for (index,clear) in completed.iter().enumerate() {
        // A run saved inside the minute of a clear has no settled world for it but its last.
        let world=match saved.floors.get(index) {
            Some(stored)=>{assert_eq!((stored.floor,stored.time),(clear.floor,clear.time),"the stored floors are the completed floors in order");&stored.world},
            None=>{assert_eq!(saved.world.time,clear.time,"floor {}'s world at its completion is stored with the run",clear.floor);&saved.world},
        };
        let stands_on=standing(saved,world);let share=share_of(&stands_on);
        tabs.push(Tab {key:format!("floor-{}",clear.floor),floor:Some(clear.floor),reached:Some(clear.floor),state:FloorState::Cleared {boss:clear.boss},since,last:false,saved:stands_on,told:told.clone(),claimed:Default::default(),ranked:Default::default(),share,hunts:hunts.clone()});
        since=Some(*clear);
    }
    let frontier=floors::frontier(content,&completed).map(|floor|floor.number);
    if let Some(floor)=frontier&&since.is_none_or(|last|saved.world.time>last.time) {
        let stands_on=standing(saved,&saved.world);let share=share_of(&stands_on);
        tabs.push(Tab {key:format!("floor-{floor}"),floor:Some(floor),reached:Some(floor),state:FloorState::Unfinished,since,last:false,saved:stands_on,told:told.clone(),claimed:Default::default(),ranked:Default::default(),share,hunts:hunts.clone()});
    }
    tabs.push(current_tab_sharing(saved,told,hunts,&mut share_of));
    tabs
}

/// Current-world prose can read a projected tab without historical floor snapshots.
/// Building all floor tabs is only needed when rendering the complete saved history.
fn current_tab(saved:&SavedRun,told:Arc<told::Told>)->Tab {let hunts=Arc::new(hunts_by_place(saved));current_tab_sharing(saved,told,hunts,|_|Rc::new(Share::new(None)))}

/// The world's tab, taking what it shares with the tabs before it from `share_of`.
fn current_tab_sharing(saved:&SavedRun,told:Arc<told::Told>,hunts:Arc<Vec<u32>>,mut share_of:impl FnMut(&SavedRun)->Rc<Share>)->Tab {
    let completed=floors::clears(&saved.world,&saved.content);
    let reached=floors::frontier(&saved.content,&completed).map(|floor|floor.number)
        .or(completed.last().map(|clear|clear.floor));
    let stands_on=standing(saved,&saved.world);let share=share_of(&stands_on);
    Tab {key:"world".into(),floor:None,reached,state:FloorState::Unfinished,since:None,last:true,saved:stands_on,told,claimed:Default::default(),ranked:Default::default(),share,hunts:hunts.clone()}
}

/// The hunts the run's final world records at each place.
fn hunts_by_place(saved:&SavedRun)->Vec<u32> {
    let mut hunts=vec![0;saved.content.locations.len()];
    let Some(kind)=saved.content.runtime.chronicle(a2_content::runtime::ChronicleName::Hunt) else {return hunts;};
    for event in saved.world.chronicle.iter().filter(|event|event.kind==kind) {hunts[event.location.index()]+=1;}
    hunts
}

/// The life stories of one moment of a run, as its page tells them.
fn biographies(saved:&SavedRun,scores:&[i64])->Rc<BiographyIndex> {
    Rc::new(life_stories(saved,scores,a2_analysis::history::Causes::new(&saved.world).shape()))
}
/// As `biographies`, where the shape of the world's cause relation has already been read.
fn life_stories(saved:&SavedRun,scores:&[i64],shape:Arc<a2_analysis::history::CauseShape>)->BiographyIndex {
    BiographyIndex::with_shape(&saved.world,&saved.content,scores,&saved.recognised.lines,&a2_analysis::fights::promoted(&saved.world,&saved.content,&saved.text),shape)
}

/// The events a page of this run opens a why on: in every tab, the event behind each line
/// of each life story, each notable work the tab lists, and what each of the dead was set
/// on when they died.
pub fn explained(saved:&SavedRun)->Vec<EventId> {
    let mut events=BTreeSet::new();
    for tab in tabs(saved) {
        let (world,content)=(&tab.saved.world,&tab.saved.content);
        let scores=tab.reckoning().scores();
        let told=tab.biographies(&scores);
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
/// Runs `read` with what the surfaces of a history find of the run's worlds found once for all of them, so that listing what a page links to
/// before the page is rendered reads each world once between the two.
pub fn reading<R>(read:impl FnOnce()->R)->R {a2_analysis::frozen::scoped(read)}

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
    // The tabs read a few worlds through many surfaces; what is found by reading a whole chronicle is found once for each.
    a2_analysis::frozen::scoped(||render_tabs(saved,assets))
}

fn render_tabs(saved:&SavedRun,assets:&Assets)->(String,RenderTimings) {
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
        // Every retelling of this moment's events reads the same chronicle: find what they look back for once.
        a2_analysis::retelling::with_landmarks(&tab.saved.world,||{
            let phase=RenderClock::start();
            let scores=tab.reckoning().scores();
            let chapters=chapters(tab,&scores);
            timings.chapters+=phase.elapsed();
            let phase=RenderClock::start();
            let page=page(tab,index.checked_sub(1).map(|before|&tabs[before]),tabs.len()>1,&chapters,&scores,progression.clone(),moment_of[index],snapshots.clone(),assets);
            timings.pages+=phase.elapsed();
            page
        })
    }).collect();
    timings.daily_snapshots=snapshots.elapsed();
    // The page opens on the floor the run is on, not on the whole world: the world is one tab away.
    let mut pages=pages;
    if let Some(home)=tabs.iter().position(|tab|tab.floor.is_some()&&tab.state==FloorState::Unfinished) {pages[home].home=true;}
    let out=document(saved,pages,assets,&mut timings);
    (out,timings)
}

/// The chapters of one tab and how its floor ended. Standing facts (who lives, who holds
/// what) are the tab's moment's; what happened is what happened in the stretch it tells.
fn chapters(tab:&Tab,scores:&[i64])->Vec<Chapter> {
    let _=scores;
    let saved=&tab.saved;let world=&saved.world;let content=&saved.content;
    let deaths=tab.events("death");
    let floor=tab.definition();
    // With one floor "the floor" says which; with more, each is named by its number.
    let several=content.floors.len()>1;
    let named_floor=|number:u32|told_template(tab,"floor-numbered",&[("{number}",number.to_string())]);
    let the_floor=|capital:bool|{
        let said=match tab.floor {Some(number) if several=>named_floor(number.into()),None if several=>told_template(tab,"floor-the-world",&[]),_=>told_template(tab,"floor-only",&[])};
        if capital {works::capital(&said)} else {said}
    };
    let mut chapters=Vec::new();
    // The overview says what the stretch was, from the record of this run and no other.
    let mut opening=Chapter::new("Overview");
    let alive=world.players.iter().filter(|player|match (tab.since,&player.life) {(_,a2_sim::state::Life::Alive)=>true,(Some(before),a2_sim::state::Life::Dead {at,..})=>*at>before.time,(None,_)=>false}).count();
    match tab.since {
        None=>{
            let clears=floors::clears(world,content);
            let fallen:Vec<String>=clears.iter().map(|clear|told_template(tab,"overview-fell",&[("{boss}",btok(clear.boss)),("{floor}",if several {named_floor(clear.floor.into())} else {told_template(tab,"floor-only",&[])}),("{day}",clear.time.day().to_string())])).collect();
            let fell=match fallen.as_slice() {[]=>told_template(tab,"overview-none-fell",&[("{floor}",the_floor(false))]),[one]=>one.clone(),_=>format!("{} and {}",fallen[..fallen.len()-1].join(", "),fallen[fallen.len()-1])};
            // Where a floor still stood after others fell, the boss behind its door is the next thing in the story.
            let standing=match floors::frontier(content,&clears).filter(|_|several&&!clears.is_empty()).and_then(|floor|floor.boss.map(|boss|(floor.number,boss))) {
                Some((number,boss))=>told_template(tab,"overview-standing",&[("{floor}",number.to_string()),("{boss}",btok(boss))]),
                None=>String::new(),
            };
            let dead=world.players.len()-alive;
            opening.add_counts(told_template(tab,if dead==0 {"overview-world-unscathed"} else {"overview-world"},&[("{players}",world.players.len().to_string()),("{start}",ltok(content.population.start)),("{fell}",works::capital(&fell)),("{dead}",dead.to_string()),("{alive}",alive.to_string()),("{standing}",standing),("{floor_boss}",wtok(Word::FloorBoss,"floor boss"))]));
        },
        Some(before)=>{
            let objective=match floor.and_then(|floor|floor.boss) {Some(boss)=>told_template(tab,"overview-objective",&[("{boss}",btok(boss)),("{floor_boss}",wtok(Word::FloorBoss,"floor boss")),("{floor}",the_floor(false))]),None=>told_template(tab,"overview-no-objective",&[])};
            opening.add(told_template(tab,"overview-floor",&[("{alive}",alive.to_string()),("{players}",world.players.len().to_string()),("{floor}",before.floor.to_string()),("{day}",before.time.day().to_string()),("{objective}",objective)]),[before.event]);
        },
    }
    chapters.push(opening);

    // What the story program recognised, the stories none of the cards took in.
    let stories=recognised(tab);
    let (told_chapters,claimed)=threads::chapters(tab,stories);
    chapters.extend(told_chapters);
    let _=tab.claimed.set(claimed.events.clone());

    // The records: the premise of the stretch, and what it leaves out of the cards. Statistics that tell no story are not here.
    let mut records=Chapter::new("Records");
    if let Some(first)=deaths.first() {
        records.headline=Some(told_counted(tab,"sheet-records-deaths",deaths.len(),&[]));
        records.heads.push((0,told_template(tab,"sheet-records-head-deaths",&[])));
        // How long nobody died is the fact that sets the first death apart; it is told as a premise once it is long enough to be one.
        let since=tab.since.map_or(0,|before|before.time.0);
        let quiet=first.time.0.saturating_sub(since)/a2_base::time::MINUTES_PER_DAY;
        let floor=tab.since.map_or(0,|before|before.floor);
        let name=match (tab.since.is_some(),quiet>=QUIET_DAYS_A_PREMISE) {(false,false)=>"records-first-death",(false,true)=>"records-first-death-after-quiet",(true,false)=>"records-first-death-on-floor",(true,true)=>"records-first-death-on-floor-after-quiet"};
        records.add(told_template(tab,name,&[("{who}",names(saved,&first.actors)),("{day}",first.time.day().to_string()),("{where}",ltok(first.location)),("{days}",quiet.to_string()),("{floor}",floor.to_string())]),[first.id]);
        if deaths.len()>1 {records.add(told_template(tab,"records-deaths",&[("{count}",works::capital(&a2_base::prose::number_word(deaths.len()-1))),("{rest}",if deaths.len()==2 {"other".to_owned()} else {"others".to_owned()})]),Vec::new());}
    } else {
        records.add(told_template(tab,if tab.since.is_some() {"records-no-deaths-on-floor"} else {"records-no-deaths"},&[]),Vec::new());
    }
    if let Some(discovery)=tab.events("discovery").first() {records.heads.push((records.paragraphs.len(),told_template(tab,"sheet-records-head-exploration",&[])));records.add(threads::said_event(tab,discovery),[discovery.id]);}
    // The claim of an event is a link and not a retelling; the records name no one a card has told.
    if !records.paragraphs.is_empty() {records.title=threads_title(tab);chapters.push(records);}
    chapters.extend(threads::gazette(tab,&claimed).map(|gazette|Chapter {table:true,..gazette}));
    let mut ending_chapter=Chapter::new("Ending");
    let end_text=match (tab.state,&world.ended) {
        (FloorState::Cleared {boss},_)=>{
            let alive=world.players.iter().filter(|player|player.is_alive()).count();
            format!("{} {}",told_template(tab,"ending-cleared",&[("{day}",world.time.day().to_string()),("{boss}",btok(boss)),("{floor}",the_floor(false))]),
                told_counted(tab,"ending-alive",world.players.len(),&[("{alive}",alive.to_string())]))
        },
        // The world's ending names the floor whose boss fell last, if the pack has several: the last of its floors fell, whether or not the run recorded why it stopped.
        (FloorState::Unfinished,_) if tab.floor.is_none()&&floors::frontier(content,&floors::clears(world,content)).is_none()&&!floors::clears(world,content).is_empty()=>{
            let clears=floors::clears(world,content);let last=clears.last().expect("a floor fell");
            let cleared=if several {named_floor(last.floor.into())} else {told_template(tab,"floor-only",&[])};
            let text=told_template(tab,"ending-cleared",&[("{day}",last.time.day().to_string()),("{boss}",btok(last.boss)),("{floor}",cleared)]);
            if several {format!("{text} {}",told_template(tab,"ending-none-standing",&[]))} else {text}
        },
        // A pack that names no floors still records that its run ended in a clear.
        (FloorState::Unfinished,Some(EndReason::FloorCleared{boss}))=>told_template(tab,"ending-cleared",&[("{day}",world.time.day().to_string()),("{boss}",btok(*boss)),("{floor}",told_template(tab,"floor-only",&[]))]),
        (FloorState::Unfinished,Some(EndReason::AllDead))=>told_template(tab,"ending-all-dead",&[("{day}",world.time.day().to_string()),("{floor}",the_floor(true))]),
        (FloorState::Unfinished,Some(EndReason::Stalled))=>{
            // The world as a whole says which floor still stood and who held it, where it has floors and some have fallen.
            let clears=floors::clears(world,content);
            match floors::frontier(content,&clears).filter(|_|tab.floor.is_none()&&several&&!clears.is_empty()).and_then(|floor|floor.boss.map(|boss|(floor.number,boss))) {
                Some((number,boss))=>told_template(tab,"ending-stalled-at",&[("{floor}",number.to_string()),("{boss}",btok(boss)),("{limit}",saved.meta.day_cap.to_string())]),
                None=>told_template(tab,"ending-stalled",&[("{floor}",the_floor(true)),("{limit}",saved.meta.day_cap.to_string())]),
            }
        },
        (FloorState::Unfinished,None)=>told_template(tab,"ending-in-progress",&[("{day}",world.time.day().to_string())]),
    };
    // An attempt records which boss it was on as its value; this floor's are the ones told here.
    let own_boss=floor.and_then(|floor|floor.boss);
    let on_this_boss=|event:&&ChronicleEvent|own_boss.is_none_or(|boss|event.value==i32::from(boss.0));
    let clear_events:Vec<EventId>=tab.events("boss-cleared").into_iter().filter(on_this_boss).map(|event|event.id).collect();
    ending_chapter.add(end_text,tab.events("run-ended").iter().map(|event|event.id).chain(clear_events));chapters.push(ending_chapter);
    chapters
}

/// One tab, rendered: its name on the tab bar, its part of the guide, its story, and the
/// entries its mentions open.
struct Page {
    key:String,label:(String,String),last:bool,
    /// Whether the page opens on this tab: the floor the run was on when it stopped, and the world when no floor is unfinished.
    home:bool,guide:String,story:String,entries:BTreeMap<String,Template>,icons:BTreeSet<u16>,
    /// The moment the page stands at, said as the note a sheet carries when this page's body is the one kept for its key.
    asof:String,
}

/// `shared` says the page has other tabs.
/// `before` is the tab told before this one, where there is one.
fn page(tab:&Tab,before:Option<&Tab>,shared:bool,chapters:&[Chapter],scores:&[i64],progression:Arc<Vec<board::FieldMoment>>,progression_index:usize,snapshots:Arc<economy::DailyEconomies>,assets:&Assets)->Page {
    let saved=&tab.saved;let world=&saved.world;
    // One moment's snapshot gives every repeated mention the same link and the
    // same sheet; each is rendered once and the sheets live in the library.
    let ctx=Ctx::new(saved,Standings::new(saved),tab.biographies(scores)).made_of(assets).with_reckoning(tab.reckoning().clone()).with_field_progression(progression,progression_index).with_economy_snapshots(snapshots).with_cause_parts(tab.cause_parts())
        .standing(tab.moment(),tab.reached,tab.floor,shared).telling_since(tab.since.map(|fall|fall.time)).run_told(tab.told.clone())
        .after(before.zip(tab.since).map(|(before,_)|{
            let then=&before.saved;
            let mut famous:Vec<_>=then.world.players.iter().map(|person|(then.world.fame_series(person.id).last().expect("every person has an initial fame sample").fame,person.id)).filter(|(fame,_)|*fame>0).collect();
            famous.sort_by_key(|(fame,id)|(std::cmp::Reverse(*fame),*id));
            sheets::Before {famous:famous.into_iter().map(|(_,id)|id).collect(),fought:u64::from(then.world.fight_count),economy:a2_analysis::economy::economy(&then.world,&then.content)}
        }));
    // The sidebar's People link opens the floor guide, which joins this tab's library here: the script finds it in every tab to read
    // each tab's standings.
    let directory=ctx.key(Ref::Directory(sheets::Directory::Floor));
    let link=link_of(tab,chapters);
    let told:Vec<_>=chapters.iter().enumerate().map(|(index,chapter)| {
        // A fight, a work or an outing a chapter has already opened is not offered again by a later paragraph of it.
        let mut shown=Shown::default();
        // A table of the day, the place and what was said there where every paragraph reads so; otherwise the paragraphs as they are.
        let rows=chapter.table.then(||gazette_rows(&ctx,chapter,&mut shown,&link)).flatten();
        let headline=match (&chapter.headline,&rows) {
            (Some(headline),_)=>Some(headline.clone()),
            (None,Some(rows))=>Some(told_template(tab,"sheet-gazette-lede",&[("{days}",told_counted(tab,"sheet-gazette-days",rows.iter().map(|row|row.2).collect::<BTreeSet<_>>().len(),&[])),("{towns}",told_counted(tab,"sheet-gazette-towns",rows.iter().map(|row|row.1).collect::<BTreeSet<_>>().len(),&[]))])),
            (None,None)=>None,
        };
        let paragraphs:Vec<_>=if rows.is_some() {Vec::new()} else {chapter.paragraphs.iter().enumerate().map(|(at,paragraph)|html(chapter.heads.iter().find(|(head,_)|*head==at).map_or(String::new(),|(_,head)|format!("<h3>{}</h3>",escape(head)))+&paragraph_html(&ctx,paragraph,&mut shown,&link))).collect()};
        context! {anchor=>tab.anchor(index),title=>chapter.title.clone(),headline,paragraphs,rows=>rows.map(|rows|rows.into_iter().map(|row|row.0).collect::<Vec<_>>())}
    }).collect();
    let reach=reach(&ctx,tab,chapters,&told,&directory,assets);
    // Where the stretch ended short of its end, the page says so under its title: it is the one thing the run's claim leaves out.
    let ending=chapters.iter().find(|chapter|chapter.title=="Ending").filter(|_|match (tab.state,tab.floor) {
        (FloorState::Cleared {..},_)=>false,
        (FloorState::Unfinished,Some(_))=>true,
        (FloorState::Unfinished,None)=>floors::frontier(&saved.content,&floors::clears(world,&saved.content)).is_some()||matches!(world.ended,Some(EndReason::AllDead|EndReason::Stalled)),
    }).and_then(|chapter|chapter.paragraphs.first()).map(|paragraph|rich_in(&ctx,&paragraph.text,&link));
    let front=match tab.floor {
        None=>front::world(&ctx,tab,chapters,&link,ending,ctx.timeline_figure("",true),ctx.economy_flow()),
        Some(_)=>front::floor(&ctx,tab,chapters,&link,ending,tab.definition().map_or_else(String::new,|floor|ctx.floor_map(floor))),
    };
    let story=assets.render("story.html",context! {view=>"page",front,destinations=>reach.bodies.into_iter().map(html).collect::<Vec<_>>()});
    let story=cards::apply(&story,&cards::Policy {subject:None,chips:cards::ChipReach::Section});
    let guide=reach.guide;
    let asof=assets.render("asof.html",context! {tab=>&tab.key,said=>told_template(tab,"report-told-so-far",&[("{day}",world.time.day().to_string()),("{when}",tab.moment().when(&tab.saved.world.telling))])});
    Page {key:tab.key.clone(),label:tab.label(),last:tab.last,home:false,guide,story,entries:ctx.entries(),icons:ctx.icons.take(),asof}
}

/// The address of a chapter of the tab, where there is one: the sheet the page builds from the chapter.
fn link_of<'t>(tab:&'t Tab,chapters:&'t [Chapter])->impl Fn(usize)->Option<String>+'t {move |at|(at<chapters.len()).then(||tab.anchor_of(&format!("section-chapter-{at}")))}

/// The guide of one tab and the destinations it leads to.
struct Reach {guide:String,bodies:Vec<String>}

/// What a tab holds beyond its front page, as the guide lists it and as the sections the script builds each destination's sheet from.
/// A destination of a single panel is that panel's own section; one of several is a section that holds them under its title. The
/// overview and the ending say again what the front page's title does, and are not told.
fn reach(ctx:&Ctx,tab:&Tab,chapters:&[Chapter],told:&[Value],directory:&str,assets:&Assets)->Reach {
    use panels::{Group,DESTINATIONS};
    let telling=&tab.saved.world.telling;
    let titled=|name:&str|telling.template(name).map(|template|template.text.clone());
    let at=|title:Option<String>|title.and_then(|title|chapters.iter().position(|chapter|chapter.title==title));
    let (records,gazette,meanwhile,front_page)=(at(titled("records-title")),at(titled("gazette-title")),at(titled("meanwhile-title")),at(titled("front-title")));
    let section=|index:usize|assets.render("story.html",context! {view=>"chapter",chapter=>told[index].clone()});
    let wrapped=|bare:&str,title:&str,bodies:&[String]|format!("<section id=\"{}\" class=\"destination\"><h2>{}</h2>{}</section>",tab.anchor_of(bare),escape(title),bodies.concat());
    let panels=panels::render(ctx,tab);
    let mut bodies=Vec::new();
    // A destination: the address it is opened by, its words, and the list the guide puts it in.
    let mut listed:Vec<(String,&'static str,Group)>=Vec::new();
    let stories=front::stories(tab,chapters);
    for destination in DESTINATIONS {
        let own:Vec<&(&str,String,String)>=panels.iter().filter(|(goes_to,..)|*goes_to==destination.id).collect();
        let (bare,body)=match destination.id {
            "stories"=>{
                let rows:Vec<Value>=front_page.into_iter().chain(stories.iter().copied()).map(|index|{
                    let (place,first,last)=ctx.span_of(&chapters[index]);
                    context! {title=>chapters[index].title.clone(),key=>front::opens(&format!("chapter-{index}")),detail=>html(ctx.where_and_when(&front::Story {index,chapter:&chapters[index],place,first,last},false))}
                }).collect();
                if rows.is_empty() {continue;}
                let mut bodies=vec![assets.render("story.html",context! {view=>"stories",anchor=>tab.anchor_of("stories"),stories=>rows})];
                bodies.extend(meanwhile.map(section));
                ("stories".to_owned(),bodies.concat())
            },
            "gazette"=>match gazette {Some(index)=>(format!("chapter-{index}"),section(index)),None=>continue},
            "records" if own.is_empty()=>match records {Some(index)=>(format!("chapter-{index}"),section(index)),None=>continue},
            "records"=>{
                let mut parts:Vec<String>=records.map(section).into_iter().collect();
                parts.extend(own.iter().map(|(_,_,body)|body.clone()));
                if parts.is_empty() {continue;}
                ("records".to_owned(),wrapped("records",destination.title,&parts))
            },
            _=>match own.as_slice() {
                []=>continue,
                [(_,anchor,body)]=>(anchor.rsplit('/').next().unwrap_or(anchor).to_owned(),body.clone()),
                several=>(destination.id.to_owned(),wrapped(destination.id,destination.title,&several.iter().map(|(_,_,body)|body.clone()).collect::<Vec<_>>())),
            },
        };
        listed.push((bare,destination.title,destination.group));
        bodies.push(body);
    }
    // Each story is its own destination, reached from the front page and the stories list and not listed in the guide.
    let story_links:Vec<Value>=front_page.into_iter().chain(stories.iter().copied()).map(|index|{
        bodies.push(section(index));
        context! {anchor=>tab.anchor_of(&format!("section-chapter-{index}")),chapter=>tab.anchor(index),title=>chapters[index].title.clone()}
    }).collect();
    let list=|title:&str,group:Group,directory:Option<&str>|{
        let links:Vec<Value>=listed.iter().filter(|(_,_,member)|*member==group).map(|(bare,title,_)|context! {anchor=>tab.anchor_of(&format!("section-{bare}")),chapter=>tab.anchor_of(bare),title=>*title}).collect();
        (!links.is_empty()||directory.is_some()).then(||context! {title,links,directory})
    };
    let lists:Vec<Value>=[list("This floor",Group::Floor,None),list("Read",Group::Read,None),list("Look up",Group::LookUp,Some(directory))].into_iter().flatten().collect();
    Reach {guide:assets.render("sidebar.html",context! {lists,told=>story_links}),bodies}
}

/// The rows of a chapter laid out as a table, as markup, with each row's place for counting: a paragraph that begins with its day and its
/// place, as the gazette tells them. A paragraph that does not read so leaves the chapter as paragraphs.
fn gazette_rows(ctx:&Ctx,chapter:&Chapter,shown:&mut Shown,chapter_link:&dyn Fn(usize)->Option<String>)->Option<Vec<(minijinja::Value,LocationId,u32)>> {
    let mut rows=Vec::new();
    for paragraph in &chapter.paragraphs {
        let rest=paragraph.text.strip_prefix("Day ")?;
        let (day,rest)=rest.split_once(", ")?;
        let day:u32=day.parse().ok()?;
        let rest=rest.strip_prefix('\0')?;
        let (token,said)=rest.split_once("\0: ")?;
        let Ref::Location(place)=token_ref(token).0 else {return None;};
        // The row's chips are those of its sentences; the paragraph is marked up once, so a chip is offered once to the table.
        rows.push((context! {day,place=>html(ctx.mention(Ref::Location(place))),said=>html(rich_in(ctx,said,chapter_link)+&ctx.chips(&paragraph.evidence,shown))},place,day));
    }
    (!rows.is_empty()).then_some(rows)
}

/// One paragraph of a chapter as markup: its words with their links and the chips its evidence asks for.
fn paragraph_html(ctx:&Ctx,paragraph:&ChapterParagraph,shown:&mut Shown,chapter_link:&dyn Fn(usize)->Option<String>)->String {
    let lead=paragraph.label.map_or(String::new(),|label|format!("<strong class=\"lead\">{}</strong> ",escape(label)));
    let said=rich_in(ctx,&paragraph.text,chapter_link);
    // A why that the motive digest has nothing to say of is left out, slot and all.
    if paragraph.label==Some("Why")&&said.is_empty() {return String::new();}
    let body=said+&ctx.chips(&paragraph.evidence,shown);
    format!("<p>{lead}{body}</p>")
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
    let mut pages=pages;
    if !pages.iter().any(|page|page.home) {if let Some(page)=pages.iter_mut().find(|page|page.last) {page.home=true;}}
    let phase=RenderClock::start();
    let library=library(&pages,assets);
    timings.library+=phase.elapsed();
    let phase=RenderClock::start();
    let icons=icons::table(&saved.codex.lore.icons,&pages.iter().flat_map(|page|page.icons.iter().copied()).collect());
    let out=assets.render("document.html",context! {
        seed=>saved.meta.seed,
        style=>html(assets.style.as_str()),
        // The world leads the pager and the floors follow in the order they were climbed.
        bar=>pages.iter().filter(|page|page.last).chain(pages.iter().filter(|page|!page.last)).map(|page|context! {key=>&page.key,name=>&page.label.0,note=>&page.label.1,last=>page.last,home=>page.home}).collect::<Vec<_>>(),
        pages=>pages.into_iter().map(|page|context! {key=>page.key,last=>page.last,home=>page.home,guide=>html(page.guide),story=>html(page.story)}).collect::<Vec<_>>(),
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
    // Which sheets each opens is read from its markup once, and not again on every round of the spreading.
    let opened:Vec<Vec<usize>>=things.iter().map(|(_,template,_)|template.opens().into_iter().filter_map(|key|at.get(key).copied()).collect()).collect();
    loop {
        let mut grew=false;
        for from in 0..things.len() {
            let tabs=things[from].2.clone();
            for to in &opened[from] {
                for tab in &tabs {grew|=things[*to].2.insert(*tab);}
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
    let stored=stored_sheets(pages);
    let (names,sheets):(Vec<&Stored>,Vec<&Stored>)=stored.iter().partition(|sheet|sheet.template.is_name_only());
    let said=|sheets:Vec<&Stored>|sheets.into_iter().map(|sheet|sheet.template.html(assets,sheet.serves.as_ref().map(|tabs|tabs.join(" ")).as_deref())).collect::<String>();
    format!("{}<div id=\"report-names\" hidden>{}</div>",said(sheets),said(names))
}
mod fragments;


#[cfg(test)]
mod tests;
