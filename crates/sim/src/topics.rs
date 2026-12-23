//! Subjective topic importance shared by offers and conversation resolution.
use a2_base::fixed::{mul_div,Curve};
use a2_base::ids::PlayerId;
use a2_base::{Permille,SimTime};
use a2_content::{Content,FactType};
use a2_content::runtime::CurveName;
use a2_protocol::FactRef;

// Only the speaker's retained relationships and plan references enter this
// context. No listener knowledge or global event history is needed to rank news.
#[derive(Default)]
pub struct TopicContext {
    pub time:SimTime,
    /// Ascending by player, so a scorer finds a subject's stakes by search.
    pub subjects:Vec<(PlayerId,Permille)>,
    pub assumptions:Vec<FactRef>,
}
impl TopicContext {
    /// A person's context as the world holds them: who they know and how much each matters
    /// to them, and what their plan rests on.
    pub(crate) fn of_player(player:&crate::state::Player,time:SimTime)->Self {
        Self {time,subjects:sorted_subjects(player.relations.iter().map(|edge|(edge.to,edge.familiarity.max(Permille::new(i32::from(edge.memories.iter().map(|memory|memory.magnitude.unsigned_abs()).max().unwrap_or(0))))))),assumptions:player.mind.intention.as_ref().map_or_else(Vec::new,|intention|intention.assumptions.iter().map(|assumption|assumption.fact.clone()).collect())}
    }
    pub(crate) fn from_agent_view(view:&crate::view::AgentView<'_>)->Self {
        let time=SimTime(view.time.day.checked_mul(a2_base::time::MINUTES_PER_DAY).expect("clock fits").checked_add(view.time.minute_of_day).expect("clock fits").checked_sub(a2_base::time::T0_MINUTE_OF_DAY).expect("clock follows login"));
        Self {time,subjects:sorted_subjects(view.relationships.iter().map(|edge|(edge.player,edge.familiarity.max(Permille::new(i32::from(edge.memories.weights().map(i16::unsigned_abs).max().unwrap_or(0))))))),assumptions:view.mind.intention.as_ref().map_or_else(Vec::new,|intention|intention.assumptions.iter().map(|assumption|assumption.fact.clone()).collect())}
    }
}

// A subject's relevance is the greatest of its stakes, which no order of the list changes.
fn sorted_subjects(subjects:impl Iterator<Item=(PlayerId,Permille)>)->Vec<(PlayerId,Permille)> {
    let mut subjects:Vec<_>=subjects.collect();subjects.sort_by_key(|(player,_)|*player);subjects
}

// The neutral unit keeps unrelated news eligible; authored curves map monetary
// worth and personal relevance separately before their dimensionless bonuses combine.
// A kind's worth and an unrelated topic's stake are the same for every fact a scorer
// ranks, so each is read off its curve once, when the scorer is made; `free` is the worth of
// news no fact kind prices.
pub struct TopicScorer<'a> { content:&'a Content, context:&'a TopicContext, kinds:Vec<KindTopic>, free:i32, stake:&'a Curve, unrelated:i32 }
/// What ranking a fact reads of its kind, gathered once per scorer so that ranking many facts
/// does not visit their kinds' definitions: the worth of its price, which of its first and second
/// arguments and its value name a person (bits 0, 1 and 2), how eagerly it is told, and whether
/// it is a deed, which is told as eagerly as its own deed instead.
struct KindTopic {worth:i32,people:u8,news:Permille,deed:bool,
    /// The most that relevance can add to a fact of this kind for this person.
    stake:i32}
impl<'a> TopicScorer<'a> {
    pub fn new(content:&'a Content,context:&'a TopicContext)->Self {
        assert!(context.subjects.is_sorted_by_key(|(player,_)|*player),"topic subjects are ascending by player");
        let curve=|name:CurveName|&content.curves[content.runtime.curve(name).unwrap_or_else(||panic!("missing active topic curve {}",name.name())).index()].curve;
        let (worth,stake)=(curve(CurveName::GossipWorthByPrice),curve(CurveName::GossipStakeByRelevance));
        let deed=content.runtime.fact(a2_content::runtime::FactName::Deed);
        let (unrelated,most)=(stake.eval(0),stake.points().iter().map(|(_,bonus)|*bonus).max().expect("a curve has points"));
        let kinds=content.facts.iter().map(|kind|{
            let people=kind.args.iter().take(2).enumerate().filter(|(_,arg)|**arg==FactType::Player).fold(0u8,|bits,(at,_)|bits|1<<at)|if kind.value==FactType::Player {4} else {0};
            KindTopic {worth:worth.eval(i32::from(kind.price)),people,news:kind.news,deed:Some(kind.id)==deed,stake:if people!=0||context.assumptions.iter().any(|fact|fact.kind==kind.id) {most} else {unrelated}}
        }).collect();
        Self {content,context,kinds,free:worth.eval(0),stake,unrelated}
    }
    pub fn score(&self,fact:&FactRef,value:i32,learned:SimTime)->i64 {
        let kind=&self.kinds[fact.kind.index()];
        let mut relevance=Permille::ZERO;
        if self.context.assumptions.contains(fact){relevance=Permille::ONE;}
        let subjects=&self.context.subjects;
        let mut subject=|id:u32| {let start=subjects.partition_point(|(player,_)|player.0<id);for &(_,stake) in subjects[start..].iter().take_while(|(player,_)|player.0==id) {relevance=relevance.max(stake);}};
        if kind.people&1!=0 {subject(fact.a);}
        if kind.people&2!=0 {subject(fact.b);}
        if kind.people&4!=0 && let Ok(id)=u32::try_from(value){subject(id);}
        self.rank(relevance,kind.worth,self.eagerness(fact),learned.day())
    }
    fn eagerness(&self,fact:&FactRef)->Permille {
        let kind=&self.kinds[fact.kind.index()];
        if kind.deed {self.content.deeds[fact.b as usize].news} else {kind.news}
    }
    /// What `score` cannot exceed for a fact, whoever it is about: enough to pass over most of a long memory
    /// without asking what each fact has to do with the person.
    pub fn ceiling(&self,fact:&FactRef,learned:SimTime)->i64 {
        let kind=&self.kinds[fact.kind.index()];
        self.weigh(kind.stake,kind.worth,self.eagerness(fact),learned.day())
    }
    /// An incident is ranked as news of the deed it is an instance of, and matters to the speaker as its
    /// doer or the person it was done to does. Where the kind names no deed it is as eagerly told as any
    /// deed; its age is counted from the day it is said to have happened.
    pub fn score_incident(&self,incident:&a2_protocol::Incident)->i64 {
        let stake=|person:PlayerId|self.context.subjects.iter().filter(|(known,_)|*known==person).map(|(_,stake)|*stake).max().unwrap_or(Permille::ZERO);
        let relevance=stake(incident.doer).max(incident.target.map_or(Permille::ZERO,stake));
        let told_as=self.content.runtime.fact(a2_content::runtime::FactName::Deed).map(|kind|&self.content.facts[kind.index()]);
        let eagerness=self.content.incidents[incident.kind.index()].deed.map(|deed|self.content.deeds[deed.index()].news).or(told_as.map(|kind|kind.news)).unwrap_or(Permille::ONE);
        self.rank(relevance,told_as.map_or(self.free,|kind|self.kinds[kind.id.index()].worth),eagerness,incident.day)
    }
    fn rank(&self,relevance:Permille,worth:i32,eagerness:Permille,day:u32)->i64 {
        self.weigh(if relevance==Permille::ZERO {self.unrelated} else {self.stake.eval(i32::from(relevance.get()))},worth,eagerness,day)
    }
    fn weigh(&self,stake:i32,worth:i32,eagerness:Permille,day:u32)->i64 {
        assert!(worth>=0&&stake>=0,"topic bonuses cannot be negative");
        let significance=1000+i64::from(worth)+i64::from(stake);
        let age=self.context.time.day().saturating_sub(day);
        let recency=mul_div(1000,1,i64::from(age)+1);
        let news=mul_div(i64::from(eagerness.get()),recency,1000);
        mul_div(news,significance,1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::*;
    use a2_content::{CurveDef,FactKindDef};
    fn content()->Content {
        let mut content=crate::tests::empty_content("topics");
        for (id,args,price,news) in [(0,vec![FactType::Location],40,300),(1,vec![FactType::Player],0,800),(2,vec![FactType::Boss],0,800)] {
            content.facts.push(FactKindDef {id:FactKindId(id),name:format!("fact-{id}"),args,value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::new(news),decay_per_day:0,price,lie_allowed:false,truth:None,track:false,floor:0,cap:40});
        }
        for (name,points) in [("gossip-worth-by-price",vec![(0,0),(40,2000),(120,6000)]),("gossip-stake-by-relevance",vec![(0,0),(1000,2000)])] {content.curves.push(CurveDef {id:CurveId(u16::try_from(content.curves.len()).unwrap()),name:name.into(),curve:Curve::new(&points).unwrap()});}
        content.resolve_runtime().unwrap();
        content.resolve_runtime().unwrap();
        content
    }
    #[test]
    fn generic_worth_and_personal_stakes_can_reverse_topic_priority() {
        let content=content();let place=FactRef {kind:FactKindId(0),a:7,b:0};let person=FactRef {kind:FactKindId(1),a:7,b:0};
        let mut context=TopicContext::default();let scorer=TopicScorer::new(&content,&context);
        assert!(scorer.score(&place,1,SimTime::ZERO)>scorer.score(&person,1,SimTime::ZERO));
        context.subjects.push((PlayerId(7),Permille::ONE));let scorer=TopicScorer::new(&content,&context);
        assert!(scorer.score(&person,1,SimTime::ZERO)>scorer.score(&place,1,SimTime::ZERO));
        assert_eq!(scorer.score(&place,1,SimTime::ZERO),900);
    }
    #[test]
    fn fresh_stranger_news_can_outweigh_old_valuable_information() {
        let content=content();let context=TopicContext {time:SimTime(360+3*1440),..Default::default()};let scorer=TopicScorer::new(&content,&context);
        assert!(scorer.score(&FactRef {kind:FactKindId(1),a:9,b:0},0,context.time)>scorer.score(&FactRef {kind:FactKindId(0),a:7,b:0},1,SimTime::ZERO));
    }
    #[test]
    fn exact_plan_references_and_typed_subjects_control_personal_relevance() {
        let content=content();let place=FactRef {kind:FactKindId(0),a:7,b:0};let other=FactRef {kind:FactKindId(0),a:8,b:0};
        let context=TopicContext {assumptions:vec![place.clone()],subjects:vec![(PlayerId(8),Permille::ONE)],..Default::default()};let scorer=TopicScorer::new(&content,&context);
        assert!(scorer.score(&place,1,SimTime::ZERO)>scorer.score(&other,1,SimTime::ZERO));
        assert_eq!(scorer.score(&other,1,SimTime::ZERO),900);
    }
}
