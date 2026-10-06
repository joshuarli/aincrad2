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
use std::fmt::{Display,Write};
use std::ops::Range;
use a2_analysis::{biography::BiographyIndex,character,history,scales};
use a2_analysis::told::{Entity,Mentioned,Rule};
use a2_base::fixed::mul_div;
use a2_base::ids::{BossId,EventId,ExpeditionId,FightId,ItemId,ItemKindId,LocationId,LotId,MonsterId,PlayerId};
use a2_content::runtime::ScaleName;
use a2_sim::bridge::FightRecord;
use a2_sim::state::Life;
use super::codex::{class_name,NamedTerms,Term,Word};
use super::{escape,gear_name,grouped,proper_name,rarity_name,Standings};
use crate::storage::SavedRun;

/// Everything the report can open.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Ref {Player(PlayerId),Location(LocationId),Boss(BossId),Monster(MonsterId),Kind(ItemKindId),Gear(ItemId),Fight(FightId),Term(Term),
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
    Expedition(ExpeditionId)}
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
            Self::Player(id)=>format!("p{}",id.0),Self::Location(id)=>format!("l{}",id.0),Self::Boss(id)=>format!("b{}",id.0),Self::Monster(id)=>format!("m{}",id.0),
            Self::Kind(id)=>format!("k{}",id.0),Self::Gear(id)=>format!("g{}",id.0),Self::Fight(id)=>format!("e{}",id.0),Self::Term(term)=>term.key(),
            Self::Work(id)=>format!("w{}",id.0),Self::Lot(id)=>format!("s{}",id.0),Self::Expedition(id)=>format!("x{}",id.0),
            Self::Company(id)=>format!("c{}",id.0),Self::Household(id)=>format!("h{}",id.0),Self::Raid(id)=>format!("r{}",id.0),
            Self::Why(id)=>format!("y{}",id.0),Self::Death(id)=>format!("d{}",id.0),
            Self::Fact(key)=>format!("f{}x{}x{}",key.kind.0,key.a,key.b),
        }
    }
}

/// Recorded fights reachable from chronicle events: boss attempts first, then kept
/// encounters, each by its place in the run. Event IDs are durable references; their
/// values need not be chronicle slots.
pub(super) struct BattleIndex {by_event:BTreeMap<EventId,Vec<usize>>,targets:Vec<Ref>}
impl BattleIndex {
    pub(super) fn new(saved:&SavedRun)->Self {
        let mut by_event=BTreeMap::<EventId,Vec<usize>>::new();
        let recorded=saved.world.fights.iter().map(|fight|(Ref::Fight(fight.id),&fight.events));
        let mut targets=Vec::new();
        for (index,(target,events)) in recorded.enumerate() {
            targets.push(target);
            for event in events {by_event.entry(*event).or_default().push(index);}
        }
        Self {by_event,targets}
    }
    fn fights(&self,evidence:&[EventId])->BTreeSet<usize> {
        evidence.iter().filter_map(|event|self.by_event.get(event)).flatten().copied().collect()
    }
}

/// Entries by key: those asked for and not yet written, and those written.
#[derive(Default)]
struct Library {known:BTreeSet<String>,queued:VecDeque<Ref>,sheets:BTreeMap<String,Template>}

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
    /// Who did most at each kind of work, ranked the first time it is asked for.
    pub(super) fields:OnceCell<Vec<a2_analysis::fields::Field>>,
    /// What was made, sold, earned and spent, added up the first time it is asked for.
    pub(super) economy:OnceCell<a2_analysis::economy::Economy>,
    /// What each place held, and where everyone was week by week, counted the first time a place or a map is drawn.
    pub(super) places:OnceCell<Vec<a2_analysis::places::PlaceFigures>>,pub(super) traffic:OnceCell<Vec<Vec<u64>>>,
    /// How every fact of note travelled, read the first time one is asked for.
    pub(super) travels:OnceCell<Vec<a2_analysis::knowledge::Travel>>,
    /// The decisions kept beside the run, by whose they were.
    pub(super) decisions:a2_analysis::why::Decisions,
    /// What passed between every two people, and the groups they formed, gathered the first time either is asked for.
    pub(super) ties:OnceCell<a2_analysis::ties::Ties>,pub(super) groups:OnceCell<super::ties::Groups>,
    /// The run's days and where each life was spent, read the first time either is drawn.
    pub(super) timeline:OnceCell<a2_analysis::timeline::WorldTimeline>,pub(super) stays:OnceCell<Vec<Vec<a2_analysis::timeline::Stay>>>,
}
impl<'a> Ctx<'a> {
    pub(super) fn new(saved:&'a SavedRun,standings:Standings,biographies:BiographyIndex)->Self {
        Self {saved,standings,biographies,decisions:a2_analysis::why::Decisions::new(saved.world.players.len(),&saved.decisions),battles:BattleIndex::new(saved),works:super::works::WorkIndex::new(saved),things:a2_analysis::things::Things::new(&saved.world,&saved.content),noted:OnceCell::new(),library:RefCell::default(),names:OnceCell::new(),writing:Cell::new(None),moment:Moment::End,reached:None,shared:false,fields:OnceCell::new(),economy:OnceCell::new(),timeline:OnceCell::new(),stays:OnceCell::new(),ties:OnceCell::new(),groups:OnceCell::new(),travels:OnceCell::new(),places:OnceCell::new(),traffic:OnceCell::new()}
    }
    /// The same history as one tab of a page: standing at `moment`, having reached no floor
    /// above `reached`, and `shared` when the page has other tabs.
    pub(super) fn standing(mut self,moment:Moment,reached:Option<u8>,shared:bool)->Self {self.moment=moment;self.reached=reached;self.shared=shared;self}
    /// Whether something the pack places on a floor is on one this history has reached.
    /// What belongs to no floor is everywhere.
    fn within(&self,floor:Option<&a2_content::FloorDef>)->bool {floor.zip(self.reached).is_none_or(|(floor,reached)|floor.number<=reached)}
    pub(super) fn reached_location(&self,id:LocationId)->bool {self.within(a2_analysis::floors::of_location(&self.saved.content,id))}
    pub(super) fn reached_monster(&self,id:MonsterId)->bool {self.within(self.saved.content.floors.iter().find(|floor|floor.monsters.contains(&id)))}
    pub(super) fn reached_boss(&self,id:BossId)->bool {self.within(a2_analysis::floors::of_boss(&self.saved.content,id))}

    /// The inline link for something, under its own name; its entry joins the library the
    /// first time it is mentioned.
    pub(super) fn mention(&self,target:impl Into<Ref>)->String {self.link(target.into(),None,None)}
    /// The link under the words a passage uses ("the hill wolf", "Ren", "strength"), which
    /// need not be the thing's own name. It opens the same entry as every other mention.
    pub(super) fn mention_as(&self,target:impl Into<Ref>,label:&str)->String {self.link(target.into(),Some(label),None)}
    /// Someone's figure said in the scale's words, as a mention of the scale. The figure
    /// itself rides behind the words as a note for whoever hovers: `subject` is whose it is.
    pub(super) fn reading(&self,reading:scales::Reading<'_>,subject:&str)->String {
        self.link(Ref::Term(Term::Scale(reading.scale().def.id)),Some(&reading.short()),Some(&reading.explain(subject)))
    }
    /// The key of something a drawing's mark opens; its entry joins the library as a mention's does.
    pub(super) fn key(&self,target:Ref)->String {
        let key=target.key();
        let mut library=self.library.borrow_mut();
        if library.known.insert(key.clone()) {library.queued.push_back(target);}
        key
    }
    /// The kept fight a chronicle event belongs to, where the run kept one.
    pub(super) fn fight_of(&self,event:EventId)->Option<Ref> {self.battles.fights(&[event]).into_iter().next().map(|index|self.battles.targets[index])}
    /// `note` is said under the entry's own words in this one mention's tooltip.
    fn link(&self,target:Ref,label:Option<&str>,note:Option<&str>)->String {
        let key=self.key(target);
        let label=escape(&label.map_or_else(||self.label(target),str::to_owned));
        match target {
            // Where someone stands changes from one tab to the next. A mention in the page says it;
            // in a page of several tabs a mention inside an entry leaves it to the page's script,
            // which reads it from the tab's own leaderboard, so that an entry otherwise the same
            // in two tabs is stored once.
            Ref::Player(_) if self.shared&&self.writing.get().is_some()=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"player\">{label}</a>"),
            Ref::Player(id)=>{
                let standing=self.standings.players[id.index()];
                format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"player\" data-tier=\"{}\"{}>{label}</a>",standing.strength,rank_attrs(standing.rank))
            },
            Ref::Kind(_)|Ref::Gear(_)|Ref::Lot(_)=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"item\" data-rarity=\"{}\">{label}</a>",rarity_name(self.item_of(target).rarity)),
            Ref::Location(_)|Ref::Boss(_)|Ref::Monster(_)|Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)|Ref::Fact(_)=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"{}\">{label}</a>",entity_kind(target)),
            Ref::Fight(id)=>format!("<a class=\"chip\" data-ref=\"{key}\" data-kind=\"battle\" data-result=\"{}\">{label}</a>",super::fight::result_name(self.fight(id).result).1),
            // A why is a small word after what it explains; a death reads as a link in its sentence.
            Ref::Why(_)=>format!("<a class=\"why\" data-ref=\"{key}\" data-kind=\"why\">{label}</a>"),
            Ref::Death(_)=>format!("<a class=\"ref\" data-ref=\"{key}\" data-kind=\"death\">{label}</a>"),
            Ref::Work(id)=>format!("<a class=\"chip work\" data-ref=\"{key}\" data-kind=\"work\" data-field=\"{}\">{label}</a>",self.work_field(id)),
            Ref::Expedition(id)=>format!("<a class=\"chip outing\" data-ref=\"{key}\" data-kind=\"expedition\" data-result=\"{}\">{label}</a>",self.expedition_result(id)),
            // A term is mentioned far more often than anything else, so its link carries the
            // key and little more: the key's first word is what the stylesheet tints it by.
            // A technique also says where it stands, so that a skill does not read like a plain cut.
            Ref::Term(term)=>format!("<a data-term=\"{key}\"{}{}{}>{label}</a>",self.standing_attr(term),self.status_attr(term),note.map_or(String::new(),|note|format!(" data-note=\"{}\"",escape(note)))),
        }
    }
    /// A status keeps its authored name as a presentation hook; its numeric key changes with pack order.
    fn status_attr(&self,term:Term)->String {
        match term {
            Term::Rule(Rule::Status(status))=>format!(" data-status=\"{}\"",escape(&self.saved.battle.statuses[status.index()].name)),
            _=>String::new(),
        }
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
            Ref::Player(id)=>history::player_name(&saved.world,&saved.content,id).to_owned(),
            Ref::Location(id)=>proper_name(&saved.content.locations[id.index()].name),
            Ref::Boss(id)=>proper_name(&saved.content.bosses[id.index()].name),
            Ref::Monster(id)=>proper_name(&saved.content.monsters[id.index()].name),
            Ref::Kind(id)=>proper_name(&saved.content.items[id.index()].name),
            Ref::Gear(id)=>gear_name(saved,id),
            Ref::Fight(id)=>{let fight=self.fight(id);format!("{} · {}",super::fight::label(saved,fight),super::fight::result_name(fight.result).0)},
            Ref::Term(term)=>self.term_label(term),
            Ref::Work(id)=>self.work_label(id),
            Ref::Lot(id)=>self.lot_label(id),
            Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)=>self.group_label(target),
            Ref::Why(_)|Ref::Death(_)=>self.why_label(target),
            Ref::Fact(key)=>self.fact_name(key),
            Ref::Expedition(id)=>self.expedition_label(id),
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
            Ref::Company(id)=>self.company_sheet(id),
            Ref::Household(id)=>self.household_sheet(id),
            Ref::Raid(id)=>self.raid_sheet(id),
            Ref::Why(id)=>self.why_sheet(id),
            Ref::Death(id)=>self.death_sheet(id),
            Ref::Fact(key)=>self.fact_sheet(key),
            Ref::Expedition(id)=>self.expedition_sheet(id),
        }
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
        Entry {kind:"monster",eyebrow:"Creature".into(),title:self.label(Ref::Monster(id)),tip:format!("Level {}",monster.level),body:facts.html("wide"),attrs:String::new()}
    }
    pub(super) fn fight(&self,id:FightId)->&'a FightRecord {
        self.saved.world.fights.iter().find(|fight|fight.id==id).expect("a mentioned fight is kept")
    }

    /// Who a player is in one line: whether they live, how far they came and as what.
    fn life_line(&self,player:&a2_sim::state::Player)->Prose {
        let career=match &player.mind.career {Some(held)=>self.the(Term::Career(*held)),None=>Prose::new("no settled profession")};
        match player.life {
            Life::Alive=>Prose::new("Alive · ").name(Word::Level,"level").say(format!(" {} · ",player.body.level)).then(career),
            Life::Dead {at,..}=>Prose::default().name(Ref::Death(player.id),format!("Died day {}",at.day())).say(" · ").then(career),
        }
    }

    fn player_sheet(&self,id:PlayerId)->Entry {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let standing=self.standings.players[id.index()];
        let known=a2_analysis::ties::acquaintances(&saved.world,id);
        let col=|amount:u32|format!("{amount} {}",self.mention(Word::Col));
        let name=history::player_name(&saved.world,&saved.content,id);
        let read=|scale:ScaleName,value:i32,of:&str|self.reading(self.scale(scale).read(value),&format!("{name}{of}"));
        let mut facts=Facts::default().add(self.mention_as(Word::Rank,"Server rank"),format!("#{}",standing.rank)).add(self.mention_as(Word::Xp,"Total XP"),grouped(standing.xp));
        facts=match player.life {
            // How the body and nerves stand is said of the living only, and in words: the figures are behind them.
            Life::Alive=>facts.add("Wallet",col(player.wallet)).add("Location",self.mention(Ref::Location(player.body.location))).add("Knows",format!("{known} players"))
                .add(self.mention_as(Word::Health,"Health"),read(ScaleName::HealthBetweenFights,i32::try_from(mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max.max(1)))).expect("a share fits"),""))
                .add("Fatigue",read(ScaleName::Fatigue,i32::from(player.body.fatigue),"")).add("Stress",read(ScaleName::Stress,i32::from(player.stress),"")),
            Life::Dead {..}=>facts.add("Held",col(player.wallet)).add("Knew",format!("{known} players")),
        };
        // What takes a line to say gets a row of its own under the short facts.
        let mut held_facts=Facts::default();
        let skills:Vec<String>=player.slots.iter().flatten().map(|skill|format!("{} {}",self.mention(Term::Skill(*skill)),read(ScaleName::SkillProficiency,player.proficiency.get(skill).map_or(0,|held|i32::from(held.get())),""))).collect();
        if !skills.is_empty() {held_facts=held_facts.add(self.mention_as(Word::SkillSlot,"Skills"),skills.join(" · "));}
        // What is being carried for now, with its grade where it has one and how long it still runs.
        if player.is_alive()&&!player.conditions.is_empty() {
            let carried:Vec<String>=player.conditions.iter().map(|held|{
                let def=&saved.content.conditions[held.kind.index()];
                format!("{}{} <span class=\"meta\">({})</span>",self.mention(Term::Condition(held.kind)),if def.graded {format!(" {}",scales::numeral(held.grade))} else {String::new()},scales::time_left(held.until.0.saturating_sub(saved.world.time.0)))
            }).collect();
            held_facts=held_facts.add("Conditions",carried.join(" · "));
        }
        if !player.habits.is_empty() {
            held_facts=held_facts.add("Habits",player.habits.iter().map(|known|format!("{} {}",self.mention(Term::Habit(known.kind)),read(ScaleName::Habit,i32::from(known.level),&format!("'s {}",self.term_label(Term::Habit(known.kind)).to_lowercase())))).collect::<Vec<_>>().join(" · "));
        }
        // Of everyone they know: how many they could say where they last saw, what they do, and that they are dead.
        if !player.relations.is_empty() {
            let (seen,trades,dead)=(player.relations.iter().filter(|edge|edge.seen.is_some()).count(),player.relations.iter().filter(|edge|edge.occupation.is_some()).count(),player.relations.iter().filter(|edge|edge.dead).count());
            held_facts=held_facts.add("Knows of people",format!("{} known · where {seen} were last seen · what {trades} do · {dead} dead",player.relations.len()));
            // And of the three they know best, what that is. How they stand toward each is told with the people who mattered to them.
            let mut best:Vec<&a2_sim::state::Relationship>=player.relations.iter().filter(|edge|edge.familiarity.get()>0&&(edge.seen.is_some()||edge.occupation.is_some()||edge.dead)).collect();
            best.sort_by_key(|edge|(std::cmp::Reverse(edge.friend),std::cmp::Reverse(edge.familiarity.get()),edge.to));
            if !best.is_empty() {
                held_facts=held_facts.add("Knows of them",best.iter().take(3).map(|edge|{
                    let mut known=self.mention(Ref::Player(edge.to));
                    if let Some(career)=edge.occupation {known.push_str(&format!(" · {}",self.mention(Term::Career(career))));}
                    if let Some(seen)=edge.seen {known.push_str(&format!(" · last seen in {} on day {}",self.mention(Ref::Location(seen.at)),seen.time.day()));}
                    if edge.dead {known.push_str(" · known to be dead");}
                    known
                }).collect::<Vec<_>>().join("<br>"));
            }
        }
        // The map: where they have stood, and how many ways they have seen. None of it is a belief.
        let places:Vec<String>=player.map.places().map(|place|self.mention(Ref::Location(place))).collect();
        if !places.is_empty() {
            let (ways,barred)=(player.map.ways().count(),player.map.ways().filter(|way|player.map.shut(*way)).count());
            held_facts=held_facts.add("Map",format!("{} · {ways} way{} known{}",places.join(" · "),if ways==1 {""} else {"s"},if barred>0 {format!(", {barred} barred when last seen")} else {String::new()}));
        }
        if let Some(bridge)=&saved.battle.bridge {
            let body=saved.battle.species[bridge.player_species.index()].body;
            let hurts:Vec<String>=player.injuries.iter().map(|injury|{
                let part=self.mention(Rule::Part {body,part:a2_battle::PartId(injury.part)});
                let what=match injury.wound {Some(wound)=>format!("{} in the {part}",self.mention(Rule::Wound(a2_battle::WoundId(wound)))),None=>format!("the {part} lost")};
                // A wound whose skin is still broken says how it is dressed, and whether it has gone bad.
                let dressed=if injury.open(saved.world.time)||injury.infected {format!(", {}",self.mention_as(Word::Dressing,a2_sim::life::medicine::dressing_word(injury.dressing)))} else {String::new()};
                format!("{what}{dressed}{}",if injury.infected {format!(", {}",self.mention_as(Word::Infection,"gone bad"))} else {String::new()})
            }).collect();
            if !hurts.is_empty() {held_facts=held_facts.add(self.mention_as(Word::OldWounds,"Injuries"),hurts.join(" · "));}
            if saved.world.bleeding_out(player) {held_facts=held_facts.add(self.mention_as(Word::BleedingOut,"Bleeding out"),"a stump or a deep wound unbound");}
            let tally=&player.medicine.tally;
            let mut tended=Vec::new();
            if let Some(at)=player.medicine.practice {tended.push(format!("keeps a {} in {}",self.mention_as(Word::PaidCare,"practice"),self.mention(Ref::Location(at))));}
            if tally.patients>0 {tended.push(format!("{} patients seen for {} col",tally.patients,tally.fees));}
            let (own,others)=(tally.dressed_own.iter().map(|count|u32::from(*count)).sum::<u32>(),tally.dressed_others.iter().map(|count|u32::from(*count)).sum::<u32>());
            if own+others>0 {tended.push(format!("{own} wounds of their own dressed and {others} of other people's"));}
            if tally.staunched>0 {tended.push(format!("{} bleeds stopped",tally.staunched));}
            if tally.cured>0 {tended.push(format!("{} infections ended",tally.cured));}
            if tally.limbs_taken>0 {tended.push(format!("{} limbs taken off",tally.limbs_taken));}
            if tally.infections>0 {tended.push(format!("{} wounds of their own gone bad",tally.infections));}
            if tally.paid+tally.paid_town>0 {tended.push(format!("{} col paid to be tended",tally.paid+tally.paid_town));}
            if tally.forage_minutes>0 {tended.push(format!("{} of {}, {} things found{}",scales::duration(tally.forage_minutes),self.mention_as(Word::Foraging,"foraging"),tally.foraged,if tally.forage_finds>0 {format!(" and {} hidden ways",tally.forage_finds)} else {String::new()}));}
            if !tended.is_empty() {held_facts=held_facts.add(self.mention_as(Word::Dressing,"Medicine"),tended.join(" · "));}
        }
        let mut held=BTreeMap::<a2_base::ids::FactKindId,usize>::new();
        for belief in a2_analysis::knowledge::held(&saved.world,id) {*held.entry(belief.key.kind).or_default()+=1;}
        if !held.is_empty() {
            held_facts=held_facts.add(self.mention_as(Word::Belief,"Beliefs"),held.into_iter().map(|(kind,count)|format!("{} ×{count}",self.mention(Term::Fact(kind)))).collect::<Vec<_>>().join(" · "));
        }
        // Who they are: the life they had outside, where their temperament leans and what
        // their sheet holds, each in the pack's word for it and each opening what it means.
        let content=&saved.content;let sheet=&player.sheet;
        let mut who=Facts::default().add("Outside",escape(&character::first_line(content,sheet.background,sheet.age)))
            .add("Background",format!("{} · age {} · comfort food: {}",self.mention(Term::Background(sheet.background)),sheet.age,escape(&content.comfort_foods[sheet.comfort_food.index()])));
        let leanings:Vec<String>=player.traits.iter().filter_map(|(axis,value)|character::temperament_word(content,*axis,*value).map(|(word,_)|self.mention_as(Term::Trait(*axis),word))).collect();
        if !leanings.is_empty() {who=who.add(self.mention_as(Word::Temperament,character::family_words(a2_content::TraitFamily::Temperament).1),leanings.join(" · "));}
        // What they came with, and after it the ways of life they have come by since.
        let traits:Vec<_>=sheet.traits.iter().chain(&player.leisure.lifestyle).copied().collect();
        for (family,held) in character::by_family(content,&traits) {
            who=who.add(self.mention_as(Word::of_family(family),character::family_words(family).1),held.iter().map(|(kind,level)|format!("{} {}",self.mention_as(Term::Trait(*kind),character::word(&content.traits[kind.index()],*level)),scales::numeral(*level))).collect::<Vec<_>>().join(" · "));
        }
        let life_line=self.life_line(player);
        let mut body=format!("<p class=\"lede\">{}</p>{}{}<h3>Who they are</h3>{}",self.prose(&life_line),facts.html(""),held_facts.html("wide"),who.html("wide"));
        body.push_str(&self.livelihood(id));
        body.push_str(&self.ties_of(id));
        body.push_str(&self.knowledge_of(id));
        let life=self.biographies.lines(id);
        write!(body,"<h3>Lifeline</h3>{}",self.lifeline(id,life)).expect("string write");
        if !life.is_empty() {
            body.push_str("<h3>Life story</h3><ol class=\"story\">");
            let opening=self.biographies.opening(id);
            write!(body,"<li>{}</li>",self.told(&opening.text,&opening.mentions)).expect("string write");
            // A line carries the number its marker on the lifeline carries, so each can point at the other.
            for (index,line) in life.iter().enumerate() {
                let days=if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())};
                let why=self.why_link(id,line);
                write!(body,"<li data-told=\"{index}\"><span class=\"day\">{days}</span>{}{}{}</li>",self.told(&line.text,&line.mentions),if why.is_empty() {String::new()} else {format!(" {why}")},self.fights(&line.evidence,&mut BTreeSet::new())+&self.work_chips(&line.evidence)+&self.expedition_chips(&line.evidence)).expect("string write");
            }
            body.push_str("</ol>");
        }
        let works=self.works_of(id);
        if !works.is_empty() {write!(body,"<h3>Notable works</h3>{works}").expect("string write");}
        let outings=self.expeditions_of(id);
        if !outings.is_empty() {write!(body,"<h3>Expeditions</h3>{outings}").expect("string write");}
        body.push_str(&self.things_of(id));
        // Only what is wielded or worn: a weapon, armor and any made part. Whatever else a
        // player owns is not equipment until it is put on.
        let worn:Vec<(&str,ItemId)>=player.weapon.map(|item|("Weapon",item)).into_iter().chain(player.armor.map(|item|("Armor",item)))
            .chain(player.injuries.iter().filter_map(|injury|injury.prosthetic).map(|item|("Made part",item))).collect();
        if !worn.is_empty() {
            body.push_str("<h3>Equipment</h3><ul class=\"gearlist\">");
            for (slot,item) in worn {write!(body,"<li><span class=\"slot\">{slot}</span><span>{}</span></li>",self.mention(Ref::Gear(item))).expect("string write");}
            body.push_str("</ul>");
        }
        // The belt first: it is the part of the pack a fight can reach.
        if !player.apothecary.belt.is_empty() {
            body.push_str("<h3>Belt</h3><ul class=\"gearlist\">");
            for (item,grade) in &player.apothecary.belt {write!(body,"<li><span>{}</span><span class=\"slot\">grade {grade}</span></li>",self.mention(Ref::Kind(*item))).expect("string write");}
            body.push_str("</ul>");
        }
        let shelf:Vec<_>=player.larder.pantry.iter().filter(|held|self.saved.content.remedy(held.kind).is_some()).collect();
        if !player.inventory.is_empty()||!shelf.is_empty() {
            let places=a2_sim::life::apothecary::pack_places(&self.saved.content,player);
            write!(body,"<h3>Pack{}</h3><ul class=\"gearlist\">",if places==u32::MAX {String::new()} else {format!(" ({} of {} places)",a2_sim::life::apothecary::pack_used(&self.saved.content,player),places)}).expect("string write");
            for (item,quantity) in &player.inventory {write!(body,"<li><span>{}</span><span class=\"slot\">×{quantity}</span></li>",self.mention(Ref::Kind(*item))).expect("string write");}
            for held in shelf {write!(body,"<li><span>{}</span><span class=\"slot\">grade {} ×{}</span></li>",self.mention(Ref::Kind(held.kind)),held.grade,held.qty).expect("string write");}
            body.push_str("</ul>");
        }
        Entry {kind:"player",eyebrow:"Player".into(),title:self.label(Ref::Player(id)),tip:format!("#{} · {}",standing.rank,life_line.text),body,attrs:rank_attrs(standing.rank)}
    }

    fn item_sheet(&self,id:ItemKindId,instance:Option<ItemId>)->Entry {
        let saved=self.saved;let item=&saved.content.items[id.index()];let links=&saved.world.links;
        // The kind line already says the rarity and the class.
        let mut facts=Facts::default();
        facts=match item.kind {
            a2_content::ItemKind::Weapon=>facts.add(self.mention_as(Word::Attack,"Attack"),item.attack).add(self.mention_as(Word::Upgrade,"Per plus"),format!("+{}",item.per_plus)).add(self.mention_as(Word::Upgrade,"Max plus"),format!("+{}",item.max_plus)),
            a2_content::ItemKind::Armor=>facts.add(self.mention_as(Word::Defense,"Defense"),item.defense),
            _=>facts,
        };
        // What a thing of the shelf is for, in the numbers its rules run on.
        if let Some(remedy)=saved.content.remedy(id) {
            let (rules,places)=(&saved.content.apothecary,&saved.content.household.places);
            facts=facts.add("Kind",remedy.kind.name().replace('-'," "));
            if remedy.potency!=1000 {facts=facts.add("Potency",format!("{}% of what a plain one of its kind does",remedy.potency/10));}
            let mut outside=Vec::new();
            if remedy.heals>0 {outside.push(format!("gives back {} {}",remedy.heals,self.mention_as(Word::Health,"HP")));}
            if remedy.eases>0 {outside.push(format!("takes {} off what is on the nerves",remedy.eases));}
            if let Some(condition)=remedy.condition {let def=&saved.content.conditions[condition.index()];outside.push(format!("leaves its user {} for {} minutes",def.title.to_lowercase(),def.lasts_minutes));}
            if remedy.kind==a2_content::RemedyKind::Poultice {outside.push("sets one wound nobody has set, as a healer would".to_owned());}
            if remedy.kind.sickens() && let Some(sick)=rules.draught_sick {outside.push(format!("leaves its user draught-sick for {} minutes, while another gives back {}% of this",saved.content.conditions[sick.index()].lasts_minutes,rules.sick_share/10));}
            facts=facts.add("Outside a fight",if outside.is_empty() {"nothing: it is only for a fight".to_owned()} else {outside.join("; ")});
            facts=facts.add("Grade",format!("each grade above or below plain is worth {}% of what a plain one does, in a fight and out of one",rules.per_grade/10));
            facts=facts.add("Carried",format!("{} of one kind and grade to a place of the pack{}",places.remedy,if remedy.kind.fought_with() {format!("; one place of the belt's {} reaches that many in a fight",rules.belt_places)} else {"; it has no place on a belt".to_owned()}));
        }
        if let Some(instance) = instance {
            let held=&saved.world.items[instance.index()];
            // What does not wear has no durability to tell.
            if item.durability>0 {facts=facts.add(self.mention_as(Word::Durability,"Durability"),format!("{} / {}",held.durability,item.durability));}
        }
        // What the piece is once a fight begins: the rules know it by another definition.
        if let Some(equipment)=links.equipment.get(id.index()).copied().flatten() {facts=facts.add("In a fight",self.mention(Rule::Equipment(equipment)));}
        if let Some(draught)=links.consumables.get(id.index()).copied().flatten() {facts=facts.add("In a fight",self.mention(Term::Consumable(draught)));}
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
        Entry {kind:"item",eyebrow:class,title:instance.map(|instance|gear_name(saved,instance)).unwrap_or_else(||proper_name(&item.name)),tip,body,attrs:format!(" data-rarity=\"{}\"",rarity_name(item.rarity))}
    }
}

fn entity_kind(target:Ref)->&'static str {
    match target {Ref::Player(_)=>"player",Ref::Location(_)=>"location",Ref::Boss(_)=>"boss",Ref::Monster(_)=>"monster",Ref::Kind(_)|Ref::Gear(_)|Ref::Lot(_)=>"item",Ref::Fight(_)=>"battle",Ref::Term(_)=>"term",Ref::Work(_)=>"work",Ref::Company(_)|Ref::Household(_)|Ref::Raid(_)=>"group",Ref::Why(_)=>"why",Ref::Death(_)=>"death",Ref::Fact(_)=>"fact",Ref::Expedition(_)=>"expedition"}
}

/// Podium styling hooks: the top ten carry their rank and the top three a medal.
pub(super) fn rank_attrs(rank:usize)->String {
    let medal=match rank {1=>" data-medal=\"gold\"",2=>" data-medal=\"silver\"",3=>" data-medal=\"bronze\"",_=>""};
    if rank<=10 {format!(" data-rank=\"{rank}\"{medal}")} else {String::new()}
}

pub(super) fn level_band(place:&a2_content::LocationDef)->String {
    if place.level_max>0 {format!("Levels {}–{}",place.level_min,place.level_max)} else {"No level band".into()}
}
