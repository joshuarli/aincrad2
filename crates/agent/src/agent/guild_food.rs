//! Members provision a local common table through ordinary paid purchases and storage.
use a2_content::{Content,ItemKind};
use a2_protocol::{Act,Action,Bundle,Good,GroupStatus,GuildWork,Gift,CommitmentState,ObligationDuty,ObligationState,MAX_ACTS_PER_TURN};
use a2_base::ids::ItemKindId;
use super::{Deliberation,actions,life,romance};

// A purchase and a deposit are separate decisions: instant acts continue after
// failure, so a failed purchase must never donate a personally reserved serving.
pub(super) fn acts(view:&Deliberation,content:&Content,action:&Action,acts:&mut Vec<Act>) {
    if !view.me.alive||!view.failures.is_empty()||acts.len()>=MAX_ACTS_PER_TURN
        ||matches!(action,Action::Make {..}|Action::Picnic {..}|Action::Relationship {..}|Action::CareForSpouse)
        ||acts.iter().any(|act|unsafe_prefix(content,act)) {return;}
    let Some(fare)=&content.fare else{return;};
    let Some(group)=view.me.group.as_ref().filter(|group|group.guild.level>0&&group.address==view.me.location) else{return;};
    if !group.guild.works.iter().any(|work|work.kind==GuildWork::Mess&&work.lit
        &&content.dwellings[work.hall.index()].location==view.me.location
        &&content.guilds.works[work.kind as usize].effect>0)
        ||!view.here.players.iter().any(|seen|seen.player!=view.me.id&&seen.group==Some(group.group)&&group.members.contains(&seen.player))
        ||super::cohesion::value(view,content)<=0
        ||group.store.iter().any(|lot|food_good(content,&lot.good)) {return;}
    let food_promised=view.commitments.iter().filter(|promise|matches!(promise.state,CommitmentState::Proposed|CommitmentState::Accepted|CommitmentState::Active))
        .flat_map(|promise|&promise.obligations).filter(|duty|duty.player==view.me.id&&duty.state==ObligationState::Pending)
        .any(|duty|matches!(&duty.duty,ObligationDuty::Give {goods} if goods.goods.iter().any(|good|food_good(content,good))));
    if food_promised {return;}
    let held=life::larder::carried_food(view,content);
    let reserve=u32::from(fare.reserve_meals);
    if held<reserve {return;}
    if held>reserve {
        if let Some(food)=view.me.larder.pantry.iter().filter(|held|held.qty>0&&content.nonperishable(held.kind))
            .filter(|held|store_room(group,content,held.kind))
            .min_by_key(|held|(content.items[held.kind.index()].buy_price,held.kind,held.grade)) {
            acts.push(Act::GroupStow {goods:Bundle {goods:vec![Good::Graded {kind:food.kind,grade:food.grade,qty:1}]}});
        }
        return;
    }
    if view.me.mark!=a2_protocol::Mark::Clear {return;}
    let Some(episode_fee)=life::quoted_action_cost(view,content,action,acts) else{return;};
    if !prefix_prices_known(view,acts) {return;}
    let collateral=acts.iter().flat_map(actions::outgoing_goods).filter_map(|good|if let Good::Col {amount}=good {Some(u64::from(*amount))} else {None}).sum::<u64>();
    let shared_fee=view.commitments.iter().filter(|promise|matches!(promise.state,CommitmentState::Accepted|CommitmentState::Active)&&romance::shared(&promise.proposal)
        &&promise.obligations.iter().any(|duty|duty.player==view.me.id&&duty.state==ObligationState::Pending&&matches!(duty.duty,ObligationDuty::Attend)))
        .map(|promise|u64::from(romance::cost(content,&promise.proposal))).sum::<u64>();
    let available=u64::from(life::discretionary_col(view,content,acts)).saturating_sub(collateral).saturating_sub(shared_fee).saturating_sub(episode_fee);
    let candidate=view.here.vendors.iter().flat_map(|vendor|vendor.stock.iter().map(move|quote|(vendor.vendor,quote)))
        .filter(|(_,quote)|content.nonperishable(quote.kind)&&!content.is_retired(quote.kind)&&quote.buy_price>0&&u64::from(quote.buy_price)<=available)
        .filter(|(vendor,quote)| {
            let grade=a2_model::reckon::sold_grade(content,fare,view.me.location,quote.kind);
            let pantry_room=view.me.larder.pantry.iter().find(|held|(held.kind,held.grade)==(quote.kind,grade))
                .map_or(view.me.larder.pantry.len()<a2_model::reckon::MAX_PANTRY,|held|held.qty<u16::MAX);
            let buy=Act::Buy {vendor:*vendor,item:quote.kind,qty:1};
            pantry_room&&store_room(group,content,quote.kind)
                &&life::purchases_fit(view,content,acts.iter().chain(std::iter::once(&buy)))
        }).min_by_key(|(vendor,quote)|(quote.buy_price,quote.kind,*vendor));
    if let Some((vendor,quote))=candidate {acts.push(Act::Buy {vendor,item:quote.kind,qty:1});}
}

fn food_good(content:&Content,good:&Good)->bool {
    matches!(good,Good::Items {kind,qty}|Good::Graded {kind,qty,..} if *qty>0&&content.nonperishable(*kind))
}

// These acts can change membership, custody or the food reserved by the prefix.
// Their eventual success is not known while optional provisioning is chosen.
fn unsafe_prefix(content:&Content,act:&Act)->bool {
    match act {
        Act::Reply {accept:true,..}|Act::LeaveGroup {..}|Act::GuildSchism {..}|Act::GroupStow {..}|Act::GroupTake {..}
        |Act::LeaseHall {..}|Act::Lift {..}|Act::Steal {..}|Act::Rob {..}|Act::AttackPlayer {..}|Act::PostBounty {..}=>true,
        Act::GiveGift {gift:Gift::Food {..},..}=>true,
        Act::Buy {item,..}|Act::Sell {item,..}|Act::Consume {kind:item,..}|Act::ThrowTreat {kind:item,..}|Act::Use {kind:item,..}=>content.items[item.index()].kind==ItemKind::Food,
        Act::Stow {goods}|Act::Take {goods}=>goods.goods.iter().any(|good|food_good(content,good)),
        _=>actions::outgoing_goods(act).iter().any(|good|food_good(content,good)),
    }
}

fn prefix_prices_known(view:&Deliberation,acts:&[Act])->bool {
    acts.iter().all(|act|match act {
        Act::Buy {..}|Act::NpcService {..}=>actions::quoted_purchase_cost(view,act).is_some(),
        Act::BuyStock {..}=>view.here.life.market.is_some(),
        Act::Rent {dwelling}=>view.here.life.housing.dwellings.iter().any(|quote|quote.dwelling==*dwelling),
        _=>true,
    })
}

// Existing common food stops provisioning before this check, so its serving always
// needs a new lot. Unique item definitions are absent from the subjective store.
fn store_room(group:&GroupStatus,content:&Content,kind:ItemKindId)->bool {
    if group.store.len()>=a2_model::reckon::MAX_STORE {return false;}
    let capacity=u32::from(content.bands.store_places)+group.guild.works.iter().filter(|work|work.lit&&work.kind==GuildWork::Vault)
        .map(|work|u32::try_from(content.guilds.works[work.kind as usize].effect.max(0)).expect("vault places fit")).sum::<u32>();
    let cellar=group.guild.works.iter().filter(|work|work.lit&&work.kind==GuildWork::Cellar)
        .map(|work|u32::try_from(content.guilds.works[work.kind as usize].effect.max(0)).expect("cellar places fit")).sum::<u32>();
    let (mut drink,mut other)=(0u32,0u32);
    for lot in &group.store {
        let (places,is_drink)=match &lot.good {
            Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>(content.item_places(*kind,u32::from(*qty)),content.items[kind.index()].kind==ItemKind::Drink),
            Good::Stock {amount,..}=>(content.household.places.bulk(*amount),false),
            Good::Parts {qty,..}=>(content.household.places.made(*qty),false),
            Good::Item {..}|Good::Col {..}|Good::Fact {..}=>return false,
        };
        if is_drink {drink+=places;} else {other+=places;}
    }
    other+=content.item_places(kind,1);
    other+drink.saturating_sub(cellar)<=capacity
}

#[cfg(test)] mod tests {
    use super::*;
    use super::super::fixtures::{pack,view,subjective};
    use a2_base::{SimTime,Stock,ids::*};
    use a2_content::{DwellingDef,DwellingRung,PlacesDef,FareDef,ItemKindDef,ItemKind,ItemRarity};
    use a2_content::guilds::GuildWorkDef;
    use a2_protocol::*;

    fn table()->(Content,Observation,ItemKindId) {
        let mut content=pack();let food=ItemKindId(0);
        for (id,name,price) in [(food,"Bread",4),(ItemKindId(1),"Stew",20)] {
            content.items.push(ItemKindDef {id,name:name.into(),kind:ItemKind::Food,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:price,sell_price:1,weapon_type:None,armor_slot:None});
            // What the common table is laid with keeps: no cooked serving is stored.
            content.dishes.push(a2_content::DishDef {item:id,savour:a2_content::FoodGroup::Grain,price:None,home_food:None,genuine:false,keeps:true});
        }
        content.fare=Some(FareDef {fed:ConditionId(0),arrive_grade:2,ration_fed:600,ration_grade:3,ration_savour:500,plain_difficulty:0,seats:vec![a2_content::SeatPlace::Town,a2_content::SeatPlace::Home,a2_content::SeatPlace::Wild],floor:ConditionId(0),raw:ConditionId(0),savours:vec![],last_meals:3,repeat_savour:500,raw_risk:0,game_chance:0,shop_grade:2,house_grade:3,homesick:ConditionId(0),comfort_grade:3,fine_grade:5,favourite_multiple:10,favourite_odds:0,
            alert:ConditionId(0),jittery:ConditionId(0),caffeine:HabitId(0),tipsy:ConditionId(0),drunk:ConditionId(0),alcohol:HabitId(0),drinking_age:20,tolerance:1000,tipsy_share:250,habit_tolerance:1500,slip_chance:0,loose_proposals:0,
            eat_score:600,cup_score:300,drink_score:400,fed_margin:120,departure_margin:480,meal_budget:50,cup_budget:20,drink_budget:100,reserve_meals:2,cup_from:360,cup_until:720,cup_habit:300,cup_ambition:600,evening_from:1140,drink_sociability:600,drink_stress:40});
        let mut actor=view();super::super::cohesion::tests::attached(&mut actor,&mut content);
        content.leisure.day.keep_days=0;
        content.bands.store_places=4;
        content.household.places=PlacesDef {stack:10,stock:20,parts:5,remedy:3};
        content.apothecary.pack_places=8;
        content.guilds.works=vec![GuildWorkDef {name:"mess".into(),effect:10,..Default::default()}];
        content.dwellings.push(DwellingDef {id:DwellingId(0),name:"Hall".into(),location:actor.me.location,
            rung:DwellingRung::Lease,rent_weekly:Some(0),price:None,beds:2,comfort:0,features:vec![],furnish_slots:0,describe:String::new(),drawback:String::new()});
        actor.me.col=100;actor.me.pack.places=8;actor.me.pack.used=1;
        actor.me.larder.pantry=vec![Graded {kind:food,grade:2,qty:2}];
        let group=actor.me.group.as_mut().unwrap();
        group.guild.works=vec![GuildBuiltWork {kind:GuildWork::Mess,hall:DwellingId(0),lit:true,built:SimTime::ZERO}];
        actor.here.players.push(PerceivedPlayer {joining_party:None,player:PlayerId(1),group:Some(group.group),gender:a2_base::Gender::Man,age:20,level:1,weapon:None,party:None,raid:None,missing_parts:vec![],hurt:Default::default(),spouse:None,mark:Default::default(),rank:None,nerve_band:0,asked_turnback:false});
        actor.here.vendors=vec![VendorStatus {vendor:VendorId(0),stock:vec![VendorStock {kind:food,buy_price:4,sell_price:1}],buyback:vec![],services:vec![]}];
        content.vendors.push(a2_content::VendorDef {id:VendorId(0),name:"Food shop".into(),location:actor.me.location,smith:false,stock:vec![a2_content::VendorStockDef {item:food,price:4}]});
        (content,actor,food)
    }
    fn choose(actor:&Observation,content:&mut Content,action:&Action,prefix:Vec<Act>)->Vec<Act> {
        let held=subjective(actor,content);let seen=Deliberation::new(&held,content);
        let mut acts=prefix;super::acts(&seen,content,action,&mut acts);acts
    }
    fn wait()->Action {Action::Wait {minutes:77}}
    fn buy(food:ItemKindId)->Act {Act::Buy {vendor:VendorId(0),item:food,qty:1}}
    fn stow(food:ItemKindId)->Act {Act::GroupStow {goods:Bundle {goods:vec![Good::Graded {kind:food,grade:2,qty:1}]}}}
    fn promise(actor:&Observation,proposal:Proposal,duty:ObligationDuty,state:CommitmentState)->CommitmentStatus {
        CommitmentStatus {id:CommitmentId(0),proposer:actor.me.id,recipient:PlayerId(1),proposal,state,
            obligations:vec![ObligationStatus {player:actor.me.id,duty,state:ObligationState::Pending}],offered_items:vec![],window:None,location:Some(actor.me.location)}
    }

    #[test] fn paid_extra_is_bought_then_only_a_later_observed_extra_is_deposited() {
        let (mut content,mut actor,food)=table();
        assert_eq!(choose(&actor,&mut content,&wait(),vec![]),[buy(food)]);
        actor.me.larder.pantry[0].qty=3;
        assert_eq!(choose(&actor,&mut content,&wait(),vec![]),[stow(food)]);
    }
    #[test] fn surplus_deposit_prefers_cheaper_held_food_before_identity_ties() {
        let (mut content,mut actor,_)=table();
        content.items[0].name="Stew".into();content.items[0].buy_price=20;
        content.items[1].name="Bread".into();content.items[1].buy_price=4;
        actor.me.larder.pantry=vec![Graded {kind:ItemKindId(0),grade:2,qty:2},Graded {kind:ItemKindId(1),grade:2,qty:1}];
        assert_eq!(choose(&actor,&mut content,&wait(),vec![]),[stow(ItemKindId(1))]);
    }
    #[test] fn failed_purchase_observation_never_deposits_personal_reserve() {
        let (mut content,mut actor,food)=table();
        actor.failures.push(Failure::InsufficientCol);
        let acts=choose(&actor,&mut content,&wait(),vec![]);
        assert!(!acts.contains(&stow(food)));
        assert_eq!(actor.me.larder.pantry[0].qty,2);
    }
    #[test] fn failed_deposit_keeps_actual_extra_and_cannot_buy_another() {
        let (mut content,mut actor,food)=table();actor.me.larder.pantry[0].qty=3;
        actor.failures.push(Failure::NoRoom);
        let acts=choose(&actor,&mut content,&wait(),vec![]);
        assert!(!acts.contains(&buy(food)));
        assert_eq!(actor.me.larder.pantry[0].qty,3);
    }
    #[test] fn queued_money_and_selected_rest_fee_keep_priority() {
        let (mut content,mut actor,food)=table();actor.me.col=7;
        let prefix=vec![Act::GivePurse {amount:4}];
        assert_eq!(choose(&actor,&mut content,&wait(),prefix.clone()),prefix);
        actor.me.col=11;actor.here.inn.as_mut().unwrap().fee=8;
        assert!(choose(&actor,&mut content,&Action::Rest {hours:1},vec![]).is_empty());
        actor.me.col=12;
        assert_eq!(choose(&actor,&mut content,&Action::Rest {hours:1},vec![]),[buy(food)]);
    }
    #[test] fn authored_living_reserve_is_not_spent_on_communal_food() {
        let (mut content,mut actor,food)=table();content.leisure.day.keep_days=1;content.leisure.day.meals_a_day=1;
        content.locations[actor.me.location.index()].inn_price=0;
        actor.me.col=7;assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
        actor.me.col=8;assert_eq!(choose(&actor,&mut content,&wait(),vec![]),[buy(food)]);
    }
    #[test] fn accepted_cash_and_proposed_cash_collateral_remain_funded() {
        let (mut content,mut actor,_)=table();actor.me.col=7;
        actor.commitments.push(promise(&actor,Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:4}]},want:Bundle {goods:vec![]},at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(1000)}},ObligationDuty::Give {goods:Bundle {goods:vec![Good::Col {amount:4}]}},CommitmentState::Active));
        assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
        actor.commitments.clear();
        let prefix=vec![Act::Propose {to:PlayerId(1),proposal:Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:4}]},want:Bundle {goods:vec![]},at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(1000)}},via:None}];
        assert_eq!(choose(&actor,&mut content,&wait(),prefix.clone()),prefix);
    }
    #[test] fn unpaid_shared_attendance_fee_keeps_its_reserve_until_completed() {
        let (mut content,mut actor,food)=table();actor.me.col=7;content.relationships.date_cost=4;
        let proposal=Proposal::Date {at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(1000)}};
        actor.commitments.push(promise(&actor,proposal,ObligationDuty::Attend,CommitmentState::Accepted));
        assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
        actor.commitments[0].obligations[0].state=ObligationState::Kept;
        assert_eq!(choose(&actor,&mut content,&wait(),vec![]),[buy(food)]);
    }
    #[test] fn food_pledges_block_optional_stocking_even_with_carried_extra() {
        for state in [CommitmentState::Proposed,CommitmentState::Accepted,CommitmentState::Active] {
            let (mut content,mut actor,food)=table();actor.me.larder.pantry[0].qty=3;
            let goods=Bundle {goods:vec![Good::Graded {kind:food,grade:2,qty:1}]};
            let proposal=Proposal::Exchange {give:goods.clone(),want:Bundle {goods:vec![]},at:actor.me.location,window:Window {start:SimTime::ZERO,end:SimTime(1000)}};
            actor.commitments.push(promise(&actor,proposal,ObligationDuty::Give {goods},state));
            assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
        }
    }
    #[test] fn unsafe_prefix_keeps_food_and_selected_work_unchanged() {
        let (mut content,mut actor,food)=table();actor.me.larder.pantry[0].qty=3;
        for act in [Act::Consume {kind:food,grade:2},Act::GiveGift {gift:Gift::Food {kind:food,grade:2},to:PlayerId(1)},Act::Reply {message:MessageId(0),accept:true},Act::LeaveGroup {reason:GroupLeaveReason::Cost},Act::GuildSchism {members:vec![PlayerId(1)]},stow(food),Act::GroupTake {goods:Bundle {goods:vec![]}}] {
            assert_eq!(choose(&actor,&mut content,&wait(),vec![act.clone()]),[act]);
        }
        for action in [Action::Make {recipe:RecipeId(0),item:None,patient:None,commission:None},Action::Picnic {moment:MomentId(0),food,grade:2,with:PlayerId(1)}] {
            assert!(choose(&actor,&mut content,&action,vec![]).is_empty());
        }
    }
    #[test] fn full_pack_can_expand_existing_food_stack_but_not_create_a_new_one() {
        let (mut content,mut actor,food)=table();actor.me.pack.used=actor.me.pack.places;
        assert_eq!(choose(&actor,&mut content,&wait(),vec![]),[buy(food)]);
        actor.me.larder.pantry[0].kind=ItemKindId(1);
        assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
    }
    #[test] fn absent_peer_dark_or_remote_mess_and_unattached_members_do_not_stock() {
        for case in 0..5 {
            let (mut content,mut actor,_)=table();
            match case {
                0=>actor.here.players.clear(),
                1=>actor.me.group.as_mut().unwrap().guild.works[0].lit=false,
                2=>content.dwellings[0].location=LocationId(1),
                3=>actor.me.group.as_mut().unwrap().address=LocationId(1),
                _=>{content.agent_scoring.guild_cohesion.maximum=0;},
            }
            assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
        }
    }
    #[test] fn common_food_full_store_and_full_act_prefix_suppress_new_stock() {
        let (mut content,mut actor,food)=table();
        actor.me.group.as_mut().unwrap().store.push(Lot {by:PlayerId(1),good:Good::Graded {kind:food,grade:2,qty:1}});
        assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
        actor.me.group.as_mut().unwrap().store=vec![Lot {by:PlayerId(1),good:Good::Stock {stock:Stock::Wood,amount:80}}];
        assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
        actor.me.group.as_mut().unwrap().store.clear();
        let prefix=vec![Act::Reply {message:MessageId(0),accept:false};MAX_ACTS_PER_TURN];
        assert_eq!(choose(&actor,&mut content,&wait(),prefix.clone()),prefix);
    }
    #[test] fn unsupported_unique_store_contents_do_not_invent_capacity() {
        let (mut content,mut actor,_)=table();
        actor.me.group.as_mut().unwrap().store.push(Lot {by:PlayerId(1),good:Good::Item {item:ItemId(99)}});
        assert!(choose(&actor,&mut content,&wait(),vec![]).is_empty());
    }
}
