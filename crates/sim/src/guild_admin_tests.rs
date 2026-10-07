//! Observable registration, authority, finance and knowledge contracts.
use a2_base::{ids::*,SimTime};
use a2_protocol::*;
use a2_content::guilds::*;
use crate::{World,guilds::tests::accept};
fn world()->World {
    let base=crate::guilds::tests::world();let mut content=base.content.as_ref().clone();
    content.population.count=6;content.names=(0..6).map(|index|format!("Member {index}")).collect();
    content.guilds=GuildRules {registration_members:2,registration_fame:0,registration_fee:50,pool_capacity:64,probation_days:0,levels:[6,12,20,30,40,48].into_iter().enumerate().map(|(index,members)|GuildLevel {members,officers:index.min(6) as u8,standards:index.min(5) as u8,works:(index*2).min(10) as u8,weekly:10,fee:20,prestige:0}).collect(),..Default::default()};
    for name in ["guild-registered","guild-level-raised","guild-level-lost","guild-appointed","guild-successor-named","guild-succeeded","guild-fact-pooled","guild-pool-consulted","guild-standing-reviewed","guild-policy-set","guild-member-cast-out","guild-grievance","guild-order-given","bounty-posted","guild-bounty-posted"] {
        content.chronicle_kinds.push(a2_content::ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:450,template:crate::tests::shipped_template(name),schema:crate::tests::shipped_schema(name),consequences:Vec::new(),magnitude_curve:None});
    }
    content.facts.push(a2_content::FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![a2_content::FactType::Location],value:a2_content::FactType::Level,secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:None,track:false,floor:0,cap:64});
    content.resolve_runtime().unwrap();
    let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);accept(&mut world,PlayerId(0),PlayerId(1));world
}
fn register(world:&mut World,rule:GuildRule){world.give_purse(PlayerId(0),100).unwrap();world.register_guild(PlayerId(0),rule).unwrap();}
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
    world.time=SimTime(7*1440);world.queue.clear();world.day_groups();assert_eq!(world.players[1].wallet,wallet+16);world.validate_invariants().unwrap();
}
#[test] fn two_unpaid_weeks_reduce_level_and_members_are_kept_within_the_new_capacity() {
    let mut world=world();register(&mut world,GuildRule::Founder);
    for index in 2..6 {accept(&mut world,PlayerId(0),PlayerId(index));}
    let remaining=world.groups[0].purse;world.pay_from_purse(PlayerId(0),PlayerId(2),remaining).unwrap();
    world.time=SimTime(7*1440);world.queue.clear();world.day_groups();assert_eq!(world.groups[0].guild.level,1);
    world.time=SimTime(14*1440);world.queue.clear();world.day_groups();assert_eq!(world.groups[0].guild.level,0);assert_eq!(world.groups[0].members.len(),6);world.validate_invariants().unwrap();
}
#[test] fn knowledge_is_shared_only_by_consulting_and_only_the_holders_claim_is_pooled() {
    let mut world=world();register(&mut world,GuildRule::Assembly);
    let fact=FactRef {kind:FactKindId(0),a:1,b:0};
    world.learn(PlayerId(0),crate::state::Belief {key:crate::state::FactKey::from(&fact),value:7,confidence:a2_base::Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:world.time,contested:false});
    world.pool_guild_facts(PlayerId(0),&[fact.clone()]).unwrap();assert!(world.players[1].beliefs.is_empty());
    world.consult_guild_pool(PlayerId(1)).unwrap();assert_eq!(world.players[1].beliefs[0].value,7);assert!(matches!(world.players[1].beliefs[0].source,crate::state::Source::Told(PlayerId(0))));
    let before=world.snapshot();assert_eq!(world.pool_guild_facts(PlayerId(2),&[fact]),Err(Failure::InvalidParams));assert_eq!(world.snapshot(),before);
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
