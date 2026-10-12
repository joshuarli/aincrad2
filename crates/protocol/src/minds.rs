//! What one person takes another to know, and how that other has answered them. Both are the
//! holder's own reckoning, kept on the relationship: neither is a fact about the other person.
use a2_base::SimTime;
use serde::{Deserialize,Serialize};
use crate::{FactRef,IncidentRef,Proposal};

/// What the holder takes the other to hold: a fact at the value the holder last knew them to
/// have it, or a particular act. The holder may be wrong in every ordinary way.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
pub enum PresumedWhat {Fact {fact:FactRef,value:i32},Incident {incident:IncidentRef}}
/// What makes two presumptions one, and the order they are kept in.
pub type PresumedKey=(u8,u32,u32,Option<a2_base::ids::PlayerId>,u32);
impl PresumedWhat {
    pub fn key(&self)->PresumedKey {
        match self {
            Self::Fact {fact,..}=>(0,u32::from(fact.kind.0),fact.a,None,fact.b),
            Self::Incident {incident}=>(1,u32::from(incident.kind.0),incident.doer.0,incident.target,incident.day),
        }
    }
}
/// One thing presumed of one person, and when the holder last had reason to think so.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Presumed {pub what:PresumedWhat,pub when:SimTime}
impl Presumed {
    pub fn key(&self)->PresumedKey {self.what.key()}
}

/// The kind of thing a proposal asks, closed: each variant of `Proposal` is in exactly one.
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum ProposalClass {Commercial,Practical,Social,Information,Command}
impl ProposalClass {
    pub const ALL:[ProposalClass;5]=[Self::Commercial,Self::Practical,Self::Social,Self::Information,Self::Command];
}
impl Proposal {
    /// Money, goods or labour for a price; something to do at a time and place; a bond, a pastime or
    /// a contest between people; something taught; an order given within a guild.
    pub fn class(&self)->ProposalClass {
        match self {
            Self::Exchange {..}|Self::Commission {..}|Self::Pay {..}|Self::Bribe {..}|Self::GuildBacking {..}=>ProposalClass::Commercial,
            Self::Meet {..}|Self::Escort {..}|Self::Loan {..}|Self::RaidSignup {..}|Self::Tenancy {..}|Self::Meal {..}=>ProposalClass::Practical,
            Self::Friend|Self::Membership|Self::PartyInvite|Self::Date {..}|Self::Marriage {..}|Self::Intimacy {..}|Self::Reconcile {..}|Self::Outing {..}|Self::Spar {..}|Self::Duel {..}|Self::GuildPact {..}|Self::GuildMerger {..}=>ProposalClass::Social,
            Self::Lesson {..}|Self::Apprenticeship {..}=>ProposalClass::Information,
            Self::GuildAttackOrder {..}|Self::GuildOrder {..}=>ProposalClass::Command,
        }
    }
}

/// How a proposal came out as its proposer saw it.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Answer {Accepted,Refused,Unanswered}

/// How often one person's proposals of one class were accepted, refused and left unanswered.
/// Each count saturates.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerCount {pub accepted:u16,pub refused:u16,pub unanswered:u16}
impl AnswerCount {
    pub fn note(&mut self,answer:Answer) {
        let count=match answer {Answer::Accepted=>&mut self.accepted,Answer::Refused=>&mut self.refused,Answer::Unanswered=>&mut self.unanswered};
        *count=count.saturating_add(1);
    }
}
/// How far an expected answer (per mille) moves the key that ranks whom to turn to: `weight` per
/// mille of its distance from an even chance, rounded down. Below an even chance it counts against.
pub fn expected_answer_weight(expected:i32,weight:u16)->i32 {
    i32::try_from(a2_base::fixed::mul_div(i64::from(expected)-500,i64::from(weight),1000)).expect("a weighed expectation fits")
}
/// How another has answered the holder, per class of proposal.
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answers {pub commercial:AnswerCount,pub practical:AnswerCount,pub social:AnswerCount,pub information:AnswerCount,pub command:AnswerCount}
impl Answers {
    pub fn of(&self,class:ProposalClass)->&AnswerCount {
        match class {ProposalClass::Commercial=>&self.commercial,ProposalClass::Practical=>&self.practical,ProposalClass::Social=>&self.social,ProposalClass::Information=>&self.information,ProposalClass::Command=>&self.command}
    }
    /// What the holder expects of this person's answer in `class`, per mille: none with no answer on
    /// record, else `floor((1000 a + 500 prior) / (n + prior))` for `a` acceptances among `n` answers,
    /// an answer left unanswered counting among them and not as an acceptance. The prior is how many
    /// answers an even chance is worth.
    pub fn expected(&self,class:ProposalClass,prior:u16)->Option<i32> {
        let count=self.of(class);
        let n=i64::from(count.accepted)+i64::from(count.refused)+i64::from(count.unanswered);
        if n==0 {return None;}
        let prior=i64::from(prior);
        let expected=a2_base::fixed::mul_div(1000*i64::from(count.accepted)+500*prior,1,n+prior);
        Some(i32::try_from(expected).expect("a per mille fits"))
    }
    pub fn note(&mut self,class:ProposalClass,answer:Answer) {
        let count=match class {ProposalClass::Commercial=>&mut self.commercial,ProposalClass::Practical=>&mut self.practical,ProposalClass::Social=>&mut self.social,ProposalClass::Information=>&mut self.information,ProposalClass::Command=>&mut self.command};
        count.note(answer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{FactKindId,IncidentKindId,PlayerId};

    #[test]
    fn the_shared_minds_fixture_roundtrips_and_names_every_class() {
        let value:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/minds.json")).unwrap();
        let presumed:Vec<Presumed>=serde_json::from_value(value["presumed"].clone()).unwrap();
        assert_eq!(serde_json::to_value(&presumed).unwrap(),value["presumed"]);
        assert_eq!(presumed[0].what,PresumedWhat::Fact {fact:FactRef {kind:FactKindId(3),a:7,b:0},value:-20});
        assert_eq!(presumed[1].what,PresumedWhat::Incident {incident:IncidentRef {kind:IncidentKindId(1),doer:PlayerId(4),target:None,day:12}});
        assert!(presumed[0].key()<presumed[1].key(),"facts are kept before acts");
        let answers:Answers=serde_json::from_value(value["answers"].clone()).unwrap();
        assert_eq!(serde_json::to_value(&answers).unwrap(),value["answers"]);
        assert_eq!(ProposalClass::ALL.map(|class|*answers.of(class)),[AnswerCount {accepted:3,refused:1,unanswered:0},AnswerCount {accepted:0,refused:2,unanswered:5},AnswerCount::default(),AnswerCount {accepted:1,refused:0,unanswered:0},AnswerCount {accepted:65535,refused:0,unanswered:0}]);
        let mut more=value["answers"].clone();more.as_object_mut().unwrap().insert("rumour".into(),serde_json::json!({}));
        assert!(serde_json::from_value::<Answers>(more).is_err());
        let mut missing=value["presumed"][0].clone();missing.as_object_mut().unwrap().remove("when");
        assert!(serde_json::from_value::<Presumed>(missing).is_err());
    }

    #[test]
    fn the_expected_answer_is_none_without_answers_and_floors_the_prior_weighted_share() {
        let mut answers=Answers::default();
        assert_eq!(answers.expected(ProposalClass::Social,2),None);
        answers.note(ProposalClass::Social,Answer::Refused);
        assert_eq!((answers.expected(ProposalClass::Social,2),answers.expected(ProposalClass::Practical,2)),(Some(333),None));
        // Accepted twice, refused once and left unanswered once: (2000 + 500 * 2) / (4 + 2) = 500, and a lone acceptance is above one half.
        answers.social.accepted=2;answers.note(ProposalClass::Social,Answer::Unanswered);
        assert_eq!(answers.expected(ProposalClass::Social,2),Some(500));
        assert_eq!(answers.expected(ProposalClass::Social,0),Some(500),"no prior: the plain share, 2 / 4");
        // Saturated counts do not overflow the sum.
        let all=AnswerCount {accepted:u16::MAX,refused:u16::MAX,unanswered:u16::MAX};
        let full=Answers {commercial:all,..Answers::default()};
        assert_eq!(full.expected(ProposalClass::Commercial,u16::MAX),Some(375),"(1000 m + 500 m) / (3 m + m) with m the saturated count");
        // Where it weighs: its distance from an even chance, a share of it, rounded down.
        assert_eq!([expected_answer_weight(333,200),expected_answer_weight(500,200),expected_answer_weight(1000,200),expected_answer_weight(0,0)],[-34,0,100,0]);
    }

    #[test]
    fn an_expected_answer_reason_is_externally_tagged_in_kebab_case() {
        let reason=crate::Reason {reference:crate::ReasonRef::ExpectedAnswer {of:a2_base::ids::PlayerId(4),class:ProposalClass::Practical},weight:-34};
        let wire=serde_json::to_value(&reason).unwrap();
        assert_eq!(wire,serde_json::json!({"ref":{"expected-answer":{"of":4,"class":"practical"}},"weight":-34}));
        assert_eq!(serde_json::from_value::<crate::Reason>(wire).unwrap(),reason);
    }

    #[test]
    fn a_relationship_says_what_is_presumed_and_answered_and_is_refused_without_either() {
        let value:serde_json::Value=serde_json::from_str(include_str!("../../../tests/conformance/minds.json")).unwrap();
        let status=crate::RelationshipStatus {reliability:[0;4],routine_kept:0,routine_broken:0,fights:0,player:PlayerId(3),affinity:0,trust:0,respect:0,familiarity:a2_base::Permille::ZERO,friend:false,memories:Vec::new(),
            presumed:serde_json::from_value(value["presumed"].clone()).unwrap(),answers:serde_json::from_value(value["answers"].clone()).unwrap(),seen:None,dead:false,occupation:None};
        let wire=serde_json::to_value(&status).unwrap();
        assert_eq!(wire["presumed"],value["presumed"]);assert_eq!(wire["answers"],value["answers"]);
        assert_eq!(serde_json::from_value::<crate::RelationshipStatus>(wire.clone()).unwrap(),status);
        for field in ["presumed","answers"] {
            let mut missing=wire.clone();missing.as_object_mut().unwrap().remove(field);
            assert!(serde_json::from_value::<crate::RelationshipStatus>(missing).is_err(),"{field}");
        }
    }

    #[test]
    fn a_count_saturates_and_every_class_is_counted_apart() {
        let mut answers=Answers::default();
        answers.commercial.accepted=u16::MAX;
        answers.note(ProposalClass::Commercial,Answer::Accepted);answers.note(ProposalClass::Command,Answer::Refused);answers.note(ProposalClass::Social,Answer::Unanswered);
        assert_eq!((answers.commercial.accepted,answers.command.refused,answers.social.unanswered,answers.practical),(u16::MAX,1,1,AnswerCount::default()));
    }
}
