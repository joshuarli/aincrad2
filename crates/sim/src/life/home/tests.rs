//! What a home does to the people in it.
//!
//! These run on the shipped rules of lodging and keeping house, with a handful of places
//! and furnishings of the tests' own in place of the shipped ones: a let room with a
//! bath, a lease with a kitchen and a forge, a nearly free dormitory, a deed, a room in
//! another town, a bed, a lamp, a chest, a shelf and a loaf.

use std::sync::OnceLock;
use a2_base::{Lodging, Part, Permille, Signed, SimTime, Stock};
use a2_battle::BattlePack;
use a2_content::{DwellingDef, DwellingFeature, DwellingRung, FurnishingDef, FurnishingKind, ItemKindDef, ItemRarity};
use a2_protocol::{Act, Action, Turn};
use crate::state::Relationship;
use super::*;

const LOFT:DwellingId=DwellingId(0);
const MILL:DwellingId=DwellingId(1);
const DORMITORY:DwellingId=DwellingId(2);
const FARM:DwellingId=DwellingId(3);
const AWAY:DwellingId=DwellingId(4);
const A:PlayerId=PlayerId(0);
const B:PlayerId=PlayerId(1);
const C:PlayerId=PlayerId(2);

struct Fixture { content:Content, bed:ItemKindId, lamp:ItemKindId, chest:ItemKindId, shelf:ItemKindId, loaf:ItemKindId, weapon:ItemKindId }

fn fixture()->Fixture {
    static SHIPPED:OnceLock<Content>=OnceLock::new();
    let mut content=SHIPPED.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()).clone();
    // These worlds' queues are emptied, and where a pack has rules for eating a person
    // arrives fed with that condition's end waiting in it, as grief has after a death, so
    // this one has rules for neither.
    content.population.count=4;content.population.cast=false;content.fare=None;content.leisure=Default::default();content.nerve=Default::default();content.nerve_entries.clear();
    let town=content.population.start;
    let other=content.locations.iter().find(|location|location.safe&&location.id!=town).unwrap().id;
    let place=|raw:u16,name:&str,location,rung,rent:Option<u32>,price:Option<u32>,beds,comfort,features:&[DwellingFeature],furnish_slots|DwellingDef {id:DwellingId(raw),name:name.into(),location,rung,rent_weekly:rent,price,beds,comfort,features:features.to_vec(),furnish_slots,describe:String::new(),drawback:String::new()};
    content.dwellings=vec![
        place(0,"Loft",town,DwellingRung::LetRoom,Some(420),None,2,3,&[DwellingFeature::Bath],2),
        place(1,"Mill",town,DwellingRung::Lease,Some(900),None,3,2,&[DwellingFeature::Kitchen,DwellingFeature::Forge],4),
        place(2,"Dormitory",town,DwellingRung::LetRoom,Some(30),None,3,1,&[],1),
        place(3,"Farm",town,DwellingRung::Deed,None,Some(5000),2,4,&[DwellingFeature::Garden,DwellingFeature::Larder],4),
        place(4,"Garret",other,DwellingRung::LetRoom,Some(150),None,1,1,&[],1),
    ];
    let mut kind=|name:&str,kind,buy_price|{
        let id=ItemKindId(u16::try_from(content.items.len()).unwrap());
        content.items.push(ItemKindDef {id,name:name.into(),kind,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price,sell_price:buy_price/4,weapon_type:None, armor_slot:if kind==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}});
        id
    };
    let (bed,lamp,chest,shelf)=(kind("Fixture Bed",ItemKind::Furnishing,400),kind("Fixture Lamp",ItemKind::Furnishing,120),kind("Fixture Chest",ItemKind::Furnishing,200),kind("Fixture Shelf",ItemKind::Furnishing,80));
    let loaf=kind("Fixture Loaf",ItemKind::Food,10);
    content.furnishings=[(bed,FurnishingKind::Bed,2),(lamp,FurnishingKind::Lamp,1),(chest,FurnishingKind::Chest,0),(shelf,FurnishingKind::Shelf,0)].into_iter().map(|(item,kind,comfort)|FurnishingDef {item,kind,comfort}).collect();
    let weapon=content.items.iter().find(|item|item.kind==ItemKind::Weapon&&item.buy_price>0).unwrap().id;
    Fixture {content,bed,lamp,chest,shelf,loaf,weapon}
}
/// A world of four strangers with nothing scheduled.
fn world(fixture:&Fixture)->World {
    let mut world=World::new(&fixture.content,&BattlePack::default(),7);
    world.queue.clear();
    for player in &mut world.players {player.relations.clear();}
    world
}
/// Sets the fixture endowment while retaining any spending already exercised.
fn fund(world:&mut World,id:PlayerId,col:u32) {
    let wallet=&mut world.players[id.index()].wallet;
    world.money_initial=world.money_initial.checked_sub(u64::from(*wallet)).unwrap().checked_add(u64::from(col)).unwrap();*wallet=col;world.ledger.money_sources[crate::ledger::MoneySource::Birth as usize]=world.money_initial;
}
/// Begins a day as far as homes are concerned, with whatever anyone was doing dropped.
fn turn_to(world:&mut World,day:u32) {
    world.queue.clear();
    for player in &mut world.players {player.activity=None;}
    world.move_clock(SimTime(day*1440));world.day_home();
}
fn on_day(world:&mut World,day:u32) {turn_to(world,day);world.validate_invariants().unwrap();}
fn kill(world:&mut World,id:PlayerId) {
    let location=world.players[id.index()].body.location;
    world.players[id.index()].body.hp=0;world.die(id,location,&[],&[],&[],crate::state::DeathCause::Unknown);
}
fn told(world:&World,kind:&str)->Vec<Vec<PlayerId>> {
    world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==kind).map(|event|event.actors.clone()).collect()
}
fn befriend(world:&mut World,a:PlayerId,b:PlayerId) {
    for (from,to) in [(a,b),(b,a)] {
        let relations=&mut world.players[from.index()].relations;
        relations.retain(|relation|relation.to!=to);
        relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to,familiarity:Permille::new(500),trust:Signed::new(300),affinity:Signed::new(500),respect:Permille::new(300),friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        relations.sort_by_key(|relation|relation.to);
    }
}
fn relation(world:&World,from:PlayerId,to:PlayerId)->(i32,i32) {
    world.players[from.index()].relations.iter().find(|relation|relation.to==to).map_or((0,0),|relation|(i32::from(relation.trust.get()),i32::from(relation.affinity.get())))
}
fn condition(world:&World,name:&str)->ConditionId {world.content.conditions.iter().find(|condition|condition.name==name).unwrap().id}
fn holds(world:&World,id:PlayerId,name:&str)->bool {let kind=condition(world,name);world.players[id.index()].conditions.iter().any(|held|held.kind==kind)}
/// Has someone rest six hours where they stand, in the bed they would lie down in.
fn sleep(world:&mut World,id:PlayerId) {
    world.players[id.index()].conditions.clear();
    let report=world.apply(id,Turn {acts:Vec::new(),action:Action::Rest {hours:6}});
    assert_eq!(report.action_failure,None);
    let woken=world.time.plus_minutes(360);world.move_clock(woken);world.complete_episode(id);
}
/// Moves the world on a day, to the same hour of the next night.
fn next_night(world:&mut World) {let next=world.time.plus_minutes(1440);world.move_clock(next);}

#[test]
fn a_rest_is_slept_in_the_bed_the_sleeper_can_pay_for() {
    // Rest slow enough that six hours on the ground or in a bunk leaves some tiredness either
    // way, so how much each bed restores can be compared.
    let mut fixture=fixture();fixture.content.tuning.rest_fatigue_per_hour=100;let mut world=world(&fixture);
    let price=u32::from(world.content.locations[world.players[0].body.location.index()].inn_price);
    assert!(price>0,"the first town's inn is not free");
    fund(&mut world,A,10_000);
    // A bunk is the inn's own price and leaves nothing behind; a room costs a multiple and is slept well in.
    world.players[0].policy.lodging=Lodging::Bunk;
    assert_eq!(world.observe(A).here.inn.unwrap().fee,price);
    sleep(&mut world,A);
    assert_eq!((world.players[0].wallet,world.players[0].home.nights,world.players[0].home.inn_paid),(10_000-price,[0,1,0,0],price));
    assert!(!holds(&world,A,"slept-well")&&!holds(&world,A,"slept-rough")&&!holds(&world,A,"slept-badly"));
    // The stay already paid for covers the same bed, and a dearer one is paid for afresh.
    assert_eq!(world.observe(A).here.inn.unwrap().fee,0);
    world.players[0].policy.lodging=Lodging::Room;
    assert_eq!(world.observe(A).here.inn.unwrap().fee,0,"and it is that bed they lie down in until the stay is out");
    next_night(&mut world);
    let room=world.observe(A).here.inn.unwrap().fee;
    assert!(room>price);
    sleep(&mut world,A);
    assert_eq!((world.players[0].wallet,world.players[0].home.nights),(10_000-price-room,[0,1,1,0]));
    assert!(holds(&world,A,"slept-well"));
    // Out of doors costs nothing, restores less, and is felt.
    world.players[0].policy.lodging=Lodging::Rough;world.players[1].policy.lodging=Lodging::Bunk;
    fund(&mut world,B,10_000);
    next_night(&mut world);
    for id in [A,B] {world.players[id.index()].body.fatigue=900;}
    let before=world.players[0].wallet;
    sleep(&mut world,A);sleep(&mut world,B);
    assert_eq!((world.players[0].wallet,world.players[0].home.nights),(before,[1,1,1,0]));
    assert!(holds(&world,A,"slept-rough"));
    assert!(world.players[0].body.fatigue>world.players[1].body.fatigue,"a night on the ground restores less than a bunk");
    // Someone who cannot pay for the bed they chose is refused, and nobody of their group is charged.
    next_night(&mut world);
    world.players[0].policy.lodging=Lodging::Room;fund(&mut world,A,1);
    let purse=world.players[1].wallet;
    assert_eq!(world.take_beds(&[B,A]),Err(Failure::InsufficientCol));
    assert_eq!(world.players[1].wallet,purse);
}

#[test]
fn a_night_is_one_a_day_and_a_bed_is_paid_for_once_for_it_and_a_rest_by_day_is_no_night() {
    let mut fixture=fixture();
    fixture.content.leisure.daylight=(360,1080);
    let mut world=world(&fixture);
    let price=u32::from(world.content.locations[world.players[0].body.location.index()].inn_price);
    fund(&mut world,A,10_000);
    world.players[0].policy.lodging=Lodging::Bunk;
    let at=|day:u32,minute:u32|SimTime(day*1440+minute-a2_base::time::T0_MINUTE_OF_DAY);
    let kept=|world:&World|(world.players[0].home.nights,10_000-world.players[0].wallet);
    // Eleven at night till five: a night in a bunk, paid for.
    world.move_clock(at(0,1380));sleep(&mut world,A);
    assert_eq!((world.time,kept(&world)),(at(1,300),([0,1,0,0],price)));
    // Lying on till eleven is the same night and the same bed.
    sleep(&mut world,A);
    assert_eq!(kept(&world),([0,1,0,0],price));
    // An afternoon's rest is no night. Last night's bed was theirs till noon: this is the bed for the night to come, taken early.
    world.move_clock(at(1,780));sleep(&mut world,A);
    assert_eq!(kept(&world),([0,1,0,0],2*price),"one in the afternoon till seven");
    // That night is another night, in the bed already paid for.
    world.move_clock(at(1,1380));sleep(&mut world,A);
    assert_eq!(kept(&world),([0,2,0,0],2*price));
    // Two long rests in one dark are one night and one night's bed.
    world.move_clock(at(2,1140));sleep(&mut world,A);sleep(&mut world,A);
    assert_eq!((world.time,kept(&world)),(at(3,420),([0,3,0,0],3*price)),"seven till one and one till seven");
    // Out of doors it is the same: one night a day, and one night's hardship.
    let mut rough=self::world(&fixture);
    rough.players[0].policy.lodging=Lodging::Rough;
    rough.move_clock(at(0,1140));sleep(&mut rough,A);
    let after=rough.players[0].nerve.stress;
    rough.players[0].conditions.clear();sleep(&mut rough,A);
    assert_eq!((rough.players[0].home.nights,rough.players[0].nerve.stress),([1,0,0,0],after));
    world.queue.clear();world.validate_invariants().unwrap();
}

#[test]
fn a_home_is_slept_in_for_nothing_and_by_its_comfort() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B] {fund(&mut world,id,2_000);}
    world.rent(A,LOFT).unwrap();world.rent(B,DORMITORY).unwrap();
    let (loft,dormitory)=(world.players[0].wallet,world.players[1].wallet);
    // Whatever bed they would take at an inn, each sleeps at home and pays nothing.
    world.players[0].policy.lodging=Lodging::Room;world.players[1].policy.lodging=Lodging::Room;
    assert_eq!(world.observe(A).here.inn.unwrap().fee,0);
    sleep(&mut world,A);sleep(&mut world,B);
    assert_eq!((world.players[0].wallet,world.players[1].wallet),(loft,dormitory));
    assert_eq!((world.players[0].home.nights,world.players[1].home.nights),([0,0,0,1],[0,0,0,1]));
    // A place as comfortable as a person needs is slept well in; one two short of it, badly.
    assert_eq!((world.home_comfort(A),world.home_comfort(B),world.comfort_need(A)),(3,1,3));
    assert!(holds(&world,A,"slept-well")&&holds(&world,B,"slept-badly"));
    // A short rest is not a night.
    world.players[0].conditions.clear();
    world.take_beds(&[A]).unwrap();world.slept(&[A],120);
    assert!(world.players[0].conditions.is_empty());
    assert_eq!(world.players[0].home.nights[3],1);
    // Nights slept anywhere but home are counted in a row, and a night at home ends the count.
    world.players[0].body.location=world.content.dwellings[AWAY.index()].location;world.players[0].policy.lodging=Lodging::Bunk;
    next_night(&mut world);sleep(&mut world,A);next_night(&mut world);sleep(&mut world,A);
    assert_eq!(world.observe(A).me.home.unwrap().nights_away,2);
    world.players[0].body.location=world.content.population.start;
    next_night(&mut world);sleep(&mut world,A);
    assert_eq!(world.observe(A).me.home.unwrap().nights_away,0);
}

#[test]
fn renting_takes_a_vacant_bed_for_a_week_paid_now() {
    let fixture=fixture();let mut world=world(&fixture);
    let town=world.content.population.start;
    fund(&mut world,A,400);
    assert_eq!(world.rent(A,DwellingId(99)),Err(Failure::TargetUnavailable));
    assert_eq!(world.rent(A,AWAY),Err(Failure::NotAtLocation));
    assert_eq!(world.rent(A,LOFT),Err(Failure::InsufficientCol));
    assert_eq!(world.players[0].home.dwelling,None);
    // Anyone in the town sees the place, that it is free, and what it would cost them.
    let quote=world.observe(A).here.life.housing.dwellings.into_iter().find(|quote|quote.dwelling==LOFT).unwrap();
    assert_eq!((quote.tenants.len(),quote.vacant,quote.open,quote.due,quote.weekly),(0,2,true,420,420));
    fund(&mut world,A,1_000);
    let report=world.apply(A,Turn {acts:vec![Act::Rent {dwelling:LOFT}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    assert_eq!((world.players[0].wallet,world.players[0].home.dwelling,world.players[0].home.rent_paid),(580,Some(LOFT),420));
    assert_eq!((world.dwellings[LOFT.index()].tenants.clone(),world.dwellings[LOFT.index()].paid_through_day),(vec![A],6));
    assert_eq!(told(&world,"home-taken"),[vec![A]]);
    // A person holds one home.
    assert_eq!(world.rent(A,DORMITORY),Err(Failure::InvalidParams));
    // A let room is let by the bed: the second tenant owes a bed's rent for the days left of the week.
    fund(&mut world,B,1_000);fund(&mut world,C,1_000);
    world.move_clock(SimTime(3*1440));
    assert_eq!(world.observe(B).here.life.housing.dwellings.iter().find(|quote|quote.dwelling==LOFT).map(|quote|(quote.vacant,quote.open,quote.due,quote.weekly)),Some((1,true,240,420)));
    world.rent(B,LOFT).unwrap();
    assert_eq!((world.players[1].wallet,world.dwellings[LOFT.index()].tenants.clone()),(760,vec![A,B]));
    assert_eq!(told(&world,"household-formed"),[vec![B,A]]);
    assert_eq!(world.rent(C,LOFT),Err(Failure::TargetUnavailable),"every bed is taken");
    // A lease is taken whole by whoever takes it first, and after that only by invitation.
    world.rent(C,MILL).unwrap();
    assert_eq!(world.players[2].wallet,100);
    world.move_out(B).unwrap();
    assert_eq!(world.rent(B,MILL),Err(Failure::NotAllowedHere));
    assert_eq!((told(&world,"household-split"),world.players[1].home.dwelling),(vec![vec![B,A]],None));
    // A deed is bought once and nothing falls due on it.
    fund(&mut world,B,5_000);
    world.rent(B,FARM).unwrap();
    assert_eq!(world.players[1].wallet,0);
    on_day(&mut world,40);
    assert_eq!((world.players[1].home.dwelling,world.observe(B).me.home.unwrap().share,told(&world,"rent-missed").iter().filter(|actors|actors[0]==B).count()),(Some(FARM),0,0));
    assert_eq!(world.players[1].body.location,town);
}

#[test]
fn rent_falls_due_each_week_and_a_second_missed_week_is_eviction() {
    let fixture=fixture();let mut world=world(&fixture);
    fund(&mut world,A,1_300);
    world.rent(A,LOFT).unwrap();
    let sword=world.create_item(fixture.weapon,A, crate::ledger::Source::Birth);
    world.stow(A,&Bundle {goods:vec![Good::Item {item:sword}]}).unwrap();
    // Nothing is taken while the paid week lasts, and a week's rent on the day after it.
    on_day(&mut world,6);
    assert_eq!(world.players[0].wallet,880);
    on_day(&mut world,7);
    assert_eq!((world.players[0].wallet,world.dwellings[LOFT.index()].paid_through_day),(460,13));
    on_day(&mut world,14);
    assert_eq!((world.players[0].wallet,world.observe(A).me.home.unwrap().missed),(40,0));
    // A week that cannot be paid is a week's grace, which the tenant is told of.
    on_day(&mut world,21);
    let home=world.observe(A).me.home.unwrap();
    assert_eq!((world.players[0].wallet,home.missed,home.owed,home.paid_through_day),(40,1,420,27));
    assert_eq!(told(&world,"rent-missed"),[vec![A]]);
    // Paying what is owed with the next week clears it.
    let mut caught_up=world.clone();
    fund(&mut caught_up,A,900);
    on_day(&mut caught_up,28);
    assert_eq!((caught_up.players[0].wallet,caught_up.observe(A).me.home.unwrap().missed,caught_up.players[0].home.rent_paid),(60,0,420*5));
    // A second missed week puts the tenant out, and what they kept there is sold against the debt.
    on_day(&mut world,28);
    assert_eq!((world.players[0].home.dwelling,world.dwellings[LOFT.index()].tenants.len()),(None,0));
    assert_eq!(told(&world,"evicted"),[vec![A]]);
    assert_eq!(world.items[sword.index()].owner,ItemOwner::Dwelling(LOFT));
    let sale=&world.dwellings[LOFT.index()].sale;
    assert_eq!((sale.len(),sale[0].of,sale[0].good.clone()),(1,A,Good::Item {item:sword}));
    assert!(world.observe(A).here.life.housing.dwellings.iter().any(|quote|quote.dwelling==LOFT&&quote.open&&quote.vacant==2),"the place is free again");
}

#[test]
fn a_missed_week_and_being_put_out_each_weigh_as_a_debt_come_due() {
    let mut fixture=fixture();
    fixture.content.leisure.strain=vec![(a2_base::ids::StressCauseId(a2_content::stats::StressCauseName::Debt as u16),10)];
    let mut world=world(&fixture);
    fund(&mut world,A,420);
    world.rent(A,LOFT).unwrap();
    on_day(&mut world,7);
    assert_eq!((world.players[0].nerve.stress,told(&world,"rent-missed").len()),(10,1));
    on_day(&mut world,14);
    assert_eq!((world.players[0].nerve.stress,world.players[0].home.dwelling,told(&world,"evicted").len()),(20,None,1));
}

#[test]
fn a_share_of_one_rent_left_unpaid_is_remembered_by_those_who_share_it() {
    let fixture=fixture();let mut world=world(&fixture);
    fund(&mut world,A,3_000);fund(&mut world,B,450);
    befriend(&mut world,A,B);
    world.rent(A,MILL).unwrap();
    // A place held by invitation is taken by being asked into it.
    let window_open=world.time;
    let report=world.apply(A,Turn {acts:vec![Act::Propose {to:B,proposal:Proposal::Tenancy {dwelling:MILL},via:None}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    let message=*world.players[1].standing.inbox.last().unwrap();
    let report=world.apply(B,Turn {acts:vec![Act::Reply {message,accept:true}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    assert_eq!(world.time,window_open);
    // Two share the one rent: the newcomer paid half of a week for the whole week left.
    assert_eq!((world.dwellings[MILL.index()].tenants.clone(),world.players[1].wallet,world.observe(B).me.home.unwrap().share),(vec![A,B],0,450));
    assert_eq!(told(&world,"household-formed"),[vec![B,A]]);
    world.validate_invariants().unwrap();
    // The one who cannot pay their share is thought the less of by the one who can.
    let before=relation(&world,A,B).0;
    on_day(&mut world,7);
    assert_eq!((world.players[0].wallet,world.players[1].wallet),(3_000-900-450,0));
    assert_eq!(told(&world,"rent-missed"),[vec![B,A]]);
    assert!(relation(&world,A,B).0<before,"a housemate's unpaid share costs trust");
    on_day(&mut world,14);
    assert_eq!((told(&world,"evicted"),world.dwellings[MILL.index()].tenants.clone()),(vec![vec![B,A]],vec![A]));
    assert_eq!(world.observe(A).me.home.unwrap().share,900,"the rent is one tenant's again");
}

#[test]
fn a_week_under_one_roof_warms_housemates_and_what_grates_wears_on_them() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B,C] {fund(&mut world,id,1_000);world.rent(id,DORMITORY).unwrap();}
    let restless=world.content.traits.iter().find(|held|held.name=="restless-sleeper").unwrap().id;
    // Only what the third bears matters here, so their sheet is not one a person could be built with.
    world.players[2].sheet.traits=vec![(restless,1)];
    let before=[relation(&world,A,B),relation(&world,B,A),relation(&world,A,C),relation(&world,C,A)];
    turn_to(&mut world,7);
    let after=[relation(&world,A,B),relation(&world,B,A),relation(&world,A,C),relation(&world,C,A)];
    assert!(after[0].1>before[0].1&&after[1].1>before[1].1,"two who share a roof like each other better for the week");
    assert_eq!(after[0].1-before[0].1,after[3].1-before[3].1,"the restless sleeper warms to the others as anyone does");
    assert!(after[2].1<before[2].1,"and is liked the less for the nights they kept the others awake");
    // Nothing passes between people on a day no week begins.
    turn_to(&mut world,8);
    assert_eq!([relation(&world,A,B),relation(&world,B,A),relation(&world,A,C),relation(&world,C,A)],after);
}

#[test]
fn a_store_is_common_and_what_is_taken_from_another_is_recorded() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B] {fund(&mut world,id,1_000);}
    // Two of something that is kept by the stack, as anything loose is.
    let potion=ItemKindId(1);
    for id in [A,B] {world.players[id.index()].inventory.insert(potion,2);world.ledger.item_source(potion,crate::ledger::Source::Birth,2);}
    let sword=world.create_item(fixture.weapon,A, crate::ledger::Source::Birth);
    world.add_stock(A,Stock::Metal,12, Some(crate::ledger::Source::Birth)).unwrap();
    let goods=Bundle {goods:vec![Good::Item {item:sword},Good::Stock {stock:Stock::Metal,amount:10},Good::Items {kind:potion,qty:1}]};
    assert_eq!(world.stow(A,&goods),Err(Failure::TargetUnavailable),"someone with no home has nowhere to keep anything");
    world.rent(A,LOFT).unwrap();world.rent(B,LOFT).unwrap();
    // A bundle is stowed whole or not at all.
    let held=world.players[0].clone();let flows=world.ledger.clone();
    assert_eq!(world.stow(A,&Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:10},Good::Stock {stock:Stock::Wood,amount:1}]}),Err(Failure::MissingItems));
    assert_eq!((&world.players[0],world.dwellings[LOFT.index()].store.len()),(&held,0));
    let report=world.apply(A,Turn {acts:vec![Act::Stow {goods:goods.clone()}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    assert_eq!((world.players[0].making.stocks[Stock::Metal.index()],world.players[0].unique_items.contains(&sword),world.items[sword.index()].owner.clone()),(2,false,ItemOwner::Dwelling(LOFT)));
    assert_eq!(world.observe(B).me.home.unwrap().store,goods.goods.iter().map(|good|Lot {by:A,good:good.clone()}).collect::<Vec<_>>(),"a housemate sees what is kept and whose it is");
    world.validate_invariants().unwrap();
    // Taking back one's own is nobody's business.
    world.take_stowed(A,&Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:4}]}).unwrap();assert_eq!(world.ledger,flows,"stowing and taking are transfers");
    assert!(world.dwellings[LOFT.index()].takings.is_empty());
    // Nobody takes what is not there, and away from home nothing can be reached.
    assert_eq!(world.take_stowed(B,&Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:7}]}),Err(Failure::MissingItems));
    world.players[1].body.location=world.content.dwellings[AWAY.index()].location;
    assert_eq!(world.take_stowed(B,&Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:6}]}),Err(Failure::NotAtLocation));
    world.players[1].body.location=world.content.population.start;
    // A housemate may take what another put there, and it is written down who took what of whose.
    let report=world.apply(B,Turn {acts:vec![Act::Take {goods:Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:6},Good::Item {item:sword},Good::Items {kind:potion,qty:1}]}}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    assert_eq!((world.players[1].making.stocks[Stock::Metal.index()],world.items[sword.index()].owner.clone()),(6,ItemOwner::Player(B)));
    let takings=&world.dwellings[LOFT.index()].takings;
    assert_eq!((takings.len(),takings.iter().all(|taking|taking.who==B&&taking.of==A)),(3,true));
    assert!(world.dwellings[LOFT.index()].store.is_empty());
    world.validate_invariants().unwrap();
    // Leaving after that is told as what it is.
    world.move_out(B).unwrap();
    assert_eq!((told(&world,"store-emptied"),told(&world,"household-split")),(vec![vec![B,A]],vec![vec![B,A]]));
    world.validate_invariants().unwrap();
}

#[test]
fn someone_who_only_took_their_own_leaves_without_remark_and_carries_it_away() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B] {fund(&mut world,id,1_000);world.rent(id,LOFT).unwrap();}
    let sword=world.create_item(fixture.weapon,B, crate::ledger::Source::Birth);
    world.add_stock(B,Stock::Hide,5, Some(crate::ledger::Source::Birth)).unwrap();world.add_stock(A,Stock::Hide,3, Some(crate::ledger::Source::Birth)).unwrap();
    world.stow(B,&Bundle {goods:vec![Good::Item {item:sword},Good::Stock {stock:Stock::Hide,amount:5}]}).unwrap();
    world.stow(A,&Bundle {goods:vec![Good::Stock {stock:Stock::Hide,amount:3}]}).unwrap();
    world.move_out(B).unwrap();
    assert!(told(&world,"store-emptied").is_empty());
    assert_eq!((world.players[1].making.stocks[Stock::Hide.index()],world.items[sword.index()].owner.clone()),(5,ItemOwner::Player(B)));
    assert_eq!(world.dwellings[LOFT.index()].store,[Lot {by:A,good:Good::Stock {stock:Stock::Hide,amount:3}}]);
    world.validate_invariants().unwrap();
}

#[test]
fn a_home_gives_its_stations_free_and_a_step_better_to_those_who_live_there() {
    let fixture=fixture();let mut world=world(&fixture);
    fund(&mut world,A,2_000);
    let town=world.content.towns.iter().find(|town|town.location==world.content.population.start).map(|town|u32::from(town.kitchen_fee));
    // Without a home there is at most a town's kitchen, for its fee.
    assert_eq!(world.station(A,Station::Kitchen),town.map(|fee|StationAccess {fee,shift:0}));
    assert_eq!(world.station(A,Station::Forge),None);
    world.rent(A,MILL).unwrap();
    let own=Some(StationAccess {fee:0,shift:world.content.household.station_shift});
    assert!(world.content.household.station_shift>0);
    assert_eq!((world.station(A,Station::Kitchen),world.station(A,Station::Forge),world.station(A,Station::Loom)),(own,own,None));
    assert_eq!(world.station(B,Station::Forge),None,"a home's forge is its tenants'");
    // Away from home it is not to hand.
    world.players[0].body.location=world.content.dwellings[AWAY.index()].location;
    assert_eq!(world.station(A,Station::Forge),None);
}

#[test]
fn furnishing_adds_comfort_up_to_what_the_rung_can_be_brought_to() {
    let fixture=fixture();let mut world=world(&fixture);
    fund(&mut world,A,2_000);
    let (bed,lamp,other,sword)=(world.create_item(fixture.bed,A, crate::ledger::Source::Birth),world.create_item(fixture.lamp,A, crate::ledger::Source::Birth),world.create_item(fixture.bed,A, crate::ledger::Source::Birth),world.create_item(fixture.weapon,A, crate::ledger::Source::Birth));
    assert_eq!(world.furnish(A,bed),Err(Failure::TargetUnavailable));
    world.rent(A,LOFT).unwrap();
    assert_eq!(world.furnish(A,sword),Err(Failure::InvalidParams),"only a furnishing furnishes");
    assert_eq!(world.furnish(B,bed),Err(Failure::TargetUnavailable));
    let report=world.apply(A,Turn {acts:vec![Act::Furnish {item:bed}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    // Three of its own and two for the bed: the most a let room can be brought to.
    let cap=world.content.household.tenure(DwellingRung::LetRoom).unwrap().comfort_cap;
    assert_eq!((world.home_comfort(A),cap,world.items[bed.index()].owner.clone()),(5,5,ItemOwner::Dwelling(LOFT)));
    assert_eq!(told(&world,"home-furnished"),[vec![A]],"a new band of comfort is told");
    world.furnish(A,lamp).unwrap();
    assert_eq!(world.home_comfort(A),cap,"what stands in a place cannot lift it past its rung");
    assert_eq!(told(&world,"home-furnished").len(),1);
    assert_eq!(world.furnish(A,other),Err(Failure::TargetUnavailable),"every slot is taken");
    // What stands in a home is taken down as it is taken from the store.
    world.take_stowed(A,&Bundle {goods:vec![Good::Item {item:lamp}]}).unwrap();
    assert_eq!((world.dwellings[LOFT.index()].furnishings.clone(),world.items[lamp.index()].owner.clone()),(vec![bed],ItemOwner::Player(A)));
    world.validate_invariants().unwrap();
}

/// What a naming and an inheritance follow: the plan the owner adopted, and the death.
#[test]
fn naming_an_heir_follows_the_plan_and_the_inheritance_follows_the_death() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B] {fund(&mut world,id,1_000);}
    befriend(&mut world,A,B);
    let here=world.players[A.index()].body.location;
    let adoption=world.record(Receipt::IntentionChange {planner:A,active:1,method:None},here);
    world.players[A.index()].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:a2_base::FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:a2_base::FixedVec::new(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:a2_base::FixedVec::new()}).into();
    world.players[A.index()].mind.intention.record_adoption(adoption);
    world.time=world.time.plus_minutes(1);
    world.name_heir(A,Some(B)).unwrap();
    let causes=|world:&World,kind:&str|{
        let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name==kind).unwrap();
        event.reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(cause)=>Some(cause),_=>None}).collect::<Vec<_>>()
    };
    assert_eq!(causes(&world,"heir-named"),vec![adoption]);
    world.rent(A,LOFT).unwrap();
    world.time=world.time.plus_minutes(1);
    kill(&mut world,A);
    let crate::state::Life::Dead {event:death,..}=world.players[A.index()].life else {panic!("they died");};
    assert_eq!(causes(&world,"home-inherited"),vec![death]);
}

/// An heir is named for what the owner has to leave: the home they hold when they name one, if any.
#[test]
fn naming_an_heir_records_the_home_the_owner_holds_then() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B,C] {fund(&mut world,id,1_000);}
    befriend(&mut world,A,B);befriend(&mut world,A,C);
    let homes=|world:&World|world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="heir-named").map(|event|event.second).collect::<Vec<_>>();
    world.name_heir(A,Some(B)).unwrap();
    world.rent(A,LOFT).unwrap();
    world.name_heir(A,Some(C)).unwrap();
    assert_eq!(homes(&world),vec![None,Some(i32::from(LOFT.0))]);
}

#[test]
fn an_heir_is_left_what_was_theirs_and_the_first_call_on_the_bed() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B,C] {fund(&mut world,id,1_000);}
    // An heir is a living friend, and naming one is told once.
    assert_eq!(world.name_heir(A,Some(A)),Err(Failure::InvalidParams));
    assert_eq!(world.name_heir(A,Some(B)),Err(Failure::InvalidParams),"a stranger is not an heir");
    befriend(&mut world,A,B);
    let report=world.apply(A,Turn {acts:vec![Act::NameHeir {heir:Some(B)}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    world.name_heir(A,Some(B)).unwrap();
    assert_eq!((world.players[0].home.heir,told(&world,"heir-named")),(Some(B),vec![vec![A,B]]));
    world.rent(A,LOFT).unwrap();
    let (sword,bed)=(world.create_item(fixture.weapon,A, crate::ledger::Source::Birth),world.create_item(fixture.bed,A, crate::ledger::Source::Birth));
    world.stow(A,&Bundle {goods:vec![Good::Item {item:sword}]}).unwrap();world.furnish(A,bed).unwrap();
    kill(&mut world,A);
    world.validate_invariants().unwrap();
    assert_eq!(told(&world,"home-inherited"),[vec![B,A]]);
    // Until the paid week is out the place is the heir's to take, for nothing, and nobody else's.
    let quote=|world:&World,id:PlayerId|world.observe(id).here.life.housing.dwellings.into_iter().find(|quote|quote.dwelling==LOFT).unwrap();
    assert_eq!((quote(&world,B).open,quote(&world,B).due,quote(&world,B).left,quote(&world,C).open),(true,0,vec![Good::Item {item:sword}],false));
    assert_eq!(world.rent(C,LOFT),Err(Failure::TargetUnavailable));
    // What was left can be fetched without living there, and by nobody but the heir.
    assert_eq!(world.take_stowed(C,&Bundle {goods:vec![Good::Item {item:sword}]}),Err(Failure::TargetUnavailable));
    let mut fetched=world.clone();
    fetched.take_stowed(B,&Bundle {goods:vec![Good::Item {item:sword}]}).unwrap();
    assert_eq!(fetched.items[sword.index()].owner,ItemOwner::Player(B));
    // The heir who moves in takes on the week already paid for, and the rent after it.
    let purse=world.players[1].wallet;
    world.rent(B,LOFT).unwrap();
    assert_eq!((world.players[1].wallet,world.dwellings[LOFT.index()].paid_through_day,world.dwellings[LOFT.index()].estate_of),(purse,6,None));
    assert_eq!((world.observe(B).me.home.unwrap().store,world.dwellings[LOFT.index()].furnishings.clone()),(vec![Lot {by:B,good:Good::Item {item:sword}}],vec![bed]));
    on_day(&mut world,7);
    assert_eq!(world.players[1].wallet,purse-420);
    assert!(told(&world,"estate-sale").is_empty());
}

#[test]
fn packed_retail_share_prices_unlisted_estate_goods_before_the_markdown() {
    for (share,expected) in [(500,25),(1000,50),(2000,100)] {
        let mut fixture=fixture();
        fixture.content.world_physics.fallback_retail_share=share;
        fixture.content.household.estate_markdown=500;
        fixture.content.items[fixture.bed.index()].buy_price=0;
        fixture.content.items[fixture.bed.index()].sell_price=100;
        let mut world=world(&fixture);fund(&mut world,A,1_000);world.rent(A,LOFT).unwrap();
        let bed=world.create_item(fixture.bed,A,crate::ledger::Source::Birth);
        world.stow(A,&Bundle {goods:vec![Good::Item {item:bed}]}).unwrap();
        kill(&mut world,A);on_day(&mut world,7);
        let estate=world.observe(B).here.life.housing.estate;
        assert_eq!(estate.iter().find(|lot|lot.item==Some(bed)).unwrap().price,expected);
        world.validate_invariants().unwrap();
    }
}

#[test]
fn a_home_nobody_is_left_is_cleared_when_the_paid_week_ends_and_sold_marked_down() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B] {fund(&mut world,id,1_000);}
    // Two of something that is kept by the stack, as anything loose is.
    let potion=ItemKindId(1);
    for id in [A,B] {world.players[id.index()].inventory.insert(potion,2);world.ledger.item_source(potion,crate::ledger::Source::Birth,2);}
    world.rent(A,LOFT).unwrap();
    let (sword,bed)=(world.create_item(fixture.weapon,A, crate::ledger::Source::Birth),world.create_item(fixture.bed,A, crate::ledger::Source::Birth));
    world.add_stock(A,Stock::Metal,5, Some(crate::ledger::Source::Birth)).unwrap();
    world.stow(A,&Bundle {goods:vec![Good::Item {item:sword},Good::Items {kind:potion,qty:2},Good::Stock {stock:Stock::Metal,amount:5}]}).unwrap();
    world.furnish(A,bed).unwrap();
    kill(&mut world,A);
    // The place stands shut for the week that was paid for.
    on_day(&mut world,6);
    assert_eq!((world.rent(B,LOFT),world.dwellings[LOFT.index()].sale.len()),(Err(Failure::TargetUnavailable),0));
    on_day(&mut world,7);
    assert_eq!(told(&world,"estate-sale"),[vec![A]]);
    // Everything a vendor would sell is on sale at the town's general vendor, at the pack's markdown.
    let markdown=u32::from(world.content.household.estate_markdown);
    let estate=world.observe(B).here.life.housing.estate;
    let price=|kind:ItemKindId|u32::from(fixture.content.items[kind.index()].buy_price)*markdown/1000;
    assert_eq!(estate.iter().map(|lot|(lot.kind,lot.item,lot.qty,lot.price)).collect::<Vec<_>>(),[(fixture.weapon,Some(sword),1,price(fixture.weapon)),(potion,None,2,price(potion)),(fixture.bed,Some(bed),1,price(fixture.bed))]);
    assert!(markdown<1000);
    let vendor=estate[0].vendor;
    assert!(world.observe(B).here.life.housing.dwellings.iter().any(|quote|quote.dwelling==LOFT&&quote.open),"and the place can be taken again");
    // What is bought keeps whose it was.
    let (purse,held)=(world.players[1].wallet,world.players[1].inventory.get(&potion).copied().unwrap_or(0));
    let report=world.apply(B,Turn {acts:vec![Act::Buy {vendor,item:fixture.weapon,qty:1},Act::Buy {vendor,item:potion,qty:1}],action:Action::Wait {minutes:10}});
    assert!(report.act_failures.is_empty(),"{report:?}");
    assert_eq!((world.items[sword.index()].owner.clone(),world.items[sword.index()].owners.clone(),world.players[1].inventory[&potion]),(ItemOwner::Player(B),vec![A,B],held+1));
    assert_eq!(world.players[1].wallet,purse-world.vendor_charge(B,price(fixture.weapon))-world.vendor_charge(B,price(potion)));
    assert_eq!(told(&world,"estate-bought"),[vec![B,A],vec![B,A]]);
    world.validate_invariants().unwrap();
    // What nobody bought is gone when the sale ends.
    let days=u32::from(world.content.household.estate_days);
    on_day(&mut world,7+days);
    assert_eq!(world.dwellings[LOFT.index()].sale.len(),2);
    on_day(&mut world,8+days);
    assert!(world.dwellings[LOFT.index()].sale.is_empty());
    assert_eq!(world.items[bed.index()].owner,ItemOwner::Destroyed);assert_eq!(world.ledger.items[potion.index()].losses[crate::ledger::Loss::Discarded as usize],1);assert_eq!(world.ledger.stocks[Stock::Metal.index()].losses[crate::ledger::Loss::Discarded as usize],5);assert!(world.ledger_holdings().estates_col>0);assert_eq!(world.ledger.money_sinks[crate::ledger::MoneySink::Lost as usize],0);
}

#[test]
fn a_dead_housemates_things_stay_with_the_household() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B] {fund(&mut world,id,1_000);world.rent(id,LOFT).unwrap();}
    world.add_stock(A,Stock::Metal,5, Some(crate::ledger::Source::Birth)).unwrap();
    world.stow(A,&Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:5}]}).unwrap();
    kill(&mut world,A);
    on_day(&mut world,7);
    assert_eq!((world.dwellings[LOFT.index()].tenants.clone(),world.dwellings[LOFT.index()].store.len()),(vec![B],1));
    assert!(told(&world,"estate-sale").is_empty()&&told(&world,"home-inherited").is_empty());
    world.take_stowed(B,&Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:5}]}).unwrap();
    assert!(world.dwellings[LOFT.index()].takings.is_empty(),"nobody is left to have been taken from");
    world.validate_invariants().unwrap();
}

#[test]
fn who_holds_a_place_is_learned_in_its_town_and_forgotten_when_it_stands_empty() {
    let fixture=fixture();let mut world=world(&fixture);
    let kind=world.content.runtime.fact(FactName::DwellingHolder).unwrap();
    let believed=|world:&World,id:PlayerId,dwelling:DwellingId|world.players[id.index()].beliefs.iter().find(|belief|belief.key==FactKey {kind,a:u32::from(dwelling.0),b:0}).map(|belief|belief.value);
    fund(&mut world,A,1_000);
    world.observe_facts(B);
    assert_eq!(believed(&world,B,LOFT),None,"an empty place is nothing to know");
    world.rent(A,LOFT).unwrap();
    world.players[2].body.location=world.content.dwellings[AWAY.index()].location;
    world.observe_facts(B);world.observe_facts(C);
    assert_eq!((believed(&world,B,LOFT),believed(&world,C,LOFT)),(Some(0),None),"someone in the town knows; someone elsewhere does not");
    world.move_out(A).unwrap();
    world.observe_facts(B);
    assert_eq!(believed(&world,B,LOFT),None);
}

#[test]
fn a_snapshot_keeps_a_household_whole() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B,C] {fund(&mut world,id,2_000);}
    befriend(&mut world,A,B);
    world.rent(A,LOFT).unwrap();world.rent(B,LOFT).unwrap();world.rent(C,DORMITORY).unwrap();
    let (sword,bed,lamp)=(world.create_item(fixture.weapon,A, crate::ledger::Source::Birth),world.create_item(fixture.bed,A, crate::ledger::Source::Birth),world.create_item(fixture.lamp,C, crate::ledger::Source::Birth));
    world.name_heir(A,Some(B)).unwrap();
    world.stow(A,&Bundle {goods:vec![Good::Item {item:sword}]}).unwrap();world.furnish(A,bed).unwrap();
    world.take_stowed(B,&Bundle {goods:vec![Good::Item {item:sword}]}).unwrap();
    world.stow(C,&Bundle {goods:vec![Good::Item {item:lamp}]}).unwrap();
    fund(&mut world,B,0);
    kill(&mut world,C);
    on_day(&mut world,7);
    let state=&world.dwellings;
    assert!(!state[LOFT.index()].takings.is_empty()&&!state[LOFT.index()].arrears.is_empty()&&!state[LOFT.index()].furnishings.is_empty()&&!state[DORMITORY.index()].sale.is_empty());
    let restored=World::restore(&fixture.content,&BattlePack::default(),&world.snapshot()).unwrap();
    assert_eq!((restored.hash(),&restored.dwellings),(world.hash(),&world.dwellings));
    restored.validate_invariants().unwrap();
}

#[test]
fn what_is_kept_is_measured_in_places() {
    let fixture=fixture();
    let rule=&fixture.content.household.places;
    let (stack,stock,parts)=(rule.stack,rule.stock,rule.parts);
    assert!(stack>1&&stock>1&&parts>1);
    let potion=ItemKindId(1);
    let each=[Good::Item {item:ItemId(0)},Good::Items {kind:potion,qty:1},Good::Items {kind:potion,qty:stack},Good::Graded {kind:fixture.loaf,grade:3,qty:stack+1},
        Good::Stock {stock:Stock::Metal,amount:stock},Good::Stock {stock:Stock::Metal,amount:stock+1},Good::Parts {part:Part::Haft,qty:parts},Good::Parts {part:Part::Haft,qty:parts+1},
        Good::Col {amount:500}];
    // The stack of ten is of a remedy, which goes three to a place.
    let remedies=fixture.content.item_places(potion,u32::from(stack));
    assert_eq!(each.iter().map(|good|places(&fixture.content,good)).collect::<Vec<_>>(),[1,1,remedies,2,1,2,1,2,0]);
    assert_eq!(places_of(&fixture.content,&each),10+remedies);
}

#[test]
fn a_store_holds_the_places_of_its_rung_and_a_chest_or_a_shelf_adds_to_them() {
    let fixture=fixture();let mut world=world(&fixture);
    for id in [A,B] {fund(&mut world,id,1_000);world.rent(id,LOFT).unwrap();}
    let rules=fixture.content.household.clone();
    let base=u32::from(rules.tenure(DwellingRung::LetRoom).unwrap().places);
    let adds=|kind:FurnishingKind,grade:u32|rules.storing.iter().find(|storing|storing.kind==kind).map(|storing|u32::from(storing.places)+u32::from(storing.per_grade)*(grade-1)).unwrap();
    assert!(base>0&&adds(FurnishingKind::Chest,1)>0&&adds(FurnishingKind::Shelf,1)>0&&adds(FurnishingKind::Chest,3)>adds(FurnishingKind::Chest,1));
    assert!(base<u32::from(rules.tenure(DwellingRung::Lease).unwrap().places)&&u32::from(rules.tenure(DwellingRung::Lease).unwrap().places)<u32::from(rules.tenure(DwellingRung::Deed).unwrap().places));
    // The household's store is one store: what one keeps there leaves less room for the other.
    let swords:Vec<ItemId>=(0..base).map(|_|world.create_item(fixture.weapon,B, crate::ledger::Source::Birth)).collect();
    world.stow(B,&Bundle {goods:swords.iter().map(|sword|Good::Item {item:*sword}).collect()}).unwrap();
    let home=world.observe(A).me.home.unwrap();
    assert_eq!((u32::from(home.places),u32::from(home.places_used)),(base,base));
    // A full store takes nothing more, and says so.
    let (last,keeper)=(world.create_item(fixture.weapon,A, crate::ledger::Source::Birth),A);
    let report=world.apply(keeper,Turn {acts:vec![Act::Stow {goods:Bundle {goods:vec![Good::Item {item:last}]}}],action:Action::Wait {minutes:10}});
    assert_eq!(report.act_failures,[(0,Failure::NoRoom)]);
    assert_eq!((world.items[last.index()].owner.clone(),world.dwellings[LOFT.index()].stows_refused,world.dwellings[LOFT.index()].store.len()),(ItemOwner::Player(A),1,swords.len()));
    // A chest stood in the place gives the store its places, at the cost of a slot.
    let chest=world.create_item(fixture.chest,A, crate::ledger::Source::Birth);
    world.furnish(A,chest).unwrap();
    assert_eq!((world.store_places(LOFT),world.home_comfort(A),world.dwellings[LOFT.index()].storage_added),(base+adds(FurnishingKind::Chest,1),3,1));
    let more=world.create_item(fixture.weapon,B, crate::ledger::Source::Birth);
    world.stow(B,&Bundle {goods:vec![Good::Item {item:more}]}).unwrap();
    // It cannot be taken down while the store needs it, by taking or by leaving.
    assert_eq!(world.take_stowed(A,&Bundle {goods:vec![Good::Item {item:chest}]}),Err(Failure::NoRoom));
    assert!(world.dwellings[LOFT.index()].furnishings.contains(&chest));
    let mut left=world.clone();
    left.move_out(A).unwrap();
    assert_eq!((left.dwellings[LOFT.index()].furnishings.clone(),left.items[chest.index()].owner.clone()),(vec![chest],ItemOwner::Dwelling(LOFT)),"the chest stays with what the other keeps in it");
    left.validate_invariants().unwrap();
    world.take_stowed(B,&Bundle {goods:vec![Good::Item {item:more}]}).unwrap();
    world.take_stowed(A,&Bundle {goods:vec![Good::Item {item:chest}]}).unwrap();
    assert_eq!((world.store_places(LOFT),world.items[chest.index()].owner.clone()),(base,ItemOwner::Player(A)));
    // A better-made one keeps more, and a shelf keeps some.
    world.items[chest.index()].grade=3;
    let shelf=world.create_item(fixture.shelf,A, crate::ledger::Source::Birth);
    world.furnish(A,chest).unwrap();world.furnish(A,shelf).unwrap();
    assert_eq!(world.store_places(LOFT),base+adds(FurnishingKind::Chest,3)+adds(FurnishingKind::Shelf,1));
    world.validate_invariants().unwrap();
    let counts=world.home_counts();
    assert_eq!((counts.places,counts.places_used,counts.stores_enlarged,counts.stows_refused),(world.store_places(LOFT),base,1,1));
}

#[test]
fn a_larder_keeps_food_without_the_store_being_touched() {
    let fixture=fixture();let mut world=world(&fixture);
    fund(&mut world,A,6_000);fund(&mut world,B,1_000);
    world.rent(A,FARM).unwrap();world.rent(B,LOFT).unwrap();
    let rules=&fixture.content.household;
    let larder=u32::from(rules.keeps.iter().find(|keeps|keeps.feature==DwellingFeature::Larder).unwrap().places);
    let stack=rules.places.stack;
    assert!(larder>0);
    // Each grade of loaf is a stack of its own: a larder's worth of them takes none of the store's places.
    for id in [A,B] {for grade in 1..=2u8 {world.add_graded(id,fixture.loaf,grade,stack, Some(crate::ledger::Source::Birth)).unwrap();}}
    let loaves=|grade:u8|Bundle {goods:vec![Good::Graded {kind:fixture.loaf,grade,qty:stack}]};
    world.stow(A,&loaves(1)).unwrap();world.stow(B,&loaves(1)).unwrap();
    assert_eq!((world.store_used(FARM),world.store_used(LOFT)),(0,1),"the same loaves take a place where there is no larder");
    world.stow(A,&loaves(2)).unwrap();
    assert_eq!(world.store_used(FARM),2u32.saturating_sub(larder));
    // Anything else takes its place as it would anywhere.
    let sword=world.create_item(fixture.weapon,A, crate::ledger::Source::Birth);
    world.stow(A,&Bundle {goods:vec![Good::Item {item:sword}]}).unwrap();
    assert_eq!(world.store_used(FARM),2u32.saturating_sub(larder)+1);
    world.validate_invariants().unwrap();
}
