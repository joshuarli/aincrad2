//! Mentions and the library of entries behind them.
//!
//! Prose never embeds detail markup. A mention is a short link; what it opens is an
//! entry (what a tooltip says of the thing, and its sheet) rendered once into the page's
//! library, however many times the thing is mentioned and however deeply sheets link to
//! one another. Things of this world (a player, a place, a kept fight) and terms of the
//! rules (a status, a gauge, a word of the report's own) are entries alike, so the page's
//! script needs to know nothing of either.
use std::cell::{Cell,OnceCell,RefCell};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use hashbrown::{HashMap,HashSet};
use std::fmt::Display;
use minijinja::{context,Value};
use super::assets::html;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use a2_analysis::{biography::BiographyIndex,history,scales};
use a2_analysis::told::{Entity,Mentioned,Rule};
use a2_base::ids::{BossId,EventId,ExpeditionId,FightId,ItemId,ItemKindId,LocationId,LotId,MonsterId,PlayerId};
use a2_sim::bridge::FightRecord;
use a2_sim::state::Life;
use super::codex::{class_name,NamedTerms,Term,Word};
use super::{escape,gear_name,proper_name,rarity_name,Standings};
use super::skeleton::Skeleton;
use crate::storage::SavedRun;

/// A directory opened from the world guide.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Directory {
    /// The first screen of everyone and everything a tab has reached.
    Floor,
    /// All of them: every person, creature and place.
    Complete}

/// A part of the index, where what belongs to no sheet in particular is kept: the terms of the rules in the glossary,
/// and the places no one has been to.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum IndexPart {Conditions,Stats,Words,Lore,Fight,Places}

/// Everything the report can open.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Ref {Directory(Directory),Index(IndexPart),
    /// Every entry of a long part of the glossary, whole, which the part's own sheet is the first screen of.
    Listing(IndexPart),Group(a2_base::ids::GroupId),Player(PlayerId),Location(LocationId),Boss(BossId),Monster(MonsterId),Kind(ItemKindId),Gear(ItemId),Fight(FightId),Term(Term),
    /// A kind of item at one grade, as carried: its figures are reckoned at that grade.
    Graded(ItemKindId,u8),
    /// A notable work, by the chronicle event it is told at.
    Work(EventId),
    /// A followed count of something made or caught: one making, or one catch.
    Lot(LotId),
    /// A roster that kept hunting in one party, by the first hunt it made together.
    Company(EventId),
    /// A home that has held two people at once.
    Household(a2_base::ids::DwellingId),
    /// The company of a raid that mustered.
    Raid(a2_base::ids::RaidId),
    BossMarches(BossId),
    /// Why an event happened: what its first actor was choosing between and acting on.
    Why(EventId),
    /// One death, and the chain that led to it.
    Death(PlayerId),
    /// A fact of note, and how it went from hand to hand.
    Fact(a2_sim::state::FactKey),
    /// One group's outing beyond a safe place, of those the run holds.
    Expedition(ExpeditionId),
    /// One person's record in one craft: what they made of it.
    Craft(PlayerId,a2_base::ids::SkillId),
    /// The bands one person has been of, and their part in each.
    Bands(PlayerId),
    /// Every band of the stretch a tab tells: what the bands destination leaves out of its lines.
    BandRoll,
    /// The lines of one person's part in the bands they have been of, the ledger's long list told one by one.
    BandLines(PlayerId),
    /// A small wonder, and who first stopped for it.
    Wonder(a2_base::ids::MomentId),
    /// The things of one rarity that the economy counts as made, landed or eaten, and were followed.
    Rare(a2_analysis::economy::Counted,a2_content::ItemRarity)}
/// Whether an entry is a tab's own view of itself and not a sheet about a thing, so that each tab keeps its own.
pub(super) fn is_view(key:&str)->bool {key.starts_with("directory-")}
impl From<Entity> for Ref {
    fn from(entity:Entity)->Self {
        match entity {
            Entity::Player(id)=>Self::Player(id),Entity::Location(id)=>Self::Location(id),Entity::Monster(id)=>Self::Monster(id),
            Entity::Boss(id)=>Self::Boss(id),Entity::Kind(id)=>Self::Kind(id),Entity::Gear(id)=>Self::Gear(id),Entity::Rule(rule)=>Self::Term(Term::Rule(rule)),
            Entity::Career(id)=>Self::Term(Term::Career(id)),Entity::Trait(id)=>Self::Term(Term::Trait(id)),Entity::Moment(id)=>Self::Wonder(id),
        }
    }
}
impl From<Term> for Ref {fn from(term:Term)->Self {Self::Term(term)}}
impl From<Rule> for Ref {fn from(rule:Rule)->Self {Self::Term(Term::Rule(rule))}}
impl From<Word> for Ref {fn from(word:Word)->Self {Self::Term(Term::Word(word))}}
impl Ref {
    /// The entry's name in the library and in the page's address.
    pub(super) fn key(self)->String {
        match self {
            Self::Directory(Directory::Floor)=>"directory-floor".into(),
            Self::Directory(Directory::Complete)=>"directory-all".into(),
            Self::Index(part)=>part.key().into(),
            Self::Listing(part)=>format!("{}-all",part.key()),
            Self::Group(id)=>format!("u{}",id.0),
            Self::Player(id)=>format!("p{}",id.0),Self::Location(id)=>format!("l{}",id.0),Self::Boss(id)=>format!("b{}",id.0),Self::Monster(id)=>format!("m{}",id.0),
            Self::Kind(id)=>format!("k{}",id.0),Self::Graded(id,grade)=>format!("k{}g{grade}",id.0),Self::Gear(id)=>format!("g{}",id.0),Self::Fight(id)=>format!("e{}",id.0),Self::Term(term)=>term.key(),
            Self::Work(id)=>format!("w{}",id.0),Self::Lot(id)=>format!("s{}",id.0),Self::Expedition(id)=>format!("x{}",id.0),
            Self::Company(id)=>format!("c{}",id.0),Self::Household(id)=>format!("h{}",id.0),Self::Raid(id)=>format!("r{}",id.0),
            Self::BossMarches(id)=>format!("bm{}",id.0),
            Self::Why(id)=>format!("y{}",id.0),Self::Death(id)=>format!("d{}",id.0),
            Self::Fact(key)=>format!("f{}x{}x{}",key.kind.0,key.a,key.b),
            Self::Craft(who,skill)=>format!("q{}x{}",who.0,skill.0),
            Self::Bands(who)=>format!("n{}",who.0),
            Self::BandRoll=>"bands-roll".into(),
            Self::BandLines(who)=>format!("n{}l",who.0),
            Self::Wonder(id)=>format!("o{}",id.0),
            Self::Rare(counted,rarity)=>format!("t{}x{}",counted as u8,rarity as u8),
        }
    }
}

/// Recorded fights reachable from chronicle events: boss attempts first, then kept
/// encounters, each by its place in the run. Event IDs are durable references; their
/// values need not be chronicle slots.
pub(super) struct BattleIndex {by_event:Vec<(EventId,Vec<usize>)>,targets:Vec<Ref>}
impl BattleIndex {
    pub(super) fn new(saved:&SavedRun)->Self {
        let mut indexed=Vec::new();
        let recorded=saved.world.fights.iter().map(|fight|(Ref::Fight(fight.id),&fight.events));
        let mut targets=Vec::new();
        for (index,(target,events)) in recorded.enumerate() {
            targets.push(target);
            for event in events {indexed.push((*event,index));}
        }
        indexed.sort_unstable();
        let mut by_event:Vec<(EventId,Vec<usize>)>=Vec::new();
        for (event,index) in indexed {
            if let Some((_,indices))=by_event.last_mut().filter(|(last,_)|*last==event) {indices.push(index);} else {by_event.push((event,vec![index]));}
        }
        Self {by_event,targets}
    }
    fn fights(&self,evidence:&[EventId])->Vec<usize> {
        let mut fights:Vec<_>=evidence.iter().filter_map(|event|self.by_event.binary_search_by_key(event,|(id,_)|*id).ok().map(|at|&self.by_event[at].1)).flatten().copied().collect();
        fights.sort_unstable();fights.dedup();fights
    }
}

/// The most people a tab gives a full sheet: a tuning knob for the size of the page. It is left
/// unbounded, so everyone a tab lists (see `LISTED_PLAYERS`) has a full sheet. Lowering it below
/// the number of people gives full sheets only to those of its first places in the standings that
/// the page itself names, and everyone else a brief one: a page of ten thousand full sheets
/// could not be opened, and neither could one with a full sheet for each of five hundred people
/// on every floor.
pub(super) const FULL_SHEETS:usize=usize::MAX;
/// How many people a tab lists in its directory and gives a sheet at all, the first places in
/// its standings. Past it a person is named in plain words wherever they appear: a tab's size
/// is bounded by this and not by how many people the world has.
pub(super) const LISTED_PLAYERS:usize=200;
const FEATURED_DIRECTORY:usize=30;
/// How many facts of note a tab gives their own sheet, the most traded and most widely
/// heard first. The rest are named in plain words wherever they are listed: a tab's size
/// is bounded by its budget and not by how much its stretch of the run happened to hold.
pub(super) const FACT_SHEETS:usize=16;
/// How many kept fights a tab gives their own sheet: raids, then boss battles, then fatal
/// ones, then the hard ones with the most fighters. Narration is the largest thing a sheet holds.
pub(super) const FIGHT_SHEETS:usize=5;
/// How many bands and how many expeditions a tab gives their own sheet: the largest bands, and
/// the raids and then the busiest outings of its stretch.
pub(super) const BAND_SHEETS:usize=24;
pub(super) const EXPEDITION_SHEETS:usize=24;

/// How things stood when the floor before a tab's fell: what a later tab measures change against.
pub(super) struct Before {
    /// Everyone with any fame then, the most famous first.
    pub(super) famous:Vec<PlayerId>,
    /// How many fights had been fought, kept or not.
    pub(super) fought:u64,
    /// The economy then, which a later tab's economy is the difference from.
    pub(super) economy:a2_analysis::economy::Economy,
}

/// The things of one category that get a sheet, chosen up front by rank, and how many of
/// the category's candidates did not make it.
pub(super) struct Budget<T> {pub(super) granted:BTreeSet<T>,pub(super) omitted:usize}
impl<T:Ord+Copy> Budget<T> {
    /// The first `limit` of `ranked`, which is already in order of claim.
    fn of(ranked:Vec<T>,limit:usize)->Self {
        let omitted=ranked.len().saturating_sub(limit);
        Self {granted:ranked.into_iter().take(limit).collect(),omitted}
    }
}

/// Entries by key: those asked for and not yet written, and those written.
#[derive(Default)]
struct Library {known:HashSet<String>,queued:VecDeque<Ref>,sheets:BTreeMap<String,Template>,
    /// The terms folded into each sheet, by the key of the sheet they stand in.
    folds:BTreeMap<String,(Ref,Vec<super::folds::Fold>)>}

/// A wording whose own words are escaped and whose `{tokens}` are replaced by markup.
fn say_words(name:&str,text:&str,values:&[(&str,String)])->String {
    let (mut out,mut rest)=(String::new(),text);
    while let Some(open)=rest.find('{') {
        let close=open+rest[open..].find('}').expect("a token closes");
        let value=&values.iter().find(|(token,_)|*token==&rest[open..=close]).unwrap_or_else(||panic!("unresolved token in {name}")).1;
        // A template cannot know the sound of the word that is filled in after its "a".
        out.push_str(&escape(&a2_base::prose::agree_trailing(&rest[..open],&super::works::spoken(value))));
        out.push_str(value);
        rest=&rest[close+1..];
    }
    out.push_str(&escape(rest));out
}

/// A frozen reference keeps its styling metadata across every mention in one history.
struct LinkMetadata {class:&'static str,kind:&'static str,attrs:String,label:String}

/// One written entry as the page stores it: an inert template. `head` is its attributes
/// and `body` its sheet. Two tabs whose entry for a key is the same in both store it once.
#[derive(Clone,PartialEq,Eq)]
pub(super) struct Template {head:String,body:String}
impl Template {
    /// The keys of the entries its body links to or draws a mark for.
    pub(super) fn opens(&self)->Vec<&str> {
        ["data-ref=\"","data-term=\"","data-deferred-ref=\"","data-fold=\""].iter().flat_map(|attribute|self.body.split(attribute).skip(1).filter_map(|rest|rest.split('"').next())).collect()
    }
    /// Whether it opens nothing: a name with its tooltip.
    pub(super) fn is_name_only(&self)->bool {self.body.is_empty()}
    /// The same entry with the note that it is told as of a moment, after everything it says.
    pub(super) fn told_as_of(&self,note:&str)->Template {Template {head:self.head.clone(),body:format!("{}{note}",self.body)}}
    /// The template element. `tabs` names the tabs it serves when it does not serve them all.
    pub(super) fn html(&self,assets:&super::Assets,tabs:Option<&str>)->String {
        let floors=tabs.map_or(String::new(),|tabs|super::presentation::data(assets,"floors",tabs));
        // An entry with nothing to open is only a name, a tooltip and where it is kept. It is not a sheet, so it is not
        // stored as one: the page's script keeps it in the library beside the sheets.
        if self.body.is_empty() {return assets.render_inline("library-stub.html",&[("head",&self.head),("floors",&floors)]);}
        assets.render_inline("library-entry.html",&[("head",&self.head),("floors",&floors),("body",&self.body)])
    }
}

/// A page's library as tests read it: the entries that open nothing are stored as bare elements, and are read here as the empty
/// templates they stand for.
#[cfg(test)]
pub(super) fn as_templates(html:&str)->String {
    html.replace("<s-n ","<template ").replace("</s-n>","</template>").replace("<div id=\"report-names\" hidden>","")
}

/// When a history stands. The last tab stands at the end of the run; a tab before it
/// stands at the fall of a floor the run went on past.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Moment {End,FloorFell(u8)}
impl Moment {
    /// "12 of 100 players ended the run in it", or of an earlier moment "12 of 100 players
    /// were in it when floor 1 fell": `ended` and `stood` are how each is said.
    pub(super) fn count(self,telling:&a2_content::telling::TellingPack,holders:usize,of:usize,ended:&str,stood:&str)->String {
        let values=[("{holders}",holders.to_string()),("{ended}",ended.to_owned()),("{stood}",stood.to_owned())];
        match self {
            Self::End=>super::told::say_counted(telling,"moment-count-end",u64::try_from(of).expect("a count fits"),&values),
            Self::FloorFell(floor)=>super::told::say_counted(telling,"moment-count-floor-fell",u64::try_from(of).expect("a count fits"),&[values.as_slice(),&[("{floor}",floor.to_string())]].concat()),
        }
    }
    /// "at the end of the run", or "when floor 1 fell".
    pub(super) fn when(self,telling:&a2_content::telling::TellingPack)->String {
        match self {Self::End=>super::told::say(telling,"moment-end",&[]),Self::FloorFell(floor)=>super::told::say(telling,"moment-floor-fell",&[("{floor}",floor.to_string())])}
    }
}

/// One thing the page can open. `kind` styles it and `tip` is what hovering over a
/// mention of it says, as plain text, one tooltip line per newline-separated figure;
/// `body` and `attrs` are trusted markup, `attrs` for the template element (podium rank
/// styling, a sheet's size).
pub(super) struct Entry {pub(super) kind:&'static str,pub(super) eyebrow:String,pub(super) title:String,pub(super) tip:String,pub(super) body:String,pub(super) attrs:String}

/// A labelled grid of short values. Labels and values are trusted markup: callers escape
/// any text they interpolate.
#[derive(Default)]
pub(super) struct Facts {rows:Vec<Value>}
impl Facts {
    pub(super) fn add(mut self,label:impl Display,value:impl Display)->Self {
        self.rows.push(context! {label=>html(label.to_string()),value=>html(value.to_string()),described=>false});self
    }
    /// Long authored prose reads below its label, across the sheet.
    pub(super) fn described_as(mut self,value:impl Display)->Self {
        self.rows.push(context! {label=>"Described as",value=>html(value.to_string()),described=>true});self
    }
    /// The rows, for a template that lays them out itself.
    pub(super) fn rows(self)->Vec<Value> {self.rows}
    pub(super) fn html(self,assets:&super::Assets,class:&str)->String {assets.render("facts.html",context! {rows=>self.rows,class})}
}

/// A sheet as a run of plain parts in order: an opening line, grids of facts, headed
/// timelines and lists. What is said is trusted markup, as a sentence with its
/// links is; the template lays the parts out.
#[derive(Default)]
pub(super) struct Blocks {parts:Vec<Value>}
impl Blocks {
    pub(super) fn lede(mut self,said:impl Display)->Self {self.parts.push(context! {is=>"lede",said=>html(said.to_string())});self}
    /// A grid of facts, laid out as `class` says; nothing where there are none.
    pub(super) fn facts(mut self,facts:Facts,class:&str)->Self {let rows=facts.rows();if !rows.is_empty() {self.parts.push(context! {is=>"facts",rows,class});}self}
    pub(super) fn html(self,assets:&super::Assets)->String {if self.parts.is_empty() {String::new()} else {assets.render("blocks.html",context! {blocks=>self.parts})}}
}

/// Explanation text that knows which of its words name something the page can open. It
/// reads as plain text in a tooltip and as linked text in a sheet, so an explanation is
/// written once.
#[derive(Clone,Default)]
pub(super) struct Prose {pub(super) text:String,marks:Vec<(Range<usize>,Ref)>}
impl Prose {
    pub(super) fn new(text:impl AsRef<str>)->Self {Self::default().say(text)}
    pub(super) fn say(mut self,text:impl AsRef<str>)->Self {self.text.push_str(text.as_ref());self}
    /// `label` as a mention of `target`.
    pub(super) fn name(mut self,target:impl Into<Ref>,label:impl AsRef<str>)->Self {
        let start=self.text.len();self.text.push_str(label.as_ref());self.marks.push((start..self.text.len(),target.into()));self
    }
    pub(super) fn then(mut self,other:Prose)->Self {
        let base=self.text.len();self.text.push_str(&other.text);
        self.marks.extend(other.marks.into_iter().map(|(range,target)|(base+range.start..base+range.end,target)));self
    }
    pub(super) fn join(parts:impl IntoIterator<Item=Prose>,separator:&str)->Self {
        let mut joined=Self::default();
        for (index,part) in parts.into_iter().enumerate() {if index>0 {joined=joined.say(separator);}joined=joined.then(part);}
        joined
    }
    pub(super) fn is_empty(&self)->bool {self.text.is_empty()}
}

/// Everything needed to render mentions and entries from one completed run.
pub(super) struct Ctx<'a> {
    pub(super) saved:&'a SavedRun,pub(super) standings:Standings,
    pub(super) biographies:Rc<BiographyIndex>,pub(super) outings:a2_analysis::outings::Outings<'a>,battles:BattleIndex,library:RefCell<Library>,
    link_metadata:RefCell<HashMap<String,LinkMetadata>>,
    /// The notable works of this history.
    pub(super) works:super::works::WorkIndex,
    /// What the world keeps about its things, and the stories of those worth following.
    pub(super) things:a2_analysis::things::Things,pub(super) noted:OnceCell<super::things::Noted>,
    /// The terms prose may name without saying so, built the first time it is needed.
    pub(super) names:OnceCell<NamedTerms>,
    /// The entry being written, which prose in it does not link back to.
    pub(super) writing:Cell<Option<Ref>>,
    pub(super) moment:Moment,
    /// The last floor this history has reached, when the pack names floors: what belongs to
    /// a floor above it is not yet part of this history.
    pub(super) reached:Option<u8>,
    /// The one floor this history tells, or none when it tells the whole world.
    pub(super) floor:Option<u8>,
    /// Whether the page holds other tabs, whose entries this history's are stored with.
    shared:bool,
    /// The people the page itself names: in its story, panels, or first thirty directory
    /// ranks by XP. In a world too large for everyone to have a full sheet, these have one.
    pub(super) featured:RefCell<Vec<bool>>,
    /// Whether everyone has a full sheet: so in any world of at most `FULL_SHEETS` people, which is every world while it is unbounded.
    pub(super) all_full:bool,
    /// How things stood at the moment of the tab before this one, for what is said as a change.
    pub(super) before:Option<Before>,
    /// When the stretch this tab tells began: the fall of the floor before it. Nothing for the first tab.
    pub(super) since:Option<a2_base::SimTime>,
    /// Who did most at each kind of work, ranked the first time it is asked for.
    pub(super) bands:OnceCell<Vec<a2_analysis::guilds::GroupHistory>>,
    /// For each person, the places among `bands` of the histories that name them, ascending.
    pub(super) band_of:OnceCell<Vec<Vec<usize>>>,
    pub(super) fields:OnceCell<Vec<a2_analysis::fields::Field>>,
    pub(super) field_progression:Arc<Vec<super::board::FieldMoment>>,pub(super) progression_index:usize,
    pub(super) nerve:OnceCell<Vec<super::nerve::History>>,
    /// What was made, sold, earned and spent, added up the first time it is asked for.
    /// The economy of the stretch this history tells.
    pub(super) economy:OnceCell<a2_analysis::economy::Economy>,
    /// The economy from the start of the run to this history's moment.
    pub(super) economy_to_date:OnceCell<a2_analysis::economy::Economy>,
    /// The economy at each moment the run kept its state for, read the first time the economy is drawn.
    pub(super) economy_days:OnceCell<Vec<Arc<super::economy::Moment>>>,
    /// Frozen daily aggregates shared by the histories displayed in one report.
    pub(super) economy_snapshots:Arc<super::economy::DailyEconomies>,
    /// What each place held, and where everyone was week by week, counted the first time a place or a map is drawn.
    pub(super) places:OnceCell<Vec<a2_analysis::places::PlaceFigures>>,
    /// How every fact of note travelled, read the first time one is asked for.
    pub(super) travels:OnceCell<Rc<Vec<a2_analysis::knowledge::Travel>>>,
    pub(super) dealings:OnceCell<Rc<Vec<a2_analysis::knowledge::Dealings>>>,
    pub(super) hearings:OnceCell<Vec<Vec<(usize,usize)>>>,
    /// The facts and fights of this tab's stretch that have a sheet, and how many were left without one.
    pub(super) fact_budget:OnceCell<Budget<a2_sim::state::FactKey>>,
    pub(super) fight_budget:OnceCell<Budget<FightId>>,
    pub(super) band_budget:OnceCell<Budget<a2_base::ids::GroupId>>,
    pub(super) expedition_budget:OnceCell<Budget<ExpeditionId>>,
    pub(super) renown:OnceCell<super::renown::RenownIndex>,
    /// Prior histories shared by all narrated fights in this frozen report.
    pub(super) dossiers:OnceCell<a2_analysis::fights::DossierIndex<'a>>,
    /// Death event identities, retained independently of chronicle slots.
    pub(super) death_events:OnceCell<Vec<EventId>>,
    /// What each person's death was of, read for everyone once: every creature's sheet asks who fell to it.
    pub(super) death_causes:OnceCell<Vec<Option<a2_analysis::why::DeathCause>>>,
    /// The chronicle's events in order, under the person each names first, so a sheet about one
    /// person reads their events and not the whole chronicle.
    pub(super) led_by:OnceCell<Vec<Vec<&'a a2_sim::state::ChronicleEvent>>>,
    /// The same events under the place each happened at, for the sheet of a place.
    pub(super) happened_at:OnceCell<Vec<Vec<&'a a2_sim::state::ChronicleEvent>>>,
    /// The decisions kept beside the run, by whose they were.
    pub(super) decisions:a2_analysis::why::Decisions,
    /// The cause relation of the chronicle both ways, for the digests of why sheets.
    pub(super) cause_index:OnceCell<a2_analysis::motive::CauseIndex<'a>>,
    /// The cause relation of this moment's chronicle where the caller has already read it for another use.
    pub(super) cause_parts:Option<&'a a2_analysis::motive::CauseIndexParts>,
    /// Whether the digest of an event says anything, for the rows that link to it.
    pub(super) speaks:RefCell<HashMap<EventId,bool>>,
    /// The digest of each event asked about, read once however many surfaces and tabs of the same world tell it.
    pub(super) digests:Rc<RefCell<HashMap<EventId,Rc<a2_analysis::motive::Digest>>>>,
    /// Whether the why of an event is a sheet of its own, by event.
    pub(super) why_sheets:RefCell<HashMap<EventId,bool>>,
    /// What passed between every two people, and the groups they formed, gathered the first time either is asked for.
    /// What is so of the facts people hold, worked out once for the history.
    pub(super) truths:a2_analysis::knowledge::Truths<'a>,
    pub(super) ties:OnceCell<Rc<a2_analysis::ties::Ties>>,pub(super) notable:OnceCell<Arc<a2_analysis::notability::Reckoning>>,pub(super) tie_teller:OnceCell<a2_analysis::tie_tales::TieTeller<'a>>,pub(super) groups:OnceCell<super::ties::Groups>,
    /// The run's days and where each life was spent, read the first time either is drawn.
    pub(super) timeline:OnceCell<a2_analysis::timeline::WorldTimeline>,pub(super) stays:OnceCell<Vec<Vec<a2_analysis::timeline::Stay>>>,
    /// The markup the entries are written in.
    pub(super) assets:&'a super::Assets,
    /// The pictures the entries written so far ask for, which the page draws once each.
    pub(super) icons:RefCell<BTreeSet<u16>>,
    item_kinds:OnceCell<BTreeSet<ItemKindId>>,
    gear_sheets:OnceCell<HashSet<ItemId>>,
    /// How the run's stories and deaths are told, built from the final world; a context made without it builds it from its own.
    run:OnceCell<Arc<super::told::Told>>,
}
impl<'a> Ctx<'a> {
    pub(super) fn new(saved:&'a SavedRun,standings:Standings,biographies:Rc<BiographyIndex>)->Self {
        Self {truths:a2_analysis::knowledge::Truths::new(&saved.world),featured:RefCell::new(vec![false;saved.world.players.len()]),all_full:saved.world.players.len()<=FULL_SHEETS,since:None,before:None,saved,standings,biographies,outings:a2_analysis::outings::Outings::new(&saved.world,&saved.content),decisions:a2_analysis::why::Decisions::new(saved.world.players.len(),&saved.decisions),battles:BattleIndex::new(saved),works:super::works::WorkIndex::new(saved),things:a2_analysis::things::Things::new(&saved.world,&saved.content),noted:OnceCell::new(),library:RefCell::default(),link_metadata:RefCell::default(),names:OnceCell::new(),writing:Cell::new(None),moment:Moment::End,reached:None,floor:None,shared:false,bands:OnceCell::new(),band_of:OnceCell::new(),digests:a2_analysis::frozen::memo(&saved.world,Default::default),fields:OnceCell::new(),field_progression:Arc::new(Vec::new()),progression_index:0,nerve:OnceCell::new(),economy:OnceCell::new(),economy_to_date:OnceCell::new(),economy_days:OnceCell::new(),economy_snapshots:Arc::default(),timeline:OnceCell::new(),stays:OnceCell::new(),ties:OnceCell::new(),cause_index:OnceCell::new(),cause_parts:None,speaks:RefCell::default(),why_sheets:RefCell::default(),notable:OnceCell::new(),tie_teller:OnceCell::new(),groups:OnceCell::new(),travels:OnceCell::new(),dealings:OnceCell::new(),hearings:OnceCell::new(),fact_budget:OnceCell::new(),fight_budget:OnceCell::new(),band_budget:OnceCell::new(),expedition_budget:OnceCell::new(),renown:OnceCell::new(),dossiers:OnceCell::new(),death_events:OnceCell::new(),death_causes:OnceCell::new(),led_by:OnceCell::new(),happened_at:OnceCell::new(),places:OnceCell::new(),assets:super::Assets::built_in(),icons:RefCell::default(),item_kinds:OnceCell::new(),gear_sheets:OnceCell::new(),run:OnceCell::new()}
    }
    /// The same history told from the run's stories as already grouped.
    pub(super) fn run_told(self,told:Arc<super::told::Told>)->Self {let _=self.run.set(told);self}
    pub(super) fn run(&self)->&super::told::Told {self.run.get_or_init(||Arc::new(super::told::Told::new(self.saved)))}
    /// The events whose first actor is `who`, in the order the chronicle holds them.
    pub(super) fn events_led_by(&self,who:PlayerId)->&[&'a a2_sim::state::ChronicleEvent] {
        &self.led_by.get_or_init(||{
            let mut led=vec![Vec::new();self.saved.world.players.len()];
            for event in &self.saved.world.chronicle {if let Some(first) = event.actors.first() {led[first.index()].push(event);}}
            led
        })[who.index()]
    }
    /// The events that happened at `place`, in the order the chronicle holds them. A broken
    /// promise is recorded wherever the breaker happened to be, but what happened is told
    /// as a meeting elsewhere, so it belongs to the place the meeting was to be at.
    pub(super) fn events_at(&self,place:LocationId)->&[&'a a2_sim::state::ChronicleEvent] {
        &self.happened_at.get_or_init(||{
            let mut at=vec![Vec::new();self.saved.content.locations.len()];
            let broken=self.saved.content.runtime.chronicle(a2_content::runtime::ChronicleName::CommitmentBroken);
            for event in &self.saved.world.chronicle {
                let meeting=event.commitment.filter(|_|Some(event.kind)==broken).and_then(|promise|self.saved.world.standing.commitments.get(promise.index())).and_then(|promise|promise.location);
                at[meeting.unwrap_or(event.location).index()].push(event);
            }
            at
        })[place.index()]
    }
    /// The same history as one tab of a page: standing at `moment`, having reached no floor
    /// above `reached`, and `shared` when the page has other tabs.
    pub(super) fn standing(mut self,moment:Moment,reached:Option<u8>,floor:Option<u8>,shared:bool)->Self {self.moment=moment;self.reached=reached;self.floor=floor;self.shared=shared;self}
    /// The same history set against how things stood at the tab before.
    pub(super) fn after(mut self,before:Option<Before>)->Self {self.before=before;self}
    /// The ranks by field at every history tab, shared by its player directory.
    /// The same history as a page made of `assets`.
    pub(super) fn made_of(mut self,assets:&'a super::Assets)->Self {self.assets=assets;self.link_metadata.get_mut().clear();self}
    pub(super) fn with_field_progression(mut self,progression:Arc<Vec<super::board::FieldMoment>>,index:usize)->Self {self.field_progression=progression;self.progression_index=index;self}
    /// The same history with how notable its events are already reckoned.
    pub(super) fn with_reckoning(self,reckoning:Arc<a2_analysis::notability::Reckoning>)->Self {let _=self.notable.set(reckoning);self}
    pub(super) fn with_cause_parts(mut self,parts:&'a a2_analysis::motive::CauseIndexParts)->Self {self.cause_parts=Some(parts);self}
    pub(super) fn with_economy_snapshots(mut self,snapshots:Arc<super::economy::DailyEconomies>)->Self {self.economy_snapshots=snapshots;self}
    /// The same history telling the stretch that began at `since`.
    pub(super) fn telling_since(mut self,since:Option<a2_base::SimTime>)->Self {self.since=since;self}
    /// Whether something the pack places on a floor is on one this history has reached.
    /// What belongs to no floor is everywhere.
    fn within(&self,floor:Option<&a2_content::FloorDef>)->bool {floor.zip(self.reached).is_none_or(|(floor,reached)|floor.number<=reached)}
    pub(super) fn reached_location(&self,id:LocationId)->bool {self.within(a2_analysis::floors::of_location(&self.saved.content,id))}
    pub(super) fn reached_monster(&self,id:MonsterId)->bool {self.within(self.saved.content.floors.iter().find(|floor|floor.monsters.contains(&id)))}
    pub(super) fn reached_boss(&self,id:BossId)->bool {self.saved.content.runtime.boss_order().contains(&id)&&self.reached_location(self.saved.content.bosses[id.index()].location)}

    /// The attribute that gives an entry its picture and has the page carry the image once.
    pub(super) fn icon_attr(&self,image:Option<u16>)->String {
        let Some(image)=image else {return String::new();};
        self.icons.borrow_mut().insert(image);
        self.data("icon",image)
    }
    /// The inline link for something, under its own name; its entry joins the library the
    /// first time it is mentioned.
    pub(super) fn mention(&self,target:impl Into<Ref>)->String {self.link(target.into(),None,None)}
    /// The link under the words a passage uses ("the hill wolf", "Ren", "strength"), which
    /// need not be the thing's own name. It opens the same entry as every other mention.
    /// An outing as a link among the words of a fact or a lede. Beside a told line it is a pill (`mention`).
    pub(super) fn mention_plain(&self,id:ExpeditionId)->String {self.link_as(Ref::Expedition(id),None,None,"",true)}
    pub(super) fn mention_as(&self,target:impl Into<Ref>,label:&str)->String {self.link(target.into(),Some(label),None)}
    /// The key of something a drawing's mark opens; its entry joins the library as a mention's does.
    pub(super) fn key(&self,target:Ref)->String {
        let (target,_)=self.presentation_target(target);
        let key=target.key();
        // A mark drawn for something this tab gives no sheet points at no entry.
        if !self.has_sheet(target) {return key;}
        if let Ref::Player(id)=target&&self.writing.get().is_none() {self.featured.borrow_mut()[id.index()]=true;}
        let mut library=self.library.borrow_mut();
        if library.known.insert(key.clone()) {library.queued.push_back(target);}
        key
    }
    fn presentation_target(&self,target:Ref)->(Ref,Option<String>) {
        let Ref::Gear(id)=target else {return (target,None)};
        if self.gear_sheets().contains(&id) {return (target,None)}
        let item=&self.saved.world.items[id.index()];
        (Ref::Kind(item.kind),Some(gear_name(self.saved,id)))
    }
    fn gear_sheets(&self)->&HashSet<ItemId> {
        self.gear_sheets.get_or_init(||{
            let notable:HashSet<_>=self.noted().items.iter().map(|story|story.item).collect();
            self.saved.world.items.iter().filter(|item|{
                let kind=&self.saved.content.items[item.kind.index()];
                notable.contains(&item.id)||item.plus>0||item.grade>0||item.durability!=kind.durability
            }).map(|item|item.id).collect()
        })
    }
    /// The facts of note this tab's stretch gives a sheet: those sold for the most col, then
    /// heard by the most people since the stretch began, then by key.
    pub(super) fn fact_budget(&self)->&Budget<a2_sim::state::FactKey> {
        self.fact_budget.get_or_init(||{
            let world=&self.saved.world;
            let mut ranked:Vec<_>=self.travels().iter().map(|travel|{
                let col:u64=a2_analysis::knowledge::sales_since(world,travel,self.since).map(|sale|u64::from(sale.3)).sum();
                let heard=travel.hearings.iter().filter(|hearing|self.since.is_none_or(|since|hearing.time>since)).count();
                (std::cmp::Reverse((col,heard)),travel.key)
            }).collect();
            ranked.sort();
            Budget::of(ranked.into_iter().map(|(_,key)|key).collect(),FACT_SHEETS)
        })
    }
    /// The kept fights of this tab's stretch that have a sheet: raids, boss battles, fatal and
    /// then hard battles, the largest company first within each, then by fight.
    pub(super) fn fight_budget(&self)->&Budget<FightId> {
        self.fight_budget.get_or_init(||{
            let in_stretch=|fight:&&FightRecord|self.since.is_none_or(|since|fight.time>since);
            // Every attempt on a boss has a sheet, so that a boss's sheet can link every battle fought against it.
            // The sheets the budget limits are the others, the biggest and gravest first.
            let mut ranked:Vec<_>=self.saved.world.fights.iter().filter(in_stretch).filter(|fight|fight.boss.is_none()).map(|fight|{
                let weight=match super::fight::label(self,fight) {"Raid battle"=>0,"Boss battle"=>1,"Fatal battle"=>2,_=>3};
                (weight,std::cmp::Reverse(fight.players.len()),fight.id)
            }).collect();
            ranked.sort();
            let mut budget=Budget::of(ranked.into_iter().map(|(_,_,id)|id).collect(),FIGHT_SHEETS);
            budget.granted.extend(self.saved.world.fights.iter().filter(in_stretch).filter(|fight|fight.boss.is_some()).map(|fight|fight.id));
            budget
        })
    }
    /// The bands of this tab's stretch that have a sheet: the largest, then the richest purse, then by band.
    pub(super) fn band_budget(&self)->&Budget<a2_base::ids::GroupId> {
        self.band_budget.get_or_init(||{
            let mut ranked:Vec<_>=self.scoped_bands(super::Scope {since:self.since,places:None}).into_iter().map(|group|(std::cmp::Reverse(group.members.len()),std::cmp::Reverse(group.purse),group.id)).collect();
            ranked.sort();
            Budget::of(ranked.into_iter().map(|(_,_,id)|id).collect(),BAND_SHEETS)
        })
    }
    /// The expeditions of this tab's stretch that have a sheet: raids, then the outings someone did not come back from, then those whose logs were kept, then the rest, the most fights first within each.
    pub(super) fn expedition_budget(&self)->&Budget<ExpeditionId> {
        self.expedition_budget.get_or_init(||{
            let mut ranked:Vec<_>=self.saved.world.expeditions.iter()
                .filter(|expedition|self.since.is_none_or(|since|expedition.started>since))
                .map(|expedition|(if expedition.raid().is_some() {0} else if !expedition.lost.is_empty() {1} else if expedition.detail.is_some()&&!expedition.open() {2} else {3},std::cmp::Reverse(expedition.tally.fights()),expedition.id)).collect();
            ranked.sort();
            Budget::of(ranked.into_iter().map(|(_,_,id)|id).collect(),EXPEDITION_SHEETS)
        })
    }
    /// Whether the tab gives this a sheet of its own. Everything not budgeted has one wherever it is mentioned.
    pub(super) fn has_sheet(&self,target:Ref)->bool {
        match target {
            Ref::Player(id)=>self.player_listed(id),
            Ref::Kind(id)=>self.world_item_kinds().contains(&id),
            Ref::Fact(key)=>self.fact_budget().granted.contains(&key),
            Ref::Fight(id)=>self.fight_budget().granted.contains(&id),
            Ref::Group(id)=>self.band_budget().granted.contains(&id),
            Ref::Expedition(id)=>self.expedition_budget().granted.contains(&id),
            // A tab stands at a moment of the run: someone who had not yet died then has no death sheet in it.
            Ref::Death(id)=>matches!(self.saved.world.players[id.index()].life,Life::Dead {..}),
            _=>true,
        }
    }
    fn world_item_kinds(&self)->&BTreeSet<ItemKindId> {
        self.item_kinds.get_or_init(||{
            let world=&self.saved.world;
            let mut kinds:BTreeSet<_>=world.players.iter().flat_map(|player|player.inventory.iter().filter_map(|(&kind,&quantity)|(quantity>0).then_some(kind))).collect();
            kinds.extend(world.lots.iter().map(|lot|lot.kind));
            for player in &world.players {
                kinds.extend(player.weapon.into_iter().map(|item|world.items[item.index()].kind));
                kinds.extend(a2_base::ArmorSlot::ALL.iter().filter_map(|&slot|player.armor.get(slot).map(|item|world.items[item.index()].kind)));
                kinds.extend(player.fighting.injuries.iter().filter_map(|injury|injury.prosthetic.map(|item|world.items[item.index()].kind)));
                for row in &player.whimsy.journal {
                    match row.first {
                        a2_sim::life::whimsy::First::Dish(kind)|a2_sim::life::whimsy::First::Fish(kind)|a2_sim::life::whimsy::First::Plant(kind)=>{kinds.insert(kind);},
                        _=>{},
                    }
                }
            }
            for fight in &world.fights {
                for reward in &fight.rewards {
                    kinds.extend(reward.loot.iter().map(|loot|match loot {
                        a2_sim::bridge::FightLoot::Stack {kind,..}=>*kind,
                        a2_sim::bridge::FightLoot::Unique {item}=>world.items[item.index()].kind,
                    }));
                }
            }
            for record in &world.work.records {
                match record.subject {
                    a2_sim::bridge::work::Subject::Recipe(recipe)=>if let a2_content::Made::Item(kind)=self.saved.content.recipes[recipe.index()].makes {kinds.insert(kind);},
                    a2_sim::bridge::work::Subject::Fish(kind)=>{kinds.insert(kind);},
                    a2_sim::bridge::work::Subject::Game(_)=>{},
                }
            }
            kinds
        })
    }
    /// Whether this tab gives a person a sheet and a row in its directory.
    pub(super) fn player_listed(&self,id:PlayerId)->bool {self.standings.players[id.index()].rank<=LISTED_PLAYERS}
    /// The kept fight a chronicle event belongs to, where the run kept one and the tab's budget gives it a sheet.
    pub(super) fn fight_of(&self,event:EventId)->Option<Ref> {
        self.battles.fights(&[event]).into_iter().map(|index|self.battles.targets[index]).find(|target|matches!(target,Ref::Fight(id) if self.fight_budget().granted.contains(id)))
    }
    /// `note` is said under the entry's own words in this one mention's tooltip.
    fn link(&self,target:Ref,label:Option<&str>,note:Option<&str>)->String {self.link_marked(target,label,note,"")}
    /// The same with attributes of this one mention's own on a term's link.
    fn link_marked(&self,target:Ref,label:Option<&str>,note:Option<&str>,mark:&str)->String {self.link_as(target,label,note,mark,false)}
    /// `plain` writes an outing as a link in the words of a fact or a lede and not as the pill it is offered as.
    fn link_as(&self,target:Ref,label:Option<&str>,note:Option<&str>,mark:&str,plain:bool)->String {
        let (target,own_label)=self.presentation_target(target);
        let label=label.or(own_label.as_deref());
        // A why that is not a sheet of its own is a line under its statement, not a link.
        if let Ref::Why(event)=target&&!self.why_has_sheet(event) {return String::new();}
        if !self.has_sheet(target) {
            // A fact with no sheet of its own still names the people and places it is about, as links.
            if let (Ref::Fact(key),None)=(target,label) {return self.fact_said(key);}
            // So does an outing with no sheet: its leader is a link, and a leader who has died is drawn as dead.
            if let (Ref::Expedition(id),None)=(target,label) {return self.expedition_label_linked(id);}
            return escape(&label.filter(|label|!label.is_empty()).map_or_else(||self.label(target),str::to_owned));
        }
        let key=self.key(target);
        // A shared sheet reads a player's current standing from the active tab, keeping
        // sheets with identical content reusable across tabs.
        if matches!(target,Ref::Player(_))&&self.shared&&self.writing.get().is_some_and(|writing|!matches!(writing,Ref::Directory(_))) {
            let label=label.map_or_else(||self.label(target),str::to_owned);
            return self.assets.render_inline("mention.html",&[("class","ref"),("key",&key),("kind","player"),("attrs",""),("label",&label)]);
        }
        if !self.link_metadata.borrow().contains_key(&key) {
            let metadata=self.link_metadata_of(target);
            self.link_metadata.borrow_mut().insert(key.clone(),metadata);
        }
        let metadata=self.link_metadata.borrow();let metadata=metadata.get(&key).expect("a mentioned reference has metadata");
        let label=label.unwrap_or(&metadata.label);
        if matches!(target,Ref::Term(_)) {
            // Reading notes and their valence belong to this mention, not the frozen term.
            let attrs=if mark.is_empty()&&note.is_none() {None} else {Some(format!("{}{mark}{}",metadata.attrs,note.map_or(String::new(),|note|self.data("note",note))))};
            return self.assets.render_inline("term-mention.html",&[("key",&key),("attrs",attrs.as_deref().unwrap_or(&metadata.attrs)),("label",label)]);
        }
        let class=if plain&&metadata.class=="chip outing" {"ref"} else {metadata.class};
        self.assets.render_inline("mention.html",&[("class",class),("key",&key),("kind",metadata.kind),("attrs",&metadata.attrs),("label",label)])
    }
    /// The person a link is to, where it is to one: their sheet, the story of their death, their record in a craft or
    /// the bands they have been of. Whatever the link says, they are named by the same mark.
    fn person_of(target:Ref)->Option<PlayerId> {
        match target {Ref::Player(id)|Ref::Death(id)|Ref::Craft(id,_)|Ref::Bands(id)|Ref::BandLines(id)=>Some(id),_=>None}
    }
    fn link_metadata_of(&self,target:Ref)->LinkMetadata {
        let (class,kind,attrs)=match target {
            Ref::Player(id)=>{
                let standing=self.standings.players[id.index()];
                // Standing follows the moment this history represents.
                ("ref","player",format!("{}{}",self.data("tier",standing.strength),rank_attrs(self.assets,standing.rank)))
            },
            Ref::Kind(_)|Ref::Graded(..)|Ref::Gear(_)|Ref::Lot(_)=>("ref","item",self.data("rarity",rarity_name(self.item_of(target).rarity))),
            Ref::Rare(_,rarity)=>("ref","record",self.data("rarity",rarity_name(rarity))),
            Ref::Directory(_)|Ref::Index(_)|Ref::Listing(_)|Ref::Group(_)|Ref::Location(_)|Ref::Boss(_)|Ref::Monster(_)|Ref::Company(_)|Ref::Household(_)|Ref::Fact(_)|Ref::Craft(..)|Ref::Bands(_)|Ref::BandRoll|Ref::BandLines(_)|Ref::Wonder(_)|Ref::BossMarches(_)=>("ref",entity_kind(target),String::new()),
            Ref::Raid(id)=>("ref",entity_kind(target),self.data("result",self.raid_result(id))),
            Ref::Fight(id)=>("chip","battle",self.data("result",super::fight::result_name(self.fight(id).result).1)),
            Ref::Why(_)=>("why","why"," aria-label=\"Why\"".to_owned()),
            Ref::Death(_)=>("ref","death",String::new()),
            Ref::Work(id)=>("chip work","work",format!("{}{}",self.data("field",self.work_field(id)),self.work_valence_attr(id))),
            Ref::Expedition(id)=>("chip outing","expedition",self.data("result",self.expedition_result(id))),
            Ref::Term(term)=>("","",format!("{}{}{}",self.standing_attr(term),self.status_attr(term),self.valence_attr(term))),
        };
        // A link to someone who has died says so by one mark, of whatever kind the link is, and nothing else says it.
        let gone=Self::person_of(target).filter(|who|!self.saved.world.players[who.index()].is_alive()).map_or_else(String::new,|_|self.data("gone","true"));
        LinkMetadata {class,kind,attrs:format!("{attrs}{gone}"),label:self.label(target)}
    }

    /// A status keeps its authored name as a presentation hook; its numeric key changes with pack order.
    fn status_attr(&self,term:Term)->String {
        match term {
            Term::Rule(Rule::Status(status))=>self.data("status",&self.saved.battle.statuses[status.index()].name),
            _=>String::new(),
        }
    }
    /// The attribute a trait is marked by wherever it is named or explained: whether it is
    /// to its holder's good or ill. The pack says which by the sign of the trait's weight;
    /// a way of life a nerve test left, which weighs nothing, is good when the test was
    /// held and ill when it broke. A temperament, and anything else that leans neither
    /// way, carries nothing, and so does every other term.
    pub(super) fn valence_attr(&self,term:Term)->String {
        let Term::Trait(kind)=term else {return String::new();};
        let content=&self.saved.content;
        let good=match content.traits[kind.index()].weight {
            weight if weight>0=>true,
            weight if weight<0=>false,
            _=>match content.nerve_entries.iter().find(|entry|entry.mark==kind) {Some(entry)=>entry.held,None=>return String::new()},
        };
        self.data("valence",if good {"good"} else {"bad"})
    }
    /// The attribute a technique is marked by wherever it is named or explained: where it
    /// stands among techniques. Nothing for any other term.
    pub(super) fn standing_attr(&self,term:Term)->String {
        match term {
            Term::Rule(Rule::Ability(ability))=>self.data("standing",self.saved.text.standing(&self.saved.battle,ability).name()),
            _=>String::new(),
        }
    }
    /// A rule-status mention carries its authored status name for styling; keep it on the
    /// one term template so calculation references can recover that same attribute.
    pub(super) fn reference_status_attr(&self,term:Term)->String {
        match term {
            Term::Rule(Rule::Status(status))=>self.data("reference-status",&self.saved.battle.statuses[status.index()].name),
            _=>String::new(),
        }
    }
    /// What something is called when a passage has no words of its own for it.
    pub(super) fn label(&self,target:Ref)->String {
        let saved=self.saved;
        match target {
            Ref::Directory(_)=>"Floor guide".into(),
            Ref::Index(part)|Ref::Listing(part)=>part.title().into(),
            Ref::Player(id)=>history::player_name(&saved.world,&saved.content,id).to_owned(),
            Ref::Location(id)=>proper_name(&saved.content.locations[id.index()].name),
            Ref::Boss(id)=>proper_name(&saved.content.bosses[id.index()].name),
            Ref::Monster(id)=>proper_name(&saved.content.monsters[id.index()].name),
            Ref::Kind(id)=>proper_name(&saved.content.items[id.index()].name),
            Ref::Graded(id,grade)=>format!("{} {}",proper_name(&saved.content.items[id.index()].name),scales::numeral(grade)),
            Ref::Gear(id)=>gear_name(saved,id),
            // A chip names what the fight was against, so that several of one kind are told apart.
            Ref::Fight(id)=>{
                let fight=self.fight(id);
                let foe=match fight.boss {Some(boss)=>self.label(Ref::Boss(boss)),None=>{let name=self.label(Ref::Monster(fight.monster));if fight.count>1 {format!("{name} ×{}",fight.count)} else {name}}};
                format!("{} · {foe} · {}",super::fight::label(self,fight),super::fight::result_name(fight.result).0)
            },
            Ref::Term(term)=>self.term_label(term),
            Ref::Work(id)=>self.work_label(id),
            Ref::Lot(id)=>self.lot_label(id),
            Ref::Group(id)=>self.group_name(id),
            Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)=>self.group_label(target),
            Ref::BossMarches(boss)=>format!("Every march against {}",self.label(Ref::Boss(boss))),
            Ref::Why(_)|Ref::Death(_)=>self.why_label(target),
            Ref::Fact(key)=>self.fact_name(key),
            Ref::Expedition(id)=>self.expedition_label(id),
            Ref::Craft(who,skill)=>self.craft_label(who,skill),
            Ref::Wonder(id)=>self.wonder_title(id),
            Ref::Bands(who)=>format!("{}: bands",self.label(Ref::Player(who))),
            Ref::BandRoll=>"Every band".into(),
            Ref::BandLines(who)=>format!("{}: their part in the bands",self.label(Ref::Player(who))),
            Ref::Rare(counted,rarity)=>format!("{}: {}",super::economy::counted_title(counted),rarity.name()),
        }
    }
    fn item_of(&self,target:Ref)->&'a a2_content::ItemKindDef {
        match target {
            Ref::Kind(id)|Ref::Graded(id,_)=>&self.saved.content.items[id.index()],
            Ref::Gear(id)=>&self.saved.content.items[self.saved.world.items[id.index()].kind.index()],
            Ref::Lot(id)=>&self.saved.content.items[self.saved.world.lots[id.index()].kind.index()],
            _=>unreachable!("only items have a kind of item"),
        }
    }
    /// Something under its own name, as prose.
    pub(super) fn the(&self,target:impl Into<Ref>)->Prose {let target=target.into();Prose::default().name(target,self.label(target))}
    /// Explanation text as markup: its mentions are links, and so is any other word in it that
    /// names a status, wound, technique, weapon family, gauge or stat, so a passage that says
    /// "staggered" in its own words still lets the reader ask what that is.
    pub(super) fn prose(&self,prose:&Prose)->String {
        let mut out=String::new();let mut at=0;
        for (range,target) in &prose.marks {
            out.push_str(&self.naming(&prose.text[at..range.start]));
            out.push_str(&self.mention_as(*target,&prose.text[range.clone()]));
            at=range.end;
        }
        out.push_str(&self.naming(&prose.text[at..]));out
    }
    /// Prose that knows which of its words name entities: those words are links, and the
    /// rest is escaped text.
    /// A template of the telling pack with each `{token}` replaced by plain text, for a label.
    /// How notable every event of this history is, reckoned once.
    pub(super) fn notability(&self)->&a2_analysis::notability::Reckoning {self.notable.get_or_init(||Arc::new(a2_analysis::notability::Reckoning::new(&self.saved.world,&self.saved.content)))}
    pub(super) fn say_plain(&self,name:&str,values:&[(&str,String)])->String {
        super::told::fill(self.saved.world.telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text.clone(),values)
    }
    /// A counting template as plain text: its `many` wording unless the count is one, and `{count}` the figure with its digits grouped.
    pub(super) fn say_counted(&self,name:&str,count:impl TryInto<u64,Error:std::fmt::Debug>,values:&[(&str,String)])->String {
        super::told::say_counted(&self.saved.world.telling,name,count.try_into().expect("a count is not negative"),values)
    }
    /// The same with values that are already markup: the template's own words are escaped.
    pub(super) fn say_html(&self,name:&str,values:&[(&str,String)])->String {
        let text=&self.saved.world.telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text;
        say_words(name,text,values)
    }
    pub(super) fn told(&self,text:&str,mentions:&[Mentioned])->String {
        let mut out=String::new();let mut at=0;
        for mention in mentions {
            out.push_str(&escape(&group_figures(&text[at..mention.range.start])));
            out.push_str(&self.mention_as(Ref::from(mention.entity),&text[mention.range.clone()]));
            at=mention.range.end;
        }
        out.push_str(&escape(&group_figures(&text[at..])));out
    }
    /// Chips for the recorded fights behind some evidence. `shown` lets a
    /// caller list each fight once across several passages.
    #[cfg(test)]
    pub(super) fn fights(&self,evidence:&[EventId],shown:&mut BTreeSet<usize>)->String {self.fights_except(evidence,shown,|_|false)}
    /// The same, leaving out the fights `skip` says another chip already stands for; those are not counted as shown.
    pub(super) fn fights_except(&self,evidence:&[EventId],shown:&mut BTreeSet<usize>,skip:impl Fn(FightId)->bool)->String {
        // A kept fight this tab gives no sheet has nothing to open, so it is not offered.
        let chips=self.battles.fights(evidence).into_iter()
            .filter(|index|!matches!(self.battles.targets[*index],Ref::Fight(id) if skip(id)))
            .filter(|index|shown.insert(*index))
            .filter(|index|matches!(self.battles.targets[*index],Ref::Fight(id) if self.fight_budget().granted.contains(&id)))
            .map(|index|self.mention(self.battles.targets[index])).collect::<Vec<_>>();
        if chips.is_empty() {String::new()} else {self.fight_chips(chips.join(" "))}
    }
    /// Every entry reachable from what was mentioned so far, by key. Writing an entry
    /// mentions what its sheet links to, so the queue runs until nothing new is named.
    /// A term of the rules whose explanation belongs under another sheet is stored as its
    /// tooltip and the key of that sheet, and its explanation ends the sheet it belongs under.
    pub(super) fn entries(&self)->BTreeMap<String,Template> {
        loop {
            let next=self.library.borrow_mut().queued.pop_front();
            let Some(target)=next else {break;};
            self.writing.set(Some(target));
            let mut entry=self.entry(target);let key=target.key();
            // What the page's policy leaves of a sheet is what it is.
            entry.body=super::cards::apply(&entry.body,&super::cards::Policy {subject:Some(&key),chips:super::cards::ChipReach::Sheet});
            let mut folded=None;
            // A sheet that is only its lede, under a tooltip that would be that same lede, is no sheet: the tooltip
            // says it, and a click on a mention pins the tooltip.
            if let Some(lede)=only_a_lede(&entry.body).filter(|_|!matches!(target,Ref::Index(_)|Ref::Listing(_))).map(|lede|super::prose::plain(lede).trim().to_owned()).filter(|lede|entry.tip.is_empty()||*lede==entry.tip.trim()) {
                entry.tip=lede;
                entry.body=String::new();
                entry.attrs.push_str(&self.data("only","tip"));
            } else if let Some(parent)=self.fold_parent_of(target) {
                // The tooltip is the term's opening line; the rest of its sheet goes where the term belongs. The sheet it is folded
                // into shows the opening line beside the term, so it is not said twice, except where it links.
                let lede_said=first_lede(&entry.body).map(str::to_owned);
                let rest=if entry.tip.is_empty() {first_lede(&entry.body).map(|lede|{
                    entry.tip=super::prose::plain(lede).trim().to_owned();
                    if lede.contains(" data-term=")||lede.contains(" data-ref=") {entry.body.clone()} else {entry.body.split_once("</p>").map_or("",|(_,rest)|rest).to_owned()}
                })} else {None};
                // A glossary says each of its terms in a line on its first screen, from the term and its opening line.
                let row=match (target,parent) {
                    (Ref::Term(term),Ref::Index(_)|Ref::Listing(_))=>{
                        let (note,figures)=self.glossary_row(term,&entry.tip,lede_said.as_deref());
                        Some(super::folds::GlossaryRow {term,note,figures})
                    },
                    _=>None,
                };
                // Where the parent draws it, only its tooltip and the sheet it opens are kept.
                let fold=(!Self::drawn_in(target,parent)).then(||super::folds::Fold {key:key.clone(),title:entry.title.clone(),eyebrow:entry.eyebrow.clone(),body:rest.unwrap_or_else(||entry.body.clone()),tip:entry.tip.clone(),row});
                folded=Some((parent,fold));
                entry.body=String::new();
                // It opens as the sheet it is kept in, whose size that is.
                entry.attrs=entry.attrs.replace(&self.data("size","narrow"),"");
                entry.attrs.push_str(&self.data("parent",parent.key()));
            }
            // A title that names a person (their death, their record, their bands) says whose, so that the page can link
            // the name in it and mark it as it marks theirs everywhere.
            if let Some(who)=Self::person_of(target).filter(|_|!matches!(target,Ref::Player(_))).filter(|who|self.has_sheet(Ref::Player(*who))) {
                entry.attrs.push_str(&self.data("title-of",self.key(Ref::Player(who))));
            }
            let head=self.assets.render_inline("entry-head.html",&[("key",&key),("eyebrow",&entry.eyebrow),("title",&entry.title),("kind",entry.kind),("tip",&entry.tip),("attrs",&entry.attrs)]);
            let body=entry.body;
            let mut library=self.library.borrow_mut();
            if let Some((parent,fold))=folded {
                let parent_key=parent.key();
                // The sheet it is folded into is written too.
                if library.known.insert(parent_key.clone()) {library.queued.push_back(parent);}
                // The whole of a long part of the glossary is opened from the part's own sheet, which is its first screen.
                if let Ref::Listing(part)=parent&&library.known.insert(Ref::Index(part).key()) {library.queued.push_back(Ref::Index(part));}
                if let Some(fold)=fold {library.folds.entry(parent_key).or_insert_with(||(parent,Vec::new())).1.push(fold);}
            }
            library.sheets.insert(key,Template {head,body});
        }
        self.writing.set(None);
        // The sections write mentions, which may join the library: it is not held while they are written.
        let (mut sheets,folds)={
            let library=self.library.borrow();
            (library.sheets.clone(),library.folds.iter().map(|(key,(parent,folds))|(key.clone(),*parent,folds.clone())).collect::<Vec<_>>())
        };
        for (parent_key,parent,folds) in folds {
            let section=self.folded_section(parent,folds.clone());
            let sheet=sheets.get_mut(&parent_key).expect("a sheet that terms are folded into is written");
            sheet.body.push_str(&section);
            // A sheet with terms folded into it is a sheet, whatever else it says.
            sheet.head=sheet.head.replace(" data-only=\"tip\"","");
            // A long part's own sheet is the first screen of what is folded under it.
            if let Ref::Listing(part)=parent {
                let first=self.glossary_overview(part,folds);
                sheets.get_mut(&Ref::Index(part).key()).expect("the first screen of a long part is written").body.push_str(&first);
            }
        }
        sheets
    }
    /// The entries as the inert templates of a page with this one history in it.
    #[cfg(test)]
    pub(super) fn library(&self)->String {as_templates(&self.entries().values().map(|template|template.html(self.assets,None)).collect::<String>())}

    fn entry(&self,target:Ref)->Entry {
        let saved=self.saved;
        match target {
            Ref::Directory(directory)=>self.directory_entry(directory),
            Ref::Index(part)=>self.index_entry(part),
            Ref::Listing(part)=>self.listing_entry(part),
            Ref::Player(id)=>self.player_sheet(id),
            Ref::Location(id)=>self.place_sheet(id),
            Ref::Boss(id)=>self.boss_sheet(id),
            Ref::Monster(id)=>self.monster_sheet(id),
            Ref::Kind(id)=>self.item_sheet(id,None,None),
            Ref::Graded(id,grade)=>self.item_sheet(id,None,Some(grade)),
            Ref::Gear(id)=>{let instance=&saved.world.items[id.index()];self.item_sheet(instance.kind,Some(id),None)},
            Ref::Fight(id)=>self.fight_sheet(self.fight(id)),
            Ref::Term(term)=>self.term_entry(term),
            Ref::Work(id)=>self.work_sheet(id),
            Ref::Lot(id)=>self.lot_sheet(id),
            Ref::Group(id)=>self.band_sheet(id),
            Ref::Company(id)=>self.company_sheet(id),
            Ref::Household(id)=>self.household_sheet(id),
            Ref::Raid(id)=>self.raid_sheet(id),
            Ref::BossMarches(id)=>self.boss_marches_sheet(id),
            Ref::Why(id)=>self.why_sheet(id),
            Ref::Death(id)=>self.death_sheet(id),
            Ref::Fact(key)=>self.fact_sheet(key),
            Ref::Expedition(id)=>self.expedition_sheet(id),
            Ref::Craft(who,skill)=>self.craft_sheet(who,skill),
            Ref::Wonder(id)=>self.wonder_sheet(id),
            Ref::Bands(who)=>self.bands_sheet(who),
            Ref::BandRoll=>self.band_roll(),
            Ref::BandLines(who)=>self.band_lines_sheet(who),
            Ref::Rare(counted,rarity)=>self.rare_sheet(counted,rarity),
        }
    }

    fn directory_entry(&self,directory:Directory)->Entry {
        let body=match directory {Directory::Floor=>self.floor_guide(),Directory::Complete=>self.complete_directory()};
        Entry {kind:"directory",eyebrow:"World guide".into(),title:"Floor guide".into(),tip:String::new(),body,attrs:self.data("size","sheet")}
    }

    /// The bosses the tab has reached with where each stands and how it ended: "Floor 1", "Floor 2 field boss", and "fell day 18" or
    /// "standing". The note leaves the floor to the caller to say as it likes.
    fn boss_rows(&self)->Vec<(String,Option<u8>,bool,String)> {
        let content=&self.saved.content;
        content.bosses.iter().filter(|boss|self.reached_boss(boss.id)).map(|boss|{
            let status=self.saved.world.bosses[boss.id.index()].fallen.map_or_else(||"standing".to_owned(),|(time,_)|self.say_plain("sheet-row-fell-day",&[("{day}",(time.day()).to_string())]));
            (self.mention(Ref::Boss(boss.id)),super::floors::of_location(content,boss.location).map(|floor|floor.number),boss.field,status)
        }).collect()
    }

    /// The people the tab lists, in the order of its standings.
    fn listed_players(&self)->Vec<PlayerId> {
        self.standings.order.iter().take(LISTED_PLAYERS).copied().collect()
    }

    /// What the tab reached by creature and by place, each grouped under the floor it belongs to: the floors in order, then whatever
    /// belongs to none.
    fn directory_floors<T>(&self,mut group:Vec<(Option<u8>,T)>)->Vec<(Option<u8>,Vec<T>)> {
        group.sort_by_key(|(floor,_)|floor.map_or(u16::MAX,u16::from));
        let mut floors:Vec<(Option<u8>,Vec<T>)>=Vec::new();
        for (floor,item) in group {
            match floors.last_mut().filter(|(last,_)|*last==floor) {Some((_,held))=>held.push(item),None=>floors.push((floor,vec![item]))}
        }
        floors
    }

    /// The tab's creatures and places by floor, each as a mention and, for a creature, its level.
    fn bestiary_by_floor(&self)->Vec<(Option<u8>,Vec<(String,String)>)> {
        let content=&self.saved.content;
        self.directory_floors(content.monsters.iter().filter(|monster|self.reached_monster(monster.id)).map(|monster|{
            (content.floors.iter().find(|floor|floor.monsters.contains(&monster.id)).map(|floor|floor.number),(self.mention(Ref::Monster(monster.id)),format!("Level {}",monster.level)))
        }).collect())
    }
    fn places_by_floor(&self,visited:Option<bool>)->Vec<(Option<u8>,Vec<String>)> {
        let content=&self.saved.content;
        self.directory_floors(content.locations.iter().filter(|place|self.reached_location(place.id)&&visited.is_none_or(|visited|visited!=self.unvisited(place.id))).map(|place|{
            (super::floors::of_location(content,place.id).map(|floor|floor.number),self.mention(Ref::Location(place.id)))
        }).collect())
    }

    /// The first screen of the guide: the bosses, then the people, the creatures and the places each cut to the few that open it,
    /// every one ending in the link that opens the rest.
    fn floor_guide(&self)->String {
        // How many of each column's names the first screen gives.
        const PEOPLE:usize=10;const CREATURES:usize=12;const PLACES:usize=10;const RANKINGS:usize=5;
        let everyone=self.key(Ref::Directory(Directory::Complete));
        let floor_said=|floor:Option<u8>,other:&str|floor.map_or_else(||other.to_owned(),|floor|format!("Floor {floor}"));
        let bosses:Vec<Value>=self.boss_rows().into_iter().map(|(name,floor,field,status)|{
            let place=match (floor,field) {(Some(floor),true)=>format!("Floor {floor} field boss"),(Some(floor),false)=>format!("Floor {floor}"),(None,_)=>"Field boss".to_owned()};
            context! {name=>html(name),note=>format!("{place} · {status}")}
        }).collect();
        let listed=self.listed_players();
        let rankings:Vec<String>=self.fields().iter().map(|field|field.title.clone()).collect();
        let people:Vec<Value>=listed.iter().take(PEOPLE).map(|id|{
            let standing=self.standings.players[id.index()];
            if standing.rank<=FEATURED_DIRECTORY {self.featured.borrow_mut()[id.index()]=true;}
            context! {rank=>standing.rank,name=>html(self.mention(Ref::Player(*id))),figure=>format!("{} XP",super::grouped(standing.xp))}
        }).collect();
        // A column's rows under the floor each belongs to, from the first, until it has as many as the screen holds.
        let cut=|floors:Vec<(Option<u8>,Vec<Value>)>,room:usize,other:&str|{
            let (mut rows,mut left)=(Vec::new(),room);
            for (floor,held) in floors {
                if left==0 {break;}
                rows.push(context! {floor=>floor_said(floor,other)});
                for row in held.into_iter().take(left) {rows.push(row);left-=1;}
            }
            rows
        };
        let creatures=self.bestiary_by_floor();
        let creature_count:usize=creatures.iter().map(|(_,held)|held.len()).sum();
        let creature_rows=cut(creatures.into_iter().map(|(floor,held)|(floor,held.into_iter().map(|(name,level)|context! {name=>html(name),figure=>level}).collect())).collect(),CREATURES,"Other creatures");
        let places=self.places_by_floor(None);
        let place_count:usize=places.iter().map(|(_,held)|held.len()).sum();
        let place_rows=cut(places.into_iter().map(|(floor,held)|(floor,held.into_iter().map(|name|context! {name=>html(name),figure=>""}).collect())).collect(),PLACES,"Other places");
        self.assets.render("floor-guide.html",context! {
            bosses,everyone,
            people=>people,people_count=>listed.len(),people_more=>listed.len().saturating_sub(PEOPLE),
            rankings_more=>rankings.len().saturating_sub(RANKINGS),rankings=>rankings.into_iter().take(RANKINGS).collect::<Vec<_>>(),
            creatures=>creature_rows,creature_count,creature_more=>creature_count.saturating_sub(CREATURES),
            places=>place_rows,place_count,place_more=>place_count.saturating_sub(PLACES),
        })
    }

    /// Everyone and everything the tab has reached: the bosses, the first ten people by experience and the rest by level, the
    /// places by floor and the creatures by level. Names are set as running lines, a mention each, for there are hundreds.
    fn complete_directory(&self)->String {
        const TOP:usize=10;
        let listed=self.listed_players();
        let world=&self.saved.world;
        let rows:Vec<Value>=listed.iter().take(TOP).map(|id|{
            let standing=self.standings.players[id.index()];
            if standing.rank<=FEATURED_DIRECTORY {self.featured.borrow_mut()[id.index()]=true;}
            context! {rank=>standing.rank,name=>html(self.mention(Ref::Player(*id))),xp=>format!("{} XP",super::grouped(standing.xp)),level=>world.players[id.index()].body.level}
        }).collect();
        // The rest, by level from the highest, in the order of the standings within each.
        let mut by_level:BTreeMap<std::cmp::Reverse<u32>,Vec<String>>=BTreeMap::new();
        for id in listed.iter().skip(TOP) {
            if self.standings.players[id.index()].rank<=FEATURED_DIRECTORY {self.featured.borrow_mut()[id.index()]=true;}
            by_level.entry(std::cmp::Reverse(u32::from(world.players[id.index()].body.level))).or_default().push(self.mention(Ref::Player(*id)));
        }
        let levels:Vec<Value>=by_level.into_iter().map(|(std::cmp::Reverse(level),people)|context! {level,count=>people.len(),people=>people.into_iter().map(html).collect::<Vec<_>>()}).collect();
        let rankings:Vec<String>=self.fields().iter().map(|field|field.title.to_lowercase()).collect();
        let also=match rankings.len() {
            0|1=>String::new(),
            count=>{
                let shown:Vec<&str>=rankings.iter().take(3).map(String::as_str).collect();
                let more=count-shown.len();
                if more==0 {format!(" · also ranked by {}",shown.join(", "))} else {format!(" · also ranked by {} and {more} more works",shown.join(", "))}
            }
        };
        let floor_said=|floor:Option<u8>|floor.map_or_else(||"Other places".to_owned(),|floor|format!("Floor {floor}"));
        let places:Vec<Value>=self.places_by_floor(Some(true)).into_iter().map(|(floor,names)|context! {floor=>floor_said(floor),count=>names.len(),names=>names.into_iter().map(html).collect::<Vec<_>>()}).collect();
        let unvisited=self.unvisited_places().len();
        let mut creatures:BTreeMap<u16,Vec<String>>=BTreeMap::new();
        for monster in self.saved.content.monsters.iter().filter(|monster|self.reached_monster(monster.id)) {
            creatures.entry(monster.level).or_default().push(self.mention(Ref::Monster(monster.id)));
        }
        let creature_count:usize=creatures.values().map(Vec::len).sum();
        let creatures:Vec<Value>=creatures.into_iter().map(|(level,names)|context! {level,count=>names.len(),names=>names.into_iter().map(html).collect::<Vec<_>>()}).collect();
        let bosses:Vec<Value>=self.boss_rows().into_iter().map(|(name,floor,field,status)|{
            let place=match (floor,field) {(Some(floor),true)=>format!("floor {floor} · field boss"),(Some(floor),false)=>format!("floor {floor} · floor boss"),(None,_)=>"field boss".to_owned()};
            context! {name=>html(name),place,status}
        }).collect();
        self.assets.render("directory-all.html",context! {
            bosses,rows,levels,people_said=>format!("{}, by experience earned{also}",listed.len()),
            places,unvisited=>(unvisited>0).then(||context! {said=>format!("and {} more that no one has been to",super::grouped(u64::try_from(unvisited).expect("a count fits"))),key=>self.key(Ref::Index(IndexPart::Places))}),
            creatures,creature_count,
        })
    }

    /// The creatures that can be met at a place, in the order its encounter table lists them.
    fn creatures_at(&self,place:&a2_content::LocationDef)->Vec<MonsterId> {
        let mut found=Vec::new();
        if let Some(table)=place.encounter_table {
            for group in &self.saved.content.encounter_tables[table.index()].groups {if !found.contains(&group.monster) {found.push(group.monster);}}
        }
        found
    }
    /// A boss: where it waits, what each stretch of the fight brings, who came for it and what beating it wins.
    fn boss_sheet(&self,id:BossId)->Entry {
        use super::skeleton::Row;
        let saved=self.saved;let boss=&saved.content.bosses[id.index()];
        let mirrored=saved.world.links.bosses.get(id.index()).copied().flatten().and_then(|index|saved.battle.bridge.as_ref()?.bosses.get(usize::from(index)));
        let fallen=saved.world.bosses[id.index()].fallen;
        // What it holds, when it fell and by whose blow: the one claim of the sheet.
        let place=self.mention(Ref::Location(boss.location));
        let opens=saved.content.labyrinths.iter().flat_map(|labyrinth|&labyrinth.levels).find(|level|level.barred_by==Some(id)).filter(|_|boss.field);
        let floor=saved.content.floors.iter().find(|floor|floor.boss==Some(id)).filter(|_|!boss.field);
        let lede=match fallen {
            Some((at,by))=>{
                let outcome=match (opens,floor) {
                    (Some(level),_)=>format!("; its fall on day {} opened {}",at.day(),self.mention(Ref::Location(level.location))),
                    (None,Some(_))=>format!("; its fall on day {} cleared the floor",at.day()),
                    (None,None)=>format!("; it fell on day {}",at.day()),
                };
                format!("Holds {place}{outcome}. {} <span class=\"accent\">struck the last blow</span>.",self.mention(Ref::Player(by)))
            },
            None=>{
                let outcome=match (opens,floor) {
                    (Some(level),_)=>format!(", and felling it opens {}",self.mention(Ref::Location(level.location))),
                    (None,Some(_))=>", and felling it clears the floor".to_owned(),
                    (None,None)=>String::new(),
                };
                format!("Holds {place}; it still stands{outcome}.")
            },
        };
        let lede=match mirrored {Some(mirrored)=>format!("{lede}{}",self.rules_link(Rule::Species(mirrored.species),"How it fights, by the rules of the fight")),None=>lede};
        let mut sheet=Skeleton::new(lede).highlight("Advised power",super::grouped(u64::from(boss.recommended_power)));
        if let Some(mirrored)=mirrored {
            let engage=self.pack().bodies[self.pack().species[mirrored.species.index()].body.index()].engage;
            sheet=sheet.highlight("Engages",format!("{engage} at once"));
        }
        // Once it has fallen the prize is a piece someone holds, and its link says whose it now is.
        let prize=fallen.and_then(|_|saved.world.items.iter().find(|piece|piece.kind==boss.reward)).map_or(Ref::Kind(boss.reward),|piece|Ref::Gear(piece.id));
        sheet=sheet.highlight("Guarded by",self.mention(Ref::Monster(boss.sentinel))).highlight("Last blow wins",self.mention(prize));
        // The forms of the fight as one gauge: each as wide as the share of its strength it lasts, with what it brings.
        let phases:Vec<Value>=boss.phases.iter().enumerate().map(|(index,phase)| {
            let start=if index==0 {1000} else {i64::from(phase.below_hp.get())};
            let end=boss.phases.get(index+1).map_or(0,|next|i64::from(next.below_hp.get()));
            let label=self.term_label(Term::Pattern(phase.pattern));
            let label=label.strip_prefix("the ").unwrap_or(&label).to_lowercase();
            let said=super::works::capital(&label);
            let reinforcements=mirrored.and_then(|mirrored|mirrored.phases.get(index)).filter(|fought|!fought.reinforcements.is_empty()).map(|fought| {
                let arrivals=fought.reinforcements.iter().map(|reinforcement| {
                    let species=self.mention(Ref::Term(Term::Rule(Rule::Species(reinforcement.species))));
                    if reinforcement.per_raiders==0 {format!("{species} ×{}",reinforcement.count)} else {format!("{species} ×{} for every {} raiders",reinforcement.count,reinforcement.per_raiders)}
                }).collect::<Vec<_>>().join(", ");
                self.say_html("sheet-row-of-its-guards",&[("{reinforcements}",arrivals)])
            });
            let said=match reinforcements {Some(reinforcements)=>format!("{}{reinforcements}",escape(&said)),None=>escape(&said)};
            let status=mirrored.and_then(|mirrored|mirrored.phases.get(index)).and_then(|fought|fought.status).map(|status| {
                // A form of the fight is named for what it makes of the boss ("lord wary"): the boss's own word is left off.
                let name=self.label(Ref::Term(Term::Rule(Rule::Status(status))));
                let own=boss.name.split_whitespace().last().unwrap_or_default().to_lowercase();
                let short=name.to_lowercase().strip_prefix(&format!("{own} ")).map(str::to_owned).filter(|_|!own.is_empty()).unwrap_or(name);
                self.mention_as(Rule::Status(status),&short)
            });
            // The first form lasts from the start, which the gauge itself says; the later ones name where they begin.
            let at=if index==0 {String::new()} else {format!("below {}",scales::percent(i64::from(phase.below_hp.get())))};
            let fill=match (index,start) {(0,_)=>"hp-high",(_,start) if start>=400=>"hp-mid",_=>"hp-low"};
            context! {at,said=>html(match status {Some(status)=>format!("{said}; {status}"),None=>said}),width=>start-end,fill}
        }).collect();
        sheet=sheet.section("phases","",None,self.assets.render("blocks.html",context! {blocks=>vec![context! {is=>"phases",phases}]}));
        // Everyone who came for it, on the days of the run.
        let marches=self.boss_marches(id);
        sheet=sheet.section("came","Who came for it",None,marches.html);
        // After the fall: where whoever struck it ended up, who mourned them, and where its prize lies.
        if let Some((_,by)) = fallen {
            let mut after:Vec<Row>=Vec::new();
            let mut fell_at=None;
            if let Life::Dead {at,..}=saved.world.players[by.index()].life {
                fell_at=a2_analysis::why::death_story(&saved.world,&saved.content,&self.decisions,by).map(|story|story.place);
                let clock=format!("{:02}:{:02}",at.minute_of_day()/60,at.minute_of_day()%60);
                let said=match fell_at {
                    Some(place)=>format!("{} died in {} at {clock}",self.mention(Ref::Player(by)),self.mention(Ref::Location(place))),
                    None=>format!("{} died at {clock}",self.mention(Ref::Player(by))),
                };
                let mourned=self.run().cards.get(&by).and_then(|card|card.mourned.as_deref()).map(|line|super::rich(self,line)).unwrap_or_default();
                after.push(Row::Plain {name:said,detail:String::new(),value:if mourned.is_empty() {String::new()} else {format!("<span class=\"detail\">{mourned}</span>")}});
            }
            // Its prize, where it lies still.
            if let Some(piece)=saved.world.items.iter().find(|piece|piece.kind==boss.reward) {
                let prize=self.mention(Ref::Gear(piece.id));
                match piece.owner {
                    a2_sim::state::ItemOwner::Location(place)=>{
                        let there=if fell_at==Some(place) {", with nobody to carry it out"} else {""};
                        after.push(Self::named_row(format!("The {prize} lies at {} still{there}",self.mention(Ref::Location(place))),String::new()));
                    },
                    // The lanes of the marches and the fact of the prize already say whose it is now, so it is not said again.
                    a2_sim::state::ItemOwner::Player(holder)=>if !marches.lanes {after.push(Self::named_row(format!("The {prize} is {}'s now",self.mention(Ref::Player(holder))),String::new()));},
                    a2_sim::state::ItemOwner::Destroyed=>after.push(Self::named_row(format!("The {prize} was lost"),String::new())),
                    _=>{},
                }
            }
            sheet=sheet.section("after","After the fall",None,self.listed(after,|_|String::new()));
        }
        let body=sheet.html(self.assets);
        // Field bosses open a labyrinth route; only the floor's completion boss clears it.
        let eyebrow=if boss.field {self.say_plain("sheet-eyebrow-boss-field",&[])} else {match a2_analysis::floors::of_boss(&saved.content,id) {Some(floor) if saved.content.floors.len()>1=>self.say_plain("sheet-eyebrow-boss-numbered",&[("{number}",floor.number.to_string())]),_=>self.say_plain("sheet-eyebrow-boss-floor",&[])}};
        Entry {kind:"boss",eyebrow,title:self.label(Ref::Boss(id)),tip:self.say_counted("sheet-boss-tip",boss.phases.len(),&[("{power}",super::grouped(u64::from(boss.recommended_power)))]),body,attrs:String::new()}
    }
    /// A kind of creature: what it is, where it is met, what it may leave behind and who fell to it. How it
    /// fights is the rules' own sheet, one link away.
    fn monster_sheet(&self,id:MonsterId)->Entry {
        use super::skeleton::Row;
        let saved=self.saved;let monster=&saved.content.monsters[id.index()];
        let haunt_ids:Vec<LocationId>=saved.content.locations.iter().filter(|place|self.reached_location(place.id)&&self.creatures_at(place).contains(&id)).map(|place|place.id).collect();
        let guarded:Vec<BossId>=saved.content.bosses.iter().filter(|boss|self.reached_boss(boss.id)&&boss.sentinel==id).map(|boss|boss.id).collect();
        let lore=saved.codex.creature(id);
        let col=if monster.col_min==monster.col_max {super::grouped(u64::from(monster.col_max))} else {format!("{}–{}",super::grouped(u64::from(monster.col_min)),super::grouped(u64::from(monster.col_max)))};
        // What the sheet's own lists name is not said again in its lede.
        let mut named:Vec<String>=haunt_ids.iter().map(|place|self.label(Ref::Location(*place))).collect();
        named.extend(monster.drops.iter().map(|drop|self.label(Ref::Kind(drop.item))));
        let lede=lore.map_or_else(||escape(&self.say_plain("sheet-monster-lede",&[("{level}",monster.level.to_string())])),|lore|escape(&Self::lede_of(&lore.says,&named)));
        let species=saved.world.links.monsters.get(id.index()).copied().flatten();
        let lede=match species {Some(species)=>format!("{lede}{}",self.rules_link(Rule::Species(species),"How it fights, by the rules of the fight")),None=>lede};
        let mut sheet=Skeleton::new(lede).highlight("Level",format!("<span class=\"accent\">{}</span>",monster.level)).highlight("Col",format!("<span class=\"money\">{col}</span>"));
        if let Some(lore)=lore {
            use a2_content::codex::Eaten;
            let eats:Vec<String>=lore.eats.iter().map(|eaten|match *eaten {
                Eaten::Creature(prey)=>self.mention(Ref::Monster(prey)),
                Eaten::Item(item)=>self.mention(Ref::Kind(item)),
                Eaten::Fodder(at)=>escape(&saved.codex.lore.fodder[usize::from(at)].name.to_lowercase()),
            }).collect();
            if !eats.is_empty() {sheet=sheet.highlight("Eats",eats.join(", "));} else if lore.eats_nothing {sheet=sheet.highlight("Eats","nothing");}
        }
        // Where it lives: each place, with the sign it leaves where there is one place to put it beside.
        let sign=lore.and_then(|lore|lore.sign.as_deref());
        let mut lives:Vec<Row>=haunt_ids.iter().map(|place|Self::named_row(self.mention(Ref::Location(*place)),match (sign,haunt_ids.len()) {(Some(sign),1)=>Self::muted(sign),_=>String::new()})).collect();
        if let (Some(sign),true)=(sign,haunt_ids.len()>1) {lives.push(Self::named_row(format!("<span class=\"detail\">{}</span>",escape(sign)),String::new()));}
        lives.extend(guarded.iter().map(|boss|Self::named_row(format!("Guards {}",self.mention(Ref::Boss(*boss))),String::new())));
        sheet=sheet.section("where","Where it lives",None,self.listed(lives,|left|format!("and {left} more")));
        // What it may leave behind, most likely first.
        let mut drops:Vec<&a2_content::DropDef>=monster.drops.iter().collect();
        drops.sort_by_key(|drop|(std::cmp::Reverse(drop.chance.get()),drop.item));
        let leaves:Vec<Row>=drops.into_iter().map(|drop|Self::named_row(self.mention(Ref::Kind(drop.item)),format!("{}{}",if drop.quantity>1 {format!("×{} · ",drop.quantity)} else {String::new()},scales::percent(i64::from(drop.chance.get()))))).collect();
        sheet=sheet.section("drops","What it leaves",None,self.listed(leaves,|left|format!("and {left} more")));
        // Who fell to it, and where.
        let mut fell:Vec<(a2_base::SimTime,PlayerId,LocationId)>=Vec::new();
        for (place,figures) in self.place_figures().iter().enumerate() {
            for (player,at,_) in &figures.fell {
                if self.death_cause_of(*player)==Some(a2_analysis::why::DeathCause::Monster(id)) {
                    fell.push((*at,*player,LocationId(u16::try_from(place).expect("a place fits"))));
                }
            }
        }
        fell.sort();
        let places:BTreeSet<LocationId>=fell.iter().map(|(_,_,place)|*place).collect();
        // How the fights that killed went, where most of them were alike: those who fell were alone against so many.
        let mut shapes:BTreeMap<(usize,u16),usize>=BTreeMap::new();
        for (_,player,_) in &fell {
            let story=a2_analysis::why::death_story(&saved.world,&saved.content,&self.decisions,*player);
            if let Some(record)=story.and_then(|story|story.fight).and_then(|fight|saved.world.fights.iter().find(|record|record.id==fight)) {
                *shapes.entry((record.players.len(),record.count)).or_default()+=1;
            }
        }
        let usual=shapes.iter().max_by_key(|(shape,seen)|(**seen,std::cmp::Reverse(**shape))).filter(|(_,seen)|**seen*2>=fell.len());
        let how=match usual {
            Some(((people,count),seen)) if *count>1 => {
                let odds=if *people==1 {format!("alone and {} to one",a2_base::prose::number_word(usize::from(*count)))} else {format!("{} to {}",a2_base::prose::number_word(usize::from(*count)),a2_base::prose::number_word(*people))};
                format!(", {}{odds},",if *seen==fell.len() {""} else {"mostly "})
            },
            _=>String::new(),
        };
        let heading=match places.iter().next() {
            Some(place) if places.len()==1=>format!("Killed{how} at {}",self.label(Ref::Location(*place))),
            _=>if how.is_empty() {"Killed by it".to_owned()} else {format!("Killed{}",how.trim_end_matches(','))},
        };
        let rows:Vec<Row>=fell.iter().map(|(at,player,_)|Self::named_row(self.mention(Ref::Player(*player)),Self::muted(&format!("Day {}",at.day())))).collect();
        sheet=sheet.section("fell",escape(&heading),None,self.listed(rows,|left|format!("and {left} more")));
        Entry {kind:"monster",eyebrow:"Creature".into(),title:self.label(Ref::Monster(id)),tip:format!("Level {}",monster.level),body:sheet.html(self.assets),attrs:self.icon_attr(saved.codex.creature_icon(id))}
    }
    pub(super) fn fight(&self,id:FightId)->&'a FightRecord {
        self.saved.world.fights.iter().find(|fight|fight.id==id).expect("a mentioned fight is kept")
    }

    /// Who a player is in one line: how far they came and as what. The living are not said to be alive, and the dead
    /// not to be dead: a dead person's name is told as theirs by the page, and here it is the day they fell.
    pub(super) fn life_line(&self,player:&a2_sim::state::Player)->Prose {
        let career=match &player.mind.career {Some(held)=>self.the(Term::Career(*held)),None=>Prose::new("no settled profession")};
        match player.life {
            Life::Alive=>Prose::default().name(Word::Level,"level").say(format!(" {} · ",player.body.level)).then(career),
            Life::Dead {at,..}=>Prose::default().name(Ref::Death(player.id),self.say_plain("sheet-row-died-day",&[("{day}",(at.day()).to_string())])).say(" · ").then(career),
        }
    }

    /// An item, a piece of it, or a kind of it at the grade it is carried at. A graded thing
    /// says what it does at that grade; a plain kind says it at the plain grade. What it is
    /// stands under the lede; where it has been is its one list; how it fights is the rules' sheet.
    fn item_sheet(&self,id:ItemKindId,instance:Option<ItemId>,grade:Option<u8>)->Entry {
        use super::skeleton::Row;
        let saved=self.saved;let item=&saved.content.items[id.index()];let links=&saved.world.links;
        let quality=i32::try_from(a2_sim::life::apothecary::remedy_quality(&saved.content,id,grade.unwrap_or(a2_content::making::PLAIN))).expect("quality fits");
        let held=instance.map(|instance|&saved.world.items[instance.index()]);
        // The kind line says the rarity, the class and its type or slot; the figures under the lede are what the piece is made to do.
        // What a vendor sells is one of many alike, so its wear is no fact of it (the tooltip keeps it). Of what no vendor sells, a
        // worn piece draws its wear as a gauge and one at its full says the figure: a full gauge says nothing.
        let durability=match held {
            _ if item.buy_price>0=>None,
            Some(held) if item.durability>0&&held.durability<item.durability=>Some(self.assets.render("blocks.html",context! {blocks=>vec![context! {is=>"meter",kind=>"durability",share=>i64::from(held.durability)*1000/i64::from(item.durability),said=>format!("Durability {} of {}",held.durability,item.durability),reveal=>format!("{} of {}",held.durability,item.durability)}]}).trim().to_owned()),
            _ if item.durability>0=>Some(item.durability.to_string()),
            _=>None,
        };
        let mut figures:Vec<(&str,String)>=Vec::new();
        match item.kind {
            a2_content::ItemKind::Weapon=>{
                figures.push(("Attack",item.attack.to_string()));
                if item.max_plus>0 {figures.push(("Upgrades",format!("+{} each, up to +{}",item.per_plus,item.max_plus)));}
            },
            a2_content::ItemKind::Armor=>figures.push(("Defense",item.defense.to_string())),
            _=>{},
        }
        let remedy=saved.content.remedy(id);
        if let Some(remedy)=remedy {figures.push(("Kind",remedy.kind.name().replace('-'," ")));}
        figures.extend(durability.map(|durability|("Durability",durability)));
        if item.buy_price>0 {
            let money=|amount:u32|format!("<span class=\"col-n\">{}</span>",super::grouped(u64::from(amount)));
            figures.push(("Vendor",self.say_html("sheet-item-prices",&[("{buy}",money(item.buy_price)),("{sell}",money(item.sell_price)),("{col}",self.mention(Word::Col))])));
        }
        assert!(figures.len()<=super::skeleton::MAX_HIGHLIGHTS,"an item's figures fit a strip of facts");
        // Where the fight's rules for it are kept.
        let rules=links.equipment.get(id.index()).copied().flatten().map(|piece|self.rules_link(Rule::Equipment(piece),if matches!(saved.battle.equipment[piece.index()].kind,a2_battle::pack::EquipKind::Weapon(_)) {"How it strikes, by the rules of the fight"} else {"How it is used, by the rules of the fight"}));
        let rules=rules.or_else(||links.consumables.get(id.index()).copied().flatten().map(|draught|self.rules_link(Term::Consumable(draught),"How it works, by the rules of the fight")))
            .or_else(||links.prosthetics.get(id.index()).copied().flatten().map(|made|self.rules_link(Rule::Prosthetic(made),"How it works, by the rules of the fight")));
        // What a draught does when used, said here so the reader need not open the fight's own sheet.
        let mut does=Facts::default();
        if let Some(remedy)=remedy {
            let outside=self.remedy_lines(remedy,quality);
            if !outside.is_empty() {does=does.add("Outside a fight",self.effect_list("Outside a fight",&outside));}
        }
        if let Some(draught)=links.consumables.get(id.index()).copied().flatten() {
            if let Some(ability)=saved.battle.items[draught.index()].ability {let used=&saved.battle.abilities[ability.index()];
            if !used.effects.is_empty() {does=does.add("In a fight",self.effect_list("In a fight",&self.effect_lines(&used.effects,quality)));}}
        }
        let story=instance.and_then(|instance|self.thing_story(instance));
        let strip=instance.and_then(|instance|self.thing_strip(instance));
        let has_story=story.is_some();
        let mut preview=Vec::new();
        if let Some(held)=held {
            if item.durability>0 {preview.push(format!("Durability {} / {}",held.durability,item.durability));}
        } else if matches!(item.kind,a2_content::ItemKind::Weapon|a2_content::ItemKind::Armor) {
            preview.push(format!("Durability {}",item.durability));
        }
        match item.kind {
            a2_content::ItemKind::Weapon=>{
                let plus=held.map_or(0,|held|held.plus);
                let durability=held.map_or(item.durability,|held|held.durability);
                let attack=u32::from(item.attack)+u32::from(item.per_plus)*u32::from(plus);
                let attack=if durability==0 {attack/2}else{attack};
                preview.push(format!("Attack {attack}"));
                preview.push(self.say_plain("sheet-row-per-upgrade",&[("{per_plus}",(item.per_plus).to_string())]));
                preview.push(format!("maximum +{}",item.max_plus));
                if let Some(kind)=item.weapon_type {preview.push(format!("Type {}",saved.content.weapon_types[kind.index()].title));}
            },
            a2_content::ItemKind::Armor=>preview.push(format!("Defense {}",item.defense)),
            a2_content::ItemKind::Consumable=>if let Some(remedy)=remedy {preview.push(remedy.kind.name().replace('-'," "));},
            _=>{},
        }
        if item.buy_price>0 {preview.push(self.say_plain("sheet-item-preview-prices",&[("{buy}",super::grouped(u64::from(item.buy_price))),("{sell}",super::grouped(u64::from(item.sell_price)))]));}
        // The lede is what it is, in the codex's words; a thing with no words of its own opens on its story.
        let described=saved.codex.item(id);
        let lede=match (described,&story) {
            (Some(text),_)=>escape(text),
            (None,Some((lede,..)))=>lede.clone(),
            (None,None)=>escape(&self.say_plain("sheet-item-lede",&[("{rarity}",rarity_name(item.rarity).to_owned()),("{class}",class_name(item.kind).to_owned())])),
        };
        let lede=match rules {Some(link)=>format!("{lede}{link}"),None=>lede};
        let mut sheet=Skeleton::new(lede);
        for (label,value) in figures {sheet=sheet.highlight(label,value);}
        if let Some((_,told,summary))=story {
            preview.push(summary);
            // A long story keeps how it began and how it stands, and says how much lay between.
            let total=told.len();
            let mut rows:Vec<Row>=told.into_iter().map(|(day,told)|Self::named_row(told,Self::muted(&day))).collect();
            if total>super::skeleton::MAX_ROWS {rows.drain(2..total-2);rows.insert(2,Self::named_row(format!("<span class=\"detail\">{} more lines between these</span>",total-4),String::new()));}
            let story=strip.unwrap_or_else(||self.listed(rows,|_|String::new()));
            sheet=sheet.section("story","Where it has been",None,story);
        }
        if !has_story&&(instance.is_none()&&grade.is_none()||held.is_some_and(|held|held.plus==0)) {
            let copies=saved.world.items.iter().filter(|piece|piece.kind==id).count();
            if copies>1 {sheet=sheet.section("copies","",None,format!("<p class=\"remark\">One of {} copies in the world.</p>",super::grouped(copies as u64)));}
        }
        sheet=sheet.section("does","What it does",None,does.html(self.assets,"wide"));
        if instance.is_none() {sheet=sheet.section("followed","Followed",None,self.lots_of_kind(id));}
        let body=sheet.html(self.assets);
        // What sorts it within its class: the type of a weapon, the slot an armor is worn in.
        let sorted_by=match item.kind {
            a2_content::ItemKind::Weapon=>item.weapon_type.map(|kind|saved.content.weapon_types[kind.index()].title.to_lowercase()),
            a2_content::ItemKind::Armor=>item.armor_slot.map(|slot|slot.name().replace('-'," ")),
            _=>None,
        };
        let class=format!("{} {}{}",proper_name(rarity_name(item.rarity)),class_name(item.kind),sorted_by.map_or_else(String::new,|kind|format!(" · {kind}")));
        let tip=preview.join("\n");
        // A weapon's type is the link its kind line ends in: it opens the family of fighting techniques for it.
        let family=item.weapon_type.filter(|_|matches!(item.kind,a2_content::ItemKind::Weapon)).and_then(|kind|links.family_types.iter().position(|held|*held==Some(kind)))
            .map_or_else(String::new,|family|self.data("eyebrow-of",self.key(Ref::Term(super::codex::Term::Rule(a2_analysis::told::Rule::Family(a2_battle::FamilyId(family as u8)))))));
        Entry {kind:"item",eyebrow:class,title:match (instance,grade) {(Some(instance),_)=>gear_name(saved,instance),(None,Some(grade))=>self.label(Ref::Graded(id,grade)),(None,None)=>proper_name(&item.name)},tip,body,attrs:format!("{}{}{family}",self.data("rarity",rarity_name(item.rarity)),self.icon_attr(saved.codex.item_icon(id)))}
    }
}


/// A figure of four digits or more in the groups of three a reader scans ('11163 conversations' is '11,163'). A run of digits
/// that is part of a word, a code or a clock reading is left as it is.
pub(super) fn group_figures(text:&str)->String {
    let chars:Vec<char>=text.chars().collect();
    let mut out=String::with_capacity(text.len()+4);let mut at=0;
    while at<chars.len() {
        if !chars[at].is_ascii_digit() {out.push(chars[at]);at+=1;continue;}
        let start=at;
        while at<chars.len()&&chars[at].is_ascii_digit() {at+=1;}
        let before=start.checked_sub(1).map(|before|chars[before]);let after=chars.get(at).copied();
        let part_of_something=before.is_some_and(|letter|letter.is_alphanumeric()||matches!(letter,'#'|'/'|'.'|':'|'-'|'+'|','))||after.is_some_and(|letter|letter.is_alphanumeric()||matches!(letter,':'|'/'|','));
        let run:String=chars[start..at].iter().collect();
        if at-start>=4&&!part_of_something {out.push_str(&super::grouped(run.parse().expect("digits parse")));} else {out.push_str(&run);}
    }
    out
}

/// The opening line of a sheet, as markup.
fn first_lede(body:&str)->Option<&str> {
    let rest=body.trim_start().strip_prefix("<p class=\"lede\">")?;
    rest.split_once("</p>").map(|(lede,_)|lede)
}

/// The words of a sheet whose whole body is its opening line.
fn only_a_lede(body:&str)->Option<&str> {
    let rest=body.trim().strip_prefix("<p class=\"lede\">")?;
    let (lede,after)=rest.split_once("</p>")?;
    (after.trim().is_empty()&&!lede.contains("<p")).then_some(lede)
}

fn entity_kind(target:Ref)->&'static str {
    match target {Ref::Directory(_)=>"directory",Ref::Index(_)|Ref::Listing(_)=>"glossary",Ref::Player(_)=>"player",Ref::Location(_)=>"location",Ref::Boss(_)=>"boss",Ref::Monster(_)=>"monster",Ref::Kind(_)|Ref::Graded(..)|Ref::Gear(_)|Ref::Lot(_)=>"item",Ref::Fight(_)=>"battle",Ref::Term(_)=>"term",Ref::Work(_)=>"work",Ref::Group(_)|Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)|Ref::BossMarches(_)=>"group",Ref::Why(_)=>"why",Ref::Death(_)=>"death",Ref::Fact(_)=>"fact",Ref::Expedition(_)=>"expedition",Ref::Craft(..)|Ref::Bands(_)|Ref::BandRoll|Ref::BandLines(_)|Ref::Rare(..)|Ref::Wonder(_)=>"record"}
}

/// Podium styling hooks: the top ten carry their rank and the top three a medal.
pub(super) fn rank_attrs(assets:&super::Assets,rank:usize)->String {
    if rank>10 {return String::new();}
    let mut attrs=super::presentation::data(assets,"rank",rank);
    let medal=match rank {1=>Some("gold"),2=>Some("silver"),3=>Some("bronze"),_=>None};
    if let Some(medal)=medal {attrs.push_str(&super::presentation::data(assets,"medal",medal));}
    attrs
}

pub(super) fn level_band(place:&a2_content::LocationDef)->String {
    if place.level_max==0 {return "No level band".into();}
    if place.level_min==place.level_max {format!("Level {}",place.level_max)} else {format!("Levels {}–{}",place.level_min,place.level_max)}
}

#[cfg(test)]
mod budget_tests {
    use super::Budget;
    #[test]
    fn a_budget_keeps_the_first_claims_and_counts_the_rest() {
        let budget=Budget::of(vec![9u32,3,7,1],2);
        assert_eq!(budget.granted.into_iter().collect::<Vec<_>>(),vec![3,9]);
        assert_eq!(budget.omitted,2);
        assert_eq!(Budget::of(vec![1u32],5).omitted,0);
    }
}
