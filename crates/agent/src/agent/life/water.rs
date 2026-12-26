//! What the water would have a person do now, and what an angler knows of where to
//! fish, whom to sell to and when the great fish of a water is within reach. All of it
//! is read from what the person sees, holds and believes.

use a2_base::fixed::{mul_div,mul_div_wide};
use a2_base::ids::*;
use a2_content::runtime::{CareerName, FactName, SkillName, VerbName};
use a2_content::{CatchDef, Content, FoodGroup, ItemKind, ItemRarity, LocationKind, ToolDef, ToolKind, WaterDef};
use a2_protocol::{Act, Action, BoundStep, Bundle, CommitmentState, Good, IntentionStatus, Proposal};
use super::{hours, means, outweighs, Candidate, Hours};
use crate::agent::social::can_propose;
use crate::agent::{belief, knows_location, leads_company, group_follower, occupation_of, risk, route, uncommitted_col, window, Deliberation};
use a2_model::reckon::{bites_at, graded_worth, has_a_secret};

fn skill(view: &Deliberation, content: &Content, name: SkillName) -> Option<i32> {
    let id = content.runtime.skill(name)?;
    view.me.skills.iter().find(|held| held.skill == id).map(|held| i32::from(held.proficiency.get()))
}
/// Fishing proficiency as the person has it: nothing, without the skill in a slot.
fn proficiency(view: &Deliberation, content: &Content) -> i32 {
    let raw=skill(view,content,SkillName::Fishing).unwrap_or(0);
    let reach=content.runtime.skill(SkillName::Fishing).map_or(1000,|skill|view.stat(content,a2_content::stats::Stat::Reach(skill),1000).max(0));
    i32::try_from(mul_div(i64::from(raw),i64::from(reach),1000).min(1000)).expect("fishing reach fits")
}
fn is_angler(view: &Deliberation, content: &Content) -> bool { view.mind.career.is_some() && view.mind.career == content.runtime.career(CareerName::Angler) }
fn is_fish(content: &Content, kind: ItemKindId) -> bool { content.fish.iter().any(|fish| fish.item == kind) }
/// How many of a kind the person has by them, in the pantry or carried loose.
fn held(view: &Deliberation, kind: ItemKindId) -> u32 {
    view.me.larder.pantry.iter().filter(|entry| entry.kind == kind).map(|entry| u32::from(entry.qty)).sum::<u32>()
        + view.me.inventory.stacks(kind)
        + view.me.inventory.unique_iter().filter(|entry| entry.kind == kind).count() as u32
}
/// What a person brings to any water at all: how far their skill reaches, the rods there are and which they hold, and
/// what a buyer gives them. Read once for however many waters are weighed.
struct Tackle<'c> { reached: i32, rods: Vec<(&'c ToolDef, bool)>, shift: i64, skilled: i64, share: i64 }
impl<'c> Tackle<'c> {
    fn of(view: &Deliberation, content: &'c Content) -> Self {
        let rules = &content.angling;
        let reached = proficiency(view, content);
        let rods: Vec<_> = content.tools.iter().filter(|tool| tool.kind == ToolKind::Rod)
            .map(|tool| (tool, view.me.inventory.stacks(tool.item) > 0 || view.me.inventory.unique_iter().any(|entry| entry.kind == tool.item))).collect();
        let shift = i64::from(rods.iter().filter(|(_, held)| *held).map(|(tool, _)| tool.grade_shift).max().unwrap_or(0));
        let yielded = content.runtime.skill(SkillName::Fishing).map_or(1000, |skill| view.stat(content, a2_content::stats::Stat::Yield(skill), 1000).max(0));
        let empty = i64::from(rules.empty_at_novice) - mul_div(i64::from(rules.empty_at_novice) - i64::from(rules.empty_at_master), i64::from(reached), 1000);
        let share = (1000 + i64::from(view.stat(content, a2_content::stats::Stat::Haggle, 0)) * i64::from(content.tuning.haggle_step)).max(0);
        Self { reached, rods, shift, skilled: mul_div(1000 - empty, i64::from(yielded), 1000).clamp(0, 1000), share }
    }
    /// Whether the person holds what this fish asks of a line: a rod that takes it, if any does.
    fn holds(&self, fish: ItemKindId) -> bool {
        let mut takes = self.rods.iter().filter(|(tool, _)| tool.opens.contains(&fish)).peekable();
        takes.peek().is_none() || takes.any(|(_, held)| *held)
    }
}
/// The longest a line is worked at one go, in hours.
fn bout_hours(content: &Content) -> u8 {
    let longest = content.runtime.verb(VerbName::Fish).map_or(content.tuning.max_episode_minutes, |verb| content.verbs[verb.index()].max_minutes.min(content.tuning.max_episode_minutes));
    u8::try_from(mul_div(i64::from(longest), 1, 60).clamp(1, i64::from(u8::MAX))).expect("a bout fits")
}
/// A bout of a day's work at a water: as long as a line is worked at one go, and no
/// longer than the working day has left, so that the evening finds the line out of the
/// water.
fn work_bout(view: &Deliberation, content: &Content) -> u8 {
    let left = super::work_left(view, content);
    if left == 0 { bout_hours(content) } else { bout_hours(content).min(u8::try_from(left.div_ceil(60)).unwrap_or(u8::MAX)).max(1) }
}

/// Whether the person could go and fish a water: a plain one at a place they know of,
/// or a hidden one they hold to be there.
fn knows_water(view: &Deliberation, content: &Content, water: &WaterDef) -> bool {
    knows_location(view, content, water.location)
        && (!water.hidden || belief(view, content, FactName::HiddenWater, u32::from(water.id.0), 0).is_some_and(|held| held.value != 0))
}
/// Whether the person knows how a line of a water's table bites. What asks nothing of
/// the hour, the sky or the hook is plain; the great fish of a water is the talk of its
/// bank; the rest is learned by catching the fish or by being told.
fn knows_line(view: &Deliberation, content: &Content, water: &WaterDef, line: &CatchDef) -> bool {
    !has_a_secret(line) || water.named_fish == Some(line.fish)
        || belief(view, content, FactName::FishRises, u32::from(water.id.0), u32::from(line.fish.0)).is_some_and(|held| held.value != 0)
}
/// Whether this person could take a line's fish at `hour` under today's sky.
fn within_reach(view: &Deliberation, tackle: &Tackle<'_>, line: &CatchDef, hour: u32) -> bool {
    tackle.reached >= i32::from(line.min_proficiency) && bites_at(line, hour)
        && line.weather.is_none_or(|wanted| wanted == view.here.life.weather)
        && line.bait.is_none_or(|bait| held(view, bait) > 0) && tackle.holds(line.fish)
}
/// Expected net vendor col per hour, in thousandths, for catch lines known and
/// reachable now. A local stock quote discounts bites; a remote water's current
/// depletion is unknown, so its authored full stock is the planning estimate.
/// Grade payouts round before expectations, as the actual vendor payment does.
pub(in crate::agent) fn hour_worth(view: &Deliberation, content: &Content, water: &WaterDef) -> i64 { worth_with(view, content, &Tackle::of(view, content), water) }
fn worth_with(view: &Deliberation, content: &Content, tackle: &Tackle<'_>, water: &WaterDef) -> i64 {
    let rules=&content.angling;
    let (reached,shift)=(i64::from(tackle.reached),tackle.shift);
    let stock=view.here.life.waters.iter().find(|seen|seen.water==water.id).map_or(water.stock_per_day,|seen|seen.stock).min(water.stock_per_day);
    let bite=mul_div(tackle.skilled,i64::from(stock),i64::from(water.stock_per_day.max(1)));
    let hour=view.time.minute_of_day/60;
    let (mut total,mut paid)=(0i64,0i64);
    for line in water.catches.iter().filter(|line|knows_line(view,content,water,line)&&within_reach(view,tackle,line,hour)) {
        let rarity=content.items[line.fish.index()].rarity as i64;
        let weight=i64::from(line.weight)*1000+mul_div(i64::from(line.weight)*i64::from(rules.rare_shift)*rarity,reached,1000);
        let grade=u8::try_from((1+mul_div(reached-i64::from(line.min_proficiency),1,i64::from(rules.grade_step.max(1)))+shift).clamp(1,4)).expect("catch grade fits");
        let cash=|grade|{
            let base=i64::from(graded_worth(content,line.fish,grade));
            mul_div_wide(base,tackle.share,1000)
        };
        let mut worth=cash(grade)*(1000-i64::from(rules.grade_luck))+cash(grade+1)*i64::from(rules.grade_luck);
        if water.named_fish==Some(line.fish) {
            let strength=content.fish.iter().find(|fish|fish.item==line.fish).and_then(|fish|fish.strength).unwrap_or(0);
            let hold=(i64::from(rules.contest_even)+reached+shift*i64::from(rules.rod_pull)-i64::from(strength)).clamp(i64::from(rules.contest_floor),i64::from(rules.contest_cap));
            for _ in 0..rules.contest_rounds {worth=mul_div_wide(worth,hold,1000);}
        }
        // Every bite consumes its bait, even when a named fish escapes.
        let bait=line.bait.map_or(0,|bait|view.here.vendors.iter().flat_map(|vendor|&vendor.stock).filter(|quote|quote.kind==bait).map(|quote|quote.buy_price).min().unwrap_or(u32::from(content.items[bait.index()].buy_price)));
        worth-=i64::from(bait)*1000;
        total+=weight;paid+=weight*worth;
    }
    if total==0 {0} else {mul_div(mul_div(paid,1,total),bite,1000).max(0)}
}
/// Whether the great fish of a water could take this person's hook in the bout that
/// begins now: they are good enough, the sky is right, the hook is baited, the line can
/// hold it, and its hours come within the bout.
fn named_within_reach(view: &Deliberation, content: &Content, tackle: &Tackle<'_>, water: &WaterDef) -> bool {
    let Some(line) = water.named_fish.and_then(|named| water.catches.iter().find(|line| line.fish == named)) else { return false; };
    let hour = view.time.minute_of_day / 60;
    (0..=u32::from(bout_hours(content))).any(|ahead| within_reach(view, tackle, line, (hour + ahead) % 24))
}
/// The water most worth going to now, counting the walk there against the bout. With
/// `named` it is the nearest water whose great fish is within reach.
pub(in crate::agent) fn fishing_water<'c>(view: &Deliberation, content: &'c Content, named: bool) -> Option<&'c WaterDef> {
    view.fishing_water(named, || {
        let bout = i64::from(bout_hours(content)) * 60;
        let tackle = Tackle::of(view, content);
        // What a water is worth is asked before the way to it, which is dearer to find. The walk only takes from it, so once one
        // is found that beats the worth of the next, none after that need be reached for.
        let mut waters: Vec<_> = content.waters.iter().filter(|water| knows_water(view, content, water))
            .map(|water| (if named { i64::from(named_within_reach(view, content, &tackle, water)) } else { worth_with(view, content, &tackle, water) }, water))
            .filter(|(worth, _)| *worth > 0).collect();
        waters.sort_by_key(|(worth, _)| std::cmp::Reverse(*worth));
        let mut best: Option<(i64, std::cmp::Reverse<i64>, std::cmp::Reverse<WaterId>)> = None;
        for (worth, water) in waters {
            if best.is_some_and(|(rate, ..)| worth < rate) { break; }
            if risk(view, content, water.location) > 0 { continue; }
            let Some((_, walk)) = route(view, content, water.location) else { continue; };
            let walk = i64::from(walk);
            best = best.max(Some((mul_div_wide(worth, bout, bout + walk), std::cmp::Reverse(walk), std::cmp::Reverse(water.id))));
        }
        best.map(|(_, _, std::cmp::Reverse(water))| water)
    }).map(|water| &content.waters[water.index()])
}
/// Whether [`fishing_water`] would name one. Most people weigh the water every time they think and never go, so this
/// stops at the first that will do and leaves the reckoning of the best to whoever goes.
pub(in crate::agent) fn has_fishing_water(view: &Deliberation, content: &Content, named: bool) -> bool {
    view.any_fishing_water(named, || {
        let tackle = Tackle::of(view, content);
        content.waters.iter().any(|water| knows_water(view, content, water) && risk(view, content, water.location) <= 0
            && if named { named_within_reach(view, content, &tackle, water) } else { worth_with(view, content, &tackle, water) > 0 }
            && route(view, content, water.location).is_some())
    })
}
/// The water a day's work would be done at now: the one most worth going to, while the
/// working day lasts. Fishing for a living is the day's work, and stops with it.
pub(in crate::agent) fn working_water<'c>(view: &Deliberation, content: &'c Content) -> Option<&'c WaterDef> {
    if hours(view, content) != Hours::Work { return None; }
    fishing_water(view, content, false)
}
/// A bout at the best water of this place that still has fish in it today: a day's work
/// while the working day lasts, or with `named` a try for the water's great fish at
/// whatever hour it is within reach.
pub(in crate::agent) fn fish_here(view: &Deliberation, content: &Content, named: bool) -> Option<Action> {
    if !named && hours(view, content) != Hours::Work { return None; }
    let tackle = Tackle::of(view, content);
    view.here.life.waters.iter().filter(|seen| seen.stock > 0).map(|seen| &content.waters[seen.water.index()])
        .filter(|water| if named {named_within_reach(view,content,&tackle,water)} else {worth_with(view,content,&tackle,water)>0})
        .max_by_key(|water| (worth_with(view, content, &tackle, water), std::cmp::Reverse(water.id)))
        .map(|water| Action::Fish { water: water.id, hours: if named { bout_hours(content) } else { work_bout(view, content) } })
}
/// How many fish are in the pantry, and how many of them an angler would keep back for a cook.
fn creel(view: &Deliberation, content: &Content) -> (u32, u32) {
    view.me.larder.pantry.iter().filter(|entry| is_fish(content, entry.kind)).fold((0, 0), |(all, better), entry| {
        let qty = u32::from(entry.qty);
        (all + qty, better + if content.items[entry.kind.index()].rarity >= ItemRarity::Uncommon { qty } else { 0 })
    })
}
/// Whether the person has fished enough for now: the creel holds what an angler carries
/// to be sold, the pantry has no room for another kind of catch, no water here has a
/// fish left in it today, or the working day is over.
pub(in crate::agent) fn creel_full(view: &Deliberation, content: &Content) -> bool {
    creel(view, content).0 >= u32::from(content.angling.creel) || view.me.larder.pantry.len() >= a2_model::reckon::MAX_PANTRY || !view.here.life.waters.iter().any(|seen| seen.stock > 0)
        || hours(view, content) != Hours::Work
}
/// Whether the step an intention has come to works a line at a water the person is not
/// standing by. Something drew them away after the walk there was done, and the plan
/// no longer holds.
pub(in crate::agent) fn line_out_of_reach(view: &Deliberation, intention: &IntentionStatus) -> bool {
    matches!(intention.steps.get(usize::from(intention.step)), Some(BoundStep::Action(Action::Fish { water, .. }) | BoundStep::Repeat { action: Action::Fish { water, .. }, .. })
        if !view.here.life.waters.iter().any(|seen| seen.water == *water))
}
/// The nearest place outside the towns that the person knows of, has not searched and
/// would dare to: where a water nobody has found might be.
pub(in crate::agent) fn unsearched_place(view: &Deliberation, content: &Content) -> Option<LocationId> {
    if !content.waters.iter().any(|water| water.hidden) { return None; }
    view.known_locations(content).iter().map(|id| &content.locations[id.index()]).filter(|place| !place.safe && matches!(place.kind, LocationKind::Field | LocationKind::Labyrinth) && !content.is_retired(place.id))
        .filter(|place| !view.me.explored_locations.contains(&place.id) && risk(view, content, place.id) <= 0)
        .filter_map(|place| route(view, content, place.id).map(|(_, walk)| (walk, place.id))).min().map(|(_, place)| place)
}

/// Whether the person holds someone to be a cook: by what they are said to practise, or
/// by the trade they are said to follow.
fn cooks(view: &Deliberation, content: &Content, player: PlayerId) -> bool {
    let Some(cooking) = content.runtime.skill(SkillName::Cooking) else { return false; };
    belief(view, content, FactName::PlayerSkill, player.0, u32::from(cooking.0)).is_some_and(|held| held.value > 0)
        || occupation_of(view, player).is_some_and(|career| content.careers[career.index()].slot == Some(cooking))
}
/// A cook who is here to be sold to, the one most trusted first.
pub(in crate::agent) fn catch_buyer(view: &Deliberation, content: &Content) -> Option<PlayerId> {
    view.here.players.iter().map(|seen| seen.player).filter(|player| *player != view.me.id && cooks(view, content, *player))
        .min_by_key(|player| (std::cmp::Reverse(view.relationships.with(*player).map_or(0, |edge| edge.trust)), *player))
}
/// Where the nearest cook the person knows of is held to be.
pub(in crate::agent) fn catch_buyer_location(view: &Deliberation, content: &Content) -> Option<LocationId> {
    if catch_buyer(view, content).is_some() { return Some(view.me.location); }
    // Only someone the person knows has a place they were last seen in.
    view.relationships.iter().filter(|known| !known.dead && cooks(view, content, known.player)).filter_map(|known| known.seen).map(|seen| seen.at)
        .filter(|at| at.index() < content.locations.len())
        .filter_map(|at| route(view, content, at).map(|(_, walk)| (walk, at))).min().map(|(_, at)| at)
}
/// The fish in the pantry that nobody has been promised, the dearest lots first.
fn catch(view: &Deliberation, content: &Content) -> Vec<(a2_protocol::Graded, i64)> {
    assert!(view.me.larder.pantry.len()<=a2_model::reckon::MAX_PANTRY,"viewed pantry exceeds its capacity");
    let mut lots: Vec<_> = view.me.larder.pantry.iter().filter(|entry| is_fish(content, entry.kind) && super::wants::promised(view, entry.kind) == 0)
        .map(|entry| (entry.clone(), i64::from(graded_worth(content, entry.kind, entry.grade)) * i64::from(entry.qty))).collect();
    lots.sort_by_key(|(entry, worth)| (std::cmp::Reverse(*worth), entry.kind, entry.grade));
    lots
}
/// What the fish the person would carry to a cook now come to, in col at a vendor's
/// prices: nothing while there is still a creel to fill at the water they are by.
pub(in crate::agent) fn catch_for_buyer(view: &Deliberation, content: &Content) -> i64 {
    if !creel_full(view, content) { return 0; }
    catch(view, content).iter().take(usize::from(content.agent_scoring.fish_sale_lots)).map(|(_, worth)| *worth).sum()
}
/// The dearest of the catch for what an angler asks of a cook.
pub(in crate::agent) fn catch_offer(view: &Deliberation, content: &Content) -> Option<Proposal> {
    let lots: Vec<_> = catch(view, content).into_iter().take(usize::from(content.agent_scoring.fish_sale_lots)).collect();
    let worth: i64 = lots.iter().map(|(_, worth)| *worth).sum();
    let asked = u32::try_from(mul_div(worth, i64::from(content.angling.ask_premium), 1000)).ok().filter(|asked| *asked > 0)?;
    let give = Bundle { goods: lots.into_iter().map(|(entry, _)| Good::Graded { kind: entry.kind, grade: entry.grade, qty: entry.qty }).collect() };
    Some(Proposal::Exchange { give, want: Bundle { goods: vec![Good::Col { amount: asked }] }, at: view.me.location, window: window(view, content) })
}
/// What graded things are worth to the person: what a vendor pays for them, and more
/// for an ingredient coming to someone who cooks. Bait coming to an angler who wants it
/// is worth more than a shop would ask for it, by as much as an ingredient is to a cook.
pub(in crate::agent) fn graded_value(view: &Deliberation, content: &Content, kind: ItemKindId, grade: u8, qty: u16, incoming: bool) -> i64 {
    if incoming && bait_wanted(view, content, kind) { return mul_div(i64::from(content.items[kind.index()].buy_price) * i64::from(qty), i64::from(content.angling.cook_premium), 1000); }
    let worth = i64::from(graded_worth(content, kind, grade)) * i64::from(qty);
    let grown = content.garden.crops.iter().any(|crop| crop.item == kind);
    // A brewer is a customer for the makings of a brew as a cook is for what goes in a pot.
    let made_with = || skill(view, content, SkillName::Cooking).is_some() || crate::agent::craft::craft_keeps(view, content, kind) || grown && skill(view, content, SkillName::Mixing).is_some();
    if incoming && content.items[kind.index()].kind == ItemKind::Ingredient && made_with() { mul_div(worth, i64::from(content.angling.cook_premium), 1000) } else { worth }
}

/// Whether an angler wants more of a bait: they keep fewer by them than an angler keeps,
/// and a water they know of has a line that takes it which they are skilled enough to work.
pub(in crate::agent) fn bait_wanted(view: &Deliberation, content: &Content, kind: ItemKindId) -> bool {
    if !is_angler(view, content) || held(view, kind) >= u32::from(content.angling.bait_stock) { return false; }
    view.workable_bait(kind, || {
        let skill = proficiency(view, content);
        let Some(waters) = content.runtime.waters_taking_bait(kind, content.waters.len()) else {
            return content.waters.iter().any(|water| knows_water(view, content, water)
                && water.catches.iter().any(|line| line.bait == Some(kind) && skill >= i32::from(line.min_proficiency)));
        };
        waters.iter().any(|(water, least)| skill >= i32::from(*least) && knows_water(view, content, &content.waters[water.index()]))
    })
}
/// What someone who does not fish for a living does with bait in their pantry that no
/// shelf where they stand sells: they offer it to someone here they hold to be an angler,
/// as many as an angler keeps, for what a shop would ask if one sold it. One offer to a
/// person stands at a time.
fn bait_for_an_angler(view: &Deliberation, content: &Content) -> Option<Act> {
    let angler = content.runtime.career(CareerName::Angler)?;
    let on_a_shelf = |kind: ItemKindId| view.here.vendors.iter().any(|vendor| vendor.stock.iter().any(|stock| stock.kind == kind));
    let bait = view.me.larder.pantry.iter().filter(|entry| content.items[entry.kind.index()].kind == ItemKind::Ingredient
        && content.ingredients.iter().any(|raw| raw.item == entry.kind && raw.group == Some(FoodGroup::Bait))
        && !on_a_shelf(entry.kind)
        && content.waters.iter().any(|water| water.catches.iter().any(|line| line.bait == Some(entry.kind)))).min_by_key(|entry| (entry.kind, entry.grade))?;
    let asked = |to: PlayerId| view.commitments.iter().any(|plan| plan.proposer == view.me.id && plan.recipient == to && matches!(plan.proposal, Proposal::Exchange { .. }) && matches!(plan.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active));
    let buyer = view.here.players.iter().map(|seen| seen.player).filter(|player| *player != view.me.id && !asked(*player)
        && occupation_of(view, *player) == Some(angler)).min()?;
    let qty = bait.qty.min(content.angling.bait_stock);
    let price = content.items[bait.kind.index()].buy_price.checked_mul(u32::from(qty)).expect("bait price overflow");
    let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Graded { kind: bait.kind, grade: bait.grade, qty }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location, window: window(view, content) };
    (price > 0 && can_propose(view, content, buyer, &proposal)).then_some(Act::Propose { to: buyer, proposal, via: None })
}

/// Whether what the person means to do is work that brings something in: a hunt, a line,
/// a search, something made or mended.
pub(in crate::agent) fn plan_earns(view: &Deliberation, content: &Content) -> bool {
    view.mind.intention.as_ref().is_some_and(|intention| intention.steps.iter().skip(usize::from(intention.step)).any(|step| match step {
        BoundStep::Action(action) | BoundStep::Repeat { action, .. } => matches!(action, Action::Hunt { .. } | Action::Fish { .. } | Action::Stalk { .. } | Action::Explore | Action::FightBoss | Action::Make { .. } | Action::Repair { .. } | Action::WriteGuide { .. } | Action::CopyGuide { .. }),
        // Deferred work still describes what the route is for; binding it later does not make the plan idle.
        BoundStep::Pending {method,step,..}=>match content.methods[method.index()].steps[usize::from(*step)].operator {
            a2_content::StepOperator::Verb(verb)=>matches!(content.runtime.verb_name(verb),Some(VerbName::Hunt|VerbName::Fish|VerbName::Stalk|VerbName::Explore|VerbName::FightBoss|VerbName::Make|VerbName::Repair|VerbName::WriteGuide|VerbName::CopyGuide)),
            _=>false,
        },
        _=>false,
    }))
}

/// Someone hard up whose plan earns nothing works a line for their keep while the
/// working day lasts: at a water where they stand, or the one most worth walking to that
/// they dare. Whoever has a skill slot to spare takes fishing up in it, so that the work
/// comes to pay. It matters what the pack says earning one's keep does, and is weighed
/// against what they meant to do like anything that takes time.
fn for_their_keep(view: &Deliberation, content: &Content) -> Option<Candidate> {
    let score = i32::from(content.leisure.day.work_urge);
    if score == 0 || !means(view, content).hard_up() || hours(view, content) != Hours::Work || leads_company(view) || group_follower(view) || plan_earns(view,content)
        || view.me.fatigue >= content.tuning.fatigue_penalty_at || creel_full_away(view, content) { return None; }
    let action = match fish_here(view, content, false) {
        Some(bout) => bout,
        None => { let water = fishing_water(view, content, false).filter(|water| water.location != view.me.location)?; Action::Travel { to: route(view, content, water.location)?.0 } },
    };
    if !outweighs(view, content, score, &action) { return None; }
    let fishing = content.runtime.skill(SkillName::Fishing).filter(|_| skill(view, content, SkillName::Fishing).is_none() && matches!(action, Action::Fish { .. }));
    let slot = (0..2u8).find(|slot| !view.me.skills.iter().any(|held| held.slot == *slot));
    let acts = fishing.zip(slot).map(|(skill, slot)| Act::SetSkillSlot { slot, skill }).into_iter().collect();
    Some(Candidate { score, acts, action: Some(action) })
}
/// Whether the catch carried is as much as is taken to be sold, wherever the person stands.
fn creel_full_away(view: &Deliberation, content: &Content) -> bool {
    creel(view, content).0 >= u32::from(content.angling.creel) || view.me.larder.pantry.len() >= a2_model::reckon::MAX_PANTRY
}

/// Whoever carries a catch sells it where there is a vendor, unless they cook, and an
/// angler keeps the better fish back for a cook when they know of one, until those alone
/// would fill the creel; an angler keeps bait by them for the waters they fish; and
/// someone hard up works a line for their keep. A sale and bait are seen to in passing,
/// each mattering as little as any errand at a counter: a sale before the bait it pays for.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = Vec::new();
    if content.waters.is_empty() { return offered; }
    let angler = is_angler(view, content);
    if (angler || skill(view, content, SkillName::Cooking).is_none()) && let Some(vendor) = view.here.vendors.first() {
        let keeps_best = angler && creel(view, content).1 < u32::from(content.angling.creel) && catch_buyer_location(view, content).is_some();
        let mut sold: Vec<(ItemKindId, u32, i64)> = Vec::new();
        for entry in view.me.larder.pantry.iter().filter(|entry| is_fish(content, entry.kind)) {
            if keeps_best && content.items[entry.kind.index()].rarity >= ItemRarity::Uncommon { continue; }
            // What was promised to someone is kept for them.
            if super::wants::promised(view, entry.kind) > 0 { continue; }
            // What is carried loose of a kind is what a sale of that kind would take.
            if view.me.inventory.stacks(entry.kind) > 0 || view.me.inventory.unique_iter().any(|loose| loose.kind == entry.kind) { continue; }
            let worth = i64::from(graded_worth(content, entry.kind, entry.grade)) * i64::from(entry.qty);
            match sold.last_mut() { Some(lot) if lot.0 == entry.kind => { lot.1 += u32::from(entry.qty); lot.2 += worth; }, _ => sold.push((entry.kind, u32::from(entry.qty), worth)) }
        }
        sold.sort_by_key(|(kind, _, worth)| (std::cmp::Reverse(*worth), *kind));
        sold.truncate(usize::from(content.agent_scoring.fish_sale_lots));
        if sold.iter().any(|(_, _, worth)| *worth > 0) {
            let acts = sold.into_iter().map(|(item, qty, _)| Act::Sell { vendor: vendor.vendor, item, qty: u16::try_from(qty).expect("a pantry's count of one kind fits") }).collect();
            offered.push(Candidate { score: content.agent_scoring.sell_catch_priority, acts, action: None });
        }
    }
    if angler {
        // Bait for a line the angler could work, where it is on a shelf here.
        let wanted = u32::from(content.angling.bait_stock);
        let bait = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |stock| (vendor.vendor, stock)))
            .filter(|(_, stock)| bait_wanted(view, content, stock.kind)).min_by_key(|(vendor, stock)| (stock.buy_price, stock.kind, *vendor));
        if let Some((vendor, stock)) = bait {
            let qty = wanted - held(view, stock.kind);
            if stock.buy_price.saturating_mul(qty) <= uncommitted_col(view) {
                offered.push(Candidate { score: content.agent_scoring.buy_fishing_bait_priority, acts: vec![Act::Buy { vendor, item: stock.kind, qty: u16::try_from(qty).expect("a bait stock fits") }], action: None });
            }
        }
    } else if let Some(offer) = bait_for_an_angler(view, content) {
        offered.push(Candidate { score: content.agent_scoring.buy_fishing_bait_priority, acts: vec![offer], action: None });
    }
    offered.extend(for_their_keep(view, content));
    offered
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::fixtures::{decide, pack, prepared, view, zone_belief};
    use crate::view::AgentView;
    use a2_base::{Permille, Weather};
    use a2_content::*;
    use a2_protocol::*;

    const BANK: WaterId = WaterId(0);
    const POOL: WaterId = WaterId(1);
    const FIELD: LocationId = LocationId(1);
    const FISHING: SkillId = SkillId(3);
    const COOKING: SkillId = SkillId(4);
    const ANGLER: CareerId = CareerId(2);
    const MINNOW: ItemKindId = ItemKindId(0);
    const TROUT: ItemKindId = ItemKindId(1);
    const KING: ItemKindId = ItemKindId(2);
    const WORM: ItemKindId = ItemKindId(3);
    const ROD: ItemKindId = ItemKindId(4);
    const HIDDEN_WATER: FactKindId = FactKindId(3);
    const FISH_RISES: FactKindId = FactKindId(4);
    const PLAYER_SKILL: FactKindId = FactKindId(5);
    /// Someone the person knows, and nothing more of them.
    fn known(player: PlayerId) -> RelationshipStatus { RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, player, affinity: 0, trust: 0, respect: 0, familiarity: Permille::ONE, friend: false, memories: Vec::new(), seen: None, dead: false, occupation: None } }

    /// A bank at the nearer field with a minnow, a trout of the evening and a king who
    /// wants a worm, and a hidden pool beside it that holds only trout. The fixture's
    /// clock stands at six in the evening.
    fn waters() -> Content {
        let mut content = pack();
        for (name, kind, rarity, sell) in [("minnow", ItemKind::Ingredient, ItemRarity::Poor, 2), ("trout", ItemKind::Ingredient, ItemRarity::Uncommon, 20), ("king", ItemKind::Ingredient, ItemRarity::Epic, 2000), ("worm", ItemKind::Ingredient, ItemRarity::Common, 1), ("rod", ItemKind::Tool, ItemRarity::Uncommon, 40)] {
            content.items.push(ItemKindDef { id: ItemKindId(u16::try_from(content.items.len()).unwrap()), name: name.into(), kind, rarity, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: sell * 2, sell_price: sell, weapon_type: None, armor_slot: (kind == ItemKind::Armor).then_some(a2_base::ArmorSlot::Torso) });
        }
        for (item, named) in [(MINNOW, false), (TROUT, false), (KING, true)] { content.fish.push(FishDef { item, named, strength: named.then_some(600), lore: None}); }
        content.tools.push(ToolDef {fuel:None,burn_minutes:0, item: ROD, kind: ToolKind::Rod, grade_shift: 1, opens: Vec::new()});
        let line = |fish, weight, min_proficiency| CatchDef { fish, weight, min_proficiency, hours: None, weather: None, bait: None };
        content.waters.push(WaterDef { id: BANK, name: "bank".into(), location: FIELD, hidden: false, describe: String::new(), stock_per_day: 100, named_fish: Some(KING),
            catches: vec![line(MINNOW, 700, 0), CatchDef { hours: Some((17, 20)), ..line(TROUT, 200, 100) }, CatchDef { bait: Some(WORM), weather: Some(Weather::Fog), ..line(KING, 100, 500) }] });
        content.waters.push(WaterDef { id: POOL, name: "pool".into(), location: FIELD, hidden: true, describe: String::new(), stock_per_day: 20, named_fish: None, catches: vec![line(TROUT, 1000, 0)] });
        content.angling = AnglingDef { skill_gain: 12, empty_at_novice: 550, empty_at_master: 150, rare_shift: 400, grade_step: 150, grade_luck: 150, contest_rounds: 3, contest_even: 500, contest_floor: 50, contest_cap: 950, rod_pull: 60, find_base: 150,
            worth_by_grade: [700, 1000, 1300, 1700, 2500], cook_premium: 1500, ask_premium: 1200, bait_stock: 6, creel: 12 };
        content.tuning.fatigue_penalty_at = 700;
        for name in ["fishing", "cooking"] { content.skills.push(SkillDef { id: SkillId(u16::try_from(content.skills.len()).unwrap()), name: name.into() }); }
        for name in ["hidden-water", "fish-rises", "player-skill"] {
            content.facts.push(FactKindDef { id: FactKindId(u16::try_from(content.facts.len()).unwrap()), name: name.into(), args: vec![], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        }
        content.verbs.push(VerbDef { id: VerbId(2), name: "fish".into(), kind: VerbKind::Action, resolver: "fish".into(), describe: "Fish".into(), min_minutes: 60, max_minutes: 240, fatigue_per_hour: 15, learns: vec![], chronicles: vec![] });
        content.goals.push(GoalDef { id: GoalKindId(1), name: "work-the-water".into(), complete: "ongoing".into(), abandon_after_failures: 3, abandon_if: Vec::new(), methods: vec![MethodId(1)] });
        let step = |verb, selector: &str| StepDef { operator: StepOperator::Verb(VerbId(verb)), selector: Some(selector.into()), argument: None, until: None };
        content.methods.push(MethodDef {says: String::new(),  id: MethodId(1), name: "fish-the-best-water".into(), goal: GoalKindId(1), min_minutes: 60, considerations: vec![],
            steps: vec![step(0, "fishing-water"), StepDef { until: Some("creel-full".into()), ..step(2, "fishing-water") }, step(0, "nearest-safe-town")] });
        content.careers.push(CareerDef { id: ANGLER, name: "angler".into(), slot: Some(FISHING), goals: vec![(GoalKindId(1), 900)], considerations: vec![] ,settled:None});
        content
    }
    fn belief(kind: FactKindId, a: u32, b: u32, value: i32) -> BeliefStatus { BeliefStatus { fact: FactRef { kind, a, b }, value, ..zone_belief(0, 0) } }
    fn angler(proficiency: i32) -> Observation {
        let mut actor = view();
        actor.mind.career = Some(ANGLER);
        actor.me.skills.push(SkillStatus { slot: 1, skill: FISHING, proficiency: Permille::new(proficiency) });
        actor
    }
    fn at_the_field(mut actor: Observation) -> Observation {
        actor.me.location = FIELD; actor.here.location = FIELD; actor.here.inn = None;
        actor.here.routes = vec![RouteStatus {fee:0, to: LocationId(0), minutes: 20 }];
        actor.here.life.waters = vec![WaterHere { water: BANK, stock: 100 }];
        actor
    }
    fn fish(kind: ItemKindId, grade: u8, qty: u16) -> Graded { Graded { kind, grade, qty } }
    fn asked<R>(actor: &Observation, content: &Content, ask: impl FnOnce(&Deliberation, &Content) -> R) -> R {
        let content = prepared(content);
        ask(&Deliberation::new(&AgentView::from_observation(actor), &content), &content)
    }

    #[test]
    fn economy_fishing_values_the_observed_stock_and_integer_graded_payout() {
        let mut content=waters();
        content.angling.grade_luck=0;
        content.waters[BANK.index()].catches=vec![CatchDef {fish:MINNOW,weight:1000,min_proficiency:0,hours:None,weather:None,bait:None}];
        let mut actor=at_the_field(angler(0));
        let worth=|actor:&Observation,content:&Content|asked(actor,content,|view,content|hour_worth(view,content,&content.waters[BANK.index()]));
        assert_eq!(worth(&actor,&content),450,"a novice gets a bite in forty-five percent of full-stock hours, paying one col for a grade-I two-col fish");
        actor.here.life.waters[0].stock=50;
        assert_eq!(worth(&actor,&content),225,"a half-stock quote halves bite chance");
        actor.here.life.waters[0].stock=0;
        assert_eq!(worth(&actor,&content),0,"an observed empty water is not an income source");
        actor.here.life.waters[0].stock=100;
        content.items[MINNOW.index()].sell_price=1;
        assert_eq!(worth(&actor,&content),0,"rounding a grade-I one-col fish pays zero; listed value is not earnings");
        content.items[MINNOW.index()].sell_price=5;
        assert_eq!(worth(&actor,&content),1350,"the revised five-col fish pays three whole col at grade I before the bite probability is applied");
    }

    #[test]
    fn economy_fishing_normalizes_table_weights_and_charges_consumed_bait() {
        let mut content=waters();content.angling.grade_luck=0;
        content.items[MINNOW.index()].sell_price=10;
        content.waters[BANK.index()].catches=vec![CatchDef {fish:MINNOW,weight:1000,min_proficiency:0,hours:None,weather:None,bait:Some(WORM)}];
        let mut actor=at_the_field(angler(0));
        actor.me.larder.pantry.push(fish(WORM,1,1));
        actor.beliefs.push(belief(FISH_RISES,u32::from(BANK.0),u32::from(MINNOW.0),1));
        let worth=|content:&Content|asked(&actor,content,|view,content|hour_worth(view,content,&content.waters[BANK.index()]));
        assert_eq!(worth(&content),2250,"a seven-col catch less two-col bait, in forty-five percent of hours");
        content.waters[BANK.index()].catches[0].weight=1;
        content.waters[BANK.index()].catches.push(CatchDef {fish:TROUT,weight:999,min_proficiency:1,hours:None,weather:None,bait:None});
        assert_eq!(worth(&content),2250,"the sole reachable line has the same conditional payout when the rest of the normalized table requires more skill");
        content.items[MINNOW.index()].sell_price=2;
        assert_eq!(worth(&content),0,"the one-col catch does not cover two-col bait");
    }

    #[test]
    fn a_water_is_worth_what_the_person_knows_it_holds_and_a_hidden_one_only_once_they_are_told_of_it() {
        let content = waters();
        let mut actor = angler(200);
        let best = |actor: &Observation| asked(actor, &content, |view, content| { let any = has_fishing_water(view, content, false); let best = fishing_water(view, content, false); assert_eq!(any, best.is_some(), "whether there is one agrees with which it is"); best.map(|water| water.id) });
        let worth = |actor: &Observation, water: WaterId| asked(actor, &content, |view, content| hour_worth(view, content, &content.waters[water.index()]));
        assert_eq!(best(&actor), Some(BANK));
        assert_eq!(worth(&actor, BANK), 1060, "only the minnow is plain: nobody has shown them the evening trout");
        actor.beliefs.push(belief(FISH_RISES, 0, u32::from(TROUT.0), 1));
        assert_eq!(worth(&actor, BANK), 2761);
        actor.time.minute_of_day = 12 * 60;
        assert_eq!(worth(&actor, BANK), 1060, "and it rises only in the evening");
        actor.me.skills[1].proficiency = Permille::new(50);
        actor.time.minute_of_day = 18 * 60;
        assert_eq!(worth(&actor, BANK), 540, "nor for a beginner");
        // The pool is richer, and nowhere until its whereabouts are known.
        assert_eq!(worth(&actor, POOL), 7003);
        assert_eq!(best(&actor), Some(BANK));
        actor.beliefs.push(belief(HIDDEN_WATER, u32::from(POOL.0), 0, 1));
        assert_eq!(best(&actor), Some(POOL));
        // A place they would not dare go to holds no water for them.
        actor.beliefs.iter_mut().find(|held| held.fact == zone_belief(1, 0).fact).unwrap().value = 9;
        assert_eq!(best(&actor), None);
    }

    #[test]
    fn the_great_fish_is_within_reach_only_for_the_skilled_under_its_sky_with_its_bait() {
        let content = waters();
        let reach = |actor: &Observation| asked(actor, &content, |view, content| { let any = has_fishing_water(view, content, true); let best = fishing_water(view, content, true); assert_eq!(any, best.is_some(), "whether there is one agrees with which it is"); best.map(|water| water.id) });
        let mut actor = angler(600);
        actor.here.life.weather = Weather::Fog;
        actor.me.larder.pantry.push(fish(WORM, 1, 2));
        assert_eq!(reach(&actor), Some(BANK));
        for spoil in [|actor: &mut Observation| actor.me.skills[1].proficiency = Permille::new(499), |actor: &mut Observation| actor.here.life.weather = Weather::Clear, |actor: &mut Observation| actor.me.larder.pantry.clear()] {
            let mut lacking = actor.clone(); spoil(&mut lacking);
            assert_eq!(reach(&lacking), None);
        }
        // Bait carried loose is bait.
        actor.me.larder.pantry.clear();
        actor.me.inventory.push(InventoryEntry { item: None, kind: WORM, qty: 1, plus: 0, durability: 0, grade: 0 });
        assert_eq!(reach(&actor), Some(BANK));
    }

    #[test]
    fn packed_fish_lot_limit_changes_sales_and_the_offered_bundle() {
        let mut content=waters();let mut actor=angler(200);
        actor.me.larder.pantry=vec![fish(MINNOW,2,5),fish(TROUT,3,2)];
        actor.here.vendors.push(VendorStatus {vendor:VendorId(0),stock:vec![],buyback:vec![],services:vec![]});
        let sales=|actor:&Observation,content:&Content|decide(actor,content).acts.into_iter().filter(|act|matches!(act,Act::Sell {..})).count();
        assert_eq!(sales(&actor,&content),2);
        content.agent_scoring.fish_sale_lots=1;
        assert_eq!(sales(&actor,&content),1);
        let one=asked(&actor,&content,catch_offer).unwrap();
        assert!(matches!(one,Proposal::Exchange {give,..} if give.goods.len()==1));
        content.agent_scoring.fish_sale_lots=0;
        assert_eq!(sales(&actor,&content),0);assert!(asked(&actor,&content,catch_offer).is_none());
        assert_eq!(asked(&actor,&content,catch_for_buyer),0);
    }

    #[test]
    fn an_angler_walks_to_the_water_fishes_a_bout_and_sells_the_catch_in_passing() {
        let content = waters();
        let mut actor = angler(200);
        actor.mind = crate::agent::fixtures::review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: FIELD });
        // At the water, a bout as long as the verb allows.
        let mut there = at_the_field(actor.clone());
        there.mind = crate::agent::fixtures::review(&there, &content);
        assert_eq!(decide(&there, &content).action, Action::Fish { water: BANK, hours: 4 });
        there.here.life.waters[0].stock = 0;
        there.mind.intention = None;
        assert!(!matches!(decide(&there, &content).action, Action::Fish { .. }), "a water fished out for the day is left alone");
        // Back in town with a catch, it is sold to the vendor there: all of a kind at once, the dearest kinds first.
        actor.me.larder.pantry = vec![fish(MINNOW, 1, 3), fish(MINNOW, 2, 1), fish(TROUT, 2, 2), fish(WORM, 1, 6)];
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![], buyback: vec![], services: vec![] });
        assert_eq!(decide(&actor, &content).acts.iter().filter(|act| matches!(act, Act::Sell { .. })).cloned().collect::<Vec<_>>(),
            [Act::Sell { vendor: VendorId(0), item: TROUT, qty: 2 }, Act::Sell { vendor: VendorId(0), item: MINNOW, qty: 4 }], "bait is not catch");
        // Knowing of a cook, they keep the better fish back for them.
        actor.beliefs.push(belief(PLAYER_SKILL, 7, u32::from(COOKING.0), 300));
        actor.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, seen: Some(Sighting { at: LocationId(0), time: a2_base::SimTime::ZERO }), ..known(PlayerId(7)) });
        assert_eq!(decide(&actor, &content).acts.iter().filter(|act| matches!(act, Act::Sell { .. })).cloned().collect::<Vec<_>>(), [Act::Sell { vendor: VendorId(0), item: MINNOW, qty: 4 }]);
        // Once the better fish alone would fill the creel there is no keeping them back.
        actor.me.larder.pantry.push(fish(TROUT, 3, 10));
        assert_eq!(decide(&actor, &content).acts.iter().filter(|act| matches!(act, Act::Sell { .. })).cloned().collect::<Vec<_>>(),
            [Act::Sell { vendor: VendorId(0), item: TROUT, qty: 12 }, Act::Sell { vendor: VendorId(0), item: MINNOW, qty: 4 }]);
        // Someone who does not fish for a living sells what they caught too, and keeps nothing back for a cook; someone who cooks keeps it all.
        actor.mind.career = Some(CareerId(0));
        actor.me.larder.pantry.pop();
        assert_eq!(decide(&actor, &content).acts.iter().filter(|act| matches!(act, Act::Sell { .. })).cloned().collect::<Vec<_>>(),
            [Act::Sell { vendor: VendorId(0), item: TROUT, qty: 2 }, Act::Sell { vendor: VendorId(0), item: MINNOW, qty: 4 }]);
        actor.me.skills.push(SkillStatus { slot: 0, skill: COOKING, proficiency: Permille::new(100) });
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Sell { .. })));
    }

    /// The same waters under a day with a shape: work until six, night from eleven to
    /// six, three days of a bunk at ten kept back, and earning one's keep worth 3,000.
    fn shaped() -> Content {
        let mut content = waters();
        content.locations[0].inn_price = 10;
        content.leisure.evening_from = 1080;
        content.leisure.day = a2_content::DayDef { wake: 360, night_from: 1380, late_per_level: 0, night_urge: 3000, work_urge: 3000, keep_days: 3, meals_a_day: 2 };
        content
    }

    #[test]
    fn fishing_for_a_living_is_the_days_work_and_stops_with_it() {
        let content = shaped();
        let mut there = at_the_field(angler(200));
        there.time.minute_of_day = 600;
        let bout = |there: &Observation| asked(there, &content, |view, content| fish_here(view, content, false));
        assert_eq!(bout(&there), Some(Action::Fish { water: BANK, hours: 4 }), "a bout as long as the verb allows");
        there.time.minute_of_day = 990;
        assert_eq!(bout(&there), Some(Action::Fish { water: BANK, hours: 2 }), "an hour and a half before the evening: no longer than the day has left");
        assert!(!asked(&there, &content, creel_full));
        // The evening finds the line out of the water, the catch on its way to town, and no water worth walking to.
        there.time.minute_of_day = 1080;
        assert_eq!((bout(&there), asked(&there, &content, creel_full), asked(&there, &content, |view, content| working_water(view, content).map(|water| water.id))), (None, true, None));
        assert_eq!(asked(&there, &content, |view, content| fishing_water(view, content, false).map(|water| water.id)), Some(BANK), "though they still know where they would fish");
        // The great fish is tried for at whatever hour it is within reach.
        let mut master = at_the_field(angler(600));
        master.time.minute_of_day = 1400;
        master.here.life.weather = Weather::Fog;
        master.me.larder.pantry.push(fish(WORM, 1, 2));
        assert_eq!(asked(&master, &content, |view, content| fish_here(view, content, true)), Some(Action::Fish { water: BANK, hours: 4 }));
    }

    #[test]
    fn someone_hard_up_whose_plan_earns_nothing_works_a_line_for_their_keep() {
        let content = shaped();
        let offered = |actor: &Observation| asked(actor, &content, candidates);
        // Thirty col keep three days of a bunk: with less, someone by a water in working hours puts a line in, and takes the skill up in a slot they have to spare.
        let mut actor = at_the_field(view());
        actor.time.minute_of_day = 600;
        actor.me.col = 30;
        assert_eq!(offered(&actor), [], "not hard up");
        actor.me.col = 29;
        let work = Candidate { score: 3000, acts: vec![Act::SetSkillSlot { slot: 1, skill: FISHING }], action: Some(Action::Fish { water: BANK, hours: 4 }) };
        assert_eq!(offered(&actor), std::slice::from_ref(&work));
        assert_eq!(decide(&actor, &content).action, Action::Fish { water: BANK, hours: 4 });
        actor.me.skills.push(SkillStatus { slot: 1, skill: FISHING, proficiency: Permille::ZERO });
        assert_eq!(offered(&actor), [Candidate { acts: Vec::new(), ..work.clone() }]);
        // Not in the evening, not when tired out, not with a creel to carry in, not following another, and not when what they meant to do is work already.
        for spoil in [|actor: &mut Observation| actor.time.minute_of_day = 1080, |actor: &mut Observation| actor.me.fatigue = 700, |actor: &mut Observation| actor.me.larder.pantry.push(fish(MINNOW, 1, 12)),
            |actor: &mut Observation| actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: PlayerId(4), members: vec![PlayerId(0), PlayerId(4)], next_action: None }),
            |actor: &mut Observation| actor.mind.intention = Some(plan(BoundStep::Action(Action::Hunt { hours: 2 }), 100))] {
            let mut other = actor.clone(); spoil(&mut other);
            assert_eq!(offered(&other), []);
        }
        // What they meant to do is weighed against it.
        actor.mind.intention = Some(plan(BoundStep::Action(Action::Travel { to: LocationId(2) }), 3001));
        assert_eq!(offered(&actor), []);
        actor.mind.intention = Some(plan(BoundStep::Action(Action::Travel { to: LocationId(2) }), 3000));
        assert_eq!(offered(&actor).len(), 1);
        // From town they walk to the water most worth it that they dare.
        let mut townsman = view();
        townsman.time.minute_of_day = 600;
        townsman.me.col = 5;
        assert_eq!(offered(&townsman), [Candidate { score: 3000, acts: Vec::new(), action: Some(Action::Travel { to: FIELD }) }]);
        townsman.beliefs.iter_mut().find(|held| held.fact == zone_belief(1, 0).fact).unwrap().value = 9;
        assert_eq!(offered(&townsman), [], "a field they would not dare is no place to earn a living");
    }

    #[test]
    fn earning_work_after_a_pending_route_is_not_displaced_by_subsistence_fishing() {
        let content=shaped();
        let mut actor=at_the_field(view());actor.time.minute_of_day=600;actor.me.col=5;
        let mut intention=plan(BoundStep::Action(Action::Travel {to:LocationId(2)}),100);
        intention.steps.push(BoundStep::Pending {method:MethodId(0),step:1,goal:GoalKindId(0),target:8});
        actor.mind.intention=Some(intention);
        assert!(asked(&actor,&content,candidates).is_empty(),"the authored hunt after this route already earns the person's keep");
        actor.mind.intention.as_mut().unwrap().steps[1]=BoundStep::Pending {method:MethodId(0),step:0,goal:GoalKindId(0),target:8};
        assert_eq!(asked(&actor,&content,candidates).len(),1,"travel alone is not earning work");
        actor.mind.intention.as_mut().unwrap().steps[0]=BoundStep::Action(Action::Hunt {hours:1});
        actor.mind.intention.as_mut().unwrap().step=1;
        assert_eq!(asked(&actor,&content,candidates).len(),1,"a completed earning step does not promise future income");
    }
    #[test]
    fn bait_nobody_sells_is_offered_to_an_angler_by_whoever_carries_it_and_is_worth_more_to_them_than_its_price() {
        let mut content = waters();
        content.ingredients.push(a2_content::IngredientDef { item: WORM, group: Some(a2_content::FoodGroup::Bait), from: a2_content::Origin::Shop(None)});
        let offered = |actor: &Observation| asked(actor, &content, candidates);
        // A hunter with worms in their pantry, and someone here they hold to be an angler.
        let mut hunter = view();
        hunter.me.larder.pantry.push(fish(WORM, 2, 9));
        hunter.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(7), level: 2, weapon: None, missing_parts: Vec::new(), party: None, raid: None });
        assert_eq!(offered(&hunter), [], "nobody here is known to fish for a living");
        hunter.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, occupation: Some(ANGLER), ..known(PlayerId(7)) });
        let found = offered(&hunter);
        let [Candidate { acts, action: None, .. }] = &found[..] else { panic!("an offer in passing: {found:?}") };
        let [Act::Propose { to: PlayerId(7), proposal: proposal @ Proposal::Exchange { give, want, .. }, via: None }] = &acts[..] else { panic!("to the angler: {acts:?}") };
        assert_eq!((&give.goods, &want.goods), (&vec![Good::Graded { kind: WORM, grade: 2, qty: 6 }], &vec![Good::Col { amount: 12 }]), "as many as an angler keeps, at what a shop would ask");
        // Not where a shelf sells it, and not by someone who fishes for a living themself.
        let mut sold = hunter.clone();
        sold.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: WORM, buy_price: 2, sell_price: 1 }], buyback: vec![], services: vec![] });
        assert_eq!(offered(&sold), []);
        // To an angler with a line for it and few by them it is worth half again its price; to anyone else, its price.
        let value = |actor: &Observation| asked(actor, &content, |view, content| crate::agent::bundle_value_for(view, content, give, true));
        let mut wanting = angler(600);
        assert_eq!((value(&wanting), value(&view())), (18, 6), "and to anyone else what a vendor would pay");
        wanting.me.larder.pantry.push(fish(WORM, 1, 6));
        assert_eq!(value(&wanting), 6, "with a stock of it already, no more than that");
        assert!(asked(&angler(600), &content, |view, content| crate::agent::proposal_value(view, content, proposal)) > 0, "the angler gains by the exchange");
    }

    fn plan(step: BoundStep, utility: i32) -> IntentionStatus {
        IntentionStatus { goal: 0, method: MethodId(0), step: 0, steps: [step].into(), last_step_at: a2_base::SimTime::ZERO, assumptions: [].into(), utility, started: a2_base::SimTime::ZERO, protected_until: a2_base::SimTime::ZERO, failures: 0, reasons: [].into() }
    }

    #[test]
    fn an_angler_fishes_bout_after_bout_until_the_creel_is_full_or_the_water_is_out() {
        let content = waters();
        let mut there = at_the_field(angler(200));
        there.mind = crate::agent::fixtures::review(&there, &content);
        let bout = Action::Fish { water: BANK, hours: 4 };
        assert_eq!(decide(&there, &content).action, bout);
        let after_a_bout = |there: &mut Observation| {
            there.time.minute_of_day += 240;
            there.last_outcome = Some(ActionOutcome { action: bout.clone(), minutes: 240, encounters_won: 0, damage_taken: 0, remedies_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
            there.mind = crate::agent::fixtures::review(there, &content);
        };
        there.me.larder.pantry = vec![fish(MINNOW, 1, 11), fish(WORM, 1, 30)];
        after_a_bout(&mut there);
        assert_eq!(decide(&there, &content).action, bout, "eleven fish are not yet a creel, and bait is not fish");
        let full = |there: &Observation| asked(there, &content, creel_full);
        assert!(!full(&there));
        // A twelfth fills it, and the catch is carried to town.
        there.me.larder.pantry[0].qty = 12;
        assert!(full(&there));
        after_a_bout(&mut there);
        assert_eq!(decide(&there, &content).action, Action::Travel { to: LocationId(0) });
        // So does a pantry with no room for another kind, and a water with nothing left in it today.
        let mut crowded = there.clone();
        crowded.me.larder.pantry = (0..u16::try_from(a2_model::reckon::MAX_PANTRY).unwrap()).map(|kind| fish(ItemKindId(100 + kind), 1, 1)).collect();
        assert!(full(&crowded));
        let mut emptied = there.clone();
        emptied.me.larder.pantry.clear();
        assert!(!full(&emptied));
        emptied.here.life.waters[0].stock = 0;
        assert!(full(&emptied));
    }

    #[test]
    fn a_plan_to_fish_does_not_outlast_being_drawn_away_from_the_water() {
        let content = waters();
        let mut there = at_the_field(angler(200));
        there.mind = crate::agent::fixtures::review(&there, &content);
        assert_eq!(decide(&there, &content).action, Action::Fish { water: BANK, hours: 4 });
        // Something takes them to town with the bout still planned.
        let mut drawn = there.clone();
        drawn.me.location = LocationId(0); drawn.here = view().here;
        drawn.time.minute_of_day += 20;
        let (mind, cause) = crate::agent::fixtures::review_with_cause(&drawn, &content);
        assert_eq!(cause, crate::agent::ReviewCause::AssumptionBroken);
        drawn.mind = mind;
        assert_eq!(decide(&drawn, &content).action, Action::Travel { to: FIELD }, "and the walk to the water is made again");
        // Standing by the water, the same plan holds.
        there.time.minute_of_day += 20;
        assert_eq!(crate::agent::fixtures::review_with_cause(&there, &content).1, crate::agent::ReviewCause::Retained);
    }

    #[test]
    fn an_angler_keeps_bait_for_a_line_they_could_work() {
        let content = waters();
        let mut actor = angler(600);
        actor.here.vendors.push(VendorStatus { vendor: VendorId(0), stock: vec![VendorStock { kind: WORM, buy_price: 2, sell_price: 1 }, VendorStock { kind: ROD, buy_price: 80, sell_price: 40 }], buyback: vec![], services: vec![] });
        let bought = |actor: &Observation| decide(actor, &content).acts.into_iter().filter(|act| matches!(act, Act::Buy { .. })).collect::<Vec<_>>();
        assert_eq!(bought(&actor), [Act::Buy { vendor: VendorId(0), item: WORM, qty: 6 }]);
        actor.me.larder.pantry.push(fish(WORM, 1, 4));
        assert_eq!(bought(&actor), [Act::Buy { vendor: VendorId(0), item: WORM, qty: 2 }]);
        actor.me.inventory.push(InventoryEntry { item: None, kind: WORM, qty: 2, plus: 0, durability: 0, grade: 0 });
        assert_eq!(bought(&actor), [], "what is carried loose is counted too");
        actor.me.inventory.clear(); actor.me.col = 3;
        assert_eq!(bought(&actor), [], "and none is bought that cannot be paid for");
        actor.me.col = 100; actor.me.skills[1].proficiency = Permille::new(400);
        assert_eq!(bought(&actor), [], "nor for a fish still beyond them");
    }

    #[test]
    fn a_cook_counts_fish_at_more_than_an_angler_asks_and_anyone_else_at_what_a_vendor_pays() {
        let content = waters();
        let mut seller = angler(300);
        seller.me.larder.pantry = vec![fish(MINNOW, 2, 5), fish(TROUT, 3, 2), fish(WORM, 1, 9)];
        let offer = asked(&seller, &content, catch_offer).expect("there is a catch to offer");
        // Two good trout at 26 and five fair minnows at 2: 62 col at a vendor, and a fifth more asked.
        let Proposal::Exchange { give, want, .. } = &offer else { panic!("a catch is offered in exchange") };
        assert_eq!(give.goods, [Good::Graded { kind: TROUT, grade: 3, qty: 2 }, Good::Graded { kind: MINNOW, grade: 2, qty: 5 }]);
        assert_eq!(want.goods, [Good::Col { amount: 74 }]);
        assert_eq!(asked(&seller, &content, catch_for_buyer), 62);
        // By a water with fish in it and a creel half full, the catch is not yet for carrying to anyone.
        let mut fishing = at_the_field(seller.clone());
        assert_eq!(asked(&fishing, &content, catch_for_buyer), 0);
        fishing.me.larder.pantry[0].qty = 12;
        assert!(asked(&fishing, &content, catch_for_buyer) > 62);
        let value = |actor: &Observation, incoming| asked(actor, &content, |view, content| crate::agent::bundle_value_for(view, content, give, incoming));
        let mut cook = view();
        assert_eq!((value(&seller, false), value(&cook, true)), (62, 62));
        cook.me.skills.push(SkillStatus { slot: 1, skill: COOKING, proficiency: Permille::new(200) });
        assert_eq!(value(&cook, true), 93, "half again to someone who will cook it");
        assert_eq!(value(&cook, false), 62);
        // The angler finds the cook by what they are known to practise, where they are.
        seller.here.players.push(PerceivedPlayer {mark:Default::default(),rank:None,spouse:None,gender:a2_base::Gender::Man,age:20,group:None, asked_turnback:false,nerve_band:0, hurt: Default::default(), player: PlayerId(7), level: 2, weapon: None, missing_parts: Vec::new(), party: None, raid: None });
        let buyer = |actor: &Observation| asked(actor, &content, |view, content| (catch_buyer(view, content), catch_buyer_location(view, content)));
        assert_eq!(buyer(&seller), (None, None));
        seller.beliefs.push(belief(PLAYER_SKILL, 7, u32::from(COOKING.0), 200));
        assert_eq!(buyer(&seller), (Some(PlayerId(7)), Some(LocationId(0))));
        seller.here.players.clear();
        assert_eq!(buyer(&seller), (None, None), "a cook gone nobody knows where cannot be walked to");
        seller.relationships.push(RelationshipStatus {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0, seen: Some(Sighting { at: LocationId(2), time: a2_base::SimTime::ZERO }), ..known(PlayerId(7)) });
        seller.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(2), a: 0, b: 2 }, value: 30, ..zone_belief(0, 0) });
        assert_eq!(buyer(&seller), (None, Some(LocationId(2))));
    }
}
