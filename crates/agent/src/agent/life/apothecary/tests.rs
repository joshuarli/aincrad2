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
fn believe(scene:&mut Scene,id:PlayerId,name:FactName,place:LocationId,value:i32) {scene.believe(id,name,u32::from(place.0),0,value);}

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
    content.ingredients.push(a2_content::IngredientDef {item:herb,group:a2_content::FoodGroup::Greens,from:Origin::Forage(LocationId(1)),raw_risk:None});
    let scene=Scene::new(content);let mut initial=scene.observation(PlayerId(0));
    initial.me.skills.push(SkillStatus {slot:1,skill:SkillId(1),proficiency:Permille::new(400)});
    initial.me.making.recipes=vec![RecipeId(0),RecipeId(4),RecipeId(5)];initial.me.making.stocks[Stock::Hide.index()]=2;
    initial.here.life.stations=vec![forge()];initial.me.col=1000;initial.me.pack.places=6;initial.me.pack.used=0;
    for case in 0..15 {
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
