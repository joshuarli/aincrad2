//! The pack's one `fare` block: the rules of the table and the cup. Every field is
//! written once, by name; a number is held to its range and a name must be the name of
//! a condition, a habit or a food group of the pack.

use super::*;
use a2_base::ids::{ConditionId, HabitId};

/// The fields that name a condition, a habit, a grade, a share in permille, a minute of
/// the day, and any other count. `savour` is the only one written more than once.
const CONDITIONS:&[&str]=&["fed","floor","raw","homesick","alert","jittery","tipsy","drunk"];
const HABITS:&[&str]=&["caffeine","alcohol"];
const GRADES:&[&str]=&["arrive-grade","shop-grade","house-grade","comfort-grade","fine-grade","ration-grade"];
const SHARES:&[&str]=&["repeat-savour","raw-risk","game-chance","tipsy-share","slip-chance","meal-budget","cup-budget","drink-budget","cup-habit","cup-ambition","drink-sociability","favourite-odds","ration-fed","ration-savour"];
const MINUTES_OF_DAY:&[&str]=&["cup-from","cup-until","evening-from"];
const COUNTS:&[&str]=&["last-meals","drinking-age","tolerance","habit-tolerance","loose-proposals","eat-score","cup-score","drink-score","fed-margin","departure-margin","reserve-meals","drink-stress","favourite-multiple","plain-difficulty"];

/// Whether a field of the block may be written more than once, in which case an overlay
/// patches the line with the same first value and adds any other.
pub(super) fn repeated(category:&str,field:&str)->bool {category=="fare" && matches!(field,"savour"|"seat")}

pub(super) fn compile(source:&SourceNode,ids:&Ids,pack:&mut Content)->Result<()> {
    if pack.fare.is_some() {return Err(source.error("a pack has one fare block"));}
    let node=&source.node;
    if !node.entries().is_empty() {return Err(source.error("fare takes no name and no properties"));}
    let mut seen=BTreeSet::new();
    for child in children(node) {
        let name=child.name();
        let (texts,wholes)=if name=="savour" {(2,0)} else if name=="seat" {(1,0)} else if CONDITIONS.contains(&name) || HABITS.contains(&name) {(1,0)} else if GRADES.contains(&name) || SHARES.contains(&name) || MINUTES_OF_DAY.contains(&name) || COUNTS.contains(&name) {(0,1)} else {return Err(source.error(format!("unknown field {name}")));};
        if !matches!(name,"savour"|"seat") && !seen.insert(name) {return Err(source.error(format!("duplicate field {name}")));}
        if wholes>0 && child.entries().iter().any(|entry|matches!(entry.value(),kdl::Value::UnsignedInteger(_))) {return Err(source.error(format!("{name} is outside the signed integer range")));}
        let fits=child.entries().len()==texts+wholes && child.entries().iter().all(|entry|entry.name().is_none()) && (0..texts).all(|index|string(child,index).is_some()) && (0..wholes).all(|index|integer(child,index).is_some());
        if !fits || child.children().is_some() {return Err(source.error(format!("{name} takes {}",match (texts,wholes) {(2,_)=>"a food group and a condition",(1,_)=>"one name",_=>"one integer"})));}
    }
    let named=|category:&str,name:&str|ids.values.get(&(category.to_owned(),name.to_owned())).copied().ok_or_else(||source.error(format!("unknown {category} {name}")));
    let condition=|field:&str|named("condition",&text(node,field).ok_or_else(||source.error(format!("missing string {field}")))?).map(ConditionId);
    let habit=|field:&str|named("habit",&text(node,field).ok_or_else(||source.error(format!("missing string {field}")))?).map(HabitId);
    let whole=|field:&str,least:i64,most:i64|{
        let found=number(node,field).ok_or_else(||source.error(format!("missing integer {field}")))?;
        if !(least..=most).contains(&found) {return Err(source.error(format!("{field} must be within {least}..{most}")));}
        Ok(found)
    };
    let grade=|field:&str|whole(field,1,5).map(|found|found as u8);
    let share=|field:&str|whole(field,0,1000).map(|found|found as u16);
    let minute=|field:&str|whole(field,0,1439).map(|found|found as u16);
    let count=|field:&str,most:i64|whole(field,0,most);
    let mut savours=Vec::new();
    for child in children(node).iter().filter(|child|child.name()=="savour") {
        let group=string(child,0).expect("checked above");
        let group=FoodGroup::parse(group).filter(|group|group.is_savour()).ok_or_else(||source.error(format!("unknown savour {group}")))?;
        if savours.iter().any(|(known,_)|*known==group) {return Err(source.error(format!("duplicate savour {}",group.name())));}
        savours.push((group,ConditionId(named("condition",string(child,1).expect("checked above"))?)));
    }
    let mut seats=Vec::new();
    for child in children(node).iter().filter(|child|child.name()=="seat") {
        let place=string(child,0).and_then(SeatPlace::parse).ok_or_else(||source.error("a seat is town, home or wild"))?;
        if seats.contains(&place) {return Err(source.error(format!("duplicate seat {}",place.name())));}
        seats.push(place);
    }
    let fare=FareDef {
        fed:condition("fed")?,arrive_grade:grade("arrive-grade")?,ration_fed:share("ration-fed")?,ration_grade:grade("ration-grade")?,ration_savour:share("ration-savour")?,plain_difficulty:count("plain-difficulty",1000)? as u16,seats,floor:condition("floor")?,raw:condition("raw")?,savours,
        last_meals:count("last-meals",MAX_LAST_MEALS as i64)? as u8,repeat_savour:share("repeat-savour")?,raw_risk:share("raw-risk")?,game_chance:share("game-chance")?,
        shop_grade:grade("shop-grade")?,house_grade:grade("house-grade")?,homesick:condition("homesick")?,comfort_grade:grade("comfort-grade")?,fine_grade:grade("fine-grade")?,favourite_multiple:whole("favourite-multiple",1,1000)? as u16,favourite_odds:share("favourite-odds")?,
        alert:condition("alert")?,jittery:condition("jittery")?,caffeine:habit("caffeine")?,tipsy:condition("tipsy")?,drunk:condition("drunk")?,alcohol:habit("alcohol")?,
        drinking_age:count("drinking-age",i64::from(u8::MAX))? as u8,tolerance:whole("tolerance",1,i64::from(u16::MAX))? as u16,tipsy_share:share("tipsy-share")?,habit_tolerance:whole("habit-tolerance",1000,i64::from(u16::MAX))? as u16,
        slip_chance:share("slip-chance")?,loose_proposals:count("loose-proposals",i64::from(u16::MAX))? as u16,
        eat_score:count("eat-score",i64::from(u16::MAX))? as u16,cup_score:count("cup-score",i64::from(u16::MAX))? as u16,drink_score:count("drink-score",i64::from(u16::MAX))? as u16,
        fed_margin:count("fed-margin",1440)? as u16,departure_margin:count("departure-margin",1440)? as u16,meal_budget:share("meal-budget")?,cup_budget:share("cup-budget")?,drink_budget:share("drink-budget")?,reserve_meals:count("reserve-meals",i64::from(u8::MAX))? as u8,
        cup_from:minute("cup-from")?,cup_until:minute("cup-until")?,cup_habit:share("cup-habit")?,cup_ambition:share("cup-ambition")?,
        evening_from:minute("evening-from")?,drink_sociability:share("drink-sociability")?,drink_stress:count("drink-stress",i64::from(u16::MAX))? as u16,
    };
    pack.fare=Some(fare);
    Ok(())
}

/// What the block says of the rest of the pack, once every table is full: the meal
/// conditions hold the meal slot, the cup's hold theirs, and a savour holds none, so
/// that a meal, a savour, a cup and a drink never displace one another.
pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    let (Some(fare),Some(source))=(pack.fare.as_ref(),nodes.iter().find(|source|source.category()=="fare")) else {return Ok(());};
    use a2_content::stats::ConditionSlot;
    let slot=|condition:ConditionId|pack.conditions[condition.index()].slot;
    for (field,condition,wanted) in [("fed",fare.fed,ConditionSlot::Meal),("floor",fare.floor,ConditionSlot::Meal),("raw",fare.raw,ConditionSlot::Meal),("alert",fare.alert,ConditionSlot::Stimulant),("jittery",fare.jittery,ConditionSlot::Stimulant),("tipsy",fare.tipsy,ConditionSlot::Drink),("drunk",fare.drunk,ConditionSlot::Drink)] {
        if slot(condition)!=Some(wanted) {return Err(source.error(format!("{field} must be a condition of the {} slot",wanted.name())));}
    }
    if !pack.conditions[fare.fed.index()].graded {return Err(source.error("fed must be a graded condition"));}
    if let Some((group,_))=fare.savours.iter().find(|(_,condition)|slot(*condition).is_some()) {return Err(source.error(format!("the savour of {} must hold no slot",group.name())));}
    if fare.house_grade<fare.shop_grade {return Err(source.error("house-grade must not be below shop-grade"));}
    if fare.cup_from>fare.cup_until {return Err(source.error("cup-from must not be after cup-until"));}
    Ok(())
}
