//! Readings of a house's dealings beyond its menu, from a day's saved world: the
//! ingredients houses asked gatherers for and those brought.
use a2_base::ids::ItemKindId;
use a2_content::runtime::ChronicleName;
use a2_content::Origin;
use a2_protocol::{Good, Proposal};
use a2_sim::state::{CPhase, OStatus};
use a2_sim::World;
use serde_json::{json, Value};

/// How a gathered ingredient is come by, as the reading counts it.
fn gathered_by(world: &World, kind: ItemKindId) -> &'static str {
    let content = &world.content;
    if content.fish.iter().any(|fish| fish.item == kind) { return "fish"; }
    match content.ingredients.iter().find(|raw| raw.item == kind).map(|raw| raw.from) {
        Some(Origin::Game(_)) => "game",
        Some(Origin::Garden) => "garden",
        _ => "forage",
    }
}

/// Ingredients houses asked gatherers for: orders (exchanges agreed before the thing exists)
/// that await a gathered ingredient, made by the day read, and what came of them. The value is
/// the orders brought and paid for (`ingredient-brought`); the details count those asked,
/// agreed, given back, broken and still open, what was brought by how it is gathered, and the
/// named fish among them.
pub(super) fn ingredient_orders(world: &World) -> Value {
    let content = &world.content;
    let (mut asked, mut agreed, mut withdrawn, mut broken, mut open) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for commitment in world.standing.commitments.iter().filter(|commitment| commitment.created <= world.time && commitment.window.start > commitment.created) {
        let Proposal::Exchange { want, .. } = &commitment.proposal else { continue; };
        if !want.goods.iter().any(|good| matches!(good, Good::Graded { kind, .. } if content.gathered(*kind))) { continue; }
        asked += 1;
        if matches!(commitment.phase, CPhase::Open | CPhase::Closed) { agreed += 1; }
        if commitment.phase == CPhase::Open { open += 1; }
        if commitment.obligations.iter().any(|duty| duty.status == OStatus::Withdrawn) { withdrawn += 1; }
        if commitment.obligations.iter().any(|duty| matches!(duty.status, OStatus::Broken(_))) { broken += 1; }
    }
    let brought_kind = content.runtime.chronicle(ChronicleName::IngredientBrought);
    let mut by_way = std::collections::BTreeMap::<&str, usize>::new();
    let (mut brought, mut named, mut paid) = (0usize, 0usize, 0i64);
    for event in world.chronicle.iter().filter(|event| Some(event.kind) == brought_kind && event.time <= world.time) {
        let kind = ItemKindId(u16::try_from(event.value).expect("an ingredient kind fits"));
        brought += 1;
        *by_way.entry(gathered_by(world, kind)).or_default() += 1;
        if content.fish.iter().any(|fish| fish.item == kind && fish.named) { named += 1; }
        paid += i64::from(event.second.unwrap_or(0));
    }
    json!({"status":"measured","value":i64::try_from(brought).expect("a count fits"),
        "definition":"orders of a gathered ingredient (a fish, a find, game, produce) brought to the house that asked for them and paid for, by the day read",
        "orders":{"asked":asked,"agreed":agreed,"given_back":withdrawn,"broken":broken,"still_open":open,"brought":brought,"brought_by":by_way,"named_fish_brought":named,"col_paid":paid}})
}

/// Meals given for nothing in the seven days to the day read (`meal-given`): what counters had
/// left and gave away, and the places soup kitchens laid. The value is the meals given; the
/// details split them by where, count the givers and the fed, and say how many of the poorest
/// tenth of the living on the day (by the col they hold) were among the fed.
pub(super) fn meals_given(world: &World) -> Value {
    let content = &world.content;
    let given = content.runtime.chronicle(ChronicleName::MealGiven);
    let from = a2_base::SimTime(world.time.0.saturating_sub(7 * a2_base::time::MINUTES_PER_DAY));
    let (mut at_counters, mut at_kitchens) = (0usize, 0usize);
    let (mut givers, mut fed) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for event in world.chronicle.iter().filter(|event| Some(event.kind) == given && event.time > from && event.time <= world.time) {
        if event.second == Some(1) { at_kitchens += 1; } else { at_counters += 1; }
        if let [giver, diner, ..] = event.actors[..] { givers.insert(giver); fed.insert(diner); }
    }
    let mut living: Vec<(u32, a2_base::ids::PlayerId)> = world.players.iter().filter(|player| player.is_alive()).map(|player| (player.wallet, player.id)).collect();
    living.sort_unstable();
    let tenth = living.len().div_ceil(10);
    let poorest_fed = living.iter().take(tenth).filter(|(_, id)| fed.contains(id)).count();
    json!({"status":"measured","value":i64::try_from(at_counters + at_kitchens).expect("a count fits"),
        "definition":"meals given for nothing in the seven days to the day read: a counter's leftovers ordered free, and places laid at a guild's soup kitchen",
        "given":{"at_counters":at_counters,"at_soup_kitchens":at_kitchens,"givers":givers.len(),"fed":fed.len(),"poorest_tenth":tenth,"poorest_tenth_fed":poorest_fed},
        "cold_snaps":cold_snaps(world)})
}

/// Soup-kitchen meals on cold days against other days, over the whole run to the day read: a
/// day is cold when the weather it was drawn (told again from the seed) is one of the garden
/// rules' frosts. Each day counts once, whatever kitchens there were; the per-day means are
/// in milli-meals.
fn cold_snaps(world: &World) -> Value {
    let given = world.content.runtime.chronicle(ChronicleName::MealGiven);
    let days = world.time.day() + 1;
    let mut by_day = vec![0u64; usize::try_from(days).expect("days fit")];
    for event in world.chronicle.iter().filter(|event| Some(event.kind) == given && event.second == Some(1) && event.time <= world.time) {
        by_day[usize::try_from(event.time.day()).expect("a day fits")] += 1;
    }
    let (mut cold, mut mild) = ((0u64, 0u64), (0u64, 0u64));
    for (day, meals) in by_day.iter().enumerate() {
        let frosty = world.weather_of_day(u32::try_from(day).expect("a day fits")).is_some_and(|weather| world.content.garden.frost.contains(&weather));
        let tally = if frosty { &mut cold } else { &mut mild };
        tally.0 += 1; tally.1 += meals;
    }
    let mean = |(days, meals): (u64, u64)| (days > 0).then(|| meals * 1000 / days);
    json!({"cold_days":cold.0,"meals_on_cold_days":cold.1,"milli_meals_a_cold_day":mean(cold),"other_days":mild.0,"meals_on_other_days":mild.1,"milli_meals_another_day":mean(mild)})
}

/// Houses whose menu changed with the season: keepers whose posted menus (`menu-posted`, by
/// the first line's dish and price) differ between two seasons of the garden calendar, over
/// the whole run to the day read. The value is those keepers; the details count the keepers
/// who posted menus in two seasons or more, and the menus posted in each season. A run that
/// has not yet turned a season reads none.
pub(super) fn seasonal_menus(world: &World) -> Value {
    let content = &world.content;
    let posted = content.runtime.chronicle(ChronicleName::MenuPosted);
    let mut menus = std::collections::BTreeMap::<a2_base::ids::PlayerId, std::collections::BTreeMap<&str, std::collections::BTreeSet<(i32, Option<i32>)>>>::new();
    let mut per_season = std::collections::BTreeMap::<&str, usize>::new();
    for event in world.chronicle.iter().filter(|event| Some(event.kind) == posted && event.time <= world.time) {
        let Some(season) = content.season(event.time.day()) else { continue; };
        let Some(&keeper) = event.actors.first() else { continue; };
        menus.entry(keeper).or_default().entry(season.name()).or_default().insert((event.value, event.second));
        *per_season.entry(season.name()).or_default() += 1;
    }
    let across = menus.values().filter(|seasons| seasons.len() >= 2).count();
    let changed = menus.values().filter(|seasons| seasons.len() >= 2 && seasons.values().collect::<std::collections::BTreeSet<_>>().len() >= 2).count();
    json!({"status":"measured","value":i64::try_from(changed).expect("a count fits"),
        "definition":"keepers whose posted menus (first line's dish and price) differ between two seasons, over the run to the day read",
        "menus":{"keepers_posting":menus.len(),"keepers_posting_in_two_seasons":across,"posted_by_season":per_season}})
}

/// Reviews posted on the towns' notice boards (`counter-reviewed`) over the run to the day read.
/// The value is the reviews posted; the details split them into praises, pans and middling
/// ones by the pack's stars, and count the critics, the houses reviewed and the reviews still
/// standing on a board.
pub(super) fn reviews(world: &World) -> Value {
    let content = &world.content;
    let reviewed = content.runtime.chronicle(ChronicleName::CounterReviewed);
    let rules = &content.patronage;
    let (mut praised, mut panned, mut middling) = (0usize, 0usize, 0usize);
    let (mut critics, mut houses) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    for event in world.chronicle.iter().filter(|event| Some(event.kind) == reviewed && event.time <= world.time) {
        let stars = u8::try_from(event.value.clamp(0, 5)).expect("stars fit");
        if stars >= rules.praise_stars { praised += 1; } else if stars <= rules.pan_stars { panned += 1; } else { middling += 1; }
        if let [critic, keeper, ..] = event.actors[..] { critics.insert(critic); houses.insert(keeper); }
    }
    json!({"status":"measured","value":i64::try_from(praised + panned + middling).expect("a count fits"),
        "definition":"ratings of a counter posted on a town's notice board by someone who ate there, over the run to the day read",
        "reviews":{"praised":praised,"panned":panned,"middling":middling,"critics":critics.len(),"houses_reviewed":houses.len(),"standing_now":world.patronage.reviews.len()}})
}
