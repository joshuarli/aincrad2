//! Standing bonds and private episodes retain consent independently of work promises.
use a2_base::{ids::*,Permille,Signed,SimTime};
use a2_protocol::*;
use serde::{Serialize,Deserialize};
use crate::{World,state::*,receipt::Receipt};

#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct Romance {pub preference:RomanticPreference,
    pub marriage:Option<MarriageId>,pub history:Vec<MarriageId>,pub courtships:Vec<CourtshipStatus>,pub evidence:Vec<AffairBelief>,
    pub episode:Option<CommitmentId>,pub asked_day:Option<u32>,pub last_care:Option<SimTime>,
}
pub(crate) fn romantic(proposal:&Proposal)->bool {matches!(proposal,Proposal::Date {..}|Proposal::Marriage {..}|Proposal::Intimacy {..}|Proposal::Reconcile {..})}
impl World {
    // Being mentioned in a private claim is different from hearing it. The third
    // person named by an accusation or answer has not joined that conversation.
    pub(crate) fn event_known(&self,event:&ChronicleEvent,who:PlayerId)->bool {
        use a2_content::runtime::ChronicleName;
        match self.content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::SupportAvailabilityChanged|ChronicleName::RomanticPreferenceChanged|ChronicleName::Lie|ChronicleName::ForgaveIncident)=>event.actors.first()==Some(&who),
            // What someone came to hold is theirs alone to know: not the teller's, who cannot see whether they were believed, nor that of the people it is about.
            Some(ChronicleName::IncidentLearned)=>event.actors.first()==Some(&who),
            // That a told thing was found wrong is the finder's to know. The teller it names said it and went on, and
            // nothing they could perceive shows them what their hearer saw afterwards.
            Some(ChronicleName::Misinformed)=>event.actors.first()==Some(&who),
            Some(ChronicleName::Stole)=>self.crimes.ledger.iter().find(|theft|theft.event==event.id).is_some_and(|theft|theft.thief==who||theft.witnesses.contains(&who)),
            Some(ChronicleName::DateKept)=>event.actors.contains(&who)||self.players[who.index()].romance.evidence.iter().any(|belief|matches!(belief.source,AffairSource::Observation {event:observed} if observed==event.id)),
            Some(ChronicleName::AffairDiscovered)=>event.actors.first()==Some(&who),
            // Being named as an accuser is not being there: the accused and the answerer know of it as before.
            Some(ChronicleName::AffairAccused|ChronicleName::AffairDenied|ChronicleName::AffairConfessed|ChronicleName::PostingFell)=>event.actors.iter().take(2).any(|person|*person==who),
            _=>event.actors.contains(&who),
        }
    }
    // A deed's audience cannot turn a private event into public knowledge. Some
    // roles merely name people the conversation is about, including an absent lover.
    pub(crate) fn event_witness_allowed(&self,event:&ChronicleEvent,who:PlayerId)->bool {
        use a2_content::runtime::ChronicleName;
        match self.content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::Stole|ChronicleName::IncidentLearned|ChronicleName::Misinformed|ChronicleName::SupportAvailabilityChanged|ChronicleName::RomanticPreferenceChanged|ChronicleName::Lie|ChronicleName::ForgaveIncident|ChronicleName::IntimacyShared|ChronicleName::FidelityBreached|ChronicleName::AffairDiscovered|ChronicleName::AffairAccused|ChronicleName::AffairDenied|ChronicleName::AffairConfessed|ChronicleName::RelationshipInterrupted)=>self.event_known(event,who),
            _=>true,
        }
    }
    pub(crate) fn observe_romance(&self,id:PlayerId)->RomanceStatus {
        let held=&self.players[id.index()].romance;
        RomanceStatus {preference:held.preference,marriage:held.marriage.map(|id|self.marriages[id.index()].clone()),previous:held.history.iter().map(|id|&self.marriages[id.index()]).filter(|bond|bond.ended.is_some()).cloned().collect(),courtships:held.courtships.clone(),evidence:held.evidence.clone(),episode:held.episode,asked_day:held.asked_day,last_care:held.last_care}
    }
    pub(crate) fn spouse(&self,id:PlayerId)->Option<PlayerId> {self.players[id.index()].romance.marriage.and_then(|bond|self.marriages[bond.index()].other(id))}
    fn romantic_duration(&self,proposal:&Proposal)->u32 {let rules=&self.content.relationships;u32::from(match proposal {Proposal::Date {..}=>rules.date_minutes,Proposal::Marriage {..}=>rules.wedding_minutes,Proposal::Intimacy {..}=>rules.intimacy_minutes,Proposal::Reconcile {..}=>rules.reconcile_minutes,_=>panic!("only romantic proposals have shared durations")})}
    pub(crate) fn validate_romantic(&self,a:PlayerId,b:PlayerId,proposal:&Proposal,reserved:Option<CommitmentId>)->Result<(),Failure> {
        let first=self.players.get(a.index()).ok_or(Failure::TargetUnavailable)?;let second=self.players.get(b.index()).ok_or(Failure::TargetUnavailable)?;
        if a==b||!first.is_alive()||!second.is_alive(){return Err(Failure::TargetUnavailable);}
        if reserved.is_some()&&(!first.romance.preference.accepts(second.gender)||!second.romance.preference.accepts(first.gender)) {return Err(Failure::InvalidParams);}
        if first.sheet.age<18||second.sheet.age<18 {return Err(Failure::InvalidParams);}
        let at=match proposal {Proposal::Date {at,..}|Proposal::Marriage {at,..}|Proposal::Intimacy {at,..}|Proposal::Reconcile {at,..}=>*at,_=>return Err(Failure::InvalidParams)};
        if first.body.location!=at||second.body.location!=at {return Err(Failure::NotAtLocation);}
        if !self.content.locations.get(at.index()).is_some_and(|place|place.safe){return Err(Failure::NotAllowedHere);}
        for player in [first,second] {
            if self.waiting_to_join(player.id)||player.nerve.course.collapse_until>self.time.day()||player.nerve.course.wandering_until>self.time.day()||player.party.is_some()||player.raid.is_some()||player.romance.episode.is_some_and(|id|Some(id)!=reserved)||player.activity.as_ref().is_some_and(|activity|!matches!(activity.action,Action::Wait {..}|Action::Relationship {..})) {return Err(Failure::TargetUnavailable);}
        }
        if let Proposal::Marriage {..}=proposal {
            if first.romance.marriage.is_some()||second.romance.marriage.is_some(){return Err(Failure::InvalidParams);}
            if [first,second].into_iter().any(|person|!person.romance.courtships.iter().any(|courtship|courtship.partner==if person.id==a {b}else{a}&&courtship.dates>=u16::from(self.content.relationships.dates_before_marriage))){return Err(Failure::InvalidParams);}
        }
        if let Proposal::Reconcile {incident,..}=proposal &&(self.spouse(a)!=Some(b)||![first,second].into_iter().any(|person|person.romance.evidence.iter().any(|belief|belief.incident==Some(*incident)&&[a,b].contains(&belief.accused)&&belief.confronted&&belief.answered&&!belief.forgiven))) {return Err(Failure::InvalidParams);}
        let fee=match proposal {Proposal::Date {..}=>self.content.relationships.date_cost,Proposal::Marriage {..}=>self.content.relationships.wedding_cost,_=>0};
        if first.wallet<fee||second.wallet<fee {return Err(Failure::InsufficientCol);}
        if self.romantic_duration(proposal)==0 {return Err(Failure::InvalidParams);}
        Ok(())
    }
    pub(crate) fn propose_romantic(&mut self,a:PlayerId,b:PlayerId,proposal:Proposal,via:Option<StoryletId>)->Result<(),Failure> {
        self.validate_romantic(a,b,&proposal,None)?;
        let (at,window)=match &proposal {Proposal::Date {at,window}|Proposal::Marriage {at,window,..}|Proposal::Intimacy {at,window}|Proposal::Reconcile {at,window,..}=>(*at,window.clone()),_=>unreachable!()};
        if window.start>window.end||window.end<self.time.plus_minutes(self.romantic_duration(&proposal)){return Err(Failure::InvalidParams);}
        let obligations=[a,b].into_iter().map(|who|Obligation {who,duty:Duty::BePresent,status:OStatus::Pending}).collect();
        self.commit_proposal(a,b,proposal,(window,Some(at),obligations),via)?;
        self.players[a.index()].romance.asked_day=Some(self.time.day());Ok(())
    }
    pub(crate) fn accept_romantic(&mut self,id:CommitmentId)->Result<(),Failure> {
        let invitation=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        self.validate_romantic(invitation.created_by,invitation.recipient,&invitation.proposal,Some(id))?;
        if self.time.plus_minutes(self.romantic_duration(&invitation.proposal))>invitation.window.end {return Err(Failure::TargetUnavailable);}
        for player in [invitation.created_by,invitation.recipient] {self.players[player.index()].romance.episode=Some(id);}
        Ok(())
    }
    pub(crate) fn start_romantic(&mut self,actor:PlayerId,id:CommitmentId)->Result<(),Failure> {
        if self.company_work.is_some() {self.defer_effect(crate::company_effects::Effect::StartRomantic {person:actor,commitment:id,uses:Vec::new()});return Ok(());}
        let invitation=self.standing.commitments.get(id.index()).ok_or(Failure::TargetUnavailable)?.clone();
        if invitation.phase!=CPhase::Open||![invitation.created_by,invitation.recipient].contains(&actor)||self.players[actor.index()].romance.episode!=Some(id)||self.time<invitation.window.start {return Err(Failure::InvalidParams);}
        self.validate_romantic(invitation.created_by,invitation.recipient,&invitation.proposal,Some(id))?;
        let duration=self.romantic_duration(&invitation.proposal);let ends=self.time.plus_minutes(duration);
        if ends>invitation.window.end {return Err(Failure::TargetUnavailable);}
        let episode=EpisodeId(self.next_episode);self.next_episode=self.next_episode.checked_add(1).expect("episodes exhausted");
        self.episode_started_for(episode,&[invitation.created_by,invitation.recipient]);
        for player in [invitation.created_by,invitation.recipient] {
            if matches!(self.players[player.index()].activity.as_ref().map(|held|&held.action),Some(Action::Wait {..})) {self.finish_wait(player);}
            let person=&mut self.players[player.index()];person.wake_gen=person.wake_gen.checked_add(1).expect("wake generation fits");
            person.activity=Some(Activity {id:episode,action:Action::Relationship {commitment:id},started:self.time,ends,attribution:Default::default(),expedition:person.expedition});
            self.activity_changed(player);self.tuning_episode_started(player);
        }
        self.decision_queue.retain(|player|*player!=invitation.created_by&&*player!=invitation.recipient);
        let generation=self.players[invitation.created_by.index()].wake_gen;self.schedule(ends,EventKind::Wake {player:invitation.created_by,generation});Ok(())
    }
    fn courtship(&mut self,who:PlayerId,with:PlayerId)->&mut CourtshipStatus {
        let limit=usize::from(self.content.relationships.courtship_cap);assert!(limit>0,"romance requires bounded courtship memory");
        let romances=&mut self.players[who.index()].romance.courtships;
        let at=if let Some(at)=romances.iter().position(|held|held.partner==with){at}else {
            if romances.len()==limit {let victim=romances.iter().enumerate().min_by_key(|(_,held)|(held.last_date,held.partner)).expect("nonempty").0;romances.remove(victim);}
            romances.push(CourtshipStatus {partner:with,dates:0,last_date:self.time,last_intimacy:None});romances.len()-1
        }; &mut romances[at]
    }
    fn romantic_effect(&mut self,who:PlayerId,with:PlayerId,event:EventId,affinity:i16,trust:i16) {
        // Ordinary conversation establishes the edge and its bounded, event-backed memory.
        self.relation_effect(who,with,a2_content::runtime::RelRuleName::Conversation,event,None);
        let relation=self.players[who.index()].relations.iter_mut().find(|edge|edge.to==with).expect("conversation established relation");
        relation.affinity=Signed::new(i32::from(relation.affinity.get())+i32::from(affinity));relation.trust=Signed::new(i32::from(relation.trust.get())+i32::from(trust));
    }
    pub(crate) fn complete_romantic(&mut self,id:CommitmentId) {
        let invitation=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();let pair=[invitation.created_by,invitation.recipient];
        if self.validate_romantic(pair[0],pair[1],&invitation.proposal,Some(id)).is_err()||pair.iter().any(|player|self.players[player.index()].romance.episode!=Some(id)) {self.interrupt_romantic(pair[0],id);return;}
        let rules=self.content.relationships.clone();let location=self.players[pair[0].index()].body.location;
        let fee=match invitation.proposal {Proposal::Date {..}=>rules.date_cost,Proposal::Marriage {..}=>rules.wedding_cost,_=>0};
        for player in pair {self.pay_sink(player,fee,crate::ledger::MoneySink::Service).expect("both expenses validated");}
        self.standing.commitments.get_mut(id.index()).expect("interrupted commitment remains mutable").phase=CPhase::Closed;
        let event=match invitation.proposal {
            Proposal::Date {..}=> {
                let now=self.time;for (who,with) in [(pair[0],pair[1]),(pair[1],pair[0])] {let courtship=self.courtship(who,with);courtship.dates=courtship.dates.checked_add(1).expect("date count fits");courtship.last_date=now;}
                {let event=self.record(Receipt::DateKept {suitor:pair[0],companion:pair[1],promise:id},location);self.observe_questionable_date(pair,event);event}
            },
            Proposal::Marriage {exclusive,..}=> {
                let (first_spouse,second_spouse)=(pair[0],pair[1]);
                let bond=MarriageId(u32::try_from(self.marriages.len()).expect("marriages fit"));self.marriages.push(MarriageStatus {exclusive,id:bond,first_spouse,second_spouse,began:self.time,ended:None});
                for player in pair {self.players[player.index()].romance.marriage=Some(bond);self.players[player.index()].romance.history.push(bond);}
                let wedding=self.record(Receipt::Wedding {first_spouse,second_spouse,promise:id,bond},location);
                self.wedding_events.push(wedding);
                wedding
            },
            Proposal::Intimacy {..}=> {
                let event=self.record(Receipt::IntimacyShared {lover:pair[0],partner:pair[1],promise:id},location);
                let now=self.time;
                for (who,with) in [(pair[0],pair[1]),(pair[1],pair[0])] {
                    self.courtship(who,with).last_intimacy=Some(now);
                    if let Some(bond)=self.players[who.index()].romance.marriage&&self.marriages[bond.index()].exclusive&&self.spouse(who)!=Some(with) {
                        let evidence=self.infidelity_evidence(who,with);
                        // Every breach of a marriage follows its wedding and what the unfaithful one remembers of the two people
                        // it lies between. Nothing else is claimed as its cause: a repeat does not cite the first.
                        let wedding=crate::receipt::event_reason(self.wedding_events[bond.index()]);
                        let breach=self.record_weighed(Receipt::FidelityBreached {unfaithful:who,lover:with,bond},location,who,evidence,vec![wedding]);
                        for knower in pair {self.keep_affair(knower,AffairBelief {incident:None,accused:who,lover:with,claim:true,confidence:Permille::ONE,source:AffairSource::Participant,learned:self.time,confronted:false,answered:false,forgiven:false,disclosed:false});}
                        self.strain_romantic(who,rules.guilt_strain,"betrayed",breach);
                    }
                }
                event
            },
            Proposal::Reconcile {incident,..}=> {
                let _=incident; // This episode supplies contact; each participant retains their own judgment.
                self.record(Receipt::Reconciled {forgiver:pair[0],spouse:pair[1],promise:id},location)
            },_=>unreachable!(),
        };
        let trust=if matches!(invitation.proposal,Proposal::Reconcile {..}) {rules.forgive_trust}else{rules.company_trust};
        for (who,with) in [(pair[0],pair[1]),(pair[1],pair[0])] {self.romantic_effect(who,with,event,rules.company_affinity,trust);self.ease_nerve_caused(who,rules.care_eases,self.cause_named("confiding"),Some(event));}
        // Attendance here is consent to this episode alone. Closing directly avoids
        // public work receipts disclosing private company through social consequences.
        for duty in &mut self.standing.commitments.get_mut(id.index()).expect("completed commitment remains mutable").obligations {duty.status=OStatus::Met;}
        self.standing.commitments.get_mut(id.index()).expect("completed commitment remains mutable").phase=CPhase::Closed;
        for player in pair {if let Some(activity)=&self.players[player.index()].activity {self.players[player.index()].last_outcome=Some(ActionOutcome {action:activity.action.clone(),minutes:self.time.0-activity.started.0,encounters_won:0,damage_taken:0,remedies_used:0,col:-i32::try_from(fee).expect("expense fits"),xp:0,loot:Vec::new(),learned:Vec::new(),events:vec![self.content.chronicle_kinds[self.chronicle[event.index()].kind.index()].name.clone()]});}}
        self.release_romantic(id,crate::tuning_trace::EpisodeEnd::Completed);
    }
    fn release_romantic(&mut self,id:CommitmentId,end:crate::tuning_trace::EpisodeEnd) {
        let invitation=&self.standing.commitments.get(id.index()).expect("commitment ID is valid");let pair=[invitation.created_by,invitation.recipient];
        for player in pair {
            let person=&mut self.players[player.index()];
            let participating=person.romance.episode==Some(id)||person.activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::Relationship {commitment} if commitment==id));
            if !participating {continue;}
            if person.romance.episode==Some(id) {person.romance.episode=None;}
            if person.activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::Relationship {commitment} if commitment==id)) {let activity=person.activity.as_ref().expect("shared activity").clone();crate::cognition_metrics::record_episode(&mut person.cognition,&activity,self.time,&person.mind,&self.content);let evidence=self.players[player.index()].last_outcome.clone();self.episode_ended(player,&activity,end,evidence);self.players[player.index()].activity=None;self.activity_changed(player);self.tuning_activity_state(player);}
            let person=&mut self.players[player.index()];person.wake_gen=person.wake_gen.checked_add(1).expect("wake generation fits");
            if person.is_alive() {let generation=person.wake_gen;self.schedule(self.time,EventKind::Wake {player,generation});}
        }
    }
    pub(crate) fn interrupt_romantic(&mut self,who:PlayerId,id:CommitmentId) {
        if self.company_work.is_some() {self.defer_effect(crate::company_effects::Effect::InterruptRomantic {person:who,commitment:id});return;}
        let Some(invitation)=self.standing.commitments.get(id.index()) else {return;};
        if !romantic(&invitation.proposal)||!matches!(invitation.phase,CPhase::Open|CPhase::Proposed)||![invitation.created_by,invitation.recipient].contains(&who) {return;}
        let companion=if who==invitation.created_by {invitation.recipient}else{invitation.created_by};
        self.record(Receipt::RelationshipInterrupted {withdrawer:who,companion,promise:id},self.players[who.index()].body.location);
        for duty in &mut self.standing.commitments.get_mut(id.index()).expect("withdrawn commitment remains mutable").obligations {duty.status=OStatus::Withdrawn;}
        self.standing.commitments.get_mut(id.index()).expect("withdrawn commitment remains mutable").phase=CPhase::Closed;
        let messages:Vec<_>=self.messages_since(invitation.created).iter().filter(|message|message.commitment==id&&!message.read).map(|message|(message.id,message.to)).collect();
        for (message,to) in messages {self.standing.messages[message.index()].read=true;self.players[to.index()].standing.inbox.retain(|held|*held!=message);}
        self.release_romantic(id,crate::tuning_trace::EpisodeEnd::Interrupted);
    }
    fn strain_romantic(&mut self,who:PlayerId,amount:u16,cause:&str,event:EventId) {
        if amount>0 {let source=self.cause_named(cause).expect("relationship strain has an authored cause");self.strain_by_caused(who,source,i64::from(amount),Some(event));}
    }
    fn keep_affair(&mut self,who:PlayerId,belief:AffairBelief) {
        let cap=usize::from(self.content.relationships.evidence_cap);assert!(cap>0,"affair evidence requires a positive bound");
        let held=&mut self.players[who.index()].romance.evidence;
        if let Some(at)=held.iter().position(|prior|prior.accused==belief.accused&&prior.lover==belief.lover&&(prior.incident==belief.incident||(prior.incident.is_none()&&belief.incident.is_some()))) {
            if held[at].confidence>belief.confidence&&held[at].claim!=belief.claim{return;}
            held[at]=belief;
        }else {if held.len()==cap {let at=held.iter().enumerate().filter(|(_,belief)|!belief.confronted||belief.forgiven).min_by_key(|(_,belief)|(belief.confidence,belief.learned,belief.accused,belief.lover)).map(|(at,_)|at);let Some(at)=at else {return;};held.remove(at);}held.push(belief);}
    }
    // A public date can support a mistaken suspicion. It never establishes that
    // anything private happened, and its provenance remains the actual observation.
    fn observe_questionable_date(&mut self,pair:[PlayerId;2],event:EventId) {
        for (accused,lover) in [(pair[0],pair[1]),(pair[1],pair[0])] {
            let Some(spouse)=self.spouse(accused).filter(|spouse|*spouse!=lover) else {continue;};
            let location=self.players[accused.index()].body.location;
            let observers:Vec<_>=self.players_at(location).iter().map(|present|&self.players[present.index()]).filter(|person|person.is_alive()&&!pair.contains(&person.id)&&person.body.location==location&&!person.activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::Travel {..}))&&(person.id==spouse||person.relations.iter().any(|tie|tie.to==spouse&&tie.friend))).map(|person|person.id).collect();
            for observer in observers {self.keep_affair(observer,AffairBelief {incident:None,accused,lover,claim:true,confidence:Permille::new(i32::from(self.content.relationships.accusation_confidence)),source:AffairSource::Observation {event},learned:self.time,confronted:false,answered:false,forgiven:false,disclosed:false});}
        }
    }
    /// The latest breach of faith between these two, which a participant in it tells from.
    fn breach_between(&self,accused:PlayerId,lover:PlayerId)->Option<EventId> {
        self.chronicle.iter().rev().find(|event|self.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::FidelityBreached)&&event.actors==[accused,lover]).map(|event|event.id)
    }
    fn actual_affair(&self,accused:PlayerId,lover:PlayerId)->bool {self.chronicle.iter().any(|event|self.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::FidelityBreached)&&event.actors==[accused,lover])}
    pub(crate) fn tell_affair(&mut self,who:PlayerId,to:PlayerId,accused:PlayerId,lover:PlayerId,claim:bool)->Result<(),Failure> {
        if !self.social_can_talk(who,to)||!self.players.get(accused.index()).is_some_and(Player::is_alive)||lover.index()>=self.players.len(){return Err(Failure::TargetUnavailable);}
        let held=self.players[who.index()].romance.evidence.iter().find(|belief|belief.accused==accused&&belief.lover==lover).cloned().ok_or(Failure::InvalidParams)?;
        // What the teller learned it from is what the telling follows: their own part in it, or what they saw or were told.
        let learned_from=match held.source {
            AffairSource::Participant=>self.breach_between(accused,lover),
            AffairSource::Observation {event}|AffairSource::Disclosure {event,..}|AffairSource::Rumor {event,..}=>Some(event),
        };
        let event=self.record_with_causes(Receipt::AffairDiscovered {learner:to,accused,lover,evidence:i32::from(held.claim&&claim)},self.players[who.index()].body.location,Some(Vec::new()),learned_from.map(crate::receipt::event_reason).into_iter().collect(),None);
        let source=if held.source==AffairSource::Participant {AffairSource::Disclosure {speaker:who,event}}else {AffairSource::Rumor {speaker:who,event}};
        let confidence=if held.source==AffairSource::Participant {Permille::ONE}else {held.confidence.min(Permille::new(i32::from(self.content.tuning.confidence_tell)))};
        self.keep_affair(to,AffairBelief {incident:None,accused,lover,claim,confidence,source,learned:self.time,confronted:false,answered:false,forgiven:false,disclosed:false});
        self.players[who.index()].romance.evidence.iter_mut().find(|belief|belief.accused==accused&&belief.lover==lover).expect("speaker knows claim").disclosed=true;
        if claim&&self.spouse(to)==Some(accused) {let loss=self.content.relationships.betrayal_trust;self.romantic_effect(to,accused,event,0,loss);self.strain_romantic(to,self.content.relationships.grief_strain,"betrayed",event);}
        Ok(())
    }
    pub(crate) fn accuse_affair(&mut self,who:PlayerId,accused:PlayerId,lover:PlayerId)->Result<(),Failure> {
        if !self.social_can_talk(who,accused){return Err(Failure::TargetUnavailable);}
        let held=self.players[who.index()].romance.evidence.iter().find(|belief|belief.accused==accused&&belief.lover==lover&&belief.claim&&!belief.confronted&&belief.confidence.get()>=self.content.relationships.accusation_confidence).cloned().ok_or(Failure::InvalidParams)?;
        let event=self.record(Receipt::AffairAccused {accuser:who,accused,lover,claim:i32::from(held.claim)},self.players[who.index()].body.location);
        let incoming=AffairBelief {incident:Some(event),source:AffairSource::Disclosure {speaker:who,event},learned:self.time,confronted:true,answered:false,..held.clone()};self.keep_affair(accused,incoming);
        self.players[who.index()].romance.evidence.iter_mut().find(|belief|belief.accused==accused&&belief.lover==lover&&belief.learned==held.learned&&belief.incident==held.incident).expect("accuser knows allegation").confronted=true;
        self.players[who.index()].romance.evidence.iter_mut().find(|belief|belief.accused==accused&&belief.lover==lover&&belief.learned==held.learned&&belief.incident==held.incident).expect("accuser knows allegation").incident=Some(event);
        Ok(())
    }
    pub(crate) fn answer_accusation(&mut self,who:PlayerId,to:PlayerId,lover:PlayerId,confess:bool)->Result<(),Failure> {
        if !self.social_can_talk(who,to){return Err(Failure::TargetUnavailable);}
        let allegation=self.players[to.index()].romance.evidence.iter().find(|belief|belief.accused==who&&belief.lover==lover&&belief.confronted&&!belief.answered).cloned().ok_or(Failure::InvalidParams)?;
        if confess&&!self.actual_affair(who,lover){return Err(Failure::InvalidParams);}
        let location=self.players[who.index()].body.location;
        let event=if confess {self.record(Receipt::AffairConfessed {confessor:who,listener:to,lover},location)}else{self.record(Receipt::AffairDenied {denier:who,listener:to,lover},location)};
        let confidence=if confess {Permille::ONE}else {Permille::new(i32::try_from(a2_base::fixed::mul_div(i64::from(allegation.confidence.get()),i64::from(self.content.world_physics.affair_denial_confidence_share),1000)).expect("confidence fits"))};
        self.keep_affair(to,AffairBelief {claim:confess||allegation.claim,confidence,source:AffairSource::Disclosure {speaker:who,event},learned:self.time,answered:true,..allegation.clone()});
        for belief in &mut self.players[who.index()].romance.evidence {if belief.accused==who&&belief.lover==lover&&belief.incident==allegation.incident {belief.answered=true;}}
        Ok(())
    }
    pub(crate) fn forgive_incident(&mut self,who:PlayerId,incident:EventId)->Result<(),Failure> {
        let held=self.players[who.index()].romance.evidence.iter_mut().find(|evidence|evidence.incident==Some(incident)&&evidence.accused!=who&&evidence.confronted&&evidence.answered&&!evidence.forgiven).ok_or(Failure::InvalidParams)?;
        held.forgiven=true;let accused=held.accused;
        self.record_with_causes(Receipt::ForgaveIncident {forgiver:who,accused},self.players[who.index()].body.location,Some(Vec::new()),vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(incident),weight:1000}],None);
        // Forgiveness alone does not grant restored trust, consent, or renewed marriage.
        Ok(())
    }
    pub(crate) fn separate(&mut self,who:PlayerId)->Result<(),Failure> {
        let bond=self.players[who.index()].romance.marriage.ok_or(Failure::InvalidParams)?;let spouse=self.spouse(who).expect("active marriage has spouse");
        let event=self.record(Receipt::Separated {leaver:who,spouse,bond},self.players[who.index()].body.location);
        self.end_marriage(bond,MarriageEnd::Separation);
        self.romantic_effect(spouse,who,event,0,self.content.relationships.separation_trust);Ok(())
    }
    fn end_marriage(&mut self,id:MarriageId,reason:MarriageEnd) {
        let pair=[self.marriages[id.index()].first_spouse,self.marriages[id.index()].second_spouse];self.marriages[id.index()].ended=Some((self.time,reason));
        for player in pair {self.players[player.index()].romance.marriage=None;if let Some(episode)=self.players[player.index()].romance.episode {self.interrupt_romantic(player,episode);}}
    }
    pub(crate) fn death_romance(&mut self,dead:PlayerId) {
        let invitations:Vec<_>=self.players[dead.index()].standing.commitments.iter().copied().filter(|id|{let invitation=&self.standing.commitments.get(id.index()).expect("commitment ID is valid");romantic(&invitation.proposal)&&matches!(invitation.phase,CPhase::Proposed|CPhase::Open)}).collect();
        for episode in invitations {self.interrupt_romantic(dead,episode);}
        if let Some(bond)=self.players[dead.index()].romance.marriage {
            let survivor=self.spouse(dead).expect("active marriage spouse");self.end_marriage(bond,MarriageEnd::Death);
            if self.players[survivor.index()].is_alive() {
                let event=self.record(Receipt::Widowed {survivor,deceased:dead,bond},self.players[survivor.index()].body.location);
                self.relation_effect(survivor,dead,a2_content::runtime::RelRuleName::PartyMemberDied,event,None);
                let relation=self.players[survivor.index()].relations.iter_mut().find(|tie|tie.to==dead).expect("widow remembers spouse");relation.dead=true;self.known_loss(survivor,dead);
                self.strain_romantic(survivor,self.content.relationships.grief_strain,"friend-died",event);
                self.players[survivor.index()].nerve.leisure.mourning_until=self.players[survivor.index()].nerve.leisure.mourning_until.max(self.time.day()+u32::from(self.content.relationships.cooldown_days));
            }
        }
    }
    pub(crate) fn can_care_spouse(&self,who:PlayerId)->Result<PlayerId,Failure> {
        let spouse=self.spouse(who).ok_or(Failure::InvalidParams)?;
        if !self.players[spouse.index()].is_alive()||self.players[spouse.index()].romance.episode.is_some()||self.players[spouse.index()].activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::Travel {..}|Action::Hunt {..}|Action::Explore|Action::FightBoss)){return Err(Failure::TargetUnavailable);}
        if self.players[who.index()].body.location!=self.players[spouse.index()].body.location{return Err(Failure::NotAtLocation);}
        if self.content.relationships.care_minutes==0{return Err(Failure::InvalidParams);}
        Ok(spouse)
    }
    pub(crate) fn care_spouse(&mut self,who:PlayerId)->Result<(),Failure> {
        let spouse=self.can_care_spouse(who)?;let rules=self.content.relationships.clone();let bond=self.players[who.index()].romance.marriage.expect("care has a bond");
        let event=self.record(Receipt::SpouseCared {carer:who,spouse,bond},self.players[who.index()].body.location);
        let patient=&mut self.players[spouse.index()];patient.body.fatigue=patient.body.fatigue.saturating_sub(rules.care_recovers);patient.body.hp=patient.body.hp.saturating_add(u32::from(rules.care_recovers)).min(patient.body.hp_max);
        self.ease_nerve_caused(spouse,rules.care_eases,self.cause_named("confiding"),Some(event));self.romantic_effect(spouse,who,event,rules.company_affinity,rules.recovery_trust);self.players[who.index()].romance.last_care=Some(self.time);Ok(())
    }
    pub(crate) fn validate_romances(&self)->Result<(),String> {
        for (index,bond) in self.marriages.iter().enumerate() {
            if bond.id.index()!=index||bond.first_spouse==bond.second_spouse||bond.first_spouse.index()>=self.players.len()||bond.second_spouse.index()>=self.players.len()||bond.began>self.time||bond.ended.is_some_and(|(time,_)|time<bond.began||time>self.time){return Err("marriage record invalid".into());}
            if [bond.first_spouse,bond.second_spouse].into_iter().any(|person|self.players[person.index()].sheet.age<18){return Err("marriage identity invalid".into());}
            if [bond.first_spouse,bond.second_spouse].into_iter().any(|person|!self.players[person.index()].romance.history.contains(&bond.id)){return Err("marriage missing from personal history".into());}
            if bond.ended.is_none()&&[bond.first_spouse,bond.second_spouse].into_iter().any(|player|!self.players[player.index()].is_alive()||self.players[player.index()].romance.marriage!=Some(bond.id)){return Err("active marriage references disagree".into());}
        }
        for player in &self.players {
            if player.romance.history.windows(2).any(|pair|pair[0]>=pair[1])||player.romance.history.iter().any(|id|self.marriages.get(id.index()).is_none_or(|bond|bond.other(player.id).is_none())) {return Err("personal marriage history invalid".into());}
            if player.romance.marriage.is_some_and(|id|self.marriages.get(id.index()).is_none_or(|bond|bond.ended.is_some()||bond.other(player.id).is_none())){return Err("spouse reference invalid".into());}
            if player.romance.evidence.len()>usize::from(self.content.relationships.evidence_cap)||player.romance.courtships.len()>usize::from(self.content.relationships.courtship_cap){return Err("romance memory bounds violated".into());}
            if player.romance.episode.is_some()&&(player.party.is_some()||player.raid.is_some()||self.waiting_to_join(player.id)) {return Err("shared availability has another group owner".into());}
            if player.romance.episode.is_some_and(|id|self.standing.commitments.get(id.index()).is_none_or(|invitation|invitation.phase!=CPhase::Open||!romantic(&invitation.proposal)||![invitation.created_by,invitation.recipient].contains(&player.id)||[invitation.created_by,invitation.recipient].into_iter().any(|partner|self.players[partner.index()].romance.episode!=Some(id)))){return Err("shared consent references disagree".into());}
            for belief in &player.romance.evidence {if belief.accused.index()>=self.players.len()||belief.lover.index()>=self.players.len()||belief.learned>self.time {return Err("relationship evidence invalid".into());}}
        }Ok(())
    }
}

#[cfg(test)]
mod tests {
    include!("relationships_campaign_tests.rs");
    use super::*;
    const A:PlayerId=PlayerId(0);const B:PlayerId=PlayerId(1);const C:PlayerId=PlayerId(2);
    fn fixture()->World {
        let mut content=crate::tests::fixture();content.backgrounds[0].age_min=18;content.backgrounds[0].age_max=30;content.population.count=4;content.names=vec!["Man".into(),"Woman".into(),"Other woman".into(),"Other man".into()];
        content.relationships=a2_content::RelationshipRules {date_minutes:30,wedding_minutes:30,intimacy_minutes:30,reconcile_minutes:30,care_minutes:30,evidence_cap:8,courtship_cap:8,dates_before_marriage:1,date_cost:5,wedding_cost:20,company_affinity:20,company_trust:10,betrayal_trust:-180,forgive_trust:10,recovery_trust:10,care_recovers:20,care_eases:10,grief_strain:30,cooldown_days:2,accusation_confidence:650,..Default::default()};
        for name in ["date-kept","wedding","intimacy-shared","fidelity-breached","affair-discovered","affair-accused","affair-denied","affair-confessed","reconciled","forgave-incident","spouse-cared","separated","widowed","relationship-interrupted"] {content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:500,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        content.rel_rules.push(a2_content::RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:"refused-my-proposal".into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});
        content.rel_rules.push(a2_content::RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:"party-member-died".into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        for (person,gender) in world.players.iter_mut().zip([a2_base::Gender::Man,a2_base::Gender::Woman,a2_base::Gender::Woman,a2_base::Gender::Man]) {person.gender=gender;person.sheet.age=22;person.controller=Controller::External(u16::try_from(person.id.0).unwrap());}
        world
    }
    fn proposal(world:&World,kind:u8)->Proposal {let at=LocationId(0);let window=Window {start:world.time,end:world.time.plus_minutes(120)};match kind {0=>Proposal::Date {at,window},1=>Proposal::Marriage {exclusive:true,at,window},2=>Proposal::Intimacy {at,window},_=>Proposal::Reconcile {incident:world.players.iter().flat_map(|person|&person.romance.evidence).find_map(|belief|belief.incident).expect("known incident"),at,window}}}
    fn invite(world:&mut World,a:PlayerId,b:PlayerId,kind:u8)->(CommitmentId,MessageId) {world.propose(a,b,proposal(world,kind),None).unwrap();(world.standing.commitments.last().unwrap().id,*world.players[b.index()].standing.inbox.last().unwrap())}
    fn episode(world:&mut World,a:PlayerId,b:PlayerId,kind:u8) {let (promise,message)=invite(world,a,b,kind);world.reply(b,message,true).unwrap();world.start_romantic(a,promise).unwrap();world.time=world.players[a.index()].activity.as_ref().unwrap().ends;world.complete_episode(a);world.queue.clear();}
    fn marry(world:&mut World,a:PlayerId,b:PlayerId) {episode(world,a,b,0);episode(world,a,b,1);}
    fn count(world:&World,name:a2_content::runtime::ChronicleName)->usize {world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(name)).count()}
    #[test]
    fn adulthood_identity_and_fresh_consent_are_required_for_each_episode() {
        let mut world=fixture();world.players[B.index()].sheet.age=17;
        assert_eq!(world.propose(A,B,proposal(&world,0),None),Err(Failure::InvalidParams));world.players[B.index()].sheet.age=22;
        let same_gender=world.propose(A,PlayerId(3),proposal(&world,2),None);assert!(same_gender.is_ok());let id=world.standing.commitments.last().unwrap().id;world.withdraw(A,id).unwrap();
        let (promise,message)=invite(&mut world,A,B,0);assert_eq!(world.start_romantic(A,promise),Err(Failure::InvalidParams));world.reply(B,message,false).unwrap();assert_eq!(world.start_romantic(A,promise),Err(Failure::InvalidParams));
        episode(&mut world,A,B,0);let (promise,_)=invite(&mut world,A,B,2);assert_eq!(world.start_romantic(A,promise),Err(Failure::InvalidParams));
    }
    #[test]
    fn same_minute_acceptance_reserves_both_people_and_cannot_create_two_spouses() {
        let mut world=fixture();episode(&mut world,A,B,0);episode(&mut world,A,C,0);
        let (first,m1)=invite(&mut world,A,B,1);let (_,m2)=invite(&mut world,A,C,1);world.reply(B,m1,true).unwrap();
        assert_eq!(world.reply(C,m2,true),Err(Failure::TargetUnavailable));world.start_romantic(B,first).unwrap();world.time=world.players[B.index()].activity.as_ref().unwrap().ends;world.complete_episode(B);
        assert_eq!(world.marriages.len(),1);assert_eq!(world.spouse(A),Some(B));assert_eq!(world.spouse(B),Some(A));assert_eq!(world.spouse(C),None);world.queue.clear();world.validate_invariants().unwrap();
    }
    #[test]
    fn barrier_handoff_keeps_the_withdrawal_scope_for_the_turn_suffix() {
        for started in [false,true] {
            let mut world=fixture();let (promise,message)=invite(&mut world,A,B,2);world.reply(B,message,true).unwrap();
            world.players[B.index()].policy.tavern_talk=0;
            let mut policy=world.players[B.index()].policy.clone();policy.tavern_talk=1;
            if started {world.start_romantic(A,promise).unwrap();world.time=world.time.plus_minutes(10);}
            let turn=Turn {acts:vec![Act::Withdraw {commitment:promise},Act::SetPolicy {policy}],action:Action::Wait {minutes:1}};
            let mut serial=world.clone();let report=serial.apply(B,turn.clone());
            assert_eq!(report.act_failures,vec![(1,Failure::NotAllowedHere)]);assert_eq!(serial.players[B.index()].policy.tavern_talk,0);
            let mut copy=world.company_copy_for(B);assert_eq!(copy.apply(B,turn).action_failure,None);
            let effects=copy.finish_company_work();drop(copy);world.settle_copies();world.deliver_company_effects(*effects);
            world.decision_queue.clear();world.decide_player(B).unwrap();
            assert_eq!(world.players[B.index()].policy.tavern_talk,0);
            assert_eq!(world.players[B.index()].cognition.rejected_acts,1);
        }
    }

    #[test]
    fn barrier_handoff_retries_an_invalidated_romantic_start() {
        let mut world=fixture();let (promise,message)=invite(&mut world,A,B,2);world.reply(B,message,true).unwrap();
        let mut copy=world.company_copy_for(B);
        assert_eq!(copy.apply(B,Turn {acts:Vec::new(),action:Action::Relationship {commitment:promise}}).action_failure,None);
        let effects=copy.finish_company_work();drop(copy);world.settle_copies();world.withdraw(A,promise).unwrap();
        assert!(world.players[B.index()].activity.is_none());
        assert_eq!(world.deliver_company_effects(*effects).refused,1);
        assert!(world.players[B.index()].activity.is_some());
        assert_eq!(world.players[B.index()].cognition.retry_fallbacks,1);
        assert!(!world.players[B.index()].failures.is_empty());
    }

    #[test]
    fn withdrawing_during_or_before_a_shared_episode_releases_both_schedules() {
        for started in [false,true] {let mut world=fixture();let (promise,message)=invite(&mut world,A,B,2);world.reply(B,message,true).unwrap();if started {world.start_romantic(A,promise).unwrap();world.time=world.time.plus_minutes(10);}
            let report=world.apply(B,Turn {acts:vec![Act::Withdraw {commitment:promise}],action:Action::Wait {minutes:1}});assert!(report.act_failures.is_empty());assert_eq!(report.action_failure,None);
            assert!(world.players.iter().all(|person|person.romance.episode.is_none()));assert!(world.players[A.index()].activity.is_none());assert_eq!(count(&world,a2_content::runtime::ChronicleName::IntimacyShared),0);world.queue.clear();world.validate_invariants().unwrap();}
    }
    fn causes_of(world:&World,event:&ChronicleEvent)->Vec<EventId> {let _=world;event.reasons.iter().filter_map(|reason|match reason.reference {ReasonRef::Event(cause)=>Some(cause),_=>None}).collect()}
    fn events_of(world:&World,name:a2_content::runtime::ChronicleName)->Vec<ChronicleEvent> {world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(name)).cloned().collect()}
    #[test]
    fn every_breach_cites_the_wedding_alone_and_an_affair_told_cites_what_the_teller_had_it_from() {
        use a2_content::runtime::ChronicleName::{AffairDiscovered,FidelityBreached,Wedding};
        let mut world=fixture();marry(&mut world,A,B);
        let wedding=events_of(&world,Wedding)[0].id;
        episode(&mut world,A,C,2);world.time=world.time.plus_minutes(3*1440);episode(&mut world,A,C,2);
        let breaches=events_of(&world,FidelityBreached);
        assert_eq!(breaches.len(),2);
        for breach in &breaches {assert_eq!(causes_of(&world,breach),vec![wedding],"a repeat cites the wedding, not the first breach");}
        // Someone who was in it tells the spouse: the telling follows their own breach.
        world.players[A.index()].body.location=world.players[B.index()].body.location;world.players[C.index()].body.location=world.players[B.index()].body.location;world.players[3].body.location=world.players[B.index()].body.location;
        world.tell_affair(A,B,A,C,true).unwrap();
        let told=events_of(&world,AffairDiscovered);
        assert_eq!(causes_of(&world,&told[0]),vec![breaches[1].id]);
        // The spouse passes it on: that telling follows the one they heard it in.
        world.tell_affair(B,PlayerId(3),A,C,true).unwrap();
        let passed=events_of(&world,AffairDiscovered);
        assert_eq!(causes_of(&world,&passed[1]),vec![told[0].id]);
    }
    #[test]
    fn a_hidden_affair_has_no_effect_or_private_projection_in_an_unaware_spouse() {
        let mut world=fixture();marry(&mut world,A,B);let before=world.observe(B);let tie=world.players[B.index()].relations.clone();let nerve=world.players[B.index()].nerve.clone();
        episode(&mut world,A,C,2);let after=world.observe(B);
        assert_eq!(before.me.romance,after.me.romance);assert_eq!(world.players[B.index()].relations,tie);assert_eq!(world.players[B.index()].nerve,nerve);
        assert!(!after.me.romance.evidence.iter().any(|belief|belief.accused==A));assert_eq!(count(&world,a2_content::runtime::ChronicleName::FidelityBreached),1);
        assert!(world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::FidelityBreached)).all(|event|!event.actors.contains(&B)));
        world.tell_affair(C,B,A,C,true).unwrap();assert_eq!(world.observe(B).me.romance.evidence.len(),1);assert!(world.players[B.index()].relations.iter().find(|tie|tie.to==A).unwrap().trust<tie.iter().find(|tie|tie.to==A).unwrap().trust);
        world.accuse_affair(B,A,C).unwrap();world.answer_accusation(A,B,C,true).unwrap();episode(&mut world,B,A,3);assert!(!world.observe(B).me.romance.evidence[0].forgiven);let incident=world.players[B.index()].romance.evidence[0].incident.unwrap();world.forgive_incident(B,incident).unwrap();assert!(world.observe(B).me.romance.evidence[0].forgiven);assert_eq!(count(&world,a2_content::runtime::ChronicleName::Reconciled),1);
    }
    #[test]
    fn a_public_date_supports_an_unfounded_sourced_accusation_and_a_denial_is_distinct() {
        let mut world=fixture();marry(&mut world,A,B);episode(&mut world,A,C,0);
        let held=&world.players[B.index()].romance.evidence[0];assert!(matches!(held.source,AffairSource::Observation {..}));assert!(held.claim);
        world.accuse_affair(B,A,C).unwrap();world.answer_accusation(A,B,C,false).unwrap();
        let accusation=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::AffairAccused)).unwrap();assert_eq!(accusation.value,1);
        assert_eq!(count(&world,a2_content::runtime::ChronicleName::AffairDenied),1);assert_eq!(count(&world,a2_content::runtime::ChronicleName::FidelityBreached),0);assert!(world.players[B.index()].romance.evidence[0].confidence.get()<650);
    }
    #[test]
    fn care_separation_widowhood_remarriage_and_saved_records_preserve_ownership() {
        let mut world=fixture();marry(&mut world,A,B);let money_before=world.players.iter().map(|person|u64::from(person.wallet)).sum::<u64>()+world.money_sinks;
        world.players[B.index()].body.hp=100;world.players[B.index()].body.fatigue=100;world.care_spouse(A).unwrap();assert_eq!(world.players[B.index()].body.hp,120);assert_eq!(world.players[B.index()].body.fatigue,80);
        world.separate(B).unwrap();assert_eq!(world.spouse(A),None);assert_eq!(world.marriages[0].ended.unwrap().1,MarriageEnd::Separation);marry(&mut world,A,C);
        world.players[C.index()].body.hp=0;world.die(C,LocationId(0),&[],&[],&[],DeathCause::Unknown);assert_eq!(world.spouse(A),None);assert_eq!(world.marriages[1].ended.unwrap().1,MarriageEnd::Death);assert!(world.players[A.index()].relations.iter().find(|tie|tie.to==C).unwrap().dead);
        marry(&mut world,A,B);assert_eq!(world.marriages.len(),3);assert_eq!(world.observe(A).me.romance.previous.len(),2);
        world.queue.clear();world.validate_invariants().unwrap();let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(world.hash(),restored.hash());assert_eq!(world.observe(A),restored.observe(A));
        assert_eq!(world.players.iter().map(|person|u64::from(person.wallet)).sum::<u64>()+world.money_sinks,money_before);
    }
    #[test]
    fn death_and_snapshot_in_the_middle_release_shared_consent_without_an_intimate_receipt() {
        let mut world=fixture();marry(&mut world,A,B);let (promise,message)=invite(&mut world,A,B,2);world.reply(B,message,true).unwrap();world.start_romantic(A,promise).unwrap();
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.players[B.index()].romance.episode,Some(promise));world.time=world.time.plus_minutes(10);world.players[A.index()].body.hp=0;world.die(A,LocationId(0),&[],&[],&[],DeathCause::Unknown);
        assert!(world.players.iter().all(|person|person.romance.episode.is_none()));assert_eq!(count(&world,a2_content::runtime::ChronicleName::IntimacyShared),0);assert_eq!(count(&world,a2_content::runtime::ChronicleName::Widowed),1);world.players[B.index()].body.hp=0;world.die(B,LocationId(0),&[],&[],&[],DeathCause::Unknown);assert_eq!(count(&world,a2_content::runtime::ChronicleName::Widowed),1);world.queue.clear();world.validate_invariants().unwrap();
    }
    #[test]
    fn packed_affair_denial_share_changes_the_listeners_remaining_confidence() {
        for share in [0,250,500,1000] {
            let mut world=fixture();
            std::sync::Arc::make_mut(&mut world.content).world_physics.affair_denial_confidence_share=share;
            marry(&mut world,A,B);episode(&mut world,A,C,2);
            world.tell_affair(C,B,A,C,true).unwrap();world.accuse_affair(B,A,C).unwrap();
            assert_eq!(world.players[B.index()].romance.evidence.iter().find(|belief|belief.accused==A&&belief.lover==C).unwrap().confidence,Permille::ONE);
            world.answer_accusation(A,B,C,false).unwrap();
            let answered=world.players[B.index()].romance.evidence.iter().find(|belief|belief.accused==A&&belief.lover==C).unwrap();
            assert_eq!(answered.confidence.get(),share);
            assert!(answered.answered&&answered.claim,"a denial changes confidence while preserving the held allegation");
        }
    }

    #[test]
    fn mentioned_people_do_not_hear_private_disclosures_and_answers() {
        let mut world=fixture();marry(&mut world,A,B);episode(&mut world,A,C,2);
        let before=world.journal(A);world.tell_affair(C,B,A,C,true).unwrap();assert_eq!(world.journal(A),before);
        world.accuse_affair(B,A,C).unwrap();let lover_journal=world.journal(C);world.answer_accusation(A,B,C,false).unwrap();assert_eq!(world.journal(C),lover_journal);
    }
    #[test]
    fn deadline_completion_and_run_end_preserve_a_living_standing_bond() {
        let mut world=fixture();marry(&mut world,A,B);
        let at=LocationId(0);let invitation=Proposal::Intimacy {at,window:Window {start:world.time,end:world.time.plus_minutes(30)}};
        world.propose(A,B,invitation,None).unwrap();let message=*world.players[B.index()].standing.inbox.last().unwrap();let promise=world.standing.messages[message.index()].commitment;
        world.reply(B,message,true).unwrap();world.start_romantic(B,promise).unwrap();world.time=world.time.plus_minutes(30);world.deadline(promise);
        assert_eq!(count(&world,a2_content::runtime::ChronicleName::IntimacyShared),1);assert!(world.players[A.index()].romance.episode.is_none());
        let (_,message)=invite(&mut world,A,B,2);world.reply(B,message,true).unwrap();world.finish(EndReason::Stalled);
        assert_eq!(world.spouse(A),Some(B));assert_eq!(world.marriages[0].ended,None);assert!(world.players.iter().all(|person|person.romance.episode.is_none()));world.validate_invariants().unwrap();
    }
    #[test]
    fn emotional_withdrawal_interrupts_both_consents_and_state_sizes_are_accounted() {
        let mut world=fixture();let (promise,message)=invite(&mut world,A,B,2);world.reply(B,message,true).unwrap();world.start_romantic(A,promise).unwrap();world.time=world.time.plus_minutes(10);
        let cause=world.record(Receipt::Conversation {speaker:A,partner:B},LocationId(0));
        let outcome=a2_content::NerveEntryDef {persistent:false,fight:None,id:NerveEntryId(0),name:"collapse".into(),title:"Collapse".into(),level:1,held:false,weight:1,need:a2_content::NerveNeed::Any,effect:a2_content::NerveEffect::Collapse,mark:TraitId(0),amount:1,days:1,relation:None,leans:Vec::new()};
        world.nerve_outcome(B,&outcome,cause);assert!(world.players.iter().all(|person|person.romance.episode.is_none()));assert!(world.players.iter().all(|person|person.activity.is_none()));assert_eq!(count(&world,a2_content::runtime::ChronicleName::IntimacyShared),0);
        println!("romance_inline_bytes={} marriage_bytes={} courtship_bytes={} evidence_bytes={}",std::mem::size_of::<Romance>(),std::mem::size_of::<MarriageStatus>(),std::mem::size_of::<CourtshipStatus>(),std::mem::size_of::<AffairBelief>());
        world.queue.clear();world.validate_invariants().unwrap();
    }
    #[test]
    fn an_unaccepted_invitation_does_not_own_or_interrupt_an_unrelated_episode() {
        let mut world=fixture();let (promise,_)=invite(&mut world,A,B,0);
        assert_eq!(world.apply(B,Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}}).action_failure,None);
        let activity=world.players[B.index()].activity.clone();let generation=world.players[B.index()].wake_gen;
        world.withdraw(A,promise).unwrap();assert_eq!(world.players[B.index()].activity,activity);assert_eq!(world.players[B.index()].wake_gen,generation);
        let (promise,_)=invite(&mut world,A,C,0);world.players[A.index()].body.hp=0;world.die(A,LocationId(0),&[],&[],&[],DeathCause::Unknown);
        assert!(world.players[C.index()].standing.inbox.is_empty());assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").phase,CPhase::Closed);
    }
    #[test]
    fn a_reserved_pair_cannot_join_another_party_as_leader_or_member() {
        for started in [false,true] {let mut world=fixture();let (promise,message)=invite(&mut world,A,B,0);world.reply(B,message,true).unwrap();if started {world.start_romantic(A,promise).unwrap();}
            assert_eq!(world.join_party(A,PlayerId(3)),Err(Failure::TargetUnavailable));
            assert_eq!(world.join_party(PlayerId(3),B),Err(Failure::TargetUnavailable));
            assert_eq!(world.players[A.index()].romance.episode,Some(promise));assert!(world.players.iter().all(|person|person.party.is_none()));
        }
        let mut world=fixture();world.join_party(PlayerId(3),C).unwrap();world.apply(PlayerId(3),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});world.join_party(PlayerId(3),B).unwrap();
        assert_eq!(world.propose(A,B,proposal(&world,0),None),Err(Failure::TargetUnavailable));
    }
    #[test]
    fn a_spouse_who_has_departed_cannot_observe_a_public_date() {
        let mut world=fixture();marry(&mut world,A,B);std::sync::Arc::make_mut(&mut world.content).edges[0].minutes=60;
        assert_eq!(world.apply(B,Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}}).action_failure,None);
        episode(&mut world,A,C,0);assert!(world.players[B.index()].romance.evidence.is_empty());
    }
    #[test]
    fn shared_verbs_have_identical_native_and_external_rules() {
        let mut native=fixture();let mut external=native.clone();for person in &mut native.players {person.controller=Controller::Heuristic;}
        for world in [&mut native,&mut external] {episode(world,A,B,0);episode(world,A,B,1);episode(world,A,B,2);}
        for person in &mut native.players {person.controller=external.players[person.id.index()].controller;}
        assert_eq!(native.snapshot(),external.snapshot());
    }
}
