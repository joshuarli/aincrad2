//! What a garden would have a person do now: bring in what of theirs is ripe here, tend
//! what of theirs stands here, sow a plot here they may work that stands empty, and offer
//! what the pantry holds too much of to a cook or a mixer who is here. All of it from the
//! plots their own view shows, the seed and produce they hold, and the shops here.

use a2_base::fixed::mul_div;
use a2_base::ids::*;
use a2_content::runtime::{FactName, SkillName};
use a2_content::{Content, CropDef, FoodGroup, PlotHolder};
use a2_protocol::{Act, Action, Bundle, CommitmentState, GardenWork, Good, PlotStatus, Proposal};
use super::{hours, means, outweighs, Candidate, Hours};
use crate::agent::social::can_propose;
use crate::agent::{belief, now, occupation_of, Deliberation};
use crate::agent::social::window;
use a2_model::reckon::graded_worth;

/// How many of a crop's produce a gardener keeps back for their own pot before offering the
/// rest: about what a few days of plain fare asks.
const KEPT_BACK:u16=4;

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let rules = &content.garden;
    if rules.crops.is_empty() || hours(view, content) == Hours::Night { return Vec::new(); }
    let mut offered = Vec::new();
    offered.extend(offer_produce(view, content));
    let urgency = i32::from(rules.urgency);
    let here = |plot: &&PlotStatus| plot.at == view.me.location;
    let mine = |plot: &&PlotStatus| plot.crop.as_ref().is_some_and(|crop| crop.owner == view.me.id);
    let today = view.time.day;
    let work = |plot: PlotId, work: GardenWork| Action::Garden { plot, work };
    // What is ripe goes over if left: it comes before tending and sowing.
    if let Some(plot) = view.me.making.plots.iter().filter(here).filter(mine).find(|plot| plot.crop.as_ref().is_some_and(|crop| crop.ready <= now(view)))
        && view.me.larder.pantry.len() + 2 <= a2_model::reckon::MAX_PANTRY {
        let action = work(plot.plot, GardenWork::Harvest);
        if outweighs(view, content, urgency + urgency / 2, &action) { offered.push(Candidate { score: urgency + urgency / 2, acts: Vec::new(), action: Some(action) }); }
        return offered;
    }
    // A crop not seen to for half the days it bears untended, or that has suffered, is tended.
    let due = |plot: &&PlotStatus| plot.crop.as_ref().is_some_and(|crop| today.saturating_sub(crop.tended.day()) * 2 >= u32::from(rules.tend_every) || crop.care.get() < 900);
    if let Some(plot) = view.me.making.plots.iter().filter(here).filter(mine).find(due) {
        let action = work(plot.plot, GardenWork::Tend);
        if outweighs(view, content, urgency, &action) { offered.push(Candidate { score: urgency, acts: Vec::new(), action: Some(action) }); }
        return offered;
    }
    if let Some(sowing) = sowing(view, content) {
        if outweighs(view, content, urgency, &sowing.1) { offered.push(Candidate { score: urgency, acts: sowing.0, action: Some(sowing.1) }); }
    }
    offered
}

/// Whether someone works a plot of their own: one of their home's or their guild's, which
/// their view shows them wherever they are.
fn has_own_plot(view: &Deliberation,content:&Content)->bool { view.me.making.plots.iter().any(|plot|matches!(content.garden.plots[plot.plot.index()].holder,PlotHolder::Dwelling(_))) }
/// Whether the person has gardening in a slot.
fn gardener(view: &Deliberation, content: &Content) -> bool {
    content.runtime.skill(SkillName::Gardening).is_some_and(|skill| view.me.skills.iter().any(|held| held.skill == skill))
}

/// The plot to sow here and how: the seed to buy first if none is held, and the sowing.
/// A garden of one's own is sown by whoever has one; an allotment by someone with no
/// garden who gardens, or who keeps their home in this town and so comes back to it.
/// The crop is what bears most for what the person makes: a mixer's fruit, herbs and
/// hops, anyone else's pot.
fn sowing(view: &Deliberation, content: &Content) -> Option<(Vec<Act>, Action)> {
    let home_here = view.me.home.as_deref().is_some_and(|home| content.dwellings[home.dwelling.index()].location == view.me.location);
    let has_own=has_own_plot(view,content);
    let sows_allotments = !has_own && (gardener(view, content) || home_here);
    // One allotment at a time is as much as someone without a garden of their own keeps up.
    if view.me.making.plots.iter().any(|plot| matches!(content.garden.plots[plot.plot.index()].holder,PlotHolder::Town {..}|PlotHolder::Commons) && plot.crop.as_ref().is_some_and(|crop| crop.owner == view.me.id)) && !has_own { return None; }
    let plot = view.me.making.plots.iter().filter(|plot| {
        plot.at==view.me.location&&plot.crop.is_none()&&match content.garden.plots[plot.plot.index()].holder {
            PlotHolder::Dwelling(_)=>true,
            PlotHolder::Town {..}|PlotHolder::Commons=>sows_allotments,
        }
    })
        .min_by_key(|plot| (plot.rent, plot.plot))?;
    let mixer = content.runtime.skill(SkillName::Mixing).is_some_and(|skill| view.me.skills.iter().any(|held| held.skill == skill));
    let spare = means(view, content).spare();
    let today = view.time.day;
    let (crop, price) = content.garden.crops.iter().filter(|crop| content.sown_share(crop, today) > 0).filter_map(|crop| {
        let held = view.me.inventory.iter().any(|entry| entry.kind == crop.seed && entry.qty > 0);
        let price = if held { Some(0) } else { view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |stock| (vendor.vendor, stock))).filter(|(_, stock)| stock.kind == crop.seed && stock.buy_price > 0).map(|(vendor, stock)| (stock.buy_price, vendor)).min().map(|(price, vendor)| (price, vendor)).map(|found| found.0) };
        let price = price?;
        (u32::from(plot.rent) + price <= spare || price == 0 && u32::from(plot.rent) <= spare).then_some((crop, price))
    }).max_by_key(|(crop, price)| (worth(view, content, crop, mixer) - i64::from(*price), std::cmp::Reverse(crop.id)))?;
    let mut acts = Vec::new();
    if price > 0 {
        let vendor = view.here.vendors.iter().filter(|vendor| vendor.stock.iter().any(|stock| stock.kind == crop.seed && stock.buy_price == price)).map(|vendor| vendor.vendor).min()?;
        acts.push(Act::Buy { vendor, item: crop.seed, qty: 1 });
    }
    Some((acts, Action::Garden { plot: plot.plot, work: GardenWork::Sow { seed: crop.seed } }))
}
/// What a crop sown now is worth to the person: what it bears at a vendor's plain price,
/// half again for what their own trade uses.
fn worth(view: &Deliberation, content: &Content, crop: &CropDef, mixer: bool) -> i64 {
    let bears = i64::from(crop.per_bed) * i64::from(content.sown_share(crop, view.time.day));
    let price = i64::from(content.items[crop.item.index()].buy_price.max(1));
    let group = content.food_group(crop.item);
    let suits = if mixer { matches!(group, Some(FoodGroup::Fruit | FoodGroup::Spice | FoodGroup::Greens)) } else { matches!(group, Some(FoodGroup::Greens | FoodGroup::Grain)) };
    mul_div(bears * price, if suits { 1500 } else { 1000 }, 1000)
}

/// Whether the person holds someone to practise a skill: by what they are said to
/// practise, or by the trade they are said to follow.
fn practises(view: &Deliberation, content: &Content, player: PlayerId, name: SkillName) -> bool {
    let Some(skill) = content.runtime.skill(name) else { return false; };
    belief(view, content, FactName::PlayerSkill, player.0, u32::from(skill.0)).is_some_and(|held| held.value > 0)
        || occupation_of(view, player).is_some_and(|career| content.careers[career.index()].slot == Some(skill))
}
/// The produce of a garden the person has more of than they keep back, the most first: a
/// stack of a crop's yield beyond what they keep for their own pot, of a kind nobody has been
/// promised.
fn surplus(view: &Deliberation, content: &Content) -> Option<(ItemKindId, u8, u16)> {
    view.me.larder.pantry.iter().filter(|held| content.garden.crops.iter().any(|crop| crop.item == held.kind) && held.qty > KEPT_BACK && super::wants::promised(view, held.kind) == 0)
        .map(|held| (held.kind, held.grade, held.qty - KEPT_BACK)).max_by_key(|(kind, grade, qty)| (*qty, *grade, std::cmp::Reverse(*kind)))
}
/// An offer, in passing, of what the garden gave beyond the person's own needs to a cook
/// or a mixer of drinks and remedies who is here: a mixer for fruit, hops and herbs, a
/// cook for the rest, the most trusted first. Asked at what an angler asks of a cook. One
/// offer at a time: none while one of theirs to sell is still open.
fn offer_produce(view: &Deliberation, content: &Content) -> Option<Candidate> {
    let (kind, grade, qty) = surplus(view, content)?;
    if view.commitments.iter().any(|plan| plan.proposer == view.me.id && matches!(plan.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        && matches!(&plan.proposal, Proposal::Exchange { give, .. } if give.goods.iter().any(|good| matches!(good, Good::Graded { kind: given, .. } if *given == kind)))) { return None; }
    let for_mixer = matches!(content.food_group(kind), Some(FoodGroup::Fruit | FoodGroup::Spice)) || content.recipes.iter().any(|recipe| content.runtime.skill(SkillName::Mixing) == Some(recipe.craft) && !content.made_to_swallow(recipe.id) && recipe.ingredients.iter().any(|(need, _)| matches!(need, a2_content::IngredientNeed::AnyOf(group) if content.food_group(kind) == Some(*group))));
    let wanted = if for_mixer { SkillName::Mixing } else { SkillName::Cooking };
    let buyer = view.here.players.iter().map(|seen| seen.player).filter(|player| *player != view.me.id && practises(view, content, *player, wanted))
        .min_by_key(|player| (std::cmp::Reverse(view.relationships.with(*player).map_or(0, |edge| edge.trust)), *player))?;
    let worth = i64::from(graded_worth(content, kind, grade)) * i64::from(qty);
    let asked = u32::try_from(mul_div(worth, i64::from(content.angling.ask_premium), 1000)).ok().filter(|asked| *asked > 0)?;
    let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Graded { kind, grade, qty }] }, want: Bundle { goods: vec![Good::Col { amount: asked }] }, at: view.me.location, window: window(view, content) };
    if !can_propose(view, content, buyer, &proposal) { return None; }
    Some(Candidate { score: i32::from(content.garden.urgency) / 2, acts: vec![Act::Propose { to: buyer, proposal, via: None }], action: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{pack, subjective, view};
    use a2_base::SimTime;
    use a2_base::fixed::Permille;
    use a2_content::*;
    use a2_protocol::{CropStatus, Observation, SkillStatus, VendorStatus, VendorStock};

    const TOWN: LocationId = LocationId(0);
    const PLOT: PlotId = PlotId(0);
    const TURNIP_SEED: ItemKindId = ItemKindId(0);
    const TURNIPS: ItemKindId = ItemKindId(1);
    const HOP_SEED: ItemKindId = ItemKindId(2);
    const HOPS: ItemKindId = ItemKindId(3);
    const GARDENING: SkillId = SkillId(3);
    const DAY: u32 = 1440;

    /// Turnips sown in winter and spring, hops only in spring, and one allotment in the town.
    /// The run's first day is in winter.
    fn garden() -> Content {
        let mut content = pack();
        content.skills.push(SkillDef { id: GARDENING, name: "gardening".into() });
        for (name, kind, price) in [("turnip seed", ItemKind::Seed, 3), ("turnips", ItemKind::Ingredient, 4), ("hop cuttings", ItemKind::Seed, 6), ("hops", ItemKind::Ingredient, 6)] {
            content.items.push(ItemKindDef { id: ItemKindId(u16::try_from(content.items.len()).unwrap()), name: name.into(), kind, rarity: ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: price, sell_price: 1, weapon_type: None, armor_slot: None });
        }
        content.ingredients.push(IngredientDef { item: TURNIPS, group: Some(FoodGroup::Greens), from: Origin::Garden });
        content.ingredients.push(IngredientDef { item: HOPS, group: Some(FoodGroup::Spice), from: Origin::Garden });
        let rules = &mut content.garden;
        (rules.sow_minutes, rules.tend_minutes, rules.harvest_minutes, rules.tend_every, rules.neglect, rules.lost_below, rules.ripe_days, rules.urgency) = (60, 60, 60, 4, 120, 300, 7, 1200);
        rules.seasons = vec![(104, Season::Spring), (196, Season::Summer), (270, Season::Autumn), (340, Season::Winter)];
        rules.soils.push(SoilDef { id: SoilId(0), name: "loam".into(), yield_share: 1000, grade: 0, holds: 1 });
        rules.crops.push(CropDef { id: CropId(0), item: TURNIPS, seed: TURNIP_SEED, days: 30, per_bed: 4, seasons: vec![(Season::Winter, 800), (Season::Spring, 1000)], hardy: true, thirst: 5, blight: 10, stray: None });
        rules.crops.push(CropDef { id: CropId(1), item: HOPS, seed: HOP_SEED, days: 50, per_bed: 9, seasons: vec![(Season::Spring, 1000)], hardy: false, thirst: 4, blight: 20, stray: None });
        rules.plots.push(PlotDef { id: PLOT, name: "allotment".into(), location: TOWN, holder: PlotHolder::Town { rent: 3 }, area: 2, soil: SoilId(0) });
        content
    }
    /// A gardener in the town by the empty allotment, with col, a grocer selling both seeds.
    fn gardener() -> Observation {
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: GARDENING, proficiency: Permille::new(300) });
        actor.me.making.plots = vec![PlotStatus { plot: PLOT, at: TOWN, area: 2, soil: SoilId(0), rent: 3, crop: None }];
        actor.here.vendors = vec![VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: TURNIP_SEED, buy_price: 3, sell_price: 1 }, VendorStock { kind: HOP_SEED, buy_price: 6, sell_price: 1 }], buyback: Vec::new(), services: Vec::new() }];
        actor
    }
    fn offered(actor: &Observation) -> Vec<Candidate> {
        let mut content = garden();
        candidates(&Deliberation::new(&subjective(actor, &mut content), &content), &content)
    }
    fn standing(ready: u32, tended: u32) -> Option<CropStatus> { Some(CropStatus { crop: CropId(0), owner: PlayerId(0), sown: SimTime(0), ready: SimTime(ready), tended: SimTime(tended), care: Permille::ONE }) }

    #[test]
    fn a_gardener_by_an_empty_plot_buys_seed_and_sows_what_the_season_allows() {
        let offers = offered(&gardener());
        assert_eq!(offers.len(), 1, "{offers:?}");
        assert_eq!(offers[0].acts, vec![Act::Buy { vendor: VendorId(0), item: TURNIP_SEED, qty: 1 }], "hops bear more but are not sown in winter");
        assert_eq!(offers[0].action, Some(Action::Garden { plot: PLOT, work: GardenWork::Sow { seed: TURNIP_SEED } }));
        let mut held = gardener();
        held.me.inventory.push(a2_protocol::InventoryEntry { item: None, kind: TURNIP_SEED, qty: 2, plus: 0, durability: 0, grade: 0 });
        assert!(offered(&held)[0].acts.is_empty(), "seed already held is not bought");
    }

    #[test]
    fn nobody_sows_an_allotment_in_a_town_they_neither_live_in_nor_garden() {
        let mut stranger = gardener();
        stranger.me.skills.retain(|held| held.skill != GARDENING);
        assert!(offered(&stranger).is_empty());
    }

    #[test]
    fn what_is_ripe_is_brought_in_and_what_has_gone_untended_is_tended() {
        let mut actor = gardener();
        actor.time.day = 31;
        actor.me.making.plots[0].crop = standing(30 * DAY, 29 * DAY);
        assert_eq!(offered(&actor).iter().filter_map(|offer| offer.action.clone()).collect::<Vec<_>>(), vec![Action::Garden { plot: PLOT, work: GardenWork::Harvest }]);
        actor.me.making.plots[0].crop = standing(40 * DAY, 29 * DAY);
        assert_eq!(offered(&actor).iter().filter_map(|offer| offer.action.clone()).collect::<Vec<_>>(), vec![Action::Garden { plot: PLOT, work: GardenWork::Tend }], "two days untended is half of what it bears");
        actor.me.making.plots[0].crop = standing(40 * DAY, 31 * DAY);
        assert!(offered(&actor).iter().all(|offer| offer.action.is_none()), "a crop seen to today is left to grow");
    }

    #[test]
    fn someone_elses_crop_is_neither_tended_nor_brought_in() {
        let mut actor = gardener();
        actor.time.day = 31;
        actor.me.making.plots[0].crop = standing(30 * DAY, 20 * DAY).map(|crop| CropStatus { owner: PlayerId(9), ..crop });
        assert!(offered(&actor).iter().all(|offer| offer.action.is_none()));
    }
}
