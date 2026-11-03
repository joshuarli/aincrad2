use a2_base::ids::{CommitmentId,DeedKindId,EventId,GroupId,HoldsIds,PlayerId,RelRuleId,Rewrite,StressCauseId,LocationId,MessageId,PartyId,StoryletId};
use a2_protocol::{Act,Answer,Failure,Incident,PresumedWhat,Proposal,ProposalClass,Turn,Window};

use crate::state::{Belief,Obligation};
use crate::World;

#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub(crate) struct Continuation {pub turn:Turn,pub uses:Vec<crate::agent::DecisionBeliefUse>,pub scope:TurnScope,pub gate:Option<(crate::instrumentation::Stage,Option<a2_base::ids::BossId>)>}
#[derive(Clone,Copy,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub(crate) enum TurnScope {Ordinary,WithdrawOnly}
impl Continuation {
    pub(crate) fn backing(&self)->u64 {
        u64::try_from(size_of::<Self>()).expect("continuation size fits")+crate::memory::turn_backing(&self.turn)+crate::memory::vec_backing(&self.uses)
    }
}
impl HoldsIds for Continuation {
    fn rewrite_ids<R:Rewrite>(&mut self,rewrite:&R) {self.turn.rewrite_ids(rewrite);}
}

pub(crate) mod saved_continuations {
    use serde::ser::SerializeSeq;
    use a2_base::ids::PlayerId;
    use crate::by_person::ByPerson;
    use super::Continuation;

    pub fn serialize<S:serde::Serializer>(turns:&ByPerson<Option<Box<Continuation>>>,serializer:S)->Result<S::Ok,S::Error> {
        let mut sequence=serializer.serialize_seq(Some(turns.iter().filter(|turn|turn.is_some()).count()))?;
        for (index,turn) in turns.iter().enumerate() {
            if let Some(turn)=turn {sequence.serialize_element(&(PlayerId(u32::try_from(index).expect("person index fits")),turn))?;}
        }
        sequence.end()
    }
    pub fn deserialize<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<ByPerson<Option<Box<Continuation>>>,D::Error> {
        struct Turns;
        impl<'de> serde::de::Visitor<'de> for Turns {
            type Value=ByPerson<Option<Box<Continuation>>>;
            fn expecting(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.write_str("suspended turns in ascending actor order")}
            fn visit_seq<A:serde::de::SeqAccess<'de>>(self,mut sequence:A)->Result<Self::Value,A::Error> {
                if sequence.size_hint().is_some_and(|len|len>usize::from(u16::MAX)) {return Err(serde::de::Error::custom("too many suspended turns"));}
                let mut turns=Vec::new();
                let mut previous=None;
                while let Some((person,turn))=sequence.next_element::<(PlayerId,Box<Continuation>)>()? {
                    if previous.is_some_and(|before|before>=person)||person.0>=u32::from(u16::MAX) {
                        return Err(serde::de::Error::custom("suspended turn actors must be unique, ascending and inside the population domain"));
                    }
                    turns.resize(person.index()+1,None);turns[person.index()]=Some(turn);previous=Some(person);
                }
                Ok(turns.into())
            }
        }
        deserializer.deserialize_seq(Turns)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[derive(Debug,serde::Deserialize)]
        struct Saved(#[serde(with="super")] ByPerson<Option<Box<Continuation>>>);

        #[test]
        fn suspended_turn_decoding_bounds_counts_and_stops_at_duplicate_actors() {
            let turn=Continuation {turn:a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:10}},uses:Vec::new(),scope:super::super::TurnScope::Ordinary,gate:None};
            let value=serde_json::to_value(&turn).unwrap();
            let valid=serde_json::json!([[0,value.clone()]]);
            assert!(serde_json::from_value::<Saved>(valid).unwrap().0[0].is_some());
            let duplicate=serde_json::json!([[0,value.clone()],[0,value],[1,null]]);
            assert!(serde_json::from_value::<Saved>(duplicate).unwrap_err().to_string().contains("unique, ascending"));
            let excessive=serde_json::Value::Array(vec![serde_json::Value::Null;usize::from(u16::MAX)+1]);
            assert!(serde_json::from_value::<Saved>(excessive).unwrap_err().to_string().contains("too many suspended turns"));
            let mut truncated=postcard::to_allocvec(&vec![(PlayerId(0),turn.clone()),(PlayerId(0),turn)]).unwrap();
            assert_eq!(truncated[0],2);truncated[0]=3;
            assert_eq!(postcard::from_bytes::<Saved>(&truncated).unwrap_err(),postcard::Error::SerdeDeCustom);
        }
    }
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct CompanyWork {
    members:Vec<u32>,
    effects:Vec<Effect>,
    pub(crate) fame:Vec<(PlayerId,crate::renown::HeldNames)>,
    pub(crate) purchases:Vec<PurchaseClaim>,
    pub(crate) stocks:crate::place_claims::StockClaims,
    refused_people:Vec<PlayerId>,
    pub(crate) touched_expeditions:Vec<a2_base::ids::ExpeditionId>,
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct PurchaseClaim {pub person:PlayerId,pub place:LocationId,pub vendor:a2_base::ids::VendorId,pub item:a2_base::ids::ItemKindId,pub qty:u16}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) enum Effect {
    Act {person:PlayerId,act:Act},
    StartRomantic {person:PlayerId,commitment:CommitmentId,uses:Vec<crate::agent::DecisionBeliefUse>},
    ContinueTurn {person:PlayerId,continuation:Box<Continuation>},
    CompleteEpisode {person:PlayerId},
    EndCondition {person:PlayerId,condition:a2_base::ids::ConditionId,until:a2_base::SimTime},
    InterruptRomantic {person:PlayerId,commitment:CommitmentId},
    Propose {from:PlayerId,to:PlayerId,proposal:Proposal,via:Option<StoryletId>},
    CommitProposal {from:PlayerId,to:PlayerId,proposal:Proposal,window:Window,location:Option<LocationId>,obligations:Vec<Obligation>,via:Option<StoryletId>},
    Reply {person:PlayerId,message:MessageId,accept:bool},
    Withdraw {person:PlayerId,commitment:CommitmentId},
    SendMessage {from:PlayerId,to:PlayerId,commitment:CommitmentId},
    SettleCommitments {person:PlayerId},
    JoinParty {leader:PlayerId,member:PlayerId},
    LeaveParty {person:PlayerId},
    ActivateParty {party:PartyId},
    Fame {person:PlayerId,removed:u32,added:u32},
    GuildDeeds {group:GroupId,removed:u32,added:u32},
    ReadImpressions {holder:PlayerId},
    ExchangeNews {a:PlayerId,b:PlayerId},
    LearnDeath {person:PlayerId,gone:PlayerId},
    WitnessDeed {event:EventId,person:PlayerId,deed:DeedKindId},
    Strain {person:PlayerId,cause:StressCauseId,amount:i64,event:Option<EventId>},
    Ease {person:PlayerId,amount:u16,cause:Option<StressCauseId>,event:Option<EventId>},
    KnownLoss {person:PlayerId,dead:PlayerId},
    Presume {holder:PlayerId,other:PlayerId,what:PresumedWhat,said_by_them:bool},
    Answer {proposer:PlayerId,answerer:PlayerId,class:ProposalClass,answer:Answer},
    Relation {from:PlayerId,to:PlayerId,rule:RelRuleId,event:EventId,commitment:Option<CommitmentId>},
    TellFact {from:PlayerId,to:PlayerId,belief:Belief,cause:Option<EventId>},
    Learn {holder:PlayerId,belief:Belief,causes:Vec<EventId>},
    LearnBelief {holder:PlayerId,belief:Belief,causes:Vec<EventId>},
    TellIncident {from:PlayerId,to:PlayerId,incident:Incident,named:Option<PlayerId>,cause:Option<EventId>},
    WitnessIncident {holder:PlayerId,incident:Incident,event:EventId},
}

/// A write that touches one person alone. Under the barrier one made outside that person's
/// company waits in the inbox and is received inside their company at the next minute.
#[derive(Clone,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Inboxed {
    ReadImpressions,
    LearnDeath {gone:PlayerId},
    Strain {cause:StressCauseId,amount:i64,event:Option<EventId>},
    Ease {amount:u16,cause:Option<StressCauseId>,event:Option<EventId>},
    KnownLoss {dead:PlayerId},
    Presume {other:PlayerId,what:PresumedWhat,said_by_them:bool},
    Relation {to:PlayerId,rule:RelRuleId,event:EventId,commitment:Option<CommitmentId>},
    TellFact {from:PlayerId,belief:Belief,cause:Option<EventId>},
    Learn {belief:Belief,causes:Vec<EventId>},
    LearnBelief {belief:Belief,causes:Vec<EventId>},
    WitnessIncident {incident:Incident,event:EventId},
}
impl Effect {
    /// The person a one-person write is for, and the write, or the effect back when it touches more.
    fn inboxed(self)->Result<(PlayerId,Inboxed),Self> {
        Ok(match self {
            Effect::ReadImpressions {holder}=>(holder,Inboxed::ReadImpressions),
            Effect::LearnDeath {person,gone}=>(person,Inboxed::LearnDeath {gone}),
            Effect::Strain {person,cause,amount,event}=>(person,Inboxed::Strain {cause,amount,event}),
            Effect::Ease {person,amount,cause,event}=>(person,Inboxed::Ease {amount,cause,event}),
            Effect::KnownLoss {person,dead}=>(person,Inboxed::KnownLoss {dead}),
            Effect::Presume {holder,other,what,said_by_them}=>(holder,Inboxed::Presume {other,what,said_by_them}),
            Effect::Relation {from,to,rule,event,commitment}=>(from,Inboxed::Relation {to,rule,event,commitment}),
            Effect::TellFact {from,to,belief,cause}=>(to,Inboxed::TellFact {from,belief,cause}),
            Effect::Learn {holder,belief,causes}=>(holder,Inboxed::Learn {belief,causes}),
            Effect::LearnBelief {holder,belief,causes}=>(holder,Inboxed::LearnBelief {belief,causes}),
            Effect::WitnessIncident {holder,incident,event}=>(holder,Inboxed::WitnessIncident {incident,event}),
            other=>return Err(other),
        })
    }
}

impl CompanyWork {
    pub(crate) fn new(members:Vec<u32>)->Self {Self {members,effects:Vec::new(),fame:Vec::new(),purchases:Vec::new(),stocks:Default::default(),refused_people:Vec::new(),touched_expeditions:Vec::new()}}
    pub(crate) fn note_fame_holder(&mut self,holder:PlayerId,before:crate::renown::HeldNames) {if !self.fame.iter().any(|(known,_)|*known==holder) {self.fame.push((holder,before));}}
    pub(crate) fn set_deferred_action_gate(&mut self,person:PlayerId,gate:Option<(crate::instrumentation::Stage,Option<a2_base::ids::BossId>)>) {
        for effect in self.effects.iter_mut().rev() {
            if let Effect::ContinueTurn {person:owner,continuation}=effect && *owner==person {continuation.gate=gate;break;}
        }
    }
    pub(crate) fn deferred_evidence_mut(&mut self,person:PlayerId)->Option<&mut Vec<crate::agent::DecisionBeliefUse>> {
        self.effects.iter_mut().rev().find_map(|effect|match effect {
            Effect::ContinueTurn {person:owner,continuation} if *owner==person=>Some(&mut continuation.uses),
            Effect::StartRomantic {person:owner,uses,..} if *owner==person=>Some(uses),
            _=>None,
        })
    }

    pub(crate) fn backing(&self)->u64 {
        u64::try_from(size_of::<Self>()).expect("company work size fits")
            + crate::memory::vec_backing(&self.members) + crate::memory::vec_backing(&self.effects)
            + crate::memory::vec_backing(&self.purchases) + self.stocks.backing()+crate::memory::vec_backing(&self.refused_people)+crate::memory::vec_backing(&self.touched_expeditions)
            + self.effects.iter().map(|effect|match effect {
                Effect::Learn {causes,..}|Effect::LearnBelief {causes,..}=>crate::memory::vec_backing(causes),
                Effect::Act {act,..}=>crate::memory::act_backing(act),
                Effect::ContinueTurn {continuation,..}=>continuation.backing(),
                Effect::StartRomantic {uses,..}=>crate::memory::vec_backing(uses),
                Effect::Propose {proposal,..}=>crate::memory::proposal_backing(proposal),
                Effect::CommitProposal {proposal,obligations,..}=>crate::memory::proposal_backing(proposal)+crate::memory::obligations_backing(obligations),
                _=>0,
            }).sum::<u64>()
    }
}

impl HoldsIds for CompanyWork {
    fn rewrite_ids<R:Rewrite>(&mut self,rewrite:&R) {
        self.stocks.rewrite_ids(rewrite);
        for effect in &mut self.effects {
            match effect {
                Effect::Act {act,..}=>act.rewrite_ids(rewrite),
                Effect::ContinueTurn {continuation,..}=>continuation.rewrite_ids(rewrite),
                Effect::StartRomantic {..}|Effect::CompleteEpisode {..}|Effect::EndCondition {..}|Effect::InterruptRomantic {..}=>{},
                Effect::Propose {proposal,..}=>proposal.rewrite_ids(rewrite),
                Effect::CommitProposal {proposal,obligations,..}=>{proposal.rewrite_ids(rewrite);obligations.rewrite_ids(rewrite);}
                Effect::Reply {..}|Effect::Withdraw {..}|Effect::SendMessage {..}|Effect::SettleCommitments {..}
                    |Effect::JoinParty {..}|Effect::LeaveParty {..}|Effect::ActivateParty {..}=>{},
                Effect::Learn {belief,causes,..}|Effect::LearnBelief {belief,causes,..}=>{belief.rewrite_ids(rewrite);causes.rewrite_ids(rewrite);}
                Effect::TellIncident {cause,..}=>cause.rewrite_ids(rewrite),
                Effect::TellFact {belief,cause,..}=>{belief.rewrite_ids(rewrite);cause.rewrite_ids(rewrite);}
                Effect::Relation {event,..}=>event.rewrite_ids(rewrite),
                Effect::WitnessIncident {event,..}|Effect::WitnessDeed {event,..}=>event.rewrite_ids(rewrite),
                Effect::Strain {event,..}|Effect::Ease {event,..}=>event.rewrite_ids(rewrite),
                Effect::Presume {..}|Effect::Answer {..}|Effect::Fame {..}|Effect::GuildDeeds {..}
                    |Effect::ReadImpressions {..}|Effect::ExchangeNews {..}|Effect::LearnDeath {..}|Effect::KnownLoss {..}=>{}
            }
        }
    }
}

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(crate) struct Deliveries {pub delivered:u64,pub refused:u64}

#[derive(Clone,Copy)]
enum DeferredStep {Act,Action}

impl World {
    #[cfg(test)]
    pub(crate) fn company_copy_for(&mut self,actor:PlayerId)->World {let members=self.company_members(actor);self.company_copy_with(members)}
    pub(crate) fn company_copy_with(&mut self,members:Vec<u32>)->World {
        assert!(self.company_work.is_none(),"a company cannot fork another company");
        if self.continuations.is_empty() {self.continuations=vec![None;self.players.len()].into();}
        assert_eq!(self.continuations.len(),self.players.len(),"continuations are indexed by person");
        let mut copy=self.company_copy();
        copy.decision_queue.clear();
        copy.barrier.mode=crate::barrier::RunMode::Serial;
        copy.tallies.track();
        copy.company_work=Some(Box::new(CompanyWork::new(members)));
        copy
    }
    pub(crate) fn finish_company_work(&mut self)->Box<CompanyWork> {
        self.finish_company_work_checked().unwrap_or_else(|index| panic!("company wrote outsider {index} without deferring an effect"))
    }
    /// Takes what the company wrote, naming the first outsider it wrote without an effect.
    pub(crate) fn finish_company_work_checked(&mut self)->Result<Box<CompanyWork>,usize> {
        let company=self.company_work.take().expect("company work is active");
        for (index,_) in self.players.written() {
            if !company.members.contains(&u32::try_from(*index).expect("person index fits")) {return Err(*index);}
        }
        Ok(company)
    }
    pub(crate) fn is_outsider(&self,person:PlayerId)->bool {
        self.company_work.as_ref().is_some_and(|company|!company.members.contains(&person.0))
    }
    pub(crate) fn company_effect_count(&self)->usize {self.company_work.as_ref().map_or(0,|company|company.effects.len())}
    pub(crate) fn company_action_is_pending(&self,person:PlayerId)->bool {
        self.company_work.as_ref().is_some_and(|company|company.effects.iter().any(|effect|matches!(effect,Effect::ContinueTurn {person:owner,..}|Effect::StartRomantic {person:owner,..} if *owner==person)))
    }
    pub(crate) fn awaits_company_turn(&self,person:PlayerId)->bool {
        let leader=self.acting_company(person);
        leader!=person&&(self.company_action_is_pending(leader)||self.continuations.get(leader.index()).is_some_and(Option::is_some))
    }
    pub(crate) fn defer_condition_after_completion(&mut self,person:PlayerId,condition:a2_base::ids::ConditionId,until:a2_base::SimTime)->bool {
        if !self.company_work.as_ref().is_some_and(|company|company.effects.iter().any(|effect|matches!(effect,Effect::CompleteEpisode {person:owner} if *owner==person))) {return false;}
        self.defer_effect(Effect::EndCondition {person,condition,until});
        true
    }
    pub(crate) fn company_operation_deferred_since(&self,person:PlayerId,first:usize)->bool {
        self.company_work.as_ref().is_some_and(|company|company.purchases.iter().any(|claim|claim.person==person)||company.effects[first..].iter().any(|effect|match effect {
            Effect::Act {person:owner,..}|Effect::Reply {person:owner,..}|Effect::Withdraw {person:owner,..}|Effect::LeaveParty {person:owner}=>*owner==person,
            Effect::Propose {from,..}|Effect::CommitProposal {from,..}=>*from==person,
            Effect::JoinParty {leader,member}=>*leader==person||*member==person,
            _=>false,
        }))
    }
    pub(crate) fn suspend_company_turn(&mut self,person:PlayerId,turn:Turn,scope:TurnScope) {
        self.defer_effect(Effect::ContinueTurn {person,continuation:Box::new(Continuation {turn,uses:Vec::new(),scope,gate:None})});
    }
    pub(crate) fn note_interrupted_continuation(&mut self,continuation:&Continuation) {
        self.tallies.note(crate::instrumentation::Stage::ResolverAction,None,Ok(()));
        if let Some((stage,boss))=continuation.gate {self.tallies.note(stage,boss,Ok(()));}
    }
    pub(crate) fn continuation_interrupted(&self,person:PlayerId)->bool {
        !self.players[person.index()].is_alive()||self.encounter_for(person).is_some()
            ||self.violence.pending.as_ref().is_some_and(|pending|pending.battle.pair.contains(&person))
    }
    /// Whether a write to `person` must wait: for someone outside the company a copy runs, and
    /// for anyone while the barrier works on the world itself between companies.
    pub(crate) fn delivers_later(&self,person:PlayerId)->bool {
        match &self.company_work {
            Some(_)=>self.is_outsider(person),
            None=>self.barrier.execution.minute_active&&!self.barrier.execution.delivering.contains(&person.0),
        }
    }
    pub(crate) fn defer_effect(&mut self,effect:Effect) {
        if let Some(company)=self.company_work.as_mut() {company.effects.push(effect);return;}
        assert!(self.barrier.execution.minute_active,"only company work or the barrier defers effects");
        let (person,write)=effect.inboxed().unwrap_or_else(|effect|panic!("the barrier inboxes only one-person writes, not {effect:?}"));
        self.barrier.inbox.push((person,write));
    }
    /// Applies a one-person write inside the company of the person it is for.
    pub(crate) fn receive_inboxed(&mut self,person:PlayerId,write:Inboxed) {
        assert!(!self.delivers_later(person),"a write is received by its own person's company");
        match write {
            Inboxed::ReadImpressions=>self.read_impressions(person),
            Inboxed::LearnDeath {gone}=>self.learn_death(person,gone),
            Inboxed::Strain {cause,amount,event}=>self.strain_by_caused(person,cause,amount,event),
            Inboxed::Ease {amount,cause,event}=>self.ease_nerve_caused(person,amount,cause,event),
            Inboxed::KnownLoss {dead}=>self.known_loss(person,dead),
            Inboxed::Presume {other,what,said_by_them}=>self.presume_of(person,other,what,said_by_them),
            Inboxed::Relation {to,rule,event,commitment}=>self.relation_effect_id(person,to,rule,event,commitment),
            Inboxed::TellFact {from,belief,cause}=>self.tell_fact_with_cause(from,person,belief,cause),
            Inboxed::Learn {belief,causes}=>self.learn_with_causes(person,belief,&causes),
            Inboxed::LearnBelief {belief,causes}=>self.learn_belief_with_causes(person,belief,&causes),
            Inboxed::WitnessIncident {incident,event}=>self.witness_incident(person,incident,event),
        }
    }
    pub(crate) fn deliver_purchase_claims(&mut self,mut claims:Vec<PurchaseClaim>) {
        claims.sort_by_key(|claim| {
            (claim.place,crate::place_claims::place_claim_order(self.seed,self.time,claim.place,claim.person))
        });
        for claim in claims {
            self.barrier.execution.delivering=vec![claim.person.0];
            let result=if self.players[claim.person.index()].body.location!=claim.place {Err(Failure::NotAtLocation)}else {
                if self.estate_stock(claim.person,claim.vendor,claim.item) {
                    self.apply_act(claim.person,Act::Buy {vendor:claim.vendor,item:claim.item,qty:claim.qty})
                } else {Err(Failure::MissingItems)}
            };
            let mut deliveries=Deliveries {delivered:1,refused:0};
            self.deliver_result(claim.person,result,DeferredStep::Act,&mut deliveries);
            if deliveries.refused>0&&let Some(Some(continuation))=self.continuations.get_mut(claim.person.index()) {
                continuation.turn=Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:self.content.world_physics.rejected_turn_wait_minutes}};
                continuation.uses.clear();
                continuation.gate=None;
                let retries=&mut self.players[claim.person.index()].cognition.retry_fallbacks;
                *retries=retries.checked_add(1).expect("retry fallback count fits");
            }
            self.barrier.claims=self.barrier.claims.checked_add(1).expect("claim count fits");
            self.barrier.claim_refusals=self.barrier.claim_refusals.checked_add(deliveries.refused).expect("claim refusal count fits");
        }
        self.barrier.execution.delivering.clear();
    }
    pub(crate) fn deliver_company_effects(&mut self,company:CompanyWork)->Deliveries {
        assert!(self.company_work.is_none(),"effects are delivered only to the merged world");
        let mut deliveries=Deliveries {delivered:u64::try_from(company.effects.len()).expect("effect count fits"),refused:0};
        self.barrier.execution.delivering=company.members;
        for effect in company.effects {
            match effect {
                Effect::Act {person,act}=>{let result=self.apply_act(person,act);self.deliver_result(person,result,DeferredStep::Act,&mut deliveries);}
                Effect::StartRomantic {person,commitment,uses}=>{
                    let first_episode=self.next_episode;let action=a2_protocol::Action::Relationship {commitment};
                    let gate=crate::instrumentation::action_gate(self,person,&action);
                    let result=self.start_romantic(person,commitment);
                    let outcome=result.as_ref().map(|_|()).map_err(crate::instrumentation::Reason::from);
                    self.tallies.note(crate::instrumentation::Stage::ResolverAction,None,outcome);
                    if let Some((stage,boss))=gate {self.tallies.note(stage,boss,outcome);}
                    if result.is_ok() {self.capture_decision_evidence(person,first_episode,&action,uses);}
                    self.deliver_result(person,result,DeferredStep::Action,&mut deliveries);
                }
                Effect::ContinueTurn {person,continuation}=>{
                    if self.continuation_interrupted(person) {self.note_interrupted_continuation(&continuation);continue;}
                    let held=self.continuations.get_mut(person.index()).expect("continuation person exists");
                    assert!(held.is_none(),"a person resumes one turn at a time");*held=Some(continuation);
                    if !self.decision_queue.contains(&person) {self.decision_queue.push(person);}
                }
                Effect::CompleteEpisode {person}=>self.complete_episode(person),
                Effect::EndCondition {person,condition,until}=>self.end_condition(person,condition,until),
                Effect::InterruptRomantic {person,commitment}=>self.interrupt_romantic(person,commitment),
                Effect::Propose {from,to,proposal,via}=>{let result=self.propose(from,to,proposal,via);self.deliver_result(from,result,DeferredStep::Act,&mut deliveries);}
                Effect::CommitProposal {from,to,proposal,window,location,obligations,via}=>{let result=self.commit_proposal(from,to,proposal,(window,location,obligations),via);self.deliver_result(from,result,DeferredStep::Act,&mut deliveries);}
                Effect::Reply {person,message,accept}=>{let result=self.reply(person,message,accept);self.deliver_result(person,result,DeferredStep::Act,&mut deliveries);}
                Effect::Withdraw {person,commitment}=>{let result=self.withdraw(person,commitment);self.deliver_result(person,result,DeferredStep::Act,&mut deliveries);}
                Effect::SendMessage {from,to,commitment}=>self.send_proposal_message(from,to,commitment),
                Effect::SettleCommitments {person}=>self.settle_commitments(person),
                Effect::JoinParty {leader,member}=>{let result=self.join_party(leader,member);self.deliver_result(leader,result,DeferredStep::Act,&mut deliveries);}
                Effect::LeaveParty {person}=>self.leave_party(person),
                Effect::ActivateParty {party}=>{let joined=self.activate_party_joins(party);self.decision_queue.extend(joined);}
                Effect::Fame {person,removed,added}=>self.change_fame(person,removed,added),
                Effect::GuildDeeds {group,removed,added}=>self.change_guild_deeds(group,removed,added),
                Effect::ReadImpressions {holder}=>self.read_impressions(holder),
                Effect::ExchangeNews {a,b}=>self.exchange_news(a,b),
                Effect::LearnDeath {person,gone}=>self.learn_death(person,gone),
                Effect::WitnessDeed {event,person,deed}=>self.witness_deed(event,person,deed),
                Effect::Strain {person,cause,amount,event}=>self.strain_by_caused(person,cause,amount,event),
                Effect::Ease {person,amount,cause,event}=>self.ease_nerve_caused(person,amount,cause,event),
                Effect::KnownLoss {person,dead}=>self.known_loss(person,dead),
                Effect::Presume {holder,other,what,said_by_them}=>self.presume_of(holder,other,what,said_by_them),
                Effect::Answer {proposer,answerer,class,answer}=>self.note_answer_class(proposer,answerer,class,answer),
                Effect::Relation {from,to,rule,event,commitment}=>self.relation_effect_id(from,to,rule,event,commitment),
                Effect::TellFact {from,to,belief,cause}=>self.tell_fact_with_cause(from,to,belief,cause),
                Effect::Learn {holder,belief,causes}=>self.learn_with_causes(holder,belief,&causes),
                Effect::LearnBelief {holder,belief,causes}=>self.learn_belief_with_causes(holder,belief,&causes),
                Effect::TellIncident {from,to,incident,named,cause}=>self.tell_incident(from,to,incident,named,cause),
                Effect::WitnessIncident {holder,incident,event}=>self.witness_incident(holder,incident,event),
            }
        }
        self.barrier.execution.delivering.clear();
        deliveries
    }
    pub(crate) fn refuse_place_claim(&mut self,person:PlayerId) {
        if self.company_work.as_ref().expect("a refused claim has company work").refused_people.contains(&person) {return;}
        assert!(!self.company_action_is_pending(person),"a refused claim suspends one turn");
        self.company_work.as_mut().expect("a refused claim has company work").refused_people.push(person);
        self.note_delivery_refusal(person,Failure::TargetUnavailable,DeferredStep::Action);
        let retries=&mut self.players[person.index()].cognition.retry_fallbacks;
        *retries=retries.checked_add(1).expect("retry fallback count fits");
        let continuation=Continuation {
            turn:Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:self.content.world_physics.rejected_turn_wait_minutes}},
            uses:Vec::new(),scope:TurnScope::Ordinary,gate:None,
        };
        self.defer_effect(Effect::ContinueTurn {person,continuation:Box::new(continuation)});
    }
    fn note_delivery_refusal(&mut self,person:PlayerId,failure:Failure,step:DeferredStep) {
        self.players[person.index()].failures.push(failure);
        let metrics=&mut self.players[person.index()].cognition;
        let count=match step {DeferredStep::Act=>&mut metrics.rejected_acts,DeferredStep::Action=>&mut metrics.rejected_actions};
        *count=count.checked_add(1).expect("deferred rejection count fits");
    }
    fn deliver_result(&mut self,person:PlayerId,result:Result<(),Failure>,step:DeferredStep,deliveries:&mut Deliveries) {
        if let Err(failure)=result {
            deliveries.refused=deliveries.refused.checked_add(1).expect("refused delivery count fits");
            self.note_delivery_refusal(person,failure,step);
            if matches!(step,DeferredStep::Action)&&self.players[person.index()].is_alive()&&self.players[person.index()].activity.is_none() {self.wait_after_rejection(person);}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_protocol::Proposal;

    fn world()->World {
        let mut content=crate::tests::shipped_pack().clone();
        content.population.count=8;content.population.cast=false;content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
        world.queue.clear();
        world
    }
    fn meet()->Proposal {Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(30),end:SimTime(90)}}}
    fn deliver(world:&mut World,mut copy:World)->Deliveries {
        let company=copy.finish_company_work();
        drop(copy);world.settle_copies();
        world.deliver_company_effects(*company)
    }

    #[test]
    fn proposals_and_replies_change_shared_state_only_when_delivered() {
        let mut world=world();
        let mut expected=world.clone();
        expected.propose(PlayerId(0),PlayerId(1),meet(),None).unwrap();
        let mut copy=world.company_copy_for(PlayerId(0));
        copy.propose(PlayerId(0),PlayerId(1),meet(),None).unwrap();
        assert_eq!(copy.standing,world.standing);
        assert_eq!(deliver(&mut world,copy),Deliveries {delivered:1,refused:0});
        assert_eq!(world.hash(),expected.hash());
        expected.reply(PlayerId(1),MessageId(0),true).unwrap();
        let mut copy=world.company_copy_for(PlayerId(1));
        copy.reply(PlayerId(1),MessageId(0),true).unwrap();
        assert_eq!(copy.standing,world.standing);
        assert_eq!(deliver(&mut world,copy),Deliveries {delivered:1,refused:0});
        assert_eq!(world.hash(),expected.hash());
    }

    #[test]
    fn a_failed_delivery_is_counted_and_reaches_the_actor() {
        let mut world=world();
        let mut copy=world.company_copy_for(PlayerId(0));
        copy.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(0),end:SimTime(0)}},None).unwrap();
        assert!(copy.players[0].failures.is_empty());
        assert_eq!(deliver(&mut world,copy),Deliveries {delivered:1,refused:1});
        assert_eq!(world.players[0].failures,vec![Failure::InvalidParams]);
        assert!(world.standing.commitments.is_empty());
    }

    #[test]
    fn a_join_changes_company_at_the_boundary() {
        let mut world=world();
        let mut expected=world.clone();
        expected.time=SimTime(1);expected.join_party(PlayerId(0),PlayerId(1)).unwrap();
        let mut copy=world.company_copy_for(PlayerId(0));
        copy.join_party(PlayerId(0),PlayerId(1)).unwrap();
        assert_eq!(copy.acting_company(PlayerId(1)),PlayerId(1));
        assert!(copy.parties.is_empty());
        world.time=SimTime(1);
        assert_eq!(deliver(&mut world,copy),Deliveries {delivered:1,refused:0});
        assert_eq!(world.acting_company(PlayerId(1)),PlayerId(0));
        assert_eq!(world.hash(),expected.hash());
    }

    #[test]
    fn a_turn_waits_for_delivery_then_resumes_without_another_decision() {
        let mut world=world();
        let mut copy=world.company_copy_for(PlayerId(0));
        let turn=Turn {acts:vec![Act::Propose {to:PlayerId(1),proposal:meet(),via:None}],action:a2_protocol::Action::Wait {minutes:10}};
        let report=copy.apply(PlayerId(0),turn);
        assert!(report.act_failures.is_empty());assert_eq!(report.action_failure,None);
        assert!(copy.players[0].activity.is_none());
        assert_eq!(copy.tallies.count(crate::instrumentation::Stage::ResolverAction).attempts,0);
        world.time=SimTime(1);
        assert_eq!(deliver(&mut world,copy),Deliveries {delivered:2,refused:0});
        assert!(world.continuations[0].is_some());
        world.decision_queue.clear();world.decide_player(PlayerId(0)).unwrap();
        let activity=world.players[0].activity.as_ref().unwrap();
        assert_eq!(activity.action,a2_protocol::Action::Wait {minutes:10});assert_eq!(activity.started,SimTime(1));assert_eq!(activity.ends,SimTime(11));
        assert!(world.continuations[0].is_none());
        assert_eq!(world.tallies.count(crate::instrumentation::Stage::ResolverAction).passed,1);
        assert_eq!(world.players[0].cognition.decisions,0);
    }

    #[test]
    fn resuming_a_turn_keeps_the_delivery_failure_for_the_next_decision() {
        let mut world=world();
        let mut copy=world.company_copy_for(PlayerId(0));
        let turn=Turn {acts:vec![Act::Propose {to:PlayerId(1),proposal:Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(0),end:SimTime(0)}},via:None},Act::SetSupportAvailability {available:true}],action:a2_protocol::Action::Wait {minutes:10}};
        assert_eq!(copy.apply(PlayerId(0),turn).action_failure,None);
        world.time=SimTime(1);
        assert_eq!(deliver(&mut world,copy),Deliveries {delivered:2,refused:1});
        world.decision_queue.clear();world.decide_player(PlayerId(0)).unwrap();
        assert_eq!(world.players[0].failures,vec![Failure::InvalidParams]);
        assert!(world.players[0].nerve.course.support_available);
        assert_eq!(world.players[0].cognition.rejected_acts,1);
        assert_eq!(world.players[0].cognition.decisions,0);
    }

    #[test]
    fn settlement_transfers_both_purses_together_at_delivery() {
        let mut world=world();
        world.propose(PlayerId(0),PlayerId(1),Proposal::Pay {amount:10,at:LocationId(0),window:Window {start:SimTime(30),end:SimTime(90)}},None).unwrap();
        world.reply(PlayerId(1),MessageId(0),true).unwrap();world.time=SimTime(30);
        let purses=(world.players[0].wallet,world.players[1].wallet);
        let mut expected=world.clone();expected.settle_commitments(PlayerId(0));
        assert_eq!((expected.players[0].wallet,expected.players[1].wallet),(purses.0-10,purses.1+10));
        let mut copy=world.company_copy_for(PlayerId(0));copy.settle_commitments(PlayerId(0));
        assert_eq!((copy.players[0].wallet,copy.players[1].wallet),purses);
        assert_eq!(deliver(&mut world,copy),Deliveries {delivered:1,refused:0});
        assert_eq!(world.hash(),expected.hash());
    }
}
