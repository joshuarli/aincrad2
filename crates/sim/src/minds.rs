//! What each person takes the people they know to know, and how those people have answered them.
//! Both live on the relationship and are written here and nowhere else. The only reading here is
//! `presumes`, which hands a decision the holder's own entry for one person and nothing of the
//! other's truth.
use a2_base::ids::PlayerId;
use a2_model::minds::presume;
use a2_model::state::{tie,FactKey};
use a2_protocol::{Answer,FactRef,IncidentRef,Presumed,PresumedWhat,Proposal};
use crate::World;

/// Whether the holder has a recorded answer from this person in any class.
#[cfg(test)]
pub(crate) fn answered(tie:&a2_model::state::Relationship)->bool {
    a2_protocol::ProposalClass::ALL.into_iter().any(|class|*tie.answers.of(class)!=a2_protocol::AnswerCount::default())
}

impl World {
    /// `from` said a fact to `to` as `value`: each takes the other to hold it so. Nothing is kept for
    /// a person the holder has no relationship with.
    pub(crate) fn presume_told_fact(&mut self,from:PlayerId,to:PlayerId,key:FactKey,value:i32) {
        self.presume_told(from,to,PresumedWhat::Fact {fact:FactRef::from(key),value});
    }
    /// `from` told `to` a particular act, as it was named in the telling.
    pub(crate) fn presume_told_incident(&mut self,from:PlayerId,to:PlayerId,incident:IncidentRef) {
        self.presume_told(from,to,PresumedWhat::Incident {incident});
    }
    pub(crate) fn presume_told(&mut self,from:PlayerId,to:PlayerId,what:PresumedWhat) {
        self.presume_of(from,to,what.clone(),false);self.presume_of(to,from,what,true);
    }
    /// `holder` takes `other` to hold `what` as of now, if they know them. What the other said they hold
    /// outweighs what the holder said to them, who may not have believed it: of the two at the same
    /// minute, it stands.
    pub(crate) fn presume_of(&mut self,holder:PlayerId,other:PlayerId,what:PresumedWhat,said_by_them:bool) {
        if self.delivers_later(holder) {self.defer_effect(crate::company_effects::Effect::Presume {holder,other,what,said_by_them});return;}
        let limit=usize::from(self.content.tuning.presumed_limit);
        if limit==0||holder==other {return;}
        let when=self.time;
        let edges=&mut self.players[holder.index()].relations;
        let Some(at)=tie(edges,other) else {return;};
        let ring=&mut edges[at].presumed;
        let key=what.key();
        if !said_by_them&&ring.iter().any(|held|held.key()==key&&held.when==when) {return;}
        presume(ring,Presumed {what,when},limit);
    }
    /// Each of these direct witnesses of one event, with the act as they hold it, takes the others it
    /// knows to hold it too: they saw it together, as one audience.
    pub(crate) fn presume_from_witnessing(&mut self,witnessed:&[(PlayerId,IncidentRef)]) {
        if self.content.tuning.presumed_limit==0||witnessed.len()<2 {return;}
        for (holder,held) in witnessed {
            let known:Vec<PlayerId>=witnessed.iter().map(|(other,_)|*other).filter(|other|other!=holder&&tie(&self.players[holder.index()].relations,*other).is_some()).collect();
            for other in known {self.presume_of(*holder,other,PresumedWhat::Incident {incident:held.clone()},false);}
        }
    }
    /// Whether `holder` takes `other` to hold `what`, as the holder's own entries have it. A fact counts
    /// only at the value it was last said or heard at; nothing the other has learned since is consulted.
    pub(crate) fn presumes(&self,holder:PlayerId,other:PlayerId,what:&PresumedWhat)->bool {
        let edges=&self.players[holder.index()].relations;
        let Some(at)=tie(edges,other) else {return false;};
        match what {
            PresumedWhat::Fact {fact,value}=>crate::agent::presumes_fact(&edges[at].presumed,fact,*value),
            PresumedWhat::Incident {incident}=>crate::agent::presumes_incident(&edges[at].presumed,incident),
        }
    }
    /// What `proposer` expects `to` to answer to `proposal`, per mille, from the answers on record
    /// in its class: none where they have none, or no relationship with them.
    pub(crate) fn expected_answer(&self,proposer:PlayerId,to:PlayerId,proposal:&Proposal)->Option<i32> {
        let edges=&self.players[proposer.index()].relations;
        let at=tie(edges,to)?;
        edges[at].answers.expected(proposal.class(),self.content.tuning.answer_prior)
    }
    /// How `answerer` came out to `proposer`, as the proposer saw it, counted against the class of the
    /// proposal. A proposer who is gone saw nothing, and neither does one who has no relationship with the answerer.
    pub(crate) fn note_answer(&mut self,proposer:PlayerId,answerer:PlayerId,proposal:&Proposal,answer:Answer) {
        self.note_answer_class(proposer,answerer,proposal.class(),answer);
    }
    pub(crate) fn note_answer_class(&mut self,proposer:PlayerId,answerer:PlayerId,class:a2_protocol::ProposalClass,answer:Answer) {
        if self.is_outsider(proposer) {self.defer_effect(crate::company_effects::Effect::Answer {proposer,answerer,class,answer});return;}
        if proposer==answerer||!self.players[proposer.index()].is_alive() {return;}
        let edges=&mut self.players[proposer.index()].relations;
        let Some(at)=tie(edges,answerer) else {return;};
        edges[at].answers.note(class,answer);
    }
}

#[cfg(test)]
mod tests {
    use a2_base::ids::*;
    use a2_base::{Permille,SimTime};
    use a2_content::runtime::FactName;
    use a2_protocol::{Act,Action,FactRef,PresumedWhat,Proposal,Turn};
    use crate::receipt::Receipt;
    use crate::state::{Belief,FactKey,Source};
    use crate::World;

    fn directory()->std::path::PathBuf {std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")}
    fn content(people:u16,limit:Option<u16>)->a2_content::Content {
        let mut content=a2_cardinal::compile(&directory()).unwrap();content.population.count=people;content.population.cast=false;
        if let Some(limit)=limit {content.tuning.presumed_limit=limit;}
        content.resolve_runtime().unwrap();content
    }
    fn world_of(content:&a2_content::Content)->World {World::new(content,&a2_cardinal::battle::compile_battle(&directory()).unwrap(),71)}
    /// Eight people standing idle in one town, holding nothing of one another.
    fn town_world()->World {
        let mut world=world_of(&content(8,None));
        let town=world.content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Town).unwrap().id;
        for person in &mut world.players {person.body.location=town;person.beliefs.clear();person.activity=None;}
        world
    }
    fn danger(world:&World)->FactKey {FactKey {kind:world.content.runtime.fact(FactName::ZoneDanger).unwrap(),a:u32::from(world.content.locations.iter().find(|place|!place.safe).unwrap().id.0),b:0}}
    /// Three people with no relationship among them, in either direction.
    fn strangers(world:&World)->(PlayerId,PlayerId,PlayerId) {
        let apart=|a:PlayerId,b:PlayerId|a2_model::state::tie(&world.players[a.index()].relations,b).is_none()&&a2_model::state::tie(&world.players[b.index()].relations,a).is_none();
        let ids:Vec<PlayerId>=world.players.iter().map(|person|person.id).collect();
        for &a in &ids {for &b in ids.iter().filter(|b|**b>a) {for &c in ids.iter().filter(|c|**c>b) {if apart(a,b)&&apart(a,c)&&apart(b,c) {return (a,b,c);}}}}
        panic!("a world of eight has three people who do not know one another");
    }
    fn presumed_of(world:&World,holder:PlayerId,other:PlayerId)->Vec<a2_protocol::Presumed> {
        let edges=&world.players[holder.index()].relations;
        a2_model::state::tie(edges,other).map(|at|edges[at].presumed.clone()).unwrap_or_default()
    }

    #[test]
    fn a_telling_is_presumed_held_by_the_teller_and_the_told_once_they_know_each_other() {
        let mut world=town_world();let (teller,hearer,stranger)=strangers(&world);
        let key=danger(&world);
        world.players[teller.index()].beliefs=vec![Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:3,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false}];
        let report=world.apply(teller,Turn {acts:vec![Act::Tell {to:hearer,facts:vec![a2_protocol::Assertion {cite_source:true,fact:key.into(),value:None}],incidents:Vec::new(),via:None}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty(),"{:?}",report.act_failures);
        let expected=vec![a2_protocol::Presumed {what:PresumedWhat::Fact {fact:FactRef::from(key),value:3},when:world.time}];
        assert_eq!(presumed_of(&world,teller,hearer),expected,"the holder told them");
        assert_eq!(presumed_of(&world,hearer,teller),expected,"they told the holder");
        // Both views show it, and only on the relationship it is about.
        let seen=world.observe(teller);
        assert_eq!(seen.relationships.iter().find(|tie|tie.player==hearer).unwrap().presumed,expected);
        let borrowed=world.observe_view_minding(teller,world.players[teller.index()].mind.status());
        assert_eq!(borrowed.relationships.with(hearer).unwrap().presumed,&expected[..]);
        assert_eq!(borrowed.into_observation(),world.observe_state(teller));
        assert!(presumed_of(&world,stranger,teller).is_empty()&&world.players[stranger.index()].relations.iter().all(|tie|tie.to!=teller));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn company_presumptions_and_learning_reach_outsiders_only_on_delivery() {
        let mut world=town_world();
        let (actor,outsider)=(PlayerId(0),PlayerId(1));
        world.ensure_relationship(actor,outsider);world.ensure_relationship(outsider,actor);
        let key=danger(&world);
        let belief=Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:3,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false};
        let mut expected=world.clone();
        expected.presume_told_fact(actor,outsider,key,3);
        expected.learn(outsider,belief.clone());
        let before=world.players[outsider.index()].clone();
        let mut copy=world.company_copy_for(actor);
        copy.presume_told_fact(actor,outsider,key,3);
        copy.learn(outsider,belief);
        assert_eq!(copy.players[outsider.index()],before);
        assert_eq!(presumed_of(&copy,actor,outsider),presumed_of(&expected,actor,outsider));
        let effects=copy.finish_company_work();
        drop(copy);world.settle_copies();
        world.deliver_company_effects(*effects);
        assert_eq!(world.players[outsider.index()],expected.players[outsider.index()]);
        assert!(presumed_of(&world,actor,outsider).is_empty());
    }

    #[test]
    fn outsider_relationship_feedback_is_applied_only_when_delivered() {
        let mut world=town_world();
        let (actor,outsider)=(PlayerId(0),PlayerId(1));
        let rule=world.content.runtime.rel_rule(a2_content::runtime::RelRuleName::Conversation).unwrap();
        let event=world.record(Receipt::Conversation {speaker:actor,partner:outsider},world.players[0].body.location);
        let mut expected=world.clone();
        expected.relation_effect_id(outsider,actor,rule,event,None);
        let before=world.players[outsider.index()].clone();
        let mut copy=world.company_copy_for(actor);
        copy.relation_effect_id(outsider,actor,rule,event,None);
        assert_eq!(copy.players[outsider.index()],before);
        let effects=copy.finish_company_work();drop(copy);world.settle_copies();
        world.deliver_company_effects(*effects);
        assert_eq!(world.players[outsider.index()],expected.players[outsider.index()]);
    }

    #[test]
    fn nothing_is_presumed_of_a_person_there_is_no_relationship_with_and_zero_presumes_nothing() {
        let mut world=town_world();let key=danger(&world);let (holder,other,_)=strangers(&world);
        let before:Vec<_>=world.players.iter().map(|person|person.relations.clone()).collect();
        world.presume_told_fact(holder,other,key,2);
        assert_eq!(world.players.iter().map(|person|person.relations.clone()).collect::<Vec<_>>(),before,"no relationship is made to hold a presumption");
        world.ensure_relationship(holder,other);
        world.presume_told_fact(holder,other,key,2);
        assert_eq!(presumed_of(&world,holder,other).len(),1);
        assert!(world.players[other.index()].relations.iter().all(|tie|tie.to!=holder),"and the other, who has none of the holder, holds nothing");
        std::sync::Arc::make_mut(&mut world.content).tuning.presumed_limit=0;
        world.presume_told_fact(holder,other,FactKey {kind:key.kind,a:key.a,b:1},2);
        assert_eq!(presumed_of(&world,holder,other).len(),1,"a pack with no room presumes no more");
    }

    #[test]
    fn what_the_other_said_outweighs_what_the_holder_said_to_them_in_the_same_minute() {
        let mut world=town_world();let key=danger(&world);
        for (a,b) in [(0,1),(1,0)] {world.ensure_relationship(PlayerId(a),PlayerId(b));}
        // Each told the other their own reading of the fact: each is taken to hold what they themselves said.
        world.presume_told_fact(PlayerId(1),PlayerId(0),key,1);
        world.presume_told_fact(PlayerId(0),PlayerId(1),key,0);
        let value=|holder:u32,other:u32|match presumed_of(&world,PlayerId(holder),PlayerId(other))[0].what {PresumedWhat::Fact {value,..}=>value,PresumedWhat::Incident {..}=>unreachable!()};
        assert_eq!((value(0,1),value(1,0)),(1,0));
    }

    /// Those who saw one act and attend to one another each take the rest to hold it, and nobody else does.
    #[test]
    fn direct_witnesses_who_attend_one_another_presume_the_act_held() {
        let mut world=town_world();std::sync::Arc::make_mut(&mut world.content).crime.lift_notice=1000;
        let remote=world.content.locations.iter().find(|location|location.id!=world.players[0].body.location).unwrap().id;
        for (raw,person) in world.players.iter_mut().enumerate() {person.sheet.traits.clear();person.conditions.clear();if raw>4 {person.body.location=remote;}}
        // Everyone knows everyone, and the ones in town count one another friends, so that all attend to all.
        for a in 0..8u32 {for b in 0..8u32 {if a!=b {
            let at=world.ensure_relationship(PlayerId(a),PlayerId(b)).unwrap();
            if a<5&&b<5 {world.players[a as usize].relations[at].friend=true;}
        }}}
        let (thief,victim)=(PlayerId(0),PlayerId(1));
        world.lift(thief,victim,a2_protocol::Bundle {goods:vec![a2_protocol::Good::Col {amount:10}]}).unwrap();
        let mut witnesses=world.crimes.ledger[0].witnesses.clone();witnesses.push(thief);witnesses.sort();witnesses.dedup();
        assert!(witnesses.len()>=2,"somebody noticed");
        let stole=world.content.incidents.iter().find(|kind|kind.name=="stole").unwrap().id;
        for &holder in &witnesses {
            for &other in &witnesses {
                if other==holder {continue;}
                let held=presumed_of(&world,holder,other);
                assert_eq!(held.len(),1,"{holder:?} of {other:?}");
                let PresumedWhat::Incident {incident}=&held[0].what else {panic!("an act is presumed")};
                assert_eq!((incident.kind,incident.doer),(stole,thief));
            }
        }
        // A person in town who saw nothing, and one who was never there, are presumed nothing of by anyone.
        for &holder in &witnesses {for outsider in (0..8).map(PlayerId).filter(|person|!witnesses.contains(person)) {assert!(presumed_of(&world,holder,outsider).is_empty());}}
        for outsider in (0..8).map(PlayerId).filter(|person|!witnesses.contains(person)) {assert!(world.players[outsider.index()].relations.iter().all(|tie|tie.presumed.is_empty()));}
    }

    fn proposed_events(world:&World)->Vec<&crate::state::ChronicleEvent> {
        world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="commitment-proposed").collect()
    }
    fn expected_term(event:&crate::state::ChronicleEvent)->Option<(a2_base::ids::PlayerId,a2_protocol::ProposalClass,i32)> {
        event.reasons.iter().find_map(|reason|match reason.reference {a2_protocol::ReasonRef::ExpectedAnswer {of,class}=>Some((of,class,reason.weight)),_=>None})
    }
    /// Two people who know one another, in a town, and a practical ask the first can make.
    fn asker_and_asked()->(World,PlayerId,PlayerId,Proposal) {
        let mut world=town_world();let (asker,asked,_)=strangers(&world);
        for (from,to) in [(asker,asked),(asked,asker)] {world.ensure_relationship(from,to);}
        let town=world.players[asker.index()].body.location;
        let window=a2_protocol::Window {start:world.time.plus_minutes(30),end:world.time.plus_minutes(90)};
        (world,asker,asked,Proposal::Meet {at:town,window})
    }

    #[test]
    fn a_proposal_records_what_was_expected_and_names_it_only_where_it_weighed() {
        // With no answer on record there is no forecast and no term.
        let (mut world,asker,asked,meet)=asker_and_asked();
        world.propose(asker,asked,meet.clone(),None).unwrap();
        let event=proposed_events(&world).pop().unwrap();
        assert_eq!((event.second,expected_term(event)),(None,None));
        // One refusal in this class: 500 * 2 / (1 + 2) = 333 per mille, and its distance from an even chance weighs.
        let (mut world,asker,asked,meet)=asker_and_asked();
        let at=a2_model::state::tie(&world.players[asker.index()].relations,asked).unwrap();
        world.players[asker.index()].relations[at].answers.note(a2_protocol::ProposalClass::Practical,a2_protocol::Answer::Refused);
        let weight=a2_protocol::expected_answer_weight(333,world.content.tuning.expect_weight);
        assert!(world.content.tuning.expect_weight>0&&weight<0);
        let off=std::sync::Arc::new({let mut content=world.content.as_ref().clone();content.tuning.expect_weight=0;content.tuning.approach_floor=0;content});
        let mut switched=world.clone();switched.content=off;
        world.propose(asker,asked,meet.clone(),None).unwrap();
        let event=proposed_events(&world).pop().unwrap();
        assert_eq!((event.second,expected_term(event)),(Some(333),Some((asked,a2_protocol::ProposalClass::Practical,weight))));
        // It stays on the record through a save.
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(proposed_events(&restored).pop().unwrap(),proposed_events(&world).pop().unwrap());
        // Switched off it still forecasts, and weighed on nothing.
        switched.propose(asker,asked,meet,None).unwrap();
        let event=proposed_events(&switched).pop().unwrap();
        assert_eq!((event.second,expected_term(event)),(Some(333),None));
    }

    #[test]
    fn a_refusal_the_proposer_never_received_changes_no_expectation() {
        let (mut world,asker,asked,meet)=asker_and_asked();
        let tuning_prior=world.content.tuning.answer_prior;
        // A proposer who is gone hears nothing, and neither does one with no relationship with the answerer.
        world.players[asker.index()].life=crate::state::Life::Dead {at:SimTime(0),event:a2_base::ids::EventId(0)};
        world.note_answer(asker,asked,&meet,a2_protocol::Answer::Refused);
        assert_eq!(world.expected_answer(asker,asked,&meet),None);
        let (mut world,asker,_,meet)=asker_and_asked();
        let stranger=(0..8).map(PlayerId).find(|other|*other!=asker&&a2_model::state::tie(&world.players[asker.index()].relations,*other).is_none()).unwrap();
        let before=world.players[asker.index()].relations.clone();
        world.note_answer(asker,stranger,&meet,a2_protocol::Answer::Refused);
        assert_eq!((world.players[asker.index()].relations==before,world.expected_answer(asker,stranger,&meet)),(true,None));
        // Heard, the same refusal is an expectation of (0 + 500 k) / (1 + k) per mille.
        let (mut world,asker,asked,meet)=asker_and_asked();
        world.note_answer(asker,asked,&meet,a2_protocol::Answer::Refused);
        assert_eq!(world.expected_answer(asker,asked,&meet),Some(i32::try_from(500*u32::from(tuning_prior)/(1+u32::from(tuning_prior))).unwrap()));
    }

    /// A small world a few days in, in which people have talked and made promises.
    fn lived_in(content:&a2_content::Content,days:u32)->World {
        let mut world=world_of(content);let town=world.players[0].body.location;
        world.record(Receipt::Treated {medic:PlayerId(0),patient:Some(PlayerId(1)),wounds_treated:1},town);
        world.run_until(SimTime(days*1440));world
    }

    #[test]
    fn a_save_restored_mid_run_continues_to_the_same_hash_with_presumed_and_answers_held() {
        let (shipped,none)=(content(24,None),content(24,Some(0)));
        let (mut on,off)=(lived_in(&shipped,6),lived_in(&none,6));
        assert!(on.players.iter().flat_map(|person|&person.relations).any(|tie|!tie.presumed.is_empty()),"with room for them, presumed entries are held");
        assert!(on.players.iter().flat_map(|person|&person.relations).any(|tie|crate::minds::answered(tie)),"and answers are counted");
        assert!(off.players.iter().flat_map(|person|&person.relations).all(|tie|tie.presumed.is_empty()));
        on.validate_invariants().unwrap();
        let mut restored=World::restore(&shipped,&on.battle,&on.snapshot()).unwrap();
        assert_eq!(restored.hash(),on.hash());
        for candidate in [&mut on,&mut restored] {candidate.run_until(SimTime(8*1440));}
        assert_eq!(restored.hash(),on.hash());assert_eq!(restored.snapshot(),on.snapshot());
        // More than the pack allows is refused when read back.
        let mut broken=on.clone();
        std::sync::Arc::make_mut(&mut broken.content).tuning.presumed_limit=0;broken.content_fp=broken.content.fingerprint();
        assert!(World::restore(&broken.content,&broken.battle,&broken.snapshot()).unwrap_err().contains("presumed entries exceed their bound"));
    }
}
