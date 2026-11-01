//! Reckonings a resolver and a decision both make: what a thing is worth, what a pastime
//! eases, what a stat comes to. Each reads the pack and plain values, never the world, so
//! that what a person expects and what then happens are computed by one definition.
use a2_base::ids::*;
use a2_base::fixed::{mul_div,mul_div_wide, Permille};
use a2_content::making::PLAIN;
use a2_content::stats::{ModifierDef, Stat};
use a2_content::{CatchDef, Company, Content, FareDef, IngredientNeed, ItemKind, LeisureDef, PastimeDef, RecipeDef, TemperamentEnd, ToolKind, TraitAbout};
use a2_protocol::{Failure, Graded};

/// Everything that modifies a person's stats, each with the level it is held at: the
/// traits they hold (those of their sheet and the lifestyle traits they have earned) and
/// the conditions on them. Every reader of a stat goes through
/// this one list, so a new kind of source is added here.
fn modifier_sources<'a>(content:&'a Content,traits:impl Iterator<Item=(TraitId,u8)>+'a,conditions:impl Iterator<Item=(ConditionId,u8)>+'a)->impl Iterator<Item=(&'a [ModifierDef],u8)>+'a {
    traits.map(|(kind,level)|(content.traits[kind.index()].modifiers.as_slice(),level)).chain(conditions.map(|(kind,grade)|(content.conditions[kind.index()].modifiers.as_slice(),grade)))
}

/// A person's value of `stat` over `base`, from what they hold. A decision reads its own
/// stats through this, from its view of itself; the world reads anyone's.
pub fn stat_of(content:&Content,traits:impl Iterator<Item=(TraitId,u8)>,conditions:impl Iterator<Item=(ConditionId,u8)>,stat:Stat,base:i32)->i32 {
    a2_content::stats::modified(stat,base,content.world_physics.fight_attribute_step,modifier_sources(content,traits,conditions))
}
/// How much a person enjoys a pastime, permille of the ordinary: more for each level of a
/// trait the pastime is liked by, more for each level they lean toward an end of
/// temperament it suits, and then as their own stat for it says. `held` is the level a
/// trait is held at, `leaning` where they stand on an axis, `stat` their value of a stat.
pub fn enjoyment(content:&Content,pastime:&PastimeDef,held:impl Fn(TraitId)->u8,leaning:impl Fn(TraitId)->Option<Permille>,stat:impl Fn(Stat,i32)->i32)->i64 {
    let mut liking=1000i64;
    for &(liked,amount) in &pastime.liked_by {liking+=i64::from(held(liked))*i64::from(amount);}
    if let Some(taste)=content.taste(pastime.id) {
        for &(axis,high,amount) in &taste.temperament {
            let Some(value)=leaning(axis) else {continue;};
            let (end,level)=content.temperament_level(value);
            if (end==TemperamentEnd::High)==high {liking+=i64::from(level)*i64::from(amount);}
        }
    }
    i64::from(stat(Stat::Enjoys(pastime.id),i32::try_from(liking).expect("a liking fits"))).max(0)
}
/// How fresh a pastime is to someone who has had `recent`, permille: each time it was had
/// within the window takes a share off, down to the floor.
pub fn freshness(rules:&LeisureDef,recent:impl Iterator<Item=(PastimeId,u32)>,pastime:PastimeId,today:u32)->i64 {
    let repeats=recent.filter(|(had,day)|*had==pastime&&today.saturating_sub(*day)<u32::from(rules.fresh_days)).count();
    (1000-i64::from(rules.stale_per_repeat)*i64::try_from(repeats).expect("few pastimes are remembered")).max(i64::from(rules.stale_floor))
}
/// What a pastime is to one person at one place on one day: how much they enjoy it and
/// how fresh it is to them, permille of the ordinary; whether someone warm is at it too;
/// how comfortable the place is; and whether a feast day adds to it.
/// Enjoyment is a nonnegative i32 personal stat; freshness is an authored u16 share.
pub struct Occasion {pub enjoys:i64,pub fresh:i64,pub company:bool,pub comfort:u8,pub feast:bool}
/// What `minutes` of a pastime eases, in thousandths of a point of stress, so that someone
/// comparing two pastimes sees differences a whole point would hide.
pub fn eases(rules:&LeisureDef,pastime:&PastimeDef,minutes:u32,occasion:&Occasion)->i64 {
    let Occasion {enjoys,fresh,company,comfort,feast}=*occasion;
    assert!((0..=i64::from(i32::MAX)).contains(&enjoys),"pastime enjoyment exceeds personal stat domain");
    assert!((0..=i64::from(u16::MAX)).contains(&fresh),"pastime freshness exceeds authored share domain");
    let mut worth=i64::from(pastime.eases_per_hour)*i64::from(minutes)*1000;
    for share in [enjoys,fresh,1000+if company {i64::from(rules.company_bonus)} else {0},1000+i64::from(comfort)*i64::from(rules.comfort_step),1000+if feast {i64::from(rules.feast_bonus)} else {0}] {
        // Amplified relief can exceed an i64 product while each rounded stage still fits.
        worth=mul_div_wide(worth,share,1000);
    }
    mul_div(worth,1,60)
}
/// Whether a pastime is ever had in company: one had alone is worth no more for it.
pub fn shared(pastime:&PastimeDef)->bool {pastime.company!=Company::Alone}
/// What a vendor pays for one graded thing against the price its kind is listed at.
pub fn graded_worth(content:&Content,kind:ItemKindId,grade:u8)->u32 {
    let share=content.angling.worth_by_grade[usize::from(grade.clamp(1,5))-1];
    u32::try_from(mul_div(i64::from(content.items[kind.index()].sell_price),i64::from(share),1000)).expect("a graded price fits")
}
/// Whether an hour of the day falls in a catch line's hours. The first hour may be the
/// later of the two, when the line runs across midnight.
pub fn bites_at(line:&CatchDef,hour:u32)->bool {
    line.hours.is_none_or(|(from,to)|{let (from,to)=(u32::from(from),u32::from(to));if from<=to {(from..=to).contains(&hour)} else {hour>=from||hour<=to}})
}
/// Whether a catch line asks something of the hour, the sky or the hook: what an angler
/// learns of a fish by catching it.
pub fn has_a_secret(line:&CatchDef)->bool {line.hours.is_some()||line.weather.is_some()||line.bait.is_some()}
/// Whether a fish is one no bare line can hold: some rod says it is what holds it.
pub fn wants_a_rod(content:&Content,fish:ItemKindId)->bool {content.tools.iter().any(|tool|tool.kind==ToolKind::Rod&&tool.opens.contains(&fish))}
/// Whether a game is one only a tool takes: some tool of game says it is what takes its meat.
pub fn wants_a_game_tool(content:&Content,meat:ItemKindId)->bool {content.tools.iter().any(|tool|tool.kind==ToolKind::Game&&tool.opens.contains(&meat))}
/// Whether a game is in its place at all on a day of the world: it has no seasons, or the day is in one of them.
pub fn game_in_season(content:&Content,game:&a2_content::GameDef,day:u32)->bool {game.seasons.is_empty()||content.season(day).is_some_and(|season|game.seasons.contains(&season))}
/// Whether a game is about to be come on at `hour` of `day` under `weather`: in season, at
/// its hours (the first may be the later, across midnight) and under its sky.
pub fn game_about(content:&Content,game:&a2_content::GameDef,day:u32,hour:u32,weather:a2_base::Weather)->bool {
    game_in_season(content,game,day)&&game.weather.is_none_or(|wanted|wanted==weather)
        &&game.hours.is_none_or(|(from,to)|{let (from,to)=(u32::from(from),u32::from(to));if from<=to {(from..=to).contains(&hour)} else {hour>=from||hour<=to}})
}
/// The chance, permille, that an hour of stalking comes on game at full stock: from the
/// novice's to the master's by stalking reach, raised by notice.
pub fn stalk_find(content:&Content,reach:u16,notice:i32)->i64 {
    let rules=&content.stalking;
    let skilled=i64::from(rules.find_at_novice)+mul_div(i64::from(rules.find_at_master)-i64::from(rules.find_at_novice),i64::from(reach),1000);
    mul_div(skilled,(1000+i64::from(notice)*i64::from(rules.notice_step)).max(0),1000).clamp(0,1000)
}
/// The skill a stalking bout is read at: reach, the best tool's pull and notice, against
/// the game's wariness, from even.
pub fn stalk_contest(content:&Content,reach:u16,tool_shift:u8,notice:i32,wariness:u16)->u16 {
    let rules=&content.stalking;
    let pull=i64::from(reach)+i64::from(tool_shift)*i64::from(rules.tool_pull)+i64::from(notice)*i64::from(rules.notice_pull);
    u16::try_from((pull+i64::from(rules.contest_even)-i64::from(wariness)).clamp(0,1000)).expect("a contest reach fits")
}
/// The most kind-and-grade entries one pantry holds.
pub const MAX_PANTRY:usize=24;

/// The grade at which a shop in `at` sells `item`: a tavern's own dish and drink are
/// better than what is sold everywhere.
pub fn sold_grade(content:&Content,fare:&FareDef,at:LocationId,item:ItemKindId)->u8 {
    let house=content.towns.iter().any(|town|town.location==at&&(town.house_dish==item||town.house_drink==item));
    if house {fare.house_grade}else{fare.shop_grade}
}
/// The strength drunk in a day that makes someone drunk, from their own measure of
/// `tolerance` and how far the habit has hold of them. It is never nothing.
pub fn drunk_at(content:&Content,fare:&FareDef,tolerance:i32,habit:u16)->i64 {
    let own=i64::from(tolerance.max(1));
    if habit>=content.habits[fare.alcohol.index()].tolerance_at {mul_div(own,i64::from(fare.habit_tolerance),1000)}else{own}
}
/// How much of what a plain thing of its kind does one of this item and grade does, permille.
pub fn remedy_quality(content:&Content,item:ItemKindId,grade:u8)->i64 {
    let potency=content.remedy(item).map_or(1000,|remedy|i64::from(remedy.potency));
    let graded=(1000+(i64::from(grade.max(1))-i64::from(PLAIN))*i64::from(content.apothecary.per_grade)).max(i64::from(content.remedy_grade_floor));
    mul_div(graded,potency,1000)
}

#[cfg(test)]
mod remedy_quality_tests {
    use super::*;

    #[test]
    fn packed_remedy_grade_floor_changes_potency_and_survives_reload() {
        let mut content=Content::empty("remedy quality");
        content.items.push(a2_content::ItemKindDef {id:ItemKindId(0),name:"draught".into(),kind:a2_content::ItemKind::Consumable,rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:40,buy_price:1,sell_price:1,weapon_type:None,armor_slot:None});
        content.apothecary.per_grade=1100;
        content.remedies.push(a2_content::RemedyDef {item:ItemKindId(0),kind:a2_content::RemedyKind::QuickDraught,potency:1500,heals:40,eases:0,condition:None});
        assert_eq!(remedy_quality(&content,ItemKindId(0),1),150);
        content.remedy_grade_floor=450;
        assert_eq!(remedy_quality(&content,ItemKindId(0),1),675);
        assert_eq!(remedy_quality(&content,ItemKindId(0),2),1500);
        let loaded=Content::from_bytes(&content.to_bytes()).unwrap();
        assert_eq!(remedy_quality(&loaded,ItemKindId(0),1),675);
    }
}

/// The most batches one person may have standing at once.
pub const MAX_BATCHES:usize=4;

/// What a recipe's ingredient lines would take from a pantry and from what is carried,
/// and the grade of the main ingredient: the first line's, at the worst of what is taken
/// for it. The main line is filled from the best there is and every other from the
/// worst, so a fine thing is spent where it shows. An ingredient carried as it was
/// bought has no grade of its own and counts as a plain one; a key is always carried.
/// Borrow the pantry until a selection consumes it: candidate checks often fail
/// or spend only carried stacks, without needing a private pantry copy.
#[allow(clippy::type_complexity)]
pub fn ingredients_from(content:&a2_content::Content,held:&[Graded],carried:&dyn Fn(ItemKindId)->u16,recipe:&RecipeDef)->Result<(Vec<Graded>,Vec<(ItemKindId,u16)>,Option<u8>),Failure> {
    let mut pantry=std::borrow::Cow::Borrowed(held);
    let (mut taken,mut stacks,mut main)=(Vec::<Graded>::new(),Vec::<(ItemKindId,u16)>::new(),None);
    let pledged=|stacks:&[(ItemKindId,u16)],kind:ItemKindId|stacks.iter().filter(|(held,_)|*held==kind).map(|(_,count)|*count).sum::<u16>();
    for (line,&(need,qty)) in recipe.ingredients.iter().enumerate() {
        if let IngredientNeed::Item(kind)=need && content.items[kind.index()].kind==ItemKind::Key {
            if carried(kind)<pledged(&stacks,kind).checked_add(qty).ok_or(Failure::InvalidParams)? {return Err(Failure::MissingItems);}
            stacks.push((kind,qty));continue;
        }
        // An ingredient that has to be prepared is not taken for a line of any recipe that does not prepare it.
        let fits=|kind:ItemKindId|match need {IngredientNeed::Item(asked)=>kind==asked,IngredientNeed::AnyOf(group)=>content.food_group(kind)==Some(group)&&content.sound_in(recipe.id,kind)};
        // What is carried of the kinds this line takes, lowest kind first.
        let grouped:Vec<ItemKindId>;
        let loose:&[ItemKindId]=match &need {
            IngredientNeed::Item(kind)=>std::slice::from_ref(kind),
            IngredientNeed::AnyOf(group)=>{
                grouped=match content.runtime.ingredients_of_group(*group,content.ingredients.len()) {
                    Some(items)=>items.iter().copied().filter(|&kind|carried(kind)>0&&content.sound_in(recipe.id,kind)).collect(),
                    None=>content.ingredients.iter().filter(|def|def.group==Some(*group)&&carried(def.item)>0&&content.sound_in(recipe.id,def.item)).map(|def|def.item).collect(),
                };
                &grouped
            }
        };
        let mut left=qty;
        while left>0 {
            let graded=pantry.iter().enumerate().filter(|(_,held)|held.qty>0&&fits(held.kind)).map(|(at,held)|(held.grade,held.kind,Some(at),held.qty));
            let bought=loose.iter().filter_map(|&kind|{let free=carried(kind).saturating_sub(pledged(&stacks,kind));(free>0).then_some((PLAIN,kind,None,free))});
            let candidates=graded.chain(bought);
            // Between equals what is in the pantry goes first.
            let Some((grade,kind,at,free))=(if line==0 {candidates.max_by_key(|&(grade,kind,at,_)|(grade,at.is_some(),std::cmp::Reverse(kind)))}else{candidates.min_by_key(|&(grade,kind,at,_)|(grade,at.is_none(),kind))}) else {return Err(Failure::MissingItems);};
            let take=left.min(free);left-=take;
            if line==0 {main=Some(main.map_or(grade,|worst:u8|worst.min(grade)));}
            match at {
                Some(at)=>{
                    pantry.to_mut()[at].qty-=take;
                    match taken.iter_mut().find(|held|(held.kind,held.grade)==(kind,grade)) {Some(held)=>held.qty+=take,None=>taken.push(Graded {kind,grade,qty:take})}
                }
                None=>stacks.push((kind,take)),
            }
        }
    }
    Ok((taken,stacks,main))
}

#[cfg(test)]
mod ingredient_tests {
    use super::*;
    use a2_content::{FoodGroup,IngredientDef,ItemKindDef,ItemRarity,Made,Origin};

    fn content()->Content {
        let mut content=Content::empty("ingredients");
        for raw in 0..4 {
            let id=ItemKindId(raw);
            content.items.push(ItemKindDef {id,name:format!("ingredient-{raw}"),kind:if raw==2 {ItemKind::Key}else{ItemKind::Ingredient},rarity:ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None, armor_slot:None});
            if raw!=2 {content.ingredients.push(IngredientDef {item:id,group:Some(FoodGroup::Greens),from:Origin::Shop(None)});}
        }
        content
    }
    fn recipe(ingredients:Vec<(IngredientNeed,u16)>)->RecipeDef {
        RecipeDef {id:RecipeId(0),name:"dish".into(),craft:SkillId(0),station:a2_base::Station::Kitchen,tier:ItemRarity::Common,makes:Made::Item(ItemKindId(3)),quantity:1,difficulty:0,minutes:60,fuel:Vec::new(),parts:Vec::new(),keys:Vec::new(),ingredients,servings:None,batch_days:0,ages:false,needs_cask:false}
    }
    fn graded(kind:u16,grade:u8,qty:u16)->Graded {Graded {kind:ItemKindId(kind),grade,qty}}

    #[test]
    fn main_uses_best_grades_then_other_lines_use_worst_with_pantry_and_kind_ties() {
        let content=content();
        let held=vec![graded(0,1,1),graded(0,5,1),graded(1,PLAIN,1),graded(1,5,1)];let original=held.clone();
        let recipe=recipe(vec![(IngredientNeed::AnyOf(FoodGroup::Greens),2),(IngredientNeed::AnyOf(FoodGroup::Greens),2)]);
        assert_eq!(ingredients_from(&content,&held,&|kind|u16::from(kind==ItemKindId(0)),&recipe),Ok((vec![graded(0,5,1),graded(1,5,1),graded(0,1,1),graded(1,PLAIN,1)],Vec::new(),Some(5))));
        assert_eq!(held,original);
    }

    #[test]
    fn carried_only_lines_share_pledged_stock_without_using_an_unrelated_pantry() {
        let content=content();let held=vec![graded(1,4,7)];let original=held.clone();
        let recipe=recipe(vec![(IngredientNeed::Item(ItemKindId(0)),2),(IngredientNeed::Item(ItemKindId(0)),3)]);
        assert_eq!(ingredients_from(&content,&held,&|kind|if kind==ItemKindId(0) {5}else{0},&recipe),Ok((Vec::new(),vec![(ItemKindId(0),2),(ItemKindId(0),3)],Some(PLAIN))));
        assert_eq!(ingredients_from(&content,&held,&|kind|if kind==ItemKindId(0) {4}else{0},&recipe),Err(Failure::MissingItems));
        assert_eq!(held,original);
    }

    #[test]
    fn group_lines_take_carried_kinds_in_order_and_respect_prior_pledges() {
        let mut content=content();
        let recipe=recipe(vec![(IngredientNeed::AnyOf(FoodGroup::Greens),2),(IngredientNeed::AnyOf(FoodGroup::Greens),1)]);
        for resolved in [false,true] {
            if resolved {content.resolve_runtime().unwrap();}
            assert_eq!(ingredients_from(&content,&[],&|kind|match kind.0 {0=>1,3=>2,_=>0},&recipe),Ok((Vec::new(),vec![(ItemKindId(0),1),(ItemKindId(3),1),(ItemKindId(3),1)],Some(PLAIN))));
            assert_eq!(ingredients_from(&content,&[],&|kind|u16::from(kind==ItemKindId(3)),&recipe),Err(Failure::MissingItems));
        }
    }

    #[test]
    fn missing_later_line_preserves_the_callers_pantry_after_a_graded_take() {
        let content=content();let held=vec![graded(0,4,1),graded(3,2,3)];let original=held.clone();
        let recipe=recipe(vec![(IngredientNeed::Item(ItemKindId(0)),1),(IngredientNeed::Item(ItemKindId(1)),2)]);
        assert_eq!(ingredients_from(&content,&held,&|_|0,&recipe),Err(Failure::MissingItems));
        assert_eq!(held,original);
    }

    #[test]
    fn key_pledges_check_overflow_and_keys_are_always_carried() {
        let content=content();let held=vec![graded(2,5,1)];let original=held.clone();
        let mut recipe=recipe(vec![(IngredientNeed::Item(ItemKindId(2)),u16::MAX),(IngredientNeed::Item(ItemKindId(2)),1)]);
        assert_eq!(ingredients_from(&content,&held,&|_|u16::MAX,&recipe),Err(Failure::InvalidParams));
        recipe.ingredients[1].1=0;
        assert_eq!(ingredients_from(&content,&held,&|_|u16::MAX,&recipe),Ok((Vec::new(),vec![(ItemKindId(2),u16::MAX),(ItemKindId(2),0)],None)));
        recipe.ingredients=vec![(IngredientNeed::Item(ItemKindId(2)),1)];
        assert_eq!(ingredients_from(&content,&held,&|_|0,&recipe),Err(Failure::MissingItems));
        assert_eq!(held,original);
    }
}

/// Structural bounds on what one dwelling keeps: the lots in its store, the takings its
/// record remembers, and the lots it can have on sale.
pub const MAX_STORE:usize=32;
/// The type of weapon a person is for: that of their highest weapon aptitude, the lowest
/// type among equals; with no aptitude, the type of the weapon anyone is handed. `traits`
/// is what a sheet holds, so a person reads their own type off their own sheet.
pub fn starting_weapon_type(content:&Content,traits:impl Iterator<Item=(TraitId,u8)>)->Option<WeaponTypeId> {
    // Among equal aptitudes the commoner weapon type wins, then the lower id: most people
    // who are no better with one weapon than another pick up what most people pick up.
    let share=|of:WeaponTypeId|content.population.weapon_types.iter().find(|(known,_)|*known==of).map_or(0,|(_,share)|*share);
    traits.filter_map(|(kind,level)|match content.traits[kind.index()].about {TraitAbout::Weapon(of)=>Some((std::cmp::Reverse(level),std::cmp::Reverse(share(of)),of)),_=>None}).min().map(|(_,_,of)|of)
        .or_else(||content.items.get(content.population.weapon.index()).and_then(|item|item.weapon_type))
}

/// Standing strain affects only the owner's known state and the authored stat rows.
pub fn nerve_stat_of(content:&Content,traits:impl Iterator<Item=(TraitId,u8)>+Clone,conditions:impl Iterator<Item=(ConditionId,u8)>+Clone,stress:u16,stat:Stat,base:i32)->i32 {
    let collect=|stat|a2_content::stats::ModifierTotals::collect(stat,content.world_physics.fight_attribute_step,modifier_sources(content,traits.clone(),conditions.clone()));
    nerve_stat_with(content,&traits,stress,stat,base,collect)
}

/// Native reads use resolved source masks to omit sources that contribute zero to
/// steadiness. Rebuild runtime references after changing modifier membership; row
/// amounts and levels remain live. Raw observation reads use `nerve_stat_of` instead.
pub fn resolved_nerve_stat_of(content:&Content,traits:impl Iterator<Item=(TraitId,u8)>+Clone,conditions:impl Iterator<Item=(ConditionId,u8)>+Clone,stress:u16,stat:Stat,base:i32)->i32 {
    let collect=|stat| {
        if stat==Stat::Steadiness {
            let traits=traits.clone().filter(|(kind,_)|content.runtime.trait_modifies_steadiness(*kind));
            let conditions=conditions.clone().filter(|(kind,_)|content.runtime.condition_modifies_steadiness(*kind));
            a2_content::stats::ModifierTotals::collect(stat,content.world_physics.fight_attribute_step,modifier_sources(content,traits,conditions))
        } else {
            a2_content::stats::ModifierTotals::collect(stat,content.world_physics.fight_attribute_step,modifier_sources(content,traits.clone(),conditions.clone()))
        }
    };
    nerve_stat_with(content,&traits,stress,stat,base,collect)
}

// Collectors differ only in how they select personal sources. Keep threshold
// evaluation, Cold membership, early returns and both rounded stages identical.
fn nerve_stat_with(content:&Content,traits:&(impl Iterator<Item=(TraitId,u8)>+Clone),stress:u16,stat:Stat,base:i32,collect:impl Fn(Stat)->a2_content::stats::ModifierTotals)->i32 {
    // Each threshold has a different base and the same sources. Collect once, only
    // when a threshold is needed, so early returns retain their failure behavior.
    let steadiness=std::cell::OnceCell::new();
    let threshold=|at:u16|steadiness.get_or_init(||collect(Stat::Steadiness)).apply(i32::from(at)).clamp(1,100);
    if stat==Stat::DutyWeight&&content.nerve.levels.get(1).is_some_and(|level|i32::from(stress)<threshold(level.at)) {return base;}
    let totals=collect(stat);
    let value=totals.apply(base);
    // A steadiness query and its strain thresholds have identical personal
    // sources. Reuse the totals after the queried base has passed its own check.
    if stat==Stat::Steadiness {steadiness.set(totals).expect("steadiness is first collected for its own stat");}
    if stat==Stat::WarmthGain&&(*traits).clone().any(|(kind,_)|content.nerve_entries.iter().any(|entry|entry.mark==kind&&entry.effect==a2_content::NerveEffect::Cold)) {return 0;}
    let modifiers=content.nerve.levels.iter().filter(|row|i32::from(stress)>=threshold(row.at)).map(|row|(row.modifiers.as_slice(),1));
    let value=a2_content::stats::modified(stat,value,content.world_physics.fight_attribute_step,modifiers);
    // General strain tuning multiplies the finished personal rate so every
    // subjective sheet and both resolvers use the same gain share.
    if stat==Stat::StressGain {i32::try_from(mul_div(i64::from(value),i64::from(content.nerve.gain_share.get()),1000)).expect("a strain rate fits")} else {value}
}

/// The last authored strain level a person's stress reaches. All thresholds share
/// one set of personal modifiers and one set of strain modifiers while this read
/// leaves their state untouched. Keep the two applications separate: each floors,
/// and only the final threshold is clamped.
/// Whether `other` is family to `me`: their spouse, or someone they are courting. The world and every
/// controller read it from the same romance record, so both mean the same by it.
pub fn family(marriage:Option<&a2_protocol::MarriageStatus>,courtships:&[a2_protocol::CourtshipStatus],me:PlayerId,other:PlayerId)->bool {
    me!=other&&(marriage.and_then(|bond|bond.other(me))==Some(other)||courtships.iter().any(|courtship|courtship.partner==other))
}

/// Whether what a remembered meal remembers is live for the one who remembers it: the one it was
/// cooked with is someone they mourn; for the first meal cooked after a boss fell, they are in a
/// formed raid again; for a dish that won a cook-off, a cook-off is open where they stand. The
/// world and every controller read it here, so both mean the same by it.
pub fn memory_live(memory:&a2_protocol::MealMemory,losses:&[a2_protocol::LossStatus],in_raid:bool,cook_off_open:bool)->bool {
    match *memory {
        a2_protocol::MealMemory::WithLoved {loved}=>losses.iter().any(|loss|loss.deceased==loved),
        a2_protocol::MealMemory::AfterBoss {..}=>in_raid,
        a2_protocol::MealMemory::CookOffWon {..}=>cook_off_open,
    }
}

pub fn nerve_level_of(content:&Content,traits:impl Iterator<Item=(TraitId,u8)>,conditions:impl Iterator<Item=(ConditionId,u8)>,stress:u16)->u8 {
    let Some(last)=content.nerve.levels.last() else {return 0;};
    let steadiness=a2_content::stats::ModifierTotals::collect(Stat::Steadiness,content.world_physics.fight_attribute_step,modifier_sources(content,traits,conditions));
    // The scalar reverse search evaluates its last base before the ascending
    // strain thresholds. Retain that order so an overflowing base still fails.
    let last_value=steadiness.apply(i32::from(last.at));
    let mut met=0u32;
    for (index,row) in content.nerve.levels.iter().enumerate() {
        let value=if index+1==content.nerve.levels.len() {last_value}else{steadiness.apply(i32::from(row.at))};
        if i32::from(stress)>=value.clamp(1,100) {met|=1<<index;}
    }
    let strain=match content.runtime.nerve_strain(met,content.nerve.levels.len()) {
        Some((flat,scale))=>a2_content::stats::ModifierTotals::from_parts(flat,scale),
        None=>a2_content::stats::ModifierTotals::collect(Stat::Steadiness,content.world_physics.fight_attribute_step,content.nerve.levels.iter().enumerate().filter(|(index,_)|met&(1<<index)!=0).map(|(_,row)|(row.modifiers.as_slice(),1))),
    };
    (0..content.nerve.levels.len()).rev().find(|&level|{
        let value=if level+1==content.nerve.levels.len() {last_value}else{steadiness.apply(i32::from(content.nerve.levels[level].at))};
        i32::from(stress)>=strain.apply(value).clamp(1,100)
    }).map_or(0,|level|level as u8+1)
}

#[cfg(test)]
mod nerve_stat_tests {
    use super::*;
    use a2_content::stats::{FightAttribute,ModifierKind};
    use a2_content::{ConditionDef,NerveEffect,NerveEntryDef,NerveLevelDef,NerveNeed,TraitDef};

    // Keep the earlier reducer independent so rounding, source clamps and early
    // returns remain observable when the production aggregation changes.
    fn legacy_modified<'a>(stat:Stat,base:i32,sources:impl IntoIterator<Item=(&'a [ModifierDef],u8)>)->i32 {
        let (mut flat,mut scale)=(0i64,0i64);
        for (modifiers,level) in sources {
            let (mut own_flat,mut own_scale)=(0i64,0i64);
            for modifier in modifiers.iter().filter(|modifier|modifier.stat==stat) {
                let amount=i64::from(modifier.amount)*if modifier.per_level {i64::from(level)} else {1};
                match modifier.kind {ModifierKind::Flat=>own_flat+=amount,ModifierKind::Scale=>own_scale+=amount}
            }
            if matches!(stat,Stat::Fight(_)) {own_flat=own_flat.clamp(-2,2);}
            flat+=own_flat;scale+=own_scale;
        }
        i32::try_from(mul_div(i64::from(base)+flat,(1000+scale).max(0),1000)).expect("a modified stat fits")
    }

    fn legacy_nerve_stat(content:&Content,traits:&[(TraitId,u8)],conditions:&[(ConditionId,u8)],stress:u16,stat:Stat,base:i32)->i32 {
        let value=|stat,base|legacy_modified(stat,base,modifier_sources(content,traits.iter().copied(),conditions.iter().copied()));
        let threshold=|at:u16|value(Stat::Steadiness,i32::from(at)).clamp(1,100);
        if stat==Stat::DutyWeight&&content.nerve.levels.get(1).is_some_and(|level|i32::from(stress)<threshold(level.at)) {return base;}
        let value=value(stat,base);
        let cold=traits.iter().any(|&(kind,_)|content.nerve_entries.iter().any(|entry|entry.mark==kind&&entry.effect==NerveEffect::Cold));
        if cold&&stat==Stat::WarmthGain {return 0;}
        let modifiers=content.nerve.levels.iter().filter(|row|i32::from(stress)>=threshold(row.at)).map(|row|(row.modifiers.as_slice(),1));
        let value=legacy_modified(stat,value,modifiers);
        if stat==Stat::StressGain {i32::try_from(mul_div(i64::from(value),i64::from(content.nerve.gain_share.get()),1000)).unwrap()} else {value}
    }

    fn stats()->Vec<Stat> {
        let mut stats=vec![Stat::FatigueRate,Stat::RestRate,Stat::MendingRate,Stat::HpRecovery,Stat::StressGain,Stat::StressFade,Stat::ShakenAt,Stat::Steadiness,Stat::LeisureNeed,Stat::WarmthGain,Stat::TrustGain,Stat::ProposalValue,Stat::DutyWeight,Stat::PlainFood,Stat::Persuasion,Stat::ComfortNeed,Stat::XpGain,Stat::Carry,Stat::BeliefCapacity,Stat::Haggle,Stat::AlcoholTolerance,Stat::Notice];
        for id in [0,1] {
            stats.extend([Stat::StressGainFrom(StressCauseId(id)),Stat::Speed(SkillId(id)),Stat::HabitGain(HabitId(id)),Stat::ProficiencyGain(SkillId(id)),Stat::FamilyGain(WeaponTypeId(id)),Stat::Reach(SkillId(id)),Stat::Yield(SkillId(id)),Stat::Enjoys(PastimeId(id))]);
        }
        stats.extend(FightAttribute::ALL.iter().copied().map(Stat::Fight));
        stats.extend(a2_content::FoodGroup::ALL.iter().copied().map(Stat::EnjoysFood));
        stats
    }

    fn modifier(stat:Stat,kind:ModifierKind,amount:i16,per_level:bool)->ModifierDef {ModifierDef {stat,kind,amount,per_level}}

    fn content()->Content {
        let mut content=Content::empty("nerve-stat-test");
        for raw in 0..3 {content.traits.push(TraitDef::axis(TraitId(raw),&format!("source-{raw}")));}
        for raw in 0..2 {content.conditions.push(ConditionDef {id:ConditionId(raw),name:format!("condition-{raw}"),title:String::new(),slot:None,describe:String::new(),lasts_minutes:1,graded:true,modifiers:Vec::new(),in_a_fight:None,then:None});}
        for stat in stats() {
            content.traits[0].modifiers.extend([modifier(stat,ModifierKind::Flat,3,false),modifier(stat,ModifierKind::Scale,75,true)]);
            content.traits[1].modifiers.extend([modifier(stat,ModifierKind::Flat,-4,true),modifier(stat,ModifierKind::Scale,-125,false)]);
            content.conditions[0].modifiers.extend([modifier(stat,ModifierKind::Flat,1,true),modifier(stat,ModifierKind::Scale,40,true)]);
            content.conditions[1].modifiers.extend([modifier(stat,ModifierKind::Flat,-2,false),modifier(stat,ModifierKind::Scale,-70,true)]);
        }
        for (at,flat,scale) in [(20,2,-80),(40,-1,125),(60,4,-350),(80,-2,450),(100,1,-850)] {
            content.nerve.levels.push(NerveLevelDef {at,title:String::new(),modifiers:stats().into_iter().flat_map(|stat|[modifier(stat,ModifierKind::Flat,flat,false),modifier(stat,ModifierKind::Scale,scale,false)]).collect()});
        }
        content.nerve_entries.push(NerveEntryDef {persistent:false,id:NerveEntryId(0),fight:None,name:"cold".into(),title:String::new(),level:5,held:false,weight:1,need:NerveNeed::Any,effect:NerveEffect::Cold,mark:TraitId(2),amount:0,days:0,relation:None,leans:Vec::new()});
        content
    }

    #[test]
    fn packed_fight_attribute_step_limits_each_source_in_both_stat_stages() {
        let mut content=content();
        for source in &mut content.traits {source.modifiers.clear();}
        for source in &mut content.conditions {source.modifiers.clear();}
        let stat=Stat::Fight(FightAttribute::Might);
        content.traits[0].modifiers=vec![modifier(stat,ModifierKind::Flat,9,true)];
        content.traits[1].modifiers=vec![modifier(stat,ModifierKind::Flat,-9,true)];
        content.nerve.levels=vec![NerveLevelDef {at:0,title:String::new(),modifiers:vec![modifier(stat,ModifierKind::Flat,9,true)]}];
        for limit in [0,1,2,4] {
            content.world_physics.fight_attribute_step=limit;
            assert_eq!(stat_of(&content,[(TraitId(0),5)].into_iter(),[].into_iter(),stat,10),10+i32::from(limit));
            assert_eq!(stat_of(&content,[(TraitId(1),5)].into_iter(),[].into_iter(),stat,10),10-i32::from(limit));
            assert_eq!(stat_of(&content,[(TraitId(0),5),(TraitId(1),5)].into_iter(),[].into_iter(),stat,10),10,"opposite source contributions cancel");
            assert_eq!(nerve_stat_of(&content,[(TraitId(0),5)].into_iter(),[].into_iter(),1,stat,10),10+2*i32::from(limit),"held traits and standing strain each honor the packed source limit");
        }
    }

    #[test]
    fn general_strain_share_multiplies_the_finished_personal_rate() {
        let mut content=content();let traits=[(TraitId(0),3),(TraitId(1),2)];let conditions=[(ConditionId(0),2),(ConditionId(1),1)];
        for stress in [0,20,60,100] {
            content.nerve.gain_share=Permille::ONE;
            let full=nerve_stat_of(&content,traits.into_iter(),conditions.into_iter(),stress,Stat::StressGain,1000);
            let fade=nerve_stat_of(&content,traits.into_iter(),conditions.into_iter(),stress,Stat::StressFade,1000);
            content.nerve.gain_share=Permille::new(500);
            assert_eq!(nerve_stat_of(&content,traits.into_iter(),conditions.into_iter(),stress,Stat::StressGain,1000),i32::try_from(mul_div(i64::from(full),500,1000)).unwrap());
            assert_eq!(nerve_stat_of(&content,traits.into_iter(),conditions.into_iter(),stress,Stat::StressFade,1000),fade);
        }
    }
    #[test]
    fn nerve_stats_match_the_legacy_reducer_across_sources_levels_and_arguments() {
        let content=content();
        for cold in [false,true] {for level in [1,3,5] {for grade in [1,2,5] {
            let mut traits=vec![(TraitId(0),level),(TraitId(1),6-level)];
            if cold {traits.push((TraitId(2),1));}
            let conditions=[(ConditionId(0),grade),(ConditionId(1),6-grade)];
            for stress in 0..=101 {for stat in stats() {for base in [-13,0,1,17,999,1000] {
                assert_eq!(nerve_stat_of(&content,traits.iter().copied(),conditions.iter().copied(),stress,stat,base),legacy_nerve_stat(&content,&traits,&conditions,stress,stat,base),"{stat:?} stress={stress} base={base} cold={cold} level={level} grade={grade}");
            }}}
        }}}
    }

    fn checked_result(content:&Content,stat:Stat,base:i32,stress:u16)->Result<i32,String> {
        std::panic::catch_unwind(||nerve_stat_of(content,[(TraitId(0),255)].into_iter(),[].into_iter(),stress,stat,base)).map_err(|panic|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|message|(*message).to_owned())).expect("stat panic carries a message"))
    }

    fn checked_legacy(content:&Content,stat:Stat,base:i32,stress:u16)->Result<i32,String> {
        std::panic::catch_unwind(||legacy_nerve_stat(content,&[(TraitId(0),255)],&[],stress,stat,base)).map_err(|panic|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|message|(*message).to_owned())).expect("stat panic carries a message"))
    }

    fn legacy_nerve_level(content:&Content,traits:&[(TraitId,u8)],conditions:&[(ConditionId,u8)],stress:u16)->u8 {
        (0..content.nerve.levels.len()).rev().find(|&level|i32::from(stress)>=legacy_nerve_stat(content,traits,conditions,stress,Stat::Steadiness,i32::from(content.nerve.levels[level].at)).clamp(1,100)).map_or(0,|level|level as u8+1)
    }

    #[test]
    fn nerve_levels_match_scalar_thresholds_with_both_modifier_stages() {
        let mut content=content();
        for order in [vec![20,40,60,80,100],vec![100,20,80,40,60],vec![0,1,2,99,100],vec![100,100,100,100,100]] {
            for (row,at) in content.nerve.levels.iter_mut().zip(order) {row.at=at;}
            for level in [0,1,5,255] {for grade in [0,1,5,255] {
                let traits=[(TraitId(0),level),(TraitId(1),grade),(TraitId(2),1)];
                let conditions=[(ConditionId(0),grade),(ConditionId(1),level)];
                for stress in 0..=101 {
                    let scalar=(0..content.nerve.levels.len()).rev().find(|&at|i32::from(stress)>=nerve_stat_of(&content,traits.iter().copied(),conditions.iter().copied(),stress,Stat::Steadiness,i32::from(content.nerve.levels[at].at)).clamp(1,100)).map_or(0,|at|at as u8+1);
                    let actual=nerve_level_of(&content,traits.iter().copied(),conditions.iter().copied(),stress);
                    assert_eq!(actual,scalar,"stress={stress} level={level} grade={grade}");
                    assert_eq!(actual,legacy_nerve_level(&content,&traits,&conditions,stress),"stress={stress} level={level} grade={grade}");
                }
            }}
        }
    }

    #[test]
    fn nerve_level_keeps_each_stage_rounding_and_checks_before_clamps() {
        let mut content=content();
        for source in &mut content.traits {source.modifiers.clear();}
        content.traits[0].modifiers=vec![modifier(Stat::Steadiness,ModifierKind::Flat,-3,false),modifier(Stat::Steadiness,ModifierKind::Scale,-500,false)];
        content.nerve.levels=vec![NerveLevelDef {at:1,title:String::new(),modifiers:vec![modifier(Stat::Steadiness,ModifierKind::Flat,4,false),modifier(Stat::Steadiness,ModifierKind::Scale,500,false)]}];
        assert_eq!(nerve_level_of(&content,[(TraitId(0),1)].into_iter(),[].into_iter(),3),0,"the negative first stage floors before the strain modifiers apply");
        assert_eq!(nerve_level_of(&content,[(TraitId(0),1)].into_iter(),[].into_iter(),4),1,"the first stage is not clamped before strain modifiers apply");
        content.traits[0].modifiers=vec![modifier(Stat::Steadiness,ModifierKind::Flat,i16::MAX,true),modifier(Stat::Steadiness,ModifierKind::Scale,i16::MAX,true)];
        for stress in [0,100,u16::MAX] {
            assert!(std::panic::catch_unwind(||nerve_level_of(&content,[(TraitId(0),255)].into_iter(),[].into_iter(),stress)).is_err());
            assert!(std::panic::catch_unwind(||legacy_nerve_level(&content,&[(TraitId(0),255)],&[],stress)).is_err());
        }
        content.traits[0].modifiers=vec![modifier(Stat::Steadiness,ModifierKind::Scale,i16::MAX,true)];
        content.nerve.levels=vec![NerveLevelDef {at:u16::MAX,title:String::new(),modifiers:vec![modifier(Stat::Steadiness,ModifierKind::Scale,i16::MAX,false)]},NerveLevelDef {at:u16::MAX,title:String::new(),modifiers:vec![modifier(Stat::Steadiness,ModifierKind::Scale,i16::MAX,false)]}];
        assert_eq!(nerve_level_of(&content,[(TraitId(0),255)].into_iter(),[].into_iter(),99),0);
        assert_eq!(legacy_nerve_level(&content,&[(TraitId(0),255)],&[],99),0);
        assert!(std::panic::catch_unwind(||nerve_level_of(&content,[(TraitId(0),255)].into_iter(),[].into_iter(),100)).is_err(),"the strain stage overflows before the final clamp");
        assert!(std::panic::catch_unwind(||legacy_nerve_level(&content,&[(TraitId(0),255)],&[],100)).is_err());
        content.nerve.levels.clear();
        assert_eq!(nerve_level_of(&content,[(TraitId(u16::MAX),255)].into_iter(),[(ConditionId(u16::MAX),255)].into_iter(),u16::MAX),0,"empty levels do not read modifier sources");
    }

    #[test]
    fn lazy_thresholds_and_early_returns_preserve_checked_failures() {
        let mut content=content();
        for source in &mut content.traits {source.modifiers.clear();}
        content.nerve_entries[0].mark=TraitId(0);
        let overflowing=|stat|[modifier(stat,ModifierKind::Flat,i16::MAX,true),modifier(stat,ModifierKind::Scale,i16::MAX,true)];
        content.traits[0].modifiers.extend(overflowing(Stat::Steadiness));
        assert_eq!(checked_result(&content,Stat::WarmthGain,1000,100),Ok(0));
        assert_eq!(checked_result(&content,Stat::WarmthGain,1000,100),checked_legacy(&content,Stat::WarmthGain,1000,100));
        assert!(checked_result(&content,Stat::HpRecovery,1000,100).is_err());
        assert_eq!(checked_result(&content,Stat::HpRecovery,1000,100),checked_legacy(&content,Stat::HpRecovery,1000,100));
        content.nerve.levels.clear();
        assert_eq!(checked_result(&content,Stat::HpRecovery,1000,100),Ok(1000));
        content.traits[0].modifiers=overflowing(Stat::WarmthGain).to_vec();
        assert!(checked_result(&content,Stat::WarmthGain,1000,100).is_err(),"the stat is computed before a cold mark stops warmth");
        assert_eq!(checked_result(&content,Stat::WarmthGain,1000,100),checked_legacy(&content,Stat::WarmthGain,1000,100));
        content.nerve.levels=vec![NerveLevelDef {at:20,title:String::new(),modifiers:Vec::new()},NerveLevelDef {at:40,title:String::new(),modifiers:Vec::new()}];
        content.traits[0].modifiers=overflowing(Stat::DutyWeight).to_vec();
        assert_eq!(checked_result(&content,Stat::DutyWeight,i32::MAX,39),Ok(i32::MAX));
        assert_eq!(checked_result(&content,Stat::DutyWeight,i32::MAX,39),checked_legacy(&content,Stat::DutyWeight,i32::MAX,39));
        assert!(checked_result(&content,Stat::DutyWeight,i32::MAX,40).is_err());
        assert_eq!(checked_result(&content,Stat::DutyWeight,i32::MAX,40),checked_legacy(&content,Stat::DutyWeight,i32::MAX,40));
    }

    #[test]
    fn raw_nerve_stats_read_definition_edits_without_runtime_resolution() {
        let mut content=Content::empty("live-stat-read");
        content.traits.push(TraitDef::axis(TraitId(0),"source"));
        content.nerve.levels.push(NerveLevelDef {at:40,title:String::new(),modifiers:vec![modifier(Stat::HpRecovery,ModifierKind::Flat,7,false)]});
        let read=|content:&Content|nerve_stat_of(content,[(TraitId(0),1)].into_iter(),[].into_iter(),35,Stat::HpRecovery,1000);
        assert_eq!(read(&content),1000);
        content.resolve_runtime().unwrap();
        content.traits[0].modifiers.push(modifier(Stat::Steadiness,ModifierKind::Flat,-10,false));
        assert_eq!(read(&content),1007,"an added source row is live without rebuilding masks");
        content.traits[0].modifiers[0].amount=10;
        assert_eq!(read(&content),1000,"an edited amount is live without rebuilding masks");
        content.traits[0].modifiers.clear();
        assert_eq!(read(&content),1000);
    }
}

#[cfg(test)]
mod relief_numeric_tests {
    use super::*;
    fn pastime()->PastimeDef {PastimeDef {id:PastimeId(0),name:String::new(),title:String::new(),describe:String::new(),needs:None,fee:0,eases_per_hour:u16::MAX,leaves:None,company:Company::Alone,liked_by:Vec::new(),also_gives:None}}
    #[test]
    fn relief_rounds_every_amplified_stage_before_the_next_share() {
        let rules=LeisureDef {company_bonus:731,comfort_step:41,feast_bonus:127,..Default::default()};
        let pastime=pastime();
        for (minutes,enjoys,fresh) in [(360,i64::from(i32::MAX),999),(u32::MAX,1000,777),(137,333,733)] {
            let occasion=Occasion {enjoys,fresh,company:true,comfort:7,feast:true};
            let mut exact=i64::from(pastime.eases_per_hour)*i64::from(minutes)*1000;
            for share in [enjoys,fresh,1731,1287,1127] {exact=i64::try_from((i128::from(exact)*i128::from(share)).div_euclid(1000)).unwrap();}
            assert_eq!(eases(&rules,&pastime,minutes,&occasion),exact.div_euclid(60));
        }
    }
    #[test]
    fn a_later_zero_share_does_not_hide_an_overflowing_relief_stage() {
        let occasion=Occasion {enjoys:i64::from(i32::MAX),fresh:0,company:false,comfort:0,feast:false};
        assert!(std::panic::catch_unwind(||eases(&LeisureDef::default(),&pastime(),u32::MAX,&occasion)).is_err());
    }
}

#[cfg(test)]
mod occasion_ingress_tests {
    use super::*;
    #[test]
    fn occasion_requires_personal_enjoyment_and_authored_freshness_domains() {
        let pastime=PastimeDef {id:PastimeId(0),name:String::new(),title:String::new(),describe:String::new(),needs:None,fee:0,eases_per_hour:0,leaves:None,company:Company::Alone,liked_by:Vec::new(),also_gives:None};
        for (enjoys,fresh) in [(-1,1000),(i64::from(i32::MAX)+1,1000),(1000,-1),(1000,i64::from(u16::MAX)+1)] {
            let occasion=Occasion {enjoys,fresh,company:false,comfort:0,feast:false};
            assert!(std::panic::catch_unwind(||eases(&LeisureDef::default(),&pastime,1,&occasion)).is_err());
        }
    }
}
