use super::*;
use a2_content::runtime::SkillName;
fn world()->World {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=4;
    let battle=a2_cardinal::battle::compile_battle(&root).unwrap();
    let mut world=World::new(&content,&battle,42);world.queue.retain(|_,event|!matches!(event,crate::state::EventKind::Wake {..}|crate::state::EventKind::DayStart));world.decision_queue.clear();world
}
/// The condition eating a double brings on, as the content says.
fn harm_of(world:&World,double:ItemKindId)->ConditionId {world.content.countryside.finds.iter().filter_map(|find|find.lookalike.as_ref()).find(|row|row.item==double).map(|row|row.harm).expect("a double that harms")}
fn time_at(day:u32,hour:u8)->SimTime {SimTime(day*1440+u32::from(hour)*60-a2_base::time::T0_MINUTE_OF_DAY)}
fn item(world:&World,name:&str)->ItemKindId {world.content.items.iter().find(|item|item.name==name).unwrap().id}
#[test]
fn a_find_is_available_only_at_its_authored_hour_and_weather() {
    let mut world=world();let milk=item(&world,"Moon Milk");
    let find=world.content.countryside.finds.iter().find(|find|find.item==milk).unwrap();let at=find.location;
    world.time=time_at(1,12);assert!(!world.countryside_forageable(at).contains(&milk));
    world.time=time_at(1,22);assert!(world.countryside_forageable(at).contains(&milk));
    let plum=item(&world,"Thunder Plum");let find=world.content.countryside.finds.iter().find(|find|find.item==plum).unwrap().clone();
    world.time=time_at(1,7);assert!(!world.countryside_forageable(find.location).contains(&plum));
    // Storm is yesterday's rain after wind or rain, rather than a new weather token.
    world.time=time_at(3,7);world.weather_history=[Some(Weather::Rain),Some(Weather::Wind)];
    assert!(world.after_weather(AfterWeather::Storm));assert!(world.countryside_forageable(find.location).contains(&plum));
    world.time.0+=6*60;assert!(!world.countryside_forageable(find.location).contains(&plum));
}
#[test]
fn the_trained_eye_leaves_the_double_and_the_beginner_can_take_it() {
    let mut world=world();let cap=item(&world,"Giggle Cap");let me=PlayerId(0);
    let double=world.content.countryside.finds.iter().find(|find|find.item==cap).unwrap().lookalike.as_ref().unwrap().item;
    for row in &mut std::sync::Arc::make_mut(&mut world.content).countryside.finds {if row.item==cap {row.lookalike.as_mut().unwrap().chance=1000;}}
    let mut rng=world.chance_stream(crate::rng::RngTag::Forage,0,0);
    assert_eq!(world.identify_find(me,cap,0,&mut rng),double);
    assert_eq!(world.players[0].larder.countryside.tally.mistakes,1);
    assert_eq!(world.identify_find(me,cap,1000,&mut rng),cap);
    assert_eq!(world.players[0].larder.countryside.tally.doubles_spotted,1);
}
#[test]
fn named_foods_keep_their_rules_and_failed_consumption_changes_nothing() {
    let mut world=world();let me=PlayerId(0);let apple=item(&world,"Big Apple");let radish=item(&world,"Grumble Radish");let chestnut=item(&world,"Peeled Chestnut");
    assert_eq!(world.content.item_places(apple,2),4);
    std::sync::Arc::make_mut(&mut world.content).apothecary.pack_places=1000;
    let free=crate::life::apothecary::pack_free(&world.content,&world.players[0]);
    world.add_graded(me,apple,2,1,Some(crate::ledger::Source::Birth)).unwrap();
    assert_eq!(free-crate::life::apothecary::pack_free(&world.content,&world.players[0]),2);
    let hungover=world.content.conditions.iter().find(|row|row.name=="hungover").unwrap().id;
    world.apply_condition(me,hungover,1);world.add_graded(me,radish,2,1,Some(crate::ledger::Source::Birth)).unwrap();
    world.eat_or_drink(me,radish,2).unwrap();assert!(!world.holds(me,hungover));
    world.add_graded(me,chestnut,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(me,chestnut,2).unwrap();
    assert!(world.players[0].larder.ate_today);let pantry=world.players[0].larder.pantry.clone();let conditions=world.players[0].conditions.clone();
    assert_eq!(world.eat_or_drink(me,radish,2),Err(Failure::MissingItems));assert_eq!(world.players[0].conditions,conditions);assert_eq!(world.players[0].larder.pantry,pantry);
}
#[test]
fn a_throw_consumes_one_and_only_a_real_matching_encounter_is_avoided() {
    let mut world=world();let me=PlayerId(0);let apple=item(&world,"Big Apple");let monster=world.content.countryside.tastes.iter().find(|taste|taste.loves==apple).unwrap().monster;
    let at=world.content.locations.iter().find(|location|location.encounter_table.is_some_and(|table|world.content.encounter_tables[table.index()].groups.iter().any(|group|group.monster==monster))).unwrap().id;
    world.players[0].body.location=at;world.add_graded(me,apple,2,2,Some(crate::ledger::Source::Birth)).unwrap();
    world.throw_treat(me,monster,apple,2).unwrap();assert_eq!(world.players[0].larder.pantry.iter().find(|held|held.kind==apple).unwrap().qty,1);
    assert_eq!(world.players[0].larder.countryside.tally.treats_taken,0);
    assert!(world.countryside_encounter(&[me],at,monster));assert_eq!(world.players[0].larder.countryside.tally.treats_taken,1);
    assert!(world.players[0].larder.countryside.pending_treat.is_none());
    let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(world.hash(),restored.hash());
}
#[test]
fn a_double_sickens_after_it_has_passed_through_the_same_pantry() {
    let mut world=world();let me=PlayerId(0);let cap=item(&world,"Gloom Cap");let poisoned=harm_of(&world,cap);
    world.add_graded(me,cap,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(me,cap,2).unwrap();assert!(world.holds(me,poisoned));
}
#[test]
fn foraging_acquires_the_timed_find_through_the_real_pantry_and_journal() {
    let mut world=world();let me=PlayerId(0);let milk=item(&world,"Moon Milk");
    let at=world.content.countryside.finds.iter().find(|find|find.item==milk).unwrap().location;
    let content=std::sync::Arc::make_mut(&mut world.content);content.ingredients.retain(|ingredient|ingredient.item==milk);content.locations[at.index()].encounters_per_hour=0;content.medicine.forage_per_hour=1000;
    world.players[0].body.location=at;world.time=time_at(1,22);
    world.complete_forage(me,60,EpisodeId(0),&world.group_members(me));
    assert!(world.players[0].larder.pantry.iter().any(|held|held.kind==milk&&held.qty>0));
    assert!(world.players[0].whimsy.has(a2_model::whimsy::First::Plant(milk)));
    assert!(world.players[0].larder.countryside.tally.timed_found>0);
}
#[test]
fn a_sleepy_pear_turns_a_rough_night_into_sound_sleep() {
    let mut world=world();let me=PlayerId(0);let pear=item(&world,"Sleepy Pear");
    world.time=time_at(1,20);world.add_graded(me,pear,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(me,pear,2).unwrap();
    world.players[0].home.bed=crate::life::home::Bed::Rough;world.time=time_at(2,4);world.slept(&[me],480);
    assert!(world.holds(me,world.content.household.slept_well.unwrap()));
    let rough=world.content.conditions.iter().find(|condition|condition.name=="slept-rough").unwrap().id;assert!(!world.holds(me,rough));
}
#[test]
fn cooking_an_ordinary_group_recipe_cannot_remove_a_doubles_harm() {
    let mut world=world();let me=PlayerId(0);let gloom=item(&world,"Gloom Cap");let flour=item(&world,"Flour");
    let cooking=world.content.runtime.skill(SkillName::Cooking).unwrap();let soup=world.content.recipes.iter().find(|recipe|recipe.craft==cooking&&recipe.ingredients.iter().any(|(need,_)|matches!(need,a2_content::IngredientNeed::AnyOf(_)))).unwrap().id;
    let content=std::sync::Arc::make_mut(&mut world.content);let recipe=&mut content.recipes[soup.index()];recipe.ingredients=vec![(a2_content::IngredientNeed::AnyOf(a2_content::FoodGroup::Mushroom),1),(a2_content::IngredientNeed::Item(flour),1)];recipe.keys.clear();recipe.parts.clear();recipe.fuel.clear();recipe.difficulty=0;
    world.players[0].slots[1]=Some(cooking);world.players[0].proficiency.insert(cooking,a2_base::Permille::ONE);world.learn_recipe(me,soup);
    world.add_graded(me,gloom,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.add_graded(me,flour,2,1,Some(crate::ledger::Source::Birth)).unwrap();
    world.finish_make(me,soup,None,None,None).unwrap();
    let made=item(&world,"Gloom Cap Fritters");let held=world.players[0].larder.pantry.iter().find(|held|held.kind==made).unwrap().clone();
    assert!(!world.players[0].larder.pantry.iter().any(|held|held.kind==gloom));
    world.eat_or_drink(me,made,held.grade).unwrap();let harm=harm_of(&world,gloom);assert!(world.holds(me,harm));
}
#[test]
fn moon_milk_improves_a_recipe_once_and_stops_at_superb() {
    let world=world();let milk=item(&world,"Moon Milk");let inputs=[Graded {kind:milk,grade:2,qty:7}];
    assert_eq!(world.countryside_grade(&inputs,3),4);assert_eq!(world.countryside_grade(&inputs,5),5);assert_eq!(world.countryside_grade(&[],3),3);
}
#[test]
fn loading_rejects_invalid_find_hours_and_a_missing_cooked_counterpart() {
    let world=world();let mut content=(*world.content).clone();content.countryside.finds[0].hours=(24,23);
    assert!(a2_content::Content::from_bytes(&content.to_bytes()).is_err());
    let mut content=(*world.content).clone();let double=content.countryside.finds.iter_mut().find_map(|find|find.lookalike.as_mut()).unwrap();double.outcome=a2_content::LookAlikeOutcome::CookedDish {item:ItemKindId(u16::MAX)};
    assert!(a2_content::Content::from_bytes(&content.to_bytes()).is_err());
}
#[test]
fn a_poisonous_lookalike_cannot_enter_food_through_a_group_recipe() {
    let world=world();let mut content=(*world.content).clone();
    let (double,dish)={let def=content.countryside.finds.iter().find_map(|find|find.lookalike.as_ref()).unwrap();(def.item,def.cooked_dish().unwrap())};
    let group=content.ingredients.iter().find(|ingredient|ingredient.item==double).unwrap().group.unwrap();
    let recipe=content.recipes.iter_mut().find(|recipe|recipe.makes==a2_content::Made::Item(dish)).unwrap();
    let need=recipe.ingredients.iter_mut().find(|(need,_)|*need==a2_content::IngredientNeed::Item(double)).unwrap();need.0=a2_content::IngredientNeed::AnyOf(group);
    content.countryside.finds.iter_mut().find_map(|find|find.lookalike.as_mut()).unwrap().outcome=a2_content::LookAlikeOutcome::Poisonous;
    assert!(a2_content::Content::from_bytes(&content.to_bytes()).is_err());
}
#[test]
fn an_enraging_offering_marks_only_the_actual_encounter_for_the_bridge() {
    let mut world=world();let me=PlayerId(0);
    let taste=world.content.countryside.tastes.iter().find(|taste|taste.hated_response==CreatureResponse::Enraged).unwrap().clone();
    let at=world.content.locations.iter().find(|location|location.encounter_table.is_some_and(|table|world.content.encounter_tables[table.index()].groups.iter().any(|group|group.monster==taste.monster))).unwrap().id;
    world.players[0].body.location=at;world.add_graded(me,taste.hates,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.throw_treat(me,taste.monster,taste.hates,2).unwrap();
    assert!(!world.countryside_enrages(&[me],taste.monster));assert!(!world.countryside_encounter(&[me],at,taste.monster));assert!(world.countryside_enrages(&[me],taste.monster));
    let setup=world.encounter_setup(&[me],taste.monster,1,EpisodeId(0),0);
    let berserk=a2_battle::StatusId(u16::try_from(world.battle.statuses.iter().position(|status|status.name=="berserk").unwrap()).unwrap());
    assert!(setup.combatants[1].start_statuses.contains(&(berserk,1)));
    assert!(!world.countryside_encounter(&[me],at,taste.monster));assert!(!world.countryside_enrages(&[me],taste.monster));
}
#[test]
fn a_big_apple_bake_counts_two_meals_instead_of_counting_the_base_dish_twice() {
    let mut world=world();let me=PlayerId(0);let apple=item(&world,"Big Apple Bake");let before=world.players[0].larder.tally.meals;
    world.add_graded(me,apple,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(me,apple,2).unwrap();assert_eq!(world.players[0].larder.tally.meals,before+2);
}
/// How long a named food leaves its eater fed, and at what grade, in a world with no meal in it.
fn fed_by(world:&World,name:&str,grade:u8)->Option<(u32,u8)> {
    let mut world=world.clone();let me=PlayerId(0);let kind=item(&world,name);
    world.players[0].conditions.clear();
    world.add_graded(me,kind,grade,1,Some(crate::ledger::Source::Birth)).unwrap();world.eat_or_drink(me,kind,grade).unwrap();
    let fed=world.content.fare.as_ref().unwrap().fed;
    world.players[0].conditions.iter().find(|held|held.kind==fed).map(|held|(held.until.0-world.time.0,held.grade))
}
#[test]
fn a_named_food_eaten_raw_feeds_as_food_that_keeps_and_a_cooked_one_keeps_its_rule() {
    let world=world();let fare=world.content.fare.clone().unwrap();
    let meal=u32::from(world.content.conditions[fare.fed.index()].lasts_minutes);let ration=meal*u32::from(fare.ration_fed)/1000;
    // Found raw, whatever it fills or needs no kitchen for, it feeds on a ration's terms: not for two meals, not at a cooked grade.
    assert_eq!(fed_by(&world,"Peeled Chestnut",5),Some((ration,fare.ration_grade)),"no kitchen");
    assert_eq!(fed_by(&world,"Heavy Beech Nut",5),Some((ration,fare.ration_grade)),"fills more");
    // Cooked, a hearty dish stretches the meal eaten at its table, and a kitchenless one is a meal as any other.
    assert_eq!(fed_by(&world,"Heavy Beech Nut Bake",4),Some((meal*2,4)));
    assert_eq!(fed_by(&world,"Peeled Chestnut Roast",4),Some((meal,4)));
    // And no raw find of either rule is better fed than something that keeps, nor a cooked dish worse than a meal.
    for rule in world.content.countryside.rules.iter().filter(|rule|matches!(rule.kind,SmallRuleKind::FillsMore|SmallRuleKind::NoKitchen)) {
        let name=world.content.items[rule.item.index()].name.clone();
        let (minutes,grade)=fed_by(&world,&name,5).unwrap_or_else(||panic!("{name} feeds"));
        if world.content.items[rule.item.index()].kind==a2_content::ItemKind::Ingredient {assert!(minutes<=ration&&grade<=fare.ration_grade,"{name}: {minutes} minutes at grade {grade}");}
        else {assert!(minutes>=meal,"{name}");}
    }
}
#[test]
fn a_named_cooked_dish_is_eaten_at_its_table_and_lost_with_it() {
    let mut world=world();let me=PlayerId(0);let bake=item(&world,"Heavy Beech Nut Bake");
    world.add_graded(me,bake,3,2,Some(crate::ledger::Source::Birth)).unwrap();
    assert_eq!(world.cooked_held(me),2);assert!(world.players[0].larder.sitting.is_some());
    world.end_sitting(me);assert_eq!(world.cooked_held(me),0);
    // A raw find, which is food that keeps, is carried.
    let nut=item(&world,"Heavy Beech Nut");world.add_graded(me,nut,2,1,Some(crate::ledger::Source::Birth)).unwrap();world.end_sitting(me);
    assert_eq!(world.players[0].larder.pantry.iter().filter(|held|held.kind==nut).count(),1);
}
