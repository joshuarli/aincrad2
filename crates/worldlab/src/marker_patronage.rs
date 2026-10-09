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
