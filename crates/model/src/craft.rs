//! Craft requirements reckoned from a person's own holdings and knowledge.
use a2_base::ids::*;
use a2_content::{Content, RecipeDef};
use crate::view::AgentView;

/// How many of a kind the person carries as a stack.
pub fn carried(view: &AgentView<'_>, kind: ItemKindId) -> u32 {
    view.me.inventory.stacks(kind)
}

/// The proficiency of a craft the person has slotted.
pub fn craft_proficiency(view: &AgentView<'_>, craft: SkillId) -> Option<u16> {
    view.me.skills.iter().find(|slotted| slotted.skill == craft).map(|slotted| slotted.proficiency.get())
}

/// The craft of the person's career, if it is one with a craft.
pub fn own_craft(view: &AgentView<'_>, content: &Content) -> Option<SkillId> {
    let craft = content.careers[view.mind.career?.index()].slot?;
    (!content.runtime.recipes_for_skill(craft).is_empty()).then_some(craft)
}

/// Whether the person may follow a recipe: its craft is slotted, or it is plain fare, or family
/// handed it down to them, which need no slotted craft; and they know it or it is the craft's own trade.
pub fn can_follow(view: &AgentView<'_>, content: &Content, recipe: &RecipeDef) -> bool {
    let handed_down = view.me.making.handed_down.iter().any(|handed| handed.recipe == recipe.id);
    let plain_fare = || content.runtime.is_plain_fare(recipe.id).unwrap_or_else(|| content.plain_fare(recipe));
    let trade_recipe = || content.runtime.taught_by_book(recipe.id).map_or_else(|| content.trade_recipe(recipe), |taught| !taught);
    (craft_proficiency(view, recipe.craft).is_some() || plain_fare() || handed_down) && (view.me.making.recipes.binary_search(&recipe.id).is_ok() || trade_recipe())
}

/// The recipe that would temper the weapon in hand once more, if it can take more.
/// Someone whose hand is empty plans for the first tempering: the weapon they take up
/// next will want it.
pub fn next_tempering<'a>(view: &AgentView<'_>, content: &'a Content) -> Option<&'a RecipeDef> {
    let Some(weapon) = view.me.weapon.as_ref() else { return content.tempering(1); };
    let plus = weapon.plus.checked_add(1)?;
    if u16::from(plus) > content.max_plus(weapon.kind, weapon.grade) { return None; }
    content.tempering(plus)
}

/// The recipes of a craft that the person knows or that no book teaches, ascending. A craft has
/// hundreds of recipes in a pack of a hundred floors and most are taught by books, so this goes
/// over what the person knows and what everyone may follow, never over the craft.
pub fn followed_recipes<'a, 'v>(view: &'v AgentView<'_>, content: &'a Content, craft: SkillId) -> impl Iterator<Item = &'a RecipeDef> + use<'a, 'v> {
    let trade = content.runtime.trade_recipes_for_skill(craft);
    let mut trade = trade.iter().copied().peekable();
    let mut known = view.me.making.recipes.iter().copied().filter(move |id| content.recipes.get(id.index()).is_some_and(|recipe| recipe.craft == craft)).peekable();
    std::iter::from_fn(move || {
        let next = match (trade.peek(), known.peek()) { (Some(a), Some(b)) => *a.min(b), (Some(id), None) | (None, Some(id)) => *id, (None, None) => return None };
        trade.next_if_eq(&next);
        while known.next_if_eq(&next).is_some() {}
        Some(&content.recipes[next.index()])
    })
}

/// The recipes of the person's career's craft that they could follow for practice or for
/// the stall: the ones they know and the craft's own trade, but none that is bespoke.
pub fn craft_recipes<'a, 'v>(view: &'v AgentView<'_>, content: &'a Content) -> impl Iterator<Item = &'a RecipeDef> + use<'a, 'v> {
    own_craft(view, content).filter(|craft| craft_proficiency(view, *craft).is_some()).into_iter()
        .flat_map(move |craft| followed_recipes(view, content, craft)).filter(move |recipe| !content.bespoke(recipe))
}

/// The recipes of their career's craft that nobody taught the person and that their hand is
/// far enough over to work out, and how many others nobody taught them.
pub fn recipes_to_work_out<'a>(view: &AgentView<'_>, content: &'a Content) -> (Vec<&'a RecipeDef>, u32) {
    let Some((craft, proficiency)) = own_craft(view, content).and_then(|craft| craft_proficiency(view, craft).map(|proficiency| (craft, proficiency))) else { return (Vec::new(), 0); };
    let taught = content.runtime.taught_recipes_by_difficulty(craft);
    let within = taught.partition_point(|(difficulty, _)| i32::from(proficiency) >= i32::from(*difficulty) + i32::from(content.crafting.work_out_margin));
    let unknown = |(_, id): &&(u16, RecipeId)| view.me.making.recipes.binary_search(id).is_err();
    (taught[..within].iter().filter(unknown).map(|(_, id)| &content.recipes[id.index()]).collect(), u32::try_from(taught[within..].iter().filter(unknown).count()).expect("recipe count fits"))
}

/// The units of each stock a maker lays by for their craft: a stall's worth of the
/// piece that burns most of it, among the recipes they follow for their career's craft.
pub fn craft_stocks(view: &AgentView<'_>, content: &Content) -> [u32; 5] {
    let mut most = [0u32; 5];
    for recipe in craft_recipes(view, content) {
        let mut asked = [0u32; 5];
        for &(stock, amount) in &recipe.fuel { asked[stock.index()] += u32::from(amount); }
        for stock in 0..5 { most[stock] = most[stock].max(asked[stock]); }
    }
    most.map(|asked| asked * u32::from(content.crafting.stock_pieces))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Part,Permille,Station,Stock};
    use a2_content::*;
    use a2_protocol::*;

    fn observed()->Observation {
        Observation {protocol:PROTOCOL_VERSION,run_end:None,time:Clock {day:0,minute_of_day:a2_base::time::T0_MINUTE_OF_DAY},
            me:SelfStatus {incidents:Vec::new(),impressions:Vec::new(),counter:None,keeps:None,mark:Default::default(),gender:a2_base::Gender::Man,romance:Default::default(),nerve:Default::default(),fame_rung:FameRung::Unknown,registry:None,whimsy:Default::default(),group:None,medicine:Default::default(),id:PlayerId(0),name:"maker".into(),alive:true,level:1,xp:0,xp_next:100,hp:100,hp_max:100,fatigue:0,col:0,location:LocationId(0),knowledge_sales_this_week:0,quests:Vec::new(),explored_locations:Vec::new(),weapon:None,armor:Default::default(),injuries:Vec::new(),stress:0,stress_shaken:100,conditions:Vec::new(),habits:Vec::new(),sheet:SheetStatus {background:BackgroundId(0),age:20,comfort_food:ComfortFoodId(0),budget:0,traits:Vec::new()},raid:None,making:Default::default(),larder:Default::default(),pack:Default::default(),home:None,heir:None,leisure:Default::default(),skills:Vec::new(),inventory:Vec::new(),party:None,policy:Policy {potion_below:Permille::ZERO,retreat_below:Permille::ZERO,tavern_talk:0,share:ShareMode::Open,fights:FightMode::Habit,encounters:EncounterPolicy::AvoidStronger,lodging:a2_base::Lodging::Bunk}},
            mind:Default::default(),here:LocalPerception {crime:Default::default(),location:LocationId(0),inn:None,players:Vec::new(),vendors:Vec::new(),quest_givers:Vec::new(),landmarks:Vec::new(),routes:Vec::new(),barred:Vec::new(),life:LocalLife { soup_kitchens: Vec::new(), counters:Vec::new(),tavern:None,care:Default::default(),weather:a2_base::Weather::Clear,waters:Vec::new(),market:None,housing:Default::default(),stations:Vec::new(),leisure:Default::default(), game: Vec::new(), songs: Vec::new()}},last_outcome:None,map:MapStatus {places:Vec::new(),ways:Vec::new()},beliefs:Vec::new(),relationships:Vec::new(),inbox:Vec::new(),commitments:Vec::new(),opportunities:Vec::new(),failures:Vec::new(),battle:None}
    }

    fn recipe_content()->Content {
        let mut content=Content::empty("craft-groups");
        for (raw,name) in [(0,"smithing"),(1,"mixing"),(2,"empty"),(3,"bespoke")] {content.skills.push(SkillDef {id:SkillId(raw),name:name.into()});}
        for (raw,slot) in [(0,None),(1,Some(SkillId(0))),(2,Some(SkillId(1))),(3,Some(SkillId(2))),(4,Some(SkillId(3)))] {content.careers.push(CareerDef {id:CareerId(raw),name:format!("career-{raw}"),slot,goals:Vec::new(),considerations:Vec::new(),settled:None});}
        for (raw,kind) in [(0,ItemKind::Weapon),(1,ItemKind::Book),(2,ItemKind::Prosthetic)] {content.items.push(ItemKindDef {id:ItemKindId(raw),name:format!("item-{raw}"),kind,rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None,armor_slot:None});}
        let rows=[(0,Made::Part(Part::Grip),vec![(Stock::Hide,2),(Stock::Hide,3)],0),(1,Made::Part(Part::Cask),vec![(Stock::Metal,9)],0),(0,Made::Part(Part::Fittings),vec![(Stock::Hide,8)],0),(0,Made::Item(ItemKindId(2)),vec![(Stock::Wood,15)],0),(3,Made::Tempering {plus:1,success:Permille::ONE},vec![(Stock::Hide,20)],0),(0,Made::Part(Part::Fittings),vec![(Stock::Wood,4)],100),(0,Made::Part(Part::Cask),vec![(Stock::Hide,6)],80)];
        for (raw,(skill,makes,fuel,difficulty)) in rows.into_iter().enumerate() {content.recipes.push(RecipeDef {id:RecipeId(u16::try_from(raw).unwrap()),name:format!("recipe-{raw}"),craft:SkillId(skill),station:Station::Forge,tier:ItemRarity::Common,makes,quantity:1,difficulty,minutes:60,fuel,parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:None,batch_days:0,ages:false,needs_cask:false});}
        content.books.push(BookDef {item:ItemKindId(1),craft:Some(SkillId(0)),teaches:vec![RecipeId(2),RecipeId(5)],facts:Vec::new(),min_proficiency:0,from:Origin::Shop(None),copies:None,price:None});
        content.retired.push(RetiredId::Item(ItemKindId(1)));
        content
    }

    #[test]
    fn plain_fare_can_be_followed_without_the_craft_and_a_finer_dish_cannot() {
        let mut content=Content::empty("plain-fare");
        content.skills.push(SkillDef {id:SkillId(0),name:"cooking".into()});
        for (raw,name) in [(0,"Porridge"),(1,"Fine Stew"),(2,"Primer")] {content.items.push(ItemKindDef {id:ItemKindId(raw),name:name.into(),kind:if raw==2 {ItemKind::Book}else{ItemKind::Food},rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None,armor_slot:None});}
        for raw in 0..2 {content.dishes.push(DishDef {item:ItemKindId(raw),savour:FoodGroup::Grain,price:None,home_food:None,genuine:false,keeps:false});}
        for (raw,difficulty) in [(0,0),(1,0),(2,60)] {content.recipes.push(RecipeDef {id:RecipeId(raw),name:format!("recipe-{raw}"),craft:SkillId(0),station:Station::Campfire,tier:ItemRarity::Common,makes:Made::Item(ItemKindId(u16::from(raw!=0))),quantity:1,difficulty,minutes:30,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients:Vec::new(),servings:Some(2),batch_days:0,ages:false,needs_cask:false});}
        content.books.push(BookDef {item:ItemKindId(2),craft:Some(SkillId(0)),teaches:vec![RecipeId(1)],facts:Vec::new(),min_proficiency:0,from:Origin::Shop(None),copies:None,price:None});
        content.fare=Some(FareDef {fed:ConditionId(0),arrive_grade:2,ration_fed:600,ration_grade:3,ration_savour:500,plain_difficulty:0,seats:vec![a2_content::SeatPlace::Town,a2_content::SeatPlace::Home,a2_content::SeatPlace::Wild],floor:ConditionId(0),raw:ConditionId(0),savours:Vec::new(),last_meals:3,repeat_savour:500,raw_risk:250,game_chance:0,shop_grade:2,house_grade:3,homesick:ConditionId(0),comfort_grade:3,fine_grade:5,favourite_multiple:10,favourite_odds:0,
            alert:ConditionId(0),jittery:ConditionId(0),caffeine:HabitId(0),tipsy:ConditionId(0),drunk:ConditionId(0),alcohol:HabitId(0),drinking_age:20,tolerance:1000,tipsy_share:250,habit_tolerance:1500,slip_chance:500,loose_proposals:200,eat_score:5000,cup_score:1000,drink_score:4000,fed_margin:120,departure_margin:480,meal_budget:50,cup_budget:20,drink_budget:100,reserve_meals:2,cup_from:360,cup_until:720,cup_habit:300,cup_ambition:600,evening_from:1140,drink_sociability:600,drink_stress:40});
        content.retired.push(RetiredId::Item(ItemKindId(2)));
        let observed=observed();let view=AgentView::from_observation(&observed);
        let [porridge,stew,pie]=[0,1,2].map(|raw|&content.recipes[raw]);
        // Nobody here holds the craft: plain fare is open to them and nothing else is.
        assert!(can_follow(&view,&content,porridge)&&!can_follow(&view,&content,stew)&&!can_follow(&view,&content,pie));
        assert!(content.plain_fare(porridge)&&!content.plain_fare(stew)&&!content.plain_fare(pie),"a recipe a book teaches, or a hard one, is not plain fare");
    }

    fn scan_own_craft(view:&AgentView<'_>,content:&Content)->Option<SkillId> {
        let craft=content.careers[view.mind.career?.index()].slot?;
        content.recipes.iter().any(|recipe|recipe.craft==craft).then_some(craft)
    }
    fn asked_recipes(view:&AgentView<'_>,content:&Content,untaught:bool)->Vec<RecipeId> {
        if !untaught {return craft_recipes(view,content).map(|recipe|recipe.id).collect();}
        let (able,past)=recipes_to_work_out(view,content);
        let others=own_craft(view,content).filter(|craft|craft_proficiency(view,*craft).is_some()).map_or(0,|craft|content.recipes.iter()
            .filter(|recipe|recipe.craft==craft&&!content.bespoke(recipe)&&!content.trade_recipe(recipe)&&!view.me.making.recipes.contains(&recipe.id)).count());
        assert_eq!(able.len()+usize::try_from(past).unwrap(),others,"every recipe nobody taught them is counted once");
        let mut ids:Vec<_>=able.into_iter().map(|recipe|recipe.id).collect();ids.sort();ids
    }
    fn scan_recipes(view:&AgentView<'_>,content:&Content,untaught:bool)->Vec<RecipeId> {
        let craft=scan_own_craft(view,content);let proficiency=craft.and_then(|craft|craft_proficiency(view,craft));
        content.recipes.iter().filter(|recipe|proficiency.is_some()&&Some(recipe.craft)==craft&&!content.bespoke(recipe)).filter(|recipe|{
            let follows=view.me.making.recipes.binary_search(&recipe.id).is_ok()||content.trade_recipe(recipe);
            if untaught {!follows&&i32::from(proficiency.unwrap_or(0))>=i32::from(recipe.difficulty)+i32::from(content.crafting.work_out_margin)}else {follows}
        }).map(|recipe|recipe.id).collect()
    }

    #[test]
    fn no_career_craft_needs_no_resolved_recipe_membership() {
        let mut content=Content::empty("no-career-craft");
        content.careers.push(CareerDef {id:CareerId(0),name:"no craft".into(),slot:None,goals:Vec::new(),considerations:Vec::new(),settled:None});
        let mut observed=observed();
        for career in [None,Some(CareerId(0))] {
            observed.mind.career=career;let view=AgentView::from_observation(&observed);
            assert_eq!((craft_recipes(&view,&content).count(),recipes_to_work_out(&view,&content)),(0,(Vec::new(),0)));
            assert_eq!(craft_stocks(&view,&content),[0;5]);
        }
    }

    #[test]
    fn book_membership_rebuilds_preserve_recipe_order_and_live_knowledge() {
        let mut content=recipe_content();content.resolve_runtime().unwrap();
        let mut observed=observed();observed.mind.career=Some(CareerId(1));
        observed.me.skills.push(SkillStatus {slot:0,skill:SkillId(0),proficiency:Permille::ONE});
        for known in [Vec::new(),vec![RecipeId(2)],vec![RecipeId(2),RecipeId(5)]] {
            observed.me.making.recipes=known;let view=AgentView::from_observation(&observed);
            for untaught in [false,true] {assert_eq!(asked_recipes(&view,&content,untaught),scan_recipes(&view,&content,untaught));}
        }
        content.books[0].teaches=vec![RecipeId(6),RecipeId(2),RecipeId(0),RecipeId(2)];
        content.resolve_runtime().unwrap();observed.me.making.recipes=vec![RecipeId(2)];
        let view=AgentView::from_observation(&observed);
        assert_eq!(asked_recipes(&view,&content,false),[RecipeId(2),RecipeId(5)]);
        assert_eq!(asked_recipes(&view,&content,true),[RecipeId(0),RecipeId(6)]);
    }

    #[test]
    fn skill_group_model_queries_match_raw_career_knowledge_proficiency_and_stock_reductions() {
        let mut content=recipe_content();content.resolve_runtime().unwrap();
        for career in [None,Some(CareerId(0)),Some(CareerId(1)),Some(CareerId(2)),Some(CareerId(3)),Some(CareerId(4))] {
            for proficiency in [None,Some(199),Some(200),Some(400)] {
                for known in [Vec::new(),vec![RecipeId(2)],vec![RecipeId(2),RecipeId(5)]] {
                    for margin in [0,100] {
                        for pieces in [0,1,3] {
                            let mut observed=observed();observed.mind.career=career;observed.me.making.recipes=known.clone();
                            if let Some(value)=proficiency {for raw in 0..4 {observed.me.skills.push(SkillStatus {slot:raw,skill:SkillId(u16::from(raw)),proficiency:Permille::new(value)});}observed.me.skills.push(SkillStatus {slot:4,skill:SkillId(0),proficiency:Permille::ONE});}
                            content.crafting.work_out_margin=margin;content.crafting.stock_pieces=pieces;
                            let view=AgentView::from_observation(&observed);
                            assert_eq!(own_craft(&view,&content),scan_own_craft(&view,&content));
                            for untaught in [false,true] {assert_eq!(asked_recipes(&view,&content,untaught),scan_recipes(&view,&content,untaught));}
                            let mut most=[0u32;5];
                            for id in scan_recipes(&view,&content,false) {let mut asked=[0u32;5];for &(stock,amount) in &content.recipes[id.index()].fuel {asked[stock.index()]+=u32::from(amount);}for stock in 0..5 {most[stock]=most[stock].max(asked[stock]);}}
                            assert_eq!(craft_stocks(&view,&content),most.map(|value|value*u32::from(pieces)));
                        }
                    }
                }
            }
        }
    }
}
