//! A town's tavern and its keeper, on the shipped pack: four strangers in the first town,
//! whose tavern lets beds.

use std::sync::OnceLock;
use a2_base::Lodging;
use a2_battle::BattlePack;
use a2_protocol::{Act, Action, Failure, HouseEventHere, Turn};
use super::*;
use crate::state::BreakReason;

const A:PlayerId=PlayerId(0);
const B:PlayerId=PlayerId(1);
const C:PlayerId=PlayerId(2);

fn shipped()->Content {
    static SHIPPED:OnceLock<Content>=OnceLock::new();
    let mut content=SHIPPED.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()).clone();
    content.population.count=4;content.population.wallet=1000;content.population.cast=false;content.fare=None;content.leisure=Default::default();content.nerve=Default::default();content.nerve_entries.clear();
    // The house's evening session is the one from six: the second of the first town's.
    content.leisure.evening_from=1080;
    content
}
/// Four strangers in the first town, with nothing scheduled and a purse each.
fn world(content:&Content)->World {
    let mut world=World::new(content,&BattlePack::default(),7);
    world.queue.clear();
    for player in &mut world.players {player.relations.clear();}
    world
}
fn town(world:&World)->LocationId {world.players[A.index()].body.location}
fn tavern(world:&World)->usize {world.tavern_at(town(world)).expect("the first town has a tavern")}
fn told(world:&World,name:&str)->Vec<Vec<PlayerId>> {world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==name).map(|event|event.actors.clone()).collect()}
fn act(world:&mut World,id:PlayerId,act:Act)->Option<Failure> {
    let report=world.apply(id,Turn {acts:vec![act],action:Action::Wait {minutes:1}});
    // The wait only carries the act: nobody is left busy for the next one.
    world.players[id.index()].activity=None;world.queue.clear();
    report.act_failures.first().map(|(_,failure)|failure.clone())
}
/// Has someone take a bunk where they stand for six hours.
fn sleep(world:&mut World,id:PlayerId) {
    world.players[id.index()].policy.lodging=Lodging::Bunk;
    let report=world.apply(id,Turn {acts:Vec::new(),action:Action::Rest {hours:6}});
    assert_eq!(report.action_failure,None);
    // The bed is paid for as the rest begins, which is all that is under test: nobody is
    // left abed, and nothing of the night is left to run once the clock is moved.
    world.players[id.index()].activity=None;world.queue.clear();
}
/// `minute` of `day` on the clock, which starts at the evening of day 0.
fn clock(day:u32,minute:u32)->SimTime {SimTime(day*a2_base::time::MINUTES_PER_DAY+minute-a2_base::time::T0_MINUTE_OF_DAY)}
/// The fixtures move the clock by hand rather than through the days' turning, so each day
/// passed this way is given its fame sample before the invariants are checked.
fn sound(world:&mut World) {world.sync_fame_fixture();world.validate_invariants().unwrap();}

#[test]
fn a_house_nobody_keeps_is_taken_on_for_a_weeks_rent_by_one_keeper_at_a_time() {
    let content=shipped();let mut world=world(&content);
    let index=tavern(&world);let rent=world.tavern_rent(index);
    assert!(rent>0,"the first town's tavern asks a rent");
    let seen=world.observe(B).here.life.tavern.expect("someone in a town sees its tavern");
    assert_eq!((seen.keeper,seen.rent,seen.rooms),(None,rent,content.towns[index].rooms));
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    assert_eq!(world.players[A.index()].wallet,1000-rent);
    assert_eq!(told(&world,"tavern-kept"),[vec![A]]);
    assert_eq!(act(&mut world,B,Act::KeepTavern),Some(Failure::TargetUnavailable),"a kept house is not taken from its keeper");
    assert_eq!(act(&mut world,A,Act::KeepTavern),Some(Failure::InvalidParams),"a keeper keeps one house");
    let kept=world.observe(A).me.keeps.expect("a keeper knows the house");
    assert_eq!((kept.town,kept.rent,kept.paid_through_day),(town(&world),rent,6));
    assert_eq!(world.observe(B).here.life.tavern.unwrap().keeper,Some(A));
    world.validate_invariants().unwrap();
    assert_eq!(act(&mut world,A,Act::LeaveTavern),None);
    assert_eq!((world.taverns[index].keeper,told(&world,"tavern-given-up")),(None,vec![vec![A]]));
    assert_eq!(act(&mut world,A,Act::LeaveTavern),Some(Failure::InvalidParams),"nobody gives up a house they do not keep");
    // Nowhere but a town with a tavern can one be kept.
    let field=content.locations.iter().find(|location|!location.safe).unwrap().id;
    world.players[C.index()].body.location=field;
    assert_eq!(act(&mut world,C,Act::KeepTavern),Some(Failure::NotAllowedHere));
}

#[test]
fn a_week_closes_its_takings_and_a_keeper_who_cannot_pay_the_next_rent_loses_the_house() {
    let content=shipped();let mut world=world(&content);
    let index=tavern(&world);let rent=world.tavern_rent(index);
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    world.taverns[index].takings[0]=rent+1;
    world.time=SimTime(7*1440);world.day_taverns();
    assert_eq!((world.taverns[index].takings,world.taverns[index].short_weeks,world.taverns[index].paid_through_day),([0,rent+1],0,13),"a week that paid its rent is not short");
    assert_eq!(world.players[A.index()].wallet,1000-2*rent);
    let spend=world.players[A.index()].wallet-(rent-1);world.pay_sink(A,spend,crate::ledger::MoneySink::Lost).unwrap();
    world.time=SimTime(14*1440);world.day_taverns();
    assert_eq!((world.taverns[index].keeper,told(&world,"tavern-lost")),(None,vec![vec![A]]));
    assert_eq!(world.players[A.index()].wallet,rent-1,"a rent that cannot be paid is not taken in part");
    sound(&mut world);
}

#[test]
fn a_tavern_with_rooms_is_the_towns_inn_and_its_beds_pay_its_keeper_while_the_keeper_is_in_town() {
    let mut content=shipped();
    let index=content.towns.iter().position(|town|town.location==content.population.start).unwrap();
    content.towns[index].rooms=1;
    let mut world=world(&content);
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    let (keeper,sinks)=(world.players[A.index()].wallet,world.money_sinks);
    let fee=world.lodging_quote(&world.players[B.index()]).map(|quote|quote.fee);
    sleep(&mut world,B);
    let fee=fee.expect("a town has an inn");
    assert!(fee>0);
    assert_eq!((world.players[A.index()].wallet,world.money_sinks,world.taverns[index].takings[0]),(keeper+fee,sinks,fee),"the bed's price went to the keeper, not the town");
    assert_eq!(world.observe(C).here.life.tavern.unwrap().rooms_free,0);
    // The house's one bed is let tonight: the next sleeper's price goes to the town.
    sleep(&mut world,C);
    assert_eq!((world.players[A.index()].wallet,world.money_sinks),(keeper+fee,sinks+u64::from(fee)));
    // Nor does a keeper who is away from the town take anything, the next night.
    world.time=world.time.plus_minutes(1440);
    let field=content.locations.iter().find(|location|!location.safe).unwrap().id;
    world.players[A.index()].body.location=field;
    let sinks=world.money_sinks;
    sleep(&mut world,PlayerId(3));
    assert_eq!((world.players[A.index()].wallet,world.money_sinks),(keeper+fee,sinks+u64::from(fee)));
    world.players[A.index()].body.location=town(&world);
    sound(&mut world);
}

#[test]
fn an_evening_counts_its_crowd_moves_the_houses_standing_and_shows_it_to_whoever_sat_in_it() {
    let content=shipped();let mut world=world(&content);
    let index=tavern(&world);let start=world.taverns[index].standing;
    let at=town(&world);
    let physics=content.world_physics;
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    world.tavern_evening(at,0,&[A,B,C]);
    let made=2*i64::from(physics.tavern_standing_patron)+i64::from(physics.tavern_standing_keeper);
    let expected=i64::from(start)+mul_div(made-i64::from(start),i64::from(physics.tavern_standing_weight),1000);
    assert_eq!(i64::from(world.taverns[index].standing),expected);
    assert_eq!(world.taverns[index].regulars.iter().map(|regular|(regular.patron,regular.evenings)).collect::<Vec<_>>(),[(B,1),(C,1)],"the keeper is not their own regular");
    // A second session the same day is the same evening to the crowd.
    world.tavern_evening(at,0,&[B]);
    assert_eq!(world.taverns[index].regulars[0].evenings,1);
    world.time=world.time.plus_minutes(1440);world.tavern_evening(at,0,&[B]);
    assert_eq!(world.taverns[index].regulars[0].evenings,2);
    let kind=content.runtime.fact(FactName::TavernStanding).unwrap();
    let held=|world:&World,id:PlayerId|world.players[id.index()].beliefs.iter().find(|belief|belief.key.kind==kind).map(|belief|belief.value);
    assert_eq!(held(&world,B),Some(i32::from(world.taverns[index].standing)),"whoever sat in it sees how it stands");
    assert_eq!(world.truth(&FactKey {kind,a:u32::from(at.0),b:0}),Some(i32::from(world.taverns[index].standing)));
    // The crowd forgets the dead, and a dead keeper's house is nobody's.
    for dead in [B,A] {world.players[dead.index()].body.hp=0;world.die(dead,at,&[],&[],&[],crate::state::DeathCause::Unknown);}
    assert!(world.taverns[index].regulars.iter().all(|regular|regular.patron!=B));
    assert_eq!(world.taverns[index].keeper,None);
    sound(&mut world);
}

#[test]
fn a_snapshot_keeps_the_houses_and_what_they_were_made() {
    let content=shipped();let mut world=world(&content);
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    let at=town(&world);world.tavern_evening(at,0,&[A,B]);
    let restored=World::restore(&content,&BattlePack::default(),&world.snapshot()).unwrap();
    assert_eq!((restored.taverns.clone(),restored.hash()),(world.taverns.clone(),world.hash()));
}

/// A keeps the first town's house and lets B, and nobody else, run a tab there.
fn tab_house(content:&Content)->(World,usize,u32) {
    let mut world=world(content);
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    assert_eq!(act(&mut world,A,Act::TavernCredit {patrons:vec![B]}),None);
    let index=tavern(&world);
    let credit=world.observe(B).here.life.tavern.unwrap().credit;
    (world,index,credit)
}
fn tab_of(world:&World,index:usize,patron:PlayerId)->CommitmentId {world.open_tab(index,patron).expect("a tab is open")}
fn status(world:&World,tab:CommitmentId)->OStatus {world.standing.commitments.get(tab.index()).expect("commitment ID is valid").obligations[0].status.clone()}

#[test]
fn whom_a_keeper_lets_run_a_tab_is_the_keepers_to_say_and_nobody_twice() {
    let content=shipped();let mut world=world(&content);
    assert_eq!(act(&mut world,A,Act::TavernCredit {patrons:vec![B]}),Some(Failure::InvalidParams),"only a keeper lets anyone run a tab");
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    for patrons in [vec![B,B],vec![A],vec![B,C,PlayerId(3),PlayerId(4),PlayerId(5)],vec![PlayerId(40)]] {
        assert_eq!(act(&mut world,A,Act::TavernCredit {patrons:patrons.clone()}),Some(Failure::InvalidParams),"{patrons:?}");
    }
    assert_eq!(act(&mut world,A,Act::TavernCredit {patrons:vec![C,B]}),None);
    assert_eq!(world.observe(A).me.keeps.unwrap().credit,[B,C]);
    world.validate_invariants().unwrap();
}

#[test]
fn a_keeper_stands_a_trusted_regular_a_tab_owed_from_the_next_morning_and_paid_back_at_the_house_as_a_kept_promise() {
    let content=shipped();let (mut world,index,credit)=tab_house(&content);
    let bunk=world.bed_fee(town(&world),Lodging::Bunk);
    assert_eq!(credit,bunk*u32::from(content.world_physics.tab_nights));
    assert_eq!(world.observe(C).here.life.tavern.unwrap().credit,0,"someone the keeper does not let runs no tab");
    assert_eq!(act(&mut world,C,Act::RunTab {amount:bunk}),Some(Failure::NotAllowedHere));
    assert_eq!(act(&mut world,B,Act::RunTab {amount:credit+1}),Some(Failure::InvalidParams),"no more than the keeper stands");
    let (keeper,patron)=(world.players[A.index()].wallet,world.players[B.index()].wallet);
    assert_eq!(act(&mut world,B,Act::RunTab {amount:credit}),None);
    assert_eq!((world.players[A.index()].wallet,world.players[B.index()].wallet),(keeper-credit,patron+credit));
    assert_eq!(told(&world,"tab-run-up"),[vec![A,B]]);
    let tab=tab_of(&world,index,B);
    let promise=&world.standing.commitments.get(tab.index()).expect("commitment ID is valid");
    assert_eq!((promise.created_by,promise.recipient,promise.location,&promise.obligations[0].duty),(B,A,Some(town(&world)),&Duty::Pay(credit)));
    assert!(promise.window.start>world.time&&promise.window.start.day()==world.time.day()+1,"owed from the next morning");
    assert_eq!(world.observe(B).here.life.tavern.unwrap().credit,0,"one tab at a time");
    assert_eq!(act(&mut world,B,Act::RunTab {amount:1}),Some(Failure::NotAllowedHere));
    // The same day nothing is settled, though both stand in the town with the col.
    world.settle_commitments(B);
    assert_eq!(status(&world,tab),OStatus::Pending);
    // The next morning the debt is paid the moment debtor and keeper meet in the town.
    let morning=world.standing.commitments.get(tab.index()).expect("commitment ID is valid").window.start;world.time=morning;
    world.settle_commitments(B);
    assert_eq!(status(&world,tab),OStatus::Met);
    assert_eq!((world.players[A.index()].wallet,world.players[B.index()].wallet),(keeper,patron));
    assert!(!told(&world,"commitment-kept").is_empty());
    sound(&mut world);
}

#[test]
fn a_tab_left_unpaid_is_a_broken_promise_that_costs_the_debtor_with_the_keeper() {
    // Two debtors differing only in whether they could pay: one spent the col, one stayed away with it.
    for (spent,why) in [(true,BreakReason::InsufficientCol),(false,BreakReason::NoShow)] {
        let content=shipped();let (mut world,index,credit)=tab_house(&content);
        assert_eq!(act(&mut world,B,Act::RunTab {amount:credit}),None);
        let tab=tab_of(&world,index,B);
        if spent {let all=world.players[B.index()].wallet;world.pay_sink(B,all,crate::ledger::MoneySink::Lost).unwrap();}
        let field=content.locations.iter().find(|location|!location.safe).unwrap().id;
        world.players[B.index()].body.location=field;
        world.time=world.standing.commitments.get(tab.index()).expect("commitment ID is valid").window.end;
        world.deadline(tab);
        assert_eq!(status(&world,tab),OStatus::Broken(why));
        let tie=world.players[A.index()].relations.iter().find(|tie|tie.to==B).expect("the keeper remembers the debtor");
        assert!(tie.reliability[3]<0,"the keeper holds the debtor's word as worth less");
        if !spent {assert!(tie.memories.iter().any(|memory|memory.commitment==Some(tab)),"a debtor who could have paid and stayed away is remembered for it");}
        assert_eq!(world.observe(B).here.life.tavern.map(|house|house.credit),None,"away from the town there is no house to run a tab at");
        sound(&mut world);
    }
}

fn pastime(content:&Content,name:&str)->PastimeId {content.pastimes.iter().find(|pastime|pastime.name==name).unwrap_or_else(||panic!("pastime {name}")).id}
/// The first day from `from` that falls on `weekday` and is no feast day.
fn ordinary(content:&Content,from:u32,weekday:u32)->u32 {(from..).find(|day|day%7==weekday&&content.feast_on(*day).is_none()).unwrap()}

#[test]
fn a_house_holds_the_nights_event_on_its_evening_session_on_schedule_and_the_feast_day_gathering_on_a_feast() {
    let content=shipped();let mut world=world(&content);
    let at=town(&world);
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    let singing=pastime(&content,"singing");
    world.time=clock(ordinary(&content,1,2),1200);
    assert_eq!((world.house_event(at,0),world.house_event(at,1),world.house_event(at,2)),(None,Some(singing),None),"the night is held at the evening session alone");
    assert_eq!(world.observe(B).here.life.tavern.unwrap().events,[HouseEventHere {slot:1,pastime:singing}]);
    world.time=clock(ordinary(&content,1,0),1200);
    assert_eq!(world.house_event(at,1),Some(pastime(&content,"dice")),"cards and dice on the first night of the week");
    world.time=clock(ordinary(&content,1,1),1200);
    assert_eq!(world.house_event(at,1),None,"a night with no event");
    let feast=content.feast_days.first().expect("the pack keeps feast days");
    world.time=clock(u32::from(feast.day_of_year),1200);
    assert_eq!(world.house_event(at,1),Some(pastime(&content,"feasting")));
    // A house nobody keeps shows no nights.
    assert_eq!(act(&mut world,A,Act::LeaveTavern),None);
    assert!(world.observe(B).here.life.tavern.unwrap().events.is_empty());
}

#[test]
fn a_night_is_held_only_when_the_keeper_sits_in_and_then_the_room_has_it_and_pays_the_keeper() {
    let content=shipped();
    let singing=pastime(&content,"singing");
    let fee=u32::from(content.pastimes[singing.index()].fee);
    // Two evenings differing only in whether the keeper sat in.
    for keeper_in in [true,false] {
        let mut world=world(&content);
        let at=town(&world);let index=tavern(&world);
        assert_eq!(act(&mut world,A,Act::KeepTavern),None);
        world.time=clock(ordinary(&content,1,2),1260);
        let (keeper,patron)=(world.players[A.index()].wallet,world.players[B.index()].wallet);
        let start=world.taverns[index].standing;
        let room:Vec<PlayerId>=if keeper_in {vec![A,B,C]} else {vec![B,C]};
        world.tavern_evening(at,1,&room);
        let had=|world:&World,id:PlayerId|world.players[id.index()].nerve.leisure.recent.iter().any(|had|had.pastime==singing);
        if keeper_in {
            assert_eq!(told(&world,"house-event-held"),[vec![A,B,C]]);
            assert!(had(&world,B)&&had(&world,C),"the room had the night");
            assert_eq!((world.players[A.index()].wallet,world.players[B.index()].wallet,world.taverns[index].takings[0]),(keeper+2*fee,patron-fee,2*fee));
            let physics=content.world_physics;
            let made=2*i64::from(physics.tavern_standing_patron)+i64::from(physics.tavern_standing_keeper)+i64::from(physics.tavern_standing_event);
            assert_eq!(i64::from(world.taverns[index].standing),i64::from(start)+mul_div(made-i64::from(start),i64::from(physics.tavern_standing_weight),1000));
        } else {
            assert!(told(&world,"house-event-held").is_empty());
            assert!(!had(&world,B),"no keeper, no night");
            assert_eq!(world.players[B.index()].wallet,patron);
        }
        sound(&mut world);
    }
}

/// A and B in one guild, C and D in another, both registered and of the fourth level; with
/// `feud`, the second has declared a feud on the first.
fn two_guilds(content:&Content,feud:bool)->(World,GroupId,GroupId) {
    let mut world=world(content);
    for (from,to) in [(A,B),(C,PlayerId(3))] {crate::guilds::tests::accept(&mut world,from,to);}
    let (first,second)=(world.players[A.index()].group.unwrap().group,world.players[C.index()].group.unwrap().group);
    // A guild of any level is a registered one, which has a rule.
    for group in [first,second] {let guild=&mut world.groups[group.index()].guild;guild.level=4;guild.rule=Some(a2_protocol::GuildRule::Founder);world.charter(group);}
    if feud {world.groups[second.index()].guild.stances.push(a2_protocol::GuildRelation {group:first,stance:a2_protocol::GuildStance::Feud,until:SimTime(1_000_000),promise:None});}
    world.queue.clear();
    (world,first,second)
}
/// Has someone sit in at the first town's noon session the next day, from twenty minutes
/// before it begins.
fn sit_in(world:&mut World,id:PlayerId)->Option<Failure> {
    world.time=clock(world.time.day()+1,700);
    let failure=world.apply(id,Turn {acts:Vec::new(),action:Action::HangOut {slot:0}}).action_failure;
    world.players[id.index()].activity=None;world.queue.clear();
    failure
}

#[test]
fn a_remote_party_member_does_not_join_a_tavern_session() {
    let content=shipped();let mut world=world(&content);
    world.join_party(A,B).unwrap();
    world.players[B.index()].body.location=content.locations.iter().find(|location|!location.safe).unwrap().id;
    world.time=clock(world.time.day()+1,700);world.queue.clear();world.sync_fame_fixture();
    let report=world.apply(A,Turn {acts:Vec::new(),action:Action::HangOut {slot:0}});
    assert_eq!(report.action_failure,None);
    assert!(world.players[A.index()].activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::HangOut {slot:0})));
    assert!(world.players[B.index()].activity.is_none());
    world.validate_invariants().unwrap();
}

#[test]
fn a_keeper_gives_the_house_to_their_guild_and_it_turns_away_whoever_belongs_to_a_guild_at_feud_with_it() {
    let content=shipped();
    // Two worlds differing only in whether the second guild is at feud with the first.
    for feud in [true,false] {
        let (mut world,first,_)=two_guilds(&content,feud);
        let index=tavern(&world);
        assert_eq!(act(&mut world,A,Act::KeepTavern),None);
        assert_eq!(act(&mut world,A,Act::TavernGuild {guild:false}),Some(Failure::InvalidParams),"the house is neutral ground already");
        assert_eq!(act(&mut world,A,Act::TavernGuild {guild:true}),None);
        assert_eq!((world.taverns[index].guild,told(&world,"tavern-given-to-guild")),(Some(first),vec![vec![A]]));
        assert_eq!(world.observe(C).here.life.tavern.unwrap().barred,feud);
        assert_eq!(sit_in(&mut world,C),feud.then_some(Failure::NotAllowedHere),"a member of a guild at feud with the house is turned away");
        assert_eq!(sit_in(&mut world,B),None,"the house's own guild sits in");
        assert_eq!(act(&mut world,A,Act::TavernGuild {guild:false}),None);
        assert_eq!(told(&world,"tavern-made-neutral"),[vec![A]]);
        assert_eq!(sit_in(&mut world,C),None,"neutral ground turns nobody away");
        sound(&mut world);
    }
    // Only a keeper who belongs to a guild gives the house to one.
    let content=shipped();let mut world=world(&content);
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    assert_eq!(act(&mut world,A,Act::TavernGuild {guild:true}),Some(Failure::InvalidParams));
}

#[test]
fn members_of_guilds_at_feud_meet_on_neutral_ground_and_nowhere_else() {
    let content=shipped();
    let (mut world,_,_)=two_guilds(&content,true);
    let at=town(&world);
    world.met_on_neutral_ground(at,B,C);
    assert_eq!(told(&world,"met-on-neutral-ground"),[vec![B,C]]);
    // A guild's house is no neutral ground.
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    assert_eq!(act(&mut world,A,Act::TavernGuild {guild:true}),None);
    world.met_on_neutral_ground(at,B,C);
    assert_eq!(told(&world,"met-on-neutral-ground").len(),1);
    // Nor do two of guilds at peace meet on it as feuding guilds.
    let (mut peace,_,_)=two_guilds(&content,false);
    peace.met_on_neutral_ground(at,B,C);
    assert!(told(&peace,"met-on-neutral-ground").is_empty());
}

#[test]
fn a_house_is_a_guilds_only_while_its_keeper_belongs_to_that_guild() {
    let content=shipped();
    let (mut world,first,_)=two_guilds(&content,true);
    let index=tavern(&world);
    assert_eq!(act(&mut world,A,Act::KeepTavern),None);
    assert_eq!(act(&mut world,A,Act::TavernGuild {guild:true}),None);
    assert_eq!(world.taverns[index].guild,Some(first));
    world.leave_group(A,a2_protocol::GroupLeaveReason::Company).unwrap();
    world.time=SimTime(world.time.day()*1440+1440);world.day_taverns();
    assert_eq!(world.taverns[index].guild,None);
    sound(&mut world);
}
