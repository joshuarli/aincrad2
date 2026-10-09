//! Physical delivery and observed benefits, with provenance kept separate from totals.
use super::*;
use a2_base::ids::{ItemKindId,LotId};
use a2_content::{ItemKind,ToolKind};
use a2_sim::ledger::{Loss,Source};
use a2_sim::tuning_trace::TuningEvent;
use serde_json::{Value,json};

fn total(values:impl IntoIterator<Item=u64>)->Result<u64> {
    values.into_iter().try_fold(0u64,|sum,value|sum.checked_add(value).ok_or_else(||"subsystem counter overflow".into()))
}

// Ordered unsigned subtraction keeps both lifetime ledgers intact; a negative
// difference may use the extra magnitude represented by the signed minimum.
fn vendor_margin(earned:u64,cost:u64)->Result<i64> {
    if earned>=cost {Ok(i64::try_from(earned-cost)?)}
    else {
        let magnitude=cost-earned;
        if magnitude==i64::MIN.unsigned_abs() {Ok(i64::MIN)}
        else {Ok(-i64::try_from(magnitude)?)}
    }
}

// A signed lifetime vendor margin can fit its hourly reading after scaling
// by minute and permille units requires a wider temporary product.
fn per_hour(numerator:i64,minutes:u64,unit:&str)->Result<Value> {
    let denominator=i64::try_from(minutes)?;
    let value=(denominator>0).then(||i64::try_from((i128::from(numerator)*i128::from(60000)).div_euclid(i128::from(denominator))).expect("hourly vendor margin fits"));
    Ok(json!({"numerator":numerator,"work_minutes":minutes,"value_milli":value,"unit":unit,
        "unavailable":if denominator==0 {Some("zero denominator")} else {None}}))
}

fn flows(world:&World,kinds:&BTreeSet<ItemKindId>)->Result<Value> {
    let source_count=|source|total(kinds.iter().map(|kind|world.ledger.items[kind.index()].sources[source as usize]));
    let loss_count=|loss|total(kinds.iter().map(|kind|world.ledger.items[kind.index()].losses[loss as usize]));
    let sources: BTreeMap<_,_>=Source::ALL.iter().map(|source|Ok((source.name(),source_count(*source)?))).collect::<Result<_>>()?;
    let losses: BTreeMap<_,_>=Loss::ALL.iter().map(|loss|Ok((loss.name(),loss_count(*loss)?))).collect::<Result<_>>()?;
    let holdings=world.ledger_holdings();
    Ok(json!({"sources":sources,"losses":losses,"held_at_horizon":total(kinds.iter().map(|kind|holdings.items[kind.index()]))?,
        "vendor_col_spent":total(kinds.iter().map(|kind|world.ledger.items[kind.index()].col_spent))?,
        "vendor_col_earned":total(kinds.iter().map(|kind|world.ledger.items[kind.index()].col_earned))?}))
}

fn fish_ancestor(world:&World,lot:LotId,fish:&BTreeSet<ItemKindId>)->Result<Option<LotId>> {
    let mut current=Some(lot);let mut seen=Vec::new();
    while let Some(id)=current {
        if seen.contains(&id) {return Err("cyclic lot ancestry in subsystem report".into());}seen.push(id);
        let lot=world.lots.get(id.index()).ok_or("missing lot in subsystem report")?;
        if fish.contains(&lot.kind) {return Ok(Some(id));}
        current=lot.of;
    }
    Ok(None)
}

fn provenance(world:&World,fish:&BTreeSet<ItemKindId>,dishes:&BTreeSet<ItemKindId>)->Result<Value> {
    let mut meal_lots=Vec::new();let mut uses=Vec::new();let mut transfers=Vec::new();
    let mut tracked_fish=0u64;let mut made_servings=0u64;let mut eaten_servings=0u64;
    for (index,lot) in world.lots.iter().enumerate() {
        if fish.contains(&lot.kind) {tracked_fish=tracked_fish.checked_add(u64::from(lot.count)).ok_or("tracked fish overflow")?;}
        if dishes.contains(&lot.kind)&&let Some(ancestor)=fish_ancestor(world,LotId(u32::try_from(index)?),fish)? {
            made_servings=made_servings.checked_add(u64::from(lot.count)).ok_or("tracked meals overflow")?;
            let made=&world.chronicle[lot.origin.index()];
            meal_lots.push(json!({"lot":index,"kind":lot.kind.0,"fish_ancestor_lot":ancestor.0,"servings":lot.count,
                "maker":made.actors.first().map(|actor|actor.0),"made_event":lot.origin.0,"minute":made.time.0}));
        }
    }
    for event in &world.chronicle {
        let kind=world.content.chronicle_kinds[event.kind.index()].name.as_str();
        if !matches!(kind,"lot-used"|"lot-passed") {continue;}
        let (id,qty)=a2_sim::life::lots::lot_of_value(event.value);
        let lot=world.lots.get(id.index()).ok_or("chronicle refers to missing lot")?;
        let Some(ancestor)=fish_ancestor(world,id,fish)? else {continue;};
        let row=json!({"event":event.id.0,"minute":event.time.0,"lot":id.0,"fish_ancestor_lot":ancestor.0,"quantity":qty,
            "actors":event.actors.iter().map(|actor|actor.0).collect::<Vec<_>>()});
        if kind=="lot-passed" {transfers.push(row);}
        else if dishes.contains(&lot.kind) {
            eaten_servings=eaten_servings.checked_add(u64::from(qty)).ok_or("tracked meal consumption overflow")?;uses.push(row);
        }
    }
    Ok(json!({"coverage":"noteworthy lots only; ordinary catches and meals and lost lot tracking remain unattributed; ancestry follows the main ingredient only",
        "followed_fish_units":tracked_fish,"fish_ancestry_meal_servings_made":made_servings,"fish_ancestry_meal_servings_eaten":eaten_servings,
        "made_meal_lots":meal_lots,"consumption_evidence":uses,"transfer_evidence":transfers,
        "counting":"fish recipe inputs and meal servings are different physical units; never added together; transfers are not consumption"}))
}

pub(super) fn labor(world:&World,events:Option<&[TuningEvent]>)->Result<Value> {
    let Some(events)=events else {return Ok(json!({"available":false,"reason":"run has no passive tuning capture",
        "recoverable":"completed fishing hours and foraging minutes remain in the saved world"}));};
    let mut closed=hashbrown::HashSet::new();let mut rows=Vec::new();
    for event in events {
        if let TuningEvent::Episode {player,episode,action,observed_from,end,end_reason,..}=event {
            if !closed.insert((*player,*episode)) {return Err("duplicate captured actor episode".into());}
            let minutes=end.0.checked_sub(observed_from.0).ok_or("captured episode ends before observed start")?;
            rows.push((*player,action,minutes,Some(*end_reason)));
        }
    }
    for event in events {
        if let TuningEvent::EpisodeStarted {player,episode,action,observed_from,planned_end,..}=event {
            if !closed.contains(&(*player,*episode)) {
                let minutes=world.time.0.min(planned_end.0).checked_sub(observed_from.0).ok_or("open captured episode begins after horizon")?;
                rows.push((*player,action,minutes,None));
            }
        }
    }
    let mut by_activity=BTreeMap::<String,u64>::new();let mut by_player=BTreeMap::<u32,BTreeMap<String,u64>>::new();
    let mut episode_counts=BTreeMap::<String,u64>::new();
    for (player,action,minutes,_) in &rows {
        let name=match action {
            a2_protocol::Action::Fish {..}=>"fishing",a2_protocol::Action::Forage {..}=>"foraging",a2_protocol::Action::Garden {..}=>"gardening",
            a2_protocol::Action::Treat {..}=>"care",a2_protocol::Action::CareForSpouse=>"spouse-care",
            a2_protocol::Action::Relationship {..}=>"relationship",a2_protocol::Action::Travel {..}=>"travel",
            a2_protocol::Action::KeepCounter {..}=>"keeping-a-counter",
            a2_protocol::Action::Make {recipe,..}=>{
                let recipe=world.content.recipes.get(recipe.index()).ok_or("captured recipe absent from pack")?;
                if matches!(recipe.makes,a2_content::Made::Item(kind) if world.content.items[kind.index()].kind==ItemKind::Food) {"cooking"} else {"other-crafting"}
            },_=>"other",
        }.to_owned();
        let accumulated=by_activity.entry(name.clone()).or_default();*accumulated=accumulated.checked_add(u64::from(*minutes)).ok_or("labor minutes overflow")?;
        let accumulated=by_player.entry(player.0).or_default().entry(name.clone()).or_default();*accumulated=accumulated.checked_add(u64::from(*minutes)).ok_or("actor labor minutes overflow")?;
        let count=episode_counts.entry(name).or_default();*count=count.checked_add(1).ok_or("episode count overflow")?;
    }
    Ok(json!({"available":true,"work_minutes_by_activity":by_activity,"work_minutes_by_player":by_player,"episode_counts":episode_counts,
        "open_episodes":rows.iter().filter(|row|row.3.is_none()).count(),
        "censored_episodes":rows.iter().filter(|row|row.3==Some(a2_sim::tuning_trace::EpisodeEnd::Censored)).count(),
        "interrupted_episodes":rows.iter().filter(|row|row.3==Some(a2_sim::tuning_trace::EpisodeEnd::Interrupted)).count(),
        "coverage":"actual observed actor time, including interrupted and current episodes; travel cannot be attributed to one subsystem; instantaneous care adds no invented duration"}))
}

fn benefits(world:&World,events:Option<&[TuningEvent]>,fish:&BTreeSet<ItemKindId>)->Result<Value> {
    let Some(events)=events else {return Ok(json!({"available":false,"reason":"actual consumption deltas were not captured"}));};
    let mut rows=BTreeMap::<u16,(u64,i64,i64,i64,BTreeMap<u16,(u64,u64)>)>::new();
    let mut attributed=Vec::new();let mut condition_changes=BTreeMap::<(u16,u16),(u64,u64,u64)>::new();
    for event in events {
        if let TuningEvent::Consumed {time,player,item,grade,hp_change,fatigue_change,stress_change,conditions,lots,conditions_before,conditions_after}=event {
            if item.index()>=world.content.items.len() {return Err("consumed kind absent from saved pack".into());}
            let row=rows.entry(item.0).or_default();
            row.0=row.0.checked_add(1).ok_or("consumption count overflow")?;
            row.1=row.1.checked_add(*hp_change).ok_or("HP benefit overflow")?;
            row.2=row.2.checked_add(i64::from(*fatigue_change)).ok_or("fatigue benefit overflow")?;
            row.3=row.3.checked_add(i64::from(*stress_change)).ok_or("stress benefit overflow")?;
            for (condition,grade) in conditions {
                if condition.index()>=world.content.conditions.len() {return Err("delivered condition absent from saved pack".into());}
                let held=row.4.entry(condition.0).or_default();
                held.0=held.0.checked_add(1).ok_or("condition application overflow")?;
                held.1=held.1.checked_add(u64::from(*grade)).ok_or("condition grade overflow")?;
            }
            let detail=json!({"minute":time.0,"recipient":player.0,"kind":item.0,"grade":grade,"hp_change":hp_change,
                "fatigue_change":fatigue_change,"stress_change":stress_change,"condition_applications":conditions,
                "conditions_before":conditions_before,"conditions_after":conditions_after});
            for (lot,qty) in lots {
                if let Some(ancestor)=fish_ancestor(world,*lot,fish)? {
                    attributed.push(json!({"consumption":detail,"lot":lot.0,"quantity":qty,"fish_ancestor_lot":ancestor.0,
                        "classification":if fish.contains(item) {"raw fish"} else {"product with followed fish main ingredient"}}));
                }
            }
            for (condition,grade,until) in conditions_after {
                let prior=conditions_before.iter().find(|(known,_,_)|known==condition);
                if prior!=Some(&(*condition,*grade,*until)) {
                    let row=condition_changes.entry((item.0,condition.0)).or_default();
                    row.0=row.0.checked_add(1).ok_or("condition change overflow")?;
                    let added=until.0.saturating_sub(prior.map_or(time.0,|(_,_,until)|until.0.max(time.0)));
                    row.1=row.1.checked_add(u64::from(added)).ok_or("condition extension overflow")?;
                }
            }
            for (condition,_,_) in conditions_before {
                if !conditions_after.iter().any(|(known,_,_)|known==condition) {
                    let row=condition_changes.entry((item.0,condition.0)).or_default();
                    row.2=row.2.checked_add(1).ok_or("condition removal overflow")?;
                }
            }
        }
    }
    let by_kind:Vec<_>=rows.into_iter().map(|(kind,(count,hp,fatigue,stress,conditions))|json!({"kind":kind,"name":world.content.items[usize::from(kind)].name,
        "consumptions":count,"raw_fish":fish.contains(&ItemKindId(kind)),"hp_change":hp,"fatigue_change":fatigue,"stress_change":stress,
        "condition_applications":conditions.into_iter().map(|(condition,(count,grades))|json!({"condition":condition,"name":world.content.conditions[usize::from(condition)].name,
            "applications":count,"applied_grade_sum":grades})).collect::<Vec<_>>()})).collect();
    let condition_changes:Vec<_>=condition_changes.into_iter().map(|((item,condition),(changes,minutes,removals))|json!({"kind":item,"condition":condition,
        "changes":changes,"added_expiry_minutes":minutes,"removals":removals})).collect();
    Ok(json!({"available":true,"by_kind":by_kind,"fish_provenance_benefit_evidence":attributed,"condition_changes":condition_changes,
        "semantics":"actual immediate signed state changes; negative fatigue/stress is relief; condition applications report nutrition and savour actually applied; added expiry minutes subtract unexpired prior coverage and do not weight condition grade; no potential stat gain is fabricated",
        "provenance_counting":"attributed rows identify the same consumption and must not be added to by_kind totals",
        "unavailable":["effects on later activity, combat and recovery","benefits of ordinary meals attributed to fish inputs"]}))
}

pub(super) fn report(world:&World,events:Option<&[TuningEvent]>)->Result<Value> {
    if world.content.items.len()!=world.ledger.items.len() {return Err("subsystem ledger item cardinality differs from saved pack".into());}
    let fish:BTreeSet<_>=world.content.fish.iter().map(|fish|fish.item).chain(world.content.waters.iter().flat_map(|water|water.catches.iter().map(|catch|catch.fish))).collect();
    let dishes:BTreeSet<_>=world.content.dishes.iter().map(|dish|dish.item).collect();
    let requires_fish=|recipe:&a2_content::RecipeDef|recipe.ingredients.iter().any(|(need,qty)|*qty>0&&match need {
        a2_content::IngredientNeed::Item(kind)=>fish.contains(kind),
        a2_content::IngredientNeed::AnyOf(group)=>{
            let candidates:Vec<_>=world.content.items.iter().filter(|item|world.content.food_group(item.id)==Some(*group)).collect();
            !candidates.is_empty()&&candidates.iter().all(|item|fish.contains(&item.id))
        },
    });
    let fish_meal_kinds:BTreeSet<_>=dishes.iter().filter(|kind|{
        let recipes:Vec<_>=world.content.recipes.iter().filter(|recipe|recipe.makes==a2_content::Made::Item(**kind)).collect();
        !recipes.is_empty()&&recipes.iter().all(|recipe|requires_fish(recipe))
    }).copied().collect();
    let fish_meal_servings_made=total(fish_meal_kinds.iter().map(|kind|world.ledger.items[kind.index()].sources[Source::Made as usize]))?;
    let rods:BTreeSet<_>=world.content.tools.iter().filter(|tool|tool.kind==ToolKind::Rod).map(|tool|tool.item).collect();
    let bait:BTreeSet<_>=world.content.waters.iter().flat_map(|water|water.catches.iter().filter_map(|catch|catch.bait)).filter(|kind|!fish.contains(kind)&&!rods.contains(kind)).collect();
    let fish_flow=flows(world,&fish)?;let meal_flow=flows(world,&dishes)?;
    let fish_spent=total(fish.iter().map(|kind|world.ledger.items[kind.index()].col_spent))?;
    let rod_spent=total(rods.iter().map(|kind|world.ledger.items[kind.index()].col_spent))?;
    let bait_spent=total(bait.iter().map(|kind|world.ledger.items[kind.index()].col_spent))?;
    let earned=total(fish.iter().map(|kind|world.ledger.items[kind.index()].col_earned))?;
    let known_cost=total([fish_spent,rod_spent,bait_spent])?;
    let margin=vendor_margin(earned,known_cost)?;
    let observed_labor=labor(world,events)?;
    let fishing_minutes=if events.is_some() {observed_labor["work_minutes_by_activity"]["fishing"].as_u64().unwrap_or(0)}
        else {total(world.players.iter().map(|player|u64::from(player.larder.angling.hours)*60))?};
    let foraging_minutes=total(world.players.iter().map(|player|u64::from(player.medicine.tally.forage_minutes)))?;
    let meal_count=total(world.players.iter().map(|player|u64::from(player.larder.tally.meals)))?;
    let dressed_own=total(world.players.iter().flat_map(|player|player.medicine.tally.dressed_own).map(u64::from))?;
    let dressed_others=total(world.players.iter().flat_map(|player|player.medicine.tally.dressed_others).map(u64::from))?;
    let medicine=json!({"wounds_dressed_own":dressed_own,"wounds_dressed_others":dressed_others,
        "wounds_dressed_in_fights":total(world.players.iter().map(|player|u64::from(player.medicine.tally.fight_dressed)))?,
        "wounds_dressed_by_town":total(world.players.iter().map(|player|u64::from(player.medicine.tally.town_dressed)))?,
        "infections_cured_by_players":total(world.players.iter().map(|player|u64::from(player.medicine.tally.cured)))?,
        "staunch_counter":total(world.players.iter().map(|player|u64::from(player.medicine.tally.staunched)))?,
        "staunch_counter_semantics":"may count both a player medic and recipient; not unique bleedings stopped",
        "practice_fees_col":total(world.players.iter().map(|player|u64::from(player.medicine.tally.fees)))?,
        "foraging_minutes":foraging_minutes,"foraged_units":total(world.players.iter().map(|player|u64::from(player.medicine.tally.foraged)))?,
        "counting":"dressings count wounds actually dressed; fight dressings overlap own/others; these are not inferred healing or survival benefits"});
    let mut anomalies=Vec::new();
    let catches=total(world.players.iter().map(|player|u64::from(player.larder.angling.caught)))?;
    if fishing_minutes>0&&catches==0 {anomalies.push(json!({"class":"investigative","kind":"fishing time without a kept catch","work_minutes":fishing_minutes}));}
    if catches>0&&["eaten","recipe","sold"].iter().all(|loss|fish_flow["losses"][loss].as_u64()==Some(0)) {
        anomalies.push(json!({"class":"investigative","kind":"kept catches have no consumption, recipe use or vendor sale","kept_catches":catches,
            "held_at_horizon":fish_flow["held_at_horizon"],"other_losses":fish_flow["losses"]}));
    }
    if observed_labor["work_minutes_by_activity"]["cooking"].as_u64().is_some_and(|minutes|minutes>0)&&meal_flow["sources"]["made"]==0 {
        anomalies.push(json!({"class":"investigative","kind":"cooking time without delivered servings","work_minutes":observed_labor["work_minutes_by_activity"]["cooking"]}));
    }
    Ok(json!({"window":{"from_minute":0,"to_minute":world.time.0},"cohort":"all initial players, including casualties",
        "fishing":{"raw_fish_eaten":fish_flow["losses"]["eaten"],"fish_entered_recipes":fish_flow["losses"]["recipe"],
            "fish_sold_to_vendors":fish_flow["losses"]["sold"],"physical_flow":fish_flow,
            "fishing_work_minutes":fishing_minutes,"fishing_time_source":if events.is_some() {"captured actor time including interrupted/open episodes"} else {"completed practitioner-hours retained in angling counters"},
            "vendor_revenue_col":earned,"fish_purchases_col":fish_spent,"bait_purchases_col":bait_spent,"rod_capital_purchases_col":rod_spent,
            "known_vendor_margin_col":margin,"known_vendor_margin_per_work_hour":per_hour(margin,fishing_minutes,"known vendor margin col per fishing practitioner-hour")?,
            "cost_coverage":"all shop purchases of authored fish, catch-table bait and rods; rods charged in full, amortization unavailable; player trade payments, travel, services, downstream cooking and opportunity costs are unattributed",
            "income_coverage":"fish shop revenue includes fish bought or received by recipients; this aggregate margin is not individual angler net income"},
        "meals":{"servings_made":meal_flow["sources"]["made"],"servings_eaten":meal_flow["losses"]["eaten"],"actual_meals_tally":meal_count,
            "servings_made_with_required_fish_inputs":fish_meal_servings_made,
            "kinds_with_required_fish_inputs":fish_meal_kinds.iter().map(|kind|kind.0).collect::<Vec<_>>(),
            "fish_input_semantics":"made servings whose every authored recipe necessarily spends declared fish; catches, bought fish and transferred fish remain indistinguishable without followed ancestry",
            "physical_flow":meal_flow,"counting":"all authored dishes at every grade; actual consumption includes bought meals; production and consumption do not establish a causal link for ordinary meals"},
        "medicine":medicine,"provenance":provenance(world,&fish,&dishes)?,
        "benefits":benefits(world,events,&fish)?,"labor":observed_labor,"anomalies":anomalies,
        "anomaly_semantics":"investigation candidates, not proof of a glitch; failed/interrupted work and short observation windows can explain zero delivery",
        "unavailable":["full net income after all services, transfers and opportunity costs","fish-attributed ordinary meal consumption and downstream labor","condition effects on subsequent combat, activity, survival or recovery"]}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_sim::ledger::Flow;

    fn world()->World {
        let directory=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&directory).unwrap();
        content.population.count=2;content.population.cast=false;content.resolve_runtime().unwrap();
        World::new(&content,&a2_cardinal::battle::compile_battle(&directory).unwrap(),7)
    }

    #[test]
    fn cyclic_lot_ancestry_is_rejected() {
        let mut world=world();
        let kind=world.content.dishes[0].item;
        world.lots=vec![a2_sim::life::Lot {kind,grade:1,count:1,origin:EventId(0),of:Some(LotId(0))}];
        assert_eq!(fish_ancestor(&world,LotId(0),&BTreeSet::new()).unwrap_err().to_string(),"cyclic lot ancestry in subsystem report");
    }

    #[test]
    fn fish_totals_count_dispositions_once_and_exclude_other_food() {
        let mut world=world();
        let fish=world.content.fish[0].item;
        let dish=world.content.dishes.iter().find(|dish|!world.content.fish.iter().any(|fish|fish.item==dish.item)).unwrap().item;
        world.ledger.items[fish.index()]=Flow::default();
        world.ledger.items[fish.index()].losses[Loss::Eaten as usize]=2;
        world.ledger.items[fish.index()].losses[Loss::Recipe as usize]=3;
        world.ledger.items[fish.index()].losses[Loss::Sold as usize]=5;
        world.ledger.items[dish.index()].losses[Loss::Eaten as usize]=100;
        let report=self::report(&world,None).unwrap();
        assert_eq!(report["fishing"]["raw_fish_eaten"],2);
        assert_eq!(report["fishing"]["fish_entered_recipes"],3);
        assert_eq!(report["fishing"]["fish_sold_to_vendors"],5);
        assert_eq!(report["meals"]["servings_eaten"],100);
    }

    #[test]
    fn fishing_margin_includes_known_inputs_and_never_divides_by_zero() {
        let mut world=world();
        let fish=world.content.fish[0].item;
        let rod=world.content.tools.iter().find(|tool|tool.kind==ToolKind::Rod).unwrap().item;
        world.ledger.items[fish.index()].col_earned=80;
        world.ledger.items[fish.index()].col_spent=10;
        world.ledger.items[rod.index()].col_spent=30;
        let report=self::report(&world,None).unwrap();
        assert_eq!(report["fishing"]["known_vendor_margin_col"],40);
        assert!(report["fishing"]["known_vendor_margin_per_work_hour"]["value_milli"].is_null());
        assert_eq!(report["fishing"]["known_vendor_margin_per_work_hour"]["unavailable"],"zero denominator");
        world.players[0].larder.angling.hours=2;
        let report=self::report(&world,None).unwrap();
        assert_eq!(report["fishing"]["known_vendor_margin_per_work_hour"]["value_milli"],20000);
    }

    #[test]
    fn transferred_fish_meal_has_actual_consumption_benefit_evidence_without_inflating_totals() {
        let mut world=world();
        let fish=world.content.fish[0].item;let dish=world.content.dishes[0].item;
        let condition=world.content.fare.as_ref().unwrap().fed;
        world.chronicle.clear();
        let mut record=|name:&str,actors:Vec<PlayerId>,value:i32|{
            let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
            let kind=world.content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
            world.chronicle.push(a2_sim::ChronicleEvent {id,time:SimTime(60),kind,actors,location:world.content.population.start,
                reasons:Vec::new(),item:None,commitment:None,fact:None,value,second:None,expedition:None});id
        };
        let caught=record("rare-catch",vec![PlayerId(0)],i32::from(fish.0));
        record("lot-passed",vec![PlayerId(0),PlayerId(1)],a2_sim::life::lots::lot_value(LotId(0),1));
        let made=record("made",vec![PlayerId(1)],0);
        record("lot-passed",vec![PlayerId(1),PlayerId(0)],a2_sim::life::lots::lot_value(LotId(1),1));
        record("lot-used",vec![PlayerId(0)],a2_sim::life::lots::lot_value(LotId(1),1));
        world.lots=vec![a2_sim::life::Lot {kind:fish,grade:5,count:1,origin:caught,of:None},
            a2_sim::life::Lot {kind:dish,grade:5,count:3,origin:made,of:Some(LotId(0))}];
        world.ledger.items[dish.index()].sources[Source::Made as usize]=10;
        world.ledger.items[dish.index()].losses[Loss::Eaten as usize]=7;
        let events=[TuningEvent::Consumed {time:SimTime(90),player:PlayerId(0),item:dish,grade:5,hp_change:0,fatigue_change:0,stress_change:-4,
            conditions:vec![(condition,5)],lots:vec![(LotId(1),1)],conditions_before:vec![],conditions_after:vec![(condition,5,SimTime(690))]}];
        let report=report(&world,Some(&events)).unwrap();
        assert_eq!(report["meals"]["servings_made"],10);
        assert_eq!(report["meals"]["servings_eaten"],7);
        assert_eq!(report["provenance"]["fish_ancestry_meal_servings_made"],3);
        assert_eq!(report["provenance"]["fish_ancestry_meal_servings_eaten"],1);
        assert_eq!(report["provenance"]["transfer_evidence"].as_array().unwrap().len(),2);
        let benefit=&report["benefits"]["fish_provenance_benefit_evidence"][0];
        assert_eq!(benefit["consumption"]["recipient"],0);
        assert_eq!(benefit["consumption"]["stress_change"],-4);
        assert_eq!(benefit["fish_ancestor_lot"],0);
        assert_eq!(report["benefits"]["condition_changes"][0]["added_expiry_minutes"],600);
    }

    #[test]
    fn observed_fishing_labor_includes_interruption_and_open_time_once() {
        use a2_base::ids::EpisodeId;
        use a2_sim::tuning_trace::EpisodeEnd;
        let mut world=world();world.time=SimTime(90);
        let action=a2_protocol::Action::Fish {water:world.content.waters[0].id,hours:2};
        let location=world.content.population.start;
        let events=[
            TuningEvent::EpisodeStarted {player:PlayerId(0),episode:EpisodeId(0),action:action.clone(),location,start:SimTime(0),observed_from:SimTime(0),planned_end:SimTime(120)},
            TuningEvent::Episode {player:PlayerId(0),episode:EpisodeId(0),action:action.clone(),location,start:SimTime(0),observed_from:SimTime(0),end:SimTime(30),planned_end:SimTime(120),end_reason:EpisodeEnd::Interrupted,xp:Some(0),col:Some(0)},
            TuningEvent::EpisodeStarted {player:PlayerId(1),episode:EpisodeId(0),action,location,start:SimTime(60),observed_from:SimTime(60),planned_end:SimTime(180)},
        ];
        let report=report(&world,Some(&events)).unwrap();
        assert_eq!(report["fishing"]["fishing_work_minutes"],60);
        assert_eq!(report["labor"]["open_episodes"],1);
        assert_eq!(report["labor"]["work_minutes_by_player"]["0"]["fishing"],30);
        assert_eq!(report["labor"]["work_minutes_by_player"]["1"]["fishing"],30);
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn signed_vendor_margin_preserves_full_unsigned_ledgers() {
        let packs=crate::test_support::first_floor();
        let mut world=World::new(&packs.content,&packs.battle,7);
        for flow in &mut world.ledger.items {flow.col_spent=0;flow.col_earned=0;}
        let fish=world.content.fish[0].item;
        for (earned,cost,expected) in [(u64::MAX,u64::MAX,0),(u64::MAX,u64::MAX-1,1),(u64::MAX-1,u64::MAX,-1),(0,i64::MIN.unsigned_abs(),i64::MIN)] {
            world.ledger.items[fish.index()].col_earned=earned;world.ledger.items[fish.index()].col_spent=cost;
            assert_eq!(report(&world,None).unwrap()["fishing"]["known_vendor_margin_col"].as_i64(),Some(expected));
        }
        for (earned,cost) in [(i64::MIN.unsigned_abs(),0),(0,i64::MIN.unsigned_abs()+1)] {
            world.ledger.items[fish.index()].col_earned=earned;world.ledger.items[fish.index()].col_spent=cost;
            assert!(report(&world,None).is_err());
        }
    }
    #[test]
    fn hourly_margin_floors_wide_signed_products_exactly() {
        for amount in [i64::MIN,-60001,-1,0,1,60001,i64::MAX] {
            let row=per_hour(amount,60000,"col").unwrap();
            assert_eq!(row["value_milli"].as_i64(),Some(amount));
        }
        assert_eq!(per_hour(-1,60001,"col").unwrap()["value_milli"],-1);
    }

}
