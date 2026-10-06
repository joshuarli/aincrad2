//! Reckonings a resolver and a decision both make: what a thing is worth, what a pastime
//! eases, what a stat comes to. Each reads the pack and plain values, never the world, so
//! that what a person expects and what then happens are computed by one definition.
use a2_base::ids::*;
use a2_base::fixed::{mul_div, Permille};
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
    a2_content::stats::modified(stat,base,modifier_sources(content,traits,conditions))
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
pub struct Occasion {pub enjoys:i64,pub fresh:i64,pub company:bool,pub comfort:u8,pub feast:bool}
/// What `minutes` of a pastime eases, in thousandths of a point of stress, so that someone
/// comparing two pastimes sees differences a whole point would hide.
pub fn eases(rules:&LeisureDef,pastime:&PastimeDef,minutes:u32,occasion:&Occasion)->i64 {
    let Occasion {enjoys,fresh,company,comfort,feast}=*occasion;
    let mut worth=i64::from(pastime.eases_per_hour)*i64::from(minutes)*1000;
    for share in [enjoys,fresh,1000+if company {i64::from(rules.company_bonus)} else {0},1000+i64::from(comfort)*i64::from(rules.comfort_step),1000+if feast {i64::from(rules.feast_bonus)} else {0}] {worth=mul_div(worth,share,1000);}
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
    let graded=(1000+(i64::from(grade.max(1))-i64::from(PLAIN))*i64::from(content.apothecary.per_grade)).max(100);
    mul_div(graded,potency,1000)
}

/// The most batches one person may have standing at once.
pub const MAX_BATCHES:usize=4;

/// What a recipe's ingredient lines would take from a pantry and from what is carried,
/// and the grade of the main ingredient: the first line's, at the worst of what is taken
/// for it. The main line is filled from the best there is and every other from the
/// worst, so a fine thing is spent where it shows. An ingredient carried as it was
/// bought has no grade of its own and counts as a plain one; a key is always carried.
#[allow(clippy::type_complexity)]
pub fn ingredients_from(content:&a2_content::Content,held:&[Graded],carried:&dyn Fn(ItemKindId)->u16,recipe:&RecipeDef)->Result<(Vec<Graded>,Vec<(ItemKindId,u16)>,Option<u8>),Failure> {
    let mut pantry=held.to_vec();
    let (mut taken,mut stacks,mut main)=(Vec::<Graded>::new(),Vec::<(ItemKindId,u16)>::new(),None);
    let pledged=|stacks:&[(ItemKindId,u16)],kind:ItemKindId|stacks.iter().filter(|(held,_)|*held==kind).map(|(_,count)|*count).sum::<u16>();
    for (line,&(need,qty)) in recipe.ingredients.iter().enumerate() {
        if let IngredientNeed::Item(kind)=need && content.items[kind.index()].kind==ItemKind::Key {
            if carried(kind)<pledged(&stacks,kind).checked_add(qty).ok_or(Failure::InvalidParams)? {return Err(Failure::MissingItems);}
            stacks.push((kind,qty));continue;
        }
        let fits=|kind:ItemKindId|match need {IngredientNeed::Item(asked)=>kind==asked,IngredientNeed::AnyOf(group)=>content.food_group(kind)==Some(group)};
        // What is carried of the kinds this line takes, lowest kind first.
        let loose:Vec<ItemKindId>=match need {
            IngredientNeed::Item(kind)=>vec![kind],
            IngredientNeed::AnyOf(group)=>content.ingredients.iter().filter(|def|def.group==group).map(|def|def.item).collect(),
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
                    pantry[at].qty-=take;
                    match taken.iter_mut().find(|held|(held.kind,held.grade)==(kind,grade)) {Some(held)=>held.qty+=take,None=>taken.push(Graded {kind,grade,qty:take})}
                }
                None=>stacks.push((kind,take)),
            }
        }
    }
    Ok((taken,stacks,main))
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
    let threshold=|at:u16|stat_of(content,traits.clone(),conditions.clone(),Stat::Steadiness,i32::from(at)).clamp(1,100);
    if stat==Stat::DutyWeight&&content.nerve.levels.get(1).is_some_and(|level|i32::from(stress)<threshold(level.at)) {return base;}
    let value=stat_of(content,traits.clone(),conditions.clone(),stat,base);
    let cold=traits.clone().any(|(kind,_)|content.nerve_entries.iter().any(|entry|entry.mark==kind&&entry.effect==a2_content::NerveEffect::Cold));
    if cold&&stat==Stat::WarmthGain {return 0;}
    let modifiers=content.nerve.levels.iter().filter(|row|i32::from(stress)>=threshold(row.at)).map(|row|(row.modifiers.as_slice(),1));
    a2_content::stats::modified(stat,value,modifiers)
}
