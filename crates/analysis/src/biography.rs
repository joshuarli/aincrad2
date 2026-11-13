//! Curated turning points assembled from recorded events and authored presentation templates.
use std::{borrow::Cow,cell::RefCell,collections::{BTreeMap,BTreeSet}};
use hashbrown::HashMap;
use a2_base::{SimTime,calibration::highlights as weigh,ids::{ChronicleKindId,EventId,PlayerId,TraitId}};
use a2_content::{Content,LocationKind,TraitFamily,runtime::{ChronicleName,ScaleName}};
use a2_protocol::ReasonRef;
use a2_sim::{World,state::{ChronicleEvent,Life}};
use crate::{character,highlights::{self,Felt},history,notability,stories::StoryLine,told::{Entity,Mentioned,Told}};

mod couple;
mod fare;
mod felt;
mod work;
mod nerve;
pub mod shape;
use shape::Placed;

const MAX_LISTED:usize=3;
/// The fewest of one kind of turn that a life's closing count tells, and the share of everything in the life that put
/// something at stake it must be, as a fraction: below either the figure is no point of the life.
const MIN_REST_FIGURE:usize=5;
const REST_SHARE_OF:usize=2;
/// How many people mourned make a count with the closest named, and not a roll of names.
const MIN_COUNTED_MOURNED:usize=3;
/// The kinds of line that, said of many events in one life, are told by the one that weighed most and not by a list of all their causes and marks.
const TOLD_BY_THE_HEAVIEST:[&str;2]=["biography-nerve-broke","biography-nerve-held"];
/// How near, in minutes, a death lies to a lost fight at the same place for the fight to be the one they died in: an hour, the longest a fight runs.
const DEATH_IN_FIGHT_MINUTES:u32=60;
/// How many days after an accusation of an affair a death still reads as what followed from it.
const CALLBACK_DAYS:u32=2;
/// The fewest times one person must be the other party for a count to say it was most often them.
const MIN_MOST_OFTEN:usize=3;

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BiographyLine {
    pub from:SimTime,
    pub to:SimTime,
    pub text:String,
    /// Which words of `text` name players and places, for a page that links them.
    pub mentions:Vec<Mentioned>,
    pub evidence:Vec<EventId>,
    /// Told from the person's own running totals, which no single event stands for, so it rests on none.
    pub tally:bool,
    /// How the person felt, where `text` says so: read from one event of theirs, which is also in `evidence`.
    pub felt:Option<Felt>,
}
impl BiographyLine {
    pub fn render(&self,why:bool)->String {
        let days=if self.from.day()==self.to.day(){format!("Day {}",self.from.day())}else{format!("Days {}–{}",self.from.day(),self.to.day())};
        let mut line=format!("{days} · {}",self.text);
        if why&&!self.evidence.is_empty() {
            let listed=self.evidence.iter().take(MAX_LISTED).map(|id|format!("#{}",id.0)).collect::<Vec<_>>().join(", ");
            let evidence=if self.evidence.len()>MAX_LISTED {
                let more=self.evidence.len()-MAX_LISTED;
                format!("{listed}; {more} more recorded {}",if more==1 {"event"} else {"events"})
            } else {listed};
            line.push_str(&format!(" (evidence: {evidence})"));
        }
        line
    }
}

/// Build once per saved run so all cards share event indexing and story recognition.
/// Text never uses current memory-ring slots to explain an earlier decision.
pub struct BiographyIndex {players:Vec<Vec<BiographyLine>>,starts:Vec<Vec<usize>>,openings:Vec<Told>,closings:Vec<Option<Told>>,nerve:Vec<Vec<BiographyLine>>}
impl BiographyIndex {
    /// The lives as the chronicle alone tells them, with no recognised shape and no kept fight.
    pub fn new(world:&World,content:&Content,scores:&[i64])->Self {Self::with(world,content,scores,&[],&[])}
    /// As `new`, with what the story program recognised and what kept fights were read as offered as lines too.
    pub fn with(world:&World,content:&Content,scores:&[i64],stories:&[StoryLine],promoted:&[crate::fights::Promoted])->Self {Self::with_shape(world,content,scores,stories,promoted,history::Causes::new(world).shape())}
    /// As `with`, from the shape of the world's cause relation where it has already been read from that same world.
    pub fn with_shape(world:&World,content:&Content,scores:&[i64],stories:&[StoryLine],promoted:&[crate::fights::Promoted],shape:std::sync::Arc<history::CauseShape>)->Self {Self::build(world,content,scores,stories,promoted,weigh::LIFE_FLOOR,shape)}
    /// As `with`, choosing the highlights that score at least `floor`.
    fn build(world:&World,content:&Content,scores:&[i64],stories:&[StoryLine],promoted:&[crate::fights::Promoted],floor:i32,shape:std::sync::Arc<history::CauseShape>)->Self {
        assert_eq!(scores.len(),world.chronicle.len(),"one significance score per chronicle event");
        let indices=BiographyInputs::read(world,content);
        Self::build_with_inputs(world,content,scores,stories,promoted,floor,shape,indices)
    }
    pub(crate) fn with_clears(world:&World,content:&Content,scores:&[i64],stories:&[StoryLine],promoted:&[crate::fights::Promoted],clears:&[crate::floors::Clear])->Self {
        let shape=history::Causes::new(world).shape();
        assert_eq!(scores.len(),world.chronicle.len(),"one significance score per chronicle event");
        let indices=BiographyInputs::read(world,content);
        Self::build_with_clears(world,content,scores,stories,promoted,weigh::LIFE_FLOOR,shape,indices,Some(clears))
    }
    fn build_with_inputs(world:&World,content:&Content,scores:&[i64],stories:&[StoryLine],promoted:&[crate::fights::Promoted],floor:i32,shape:std::sync::Arc<history::CauseShape>,indices:BiographyInputs)->Self {
        Self::build_with_clears(world,content,scores,stories,promoted,floor,shape,indices,None)
    }
    fn build_with_clears(world:&World,content:&Content,scores:&[i64],stories:&[StoryLine],promoted:&[crate::fights::Promoted],floor:i32,shape:std::sync::Arc<history::CauseShape>,indices:BiographyInputs,clears:Option<&[crate::floors::Clear]>)->Self {
        let BiographyInputs {facts,ledgers,nerve,own,evidence,recall,weddings}=indices;
        let templates:HashMap<_,_>=world.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
        let recall=match recall {
            BiographyRecall::Shared(events)=>events.finish(scores),
            #[cfg(test)] BiographyRecall::Separate=>notability::previous_top_stakes_events_by_person(world,content,scores),
        };
        let causes=history::Causes::over(world,shape);
        let (cognition,life_context,promise_outcomes,fused_couples)=match evidence {
            BiographyEvidence::Shared {life,wanted,goals}=>{
                let mut outcomes=wanted.outcomes();
                let selected_weddings=match &weddings {BiographyWeddings::Shared(weddings)=>Some(weddings.as_slice()),#[cfg(test)] BiographyWeddings::Separate=>None};
                let mut guarded=selected_weddings.map(|weddings|couple::GuardedCouples::new(world,weddings,world.chronicle.len()));
                let cognition=cognitive_choices_with_goals(world,content,&causes,goals,|event|{
                    outcomes.push(content,event);
                    if let (Some(guarded),Some(weddings))=(&mut guarded,selected_weddings) {guarded.push(content,weddings,event);}
                });
                let fused_couples=guarded.and_then(couple::GuardedCouples::finish);
                (cognition,life.finish(world,content),outcomes.finish(),fused_couples)
            },
            #[cfg(test)] BiographyEvidence::Separate=>(cognitive_choices(world,content,&causes),LifeContext::new(world,content),fare::PromiseOutcomes::read(world,content),None),
        };
        let context=Context {life_context,nerve,promise_outcomes,world,reader:RefCell::new(world.chronicle.reader()),content,templates,#[cfg(test)] events:&[],recall:&recall,own,stories,promoted,causes,clears:clears.map_or_else(||crate::floors::clears(world,content),<[crate::floors::Clear]>::to_vec),ledgers,outings:crate::outings::Outings::new(world,content),couples:match weddings {BiographyWeddings::Shared(weddings)=>fused_couples.unwrap_or_else(||couple::Couples::from_weddings(world,content,weddings)),#[cfg(test)] BiographyWeddings::Separate=>couple::Couples::new(world,content)},floor,reads:reading_kinds(content),cognition:&cognition};
        let lives=context.candidate_lives(scores,&facts);
        let repeats=Repeats::of(&lives);
        let mut used=BTreeMap::<String,i64>::new();
        let mut players=Vec::with_capacity(lives.len());let mut starts=Vec::with_capacity(lives.len());
        for (index,life) in lives.into_iter().enumerate() {
            let player=PlayerId(u32::try_from(index).expect("player ID fits"));
            let joined=context.join_caused(context.choose(player,context.merged(life),&repeats,&mut used));
            // A feeling is told once. A line that tells one reaction and nothing else gives way to the line the reaction is read beside,
            // and where no line is by, it stands; a feeling the life tells elsewhere in its own words is not told again.
            let alone=|line:&BiographyLine|line.evidence.len()==1&&!line.tally&&line.evidence.first().and_then(|id|context.event_kind(*id)).is_some_and(|kind|context.reaction_kind(kind));
            let mut told:BTreeSet<EventId>=joined.iter().filter(|(line,_)|!alone(line)).flat_map(|(line,_)|line.evidence.iter().copied()).collect();
            let mut said=BTreeSet::<String>::new();
            let felt:Vec<(BiographyLine,bool)>=joined.into_iter().map(|(line,turn)|(context.felt(player,line,&mut told,&mut said),turn)).collect();
            let used:BTreeSet<EventId>=felt.iter().filter_map(|(line,_)|line.felt.map(Felt::event)).collect();
            let (lines,turns):(Vec<_>,Vec<_>)=felt.into_iter().filter(|(line,_)|!(alone(line)&&used.contains(&line.evidence[0]))).unzip();
            // A line that is a recorded reaction itself is told as the feeling it is.
            let lines:Vec<BiographyLine>=lines.into_iter().map(|mut line|{if line.felt.is_none() {line.felt=context.own_felt(player,&line);}line}).collect();
            starts.push(shape::cut(&turns));players.push(lines);
        }
        let openings=world.players.iter().map(|player|context.opening(player.id)).collect();
        let closings=world.players.iter().map(|player|context.closing(player.id)).collect();
        let nerve=world.players.iter().zip(&players).map(|(player,lines)|context.nerve_chapter(player.id,&lines.iter().flat_map(|line|line.evidence.iter().copied()).collect())).collect();
        Self {players,starts,openings,closings,nerve}
    }
    pub fn nerve(&self,player:PlayerId)->&[BiographyLine] {&self.nerve[player.index()]}
    pub fn lines(&self,player:PlayerId)->&[BiographyLine] {&self.players[player.index()]}
    /// The life cut into chapters at its turns: a change of way of getting by, a break of nerve.
    pub fn chapters(&self,player:PlayerId)->Vec<&[BiographyLine]> {
        let (lines,starts)=(&self.players[player.index()],&self.starts[player.index()]);
        starts.iter().enumerate().map(|(at,from)|&lines[*from..starts.get(at+1).copied().unwrap_or(lines.len())]).filter(|chapter|!chapter.is_empty()).collect()
    }
    /// Where a living person stands at the end of what is told.
    pub fn closing(&self,player:PlayerId)->Option<&Told> {self.closings[player.index()].as_ref()}
    /// Who the person was when they arrived, which a life story opens on. It is of no day
    /// and no event, so it stands apart from the lines.
    pub fn opening(&self,player:PlayerId)->&Told {&self.openings[player.index()]}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
/// What a line is about. A life tells one line of a family at most unless it must tell more, so
/// that one part of a life does not crowd out the rest.
enum Theme {Survival,Promises,Career,Personality,Boss,Discovery,Relationships,Equipment,Water,Recognition,Home,Household,Ending,Table,Cup,Craft,Nerve,Living,Company,Field,Town,Trade,Cognition}
impl Theme {
    /// Bookkeeping about where someone slept, what they ate and drank and what they were known for: told only where nothing else is.
    fn is_trivia(self)->bool {matches!(self,Theme::Home|Theme::Household|Theme::Living|Theme::Cup|Theme::Table)}
}
/// What a candidate is for a life: a thing that happened and can stand as a highlight; a frame of
/// the person's working life, of which one is told; or a line about the whole life that is told
/// only where nothing else is.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Role {Event,Working,Filler}
/// A line before the life is chosen: what it says, and the template and values it was said
/// with, so that several of one kind in one life can be said as one. `kind` is that
/// template's name. `repeat` is what the line is when lives are compared: the template and the
/// kind, value and second of the event it rests on, never its surface words, so that a vignette
/// of one place told to many people is told in full only to the first.
/// `count` is how many events a line that gathers several tells of: one for any other.
#[derive(Debug,PartialEq,Eq)]
struct Telling {line:BiographyLine,kind:&'static str,values:Vec<(&'static str,Told)>,repeat:String,count:usize}
impl std::ops::Deref for Telling {type Target=BiographyLine;fn deref(&self)->&BiographyLine {&self.line}}
impl std::ops::DerefMut for Telling {fn deref_mut(&mut self)->&mut BiographyLine {&mut self.line}}
#[derive(Debug,PartialEq,Eq)]
struct Candidate {line:Telling,theme:Theme,score:i64,mandatory:bool,role:Role}
/// For each kind of line about one object, when it was first told: the first life to come on a
/// vignette gets it in full, and each later life a little less of its score.
struct Repeats(BTreeMap<String,Vec<(SimTime,EventId)>>);
impl Repeats {
    fn of(lives:&[Vec<Candidate>])->Self {
        let mut told=BTreeMap::<String,Vec<(SimTime,EventId)>>::new();
        for candidate in lives.iter().flatten().filter(|candidate|!candidate.line.repeat.is_empty()) {
            if let Some(lead)=candidate.line.evidence.first() {told.entry(candidate.line.repeat.clone()).or_default().push((candidate.line.from,*lead));}
        }
        for events in told.values_mut() {events.sort_unstable();events.dedup();}
        Self(told)
    }
    /// How many other events of this kind about this object were told before this one.
    fn earlier(&self,candidate:&Candidate)->usize {
        let Some(lead)=candidate.line.evidence.first() else {return 0;};
        self.0.get(&candidate.line.repeat).and_then(|events|events.iter().position(|known|*known==(candidate.line.from,*lead))).unwrap_or(0)
    }
}
/// A sentence set after other words: its first letter is lower case unless it begins on a name.
fn decapitalised(mut told:Told)->Told {
    if !told.mentions.iter().any(|mention|mention.range.start==0) {
        if let Some(first)=told.text.chars().next() {
            let lower:String=first.to_lowercase().collect();
            if lower.len()==first.len_utf8() {told.text.replace_range(..first.len_utf8(),&lower);}
        }
    }
    told
}
/// A sentence that begins with a verb, set as a sentence.
fn capitalised(mut told:Told)->Told {
    if let Some(first)=told.text.chars().next() {
        let upper:String=first.to_uppercase().collect();
        if upper.len()==first.len_utf8() {told.text.replace_range(..first.len_utf8(),&upper);}
    }
    told
}
/// A figure as a reader writes a long one: digits in threes, so that "11163" is "11,163".
fn grouped(figure:usize)->String {
    let digits=figure.to_string();
    let mut out=String::with_capacity(digits.len()+digits.len()/3);
    for (at,digit) in digits.chars().enumerate() {
        if at>0&&(digits.len()-at)%3==0 {out.push(',');}
        out.push(digit);
    }
    out
}
/// What the record says ended a life, as the life tells it: a creature or a boss, or one of the ways to die outside a fight.
enum Killer {Creature(a2_base::ids::MonsterId),Boss(a2_base::ids::BossId),Trap,Bleeding,Infection}
/// Whether a frame of a working life says something that marks the person: the most fights or talk in the world, more fights run from
/// than won, or a trade they plied. The others are where they spent their days, which is true of anyone.
fn marks_the_person(frame:&str)->bool {
    frame.ends_with("-most")||frame.ends_with("-ran")||matches!(frame,"biography-maker"|"biography-water-trade")
}
/// What a line read out of a kept fight is counted as: it is the narrator's sentence and comes of no template here.
const KEPT_FIGHT:&str="kept-fight";
/// What a line the story program recognised is counted as: its words are its storylet's.
const RECOGNISED:&str="recognised";
const COGNITIVE_CHOICE:&str="biography-cognitive-choice";
/// What is said of the turns a life had to tell and had no room to tell one by one.
const REST:&str="biography-rest";
/// The kinds of event a life story can read a line from, every kind the arms of `turn`, `fare_turn` and `leisure_turn` name, and so
/// every kind `candidates` looks at: of an event of any other kind there is nothing to ask of any person it names. A test holds the
/// list to those functions, so a kind that gains an arm must be added here.
const READ_KINDS:&[&str]=&[
    "abandoned", "affair-accused", "affair-discovered", "batch-opened", "became-dependent", "bleeding-stopped", "bleeding-stopped-by", "book-copied",
    "book-found", "book-lent", "book-lost", "book-read", "book-sold", "boss-attempt", "boss-cleared", "boss-retreat", "boss-surprise", "broke",
    "career-change", "chest-empty", "chest-opened", "clear-missed", "commitment-broken", "confided", "creature-driven-off", "creature-enraged",
    "death", "discovery", "drunk-promise", "estate-sale", "evicted", "expedition-ended", "feast-alone", "feast-kept", "fidelity-breached",
    "fight-collapse", "fine-meal", "first-drunk", "forage-found", "gift-slighted", "gift-welcomed", "goal-abandoned", "goal-achieved", "got-out", "grief", "heartened", "heir-named",
    "held", "hidden-water-found", "home-inherited", "home-taken", "household-formed", "infection-cured-by", "intention-change", "keepsake-given",
    "key-taken", "last-reader-died", "lasting-injury", "lesson-given", "lifestyle-earned", "lifestyle-lost", "limb-lost-to-rot", "limb-taken",
    "limb-taken-by", "look-alike-spotted", "look-alike-taken", "loot-after-death", "loot-claim", "made-rare", "made-to-order", "masterwork",
    "meal-recalled", "meal-shared", "misinformation-harm", "moment-found", "moment-named", "moment-shared", "named-find", "named-fish-landed", "named-fish-lost",
    "near-death", "nerve-broken", "nerve-mended", "outing-broken", "outing-kept", "overcome-by-fear", "patient-seen", "picnic", "picnic-spoiled",
    "practice-opened", "prosthetic-lost", "prosthetic-made", "pushed-on", "rare-catch", "recipe-first", "recipe-handed-down", "recipe-worked-out",
    "retreated", "room-found", "saved", "secret-slipped", "separated", "spar", "store-emptied", "taken-apart", "taste-of-home", "trait-drift",
    "trap-disarmed", "trap-sprung", "treat-taken", "treat-wasted", "treated", "trophy-catch", "turned-back", "turned-fight", "upgrade",
    "victory-meal", "vista-found", "water-secret-sold", "way-earned", "way-lost", "wealth-loss", "wedding", "widowed", "wound-infected",
];
fn reading_kinds(content:&Content)->Vec<bool> {content.chronicle_kinds.iter().map(|kind|READ_KINDS.contains(&kind.name.as_str())).collect()}
struct CognitiveChoice {goal:EventId,goal_kind:i32,told:Told}
#[cfg(test)]
fn cognitive_choices(world:&World,content:&Content,causes:&history::Causes<'_>)->HashMap<EventId,CognitiveChoice> {
    cognitive_choices_observing(world,content,causes,|_|{})
}
#[cfg(test)]
fn cognitive_choices_observing(world:&World,content:&Content,causes:&history::Causes<'_>,observe:impl FnMut(&ChronicleEvent))->HashMap<EventId,CognitiveChoice> {
    let goals=original_adopted_goals(world,content);
    cognitive_choices_with_goals(world,content,causes,goals,observe)
}
type AdoptedGoals=HashMap<usize,(PlayerId,crate::motive::AdoptedGoal)>;
#[cfg(test)]
fn original_adopted_goals(world:&World,content:&Content)->AdoptedGoals {
    world.chronicle.held(..).enumerate().filter_map(|(position,event)| {
        (content.runtime.chronicle_name(event.kind)==Some(ChronicleName::GoalAdopted)).then(||event.actors.first().map(|actor|(position,(*actor,crate::motive::AdoptedGoal {time:event.time,kind:event.value})))).flatten()
    }).collect()
}
fn cognitive_choices_with_goals(world:&World,content:&Content,causes:&history::Causes<'_>,goals:AdoptedGoals,mut observe:impl FnMut(&ChronicleEvent))->HashMap<EventId,CognitiveChoice> {
    let mut choices=HashMap::new();
    for event in world.chronicle.held(..) {
        observe(&event);
        let Some(&actor)=event.actors.first() else {continue;};
        let Some(name)=content.runtime.chronicle_name(event.kind) else {continue;};
        if !matches!(name,ChronicleName::IntentionChange|ChronicleName::GoalAchieved|ChronicleName::GoalAbandoned) {continue;}
        let Some(goal_id)=causes.chain_ids(event.id).into_iter().rev().filter(|id|*id!=event.id).find(|id| {
            causes.position_of(*id).and_then(|position|goals.get(&position)).is_some_and(|(owner,goal)|*owner==actor&&(name==ChronicleName::IntentionChange||goal.kind==event.value))
        }) else {continue;};
        let goal=goals[&causes.position_of(goal_id).expect("a chain event is recorded")].1;
        if event.time.0.saturating_sub(goal.time.0)<1440 {continue;}
        let told=if matches!(name,ChronicleName::GoalAchieved|ChronicleName::GoalAbandoned) {crate::motive::biography_goal_span_line(world,&event,goal)} else {
            let fact=event.reasons.iter().filter(|reason|reason.weight>0).filter_map(|reason|match &reason.reference {
                ReasonRef::Belief(fact)=>Some((reason.weight,a2_sim::state::FactKey::from(fact))),
                _=>None,
            }).max_by_key(|(weight,_)|*weight).map(|(_,fact)|fact);
            crate::motive::biography_choice_line(world,&event,goal,fact)
        };
        let Some(told)=told else {continue;};
        choices.insert(event.id,CognitiveChoice {goal:goal_id,goal_kind:goal.kind,told});
    }
    choices
}
/// Everyone an event names, once each.
fn named_once(event:&ChronicleEvent)->impl Iterator<Item=PlayerId>+'_ {
    event.actors.iter().enumerate().filter(|(at,actor)|!event.actors[..*at].contains(actor)).map(|(_,actor)|*actor)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct LifestyleEarned {id:EventId,time:SimTime,lead:(ChronicleKindId,i32,Option<i32>)}
#[derive(Default)]
struct CandidatePerson {had_event:bool,held:BTreeMap<i32,LifestyleEarned>,passed:BTreeMap<EventId,LifestyleEarned>,ended:BTreeSet<EventId>,widowed:BTreeSet<PlayerId>}
struct CandidateFacts {people:Vec<CandidatePerson>}
struct CandidateFactsBuilder {people:Vec<CandidatePerson>,ids:Option<Vec<EventId>>}
impl CandidateFactsBuilder {
    fn new(people:usize)->Self {Self {people:(0..people).map(|_|CandidatePerson::default()).collect(),ids:None}}
    fn push(&mut self,content:&Content,position:usize,event:&ChronicleEvent) {
        if self.ids.is_none()&&event.id.index()!=position {self.ids=Some((0..position).map(|id|EventId(u32::try_from(id).expect("event ID fits"))).collect());}
        if let Some(ids)=&mut self.ids {ids.push(event.id);}
        for actor in named_once(event) {self.people[actor.index()].had_event=true;}
        let Some(actor)=event.actors.first() else {return;};
        let person=&mut self.people[actor.index()];
        match content.chronicle_kinds.get(event.kind.index()).map(|kind|kind.name.as_str()) {
            Some("lifestyle-earned")=>{person.held.insert(event.value,LifestyleEarned {id:event.id,time:event.time,lead:(event.kind,event.value,event.second)});},
            Some("lifestyle-lost")=>if let Some(earned)=person.held.remove(&event.value) {person.passed.insert(event.id,earned);person.ended.insert(earned.id);},
            Some("widowed")=>if let Some(dead)=event.actors.get(1) {person.widowed.insert(*dead);},
            _=>{},
        }
    }
    fn finish(self)->CandidateFacts {
        if let Some(mut ids)=self.ids {ids.sort_unstable();assert!(ids.windows(2).all(|pair|pair[0]!=pair[1]),"chronicle event IDs are unique");}
        CandidateFacts {people:self.people}
    }
}
impl CandidateFacts {
    #[cfg(test)]
    fn read(world:&World,content:&Content)->Self {
        let mut builder=CandidateFactsBuilder::new(world.players.len());
        for (position,event) in world.chronicle.held(..).enumerate() {builder.push(content,position,&event);}
        builder.finish()
    }
}
enum BiographyEvidence {Shared {life:LifeContextBuilder,wanted:fare::PromiseWanted,goals:AdoptedGoals},#[cfg(test)] Separate}
enum BiographyRecall {Shared(notability::RecallEvents),#[cfg(test)] Separate}
enum BiographyWeddings {Shared(Vec<couple::Wedding>),#[cfg(test)] Separate}
struct BiographyInputs {facts:CandidateFacts,ledgers:work::Ledgers,nerve:nerve::NerveIndex,own:highlights::FeelingIndex,evidence:BiographyEvidence,recall:BiographyRecall,weddings:BiographyWeddings}
impl BiographyInputs {
    fn read(world:&World,content:&Content)->Self {
        let mut facts=CandidateFactsBuilder::new(world.players.len());
        let mut ledgers=work::LedgersBuilder::new(world.players.len());
        let mut nerve=nerve::NerveBuilder::new(world.players.len(),content);
        let mut own=highlights::FeelingBuilder::new(world.players.len());
        let mut life=LifeContextBuilder::new(world);
        let mut wanted=fare::PromiseWanted::default();
        let mut goals=AdoptedGoals::new();
        let mut recall=notability::RecallEvents::new(world.players.len(),world.chronicle.len());
        let mut weddings=Vec::new();
        let mut invalid_kind=None;let mut invalid_named_kind=None;
        for (position,event) in world.chronicle.held(..).enumerate() {
            facts.push(content,position,&event);
            if let Some(wedding)=couple::wedding(content,&event) {weddings.push(wedding);}
            if content.runtime.chronicle_name(event.kind)==Some(ChronicleName::GoalAdopted) {
                if let Some(&actor)=event.actors.first() {goals.insert(position,(actor,crate::motive::AdoptedGoal {time:event.time,kind:event.value}));}
            }
            if event.kind.index()>=content.chronicle_kinds.len() {
                if invalid_kind.is_none() {invalid_kind=Some(event.kind);}
                if invalid_named_kind.is_none()&&!event.actors.is_empty() {invalid_named_kind=Some(event.kind);}
            }
            if invalid_kind.is_none() {
                ledgers.push(content,&event);
                nerve.push(content,position,&event);
                own.push(content,&world.chronicle,position,&event);
                life.push(content,position,&event);
                wanted.push(content,&event);
                recall.push(world,content,position,&event,notability::RecallActorOrder::FirstSeen);
            }
        }
        let facts=facts.finish();
        if let Some(kind)=invalid_named_kind.or(invalid_kind) {let _=&content.chronicle_kinds[kind.index()];}
        Self {facts,ledgers:ledgers.finish(),nerve:nerve.finish(),own:own.finish(content),evidence:BiographyEvidence::Shared {life,wanted,goals},recall:BiographyRecall::Shared(recall),weddings:BiographyWeddings::Shared(weddings)}
    }
    #[cfg(test)]
    fn separate(world:&World,content:&Content)->Self {
        Self {facts:CandidateFacts::read(world,content),ledgers:work::Ledgers::read(world,content),nerve:nerve::NerveIndex::read(world,content),own:highlights::FeelingIndex::new(content,world.players.len(),&world.chronicle),evidence:BiographyEvidence::Separate,recall:BiographyRecall::Separate,weddings:BiographyWeddings::Separate}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct PriorMarriage {position:usize,late:PlayerId,at:SimTime,widowed:bool}
struct LifeContext {attempts:HashMap<(PlayerId,i32),SimTime>,marriages:Vec<Vec<(SimTime,[Option<PriorMarriage>;2])>>,anchors:Vec<highlights::FeelingAnchor>,widowed:Vec<(EventId,PlayerId)>}
impl LifeContext {
    #[cfg(test)]
    fn new(world:&World,content:&Content)->Self {
        let mut attempts=HashMap::<(PlayerId,i32),SimTime>::new();
        let mut marriages=vec![Vec::<PriorMarriage>::new();world.players.len()];
        let mut anchors=Vec::with_capacity(world.chronicle.len());
        let mut widowed=Vec::new();
        let sealed=world.chronicle.is_sealed();
        for (position,event) in world.chronicle.held(..).enumerate() {
            if !sealed {
                anchors.push(highlights::FeelingAnchor::at(position,Some(&event)));
                if event.id.index()==position&&content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Widowed) {
                    if let Some(actor)=event.actors.get(1) {widowed.push((event.id,*actor));}
                }
            }
            if content.chronicle_kinds[event.kind.index()].name=="boss-attempt" {
                for actor in named_once(&event) {attempts.entry((actor,event.value)).and_modify(|at|*at=(*at).min(event.time)).or_insert(event.time);}
            }
            let name=content.runtime.chronicle_name(event.kind);
            if !matches!(name,Some(ChronicleName::Widowed|ChronicleName::Separated)) {continue;}
            for player in named_once(&event).take(2) {
                if event.actors.first()!=Some(&player)&&event.actors.get(1)!=Some(&player) {continue;}
                if name==Some(ChronicleName::Widowed)&&event.actors.first()!=Some(&player) {continue;}
                if let Some(late)=event.actors.iter().copied().find(|&id|id!=player) {
                    marriages[player.index()].push(PriorMarriage {position,late,at:event.time,widowed:name==Some(ChronicleName::Widowed)});
                }
            }
        }
        if sealed {
            let mut reader=world.chronicle.reader();
            for position in 0..world.chronicle.len() {
                let event=reader.get(position).filter(|event|event.id.index()==position);
                anchors.push(highlights::FeelingAnchor::at(position,event));
                if let Some(event)=event.filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Widowed)) {
                    if let Some(actor)=event.actors.get(1) {widowed.push((event.id,*actor));}
                }
            }
        }
        let marriages=marriages.into_iter().map(|mut events| {
            events.sort_unstable_by_key(|event|event.at);
            let mut best:[Option<PriorMarriage>;2]=[None,None];
            events.into_iter().map(|event| {
                let mut choices=[best[0],best[1],Some(event)];
                choices.sort_unstable_by_key(|choice|std::cmp::Reverse(choice.map(|entry|entry.position)));
                best=[choices[0],choices.into_iter().flatten().find(|entry|Some(entry.late)!=choices[0].map(|first|first.late))];
                (event.at,best)
            }).collect()
        }).collect();
        Self {attempts,marriages,anchors,widowed}
    }
    fn attempted_before(&self,player:PlayerId,value:i32,at:SimTime)->bool {
        self.attempts.get(&(player,value)).is_some_and(|first|*first<at)
    }
    fn prior_marriage(&self,player:PlayerId,spouse:PlayerId,at:SimTime)->Option<PriorMarriage> {
        let events=&self.marriages[player.index()];
        let end=events.partition_point(|(time,_)|*time<at);
        end.checked_sub(1).and_then(|index|events[index].1.into_iter().flatten().find(|entry|entry.late!=spouse))
    }
}
enum AnchorMode {Whole,Dense,Lookup}
struct LifeContextBuilder {attempts:HashMap<(PlayerId,i32),SimTime>,marriages:Vec<Vec<PriorMarriage>>,anchors:Vec<highlights::FeelingAnchor>,widowed:Vec<(EventId,PlayerId)>,mode:AnchorMode}
impl LifeContextBuilder {
    fn new(world:&World)->Self {
        let mode=if !world.chronicle.is_sealed() {AnchorMode::Whole} else if world.chronicle.resident()==world.chronicle.len()-world.chronicle.first_recent() {AnchorMode::Dense} else {AnchorMode::Lookup};
        Self {attempts:HashMap::new(),marriages:vec![Vec::new();world.players.len()],anchors:Vec::with_capacity(world.chronicle.len()),widowed:Vec::new(),mode}
    }
    fn push(&mut self,content:&Content,position:usize,event:&ChronicleEvent) {
            if matches!(self.mode,AnchorMode::Dense)&&event.id.index()!=position {self.mode=AnchorMode::Lookup;self.anchors.clear();self.widowed.clear();}
            if !matches!(self.mode,AnchorMode::Lookup) {
                self.anchors.push(highlights::FeelingAnchor::at(position,Some(event)));
                if event.id.index()==position&&content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Widowed) {
                    if let Some(actor)=event.actors.get(1) {self.widowed.push((event.id,*actor));}
                }
            }
            if content.chronicle_kinds[event.kind.index()].name=="boss-attempt" {
                for actor in named_once(event) {self.attempts.entry((actor,event.value)).and_modify(|at|*at=(*at).min(event.time)).or_insert(event.time);}
            }
            let name=content.runtime.chronicle_name(event.kind);
            if !matches!(name,Some(ChronicleName::Widowed|ChronicleName::Separated)) {return;}
            for player in named_once(event).take(2) {
                if event.actors.first()!=Some(&player)&&event.actors.get(1)!=Some(&player) {continue;}
                if name==Some(ChronicleName::Widowed)&&event.actors.first()!=Some(&player) {continue;}
                if let Some(late)=event.actors.iter().copied().find(|&id|id!=player) {
                    self.marriages[player.index()].push(PriorMarriage {position,late,at:event.time,widowed:name==Some(ChronicleName::Widowed)});
                }
            }
    }
    fn finish(self,world:&World,content:&Content)->LifeContext {
        let Self {attempts,marriages,mut anchors,mut widowed,mode}=self;
        if matches!(mode,AnchorMode::Lookup)||matches!(mode,AnchorMode::Dense)&&anchors.len()!=world.chronicle.len() {
            anchors.clear();widowed.clear();
            let mut reader=world.chronicle.reader();
            for position in 0..world.chronicle.len() {
                let event=reader.get(position).filter(|event|event.id.index()==position);
                anchors.push(highlights::FeelingAnchor::at(position,event));
                if let Some(event)=event.filter(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Widowed)) {
                    if let Some(actor)=event.actors.get(1) {widowed.push((event.id,*actor));}
                }
            }
        }
        let marriages=marriages.into_iter().map(|mut events| {
            events.sort_unstable_by_key(|event|event.at);
            let mut best:[Option<PriorMarriage>;2]=[None,None];
            events.into_iter().map(|event| {
                let mut choices=[best[0],best[1],Some(event)];
                choices.sort_unstable_by_key(|choice|std::cmp::Reverse(choice.map(|entry|entry.position)));
                best=[choices[0],choices.into_iter().flatten().find(|entry|Some(entry.late)!=choices[0].map(|first|first.late))];
                (event.at,best)
            }).collect()
        }).collect();
        LifeContext {attempts,marriages,anchors,widowed}
    }
}
#[derive(Clone,Copy)]
enum CauseTarget {MisinformationHarm(PlayerId),TurningPoint}
impl CauseTarget {
    fn matches_kind(self,kind:&str)->bool {
        match self {Self::MisinformationHarm(_)=>kind=="misinformation-harm",Self::TurningPoint=>matches!(kind,"death"|"near-death"|"commitment-broken")}
    }
    fn matches_event(self,content:&Content,event:&ChronicleEvent)->bool {
        self.matches_kind(&content.chronicle_kinds[event.kind.index()].name)&&match self {Self::MisinformationHarm(player)=>event.actors.contains(&player),Self::TurningPoint=>true}
    }
}
#[cfg(test)]
thread_local! {static READER_CAUSES:std::cell::Cell<bool>=const {std::cell::Cell::new(false)};}
struct Context<'a> {
    world:&'a World,reader:RefCell<a2_model::chronicle::ChronicleReader<'a>>,content:&'a Content,templates:HashMap<&'a str,&'a a2_content::TemplateDef>,
    #[cfg(test)]
    events:&'a [Vec<(&'a ChronicleEvent,i64)>],
    promise_outcomes:fare::PromiseOutcomes,
    nerve:nerve::NerveIndex,
    life_context:LifeContext,
    recall:&'a [BTreeSet<EventId>],
    own:highlights::FeelingIndex,
    stories:&'a [StoryLine],
    promoted:&'a [crate::fights::Promoted],
    causes:history::Causes<'a>,
    /// The floors completed by the time of this history, in the order they fell.
    clears:Vec<crate::floors::Clear>,
    /// What each person's days came to.
    ledgers:work::Ledgers,
    outings:crate::outings::Outings<'a>,
    /// What each marriage was before and after the wedding.
    couples:couple::Couples,
    /// The least a highlight that need not be told scores.
    floor:i32,
    /// For each kind of event by its place in the pack, whether a life story reads lines from it (`READ_KINDS`).
    reads:Vec<bool>,
    cognition:&'a HashMap<EventId,CognitiveChoice>,
}
impl Context<'_> {
    fn kind(&self,event:&ChronicleEvent)->&str {&self.content.chronicle_kinds[event.kind.index()].name}
    /// Whether an event is a vow broken, which the wedding's line tells.
    fn is_vow_broken(&self,id:EventId)->bool {self.event_kind(id).is_some_and(|kind|self.content.chronicle_kinds[kind.index()].name=="fidelity-breached")}
    fn is_wedding(&self,id:EventId)->bool {self.event_kind(id).is_some_and(|kind|self.content.chronicle_kinds[kind.index()].name=="wedding")}
    /// What the telling pack says an event of this kind puts at risk for those it happens to.
    fn stakes(&self,event:&ChronicleEvent)->u16 {self.kind_stakes(event.kind)}
    fn kind_stakes(&self,kind:ChronicleKindId)->u16 {self.world.telling.words.stakes.get(kind.index()).copied().unwrap_or(0)}
    fn event_anchor(&self,id:EventId)->Option<&highlights::FeelingAnchor> {self.life_context.anchors.get(id.index()).filter(|anchor|anchor.kind.is_some())}
    fn event_kind(&self,id:EventId)->Option<ChronicleKindId> {self.event_anchor(id).and_then(|anchor|anchor.kind)}
    fn direct_causes(&self,id:EventId)->Vec<EventId> {if self.event_kind(id).is_some() {self.causes.direct_ids_at(id.index())} else {Vec::new()}}
    fn authored(&self,name:&str)->&a2_content::TemplateDef {self.templates.get(name).unwrap_or_else(||panic!("missing biography presentation template {name}"))}
    /// Whether the pack has words for a kind of line: a pack that has none does not tell it.
    fn has(&self,name:&str)->bool {self.templates.contains_key(name)}
    /// The template with each `{token}` replaced by its value, which keeps what it names.
    fn template(&self,name:&str,values:&[(&str,Told)])->Told {self.filled(name,&self.authored(name).text,values)}
    fn filled(&self,name:&str,text:&str,values:&[(&str,Told)])->Told {
        let mut rest=text;
        let mut told=Told::default();
        while let Some(open)=rest.find('{') {
            let close=open+rest[open..].find('}').unwrap_or_else(||panic!("unclosed biography template token in {name}"));
            let token=&rest[open..=close];
            let value=&values.iter().find(|(known,_)|*known==token).unwrap_or_else(||panic!("unresolved biography template token {token} in {name}")).1;
            // An "a" before a filled-in noun takes the noun's sound, which the template could not know.
            told.push(a2_base::prose::agree_trailing(&rest[..open],&value.text).as_str());
            told.push(value.clone());
            rest=&rest[close+1..];
        }
        told.push(rest);told
    }
    /// A line said with `template`.
    fn told(&self,from:SimTime,to:SimTime,template:&'static str,values:Vec<(&'static str,Told)>,evidence:Vec<EventId>)->Telling {
        let lead=evidence.first().and_then(|id|self.event(*id));
        self.told_with_lead(from,to,template,values,evidence,lead.as_deref().map(|event|(event.kind,event.value,event.second)))
    }
    fn told_with_lead(&self,from:SimTime,to:SimTime,template:&'static str,values:Vec<(&'static str,Told)>,evidence:Vec<EventId>,lead:Option<(ChronicleKindId,i32,Option<i32>)>)->Telling {
        // Where the pack has several wordings of a line, the event or the figures choose one, and always the same.
        let key=evidence.first().map_or(0,|event|event.0).wrapping_add(u32::try_from(values.iter().map(|(_,value)|value.text.len()).sum::<usize>()).unwrap_or(0));
        let wording=self.wording(template,key);
        let told=self.template(&wording,&values);
        let repeat=lead.map_or_else(String::new,|(kind,value,second)|format!("{template}|{}|{}|{}",kind.0,value,second.unwrap_or(-1)));
        Telling {line:BiographyLine {from,to,text:told.text,mentions:told.mentions,evidence,tally:false,felt:None},kind:template,values,repeat,count:1}
    }
    /// A line said with `template` from the person's own totals, which rest on no event.
    fn tallied(&self,from:SimTime,to:SimTime,template:&'static str,values:Vec<(&'static str,Told)>)->Telling {
        let mut told=self.told(from,to,template,values,Vec::new());
        told.line.tally=true;
        told
    }
    /// The wording of a template that `key` chooses among its numbered wordings (`-2`, `-3`, ...) and itself.
    fn wording(&self,name:&str,key:u32)->String {
        let count=1+(2..).take_while(|number|self.templates.contains_key(format!("{name}-{number}").as_str())).count();
        let at=usize::try_from(key).expect("a key fits")%count;
        if at==0 {name.to_owned()} else {format!("{name}-{}",at+1)}
    }
    /// A count as a reader says it: in a word up to three, which the pack writes, and in figures past those. A
    /// quantity word such as "several" or "many" stands in for a figure a line does not tell, and is not used.
    fn count(&self,count:usize)->Told {
        if count<=3 {return self.templates.get(format!("biography-count-{count}").as_str()).map_or_else(||count.to_string().into(),|word|word.text.as_str().into());}
        grouped(count).into()
    }
    /// How often, as the pack says it: in a word of its own where it has one, and by the count otherwise.
    fn times(&self,count:usize)->Told {
        match self.templates.get(format!("biography-times-{count}").as_str()) {Some(word)=>word.text.as_str().into(),None=>self.template("biography-times",&[("{count}",self.count(count))])}
    }
    /// A row as the pack joins one, the last of it joined differently where `closed`.
    fn joined(&self,parts:Vec<Told>,closed:bool)->Told {
        let last=if closed {parts.len().saturating_sub(1)} else {parts.len()};
        let mut row=Told::default();
        for (index,part) in parts.into_iter().enumerate() {
            if index>0 {row.push(self.template(if index==last {"biography-list-last-separator"} else {"biography-list-separator"},&[]));}
            row.push(part);
        }
        row
    }
    /// Everything of a row, each part in full.
    fn row(&self,parts:impl IntoIterator<Item=Told>)->Told {self.joined(parts.into_iter().collect(),true)}
    fn list(&self,parts:impl IntoIterator<Item=Told>)->Told {
        let mut parts:Vec<Told>=parts.into_iter().collect();
        let has_more=parts.len()>MAX_LISTED;parts.truncate(MAX_LISTED);
        if has_more {self.template("biography-list-more",&[("{listed}",self.joined(parts,false))])} else {self.joined(parts,true)}
    }
    /// Several lines of one kind in one life said as one, where the kind has a counted form:
    /// from the first of them to the last and resting on all of them. Each thing the single
    /// lines named is named once, as a row; `{count}` and `{times}` say how many there were.
    /// A line of a kind with no counted form stands alone, as do the frames of a working life.
    fn merged(&self,candidates:Vec<Candidate>)->Vec<Candidate> {
        let mut kinds=BTreeMap::<&'static str,Vec<Candidate>>::new();let mut out=Vec::new();
        for candidate in candidates {
            if candidate.role!=Role::Event||self.templates.get(candidate.line.kind).is_none_or(|template|template.many.is_none()) {out.push(candidate);} else {kinds.entry(candidate.line.kind).or_default().push(candidate);}
        }
        for (kind,mut several) in kinds {
            if several.len()==1 {out.extend(several.pop());continue;}
            several.sort_by_key(|candidate|(candidate.line.from,candidate.line.evidence.clone()));
            let mut tokens:Vec<&'static str>=Vec::new();
            for (token,_) in several.iter().flat_map(|candidate|&candidate.line.values) {if !tokens.contains(token) {tokens.push(token);}}
            let mut values:Vec<(&'static str,Told)>=tokens.into_iter().map(|token|{
                let mut named:Vec<Told>=Vec::new();
                for value in several.iter().filter_map(|candidate|candidate.line.values.iter().find(|(known,_)|*known==token)) {if !named.iter().any(|known|known.text==value.1.text) {named.push(value.1.clone());}}
                // Inside a line that gathers many, a row of people is named, a row of places is only counted past two, and
                // a row of causes or marks is its first two: no list holds a list.
                let of_people=named.iter().any(|value|value.mentions.iter().any(|mention|matches!(mention.entity,Entity::Player(_))));
                let of_places=!named.is_empty()&&named.iter().all(|value|value.mentions.iter().any(|mention|matches!(mention.entity,Entity::Location(_))));
                // Each single line named a row of people itself: the one row is everyone those named, once.
                let people:Vec<PlayerId>=if of_people {let mut found=Vec::new();for value in &named {for mention in &value.mentions {if let Entity::Player(who)=mention.entity {if !found.contains(&who) {found.push(who);}}}}found} else {Vec::new()};
                (token,if of_people {self.list(people.into_iter().map(|who|self.player(who)))} else if named.len()<=2 {self.list(named)} else if of_places {self.template("biography-places-several",&[("{count}",self.count(named.len()))])} else {named.truncate(2);self.joined(named,true)})
            }).collect();
            // Of many breaks of nerve, the one that weighed most is told, with how many there were: its cause, its place and the mark it left.
            if TOLD_BY_THE_HEAVIEST.contains(&kind) {
                let heaviest=several.iter().max_by_key(|candidate|(candidate.score,std::cmp::Reverse(candidate.line.from))).expect("several lines");
                for (token,told) in &mut values {
                    if let Some((_,own))=heaviest.line.values.iter().find(|(known,_)|known==token) {*told=own.clone();}
                }
            }
            values.push(("{count}",self.count(several.len())));values.push(("{times}",self.times(several.len())));
            if kind=="biography-grief" {self.closest_mourned(&several,&mut values);}
            let key=several[0].line.evidence.first().map_or(0,|event|event.0).wrapping_add(u32::try_from(several.len()).unwrap_or(0));
            let wording=self.wording(kind,key);
            // A wording without a counted form of its own uses the base template's.
            let many=self.authored(&wording).many.as_deref().or(self.authored(kind).many.as_deref()).expect("only a kind with a counted form is gathered");
            let told=self.filled(kind,many,&values);
            let mut evidence=Vec::new();
            for id in several.iter().flat_map(|candidate|&candidate.line.evidence) {if !evidence.contains(id) {evidence.push(*id);}}
            let (from,to)=(several.iter().map(|candidate|candidate.line.from).min().expect("several lines"),several.iter().map(|candidate|candidate.line.to).max().expect("several lines"));
            out.push(Candidate {line:Telling {line:BiographyLine {from,to,text:told.text,mentions:told.mentions,evidence,tally:false,felt:None},kind,values,repeat:String::new(),count:several.iter().map(|candidate|candidate.line.count).sum()},
                theme:several[0].theme,score:several.iter().map(|candidate|candidate.score).max().expect("several lines"),mandatory:several.iter().any(|candidate|candidate.mandatory),role:Role::Event});
        }
        out
    }
    /// Several mournings in a life are one line that names the person it was heaviest for: the dead they were a friend of, then the one they
    /// knew best, and then the one they were warmest to. Three or more are counted, and only that one is named.
    fn closest_mourned(&self,mournings:&[Candidate],values:&mut Vec<(&'static str,Told)>) {
        let mut dead:Vec<(PlayerId,PlayerId)>=mournings.iter().filter_map(|mourning|self.lead(&mourning.line.line)).filter_map(|event|Some((*event.actors.first()?,*event.actors.get(1)?))).collect();
        dead.sort_unstable();dead.dedup();
        let closeness=|(mourner,gone):&(PlayerId,PlayerId)|self.world.players[mourner.index()].relations.iter().find(|edge|edge.to==*gone).map_or((false,0,0),|edge|(edge.friend,i32::from(edge.familiarity.get()),i32::from(edge.affinity.get())));
        dead.sort_by_key(|pair|(std::cmp::Reverse(closeness(pair)),pair.1));
        let people:Vec<Told>=dead.iter().map(|(_,gone)|self.player(*gone)).collect();
        let said=if people.len()>=MIN_COUNTED_MOURNED {
            let count=self.count(people.len());
            self.template("biography-grief-closest",&[("{count}",count),("{closest}",people[0].clone())])
        } else {self.row(people)};
        match values.iter_mut().find(|(token,_)|*token=="{other}") {Some(slot)=>slot.1=said,None=>values.push(("{other}",said))}
    }
    /// Whether the person's death was in the place and within the hour of an event: the fight it records is the one they died in.
    fn died_in(&self,player:PlayerId,event:&ChronicleEvent)->bool {
        let Life::Dead {event:death,..}=self.world.players[player.index()].life else {return false;};
        let death=self.event_at(death.index()).expect("death event is recorded");
        death.location==event.location&&death.time.0.abs_diff(event.time.0)<=DEATH_IN_FIGHT_MINUTES
    }
    fn event_at(&self,at:usize)->Option<Cow<'_,ChronicleEvent>> {
        if let Some(event)=self.world.chronicle.get(at) {return Some(Cow::Borrowed(event));}
        self.reader.borrow_mut().get(at).cloned().map(Cow::Owned)
    }
    fn event(&self,id:EventId)->Option<Cow<'_,ChronicleEvent>> {self.event_at(id.index()).filter(|event|event.id==id)}
    /// The event a line is chiefly about: the first it rests on.
    fn lead(&self,line:&BiographyLine)->Option<Cow<'_,ChronicleEvent>> {self.event(*line.evidence.first()?)}
    /// Whether an event is a recorded reaction of the person it happened to.
    #[cfg(test)]
    fn is_reaction(&self,event:&ChronicleEvent)->bool {self.reaction_kind(event.kind)}
    fn reaction_kind(&self,kind:ChronicleKindId)->bool {
        matches!(self.content.runtime.chronicle_name(kind),Some(ChronicleName::Broke|ChronicleName::Held|ChronicleName::Grief|ChronicleName::Heartened|ChronicleName::NerveBroken|ChronicleName::NerveMended|ChronicleName::TurnedBack|ChronicleName::PushedOn|ChronicleName::Confided))
    }
    /// How many distinct things beyond who and where a line names: a monster, a boss, something carried, and another person.
    fn named(&self,player:PlayerId,line:&BiographyLine)->usize {
        let mut things:Vec<Entity>=Vec::new();let mut others=false;
        for mention in &line.mentions {
            match mention.entity {
                Entity::Player(who)=>others|=who!=player,
                Entity::Kind(_)|Entity::Monster(_)|Entity::Boss(_)|Entity::Gear(_)=>if !things.contains(&mention.entity) {things.push(mention.entity);},
                _=>{},
            }
        }
        things.len()+usize::from(others)
    }
    /// How a candidate stands among its life's: the four parts of its score, less what earlier lives were told of the same thing.
    fn entry(&self,player:PlayerId,candidate:&Candidate,repeats:&Repeats)->highlights::Entry {
        let line=&candidate.line.line;
        let lead=line.evidence.first().and_then(|id|self.event_kind(*id));
        let reaction=lead.is_some_and(|kind|self.reaction_kind(kind)||self.felt_near(player,line).is_some());
        let trivia=if candidate.theme.is_trivia() {weigh::TRIVIA_PENALTY} else {0};
        let parts=highlights::Parts {
            surprise:highlights::Parts::surprise_of(candidate.score),
            // A story rests on several events and puts at stake the most any of them did; any other line is about the one it leads with.
            stakes:if matches!(candidate.line.kind,RECOGNISED|KEPT_FIGHT) {line.evidence.iter().filter_map(|id|self.event_kind(*id)).map(|kind|i32::from(self.kind_stakes(kind))).max().unwrap_or(0)} else {lead.map_or(0,|kind|i32::from(self.kind_stakes(kind)))},
            specificity:highlights::Parts::specificity_of(self.named(player,line)),
            emotion:if reaction {weigh::EMOTION} else {0},
            discount:highlights::Parts::discount_of(repeats.earlier(candidate))+trivia,
        };
        highlights::Entry {parts,family:candidate.theme as u8,mandatory:candidate.mandatory,order:(line.from.0,line.evidence.first().map_or(u32::MAX,|id|id.0))}
    }
    /// What the telling pack says of an event the person must have told or counted: it put a life, a
    /// limb, a home or a bond at stake for them. A death someone else met is the other's to tell.
    fn owed(&self,candidate:&Candidate)->bool {
        candidate.role==Role::Event&&candidate.line.kind!="biography-other-death"&&candidate.line.evidence.first().and_then(|id|self.event_kind(*id)).is_some_and(|kind|self.kind_stakes(kind)>=weigh::MANDATORY_STAKES)
    }
    /// Whether an event must be told one by one: a death, a marriage and its end, a mourning, a
    /// break of nerve, or anything that put a life, a limb or a home at stake and was
    /// notable in its world. What else put something at stake competes with the rest, and is
    /// counted if it is not told.
    fn must(&self,event:&ChronicleEvent,score:i64)->bool {
        let stakes=self.stakes(event);
        matches!(self.content.runtime.chronicle_name(event.kind),Some(ChronicleName::Wedding|ChronicleName::Widowed|ChronicleName::Separated|ChronicleName::Grief|ChronicleName::Broke))
            ||stakes>=weigh::MANDATORY_STAKES&&(stakes>=weigh::MANDATORY_ALWAYS||score>=weigh::NOTABLE_SCORE)
    }
    /// What a life tells of everything that could be told of it: the few events that put the
    /// most at stake for the person, whatever else is there; then the highest scores among the rest
    /// that reach the floor, one to a family; one line of the person's working life; and a count of
    /// every event that put something at stake and is not told one by one. A life with nothing
    /// above the floor is told plainly, and nothing is added to fill spare space. The booleans mark
    /// the turns that cut a life into chapters.
    fn choose(&self,player:PlayerId,candidates:Vec<Candidate>,repeats:&Repeats,used:&mut BTreeMap<String,i64>)->Vec<shape::Placed> {
        let (mut events,others):(Vec<_>,Vec<_>)=candidates.into_iter().partition(|candidate|candidate.role==Role::Event);
        // A death the story program told with its circumstances is told so, and not twice; a line of a fight that rests on the death is the same fact again.
        if let Life::Dead {event:death,..}=self.world.players[player.index()].life {
            let story=events.iter().position(|candidate|candidate.line.kind==RECOGNISED&&candidate.line.evidence.contains(&death));
            if let Some(story)=story {events[story].mandatory=true;}
            events.retain(|candidate|!candidate.line.evidence.contains(&death)||candidate.line.kind==RECOGNISED||candidate.line.kind!=KEPT_FIGHT&&candidate.line.evidence.first()==Some(&death)&&story.is_none());
        }
        let recall=&self.recall[player.index()];
        let priorities:Vec<BTreeSet<EventId>>=events.iter().map(|candidate|candidate.line.line.evidence.iter().filter(|event|recall.contains(event)).copied().collect()).collect();
        for (candidate,priority) in events.iter_mut().zip(&priorities) {candidate.mandatory|=!priority.is_empty();}
        let entries:Vec<highlights::Entry>=events.iter().map(|candidate|self.entry(player,candidate,repeats)).collect();
        // A line that tells nothing another does not is the same thing told twice: the one that tells more stays, and between
        // equals the better. A death, a wedding and a floor's fall stand in their own words whatever else tells them.
        let key=|at:usize|(entries[at].mandatory,entries[at].parts.total());
        let stands=|candidate:&Candidate|candidate.line.kind.starts_with("biography-death")||candidate.line.kind.starts_with("biography-wedding")||candidate.line.kind.starts_with("biography-boss-clear");
        let kept:Vec<usize>=(0..events.len()).filter(|&at|{
            let line=&events[at].line.line;
            events[at].theme==Theme::Cognition||line.evidence.is_empty()||stands(&events[at])||!(0..events.len()).any(|other|other!=at&&{
                let wider=&events[other].line.line;
                line.evidence.iter().all(|id|wider.evidence.contains(id))&&(wider.evidence.len()>line.evidence.len()||key(other)>key(at)||key(other)==key(at)&&other<at)
            })
        }).collect();
        let mut chosen=highlights::select_by_recall(&kept.iter().map(|at|entries[*at]).collect::<Vec<_>>(),&kept.iter().map(|at|priorities[*at].clone()).collect::<Vec<_>>(),weigh::MAX_MANDATORY,weigh::MAX_LIFE_HIGHLIGHTS,self.floor);
        let mut caused=BTreeSet::new();
        for selected in &chosen.told {
            let candidate=&events[kept[*selected]];
            if candidate.theme==Theme::Cognition {continue;}
            for id in &candidate.line.evidence {
                caused.extend(self.direct_causes(*id));
            }
        }
        let linked=kept.iter().enumerate().filter(|(position,at)|events[**at].theme==Theme::Cognition&&!chosen.told.contains(position)&&caused.contains(&events[**at].line.evidence[0]))
            .map(|(_,at)|*at).max_by_key(|at|(entries[*at].parts.total(),std::cmp::Reverse(entries[*at].order)));
        if let Some(pursuit)=linked {
            let position=kept.iter().position(|at|*at==pursuit).expect("a pursuit remains eligible");
            if chosen.told.len()<weigh::MAX_LIFE_HIGHLIGHTS {chosen.told.push(position);}
            else {
                let replace=chosen.told.iter().enumerate().filter(|(_,at)|!entries[kept[**at]].mandatory)
                    .min_by_key(|(_,at)|(entries[kept[**at]].parts.total(),entries[kept[**at]].order)).map(|(slot,_)|slot)
                    .expect("a selection below the life highlight limit has a non-mandatory slot");
                chosen.told[replace]=position;
            }
            chosen.told.sort_unstable();
        }
        let mut events:Vec<Option<Candidate>>=events.into_iter().map(Some).collect();
        let mut out:Vec<Placed>=Vec::new();
        // Two lines are joined by a cause only where each is one event told in one sentence in the pack's own words.
        let place=|candidate:Candidate|->Placed {
            let joinable=candidate.role==Role::Event&&!matches!(candidate.line.kind,RECOGNISED|KEPT_FIGHT)&&candidate.line.count==1&&candidate.line.evidence.len()==1&&!candidate.line.tally
                &&!candidate.line.text.trim_end_matches('.').contains(". ");
            Placed {turn:matches!(candidate.theme,Theme::Career|Theme::Nerve),joinable,line:candidate.line.line}
        };
        let mut stakes_told=0;
        for at in &chosen.told {
            let candidate=events[kept[*at]].take().expect("a chosen line is chosen once");
            if self.owed(&candidate) {stakes_told+=candidate.line.count;}
            out.push(place(candidate));
        }
        // Everything that put something at stake and is not told one by one is counted, where one figure of it is the point.
        let counted:Vec<Candidate>=kept.iter().filter_map(|at|events[*at].take_if(|candidate|self.owed(candidate))).collect();
        let rest=self.rest(player,&counted,stakes_told);
        // The working life: the most telling frame of how they got by, and where there is none and nothing else is told, the plainest fact about the whole life.
        // A frame already told to earlier lives about the same place counts for a little less, so that a world is told several ways of getting by.
        let worth=|candidate:&&Candidate|(candidate.score-weigh::WORKING_REPEAT*used.get(&candidate.line.repeat).copied().unwrap_or(0).min(weigh::WORKING_REPEAT_CAP),std::cmp::Reverse(candidate.line.kind));
        // How they got by closes a life only where it marks the person: a record, or a trade. Bookkeeping about where they talked and what they
        // traded is told only of a life with nothing else to tell.
        let working=others.iter().filter(|candidate|candidate.role==Role::Working&&(out.is_empty()||marks_the_person(candidate.line.kind))).max_by_key(worth);
        let working=working.or_else(||if out.is_empty() {others.iter().filter(|candidate|candidate.role==Role::Filler).max_by_key(|candidate|(candidate.score,std::cmp::Reverse(candidate.line.kind)))} else {None});
        if let Some(working)=working {*used.entry(working.line.repeat.clone()).or_default()+=1;}
        // A life with something recorded and nothing above the floor still says its best.
        if out.is_empty()&&working.is_none() {
            if let Some(at)=(0..events.len()).filter(|at|events[*at].is_some()).max_by_key(|at|(entries[*at].parts.total(),std::cmp::Reverse(entries[*at].order))) {
                out.extend(events[at].take().map(place));
            }
        }
        // What could not be told one by one is told where it began, among the rest, and not as a closing tally.
        out.extend(rest.map(|rest|Placed {line:rest,turn:false,joinable:false}));
        out.sort_by_key(|placed|(placed.line.from,placed.line.evidence.first().copied().unwrap_or(EventId(u32::MAX))));
        self.lead_first(player,&mut out);
        // How they got by, where it is told, comes after what happened to them.
        out.extend(working.map(|working|Placed {line:working.line.line.clone(),turn:false,joinable:false}));
        out
    }
    /// Whether an event is a turn of a marriage, and what it put at stake, for the events a life leads with: a wedding, a
    /// widowing, a parting, a vow broken, and a floor's lord brought down.
    fn leading(&self,player:PlayerId,event:&ChronicleEvent)->Option<(bool,u16)> {
        match self.content.runtime.chronicle_name(event.kind)? {
            ChronicleName::Wedding|ChronicleName::Widowed|ChronicleName::Separated=>event.actors.contains(&player).then(||(true,self.stakes(event))),
            // A vow broken is the marriage's of the one who broke it and of the spouse it was broken against, who is not among the event's actors.
            ChronicleName::FidelityBreached=>(event.actors.first()==Some(&player)||self.world.marriages.iter().any(|bond|i64::from(bond.id.0)==i64::from(event.value)&&bond.other(player).is_some())).then(||(true,self.stakes(event))),
            ChronicleName::BossCleared=>Some((false,self.stakes(event))),
            _=>None,
        }
    }
    /// A life leads with the heaviest turn it has, by what it put at stake and then which came last: all of its marriage, in
    /// the order it happened, or the lord it helped bring down. The rest follows in the order it happened.
    fn lead_first(&self,player:PlayerId,lines:&mut Vec<Placed>) {
        let leads=|placed:&Placed|placed.line.evidence.iter().filter_map(|id| {
            let kind=self.event_kind(*id)?;
            match self.content.runtime.chronicle_name(kind)? {
                ChronicleName::BossCleared=>Some((false,self.kind_stakes(kind))),
                ChronicleName::Wedding|ChronicleName::Widowed|ChronicleName::Separated|ChronicleName::FidelityBreached=>self.event(*id).and_then(|event|self.leading(player,&event)),
                _=>None,
            }
        }).collect::<Vec<_>>();
        let Some((best,_))=lines.iter().enumerate().filter_map(|(at,placed)|leads(placed).into_iter().map(|(_,stakes)|stakes).max().map(|stakes|(at,(stakes,placed.line.from)))).max_by_key(|(_,rank)|*rank) else {return;};
        let of_marriage=|placed:&Placed|leads(placed).iter().any(|(marriage,_)|*marriage);
        let marriage_leads=of_marriage(&lines[best]);
        let (front,back):(Vec<_>,Vec<_>)=std::mem::take(lines).into_iter().enumerate().partition(|(at,placed)|*at==best||marriage_leads&&of_marriage(placed));
        lines.extend(front.into_iter().chain(back).map(|(_,placed)|placed));
    }
    /// The turns that put something at stake and were not told one by one, said as a count where one figure of them is the
    /// point: at least `MIN_REST_FIGURE`, and half of everything in the life that put something at stake. The kind there
    /// is most of is named, and the one it was most to or from where there is one.
    fn rest(&self,player:PlayerId,counted:&[Candidate],stakes_told:usize)->Option<BiographyLine> {
        let total=stakes_told+counted.iter().map(|candidate|candidate.line.count).sum::<usize>();
        let mut kinds=BTreeMap::<&'static str,Vec<&Candidate>>::new();
        for candidate in counted {kinds.entry(candidate.line.kind).or_default().push(candidate);}
        let figure=|group:&Vec<&Candidate>|group.iter().map(|candidate|candidate.line.count).sum::<usize>();
        let (kind,group)=kinds.into_iter().max_by_key(|(kind,group)|(figure(group),std::cmp::Reverse(*kind)))?;
        let count=figure(&group);
        let phrase=format!("{kind}-rest");
        if count<MIN_REST_FIGURE||count*REST_SHARE_OF<total||!self.has(&phrase) {return None;}
        let mut evidence=Vec::new();
        for id in group.iter().flat_map(|candidate|&candidate.line.evidence) {if !evidence.contains(id) {evidence.push(*id);}}
        let (from,to)=(group.iter().map(|candidate|candidate.line.from).min()?,group.iter().map(|candidate|candidate.line.to).max()?);
        let most_phrase=format!("{phrase}-most");
        let most=if self.has(&most_phrase) {
            let mut people=BTreeMap::<PlayerId,usize>::new();
            for id in &evidence {
                let Some(event)=self.event(*id) else {continue;};
                let others:Vec<PlayerId>=if event.actors.first()==Some(&player) {event.actors[1..].to_vec()} else {event.actors.first().copied().into_iter().collect()};
                for who in others.into_iter().filter(|who|*who!=player) {*people.entry(who).or_default()+=1;}
            }
            let mut ranked:Vec<(PlayerId,usize)>=people.into_iter().collect();
            ranked.sort_by_key(|(who,times)|(std::cmp::Reverse(*times),*who));
            ranked.first().copied().filter(|(_,times)|*times>=MIN_MOST_OFTEN&&ranked.get(1).is_none_or(|(_,next)|next<times))
        } else {None};
        let said=match most {
            Some((who,_))=>self.template(&most_phrase,&[("{times}",self.times(count)),("{other}",self.player(who))]),
            None=>self.template(&phrase,&[("{times}",self.times(count))]),
        };
        let told=capitalised(self.template(REST,&[("{parts}",said)]));
        Some(BiographyLine {from,to,text:told.text,mentions:told.mentions,evidence,tally:false,felt:None})
    }
    /// What a recognised story is when lives are compared: the storylet and the people it names beside the person.
    fn story_repeat(&self,player:PlayerId,story:&StoryLine)->String {
        let mut named:Vec<u32>=story.told.mentions.iter().filter_map(|mention|match mention.entity {Entity::Player(who) if who!=player=>Some(who.0),_=>None}).collect();
        named.sort_unstable();named.dedup();
        format!("story|{}|{named:?}",story.pattern)
    }
    /// What the person's death was of, read as every teller of a death reads it. `None` where the pack names no cause.
    fn death_of(&self,player:PlayerId,death:&ChronicleEvent)->Option<Killer> {
        if !matches!(self.world.players[player.index()].life,Life::Dead {event,..} if event==death.id) {return None;}
        match crate::why::death_cause(self.world,self.content,player)? {
            crate::why::DeathCause::Monster(monster)=>Some(Killer::Creature(monster)),
            crate::why::DeathCause::Boss(boss)=>Some(Killer::Boss(boss)),
            crate::why::DeathCause::Event(cause)=>match self.kind(self.event(cause)?.as_ref()) {"trap-sprung"=>Some(Killer::Trap),"bled-out"=>Some(Killer::Bleeding),"died-of-infection"=>Some(Killer::Infection),_=>None},
            crate::why::DeathCause::Unnamed=>None,
        }
    }
    fn player(&self,player:PlayerId)->Told {Told::naming(history::player_name(self.world,self.content,player),Entity::Player(player))}
    /// Who a person was, in one line: the life they had outside, the two things most marked
    /// in them, and what they fear if they fear anything. Most marked is the highest level
    /// among where they lean on each temperament axis and the gifts and flaws they hold;
    /// a tie goes to the lower trait id. Every word of it is the pack's, in lower case.
    fn opening(&self,player:PlayerId)->Told {
        let (content,person)=(self.content,&self.world.players[player.index()]);
        let named=|kind:TraitId,word:&str|Told::naming(&word.to_lowercase(),Entity::Trait(kind));
        let mut marked:Vec<(u8,TraitId,Told)>=person.traits.iter().filter_map(|(axis,value)|character::temperament_word(content,*axis,*value).map(|(word,level)|(level,*axis,named(*axis,word)))).collect();
        let mut fears=Vec::new();
        for &(kind,level) in &person.sheet.traits {
            let def=&content.traits[kind.index()];
            match def.family {
                TraitFamily::Gift|TraitFamily::Flaw=>marked.push((level,kind,named(kind,character::word(def,level)))),
                TraitFamily::Fear=>fears.push((level,kind,named(kind,character::word(def,level)))),
                _=>{},
            }
        }
        for held in [&mut marked,&mut fears] {held.sort_by_key(|(level,kind,_)|(std::cmp::Reverse(*level),*kind));}
        let traits=self.list(marked.into_iter().take(2).map(|(_,_,told)|told));
        let fear=fears.into_iter().next().map(|(_,_,told)|told);
        let template=match (traits.text.is_empty(),fear.is_some()) {(false,true)=>"biography-opening-marked-afraid",(false,false)=>"biography-opening-marked",(true,true)=>"biography-opening-afraid",(true,false)=>"biography-opening"};
        self.template(template,&[("{background}",character::first_line(content,person.sheet.background,person.sheet.age).into()),("{traits}",traits),("{fear}",fear.unwrap_or_default())])
    }
    /// The named place an event of a home is about, which such an event carries as its value.
    fn dwelling(&self,event:&ChronicleEvent)->Told {self.content.dwellings[usize::try_from(event.value).expect("a home's chronicle value is its dwelling")].name.as_str().into()}
    /// Everyone an event names but `player`, in the order it names them.
    fn others(&self,event:&ChronicleEvent,player:PlayerId)->Told {self.list(event.actors.iter().filter(|actor|**actor!=player).map(|actor|self.player(*actor)))}
    /// What a recipe makes, named as the thing it is where it is one.
    fn made(&self,recipe:i32)->Told {
        match usize::try_from(recipe).ok().and_then(|id|self.content.recipes.get(id)).map(|recipe|recipe.makes) {
            Some(a2_content::Made::Item(kind))=>Told::naming(&self.content.items[kind.index()].name,Entity::Kind(kind)),
            _=>self.content.recipe_word(recipe).into(),
        }
    }
    /// The thing an event is about, by its kind.
    fn thing(&self,event:&ChronicleEvent)->Told {
        match event.item {Some(item)=>{let kind=self.world.items[item.index()].kind;Told::naming(&self.content.items[kind.index()].name,Entity::Kind(kind))},None=>"something".into()}
    }
    fn place(&self,location:a2_base::ids::LocationId)->Told {Told::naming(&self.content.locations[location.index()].name,Entity::Location(location))}
    fn point(&self,event:&ChronicleEvent,template:&'static str,extra:&[(&'static str,Told)])->Telling {
        let mut values=vec![("{location}",self.place(event.location)),("{value}",event.value.to_string().into())];
        // A line may say which floor it happened on, when the place is a floor's.
        if let Some(floor)=crate::floors::of_location(self.content,event.location) {values.push(("{floor}",floor.number.to_string().into()));}
        values.extend_from_slice(extra);
        let lead=self.event_anchor(event.id).map(|_|event);
        self.told_with_lead(event.time,event.time,template,values,vec![event.id],lead.map(|event|(event.kind,event.value,event.second)))
    }
    fn alive_at(&self,player:PlayerId,event:&ChronicleEvent)->bool {
        match self.world.players[player.index()].life {Life::Alive=>true,Life::Dead {at,event:death}=>(event.time,event.id)<(at,death)}
    }
    // Biographies and patterns use the same durable cause relation.
    fn last_cause(&self,event:&ChronicleEvent,target:CauseTarget)->Option<ChronicleEvent> {
        #[cfg(test)]
        if READER_CAUSES.with(|reader|reader.get()) {
            return match target {
                CauseTarget::MisinformationHarm(player)=>self.last_cause_reader(event,|cause|self.kind(cause)=="misinformation-harm"&&cause.actors.contains(&player)),
                CauseTarget::TurningPoint=>self.last_cause_reader(event,|cause|matches!(self.kind(cause),"death"|"near-death"|"commitment-broken")),
            };
        }
        self.causes.chain_ids(event.id).into_iter().rev().filter(|id|*id!=event.id).find_map(|id| {
            let position=self.causes.position_of(id)?;
            if self.life_context.anchors.get(position).and_then(|anchor|anchor.kind).and_then(|kind|self.content.chronicle_kinds.get(kind.index())).is_some_and(|kind|!target.matches_kind(&kind.name)) {return None;}
            let cause=self.event_at(position)?;
            target.matches_event(self.content,&cause).then(||cause.into_owned())
        })
    }
    #[cfg(test)]
    fn last_cause_reader(&self,event:&ChronicleEvent,accept:impl Fn(&ChronicleEvent)->bool)->Option<ChronicleEvent> {
        self.causes.chain_ids(event.id).into_iter().rev().filter(|id|*id!=event.id).find_map(|id| {
            let position=self.causes.position_of(id)?;
            let cause=self.event_at(position)?;
            accept(&cause).then(||cause.into_owned())
        })
    }
    fn turn(&self,event:&ChronicleEvent,player:PlayerId)->Option<(Telling,Theme)> {
        let kind=self.kind(event);let primary=event.actors.first().copied()?;
        let personal=primary==player;
        match kind {
            "goal-abandoned"|"goal-achieved"|"intention-change" if personal=>{
                let cognition=self.cognition.get(&event.id)?;
                let line=BiographyLine {from:event.time,to:event.time,text:cognition.told.text.clone(),mentions:cognition.told.mentions.clone(),evidence:vec![event.id,cognition.goal],tally:false,felt:None};
                let repeat=format!("{COGNITIVE_CHOICE}|{}|{}|{}",cognition.goal_kind,kind,event.second.unwrap_or(-1));
                Some((Telling {line,kind:COGNITIVE_CHOICE,values:Vec::new(),repeat,count:1},Theme::Cognition))
            }
            "moment-found"|"moment-shared"|"moment-named"|"keepsake-given"=>{
                let moment=self.content.moments.get(usize::try_from(event.value).ok()?)?;
                let mut values=vec![("{moment}",Told::naming(&moment.title,Entity::Moment(moment.id))),("{wonder}",moment.describe.clone().into())];
                let template=match kind {
                    "moment-found" if personal=>"biography-moment-found",
                    "moment-shared" if event.actors.contains(&player)=>{let other=event.actors.iter().copied().find(|&id|id!=player)?;values.push(("{other}",self.player(other)));"biography-moment-shared"},
                    "moment-named" if personal=>{values.push(("{name}",self.world.moments[moment.id.index()].name.clone()?.into()));"biography-moment-named"},
                    "keepsake-given" if event.actors.contains(&player)=>{let other=event.actors.iter().copied().find(|&id|id!=player)?;values.push(("{other}",self.player(other)));values.push(("{thing}",self.thing(event)));if personal {"biography-keepsake-given"}else{"biography-keepsake-received"}},
                    _=>return None,
                };
                Some((self.point(event,template,&values),if kind=="keepsake-given"||kind=="moment-shared" {Theme::Company}else{Theme::Discovery}))
            },
            "picnic"|"picnic-spoiled" if event.actors.contains(&player)=>{
                let moment=self.content.moments.get(usize::try_from(event.value).ok()?)?;
                let food=self.content.items.get(usize::try_from(event.second?).ok()?)?;
                let other=event.actors.iter().copied().find(|&id|id!=player)?;
                Some((self.point(event,if kind=="picnic" {"biography-picnic"}else{"biography-picnic-spoiled"},&[("{moment}",Told::naming(&moment.title,Entity::Moment(moment.id))),("{food}",Told::naming(&food.name,Entity::Kind(food.id))),("{other}",self.player(other))]),Theme::Company))
            },
            "gift-welcomed"|"gift-slighted" if event.actors.contains(&player)=>{
                let other=event.actors.iter().copied().find(|&id|id!=player)?;
                let template=match (kind,personal) {("gift-welcomed",true)=>"biography-gift-welcomed",("gift-slighted",true)=>"biography-gift-slighted",("gift-welcomed",false)=>"biography-gift-welcome-received",_=>"biography-gift-slight-received"};
                Some((self.point(event,template,&[("{thing}",self.named_kind(event)),("{other}",self.player(other))]),Theme::Company))
            },
            "named-find"|"look-alike-taken"|"look-alike-spotted" if personal=>{
                let template=match kind {"named-find"=>"biography-named-find","look-alike-taken"=>"biography-look-alike-taken",_=>"biography-look-alike-spotted"};
                Some((self.point(event,template,&[("{thing}",self.named_kind(event))]),Theme::Discovery))
            },
            "treat-taken"|"treat-wasted"|"creature-driven-off"|"creature-enraged" if personal=>{
                let monster=self.content.monsters.get(usize::try_from(event.second?).ok()?)?;
                let template=match kind {"treat-taken"=>"biography-treat-taken","treat-wasted"=>"biography-treat-wasted","creature-driven-off"=>"biography-creature-driven-off",_=>"biography-creature-enraged"};
                Some((self.point(event,template,&[("{thing}",self.named_kind(event)),("{monster}",Told::naming(&monster.name,Entity::Monster(monster.id)))]),Theme::Discovery))
            },
            "way-earned"|"way-lost" if personal=>{
                let held=self.content.traits.get(usize::try_from(event.value).ok()?)?;
                Some((self.point(event,if kind=="way-earned" {"biography-way-earned"}else{"biography-way-lost"},&[("{way}",Told::naming(&held.title.to_lowercase(),Entity::Trait(held.id))),("{level}",event.second?.to_string().into())]),Theme::Living))
            },
            "death"|"near-death" if personal=>{
                let harm=self.last_cause(event,CauseTarget::MisinformationHarm(player));
                // What ended a life is what the death itself records, which is the one reading every teller of a death shares: a trap that
                // went off earlier on the same outing and hurt no one is not what a fight later killed them.
                let killed=if kind=="death" {self.death_of(player,event)} else {None};
                let template=match (kind,harm.is_some(),&killed) {
                    ("death",_,Some(Killer::Trap))=>"biography-killed-by-trap",
                    ("death",_,Some(Killer::Bleeding))=>"biography-bled-out",
                    ("death",_,Some(Killer::Infection))=>"biography-died-of-infection",
                    ("death",true,_)=>"biography-death-misinformed",
                    ("death",false,Some(Killer::Creature(_)))=>"biography-death-by-creature",
                    ("death",false,Some(Killer::Boss(_)))=>"biography-death-by-boss",
                    ("death",false,_)=>"biography-death",
                    (_,true,_)=>"biography-near-death-misinformed",
                    (_,false,_)=>"biography-near-death",
                };
                let named=match &killed {
                    Some(Killer::Creature(monster))=>vec![("{monster}",Told::naming(&self.content.monsters[monster.index()].name,Entity::Monster(*monster)))],
                    Some(Killer::Boss(boss))=>vec![("{boss}",Told::naming(&self.content.bosses[boss.index()].name,Entity::Boss(*boss)))],
                    _=>Vec::new(),
                };
                let mut line=self.point(event,template,&named);if let Some(harm)=harm {line.evidence.push(harm.id);}
                Some((line,Theme::Survival))
            }
            "death"=>Some((self.point(event,"biography-other-death",&[("{other}",self.player(primary))]),Theme::Relationships)),
            "career-change"|"trait-drift" if personal=>{
                let cause=self.last_cause(event,CauseTarget::TurningPoint)?;
                let other=cause.actors.first().copied()?;
                let source=match (self.kind(&cause),other==player) {
                    ("death",true)=>return None,("death",false)=>"biography-cause-death",
                    ("near-death",true)=>"biography-cause-close-call",("near-death",false)=>"biography-cause-other-close-call",
                    (_,true)=>"biography-cause-own-broken-promise",(_,false)=>"biography-cause-broken-promise",
                };
                let counterpart=self.player(other);
                let cause_text=self.template(source,&[("{other}",counterpart),("{location}",self.place(cause.location)),("{value}",cause.value.to_string().into())]);
                let (template,values,theme)=if kind=="career-change" {
                    let career=self.content.careers.get(usize::try_from(event.value).expect("career ID is nonnegative")).expect("career event references an authored career");
                    ("biography-career-turn",vec![("{career}",Told::naming(&career.name.replace('-'," "),Entity::Career(career.id))),("{cause}",cause_text)],Theme::Career)
                }else{
                    if event.value==0{return None;}
                    let trait_id=a2_base::ids::TraitId(u16::try_from(event.second.expect("trait change records its affected trait")).expect("trait id fits"));
                    let trait_=Told::naming(&self.content.traits[trait_id.index()].title.to_lowercase(),Entity::Trait(trait_id));
                    (if event.value<0 {"biography-trait-fell"} else {"biography-trait-rose"},vec![("{trait}",trait_),("{cause}",cause_text)],Theme::Personality)
                };
                let mut line=self.point(event,template,&values);line.evidence.push(cause.id);Some((line,theme))
            }
            // Whoever died before the floor fell was among those in the room, and the fall is told in the account of their death.
            "boss-cleared" if self.alive_at(player,event)=>{
                let boss=a2_base::ids::BossId(u16::try_from(event.value).expect("a boss id fits"));
                // The lord of a floor and a field boss are told apart, and one person alone is no company.
                let template=match (self.content.bosses[boss.index()].field,event.actors.len()==1) {
                    (false,false)=>"biography-boss-clear",(false,true)=>"biography-boss-clear-alone",
                    (true,false)=>"biography-boss-clear-field",(true,true)=>"biography-boss-clear-field-alone",
                };
                Some((self.point(event,template,&[("{boss}",Told::naming(&self.content.bosses[boss.index()].name,Entity::Boss(boss)))]),Theme::Boss))
            }
            // A quarrel over an affair and a death that came soon after it are one thing in a life when both are recorded.
            // The accused is told their own death in the line that tells it, so this is the accuser's.
            "affair-accused" if personal&&event.actors.len()>=3=>{
                let (other,lover)=(event.actors[1],event.actors[2]);
                let Life::Dead {at,event:death}=self.world.players[other.index()].life else {return None;};
                let gap=at.day().checked_sub(event.time.day()).filter(|gap|*gap<=CALLBACK_DAYS)?;
                if (at,death)<(event.time,event.id) {return None;}
                let when=match gap {0=>self.template("biography-same-day",&[]),1=>self.template("biography-next-day",&[]),_=>self.template("biography-days-later",&[("{days}",gap.to_string().into())])};
                let mut line=self.point(event,"biography-accused-then-died",&[("{other}",self.player(other)),("{lover}",self.player(lover)),("{day}",event.time.day().to_string().into()),("{when}",when)]);
                line.line.evidence.push(death);
                Some((line,Theme::Relationships))
            }
            // A floor's fall is told to those who were in the room and to those who missed it with their heart set on it:
            // that every other life lived to see it is a thing true of nearly all of them, and is told of none.
            "clear-missed" if personal=>{
                let boss=a2_base::ids::BossId(u16::try_from(event.value).expect("a boss id fits"));
                // Someone who had already gone in against the boss and was not there at the end is told apart from someone who never set out.
                let gone_in_before=self.life_context.attempted_before(player,event.value,event.time);
                let template=if gone_in_before {"biography-clear-missed-after-march"} else {"biography-clear-missed"};
                Some((self.point(event,template,&[("{boss}",Told::naming(&self.content.bosses[boss.index()].name,Entity::Boss(boss)))]),Theme::Boss))
            }
            "boss-attempt"=>Some((self.point(event,"biography-boss-attempt",&[]),Theme::Boss)),
            "boss-surprise"=>Some((self.point(event,"biography-boss-surprise",&[]),Theme::Boss)),
            "boss-retreat"|"retreated" if kind=="boss-retreat"||self.content.locations[event.location.index()].kind==LocationKind::Boss=>{
                if !self.alive_at(primary,event)||!self.alive_at(player,event){return None;}
                Some((self.point(event,"biography-retreat",&[]),Theme::Boss))
            }
            // Combat records the saved member before the rescuer.
            "saved" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-rescued",&[("{other}",self.player(event.actors[1]))]),Theme::Survival)),
            "saved" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-rescue",&[("{other}",self.player(primary))]),Theme::Relationships)),
            // The fear it was is the event's value.
            "overcome-by-fear" if personal=>{
                let fear=usize::try_from(event.value).ok().and_then(|id|self.content.traits.get(id)).expect("a fight lost to a fear names the fear");
                Some((self.point(event,"biography-overcome-by-fear",&[("{fear}",Told::naming(&fear.title.to_lowercase(),Entity::Trait(fear.id)))]),Theme::Survival))
            }
            "lasting-injury" if personal=>Some((self.point(event,"biography-lasting-injury",&[("{injury}",crate::fights::injury_told(self.world,event.value))]),Theme::Survival)),
            // The smith is recorded before the one fitted; someone who made their own stands alone.
            "prosthetic-made" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-part-maker",&[("{other}",self.player(event.actors[1]))]),Theme::Equipment)),
            "prosthetic-made" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-part-fitted",&[("{other}",self.player(primary))]),Theme::Survival)),
            "prosthetic-made" if personal=>Some((self.point(event,"biography-part-own",&[]),Theme::Survival)),
            // What a maker made that a life would tell. The maker is recorded first, and whoever it was made for second.
            "recipe-first" if personal=>Some((self.point(event,"biography-first-made",&[("{thing}",self.made(event.value))]),Theme::Craft)),
            "made-rare" if personal=>Some((self.point(event,"biography-made-rare",&[("{thing}",self.thing(event)),("{grade}",self.content.grade_word(ScaleName::GearGrade,event.value).into())]),Theme::Craft)),
            "made-rare" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-rare-made-for",&[("{thing}",self.thing(event)),("{other}",self.player(primary))]),Theme::Equipment)),
            "masterwork" if personal=>Some((self.point(event,"biography-masterwork",&[("{thing}",self.thing(event))]),Theme::Craft)),
            "made-to-order" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-made-to-order",&[("{thing}",self.made(event.value)),("{other}",self.player(event.actors[1]))]),Theme::Craft)),
            "recipe-worked-out" if personal=>Some((self.point(event,"biography-worked-out",&[("{thing}",self.made(event.value))]),Theme::Craft)),
            "taken-apart" if personal&&event.value>0=>Some((self.point(event,"biography-took-apart",&[("{thing}",self.thing(event))]),Theme::Craft)),
            // Only a batch that came out better than plain is worth a line in a life.
            "batch-opened" if personal&&event.value>i32::from(a2_content::making::PLAIN)=>Some((self.point(event,"biography-batch-opened",&[("{grade}",self.content.grade_word(ScaleName::FareGrade,event.value).into())]),Theme::Craft)),
            "upgrade" if personal&&event.value>0&&event.actors.len()>=2=>Some((self.point(event,"biography-tempered-for",&[("{other}",self.player(event.actors[1]))]),Theme::Craft)),
            "prosthetic-lost" if personal=>Some((self.point(event,"biography-part-lost",&[]),Theme::Survival)),
            "wound-infected" if personal=>Some((self.point(event,"biography-wound-infected",&[("{injury}",crate::fights::injury_told(self.world,event.value))]),Theme::Survival)),
            "limb-taken" if personal=>Some((self.point(event,"biography-limb-taken",&[("{injury}",crate::fights::injury_told(self.world,event.value))]),Theme::Survival)),
            "limb-lost-to-rot" if personal=>Some((self.point(event,"biography-limb-lost-to-rot",&[("{injury}",crate::fights::injury_told(self.world,event.value))]),Theme::Survival)),
            "bleeding-stopped" if personal=>Some((self.point(event,"biography-bleeding-stopped",&[]),Theme::Survival)),
            // Whoever did it is recorded before whoever it was done for.
            "limb-taken-by" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-limb-taken-by",&[("{other}",self.player(primary)),("{injury}",crate::fights::injury_told(self.world,event.value))]),Theme::Survival)),
            "limb-taken-by" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-took-limb",&[("{other}",self.player(event.actors[1]))]),Theme::Relationships)),
            "bleeding-stopped-by" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-bleeding-stopped-by",&[("{other}",self.player(primary))]),Theme::Survival)),
            "bleeding-stopped-by" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-stopped-bleeding",&[("{other}",self.player(event.actors[1]))]),Theme::Relationships)),
            "infection-cured-by" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-infection-cured-by",&[("{other}",self.player(primary))]),Theme::Survival)),
            "infection-cured-by" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-cured-infection",&[("{other}",self.player(event.actors[1]))]),Theme::Relationships)),
            "practice-opened" if personal=>Some((self.point(event,"biography-practice-opened",&[]),Theme::Craft)),
            "patient-seen" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-patient-seen",&[("{other}",self.player(event.actors[1]))]),Theme::Craft)),
            "forage-found" if personal=>Some((self.point(event,"biography-forage-found",&[]),Theme::Discovery)),
            // The healer is recorded before the patient.
            "treated" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-treated",&[("{other}",self.player(primary))]),Theme::Relationships)),
            "loot-claim" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-loot-claim",&[("{other}",self.player(event.actors[1]))]),Theme::Relationships)),
            // The one left behind is recorded before the one who left.
            "abandoned" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-abandoned",&[("{other}",self.player(event.actors[1]))]),Theme::Relationships)),
            "abandoned" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-abandoner",&[("{other}",self.player(primary))]),Theme::Relationships)),
            // The two who married are each told the other, the day, and what the two had done together.
            "wedding" if event.actors.len()>=2&&event.actors.contains(&player)=>{
                let spouse=event.actors.iter().copied().find(|&id|id!=player)?;
                let (template,mut values,breaches)=self.wedding(event,player,spouse);
                values.push(("{other}",self.player(spouse)));
                let mut told=self.point(event,template,&values);
                // The vows broken are told in the wedding's line, so the line rests on them too.
                told.evidence.extend(breaches);
                Some((told,Theme::Relationships))
            },
            // The one who broke a vow is recorded before the other; a loss of col and a broken word are the person's own.
            "fidelity-breached" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-fidelity-breached",&[("{other}",self.player(event.actors[1]))]),Theme::Relationships)),
            "fidelity-breached" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-fidelity-shared",&[("{other}",self.player(primary))]),Theme::Relationships)),
            // The learner is recorded first, then the accused, then the lover: the claim is about the other two.
            "affair-discovered" if event.actors.len()>=3&&event.actors[1..].contains(&player)=>{
                let other=event.actors[1..].iter().copied().find(|&id|id!=player)?;
                Some((self.point(event,"biography-affair-heard",&[("{other}",self.player(other)),("{learner}",self.player(primary))]),Theme::Relationships))
            },
            "wealth-loss" if personal=>Some((self.point(event,"biography-wealth-loss",&[]),Theme::Survival)),
            // The one who broke their word is recorded before those it was given to.
            "commitment-broken" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-promise-broken-to",&[("{other}",self.player(event.actors[1]))]),Theme::Promises)),
            "commitment-broken" if event.actors[1..].contains(&player)=>Some((self.point(event,"biography-promise-broken-by",&[("{other}",self.player(primary))]),Theme::Promises)),
            // A fight the person died in is told by their death, which says what it was and where; a line after it that says they lost it adds nothing.
            "fight-collapse" if self.died_in(player,event)=>None,
            // The leader of a company that lost a fight it was winning is told apart from someone who fought it alone.
            "fight-collapse" if personal&&event.actors.len()>1=>Some((self.point(event,"biography-fight-lost-led",&[("{other}",self.list(event.actors[1..].iter().map(|who|self.player(*who))))]),Theme::Survival)),
            "fight-collapse" if personal=>Some((self.point(event,"biography-fight-lost",&[]),Theme::Survival)),
            "fight-collapse" if event.actors[1..].contains(&player)=>Some((self.point(event,"biography-fight-lost-with",&[("{other}",self.player(primary))]),Theme::Survival)),
            "heir-named" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-heir-named",&[("{other}",self.player(event.actors[1]))]),Theme::Home)),
            "heir-named" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-named-heir",&[("{other}",self.player(primary))]),Theme::Home)),
            // Whoever ended the marriage is recorded before the spouse; the survivor before the one who died.
            "separated" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-separated",&[("{other}",self.player(event.actors[1]))]),Theme::Relationships)),
            "separated" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-separated-by",&[("{other}",self.player(primary))]),Theme::Relationships)),
            "widowed" if personal&&event.actors.len()>=2=>{
                let spouse=event.actors[1];
                // How long the marriage lasted, where the wedding is recorded.
                let married=self.couples.wedding_before(player,spouse,event.time).map(|wedding|event.time.day().saturating_sub(wedding.day()));
                let template=match married {None=>"biography-widowed",Some(0)=>"biography-widowed-same-day",Some(1)=>"biography-widowed-next-day",Some(2..=7)=>"biography-widowed-brief",Some(_)=>"biography-widowed-long"};
                Some((self.point(event,template,&[("{other}",self.player(spouse)),("{day}",event.time.day().to_string().into()),("{days}",married.unwrap_or(0).to_string().into())]),Theme::Relationships))
            },
            "discovery" if self.content.locations[event.location.index()].hidden=>Some((self.point(event,"biography-discovery",&[]),Theme::Discovery)),
            // A found water is named by the event's value, and a catch names its fish the same way.
            "hidden-water-found" if personal=>Some((self.point(event,"biography-hidden-water",&[("{water}",self.content.waters[usize::try_from(event.value).expect("a water id is nonnegative")].name.as_str().into())]),Theme::Discovery)),
            "rare-catch"|"trophy-catch"|"named-fish-lost"|"named-fish-landed" if personal=>{
                let fish=self.content.items.get(usize::try_from(event.value).expect("an item kind is nonnegative")).expect("a catch names an item of the pack");
                let template=match kind {"rare-catch"=>"biography-rare-catch","trophy-catch"=>"biography-trophy-catch","named-fish-lost"=>"biography-named-fish-lost",_=>"biography-named-fish-landed"};
                Some((self.point(event,template,&[("{fish}",Told::naming(&fish.name,Entity::Kind(fish.id)))]),Theme::Water))
            }
            // The seller is recorded before the buyer.
            "water-secret-sold" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-water-secret-sold",&[("{other}",self.player(event.actors[1]))]),Theme::Water)),
            "water-secret-sold" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-water-secret-bought",&[("{other}",self.player(primary))]),Theme::Water)),
            "loot-after-death"|"inheritance" if personal&&event.actors.len()>=2=>{
                let other=event.actors[1];let Life::Dead {at,event:death}=self.world.players[other.index()].life else{return None;};
                if (at,death)>=(event.time,event.id){return None;}
                let mut line=self.point(event,"biography-inheritance",&[("{other}",self.player(other))]);line.evidence.push(death);Some((line,Theme::Equipment))
            }
            // Keys, chests, books and lessons. A key is told when it was taken to order, and
            // otherwise only as something that happened to them.
            "key-taken" if personal=>Some((self.point(event,if event.commitment.is_some() {"biography-key-ordered"} else {"biography-key-taken"},&[("{thing}",self.named_kind(event))]),Theme::Discovery)),
            // What a place had waiting: a trap walked into or made safe, a room found, and an outing that came to something, told whole.
            "trap-sprung" if personal&&self.has("biography-trap-sprung")=>Some((self.point(event,"biography-trap-sprung",&[("{trap}",crate::expeditions::trap_words(self.content,event.value).as_str().into())]),Theme::Survival)),
            "trap-disarmed" if personal&&self.has("biography-trap-disarmed")=>Some((self.point(event,"biography-trap-disarmed",&[("{trap}",crate::expeditions::trap_words(self.content,event.value).as_str().into())]),Theme::Discovery)),
            "room-found" if event.actors.contains(&player)&&self.has("biography-room-found")=>Some((self.point(event,"biography-room-found",&[("{room}",crate::expeditions::room_words(self.content,event.value).as_str().into())]),Theme::Discovery)),
            "expedition-ended" if event.actors.contains(&player)=>{
                let expedition=a2_base::ids::ExpeditionId(u32::try_from(event.value).ok()?);
                let (verdict,told)=self.outings.tell_world(expedition,Some(player))?;
                // An outing that came to nothing is a day of the working stretch, and told there.
                if verdict==crate::verdicts::Verdict::Uneventful {return None;}
                let line=self.point(event,"biography-outing",&[("{outing}",told)]);
                Some((line,Theme::Discovery))
            },
            "chest-opened" if personal=>Some((self.point(event,"biography-chest-opened",&[("{chest}",self.chest(event))]),Theme::Discovery)),
            "chest-empty" if personal=>Some((self.point(event,"biography-chest-empty",&[("{chest}",self.chest(event))]),Theme::Discovery)),
            "book-read" if personal=>Some((self.point(event,"biography-book-read",&[("{book}",self.book(event))]),Theme::Career)),
            "book-copied" if personal=>Some((self.point(event,"biography-book-copied",&[("{book}",self.book(event))]),Theme::Career)),
            "book-found" if personal=>Some((self.point(event,"biography-book-found",&[("{book}",self.book(event))]),Theme::Discovery)),
            "book-lost" if personal=>Some((self.point(event,"biography-book-lost",&[("{book}",self.book(event))]),Theme::Ending)),
            // Whoever parted with the book is recorded before whoever got it.
            "book-sold"|"book-lent" if event.actors.len()>=2&&(personal||event.actors[1]==player)=>{
                let template=match (kind,personal) {("book-sold",true)=>"biography-book-sold",("book-sold",false)=>"biography-book-bought",(_,true)=>"biography-book-lent",(_,false)=>"biography-book-borrowed"};
                Some((self.point(event,template,&[("{book}",self.book(event)),("{other}",self.player(if personal {event.actors[1]} else {primary}))]),Theme::Relationships))
            }
            // The teacher is recorded before the pupil.
            "lesson-given" if event.actors.len()>=2&&(personal||event.actors[1]==player)=>{
                Some((self.point(event,if personal {"biography-lesson-taught"} else {"biography-lesson-learned"},&[("{recipe}",self.made(event.value)),("{other}",self.player(if personal {event.actors[1]} else {primary}))]),Theme::Relationships))
            }
            // A recipe handed down in a family: the teacher is recorded before the pupil, with how many hands it has passed through.
            "recipe-handed-down" if event.actors.len()>=2&&(personal||event.actors[1]==player)=>{
                let hands=event.second.unwrap_or(1);
                let hands=format!("{hands} {}",if hands==1 {"hand"} else {"hands"});
                Some((self.point(event,if personal {"biography-recipe-handed-on"} else {"biography-recipe-handed-down"},&[("{recipe}",self.made(event.value)),("{other}",self.player(if personal {event.actors[1]} else {primary})),("{hands}",hands.into())]),Theme::Relationships))
            }
            "last-reader-died" if personal=>Some((self.point(event,"biography-last-reader",&[("{thing}",self.named_kind(event))]),Theme::Ending)),
            // A home. Whoever took the place, moved in, was put out or was left it is recorded first.
            "home-taken" if personal=>Some((self.point(event,"biography-home-taken",&[("{dwelling}",self.dwelling(event))]),Theme::Home)),
            "evicted" if personal=>Some((self.point(event,"biography-evicted",&[("{dwelling}",self.dwelling(event))]),Theme::Home)),
            "home-inherited" if personal&&event.actors.len()>=2=>Some((self.point(event,"biography-home-inherited",&[("{dwelling}",self.dwelling(event)),("{other}",self.player(event.actors[1]))]),Theme::Home)),
            "home-inherited" if event.actors.get(1)==Some(&player)=>Some((self.point(event,"biography-home-left",&[("{dwelling}",self.dwelling(event)),("{other}",self.player(primary))]),Theme::Home)),
            "estate-sale" if personal=>Some((self.point(event,"biography-estate-sale",&[("{dwelling}",self.dwelling(event))]),Theme::Home)),
            // A household. Whoever moved in or left is recorded first, then those they joined or left behind.
            "household-formed" if event.actors.len()>=2=>{
                let (template,others)=if personal {("biography-household-joined",self.others(event,player))} else {("biography-household-grew",self.player(primary))};
                Some((self.point(event,template,&[("{dwelling}",self.dwelling(event)),("{others}",others)]),Theme::Household))
            }
            "store-emptied" if event.actors.len()>=2=>{
                let (template,others)=if personal {("biography-store-emptied",self.others(event,player))} else {("biography-store-robbed",self.player(primary))};
                Some((self.point(event,template,&[("{dwelling}",self.dwelling(event)),("{others}",others)]),Theme::Household))
            }
            _=>self.fare_turn(event,player).or_else(||self.leisure_turn(event,player,kind,primary)),
        }
    }
    /// Whether an event is the finding of a small wonder that nobody had found before the person.
    fn first_wonder(&self,event:&ChronicleEvent,player:PlayerId)->bool {
        self.kind(event)=="moment-found"&&usize::try_from(event.value).ok().and_then(|moment|self.world.moments.get(moment)).is_some_and(|held|held.first_finder==Some(player)&&held.found==Some(event.time))
    }
    /// The wedding template for what the two had done together before it, and the values it needs: the
    /// day, the dates and hunts they had behind them, the heirs they named and whether they were
    /// still together. Each of those is told only where it is recorded.
    fn wedding(&self,event:&ChronicleEvent,player:PlayerId,spouse:PlayerId)->(&'static str,Vec<(&'static str,Told)>,Vec<EventId>) {
        let Some(couple)=self.couples.of(event.id) else {return ("biography-wedding",vec![("{day}",event.time.day().to_string().into()),("{more}",Told::default())],Vec::new());};
        let mut more=Vec::new();
        match couple.heirs.as_slice() {
            [] =>{},
            [(first,a,_),(second,b,_)] if a!=b=>more.push(self.template(if first.day()==second.day() {"biography-wedding-heirs-each-together"} else {"biography-wedding-heirs-each"},&[("{first}",first.day().to_string().into()),("{second}",second.day().to_string().into())])),
            heirs=>for (at,owner,_) in heirs {
                let template=match (*owner==player,*at<=event.time) {(true,false)=>"biography-wedding-heir-named",(false,false)=>"biography-wedding-heir-got",(true,true)=>"biography-wedding-heir-named-before",(false,true)=>"biography-wedding-heir-got-before"};
                more.push(self.template(template,&[("{other}",self.player(spouse)),("{when}",at.day().to_string().into())]));
            },
        }
        // A second marriage is told as one: the loss or parting it came after, with the day, the latest before the wedding.
        if let Some(before)=self.life_context.prior_marriage(player,spouse,event.time) {
            let template=if before.widowed {"biography-wedding-after-widowing"} else {"biography-wedding-after-parting"};
            more.insert(0,self.template(template,&[("{late}",self.player(before.late)),("{when}",before.at.day().to_string().into())]));
        }
        // The vow broken, whoever broke it: said once, the first time and how often, and "the same day" where it was the wedding day.
        if let Some(first)=couple.breaches.first() {
            let name=match (first.unfaithful==player,couple.breaches.len()>1,first.at.day()==event.time.day()) {
                (true,false,true)=>"biography-wedding-breach-same-day",(true,false,false)=>"biography-wedding-breach",(true,true,_)=>"biography-wedding-breach-often",
                (false,false,true)=>"biography-wedding-breached-same-day",(false,false,false)=>"biography-wedding-breached",(false,true,_)=>"biography-wedding-breached-often",
            };
            more.push(self.template(name,&[("{unfaithful}",self.player(first.unfaithful)),("{lover}",self.player(first.lover)),("{day}",first.at.day().to_string().into()),("{times}",self.times(couple.breaches.len()))]));
        }
        if couple.together {more.push(self.template("biography-wedding-together",&[]));}
        let mut rest=Told::default();
        for sentence in more {rest.push(" ");rest.push(sentence);}
        let dates=match couple.dates {0=>None,1=>Some("biography-courtship-a-date"),2=>Some("biography-courtship-two-dates"),3=>Some("biography-courtship-three-dates"),_=>Some("biography-courtship-dates")};
        let (template,mut values)=match (dates,couple.hunts>0) {
            (None,false)=>("biography-wedding",Vec::new()),
            (Some(dates),false)=>("biography-wedding-dates",vec![("{dates}",self.authored(dates).text.as_str().into())]),
            (None,true)=>("biography-wedding-hunts",Vec::new()),
            (Some(dates),true)=>("biography-wedding-both",vec![("{dates}",self.authored(dates).text.as_str().into())]),
        };
        values.push(("{day}",event.time.day().to_string().into()));values.push(("{more}",rest));
        (template,values,couple.breaches.iter().map(|breach|breach.event).collect())
    }
    /// What an outing's verdict adds to its score: the best days and the worst are the ones a life keeps, and a boss that fell or someone lost most of all.
    fn outing_bonus(&self,event:&ChronicleEvent)->i64 {
        let judged=u32::try_from(event.value).ok().and_then(|id|self.outings.judged_world(a2_base::ids::ExpeditionId(id)));
        judged.map_or(0,|judged|i64::from(judged.verdict.goodness().abs_diff(4))*100+if matches!(judged.beat,crate::verdicts::Beat::BossFell|crate::verdicts::Beat::Lost(_)) {400} else {0})
    }
    /// The kind of item an event's value names, the chest it names, and the kind of the one item it is about.
    fn named_kind(&self,event:&ChronicleEvent)->Told {let kind=a2_base::ids::ItemKindId(u16::try_from(event.value).expect("the event names a kind of item"));Told::naming(&self.content.items[kind.index()].name,Entity::Kind(kind))}
    fn chest(&self,event:&ChronicleEvent)->Told {a2_sim::life::making::chest_words(self.content,a2_base::ids::ChestId(u16::try_from(event.value).expect("the event names a chest"))).as_str().into()}
    fn book(&self,event:&ChronicleEvent)->Told {let kind=self.world.items[event.item.expect("the event is about a book").index()].kind;Told::naming(&self.content.items[kind.index()].name,Entity::Kind(kind))}
    /// The turns of a life that nerve and leisure tell: a nerve broken and mended, a
    /// mourning, a way of life come by or lost, and time spent with someone or without.
    fn leisure_turn(&self,event:&ChronicleEvent,player:PlayerId,kind:&str,primary:PlayerId)->Option<(Telling,Theme)> {
        let personal=primary==player;
        let second=event.actors.get(1).copied();
        // Of two who did a thing together, the other one.
        let other=||if personal {second} else {(second==Some(player)).then_some(primary)};
        let named=|table:Option<&str>|->Option<Told> {Some(table?.to_lowercase().into())};
        let at=usize::try_from(event.value).ok();
        let pastime=||named(at.and_then(|at|self.content.pastimes.get(at)).map(|def|def.title.as_str()));
        let feast=||->Option<Told> {Some(at.and_then(|at|self.content.feast_days.get(at))?.title.as_str().into())};
        Some(match kind {
            "broke"|"held" if personal=>{
                let row=self.content.nerve_entries.get(at?)?;
                let mark=&self.content.traits[row.mark.index()];
                let cause=event.second.and_then(|id|usize::try_from(id).ok()).and_then(|id|self.content.stress_causes.get(id))?;
                (self.point(event,if kind=="held" {"biography-nerve-held"} else {"biography-nerve-broke"},&[("{mark}",Told::naming(&mark.title.to_lowercase(),Entity::Trait(mark.id))),("{cause}",self.cause_phrase(cause.id))]),Theme::Nerve)
            }
            // Whoever turned back, or pushed on, is recorded first and the one who could not go on second: it is the second one's to tell.
            "turned-back" if second==Some(player)=>(self.point(event,"biography-nerve-turned-back",&[("{other}",self.player(primary))]),Theme::Nerve),
            "pushed-on" if second==Some(player)=>(self.point(event,"biography-nerve-pushed-on",&[("{other}",self.player(primary))]),Theme::Nerve),
            "confided"=>(self.point(event,"biography-nerve-confided",&[("{other}",self.player(other()?))]),Theme::Nerve),
            "turned-fight" if personal=>(self.point(event,"biography-turned-fight",&[]),Theme::Survival),
            "heartened" if personal=>(self.point(event,"biography-heartened",&[("{other}",self.player(second?))]),Theme::Company),
            "heartened" if second==Some(player)=>(self.point(event,"biography-heartened-by",&[("{other}",self.player(primary))]),Theme::Company),
            "nerve-broken" if personal=>(self.point(event,"biography-nerve-broken",&[]),Theme::Nerve),
            "nerve-mended" if personal=>(self.point(event,"biography-nerve-mended",&[]),Theme::Nerve),
            "grief" if personal=>(self.point(event,"biography-grief",&[("{other}",self.player(second?))]),Theme::Nerve),
            "lifestyle-earned"|"lifestyle-lost" if personal=>{
                let held=self.content.traits.get(at?)?;
                if self.trade_way(player,held.id) {return None;}
                let template=if kind=="lifestyle-earned" {"biography-lifestyle-earned"} else {"biography-lifestyle-lost"};
                (self.point(event,template,&[("{trait}",Told::naming(&held.title.to_lowercase(),Entity::Trait(held.id)))]),Theme::Living)
            }
            "outing-kept"=>(self.point(event,"biography-outing-kept",&[("{other}",self.player(other()?)),("{pastime}",pastime()?)]),Theme::Company),
            "spar"=>(self.point(event,"biography-spar",&[("{other}",self.player(other()?))]),Theme::Company),
            // Whoever did not come is recorded before whoever waited.
            "outing-broken" if personal=>(self.point(event,"biography-outing-broken",&[("{other}",self.player(second?))]),Theme::Company),
            "outing-broken" if second==Some(player)=>(self.point(event,"biography-stood-up-for",&[("{other}",self.player(primary)),("{pastime}",pastime()?)]),Theme::Company),
            "feast-kept"=>(self.point(event,"biography-feast-kept",&[("{other}",self.player(other()?)),("{feast}",feast()?)]),Theme::Company),
            "feast-alone" if personal=>(self.point(event,"biography-feast-alone",&[("{feast}",feast()?)]),Theme::Company),
            "vista-found" if personal=>(self.point(event,"biography-vista-found",&[]),Theme::Discovery),
            _=>return None,
        })
    }
    /// Whether a way of life is one that comes of practising the person's own trade: to be
    /// known for what one does for a living is no turn of a life.
    fn trade_way(&self,player:PlayerId,way:TraitId)->bool {
        self.content.lifestyles.iter().any(|rule|rule.earns==way&&matches!(rule.source,a2_content::LifestyleSource::Pastime(pastime) if self.of_their_trade(player,pastime)))
    }
    fn candidate_lives(&self,scores:&[i64],facts:&CandidateFacts)->Vec<Vec<Candidate>> {
        let mut lives:Vec<Vec<Candidate>>=facts.people.iter().enumerate().map(|(index,person)|if person.had_event {self.work_lines(PlayerId(u32::try_from(index).expect("player ID fits")))} else {Vec::new()}).collect();
        for (position,event) in self.world.chronicle.held(..).enumerate() {
            if !self.reads[event.kind.index()] {continue;}
            for player in named_once(&event) {
                let person=&facts.people[player.index()];
                if person.ended.contains(&event.id) {continue;}
                if self.kind(&event)=="grief"&&event.actors.first()==Some(&player)&&event.actors.get(1).is_some_and(|dead|person.widowed.contains(dead)) {continue;}
                let own_must=self.kind(&event)=="death"&&event.actors.first()==Some(&player)||self.clears.iter().any(|clear|clear.event==event.id);
                if let Some(earned)=person.passed.get(&event.id) {
                    let Some(way)=usize::try_from(event.value).ok().and_then(|id|self.content.traits.get(id)).filter(|way|!self.trade_way(player,way.id)) else{continue;};
                    let line=self.told_with_lead(earned.time,event.time,"biography-lifestyle-passed",vec![("{trait}",Told::naming(&way.title.to_lowercase(),Entity::Trait(way.id)))],vec![earned.id,event.id],self.event_anchor(earned.id).map(|_|earned.lead));
                    lives[player.index()].push(Candidate {line,theme:Theme::Living,score:scores[position],mandatory:own_must,role:Role::Event});continue;
                }
                if let Some((line,theme))=self.turn(&event,player) {
                    let others_death=line.kind=="biography-other-death";
                    let bonus=if self.kind(&event)=="expedition-ended" {self.outing_bonus(&event)} else {0};
                    let callback=line.kind=="biography-accused-then-died"||self.first_wonder(&event,player);
                    lives[player.index()].push(Candidate {line,theme,score:scores[position]+bonus,mandatory:own_must||callback||!others_death&&(self.must(&event,scores[position])||self.recall[player.index()].contains(&event.id)),role:Role::Event});
                }
            }
        }
        for (index,person) in facts.people.iter().enumerate() {
            if !person.had_event {continue;}
            let player=PlayerId(u32::try_from(index).expect("player ID fits"));
            let candidates=&mut lives[index];
            for story in self.stories.iter().filter(|story|story.player==player&&!story.evidence.iter().all(|id|self.is_wedding(*id)||self.is_vow_broken(*id))) {
                candidates.push(Candidate {line:Telling {line:BiographyLine {from:story.from,to:story.to,text:story.told.text.clone(),mentions:story.told.mentions.clone(),evidence:story.evidence.clone(),tally:false,felt:None},kind:RECOGNISED,values:Vec::new(),repeat:self.story_repeat(player,story),count:1},theme:Theme::Recognition,score:i64::from(story.weight),mandatory:false,role:Role::Event});
            }
            for told in self.promoted.iter().filter(|told|told.player==player) {
                let narrated=Told {text:told.text.clone(),mentions:told.mentions.clone()};
                let place=told.evidence.first().and_then(|id|self.event_anchor(*id)).map(|anchor|anchor.location).filter(|_|!narrated.mentions.iter().any(|mention|matches!(mention.entity,Entity::Location(_))));
                let narrated=match place {Some(place)=>self.template("biography-kept-fight-at",&[("{location}",self.place(place)),("{narration}",decapitalised(narrated))]),None=>narrated};
                candidates.push(Candidate {line:Telling {line:BiographyLine {from:told.time,to:told.time,text:narrated.text,mentions:narrated.mentions,evidence:told.evidence.clone(),tally:false,felt:None},kind:KEPT_FIGHT,values:Vec::new(),repeat:String::new(),count:1},theme:Theme::Survival,score:i64::from(told.weight),mandatory:false,role:Role::Event});
            }
            candidates.extend(self.fare_lines(player));
        }
        lives
    }
    #[cfg(test)]
    /// Everything that could be told of one life, before any of it is chosen.
    fn candidates(&self,player:PlayerId,events:&[(&ChronicleEvent,i64)])->Vec<Candidate> {
        if events.is_empty(){return Vec::new();}
        let mut candidates=Vec::new();
        candidates.extend(self.work_lines(player));
        let notable=&self.recall[player.index()];
        // Only events of the kinds a life story reads are asked anything of; the rest of a life's events are most of them.
        let relevant:Vec<&(&ChronicleEvent,i64)>=events.iter().filter(|(event,_)|self.reads[event.kind.index()]).collect();
        // A way of life come by and then lost is one turn of a life, told from the one day to the
        // other, and not two. Each loss is paired with the earning before it of the same trait.
        let mut held=BTreeMap::<i32,&ChronicleEvent>::new();let mut passed=BTreeMap::<EventId,&ChronicleEvent>::new();let mut ended=BTreeSet::new();
        for (event,_) in relevant.iter().copied().filter(|(event,_)|event.actors.first()==Some(&player)) {
            match self.kind(event) {
                "lifestyle-earned"=>{held.insert(event.value,event);}
                "lifestyle-lost"=>if let Some(earned)=held.remove(&event.value) {passed.insert(event.id,earned);ended.insert(earned.id);},
                _=>{},
            }
        }
        // A spouse's death is told as the widowing, with the day; the mourning of the same person is the same fact again.
        let widowed_of:BTreeSet<PlayerId>=relevant.iter().copied().filter(|(event,_)|self.kind(event)=="widowed"&&event.actors.first()==Some(&player)).filter_map(|(event,_)|event.actors.get(1).copied()).collect();
        for (event,score) in relevant.iter().copied() {
            if ended.contains(&event.id) {continue;}
            if self.kind(event)=="grief"&&event.actors.first()==Some(&player)&&event.actors.get(1).is_some_and(|dead|widowed_of.contains(dead)) {continue;}
            // A death is always told, and so is each floor's fall for whoever was in the room:
            // two floors' falls read alike and are still two days of a life.
            let own_must=self.kind(event)=="death"&&event.actors.first()==Some(&player)||self.clears.iter().any(|clear|clear.event==event.id);
            if let Some(earned)=passed.get(&event.id) {
                let Some(way)=usize::try_from(event.value).ok().and_then(|id|self.content.traits.get(id)).filter(|way|!self.trade_way(player,way.id)) else{continue;};
                let line=self.told(earned.time,event.time,"biography-lifestyle-passed",vec![("{trait}",Told::naming(&way.title.to_lowercase(),Entity::Trait(way.id)))],vec![earned.id,event.id]);
                candidates.push(Candidate {line,theme:Theme::Living,score:*score,mandatory:own_must,role:Role::Event});continue;
            }
            if let Some((line,theme))=self.turn(event,player) {
                // What puts a life, a limb or a bond at stake for the person it happened to is told whatever else the life holds.
                // A death someone else met is the other's to tell.
                let others_death=line.kind=="biography-other-death";
                let bonus=if self.kind(event)=="expedition-ended" {self.outing_bonus(event)} else {0};
                // A quarrel and the death that followed it are the point of the line, and so is the first wonder anyone found.
                let callback=line.kind=="biography-accused-then-died"||self.first_wonder(event,player);
                candidates.push(Candidate {line,theme,score:*score+bonus,mandatory:own_must||callback||!others_death&&(self.must(event,*score)||notable.contains(&event.id)),role:Role::Event});
            }
        }
        // What the story program recognised in a life is told in its storylet's words, weighed as the storylet says. A marriage
        // that rests on nothing but the wedding is told as the wedding, with what the two had done together.
        for story in self.stories.iter().filter(|story|story.player==player&&!story.evidence.iter().all(|id|self.is_wedding(*id)||self.is_vow_broken(*id))) {
            candidates.push(Candidate {line:Telling {line:BiographyLine {from:story.from,to:story.to,text:story.told.text.clone(),mentions:story.told.mentions.clone(),evidence:story.evidence.clone(),tally:false,felt:None},kind:RECOGNISED,values:Vec::new(),repeat:self.story_repeat(player,story),count:1},theme:Theme::Recognition,score:i64::from(story.weight),mandatory:false,role:Role::Event});
        }
        // What a kept fight was read as is part of the life of whoever was in it, in the narrator's own words.
        // A sentence that names no place is set in the fight's.
        for told in self.promoted.iter().filter(|told|told.player==player) {
            let narrated=Told {text:told.text.clone(),mentions:told.mentions.clone()};
            let place=told.evidence.first().and_then(|id|self.event_anchor(*id)).map(|anchor|anchor.location).filter(|_|!narrated.mentions.iter().any(|mention|matches!(mention.entity,Entity::Location(_))));
            let narrated=match place {Some(place)=>self.template("biography-kept-fight-at",&[("{location}",self.place(place)),("{narration}",decapitalised(narrated))]),None=>narrated};
            candidates.push(Candidate {line:Telling {line:BiographyLine {from:told.time,to:told.time,text:narrated.text,mentions:narrated.mentions,evidence:told.evidence.clone(),tally:false,felt:None},kind:KEPT_FIGHT,values:Vec::new(),repeat:String::new(),count:1},theme:Theme::Survival,score:i64::from(told.weight),mandatory:false,role:Role::Event});
        }
        candidates.extend(self.fare_lines(player));
        candidates
    }
}

#[cfg(test)]
impl BiographyIndex {
    /// As `new`, choosing every highlight that scores at least `floor`, so that a test about who a line is told to
    /// need not make the line score as a notable one.
    fn at_floor(world:&World,content:&Content,scores:&[i64],floor:i32)->Self {Self::build(world,content,scores,&[],&[],floor,history::Causes::new(world).shape())}
    /// Everything that could be told of one life, before any of it is chosen: each line of the life, several of a kind said as one.
    fn candidates_of(world:&World,content:&Content,scores:&[i64],player:PlayerId)->Vec<BiographyLine> {
        let mut events=vec![Vec::new();world.players.len()];
        for (index,event) in world.chronicle.iter().enumerate() {
            let mut actors=event.actors.clone();actors.sort_unstable();actors.dedup();
            for actor in actors {events[actor.index()].push((event,scores[index]));}
        }
        let templates:HashMap<_,_>=world.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
        let ledgers=work::Ledgers::new(events.iter().enumerate().map(|(index,events)|work::Ledger::of(content,PlayerId(u32::try_from(index).expect("player ID fits")),events)).collect());
        let recall=notability::top_stakes_events_by_person(world,content,scores);
        let causes=history::Causes::new(world);
        let cognition=cognitive_choices(world,content,&causes);
        let context=Context {life_context:LifeContext::new(world,content),nerve:nerve::NerveIndex::read(world,content),promise_outcomes:fare::PromiseOutcomes::read(world,content),world,reader:RefCell::new(world.chronicle.reader()),content,templates,events:&events,recall:&recall,own:highlights::FeelingIndex::new(content,world.players.len(),&world.chronicle),stories:&[],promoted:&[],causes,clears:crate::floors::clears(world,content),ledgers,outings:crate::outings::Outings::new(world,content),couples:couple::Couples::new(world,content),floor:i32::MIN,reads:reading_kinds(content),cognition:&cognition};
        context.merged(context.candidates(player,&events[player.index()])).into_iter().map(|candidate|candidate.line.line).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::LocationId;
    use a2_protocol::{Reason,ReasonRef};

    fn fixture()->(Content,World) {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        // Enough lives that what happens to one or two of them is rare in the world.
        content.population.count=40;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();(content,world)
    }
    #[test]
    fn shared_weddings_match_legacy_couples_and_complete_biographies() {
        let (content,mut whole)=fixture();
        let boss=content.floors.iter().find_map(|floor|floor.boss).unwrap();
        whole.chronicle=vec![
            recorded(&content,0,10,"date-kept",&[0,1],0),
            recorded(&content,1,20,"party-hunt",&[0,1,2],0),
            recorded(&content,2,30,"wedding",&[0,1,2],7),
            recorded(&content,3,31,"wedding",&[3],8),
            recorded(&content,4,40,"heir-named",&[0,1],0),
            recorded(&content,5,41,"fidelity-breached",&[0,2],7),
            recorded(&content,6,50,"separated",&[0,1],0),
            recorded(&content,7,60,"wedding",&[0,1],9),
            recorded(&content,8,70,"fidelity-breached",&[1,3],9),
            recorded(&content,9,80,"boss-cleared",&[0,1],i32::from(boss.0)),
            recorded(&content,10,90,"boss-cleared",&[0,1],i32::from(boss.0)),
        ].into();whole.time=SimTime(100);
        for ids in 0..3 {
            let mut source=whole.clone();
            if ids==1 {source.chronicle[2].id=EventId(7);source.chronicle[7].id=EventId(2);source.chronicle[1].time=SimTime(70);}
            if ids==2 {source.chronicle[2].id=EventId(22);source.chronicle[7].id=EventId(27);}
            for storage in 0..4 {
                let mut source=source.clone();
                if storage>0 {source.chronicle.seal(5,|event|storage>=2&&event.time==SimTime(30));source.chronicle.seal(9,|_|false);}
                if storage==3 {source.chronicle=source.chronicle.copy();}
                let clears=crate::floors::clears(&source,&content);
                assert_eq!(clears.iter().find(|clear|clear.boss==boss).unwrap().event,EventId(9));
                let inputs=BiographyInputs::read(&source,&content);
                let BiographyWeddings::Shared(weddings)=&inputs.weddings else {unreachable!()};
                assert_eq!(weddings.len(),2,"ids={ids} storage={storage}");
                assert_eq!(weddings.iter().map(|w|w.4).collect::<Vec<_>>(),vec![7,9]);
                assert_eq!(couple::Couples::from_weddings(&source,&content,weddings.clone()),couple::Couples::new(&source,&content),"ids={ids} storage={storage}");
                let scores=vec![1000;source.chronicle.len()];
                let shape=history::Causes::new(&source).shape();
                let actual=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape.clone(),inputs);
                let expected=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&source,&content));
                for player in (0..source.players.len()).map(|id|PlayerId(id as u32)) {
                    assert_eq!(actual.lines(player),expected.lines(player),"ids={ids} storage={storage} player={player:?}");
                    assert_eq!(actual.chapters(player),expected.chapters(player));
                    assert_eq!(actual.opening(player),expected.opening(player));
                    assert_eq!(actual.closing(player),expected.closing(player));
                    assert_eq!(actual.nerve(player),expected.nerve(player));
                }
                let wedding_id=source.chronicle.held(..).nth(2).unwrap().id;
                assert!(actual.lines(PlayerId(0)).iter().any(|line|line.evidence.contains(&wedding_id)));
            }
        }
    }
    #[test]
    fn guarded_weddings_match_independent_legacy_with_duplicates_and_empty() {
        let (content,mut world)=fixture();
        world.chronicle=vec![
            recorded(&content,0,20,"date-kept",&[0,1],0),
            recorded(&content,1,30,"wedding",&[0,1],7),
            recorded(&content,1,60,"wedding",&[1,2],8),
            recorded(&content,3,20,"party-hunt",&[0,1,2],0),
            recorded(&content,4,70,"heir-named",&[1,2],0),
            recorded(&content,5,80,"fidelity-breached",&[1,3],8),
            recorded(&content,6,90,"fidelity-breached",&[0,3],7),
            recorded(&content,7,100,"widowed",&[1,2],0),
        ].into();
        for storage in 0..3 {
            let mut source=world.clone();
            if storage>0 {source.chronicle.seal(4,|event|storage==2&&event.id==EventId(1));}
            let weddings:Vec<_>=source.chronicle.held(..).filter_map(|event|couple::wedding(&content,&event)).collect();
            let mut guarded=couple::GuardedCouples::new(&source,&weddings,source.chronicle.len());
            for event in source.chronicle.held(..) {guarded.push(&content,&weddings,&event);}
            let actual=guarded.finish().unwrap();
            assert_eq!(actual,couple::Couples::new(&source,&content));
            let couple=actual.of(EventId(1)).unwrap();
            assert_eq!((couple.dates,couple.hunts,couple.heirs.len(),couple.breaches.len(),couple.together),(1,2,1,2,false));
            assert_eq!(couple.breaches.iter().map(|breach|breach.event).collect::<Vec<_>>(),vec![EventId(5),EventId(6)]);
        }
        world.chronicle.clear();
        let guarded=couple::GuardedCouples::new(&world,&[],0).finish().unwrap();
        assert_eq!(guarded,couple::Couples::new(&world,&content));
        let scores=[];
        let shape=history::Causes::new(&world).shape();
        let actual=BiographyIndex::build_with_inputs(&world,&content,&scores,&[],&[],i32::MIN,shape.clone(),BiographyInputs::read(&world,&content));
        let expected=BiographyIndex::build_with_inputs(&world,&content,&scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&world,&content));
        for player in (0..world.players.len()).map(|id|PlayerId(id as u32)) {
            assert_eq!(actual.lines(player),expected.lines(player));
            assert_eq!(actual.chapters(player),expected.chapters(player));
            assert_eq!(actual.opening(player),expected.opening(player));
            assert_eq!(actual.closing(player),expected.closing(player));
            assert_eq!(actual.nerve(player),expected.nerve(player));
        }
    }
    #[test]
    fn wedding_guard_bounds_ids_overflow_and_actual_count() {
        let (content,mut world)=fixture();
        let event=recorded(&content,0,10,"wedding",&[0,1],7);
        world.chronicle=vec![event.clone()].into();
        let weddings=vec![couple::wedding(&content,&event).unwrap()];
        if usize::BITS>32 {assert!(couple::GuardedCouples::new(&world,&weddings,u32::MAX as usize).finish().is_some());}
        assert!(couple::GuardedCouples::new(&world,&[weddings[0],weddings[0]],usize::MAX).finish().is_none());
        assert!(couple::GuardedCouples::new(&world,&[weddings[0],weddings[0]],u32::MAX as usize).finish().is_none());
        let mut invalid=weddings.clone();invalid[0].3=PlayerId(u32::MAX);
        world.players[0].life=Life::Dead {at:SimTime(1),event:EventId(0)};
        assert!(couple::GuardedCouples::new(&world,&invalid,1).finish().is_none());
        world.chronicle[0].actors[1]=PlayerId(u32::MAX);
        assert_eq!(couple::Couples::from_weddings(&world,&content,invalid),couple::Couples::new(&world,&content));
        let mut guarded=couple::GuardedCouples::new(&world,&weddings,1);
        guarded.push(&content,&weddings,&event);
        assert!(guarded.finish().is_some());
        let mut guarded=couple::GuardedCouples::new(&world,&weddings,1);
        guarded.push(&content,&weddings,&event);guarded.push(&content,&weddings,&event);
        assert!(guarded.finish().is_none());
        let mut empty=couple::GuardedCouples::new(&world,&[],0);
        empty.push(&content,&[],&event);
        assert!(empty.finish().is_none());
    }
    #[test]
    fn guarded_weddings_match_frozen_history() {
        let (content,mut world)=fixture();
        let count=a2_model::chronicle::CHUNK_EVENTS;
        let mut events:Vec<_>=(0..count).map(|id|recorded(&content,id as u32,id as u32,"wealth-loss",&[],0)).collect();
        events[1]=recorded(&content,1,10,"wedding",&[0,1],7);
        events[2]=recorded(&content,2,20,"heir-named",&[0,1],0);
        events[3]=recorded(&content,3,30,"fidelity-breached",&[0,2],7);
        world.chronicle=a2_model::chronicle::ChronicleLog::frozen([events]);
        let weddings:Vec<_>=world.chronicle.held(..).filter_map(|event|couple::wedding(&content,&event)).collect();
        let mut guarded=couple::GuardedCouples::new(&world,&weddings,world.chronicle.len());
        for event in world.chronicle.held(..) {guarded.push(&content,&weddings,&event);}
        assert_eq!(guarded.finish().unwrap(),couple::Couples::new(&world,&content));
        let scores=vec![1000;world.chronicle.len()];
        let shape=history::Causes::new(&world).shape();
        let actual=BiographyIndex::build_with_inputs(&world,&content,&scores,&[],&[],i32::MIN,shape.clone(),BiographyInputs::read(&world,&content));
        let expected=BiographyIndex::build_with_inputs(&world,&content,&scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&world,&content));
        for player in (0..world.players.len()).map(|id|PlayerId(id as u32)) {
            assert_eq!(actual.lines(player),expected.lines(player));
            assert_eq!(actual.chapters(player),expected.chapters(player));
            assert_eq!(actual.opening(player),expected.opening(player));
            assert_eq!(actual.closing(player),expected.closing(player));
            assert_eq!(actual.nerve(player),expected.nerve(player));
        }
    }
    #[test]
    fn guarded_weddings_preserve_malformed_segment_results() {
        let (content,mut world)=fixture();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned())).unwrap();
        for first_id in [0,1,3,u32::MAX] {
            world.chronicle=vec![recorded(&content,first_id,10,"wedding",&[0,1],7),recorded(&content,0,20,"heir-named",&[0,1],0)].into();
            world.chronicle.seal(1,|_|false);world.chronicle.seal(2,|_|false);
            let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let weddings:Vec<_>=world.chronicle.held(..).filter_map(|event|couple::wedding(&content,&event)).collect();
                let mut guarded=couple::GuardedCouples::new(&world,&weddings,world.chronicle.len());
                for event in world.chronicle.held(..) {guarded.push(&content,&weddings,&event);}
                guarded.finish().unwrap_or_else(||couple::Couples::from_weddings(&world,&content,weddings))
            }));
            let expected=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||couple::Couples::new(&world,&content)));
            match (actual,expected) {
                (Ok(actual),Ok(expected))=>assert_eq!(actual,expected,"first_id={first_id}"),
                (Err(actual),Err(expected))=>assert_eq!(message(actual),message(expected),"first_id={first_id}"),
                _=>panic!("different malformed segment result: first_id={first_id}"),
            }
        }
    }
    #[test]
    fn invalid_wedding_fallback_preserves_context_failure_order() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,10,"wedding",&[0,1],7)].into();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned())).unwrap();
        for bad_score in [false,true] {
            world.chronicle[0].actors[1]=PlayerId(1);
            let mut actual=BiographyInputs::read(&world,&content);
            let mut expected=BiographyInputs::read(&world,&content);
            let BiographyWeddings::Shared(weddings)=&mut actual.weddings else {unreachable!()};
            weddings[0].3=PlayerId(u32::MAX);
            expected.weddings=BiographyWeddings::Separate;
            let shape=history::Causes::new(&world).shape();
            world.chronicle[0].actors[1]=PlayerId(u32::MAX);
            let scores:&[i64]=if bad_score {&[]} else {&[0]};
            let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyIndex::build_with_inputs(&world,&content,scores,&[],&[],i32::MIN,shape.clone(),actual)));
            let expected=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyIndex::build_with_inputs(&world,&content,scores,&[],&[],i32::MIN,shape,expected)));
            let actual=message(actual.err().unwrap());let expected=message(expected.err().unwrap());
            assert_eq!(actual,expected);
            assert!(if bad_score {actual.contains("one notability score per chronicle event")} else {actual.contains("4294967295")});
        }
    }
    #[test]
    fn wedding_projection_retains_only_qualifying_weddings() {
        let (content,mut world)=fixture();
        let mut events:Vec<_>=(0..2000).map(|id|recorded(&content,id,id,"wealth-loss",&[],0)).collect();
        events[50]=recorded(&content,50,50,"wedding",&[0,1,2],7);
        events[1000]=recorded(&content,1000,1000,"wedding",&[0],8);
        events[1500]=recorded(&content,1500,1500,"wedding",&[2,3],9);
        world.chronicle=events.into();
        for sealed in [false,true] {
            let mut source=world.clone();
            if sealed {source.chronicle.seal(1800,|event|event.id==EventId(50));}
            let BiographyWeddings::Shared(weddings)=BiographyInputs::read(&source,&content).weddings else {unreachable!()};
            assert_eq!(weddings,vec![(EventId(50),SimTime(50),PlayerId(0),PlayerId(1),7),(EventId(1500),SimTime(1500),PlayerId(2),PlayerId(3),9)]);
            assert_eq!(couple::Couples::from_weddings(&source,&content,weddings),couple::Couples::new(&source,&content));
        }
    }
    #[test]
    fn shared_weddings_preserve_malformed_and_error_order() {
        let (content,mut world)=fixture();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned())).unwrap();
        for case in 0..10 {
            world.players[0].life=if case==8 {Life::Dead {at:SimTime(1),event:EventId(0)}} else {Life::Alive};
            let mut first=recorded(&content,0,10,"wedding",&[0,1],7);
            let mut second=recorded(&content,1,20,"wedding",&[1,2],8);
            match case {
                0=>first.actors=vec![PlayerId(999),PlayerId(u32::MAX)],
                1=>first.actors=vec![PlayerId(0),PlayerId(999)],
                2=>{first.actors=vec![PlayerId(999)];second.actors=vec![PlayerId(u32::MAX),PlayerId(999)];},
                3=>{first.kind=ChronicleKindId(u16::MAX);second.actors=vec![PlayerId(999),PlayerId(u32::MAX)];},
                4=>{first.actors=vec![PlayerId(999),PlayerId(u32::MAX)];second.kind=ChronicleKindId(u16::MAX);},
                5=>second.id=EventId(0),
                6=>{second.id=EventId(0);second.actors=vec![PlayerId(999),PlayerId(0)];},
                7=>{first.actors.clear();second.actors=vec![PlayerId(0)];},
                8=>first.actors=vec![PlayerId(0),PlayerId(999)],
                _=>first.actors=vec![PlayerId(0),PlayerId(1),PlayerId(999)],
            }
            world.chronicle=vec![first,second].into();
            for storage in 0..3 {
                let mut source=world.clone();
                if storage>0 {source.chronicle.seal(1,|_|storage==2);}
                let weddings=source.chronicle.held(..).filter_map(|event|couple::wedding(&content,&event)).collect();
                let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||couple::Couples::from_weddings(&source,&content,weddings)));
                let expected=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||couple::Couples::new(&source,&content)));
                match (actual,expected) {
                    (Ok(actual),Ok(expected))=>assert_eq!(actual,expected,"case={case} storage={storage}"),
                    (Err(actual),Err(expected))=>assert_eq!(message(actual),message(expected),"case={case} storage={storage}"),
                    _=>panic!("different couple outcome: case={case} storage={storage}"),
                }
                for scores in [&[][..],&[0,0][..]] {
                    let shape=history::Causes::new(&source).shape();
                    let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyIndex::build(&source,&content,scores,&[],&[],i32::MIN,shape.clone())));
                    let expected=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        assert_eq!(scores.len(),source.chronicle.len(),"one significance score per chronicle event");
                        BiographyIndex::build_with_inputs(&source,&content,scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&source,&content))
                    }));
                    match (actual,expected) {
                        (Ok(actual),Ok(expected))=>for player in (0..source.players.len()).map(|id|PlayerId(id as u32)) {assert_eq!(actual.lines(player),expected.lines(player));},
                        (Err(actual),Err(expected))=>assert_eq!(message(actual),message(expected),"case={case} storage={storage} scores={}",scores.len()),
                        _=>panic!("different biography outcome: case={case} storage={storage} scores={}",scores.len()),
                    }
                }
            }
        }
    }
    #[test]
    fn biography_evidence_uses_singular_for_one_unlisted_event() {
        let mut line=BiographyLine {from:SimTime(0),to:SimTime(0),text:"A life.".into(),mentions:vec![],evidence:(0..4).map(EventId).collect(),tally:false,felt:None};
        assert_eq!(line.render(true),"Day 0 · A life. (evidence: #0, #1, #2; 1 more recorded event)");
        line.evidence.push(EventId(4));
        assert_eq!(line.render(true),"Day 0 · A life. (evidence: #0, #1, #2; 2 more recorded events)");
    }
    fn recorded(content:&Content,id:u32,time:u32,kind:&str,actors:&[u32],value:i32)->ChronicleEvent {
        ChronicleEvent {id:EventId(id),time:SimTime(time),kind:content.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap().id,
            actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:None,value,expedition:None,fact:None,second:None}
    }
    #[test]
    fn shared_goals_match_original_reader_and_complete_biographies() {
        let (content,mut whole)=fixture();
        let goal=content.goals.iter().find(|goal|goal.name=="earn-col").unwrap();
        let other=content.goals.iter().find(|other|other.id!=goal.id).unwrap();
        let reason=|id|Reason {reference:ReasonRef::Event(EventId(id)),weight:100};
        let mut choice=recorded(&content,0,6000,"goal-achieved",&[0],i32::from(goal.id.0));choice.reasons=vec![reason(6)];
        let mut actorless=recorded(&content,1,6001,"goal-achieved",&[],i32::from(goal.id.0));actorless.reasons=vec![reason(6)];
        let mut wrong_actor=recorded(&content,2,6002,"goal-achieved",&[1],i32::from(goal.id.0));wrong_actor.reasons=vec![reason(6)];
        let mut wrong_kind=recorded(&content,3,6003,"goal-achieved",&[0],i32::from(other.id.0));wrong_kind.reasons=vec![reason(6)];
        let mut future=recorded(&content,4,6004,"goal-achieved",&[0],i32::from(goal.id.0));future.reasons=vec![reason(7)];
        whole.chronicle=vec![choice,actorless,wrong_actor,wrong_kind,future,recorded(&content,5,100,"goal-adopted",&[],i32::from(goal.id.0)),recorded(&content,6,1000,"goal-adopted",&[0,1],i32::from(goal.id.0)),recorded(&content,7,9000,"goal-adopted",&[0],i32::from(goal.id.0))].into();
        whole.time=SimTime(10000);
        for ids in 0..3 {
            let mut source=whole.clone();
            if ids>0 {
                let replacement=if ids==1 {[0,6,2,3,4,5,1,7]} else {[0,12,23,34,4,56,67,78]};
                for event in source.chronicle.iter_mut() {
                    event.id=EventId(replacement[event.id.index()]);
                    for reason in &mut event.reasons {if let ReasonRef::Event(id)=&mut reason.reference {*id=EventId(replacement[id.index()]);}}
                }
            }
            for storage in 0..5 {
                if storage==4&&ids>0 {continue;}
                let mut source=source.clone();
                if storage==4 {
                    let mut events:Vec<_>=source.chronicle.held(..).map(|event|event.into_owned()).collect();
                    while events.len()<a2_sim::state::CHUNK_EVENTS {let id=events.len() as u32;events.push(recorded(&content,id,10001+id,"wealth-loss",&[],0));}
                    source.chronicle=a2_sim::state::ChronicleLog::frozen([events]);
                } else if storage>0 {
                    source.chronicle.seal(4,|event|storage>=2&&event.id.0%2==0);
                    source.chronicle.seal(7,|event|storage>=2&&event.id.0%2==0);
                    if storage==3 {source.chronicle=source.chronicle.copy();}
                }
                let inputs=BiographyInputs::read(&source,&content);
                let BiographyEvidence::Shared {goals,..}=&inputs.evidence else {unreachable!()};
                let plain=|map:&AdoptedGoals|map.iter().map(|(&position,&(actor,goal))|(position,(actor,goal.time,goal.kind))).collect::<BTreeMap<_,_>>();
                assert_eq!(plain(goals),plain(&original_adopted_goals(&source,&content)),"ids={ids} storage={storage}");
                assert_eq!(goals.len(),2);
                assert_eq!(plain(goals)[&6],(PlayerId(0),SimTime(1000),i32::from(goal.id.0)));
                let causes=history::Causes::new(&source);
                let expected=cognitive_choices(&source,&content,&causes);
                let actual=cognitive_choices_with_goals(&source,&content,&causes,goals.clone(),|_|{});
                let plain_choices=|map:HashMap<EventId,CognitiveChoice>|map.into_iter().map(|(id,choice)|(id,(choice.goal,choice.goal_kind,choice.told))).collect::<BTreeMap<_,_>>();
                let expected=plain_choices(expected);assert_eq!(plain_choices(actual),expected,"ids={ids} storage={storage}");
                assert_eq!(expected.len(),1);
                let choice_id=source.chronicle.held(..).next().unwrap().id;
                let goal_id=source.chronicle.held(..).nth(6).unwrap().id;
                assert_eq!(expected[&choice_id].0,goal_id);
                let scores=vec![1000;source.chronicle.len()];
                let shape=causes.shape();
                let actual=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape.clone(),inputs);
                let expected=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&source,&content));
                for player in (0..source.players.len()).map(|id|PlayerId(id as u32)) {
                    assert_eq!(actual.lines(player),expected.lines(player));
                    assert_eq!(actual.chapters(player),expected.chapters(player));
                    assert_eq!(actual.opening(player),expected.opening(player));
                    assert_eq!(actual.closing(player),expected.closing(player));
                    assert_eq!(actual.nerve(player),expected.nerve(player));
                }
                assert!(actual.lines(PlayerId(0)).iter().any(|line|line.evidence==[choice_id,goal_id]));
            }
        }
    }
    #[test]
    fn shared_goal_collection_preserves_biography_panic_order() {
        let (content,mut world)=fixture();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned())).unwrap();
        for case in 0..6 {
            let mut first=recorded(&content,0,1,"goal-adopted",&[0],0);
            let mut second=recorded(&content,1,2,"goal-adopted",&[0],0);
            if case==0 {first.actors=vec![PlayerId(u32::MAX),PlayerId(999)];second.kind=ChronicleKindId(u16::MAX);}
            if case==1 {first.kind=ChronicleKindId(u16::MAX);first.actors.clear();second.kind=ChronicleKindId(u16::MAX-1);}
            if case==2 {first.kind=ChronicleKindId(u16::MAX);second.id=EventId(0);}
            if case==3 {first.kind=ChronicleKindId(u16::MAX);second.actors=vec![PlayerId(u32::MAX)];}
            if case==4 {first.actors=vec![PlayerId(999)];second.id=EventId(0);}
            if case==5 {second.id=EventId(0);}
            world.chronicle=vec![first,second].into();
            for storage in 0..3 {
                let mut source=world.clone();
                if storage>0 {source.chronicle.seal(1,|_|storage==2);}
                for scores in [&[][..],&[0][..],&[0,0][..],&[0,0,0][..]] {
                    let shape=history::Causes::new(&source).shape();
                    let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyIndex::build(&source,&content,scores,&[],&[],i32::MIN,shape.clone())));
                    let expected=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        assert_eq!(scores.len(),source.chronicle.len(),"one significance score per chronicle event");
                        BiographyIndex::build_with_inputs(&source,&content,scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&source,&content))
                    }));
                    match (actual,expected) {
                        (Err(actual),Err(expected))=>assert_eq!(message(actual),message(expected),"case={case} storage={storage} length={}",scores.len()),
                        _=>panic!("expected matching panics: case={case} storage={storage} length={}",scores.len()),
                    }
                }
            }
        }
    }
    #[test]
    fn world_outing_evidence_matches_uncached_telling_for_every_viewpoint() {
        use a2_base::ids::{ExpeditionId,FightId,MonsterId,PartyId};
        use a2_sim::bridge::FightResult;
        use a2_sim::expedition::{Band,Detail,Ending,Expedition,LogEntry,Logged,Mark,Tally};
        let (content,mut whole)=fixture();
        let mut first=recorded(&content,0,10,"discovery",&[0,1,2],0);first.expedition=Some(ExpeditionId(0));
        let mut second=recorded(&content,1,11,"discovery",&[0,1,2],0);second.expedition=Some(ExpeditionId(0));
        let ended=recorded(&content,2,20,"expedition-ended",&[0,1,2],0);
        let mut other=recorded(&content,3,30,"discovery",&[0,1,2],0);other.expedition=Some(ExpeditionId(1));
        let ended_other=recorded(&content,4,40,"expedition-ended",&[0,1,2],1);
        let ended_alone=recorded(&content,5,48,"expedition-ended",&[0],2);
        whole.chronicle=vec![first,second,ended,other,ended_other,ended_alone].into();whole.time=SimTime(50);
        let outing=Expedition {id:ExpeditionId(0),started:SimTime(1),ended:Some(SimTime(20)),origin:LocationId(0),deepest:LocationId(0),depth:0,leader:PlayerId(0),purpose:None,
            company:Band::Party(PartyId(0)),members:vec![PlayerId(0),PlayerId(1),PlayerId(2)],lost:vec![],ending:Ending::Home,tally:Tally {won:1,..Tally::default()},nerve:vec![],significance:1,
            detail:Some(Box::new(Detail {log:vec![LogEntry {time:SimTime(10),what:Logged::Event {mark:Mark::Found,event:EventId(0)}},LogEntry {time:SimTime(11),what:Logged::Event {mark:Mark::Found,event:EventId(1)}},
                LogEntry {time:SimTime(12),what:Logged::Fight {fight:FightId(0),place:LocationId(0),monster:MonsterId(0),count:1,boss:None,result:FightResult::Won,harm:1,remedies:0,xp:0,col:0}}],..Detail::default()}))};
        let mut without_log=outing.clone();without_log.id=ExpeditionId(1);without_log.started=SimTime(25);without_log.ended=Some(SimTime(40));without_log.detail=None;
        let mut alone=outing.clone();alone.id=ExpeditionId(2);alone.started=SimTime(41);alone.ended=Some(SimTime(48));alone.company=Band::Alone;alone.members=vec![PlayerId(0)];alone.tally=Tally::default();
        alone.detail.as_mut().unwrap().log.retain(|entry|matches!(entry.what,Logged::Fight {..}));
        whole.expeditions=vec![outing,without_log,alone].into();
        let mut sealed=whole.clone();sealed.chronicle.seal(6,|_|false);
        let mut expected=None;
        for world in [&whole,&sealed] {
            let direct=crate::outings::Outings::new(world,&content);
            let shared=crate::outings::Outings::new(world,&content);
            let mut results=Vec::new();
            for outing in &world.expeditions {
                let judged=direct.judged(outing).unwrap();
                if outing.id!=ExpeditionId(2) {
                    assert_eq!(judged.beat,crate::verdicts::Beat::Found(if outing.id==ExpeditionId(0) {EventId(0)} else {EventId(3)}));
                    assert_eq!(judged.event,Some(if outing.id==ExpeditionId(0) {EventId(0)} else {EventId(3)}));
                } else {
                    assert!(direct.tell(outing,Some(PlayerId(0))).unwrap().1.text.contains("One fight was against "));
                }
                for viewpoint in std::iter::once(None).chain((0..world.players.len()).map(|id|Some(PlayerId(id as u32)))) {
                    assert_eq!(shared.judged_world(outing.id),Some(judged));
                    let told=shared.tell_world(outing.id,viewpoint);
                    assert_eq!(told,direct.tell(outing,viewpoint));
                    results.push((judged,told));
                }
                let mut changed=outing.clone();changed.ending=Ending::Fled;
                assert_eq!(direct.judged(&changed).unwrap().verdict,crate::verdicts::Verdict::Rout);
                assert_ne!(direct.tell(&changed,Some(PlayerId(0))),shared.tell_world(outing.id,Some(PlayerId(0))));
                if outing.id==ExpeditionId(0) {
                    let mut changed_log=outing.clone();changed_log.started=SimTime(11);changed_log.detail=None;
                    assert_eq!(direct.judged(&changed_log).unwrap().beat,crate::verdicts::Beat::Found(EventId(1)));
                    assert_eq!(direct.judged(outing).unwrap().beat,crate::verdicts::Beat::Found(EventId(0)));
                }
                changed.ended=None;
                assert_eq!(direct.judged(&changed),None);
                assert_eq!(direct.tell(&changed,None),None);
            }
            if let Some(expected)=&expected {assert_eq!(&results,expected);} else {expected=Some(results);}
        }
        let resident=BiographyIndex::at_floor(&whole,&content,&[1000;6],i32::MIN);
        let sealed=BiographyIndex::at_floor(&sealed,&content,&[1000;6],i32::MIN);
        for player in (0..whole.players.len()).map(|id|PlayerId(id as u32)) {assert_eq!(resident.lines(player),sealed.lines(player));}
    }
    #[test]
    fn life_context_matches_whole_history_with_sealed_out_of_order_events() {
        let (content,mut whole)=fixture();
        whole.chronicle=vec![
            recorded(&content,41,3000,"boss-attempt",&[1,0,0],7),
            recorded(&content,11,2000,"separated",&[0,1],0),
            recorded(&content,79,4000,"widowed",&[0,2],0),
            recorded(&content,32,2000,"separated",&[3,0,0],0),
            recorded(&content,90,1000,"boss-attempt",&[0,0,1],7),
            recorded(&content,14,1000,"widowed",&[1,0],0),
            recorded(&content,50,1500,"separated",&[0,0,4],0),
            recorded(&content,3,2000,"widowed",&[0,1,1],0),
            recorded(&content,29,2500,"boss-attempt",&[2,2],8),
            recorded(&content,88,3000,"boss-attempt",&[2,0,0],0),
            recorded(&content,60,3500,"wedding",&[0,1],0),
            recorded(&content,7,3500,"clear-missed",&[0],0),
        ].into();
        let mut dense=whole.clone();
        for (position,event) in dense.chronicle.iter_mut().enumerate() {event.id=EventId(position as u32);}
        let mut sealed=dense.clone();sealed.chronicle.seal(5,|event|event.id==EventId(3));sealed.chronicle.seal(9,|_|false);
        assert!(sealed.chronicle.get(0).is_none()&&sealed.chronicle.get(3).is_some()&&sealed.chronicle.get(7).is_none());
        for source in [&whole,&sealed] {
            let index=LifeContext::new(source,&content);
            for player in (0..6).map(PlayerId) {
                for time in [0,1000,1500,2000,2001,2500,3000,3500,4000,4001,5000].map(SimTime) {
                    for value in [0,7,8,9] {
                        let expected=whole.chronicle.iter().filter(|event|event.actors.contains(&player)).any(|event|event.value==value&&event.time<time&&content.chronicle_kinds[event.kind.index()].name=="boss-attempt");
                        assert_eq!(index.attempted_before(player,value,time),expected,"{player:?} {value} {time:?}");
                    }
                    for spouse in (0..6).map(PlayerId) {
                        let expected=whole.chronicle.iter().enumerate().filter(|(_,event)|event.actors.contains(&player))
                            .filter(|(_,earlier)|earlier.time<time&&earlier.actors.first().copied().is_some_and(|first|first==player||earlier.actors.get(1)==Some(&player)))
                            .filter_map(|(position,earlier)| {
                                let name=content.runtime.chronicle_name(earlier.kind)?;
                                let late=earlier.actors.iter().copied().find(|&id|id!=player)?;
                                match name {
                                    ChronicleName::Widowed if earlier.actors.first()==Some(&player)=>Some(PriorMarriage {position,late,at:earlier.time,widowed:true}),
                                    ChronicleName::Separated=>Some(PriorMarriage {position,late,at:earlier.time,widowed:false}),
                                    _=>None,
                                }
                            }).filter(|entry|entry.late!=spouse).last();
                        assert_eq!(index.prior_marriage(player,spouse,time),expected,"{player:?} {spouse:?} {time:?}");
                    }
                }
            }
            assert_eq!(index.prior_marriage(PlayerId(0),PlayerId(1),SimTime(3500)),Some(PriorMarriage {position:6,late:PlayerId(4),at:SimTime(1500),widowed:false}));
            assert_eq!(index.prior_marriage(PlayerId(0),PlayerId(4),SimTime(3500)),Some(PriorMarriage {position:7,late:PlayerId(1),at:SimTime(2000),widowed:true}));
            assert!(index.attempted_before(PlayerId(0),7,SimTime(1001)));
            assert!(!index.attempted_before(PlayerId(0),7,SimTime(1000)));
        }
        let histories:Vec<Vec<(&ChronicleEvent,i64)>>=(0..dense.players.len()).map(|player|dense.chronicle.iter().filter(|event|event.actors.contains(&PlayerId(player as u32))).map(|event|(event,1000)).collect()).collect();
        let recall=vec![BTreeSet::new();whole.players.len()];let cognition=HashMap::new();
        let tell=|source:&World| {
            let templates=source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
            let context=Context {nerve:nerve::NerveIndex::read(source,&content),promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates,events:&histories,life_context:LifeContext::new(source,&content),recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(source),clears:crate::floors::clears(source,&content),ledgers:work::Ledgers::new(histories.iter().enumerate().map(|(index,events)|work::Ledger::of(&content,PlayerId(index as u32),events)).collect()),outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            [10,11].map(|position|{let telling=context.turn(&dense.chronicle[position],PlayerId(0)).unwrap().0;(telling.kind,telling.line)})
        };
        let lines=tell(&dense);assert_eq!(tell(&sealed),lines);
        assert!(lines[0].1.text.contains(history::player_name(&whole,&content,PlayerId(4))),"{}",lines[0].1.text);
        assert_eq!(lines[1].0,"biography-clear-missed-after-march");
        assert_eq!(lines[0].1.evidence,vec![EventId(10)]);
        assert_eq!(lines[1].1.evidence,vec![EventId(11)]);
    }
    #[test]
    fn sealed_notability_and_couples_match_whole_with_nonresident_causes() {
        let (content,mut whole)=fixture();
        let mut events=vec![recorded(&content,0,10,"date-kept",&[0,1],0),recorded(&content,1,20,"wedding",&[0,1],7),
            recorded(&content,2,30,"fidelity-breached",&[0,2],7),recorded(&content,3,40,"separated",&[0,1],0),
            recorded(&content,4,50,"death",&[0,0],0),recorded(&content,5,60,"death",&[1],0)];
        events[4].reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:100});
        events[5].reasons.push(Reason {reference:ReasonRef::Event(EventId(4)),weight:100});
        whole.chronicle=events.into();
        let mut sealed=whole.clone();sealed.chronicle.seal(2,|event|event.id==EventId(1));sealed.chronicle.seal(5,|_|false);
        assert!(sealed.chronicle.get(0).is_none()&&sealed.chronicle.get(4).is_none());
        let reference=notability::Reckoning::new(&whole,&content);
        let actual=notability::Reckoning::new(&sealed,&content);
        assert_eq!((0..whole.chronicle.len()).map(|at|actual.parts(at)).collect::<Vec<_>>(),(0..whole.chronicle.len()).map(|at|reference.parts(at)).collect::<Vec<_>>());
        assert!(reference.parts(0).consequence>0);
        assert_eq!(notability::top_stakes_events_by_person(&sealed,&content,&actual.scores()),notability::top_stakes_events_by_person(&whole,&content,&reference.scores()));
        let ranked=notability::top_stakes_events_by_person(&sealed,&content,&[0,0,0,0,1000,1000]);
        assert_eq!(ranked[0],BTreeSet::from([EventId(4)]));assert_eq!(ranked[1],BTreeSet::from([EventId(5)]));
        let expected=couple::Couples::new(&whole,&content);let actual=couple::Couples::new(&sealed,&content);
        assert_eq!(actual.wedding_before(PlayerId(0),PlayerId(1),SimTime(20)),expected.wedding_before(PlayerId(0),PlayerId(1),SimTime(20)));
        let (expected,actual)=(expected.of(EventId(1)).unwrap(),actual.of(EventId(1)).unwrap());
        assert_eq!((actual.dates,actual.hunts,&actual.heirs,actual.together),(expected.dates,expected.hunts,&expected.heirs,expected.together));
        assert_eq!(actual.breaches.iter().map(|b|(b.event,b.at,b.unfaithful,b.lover)).collect::<Vec<_>>(),expected.breaches.iter().map(|b|(b.event,b.at,b.unfaithful,b.lover)).collect::<Vec<_>>());
        assert_eq!((actual.dates,actual.breaches.len(),actual.together),(1,1,false));
    }
    /// The lives as told, every event scored as a notable one.
    fn index(world:&World,content:&Content)->BiographyIndex {BiographyIndex::new(world,content,&vec![1000;world.chronicle.len()])}
    /// Every highlight told, whatever it scored: for what is about who a line is told to and in what words.
    fn everything(world:&World,content:&Content)->BiographyIndex {BiographyIndex::at_floor(world,content,&vec![100;world.chronicle.len()],i32::MIN)}
    /// As `index`, with what the shipped story pack recognises in the chronicle told too. The
    /// chronicle must then be one a world could record: every event with what its kind requires.
    fn recognising(world:&World,content:&Content)->BiographyIndex {
        let story=a2_cardinal::story::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),&[],content).unwrap();
        let recognised=crate::stories::Recognised::of(&story.program().unwrap(),world,content).unwrap();
        BiographyIndex::build(world,content,&vec![1000;world.chronicle.len()],&recognised.lines,&[],i32::MIN,history::Causes::new(world).shape())
    }
    /// An event that carries a promise.
    fn promised(content:&Content,id:u32,time:u32,kind:&str,actors:&[u32],promise:u32)->ChronicleEvent {
        ChronicleEvent {commitment:Some(a2_base::ids::CommitmentId(promise)),..recorded(content,id,time,kind,actors,0)}
    }

    /// The kinds a life story reads are the kinds the functions that read lines from events name, and a kind that is no more is not listed.
    #[test]
    fn the_kinds_a_life_story_reads_are_those_the_functions_that_read_them_name() {
        let (content,_)=fixture();
        let own=include_str!("biography.rs");
        let between=|source:&'static str,from:&str,to:&str|{let start=source.find(from).expect("a function to read");&source[start..start+source[start..].find(to).expect("its end")]};
        let readers=[
            between(own,"    fn turn(&self","    fn first_wonder("),
            between(own,"    fn leisure_turn(&self","    fn trade_way("),
            between(own,"    fn candidates(&self","#[cfg(test)]\nimpl BiographyIndex"),
            between(include_str!("biography/fare.rs"),"    pub(super) fn fare_turn(&self","    /// The lines no one event carries"),
            between(include_str!("biography/nerve.rs"),"    pub(super) fn nerve_chapter(&self","#[cfg(test)]"),
        ];
        for kind in &content.chronicle_kinds {
            let named=readers.iter().any(|source|source.contains(&format!("\"{}\"",kind.name)));
            assert!(!named||READ_KINDS.contains(&kind.name.as_str()),"`{}` is named where lines are read from events but is not in READ_KINDS",kind.name);
        }
        for listed in READ_KINDS {assert!(content.chronicle_kinds.iter().any(|kind|kind.name==*listed),"READ_KINDS lists `{listed}`, which is no kind of the pack");}
        assert!(READ_KINDS.windows(2).all(|pair|pair[0]<pair[1]),"READ_KINDS is in order, without repeats");
    }

    #[test]
    fn a_biography_can_tell_a_belief_that_led_to_a_later_choice() {
        let (content,mut world)=fixture();
        let goal=content.goals.iter().find(|goal|goal.name=="earn-col").expect("earning goal");
        let method=content.methods.iter().find(|method|method.goal==goal.id).expect("a method for coin");
        let fact=content.facts.iter().find(|fact|fact.name=="zone-danger").expect("zone danger fact");
        let location=content.locations[0].id;
        let goal=recorded(&content,0,1440,"goal-adopted",&[0],i32::from(goal.id.0));
        let mut choice=recorded(&content,1,2880,"intention-change",&[0],0);
        choice.second=Some(i32::from(method.id.0));
        choice.reasons=vec![
            Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:fact.id,a:u32::from(location.0),b:0}),weight:1000},
            Reason {reference:ReasonRef::Event(goal.id),weight:1000},
        ];
        world.chronicle=vec![goal,choice].into();
        let lives=everything(&world,&content);
        let line=lives.lines(PlayerId(0)).iter().find(|line|line.evidence==[EventId(1),EventId(0)]).expect("the choice is told with its evidence");
        assert!(line.text.contains("belief about")&&line.text.contains(&content.methods[method.id.index()].says),"{}",line.text);
    }

    #[test]
    fn a_biography_can_tell_a_goal_pursued_across_days() {
        let (content,mut world)=fixture();
        let goal=content.goals.iter().find(|goal|goal.name=="earn-col").expect("earning goal");
        let method=content.methods.iter().find(|method|method.goal==goal.id).expect("a method for earning");
        let adopted=recorded(&content,0,1440,"goal-adopted",&[0],i32::from(goal.id.0));
        let mut choice=recorded(&content,1,4320,"intention-change",&[0],0);
        choice.second=Some(i32::from(method.id.0));
        choice.reasons=vec![Reason {reference:ReasonRef::Event(adopted.id),weight:1000}];
        world.chronicle=vec![adopted,choice].into();
        let lives=everything(&world,&content);
        let line=lives.lines(PlayerId(0)).iter().find(|line|line.evidence==[EventId(1),EventId(0)]).expect("the pursuit is told with its evidence");
        assert!(line.text.contains("since day 1")&&line.text.contains("then chose to")&&line.text.contains(&content.methods[method.id.index()].says),"{}",line.text);
        assert!(!line.text.contains("belief"),"{}",line.text);
        let choice=world.chronicle[1].clone();
        let read=|world:&World| {
            let choices=cognitive_choices(world,&content,&history::Causes::new(world));
            let chosen=&choices[&choice.id];(chosen.goal,chosen.goal_kind,chosen.told.text.clone())
        };
        let expected=read(&world);
        let mut sealed=world.clone();sealed.chronicle.seal(1,|_|false);sealed.chronicle.seal(2,|_|false);
        assert_eq!(read(&sealed),expected);
    }

    #[test]
    fn cognitive_choices_skip_other_people_and_unmatched_goals() {
        let (content,mut whole)=fixture();
        let goal=content.goals.iter().find(|goal|goal.name=="earn-col").unwrap();
        let other=content.goals.iter().find(|other|other.id!=goal.id).unwrap();
        let mut outcome=recorded(&content,3,6000,"goal-achieved",&[0],i32::from(goal.id.0));
        outcome.reasons=(0..3).map(|id|Reason {reference:ReasonRef::Event(EventId(id)),weight:100}).collect();
        whole.chronicle=vec![recorded(&content,0,1000,"goal-adopted",&[0],i32::from(goal.id.0)),recorded(&content,1,2000,"goal-adopted",&[1],i32::from(goal.id.0)),recorded(&content,2,3000,"goal-adopted",&[0],i32::from(other.id.0)),outcome].into();
        let read=|world:&World| {let choices=cognitive_choices(world,&content,&history::Causes::new(world));let choice=&choices[&EventId(3)];(choice.goal,choice.goal_kind,choice.told.clone())};
        let expected=read(&whole);assert_eq!(expected.0,EventId(0));
        let mut sealed=whole.clone();sealed.chronicle.seal(1,|_|false);sealed.chronicle.seal(2,|event|event.id==EventId(1));sealed.chronicle.seal(3,|_|false);
        assert_eq!(read(&sealed),expected);
    }
    #[test]
    fn cognitive_biography_matches_with_sparse_cause_ids() {
        let (content,mut whole)=fixture();
        let goal=content.goals.iter().find(|goal|goal.name=="earn-col").unwrap();
        let method=content.methods.iter().find(|method|method.goal==goal.id).unwrap();
        let adopted=recorded(&content,0,1440,"goal-adopted",&[0],i32::from(goal.id.0));
        let mut middle=recorded(&content,1,2000,"discovery",&[0],0);
        middle.reasons.push(Reason {reference:ReasonRef::Event(adopted.id),weight:100});
        let mut choice=recorded(&content,2,4320,"intention-change",&[0],0);
        choice.second=Some(i32::from(method.id.0));choice.reasons.push(Reason {reference:ReasonRef::Event(middle.id),weight:100});
        whole.chronicle=vec![adopted,middle,choice].into();
        let expected=everything(&whole,&content).lines(PlayerId(0)).to_vec();
        assert!(expected.iter().any(|line|line.evidence==[EventId(2),EventId(0)]));
        let mut sparse=whole.clone();
        sparse.chronicle[0].id=EventId(91);sparse.chronicle[1].id=EventId(7);sparse.chronicle[2].id=EventId(44);
        sparse.chronicle[1].reasons[0].reference=ReasonRef::Event(EventId(91));
        sparse.chronicle[2].reasons[0].reference=ReasonRef::Event(EventId(7));
        let mut actual=everything(&sparse,&content).lines(PlayerId(0)).to_vec();
        for line in &mut actual {for id in &mut line.evidence {*id=match id.0 {91=>EventId(0),7=>EventId(1),44=>EventId(2),_=>panic!("unexpected event")};}}
        assert_eq!(actual,expected);
    }
    #[test]
    fn a_biography_can_tell_a_multiday_goal_pursuit_to_its_outcome() {
        let (content,mut world)=fixture();
        let goal=content.goals.iter().find(|goal|goal.name=="earn-col").expect("earning goal");
        let adopted=recorded(&content,0,1440,"goal-adopted",&[0],i32::from(goal.id.0));
        let mut achieved=recorded(&content,1,4*1440,"goal-achieved",&[0],i32::from(goal.id.0));
        achieved.reasons=vec![Reason {reference:ReasonRef::Event(adopted.id),weight:1000}];
        world.chronicle=vec![adopted,achieved].into();
        let lives=everything(&world,&content);
        let line=lives.lines(PlayerId(0)).iter().find(|line|line.evidence==[EventId(1),EventId(0)]).expect("the achieved pursuit is told with its evidence");
        assert!(line.text.contains("pursued coin from day 1 until day 4")&&line.text.contains("achieved it"),"{}",line.text);
    }

    #[test]
    fn an_unlinked_goal_does_not_displace_a_life_highlight() {
        let (content,world)=fixture();
        let templates:HashMap<_,_>=world.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
        let histories:Vec<Vec<(&ChronicleEvent,i64)>>=vec![Vec::new();world.players.len()];
        let recall=vec![BTreeSet::new();world.players.len()];
        let own=highlights::FeelingIndex::new(&content,world.players.len(),&world.chronicle);
        let cognition=HashMap::new();
        let context=Context {life_context:LifeContext::new(&world,&content),nerve:nerve::NerveIndex::read(&world,&content),promise_outcomes:fare::PromiseOutcomes::read(&world,&content),world:&world,reader:RefCell::new(world.chronicle.reader()),content:&content,templates,events:&histories,recall:&recall,own,stories:&[],promoted:&[],
            causes:history::Causes::new(&world),clears:crate::floors::clears(&world,&content),
            ledgers:work::Ledgers::new(histories.iter().enumerate().map(|(index,events)|work::Ledger::of(&content,PlayerId(index as u32),events)).collect()),
            outings:crate::outings::Outings::new(&world,&content),couples:couple::Couples::new(&world,&content),floor:i32::MIN,
            reads:reading_kinds(&content),cognition:&cognition};
        let candidate=|theme,score,text:&str,evidence:Vec<EventId>|Candidate {
            line:Telling {line:BiographyLine {from:SimTime(0),to:SimTime(0),text:text.into(),mentions:Vec::new(),evidence,tally:false,felt:None},
                kind:if theme==Theme::Cognition {COGNITIVE_CHOICE} else {"fixture"},values:Vec::new(),repeat:String::new(),count:1},
            theme,score,mandatory:false,role:Role::Event};
        let mut candidates:Vec<_>=[Theme::Survival,Theme::Promises,Theme::Career,Theme::Personality,Theme::Boss,Theme::Discovery]
            .into_iter().enumerate().map(|(index,theme)|candidate(theme,i64::MAX,&format!("event {index}."),Vec::new())).collect();
        candidates.push(candidate(Theme::Cognition,0,"They pursued keeping company, then let it go.",vec![EventId(0)]));
        let told=context.choose(PlayerId(0),candidates,&Repeats(BTreeMap::new()),&mut BTreeMap::new());
        assert!(!told.iter().any(|placed|placed.line.evidence==[EventId(0)]));
    }

    #[test]
    fn causal_join_matches_with_sealed_evidence() {
        let (content,mut world)=fixture();
        let first=recorded(&content,0,1440,"near-death",&[0],0);
        let mut second=recorded(&content,1,1441,"career-change",&[0],0);
        second.reasons.push(Reason {reference:ReasonRef::Event(first.id),weight:100});
        world.chronicle=vec![first,second].into();
        let mut sealed=world.clone();sealed.chronicle.seal(2,|_|false);
        assert!(sealed.chronicle.get(1).is_none());
        let join=|world:&World| {
            let templates:HashMap<_,_>=world.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
            let events:Vec<Vec<(&ChronicleEvent,i64)>>=vec![Vec::new();world.players.len()];
            let recall=vec![BTreeSet::new();world.players.len()];
            let cognition=HashMap::new();
            let context=Context {life_context:LifeContext::new(world,&content),nerve:nerve::NerveIndex::read(world,&content),promise_outcomes:fare::PromiseOutcomes::read(world,&content),world,reader:RefCell::new(world.chronicle.reader()),content:&content,templates,events:&events,recall:&recall,own:highlights::FeelingIndex::new(&content,world.players.len(),&world.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(world),clears:crate::floors::clears(world,&content),ledgers:work::Ledgers::new(events.iter().enumerate().map(|(index,events)|work::Ledger::of(&content,PlayerId(index as u32),events)).collect()),outings:crate::outings::Outings::new(world,&content),couples:couple::Couples::new(world,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            let line=|id,text:&str,time|Placed {line:BiographyLine {from:SimTime(time),to:SimTime(time),text:text.into(),mentions:Vec::new(),evidence:vec![EventId(id)],tally:false,felt:None},turn:false,joinable:true};
            context.join_caused(vec![line(0,"A first event.",1440),line(1,"A second event.",1441)])
        };
        let expected=join(&world);let actual=join(&sealed);
        assert_eq!(actual,expected);
        assert_eq!(actual.len(),1);
        assert_eq!(actual[0].0.evidence,vec![EventId(0),EventId(1)]);
        assert!(actual[0].0.text.contains("first event")&&actual[0].0.text.contains("second event"));
    }

    #[test]
    fn cached_causal_join_matches_reader_oracle() {
        let (content,mut whole)=fixture();
        let mut events:Vec<_>=(0..9).map(|id|recorded(&content,id,1440+id,"near-death",&[0],0)).collect();
        for id in [1,3,5,7] {events[id].reasons.push(Reason {reference:ReasonRef::Event(EventId(id as u32-1)),weight:100});}
        whole.chronicle=events.into();
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|_|false);sealed.chronicle.seal(6,|_|false);sealed.chronicle.seal(9,|_|false);
        let mut shared=sealed.clone();let _copy=shared.chronicle.copy();
        let mut retained=whole.clone();retained.chronicle.seal(3,|event|event.id==EventId(1));retained.chronicle.seal(6,|_|false);retained.chronicle.seal(9,|_|false);retained.chronicle[1].reasons.clear();
        let mut shared_retained=retained.clone();let _copy=shared_retained.chronicle.copy();
        let mut shifted=whole.clone();shifted.chronicle[1].id=EventId(2);shifted.chronicle[2].id=EventId(1);shifted.chronicle.seal(3,|_|false);shifted.chronicle.seal(6,|_|false);shifted.chronicle.seal(9,|_|false);
        let mut duplicate=whole.clone();duplicate.chronicle[8].id=EventId(7);duplicate.chronicle.seal(3,|_|false);duplicate.chronicle.seal(6,|_|false);duplicate.chronicle.seal(9,|_|false);
        let join=|source:&World,cached:bool,missing:Option<EventId>| {
            let events:Vec<Vec<(&ChronicleEvent,i64)>>=vec![Vec::new();source.players.len()];
            let recall=vec![BTreeSet::new();source.players.len()];let cognition=HashMap::new();
            let causes=history::Causes::new(source);
            if cached {causes.direct_ids_at(0);}
            let context=Context {life_context:LifeContext::new(source,&content),nerve:nerve::NerveIndex::read(source,&content),promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates:source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect(),events:&events,recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&[],promoted:&[],causes,clears:crate::floors::clears(source,&content),ledgers:work::Ledgers::new(events.iter().enumerate().map(|(index,events)|work::Ledger::of(&content,PlayerId(index as u32),events)).collect()),outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            let line=|ids:Vec<EventId>,text:&str,time|Placed {line:BiographyLine {from:SimTime(time),to:SimTime(time),text:text.into(),mentions:Vec::new(),evidence:ids,tally:false,felt:None},turn:false,joinable:true};
            if let Some(id)=missing {return context.join_caused(vec![line(vec![EventId(0)],"First.",1440),line(vec![id],"Missing.",1441)]);}
            let story=StoryLine {player:PlayerId(0),pattern:1,from:SimTime(1442),to:SimTime(1444),told:Told::from("A story."),evidence:vec![EventId(2),EventId(4)],weight:800};
            context.join_caused(vec![line(vec![EventId(0)],"First.",1440),line(vec![EventId(1)],"Second.",1441),line(story.evidence,&story.told.text,story.to.0),line(vec![EventId(5)],"A consequence.",1445),line(vec![EventId(6)],"Another.",1446),line(vec![EventId(7)],"Last.",1447)])
        };
        for source in [&whole,&sealed,&shared,&retained,&shared_retained,&shifted,&duplicate] {
            let expected=join(source,false,None);let actual=join(source,true,None);
            assert_eq!(actual,expected);
            assert_eq!(actual.iter().map(|(line,_)|line.render(true)).collect::<Vec<_>>(),expected.iter().map(|(line,_)|line.render(true)).collect::<Vec<_>>());
        }
        assert_ne!(join(&retained,true,None),join(&sealed,true,None));
        assert_eq!(join(&sealed,true,None)[0].0.evidence,[EventId(0),EventId(1)]);
        assert_eq!(join(&sealed,true,None)[1].0.evidence,[EventId(2),EventId(4),EventId(5)]);
        let mut gap=whole.clone();gap.chronicle[2].id=EventId(10);gap.chronicle[3].id=EventId(2);gap.chronicle[4].id=EventId(2);gap.chronicle.truncate(5);gap.chronicle.seal(2,|_|false);gap.chronicle.seal(4,|event|event.id==EventId(2));
        for (source,id,message) in [(&sealed,EventId(99),"biography evidence is recorded"),(&gap,EventId(3),"biography evidence is held")] {
            for cached in [false,true] {
                let error=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||join(source,cached,Some(id)))).unwrap_err();
                assert_eq!(error.downcast_ref::<&str>().copied().or_else(||error.downcast_ref::<String>().map(String::as_str)),Some(message));
            }
        }
    }

    #[test]
    fn context_choices_and_feelings_match_with_sealed_evidence() {
        let (content,mut world)=fixture();
        let entry=content.nerve_entries.iter().find(|entry|!entry.held).unwrap();
        let cause=content.stress_causes.iter().find(|cause|cause.name=="dark").unwrap();
        let mut anchor=recorded(&content,0,5000,"near-death",&[0],10);
        anchor.reasons.push(Reason {reference:ReasonRef::Event(EventId(5)),weight:100});
        let mut broke=recorded(&content,1,5010,"broke",&[0],i32::from(entry.id.0));broke.second=Some(i32::from(cause.id.0));
        let wedding=recorded(&content,2,5100,"wedding",&[0,1],0);
        let breach=recorded(&content,3,5200,"fidelity-breached",&[0],0);
        let mut death=recorded(&content,4,5050,"death",&[2],0);death.reasons.push(Reason {reference:ReasonRef::Event(EventId(6)),weight:100});
        let harm=recorded(&content,5,4900,"misinformation-harm",&[0],0);
        let trap=recorded(&content,6,4800,"trap-sprung",&[2],0);
        world.chronicle=vec![anchor,broke,wedding,breach,death,harm,trap].into();world.time=SimTime(6000);
        world.players[2].life=Life::Dead {at:SimTime(5050),event:EventId(4)};
        let mut sealed=world.clone();sealed.chronicle.seal(1,|_|false);sealed.chronicle.seal(2,|_|false);sealed.chronicle.seal(5,|event|event.id==EventId(3));sealed.chronicle.seal(6,|_|false);sealed.chronicle.seal(7,|_|false);
        let mut kept_death=world.clone();kept_death.chronicle.seal(7,|event|event.id==EventId(4));
        assert!(sealed.chronicle.get(0).is_none()&&sealed.chronicle.get(4).is_none()&&sealed.chronicle.get(3).is_some());
        let mut histories=vec![Vec::new();world.players.len()];
        for event in &world.chronicle {for actor in named_once(event) {histories[actor.index()].push((event,1000));}}
        let recall=vec![BTreeSet::new();world.players.len()];
        let cognition=HashMap::new();
        let stories=vec![StoryLine {player:PlayerId(0),pattern:1,from:SimTime(5100),to:SimTime(5200),told:Told::from("marriage"),evidence:vec![EventId(2),EventId(3)],weight:1000},StoryLine {player:PlayerId(0),pattern:2,from:SimTime(5000),to:SimTime(5100),told:Told::from("other"),evidence:vec![EventId(2),EventId(0)],weight:1000}];
        let run=|source:&World| {
            let templates:HashMap<_,_>=source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
            let context=Context {life_context:LifeContext::new(source,&content),nerve:nerve::NerveIndex::read(source,&content),promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates,events:&histories,recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&stories,promoted:&[],causes:history::Causes::new(source),clears:crate::floors::clears(source,&content),ledgers:work::Ledgers::new(histories.iter().enumerate().map(|(index,events)|work::Ledger::of(&content,PlayerId(index as u32),events)).collect()),outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            assert_eq!(context.event(EventId(100)).as_deref(),None);
            assert!(context.is_wedding(EventId(2))&&context.is_vow_broken(EventId(3)));
            assert!(!context.is_wedding(EventId(3))&&!context.is_vow_broken(EventId(2)));
            assert!(context.died_in(PlayerId(2),&world.chronicle[0]));
            assert!(matches!(context.death_of(PlayerId(2),&world.chronicle[4]),Some(Killer::Trap)));
            let line=BiographyLine {from:SimTime(5000),to:SimTime(5000),text:"A close call.".into(),mentions:vec![Mentioned {range:2..7,entity:Entity::Location(LocationId(0))}],evidence:vec![EventId(0)],tally:false,felt:None};
            let felt=context.felt(PlayerId(0),line.clone(),&mut BTreeSet::new(),&mut BTreeSet::new());
            let candidate=|line,kind,theme|Candidate {line:Telling {line,kind,values:Vec::new(),repeat:String::new(),count:1},theme,score:1000,mandatory:false,role:Role::Event};
            let candidates=vec![candidate(line,"fixture",Theme::Survival),candidate(BiographyLine {from:SimTime(5100),to:SimTime(5100),text:"A marriage.".into(),mentions:vec![],evidence:vec![EventId(2),EventId(3)],tally:false,felt:None},RECOGNISED,Theme::Recognition)];
            let parts=candidates.iter().map(|candidate|context.entry(PlayerId(0),candidate,&Repeats(BTreeMap::new())).parts).collect::<Vec<_>>();
            let chosen=context.choose(PlayerId(0),candidates,&Repeats(BTreeMap::new()),&mut BTreeMap::new()).into_iter().map(|placed|placed.line).collect::<Vec<_>>();
            let candidates=context.candidates(PlayerId(0),&[(world.chronicle.get(0).unwrap(),1000)]);
            let recognised=candidates.iter().filter(|candidate|candidate.line.kind==RECOGNISED).map(|candidate|candidate.line.evidence.clone()).collect::<Vec<_>>();
            let harm=candidates.iter().find(|candidate|candidate.line.kind=="biography-near-death-misinformed").unwrap().line.evidence.clone();
            (felt,parts,chosen,recognised,harm)
        };
        let expected=run(&world);let actual=run(&sealed);
        assert_eq!(actual,expected);
        assert_eq!(run(&kept_death),expected);
        assert_eq!(actual.0.felt.map(Felt::event),Some(EventId(1)));
        assert!(actual.0.text.contains("nerve broke there"));
        assert_eq!(actual.0.evidence,vec![EventId(0),EventId(1)]);
        assert!(actual.2.iter().any(|line|line.evidence.contains(&EventId(2))));
        assert_eq!(actual.3,vec![vec![EventId(2),EventId(0)]]);
        assert_eq!(actual.4,vec![EventId(0),EventId(5)]);
    }

    #[test]
    fn an_address_and_a_household_are_told_only_where_nothing_else_of_the_life_is() {
        let (content,mut world)=fixture();
        let place=&content.dwellings[0].name;
        world.players[1].life=Life::Dead {at:SimTime(3000),event:EventId(2)};
        world.chronicle=vec![recorded(&content,0,100,"home-taken",&[1],0),recorded(&content,1,200,"household-formed",&[2,1],0),recorded(&content,2,3000,"death",&[1],0),
            recorded(&content,3,3000,"home-inherited",&[0,1],0),recorded(&content,4,4000,"evicted",&[2],0)].into();
        let lives=index(&world,&content);
        let told=|player:u32|lives.lines(PlayerId(player)).iter().map(|line|line.evidence[0]).collect::<Vec<_>>();
        // Someone who died is told that, and where they lived is bookkeeping beside it.
        assert_eq!(told(1),[EventId(2)]);
        // Whoever has nothing else is told the one thing that happened to them about their home: the heir what they were left, the one who moved in that they were put out.
        assert_eq!(told(0),[EventId(3)]);
        assert_eq!(told(2).len(),1,"{:?}",lives.lines(PlayerId(2)));
        assert!(lives.lines(PlayerId(2))[0].text.contains(place.as_str()));
        // Both sides of each are told to whoever they happened to, in different words, when the whole is asked for.
        let every=everything(&world,&content);
        let lines=|player:u32,event:u32|every.lines(PlayerId(player)).iter().find(|line|line.evidence[0]==EventId(event)).unwrap().text.clone();
        assert_ne!(lines(1,1),lines(2,1),"moving in and being joined are two things");
        assert_ne!(lines(1,3),lines(0,3),"leaving a home to someone and being left it are two things");
    }

    #[test]
    fn a_marriage_is_told_with_the_spouse_the_day_and_what_the_two_had_done_together() {
        let (content,mut world)=fixture();
        let mut id=0;
        let mut record=|world:&mut World,day:u32,kind:&str,actors:&[u32]|{world.chronicle.push(recorded(&content,id,day*1440,kind,actors,0));id+=1;EventId(id-1)};
        // Four couples: one with nothing recorded before the wedding, one with dates, one with hunts, one with both and heirs named, who are still together.
        let plain=record(&mut world,5,"wedding",&[0,1]);
        for day in 1..=2 {record(&mut world,day,"date-kept",&[2,3]);}
        let dated=record(&mut world,5,"wedding",&[2,3]);
        for day in 1..=3 {record(&mut world,day,"party-hunt",&[4,5,9]);}
        let hunted=record(&mut world,5,"wedding",&[4,5]);
        record(&mut world,1,"date-kept",&[6,7]);for day in 2..=3 {record(&mut world,day,"party-hunt",&[6,7]);}
        let both=record(&mut world,5,"wedding",&[6,7]);
        record(&mut world,8,"heir-named",&[6,7]);record(&mut world,9,"heir-named",&[7,6]);
        world.time=SimTime(30*1440);
        let lives=index(&world,&content);
        let wedding=|player:u32,event:EventId|lives.lines(PlayerId(player)).iter().find(|line|line.evidence.first()==Some(&event)).map(|line|line.text.clone()).unwrap_or_else(||panic!("player {player} is told event {event:?}"));
        let name=|player:u32|history::player_name(&world,&content,PlayerId(player)).to_owned();
        // Each is told the other by name, and the day.
        for (player,spouse,event) in [(0,1,plain),(1,0,plain),(2,3,dated),(4,5,hunted),(6,7,both),(7,6,both)] {
            let text=wedding(player,event);
            assert!(text.starts_with("Married ")&&text.contains(&name(spouse))&&text.contains("on day 5"),"{text}");
        }
        assert!(!wedding(0,plain).contains("after")&&!wedding(0,plain).contains("hunted"),"nothing recorded, nothing said: {}",wedding(0,plain));
        assert!(wedding(2,dated).contains("after two dates"),"{}",wedding(2,dated));
        assert!(wedding(4,hunted).contains("hunted side by side"),"{}",wedding(4,hunted));
        let text=wedding(6,both);
        assert!(text.contains("after a date and hunting side by side"),"{text}");
        // Each named the other heir, on the days it happened, and they were still married at the end.
        assert!(text.contains("Each named the other heir, on day 8 and on day 9")&&text.ends_with("They were still married at the end."),"{text}");
        // Four couples, four different sentences once their names and days are taken away.
        let skeletons:BTreeSet<String>=[(0,plain),(2,dated),(4,hunted),(6,both)].into_iter().map(|(player,event)|wedding(player,event).replace(&name(0),"").replace(&name(1),"")).map(|text|text.split_whitespace().filter(|word|!word.chars().any(|letter|letter.is_uppercase()||letter.is_ascii_digit())).collect::<Vec<_>>().join(" ")).collect();
        assert_eq!(skeletons.len(),4,"{skeletons:?}");
    }

    #[test]
    fn the_events_that_put_most_at_stake_are_told_and_the_rest_keep_their_evidence() {
        let (content,mut world)=fixture();
        let mut id=0;
        let mut record=|world:&mut World,day:u32,kind:&str,actors:&[u32]|{world.chronicle.push(recorded(&content,id,day*1440,kind,actors,0));id+=1;EventId(id-1)};
        let close=record(&mut world,1,"near-death",&[0]);
        let marriage=record(&mut world,2,"wedding",&[0,1]);
        let parted=record(&mut world,3,"separated",&[0,1]);
        let widowed=record(&mut world,4,"widowed",&[0,2]);
        let grief=record(&mut world,5,"grief",&[0,3]);
        let left=record(&mut world,6,"abandoned",&[0,4]);
        world.time=SimTime(30*1440);
        let lives=BiographyIndex::new(&world,&content,&vec![10;world.chronicle.len()]);
        let own=lives.lines(PlayerId(0));
        let told:Vec<EventId>=own.iter().flat_map(|line|line.evidence.iter().copied()).collect();
        for must in [close,marriage,parted,widowed,grief] {assert!(told.contains(&must),"{must:?} in {told:?}");}
        assert_eq!(own.len(),weigh::MAX_MANDATORY,"{own:?}");
        assert!(!told.contains(&left),"{told:?}");
        assert!(own.iter().all(|line|!line.text.contains(" times")),"{own:?}");
        let (content,mut world)=fixture();
        let mut id=0;
        let mut record=|world:&mut World,day:u32,kind:&str,actors:&[u32]|{world.chronicle.push(recorded(&content,id,day*1440,kind,actors,0));id+=1;EventId(id-1)};
        for (day,kind,actors) in [(1,"near-death",vec![0]),(2,"wedding",vec![0,1]),(5,"grief",vec![0,3]),(6,"abandoned",vec![0,4])] {record(&mut world,day,kind,&actors);}
        let broken:Vec<EventId>=(10..16).map(|day|record(&mut world,day,"commitment-broken",&[0,5])).collect();
        world.time=SimTime(30*1440);
        let lives=BiographyIndex::new(&world,&content,&vec![10;world.chronicle.len()]);
        let own=lives.lines(PlayerId(0));
        let closing=own.last().unwrap();
        assert_eq!(closing.text,"Broke their word, most often to ".to_owned()+&history::player_name(&world,&content,PlayerId(5))+".");
        assert!(broken.iter().all(|event|closing.evidence.contains(event)),"{:?}",closing.evidence);
        assert!(closing.text.contains(history::player_name(&world,&content,PlayerId(5))),"{}",closing.text);
        assert!(own.iter().all(|line|!line.text.contains("other turns as heavy")),"{own:?}");
    }

    /// A nerve that gave way beside a widowing gave way under the spouse's death, which is the death a friend's was.
    #[test]
    fn a_nerve_that_gave_way_beside_a_widowing_is_said_to_have_given_way_under_the_spouses_death() {
        let (content,mut world)=fixture();
        let entry=content.nerve_entries.iter().find(|entry|!entry.held).unwrap();
        let cause=content.stress_causes.iter().find(|cause|cause.name=="friend-died").unwrap();
        world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(0),second_spouse:PlayerId(1),began:SimTime(12*1440),ended:None});
        let mut broke=recorded(&content,2,18*1440+10,"broke",&[0],i32::from(entry.id.0));broke.second=Some(i32::from(cause.id.0));
        world.chronicle=vec![recorded(&content,0,12*1440,"wedding",&[0,1],0),recorded(&content,1,18*1440,"widowed",&[0,1],0),broke].into();world.time=SimTime(20*1440);
        let lives=BiographyIndex::new(&world,&content,&[1000,1000,1000]);
        let widowed=lives.lines(PlayerId(0)).iter().find(|line|line.evidence.first()==Some(&EventId(1))).expect("the widowing is told");
        assert!(widowed.text.contains("and they were widowed. Around then their nerve broke, under the death of their spouse;"),"{}",widowed.text);
        assert_eq!(widowed.felt.map(Felt::event),Some(EventId(2)));
    }

    /// The closing count names whom it was most to or from only where one person has more of it than anyone else.
    #[test]
    fn the_closing_count_names_the_one_it_was_most_to_only_where_there_is_one() {
        let (content,mut world)=fixture();
        let mut id=0;
        for (day,wronged) in [(1,1),(2,1),(3,2),(4,2),(5,3),(6,3)] {world.chronicle.push(recorded(&content,id,day*1440,"commitment-broken",&[0,wronged],0));id+=1;}
        for day in 7..13 {world.chronicle.push(recorded(&content,id,day*1440,"commitment-broken",&[4,5],0));id+=1;}
        world.time=SimTime(30*1440);
        let lives=BiographyIndex::new(&world,&content,&vec![10;world.chronicle.len()]);
        let split=lives.lines(PlayerId(0)).last().unwrap();
        assert!(split.text.starts_with("Broke their word")&&!split.text.contains("most often"),"{}",split.text);
        let one=lives.lines(PlayerId(4)).last().unwrap();
        assert!(one.text.contains("Broke their word to ")&&one.text.contains(history::player_name(&world,&content,PlayerId(5))),"{}",one.text);
    }

    /// A life tells what the death cites as its cause. A trap that went off earlier on the same outing, and hurt no one, sits behind
    /// the fight in the chain of events but is not what killed them.
    #[test]
    fn a_life_names_the_cause_the_death_cites_and_not_a_trap_earlier_in_the_chain() {
        let (content,mut world)=fixture();
        let monster=&content.monsters[0];
        let outside=content.monsters.len()+content.bosses.len();
        let trap=recorded(&content,0,100,"trap-sprung",&[0],0);
        let mut fought=recorded(&content,1,110,"fight-fought",&[0,1],0);fought.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:100});
        let mut killed=recorded(&content,2,120,"death",&[0],0);killed.reasons.push(Reason {reference:ReasonRef::Event(EventId(1)),weight:100});
        // The second person was sprung on by the trap itself, and the death cites it.
        let snare=recorded(&content,3,100,"trap-sprung",&[1],0);
        let mut trapped=recorded(&content,4,120,"death",&[1],i32::try_from(outside).unwrap());trapped.reasons.push(Reason {reference:ReasonRef::Event(EventId(3)),weight:100});
        world.players[0].life=Life::Dead {at:SimTime(120),event:EventId(2)};
        world.players[1].life=Life::Dead {at:SimTime(120),event:EventId(4)};
        world.chronicle=vec![trap,fought,killed,snare,trapped].into();
        let lives=index(&world,&content);
        let death=|player:u32|lives.lines(PlayerId(player)).iter().find(|line|line.evidence.iter().any(|id|matches!(id,EventId(2)|EventId(4)))).map(|line|line.text.clone()).expect("the death is told");
        let first=death(0);
        assert!(first.contains(&monster.name)&&!first.contains("trap"),"the life names what the death cites: {first}");
        assert_eq!(crate::why::death_cause(&world,&content,PlayerId(0)),Some(crate::why::DeathCause::Monster(monster.id)));
        let second=death(1);
        assert!(second.contains("trap nobody saw"),"a death that cites the trap is the trap's: {second}");
    }

    /// A life ends on its last turn. How they got by (where they talked, what they traded) is told only of a life with nothing else to tell,
    /// or where it marks the person; what could not be told one by one is told where it began, in a sentence of its own, and not as a closing tally.
    #[test]
    fn a_life_does_not_close_on_bookkeeping_and_a_count_of_what_befell_them_stands_among_the_rest() {
        let (content,mut world)=fixture();
        let mut id=0;
        let mut record=|world:&mut World,day:u32,kind:&str,actors:&[u32]|{world.chronicle.push(recorded(&content,id,day*1440,kind,actors,0));id+=1;EventId(id-1)};
        // Someone else talked more than anyone, and this person has a marriage and promises broken to them six times.
        for day in 1..=6 {record(&mut world,day,"conversation",&[9,20+day]);record(&mut world,day,"conversation",&[9,20+day]);}
        for day in 1..=2 {record(&mut world,day,"conversation",&[0,20+day]);}
        record(&mut world,8,"wedding",&[0,1]);
        let broken:Vec<EventId>=(10..16).map(|day|record(&mut world,day,"commitment-broken",&[5,0])).collect();
        record(&mut world,20,"wedding",&[0,2]);
        let last=record(&mut world,22,"near-death",&[0]);
        world.time=SimTime(30*1440);
        let lives=BiographyIndex::new(&world,&content,&vec![10;world.chronicle.len()]);
        let own=lives.lines(PlayerId(0));
        assert!(own.iter().all(|line|!line.evidence.is_empty()),"a life with its marriages to tell closes on no tally of where they talked: {own:?}");
        assert_eq!(own.last().unwrap().evidence.first(),Some(&last),"it ends on its last turn: {own:?}");
        let count=own.iter().find(|line|broken.iter().all(|event|line.evidence.contains(event))).expect("six words broken to them are a figure");
        assert!(count.text.starts_with("Were let down, most often by ")&&count.text.contains(&history::player_name(&world,&content,PlayerId(5))),"{}",count.text);
        // The same person with nothing else to tell is told how their days went.
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,1440,"conversation",&[0,1],0),recorded(&content,1,2*1440,"conversation",&[0,2],0)].into();world.time=SimTime(30*1440);
        let own=BiographyIndex::new(&world,&content,&[10,10]).lines(PlayerId(0)).to_vec();
        assert_eq!(own.len(),1,"{own:?}");assert!(own[0].evidence.is_empty());
    }

    /// Several mournings are one line that names the person the loss was heaviest for.
    #[test]
    fn mourning_three_people_names_the_closest_without_a_total() {
        let (content,mut world)=fixture();
        let edge=|to:u32,friend:bool,familiarity:i32|a2_sim::state::Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(to),familiarity:a2_base::Permille::new(familiarity),trust:a2_base::Signed::new(0),affinity:a2_base::Signed::new(0),respect:a2_base::Permille::ZERO,friend,last_contact:0,memories:vec![],seen:None,dead:true,occupation:None};
        world.players[0].relations=vec![edge(1,false,900),edge(2,true,300),edge(3,false,100)];
        for (day,dead) in [(1u32,1u32),(2,2),(3,3)] {
            world.chronicle.push(recorded(&content,day-1,day*1440,"grief",&[0,dead],0));
        }
        world.time=SimTime(30*1440);
        let lives=index(&world,&content);
        let own=lives.lines(PlayerId(0));
        assert_eq!(own.len(),1,"{own:?}");
        let name=|player:u32|history::player_name(&world,&content,PlayerId(player)).to_owned();
        assert_eq!(own[0].text,format!("Mourned {} most of all.",name(2)),"a friend outranks a better-known stranger");
        assert_eq!(own[0].evidence,vec![EventId(0),EventId(1),EventId(2)]);
        assert!(own[0].mentions.iter().any(|mention|mention.entity==Entity::Player(PlayerId(2))));
    }

    /// A boss is told as who went in: a company, or one person alone; and as a field boss when its fall was not a floor's.
    #[test]
    fn a_boss_brought_down_is_told_alone_or_with_a_company() {
        let (content,mut world)=fixture();
        let boss=content.bosses[0].id;
        world.chronicle=vec![recorded(&content,0,1440,"boss-cleared",&[0],i32::from(boss.0)),recorded(&content,1,2*1440,"boss-cleared",&[1,2],i32::from(boss.0))].into();
        world.time=SimTime(30*1440);
        let lives=everything(&world,&content);
        let text=|player:u32|lives.lines(PlayerId(player)).iter().find(|line|line.evidence.first().is_some_and(|id|id.0<2)).map(|line|line.text.clone()).expect("the clear is told");
        let (alone,company)=(text(0),text(2));
        assert!(alone.contains("alone")&&!alone.contains("company"),"{alone}");
        assert!(!company.contains("alone"),"{company}");
        assert!(alone.contains(&content.bosses[0].name)&&company.contains(&content.bosses[0].name));
    }

    /// An accusation of an affair and the death of the accused soon after are one thing in the accuser's life, when both are recorded.
    #[test]
    fn an_accusation_and_a_death_the_next_day_are_told_together_in_the_accusers_life() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,17*1440,"affair-accused",&[0,1,2],0),recorded(&content,1,18*1440,"death",&[1],0)].into();
        world.players[1].life=Life::Dead {at:SimTime(18*1440),event:EventId(1)};world.time=SimTime(30*1440);
        let lives=index(&world,&content);
        let name=|player:u32|history::player_name(&world,&content,PlayerId(player)).to_owned();
        let accuser=lives.lines(PlayerId(0)).iter().find(|line|line.evidence.contains(&EventId(0))).expect("the accuser is told it");
        assert_eq!(accuser.text,format!("Accused {} of an affair with {} on day 17; {} died the next day.",name(1),name(2),name(1)));
        assert_eq!(accuser.evidence,[EventId(0),EventId(1)]);
        // The accused is told their death in its own line, and not the accusation again.
        assert!(lives.lines(PlayerId(1)).iter().all(|line|!line.text.contains("ccused")));
        // An accusation answered by no death is no line of a life.
        world.players[1].life=Life::Alive;world.chronicle.truncate(1);
        assert!(index(&world,&content).lines(PlayerId(0)).iter().all(|line|!line.text.contains("Accused")));
    }

    #[test]
    fn a_top_three_percent_affair_is_told_to_each_person_involved() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,1440,"affair-discovered",&[0,1,2],0)].into();
        world.chronicle.extend((1..34).map(|id|recorded(&content,id,1440+id,"forage-found",&[1],0)));
        world.time=SimTime(30*1440);
        let scores=std::iter::once(100).chain(std::iter::repeat_n(0,33)).collect::<Vec<_>>();
        let lives=BiographyIndex::new(&world,&content,&scores);
        for person in [1,2] {
            let told=lives.lines(PlayerId(person)).iter().any(|line|line.evidence.contains(&EventId(0)));
            assert!(told,"affair-discovered was not told to actor {person}");
        }
    }

    /// The first person to find a small wonder is told it, whatever else their life holds; the next to find it is not.
    #[test]
    fn the_first_to_find_a_wonder_is_told_it_and_the_next_to_find_it_is_not() {
        let (content,mut world)=fixture();
        let mut first=recorded(&content,0,1440,"moment-found",&[0],0);first.second=Some(0);
        let mut again=recorded(&content,1,2*1440,"moment-found",&[1],0);again.second=Some(0);
        // Each also has a wedding, which a life tells before a find that scored nothing.
        world.chronicle=vec![first,again,recorded(&content,2,3*1440,"wedding",&[0,3],0),recorded(&content,3,3*1440,"wedding",&[1,4],0)].into();
        world.moments[0].first_finder=Some(PlayerId(0));world.moments[0].found=Some(SimTime(1440));
        world.time=SimTime(30*1440);
        // Scored as nothing in a world where it is common, which would leave it out of any life that has anything else.
        let lives=BiographyIndex::new(&world,&content,&[0,0,1000,1000]);
        let title=&content.moments[0].title;
        let told=|player:u32|lives.lines(PlayerId(player)).iter().any(|line|line.text.contains(title.as_str())&&line.mentions.iter().any(|mention|mention.entity==Entity::Moment(content.moments[0].id)));
        assert!(told(0),"the first finder is told it, and the wonder is a name a page can link");
        assert!(!told(1),"the second finder found what was found before");
    }

    /// A life leads with its marriage and what became of it, in the order it happened, with the days and the names; how
    /// they got by comes after, and no closing count is added where nothing is a figure.
    #[test]
    fn a_life_leads_with_its_marriages_and_widowhood_and_the_working_life_follows() {
        let (content,mut world)=fixture();
        let mut id=0;
        let mut record=|world:&mut World,day:u32,kind:&str,actors:&[u32],value:i32|{world.chronicle.push(recorded(&content,id,day*1440,kind,actors,value));id+=1;EventId(id-1)};
        for day in 1..=5 {record(&mut world,day,"conversation",&[0,20+day],0);}
        let first=record(&mut world,12,"wedding",&[0,1],0);
        let widowed=record(&mut world,18,"widowed",&[0,1],0);
        let second=record(&mut world,51,"wedding",&[0,2],1);
        world.time=SimTime(60*1440);
        let lives=index(&world,&content);
        let own=lives.lines(PlayerId(0));
        let name=|player:u32|history::player_name(&world,&content,PlayerId(player)).to_owned();
        let rest:Vec<&str>=own.iter().map(|line|line.text.as_str()).collect();
        assert_eq!(own[0].evidence.first(),Some(&first),"the first marriage leads: {rest:?}");
        assert!(own[0].text.starts_with(&format!("Married {} ",name(1)))&&own[0].text.contains("on day 12"),"{}",own[0].text);
        // The widowing says who died and when, and how long after the wedding.
        assert_eq!(own[1].evidence.first(),Some(&widowed));
        assert_eq!(own[1].text,format!("{} died on day 18, 6 days after the wedding, and they were widowed.",name(1)));
        // A second marriage is told as one, after the loss that came before it.
        assert_eq!(own[2].evidence.first(),Some(&second));
        assert!(own[2].text.starts_with(&format!("Married {} ",name(2)))&&own[2].text.contains(&format!("They had been widowed on day 18, when {} died.",name(1))),"{}",own[2].text);
        // How they got by is told after, and nothing is said of what was not a figure.
        let working=own.last().unwrap();
        assert!(working.evidence.is_empty()&&own.len()==4,"{rest:?}");
        assert!(rest.iter().all(|text|!text.contains("because of")),"{rest:?}");
    }

    /// A cause is named only between two lines that are one event each, in a sentence each, and the earlier is not a day's worth of telling.
    #[test]
    fn a_line_is_joined_to_its_cause_only_where_both_are_one_event_in_one_sentence() {
        let (content,mut world)=fixture();
        // A wedding with more than a sentence to it, and a vow broken that day because of it.
        let wedding=EventId(0);
        world.chronicle.push(recorded(&content,0,5*1440,"wedding",&[0,1],0));
        world.marriages.push(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:PlayerId(0),second_spouse:PlayerId(1),began:SimTime(5*1440),ended:None});
        let mut breach=recorded(&content,1,5*1440+10,"fidelity-breached",&[0,2],0);
        breach.reasons.push(Reason {reference:ReasonRef::Event(wedding),weight:100});
        world.chronicle.push(breach);
        // A close call, and a lost fight that followed from it.
        let close=EventId(2);
        world.chronicle.push(recorded(&content,2,20*1440,"near-death",&[3],0));
        let mut collapse=recorded(&content,3,20*1440+10,"fight-collapse",&[3],0);
        collapse.reasons.push(Reason {reference:ReasonRef::Event(close),weight:100});
        world.chronicle.push(collapse);
        world.time=SimTime(30*1440);
        let lives=index(&world,&content);
        let married=lives.lines(PlayerId(0));
        assert!(married.iter().all(|line|!line.text.contains("because of")),"{married:?}");
        // The vow broken is told in the wedding's own line, once, and is not a second line of its own.
        assert_eq!(married.len(),1,"{married:?}");
        assert!(married[0].text.contains("on day 5")&&married[0].text.contains("They broke the vow with")&&married[0].text.contains("that same day"),"{}",married[0].text);
        assert_eq!(married[0].evidence,[EventId(0),EventId(1)]);
        let fought=lives.lines(PlayerId(3));
        assert_eq!(fought.len(),1,"{fought:?}");
        assert!(fought[0].text.contains("and because of that, lost a fight"),"{}",fought[0].text);
    }

    #[test]
    fn a_long_figure_is_written_in_groups_of_three() {
        assert_eq!([grouped(4),grouped(999),grouped(1000),grouped(11163),grouped(1234567)],["4","999","1,000","11,163","1,234,567"].map(String::from));
    }

    /// The story program recognises a marriage in words of its own; the life tells the wedding, with what the two had done, and not a second line of the same one.
    #[test]
    fn a_marriage_the_story_program_recognised_is_told_once_as_the_wedding() {
        let (content,mut world)=fixture();
        for pair in 0..20u32 {world.chronicle.push(promised(&content,pair,pair+1,"wedding",&[pair,pair+20],pair));}
        world.time=SimTime(100);
        let lives=recognising(&world,&content);
        for spouse in 0..20u32 {
            let told:Vec<&BiographyLine>=lives.lines(PlayerId(spouse)).iter().filter(|line|line.evidence.contains(&EventId(spouse))).collect();
            assert_eq!(told.len(),1,"{:?}",told.iter().map(|line|&line.text).collect::<Vec<_>>());
            assert!(told[0].text.starts_with("Married "),"{}",told[0].text);
        }
    }

    #[test]
    fn a_vignette_is_told_in_full_to_whoever_came_on_it_first_and_less_to_each_after() {
        let (content,mut world)=fixture();
        // Four people find the same view on four days.
        // Each also had a close call, which is told whatever else there is.
        for (day,player) in [(3u32,2u32),(1,0),(4,3),(2,1)] {world.chronicle.push(recorded(&content,day,day*1440,"vista-found",&[player],0));world.chronicle.push(recorded(&content,day,day*1440+1,"near-death",&[player],0));}
        world.chronicle.sort_by_key(|event|event.time);
        for (at,event) in world.chronicle.iter_mut().enumerate() {event.id=EventId(u32::try_from(at).unwrap());}
        world.time=SimTime(30*1440);
        // The view scores 600 as unusual, less 150 for each earlier life that was told it; with the floor at 400 two are told it, the first two finders.
        let lives=BiographyIndex::at_floor(&world,&content,&vec![1200;world.chronicle.len()],400);
        let told=|player:u32|lives.lines(PlayerId(player)).iter().filter(|line|line.text.contains("view")).count();
        assert_eq!([told(0),told(1),told(2),told(3)],[1,1,0,0],"the first finder and the next are told it, and the third and fourth are not");
    }

    #[test]
    fn noisy_progression_is_no_turning_point_of_a_life_and_its_name_is_not_repeated() {
        let (mut content,mut world)=fixture();
        if !content.chronicle_kinds.iter().any(|kind|kind.name=="level-up") {
            let id=a2_base::ids::ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap());
            content.chronicle_kinds.push(a2_content::ChronicleKindDef {id,name:"level-up".into(),significance:300,magnitude_curve:None,schema:a2_content::ChronicleSchemaDef {roles:vec![a2_content::ChronicleRoleDef {name:"who".into(),value_type:a2_content::ChronicleValueType::Id(a2_content::ChronicleDomain::Person),optional:false}],fields:vec![a2_content::ChronicleFieldDef {name:"level".into(),value_type:a2_content::ChronicleValueType::Number,optional:false,slot:a2_content::ChronicleFieldSlot::Value}],caused:false,decided_by:None},consequences:Vec::new()});
        }
        world.players[0].name=a2_base::ids::NameId(0);content.names[0]="Shun Ito".into();
        let level_goal=content.goals.iter().find(|goal|goal.name=="level-up").unwrap().id;
        let discover_goal=content.goals.iter().find(|goal|goal.name=="discover").unwrap().id;
        let mut drift=recorded(&content,7,6*1440,"trait-drift",&[0],10);
        drift.second=Some(i32::from(content.traits[0].id.0));
        world.chronicle=vec![recorded(&content,0,0,"career-change",&[0],0),recorded(&content,1,1440,"conversation",&[0,1],0),
            recorded(&content,2,2*1440,"hunt",&[0],1),recorded(&content,3,3*1440,"buy",&[0],50),
            recorded(&content,4,6*1440,"level-up",&[0],10),recorded(&content,5,6*1440,"goal-achieved",&[0],i32::from(level_goal.0)),
            recorded(&content,6,0,"goal-achieved",&[0],i32::from(discover_goal.0)),drift,recorded(&content,8,7*1440,"retreated",&[0],0),
            recorded(&content,9,8*1440,"commitment-refused",&[0,1],0),recorded(&content,10,9*1440,"death",&[0],0)].into();
        world.players[0].life=Life::Dead {at:SimTime(9*1440),event:EventId(10)};world.time=SimTime(30*1440);
        let biography=index(&world,&content);
        // The one fight and the one conversation are what the days went on, told as one line resting on no event. Nothing else of the
        // routine is a line: the death is the only turning point.
        let (work,lines):(Vec<_>,Vec<_>)=biography.lines(PlayerId(0)).iter().partition(|line|line.evidence.is_empty());
        assert_eq!(work.len(),1,"{work:?}");
        assert_eq!(lines.len(),1);assert_eq!(lines[0].evidence,vec![EventId(10)]);
        assert_eq!((lines[0].from,lines[0].to),(SimTime(9*1440),SimTime(9*1440)));
        assert!(lines[0].render(false).starts_with("Day 9 · ")&&lines[0].text.contains(&content.monsters[0].name),"{}",lines[0].text);assert!(biography.lines(PlayerId(0)).iter().all(|line|!line.text.contains("Shun Ito")));
        assert_eq!(world.chronicle.len(),11);
    }
    #[test]
    fn only_recognized_sustained_arcs_use_date_ranges() {
        let (mut content,mut world)=fixture();world.players[0].name=a2_base::ids::NameId(0);content.names[0]="Shun Ito".into();
        world.players[1].name=a2_base::ids::NameId(1);world.players[2].name=a2_base::ids::NameId(2);
        for day in 1..9 {world.chronicle.push(recorded(&content,day-1,day*1440,"party-hunt",&[0,1,2],1));}
        world.chronicle.push(recorded(&content,8,10*1440,"near-death",&[0],10));world.time=SimTime(11*1440);
        let biography=recognising(&world,&content);let lines=biography.lines(PlayerId(0));
        let arc=lines.iter().find(|line|line.evidence.len()==8).unwrap();
        assert_eq!((arc.from.day(),arc.to.day()),(1,8));assert!(arc.render(false).starts_with("Days 1–8"));
        let close_call=lines.iter().find(|line|line.evidence.first()==Some(&EventId(8))).unwrap();
        assert_eq!(close_call.from,SimTime(10*1440));assert_eq!(close_call.from,close_call.to);
        assert!(close_call.render(false).starts_with("Day 10"));
        assert!(lines.iter().all(|line|!line.text.contains("Shun Ito")));
    }
    #[test]
    fn causal_betrayal_keeps_counterpart_identity_without_naming_the_protagonist() {
        let (mut content,mut world)=fixture();
        world.players[0].name=a2_base::ids::NameId(0);world.players[1].name=a2_base::ids::NameId(1);
        content.names[0]="Shun Ito".into();content.names[1]="Riku Sasaki".into();
        let asked=promised(&content,0,720,"commitment-proposed",&[1,0],0);
        let broken=promised(&content,1,1440,"commitment-broken",&[1,0],0);
        let mut refusal=promised(&content,2,2*1440,"commitment-refused",&[0,1],1);
        refusal.reasons.push(Reason {reference:ReasonRef::Event(EventId(1)),weight:-100});world.chronicle=vec![asked,broken,refusal].into();world.time=SimTime(3*1440);
        let biography=recognising(&world,&content);let lines=biography.lines(PlayerId(0));
        // The refusal over a broken promise is one line that rests on the break too, which put something at stake, so the break is neither told nor counted again.
        assert_eq!(lines.len(),1,"{lines:?}");assert_eq!(lines[0].evidence,[0,1,2].map(EventId));
        assert_eq!(lines[0].from,SimTime(2*1440));assert_eq!(lines[0].from,lines[0].to);
        assert!(lines[0].text.contains("Riku Sasaki"));assert!(!lines[0].text.contains("Shun Ito"));
    }

    #[test]
    fn a_life_opens_on_who_the_person_was_in_the_packs_words_and_outside_the_lines() {
        let (content,mut world)=fixture();
        let named=|name:&str|content.traits.iter().find(|def|def.name==name).unwrap();
        let background=content.backgrounds.iter().find(|def|def.name=="athlete").unwrap();
        let (bold,social,hardy,slow,insects,sword)=(named("boldness"),named("sociability"),named("hardy"),named("slow-learner"),named("afraid-of-insects"),named("aptitude-sword"));
        for value in world.players[0].traits.values_mut() {*value=a2_base::Permille::new(500);}
        world.players[0].traits.insert(bold.id,a2_base::Permille::new(880));world.players[0].traits.insert(social.id,a2_base::Permille::new(430));
        world.players[0].sheet.background=background.id;world.players[0].sheet.age=19;
        // An aptitude is not a mark of character however high it stands, and an equal level goes to the lower id.
        world.players[0].sheet.traits=vec![(hardy.id,2),(slow.id,2),(insects.id,1),(sword.id,5)];world.players[0].sheet.traits.sort();
        let lives=index(&world,&content);
        let who=background.first_line.replace("{age}","19");
        let opening=lives.opening(PlayerId(0));
        assert_eq!(opening.text,format!("{who}. They were {} and {}, {}",bold.levels[3].to_lowercase(),hardy.levels[0].to_lowercase(),insects.levels[0].to_lowercase()));
        assert_eq!(opening.mentions.iter().map(|mention|mention.entity).collect::<Vec<_>>(),[Entity::Trait(bold.id),Entity::Trait(hardy.id),Entity::Trait(insects.id)]);
        assert!(lives.lines(PlayerId(0)).is_empty(),"who someone was is not an event of their life");
        // With nothing marked and nothing feared it is the life outside alone.
        world.players[0].traits.insert(bold.id,a2_base::Permille::new(500));world.players[0].traits.insert(social.id,a2_base::Permille::new(500));world.players[0].sheet.traits=vec![(sword.id,5)];
        assert_eq!(index(&world,&content).opening(PlayerId(0)).text,who);
        world.players[0].sheet.traits=vec![(insects.id,1)];
        assert_eq!(index(&world,&content).opening(PlayerId(0)).text,format!("{who}. They were {}",insects.levels[0].to_lowercase()));
    }

    #[test]
    fn the_water_is_told_in_the_lives_of_those_it_happened_to() {
        let (content,mut world)=fixture();
        let pool=content.waters.iter().find(|water|water.hidden).expect("the floor has a hidden water");
        let angler=i32::from(content.careers.iter().find(|career|career.name=="angler").unwrap().id.0);
        let fish=content.items[0].name.clone();
        world.chronicle=vec![recorded(&content,0,1440,"career-change",&[0],angler),recorded(&content,1,2*1440,"hidden-water-found",&[0],i32::from(pool.id.0)),
            recorded(&content,2,3*1440,"rare-catch",&[0],0),recorded(&content,3,4*1440,"named-fish-lost",&[0],0),recorded(&content,4,5*1440,"named-fish-landed",&[0],0),
            recorded(&content,5,6*1440,"water-secret-sold",&[0,1],80),recorded(&content,6,6*1440,"trophy-catch",&[2],0)].into();
        world.players[0].larder.angling=a2_sim::life::Angling {hours:120,caught:40,traded:5,to_cooks:5,sold:30,earned:200,records:Vec::new()};
        world.players[2].larder.angling.caught=3;
        world.time=SimTime(8*1440);
        let lives=BiographyIndex::at_floor(&world,&content,&history::significance_scores(&world,&content),i32::MIN);
        let shape=|lives:&BiographyIndex,player:u32|lives.lines(PlayerId(player)).iter().map(|line|(line.from.day(),line.to.day(),line.evidence.iter().map(|event|event.0).collect::<Vec<_>>())).collect::<Vec<_>>();
        // A life by the line spans the days of the trade, and is told once with the best of what the water gave; the water gets one line of one life as a family of lines.
        let own=lives.lines(PlayerId(0));
        let trade=own.iter().find(|line|line.evidence.is_empty()).expect("the trade rests on no event");
        assert_eq!((trade.from.day(),trade.to.day()),(1,8));
        assert!(trade.text.contains("fish landed")&&!trade.text.contains("40"),"{}",trade.text);
        assert!(own.iter().any(|line|line.text.contains(&pool.name)||line.text.contains(&fish)));
        // The buyer's life has the sale from their side.
        assert!(shape(&lives,1).contains(&(6,6,vec![5])));
        assert!(lives.lines(PlayerId(1))[0].text.contains(history::player_name(&world,&content,PlayerId(0)))&&lives.lines(PlayerId(1))[0].text.contains("80"));
        // Someone who landed a few and never took up the trade has the catch, and the water as what they did when there was time.
        assert!(shape(&lives,2).contains(&(6,6,vec![6])));
        // An angler who died is told to their last day.
        world.players[0].life=Life::Dead {at:SimTime(5*1440+1),event:EventId(99)};
        let lives=BiographyIndex::at_floor(&world,&content,&history::significance_scores(&world,&content),i32::MIN);
        assert!(shape(&lives,0).contains(&(1,5,vec![])));
    }

    #[test]
    fn nerve_ways_of_life_and_company_are_turns_of_a_life_for_whoever_they_happened_to() {
        let (content,mut world)=fixture();
        let id=|table:&str,name:&str|->i32 {match table {
            "trait"=>i32::from(content.traits.iter().find(|def|def.name==name).unwrap().id.0),
            "pastime"=>i32::from(content.pastimes.iter().find(|def|def.name==name).unwrap().id.0),
            _=>unreachable!(),
        }};
        world.chronicle=vec![recorded(&content,0,1440,"nerve-broken",&[0],100),recorded(&content,1,2*1440,"grief",&[1,3],30),recorded(&content,2,3*1440,"lifestyle-earned",&[0],id("trait","bath-regular")),
            recorded(&content,3,4*1440,"outing-kept",&[0,1],id("pastime","bath")),recorded(&content,4,5*1440,"outing-broken",&[2,1],id("pastime","meal-out")),recorded(&content,5,6*1440,"nerve-mended",&[0],40),
            recorded(&content,6,7*1440,"spar",&[2,0],1),recorded(&content,7,8*1440,"vista-found",&[2],0)].into();
        world.time=SimTime(9*1440);
        let evidence=|lives:&BiographyIndex,player:u32|lives.lines(PlayerId(player)).iter().map(|line|line.evidence.clone()).collect::<Vec<_>>();
        let lives=everything(&world,&content);
        // A break, a way of life, and time with two people: what happened to each is told to each, one line of a kind.
        assert_eq!(evidence(&lives,0),[vec![EventId(0)],vec![EventId(2)],vec![EventId(3)]]);
        assert_eq!(evidence(&lives,1),[vec![EventId(1)],vec![EventId(3)]],"mourning, and an outing");
        assert_eq!(evidence(&lives,2),[vec![EventId(4)],vec![EventId(7)]]);
        assert!(evidence(&lives,3).is_empty(),"being mourned is no turn of the life that ended");
        let scores=vec![100;world.chronicle.len()];
        let told=|player:u32,event:u32|BiographyIndex::candidates_of(&world,&content,&scores,PlayerId(player)).into_iter().find(|line|line.evidence==[EventId(event)]).unwrap();
        assert!(told(0,2).mentions.iter().any(|mention|mention.entity==Entity::Trait(TraitId(u16::try_from(id("trait","bath-regular")).unwrap()))),"a way of life is named so a page can link it");
        assert_ne!(told(1,4).text,told(2,4).text,"whoever waited and whoever did not come are told differently");
        let meal=content.pastimes.iter().find(|def|def.name=="meal-out").unwrap().title.to_lowercase();
        assert!(told(1,4).text.ends_with(&format!("who never came: {meal}.")),"whoever waited is told what for: {}",told(1,4).text);
    }

    /// Someone turned back for, or pushed past, is the one with the stake: the life that is told it is theirs, and not the one who turned back.
    #[test]
    fn a_turning_back_is_told_of_the_person_who_could_not_go_on() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,1440,"turned-back",&[0,1],0)].into();
        world.time=SimTime(3*1440);
        let lives=everything(&world,&content);
        let names:Vec<String>=(0..3).map(|player|history::player_name(&world,&content,PlayerId(player)).to_owned()).collect();
        assert!(lives.lines(PlayerId(0)).is_empty(),"whoever turned back has nothing to tell of it");
        let own=lives.lines(PlayerId(1));
        assert_eq!(own.len(),1,"{own:?}");
        assert!(own[0].text.contains("Could not face going on")&&own[0].text.contains(&names[0]),"{}",own[0].text);
        // The nerve chapter tells it of the same person, and of no one else.
        assert_eq!(lives.nerve(PlayerId(1)).len(),1);assert!(lives.nerve(PlayerId(0)).is_empty());
        // Pushing on past someone is likewise theirs to tell who was pushed past.
        world.chronicle=vec![recorded(&content,0,1440,"pushed-on",&[2,1],0)].into();
        let lives=everything(&world,&content);
        assert!(lives.lines(PlayerId(2)).is_empty());
        assert!(lives.lines(PlayerId(1))[0].text.contains("Asked to turn back")&&lives.lines(PlayerId(1))[0].text.contains(&names[2]),"{}",lives.lines(PlayerId(1))[0].text);
    }

    #[test]
    fn a_refusal_over_a_broken_promise_is_told_once_of_the_one_who_refused() {
        let (mut content,mut world)=fixture();
        for (player,name) in ["Shun Ito","Riku Sasaki","Mio Abe"].into_iter().enumerate() {world.players[player].name=a2_base::ids::NameId(u16::try_from(player).unwrap());content.names[player]=name.into();}
        // Two people each broke a promise to the first, who then turned the second of them away twice and the other once.
        for other in 1..=2 {
            world.chronicle.push(promised(&content,(other-1)*2,other*1440,"commitment-proposed",&[other,0],other));
            world.chronicle.push(promised(&content,(other-1)*2+1,other*1440+60,"commitment-broken",&[other,0],other));
        }
        for (at,proposer) in [2,2,1].into_iter().enumerate() {
            let at=u32::try_from(at).unwrap();
            let mut refusal=promised(&content,4+at,(10+at)*1440,"commitment-refused",&[0,proposer],10+at);
            refusal.reasons.push(Reason {reference:ReasonRef::Event(EventId((proposer-1)*2+1)),weight:-100});world.chronicle.push(refusal);
        }
        world.time=SimTime(30*1440);
        let lives=recognising(&world,&content);
        let told=|player:u32|lives.lines(PlayerId(player)).iter().filter(|line|line.text.starts_with("Turned down")).map(|line|(line.text.clone(),line.evidence.clone())).collect::<Vec<_>>();
        // Two people each turned away with a break cited is one counted line of a life, naming both; the second refusal of the same person is not one more.
        assert_eq!(told(0),[("Turned down Riku Sasaki and Mio Abe after they had broken their word.".to_owned(),[0,1,2,3,4,6].map(EventId).to_vec())]);
        // Whoever was turned away has the broken promise itself, and no line for the refusal.
        assert!(told(2).is_empty()&&told(1).is_empty(),"the one turned away is not told the refusal");
        assert!(lives.lines(PlayerId(1)).iter().chain(lives.lines(PlayerId(2))).all(|line|line.text.contains("Broke their word")),"they have the broken promise itself");
        // The name in the counted line is still a name a page can link.
        let lines=lives.lines(PlayerId(0));let line=lines.iter().find(|line|line.text.starts_with("Turned down")).unwrap();
        assert_eq!(line.mentions.iter().map(|mention|(&line.text[mention.range.clone()],mention.entity)).collect::<Vec<_>>(),[("Riku Sasaki",Entity::Player(PlayerId(1))),("Mio Abe",Entity::Player(PlayerId(2)))]);
    }

    #[test]
    fn causal_kind_filter_matches_reader_biographies_and_preserves_fallback() {
        let (content,mut whole)=fixture();
        let mut events=vec![
            recorded(&content,0,100,"misinformation-harm",&[0],0),
            recorded(&content,1,200,"misinformation-harm",&[0],0),
            recorded(&content,2,300,"conversation",&[0,1],0),
            recorded(&content,3,400,"near-death",&[0],10),
            recorded(&content,4,500,"conversation",&[0,1],0),
            recorded(&content,5,600,"career-change",&[0],0),
            recorded(&content,6,700,"trait-drift",&[0],10),
            recorded(&content,7,800,"near-death",&[1],10),
            recorded(&content,8,900,"conversation",&[0,1],0),
            recorded(&content,9,1000,"career-change",&[0],0),
        ];
        events[6].second=Some(i32::from(content.traits[0].id.0));
        for (at,causes) in [(2,vec![1]),(3,vec![2,99]),(4,vec![3]),(5,vec![4]),(6,vec![4]),(7,vec![0]),(9,vec![8,99])] {
            events[at].reasons=causes.into_iter().map(|id|Reason {reference:ReasonRef::Event(EventId(id)),weight:100}).collect();
        }
        whole.chronicle=events.into();whole.time=SimTime(2000);
        let mut sealed=whole.clone();sealed.chronicle.seal(10,|_|false);
        let mut retained=whole.clone();retained.chronicle.seal(10,|event|event.id==EventId(3));
        retained.chronicle[3]=recorded(&content,3,400,"commitment-broken",&[1,0],42);
        let mut shared=retained.clone();shared.chronicle=shared.chronicle.copy();
        let mut shifted=whole.clone();shifted.chronicle[1].id=EventId(2);shifted.chronicle[2].id=EventId(1);
        let mut shifted_sealed=shifted.clone();shifted_sealed.chronicle.seal(10,|_|false);
        let mut shifted_kept=shifted.clone();shifted_kept.chronicle.seal(10,|event|event.id==EventId(1));
        for source in [&whole,&sealed,&retained,&shared,&shifted,&shifted_sealed,&shifted_kept] {
            let scores=vec![1000;source.chronicle.len()];
            let shape=history::Causes::new(source).shape();
            let build=||BiographyIndex::build_with_inputs(source,&content,&scores,&[],&[],i32::MIN,shape.clone(),BiographyInputs::read(source,&content));
            let actual=build();
            READER_CAUSES.with(|reader|reader.set(true));
            let expected=build();
            READER_CAUSES.with(|reader|reader.set(false));
            for player in (0..source.players.len()).map(|id|PlayerId(id as u32)) {
                assert_eq!(actual.lines(player),expected.lines(player));
                assert_eq!(actual.chapters(player),expected.chapters(player));
                assert_eq!(actual.opening(player),expected.opening(player));
                assert_eq!(actual.closing(player),expected.closing(player));
                assert_eq!(actual.nerve(player),expected.nerve(player));
                for (left,right) in actual.lines(player).iter().zip(expected.lines(player)) {assert_eq!(left.render(true),right.render(true));}
            }
        }
        let scores=vec![1000;whole.chronicle.len()];
        let lives=BiographyIndex::at_floor(&whole,&content,&scores,i32::MIN);
        let retained_lives=BiographyIndex::at_floor(&retained,&content,&scores,i32::MIN);
        let career=|lives:&BiographyIndex|lives.lines(PlayerId(0)).iter().find(|line|line.evidence.contains(&EventId(5))&&line.evidence.contains(&EventId(3))).unwrap().text.clone();
        assert_ne!(career(&lives),career(&retained_lives));
        assert_eq!(history::Causes::new(&shifted).position_of(EventId(2)),Some(1));
        assert!(LifeContext::new(&shifted,&content).anchors[1].kind.is_none());
        assert!(lives.lines(PlayerId(0)).iter().any(|line|line.evidence.contains(&EventId(3))&&line.evidence.contains(&EventId(1))));
        assert!(lives.lines(PlayerId(0)).iter().any(|line|line.evidence.contains(&EventId(5))&&line.evidence.contains(&EventId(3))));
        assert!(!lives.lines(PlayerId(1)).iter().any(|line|line.evidence.contains(&EventId(7))&&line.evidence.contains(&EventId(0))));

        let recall=vec![BTreeSet::new();sealed.players.len()];let cognition=HashMap::new();
        let mut context=Context {life_context:LifeContext::new(&sealed,&content),nerve:nerve::NerveIndex::read(&sealed,&content),promise_outcomes:fare::PromiseOutcomes::read(&sealed,&content),world:&sealed,reader:RefCell::new(sealed.chronicle.reader()),content:&content,templates:sealed.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect(),events:&[],recall:&recall,own:highlights::FeelingIndex::new(&content,sealed.players.len(),&sealed.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(&sealed),clears:crate::floors::clears(&sealed,&content),ledgers:work::Ledgers::read(&sealed,&content),outings:crate::outings::Outings::new(&sealed,&content),couples:couple::Couples::new(&sealed,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
        let event=&whole.chronicle[9];
        let kind=|name:&str|matches!(name,"death"|"near-death"|"commitment-broken");
        let accept=|cause:&ChronicleEvent|kind(&content.chronicle_kinds[cause.kind.index()].name);
        {let _borrow=context.reader.borrow_mut();assert!(context.last_cause(event,CauseTarget::TurningPoint).is_none());assert!(context.last_cause(event,CauseTarget::MisinformationHarm(PlayerId(0))).is_none());}
        for unknown in [None,Some(ChronicleKindId(u16::MAX))] {
            context.life_context.anchors[8].kind=unknown;
            let _borrow=context.reader.borrow_mut();
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||context.last_cause(event,CauseTarget::TurningPoint))).is_err());
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||context.last_cause(event,CauseTarget::MisinformationHarm(PlayerId(0))))).is_err());
        }
        let mut invalid=whole.clone();invalid.chronicle.seal(10,|event|event.id==EventId(8));
        invalid.chronicle[8].kind=ChronicleKindId(u16::MAX);
        let invalid_context=Context {world:&invalid,reader:RefCell::new(invalid.chronicle.reader()),causes:history::Causes::new(&invalid),..context};
        let message=|error:Box<dyn std::any::Any+Send>|error.downcast_ref::<String>().cloned().or_else(||error.downcast_ref::<&str>().map(|text|text.to_string())).unwrap();
        let actual=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||invalid_context.last_cause(event,CauseTarget::TurningPoint)));
        let expected=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||invalid_context.last_cause_reader(event,accept)));
        assert_eq!(message(actual.unwrap_err()),message(expected.unwrap_err()));
    }

    #[test]
    fn shared_life_and_promises_match_independent_biographies() {
        eprintln!("layout bytes: anchor={} prior_marriage={} recall_entry={} score={}",std::mem::size_of::<highlights::FeelingAnchor>(),std::mem::size_of::<PriorMarriage>(),std::mem::size_of::<(EventId,i64,bool)>(),std::mem::size_of::<i64>());
        let (content,mut whole)=fixture();
        whole.chronicle=vec![
            recorded(&content,0,500,"boss-attempt",&[0,1,0],2),
            recorded(&content,1,100,"boss-attempt",&[0,2,0],2),
            recorded(&content,2,200,"separated",&[0,1,0],0),
            recorded(&content,3,300,"widowed",&[0,2,0],0),
            promised(&content,4,400,"drunk-promise",&[0,1,0],7),
            promised(&content,5,900,"commitment-kept",&[0,1],7),
            promised(&content,6,800,"commitment-broken",&[0,1],7),
            promised(&content,7,700,"commitment-broken",&[0,1],7),
            promised(&content,8,1000,"commitment-broken",&[1,0],7),
            recorded(&content,9,1100,"grief",&[0,2,0],30),
        ].into();
        whole.time=SimTime(2000);
        for promises in [true,false] {
            let mut base=whole.clone();
            if !promises {base.chronicle[4]=recorded(&content,4,400,"wealth-loss",&[0,1,0],0);}
            for variant in 0..15 {
                let mut source=base.clone();
                if matches!(variant,2|3|10) {source.chronicle[4].id=EventId(40);}
                if matches!(variant,4|5|11) {source.chronicle[1].id=EventId(2);source.chronicle[2].id=EventId(1);}
                if variant==7 {source.chronicle[2].id=EventId(1);}
                if variant==8 {source.chronicle[2].id=EventId(u32::MAX);}
                if matches!(variant,1|3|5|6|7|8|9|10|11) {
                    source.chronicle.seal(3,|event|matches!(variant,1|3|5|9)&&event.id==EventId(1));
                    source.chronicle.seal(7,|event|variant==5&&event.id==EventId(3));source.chronicle.seal(9,|_|false);
                }
                if variant==9 {source.chronicle[1]=recorded(&content,1,1234,"widowed",&[0,2],0);}
                if variant==13 {source.chronicle.seal(10,|_|false);}
                if variant==14 {source.chronicle.seal(10,|event|event.id==EventId(1));}
                if variant>=12 {source.chronicle=source.chronicle.copy();}

                let reference=LifeContext::new(&source,&content);
                let mut life=LifeContextBuilder::new(&source);
                for (position,event) in source.chronicle.held(..).enumerate() {life.push(&content,position,&event);}
                assert_eq!(matches!(life.mode,AnchorMode::Dense),matches!(variant,6|13),"variant {variant}");
                if matches!(variant,6|13) {assert_eq!(life.anchors.len(),source.chronicle.len());}
                let shared=life.finish(&source,&content);
                assert_eq!(shared.attempts,reference.attempts);
                assert_eq!(shared.marriages,reference.marriages);
                assert_eq!(shared.widowed,reference.widowed);
                let anchors=|life:&LifeContext|life.anchors.iter().map(|anchor|(anchor.time,anchor.location,anchor.expedition,anchor.kind)).collect::<Vec<_>>();
                assert_eq!(anchors(&shared),anchors(&reference));
                if variant==7 {continue;}
                let scores:Vec<_>=(0..source.chronicle.len()).map(|position|1000+position as i64*19).collect();
                let shape=history::Causes::new(&source).shape();
                let actual=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape.clone(),BiographyInputs::read(&source,&content));
                let expected=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&source,&content));
                for player in (0..source.players.len()).map(|id|PlayerId(id as u32)) {
                    assert_eq!(actual.lines(player),expected.lines(player));
                    assert_eq!(actual.chapters(player),expected.chapters(player));
                    assert_eq!(actual.opening(player),expected.opening(player));
                    assert_eq!(actual.closing(player),expected.closing(player));
                    assert_eq!(actual.nerve(player),expected.nerve(player));
                }
            }
        }
    }

    #[test]
    fn life_context_matches_frozen_history() {
        let (content,mut world)=fixture();
        let events=(0..a2_sim::state::CHUNK_EVENTS).map(|id|recorded(&content,id as u32,id as u32,"boss-attempt",&[0,1],2)).collect();
        world.chronicle=a2_sim::state::ChronicleLog::frozen([events]);
        let reference=LifeContext::new(&world,&content);
        let mut builder=LifeContextBuilder::new(&world);
        for (position,event) in world.chronicle.held(..).enumerate() {builder.push(&content,position,&event);}
        let actual=builder.finish(&world,&content);
        assert_eq!(actual.attempts,reference.attempts);
        assert_eq!(actual.marriages,reference.marriages);
        assert_eq!(actual.widowed,reference.widowed);
        assert_eq!(actual.anchors.iter().map(|anchor|(anchor.time,anchor.location,anchor.expedition,anchor.kind)).collect::<Vec<_>>(),reference.anchors.iter().map(|anchor|(anchor.time,anchor.location,anchor.expedition,anchor.kind)).collect::<Vec<_>>());
    }

    #[test]
    fn held_candidates_and_biographies_match_the_whole_history_oracle() {
        let (content,mut whole)=fixture();
        let way=i32::from(content.traits.iter().find(|def|def.name=="bath-regular").unwrap().id.0);
        let entry=content.nerve_entries.iter().find(|entry|!entry.held).unwrap();
        let mut broke=recorded(&content,8,8000,"broke",&[0,1,0],i32::from(entry.id.0));broke.second=Some(0);
        whole.chronicle=vec![
            recorded(&content,0,1000,"lifestyle-earned",&[0,1,0],way),
            recorded(&content,1,2000,"lifestyle-earned",&[1,0,1],way),
            recorded(&content,2,3000,"lifestyle-earned",&[0],way),
            recorded(&content,3,4000,"lifestyle-lost",&[0,1,0],way),
            recorded(&content,4,5000,"lifestyle-lost",&[1,0],way),
            recorded(&content,5,6000,"grief",&[0,2,0],30),
            recorded(&content,6,7000,"widowed",&[0,2,0],0),
            recorded(&content,7,7500,"near-death",&[1,0,1],10),
            broke,
            recorded(&content,9,9000,"lifestyle-lost",&[0],way),
        ].into();
        whole.chronicle[1].second=Some(7);whole.chronicle[2].second=Some(7);
        whole.time=SimTime(10000);
        let scores:Vec<i64>=(0..whole.chronicle.len()).map(|index|1000+index as i64*17).collect();
        let stories=vec![StoryLine {player:PlayerId(0),pattern:1,from:SimTime(1000),to:SimTime(4000),told:Told::from("A habit passed."),evidence:vec![EventId(0),EventId(3)],weight:800},StoryLine {player:PlayerId(3),pattern:2,from:SimTime(1000),to:SimTime(2000),told:Told::from("No recorded life."),evidence:vec![EventId(0)],weight:800}];
        let promoted=vec![crate::fights::Promoted {player:PlayerId(1),fight:a2_base::ids::FightId(0),time:SimTime(7500),text:"Survived a fight.".into(),mentions:Vec::new(),weight:900,evidence:vec![EventId(7)]}];
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|event|event.id==EventId(1));sealed.chronicle.seal(7,|_|false);sealed.chronicle.seal(9,|_|false);
        assert!(sealed.chronicle.get(0).is_none()&&sealed.chronicle.get(1).is_some()&&sealed.chronicle.get(8).is_none());
        let candidates=|source:&World,reference:&World,base:bool| {
            let mut histories=vec![Vec::new();reference.players.len()];
            for (position,event) in reference.chronicle.iter().enumerate() {for player in named_once(event) {histories[player.index()].push((event,scores[position]));}}
            let evaluate=|inputs:BiographyInputs| {
                let templates=source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect();
                let recall=notability::top_stakes_events_by_person(source,&content,&scores);
                let causes=history::Causes::new(source);
                let cognition=cognitive_choices(source,&content,&causes);
                let BiographyInputs {facts,ledgers,nerve,own,..}=inputs;
                let context=Context {life_context:LifeContext::new(source,&content),nerve,promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates,events:&histories,recall:&recall,own,stories:&stories,promoted:&promoted,causes,clears:crate::floors::clears(source,&content),ledgers,outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
                let actual=context.candidate_lives(&scores,&facts);
                let expected:Vec<_>=histories.iter().enumerate().map(|(index,events)|context.candidates(PlayerId(index as u32),events)).collect();
                assert_eq!(actual,expected);
                actual
            };
            let shared_inputs=BiographyInputs::read(source,&content);
            let separate_inputs=BiographyInputs::separate(source,&content);
            for (position,event) in source.chronicle.held(..).enumerate() {
                let anchor=highlights::FeelingAnchor::at(position,Some(&event));
                for person in (0..source.players.len()).map(|id|PlayerId(id as u32)) {
                    assert_eq!(shared_inputs.own.felt_of(&content,person,&event),separate_inputs.own.felt_of(&content,person,&event));
                    assert_eq!(shared_inputs.own.lead_felt(person,event.id),separate_inputs.own.lead_felt(person,event.id));
                    assert_eq!(shared_inputs.own.felt_near(person,event.id,&anchor,|_|true),separate_inputs.own.felt_near(person,event.id,&anchor,|_|true));
                }
            }
            let actual=evaluate(shared_inputs);
            let separate=evaluate(separate_inputs);
            assert_eq!(actual,separate);
            assert_eq!(Repeats::of(&actual).0,Repeats::of(&separate).0);
            let shape=history::Causes::new(source).shape();
            let shared=BiographyIndex::build_with_inputs(source,&content,&scores,&stories,&promoted,i32::MIN,shape.clone(),BiographyInputs::read(source,&content));
            let separate=BiographyIndex::build_with_inputs(source,&content,&scores,&stories,&promoted,i32::MIN,shape,BiographyInputs::separate(source,&content));
            for player in (0..source.players.len()).map(|id|PlayerId(id as u32)) {
                assert_eq!(shared.lines(player),separate.lines(player));
                assert_eq!(shared.chapters(player),separate.chapters(player));
                assert_eq!(shared.opening(player),separate.opening(player));
                assert_eq!(shared.closing(player),separate.closing(player));
                assert_eq!(shared.nerve(player),separate.nerve(player));
                for (left,right) in shared.lines(player).iter().zip(separate.lines(player)) {
                    assert_eq!(left.render(true),right.render(true));
                }
            }
            let repeats=Repeats::of(&actual).0;
            if base {
                assert!(actual[0].iter().any(|candidate|candidate.line.evidence==[EventId(2),EventId(3)]&&candidate.score==scores[3]));
                assert!(actual[1].iter().any(|candidate|candidate.line.evidence==[EventId(1),EventId(4)]&&candidate.score==scores[4]));
                assert!(!actual[0].iter().any(|candidate|candidate.line.evidence==[EventId(5)]));
                assert!(actual[0].iter().any(|candidate|candidate.line.kind==RECOGNISED));
                assert!(actual[1].iter().any(|candidate|candidate.line.kind==KEPT_FIGHT));
                assert!(actual[3].is_empty());
                let first=actual[0].iter().find(|candidate|candidate.line.kind=="biography-lifestyle-passed").unwrap();
                let second=actual[1].iter().find(|candidate|candidate.line.kind=="biography-lifestyle-passed").unwrap();
                assert_eq!(first.line.repeat,format!("biography-lifestyle-passed|{}|{}|7",whole.chronicle[2].kind.0,way));
                assert_eq!(first.line.repeat,second.line.repeat);
                assert_eq!(repeats[&first.line.repeat].len(),2);
            }
            (actual,repeats)
        };
        assert_eq!(candidates(&sealed,&whole,true),candidates(&whole,&whole,true));
        for sparse in [false,true] {
            let mut altered=whole.clone();
            if sparse {altered.chronicle[2].id=EventId(20);} else {altered.chronicle[2].id=EventId(5);altered.chronicle[5].id=EventId(2);}
            let mut sealed=altered.clone();sealed.chronicle.seal(3,|event|event.id==EventId(1));sealed.chronicle.seal(7,|_|false);sealed.chronicle.seal(9,|_|false);
            let expected=candidates(&altered,&altered,false);
            let actual=candidates(&sealed,&altered,false);
            assert_eq!(actual,expected);
            let passed=actual.0[0].iter().find(|candidate|candidate.line.kind=="biography-lifestyle-passed").unwrap();
            assert_eq!(passed.line.evidence[0],if sparse {EventId(20)} else {EventId(5)});
            assert!(passed.line.repeat.is_empty());
            assert!(actual.0[1].iter().any(|candidate|candidate.line.kind=="biography-lifestyle-passed"&&!candidate.line.repeat.is_empty()));
        }
        let mut shifted=whole.clone();shifted.chronicle[2].id=EventId(5);shifted.chronicle[5].id=EventId(2);
        let mut kept=shifted.clone();kept.chronicle.seal(3,|event|event.id==EventId(5));kept.chronicle.seal(7,|_|false);kept.chronicle.seal(9,|_|false);
        let whole_candidates=candidates(&shifted,&shifted,false);
        let kept_candidates=candidates(&kept,&shifted,false);
        let passed=|candidates:&(Vec<Vec<Candidate>>,BTreeMap<String,Vec<(SimTime,EventId)>>)|candidates.0[0].iter().find(|candidate|candidate.line.kind=="biography-lifestyle-passed").unwrap().line.repeat.clone();
        assert!(passed(&whole_candidates).is_empty());
        assert!(passed(&kept_candidates).ends_with("|7"));
        let mut different_second=whole.clone();different_second.chronicle[1].second=Some(8);
        let mut sealed_second=different_second.clone();sealed_second.chronicle.seal(9,|_|false);
        let actual=candidates(&sealed_second,&different_second,false);
        assert_eq!(actual,candidates(&different_second,&different_second,false));
        let passed=|player:usize|actual.0[player].iter().find(|candidate|candidate.line.kind=="biography-lifestyle-passed").unwrap().line.repeat.as_str();
        assert_ne!(passed(0),passed(1));
        assert!(passed(1).ends_with("|8"));
        let build=|world:&World|BiographyIndex::build(world,&content,&scores,&stories,&promoted,i32::MIN,history::Causes::new(world).shape());
        let expected=build(&whole);let actual=build(&sealed);
        for index in 0..whole.players.len() {
            let player=PlayerId(index as u32);
            assert_eq!(actual.lines(player),expected.lines(player));
            assert_eq!(actual.chapters(player),expected.chapters(player));
            assert_eq!(actual.nerve(player),expected.nerve(player));
            assert_eq!(actual.opening(player),expected.opening(player));
            assert_eq!(actual.closing(player),expected.closing(player));
        }
        assert!(actual.lines(PlayerId(0)).iter().any(|line|line.evidence.contains(&EventId(3))));
        assert!(!actual.nerve(PlayerId(0)).is_empty());
    }

    #[test]
    fn rest_without_person_wording_keeps_evidence_without_reading_events() {
        let (content,mut world)=fixture();
        world.chronicle=(0..5).map(|id|recorded(&content,id,(id+1)*100,"saved",&[0,1],0)).collect();
        world.chronicle.seal(5,|_|false);
        let recall=vec![BTreeSet::new();world.players.len()];let cognition=HashMap::new();
        let context=Context {life_context:LifeContext::new(&world,&content),nerve:nerve::NerveIndex::read(&world,&content),promise_outcomes:fare::PromiseOutcomes::read(&world,&content),world:&world,reader:RefCell::new(world.chronicle.reader()),content:&content,templates:world.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect(),events:&[],recall:&recall,own:highlights::FeelingIndex::new(&content,world.players.len(),&world.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(&world),clears:crate::floors::clears(&world,&content),ledgers:work::Ledgers::read(&world,&content),outings:crate::outings::Outings::new(&world,&content),couples:couple::Couples::new(&world,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
        let candidates=(0..5).map(|id|Candidate {line:Telling {line:BiographyLine {from:SimTime((id+1)*100),to:SimTime((id+1)*100),text:String::new(),mentions:Vec::new(),evidence:vec![EventId(id)],tally:false,felt:None},kind:"biography-rescue",values:Vec::new(),repeat:String::new(),count:1},theme:Theme::Survival,score:1000,mandatory:false,role:Role::Event}).collect::<Vec<_>>();
        let _borrow=context.reader.borrow_mut();
        let line=context.rest(PlayerId(0),&candidates,0).unwrap();
        assert_eq!(line.text,"Saved someone in a fight.");
        assert_eq!(line.evidence,(0..5).map(EventId).collect::<Vec<_>>());
    }

    #[test]
    fn final_leads_and_own_feelings_match_event_oracle_without_irrelevant_reads() {
        let (content,mut whole)=fixture();
        whole.chronicle=vec![recorded(&content,0,100,"near-death",&[0],10),recorded(&content,1,200,"wedding",&[0,1],0),
            recorded(&content,2,300,"widowed",&[0,1],0),recorded(&content,3,400,"separated",&[0,1],0),
            recorded(&content,4,500,"fidelity-breached",&[0],0),recorded(&content,5,600,"boss-cleared",&[0],0),
            recorded(&content,6,700,"grief",&[0,1],0),recorded(&content,12,800,"near-death",&[0],10)].into();
        whole.time=SimTime(900);
        let mut sealed=whole.clone();sealed.chronicle.seal(8,|_|false);
        let mut shifted=whole.clone();shifted.chronicle[1].id=EventId(2);shifted.chronicle[2].id=EventId(1);
        let mut shifted_sealed=shifted.clone();shifted_sealed.chronicle.seal(8,|_|false);
        for source in [&whole,&sealed,&shifted,&shifted_sealed] {
            let recall=vec![BTreeSet::new();source.players.len()];let cognition=HashMap::new();
            let context=Context {life_context:LifeContext::new(source,&content),nerve:nerve::NerveIndex::read(source,&content),promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates:source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect(),events:&[],recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(source),clears:crate::floors::clears(source,&content),ledgers:work::Ledgers::read(source,&content),outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            let line=|evidence:Vec<EventId>,time:u32|BiographyLine {from:SimTime(time),to:SimTime(time),text:format!("line {time}"),mentions:Vec::new(),evidence,tally:false,felt:None};
            let make_lines=||vec![line(vec![EventId(0),EventId(5)],100),line(vec![EventId(1),EventId(6)],200),line(vec![EventId(2),EventId(3)],300),line(vec![EventId(4)],400),line(vec![EventId(12)],500)].into_iter().map(|line|Placed {line,turn:false,joinable:false}).collect::<Vec<_>>();
            let leads=|placed:&Placed|placed.line.evidence.iter().filter_map(|id|context.event(*id)).filter_map(|event|context.leading(PlayerId(0),&event)).collect::<Vec<_>>();
            let mut expected=make_lines();
            if let Some((best,_))=expected.iter().enumerate().filter_map(|(at,placed)|leads(placed).into_iter().map(|(_,stakes)|stakes).max().map(|stakes|(at,(stakes,placed.line.from)))).max_by_key(|(_,rank)|*rank) {
                let marriage=leads(&expected[best]).iter().any(|(marriage,_)|*marriage);
                let (front,back):(Vec<_>,Vec<_>)=expected.into_iter().enumerate().partition(|(at,placed)|*at==best||marriage&&leads(placed).iter().any(|(marriage,_)|*marriage));
                expected=front.into_iter().chain(back).map(|(_,placed)|placed).collect();
            }
            let mut actual=make_lines();context.lead_first(PlayerId(0),&mut actual);
            assert_eq!(actual.iter().map(|placed|&placed.line).collect::<Vec<_>>(),expected.iter().map(|placed|&placed.line).collect::<Vec<_>>());
            for id in [0,1,2,3,4,5,6,7,12,u32::MAX] {
                let line=line(vec![EventId(id)],id);
                let expected=context.lead(&line).filter(|event|context.is_reaction(event)).and_then(|event|context.own.felt_of(&content,PlayerId(0),&event)).filter(|felt|felt.cause().is_none_or(|cause|context.has(&format!("felt-cause-{}",content.stress_causes[cause.index()].name))));
                assert_eq!(context.own_felt(PlayerId(0),&line),expected,"{id}");
                if id==6 {assert!(matches!(expected,Some(Felt::Mourned {of:PlayerId(1),event:EventId(6),..})));}
            }
            if source.chronicle.is_sealed() {
                let _borrow=context.reader.borrow();
                let mut irrelevant=vec![Placed {line:line(vec![EventId(0),EventId(7),EventId(12)],0),turn:false,joinable:false}];
                context.lead_first(PlayerId(0),&mut irrelevant);
                assert_eq!(context.own_felt(PlayerId(0),&irrelevant[0].line),None);
                assert!(!context.is_wedding(EventId(0))&&!context.is_vow_broken(EventId(0)));
                let mut boss=vec![Placed {line:line(vec![EventId(5)],0),turn:false,joinable:false}];
                context.lead_first(PlayerId(0),&mut boss);
            }
        }
    }

    #[test]
    fn scoring_kind_index_matches_event_lookup_and_avoids_sealed_reads() {
        let (content,mut whole)=fixture();
        whole.chronicle=vec![recorded(&content,0,100,"grief",&[0,1],30),recorded(&content,2,200,"near-death",&[0],10),
            recorded(&content,1,300,"wedding",&[0,1],0),recorded(&content,9,400,"near-death",&[0],10)].into();
        whole.chronicle[2].reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:100});
        whole.time=SimTime(500);
        let mut sealed=whole.clone();sealed.chronicle.seal(4,|event|event.id==EventId(1));
        let mut sealed_without_kept=whole.clone();sealed_without_kept.chronicle.seal(4,|_|false);
        let mut shifted=whole.clone();
        for (event,id) in shifted.chronicle.iter_mut().zip([2,1,0,9]) {event.id=EventId(id);}
        shifted.chronicle.seal(4,|event|event.id==EventId(0));
        let mut duplicate=whole.clone();
        duplicate.chronicle[1].id=EventId(1);duplicate.chronicle[1].reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:100});duplicate.chronicle[3].id=EventId(1);
        let scores=vec![1000;4];
        eprintln!("kind index bytes per position: {}",std::mem::size_of::<Option<ChronicleKindId>>());
        for source in [&whole,&sealed,&sealed_without_kept,&shifted,&duplicate] {
            let recall=notability::top_stakes_events_by_person(source,&content,&scores);
            let cognition=HashMap::new();
            let context=Context {life_context:LifeContext::new(source,&content),nerve:nerve::NerveIndex::read(source,&content),promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates:source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect(),events:&[],recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(source),clears:crate::floors::clears(source,&content),ledgers:work::Ledgers::read(source,&content),outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            for id in [0,1,2,3,4,9,u32::MAX].map(EventId) {
                assert_eq!(context.event_kind(id),context.event(id).map(|event|event.kind),"{id:?}");
                let expected=context.event(id).map(|event|context.causes.direct(&event)).unwrap_or_default();
                let _reader=context.reader.borrow_mut();
                assert_eq!(context.direct_causes(id),expected,"{id:?}");
            }
            let candidates:Vec<Candidate>=[vec![EventId(0)],vec![EventId(1)],vec![EventId(2)],vec![EventId(9)],vec![EventId(0),EventId(1),EventId(9)],vec![],vec![EventId(0),EventId(1)]].into_iter().enumerate().map(|(at,evidence)|Candidate {
                line:Telling {line:BiographyLine {from:SimTime(at as u32),to:SimTime(at as u32),text:format!("line {at}"),mentions:vec![],evidence,tally:false,felt:None},kind:if at==4 {RECOGNISED} else if at==6 {KEPT_FIGHT} else {"test"},values:vec![],repeat:String::new(),count:1},
                theme:Theme::Survival,score:1000,mandatory:false,role:Role::Event,
            }).collect();
            assert_eq!(context.kind_stakes(ChronicleKindId(u16::MAX)),0);
            let repeats=Repeats::of(&[]);
            let mut actual=Vec::new();let mut expected=Vec::new();
            for candidate in &candidates {
                let line=&candidate.line.line;let lead=context.lead(line);
                let reaction=lead.as_ref().is_some_and(|event|context.is_reaction(event))||context.felt_near(PlayerId(0),line).is_some();
                let stakes=if matches!(candidate.line.kind,RECOGNISED|KEPT_FIGHT) {line.evidence.iter().filter_map(|id|context.event(*id)).map(|event|i32::from(context.stakes(&event))).max().unwrap_or(0)} else {lead.as_ref().map_or(0,|event|i32::from(context.stakes(event)))};
                let entry=context.entry(PlayerId(0),candidate,&repeats);
                assert_eq!(entry.parts.stakes,stakes);
                assert_eq!(entry.parts.emotion,if reaction {weigh::EMOTION} else {0});
                assert_eq!(context.owed(candidate),lead.as_ref().is_some_and(|event|context.stakes(event)>=weigh::MANDATORY_STAKES));
                let mut reference=entry;reference.parts.stakes=stakes;reference.parts.emotion=if reaction {weigh::EMOTION} else {0};
                actual.push(entry);expected.push(reference);
            }
            assert_eq!(highlights::select(&actual,2,3,i32::MIN),highlights::select(&expected,2,3,i32::MIN));
            if source.chronicle.is_sealed()&&context.event_kind(EventId(0))==Some(content.chronicle_kinds.iter().find(|kind|kind.name=="grief").unwrap().id) {
                assert!(source.chronicle.get(0).is_none());
                let _borrow=context.reader.borrow();
                assert!(context.entry(PlayerId(0),&candidates[0],&repeats).parts.emotion>0);
                let _=context.owed(&candidates[0]);
                let _=context.entry(PlayerId(0),&candidates[4],&repeats);
                let _=context.entry(PlayerId(0),&candidates[5],&repeats);
                let _=context.entry(PlayerId(0),&candidates[6],&repeats);
            }
        }
        let expected=BiographyIndex::at_floor(&whole,&content,&scores,i32::MIN);
        let actual=BiographyIndex::at_floor(&sealed_without_kept,&content,&scores,i32::MIN);
        for player in (0..whole.players.len()).map(|id|PlayerId(id as u32)) {
            assert_eq!(actual.lines(player),expected.lines(player));
            assert_eq!(actual.chapters(player),expected.chapters(player));
            assert_eq!(actual.opening(player),expected.opening(player));
            assert_eq!(actual.closing(player),expected.closing(player));
            assert_eq!(actual.nerve(player),expected.nerve(player));
        }
    }

    #[test]
    fn held_candidate_facts_allow_unique_non_positional_ids() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,5,1,"lifestyle-earned",&[0,1],0),recorded(&content,2,2,"lifestyle-lost",&[0,1],0)].into();
        let facts=CandidateFacts::read(&world,&content);
        assert_eq!(facts.people[0].passed.get(&EventId(2)),Some(&LifestyleEarned {id:EventId(5),time:SimTime(1),lead:(world.chronicle[0].kind,0,world.chronicle[0].second)}));
        assert!(facts.people[0].ended.contains(&EventId(5))&&facts.people[1].passed.is_empty());
    }

    #[test]
    #[should_panic(expected="chronicle event IDs are unique")]
    fn held_candidate_facts_reject_duplicate_event_ids() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,1,"lifestyle-earned",&[0],0),recorded(&content,0,2,"lifestyle-lost",&[0],0)].into();
        let _=CandidateFacts::read(&world,&content);
    }

    #[test]
    #[should_panic(expected="chronicle event IDs are unique")]
    fn biography_rejects_duplicate_sealed_event_ids() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,1,"wealth-loss",&[0],10),recorded(&content,0,2,"wealth-loss",&[0],20)].into();
        world.chronicle.seal(2,|_|false);
        let _=BiographyIndex::new(&world,&content,&[1000,1000]);
    }

    #[test]
    #[should_panic(expected="chronicle event IDs are unique")]
    fn held_candidate_facts_validate_ids_before_reading_invalid_kinds() {
        let (content,mut world)=fixture();
        let mut invalid=recorded(&content,0,1,"lifestyle-earned",&[0],0);
        invalid.kind=a2_base::ids::ChronicleKindId(u16::MAX);
        world.chronicle=vec![invalid,recorded(&content,0,2,"lifestyle-lost",&[0],0)].into();
        let _=BiographyIndex::new(&world,&content,&[0,0]);
    }

    #[test]
    fn shared_biography_indices_report_the_same_invalid_kind_as_separate_readers() {
        let (content,mut world)=fixture();
        let mut actorless=recorded(&content,0,1,"wealth-loss",&[],0);
        let mut named=recorded(&content,1,2,"wealth-loss",&[0],0);
        actorless.kind=ChronicleKindId(u16::MAX);named.kind=ChronicleKindId(u16::MAX-1);
        world.chronicle=vec![actorless,named].into();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned()));
        let separate=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyInputs::separate(&world,&content)));
        let shared=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyInputs::read(&world,&content)));
        assert_eq!(message(separate.err().unwrap()),message(shared.err().unwrap()));
    }

    #[test]
    fn shared_recall_and_full_biographies_match_independent_whole_sealed_and_shifted() {
        let (content,mut whole)=fixture();
        let mut events:Vec<_>=(0..34).map(|id|recorded(&content,id,id+1,"wealth-loss",&[0,0,1],10)).collect();
        events.push(recorded(&content,34,35,"affair-discovered",&[0,1,2,0],0));
        events.push(recorded(&content,35,36,"near-death",&[0,1,2,0],0));
        events.push(recorded(&content,36,37,"death",&[2],0));
        whole.chronicle=events.into();whole.time=SimTime(50);
        whole.players[2].life=Life::Dead {at:SimTime(34),event:EventId(36)};
        for name in ["affair-discovered","near-death","death"] {
            let kind=content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
            std::sync::Arc::make_mut(&mut whole.telling).words.stakes[kind.index()]=1000;
        }
        let mut scores=vec![0;whole.chronicle.len()];scores[34]=1000;scores[35]=900;scores[36]=800;
        for shifted in [false,true] {
            let mut source=whole.clone();
            if shifted {source.chronicle[34].id=EventId(35);source.chronicle[35].id=EventId(34);}
            for storage in 0..4 {
                let mut source=source.clone();
                if storage>0 {source.chronicle.seal(20,|event|storage>=2&&event.id==EventId(1));source.chronicle.seal(34,|_|false);}
                if storage==3 {source.chronicle=source.chronicle.copy();}
                let reference=notability::previous_top_stakes_events_by_person(&source,&content,&scores);
                assert_eq!(notability::top_stakes_events_by_person(&source,&content,&scores),reference);
                let inputs=BiographyInputs::read(&source,&content);
                let BiographyRecall::Shared(recall)=inputs.recall else {unreachable!()};
                assert_eq!(recall.finish(&scores),reference,"shifted={shifted} storage={storage}");
                assert!(reference[0].is_empty());
                assert_eq!(reference[1],BTreeSet::from([if shifted {EventId(35)} else {EventId(34)}]));
                assert!(reference[2].is_empty());
                let mut tied=scores.clone();tied[35]=tied[34];
                let BiographyRecall::Shared(tied_recall)=BiographyInputs::read(&source,&content).recall else {unreachable!()};
                let tied_reference=notability::previous_top_stakes_events_by_person(&source,&content,&tied);
                assert_eq!(notability::top_stakes_events_by_person(&source,&content,&tied),tied_reference);
                assert_eq!(tied_recall.finish(&tied),tied_reference);
                assert_eq!(tied_reference[0],if shifted {BTreeSet::from([EventId(34)])} else {BTreeSet::new()});
                let shape=history::Causes::new(&source).shape();
                let actual=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape.clone(),BiographyInputs::read(&source,&content));
                let expected=BiographyIndex::build_with_inputs(&source,&content,&scores,&[],&[],i32::MIN,shape,BiographyInputs::separate(&source,&content));
                for player in (0..source.players.len()).map(|id|PlayerId(id as u32)) {
                    assert_eq!(actual.lines(player),expected.lines(player));
                    assert_eq!(actual.chapters(player),expected.chapters(player));
                    assert_eq!(actual.opening(player),expected.opening(player));
                    assert_eq!(actual.closing(player),expected.closing(player));
                    assert_eq!(actual.nerve(player),expected.nerve(player));
                }
            }
        }
    }

    #[test]
    fn public_recall_matches_previous_reader_on_malformed_inputs() {
        let (content,mut world)=fixture();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned())).unwrap();
        for case in 0..6 {
            let mut first=recorded(&content,0,1,"wealth-loss",&[0],0);
            let mut second=recorded(&content,1,2,"wealth-loss",&[0],0);
            if case==0 {first.actors=vec![PlayerId(u32::MAX),PlayerId(999)];}
            if case==1 {first.kind=ChronicleKindId(u16::MAX);second.actors=vec![PlayerId(999)];}
            if case==2 {first.actors=vec![PlayerId(999)];second.kind=ChronicleKindId(u16::MAX);}
            if case==3 {first.kind=ChronicleKindId(u16::MAX);first.actors.clear();}
            if case==4 {first.id=EventId(1);second.id=EventId(1);}
            if case==5 {first.actors=vec![PlayerId(u32::MAX),PlayerId(999)];second.kind=ChronicleKindId(u16::MAX);}
            world.chronicle=vec![first,second].into();
            for storage in 0..3 {
                let mut source=world.clone();
                if storage>0 {source.chronicle.seal(1,|_|storage==2);}
                for scores in [&[][..],&[5][..],&[5,6][..],&[5,6,7][..]] {
                    let old=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||notability::previous_top_stakes_events_by_person(&source,&content,scores)));
                    let new=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||notability::top_stakes_events_by_person(&source,&content,scores)));
                    match (old,new) {
                        (Ok(old),Ok(new))=>assert_eq!(old,new,"case {case} storage {storage}"),
                        (Err(old),Err(new))=>assert_eq!(message(old),message(new),"case {case} storage {storage}"),
                        _=>panic!("different outcome for case {case} storage {storage}"),
                    }
                }
            }
        }
    }

    #[test]
    fn recall_collection_preserves_first_seen_actor_failure_order() {
        let (content,world)=fixture();
        let event=recorded(&content,0,1,"wealth-loss",&[u32::MAX,999,0,u32::MAX],0);
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned())).unwrap();
        let old=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for actor in named_once(&event) {
                let died_before=matches!(world.players[actor.index()].life,Life::Dead {at,..} if at<event.time);
                let heard_of_others=content.runtime.chronicle_name(event.kind)==Some(ChronicleName::AffairDiscovered)&&event.actors.first()==Some(&actor);
                let _eligible=world.telling.stakes(event.kind)>=notability::RECALL_STAKES&&!died_before&&!heard_of_others;
            }
        }));
        let new=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||notability::RecallEvents::new(world.players.len(),1).push(&world,&content,0,&event,notability::RecallActorOrder::FirstSeen)));
        assert_eq!(message(old.err().unwrap()),message(new.err().unwrap()));
    }

    #[test]
    fn shared_recall_preserves_score_actor_and_kind_failure_order() {
        let (content,mut world)=fixture();
        let message=|panic:Box<dyn std::any::Any+Send>|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|s|(*s).to_owned())).unwrap();
        for case in 0..3 {
            let mut first=recorded(&content,0,1,"wealth-loss",&[0],0);
            let mut second=recorded(&content,1,2,"wealth-loss",&[0],0);
            if case==0 {first.kind=ChronicleKindId(u16::MAX);second.actors=vec![PlayerId(u32::MAX)];}
            if case==1 {first.actors=vec![PlayerId(u32::MAX)];second.kind=ChronicleKindId(u16::MAX);}
            if case==2 {first.kind=ChronicleKindId(u16::MAX);second.id=EventId(0);}
            world.chronicle=vec![first,second].into();
            let separate=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyInputs::separate(&world,&content)));
            let shared=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyInputs::read(&world,&content)));
            assert_eq!(message(shared.err().unwrap()),message(separate.err().unwrap()),"case {case}");
            let shape=history::Causes::new(&world).shape();
            let error=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||BiographyIndex::build(&world,&content,&[0],&[],&[],i32::MIN,shape)));
            assert!(message(error.err().unwrap()).contains("one significance score per chronicle event"));
        }
    }

    #[test]
    fn point_repeat_matches_lookup_and_needs_no_sealed_reader() {
        let (content,mut whole)=fixture();
        whole.chronicle=(0..6).map(|id| {
            let mut event=recorded(&content,id,1000+id*100,"wealth-loss",&[0,1],if id<3 {42} else {id as i32});
            if id==1 {event.second=Some(7);}
            event
        }).collect::<Vec<_>>().into();
        whole.time=SimTime(2000);
        let mut sparse=whole.clone();sparse.chronicle[5].id=EventId(12);
        let mut shifted=sparse.clone();shifted.chronicle[1].id=EventId(2);shifted.chronicle[2].id=EventId(1);
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|_|false);sealed.chronicle.seal(6,|_|false);
        let mut sparse_sealed=sparse.clone();sparse_sealed.chronicle.seal(3,|_|false);sparse_sealed.chronicle.seal(6,|_|false);
        let mut shifted_sealed=shifted.clone();shifted_sealed.chronicle.seal(3,|_|false);shifted_sealed.chronicle.seal(6,|_|false);
        let mut shifted_kept=shifted.clone();shifted_kept.chronicle.seal(3,|event|event.id==EventId(1));shifted_kept.chronicle.seal(6,|_|false);
        for source in [&whole,&sealed,&sparse,&sparse_sealed,&shifted,&shifted_sealed,&shifted_kept] {
            let facts=CandidateFacts::read(source,&content);
            let recall=vec![BTreeSet::new();source.players.len()];let cognition=HashMap::new();
            let context=Context {life_context:LifeContext::new(source,&content),nerve:nerve::NerveIndex::read(source,&content),promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates:source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect(),events:&[],recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(source),clears:crate::floors::clears(source,&content),ledgers:work::Ledgers::read(source,&content),outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            let events:Vec<_>=source.chronicle.held(..).map(|event|event.into_owned()).collect();
            let point=|event:&ChronicleEvent|context.point(event,"biography-wealth-loss",&[]);
            let oracle=|event:&ChronicleEvent| {
                let mut values=vec![("{location}",context.place(event.location)),("{value}",event.value.to_string().into())];
                if let Some(floor)=crate::floors::of_location(&content,event.location) {values.push(("{floor}",floor.number.to_string().into()));}
                context.told(event.time,event.time,"biography-wealth-loss",values,vec![event.id])
            };
            let actual:Vec<_>=events.iter().map(point).collect();
            let expected:Vec<_>=events.iter().map(oracle).collect();
            assert_eq!(actual,expected);
            for (event,telling) in events.iter().zip(&actual) {
                let lead=context.event(event.id);
                assert_eq!(telling.repeat,lead.map_or_else(String::new,|lead|format!("biography-wealth-loss|{}|{}|{}",lead.kind.0,lead.value,lead.second.unwrap_or(-1))));
            }
            if std::ptr::eq(source,&shifted_kept) {assert!(!actual[2].repeat.is_empty());}
            if std::ptr::eq(source,&shifted)||std::ptr::eq(source,&shifted_sealed) {assert!(actual[1].repeat.is_empty()&&actual[2].repeat.is_empty());}
            if std::ptr::eq(source,&sparse)||std::ptr::eq(source,&sparse_sealed) {assert!(actual[5].repeat.is_empty());}
            let values=vec![("{value}","0".into()),("{location}",context.place(LocationId(0)))];
            assert!(context.told(SimTime(0),SimTime(0),"biography-wealth-loss",values,vec![EventId(u32::MAX),EventId(0)]).repeat.is_empty());
            let candidates=|lines:Vec<Telling>|lines.into_iter().map(|line|Candidate {line,theme:Theme::Survival,score:1000,mandatory:false,role:Role::Event}).collect::<Vec<_>>();
            let actual=candidates(actual);let expected=candidates(expected);
            assert_eq!(Repeats::of(&[actual]).0,Repeats::of(&[expected]).0);
            let actual=context.merged(candidates(events.iter().map(point).collect()));
            let expected=context.merged(candidates(events.iter().map(oracle).collect()));
            assert_eq!(actual,expected);
            assert!(actual.iter().any(|candidate|candidate.line.count>1));
            assert_eq!(context.candidate_lives(&[1000;6],&facts).len(),source.players.len());
            if source.chronicle.is_sealed() {
                assert!(source.chronicle.get(0).is_none());
                let _borrow=context.reader.borrow();
                assert!(!point(&events[0]).repeat.is_empty());
                if events.last().unwrap().id.index()>=source.chronicle.len() {assert!(point(events.last().unwrap()).repeat.is_empty());}
            }
        }
        for (whole,sealed) in [(&whole,&sealed),(&sparse,&sparse_sealed),(&shifted,&shifted_sealed)] {
            let expected=BiographyIndex::at_floor(whole,&content,&[1000;6],i32::MIN);
            let actual=BiographyIndex::at_floor(sealed,&content,&[1000;6],i32::MIN);
            for id in 0..whole.players.len() {
                let player=PlayerId(id as u32);
                assert_eq!(actual.lines(player),expected.lines(player));
                assert_eq!(actual.chapters(player),expected.chapters(player));
                assert_eq!(actual.opening(player),expected.opening(player));
                assert_eq!(actual.closing(player),expected.closing(player));
                assert_eq!(actual.nerve(player),expected.nerve(player));
            }
        }
    }

    #[test]
    fn a_way_of_life_come_by_and_lost_is_one_turn_and_one_kept_is_another() {
        let (content,mut world)=fixture();
        let way=|name:&str|i32::from(content.traits.iter().find(|def|def.name==name).unwrap().id.0);
        world.chronicle=vec![recorded(&content,0,1440,"lifestyle-earned",&[0],way("bath-regular")),recorded(&content,1,2*1440,"lifestyle-earned",&[0],way("angler")),
            recorded(&content,2,5*1440,"lifestyle-lost",&[0],way("bath-regular")),recorded(&content,3,6*1440,"lifestyle-earned",&[0],way("bath-regular"))].into();
        world.time=SimTime(9*1440);
        let lives=everything(&world,&content);
        // The bath was a habit from the first day to the fifth, which is one turn told from the one day to the other and not two; a life
        // tells one way of life, and the habit it had longest is the one.
        assert_eq!(lives.lines(PlayerId(0)).iter().map(|line|(line.from.day(),line.to.day(),line.evidence.clone())).collect::<Vec<_>>(),
            [(1,5,vec![EventId(0),EventId(2)])]);
    }

    #[test]
    fn rescue_receipts_cast_the_saved_member_before_the_rescuer() {
        let (mut content,mut world)=fixture();
        world.players[0].name=a2_base::ids::NameId(0);world.players[1].name=a2_base::ids::NameId(1);
        content.names[0]="Shun Ito".into();content.names[1]="Riku Sasaki".into();
        world.chronicle=vec![recorded(&content,0,3*1440,"saved",&[0,1],0)].into();world.time=SimTime(4*1440);
        let biography=index(&world,&content);
        let saved=biography.lines(PlayerId(0));let rescuer=biography.lines(PlayerId(1));
        assert_eq!(saved.len(),1);assert_eq!(rescuer.len(),1);
        assert!(saved[0].text.contains("Was saved by Riku Sasaki"));assert!(!saved[0].text.contains("Shun Ito"));
        assert!(rescuer[0].text.contains("Saved Shun Ito"));assert!(!rescuer[0].text.contains("Riku Sasaki"));
        for line in [&saved[0],&rescuer[0]] {
            assert_eq!(line.evidence,vec![EventId(0)]);
            assert_eq!((line.from,line.to),(SimTime(3*1440),SimTime(3*1440)));
        }
        assert_eq!(world.chronicle[0].actors,vec![PlayerId(0),PlayerId(1)]);
    }

    #[test]
    fn routine_activity_is_one_line_of_a_working_life_and_remains_queryable() {
        let (content,mut world)=fixture();
        for id in 0..80 {world.chronicle.push(recorded(&content,id,id,"conversation",&[0,1],0));}
        world.time=SimTime(81);let biography=index(&world,&content);
        // Eighty conversations are one line, from the first of them to the last, that cites none of them and counts none in a word.
        let lines=biography.lines(PlayerId(0));
        assert_eq!(lines.len(),1,"{lines:?}");
        assert!(lines[0].evidence.is_empty()&&lines[0].text.contains(history::player_name(&world,&content,PlayerId(1))),"{}",lines[0].text);
        for fog in ["several","many","dozens","hundreds","thousands"] {assert!(!lines[0].text.contains(fog),"{}",lines[0].text);}
        assert_eq!((lines[0].from,lines[0].to),(SimTime(0),SimTime(79)));
        assert_eq!(world.chronicle.len(),80);
        assert_eq!(history::query(&world,&content,&history::ChronicleFilter {actor:Some(PlayerId(0)),..Default::default()}).len(),80);
    }
    #[test]
    fn routine_hunts_are_counted_once_and_equipment_receipts_stay_out_of_life_stories() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,60,"hunt",&[0,1],2),recorded(&content,1,60,"party-hunt",&[0,1],1),recorded(&content,2,60,"hunt",&[0,1],1),
            recorded(&content,3,70,"upgrade",&[0],2),recorded(&content,4,80,"npc-upgrade",&[0],-3)].into();
        world.time=SimTime(90);let biography=index(&world,&content);
        // Two fights won are one line of a working life naming who they were won beside. A party's outing is the same fights again, and a receipt is nothing.
        let lines=biography.lines(PlayerId(0));
        assert_eq!(lines.len(),1,"{lines:?}");
        assert!(lines[0].evidence.is_empty()&&lines[0].text.contains(history::player_name(&world,&content,PlayerId(1))),"{}",lines[0].text);
        assert_eq!(world.chronicle.len(),5);
    }
    #[test]
    fn only_durable_explicit_causes_can_explain_a_career_change() {
        let (content,mut world)=fixture();
        let death=recorded(&content,0,10,"death",&[1],0);
        let mut career=recorded(&content,1,10,"career-change",&[0],0);
        career.reasons.push(Reason {reference:ReasonRef::Event(EventId(0)),weight:100});
        world.chronicle=vec![death,career].into();world.time=SimTime(20);
        let biography=index(&world,&content);let linked=biography.lines(PlayerId(0)).iter().find(|line|line.text.contains("profession")).unwrap();
        assert!(linked.text.contains("death"));assert_eq!(linked.evidence,vec![EventId(1),EventId(0)]);
        world.chronicle[1].reasons=vec![Reason {reference:ReasonRef::Memory {about:PlayerId(1),slot:0},weight:-100}];
        let biography=index(&world,&content);assert!(biography.lines(PlayerId(0)).is_empty());
        world.chronicle[1].reasons=vec![Reason {reference:ReasonRef::Event(EventId(0)),weight:100}];world.chronicle[0].time=SimTime(11);
        let biography=index(&world,&content);assert!(biography.lines(PlayerId(0)).is_empty());
    }
    #[test]
    fn crowded_lives_tell_what_repeats_once_and_do_not_repeat_death() {
        let (content,mut world)=fixture();
        for id in 0..25 {world.chronicle.push(recorded(&content,id,id,"near-death",&[0],i32::try_from(id+1).unwrap()));}
        world.chronicle.push(recorded(&content,25,30,"near-death",&[0],50));
        let mut discovery=recorded(&content,26,30,"discovery",&[0],0);discovery.location=content.locations.iter().find(|location|location.hidden).unwrap().id;world.chronicle.push(discovery);
        world.chronicle.push(recorded(&content,27,30,"death",&[0],0));
        world.players[0].life=Life::Dead {at:SimTime(30),event:EventId(27)};world.time=SimTime(30);
        let biography=everything(&world,&content);let lines=biography.lines(PlayerId(0));
        assert_eq!(lines.len(),3);assert_eq!(lines.iter().filter(|line|line.evidence.contains(&EventId(27))).count(),1,"{:?}",lines.iter().map(|line|&line.text).collect::<Vec<_>>());
        // Twenty-six close calls are one line, from the first of them to the last and resting on them all, said with their number.
        let near_death=lines.iter().position(|line|line.evidence==(0..26).map(EventId).collect::<Vec<_>>()).unwrap();
        assert_eq!((lines[near_death].from,lines[near_death].to),(SimTime(0),SimTime(30)));assert!(lines[near_death].text.contains("26 close calls"),"{}",lines[near_death].text);
        assert!(lines.iter().enumerate().all(|(at,line)|at==near_death||line.from==line.to));
        let discovery=lines.iter().position(|line|line.evidence==vec![EventId(26)]).unwrap();
        let death=lines.iter().position(|line|line.evidence==vec![EventId(27)]).unwrap();assert!(near_death<discovery&&discovery<death);
    }
    #[test]
    fn a_loss_of_col_keeps_its_figure_when_notable_for_its_life() {
        let (content,mut world)=fixture();
        world.chronicle.push(recorded(&content,0,10,"wealth-loss",&[0],157));world.chronicle.push(recorded(&content,1,20,"wealth-loss",&[1],40));world.time=SimTime(30);
        let biography=BiographyIndex::new(&world,&content,&[9999,5]);
        let told=biography.lines(PlayerId(0));
        assert_eq!(told.len(),1);assert!(told[0].text.starts_with("Lost 157 col")&&told[0].evidence==[EventId(0)],"{}",told[0].text);
        let common=biography.lines(PlayerId(1));
        assert_eq!(common.len(),1,"a sole consequential event ranks as notable in that life");
        assert!(common[0].text.starts_with("Lost 40 col")&&common[0].evidence==[EventId(1)],"{}",common[0].text);
    }
    #[test]
    fn repeated_wealth_losses_are_told_as_a_pattern() {
        let (content,mut world)=fixture();
        world.chronicle=vec![recorded(&content,0,10,"wealth-loss",&[0],157),recorded(&content,1,20,"wealth-loss",&[0],40)].into();world.time=SimTime(30);
        let biography=BiographyIndex::new(&world,&content,&[9999,9000]);
        let told=biography.lines(PlayerId(0));
        assert_eq!(told.len(),1);
        assert_eq!(told[0].text,"Kept losing money.");
        assert_eq!(told[0].evidence,[EventId(0),EventId(1)]);
    }
    #[test]
    fn broken_obligation_noise_cannot_crowd_out_supported_story_arcs() {
        let (content,_)=fixture();
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();
        world.chronicle.push(recorded(&content,0,0,"career-change",&[0],0));
        let mut all_broken=Vec::new();
        for other in 1..8 {
            for repetition in 0..4 {
                let id=u32::try_from(world.chronicle.len()).unwrap();
                let actors=if repetition%2==0{vec![0,other]}else{vec![other,0]};
                world.chronicle.push(promised(&content,id,id,"commitment-broken",&actors,id));all_broken.push(EventId(id));
            }
        }
        let career=u32::try_from(world.chronicle.len()).unwrap();
        let mut changed=recorded(&content,career,40,"career-change",&[0],i32::from(content.careers.iter().find(|career|career.name=="smith").unwrap().id.0));
        changed.reasons.push(Reason {reference:ReasonRef::Event(*all_broken.last().unwrap()),weight:100});world.chronicle.push(changed);
        for time in 41..50 {
            let id=u32::try_from(world.chronicle.len()).unwrap();world.chronicle.push(recorded(&content,id,time,"party-hunt",&[0,1,2],1));
        }
        let death=u32::try_from(world.chronicle.len()).unwrap();world.chronicle.push(recorded(&content,death,60,"death",&[0],0));
        world.players[0].life=Life::Dead {at:SimTime(60),event:EventId(death)};world.time=SimTime(70);
        let biography=recognising(&world,&content);let lines=biography.lines(PlayerId(0));
        assert!(lines.len()<=weigh::MAX_LIFE_HIGHLIGHTS+2,"{lines:?}");
        assert!(lines.iter().any(|line|line.text.contains("profession")));
        assert!(lines.iter().any(|line|line.text.contains("Kept returning to the hunt")));
        assert!(lines.iter().any(|line|line.evidence==vec![EventId(death)]));
        // No one of fourteen promises broken to them or by them is a line of its own: they are counted in one.
        assert!(!lines.iter().any(|line|line.evidence.len()==1&&all_broken.contains(&line.evidence[0])));
        let change=lines.iter().find(|line|line.evidence.contains(&EventId(career))).unwrap();
        assert!(change.evidence.contains(all_broken.last().unwrap()));
    }

    #[test]
    fn retreat_claims_require_the_named_actor_to_be_alive_at_that_event() {
        let (content,mut world)=fixture();
        let boss=content.locations.iter().find(|location|location.kind==LocationKind::Boss).unwrap().id;
        let mut before=recorded(&content,0,10,"retreated",&[1,0],0);before.location=boss;
        let death=recorded(&content,1,10,"death",&[1],0);
        let mut after=recorded(&content,2,10,"retreated",&[1,0],0);after.location=boss;
        let earlier=recorded(&content,3,20,"boss-retreat",&[2,0],0);
        let later_death=recorded(&content,4,30,"death",&[2],0);
        world.chronicle=vec![before,death,after,earlier,later_death].into();
        world.players[1].life=Life::Dead {at:SimTime(10),event:EventId(1)};
        world.players[2].life=Life::Dead {at:SimTime(30),event:EventId(4)};world.time=SimTime(40);
        let biography=everything(&world,&content);
        // Whoever withdrew twice is told of both at once, so a withdrawal is looked for among what a line rests on.
        for player in [PlayerId(0),PlayerId(1)] {
            let lines=biography.lines(player);
            assert!(lines.iter().any(|line|line.evidence.contains(&EventId(0))));
            assert!(!lines.iter().any(|line|line.evidence.contains(&EventId(2))));
        }
        assert!(biography.lines(PlayerId(2)).iter().any(|line|line.evidence==vec![EventId(3)]));
        assert_eq!(history::query(&world,&content,&history::ChronicleFilter {kind:Some("retreated"),..Default::default()}).len(),2);
        assert_eq!(world.chronicle.len(),5);
    }

    #[test]
    fn diagnostic_scores_are_excluded_even_when_requested_and_a_clear_is_not_told_to_whoever_was_not_there() {
        let (content,mut world)=fixture();
        let mut harm=recorded(&content,2,20,"misinformation-harm",&[0],5);
        harm.reasons.push(Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:a2_base::ids::FactKindId(0),a:12,b:0}),weight:998});
        let mut close_call=recorded(&content,3,25,"near-death",&[0],10);close_call.reasons.push(Reason {reference:ReasonRef::Event(EventId(2)),weight:100});
        // The floor's boss falls to two others: the clear is in the chronicle, as it is in every run that had one.
        let boss=content.floors[0].boss.expect("the first floor has a boss");
        world.chronicle=vec![recorded(&content,0,10,"wrong-belief-use",&[0],0),recorded(&content,1,11,"misinformation-attribution-unknown",&[0],0),harm,close_call,recorded(&content,4,30,"boss-cleared",&[1,2],i32::from(boss.0))].into();
        world.time=SimTime(30);world.ended=Some(a2_sim::state::EndReason::FloorCleared {boss});
        let biography=index(&world,&content);let text=biography.lines(PlayerId(0)).iter().map(|line|line.render(true)).collect::<Vec<_>>().join("\n");
        assert!(text.contains("misinformation"));assert!(!text.contains("floor"),"they were not in the room, and did not miss it");
        assert!(biography.lines(PlayerId(1)).iter().any(|line|line.evidence.contains(&EventId(4))&&line.text.contains(&content.bosses[boss.index()].name)),"a clear is told with the boss it was");
        for diagnostic in ["wrong-belief-use","misinformation-attribution-unknown","belief 0(12,0)","+998","[misinformation-harm]","took part in defeating"] {assert!(!text.contains(diagnostic),"{diagnostic}");}
        assert!(biography.lines(PlayerId(3)).is_empty());
    }
    #[test]
    fn a_floors_fall_is_told_to_those_in_the_room_and_those_who_missed_it_and_to_no_one_else() {
        let (mut content,mut world)=fixture();
        // A second floor above the first, its boss a second boss.
        let first=content.floors[0].boss.unwrap();let second=a2_base::ids::BossId(first.0+1);
        content.floors.push(a2_content::FloorDef {number:2,locations:Vec::new(),monsters:Vec::new(),boss:Some(second),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()});
        // One clears the first floor alone, and another misses it; the first dies on the second and the third clears it.
        world.chronicle=vec![recorded(&content,0,5,"near-death",&[0],10),recorded(&content,1,5,"near-death",&[2],10),
            recorded(&content,2,2*1440,"boss-cleared",&[1],i32::from(first.0)),recorded(&content,3,2*1440,"clear-missed",&[0],i32::from(first.0)),recorded(&content,4,4*1440,"death",&[2],0),recorded(&content,5,6*1440,"boss-cleared",&[0],i32::from(second.0))].into();
        world.players[2].life=Life::Dead {at:SimTime(4*1440),event:EventId(4)};world.time=SimTime(6*1440);
        let lives=index(&world,&content);
        // A clear is told in whichever wording the pack gives it, with the boss it was; here that is "helped".
        let told=|player:u32|lives.lines(PlayerId(player)).iter().filter(|line|line.text.contains("floor")||line.text.contains("clear")||line.text.contains("not there")).map(|line|(line.from.day(),if line.text.starts_with("Went in")||line.text.starts_with("Brought down") {"helped"} else {line.text.as_str()},line.evidence.clone())).collect::<Vec<_>>();
        let missed=format!("Was not there when {} fell, though their heart was set on it.",content.bosses[first.index()].name);
        let (missed,helped)=(missed.as_str(),"helped");
        // The lord brought down leads, as the heavier turn, and the floor missed follows.
        assert_eq!(told(0),[(SimTime(6*1440).day(),helped,vec![EventId(5)]),(SimTime(2*1440).day(),missed,vec![EventId(3)])]);
        assert_eq!(told(1),[(SimTime(2*1440).day(),helped,vec![EventId(2)])]);
        assert!(told(2).is_empty(),"a floor that fell while they lived, without them, is nothing to say of every other life");
        assert!(world.players.iter().all(|player|lives.lines(player.id).iter().all(|line|!line.text.contains("Survived until"))));
        // The history as it stood when the first floor fell says nothing of the second.
        world.chronicle.truncate(4);world.players[2].life=Life::Alive;world.time=SimTime(2*1440);
        let earlier=index(&world,&content);
        assert_eq!(earlier.lines(PlayerId(0)).iter().filter(|line|line.text.contains("not there")).count(),1);
        assert!(earlier.lines(PlayerId(2)).iter().all(|line|!line.text.contains("floor")&&!line.text.contains("not there")));
    }
    #[test]
    fn the_lord_of_a_floor_a_field_boss_and_a_lone_raider_are_told_apart_in_a_life() {
        let (content,mut world)=fixture();
        let lord=content.floors[0].boss.unwrap();
        let field=content.bosses.iter().find(|boss|boss.field).expect("the pack has a field boss").id;
        world.chronicle=vec![recorded(&content,0,2*1440,"boss-cleared",&[0,1],i32::from(lord.0)),recorded(&content,1,3*1440,"boss-cleared",&[2],i32::from(field.0)),
            recorded(&content,2,4*1440,"boss-cleared",&[3,4],i32::from(field.0)),recorded(&content,3,5*1440,"boss-cleared",&[5],i32::from(lord.0))].into();
        world.time=SimTime(6*1440);
        let lives=everything(&world,&content);
        let told=|player:u32|lives.lines(PlayerId(player)).iter().map(|line|line.text.clone()).find(|text|text.contains("brought down")||text.contains("Brought down")).expect("a clear is told");
        assert!(told(0).contains("company")&&told(0).contains("the lord of floor"),"{}",told(0));
        assert!(told(2).contains("a field boss")&&told(2).contains("alone")&&!told(2).contains("lord"),"{}",told(2));
        assert!(told(3).contains("company")&&told(3).contains("a field boss")&&!told(3).contains("lord"),"{}",told(3));
        assert!(told(5).contains("the lord of floor")&&told(5).contains("alone")&&!told(5).contains("company"),"{}",told(5));
    }
    #[test]
    fn a_maiming_and_an_abandonment_are_told_in_the_lives_of_those_they_happened_to() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=4;
        let pack=a2_cardinal::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap().0;
        let mut world=crate::test_run::told_world(&content,&pack,1);world.chronicle.clear();
        let body=&pack.bodies[pack.species[pack.bridge.as_ref().unwrap().player_species.index()].body.index()];
        let hand=u8::try_from(body.parts.iter().position(|part|part.name=="right-hand").unwrap()).unwrap();
        let scar=u8::try_from(pack.wounds.iter().position(|wound|wound.name=="scarred-hand").unwrap()).unwrap();
        let injury=|wound|a2_sim::bridge::Wounding::fresh(hand,wound,2,true,false,SimTime(10),None).chronicle_value();
        world.chronicle.push(recorded(&content,0,10,"lasting-injury",&[0],injury(Some(scar))));
        world.chronicle.push(recorded(&content,1,20,"lasting-injury",&[1],injury(None)));
        world.chronicle.push(recorded(&content,2,30,"abandoned",&[2,3],0));
        let lives=everything(&world,&content);let place=&content.locations[0].name;
        let told=|player:u32|lives.lines(PlayerId(player)).iter().map(|line|line.text.clone()).collect::<Vec<_>>();
        assert!(told(0).contains(&format!("Came away from {place} with a scarred right hand.")),"{:?}",told(0));
        assert!(told(1).contains(&format!("Came away from {place} with the loss of the right hand.")),"{:?}",told(1));
        assert!(told(2).iter().any(|line|line.starts_with("Was left on the ground")&&line.contains(history::player_name(&world,&content,PlayerId(3)))));
        assert!(told(3).iter().any(|line|line.starts_with("Ran from a fight")&&line.contains(history::player_name(&world,&content,PlayerId(2)))));
        let event=&world.chronicle[0];
        assert!(history::render(&world,&content,event).contains("with a scarred right hand"),"the chronicle names the injury the same way");
    }
    #[test]
    fn gifted_keepsake_biographies_name_the_unique_item_in_both_lives() {
        let (content,mut world)=fixture();
        let moment=content.moments.iter().find(|def|def.keepsake.is_some_and(|kind|kind.0!=def.id.0)).unwrap();
        let kind=moment.keepsake.unwrap();
        let mut item=world.items[0].clone();item.id=a2_base::ids::ItemId(u32::try_from(world.items.len()).unwrap());item.kind=kind;
        let item_id=item.id;world.items.push(item);
        let mut gift=recorded(&content,0,1440,"keepsake-given",&[0,1],i32::from(moment.id.0));gift.item=Some(item_id);world.chronicle=vec![gift].into();world.time=SimTime(2*1440);
        let before=world.snapshot();let lives=everything(&world,&content);
        for player in [PlayerId(0),PlayerId(1)] {
            let line=lives.lines(player).iter().find(|line|line.evidence==vec![EventId(0)]).unwrap();
            assert!(line.text.contains(&content.items[kind.index()].name),"{}",line.text);
            assert!(line.text.contains(&moment.title),"{}",line.text);
        }
        assert_eq!(world.snapshot(),before);
    }

    #[test]
    fn named_finds_and_creature_treats_name_their_typed_subjects_without_mutation() {
        let (content,world)=fixture();let thing=content.items.iter().find(|item|item.name=="Peeled Chestnut").unwrap();let monster=&content.monsters[0];
        for kind in ["named-find","look-alike-taken","look-alike-spotted","treat-taken","treat-wasted","creature-driven-off","creature-enraged"] {
            let mut world=world.clone();let mut event=recorded(&content,0,1440,kind,&[0],i32::from(thing.id.0));
            let creature=kind.starts_with("treat-")||kind.starts_with("creature-");if creature {event.second=Some(i32::from(monster.id.0));}
            world.chronicle=vec![event].into();world.time=SimTime(2*1440);let before=world.snapshot();let lives=everything(&world,&content);
            let line=lives.lines(PlayerId(0)).iter().find(|line|line.evidence==vec![EventId(0)]).unwrap();
            assert!(line.text.contains(&thing.name),"{}",line.text);if creature {assert!(line.text.contains(&monster.name),"{}",line.text);}
            assert_eq!(world.snapshot(),before);
        }
    }

    /// Every cause of stress and relief the world has is a noun in the pack's words, so no felt clause or break is told with a label.
    #[test]
    fn every_cause_of_stress_and_relief_has_a_phrase_of_its_own_and_none_is_a_title_case_label() {
        let (content,world)=fixture();
        for cause in &content.stress_causes {
            let phrase=&world.telling.template(&format!("felt-cause-{}",cause.name));
            // Nothing is told of a cause the pack has no words for, so a missing phrase is allowed only for causes with no event of their own to tell.
            if let Some(phrase)=phrase {assert!(!phrase.text.is_empty()&&phrase.text==phrase.text.to_lowercase(),"{}: {}",cause.name,phrase.text);}
        }
        let spoken=content.stress_causes.iter().filter(|cause|world.telling.template(&format!("felt-cause-{}",cause.name)).is_some()).count();
        assert!(spoken*10>=content.stress_causes.len()*8,"the pack words nearly every cause: {spoken} of {}",content.stress_causes.len());
    }

    /// A felt clause rests on an event of the person's own and is told only for what put something at stake.
    #[test]
    fn a_felt_clause_is_told_from_the_persons_own_recorded_break_and_carries_its_event() {
        let (content,mut world)=fixture();
        let entry=content.nerve_entries.iter().find(|entry|!entry.held).unwrap();
        let cause=content.stress_causes.iter().find(|cause|cause.name=="dark").unwrap();
        let mut boss=recorded(&content,0,5000,"boss-attempt",&[0],0);boss.location=content.locations.iter().find(|location|location.kind==LocationKind::Boss).unwrap().id;
        let mut broke=recorded(&content,1,5010,"broke",&[0],i32::from(entry.id.0));broke.location=boss.location;broke.second=Some(i32::from(cause.id.0));
        let mut other=recorded(&content,2,5010,"broke",&[1],i32::from(entry.id.0));other.location=boss.location;other.second=Some(i32::from(cause.id.0));
        let mut surprise=recorded(&content,3,5000,"clear-missed",&[0],0);surprise.location=boss.location;
        world.chronicle=vec![boss,broke,other,surprise].into();world.time=SimTime(6000);
        let lives=BiographyIndex::new(&world,&content,&[1000,1000,1000,1000]);
        let felt:Vec<&BiographyLine>=lives.lines(PlayerId(0)).iter().filter(|line|line.felt.is_some()).collect();
        assert_eq!(felt.len(),1,"{:?}",lives.lines(PlayerId(0)));
        let line=felt[0];let said=line.felt.unwrap();
        assert_eq!((said.who(),said.event()),(PlayerId(0),EventId(1)));
        assert!(line.evidence.contains(&EventId(1))&&line.text.contains("the dark"),"{}",line.text);
        // The other person's break is theirs, and tells nothing of this life.
        assert!(lives.lines(PlayerId(1)).iter().all(|line|line.felt.is_none()||line.felt.map(Felt::who)==Some(PlayerId(1))));
    }

    /// Many breaks of nerve are one line: how many, and the one that weighed most, with its own cause and no list of all of them.
    #[test]
    fn many_breaks_of_nerve_are_told_by_one_with_its_own_cause() {
        let (content,mut world)=fixture();
        let entry=content.nerve_entries.iter().find(|entry|!entry.held).unwrap();
        let (dark,betrayal)=(content.stress_causes.iter().find(|cause|cause.name=="dark").unwrap(),content.stress_causes.iter().find(|cause|cause.name=="betrayed").unwrap());
        let broke=|id:u32,minute:u32,cause:&a2_content::StressCauseDef|{let mut event=recorded(&content,id,minute,"broke",&[0],i32::from(entry.id.0));event.second=Some(i32::from(cause.id.0));event};
        world.chronicle=vec![broke(0,5000,dark),broke(1,6000,betrayal),broke(2,7000,dark)].into();world.time=SimTime(9000);
        let lives=BiographyIndex::new(&world,&content,&[1000;3]);
        let told:Vec<&BiographyLine>=lives.lines(PlayerId(0)).iter().filter(|line|line.evidence.len()==3).collect();
        assert_eq!(told.len(),1,"{:?}",lives.lines(PlayerId(0)));
        let (said_dark,said_betrayal)=(told[0].text.contains("the dark"),told[0].text.contains("betrayal"));
        assert!(said_dark!=said_betrayal,"one cause, the heaviest, not the list of them: {}",told[0].text);
        assert!(told[0].text.contains("under the dark")||told[0].text.contains("betrayal"),"the worst cause is named: {}",told[0].text);
        assert!(!told[0].text.contains("times")&&!told[0].text.contains("three"),"the aggregate is omitted: {}",told[0].text);
        assert_eq!(told[0].evidence,vec![EventId(0),EventId(1),EventId(2)]);
    }

    /// The breaks a life's lines already tell, with the mark the worst left, are not counted and marked again by the nerve course.
    #[test]
    fn the_nerve_course_is_only_the_level_where_the_lines_already_tell_the_breaks() {
        let (content,mut world)=fixture();
        let entry=content.nerve_entries.iter().find(|entry|!entry.held).unwrap();
        let dark=content.stress_causes.iter().find(|cause|cause.name=="dark").unwrap();
        let broke=|id:u32,minute:u32|{let mut event=recorded(&content,id,minute,"broke",&[0],i32::from(entry.id.0));event.second=Some(i32::from(dark.id.0));event};
        world.chronicle=vec![broke(0,5000),broke(1,6000),broke(2,7000)].into();world.time=SimTime(9000);
        let lives=BiographyIndex::new(&world,&content,&[1000;3]);
        assert!(lives.lines(PlayerId(0)).iter().any(|line|line.evidence.len()==3&&line.text.contains("mark")),"the breaks are told once, with their mark: {:?}",lives.lines(PlayerId(0)));
        let course=lives.nerve(PlayerId(0));
        assert_eq!(course.len(),1);
        assert_eq!(course[0].text,format!("Reached nerve level {}.",crate::scales::numeral(entry.level)),"the course neither counts the breaks nor names the mark again");
    }

    /// A fight lost is not told after the death of the person who died in it; the death says where and what.
    #[test]
    fn a_fight_the_person_died_in_is_not_told_as_a_fight_lost() {
        let (content,mut world)=fixture();
        let collapse=recorded(&content,0,5000,"fight-collapse",&[0,1],0);
        let death=recorded(&content,1,5005,"death",&[0],0);
        world.chronicle=vec![collapse,death].into();world.time=SimTime(9000);
        world.players[0].life=Life::Dead {at:SimTime(5005),event:EventId(1)};
        let lives=BiographyIndex::new(&world,&content,&[1000;2]);
        assert!(lives.lines(PlayerId(0)).iter().all(|line|!line.text.contains("upper hand")),"{:?}",lives.lines(PlayerId(0)));
        assert!(lives.lines(PlayerId(1)).iter().any(|line|line.text.contains("upper hand")),"the one who lived tells the fight: {:?}",lives.lines(PlayerId(1)));
    }

    /// "There" is said only where the line names a place and the feeling was recorded in it; the same hour elsewhere, or a line that
    /// names no place, is said as around then.
    #[test]
    fn a_feeling_is_told_as_there_only_where_the_line_names_the_place_it_was_felt_in() {
        let (content,mut world)=fixture();
        let cause=content.stress_causes.iter().find(|cause|cause.name=="dark").unwrap();
        let eased=|id:u32,minute:u32,who:u32,location:a2_base::ids::LocationId|{let mut event=recorded(&content,id,minute,"nerve-eased",&[who],5);event.location=location;event.second=Some(i32::from(cause.id.0));event};
        let (here,elsewhere)=(LocationId(0),LocationId(1));
        // A close call and a relief in the same place at the same time; the relief a street away; and a clear missed, which names no place.
        world.chronicle=vec![recorded(&content,0,5000,"near-death",&[0],10),eased(1,5020,0,here),recorded(&content,2,9000,"near-death",&[2],10),eased(3,9020,2,elsewhere),recorded(&content,4,12000,"clear-missed",&[4],0),eased(5,12020,4,here)].into();
        world.time=SimTime(14000);
        let lives=BiographyIndex::at_floor(&world,&content,&[1000;6],i32::MIN);
        let felt=|player:u32|lives.lines(PlayerId(player)).iter().find(|line|line.felt.is_some()).map(|line|line.text.clone()).unwrap_or_else(||panic!("player {player}: {:?}",lives.lines(PlayerId(player))));
        assert!(felt(0).ends_with("Their nerve eased there, with the dark."),"{}",felt(0));
        assert!(felt(2).ends_with("Around then their nerve eased, with the dark."),"{}",felt(2));
        assert!(felt(4).ends_with("Around then their nerve eased, with the dark."),"{}",felt(4));
    }
    #[test]
    fn feeling_anchors_match_event_oracle_and_avoid_sealed_random_reads() {
        let (content,mut whole)=fixture();
        let cause=content.stress_causes.iter().find(|cause|cause.name=="dark").unwrap();
        let entry=content.nerve_entries.iter().find(|entry|!entry.held).unwrap();
        let mut broke=recorded(&content,3,5010,"broke",&[0],i32::from(entry.id.0));broke.second=Some(i32::from(cause.id.0));broke.location=LocationId(1);
        let mut eased=recorded(&content,4,5020,"nerve-eased",&[0],0);eased.second=Some(i32::from(cause.id.0));
        whole.chronicle=vec![recorded(&content,0,5000,"widowed",&[0,1],0),recorded(&content,1,5001,"grief",&[0,1],0),
            recorded(&content,2,5002,"grief",&[0,2],0),broke,eased,recorded(&content,5,5000,"near-death",&[0],10),
            recorded(&content,6,5000,"death",&[2],0),recorded(&content,12,5000,"near-death",&[0],10)].into();
        whole.time=SimTime(6000);
        let mut sealed=whole.clone();sealed.chronicle.seal(3,|_|false);sealed.chronicle.seal(8,|_|false);
        let mut shifted=whole.clone();
        for (event,id) in shifted.chronicle.iter_mut().zip([0,2,1,3,4,5,6,12]) {event.id=EventId(id);}
        let mut shifted_sealed=shifted.clone();shifted_sealed.chronicle.seal(3,|_|false);shifted_sealed.chronicle.seal(8,|_|false);
        let mut shifted_kept=shifted.clone();shifted_kept.chronicle.seal(3,|event|event.id==EventId(1));shifted_kept.chronicle.seal(8,|_|false);
        let mut offset=whole.clone();
        for (event,id) in offset.chronicle.iter_mut().zip([2,1,0,3,4,5,6,12]) {event.id=EventId(id);}
        offset.chronicle.seal(3,|_|false);offset.chronicle.seal(8,|_|false);
        let run=|source:&World| {
            let histories=vec![Vec::new();source.players.len()];
            let recall=vec![BTreeSet::new();source.players.len()];
            let cognition=HashMap::new();
            let context=Context {life_context:LifeContext::new(source,&content),nerve:nerve::NerveIndex::read(source,&content),promise_outcomes:fare::PromiseOutcomes::read(source,&content),world:source,reader:RefCell::new(source.chronicle.reader()),content:&content,templates:source.telling.words.templates.iter().map(|template|(template.name.as_str(),template)).collect(),events:&histories,recall:&recall,own:highlights::FeelingIndex::new(&content,source.players.len(),&source.chronicle),stories:&[],promoted:&[],causes:history::Causes::new(source),clears:crate::floors::clears(source,&content),ledgers:work::Ledgers::read(source,&content),outings:crate::outings::Outings::new(source,&content),couples:couple::Couples::new(source,&content),floor:i32::MIN,reads:reading_kinds(&content),cognition:&cognition};
            let events:Vec<_>=source.chronicle.held(..).map(|event|event.into_owned()).collect();
            let person=PlayerId(0);
            let own=highlights::OwnEvents::new(events.iter().filter(|event|event.actors.contains(&person)));
            let mut results=Vec::new();
            for id in [0,1,2,3,4,5,6,7,12,u32::MAX] {
                let line=BiographyLine {from:SimTime(5000),to:SimTime(5000),text:"A moment.".into(),mentions:Vec::new(),evidence:vec![EventId(id)],tally:false,felt:None};
                let expected=context.lead(&line).and_then(|anchor| {
                    if context.is_reaction(&anchor)||content.runtime.chronicle_name(anchor.kind)==Some(ChronicleName::Death) {return None;}
                    let widowing=(content.runtime.chronicle_name(anchor.kind)==Some(ChronicleName::Widowed)).then(||anchor.actors.get(1).copied()).flatten();
                    highlights::felt_near(&content,person,&own,&anchor,|felt|!matches!(felt,Felt::Mourned {of,..} if Some(*of)==widowing)&&felt.cause().is_none_or(|cause|context.has(&format!("felt-cause-{}",content.stress_causes[cause.index()].name))))
                });
                assert_eq!(context.felt_near(person,&line),expected,"anchor {id}");
                let mut tally=line.clone();tally.tally=true;assert_eq!(context.felt_near(person,&tally),None);
                let candidate=Candidate {line:Telling {line:line.clone(),kind:"fixture",values:Vec::new(),repeat:String::new(),count:1},theme:Theme::Survival,score:1000,mandatory:false,role:Role::Event};
                let expected_emotion=context.lead(&line).is_some_and(|event|context.is_reaction(&event)||expected.is_some());
                let repeats=Repeats::of(&[]);
                let _borrow=context.reader.borrow();
                assert_eq!(context.felt_near(person,&line),expected);
                assert_eq!(context.entry(person,&candidate,&repeats).parts.emotion,if expected_emotion {weigh::EMOTION} else {0});
                drop(_borrow);
                results.push((expected,context.felt(person,line,&mut BTreeSet::new(),&mut BTreeSet::new())));
            }
            assert_eq!(std::mem::size_of::<highlights::FeelingAnchor>(),20);
            eprintln!("anchor bytes per position: {}; prior kind bytes: {}; widowed bytes per entry: {}",std::mem::size_of::<highlights::FeelingAnchor>(),std::mem::size_of::<Option<ChronicleKindId>>(),std::mem::size_of::<(EventId,PlayerId)>());
            results
        };
        let expected=run(&whole);
        assert_eq!(run(&sealed),expected);
        assert!(matches!(expected[0].0,Some(Felt::Mourned {of:PlayerId(2),event:EventId(2),..})));
        assert!(matches!(expected[5].0,Some(Felt::Mourned {of:PlayerId(1),event:EventId(1),..})));
        assert_eq!(expected[6].0,None);
        assert_eq!(expected[7].0,None);
        assert_eq!(expected[8].0,None);
        assert_eq!(run(&shifted_sealed),run(&shifted));
        let offset_results=run(&offset);
        assert!(matches!(offset_results[2].0,Some(Felt::Mourned {of:PlayerId(2),event:EventId(0),..})));
        assert!(LifeContext::new(&shifted,&content).anchors[1].kind.is_none());
        assert!(LifeContext::new(&shifted_kept,&content).anchors[1].kind.is_some());
        let retained=run(&shifted_kept);
        assert!(matches!(retained[0].0,Some(Felt::Mourned {of:PlayerId(2),event:EventId(1),..})));
    }

}
