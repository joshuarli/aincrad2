use a2_base::ids::{CommitmentId,DeedKindId,EventId,GroupId,HoldsIds,PlayerId,RelRuleId,Rewrite,StressCauseId};
use a2_protocol::{Answer,Incident,PresumedWhat,ProposalClass};

use crate::state::Belief;
use crate::World;

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) struct CompanyWork {
    members:Vec<u32>,
    effects:Vec<Effect>,
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(crate) enum Effect {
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

impl CompanyWork {
    pub(crate) fn backing(&self)->u64 {
        u64::try_from(size_of::<Self>()).expect("company work size fits")
            + crate::memory::vec_backing(&self.members) + crate::memory::vec_backing(&self.effects)
            + self.effects.iter().map(|effect|match effect {
                Effect::Learn {causes,..}|Effect::LearnBelief {causes,..}=>crate::memory::vec_backing(causes),
                _=>0,
            }).sum::<u64>()
    }
}

impl HoldsIds for CompanyWork {
    fn rewrite_ids<R:Rewrite>(&mut self,rewrite:&R) {
        for effect in &mut self.effects {
            match effect {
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

impl World {
    pub(crate) fn company_copy_for(&mut self,actor:PlayerId)->World {
        assert!(self.company_work.is_none(),"a company cannot fork another company");
        let members=self.company_members(actor);
        let mut copy=self.company_copy();
        copy.company_work=Some(Box::new(CompanyWork {members,effects:Vec::new()}));
        copy
    }
    pub(crate) fn finish_company_work(&mut self)->Box<CompanyWork> {
        let company=self.company_work.take().expect("company work is active");
        for (index,_) in self.players.written() {
            assert!(company.members.contains(&u32::try_from(*index).expect("person index fits")),"company wrote outsider {index} without deferring an effect");
        }
        company
    }
    pub(crate) fn is_outsider(&self,person:PlayerId)->bool {
        self.company_work.as_ref().is_some_and(|company|!company.members.contains(&person.0))
    }
    pub(crate) fn defer_effect(&mut self,effect:Effect) {
        self.company_work.as_mut().expect("only company work defers effects").effects.push(effect);
    }
    pub(crate) fn deliver_company_effects(&mut self,company:CompanyWork) {
        assert!(self.company_work.is_none(),"effects are delivered only to the merged world");
        for effect in company.effects {
            match effect {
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
    }
}
