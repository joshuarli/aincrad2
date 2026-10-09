//! Saved observations of nerve, physical care, homes and leisure.
use super::Result;
use a2_sim::World;
use a2_sim::tuning_trace::TuningEvent;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

// Comfort costs come from lifetime money ledgers, so their reported share
// needs an exact product wider than the final i64 ratio.
fn reading(section:&str,marker:&str,day:u32,numerator:Option<u64>,denominator:Option<u64>,reason:Option<&str>)->Value {
    let valid=reason.is_none()&&numerator.is_some()&&denominator.is_some_and(|count|count>0);
    let reason=if valid {None}else{Some(reason.unwrap_or("zero denominator"))};
    json!({"section":section,"marker":marker,"day":day,"status":if valid {"observed"}else{"unobserved"},
        "numerator":numerator,"denominator":denominator,
        "value_milli":if valid {Some(i64::try_from((i128::from(i64::try_from(numerator.unwrap()).expect("marker numerator fits"))*i128::from(1000)).div_euclid(i128::from(i64::try_from(denominator.unwrap()).expect("marker denominator fits")))).expect("life rate fits"))}else{None},"reason":reason})
}
fn share(section:&str,marker:&str,day:u32,count:usize,total:usize)->Value {reading(section,marker,day,Some(count as u64),Some(total as u64),None)}
fn missing(section:&str,marker:&str,day:u32,reason:&str)->Value {reading(section,marker,day,None,None,Some(reason))}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marker_life_observed_share_retains_its_population() {
        let row=share("Nerve","Worn down or broken",7,2,10);
        assert_eq!(row["status"],"observed");assert_eq!(row["numerator"],2);assert_eq!(row["denominator"],10);assert_eq!(row["value_milli"],200);
    }
    #[test]
    fn marker_life_absence_preserves_the_evidence_gap() {
        let row=missing("Nerve","Front person-days at worn down or broken",7,"historical nerve levels unavailable");
        assert_eq!(row["status"],"unobserved");assert_eq!(row["reason"],"historical nerve levels unavailable");assert!(row["value_milli"].is_null());
    }
    #[test]
    fn marker_life_bands_count_living_people_once() {
        let mut world=World::new(crate::test_support::content(),&a2_battle::BattlePack::default(),1);
        for person in &mut world.players {person.life=a2_sim::state::Life::Dead {at:a2_base::SimTime::ZERO,event:a2_base::ids::EventId(0)};}
        world.players[0].life=a2_sim::state::Life::Alive;world.players[0].nerve.stress=100;
        world.players[1].life=a2_sim::state::Life::Alive;world.players[1].nerve.stress=0;
        let mut rows=Vec::new();at_day(&world,7,&mut rows);
        let worn=rows.iter().find(|row|row["marker"]=="Worn down or broken").unwrap();
        assert_eq!(worn["numerator"],1);assert_eq!(worn["denominator"],2);assert_eq!(worn["value_milli"],500);
        let calm=rows.iter().find(|row|row["marker"]=="Calm or uneasy").unwrap();assert_eq!(calm["numerator"],1);
    }
    #[test]
    fn marker_life_recovery_quantile_does_not_drop_unrecovered_people() {
        assert_eq!(recovery_quantile(&[(0,Some(60),60),(0,None,30)],50),None);
        assert_eq!(recovery_quantile(&[(0,Some(60),60),(0,Some(120),120),(0,None,200)],50),Some(120));
        assert_eq!(recovery_quantile(&[],50),None);
    }
    #[test]
    fn marker_life_front_minutes_follow_level_and_life_transitions() {
        let mut world=World::new(crate::test_support::content(),&a2_battle::BattlePack::default(),1);world.time=a2_base::SimTime(200);
        let mut events:Vec<_>=world.players.iter().map(|person|TuningEvent::NerveState {time:a2_base::SimTime::ZERO,player:person.id,stress:0,band:0,actor_level:1,alive:true}).collect();
        let player=world.players[0].id;
        events.push(TuningEvent::NerveState {time:a2_base::SimTime(50),player,stress:85,band:4,actor_level:8,alive:true});
        events.push(TuningEvent::NerveState {time:a2_base::SimTime(150),player,stress:20,band:1,actor_level:8,alive:true});
        events.push(TuningEvent::NerveState {time:a2_base::SimTime(180),player,stress:20,band:1,actor_level:8,alive:false});
        let mut rows=Vec::new();nerve_history_rows(&world,&events,Some(0),7,&mut rows).unwrap();
        let front=rows.iter().find(|row|row["marker"]==NERVE_ROWS[9]).unwrap();assert_eq!(front["numerator"],100);assert_eq!(front["denominator"],130);
        let recovery=rows.iter().find(|row|row["marker"]==NERVE_ROWS[4]).unwrap();assert_eq!(recovery["numerator"],100);assert_eq!(recovery["denominator"],1440);
        rows.clear();nerve_history_rows(&world,&events,Some(10),7,&mut rows).unwrap();assert!(rows.is_empty());
    }
    #[test]
    fn marker_life_initial_nerve_state_is_required_for_duration_readings() {
        let world=World::new(crate::test_support::content(),&a2_battle::BattlePack::default(),1);let mut rows=Vec::new();
        nerve_history_rows(&world,&[],Some(0),7,&mut rows).unwrap();assert!(rows.is_empty());
    }
    fn fatal_carry_relief_fixture()->(World,World,Vec<TuningEvent>) {
        let initial=World::new(crate::test_support::content(),&a2_battle::BattlePack::default(),1);let mut world=initial.clone();
        let player=a2_base::ids::PlayerId(73);world.time=a2_base::SimTime(4680);world.players[player.index()].nerve.stress=84;
        world.players[player.index()].life=a2_sim::state::Life::Dead {at:a2_base::SimTime(3400),event:a2_base::ids::EventId(156651)};
        let source=world.content.stress_causes.iter().find(|cause|cause.name=="fade").unwrap().id;
        world.chronicle.clear();
        for (id,minute,name,value,second) in [(156646,3400,"nerve-strained",73,None),(212145,4680,"nerve-eased",84,Some(i32::from(source.0)))] {
            let kind=world.content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
            world.chronicle.push(a2_sim::ChronicleEvent {id:a2_base::ids::EventId(id),time:a2_base::SimTime(minute),kind,actors:vec![player],location:world.players[player.index()].body.location,reasons:Vec::new(),item:None,commitment:None,fact:None,value,second,expedition:None});
        }
        let events=vec![TuningEvent::NerveState {time:a2_base::SimTime(0),player,stress:0,band:0,actor_level:1,alive:true},
            TuningEvent::NerveState {time:a2_base::SimTime(3400),player,stress:73,band:3,actor_level:1,alive:true},
            TuningEvent::NerveState {time:a2_base::SimTime(3400),player,stress:94,band:4,actor_level:1,alive:false},
            TuningEvent::NerveState {time:a2_base::SimTime(4680),player,stress:84,band:4,actor_level:1,alive:false}];
        (initial,world,events)
    }
    #[test]
    fn marker_life_relief_reconstructs_fatal_carry_and_excludes_corpse_fade() {
        let (initial,world,events)=fatal_carry_relief_fixture();let observations=relief_observations(&world,&initial,&events).unwrap();
        assert_eq!(observations.len(),1);assert_eq!(observations[0].amount,10);assert!(!observations[0].alive_before);
        let mut rows=Vec::new();relief_rows(&world,Some(&initial),Some(&events),true,7,&mut rows).unwrap();
        let relief=rows.iter().find(|row|row["marker"]==NERVE_ROWS[7]).unwrap();assert_eq!(relief["denominator"],0);assert!(relief["details"]["stress_lifted_by_source"]["fade"].is_null());
    }
    #[test]
    fn marker_life_relief_rejects_a_missing_carry_observation() {
        let (initial,world,mut events)=fatal_carry_relief_fixture();events.remove(2);
        let error=relief_observations(&world,&initial,&events).err().expect("an unmatched receipt is invalid");
        assert!(error.to_string().contains("event 212145"));
    }
    fn same_minute_relief_fixture(final_stress:u16)->(World,World,Vec<TuningEvent>) {
        let mut initial=World::new(crate::test_support::content(),&a2_battle::BattlePack::default(),1);
        let player=initial.players[0].id;initial.players[0].nerve.stress=4;
        let mut world=initial.clone();world.time=a2_base::SimTime(2220);world.players[0].nerve.stress=final_stress;world.chronicle.clear();
        let source=world.content.stress_causes.iter().find(|cause|cause.name=="fight").unwrap().id;
        for (id,name,value) in [(0,"nerve-eased",2),(1,"nerve-strained",i32::from(final_stress))] {
            let kind=world.content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
            world.chronicle.push(a2_sim::ChronicleEvent {id:a2_base::ids::EventId(id),time:world.time,kind,actors:vec![player],location:world.players[0].body.location,reasons:Vec::new(),item:None,commitment:None,fact:None,value,second:Some(i32::from(source.0)),expedition:None});
        }
        let events=vec![TuningEvent::NerveState {time:a2_base::SimTime::ZERO,player,stress:4,band:0,actor_level:1,alive:true},
            TuningEvent::NerveState {time:world.time,player,stress:final_stress,band:0,actor_level:1,alive:true}];
        (initial,world,events)
    }
    #[test]
    fn marker_life_relief_keeps_gross_relief_before_same_minute_strain() {
        let (initial,world,events)=same_minute_relief_fixture(3);
        let relief=relief_observations(&world,&initial,&events).unwrap();
        assert_eq!(relief.len(),1);assert_eq!(relief[0].amount,2);assert!(relief[0].alive_before);
        assert_eq!(world.content.stress_causes[relief[0].source.unwrap()].name,"fight");
    }
    #[test]
    fn marker_life_relief_keeps_gross_relief_when_terminal_stress_increases() {
        let (initial,world,events)=same_minute_relief_fixture(5);
        let relief=relief_observations(&world,&initial,&events).unwrap();
        assert_eq!(relief.len(),1);assert_eq!(relief[0].amount,2);assert!(relief[0].alive_before);
        assert_eq!(world.content.stress_causes[relief[0].source.unwrap()].name,"fight");
    }
    #[test]
    fn marker_life_empty_cohort_has_no_rate() {
        let row=share("Nerve","Worn down or broken",7,0,0);
        assert_eq!(row["status"],"unobserved");assert_eq!(row["reason"],"zero denominator");assert_eq!(row["numerator"],0);assert!(row["value_milli"].is_null());
    }
}

const NERVE:&str="Nerve";
const BODY:&str="Body, food and medicine";
const HOME:&str="Home and leisure";
const NERVE_ROWS:&[&str]=&["Calm or uneasy","Shaken or worse","Worn down or broken","Have broken at least once","Days for someone who reached shaken to be back below strained, median","The same, for the slowest tenth","Took some relief within a day of reaching shaken","Largest single source of relief (bed and home, bath, drink, company, pastimes, meals, being inspired), of all stress lifted","Each of those sources, of all stress lifted","Front person-days at worn down or broken","Carrying a lasting mark","Deaths within a day of a break","Passing responses a comfort meal soothes, soothed by one"];
const BODY_ROWS:&[&str]=&["Field and front starting the day below half health","Serious wounds treated within a day, by anyone","Wounds dressed by another player, not a shop or oneself","Wounds that become infected","Days from a serious wound to fighting outside again, median","Front person-days unfit for any reason (wound, sickness, nerve, no weapon)","Well-fed","Person-days with no meal","Remedies bought or made that were used within a week","Those who lost a part and have a made one within a week","Carry a habit","Mourners who remember a meal cooked with the one they mourn, who have eaten it again","Recipes family handed down that their pupils have since cooked"];
const HOME_ROWS:&[&str]=&["Keep a home, not a bed by the night","Housed who are turned out in the week","Waking hours at leisure (pastimes, the tavern, the bath)","The same, on the front","Any one pastime, of leisure hours","Have tried at least three pastimes","Coin spent on comfort and leisure, of all coin spent","Homes with something in them a player made","Feast-day cook-offs held, of those a town could have held","Cook-off winners who presented their winning dish again"];

fn put(rows:&mut Vec<Value>,section:&str,marker:&str,day:u32,row:Value) {
    if let Some(existing)=rows.iter_mut().find(|row|row["section"]==section&&row["marker"]==marker&&row["day"]==day) {*existing=row;}else{rows.push(row);}
}
fn named<'a>(world:&'a World,name:&str,through:u32)->impl Iterator<Item=&'a a2_sim::state::ChronicleEvent> {
    let name=name.to_owned();world.chronicle.iter().filter(move|event|event.time.0<=through&&world.content.chronicle_kinds[event.kind.index()].name==name)
}
fn at_day(world:&World,day:u32,rows:&mut Vec<Value>) {
    let living:Vec<_>=world.players.iter().filter(|person|person.is_alive()).collect();let total=living.len();
    for (name,predicate) in [(NERVE_ROWS[0],0u8),(NERVE_ROWS[1],3),(NERVE_ROWS[2],4)] {
        let count=living.iter().filter(|person|{let level=world.nerve_level(person.id);if predicate==0 {level<=1}else{level>=predicate}}).count();
        put(rows,NERVE,name,day,share(NERVE,name,day,count,total));
    }
    let broken=living.iter().filter(|person|person.nerve.course.highest>=5).count();
    put(rows,NERVE,NERVE_ROWS[3],day,share(NERVE,NERVE_ROWS[3],day,broken,total));
    let marks=living.iter().filter(|person|person.nerve.course.marks.iter().any(|mark|person.nerve.leisure.lifestyle.iter().any(|(kind,grade)|*grade>0&&*kind==world.content.nerve_entries[mark.entry.index()].mark))).count();
    put(rows,NERVE,NERVE_ROWS[10],day,share(NERVE,NERVE_ROWS[10],day,marks,total));
    if let Some(fare)=&world.content.fare {
        let fed=living.iter().filter(|person|person.conditions.iter().any(|condition|condition.kind==fare.fed&&condition.until>world.time)).count();
        put(rows,BODY,BODY_ROWS[6],day,share(BODY,BODY_ROWS[6],day,fed,total));
        let person_days:u64=world.players.iter().map(|person|u64::from(person.larder.tally.days)).sum();
        let unfed:u64=world.players.iter().map(|person|u64::from(person.larder.tally.days-person.larder.tally.fed_days)).sum();
        put(rows,BODY,BODY_ROWS[7],day,reading(BODY,BODY_ROWS[7],day,Some(unfed),Some(person_days),None));
    }
    let dressed_other:u64=world.players.iter().flat_map(|person|person.medicine.tally.dressed_others).map(u64::from).sum();
    let dressed_total:u64=world.players.iter().map(|person|person.medicine.tally.dressed_own.iter().chain(&person.medicine.tally.dressed_others).map(|count|u64::from(*count)).sum::<u64>()+u64::from(person.medicine.tally.town_dressed)).sum();
    let mut dressing_row=reading(BODY,BODY_ROWS[2],day,Some(dressed_other),Some(dressed_total),None);
    dressing_row["details"]=json!({"unit":"wound dressing applications, including repeat dressing","cohort":"all player and shop dressings accumulated through the checkpoint"});put(rows,BODY,BODY_ROWS[2],day,dressing_row);
    put(rows,BODY,BODY_ROWS[10],day,share(BODY,BODY_ROWS[10],day,living.iter().filter(|person|person.habits.iter().any(|habit|habit.level>0)).count(),total));
    put(rows,BODY,BODY_ROWS[11],day,remembered_meals(world,&living,day));
    put(rows,BODY,BODY_ROWS[12],day,family_recipes(world,&living,day));
    let (held,again)=feasts(world,&living,day);
    put(rows,HOME,HOME_ROWS[8],day,held);
    put(rows,HOME,HOME_ROWS[9],day,again);
    put(rows,HOME,HOME_ROWS[0],day,share(HOME,HOME_ROWS[0],day,living.iter().filter(|person|person.home.dwelling.is_some()).count(),total));
    let homes:Vec<_>=world.dwellings.iter().filter(|home|home.tenants.iter().any(|id|world.players[id.index()].is_alive())).collect();
    let furnished=homes.iter().filter(|home|home.furnishings.iter().any(|item|world.items[item.index()].maker.is_some())).count();
    put(rows,HOME,HOME_ROWS[7],day,share(HOME,HOME_ROWS[7],day,furnished,homes.len()));
    let complete_pastime_history=world.content.pastimes.iter().all(|pastime|world.content.lifestyles.iter().any(|rule|rule.source==a2_content::LifestyleSource::Pastime(pastime.id)));
    if complete_pastime_history {
        let tried=living.iter().filter(|person|{
            person.nerve.leisure.earning.iter().filter(|entry|entry.count>0).filter_map(|entry|match world.content.lifestyles[usize::from(entry.rule)].source {a2_content::LifestyleSource::Pastime(pastime)=>Some(pastime),_=>None}).collect::<BTreeSet<_>>().len()>=3
        }).count();
        put(rows,HOME,HOME_ROWS[5],day,share(HOME,HOME_ROWS[5],day,tried,total));
    }
    let comfort:u64=[a2_sim::ledger::MoneySink::Beds,a2_sim::ledger::MoneySink::Rent,a2_sim::ledger::MoneySink::Pastime].iter().map(|sink|world.ledger.money_sinks[*sink as usize]).sum();
    let spent:u64=world.ledger.money_sinks.iter().sum();
    let mut comfort_row=missing(HOME,HOME_ROWS[6],day,"comfort goods and payments between players are not classified in the money ledger");
    comfort_row["details"]=json!({"shop_beds_rent_pastimes_spent":comfort,"total_money_sinks":spent});put(rows,HOME,HOME_ROWS[6],day,comfort_row);
    let deaths:Vec<_>=named(world,"death",world.time.0).collect();let breaks:Vec<_>=named(world,"broke",world.time.0).collect();
    let following=deaths.iter().filter(|death|death.actors.first().is_some_and(|actor|breaks.iter().any(|event|event.actors.first()==Some(actor)&&event.time<=death.time&&death.time.0-event.time.0<=1440))).count();
    put(rows,NERVE,NERVE_ROWS[11],day,share(NERVE,NERVE_ROWS[11],day,following,deaths.len()));
    put(rows,NERVE,NERVE_ROWS[12],day,comfort_meals(world,&breaks,day));
}

/// Feasts and their cook-offs through the day: of the cook-offs the towns could have held on the
/// feast days passed (each town on each feast day that holds one), the share that were held, with
/// their entrants and the servings dealt to the towns; and of the living who won one, the share who
/// presented the winning dish again at a later one: an earlier win changing a later choice.
fn feasts(world:&World,living:&[&a2_sim::state::Player],day:u32)->(Value,Value) {
    let feast_days=(0..=world.time.day()).filter(|day|world.content.feast_on(*day).is_some_and(|feast|feast.cook_off.is_some())).count();
    let could=feast_days*world.content.towns.len();
    let won:Vec<_>=named(world,"cook-off-won",world.time.0).collect();
    let shared:Vec<_>=named(world,"feast-shared",world.time.0).collect();
    let mut held=share(HOME,HOME_ROWS[8],day,won.len(),could);
    held["details"]=json!({"entrants":won.iter().filter_map(|event|event.second).sum::<i32>(),"feasts_shared":shared.len(),"servings_dealt":shared.iter().filter_map(|event|event.second).sum::<i32>(),"feast_days_passed":feast_days});
    let won_before=|meal:&a2_protocol::RememberedMeal|matches!(meal.memory,a2_protocol::MealMemory::CookOffWon {..});
    let winners:Vec<_>=living.iter().filter(|person|person.larder.remembered.iter().flatten().any(won_before)).collect();
    let again=winners.iter().filter(|person|person.larder.remembered.iter().flatten().any(|meal|won_before(meal)&&meal.recalled)).count();
    (held,share(HOME,HOME_ROWS[9],day,again,winners.len()))
}

/// Of the recipes family handed down to the living, the share their pupils have since cooked: being
/// taught a dish by family changing what is cooked. Its details count the hand-downs told in the run,
/// the living who hold one, and the longest line, in hands.
fn family_recipes(world:&World,living:&[&a2_sim::state::Player],day:u32)->Value {
    let handed:Vec<_>=living.iter().flat_map(|person|person.making.handed.iter()).collect();
    let mut row=share(BODY,BODY_ROWS[12],day,handed.iter().filter(|entry|entry.cooked).count(),handed.len());
    row["details"]=json!({"hand_downs_told":named(world,"recipe-handed-down",world.time.0).count(),"living_holding_one":living.iter().filter(|person|!person.making.handed.is_empty()).count(),
        "longest_line_hands":handed.iter().map(|entry|entry.hands).max().unwrap_or(0)});
    row
}

/// Of the living who mourn someone they once cooked a remembered meal with, the share who have eaten
/// it again for what it remembers: the earlier meal changing a later choice. Its details count the
/// meals remembered and recalled in the run, by what they remember, and the meals remembered per
/// person, which the bound holds at three.
fn remembered_meals(world:&World,living:&[&a2_sim::state::Player],day:u32)->Value {
    use a2_protocol::MealMemory;
    let mourning=|person:&a2_sim::state::Player,meal:&a2_protocol::RememberedMeal|matches!(meal.memory,MealMemory::WithLoved {loved} if person.nerve.course.losses.iter().any(|loss|loss.deceased==loved));
    let mourners:Vec<_>=living.iter().filter(|person|person.larder.remembered.iter().flatten().any(|meal|mourning(person,meal))).collect();
    let recalled=mourners.iter().filter(|person|person.larder.remembered.iter().flatten().any(|meal|mourning(person,meal)&&meal.recalled)).count();
    let mut row=share(BODY,BODY_ROWS[11],day,recalled,mourners.len());
    let count=|name:&str|named(world,name,world.time.0).count();
    row["details"]=json!({"meals_shared_told":count("meal-shared"),"victory_meals_told":count("victory-meal"),"meals_recalled_told":count("meal-recalled"),
        "living_remembering_any":living.iter().filter(|person|person.larder.remembered.iter().any(Option::is_some)).count(),
        "most_remembered_by_one":living.iter().map(|person|person.larder.remembered.iter().flatten().count()).max().unwrap_or(0)});
    row
}

/// Of the passing responses some dish soothes that began in the week before the day, the share a
/// comfort meal ended: each `soothed` event names the break it ended among its causes. Its details say
/// how many people were soothed and by which dishes, which is the reading that ordinary people choose
/// their comfort and do not only happen on it.
fn comfort_meals(world:&World,breaks:&[&a2_sim::state::ChronicleEvent],day:u32)->Value {
    let from=world.time.0.saturating_sub(7*1440);
    let soothable=|entry:i32|usize::try_from(entry).ok().and_then(|entry|world.content.nerve_entries.get(entry)).is_some_and(|row|!row.persistent&&!row.held&&world.content.soothing.iter().any(|soothing|soothing.mark==row.mark));
    let began:Vec<_>=breaks.iter().filter(|event|event.time.0>from&&soothable(event.value)).map(|event|event.id).collect();
    let soothed:Vec<_>=named(world,"soothed",world.time.0).collect();
    let ended=began.iter().filter(|id|soothed.iter().any(|event|event.reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Event(**id)))).count();
    let mut row=share(NERVE,NERVE_ROWS[12],day,ended,began.len());
    let mut dishes=BTreeMap::<String,usize>::new();
    for event in soothed.iter().filter(|event|event.time.0>from) {if let Some(dish)=event.second.and_then(|kind|usize::try_from(kind).ok()).and_then(|kind|world.content.items.get(kind)) {*dishes.entry(dish.name.clone()).or_default()+=1;}}
    row["details"]=json!({"soothed_in_the_week":soothed.iter().filter(|event|event.time.0>from).count(),"people_soothed_in_the_week":soothed.iter().filter(|event|event.time.0>from).filter_map(|event|event.actors.first()).collect::<BTreeSet<_>>().len(),"soothed_in_the_run":soothed.len(),"dishes_in_the_week":dishes});
    row
}

pub(super) fn observe(context:&super::balance_markers::Context<'_>)->Result<Vec<Value>> {
    let mut rows=Vec::new();
    for day in [7,14,30] {
        for (section,names) in [(NERVE,NERVE_ROWS),(BODY,BODY_ROWS),(HOME,HOME_ROWS)] {
            for (index,name) in names.iter().enumerate() {rows.push(missing(section,name,day,gap_reason(section,index)));}
        }
        if let Some(world)=context.day(day) {at_day(world,day,&mut rows);relief_rows(world,context.day(0),context.events,context.passive_gate_records&&context.trace_from_minute==Some(0),day,&mut rows)?;if let Some(events)=context.events {trace_rows(world,events,context.trace_from_minute,day,&mut rows)?;if context.passive_gate_records {nerve_history_rows(world,events,context.trace_from_minute,day,&mut rows)?;}}}
        else {for row in rows.iter_mut().filter(|row|row["day"]==day) {row["reason"]=json!("no verified snapshot at the requested day");}}
        if let Some(world)=context.day(day) {for row in rows.iter_mut().filter(|row|row["day"]==day) {row["observed_minute"]=json!(world.time.0);row["substituted_final_state"]=json!(world.time.0<day*1440);}}
    }
    Ok(rows)
}

fn trace_rows(world:&World,events:&[TuningEvent],from:Option<u32>,day:u32,rows:&mut Vec<Value>)->Result<()> {
    let horizon=world.time.0;let complete=from==Some(0);let level_ask=match day {7=>8,14=>13,_=>17};
    let mut waking=0u64;let mut leisure=0u64;let mut front_waking=0u64;let mut front_leisure=0u64;let mut pastimes=BTreeMap::new();let mut wounds=0u64;
    let mut closed=BTreeSet::new();
    for event in events {
        match event {
            TuningEvent::Episode {player,episode,action,observed_from,end,..} if observed_from.0<horizon => {
                if !closed.insert((*player,*episode)) {return Err("duplicate actor episode in life markers".into());}
                let minutes=u64::from(end.0.min(horizon).checked_sub(observed_from.0).ok_or("life episode ends before capture")?);
                let awake=!matches!(action,a2_protocol::Action::Rest {..});let at_leisure=matches!(action,a2_protocol::Action::Relax {..}|a2_protocol::Action::HangOut {..});
                let front=world.players[player.index()].is_alive()&&world.players[player.index()].body.level>=level_ask;
                if awake {waking+=minutes;if front {front_waking+=minutes;}}
                if at_leisure {leisure+=minutes;if front {front_leisure+=minutes;}}
                if let a2_protocol::Action::Relax {pastime,..}=action {*pastimes.entry(pastime.0).or_insert(0u64)+=minutes;}
            },
            TuningEvent::Encounter {time,new_wounds,..} if time.0<=horizon=>wounds+=new_wounds.len() as u64,
            _=>{},
        }
    }
    if complete {
        let infections:u64=world.players.iter().map(|person|u64::from(person.medicine.tally.infections)).sum();
        // Combat wounds are observed, but dungeon wounds have no creation trace.
        let mut infected=missing(BODY,BODY_ROWS[3],day,"all wound creation identities are not captured; dungeon wounds are absent from encounter trace");
        infected["details"]=json!({"infected_wounds":infections,"combat_wounds_observed":wounds});put(rows,BODY,BODY_ROWS[3],day,infected);

    }
    for (index,numerator,denominator) in [(2,leisure,waking),(3,front_leisure,front_waking)] {
        let mut row=missing(HOME,HOME_ROWS[index],day,if complete {"specialised pastime episodes do not distinguish leisure from trade work"}else{"passive episode capture does not cover the whole observation window"});
        row["details"]=json!({"explicit_relax_and_tavern_minutes":numerator,"waking_minutes":denominator,"front_cohort":"living people meeting the fixed day level ask at observation"});put(rows,HOME,HOME_ROWS[index],day,row);
    }
    let mut row=missing(HOME,HOME_ROWS[4],day,"specialised pastime episodes do not retain complete pastime identity");
    row["details"]=json!({"explicit_relax_minutes_by_pastime":pastimes,"explicit_relax_and_tavern_minutes":leisure});put(rows,HOME,HOME_ROWS[4],day,row);
    Ok(())
}

fn relief_rows(world:&World,initial:Option<&World>,events:Option<&[TuningEvent]>,complete:bool,day:u32,rows:&mut Vec<Value>)->Result<()> {
    let Some(initial)=initial else {return Ok(());};
    if world.content.nerve.levels.len()!=5 {return Ok(());}
    let mut relief=BTreeMap::<String,u64>::new();let mut relieved=vec![Vec::new();world.players.len()];let mut reached=vec![None;world.players.len()];
    for event in world.chronicle.iter().filter(|event|event.time<=world.time) {
        let name=world.content.chronicle_kinds[event.kind.index()].name.as_str();
        if name=="level-reached"&&event.value==3 {if let Some(actor)=event.actors.first() {reached[actor.index()].get_or_insert(event.time.0);}}
        if name=="nerve-eased" {if let Some(actor)=event.actors.first() {relieved[actor.index()].push(event.time.0);}}
    }
    let observations=if complete {events.map(|events|relief_observations(world,initial,events)).transpose()?}else{None};
    if let Some(observations)=&observations {
        for observation in observations.iter().filter(|observation|observation.alive_before) {
            let source=observation.source.map(|id|world.content.stress_causes[id].name.as_str()).unwrap_or("unattributed");
            *relief.entry(source.to_owned()).or_default()+=u64::from(observation.amount);
        }
    }
    let mut matured=0usize;let mut timely=0usize;let mut pending=0usize;
    for person in world.players.iter().filter(|person|person.is_alive()) {
        if let Some(at)=reached[person.id.index()] {
            if world.time.0-at<1440 {pending+=1;continue;}
            matured+=1;if relieved[person.id.index()].iter().any(|time|*time>=at&&*time-at<=1440) {timely+=1;}
        }
    }
    let mut timely_row=share(NERVE,NERVE_ROWS[6],day,timely,matured);timely_row["details"]=json!({"cohort":"living people's first recorded shaken crossing with a complete one-day follow-up","pending_follow_up":pending});put(rows,NERVE,NERVE_ROWS[6],day,timely_row);
    if observations.is_none() {
        for index in [7,8] {put(rows,NERVE,NERVE_ROWS[index],day,missing(NERVE,NERVE_ROWS[index],day,"relief amounts require complete ordered nerve-state capture; stress receipts omit fatal combat carry changes"));}
        return Ok(());
    }
    let mut categories=BTreeMap::<&str,u64>::from([("bed and home",0),("bath",0),("drink",0),("company",0),("pastimes",0),("meals",0),("being inspired",0),("unclassified",0)]);
    for (source,amount) in &relief {
        let category=match source.as_str() {"home"|"rest"=>"bed and home","bath"=>"bath","drink"|"evening-drinking"=>"drink","confiding"|"wake"=>"company","meal"|"meal-out"|"cooking-at-home"|"eating-together"=>"meals","inspiration"=>"being inspired","fishing"|"nap-in-grass"|"sparring"|"dice"|"walk-to-view"|"reading"|"evening-in"|"tending-plot"|"market-browsing"=>"pastimes",_=>"unclassified"};
        *categories.get_mut(category).expect("relief category exists")+=amount;
    }
    let total:u64=categories.values().sum();let unclassified=categories["unclassified"];
    let amounts:Vec<_>=categories.iter().filter(|(name,_)|**name!="unclassified").map(|(_,amount)|*amount).collect();
    for (index,value) in [(7,amounts.iter().max().copied().unwrap_or(0)),(8,amounts.iter().min().copied().unwrap_or(0))] {
        let mut row=reading(NERVE,NERVE_ROWS[index],day,Some(value),Some(total),if unclassified>0 {Some("relief from fade, clear days, camp, remedies or unattributed sources has no authored category among the seven named groups")}else{None});
        row["details"]=json!({"stress_lifted_by_source":relief,"stress_lifted_by_group":categories,"cohort":"relief applied while the actor was alive; corpse changes are validated and excluded","selection":if index==7 {"largest named group"}else{"smallest named group"}});put(rows,NERVE,NERVE_ROWS[index],day,row);
    }
    Ok(())
}

fn gap_reason(section:&str,index:usize)->&'static str {
    match section {
        NERVE=>match index {12=>"no verified snapshot with the chronicle of breaks and comfort meals",4|5=>"historical falling nerve bands and their threshold shifts are not captured",6=>"initial stress state or complete shaken/relief receipts are unavailable",7|8=>"complete relief receipts and attribution are unavailable",9=>"living front level and nerve band intervals are not captured",_=>"no verified snapshot or required nerve receipts"},
        BODY=>match index {12=>"no verified snapshot of the recipes family handed down",11=>"no verified snapshot of who mourns whom and what they remember",0=>"daily starting health and outside activity cohort are not captured",1=>"wound creation and treatment receipts lack a shared wound identity and treatment timestamp",3=>"wound creation trace excludes dungeon wounds",4=>"a wound's creation cannot be linked to subsequent outside combat",5=>"historical health, sickness, weapon and nerve fitness intervals are not captured",6=>"pack has no authored fed condition",7=>"pack has no meal-day accounting",8=>"remedy acquisitions and uses are not joined by unit identity for ordinary stock",9=>"lost parts and fitted replacements lack a shared recorded part course",_=>"no verified physical-care observation"},
        HOME=>match index {8|9=>"no verified snapshot of the feast days and their cook-offs",1=>"weekly housed cohort entries and exits are not available at the required boundary",2|3=>"complete waking leisure episode purposes are not captured",4=>"specialised pastime episodes do not retain complete pastime identity",5=>"some pastimes have no lifetime earning counter; bounded recent pastimes are not lifetime history",6=>"comfort goods and player payments are not classified",_=>"no verified housing observation"},
        _=>"unknown marker section",
    }
}

// Right-censored recoveries can establish a quantile only when its lower and upper
// rank bounds agree. Completed cases alone would hide the people still struggling.
fn recovery_quantile(cases:&[(u32,Option<u32>,u32)],percent:usize)->Option<u32> {
    if cases.is_empty() {return None;}
    let rank=(cases.len()*percent/100).min(cases.len()-1);
    let mut lower:Vec<_>=cases.iter().map(|(start,end,censor)|end.unwrap_or(*censor)-start).collect();lower.sort_unstable();
    let mut upper:Vec<_>=cases.iter().filter_map(|(start,end,_)|end.map(|end|end-start)).collect();upper.sort_unstable();
    upper.get(rank).copied().filter(|value|*value==lower[rank])
}
fn nerve_history_rows(world:&World,events:&[TuningEvent],from:Option<u32>,day:u32,rows:&mut Vec<Value>)->Result<()> {
    if from!=Some(0) {return Ok(());}
    let horizon=world.time.0;let ask=match day {7=>8,14=>13,_=>17};
    let mut previous=vec![None;world.players.len()];let mut started=vec![None;world.players.len()];let mut cases=Vec::new();let mut front_minutes=0u64;let mut worn_minutes=0u64;
    for event in events {
        let TuningEvent::NerveState {time,player,band,actor_level,alive,..}=event else {continue;};
        if time.0>horizon {continue;}
        let slot=player.index();if slot>=previous.len() {return Err("nerve history refers to an absent player".into());}
        if *band>5 {return Err("nerve history has an invalid band".into());}
        if let Some((at,prior_band,level,was_alive))=previous[slot] {
            let minutes=u64::from(time.0.checked_sub(at).ok_or("nerve history is not chronological")?);
            if was_alive&&level>=ask {front_minutes+=minutes;if prior_band>=4 {worn_minutes+=minutes;}}
            if prior_band<3&&*band>=3&&*alive {started[slot]=Some(time.0);}
            if *band<2 {if let Some(start)=started[slot].take() {cases.push((start,Some(time.0),time.0));}}
            if !*alive {if let Some(start)=started[slot].take() {cases.push((start,None,time.0));}}
        } else if time.0!=0 {return Ok(());}
        previous[slot]=Some((time.0,*band,*actor_level,*alive));
    }
    if previous.iter().any(Option::is_none) {return Ok(());}
    for (slot,state) in previous.iter().enumerate() {
        let (at,band,level,alive)=state.expect("initial observation checked");
        if alive&&level>=ask {let minutes=u64::from(horizon-at);front_minutes+=minutes;if band>=4 {worn_minutes+=minutes;}}
        if let Some(start)=started[slot] {cases.push((start,None,horizon));}
    }
    let mut front=reading(NERVE,NERVE_ROWS[9],day,Some(worn_minutes),Some(front_minutes),None);
    front["details"]=json!({"unit":"front person-minutes; proportional to person-days","level_ask":ask,"window_from_minute":0,"window_to_minute":horizon});put(rows,NERVE,NERVE_ROWS[9],day,front);
    for (index,percent) in [(4,50),(5,90)] {
        let value=recovery_quantile(&cases,percent);let mut row=if let Some(minutes)=value {reading(NERVE,NERVE_ROWS[index],day,Some(u64::from(minutes)),Some(1440),None)}else{missing(NERVE,NERVE_ROWS[index],day,if cases.is_empty() {"no observed shaken recovery episode"}else{"right-censored recoveries do not identify this duration quantile"})};
        row["details"]=json!({"recovery_episodes":cases.len(),"completed":cases.iter().filter(|(_,end,_)|end.is_some()).count(),"right_censored":cases.iter().filter(|(_,end,_)|end.is_none()).count(),"quantile_percent":percent,"unit":"days","cohort":"all recorded transitions into shaken or worse, until below strained; death censors recovery"});put(rows,NERVE,NERVE_ROWS[index],day,row);
    }
    Ok(())
}

struct ReliefObservation { amount:u16, source:Option<usize>, alive_before:bool }

// A fight can ease and strain someone before publishing one terminal passive state.
// Ordered receipts preserve the gross changes; passive states validate the complete
// chain and supply an otherwise unrecorded fatal carry at the observed death boundary.
fn relief_observations(world:&World,initial:&World,events:&[TuningEvent])->Result<Vec<ReliefObservation>> {
    let mut receipts=BTreeMap::<(usize,u32),Vec<&a2_sim::ChronicleEvent>>::new();
    for event in world.chronicle.iter().skip(initial.chronicle.len()).filter(|event|event.time<=world.time) {
        let name=world.content.chronicle_kinds[event.kind.index()].name.as_str();
        if !matches!(name,"nerve-strained"|"nerve-eased") {continue;}
        let actor=event.actors.first().ok_or("nerve stress receipt lacks actor")?;
        if actor.index()>=world.players.len()||actor.index()>=initial.players.len() {return Err("nerve stress receipt refers to an absent player".into());}
        if !(0..=100).contains(&event.value) {return Err("nerve stress receipt is outside its scale".into());}
        receipts.entry((actor.index(),event.time.0)).or_default().push(event);
    }
    let mut states=BTreeMap::<(usize,u32),Vec<(u16,bool)>>::new();let mut last_time=vec![None;world.players.len()];
    for event in events {
        let TuningEvent::NerveState {time,player,stress,alive,..}=event else {continue;};
        if *time>world.time {continue;}
        let slot=player.index();if slot>=world.players.len()||slot>=initial.players.len() {return Err("nerve relief state refers to an absent player".into());}
        if *stress>100 {return Err("nerve relief state is outside its scale".into());}
        if last_time[slot].is_some_and(|previous|time.0<previous) {return Err("nerve relief states are not chronological".into());}
        last_time[slot]=Some(time.0);states.entry((slot,time.0)).or_default().push((*stress,*alive));
    }
    let keys=receipts.keys().chain(states.keys()).copied().collect::<BTreeSet<_>>();
    let mut previous=vec![None;world.players.len()];let mut observations=Vec::new();
    for (slot,minute) in keys {
        let samples=states.remove(&(slot,minute)).unwrap_or_default();let mut changes=receipts.remove(&(slot,minute)).unwrap_or_default();changes.sort_by_key(|receipt|receipt.id);
        let (before,before_alive)=if let Some(previous)=previous[slot] {previous}else {
            if minute!=0||samples.first().is_none_or(|sample|*sample!=(initial.players[slot].nerve.stress,initial.players[slot].is_alive())) {return Err(format!("initial nerve relief state does not match the verified initial snapshot: actor {slot}").into());}
            (initial.players[slot].nerve.stress,initial.players[slot].is_alive())
        };
        let death=match world.players[slot].life {a2_sim::state::Life::Alive=>None,a2_sim::state::Life::Dead {at,event}=>Some((at.0,event))};
        let carry=samples.iter().copied().find(|(_,alive)|!*alive);
        let (mut stress,mut is_alive)=(before,before_alive);let mut chain=vec![(stress,is_alive)];
        for receipt in &changes {
            let receipt_alive=death.is_none_or(|(at,event)|minute<at||minute==at&&receipt.id<event);
            if is_alive&&!receipt_alive {
                let Some((carried,false))=carry.filter(|_|death.is_some_and(|(at,_)|at==minute)) else {return Err(format!("nerve relief receipt lacks an observed fatal carry: event {}, minute {minute}",receipt.id.0).into());};
                stress=carried;is_alive=false;chain.push((stress,is_alive));
            }
            if !is_alive&&receipt_alive {return Err("nerve receipt returns a dead player to life".into());}
            let after=u16::try_from(receipt.value)?;let eased=world.content.chronicle_kinds[receipt.kind.index()].name=="nerve-eased";
            if eased&&after>=stress||!eased&&after<=stress {return Err(format!("nerve stress receipt disagrees with its preceding value: event {}, minute {minute}, {stress} to {after}",receipt.id.0).into());}
            if eased {
                let source=receipt.second.map(usize::try_from).transpose()?;
                if source.is_some_and(|source|source>=world.content.stress_causes.len()) {return Err("nerve relief names an absent source".into());}
                observations.push(ReliefObservation {amount:stress-after,source,alive_before:is_alive});
            }
            stress=after;chain.push((stress,is_alive));
        }
        if is_alive&&carry.is_some() {
            let Some((carried,false))=carry.filter(|_|death.is_some_and(|(at,_)|at==minute)) else {return Err(format!("nerve passive death has no observed carry at the recorded death minute: actor {slot}, minute {minute}").into());};
            stress=carried;is_alive=false;chain.push((stress,is_alive));
        }
        if let Some(terminal)=samples.last() {
            if *terminal!=(stress,is_alive) {return Err(format!("nerve terminal passive state disagrees with the complete receipt chain: actor {slot}, minute {minute}").into());}
            let mut position=0;
            for sample in &samples {
                let Some(offset)=chain[position..].iter().position(|held|held==sample) else {return Err(format!("nerve intermediate passive state has no ordered receipt or observed fatal carry: actor {slot}, minute {minute}").into());};
                position+=offset;
            }
        } else if (stress,is_alive)!=(before,before_alive) {
            let receipt=changes.last().expect("a receipt changed stress without a sample");
            return Err(format!("nerve stress receipt has no matching terminal passive state: event {}, minute {minute}",receipt.id.0).into());
        }
        previous[slot]=Some((stress,is_alive));
    }
    Ok(observations)
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn full_lifetime_comfort_ledgers_retain_their_share() {
        let maximum=i64::MAX as u64;
        let row=reading("life","comfort",7,Some(maximum),Some(maximum),None);
        assert_eq!(row["value_milli"],1000);
        assert_eq!(row["numerator"],maximum);
    }

}
