#[test]
fn mutually_willing_same_gender_adults_can_marry() {
    let mut world=fixture();world.players[B.index()].gender=world.players[A.index()].gender;marry(&mut world,A,B);
    assert_eq!(world.spouse(A),Some(B));world.validate_invariants().unwrap();
}
#[test]
fn uninterested_partner_can_refuse_without_a_broken_duty() {
    let mut world=fixture();world.players[B.index()].romance.preference=RomanticPreference::None;
    let (_,message)=invite(&mut world,A,B,0);assert!(world.reply(B,message,true).is_err());world.reply(B,message,false).unwrap();
    assert_eq!(count(&world,a2_content::runtime::ChronicleName::CommitmentBroken),0);assert!(world.spouse(B).is_none());
}
#[test]
fn nonexclusive_agreement_does_not_invent_a_fidelity_breach() {
    let mut world=fixture();episode(&mut world,A,B,0);
    let mut agreement=proposal(&world,1);if let Proposal::Marriage {exclusive,..}=&mut agreement {*exclusive=false;}
    world.propose(A,B,agreement,None).unwrap();let id=world.standing.commitments.last().unwrap().id;let message=*world.players[B.index()].standing.inbox.last().unwrap();world.reply(B,message,true).unwrap();
    world.start_romantic(A,id).unwrap();world.time=world.players[A.index()].activity.as_ref().unwrap().ends;world.complete_episode(A);world.queue.clear();
    episode(&mut world,A,C,2);assert_eq!(count(&world,a2_content::runtime::ChronicleName::FidelityBreached),0);
}
#[test]
fn reconciliation_is_contact_and_forgiveness_is_unilateral_and_incident_scoped() {
    let mut world=fixture();marry(&mut world,A,B);episode(&mut world,A,C,2);
    world.tell_affair(A,B,A,C,true).unwrap();world.accuse_affair(B,A,C).unwrap();world.answer_accusation(A,B,C,true).unwrap();
    let incident=world.players[B.index()].romance.evidence[0].incident.unwrap();
    let other=AffairBelief {incident:Some(EventId(0)),lover:PlayerId(3),..world.players[B.index()].romance.evidence[0].clone()};world.players[B.index()].romance.evidence.push(other);
    episode(&mut world,A,B,3);assert!(world.players[B.index()].romance.evidence.iter().all(|e|!e.forgiven));
    let trust=world.players[B.index()].relations.iter().find(|tie|tie.to==A).unwrap().trust;
    world.forgive_incident(B,incident).unwrap();assert!(world.players[B.index()].romance.evidence.iter().find(|e|e.incident==Some(incident)).unwrap().forgiven);
    assert!(!world.players[B.index()].romance.evidence.iter().find(|e|e.incident==Some(EventId(0))).unwrap().forgiven);
    assert!(!world.players[A.index()].romance.evidence.iter().find(|e|e.incident==Some(incident)).unwrap().forgiven);
    assert_eq!(world.players[B.index()].relations.iter().find(|tie|tie.to==A).unwrap().trust,trust);
}

#[test]
fn unresolved_dispute_anchors_survive_allowable_evidence_compaction() {
    let mut world=fixture();marry(&mut world,A,B);episode(&mut world,A,C,2);world.tell_affair(A,B,A,C,true).unwrap();world.accuse_affair(B,A,C).unwrap();world.answer_accusation(A,B,C,true).unwrap();
    let anchor=world.players[B.index()].romance.evidence.iter().find(|e|e.incident.is_some()).unwrap().clone();
    let cap=world.content.relationships.evidence_cap;
    for minute in 0..u32::from(cap)+4 {let accused=PlayerId(minute%4);let lover=PlayerId((minute/4)%4);if accused==lover {continue;}let report=AffairBelief {accused,lover,incident:None,confronted:false,answered:false,forgiven:false,confidence:Permille::new(1),learned:SimTime(minute),..anchor.clone()};world.keep_affair(B,report);}
    assert!(world.players[B.index()].romance.evidence.contains(&anchor));assert_eq!(world.players[B.index()].romance.evidence.len(),usize::from(cap));
}
