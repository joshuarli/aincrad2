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
    content.tuning.inn_stay_minutes=720;
    let place=|raw:u16,name:&str,rung,rent:u32,beds,comfort,features:&[DwellingFeature],furnish_slots|DwellingDef {id:DwellingId(raw),name:name.into(),location:LocationId(0),rung,rent_weekly:Some(rent),price:None,beds,comfort,features:features.to_vec(),furnish_slots,describe:String::new(),drawback:String::new()};
    content.dwellings=vec![place(0,"Dormitory",DwellingRung::LetRoom,30,6,1,&[],1),place(1,"Garret",DwellingRung::LetRoom,150,1,1,&[],1),place(2,"Forge",DwellingRung::Lease,600,2,2,&[DwellingFeature::Forge],2),place(3,"Loft",DwellingRung::LetRoom,420,2,3,&[DwellingFeature::Bath],2)];
    for (raw,name,kind) in [(0,"Sword",ItemKind::Weapon),(1,"Chest",ItemKind::Furnishing),(2,"Lamp",ItemKind::Furnishing)] {
        content.items.push(ItemKindDef {id:ItemKindId(raw),name:name.into(),kind,rarity:ItemRarity::Common,attack:10,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:100,sell_price:25,weapon_type:None});
    }
    content.furnishings=vec![FurnishingDef {item:CHEST,kind:FurnishingKind::Chest,comfort:0,describe:String::new()},FurnishingDef {item:LAMP,kind:FurnishingKind::Lamp,comfort:1,describe:String::new()}];
    let tenure=|rung,dues,entry,places|TenureDef {rung,comfort_cap:5,dues,entry,places};
    content.household=HouseholdDef {
        beds:[(Lodging::Rough,0,0),(Lodging::Bunk,2,1000),(Lodging::Room,4,3000)].into_iter().map(|(bed,comfort,price)|BedDef {bed,comfort,price,rest:1000,leaves:None}).collect(),
        tenures:vec![tenure(DwellingRung::LetRoom,Dues::Each,Entry::Open,2),tenure(DwellingRung::Lease,Dues::Shared,Entry::Invited,4),tenure(DwellingRung::Deed,Dues::Once,Entry::Invited,8)],
        places:PlacesDef {stack:10,stock:20,parts:5,remedy:0},storing:vec![StoringDef {kind:FurnishingKind::Chest,places:4,per_grade:1}],
        reserve_weeks:3,room_nights:30,bedtime_fatigue:400,leave_after_nights:10,heir_affinity:400,evict_after:2,..HouseholdDef::default()
    };
    content
}
/// Someone standing in the town with `col`, seeing every place free at its own rent.
fn townsperson(content:&Content,col:u32)->Observation {
    let mut actor=view();
    actor.me.col=col;
    actor.here.inn=Some(InnQuote {fee:0,minutes:300});
    actor.here.life.housing.beds=vec![BedQuote {bed:Lodging::Rough,fee:0,comfort:0},BedQuote {bed:Lodging::Bunk,fee:10,comfort:2},BedQuote {bed:Lodging::Room,fee:30,comfort:4}];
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
fn befriend(actor:&mut Observation,player:PlayerId,affinity:i16) {actor.relationships.push(RelationshipStatus {player,affinity,trust:0,respect:0,familiarity:Permille::ONE,friend:true,memories:Vec::new()});}
fn unique(item:u32,kind:ItemKindId)->InventoryEntry {InventoryEntry {item:Some(ItemId(item)),kind,qty:1,plus:0,durability:100,grade:0}}
fn set_trait(actor:&mut Observation,kind:u16,value:i32) {
    actor.mind.traits.retain(|held|held.kind!=TraitId(kind));actor.mind.traits.push(TraitStatus {kind:TraitId(kind),value:Permille::new(value)});actor.mind.traits.sort_by_key(|held|held.kind);
}

#[test]
fn a_bed_away_from_home_is_the_best_the_purse_can_keep_up() {
    let mut content=content();
    let mut actor=townsperson(&content,5);
    let chosen=|actor:&Observation,content:&mut Content|lodging(&subjective(actor,content),content);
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
    smith.here.players.push(PerceivedPlayer { hurt: Default::default(), player:FRIEND,level:1,weapon:None,missing_parts:Vec::new(),party:None,raid:None});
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
    // Nor is one in a town they have not paid to sleep in, or whose stay has run out.
    friendly.here.inn=Some(InnQuote {fee:10,minutes:720});
    assert!(acts(&friendly,&content).is_empty());
    friendly.here.inn=Some(InnQuote {fee:0,minutes:720});
    assert!(acts(&friendly,&content).is_empty(),"a bed that costs nothing because it is the ground is not a stay");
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
    actor.me.fatigue=400;
    assert_eq!(offered(&actor,&content),[Candidate {score:BED,acts:Vec::new(),action:Some(Action::Rest {hours:6})}]);
    actor.me.fatigue=0;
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
    actor.here.players.push(PerceivedPlayer { hurt: Default::default(), player:FRIEND,level:1,weapon:None,missing_parts:Vec::new(),party:None,raid:None});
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
    open.here.players.push(PerceivedPlayer { hurt: Default::default(), player:FRIEND,level:1,weapon:None,missing_parts:Vec::new(),party:None,raid:None});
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
