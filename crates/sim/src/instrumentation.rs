//! Passive gate tallies; the types live with the model so decisions can fill them.
pub use a2_model::instrumentation::*;
use a2_base::ids::BossId;

pub(crate) fn action_gate(world:&crate::World,id:a2_base::ids::PlayerId,action:&a2_protocol::Action)->Option<(Stage,Option<BossId>)> {
    use a2_protocol::Action;
    let player=world.players.get(id.index())?;
    match action {
        Action::Travel {to} if world.content.locations.get(to.index()).is_some_and(|_|world.content.runtime.floor_of(*to)>world.content.runtime.floor_of(player.body.location))=>Some((Stage::AscentDeparture,None)),
        Action::Make {..}=>Some((Stage::MakingStation,None)),
        Action::Treat {..}=>Some((Stage::TreatmentBegun,None)),
        Action::FightBoss=>Some((Stage::BossFightReady,world.content.bosses.iter().find(|boss|boss.location==player.body.location).map(|boss|boss.id))),
        _=>None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::BossId;
    use a2_protocol::Failure;
    #[test]
    fn boss_gate_counts_have_exact_units_and_keep_each_boss_separate() {
        let mut tallies=Tallies::new(2);
        tallies.note(Stage::BossMuster,Some(BossId(0)),Err(Reason::TooFewPresent));
        tallies.note(Stage::BossMuster,Some(BossId(1)),Ok(()));
        let all=tallies.count(Stage::BossMuster);
        assert_eq!((all.attempts,all.passed,all.refused(Reason::TooFewPresent)),(2,1,1));
        assert_eq!(tallies.boss(BossId(0),Stage::BossMuster).passed,0);
        assert_eq!(tallies.boss(BossId(1),Stage::BossMuster).passed,1);
    }
    #[test]
    fn decision_collection_is_transient_and_merge_preserves_gate_totals() {
        let mut local=DecisionTallies::default();
        local.note(Stage::HousingCandidate,None,Err(Reason::InsufficientCol));
        local.note(Stage::HousingCandidate,None,Ok(()));
        let mut tallies=Tallies::new(0);tallies.merge(&mut local);tallies.merge(&mut local);
        assert_eq!((tallies.count(Stage::HousingCandidate).attempts,tallies.count(Stage::HousingCandidate).passed),(2,1));
        tallies.validate(0).unwrap();
    }
    #[test]
    fn recycled_collection_clears_counts_and_clones_keep_no_working_values() {
        let mut scratch=DecisionScratch::default();let mut local=scratch.take();
        local.note(Stage::BossMuster,Some(BossId(0)),Err(Reason::TooFewPresent));
        let mut tallies=Tallies::new(1);tallies.merge(&mut local);scratch.put(local);
        assert!(scratch.backing()>0);assert_eq!(scratch.clone().backing(),0);
        let mut local=scratch.take();local.note(Stage::BossMuster,Some(BossId(0)),Ok(()));
        tallies.merge(&mut local);scratch.put(local);
        assert_eq!((tallies.count(Stage::BossMuster).attempts,tallies.count(Stage::BossMuster).passed),(2,1));
        assert_eq!(tallies.boss(BossId(0),Stage::BossMuster).refused(Reason::TooFewPresent),1);
    }
    #[test]
    fn external_rejections_and_snapshot_restore_keep_the_same_tallies() {
        use a2_base::ids::{PlayerId,LocationId};use a2_protocol::{Action,Turn,Failure};
        let content=crate::tests::fixture();let battle=a2_battle::BattlePack::default();let mut world=crate::World::new(&content,&battle,7);world.queue.clear();world.players[0].controller=crate::Controller::External(0);
        let report=world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1000)}});
        assert_eq!(report.action_failure,Some(Failure::UnknownRoute));assert_eq!(world.tallies.count(Stage::ResolverAction).refused(Reason::UnknownRoute),1);
        let restored=crate::World::restore(&content,&battle,&world.snapshot()).unwrap();assert_eq!(restored.tallies,world.tallies);assert_eq!(restored.hash(),world.hash());assert_eq!(crate::world::SAVE_FORMAT,83);
    }
    #[test]
    fn unknown_boss_input_records_rejection_without_boss_attribution() {
        use a2_base::{SimTime,ids::{PlayerId,LocationId}};use a2_protocol::{Action,Act,Proposal,Turn,Window};
        let content=crate::tests::fixture();let mut world=crate::World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let report=world.apply(PlayerId(0),Turn {acts:vec![Act::AnnounceRaid {boss:BossId(500),at:LocationId(0),window:Window {start:SimTime(10),end:SimTime(20)}},Act::Propose {to:PlayerId(1),proposal:Proposal::RaidSignup {boss:BossId(500)},via:None}],action:Action::Wait {minutes:1}});
        assert_eq!(report.act_failures,vec![(0,Failure::InvalidParams),(1,Failure::TargetUnavailable)]);
        assert_eq!(world.tallies.count(Stage::BossSignup).refused(Reason::TargetUnavailable),1);assert_eq!(world.tallies.count(Stage::ResolverAct).attempts,2);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn tracing_native_decisions_preserves_both_behavior_and_gate_counts() {
        use a2_base::{SimTime,ids::PlayerId};
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.count=16u16.max(u16::try_from(content.cast_present().count()).unwrap());content.resolve_runtime().unwrap();
        let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
        let mut plain=crate::World::new(&content,&battle,1);let mut traced=plain.clone();traced.trace_player=Some(PlayerId(0));
        plain.run_until(SimTime(360));traced.run_until(SimTime(360));
        assert_eq!(plain.tallies,traced.tallies);assert_eq!(plain.hash(),traced.hash());assert!(!traced.traces.is_empty());
        println!("tally_inline_bytes={} tally_state_bytes={} tally_snapshot_bytes={} scratch_inline_bytes={} collector_inline_bytes={} scratch_backing_bytes={} instrumentation_state_bytes={} world_state_bytes={}",std::mem::size_of::<Tallies>(),plain.tallies.state_bytes(),postcard::to_allocvec(&plain.tallies).unwrap().len(),std::mem::size_of::<DecisionScratch>(),std::mem::size_of::<DecisionTallies>(),plain.decision_scratch.backing(),plain.instrumentation_state_bytes(),crate::memory::state_allocation_bound(&plain));
        plain.validate_invariants().unwrap();traced.validate_invariants().unwrap();
    }

    #[test]
    fn disposition_counts_are_transactions_and_do_not_invent_fungible_made_origin() {
        use a2_base::ids::{PlayerId,ItemKindId,VendorId};use a2_protocol::{Action,Act,Turn};
        let content=crate::tests::fixture();let mut world=crate::World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let made=world.create_item(ItemKindId(0),PlayerId(0), crate::ledger::Source::Birth);world.items[made.index()].maker=Some(PlayerId(0));
        let report=world.apply(PlayerId(0),Turn {acts:vec![Act::Sell {vendor:VendorId(0),item:ItemKindId(0),qty:1}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty());assert_eq!(world.tallies.count(Stage::MadeSold).passed,1);assert_eq!(world.tallies.count(Stage::ItemsSold).passed,1);
        let second=world.create_item(ItemKindId(0),PlayerId(1), crate::ledger::Source::Birth);world.items[second.index()].maker=Some(PlayerId(1));
        world.transfer_item(second,crate::ItemOwner::Player(PlayerId(0)));world.transfer_item(second,crate::ItemOwner::Player(PlayerId(1)));
        assert_eq!(world.tallies.count(Stage::MadeTransferred).passed,2,"two transactions, one item");
        world.validate_invariants().unwrap();
    }

}
