//! Boundary behavior of persisted numeric owners through their real mutation paths.
use a2_base::{ids::*, Part, SimTime, Stock};
use a2_protocol::{Act, Action, Failure, Turn};
use crate::ledger::{Ledger, Loss, MoneySink, MoneySource, Service, Source};
use crate::{Controller, EventKind, World};

fn fixture_world()->World {
    let content=crate::tests::fixture();
    let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
    world.queue.clear();world.decision_queue.clear();world
}
fn wait()->Turn {Turn {acts:Vec::new(),action:Action::Wait {minutes:1}}}
fn panic_text(run:impl FnOnce())->String {
    let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).expect_err("numeric boundary must fail");
    panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|message|(*message).to_owned())).expect("panic has a diagnostic")
}

#[test]
fn numeric_envelope_every_flow_mutator_accepts_max_and_rejects_the_next_unit() {
    type Add=fn(&mut Ledger,u64);
    let adds:[Add;13]=[
        |l,n|l.item_source(ItemKindId(0),Source::Birth,n),
        |l,n|l.item_loss(ItemKindId(0),Loss::Used,n),
        |l,n|l.stock_source(Stock::ALL[0],Source::Found,n),
        |l,n|l.stock_loss(Stock::ALL[0],Loss::Used,n),
        |l,n|l.part_source(Part::ALL[0],Source::Made,n),
        |l,n|l.part_loss(Part::ALL[0],Loss::Used,n),
        |l,n|l.money_source(MoneySource::Birth,n),
        |l,n|l.money_sink(MoneySink::Goods,n),
        |l,n|l.service(Service::Beds,n),
        |l,n|l.item_bought(ItemKindId(0),n),
        |l,n|l.item_sold(ItemKindId(0),n),
        |l,n|l.stock_bought(Stock::ALL[0],n),
        |l,n|l.stock_sold(Stock::ALL[0],n),
    ];
    for add in adds {
        let mut ledger=Ledger::new(1);add(&mut ledger,u64::MAX-1);add(&mut ledger,1);
        assert_eq!(panic_text(||add(&mut ledger,1)),"flow counter overflow");
    }
}

#[test]
fn numeric_envelope_flow_totals_check_between_categories() {
    let mut flow=crate::ledger::Flow::default();flow.sources[0]=u64::MAX;
    assert_eq!(flow.entered(),u64::MAX);flow.sources[1]=1;
    assert_eq!(panic_text(||{flow.entered();}),"flow total overflow");
    flow.losses[0]=u64::MAX;assert_eq!(flow.left(),u64::MAX);flow.losses[1]=1;
    assert_eq!(panic_text(||{flow.left();}),"flow total overflow");
}

#[test]
fn numeric_envelope_scheduler_sequence_exhaustion_is_fatal() {
    let mut world=fixture_world();world.seq=u64::MAX-1;
    world.schedule(world.time,EventKind::Wake {player:PlayerId(0),generation:0});
    assert_eq!(world.seq,u64::MAX);
    assert_eq!(panic_text(||world.schedule(world.time,EventKind::DayStart)),"scheduler sequence exhausted");
}

#[test]
fn numeric_envelope_episode_and_wake_generation_exhaustion_are_fatal() {
    let mut world=fixture_world();world.next_episode=u32::MAX-1;world.players[0].wake_gen=u32::MAX-1;
    assert_eq!(world.apply(PlayerId(0),wait()).action_failure,None);
    assert_eq!(world.next_episode,u32::MAX);assert_eq!(world.players[0].wake_gen,u32::MAX);
    world.players[0].activity=None;
    assert_eq!(panic_text(||{world.apply(PlayerId(0),wait());}),"episodes exhausted");
    let mut world=fixture_world();world.players[0].wake_gen=u32::MAX;
    assert_eq!(panic_text(||{world.apply(PlayerId(0),wait());}),"wake generations exhausted");
}

#[test]
fn numeric_envelope_pantry_and_parts_refuse_overflow_before_mutation() {
    let mut world=fixture_world();let who=PlayerId(0);let kind=ItemKindId(1);
    assert_eq!(world.add_graded(who,kind,2,u16::MAX-1,None),Ok(()));
    assert_eq!(world.add_graded(who,kind,2,1,None),Ok(()));
    assert_eq!(world.add_graded(who,kind,2,1,None),Err(Failure::InvalidParams));
    assert_eq!(world.players[0].larder.pantry[0].qty,u16::MAX);
    for &part in Part::ALL {
        assert_eq!(world.add_parts(who,part,u8::MAX-1,None),Ok(()));
        assert_eq!(world.add_parts(who,part,1,None),Ok(()));
        assert_eq!(world.add_parts(who,part,1,None),Err(Failure::InvalidParams));
        assert_eq!(world.players[0].making.parts[part.index()],u8::MAX);
    }
}

#[test]
fn numeric_envelope_wallet_sale_accepts_last_col_and_refuses_overflow() {
    let mut world=fixture_world();let item=ItemKindId(1);
    world.players[0].inventory.insert(item,2);
    let payment=world.content.items[item.index()].sell_price;
    world.players[0].wallet=u32::MAX-u32::from(payment);
    let sell=||Turn {acts:vec![Act::Sell {vendor:VendorId(0),item,qty:1}],action:Action::Wait {minutes:1}};
    assert_eq!(world.apply(PlayerId(0),sell()).act_failures,Vec::new());
    assert_eq!(world.players[0].wallet,u32::MAX);world.players[0].activity=None;
    assert_eq!(world.apply(PlayerId(0),sell()).act_failures,vec![(0,Failure::InvalidParams)]);
    assert_eq!(world.players[0].wallet,u32::MAX);assert_eq!(world.players[0].inventory[&item],1);
}

#[test]
fn numeric_envelope_shop_dealings_keep_existing_saturation() {
    let mut world=fixture_world();let who=PlayerId(0);let kind=a2_content::ItemKind::Consumable;
    world.note_spent(who,kind,u32::MAX);world.note_spent(who,kind,1);
    world.note_earned(who,kind,u32::MAX);world.note_earned(who,kind,1);
    assert_eq!(world.players[0].making.dealings.spent_on(kind),u32::MAX);
    assert_eq!(world.players[0].making.dealings.earned_from(kind),u32::MAX);
}

#[test]
fn numeric_envelope_gate_cells_and_derived_denominators_are_checked() {
    use crate::instrumentation::{DecisionTallies,Reason,Stage,Tallies};
    let stage=Stage::ResolverAction;let mut tallies=Tallies::new(1);
    tallies.note_amount(stage,Some(BossId(0)),Ok(()),u64::MAX);
    assert_eq!(tallies.count(stage).attempts,u64::MAX);
    assert_eq!(tallies.boss(BossId(0),stage).attempts,u64::MAX);
    assert_eq!(panic_text(||tallies.note(stage,None,Ok(()))),"gate count overflow");
    let mut tallies=Tallies::new(0);tallies.note_amount(stage,None,Ok(()),u64::MAX);
    tallies.note(stage,None,Err(Reason::NoRoom));
    assert_eq!(panic_text(||{tallies.count(stage);}),"gate denominator overflow");
    let local=DecisionTallies::default();local.note_amount(stage,None,Ok(()),u32::MAX);
    assert_eq!(panic_text(||local.note(stage,None,Ok(()))),"decision gate count overflow");
}

#[test]
fn numeric_envelope_diary_day_exhaustion_has_its_own_failure() {
    let mut world=fixture_world();let day=u32::from(u16::MAX)+1;
    world.time=SimTime(day*1440-a2_base::time::T0_MINUTE_OF_DAY);
    world.players[0].controller=Controller::External(0);
    world.decision_queue.push(PlayerId(0));
    assert!(panic_text(||world.run_until(world.time)).starts_with("a run's days fit a day mark"));
}

#[test]
fn numeric_envelope_night_identity_exhaustion_is_checked() {
    use a2_base::time::{MINUTES_PER_DAY,T0_MINUTE_OF_DAY};
    let last=SimTime((u32::from(u16::MAX)-1)*MINUTES_PER_DAY+719-T0_MINUTE_OF_DAY);
    let _=crate::life::home::night_of(last);
    assert_eq!(panic_text(||{crate::life::home::night_of(last.plus_minutes(1));}),"a world's nights fit");
}

#[test]
fn numeric_envelope_player_holdings_preserve_full_wallets() {
    let mut world=fixture_world();for player in &mut world.players {player.wallet=u32::MAX;}
    assert_eq!(world.ledger_holdings().col,u64::from(u32::MAX)*world.players.len() as u64);
}

#[test]
fn numeric_envelope_personal_stats_check_before_downstream_clamps() {
    use a2_content::stats::{modified,ModifierDef,ModifierKind,Stat};
    let flat=[ModifierDef {stat:Stat::Carry,kind:ModifierKind::Flat,amount:1,per_level:false}];
    assert_eq!(modified(Stat::Carry,i32::MAX-1,2,[(&flat[..],1)]),i32::MAX);
    assert!(panic_text(||{modified(Stat::Carry,i32::MAX,2,[(&flat[..],1)]);}).starts_with("a modified stat fits"));
    let down=[ModifierDef {stat:Stat::Carry,kind:ModifierKind::Flat,amount:-1,per_level:false}];
    assert_eq!(modified(Stat::Carry,i32::MIN+1,2,[(&down[..],1)]),i32::MIN);
    assert!(panic_text(||{modified(Stat::Carry,i32::MIN,2,[(&down[..],1)]);}).starts_with("a modified stat fits"));
}

#[test]
fn numeric_envelope_cognition_review_counter_checks_the_last_decision() {
    let world=fixture_world();let before=world.observe(PlayerId(0));let after=crate::mind::Mind::default().into_status();
    let mut metrics=crate::cognition_metrics::CognitionMetrics::default();metrics.decisions=u32::MAX-1;
    crate::cognition_metrics::record_review(&mut metrics,&before,&after,world.time,false);
    assert_eq!(metrics.decisions,u32::MAX);
    assert_eq!(panic_text(||crate::cognition_metrics::record_review(&mut metrics,&before,&after,world.time,false)),"decision count overflow");
}

#[test]
fn numeric_envelope_cognition_episode_checks_lifetime_and_day_accumulation() {
    let world=fixture_world();let mind=crate::mind::Mind::default();
    let activity=crate::Activity {id:EpisodeId(0),action:Action::Wait {minutes:1},started:SimTime::ZERO,ends:SimTime(1),attribution:Default::default(),expedition:None};
    let mut metrics=crate::cognition_metrics::CognitionMetrics::default();metrics.waking_minutes=u64::MAX-1;
    crate::cognition_metrics::record_episode(&mut metrics,&activity,SimTime(1),&mind,&world.content);
    assert_eq!(metrics.waking_minutes,u64::MAX);
    assert_eq!(panic_text(||crate::cognition_metrics::record_episode(&mut metrics,&activity,SimTime(1),&mind,&world.content)),"waking time overflow");
    let mut metrics=crate::cognition_metrics::CognitionMetrics::default();metrics.current_day=Some(0);
    metrics.days.push(crate::cognition_metrics::DayPersistence {day:0,waking_minutes:u32::MAX-1,longest_intention_minutes:0});
    crate::cognition_metrics::record_episode(&mut metrics,&activity,SimTime(1),&mind,&world.content);
    assert_eq!(metrics.days[0].waking_minutes,u32::MAX);
    assert_eq!(panic_text(||crate::cognition_metrics::record_episode(&mut metrics,&activity,SimTime(1),&mind,&world.content)),"daily time overflow");
}

#[test]
fn numeric_envelope_stress_delta_does_not_silently_clip_the_history() {
    let mut world=fixture_world();world.players[0].nerve.stress=u16::MAX;
    world.ease_nerve(PlayerId(0),0);assert_eq!(world.players[0].nerve.stress,u16::MAX);
    assert!(panic_text(||world.ease_nerve(PlayerId(0),u16::MAX)).contains("stress delta fits"));
}

#[test]
fn numeric_envelope_expedition_identity_and_takings_boundaries() {
    let mut world=fixture_world();let who=PlayerId(0);world.expedition_count=u32::MAX-1;
    world.begin_expedition(who,&[who],LocationId(0));
    assert_eq!(world.expedition_count,u32::MAX);
    world.expedition_takings(who,u32::MAX);world.expedition_takings(who,1);
    assert_eq!(world.expeditions[0].tally.col,u32::MAX);
    world.players[0].expedition=None;
    assert_eq!(panic_text(||world.begin_expedition(who,&[who],LocationId(0))),"expeditions fit");
}

#[test]
fn numeric_envelope_trip_identity_accepts_last_trip_and_then_fails_before_mutation() {
    let mut world=fixture_world();world.players[0].apothecary.trips=u16::MAX-1;
    world.departed(PlayerId(0));assert_eq!(world.players[0].apothecary.trips,u16::MAX);
    assert_eq!(panic_text(||world.departed(PlayerId(0))),"trip identity exhausted");
    assert_eq!(world.players[0].apothecary.trips,u16::MAX);
}

#[test]
fn numeric_envelope_next_trip_observation_never_matches_a_wrapped_old_marker() {
    let mut world=fixture_world();world.players[0].apothecary.trips=u16::MAX;
    world.players[0].apothecary.packed_for=0;
    assert_eq!(panic_text(||{world.observe_pack(&world.players[0]);}),"trip identity exhausted");
}

#[test]
fn numeric_envelope_packing_for_an_exhausted_trip_fails_before_replacing_the_belt() {
    let mut content=crate::tests::fixture();content.apothecary.belt_places=1;
    let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);
    world.players[0].apothecary.trips=u16::MAX;
    world.players[0].apothecary.belt=vec![(ItemKindId(1),2)];
    let before=world.players[0].apothecary.clone();
    assert_eq!(panic_text(||{let _=world.hang_belt(PlayerId(0),&[]);}),"trip identity exhausted");
    assert_eq!(world.players[0].apothecary,before);
}

fn market_world()->(World,crate::FactKey) {
    let mut content=crate::tests::fixture();let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());
    content.facts.push(a2_content::FactKindDef {id:kind,name:"market-price".into(),args:vec![a2_content::FactType::Item],value:a2_content::FactType::Col,secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("market-price".into()),track:false,floor:0,cap:256});
    (World::new(&content,&a2_battle::BattlePack::default(),7),crate::FactKey {kind,a:0,b:0})
}

#[test]
fn numeric_envelope_market_mean_accepts_full_unsigned_samples_when_mean_fits() {
    let (mut world,key)=market_world();
    assert_eq!(world.truth(&key),None);
    world.market[0]=vec![0,u32::MAX];
    assert_eq!(world.truth(&key),Some(i32::MAX));
}

#[test]
fn numeric_envelope_market_mean_rejects_signed_boundary_overflow() {
    let (mut world,key)=market_world();world.market[0]=vec![1,u32::MAX];
    assert!(panic_text(||{world.truth(&key);}).starts_with("market price fits belief"));
    world.market[0]=vec![u32::MAX];
    assert!(panic_text(||{world.truth(&key);}).starts_with("market price fits belief"));
}

#[test]
fn numeric_envelope_every_nerve_hold_and_break_counter_rejects_overflow() {
    let template=crate::tests::shipped_pack().nerve_entries.first().expect("shipped nerve outcomes").clone();
    for held in [false,true] {for level in 1..=5 {
        let mut world=fixture_world();let mut row=template.clone();row.held=held;row.level=level;
        let counters=if held {&mut world.players[0].nerve.course.holds}else{&mut world.players[0].nerve.course.breaks};
        counters[usize::from(level-1)]=u16::MAX;
        assert_eq!(panic_text(||world.nerve_mark_outcome(PlayerId(0),&row,StressCauseId(0),None)),"nerve test counter exhausted");
        let counters=if held {world.players[0].nerve.course.holds}else{world.players[0].nerve.course.breaks};
        assert_eq!(counters[usize::from(level-1)],u16::MAX);
    }}
}

#[test]
fn numeric_envelope_injury_and_unknown_episode_counters_check_the_last_unit() {
    for unknown in [false,true] {
        let mut world=fixture_world();
        let activity=crate::Activity {id:EpisodeId(0),action:Action::Wait {minutes:1},started:SimTime::ZERO,ends:SimTime(1),attribution:crate::EpisodeAttribution {known:!unknown,..Default::default()},expedition:None};
        if unknown {world.misinformation_metrics.unknown_episodes=u32::MAX-1;}else{world.misinformation_metrics.injured_episodes=u32::MAX-1;}
        world.players[0].activity=Some(activity.clone());world.record_combat_injury(PlayerId(0),1);
        let count=if unknown {world.misinformation_metrics.unknown_episodes}else{world.misinformation_metrics.injured_episodes};
        assert_eq!(count,u32::MAX);world.players[0].activity=Some(activity);
        let message=if unknown {"unknown episode count exhausted"}else{"injured episode count exhausted"};
        assert_eq!(panic_text(||world.record_combat_injury(PlayerId(0),1)),message);
    }
}
