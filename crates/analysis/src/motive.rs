//! Why an event happened, in two to four sentences.
//!
//! A digest is put together from what the record holds and from nothing else: the
//! reasons an event carries, the earlier events it follows from, the evidence its
//! resolver named (a nature, a memory, a belief), the decision it came of where the
//! history kept the scoring of it, and the events that followed from it. The kind of
//! event decides what it may say (`Frame`): a scored decision is told by what was
//! chosen and what it was chosen over; a reply by the memories and the promise behind
//! it; a reaction by the event it answered and the tie to whoever it was about; and
//! what merely befell someone is never told as a reason at all. A part with nothing
//! behind it is left out, never filled in, and an event that nothing explains has an
//! empty digest, which the page says in so many words.
//!
//! Every sentence is a template of the telling pack filled with what the record
//! names, so rewording changes no run. Every sentence also says where it came from:
//! `Recorded` when the event or the chronicle holds it, `WorkedOut` when it was read
//! from a replayed decision or from the state a run ended in, which is not
//! necessarily the state the event saw.
use std::{collections::BTreeSet,sync::Arc};
use a2_base::ids::{CommitmentId,ConsiderationId,EventId,MethodId,PlayerId,TraitId};
use a2_content::{ChronicleDomain,Content,FactType,TraitFamily,runtime::ChronicleName,telling::Frame};
use a2_protocol::{Reason,ReasonRef};
use a2_sim::World;
use a2_sim::state::{BreakReason,ChronicleEvent,FactKey,OStatus};
use crate::history::{self,CauseShape,Causes};
use crate::notability::Reckoning;
use crate::told::{Entity,Told};
use crate::ties::{Bond,Ties};
use crate::why::{Decision,Decisions,reach};

#[derive(Clone,Copy)]
pub(crate) struct AdoptedGoal {pub time:a2_base::SimTime,pub kind:i32}

pub(crate) fn biography_choice_line(world:&World,event:&ChronicleEvent,goal:AdoptedGoal,fact:Option<FactKey>)->Option<Told> {
    let actor=*event.actors.first()?;
    let method=event.second.and_then(|id|u16::try_from(id).ok()).map(MethodId).and_then(|id|world.content.methods.get(id.index()))?;
    let goal_name=world.domain_words(ChronicleDomain::Goal,goal.kind)?;
    let who=Told::naming(world.player_name(actor),Entity::Player(actor));
    let day=Told::from(goal.time.day().to_string());
    let goal=Told::from(goal_name);
    Some(if let Some(fact)=fact {
        let goal=Told::fill("motive-goal",world.telling.template("motive-goal")?.text.as_str(),&[("{who}",who.clone()),("{goal}",goal),("{day}",day)]);
        let belief=Told::fill("reason-belief-held",world.telling.template("reason-belief-held")?.text.as_str(),&[("{fact}",Told::from(world.fact_words(fact)))]);
        let choice=Told::fill("motive-chose",world.telling.template("motive-chose")?.text.as_str(),&[("{who}",who),("{method}",Told::from(method.says.clone())),("{for}",belief)]);
        let mut line=goal;line.push(" ");line.push(choice);line
    } else {
        Told::fill("motive-pursued-choice",world.telling.template("motive-pursued-choice")?.text.as_str(),&[("{who}",who),("{goal}",goal),("{day}",day),("{method}",Told::from(method.says.clone()))])
    })
}

pub(crate) fn biography_goal_span_line(world:&World,event:&ChronicleEvent,goal:AdoptedGoal)->Option<Told> {
    let actor=*event.actors.first()?;
    let outcome=match world.content.runtime.chronicle_name(event.kind)? {ChronicleName::GoalAchieved=>"achieved it",ChronicleName::GoalAbandoned=>"let it go",_=>return None};
    let who=Told::naming(world.player_name(actor),Entity::Player(actor));
    let start=Told::from(goal.time.day().to_string());
    let end=Told::from(event.time.day().to_string());
    let goal=Told::from(world.domain_words(ChronicleDomain::Goal,goal.kind)?);
    Some(Told::fill("motive-goal-span",world.telling.template("motive-goal-span")?.text.as_str(),&[("{who}",who),("{goal}",goal),("{start}",start),("{end}",end),("{outcome}",Told::from(outcome))]))
}

fn fact_value(content:&Content,world:&World,key:FactKey,value:i32)->Option<String> {
    let definition=&content.facts[key.kind.index()];
    if let Some(domain)=definition.value.domain() {
        let said=world.domain_words(domain,value)?;
        return Some(if definition.value==FactType::Deed {lower_first(&said)} else {said});
    }
    Some(match definition.value {
        FactType::Bool=>if value!=0 {"so".into()} else {"not so".into()},
        FactType::Level=>format!("level {value}"),
        FactType::Minutes=>format!("{value} minutes"),
        FactType::Col=>format!("{value} col"),
        FactType::Time=>format!("day {}",a2_base::SimTime(u32::try_from(value).ok()?).day()),
        _=>value.to_string(),
    })
}

/// The most sentences, and words in all, a digest may hold.
pub const MAX_SENTENCES:usize=4;
pub const MAX_WORDS:usize=75;
/// The most words in one sentence; a longer one is left out, never cut short.
pub const MAX_SENTENCE_WORDS:usize=28;
/// The most people a digest names besides the one it is about.
pub const MAX_NAMED:usize=3;
/// How far down the cause relation the events that followed are looked for, and how many are told.
pub const FOLLOWED_DEPTH:usize=3;
pub const FOLLOWED_TOLD:usize=2;
/// How far back, in minutes, missed rents are counted to the one that cost a person their home: two weeks.
const SETTLED_WINDOW:u32=60*24*14;

/// The parts a digest is made of, in the order it tells them.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Slot {
    /// The earliest direct cause that is not the plan they were on: the goal, the event, the promise.
    Trigger,
    /// What drove them: a nature, a memory, a belief, the reasons they weighed.
    Want,
    /// What it was chosen over, where something was.
    Alternatives,
    /// The circumstance it was done in, from the event's own fields.
    Opportunity,
    /// What came of it.
    Consequence,
}
impl Slot {
    /// The order parts are given up when a digest is over its budget: first to go first.
    const DROPPED:[Slot;5]=[Slot::Alternatives,Slot::Opportunity,Slot::Consequence,Slot::Trigger,Slot::Want];
}
/// Where a sentence of a digest came from.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Provenance {
    /// The event, the chronicle or a ledger of the run holds it.
    Recorded,
    /// A replayed decision or the state the run ended in holds it, not the event.
    WorkedOut,
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Line {pub slot:Slot,pub told:Told,pub provenance:Provenance}
/// What a digest rests on, for the disclosure under it: each once, in the order they were used.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Rest {
    Trait(TraitId),
    /// Someone besides the one it is about.
    Person(PlayerId),
    Event(EventId),
    Promise(CommitmentId),
    Fact(FactKey),
}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Digest {pub frame:Frame,pub lines:Vec<Line>,pub rests_on:Vec<Rest>,
    /// Whether a sentence of it was built from reasons the event only inherited from a plan: never, by construction;
    /// counted so that a measure over a real run can say so.
    pub ambient:bool}
impl Digest {
    pub fn is_empty(&self)->bool {self.lines.is_empty()}
    /// Whether it has something to say that a row is worth linking to it for: a decision or a reply says it by naming a reason,
    /// and anything else by saying anything at all.
    pub fn speaks(&self)->bool {
        match self.frame {
            Frame::Chose|Frame::Answered=>self.lines.iter().any(|line|line.slot==Slot::Want),
            _=>!self.lines.is_empty(),
        }
    }
    pub fn words(&self)->usize {self.lines.iter().map(|line|words(&line.told.text)).sum()}
}
fn words(text:&str)->usize {text.split_whitespace().count()}

/// A part of a digest before the budget has had its say.
struct Part {slot:Slot,told:Told,provenance:Provenance}
impl Part {
    fn recorded(slot:Slot,told:Told)->Self {Self {slot,told,provenance:Provenance::Recorded}}
    fn worked_out(slot:Slot,told:Told)->Self {Self {slot,told,provenance:Provenance::WorkedOut}}
}
/// Everything the parts of one digest were built from.
#[derive(Default)]
struct Built {parts:Vec<Part>,rests:Vec<Rest>,ambient:bool}
impl Built {
    fn push(&mut self,part:Option<Part>) {self.parts.extend(part);}
    fn rest(&mut self,rest:Rest) {if !self.rests.contains(&rest) {self.rests.push(rest);}}
}

/// The kinds whose writers pass the reasons they weighed explicitly, though no decider is declared:
/// the adoption, achievement and abandonment of a goal, a change of career and a change of plan.
pub const WEIGHED:[ChronicleName;5]=[ChronicleName::GoalAdopted,ChronicleName::GoalAchieved,ChronicleName::GoalAbandoned,ChronicleName::CareerChange,ChronicleName::IntentionChange];

/// The cause relation of a chronicle read both ways, built once for a run.
pub struct CauseIndex<'a> {
    causes:Causes<'a>,
    tables:Arc<CauseTables>,
}
/// What reading a whole chronicle for the cause index leaves that borrows nothing.
struct CauseTables {
    /// For each person, the positions of the events they are the first actor of, ascending.
    led:Vec<Vec<u32>>,
    /// For each person, the positions in the propagation record of what they came to hold, ascending.
    learned:Vec<Vec<u32>>,
    /// (cause position, effect position), ascending: the cause relation read forwards.
    effects:Vec<(u32,u32)>,
    /// For each consideration that reads a temperament trait, the weights it carried as a reason in this run, ascending: what that trait
    /// usually counts for, which a reason must rise above to be worth telling as what set one person apart.
    spread:Vec<Vec<i32>>,
    /// For each consideration, the words the pack gives it as a reason for a choice and as a reason against, found the first time one is told.
    worded:Vec<[std::sync::OnceLock<Option<String>>;2]>,
}
/// A world's cause index with nothing borrowed, so that every reader of one frozen world can make its own `CauseIndex` over it
/// without reading the whole chronicle again.
#[derive(Clone)]
pub struct CauseIndexParts {shape:Arc<CauseShape>,tables:Arc<CauseTables>}
impl CauseIndexParts {
    /// The shape of the world's cause relation these parts were read with.
    pub fn shape(&self)->Arc<CauseShape> {self.shape.clone()}
    pub fn of(world:&World)->Self {
        let causes=Causes::new(world);
        let mut effects=Vec::new();
        let mut led:Vec<Vec<u32>>=vec![Vec::new();world.players.len()];
        let mut learned:Vec<Vec<u32>>=vec![Vec::new();world.players.len()];
        for (position,record) in world.propagation.iter().enumerate() {learned[record.learner.index()].push(u32::try_from(position).expect("propagation fits"));}
        let mut spread:Vec<Vec<i32>>=vec![Vec::new();world.content.considerations.len()];
        let mut direct=Vec::new();
        for (position,event) in world.chronicle.iter().enumerate() {
            for reason in &event.reasons {
                if let ReasonRef::Consideration {id,..}=&reason.reference&&reads_a_trait(&world.content,*id)&&reason.weight>0 {spread[id.index()].push(reason.weight);}
            }
            if let Some(slot)=event.actors.first().and_then(|first|led.get_mut(first.index())) {slot.push(u32::try_from(position).expect("chronicle fits"));}
            causes.direct_slots(event,&mut direct);
            for &cause in &direct {
                // A cause is where its own ID is recorded, which is its slot in an ordered chronicle.
                let at=if causes.in_order() {Some(cause)} else {causes.position_of(world.chronicle[cause].id)};
                if let Some(at)=at {effects.push((u32::try_from(at).expect("chronicle fits"),u32::try_from(position).expect("chronicle fits")));}
            }
        }
        // The pairs were found effect by effect, so putting them in order of cause, as a counting sort does, leaves each cause's effects in
        // order too: what sorting the pairs would give, without comparing millions of them.
        let mut cursor=vec![0u32;world.chronicle.len()+1];
        for (cause,_) in &effects {cursor[*cause as usize+1]+=1;}
        for at in 1..cursor.len() {cursor[at]+=cursor[at-1];}
        let mut ordered=vec![(0u32,0u32);effects.len()];
        for pair in &effects {let next=&mut cursor[pair.0 as usize];ordered[*next as usize]=*pair;*next+=1;}
        let mut effects=ordered;
        effects.dedup();
        for weights in &mut spread {weights.sort_unstable();}
        Self {shape:causes.shape(),tables:Arc::new(CauseTables {led,learned,effects,spread,worded:(0..world.content.considerations.len()).map(|_|Default::default()).collect()})}
    }
}
/// A temperament reason is told as a person's own only from this share of the run's weights of it upward, in tenths: the top tenth.
const STANDS_OUT_FROM_TENTH:usize=9;
impl<'a> CauseIndex<'a> {
    pub fn new(world:&'a World)->Self {Self::over(world,&CauseIndexParts::of(world))}
    /// The index of `world` from the parts read from that same world.
    pub fn over(world:&'a World,parts:&CauseIndexParts)->Self {Self {causes:Causes::over(world,parts.shape.clone()),tables:parts.tables.clone()}}
}
/// Whether a consideration scores a person's temperament: what every raider or hunter of a kind shares, and no event of their own.
fn reads_a_trait(content:&Content,consideration:ConsiderationId)->bool {content.considerations[consideration.index()].input=="trait"}

/// Reads digests for the events of one run. It holds only borrows, so making one is free.
pub struct Motive<'a,'b> {
    world:&'a World,content:&'a Content,decisions:&'b Decisions,ties:&'b Ties,notable:&'b Reckoning,
    causes:&'b Causes<'a>,
    led:&'b [Vec<u32>],
    learned:&'b [Vec<u32>],
    effects:&'b [(u32,u32)],
    spread:&'b [Vec<i32>],
    worded:&'b [[std::sync::OnceLock<Option<String>>;2]],
}
impl<'a,'b> Motive<'a,'b> {
    pub fn new(world:&'a World,decisions:&'b Decisions,ties:&'b Ties,notable:&'b Reckoning,index:&'b CauseIndex<'a>)->Self {
        Self {world,content:&world.content,decisions,ties,notable,causes:&index.causes,led:&index.tables.led,learned:&index.tables.learned,effects:&index.tables.effects,spread:&index.tables.spread,worded:&index.tables.worded}
    }

    /// The digest of one event.
    pub fn digest(&self,event:&ChronicleEvent)->Digest {
        let frame=self.world.telling.frame(event.kind).expect("every kind has a frame");
        let mut built=Built::default();
        match frame {
            Frame::Chose=>self.chose(event,&mut built),
            Frame::Acted=>self.acted(event,&mut built),
            Frame::Answered=>self.answered(event,&mut built),
            Frame::Reacted=>self.reacted(event,&mut built),
            Frame::Befell=>self.befell(event,&mut built),
            Frame::Settled=>self.settled(event,&mut built),
        }
        built.parts.extend(self.opportunity(event));
        built.parts.extend(self.followed(event));
        let ambient=built.ambient;
        let first=event.actors.first().copied();
        let kept=self.within_budget(built.parts,first);
        let mut rests_on:Vec<Rest>=built.rests;
        rests_on.retain(|rest|match rest {Rest::Person(person)=>Some(*person)!=first,_=>true});
        Digest {frame,lines:kept,rests_on,ambient}
    }

    /// Whether the kind of an event is a scored decision, or one of the few that weigh the reasons they record.
    fn weighs(&self,event:&ChronicleEvent)->bool {
        self.content.chronicle_kinds[event.kind.index()].schema.decided_by.is_some()
            ||self.content.runtime.chronicle_name(event.kind).is_some_and(|name|WEIGHED.contains(&name))
    }

    /// Whether a temperament reason of this weight is above what the run's people usually carry for it.
    fn stands_out(&self,consideration:ConsiderationId,weight:i32)->bool {
        let weights=&self.spread[consideration.index()];
        weights.get(weights.len()*STANDS_OUT_FROM_TENTH/10).is_some_and(|usual|weight>=*usual)
    }

    // ---- words ----

    fn template(&self,name:&str)->Option<&'a str> {self.world.telling.template(name).map(|template|template.text.as_str())}
    fn say(&self,name:&str,values:&[(&str,Told)])->Option<Told> {Some(Told::fill(name,self.template(name)?,values))}
    fn person(&self,id:PlayerId)->Told {Told::naming(self.world.player_name(id),Entity::Player(id))}
    fn day(&self,day:u32)->Told {Told::from(day.to_string())}
    fn plain(&self,text:impl Into<String>)->Told {Told::from(text.into())}
    /// A person's trait in its lower-case title.
    fn trait_title(&self,kind:TraitId)->String {self.content.traits[kind.index()].title.to_lowercase()}

    /// An event as a clause of a sentence: its own sentence with its full stop off and the people and place it names linked.
    fn event_phrase(&self,event:&ChronicleEvent)->Told {
        let text=history::recorded_sentence(self.world,event,&[]);
        let text=text.trim_end_matches('.').to_owned();
        let mut names:Vec<(String,Entity)>=event.actors.iter().map(|id|(self.world.player_name(*id).to_owned(),Entity::Player(*id))).collect();
        names.push((self.content.locations[event.location.index()].name.clone(),Entity::Location(event.location)));
        link_names(text,names)
    }
    /// An event told as a sentence of its own, placed in time by how far it lay from the one being explained: "Earlier that day, ...".
    /// It follows the comma when it opens on a name or a common word, and otherwise a colon, since a proper name that is not a person's
    /// keeps its capital.
    fn dated(&self,here:&ChronicleEvent,there:&ChronicleEvent,before:bool,clause:Told)->Option<Told> {
        let (day_here,day_there)=(here.time.day(),there.time.day());
        let near=if day_there==day_here {"same-day"} else if day_there+1==day_here||day_there==day_here+1 {"next-day"} else {"day"};
        let name=format!("motive-when-{}-{near}",if before {"before"} else {"after"});
        let mut told=self.say(&name,&[("{day}",self.day(day_there))])?;
        let (clause,inline)=lower_lead(clause);
        told.push(if inline {", "} else {": "});
        told.push(clause);
        told.push(".");
        Some(told)
    }

    // ---- the budget ----

    /// The parts that fit: at most four sentences and 75 words, none over 28 words, at most three other people
    /// named. What does not fit is given up in the order Alternatives, Opportunity, Consequence, Trigger, Want.
    fn within_budget(&self,mut parts:Vec<Part>,actor:Option<PlayerId>)->Vec<Line> {
        parts.retain(|part|words(&part.told.text)<=MAX_SENTENCE_WORDS&&!part.told.text.is_empty());
        // The words of each part are counted once, and kept beside the part as parts are given up.
        let mut lengths:Vec<usize>=parts.iter().map(|part|words(&part.told.text)).collect();
        let others=|parts:&[Part]|{
            let mut named=BTreeSet::new();
            for part in parts {for mention in &part.told.mentions {if let Entity::Player(id)=mention.entity {if Some(id)!=actor {named.insert(id);}}}}
            named.len()
        };
        let over=|parts:&[Part],lengths:&[usize]|parts.len()>MAX_SENTENCES||lengths.iter().sum::<usize>()>MAX_WORDS||others(parts)>MAX_NAMED;
        for slot in Slot::DROPPED {
            while over(&parts,&lengths) {
                // The last told of a slot goes first.
                match parts.iter().rposition(|part|part.slot==slot) {Some(at)=>{parts.remove(at);lengths.remove(at);},None=>break}
            }
        }
        parts.sort_by_key(|part|part.slot);
        parts.into_iter().map(|part|Line {slot:part.slot,told:part.told,provenance:part.provenance}).collect()
    }

    // ---- what the event follows from, and what followed ----

    /// The earliest direct cause of an event that is not the plan the person was on.
    fn trigger_event(&self,event:&ChronicleEvent)->Option<&'a ChronicleEvent> {
        self.causes.direct(event).into_iter().filter_map(|id|self.causes.position_of(id)).map(|at|&self.world.chronicle[at])
            .find(|cause|self.content.runtime.chronicle_name(cause.kind)!=Some(ChronicleName::IntentionChange))
    }
    /// The death a widowed person lost their spouse to. Widowing names who died but cites no cause, and that person's death is on the
    /// record, at the minute of it.
    fn mourned_death(&self,event:&ChronicleEvent)->Option<&'a ChronicleEvent> {
        if self.content.runtime.chronicle_name(event.kind)!=Some(ChronicleName::Widowed) {return None;}
        let dead=*event.actors.get(1)?;
        let a2_sim::state::Life::Dead {event:death,..}=self.world.players[dead.index()].life else {return None;};
        let death=&self.world.chronicle[death.index()];
        (death.time<=event.time).then_some(death)
    }
    fn trigger_part(&self,event:&ChronicleEvent,built:&mut Built) {
        let Some(cause)=self.trigger_event(event).or_else(||self.mourned_death(event)) else {return;};
        built.rest(Rest::Event(cause.id));
        let phrase=self.event_phrase(cause);
        built.push(self.dated(event,cause,true,phrase).map(|told|Part::recorded(Slot::Trigger,told)));
    }
    /// How many events the sheet of an event lists as what it came of and what came of it.
    pub const LISTED:usize=5;

    /// What an event came of, nearest first: the events its causes lead back to, short of the plans it was carried out under.
    pub fn came_about(&self,event:&ChronicleEvent)->Vec<&'a ChronicleEvent> {
        let mut chain:Vec<&ChronicleEvent>=self.causes.chain(event.id).into_iter().filter(|cause|cause.id!=event.id&&!self.is_plan(cause)
            &&self.content.runtime.chronicle_name(cause.kind)!=Some(ChronicleName::IntentionChange)).collect();
        chain.reverse();chain.truncate(Self::LISTED);chain
    }
    /// What came of an event within a few steps, the most notable first, then in the order it happened.
    pub fn what_followed(&self,event:&ChronicleEvent,listed:usize)->Vec<&'a ChronicleEvent> {
        let mut told=self.followed_events(event);
        told.truncate(listed);
        told.sort_by_key(|effect|(effect.time,effect.id));
        told
    }
    /// The events that followed from this one down to a few steps, the most notable first.
    fn followed(&self,event:&ChronicleEvent)->Vec<Part> {
        // The most notable are chosen and then told in the order they happened.
        let mut chosen:Vec<&ChronicleEvent>=self.followed_events(event).into_iter().take(FOLLOWED_TOLD).collect();
        chosen.sort_by_key(|effect|(effect.time,effect.id));
        chosen.into_iter().filter_map(|effect|{
            let told=self.dated(event,effect,false,self.event_phrase(effect))?;
            Some(Part::recorded(Slot::Consequence,told))
        }).collect()
    }
    fn followed_events(&self,event:&ChronicleEvent)->Vec<&'a ChronicleEvent> {
        let Some(start)=self.causes.position_of(event.id) else {return Vec::new();};
        let mut seen:BTreeSet<u32>=BTreeSet::new();
        let mut frontier=vec![u32::try_from(start).expect("chronicle fits")];
        let mut found:Vec<(u32,usize)>=Vec::new();
        for depth in 1..=FOLLOWED_DEPTH {
            let mut next=Vec::new();
            for cause in &frontier {
                let from=self.effects.partition_point(|(known,_)|known<cause);
                for (_,effect) in self.effects[from..].iter().take_while(|(known,_)|known==cause) {
                    if seen.insert(*effect) {found.push((*effect,depth));next.push(*effect);}
                }
            }
            frontier=next;
        }
        let me=event.actors.first();
        let mut candidates:Vec<(&'a ChronicleEvent,usize,i64)>=found.into_iter().map(|(at,depth)|(&self.world.chronicle[at as usize],depth,self.notable.parts(at as usize).total()))
            .filter(|(effect,..)|effect.time>=event.time&&!self.is_plan(effect)&&!(effect.kind==event.kind&&effect.actors.first()==me)
                // A scored decision cites what its plan rested on, which is not a consequence of that; and word getting about is how a
                // consequence travels, not one.
                &&self.world.telling.frame(effect.kind)!=Some(Frame::Chose)&&self.content.runtime.chronicle_name(effect.kind)!=Some(ChronicleName::FactLearned))
            .collect();
        candidates.sort_by_key(|(effect,depth,notability)|(std::cmp::Reverse(*notability),*depth,effect.id));
        candidates.into_iter().map(|(effect,..)|effect).collect()
    }
    /// Whether an event is the taking up of a plan, a chat, an arrival or a rise or fall of the stress meter: bookkeeping that follows from
    /// nearly everything and that nothing is explained by.
    fn is_plan(&self,event:&ChronicleEvent)->bool {
        matches!(self.content.runtime.chronicle_name(event.kind),Some(
            ChronicleName::IntentionChange|ChronicleName::Conversation|ChronicleName::TravelArrived
            |ChronicleName::NerveStrained|ChronicleName::NerveEased|ChronicleName::NerveRecovered))
    }

    // ---- the frames ----

    /// A scored decision: where it came from, what they wanted by it, and what it was chosen over.
    fn chose(&self,event:&ChronicleEvent,built:&mut Built) {
        let actor=self.deciding(event);
        let decision=actor.and_then(|player|self.decisions.last_of(player,self.content,event));
        let origin=self.goal_origin(event,actor);
        // The goal they were after, when it was taken up.
        let mut trigger=None;
        if let Some(goal)=origin {
            built.rest(Rest::Event(goal.id));
            let who=self.person(goal.actors[0]);
            let named=self.world.domain_words(ChronicleDomain::Goal,goal.value).map(Told::from);
            if let Some(named)=named {trigger=self.say("motive-goal",&[("{who}",who),("{goal}",named),("{day}",self.day(goal.time.day()))]).map(|told|Part::recorded(Slot::Trigger,told));}
        } else {self.trigger_part(event,built);}
        // A change of plan carries no considerations of its own; the ones it was taken up for are those the goal was adopted for.
        let goal=origin.filter(|_|!event.reasons.iter().any(|reason|!matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))));
        let goal_told=self.weighed(event,goal.map_or(&event.reasons,|goal|&goal.reasons),actor,decision,origin,built);
        // A goal the want already names is not told twice.
        if !goal_told {built.push(trigger);}
        if let Some(decision)=decision {self.alternatives(event,decision,built);}
    }
    fn deciding(&self,event:&ChronicleEvent)->Option<PlayerId> {crate::why::weigher(self.world,event).or_else(||event.actors.first().copied())}
    /// The goal-adoption a plan comes of: the latest one by the same person among the causes of the event.
    fn goal_origin(&self,event:&ChronicleEvent,actor:Option<PlayerId>)->Option<&'a ChronicleEvent> {
        if matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::GoalAdopted|ChronicleName::CareerChange)) {return None;}
        let actor=actor?;
        self.causes.chain(event.id).into_iter().rev().find(|cause|cause.id!=event.id&&self.content.runtime.chronicle_name(cause.kind)==Some(ChronicleName::GoalAdopted)&&cause.actors.first()==Some(&actor))
    }
    /// The plan someone was on when an event was recorded: the method of their latest change of plan within reach.
    fn plan_of(&self,actor:PlayerId,event:&ChronicleEvent)->Option<MethodId> {
        if self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::IntentionChange)&&event.actors.first()==Some(&actor) {
            return event.second.and_then(|method|u16::try_from(method).ok()).map(MethodId).filter(|method|method.index()<self.content.methods.len());
        }
        let at=self.causes.position_of(event.id)?;
        // Only what the person led can be their change of plan, so their own events are read back and not everyone's.
        let led=&self.led[actor.index()];
        let before=led.partition_point(|slot|(*slot as usize)<at);
        led[..before].iter().rev().map(|slot|&self.world.chronicle[*slot as usize]).take_while(|earlier|earlier.time.0+reach(self.content)>=event.time.0)
            .find(|earlier|self.content.runtime.chronicle_name(earlier.kind)==Some(ChronicleName::IntentionChange))
            .and_then(|plan|plan.second.and_then(|method|u16::try_from(method).ok()).map(MethodId)).filter(|method|method.index()<self.content.methods.len())
    }
    /// What they wanted by it, from the reasons the event records for a decision. Whether the sentence told the goal the plan served.
    ///
    /// A temperament counts for a choice only where it sets the person apart from the run's people or is all the record gives: the same
    /// boldness and ambition sit behind every raider's choice and explain none of them. Where no reason but temperament is recorded, the plan
    /// and the goal it served are the reason. A course that the scores had trailing is kept by what is under way, never by a trait.
    fn weighed(&self,event:&ChronicleEvent,reasons:&[Reason],actor:Option<PlayerId>,decision:Option<&Decision>,origin:Option<&ChronicleEvent>,built:&mut Built)->bool {
        /// One recorded reason as a clause, and which temperament consideration it came of where it was one.
        struct Clause {weight:i32,told:Told,provenance:Provenance,temperament:Option<ConsiderationId>}
        let Some(actor)=actor else {return false;};
        // Running from a fight is the plan coming apart, so the reasons the plan was taken up for are not the reasons for it.
        if matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::Flight|ChronicleName::BossRetreat|ChronicleName::Surrender)) {return false;}
        let mut clauses:Vec<Clause>=Vec::new();
        for reason in reasons {
            if let Some((told,provenance))=self.reason_clause(actor,event,reason,decision,built) {
                let temperament=match &reason.reference {ReasonRef::Consideration {id,..} if reads_a_trait(self.content,*id)=>Some(*id),_=>None};
                clauses.push(Clause {weight:reason.weight,told,provenance,temperament});
            }
        }
        let mut distinct:Vec<Clause>=Vec::with_capacity(clauses.len());
        for clause in clauses {
            if let Some(known)=distinct.iter_mut().find(|known|known.weight.signum()==clause.weight.signum()&&known.told==clause.told) {
                if clause.weight.unsigned_abs()>known.weight.unsigned_abs() {*known=clause;}
            } else {distinct.push(clause);}
        }
        let clauses=distinct;
        let heaviest=|a:&Clause,b:&Clause|b.weight.abs().cmp(&a.weight.abs());
        let (mut for_it,against):(Vec<_>,Vec<_>)=clauses.into_iter().partition(|clause|clause.weight>=0);
        for_it.sort_by(heaviest);
        if for_it.is_empty() {return false;}
        let method=self.method_said(event,actor,decision);
        let who=self.person(actor);
        // The choice itself is told as a choice; a step of a plan taken up earlier is told as part of the plan.
        let chosen=self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::IntentionChange);
        // A course in hand that another beat is kept by the inertia of what is under way, whatever it was taken up for.
        if let (Some(method),Some((margin,_)))=(&method,decision.and_then(Decision::margin))&&margin<0 {
            built.push(self.say("motive-held",&[("{who}",who),("{method}",method.clone())]).map(|told|Part::recorded(Slot::Want,told)));
            return false;
        }
        let mut against:Vec<Clause>=against.into_iter().filter(|clause|clause.temperament.is_none()).collect();
        against.sort_by(heaviest);against.truncate(1);
        let told_for:Vec<&Clause>=for_it.iter().filter(|clause|clause.temperament.is_none_or(|id|self.stands_out(id,clause.weight))).take(3).collect();
        if told_for.is_empty() {
            let goal=origin.and_then(|goal|self.world.domain_words(ChronicleDomain::Goal,goal.value).map(|named|(goal,named)));
            if let (Some(method),Some((goal,named)))=(&method,goal) {
                let told=self.say(if chosen {"motive-chose-goal"} else {"motive-plan-goal"},&[("{who}",who),("{method}",method.clone()),("{goal}",Told::from(named)),("{day}",self.day(goal.time.day()))]);
                built.push(told.map(|told|Part::recorded(Slot::Want,told)));
                return true;
            }
        }
        // Nothing but temperament is recorded and no goal to put in its place: the temperament is what there is to tell.
        let told_for:Vec<&Clause>=if told_for.is_empty() {for_it.iter().take(2).collect()} else {told_for};
        let provenance=if told_for.iter().copied().chain(&against).any(|clause|clause.provenance==Provenance::WorkedOut) {Provenance::WorkedOut} else {Provenance::Recorded};
        let join=|clauses:Vec<Told>|match clauses.len() {
            0|1=>Told::join(clauses,""),
            _=>{let (last,rest)=clauses.split_last().expect("two or more");let mut joined=Told::join(rest.iter().cloned(),", ");joined.push(" and ");joined.push(last.clone());joined},
        };
        // As many of the reasons as the sentence can hold, the heaviest first.
        let told=(1..=told_for.len()).rev().filter_map(|kept|{
            let for_them=join(told_for[..kept].iter().map(|clause|clause.told.clone()).collect());
            let told=match (&method,against.is_empty()) {
                (Some(method),true)=>self.say(if chosen {"motive-chose"} else {"motive-plan"},&[("{who}",who.clone()),("{method}",method.clone()),("{for}",for_them)]),
                (Some(method),false)=>self.say(if chosen {"motive-chose-though"} else {"motive-plan-though"},&[("{who}",who.clone()),("{method}",method.clone()),("{for}",for_them),("{against}",join(against.iter().map(|clause|clause.told.clone()).collect()))]),
                (None,true)=>self.say("motive-because",&[("{for}",for_them)]),
                (None,false)=>self.say("motive-because-though",&[("{for}",for_them),("{against}",join(against.iter().map(|clause|clause.told.clone()).collect()))]),
            }?;
            (words(&told.text)<=MAX_SENTENCE_WORDS).then_some(told)
        }).next();
        built.push(told.map(|told|Part {slot:Slot::Want,told,provenance}));
        false
    }
    /// What they set out to do, in the pack's words for the method, where the event is part of a plan.
    fn method_said(&self,event:&ChronicleEvent,actor:PlayerId,decision:Option<&Decision>)->Option<Told> {
        // Taking up a goal or a way of living comes before the plan that serves it, and the plan before it is not its plan.
        if matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::GoalAdopted|ChronicleName::GoalAbandoned|ChronicleName::CareerChange)) {return None;}
        let method=decision.and_then(|decision|decision.method).or_else(||self.plan_of(actor,event))?;
        Some(Told::from(self.content.methods[method.index()].says.clone()))
    }
    /// One recorded reason as a clause of "because ...": a consideration, a belief with what it was believed to be, a memory.
    fn reason_clause(&self,actor:PlayerId,event:&ChronicleEvent,reason:&Reason,decision:Option<&Decision>,built:&mut Built)->Option<(Told,Provenance)> {
        let against=reason.weight<0;
        match &reason.reference {
            ReasonRef::Consideration {id,name}=>{
                // The considerations of an event that is neither a scored decision nor one of the few that weigh their reasons are a plan's, not its own.
                if !self.weighs(event) {built.ambient=true;}
                let words=self.worded[id.index()][usize::from(against)].get_or_init(||self.template(&format!("reason-{name}{}",if against {"-against"} else {""})).map(str::to_owned));
                Some((self.plain(words.as_deref()?),Provenance::Recorded))
            },
            ReasonRef::Belief(fact)=>{
                let key=FactKey::from(fact);
                built.rest(Rest::Fact(key));
                let (value,provenance)=match decision.and_then(|decision|decision.beliefs.iter().find(|believed|believed.key==key)) {
                    Some(believed)=>(believed.value,Provenance::WorkedOut),
                    None=>(self.believed_value(actor,key,event)?,Provenance::Recorded),
                };
                Some((self.say("reason-belief",&[("{fact}",self.plain(self.world.fact_words(key))),("{value}",self.plain(self.fact_value(key,value)?))])?,provenance))
            },
            ReasonRef::Memory {about,slot}=>{
                built.rest(Rest::Person(*about));
                self.memory_clause(actor,*about,usize::from(*slot),reason.weight,event,false)
            },
            ReasonRef::Trait(kind)=>{
                built.rest(Rest::Trait(*kind));
                Some((self.say("clause-trait",&[("{trait}",self.plain(self.trait_title(*kind)))])?,Provenance::Recorded))
            },
            ReasonRef::Appeal(by)=>{built.rest(Rest::Person(*by));Some((self.say("clause-appeal",&[("{other}",self.person(*by))])?,Provenance::Recorded))},
            ReasonRef::Condition(kind)=>Some((self.say("reason-condition",&[("{condition}",self.plain(self.content.conditions[kind.index()].title.to_lowercase()))])?,Provenance::Recorded)),
            // What they held the other to be, in the words the impression is given: theirs, and no fact about the other.
            ReasonRef::Impression {impression,about}=>{built.rest(Rest::Person(*about));Some((self.say("reason-impression",&[("{other}",self.person(*about)),("{impression}",self.plain(self.content.impressions[impression.index()].says.clone()))])?,Provenance::Recorded))},
            // What a proposer expected of the one they asked is a forecast of the other's answer, which a clause about why the proposer acted says nothing of.
            ReasonRef::Event(_)|ReasonRef::Commitment(_)|ReasonRef::ExpectedAnswer {..}=>None,
        }
    }

    /// What a person believed of a fact at the time of an event: the value of their latest record of it.
    fn believed_value(&self,actor:PlayerId,key:FactKey,event:&ChronicleEvent)->Option<i32> {
        // Only what the person themselves came to hold can be what they believed, so their own records are read back from the newest.
        let mut reader=self.world.propagation.reader();
        for at in self.learned[actor.index()].iter().rev() {
            if let Some(record)=reader.get(*at as usize)&&record.key()==key&&record.time<=event.time {return Some(record.value);}
        }
        None
    }
    /// What a fact is about, its first and second argument: a person linked, anything else in plain words.
    fn fact_args(&self,key:FactKey)->(Told,Told) {
        let definition=&self.content.facts[key.kind.index()];
        let mut told=definition.args.iter().zip([key.a,key.b]).map(|(kind,raw)|{
            let Some(domain)=kind.domain() else {return Told::from(raw.to_string());};
            let Ok(id)=i32::try_from(raw) else {return Told::from(raw.to_string());};
            match (domain,self.world.players.get(id as usize)) {
                (ChronicleDomain::Person,Some(player))=>self.person(player.id),
                _=>Told::from(self.world.domain_words(domain,id).unwrap_or_else(||raw.to_string())),
            }
        });
        (told.next().unwrap_or_default(),told.next().unwrap_or_default())
    }
    /// A value of a fact in words.
    fn fact_value(&self,key:FactKey,value:i32)->Option<String> {
        fact_value(self.content,self.world,key,value)
    }

    /// How the memory a reason names reads: by its kind where the person still holds it as it was, and otherwise by its sign.
    /// The slot is read in the state the run ended in, and is trusted only where it holds what the reason weighed.
    fn memory_clause(&self,actor:PlayerId,about:PlayerId,slot:usize,weight:i32,event:&ChronicleEvent,predicate:bool)->Option<(Told,Provenance)> {
        let tie=self.world.players[actor.index()].relations.iter().find(|tie|tie.to==about);
        let held=tie.and_then(|tie|tie.memories.get(slot)).filter(|memory|i32::from(memory.magnitude)==weight&&memory.day<=event.time.day());
        let other=self.person(about);
        if let Some(memory)=held {
            let name=&self.content.memory_kinds[memory.kind.index()].name;
            // A kind is told by the side its words are for: a memory of the same kind on the other side is told only as which side it was.
            let side=if weight<0 {"sour"} else {"warm"};
            let template=if predicate {format!("want-memory-{name}-{side}")} else {format!("clause-memory-{name}-{side}")};
            if let Some(text)=self.template(&template) {
                return Some((Told::fill(&template,text,&[("{other}",other),("{day}",self.day(memory.day))]),Provenance::WorkedOut));
            }
        }
        let template=match (predicate,weight<0) {(true,true)=>"want-memory-sour",(true,false)=>"want-memory-warm",(false,true)=>"clause-memory-sour",(false,false)=>"clause-memory-warm"};
        let told=self.say(template,&[("{other}",other),("{day}",self.day(event.time.day()))])?;
        Some((told,Provenance::Recorded))
    }

    /// What the chosen course was set against: the best other, how close, and what tipped it.
    fn alternatives(&self,event:&ChronicleEvent,decision:&Decision,built:&mut Built) {
        if self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::CareerChange) {
            built.push(self.career_alternative(event,decision));
            return;
        }
        let (Some((margin,close)),Some(other)) =(decision.margin(),decision.runner_up()) else {return;};
        let method=Told::from(self.content.methods[usize::from(other.id)].says.clone());
        let name=match (margin>=0,close) {(true,false)=>"alt-clear",(true,true)=>"alt-close",(false,_)=>"alt-held"};
        let tipped=decision.tipped().and_then(|(term,_)|self.say("alt-tipped",&[("{term}",self.plain(self.content.considerations[term.index()].says.clone()))])).unwrap_or_default();
        // What tipped it is told if the sentence can hold it.
        let told=[tipped,Told::default()].into_iter().filter_map(|tipped|self.say(name,&[("{method}",method.clone()),("{tipped}",tipped)])).find(|told|words(&told.text)<=MAX_SENTENCE_WORDS);
        built.push(told.map(|told|Part::worked_out(Slot::Alternatives,told)));
    }
    /// The best other way of living a career change was weighed against.
    fn career_alternative(&self,event:&ChronicleEvent,decision:&Decision)->Option<Part> {
        let chosen=u16::try_from(event.value).ok()?;
        let other=decision.careers.iter().find(|scored|scored.allowed&&scored.id!=chosen)?;
        let said=self.world.domain_words(ChronicleDomain::Career,i32::from(other.id))?;
        self.say("alt-career",&[("{career}",Told::from(said))]).map(|told|Part::worked_out(Slot::Alternatives,told))
    }

    /// An act from a rule or a daily-life candidate: the evidence its resolver recorded, and what it was done in.
    fn acted(&self,event:&ChronicleEvent,built:&mut Built) {
        self.trigger_part(event,built);
        let Some(actor)=event.actors.first().copied() else {return;};
        let evidence=self.evidence_in(event,actor,built);
        built.parts.extend(evidence);
    }
    /// The recorded evidence of an act as a sentence about whoever did it, and another for whom they remembered.
    fn evidence_in(&self,event:&ChronicleEvent,actor:PlayerId,built:&mut Built)->Vec<Part> {
        /// One piece of evidence as what follows a name, and as a clause of its own for the "though" of a sentence.
        struct Piece {weight:i32,predicate:Told,clause:Told,provenance:Provenance,memory:bool,nature:bool}
        // What the trigger already tells (that they learned of it) is not said again as what they believed.
        let learned=self.trigger_event(event).and_then(|cause|cause.fact);
        let they=|predicate:&Told|{let mut clause=Told::from("they ");clause.push(predicate.clone());clause};
        let mut pieces:Vec<Piece>=Vec::new();
        for reason in &event.reasons {
            let (predicate,clause,provenance)=match &reason.reference {
                ReasonRef::Trait(kind)=>{
                    built.rest(Rest::Trait(*kind));
                    let (Some(predicate),Some(clause))=(self.trait_predicate(*kind),self.say(if reason.weight<0 {"clause-trait-against"} else {"clause-trait-for"},&[("{trait}",self.plain(self.trait_title(*kind)))])) else {continue;};
                    (predicate,clause,Provenance::Recorded)
                },
                ReasonRef::Memory {about,slot}=>{
                    built.rest(Rest::Person(*about));
                    let Some((predicate,provenance))=self.memory_clause(actor,*about,usize::from(*slot),reason.weight,event,true) else {continue;};
                    let clause=they(&predicate);
                    (predicate,clause,provenance)
                },
                ReasonRef::Belief(fact)=>{
                    let key=FactKey::from(fact);
                    if learned==Some(key) {continue;}
                    built.rest(Rest::Fact(key));
                    let Some(value)=self.believed_value(actor,key,event) else {continue;};
                    // A belief is told only where the pack has words for believing a fact of its kind.
                    let name=format!("want-belief-{}",self.content.facts[key.kind.index()].name);
                    let (first,second)=self.fact_args(key);
                    let Some(predicate)=self.say(&name,&[("{about}",self.plain(self.world.fact_words(key))),("{value}",self.plain(self.fact_value(key,value).unwrap_or_default())),("{a}",first),("{b}",second)]) else {continue;};
                    let clause=they(&predicate);
                    (predicate,clause,Provenance::Recorded)
                },
                ReasonRef::Appeal(by)=>{
                    built.rest(Rest::Person(*by));
                    let Some(predicate)=self.say("want-appeal",&[("{other}",self.person(*by))]) else {continue;};
                    let clause=they(&predicate);
                    (predicate,clause,Provenance::Recorded)
                },
                ReasonRef::Condition(kind)=>{
                    let Some(predicate)=self.say("want-condition",&[("{condition}",self.plain(self.content.conditions[kind.index()].title.to_lowercase()))]) else {continue;};
                    let clause=they(&predicate);
                    (predicate,clause,Provenance::Recorded)
                },
                ReasonRef::Impression {impression,about}=>{
                    built.rest(Rest::Person(*about));
                    let Some(predicate)=self.say("want-impression",&[("{other}",self.person(*about)),("{impression}",self.plain(self.content.impressions[impression.index()].says.clone()))]) else {continue;};
                    let clause=they(&predicate);
                    (predicate,clause,Provenance::Recorded)
                },
                ReasonRef::Consideration {..}|ReasonRef::Event(_)|ReasonRef::Commitment(_)|ReasonRef::ExpectedAnswer {..}=>continue,
            };
            // Two memories of one person that read the same are one reason.
            if !pieces.iter().any(|known|known.predicate.text==predicate.text) {pieces.push(Piece {weight:reason.weight,predicate,clause,provenance,memory:matches!(reason.reference,ReasonRef::Memory {..}),nature:matches!(reason.reference,ReasonRef::Trait(_))});}
        }
        // The weights are for or against taking the offer up, so a refusal came of what weighed against taking it up.
        let refusal=matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::CommitmentRefused|ChronicleName::BribeRefused|ChronicleName::DuelRefused));
        let (mut main,mut counter):(Vec<Piece>,Vec<Piece>)=pieces.into_iter().partition(|piece|(piece.weight<0)==refusal&&piece.weight!=0||piece.weight==0&&!refusal);
        // A trait is told as what the person is, which a weight against says nothing of.
        main.retain(|piece|!(piece.nature&&piece.weight<0));
        if main.is_empty() {return Vec::new();}
        main.sort_by_key(|piece|std::cmp::Reverse(piece.weight.abs()));counter.sort_by_key(|piece|std::cmp::Reverse(piece.weight.abs()));
        counter.truncate(1);
        // What they are is one sentence and whom they remembered another, however faintly: the person is what a reader asks after.
        let (remembered,mut traits):(Vec<Piece>,Vec<Piece>)=main.into_iter().partition(|piece|piece.memory);
        traits.truncate(2);
        let mut parts=Vec::new();
        let sentence=|main:&[&Piece],counter:&[&Piece]|{
            let provenance=if main.iter().chain(counter).any(|piece|piece.provenance==Provenance::WorkedOut) {Provenance::WorkedOut} else {Provenance::Recorded};
            let for_it=join_told(main.iter().map(|piece|piece.predicate.clone()).collect());
            let told=if counter.is_empty() {self.say("motive-acted",&[("{who}",self.person(actor)),("{for}",for_it)])} else {self.say("motive-acted-though",&[("{who}",self.person(actor)),("{for}",for_it),("{against}",join_told(counter.iter().map(|piece|piece.clause.clone()).collect()))])}?;
            Some(Part {slot:Slot::Want,told,provenance})
        };
        let against:Vec<&Piece>=counter.iter().collect();
        if traits.is_empty() {
            parts.extend(sentence(&remembered.iter().take(1).collect::<Vec<_>>(),&against));
        } else {
            parts.extend(sentence(&traits.iter().collect::<Vec<_>>(),&against));
            parts.extend(sentence(&remembered.iter().take(1).collect::<Vec<_>>(),&[]).filter(|_|!remembered.is_empty()));
        }
        parts
    }
    /// A held trait as what the person does or is: the pack's own line for it where it has one, and otherwise the trait's description.
    fn trait_predicate(&self,kind:TraitId)->Option<Told> {
        let def=&self.content.traits[kind.index()];
        if let Some(text)=self.template(&format!("want-trait-{}",def.name)) {return Some(self.plain(text));}
        if def.family!=TraitFamily::Temperament&&!def.describe.is_empty() {return Some(self.plain(lower_first(def.describe.trim_end_matches('.'))));}
        self.say("want-trait",&[("{trait}",self.plain(def.title.to_lowercase()))])
    }

    /// A reply to a proposal or a demand: the proposal, the memories and appeal behind it, and for a broken word what was weighed against keeping it.
    fn answered(&self,event:&ChronicleEvent,built:&mut Built) {
        let Some(actor)=event.actors.first().copied() else {return;};
        let kind=self.content.runtime.chronicle_name(event.kind);
        if !self.promise_trigger(event,actor,built) {self.trigger_part(event,built);}
        let evidence=self.evidence_in(event,actor,built);
        built.parts.extend(evidence);
        if kind==Some(ChronicleName::CommitmentBroken) {
            if let Some(promise)=event.commitment {
                built.push(self.why_unmet(actor,promise));
                built.push(self.weighed_keeping(event,actor,promise));
            }
        }
    }
    /// The promise an event is about, as the thing that began it: the proposal that was answered, or the agreement that was kept or broken.
    fn promise_trigger(&self,event:&ChronicleEvent,actor:PlayerId,built:&mut Built)->bool {
        if !matches!(self.content.runtime.chronicle_name(event.kind),Some(
            ChronicleName::CommitmentRefused|ChronicleName::CommitmentBroken|ChronicleName::CommitmentKept|ChronicleName::CommitmentVoid
            |ChronicleName::CommitmentWithdrawn|ChronicleName::BribeRefused|ChronicleName::BribeTaken|ChronicleName::OutingBroken|ChronicleName::DuelRefused)) {return false;}
        let Some(promise)=event.commitment else {return false;};
        built.rest(Rest::Promise(promise));
        let Some(commitment)=self.world.standing.commitments.get(promise.index()) else {return false;};
        let proposal=self.plain(self.world.promise_words(promise));
        let day=self.day(commitment.created.day());
        let agreed=matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::CommitmentBroken|ChronicleName::CommitmentKept));
        let other=if commitment.created_by==actor {commitment.recipient} else {commitment.created_by};
        // A refusal names who refused and whose offer it was; the promise's own creator is not always the one who made the offer
        // (the applicant to a raid owns the request though the call is the organiser's).
        let (asker,asked)=match (self.content.runtime.chronicle_name(event.kind),event.actors.as_slice()) {
            (Some(ChronicleName::CommitmentRefused),[refuser,proposer,..])=>(*proposer,*refuser),
            _=>(commitment.created_by,commitment.recipient),
        };
        let told=if agreed {self.say("motive-promised",&[("{who}",self.person(actor)),("{other}",self.person(other)),("{promise}",proposal),("{day}",day)])}
            else {self.say("motive-asked",&[("{asker}",self.person(asker)),("{asked}",self.person(asked)),("{promise}",proposal),("{day}",day)])};
        built.push(told.map(|told|Part::recorded(Slot::Trigger,told)));
        true
    }
    /// How the promise went unmet, as its final record says.
    fn why_unmet(&self,actor:PlayerId,promise:CommitmentId)->Option<Part> {
        let commitment=self.world.standing.commitments.get(promise.index())?;
        let reason=commitment.obligations.iter().find_map(|obligation|match (&obligation.status,obligation.who==actor) {(OStatus::Broken(reason),true)=>Some(reason),_=>None})?;
        let name=match reason {BreakReason::NoShow=>"want-broken-no-show",BreakReason::GoodsUnavailable=>"want-broken-goods-unavailable",BreakReason::InsufficientCol=>"want-broken-insufficient-col",BreakReason::LeftEarly=>"want-broken-left-early"};
        self.say(name,&[("{who}",self.person(actor))]).map(|told|Part::recorded(Slot::Want,told))
    }
    /// What keeping the promise scored against the best other course, from the last decision in which it was due.
    fn weighed_keeping(&self,event:&ChronicleEvent,actor:PlayerId,promise:CommitmentId)->Option<Part> {
        let created=self.world.standing.commitments.get(promise.index())?.created;
        let decision=self.decisions.of(actor).iter().rev().find(|decision|decision.recorded<=event.id.0&&decision.time>=created&&decision.time<=event.time&&decision.owed.iter().any(|owed|owed.commitment==promise))?;
        let owed=decision.owed.iter().find(|owed|owed.commitment==promise)?;
        let method=Told::from(self.content.methods[decision.method?.index()].says.clone());
        let name=if owed.alternative>owed.keep {"alt-promise-lost"} else {"alt-promise-weighed"};
        self.say(name,&[("{who}",self.person(actor)),("{method}",method)]).map(|told|Part::worked_out(Slot::Alternatives,told))
    }

    /// A response to an earlier event: that event, and what the two people had been to each other.
    fn reacted(&self,event:&ChronicleEvent,built:&mut Built) {
        self.trigger_part(event,built);
        let (Some(&actor),Some(&subject))=(event.actors.first(),event.actors.get(1)) else {return;};
        let tie=self.tie_said(actor,subject,event,built);
        built.push(tie);
    }
    /// What had passed between a person and the one an event is about, before it: the heaviest bond, in the pack's words for it.
    fn tie_said(&self,actor:PlayerId,subject:PlayerId,event:&ChronicleEvent,built:&mut Built)->Option<Part> {
        let tie=self.ties.of(self.world,actor).into_iter().find(|tie|tie.other==subject)?;
        // Mourning is for what the two were to each other, so it is told by the warmest bond; any other reaction by the heaviest.
        let warm=matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::Grief|ChronicleName::Heartened|ChronicleName::Reconciled|ChronicleName::Widowed));
        // A marriage's own events say that the two were married.
        let of_marriage=matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::Separated|ChronicleName::Widowed|ChronicleName::Reconciled
            |ChronicleName::AffairAccused|ChronicleName::AffairDenied|ChronicleName::AffairConfessed|ChronicleName::AffairDiscovered|ChronicleName::ForgaveIncident));
        let passed=tie.passed.iter().filter(|passed|!(of_marriage&&passed.bond==Bond::Wed)).find(|passed|passed.first.0<event.id.0&&if warm {passed.bond.valence()==crate::ties::Valence::Warm} else {passed.bond.valence()!=crate::ties::Valence::Neutral||matches!(passed.bond,Bond::HuntedWith|Bond::Traded)})?;
        let bond_event=&self.world.chronicle[passed.first.index()];
        built.rest(Rest::Person(subject));built.rest(Rest::Event(bond_event.id));
        self.say(&format!("motive-tie-{}",passed.bond.name()),&[("{who}",self.person(actor)),("{other}",self.person(subject)),("{day}",self.day(bond_event.time.day()))]).map(|told|Part::recorded(Slot::Want,told))
    }

    /// Something that befell someone: never a reason, only what the outing they were on was for, where the run recorded it.
    fn befell(&self,event:&ChronicleEvent,built:&mut Built) {
        self.trigger_part(event,built);
        let Some(&actor)=event.actors.first() else {return;};
        // A death is told by what the dead believed of the place, which is a circumstance and not an errand.
        if self.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Death) {
            built.push(self.misjudged_place(event));
            let spouse=self.left_a_spouse(event,built);
            built.push(spouse);
            return;
        }
        let Some(outing)=self.world.expedition_of_event(event.id).filter(|outing|outing.raid().is_none()) else {return;};
        let Some(method)=outing.purpose.filter(|method|method.index()<self.content.methods.len()) else {return;};
        let says=Told::from(self.content.methods[method.index()].says.clone());
        built.push(self.say("befell-doing",&[("{who}",self.person(actor)),("{method}",says)]).map(|told|Part::recorded(Slot::Opportunity,told)));
    }

    /// Whom the dead was married to, where the marriage still stood: the one who is left by it.
    fn left_a_spouse(&self,event:&ChronicleEvent,built:&mut Built)->Option<Part> {
        let &dead=event.actors.first()?;
        // The marriage ends with the death, and the same minute records who was widowed by it.
        let at=self.causes.position_of(event.id)?;
        let widowed=self.content.runtime.chronicle(ChronicleName::Widowed)?;
        let spouse=self.world.chronicle.range(at+1..).take_while(|next|next.time==event.time)
            .find(|next|next.kind==widowed&&next.actors.get(1)==Some(&dead)).and_then(|next|next.actors.first().copied())?;
        let tie=self.ties.of(self.world,dead).into_iter().find(|tie|tie.other==spouse)?;
        let wedding=tie.passed.iter().find(|passed|passed.bond==Bond::Wed)?;
        let wedding=&self.world.chronicle[wedding.last.index()];
        built.rest(Rest::Person(spouse));built.rest(Rest::Event(wedding.id));
        self.say("motive-death-married",&[("{who}",self.person(dead)),("{other}",self.person(spouse)),("{day}",self.day(wedding.time.day()))]).map(|told|Part::recorded(Slot::Opportunity,told))
    }
    /// What the dead took the place they died in for, where it was less dangerous than it was, and whose word that was.
    fn misjudged_place(&self,event:&ChronicleEvent)->Option<Part> {
        let &dead=event.actors.first()?;
        let story=crate::why::death_story(self.world,self.content,self.decisions,dead)?;
        let (believed,actual)=story.danger.believed.zip(story.danger.actual).filter(|(believed,actual)|believed<actual)?;
        let key=FactKey {kind:self.content.runtime.fact(a2_content::runtime::FactName::ZoneDanger)?,a:u32::from(story.place.0),b:0};
        let values=[("{who}",self.person(dead)),("{place}",Told::naming(&self.content.locations[story.place.index()].name,Entity::Location(story.place))),
            ("{believed}",self.plain(self.fact_value(key,believed)?)),("{actual}",self.plain(self.fact_value(key,actual)?))];
        let told=match story.danger.told_by {
            Some(by)=>{let mut values=values.to_vec();values.push(("{by}",self.person(by)));self.say("motive-misjudged-told",&values)},
            None=>self.say("motive-misjudged",&values),
        }?;
        Some(Part::recorded(Slot::Opportunity,told))
    }

    /// A rule's consequence: the condition it counted.
    fn settled(&self,event:&ChronicleEvent,built:&mut Built) {
        let Some(&actor)=event.actors.first() else {return;};
        if !self.promise_trigger(event,actor,built) {self.trigger_part(event,built);}
        let kind=&self.content.chronicle_kinds[event.kind.index()].name;
        let amount=Told::from(event.value.unsigned_abs().to_string());
        // An eviction is the rent missed so many times running, and a missed rent is the one.
        let missed=self.content.runtime.chronicle(ChronicleName::RentMissed);
        let at=self.causes.position_of(event.id).unwrap_or(0);
        // Rents missed within the window before the event, counted back from it: a person's earlier events run in time order, so the window is where they end.
        let before=self.led.get(actor.index()).map_or(0,|led|led[..led.partition_point(|position|(*position as usize)<at)].iter().rev().map(|position|&self.world.chronicle[*position as usize])
            .take_while(|earlier|earlier.time.0+SETTLED_WINDOW>=event.time.0).filter(|earlier|Some(earlier.kind)==missed).count());
        let name=if before==1 {format!("settled-{kind}-once")} else {format!("settled-{kind}")};
        built.push(self.say(&name,&[("{who}",self.person(actor)),("{amount}",amount),("{times}",Told::from(a2_base::prose::number_word(before)))]).map(|told|Part::recorded(Slot::Trigger,told)));
    }

    /// The circumstance of an act, from the event's own fields and the ledger of its kind.
    fn opportunity(&self,event:&ChronicleEvent)->Vec<Part> {
        let Some(name)=self.content.runtime.chronicle_name(event.kind) else {return Vec::new();};
        let mut parts:Vec<Part>=Vec::new();
        if matches!(name,ChronicleName::Stole|ChronicleName::Robbed) {parts.extend(self.theft_series(event));}
        parts.extend(self.opportunity_of(name,event));
        parts
    }
    /// How many times the thief had taken from anyone, and since when, where it was more than once.
    fn theft_series(&self,event:&ChronicleEvent)->Option<Part> {
        let &thief=event.actors.first()?;
        let at=self.causes.position_of(event.id)?;
        let thefts:Vec<&ChronicleEvent>=self.led.get(thief.index())?.iter().take_while(|position|(**position as usize)<=at).map(|position|&self.world.chronicle[*position as usize])
            .filter(|earlier|matches!(self.content.runtime.chronicle_name(earlier.kind),Some(ChronicleName::Stole|ChronicleName::Robbed))).collect();
        let first=thefts.first()?;
        if thefts.len()<2 {return None;}
        self.say("opportunity-theft-series",&[("{who}",self.person(thief)),("{count}",Told::from(a2_base::prose::number_word(thefts.len()))),("{day}",self.day(first.time.day()))]).map(|told|Part::recorded(Slot::Opportunity,told))
    }
    fn opportunity_of(&self,name:ChronicleName,event:&ChronicleEvent)->Option<Part> {
        match name {
            ChronicleName::Stole|ChronicleName::Robbed=>{
                let crime=self.world.crimes.ledger.iter().find(|crime|crime.event==event.id)?;
                let watching=crime.witnesses.len()+crime.recognised.len();
                let name=match watching {0=>"opportunity-theft-unseen",1=>"opportunity-theft-seen-one",_=>"opportunity-theft-seen"};
                self.say(name,&[("{count}",Told::from(watching.to_string())),("{place}",Told::naming(&self.content.locations[event.location.index()].name,Entity::Location(event.location)))]).map(|told|Part::recorded(Slot::Opportunity,told))
            },
            ChronicleName::Accused=>{
                let needed=self.content.crime.accusation_threshold;
                let name=if u32::try_from(event.value).is_ok_and(|weight|weight>=u32::from(needed)) {"opportunity-accused-enough"} else {"opportunity-accused-short"};
                self.say(name,&[("{who}",self.person(*event.actors.first()?)),("{weight}",Told::from(grouped(i64::from(event.value)))),("{needed}",Told::from(grouped(i64::from(needed))))]).map(|told|Part::recorded(Slot::Opportunity,told))
            },
            _=>None,
        }
    }
}

/// The words a sentence may open on without a capital that is anyone's name.
const COMMON_OPENERS:[&str;9]=["A","An","The","Something","Someone","Nobody","Everyone","Together","Both"];
/// A clause to follow a comma, and whether it can: it opens on a mention, which keeps its capital, or on a common word, which loses its.
/// Anything else (a creature's proper name, a quotation) opens a clause after a colon as it stands.
fn lower_lead(mut told:Told)->(Told,bool) {
    if told.mentions.first().is_some_and(|mention|mention.range.start==0) {return (told,true);}
    let first=told.text.split(|letter:char|!letter.is_alphanumeric()).next().unwrap_or_default();
    if !COMMON_OPENERS.contains(&first) {return (told,false);}
    let lowered=lower_first(first);
    told.text.replace_range(..first.len(),&lowered);
    (told,true)
}
/// A whole number with its thousands set apart: 1,200.
fn grouped(number:i64)->String {
    let digits=number.unsigned_abs().to_string();
    let mut out=String::new();
    for (at,digit) in digits.chars().enumerate() {if at>0&&(digits.len()-at)%3==0 {out.push(',');}out.push(digit);}
    if number<0 {format!("-{out}")} else {out}
}
/// Phrases in a row: "a", "a and b", "a, b and c".
fn join_told(mut told:Vec<Told>)->Told {
    match told.len() {
        0|1=>Told::join(told,""),
        _=>{let last=told.pop().expect("two or more");let mut joined=Told::join(told,", ");joined.push(" and ");joined.push(last);joined},
    }
}
fn lower_first(text:&str)->String {
    let mut letters=text.chars();
    match letters.next() {Some(first)=>first.to_lowercase().chain(letters).collect(),None=>String::new()}
}
/// Text with each of the given names, where it occurs, made a mention of what it names; the longest names first, none twice, none overlapping.
pub(crate) fn link_names(text:String,mut names:Vec<(String,Entity)>)->Told {
    names.sort_by_key(|(name,_)|std::cmp::Reverse(name.len()));names.dedup_by(|a,b|a.0==b.0);
    let mut found:Vec<crate::told::Mentioned>=Vec::new();
    for (name,entity) in names {
        if name.is_empty() {continue;}
        let mut from=0;
        while let Some(at)=text[from..].find(&name) {
            let range=from+at..from+at+name.len();
            from=range.end;
            if found.iter().any(|known|known.range.start<range.end&&range.start<known.range.end) {continue;}
            found.push(crate::told::Mentioned {range,entity});
        }
    }
    found.sort_by_key(|mention|mention.range.start);
    Told {text,mentions:found}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_run::twelve_days;

    fn part(slot:Slot,words:usize)->Part {Part::recorded(slot,Told::from(vec!["word";words].join(" ")+"."))}

    #[test]
    fn an_over_long_digest_gives_up_alternatives_then_opportunity_then_consequence_then_trigger_then_want() {
        let (content,world)=twelve_days();
        let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(world,content),Reckoning::new(world,content));
        let index=CauseIndex::new(world);
        let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let slots=|lines:&[Line]|lines.iter().map(|line|line.slot).collect::<Vec<_>>();
        // Six sentences of ten words: the two that go first are the alternatives and the opportunity.
        let six=vec![part(Slot::Want,10),part(Slot::Trigger,10),part(Slot::Consequence,10),part(Slot::Alternatives,10),part(Slot::Opportunity,10),part(Slot::Consequence,10)];
        assert_eq!(slots(&motive.within_budget(six,None)),[Slot::Trigger,Slot::Want,Slot::Consequence,Slot::Consequence]);
        // Four sentences of twenty-five words are a hundred words: the consequences go before the trigger, and the want is the last to.
        let long=vec![part(Slot::Want,25),part(Slot::Trigger,25),part(Slot::Consequence,25),part(Slot::Consequence,25)];
        assert_eq!(slots(&motive.within_budget(long,None)),[Slot::Trigger,Slot::Want,Slot::Consequence]);
        let longer=vec![part(Slot::Want,28),part(Slot::Trigger,28),part(Slot::Consequence,28)];
        assert_eq!(slots(&motive.within_budget(longer,None)),[Slot::Trigger,Slot::Want]);
        // A sentence over twenty-eight words is left out, not cut short.
        assert!(motive.within_budget(vec![part(Slot::Want,29)],None).is_empty());
        // At most three people besides the actor are named: the one that goes is the last told of the earliest slot given up.
        let named=|id:u32|Told::naming("Somebody",Entity::Player(PlayerId(id)));
        let crowd=vec![Part::recorded(Slot::Want,named(1)),Part::recorded(Slot::Trigger,named(2)),Part::recorded(Slot::Consequence,named(3)),Part::recorded(Slot::Consequence,named(4))];
        assert_eq!(slots(&motive.within_budget(crowd,Some(PlayerId(0)))),[Slot::Trigger,Slot::Want,Slot::Consequence]);
    }

    /// What a person believed at the time of an event is the value of the newest record of it that they came to hold by then,
    /// wherever in the whole propagation record that stands.
    #[test]
    fn what_a_person_believed_is_the_newest_record_they_held_by_the_time_of_the_event() {
        let (content,world)=twelve_days();
        let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(world,content),Reckoning::new(world,content));
        let index=CauseIndex::new(world);
        let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let mut asked=0;
        for event in world.chronicle.iter().step_by(1009).take(200) {
            for record in world.propagation.iter().step_by(1997).take(12) {
                let scanned=world.propagation.iter_rev().find(|known|known.learner==record.learner&&known.key()==record.key()&&known.time<=event.time).map(|known|known.value);
                assert_eq!(motive.believed_value(record.learner,record.key(),event),scanned);
                asked+=1;
            }
        }
        assert!(asked>0,"a real run holds beliefs to ask about");
    }

    #[test]
    fn a_refusal_is_explained_by_what_weighed_against_taking_the_offer_up() {
        let (content,world)=twelve_days();
        let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(world,content),Reckoning::new(world,content));
        let index=CauseIndex::new(world);
        let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let refused=content.runtime.chronicle(ChronicleName::CommitmentRefused).unwrap();
        let mut event=world.chronicle.iter().find(|event|event.kind==refused&&event.actors.len()>=2).expect("someone refused an offer in twelve days").clone();
        let (hurt,by)=(content.conditions[0].id,event.actors[1]);
        event.reasons=vec![Reason {reference:ReasonRef::Condition(hurt),weight:-300},Reason {reference:ReasonRef::Appeal(by),weight:120}];
        let digest=motive.digest(&event);
        let want=digest.lines.iter().find(|line|line.slot==Slot::Want).expect("the refusal has its reason");
        let title=content.conditions[0].title.to_lowercase();
        assert!(want.told.text.contains(&format!("was {title}"))&&want.told.text.contains(", though they went by how "),"what weighed against comes first and what weighed for after the though: {}",want.told.text);
        assert!(want.told.text.find(&format!("was {title}")).unwrap()<want.told.text.find("though").unwrap());
    }

    #[test]
    fn repeated_reason_clauses_are_told_once() {
        let (content,world)=twelve_days();
        let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(world,content),Reckoning::new(world,content));
        let index=CauseIndex::new(world);
        let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let change=content.runtime.chronicle(ChronicleName::IntentionChange).unwrap();
        let mut event=world.chronicle.iter().find(|event|event.kind==change&&event.actors.len()==1&&event.second.is_some_and(|method|usize::try_from(method).is_ok_and(|method|method<content.methods.len()))).expect("someone changed plan in twelve days").clone();
        let actor=event.actors[0];let about=world.players.iter().find(|person|person.id!=actor).expect("another person").id;
        event.reasons=(0..3).map(|slot|Reason {reference:ReasonRef::Memory {about,slot},weight:100}).collect();
        let digest=motive.digest(&event);
        let want=digest.lines.iter().find(|line|line.slot==Slot::Want).expect("the plan's reasons are told");
        assert_eq!(want.told.text.matches("thought well of").count(),1,"{}",want.told.text);
    }

    /// The intention changes of a run whose plan came of a goal adopted for nothing but temperament, with the digest told for each.
    fn plans_of_temperament_alone<'w>(content:&'w Content,world:&'w World,motive:&Motive)->Vec<(&'w ChronicleEvent,Digest)> {
        let change=content.runtime.chronicle(ChronicleName::IntentionChange).unwrap();
        world.chronicle.iter().filter(|event|event.kind==change).filter(|event|{
            let Some(goal)=motive.goal_origin(event,event.actors.first().copied()) else {return false;};
            let reasons:Vec<&Reason>=goal.reasons.iter().filter(|reason|!matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))).collect();
            !reasons.is_empty()&&reasons.iter().all(|reason|matches!(&reason.reference,ReasonRef::Consideration {id,..} if reads_a_trait(content,*id)))
        }).map(|event|(event,motive.digest(event))).collect()
    }

    #[test]
    fn a_plan_whose_goal_was_taken_up_for_temperament_alone_is_told_by_the_goal_not_by_the_temperament() {
        let (content,world)=twelve_days();let mut world=world.clone();
        // The goal stands in for a plan that records no consideration of its own, which twelve days need not hold: some of theirs are left with none.
        let bare:std::collections::BTreeSet<_>={
            let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(&world,content),Reckoning::new(&world,content));
            let index=CauseIndex::new(&world);let motive=Motive::new(&world,&decisions,&ties,&notable,&index);
            plans_of_temperament_alone(content,&world,&motive).into_iter().step_by(2).map(|(event,_)|event.id).collect()
        };
        for event in world.chronicle.iter_mut().filter(|event|bare.contains(&event.id)) {event.reasons.retain(|reason|matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_)));}
        let world=&world;
        let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(world,content),Reckoning::new(world,content));
        let index=CauseIndex::new(world);let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let plans=plans_of_temperament_alone(content,world,&motive);
        assert!(!plans.is_empty(),"some plans of twelve days come of a goal adopted for temperament alone");
        let (mut by_goal,mut checked)=(0,0);
        for (event,digest) in &plans {
            // A plan that records considerations of its own is told by those; the goal stands in only for one that records none.
            if event.reasons.iter().any(|reason|!matches!(reason.reference,ReasonRef::Event(_)|ReasonRef::Commitment(_))) {continue;}
            let Some(want)=digest.lines.iter().find(|line|line.slot==Slot::Want) else {continue;};
            let told_by_goal=want.told.text.contains("having set their sights on");
            if told_by_goal {
                by_goal+=1;
                assert!(!digest.lines.iter().any(|line|line.slot==Slot::Trigger&&line.told.text.contains("had been after")),"the goal is not told twice: {:?} {}",digest.lines,event.id.0);
            }
            let Some(goal)=motive.goal_origin(event,event.actors.first().copied()) else {continue;};
            checked+=1;
            // Temperament is told only where it stands out of the run's people; otherwise the goal is what the plan is told by.
            let stands_out=goal.reasons.iter().any(|reason|matches!(&reason.reference,ReasonRef::Consideration {id,..} if reason.weight>0&&motive.stands_out(*id,reason.weight)));
            if !stands_out {assert!(told_by_goal,"a plan whose temperament does not stand out is told by its goal: {} {}",want.told.text,event.id.0);}
        }
        assert!(by_goal>0&&checked>0,"{by_goal} told by the goal, {checked} of temperament alone");
    }

    #[test]
    fn a_course_the_scores_had_trailing_is_kept_by_what_is_under_way_and_never_by_a_trait() {
        let (content,world)=twelve_days();
        let index=CauseIndex::new(world);
        let (ties,notable)=(Ties::new(world,content),Reckoning::new(world,content));
        let change=content.runtime.chronicle(ChronicleName::IntentionChange).unwrap();
        let event=world.chronicle.iter().find(|event|event.kind==change&&event.second.is_some_and(|method|usize::try_from(method).is_ok_and(|method|method<content.methods.len()))).expect("someone changed plan in twelve days");
        let method=MethodId(u16::try_from(event.second.unwrap()).unwrap());
        let scored=|id:u16,utility:i32|crate::why::Scored {id,utility,allowed:true,terms:Vec::new()};
        let other=if method.0==0 {1} else {0};
        let decision=Decision {time:event.time,player:event.actors[0],recorded:event.id.0,method:Some(method),action:a2_protocol::Action::Explore,
            options:vec![scored(other,2_000),scored(method.0,200)],open:2,held:None,careers:Vec::new(),beliefs:Vec::new(),owed:Vec::new()};
        let decisions=Decisions::new(world.players.len(),&[decision]);
        let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let digest=motive.digest(event);
        let want=digest.lines.iter().find(|line|line.slot==Slot::Want).expect("the plan in hand has its word");
        assert!(want.told.text.contains("stayed with the plan")&&!want.told.text.contains("because"),"{}",want.told.text);
    }

    #[test]
    fn a_sentence_opens_after_a_comma_on_a_name_or_a_common_word_and_otherwise_after_a_colon() {
        let name=Told::naming("Lind",Entity::Player(PlayerId(0)));
        assert!(lower_lead(name).1);
        assert_eq!(lower_lead(Told::from("The boss fell.")),(Told::from("the boss fell."),true));
        assert_eq!(lower_lead(Told::from("Illfang the Kobold Lord killed Diavel.")),(Told::from("Illfang the Kobold Lord killed Diavel."),false),"a creature's name keeps its capital");
        assert_eq!(grouped(1200),"1,200");assert_eq!(grouped(999),"999");assert_eq!(grouped(1234567),"1,234,567");
    }

    #[test]
    fn a_theft_is_explained_by_the_nature_its_resolver_recorded_and_by_nothing_else() {
        let (content,world)=twelve_days();
        let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(world,content),Reckoning::new(world,content));
        let index=CauseIndex::new(world);let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let stole=content.runtime.chronicle(ChronicleName::Stole).unwrap();
        let theft=world.chronicle.iter().find(|event|event.kind==stole&&!event.reasons.is_empty()).expect("some thief in twelve days was light-fingered or evil");
        let digest=motive.digest(theft);
        assert_eq!(digest.frame,Frame::Acted);
        let want=digest.lines.iter().find(|line|line.slot==Slot::Want).expect("the nature is the want");
        let thief=world.player_name(theft.actors[0]);
        assert!(want.told.text.starts_with(thief),"{}",want.told.text);
        assert!(want.told.text.contains("light-fingered")||want.told.text.contains("evil"),"{}",want.told.text);
        assert_eq!(want.provenance,Provenance::Recorded);
        assert!(!digest.ambient);
        assert!(digest.rests_on.iter().any(|rest|matches!(rest,Rest::Trait(_))));
    }

    #[test]
    fn a_digest_keeps_to_its_budget_and_says_nothing_it_cannot_back() {
        let (content,world)=twelve_days();
        let (decisions,ties,notable)=(Decisions::new(world.players.len(),&[]),Ties::new(world,content),Reckoning::new(world,content));
        let index=CauseIndex::new(world);let motive=Motive::new(world,&decisions,&ties,&notable,&index);
        let (mut told,mut empty)=(0,0);
        for event in world.chronicle.iter().step_by(37) {
            let digest=motive.digest(event);
            assert!(digest.lines.len()<=MAX_SENTENCES&&digest.words()<=MAX_WORDS,"{} {:?}",content.chronicle_kinds[event.kind.index()].name,digest.lines.iter().map(|line|&line.told.text).collect::<Vec<_>>());
            for line in &digest.lines {
                assert!(words(&line.told.text)<=MAX_SENTENCE_WORDS,"{}",line.told.text);
                assert!(!line.told.text.contains('{')&&!line.told.text.contains("  "),"{}",line.told.text);
                assert!(line.told.mentions.iter().all(|mention|line.told.text.is_char_boundary(mention.range.start)&&line.told.text.is_char_boundary(mention.range.end)));
            }
            let others:BTreeSet<PlayerId>=digest.lines.iter().flat_map(|line|line.told.mentions.iter()).filter_map(|mention|match mention.entity {Entity::Player(id)=>Some(id),_=>None}).filter(|id|Some(*id)!=event.actors.first().copied()).collect();
            assert!(others.len()<=MAX_NAMED);
            assert!(digest.lines.windows(2).all(|pair|pair[0].slot<=pair[1].slot),"slots keep their order");
            // What merely befell someone is never told as a reason.
            if digest.frame==Frame::Befell {assert!(digest.lines.iter().all(|line|line.slot!=Slot::Want),"{:?}",digest.lines);}
            assert!(!digest.ambient,"no digest is built from a plan the event only inherited");
            assert_eq!(digest,motive.digest(event),"reading is a pure function of the record");
            if digest.is_empty() {empty+=1;} else {told+=1;}
        }
        assert!(told>0&&empty>0,"some events are explained and some are not: {told} {empty}");
    }
}
