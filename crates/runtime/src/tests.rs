use super::*;
use a2_base::SimTime;
fn session()->GameSession {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let content=a2_cardinal::compile(&root).unwrap();
    let battle=a2_cardinal::battle::compile_battle(&root).unwrap();
    GameSession::new(World::new(&content,&battle,51))
}
fn finish(session:&mut GameSession,horizon:SimInstant,budget:u32) {
    loop {if !session.advance_through(horizon,budget).unwrap().more_due {break;}}
}
#[test]
fn checkpoint_and_work_batches_preserve_complete_execution() {
    let mut small=session();let mut large=small.clone();
    finish(&mut small,SimTime(5).into(),1);finish(&mut large,SimTime(5).into(),10000);
    assert_eq!(small.digest(),large.digest());
    let restored=GameSession::restore(&small.world.content,&small.world.battle,&small.checkpoint()).unwrap();
    assert_eq!(restored.digest(),small.digest());
    println!("Control={} Slot={} QueuedTurn={} session resident bytes={}",std::mem::size_of::<Control>(),std::mem::size_of::<Slot>(),std::mem::size_of::<QueuedTurn>(),small.resident_state_bytes());
}
#[test]
fn silent_external_controllers_do_not_stop_the_realm() {
    let mut game=session();
    for actor in [PlayerId(0),PlayerId(1)] {game.submit_normalized(NormalizedInput {after:0,at:SimInstant::ZERO,order:actor.0+1,input:SessionInput::TakeControl {actor,generation:AuthorityGeneration(1)}}).unwrap();}
    finish(&mut game,SimTime(3).into(),1);
    assert_eq!(game.now(),SimTime(3).into());assert!(game.world.pending.is_none());
    assert!(game.world.players[0].activity.is_some());assert!(game.world.players[1].activity.is_some());
    assert!(game.opportunities().iter().any(|slot|slot.actor==PlayerId(0)));
    assert!(game.opportunities().iter().any(|slot|slot.actor==PlayerId(1)));
}
#[test]
fn future_mailbox_changes_complete_digest() {
    let mut first=session();let second=first.clone();
    first.submit_normalized(NormalizedInput {after:0,at:SimTime(2).into(),order:1,input:SessionInput::Pause {paused:true}}).unwrap();
    assert_eq!(first.world.hash(),second.world.hash());assert_ne!(first.digest(),second.digest());
}
#[test]
fn fine_time_validates_boundaries_and_overflow() {
    assert!(SimInstant::new(SimTime::ZERO,60000).is_err());
    assert_eq!(SimInstant::new(SimTime(3),59999).unwrap().checked_add_millis(1).unwrap(),SimTime(4).into());
    assert!(SimInstant::new(SimTime(u32::MAX),59999).unwrap().checked_add_millis(1).is_err());
}
fn take_control(game:&mut GameSession,actor:PlayerId,order:u32) {
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order,input:SessionInput::TakeControl {actor,generation:AuthorityGeneration(1)}}).unwrap();
    let progress=game.advance_through(game.now(),1).unwrap();assert_eq!(progress.outcomes[0].stage,InputStage::Applied);
}
fn advance_collect(game:&mut GameSession,horizon:SimInstant)->Vec<LifecycleEvent> {
    let mut events=Vec::new();
    loop {
        let progress=game.advance_through(horizon,1).unwrap();
        events.extend(progress.lifecycle_events);
        if !progress.more_due {return events;}
    }
}
fn advance_collect_batch(game:&mut GameSession,horizon:SimInstant)->Vec<LifecycleEvent> {
    let mut events=Vec::new();
    loop {
        let progress=game.advance_through(horizon,10000).unwrap();
        events.extend(progress.lifecycle_events);
        if !progress.more_due {return events;}
    }
}
#[test]
fn exact_cutoff_accepts_preassigned_input_and_rejects_settled_input() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    let input=NormalizedInput {after:0,at:slot.cutoff,order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:2}}}};
    game.submit_normalized(input.clone()).unwrap();
    let mut outcomes=Vec::new();loop {let progress=game.advance_through(slot.cutoff,1).unwrap();outcomes.extend(progress.outcomes);if !progress.more_due {break;}}
    assert!(outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Scheduled));
    assert!(outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Applied));
    let mut late=input;late.order=3;late.after=game.position();game.submit_normalized(late).unwrap();
    let progress=game.advance_through(game.now(),1).unwrap();assert_eq!(progress.outcomes[0].stage,InputStage::Rejected);
}
#[test]
fn revoked_queued_intention_is_rejected_after_restore() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    finish(&mut game,SimInstant::ZERO,10000);
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:20}}}}).unwrap();
    let _=game.advance_through(game.now(),1).unwrap();
    let mut game=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:3,input:SessionInput::RevokeControl {actor,generation:AuthorityGeneration(2)}}).unwrap();
    let progress=game.advance_through(game.now(),1).unwrap();
    assert!(progress.outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Rejected));
    finish(&mut game,slot.cutoff,10000);assert!(game.world.pending.is_none());
}
#[test]
fn virtual_delay_and_wall_horizons_have_identical_complete_digests() {
    let mut virtual_game=session();take_control(&mut virtual_game,PlayerId(0),1);
    finish(&mut virtual_game,SimInstant::ZERO,10000);
    let slot=virtual_game.opportunities().into_iter().find(|slot|slot.actor==PlayerId(0)).unwrap();
    let delayed=SimInstant::ZERO.checked_add_millis(20000).unwrap();
    let input=NormalizedInput {after:0,at:delayed,order:2,input:SessionInput::Act {actor:PlayerId(0),generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:2}}}};
    virtual_game.submit_normalized(input).unwrap();let mut wall_game=virtual_game.clone();
    let horizon=SimTime(3).into();finish(&mut virtual_game,horizon,10000);
    for second in 1..=180 {finish(&mut wall_game,SimInstant::ZERO.checked_add_millis(second*1000).unwrap(),1);}
    assert_eq!(virtual_game.digest(),wall_game.digest());
    assert!(wall_game.advance_through(SimInstant::ZERO,1).unwrap_err().contains("rewind"));
}
#[test]
fn pause_survives_checkpoint_without_unattended_catchup() {
    let mut game=session();
    game.submit_normalized(NormalizedInput {after:0,at:SimInstant::ZERO,order:1,input:SessionInput::Pause {paused:true}}).unwrap();
    finish(&mut game,SimTime(100).into(),1);assert!(game.is_paused());assert_eq!(game.now(),SimInstant::ZERO);
    let mut resumed=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();
    resumed.submit_normalized(NormalizedInput {after:0,at:SimInstant::ZERO,order:2,input:SessionInput::Pause {paused:false}}).unwrap();
    finish(&mut resumed,SimTime(1).into(),10000);assert_eq!(resumed.now(),SimTime(1).into());
}

#[test]
fn late_admission_after_three_days_replays_and_restores_with_both_controllers() {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=2;content.population.cast=false;content.population.friend_count=0;content.cast.clear();content.resolve_runtime().unwrap();
    let battle=a2_cardinal::battle::compile_battle(&root).unwrap();
    let mut game=GameSession::new(World::new_shared(std::sync::Arc::new(content.clone()),std::sync::Arc::new(battle.clone()),51));
    finish(&mut game,SimTime(3*1440).into(),10000);
    let started=game.clone();let existing=game.world.players.clone();
    let candidate=game.world.admission_candidate(1000).unwrap();
    let admission=NormalizedInput {at:game.now(),after:game.position(),order:game.last_order()+1,input:SessionInput::Admit {actor:candidate.actor,name:candidate.name,population_limit:1000}};
    game.submit_normalized(admission.clone()).unwrap();
    let admitted=game.advance_through(game.now(),10000).unwrap();
    assert!(admitted.outcomes.iter().any(|outcome|outcome.order==admission.order&&outcome.stage==InputStage::Applied));
    assert!(game.world.players.iter().take(existing.len()).eq(existing.iter()));
    assert_eq!(game.world.players.len(),existing.len()+1);
    assert_eq!(game.world.fame_days()[candidate.actor.index()][0].day,game.now().minute.day());
    assert!(game.controls()[candidate.actor.index()].active);
    assert!(game.opportunities().iter().any(|opportunity|opportunity.actor==candidate.actor));
    let control=NormalizedInput {at:game.now(),after:game.position(),order:game.last_order()+1,input:SessionInput::TakeControl {actor:PlayerId(0),generation:AuthorityGeneration(1)}};
    game.submit_normalized(control.clone()).unwrap();game.advance_through(game.now(),10000).unwrap();
    let horizon=SimTime(game.now().minute.0+30).into();finish(&mut game,horizon,10000);
    assert!(game.world.players[0].activity.is_some());assert!(game.world.players[candidate.actor.index()].activity.is_some());
    let digest=game.digest();
    let mut replay=GameSession::restore(&started.world.content,&started.world.battle,&started.checkpoint()).unwrap();
    replay.submit_normalized(admission).unwrap();replay.advance_through(replay.now(),10000).unwrap();
    replay.submit_normalized(control).unwrap();replay.advance_through(replay.now(),10000).unwrap();
    finish(&mut replay,horizon,10000);
    assert_eq!(replay.digest(),digest);
    let restored=GameSession::restore(&content,&battle,&game.checkpoint()).unwrap();
    assert_eq!(restored.digest(),digest);
}
fn plan(game:&GameSession)->StandingPlan {
    StandingPlan {mode:PlanMode::LiveIntervention,allowed_activities:vec![ActivityCategory::Rest],destinations:Vec::new(),allowed_acts:Vec::new(),spending_limit:0,resources:Vec::new(),expires:SimTime(20).into(),commitments:Vec::new(),combat:game.world.players[0].policy.clone(),fallback:Action::Wait {minutes:1}}
}
#[test]
fn invalid_native_plan_time_is_rejected_before_recording_and_checkpoint_stays_restorable() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    let mut standing=plan(&game);standing.expires.subminute_millis=65000;
    let before=game.checkpoint();
    let result=game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::SetPlan {actor,generation:AuthorityGeneration(1),plan:standing}});
    assert!(result.is_err());assert_eq!(game.checkpoint(),before);
    let restored=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();assert_eq!(restored.digest(),game.digest());
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::Pause {paused:true}}).unwrap();
}
#[test]
fn same_turn_credit_cannot_hide_a_spending_ceiling_and_caps_survive_restore() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    let _=game.advance_through(SimInstant::ZERO,1).unwrap();assert_eq!(game.world.pending.as_ref().unwrap().player,actor);
    let location=game.world.players[0].body.location;
    let (vendor,item)=game.world.content.vendors.iter().filter(|vendor|vendor.location==location).find_map(|vendor|vendor.stock.iter().find(|stock|game.world.content.items[stock.item.index()].kind==a2_content::ItemKind::Consumable&&stock.price>0).map(|stock|(vendor.id,stock.item))).expect("starting shops stock remedies");
    let purchase=a2_protocol::Act::Buy {vendor,item,qty:1};
    let cost=game.world.external_turn_debit_quote(actor,&Turn {acts:vec![purchase.clone()],action:Action::Wait {minutes:1}}).unwrap();
    let held=game.world.players[0].weapon.unwrap();game.world.players[0].weapon=None;let sold=game.world.items[held.index()].kind;
    let credit=a2_protocol::Act::Sell {vendor,item:sold,qty:1};
    let mut standing=plan(&game);standing.allowed_acts=vec![credit.clone(),purchase.clone()];standing.spending_limit=cost-1;standing.resources=vec![ResourceCeiling {kind:sold,units:1}];
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::SetPlan {actor,generation:AuthorityGeneration(1),plan:standing}}).unwrap();
    let progress=game.advance_through(game.now(),1).unwrap();assert_eq!(progress.outcomes[0].stage,InputStage::Applied);
    let mut game=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();let purse=game.world.players[0].wallet;
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:3,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:vec![credit,purchase],action:Action::Wait {minutes:1}}}}).unwrap();
    let mut outcomes=Vec::new();loop {let progress=game.advance_through(game.now(),1).unwrap();outcomes.extend(progress.outcomes);if !progress.more_due {break;}}
    assert!(outcomes.iter().any(|outcome|outcome.order==3&&outcome.stage==InputStage::Rejected&&outcome.result.as_ref().unwrap_err().contains("spending ceiling")));
    assert_eq!(game.world.players[0].wallet,purse);assert_eq!(game.world.items[held.index()].owner,a2_sim::ItemOwner::Player(actor));
}
#[test]
fn recorded_causal_position_preserves_mid_instant_ingress_on_replay() {
    let initial=session();let mut live=initial.clone();
    let _=live.advance_through(SimInstant::ZERO,7).unwrap();assert_eq!(live.position(),7);
    let input=NormalizedInput {at:live.now(),after:live.position(),order:1,input:SessionInput::TakeControl {actor:PlayerId(0),generation:AuthorityGeneration(1)}};
    live.submit_normalized(input.clone()).unwrap();finish(&mut live,SimTime(1).into(),3);
    let mut replay=initial;replay.submit_normalized(input).unwrap();finish(&mut replay,SimTime(1).into(),10000);
    assert_eq!(live.digest(),replay.digest());
}
#[test]
fn group_leader_cannot_conscript_an_absent_external_member() {
    let mut game=session();take_control(&mut game,PlayerId(0),1);
    let party=PartyId(u32::try_from(game.world.parties.len()).unwrap());
    game.world.parties.push(a2_sim::Party {id:party,leader:PlayerId(1),members:vec![PlayerId(0),PlayerId(1)],pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
    game.world.players[0].party=Some(party);game.world.players[1].party=Some(party);
    assert!(!game.world.group_activity_authorized(PlayerId(1),&Action::Hunt {hours:1}));
    let mut consent=plan(&game);consent.allowed_activities.push(ActivityCategory::Combat);
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::SetPlan {actor:PlayerId(0),generation:AuthorityGeneration(1),plan:consent}}).unwrap();
    let progress=game.advance_through(game.now(),1).unwrap();assert_eq!(progress.outcomes[0].stage,InputStage::Applied);
    assert!(game.world.group_activity_authorized(PlayerId(1),&Action::Hunt {hours:1}));
    assert!(!game.world.group_activity_authorized(PlayerId(1),&Action::FightBoss));
}
#[test]
fn group_lodging_checks_the_absent_members_own_spending_ceiling() {
    let mut game=session();take_control(&mut game,PlayerId(0),1);
    let party=PartyId(u32::try_from(game.world.parties.len()).unwrap());
    game.world.parties.push(a2_sim::Party {id:party,leader:PlayerId(1),members:vec![PlayerId(0),PlayerId(1)],pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
    game.world.players[0].party=Some(party);game.world.players[1].party=Some(party);game.world.players[0].policy.lodging=a2_base::Lodging::Room;
    let rest=Action::Rest {hours:1};let price=game.world.external_turn_debit_quote(PlayerId(0),&Turn {acts:Vec::new(),action:rest.clone()}).unwrap();assert!(price>0);
    let mut standing=plan(&game);standing.spending_limit=price-1;
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::SetPlan {actor:PlayerId(0),generation:AuthorityGeneration(1),plan:standing.clone()}}).unwrap();
    let _=game.advance_through(game.now(),1).unwrap();assert!(!game.world.group_activity_authorized(PlayerId(1),&rest));
    standing.spending_limit=price;
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:3,input:SessionInput::SetPlan {actor:PlayerId(0),generation:AuthorityGeneration(1),plan:standing}}).unwrap();
    let _=game.advance_through(game.now(),1).unwrap();assert!(game.world.group_activity_authorized(PlayerId(1),&rest));
}
#[test]
fn seek_safety_uses_the_first_step_of_a_known_two_hop_route() {
    for explicit_plan in [true,false] {
        let mut game=session();let actor=PlayerId(0);
        let content=std::sync::Arc::make_mut(&mut game.world.content);
        let (first,second)=content.edges.iter().flat_map(|first|content.edges.iter().map(move |second|(first,second))).find(|(first,second)|first.to==second.from&&first.from!=second.to&&first.minutes>0&&second.minutes>0&&matches!(first.opens,a2_content::Opens::Always)&&matches!(second.opens,a2_content::Opens::Always)).map(|(first,second)|(first.clone(),second.clone())).expect("two connected public routes");
        for location in &mut content.locations {location.safe=location.id==second.to;}
        game.world.players[0].body.location=first.from;game.world.players[0].map=a2_sim::map::Map::new(content);
        for edge in [&first,&second] {game.world.players[0].map.draw(edge.id,true);game.world.players[0].map.show(edge.from);game.world.players[0].map.show(edge.to);}
        take_control(&mut game,actor,1);
        if explicit_plan {let mut standing=plan(&game);standing.mode=PlanMode::SeekSafety;standing.allowed_activities.push(ActivityCategory::Travel);standing.destinations=vec![first.to,second.to];
            game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::SetPlan {actor,generation:AuthorityGeneration(1),plan:standing}}).unwrap();let _=game.advance_through(game.now(),1).unwrap();}
        let _=game.advance_through(SimInstant::ZERO,1).unwrap();let progress=game.advance_through(SimInstant::ZERO,1).unwrap();
        assert!(progress.decisions.iter().any(|decision|decision.actor==actor&&decision.result.as_ref().is_ok_and(|report|report.action_failure.is_none())));
        assert_eq!(game.world.players[0].activity.as_ref().unwrap().action,Action::Travel {to:first.to},"explicit_plan={explicit_plan}");
    }
}
#[test]
fn restore_rejects_previous_session_format_before_decoding_world_state() {
    let game=session();let mut checkpoint=game.checkpoint();checkpoint[4..8].copy_from_slice(&1u32.to_le_bytes());
    assert_eq!(GameSession::restore(&game.world.content,&game.world.battle,&checkpoint).unwrap_err(),"session format 1, expected 5");
}

#[test]
fn completion_replays_after_crash_with_partial_act_refusal() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:vec![a2_protocol::Act::Equip {item:ItemId(u32::MAX)}],action:Action::Wait {minutes:1}}}}).unwrap();
    let started_events=advance_collect(&mut game,slot.cutoff);
    let started=started_events.into_iter().find(|event|event.normalized_order==2).expect("accepted turn emits lifecycle evidence");
    let (episode,report)=match started.outcome {LifecycleOutcome::Started {episode,report,..}=>(episode,report),other=>panic!("unexpected lifecycle event {other:?}")};
    assert_eq!(report.act_failures.len(),1);assert_eq!(report.action_failure,None);
    let activity=game.world.players[actor.index()].activity.as_ref().expect("timed action started");assert_eq!(activity.id,episode);
    let mut resumed=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();
    let terminal=advance_collect(&mut resumed,activity.ends.into()).into_iter().find(|event|event.normalized_order==2&&matches!(event.outcome,LifecycleOutcome::Completed {..})).expect("completed evidence resolves the same command");
    let LifecycleOutcome::Completed {episode:completed,report:retained,evidence,..}=terminal.outcome else {panic!("completion carries resolver evidence")};
    assert_eq!(completed,episode);assert_eq!(retained,report);assert_eq!(evidence.action,Action::Wait {minutes:1});
}

#[test]
fn successful_instant_act_remains_visible_when_timed_action_is_refused() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    let before=game.world.players[actor.index()].nerve.course.support_available;
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:vec![a2_protocol::Act::SetSupportAvailability {available:!before}],action:Action::Wait {minutes:0}}}}).unwrap();
    let event=advance_collect(&mut game,slot.cutoff).into_iter().find(|event|event.normalized_order==2).expect("refused turn emits lifecycle evidence");
    assert_eq!(game.world.players[actor.index()].nerve.course.support_available,!before);
    let LifecycleOutcome::Refused {reason:LifecycleRefusal::Turn {report}}=event.outcome else {panic!("the runtime refusal retains the complete turn report")};
    assert!(report.act_failures.is_empty());assert!(report.action_failure.is_some());
}

#[test]
fn input_refusal_and_superseded_intentions_are_typed() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    let first=SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:1}}};
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:2,input:first.clone()}).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:3,input:first}).unwrap();
    let events=advance_collect_batch(&mut game,slot.cutoff);
    assert!(events.iter().any(|event|event.normalized_order==2&&matches!(event.outcome,LifecycleOutcome::Refused {reason:LifecycleRefusal::Superseded})));

    let invalid=NormalizedInput {after:game.position(),at:game.now(),order:4,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:u32::MAX,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:1}}}};
    game.submit_normalized(invalid).unwrap();
    let now=game.now();let event=advance_collect_batch(&mut game,now).into_iter().find(|event|event.normalized_order==4).unwrap_or_else(||panic!("typed refusal was absent at position {} with pending inputs {:?}",game.position(),game.pending_inputs()));
    assert!(matches!(event.outcome,LifecycleOutcome::Refused {reason:LifecycleRefusal::Input {..}}));
}

#[test]
fn applied_is_not_completed_and_group_episode_completion_stays_correlated() {
    let mut game=session();let actor=PlayerId(0);let companion=PlayerId(1);
    let party=PartyId(u32::try_from(game.world.parties.len()).unwrap());
    game.world.parties.push(a2_sim::Party {id:party,leader:actor,members:vec![actor,companion],pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
    game.world.players[actor.index()].party=Some(party);game.world.players[companion.index()].party=Some(party);
    take_control(&mut game,actor,1);
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:1}}}}).unwrap();
    let started_events=advance_collect_batch(&mut game,slot.cutoff);
    assert!(!started_events.iter().any(|event|event.normalized_order==2&&matches!(event.outcome,LifecycleOutcome::Completed {..})));
    assert!(game.world.players[actor.index()].activity.is_some());
    let started=started_events.into_iter().find(|event|event.normalized_order==2).unwrap();
    let LifecycleOutcome::Started {episode,participants,..}=started.outcome else {panic!("group work emits a started event")};
    assert_eq!(participants,vec![actor,companion]);
    let ends=game.world.players[actor.index()].activity.as_ref().unwrap().ends.into();
    let ended=advance_collect_batch(&mut game,ends).into_iter().find(|event|event.normalized_order==2&&matches!(event.outcome,LifecycleOutcome::Completed {..})).unwrap();
    let LifecycleOutcome::Completed {episode:completed,participants:completed_participants,evidence,..}=ended.outcome else {panic!("group work retains completion evidence")};
    assert_eq!(completed,episode);assert_eq!(completed_participants,participants);assert_eq!(evidence.action,Action::Wait {minutes:1});
}

#[test]
fn lifecycle_history_is_actor_scoped_bounded_and_reports_unavailable_cursors() {
    let mut game=session();let actor=PlayerId(0);let mut events=Vec::new();
    for _ in 0..MAX_RETAINED_LIFECYCLE_EVENTS+2 {
        game.emit_lifecycle(0,actor,AuthorityGeneration(0),0,LifecycleOutcome::Immediate {episode:None,report:TurnReport {act_failures:Vec::new(),action_failure:None}},&mut events).unwrap();
    }
    assert_eq!(events.len(),usize::try_from(MAX_RETAINED_LIFECYCLE_EVENTS+2).unwrap());
    assert_eq!(game.lifecycle_events(actor,1,MAX_EVENT_PAGE),Err(LifecycleHistoryError::HistoryUnavailable {after:1,oldest_sequence:3}));
    let page=game.lifecycle_events(actor,2,MAX_EVENT_PAGE).unwrap();
    assert_eq!(page.events.first().unwrap().sequence,3);assert_eq!(page.events.len(),usize::try_from(MAX_EVENT_PAGE).unwrap());assert_eq!(page.next_sequence,66);
    assert!(game.lifecycle_events(PlayerId(1),0,MAX_EVENT_PAGE).unwrap().events.is_empty());
    assert_eq!(game.lifecycle_events(actor,MAX_RETAINED_LIFECYCLE_EVENTS+3,MAX_EVENT_PAGE),Err(LifecycleHistoryError::FutureCursor {after:MAX_RETAINED_LIFECYCLE_EVENTS+3,latest_sequence:MAX_RETAINED_LIFECYCLE_EVENTS+2}));
}
#[test]
fn an_external_attack_caps_supplies_before_the_first_retained_occurrence() {
    let mut game=session();let actor=PlayerId(0);let victim=PlayerId(1);
    let field=game.world.content.locations.iter().find(|location|!location.safe).unwrap().id;
    for player in [actor,victim] {game.world.players[player.index()].body.location=field;}
    let evil=game.world.content.runtime.trait_kind(a2_content::runtime::TraitName::Evil).unwrap();game.world.players[0].sheet.hold(evil,1);
    let remedy=game.world.players[0].larder.pantry.iter().find(|held|game.world.links.consumables[held.kind.index()].is_some()).expect("starting linked combat remedy").kind;
    for player in [actor,victim] {let carried=game.world.players[player.index()].larder.pantry.iter().find(|held|held.kind==remedy).unwrap().clone();game.world.players[player.index()].apothecary.belt=vec![(remedy,carried.grade)];}
    take_control(&mut game,actor,1);let _=game.advance_through(game.now(),1).unwrap();
    let attack=a2_protocol::Act::AttackPlayer {target:victim,situation:a2_protocol::AttackSituation::Evil};
    let mut standing=plan(&game);standing.allowed_activities.push(ActivityCategory::Combat);standing.allowed_acts.push(attack.clone());
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::SetPlan {actor,generation:AuthorityGeneration(1),plan:standing}}).unwrap();let _=game.advance_through(game.now(),1).unwrap();
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:3,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:vec![attack],action:Action::Wait {minutes:1}}}}).unwrap();let _=game.advance_through(game.now(),1).unwrap();
    let progress=game.advance_through(game.now(),1).unwrap();assert!(progress.outcomes.iter().any(|outcome|outcome.order==3&&outcome.stage==InputStage::Applied));
    let encounter=game.world.encounter_for(actor).unwrap();let engine=a2_battle::Battle::try_restore(&game.world.battle,&encounter.engine_snapshot).unwrap();
    assert_eq!(encounter.event_watermark,0,"admission has not published an engine occurrence");assert!(encounter.choices.is_empty());assert!(engine.state().actors[0].items.is_empty(),"no resource allowance admits no supplies");assert!(!engine.state().actors[1].items.is_empty(),"the opponent retains its supplies");
    let restored=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();assert_eq!(restored.digest(),game.digest());
}
#[test]
fn read_hooks_are_parity_neutral_on_a_populated_session() {
    let mut game=session();let actor=PlayerId(0);take_control(&mut game,actor,1);
    let standing=plan(&game);
    game.submit_normalized(NormalizedInput {after:game.position(),at:game.now(),order:2,input:SessionInput::SetPlan {actor,generation:AuthorityGeneration(1),plan:standing}}).unwrap();
    let _=game.advance_through(game.now(),1).unwrap();
    let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:slot.cutoff,order:3,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:2}}}}).unwrap();
    game.submit_normalized(NormalizedInput {after:game.position(),at:SimTime(2).into(),order:4,input:SessionInput::Pause {paused:false}}).unwrap();
    let untouched=game.clone();
    let (hash,snapshot,digest,checkpoint)=(game.world.hash(),game.world.snapshot(),game.digest(),game.checkpoint());
    let controls=game.controls();let slots=game.slots();
    assert_eq!(controls.len(),game.world.players.len());assert!(controls[0].active&&controls[0].plan.is_some());
    assert_eq!(slots.iter().map(|slot|slot.opportunity.clone()).collect::<Vec<_>>(),game.opportunities());
    assert!(game.observed_debits().iter().eq(game.world.wallet_debits.iter()));
    assert_eq!(game.input_log().len(),4);assert_eq!(game.last_order(),4);assert!(game.next_opportunity()>=2);
    assert!(!game.pending_inputs().is_empty());
    let _=(game.turns(),game.encounter_resources(),game.decisions());
    let _=(game.world.fame_totals(),game.world.fame_days(),game.world.goal_events(),game.world.career_events(),game.world.wedding_events());
    assert_eq!(game.world.hash(),hash);assert_eq!(game.world.snapshot(),snapshot);
    assert_eq!(game.digest(),digest);assert_eq!(game.checkpoint(),checkpoint);
    let mut touched=game;let mut reference=untouched;
    finish(&mut touched,SimTime(5).into(),10000);finish(&mut reference,SimTime(5).into(),10000);
    let _=(touched.controls(),touched.turns(),touched.decisions());
    assert_eq!(touched.digest(),reference.digest());assert_eq!(touched.world.hash(),reference.world.hash());
}

fn combat_session()->GameSession {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=2;
    let battle=a2_cardinal::battle::compile_battle(&root).unwrap();
    let mut game=GameSession::new(World::new(&content,&battle,51));let actor=PlayerId(0);let victim=PlayerId(1);
    let field=game.world.content.locations.iter().find(|location|!location.safe).unwrap().id;
    for player in [actor,victim] {game.world.players[player.index()].body.location=field;}
    let evil=game.world.content.runtime.trait_kind(a2_content::runtime::TraitName::Evil).unwrap();game.world.players[0].sheet.hold(evil,1);
    take_control(&mut game,actor,1);
    let report=game.world.apply(actor,Turn {acts:vec![a2_protocol::Act::AttackPlayer {target:victim,situation:a2_protocol::AttackSituation::Evil}],action:Action::Wait {minutes:1}});
    assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());game.refresh_slots();
    for _ in 0..10000 {
        if game.opportunities().iter().any(|slot|slot.actor==actor&&slot.encounter.is_some()&&slot.cutoff>game.now()) {return game;}
        game.advance_through(SimTime(5).into(),1).unwrap();
    }
    panic!("combat did not offer an advance intention");
}

fn offered_combat_turn(game:&GameSession)->(Opportunity,Turn) {
    let actor=PlayerId(0);let slot=game.opportunities().into_iter().find(|slot|slot.actor==actor&&slot.encounter.is_some()).unwrap();
    let request=game.observe(actor).unwrap().battle.unwrap();
    let (option,offered)=request.options.iter().enumerate().find(|(_,option)|!option.sources.is_empty()&&!request.target_groups[option.target_group as usize].is_empty()).unwrap();
    let target=request.target_groups[offered.target_group as usize][0].actor;
    (slot,Turn {acts:Vec::new(),action:Action::BattleMove {option:u32::try_from(option).unwrap(),instance:offered.sources[0].instance,target,aim:None}})
}

#[test]
fn advance_combat_intention_survives_checkpoint_and_applies_only_at_readiness() {
    let mut game=combat_session();let (slot,turn)=offered_combat_turn(&game);let actor=PlayerId(0);
    assert!(slot.opened<slot.cutoff);let before=game.now();
    game.submit_normalized(NormalizedInput {at:before,after:game.position(),order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn}}).unwrap();
    let admitted=game.advance_through(before,1).unwrap();assert!(admitted.outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Scheduled));
    assert!(!admitted.outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Applied));
    assert!(matches!(game.turns.get(&slot.id).unwrap().decision,QueuedDecision::Combat {..}));
    let mut restored=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();assert_eq!(restored.digest(),game.digest());
    let mut observed=Vec::new();
    for current in [&mut game,&mut restored] {
        let mut outcomes=Vec::new();let mut events=Vec::new();
        loop {let progress=current.advance_through(slot.cutoff,1).unwrap();outcomes.extend(progress.outcomes);events.extend(progress.lifecycle_events);if !progress.more_due {break;}}
        assert!(outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Applied&&outcome.at==slot.cutoff));
        assert!(events.iter().any(|event|event.normalized_order==2&&matches!(event.outcome,LifecycleOutcome::Immediate {..})));
        observed.push(current.digest());
    }
    assert_eq!(observed[0],observed[1]);assert!(game.world.encounter_for(actor).unwrap().choices.len()>0);
}

#[test]
fn invalidated_combat_context_refuses_the_queued_intention() {
    let mut game=combat_session();let (slot,turn)=offered_combat_turn(&game);let actor=PlayerId(0);
    for field in 0..3 {
        let mut stale=slot.encounter.clone().unwrap();match field {0=>stale.clock=stale.clock.checked_add(1).unwrap(),1=>stale.clock_generation+=1,_=>stale.ready_tick+=1};
        assert_eq!(game.world.live_battle_intent(actor,&stale,&turn).unwrap_err(),"stale encounter clock context");
        let mut corrupt=game.clone();corrupt.slots.iter_mut().find(|held|held.opportunity.id==slot.id).unwrap().opportunity.encounter=Some(stale);
        assert_eq!(GameSession::restore(&corrupt.world.content,&corrupt.world.battle,&corrupt.checkpoint()).unwrap_err(),"combat opportunity clock context violated");
    }
    game.submit_normalized(NormalizedInput {at:game.now(),after:game.position(),order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn}}).unwrap();game.advance_through(game.now(),1).unwrap();
    let encounter=game.world.encounter_for(actor).unwrap();let id=encounter.id;
    game.world.active_encounters.iter_mut().find(|encounter|encounter.id==id).unwrap().generation+=1;
    game.refresh_slots();let mut outcomes=Vec::new();let mut events=Vec::new();game.discard_orphaned_turns(&mut outcomes,&mut events).unwrap();
    assert!(outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Rejected));
    assert!(events.iter().any(|event|event.normalized_order==2&&matches!(event.outcome,LifecycleOutcome::Refused {reason:LifecycleRefusal::Input {..}})));
    assert!(game.turns.is_empty());
}

#[test]
fn combat_legality_change_reports_typed_doctrine_fallback_after_restore() {
    let mut game=combat_session();let (slot,turn)=offered_combat_turn(&game);let actor=PlayerId(0);
    game.submit_normalized(NormalizedInput {at:game.now(),after:game.position(),order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn}}).unwrap();game.advance_through(game.now(),1).unwrap();
    let QueuedDecision::Combat {intent,..}=&game.turns[&slot.id].decision else {panic!("queued native combat intention");};
    let context=slot.encounter.as_ref().unwrap();let encounter=game.world.encounter_for(actor).unwrap();let id=encounter.id;
    let engine=a2_battle::Battle::try_restore(&game.world.battle,&encounter.engine_snapshot).unwrap();let mut changed=engine.state().clone();
    changed.actors[0].abilities[intent.instance.index()].ready_at=context.ready_tick+1;
    let frame=postcard::to_extend(&changed,encounter.engine_snapshot[..40].to_vec()).unwrap();a2_battle::Battle::try_restore(&game.world.battle,&frame).unwrap();
    game.world.active_encounters.iter_mut().find(|encounter|encounter.id==id).unwrap().engine_snapshot=frame;game.refresh_slots();
    assert!(game.slots.iter().any(|held|held.opportunity.id==slot.id));
    let mut game=GameSession::restore(&game.world.content,&game.world.battle,&game.checkpoint()).unwrap();
    let mut outcomes=Vec::new();let mut events=Vec::new();
    loop {let progress=game.advance_through(slot.cutoff,1).unwrap();outcomes.extend(progress.outcomes);events.extend(progress.lifecycle_events);if !progress.more_due {break;}}
    assert!(outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Rejected));
    assert!(!outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Applied));
    assert!(events.iter().any(|event|event.normalized_order==2&&matches!(event.outcome,LifecycleOutcome::Refused {reason:LifecycleRefusal::CombatFallback {..}})));
    assert!(game.world.active_encounters.iter().any(|encounter|encounter.id==id&&!encounter.choices.is_empty()));
}

#[test]
fn combat_intention_admitted_at_cutoff_precedes_ordinary_readiness_settlement() {
    let mut game=combat_session();let (slot,turn)=offered_combat_turn(&game);let actor=PlayerId(0);
    game.submit_normalized(NormalizedInput {at:slot.cutoff,after:game.position(),order:2,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn:turn.clone()}}).unwrap();
    let mut outcomes=Vec::new();
    loop {let progress=game.advance_through(slot.cutoff,1).unwrap();outcomes.extend(progress.outcomes);if !progress.more_due {break;}}
    assert!(outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Scheduled));
    assert!(outcomes.iter().any(|outcome|outcome.order==2&&outcome.stage==InputStage::Applied&&outcome.at==slot.cutoff));
    game.submit_normalized(NormalizedInput {at:slot.cutoff,after:game.position(),order:3,input:SessionInput::Act {actor,generation:AuthorityGeneration(1),opportunity:slot.id,turn}}).unwrap();
    let late=game.advance_through(slot.cutoff,1).unwrap();assert!(late.outcomes.iter().any(|outcome|outcome.order==3&&outcome.stage==InputStage::Rejected));
}
