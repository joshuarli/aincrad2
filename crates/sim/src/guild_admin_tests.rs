//! Observable registration, authority, finance and knowledge contracts.
use a2_base::{ids::*,SimTime};
use a2_protocol::*;
use a2_content::guilds::*;
use crate::{World,guilds::tests::accept};
fn world()->World {
    let base=crate::guilds::tests::world();let mut content=base.content.as_ref().clone();
    content.population.count=6;content.names=(0..6).map(|index|format!("Member {index}")).collect();
    content.guilds=GuildRules {registration_members:2,registration_fame:0,registration_fee:50,pool_capacity:64,probation_days:0,levels:[6,12,20,30,40,48].into_iter().enumerate().map(|(index,members)|GuildLevel {members,officers:index.min(6) as u8,standards:index.min(5) as u8,works:(index*2).min(10) as u8,weekly:10,fee:20,prestige:0}).collect(),..Default::default()};
    for name in ["guild-registered","guild-level-raised","guild-level-lost","guild-appointed","guild-successor-named","guild-succeeded","guild-fact-pooled","guild-pool-consulted","guild-pool-fact-removed","guild-standing-reviewed","guild-policy-set","guild-member-cast-out","guild-grievance","guild-order-given","bounty-posted","guild-bounty-posted","guild-hall-leased","fact-learned"] {
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:450,schema:crate::tests::shipped_schema(name),consequences:Vec::new(),magnitude_curve:None});
    }
    content.facts.push(a2_content::FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![a2_content::FactType::Location],value:a2_content::FactType::Level,secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:false,floor:0,cap:64});
    content.resolve_runtime().unwrap();
    let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);accept(&mut world,PlayerId(0),PlayerId(1));world
}
fn register(world:&mut World,rule:GuildRule){world.give_purse(PlayerId(0),100).unwrap();world.register_guild(PlayerId(0),rule).unwrap();}

#[test]
fn guild_cohesion_membership_decisions_match_native_and_owned_observations() {
    let mut world=world();
    register(&mut world,GuildRule::Founder);
    accept(&mut world,PlayerId(2),PlayerId(3));
    world.give_purse(PlayerId(2),100).unwrap();
    world.register_guild(PlayerId(2),GuildRule::Founder).unwrap();
    world.groups[0].guild.prestige=100_000_000;
    world.propose(PlayerId(2),PlayerId(1),Proposal::Membership,None).unwrap();
    let owned=world.observe_state(PlayerId(1));
    let borrowed=world.observe_view_minding(PlayerId(1),world.players[1].mind.status());
    assert_eq!(borrowed.clone().into_observation(),owned);
    let message=owned.inbox.iter().find(|message|matches!(message.content,MessageContent::Proposal(Proposal::Membership))).unwrap().id;
    assert_eq!(crate::agent::reply_evidence_view(&borrowed,&world.content,message),
        crate::agent::reply_evidence(&owned,&world.content,message));
    world.validate_invariants().unwrap();
}
#[test] fn registration_is_atomic_requires_leadership_fame_numbers_and_registry_and_conserves_col() {
    let mut world=world();let before=world.snapshot();
    assert_eq!(world.register_guild(PlayerId(1),GuildRule::Founder),Err(Failure::InvalidParams));
    assert_eq!(world.register_guild(PlayerId(0),GuildRule::Founder),Err(Failure::InsufficientCol));assert_eq!(world.snapshot(),before);
    world.give_purse(PlayerId(0),100).unwrap();world.players[0].body.location=LocationId(1);
    assert_eq!(world.register_guild(PlayerId(0),GuildRule::Founder),Err(Failure::NotAllowedHere));world.players[0].body.location=LocationId(0);
    world.register_guild(PlayerId(0),GuildRule::Founder).unwrap();assert_eq!(world.groups[0].guild.level,1);assert_eq!(world.groups[0].purse,50);world.validate_invariants().unwrap();
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.groups,world.groups);assert_eq!(restored.observe(PlayerId(1)),world.observe(PlayerId(1)));
}
#[test] fn an_officer_has_only_the_assigned_power_and_authority_failures_change_nothing() {
    let mut world=world();register(&mut world,GuildRule::Council);world.appoint_guild(PlayerId(0),PlayerId(1),GuildPower::Treasurer).unwrap();
    let before=world.snapshot();assert_eq!(world.pay_from_purse(PlayerId(0),PlayerId(2),10),Err(Failure::InvalidParams));assert_eq!(world.guild_power(PlayerId(1),GuildPower::Marshal),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
    world.pay_from_purse(PlayerId(1),PlayerId(2),10).unwrap();assert_eq!(world.groups[0].purse,40);world.validate_invariants().unwrap();
}
#[test] fn level_two_dues_are_taken_at_source_once_with_floor_rounding_across_payments() {
    let mut world=world();register(&mut world,GuildRule::Founder);world.groups[0].dues=2;world.raise_guild_level(PlayerId(0)).unwrap();
    let purse=world.groups[0].purse;let wallet=world.players[1].wallet;
    for amount in [7,12] {world.players[1].wallet+=amount;world.money_sources+=u64::from(amount);world.ledger.money_source(crate::ledger::MoneySource::Quest,u64::from(amount));world.note_group_earnings(PlayerId(1),amount);}
    assert_eq!(world.players[1].wallet,wallet+16);assert_eq!(world.groups[0].purse,purse+3);assert_eq!(world.observe(PlayerId(1)).me.group.unwrap().owed,0);
    world.move_clock(SimTime(7*1440));world.queue.clear();world.day_groups();assert_eq!(world.players[1].wallet,wallet+16);world.validate_invariants().unwrap();
}
#[test] fn two_unpaid_weeks_reduce_level_and_members_are_kept_within_the_new_capacity() {
    let mut world=world();register(&mut world,GuildRule::Founder);
    for index in 2..6 {accept(&mut world,PlayerId(0),PlayerId(index));}
    let remaining=world.groups[0].purse;world.pay_from_purse(PlayerId(0),PlayerId(2),remaining).unwrap();
    world.move_clock(SimTime(7*1440));world.queue.clear();world.day_groups();assert_eq!(world.groups[0].guild.level,1);
    world.move_clock(SimTime(14*1440));world.queue.clear();world.day_groups();assert_eq!(world.groups[0].guild.level,0);assert_eq!(world.groups[0].members.len(),6);world.validate_invariants().unwrap();
}
#[test] fn packed_missed_fee_threshold_controls_when_a_guild_loses_its_level() {
    for threshold in [2,3] {
        let mut world=world();
        std::sync::Arc::make_mut(&mut world.content).world_physics.guild_missed_fee_downgrade=threshold;
        register(&mut world,GuildRule::Founder);
        let remaining=world.groups[0].purse;world.pay_from_purse(PlayerId(0),PlayerId(2),remaining).unwrap();
        for unpaid in 1..=threshold {
            world.move_clock(SimTime(u32::from(unpaid)*7*a2_base::time::MINUTES_PER_DAY));world.queue.clear();world.day_groups();
            let observed=world.observe(PlayerId(1)).me.group.unwrap().guild;
            assert_eq!((observed.level,observed.missed_fees),if unpaid<threshold {(1,unpaid)}else{(0,0)},"threshold {threshold}, unpaid {unpaid}");
        }
        world.validate_invariants().unwrap();
    }
}
#[test] fn packed_combat_order_days_set_the_observed_command_expiry() {
    for days in [7,3] {
        let mut world=world();register(&mut world,GuildRule::Founder);world.groups[0].guild.level=3;
        std::sync::Arc::make_mut(&mut world.content).world_physics.guild_combat_order_days=days;
        world.move_clock(SimTime(120));world.queue.clear();
        world.set_guild_combat_order(PlayerId(0),GuildCombatOrder::HoldRear).unwrap();
        let commands=world.observe(PlayerId(1)).me.group.unwrap().guild.combat_commands;
        assert_eq!(commands.len(),1);
        assert_eq!((commands[0].issuer,commands[0].order,commands[0].expires),(PlayerId(0),GuildCombatOrder::HoldRear,world.time.plus_minutes(u32::from(days)*a2_base::time::MINUTES_PER_DAY)));
    }
}
#[test] fn knowledge_is_shared_only_by_consulting_and_only_the_holders_claim_is_pooled() {
    let mut world=world();register(&mut world,GuildRule::Assembly);
    let fact=FactRef {kind:FactKindId(0),a:1,b:0};
    world.learn(PlayerId(0),crate::state::Belief {learned_event:None,evidence:Default::default(),key:crate::state::FactKey::from(&fact),value:7,confidence:a2_base::Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:world.time,contested:false});
    world.pool_guild_facts(PlayerId(0),&[fact.clone()]).unwrap();assert!(world.players[1].beliefs.is_empty());
    world.consult_guild_pool(PlayerId(1)).unwrap();assert_eq!(world.players[1].beliefs[0].value,7);assert!(matches!(world.players[1].beliefs[0].source,crate::state::Source::Told(PlayerId(0))));
    let before=world.snapshot();assert_eq!(world.pool_guild_facts(PlayerId(2),&[fact]),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
}
fn mapped_guild_knowledge()->(World,Vec<FactRef>) {
    let mut world=world();register(&mut world,GuildRule::Assembly);
    let content=std::sync::Arc::make_mut(&mut world.content);
    for (name,args,value) in [("location-exists",vec![a2_content::FactType::Location],a2_content::FactType::Bool),("route",vec![a2_content::FactType::Location,a2_content::FactType::Location],a2_content::FactType::Minutes)] {
        let mut definition=content.facts[0].clone();definition.id=FactKindId(content.facts.len() as u16);definition.name=name.into();definition.args=args;definition.value=value;content.facts.push(definition);
    }
    content.resolve_runtime().unwrap();
    world.players[1].map=crate::map::Map::new(&world.content).into();
    let facts=vec![FactRef {kind:FactKindId(1),a:1,b:0},FactRef {kind:FactKindId(2),a:0,b:1}];
    assert!(world.players[0].beliefs.is_empty());
    assert!(facts.iter().all(|fact|world.knowledge_of(PlayerId(0),&crate::state::FactKey::from(fact)).is_some()));
    (world,facts)
}
#[test] fn guild_pool_accepts_mapped_places_and_routes_without_reading_truth_for_unheld_facts() {
    let (mut world,facts)=mapped_guild_knowledge();
    assert!(facts.iter().all(|fact|world.knowledge_of(PlayerId(1),&crate::state::FactKey::from(fact)).is_none()));
    world.pool_guild_facts(PlayerId(0),&facts).unwrap();
    assert!(world.players[1].beliefs.is_empty());
    world.consult_guild_pool(PlayerId(1)).unwrap();
    for (fact,value) in facts.iter().zip([1,20]) {
        let held=world.knowledge_of(PlayerId(1),&crate::state::FactKey::from(fact)).unwrap();
        assert_eq!((held.value,held.confidence,held.source,held.hops),(value,a2_base::Permille::ONE,crate::state::Source::Told(PlayerId(0)),1));
    }
    let before=world.snapshot();
    assert_eq!(world.pool_guild_facts(PlayerId(0),&[facts[0].clone(),FactRef {kind:FactKindId(2),a:1,b:1}]),Err(Failure::InvalidParams));
    assert_eq!(world.snapshot(),before);
}
fn native_guild_knowledge()->(World,Vec<FactRef>) {
    let (mut world,facts)=mapped_guild_knowledge();
    let content=std::sync::Arc::make_mut(&mut world.content);
    for name in ["policy-potion-by-boldness","policy-retreat-by-boldness","policy-talk-by-sociability","policy-share-by-greed","uncertainty-danger-by-travel-minutes","risk-levels-by-boldness","dungeon-caution-by-companions"] {
        content.curves.push(a2_content::CurveDef {id:CurveId(content.curves.len() as u16),name:name.into(),curve:a2_base::fixed::Curve::new(&[(0,0),(1000,0)]).unwrap()});
    }
    content.resolve_runtime().unwrap();
    (world,facts)
}
#[test] fn native_guild_member_pools_their_mapped_places_and_routes() {
    let (world,facts)=native_guild_knowledge();
    let turn=crate::agent::decide(&world.observe(PlayerId(0)),&world.content);
    assert!(turn.acts.iter().any(|act|matches!(act,Act::Pool {facts:pooled} if facts.iter().all(|fact|pooled.contains(fact)))));
}
fn full_guild_pool()->(World,Vec<FactRef>) {
    let (mut world,facts)=native_guild_knowledge();
    std::sync::Arc::make_mut(&mut world.content).guilds.pool_capacity=2;
    let mut old=Vec::new();
    for (place,minute) in [(0,0),(1,10)] {
        world.move_clock(SimTime(minute));
        let key=crate::state::FactKey {kind:FactKindId(0),a:place,b:0};
        world.learn(PlayerId(0),crate::state::Belief {learned_event:None,evidence:Default::default(),key,value:3,confidence:a2_base::Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:world.time,contested:false});
        old.push(FactRef::from(key));
    }
    world.pool_guild_facts(PlayerId(0),&old).unwrap();
    world.move_clock(SimTime(1440));world.queue.clear();
    (world,facts)
}
#[test] fn full_guild_pool_replaces_the_oldest_claim_and_records_its_identity() {
    let (mut world,facts)=full_guild_pool();let mut repeated=world.clone();
    world.pool_guild_facts(PlayerId(0),&facts[..1]).unwrap();
    repeated.pool_guild_facts(PlayerId(0),&facts[..1]).unwrap();
    assert_eq!(world.snapshot(),repeated.snapshot());
    let pool=&world.groups[0].guild.pool;
    assert_eq!(pool.len(),2);
    assert!(pool.iter().any(|row|row.fact==facts[0]));
    let oldest=crate::state::FactKey {kind:FactKindId(0),a:0,b:0};
    assert!(!pool.iter().any(|row|crate::state::FactKey::from(&row.fact)==oldest));
    let removal=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="guild-pool-fact-removed").unwrap();
    assert_eq!((removal.fact,removal.value,removal.second),(Some(oldest),0,Some(3)));
    assert_eq!(removal.actors,vec![PlayerId(0),PlayerId(0)]);
    world.consult_guild_pool(PlayerId(1)).unwrap();
    assert!(world.knowledge_of(PlayerId(1),&crate::state::FactKey::from(&facts[0])).is_some());
}
#[test] fn full_guild_pool_rejects_unheld_or_oversized_contributions_atomically() {
    let (mut world,facts)=full_guild_pool();let before=world.snapshot();
    assert_eq!(world.pool_guild_facts(PlayerId(0),&[facts[0].clone(),FactRef {kind:FactKindId(2),a:1,b:1}]),Err(Failure::InvalidParams));
    assert_eq!(world.snapshot(),before);
    let mut oversized=facts;oversized.push(FactRef {kind:FactKindId(0),a:0,b:0});
    assert_eq!(world.pool_guild_facts(PlayerId(0),&oversized),Err(Failure::NoRoom));
    assert_eq!(world.snapshot(),before);
}
#[test] fn full_guild_pool_breaks_age_ties_by_confidence_then_fact_identity() {
    for (confidence,removed_place) in [(a2_base::Permille::ONE,0),(a2_base::Permille::new(600),1)] {
        let (mut world,facts)=full_guild_pool();
        world.groups[0].guild.pool[0].last_confirmed=SimTime(10);
        world.groups[0].guild.pool[1].confidence=confidence;
        world.pool_guild_facts(PlayerId(0),&facts[..1]).unwrap();
        let removal=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="guild-pool-fact-removed").unwrap();
        assert_eq!(removal.fact,Some(crate::state::FactKey {kind:FactKindId(0),a:removed_place,b:0}));
    }
}
#[test] fn full_guild_pool_preserves_a_whole_contribution_in_fact_order() {
    let (mut world,facts)=full_guild_pool();let mut reversed=world.clone();
    world.pool_guild_facts(PlayerId(0),&facts).unwrap();
    reversed.pool_guild_facts(PlayerId(0),&facts.iter().rev().cloned().collect::<Vec<_>>()).unwrap();
    assert_eq!(world.groups[0].guild.pool.len(),2);
    assert_eq!(world.groups[0].guild.pool.capacity(),2);
    assert!(facts.iter().all(|fact|world.groups[0].guild.pool.iter().any(|row|row.fact==*fact)));
    assert_eq!(world.snapshot(),reversed.snapshot());
}
#[test] fn native_guild_member_contributes_even_when_the_pool_is_full() {
    let (world,_)=full_guild_pool();
    let turn=crate::agent::decide(&world.observe(PlayerId(0)),&world.content);
    assert!(turn.acts.iter().any(|act|matches!(act,Act::Pool {facts} if !facts.is_empty())));
}
#[test] fn founder_succession_preserves_the_named_heir_and_terminalises_the_departure() {
    let mut world=world();register(&mut world,GuildRule::Founder);accept(&mut world,PlayerId(0),PlayerId(2));world.name_guild_heir(PlayerId(0),PlayerId(2)).unwrap();
    world.leave_group(PlayerId(0),GroupLeaveReason::Leader).unwrap();assert_eq!(world.groups[0].leader,Some(PlayerId(2)));world.validate_invariants().unwrap();
}

#[test] fn guild_bounties_use_delegated_treasury_authority_and_the_real_conserved_escrow() {
    let mut world=world();register(&mut world,GuildRule::Founder);
    world.appoint_guild(PlayerId(0),PlayerId(1),GuildPower::Treasurer).unwrap();
    world.players[2].renown.mark=Mark::Red;
    let before=world.snapshot();assert_eq!(world.guild_bounty(PlayerId(0),PlayerId(2),15),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
    let wallet=world.players[1].wallet;let purse=world.groups[0].purse;
    world.guild_bounty(PlayerId(1),PlayerId(2),15).unwrap();
    assert_eq!(world.players[1].wallet,wallet);assert_eq!(world.groups[0].purse,purse-15);
    let bounty=world.crimes.bounties.last().unwrap();assert_eq!((bounty.group,bounty.target,bounty.amount),(Some(GroupId(0)),PlayerId(2),15));
    assert_eq!(world.content.runtime.chronicle_name(world.chronicle.last().unwrap().kind),Some(a2_content::runtime::ChronicleName::GuildBountyPosted));
    world.players[1].renown.mark=Mark::Orange;let before=world.snapshot();
    assert_eq!(world.guild_bounty(PlayerId(1),PlayerId(2),1),Err(Failure::NotAllowedHere));assert_eq!(world.snapshot(),before);
    world.validate_invariants().unwrap();
}

#[test] fn offensive_orders_name_an_explicit_consented_target_and_end_with_their_window() {
    let mut world=world();register(&mut world,GuildRule::Founder);world.groups[0].guild.level=3;
    world.groups[0].guild.standards.push(GuildStandard::BloodOath);
    assert!(!world.blood_order(PlayerId(1),PlayerId(2)));
    world.propose_guild_attack_order(PlayerId(0),PlayerId(1),PlayerId(2),None).unwrap();
    let message=*world.players[1].standing.inbox.last().unwrap();world.reply(PlayerId(1),message,true).unwrap();
    assert!(world.blood_order(PlayerId(1),PlayerId(2)));assert!(!world.blood_order(PlayerId(1),PlayerId(3)));
    let until=world.standing.commitments.last().unwrap().window.end;world.time=until;
    assert!(!world.blood_order(PlayerId(1),PlayerId(2)));assert_eq!(world.observe(PlayerId(1)).me.group.unwrap().guild.attack_order,None);
}

#[test] fn held_halls_and_estates_are_not_available_to_personal_or_guild_tenants() {
    let mut world=world();register(&mut world,GuildRule::Founder);
    let content=std::sync::Arc::make_mut(&mut world.content);
    content.household.tenures.push(a2_content::TenureDef {rung:a2_content::DwellingRung::Lease,comfort_cap:3,dues:a2_content::Dues::Shared,entry:a2_content::Entry::Open,places:20});
    for raw in 0..2 {content.dwellings.push(a2_content::DwellingDef {id:DwellingId(raw),name:format!("Hall {raw}"),location:LocationId(0),rung:a2_content::DwellingRung::Lease,rent_weekly:Some(10),price:None,beds:6,comfort:2,features:Vec::new(),furnish_slots:10,describe:String::new(),drawback:String::new()});world.dwellings.push(Default::default());}
    world.dwellings[0].estate_of=Some(PlayerId(5));
    let before=world.snapshot();assert_eq!(world.lease_guild_hall(PlayerId(0),DwellingId(0)),Err(Failure::NotAllowedHere));assert_eq!(world.snapshot(),before);
    world.lease_guild_hall(PlayerId(0),DwellingId(1)).unwrap();
    let housing=world.observe(PlayerId(2)).here.life.housing;
    assert!(housing.dwellings.iter().all(|quote|!quote.open&&quote.vacant==0));
    let before=world.snapshot();assert_eq!(world.rent(PlayerId(2),DwellingId(1)),Err(Failure::NotAllowedHere));assert_eq!(world.snapshot(),before);
}

#[test] fn an_assault_teaches_institutional_grievance_only_to_its_frozen_witnesses() {
    let mut world=world();register(&mut world,GuildRule::Founder);accept(&mut world,PlayerId(0),PlayerId(2));
    accept(&mut world,PlayerId(4),PlayerId(5));
    let content=std::sync::Arc::make_mut(&mut world.content);let kind=FactKindId(u16::try_from(content.facts.len()).unwrap());
    content.facts.push(a2_content::FactKindDef {id:kind,name:"guild-attacked".into(),args:vec![a2_content::FactType::Group,a2_content::FactType::Group],value:a2_content::FactType::Bool,secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:true,floor:0,cap:24});content.resolve_runtime().unwrap();
    let event=world.record(crate::receipt::Receipt::Conversation {speaker:PlayerId(4),partner:PlayerId(1)},LocationId(0));
    world.guild_assaulted(PlayerId(4),PlayerId(1),Some(GroupId(0)),Some(GroupId(1)),event,&[PlayerId(1),PlayerId(2),PlayerId(3)]);
    assert_eq!(world.players[0].group.unwrap().grievance,0);assert_eq!(world.players[1].group.unwrap().grievance,1);assert_eq!(world.players[2].group.unwrap().grievance,1);
    for raw in 0..6 {assert_eq!(world.players[raw].beliefs.iter().any(|belief|belief.key==crate::state::FactKey {kind,a:0,b:1}),[1,2,3].contains(&raw));}
}

#[test] fn guild_pool_preserves_observation_age_and_does_not_create_self_reports() {
    let mut world=world();register(&mut world,GuildRule::Assembly);
    let fact=FactRef {kind:FactKindId(0),a:1,b:0};
    world.learn(PlayerId(0),crate::state::Belief {learned_event:None,evidence:Default::default(),key:crate::state::FactKey::from(&fact),value:7,confidence:a2_base::Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:world.time,contested:false});
    let original=world.players[0].beliefs.clone();world.time=SimTime(60);world.pool_guild_facts(PlayerId(0),&[fact]).unwrap();
    world.consult_guild_pool(PlayerId(0)).unwrap();assert_eq!(world.players[0].beliefs,original);
    world.consult_guild_pool(PlayerId(1)).unwrap();assert_eq!(world.players[1].beliefs[0].evidence.known_origin(),original[0].evidence.known_origin());
    assert_eq!(world.players[1].beliefs[0].evidence.observed_at(),Some(SimTime::ZERO));
    let held=world.players[1].beliefs.clone();world.time=SimTime(120);world.consult_guild_pool(PlayerId(1)).unwrap();assert_eq!(world.players[1].beliefs,held);
}

#[test]
fn the_register_every_town_shares_follows_each_change_to_what_it_lists() {
    let mut world=world();let town=world.players[0].body.location;
    let shown=|world:&World|{let kept=world.guild_registry(town);assert_eq!(kept,world.clone().guild_registry(town),"a clone starts without the kept one and works it out");kept};
    assert!(shown(&world).is_empty());
    register(&mut world,GuildRule::Founder);
    let first=shown(&world);assert_eq!((first.len(),first[0].leader),(1,Some(PlayerId(0))));
    assert!(std::sync::Arc::ptr_eq(&first,&world.guild_registry(town)),"nothing changed, so nothing is worked out");
    world.groups[0].guild.prestige=9;assert_eq!(shown(&world)[0].prestige,9);
    world.groups[0].guild.red=true;assert!(shown(&world)[0].red);
    world.groups[0].leader=Some(PlayerId(1));assert_eq!(shown(&world)[0].leader,Some(PlayerId(1)));
    accept(&mut world,PlayerId(2),PlayerId(3));world.give_purse(PlayerId(2),100).unwrap();world.register_guild(PlayerId(2),GuildRule::Founder).unwrap();
    assert_eq!(shown(&world).len(),2);
    world.groups[0].dissolved=Some(world.time);assert_eq!(shown(&world).iter().map(|entry|entry.group).collect::<Vec<_>>(),[GroupId(1)]);
}
