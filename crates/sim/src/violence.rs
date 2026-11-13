//! Agreed contests and exceptional violence, with the engine behind one bridge.
use a2_base::{ids::*,Permille,SimTime};
use a2_base::fixed::mul_div;
use a2_content::runtime::{FactName,TraitName,RelRuleName};
use a2_protocol::{AttackSituation,DuelTerms,Failure,Mark,Proposal,Reason,ReasonRef,Window};
use serde::{Serialize,Deserialize};
use crate::{World,receipt::Receipt,state::{Belief,FactKey,Source,CPhase,Duty,Obligation,OStatus}};

#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub enum ViolenceKind {Duel {promise:CommitmentId,terms:DuelTerms,public:bool},Attack {attacker:PlayerId,situation:AttackSituation,exempt:bool}}
// Guild identities follow the battle's sorted pair and survive deaths or
// membership changes while an external controller supplies retained choices.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct PendingViolence {pub battle:crate::bridge::players::PlayerBattle,pub groups:[Option<GroupId>;2],pub kind:ViolenceKind,pub witnesses:Vec<PlayerId>,pub event_start:u32}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct ViolenceRecord {pub episode:EpisodeId,pub killers:[Option<PlayerId>;2],pub fight:FightId,pub time:SimTime,pub pair:[PlayerId;2],pub kind:ViolenceKind,pub winner:Option<PlayerId>,pub dead:[bool;2],pub harmed:[bool;2],pub witnesses:Vec<PlayerId>,pub event:EventId}
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct ViolenceState {pub fights:Vec<ViolenceRecord>,pub pending:Option<PendingViolence>,pub guilt:Vec<PlayerId>,pub strikes:Vec<(PlayerId,PlayerId,EventId)>,#[serde(skip)] resolving:bool}

impl World {
    pub(crate) fn violence_innate(&self,person:PlayerId,kind:TraitName)->bool {self.content.runtime.trait_kind(kind).is_some_and(|kind|self.players[person.index()].sheet.level(kind)>0)}

    pub(crate) fn propose_duel(&mut self,person:PlayerId,to:PlayerId,terms:DuelTerms,public:bool,at:LocationId,window:&Window,via:Option<StoryletId>)->Result<(),Failure> {
        if person==to||at.index()>=self.content.locations.len()||window.start<self.time||window.end<=self.time||window.start>=window.end {return Err(Failure::InvalidParams);}
        if !self.social_can_talk(person,to)||self.battle.bridge.is_none() {return Err(Failure::TargetUnavailable);}
        let obligation=|who|Obligation {who,duty:Duty::BePresent,status:OStatus::Pending};
        self.commit_proposal(person,to,Proposal::Duel {terms,public,at,window:window.clone()},(window.clone(),Some(at),vec![obligation(person),obligation(to)]),via)
    }

    pub(crate) fn refused_duel(&mut self,id:CommitmentId) {
        let commitment=&self.standing.commitments.get(id.index()).expect("commitment ID is valid");
        let Proposal::Duel {public:true,terms:duel_terms,..}=commitment.proposal else {return;};
        let (challenger,refuser,terms)=(commitment.created_by,commitment.recipient,duel_terms.value());
        // Refusal judges the strength the recipient has seen, rather than hidden builds.
        let view=self.observe_view_minding(refuser,self.players[refuser.index()].mind.status());
        let Some(other)=view.here.players.iter().find(|person|person.player==challenger) else {return;};
        if mul_div(i64::from(other.level),1000,i64::from(view.me.level.max(1)))>i64::from(self.content.violence.equal_strength) {return;}
        let evidence=self.duel_answer_evidence(refuser,challenger,duel_terms);
        self.record_with_evidence(Receipt::DuelRefused {refuser,challenger,terms,promise:id},self.players[refuser.index()].body.location,evidence,None);
    }

    pub(crate) fn settle_duel(&mut self,id:CommitmentId) {
        if self.violence.pending.is_some()||self.violence.resolving {return;}
        if self.live_encounters&&self.standing.commitments.get(id.index()).is_some_and(|commitment|[commitment.created_by,commitment.recipient].iter().any(|player|self.encounter_for(*player).is_some())) {return;}
        let commitment=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        let Proposal::Duel {terms,public,at,window}=commitment.proposal else {return;};
        if commitment.phase!=CPhase::Open||self.time<window.start||self.time>window.end {return;}
        let pair=[commitment.created_by,commitment.recipient];
        if pair.iter().any(|id|!self.players[id.index()].is_alive()||self.players[id.index()].body.location!=at||self.players[id.index()].activity.as_ref().is_some_and(|activity|matches!(activity.action,a2_protocol::Action::Travel {..}))) {return;}
        let witnesses=self.player_fight_witnesses(pair,public);
        if self.live_encounters {for person in pair {self.interrupt_activity_for_live_combat(person);}}
        let battle=self.player_battle(pair[0],pair[1],Some(terms));
        let groups=battle.pair.map(|person|self.players[person.index()].group.map(|member|member.group));
        let pending=PendingViolence {battle,groups,kind:ViolenceKind::Duel {promise:id,terms,public},witnesses,event_start:u32::try_from(self.chronicle.len()).expect("events fit")};
        if self.live_encounters {self.live_admit_player_violence(pending).expect("validated player fight admission");}
        else {self.violence.pending=Some(pending);self.resume_player_violence();}
    }

    pub(crate) fn attack_player(&mut self,attacker:PlayerId,target:PlayerId,situation:AttackSituation)->Result<(),Failure> {
        let Some(victim)=self.players.get(target.index()) else {return Err(Failure::TargetUnavailable);};
        let person=&self.players[attacker.index()];
        if attacker==target||!person.is_alive()||!victim.is_alive()||person.body.location!=victim.body.location {return Err(Failure::TargetUnavailable);}
        if self.content.locations[person.body.location.index()].safe {return Err(Failure::NotAllowedHere);}
        if self.violence.pending.is_some()||self.violence.resolving||self.encounter_for(attacker).is_some()||self.encounter_for(target).is_some()||[person,victim].iter().any(|player|player.activity.as_ref().is_some_and(|activity|matches!(activity.action,a2_protocol::Action::Travel {..}|a2_protocol::Action::Hunt {..}|a2_protocol::Action::Explore|a2_protocol::Action::FightBoss))) {return Err(Failure::TargetUnavailable);}
        if !self.attack_situation_held(attacker,target,situation) {return Err(Failure::InvalidParams);}
        if self.battle.bridge.is_none() {return Err(Failure::NotAllowedHere);}
        let exempt=match situation {AttackSituation::Defense=>self.defense_truth(attacker,target)||self.caught_thief(attacker,target),AttackSituation::Bounty=>self.marked_bounty(target),_=>false};
        if situation==AttackSituation::Evil {self.note_crime_attempt(attacker);}
        let witnesses=self.player_fight_witnesses([attacker,target],true);
        if self.live_encounters {for person in [attacker,target] {self.interrupt_activity_for_live_combat(person);}}
        let battle=self.player_battle(attacker,target,None);
        let groups=battle.pair.map(|person|self.players[person.index()].group.map(|member|member.group));
        let pending=PendingViolence {battle,groups,kind:ViolenceKind::Attack {attacker,situation,exempt},witnesses,event_start:u32::try_from(self.chronicle.len()).expect("events fit")};
        if self.live_encounters {self.live_admit_player_violence(pending).expect("validated player fight admission");}
        else {self.violence.pending=Some(pending);self.resume_player_violence();}Ok(())
    }

    fn player_fight_witnesses(&self,pair:[PlayerId;2],public:bool)->Vec<PlayerId> {
        let here=self.players[pair[0].index()].body.location;
        let mut witnesses=pair.to_vec();
        if public {witnesses.extend(self.players_at(here).iter().map(|present|&self.players[present.index()]).filter(|person|person.is_alive()&&person.body.location==here&&!person.activity.as_ref().is_some_and(|activity|matches!(activity.action,a2_protocol::Action::Travel {..}))).map(|person|person.id));}
        else {
            for participant in pair {witnesses.extend(self.group_members(participant).into_iter().filter(|member|self.players[member.index()].is_alive()&&self.players[member.index()].body.location==here));}
        }
        witnesses.sort();witnesses.dedup();witnesses
    }

    fn holds_violence_fact(&self,person:PlayerId,kind:FactName,victim:PlayerId,attacker:PlayerId,days:Option<u16>)->bool {
        let Some(kind)=self.content.runtime.fact(kind) else {return false;};
        self.players[person.index()].beliefs.iter().any(|belief|belief.key==FactKey {kind,a:victim.0,b:attacker.0}&&belief.value!=0&&days.is_none_or(|days|self.time.day().saturating_sub(belief.learned.day())<=u32::from(days)))
    }
    fn defends_against(&self,person:PlayerId,target:PlayerId)->bool {
        let Some(kind)=self.content.runtime.fact(FactName::PlayerAttacked) else {return false;};
        self.players[person.index()].relations.iter().filter(|tie|tie.friend).map(|tie|tie.to).chain([person]).any(|victim|self.players[person.index()].beliefs.iter().any(|belief|belief.key==FactKey {kind,a:victim.0,b:target.0}&&belief.value!=0&&belief.learned==self.time))
    }
    // A held accusation admits the decision; only an actual blow grants immunity.
    fn defense_truth(&self,person:PlayerId,target:PlayerId)->bool {
        self.violence.fights.iter().rev().take_while(|fight|fight.time==self.time).any(|fight| {
            if !matches!(fight.kind,ViolenceKind::Attack {attacker,..} if attacker==target) {return false;}
            let victim=fight.pair.iter().copied().find(|victim|*victim!=target).expect("an attack has a victim");
            let slot=usize::from(victim!=fight.pair[0]);
            fight.harmed[slot]&&(victim==person||self.players[person.index()].relations.iter().any(|tie|tie.to==victim&&tie.friend))
        })
    }
    fn attack_situation_held(&self,person:PlayerId,target:PlayerId,situation:AttackSituation)->bool {
        let player=&self.players[person.index()];
        match situation {
            AttackSituation::Evil=>self.violence_innate(person,TraitName::Evil),
            AttackSituation::Defense=>self.defends_against(person,target)||self.caught_thief(person,target),
            AttackSituation::Vengeance=>player.relations.iter().filter(|tie|tie.friend&&tie.dead).any(|tie|self.holds_violence_fact(person,FactName::PlayerKilled,tie.to,target,Some(self.content.violence.vengeance_days))),
            AttackSituation::Witness=>self.witness_threat_allowed(person,target),
            AttackSituation::Desperation=>player.wallet==0&&self.nerve_level(person)>=4&&self.players[target.index()].wallet>0&&self.players[target.index()].body.level<player.body.level,
            AttackSituation::Order=>self.blood_order(person,target),
            AttackSituation::Break=>self.violence.strikes.iter().any(|&(breaker,victim,_)|breaker==person&&victim==target),
            AttackSituation::Bounty=>self.marked_bounty(target)&&self.content.runtime.fact(FactName::Bounty).is_some_and(|kind|player.beliefs.iter().any(|belief|belief.key.kind==kind&&belief.key.a==target.0&&belief.value>0)),
        }
    }

    // Freeze the holder's reasons before this fight teaches any new harm claim.
    fn violence_evidence(&self,person:PlayerId,target:PlayerId,situation:AttackSituation)->Vec<Reason> {
        let kind=match situation {AttackSituation::Defense=>Some(FactName::PlayerAttacked),AttackSituation::Vengeance=>Some(FactName::PlayerKilled),AttackSituation::Bounty=>Some(FactName::Bounty),_=>None}.and_then(|kind|self.content.runtime.fact(kind));
        if let Some(kind)=kind {
            if let Some(held)=self.players[person.index()].beliefs.iter().find(|belief|belief.key.kind==kind&&belief.value>0&&match situation {AttackSituation::Bounty=>belief.key.a==target.0,_=>belief.key.b==target.0}) {
                let mut reasons=vec![Reason {reference:ReasonRef::Belief(held.key.into()),weight:1000}];
                if let Some(event)=held.learned_event {reasons.push(Reason {reference:ReasonRef::Event(event),weight:1000});}
                return reasons;
            }
        }
        if situation==AttackSituation::Defense {
            if let Some(crime)=self.crimes.ledger.iter().rev().find(|crime|crime.thief==target&&crime.witnesses.contains(&person)&&self.chronicle[crime.event.index()].time==self.time) {return vec![Reason {reference:ReasonRef::Event(crime.event),weight:1000}];}
        }
        match situation {
            AttackSituation::Evil=>self.content.runtime.trait_kind(TraitName::Evil).into_iter().map(|kind|Reason {reference:ReasonRef::Trait(kind),weight:1000}).collect(),
            AttackSituation::Break=>self.violence.strikes.iter().find(|&&(actor,victim,_)|actor==person&&victim==target).map(|&(_,_,event)|vec![Reason {reference:ReasonRef::Event(event),weight:1000}]).unwrap_or_default(),
            AttackSituation::Witness=>self.standing.commitments.iter().rev().find(|promise|promise.created_by==person&&promise.recipient==target&&promise.phase==CPhase::Refused&&matches!(promise.proposal,Proposal::Bribe {purpose:a2_protocol::BribePurpose::Silence {..},..})).map(|promise|vec![Reason {reference:ReasonRef::Commitment(promise.id),weight:1000}]).unwrap_or_default(),
            _=>Vec::new(),
        }
    }

    pub(crate) fn can_nerve_strike(&self,person:PlayerId)->bool {self.nerve_strike_target(person).is_some()}
    fn nerve_strike_target(&self,person:PlayerId)->Option<PlayerId> {
        let location=self.players[person.index()].body.location;
        let unavailable=|player:&crate::state::Player|player.activity.as_ref().is_some_and(|activity|matches!(activity.action,a2_protocol::Action::Travel {..}|a2_protocol::Action::Hunt {..}|a2_protocol::Action::Explore|a2_protocol::Action::FightBoss));
        if self.content.locations[location.index()].safe||unavailable(&self.players[person.index()])||self.violence.pending.is_some()||self.violence.resolving||self.encounter_for(person).is_some()||self.battle.bridge.is_none() {return None;}
        self.players[person.index()].relations.iter().filter(|tie|tie.affinity.get()<0).map(|tie|tie.to).find(|target|self.players[target.index()].is_alive()&&self.players[target.index()].body.location==location&&self.encounter_for(*target).is_none()&&!unavailable(&self.players[target.index()]))
    }

    pub(crate) fn resume_player_violence(&mut self) {
        let Some(pending)=self.violence.pending.take() else {return;};
        // Carryover and its nerve tests settle one fight together. A break may
        // authorize another strike only after both bodies and receipts are final.
        assert!(!self.violence.resolving,"player fights settle without recursive violence");self.violence.resolving=true;
        let mark=match pending.kind {ViolenceKind::Attack {attacker,exempt,..}=>Some((attacker,exempt)),_=>None};
        let Some(fight)=self.resolve_player_battle(&pending.battle,mark,&pending.witnesses) else {self.violence.pending=Some(pending);self.violence.resolving=false;return;};
        self.finish_player_violence(pending,fight);
    }

    /// The criminal mark follows actual retained impacts and their original authorized source.
    pub(crate) fn publish_player_violence(&mut self,pending:&PendingViolence,state:&a2_battle::state::State) {
        let ViolenceKind::Attack {attacker,exempt:false,..}=pending.kind else {return;};
        let pair=pending.battle.pair;
        let victim=state.actors.iter().find(|actor|pair[actor.id.index()]!=attacker).expect("player attack has a victim");
        if state.deaths.iter().any(|death|death.target==victim.id&&death.origin.is_some_and(|origin|pending.battle.origins[origin.index()].source==crate::bridge::WorldDamageSource::Player(attacker)&&pending.battle.origins[origin.index()].episode==pending.battle.episode&&pending.battle.origins[origin.index()].index==0)) {self.mark_criminal(attacker,Mark::Red);}
        else if state.impacts.iter().any(|impact|impact.target==victim.id&&impact.vitality>0&&pair[impact.attacker.index()]==attacker) {self.mark_criminal(attacker,Mark::Orange);}
    }

    pub(crate) fn begin_player_violence_settlement(&mut self) {self.violence.resolving=true;}

    pub(crate) fn finish_player_violence(&mut self,pending:PendingViolence,fight:crate::bridge::players::PlayerFight) {self.finish_player_violence_at(pending,fight,self.time.into());}

    pub(crate) fn finish_player_violence_at(&mut self,pending:PendingViolence,fight:crate::bridge::players::PlayerFight,instant:a2_base::SimInstant) {
        self.violence.resolving=true;
        let event_start=usize::try_from(pending.event_start).expect("event index fits");
        let location=pending.battle.location;
        let event=match pending.kind {
            ViolenceKind::Duel {promise,terms,public}=> {
                let commitment=self.standing.commitments.get(promise.index()).expect("commitment ID is valid").clone();
                let (challenger,opponent)=(commitment.created_by,commitment.recipient);
                let event=self.record(Receipt::Duel {challenger,opponent,winner:fight.winner,terms:terms.value(),public:i32::from(public),promise},location);
                if self.content.runtime.rel_rule(RelRuleName::DuelFought).is_some() {
                    for (who,other) in [(challenger,opponent),(opponent,challenger)] {if self.players[who.index()].is_alive() {self.relation_effect(who,other,RelRuleName::DuelFought,event,Some(promise));}}
                }
                if let Some(winner)=fight.winner {
                    let loser=fight.pair.iter().copied().find(|player|*player!=winner).expect("duel loser");
                    self.duel_deed(event,winner,loser,terms,public,&pending.witnesses);
                    let righteous=self.players[loser.index()].renown.mark!=Mark::Clear||self.players[loser.index()].renown.karma<self.content.violence.kill_ceiling;
                    if righteous {self.players[winner.index()].renown.karma=self.players[winner.index()].renown.karma.saturating_add(self.content.violence.righteousness_karma).min(self.players[winner.index()].renown.ceiling);}
                    let loser_slot=usize::from(loser!=fight.pair[0]);if fight.dead[loser_slot]&&fight.killers[loser_slot]==Some(winner)&&fight.death_origins[loser_slot].is_some_and(|origin|origin.episode==pending.battle.episode&&origin.index==0) {self.killing_cost(winner,loser,event,true,righteous,&pending.witnesses);}
                    if loser==challenger&&public {self.record(Receipt::DuelLost {challenger,opponent,promise},location);}
                }
                for index in 0..commitment.obligations.len() {self.terminal_obligation(promise,index,OStatus::Met);}
                event
            },
            ViolenceKind::Attack {attacker,situation,exempt}=> {
                let target=fight.pair.iter().copied().find(|player|*player!=attacker).expect("attack victim");
                let evidence=self.violence_evidence(attacker,target,situation);
                let event=self.record_with_evidence(Receipt::AttackedPlayer {attacker,victim:target,situation:situation.value()},location,evidence,None);
                self.teach_player_harm(event,FactName::PlayerAttacked,target,attacker,&pending.witnesses);
                let target_slot=usize::from(target!=fight.pair[0]);
                if fight.harmed[target_slot] {
                    self.guild_assaulted(attacker,target,pending.groups[target_slot],pending.groups[1-target_slot],event,&pending.witnesses);
                    if !exempt {self.mark_criminal(attacker,Mark::Orange);}
                    self.harm_strain(attacker,self.content.violence.harm_strain,event);
                }
                for (slot,&victim) in fight.pair.iter().enumerate() {if fight.dead[slot] {
                    let Some(killer)=fight.killers[slot].filter(|killer|fight.pair.contains(killer)&&fight.death_origins[slot].is_some_and(|origin|origin.episode==pending.battle.episode&&origin.index==0)) else {continue;};
                    let kill_situation=if killer==attacker {situation} else {AttackSituation::Defense};
                    let kill=self.record_with_causes(Receipt::KilledPlayer {killer,victim,situation:kill_situation.value()},location,Some(Vec::new()),vec![Reason {reference:ReasonRef::Event(event),weight:1000}],None);
                    let protected=killer!=attacker||exempt;
                    if !protected {self.mark_criminal(killer,Mark::Red);}
                    self.killing_cost(killer,victim,kill,false,protected,&pending.witnesses);
                    self.collect_bounty(killer,victim,fight.id,kill);
                }}
                self.violence.strikes.retain(|&(breaker,victim,_)|breaker!=attacker||victim!=target);
                event
            },
        };
        if let Some(record)=self.fights.iter_mut().find(|record|record.id==fight.id) {let pair=fight.pair;record.events=self.chronicle.range(event_start..).filter(|event|event.location==location&&event.actors.iter().any(|id|pair.contains(id))).map(|event|event.id).collect();record.significance=record.significance.max(u32::from(self.content.chronicle_kinds[self.chronicle[event.index()].kind.index()].significance));}
        self.violence.fights.push(ViolenceRecord {episode:pending.battle.episode,killers:fight.killers,fight:fight.id,time:self.time,pair:fight.pair,kind:pending.kind,winner:fight.winner,dead:fight.dead,harmed:fight.harmed,witnesses:pending.witnesses,event});
        self.violence.resolving=false;
        for person in fight.pair {if self.players[person.index()].is_alive()&&self.players[person.index()].activity.is_none() {let generation=self.players[person.index()].wake_gen;self.schedule(instant.minute.plus_minutes(u32::from(instant.subminute_millis>0)),crate::state::EventKind::Wake {player:person,generation});}}
    }

    /// A carried wound keeps the authorization and witnesses of the attack that made it.
    /// Current bystanders learn its source only if they also witnessed that original harm.
    pub(crate) fn delayed_player_killing(&mut self,victim:PlayerId,origin:crate::bridge::WoundOrigin,death:EventId,witnesses:&[PlayerId]) {
        let crate::bridge::WorldDamageSource::Player(killer)=origin.source else {return;};
        if killer==victim {return;}
        let Some(original)=self.violence.fights.iter().find(|fight|fight.episode==origin.episode&&origin.index==0&&fight.pair.contains(&victim)&&fight.pair.contains(&killer)).cloned() else {return;};
        let seen:Vec<_>=witnesses.iter().copied().filter(|witness|original.witnesses.contains(witness)).collect();
        match original.kind {
            ViolenceKind::Attack {attacker,situation,exempt}=>{
                let situation=if killer==attacker {situation}else{AttackSituation::Defense};
                let protected=killer!=attacker||exempt;
                let location=self.players[victim.index()].body.location;
                let event=self.record_with_causes(Receipt::KilledPlayer {killer,victim,situation:situation.value()},location,Some(Vec::new()),vec![Reason {reference:ReasonRef::Event(original.event),weight:1000},Reason {reference:ReasonRef::Event(death),weight:1000}],None);
                if !protected {self.mark_criminal(killer,Mark::Red);}
                self.killing_cost(killer,victim,event,false,protected,&seen);
                self.collect_bounty(killer,victim,original.fight,event);
            }
            ViolenceKind::Duel {..}=>{
                let righteous=self.players[victim.index()].renown.mark!=Mark::Clear||self.players[victim.index()].renown.karma<self.content.violence.kill_ceiling;
                self.killing_cost(killer,victim,death,true,righteous,&seen);
            }
        }
    }

    fn teach_player_harm(&mut self,event:EventId,kind:FactName,victim:PlayerId,attacker:PlayerId,witnesses:&[PlayerId]) {
        let Some(kind)=self.content.runtime.fact(kind) else {return;};
        for &witness in witnesses {if self.players[witness.index()].is_alive() {self.learn_with_causes(witness,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:victim.0,b:attacker.0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event]);}}
    }

    pub(crate) fn harm_strain(&mut self,person:PlayerId,amount:u16,event:EventId) {
        if self.violence_innate(person,TraitName::Evil) {return;}
        let amount=if self.nerve_mark(person,a2_content::NerveEffect::Cold) {u16::try_from(mul_div(i64::from(amount),i64::from(self.content.violence.callous_strain),1000)).expect("strain share fits")} else {amount};
        let cause=self.cause_named("having-done-harm").expect("player harm has a stress cause");self.strain_by_caused(person,cause,i64::from(amount),Some(event));
    }

    fn killing_cost(&mut self,killer:PlayerId,victim:PlayerId,event:EventId,duel:bool,righteous:bool,witnesses:&[PlayerId]) {
        let ceiling=self.content.violence.kill_ceiling;let karma=&mut self.players[killer.index()].renown;
        karma.ceiling=karma.ceiling.min(ceiling);karma.karma=karma.karma.min(karma.ceiling);
        if witnesses.iter().all(|witness|*witness==killer||*witness==victim) {karma.karma=karma.karma.saturating_add(self.content.violence.unseen_kill_karma).max(-self.content.renown.karma_limit);}
        if duel&&!righteous {karma.karma=karma.karma.saturating_add(self.content.violence.duel_kill_karma).max(-self.content.renown.karma_limit);}
        self.teach_player_harm(event,FactName::PlayerKilled,victim,killer,witnesses);
        for &witness in witnesses {if self.players[witness.index()].is_alive()&&witness!=killer {
            self.learn_death(witness,victim);
            let cause=self.content.stress_cause(a2_content::stats::StressCauseName::SawDeath).expect("seeing a death has a stress cause");
            self.strain_by_caused(witness,cause,i64::from(self.content.leisure.strain_of(cause)),Some(event));
            if self.players[witness.index()].relations.iter().any(|tie|tie.to==victim&&tie.friend) {self.relation_effect(witness,killer,RelRuleName::KilledFriend,event,None);self.witness_incidents(event,&[witness]);}
        }}
        if self.violence_innate(killer,TraitName::Evil) {self.ease_nerve_from(killer,self.content.violence.evil_kill_ease,self.cause_named("having-done-harm"));}
        else {let strain=if righteous {self.content.violence.righteous_kill_strain} else if duel {self.content.violence.duel_kill_strain} else {self.content.violence.kill_strain};self.harm_strain(killer,strain,event);if strain>0 {if let Err(at)=self.violence.guilt.binary_search(&killer) {self.violence.guilt.insert(at,killer);}}}
    }

    fn duel_deed(&mut self,event:EventId,winner:PlayerId,loser:PlayerId,terms:DuelTerms,public:bool,witnesses:&[PlayerId]) {
        let Some(deed)=self.content.deeds.iter().find(|deed|deed.name=="duel-won").map(|deed|deed.id) else {return;};
        let Some(kind)=self.content.runtime.fact(FactName::Deed) else {return;};
        let opponent=self.held_name_besides(winner,loser,deed).weight;
        let size=i32::try_from(1+u32::from(public)+u32::from(terms==DuelTerms::Death)+u32::try_from(mul_div(i64::from(opponent),1,i64::from(self.content.violence.duel_fame_divisor))).expect("opponent fame share fits")).expect("duel worth fits");
        let counts=&mut self.players[winner.index()].renown.deeds;if counts.is_empty() {counts.resize(self.content.deeds.len(),0);}
        counts[deed.index()]=counts[deed.index()].checked_add(u32::try_from(size).expect("duel worth nonnegative")).expect("duel deed count fits");
        let count=i32::try_from(counts[deed.index()]).expect("duel deed count fits");
        let floor=self.content.runtime.floor_of(self.players[winner.index()].body.location);
        if floor!=0&&witnesses.iter().any(|witness|*witness!=winner&&self.players[witness.index()].is_alive()) {let floors=&mut self.players[winner.index()].renown.named_floors;if let Err(at)=floors.binary_search(&floor) {floors.insert(at,floor);}}
        let key=FactKey {kind,a:winner.0,b:u32::from(deed.0)};
        self.witness_guild_deed_to(event,winner,deed,u32::try_from(size).expect("duel worth is nonnegative"),witnesses);
        for &witness in witnesses {if self.players[witness.index()].is_alive() {self.learn_with_causes(witness,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:count,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[event]);}}
    }

    pub(crate) fn violence_holds_stress(&self,person:PlayerId)->bool {self.violence.guilt.binary_search(&person).is_ok()}
    pub(crate) fn validate_violence(&self)->Result<(),String> {self.validate_violence_with_len(self.chronicle.len())}
    pub(crate) fn validate_violence_with_len(&self,chronicle_len:usize)->Result<(),String> {
        let mut episodes:Vec<_>=self.violence.fights.iter().map(|fight|fight.episode).collect();episodes.sort();
        if episodes.windows(2).any(|pair|pair[0]==pair[1]) {return Err("duplicate player violence episode".into());}
        if self.violence.fights.windows(2).any(|pair|pair[0].fight>=pair[1].fight)||self.violence.guilt.windows(2).any(|pair|pair[0]>=pair[1]) {return Err("player violence history or guilt ordering violated".into());}
        for fight in &self.violence.fights {if fight.pair[0]>=fight.pair[1]||fight.time>self.time||fight.episode.0>=self.next_episode||fight.fight.0>=self.fight_count||fight.event.index()>=chronicle_len||fight.pair.iter().any(|person|person.index()>=self.players.len())||fight.witnesses.windows(2).any(|pair|pair[0]>=pair[1])||fight.witnesses.iter().any(|person|person.index()>=self.players.len())||fight.killers.iter().enumerate().any(|(slot,killer)|killer.is_some()&&!fight.dead[slot]||killer.is_some_and(|killer|killer.index()>=self.players.len())) {return Err("player violence identity violated".into());}}
        if let Some(pending)=&self.violence.pending {if pending.battle.pair[0]>=pending.battle.pair[1]||pending.battle.pair.iter().any(|person|person.index()>=self.players.len()||!self.players[person.index()].is_alive())||!self.pending_battle.as_ref().is_some_and(|battle|battle.episode==pending.battle.episode&&battle.party==pending.battle.pair) {return Err("pending player fight is inconsistent".into());}}
        Ok(())
    }
}

#[cfg(test)] mod tests;
