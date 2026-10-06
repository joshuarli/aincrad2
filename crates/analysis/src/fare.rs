//! What a run's eating and drinking came to, in numbers: how well people were fed, what
//! food and drink were of all that was spent, how far the habits got, and what was said
//! and promised drunk.
use std::collections::BTreeMap;
use a2_base::fixed::mul_div;
use a2_content::Content;
use a2_sim::World;
use crate::statistics::percentile;

pub(crate) fn measure(world:&World,content:&Content,values:&mut BTreeMap<String,i64>) {
    let Some(fare)=content.fare.as_ref() else {return;};
    let tallies=||world.players.iter().map(|player|&player.larder.tally);
    let sum=|of:&dyn Fn(&a2_sim::life::Tally)->i64|tallies().map(of).sum::<i64>();
    // A person-day is a whole day someone lived through; it was fed if a dish was eaten in it.
    let (days,fed)=(sum(&|tally|i64::from(tally.days)),sum(&|tally|i64::from(tally.fed_days)));
    values.insert("fare.person_days".into(),days);
    values.insert("fare.fed_days".into(),fed);
    if days>0 {values.insert("fare.fed_day_share_permille".into(),mul_div(fed,1000,days));}
    let lived=tallies().filter(|tally|tally.days>0).count() as i64;
    if lived>0 {values.insert("fare.people_fed_most_days_permille".into(),mul_div(tallies().filter(|tally|tally.days>0&&u32::from(tally.fed_days)*2>u32::from(tally.days)).count() as i64,1000,lived));}
    values.insert("fare.hungry_at_end".into(),world.players.iter().filter(|player|player.is_alive()&&player.conditions.iter().any(|held|held.kind==fare.floor)).count() as i64);
    for (name,of) in [("meals",&(|tally:&a2_sim::life::Tally|i64::from(tally.meals)) as &dyn Fn(&a2_sim::life::Tally)->i64),("cups",&|tally|i64::from(tally.cups)),("drinks",&|tally|i64::from(tally.drinks)),("drunk_days",&|tally|i64::from(tally.drunk_days))] {values.insert(format!("fare.{name}"),sum(of));}
    // Spending is everything that left the world through a shop, an inn or a fee.
    let (food,drink,spending)=(sum(&|tally|i64::from(tally.spent_food)),sum(&|tally|i64::from(tally.spent_drink)),i64::try_from(world.money_sinks).expect("money fits"));
    values.insert("fare.spent_food".into(),food);values.insert("fare.spent_drink".into(),drink);values.insert("fare.spending".into(),spending);
    if spending>0 {
        values.insert("fare.food_share_permille".into(),mul_div(food,1000,spending));
        values.insert("fare.food_and_drink_share_permille".into(),mul_div(food+drink,1000,spending));
    }
    values.insert("fare.of_drinking_age".into(),world.players.iter().filter(|player|player.sheet.age>=fare.drinking_age).count() as i64);
    // How far each habit of the cup got: who it has any hold of at the end, how far the
    // furthest and the middle one of them are gone, and who is past each threshold.
    for habit in [fare.alcohol,fare.caffeine] {
        let def=&content.habits[habit.index()];
        let levels:Vec<u32>=world.players.iter().filter_map(|player|player.habits.iter().find(|known|known.kind==habit)).map(|known|u32::from(known.level)).collect();
        let prefix=format!("fare.habit.{}",def.name);
        values.insert(format!("{prefix}.holders"),levels.len() as i64);
        values.insert(format!("{prefix}.max"),i64::from(levels.iter().copied().max().unwrap_or(0)));
        if let Some(middle)=percentile(&levels,50) {values.insert(format!("{prefix}.p50"),i64::from(middle));}
        values.insert(format!("{prefix}.tolerant_at_end"),levels.iter().filter(|level|**level>=u32::from(def.tolerance_at)).count() as i64);
        values.insert(format!("{prefix}.dependent_at_end"),levels.iter().filter(|level|**level>=u32::from(def.dependence_at)).count() as i64);
    }
    let kind=|event:&a2_sim::state::ChronicleEvent|content.chronicle_kinds[event.kind.index()].name.as_str();
    let people=|name:&str|world.chronicle.iter().filter(|event|kind(event)==name).filter_map(|event|event.actors.first().copied()).collect::<std::collections::BTreeSet<_>>().len() as i64;
    values.insert("fare.became_dependent_people".into(),people("became-dependent"));
    values.insert("fare.got_out_people".into(),people("got-out"));
    values.insert("fare.secrets_slipped".into(),world.chronicle.iter().filter(|event|kind(event)=="secret-slipped").count() as i64);
    // A promise made drunk is broken if any obligation of the one who made it was, kept if
    // one was kept and none broken, and otherwise still open, withdrawn or void.
    let (mut promises,mut kept,mut broken)=(0i64,0i64,0i64);
    for promise in world.chronicle.iter().filter(|event|kind(event)=="drunk-promise") {
        promises+=1;
        let settled=|name:&str|world.chronicle[promise.id.index()+1..].iter().any(|event|event.commitment==promise.commitment&&event.actors.first()==promise.actors.first()&&kind(event)==name);
        if settled("commitment-broken") {broken+=1;} else if settled("commitment-kept") {kept+=1;}
    }
    values.insert("fare.drunk_promises".into(),promises);values.insert("fare.drunk_promises_kept".into(),kept);values.insert("fare.drunk_promises_broken".into(),broken);
}
