// Campaign fixtures exercise delivery and decisions, rather than hidden truth.
#[test]
fn exact_duplicate_tell_receipt_is_a_complete_noop() {
    let mut world=fixture();let a=PlayerId(0);let b=PlayerId(1);
    world.players[1].beliefs.clear();world.learn(a,belief(7,700,Source::Observed));
    let claim=world.players[0].beliefs.iter().find(|b|b.key.kind==FactKindId(0)).unwrap().clone();
    world.tell_fact(a,b,claim.clone());let before=world.snapshot();
    world.tell_fact(a,b,claim);assert_eq!(world.snapshot(),before);
}
#[test]
fn recognized_same_origin_relays_are_not_independent_corroboration() {
    let mut world=fixture();for p in &mut world.players {p.beliefs.clear();}
    world.learn(PlayerId(0),belief(7,500,Source::Observed));let claim=world.players[0].beliefs[0].clone();
    world.tell_fact(PlayerId(0),PlayerId(1),claim.clone());world.tell_fact(PlayerId(0),PlayerId(2),claim);
    let before=world.players[2].beliefs[0].confidence;
    let relay=world.players[1].beliefs[0].clone();world.time=SimTime(10);world.tell_fact(PlayerId(1),PlayerId(2),relay);
    assert_eq!(world.players[2].beliefs[0].confidence,before);
    assert_eq!(world.players[2].beliefs[0].evidence.repetitions(),1);
}
#[test]
fn hidden_auditor_origin_does_not_affect_subjective_learning() {
    let mut first=fixture();for p in &mut first.players {p.beliefs.clear();}let mut second=first.clone();
    for (world,origin) in [(&mut first,PlayerId(0)),(&mut second,PlayerId(2))] {
        let mut claim=belief(7,500,Source::Told(PlayerId(1)));claim.evidence=StoredEvidence::of(Some(a2_protocol::EvidenceId {actor:origin,at:SimTime::ZERO}),Default::default());
        world.learn(PlayerId(0),claim);
    }
    assert_eq!(first.observe(PlayerId(0)),second.observe(PlayerId(0)));
    assert_eq!(first.players[0].beliefs[0].evidence.known_origin(),None);
}
#[test]
fn later_observation_updates_accuracy_without_dishonesty_or_betrayal() {
    let mut world=fixture();world.players[0].beliefs.clear();world.learn(PlayerId(0),belief(7,800,Source::Told(PlayerId(1))));
    world.time=SimTime(60);world.learn(PlayerId(0),belief(8,1000,Source::Observed));
    let tie=world.players[0].relations.iter().find(|tie|tie.to==PlayerId(1)).unwrap();
    assert_eq!(tie.trust.get(),0);assert!(tie.reliability[0]<0);assert_eq!(tie.reliability[1..],[0,0,0]);
    assert_eq!(world.players[0].beliefs[0].value,8);
}
#[test]
fn report_delivery_does_not_refresh_original_observation_age() {
    let mut world=fixture();for p in &mut world.players {p.beliefs.clear();}
    world.learn(PlayerId(0),belief(7,700,Source::Observed));let original=world.players[0].beliefs[0].clone();
    world.time=SimTime(3000);world.tell_fact(PlayerId(0),PlayerId(1),original);
    let held=&world.players[1].beliefs[0];assert_eq!(held.learned,SimTime(3000));assert_eq!(held.evidence.observed_at(),Some(SimTime::ZERO));
}
#[test]
fn maximum_loyalty_does_not_zero_negative_integrity_evidence() {
    let mut world=fixture();let trait_id=TraitId(0);
    std::sync::Arc::make_mut(&mut world.content).traits.push(TraitDef::axis(trait_id,"loyalty"));
    std::sync::Arc::make_mut(&mut world.content).resolve_runtime().unwrap();world.players[0].traits.insert(trait_id,Permille::ONE);
    let event=world.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));
    world.relation_effect(PlayerId(0),PlayerId(1),RelRuleName::CommitmentBroken,event,None);
    assert_eq!(world.players[0].relations.iter().find(|tie|tie.to==PlayerId(1)).unwrap().trust.get(),-150);
}
#[test]
fn routine_reliability_survives_vivid_memory_compaction() {
    let mut world=fixture();let a=PlayerId(0);let b=PlayerId(1);
    for _ in 0..12 {let event=world.record(Receipt::Conversation {speaker:a,partner:b},LocationId(0));world.relation_effect(a,b,RelRuleName::CommitmentKept,event,None);}
    for _ in 0..6 {let event=world.record(Receipt::Conversation {speaker:a,partner:b},LocationId(0));world.relation_effect(a,b,RelRuleName::CommitmentBroken,event,None);}
    let tie=world.players[0].relations.iter().find(|tie|tie.to==b).unwrap();assert_eq!((tie.routine_kept,tie.routine_broken),(12,6));assert_eq!(tie.memories.len(),4);assert!(tie.reliability[3]!=0);
}
#[test]
fn unknown_origin_repetition_is_not_magically_deduplicated_across_sources() {
    let mut world=fixture();world.players[0].beliefs.clear();
    world.learn(PlayerId(0),belief(7,400,Source::Told(PlayerId(1))));world.time=SimTime(10);
    world.learn(PlayerId(0),belief(7,400,Source::Told(PlayerId(2))));assert_eq!(world.players[0].beliefs[0].confidence.get(),640);
}
#[test]
fn delivered_fabrication_admission_supplies_warrant_for_integrity_judgment() {
    let mut world=fixture();let content=std::sync::Arc::make_mut(&mut world.content);
    content.rel_rules.push(RelRuleDef {id:RelRuleId(content.rel_rules.len() as u16),name:"admitted-fabrication".into(),trust:-150,affinity:-10,respect:-20,familiarity:5,memory:false});
    content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(content.chronicle_kinds.len() as u16),name:"fabrication-admitted".into(),significance:550,magnitude_curve:None,schema:crate::tests::shipped_schema("fabrication-admitted"),consequences:Vec::new()});content.resolve_runtime().unwrap();
    world.players[1].beliefs.clear();world.learn(PlayerId(1),belief(7,700,Source::Told(PlayerId(0))));
    world.admit_fabrication(PlayerId(0),PlayerId(1),FactKey {kind:FactKindId(0),a:0,b:0}).unwrap();
    assert_eq!(world.players[1].relations.iter().find(|tie|tie.to==PlayerId(0)).unwrap().trust.get(),-150);
    assert!(world.journal(PlayerId(1)).iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::FabricationAdmitted)));
    assert!(world.journal(PlayerId(2)).iter().all(|event|world.content.runtime.chronicle_name(event.kind)!=Some(a2_content::runtime::ChronicleName::FabricationAdmitted)));
}

#[test]
fn official_known_revision_is_identical_on_each_side_of_midnight() {
    for minute in [1439,1441] {let mut world=fixture();let key=FactKey {kind:FactKindId(2),a:0,b:0};world.time=SimTime(minute);
        world.learn(PlayerId(2),Belief {learned_event:None,evidence:Default::default(),key,value:10,confidence:Permille::new(900),source:Source::Told(PlayerId(0)),hops:1,learned:SimTime(minute-1),contested:false});
        world.learn(PlayerId(2),Belief {learned_event:None,evidence:Default::default(),key,value:20,confidence:Permille::new(300),source:Source::Told(PlayerId(0)),hops:1,learned:world.time,contested:false});
        let held=world.knowledge_of(PlayerId(2),&key).unwrap();assert_eq!(held.value,20);assert!(!held.contested);assert_eq!(held.confidence,Permille::new(300));
    }
}
#[test]
fn duplicate_receipt_remains_a_noop_after_an_intervening_relay() {
    let mut world=fixture();for p in &mut world.players {p.beliefs.clear();}world.learn(PlayerId(0),belief(7,700,Source::Observed));
    let original=world.players[0].beliefs[0].clone();world.tell_fact(PlayerId(0),PlayerId(1),original.clone());world.tell_fact(PlayerId(0),PlayerId(2),original.clone());
    let relay=world.players[1].beliefs[0].clone();world.time=SimTime(10);world.tell_fact(PlayerId(1),PlayerId(2),relay);let before=world.snapshot();
    world.tell_fact(PlayerId(0),PlayerId(2),original);assert_eq!(world.snapshot(),before);
}
#[test]
fn difficult_work_unavailability_does_not_become_integrity_or_karma_evidence() {
    let mut world=fixture();world.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();reply_latest(&mut world,PlayerId(1));
    world.standing.commitments.get_mut(0).expect("commitment remains mutable").obligations[1].duty=Duty::Make {recipe:RecipeId(0),item:None};
    let before=world.players[1].renown.karma;world.terminal_obligation(CommitmentId(0),1,OStatus::Broken(BreakReason::GoodsUnavailable));
    let tie=world.players[0].relations.iter().find(|tie|tie.to==PlayerId(1)).unwrap();assert_eq!(tie.trust.get(),0);assert_eq!(tie.routine_broken,1);assert!(tie.reliability[3]<0);assert_eq!(world.players[1].renown.karma,before);
}
#[test]
fn available_weak_tie_carries_news_between_clusters_and_absence_blocks_it() {
    let mut world=gossip_pair(ShareMode::Open,false);std::sync::Arc::make_mut(&mut world.content).tuning.gossip_facts=2;
    world.learn(PlayerId(0),belief(7,1000,Source::Observed));world.time=SimTime(60);world.gossip(LocationId(0),0);
    assert!(world.players[1].beliefs.iter().any(|belief|belief.value==7));assert!(world.players[2].beliefs.is_empty());
    world.time=SimTime(120);world.players[2].body.location=LocationId(0);
    for player in [PlayerId(1),PlayerId(2)] {world.players[player.index()].activity=Some(Activity {id:EpisodeId(player.0+3),action:Action::HangOut {slot:0},started:SimTime(60),ends:world.time,attribution:Default::default(),expedition:None});}
    world.gossip(LocationId(0),0);
    assert!(world.players[2].beliefs.iter().any(|belief|belief.value==7&&belief.source==Source::Told(PlayerId(1))));
}

#[test]
fn gossip_initiator_priority_varies_across_fixed_seed_identity_assignments() {
    let attendees=[PlayerId(0),PlayerId(1),PlayerId(2)];let mut first=std::collections::BTreeSet::new();
    for seed in [1,2,3,42,1337] {let mut world=fixture();world.seed=seed;std::sync::Arc::make_mut(&mut world.content).world_physics.gossip_partner_jitter_span=1000;
        for minute in 0..32 {world.time=SimTime(minute);first.insert(world.gossip_order(&attendees)[0]);}
    }
    assert_eq!(first.len(),3);
}

#[test]
fn live_obligation_counterpart_and_memory_anchor_survive_compaction() {
    let mut world=fixture();world.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();reply_latest(&mut world,PlayerId(1));
    world.terminal_obligation(CommitmentId(0),1,OStatus::Met);assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Open);
    let anchor=world.players[0].relations.iter().find(|tie|tie.to==PlayerId(1)).unwrap().memories[0].event;
    for _ in 0..8 {let event=world.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));world.relation_effect(PlayerId(0),PlayerId(1),RelRuleName::CommitmentBroken,event,None);}
    std::sync::Arc::make_mut(&mut world.content).tuning.relationship_limit=1;assert!(world.ensure_relationship(PlayerId(0),PlayerId(2)).is_none());
    let tie=world.players[0].relations.iter().find(|tie|tie.to==PlayerId(1)).unwrap();assert!(tie.memories.iter().any(|memory|memory.event==anchor));assert_eq!(tie.memories.len(),4);
}
