use super::Battle;
use crate::{ids::*,record::{EventKind,ObservationAudience},setup::{KnowledgeFact,LifeState,Provenance,Subject},tempo::NerveProfile};

impl Battle<'_> {
    /// A later sight of a corpse can confirm news missed when the death happened.
    pub(crate) fn observe_visible_defeats(&mut self,viewer:usize) {
        if self.pack.core.defeat.is_none()||self.st.actors[viewer].life!=LifeState::Active||self.surprised(viewer)||!self.visual(viewer) {return;}
        let id=self.st.actors[viewer].id;
        let sightings:Vec<_>=self.st.deaths.iter().filter_map(|death|self.index_of(death.target).map(|target|(target,death.cause))).filter(|(target,_)|self.pack.species[self.st.actors[*target].species.index()].decisive&&!self.st.tempo.informed_defeats.contains(&(id,self.st.actors[*target].id))&&self.sees_deed(viewer,*target)).collect();
        for (target,cause) in sightings {self.observe_defeat(target,&[viewer],cause);}
    }

    /// The sight is captured before its consequences can disable a witness's senses.
    pub(crate) fn observe_defeat(&mut self,defeated:usize,witnesses:&[usize],cause:EventId) {
        let key=self.pack.core.defeat.expect("observing a defeat requires its fact binding");
        let target=self.st.actors[defeated].id;
        for &who in witnesses {
            self.st.tempo.informed_defeats.insert((self.st.actors[who].id,target));
            self.learn(who,KnowledgeFact {key,subject:Subject::Actor(target),value:1,confidence:u8::MAX,provenance:Provenance::Observed,last_confirmed:self.st.now.max(1)},cause);
        }
    }

    /// Availability uses the speaker's own beliefs and calls, never a listener's hidden state.
    pub(crate) fn has_defeat_report(&self,speaker:usize)->bool {
        let Some(key)=self.pack.core.defeat else {return false;};let actor=&self.st.actors[speaker];
        actor.facts.iter().any(|fact|fact.key==key&&fact.value==1&&fact.confidence>=self.pack.rules.known_confidence&&matches!(fact.subject,Subject::Actor(target) if self.st.tempo.informed_defeats.contains(&(actor.id,target))&&!self.st.tempo.reported_defeats.contains(&(actor.id,target))))
    }

    /// Only an actual decisive death can support a report, and repeated news never pays twice.
    pub(crate) fn report_defeats(&mut self,speaker:usize,share:i32,cause:EventId) {
        let key=self.pack.core.defeat.expect("defeat reports require a fact binding");
        assert!((0..=1000).contains(&share),"report confidence is a bounded share");
        if self.st.actors[speaker].life!=LifeState::Active {return;}
        let id=self.st.actors[speaker].id;let sure=self.pack.rules.known_confidence;
        let mut facts:Vec<_>=self.st.actors[speaker].facts.iter().copied().filter(|fact|fact.key==key&&fact.value==1&&fact.confidence>=sure&&matches!(fact.subject,Subject::Actor(target) if self.st.tempo.informed_defeats.contains(&(id,target))&&!self.st.tempo.reported_defeats.contains(&(id,target)))).collect();
        facts.sort_by_key(|fact|fact.subject);
        for fact in facts {
            let Subject::Actor(target)=fact.subject else {unreachable!()};
            let Some(defeated)=self.index_of(target) else {continue;};
            let Some(receipt)=self.st.deaths.iter().find(|death|death.target==target).copied() else {continue;};
            if self.st.actors[defeated].life!=LifeState::Dead||!self.pack.species[self.st.actors[defeated].species.index()].decisive {continue;}
            if !self.st.tempo.reported_defeats.insert((id,target)) {continue;}
            let confidence=u8::try_from(crate::num::pm(i32::from(fact.confidence),share)).expect("a share of confidence fits");
            let listeners:Vec<_>=self.st.actors.iter().enumerate().filter(|(who,actor)|*who!=speaker&&actor.life==LifeState::Active&&actor.side==self.st.actors[speaker].side&&!self.helpless(*who)&&self.hears(*who,speaker)).map(|(who,_)|who).collect();
            let mut audience:Vec<_>=listeners.iter().map(|&who|self.st.actors[who].id).chain(std::iter::once(id)).collect();audience.sort();
            let audience=if self.st.recorder==crate::setup::Recorder::Off {ObservationAudienceId(0)}else {
                let index=self.st.log.audiences.iter().position(|known|*known==audience).unwrap_or_else(||{self.st.log.audiences.push(audience);self.st.log.audiences.len()-1});
                ObservationAudienceId(u32::try_from(index).expect("audiences cannot exceed events"))
            };
            let report=self.emit(EventKind::DefeatReported {actor:id,defeated:target,defeat:receipt.cause,audience:ObservationAudience::Set(audience),confidence},Some(cause));
            for who in listeners {
                self.learn(who,KnowledgeFact {confidence,provenance:Provenance::Briefed,last_confirmed:0,..fact},report);
                let believes=self.st.actors[who].facts.iter().any(|held|held.key==key&&held.subject==fact.subject&&held.value==1&&held.confidence>=sure);
                if !believes||!self.st.tempo.informed_defeats.insert((self.st.actors[who].id,target)) {continue;}
                let lost=self.st.actors[who].side==self.st.actors[defeated].side;
                let nerves=self.pack.species[self.st.actors[who].species.index()].nerve;
                if lost&&matches!(nerves,NerveProfile::Undaunted|NerveProfile::EnragedByParts) {continue;}
                if let Some(morale)=self.pack.core.morale {
                    let weight=self.pack.rules.tempo_fell_deed;
                    let scale=if lost&&self.pack.species[self.st.actors[defeated].species.index()].commander {self.pack.rules.tempo_fallen_leader_share}else {1000};
                    let delta=crate::num::pm(weight,scale)*if lost {-1}else {1};
                    self.change_gauge(who,morale,delta,report,true);self.nerve_rung(who,report);
                }
            }
        }
    }
}
