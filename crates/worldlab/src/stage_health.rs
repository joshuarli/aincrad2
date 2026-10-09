//! Bounded observations of first-floor balance over saved evidence.
use std::collections::{BTreeMap,BTreeSet};
use a2_base::{SimTime,ids::*};
use a2_sim::{World,state::{Life,Source},tuning_trace::{HarmCause,TuningEvent}};
use serde_json::{Value,json};
use crate::{Result,storage};

const DAY:u32=a2_base::time::MINUTES_PER_DAY;

pub(super) fn unread(reason:&str)->Value {json!({"status":"unread","value":null,"value_milli":null,"reason":reason})}
// The numerator can be accumulated XP from the complete fight trace; its
// scaled share can fit after a product that exceeds i64.
pub(super) fn share(count:usize,total:usize)->Value {
    if total==0 {let mut value=unread("zero denominator");value["numerator"]=json!(count);value["denominator"]=json!(total);return value;}
    json!({"status":"measured","numerator":count,"denominator":total,"value_milli":i64::try_from((i128::from(count as i64)*i128::from(1000)).div_euclid(i128::from(total as i64))).expect("stage share fits")})
}
fn living_at(world:&World,time:SimTime)->BTreeSet<PlayerId> {
    world.players.iter().filter(|player|match player.life {Life::Alive=>true,Life::Dead {at,..}=>at>time}).map(|player|player.id).collect()
}
fn outside(world:&World,location:LocationId)->bool {!world.content.locations[location.index()].safe}

// Initial states distinguish traces with exhaustive passive service and sleep hooks
// from older traces that can have no events of those kinds even when they occurred.
fn passive_coverage(world:&World,events:Option<&[TuningEvent]>,trace_from:Option<u32>,window_from:u32,gate_records:bool)->bool {
    if !gate_records {return false;}
    let Some(from)=trace_from.filter(|from|*from<=window_from) else {return false;};
    let Some(events)=events else {return false;};
    let mut waiting=BTreeSet::new();let mut sleeping=BTreeSet::new();
    for event in events {match event {
        TuningEvent::WaitingState {time,player,..} if time.0==from=>{waiting.insert(*player);},
        TuningEvent::SleepingState {time,player,..} if time.0==from=>{sleeping.insert(*player);},
        _=>{},
    }}
    world.players.iter().all(|player|waiting.contains(&player.id)&&sleeping.contains(&player.id))
}

// Retained fight records are selected for significance. Absence from them cannot
// establish that a person never fought; a trace must cover the entire requested interval.
fn combatants(world:&World,from:u32,to:u32,events:Option<&[TuningEvent]>)->BTreeSet<PlayerId> {
    let mut people=BTreeSet::new();
    for fight in &world.fights {if fight.time.0>=from&&fight.time.0<=to&&outside(world,fight.location) {people.extend(fight.players.iter().copied());}}
    if let Some(events)=events {for event in events {if let TuningEvent::Encounter {time,player,location,..}=event {if time.0>=from&&time.0<=to&&outside(world,*location) {people.insert(*player);}}}}
    people
}
fn fought(world:&World,time:SimTime,events:Option<&[TuningEvent]>,trace_from:Option<u32>)->Value {
    if time>world.time {return unread("run ended before the requested minute");}
    let living=living_at(world,time);let people=combatants(world,0,time.0,events).intersection(&living).copied().collect::<Vec<_>>();
    let mut result=if events.is_some()&&trace_from==Some(0) {share(people.len(),living.len())} else {unread("retained fights are incomplete and no complete encounter trace begins at minute zero")};
    result["minute"]=json!(time.0);result["denominator"]=json!(living.len());result["proven_people"]=json!(people.iter().map(|id|id.0).collect::<Vec<_>>());result["minimum_count"]=json!(people.len());result
}

// Combat's injury accounting calls severity two or greater serious and separately
// counts permanent wounds. Both disqualify fitness, even after treatment or a prosthesis.
pub(super) fn front(world:&World,boss:BossId)->Value {
    let ask=world.content.bosses[boss.index()].raid_min_level;
    let people=world.players.iter().filter(|player|player.is_alive()&&u16::from(player.body.level)>=ask).collect::<Vec<_>>();
    let mut levels=people.iter().map(|player|player.body.level).collect::<Vec<_>>();levels.sort_unstable();
    let worst_from=world.content.nerve.levels.len().checked_sub(1).filter(|_|world.content.nerve.levels.len()>=2);
    let fit=people.iter().filter(|player|u64::from(player.body.hp)*100>u64::from(player.body.hp_max)*80
        &&!player.fighting.injuries.iter().any(|wound|wound.permanent||wound.severity>=2)
        &&worst_from.is_some_and(|level|usize::from(world.nerve_level(player.id))<level)
        &&player.weapon.and_then(|item|world.items.get(item.index())).is_some_and(|item|item.durability>0&&item.owner==a2_sim::state::ItemOwner::Player(player.id))).map(|player|player.id.0).collect::<Vec<_>>();
    let mut fitness=if worst_from.is_some() {share(fit.len(),people.len())} else {unread("saved pack has fewer than two authored nerve thresholds")};
    fitness["people"]=json!(fit);fitness["denominator"]=json!(people.len());
    json!({"status":"measured","minute":world.time.0,"boss_id":boss.0,"boss":world.content.bosses[boss.index()].name,"level_ask":ask,
        "qualifiers":people.iter().map(|player|player.id.0).collect::<Vec<_>>(),"count":people.len(),"fit":fitness,
        "median_level":median_reading(&levels),
        "median_level_lower":levels.get(levels.len().saturating_sub(1)/2),"median_level_upper":levels.get(levels.len()/2),
        "definition":{"health":"strictly greater than 80% of maximum HP","serious_wound":"permanent or severity >= 2; treatment and prosthetics do not exempt it",
            "nerve":"current effective nerve level below the last two authored threshold levels; uses personal steadiness","worst_nerve_levels_from":worst_from,
            "working_weapon":"equipped item owned by the person with durability > 0"}})
}

// Only completed treatment or consumption with a known producer proves support.
// Production, sales and told facts alone never prove another person's use.
fn proven_support(world:&World,from:u32,events:Option<&[TuningEvent]>)->BTreeSet<PlayerId> {
    let mut people=BTreeSet::new();
    for event in &world.chronicle {
        if event.time.0<from||event.time>world.time||event.actors.len()!=2||event.actors[0]==event.actors[1] {continue;}
        let name=world.content.chronicle_kinds[event.kind.index()].name.as_str();
        if matches!(name,"infection-cured-by"|"bleeding-stopped-by"|"prosthetic-made")||name=="treated"&&event.value>0 {people.insert(event.actors[0]);}
    }
    if let Some(events)=events {for event in events {
        if let TuningEvent::SupportUsed {time,provider,recipient,provider_action_at,..}=event {
            if provider!=recipient&&time.0>=from&&*time<=world.time&&provider_action_at.0>=from&&*provider_action_at<=*time {people.insert(*provider);}
        }
        if let TuningEvent::Consumed {time,player,lots,..}=event {
        if time.0<from||*time>world.time {continue;}
        for (lot,quantity) in lots {if *quantity==0 {continue;}
            let Some(lot)=world.lots.get(lot.index()) else {continue;};
            let Some(origin)=world.chronicle.get(lot.origin.index()) else {continue;};
            if origin.time.0<from||origin.time>*time||world.content.chronicle_kinds[origin.kind.index()].name!="made" {continue;}
            if let Some(maker)=origin.actors.first().filter(|maker|**maker!=*player) {people.insert(*maker);}
        }
    }}}
    people
}
fn census(world:&World,ask:u16,events:Option<&[TuningEvent]>,trace_from:Option<u32>,gate_records:bool)->Value {
    let living=living_at(world,world.time);let from=world.time.0.saturating_sub(3*DAY);
    let front:BTreeSet<_>=living.iter().copied().filter(|id|u16::from(world.players[id.index()].body.level)>=ask).collect();
    let mut field=combatants(world,from,world.time.0,events);
    for event in &world.chronicle {if event.time.0>=from&&event.time<=world.time&&outside(world,event.location)&&world.content.chronicle_kinds[event.kind.index()].name=="explore" {field.extend(event.actors.iter().copied());}}
    field=field.intersection(&living).copied().filter(|id|!front.contains(id)).collect();
    let support=proven_support(world,from,events).intersection(&living).copied().filter(|id|!front.contains(id)&&!field.contains(id)).collect::<BTreeSet<_>>();
    let remainder=living.iter().copied().filter(|id|!front.contains(id)&&!field.contains(id)&&!support.contains(id)).collect::<Vec<_>>();
    let mut front_value=share(front.len(),living.len());front_value["people"]=json!(front.iter().map(|id|id.0).collect::<Vec<_>>());
    let complete=events.is_some()&&trace_from.is_some_and(|start|start<=from);
    let mut field_value=if complete {share(field.len(),living.len())} else {unread("retained fights cannot establish all field activity in the three-day window")};
    field_value["people"]=json!(field.iter().map(|id|id.0).collect::<Vec<_>>());field_value["minimum_count"]=json!(field.len());field_value["denominator"]=json!(living.len());
    let support_complete=complete&&passive_coverage(world,events,trace_from,from,gate_records);
    let mut support_value=if support_complete {share(support.len(),living.len())} else {unread("goods, mending and information use provenance is incomplete; completed services and followed consumption prove a lower bound only")};
    support_value["proven_people"]=json!(support.iter().map(|id|id.0).collect::<Vec<_>>());support_value["minimum_count"]=json!(if complete {Some(support.len())} else {None});support_value["denominator"]=json!(living.len());
    let mut shelter=if support_complete {share(remainder.len(),living.len())}else{unread("support and, without a complete trace, field activity cannot be excluded")};shelter["maximum_people"]=json!(remainder.iter().map(|id|id.0).collect::<Vec<_>>());shelter["maximum_count"]=json!(remainder.len());shelter["denominator"]=json!(living.len());
    let withdrawn=living.iter().filter(|id|world.players[id.index()].nerve.leisure.withdrawn_until>world.time.day()).map(|id|id.0).collect::<Vec<_>>();
    let scouting=living.iter().filter(|id|world.players[id.index()].mind.intention.as_ref().is_some_and(|intention|world.content.methods[intention.method.index()].name=="scout-boss-room"&&intention.steps.iter().any(|step|matches!(step,a2_protocol::BoundStep::Action(a2_protocol::Action::Travel {..})|a2_protocol::BoundStep::Repeat {action:a2_protocol::Action::Travel {..},..})))).map(|id|id.0).collect::<Vec<_>>();
    json!({"status":if support_complete {"measured"} else {"partial"},"minute":world.time.0,"living":living.len(),"window":{"from_minute_inclusive":from,"through_minute_inclusive":world.time.0},"level_ask":ask,
        "current_withdrawal":selected_share(&withdrawn,living.len()),"active_scout_travel_intention":selected_share(&scouting,living.len()),
        "first_fit_order":["front","field","support","sheltering"],"front":front_value,"field":field_value,"support":support_value,"sheltering":shelter})
}

fn careers(world:&World)->Value {
    let living=world.players.iter().filter(|player|player.is_alive()).collect::<Vec<_>>();
    let rows=world.content.careers.iter().map(|career|{
        let people=living.iter().filter(|player|player.mind.career==Some(career.id)).map(|player|player.id.0).collect::<Vec<_>>();
        let mut row=share(people.len(),living.len());row["career_id"]=json!(career.id.0);row["career"]=json!(career.name);row["people"]=json!(people);row
    }).collect::<Vec<_>>();
    json!({"status":"measured","minute":world.time.0,"living":living.len(),"careers":rows,
        "without_career":living.iter().filter(|player|player.mind.career.is_none()).map(|player|player.id.0).collect::<Vec<_>>()})
}

fn seven_careers(world:&World)->Value {
    let roster=["frontliner","hunter","scout","smith","broker","merchant","townie"];
    let living=world.players.iter().filter(|player|player.is_alive()).collect::<Vec<_>>();
    let mut counts=BTreeMap::new();
    for name in roster {
        let Some(career)=world.content.careers.iter().find(|career|career.name==name) else {return unread("one of the seven core careers is absent from the saved pack");};
        counts.insert(name,living.iter().filter(|player|player.mind.career==Some(career.id)).count());
    }
    let mut value=share(*counts.values().min().expect("seven career counts"),living.len());value["roster"]=json!(roster);value["counts"]=json!(counts);value["definition"]=json!("the smallest share among the seven core careers; all additional authored careers are reported separately");value
}
/// Who was made ill by a poisonous thing eaten or cooked by mistake, in the week before the day, and what they
/// knew: a double taken for its harmless twin, or a step of preparation gone wrong in a cook's hands. A double eaten
/// by someone who held that it harms, and a raw thing known to carry a risk and eaten anyway, are counted apart, as
/// choices. The reading is of the living, and rare is the point; the details say whether it fell on the unknowing,
/// and whether it fell off as the word spread.
fn poison(world:&World,events:Option<&[TuningEvent]>,trace_from:Option<u32>)->Value {
    let from=world.time.0.saturating_sub(7*DAY);
    let Some(events)=events.filter(|_|super::meal_share::covers(trace_from,from)) else {return unread("poison capture does not cover the preceding week");};
    let alive=|player:PlayerId|world.players.get(player.index()).is_some_and(|held|held.is_alive());
    let living=world.players.iter().filter(|player|player.is_alive()).count();
    let (mut recent,mut by_mistake)=(BTreeSet::new(),BTreeSet::new());
    let (mut doubles,mut slips,mut raw,mut unknowing,mut knowing)=(0usize,0usize,0usize,0usize,0usize);
    let mut again=BTreeSet::new();let mut seen=BTreeSet::new();
    let mut weekly=BTreeMap::<u32,usize>::new();
    for event in events {
        let TuningEvent::Harmed {time,player,item,cause,knew}=event else {continue;};
        let mistake=match cause {HarmCause::Double=>!*knew,HarmCause::Slip=>true,HarmCause::Raw=>false};
        // The whole capture, whatever the day: how the mistakes fell off, and who was harmed again by what had harmed them.
        if mistake {*weekly.entry(time.0.saturating_sub(trace_from.unwrap_or(0))/(7*DAY)).or_default()+=1;}
        if *cause==HarmCause::Double && !seen.insert((*player,*item)) {again.insert(*player);}
        if time.0>world.time.0 || time.0<=from {continue;}
        if alive(*player) {recent.insert(*player);if mistake {by_mistake.insert(*player);}}
        match cause {
            HarmCause::Double=>{doubles+=1;if *knew {knowing+=1;} else {unknowing+=1;}},
            HarmCause::Slip=>slips+=1,
            HarmCause::Raw=>raw+=1,
        }
    }
    let warning=world.content.runtime.fact(a2_content::runtime::FactName::IngredientHarm);
    let (mut learned,mut told)=(0usize,0usize);
    if let Some(kind)=warning {for player in world.players.iter().filter(|player|player.is_alive()) {
        let holds=player.beliefs.iter().filter(|belief|belief.key.kind==kind&&belief.value==1&&belief.confidence.get()>=world.content.tuning.assumption_confidence).map(|belief|&belief.source).collect::<Vec<_>>();
        if holds.is_empty() {continue;}
        if holds.iter().any(|source|matches!(source,Source::Observed)) {learned+=1;} else {told+=1;}
    }}
    let tally=|f:fn(&a2_sim::life::countryside::CountrysideTally)->u32|world.players.iter().map(|player|u64::from(f(&player.larder.countryside.tally))).sum::<u64>();
    let mut value=share(by_mistake.len(),living);
    value["definition"]=json!("living people made ill in the week by a double taken for its harmless twin or by a step of preparation gone wrong; a double eaten by someone who held that it harms, and a raw thing known to carry a risk and eaten anyway, are counted apart");
    value["week"]=json!({"doubles_eaten":doubles,"preparation_slips":slips,"raw_risks_taken":raw,"doubles_eaten_unknowing":unknowing,"doubles_eaten_knowing":knowing,"living_people_harmed_any_way":recent.len()});
    value["who"]=json!({"people_who_know_a_double_harms_having_been_harmed":learned,"people_who_know_having_only_been_told":told,"people_harmed_twice_by_the_same_double_in_the_capture":again.len()});
    value["run"]=json!({"doubles_taken_for_their_twins":tally(|t|t.mistakes),"doubles_spotted":tally(|t|t.doubles_spotted),"doubles_that_made_their_eater_ill":tally(|t|t.harmed),"steps_gone_wrong":tally(|t|t.slipped),"harms_by_week_of_the_whole_capture":weekly});
    value
}
/// Whether stalking strips the land: the share of game places that stand hunted out (under the
/// pack's share of their stock at the day's turn) for more than three days running now, with
/// what was taken of each place, and how many places ever stood so long hunted out.
fn game_places(world:&World)->Value {
    let places=world.game.len();
    let out=world.game.iter().filter(|state|state.low_days>3).count();
    let mut taken:Vec<u32>=world.game.iter().map(|state|state.taken).collect();taken.sort_unstable();
    let mut value=share(out,places);
    value["definition"]=json!("game places whose run of days hunted out at the day's turn is longer than three, of all game places");
    value["taken"]=json!({"total":taken.iter().map(|n|u64::from(*n)).sum::<u64>(),"median_per_place":taken.get(taken.len()/2).copied().unwrap_or(0),"most_from_one_place":taken.last().copied().unwrap_or(0),"places_taken_from":taken.iter().filter(|n|**n>0).count()});
    value["hunted_out"]=json!({"places_ever_over_three_days":world.game.iter().filter(|state|state.longest_low>3).count(),"longest_run_days":world.game.iter().map(|state|state.longest_low).max().unwrap_or(0),"stalking_bouts":world.work.stalking});
    value
}

/// The brewing trade at a checkpoint: who has a brewery (has laid a drink down to stand),
/// and what the chronicle up to then says of batches and vintages. The first value counts
/// the living brewers by career who have a brewery; the second the vintages laid down whose
/// cups were later sold to a shop or passed to someone, or that came to an heir.
fn brewing(world:&World)->(Value,Value) {
    use a2_content::runtime::{ChronicleName,SkillName};
    let content=&world.content;
    let kind=|name:ChronicleName|content.runtime.chronicle(name);
    let mixing=content.runtime.skill(SkillName::Mixing);
    let living=world.players.iter().filter(|player|player.is_alive());
    let brewery:Vec<u32>=living.clone().filter(|player|player.making.brewery.is_some()).map(|player|player.id.0).collect();
    let brewer=|player:&a2_sim::state::Player|player.mind.career.is_some_and(|career|content.careers[career.index()].slot.is_some()&&content.careers[career.index()].slot==mixing);
    let brewers_with=living.clone().filter(|player|brewer(player)&&player.making.brewery.is_some()).map(|player|player.id.0).collect::<Vec<_>>();
    let brewers=living.filter(|player|brewer(player)).count();
    let told=|name:ChronicleName|kind(name).map_or(0,|kind|world.chronicle.iter().filter(|event|event.kind==kind&&event.time<=world.time).count());
    let mut faults=[0usize;3];
    if let Some(spoiled)=kind(ChronicleName::BatchSpoiled) {
        for event in world.chronicle.iter().filter(|event|event.kind==spoiled&&event.time<=world.time) {if let Some(fault)=event.second.and_then(|second|usize::try_from(second-1).ok()).filter(|at|*at<3) {faults[fault]+=1;}}
    }
    // A vintage's cups are a lot whose origin is its laying down; a sale or a passing on of one is the vintage sold.
    let vintage=kind(ChronicleName::VintageLaid);
    let (mut sold,mut moved,mut inherited)=(BTreeSet::new(),BTreeSet::new(),BTreeSet::new());
    for event in world.chronicle.iter().filter(|event|event.time<=world.time) {
        let disposed=[ChronicleName::LotSold,ChronicleName::LotPassed].into_iter().any(|name|kind(name)==Some(event.kind));
        if !disposed {continue;}
        let (lot,_)=a2_sim::life::lots::lot_of_value(event.value);
        let Some(origin)=world.lots.get(lot.index()).map(|lot|&world.chronicle[lot.origin.index()]) else {continue;};
        if Some(origin.kind)!=vintage {continue;}
        sold.insert(origin.id);
        if event.location!=origin.location {moved.insert(origin.id);}
    }
    if let Some(passed)=kind(ChronicleName::BatchInherited) {
        // An heir comes into a batch, and a vintage is one whose recipe ages.
        for event in world.chronicle.iter().filter(|event|event.kind==passed&&event.time<=world.time) {
            if usize::try_from(event.value).ok().and_then(|recipe|content.recipes.get(recipe)).is_some_and(|recipe|recipe.ages) {inherited.insert(event.id);}
        }
    }
    let details=json!({"living_brewers_by_career":brewers,"living_with_a_brewery":brewery.len(),"people_with_a_brewery":brewery,
        "breweries_opened":told(ChronicleName::BreweryOpened),"batches_laid":told(ChronicleName::BatchLaid),"batches_opened":told(ChronicleName::BatchOpened),
        "batches_gone_wrong":{"bad_cask":faults[0],"soured":faults[1],"stuck_ferment":faults[2]},"standing_now":world.batches.len(),"vintages_standing_now":world.batches.iter().filter(|batch|batch.vintage.is_some()).count(),
        "vintages_laid":told(ChronicleName::VintageLaid),"vintages_sold_or_passed":sold.len(),"vintages_sold_away_from_where_they_were_laid":moved.len(),"vintages_come_to_an_heir":inherited.len()});
    let mut first=scalar(i64::try_from(brewers_with.len()).expect("a count fits"));
    first["definition"]=json!("living people whose career's craft is mixing and who have laid a drink down to stand somewhere");first["brewing"]=details.clone();
    let mut second=scalar(i64::try_from(sold.len()+inherited.len()).expect("a count fits"));
    second["definition"]=json!("vintages (batches of a recipe that ages) whose cups were later sold to a shop or passed to someone, and vintages that came to an heir standing");second["brewing"]=details;
    (first,second)
}
fn costs(world:&World)->Value {
    let living=world.players.iter().filter(|player|player.is_alive()).collect::<Vec<_>>();
    let permanent=living.iter().filter(|player|player.fighting.injuries.iter().any(|wound|wound.permanent)).map(|player|player.id.0).collect::<Vec<_>>();
    let worst=world.content.nerve.levels.len().checked_sub(1).filter(|_|world.content.nerve.levels.len()>=2);
    let nerve=living.iter().filter(|player|worst.is_some_and(|level|usize::from(world.nerve_level(player.id))>=level)).map(|player|player.id.0).collect::<Vec<_>>();
    let mut permanent_value=share(permanent.len(),living.len());permanent_value["people"]=json!(permanent);
    let mut nerve_value=if worst.is_some() {share(nerve.len(),living.len())} else {unread("saved pack has fewer than two authored nerve thresholds")};nerve_value["people"]=json!(nerve);
    json!({"deaths_initial":share(world.players.len()-living.len(),world.players.len()),"permanent_injury_living":permanent_value,"worst_nerve_living":nerve_value})
}

fn row(section:&str,marker:&str,day:Option<u32>,floor:Option<u8>,observation:Value,world:Option<&World>)->Value {
    let observed=observation["status"]=="measured";
    let scalar=observation["value"].as_i64();
    json!({"section":section,"marker":marker,"day":day,"floor":floor,"status":if observed {"observed"} else {"unobserved"},
        "numerator":observation.get("numerator").cloned().or_else(||scalar.map(|value|json!(value))),
        "denominator":observation.get("denominator").cloned().or_else(||scalar.map(|_|json!(1))),
        "value_milli":observation["value_milli"].as_i64().or_else(||scalar.map(|value|value*1000)),
        "reason":if observed {Value::Null} else {observation["reason"].clone()},
        "details":{"actual_minute":world.map(|world|world.time.0),"read_early":world.is_some_and(|world|day.is_some_and(|day|world.time.0<day*DAY)),"observation":observation}})
}
fn scalar(value:i64)->Value {json!({"status":"measured","value":value})}
fn selected_share(ids:&[u32],total:usize)->Value {let mut value=share(ids.len(),total);value["people"]=json!(ids);value}
fn median_reading(values:&[u8])->Value {
    if values.is_empty() {return unread("no living people in the cohort");}
    let mut values=values.to_vec();values.sort_unstable();
    let lower=i64::from(values[(values.len()-1)/2]);let upper=i64::from(values[values.len()/2]);
    json!({"status":"measured","numerator":lower+upper,"denominator":2,"value_milli":(lower+upper)*500,"definition":"arithmetic mean of the two middle values for an even cohort"})
}

fn labor_skill(world:&World,action:&a2_protocol::Action)->Option<SkillId> {
    use a2_content::runtime::SkillName;
    use a2_protocol::Action;
    let skill=match action {
        Action::Fish {..}=>SkillName::Fishing,
        Action::Forage {..}=>SkillName::Foraging,
        Action::Stalk {..}=>SkillName::Stalking,
        Action::Garden {..}=>SkillName::Gardening,
        Action::Make {recipe,..}=>return Some(world.content.recipes[recipe.index()].craft),
        Action::Hunt {..}|Action::FightBoss=>SkillName::Combat,
        Action::Explore|Action::WriteGuide {..}|Action::CopyGuide {..}=>SkillName::Searching,
        Action::Repair {..}=>SkillName::Smithing,
        Action::Treat {..}=>SkillName::FirstAid,
        _=>return None,
    };world.content.runtime.skill(skill)
}

/// The trades the gathering-and-making rows count as a person's main work. Cooking is
/// counted only as far as it was for other people (see `main_work`).
const TRADE_SKILLS:[&str;8]=["fishing","foraging","stalking","gardening","cooking","mixing","tailoring","carpentry"];

/// The craft a counter's hours are worked in, by the kind its keeper last opened it as at or
/// before `at`: a bar's are mixing, a house's or a stall's cooking. A counter is kept only
/// while it stands, and every opening is chronicled, so the latest opening is its kind.
fn counter_craft(world:&World,openings:&[(u32,i32)],at:u32)->Option<SkillId> {
    use a2_content::runtime::SkillName;
    let (_,kind)=openings.iter().rev().find(|(time,_)|*time<=at)?;
    world.content.runtime.skill(if *kind==a2_protocol::CounterKind::Bar as i32 {SkillName::Mixing} else {SkillName::Cooking})
}

// Main work is the largest timed labor total in the trailing week, ending in
// ascending skill ID on ties. Combat, scouting, repair and first aid compete with
// the named trades. Travel and leisure are not labor; zero labor has no main work.
// Cooking is a trade only when it is for other people: a person's cooking minutes are
// counted in the share of the servings of their cooking eaten in the week that someone
// else ate (at a counter, a host's table, a hall's or a household's), and the hours a
// counter is kept are all the keeper's craft. Cooking one's own supper is provisioning,
// which the food-time reading measures; it is no more a trade than eating is.
fn main_work(world:&World,events:Option<&[TuningEvent]>,trace_from:Option<u32>)->Value {
    use a2_sim::tuning_trace::EatenFrom;
    let from=world.time.0.saturating_sub(7*DAY);
    if events.is_none()||trace_from.is_none_or(|start|start>from) {return unread("complete episode labor trace for the preceding week is required");}
    let events=events.unwrap();
    let cooking=world.content.runtime.skill(a2_content::runtime::SkillName::Cooking);
    let opened=world.content.chronicle_kinds.iter().find(|kind|kind.name=="counter-opened").map(|kind|kind.id);
    let mut openings=vec![Vec::<(u32,i32)>::new();world.players.len()];
    for event in world.chronicle.iter().filter(|event|Some(event.kind)==opened&&event.time<=world.time) {
        if let Some(keeper)=event.actors.first() {openings[keeper.index()].push((event.time.0,event.value));}
    }
    let mut hours=vec![BTreeMap::<SkillId,u32>::new();world.players.len()];
    let mut cooked=vec![0u32;world.players.len()];
    // Servings of each cook's cooking eaten in the week: by others, and by the cook.
    let mut eaten=vec![(0u64,0u64);world.players.len()];
    for event in events {match event {
        TuningEvent::Episode {player,action,observed_from,end,..}=>{
            if !world.players[player.index()].is_alive() {continue;}
            let duration=end.0.min(world.time.0).saturating_sub(observed_from.0.max(from));
            if duration==0 {continue;}
            let skill=match action {
                a2_protocol::Action::KeepCounter {..}=>counter_craft(world,&openings[player.index()],observed_from.0),
                _=>labor_skill(world,action),
            };
            let Some(skill)=skill else {continue;};
            if Some(skill)==cooking&&matches!(action,a2_protocol::Action::Make {..}) {cooked[player.index()]+=duration;continue;}
            *hours[player.index()].entry(skill).or_default()+=duration;
        },
        TuningEvent::Eaten {time,player,item,qty,from:EatenFrom::Cooked {by,..},..} if time.0>from&&*time<=world.time
            &&world.content.items.get(item.index()).is_some_and(|def|def.kind==a2_content::ItemKind::Food)=>{
            let tally=&mut eaten[by.index()];
            if player==by {tally.1+=u64::from(*qty);} else {tally.0+=u64::from(*qty);}
        },
        _=>{},
    }}
    let (mut cooking_minutes,mut for_others)=(0u64,0u64);
    if let Some(cooking)=cooking {
        for (index,minutes) in cooked.iter().enumerate().filter(|(_,minutes)|**minutes>0) {
            let (others,own)=eaten[index];
            let share=if others+own==0 {0} else {u32::try_from(a2_base::fixed::mul_div(i64::from(*minutes),i64::try_from(others).expect("a week's servings fit"),i64::try_from(others+own).expect("a week's servings fit"))).expect("a share of minutes fits")};
            cooking_minutes+=u64::from(*minutes);for_others+=u64::from(share);
            if share>0 {*hours[index].entry(cooking).or_default()+=share;}
        }
    }
    let mut by_skill=BTreeMap::<SkillId,Vec<u32>>::new();
    for player in world.players.iter().filter(|player|player.is_alive()) {
        if let Some((skill,_))=hours[player.id.index()].iter().min_by_key(|(skill,minutes)|(std::cmp::Reverse(**minutes),**skill)) {by_skill.entry(*skill).or_default().push(player.id.0);}
    }
    let living=world.players.iter().filter(|player|player.is_alive()).count();
    let mut rows=BTreeMap::new();let mut maximum=0;let mut all=0;
    for skill in &world.content.skills {
        let people=by_skill.get(&skill.id).cloned().unwrap_or_default();
        if TRADE_SKILLS.contains(&skill.name.as_str()) {maximum=maximum.max(people.len());all+=people.len();}
        let mut value=selected_share(&people,living);value["skill"]=json!(skill.name);rows.insert(skill.id.0.to_string(),value);
    }
    json!({"status":"measured","from_minute":from,"through_minute":world.time.0,"by_skill":rows,"maximum_target_trade":share(maximum,living),"all_target_trades":share(all,living),
        "trades":TRADE_SKILLS,"cooking":{"minutes_cooked":cooking_minutes,"minutes_counted_as_cooking_for_others":for_others},
        "definition":"main work is the largest timed labor total in the preceding seven days, ties ascending skill ID; instantaneous buying and selling has no working duration; people with no timed labor have no main work; a cook's minutes count as cooking in the share of the servings of their cooking eaten in the week that others ate, and a counter's hours as its keeper's craft (mixing at a bar, cooking at a house or stall)"})
}

fn sleep_places(world:&World,events:Option<&[TuningEvent]>,trace_from:Option<u32>,gate_records:bool)->Value {
    let from=world.time.0.saturating_sub(DAY);
    if !passive_coverage(world,events,trace_from,from,gate_records) {return unread("actual sleep-location capture is absent or does not cover the preceding day");}
    let start=world.content.locations.iter().find(|location|location.name=="Town of Beginnings").map(|location|location.id);
    let Some(start)=start else {return unread("saved pack has no Town of Beginnings location");};
    let highest=world.content.floors.iter().zip(&world.floors).filter(|(_,state)|state.opened.is_some()).map(|(floor,_)|floor.number).max();
    let mut last=BTreeMap::new();
    for event in events.unwrap() {if let TuningEvent::Slept {time,player,location,..}=event {if time.0>from&&*time<=world.time&&world.players[player.index()].is_alive() {last.insert(*player,(*time,*location));}}}
    let mut town=Vec::new();let mut upper=Vec::new();let mut frontier=Vec::new();
    for (player,(_,location)) in &last {
        if *location==start {town.push(player.0);}
        let floor=world.content.runtime.floor_of(*location);
        if floor>1 {upper.push(player.0);}if Some(floor)==highest {frontier.push(player.0);}
    }
    let living=world.players.iter().filter(|player|player.is_alive()).count();
    json!({"town":selected_share(&town,living),"above_first":selected_share(&upper,living),"highest_open":selected_share(&frontier,living),
        "definition":"most recent completed night's sleep in the preceding 24 hours; all living people are the denominator, including those who did not complete a night's sleep","from_minute_exclusive":from,"through_minute":world.time.0,"highest_open_floor":highest})
}

#[derive(Clone,Copy)]
enum WaitChange { Waiting(bool,bool),Sleeping(bool) }

fn waiting_hours(world:&World,events:Option<&[TuningEvent]>,trace_from:Option<u32>,gate_records:bool)->Value {
    let from=world.time.0.saturating_sub(7*DAY);
    if !passive_coverage(world,events,trace_from,from,gate_records) {return unread("waiting binding availability and sleeping state capture does not cover the preceding week");}
    let mut changes=vec![Vec::<(u32,usize,WaitChange)>::new();world.players.len()];
    for (index,event) in events.unwrap().iter().enumerate() {match event {
        TuningEvent::WaitingState {time,player,waiting,any_bindable_step,..} if *time<=world.time=>changes[player.index()].push((time.0,index,WaitChange::Waiting(*waiting,*any_bindable_step))),
        TuningEvent::SleepingState {time,player,sleeping} if *time<=world.time=>changes[player.index()].push((time.0,index,WaitChange::Sleeping(*sleeping))),
        _=>{},
    }}
    let mut awake=0usize;let mut unbound=0usize;
    for player in world.players.iter().filter(|player|player.is_alive()) {
        let timeline=&mut changes[player.id.index()];timeline.sort_by_key(|(time,index,_)|(*time,*index));
        let (mut cursor,mut waiting,mut bindable,mut sleeping)=(trace_from.unwrap(),false,false,false);
        for (time,_,change) in timeline.iter().copied().chain(std::iter::once((world.time.0,usize::MAX,WaitChange::Sleeping(false)))) {
            let minutes=time.min(world.time.0).saturating_sub(cursor.max(from)) as usize;
            if !sleeping {awake+=minutes;if waiting&&!bindable {unbound+=minutes;}}
            match change {WaitChange::Waiting(is_waiting,is_bindable)=>{waiting=is_waiting;bindable=is_bindable;},WaitChange::Sleeping(is_sleeping)=>sleeping=is_sleeping}
            cursor=time;
        }
    }
    let mut value=share(unbound,awake);value["from_minute"]=json!(from);value["through_minute"]=json!(world.time.0);value["unit"]=json!("person-minutes among people living at the read minute");
    value["definition"]=json!("time in Wait with no bindable plan step, outside recorded Rest or RestToHeal episodes, divided by time outside those resting episodes");value
}

fn levels(world:&World,ask:u16,events:Option<&[TuningEvent]>,trace_from:Option<u32>)->Vec<(&'static str,Value)> {
    let living=world.players.iter().filter(|player|player.is_alive()).collect::<Vec<_>>();
    let mut values=living.iter().map(|player|player.body.level).collect::<Vec<_>>();values.sort_unstable();
    let front_levels=living.iter().filter(|player|u16::from(player.body.level)>=ask).map(|player|player.body.level).collect::<Vec<_>>();
    let absent=unread("no living people in the cohort");
    let level_value=|value:Option<i64>|value.map(scalar).unwrap_or_else(||absent.clone());
    let all_median=median_reading(&values);let front_median=median_reading(&front_levels);
    let difference=front_median["value_milli"].as_i64().zip(all_median["value_milli"].as_i64()).map(|(front,all)|json!({"status":"measured","numerator":front-all,"denominator":1000,"value_milli":front-all})).unwrap_or_else(||absent.clone());
    let mut result=vec![("Level of the living, median",all_median),
        ("Level of the lowest tenth",level_value(values.get(values.len().saturating_sub(1)/10).copied().map(i64::from))),
        ("Level of the highest tenth",level_value(values.get((values.len()*9).div_ceil(10).saturating_sub(1)).copied().map(i64::from))),
        ("Front's median level above everyone's median",difference)];
    for (marker,rank) in [("Rank II or above in any skill","II"),("Rank III or above","III"),("Rank V","V")] {
        let threshold=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).and_then(|scale|world.content.scales[scale.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some(rank)).map(|rung|rung.at));
        let observation=threshold.map(|threshold|{
            let ids=living.iter().filter(|player|player.proficiency.values().any(|value|i32::from(value.get())>=threshold)).map(|player|player.id.0).collect::<Vec<_>>();
            let mut observation=if rank=="V" {scalar(ids.len() as i64)} else {selected_share(&ids,living.len())};observation["people"]=json!(ids);observation["threshold"]=json!(threshold);observation
        }).unwrap_or_else(||unread("saved proficiency scale does not define this rank"));result.push((marker,observation));
    }
    let complete=events.is_some()&&trace_from==Some(0);
    let mut all_xp=0usize;let mut challenging_xp=0usize;let mut empty_slots=BTreeSet::new();
    if let Some(events)=events {for event in events {
        match event {
            TuningEvent::XpGain {time,player,xp,..} if *time<=world.time&&world.players[player.index()].is_alive()=>all_xp+=*xp as usize,
            TuningEvent::Encounter {time,player,starting_level,monster,xp,..} if *time<=world.time&&world.players[player.index()].is_alive()=>{
                if monster.is_some_and(|monster|world.content.monsters[monster.index()].level>=u16::from(*starting_level)) {challenging_xp+=*xp as usize;}
            },
            TuningEvent::SkillSlotChanged {time,player,reset_proficiency:Some(points),..} if *time<=world.time&&time.0>=world.time.0.saturating_sub(7*DAY)&&*points>0&&world.players[player.index()].is_alive()=>{empty_slots.insert(player.0);},
            _=>{},
        }
    }}
    result.push(("Experience earned in fights at or above the fighter's own level",if complete {share(challenging_xp,all_xp)}else{unread("complete XP and encounter trace from minute zero is required")}));
    result.push(("People who emptied a skill slot that week and lost what was in it",if complete {selected_share(&empty_slots.into_iter().collect::<Vec<_>>(),living.len())}else{unread("complete skill slot change trace is required")}));
    result.push(("Skill gained from work whose result somebody used",unread("skill gains lack exhaustive links from each work result to recipient use")));
    result
}

fn clear_cost(saved:&storage::SavedRun,floor:&storage::FloorSnapshot)->Value {
    let Some(fight)=saved.world.fights.iter().find(|fight|fight.boss==Some(floor.boss)&&fight.time==floor.time&&fight.result==a2_sim::bridge::FightResult::Won) else {return unread("winning boss fight record is missing");};
    let deaths=fight.players.iter().filter(|player|matches!(floor.world.players[player.index()].life,Life::Dead {at,..} if at==floor.time)).map(|player|player.0).collect::<Vec<_>>();
    let mut value=selected_share(&deaths,fight.players.len());value["fight_id"]=json!(fight.id.0);value["raiders"]=json!(fight.players.iter().map(|id|id.0).collect::<Vec<_>>());value
}

fn followup_end(world:&World,requested:u32)->Option<u32> {
    if world.time.0>=requested {Some(requested)}else if matches!(world.ended,Some(a2_sim::state::EndReason::FloorCleared {..})) {Some(world.time.0)}else{None}
}

// The cohort is fixed at the previous clear. Once a survivor attains the level,
// a later death cannot undo that attainment; current survival is measured separately.
fn qualified_survivors(previous:&World,raiders:&[PlayerId],through:u32,events:&[TuningEvent],ask:u16)->Value {
    let survivors=raiders.iter().filter(|player|previous.players[player.index()].is_alive()).copied().collect::<BTreeSet<_>>();
    let mut qualifiers=survivors.iter().copied().filter(|player|u16::from(previous.players[player.index()].body.level)>=ask).collect::<BTreeSet<_>>();
    for event in events {if let TuningEvent::XpGain {time,player,level_after,..}=event {if time.0>previous.time.0&&time.0<=through&&u16::from(*level_after)>=ask&&survivors.contains(player) {qualifiers.insert(*player);}}}
    let mut value=share(qualifiers.len(),survivors.len());value["people"]=json!(qualifiers.iter().map(|id|id.0).collect::<Vec<_>>());value["from_minute"]=json!(previous.time.0);value["through_minute"]=json!(through);value
}

fn survivor_qualification(context:&super::balance_markers::Context<'_>,floor:&storage::FloorSnapshot)->Value {
    if floor.floor==1 {return unread("not applicable to the first floor column");}
    let Some(previous)=context.saved.floors.iter().find(|previous|previous.floor+1==floor.floor) else {return unread("previous floor clear is missing");};
    let Some(fight)=context.saved.world.fights.iter().find(|fight|fight.boss==Some(previous.boss)&&fight.time==previous.time&&fight.result==a2_sim::bridge::FightResult::Won) else {return unread("previous winning boss fight record is missing");};
    let requested=previous.time.0.checked_add(5*DAY).expect("saved five-day window fits simulation time");
    let Some(through)=followup_end(&context.saved.world,requested) else {return unread("five-day qualification follow-up is censored by the end of the run");};
    if context.events.is_none()||context.trace_from_minute.is_none_or(|from|from>previous.time.0) {return unread("complete XP trace since the previous clear is required");}
    let ask=context.saved.content.bosses[floor.boss.index()].raid_min_level;
    let mut value=qualified_survivors(&previous.world,&fight.players,through,context.events.unwrap(),ask);
    value["requested_through_minute"]=json!(requested);value["early_completed"]=json!(through<requested);value
}

fn qualifier_turnover(context:&super::balance_markers::Context<'_>,floor:&storage::FloorSnapshot)->Value {
    let from=floor.time.0.saturating_sub(7*DAY);
    if context.events.is_none()||context.trace_from_minute.is_none_or(|start|start>from) {return unread("complete level attainment trace for the pre-clear week is required");}
    let ask=context.saved.content.bosses[floor.boss.index()].raid_min_level;let mut new=BTreeSet::new();
    for event in context.events.unwrap() {if let TuningEvent::XpGain {time,player,level_before,level_after,..}=event {if time.0>=from&&*time<=floor.time&&u16::from(*level_before)<ask&&u16::from(*level_after)>=ask {new.insert(*player);}}}
    let deaths=floor.world.players.iter().filter(|player|u16::from(player.body.level)>=ask&&matches!(player.life,Life::Dead {at,..} if at.0>=from&&at<=floor.time)).count();
    let mut value=share(new.len(),deaths);value["new_qualifiers"]=json!(new.iter().map(|id|id.0).collect::<Vec<_>>());value["definition"]=json!("distinct first crossings of the clear boss's level ask in the preceding seven days, divided by deaths of people at or above that ask");value
}

fn death_danger(world:&World)->Value {
    let dead=world.players.iter().filter(|player|!player.is_alive()).collect::<Vec<_>>();let mut above=0usize;
    for player in &dead {
        let Life::Dead {event,..}=player.life else {unreachable!()};
        let Some(event)=world.chronicle.get(event.index()) else {return unread("a death lacks its death-location receipt");};
        if world.content.locations[event.location.index()].level_min>=u16::from(player.body.level)+2 {above+=1;}
    }
    let mut value=share(above,dead.len());value["definition"]=json!("death location's authored minimum level >= retained victim level + 2");value
}

// Rows identify their authored marker, while the shared registry owns bands and gate status.
pub(super) fn observe(context:&super::balance_markers::Context<'_>)->Result<Vec<Value>> {
    let mut rows=Vec::new();
    for (day,ask) in [(7,8),(14,13),(30,17)] {
        let world=context.day(day);let absent=unread("exact day state unavailable and no permitted early-clear final state");
        let census=world.map(|world|census(world,ask,context.events,context.trace_from_minute,context.passive_gate_records));
        let mut add=|section:&str,marker:&str,value:Value|rows.push(row(section,marker,Some(day),None,value,world));
        for (marker,key) in [("Front","front"),("Field","field"),("Support","support"),("Sheltering","sheltering")] {
            let mut value=census.as_ref().map(|census|census[key].clone()).unwrap_or_else(||absent.clone());
            if key=="front" {value["tier_census"]=census.clone().unwrap_or_else(||absent.clone());}add("Who is doing what",marker,value);
        }
        let sleeps=world.map(|world|sleep_places(world,context.events,context.trace_from_minute,context.passive_gate_records)).unwrap_or_else(||absent.clone());
        for (marker,key) in [("Sleep in the Town of Beginnings","town"),("Sleep on a floor above the first","above_first"),("Sleep on the highest open floor","highest_open")] {let mut value=sleeps.get(key).cloned().unwrap_or_else(||sleeps.clone());value["sleep_details"]=sleeps.clone();add("Who is doing what",marker,value);}
        let fought_time=if day==7 {SimTime(world.filter(|world|world.time.0<3*DAY).map_or(3*DAY,|world|world.time.0))}else{world.map_or(SimTime(day*DAY),|world|world.time)};
        add("Who is doing what","Has fought outside a safe place at least once",fought(&context.saved.world,fought_time,context.events,context.trace_from_minute));
        let career=world.map(careers);let maximum=career.as_ref().and_then(|value|value["careers"].as_array()).and_then(|rows|rows.iter().filter_map(|row|row["value_milli"].as_i64()).max()).map(|value|json!({"status":"measured","value_milli":value,"denominator":career.as_ref().unwrap()["living"],"numerator":career.as_ref().unwrap()["careers"].as_array().unwrap().iter().filter_map(|row|row["numerator"].as_u64()).max(),"careers":career})).unwrap_or_else(||absent.clone());
        add("Who is doing what","Any one career",maximum);
        let smith=career.as_ref().and_then(|value|value["careers"].as_array()).and_then(|rows|rows.iter().find(|row|row["career"]=="smith")).cloned().unwrap_or_else(||absent.clone());add("Who is doing what","Smiths",smith);
        add("Who is doing what","Each of the seven careers",world.map(seven_careers).unwrap_or_else(||absent.clone()));
        let main_work=world.map(|world|main_work(world,context.events,context.trace_from_minute)).unwrap_or_else(||absent.clone());
        for (marker,key) in [("Any one gathering or making trade (fishing, foraging, stalking, gardening, cooking for others, mixing, tailoring, carpentry) as a person's main work","maximum_target_trade"),("All gathering and making trades together","all_target_trades")] {
            let mut value=main_work.get(key).cloned().unwrap_or_else(||main_work.clone());value["main_work_details"]=main_work.clone();add("Who is doing what",marker,value);
        }
        add("Who is doing what","Waking hours spent waiting with no step that can bind",world.map(|world|waiting_hours(world,context.events,context.trace_from_minute,context.passive_gate_records)).unwrap_or_else(||absent.clone()));
        add("Who is doing what","Waking hours of the field and front spent recovering",unread("daily historical tier membership and waking recovery intervals are not retained"));
        let costs=world.map(costs);
        add("What it costs","Dead, of the initial 1,000",costs.as_ref().map(|costs|costs["deaths_initial"].clone()).unwrap_or_else(||absent.clone()));
        add("What it costs","Living with a permanent injury",costs.as_ref().map(|costs|costs["permanent_injury_living"].clone()).unwrap_or_else(||absent.clone()));
        add("What it costs","Deaths in a place two or more levels above the one who died",world.map(death_danger).unwrap_or_else(||absent.clone()));
        add("The economy","Game taken per place, and places hunted out for more than a few days",world.map(game_places).unwrap_or_else(||absent.clone()));
        add("What it costs","Poisonous raw ingredients eaten by mistake, and who",world.map(|world|poison(world,context.events,context.trace_from_minute)).unwrap_or_else(||absent.clone()));
        let (brewers,vintages)=world.map(brewing).unwrap_or_else(||(absent.clone(),absent.clone()));
        add("Trades","Brewers with a brewery: a drink of theirs laid down to stand",brewers);
        add("Trades","Vintages laid down that were later sold or came to an heir",vintages);
        add("The economy","Drinks mixed to order, of drinks poured over a counter",world.map(|world|super::bar_markers::mixed_drinks(world,context.events,context.trace_from_minute)).unwrap_or_else(||absent.clone()));
        add("Knowledge","Rumours sold over a bar's counter in the week, per 100 living",world.map(super::bar_markers::rumours_sold).unwrap_or_else(||absent.clone()));
        add("Renown","Deeds first heard in a tavern song in the week, per 100 living",world.map(super::bar_markers::songs_heard).unwrap_or_else(||absent.clone()));
        add("Knowledge","Secrets let slip to a bartender in the week, per 100 living",world.map(super::bar_markers::secrets_heard).unwrap_or_else(||absent.clone()));
        add("Trades","Ingredients houses asked gatherers for that were brought",world.map(super::marker_patronage::ingredient_orders).unwrap_or_else(||absent.clone()));
        add("The economy","Meals given for nothing at counters and soup kitchens in the week",world.map(super::marker_patronage::meals_given).unwrap_or_else(||absent.clone()));
        add("The economy","Houses whose menu changed with the season",world.map(super::marker_patronage::seasonal_menus).unwrap_or_else(||absent.clone()));
        add("The economy","Reviews of counters posted on the towns' notice boards",world.map(super::marker_patronage::reviews).unwrap_or_else(||absent.clone()));
        let recent=world.map(|world|{
            let first=world.players.iter().filter(|player|matches!(player.life,Life::Dead {at,..} if at.0<=7*DAY)).count();
            let recent=world.players.iter().filter(|player|matches!(player.life,Life::Dead {at,..} if at.0>world.time.0.saturating_sub(7*DAY)&&at<=world.time)).count();share(recent,first)
        }).unwrap_or_else(||absent.clone());add("What it costs","Deaths in the last seven days against the first seven",recent);
        let learning=world.map(|world|levels(world,ask,context.events,context.trace_from_minute)).unwrap_or_else(||LEVEL_MARKERS.iter().map(|marker|(*marker,absent.clone())).collect());
        for (marker,value) in learning {add("Levels and learning",marker,value);}
    }
    for number in 1..=3 {
        let floor=context.saved.floors.iter().find(|floor|floor.floor==number);
        let front=floor.map(|floor|front(&floor.world,floor.boss));let missing=unread("no verified clear snapshot for this floor");
        let mut add=|marker:&str,value:Value|rows.push(row("The front",marker,None,Some(number),value,floor.map(|floor|&floor.world)));
        add("Living people meeting the boss's level ask on the day of the clear",front.as_ref().map(|front|{let mut value=scalar(front["count"].as_i64().expect("front count is an integer"));value["qualifiers"]=front["qualifiers"].clone();value["level_ask"]=front["level_ask"].clone();value}).unwrap_or_else(||missing.clone()));
        add("Of those, fit to fight (above 80% health, no serious wound, nerve not in its two worst levels, a working weapon)",front.as_ref().map(|front|{let mut value=front["fit"].clone();value["definition"]=front["definition"].clone();value}).unwrap_or_else(||missing.clone()));
        add("Their median level",front.as_ref().map(|front|front["median_level"].clone()).unwrap_or_else(||missing.clone()));
        add("Raiders killed in the clear",floor.map(|floor|clear_cost(context.saved,floor)).unwrap_or_else(||missing.clone()));
        add("Survivors of the previous floor's clear who meet this floor's ask within five days of that clear",floor.map(|floor|survivor_qualification(context,floor)).unwrap_or_else(||missing.clone()));
        add("New qualifiers in the week before the clear, against front deaths in it",floor.map(|floor|qualifier_turnover(context,floor)).unwrap_or_else(||missing.clone()));
    }
    Ok(rows)
}

const LEVEL_MARKERS:&[&str]=&["Level of the living, median","Level of the lowest tenth","Level of the highest tenth","Front's median level above everyone's median","Experience earned in fights at or above the fighter's own level","Rank II or above in any skill","Rank III or above","Rank V","Skill gained from work whose result somebody used","People who emptied a skill slot that week and lost what was in it"];

#[cfg(test)]
mod tests {
    use super::*;
    fn world()->World {
        let mut content=crate::test_support::content().clone();content.population.count=6;
        World::new(&content,&a2_battle::BattlePack::default(),1)
    }
    fn event(world:&mut World,name:&str,actors:Vec<PlayerId>,time:u32,location:LocationId,value:i32) {
        let kind=world.content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
        world.chronicle.push(a2_sim::ChronicleEvent {id:EventId(world.chronicle.len() as u32),time:SimTime(time),kind,actors,location,reasons:Vec::new(),item:None,commitment:None,fact:None,value,second:None,expedition:None});
    }
    #[test]
    fn census_uses_first_fit_living_people_and_requires_recipient_use() {
        let mut world=world();world.time=SimTime(7*1440);
        let boss=world.content.floors[0].boss.unwrap();let ask=world.content.bosses[boss.index()].raid_min_level;
        for player in &mut world.players {player.body.level=1;}
        world.players[0].body.level=u8::try_from(ask).unwrap();
        world.players[5].life=Life::Dead {at:SimTime(1),event:EventId(0)};
        let outside=world.content.locations.iter().find(|place|!place.safe).unwrap().id;
        event(&mut world,"explore",vec![PlayerId(0),PlayerId(1)],7*1440-1,outside,0);
        event(&mut world,"treated",vec![PlayerId(2),PlayerId(3)],7*1440-1,outside,1);
        event(&mut world,"made",vec![PlayerId(4)],7*1440-1,outside,0);
        let census=census(&world,ask,Some(&[]),Some(0),false);
        assert_eq!(census["living"],5);assert_eq!(census["front"]["people"],json!([0]));
        assert_eq!(census["field"]["people"],json!([1]));
        assert_eq!(census["support"]["proven_people"],json!([2]));
        assert_eq!(census["support"]["status"],"unread");assert!(census["support"]["value_milli"].is_null());
        assert_eq!(census["sheltering"]["maximum_people"],json!([3,4]));
    }
    #[test]
    fn fitness_requires_health_strictly_above_eighty_and_no_serious_or_permanent_wound() {
        let mut world=world();let boss=world.content.floors[0].boss.unwrap();
        let ask=world.content.bosses[boss.index()].raid_min_level;
        for player in &mut world.players {player.body.level=u8::try_from(ask).unwrap();player.body.hp_max=100;player.body.hp=100;player.nerve.stress=0;}
        world.players[0].body.hp=80;world.players[1].body.hp=81;
        world.players[2].fighting.injuries.push(a2_sim::bridge::Wounding::fresh(0,None,2,false,false,SimTime(0),None));
        world.players[3].fighting.injuries.push(a2_sim::bridge::Wounding::fresh(0,None,1,true,false,SimTime(0),None));
        world.players[4].weapon=None;world.players[5].nerve.stress=u16::MAX;
        let front=front(&world,boss);
        assert_eq!(front["qualifiers"],json!([0,1,2,3,4,5]));assert_eq!(front["fit"]["people"],json!([1]));
        assert_eq!(front["fit"]["denominator"],6);
    }
    #[test]
    fn missing_trace_never_turns_retained_encounters_into_complete_participation() {
        let mut world=world();world.time=SimTime(7*1440);
        let census=census(&world,8,None,None,false);
        assert_eq!(census["field"]["status"],"unread");assert!(census["field"]["value_milli"].is_null());
        assert_eq!(fought(&world,SimTime(3*1440),None,None)["status"],"unread");
        assert_eq!(fought(&world,SimTime(3*1440),Some(&[]),Some(100))["status"],"unread");
    }
    #[test]
    fn a_zero_living_denominator_is_unread() {
        let mut world=world();world.time=SimTime(7*1440);
        for player in &mut world.players {player.life=Life::Dead {at:SimTime(1),event:EventId(0)};}
        let result=fought(&world,world.time,Some(&[]),Some(0));
        assert_eq!(result["denominator"],0);assert!(result["value_milli"].is_null());assert_eq!(result["status"],"unread");
    }
    #[test]
    fn the_day_front_uses_a_fixed_level_even_after_the_first_boss_falls() {
        let mut world=world();world.time=SimTime(7*DAY);
        let first=world.content.floors[0].boss.unwrap();world.bosses[first.index()].fallen=Some((SimTime(6*DAY),PlayerId(0)));
        for player in &mut world.players {player.body.level=1;}world.players[0].body.level=8;
        assert_eq!(census(&world,8,Some(&[]),Some(0),false)["front"]["people"],json!([0]));
    }
    #[test]
    fn an_even_median_keeps_the_half_level_in_its_reading() {
        let value=median_reading(&[3,6]);assert_eq!(value["value_milli"],4500);
        assert!(median_reading(&[])["value_milli"].is_null());
    }
    fn episode(player:u32,action:a2_protocol::Action,start:u32,end:u32)->TuningEvent {
        TuningEvent::Episode {player:PlayerId(player),episode:EpisodeId(0),action,location:LocationId(0),start:SimTime(start),observed_from:SimTime(start),end:SimTime(end),planned_end:SimTime(end),end_reason:a2_sim::tuning_trace::EpisodeEnd::Completed,xp:Some(0),col:Some(0)}
    }
    #[test]
    fn main_work_counts_largest_weekly_labor_and_clips_the_window() {
        let mut world=world();world.time=SimTime(14*DAY);
        let trace=vec![episode(0,a2_protocol::Action::Fish {water:WaterId(0),hours:1},6*DAY,7*DAY+30),episode(0,a2_protocol::Action::Hunt {hours:1},7*DAY+30,7*DAY+60),episode(1,a2_protocol::Action::Fish {water:WaterId(0),hours:1},7*DAY+60,7*DAY+120)];
        let value=main_work(&world,Some(&trace),Some(0));
        let fish=world.content.runtime.skill(a2_content::runtime::SkillName::Fishing).unwrap();let combat=world.content.runtime.skill(a2_content::runtime::SkillName::Combat).unwrap();
        assert_eq!(value["by_skill"][fish.index().to_string()]["numerator"],if fish<combat {2}else{1});
        assert_eq!(value["maximum_target_trade"]["denominator"],6);
        assert_eq!(main_work(&world,None,None)["status"],"unread");
    }
    #[test]
    fn cooking_is_a_trade_only_for_what_others_ate_and_a_counters_hours_are_its_keepers_craft() {
        use a2_content::runtime::SkillName;
        use a2_sim::tuning_trace::EatenFrom;
        let mut world=world();world.time=SimTime(14*DAY);
        let skill=|name|world.content.runtime.skill(name).unwrap();
        let (cooking,mixing,stalking)=(skill(SkillName::Cooking),skill(SkillName::Mixing),skill(SkillName::Stalking));
        let recipe=world.content.recipes.iter().find(|recipe|recipe.craft==cooking&&matches!(recipe.makes,a2_content::Made::Item(kind) if world.content.cooked_dish(kind))).unwrap();
        let id=recipe.id;let a2_content::Made::Item(dish)=recipe.makes else {unreachable!()};
        let make=a2_protocol::Action::Make {recipe:id,item:None,patient:None,commission:None};
        let at=world.players[0].body.location;
        event(&mut world,"counter-opened",vec![PlayerId(2)],13*DAY,at,a2_protocol::CounterKind::Bar as i32);
        let eaten=|time:u32,player:u32,by:u32|TuningEvent::Eaten {time:SimTime(time),player:PlayerId(player),location:at,item:dish,grade:2,qty:1,from:EatenFrom::Cooked {by:PlayerId(by),traded:false}};
        let trace=vec![
            // Two hours at the pot, and three of the four servings eaten by others: ninety minutes of trade.
            episode(0,make.clone(),13*DAY,13*DAY+120),
            eaten(13*DAY+130,0,0),eaten(13*DAY+131,1,0),eaten(13*DAY+132,3,0),eaten(13*DAY+133,4,0),
            // Two hours cooking a supper eaten alone: provisioning, and no main work at all.
            episode(1,make,13*DAY,13*DAY+120),eaten(13*DAY+140,1,1),
            // An hour kept at the bar they opened: the mixer's trade.
            episode(2,a2_protocol::Action::KeepCounter {hours:1},13*DAY+60,13*DAY+120),
            // An hour stalking game: a gathering trade.
            episode(3,a2_protocol::Action::Stalk {hours:1},13*DAY,13*DAY+60),
        ];
        let value=main_work(&world,Some(&trace),Some(0));
        let people=|skill:SkillId|value["by_skill"][skill.index().to_string()]["people"].clone();
        assert_eq!(people(cooking),json!([0]),"only the cook whose servings others ate works at cooking");
        assert_eq!((people(mixing),people(stalking)),(json!([2]),json!([3])));
        assert_eq!(value["cooking"],json!({"minutes_cooked":240,"minutes_counted_as_cooking_for_others":90}));
        assert_eq!((value["all_target_trades"]["numerator"].clone(),value["maximum_target_trade"]["numerator"].clone()),(json!(3),json!(1)));
    }
    fn passive_initial(world:&World)->Vec<TuningEvent> {
        world.players.iter().flat_map(|player|[
            TuningEvent::WaitingState {time:SimTime(0),player:player.id,episode:None,waiting:false,any_bindable_step:false},
            TuningEvent::SleepingState {time:SimTime(0),player:player.id,sleeping:false},
        ]).collect()
    }
    #[test]
    fn exhaustive_support_capture_places_every_person_once() {
        let mut world=world();world.time=SimTime(7*DAY);
        for player in &mut world.players {player.body.level=1;}world.players[0].body.level=8;
        let outside=world.content.locations.iter().find(|place|!place.safe).unwrap().id;
        event(&mut world,"explore",vec![PlayerId(1)],7*DAY-1,outside,0);
        let mut trace=passive_initial(&world);
        trace.push(TuningEvent::SupportUsed {time:SimTime(7*DAY-1),provider:PlayerId(2),recipient:PlayerId(3),source_event:None,provider_action_at:SimTime(6*DAY),kind:a2_sim::tuning_trace::SupportKind::Told});
        trace.push(TuningEvent::SupportUsed {time:SimTime(7*DAY-1),provider:PlayerId(4),recipient:PlayerId(3),source_event:None,provider_action_at:SimTime(3*DAY),kind:a2_sim::tuning_trace::SupportKind::Made});
        let value=census(&world,8,Some(&trace),Some(0),true);
        assert_eq!(value["support"]["status"],"measured");assert_eq!(value["support"]["numerator"],1);
        assert_eq!(value["sheltering"]["numerator"],3);assert_eq!(value["sheltering"]["denominator"],6);
        let total=["front","field","support","sheltering"].iter().map(|key|value[*key]["numerator"].as_u64().unwrap()).sum::<u64>();assert_eq!(total,6);
    }
    #[test]
    fn waiting_excludes_rest_and_bindable_waits_from_the_numerator() {
        let mut world=world();world.time=SimTime(100);let mut trace=passive_initial(&world);
        trace.extend([
            TuningEvent::WaitingState {time:SimTime(10),player:PlayerId(0),episode:Some(EpisodeId(0)),waiting:true,any_bindable_step:false},
            TuningEvent::WaitingState {time:SimTime(20),player:PlayerId(1),episode:Some(EpisodeId(1)),waiting:true,any_bindable_step:true},
            TuningEvent::SleepingState {time:SimTime(40),player:PlayerId(0),sleeping:true},
            TuningEvent::SleepingState {time:SimTime(70),player:PlayerId(0),sleeping:false},
        ]);
        let value=waiting_hours(&world,Some(&trace),Some(0),true);assert_eq!(value["numerator"],60);assert_eq!(value["denominator"],570);
        assert_eq!(waiting_hours(&world,Some(&[]),Some(0),true)["status"],"unread");
    }
    #[test]
    fn sleep_location_uses_completed_sleep_instead_of_current_location() {
        let mut world=world();world.time=SimTime(7*DAY);let mut trace=passive_initial(&world);
        let town=world.content.locations.iter().find(|place|place.name=="Town of Beginnings").unwrap().id;
        let outside=world.content.locations.iter().find(|place|!place.safe).unwrap().id;
        world.players[0].body.location=outside;
        trace.push(TuningEvent::Slept {time:SimTime(7*DAY-1),player:PlayerId(0),location:town,bed:true});
        assert_eq!(sleep_places(&world,Some(&trace),Some(0),true)["town"]["numerator"],1);
        assert_eq!(sleep_places(&world,Some(&[]),Some(0),true)["status"],"unread");
    }
    #[test]
    fn early_completion_reads_a_qualification_prefix_without_crediting_future_gains() {
        let mut previous=world();previous.time=SimTime(DAY);
        previous.players[0].body.level=13;previous.players[1].body.level=8;previous.players[2].body.level=8;
        let mut final_world=previous.clone();final_world.time=SimTime(3*DAY);
        assert_eq!(followup_end(&final_world,6*DAY),None);
        final_world.ended=Some(a2_sim::state::EndReason::FloorCleared {boss:BossId(0)});
        assert_eq!(followup_end(&final_world,6*DAY),Some(3*DAY));
        final_world.players[1].life=Life::Dead {at:SimTime(3*DAY),event:EventId(0)};
        let trace=[
            TuningEvent::XpGain {time:SimTime(2*DAY),player:PlayerId(1),location:LocationId(0),xp:1,level_before:8,level_after:13},
            TuningEvent::XpGain {time:SimTime(4*DAY),player:PlayerId(2),location:LocationId(0),xp:1,level_before:8,level_after:13},
        ];
        let survivors=[PlayerId(0),PlayerId(1),PlayerId(2)];
        let prefix=qualified_survivors(&previous,&survivors,3*DAY,&trace,13);
        assert_eq!(prefix["people"],json!([0,1]));assert_eq!(prefix["denominator"],3);
        assert_eq!(qualified_survivors(&previous,&survivors,6*DAY,&trace,13)["people"],json!([0,1,2]));
    }
    #[test]
    fn a_poisoning_by_mistake_is_one_the_living_did_not_know_of_and_choices_are_counted_apart() {
        let mut world=world();world.time=SimTime(14*DAY);
        world.players[5].life=Life::Dead {at:SimTime(13*DAY),event:EventId(0)};
        let item=world.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Ingredient).unwrap().id;
        let harmed=|time:u32,player:u32,cause:HarmCause,knew:bool|TuningEvent::Harmed {time:SimTime(time),player:PlayerId(player),item,cause,knew};
        let events=vec![
            harmed(2*DAY,0,HarmCause::Double,false),
            harmed(10*DAY,0,HarmCause::Double,false),
            harmed(10*DAY,1,HarmCause::Double,true),
            harmed(11*DAY,2,HarmCause::Slip,false),
            harmed(12*DAY,3,HarmCause::Raw,true),
            harmed(12*DAY,5,HarmCause::Double,false),
        ];
        let value=poison(&world,Some(&events),Some(0));
        assert_eq!((value["numerator"].clone(),value["denominator"].clone()),(json!(2),json!(5)),"the unknowing double and the slip, among the living");
        assert_eq!(value["week"]["doubles_eaten"],3);assert_eq!(value["week"]["doubles_eaten_knowing"],1);
        assert_eq!(value["week"]["living_people_harmed_any_way"],4);
        assert_eq!(value["who"]["people_harmed_twice_by_the_same_double_in_the_capture"],1);
        assert_eq!(value["run"]["harms_by_week_of_the_whole_capture"],json!({"0":1,"1":3}),"mistakes only");
        assert_eq!(poison(&world,Some(&events),Some(8*DAY))["status"],"unread");
    }
    #[test]
    #[ignore="requires explicit saved-run paths in A2_MARKER_RUNS"]
    fn saved_run_cohorts_are_read_without_advancing() {
        for root in std::env::var("A2_MARKER_RUNS").expect("A2_MARKER_RUNS").split(':') {
            let saved=storage::load(std::path::Path::new(root)).unwrap();
            let world=storage::saved_day(&saved,7).unwrap();
            let never_outside=world.players.iter().filter(|player|player.is_alive()&&!player.map.places().any(|place|outside(&world,place))).map(|player|player.id.0).collect::<Vec<_>>();
            let boss_fighters=world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="boss-attempt").flat_map(|event|event.actors.iter().copied()).collect::<BTreeSet<_>>();
            let qualifiers=world.players.iter().filter(|player|player.is_alive()&&player.body.level>=8&&!boss_fighters.contains(&player.id)).map(|player|player.id.0).collect::<Vec<_>>();
            println!("{}",json!({"seed":saved.meta.seed,"living":world.players.iter().filter(|player|player.is_alive()).count(),"never_outside_count":never_outside.len(),"never_outside_first3":never_outside.iter().take(3).collect::<Vec<_>>(),"level8_no_boss_count":qualifiers.len(),"level8_no_boss_first3":qualifiers.iter().take(3).collect::<Vec<_>>(),"definition":"boss-attempt chronicles retain every raider for every actual boss fight"}));
        }
    }
}
