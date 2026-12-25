use super::*;
use crate::tests::Fixture;

/// One of every kind, each naming the others and the shipped floor. The chest is
/// declared after the book that comes from it and the pastime after the trait that
/// enjoys it, so names resolve whatever the order.
const LIFE:&str=include_str!("sample.kdl");

/// The files of the shipped tree that hold a floor's life and the larder every floor
/// shares. The pastimes are not among them: the shipped traits name them.
const SHIPPED_LIFE:[&str;24]=["garden/crops.kdl","garden/produce.kdl","floors/1/gardens.kdl","floors/1/cookshops.kdl","floors/1/game.kdl","larder/game.kdl","apothecary/recipes.kdl","larder/staples.kdl","larder/dishes.kdl","larder/provisions.kdl","larder/favourites.kdl","larder/drinks.kdl","rules/world/furnishings.kdl","rules/world/parts.kdl","rules/world/library.kdl","rules/world/calendar.kdl",
    "floors/1/waters.kdl","floors/1/larder.kdl","floors/1/whimsy-larder.kdl","floors/1/workshop.kdl","floors/1/library.kdl","floors/1/dwellings.kdl","floors/1/lodgings.kdl","floors/1/town.kdl"];

/// The shipped tree with the sample in place of its own life: a town, a floor and a
/// draught have one entry each, so the sample's cannot stand beside the shipped ones.
fn declared(life:&str)->Fixture {
    let fixture=Fixture::new();
    let mut gone=Vec::new();
    for path in SHIPPED_LIFE {
        let text=std::fs::read_to_string(fixture.dir.join(path)).unwrap_or_else(|error|panic!("{path}: {error}"));
        gone.extend(text.lines().filter_map(|line|line.strip_prefix("item \"").and_then(|rest|rest.split_once('"')).map(|(name,_)|name.to_owned())));
        std::fs::remove_file(fixture.dir.join(path)).unwrap_or_else(|error|panic!("{path}: {error}"));
    }
    // A shop of the shipped tree stocks nothing the shipped life declared and this sample does not.
    for path in source::source_files(&fixture.dir).unwrap() {
        let text=std::fs::read_to_string(&path).unwrap();
        let kept:Vec<&str>=text.lines().filter(|line|!gone.iter().any(|name|line.trim_start().starts_with(&format!("stock \"{name}\" ")))).collect();
        if kept.len()!=text.lines().count() {std::fs::write(&path,kept.join("\n")+"\n").unwrap();}
    }
    std::fs::write(fixture.dir.join("life.kdl"),life).unwrap();fixture
}

#[test]
fn optional_life_fields_refuse_present_integers_outside_their_domain() {
    for number in ["9223372036854775808","18446744073709551615","4294967296","-1"] {
        let fixture=declared(&LIFE.replace("copies 2",&format!("copies {number}")));
        let error=crate::compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains("life.kdl")&&error.contains("copies"),"{error}");
    }
}

#[test]
fn dwelling_household_receipt_capacity_is_checked_at_the_native_boundary() {
    let accepted=declared(&LIFE.replace("beds 2","beds 64"));
    let mut pack=crate::compile(&accepted.dir).unwrap();
    assert_eq!(pack.dwellings[0].beds,64);
    pack.validate_runtime().unwrap();
    assert_eq!(a2_content::Content::from_bytes(&pack.to_bytes()).unwrap().dwellings[0].beds,64);
    pack.dwellings[0].beds=65;
    let error=pack.validate_runtime().unwrap_err();
    assert!(error.contains("Test Loft")&&error.contains("65")&&error.contains("64"),"{error}");
    let error=a2_content::Content::from_bytes(&pack.to_bytes()).unwrap_err().to_string();
    assert!(error.contains("Test Loft")&&error.contains("65")&&error.contains("64"),"{error}");
    pack.retired.push(a2_content::RetiredId::Location(pack.locations[0].id));
    let error=a2_content::Content::from_bytes(&pack.to_bytes()).unwrap_err().to_string();
    assert!(error.contains("Test Loft")&&error.contains("65")&&error.contains("64"),"{error}");
    let overlay=accepted.root.join("too-many-beds.kdl");
    std::fs::write(&overlay,"patch dwelling \"Test Loft\" { beds 65 }\n").unwrap();
    let error=crate::compile_with_overlays(&accepted.dir,&[overlay]).unwrap_err().to_string();
    assert!(error.contains("too-many-beds.kdl"),"{error}");
    assert!(error.contains("Test Loft")&&error.contains("65")&&error.contains("64"),"{error}");
    let refused=declared(&LIFE.replace("beds 2","beds 65"));
    let error=crate::compile(&refused.dir).unwrap_err().to_string();
    assert!(error.contains("life.kdl"),"{error}");
    assert!(error.contains("Test Loft")&&error.contains("65")&&error.contains("64"),"{error}");
}

#[test]
fn every_kind_of_a_floors_life_compiles_from_its_declaration_and_roundtrips() {
    use a2_content::stats::{ModifierDef,ModifierKind,Stat};
    let fixture=declared(LIFE);let pack=crate::compile(&fixture.dir).unwrap();
    let item=|name:&str|pack.items.iter().find(|def|def.name==name).unwrap_or_else(||panic!("item {name}")).id;
    let place=|name:&str|pack.locations.iter().find(|def|def.name==name).unwrap().id;
    let skill=|name:&str|pack.skills.iter().find(|def|def.name==name).unwrap().id;
    let condition=|name:&str|pack.conditions.iter().find(|def|def.name==name).unwrap().id;
    let recipe=|name:&str|pack.recipes.iter().find(|def|def.name==name).unwrap();
    let (pelt,fang,barley,grubs,perch,king,stew,ale,rod,bed,primer)=(item("Test Pelt"),item("Test Fang"),item("Test Barley"),item("Test Grubs"),item("Test Perch"),item("Test King"),item("Test Stew"),item("Test Ale"),item("Test Rod"),item("Test Bed"),item("Test Primer"));
    assert_eq!([fang,barley,stew,ale,rod,primer,bed].map(|id|pack.items[id.index()].kind),[ItemKind::Key,ItemKind::Ingredient,ItemKind::Food,ItemKind::Drink,ItemKind::Tool,ItemKind::Book,ItemKind::Furnishing]);
    assert_eq!(pack.materials,[MaterialDef {item:pelt,stock:Stock::Hide,worth:2}]);
    let wolf=pack.monsters.iter().find(|def|def.name=="Hill Wolf").unwrap().id;
    assert_eq!(pack.keys,[KeyDef {item:fang,from:Origin::Drop(wolf),harvest:Some(HarvestDef {part:"head".into(),state:HarvestState::Intact}),chance:Permille::new(80)}]);
    // The shipped bestiary keeps one ingredient of its own, beside the creature that carries it; the rest are the sample's.
    assert_eq!(pack.ingredients.iter().filter(|raw|!matches!(raw.from,Origin::Drop(_))).cloned().collect::<Vec<_>>(),[IngredientDef {item:barley,group:Some(FoodGroup::Grain),from:Origin::Shop(None)},
        IngredientDef {item:grubs,group:Some(FoodGroup::Bait),from:Origin::Forage(place("West Field"))}]);
    assert_eq!(pack.hazards.iter().filter(|hazard|hazard.item==barley||hazard.item==grubs).cloned().collect::<Vec<_>>(),[HazardDef {item:grubs,condition:condition("food-poisoned"),chance:None,prepare:None}]);
    assert_eq!(pack.fish,[FishDef {item:perch,named:false,strength:None,lore:None},FishDef {item:king,named:true,strength:Some(600),lore:Some("They say.".into())}]);
    assert_eq!(pack.waters,[WaterDef {id:WaterId(0),name:"Test Mere".into(),location:place("West Field"),hidden:true,describe:"A mere.".into(),stock_per_day:160,named_fish:Some(king),catches:vec![
        CatchDef {fish:perch,weight:980,min_proficiency:0,hours:None,weather:None,bait:None},CatchDef {fish:king,weight:20,min_proficiency:800,hours:Some((20,4)),weather:Some(Weather::Fog),bait:Some(pelt)}]}]);
    assert_eq!(pack.recipes.iter().filter(|def|def.name.starts_with("test-")).map(|def|(def.id,def.name.as_str())).collect::<Vec<_>>(),[(RecipeId(0),"test-make-haft"),(RecipeId(1),"test-cook-stew"),(RecipeId(2),"test-brew-ale"),(RecipeId(3),"test-make-rod")]);
    assert_eq!(*recipe("test-make-haft"),RecipeDef {id:RecipeId(0),name:"test-make-haft".into(),craft:skill("carpentry"),station:Station::Bench,tier:ItemRarity::Common,makes:Made::Part(Part::Haft),quantity:2,difficulty:30,minutes:40,
        fuel:vec![(Stock::Wood,4)],parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});
    let cooked=recipe("test-cook-stew");
    assert_eq!((cooked.craft,cooked.station,cooked.tier,cooked.makes,cooked.servings),(skill("cooking"),Station::Kitchen,ItemRarity::Uncommon,Made::Item(stew),Some(6)));
    assert_eq!(cooked.ingredients,[(IngredientNeed::Item(perch),2),(IngredientNeed::AnyOf(FoodGroup::Greens),1),(IngredientNeed::Item(barley),1)]);
    let brewed=recipe("test-brew-ale");
    assert_eq!((brewed.makes,brewed.quantity,brewed.batch_days,brewed.ages,brewed.needs_cask),(Made::Item(ale),4,4,true,true));
    let made=recipe("test-make-rod");
    assert_eq!((&made.fuel,&made.parts,&made.keys),(&vec![(Stock::Wood,30),(Stock::Fibre,8)],&vec![(Part::Fittings,1)],&vec![(fang,1)]));
    let chowder=ComfortFoodId(u16::try_from(pack.comfort_foods.iter().position(|dish|dish=="test chowder").unwrap()).unwrap());
    assert_eq!(pack.dishes,[DishDef {item:stew,savour:FoodGroup::Fish,price:Some(32),home_food:Some(chowder),genuine:false,keeps:false}]);
    assert_eq!(pack.drinks,[DrinkDef {item:ale,kind:DrinkKind::Ale,strength:250,heals:None}]);
    assert_eq!(pack.remedy(item("Herbal Draught")),Some(&a2_content::RemedyDef {item:item("Herbal Draught"),kind:a2_content::RemedyKind::QuickDraught,potency:1000,heals:150,eases:0,condition:None}));
    assert_eq!(pack.tools.iter().filter(|tool|tool.kind==ToolKind::Rod).cloned().collect::<Vec<_>>(),[ToolDef {fuel:None,burn_minutes:0,item:rod,kind:ToolKind::Rod,grade_shift:1,opens:vec![king]}]);
    assert_eq!(pack.furnishings,[FurnishingDef {item:bed,kind:FurnishingKind::Bed,comfort:1}]);
    assert_eq!(pack.books,[BookDef {item:primer,craft:Some(skill("cooking")),teaches:vec![RecipeId(1),RecipeId(3)],facts:vec!["Perch rise at dusk.".into()],min_proficiency:250,from:Origin::Chest(ChestId(0)),copies:Some(2),price:None}]);
    assert_eq!(pack.chests,[ChestDef {id:ChestId(0),name:"test-cache".into(),location:place("Hidden Hollow"),describe:"Under a stone.".into(),searching_min:380,book:Some(primer),key:Some(fang),gear:Some(item("Anneal Blade")),items:vec![ChestItem {item:pelt,quantity:3}],col:250}]);
    assert_eq!(pack.dwellings,[DwellingDef {id:DwellingId(0),name:"Test Loft".into(),location:place("Tolbana"),rung:DwellingRung::LetRoom,rent_weekly:Some(420),price:None,beds:2,comfort:3,features:vec![DwellingFeature::Bath,DwellingFeature::Larder],furnish_slots:4,describe:"A loft.".into(),drawback:"Cows.".into()}]);
    assert_eq!(pack.vistas,[VistaDef {id:VistaId(0),name:"Test Stone".into(),location:place("East Hills"),describe:"A stone.".into(),best_at:"fog".into()}]);
    assert_eq!(pack.towns,[TownDef {location:place("Tolbana"),tavern:"The Test Arms".into(),describe:"A room.".into(),house_dish:stew,house_drink:ale,bathhouse_fee:Some(15),brewhouse:true,kitchen_fee:6,market_day:Some(5),grocer_lacks:vec![barley],rooms:0}]);
    assert_eq!(pack.floor_lives,[FloorLifeDef {floor:1,weather:vec![(Weather::Clear,600),(Weather::Rain,400)],weather_note:"Mild.".into(),scarce:Some(Stock::Fibre),tempering_keys:vec![fang]}]);
    assert_eq!(pack.feast_days,[FeastDayDef {hunt:Some(FeastHuntDef {days:3,spawns:2000,experience:1500}),cook_off:None,id:FeastDayId(0),name:"test-midwinter".into(),title:"Midwinter".into(),day_of_year:45,describe:"The shortest day.".into(),served:stew}]);
    assert_eq!(pack.errands,[ErrandDef {id:ErrandId(0),name:"test-hides".into(),title:"Hides".into(),giver:place("Horunka"),summary:"Bring hides.".into(),needs:vec![(pelt,10),(perch,2)],reward_book:Some(primer),reward_ingredient:Some(barley),reward_key:Some(fang),reward_col:40}]);
    let hardy=pack.traits.iter().find(|def|def.name=="hardy").unwrap().id;
    let angling=pack.pastimes.iter().find(|def|def.name=="test-angling").unwrap();
    assert_eq!(*angling,PastimeDef {id:angling.id,name:"test-angling".into(),title:"Angling".into(),describe:"An hour.".into(),needs:Some(PastimeNeed::Water),fee:0,eases_per_hour:8,leaves:Some(condition("in-good-spirits")),company:Company::Either,liked_by:vec![(hardy,20)],also_gives:Some(PastimeGift::Skill(skill("fishing")))});
    let angler=pack.traits.iter().find(|def|def.name=="test-angler").unwrap();
    let modifier=|stat,kind,amount,per_level|ModifierDef {stat,kind,amount,per_level};
    assert_eq!(angler.modifiers,[modifier(Stat::Enjoys(angling.id),ModifierKind::Scale,60,true),modifier(Stat::EnjoysFood(FoodGroup::Fish),ModifierKind::Scale,20,false),modifier(Stat::AlcoholTolerance,ModifierKind::Flat,1,false)]);
    assert_eq!(angler.earned_by.as_deref(),Some("Twenty hours with a line in the water."));
    assert_eq!(pack,Content::from_bytes(&pack.to_bytes()).unwrap());
    let lock=std::fs::read_to_string(fixture.root.join("ids.lock")).unwrap();
    for line in ["water \"Test Mere\" 0","recipe \"test-make-rod\" 3","chest \"test-cache\" 0","dwelling \"Test Loft\" 0","vista \"Test Stone\" 0","feast-day \"test-midwinter\" 0","errand \"test-hides\" 0",&format!("pastime \"test-angling\" {}",angling.id.0)] {assert!(lock.lines().any(|known|known==line),"{line}");}
    assert!(!lock.contains("material \"Test Pelt\""),"a table keyed by an item has no ids of its own");
}

#[test]
fn key_items_can_be_named_fish_catches() {
    let fixture=declared(LIFE);
    let path=fixture.dir.join("life.kdl");
    let mut text=std::fs::read_to_string(&path).unwrap();
    text.push_str(r#"
item "Test Key Fish" {
    kind "key"
    rarity "epic"
    buy-price 0
    sell-price 0
}
key "Test Key Fish" {
    from how="fish" id="Test Key Pool"
    chance 1000
}
fish "Test Key Fish" {
    named #true
}
water "Test Key Pool" {
    location "West Field"
    describe "A deep pool."
    stock-per-day 1
    named-fish "Test Key Fish"
    catch "Test Key Fish" weight=1000 min-proficiency=950
}
"#);
    std::fs::write(path,text).unwrap();
    let pack=crate::compile(&fixture.dir).unwrap();
    let key=pack.items.iter().find(|item|item.name=="Test Key Fish").unwrap().id;
    let water=pack.waters.iter().find(|water|water.name=="Test Key Pool").unwrap();
    assert_eq!(pack.items[key.index()].kind,ItemKind::Key);
    assert!(pack.keys.iter().any(|entry|entry.item==key && entry.from==Origin::Fish(water.id)));
    assert!(pack.fish.iter().any(|entry|entry.item==key && entry.named));
    assert_eq!(water.named_fish,Some(key));
    assert_eq!(water.catches.len(),1);
    assert_eq!(water.catches[0].fish,key);
}

#[test]
fn counted_chest_item_rewards_are_unique_materials_with_positive_counts() {
    let fixture=declared(LIFE);
    let pack=crate::compile(&fixture.dir).unwrap();
    let mut zero=pack.clone();
    zero.chests[0].items[0].quantity=0;
    assert!(zero.validate_integrity().unwrap_err().contains("chest item rewards must be counted materials with positive quantities"));
    let fang=pack.items.iter().find(|item|item.name=="Test Fang").unwrap().id;
    let mut key=pack.clone();
    key.chests[0].items[0].item=fang;
    assert!(key.validate_integrity().unwrap_err().contains("chest item rewards must be counted materials with positive quantities"));
    let mut duplicate=pack;
    let reward=duplicate.chests[0].items[0].clone();
    duplicate.chests[0].items.push(reward);
    assert!(duplicate.validate_integrity().unwrap_err().contains("duplicate chest item reward"));
}

#[test]
fn harvested_game_and_garden_ingredients_keep_their_compiled_origins() {
    let fixture=Fixture::new();let pack=crate::compile(&fixture.dir).unwrap();
    let game=pack.ingredients.iter().find_map(|ingredient|match ingredient.from {Origin::Game(game)=>Some(game),_=>None}).expect("a game ingredient");
    assert_eq!(pack.game[game.index()].name,"Field Hare");
    assert!(pack.ingredients.iter().any(|ingredient|ingredient.from==Origin::Garden),"a crop ingredient keeps its garden origin");
}

#[test]
fn the_shipped_tree_has_the_crafts_and_the_life_of_its_first_floor() {
    let fixture=Fixture::new();let pack=crate::compile(&fixture.dir).unwrap();
    for name in a2_content::runtime::SkillName::ALL {assert!(pack.runtime.skill(*name).is_some(),"{name}");}
    assert_eq!(pack.skills.iter().map(|skill|skill.name.as_str()).collect::<Vec<_>>(),["combat","smithing","searching","tailoring","carpentry","cooking","mixing","fishing","first-aid","foraging","stalking","gardening"]);
    assert_eq!([pack.materials.len(),pack.keys.len(),pack.ingredients.len(),pack.fish.len(),pack.waters.len(),pack.recipes.len(),pack.dishes.len(),pack.drinks.len(),pack.tools.len(),pack.furnishings.len(),pack.books.len(),
        pack.chests.len(),pack.dwellings.len(),pack.vistas.len(),pack.towns.len(),pack.floor_lives.len(),pack.feast_days.len(),pack.errands.len(),pack.pastimes.len()],[10,8,54,16,4,169,112,26,6,25,18,8,27,2,3,1,5,3,18]);
    let lights:Vec<_>=pack.tools.iter().filter(|tool|tool.kind==ToolKind::Light).collect();
    assert_eq!(lights.iter().map(|tool|(tool.fuel.is_some(),tool.burn_minutes)).collect::<Vec<_>>(),[(false,180),(true,360)]);
    // A dish and a drink are each made by a recipe of their own, beside the recipes of the workshop.
    let makes=|kind:ItemKind|pack.recipes.iter().filter(|recipe|matches!(recipe.makes,Made::Item(item) if pack.items[item.index()].kind==kind)).count();
    assert_eq!((makes(ItemKind::Food),makes(ItemKind::Drink),makes(ItemKind::Consumable)),(pack.dishes.iter().filter(|dish|!dish.genuine).count(),pack.drinks.len(),pack.remedies.iter().filter(|def|!matches!(def.kind,a2_content::RemedyKind::Arrow|a2_content::RemedyKind::SlingStone)).count()),"every dish, drink and remedy has its recipe but ammunition, which is bought and recovered, and the genuine dishes of home, which are only found");
    assert!(pack.dishes.iter().filter(|dish|dish.genuine).all(|dish|dish.home_food.is_some()&&pack.items[dish.item.index()].rarity==ItemRarity::Epic&&pack.items[dish.item.index()].sell_price==0),"a genuine dish is an epic one that is some dish of home");
    let loved:std::collections::BTreeSet<_>=pack.backgrounds.iter().flat_map(|background|&background.comfort_foods).collect();
    assert!(loved.iter().all(|food|pack.dishes.iter().any(|dish|dish.genuine&&dish.home_food==Some(**food))),"every comfort food a background names has its genuine dish");
    // Every town has its tavern and its grocer, and each tavern sells its house drink; no shop sells a dish, so its house dish is cooked, not sold.
    for town in &pack.towns {
        let counters:Vec<_>=pack.vendors.iter().filter(|vendor|vendor.location==town.location && (vendor.name.ends_with("-tavern") || vendor.name.ends_with("-grocer"))).collect();
        assert_eq!(counters.len(),2,"{}",town.tavern);
        assert!(counters.iter().any(|vendor|vendor.name.ends_with("-tavern") && vendor.stock.iter().any(|stock|stock.item==town.house_drink)),"{}",pack.items[town.house_drink.index()].name);
        assert!(counters.iter().all(|vendor|vendor.stock.iter().all(|stock|stock.item!=town.house_dish)),"{}",pack.items[town.house_dish.index()].name);
    }
    // Tempering and the made limbs are recipes of the rules. They are in no book, as the plainest dishes and drinks and the plainest part of each craft that works materials are not, and so are known to whoever has the craft.
    assert_eq!(pack.recipes.iter().filter(|recipe|pack.bespoke(recipe)).count(),12);
    assert!(pack.recipes.iter().filter(|recipe|pack.bespoke(recipe)).all(|recipe|pack.trade_recipe(recipe)));
    let plainest:Vec<_>=pack.recipes.iter().filter(|recipe|pack.trade_recipe(recipe)&&!pack.bespoke(recipe)).collect();
    assert!(!plainest.is_empty()&&plainest.iter().all(|recipe|recipe.tier<ItemRarity::Rare&&match recipe.makes {Made::Item(item)=>matches!(pack.items[item.index()].kind,ItemKind::Food|ItemKind::Drink),Made::Part(_)=>true,Made::Tempering {..}=>false}),"only fare and parts are known untaught, and none of it rare");
    assert_eq!(plainest.iter().filter(|recipe|matches!(recipe.makes,Made::Part(_))).map(|recipe|recipe.name.as_str()).collect::<Vec<_>>(),["make-ash-haft","make-cord-grip","make-plain-fittings"],"a beginner at the bench, the loom or the forge has one thing to practise on before any book");
    assert_eq!((1..=9).map(|plus|pack.tempering(plus).map(|recipe|recipe.name.as_str())).collect::<Vec<_>>(),["temper-1","temper-2","temper-3","temper-4","temper-5","temper-6","temper-7","temper-8","temper-9"].map(Some));
}

#[test]
fn a_floors_life_is_refused_for_each_name_kind_and_sum_it_gets_wrong() {
    // Each case compiles a tree of its own, so they run side by side; a refusal that fails is raised again with its own message.
    let cases=[
        // A name that is the name of nothing.
        ("key \"Test Fang\" {","key \"Test Tooth\" {","unknown item Test Tooth"),
        ("id=\"Hill Wolf\"","id=\"Hill Dog\"","unknown monster Hill Dog"),
        ("id=\"West Field\"","id=\"West Fjord\"","unknown location West Fjord"),
        ("id=\"test-cache\"","id=\"test-stash\"","unknown chest test-stash"),
        ("from how=\"shop\"","from how=\"shop\" id=\"nobody\"","unknown vendor nobody"),
        ("from how=\"shop\"","from how=\"fish\" id=\"Test Pond\"","unknown water Test Pond"),
        ("from how=\"shop\"","from how=\"boss-part\" id=\"Nobody\"","unknown boss Nobody"),
        ("from how=\"shop\"","from how=\"quest\" id=\"test-chores\"","unknown errand test-chores"),
        ("from how=\"shop\"","from how=\"drop\"","from how=\"drop\" names its monster in id="),
        ("from how=\"shop\"","from how=\"theft\"","unknown source theft"),
        ("raw-risk \"food-poisoned\"","raw-risk \"plague\"","unknown person condition plague"),
        ("location \"West Field\"","location \"West Fjord\"","unknown location West Fjord"),
        ("craft \"mixing\"","craft \"whittling\"","unknown skill whittling"),
        ("in-book \"Test Primer\"","in-book \"Test Missing\"","unknown item Test Missing"),
        ("teaches \"test-make-rod\"","teaches \"test-make-net\"","unknown recipe test-make-net"),
        ("town \"Tolbana\" {","town \"Tolbanna\" {","unknown location Tolbanna"),
        ("giver \"Horunka\"","giver \"Horunkka\"","unknown location Horunkka"),
        ("leaves \"in-good-spirits\"","leaves \"elated\"","unknown person condition elated"),
        ("liked-by \"hardy\"","liked-by \"sturdy\"","unknown trait sturdy"),
        ("also-gives-skill \"fishing\"","also-gives-skill \"angling\"","unknown skill angling"),
        ("also-gives-skill \"fishing\"","also-gives-habit \"smoke\"","unknown habit smoke"),
        ("stat=\"enjoys:test-angling\"","stat=\"enjoys:test-boating\"","modifier names an unknown pastime or food group test-boating"),
        // A word that is on none of the closed lists.
        ("stock \"hide\"","stock \"stone\"","unknown stock stone"),
        ("state=\"intact\"","state=\"chewed\"","unknown harvest state chewed"),
        ("group \"grain\"","group \"gravel\"","unknown food group gravel"),
        ("weather=\"fog\"","weather=\"hail\"","unknown weather hail"),
        ("station \"cellar\"","station \"oven\"","unknown station oven"),
        ("tier \"rare\"","tier \"mythic\"","unknown item rarity mythic"),
        ("makes-part \"haft\"","makes-part \"handle\"","unknown part handle"),
        ("fuel \"fibre\" 8","fuel \"straw\" 8","unknown stock straw"),
        ("part \"fittings\" 1","part \"rivets\" 1","unknown part rivets"),
        ("ingredient-of \"greens\" 1","ingredient-of \"weeds\" 1","unknown food group weeds"),
        ("savour \"fish\"","savour \"fowl\"","unknown savour fowl"),
        ("kind \"ale\"","kind \"grog\"","unknown drink kind grog"),
        ("kind \"rod\"","kind \"net\"","unknown tool kind net"),
        ("kind \"bed\"","kind \"hammock\"","unknown furnishing kind hammock"),
        ("rung \"let-room\"","rung \"sublet\"","unknown dwelling rung sublet"),
        ("feature \"bath\"","feature \"pool\"","unknown dwelling feature pool"),
        ("weather \"clear\" 600","weather \"hail\" 600","unknown weather hail"),
        ("scarce \"fibre\"","scarce \"stone\"","unknown stock stone"),
        ("needs \"water\"","needs \"boat\"","unknown pastime need boat"),
        ("company \"either\"","company \"crowd\"","unknown company crowd"),
        // An item of the wrong kind for the table that names it.
        ("material \"Test Pelt\" {","material \"Test Fang\" {","material Test Fang: its item is of kind key, and this table is for material"),
        ("fish \"Test Perch\" {","fish \"Test Bed\" {","fish Test Bed: its item is of kind furnishing, and this table is for ingredient or key"),
        ("dish \"Test Stew\" {","dish \"Test Rod\" {","dish Test Rod: its item is of kind tool, and this table is for food"),
        ("remedy \"Herbal Draught\" {","remedy \"Test Rod\" {","remedy Test Rod: its item is of kind tool, and this table is for consumable"),
        ("kind \"book\"","kind \"material\"","book Test Primer: its item is of kind material, and this table is for book"),
        // A name that is the name of the wrong kind of thing.
        ("named-fish \"Test King\"","named-fish \"Test Perch\"","its named-fish Test Perch is not a fish that is named"),
        ("catch \"Test Perch\"","catch \"Test Barley\"","it catches Test Barley, which is not a fish"),
        ("bait=\"Test Pelt\"","bait=\"Test Barley\"","Test Barley is not a bait ingredient or a material"),
        ("key \"Test Fang\" 1","key \"Test Barley\" 1","it asks for the key Test Barley, which is not a key"),
        ("ingredient \"Test Perch\" 2","ingredient \"Test Bed\" 2","its ingredient Test Bed is not an ingredient, a fish, a key or a drink"),
        ("    teaches \"test-cook-stew\"\n","","recipe test-cook-stew: it is in-book Test Primer, which is not a book that teaches it"),
        ("opens \"Test King\"","opens \"Test Barley\"","it opens Test Barley, which is not a fish"),
        ("    book \"Test Primer\"\n","    book \"Test Bed\"\n","its book Test Bed is not a book"),
        ("    key \"Test Fang\"\n","    key \"Test Pelt\"\n","its key Test Pelt is not a key"),
        ("gear \"Anneal Blade\"","gear \"Test Bed\"","its gear Test Bed is not a weapon or armor"),
        ("house-dish \"Test Stew\"","house-dish \"Test Ale\"","its house-dish Test Ale is not a dish"),
        ("house-drink \"Test Ale\"","house-drink \"Test Stew\"","its house-drink Test Stew is not a drink"),
        ("grocer-lacks \"Test Barley\"","grocer-lacks \"Test Bed\"","its grocer lacks Test Bed, which is not an ingredient"),
        ("tempering-key \"Test Fang\"","tempering-key \"Test Pelt\"","its tempering-key Test Pelt is not a key"),
        ("served \"Test Stew\"","served \"Test Bed\"","it serves Test Bed, which is not a dish or a drink"),
        ("needs \"Test Pelt\" 10","needs \"Test Bed\" 10","it needs Test Bed, which is not a material, an ingredient, a fish or a key"),
        ("reward-book \"Test Primer\"","reward-book \"Test Bed\"","its reward-book Test Bed is not a book"),
        ("reward-ingredient \"Test Barley\"","reward-ingredient \"Test Bed\"","its reward-ingredient Test Bed is not an ingredient"),
        ("reward-key \"Test Fang\"","reward-key \"Test Pelt\"","its reward-key Test Pelt is not a key"),
        // Shares that do not come to the whole, and numbers off their range.
        ("weight=980","weight=900","water Test Mere: its catch weights add to 1000"),
        ("weather \"rain\" 400","weather \"rain\" 300","floor-life 1: its weather weights add to 1000"),
        ("chance 80","chance 1080","chance must be 0..1000"),
        ("from-hour=20 to-hour=4","from-hour=20","a catch gives from-hour and to-hour together"),
        ("from-hour=20 to-hour=4","from-hour=20 to-hour=24","a catch gives from-hour and to-hour together"),
        ("market-day 5","market-day 7","market-day is a day of the week"),
        ("floor-life \"1\" {","floor-life \"one\" {","a floor-life is named by its floor's number"),
        ("comfort 1","comfort 300","comfort is outside its valid range"),
        // What a recipe makes, and what a pastime gives.
        ("makes-part \"haft\" qty=2","makes-part \"haft\" qty=2\n    makes \"Test Bed\" qty=1","exactly one of makes, makes-part and tempers"),
        ("    makes \"Test Rod\" qty=1\n","","exactly one of makes, makes-part and tempers"),
        ("also-gives-skill \"fishing\"","also-gives-skill \"fishing\"\n    also-gives-habit \"alcohol\"","also-gives-skill or also-gives-habit, not both"),
        // A declaration that is not of its category's shape, or is made twice.
        ("    worth 2\n","","missing integer worth"),
        ("    describe \"A stone.\"\n","","missing string describe"),
        // What is said of a thing a person can hold is the codex pack's; the world pack refuses it.
        ("fish \"Test Perch\" {","fish \"Test Perch\" {\n    describe \"A perch.\"","unknown field describe"),
        ("    from how=\"chest\" id=\"test-cache\"\n","","missing field from"),
        ("worth 2","worth 2\n    weight 3","unknown field weight"),
        ("worth 2","worth 2\n    worth 3","duplicate field worth"),
        ("worth 2","worth \"two\"","worth takes one integer"),
        ("fuel \"wood\" 4","fuel \"wood\"","fuel takes one string and one integer"),
        ("weight=980 min-proficiency=0","weight=980","catch requires min-proficiency="),
        ("weight=980 min-proficiency=0","weight=980 min-proficiency=0 depth=3","unknown property depth on catch"),
        ("makes \"Test Rod\" qty=1","makes \"Test Rod\"","makes requires qty="),
        ("material \"Test Pelt\" {","material \"Test Pelt\" worth=2 {","material takes one name and no properties"),
        ("vista \"Test Stone\" {","vista \"Test Stone\" {\n    location \"East Hills\"\n    describe \"A stone.\"\n    best-at \"fog\"\n}\nvista \"Test Stone\" {","duplicate entity"),
        ("fish \"Test Perch\" {","fish \"Test Perch\" {\n}\nfish \"Test Perch\" {","duplicate entity"),
    ];
    crate::tests::each_in_parallel(&cases,|&(from,to,message)| {
        assert_eq!(LIFE.matches(from).count(),1,"`{from}` is written once");
        let fixture=declared(&LIFE.replacen(from,to,1));
        let error=crate::compile(&fixture.dir).expect_err(message).to_string();
        assert!(error.contains("life.kdl:") && error.contains(message),"{message}: {error}");
        assert!(!fixture.root.join("ids.lock").exists());
    });
}

#[test]
fn errands_accept_named_material_items_without_bulk_stock_mappings() {
    let life=LIFE.replace("needs \"Test Pelt\" 10","needs \"Test Pelt\" 10\n    needs \"Test Grit\" 3")+"\nitem \"Test Grit\" {\n    kind \"material\"\n    rarity \"common\"\n    buy-price 0\n    sell-price 0\n}\n";
    let fixture=declared(&life);
    let pack=crate::compile(&fixture.dir).unwrap();
    let grit=pack.items.iter().find(|item|item.name=="Test Grit").unwrap().id;
    assert!(!pack.materials.iter().any(|material|material.item==grit));
    assert!(pack.errands.iter().any(|errand|errand.needs.contains(&(grit,3))));
}

#[test]
fn an_overlay_patches_one_line_of_a_repeated_field_and_adds_another() {
    let fixture=declared(LIFE);let base=crate::compile(&fixture.dir).unwrap();
    let overlay=fixture.root.join("dearer.kdl");
    std::fs::write(&overlay,"patch recipe \"test-make-rod\" {\n    minutes 300\n    fuel \"wood\" 40\n    fuel \"bone\" 2\n}\npatch material \"Test Pelt\" { worth 3 }\n").unwrap();
    let patched=compile_with_overlays(&fixture.dir,&[overlay]).unwrap();
    let rod=patched.recipes.iter().find(|def|def.name=="test-make-rod").unwrap();
    assert_eq!((rod.minutes,&rod.fuel,rod.id),(300,&vec![(Stock::Wood,40),(Stock::Fibre,8),(Stock::Bone,2)],base.recipes.iter().find(|def|def.name=="test-make-rod").unwrap().id));
    assert_eq!(patched.materials[0].worth,3);
    assert_ne!(base.fingerprint(),patched.fingerprint());
}

#[test]
fn the_rules_of_keeping_house_are_one_block_and_are_refused_when_it_says_too_little_or_too_much() {
    let fixture=Fixture::new();let pack=crate::compile(&fixture.dir).unwrap();
    let rules=&pack.household;
    // Every bed and every rung has its terms, and a store grows with the rung.
    assert!(Lodging::ALL.iter().all(|bed|rules.bed(*bed).is_some()));
    let tenure=|rung|rules.tenure(rung).unwrap();
    assert_eq!([DwellingRung::LetRoom,DwellingRung::Lease,DwellingRung::Deed].map(|rung|tenure(rung).dues),[Dues::Each,Dues::Shared,Dues::Once]);
    assert!(tenure(DwellingRung::LetRoom).places<tenure(DwellingRung::Lease).places&&tenure(DwellingRung::Lease).places<tenure(DwellingRung::Deed).places);
    assert_eq!((rules.storing.iter().map(|storing|storing.kind).collect::<Vec<_>>(),rules.keeps.iter().map(|keeps|keeps.feature).collect::<Vec<_>>()),(vec![FurnishingKind::Chest,FurnishingKind::Shelf],vec![DwellingFeature::Larder,DwellingFeature::Cellar]));
    assert_eq!(rules.warm.map(|rule|pack.rel_rules[rule.index()].name.as_str()),Some("housemates"));
    assert!(pack.dwellings.iter().all(|dwelling|rules.tenure(dwelling.rung).is_some()));
    let path=fixture.dir.join("rules/world/household.kdl");
    let written=std::fs::read_to_string(&path).unwrap();
    for (from,to,message) in [
        ("bed \"rough\"","bed \"bunk\"","a household block says each bed and each tenure once"),
        ("tenure \"deed\"","tenure \"lease\"","a household block says each bed and each tenure once"),
        ("places stack=","places stack=0 stock=1 parts=1 // ","a place holds at least one of anything"),
        ("storing \"shelf\"","storing \"chest\"","a household block says each storing furnishing and each keeping feature once"),
        ("keeps \"larder\"","keeps \"bath\"","only a larder and a cellar keep a sort of thing"),
        ("evict-after ","evict-after 0 // ","evict-after is at least 1"),
        ("warm \"housemates\"","warm \"flatmates\"","flatmates"),
        ("household \"rules\"","household \"customs\"","a pack has one household block, named rules"),
    ] {
        assert!(written.contains(from),"{from}");
        std::fs::write(&path,written.replacen(from,to,1)).unwrap();
        let error=crate::compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains(message),"{from}: {error}");
    }
}

#[test]
fn pages_add_recipes_to_a_book_declared_elsewhere_and_are_refused_where_they_could_not() {
    const PAGES:&str="recipe \"test-knife\" {\n    craft \"smithing\"\n    station \"forge\"\n    tier \"common\"\n    makes \"Tolbana Iron Knife\" qty=1\n    difficulty 80\n    minutes 60\n    fuel \"metal\" 8\n    part \"grip\" 1\n    in-book \"The Apprentice's Hammer\"\n}\npages \"The Apprentice's Hammer\" {\n    teaches \"test-knife\"\n}\n";
    let fixture=Fixture::new();
    let before=crate::compile(&fixture.dir).unwrap();
    let hammer=|pack:&Content|{let item=pack.items.iter().find(|def|def.name=="The Apprentice's Hammer").unwrap().id;pack.books.iter().find(|def|def.item==item).unwrap().teaches.clone()};
    std::fs::write(fixture.dir.join("floors/1/pages.kdl"),PAGES).unwrap();
    let pack=crate::compile(&fixture.dir).unwrap();
    // The book teaches what it taught, in its own order, and then what the pages add.
    let added=pack.recipes.iter().find(|def|def.name=="test-knife").unwrap().id;
    assert_eq!(hammer(&pack).len(),hammer(&before).len()+1);
    assert_eq!(hammer(&pack).last(),Some(&added));
    for (from,to,message) in [
        ("teaches \"test-knife\"\n","teaches \"test-knife\"\n    teaches \"test-knife\"\n","The Apprentice's Hammer already teaches test-knife"),
        ("teaches \"test-knife\"","teaches \"test-spoon\"","unknown recipe test-spoon"),
        ("pages \"The Apprentice's Hammer\"","pages \"Tolbana Iron Knife\"","pages are of a book declared in this pack"),
        ("pages \"The Apprentice's Hammer\" {\n    teaches \"test-knife\"\n}\n","","it is in-book The Apprentice's Hammer, which is not a book that teaches it"),
        ("    teaches \"test-knife\"\n","    teaches \"test-knife\"\n    price 5\n","unknown field price"),
    ] {
        assert!(PAGES.contains(from),"{from}");
        std::fs::write(fixture.dir.join("floors/1/pages.kdl"),PAGES.replacen(from,to,1)).unwrap();
        let error=crate::compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains(message),"{message}: {error}");
    }
}

#[test]
fn relationship_rules_compile_and_roundtrip_with_native_receipts() {
    let fixture=Fixture::new();
    let pack=crate::compile(&fixture.dir).unwrap();
    assert_eq!(pack.relationships.date_minutes,90);
    assert_eq!(pack.relationships.familiarity,25);
    assert_eq!(pack.relationships.betrayal_trust,-180);
    assert_eq!(Content::from_bytes(&pack.to_bytes()).unwrap().relationships,pack.relationships);
    for kind in ["date-kept","wedding","intimacy-shared","fidelity-breached","affair-discovered","affair-accused","affair-denied","affair-confessed","reconciled","spouse-cared","separated","widowed","relationship-interrupted"] {
        let definition=pack.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap();
        assert_eq!(definition.schema,a2_content::runtime::ChronicleName::parse(kind).unwrap().native_schema());
    }
    let breach=pack.chronicle_kinds.iter().find(|definition|definition.name=="fidelity-breached").unwrap();
    assert_eq!(breach.schema.roles.iter().map(|role|role.name.as_str()).collect::<Vec<_>>(),["unfaithful","lover"]);
    assert!(breach.schema.decided_by.is_none());
    assert!(breach.schema.caused,"a breach cites its wedding");
    let bond=breach.schema.fields.iter().find(|field|field.name=="bond").unwrap();
    assert_eq!(bond.value_type,ChronicleValueType::Id(ChronicleDomain::Marriage));
    // Domains are appended: the kind of an incident came after marriages and moved nothing before it.
    assert_eq!(ChronicleDomain::ALL[ChronicleDomain::ALL.len()-2..],[(ChronicleDomain::Marriage,"marriage"),(ChronicleDomain::Incident,"incident")]);
    assert!(pack.domain_len(ChronicleDomain::Marriage).is_none());
}

#[test]
fn relationship_rules_reject_missing_invalid_and_duplicate_declarations() {
    for (from,to,message) in [
        ("date-minutes 90","date-minutes 0","durations must be positive"),
        ("faithfulness 750","faithfulness 1001","within 0..1000"),
        ("marriage-trust 100","marriage-trust 1001","within -1000..1000"),
        ("evidence-cap 8","evidence-cap 0","bounds and invitation lifetimes"),
        ("date-cost 10","date-cost 2147483648","expenses must fit a signed controller outcome"),
        ("wedding-cost 50","wedding-cost 2147483648","expenses must fit a signed controller outcome"),
        ("    date-cost 10\n","","missing integer date-cost"),
    ] {
        let fixture=Fixture::new();let path=fixture.dir.join("rules/world/relationships.kdl");
        let source=std::fs::read_to_string(&path).unwrap();assert!(source.contains(from));std::fs::write(path,source.replace(from,to)).unwrap();
        let error=crate::compile(&fixture.dir).unwrap_err().to_string();
        assert!(error.contains(message),"{error}");
    }
    let fixture=Fixture::new();let path=fixture.dir.join("rules/world/relationships.kdl");let source=std::fs::read_to_string(&path).unwrap();
    let start=source.find("relationships \"ordinary\" {").unwrap();let end=start+source[start..].find("\n}").unwrap()+2;
    std::fs::write(&path,format!("{}{}",&source[..start],&source[end..])).unwrap();
    assert!(crate::compile(&fixture.dir).unwrap_err().to_string().contains("require a relationships block"));
    let fixture=Fixture::new();let path=fixture.dir.join("rules/world/relationships.kdl");let source=std::fs::read_to_string(&path).unwrap();
    let start=source.find("relationships \"ordinary\" {").unwrap();let end=start+source[start..].find("\n}").unwrap()+2;
    std::fs::write(path,format!("{source}\n{}",source[start..end].replace("relationships \"ordinary\"","relationships \"second\""))).unwrap();
    assert!(crate::compile(&fixture.dir).unwrap_err().to_string().contains("one relationships block"));
}

#[test]
fn relationship_story_patterns_prove_their_positive_and_near_miss_fixtures() {
    let fixture=Fixture::new();let pack=crate::compile(&fixture.dir).unwrap();
    let tree=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let stories=crate::story::compile(&tree,&[],&pack).unwrap();
    let wedding=stories.definition.schemas.iter().find(|schema|schema.kind=="wedding").unwrap();
    let bond=wedding.fields.iter().find(|field|field.name=="bond").unwrap();
    assert_eq!(bond.value_type,a2_story::ValueType::Id("marriage".into()));
    for name in ["courtship-kept","marriage-declared","faithful-care","affair-learned","false-affair-accusation","reconciliation-after-confession","spouse-bereaved"] {
        assert!(stories.definition.patterns.iter().any(|pattern|pattern.name==name),"missing {name}");
    }
}

#[test]
fn an_overlay_takes_a_line_of_a_repeated_field_out_and_refuses_one_that_is_not_there() {
    let fixture=Fixture::new();
    let base=crate::compile(&fixture.dir).unwrap();
    let tavern=|pack:&a2_content::Content|pack.vendors.iter().find(|vendor|vendor.name=="town-of-beginnings-tavern").unwrap().stock.iter().map(|stock|pack.items[stock.item.index()].name.clone()).collect::<Vec<_>>();
    assert!(tavern(&base).contains(&"Warm Milk".to_owned()));
    let overlay=fixture.root.join("no-milk.kdl");
    std::fs::write(&overlay,"patch vendor \"town-of-beginnings-tavern\" {\n    stock \"Warm Milk\" remove=#true\n}\n").unwrap();
    let patched=crate::compile_with_overlays(&fixture.dir,&[overlay.clone()]).unwrap();
    let after=tavern(&patched);
    assert_eq!(after.len(),tavern(&base).len()-1);
    assert!(!after.contains(&"Warm Milk".to_owned()));
    // The same line twice has nothing left to take out the second time, and a single field cannot be removed.
    std::fs::write(&overlay,"patch vendor \"town-of-beginnings-tavern\" {\n    stock \"Warm Milk\" remove=#true\n    stock \"Warm Milk\" remove=#true\n}\n").unwrap();
    let error=crate::compile_with_overlays(&fixture.dir,&[overlay.clone()]).unwrap_err().to_string();
    assert!(error.contains("cannot remove stock"),"{error}");
    std::fs::write(&overlay,"patch vendor \"town-of-beginnings-tavern\" {\n    location remove=#true\n}\n").unwrap();
    assert!(crate::compile_with_overlays(&fixture.dir,&[overlay]).unwrap_err().to_string().contains("cannot remove location"));
}

/// The shipped first floor with one change made, compiled: the error it is refused with, if it is.
fn changed(file:&str,from:&str,to:&str)->std::result::Result<a2_content::Content,String> {
    let fixture=Fixture::new();
    fixture.replace(file,from,to);
    crate::compile(&fixture.dir).map_err(|error|error.to_string())
}

#[test]
fn a_hazard_carries_its_own_chance_and_a_step_that_takes_it_out_of_a_cooked_dish() {
    let pack=changed("larder.kdl","    group \"greens\"\n    from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\"\n","    group \"greens\"\n    from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"violent-sickness\" chance=400\n    prepare \"boil\"\n");
    // A dish of something that has to be boiled is made only by a recipe that boils it.
    let error=pack.unwrap_err();
    assert!(error.contains("hunters-stew")&&error.contains("Nepent Shoots")&&error.contains("boil"),"{error}");
    let fixture=Fixture::new();
    fixture.replace("larder.kdl","    group \"greens\"\n    from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\"\n","    group \"greens\"\n    from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"violent-sickness\" chance=400\n    prepare \"boil\"\n");
    fixture.replace("larder.kdl","    ingredient \"Nepent Shoots\" 2\n    ingredient \"Brown Cap Mushroom\" 1\n","    ingredient \"Nepent Shoots\" 2\n    step \"boil\"\n    ingredient \"Brown Cap Mushroom\" 1\n");
    let pack=crate::compile(&fixture.dir).unwrap();
    let item=|name:&str|pack.items.iter().find(|def|def.name==name).unwrap().id;
    let shoots=pack.hazard(item("Nepent Shoots")).unwrap();
    assert_eq!((pack.conditions[shoots.condition.index()].name.as_str(),shoots.chance,shoots.prepare),("violent-sickness",Some(400),Some(a2_content::Preparation::Boil)));
    let stew=pack.recipes.iter().find(|recipe|recipe.name=="hunters-stew").unwrap().id;
    assert!(pack.performs(stew,a2_content::Preparation::Boil));
    // A hazard with no chance of its own takes the pack's.
    let mutton=pack.hazard(item("Mutton")).unwrap();
    assert_eq!((mutton.chance,pack.hazard_chance(mutton)),(None,pack.fare.as_ref().unwrap().raw_risk));
    // A fish carries one like any ingredient.
    let eel=pack.hazard(item("River Eel")).unwrap();
    assert_eq!(pack.conditions[eel.condition.index()].name,"violent-sickness");
    let through=Fixture::new();
    through.replace("larder.kdl","from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\"\n","from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\"\n    prepare \"cook-through\"\n");
    through.replace("larder.kdl","    ingredient \"Nepent Shoots\" 2\n    ingredient \"Brown Cap Mushroom\" 1\n","    ingredient \"Nepent Shoots\" 2\n    step \"cook-through\"\n    ingredient \"Brown Cap Mushroom\" 1\n");
    let pack=crate::compile(&through.dir).unwrap();
    let shoots=pack.items.iter().find(|item|item.name=="Nepent Shoots").unwrap().id;
    assert_eq!(pack.hazard(shoots).unwrap().prepare,Some(a2_content::Preparation::CookThrough));
    let stew=pack.recipes.iter().find(|recipe|recipe.name=="hunters-stew").unwrap().id;
    assert!(pack.performs(stew,a2_content::Preparation::CookThrough));
    assert_eq!(pack,a2_content::Content::from_bytes(&pack.to_bytes()).unwrap());
}

#[test]
fn a_dish_soothes_passing_responses_with_its_own_ease_and_only_a_meal_eaten_at_its_table_soothes() {
    let fixture=Fixture::new();
    let pack=crate::compile(&fixture.dir).unwrap();
    let item=|name:&str|pack.items.iter().find(|def|def.name==name).unwrap().id;
    let mark=|name:&str|pack.traits.iter().find(|def|def.name==name).unwrap().id;
    let rows=|dish:&str|pack.soothes(item(dish)).map(|row|(row.mark,row.eases)).collect::<Vec<_>>();
    assert_eq!(rows("Barley Porridge"),[(mark("light-sleeper"),4)]);
    assert_eq!(rows("Butter and Sugar Toast"),[(mark("short-tempered"),6),(mark("unsteady"),6)]);
    assert_eq!(rows("Mushroom Soup"),[(mark("dreams-of-it"),8)]);
    assert!(rows("Black Bread").is_empty());
    // A dish that keeps travels and is eaten anywhere: it is no comfort of the table.
    let error=changed("provisions.kdl","    keeps #true\n","    keeps #true\n    soothes \"light-sleeper\" eases=4\n").unwrap_err();
    assert!(error.contains("only a dish cooked to be eaten at its table soothes"),"{error}");
    // A lasting mark is not a meal's to end; a gift of holding is not a mark at all.
    let error=changed("dishes.kdl","    soothes \"light-sleeper\" eases=4\n","    soothes \"a-leaver\" eases=4\n").unwrap_err();
    assert!(error.contains("a-leaver")&&error.contains("no passing nerve response"),"{error}");
    let error=changed("dishes.kdl","    soothes \"light-sleeper\" eases=4\n","    soothes \"clear-headed\" eases=4\n").unwrap_err();
    assert!(error.contains("no passing nerve response"),"{error}");
    let error=changed("dishes.kdl","    soothes \"light-sleeper\" eases=4\n","    soothes \"light-sleeper\" eases=0\n").unwrap_err();
    assert!(error.contains("eases= at least 1"),"{error}");
    let error=changed("dishes.kdl","    soothes \"light-sleeper\" eases=4\n","    soothes \"light-sleeper\"\n").unwrap_err();
    assert!(error.contains("eases"),"{error}");
    let error=changed("dishes.kdl","    soothes \"light-sleeper\" eases=4\n","    soothes \"light-sleeper\" eases=4\n    soothes \"light-sleeper\" eases=5\n").unwrap_err();
    assert!(error.contains("duplicate soothes light-sleeper"),"{error}");
    let error=changed("dishes.kdl","    soothes \"light-sleeper\" eases=4\n","    soothes \"no-such-mark\" eases=4\n").unwrap_err();
    assert!(error.contains("no-such-mark"),"{error}");
}

#[test]
fn a_step_must_prepare_something_and_a_hazard_must_be_written_whole() {
    let error=changed("staples.kdl","ingredient \"Barley\" {\n    group \"grain\"\n    from how=\"shop\"\n","ingredient \"Barley\" {\n    group \"grain\"\n    from how=\"shop\"\n    prepare \"soak\"\n").unwrap_err();
    assert!(error.contains("prepare asks for a raw-risk"),"{error}");
    let error=changed("larder.kdl","from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\"\n","from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\" chance=1001\n").unwrap_err();
    assert!(error.contains("chance must be 0..1000"),"{error}");
    let error=changed("larder.kdl","    ingredient \"Nepent Shoots\" 2\n    ingredient \"Brown Cap Mushroom\" 1\n","    ingredient \"Nepent Shoots\" 2\n    step \"dress\"\n    ingredient \"Brown Cap Mushroom\" 1\n").unwrap_err();
    assert!(error.contains("hunters-stew")&&error.contains("step dress prepares nothing"),"{error}");
    let error=changed("larder.kdl","    ingredient \"Nepent Shoots\" 2\n    ingredient \"Brown Cap Mushroom\" 1\n","    ingredient \"Nepent Shoots\" 2\n    step \"scald\"\n    ingredient \"Brown Cap Mushroom\" 1\n").unwrap_err();
    assert!(error.contains("unknown preparation step scald"),"{error}");
}


#[test]
fn fare_overlays_preserve_ration_bounds_departure_margin_and_named_seats() {
    let fixture=Fixture::new();
    let overlay=fixture.root.join("fare-boundaries.kdl");
    std::fs::write(&overlay,"patch fare { ration-fed 1000; ration-grade 5; ration-savour 0; plain-difficulty 1000; departure-margin 1440; seat \"home\" remove=#true; }").unwrap();
    let pack=crate::compile_with_overlays(&fixture.dir,&[overlay]).unwrap();
    let fare=pack.fare.as_ref().unwrap();
    assert_eq!((fare.ration_fed,fare.ration_grade,fare.ration_savour,fare.plain_difficulty,fare.departure_margin),(1000,5,0,1000,1440));
    assert_eq!(fare.seats,vec![a2_content::SeatPlace::Town,a2_content::SeatPlace::Wild]);
}

#[test]
fn new_fare_numbers_and_unknown_overlay_fields_fail_loudly() {
    let fixture=Fixture::new();
    let overlay=fixture.root.join("invalid-fare.kdl");
    for name in ["ration-fed","ration-grade","ration-savour","plain-difficulty","departure-margin"] {
        std::fs::write(&overlay,format!("patch fare {{ {name} 18446744073709551615; }}")).unwrap();
        let error=crate::compile_with_overlays(&fixture.dir,&[overlay.clone()]).unwrap_err().to_string();
        assert!(error.contains("invalid-fare.kdl")&&error.contains(name)&&error.contains("outside the signed integer range"),"{error}");
    }
    for row in ["unknown-budget 18446744073709551615","seat 18446744073709551615"] {
        std::fs::write(&overlay,format!("patch fare {{ {row}; }}")).unwrap();
        let error=crate::compile_with_overlays(&fixture.dir,&[overlay.clone()]).unwrap_err().to_string();
        assert!(error.contains("invalid-fare.kdl"),"{error}");
    }
}

#[test]
fn a_present_hazard_chance_cannot_fall_back_when_outside_its_integer_domain() {
    for chance in ["-1","65536","9223372036854775808","18446744073709551615"] {
        let error=changed("larder.kdl","from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\"\n",&format!("from how=\"drop\" id=\"Little Nepent\"\n    raw-risk \"food-poisoned\" chance={chance}\n")).unwrap_err();
        assert!(error.contains("larder.kdl")&&(error.contains("raw-risk")||error.contains("chance")),"{error}");
    }
}

#[test]
fn a_garden_dwelling_has_one_plot_and_a_crop_is_sown_from_its_own_seed_with_a_double_for_its_stray() {
    let fixture=Fixture::new();
    let pack=crate::compile(&fixture.dir).unwrap();
    assert!(!pack.garden.crops.is_empty()&&!pack.garden.plots.is_empty(),"the first floor has gardens and crops");
    pack.validate_garden().unwrap();
    // A garden dwelling without its plot is refused, and so is a plot on a dwelling with no garden.
    let mut lacking=pack.clone();
    let at=lacking.garden.plots.iter().position(|plot|matches!(plot.holder,a2_content::PlotHolder::Dwelling(_))).unwrap();
    lacking.garden.plots.remove(at);
    for (index,plot) in lacking.garden.plots.iter_mut().enumerate() {plot.id=PlotId(u16::try_from(index).unwrap());}
    assert!(lacking.validate_garden().unwrap_err().contains("has a garden and no plot"));
    let mut bare=pack.clone();
    let a2_content::PlotHolder::Dwelling(dwelling)=bare.garden.plots[at].holder else {unreachable!()};
    bare.dwellings[dwelling.index()].features.retain(|feature|*feature!=DwellingFeature::Garden);
    assert!(bare.validate_garden().is_err());
    // What comes up among a crop is a countryside double, not any ingredient.
    let mut stray=pack.clone();
    let plain=stray.garden.crops.iter().find(|crop|crop.stray.is_none()).unwrap().item;
    stray.garden.crops.iter_mut().find(|crop|crop.stray.is_some()).unwrap().stray.as_mut().unwrap().item=plain;
    assert!(stray.validate_garden().unwrap_err().contains("look-alike double"));
    // A seed sows one crop.
    let mut shared=pack.clone();
    let seed=shared.garden.crops[0].seed;shared.garden.crops[1].seed=seed;
    assert!(shared.validate_garden().is_err());
}

#[test]
fn a_garden_crop_and_its_poisonous_stray_can_form_a_lookalike_without_a_forage_effect() {
    let fixture=Fixture::new();
    fixture.replace("whimsy-larder.kdl","ingredient \"Grumble Radish\" {\n    group \"greens\"\n    from how=\"forage\" id=\"East Hills\"\n}","ingredient \"Grumble Radish\" {\n    group \"greens\"\n    from how=\"garden\"\n}");
    fixture.replace("whimsy-larder.kdl","ingredient \"Bitter Radish\" {\n    group \"greens\"\n    from how=\"forage\" id=\"East Hills\"\n}","ingredient \"Bitter Radish\" {\n    group \"greens\"\n    from how=\"garden\"\n}");
    fixture.replace("whimsy-larder.kdl","    location \"East Hills\"\n    hours 0 23\n    rule \"ends-hangover\"\n","    location \"Horunka\"\n    hours 0 23\n");
    let pack=crate::compile(&fixture.dir).unwrap();
    let item=|name:&str|pack.items.iter().find(|item|item.name==name).unwrap().id;
    let potato=find(&pack,"Grumble Radish");
    assert_eq!(pack.ingredients.iter().find(|ingredient|ingredient.item==potato.item).unwrap().from,a2_content::Origin::Garden);
    assert!(pack.small_rule(potato.item).is_none());
    assert_eq!(pack.items[potato.lookalike.as_ref().unwrap().item.index()].name,"Bitter Radish");
    assert_eq!(pack.ingredients.iter().find(|ingredient|ingredient.item==item("Bitter Radish")).unwrap().from,a2_content::Origin::Garden);
    pack.validate_garden().unwrap();
    assert_eq!(pack,a2_content::Content::from_bytes(&pack.to_bytes()).unwrap());

    fn find<'a>(pack:&'a a2_content::Content,name:&str)->&'a a2_content::FindDef {pack.countryside.finds.iter().find(|find|pack.items[find.item.index()].name==name).unwrap()}
}

#[test]
fn a_forage_find_does_not_require_a_small_item_effect() {
    let fixture=Fixture::new();
    let mut pack=crate::compile(&fixture.dir).unwrap();
    let item=pack.countryside.finds.iter().find(|find|pack.ingredients.iter().any(|ingredient|ingredient.item==find.item&&matches!(ingredient.from,a2_content::Origin::Forage(_)))&&pack.countryside.rules.iter().any(|rule|rule.item==find.item)).unwrap().item;
    pack.countryside.rules.retain(|rule|rule.item!=item);
    pack.validate_countryside().unwrap();
}

#[test]
fn poisonous_lookalikes_have_no_cooked_dish_and_cannot_enter_food_recipes() {
    let fixture=Fixture::new();
    let mut pack=crate::compile(&fixture.dir).unwrap();
    let double=pack.items.iter().find(|item|item.name=="Wet Cap").unwrap().id;
    let group=pack.ingredients.iter().find(|ingredient|ingredient.item==double).unwrap().group;
    assert_eq!(group,Some(a2_content::FoodGroup::Mushroom));
    pack.ingredients.iter_mut().find(|ingredient|ingredient.item==double).unwrap().group=None;
    assert!(pack.validate_countryside().unwrap_err().contains("a non-food ingredient must be a poisonous look-alike"));
    pack.ingredients.iter_mut().find(|ingredient|ingredient.item==double).unwrap().group=group;
    let find=pack.countryside.finds.iter_mut().find(|find|find.lookalike.as_ref().is_some_and(|lookalike|lookalike.item==double)).unwrap();
    let lookalike=find.lookalike.as_mut().unwrap();
    lookalike.outcome=a2_content::LookAlikeOutcome::Poisonous;
    assert_eq!(lookalike.cooked_dish(),None);
    let recipe_id=pack.recipes.iter().find(|recipe|recipe.name=="wet-cap-fritters").unwrap().id;
    pack.recipes[recipe_id.index()].ingredients[0].0=IngredientNeed::AnyOf(a2_content::FoodGroup::Mushroom);
    assert!(pack.validate_countryside().unwrap_err().contains("a poisonous look-alike must not have a food group"));
    pack.ingredients.iter_mut().find(|ingredient|ingredient.item==double).unwrap().group=None;
    pack.validate_countryside().unwrap();
    let mut pack=a2_content::Content::from_bytes(&pack.to_bytes()).unwrap();
    assert_eq!(pack.food_group(double),None);
    pack.recipes[recipe_id.index()].ingredients[0].0=IngredientNeed::Item(double);
    assert!(pack.validate_countryside().unwrap_err().contains("cannot be used in a food or drink recipe"));
    assert!(!pack.sound_in(recipe_id,double));
    let part=pack.recipes.iter().find(|recipe| matches!(recipe.makes,Made::Part(_))).expect("a part recipe");
    assert!(pack.sound_in(part.id,double),"a part is not swallowed, so nothing in it is a hazard");
}

#[test]
fn common_ground_plots_name_a_location_and_are_not_town_allotments() {
    let fixture=Fixture::new();
    let path=fixture.dir.join("floors/1/gardens.kdl");
    let text=std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path,format!("{text}\nplot \"West Field Commons\" {{\n    location \"West Field\"\n    commons #true\n    area 2\n    soil \"clay\"\n}}\n")).unwrap();
    let mut pack=crate::compile(&fixture.dir).unwrap();
    let commons=pack.garden.plots.iter().find(|plot|plot.name=="West Field Commons").unwrap();
    assert_eq!(commons.holder,a2_content::PlotHolder::Commons);
    assert_eq!(pack.locations[commons.location.index()].name,"West Field");
    pack.validate_garden().unwrap();
    let roundtrip=a2_content::Content::from_bytes(&pack.to_bytes()).unwrap();
    assert!(roundtrip.garden.plots.iter().any(|plot|plot.name=="West Field Commons"&&plot.holder==a2_content::PlotHolder::Commons));
    let allotment=pack.garden.plots.iter_mut().find(|plot|matches!(plot.holder,a2_content::PlotHolder::Town {..})).unwrap();
    allotment.holder=a2_content::PlotHolder::Town {rent:0};
    assert!(pack.validate_garden().unwrap_err().contains("must name a town and charge rent"));
}

#[test]
fn a_plot_cannot_be_both_a_dwelling_garden_a_town_allotment_and_common_ground() {
    let fixture=Fixture::new();
    let path=fixture.dir.join("floors/1/gardens.kdl");
    let text=std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path,format!("{text}\nplot \"Nowhere\" {{\n    dwelling \"Hollow Farm\"\n    location \"Horunka\"\n    rent 3\n    area 2\n    soil \"clay\"\n}}\n")).unwrap();
    let error=crate::compile(&fixture.dir).unwrap_err().to_string();
    assert!(error.contains("a plot is a dwelling garden"),"{error}");
}

#[test]
fn a_towns_cellars_give_its_drinks_a_character_and_brewing_has_one_set_of_rules() {
    let fixture=Fixture::new();
    let pack=crate::compile(&fixture.dir).unwrap();
    assert_eq!((pack.brewing.cask_cups,pack.brewing.cask_hire,pack.brewing.keeps_days),(12,1,6));
    let town=|name:&str|LocationId(u16::try_from(pack.locations.iter().position(|place|place.name==name).unwrap()).unwrap());
    assert!(pack.cellars.iter().any(|cellar|cellar.town==town("Tolbana")&&cellar.favours==DrinkKind::Ale&&cellar.grade==1&&!cellar.says.is_empty()));
    let ale=pack.recipes.iter().find(|recipe|recipe.name=="tolbana-black-ale").unwrap();
    assert_eq!((pack.cellar_character(town("Tolbana"),ale),pack.cellar_character(town("Horunka"),ale),pack.cellar_character(town("Town of Beginnings"),ale)),(1,-1,0),"the same ale is better in one town and worse in another");
    let tea=pack.recipes.iter().find(|recipe|recipe.name=="hill-tea").unwrap();
    assert_eq!(pack.cellar_character(town("Tolbana"),tea),0,"a cellar's character is for the kind of drink it favours");
    for (file,from,to,said) in [("1/town.kdl","favours \"ale\" grade=1 says","favours \"ale\" grade=0 says","one to four grades"),("1/town.kdl","favours \"ale\" grade=1 says","favours \"beer\" grade=1 says","unknown drink kind"),
        ("brewing.kdl","cask-cups 12","cask-cups 0","cask-cups"),("brewing.kdl","spoil 150","spoil 1001","chances")] {
        let error=changed(file,from,to).unwrap_err();
        assert!(error.contains(said),"{error}");
    }
}

#[test]
fn a_drink_is_an_ingredient_only_of_a_drink_mixed_at_once() {
    let fixture=Fixture::new();
    let pack=crate::compile(&fixture.dir).unwrap();
    let item=|name:&str|pack.items.iter().find(|item|item.name==name).unwrap().id;
    let (punch,cider)=(item("Cider Punch"),item("Rough Cider"));
    let recipe=pack.mixed_to_order(punch).expect("a punch is mixed to order");
    assert_eq!(recipe.ingredients.first().map(|(need,_)|*need),Some(IngredientNeed::Item(cider)),"the drink it is mixed from comes first, so its grade is the punch's main making");
    assert!(pack.mixed_to_order(cider).is_none(),"what stands in a cask is stocked, never mixed to order");
    assert!(pack.mixed_to_order(item("Green Tea")).is_some(),"a kitchen drink is mixed to order");
    // A drink laid down to stand takes no drink.
    let error=changed("drinks.kdl","ingredient \"Hops\" 1","ingredient \"Rough Cider\" 1").unwrap_err();
    assert!(error.contains("is a drink, which goes only into a drink mixed at once without a cask"),"{error}");
}
