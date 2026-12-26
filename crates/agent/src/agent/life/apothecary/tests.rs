use super::*;
use crate::agent::life::fixtures::{shelf_content, Scene};
use a2_protocol::ConditionStatus;

struct Shelved {scene:Scene,me:PlayerId,town:LocationId,field:LocationId,draught:ItemKindId,bandage:ItemKindId,slow:ItemKindId,antidote:ItemKindId,sick:ConditionId}
fn shelf_scene()->Shelved {
    let mut scene=Scene::new(shelf_content());
    let kit=Graded {kind:ItemKindId(1),grade:PLAIN,qty:1};
    let me=&mut scene.observers[0].me;
    me.larder.pantry=vec![kit.clone()];
    me.pack=a2_protocol::PackStatus {places:6,used:1,belt_places:4,belt:vec![kit],packed:false,style:None};
    Shelved {scene,me:PlayerId(0),town:LocationId(0),field:LocationId(1),draught:ItemKindId(1),bandage:ItemKindId(2),slow:ItemKindId(3),antidote:ItemKindId(4),sick:ConditionId(0)}
}
fn offered(scene:&Scene,id:PlayerId)->Vec<Candidate> {
    let observed=scene.observation(id);
    let view=crate::view::AgentView::from_observation(&observed);
    candidates(&Deliberation::new(&view,&scene.content),&scene.content)
}
fn packing(scene:&Scene,id:PlayerId,to:LocationId)->Vec<Act> {
    let observed=scene.observation(id);
    let view=crate::view::AgentView::from_observation(&observed);
    let mut acts=Vec::new();
    pack(&Deliberation::new(&view,&scene.content),&scene.content,&Action::Travel {to},&mut acts);
    acts
}
/// Emptying a full pack is no packing for a trip: nothing is taken, bought or hung.
fn only_shedding(acts:&[Act])->bool {acts.iter().all(|act|matches!(act,Act::SellStock {..}|Act::Sell {..}|Act::Stow {..}))}
fn believe(scene:&mut Scene,id:PlayerId,name:FactName,place:LocationId,value:i32) {scene.believe(id,name,u32::from(place.0),0,value);}

fn full_pack_scene()->Scene {
    use a2_content::{EdgeDef,LocationKind,StockMarketDef,VendorDef};
    use a2_protocol::MapWay;
    let Shelved {mut scene,me,..}=shelf_scene();
    for (raw,name,safe) in [(2,"Market",true),(3,"Market road",false)] {
        let mut place=scene.content.locations[usize::from(!safe)].clone();
        place.id=LocationId(raw);place.name=name.into();place.safe=safe;
        place.kind=if safe {LocationKind::Town}else{LocationKind::Field};
        scene.content.locations.push(place);
    }
    scene.content.edges.push(EdgeDef {id:EdgeId(1),from:LocationId(1),to:LocationId(3),minutes:25,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
    scene.content.edges.push(EdgeDef {id:EdgeId(2),from:LocationId(3),to:LocationId(2),minutes:25,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
    scene.content.vendors.push(VendorDef {id:VendorId(1),name:"Market shop".into(),location:LocationId(2),smith:false,stock:Vec::new()});
    scene.content.stock_markets.push(StockMarketDef {location:LocationId(2),prices:[20;5]});
    scene.content.resolve_runtime().unwrap();
    let actor=&mut scene.observers[me.index()];
    actor.me.location=LocationId(1);actor.me.col=0;
    actor.me.making.stocks[Stock::Metal.index()]=20;
    actor.me.pack.used=2;actor.me.pack.places=2;
    actor.map.places=vec![LocationId(0),LocationId(1),LocationId(2),LocationId(3)];
    actor.map.ways=scene.content.edges.iter().map(|edge|MapWay {from:edge.from,to:edge.to,minutes:edge.minutes,open:true}).collect();
    scene
}

fn unloading_trip(scene:&Scene)->Option<Action> {
    offered(scene,PlayerId(0)).into_iter().filter_map(|candidate|candidate.action).find(|action|matches!(action,Action::Travel {..}))
}

fn pack_home(scene:&mut Scene,at:LocationId,places:u16,used:u16) {
    use a2_content::{DwellingDef,DwellingRung};
    use a2_protocol::HomeStatus;
    scene.content.dwellings=vec![DwellingDef {id:DwellingId(0),name:"Own store".into(),location:at,rung:DwellingRung::LetRoom,rent_weekly:Some(10),price:None,beds:1,comfort:1,features:Vec::new(),furnish_slots:0,describe:String::new(),drawback:String::new()}];
    scene.observers[0].me.home=Some(HomeStatus {dwelling:DwellingId(0),housemates:Vec::new(),paid_through_day:10,share:10,missed:0,owed:0,nights_away:0,comfort:1,furnishings:Vec::new(),store:Vec::new(),places,places_used:used});
    scene.content.resolve_runtime().unwrap();
}

#[test]
fn unload_full_pack_goes_to_a_bulk_market_instead_of_the_nearest_village() {
    let mut scene=full_pack_scene();
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(3)}),"the nearer village cannot accept the carried metal");
    scene.observers[0].me.location=LocationId(2);
    assert!(packing(&scene,PlayerId(0),LocationId(3)).contains(&Act::SellStock {vendor:VendorId(1),stock:Stock::Metal,amount:20}),"the chosen destination actually frees pack space");
}

#[test]
fn unload_full_pack_requires_a_known_reachable_market_with_a_vendor() {
    for refusal in ["unknown","unreachable","no-vendor"] {
        let mut scene=full_pack_scene();
        match refusal {
            "unknown"=>{scene.observers[0].map.places.retain(|place|*place!=LocationId(2));scene.observers[0].map.ways.retain(|way|way.from!=LocationId(2)&&way.to!=LocationId(2));},
            "unreachable"=>scene.observers[0].map.ways.retain(|way|way.from!=LocationId(2)&&way.to!=LocationId(2)),
            "no-vendor"=>scene.content.vendors.retain(|vendor|vendor.location!=LocationId(2)),
            _=>unreachable!(),
        }
        assert_eq!(unloading_trip(&scene),None,"{refusal}: no useful return trip exists");
    }
}

#[test]
fn unload_full_pack_uses_home_only_when_its_store_accepts_the_whole_lot() {
    let mut scene=full_pack_scene();
    pack_home(&mut scene,LocationId(0),2,1);
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(0)}));
    scene.observers[0].me.location=LocationId(0);
    assert!(packing(&scene,PlayerId(0),LocationId(1)).contains(&Act::Stow {goods:Bundle {goods:vec![Good::Stock {stock:Stock::Metal,amount:20}]}}));
    scene.observers[0].me.location=LocationId(1);
    scene.observers[0].me.home.as_mut().unwrap().places_used=2;
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(3)}),"a full home cannot unload this trip");
    scene.observers[0].me.home.as_mut().unwrap().places_used=1;
    scene.observers[0].me.making.stocks[Stock::Metal.index()]=40;
    scene.observers[0].me.pack.used=3;scene.observers[0].me.pack.places=3;
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(3)}),"one free place does not accept the two-place metal lot");
}

#[test]
fn unload_full_pack_can_reach_its_home_elsewhere_and_keeps_company_constraints() {
    use a2_protocol::{PartyStatus,RaidStatus};
    let mut scene=full_pack_scene();
    scene.content.stock_markets.clear();scene.content.vendors.retain(|vendor|vendor.location!=LocationId(2));
    pack_home(&mut scene,LocationId(2),2,0);
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(3)}),"the nearby village cannot use a home in another town");
    scene.observers[0].me.party=Some(PartyStatus {id:PartyId(0),leader:PlayerId(1),members:vec![PlayerId(0),PlayerId(1)],suspended:false,next_action:None});
    assert_eq!(unloading_trip(&scene),None,"a follower keeps following");
    scene.observers[0].me.party=None;
    scene.observers[0].me.raid=Some(RaidStatus {id:RaidId(0),boss:BossId(0),leader:PlayerId(0),members:vec![PlayerId(0)],next_action:None});
    assert_eq!(unloading_trip(&scene),None,"a raid keeps its shared journey");
}

#[test]
fn unload_full_pack_sells_unused_ingredients_without_requiring_a_bulk_market() {
    use a2_content::{FoodGroup,IngredientDef,Origin};
    let mut scene=full_pack_scene();
    let raw=ItemKindId(u16::try_from(scene.content.items.len()).unwrap());
    let mut item=scene.content.items[1].clone();item.id=raw;item.name="Unneeded greens".into();item.kind=ItemKind::Ingredient;
    scene.content.items.push(item);
    scene.content.ingredients.push(IngredientDef {item:raw,group:Some(FoodGroup::Greens),from:Origin::Shop(None)});
    scene.content.resolve_runtime().unwrap();
    scene.observers[0].me.making.stocks[Stock::Metal.index()]=0;
    scene.observers[0].me.larder.pantry.push(Graded {kind:raw,grade:PLAIN,qty:1});
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(0)}));
    scene.observers[0].me.location=LocationId(0);
    assert!(packing(&scene,PlayerId(0),LocationId(1)).contains(&Act::Sell {vendor:VendorId(0),item:raw,qty:1}));
}

fn market_via_village()->Scene {
    use a2_content::EdgeDef;
    use a2_protocol::MapWay;
    let mut scene=full_pack_scene();
    scene.content.edges.push(EdgeDef {id:EdgeId(3),from:LocationId(0),to:LocationId(2),minutes:10,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
    scene.content.resolve_runtime().unwrap();
    scene.observers[0].map.ways=scene.content.edges.iter().map(|edge|MapWay {from:edge.from,to:edge.to,minutes:edge.minutes,open:true}).collect();
    scene
}

#[test]
fn unload_full_pack_continues_through_a_safe_village_until_the_market() {
    let mut scene=market_via_village();
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(0)}));
    scene.observers[0].me.location=LocationId(0);
    assert_eq!(unloading_trip(&scene),Some(Action::Travel {to:LocationId(2)}),"the safe intermediary still cannot unload this metal");
    scene.observers[0].me.location=LocationId(2);
    assert_eq!(unloading_trip(&scene),None,"the capable market is the end of the return trip");
}

#[test]
fn unload_full_pack_prepares_the_held_unsafe_trip_before_its_first_safe_hop() {
    use a2_base::SimTime;
    use a2_protocol::IntentionStatus;
    let mut scene=market_via_village();
    scene.observers[0].me.location=LocationId(2);
    let plan=|steps:Vec<BoundStep>|IntentionStatus {goal:0,method:MethodId(0),step:0,steps:steps.try_into().unwrap(),last_step_at:SimTime::ZERO,assumptions:[].into(),utility:4000,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:[].into()};
    assert!(only_shedding(&packing(&scene,PlayerId(0),LocationId(0))),"a direct safe journey asks for no wilderness packing");
    scene.observers[0].mind.intention=Some(plan(vec![BoundStep::Action(Action::Travel {to:LocationId(0)}),BoundStep::Action(Action::Travel {to:LocationId(1)})]));
    assert!(only_shedding(&packing(&scene,PlayerId(0),LocationId(0))),"a later unsafe step does not change the current safe trip");
    scene.observers[0].mind.intention=Some(plan(vec![BoundStep::Action(Action::Travel {to:LocationId(1)})]));
    assert!(packing(&scene,PlayerId(0),LocationId(0)).contains(&Act::SellStock {vendor:VendorId(1),stock:Stock::Metal,amount:20}),"the market must shed the load before travel through the village resumes");
}

#[test]
fn unload_full_pack_prepares_resumed_fieldwork_before_its_first_safe_hop() {
    use a2_base::{Condition,SimTime};
    use a2_protocol::IntentionStatus;
    let mut scene=market_via_village();
    scene.observers[0].me.location=LocationId(2);
    let plan=|steps:Vec<BoundStep>|IntentionStatus {goal:0,method:MethodId(0),step:1,steps:steps.try_into().unwrap(),last_step_at:SimTime::ZERO,assumptions:[].into(),utility:4000,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:[].into()};
    for work in [BoundStep::Action(Action::Explore),BoundStep::Repeat {action:Action::Hunt {hours:2},until:Condition::LevelAtLeast,goal:GoalKindId(0),target:2}] {
        scene.observers[0].mind.intention=Some(plan(vec![BoundStep::Action(Action::Travel {to:LocationId(1)}),work]));
        assert!(packing(&scene,PlayerId(0),LocationId(0)).contains(&Act::SellStock {vendor:VendorId(1),stock:Stock::Metal,amount:20}),"returning to the prior fieldwork site must shed the load at the market");
    }
    scene.observers[0].mind.intention=Some(plan(vec![BoundStep::Action(Action::Travel {to:LocationId(1)}),BoundStep::Action(Action::Wait {minutes:10}),BoundStep::Action(Action::Travel {to:LocationId(1)})]));
    assert!(only_shedding(&packing(&scene,PlayerId(0),LocationId(0))),"waiting does not resume a prior site or prepare a future wilderness trip");
}

#[test]
fn unload_full_pack_keeps_a_capable_current_market_across_instant_hub_ties() {
    use a2_content::{EdgeDef,FloorDef,StockMarketDef};
    use a2_protocol::MapWay;
    let mut scene=full_pack_scene();
    scene.content.tuning.gate_fee=5;
    let floor=|number,locations|FloorDef {number,locations,boss:None,monsters:Vec::new(),items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
    scene.content.floors=vec![floor(1,vec![LocationId(0),LocationId(1)]),floor(2,vec![LocationId(2),LocationId(3)])];
    scene.content.stock_markets.push(StockMarketDef {location:LocationId(0),prices:[20;5]});
    scene.content.edges.push(EdgeDef {id:EdgeId(3),from:LocationId(0),to:LocationId(2),minutes:0,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
    scene.content.resolve_runtime().unwrap();
    scene.observers[0].me.location=LocationId(2);scene.observers[0].me.col=10;
    scene.observers[0].map.ways=scene.content.edges.iter().map(|edge|MapWay {from:edge.from,to:edge.to,minutes:edge.minutes,open:true}).collect();
    assert_eq!(unloading_trip(&scene),None,"the current market already accepts the load, so a tied zero-minute hub must not send it away");
}

#[test]
fn packed_sleep_purchase_cutoff_changes_the_bought_remedy() {
    let Shelved {mut scene,me,bandage,..}=shelf_scene();
    scene.content.remedies.iter_mut().find(|remedy|remedy.item==bandage).unwrap().kind=RemedyKind::SleepingDraught;
    scene.observers[me.index()].me.col=1_000;
    scene.observers[me.index()].me.stress=50;scene.observers[me.index()].me.stress_shaken=100;
    let buys=|scene:&Scene|offered(scene,me).iter().flat_map(|candidate|&candidate.acts).any(|act|matches!(act,Act::Buy {item,..} if *item==bandage));
    assert!(!buys(&scene));
    scene.content.agent_scoring.sleep_purchase_stress_share=500;
    assert!(buys(&scene));
}

#[test]
fn a_belt_is_hung_for_how_dangerous_the_place_is_believed_to_be() {
    let Shelved {mut scene,me,field,draught,bandage,slow,..}=shelf_scene();
    scene.observers[me.index()].me.col=10_000;
    let hung=|scene:&Scene|packing(scene,me,field).into_iter().find_map(|act|match act {Act::Belt {places}=>Some(places.into_iter().map(|place|place.kind).collect::<Vec<_>>()),_=>None}).unwrap_or_default();
    let bought=|scene:&Scene|packing(scene,me,field).into_iter().filter_map(|act|match act {Act::Buy {item,qty,..}=>Some((item,qty)),_=>None}).collect::<Vec<_>>();
    // A place believed no stronger than they are: the first two things of what anyone
    // carries and one more for going alone, one of each.
    believe(&mut scene,me,FactName::ZoneDanger,field,1);
    assert_eq!(hung(&scene),[draught,bandage,slow]);
    assert_eq!(bought(&scene),[(bandage,1),(slow,1)],"the draught they came with is enough of that");
    // Two levels above them: as far as the belt goes, and three of each.
    believe(&mut scene,me,FactName::ZoneDanger,field,3);
    assert_eq!(hung(&scene).len(),4);
    assert!(bought(&scene).iter().all(|(item,qty)|*qty==if *item==draught {2} else {3}),"{:?}",bought(&scene));
    // With nothing to spare, the belt is what they already hold.
    scene.observers[me.index()].me.col=0;
    assert_eq!((hung(&scene),bought(&scene)),(vec![draught],Vec::new()));
}

#[test]
fn an_antidote_is_packed_only_for_a_place_said_to_hold_venom_true_or_not() {
    let Shelved {mut scene,me,field,antidote,..}=shelf_scene();
    scene.observers[me.index()].me.col=10_000;
    believe(&mut scene,me,FactName::ZoneDanger,field,1);
    let packs_antidote=|scene:&Scene|packing(scene,me,field).iter().any(|act|matches!(act,Act::Buy {item,..} if *item==antidote));
    assert!(!packs_antidote(&scene),"nobody has said the place poisons");
    // Nothing in the fixture's field poisons: someone told it does packs one for nothing.
    believe(&mut scene,me,FactName::ZoneVenom,field,1);
    assert!(packs_antidote(&scene));
    believe(&mut scene,me,FactName::ZoneVenom,field,0);
    assert!(!packs_antidote(&scene));
}

#[test]
fn nobody_packs_from_anywhere_but_a_safe_place_and_nothing_is_packed_for_one() {
    let Shelved {mut scene,me,field,town,..}=shelf_scene();
    scene.observers[me.index()].me.col=10_000;
    assert!(packing(&scene,me,town).is_empty(),"going to a town asks for nothing");
    scene.observers[me.index()].me.location=field;
    assert!(packing(&scene,me,field).is_empty(),"there is nothing to pack from in a field");
}

#[test]
fn away_from_a_town_a_hurt_person_drinks_the_slow_draught_first_and_a_quick_one_only_when_the_last_has_passed() {
    let Shelved {mut scene,me,field,draught,slow,sick,..}=shelf_scene();
    scene.observers[me.index()].me.location=field;
    scene.observers[me.index()].me.hp=scene.observers[me.index()].me.hp_max/4;
    scene.observers[me.index()].me.larder.pantry.push(Graded {kind:slow,grade:2,qty:1});
    let drinks=|scene:&Scene|offered(scene,me).into_iter().flat_map(|candidate|candidate.acts).find_map(|act|match act {Act::Use {kind,..}=>Some(kind),_=>None});
    assert_eq!(drinks(&scene),Some(slow));
    scene.observers[me.index()].me.larder.pantry.retain(|held|held.kind!=slow);
    assert_eq!(drinks(&scene),Some(draught));
    scene.observers[me.index()].me.conditions.push(ConditionStatus {kind:sick,grade:1,until:scene.time.plus_minutes(90)});
    assert_eq!(drinks(&scene),None,"another on top of the last would do little");
    scene.observers[me.index()].me.conditions.clear();
    scene.observers[me.index()].me.hp=scene.observers[me.index()].me.hp_max;
    assert_eq!(drinks(&scene),None,"whoever is whole drinks nothing");
}

#[test]
fn economy_preparation_keeps_bed_and_meals_after_queued_purchases() {
    let Shelved {mut scene,me,field,bandage,..}=shelf_scene();
    scene.content.locations[0].inn_price=10;
    scene.content.leisure.day.keep_days=3;scene.content.leisure.day.meals_a_day=2;
    let bread=ItemKindId(u16::try_from(scene.content.items.len()).unwrap());
    scene.content.items.push(a2_content::ItemKindDef {id:bread,name:"bread".into(),kind:ItemKind::Food,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:4,sell_price:1,weapon_type:None, armor_slot: None});
    scene.content.vendors[0].stock.push(a2_content::VendorStockDef {item:bread,price:4});
    scene.content.resolve_runtime().unwrap();
    scene.observers[me.index()].me.col=104;
    believe(&mut scene,me,FactName::ZoneDanger,field,1);
    let initial=packing(&scene,me,field);
    assert_eq!(initial.iter().filter(|act|matches!(act,Act::Buy {..})).count(),1,"only one fifty-col remedy fits beyond the fifty-four-col keep");
    assert!(initial.iter().any(|act|matches!(act,Act::Buy {item,..} if *item==bandage)));
    let observed=scene.observation(me);
    let view=crate::view::AgentView::from_observation(&observed);
    let mut acts=vec![Act::Buy {vendor:VendorId(0),item:bread,qty:1}];
    pack(&Deliberation::new(&view,&scene.content),&scene.content,&Action::Travel {to:field},&mut acts);
    assert_eq!(acts.iter().filter(|act|matches!(act,Act::Buy {..})).count(),1,"a queued meal leaves only forty-six discretionary col, so no remedy is bought");
}


fn scan_sold_here(view:&AgentView<'_>,content:&Content,kind:RemedyKind)->Option<(VendorId,ItemKindId,u32)> {
    view.here.vendors.iter().flat_map(|vendor|vendor.stock.iter().map(move |quote|(vendor.vendor,quote)))
        .filter(|(_,quote)|content.remedy_kind(quote.kind)==Some(kind)).map(|(vendor,quote)|(quote.buy_price,quote.kind,vendor)).min().map(|(price,item,vendor)|(vendor,item,price))
}

#[test]
fn shelf_index_shop_choices_equal_the_raw_quote_scan_including_ties_and_live_kind_edits() {
    use a2_protocol::{VendorStatus,VendorStock};
    let Shelved {mut scene,me,draught,bandage,slow,..}=shelf_scene();
    for raw in 1..=2 {let mut vendor=scene.content.vendors[0].clone();vendor.id=VendorId(raw);vendor.name=format!("shop-{raw}");scene.content.vendors.push(vendor);}
    scene.content.resolve_runtime().unwrap();
    let mut observed=scene.observation(me);
    observed.here.vendors=vec![
        VendorStatus {vendor:VendorId(2),stock:vec![VendorStock {kind:draught,buy_price:30,sell_price:0},VendorStock {kind:slow,buy_price:0,sell_price:0},VendorStock {kind:ItemKindId(0),buy_price:0,sell_price:0}],buyback:Vec::new(),services:Vec::new()},
        VendorStatus {vendor:VendorId(1),stock:vec![VendorStock {kind:ItemKindId(7),buy_price:30,sell_price:0},VendorStock {kind:draught,buy_price:30,sell_price:0},VendorStock {kind:bandage,buy_price:30,sell_price:0}],buyback:Vec::new(),services:Vec::new()},
    ];
    let view=AgentView::from_observation(&observed);
    for kind in [RemedyKind::QuickDraught,RemedyKind::SlowDraught,RemedyKind::Bandage,RemedyKind::SleepingDraught] {
        assert_eq!(sold_here(&view,&scene.content,kind),scan_sold_here(&view,&scene.content,kind));
    }
    assert_eq!(sold_here(&view,&scene.content,RemedyKind::QuickDraught),Some((VendorId(1),draught,30)));
    assert_eq!(sold_here(&view,&scene.content,RemedyKind::SlowDraught),Some((VendorId(2),slow,0)));
    scene.content.remedies.iter_mut().find(|remedy|remedy.item==bandage).unwrap().kind=RemedyKind::SleepingDraught;
    scene.content.validate_runtime_cache().unwrap();
    assert_eq!(sold_here(&view,&scene.content,RemedyKind::SleepingDraught),scan_sold_here(&view,&scene.content,RemedyKind::SleepingDraught));
    observed.here.vendors.clear();let view=AgentView::from_observation(&observed);
    assert_eq!(sold_here(&view,&scene.content,RemedyKind::QuickDraught),None);
}

fn scan_brew(view:&Deliberation,content:&Content)->Option<Candidate> {
    use crate::instrumentation::{Stage,Reason as R};
    let chosen=content.recipes.iter().filter_map(|recipe|match recipe.makes {Made::Item(kind) if content.remedy(kind).is_some()=>Some((recipe,kind)),_=>None})
        .filter(|(recipe,_)|{
            if !view.gate(Stage::MakingRecipe,None,can_follow(view,content,recipe),R::UnknownRecipe) {return false;}
            let refusal=match station_here(view,recipe.station) {None=>Some(R::StationUnavailable),Some(fee) if fee>view.me.col=>Some(R::InsufficientCol),Some(_)=>None};
            view.note(Stage::MakingStationCandidate,None,refusal.map_or(Ok(()),Err));if refusal.is_some() {return false;}
            let short=shortfall(view,content,recipe);view.gate(Stage::MakingMaterials,None,short.total()==0,if short.fuel.iter().any(|amount|*amount>0) {R::MissingFuel}else {R::MissingKeys})
        })
        .map(|(recipe,kind)|(view.me.larder.pantry.iter().filter(|held|held.kind==kind).map(|held|u32::from(held.qty)).sum::<u32>(),recipe.id))
        .filter(|(held,_)|*held<u32::from(content.apothecary.shelf_stock)).min();
    chosen.filter(|_|view.me.party.is_none()&&view.me.raid.is_none()&&view.me.pack.used<view.me.pack.places)
        .map(|(_,recipe)|Candidate {score:content.agent_scoring.brew_remedy_priority,acts:Vec::new(),action:Some(Action::Make {recipe,item:None,patient:None,commission:None})})
}

#[test]
fn shelf_index_brew_candidates_and_diagnostic_counts_equal_the_full_recipe_scan() {
    use crate::agent::fixtures::{forge,recipe};
    use crate::instrumentation::{DecisionTallies,Tallies};
    use a2_base::Permille;
    use a2_content::{BookDef,Origin,RetiredId};
    use a2_protocol::{PartyStatus,RaidStatus,SkillStatus};
    let mut content=shelf_content();
    for (makes,fuel) in [(Made::Item(ItemKindId(3)),1),(Made::Item(ItemKindId(0)),0),(Made::Part(a2_base::Part::Fittings),0),(Made::Tempering {plus:1,success:Permille::ONE},0),(Made::Item(ItemKindId(2)),0),(Made::Item(ItemKindId(4)),0)] {recipe(&mut content,makes,fuel);}
    let book=ItemKindId(u16::try_from(content.items.len()).unwrap());let mut def=content.items[0].clone();def.id=book;def.name="shelf book".into();def.kind=ItemKind::Book;content.items.push(def);
    content.books.push(BookDef {item:book,craft:Some(SkillId(1)),teaches:vec![RecipeId(4)],facts:Vec::new(),min_proficiency:0,from:Origin::Shop(None),copies:None,price:Some(10)});
    content.retired.push(RetiredId::Item(ItemKindId(3)));
    let herb=ItemKindId(u16::try_from(content.items.len()).unwrap());let mut def=content.items[0].clone();def.id=herb;def.name="shelf herb".into();def.kind=ItemKind::Ingredient;def.attack=0;def.per_plus=0;def.max_plus=0;def.durability=0;content.items.push(def);
    content.ingredients.push(a2_content::IngredientDef {item:herb,group:Some(a2_content::FoodGroup::Greens),from:Origin::Forage(LocationId(1))});
    let scene=Scene::new(content);let mut initial=scene.observation(PlayerId(0));
    initial.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::new(400)});
    initial.me.making.recipes=vec![RecipeId(0),RecipeId(4),RecipeId(5)];initial.me.making.stocks[Stock::Hide.index()]=2;
    initial.here.life.stations=vec![forge()];initial.me.col=1000;initial.me.pack.places=6;initial.me.pack.used=0;
    for case in 0..16 {
        let mut content=scene.content.clone();let mut observed=initial.clone();
        match case {
            1=>observed.me.skills.retain(|skill|skill.skill!=SkillId(1)),
            2=>observed.me.making.recipes.clear(),
            3=>observed.here.life.stations.clear(),
            4=>observed.here.life.stations[0].fee=1001,
            5=>observed.me.making.stocks[Stock::Hide.index()]=0,
            6=>observed.me.larder.pantry=vec![Graded {kind:ItemKindId(3),grade:2,qty:4}],
            7=>content.apothecary.shelf_stock=0,
            8=>content.agent_scoring.brew_remedy_priority=-21,
            9=>observed.me.party=Some(PartyStatus {id:PartyId(0),suspended:false,leader:observed.me.id,members:vec![observed.me.id],next_action:None}),
            10=>observed.me.raid=Some(RaidStatus {id:RaidId(0),boss:BossId(0),leader:observed.me.id,members:vec![observed.me.id],next_action:None}),
            11=>observed.me.pack.used=observed.me.pack.places,
            12=>{content.recipes[0].ingredients=vec![(a2_content::IngredientNeed::Item(herb),1)];},
            13=>content.recipes[0].keys=vec![(book,1)],
            14=>content.apothecary.shelf_stock=2,
            // Somebody without the craft who was shown one of its recipes.
            15=>{observed.me.skills.retain(|skill|skill.skill!=SkillId(1));observed.me.making.handed_down=vec![a2_protocol::HandedDown {recipe:RecipeId(0),from:PlayerId(1),event:EventId(3),hands:1,cooked:false}];},
            _=>{},
        }
        let view=AgentView::from_observation(&observed);
        let mut actual_counts=DecisionTallies::default();let actual=candidates(&Deliberation::counted(&view,&content,Some(&actual_counts)),&content);
        let mut reference_counts=DecisionTallies::default();let reference:Vec<_>=scan_brew(&Deliberation::counted(&view,&content,Some(&reference_counts)),&content).into_iter().collect();
        assert_eq!(actual,reference,"candidate case {case}");
        let mut actual_tallies=Tallies::new(0);actual_tallies.merge(&mut actual_counts);
        let mut reference_tallies=Tallies::new(0);reference_tallies.merge(&mut reference_counts);
        assert_eq!(actual_tallies,reference_tallies,"diagnostic case {case}");
    }
}

/// Two hubs reach each other in no time, so a person at one could be sent to the other to unload and sent
/// straight back by a trip whose next stop is safe: arriving must do what the return came for.
#[test]
fn a_full_pack_is_emptied_where_it_can_be_whatever_the_trip_does_next() {
    use a2_base::SimTime;
    use a2_protocol::IntentionStatus;
    let mut scene=market_via_village();
    scene.observers[0].me.location=LocationId(2);
    scene.observers[0].mind.intention=Some(IntentionStatus {goal:0,method:MethodId(0),step:0,steps:vec![BoundStep::Action(Action::Travel {to:LocationId(0)})].try_into().unwrap(),last_step_at:SimTime::ZERO,assumptions:[].into(),utility:4000,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:Default::default()});
    assert_eq!(unloading_trip(&scene),None,"it is standing where the load can be shed");
    let acts=packing(&scene,PlayerId(0),LocationId(0));
    assert!(acts.contains(&Act::SellStock {vendor:VendorId(1),stock:Stock::Metal,amount:20}),"so it is shed, though the next stop is safe and nothing is packed for it: {acts:?}");
    assert!(only_shedding(&acts));
}
