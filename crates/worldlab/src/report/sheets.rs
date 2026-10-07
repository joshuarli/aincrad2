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
use hashbrown::HashSet;
use std::fmt::{Display,Write};
use std::ops::Range;
use std::sync::Arc;
use a2_analysis::{biography::BiographyIndex,history,scales};
use a2_analysis::told::{Entity,Mentioned,Rule};
use a2_base::ids::{BossId,EventId,ExpeditionId,FightId,ItemId,ItemKindId,LocationId,LotId,MonsterId,PlayerId};
use a2_sim::bridge::FightRecord;
use a2_sim::state::Life;
use super::codex::{class_name,NamedTerms,Term,Word};
use super::{escape,gear_name,proper_name,rarity_name,Standings};
use crate::storage::SavedRun;

/// A directory opened from the world guide.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Directory {Floor}

/// Everything the report can open.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Ref {Directory(Directory),Group(a2_base::ids::GroupId),Player(PlayerId),Location(LocationId),Boss(BossId),Monster(MonsterId),Kind(ItemKindId),Gear(ItemId),Fight(FightId),Term(Term),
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
    /// Why an event happened: what its first actor was choosing between and acting on.
    Why(EventId),
    /// One death, and the chain that led to it.
    Death(PlayerId),
    /// A fact of note, and how it went from hand to hand.
    Fact(a2_sim::state::FactKey),
    /// One group's outing beyond a safe place, of those the run holds.
    Expedition(ExpeditionId),
    /// One person's record in one craft: what they made of it.
    Craft(PlayerId,a2_base::ids::SkillId)}
impl From<Entity> for Ref {
    fn from(entity:Entity)->Self {
        match entity {
            Entity::Player(id)=>Self::Player(id),Entity::Location(id)=>Self::Location(id),Entity::Monster(id)=>Self::Monster(id),
            Entity::Boss(id)=>Self::Boss(id),Entity::Kind(id)=>Self::Kind(id),Entity::Gear(id)=>Self::Gear(id),Entity::Rule(rule)=>Self::Term(Term::Rule(rule)),
            Entity::Career(id)=>Self::Term(Term::Career(id)),Entity::Trait(id)=>Self::Term(Term::Trait(id)),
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
            Self::Group(id)=>format!("u{}",id.0),
            Self::Player(id)=>format!("p{}",id.0),Self::Location(id)=>format!("l{}",id.0),Self::Boss(id)=>format!("b{}",id.0),Self::Monster(id)=>format!("m{}",id.0),
            Self::Kind(id)=>format!("k{}",id.0),Self::Gear(id)=>format!("g{}",id.0),Self::Fight(id)=>format!("e{}",id.0),Self::Term(term)=>term.key(),
            Self::Work(id)=>format!("w{}",id.0),Self::Lot(id)=>format!("s{}",id.0),Self::Expedition(id)=>format!("x{}",id.0),
            Self::Company(id)=>format!("c{}",id.0),Self::Household(id)=>format!("h{}",id.0),Self::Raid(id)=>format!("r{}",id.0),
            Self::Why(id)=>format!("y{}",id.0),Self::Death(id)=>format!("d{}",id.0),
            Self::Fact(key)=>format!("f{}x{}x{}",key.kind.0,key.a,key.b),
            Self::Craft(who,skill)=>format!("q{}x{}",who.0,skill.0),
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

/// The most people a world can have and still give every one of them a full sheet. Past
/// it only those the page itself names have one, and everyone else a brief one: a page
/// of ten thousand full sheets could not be opened.
pub(super) const FULL_SHEETS:usize=500;
const FEATURED_DIRECTORY:usize=30;

/// How things stood when the floor before a tab's fell: what a later tab measures change against.
pub(super) struct Before {
    /// The floor that fell.
    pub(super) floor:u8,
    pub(super) economy:a2_analysis::economy::Economy,
    /// Everyone with any fame then, the most famous first.
    pub(super) famous:Vec<PlayerId>,
}

/// Entries by key: those asked for and not yet written, and those written.
#[derive(Default)]
struct Library {known:HashSet<String>,queued:VecDeque<Ref>,sheets:BTreeMap<String,Template>}

/// One written entry as the page stores it: an inert template. `head` is its attributes
/// and `body` its sheet. Two tabs whose entry for a key is the same in both store it once.
#[derive(Clone,PartialEq,Eq)]
pub(super) struct Template {head:String,body:String}
impl Template {
    /// The template element. `tabs` names the tabs it serves when it does not serve them all.
    pub(super) fn html(&self,tabs:Option<&str>)->String {
        format!("<template {}{}>{}</template>",self.head,tabs.map_or(String::new(),|tabs|format!(" data-floors=\"{tabs}\"")),self.body)
    }
}

/// Draw the selected default ranking immediately; the browser redraws it when another
/// aspect is selected. A single history snapshot is a marked rank point, not an empty line.
fn rank_graph(ranks:&[usize],population:usize)->String {
    let population=population.max(1);
    let x=|index:usize|if ranks.len()==1 {50} else {2+a2_base::fixed::mul_div(i64::try_from(index).expect("a rank point fits"),96,i64::try_from(ranks.len()-1).expect("rank points fit"))};
    let y=|rank:usize| {
        let place=rank.clamp(1,population);
        2+a2_base::fixed::mul_div(i64::try_from(place-1).expect("a rank fits"),20,i64::try_from(population.saturating_sub(1).max(1)).expect("a population fits"))
    };
    let points=ranks.iter().enumerate().map(|(index,rank)|format!("{},{}",x(index),y(*rank))).collect::<Vec<_>>().join(" ");
    let last=ranks.last().expect("a history has a rank snapshot");
    format!("<svg class=\"rank-spark\" viewBox=\"0 0 100 24\" role=\"img\"><title>Rank across history tabs</title><polyline points=\"{points}\"/><circle cx=\"{}\" cy=\"{}\" r=\"3\"/></svg>",x(ranks.len()-1),y(*last))
}

/// When a history stands. The last tab stands at the end of the run; a tab before it
/// stands at the fall of a floor the run went on past.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Moment {End,FloorFell(u8)}
impl Moment {
    /// "12 of 100 players ended the run in it", or of an earlier moment "12 of 100 players
    /// were in it when floor 1 fell": `ended` and `stood` are how each is said.
    pub(super) fn count(self,holders:usize,of:usize,ended:&str,stood:&str)->String {
        match self {Self::End=>format!("{holders} of {of} players {ended}"),Self::FloorFell(floor)=>format!("{holders} of {of} players {stood} when floor {floor} fell")}
    }
    /// "at the end of the run", or "when floor 1 fell".
    pub(super) fn when(self)->String {match self {Self::End=>"at the end of the run".into(),Self::FloorFell(floor)=>format!("when floor {floor} fell")}}
}

/// One thing the page can open. `kind` styles it and `tip` is what hovering over a
/// mention of it says, as plain text; `body` and `attrs` are trusted markup, `attrs` for
/// the template element (podium rank styling, a sheet's size).
pub(super) struct Entry {pub(super) kind:&'static str,pub(super) eyebrow:String,pub(super) title:String,pub(super) tip:String,pub(super) body:String,pub(super) attrs:String}

/// A labelled grid of short values. Labels and values are trusted markup: callers escape
/// any text they interpolate.
#[derive(Default)]
pub(super) struct Facts {rows:String}
impl Facts {
    pub(super) fn add(mut self,label:impl Display,value:impl Display)->Self {
        write!(self.rows,"<div><dt>{label}</dt><dd>{value}</dd></div>").expect("string write");self
    }
    /// Long authored prose reads below its label, across the sheet.
    pub(super) fn described_as(mut self,value:impl Display)->Self {
        write!(self.rows,"<div class=\"description\"><dt>Described as</dt><dd>{value}</dd></div>").expect("string write");self
    }
    pub(super) fn html(self,class:&str)->String {format!("<dl class=\"facts {class}\">{}</dl>",self.rows)}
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
    pub(super) biographies:BiographyIndex,battles:BattleIndex,library:RefCell<Library>,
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
    /// Whether the page holds other tabs, whose entries this history's are stored with.
    shared:bool,
    /// The people the page itself names: in its story, panels, or first thirty directory
    /// ranks by XP. In a world too large for everyone to have a full sheet, these have one.
    pub(super) featured:RefCell<Vec<bool>>,
    /// Whether everyone has a full sheet: so in any world of at most `FULL_SHEETS` people.
    pub(super) all_full:bool,
    /// How things stood at the moment of the tab before this one, for what is said as a change.
    pub(super) before:Option<Before>,
    /// When the stretch this tab tells began: the fall of the floor before it. Nothing for the first tab.
    pub(super) since:Option<a2_base::SimTime>,
    /// Who did most at each kind of work, ranked the first time it is asked for.
    pub(super) bands:OnceCell<Vec<a2_analysis::guilds::GroupHistory>>,
    pub(super) fields:OnceCell<Vec<a2_analysis::fields::Field>>,
    pub(super) field_progression:Arc<Vec<super::board::FieldMoment>>,pub(super) progression_index:usize,
    pub(super) nerve:OnceCell<Vec<super::nerve::History>>,
    /// What was made, sold, earned and spent, added up the first time it is asked for.
    pub(super) economy:OnceCell<a2_analysis::economy::Economy>,
    /// What each place held, and where everyone was week by week, counted the first time a place or a map is drawn.
    pub(super) places:OnceCell<Vec<a2_analysis::places::PlaceFigures>>,pub(super) traffic:OnceCell<Vec<Vec<u64>>>,
    /// How every fact of note travelled, read the first time one is asked for.
    pub(super) travels:OnceCell<Vec<a2_analysis::knowledge::Travel>>,
    pub(super) dealings:OnceCell<Vec<a2_analysis::knowledge::Dealings>>,
    pub(super) hearings:OnceCell<Vec<Vec<(usize,usize)>>>,
    pub(super) renown:OnceCell<super::renown::RenownIndex>,
    /// Prior histories shared by all narrated fights in this frozen report.
    pub(super) dossiers:OnceCell<a2_analysis::fights::DossierIndex<'a>>,
    /// Death event identities, retained independently of chronicle slots.
    pub(super) death_events:OnceCell<Vec<EventId>>,
    /// The decisions kept beside the run, by whose they were.
    pub(super) decisions:a2_analysis::why::Decisions,
    /// What passed between every two people, and the groups they formed, gathered the first time either is asked for.
    pub(super) ties:OnceCell<a2_analysis::ties::Ties>,pub(super) groups:OnceCell<super::ties::Groups>,
    /// The run's days and where each life was spent, read the first time either is drawn.
    pub(super) timeline:OnceCell<a2_analysis::timeline::WorldTimeline>,pub(super) stays:OnceCell<Vec<Vec<a2_analysis::timeline::Stay>>>,
    /// The pictures the entries written so far ask for, which the page draws once each.
    pub(super) icons:RefCell<BTreeSet<super::icons::Used>>,
}
impl<'a> Ctx<'a> {
    pub(super) fn new(saved:&'a SavedRun,standings:Standings,biographies:BiographyIndex)->Self {
        Self {featured:RefCell::new(vec![false;saved.world.players.len()]),all_full:saved.world.players.len()<=FULL_SHEETS,since:None,before:None,saved,standings,biographies,decisions:a2_analysis::why::Decisions::new(saved.world.players.len(),&saved.decisions),battles:BattleIndex::new(saved),works:super::works::WorkIndex::new(saved),things:a2_analysis::things::Things::new(&saved.world,&saved.content),noted:OnceCell::new(),library:RefCell::default(),names:OnceCell::new(),writing:Cell::new(None),moment:Moment::End,reached:None,shared:false,bands:OnceCell::new(),fields:OnceCell::new(),field_progression:Arc::new(Vec::new()),progression_index:0,nerve:OnceCell::new(),economy:OnceCell::new(),timeline:OnceCell::new(),stays:OnceCell::new(),ties:OnceCell::new(),groups:OnceCell::new(),travels:OnceCell::new(),dealings:OnceCell::new(),hearings:OnceCell::new(),renown:OnceCell::new(),dossiers:OnceCell::new(),death_events:OnceCell::new(),places:OnceCell::new(),traffic:OnceCell::new(),icons:RefCell::default()}
    }
    /// The same history as one tab of a page: standing at `moment`, having reached no floor
    /// above `reached`, and `shared` when the page has other tabs.
    pub(super) fn standing(mut self,moment:Moment,reached:Option<u8>,shared:bool)->Self {self.moment=moment;self.reached=reached;self.shared=shared;self}
    /// The same history set against how things stood at the tab before.
    pub(super) fn after(mut self,before:Option<Before>)->Self {self.before=before;self}
    /// The ranks by field at every history tab, shared by its player directory.
    pub(super) fn with_field_progression(mut self,progression:Arc<Vec<super::board::FieldMoment>>,index:usize)->Self {self.field_progression=progression;self.progression_index=index;self}
    /// The same history telling the stretch that began at `since`.
    pub(super) fn telling_since(mut self,since:Option<a2_base::SimTime>)->Self {self.since=since;self}
    /// Whether something the pack places on a floor is on one this history has reached.
    /// What belongs to no floor is everywhere.
    fn within(&self,floor:Option<&a2_content::FloorDef>)->bool {floor.zip(self.reached).is_none_or(|(floor,reached)|floor.number<=reached)}
    pub(super) fn reached_location(&self,id:LocationId)->bool {self.within(a2_analysis::floors::of_location(&self.saved.content,id))}
    pub(super) fn reached_monster(&self,id:MonsterId)->bool {self.within(self.saved.content.floors.iter().find(|floor|floor.monsters.contains(&id)))}
    pub(super) fn reached_boss(&self,id:BossId)->bool {self.within(a2_analysis::floors::of_boss(&self.saved.content,id))}

    /// The attribute that gives an entry its picture, and has the page draw the shape and the recipe's colours.
    pub(super) fn icon_attr(&self,recipe:Option<a2_content::codex::Recipe>)->String {
        let Some(recipe)=recipe else {return String::new();};
        let used=super::icons::used(recipe);
        self.icons.borrow_mut().insert(used);
        format!(" data-icon=\"{}\"",super::icons::key(&self.saved.codex.lore.icons,used))
    }
    /// The inline link for something, under its own name; its entry joins the library the
    /// first time it is mentioned.
    pub(super) fn mention(&self,target:impl Into<Ref>)->String {self.link(target.into(),None,None)}
    /// The link under the words a passage uses ("the hill wolf", "Ren", "strength"), which
    /// need not be the thing's own name. It opens the same entry as every other mention.
    pub(super) fn mention_as(&self,target:impl Into<Ref>,label:&str)->String {self.link(target.into(),Some(label),None)}
    /// Someone's figure said in the scale's words, as a mention of the scale. The figure
    /// itself rides behind the words as a note for whoever hovers: `subject` is whose it is.
    pub(super) fn reading(&self,reading:scales::Reading<'_>,subject:&str)->String {
        // A reading at the good or the bad end of its scale is tinted as a trait is.
        let mark=match reading.leaning() {Some(true)=>" data-valence=\"good\"",Some(false)=>" data-valence=\"bad\"",None=>""};
        self.link_marked(Ref::Term(Term::Scale(reading.scale().def.id)),Some(&reading.short()),Some(&reading.explain(subject)),mark)
    }
    /// The key of something a drawing's mark opens; its entry joins the library as a mention's does.
    pub(super) fn key(&self,target:Ref)->String {
        let key=target.key();
        if let Ref::Player(id)=target&&self.writing.get().is_none() {self.featured.borrow_mut()[id.index()]=true;}
        let mut library=self.library.borrow_mut();
        if library.known.insert(key.clone()) {library.queued.push_back(target);}
        key
    }
    /// The kept fight a chronicle event belongs to, where the run kept one.
    pub(super) fn fight_of(&self,event:EventId)->Option<Ref> {self.battles.fights(&[event]).into_iter().next().map(|index|self.battles.targets[index])}
    /// `note` is said under the entry's own words in this one mention's tooltip.
    fn link(&self,target:Ref,label:Option<&str>,note:Option<&str>)->String {self.link_marked(target,label,note,"")}
    /// The same with attributes of this one mention's own on a term's link.
    fn link_marked(&self,target:Ref,label:Option<&str>,note:Option<&str>,mark:&str)->String {
        let key=self.key(target);
        let label=escape(&label.map_or_else(||self.label(target),str::to_owned));
        match target {
            // Where someone stands changes from one tab to the next. A mention in the page says it;
            // in a page of several tabs a mention inside an entry leaves it to the page's script,
            // which reads it from the tab's own leaderboard, so that an entry otherwise the same
            // in two tabs is stored once.
            Ref::Player(_) if self.shared&&self.writing.get().is_some_and(|writing|!matches!(writing,Ref::Directory(Directory::Floor)))=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"player\">{label}</a>"),
            Ref::Player(id)=>{
                let standing=self.standings.players[id.index()];
                // The dead are marked as such wherever they are named, as things stood at this history's moment.
                format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"player\" data-tier=\"{}\"{}{}>{label}</a>",standing.strength,rank_attrs(standing.rank),if self.saved.world.players[id.index()].is_alive() {""} else {" data-gone=\"true\""})
            },
            Ref::Kind(_)|Ref::Gear(_)|Ref::Lot(_)=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"item\" data-rarity=\"{}\">{label}</a>",rarity_name(self.item_of(target).rarity)),
            Ref::Directory(_)|Ref::Group(_)|Ref::Location(_)|Ref::Boss(_)|Ref::Monster(_)|Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)|Ref::Fact(_)|Ref::Craft(..)=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"{}\">{label}</a>",entity_kind(target)),
            Ref::Fight(id)=>format!("<a class=\"chip\" data-ref=\"{key}\" data-kind=\"battle\" data-result=\"{}\">{label}</a>",super::fight::result_name(self.fight(id).result).1),
            // A why is a small word after what it explains; a death reads as a link in its sentence.
            Ref::Why(_)=>format!("<a class=\"why\" data-ref=\"{key}\" data-kind=\"why\">{label}</a>"),
            Ref::Death(_)=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"death\">{label}</a>"),
            Ref::Work(id)=>format!("<a class=\"chip work\" data-ref=\"{key}\" data-kind=\"work\" data-field=\"{}\"{}>{label}</a>",self.work_field(id),self.work_valence_attr(id)),
            Ref::Expedition(id)=>format!("<a class=\"chip outing\" data-ref=\"{key}\" data-kind=\"expedition\" data-result=\"{}\">{label}</a>",self.expedition_result(id)),
            // A term is mentioned far more often than anything else, so its link carries the
            // key and little more: the key's first word is what the stylesheet tints it by.
            // A technique also says where it stands, so that a skill does not read like a plain cut.
            Ref::Term(term)=>format!("<a data-term=\"{key}\"{}{}{}{mark}{}>{label}</a>",self.standing_attr(term),self.status_attr(term),self.valence_attr(term),note.map_or(String::new(),|note|format!(" data-note=\"{}\"",escape(note)))),
        }
    }
    /// A status keeps its authored name as a presentation hook; its numeric key changes with pack order.
    fn status_attr(&self,term:Term)->String {
        match term {
            Term::Rule(Rule::Status(status))=>format!(" data-status=\"{}\"",escape(&self.saved.battle.statuses[status.index()].name)),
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
        format!(" data-valence=\"{}\"",if good {"good"} else {"bad"})
    }
    /// The attribute a technique is marked by wherever it is named or explained: where it
    /// stands among techniques. Nothing for any other term.
    pub(super) fn standing_attr(&self,term:Term)->String {
        match term {
            Term::Rule(Rule::Ability(ability))=>format!(" data-standing=\"{}\"",self.saved.text.standing(&self.saved.battle,ability).name()),
            _=>String::new(),
        }
    }
    /// A rule-status mention carries its authored status name for styling; keep it on the
    /// one term template so calculation references can recover that same attribute.
    pub(super) fn reference_status_attr(&self,term:Term)->String {
        match term {
            Term::Rule(Rule::Status(status))=>format!(" data-reference-status=\"{}\"",escape(&self.saved.battle.statuses[status.index()].name)),
            _=>String::new(),
        }
    }
    /// What something is called when a passage has no words of its own for it.
    pub(super) fn label(&self,target:Ref)->String {
        let saved=self.saved;
        match target {
            Ref::Directory(Directory::Floor)=>"Floor guide".into(),
            Ref::Player(id)=>history::player_name(&saved.world,&saved.content,id).to_owned(),
            Ref::Location(id)=>proper_name(&saved.content.locations[id.index()].name),
            Ref::Boss(id)=>proper_name(&saved.content.bosses[id.index()].name),
            Ref::Monster(id)=>proper_name(&saved.content.monsters[id.index()].name),
            Ref::Kind(id)=>proper_name(&saved.content.items[id.index()].name),
            Ref::Gear(id)=>gear_name(saved,id),
            Ref::Fight(id)=>{let fight=self.fight(id);format!("{} · {}",super::fight::label(self,fight),super::fight::result_name(fight.result).0)},
            Ref::Term(term)=>self.term_label(term),
            Ref::Work(id)=>self.work_label(id),
            Ref::Lot(id)=>self.lot_label(id),
            Ref::Group(id)=>self.saved.content.bands.names[self.saved.world.groups[id.index()].name.index()].clone(),
            Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)=>self.group_label(target),
            Ref::Why(_)|Ref::Death(_)=>self.why_label(target),
            Ref::Fact(key)=>self.fact_name(key),
            Ref::Expedition(id)=>self.expedition_label(id),
            Ref::Craft(who,skill)=>self.craft_label(who,skill),
        }
    }
    fn item_of(&self,target:Ref)->&'a a2_content::ItemKindDef {
        match target {
            Ref::Kind(id)=>&self.saved.content.items[id.index()],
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
    pub(super) fn told(&self,text:&str,mentions:&[Mentioned])->String {
        let mut out=String::new();let mut at=0;
        for mention in mentions {
            out.push_str(&escape(&text[at..mention.range.start]));
            out.push_str(&self.mention_as(Ref::from(mention.entity),&text[mention.range.clone()]));
            at=mention.range.end;
        }
        out.push_str(&escape(&text[at..]));out
    }
    /// Chips for the recorded fights behind some evidence. `shown` lets a
    /// caller list each fight once across several passages.
    pub(super) fn fights(&self,evidence:&[EventId],shown:&mut BTreeSet<usize>)->String {
        let chips:String=self.battles.fights(evidence).into_iter().filter(|index|shown.insert(*index))
            .map(|index|self.mention(self.battles.targets[index])).collect();
        if chips.is_empty() {String::new()} else {format!("<span class=\"fights\">{chips}</span>")}
    }
    /// Every entry reachable from what was mentioned so far, by key. Writing an entry
    /// mentions what its sheet links to, so the queue runs until nothing new is named.
    pub(super) fn entries(&self)->BTreeMap<String,Template> {
        loop {
            let next=self.library.borrow_mut().queued.pop_front();
            let Some(target)=next else {break;};
            self.writing.set(Some(target));
            let entry=self.entry(target);let key=target.key();
            let head=format!("data-sheet=\"{key}\" data-eyebrow=\"{}\" data-title=\"{}\" data-kind=\"{}\" data-tip=\"{}\"{}",escape(&entry.eyebrow),escape(&entry.title),entry.kind,escape(&entry.tip),entry.attrs);
            self.library.borrow_mut().sheets.insert(key,Template {head,body:entry.body});
        }
        self.writing.set(None);
        self.library.borrow().sheets.clone()
    }
    /// The entries as the inert templates of a page with this one history in it.
    #[cfg(test)]
    pub(super) fn library(&self)->String {self.entries().values().map(|template|template.html(None)).collect()}

    fn entry(&self,target:Ref)->Entry {
        let saved=self.saved;
        match target {
            Ref::Directory(directory)=>self.directory_entry(directory),
            Ref::Player(id)=>self.player_sheet(id),
            Ref::Location(id)=>self.place_sheet(id),
            Ref::Boss(id)=>self.boss_sheet(id),
            Ref::Monster(id)=>self.monster_sheet(id),
            Ref::Kind(id)=>self.item_sheet(id,None),
            Ref::Gear(id)=>{let instance=&saved.world.items[id.index()];self.item_sheet(instance.kind,Some(id))},
            Ref::Fight(id)=>self.fight_sheet(self.fight(id)),
            Ref::Term(term)=>self.term_entry(term),
            Ref::Work(id)=>self.work_sheet(id),
            Ref::Lot(id)=>self.lot_sheet(id),
            Ref::Group(id)=>self.band_sheet(id),
            Ref::Company(id)=>self.company_sheet(id),
            Ref::Household(id)=>self.household_sheet(id),
            Ref::Raid(id)=>self.raid_sheet(id),
            Ref::Why(id)=>self.why_sheet(id),
            Ref::Death(id)=>self.death_sheet(id),
            Ref::Fact(key)=>self.fact_sheet(key),
            Ref::Expedition(id)=>self.expedition_sheet(id),
            Ref::Craft(who,skill)=>self.craft_sheet(who,skill),
        }
    }

    fn directory_entry(&self,directory:Directory)->Entry {
        let Directory::Floor=directory;
        Entry {kind:"directory",eyebrow:"World guide".into(),title:"Floor guide".into(),tip:String::new(),body:self.floor_directory(),attrs:" data-size=\"wide\"".into()}
    }

    fn floor_directory(&self)->String {
        let content=&self.saved.content;
        let monsters:Vec<_>=content.monsters.iter().filter(|monster|self.reached_monster(monster.id)).collect();
        let mut bestiary:BTreeMap<Option<u8>,Vec<String>>=BTreeMap::new();
        for monster in &monsters {
            let floor=content.floors.iter().find(|floor|floor.monsters.contains(&monster.id)).map(|floor|floor.number);
            bestiary.entry(floor).or_default().push(format!("<li>{}<small>Level {}</small></li>",self.mention(Ref::Monster(monster.id)),monster.level));
        }
        let places:Vec<_>=content.locations.iter().filter(|place|self.reached_location(place.id)).collect();
        let mut place_rows:BTreeMap<Option<u8>,Vec<String>>=BTreeMap::new();
        for place in &places {
            place_rows.entry(super::floors::of_location(content,place.id).map(|floor|floor.number)).or_default().push(format!("<li>{}</li>",self.mention(Ref::Location(place.id))));
        }
        let bosses:Vec<_>=content.bosses.iter().filter(|boss|self.reached_boss(boss.id)).collect();
        let boss_count=bosses.len();
        let fallen=super::floors::clears(&self.saved.world,content);
        let mut boss_rows:BTreeMap<Option<u8>,Vec<String>>=BTreeMap::new();
        for boss in bosses {
            let floor=super::floors::of_boss(content,boss.id).map(|floor|floor.number);
            let status=fallen.iter().find(|clear|clear.boss==boss.id).map_or_else(||"standing".to_owned(),|clear|format!("fell day {}",clear.time.day()));
            let note=if content.floors.len()>1 {floor.map_or_else(||status.clone(),|floor|format!("Floor {floor} · {status}"))} else {status};
            boss_rows.entry(floor).or_default().push(format!("<li>{}<small>{}</small></li>",self.mention(Ref::Boss(boss.id)),escape(&note)));
        }
        format!("<div class=\"floor-guide\"><p class=\"lede\">All four columns show what this history tab has reached; earlier floors remain included.</p><div class=\"floor-guide-grid\"><section class=\"floor-guide-column floor-guide-player-column\"><h3>Players <span class=\"sidebar-count\">{}</span></h3>{}</section><section class=\"floor-guide-column\"><h3>Bestiary <span class=\"sidebar-count\">{}</span></h3>{}</section><section class=\"floor-guide-column\"><h3>Places <span class=\"sidebar-count\">{}</span></h3>{}</section><section class=\"floor-guide-column\"><h3>Floor bosses <span class=\"sidebar-count\">{}</span></h3>{}</section></div></div>",self.saved.world.players.len(),self.players_directory(),monsters.len(),directory_floor_groups(bestiary,"Other creatures"),places.len(),directory_floor_groups(place_rows,"Other places"),boss_count,directory_floor_groups(boss_rows,"Other bosses"))
    }

    fn players_directory(&self)->String {
        struct Metric {key:String,title:String,ranked_by:String,ranks:Vec<usize>,scores:Vec<String>,field_title:Option<String>}
        let players=self.saved.world.players.len();
        let fields=self.fields();
        let moment=self.field_progression.get(self.progression_index);
        let xp_field=fields.iter().position(|field|field.title=="Fighting");
        let xp_ranks=xp_field.and_then(|index|moment.map(|moment|moment.field_ranks[index].clone()))
            .unwrap_or_else(||moment.map_or_else(||self.standings.players.iter().map(|standing|standing.rank).collect(),|moment|moment.xp_ranks.clone()));
        let xp_scores:Vec<_>=self.standings.players.iter().map(|standing|format!("{} XP",super::grouped(standing.xp))).collect();
        let mut metrics=vec![Metric {key:"xp".into(),title:"Fighting".into(),ranked_by:fields.iter().find(|field|field.title=="Fighting").map_or_else(||"experience earned, as the standings are".into(),|field|field.ranked_by.clone()),ranks:xp_ranks,scores:xp_scores,field_title:Some("Fighting".into())}];
        for (index,field) in fields.iter().enumerate().filter(|(_,field)|field.title!="Fighting") {
            let ranks=moment.map_or_else(||{
                let mut ranks=vec![players+1;players];
                for (place,placing) in field.placings.iter().enumerate() {ranks[placing.player.index()]=place+1;}
                ranks
            },|moment|moment.field_ranks[index].clone());
            let mut scores=vec!["No recorded work".to_owned();players];
            for placing in &field.placings {scores[placing.player.index()]=placing.figures.iter().map(|figure|figure.text.as_str()).collect::<Vec<_>>().join(" · ");}
            metrics.push(Metric {key:format!("f{index}"),title:field.title.clone(),ranked_by:field.ranked_by.clone(),ranks,scores,field_title:Some(field.title.clone())});
        }
        let options=metrics.iter().map(|metric|format!("<option value=\"{}\" data-ranked-by=\"{}\">{}</option>",metric.key,escape(&metric.ranked_by),escape(&metric.title))).collect::<String>();
        let moments:Vec<_>=self.field_progression.iter().take(self.progression_index+1).collect();
        let labels=if moments.is_empty() {"[]".into()} else {format!("[{}]",moments.iter().map(|moment|format!("\"{}\"",moment.label)).collect::<Vec<_>>().join(","))};
        let mut out=format!("<div class=\"player-directory\" data-player-count=\"{players}\" data-moments=\"{}\"><div class=\"directory-controls\"><label>Rank by <select class=\"directory-sort\" aria-label=\"Rank players by\">{options}</select></label><label>Find a player <input class=\"directory-search\" type=\"search\" placeholder=\"Name\" aria-label=\"Find a player by name\"></label><span class=\"directory-results\">{players} players</span></div><article class=\"field directory-field\"><h3 class=\"directory-field-title\">{}</h3><p class=\"field-by directory-field-by\">Ranked by {}</p><ol class=\"directory-player-list\">",escape(&labels),escape(&metrics[0].title),escape(&metrics[0].ranked_by));
        for id in &self.standings.order {
            let player=&self.saved.world.players[id.index()];
            let standing=self.standings.players[id.index()];
            if standing.rank<=FEATURED_DIRECTORY {self.featured.borrow_mut()[id.index()]=true;}
            let progress=metrics.iter().map(|metric|{
                let ranks=moments.iter().map(|moment|{
                    if metric.key=="xp" {moment.xp_ranks[id.index()]} else {
                        metric.field_title.as_deref().and_then(|title|moment.fields.iter().position(|field|field.title==title).map(|index|moment.field_ranks[index][id.index()])).unwrap_or(players+1)
                    }
                }).map(|rank|rank.to_string()).collect::<Vec<_>>().join(",");
                format!("\"{}\":[{ranks}]",metric.key)
            }).collect::<Vec<_>>().join(",");
            write!(out,"<li class=\"leaderboard-row directory-player\" data-player-id=\"{}\" data-progress=\"{}\"",id.0,escape(&format!("{{{progress}}}"))).expect("string write");
            for metric in &metrics {
                write!(out," data-rank-{}=\"{}\" data-score-{}=\"{}\"",metric.key,metric.ranks[id.index()],metric.key,escape(&metric.scores[id.index()])).expect("string write");
            }
            out.push('>');
            // The entry is tab-specific, so unlike a shared biography these player links carry their standing.
            let link=self.mention(Ref::Player(*id));
            let rank=metrics[0].ranks[id.index()];
            let score=escape(&metrics[0].scores[id.index()]);
            let graph=if moments.len()==1 {self.life_spark(*id)} else {
                let graph_ranks:Vec<_>=if moments.is_empty() {vec![rank]} else {moments.iter().map(|moment|moment.xp_ranks[id.index()]).collect()};
                rank_graph(&graph_ranks,players)
            };
            write!(out,"<span class=\"field-rank directory-rank\">{}</span><div class=\"field-person directory-person\">{link}<small class=\"directory-score\">{score}</small><small>{} {} · {} {}</small>{graph}</div></li>",if rank<=players {rank.to_string()} else {"—".into()},super::grouped(standing.xp),self.mention_as(Word::Xp,"XP"),self.mention_as(Word::Level,"Level"),player.body.level).expect("string write");
        }
        out.push_str("</ol></article></div>");
        out
    }

    /// The creatures that can be met at a place, in the order its encounter table lists them.
    fn creatures_at(&self,place:&a2_content::LocationDef)->Vec<MonsterId> {
        let mut found=Vec::new();
        if let Some(table)=place.encounter_table {
            for group in &self.saved.content.encounter_tables[table.index()].groups {if !found.contains(&group.monster) {found.push(group.monster);}}
        }
        found
    }
    /// A floor boss: where it waits, what each stretch of the fight brings, and what beating it wins.
    fn boss_sheet(&self,id:BossId)->Entry {
        let saved=self.saved;let boss=&saved.content.bosses[id.index()];
        let mirrored=saved.world.links.bosses.get(id.index()).copied().flatten().and_then(|index|saved.battle.bridge.as_ref()?.bosses.get(usize::from(index)));
        let mut facts=Facts::default().add("Lair",self.mention(Ref::Location(boss.location))).add(self.mention_as(Word::AdvisedPower,"Advised power"),boss.recommended_power)
            .add("Guard",self.mention(Ref::Monster(boss.sentinel))).add(self.mention_as(Word::LastBlow,"Reward"),self.mention(Ref::Kind(boss.reward)));
        if let Some(mirrored)=mirrored {facts=facts.add("In a fight",self.mention(Rule::Species(mirrored.species)));}
        let mut body=facts.html("");
        write!(body,"<h3>{}</h3><ol class=\"phases\">",self.mention_as(Word::Phase,"Phases")).expect("string write");
        for (index,phase) in boss.phases.iter().enumerate() {
            let mut said=Prose::new(if index==0 {"From the start".to_owned()} else {format!("Below {} of its strength",scales::percent(i64::from(phase.below_hp.get())))}).say(": the ").then(self.the(Term::Pattern(phase.pattern))).say(" pattern");
            if let Some(fought)=mirrored.and_then(|mirrored|mirrored.phases.get(index)) {
                said=said.say(", fought by the ").then(self.the(Term::Doctrine(fought.doctrine))).say(" doctrine");
                if fought.adds>0 {said=said.say(if fought.adds_per==0 {format!("; {} of its guard arrive",fought.adds)} else {format!("; {} of its guard arrive for every {} who came against it",fought.adds,fought.adds_per)});}
                if let Some(status)=fought.status {said=said.say("; it becomes ").then(self.the(Rule::Status(status)));}
            }
            write!(body,"<li>{}.</li>",self.prose(&said)).expect("string write");
        }
        body.push_str("</ol>");
        // With one floor "the floor boss" says which; with more, the floor is named.
        let eyebrow=match a2_analysis::floors::of_boss(&saved.content,id) {Some(floor) if saved.content.floors.len()>1=>format!("Floor {} boss",floor.number),_=>"Floor boss".into()};
        Entry {kind:"boss",eyebrow,title:self.label(Ref::Boss(id)),tip:format!("{} phases · advised power {}",boss.phases.len(),boss.recommended_power),body,attrs:String::new()}
    }
    /// A kind of creature: what it is, where it is met and what it may leave behind.
    fn monster_sheet(&self,id:MonsterId)->Entry {
        let saved=self.saved;let monster=&saved.content.monsters[id.index()];
        let haunts:Vec<String>=saved.content.locations.iter().filter(|place|self.reached_location(place.id)&&self.creatures_at(place).contains(&id)).map(|place|self.mention(Ref::Location(place.id))).collect();
        let guarded:Vec<String>=saved.content.bosses.iter().filter(|boss|self.reached_boss(boss.id)&&boss.sentinel==id).map(|boss|self.mention(Ref::Boss(boss.id))).collect();
        let drops:Vec<String>=monster.drops.iter().map(|drop|format!("{}{} · {}",self.mention(Ref::Kind(drop.item)),if drop.quantity>1 {format!(" ×{}",drop.quantity)} else {String::new()},scales::percent(i64::from(drop.chance.get())))).collect();
        let mut facts=Facts::default().add(self.mention_as(Word::Level,"Level"),monster.level)
            .add(self.mention_as(Word::Col,"Col"),format!("{}–{}",monster.col_min,monster.col_max));
        if let Some(species)=saved.world.links.monsters.get(id.index()).copied().flatten() {facts=facts.add("In a fight",self.mention(Rule::Species(species)));}
        if !haunts.is_empty() {facts=facts.add("Met in",haunts.join(" · "));}
        if !guarded.is_empty() {facts=facts.add("Summoned by",guarded.join(" · "));}
        if !drops.is_empty() {facts=facts.add(self.mention_as(Word::Drops,"Drops"),drops.join("<br>"));}
        if let Some(lore)=saved.codex.creature(id) {
            use a2_content::codex::Eaten;
            facts=facts.described_as(escape(&lore.says));
            if let Some(sign)=&lore.sign {facts=facts.add("Sign",escape(sign));}
            let eats:Vec<String>=lore.eats.iter().map(|eaten|match *eaten {
                Eaten::Creature(prey)=>self.mention(Ref::Monster(prey)),
                Eaten::Item(item)=>self.mention(Ref::Kind(item)),
                Eaten::Fodder(at)=>escape(&saved.codex.lore.fodder[usize::from(at)].name),
            }).collect();
            if !eats.is_empty() {facts=facts.add("Eats",eats.join(" · "));}
            if lore.eats_nothing {facts=facts.add("Eats","nothing");}
        }
        let eaters:Vec<String>=saved.codex.eaters(a2_content::codex::Eaten::Creature(id)).map(|eater|self.mention(Ref::Monster(eater))).collect();
        if !eaters.is_empty() {facts=facts.add("Eaten by",eaters.join(" · "));}
        Entry {kind:"monster",eyebrow:"Creature".into(),title:self.label(Ref::Monster(id)),tip:format!("Level {}",monster.level),body:facts.html("wide"),attrs:self.icon_attr(saved.codex.creature_icon(id))}
    }
    pub(super) fn fight(&self,id:FightId)->&'a FightRecord {
        self.saved.world.fights.iter().find(|fight|fight.id==id).expect("a mentioned fight is kept")
    }

    /// Who a player is in one line: whether they live, how far they came and as what.
    pub(super) fn life_line(&self,player:&a2_sim::state::Player)->Prose {
        let career=match &player.mind.career {Some(held)=>self.the(Term::Career(*held)),None=>Prose::new("no settled profession")};
        match player.life {
            Life::Alive=>Prose::new("Alive · ").name(Word::Level,"level").say(format!(" {} · ",player.body.level)).then(career),
            Life::Dead {at,..}=>Prose::default().name(Ref::Death(player.id),format!("Died day {}",at.day())).say(" · ").then(career),
        }
    }

    fn item_sheet(&self,id:ItemKindId,instance:Option<ItemId>)->Entry {
        let saved=self.saved;let item=&saved.content.items[id.index()];let links=&saved.world.links;
        // The kind line already says the rarity and the class.
        let mut facts=Facts::default();
        if let Some(text)=saved.codex.item(id) {facts=facts.described_as(escape(text));}
        facts=match item.kind {
            a2_content::ItemKind::Weapon=>facts.add(self.mention_as(Word::Attack,"Attack"),item.attack).add(self.mention_as(Word::Upgrade,"Per plus"),format!("+{}",item.per_plus)).add(self.mention_as(Word::Upgrade,"Max plus"),format!("+{}",item.max_plus)),
            a2_content::ItemKind::Armor=>facts.add(self.mention_as(Word::Defense,"Defense"),item.defense),
            _=>facts,
        };
        // What a thing of the shelf is for, in the numbers its rules run on.
        if let Some(remedy)=saved.content.remedy(id) {
            let (rules,places)=(&saved.content.apothecary,&saved.content.household.places);
            facts=facts.add("Kind",remedy.kind.name().replace('-'," "));
            if remedy.potency!=1000 {facts=facts.add("Potency",format!("{}% of the usual for its kind",remedy.potency/10));}
            let mut outside=Vec::new();
            if remedy.heals>0 {outside.push(format!("+{} {}",remedy.heals,self.mention_as(Word::Health,"HP")));}
            if remedy.eases>0 {outside.push(format!("-{} stress",remedy.eases));}
            if let Some(condition)=remedy.condition {let def=&saved.content.conditions[condition.index()];outside.push(format!("{} for {} minutes",def.title.to_lowercase(),def.lasts_minutes));}
            if remedy.kind==a2_content::RemedyKind::Poultice {outside.push("sets one unset wound, as a healer would".to_owned());}
            if remedy.kind.sickens() && let Some(sick)=rules.draught_sick {outside.push(format!("draught-sick for {} minutes, when another draught restores only {}%",saved.content.conditions[sick.index()].lasts_minutes,rules.sick_share/10));}
            facts=facts.add("Outside a fight",if outside.is_empty() {"no effect".to_owned()} else {outside.join("; ")});
            facts=facts.add("Per grade",format!("±{}% effect for each grade above or below plain",rules.per_grade/10));
            facts=facts.add("Carried",format!("{} per pack place{}",places.remedy,if remedy.kind.fought_with() {format!("; {} per belt place in a fight, of {} places",places.remedy,rules.belt_places)} else {"; not on a belt".to_owned()}));
        }
        if let Some(instance) = instance {
            let held=&saved.world.items[instance.index()];
            // What does not wear has no durability to tell.
            if item.durability>0 {facts=facts.add(self.mention_as(Word::Durability,"Durability"),format!("{} / {}",held.durability,item.durability));}
        }
        // What the piece is once a fight begins: the rules know it by another definition.
        if let Some(equipment)=links.equipment.get(id.index()).copied().flatten() {facts=facts.add("In a fight",self.mention(Rule::Equipment(equipment)));}
        if let Some(draught)=links.consumables.get(id.index()).copied().flatten() {
            // What it does when used, said here so the reader need not open the fight's own entry.
            let used=&saved.battle.abilities[saved.battle.items[draught.index()].ability.index()];
            let does=self.prose(&self.effects(&used.effects));
            facts=facts.add("In a fight",if does.is_empty() {self.mention(Term::Consumable(draught))} else {format!("{does} ({})",self.mention(Term::Consumable(draught)))});
        }
        if let Some(made)=links.prosthetics.get(id.index()).copied().flatten() {facts=facts.add("In a fight",self.mention(Rule::Prosthetic(made)));}
        let col=self.mention(Word::Col);
        if item.buy_price>0 {facts=facts.add(self.mention_as(Word::Vendor,"Vendor"),format!("Buys at {} · sells at {} {col}",item.buy_price,item.sell_price));}
        let class=format!("{} {}",proper_name(rarity_name(item.rarity)),class_name(item.kind));
        let mut preview=Vec::new();
        if let Some(instance)=instance {
            if item.durability>0 {preview.push(format!("Durability {} / {}",saved.world.items[instance.index()].durability,item.durability));}
        } else if matches!(item.kind,a2_content::ItemKind::Weapon|a2_content::ItemKind::Armor) {
            preview.push(format!("Durability {}",item.durability));
        }
        match item.kind {
            a2_content::ItemKind::Weapon=>{
                let plus=instance.map_or(0,|instance|saved.world.items[instance.index()].plus);
                let durability=instance.map_or(item.durability,|instance|saved.world.items[instance.index()].durability);
                let attack=u32::from(item.attack)+u32::from(item.per_plus)*u32::from(plus);
                let attack=if durability==0 {attack/2}else{attack};
                preview.push(format!("Attack {attack}"));
                preview.push(format!("+{} per upgrade · maximum +{}",item.per_plus,item.max_plus));
                if let Some(kind)=item.weapon_type {preview.push(format!("Type {}",saved.content.weapon_types[kind.index()].title));}
            },
            a2_content::ItemKind::Armor=>preview.push(format!("Defense {}",item.defense)),
            a2_content::ItemKind::Consumable=>if let Some(remedy)=saved.content.remedy(id) {preview.push(remedy.kind.name().replace('-'," "));},
            _=>{},
        }
        if item.buy_price>0 {preview.push(format!("Buy {} · sell {} col",item.buy_price,item.sell_price));}
        if instance.is_none() {let followed=self.lots_of_kind(id);if !followed.is_empty() {facts=facts.add("Followed",followed);}}
        // A thing of note opens on its story in a line and closes on the whole of it.
        let story=instance.and_then(|instance|self.thing_story(instance));
        if let Some(instance)=instance {
            let held=&saved.world.items[instance.index()];
            if held.grade>0 {facts=facts.add("Grade",format!("{} · {}",scales::numeral(held.grade),self.grade(id,held.grade)));}
            if let Some(mended)=held.mended {facts=facts.add("Mended",format!("{}, last on day {} by {}",if mended.count==1 {"once".to_owned()} else {format!("{} times",mended.count)},mended.time.day(),mended.by.map_or_else(||"a shop".to_owned(),|by|self.mention(Ref::Player(by)))));}
        }
        let mut body=facts.html("wide");
        // A tooltip opens on how the piece stands and closes on where it has been.
        if let Some((lede,told,summary))=story {body=format!("{lede}{body}{told}");preview.push(summary);}
        let tip=preview.join(" · ");
        Entry {kind:"item",eyebrow:class,title:instance.map(|instance|gear_name(saved,instance)).unwrap_or_else(||proper_name(&item.name)),tip,body,attrs:format!(" data-rarity=\"{}\"{}",rarity_name(item.rarity),self.icon_attr(saved.codex.item_icon(id)))}
    }
}

fn directory_floor_groups(floors:BTreeMap<Option<u8>,Vec<String>>,other:&str)->String {
    let mut out=String::new();
    for (floor,rows) in floors {
        let title=floor.map_or_else(||escape(other),|floor|format!("Floor {floor}"));
        write!(out,"<section class=\"directory-floor\"><h3>{title}</h3><ul class=\"directory-entities\">{}</ul></section>",rows.join(" ")).expect("string write");
    }
    out
}

fn entity_kind(target:Ref)->&'static str {
    match target {Ref::Directory(_)=>"directory",Ref::Player(_)=>"player",Ref::Location(_)=>"location",Ref::Boss(_)=>"boss",Ref::Monster(_)=>"monster",Ref::Kind(_)|Ref::Gear(_)|Ref::Lot(_)=>"item",Ref::Fight(_)=>"battle",Ref::Term(_)=>"term",Ref::Work(_)=>"work",Ref::Group(_)|Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)=>"group",Ref::Why(_)=>"why",Ref::Death(_)=>"death",Ref::Fact(_)=>"fact",Ref::Expedition(_)=>"expedition",Ref::Craft(..)=>"record"}
}

/// Podium styling hooks: the top ten carry their rank and the top three a medal.
pub(super) fn rank_attrs(rank:usize)->String {
    let medal=match rank {1=>" data-medal=\"gold\"",2=>" data-medal=\"silver\"",3=>" data-medal=\"bronze\"",_=>""};
    if rank<=10 {format!(" data-rank=\"{rank}\"{medal}")} else {String::new()}
}

pub(super) fn level_band(place:&a2_content::LocationDef)->String {
    if place.level_max>0 {format!("Levels {}–{}",place.level_min,place.level_max)} else {"No level band".into()}
}
