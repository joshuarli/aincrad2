//! What a run's eating and drinking came to, in numbers: how well people were fed, what
//! food and drink were of all that was spent, how far the habits got, and what was said
//! and promised drunk.
use std::collections::BTreeMap;
use a2_base::fixed::mul_div;
use a2_content::Content;
use a2_sim::World;
use crate::statistics::percentile;

pub(crate) fn measure(world:&World,content:&Content,values:&mut BTreeMap<String,i64>,view:Option<&a2_model::chronicle::ChronicleViewCell<'_>>) {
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
    let mut dependent=std::collections::BTreeSet::new();
    let mut recovered=std::collections::BTreeSet::new();
    let mut secrets=0i64;
    let mut promises=Vec::new();
    let mut outcomes=BTreeMap::new();
    crate::walk::for_each_event(world,view,|position,event| {
        let key=(event.commitment,event.actors.first().copied());
        match content.chronicle_kinds[event.kind.index()].name.as_str() {
            "became-dependent" => {dependent.extend(event.actors.first().copied());}
            "got-out" => {recovered.extend(event.actors.first().copied());}
            "secret-slipped" => secrets+=1,
            "drunk-promise" => promises.push((event.id.index(),key)),
            "commitment-broken" | "commitment-kept" | "commitment-withdrawn" => {
                let slot=match content.chronicle_kinds[event.kind.index()].name.as_str() {"commitment-broken"=>0,"commitment-kept"=>1,_=>2};
                outcomes.entry(key).or_insert([None;3])[slot]=Some(position);
            }
            _ => {}
        }
    });
    values.insert("fare.became_dependent_people".into(),dependent.len() as i64);
    values.insert("fare.got_out_people".into(),recovered.len() as i64);
    values.insert("fare.secrets_slipped".into(),secrets);
    let (mut kept,mut broken,mut withdrawn)=(0i64,0i64,0i64);
    for (id,key) in &promises {
        if let Some(positions)=outcomes.get(key) {
            if positions[0].is_some_and(|position|position>*id) {broken+=1;} else if positions[1].is_some_and(|position|position>*id) {kept+=1;} else if positions[2].is_some_and(|position|position>*id) {withdrawn+=1;}
        }
    }
    let promises=promises.len() as i64;
    values.insert("fare.drunk_promises".into(),promises);values.insert("fare.drunk_promises_kept".into(),kept);values.insert("fare.drunk_promises_broken".into(),broken);values.insert("fare.drunk_promises_withdrawn".into(),withdrawn);
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{CommitmentId,EventId,LocationId,PlayerId};
    use a2_base::SimTime;
    use a2_sim::state::{ChronicleEvent,HabitState};

    #[test]
    fn a_runs_eating_drinking_habits_and_drunk_promises_are_counted_from_what_happened() {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=4;
        let mut world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);world.chronicle.clear();
        let fare=content.fare.as_ref().expect("the shipped pack has rules for eating");
        for (player,(days,fed,spent_food,spent_drink)) in world.players.iter_mut().zip([(10,9,60,20),(10,6,30,0),(10,5,10,0),(0,0,0,0)]) {
            player.larder.tally=a2_sim::life::Tally {days,fed_days:fed,spent_food,spent_drink,..Default::default()};
        }
        world.money_sinks=400;
        let dependence=content.habits[fare.alcohol.index()].dependence_at;
        world.players[0].habits=vec![HabitState {kind:fare.alcohol,level:dependence,last_use_day:0}];
        world.players[1].habits=vec![HabitState {kind:fare.alcohol,level:dependence-1,last_use_day:0}];
        let mut record=|kind:&str,actors:&[u32],commitment:Option<u32>|{
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            world.chronicle.push(ChronicleEvent {id,time:SimTime(id.0),kind:content.chronicle_kinds.iter().find(|definition|definition.name==kind).unwrap().id,actors:actors.iter().copied().map(PlayerId).collect(),location:LocationId(0),reasons:vec![],item:None,commitment:commitment.map(CommitmentId),value:0,expedition:None,fact:None,second:None});
        };
        // Someone else's keeping of the same agreement is not the promiser's, and what was
        // settled before the promise is not its outcome.
        record("commitment-broken",&[0,1],Some(0));
        for (commitment,outcome) in [(0,Some("commitment-kept")),(1,Some("commitment-broken")),(2,Some("commitment-withdrawn")),(3,None)] {
            record("drunk-promise",&[0,1],Some(commitment));
            record("commitment-kept",&[1,0],Some(commitment));
            if let Some(outcome)=outcome {record(outcome,&[0,1],Some(commitment));}
        }
        record("commitment-kept",&[0,1],Some(1));
        record("commitment-broken",&[],None);
        record("drunk-promise",&[],None);
        record("commitment-withdrawn",&[],None);
        record("drunk-promise",&[2],None);
        record("commitment-kept",&[2],None);
        record("drunk-promise",&[],Some(7));
        record("commitment-broken",&[],Some(7));
        for speaker in [0,0,2] {record("secret-slipped",&[speaker,1],None);}
        for (kind,who) in [("became-dependent",0),("became-dependent",0),("became-dependent",2),("got-out",2)] {record(kind,&[who],None);}
        let mut values=BTreeMap::new();
        measure(&world,&content,&mut values,None);
        world.chronicle.seal(4,|_|false);world.chronicle.seal(12,|_|false);
        let mut sealed=BTreeMap::new();measure(&world,&content,&mut sealed,None);assert_eq!(sealed,values);
        let read=|name:&str|values.get(name).copied().unwrap_or_else(||panic!("{name} is measured"));
        assert_eq!((read("fare.person_days"),read("fare.fed_days"),read("fare.fed_day_share_permille")),(30,20,666));
        assert_eq!(read("fare.people_fed_most_days_permille"),666,"two of the three who lived a day; exactly half is not most");
        assert_eq!((read("fare.food_share_permille"),read("fare.food_and_drink_share_permille")),(250,300));
        assert_eq!((read("fare.habit.alcohol.holders"),read("fare.habit.alcohol.max"),read("fare.habit.alcohol.dependent_at_end"),read("fare.habit.alcohol.tolerant_at_end")),(2,i64::from(dependence),1,2));
        assert_eq!((read("fare.became_dependent_people"),read("fare.got_out_people"),read("fare.secrets_slipped")),(2,1,3));
        assert_eq!((read("fare.drunk_promises"),read("fare.drunk_promises_kept"),read("fare.drunk_promises_broken"),read("fare.drunk_promises_withdrawn")),(7,2,2,2),"one broken though later kept, and one still open");
    }
}
