//! How a person with and without a home decides.

use a2_base::Permille;
use a2_content::{BedDef, DwellingRung, FurnishingDef, FurnishingKind, HouseholdDef, ItemKindDef, ItemRarity, PlacesDef, StoringDef, TenureDef};
use a2_protocol::{BedQuote, InnQuote, CommitmentState, CommitmentStatus, EstateQuote, InventoryEntry, Lot, ObligationDuty, ObligationState, ObligationStatus, Observation, PerceivedPlayer, RelationshipStatus, SkillStatus, TraitStatus};
use crate::agent::fixtures::{pack, subjective, view};
use super::*;

const DORMITORY:DwellingId=DwellingId(0);
const GARRET:DwellingId=DwellingId(1);
const FORGE:DwellingId=DwellingId(2);
const LOFT:DwellingId=DwellingId(3);
const FRIEND:PlayerId=PlayerId(7);
const SWORD:ItemKindId=ItemKindId(0);
const CHEST:ItemKindId=ItemKindId(1);
const LAMP:ItemKindId=ItemKindId(2);

/// A pack whose one town has a nearly free dormitory, a cheap room to oneself, a forge
/// let whole and a comfortable loft, under rules of the tests' own.
fn content()->Content {
    let mut content=pack();
    let place=|raw:u16,name:&str,rung,rent:u32,beds,comfort,features:&[DwellingFeature],furnish_slots|DwellingDef {id:DwellingId(raw),name:name.into(),location:LocationId(0),rung,rent_weekly:Some(rent),price:None,beds,comfort,features:features.to_vec(),furnish_slots,describe:String::new(),drawback:String::new()};
    content.dwellings=vec![place(0,"Dormitory",DwellingRung::LetRoom,30,6,1,&[],1),place(1,"Garret",DwellingRung::LetRoom,150,1,1,&[],1),place(2,"Forge",DwellingRung::Lease,600,2,2,&[DwellingFeature::Forge],2),place(3,"Loft",DwellingRung::LetRoom,420,2,3,&[DwellingFeature::Bath],2)];
    for (raw,name,kind) in [(0,"Sword",ItemKind::Weapon),(1,"Chest",ItemKind::Furnishing),(2,"Lamp",ItemKind::Furnishing)] {
        content.items.push(ItemKindDef {id:ItemKindId(raw),name:name.into(),kind,rarity:ItemRarity::Common,attack:10,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:100,sell_price:25,weapon_type:None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso)});
    }
    content.furnishings=vec![FurnishingDef {item:CHEST,kind:FurnishingKind::Chest,comfort:0},FurnishingDef {item:LAMP,kind:FurnishingKind::Lamp,comfort:1}];
    let tenure=|rung,dues,entry,places|TenureDef {rung,comfort_cap:5,dues,entry,places};
    content.household=HouseholdDef {
        beds:[(Lodging::Rough,0,0),(Lodging::Bunk,2,1000),(Lodging::Room,4,3000)].into_iter().map(|(bed,comfort,price)|BedDef {bed,comfort,price,rest:1000,leaves:None}).collect(),
        tenures:vec![tenure(DwellingRung::LetRoom,Dues::Each,Entry::Open,2),tenure(DwellingRung::Lease,Dues::Shared,Entry::Invited,4),tenure(DwellingRung::Deed,Dues::Once,Entry::Invited,8)],
        places:PlacesDef {stack:10,stock:20,parts:5,remedy:0},storing:vec![StoringDef {kind:FurnishingKind::Chest,places:4,per_grade:1}],
        reserve_weeks:3,room_nights:30,bedtime_fatigue:400,leave_after_nights:10,heir_affinity:400,evict_after:2,..HouseholdDef::default()
    };
    content
}
/// Someone standing in the town with `col`, a bunk there paid for tonight, seeing every
/// place free at its own rent.
fn townsperson(content:&Content,col:u32)->Observation {
    let mut actor=view();
    actor.me.col=col;
    actor.here.inn=Some(InnQuote {fee:0,minutes:300});
    actor.here.life.housing.beds=vec![BedQuote {bed:Lodging::Rough,fee:0,comfort:0},BedQuote {bed:Lodging::Bunk,fee:0,comfort:2},BedQuote {bed:Lodging::Room,fee:30,comfort:4}];
    actor.here.life.housing.dwellings=content.dwellings.iter().map(|def|{let rent=def.rent_weekly.unwrap();DwellingQuote {dwelling:def.id,tenants:Vec::new(),vacant:def.beds,open:true,due:rent,weekly:rent,left:Vec::new()}}).collect();
    actor
}
fn at_home(content:&Content,dwelling:DwellingId,col:u32)->Observation {
    let mut actor=townsperson(content,col);
    let def=&content.dwellings[dwelling.index()];
    let quote=&mut actor.here.life.housing.dwellings[dwelling.index()];
    quote.tenants=vec![actor.me.id];quote.vacant-=1;quote.open=false;
    actor.me.home=Some(HomeStatus {dwelling,housemates:Vec::new(),paid_through_day:6,share:def.rent_weekly.unwrap(),missed:0,owed:0,nights_away:0,comfort:def.comfort,furnishings:Vec::new(),store:Vec::new(),places:2,places_used:0});
    actor
}
fn offered(actor:&Observation,content:&Content)->Vec<Candidate> {
    let mut content=content.clone();
    candidates(&Deliberation::new(&subjective(actor,&mut content),&content),&content)
}
fn acts(actor:&Observation,content:&Content)->Vec<Vec<Act>> {offered(actor,content).into_iter().map(|candidate|candidate.acts).collect()}
fn befriend(actor:&mut Observation,player:PlayerId,affinity:i16) {actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player,affinity,trust:0,respect:0,familiarity:Permille::ONE,friend:true,memories:Vec::new(),seen:None,dead:false,occupation:None});}
fn unique(item:u32,kind:ItemKindId)->InventoryEntry {InventoryEntry {item:Some(ItemId(item)),kind,qty:1,plus:0,durability:100,grade:0}}
fn set_trait(actor:&mut Observation,kind:u16,value:i32) {
    actor.mind.traits.retain(|held|held.kind!=TraitId(kind));actor.mind.traits.push(TraitStatus {kind:TraitId(kind),value:Permille::new(value)});actor.mind.traits.sort_by_key(|held|held.kind);
}

#[test]
fn a_bed_away_from_home_is_the_best_the_purse_can_keep_up() {
    let mut content=content();
    let mut actor=townsperson(&content,5);
    actor.here.life.housing.beds[1].fee=10;
    let chosen=|actor:&Observation,content:&mut Content|{let seen=subjective(actor,content);lodging(&Deliberation::new(&seen,content),content)};
    assert_eq!(chosen(&actor,&mut content),Lodging::Rough,"no bunk for someone who cannot pay for one");
    actor.me.col=10;
    assert_eq!(chosen(&actor,&mut content),Lodging::Bunk);
    actor.me.col=899;
    assert_eq!(chosen(&actor,&mut content),Lodging::Bunk);
    actor.me.col=900;
    assert_eq!(chosen(&actor,&mut content),Lodging::Room,"a room once the purse covers the pack's count of nights in one");
    // Away from any inn the choice stands as it was.
    actor.here.life.housing.beds.clear();actor.me.policy.lodging=Lodging::Room;actor.me.col=0;
    assert_eq!(chosen(&actor,&mut content),Lodging::Room);
}

#[test]
fn packed_home_preferences_change_the_selected_dwelling() {
    let mut content=content();
    let mut actor=townsperson(&content,1_800);set_trait(&mut actor,0,800);
    actor.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::new(300)});
    assert_eq!(acts(&actor,&content),[vec![Act::Rent {dwelling:FORGE}]]);
    content.agent_scoring.home_trade_weight=0;
    assert_eq!(acts(&actor,&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
    actor.me.skills.clear();set_trait(&mut actor,0,300);
    assert_eq!(acts(&actor,&content),[vec![Act::Rent {dwelling:GARRET}]]);
    content.agent_scoring.home_quiet_weight=0;
    assert_eq!(acts(&actor,&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
    set_trait(&mut actor,0,800);befriend(&mut actor,FRIEND,500);
    actor.here.life.housing.dwellings[LOFT.index()].tenants=vec![FRIEND];
    assert_eq!(acts(&actor,&content),[vec![Act::Rent {dwelling:LOFT}]]);
    content.agent_scoring.home_company_weight=0;
    assert_eq!(acts(&actor,&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
}

#[test]
fn the_door_taken_is_the_cheapest_the_purse_covers_that_suits_who_the_person_is() {
    let content=content();
    // Three weeks of a place are wanted before it is taken: with next to nothing, the dormitory.
    assert!(acts(&townsperson(&content,89),&content).is_empty());
    assert_eq!(acts(&townsperson(&content,90),&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
    // The timid take a room to themselves once they can afford one; the bold stay with the cheapest.
    let mut timid=townsperson(&content,450);set_trait(&mut timid,0,300);
    let mut bold=townsperson(&content,450);set_trait(&mut bold,0,800);
    assert_eq!((acts(&timid,&content),acts(&bold,&content)),(vec![vec![Act::Rent {dwelling:GARRET}]],vec![vec![Act::Rent {dwelling:DORMITORY}]]));
    // A smith wants a forge of their own, when they can cover it.
    let mut smith=townsperson(&content,1_800);set_trait(&mut smith,0,800);
    smith.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::new(300)});
    assert_eq!(acts(&smith,&content),[vec![Act::Rent {dwelling:FORGE}]]);
    smith.me.col=1_799;
    assert_eq!(acts(&smith,&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
    // With a friend standing by who has nowhere, a house is reckoned as shared from its second week.
    befriend(&mut smith,FRIEND,300);
    smith.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player:FRIEND,level:1,weapon:None,missing_parts:Vec::new(),party:None,raid:None});
    smith.me.col=1_200;
    assert_eq!(acts(&smith,&content),[vec![Act::Rent {dwelling:FORGE}]]);
    smith.me.col=1_199;
    assert_eq!(acts(&smith,&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
    smith.me.col=1_260;smith.here.life.housing.dwellings[LOFT.index()].tenants=vec![FRIEND];
    assert_eq!(acts(&smith,&content),[vec![Act::Rent {dwelling:LOFT}]],"a friend with a place of their own is not counted on, and their roof is one to share");
    // A friend's roof is preferred to a stranger's.
    let mut friendly=townsperson(&content,2_000);set_trait(&mut friendly,0,800);befriend(&mut friendly,FRIEND,500);
    friendly.here.life.housing.dwellings[LOFT.index()].tenants=vec![FRIEND];
    assert_eq!(acts(&friendly,&content),[vec![Act::Rent {dwelling:LOFT}]]);
    // A place that is not open to them is not a door.
    let mut shut=friendly.clone();
    for quote in &mut shut.here.life.housing.dwellings {quote.open=false;}
    assert!(acts(&shut,&content).is_empty());
    // Nor is one in a town where they have no bed paid for tonight.
    friendly.here.inn=Some(InnQuote {fee:10,minutes:720});friendly.here.life.housing.beds[1].fee=10;
    assert!(acts(&friendly,&content).is_empty());
}

#[test]
fn rent_is_never_taken_from_col_a_commitment_needs() {
    let content=content();
    let mut actor=townsperson(&content,100);
    assert_eq!(acts(&actor,&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
    actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(3),recipient:actor.me.id,proposal:Proposal::Friend,state:CommitmentState::Accepted,window:None,location:None,offered_items:Vec::new(),
        obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:20}]}},state:ObligationState::Pending}]});
    assert!(acts(&actor,&content).is_empty(),"what is promised is not there to pay rent with");
}

#[test]
fn someone_at_home_goes_to_bed_there_and_names_the_friend_they_like_best() {
    let content=content();
    let mut actor=at_home(&content,LOFT,2_000);
    assert!(offered(&actor,&content).is_empty(),"rested, housed and alone, a home asks nothing");
    // An heir is a friend liked well enough, the best liked of them, and is named once.
    befriend(&mut actor,PlayerId(5),399);
    assert!(acts(&actor,&content).is_empty());
    befriend(&mut actor,FRIEND,600);befriend(&mut actor,PlayerId(9),450);
    assert_eq!(acts(&actor,&content),[vec![Act::NameHeir {heir:Some(FRIEND)}]]);
    actor.me.heir=Some(FRIEND);
    assert!(acts(&actor,&content).is_empty());
    // Someone with no home has nothing to leave.
    let mut homeless=townsperson(&content,0);befriend(&mut homeless,FRIEND,600);
    assert!(acts(&homeless,&content).is_empty());
}

/// The same town under the rules a shipped pack has: a bunk costs ten and a room thirty,
/// bread is four on a shelf, an ordinary person needs a comfort of three and sleeps badly
/// two short of it, three days of two meals and a bunk are kept back, and the night runs
/// from eleven to six. The garret here is as good a night as a bunk.
fn shaped()->Content {
    let mut content=content();
    content.locations[0].inn_price=10;
    content.tuning.fatigue_penalty_at=700;
    content.household.comfort_need=3;content.household.badly_short=2;
    content.dwellings[GARRET.index()].comfort=2;
    content.items.push(ItemKindDef {id:BREAD,name:"Bread".into(),kind:ItemKind::Food,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:4,sell_price:1,weapon_type:None, armor_slot: None});
    content.leisure.day=a2_content::DayDef {wake:360,night_from:1380,late_per_level:0,night_urge:3000,work_urge:0,keep_days:3,meals_a_day:2};
    content
}
const BREAD:ItemKindId=ItemKindId(3);
/// Someone in that town who sees its bread on a shelf, at ten in the morning.
fn shopper(content:&Content,col:u32)->Observation {
    let mut actor=townsperson(content,col);
    actor.here.vendors=vec![a2_protocol::VendorStatus {vendor:VendorId(0),stock:vec![a2_protocol::VendorStock {kind:BREAD,buy_price:4,sell_price:1}],buyback:Vec::new(),services:Vec::new()}];
    actor.time.minute_of_day=600;
    actor
}

#[test]
fn food_comes_before_a_bed_and_nobody_takes_a_door_they_would_sleep_worse_behind_unless_they_are_hard_up() {
    let mut content=shaped();
    let chosen=|actor:&Observation,content:&mut Content|{let seen=subjective(actor,content);lodging(&Deliberation::new(&seen,content),content)};
    // A bunk is ten and a day's bread eight.
    let unpaid=|col:u32|{let mut actor=shopper(&content,col);actor.here.life.housing.beds[1].fee=10;actor};
    assert_eq!((chosen(&unpaid(17),&mut content.clone()),chosen(&unpaid(18),&mut content.clone())),(Lodging::Rough,Lodging::Bunk),"a bunk that would leave nothing to eat on is not taken");
    // The dormitory is a bad night to most people and a bunk is not: someone who can keep up a bunk stays in it.
    assert!(acts(&shopper(&content,300),&content).is_empty());
    // Hard up (under three days of bunk and bread, fifty-four), a door cheaper by the week than the bunks is taken once its week and a day's bread are covered.
    assert_eq!((acts(&shopper(&content,37),&content),acts(&shopper(&content,38),&content),acts(&shopper(&content,53),&content),acts(&shopper(&content,54),&content)),
        (Vec::new(),vec![vec![Act::Rent {dwelling:DORMITORY}]],vec![vec![Act::Rent {dwelling:DORMITORY}]],Vec::new()));
    // A door dearer than a week of bunks (seventy) wants the rest of three weeks of the difference in hand: the garret, 150 + 8 + 2 x 80.
    let mut bold=shopper(&content,317);set_trait(&mut bold,0,800);
    assert!(acts(&bold,&content).is_empty());
    bold.me.col=318;
    assert_eq!(acts(&bold,&content),[vec![Act::Rent {dwelling:GARRET}]]);
    // Someone who would lie down out of doors tonight looks for a door too, and any door is better than the ground.
    let mut out=shopper(&content,45);
    out.here.inn=Some(InnQuote {fee:40,minutes:720});
    out.here.life.housing.beds[1].fee=40;
    assert_eq!((chosen(&out,&mut content),acts(&out,&content)),(Lodging::Rough,vec![vec![Act::Rent {dwelling:DORMITORY}]]));
    // Someone who travels light sleeps as well in the dormitory as in a bunk, and takes the cheaper.
    let mut light=shopper(&content,400);
    content.traits.push(a2_content::TraitDef {family:a2_content::TraitFamily::Gift,levels:vec!["Travels light".into();2],modifiers:vec![a2_content::stats::ModifierDef {stat:Stat::ComfortNeed,kind:a2_content::stats::ModifierKind::Flat,amount:-1,per_level:true}],..a2_content::TraitDef::axis(TraitId(u16::try_from(content.traits.len()).unwrap()),"travels-light")});
    light.me.sheet.traits.push(a2_protocol::SheetTrait {kind:content.traits.last().unwrap().id,level:2});
    assert_eq!(acts(&light,&content),[vec![Act::Rent {dwelling:DORMITORY}]]);
}

#[test]
fn people_sleep_at_night_in_the_bed_their_purse_allows_and_the_tired_go_to_bed_at_home_by_day() {
    let content=shaped();
    let bed=|score:i32,hours:u8|vec![Candidate {score,acts:Vec::new(),action:Some(Action::Rest {hours})}];
    // By day a home is where the tired go to bed, by as much as they are tired.
    let mut housed=at_home(&content,LOFT,2_000);
    housed.time.minute_of_day=600;housed.me.fatigue=399;
    assert!(offered(&housed,&content).is_empty());
    housed.me.fatigue=400;
    assert_eq!(offered(&housed,&content),bed(3000*400/700,6));
    // Nobody pays an inn for that by day.
    let mut lodger=shopper(&content,300);
    lodger.me.fatigue=400;
    assert!(offered(&lodger,&content).is_empty());
    // At night everyone sleeps till morning: six hours at a time, and what is left of the night after.
    lodger.time.minute_of_day=1380;lodger.me.fatigue=0;
    assert_eq!(offered(&lodger,&content),bed(3000,6));
    lodger.time.minute_of_day=300;lodger.me.fatigue=350;
    assert_eq!(offered(&lodger,&content),bed(3000+1500,1));
    // What they meant to do is weighed against it: a plan that matters more goes on until they tire.
    let busy=|actor:&mut Observation,utility:i32|actor.mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:[a2_protocol::BoundStep::Action(Action::Explore)].into(),last_step_at:a2_base::SimTime::ZERO,assumptions:[].into(),utility,started:a2_base::SimTime::ZERO,protected_until:a2_base::SimTime::ZERO,failures:0,reasons:[].into()});
    busy(&mut lodger,4501);
    assert!(offered(&lodger,&content).is_empty());
    busy(&mut lodger,4500);
    assert_eq!(offered(&lodger,&content),bed(4500,1));
    // Someone who cannot pay for a bunk lies down out of doors and is not turned away; someone following another sleeps when they do.
    let mut poor=shopper(&content,5);
    poor.here.life.housing.beds[1].fee=10;
    poor.time.minute_of_day=1400;
    assert_eq!(offered(&poor,&content),bed(3000,6));
    poor.me.party=Some(a2_protocol::PartyStatus {id:PartyId(0),suspended:false,leader:PlayerId(4),members:vec![poor.me.id,PlayerId(4)],next_action:None});
    assert!(offered(&poor,&content).is_empty());
    // Out in the fields at night, the way to bed is the way to town.
    let mut afield=shopper(&content,500);
    afield.time.minute_of_day=1400;afield.me.location=LocationId(1);afield.here.location=LocationId(1);afield.map.places=vec![LocationId(0),LocationId(1)];
    afield.here.routes=vec![a2_protocol::RouteStatus {fee:0,to:LocationId(0),minutes:20}];afield.here.life.housing=Default::default();afield.here.inn=None;
    assert_eq!(offered(&afield,&content),[Candidate {score:3000,acts:Vec::new(),action:Some(Action::Travel {to:LocationId(0)})}]);
}

#[test]
fn only_a_bed_refused_keeps_a_person_up_and_any_other_failure_does_not() {
    let content=shaped();
    let mut lodger=shopper(&content,300);
    lodger.time.minute_of_day=1380;
    let bed=vec![Candidate {score:3000,acts:Vec::new(),action:Some(Action::Rest {hours:6})}];
    // An answer that came too late, an offer to someone gone, a purchase short of its makings: none of it is the bed's.
    for failure in [Failure::TargetUnavailable,Failure::MissingItems,Failure::NoRoom,Failure::InvalidParams] {
        lodger.failures=vec![failure.clone()];
        assert_eq!(offered(&lodger,&content),bed,"{failure:?}");
    }
    // A bed that could not be paid for, or was not to be had here, is not asked for again at once.
    for failure in [Failure::InsufficientCol,Failure::NotAllowedHere] {
        lodger.failures=vec![Failure::MissingItems,failure.clone()];
        assert!(offered(&lodger,&content).is_empty(),"{failure:?}");
    }
}

#[test]
fn a_close_friend_believed_dead_is_gone_to_where_they_lived() {
    let mut content=content();
    content.tuning.obligation_base=1500;
    let fact=|name:&str,args|a2_content::FactKindDef {id:FactKindId(0),name:name.into(),args,value:a2_content::FactType::Player,secrecy:Permille::ZERO,news:Permille::ZERO,decay_per_day:0,floor:0,cap:8,price:0,lie_allowed:false,truth:None,track:false};
    let holder=FactKindId(u16::try_from(content.facts.len()).unwrap());
    content.facts.push(a2_content::FactKindDef {id:holder,..fact("dwelling-holder",vec![a2_content::FactType::Dwelling])});
    content.dwellings[GARRET.index()].location=LocationId(1);
    let held=|kind,a:u32,value|a2_protocol::BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact:a2_protocol::FactRef {kind,a,b:0},value,confidence:Permille::ONE,source:a2_protocol::BeliefSource::Observed,learned:a2_base::SimTime::ZERO,last_confirmed:a2_base::SimTime::ZERO,hops:0};
    let mut actor=townsperson(&content,100);
    actor.time.minute_of_day=600;
    actor.here.routes=vec![a2_protocol::RouteStatus {fee:0,to:LocationId(1),minutes:20}];actor.map.places=vec![LocationId(0),LocationId(1)];
    befriend(&mut actor,FRIEND,500);
    actor.beliefs.push(held(holder,u32::from(GARRET.0),i32::try_from(FRIEND.0).unwrap()));
    let timed=|actor:&Observation|offered(actor,&content).into_iter().filter(|candidate|candidate.action.is_some()).collect::<Vec<_>>();
    assert!(timed(&actor).is_empty(),"a living friend's place is their own business");
    actor.relationships[0].dead=true;
    assert_eq!(timed(&actor),[Candidate {score:1500,acts:Vec::new(),action:Some(Action::Travel {to:LocationId(1)})}]);
    // Not for an acquaintance, and not when something matters more.
    let mut distant=actor.clone();
    distant.relationships[0].affinity=399;
    assert!(timed(&distant).is_empty());
    actor.mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:[a2_protocol::BoundStep::Action(Action::Explore)].into(),last_step_at:a2_base::SimTime::ZERO,assumptions:[].into(),utility:1501,started:a2_base::SimTime::ZERO,protected_until:a2_base::SimTime::ZERO,failures:0,reasons:[].into()});
    assert!(timed(&actor).is_empty());
}

#[test]
fn a_home_is_left_when_it_cannot_be_kept_or_is_no_longer_come_back_to() {
    let content=content();
    // Behind, and unable to pay what is owed with the week to come: out, and into something cheaper if there is one.
    let mut behind=at_home(&content,LOFT,500);
    {let home=behind.me.home.as_mut().unwrap();home.missed=1;home.owed=420;}
    behind.time.day=5;
    assert!(acts(&behind,&content).is_empty(),"the week of grace is for finding the col");
    behind.time.day=6;
    assert_eq!(acts(&behind,&content),[vec![Act::MoveOut,Act::Rent {dwelling:DORMITORY}]]);
    behind.me.col=840;
    assert!(!acts(&behind,&content).iter().any(|acts|acts.contains(&Act::MoveOut)),"someone who can catch up stays");
    // A home not slept in for the pack's count of nights is given up from wherever they are.
    let mut gone=at_home(&content,GARRET,200);set_trait(&mut gone,0,800);
    gone.me.home.as_mut().unwrap().nights_away=9;
    assert!(!acts(&gone,&content).iter().any(|acts|acts.contains(&Act::MoveOut)));
    gone.me.home.as_mut().unwrap().nights_away=10;
    gone.me.location=LocationId(1);gone.here.life.housing=Default::default();
    assert_eq!(acts(&gone,&content),[vec![Act::MoveOut]]);
    // Better is taken when it can be afforded: the same suit and more comfort, or a better suit.
    let mut rising=at_home(&content,DORMITORY,1_679);set_trait(&mut rising,0,800);
    assert!(acts(&rising,&content).is_empty());
    rising.me.col=1_680;
    assert_eq!(acts(&rising,&content),[vec![Act::MoveOut,Act::Rent {dwelling:LOFT}]]);
}

#[test]
fn a_friend_is_asked_into_a_place_held_by_invitation_when_a_week_begins() {
    let content=content();
    let mut actor=at_home(&content,FORGE,5_000);
    actor.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::new(300)});
    befriend(&mut actor,FRIEND,300);
    actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player:FRIEND,level:1,weapon:None,missing_parts:Vec::new(),party:None,raid:None});
    let ask=vec![Act::Propose {to:FRIEND,proposal:Proposal::Tenancy {dwelling:FORGE},via:None}];
    actor.time.day=0;
    assert_eq!(acts(&actor,&content),std::slice::from_ref(&ask));
    // Not again before the next week, not someone who has a place in town, and not into a place anyone may take a bed of.
    actor.time.day=3;
    assert!(acts(&actor,&content).is_empty());
    actor.time.day=7;actor.me.home.as_mut().unwrap().paid_through_day=13;
    assert_eq!(acts(&actor,&content),[ask]);
    actor.here.life.housing.dwellings[LOFT.index()].tenants=vec![FRIEND];
    assert!(acts(&actor,&content).is_empty());
    let mut open=at_home(&content,LOFT,5_000);
    befriend(&mut open,FRIEND,300);open.time.day=0;
    open.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20, asked_turnback:false,nerve_band:0,group:None, hurt: Default::default(), player:FRIEND,level:1,weapon:None,missing_parts:Vec::new(),party:None,raid:None});
    assert!(acts(&open,&content).is_empty());
}

#[test]
fn an_invitation_is_worth_company_to_someone_who_could_keep_up_their_share() {
    let mut content=content();
    let worth=|actor:&Observation,content:&mut Content,dwelling|tenancy_value(&subjective(actor,content),content,dwelling);
    let mut actor=townsperson(&content,899);set_trait(&mut actor,1,700);
    let refused=-i32::from(content.tuning.proposal_threshold)-1000;
    let quotes=std::mem::take(&mut actor.here.life.housing.dwellings);
    assert_eq!(worth(&actor,&mut content,FORGE),refused,"asked from afar, half the rent for three weeks is more than they have");
    actor.me.col=900;
    assert_eq!(worth(&actor,&mut content,FORGE),700);
    // Where the place is, what they would owe is what they are quoted.
    actor.here.life.housing.dwellings=quotes;actor.here.life.housing.dwellings[FORGE.index()].weekly=200;actor.me.col=600;
    assert_eq!(worth(&actor,&mut content,FORGE),700);
    actor.me.col=599;
    assert_eq!(worth(&actor,&mut content,FORGE),refused);
    // Someone who already lives somewhere as good for no more is not drawn.
    let mut housed=at_home(&content,LOFT,5_000);set_trait(&mut housed,1,700);
    assert_eq!(worth(&housed,&mut content,FORGE),refused,"the loft is the more comfortable, and no dearer");
    let mut cramped=at_home(&content,DORMITORY,5_000);set_trait(&mut cramped,1,700);
    assert_eq!(worth(&cramped,&mut content,FORGE),700);
}

#[test]
fn a_spouse_is_invited_home_without_an_ordinary_friendship_memory() {
    let content=content();
    let mut actor=at_home(&content,FORGE,600);
    actor.me.romance.marriage=Some(a2_protocol::MarriageStatus {exclusive:true,id:a2_base::ids::MarriageId(0),first_spouse:actor.me.id,second_spouse:FRIEND,began:a2_base::SimTime::ZERO,ended:None});
        actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:Some(actor.me.id),gender:a2_base::Gender::Woman,age:20,asked_turnback:false,nerve_band:0,group:None,hurt:Default::default(),player:FRIEND,level:1,weapon:None,missing_parts:Vec::new(),party:None,raid:None});
    assert!(actor.relationships.is_empty());
    assert!(acts(&actor,&content).contains(&vec![Act::Propose {to:FRIEND,proposal:Proposal::Tenancy {dwelling:FORGE},via:None}]));
    actor.me.romance.marriage=None;
    assert!(!acts(&actor,&content).iter().flatten().any(|act|matches!(act,Act::Propose {proposal:Proposal::Tenancy {..},..})));
}

#[test]
fn spare_gear_is_kept_at_home_as_far_as_the_store_has_places_and_a_chest_is_wanted_when_it_has_none() {
    let content=content();
    let mut actor=at_home(&content,LOFT,2_000);
    actor.me.weapon=Some(a2_protocol::EquipmentStatus {item:ItemId(1),kind:SWORD,plus:0,durability:100,grade:0});
    actor.me.inventory=vec![unique(1,SWORD),unique(2,SWORD),unique(3,SWORD),unique(4,SWORD),unique(5,SWORD)];
    // One weapon to fall back on stays with them; the rest go into the store, as many as it has places for.
    assert_eq!(acts(&actor,&content),[vec![Act::Stow {goods:Bundle {goods:vec![Good::Item {item:ItemId(3)},Good::Item {item:ItemId(4)}]}}]]);
    {let home=actor.me.home.as_mut().unwrap();home.places_used=2;home.store=vec![Lot {by:PlayerId(0),good:Good::Item {item:ItemId(3)}},Lot {by:PlayerId(0),good:Good::Item {item:ItemId(4)}}];}
    actor.me.inventory=vec![unique(1,SWORD),unique(2,SWORD),unique(5,SWORD)];
    let mut content_view=content.clone();
    assert!(wants_storage(&subjective(&actor,&mut content_view),&content_view));
    assert!(acts(&actor,&content).is_empty(),"a full store is not stowed into");
    // Nothing is put away while something better than what is worn waits to be put on.
    let mut unsettled=at_home(&content,LOFT,2_000);
    unsettled.me.inventory=vec![unique(1,SWORD),unique(2,SWORD)];
    assert!(acts(&unsettled,&content).is_empty());
    // A chest from a cleared home is bought when the purse still covers the weeks of rent a home is taken on.
    let lot=|kind,item,price|EstateQuote {vendor:VendorId(0),kind,item:Some(ItemId(item)),qty:1,price};
    actor.here.life.housing.estate=vec![lot(LAMP,20,5),lot(CHEST,21,300),lot(CHEST,22,200)];
    assert_eq!(acts(&actor,&content),[vec![Act::Buy {vendor:VendorId(0),item:CHEST,qty:1}]]);
    actor.me.col=3*420+199;
    assert!(acts(&actor,&content).is_empty());
    // One they hold is stood in a free slot before a lamp is, and then there is room again.
    actor.me.inventory.extend([unique(8,LAMP),unique(9,CHEST)]);
    assert_eq!(acts(&actor,&content),[vec![Act::Furnish {item:ItemId(9)}]]);
    actor.me.home.as_mut().unwrap().places_used=0;
    assert_eq!(acts(&actor,&content)[0],[Act::Furnish {item:ItemId(8)}],"with room to spare, whatever they hold is stood");
    // With every slot taken there is nothing a chest could stand in.
    {let home=actor.me.home.as_mut().unwrap();home.places_used=2;home.furnishings=vec![ItemId(30),ItemId(31)];}
    assert!(!wants_storage(&subjective(&actor,&mut content_view),&content_view));
}

#[test]
fn a_weapon_kept_at_home_is_fetched_when_the_one_carried_is_gone() {
    let content=content();
    let mut actor=at_home(&content,LOFT,2_000);
    actor.me.home.as_mut().unwrap().store=vec![Lot {by:PlayerId(4),good:Good::Item {item:ItemId(3)}},Lot {by:actor.me.id,good:Good::Item {item:ItemId(4)}}];
    assert_eq!(acts(&actor,&content),[vec![Act::Take {goods:Bundle {goods:vec![Good::Item {item:ItemId(4)}]}}]],"their own, not a housemate's");
    actor.me.weapon=Some(a2_protocol::EquipmentStatus {item:ItemId(1),kind:SWORD,plus:0,durability:100,grade:0});
    actor.me.inventory=vec![unique(1,SWORD)];
    assert!(acts(&actor,&content).is_empty());
    // What a dead friend left in a place they do not live in is fetched when they stand in its town.
    let mut heir=townsperson(&content,0);
    heir.here.life.housing.dwellings[GARRET.index()].left=vec![Good::Item {item:ItemId(40)},Good::Stock {stock:a2_base::Stock::Metal,amount:3}];
    assert_eq!(acts(&heir,&content),[vec![Act::Take {goods:Bundle {goods:vec![Good::Item {item:ItemId(40)}]}}]]);
}

#[test]
fn housing_diagnostics_count_the_actual_reserve_and_suitability_vetoes() {
    use crate::instrumentation::{DecisionTallies,Tallies,Stage,Reason as R};
    let mut content=content();
    for (col,closed,reason) in [(0,false,Some(R::InsufficientCol)),(10_000,true,Some(R::NoVacancy)),(89,false,Some(R::Reserve)),(90,false,None)] {
        let mut actor=townsperson(&content,col);if closed {for quote in &mut actor.here.life.housing.dwellings {quote.open=false;}}
        let seen=subjective(&actor,&mut content);let mut local=DecisionTallies::default();let considered=Deliberation::counted(&seen,&content,Some(&local));
        let selected=door(&considered,&content,col,None).map(|quote|quote.dwelling);
        let mut tallies=Tallies::new(0);tallies.merge(&mut local);
        assert_eq!(tallies.count(Stage::HousingCandidate).attempts,4);
        if let Some(reason)=reason {assert_eq!(selected,None);assert!(tallies.count(Stage::HousingCandidate).refused(reason)>0);}
        else {assert_eq!(selected,Some(DORMITORY));assert!(tallies.count(Stage::HousingOffer).passed>0);}
    }
}

#[test]
fn economy_private_room_keeps_the_days_meals_affordable() {
    let mut content=content();
    content.household.room_nights=1;
    content.leisure.day.meals_a_day=2;
    let bread=ItemKindId(u16::try_from(content.items.len()).unwrap());
    content.items.push(ItemKindDef {id:bread,name:"bread".into(),kind:ItemKind::Food,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:3,sell_price:1,weapon_type:None, armor_slot: None});
    let mut actor=townsperson(&content,30);
    actor.here.life.housing.beds[1].fee=10;
    actor.here.vendors=vec![a2_protocol::VendorStatus {vendor:VendorId(0),stock:vec![a2_protocol::VendorStock {kind:bread,buy_price:3,sell_price:1}],buyback:Vec::new(),services:Vec::new()}];
    assert_eq!({let seen=subjective(&actor,&mut content);lodging(&Deliberation::new(&seen,&content),&content)},Lodging::Bunk,"a private room must not spend the six col left for today's meals");
    actor.me.col=36;
    assert_eq!({let seen=subjective(&actor,&mut content);lodging(&Deliberation::new(&seen,&content),&content)},Lodging::Room);
}

#[test]
fn economy_paid_leisure_and_rental_entry_share_one_wallet() {
    let mut content=content();
    let pastime=PastimeId(0);
    content.pastimes.push(a2_content::PastimeDef {id:pastime,name:"bath".into(),title:"bath".into(),describe:String::new(),needs:None,fee:80,eases_per_hour:20,leaves:None,company:a2_content::Company::Alone,liked_by:Vec::new(),also_gives:None});
    content.leisure.session_hours=2;content.leisure.daily_minutes=120;content.leisure.relax_from=10;content.leisure.urge_per_stress=20;
    let mut actor=townsperson(&content,100);
    actor.time.minute_of_day=600;actor.me.stress=50;actor.me.stress_shaken=60;
    actor.here.life.leisure.pastimes=vec![a2_protocol::PastimeOffer {pastime,fee:80,comfort:2}];
    let view=subjective(&actor,&mut content);
    let mut acts=Vec::new();
    let action=crate::agent::life::upkeep(&Deliberation::new(&view,&content),&content,&mut acts,true);
    assert_eq!(action,Some(Action::Relax {pastime,hours:2}));
    assert!(!acts.iter().any(|act|matches!(act,Act::Rent {..})),"the eighty-col pastime leaves too little for the thirty-col rental entry");
}

#[test]
fn economy_entering_a_home_replaces_the_reserved_inn_fee() {
    let mut content=content();content.locations[0].inn_price=10;
    content.leisure.day.wake=360;content.leisure.day.night_from=1380;content.leisure.day.night_urge=3000;
    let mut actor=townsperson(&content,35);actor.time.minute_of_day=1380;
    actor.here.life.housing.beds[1].fee=10;actor.here.inn=Some(InnQuote {fee:10,minutes:420});
    let view=subjective(&actor,&mut content);
    let view=Deliberation::new(&view,&content);
    let offers=vec![(crate::instrumentation::Stage::LifeChoice,Candidate {score:1000,acts:Vec::new(),action:Some(Action::Rest {hours:6})}),
        (crate::instrumentation::Stage::HousingChoice,Candidate {score:60,acts:vec![Act::Rent {dwelling:DORMITORY}],action:None})];
    let (acts,action)=crate::agent::life::choose_counted(offers,8,35,true,|act|crate::agent::life::cost(&view,act),
        |action,acts|crate::agent::life::action_cost(&view,&content,action,acts),|_,_|0,|_,_|true,None);
    assert!(matches!(action,Some(Action::Rest {..})));
    assert!(acts.contains(&Act::Rent {dwelling:DORMITORY}),"thirty col enters the home and leaves five; the ten-col inn fee no longer applies");
}

#[test]
fn packed_home_priorities_change_the_selected_passing_action() {
    let mut content=content();
    let mut actor=townsperson(&content,10_000);
    actor.here.life.housing.dwellings[0].left.push(Good::Item {item:ItemId(9)});
    let best=|content:&Content|offered(&actor,content).into_iter().max_by_key(|candidate|candidate.score).unwrap().acts;
    assert!(matches!(best(&content).as_slice(),[Act::Rent {..}]));
    content.agent_scoring.claim_bequest_priority=100;
    assert!(matches!(best(&content).as_slice(),[Act::Take {..}]));
}
