use super::*;
use super::fixtures::{decide, pack, subjective, view};
use a2_base::ArmorSlot;
use a2_content::{ItemKindDef, ItemRarity};

fn piece(content:&mut Content,slot:ArmorSlot,defense:u16)->ItemKindId {
    let id=ItemKindId(u16::try_from(content.items.len()).unwrap());
    content.items.push(ItemKindDef {id,name:format!("piece-{}",id.0),kind:ItemKind::Armor,armor_slot:Some(slot),rarity:ItemRarity::Common,attack:0,defense,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:20,sell_price:5,weapon_type:None});
    id
}
fn carried(item:u32,kind:ItemKindId,durability:u16)->InventoryEntry {
    InventoryEntry {item:Some(ItemId(item)),kind,qty:1,plus:0,durability,grade:0}
}
fn worn(item:u32,kind:ItemKindId)->EquipmentStatus {
    EquipmentStatus {item:ItemId(item),kind,plus:0,durability:100,grade:0}
}

#[test]
fn armor_slots_equip_all_five_independently_and_skip_worn_out_owned_pieces() {
    let mut content=pack();let mut actor=view();
    for (index,&slot) in ArmorSlot::ALL.iter().enumerate() {
        let kind=piece(&mut content,slot,10);
        actor.me.inventory.push(carried(index as u32,kind,100));
    }
    let turn=decide(&actor,&content);
    for item in 0..5 {assert!(turn.acts.contains(&Act::Equip {item:ItemId(item)}));}
    assert!(turn.acts.len()<=MAX_ACTS_PER_TURN);
    actor.me.inventory[0].durability=0;
    assert!(!decide(&actor,&content).acts.contains(&Act::Equip {item:ItemId(0)}));
}

#[test]
fn armor_slots_preserve_coat_when_stronger_shield_and_same_slot_upgrade_are_owned() {
    let mut content=pack();let coat=piece(&mut content,ArmorSlot::Torso,12);
    let shield=piece(&mut content,ArmorSlot::Shield,21);
    let better=piece(&mut content,ArmorSlot::Torso,15);
    let mut actor=view();actor.me.armor.torso=Some(worn(0,coat));
    actor.me.inventory=vec![carried(0,coat,100),carried(1,shield,100)];
    assert_eq!(decide(&actor,&content).acts.iter().filter(|act|matches!(act,Act::Equip {..})).cloned().collect::<Vec<_>>(),vec![Act::Equip {item:ItemId(1)}]);
    actor.me.armor.shield=Some(worn(1,shield));actor.me.inventory.push(carried(2,better,100));
    assert_eq!(decide(&actor,&content).acts.iter().filter(|act|matches!(act,Act::Equip {..})).cloned().collect::<Vec<_>>(),vec![Act::Equip {item:ItemId(2)}]);
}

#[test]
fn armor_slots_missing_helmet_quote_survives_higher_shield_and_owned_spare_blocks_duplicate() {
    let mut content=pack();let shield=piece(&mut content,ArmorSlot::Shield,21);let helmet=piece(&mut content,ArmorSlot::Head,12);
    let mut actor=view();actor.me.armor.shield=Some(worn(0,shield));
    actor.here.vendors.push(VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:helmet,buy_price:20,sell_price:5}],buyback:vec![],services:vec![]});
    let held=subjective(&actor,&mut content);let seen=Deliberation::new(&held,&content);
    assert_eq!(armor_supply(&seen,&content),Some((actor.me.location,helmet,12)));
    actor.me.inventory.push(carried(1,helmet,100));
    let held=subjective(&actor,&mut content);let seen=Deliberation::new(&held,&content);
    assert_eq!(armor_supply(&seen,&content),None);
    actor.me.inventory[0].durability=0;
    let held=subjective(&actor,&mut content);let seen=Deliberation::new(&held,&content);
    assert_eq!(armor_supply(&seen,&content),Some((actor.me.location,helmet,12)));
}

#[test]
fn armor_slots_equips_leave_room_for_planned_acts_and_inbox_replies() {
    let mut content=pack();let mut actor=view();
    for (index,&slot) in ArmorSlot::ALL.iter().enumerate() {let kind=piece(&mut content,slot,10);actor.me.inventory.push(carried(index as u32,kind,100));}
    let planned=Act::LeaveParty;
    actor.mind.intention=Some(IntentionStatus {goal:0,method:MethodId(0),step:0,steps:[BoundStep::Act(planned.clone()),BoundStep::Action(Action::Explore)].into(),last_step_at:SimTime::ZERO,utility:5000,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:[].into(),assumptions:[].into()});
    let replies=MAX_ACTS_PER_TURN-3;
    for index in 0..replies {let id=u32::try_from(index).unwrap();actor.inbox.push(InboxMessage {id:MessageId(id),from:PlayerId(id+1),time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::Friend),via:None,appeal:0});}
    let turn=decide(&actor,&content);
    assert!(turn.acts.contains(&planned));
    assert_eq!(turn.acts.iter().filter(|act|matches!(act,Act::Reply {..})).count(),replies);
    assert!(turn.acts.len()<=MAX_ACTS_PER_TURN);
    assert!(turn.acts.iter().filter(|act|matches!(act,Act::Equip {..})).count()<5);
}

fn armor_shop()->(Content,Observation,ItemKindId) {
    let mut content=pack();let helmet=piece(&mut content,ArmorSlot::Head,12);let shield=piece(&mut content,ArmorSlot::Shield,21);
    let mut actor=view();actor.me.armor.shield=Some(worn(0,shield));
    actor.here.vendors.push(VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:helmet,buy_price:20,sell_price:5}],buyback:vec![],services:vec![]});
    actor.mind.intention=Some(IntentionStatus {goal:0,method:MethodId(0),step:0,steps:[BoundStep::Action(Action::Explore)].into(),last_step_at:SimTime::ZERO,utility:5000,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:[].into(),assumptions:[].into()});
    (content,actor,helmet)
}

#[test]
fn armor_slots_missing_piece_is_bought_in_passing_without_replacing_exploration() {
    let (mut content,mut actor,helmet)=armor_shop();
    let purchase=Act::Buy {vendor:VendorId(0),item:helmet,qty:1};
    let turn=decide(&actor,&content);assert_eq!(turn.action,Action::Explore);assert!(turn.acts.contains(&purchase));
    assert!(!turn.acts.iter().any(|act|matches!(act,Act::Equip {..})),"new item identity comes from the next observation");
    actor.me.inventory.push(carried(1,helmet,100));actor.me.col=80;
    let turn=decide(&actor,&content);assert!(turn.acts.contains(&Act::Equip {item:ItemId(1)}));assert!(!turn.acts.contains(&purchase));
    let legs=piece(&mut content,ArmorSlot::Legs,6);
    actor.here.vendors[0].stock.push(VendorStock {kind:legs,buy_price:20,sell_price:5});
    let turn=decide(&actor,&content);
    assert_eq!(turn.acts.iter().filter(|act|matches!(act,Act::Buy {..})).count(),1);
}

#[test]
fn armor_slots_passing_purchase_keeps_one_day_reserve_queued_costs_and_pack_capacity() {
    let (mut content,mut actor,helmet)=armor_shop();
    content.leisure.day.keep_days=1;content.locations[0].inn_price=10;
    let purchase=Act::Buy {vendor:VendorId(0),item:helmet,qty:1};
    actor.me.col=29;assert!(!decide(&actor,&content).acts.contains(&purchase));
    actor.me.col=30;assert!(decide(&actor,&content).acts.contains(&purchase));
    actor.here.vendors[0].services.push(NpcServiceQuote::Repair {item:ItemId(0),fee:1});
    actor.mind.intention.as_mut().unwrap().steps=[BoundStep::Act(Act::NpcService {vendor:VendorId(0),item:ItemId(0),service:NpcService::Repair}),BoundStep::Action(Action::Explore)].into();
    assert!(!decide(&actor,&content).acts.contains(&purchase));
    content.apothecary.pack_places=1;actor.me.pack.places=1;actor.me.pack.used=1;actor.me.col=100;
    assert!(!decide(&actor,&content).acts.contains(&purchase));
}

#[test]
fn armor_slots_passing_purchase_keeps_medical_episode_fee_and_accepted_claims() {
    let (mut content,mut actor,helmet)=armor_shop();let purchase=Act::Buy {vendor:VendorId(0),item:helmet,qty:1};
    actor.me.col=29;actor.here.inn.as_mut().unwrap().fee=10;actor.me.fatigue=1000;
    let turn=decide(&actor,&content);assert!(matches!(turn.action,Action::Rest {..}));assert!(!turn.acts.contains(&purchase));
    actor.me.fatigue=0;actor.me.col=100;
    let goods=Bundle {goods:vec![Good::Col {amount:81}]};
    let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:1000}]},want:goods.clone(),at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(10000)}};
    actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(1),recipient:actor.me.id,proposal:proposal.clone(),state:CommitmentState::Proposed,obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Give {goods},state:ObligationState::Pending}],offered_items:vec![],window:None,location:Some(actor.me.location)});
    actor.inbox.push(InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(proposal),via:None,appeal:0});
    let held=subjective(&actor,&mut content);let seen=Deliberation::new(&held,&content);
    let turn=finish_turn(&seen,&content,vec![],Action::Explore);
    assert!(turn.acts.contains(&Act::Reply {message:MessageId(0),accept:true}));
    assert!(!turn.acts.contains(&purchase),"accepted claim keeps its money before the missing piece");
}

#[test]
fn armor_slots_incoming_piece_value_compares_only_its_slot_and_owned_spares() {
    let (mut content,mut actor,helmet)=armor_shop();
    let value=|actor:&Observation,content:&mut Content| {
        let held=subjective(actor,content);bundle_value(&held,content,&Bundle {goods:vec![Good::Items {kind:helmet,qty:1}]})
    };
    assert_eq!(value(&actor,&mut content),20);
    actor.me.inventory.push(carried(1,helmet,100));assert_eq!(value(&actor,&mut content),5);
    actor.me.inventory[0].durability=0;assert_eq!(value(&actor,&mut content),20);
}

#[test]
fn armor_slots_passing_coverage_uses_the_same_purchase_for_every_career() {
    let (content,mut actor,helmet)=armor_shop();
    let purchase=Act::Buy {vendor:VendorId(0),item:helmet,qty:1};
    for career in [None,Some(CareerId(0)),Some(CareerId(1))] {
        actor.mind.career=career;
        let turn=decide(&actor,&content);
        assert!(turn.acts.contains(&purchase));
        assert_eq!(turn.action,Action::Explore);
    }
}

#[test]
fn armor_slots_passing_purchase_preserves_work_without_an_observed_station() {
    let (mut content,mut actor,helmet)=armor_shop();
    let recipe=super::fixtures::recipe(&mut content,a2_content::Made::Item(helmet),0);
    actor.here.life.stations.clear();
    let action=Action::Make {recipe,item:None,patient:None,commission:None};
    let purchase=Act::Buy {vendor:VendorId(0),item:helmet,qty:1};
    let finish=|actor:&Observation,content:&mut Content| {
        let held=subjective(actor,content);let seen=Deliberation::new(&held,content);
        finish_turn(&seen,content,vec![],action.clone())
    };
    let turn=finish(&actor,&mut content);
    assert_eq!(turn.action,action);
    assert!(!turn.acts.contains(&purchase),"unquoted work cannot release money to an optional purchase");
    actor.here.life.stations.push(StationQuote {station:a2_base::Station::Forge,fee:10,shift:0});
    actor.me.col=29;assert!(!finish(&actor,&mut content).acts.contains(&purchase));
    actor.me.col=30;assert!(finish(&actor,&mut content).acts.contains(&purchase));
}

#[test]
fn armor_slots_passing_purchase_keeps_newly_accepted_date_and_wedding_fees() {
    for wedding in [false,true] {
        let (mut content,mut actor,helmet)=armor_shop();
        content.relationships.date_minutes=60;content.relationships.wedding_minutes=60;
        content.relationships.date_cost=5;content.relationships.wedding_cost=5;
        content.relationships.date_affinity=100;content.relationships.marriage_affinity=200;
        content.relationships.marriage_trust=200;content.relationships.familiarity=500;
        content.relationships.dates_before_marriage=2;
        let recipe=super::fixtures::recipe(&mut content,a2_content::Made::Item(helmet),0);
        actor.here.life.stations.push(StationQuote {station:a2_base::Station::Forge,fee:10,shift:0});
        actor.mind.intention=None;
        actor.here.players.push(PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,player:PlayerId(1),gender:a2_base::Gender::Woman,age:20,spouse:None,
            level:3,group:None,nerve_band:0,asked_turnback:false,weapon:None,missing_parts:vec![],party:None,raid:None,hurt:Default::default()});
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:PlayerId(1),affinity:300,trust:300,respect:0,familiarity:Permille::ONE,
            friend:true,memories:vec![],seen:None,dead:false,occupation:None});
        actor.me.romance.courtships.push(CourtshipStatus {partner:PlayerId(1),dates:2,last_date:SimTime::ZERO,last_intimacy:None});
        let window=Window {start:SimTime::ZERO,end:SimTime(120)};
        let proposal=if wedding {Proposal::Marriage {exclusive:true,at:actor.me.location,window:window.clone()}} else {Proposal::Date {at:actor.me.location,window:window.clone()}};
        actor.commitments.push(CommitmentStatus {id:CommitmentId(0),proposer:PlayerId(1),recipient:actor.me.id,proposal:proposal.clone(),state:CommitmentState::Proposed,
            obligations:vec![ObligationStatus {player:actor.me.id,duty:ObligationDuty::Attend,state:ObligationState::Pending}],offered_items:vec![],window:Some(window),location:Some(actor.me.location)});
        actor.inbox.push(InboxMessage {id:MessageId(0),from:PlayerId(1),time:SimTime::ZERO,content:MessageContent::Proposal(proposal),via:None,appeal:0});
        let purchase=Act::Buy {vendor:VendorId(0),item:helmet,qty:1};
        for action in [Action::Wait {minutes:1},Action::Make {recipe,item:None,patient:None,commission:None}] {
            for (col,buy) in [(24,false),(25,true)] {
                actor.me.col=col;
                let held=subjective(&actor,&mut content);let seen=Deliberation::new(&held,&content);
                let turn=finish_turn(&seen,&content,vec![],action.clone());
                assert!(turn.acts.contains(&Act::Reply {message:MessageId(0),accept:true}));
                assert_eq!(turn.action,Action::Wait {minutes:1});
                assert_eq!(turn.acts.contains(&purchase),buy,"wedding={wedding}, col={col}, action={action:?}");
            }
        }
    }
}

fn blade(content:&mut Content,kind:Option<a2_base::ids::WeaponTypeId>,attack:u16)->ItemKindId {
    let id=ItemKindId(u16::try_from(content.items.len()).unwrap());
    content.items.push(ItemKindDef {id,name:format!("blade-{}",id.0),kind:ItemKind::Weapon,armor_slot:None,rarity:ItemRarity::Common,attack,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:20,sell_price:5,weapon_type:kind});
    id
}

#[test]
fn a_clearly_better_weapon_of_ones_own_kind_is_bought_in_passing() {
    let (mut content,mut actor,_)=armor_shop();
    let own=Some(a2_base::ids::WeaponTypeId(0));
    let practice=blade(&mut content,own,20);content.population.weapon=practice;
    let better=blade(&mut content,own,40);let other=blade(&mut content,Some(a2_base::ids::WeaponTypeId(1)),80);
    actor.here.vendors[0].stock=vec![VendorStock {kind:other,buy_price:20,sell_price:5},VendorStock {kind:better,buy_price:20,sell_price:5}];
    actor.me.weapon=Some(EquipmentStatus {item:ItemId(5),kind:practice,plus:0,durability:100,grade:0});
    content.tuning.weapon_type_margin=250;
    let turn=decide(&actor,&content);
    assert_eq!(turn.action,Action::Explore,"the plan goes on");
    assert!(turn.acts.contains(&Act::Buy {vendor:VendorId(0),item:better,qty:1}),"a weapon of their own kind half as strong again is worth buying: {:?}",turn.acts);
    assert!(!turn.acts.contains(&Act::Buy {vendor:VendorId(0),item:other,qty:1}));
    actor.me.weapon=Some(EquipmentStatus {item:ItemId(5),kind:blade(&mut content,own,35),plus:0,durability:100,grade:0});
    assert!(!decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Buy {item,..} if *item==better)),"a little better is not worth the col");
}
