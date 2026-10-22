use super::*;
pub(crate) fn world()->World {
    let mut content=crate::tests::fixture();content.population.count=3;content.names.push("Third".into());
    content.bands=a2_content::BandRules {loot:GroupLoot::ByTurn,names:vec!["Company".into()],epithets:vec!["of the Mill".into(),"of the Well".into()],dues:1,store_places:120,invitation_affinity:100,leave_affinity:-350,reserve_col:60};
    for name in ["band-founded","group-joined","group-left","group-dues","group-dues-broken","group-policy-changed","purse-given","purse-paid","group-stored","group-taken","group-loot-carried","group-loot-changed","group-dissolved"] {
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:450,schema:crate::tests::shipped_schema(name),consequences:Vec::new(),magnitude_curve:None});
    }
    for name in ["commitment-kept","commitment-broken","withdrew-in-advance","refused-my-proposal"] {content.rel_rules.push(a2_content::RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:0,familiarity:0,memory:false});}
    World::new(&content,&a2_battle::BattlePack::default(),7)
}
pub(crate) fn accept(world:&mut World,from:PlayerId,to:PlayerId) {
    world.propose(from,to,Proposal::Membership,None).unwrap();
    let message=*world.players[to.index()].standing.inbox.last().unwrap();
    world.reply(to,message,true).unwrap();
}
#[test]
fn accepting_membership_founds_a_persistent_band_and_retains_its_commitment() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let group=world.players[0].group.unwrap().group;
    assert_eq!(world.groups[group.index()].members,[PlayerId(0),PlayerId(1)]);
    assert_eq!(world.players[1].group.unwrap().group,group);
    world.leave_party(PlayerId(0));
    assert_eq!(world.groups[group.index()].members.len(),2);
    let membership=world.players[1].group.unwrap().commitment;
    assert_eq!(world.standing.commitments.get(membership.index()).expect("commitment ID is valid").phase,CPhase::Open);
    world.validate_invariants().unwrap();
}
#[test]
fn dues_transfer_money_and_insufficient_col_breaks_only_that_weeks_obligation() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let total=world.ledger_holdings().col;world.move_clock(world.time.plus_minutes(7*1440));world.queue.clear();
    let due=12u32;world.groups[0].dues=1;world.note_group_earnings(PlayerId(0),120);world.note_group_earnings(PlayerId(1),120);
    let poorer=PlayerId(1);let excess=world.players[1].wallet;world.players[1].wallet=0;world.players[0].wallet+=excess;
    world.day_groups();assert_eq!(world.groups[0].purse,due);
    assert_eq!(world.ledger_holdings().col,total);
    assert!(world.groups[0].ledger.iter().any(|entry|entry.who==poorer&&entry.kind==LedgerKind::DuesBroken));
    assert_eq!(world.standing.commitments.get(world.players[1].group.unwrap().commitment.index()).expect("commitment ID is valid").phase,CPhase::Open);
    world.validate_invariants().unwrap();
}
#[test]
fn a_band_outlasts_a_member_and_leave_has_a_terminal_receipt() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));accept(&mut world,PlayerId(0),PlayerId(2));
    let promise=world.players[1].group.unwrap().commitment;
    world.leave_group(PlayerId(1),GroupLeaveReason::Cost).unwrap();
    assert!(world.players[1].group.is_none());assert_eq!(world.groups[0].members,[PlayerId(0),PlayerId(2)]);
    assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations.iter().find(|o|o.who==PlayerId(1)).unwrap().status,OStatus::Withdrawn);
    world.players[0].body.hp=0;world.die(PlayerId(0),LocationId(0),&[],&[],&[],DeathCause::Unknown);
    assert_eq!(world.groups[0].leader,Some(PlayerId(2)));assert!(world.groups[0].dissolved.is_none());
    assert_eq!(world.groups[0].ledger.last().unwrap().reason,Some(GroupLeaveReason::Death));
    world.validate_invariants().unwrap();
}
#[test]
fn failed_store_transfers_leave_money_goods_and_ownership_untouched() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let item=world.players[0].weapon.unwrap();
    world.group_stow(PlayerId(0),&Bundle {goods:vec![Good::Item {item}]}).unwrap();
    assert_eq!(world.items[item.index()].owner,ItemOwner::Group(GroupId(0)));
    let before=world.snapshot();
    assert!(world.group_take(PlayerId(1),&Bundle {goods:vec![Good::Item {item},Good::Item {item}]}).is_err());
    assert_eq!(world.snapshot(),before);
    world.group_take(PlayerId(1),&Bundle {goods:vec![Good::Item {item}]}).unwrap();
    assert_eq!(world.items[item.index()].owner,ItemOwner::Player(PlayerId(1)));
    world.validate_invariants().unwrap();
}
#[test]
fn dues_are_a_share_of_earnings_after_joining_and_do_not_charge_birth_money() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    world.groups[0].dues=2;
    world.note_group_earnings(PlayerId(0),119);
    world.time=world.time.plus_minutes(7*1440);world.queue.clear();
    world.day_groups();assert_eq!(world.groups[0].purse,23);
    world.day_groups();assert_eq!(world.groups[0].purse,23);
    assert_eq!(world.players[0].group.unwrap().earnings,0);
}
#[test]
fn purse_and_policy_verbs_enforce_authority_and_conserve_col() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let before=world.snapshot();
    assert_eq!(world.group_policy(PlayerId(1),2,GroupLoot::ByClaim),Err(Failure::InvalidParams));
    assert_eq!(world.pay_from_purse(PlayerId(1),PlayerId(2),1),Err(Failure::InvalidParams));
    assert_eq!(world.snapshot(),before);
    world.give_purse(PlayerId(1),40).unwrap();world.pay_from_purse(PlayerId(0),PlayerId(2),15).unwrap();
    assert_eq!(world.groups[0].purse,25);world.group_policy(PlayerId(0),2,GroupLoot::ByClaim).unwrap();
    assert_eq!(world.groups[0].dues,2);assert_eq!(world.groups[0].loot,GroupLoot::ByClaim);world.validate_invariants().unwrap();
}
#[test]
fn rejected_membership_is_atomic_and_bands_hold_no_more_than_six() {
    let mut world=world();let mut content=world.content.as_ref().clone();content.population.count=7;content.names=(0..7).map(|id|format!("Person {id}")).collect();
    world=World::new(&content,&a2_battle::BattlePack::default(),7);
    for id in 1..6 {accept(&mut world,PlayerId(0),PlayerId(id));}
    let before=world.snapshot();assert_eq!(world.propose(PlayerId(0),PlayerId(6),Proposal::Membership,None),Err(Failure::PartyFull));assert_eq!(world.snapshot(),before);
    assert_eq!(world.players[0].standing.commitments.len(),0,"membership has a reserved reference");world.validate_invariants().unwrap();
}
#[test]
fn membership_is_not_closed_by_its_original_offer_deadline() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let promise=world.players[0].group.unwrap().commitment;
    world.time=world.time.plus_minutes(360);world.deadline(promise);
    assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").phase,CPhase::Open);
    assert!(world.observe(PlayerId(0)).commitments.iter().any(|held|held.id==promise));
}
#[test]
fn loot_by_claim_and_delivery_to_the_store_use_the_same_drop_resolver() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let members=[PlayerId(0),PlayerId(1)];
    world.groups[0].loot=GroupLoot::ByClaim;
    let (owner,_)=world.combat_drop(&members,LocationId(1),ItemKindId(0),Some((PlayerId(1),MonsterId(0)))).unwrap();
    assert_eq!(owner,PlayerId(1));
    world.groups[0].loot=GroupLoot::ToTheStore;
    let (owner,loot)=world.combat_drop(&members,LocationId(1),ItemKindId(0),None).unwrap();
    let crate::bridge::FightLoot::Unique {item}=loot else {panic!("a blade is unique")};
    assert_eq!(world.items[item.index()].owner,ItemOwner::Player(owner));
    assert!(world.groups[0].loot_due.contains(&item));
    world.group_stow(owner,&Bundle {goods:vec![Good::Item {item}]}).unwrap();
    assert_eq!(world.items[item.index()].owner,ItemOwner::Group(GroupId(0)));assert!(!world.groups[0].loot_due.contains(&item));
    world.validate_invariants().unwrap();
}

#[test]
fn group_state_has_counted_bounded_backing_and_membership_has_no_heap() {
    assert!(std::mem::size_of::<Option<Membership>>()<=80,"membership stays fixed inline storage");
    assert!(std::mem::size_of::<Group>()<=768,"bounded guild collections stay behind vector headers");
    assert_eq!(std::mem::size_of::<LedgerEntry>(),40);
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let before=crate::memory::state_allocation_bound(&world);
    let state=&mut world.groups[0];let old=state.loot_due.capacity();state.loot_due.reserve_exact(96);
    let added=state.loot_due.capacity()-old;
    assert_eq!(crate::memory::state_allocation_bound(&world)-before,u64::try_from(added*std::mem::size_of::<ItemId>()).unwrap());
}
#[test]
fn ending_a_run_closes_membership_receipts_and_retains_the_final_roster() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    world.finish(EndReason::Stalled);
    assert_eq!(world.groups[0].members,[PlayerId(0),PlayerId(1)]);
    assert!(world.standing.commitments.iter().all(|promise|promise.obligations.iter().all(|duty|duty.status!=OStatus::Pending)));
    world.validate_invariants().unwrap();
}
#[test]
fn the_last_departure_returns_the_purse_and_leaves_store_items_at_the_address() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    world.give_purse(PlayerId(0),20).unwrap();let item=world.players[0].weapon.unwrap();
    world.group_stow(PlayerId(0),&Bundle {goods:vec![Good::Item {item}]}).unwrap();
    world.leave_group(PlayerId(1),GroupLeaveReason::Company).unwrap();let wallet=world.players[0].wallet;
    world.leave_group(PlayerId(0),GroupLeaveReason::Company).unwrap();
    assert_eq!(world.players[0].wallet,wallet+20);assert_eq!(world.items[item.index()].owner,ItemOwner::Location(world.groups[0].address));
    assert_eq!(world.groups[0].purse,0);assert!(world.groups[0].store.is_empty()&&world.groups[0].ledger.is_empty());
    assert!(world.groups[0].dissolved.is_some());world.validate_invariants().unwrap();
}
#[test]
fn bands_drawn_to_one_name_are_founded_with_titles_no_other_band_holds() {
    // The fixture's bank holds a single name, so every band draws the same one.
    let mut world=world();
    for _ in 0..4 {
        accept(&mut world,PlayerId(0),PlayerId(1));
        world.leave_group(PlayerId(0),GroupLeaveReason::Company).unwrap();world.leave_group(PlayerId(1),GroupLeaveReason::Company).unwrap();
    }
    let titles:Vec<String>=world.groups.iter().map(|group|group.title(&world.content.bands)).collect();
    assert_eq!(titles,["Company","Company of the Mill","Company of the Well","Company of the Mill 2"].map(str::to_owned).to_vec());
    world.validate_invariants().unwrap();
}

#[test]
fn stowing_an_item_the_world_does_not_hold_is_refused_not_a_panic() {
    let mut world=world();accept(&mut world,PlayerId(0),PlayerId(1));
    let before=world.snapshot();
    let report=world.apply(PlayerId(0),a2_protocol::Turn {acts:vec![a2_protocol::Act::GroupStow {goods:Bundle {goods:vec![Good::Item {item:ItemId(u32::MAX)}]}}],action:a2_protocol::Action::Wait {minutes:1}});
    assert_eq!(report.act_failures,vec![(0,Failure::MissingItems)]);
    assert_eq!(world.groups[0].store.len(),0);
    assert_ne!(world.snapshot(),before,"the wait began");
}
