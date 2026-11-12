//! Authored content and subjective status fixtures for daily life decisions.
use a2_base::ids::*;
use a2_base::{Permille, SimTime, Stock};
use a2_content::*;
use a2_protocol::*;
fn resolver_pack()->Content {
    let mut c=Content::empty("fixture");
    c.tuning.player_upgrade_success_base=500;c.tuning.player_upgrade_skill_divisor=2;c.tuning.smithing_success_gain_multiplier=2;c.tuning.conflicting_evidence_divisor=2;c.tuning.misinformation_trust_divisor=5;c.tuning.encounter_group_danger_after=2;c.tuning.encounter_group_danger_cap=2;
    c.tuning.hp_base=200;c.tuning.hp_per_level=40;c.tuning.xp_first_level=1000;c.tuning.xp_growth=1150;c.tuning.encounter_xp=1000;c.tuning.max_episode_minutes=360;
    c.tuning.rest_full_hp_minutes=360;c.tuning.rest_fatigue_per_hour=150;
    c.tuning.belief_limit=256;c.tuning.relationship_limit=64;c.tuning.confidence_tell=600;
    c.tuning.default_potion_below=350;c.tuning.default_retreat_below=250;
    c.tuning.trait_drift_limit=200;
    c.population.gender_weights=vec![(a2_base::Gender::Man,1),(a2_base::Gender::Woman,1)];c.population.count=2;c.population.wallet=300;c.population.start=LocationId(0);
    c.population.weapon=ItemKindId(0);
    c.population.combat_skill=SkillId(0);c.names=vec!["One".into(),"Two".into()];c.give_blank_background();
    c.locations=vec![LocationDef {id:LocationId(0),name:"Town".into(),kind:LocationKind::Town,safe:true,level_min:0,level_max:0,hidden:false,difficulty:0,inn_price:10,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false},LocationDef {id:LocationId(1),name:"Field".into(),kind:LocationKind::Field,safe:false,level_min:1,level_max:3,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:Vec::new(),monument:false}];
    c.edges=vec![EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(1),minutes:20,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always}];
    c.items=vec![ItemKindDef {id:ItemKindId(0),name:"Weapon".into(),kind:ItemKind::Weapon, rarity:a2_content::ItemRarity::Common,attack:20,defense:0,per_plus:4,max_plus:6,durability:100,heal:0,buy_price:100,sell_price:25, weapon_type: None, armor_slot: None},ItemKindDef {id:ItemKindId(1),name:"Potion".into(),kind:ItemKind::Consumable, rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:150,buy_price:50,sell_price:12, weapon_type: None, armor_slot: None}];
    c.curves.push(CurveDef {id:CurveId(0),name:"proposal-commercial-by-greed".into(),curve:a2_base::Curve::new(&[(0,0),(1000,0)]).unwrap()});c.curves.push(CurveDef {id:CurveId(1),name:"proposal-exchange-surplus".into(),curve:a2_base::Curve::new(&[(-1000,-1000),(0,0),(1000,1000)]).unwrap()});
    for (name,points) in [("gossip-worth-by-price",vec![(0,0),(40,2000),(120,6000)]),("gossip-stake-by-relevance",vec![(0,0),(1000,2000)])] {c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&points).unwrap()});}
    c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"trust-factor".into(),curve:a2_base::Curve::new(&[(-1000,0),(0,600),(1000,1000)]).unwrap()});
    c.rel_rules.push(RelRuleDef {id:RelRuleId(0),name:"conversation".into(),trust:0,affinity:10,respect:0,familiarity:10,memory:false});
    c.skills=vec![SkillDef {id:SkillId(0),name:"combat".into()},SkillDef {id:SkillId(1),name:"smithing".into()},SkillDef {id:SkillId(2),name:"searching".into()}];
    c.vendors=vec![VendorDef {id:VendorId(0),name:"Vendor".into(),location:LocationId(0),smith:false,stock:vec![VendorStockDef {item:ItemKindId(1),price:50}]}];
    c
}

pub(crate) mod fixture {
    use a2_base::ids::*;
    use a2_content::stats::ConditionSlot;
    use a2_content::*;

    pub(crate) struct Table {
        pub fed:ConditionId, pub peckish:ConditionId, pub hungry:ConditionId,
        pub alert:ConditionId, pub withdrawal:ConditionId, pub tipsy:ConditionId, pub drunk:ConditionId, pub craving:ConditionId, pub homesick:ConditionId,
        pub alcohol:HabitId, pub caffeine:HabitId,
        /// Plain grain fare; the house's fish dish, which is also the dish of home; a rare dish.
        pub bread:ItemKindId, pub chowder:ItemKindId,
        /// A stimulant, an ale of strength 250, the house's cider of strength 300, and a small beer of 100.
        pub coffee:ItemKindId, pub ale:ItemKindId, pub cider:ItemKindId, pub beer:ItemKindId,
        /// An ingredient that is a risk raw, and one that is not.
        pub loin:ItemKindId, pub cress:ItemKindId,
        pub tavern:VendorId,
    }
    pub(crate) const PRICES:[(u16,u32);8]=[(0,4),(1,20),(2,90),(3,10),(4,12),(5,14),(7,3),(8,4)];

    /// What a tavern laid in `at` sells, and two ingredients it does not.
    pub(crate) struct Served { pub bread:ItemKindId, pub chowder:ItemKindId, pub coffee:ItemKindId, pub ale:ItemKindId, pub cider:ItemKindId, pub loin:ItemKindId, pub cress:ItemKindId, pub beer:ItemKindId, pub tavern:VendorId }
    /// Adds the food and drink and the tavern in `at` that sells them, under whatever
    /// rules for eating the pack has. `risk` is what the loin may bring on eaten raw.
    pub(crate) fn serve(content:&mut Content,at:LocationId,risk:Option<ConditionId>)->Served {
        let first=u16::try_from(content.items.len()).unwrap();
        for (index,(name,kind,rarity)) in [("Bread",ItemKind::Food,ItemRarity::Common),("Chowder",ItemKind::Food,ItemRarity::Uncommon),("Feast",ItemKind::Food,ItemRarity::Rare),("Coffee",ItemKind::Drink,ItemRarity::Common),("Ale",ItemKind::Drink,ItemRarity::Common),("Cider",ItemKind::Drink,ItemRarity::Common),("Loin",ItemKind::Ingredient,ItemRarity::Common),("Cress",ItemKind::Ingredient,ItemRarity::Common),("Small Beer",ItemKind::Drink,ItemRarity::Common)].into_iter().enumerate() {
            content.items.push(ItemKindDef {id:ItemKindId(first+u16::try_from(index).unwrap()),name:name.into(),kind,rarity,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso)});
        }
        let item=|index:u16|ItemKindId(first+index);
        let (bread,chowder,feast,coffee,ale,cider,loin,cress,beer)=(item(0),item(1),item(2),item(3),item(4),item(5),item(6),item(7),item(8));
        if content.comfort_foods.is_empty() {content.comfort_foods.push("rice".into());}
        content.dishes.extend([(bread,FoodGroup::Grain,None),(chowder,FoodGroup::Fish,Some(ComfortFoodId(0))),(feast,FoodGroup::RedMeat,None)].map(|(item,savour,home_food)|DishDef {item,savour,price:None,home_food,genuine:false,keeps:false}));
        content.drinks.extend([(coffee,DrinkKind::Stimulant,0),(ale,DrinkKind::Ale,250),(cider,DrinkKind::Cider,300),(beer,DrinkKind::Ale,100)].map(|(item,kind,strength)|DrinkDef {item,kind,strength,heals:None}));
        content.ingredients.extend([(loin,FoodGroup::RedMeat),(cress,FoodGroup::Greens)].map(|(item,group)|IngredientDef {item,group:Some(group),from:Origin::Shop(None)}));
        content.hazards.extend(risk.map(|condition|a2_content::HazardDef {item:loin,condition,chance:None,prepare:None}));
        let tavern=VendorId(u16::try_from(content.vendors.len()).unwrap());
        content.vendors.push(VendorDef {id:tavern,name:"Tavern".into(),location:at,smith:false,stock:PRICES.iter().map(|&(index,price)|VendorStockDef {item:item(index),price}).collect()});
        content.towns.push(TownDef {location:at,tavern:"The Table".into(),describe:String::new(),house_dish:chowder,house_drink:cider,bathhouse_fee:None,brewhouse:false,kitchen_fee:0,market_day:None,grocer_lacks:Vec::new(),rooms:0});
        Served {bread,chowder,coffee,ale,cider,loin,cress,beer,tavern}
    }

    pub(crate) fn lay(content:&mut Content)->Table {
        let mut condition=|name:&str,slot:Option<ConditionSlot>,lasts_minutes:u16,graded:bool,then:Option<ConditionId>|{
            let id=ConditionId(u16::try_from(content.conditions.len()).unwrap());
            content.conditions.push(ConditionDef {id,name:name.into(),title:name.into(),slot,describe:name.into(),lasts_minutes,graded,modifiers:Vec::new(),in_a_fight:None,then});
            id
        };
        let hungry=condition("hungry",Some(ConditionSlot::Meal),1440,false,None);
        let peckish=condition("peckish",Some(ConditionSlot::Meal),240,false,Some(hungry));
        let fed=condition("well-fed",Some(ConditionSlot::Meal),600,true,Some(peckish));
        let poisoned=condition("food-poisoned",Some(ConditionSlot::Meal),360,false,None);
        let fish_savour=condition("fish-savour",None,600,true,None);
        let grain_savour=condition("grain-savour",None,600,true,None);
        let alert=condition("alert",Some(ConditionSlot::Stimulant),240,false,None);
        let jittery=condition("jittery",Some(ConditionSlot::Stimulant),180,false,None);
        let withdrawal=condition("caffeine-withdrawal",Some(ConditionSlot::Stimulant),480,false,None);
        let hungover=condition("hungover",Some(ConditionSlot::Drink),480,false,None);
        let drunk=condition("drunk",Some(ConditionSlot::Drink),240,false,Some(hungover));
        let tipsy=condition("tipsy",Some(ConditionSlot::Drink),180,false,None);
        let craving=condition("craving",Some(ConditionSlot::Mood),360,false,None);
        let homesick=condition("homesick",Some(ConditionSlot::Mood),720,false,None);
        let mut habit=|name:&str,gain_per_use:u16,without:ConditionId,dry_days_to_clear:u16|{
            let id=HabitId(u16::try_from(content.habits.len()).unwrap());
            content.habits.push(HabitDef {id,name:name.into(),title:name.into(),describe:name.into(),gain_per_use,fade_per_day:10,tolerance_at:400,dependence_at:700,without,dry_days_to_clear});
            id
        };
        let alcohol=habit("alcohol",50,craving,3);
        let caffeine=habit("caffeine",100,withdrawal,3);
        let Served {bread,chowder,coffee,ale,cider,loin,cress,beer,tavern}=serve(content,LocationId(0),Some(poisoned));
        content.fare=Some(FareDef {fed,arrive_grade:2,ration_fed:600,ration_grade:3,ration_savour:500,plain_difficulty:0,seats:vec![a2_content::SeatPlace::Town,a2_content::SeatPlace::Home,a2_content::SeatPlace::Wild],floor:hungry,raw:peckish,savours:vec![(FoodGroup::Fish,fish_savour),(FoodGroup::Grain,grain_savour)],last_meals:3,repeat_savour:500,raw_risk:250,game_chance:0,shop_grade:2,house_grade:3,homesick,comfort_grade:3,fine_grade:5,favourite_multiple:10,favourite_odds:0,
            alert,jittery,caffeine,tipsy,drunk,alcohol,drinking_age:20,tolerance:1000,tipsy_share:250,habit_tolerance:1500,slip_chance:1000,loose_proposals:200,
            eat_score:600,cup_score:300,drink_score:400,fed_margin:120,departure_margin:480,meal_budget:50,cup_budget:20,drink_budget:100,reserve_meals:2,cup_from:360,cup_until:720,cup_habit:300,cup_ambition:600,evening_from:1140,drink_sociability:600,drink_stress:40});
        Table {fed,peckish,hungry,alert,withdrawal,tipsy,drunk,craving,homesick,alcohol,caffeine,bread,chowder,coffee,ale,cider,beer,loin,cress,tavern}
    }
}

    pub(crate) const TOWN:LocationId=LocationId(0);
    pub(crate) const HOLLOW:LocationId=LocationId(2);
    pub(crate) const HIDE:ItemKindId=ItemKindId(2);
    pub(crate) const IRON:ItemKindId=ItemKindId(3);
    pub(crate) const AMBER:ItemKindId=ItemKindId(4);
    pub(crate) const IRONWORK:ItemKindId=ItemKindId(5);
    pub(crate) const PAGE:ItemKindId=ItemKindId(6);
    pub(crate) const MEAT:ItemKindId=ItemKindId(7);
    pub(crate) const PRIMER:ItemKindId=ItemKindId(8);
    pub(crate) const SMITHING:SkillId=SkillId(1);
    pub(crate) const SEARCHING:SkillId=SkillId(2);
    pub(crate) const FALCHION:RecipeId=RecipeId(0);
    pub(crate) const BLADE:RecipeId=RecipeId(1);
    pub(crate) const TEMPER:RecipeId=RecipeId(2);

    /// The shared fixture with something of everything bulk, keys, books and chests
    /// have: two kinds of bulk, a key found in a hollow, a chest there holding both
    /// copies of a book that asks for the key, a primer a shop sells, an errand that
    /// pays in the primer, and a town that trades in bulk.
    pub(crate) fn materials_pack()->Content {
        let mut content=resolver_pack();
        content.population.count=3;content.names.push("Three".into());
        content.tuning.copy_guide_minutes=30;
        let field=content.locations[1].clone();
        content.locations.push(LocationDef {id:HOLLOW,name:"Hollow".into(),..field});
        content.edges.push(EdgeDef {id:EdgeId(1),from:TOWN,to:HOLLOW,minutes:30,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});
        let thing=|id:ItemKindId,name:&str,kind:ItemKind,sell:u32|ItemKindDef {id,name:name.into(),kind,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:sell*2,sell_price:sell,weapon_type:None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso)};
        content.items.extend([thing(HIDE,"Boar Hide",ItemKind::Material,5),thing(IRON,"Kobold Iron",ItemKind::Material,20),thing(AMBER,"Hollow Amber",ItemKind::Key,60),thing(IRONWORK,"Kobold Ironwork",ItemKind::Book,40),
            thing(PAGE,"Blank Page",ItemKind::Page,2),thing(MEAT,"Boar Meat",ItemKind::Ingredient,3),thing(PRIMER,"The Apprentice's Hammer",ItemKind::Book,30)]);
        content.materials=vec![MaterialDef {item:HIDE,stock:Stock::Hide,worth:1},MaterialDef {item:IRON,stock:Stock::Metal,worth:4}];
        content.keys.push(KeyDef {item:AMBER,from:Origin::Find(HOLLOW),harvest:None,chance:Permille::ONE});
        content.ingredients.push(IngredientDef {item:MEAT,group:Some(FoodGroup::RedMeat),from:Origin::Drop(MonsterId(0))});
        let recipe=|id:RecipeId,name:&str,keys:Vec<(ItemKindId,u16)>|RecipeDef {id,name:name.into(),craft:SMITHING,station:Station::Forge,tier:ItemRarity::Common,makes:Made::Part(Part::Fittings),quantity:1,difficulty:0,minutes:30,fuel:Vec::new(),parts:Vec::new(),keys,ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false};
        content.recipes=vec![recipe(FALCHION,"a fang-edged falchion",vec![(AMBER,1)]),recipe(BLADE,"a plain blade",Vec::new())];
        content.books=vec![BookDef {item:IRONWORK,craft:Some(SMITHING),teaches:vec![FALCHION],facts:Vec::new(),min_proficiency:300,from:Origin::Chest(ChestId(0)),copies:Some(2),price:None},
            BookDef {item:PRIMER,craft:Some(SMITHING),teaches:vec![BLADE],facts:Vec::new(),min_proficiency:0,from:Origin::Shop(Some(VendorId(0))),copies:None,price:Some(240)}];
        content.chests.push(ChestDef {id:ChestId(0),name:"root-cache".into(),location:HOLLOW,describe:String::new(),searching_min:300,book:Some(IRONWORK),key:Some(AMBER),gear:None,items:Vec::new(),col:250});
        content.errands.push(ErrandDef {id:ErrandId(0),name:"hides".into(),title:"Hides for the Tanner".into(),giver:TOWN,summary:String::new(),needs:vec![(HIDE,10)],reward_book:Some(PRIMER),reward_ingredient:None,reward_key:None,reward_col:40});
        content.stock_markets.push(StockMarketDef {location:TOWN,prices:[20,34,10,26,32]});
        content.materials_rules=MaterialsDef {stock_spread:750,stock_swing:150,game_grades:[0,1000,0,0,0],third_slot_level:6,chest_notice:1000,lesson_minutes:60,lesson_fee:60,loan_minutes:120,
            order_days:2,order_markup:3000,order_offer:300,book_resale:600,purchase_share:500,hunt_hours:2,leaning:600,errand_grade:3,apprenticeship:Default::default()};
        // The first tempering: four hides and a bar of iron, as so much of their stocks.
        content.recipes.push(RecipeDef {makes:Made::Tempering {plus:1,success:Permille::ONE},fuel:vec![(Stock::Hide,4),(Stock::Metal,4)],..recipe(TEMPER,"a first tempering",Vec::new())});
        for (name,args,value) in [("stock-price",vec![FactType::Location,FactType::Stock],FactType::Col),("key-source",vec![FactType::Item],FactType::Location),("chest-unopened",vec![FactType::Chest],FactType::Bool),("player-skill",vec![FactType::Player,FactType::Skill],FactType::Proficiency)] {
            content.facts.push(FactKindDef {id:FactKindId(u16::try_from(content.facts.len()).unwrap()),name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:10,lie_allowed:true,truth:Some(name.into()),track:false,floor:1,cap:16});
        }
        // What a person weighing a journey reads: nobody in this world is put off by a place they do not know.
        for name in ["risk-levels-by-boldness","uncertainty-danger-by-travel-minutes"] {content.curves.push(CurveDef {id:CurveId(u16::try_from(content.curves.len()).unwrap()),name:name.into(),curve:a2_base::Curve::new(&[(0,0),(1000,0)]).unwrap()});}
        for name in ["taught-me","commitment-kept","commitment-broken","fair-trade","refused-my-proposal","withdrew-in-advance"] {
            content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:100,familiarity:10,memory:false});
        }
        content
    }

    pub(crate) fn shelf_content()->Content {
        let mut c=resolver_pack();
        for name in ["draught-sick","salved"] {c.conditions.push(ConditionDef {id:ConditionId(u16::try_from(c.conditions.len()).unwrap()),name:name.into(),title:name.into(),slot:None,describe:String::new(),lasts_minutes:90,graded:name=="salved",modifiers:Vec::new(),in_a_fight:None,then:None});}
        c.items[1].heal=0;
        let shelf=[(RemedyKind::QuickDraught,1000,150,None),(RemedyKind::Bandage,1000,0,None),(RemedyKind::SlowDraught,1000,220,None),(RemedyKind::Antidote,1000,0,None),(RemedyKind::Salve,1000,0,Some(ConditionId(1))),(RemedyKind::Poultice,1000,0,None),(RemedyKind::QuickDraught,1500,150,None),(RemedyKind::SmokePot,1000,0,None)];
        for (at,(kind,potency,heals,condition)) in shelf.into_iter().enumerate() {
            let item=ItemKindId(u16::try_from(at+1).unwrap());
            if at>0 {c.items.push(ItemKindDef {id:item,name:format!("remedy-{at}"),kind:ItemKind::Consumable,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:50,sell_price:12,weapon_type:None, armor_slot: None});c.vendors[0].stock.push(VendorStockDef {item,price:50});}
            c.remedies.push(RemedyDef {item,kind,potency,heals,eases:0,condition});
        }
        c.household.places=PlacesDef {stack:10,stock:20,parts:5,remedy:3};
        c.apothecary=ApothecaryDef {pack_places:6,pack_per_carry:1,belt_places:4,draught_sick:Some(ConditionId(0)),sick_share:300,sleep_habit:None,per_grade:150,kit_places:2,kit_units:1,units_per_danger:1,far_minutes:90,loot_room:2,spend_share:1000,
            carries:vec![RemedyKind::QuickDraught,RemedyKind::Bandage,RemedyKind::SlowDraught,RemedyKind::SmokePot],against_venom:vec![RemedyKind::Antidote],drink_below:500,shelf_stock:4,saved_below:250,aid_node:None,aid_step:250,aid_care:100,aid_mends:100,aid_speed:100,aid_gain:15,aid_devotion:0};
        c.population.kit=vec![(ItemKindId(1),1)];
        c.tuning.assumption_confidence=500;
        for name in ["zone-danger","zone-venom"] {c.facts.push(FactKindDef {id:FactKindId(u16::try_from(c.facts.len()).unwrap()),name:name.into(),args:vec![FactType::Location],value:if name=="zone-venom" {FactType::Bool} else {FactType::Level},secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:Some(name.into()),track:false,floor:1,cap:64});}
        c
    }

/// Each observer owns only their subjective status. Tests author perceptions directly.
pub(super) struct Scene { pub content: Content, pub observers: Vec<Observation>, pub time: SimTime, next_item: u32 }
impl Scene {
    pub fn new(mut content: Content) -> Self {
        content.resolve_runtime().expect("fixture functions resolve");
        let observers=(0..content.population.count).map(|index| {
            let mut actor=crate::agent::fixtures::view();
            actor.me.id=PlayerId(u32::from(index));actor.me.level=1;actor.me.col=300;
            actor.me.hp=240;actor.me.hp_max=240;actor.me.location=LocationId(0);
            actor.me.skills[0].proficiency=Permille::new(50);
            actor.me.weapon=Some(EquipmentStatus {item:ItemId(u32::from(index)),kind:ItemKindId(0),plus:0,durability:100,grade:0});
            actor.mind.traits.clear();actor.beliefs.clear();actor.here.inn=Some(InnQuote {fee:10,minutes:360});
            actor
        }).collect();
        let next_item=u32::from(content.population.count);
        Scene {content,observers,time:SimTime::ZERO,next_item}
    }
    pub fn observation(&self,id:PlayerId)->Observation {
        let mut actor=self.observers[id.index()].clone();
        actor.time=Clock {day:self.time.day(),minute_of_day:self.time.minute_of_day()};
        let at=actor.me.location;actor.here.location=at;
        actor.here.players=self.observers.iter().filter(|other|other.me.id!=id&&other.me.location==at).map(|other|PerceivedPlayer {joining_party:None,mark:Default::default(),rank:None,spouse:None,gender:other.me.gender,age:other.me.sheet.age,group:None, asked_turnback:false,nerve_band:0,player:other.me.id,level:other.me.level,weapon:other.me.weapon.clone(),party:None,raid:None,missing_parts:Vec::new(),hurt:Default::default()}).collect();
        actor.here.routes=self.content.edges.iter().filter(|edge|!edge.hidden).filter_map(|edge| {
            let to=if edge.from==at {edge.to} else if edge.to==at {edge.from} else {return None;};
            Some(RouteStatus {fee:if edge.minutes==0 {self.content.hub_travel_fee(at,to).expect("instant routes connect paid floor hubs")}else{0},to,minutes:edge.minutes})
        }).collect();
        actor.here.vendors=self.content.vendors.iter().filter(|vendor|vendor.location==at).map(|vendor| {
            let mut stock:Vec<_>=vendor.stock.iter().map(|quote|VendorStock {kind:quote.item,buy_price:u32::from(quote.price),sell_price:0}).collect();
            for book in &self.content.books {if matches!(book.from,Origin::Shop(Some(shop)) if shop==vendor.id)&&let Some(price)=book.price {stock.push(VendorStock {kind:book.item,buy_price:u32::from(price),sell_price:0});}}
            VendorStatus {vendor:vendor.id,stock,buyback:Vec::new(),services:Vec::new()}
        }).collect();
        actor.here.life.market=self.content.stock_markets.iter().find(|market|market.location==at).map(|market| {
            let buy=market.prices.map(u32::from);
            let sell=buy.map(|price|u32::try_from(a2_base::fixed::mul_div(i64::from(price),1000-i64::from(self.content.materials_rules.stock_spread),1000)).unwrap());
            StockQuotes {buy,sell}
        });
        actor.here.quest_givers=self.content.errands.iter().filter(|errand|errand.giver==at).map(|errand| {
            let quest=self.content.errand_quest(errand.id);
            actor.me.quests.iter().find(|task|task.quest==quest).cloned().unwrap_or_else(||self.task(quest,false,false))
        }).collect();
        actor
    }
    pub fn task(&self,quest:QuestId,accepted:bool,completed:bool)->QuestStatus {
        let (location,kind,qty,reward)=if let Some(errand)=self.content.errand(quest) {
            (errand.giver,errand.needs[0].0,errand.needs[0].1,errand.reward_book.unwrap_or(ItemKindId(0)))
        } else {let def=&self.content.quests[quest.index()];(def.location,def.needs,def.quantity,def.reward)};
        QuestStatus {quest,description:String::new(),location,needs:ItemRequirement {kind,qty},reward,accepted,completed}
    }
    pub fn mark_task(&mut self,id:PlayerId,quest:QuestId,completed:bool) {
        let task=self.task(quest,!completed,completed);self.observers[id.index()].me.quests.push(task);
    }
    pub fn learn_recipe(&mut self,id:PlayerId,recipe:RecipeId) {
        let recipes=&mut self.observers[id.index()].me.making.recipes;recipes.push(recipe);recipes.sort();recipes.dedup();
    }
    pub fn add_stock(&mut self,id:PlayerId,stock:Stock,amount:u16) {self.observers[id.index()].me.making.stocks[stock.index()]+=amount;}
    pub fn hold_stack(&mut self,id:PlayerId,kind:ItemKindId,qty:u16) {
        self.observers[id.index()].me.inventory.push(InventoryEntry {item:None,kind,qty,plus:0,durability:0,grade:0});
    }
    pub fn hold_unique(&mut self,id:PlayerId,kind:ItemKindId)->ItemId {
        let item=ItemId(self.next_item);self.next_item+=1;
        self.observers[id.index()].me.inventory.push(InventoryEntry {item:Some(item),kind,qty:1,plus:0,durability:0,grade:0});item
    }
    pub fn know_occupation(&mut self,id:PlayerId,other:PlayerId,occupation:CareerId) {
        let actor=&mut self.observers[id.index()];
        if let Some(known)=actor.relationships.iter_mut().find(|known|known.player==other) {known.occupation=Some(occupation);return;}
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,player:other,affinity:0,trust:0,respect:0,familiarity:Permille::ZERO,friend:false,memories:Vec::new(),seen:None,dead:false,occupation:Some(occupation)});
    }
    pub fn believe(&mut self,id:PlayerId,name:a2_content::runtime::FactName,a:u32,b:u32,value:i32) {
        let fact=FactRef {kind:self.content.runtime.fact(name).expect("fixture fact resolves"),a,b};
        let beliefs=&mut self.observers[id.index()].beliefs;beliefs.retain(|held|held.fact!=fact);
        beliefs.push(BeliefStatus {retained_confidence:Permille::ONE,evidence:Default::default(),fact,value,confidence:Permille::ONE,source:BeliefSource::Observed,hops:0,learned:self.time,last_confirmed:self.time});
        beliefs.sort_by_key(|held|(held.fact.kind,held.fact.a,held.fact.b));
    }
    /// An authored pending lesson message, without running a resolver.
    pub fn offered_lesson(&mut self,from:PlayerId,to:PlayerId,proposal:Proposal) {
        self.observers[to.index()].inbox.push(InboxMessage {id:MessageId(0),from,time:self.time,content:MessageContent::Proposal(proposal),via:None,appeal:0});
    }
    /// An authored exchange proposal is visible to both parties before acceptance.
    pub fn exchange(&mut self,from:PlayerId,to:PlayerId,proposal:Proposal,accepted:bool) {
        let Proposal::Exchange {give,want,at,window}=&proposal else {panic!("fixture expects an exchange");};
        let commitment=CommitmentStatus {id:CommitmentId(0),proposer:from,recipient:to,proposal:proposal.clone(),state:if accepted {CommitmentState::Active}else{CommitmentState::Proposed},obligations:vec![
            ObligationStatus {player:from,duty:ObligationDuty::Give {goods:give.clone()},state:ObligationState::Pending},
            ObligationStatus {player:to,duty:ObligationDuty::Give {goods:want.clone()},state:ObligationState::Pending}],offered_items:Vec::new(),window:Some(window.clone()),location:Some(*at)};
        for id in [from,to] {self.observers[id.index()].commitments=vec![commitment.clone()];}
    }
}
