//! Economy and trade observations over saved states and actual transaction receipts.
use a2_base::fixed::mul_div_wide;
use super::*;
use a2_base::{ids::*, Stock};
use a2_content::{runtime::SkillName, ItemKind};
use a2_protocol::{Good, Proposal};
use a2_sim::{ledger::{Loss, Source}, state::{Duty, OStatus, Player}};
use a2_sim::tuning_trace::TuningEvent;
use serde_json::{json, Value};

const ECONOMY: &str = "The economy";
const TRADES: &str = "Trades";
const ECONOMY_ROWS: [&str; 27] = [
    "Coin leaving the world in the week, against coin entering it",
    "Coin held by the richest tenth",
    "Coin lying in dead estates",
    "Payments between players, per living person per week",
    "Front carrying a weapon better than the one they started with",
    "Front wearing armour bought or made since the start",
    "Raiders' median weapon plus at the clear of that stage's floor",
    "Days from being able to afford the next upgrade to having it, median on the front",
    "Upgrades done by player smiths",
    "Made goods in use, sold or eaten within a week of making",
    "Fresh-meal share: dishes a person cooked for a sitting, of every serving of food eaten",
    "Fish caught that are eaten or cooked, not sold to a shop",
    "A full-time maker's median weekly net income against a hunter's",
    "The poorest tenth who slept in a bed and ate that day",
    "Field and front who leave a safe place carrying a potion",
    "A field day's median net earnings, against a day's bed and meals",
    "Days of field earnings to buy what the next boss's level wants (the next plus, armour, three potions)",
    "Median purse growth in the week",
    "Goods bought from players, of goods bought, by value",
    "Days a town had no potion or plain weapon on its shelves, or no meal to be had from any source",
    "Bulk prices against their authored start",
    "Spread of a material's price between towns",
    "Fresh meals cooked by someone other than the eater",
    "Meals served at counters (houses, stalls and bars), per living person per week",
    "Counters standing: houses, stalls and bars",
    "Drinks poured over a counter, of drinks drunk",
    "Col food takes out of the world (shop makings, cooking fees, stall pitches), of all col taken out",
];
const TRADE_ROWS: [&str; 10] = [
    "Living practitioners of each of the eight",
    "A practitioner's working hours spent working, not waiting for stuff or custom",
    "Fishing hours that caught nothing",
    "Made goods graded above plain",
    "Superb works in a world",
    "Made parts that went into another maker's work",
    "Repairs done by a player",
    "Makers who sold to or made for at least three different people that week",
    "Those who took up a trade and dropped it within a week",
    "Apprentices in training, graduations and masters with pupils, by craft",
];
const SKILLS: [SkillName; 8] = [SkillName::Smithing, SkillName::Tailoring, SkillName::Carpentry,
    SkillName::Cooking, SkillName::Mixing, SkillName::Fishing, SkillName::Foraging, SkillName::FirstAid];

fn missing(section: &str, marker: &str, day: u32, reason: &str) -> Value {
    json!({"section":section,"marker":marker,"day":day,"status":"unobserved",
        "numerator":null,"denominator":null,"value_milli":null,"reason":reason})
}
// Lifetime ledger totals keep their checked i64 report range; scaling a
// ratio may require a wider product before the signed floor.
fn fraction(section: &str, marker: &str, day: u32, numerator: i64, denominator: i64) -> Value {
    if denominator <= 0 {
        let mut row = missing(section, marker, day, "zero denominator");
        row["numerator"] = json!(numerator); row["denominator"] = json!(denominator); return row;
    }
    json!({"section":section,"marker":marker,"day":day,"status":"observed",
        "numerator":numerator,"denominator":denominator,
        "value_milli":mul_div_wide(numerator,1000,denominator)})
}
fn count(section: &str, marker: &str, day: u32, value: i64) -> Value {
    fraction(section, marker, day, value, 1)
}
/// Apprenticeship by craft: the share of the living in training now, and per craft the
/// terms opened and how they ended to the day, the masters with a graduate and those known
/// for their pupils, and how far the living who were ever apprenticed in a craft have come
/// against its other practitioners: the skill pace a term gives.
fn apprenticeships(world: &World, day: u32) -> Value {
    let living=world.players.iter().filter(|player|player.is_alive()).count();
    let mut row=fraction(TRADES,TRADE_ROWS[9],day,world.apprenticeships.len() as i64,living as i64);
    let median=|mut values:Vec<u16>|{values.sort_unstable();values.get(values.len()/2).copied()};
    let mut crafts=Vec::new();
    for skill in &world.content.skills {
        let of=|kind:&str|world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name==kind&&event.value==i32::from(skill.id.0)).collect::<Vec<_>>();
        let apprenticed:BTreeSet<PlayerId>=of("apprenticed").iter().filter_map(|event|event.actors.get(1).copied()).collect();
        if apprenticed.is_empty() {continue;}
        let masters:BTreeSet<PlayerId>=of("apprentice-graduated").iter().filter_map(|event|event.actors.first().copied()).collect();
        let (mut taught,mut others)=(Vec::new(),Vec::new());
        for player in world.players.iter().filter(|player|player.is_alive()&&player.slots.contains(&Some(skill.id))) {
            let held=player.proficiency.get(&skill.id).map_or(0,|held|held.get());
            if apprenticed.contains(&player.id) {taught.push(held);} else {others.push(held);}
        }
        crafts.push(json!({"craft":skill.name,"in_training":world.apprenticeships.iter().filter(|term|term.skill==skill.id).count(),"apprenticed":apprenticed.len(),
            "graduated":of("apprentice-graduated").len(),"left":of("apprentice-left").len(),"released":of("apprentice-released").len(),
            "masters_with_graduates":masters.len(),"masters_known_for_pupils":of("master-of-pupils").len(),
            "apprenticed_practitioners":taught.len(),"apprenticed_median_proficiency":median(taught),"other_practitioners_median_proficiency":median(others)}));
    }
    row["details"]=json!({"per_craft":crafts,"cohort":"open terms against the living; per craft, terms opened and ended to the day, and the median proficiency of the living with the craft slotted who were ever apprenticed in it against those who were not"});
    row
}
pub(super) fn has_skill(world: &World, player: &Player, skill: SkillId) -> bool {
    player.slots.contains(&Some(skill)) || player.mind.career.is_some_and(|career|world.content.careers[career.index()].slot==Some(skill))
}
fn power(world: &World, item: ItemId) -> i64 {
    let item = &world.items[item.index()]; let kind = &world.content.items[item.kind.index()];
    let attack=i64::from(kind.attack)+i64::from(kind.per_plus)*i64::from(item.plus);
    let quality=if item.grade==0 {1000} else {(1000+(i64::from(item.grade)-i64::from(a2_content::making::PLAIN))*i64::from(world.content.crafting.quality_per_grade)).max(1)};
    a2_base::fixed::mul_div(attack,quality,1000)
}
fn better_weapon(world: &World, initial: &World, player: &Player) -> bool {
    player.weapon.is_some_and(|item|world.items[item.index()].durability>0&&initial.players[player.id.index()].weapon.is_some_and(|old|power(world,item)>power(initial,old)))
}

fn poorest_day(world: &World, events: Option<&[TuningEvent]>, trace_from: Option<u32>, sleep_records: bool, day: u32) -> Value {
    let from=world.time.0.saturating_sub(a2_base::time::MINUTES_PER_DAY);
    if !sleep_records {return missing(ECONOMY,ECONOMY_ROWS[13],day,"legacy trace has no counted-night bed-choice records");}
    let Some(events)=events.filter(|_|trace_from.is_some_and(|start|start<=from)) else {
        return missing(ECONOMY,ECONOMY_ROWS[13],day,"passive sleep and consumption coverage does not include the complete final day");
    };
    let mut living:Vec<_>=world.players.iter().filter(|player|player.is_alive()).collect();
    living.sort_by_key(|player|(player.wallet,player.id));
    living.truncate(living.len().div_ceil(10));
    let mut beds=BTreeSet::new();let mut meals=BTreeSet::new();
    for event in events {
        match event {
            TuningEvent::Slept {time,player,bed:true,..} if time.0>from&&time.0<=world.time.0=>{beds.insert(*player);},
            TuningEvent::Consumed {time,player,item,..} if time.0>from&&time.0<=world.time.0&&world.content.items[item.index()].kind==ItemKind::Food=>{meals.insert(*player);},
            _=>{},
        }
    }
    let both=living.iter().filter(|player|beds.contains(&player.id)&&meals.contains(&player.id)).count();
    let mut row=fraction(ECONOMY,ECONOMY_ROWS[13],day,both as i64,living.len() as i64);
    row["details"]=json!({"from_minute":from,"through_minute":world.time.0,"cohort":"living poorest tenth by end-day wallet, ties ascending player ID","people":living.iter().map(|player|player.id.0).collect::<Vec<_>>(),"slept_in_bed":living.iter().filter(|player|beds.contains(&player.id)).count(),"ate_proper_meal":living.iter().filter(|player|meals.contains(&player.id)).count()});row
}

/// Fresh meals a person cooked, of every serving of food eaten in the seven days to the day,
/// from the passive capture of each serving at the moment it was eaten. Drinks are not food
/// servings. Food that keeps (whoever made it), raw ingredients, shop meals and epic
/// favourites are in the denominator and not the numerator; the capture follows a serving to
/// its cook through trades, so a meal eaten by someone other than its cook still counts.
fn fresh_meals(context: &super::balance_markers::Context<'_>, day: u32) -> Value {
    let end = day * a2_base::time::MINUTES_PER_DAY;
    let start = end.saturating_sub(7 * a2_base::time::MINUTES_PER_DAY);
    let Some(world) = context.day(day) else { return missing(ECONOMY, ECONOMY_ROWS[10], day, "requested day snapshot is unavailable"); };
    let Some(events) = context.events.filter(|_| super::meal_share::covers(context.trace_from_minute, start)) else {
        return missing(ECONOMY, ECONOMY_ROWS[10], day, "passive serving capture does not cover the seven-day window");
    };
    let tally = super::meal_share::window(world, events, start, end);
    let mut row = fraction(ECONOMY, ECONOMY_ROWS[10], day, i64::try_from(tally.fresh_meals()).expect("count fits"), i64::try_from(tally.food()).expect("count fits"));
    row["details"] = json!({"from_minute": start, "through_minute": end, "window": "trailing seven days", "servings": tally.json(),
        "meaning": "dishes a person cooked for a sitting (every one is eaten at its table) over every serving of food eaten; food that keeps, whoever made it, raw ingredients, shop meals and epic favourites are in the denominator only"});
    row
}

/// What the fed eat of other people's cooking, over the seven days to the day, from the same
/// capture as the fresh-meal share: fresh meals cooked by someone other than the eater (at a
/// counter, a host's table, a hall or a household's) of every fresh meal; meals sold at counters
/// per living person; the counters standing on the day; and drinks poured at a counter of every
/// drink drunk.
fn served(context: &super::balance_markers::Context<'_>, day: u32, rows: &mut [Value]) {
    let end = day * a2_base::time::MINUTES_PER_DAY;
    let start = end.saturating_sub(7 * a2_base::time::MINUTES_PER_DAY);
    let Some(world) = context.day(day) else { return; };
    let standing = world.players.iter().filter(|player| player.is_alive() && player.counter.is_some()).count() as i64;
    rows[24] = count(ECONOMY, ECONOMY_ROWS[24], day, standing);
    let Some(events) = context.events.filter(|_| super::meal_share::covers(context.trace_from_minute, start)) else {
        for index in [22, 23, 25] { rows[index] = missing(ECONOMY, ECONOMY_ROWS[index], day, "passive serving capture does not cover the seven-day window"); }
        return;
    };
    let tally = super::meal_share::window(world, events, start, end);
    let living = world.players.iter().filter(|player| player.is_alive()).count() as i64;
    rows[22] = fraction(ECONOMY, ECONOMY_ROWS[22], day, i64::try_from(tally.cooked_by_other()).expect("count fits"), i64::try_from(tally.fresh_meals()).expect("count fits"));
    rows[22]["details"] = json!({"from_minute": start, "through_minute": end, "people_fed_by_others": tally.people_fed_by_others(), "living": living, "servings": tally.json()});
    rows[23] = fraction(ECONOMY, ECONOMY_ROWS[23], day, i64::try_from(tally.served_meals()).expect("count fits"), living);
    let (poured, drunk) = tally.counter_drinks();
    rows[25] = fraction(ECONOMY, ECONOMY_ROWS[25], day, i64::try_from(poured).expect("count fits"), i64::try_from(drunk).expect("count fits"));
}

/// Successful obligations are persistent and ordered. Comparing their statuses at
/// both window boundaries counts actual transfers, including unfinished commissions.
fn payment_delta(now: &World, before: &World) -> (i64, i64) {
    let mut payments = 0; let mut goods_value = 0;
    for commitment in &now.standing.commitments {
        let prior = before.standing.commitments.get(commitment.id.index());
        for (index, obligation) in commitment.obligations.iter().enumerate() {
            if obligation.status != OStatus::Met || prior.as_ref().and_then(|old|old.obligations.get(index)).is_some_and(|old|old.status==OStatus::Met) { continue; }
            let amount = match &obligation.duty {
                Duty::Pay(amount) => i64::from(*amount),
                Duty::Give(bundle) => bundle.goods.iter().filter_map(|good|match good {Good::Col {amount}=>Some(i64::from(*amount)),_=>None}).sum(),
                _ => 0,
            };
            if amount == 0 { continue; }
            payments += 1;
            let physical = |goods: &[Good]|goods.iter().any(|good|!matches!(good,Good::Col {..}|Good::Fact {..}));
            let buys_goods = match &commitment.proposal {
                Proposal::Exchange {give,want,..} => physical(if obligation.who==commitment.created_by {&want.goods} else {&give.goods}),
                Proposal::Commission {recipe,..} => index==3 && !matches!(now.content.recipes[recipe.index()].makes,a2_content::Made::Tempering {..}),
                _ => false,
            };
            if buys_goods { goods_value += amount; }
        }
    }
    (payments, goods_value)
}

/// Col paid between people for food or ingredients by exchange: each payment obligation met
/// (since `before`, when given) on an exchange whose other side hands over food or ingredients.
pub(super) fn food_exchanges(now: &World, before: Option<&World>) -> i64 {
    let food = |goods: &[Good]| goods.iter().any(|good| match good {
        Good::Graded {kind,..} | Good::Items {kind,..} => matches!(now.content.items.get(kind.index()).map(|def|def.kind), Some(ItemKind::Food | ItemKind::Ingredient)),
        _ => false,
    });
    let mut col = 0;
    for commitment in &now.standing.commitments {
        let Proposal::Exchange {give,want,..} = &commitment.proposal else { continue; };
        let prior = before.and_then(|before|before.standing.commitments.get(commitment.id.index()));
        for (index, obligation) in commitment.obligations.iter().enumerate() {
            if obligation.status != OStatus::Met || prior.as_ref().and_then(|old|old.obligations.get(index)).is_some_and(|old|old.status==OStatus::Met) { continue; }
            let amount = match &obligation.duty {
                Duty::Pay(amount) => i64::from(*amount),
                Duty::Give(bundle) => bundle.goods.iter().filter_map(|good|match good {Good::Col {amount}=>Some(i64::from(*amount)),_=>None}).sum(),
                _ => 0,
            };
            if amount > 0 && food(if obligation.who==commitment.created_by {&want.goods} else {&give.goods}) { col += amount; }
        }
    }
    col
}

/// What the passive capture says food cost in col, within `window` (after its first minute, up
/// to and including its last) or over the whole capture: col paid out of the world in cooking
/// fees and in stalls' pitches, and col passed from diners to keepers for dishes and for drinks
/// at counters.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) struct FoodCol { pub kitchens: i64, pub pitches: i64, pub counter_dishes: i64, pub counter_drinks: i64 }
pub(super) fn food_col(world: &World, events: &[TuningEvent], window: Option<(u32, u32)>) -> FoodCol {
    use a2_sim::tuning_trace::FoodFee;
    let within = |time: &a2_base::SimTime| window.is_none_or(|(from, to)| time.0 > from && time.0 <= to);
    let mut col = FoodCol::default();
    for event in events {match event {
        TuningEvent::FoodFee {time,col:paid,fee,..} if within(time) => {
            let held = if *fee == FoodFee::Kitchen { &mut col.kitchens } else { &mut col.pitches }; *held += i64::from(*paid);
        },
        TuningEvent::Served {time,item,price,..} if within(time) => {
            let held = if world.content.items.get(item.index()).is_some_and(|def|def.kind==ItemKind::Drink) { &mut col.counter_drinks } else { &mut col.counter_dishes }; *held += i64::from(*price);
        },
        _ => {},
    }}
    col
}

/// Food in the money of the week: what it takes out of the world (makings and any dish bought
/// from shops, which the ledger counts as its food sink; station hours spent cooking; stalls'
/// pitches), of all col taken out, with what it passes between people beside it (dishes and
/// drinks paid for at counters, and food and ingredients sold by exchange) and the col in the
/// world at both ends of the week. A payment at a counter is a transfer and is not a sink.
fn food_money(context: &super::balance_markers::Context<'_>, world: &World, before: &World, delta: &a2_sim::ledger::LedgerDelta, day: u32) -> Result<Value> {
    use a2_sim::ledger::MoneySink;
    let Some(events) = context.events.filter(|_|super::meal_share::covers(context.trace_from_minute,before.time.0)) else {
        return Ok(missing(ECONOMY,ECONOMY_ROWS[26],day,"passive capture of cooking fees and counter payments does not cover the seven-day window"));
    };
    let sinks = i64::try_from(delta.money_sinks.iter().sum::<u64>())?;
    let shop = i64::try_from(delta.money_sinks[MoneySink::Food as usize])?;
    let col = food_col(world,events,Some((before.time.0,world.time.0)));
    let removed = shop+col.kitchens+col.pitches;
    let mut row = fraction(ECONOMY,ECONOMY_ROWS[26],day,removed,sinks);
    let exchanged = food_exchanges(world,Some(before));
    row["details"] = json!({"from_minute":before.time.0,"through_minute":world.time.0,
        "removed":{"shop_makings_and_food":shop,"cooking_fees":col.kitchens,"stall_pitches":col.pitches,"total":removed},
        "passed_between_people":{"dishes_at_counters":col.counter_dishes,"drinks_at_counters":col.counter_drinks,"food_and_ingredients_by_exchange":exchanged,"total":col.counter_dishes+col.counter_drinks+exchanged},
        "all_col_removed":sinks,"col_in_the_world":{"at_start":before.ledger_holdings().col,"at_end":world.ledger_holdings().col},
        "meaning":"col food takes out of the world, of all col taken out in the week; payments at counters and sales between people are transfers, shown beside it"});
    Ok(row)
}

fn weekly(context: &super::balance_markers::Context<'_>, world: &World, day: u32, rows: &mut [Value]) -> Result<()> {
    let span=7*a2_base::time::MINUTES_PER_DAY;
    let start=world.time.0.saturating_sub(span);
    let before=(start.is_multiple_of(a2_base::time::MINUTES_PER_DAY)).then(||context.day(start/a2_base::time::MINUTES_PER_DAY)).flatten();
    let Some(before) = before.filter(|before|before.time.0==start) else {
        for index in [0,3,17,18,26] { rows[index]=missing(ECONOMY,ECONOMY_ROWS[index],day,"exact snapshot at start of the seven-day window is unavailable"); }
        return Ok(());
    };
    let delta = world.ledger.delta(&before.ledger)?;
    rows[26]=food_money(context,world,before,&delta,day)?;
    let sources = i64::try_from(delta.money_sources.iter().sum::<u64>())?;
    let sinks = i64::try_from(delta.money_sinks.iter().sum::<u64>())?;
    rows[0]=fraction(ECONOMY,ECONOMY_ROWS[0],day,sinks,sources);
    rows[0]["details"]=json!({"from_minute":before.time.0,"through_minute":world.time.0,"sources":delta.money_sources,"sinks":delta.money_sinks,"arrival_wealth_is_outside_window":true});
    let (payments, player_goods)=payment_delta(world,before);
    let living=world.players.iter().filter(|player|player.is_alive()).count() as i64;
    let elapsed=i64::from(world.time.0-before.time.0);
    rows[3]=if elapsed==i64::from(span) {fraction(ECONOMY,ECONOMY_ROWS[3],day,payments,living)}
        else {fraction(ECONOMY,ECONOMY_ROWS[3],day,payments*i64::from(span),living*elapsed)};
    rows[3]["details"]=json!({"counting":"one completed positive-col payment obligation per payer; includes exchanges, commissions and direct payments","actual_payments":payments,"living_people":living,"observed_minutes":elapsed,"rate_unit_minutes":span,"partial_early_completion_window":elapsed<i64::from(span)});
    let mut growth=Vec::new(); let mut zero=0;
    for player in world.players.iter().filter(|player|player.is_alive()) {
        let old=&before.players[player.id.index()];
        if old.wallet==0 {zero+=1;} else {growth.push(a2_base::fixed::mul_div(i64::from(player.wallet)-i64::from(old.wallet),1000,i64::from(old.wallet)));}
    }
    if zero==0 {
        if let Some(median)=statistics::median(&growth) {rows[17]=fraction(ECONOMY,ECONOMY_ROWS[17],day,median,1000);}
    } else {rows[17]=missing(ECONOMY,ECONOMY_ROWS[17],day,"percentage growth is undefined for living players with a zero purse at the start of the week");}
    rows[17]["details"]=json!({"living_people":living,"zero_start_purses":zero,"defined_growth_observations":growth.len()});
    let shop_goods=i64::try_from(delta.items().iter().map(|(_,flow)|flow).chain(&delta.stocks).chain(&delta.parts).map(|flow|flow.col_spent).sum::<u64>())?;
    rows[18]=fraction(ECONOMY,ECONOMY_ROWS[18],day,player_goods,player_goods+shop_goods);
    rows[18]["details"]=json!({"player_goods_col":player_goods,"shop_goods_col":shop_goods,"barter":"unpriced barter is excluded; only actual positive-col consideration is valued"});
    Ok(())
}

fn prices(world: &World, day: u32, rows: &mut [Value]) {
    let mut deviations=Vec::new(); let mut spreads=Vec::new();let mut unavailable=BTreeSet::new();
    for stock in Stock::ALL {
        let mut prices=Vec::new();
        for market in &world.content.stock_markets {
            let open=world.content.floors.iter().position(|floor|floor.locations.contains(&market.location)).is_some_and(|floor|world.floors[floor].opened.is_some());
            if !open {unavailable.insert(market.location.0);continue;}
            let base=i64::from(market.prices[stock.index()]);
            if let Some(price)=world.stock_price(market.location,*stock) {
                let deviation=a2_base::fixed::mul_div((i64::from(price)-base).abs(),1000,base);
                deviations.push(json!({"town":market.location.0,"stock":stock.name(),"authored":base,"current":price,"value_milli":deviation}));
                prices.push(price);
            }
        }
        if let (Some(minimum),Some(maximum))=(prices.iter().min(),prices.iter().max()) {
            if prices.len()>=2 {spreads.push(json!({"stock":stock.name(),"towns":prices.len(),"minimum":minimum,"maximum":maximum,"value_milli":a2_base::fixed::mul_div(i64::from(*maximum)-i64::from(*minimum),1000,i64::from(*minimum))}));}
        }
    }
    if let Some(maximum)=deviations.iter().filter_map(|row|row["value_milli"].as_i64()).max() {
        rows[20]=fraction(ECONOMY,ECONOMY_ROWS[20],day,maximum,1000);
        rows[20]["details"]=json!({"aggregation":"maximum absolute deviation across open authored markets and stocks","per_market":deviations,"unobserved_closed_markets":unavailable});
    } else {rows[20]=missing(ECONOMY,ECONOMY_ROWS[20],day,"no authored bulk market is available");}
    if let Some(maximum)=spreads.iter().filter_map(|row|row["value_milli"].as_i64()).max() {
        rows[21]=fraction(ECONOMY,ECONOMY_ROWS[21],day,maximum,1000);
        let minimum=spreads.iter().filter_map(|row|row["value_milli"].as_i64()).min().unwrap();
        rows[21]["details"]=json!({"aggregation":"every material must satisfy both bounds across open towns; scalar maximum is for display","value_milli_min":minimum,"value_milli_max":maximum,"per_stock":spreads,"unobserved_closed_markets":unavailable});
    } else {rows[21]=missing(ECONOMY,ECONOMY_ROWS[21],day,"fewer than two authored bulk markets");}
}

fn fish(world: &World, day: u32) -> Value {
    let mut caught=0i64; let mut consumed=0i64; let mut ambiguous=false; let mut details=Vec::new();
    let kinds:BTreeSet<_>=world.content.waters.iter().flat_map(|water|&water.catches).map(|catch|catch.fish).collect();
    for kind in kinds {
        let flow=&world.ledger.items[kind.index()];
        let landed=flow.sources[Source::Found as usize];
        let used=flow.losses[Loss::Eaten as usize]+flow.losses[Loss::Recipe as usize];
        ambiguous|=flow.sources.iter().enumerate().any(|(source,count)|source!=Source::Found as usize&&*count>0);
        caught+=landed as i64;consumed+=used as i64;
        details.push(json!({"kind":kind.0,"landed":landed,"eaten_or_recipe_input":used}));
    }
    let total_catches:i64=world.players.iter().map(|player|i64::from(player.larder.angling.caught)).sum();
    let mut row=if ambiguous||total_catches!=caught {missing(ECONOMY,ECONOMY_ROWS[11],day,"fish inputs include unproven catch origins; caught units cannot be distinguished from other ingress")}
        else {fraction(ECONOMY,ECONOMY_ROWS[11],day,consumed,caught)};
    row["details"]=json!({"per_kind":details,"angler_catches":total_catches,"scope":"physical fish inputs eaten or used in recipes; shop sales excluded"});row
}

/// Whether a person with col can always cook themselves a meal in a town: its shelves sell
/// everything some plain fare asks for (plain fare needs no craft slotted), the town has a fire
/// anyone may cook that fare at for its fee, and a table to eat it at. Shelves are authored and
/// unlimited, so this holds or fails for the whole of a town's open days.
fn makings_on_the_shelves(world: &World, town: LocationId) -> bool {
    use a2_content::{IngredientNeed, Made};
    let content = &world.content;
    if !content.seat_at(town) { return false; }
    let shelves: BTreeSet<ItemKindId> = content.vendors.iter().filter(|vendor| vendor.location == town).flat_map(|vendor| vendor.stock.iter().map(|stock| stock.item)).collect();
    content.recipes.iter().filter(|recipe| content.plain_fare(recipe) && matches!(recipe.makes, Made::Item(kind) if content.cooked_dish(kind)))
        .filter(|recipe| recipe.fuel.is_empty() && recipe.parts.is_empty() && recipe.keys.is_empty() && content.public_station(town, recipe.station).is_some())
        .any(|recipe| recipe.ingredients.iter().all(|(need, _)| match need {
            IngredientNeed::Item(kind) => shelves.contains(kind),
            IngredientNeed::AnyOf(group) => shelves.iter().any(|kind| content.food_group(*kind) == Some(*group) && content.sound_in(recipe.id, *kind)),
        }))
}

/// Day by day over the week to the day, whether each open town had a healing draught and a
/// plain weapon on its shelves and a meal to be had from any source by a person with col: a
/// cooked dish on a shelf, the makings of plain fare on its shelves with a fire and a table to
/// cook and eat it at, or a dish served at a counter there that day. Shelves are authored with
/// unlimited quantities and no replenishment state, so only counters change from day to day,
/// and they are read from the passive capture of what was served. A town's opening bounds its
/// exposure.
fn town_supply(world: &World, events: Option<&[TuningEvent]>, trace_from: Option<u32>, day: u32) -> Value {
    const DAY: u32 = a2_base::time::MINUTES_PER_DAY;
    let end=world.time.0;let from=end.saturating_sub(7*DAY);
    let served=events.filter(|_|super::meal_share::covers(trace_from,from));
    let mut towns=Vec::new();let mut unread=Vec::new();
    for town in &world.content.towns {
        let Some(floor)=world.content.floors.iter().position(|floor|floor.locations.contains(&town.location)) else {continue;};
        let Some(opened)=world.floors[floor].opened.as_ref() else {continue;};
        let mut potion=false;let mut dish=false;let mut weapon=false;
        for stock in world.content.vendors.iter().filter(|vendor|vendor.location==town.location).flat_map(|vendor|&vendor.stock) {
            potion|=world.content.remedy(stock.item).is_some_and(|remedy|matches!(remedy.kind,a2_content::RemedyKind::QuickDraught|a2_content::RemedyKind::SlowDraught));
            dish|=world.content.items[stock.item.index()].kind==ItemKind::Food;
            weapon|=world.content.items[stock.item.index()].kind==ItemKind::Weapon;
        }
        let makings=makings_on_the_shelves(world,town.location);
        let days:Vec<u32>=(from/DAY..end.div_ceil(DAY)).filter(|elapsed|opened.at.0<((elapsed+1)*DAY).min(end)).collect();
        // A meal every day from the shelves, or else the days a counter there served a dish.
        let (counter_days,meal_days)=if dish||makings {(None,days.len())} else if let Some(events)=served {
            let served_on:BTreeSet<u32>=events.iter().filter_map(|event|match event {
                TuningEvent::Served {time,location,item,..} if *location==town.location&&time.0>from&&time.0<=end&&world.content.items.get(item.index()).is_some_and(|def|def.kind==ItemKind::Food)=>Some(time.0.saturating_sub(1)/DAY),
                _=>None,
            }).collect();
            let fed=days.iter().filter(|elapsed|served_on.contains(elapsed)).count();(Some(fed),fed)
        } else {unread.push(town.location.0);continue;};
        let short=if potion&&weapon {days.len()-meal_days} else {days.len()};
        towns.push(json!({"town":town.location.0,"open_days":days.len(),"missing_potion":!potion,"missing_weapon":!weapon,"cooked_dish_on_a_shelf":dish,"makings_of_plain_fare_on_the_shelves":makings,
            "days_a_counter_served_a_dish":counter_days,"days_with_a_meal_to_be_had":meal_days,"days_without_any_required_good":short}));
    }
    if !unread.is_empty() {
        let mut row=missing(ECONOMY,ECONOMY_ROWS[19],day,"a town without a meal's makings on its shelves can be read only from the passive capture of counters, which does not cover the week");
        row["details"]=json!({"towns_unread":unread,"per_town":towns});return row;
    }
    let Some(maximum)=towns.iter().filter_map(|town|town["days_without_any_required_good"].as_i64()).max() else {
        return missing(ECONOMY,ECONOMY_ROWS[19],day,"no open authored town was observed in the window");
    };
    let mut row=count(ECONOMY,ECONOMY_ROWS[19],day,maximum);
    row["details"]=json!({"from_minute":from,"through_minute":end,"aggregation":"most days in one town missing a healing draught or a plain weapon on its shelves, or a meal to be had from any source","per_town":towns,
        "shelf_contract":"authored quantities are unlimited; no dynamic shop stock state","meal":"a cooked dish on a shelf; or every line of some plain fare on the town's shelves, with a public fire for it and a table; or a dish served at a counter there that day"});row
}

pub(super) fn observe(context: &super::balance_markers::Context<'_>) -> Result<Vec<Value>> {
    let mut output=Vec::new();
    for day in [7,14,30] {
        let mut economy:Vec<_>=ECONOMY_ROWS.iter().map(|marker|missing(ECONOMY,marker,day,"requested day snapshot is unavailable")).collect();
        let mut trades:Vec<_>=TRADE_ROWS.iter().map(|marker|missing(TRADES,marker,day,"requested day snapshot is unavailable")).collect();
        let Some(world)=context.day(day) else {economy.remove(6);output.extend(economy);output.extend(trades);continue;};
        let living:Vec<_>=world.players.iter().filter(|player|player.is_alive()).collect();
        let level=match day {7=>8,14=>13,_=>17};
        let front:Vec<_>=living.iter().copied().filter(|player|player.body.level>=level).collect();
        let mut purses:Vec<_>=living.iter().map(|player|(player.wallet,player.id)).collect();
        purses.sort_by_key(|(wallet,id)|(std::cmp::Reverse(*wallet),*id));
        let richest=purses.len().div_ceil(10);
        economy[1]=fraction(ECONOMY,ECONOMY_ROWS[1],day,purses.iter().take(richest).map(|(wallet,_)|i64::from(*wallet)).sum(),purses.iter().map(|(wallet,_)|i64::from(*wallet)).sum());
        economy[1]["details"]=json!({"people":richest,"cohort":"living personal purses; band purses and dead estates excluded"});
        let held=world.ledger_holdings();
        economy[2]=fraction(ECONOMY,ECONOMY_ROWS[2],day,i64::try_from(held.estates_col)?,i64::try_from(held.col)?);
        if let Some(initial)=context.day(0) {
            let better=front.iter().filter(|player|better_weapon(world,initial,player)).count();
            economy[4]=fraction(ECONOMY,ECONOMY_ROWS[4],day,better as i64,front.len() as i64);
            economy[4]["details"]=json!({"stage_level":level,"comparison":"working equipped weapon's attack plus authored per-plus power and crafting quality versus that player's equipped initial weapon"});
            let bought:BTreeSet<_>=world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="buy").filter_map(|event|event.item).collect();
            let armor=front.iter().filter(|player|player.armor.slots().any(|(slot,item)|initial.players[player.id.index()].armor.get(slot)!=Some(item)&&(world.items[item.index()].maker.is_some()||bought.contains(&item)))).count();
            economy[5]=fraction(ECONOMY,ECONOMY_ROWS[5],day,armor as i64,front.len() as i64);
        } else {economy[4]=missing(ECONOMY,ECONOMY_ROWS[4],day,"initial equipment snapshot unavailable");economy[5]=missing(ECONOMY,ECONOMY_ROWS[5],day,"initial equipment snapshot unavailable");}
        let player_upgrades=world.chronicle.iter().filter(|event|event.value>0&&world.content.chronicle_kinds[event.kind.index()].name=="upgrade").count() as i64;
        let npc_upgrades=world.chronicle.iter().filter(|event|event.value>0&&world.content.chronicle_kinds[event.kind.index()].name=="npc-upgrade").count() as i64;
        economy[8]=fraction(ECONOMY,ECONOMY_ROWS[8],day,player_upgrades,player_upgrades+npc_upgrades);
        economy[11]=fish(world,day);
        economy[10]=fresh_meals(context,day);
        served(context,day,&mut economy);
        for (index,reason) in [
            (7,"first affordability of the next upgrade is not captured; day marks cannot establish exact purchasable service/material state"),
            (9,"ordinary graded goods and parts have no complete make-to-use provenance or timestamps; notable lots cover only a subset"),
            (12,"full-time work cohorts and all per-player income/spending transactions are not captured"),
            (14,"travel-start passive records lack the carried potion inventory and field/front membership at departure"),
            (15,"field-day net cash and contemporaneous bed/board costs are not captured per actor"),
            (16,"no complete field-day earnings or authored next-boss equipment requirement package is recorded"),
        ] {economy[index]=missing(ECONOMY,ECONOMY_ROWS[index],day,reason);}
        economy[13]=poorest_day(world,context.events,context.trace_from_minute,context.passive_gate_records,day);
        weekly(context,world,day,&mut economy)?;
        prices(world,day,&mut economy);
        economy[19]=town_supply(world,context.events,context.trace_from_minute,day);
        let mut practitioners=Vec::new();
        for name in SKILLS {
            let count=world.content.runtime.skill(name).map(|skill|living.iter().filter(|player|has_skill(world,player,skill)).count());
            practitioners.push(json!({"trade":name.name(),"numerator":count,"denominator":living.len(),"value_milli":count.filter(|_|!living.is_empty()).map(|count|a2_base::fixed::mul_div(count as i64,1000,living.len() as i64))}));
        }
        if practitioners.iter().all(|row|!row["numerator"].is_null()) {
            let minimum=practitioners.iter().filter_map(|row|row["numerator"].as_i64()).min().unwrap();
            trades[0]=fraction(TRADES,TRADE_ROWS[0],day,minimum,living.len() as i64);
        } else {trades[0]=missing(TRADES,TRADE_ROWS[0],day,"one or more of the eight trade skills are absent from the saved pack");}
        trades[0]["details"]=json!({"aggregation":"least represented trade","per_trade":practitioners,"cohort":"living with skill slotted or corresponding career adopted"});
        let hours:i64=world.waters.iter().map(|water|i64::from(water.tally.hours)).sum();
        let empty:i64=world.waters.iter().map(|water|i64::from(water.tally.empty)).sum();
        trades[2]=fraction(TRADES,TRADE_ROWS[2],day,empty,hours);
        let made:i64=world.players.iter().flat_map(|player|player.making.works.made.iter()).flat_map(|grades|grades.iter()).map(|count|i64::from(*count)).sum();
        let better:i64=world.players.iter().flat_map(|player|player.making.works.made.iter()).flat_map(|grades|grades.iter().skip(usize::from(a2_content::making::PLAIN))).map(|count|i64::from(*count)).sum();
        let superb:i64=world.players.iter().flat_map(|player|player.making.works.made.iter()).map(|grades|i64::from(grades[4])).sum();
        trades[3]=fraction(TRADES,TRADE_ROWS[3],day,better,made);
        trades[4]=count(TRADES,TRADE_ROWS[4],day,superb);
        let repairs:Vec<_>=world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="repair").collect();
        trades[6]=fraction(TRADES,TRADE_ROWS[6],day,repairs.iter().filter(|event|event.value==a2_sim::world::MENDED_BY_HAND).count() as i64,repairs.len() as i64);
        for (index,reason) in [
            (1,"trade-specific working-time cohort and waiting-for-custom attribution are not recorded; generic episode time cannot distinguish main trade work"),
            (5,"parts consumed in recipes retain neither their maker nor a transfer-to-another-maker receipt"),
            (7,"ordinary graded sales do not retain maker attribution; fulfilled commissions and unique sales cover only part of maker clientele"),
            (8,"trade adoption and abandonment across skill slots and careers have no complete shared lifecycle record"),
        ] {trades[index]=missing(TRADES,TRADE_ROWS[index],day,reason);}
        trades[9]=apprenticeships(world,day);
        economy.remove(6); output.extend(economy); output.extend(trades);
    }
    for floor in [1,2,3] {
        let mut row=missing(ECONOMY,ECONOMY_ROWS[6],0,"floor has not cleared");
        row.as_object_mut().unwrap().remove("day");row["floor"]=json!(floor);
        if let Some(clear)=context.saved.floors.iter().find(|clear|clear.floor==floor) {
            let world=&clear.world;
            let event=world.chronicle.iter().rev().find(|event|event.time==clear.time&&world.content.chronicle_kinds[event.kind.index()].name=="boss-cleared");
            if let Some(event)=event {
                let attempt=event.reasons.iter().filter_map(|reason|match &reason.reference {a2_protocol::ReasonRef::Event(id)=>world.chronicle.get(id.index()),_=>None}).find(|event|world.content.chronicle_kinds[event.kind.index()].name=="boss-attempt");
                let Some(attempt)=attempt else {row["reason"]=json!("clear receipt has no causal boss-attempt participant record");output.push(row);continue;};
                let pluses:Vec<_>=attempt.actors.iter().filter_map(|id|world.players[id.index()].weapon.map(|item|i64::from(world.items[item.index()].plus))).collect();
                if pluses.len()==attempt.actors.len()&&!pluses.is_empty() {
                    let median=statistics::median(&pluses).unwrap();
                    row=json!({"section":ECONOMY,"marker":ECONOMY_ROWS[6],"floor":floor,"status":"observed","numerator":median,"denominator":1,"value_milli":median*1000,"details":{"clear_minute":clear.time.0,"participants":attempt.actors.iter().map(|id|id.0).collect::<Vec<_>>(),"weapon_pluses":pluses,"includes_raiders_killed_in_the_clear":true}});
                } else {row["reason"]=json!("clear participants lack a complete equipped-weapon observation");}
            } else {row["reason"]=json!("clear snapshot has no matching boss-clear participant receipt");}
        }
        output.push(row);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world() -> World {
        let mut content=crate::test_support::content().clone();
        content.population.count=10;content.population.cast=false;
        World::new(&content,&a2_battle::BattlePack::default(),1)
    }
    fn meal(world: &World, player: PlayerId, time: u32) -> TuningEvent {
        let item=world.content.items.iter().find(|item|item.kind==ItemKind::Food).unwrap().id;
        TuningEvent::Consumed {time:a2_base::SimTime(time),player,item,grade:2,hp_change:0,fatigue_change:0,stress_change:0,
            conditions:Vec::new(),lots:Vec::new(),conditions_before:Vec::new(),conditions_after:Vec::new()}
    }
    #[test]
    fn the_poorest_person_needs_both_an_actual_bed_night_and_a_meal_in_the_day() {
        let mut world=world();world.time=a2_base::SimTime(10080);
        world.players[0].wallet=0;world.players[1].wallet=0;
        let location=world.players[0].body.location;
        let sleep=TuningEvent::Slept {time:a2_base::SimTime(9000),player:PlayerId(0),location,bed:true};
        let wrong_person=vec![sleep.clone(),meal(&world,PlayerId(1),9100)];
        assert_eq!(poorest_day(&world,Some(&wrong_person),Some(0),true,7)["numerator"],0);
        let correct=vec![sleep.clone(),meal(&world,PlayerId(0),9100)];
        let row=poorest_day(&world,Some(&correct),Some(0),true,7);
        assert_eq!(row["numerator"],1);assert_eq!(row["denominator"],1);
        assert_eq!(row["details"]["people"],json!([0]),"wallet ties end in ascending player ID");
        let yesterday=vec![sleep,meal(&world,PlayerId(0),8640)];
        assert_eq!(poorest_day(&world,Some(&yesterday),Some(0),true,7)["numerator"],0);
    }
    #[test]
    fn sleep_capture_distinguishes_observed_no_sleep_from_legacy_or_partial_trace() {
        let mut world=world();world.time=a2_base::SimTime(10080);
        let observed=poorest_day(&world,Some(&[]),Some(0),true,7);
        assert_eq!(observed["status"],"observed");assert_eq!(observed["numerator"],0);
        for (from,captured) in [(Some(0),false),(Some(9000),true),(None,true)] {
            assert_eq!(poorest_day(&world,Some(&[]),from,captured,7)["status"],"unobserved");
        }
    }
    #[test]
    fn equipment_upgrade_requires_stronger_working_equipment_than_the_actual_start() {
        let initial=world();let mut now=initial.clone();let id=now.players[0].weapon.unwrap();
        assert!(!better_weapon(&now,&initial,&now.players[0]));
        now.items[id.index()].plus=1;
        assert!(better_weapon(&now,&initial,&now.players[0]));
        now.items[id.index()].durability=0;
        assert!(!better_weapon(&now,&initial,&now.players[0]));
        now.players[0].weapon=None;
        assert!(!better_weapon(&now,&initial,&now.players[0]));
    }
    #[test]
    fn payments_count_completed_obligations_once_and_goods_value_excludes_direct_gifts() {
        use a2_protocol::{Bundle,Window};
        use a2_sim::state::{CPhase,Commitment,Obligation};
        let mut before=world();let at=before.players[0].body.location;
        let window=Window {start:a2_base::SimTime(0),end:a2_base::SimTime(1440)};
        let make=|id,proposal,duty|Commitment {id:CommitmentId(id),created:a2_base::SimTime(0),created_by:PlayerId(0),recipient:PlayerId(1),proposal,window:window.clone(),location:Some(at),obligations:vec![Obligation {who:PlayerId(0),duty,status:OStatus::Pending}],phase:CPhase::Open,via:None,receipt:None};
        before.standing.commitments.push(make(0,Proposal::Pay {amount:50,at,window:window.clone()},Duty::Pay(50)));
        let give=Bundle {goods:vec![Good::Col {amount:60}]};
        let want=Bundle {goods:vec![Good::Item {item:before.players[1].weapon.unwrap()}]};
        before.standing.commitments.push(make(1,Proposal::Exchange {give:give.clone(),want,at,window:window.clone()},Duty::Give(give)));
        let mut after=before.clone();
        assert_eq!(payment_delta(&after,&before),(0,0),"pending promises are not income");
        let len=after.standing.commitments.len();
        for index in len-2..len {after.standing.commitments.get_mut(index).unwrap().obligations[0].status=OStatus::Met;}
        assert_eq!(payment_delta(&after,&before),(2,60));
        assert_eq!(payment_delta(&after,&after),(0,0),"old completed payments are not counted again");
    }
    #[test]
    fn an_observed_share_keeps_counts_and_exact_marker_identity() {
        let row=fraction(ECONOMY,ECONOMY_ROWS[4],7,3,5);
        assert_eq!(row["status"],"observed");assert_eq!(row["numerator"],3);
        assert_eq!(row["denominator"],5);assert_eq!(row["value_milli"],600);
        assert_eq!(row["marker"],ECONOMY_ROWS[4]);assert_eq!(row["day"],7);
    }
    #[test]
    fn an_empty_cohort_is_unobserved_and_never_an_observed_zero() {
        let row=fraction(TRADES,TRADE_ROWS[2],14,0,0);
        assert_eq!(row["status"],"unobserved");assert!(row["value_milli"].is_null());
        assert_eq!(row["reason"],"zero denominator");assert_eq!(row["denominator"],0);
    }
    #[test]
    fn food_takes_col_out_of_the_world_in_fees_and_passes_it_between_people_at_counters_and_by_exchange() {
        use a2_protocol::{Bundle,Window};
        use a2_sim::state::{CPhase,Commitment,Obligation};
        use a2_sim::tuning_trace::FoodFee;
        let mut before=world();let at=before.players[0].body.location;
        let dish=before.content.dishes.iter().find(|dish|before.content.cooked_dish(dish.item)).unwrap().item;
        let drink=before.content.items.iter().find(|item|item.kind==ItemKind::Drink).unwrap().id;
        let fee=|time:u32,col:u32,fee:FoodFee|TuningEvent::FoodFee {time:a2_base::SimTime(time),player:PlayerId(0),col,fee};
        let served=|time:u32,item:ItemKindId,price:u32|TuningEvent::Served {time:a2_base::SimTime(time),keeper:PlayerId(0),diner:PlayerId(1),location:at,item,grade:2,price,counter:a2_protocol::CounterKind::House,mixed:false};
        let events=[fee(50,6,FoodFee::Kitchen),fee(60,2,FoodFee::Pitch),fee(500,2,FoodFee::Pitch),served(70,dish,5),served(80,drink,3)];
        assert_eq!(food_col(&before,&events,Some((0,100))),FoodCol {kitchens:6,pitches:2,counter_dishes:5,counter_drinks:3},"only what fell in the window");
        assert_eq!(food_col(&before,&events,None).pitches,4);
        // Col for a dish across the table is food sold by exchange; col for a weapon is not.
        let window=Window {start:a2_base::SimTime(0),end:a2_base::SimTime(1440)};
        let make=|id,give:Bundle,want:Bundle|Commitment {id:CommitmentId(id),created:a2_base::SimTime(0),created_by:PlayerId(0),recipient:PlayerId(1),proposal:Proposal::Exchange {give:give.clone(),want,at,window:window.clone()},window:window.clone(),location:Some(at),obligations:vec![Obligation {who:PlayerId(0),duty:Duty::Give(give),status:OStatus::Pending}],phase:CPhase::Open,via:None,receipt:None};
        let col=|amount|Bundle {goods:vec![Good::Col {amount}]};
        before.standing.commitments.push(make(0,col(12),Bundle {goods:vec![Good::Graded {kind:dish,grade:2,qty:1}]}));
        before.standing.commitments.push(make(1,col(60),Bundle {goods:vec![Good::Item {item:before.players[1].weapon.unwrap()}]}));
        let mut after=before.clone();
        assert_eq!(food_exchanges(&after,Some(&before)),0,"a promise is not a payment");
        let len=after.standing.commitments.len();
        for index in len-2..len {after.standing.commitments.get_mut(index).unwrap().obligations[0].status=OStatus::Met;}
        assert_eq!(food_exchanges(&after,Some(&before)),12);
        assert_eq!(food_exchanges(&after,Some(&after)),0,"a payment counted before is not counted again");
        assert_eq!(food_exchanges(&after,None),12);
    }
    #[test]
    fn a_town_has_a_meal_every_day_its_shelves_hold_the_makings_and_otherwise_only_on_days_a_counter_there_served_one() {
        const DAY:u32=a2_base::time::MINUTES_PER_DAY;
        let mut world=world();world.time=a2_base::SimTime(7*DAY);
        let town=world.content.locations.iter().find(|location|location.name=="Town of Beginnings").unwrap().id;
        assert!(makings_on_the_shelves(&world,town),"the first town's grocers sell what plain fare asks, and it has a public kitchen and a table");
        // The same world with no food or ingredient on any shelf: only a counter can feed a town.
        let mut content=crate::test_support::content().clone();
        content.population.count=10;content.population.cast=false;
        let items=content.items.clone();
        for vendor in &mut content.vendors {vendor.stock.retain(|stock|!matches!(items[stock.item.index()].kind,ItemKind::Ingredient|ItemKind::Food));}
        let mut bare=World::new(&content,&a2_battle::BattlePack::default(),1);bare.time=a2_base::SimTime(7*DAY);
        assert!(!makings_on_the_shelves(&bare,town));
        assert_eq!(town_supply(&bare,Some(&[]),Some(DAY),7)["status"],"unobserved","a capture begun after the week opened cannot say which days a counter served");
        let dish=bare.content.dishes.iter().find(|dish|bare.content.cooked_dish(dish.item)).unwrap().item;
        let served=vec![TuningEvent::Served {time:a2_base::SimTime(6*DAY+100),keeper:PlayerId(1),diner:PlayerId(0),location:town,item:dish,grade:2,price:5,counter:a2_protocol::CounterKind::Stall,mixed:false}];
        let row=town_supply(&bare,Some(&served),Some(0),7);
        assert_eq!(row["status"],"observed");
        let first=row["details"]["per_town"].as_array().unwrap().iter().find(|row|row["town"]==town.0).unwrap().clone();
        assert_eq!((first["days_a_counter_served_a_dish"].clone(),first["days_with_a_meal_to_be_had"].clone()),(json!(1),json!(1)),"the one day a stall there served a dish");
        let open=first["open_days"].as_u64().unwrap();
        let shelved=first["missing_potion"]==false&&first["missing_weapon"]==false;
        assert_eq!(first["days_without_any_required_good"].as_u64().unwrap(),if shelved {open-1} else {open});
        assert!(row["numerator"].as_u64().unwrap()>=first["days_without_any_required_good"].as_u64().unwrap(),"the row is the worst town's");
    }
    #[test]
    fn absent_provenance_retains_the_reason_instead_of_inventing_a_count() {
        let row=missing(ECONOMY,ECONOMY_ROWS[10],30,"ordinary meals lack a maker");
        assert!(row["numerator"].is_null());assert!(row["denominator"].is_null());
        assert_eq!(row["status"],"unobserved");assert_eq!(row["reason"],"ordinary meals lack a maker");
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn lifetime_economy_ratio_uses_exact_signed_flooring() {
        for amount in [i64::MIN,-1,0,1,i64::MAX] {
            let row=fraction("economy","flow",7,amount,1000);
            assert_eq!(row["value_milli"].as_i64(),Some(amount));
        }
        assert_eq!(fraction("economy","flow",7,-1,1001)["value_milli"],-1);
    }

}
