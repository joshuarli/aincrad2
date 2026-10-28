//! Apprenticeship as a person weighs it from their own view: a master of a trade whose
//! masters take apprentices offers a term to someone here who could learn from them; the
//! one asked takes it if they practise the skill or have a slot free for it and can pay
//! for its lessons; an apprentice stays by their master through the working day, going
//! to where they last saw them today; and either ends it when it no longer suits them.

use a2_base::ids::*;
use a2_content::runtime::FactName;
use a2_content::Content;
use a2_protocol::{Act, Action, ApprenticeshipStatus, CommitmentState, Proposal, Window};
use crate::agent::life::{hours, may_interrupt, outweighs, Candidate, Hours};
use crate::agent::{belief, can_propose, now, route, uncommitted_col, Deliberation};
use crate::view::AgentView;

fn proficiency(view:&AgentView<'_>,skill:SkillId)->Option<u16> {view.me.skills.iter().find(|held|held.skill==skill).map(|held|held.proficiency.get())}
fn as_master<'a>(view:&'a AgentView<'_>)->Option<&'a ApprenticeshipStatus> {view.me.making.apprenticeships.iter().find(|term|term.master==view.me.id)}
fn as_apprentice<'a>(view:&'a AgentView<'_>)->Option<&'a ApprenticeshipStatus> {view.me.making.apprenticeships.iter().find(|term|term.apprentice==view.me.id)}
/// The slot a skill would be learned in: none needed where it is slotted already, and
/// otherwise the first free one that the person's own career does not still want.
pub(in crate::agent) fn slot_for(view:&AgentView<'_>,content:&Content,skill:SkillId)->Option<Option<u8>> {
    if proficiency(view,skill).is_some() {return Some(None);}
    let opens=content.materials_rules.third_slot_level;
    let slots:u8=if opens>0&&view.me.level>=opens {3} else {2};
    let free:Vec<u8>=(0..slots).filter(|slot|!view.me.skills.iter().any(|held|held.slot==*slot)).collect();
    let wanted=view.mind.career.and_then(|career|content.careers[career.index()].slot).filter(|wanted|proficiency(view,*wanted).is_none());
    // A career still to slot its own skill takes the first free slot of the first two.
    let spoken=wanted.and_then(|_|free.iter().copied().find(|slot|*slot<2));
    free.into_iter().find(|slot|Some(*slot)!=spoken).map(Some)
}
/// Whether whoever is offered a term could take it at all: free to be someone's apprentice,
/// able to learn the skill and able to pay for the lessons that make a graduate.
pub(in crate::agent) fn could_take_apprenticeship(view:&AgentView<'_>,content:&Content,skill:SkillId,fee:u32)->bool {
    let lessons=u64::from(fee)*u64::from(content.materials_rules.apprenticeship.graduation_lessons);
    as_apprentice(view).is_none()&&slot_for(view,content,skill).is_some()&&lessons<=u64::from(uncommitted_col(view))
}
/// What a term is worth to whoever is offered it: something if they could take it, and a
/// refusal otherwise.
pub(in crate::agent) fn apprenticeship_value(view:&AgentView<'_>,content:&Content,skill:SkillId,fee:u32)->i32 {
    if !could_take_apprenticeship(view,content,skill,fee) {return content.agent_scoring.lesson_refused_value;}
    content.agent_scoring.apprenticeship_value
}

pub(super) fn candidates(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    take_apprentice(view,content,offered);
    beside_master(view,content,offered);
    end_term(view,content,offered);
}

/// A master of a trade whose masters take apprentices, with none of their own and no offer
/// out, offers a term to someone here: first to whoever they believe practises the trade
/// well below them, then to anyone they know. Whether that person is free to take it is
/// theirs to say.
fn take_apprentice(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    let (rules,scoring)=(&content.materials_rules.apprenticeship,&content.agent_scoring);
    if rules.crafts.is_empty()||!content.locations[view.me.location.index()].safe||as_master(view).is_some() {return;}
    let asking=|commitment:&a2_protocol::CommitmentStatus|commitment.proposer==view.me.id&&matches!(commitment.proposal,Proposal::Apprenticeship {..})&&matches!(commitment.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active);
    if view.commitments.iter().any(asking) {return;}
    let Some((skill,mine))=rules.crafts.iter().filter_map(|skill|proficiency(view,*skill).map(|held|(*skill,held))).filter(|(_,held)|*held>=scoring.master_proficiency)
        .max_by_key(|(skill,held)|(*held,std::cmp::Reverse(*skill))) else {return;};
    let below=i32::from(mine.saturating_sub(scoring.master_lead));
    let known=|player:PlayerId|belief(view,content,FactName::PlayerSkill,player.0,u32::from(skill.0)).map(|held|held.value);
    let refused=|player:PlayerId|view.relationships.with(player).is_some_and(|edge|edge.memories.iter().any(|memory|memory.class.refused_my_proposal));
    let offering=|player:PlayerId|view.inbox.iter().any(|message|message.from==player&&matches!(message.content,a2_protocol::MessageContent::Proposal(Proposal::Apprenticeship {..})));
    let fits=|player:PlayerId|match known(player) {Some(held)=>held<=below,None=>view.relationships.with(player).is_some()};
    let Some(pupil)=view.here.players.iter().map(|player|player.player).filter(|player|*player!=view.me.id&&!refused(*player)&&!offering(*player)&&fits(*player))
        .min_by_key(|player|(known(*player).is_none(),*player)) else {return;};
    let start=now(view);
    let proposal=Proposal::Apprenticeship {skill,fee:u32::from(rules.fee),days:rules.days,at:view.me.location,window:Window {start,end:start.plus_minutes(u32::from(content.materials_rules.lesson_minutes))}};
    if can_propose(view,content,pupil,&proposal) {offered.push(Candidate {score:scoring.offer_apprenticeship_priority,acts:vec![Act::Propose {to:pupil,proposal,via:None}],action:None});}
}

/// An apprentice who has not had today's lesson spends the working day by their master:
/// waiting where the master is, or, if they saw them last today somewhere safe they know
/// the way to, going there and waiting there for them.
///
/// Going to the master is weighed as the stay it is for, against what the plan is worth, and
/// never as an errand in time the plan leaves free. A crossing that takes no time (a town
/// gate) is free from the place the plan waits at, while a stay where it leads is not; weighed
/// by its own minutes, the crossing sent the apprentice out and the plan called them back,
/// again and again within one minute.
fn beside_master(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    let Some(term)=as_apprentice(view) else {return;};
    let today=now(view).day();
    if term.last_lesson_day==Some(today)||hours(view,content)!=Hours::Work {return;}
    let score=content.agent_scoring.apprentice_work_priority;
    let wait=Action::Wait {minutes:60};
    if view.here.players.iter().any(|player|player.player==term.master) {
        if outweighs(view,content,score,&wait) {offered.push(Candidate {score,acts:Vec::new(),action:Some(wait)});}
        return;
    }
    let Some(seen)=view.relationships.with(term.master).and_then(|edge|edge.seen.clone()) else {return;};
    if seen.time.day()!=today||!content.locations[seen.at.index()].safe {return;}
    let action=if seen.at==view.me.location {wait} else {
        let Some((first,_))=route(view,content,seen.at) else {return;};
        Action::Travel {to:first}
    };
    if may_interrupt(view,content,&action)&&view.mind.intention.as_ref().is_none_or(|intention|intention.utility<=score) {offered.push(Candidate {score,acts:Vec::new(),action:Some(action)});}
}

/// An apprentice who can no longer pay for a lesson leaves; a master whose career has
/// turned to another trade releases their apprentice.
fn end_term(view:&Deliberation,content:&Content,offered:&mut Vec<Candidate>) {
    let score=content.agent_scoring.offer_apprenticeship_priority;
    if let Some(term)=as_apprentice(view)&&uncommitted_col(view)<term.fee {
        offered.push(Candidate {score,acts:vec![Act::EndApprenticeship {with:term.master}],action:None});
    }
    let trade=view.mind.career.and_then(|career|content.careers[career.index()].slot);
    if let Some(term)=as_master(view)&&trade.is_some_and(|trade|trade!=term.skill) {
        offered.push(Candidate {score,acts:vec![Act::EndApprenticeship {with:term.apprentice}],action:None});
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::Permille;
    use a2_content::CareerDef;
    use a2_protocol::*;
    use crate::agent::life::fixtures::*;

    const OFFER:i32=a2_base::calibration::CALIBRATION.agent_scoring.offer_apprenticeship_priority;
    const WORK:i32=a2_base::calibration::CALIBRATION.agent_scoring.apprentice_work_priority;
    const VALUE:i32=a2_base::calibration::CALIBRATION.agent_scoring.apprenticeship_value;
    const REFUSED:i32=a2_base::calibration::CALIBRATION.agent_scoring.lesson_refused_value;
    const MASTER:PlayerId=PlayerId(0);
    const PUPIL:PlayerId=PlayerId(1);

    /// The materials fixture, whose smiths take apprentices at twenty col a lesson for two weeks.
    fn scene()->Scene {
        let mut content=materials_pack();
        content.materials_rules.apprenticeship=a2_content::ApprenticeshipDef {fee:20,days:14,max_days:60,labour:250,lesson_gain:6,graduation_lessons:6,pupils_for_name:3,crafts:vec![SMITHING]};
        Scene::new(content)
    }
    fn offered(scene:&Scene,id:PlayerId)->Vec<Candidate> {
        let seen=scene.observation(id);let view=AgentView::from_observation(&seen);
        let mut offered=Vec::new();candidates(&Deliberation::new(&view,&scene.content),&scene.content,&mut offered);offered
    }
    fn smith(scene:&mut Scene,id:PlayerId,proficiency:i32) {
        let skills=&mut scene.observers[id.index()].me.skills;skills.retain(|held|held.slot!=1);
        skills.push(SkillStatus {slot:1,skill:SMITHING,proficiency:Permille::new(proficiency)});
    }
    fn term(scene:&Scene,last_lesson_day:Option<u32>)->ApprenticeshipStatus {ApprenticeshipStatus {term:CommitmentId(7),master:MASTER,apprentice:PUPIL,skill:SMITHING,fee:20,began:scene.time,ends:scene.time.plus_minutes(14*1440),lessons:0,last_lesson_day}}
    fn in_term(scene:&mut Scene,last_lesson_day:Option<u32>) {let held=term(scene,last_lesson_day);for id in [MASTER,PUPIL] {scene.observers[id.index()].me.making.apprenticeships=vec![held.clone()];}}
    fn value(scene:&Scene,id:PlayerId)->i32 {let seen=scene.observation(id);apprenticeship_value(&AgentView::from_observation(&seen),&scene.content,SMITHING,20)}

    #[test]
    fn a_master_offers_a_term_to_someone_here_who_could_learn_from_them() {
        let mut scene=scene();
        smith(&mut scene,MASTER,500);
        assert!(offered(&scene,MASTER).is_empty(),"nobody here is known to them");
        scene.believe(MASTER,a2_content::runtime::FactName::PlayerSkill,PUPIL.0,u32::from(SMITHING.0),120);
        let [Candidate {score:OFFER,acts,action:None}]=&offered(&scene,MASTER)[..] else {panic!("a term is offered: {:?}",offered(&scene,MASTER));};
        let [Act::Propose {to:PUPIL,proposal:Proposal::Apprenticeship {skill:SMITHING,fee:20,days:14,at,window},via:None}]=&acts[..] else {panic!("it is the term the trade asks: {acts:?}");};
        assert_eq!((*at,window.start,window.end),(TOWN,scene.time,scene.time.plus_minutes(60)));
        // Not to someone believed nearly as good, not by someone who is no master, and not in a trade whose masters take none.
        scene.believe(MASTER,a2_content::runtime::FactName::PlayerSkill,PUPIL.0,u32::from(SMITHING.0),480);
        assert!(offered(&scene,MASTER).is_empty());
        scene.believe(MASTER,a2_content::runtime::FactName::PlayerSkill,PUPIL.0,u32::from(SMITHING.0),20);
        smith(&mut scene,MASTER,90);
        assert!(offered(&scene,MASTER).is_empty());
        smith(&mut scene,MASTER,500);
        scene.content.materials_rules.apprenticeship.crafts.clear();
        assert!(offered(&scene,MASTER).is_empty());
    }

    #[test]
    fn a_master_with_an_apprentice_or_an_offer_out_offers_no_other() {
        let mut scene=scene();
        smith(&mut scene,MASTER,500);
        scene.believe(MASTER,a2_content::runtime::FactName::PlayerSkill,PUPIL.0,u32::from(SMITHING.0),120);
        in_term(&mut scene,None);
        assert!(!offered(&scene,MASTER).iter().any(|candidate|matches!(&candidate.acts[..],[Act::Propose {..}])));
    }

    #[test]
    fn a_term_is_worth_taking_to_someone_free_to_learn_who_can_pay_for_its_lessons() {
        let mut scene=scene();
        assert_eq!(value(&scene,PUPIL),VALUE,"a free slot and the col for six lessons");
        scene.observers[PUPIL.index()].me.col=119;
        assert_eq!(value(&scene,PUPIL),REFUSED,"short of what six lessons cost");
        scene.observers[PUPIL.index()].me.col=300;
        scene.observers[PUPIL.index()].me.skills.push(SkillStatus {slot:1,skill:SEARCHING,proficiency:Permille::new(10)});
        assert_eq!(value(&scene,PUPIL),REFUSED,"no slot free to learn it in");
        scene.observers[PUPIL.index()].me.skills.retain(|held|held.slot!=1);
        in_term(&mut scene,None);
        assert_eq!(value(&scene,PUPIL),REFUSED,"already someone's apprentice");
        // A smith already slotted needs no slot of their own for it.
        let mut scene=self::scene();
        smith(&mut scene,PUPIL,40);
        scene.observers[PUPIL.index()].me.skills.push(SkillStatus {slot:2,skill:SEARCHING,proficiency:Permille::new(10)});
        assert_eq!(value(&scene,PUPIL),VALUE);
    }

    /// A term nobody could open is refused, not weighed: the world voids it the moment it is
    /// taken, the master sees no refusal and offers it again, and the two, sharing a wait,
    /// woke each other with offer and acceptance for as long as the minute lasted.
    #[test]
    fn someone_already_an_apprentice_refuses_another_term_however_warm_they_are_to_who_offers_it() {
        let mut scene=scene();
        let elsewhere=ApprenticeshipStatus {master:PlayerId(2),..term(&scene,None)};
        scene.observers[PUPIL.index()].me.making.apprenticeships=vec![elsewhere];
        scene.observers[PUPIL.index()].relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:MASTER,affinity:1000,trust:1000,respect:0,familiarity:Permille::ONE,friend:true,memories:Vec::new(),seen:None,dead:false,occupation:None});
        let proposal=Proposal::Apprenticeship {skill:SMITHING,fee:20,days:14,at:TOWN,window:Window {start:scene.time,end:scene.time.plus_minutes(60)}};
        scene.offered_lesson(MASTER,PUPIL,proposal.clone());
        let seen=scene.observation(PUPIL);let view=AgentView::from_observation(&seen);
        let score=crate::agent::social::proposal_score(&Deliberation::new(&view,&scene.content),&scene.content,&view.inbox[0],&proposal);
        assert!(score.utility>=i32::from(scene.content.tuning.proposal_threshold),"warmth alone would carry it: {}",score.utility);
        assert!(!score.accept,"they cannot be two masters' apprentice");
    }

    #[test]
    fn whoever_takes_a_term_takes_up_its_skill_in_the_same_turn() {
        // A whole turn is decided here, and a turn ends by setting the person's policy, read off these curves.
        let mut content=scene().content;
        for (name,points) in [("policy-potion-by-boldness",[(0,600),(1000,200)]),("policy-retreat-by-boldness",[(0,500),(1000,100)]),("policy-talk-by-sociability",[(0,0),(1000,4)]),("policy-share-by-greed",[(0,0),(1000,2)])] {
            content.curves.push(a2_content::CurveDef {id:a2_base::ids::CurveId(u16::try_from(content.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&points).unwrap()});
        }
        let mut scene=Scene::new(content);
        let proposal=Proposal::Apprenticeship {skill:SMITHING,fee:20,days:14,at:TOWN,window:Window {start:scene.time,end:scene.time.plus_minutes(60)}};
        scene.offered_lesson(MASTER,PUPIL,proposal);
        let turn=crate::agent::decide(&scene.observation(PUPIL),&scene.content);
        let slotted=turn.acts.iter().position(|act|*act==Act::SetSkillSlot {slot:1,skill:SMITHING});
        let replied=turn.acts.iter().position(|act|*act==Act::Reply {message:MessageId(0),accept:true});
        assert!(slotted.is_some()&&replied.is_some()&&slotted<replied,"the skill is slotted before the term is taken: {:?}",turn.acts);
    }

    #[test]
    fn an_apprentice_stays_by_their_master_through_the_working_day_until_the_lesson() {
        let mut scene=scene();
        smith(&mut scene,PUPIL,10);smith(&mut scene,MASTER,500);
        in_term(&mut scene,None);
        let waits=|scene:&Scene|offered(scene,PUPIL).into_iter().any(|candidate|candidate.score==WORK&&candidate.action==Some(Action::Wait {minutes:60}));
        assert!(waits(&scene),"the master is here: the apprentice is at hand");
        let today=scene.time.day();in_term(&mut scene,Some(today));
        assert!(!waits(&scene),"today's lesson is had");
        // With the master gone somewhere unsafe, nobody follows them there.
        in_term(&mut scene,None);
        scene.observers[MASTER.index()].me.location=HOLLOW;
        scene.know_occupation(PUPIL,MASTER,CareerId(0));
        scene.observers[PUPIL.index()].relationships[0].seen=Some(Sighting {at:HOLLOW,time:scene.time});
        assert!(!offered(&scene,PUPIL).iter().any(|candidate|candidate.score==WORK));
    }

    /// Whatever sends an apprentice to where their master was last seen keeps them there once
    /// they arrive, so a plan that would call them straight back never lets them set out.
    #[test]
    fn an_apprentice_sets_out_for_where_the_master_was_last_seen_only_to_stay_there() {
        let mut scene=scene();
        smith(&mut scene,PUPIL,10);smith(&mut scene,MASTER,500);
        in_term(&mut scene,None);
        // Seen in the hollow this morning, somewhere safe, and gone on since.
        scene.content.locations[HOLLOW.index()].safe=true;
        scene.observers[MASTER.index()].me.location=LocationId(1);
        scene.know_occupation(PUPIL,MASTER,CareerId(0));
        scene.observers[PUPIL.index()].relationships[0].seen=Some(Sighting {at:HOLLOW,time:scene.time});
        let work=|scene:&Scene|offered(scene,PUPIL).into_iter().filter(|candidate|candidate.score==WORK).map(|candidate|candidate.action).collect::<Vec<_>>();
        let waiting_on_an_answer=|utility:i32|IntentionStatus {goal:0,method:MethodId(0),step:0,steps:[BoundStep::Pending {method:MethodId(0),step:1,goal:GoalKindId(0),target:0}].into(),last_step_at:a2_base::SimTime::ZERO,assumptions:[].into(),utility,started:a2_base::SimTime::ZERO,protected_until:a2_base::SimTime::ZERO,failures:0,reasons:[].into()};
        // A plan that only waits on an answer leaves the time free, but is worth more than the day by the master.
        scene.observers[PUPIL.index()].mind.intention=Some(waiting_on_an_answer(WORK+1));
        assert_eq!(work(&scene),[],"free time is not a day by the master");
        scene.observers[PUPIL.index()].me.location=HOLLOW;
        assert_eq!(work(&scene),[]);
        // Worth no more: they go, and there wait for the master to come back.
        scene.observers[PUPIL.index()].mind.intention=Some(waiting_on_an_answer(WORK));
        assert_eq!(work(&scene),[Some(Action::Wait {minutes:60})]);
        scene.observers[PUPIL.index()].me.location=TOWN;
        assert_eq!(work(&scene),[Some(Action::Travel {to:HOLLOW})]);
    }

    #[test]
    fn an_apprentice_who_cannot_pay_leaves_and_a_master_turned_to_another_trade_releases() {
        let mut scene=scene();
        smith(&mut scene,PUPIL,10);smith(&mut scene,MASTER,500);
        in_term(&mut scene,None);
        let ends=|scene:&Scene,id:PlayerId,with:PlayerId|offered(scene,id).iter().any(|candidate|candidate.acts==[Act::EndApprenticeship {with}]);
        assert!(!ends(&scene,PUPIL,MASTER)&&!ends(&scene,MASTER,PUPIL));
        scene.observers[PUPIL.index()].me.col=19;
        assert!(ends(&scene,PUPIL,MASTER));
        scene.content.careers.push(CareerDef {id:CareerId(0),name:"scout".into(),slot:Some(SEARCHING),goals:Vec::new(),considerations:Vec::new(),settled:None});
        scene.observers[MASTER.index()].mind.career=Some(CareerId(0));
        assert!(ends(&scene,MASTER,PUPIL));
    }
}
