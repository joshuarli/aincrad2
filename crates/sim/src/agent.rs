//! Subjective utility planning with persistent careers, goals and intentions.

use a2_base::fixed::{mul_div, mul_pm};
use a2_base::ids::*;
use a2_base::time::{MINUTES_PER_DAY, MINUTES_PER_HOUR, T0_MINUTE_OF_DAY};
use a2_base::{Permille, SimTime};
use a2_content::registry::MAX_INTENTION_STEPS;
use a2_content::{ConsiderationArgument, Content, ItemKind, StepDef, StepOperator, WeightedConsideration};
use a2_protocol::*;
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;

pub const MAX_DECISION_BELIEF_USES: usize = 4;

/// Only facts used by an executed decision branch are eligible causal evidence.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DecisionBeliefUse {
    pub decision_maker: PlayerId,
    pub fact: FactRef,
    pub value: i32,
}

/// A trace is regenerated from the subjective observation; it stores no world state.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DecisionTrace {
    pub careers: Vec<CandidateScore>,
    pub methods: Vec<CandidateScore>,
    pub proposals: Vec<ProposalScore>,
    pub obligations: Vec<ObligationScore>,
    pub retention: Option<RetentionScore>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CandidateScore {
    pub id: u16,
    pub goal: Option<u8>,
    pub utility: i32,
    pub allowed: bool,
    pub terms: Vec<Reason>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ProposalScore {
    pub message: MessageId,
    pub utility: i32,
    pub accept: bool,
    pub terms: Vec<Reason>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ObligationScore {
    pub commitment: CommitmentId,
    pub keep: i32,
    pub alternative: i32,
    pub due: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RetentionScore {
    pub method: MethodId,
    pub current: i32,
    pub best_alternative: i32,
    pub inertia: i32,
    pub protected: bool,
    pub assumptions_valid: bool,
    pub retained: bool,
}

/// What one deliberation has already worked out about its own observation.
///
/// A review or a decision asks the same subjective questions over and over: how far is
/// that place, do I know it exists, how dangerous do I believe it is, where would I
/// train. Each answer depends only on the observation and the pack, and both are
/// borrowed here for as long as the answers are kept, so nothing kept can go stale and
/// nothing has to be invalidated. It is working memory for one call: never stored, never
/// part of any state, and it reads nothing an observation does not hold.
pub(crate) struct Deliberation<'a> {
    observation: &'a Observation,
    content: &'a Content,
    routes: OnceCell<Vec<Option<(u32, LocationId)>>>,
    known: OnceCell<Vec<bool>>,
    dangers: OnceCell<Vec<Option<i32>>>,
    risks: OnceCell<Vec<OnceCell<i32>>>,
    frontier: OnceCell<Option<LocationId>>,
    training_zone: OnceCell<Option<LocationId>>,
    /// By whether the safest zone was asked for.
    hunting_zone: [OnceCell<Option<LocationId>>; 2],
    /// By whether the town must hold tavern sessions.
    safe_town: [OnceCell<Option<LocationId>>; 2],
}

impl<'a> Deliberation<'a> {
    pub(crate) fn new(observation: &'a Observation, content: &'a Content) -> Self {
        Deliberation { observation, content, routes: OnceCell::new(), known: OnceCell::new(), dangers: OnceCell::new(), risks: OnceCell::new(),
            frontier: OnceCell::new(), training_zone: OnceCell::new(), hunting_zone: [OnceCell::new(), OnceCell::new()], safe_town: [OnceCell::new(), OnceCell::new()] }
    }
    /// Answers are kept for the pack the deliberation was opened with and no other.
    fn same_pack(&self, content: &Content) { assert!(std::ptr::eq(self.content, content), "a deliberation answers for one pack"); }
    fn shortest_routes(&self, content: &Content) -> &[Option<(u32, LocationId)>] { self.same_pack(content); self.routes.get_or_init(|| shortest_routes(self.observation, content)) }
    fn known_locations(&self, content: &Content) -> &[bool] { self.same_pack(content); self.known.get_or_init(|| known_locations_table(self.observation, content)) }
    fn zone_dangers(&self, content: &Content) -> &[Option<i32>] { self.same_pack(content); self.dangers.get_or_init(|| zone_dangers_table(self.observation, content)) }
    fn risks(&self, content: &Content) -> &[OnceCell<i32>] { self.same_pack(content); self.risks.get_or_init(|| vec![OnceCell::new(); content.locations.len()]) }
}

impl std::ops::Deref for Deliberation<'_> {
    type Target = Observation;
    fn deref(&self) -> &Observation { self.observation }
}

fn assumptions_valid(view: &Observation, intention: &IntentionStatus) -> bool {
    intention.assumptions.iter().all(|a| view.beliefs.iter().any(|b| b.fact == a.fact && b.value == a.value && b.confidence >= a.confidence_min))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ReviewCause {
    Retained,
    Initial,
    CareerChanged,
    Failure,
    AssumptionBroken,
    GoalCompleted,
    MethodCompleted,
    Voluntary,
    Emergency,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum GoalTransition {
    Adopted(GoalStatus),
    Achieved(GoalStatus),
    Abandoned(GoalStatus),
}

fn now(view: &Observation) -> SimTime {
    SimTime(view.time.day.checked_mul(MINUTES_PER_DAY).expect("simulation clock overflow")
        .checked_add(view.time.minute_of_day).expect("simulation clock overflow")
        .checked_sub(T0_MINUTE_OF_DAY).expect("clock precedes simulation start"))
}

fn trait_value(view: &Observation, name: &str) -> i32 {
    view.mind.traits.iter().find(|t| t.kind.name == name)
        .map_or(0, |t| i32::from(t.value.get()))
}

fn fact_kind(content: &Content, name: &str) -> Option<FactKindId> {
    content.facts.iter().find(|f| f.name == name && !content.is_retired(f.id)).map(|f| f.id)
}

fn belief<'a>(view: &'a Observation, content: &Content, name: &str, a: u32, b: u32) -> Option<&'a BeliefStatus> {
    let kind = fact_kind(content, name)?;
    view.beliefs.iter().find(|f| f.fact.kind == kind && f.fact.a == a && f.fact.b == b)
}

fn knows_location(view: &Deliberation, content: &Content, id: LocationId) -> bool {
    match view.known_locations(content).get(id.index()) { Some(known) => *known, None => knows_location_directly(view, content, id) }
}

fn knows_location_directly(view: &Observation, content: &Content, id: LocationId) -> bool {
    id == view.me.location.id || view.here.routes.iter().any(|r| r.to.id == id)
        || belief(view, content, "location-exists", u32::from(id.0), 0).is_some_and(|b| b.value != 0 && b.confidence.get() >= content.tuning.assumption_confidence)
        || fact_kind(content, "route").is_some_and(|kind| view.beliefs.iter().any(|belief| belief.fact.kind == kind && belief.value > 0
            && belief.confidence.get() >= content.tuning.assumption_confidence && (belief.fact.a == u32::from(id.0) || belief.fact.b == u32::from(id.0))))
}

/// `knows_location_directly` for every location of the pack in one pass over the beliefs.
fn known_locations_table(view: &Observation, content: &Content) -> Vec<bool> {
    let count = content.locations.len();
    let mut known = vec![false; count];
    let mut mark = |id: u32| if let Some(slot) = usize::try_from(id).ok().and_then(|index| known.get_mut(index)) { *slot = true; };
    mark(u32::from(view.me.location.id.0));
    for r in &view.here.routes { mark(u32::from(r.to.id.0)); }
    let threshold = content.tuning.assumption_confidence;
    // Only the first belief about a place's existence speaks for it, as a lookup would find it.
    if let Some(kind) = fact_kind(content, "location-exists") {
        let mut answered = vec![false; count];
        for b in view.beliefs.iter().filter(|b| b.fact.kind == kind && b.fact.b == 0) {
            let Some(seen) = usize::try_from(b.fact.a).ok().and_then(|index| answered.get_mut(index)) else { continue };
            if std::mem::replace(seen, true) { continue; }
            if b.value != 0 && b.confidence.get() >= threshold { mark(b.fact.a); }
        }
    }
    if let Some(kind) = fact_kind(content, "route") {
        for b in view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value > 0 && b.confidence.get() >= threshold) { mark(b.fact.a); mark(b.fact.b); }
    }
    known
}

fn zone_danger(view: &Deliberation, content: &Content, id: LocationId) -> Option<i32> {
    match view.zone_dangers(content).get(id.index()) { Some(danger) => *danger, None => zone_danger_directly(view, content, id) }
}

fn zone_danger_directly(view: &Observation, content: &Content, id: LocationId) -> Option<i32> {
    belief(view, content, "zone-danger", u32::from(id.0), 0)
        .filter(|b| b.confidence.get() >= content.tuning.assumption_confidence).map(|b| b.value)
}

/// `zone_danger_directly` for every location of the pack in one pass over the beliefs.
fn zone_dangers_table(view: &Observation, content: &Content) -> Vec<Option<i32>> {
    let count = content.locations.len();
    let mut dangers = vec![None; count];
    let Some(kind) = fact_kind(content, "zone-danger") else { return dangers };
    let mut answered = vec![false; count];
    for b in view.beliefs.iter().filter(|b| b.fact.kind == kind && b.fact.b == 0) {
        let Some(index) = usize::try_from(b.fact.a).ok().filter(|index| *index < count) else { continue };
        if std::mem::replace(&mut answered[index], true) { continue; }
        if b.confidence.get() >= content.tuning.assumption_confidence { dangers[index] = Some(b.value); }
    }
    dangers
}

/// Route knowledge is read from perception and beliefs, including public routes.
/// The content graph supplies identities only; its hidden edges cannot reveal a path.
fn route(view: &Deliberation, content: &Content, target: LocationId) -> Option<(LocationId, u32)> {
    let start = view.me.location.id;
    if target == start { return Some((start, 0)); }
    let (first, cost) = view.shortest_routes(content).get(target.index()).copied().flatten().map(|(cost, first)| (first, cost))?;
    Some((first, cost))
}

/// Every believed shortest way from where the observer stands, in one search: per
/// location, the travel minutes and the first step. A location is answered with what the
/// search held when it reached that location, least minutes first and then least
/// location id, and of equally short ways the one whose first step has the least id.
fn shortest_routes(view: &Observation, content: &Content) -> Vec<Option<(u32, LocationId)>> {
    let start = view.me.location.id;
    let mut known = Vec::<(LocationId, LocationId, u32)>::new();
    for r in &view.here.routes { known.push((start, r.to.id, u32::from(r.minutes))); }
    if let Some(kind) = fact_kind(content, "route") {
        for b in view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value > 0 && b.confidence.get() >= content.tuning.assumption_confidence) {
            if let (Ok(a), Ok(z)) = (u16::try_from(b.fact.a), u16::try_from(b.fact.b)) {
                known.push((LocationId(a), LocationId(z), u32::try_from(b.value).expect("positive route duration")));
            }
        }
    }
    known.sort_unstable();
    known.dedup();
    let mut costs = vec![None::<(u32, LocationId)>; content.locations.len()];
    let mut reached = vec![None::<(u32, LocationId)>; content.locations.len()];
    let mut visited = vec![false; content.locations.len()];
    if start.index() >= costs.len() { return reached; }
    costs[start.index()] = Some((0, start));
    loop {
        let Some(current) = costs.iter().enumerate().filter(|(i, value)| !visited[*i] && value.is_some())
            .min_by_key(|(i, value)| (value.expect("filtered").0, *i)).map(|(i, _)| LocationId(u16::try_from(i).expect("location ID fits"))) else { return reached; };
        let (cost, first) = costs[current.index()].expect("reachable node");
        // The answer for a place is fixed when the search arrives there; a later equal
        // way through a place already left never replaces it.
        reached[current.index()] = Some((cost, first));
        visited[current.index()] = true;
        for &(a, b, minutes) in &known {
            let next = if a == current { b } else if b == current { a } else { continue };
            if next.index() >= costs.len() { continue; }
            let next_cost = cost.checked_add(minutes).expect("route cost overflow");
            let next_first = if current == start { next } else { first };
            let candidate = (next_cost, next_first);
            if costs[next.index()].is_none_or(|old| candidate < old) { costs[next.index()] = Some(candidate); }
        }
    }
}

pub fn travel_minutes(view: &Observation, content: &Content, target: LocationId) -> Option<u32> {
    let view = &Deliberation::new(view, content);
    route(view, content, target).map(|(_, minutes)| minutes)
}

fn hunting_zone(view: &Deliberation, content: &Content, safest: bool) -> Option<LocationId> {
    *view.hunting_zone[usize::from(safest)].get_or_init(|| {
        content.locations.iter().filter(|l| !content.is_retired(l.id) && !l.safe && l.kind != a2_content::LocationKind::Boss && knows_location(view, content, l.id))
            .filter_map(|l| {
                let danger = zone_danger(view, content, l.id)?;
                let distance = route(view, content, l.id)?.1;
                if risk(view, content, l.id) > 0 { return None; }
                let merit = if safest { -danger } else { -(danger - i32::from(view.me.level) - 1).abs() };
                Some((l.id, merit, distance))
            }).min_by_key(|(id, merit, distance)| (-*merit, *distance, *id)).map(|(id, _, _)| id)
    })
}

fn training_share(view: &Deliberation, content: &Content, location: LocationId) -> Option<u16> {
    let highest = view.me.party.as_ref().filter(|party| !party.suspended).map_or(view.me.level, |party| {
        view.here.players.iter().filter(|player| party.members.iter().any(|member| member.id == player.player.id))
            .map(|player| player.level).chain(std::iter::once(view.me.level)).max().expect("own level supplied")
    });
    let danger = zone_danger(view, content, location)?;
    Some(content.tuning.xp_danger.iter().filter(|(gap, _)| i32::from(*gap) <= danger - i32::from(highest))
        .map(|(_, share)| *share).next_back().unwrap_or(0))
}

fn training_zone(view: &Deliberation, content: &Content) -> Option<LocationId> {
    *view.training_zone.get_or_init(|| {
        content.locations.iter().filter(|location| !location.safe && location.kind != a2_content::LocationKind::Boss && !content.is_retired(location.id))
            .filter_map(|location| {
                let share = training_share(view, content, location.id)?;
                if share == 0 || risk(view, content, location.id) > 0 { return None; }
                route(view, content, location.id).map(|(_, minutes)| (std::cmp::Reverse(share), minutes, location.id))
            }).min().map(|(_, _, location)| location)
    })
}

// A location's existence does not establish that a nearby stranger knows its
// danger. Advertised stock and remembered sources provide supplier evidence.
fn information_supply(view: &Deliberation, content: &Content) -> Option<(PlayerId, FactRef)> {
    let kind = fact_kind(content, "zone-danger")?;
    content.locations.iter().filter(|location| !location.safe && !content.is_retired(location.id) && knows_location(view, content, location.id))
        .filter(|location| zone_danger(view, content, location.id).is_none())
        .flat_map(|location| {
            let fact = FactRef { kind, a: u32::from(location.id.0), b: 0 };
            view.here.players.iter().filter(|player| player.player.id != view.me.id).filter_map(move |player| {
                let supplier = player.player.id;
                let remembered = view.beliefs.iter().any(|belief| belief.fact == fact && match &belief.source {
                    BeliefSource::Told { source } => source.id == supplier,
                    BeliefSource::Guide { author, .. } => author.id == supplier,
                    _ => false,
                });
                let advertised = view.inbox.iter().any(|message| message.from.id == supplier && matches!(&message.content,
                    MessageContent::Proposal(Proposal::Exchange { give, .. }) if give.goods.iter().any(|good| matches!(good, Good::Fact { fact: offered } if *offered == fact))));
                if !remembered && !advertised { return None; }
                route(view, content, location.id).map(|(_, minutes)| (minutes, supplier, fact.clone()))
            })
        }).min_by_key(|(minutes, supplier, fact)| (*minutes, fact.a, *supplier)).map(|(_, supplier, fact)| (supplier, fact))
}

fn safe_town(view: &Deliberation, content: &Content, tavern: bool) -> Option<LocationId> {
    *view.safe_town[usize::from(tavern)].get_or_init(|| {
        content.locations.iter().filter(|l| !content.is_retired(l.id) && l.safe && (!tavern || !l.tavern_sessions.is_empty()) && knows_location(view, content, l.id))
            .filter_map(|l| route(view, content, l.id).map(|(_, distance)| (distance, l.id)))
            .min().map(|(_, id)| id)
    })
}

fn risk(view: &Deliberation, content: &Content, location: LocationId) -> i32 {
    if content.locations[location.index()].safe { return -1000; }
    *view.risks(content)[location.index()].get_or_init(|| {
        let estimate = zone_danger(view, content, location).unwrap_or_else(|| {
            // A safe origin says nothing about an unknown wilderness destination. Longer
            // unobserved journeys add uncertainty to the lowest known wilderness danger.
            let baseline = content.locations.iter().filter(|place| !place.safe)
                .filter_map(|place| zone_danger(view, content, place.id)).filter(|danger| *danger > 0)
                .min().unwrap_or(i32::from(view.me.level));
            let minutes = route(view, content, location).map_or(i32::MAX, |(_, minutes)| score_input(i64::from(minutes)));
            let uncertainty = content.curves.iter().find(|curve| curve.name == "uncertainty-danger-by-travel-minutes")
                .expect("unknown route uncertainty curve exists").curve.eval(minutes);
            baseline.checked_add(uncertainty).expect("subjective danger overflow")
        });
        let tolerance = content.curves.iter().find(|curve| curve.name == "risk-levels-by-boldness")
            .expect("risk tolerance curve exists").curve.eval(trait_value(view, "boldness"));
        (estimate - i32::from(view.me.level) - tolerance).checked_mul(1000).expect("risk score overflow")
    })
}

/// New waypoints come before revisiting explored zones, even when a waypoint is a town.
/// Town travel reveals onward public routes without requiring a wilderness action.
fn frontier(view: &Deliberation, content: &Content) -> Option<LocationId> {
    *view.frontier.get_or_init(|| {
        let visited = |id| view.me.visited_locations.iter().any(|location| location.id == id);
        let explored = |id| view.me.explored_locations.iter().any(|location| location.id == id);
        content.locations.iter().filter(|l| !content.is_retired(l.id) && l.kind != a2_content::LocationKind::Boss && knows_location(view, content, l.id))
            .filter(|l| !l.safe || !visited(l.id))
            .filter(|l| risk(view, content, l.id) <= 0)
            .filter(|l| !(l.id == view.me.location.id && view.last_outcome.as_ref().is_some_and(|outcome| matches!(outcome.action, Action::Explore))))
            .filter_map(|l| route(view, content, l.id).map(|(_, distance)| (explored(l.id), distance, visited(l.id), zone_danger(view, content, l.id).is_some(), l.id)))
            .min().map(|(_, _, _, _, id)| id)
    })
}

fn skill_id(content: &Content, argument: Option<&str>) -> Option<SkillId> {
    let name = argument?;
    content.skills.iter().find(|s| s.name == name && !content.is_retired(s.id)).map(|s| s.id)
}

/// Preserve trained slots where possible; equal proficiency ends at ascending slot.
fn skill_slot(view: &Observation, skill: SkillId) -> Option<u8> {
    if view.me.skills.iter().any(|s| s.skill.id == skill) { return None; }
    for slot in 0..2 { if !view.me.skills.iter().any(|s| s.slot == slot) { return Some(slot); } }
    view.me.skills.iter().min_by_key(|s| (s.proficiency, s.slot)).map(|s| s.slot)
}

fn best_smith(view: &Observation, content: &Content) -> Option<PlayerId> {
    let smith = content.careers.iter().find(|c| c.name == "smith")?.id;
    let kind = fact_kind(content, "player-occupation")?;
    view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value == i32::from(smith.0))
        .filter_map(|b| {
            let id = PlayerId(b.fact.a);
            if id == view.me.id { return None; }
            if belief(view, content, "player-alive", id.0, 0).is_some_and(|f| f.value == 0) { return None; }
            let rel = view.relationships.iter().find(|r| r.player.id == id);
            Some((id, rel.map_or(0, |r| i32::from(r.trust) + i32::from(r.respect))))
        }).min_by_key(|(id, score)| (-*score, *id)).map(|(id, _)| id)
}

fn npc_smith_location(view: &Deliberation, content: &Content) -> Option<LocationId> {
    content.vendors.iter().filter(|vendor| vendor.smith && !content.is_retired(vendor.id) && knows_location(view, content, vendor.location))
        .filter_map(|vendor| route(view, content, vendor.location).map(|(_, distance)| (distance, vendor.location, vendor.id)))
        .min().map(|(_, location, _)| location)
}

fn material_seller(view: &Observation, content: &Content) -> Option<PlayerId> {
    let hunter = content.careers.iter().find(|career| career.name == "hunter" && !content.is_retired(career.id)).map(|career| career.id);
    view.here.players.iter().filter(|player| player.player.id != view.me.id)
        .min_by_key(|player| {
            let occupation = belief(view, content, "player-occupation", player.player.id.0, 0);
            let hunter = hunter.is_some_and(|id| occupation.is_some_and(|b| b.value == i32::from(id.0)));
            let trust = view.relationships.iter().find(|edge| edge.player.id == player.player.id).map_or(0, |edge| edge.trust);
            (!hunter, std::cmp::Reverse(trust), std::cmp::Reverse(player.level), player.player.id)
        }).map(|player| player.player.id)
}

fn material_price(view: &Observation, content: &Content, kind: ItemKindId) -> u32 {
    belief(view, content, "market-price", u32::from(kind.0), 0).and_then(|quote| u32::try_from(quote.value).ok())
        .unwrap_or(u32::from(content.items[kind.index()].buy_price))
}

fn upgrade_deficit(view: &Observation, content: &Content) -> u32 {
    let plus = view.me.weapon.as_ref().map_or(1, |weapon| u16::from(weapon.plus) + 1);
    content.upgrades.iter().find(|recipe| recipe.plus == plus).map_or(0, |recipe| recipe.needs.iter().map(|(kind, required)| {
        let owned = view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>();
        u32::from(*required).saturating_sub(owned)
    }).sum())
}

fn missing_upgrade_material(view: &Observation, content: &Content) -> Option<ItemKindId> {
    let plus = view.me.weapon.as_ref().map_or(1, |weapon| u16::from(weapon.plus) + 1);
    let recipe = content.upgrades.iter().find(|recipe| recipe.plus == plus)?;
    recipe.needs.iter().find(|(kind, required)| view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>() < u32::from(*required)).map(|(kind, _)| *kind)
}

// A familiar hunting zone does not establish a source for a different material.
// Gathering requires a positive, confident yield belief and a feasible route.
fn material_zone(view: &Deliberation, content: &Content, kind: ItemKindId) -> Option<LocationId> {
    fact_kind(content, "zone-material").and_then(|fact| view.beliefs.iter()
        .filter(|belief| belief.fact.kind == fact && belief.fact.b == u32::from(kind.0) && belief.value > 0 && belief.confidence.get() >= content.tuning.assumption_confidence)
        .filter_map(|belief| {
            let location = LocationId(u16::try_from(belief.fact.a).ok()?);
            if location.index() >= content.locations.len() || risk(view, content, location) > 0 { return None; }
            route(view, content, location).map(|(_, minutes)| (std::cmp::Reverse(belief.value), minutes, location))
        }).min().map(|(_, _, location)| location))
}

fn information_gain(view: &Deliberation, content: &Content, location: LocationId) -> i32 {
    let safe = content.locations[location.index()].safe;
    let examined = if safe { view.me.visited_locations.iter().any(|visited| visited.id == location) }
        else { view.me.explored_locations.iter().any(|explored| explored.id == location) };
    if !examined || !safe && zone_danger(view, content, location).is_none() { 1000 } else { 0 }
}

fn friend(view: &Observation) -> Option<PlayerId> {
    view.relationships.iter().filter(|r| r.friend && r.affinity > 0)
        .min_by_key(|r| (-r.affinity, r.player.id)).map(|r| r.player.id)
}

fn known_page_vendor(view: &Deliberation, content: &Content) -> Option<LocationId> {
    let page = content.items.iter().find(|item| item.kind == ItemKind::Page && !content.is_retired(item.id))?.id;
    if view.here.vendors.iter().any(|vendor| vendor.stock.iter().any(|quote| quote.kind.id == page && quote.buy_price <= uncommitted_col(view))) { return Some(view.me.location.id); }
    let kind = fact_kind(content, "vendor-price")?;
    view.beliefs.iter().filter(|belief| belief.fact.kind == kind && belief.fact.b == u32::from(page.0) && belief.confidence.get() >= content.tuning.assumption_confidence)
        .filter_map(|belief| {
            let price = u32::try_from(belief.value).ok()?;
            let location = LocationId(u16::try_from(belief.fact.a).ok()?);
            if price > uncommitted_col(view) || location.index() >= content.locations.len() { return None; }
            route(view, content, location).map(|(_, distance)| (distance, price, location))
        }).min().map(|(_, _, location)| location)
}

fn owned_armor_defense(view: &Observation, content: &Content) -> u16 {
    view.me.inventory.iter().filter(|entry| entry.item.is_some() && content.items[entry.kind.id.index()].kind == ItemKind::Armor)
        .map(|entry| content.items[entry.kind.id.index()].defense)
        .chain(view.me.armor.iter().map(|armor| content.items[armor.kind.id.index()].defense)).max().unwrap_or(0)
}

// Known prices and routes identify a supplier; the actor's own equipment sets
// the improvement. An unequipped owned coat already meets that preparation need.
fn armor_supply(view: &Deliberation, content: &Content) -> Option<(LocationId, ItemKindId, u16)> {
    let owned = owned_armor_defense(view, content);
    let affordable = uncommitted_col(view);
    let candidate = |location: LocationId, kind: ItemKindId, price: u32| {
        let item = content.items.get(kind.index())?;
        if location.index() >= content.locations.len() || content.is_retired(location) || content.is_retired(kind) || item.kind != ItemKind::Armor || item.defense <= owned || price > affordable { return None; }
        route(view, content, location).map(|(_, minutes)| (location, kind, item.defense - owned, price, minutes))
    };
    let mut supplies: Vec<_> = view.here.vendors.iter().flat_map(|vendor| &vendor.stock)
        .filter_map(|quote| candidate(view.me.location.id, quote.kind.id, quote.buy_price)).collect();
    if let Some(prices) = fact_kind(content, "vendor-price") {
        supplies.extend(view.beliefs.iter().filter(|belief| belief.fact.kind == prices && belief.confidence.get() >= content.tuning.assumption_confidence)
            .filter_map(|belief| {
                let location = LocationId(u16::try_from(belief.fact.a).ok()?);
                if location == view.me.location.id { return None; }
                candidate(location, ItemKindId(u16::try_from(belief.fact.b).ok()?), u32::try_from(belief.value).ok()?)
            }));
    }
    supplies.into_iter().min_by_key(|(location, kind, gain, price, minutes)| (std::cmp::Reverse(*gain), *minutes, *price, *location, *kind))
        .map(|(location, kind, gain, _, _)| (location, kind, gain))
}

// Recruitment and continued company use the actor's own relationship;
// later positive interactions can restore willingness after a refusal.
pub(crate) fn willing_to_party(view: &Observation, target: PlayerId) -> bool {
    view.relationships.iter().find(|edge|edge.player.id==target)
        .is_none_or(|edge|i32::from(edge.trust)+i32::from(edge.affinity)>=0)
}

fn party_invite_available(view: &Observation, target: PlayerId) -> bool {
    target != view.me.id && view.me.raid.is_none()
        && view.me.party.as_ref().is_none_or(|party| !party.suspended && party.members.len() < 6 && !party.members.iter().any(|member| member.id == target))
        && view.here.players.iter().any(|player| player.player.id == target && player.party.is_none() && player.raid.is_none())
        && !view.commitments.iter().any(|commitment| matches!(commitment.proposal, Proposal::PartyInvite)
            && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
            && (commitment.proposer.id == target || commitment.recipient.id == target))
}

fn raid_attendance(view: &Observation, boss: BossId) -> Option<&CommitmentStatus> {
    view.commitments.iter().filter(|commitment| commitment.proposal == (Proposal::RaidSignup { boss })
        && matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        && commitment.window.as_ref().is_some_and(|window| now(view) < window.end)
        && commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id
            && obligation.duty == ObligationDuty::Attend && obligation.state == ObligationState::Pending))
        .min_by_key(|commitment| commitment.id)
}

// A known meeting is joinable through an available conversation channel and a
// subjective route that reaches the appointment before its advertised start.
fn joinable_raid_meeting(view: &Deliberation, content: &Content, boss: BossId) -> Option<(PlayerId, LocationId)> {
    if view.me.raid.is_some() || raid_attendance(view, boss).is_some() { return None; }
    let organizer = belief(view, content, "raid-organizer", u32::from(boss.0), 0)
        .filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)?;
    let to = PlayerId(u32::try_from(organizer.value).ok()?);
    if to == view.me.id || !view.relationships.iter().find(|edge| edge.player.id == to).is_none_or(|edge| edge.trust >= 0)
        || !view.here.players.iter().any(|player| player.player.id == to)
            && !view.relationships.iter().any(|edge| edge.player.id == to && edge.friend)
        || belief(view, content, "player-alive", to.0, 0).is_some_and(|belief| belief.value == 0 && belief.confidence.get() >= content.tuning.assumption_confidence)
        || !can_propose(view, content, to, &Proposal::RaidSignup { boss }) { return None; }
    let kind = fact_kind(content, "raid-meeting")?;
    view.beliefs.iter().filter(|belief| belief.fact.kind == kind && belief.fact.a == u32::from(boss.0)
        && belief.confidence.get() >= content.tuning.assumption_confidence)
        .filter_map(|belief| {
            let start = u32::try_from(belief.value).ok()?;
            let at = LocationId(u16::try_from(belief.fact.b).ok()?);
            let (_, minutes) = route(view, content, at)?;
            if now(view).0 >= start || minutes > start - now(view).0 { return None; }
            Some((start, at))
        }).min().map(|(_, at)| (to, at))
}

// Organizers need their own complete boss route before recruiting for that trip.
// Both planned and opportunistic announcements yield to a reachable trusted
// meeting; an existing attendance obligation also prevents competing pledges.
pub(crate) fn can_announce_raid(view: &Deliberation, content: &Content, boss: BossId) -> bool {
    let room = content.bosses[boss.index()].location;
    commitment_slots_used(view) < 8 && view.me.raid.is_none() && u16::from(view.me.level) >= content.tuning.raid_min_level
        && knows_location(view, content, room) && route(view, content, room).is_some()
        && raid_attendance(view, boss).is_none() && joinable_raid_meeting(view, content, boss).is_none()
}

fn location_selector(view: &Deliberation, content: &Content, name: &str) -> Option<LocationId> {
    match name {
        "known-armor-vendor-location" => armor_supply(view, content).map(|(location, _, _)| location),
        "best-hunting-zone" => hunting_zone(view, content, false),
        "best-training-zone" => training_zone(view, content),
        "safest-hunting-zone" => hunting_zone(view, content, true),
        "nearest-safe-town" => safe_town(view, content, false),
        "known-npc-smith-location" => npc_smith_location(view, content),
        "known-page-vendor-location" => known_page_vendor(view, content),
        "tavern" => safe_town(view, content, true),
        "frontier-target" => frontier(view, content),
        "upgrade-material-zone" => material_zone(view, content, missing_upgrade_material(view, content)?),
        "quest-material-zone" => {
            let quest = view.me.quests.iter().filter(|quest| quest.accepted && !quest.completed && !quest_ready(view, quest)).min_by_key(|quest| quest.quest.id)?;
            material_zone(view, content, quest.needs.kind.id)
        }
        "best-known-smith-location" => {
            let id = best_smith(view, content)?;
            let b = belief(view, content, "player-location", id.0, 0)?;
            u16::try_from(b.value).ok().map(LocationId)
        }
        "quest-for" => {
            let active = view.me.quests.iter().filter(|quest| quest.accepted && !quest.completed)
                .filter_map(|quest| route(view, content, quest.location.id).map(|(_, minutes)| (minutes, quest.quest.id, quest.location.id))).min();
            if let Some((_, _, location)) = active { return Some(location); }
            content.quests.iter().filter(|q| !content.is_retired(q.id) && knows_location(view, content, q.location) && (view.here.quest_givers.iter().any(|known| known.quest.id == q.id) || belief(view, content, "quest-available", u32::from(q.location.0), u32::from(q.id.0)).is_some_and(|b| b.value != 0)))
            .filter_map(|q| route(view, content, q.location).map(|(_, distance)| (distance, q.location, q.id)))
            .min().map(|(_, location, _)| location)
        },
        "friend-to-accompany" => {
            let id = friend(view)?;
            if view.here.players.iter().any(|p| p.player.id == id) { return Some(view.me.location.id); }
            belief(view, content, "player-location", id.0, 0).and_then(|b| u16::try_from(b.value).ok().map(LocationId))
        }
        "boss-room" => content.bosses.iter().filter(|b| knows_location(view, content, b.location)).map(|b| b.location).min(),
        "own-raid-boss-room" => {
            let boss = &content.bosses[view.me.raid.as_ref()?.boss.id.index()];
            knows_location(view, content, boss.location).then_some(boss.location)
        },
        "raid-meeting" => {
            let kind = fact_kind(content, "raid-meeting")?;
            view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value >= i32::try_from(now(view).0).expect("clock fits score"))
                .min_by_key(|b| (b.value, b.fact.b)).and_then(|b| u16::try_from(b.fact.b).ok().map(LocationId))
        }
        unknown => panic!("unregistered location selector {unknown}"),
    }
}

fn ratio(value: u32, maximum: u32) -> i32 {
    i32::try_from(mul_div(i64::from(value), 1000, i64::from(maximum.max(1)))).expect("status fraction fits")
}

pub(crate) fn input(view: &Deliberation, content: &Content, name: &str, argument: Option<&ConsiderationArgument>) -> i32 {
    match name {
        "armor-upgrade-available" => if armor_supply(view, content).is_some() { 1000 } else { 0 },
        "armor-defense-gain" => armor_supply(view, content).map_or(0, |(_, _, gain)| i32::from(gain)),
        "trait" => {
            let Some(ConsiderationArgument::Trait(id)) = argument else { panic!("trait input requires a trait argument"); };
            view.mind.traits.iter().find(|t| t.kind.id == *id).map_or(0, |t| i32::from(t.value.get()))
        },
        "needs-training-for-frontier" => if frontier(view, content).is_none() && training_zone(view, content).is_some()
            && content.locations.iter().any(|location| !location.safe && location.kind != a2_content::LocationKind::Boss && knows_location(view, content, location.id)
                && information_gain(view, content, location.id) > 0 && route(view, content, location.id).is_some() && risk(view, content, location.id) > 0) { 1000 } else { 0 },
        "needs-new-training-zone" => if training_zone(view, content).is_none() { 1000 } else { 0 },
        "believed-training-danger-minus-risk-tolerance" => training_zone(view, content).map_or(1000, |location| risk(view, content, location)),
        "frontier-information-gain" => frontier(view, content).map_or(0, |location| information_gain(view, content, location)),
        "known-zone-information-gain" => hunting_zone(view, content, false).map_or(0, |location| information_gain(view, content, location)),
        "raid-level-gap" => i32::from(content.tuning.raid_min_level.saturating_sub(u16::from(view.me.level))),
        "raid-level-ready" => if u16::from(view.me.level) >= content.tuning.raid_min_level { 1000 } else { 0 },
        "formed-raid-member" => if view.me.raid.is_some() { 1000 } else { 0 },
        "upgrade-material-deficit" => i32::try_from(upgrade_deficit(view, content)).expect("material deficit fits input"),
        "upgrade-material-source-unavailable" => if missing_upgrade_material(view, content).is_some_and(|kind| material_zone(view, content, kind).is_none()) { 1000 } else { 0 },
        "weapon-upgrade-possible" => {
            let plus = view.me.weapon.as_ref().map_or(1, |weapon| u16::from(weapon.plus) + 1);
            if content.upgrades.iter().any(|recipe| recipe.plus == plus) { 1000 } else { 0 }
        }
        "level" => i32::from(view.me.level),
        "hp-fraction" => ratio(view.me.hp, view.me.hp_max),
        "fatigue" => i32::from(view.me.fatigue),
        "wallet" => score_input(i64::from(view.me.col)),
        "weapon-plus" => view.me.weapon.as_ref().map_or(0, |w| i32::from(w.plus)),
        "weapon-durability" => view.me.weapon.as_ref().map_or(0, |w| i32::from(w.durability)),
        "proficiency" => argument.and_then(|a| match a { ConsiderationArgument::Skill(id) => Some(*id), _ => None }).and_then(|id| view.me.skills.iter().find(|s| s.skill.id == id)).map_or(0, |s| i32::from(s.proficiency.get())),
        "can-slot" => i32::from(argument.is_some_and(|a| matches!(a, ConsiderationArgument::Skill(id) if !content.is_retired(*id)))) ,
        "slot-switch-cost" => argument.and_then(|a| match a { ConsiderationArgument::Skill(id) => Some(*id), _ => None }).and_then(|id| skill_slot(view, id)).and_then(|slot| view.me.skills.iter().find(|s| s.slot == slot)).map_or(0, |s| i32::from(s.proficiency.get())),
        "days-in-career" => i32::try_from(view.time.day.saturating_sub(view.mind.career_since.day())).expect("elapsed days fit"),
        "believed-zone-danger" => match argument {
            Some(ConsiderationArgument::Location(id)) => zone_danger(view, content, *id).unwrap_or(0),
            None => hunting_zone(view, content, false).and_then(|l| zone_danger(view, content, l)).unwrap_or(0),
            _ => panic!("zone danger requires a location argument"),
        },
        "believed-frontier-danger-minus-risk-tolerance" => frontier(view, content).map_or(1000, |l| risk(view, content, l)) ,
        "believed-zone-danger-minus-risk-tolerance" => hunting_zone(view, content, false).and_then(|l| zone_danger(view, content, l))
            .map_or(1000, |d| (d - i32::from(view.me.level)) * 100 - trait_value(view, "boldness")),
        "knows-location" => {
            let Some(ConsiderationArgument::Location(id)) = argument else { panic!("location input requires a location argument"); };
            i32::from(knows_location(view, content, *id))
        },
        "knows-npc-smith" => i32::from(npc_smith_location(view, content).is_some()),
        "known-smith-count" => {
            let Some(kind) = fact_kind(content, "player-occupation") else { return 0; };
            let Some(smith) = content.careers.iter().find(|c| c.name == "smith") else { return 0; };
            i32::try_from(view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value == i32::from(smith.id.0)).count()).expect("bounded beliefs")
        }
        "unsold-valuable-facts" => i32::try_from(view.beliefs.iter().filter(|b| content.facts[b.fact.kind.index()].price > 0 && b.confidence.get() >= content.tuning.assumption_confidence).count()).expect("bounded beliefs"),
        "boss-pattern-confidence" => fact_kind(content, "boss-pattern").map_or(0, |kind| view.beliefs.iter().filter(|b| b.fact.kind == kind).map(|b| i32::from(b.confidence.get())).min().unwrap_or(0)),
        "party-size" => view.me.party.as_ref().filter(|p| !p.suspended).map_or(1, |p| i32::try_from(p.members.len()).expect("bounded party")),
        "trust" | "affinity" | "known-reliability" => {
            let target = best_smith(view, content).or_else(|| friend(view));
            let edge = target.and_then(|id| view.relationships.iter().find(|r| r.player.id == id));
            edge.map_or(0, |r| if name == "affinity" { i32::from(r.affinity) } else { i32::from(r.trust) })
        }
        "friends-in-occupation" => {
            let Some(ConsiderationArgument::Career(occupation)) = argument else { panic!("occupation input requires a career argument"); };
            i32::try_from(view.relationships.iter().filter(|r| r.friend && belief(view, content, "player-occupation", r.player.id.0, 0).is_some_and(|b| b.value == i32::from(occupation.0))).count()).expect("bounded friends")
        }
        "minutes-until-next-obligation" => view.commitments.iter().filter_map(|c| c.window.as_ref()).map(|w| w.start.0.saturating_sub(now(view).0)).min().map_or(i32::MAX, |m| i32::try_from(m).expect("window fits")),
        "obligation-value" => view.commitments.iter().map(|c| proposal_value(view, content, &c.proposal)).max().unwrap_or(0),
        "days-since-witnessed-death" | "days-since-betrayal" => {
            view.relationships.iter().flat_map(|r| &r.memories).filter(|memory| if name == "days-since-betrayal" { memory.kind.contains("broken") } else { witnessed_death(memory) })
                .map(|m| view.time.day.saturating_sub(m.time.day())).min().map_or(i32::MAX, |d| i32::try_from(d).expect("days fit"))
        }
        unknown => panic!("unregistered consideration input {unknown}"),
    }
}

fn scores(view: &Deliberation, content: &Content, refs: &[WeightedConsideration], base: i32) -> (i32, bool, Vec<Reason>) {
    let mut total = base;
    let mut allowed = true;
    let mut terms = Vec::new();
    for reference in refs {
        let c = &content.considerations[reference.consideration.index()];
        let value = input(view, content, &c.input, c.argument.as_ref());
        let shaped = content.curves[c.curve.index()].curve.eval(value);
        let contribution = i32::try_from(mul_div(i64::from(c.weight), i64::from(shaped), 1000)).expect("utility contribution fits");
        allowed &= !reference.gate || shaped != 0;
        total = total.checked_add(contribution).expect("utility sum overflow");
        terms.push(Reason { reference: ReasonRef::Consideration { id: c.id, name: c.name.clone() }, weight: contribution });
    }
    (total, allowed, terms)
}

fn top_reasons(mut terms: Vec<Reason>) -> Vec<Reason> {
    terms.sort_by_key(|r| std::cmp::Reverse(r.weight.unsigned_abs()));
    terms.truncate(3);
    terms
}

// This memory records a death during shared combat. News that a friend died
// elsewhere does not establish that the actor witnessed the death.
fn witnessed_death(memory: &MemoryStatus) -> bool {
    memory.kind == "party-member-died"
}

fn recent_career_shock(view: &Observation) -> Option<EventId> {
    let recent = |time: SimTime| time.day() >= view.mind.last_review_day.unwrap_or(view.time.day) && time.day() <= view.time.day;
    let witnessed = view.relationships.iter().flat_map(|relationship| &relationship.memories)
        .filter(|memory| recent(memory.time) && (witnessed_death(memory) || memory.kind.contains("broken") || memory.kind.contains("betray")))
        .map(|memory| (memory.time, memory.event));
    let own = view.mind.recent_shock.iter().filter(|shock| recent(shock.time)).map(|shock| (shock.time, shock.event));
    witnessed.chain(own).max_by_key(|(time, event)| (*time, std::cmp::Reverse(*event))).map(|(_, event)| event)
}

fn known_locations(view: &Observation, content: &Content) -> i32 {
    let Some(kind) = fact_kind(content, "location-exists") else { return 0; };
    i32::try_from(view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value != 0 && b.confidence.get() >= content.tuning.assumption_confidence).count()).expect("bounded knowledge")
}

pub fn career_reasons(view: &Observation, content: &Content, career: CareerId) -> Vec<Reason> {
    let view = &Deliberation::new(view, content);
    let mut reasons = top_reasons(career_candidates(view, content).into_iter().find(|candidate| candidate.id == career.0)
        .map_or_else(Vec::new, |candidate| candidate.terms));
    if let Some(event) = recent_career_shock(view) {
        // The shock changed the switching threshold rather than candidate utility.
        // Keep that actual causal event without inflating its scored contribution.
        reasons.truncate(2);
        let half = i32::try_from(mul_div(i64::from(content.tuning.career_margin), 1, 2)).expect("career margin fits");
        reasons.push(Reason { reference: ReasonRef::Event(event), weight: i32::from(content.tuning.career_margin) - half });
    }
    top_reasons(reasons)
}

fn target(view: &Deliberation, content: &Content, goal: GoalKindId) -> i32 {
    match content.goals[goal.index()].complete.as_str() {
        "level-at-least" => i32::from(view.me.level) + 1,
        "weapon-plus-at-least" => view.me.weapon.as_ref().map_or(1, |w| i32::from(w.plus) + 1),
        "wallet-at-least" => score_input(i64::from(view.me.col) + i64::from(content.population.wallet)),
        "knowledge-sales-at-least" => i32::from(content.tuning.knowledge_sales_week_target),
        "proficiency-at-least" => 1000,
        "location-known" => location_selector(view, content, "frontier-target").map_or(-1, |l| i32::from(l.0)),
        "known-locations-at-least" => known_locations(view, content) + 1,
        "owns-target-item" => view.me.quests.iter().chain(&view.here.quest_givers).filter(|quest| !quest.completed)
            .filter(|quest| !view.me.inventory.iter().any(|entry| entry.kind.id == quest.reward.id && entry.qty > 0))
            .min_by_key(|quest| quest.quest.id).map_or(i32::from(content.population.potion.0), |quest| i32::from(quest.reward.id.0)),
        "boss-defeated" | "ongoing" => 0,
        unknown => panic!("unregistered goal condition {unknown}"),
    }
}

pub(crate) fn goal_completed(view: &Deliberation, content: &Content, goal: &GoalStatus) -> bool {
    match content.goals[goal.kind.id.index()].complete.as_str() {
        "owns-target-item" => u16::try_from(goal.target).ok().is_some_and(|kind| view.me.inventory.iter().any(|entry| entry.kind.id == ItemKindId(kind) && entry.qty > 0)),
        "level-at-least" => i32::from(view.me.level) >= goal.target,
        "weapon-plus-at-least" => view.me.weapon.as_ref().is_some_and(|w| i32::from(w.plus) >= goal.target),
        "wallet-at-least" => i64::from(view.me.col) >= i64::from(goal.target),
        "knowledge-sales-at-least" => i64::from(view.me.knowledge_sales_this_week) >= i64::from(goal.target),
        "proficiency-at-least" => view.me.skills.iter().filter(|s| content.skills[s.skill.id.index()].name == "smithing").any(|s| i32::from(s.proficiency.get()) >= goal.target),
        "location-known" => goal.target >= 0 && u16::try_from(goal.target).ok().is_some_and(|id| zone_danger(view, content, LocationId(id)).is_some()),
        "known-locations-at-least" => known_locations(view, content) >= goal.target,
        "boss-defeated" => view.last_outcome.as_ref().is_some_and(|o| o.events.iter().any(|e| e == "boss-clear")),
        "ongoing" => false,
        unknown => panic!("unregistered goal condition {unknown}"),
    }
}

/// Origin references survive later method choices; stored plan terms explain the chosen work.
pub fn goal_reasons(view: &Observation, content: &Content, goal: &GoalStatus) -> Vec<Reason> {
    let view = &Deliberation::new(view, content);
    let mut reasons = match &goal.origin {
        GoalOrigin::Career(career) => career_reasons(view, content, career.id),
        GoalOrigin::Event(event) => vec![Reason { reference: ReasonRef::Event(*event), weight: goal.priority }],
        GoalOrigin::Commitment(commitment) => vec![Reason { reference: ReasonRef::Commitment(*commitment), weight: goal.priority }],
        GoalOrigin::Relationship(player) => view.relationships.iter().find(|edge| edge.player.id == player.id)
            .map_or_else(Vec::new, |edge| edge.memories.iter().enumerate().map(|(slot, memory)| Reason {
                reference: ReasonRef::Memory { about: player.clone(), slot: u8::try_from(slot).expect("bounded memory ring") }, weight: i32::from(memory.weight),
            }).collect()),
    };
    if let Some(intention) = &view.mind.intention
        && view.mind.goals.get(usize::from(intention.goal)).is_some_and(|active| active.kind.id == goal.kind.id && active.created == goal.created && active.target == goal.target) {
        reasons.extend(intention.reasons.clone());
        if let Some(commitment) = failed_social_commitment(view, intention) {
            reasons.push(Reason { reference: ReasonRef::Commitment(commitment.id), weight: goal.priority });
        }
    }
    top_reasons(reasons)
}

fn goal_progress(view: &Deliberation, content: &Content, goal: &GoalStatus) -> Permille {
    if goal_completed(view, content, goal) { return Permille::ONE; }
    let value = match content.goals[goal.kind.id.index()].complete.as_str() {
        "level-at-least" => {
            let attained = i32::from(view.me.level) * 1000 + ratio(view.me.xp.min(view.me.xp_next), view.me.xp_next);
            i32::try_from(mul_div(i64::from(attained), 1, i64::from(goal.target.max(1)))).expect("level progress fits")
        }
        "weapon-plus-at-least" => ratio(u32::from(view.me.weapon.as_ref().map_or(0, |weapon| weapon.plus)), u32::try_from(goal.target.max(1)).expect("positive weapon target")),
        "knowledge-sales-at-least" => ratio(view.me.knowledge_sales_this_week, u32::try_from(goal.target.max(1)).expect("positive knowledge sales target")),
        "wallet-at-least" => ratio(view.me.col, u32::try_from(goal.target.max(1)).expect("positive wallet target")),
        "known-locations-at-least" => ratio(u32::try_from(known_locations(view, content)).expect("location count nonnegative"), u32::try_from(goal.target.max(1)).expect("positive discovery target")),
        "proficiency-at-least" => view.me.skills.iter().filter(|skill| content.skills[skill.skill.id.index()].name == "smithing").map(|skill| i32::from(skill.proficiency.get())).max().unwrap_or(0),
        "ongoing" | "location-known" | "boss-defeated" | "owns-target-item" => 0,
        unknown => panic!("unregistered goal progress {unknown}"),
    };
    Permille::new(value)
}

fn condition(view: &Deliberation, content: &Content, goal: &GoalStatus, name: &str) -> bool {
    match name {
        "fatigue-high" => view.me.fatigue >= content.tuning.emergency_fatigue || hunt_fatigue_budget_exhausted(view, content),
        "smithing-unslotted" => skill_id(content, Some("smithing")).is_none_or(|id| !view.me.skills.iter().any(|s| s.skill.id == id)),
        "friend-unavailable" => {
            let id = match &goal.origin { GoalOrigin::Relationship(player) => Some(player.id), _ => friend(view) };
            id.is_none_or(|id| belief(view, content, "player-alive", id.0, 0).is_some_and(|b| b.value == 0) || !view.relationships.iter().any(|r| r.player.id == id && r.friend && r.affinity > 0))
        }
        "no-upgrade-path" => best_smith(view, content).is_none() && condition(view, content, goal, "smithing-unslotted")
            && npc_smith_location(view, content).is_none(),
        "nothing-sellable" => !view.beliefs.iter().any(|b| content.facts[b.fact.kind.index()].price > 0 && b.confidence.get() >= content.tuning.assumption_confidence)
            && !view.me.inventory.iter().any(|i| i.qty > 0 && content.items[i.kind.id.index()].kind == ItemKind::Guide),
        "no-safe-hunting-zone" => hunting_zone(view, content, true).is_none(),
        "raid-level-ready" => u16::from(view.me.level) >= content.tuning.raid_min_level,
        "upgrade-materials-owned" => upgrade_deficit(view, content) == 0,
        "quest-items-owned" => view.me.quests.iter().any(|quest| quest.accepted && !quest.completed && quest_ready(view, quest)),
        "source-exhausted" => view.last_outcome.as_ref().is_some_and(|outcome| matches!(outcome.action, Action::Hunt { .. })
            && outcome.encounters_won == 0 && outcome.xp == 0 && outcome.col <= 0 && outcome.loot.is_empty()),
        "no-profitable-trade" => {
            let mut compared = false;
            for vendor in &view.here.vendors {
                for quote in &vendor.stock {
                    if content.items[quote.kind.id.index()].kind != ItemKind::Material { continue; }
                    if let Some(market) = belief(view, content, "market-price", u32::from(quote.kind.id.0), 0) {
                        compared = true;
                        if i64::from(market.value) > i64::from(quote.buy_price) { return false; }
                    }
                    if let Some(kind) = fact_kind(content, "vendor-price") {
                        for source in view.beliefs.iter().filter(|b| b.fact.kind == kind && b.fact.b == u32::from(quote.kind.id.0)) {
                            compared = true;
                            if source.value >= 0 && i64::from(quote.sell_price) > i64::from(source.value) { return false; }
                        }
                    }
                }
            }
            if let Some(kind) = fact_kind(content, "market-price") {
                for market in view.beliefs.iter().filter(|belief| belief.fact.kind == kind) {
                    let Ok(raw) = u16::try_from(market.fact.a) else { continue; };
                    let Some(item) = content.items.get(usize::from(raw)) else { continue; };
                    if item.kind != ItemKind::Material { continue; }
                    compared = true;
                    if market.value > i32::from(item.sell_price) { return false; }
                }
            }
            compared
        },
        "knowledge-sales-at-least" | "level-at-least" | "weapon-plus-at-least" | "wallet-at-least" | "proficiency-at-least" | "known-locations-at-least" | "location-known" | "boss-defeated" | "ongoing" | "owns-target-item" => goal_completed(view, content, goal),
        other => panic!("unregistered condition {other}"),
    }
}

/// Curves already clamp beyond their endpoints; narrowing their input domain has
/// the same result while keeping money arithmetic exact until normalization.
fn score_input(value: i64) -> i32 {
    i32::try_from(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).expect("bounded curve input")
}

fn equipment_value(content: &Content, kind: ItemKindId, plus: u8) -> i64 {
    content.upgrades.iter().filter(|recipe| recipe.plus <= u16::from(plus))
        .flat_map(|recipe| &recipe.needs).map(|(kind, qty)| i64::from(content.items[kind.index()].buy_price) * i64::from(*qty))
        .sum::<i64>() + i64::from(content.items[kind.index()].buy_price)
}

fn bundle_value(view: &Observation, content: &Content, bundle: &Bundle) -> i64 {
    bundle_value_for(view, content, bundle, true)
}

fn bundle_value_for(view: &Observation, content: &Content, bundle: &Bundle, incoming: bool) -> i64 {
    bundle.goods.iter().map(|g| match g {
        Good::Col { amount } => i64::from(*amount),
        Good::Items { kind, qty } => {
            let item = &content.items[kind.index()];
            if item.kind != ItemKind::Material { return i64::from(item.buy_price) * i64::from(*qty); }
            let plus = view.me.weapon.as_ref().map_or(1, |weapon| u16::from(weapon.plus) + 1);
            let required = content.upgrades.iter().find(|recipe| recipe.plus == plus)
                .and_then(|recipe| recipe.needs.iter().find(|(needed, _)| needed == kind)).map_or(0, |(_, quantity)| u32::from(*quantity));
            let owned = view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>();
            let quantity = u32::from(*qty);
            let needed = if incoming { quantity.min(required.saturating_sub(owned)) }
                else { quantity.saturating_sub(owned.saturating_sub(required)) };
            i64::from(needed) * i64::from(item.buy_price) + i64::from(quantity - needed) * i64::from(item.sell_price)
        },
        Good::Item { item } => {
            let known = view.me.inventory.iter().find(|entry| entry.item == Some(*item)).map(|entry| (entry.kind.id, entry.plus))
                .or_else(|| view.here.players.iter().filter_map(|player| player.weapon.as_ref()).find(|weapon| weapon.item == *item).map(|weapon| (weapon.kind.id, weapon.plus)));
            if let Some(offered) = view.commitments.iter().flat_map(|commitment| &commitment.offered_items).find(|offered| offered.item == *item) {
                let trust = offered.author.as_ref().and_then(|author| view.relationships.iter().find(|edge| edge.player.id == author.id)).map_or(0, |edge| i32::from(edge.trust));
                let reliability = Permille::new(500 + trust);
                let information = offered.facts.iter().map(|fact| {
                    let known = view.beliefs.iter().find(|belief| belief.fact == *fact).map_or(Permille::ZERO, |belief| belief.confidence);
                    let novel = Permille::new(1000 - i32::from(known.get()));
                    i64::from(mul_pm(mul_pm(i32::from(content.facts[fact.kind.index()].price), novel), reliability))
                }).sum::<i64>();
                equipment_value(content, offered.kind.id, offered.plus) + information
            } else { known.map_or(0, |(kind, plus)| equipment_value(content, kind, plus)) }
        },
        Good::Fact { fact } => {
            let price = i32::from(content.facts[fact.kind.index()].price);
            let confidence = view.beliefs.iter().find(|belief| belief.fact == *fact).map_or(Permille::ZERO, |belief| belief.confidence);
            // Information is retained by the seller; its personal cost is secrecy.
            let fraction = if incoming { Permille::new(1000 - i32::from(confidence.get())) }
                else { Permille::new(trait_value(view, "greed")) };
            i64::from(mul_pm(price, fraction))
        },
    }).sum()
}

fn same_proposal_purpose(first: &Proposal, second: &Proposal) -> bool {
    match (first, second) {
        (Proposal::Exchange { give: a, want: b, at: c, .. }, Proposal::Exchange { give: x, want: y, at: z, .. }) => a == x && b == y && c == z,
        (Proposal::Commission { item: a, plus: b, .. }, Proposal::Commission { item: x, plus: y, .. }) => a == x && b == y,
        (Proposal::Meet { at: a, .. }, Proposal::Meet { at: b, .. }) => a == b,
        (Proposal::Pay { amount: a, at: b, .. }, Proposal::Pay { amount: x, at: y, .. }) => a == x && b == y,
        (Proposal::Escort { to: a, .. }, Proposal::Escort { to: b, .. }) => a == b,
        (Proposal::RaidSignup { boss: a }, Proposal::RaidSignup { boss: b }) => a == b,
        (Proposal::Friend, Proposal::Friend) | (Proposal::PartyInvite, Proposal::PartyInvite) => true,
        _ => false,
    }
}

// Completed attendance results remain needed until the whole intention ends,
// including results from its completed prefix. They share slots with active work.
fn commitment_slots_used(view: &Observation) -> usize {
    view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
        || view.mind.intention.as_ref().is_some_and(|intention| intention.steps.iter().any(|step| matches!(step, BoundStep::Attend { commitment: id } if *id == commitment.id)))).count()
}

fn can_propose(view: &Observation, content: &Content, to: PlayerId, proposal: &Proposal) -> bool {
    let active = |commitment: &&CommitmentStatus| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active);
    commitment_slots_used(view) < 8
        && (!matches!(proposal,Proposal::PartyInvite)||willing_to_party(view,to))
        && !matches!(proposal, Proposal::RaidSignup { boss } if raid_attendance(view, *boss).is_some())
        && !matches!(proposal, Proposal::Commission { item, .. } if view.commitments.iter().filter(active).any(|commitment| {
            commitment.proposer.id == view.me.id && (matches!(commitment.proposal, Proposal::Commission { item: pledged, .. } if pledged == *item)
                || commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.state == ObligationState::Pending
                    && matches!(&obligation.duty, ObligationDuty::Give { goods } if goods.goods.iter().any(|good| matches!(good, Good::Item { item: pledged } if pledged == item)))))
        }))
        && !view.commitments.iter().any(|commitment| commitment.proposer.id == view.me.id && commitment.recipient.id == to
            && same_proposal_purpose(&commitment.proposal, proposal)
            && (matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
                || matches!(commitment.state, CommitmentState::Refused | CommitmentState::Broken)
                    && commitment.window.as_ref().is_some_and(|window| now(view) < window.end)))
        && !view.relationships.iter().filter(|relationship| relationship.player.id == to).flat_map(|relationship| &relationship.memories)
            .filter(|memory| memory.kind == "refused-my-proposal" && now(view) < memory.time.plus_minutes(u32::from(content.tuning.max_episode_minutes)))
            .any(|memory| {
                // Once an exact refusal is evicted, its memory no longer identifies
                // the terms. Pause contact for one authored episode from the reply;
                // visible records still permit a different purpose with this peer.
                !view.commitments.iter().any(|commitment| commitment.proposer.id == view.me.id && commitment.recipient.id == to
                    && commitment.state == CommitmentState::Refused && commitment.window.as_ref().is_some_and(|window| window.start <= memory.time && memory.time <= window.end))
            })
}

fn applied_proposal<'a>(view: &'a Observation, to: PlayerId, proposal: &Proposal) -> Option<&'a CommitmentStatus> {
    view.commitments.iter().filter(|commitment| commitment.recipient.id == to && commitment.proposal == *proposal
        && (commitment.proposer.id == view.me.id || matches!(proposal, Proposal::RaidSignup { .. })
            && commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.duty == ObligationDuty::Attend)))
        .filter(|commitment| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)
            || commitment.window.as_ref().is_none_or(|window| now(view) < window.end))
        .max_by_key(|commitment| commitment.id)
}

// Meeting attendance is only a prerequisite for a raid-clearing plan. A terminal
// signup succeeds when the actor actually belongs to a raid for that boss;
// individual absences do not invalidate a raid that did form.
fn failed_social_commitment<'a>(view: &'a Observation, intention: &IntentionStatus) -> Option<&'a CommitmentStatus> {
    intention.steps.iter().take(usize::from(intention.step) + 1).find_map(|step| {
        let commitment = match step {
            BoundStep::Act(Act::Propose { to, proposal, .. }) => view.commitments.iter()
                .filter(|commitment| commitment.recipient.id == *to && commitment.proposal == *proposal
                    && (commitment.proposer.id == view.me.id || matches!(proposal, Proposal::RaidSignup { .. })
                        && commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.duty == ObligationDuty::Attend)))
                .filter(|commitment| commitment.window.as_ref().is_none_or(|window| intention.last_step_at < window.end)).max_by_key(|commitment| commitment.id),
            BoundStep::Act(Act::AnnounceRaid { boss, at, window }) => announced_raid_commitment(view, *boss, *at, window),
            BoundStep::Attend { commitment } => view.commitments.iter().find(|candidate| candidate.id == *commitment),
            _ => None,
        }?;
        let failed = if let Proposal::RaidSignup { boss } = commitment.proposal {
            !view.me.raid.as_ref().is_some_and(|raid| raid.boss.id == boss)
                && (matches!(commitment.state, CommitmentState::Kept | CommitmentState::Refused | CommitmentState::Expired | CommitmentState::Broken | CommitmentState::Withdrawn)
                    || commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.duty == ObligationDuty::Attend
                        && matches!(obligation.state, ObligationState::Broken | ObligationState::Withdrawn | ObligationState::Cancelled)))
        } else { matches!(commitment.state, CommitmentState::Refused | CommitmentState::Expired | CommitmentState::Broken) };
        failed.then_some(commitment)
    })
}

fn social_step_failed(view: &Observation, intention: &IntentionStatus) -> bool {
    failed_social_commitment(view, intention).is_some()
}

// Levelling can exhaust a once-useful source while the parent purpose remains
// unmet. Cash and material hunts retain their source despite trivial XP.
fn training_source_exhausted(view: &Deliberation, content: &Content, intention: &IntentionStatus) -> bool {
    let slot = usize::from(intention.step);
    let Some(BoundStep::Repeat { action: Action::Hunt { .. }, until, goal: kind, target }) = intention.steps.get(slot) else { return false; };
    if !matches!(until.as_str(), "level-at-least" | "raid-level-ready") { return false; }
    if view.mind.goals.get(usize::from(intention.goal)).is_some_and(|parent| condition(view, content, &step_goal(parent, kind, *target), until)) { return false; }
    let source = intention.steps[..slot].iter().rev().find_map(|step| if let BoundStep::Action(Action::Travel { to }) = step { Some(*to) } else { None }).unwrap_or(view.me.location.id);
    training_share(view, content, source) == Some(0)
}

fn proposal_value(view: &Observation, content: &Content, proposal: &Proposal) -> i32 {
    match proposal {
        Proposal::Exchange { give, want, .. } => {
            let acquired = bundle_value_for(view, content, give, true);
            let surrendered = bundle_value_for(view, content, want, false);
            let surplus = score_input(mul_div(acquired - surrendered, 1000, surrendered.max(1)));
            content.curves.iter().find(|curve| curve.name == "proposal-exchange-surplus").expect("commercial surplus curve exists").curve.eval(surplus)
        },
        Proposal::Commission { payment, .. } | Proposal::Escort { payment, .. } => score_input(bundle_value(view, content, payment)),
        Proposal::Pay { amount, .. } => score_input(i64::from(*amount)),
        Proposal::Friend | Proposal::PartyInvite | Proposal::Meet { .. } => trait_value(view, "sociability"),
        Proposal::RaidSignup { .. } => trait_value(view, "ambition"),
    }
}

fn proposal_score(view: &Deliberation, content: &Content, message: &InboxMessage, proposal: &Proposal) -> ProposalScore {
    let edge = view.relationships.iter().find(|r| r.player.id == message.from.id);
    let trust = edge.map_or_else(|| belief(view, content, "reputation", message.from.id.0, 0).map_or(0, |b| b.value), |r| i32::from(r.trust));
    let affinity = edge.map_or(0, |r| i32::from(r.affinity));
    let mut terms = Vec::new();
    if let Some(edge) = edge {
        for (slot, memory) in edge.memories.iter().enumerate().filter(|(_, m)| m.kind.contains("broken") || m.kind.contains("betray")) {
            terms.push(Reason { reference: ReasonRef::Memory { about: edge.player.clone(), slot: u8::try_from(slot).expect("bounded memory ring") }, weight: -i32::from(memory.weight).abs() });
        }
    }
    if matches!(proposal, Proposal::Exchange { .. } | Proposal::Commission { .. } | Proposal::Escort { .. }) {
        let greed = view.mind.traits.iter().find(|trait_| trait_.kind.name == "greed");
        let motivation = content.curves.iter().find(|curve| curve.name == "proposal-commercial-by-greed").expect("commercial motivation curve exists")
            .curve.eval(greed.map_or(0, |trait_| i32::from(trait_.value.get())));
        if let Some(greed) = greed { terms.push(Reason { reference: ReasonRef::Trait(greed.kind.clone()), weight: motivation }); }
        else { assert_eq!(motivation, 0, "absent commercial trait cannot add motivation"); }
    }
    let mut risk = match proposal {
        Proposal::PartyInvite if view.me.party.is_some() || view.me.raid.is_some() => i32::from(content.tuning.proposal_threshold) + 1000,
        Proposal::Friend if edge.is_some_and(|edge| edge.friend) => i32::from(content.tuning.proposal_threshold) + 1000,
        Proposal::Commission { .. } if skill_id(content, Some("smithing")).is_none_or(|skill| !view.me.skills.iter().any(|slotted| slotted.skill.id == skill)) => 1000,
        Proposal::RaidSignup { .. } => 1000 - trait_value(view, "boldness"),
        Proposal::Escort { to, .. } => zone_danger(view, content, *to).map_or(0, |d| (d - i32::from(view.me.level)).max(0) * 100),
        _ => 0,
    };
    if let Proposal::Exchange { want, .. } = proposal
        && let Some(weapon) = &view.me.weapon
        && want.goods.iter().any(|good| matches!(good, Good::Item { item } if *item == weapon.item))
        && !view.me.inventory.iter().any(|entry| entry.item.is_some_and(|item| item != weapon.item) && entry.durability > 0 && content.items[entry.kind.id.index()].kind == ItemKind::Weapon) {
        let lost_progress = view.mind.goals.iter().filter(|goal| matches!(content.goals[goal.kind.id.index()].complete.as_str(),
            "level-at-least" | "weapon-plus-at-least" | "proficiency-at-least" | "boss-defeated"))
            .map(|goal| goal.priority).max().unwrap_or(0);
        risk += lost_progress;
    }
    let conflict = match proposal {
        Proposal::Meet { at, .. } | Proposal::Exchange { at, .. } | Proposal::Pay { at, .. } | Proposal::Commission { at, .. }
            if route(view, content, *at).is_none() => i32::from(content.tuning.proposal_threshold) + 1000,
        _ => 0,
    };
    let utility = score_input(i64::from(proposal_value(view, content, proposal)) + i64::from(trust) + i64::from(affinity) - i64::from(risk) - i64::from(conflict) + terms.iter().map(|r| i64::from(r.weight)).sum::<i64>());
    ProposalScore { message: message.id, utility, accept: utility >= i32::from(content.tuning.proposal_threshold), terms }
}

fn window(view: &Observation, content: &Content) -> Window {
    let start = now(view);
    Window { start, end: start.plus_minutes(u32::from(content.tuning.max_episode_minutes)) }
}

fn guide_facts(view: &Observation, content: &Content) -> Vec<FactRef> {
    let mut facts: Vec<_> = view.beliefs.iter().filter(|b| b.confidence.get() >= content.tuning.assumption_confidence && content.facts[b.fact.kind.index()].price > 0)
        .collect();
    facts.sort_by_key(|b| (std::cmp::Reverse(content.facts[b.fact.kind.index()].news), b.fact.kind, b.fact.a, b.fact.b));
    facts.into_iter().take(16).map(|b| b.fact.clone()).collect()
}

// The episode's total fatigue applies during combat, so budget the entire hunt
// against the first attack penalty as well as the emergency recovery threshold.
fn hunt_fatigue_budget(view: &Observation, content: &Content) -> u16 {
    content.tuning.emergency_fatigue.min(content.tuning.fatigue_penalty_at).saturating_sub(view.me.fatigue)
}

// An income hunt must finish its return and sale before recovery resets fatigue.
// Its stopping condition and ordinary combat recovery share the same hour budget.
fn hunt_fatigue_budget_exhausted(view: &Observation, content: &Content) -> bool {
    content.tuning.hunt_fatigue > 0 && hunt_fatigue_budget(view, content) < content.tuning.hunt_fatigue
}

fn hunt_hours(view: &Observation, content: &Content) -> u8 {
    let verb = content.verbs.iter().find(|verb| verb.name == "hunt" && !content.is_retired(verb.id)).expect("hunt verb exists");
    let maximum = verb.max_minutes.min(content.tuning.max_episode_minutes);
    let max_hours = u8::try_from(mul_div(i64::from(maximum), 1, i64::from(MINUTES_PER_HOUR))).expect("hunt duration fits").max(1);
    let remaining = hunt_fatigue_budget(view, content);
    let affordable = if content.tuning.hunt_fatigue == 0 { max_hours } else {
        u8::try_from(mul_div(i64::from(remaining), 1, i64::from(content.tuning.hunt_fatigue)).min(i64::from(max_hours))).expect("bounded fatigue duration").max(1)
    };
    max_hours.min(affordable)
}

// Attendance lasts until the session ends. Wait for a join time that respects
// the session calendar, verb duration bounds and episode budget; keep the actual
// HangOut step in the intention so this intervening wait cannot complete it.
fn tavern_attendance(view: &Observation, content: &Content) -> Option<(u8, Action)> {
    let sessions = &content.locations[view.me.location.id.index()].tavern_sessions;
    if sessions.is_empty() { return None; }
    let verb = content.verbs.iter().find(|verb| verb.name == "hang-out" && !content.is_retired(verb.id)).expect("tavern attendance verb exists");
    let maximum = verb.max_minutes.min(content.tuning.max_episode_minutes);
    if maximum < verb.min_minutes || maximum == 0 { return None; }
    let minute = view.time.minute_of_day;
    let (slot, (start, end)) = sessions.iter().enumerate()
        .filter(|(_, (_, end))| u32::from(*end) > minute && u32::from(*end) - minute >= u32::from(verb.min_minutes))
        .min_by_key(|(slot, (start, end))| (*start, *end, *slot))?;
    let slot = u8::try_from(slot).expect("bounded tavern sessions");
    let join = u32::from((*start).max(end.saturating_sub(maximum)));
    let action = if minute < join {
        Action::Wait { minutes: u16::try_from((join - minute).min(u32::from(content.tuning.max_episode_minutes))).expect("bounded session wait") }
    } else { Action::HangOut { slot } };
    Some((slot, action))
}

fn bind_step(view: &Deliberation, content: &Content, goal: &GoalStatus, step: &StepDef, depth: u8) -> Option<Vec<BoundStep>> {
    match step.operator {
        StepOperator::Attend => {
            let c = view.commitments.iter().filter(|c| matches!(c.state, CommitmentState::Accepted | CommitmentState::Active))
                .filter(|c| step.selector.as_deref() != Some("raid-meeting") || matches!(c.proposal, Proposal::RaidSignup { .. })
                    && c.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.duty == ObligationDuty::Attend))
                .min_by_key(|c| (c.window.as_ref().map(|w| w.start), c.id))?;
            Some(vec![BoundStep::Attend { commitment: c.id }])
        }
        StepOperator::Subgoal(id) => {
            assert!(depth == 0, "subgoal depth exceeds one");
            if content.is_retired(id) { return None; }
            let def = &content.goals[id.index()];
            let sub = GoalStatus { kind: NamedGoal { id, name: def.name.clone() }, origin: goal.origin.clone(), abandonment: Vec::new(), target: target(view, content, id), priority: goal.priority, progress: Permille::ZERO, failures: 0, created: now(view) };
            let mut candidates: Vec<_> = def.methods.iter().filter_map(|id| {
                let method = &content.methods[id.index()];
                let (utility, allowed, _) = scores(view, content, &method.considerations, sub.priority);
                if !allowed { return None; }
                bind_method(view, content, &sub, *id, depth + 1).map(|steps| (utility, *id, steps))
            }).collect();
            candidates.sort_by_key(|(score, id, _)| (std::cmp::Reverse(*score), *id));
            candidates.into_iter().next().map(|(_, _, steps)| steps)
        }
        StepOperator::Verb(id) => {
            if content.is_retired(id) { return None; }
            let verb = &content.verbs[id.index()];
            let location = || location_selector(view, content, step.selector.as_deref().unwrap_or("best-hunting-zone"));
            let weapon = || view.me.weapon.as_ref().map(|w| w.item);
            let minutes = verb.min_minutes.max(1);
            let bound = match verb.name.as_str() {
                "travel" => {
                    let to = location()?;
                    route(view, content, to)?;
                    BoundStep::Action(Action::Travel { to })
                },
                "hunt" => {
                    if content.locations[view.me.location.id.index()].safe { return None; }
                    BoundStep::Action(Action::Hunt { hours: hunt_hours(view, content) })
                },
                "rest" => BoundStep::Action(Action::Rest { hours: u8::try_from(mul_div(i64::from(verb.max_minutes.min(content.tuning.max_episode_minutes)), 1, i64::from(MINUTES_PER_HOUR))).expect("rest duration fits").max(1) }),
                "explore" => {
                    if content.locations[view.me.location.id.index()].safe { return Some(Vec::new()); }
                    BoundStep::Action(Action::Explore)
                },
                "hang-out" => {
                    let (slot, _) = tavern_attendance(view, content)?;
                    BoundStep::Action(Action::HangOut { slot })
                },
                "upgrade" => {
                    let skill = skill_id(content, Some("smithing"))?;
                    if !view.me.skills.iter().any(|s| s.skill.id == skill) { return None; }
                    let plus = if content.goals[goal.kind.id.index()].complete == "weapon-plus-at-least" { u8::try_from(goal.target).ok()? } else { view.me.weapon.as_ref()?.plus.checked_add(1)? };
                    let upgrade = content.upgrades.iter().find(|u| u.plus == u16::from(plus))?;
                    if !upgrade.needs.iter().all(|(kind, qty)| view.me.inventory.iter().filter(|i| i.kind.id == *kind).map(|i| u32::from(i.qty)).sum::<u32>() >= u32::from(*qty)) { return None; }
                    BoundStep::Action(Action::Upgrade { item: weapon()?, plus, commission: None })
                },
                "repair" => BoundStep::Action(Action::Repair { item: weapon()? }),
                "write-guide" => {
                    if !view.me.inventory.iter().any(|i| content.items[i.kind.id.index()].kind == ItemKind::Page) { return None; }
                    let facts = guide_facts(view, content);
                    if facts.is_empty() { return None; }
                    BoundStep::Action(Action::WriteGuide { facts })
                }
                "npc-service" => {
                    let vendor = view.here.vendors.iter().find(|vendor| content.vendors[vendor.vendor.id.index()].smith)?;
                    let service = match step.argument.as_deref().unwrap_or("upgrade") {
                        "upgrade" => {
                            if uncommitted_col(view) < u32::from(content.tuning.npc_upgrade_fee) { return None; }
                            let plus = u8::try_from(goal.target).ok()?;
                            let recipe = content.upgrades.iter().find(|upgrade| upgrade.plus == u16::from(plus))?;
                            if !recipe.needs.iter().all(|(kind, qty)| view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>() >= u32::from(*qty)) { return None; }
                            NpcService::Upgrade { plus }
                        }
                        "repair" => {
                            if uncommitted_col(view) < u32::from(content.tuning.npc_repair_fee) { return None; }
                            NpcService::Repair
                        }
                        other => panic!("unregistered service kind {other}"),
                    };
                    BoundStep::Act(Act::NpcService { vendor: vendor.vendor.id, service, item: weapon()? })
                }
                "copy-guide" => BoundStep::Action(Action::CopyGuide { item: view.me.inventory.iter().find(|i| content.items[i.kind.id.index()].kind == ItemKind::Guide)?.item? }),
                "fight-boss" => BoundStep::Action(Action::FightBoss),
                "wait" => BoundStep::Action(Action::Wait { minutes }),
                "announce-raid" => {
                    let boss = content.bosses.iter().find(|b| knows_location(view, content, b.location))?;
                    if let Some(existing) = raid_attendance(view, boss.id) {
                        if existing.proposer.id != view.me.id || existing.recipient.id != view.me.id { return None; }
                        return Some(vec![BoundStep::Act(Act::AnnounceRaid { boss: boss.id, at: existing.location.as_ref()?.id, window: existing.window.clone()? })]);
                    }
                    if !can_announce_raid(view, content, boss.id) { return None; }
                    let at = safe_town(view, content, false)?;
                    let start = now(view).plus_minutes(u32::from(content.tuning.raid_notice_minutes));
                    BoundStep::Act(Act::AnnounceRaid { boss: boss.id, at, window: Window { start, end: start.plus_minutes(u32::from(content.tuning.max_episode_minutes)) } })
                }
                "propose" => {
                    let mut to = match step.selector.as_deref().unwrap_or("friend-to-accompany") {
                        "best-known-smith" => best_smith(view, content)?,
                        "best-known-material-seller" => material_seller(view, content)?,
                        "upgraded-weapon-seller" => view.here.players.iter().filter(|player| player.player.id != view.me.id)
                            .filter(|player| player.weapon.as_ref().is_some_and(|weapon| i32::from(weapon.plus) >= goal.target && weapon.durability > 0))
                            .min_by_key(|player| (player.weapon.as_ref().expect("filtered weapon").plus, player.player.id))?.player.id,
                        "matching-target-item-seller" => view.here.players.iter().filter(|player| player.player.id != view.me.id)
                            .filter(|player| player.weapon.as_ref().is_some_and(|weapon| i32::from(weapon.kind.id.0) == goal.target && weapon.durability > 0))
                            .min_by_key(|player| (player.weapon.as_ref().expect("filtered weapon").plus, player.player.id))?.player.id,
                        "fact-buyers" => friend(view).filter(|id| view.here.players.iter().any(|p| p.player.id == *id)).or_else(|| view.here.players.iter().map(|p| p.player.id).min())?,
                        "friend-to-accompany" | "party-candidates" => {
                            let eligible = |id| match step.argument.as_deref().unwrap_or("party-invite") {
                                "party-invite" => party_invite_available(view, id) && can_propose(view, content, id, &Proposal::PartyInvite),
                                "friend" => !view.relationships.iter().any(|relationship| relationship.player.id == id && relationship.friend) && can_propose(view, content, id, &Proposal::Friend),
                                "meet" => can_propose(view, content, id, &Proposal::Meet { at: view.me.location.id, window: window(view, content) }),
                                _ => true,
                            };
                            friend(view).filter(|id| eligible(*id)).or_else(|| (step.selector.as_deref() == Some("party-candidates"))
                                .then(|| view.here.players.iter().map(|p| p.player.id).filter(|id| eligible(*id)).min()).flatten())?
                        },
                        "raid-meeting" => {
                            content.bosses.iter().find_map(|boss| joinable_raid_meeting(view, content, boss.id).map(|(organizer, _)| organizer))?
                        }
                        unknown => panic!("unregistered player selector {unknown}"),
                    };
                    let proposal = match step.argument.as_deref().unwrap_or("party-invite") {
                        "friend" => Proposal::Friend,
                        "party-invite" => Proposal::PartyInvite,
                        "meet" => Proposal::Meet { at: view.me.location.id, window: window(view, content) },
                        "raid-sign-up" => Proposal::RaidSignup { boss: content.bosses.iter().find(|boss| joinable_raid_meeting(view, content, boss.id).is_some_and(|(organizer, _)| organizer == to))?.id },
                        "buy-upgraded-weapon" | "buy-target-item" => {
                            let seller = view.here.players.iter().find(|player| player.player.id == to)?;
                            let weapon = seller.weapon.as_ref()?;
                            let payment = equipment_value(content, weapon.kind.id, weapon.plus);
                            if payment > i64::from(uncommitted_col(view)) || payment > i64::from(i32::MAX) { return None; }
                            let payment = u32::try_from(payment).expect("affordable equipment payment");
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: payment }] }, want: Bundle { goods: vec![Good::Item { item: weapon.item }] }, at: view.me.location.id, window: window(view, content) }
                        }
                        "buy-materials" => {
                            let plus = view.me.weapon.as_ref().map_or(1, |weapon| u16::from(weapon.plus) + 1);
                            let upgrade = content.upgrades.iter().find(|upgrade| upgrade.plus == plus)?;
                            let &(kind, qty) = upgrade.needs.iter().find(|(kind, qty)| view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>() < u32::from(*qty))?;
                            let payment = u32::from(content.items[kind.index()].sell_price).checked_mul(u32::from(qty)).expect("material payment overflow");
                            if payment > uncommitted_col(view) { return None; }
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: payment }] }, want: Bundle { goods: vec![Good::Items { kind, qty }] }, at: view.me.location.id, window: window(view, content) }
                        }
                        "sell-fact" => {
                            let fact = guide_facts(view, content).into_iter().max_by_key(|fact| (content.facts[fact.kind.index()].price, std::cmp::Reverse((fact.kind, fact.a, fact.b))))?;
                            let held = view.beliefs.iter().find(|belief| belief.fact == fact).expect("selected held fact");
                            let price = u32::try_from(mul_pm(i32::from(content.facts[fact.kind.index()].price), held.confidence)).expect("priced knowledge nonnegative");
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Fact { fact }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location.id, window: window(view, content) }
                        }
                        "sell-guide" => {
                            let guide = view.me.inventory.iter().find(|entry| content.items[entry.kind.id.index()].kind == ItemKind::Guide)?.item?;
                            let price = guide_facts(view, content).iter()
                                .filter_map(|fact| view.beliefs.iter().find(|belief| belief.fact == *fact))
                                .map(|belief| u32::try_from(mul_pm(i32::from(content.facts[belief.fact.kind.index()].price), belief.confidence)).expect("nonnegative guide fact value"))
                                .sum::<u32>();
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Item { item: guide }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location.id, window: window(view, content) }
                        }
                        "sell-materials" => {
                            let material = view.me.inventory.iter().filter(|entry| entry.qty > 0 && content.items[entry.kind.id.index()].kind == ItemKind::Material)
                                .min_by_key(|entry| entry.kind.id)?;
                            let price = material_price(view, content, material.kind.id).checked_mul(u32::from(material.qty)).expect("material sale overflow");
                            Proposal::Exchange { give: Bundle { goods: vec![Good::Items { kind: material.kind.id, qty: material.qty }] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location.id, window: window(view, content) }
                        }
                        "exchange" => {
                            let valuable = guide_facts(view, content).into_iter().find(|f| content.facts[f.kind.index()].price > 0);
                            let material = view.me.inventory.iter().find(|i| content.items[i.kind.id.index()].kind == ItemKind::Material);
                            let (give, price) = if content.goals[goal.kind.id.index()].name == "discover" {
                                let (to, fact) = information_supply(view, content)?;
                                let price = u32::from(content.facts[fact.kind.index()].price);
                                if price > uncommitted_col(view) { return None; }
                                let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: price }] }, want: Bundle { goods: vec![Good::Fact { fact }] }, at: view.me.location.id, window: window(view, content) };
                                if !can_propose(view, content, to, &proposal) { return None; }
                                return Some(vec![BoundStep::Act(Act::Propose { to, proposal, via: None })]);
                            } else if let Some(item) = material {
                                (Good::Items { kind: item.kind.id, qty: item.qty }, u32::from(content.items[item.kind.id.index()].sell_price) * u32::from(item.qty))
                            } else {
                                let fact = valuable?;
                                let price = u32::from(content.facts[fact.kind.index()].price);
                                (Good::Fact { fact }, price)
                            };
                            Proposal::Exchange { give: Bundle { goods: vec![give] }, want: Bundle { goods: vec![Good::Col { amount: price }] }, at: view.me.location.id, window: window(view, content) }
                        }
                        "commission" => {
                            if uncommitted_col(view) < u32::from(content.tuning.player_repair_fee) { return None; }
                            let plus = u8::try_from(goal.target).ok()?;
                            let recipe = content.upgrades.iter().find(|upgrade| upgrade.plus == u16::from(plus))?;
                            if !recipe.needs.iter().all(|(kind, qty)| view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>() >= u32::from(*qty)) { return None; }
                            Proposal::Commission { item: weapon()?, plus, materials: Bundle { goods: recipe.needs.iter().map(|(kind, qty)| Good::Items { kind: *kind, qty: *qty }).collect() }, payment: Bundle { goods: vec![Good::Col { amount: u32::from(content.tuning.player_repair_fee) }] }, at: location_selector(view, content, "best-known-smith-location")?, window: window(view, content) }
                        },
                        unknown => panic!("unregistered proposal kind {unknown}"),
                    };
                    if !can_propose(view, content, to, &proposal) {
                        if step.selector.as_deref() != Some("fact-buyers") { return None; }
                        to = view.here.players.iter().map(|player| player.player.id).filter(|id| *id != view.me.id && can_propose(view, content, *id, &proposal)).min()?;
                    }
                    BoundStep::Act(Act::Propose { to, proposal, via: None })
                }
                "sell" => {
                    let (vendor, item, quantity) = view.here.vendors.iter().flat_map(|vendor| vendor.buyback.iter().map(move |quote| (vendor.vendor.id, quote)))
                        .filter(|(_, quote)| quote.unit_price > 0)
                        .filter_map(|(vendor, quote)| {
                            let owned = view.me.inventory.iter().filter(|entry| entry.item.is_none() && entry.kind.id == quote.kind.id).map(|entry| u32::from(entry.qty)).sum::<u32>();
                            // Routine income keeps the potion that empty-stock
                            // maintenance would immediately repurchase. Urgent
                            // inn funding can still sell it when recovery needs cash.
                            let potion = u32::from(quote.kind.id == content.population.potion && content.items[quote.kind.id.index()].kind == ItemKind::Consumable);
                            let surplus = owned.saturating_sub(reserved_material(view, content, quote.kind.id).max(potion));
                            (surplus > 0).then_some((vendor, quote.kind.id, u16::try_from(surplus).expect("owned stack bounded")))
                        }).min_by_key(|(vendor, item, _)| (*item, *vendor))?;
                    BoundStep::Act(Act::Sell { vendor, item, qty: quantity })
                }
                "buy" => {
                    if content.goals[goal.kind.id.index()].complete == "weapon-plus-at-least" { return None; }
                    let wanted = match step.argument.as_deref().unwrap_or("page") {
                        "page" => ItemKind::Page, "potion" => ItemKind::Consumable,
                        "material" => ItemKind::Material, "weapon" => ItemKind::Weapon, "armor" => ItemKind::Armor,
                        unknown => panic!("unregistered purchase argument {unknown}"),
                    };
                    let candidate = view.here.vendors.iter().flat_map(|v| v.stock.iter().map(move |s| (v, s)))
                        .filter(|(_, s)| !content.is_retired(s.kind.id) && content.items[s.kind.id.index()].kind == wanted && s.buy_price <= uncommitted_col(view) && (content.goals[goal.kind.id.index()].complete != "owns-target-item" || i32::from(s.kind.id.0) == goal.target))
                        .filter(|(_, stock)| wanted != ItemKind::Armor || content.items[stock.kind.id.index()].defense > owned_armor_defense(view, content))
                        .min_by_key(|(vendor, stock)| (std::cmp::Reverse(if wanted == ItemKind::Armor { content.items[stock.kind.id.index()].defense } else { 0 }), stock.buy_price, stock.kind.id, vendor.vendor.id))?;
                    BoundStep::Act(Act::Buy { vendor: candidate.0.vendor.id, item: candidate.1.kind.id, qty: 1 })
                }
                "take-quest" | "turn-in" => {
                    let quest = view.here.quest_givers.iter().find(|q| if verb.name == "turn-in" { q.accepted && !q.completed } else { !q.accepted && !q.completed })?;
                    BoundStep::Act(if verb.name == "turn-in" { Act::TurnIn { quest: quest.quest.id } } else { Act::TakeQuest { quest: quest.quest.id } })
                }
                "tell" => {
                    let (to, facts) = if step.argument.as_deref() == Some("own-occupation") {
                        let fact = belief(view, content, "player-occupation", view.me.id.0, 0)?.fact.clone();
                        let to = view.here.players.iter().filter(|player| player.player.id != view.me.id)
                            .filter(|player| !view.me.party.as_ref().is_some_and(|party| party.members.iter().any(|member| member.id == player.player.id)))
                            .min_by_key(|player| (view.relationships.iter().find(|edge| edge.player.id == player.player.id).map_or(Permille::ZERO, |edge| edge.familiarity), player.player.id))?.player.id;
                        (to, vec![fact])
                    } else if step.argument.as_deref() == Some("raid-meeting") {
                        let facts = raid_recruitment_facts(view, content)?;
                        let to = view.here.players.iter().filter(|player| raid_recruit(view, content, player)).map(|player| player.player.id).min()?;
                        (to, facts)
                    } else {
                        (friend(view).filter(|id| view.here.players.iter().any(|player| player.player.id == *id))?, guide_facts(view, content).into_iter().take(usize::from(content.tuning.gossip_facts)).collect())
                    };
                    if facts.is_empty() { return None; }
                    BoundStep::Act(Act::Tell { to, facts: facts.into_iter().map(|fact| Assertion { fact, value: None }).collect(), via: None })
                },
                "leave-party" => BoundStep::Act(Act::LeaveParty),
                unknown => panic!("unregistered method operator {unknown}"),
            };
            let bound = if let Some(until) = &step.until {
                let BoundStep::Action(action) = bound else { panic!("only actions can repeat"); };
                BoundStep::Repeat { action, until: until.clone(), goal: goal.kind.clone(), target: goal.target }
            } else { bound };
            Some(vec![bound])
        }
    }
}

fn bind_method(view: &Deliberation, content: &Content, goal: &GoalStatus, method: MethodId, depth: u8) -> Option<Vec<BoundStep>> {
    if content.is_retired(method) { return None; }
    let definition = &content.methods[method.index()];
    assert!(!definition.steps.is_empty() && definition.steps.len() <= MAX_INTENTION_STEPS, "method exceeds intention step budget");
    // Skip only steps already satisfied in this view. Stop at the first actual
    // mutation or episode so later state-dependent work can bind after it succeeds.
    let mut executable = false;
    for step in &definition.steps {
        let bound = bind_step(view, content, goal, step, depth)?;
        if bound.iter().any(|step| !matches!(step, BoundStep::Action(Action::Travel { to }) if *to == view.me.location.id)) {
            executable = true;
            break;
        }
    }
    if !executable { return None; }
    Some(definition.steps.iter().enumerate().map(|(step, _)| BoundStep::Pending {
        method: NamedMethod { id: method, name: definition.name.clone() },
        goal: goal.kind.clone(), target: goal.target,
        step: u8::try_from(step).expect("bounded method"),
    }).collect())
}

fn step_goal(parent: &GoalStatus, kind: &NamedGoal, target: i32) -> GoalStatus {
    GoalStatus { kind: kind.clone(), target, ..parent.clone() }
}

fn materialize(view: &Deliberation, content: &Content, intention: &mut IntentionStatus) {
    let Some(goal) = view.mind.goals.get(usize::from(intention.goal)) else { return; };
    let mut cursor = usize::from(intention.step);
    let mut expansions = 0;
    while cursor < intention.steps.len() {
        if let BoundStep::Pending { method, step, goal: kind, target } = &intention.steps[cursor] {
            let definition = &content.methods[method.id.index()].steps[usize::from(*step)];
            let context = step_goal(goal, kind, *target);
            let depth = u8::from(method.id != intention.method.id);
            let bound = if definition.operator == StepOperator::Attend {
                let request = intention.steps[..cursor].iter().rev().find_map(|step| match step {
                    BoundStep::Act(act @ (Act::Propose { .. } | Act::AnnounceRaid { .. })) => Some(act), _ => None,
                });
                match request {
                    Some(Act::AnnounceRaid { boss, at, window }) => announced_raid_commitment(view, *boss, *at, window)
                        .map(|commitment| vec![BoundStep::Attend { commitment: commitment.id }]),
                    Some(Act::Propose { to, proposal, .. }) => applied_proposal(view, *to, proposal)
                        .filter(|commitment| definition.selector.as_deref() != Some("raid-meeting") || matches!(commitment.proposal, Proposal::RaidSignup { .. })
                            && commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.duty == ObligationDuty::Attend))
                        .map(|commitment| vec![BoundStep::Attend { commitment: commitment.id }]),
                    _ => bind_step(view, content, &context, definition, depth),
                }
            } else { bind_step(view, content, &context, definition, depth) };
            let Some(bound) = bound else { break; };
            intention.steps.splice(cursor..=cursor, bound);
            expansions += 1;
            assert!(expansions <= 2 * MAX_INTENTION_STEPS, "method expansion exceeds bounded subgoal budget");
            assert!(intention.steps.len() <= MAX_INTENTION_STEPS, "expanded method exceeds intention step budget");
            continue;
        }
        match &intention.steps[cursor] {
            BoundStep::Act(_) => cursor += 1,
            BoundStep::Repeat { until, goal: kind, target, .. } if condition(view, content, &step_goal(goal, kind, *target), until) => {
                if cursor == usize::from(intention.step) { intention.step = u8::try_from(cursor + 1).expect("bounded method"); }
                cursor += 1;
            }
            BoundStep::Action(Action::Travel { to }) if *to == view.me.location.id => {
                if cursor == usize::from(intention.step) { intention.step = u8::try_from(cursor + 1).expect("bounded method"); }
                cursor += 1;
            }
            _ => break,
        }
    }
    for assumption in assumptions(view, content, &intention.steps) {
        if !intention.assumptions.iter().any(|a| a.fact == assumption.fact) && intention.assumptions.len() < 4 {
            intention.assumptions.push(assumption);
        }
    }
}

fn method_candidates(view: &Deliberation, content: &Content) -> Vec<CandidateScore> {
    let mut candidates = Vec::new();
    for (slot, goal) in view.mind.goals.iter().enumerate() {
        if content.is_retired(goal.kind.id) { continue; }
        for &id in &content.goals[goal.kind.id.index()].methods {
            if content.is_retired(id) { continue; }
            let method = &content.methods[id.index()];
            let (utility, allowed, terms) = scores(view, content, &method.considerations, goal.priority);
            candidates.push(CandidateScore { id: id.0, goal: Some(u8::try_from(slot).expect("bounded goals")), utility,
                allowed: allowed && bind_method(view, content, goal, id, 0).is_some(), terms });
        }
    }
    candidates.sort_by_key(|c| (std::cmp::Reverse(c.utility), c.id, c.goal));
    candidates
}

fn career_candidates(view: &Deliberation, content: &Content) -> Vec<CandidateScore> {
    let mut result: Vec<_> = content.careers.iter().filter(|c| !content.is_retired(c.id)).map(|c| {
        let (utility, allowed, terms) = scores(view, content, &c.considerations, 0);
        CandidateScore { id: c.id.0, goal: None, utility, allowed, terms }
    }).collect();
    result.sort_by_key(|c| (std::cmp::Reverse(c.utility), c.id));
    result
}

fn potion_supply(view: &Deliberation, content: &Content) -> Option<LocationId> {
    if view.me.inventory.iter().any(|entry| entry.kind.id == content.population.potion && entry.qty > 0) { return None; }
    if view.here.vendors.iter().any(|vendor| vendor.stock.iter().any(|quote| quote.kind.id == content.population.potion && quote.buy_price <= uncommitted_col(view))) {
        return Some(view.me.location.id);
    }
    let kind = fact_kind(content, "vendor-price")?;
    view.beliefs.iter().filter(|belief| belief.fact.kind == kind && belief.fact.b == u32::from(content.population.potion.0) && belief.confidence.get() >= content.tuning.assumption_confidence)
        .filter_map(|belief| {
            let price = u32::try_from(belief.value).ok()?;
            let location = LocationId(u16::try_from(belief.fact.a).ok()?);
            if price > uncommitted_col(view) || location.index() >= content.locations.len() || !content.locations[location.index()].safe { return None; }
            route(view, content, location).map(|(_, minutes)| (minutes, price, location))
        }).min().map(|(_, _, location)| location)
}

fn health_emergency(view: &Observation, content: &Content) -> bool {
    ratio(view.me.hp, view.me.hp_max) <= i32::from(content.tuning.emergency_hp)
        || view.me.fatigue >= content.tuning.emergency_fatigue
}

// Followers budget the advertised group work rather than a private hunt they
// are not performing. A compatible group rest or known inn route can already
// provide recovery. Zero hunt fatigue needs no recovery.
fn combat_recovery_needed(view: &Deliberation, content: &Content) -> bool {
    if !hunt_fatigue_budget_exhausted(view, content) { return false; }
    let group = view.me.raid.as_ref().map(|raid| (&raid.leader, raid.next_action.as_ref()))
        .or_else(|| view.me.party.as_ref().filter(|party| !party.suspended).map(|party| (&party.leader, party.next_action.as_ref())));
    if let Some((leader, action)) = group && leader.id != view.me.id {
        return match action {
            Some(Action::Hunt { .. } | Action::Rest { .. } | Action::RestToHeal { .. }) => true,
            Some(Action::Travel { to }) => safe_town(view, content, false).filter(|town| *town != view.me.location.id)
                .and_then(|town| route(view, content, town)).is_some_and(|(first, _)| first == *to),
            _ => false,
        };
    }
    planned_combat_recovery_needed(view, content)
}

// An independent plan, including one resumed after leaving a group, looks
// through known travel to hunting. Other timed work stops that lookahead.
fn planned_combat_recovery_needed(view: &Deliberation, content: &Content) -> bool {
    if !hunt_fatigue_budget_exhausted(view, content) { return false; }
    view.mind.intention.as_ref().is_some_and(|intention| {
        intention.steps[usize::from(intention.step)..].iter().find_map(|step| match step {
            BoundStep::Act(_) => None,
            BoundStep::Action(Action::Travel { to }) | BoundStep::Repeat { action: Action::Travel { to }, .. } => {
                if route(view, content, *to).is_some() { None } else { Some(false) }
            }
            BoundStep::Action(Action::Hunt { .. }) | BoundStep::Repeat { action: Action::Hunt { .. }, .. } => Some(true),
            BoundStep::Pending { method, step, .. } => {
                let definition = &content.methods[method.id.index()].steps[usize::from(*step)];
                let StepOperator::Verb(id) = definition.operator else { return Some(false); };
                let verb = &content.verbs[id.index()];
                match verb.name.as_str() {
                    "travel" => if location_selector(view, content, definition.selector.as_deref().unwrap_or("best-hunting-zone"))
                        .and_then(|destination| route(view, content, destination)).is_some() { None } else { Some(false) },
                    "hunt" => Some(true),
                    _ if verb.kind == a2_content::VerbKind::Act => None,
                    _ => Some(false),
                }
            }
            _ => Some(false),
        }).unwrap_or(false)
    })
}

fn emergency(view: &Deliberation, content: &Content) -> bool {
    health_emergency(view, content) || potion_supply(view, content).is_some_and(|location| location != view.me.location.id)
}

fn obligation_score(view: &Deliberation, content: &Content, c: &CommitmentStatus, alternative: i32) -> ObligationScore {
    let partner = if c.proposer.id == view.me.id { &c.recipient } else { &c.proposer };
    let relationship = view.relationships.iter().find(|r| r.player.id == partner.id).map_or(0, |r| i32::from(r.trust) + i32::from(r.affinity));
    let keep = i32::from(content.tuning.obligation_base)
        + mul_pm(i32::from(content.tuning.obligation_loyalty_weight), Permille::new(trait_value(view, "loyalty")))
        + i32::try_from(mul_div(i64::from(relationship), i64::from(content.tuning.obligation_relationship_weight), 1000)).expect("relationship score fits");
    let travel = c.location.as_ref().and_then(|l| route(view, content, l.id)).map(|(_, minutes)| minutes);
    let horizon = view.mind.intention.as_ref().and_then(|i| i.steps.get(usize::from(i.step))).map_or(0, |step| match step {
        BoundStep::Action(Action::Hunt { hours } | Action::Rest { hours }) | BoundStep::Repeat { action: Action::Hunt { hours } | Action::Rest { hours }, .. } => u32::from(*hours) * MINUTES_PER_HOUR,
        BoundStep::Action(Action::Explore) => u32::from(content.tuning.explore_minutes),
        BoundStep::Action(Action::Wait { minutes }) => u32::from(*minutes),
        _ => 0,
    });
    let due = c.window.as_ref().is_none_or(|w| travel.is_some_and(|t| w.start <= now(view).plus_minutes(t.checked_add(horizon).expect("obligation horizon overflow"))) && now(view) <= w.end);
    ObligationScore { commitment: c.id, keep, alternative, due }
}

// Resolving one reply needs only that proposal's evidence. Reconstructing all
// career and method candidates adds unrelated planning work to every reply.
pub(crate) fn reply_reasons(view: &Observation, content: &Content, message: MessageId) -> Vec<Reason> {
    let view = &Deliberation::new(view, content);
    view.inbox.iter().find(|entry| entry.id == message).and_then(|entry| match &entry.content {
        MessageContent::Proposal(proposal) => Some(proposal_score(view, content, entry, proposal).terms),
        _ => None,
    }).unwrap_or_default()
}

pub fn trace(view: &Observation, content: &Content) -> DecisionTrace {
    let view = &Deliberation::new(view, content);
    let methods = method_candidates(view, content);
    let alternative = methods.iter().find(|c| c.allowed).map_or(0, |c| c.utility);
    DecisionTrace {
        retention: view.mind.intention.as_ref().map(|i| {
            let protected = now(view) < i.protected_until;
            let assumptions_valid = assumptions_valid(view, i);
            let inertia = i32::from(content.tuning.method_margin);
            RetentionScore { method: i.method.id, current: i.utility, best_alternative: alternative, inertia, protected, assumptions_valid,
                retained: assumptions_valid && !social_step_failed(view, i) && (view.failures.is_empty() || planned_episode_succeeded(view, i)) && (protected || alternative <= i.utility + inertia) }
        }),
        careers: career_candidates(view, content), methods,
        proposals: view.inbox.iter().filter_map(|m| match &m.content {
            MessageContent::Proposal(proposal) => Some(proposal_score(view, content, m, proposal)), _ => None,
        }).collect(),
        obligations: view.commitments.iter().filter(|c| matches!(c.state, CommitmentState::Accepted | CommitmentState::Active))
            .map(|c| obligation_score(view, content, c, alternative)).collect(),
    }
}

fn assumptions(view: &Observation, content: &Content, steps: &[BoundStep]) -> Vec<AssumptionStatus> {
    let targets: Vec<_> = steps.iter().filter_map(|s| match s { BoundStep::Action(Action::Travel { to }) | BoundStep::Repeat { action: Action::Travel { to }, .. } => Some(*to), _ => None }).collect();
    let fighting_boss = steps.iter().any(|step| match step {
        BoundStep::Action(Action::FightBoss) | BoundStep::Repeat { action: Action::FightBoss, .. } => true,
        BoundStep::Pending { method, step, .. } => match content.methods[method.id.index()].steps[usize::from(*step)].operator {
            StepOperator::Verb(id) => content.verbs[id.index()].name == "fight-boss", _ => false,
        },
        _ => false,
    });
    let players: Vec<_> = steps.iter().filter_map(|s| match s { BoundStep::Act(Act::Propose { to, .. }) => Some(*to), _ => None }).collect();
    let mut relevant: Vec<_> = view.beliefs.iter().filter(|b| {
        if b.confidence.get() < content.tuning.assumption_confidence { return false; }
        let name = content.facts[b.fact.kind.index()].name.as_str();
        (fighting_boss && name == "boss-pattern")
            || targets.iter().any(|target| b.fact.a == u32::from(target.0) && matches!(name, "location-exists" | "zone-danger"))
            || players.iter().any(|player| b.fact.a == player.0 && matches!(name, "player-alive" | "player-location" | "player-occupation"))
    }).collect();
    // Final-phase knowledge is the most consequential assumption in a boss plan.
    relevant.sort_by_key(|b| (content.facts[b.fact.kind.index()].name != "boss-pattern", std::cmp::Reverse(b.fact.b), b.fact.kind, b.fact.a));
    relevant.into_iter().take(4).map(|b| AssumptionStatus { fact: b.fact.clone(), value: b.value, confidence_min: Permille::new(i32::from(content.tuning.assumption_confidence)) }).collect()
}

// The actor's exact self-sign-up proves announcement succeeded even if a
// recipient's response wakes the organizer before the time action completes.
fn announced_raid_commitment<'a>(view: &'a Observation, boss: BossId, at: LocationId, window: &Window) -> Option<&'a CommitmentStatus> {
    view.commitments.iter().filter(|commitment| commitment.proposer.id == view.me.id && commitment.recipient.id == view.me.id
        && commitment.proposal == (Proposal::RaidSignup { boss })
        && commitment.location.as_ref().is_some_and(|location| location.id == at)
        && commitment.window.as_ref() == Some(window)
        && commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.duty == ObligationDuty::Attend))
        .max_by_key(|commitment| commitment.id)
}

fn applied_raid_announcement(view: &Observation, boss: BossId, at: LocationId, window: &Window) -> bool {
    announced_raid_commitment(view, boss, at, window).is_some()
}

fn planned_episode_succeeded(view: &Observation, intention: &IntentionStatus) -> bool {
    if let Some(BoundStep::Act(act)) = intention.steps.get(usize::from(intention.step)) {
        match act {
            Act::Propose { to, proposal, .. } => return applied_proposal(view, *to, proposal).is_some(),
            Act::AnnounceRaid { boss, at, window } => return applied_raid_announcement(view, *boss, *at, window),
            _ => {},
        }
    }
    if now(view) <= intention.last_step_at { return false; }
    let Some(outcome) = &view.last_outcome else { return false; };
    if let Some(step) = intention.steps.get(usize::from(intention.step)) {
        match step {
            BoundStep::Act(Act::Propose { to, proposal, .. }) => return applied_proposal(view, *to, proposal).is_some(),
            BoundStep::Act(_) | BoundStep::Pending { .. } | BoundStep::Attend { .. } => return false,
            BoundStep::Action(action) | BoundStep::Repeat { action, .. } => return match (action, &outcome.action) {
                (Action::Travel { to }, Action::Travel { .. }) => *to == view.me.location.id,
                (Action::Hunt { .. }, Action::Hunt { .. }) => true,
                (Action::HangOut { .. }, Action::HangOut { .. }) => true,
                _ => *action == outcome.action,
            },
        }
    }
    false
}

fn advance(view: &Deliberation, content: &Content, intention: &mut IntentionStatus) {
    // A received response can wake the proposer before time advances. The actual
    // matching commitment proves this instant act succeeded without a timestamp trick.
    while let Some(BoundStep::Act(act)) = intention.steps.get(usize::from(intention.step)) {
        let applied = match act {
            Act::Propose { to, proposal, .. } => applied_proposal(view, *to, proposal).is_some(),
            Act::AnnounceRaid { boss, at, window } => applied_raid_announcement(view, *boss, *at, window),
            _ => false,
        };
        if !applied { break; }
        intention.step = intention.step.checked_add(1).expect("bounded intention");
    }
    if now(view) <= intention.last_step_at { return; }
    let Some(outcome) = &view.last_outcome else { return; };
    let mut cursor = usize::from(intention.step);
    while cursor < intention.steps.len() {
        match &intention.steps[cursor] {
            BoundStep::Act(_) => cursor += 1,
            BoundStep::Action(Action::Travel { to }) if *to == view.me.location.id => cursor += 1,
            BoundStep::Attend { commitment } if view.commitments.iter().find(|c| c.id == *commitment).is_none_or(|c| !matches!(c.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active)) => cursor += 1,
            _ => break,
        }
    }
    match intention.steps.get(cursor) {
        Some(BoundStep::Repeat { action, until, goal: kind, target }) => {
            let same_operator = match (action, &outcome.action) {
                (Action::Hunt { .. }, Action::Hunt { .. }) => true,
                _ => *action == outcome.action,
            };
            if same_operator && view.mind.goals.get(usize::from(intention.goal)).is_some_and(|goal| condition(view, content, &step_goal(goal, kind, *target), until)) {
                intention.step = u8::try_from(cursor + 1).expect("bounded intention");
            }
        }
        Some(BoundStep::Action(action)) => {
            let matches = match action {
                Action::Travel { .. } => matches!(outcome.action, Action::Travel { .. }),
                Action::HangOut { .. } => matches!(outcome.action, Action::HangOut { .. }),
                _ => outcome.action == *action,
            };
            if matches {
                let completed = !matches!(action, Action::Travel { .. });
                intention.step = u8::try_from(cursor + usize::from(completed)).expect("bounded intention");
            }
        }
        Some(BoundStep::Pending { .. }) | None if matches!(outcome.action, Action::Wait { .. } | Action::HangOut { .. } | Action::Travel { .. }) => {
            intention.step = u8::try_from(cursor).expect("bounded intention");
        }
        _ => {}
    }
    intention.last_step_at = now(view);
}

/// Daily strategy changes are distinct from wake-level plan progress and recovery.
pub fn review(view: &Observation, content: &Content) -> MindStatus {
    review_with_cause(view, content).0
}

pub fn review_with_cause(view: &Observation, content: &Content) -> (MindStatus, ReviewCause) {
    let (mind, cause, _) = review_with_transitions(view, content);
    (mind, cause)
}

/// Lifecycle events are captured at mutation boundaries, including same-time re-adoption.
pub fn review_with_transitions(view: &Observation, content: &Content) -> (MindStatus, ReviewCause, Vec<GoalTransition>) {
    review_in(&mut view.clone(), content)
}

/// Reviews the mind of whoever `observation` is of, and returns the reviewed mind.
///
/// Methods are chosen as the reviewed mind would choose them, which is the same
/// observation around another mind. That mind is put into `observation` for as long as
/// the choosing takes and the one it came with is put back, so a review never copies what
/// someone sees in order to think about it. `observation` is the same before and after.
pub(crate) fn review_in(observation: &mut Observation, content: &Content) -> (MindStatus, ReviewCause, Vec<GoalTransition>) {
    let (mind, mut cause, transitions, cleaning_up, at) = match reviewed_goals(&Deliberation::new(observation, content), content) {
        Goals::Reviewed { mind, cause, transitions, cleaning_up, at } => (mind, cause, transitions, cleaning_up, at),
        Goals::Settled(mind, cause, transitions) => return (mind, cause, transitions),
    };
    let held = std::mem::replace(&mut observation.mind, mind);
    let chosen = {
        let reviewed = Deliberation::new(observation, content);
        let candidates = method_candidates(&reviewed, content);
        candidates.iter().find(|c| c.allowed).and_then(|best| {
            let mind = &reviewed.mind;
            let replace = mind.intention.as_ref().is_none_or(|i| !cleaning_up && at >= i.protected_until && best.utility > i.utility + i32::from(content.tuning.method_margin));
            if !replace { return None; }
            let goal_slot = best.goal.expect("method has goal");
            let goal = &mind.goals[usize::from(goal_slot)];
            let method = &content.methods[usize::from(best.id)];
            let steps = bind_method(&reviewed, content, goal, method.id, 0).expect("candidate was bindable");
            let assumptions = assumptions(&reviewed, content, &steps);
            Some(IntentionStatus { goal: goal_slot, method: NamedMethod { id: method.id, name: method.name.clone() }, step: 0, steps, last_step_at: at, assumptions, utility: best.utility,
                started: at, protected_until: at.plus_minutes(u32::from(method.min_minutes)), failures: 0, reasons: top_reasons(best.terms.clone()) })
        })
    };
    if let Some(intention) = chosen {
        if cause == ReviewCause::Retained { cause = if observation.mind.intention.is_some() { ReviewCause::Voluntary } else { ReviewCause::Initial }; }
        observation.mind.intention = Some(intention);
    }
    if let Some(mut intention) = observation.mind.intention.take() {
        let reviewed = Deliberation::new(observation, content);
        materialize(&reviewed, content, &mut intention);
        if intention.started == at {
            let mut reasons = intention.reasons.clone();
            reasons.extend(intention.assumptions.iter().filter_map(|a| {
                let belief = reviewed.beliefs.iter().find(|b| b.fact == a.fact)?;
                let reference = ReasonRef::Belief(a.fact.clone());
                if intention.reasons.iter().any(|r| r.reference == reference) { return None; }
                Some(Reason { reference, weight: i32::from(belief.confidence.get()) })
            }));
            intention.reasons = top_reasons(reasons);
        }
        observation.mind.intention = Some(intention);
    }
    (std::mem::replace(&mut observation.mind, held), cause, transitions)
}

/// What the first half of a review comes to.
enum Goals {
    /// Nothing further to weigh: this is the review's answer.
    Settled(MindStatus, ReviewCause, Vec<GoalTransition>),
    /// Career and goals are reviewed and a method is still to be chosen. `cleaning_up`
    /// says an accepted quest is still being seen through; `at` is the time.
    Reviewed { mind: MindStatus, cause: ReviewCause, transitions: Vec<GoalTransition>, cleaning_up: bool, at: SimTime },
}

/// The first half of a review: career and goals, judged with the mind as it stands.
fn reviewed_goals(view: &Deliberation<'_>, content: &Content) -> Goals {
    let mut transitions = Vec::new();
    let mut mind = view.mind.clone();
    let mut cause = ReviewCause::Retained;
    if !view.me.alive || content.careers.is_empty() { return Goals::Settled(mind, cause, transitions); }
    let daily = mind.last_review_day != Some(view.time.day);
    if daily {
        let candidates = career_candidates(view, content);
        let best = candidates.iter().find(|c| c.allowed).expect("no feasible career in playable pack");
        let current = mind.career.as_ref().and_then(|career| candidates.iter().find(|c| c.id == career.id.0));
        let shock = recent_career_shock(view).is_some();
        let margin = if shock { i32::try_from(mul_div(i64::from(content.tuning.career_margin), 1, 2)).expect("margin fits") } else { i32::from(content.tuning.career_margin) };
        let required = if shock { u8::try_from(mul_div(i64::from(content.tuning.career_reviews), 1, 2)).expect("review count fits").max(1) } else { content.tuning.career_reviews };
        let should_switch = match current {
            None => true,
            Some(current) if current.id == best.id => { mind.candidate_career = None; mind.candidate_reviews = 0; false }
            Some(current) if !current.allowed || best.utility >= current.utility + margin => {
                if mind.candidate_career.as_ref().is_some_and(|c| c.id.0 == best.id) {
                    mind.candidate_reviews = mind.candidate_reviews.saturating_add(1);
                } else {
                    let def = &content.careers[usize::from(best.id)];
                    mind.candidate_career = Some(NamedCareer { id: def.id, name: def.name.clone() });
                    mind.candidate_reviews = 1;
                }
                mind.candidate_reviews >= required
            }
            Some(_) => { mind.candidate_career = None; mind.candidate_reviews = 0; false }
        };
        if should_switch {
            cause = if mind.career.is_none() { ReviewCause::Initial } else { ReviewCause::CareerChanged };
            let def = &content.careers[usize::from(best.id)];
            mind.career = Some(NamedCareer { id: def.id, name: def.name.clone() });
            mind.career_since = now(view);
            mind.candidate_career = None;
            mind.candidate_reviews = 0;
            for goal in mind.goals.drain(..) {
                transitions.push(if goal_completed(view, content, &goal) { GoalTransition::Achieved(goal) } else { GoalTransition::Abandoned(goal) });
            }
            mind.intention = None;
        }
        mind.last_review_day = Some(view.time.day);
    }
    if emergency(view, content) {
        if let Some(intention) = mind.intention.as_mut()
            && let Some(BoundStep::Repeat { until, goal: kind, target, .. }) = intention.steps.get(usize::from(intention.step))
            && mind.goals.get(usize::from(intention.goal)).is_some_and(|goal| condition(view, content, &step_goal(goal, kind, *target), until)) {
            intention.step = intention.step.checked_add(1).expect("bounded repeated step");
        }
        return Goals::Settled(mind, ReviewCause::Emergency, transitions);
    }
    if let Some(mut intention) = mind.intention.take() {
        let method = &content.methods[intention.method.id.index()];
        let priority = mind.goals.get(usize::from(intention.goal)).map_or(0, |g| g.priority);
        let (utility, allowed, _) = scores(view, content, &method.considerations, priority);
        intention.utility = utility;
        let valid = allowed && !content.is_retired(intention.method.id) && assumptions_valid(view, &intention) && !training_source_exhausted(view, content, &intention);
        if social_step_failed(view, &intention) || !view.failures.is_empty() && !planned_episode_succeeded(view, &intention) {
            cause = ReviewCause::Failure;
            if let Some(goal) = mind.goals.get_mut(usize::from(intention.goal)) { goal.failures = goal.failures.saturating_add(1); }
        } else if valid {
            advance(view, content, &mut intention);
            materialize(view, content, &mut intention);
            let blocked = matches!(intention.steps.get(usize::from(intention.step)), Some(BoundStep::Pending { .. }))
                && now(view) >= intention.started.plus_minutes(u32::from(content.tuning.max_episode_minutes));
            if blocked {
                if let Some(goal) = mind.goals.get_mut(usize::from(intention.goal)) { goal.failures = goal.failures.saturating_add(1); }
                cause = ReviewCause::Failure;
            } else if usize::from(intention.step) < intention.steps.len() { mind.intention = Some(intention); }
            else if let Some(goal) = mind.goals.get(usize::from(intention.goal)).filter(|goal| !goal_completed(view, content, goal))
                && let Some(steps) = bind_method(view, content, goal, intention.method.id, 0) {
                // A method cycle can repeat while its purpose remains unmet. Retain
                // the tenure and original protection deadline across those cycles.
                intention.steps = steps;
                intention.step = 0;
                intention.last_step_at = now(view);
                intention.assumptions = assumptions(view, content, &intention.steps);
                materialize(view, content, &mut intention);
                mind.intention = Some(intention);
            } else if cause == ReviewCause::Retained { cause = ReviewCause::MethodCompleted; }
        } else if cause == ReviewCause::Retained { cause = ReviewCause::AssumptionBroken; }
    }
    // Slot indexes in an intention refer to this vector, so compaction always invalidates it.
    for goal in &mut mind.goals {
        let definition = &content.goals[goal.kind.id.index()];
        for (index, abandon) in definition.abandon_if.iter().enumerate() {
            let index = u8::try_from(index).expect("bounded goal predicates");
            if condition(view, content, goal, &abandon.condition) {
                if !goal.abandonment.iter().any(|timer| timer.condition == index) { goal.abandonment.push(GoalAbandonStatus { condition: index, since: now(view) }); }
            } else { goal.abandonment.retain(|timer| timer.condition != index); }
        }
    }
    let quest_cleanup = mind.intention.as_ref().filter(|_| view.me.quests.iter().any(|quest| quest.accepted && !quest.completed))
        .filter(|intention| intention.steps[usize::from(intention.step)..].iter().any(|step| match step {
            BoundStep::Act(Act::TurnIn { .. }) => true,
            BoundStep::Pending { method, step, .. } => match content.methods[method.id.index()].steps[usize::from(*step)].operator {
                StepOperator::Verb(id) => content.verbs[id.index()].name == "turn-in", _ => false,
            },
            _ => false,
        })).map(|intention| intention.goal);
    let previous = mind.goals.len();
    mind.goals.retain(|goal| {
        let retain = !goal.abandonment.iter().any(|timer| now(view).0.saturating_sub(timer.since.0) >= u32::from(content.goals[goal.kind.id.index()].abandon_if[usize::from(timer.condition)].days) * MINUTES_PER_DAY);
        if !retain { transitions.push(if goal_completed(view, content, goal) { GoalTransition::Achieved(goal.clone()) } else { GoalTransition::Abandoned(goal.clone()) }); }
        retain
    });
    mind.goals.retain(|goal| {
        let complete = goal_completed(view, content, goal);
        let cleanup = quest_cleanup.is_some_and(|slot| view.mind.goals.get(usize::from(slot)).is_some_and(|active| active.kind.id == goal.kind.id));
        let retain = !content.is_retired(goal.kind.id) && (!complete || cleanup) && u16::from(goal.failures) < content.goals[goal.kind.id.index()].abandon_after_failures;
        if !retain { transitions.push(if complete { GoalTransition::Achieved(goal.clone()) } else { GoalTransition::Abandoned(goal.clone()) }); }
        retain
    });
    if mind.goals.len() != previous {
        mind.intention = None;
        if cause == ReviewCause::Retained || cause == ReviewCause::MethodCompleted { cause = ReviewCause::GoalCompleted; }
    }
    if daily {
        let career = &content.careers[mind.career.as_ref().expect("career chosen").id.index()];
        let mut proposals = career.goals.clone();
        proposals.sort_by_key(|(id, priority)| (std::cmp::Reverse(*priority), *id));
        for (id, priority) in proposals {
            if content.is_retired(id) { continue; }
            if let Some(goal) = mind.goals.iter_mut().find(|g| g.kind.id == id) { goal.priority = i32::from(priority); continue; }
            if mind.goals.len() == 3 { break; }
            let def = &content.goals[id.index()];
            if def.complete == "knowledge-sales-at-least" && view.me.knowledge_sales_this_week >= u32::from(content.tuning.knowledge_sales_week_target) { continue; }
            mind.goals.push(GoalStatus { kind: NamedGoal { id, name: def.name.clone() }, origin: if def.name == "keep-company" { friend(view).and_then(|id| view.relationships.iter().find(|r| r.player.id == id)).map_or_else(|| GoalOrigin::Career(mind.career.clone().expect("career chosen")), |r| GoalOrigin::Relationship(r.player.clone())) } else { GoalOrigin::Career(mind.career.clone().expect("career chosen")) }, abandonment: Vec::new(), target: target(view, content, id), priority: i32::from(priority), progress: Permille::ZERO, failures: 0, created: now(view) });
            transitions.push(GoalTransition::Adopted(mind.goals.last().expect("goal just adopted").clone()));
        }
    }
    for goal in &mut mind.goals { goal.progress = goal_progress(view, content, goal); }
    Goals::Reviewed { mind, cause, transitions, cleaning_up: quest_cleanup.is_some(), at: now(view) }
}

fn quest_ready(view: &Observation, quest: &QuestStatus) -> bool {
    view.me.inventory.iter().filter(|entry| entry.kind.id == quest.needs.kind.id).map(|entry| u32::from(entry.qty)).sum::<u32>() >= u32::from(quest.needs.qty)
}

// After handover, custody and supplied materials enable an independent work trip.
// The agreed meeting remains the place for returning the completed weapon.
fn commission_work(view: &Deliberation, content: &Content, commitment: &CommitmentStatus) -> Option<Action> {
    let obligation = commitment.obligations.iter().find(|obligation| obligation.player.id == view.me.id && obligation.state == ObligationState::Pending && matches!(obligation.duty, ObligationDuty::Upgrade { .. }))?;
    let ObligationDuty::Upgrade { item, plus } = obligation.duty else { unreachable!("filtered upgrade duty"); };
    let smithing = skill_id(content, Some("smithing"))?;
    if !view.me.skills.iter().any(|skill| skill.skill.id == smithing)
        || !view.me.inventory.iter().any(|entry| entry.item == Some(item) && entry.plus.checked_add(1) == Some(plus))
        || !content.upgrades.iter().find(|recipe| recipe.plus == u16::from(plus)).is_some_and(|recipe| recipe.needs.iter().all(|(kind, quantity)| {
            view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>() >= u32::from(*quantity)
        })) { return None; }
    if content.locations[view.me.location.id.index()].safe { return Some(Action::Upgrade { item, plus, commission: Some(commitment.id) }); }
    let workshop = safe_town(view, content, false)?;
    route(view, content, workshop).map(|(to, _)| Action::Travel { to })
}

fn attend(view: &Deliberation, content: &Content, commitment: CommitmentId) -> Option<Action> {
    let c = view.commitments.iter().find(|c| c.id == commitment)?;
    if c.state == CommitmentState::Proposed {
        return Some(Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) });
    }
    if !matches!(c.state, CommitmentState::Accepted | CommitmentState::Active) { return None; }
    if let Some(work) = commission_work(view, content, c) { return Some(work); }
    if let Some(location) = &c.location && location.id != view.me.location.id {
        return route(view, content, location.id).map(|(to, _)| Action::Travel { to });
    }
    // Once attendance has started, another participant's arrival or the deadline
    // resolves it. Polling the already-passed start cannot hasten either event.
    let minutes = c.window.as_ref().map_or(u32::from(content.tuning.max_episode_minutes), |window| {
        let boundary = if now(view) < window.start { window.start } else { window.end };
        boundary.0.saturating_sub(now(view).0).max(1)
    });
    Some(Action::Wait { minutes: u16::try_from(minutes.min(u32::from(content.tuning.max_episode_minutes))).expect("bounded wait") })
}

fn next_action(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    let intention = view.mind.intention.as_ref()?;
    for (offset, step) in intention.steps[usize::from(intention.step)..].iter().enumerate() {
        match step {
            BoundStep::Act(Act::Propose { to, proposal, .. }) if applied_proposal(view, *to, proposal).is_some() => {},
            BoundStep::Act(Act::AnnounceRaid { boss, at, window }) if applied_raid_announcement(view, *boss, *at, window) => {},
            BoundStep::Act(act) => {
                if !routine_purchase_available(view, act, acts) { return None; }
                acts.push(act.clone());
            },
            BoundStep::Pending { .. } => return None,
            BoundStep::Attend { commitment } => if let Some(action) = attend(view, content, *commitment) { return Some(action); },
            BoundStep::Action(Action::Travel { to }) => {
                if *to != view.me.location.id { return route(view, content, *to).map(|(to, _)| Action::Travel { to }); }
            }
            BoundStep::Action(Action::Hunt { .. }) | BoundStep::Repeat { action: Action::Hunt { .. }, .. } => {
                let index = usize::from(intention.step) + offset;
                if let Some(destination) = intention.steps[..index].iter().rev().find_map(|step| match step {
                    BoundStep::Action(Action::Travel { to }) => Some(*to), _ => None,
                }) && destination != view.me.location.id {
                    return route(view, content, destination).map(|(to, _)| Action::Travel { to });
                }
                return Some(Action::Hunt { hours: hunt_hours(view, content) });
            },
            BoundStep::Action(Action::HangOut { .. }) | BoundStep::Repeat { action: Action::HangOut { .. }, .. } => return tavern_attendance(view, content).map(|(_, action)| action),
            BoundStep::Action(action) | BoundStep::Repeat { action, .. } => return Some(action.clone()),
        }
    }
    None
}

/// What an authored verb of fixed length takes.
fn verb_minutes(content: &Content, name: &str) -> u32 {
    u32::from(content.verbs.iter().find(|verb| verb.name == name).unwrap_or_else(|| panic!("{name} verb exists")).min_minutes)
}

fn action_minutes(view: &Deliberation, content: &Content, action: &Action) -> u32 {
    match action {
        Action::Travel { to } => route(view, content, *to).map_or(u32::from(content.tuning.max_episode_minutes), |(_, minutes)| minutes),
        Action::Hunt { hours } | Action::Rest { hours } | Action::RestToHeal { hours } => u32::from(*hours) * MINUTES_PER_HOUR,
        // A choice in a fight takes no time of its own: the fight's time is the episode's.
        Action::BattleMove { .. } => 0,
        Action::Treat { .. } => verb_minutes(content, "treat"),
        Action::CraftProsthetic { .. } => verb_minutes(content, "craft-prosthetic"),
        Action::Explore => u32::from(content.tuning.explore_minutes),
        Action::HangOut { slot } => content.locations[view.me.location.id.index()].tavern_sessions.get(usize::from(*slot))
            .map_or(0, |(_, end)| u32::from(*end).saturating_sub(view.time.minute_of_day)),
        Action::Wait { minutes } => u32::from(*minutes),
        Action::Upgrade { .. } => u32::from(content.tuning.upgrade_minutes),
        Action::Repair { .. } => u32::from(content.tuning.repair_minutes),
        Action::WriteGuide { .. } => u32::from(content.tuning.write_guide_minutes),
        Action::CopyGuide { .. } => u32::from(content.tuning.copy_guide_minutes),
        Action::FightBoss => u32::from(content.verbs.iter().find(|verb| verb.name == "fight-boss").expect("boss fight verb exists").max_minutes.min(content.tuning.max_episode_minutes)),
    }
}

/// Leading others right now: whatever this one does next, a company does with them.
fn leads_company(view: &Observation) -> bool {
    view.me.raid.as_ref().is_some_and(|raid| raid.leader.id == view.me.id && raid.members.len() > 1)
        || view.me.party.as_ref().is_some_and(|party| !party.suspended && party.leader.id == view.me.id && party.members.len() > 1)
}

fn group_follower(view: &Observation) -> bool {
    view.me.raid.as_ref().is_some_and(|raid| raid.leader.id != view.me.id)
        || view.me.party.as_ref().is_some_and(|party| !party.suspended && party.leader.id != view.me.id)
}

// Raid membership has value when the advertised work takes the raid toward its boss:
// a known first hop or a fight at the matching room proves that progress; unrelated
// travel, waiting and unknown routes supply none. Having mustered is an obligation
// like any other that was accepted, and whoever also wants the boss dead has their own
// reason on top of it.
fn raid_goal_progress_value(view: &Deliberation, content: &Content, action: &Action) -> i32 {
    let Some(room) = location_selector(view, content, "own-raid-boss-room") else { return 0; };
    let advances = match action {
        Action::Travel { to } if room != view.me.location.id => route(view, content, room).is_some_and(|(first, _)| first == *to),
        Action::FightBoss => room == view.me.location.id,
        _ => false,
    };
    if !advances { return 0; }
    let priority = view.mind.goals.iter().filter(|goal| !content.is_retired(goal.kind.id) && content.goals[goal.kind.id.index()].name == "clear-boss")
        .map(|goal| goal.priority).max().unwrap_or(0);
    priority + i32::from(content.tuning.obligation_base)
}

fn leaves_group(view: &Deliberation, content: &Content) -> bool {
    let group = view.me.raid.as_ref().map(|raid| (&raid.leader, raid.next_action.as_ref()))
        .or_else(|| view.me.party.as_ref().filter(|party| !party.suspended).map(|party| (&party.leader, party.next_action.as_ref())));
    let Some((leader, action)) = group else { return false; };
    if leader.id == view.me.id { return false; }
    if emergency(view, content) || combat_recovery_needed(view, content) {
        let compatible = match action {
            Some(Action::Travel { to }) => {
                let destination = if health_emergency(view, content) || combat_recovery_needed(view, content) { safe_town(view, content, false) } else { potion_supply(view, content) };
                destination.and_then(|destination| route(view, content, destination)).is_some_and(|(first, _)| first == *to)
            }
            Some(Action::Rest { .. } | Action::RestToHeal { .. }) if (health_emergency(view, content) || combat_recovery_needed(view, content)) && content.locations[view.me.location.id.index()].safe => {
                view.here.inn.as_ref().is_some_and(|quote| quote.fee <= view.me.col)
            }
            _ => false,
        };
        return !compatible;
    }
    let alternative = view.mind.intention.as_ref().map_or(0, |intention| intention.utility);
    let preferred = view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .filter_map(|commitment| {
            let score = obligation_score(view, content, commitment, alternative);
            if !score.due || score.keep < score.alternative { return None; }
            attend(view, content, commitment.id).map(|chosen| (score.keep, commitment, chosen))
        }).min_by_key(|(keep, commitment, _)| (std::cmp::Reverse(*keep), commitment.id));
    if let Some((_, commitment, chosen)) = preferred
        && commission_work(view, content, commitment).is_some() {
        let compatible_travel = matches!((&chosen, action), (Action::Travel { to: own }, Some(Action::Travel { to: group })) if own == group);
        if !compatible_travel { return true; }
    }
    let Some(action) = action else { return false; };
    if !willing_to_party(view,leader.id) { return true; }
    let destination = match action { Action::Travel { to } => *to, _ => view.me.location.id };
    let hazardous = !content.locations[destination.index()].safe && matches!(action, Action::Travel { .. } | Action::Hunt { .. } | Action::Explore | Action::FightBoss);
    if hazardous && (risk(view, content, destination) > 0 || emergency(view, content)) { return true; }
    if matches!(action, Action::FightBoss) && u16::from(view.me.level) < content.tuning.raid_min_level { return true; }
    if let Some(planned) = next_action(view, content, &mut Vec::new()) {
        let compatible = match (&planned, action) {
            (Action::Travel { to: own }, Action::Travel { to: group }) => own == group,
            (Action::Hunt { .. }, Action::Hunt { .. }) | (Action::Rest { .. } | Action::RestToHeal { .. }, Action::Rest { .. } | Action::RestToHeal { .. })
                | (Action::Wait { .. }, Action::Wait { .. }) => true,
            _ => planned == *action,
        };
        let relationship = view.relationships.iter().find(|edge| edge.player.id == leader.id).map_or(0, |edge| i32::from(edge.affinity) + i32::from(edge.trust));
        let staying = mul_pm(i32::from(content.tuning.obligation_loyalty_weight), Permille::new(trait_value(view, "loyalty")))
            + i32::try_from(mul_div(i64::from(relationship), i64::from(content.tuning.obligation_relationship_weight), 1000)).expect("group relationship score fits")
            + i32::from(content.tuning.method_margin) + raid_goal_progress_value(view, content, action);
        if !compatible && alternative > staying { return true; }
    }
    view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .filter(|commitment| commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id && obligation.state == ObligationState::Pending))
        .any(|commitment| {
            let score = obligation_score(view, content, commitment, alternative);
            let Some(window) = &commitment.window else { return false; };
            let travel_back = commitment.location.as_ref().and_then(|location| route(view, content, location.id)).map_or(0, |(_, minutes)| minutes);
            score.keep >= alternative && window.start <= now(view).plus_minutes(action_minutes(view, content, action).checked_add(travel_back).expect("leave-by horizon overflow"))
                && commitment.location.as_ref().is_some_and(|location| location.id != destination)
        })
}

fn policy(view: &Observation, content: &Content) -> Policy {
    let eval = |name: &str, argument: &str| content.curves.iter().find(|c| c.name == name)
        .unwrap_or_else(|| panic!("missing policy curve {name}")).curve.eval(trait_value(view, argument));
    let potion = eval("policy-potion-by-boldness", "boldness");
    let retreat = eval("policy-retreat-by-boldness", "boldness");
    let talk = eval("policy-talk-by-sociability", "sociability");
    assert!((0..=1000).contains(&potion) && (0..=1000).contains(&retreat), "policy health thresholds must be permille");
    assert!((0..=4).contains(&talk), "policy conversations exceed social capacity");
    let share = match eval("policy-share-by-greed", "greed") {
        0 => ShareMode::Open, 1 => ShareMode::Guarded, 2 => ShareMode::Secretive,
        other => panic!("invalid authored share mode {other}"),
    };
    // How fights are fought is not this controller's to change: it keeps whatever is set.
    Policy { potion_below: Permille::new(potion), retreat_below: Permille::new(retreat), tavern_talk: u8::try_from(talk).expect("validated talk capacity"), share, fights: view.me.policy.fights.clone() }
}

// Broken weapons contribute half their listed attack. Compare effective attack
// rather than plus labels so a stronger quest reward can replace a starting blade.
fn weapon_attack(content: &Content, kind: ItemKindId, plus: u8, durability: u16) -> u32 {
    let item = &content.items[kind.index()];
    let attack = u32::from(item.attack) + u32::from(item.per_plus) * u32::from(plus);
    if durability == 0 { u32::try_from(mul_div(i64::from(attack), 1, 2)).expect("weapon attack fits") } else { attack }
}

// Equip working owned weapons by effective attack and owned armor by base
// defense. Armor has no wear penalty; item IDs resolve otherwise equal choices.
fn equip_owned(view: &Observation, content: &Content, acts: &mut Vec<Act>) {
    for kind in [ItemKind::Weapon, ItemKind::Armor] {
        let candidate = view.me.inventory.iter().filter(|entry| entry.item.is_some() && !content.is_retired(entry.kind.id) && content.items[entry.kind.id.index()].kind == kind)
            .filter(|entry| kind == ItemKind::Armor || entry.durability > 0)
            .min_by_key(|entry| {
                let (strength, durability) = match kind {
                    ItemKind::Weapon => (weapon_attack(content, entry.kind.id, entry.plus, entry.durability), entry.durability),
                    ItemKind::Armor => (u32::from(content.items[entry.kind.id.index()].defense), 0),
                    _ => unreachable!("only wearable equipment is selected"),
                };
                (std::cmp::Reverse(strength), std::cmp::Reverse(durability), entry.item)
            });
        if let Some(best) = candidate {
            let improves = match kind {
                ItemKind::Weapon => view.me.weapon.as_ref().is_none_or(|weapon| weapon_attack(content, best.kind.id, best.plus, best.durability) > weapon_attack(content, weapon.kind.id, weapon.plus, weapon.durability)),
                ItemKind::Armor => content.items[best.kind.id.index()].defense > view.me.armor.as_ref().map_or(0, |armor| content.items[armor.kind.id.index()].defense),
                _ => unreachable!("only wearable equipment is selected"),
            };
            if improves { acts.push(Act::Equip { item: best.item.expect("filtered unique equipment") }); }
        }
    }
}

/// Whether a rest that is about to be taken should be taken in bed: something is mending
/// that lying still would mend sooner, or nerve is shaken. It costs nothing a rest does
/// not, so it only needs to be long enough to count as one.
fn bed_rest_wanted(view: &Observation, content: &Content, hours: u8) -> bool {
    let Some(verb) = content.verbs.iter().find(|verb| verb.name == "rest-to-heal") else { return false; };
    if u32::from(hours) * MINUTES_PER_HOUR < u32::from(verb.min_minutes) { return false; }
    view.me.stress >= view.me.stress_shaken
        || view.me.injuries.iter().any(|injury| injury.severity >= 2 && injury.mends.is_some() && (injury.treated || !injury.needs_treatment))
}

/// Seeing to the body borrows an episode the way mending a blade does: a wound that
/// wants setting is set at the first safe place, and a smith makes a part for whoever
/// in front of them is missing one, themself first.
fn tend_body(view: &Observation, content: &Content) -> Option<Action> {
    // A leader's episode is the company's: their own body waits until they are not holding others to it.
    if !content.locations[view.me.location.id.index()].safe || !view.failures.is_empty() || leads_company(view) { return None; }
    if content.verbs.iter().any(|verb| verb.name == "treat") && view.me.injuries.iter().any(|injury| injury.needs_treatment && !injury.treated && !injury.permanent) {
        return Some(Action::Treat { patient: view.me.id });
    }
    let smith = skill_id(content, Some("smithing")).is_some_and(|skill| view.me.skills.iter().any(|slotted| slotted.skill.id == skill));
    if !smith || !content.verbs.iter().any(|verb| verb.name == "craft-prosthetic") { return None; }
    if let Some(lost) = view.me.injuries.iter().find(|injury| injury.wound.is_none() && injury.prosthetic.is_none()) {
        return Some(Action::CraftProsthetic { patient: view.me.id, part: lost.part });
    }
    view.here.players.iter().filter_map(|other| other.missing_parts.first().map(|part| (other.player.id, *part))).min()
        .map(|(patient, part)| Action::CraftProsthetic { patient, part })
}

/// Maintenance borrows an episode without changing the intention that needs the equipment.
/// A blade worn to nothing comes first; armor worn to nothing after it.
fn maintain_weapon(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    let worn_out = |piece: &&EquipmentStatus| piece.durability == 0 && content.items[piece.kind.id.index()].durability > 0;
    // A leader keeps a company standing about for a blade they cannot fight without, not for a coat.
    let weapon = view.me.weapon.as_ref().filter(|weapon| weapon.durability == 0).or_else(|| view.me.armor.as_ref().filter(worn_out).filter(|_| !leads_company(view)))?;
    if acts.iter().any(|act| matches!(act, Act::Equip { item } if view.me.inventory.iter().any(|entry| entry.item == Some(*item) && content.items[entry.kind.id.index()].kind == ItemKind::Weapon))) { return None; }
    let own_smithing = skill_id(content, Some("smithing")).is_some_and(|skill| view.me.skills.iter().any(|slotted| slotted.skill.id == skill));
    if content.locations[view.me.location.id.index()].safe {
        if own_smithing { return Some(Action::Repair { item: weapon.item }); }
        if let Some(vendor) = view.here.vendors.iter().find(|vendor| vendor.services.iter().any(|quote| matches!(quote, NpcServiceQuote::Repair { item, fee } if *item == weapon.item && *fee <= uncommitted_col(view)))) {
            acts.push(Act::NpcService { vendor: vendor.vendor.id, service: NpcService::Repair, item: weapon.item });
            return None;
        }
    }
    // A broken blade is worth a journey; worn-out armor is mended when the road next passes a
    // smith, and never turns a company around.
    if view.me.weapon.as_ref().is_none_or(|held| held.item != weapon.item) { return None; }
    let destination = if own_smithing { safe_town(view, content, false) }
        else if uncommitted_col(view) >= u32::from(content.tuning.npc_repair_fee) { npc_smith_location(view, content) } else { None };
    destination.filter(|location| *location != view.me.location.id).and_then(|location| route(view, content, location)).map(|(to, _)| Action::Travel { to })
}

// Accepted pending payments are already owed. Proposed requests do not reserve
// cash, and urgent recovery still uses the actual wallet rather than this budget.
fn uncommitted_col(view: &Observation) -> u32 {
    let pledged = view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player.id == view.me.id && obligation.state == ObligationState::Pending)
        .filter_map(|obligation| if let ObligationDuty::Give { goods } = &obligation.duty { Some(goods) } else { None })
        .flat_map(|bundle| &bundle.goods).filter_map(|good| if let Good::Col { amount } = good { Some(u64::from(*amount)) } else { None }).sum::<u64>();
    u32::try_from(u64::from(view.me.col).saturating_sub(pledged)).expect("spending budget bounded by own wallet")
}

// A second purchase in the same turn shares the first purchase's cash budget.
// Service and stock quotes describe actual local fees without assuming proceeds
// from a proposal that has not settled.
fn quoted_purchase_cost(view: &Observation, act: &Act) -> Option<u64> {
    match act {
        Act::Buy { vendor, item, qty } => view.here.vendors.iter().find(|quote| quote.vendor.id == *vendor)
            .and_then(|vendor| vendor.stock.iter().find(|quote| quote.kind.id == *item))
            .map(|quote| u64::from(quote.buy_price) * u64::from(*qty)),
        Act::NpcService { vendor, item, service } => view.here.vendors.iter().find(|quote| quote.vendor.id == *vendor)
            .and_then(|vendor| vendor.services.iter().find_map(|quote| match (quote, service) {
                (NpcServiceQuote::Repair { item: quoted, fee }, NpcService::Repair) if quoted == item => Some(u64::from(*fee)),
                (NpcServiceQuote::Upgrade { item: quoted, plus, fee, .. }, NpcService::Upgrade { plus: wanted }) if quoted == item && plus == wanted => Some(u64::from(*fee)),
                _ => None,
            })),
        _ => Some(0),
    }
}

fn routine_purchase_available(view: &Observation, act: &Act, planned: &[Act]) -> bool {
    let Some(required) = quoted_purchase_cost(view, act) else { return false; };
    let Some(spent) = planned.iter().map(|act| quoted_purchase_cost(view, act)).try_fold(0u64, |total, cost| cost.map(|cost| total + cost)) else { return false; };
    required + spent <= u64::from(uncommitted_col(view))
}

fn reserved_material(view: &Observation, content: &Content, kind: ItemKindId) -> u32 {
    let plus = view.me.weapon.as_ref().map_or(1, |weapon| u16::from(weapon.plus) + 1);
    let upgrade = content.upgrades.iter().find(|recipe| recipe.plus == plus)
        .and_then(|recipe| recipe.needs.iter().find(|(needed, _)| *needed == kind)).map_or(0, |(_, quantity)| u32::from(*quantity));
    let pledged = view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active))
        .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player.id == view.me.id && obligation.state == ObligationState::Pending)
        .filter_map(|obligation| if let ObligationDuty::Give { goods: bundle } = &obligation.duty { Some(bundle) } else { None })
        .flat_map(|bundle| &bundle.goods).filter_map(|good| if let Good::Items { kind: promised, qty } = good { (*promised == kind).then_some(u32::from(*qty)) } else { None }).sum::<u32>();
    let work = view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active))
        .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player.id == view.me.id && obligation.state == ObligationState::Pending)
        .filter_map(|obligation| if let ObligationDuty::Upgrade { plus, .. } = obligation.duty {
            content.upgrades.iter().find(|recipe| recipe.plus == u16::from(plus))
                .and_then(|recipe| recipe.needs.iter().find(|(needed, _)| *needed == kind)).map(|(_, quantity)| u32::from(*quantity))
        } else { None }).sum::<u32>();
    upgrade.max(pledged + work)
}

/// Emergency recovery can sell reserved materials after exhausting surplus. Quotes
/// and owned stacks determine both the proceeds and how much must be sold.
fn fund_inn(view: &Observation, content: &Content, acts: &mut Vec<Act>, fee: u32) -> bool {
    let spent: i64 = acts.iter().filter_map(|act| if let Act::Buy { vendor, item, qty } = act {
        view.here.vendors.iter().find(|quote| quote.vendor.id == *vendor)?.stock.iter().find(|quote| quote.kind.id == *item)
            .map(|quote| i64::from(quote.buy_price) * i64::from(*qty))
    } else { None }).sum();
    let mut shortfall = (i64::from(fee) + spent - i64::from(view.me.col)).max(0);
    if shortfall == 0 { return true; }
    let mut sold = Vec::<(ItemKindId, u16)>::new();
    let mut quotes: Vec<_> = view.here.vendors.iter().flat_map(|vendor| vendor.buyback.iter().map(move |quote| (vendor.vendor.id, quote)))
        .filter(|(_, quote)| quote.unit_price > 0).collect();
    quotes.sort_by_key(|(vendor, quote)| (std::cmp::Reverse(quote.unit_price), quote.kind.id, *vendor));
    for preserve in [true, false] {
        for (vendor, quote) in &quotes {
            if shortfall == 0 { return true; }
            if acts.len() == MAX_ACTS_PER_TURN { return false; }
            let owned = view.me.inventory.iter().filter(|entry| entry.item.is_none() && entry.kind.id == quote.kind.id).map(|entry| u32::from(entry.qty)).sum::<u32>();
            let taken = sold.iter().find(|(kind, _)| *kind == quote.kind.id).map_or(0, |(_, quantity)| u32::from(*quantity));
            let reserved = if preserve { reserved_material(view, content, quote.kind.id) } else { 0 };
            let available = owned.saturating_sub(taken + reserved);
            let required = mul_div(shortfall + i64::from(quote.unit_price) - 1, 1, i64::from(quote.unit_price));
            let quantity = u16::try_from(required.min(i64::from(available))).expect("owned stack bounds sale quantity");
            if quantity == 0 { continue; }
            acts.push(Act::Sell { vendor: *vendor, item: quote.kind.id, qty: quantity });
            if let Some((_, taken)) = sold.iter_mut().find(|(kind, _)| *kind == quote.kind.id) { *taken = taken.checked_add(quantity).expect("sale bounded by owned stack"); }
            else { sold.push((quote.kind.id, quantity)); }
            shortfall = (shortfall - i64::from(quantity) * i64::from(quote.unit_price)).max(0);
        }
    }
    shortfall == 0
}

fn outgoing_goods(act: &Act) -> Vec<&Good> {
    match act {
        Act::Propose { proposal: Proposal::Exchange { give, .. }, .. } => give.goods.iter().collect(),
        Act::Propose { proposal: Proposal::Commission { materials, payment, .. }, .. } => materials.goods.iter().chain(&payment.goods).collect(),
        _ => Vec::new(),
    }
}

/// Optional initiatives cannot double-promise the collateral of chosen work.
fn offer_respects_resources(view: &Deliberation, content: &Content, offer: &Act, planned: &[Act]) -> bool {
    if matches!(offer, Act::Propose { .. } | Act::AnnounceRaid { .. }) {
        let selected = planned.iter().filter(|act| matches!(act, Act::Propose { .. } | Act::AnnounceRaid { .. })).count();
        let existing = commitment_slots_used(view);
        if existing + selected >= 8 { return false; }
        match offer {
            Act::Propose { to, proposal, .. } if !can_propose(view, content, *to, proposal) => return false,
            Act::AnnounceRaid { boss, .. } if planned.iter().any(|act| matches!(act, Act::AnnounceRaid { .. }))
                || !can_announce_raid(view, content, *boss) => return false,
            _ => {},
        }
    }
    // A commission pledges its unique weapon even though the material/payment
    // bundles omit that implicit handover collateral.
    if let Act::Propose { proposal: Proposal::Commission { item, .. }, .. } = offer
        && planned.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::Commission { item: pledged, .. }, .. } if pledged == item)
            || outgoing_goods(act).iter().any(|good| matches!(good, Good::Item { item: pledged } if pledged == item))) { return false; }
    for good in outgoing_goods(offer) {
        match good {
            Good::Items { kind, qty } => {
                let owned = view.me.inventory.iter().filter(|entry| entry.kind.id == *kind).map(|entry| u32::from(entry.qty)).sum::<u32>();
                let chosen = planned.iter().flat_map(outgoing_goods).filter_map(|good| if let Good::Items { kind: selected, qty } = good { (*selected == *kind).then_some(u32::from(*qty)) } else { None }).sum::<u32>();
                let sold = planned.iter().filter_map(|act| if let Act::Sell { item, qty, .. } = act { (*item == *kind).then_some(u32::from(*qty)) } else { None }).sum::<u32>();
                let available = owned.saturating_sub(sold);
                if u32::from(*qty) > available || available - u32::from(*qty) < reserved_material(view, content, *kind).max(chosen) { return false; }
            }
            Good::Item { item } => {
                if view.commitments.iter().filter(|commitment| matches!(commitment.state, CommitmentState::Proposed | CommitmentState::Accepted | CommitmentState::Active))
                    .flat_map(|commitment| &commitment.obligations).filter(|obligation| obligation.player.id == view.me.id && obligation.state == ObligationState::Pending)
                    .any(|obligation| matches!(&obligation.duty, ObligationDuty::Give { goods: bundle } if bundle.goods.iter().any(|good| matches!(good, Good::Item { item: promised } if promised == item)))) { return false; }
                if planned.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::Commission { item: promised, .. }, .. } if promised == item)
                    || outgoing_goods(act).iter().any(|good| matches!(good, Good::Item { item: promised } if promised == item))) { return false; }
            }
            Good::Col { amount } => {
                let chosen = planned.iter().flat_map(outgoing_goods).filter_map(|good| if let Good::Col { amount } = good { Some(u64::from(*amount)) } else { None }).sum::<u64>();
                let Some(purchases) = planned.iter().map(|act| quoted_purchase_cost(view, act)).try_fold(0u64, |total, cost| cost.map(|cost| total + cost)) else { return false; };
                if u64::from(*amount) + chosen + purchases > u64::from(uncommitted_col(view)) { return false; }
            }
            Good::Fact { .. } => {}
        }
    }
    true
}

/// Replacing sold equipment borrows an episode and uses only quoted stock or
/// previously learned prices. The next observation supplies the new unique ID.
fn replace_weapon(view: &Deliberation, content: &Content, acts: &mut Vec<Act>) -> Option<Action> {
    if view.me.weapon.is_some() || view.me.inventory.iter().any(|entry| entry.item.is_some() && entry.durability > 0 && content.items[entry.kind.id.index()].kind == ItemKind::Weapon) { return None; }
    if let Some(commission) = view.commitments.iter().find(|commitment| {
        let Proposal::Commission { item, .. } = commitment.proposal else { return false; };
        commitment.proposer.id == view.me.id && matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active)
            && commitment.obligations.iter().any(|obligation| obligation.player.id != view.me.id && obligation.state == ObligationState::Pending
                && matches!(obligation.duty, ObligationDuty::Return { item: returning } if returning == item))
    }) {
        // A weapon entrusted for work is temporarily unavailable. Buying another
        // weapon before its promised return can consume the payment for that work.
        // Its return happens at the agreed meeting, so waiting elsewhere cannot
        // fulfill the customer's side of receiving the completed work.
        if group_follower(view) && !acts.contains(&Act::LeaveParty) { acts.push(Act::LeaveParty); }
        if let Some(location) = &commission.location
            && location.id != view.me.location.id
            && let Some((to, _)) = route(view, content, location.id) { return Some(Action::Travel { to }); }
        let remaining = commission.window.as_ref().map_or(u32::from(content.tuning.max_episode_minutes), |window| window.end.0.saturating_sub(now(view).0));
        return Some(Action::Wait { minutes: u16::try_from(remaining.clamp(1, u32::from(content.tuning.max_episode_minutes))).expect("bounded weapon return wait") });
    }
    let spent = acts.iter().filter_map(|act| if let Act::Buy { vendor, item, qty } = act {
        view.here.vendors.iter().find(|quote| quote.vendor.id == *vendor)?.stock.iter().find(|quote| quote.kind.id == *item)
            .map(|quote| u64::from(quote.buy_price) * u64::from(*qty))
    } else { None }).sum::<u64>();
    let affordable = u64::from(uncommitted_col(view)).saturating_sub(spent);
    let local = view.here.vendors.iter().flat_map(|vendor| vendor.stock.iter().map(move |quote| (vendor.vendor.id, quote)))
        .filter(|(_, quote)| content.items[quote.kind.id.index()].kind == ItemKind::Weapon && u64::from(quote.buy_price) <= affordable)
        .min_by_key(|(vendor, quote)| (quote.buy_price, quote.kind.id, *vendor));
    let action = if let Some((vendor, quote)) = local {
        acts.push(Act::Buy { vendor, item: quote.kind.id, qty: 1 });
        Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }
    } else {
        let fact = fact_kind(content, "vendor-price")?;
        let destination = view.beliefs.iter().filter(|belief| belief.fact.kind == fact && belief.confidence.get() >= content.tuning.assumption_confidence)
            .filter_map(|belief| {
                let item = ItemKindId(u16::try_from(belief.fact.b).ok()?);
                let price = u32::try_from(belief.value).ok()?;
                let location = LocationId(u16::try_from(belief.fact.a).ok()?);
                if content.items.get(item.index())?.kind != ItemKind::Weapon || u64::from(price) > affordable || location == view.me.location.id { return None; }
                route(view, content, location).map(|(next, minutes)| (minutes, price, location, item, next))
            }).min()?;
        Action::Travel { to: destination.4 }
    };
    if group_follower(view) && matches!(action, Action::Travel { .. }) && !acts.contains(&Act::LeaveParty) { acts.push(Act::LeaveParty); }
    Some(action)
}

// Recruitment shares only the held announcement matching the actor's own live
// sign-up. A remembered organizer for another meeting cannot redirect this message.
fn raid_recruitment_facts(view: &Observation, content: &Content) -> Option<Vec<FactRef>> {
    if view.me.raid.is_some() { return None; }
    view.commitments.iter().filter(|commitment| commitment.proposer.id == view.me.id && commitment.recipient.id == view.me.id
        && matches!(commitment.state, CommitmentState::Accepted | CommitmentState::Active)
        && commitment.obligations.iter().any(|obligation| obligation.player.id == view.me.id
            && obligation.duty == ObligationDuty::Attend && obligation.state == ObligationState::Pending))
        .filter_map(|commitment| {
            let Proposal::RaidSignup { boss } = commitment.proposal else { return None; };
            let window = commitment.window.as_ref()?;
            let at = commitment.location.as_ref()?.id;
            if now(view) >= window.end { return None; }
            let meeting = belief(view, content, "raid-meeting", u32::from(boss.0), u32::from(at.0))
                .filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)?;
            let organizer = belief(view, content, "raid-organizer", u32::from(boss.0), 0)
                .filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence)?;
            if i64::from(meeting.value) != i64::from(window.start.0) || i64::from(organizer.value) != i64::from(view.me.id.0) { return None; }
            let mut facts = vec![meeting.fact.clone(), organizer.fact.clone()];
            let location = content.bosses[boss.index()].location;
            if let Some(exists) = belief(view, content, "location-exists", u32::from(location.0), 0)
                .filter(|belief| belief.value > 0 && belief.confidence.get() >= content.tuning.assumption_confidence) { facts.push(exists.fact.clone()); }
            Some((commitment.id, facts))
        }).min_by_key(|(id, _)| *id).map(|(_, facts)| facts)
}

fn raid_recruit(view: &Observation, content: &Content, player: &PerceivedPlayer) -> bool {
    player.player.id != view.me.id && player.raid.is_none()
        && (u16::from(player.level) >= content.tuning.raid_min_level
            || view.relationships.iter().any(|edge| edge.player.id == player.player.id && edge.friend))
}

// An announced self-sign-up is a recruiting purpose even while another plan is
// selected. Planned acts and replies retain their budget priority.
fn recruit_raid(view: &Observation, content: &Content, acts: &mut Vec<Act>) {
    let Some(facts) = raid_recruitment_facts(view, content) else { return; };
    let mut players: Vec<_> = view.here.players.iter().filter(|player| raid_recruit(view, content, player)).collect();
    players.sort_by_key(|player| player.player.id);
    for player in players {
        if acts.len() == MAX_ACTS_PER_TURN { break; }
        if acts.iter().any(|act| matches!(act, Act::Tell { to, facts: assertions, .. } if *to == player.player.id
            && assertions.iter().map(|assertion| &assertion.fact).eq(facts.iter()))) { continue; }
        acts.push(Act::Tell { to: player.player.id, facts: facts.iter().cloned().map(|fact| Assertion { fact, value: None }).collect(), via: None });
    }
}

/// Planned acts have priority over inbox replies and optional offers on every return path.
fn finish_turn(view: &Deliberation, content: &Content, acts: Vec<Act>, mut action: Action) -> Turn {
    let (mut essential, offers): (Vec<_>, Vec<_>) = acts.into_iter().partition(|act| !matches!(act, Act::Propose { via: Some(_), .. } | Act::Tell { via: Some(_), .. }));
    assert!(essential.len() <= MAX_ACTS_PER_TURN, "planned act prefix exceeds shared turn budget");
    let mut joining = false;
    for message in &view.inbox {
        if essential.len() == MAX_ACTS_PER_TURN { break; }
        if let MessageContent::Proposal(proposal) = &message.content {
            let group_invitation = matches!(proposal, Proposal::PartyInvite | Proposal::Meet { .. } | Proposal::Escort { .. });
            let accept = proposal_score(view, content, message, proposal).accept && (!group_invitation || !joining);
            if accept && group_invitation { joining = true; }
            essential.push(Act::Reply { message: message.id, accept });
        }
    }
    let available = MAX_ACTS_PER_TURN - essential.len();
    essential.extend(offers.into_iter().filter(|act| !joining || !matches!(act, Act::Propose { proposal: Proposal::PartyInvite, .. })).take(available));
    if joining { action = Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }; }
    Turn { acts: essential, action }
}

// This is deliberately partial evidence: explicit selected risk inputs and the
// used first-hop route are covered. Uninstrumented inputs, losing targets and
// future boss phases cannot become causes just because their facts are held.
fn finish_decision(view: &Deliberation, content: &Content, acts: Vec<Act>, action: Action, capture: bool, planned: bool) -> (Turn, Vec<DecisionBeliefUse>) {
    let mut turn = finish_turn(view, content, acts, action);
    recruit_raid(view, content, &mut turn.acts);
    if !capture { return (turn, Vec::new()); }
    let mut used = Vec::<&BeliefStatus>::new();
    if let Action::Travel { to } = turn.action
        && let Some(kind) = fact_kind(content, "route") {
        let start = u32::from(view.me.location.id.0);
        let target = u32::from(to.0);
        let public = view.here.routes.iter().filter(|route| route.to.id == to).map(|route| i32::from(route.minutes)).min();
        if let Some(route) = view.beliefs.iter().filter(|belief| belief.fact.kind == kind && belief.value > 0 && belief.confidence.get() >= content.tuning.assumption_confidence)
            .filter(|belief| (belief.fact.a == start && belief.fact.b == target) || (belief.fact.a == target && belief.fact.b == start))
            .min_by_key(|belief| (belief.value, belief.fact.a, belief.fact.b))
            && public.is_none_or(|minutes| route.value < minutes) { used.push(route); }
    }
    let actual = match turn.action {
        Action::Travel { to } => Some(to),
        Action::Hunt { .. } | Action::Explore => Some(view.me.location.id),
        _ => None,
    };
    if planned && let Some(actual) = actual && let Some(intention) = &view.mind.intention {
        for weighted in &content.methods[intention.method.id.index()].considerations {
            let consideration = &content.considerations[weighted.consideration.index()];
            let selected = match consideration.input.as_str() {
                "believed-training-danger-minus-risk-tolerance" => training_zone(view, content),
                "believed-frontier-danger-minus-risk-tolerance" => frontier(view, content),
                "believed-zone-danger-minus-risk-tolerance" => hunting_zone(view, content, false),
                "believed-zone-danger" => match &consideration.argument {
                    Some(ConsiderationArgument::Location(id)) => Some(*id),
                    None => hunting_zone(view, content, false),
                    _ => None,
                },
                _ => None,
            };
            if selected != Some(actual) { continue; }
            if let Some(danger) = belief(view, content, "zone-danger", u32::from(actual.0), 0)
                .filter(|belief| belief.confidence.get() >= content.tuning.assumption_confidence) { used.push(danger); }
            else if consideration.input == "believed-frontier-danger-minus-risk-tolerance"
                && let Some(baseline) = content.locations.iter().filter(|location| !location.safe)
                    .filter_map(|location| belief(view, content, "zone-danger", u32::from(location.id.0), 0))
                    .filter(|belief| belief.value > 0 && belief.confidence.get() >= content.tuning.assumption_confidence)
                    .min_by_key(|belief| (belief.value, belief.fact.a)) { used.push(baseline); }
        }
    }
    used.sort_by_key(|belief| (belief.fact.kind, belief.fact.a, belief.fact.b));
    used.dedup_by_key(|belief| (belief.fact.kind, belief.fact.a, belief.fact.b));
    let used = used.into_iter().take(MAX_DECISION_BELIEF_USES).map(|belief| DecisionBeliefUse { decision_maker: view.me.id, fact: belief.fact.clone(), value: belief.value }).collect();
    (turn, used)
}

/// All decisions, including social initiatives and recovery, use controller verbs.
pub fn decide(view: &Observation, content: &Content) -> Turn {
    let view = &Deliberation::new(view, content);
    decide_internal(view, content, false).0
}

/// Companion evidence leaves the selected turn unchanged and excludes future steps.
pub fn decide_with_evidence(view: &Observation, content: &Content) -> (Turn, Vec<DecisionBeliefUse>) {
    let view = &Deliberation::new(view, content);
    decide_internal(view, content, true)
}

fn decide_internal(view: &Deliberation, content: &Content, capture: bool) -> (Turn, Vec<DecisionBeliefUse>) {
    let mut acts = Vec::new();
    let policy = policy(view, content);
    if policy != view.me.policy { acts.push(Act::SetPolicy { policy }); }
    if leaves_group(view, content) { acts.push(Act::LeaveParty); }
    if let Some(career) = &view.mind.career
        && let Some(skill) = content.careers[career.id.index()].slot.filter(|id| !content.is_retired(*id))
        && let Some(slot) = skill_slot(view, skill) {
        acts.push(Act::SetSkillSlot { slot, skill });
    }
    equip_owned(view, content, &mut acts);
    let needs_rest = health_emergency(view, content) || combat_recovery_needed(view, content)
        || (acts.contains(&Act::LeaveParty) && planned_combat_recovery_needed(view, content));
    // Recovery needs its quoted fee before optional stock purchases. Only the
    // current inn quote reserves cash; future sales or remote fees are unknown.
    let recovery_fee = if needs_rest && content.locations[view.me.location.id.index()].safe {
        view.here.inn.as_ref().map_or(0, |quote| quote.fee)
    } else { 0 };
    let potion_budget = uncommitted_col(view).min(view.me.col.saturating_sub(recovery_fee));
    if view.me.inventory.iter().filter(|i| i.kind.id == content.population.potion).map(|i| u32::from(i.qty)).sum::<u32>() == 0
        && let Some((vendor, stock)) = view.here.vendors.iter().flat_map(|v| v.stock.iter().map(move |s| (v, s)))
            .filter(|(_, s)| s.kind.id == content.population.potion && s.buy_price <= potion_budget)
            .min_by_key(|(v, s)| (s.buy_price, v.vendor.id)) {
        acts.push(Act::Buy { vendor: vendor.vendor.id, item: stock.kind.id, qty: 1 });
    }
    if !health_emergency(view, content) && let Some(action) = replace_weapon(view, content, &mut acts) {
        return finish_decision(view, content, acts, action, capture, false);
    }
    if group_follower(view) && !acts.contains(&Act::LeaveParty) {
        return finish_decision(view, content, acts, Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }, capture, false);
    }
    if emergency(view, content) || needs_rest {
        let action = if !needs_rest && let Some(target) = potion_supply(view, content) {
            route(view, content, target).map_or(Action::Wait { minutes: content.tuning.max_episode_minutes }, |(to, _)| Action::Travel { to })
        } else if content.locations[view.me.location.id.index()].safe
            && view.here.inn.as_ref().is_some_and(|quote| fund_inn(view, content, &mut acts, quote.fee)) {
            if view.me.party.is_some() && view.failures.contains(&Failure::InsufficientCol) && !acts.contains(&Act::LeaveParty) {
                if acts.len() == MAX_ACTS_PER_TURN { return finish_decision(view, content, acts, Action::Wait { minutes: content.tuning.max_episode_minutes }, capture, false); }
                acts.push(Act::LeaveParty);
            }
            let hours = u8::try_from(mul_div(i64::from(content.tuning.max_episode_minutes), 1, i64::from(MINUTES_PER_HOUR))).expect("rest hours fit").clamp(1, 6);
            if bed_rest_wanted(view, content, hours) { Action::RestToHeal { hours } } else { Action::Rest { hours } }
        } else {
            let destination = if needs_rest { safe_town(view, content, false).filter(|location| *location != view.me.location.id) } else { potion_supply(view, content) };
            destination.and_then(|target| route(view, content, target)).map_or(Action::Wait { minutes: content.tuning.max_episode_minutes }, |(to, _)| Action::Travel { to })
        };
        return finish_decision(view, content, acts, action, capture, false);
    }
    let alternative = view.mind.intention.as_ref().map_or(0, |i| i.utility);
    let mut due: Vec<_> = view.commitments.iter().filter(|c| matches!(c.state, CommitmentState::Accepted | CommitmentState::Active))
        .map(|c| (c, obligation_score(view, content, c, alternative))).filter(|(_, score)| score.due).collect();
    due.sort_by_key(|(c, score)| (std::cmp::Reverse(score.keep), c.id));
    for (commitment, score) in due {
        if score.keep >= score.alternative {
            if let Some(action) = attend(view, content, commitment.id) { return finish_decision(view, content, acts, action, capture, false); }
        } else if commitment.window.as_ref().is_some_and(|w| now(view) < w.start) {
            acts.push(Act::Withdraw { commitment: commitment.id });
        }
    }
    if let Some(action) = tend_body(view, content) { return finish_decision(view, content, acts, action, capture, false); }
    if let Some(action) = maintain_weapon(view, content, &mut acts) { return finish_decision(view, content, acts, action, capture, false); }
    if let Some(quest) = view.me.quests.iter().filter(|quest| quest.accepted && !quest.completed && quest_ready(view, quest))
        .filter_map(|quest| route(view, content, quest.location.id).map(|(_, minutes)| (minutes, quest.quest.id, quest.location.id))).min() {
        if quest.2 == view.me.location.id {
            acts.push(Act::TurnIn { quest: quest.1 });
            return finish_decision(view, content, acts, Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }, capture, false);
        }
        else if let Some((to, _)) = route(view, content, quest.2) { return finish_decision(view, content, acts, Action::Travel { to }, capture, false); }
    }
    let planned = next_action(view, content, &mut acts);
    let action = planned.clone().unwrap_or_else(|| tavern_attendance(view, content)
        .map_or(Action::Wait { minutes: content.tuning.max_episode_minutes.max(1) }, |(_, action)| action));
    let mut offers: Vec<_> = view.opportunities.iter().map(|offer| {
        let storylet = &content.storylets[offer.storylet.id.index()];
        let (score, allowed, _) = scores(view, content, &storylet.considerations, i32::from(storylet.weight));
        (offer, score, allowed)
    }).filter(|(_, score, allowed)| *allowed && *score >= i32::from(content.tuning.offer_threshold)).collect();
    offers.sort_by_key(|(offer, score, _)| (std::cmp::Reverse(*score), offer.storylet.id, offer.cast.iter().map(|p| p.id).collect::<Vec<_>>()));
    for (offer, _, _) in offers {
        if matches!(offer.act, Act::Propose { to, proposal: Proposal::PartyInvite, .. } if !party_invite_available(view, to))
            || !offer_respects_resources(view, content, &offer.act, &acts) { continue; }
        let optional = acts.iter().filter(|act| matches!(act, Act::Propose { via: Some(_), .. } | Act::Tell { via: Some(_), .. })).count();
        if optional == 2 { break; }
        acts.push(offer.act.clone());
    }
    finish_decision(view, content, acts, action, capture, planned.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::fixed::Curve;
    use a2_content::*;

    #[test]
    fn reply_evidence_preserves_the_matching_proposals_memory_reasons() {
        let content=pack();let mut actor=view();actor.mind=review(&actor,&content);
        let sender=NamedPlayer {id:PlayerId(1),name:"counterparty".into()};
        actor.relationships.push(RelationshipStatus {player:sender.clone(),trust:0,affinity:0,respect:0,familiarity:Permille::ONE,friend:false,
            memories:vec![MemoryStatus {kind:"broken-promise".into(),event:EventId(3),time:SimTime::ZERO,weight:70,text:"broken promise".into()}]});
        actor.inbox.push(InboxMessage {id:MessageId(9),from:sender,time:SimTime::ZERO,content:MessageContent::Proposal(Proposal::Friend),via:None});
        let expected=trace(&actor,&content).proposals.into_iter().find(|proposal|proposal.message==MessageId(9)).unwrap().terms;
        assert_eq!(expected.len(),1);assert_eq!(expected[0].weight,-70);
        assert_eq!(reply_reasons(&actor,&content,MessageId(9)),expected);
        assert!(reply_reasons(&actor,&content,MessageId(10)).is_empty());
    }

    fn pack() -> Content {
        let mut content = Content::empty("cognition-test");
        content.tuning.assumption_confidence = 500;
        content.tuning.emergency_hp = 200;
        content.tuning.emergency_fatigue = 800;
        content.tuning.career_margin = 150;
        content.tuning.career_reviews = 3;
        content.tuning.method_margin = 200;
        content.tuning.max_episode_minutes = 360;
        content.tuning.proposal_threshold = 100;
        content.tuning.offer_threshold = 100;
        content.population.wallet = 100;
        for (id, name) in ["combat", "smithing", "searching"].into_iter().enumerate() {
            content.skills.push(SkillDef { id: SkillId(id as u16), name: name.into() });
        }
        content.traits.push(TraitDef { id: TraitId(0), name: "boldness".into() });
        content.curves.push(CurveDef { id: CurveId(0), name: "rising".into(), curve: Curve::new(&[(0, 0), (1000, 1000)]).unwrap() });
        content.curves.push(CurveDef { id: CurveId(1), name: "falling".into(), curve: Curve::new(&[(0, 1000), (1000, 0)]).unwrap() });
        for (name, points) in [
            ("proposal-commercial-by-greed", [(0, 0), (1000, 1000)]),
            ("proposal-exchange-surplus", [(-1000, -1000), (1000, 1000)]),
            ("risk-levels-by-boldness", [(0, 0), (1000, 2)]),
            ("uncertainty-danger-by-travel-minutes", [(20, 1), (240, 4)]),
            ("policy-potion-by-boldness", [(0, 600), (1000, 200)]),
            ("policy-retreat-by-boldness", [(0, 500), (1000, 100)]),
            ("policy-talk-by-sociability", [(0, 0), (1000, 4)]),
            ("policy-share-by-greed", [(0, 0), (1000, 2)]),
        ] {
            content.curves.push(CurveDef { id: CurveId(content.curves.len() as u16), name: name.into(), curve: Curve::new(&points).unwrap() });
        }
        for id in 0..2 {
            content.considerations.push(ConsiderationDef { id: ConsiderationId(id), name: format!("risk-{id}"), input: "trait".into(), argument: Some(ConsiderationArgument::Trait(TraitId(0))), curve: CurveId(id), weight: 1000 });
        }
        for id in 0..2 {
            content.careers.push(CareerDef { id: CareerId(id), name: format!("career-{id}"), slot: if id == 1 { Some(SkillId(1)) } else { None }, goals: vec![(GoalKindId(0), 600)], considerations: vec![WeightedConsideration { consideration: ConsiderationId(id), gate: false }] });
        }
        content.goals.push(GoalDef { id: GoalKindId(0), name: "level-up".into(), complete: "level-at-least".into(), abandon_after_failures: 3, abandon_if: Vec::new(), methods: vec![MethodId(0)] });
        content.verbs.push(VerbDef { id: VerbId(0), name: "travel".into(), kind: VerbKind::Action, resolver: "travel".into(), describe: "Travel".into(), min_minutes: 20, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.verbs.push(VerbDef { id: VerbId(1), name: "hunt".into(), kind: VerbKind::Action, resolver: "hunt".into(), describe: "Hunt".into(), min_minutes: 60, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods.push(MethodDef { id: MethodId(0), name: "known-zone".into(), goal: GoalKindId(0), min_minutes: 240, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("best-hunting-zone".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }] });
        for id in 0..3 {
            content.locations.push(LocationDef { id: LocationId(id), name: format!("place-{id}"), kind: if id == 0 { LocationKind::Town } else { LocationKind::Field }, safe: id == 0, level_min: 1, level_max: 5, hidden: false, difficulty: 0, inn_price: 0, encounter_table: None, encounters_per_hour: 0, spawn_pool: 0, respawn_per_hour: 0, tavern_sessions: vec![], monument: false });
        }
        for (id, name) in ["location-exists", "zone-danger", "route"].into_iter().enumerate() {
            content.facts.push(FactKindDef { id: FactKindId(id as u16), name: name.into(), args: vec![], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        }
        content
    }

    fn view() -> Observation {
        let location = NamedLocation { id: LocationId(0), name: "place-0".into() };
        Observation { protocol: PROTOCOL_VERSION, run_end: None, time: Clock { day: 0, minute_of_day: T0_MINUTE_OF_DAY },
            me: SelfStatus { id: PlayerId(0), name: "player".into(), alive: true, level: 3, xp: 0, xp_next: 100, hp: 100, hp_max: 100, fatigue: 0, col: 100, location: location.clone(), knowledge_sales_this_week: 0, quests: Vec::new(), explored_locations: Vec::new(), visited_locations: vec![location.clone()], weapon: None, armor: None, injuries: Vec::new(), stress: 0, stress_shaken: u16::MAX, raid: None,
                skills: vec![SkillStatus { slot: 0, skill: NamedSkill { id: SkillId(0), name: "combat".into() }, proficiency: Permille::new(800) }], inventory: vec![], party: None,
                policy: Policy { potion_below: Permille::new(300), retreat_below: Permille::new(200), tavern_talk: 1, share: ShareMode::Open, fights: FightMode::Habit } },
            mind: MindStatus { traits: vec![TraitStatus { kind: NamedTrait { id: TraitId(0), name: "boldness".into() }, value: Permille::new(600) }, TraitStatus { kind: NamedTrait { id: TraitId(1), name: "sociability".into() }, value: Permille::new(500) }], career: None, career_since: SimTime::ZERO, candidate_career: None, candidate_reviews: 0, last_review_day: None, recent_shock: None, goals: vec![], intention: None },
            here: LocalPerception { location, inn: Some(InnQuote { fee: 0, minutes: 360 }), players: vec![], vendors: vec![], quest_givers: vec![], landmarks: vec![], routes: vec![RouteStatus { to: NamedLocation { id: LocationId(1), name: "place-1".into() }, minutes: 20 }, RouteStatus { to: NamedLocation { id: LocationId(2), name: "place-2".into() }, minutes: 30 }] },
            last_outcome: None, beliefs: vec![zone_belief(1, 4), zone_belief(2, 8)], relationships: vec![], inbox: vec![], commitments: vec![], opportunities: vec![], failures: vec![], battle: None }
    }

    fn zone_belief(location: u32, value: i32) -> BeliefStatus {
        BeliefStatus { fact: FactRef { kind: FactKindId(1), a: location, b: 0 }, text: "zone danger".into(), value, confidence: Permille::ONE, source: BeliefSource::Observed, learned: SimTime::ZERO, last_confirmed: SimTime::ZERO, hops: 0 }
    }

    /// The search one question at a time, as it was before a deliberation kept its answers:
    /// it stops the moment it arrives at the place asked about.
    fn route_asked_alone(view: &Observation, content: &Content, target: LocationId) -> Option<(LocationId, u32)> {
        let start = view.me.location.id;
        if target == start { return Some((start, 0)); }
        let mut known = Vec::<(LocationId, LocationId, u32)>::new();
        for r in &view.here.routes { known.push((start, r.to.id, u32::from(r.minutes))); }
        if let Some(kind) = fact_kind(content, "route") {
            for b in view.beliefs.iter().filter(|b| b.fact.kind == kind && b.value > 0 && b.confidence.get() >= content.tuning.assumption_confidence) {
                if let (Ok(a), Ok(z)) = (u16::try_from(b.fact.a), u16::try_from(b.fact.b)) { known.push((LocationId(a), LocationId(z), u32::try_from(b.value).unwrap())); }
            }
        }
        known.sort_unstable();
        known.dedup();
        let mut costs = vec![None::<(u32, LocationId)>; content.locations.len()];
        let mut visited = vec![false; content.locations.len()];
        if start.index() >= costs.len() || target.index() >= costs.len() { return None; }
        costs[start.index()] = Some((0, start));
        loop {
            let current = costs.iter().enumerate().filter(|(i, value)| !visited[*i] && value.is_some())
                .min_by_key(|(i, value)| (value.unwrap().0, *i)).map(|(i, _)| LocationId(i as u16))?;
            let (cost, first) = costs[current.index()].unwrap();
            if current == target { return Some((first, cost)); }
            visited[current.index()] = true;
            for &(a, b, minutes) in &known {
                let next = if a == current { b } else if b == current { a } else { continue };
                if next.index() >= costs.len() { continue; }
                let candidate = (cost + minutes, if current == start { next } else { first });
                if costs[next.index()].is_none_or(|old| candidate < old) { costs[next.index()] = Some(candidate); }
            }
        }
    }

    #[test]
    fn answers_kept_for_one_deliberation_are_the_answers_each_question_gets_alone() {
        let mut content = pack();
        let template = content.locations[1].clone();
        for id in 3..9 { content.locations.push(LocationDef { id: LocationId(id), name: format!("place-{id}"), ..template.clone() }); }
        let places = content.locations.len() as u32;
        let told = |kind: u16, a: u32, b: u32, value: i32, confidence: i32| BeliefStatus { fact: FactRef { kind: FactKindId(kind), a, b }, value, confidence: Permille::new(confidence), ..zone_belief(0, 0) };
        let (mut routed, mut unreachable, mut tied) = (0, 0, 0);
        for seed in 0..400u64 {
            let mut rng = a2_base::rng::stream(seed, 7, 0, 0);
            let mut view = view();
            let here = rng.range(0, places);
            view.me.location = NamedLocation { id: LocationId(here as u16), name: String::new() };
            // Few distinct durations, so equally short ways are common; a perceived way may take no time.
            view.here.routes = (0..rng.range(0, 4)).map(|_| RouteStatus { to: NamedLocation { id: LocationId(rng.range(0, places + 1) as u16), name: String::new() }, minutes: rng.range(0, 3) as u16 }).collect();
            view.beliefs.clear();
            for _ in 0..rng.range(0, 14) {
                // Some ways are disbelieved, some are not ways at all, some lead outside the pack.
                view.beliefs.push(told(2, rng.range(0, places + 1), rng.range(0, places + 1), rng.range(0, 4) as i32 - 1, if rng.range(0, 5) == 0 { 400 } else { 900 }));
            }
            // More than one belief may claim to be about one place; only the first is found.
            for _ in 0..rng.range(0, 8) { view.beliefs.push(told(0, rng.range(0, places + 1), rng.range(0, 2), rng.range(0, 2) as i32, if rng.range(0, 3) == 0 { 400 } else { 900 })); }
            for _ in 0..rng.range(0, 8) { view.beliefs.push(told(1, rng.range(0, places + 1), rng.range(0, 2), rng.range(0, 9) as i32, if rng.range(0, 3) == 0 { 400 } else { 900 })); }
            let deliberation = Deliberation::new(&view, &content);
            // Asked in an order of the seed's choosing, and every place more than once.
            for turn in 0..2 * (places + 2) {
                let target = LocationId(((turn * (1 + seed as u32 % 5) + seed as u32) % (places + 2)) as u16);
                let alone = route_asked_alone(&view, &content, target);
                assert_eq!(route(&deliberation, &content, target), alone, "seed {seed}: the way to {target:?}");
                assert_eq!(knows_location(&deliberation, &content, target), knows_location_directly(&view, &content, target), "seed {seed}: knowing {target:?}");
                assert_eq!(zone_danger(&deliberation, &content, target), zone_danger_directly(&view, &content, target), "seed {seed}: the danger of {target:?}");
                match alone { Some((_, minutes)) if target.0 != here as u16 => { routed += 1; tied += u32::from(minutes == 0); } Some(_) => {} None => unreachable += 1 }
            }
        }
        assert!(routed > 1000 && unreachable > 1000 && tied > 100, "the cases cover ways, no ways and ways of no length: {routed} {unreachable} {tied}");
    }

    #[test]
    fn identical_self_state_with_different_beliefs_produces_different_plans() {
        let content = pack();
        let mut a = view();
        let mut b = a.clone();
        b.beliefs = vec![zone_belief(1, 8), zone_belief(2, 4)];
        a.mind = review(&a, &content);
        b.mind = review(&b, &content);
        assert_eq!(decide(&a, &content).action, Action::Travel { to: LocationId(1) });
        assert_eq!(decide(&b, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn career_switch_requires_consecutive_daily_reviews_and_plan_survives_recovery() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let intention = actor.mind.intention.clone();
        actor.time.minute_of_day += 60;
        actor.me.hp = 1;
        let recovered = review(&actor, &content);
        assert_eq!(recovered.intention, intention);
        actor.me.hp = 100;
        actor.mind.traits[0].value = Permille::ZERO;
        for day in 1..3 {
            actor.time.day = day;
            actor.mind = review(&actor, &content);
            assert_eq!(actor.mind.career.as_ref().unwrap().id, CareerId(0));
        }
        actor.time.day = 3;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.career.as_ref().unwrap().id, CareerId(1));
        assert!(decide(&actor, &content).acts.contains(&Act::SetSkillSlot { slot: 1, skill: SkillId(1) }));
    }

    #[test]
    fn an_actual_party_death_memory_changes_review_thresholds_and_keeps_its_event_reason() {
        let mut content = pack();
        content.memory_kinds.push(MemoryKindDef { id: MemoryKindId(0), name: "party-member-died".into() });
        content.curves.push(CurveDef { id: CurveId(content.curves.len() as u16), name: "constant-motive".into(), curve: Curve::new(&[(0, 100), (1000, 100)]).unwrap() });
        let curve = content.curves.last().unwrap().id;
        for id in 2..4 {
            content.considerations.push(ConsiderationDef { id: ConsiderationId(id), name: format!("other-motive-{id}"), input: "trait".into(), argument: Some(ConsiderationArgument::Trait(TraitId(0))), curve, weight: 1000 });
            for career in &mut content.careers { career.considerations.push(WeightedConsideration { consideration: ConsiderationId(id), gate: false }); }
        }
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.time.day = 1;
        actor.mind.traits[0].value = Permille::new(450);
        assert_eq!(review(&actor, &content).career.as_ref().unwrap().id, CareerId(0));
        actor.relationships.push(RelationshipStatus { player: NamedPlayer { id: PlayerId(1), name: "lost companion".into() }, trust: 0, affinity: 40, respect: 0, familiarity: Permille::new(60), friend: false,
            memories: vec![MemoryStatus { kind: "party-member-died".into(), event: EventId(7), time: now(&actor), weight: 40, text: "companion died during shared combat".into() }] });
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "days-since-witnessed-death", None), 0);
        let (changed, cause) = review_with_cause(&actor, &content);
        assert_eq!(changed.career.as_ref().unwrap().id, CareerId(1));
        assert_eq!(cause, ReviewCause::CareerChanged);
        let reasons = career_reasons(&actor, &content, CareerId(1));
        assert_eq!(reasons.len(), 3);
        assert!(reasons.iter().any(|reason| reason.reference == ReasonRef::Event(EventId(7)) && reason.weight == 75));
        actor.time.day += 2;
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "days-since-witnessed-death", None), 2);
        actor.mind.last_review_day = Some(2);
        assert!(!career_reasons(&actor, &content, CareerId(1)).iter().any(|reason| reason.reference == ReasonRef::Event(EventId(7))));
        assert_eq!(review(&actor, &content).career.as_ref().unwrap().id, CareerId(0));
    }

    #[test]
    fn changed_assumption_replans_but_unrelated_information_preserves_intention() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let original = actor.mind.intention.clone().unwrap();
        actor.time.minute_of_day += 30;
        actor.beliefs[1].value = 7;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, original.started);
        actor.beliefs = vec![zone_belief(1, 10), zone_belief(2, 4)];
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.as_ref().unwrap().started > original.started);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn proposal_refusal_cites_memory_of_broken_commitment() {
        let content = pack();
        let mut actor = view();
        let other = NamedPlayer { id: PlayerId(1), name: "other".into() };
        actor.inbox.push(InboxMessage { id: MessageId(0), from: other.clone(), time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None });
        assert!(trace(&actor, &content).proposals[0].accept);
        actor.relationships.push(RelationshipStatus { player: other.clone(), familiarity: Permille::ZERO, affinity: 0, trust: 0, respect: 0, friend: true, memories: vec![MemoryStatus { kind: "commitment-broken".into(), event: EventId(7), time: SimTime::ZERO, weight: 800, text: "failed to attend".into() }] });
        let scored = &trace(&actor, &content).proposals[0];
        assert!(!scored.accept);
        assert!(matches!(&scored.terms[0].reference, ReasonRef::Memory { about, slot: 0 } if about.id == other.id));
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn slot_selection_preserves_the_most_trained_skill() {
        let mut actor = view();
        assert_eq!(skill_slot(&actor, SkillId(1)), Some(1));
        actor.me.skills.push(SkillStatus { slot: 1, skill: NamedSkill { id: SkillId(2), name: "searching".into() }, proficiency: Permille::new(50) });
        assert_eq!(skill_slot(&actor, SkillId(1)), Some(1));
        assert_eq!(skill_slot(&actor, SkillId(0)), None);
    }

    #[test]
    fn travel_completion_advances_the_same_intention_to_its_late_bound_hunt() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        let first = actor.mind.clone();
        assert_eq!(review(&actor, &content), first);
    }

    #[test]
    fn authored_trait_curves_change_reflex_and_social_policy() {
        let content = pack();
        let mut timid = view();
        timid.mind.traits[0].value = Permille::ZERO;
        let mut bold = timid.clone();
        bold.mind.traits[0].value = Permille::ONE;
        let timid_policy = policy(&timid, &content);
        let bold_policy = policy(&bold, &content);
        assert!(timid_policy.retreat_below > bold_policy.retreat_below);
        assert!(timid_policy.potion_below > bold_policy.potion_below);
        assert!(decide(&timid, &content).acts.iter().any(|a| matches!(a, Act::SetPolicy { policy } if *policy == timid_policy)));
        timid.me.policy = timid_policy;
        assert!(!decide(&timid, &content).acts.iter().any(|a| matches!(a, Act::SetPolicy { .. })));
    }


    #[test]
    fn review_reports_only_a_protected_then_beaten_valid_plan_as_voluntary() {
        let mut content = pack();
        content.considerations.push(ConsiderationDef { id: ConsiderationId(2), name: "curiosity".into(), input: "trait".into(), argument: Some(ConsiderationArgument::Trait(TraitId(2))), curve: CurveId(0), weight: 1000 });
        let mut alternative = content.methods[0].clone();
        alternative.id = MethodId(1);
        alternative.name = "curious-alternative".into();
        alternative.considerations = vec![WeightedConsideration { consideration: ConsiderationId(2), gate: false }];
        content.methods.push(alternative);
        content.goals[0].methods.push(MethodId(1));
        let mut actor = view();
        actor.mind.traits.push(TraitStatus { kind: NamedTrait { id: TraitId(2), name: "curiosity".into() }, value: Permille::ZERO });
        let (mind, initial) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(initial, ReviewCause::Initial);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(0));
        actor.mind.traits[2].value = Permille::ONE;
        actor.time.minute_of_day += 60;
        let (mind, protected) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(protected, ReviewCause::Retained);
        actor.time.minute_of_day += 240;
        let (mind, switched) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(switched, ReviewCause::Voluntary);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(1));
        actor.time.minute_of_day += 20;
        actor.failures.push(Failure::UnknownRoute);
        let (_, failed) = review_with_cause(&actor, &content);
        assert_eq!(failed, ReviewCause::Failure);
        actor.failures.clear();
        actor.me.level += 1;
        let (_, completed) = review_with_cause(&actor, &content);
        assert_eq!(completed, ReviewCause::GoalCompleted);
    }


    #[test]
    fn a_failed_action_at_the_same_time_as_plan_adoption_counts_as_failure() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.failures.push(Failure::UnknownRoute);
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_eq!(cause, ReviewCause::Failure);
        assert_eq!(mind.goals[0].failures, 1);
    }

    #[test]
    fn discovery_uses_an_unvisited_town_waypoint_before_revisiting_a_known_field() {
        let mut content = pack();
        content.locations[2].safe = true;
        content.locations[2].kind = LocationKind::Town;
        let mut actor = view();
        actor.me.visited_locations.push(NamedLocation { id: LocationId(1), name: "place-1".into() });
        actor.me.explored_locations.push(NamedLocation { id: LocationId(1), name: "place-1".into() });
        assert_eq!(frontier(&Deliberation::new(&actor, &content), &content), Some(LocationId(2)));
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "believed-frontier-danger-minus-risk-tolerance", None), -1000);
        actor.me.location = NamedLocation { id: LocationId(2), name: "place-2".into() };
        let step = StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None };
        content.verbs.push(VerbDef { id: VerbId(2), name: "explore".into(), kind: VerbKind::Action, resolver: "explore".into(), describe: "Explore".into(), min_minutes: 60, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        actor.mind = review(&actor, &content);
        assert!(bind_step(&Deliberation::new(&actor, &content), &content, &actor.mind.goals[0], &step, 0).unwrap().is_empty());
    }

    #[test]
    fn follower_leaves_an_advertised_hunt_that_exceeds_its_own_risk_tolerance() {
        let content = pack();
        let mut actor = view();
        actor.me.location = NamedLocation { id: LocationId(2), name: "place-2".into() };
        actor.beliefs[1].value = 10;
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: PlayerId(1), name: "leader".into() }, members: vec![], next_action: Some(Action::Hunt { hours: 1 }) });
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
        actor.me.party.as_mut().unwrap().suspended = true;
        assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty));
    }

    #[test]
    fn planned_hunting_finishes_before_fatigue_weakens_attacks() {
        let mut content = pack();
        content.verbs[1].max_minutes = 360;
        content.tuning.hunt_fatigue = 200;
        content.tuning.emergency_fatigue = 1000;
        content.tuning.fatigue_penalty_at = 700;
        content.methods[0].steps.remove(0);
        let mut actor = view();
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.me.fatigue = 100;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 3 });
        content.tuning.hunt_fatigue = 0;
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 6 });
    }

    #[test]
    fn a_planned_hunt_recovers_when_one_hour_would_weaken_attacks() {
        let mut content = pack();
        content.tuning.hunt_fatigue = 200;
        content.tuning.emergency_fatigue = 1000;
        content.tuning.fatigue_penalty_at = 700;
        content.methods[0].steps.remove(0);
        content.methods[0].steps[0].until = Some("level-at-least".into());
        let mut actor = view();
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        actor.mind = review(&actor, &content);
        actor.me.fatigue = 700;
        let intention = actor.mind.intention.clone();
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention, intention);
        assert!(!health_emergency(&actor, &content));
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: PlayerId(1), name: "leader".into() }, members: vec![], next_action: Some(Action::Travel { to: LocationId(0) }) });
        let following = decide(&actor, &content);
        assert!(!following.acts.contains(&Act::LeaveParty));
        assert!(matches!(following.action, Action::Wait { .. }));
        actor.me.party = None;
        actor.me.location = NamedLocation { id: LocationId(0), name: "place-0".into() };
        actor.here.location = actor.me.location.clone();
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
        assert_eq!(actor.mind.intention, intention);
        content.tuning.hunt_fatigue = 0;
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        assert!(matches!(decide(&actor, &content).action, Action::Hunt { .. }));
    }

    #[test]
    fn hunting_for_income_sells_when_the_safe_hunt_budget_is_exhausted_before_recovering() {
        let mut content = pack();
        content.tuning.hunt_fatigue = 26;
        content.tuning.emergency_fatigue = 1000;
        content.tuning.fatigue_penalty_at = 700;
        content.population.potion = ItemKindId(1);
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "hide".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        content.goals[0].name = "earn-col".into();
        content.goals[0].complete = "wallet-at-least".into();
        content.methods[0].steps[1].until = Some("fatigue-high".into());
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("nearest-safe-town".into()), argument: None, until: None });
        content.verbs.push(VerbDef { id: VerbId(2), name: "sell".into(), kind: VerbKind::Act, resolver: "sell".into(), describe: "Sell".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None });
        let mut actor = view();
        actor.me.col = 0;
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.me.fatigue = 673;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        actor.time.minute_of_day += 60;
        actor.me.fatigue = 699;
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "hide".into() }, qty: 3, plus: 0, durability: 0 });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(0), name: "place-0".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.inn.as_mut().unwrap().fee = 10;
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(1), name: "place-1".into() }, minutes: 20 }];
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "buyer".into() }, stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind.clone(), unit_price: 5 }], services: vec![] });
        actor.last_outcome.as_mut().unwrap().action = Action::Travel { to: LocationId(0) };
        actor.mind = review(&actor, &content);
        let sale = decide(&actor, &content);
        assert!(sale.acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 3 }));
        assert!(!matches!(sale.action, Action::Rest { .. }));
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        actor.me.inventory.clear();
        actor.me.col = 15;
        actor.time.minute_of_day += 360;
        actor.last_outcome.as_mut().unwrap().action = sale.action;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
    }

    #[test]
    fn repeated_hunting_keeps_the_plan_and_finishes_before_emergency_recovery() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("fatigue-high".into());
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("nearest-safe-town".into()), argument: None, until: None });
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let adopted = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.me.fatigue = 400;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, adopted);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        actor.time.minute_of_day += 60;
        actor.me.fatigue = 800;
        let (mind, cause) = review_with_cause(&actor, &content);
        actor.mind = mind;
        assert_eq!(cause, ReviewCause::Emergency);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, adopted);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps.get(usize::from(actor.mind.intention.as_ref().unwrap().step)), Some(BoundStep::Pending { .. })));
    }

    #[test]
    fn leveling_during_a_quest_keeps_the_return_and_turn_in_plan() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("quest-items-owned".into());
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("quest-for".into()), argument: None, until: None });
        content.verbs.push(VerbDef { id: VerbId(2), name: "turn-in".into(), kind: VerbKind::Act, resolver: "turn-in".into(), describe: "TurnIn".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.push(StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None });
        let mut actor = view();
        actor.me.quests.push(QuestStatus { quest: NamedQuest { id: QuestId(0), name: "collect".into() }, description: "Collect".into(), location: actor.me.location.clone(), needs: ItemRequirement { kind: NamedItemKind { id: ItemKindId(0), name: "material".into() }, qty: 2 }, reward: NamedItemKind { id: ItemKindId(1), name: "reward".into() }, accepted: true, completed: false });
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.me.level += 1;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(actor.mind.goals[0].target, 4);
        actor.me.inventory.push(InventoryEntry { item: None, kind: actor.me.quests[0].needs.kind.clone(), qty: 2, plus: 0, durability: 0 });
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.location = actor.me.quests[0].location.clone();
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::TurnIn { quest: QuestId(0) }));
        assert!(matches!(turn.action, Action::Wait { .. }));
    }

    /// The test content with the verbs that see to a body, each of the length the floor gives it.
    fn infirmary() -> Content {
        let mut content = pack();
        for (name, min, max) in [("treat", 45, 45), ("rest-to-heal", 240, 360), ("craft-prosthetic", 120, 120)] {
            content.verbs.push(VerbDef { id: VerbId(u16::try_from(content.verbs.len()).unwrap()), name: name.into(), kind: VerbKind::Action, resolver: name.into(), describe: String::new(), min_minutes: min, max_minutes: max, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        }
        content
    }
    fn hurt(part: u8, wound: Option<&str>, needs_treatment: bool, treated: bool) -> InjuryStatus {
        InjuryStatus { part, part_name: "left-arm".into(), wound: wound.map(str::to_owned), severity: if wound.is_some() { 2 } else { 3 }, permanent: wound.is_none(), needs_treatment, treated, prosthetic: None, mends: wound.map(|_| SimTime(9000)) }
    }

    #[test]
    fn a_wound_that_wants_setting_is_set_at_the_first_safe_place_and_nowhere_else() {
        let content = infirmary();
        let mut actor = view();
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false)];
        assert_eq!(decide(&actor, &content).action, Action::Treat { patient: actor.me.id });
        // Once set there is nothing to do about it but wait; a bruise never wanted setting.
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, true), hurt(1, Some("bruise"), false, false)];
        assert!(!matches!(decide(&actor, &content).action, Action::Treat { .. }));
        // A refusal is not asked for again in the same breath.
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false)];
        actor.failures = vec![Failure::InvalidParams];
        assert!(!matches!(decide(&actor, &content).action, Action::Treat { .. }));
        // A world without the verb has nobody choosing it.
        actor.failures.clear();
        assert!(!matches!(decide(&actor, &pack()).action, Action::Treat { .. }));
        // Someone leading others does not spend the company's time on their own arm.
        let me = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, next_action: None, leader: me.clone(), members: vec![me.clone(), NamedPlayer { id: PlayerId(5), name: "follower".into() }] });
        assert_eq!(tend_body(&actor, &content), None);
        actor.me.party.as_mut().unwrap().members.truncate(1);
        assert_eq!(tend_body(&actor, &content), Some(Action::Treat { patient: actor.me.id }), "a party of one is nobody's company");
    }

    #[test]
    fn a_smith_fits_a_part_for_themself_first_and_then_for_whoever_in_front_of_them_lacks_one() {
        let content = infirmary();
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: NamedSkill { id: SkillId(1), name: "smithing".into() }, proficiency: Permille::new(500) });
        let other = |id: u32, missing: Vec<u8>| PerceivedPlayer { player: NamedPlayer { id: PlayerId(id), name: format!("p{id}") }, level: 3, weapon: None, party: None, raid: None, missing_parts: missing };
        actor.here.players = vec![other(4, vec![5]), other(2, vec![7, 8]), other(3, vec![])];
        assert_eq!(decide(&actor, &content).action, Action::CraftProsthetic { patient: PlayerId(2), part: 7 }, "the lowest id among those missing something, and their first missing part");
        actor.me.injuries = vec![hurt(6, None, false, false)];
        assert_eq!(decide(&actor, &content).action, Action::CraftProsthetic { patient: actor.me.id, part: 6 });
        // A part already worn is not made twice, and nobody without the trade makes one.
        actor.me.injuries[0].prosthetic = Some(ItemId(9));
        assert_eq!(decide(&actor, &content).action, Action::CraftProsthetic { patient: PlayerId(2), part: 7 });
        actor.me.skills.clear();
        assert!(!matches!(decide(&actor, &content).action, Action::CraftProsthetic { .. }));
    }

    #[test]
    fn a_rest_is_taken_in_bed_when_something_is_mending_or_nerve_is_shaken() {
        let content = infirmary();
        let mut actor = view();
        assert!(!bed_rest_wanted(&actor, &content, 6), "someone whole and steady just sleeps");
        actor.me.injuries = vec![hurt(1, Some("deep-cut"), false, false)];
        assert!(bed_rest_wanted(&actor, &content, 6));
        assert!(!bed_rest_wanted(&actor, &content, 3), "three hours is too short to count as bed rest");
        // Lying still does nothing for a bone nobody has set, or for what will never mend.
        actor.me.injuries = vec![hurt(2, Some("fracture"), true, false), hurt(6, None, false, false)];
        assert!(!bed_rest_wanted(&actor, &content, 6));
        actor.me.stress = 60; actor.me.stress_shaken = 60;
        assert!(bed_rest_wanted(&actor, &content, 6));
        assert!(!bed_rest_wanted(&actor, &pack(), 6), "a world without the verb has nobody choosing it");
    }

    #[test]
    fn worn_out_armor_is_mended_where_a_smith_is_and_never_sends_anyone_travelling() {
        let mut content = infirmary();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "coat".into(), kind: ItemKind::Armor, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 10, per_plus: 0, max_plus: 0, durability: 80, heal: 0, buy_price: 100, sell_price: 25 });
        let mut actor = view();
        actor.me.armor = Some(EquipmentStatus { item: ItemId(0), kind: NamedItemKind { id: ItemKindId(0), name: "coat".into() }, plus: 0, durability: 0 });
        let mut acts = Vec::new();
        assert_eq!(maintain_weapon(&Deliberation::new(&actor, &content), &content, &mut acts), None, "no smith here and no skill: it waits");
        assert!(acts.is_empty());
        actor.me.skills.push(SkillStatus { slot: 1, skill: NamedSkill { id: SkillId(1), name: "smithing".into() }, proficiency: Permille::new(500) });
        assert_eq!(maintain_weapon(&Deliberation::new(&actor, &content), &content, &mut acts), Some(Action::Repair { item: ItemId(0) }));
        actor.me.armor.as_mut().unwrap().durability = 1;
        assert_eq!(maintain_weapon(&Deliberation::new(&actor, &content), &content, &mut acts), None, "armor with anything left in it is left alone");
    }

    #[test]
    fn broken_weapon_maintenance_preserves_the_persistent_plan() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "weapon".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 10, defense: 0, per_plus: 1, max_plus: 3, durability: 100, heal: 0, buy_price: 100, sell_price: 25 });
        let mut actor = view();
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: NamedItemKind { id: ItemKindId(0), name: "weapon".into() }, plus: 0, durability: 0 });
        actor.me.skills.push(SkillStatus { slot: 1, skill: NamedSkill { id: SkillId(1), name: "smithing".into() }, proficiency: Permille::new(500) });
        actor.mind = review(&actor, &content);
        let planned = actor.mind.intention.clone();
        assert_eq!(decide(&actor, &content).action, Action::Repair { item: ItemId(0) });
        assert_eq!(review(&actor, &content).intention, planned);
    }

    #[test]
    fn a_guide_offer_is_valued_from_advertised_keys_and_the_buyers_own_knowledge() {
        let mut content = pack();
        content.tuning.proposal_threshold = 50;
        content.facts[1].price = 200;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "guide".into(), kind: ItemKind::Guide, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 0, sell_price: 0 });
        let mut actor = view();
        let seller = NamedPlayer { id: PlayerId(1), name: "seller".into() };
        let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Item { item: ItemId(7) }] }, want: Bundle { goods: vec![Good::Col { amount: 40 }] }, at: actor.me.location.id, window: window(&actor, &content) };
        actor.inbox.push(InboxMessage { id: MessageId(0), from: seller.clone(), time: SimTime::ZERO, content: MessageContent::Proposal(proposal.clone()), via: None });
        let fact = FactRef { kind: FactKindId(1), a: 9, b: 0 };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: seller, recipient: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, proposal, state: CommitmentState::Proposed, obligations: vec![], window: None, location: None,
            offered_items: vec![OfferedItem { item: ItemId(7), kind: NamedItemKind { id: ItemKindId(0), name: "guide".into() }, plus: 0, durability: 0, facts: vec![fact], author: None }] });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: true }));
        actor.beliefs.push(zone_belief(9, 5));
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn upgrading_discovers_an_unknown_material_source_before_gathering_it() {
        let mut content = pack();
        for id in 0..2 {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("material-{id}"), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        }
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![(ItemKindId(0), 1)], base_success: Permille::ONE });
        content.facts.push(FactKindDef { id: FactKindId(3), name: "zone-material".into(), args: vec![], value: FactType::Yield, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 40, price: 0, lie_allowed: true, truth: None, track: false });
        content.goals[0].name = "upgrade-weapon".into();
        content.goals[0].complete = "ongoing".into();
        content.methods[0].steps[0].selector = Some("upgrade-material-zone".into());
        content.considerations.push(ConsiderationDef { id: ConsiderationId(2), name: "unknown-source".into(), input: "upgrade-material-source-unavailable".into(), argument: None, curve: CurveId(0), weight: 0 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "explore".into(), kind: VerbKind::Action, resolver: "explore".into(), describe: "Explore".into(), min_minutes: 30, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods.push(MethodDef { id: MethodId(1), name: "find-upgrade-material-source".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("frontier-target".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None }] });
        content.goals[0].methods.push(MethodId(1));
        let mut actor = view();
        let mut unrelated_source = zone_belief(1, 100);
        unrelated_source.fact = FactRef { kind: FactKindId(3), a: 1, b: 1 };
        actor.beliefs.push(unrelated_source);
        assert_eq!(location_selector(&Deliberation::new(&actor, &content), &content, "upgrade-material-zone"), None);
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "upgrade-material-source-unavailable", None), 1000);
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(1));
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(1), name: content.locations[1].name.clone() };
        actor.here.location = actor.me.location.clone();
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Explore);
        assert_eq!(location_selector(&Deliberation::new(&actor, &content), &content, "upgrade-material-zone"), None);
        actor.time.minute_of_day += 30;
        actor.me.explored_locations.push(actor.me.location.clone());
        let mut learned_source = zone_belief(1, 50);
        learned_source.fact = FactRef { kind: FactKindId(3), a: 1, b: 0 };
        actor.last_outcome.as_mut().unwrap().action = Action::Explore;
        actor.last_outcome.as_mut().unwrap().learned.push(learned_source.clone());
        actor.beliefs.push(learned_source);
        actor.mind = review(&actor, &content);
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "upgrade-material-source-unavailable", None), 0);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(0));
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "material-0".into() }, qty: 1, plus: 0, durability: 0 });
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "upgrade-material-source-unavailable", None), 0);
        assert_eq!(location_selector(&Deliberation::new(&actor, &content), &content, "upgrade-material-zone"), None);
    }

    #[test]
    fn quest_hunting_selects_the_believed_material_source_over_the_nearest_zone() {
        let mut content = pack();
        content.methods[0].steps[0].selector = Some("quest-material-zone".into());
        content.facts.push(FactKindDef { id: FactKindId(3), name: "zone-material".into(), args: vec![], value: FactType::Yield, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 40, price: 0, lie_allowed: true, truth: None, track: false });
        let mut actor = view();
        actor.beliefs[1].value = 4;
        let mut source = zone_belief(2, 100);
        source.fact.kind = FactKindId(3);
        actor.beliefs.push(source);
        actor.me.quests.push(QuestStatus { quest: NamedQuest { id: QuestId(0), name: "collect".into() }, description: "Collect".into(), location: actor.me.location.clone(), needs: ItemRequirement { kind: NamedItemKind { id: ItemKindId(0), name: "material".into() }, qty: 2 }, reward: NamedItemKind { id: ItemKindId(1), name: "reward".into() }, accepted: true, completed: false });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn empty_potions_detour_to_an_affordable_known_supplier_without_losing_the_plan() {
        let mut content = pack();
        content.facts.push(FactKindDef { id: FactKindId(3), name: "vendor-price".into(), args: vec![], value: FactType::Col, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 40, price: 0, lie_allowed: true, truth: None, track: false });
        let mut actor = view();
        let mut quote = zone_belief(0, 20);
        quote.fact.kind = FactKindId(3);
        actor.beliefs.push(quote);
        actor.mind = review(&actor, &content);
        let intention = actor.mind.intention.clone();
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        assert_eq!(review_with_cause(&actor, &content).1, ReviewCause::Emergency);
        assert_eq!(review(&actor, &content).intention, intention);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.col = 0;
        assert!(!emergency(&Deliberation::new(&actor, &content), &content));
    }

    #[test]
    fn a_subgoal_finishes_at_its_captured_target_and_resumes_the_parent_method() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("level-at-least".into());
        content.goals.push(GoalDef { id: GoalKindId(1), name: "parent-purpose".into(), complete: "ongoing".into(), abandon_after_failures: 3, abandon_if: vec![], methods: vec![MethodId(1)] });
        content.methods.push(MethodDef { id: MethodId(1), name: "prepare-and-return".into(), goal: GoalKindId(1), min_minutes: 360, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Subgoal(GoalKindId(0)), selector: None, argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("nearest-safe-town".into()), argument: None, until: None }] });
        content.careers[0].goals = vec![(GoalKindId(1), 600)];
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let adopted = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        actor.time.minute_of_day += 60;
        actor.me.level = 4;
        actor.last_outcome.as_mut().unwrap().action = Action::Hunt { hours: 1 };
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, adopted);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
    }

    #[test]
    fn fair_material_trade_accepts_surplus_and_protects_the_buyers_own_upgrade_needs() {
        let mut content = pack();
        content.tuning.proposal_threshold = 400;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "material".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![(ItemKindId(0), 2)], base_success: Permille::ONE });
        let mut actor = view();
        actor.mind.traits.push(TraitStatus { kind: NamedTrait { id: TraitId(2), name: "greed".into() }, value: Permille::new(500) });
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "material".into() }, qty: 4, plus: 0, durability: 0 });
        let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 10 }] }, want: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 2 }] }, at: actor.me.location.id, window: window(&actor, &content) };
        actor.inbox.push(InboxMessage { id: MessageId(0), from: NamedPlayer { id: PlayerId(1), name: "buyer".into() }, time: SimTime::ZERO, content: MessageContent::Proposal(proposal), via: None });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: true }));
        actor.me.inventory[0].qty = 2;
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn goal_transitions_preserve_same_time_abandonment_and_readoption() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let original = actor.mind.goals[0].clone();
        actor.mind.goals[0].failures = 3;
        actor.mind.last_review_day = None;
        let (mind, _, transitions) = review_with_transitions(&actor, &content);
        assert!(transitions.iter().any(|transition| matches!(transition, GoalTransition::Abandoned(goal) if goal.kind.id == original.kind.id && goal.created == original.created)));
        assert!(transitions.iter().any(|transition| matches!(transition, GoalTransition::Adopted(goal) if goal.kind.id == original.kind.id && goal.created == original.created)));
        assert_eq!(mind.goals[0].failures, 0);
        actor.mind = mind;
        actor.me.level += 1;
        let (_, _, completed) = review_with_transitions(&actor, &content);
        assert!(completed.iter().any(|transition| matches!(transition, GoalTransition::Achieved(goal) if goal.kind.id == original.kind.id)));
        assert!(!completed.iter().any(|transition| matches!(transition, GoalTransition::Abandoned(_))));
    }

    #[test]
    fn a_willing_follower_waits_for_the_leaders_compatible_episode() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: PlayerId(1), name: "leader".into() }, members: vec![], next_action: Some(Action::Travel { to: LocationId(1) }) });
        let turn = decide(&actor, &content);
        assert!(!turn.acts.contains(&Act::LeaveParty));
        assert!(matches!(turn.action, Action::Wait { .. }));
    }

    #[test]
    fn follower_recovery_forecasts_advertised_work_instead_of_its_private_hunt() {
        let mut content = pack();
        content.tuning.hunt_fatigue = 200;
        content.tuning.fatigue_penalty_at = 700;
        content.tuning.emergency_fatigue = 850;
        // The raid in these views is on a boss, so the pack has one.
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        for in_raid in [false, true] {
            let mut actor = view();
            actor.mind = review(&actor, &content);
            actor.me.fatigue = 640;
            let leader = NamedPlayer { id: PlayerId(1), name: "leader".into() };
            if in_raid {
                actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: NamedBoss { id: BossId(0), name: "boss".into() }, leader, members: vec![], next_action: Some(Action::Travel { to: LocationId(1) }) });
            } else {
                actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader, members: vec![], next_action: Some(Action::Travel { to: LocationId(1) }) });
            }
            let following = decide(&actor, &content);
            assert!(!following.acts.contains(&Act::LeaveParty));
            assert!(matches!(following.action, Action::Wait { .. }));

            if in_raid { actor.me.raid.as_mut().unwrap().next_action = Some(Action::Wait { minutes: 120 }); }
            else { actor.me.party.as_mut().unwrap().next_action = Some(Action::Wait { minutes: 120 }); }
            let independent = decide(&actor, &content);
            assert!(independent.acts.contains(&Act::LeaveParty));
            assert_eq!(independent.action, Action::Rest { hours: 6 });

            actor.mind.intention.as_mut().unwrap().steps = vec![BoundStep::Action(Action::Wait { minutes: 300 })];
            if in_raid { actor.me.raid.as_mut().unwrap().next_action = Some(Action::Hunt { hours: 1 }); }
            else { actor.me.party.as_mut().unwrap().next_action = Some(Action::Hunt { hours: 1 }); }
            let recovering = decide(&actor, &content);
            assert!(recovering.acts.contains(&Act::LeaveParty));
            assert_eq!(recovering.action, Action::Rest { hours: 6 });

            if in_raid { actor.me.raid.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(1) }); }
            else { actor.me.party.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(1) }); }
            actor.me.hp = 1;
            assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
            actor.me.hp = actor.me.hp_max;
            actor.me.fatigue = content.tuning.emergency_fatigue;
            assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
        }
    }

    #[test]
    fn colocated_waits_with_different_durations_keep_the_group_without_missing_a_duty() {
        let mut content = pack();
        content.tuning.obligation_base = 1000;
        // The raid in these views is on a boss, so the pack has one.
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        for in_raid in [false, true] {
            let mut actor = view();
            actor.mind = review(&actor, &content);
            actor.mind.intention.as_mut().unwrap().steps = vec![BoundStep::Action(Action::Wait { minutes: 300 })];
            let leader = NamedPlayer { id: PlayerId(1), name: "leader".into() };
            if in_raid {
                actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: NamedBoss { id: BossId(0), name: "boss".into() }, leader, members: vec![], next_action: Some(Action::Wait { minutes: 120 }) });
            } else {
                actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader, members: vec![], next_action: Some(Action::Wait { minutes: 120 }) });
            }
            assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty));

            let meeting = Window { start: now(&actor).plus_minutes(20), end: now(&actor).plus_minutes(80) };
            let participant = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
            actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: participant.clone(), recipient: NamedPlayer { id: PlayerId(2), name: "partner".into() }, proposal: Proposal::Meet { at: LocationId(1), window: meeting.clone() }, state: CommitmentState::Accepted,
                obligations: vec![ObligationStatus { player: participant, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(meeting), location: Some(NamedLocation { id: LocationId(1), name: "place-1".into() }) });
            let attending = decide(&actor, &content);
            assert!(attending.acts.contains(&Act::LeaveParty));
            assert_eq!(attending.action, Action::Travel { to: LocationId(1) });
        }
    }

    #[test]
    fn raid_progress_values_the_followers_own_clear_goal_against_an_npc_upgrade() {
        let mut content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        content.tuning.raid_min_level = 8;
        content.locations[1].safe = true;
        content.locations[1].kind = LocationKind::Town;
        let mut detour = content.locations[2].clone();
        detour.id = LocationId(3);
        detour.name = "detour".into();
        content.locations.push(detour);
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        content.goals[0].name = "upgrade-weapon".into();
        content.goals[0].complete = "ongoing".into();
        content.goals.push(GoalDef { id: GoalKindId(1), name: "clear-boss".into(), complete: "boss-defeated".into(), abandon_after_failures: 3, abandon_if: vec![], methods: vec![] });
        content.methods[0].name = "npc-upgrade".into();
        actor.mind.goals[0].kind.name = content.goals[0].name.clone();
        actor.mind.intention.as_mut().unwrap().method.name = content.methods[0].name.clone();
        actor.me.level = 12;
        actor.mind.intention.as_mut().unwrap().steps = vec![BoundStep::Action(Action::Travel { to: LocationId(1) })];
        actor.mind.intention.as_mut().unwrap().utility = 800;
        let mut clear_goal = actor.mind.goals[0].clone();
        clear_goal.kind = NamedGoal { id: GoalKindId(1), name: "clear-boss".into() };
        clear_goal.priority = 1000;
        actor.mind.goals.push(clear_goal);
        actor.here.routes.push(RouteStatus { to: NamedLocation { id: LocationId(3), name: "detour".into() }, minutes: 20 });
        actor.beliefs.push(zone_belief(3, 4));
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: NamedBoss { id: BossId(0), name: "boss".into() }, leader: NamedPlayer { id: PlayerId(1), name: "leader".into() }, members: vec![], next_action: Some(Action::Travel { to: LocationId(2) }) });
        let following = decide(&actor, &content);
        assert!(!following.acts.contains(&Act::LeaveParty));
        assert!(matches!(following.action, Action::Wait { .. }));

        let mut stronger = actor.clone();
        stronger.mind.intention.as_mut().unwrap().utility = 1500;
        assert!(decide(&stronger, &content).acts.contains(&Act::LeaveParty));
        // Having mustered is an obligation of its own, on top of wanting the boss dead, and
        // it holds those who came along without wanting it for themselves. It holds nobody
        // to a raid that is not going there.
        let mut bound = content.clone();
        bound.tuning.obligation_base = 1000;
        assert!(!decide(&stronger, &bound).acts.contains(&Act::LeaveParty));
        let mut along = actor.clone();
        along.mind.goals.retain(|goal| goal.kind.name != "clear-boss");
        assert!(decide(&along, &content).acts.contains(&Act::LeaveParty));
        assert!(!decide(&along, &bound).acts.contains(&Act::LeaveParty));
        along.me.raid.as_mut().unwrap().next_action = Some(Action::Wait { minutes: 120 });
        assert!(decide(&along, &bound).acts.contains(&Act::LeaveParty));
        for action in [Action::Travel { to: LocationId(3) }, Action::Wait { minutes: 120 }, Action::FightBoss] {
            let mut unrelated = actor.clone();
            unrelated.me.raid.as_mut().unwrap().next_action = Some(action);
            assert!(decide(&unrelated, &content).acts.contains(&Act::LeaveParty));
        }
        let mut unknown = actor.clone();
        unknown.here.routes.retain(|route| route.to.id != LocationId(2));
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        unknown.beliefs.push(known_room);
        assert!(decide(&unknown, &content).acts.contains(&Act::LeaveParty));
        let mut known_hops = unknown.clone();
        let mut remembered_route = zone_belief(3, 20);
        remembered_route.fact = FactRef { kind: FactKindId(2), a: 3, b: 2 };
        known_hops.beliefs.push(remembered_route);
        known_hops.me.raid.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(3) });
        assert!(!decide(&known_hops, &content).acts.contains(&Act::LeaveParty));
        let mut without_goal = actor.clone();
        without_goal.mind.goals.pop();
        assert!(decide(&without_goal, &content).acts.contains(&Act::LeaveParty));
        let mut unsafe_trip = actor.clone();
        unsafe_trip.beliefs[1].value = 30;
        assert!(decide(&unsafe_trip, &content).acts.contains(&Act::LeaveParty));
        let mut injured = actor.clone();
        injured.me.hp = 1;
        assert!(decide(&injured, &content).acts.contains(&Act::LeaveParty));

        let mut at_boss = actor.clone();
        at_boss.me.location = NamedLocation { id: LocationId(2), name: "boss-room".into() };
        at_boss.here.location = at_boss.me.location.clone();
        at_boss.here.routes = vec![RouteStatus { to: actor.here.routes[0].to.clone(), minutes: 20 }];
        at_boss.me.raid.as_mut().unwrap().next_action = Some(Action::FightBoss);
        assert!(!decide(&at_boss, &content).acts.contains(&Act::LeaveParty));
        at_boss.me.level = 7;
        at_boss.beliefs[1].value = 1;
        assert!(decide(&at_boss, &content).acts.contains(&Act::LeaveParty));

        content.tuning.obligation_base = 2000;
        let meeting = Window { start: now(&actor).plus_minutes(10), end: now(&actor).plus_minutes(90) };
        let participant = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: participant.clone(), recipient: NamedPlayer { id: PlayerId(2), name: "partner".into() }, proposal: Proposal::Meet { at: LocationId(1), window: meeting.clone() }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: participant, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(meeting), location: Some(actor.here.routes[0].to.clone()) });
        let attending = decide(&actor, &content);
        assert!(attending.acts.contains(&Act::LeaveParty));
        assert_eq!(attending.action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn recovery_with_a_full_inbox_keeps_the_turn_inside_the_shared_act_budget() {
        let content = pack();
        let mut actor = view();
        actor.me.hp = 1;
        for id in 0..32 {
            actor.inbox.push(InboxMessage { id: MessageId(id), from: NamedPlayer { id: PlayerId(id + 1), name: format!("sender-{id}") }, time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::Friend), via: None });
        }
        let turn = decide(&actor, &content);
        assert!(turn.acts.len() <= MAX_ACTS_PER_TURN);
        assert!(matches!(turn.action, Action::Rest { .. }));
    }

    #[test]
    fn a_long_unknown_route_does_not_inherit_zero_danger_from_its_safe_origin() {
        let content = pack();
        let mut actor = view();
        actor.me.level = 1;
        actor.mind.traits[0].value = Permille::ONE;
        actor.beliefs = vec![zone_belief(0, 0)];
        let mut route = zone_belief(0, 240);
        route.fact.kind = FactKindId(2);
        route.fact.b = 2;
        actor.beliefs.push(route);
        actor.here.routes[1].minutes = 240;
        assert!(risk(&Deliberation::new(&actor, &content), &content, LocationId(2)) > 0);
        assert_eq!(frontier(&Deliberation::new(&actor, &content), &content), Some(LocationId(1)));
    }

    #[test]
    fn large_valid_exchange_bundles_clamp_utility_without_overflow() {
        let content = pack();
        let actor = view();
        let proposal = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: i32::MAX as u32 }, Good::Col { amount: i32::MAX as u32 }] }, want: Bundle { goods: vec![Good::Col { amount: 1 }] }, at: actor.me.location.id, window: window(&actor, &content) };
        assert_eq!(proposal_value(&actor, &content, &proposal), 1000);
        let gift = Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: i32::MAX as u32 }] }, want: Bundle { goods: vec![] }, at: actor.me.location.id, window: window(&actor, &content) };
        assert_eq!(proposal_value(&actor, &content, &gift), 1000);
    }

    #[test]
    fn weekly_knowledge_quota_stays_complete_until_the_owned_counter_resets() {
        let mut content = pack();
        content.tuning.knowledge_sales_week_target = 5;
        content.goals[0].complete = "knowledge-sales-at-least".into();
        let mut actor = view();
        actor.me.knowledge_sales_this_week = 5;
        actor.mind = review(&actor, &content);
        assert!(actor.mind.goals.is_empty());
        actor.time.day = 7;
        actor.me.knowledge_sales_this_week = 0;
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.goals[0].target, 5);
        actor.me.knowledge_sales_this_week = 5;
        actor.mind = review(&actor, &content);
        assert!(actor.mind.goals.is_empty());
    }

    #[test]
    fn party_invite_plans_do_not_invite_an_existing_member_again() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("friend-to-accompany".into()), argument: Some("party-invite".into()), until: None }];
        let mut actor = view();
        let friend = NamedPlayer { id: PlayerId(1), name: "friend".into() };
        actor.relationships.push(RelationshipStatus { player: friend.clone(), trust: 100, affinity: 100, respect: 0, familiarity: Permille::ZERO, friend: true, memories: vec![] });
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, members: vec![friend], next_action: None });
        actor.mind = review(&actor, &content);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::PartyInvite, .. })));
        assert!(actor.mind.intention.is_none());
    }

    #[test]
    fn guides_include_priced_information_instead_of_free_status_news() {
        let mut content = pack();
        content.facts[1].price = 35;
        let mut actor = view();
        actor.beliefs[0].fact.kind = FactKindId(0);
        let facts = guide_facts(&actor, &content);
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].kind, FactKindId(1));
    }

    #[test]
    fn essential_purchase_precedes_replies_when_the_inbox_is_full() {
        let content = pack();
        let mut actor = view();
        for id in 0..32 { actor.inbox.push(InboxMessage { id: MessageId(id), from: NamedPlayer { id: PlayerId(id + 1), name: "sender".into() }, time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::Friend), via: None }); }
        let purchase = Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 };
        let turn = finish_turn(&Deliberation::new(&actor, &content), &content, vec![purchase.clone()], Action::Wait { minutes: 1 });
        assert_eq!(turn.acts[0], purchase);
        assert_eq!(turn.acts.len(), MAX_ACTS_PER_TURN);
    }

    #[test]
    fn a_follower_leaves_when_the_leader_delays_its_unrelated_training_goal() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: PlayerId(1), name: "leader".into() }, members: vec![], next_action: Some(Action::Wait { minutes: 360 }) });
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::LeaveParty));
        assert_eq!(turn.action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn a_service_advertisement_tells_only_the_actors_owned_occupation_opinion() {
        let mut content = pack();
        content.facts.push(FactKindDef { id: FactKindId(3), name: "player-occupation".into(), args: vec![], value: FactType::Occupation, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "tell".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("service-customers".into()), argument: Some("own-occupation".into()), until: None }];
        let mut actor = view();
        actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(1), name: "customer".into() }, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        let mut opinion = zone_belief(0, 1);
        opinion.fact.kind = FactKindId(3);
        actor.beliefs.push(opinion);
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(1), facts, .. } if facts.len() == 1 && facts[0].fact.kind == FactKindId(3) && facts[0].fact.a == actor.me.id.0 && facts[0].value.is_none())));
        actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(2), name: "unfamiliar customer".into() }, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.relationships.push(RelationshipStatus { player: actor.here.players[0].player.clone(), trust: 0, affinity: 0, respect: 0, familiarity: Permille::new(100), friend: false, memories: vec![] });
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(2), .. })));
        actor.relationships[0].familiarity = Permille::ZERO;
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(1), .. })));
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, members: vec![actor.here.players[0].player.clone()], next_action: None });
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { to: PlayerId(2), .. })));
    }

    #[test]
    fn completing_a_method_cycle_preserves_an_unfinished_ongoing_intention() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.mind = review(&actor, &content);
        let initial = actor.mind.intention.clone().unwrap();
        actor.time.minute_of_day += 60;
        actor.last_outcome = Some(ActionOutcome { action: Action::Hunt { hours: 1 }, minutes: 60, encounters_won: 1, damage_taken: 0, potions_used: 0, col: 1, xp: 1, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        let renewed = actor.mind.intention.as_ref().unwrap();
        assert_eq!(renewed.started, initial.started);
        assert_eq!(renewed.protected_until, initial.protected_until);
        assert_eq!(decide(&actor, &content).action, Action::Hunt { hours: 1 });
    }

    #[test]
    fn knowing_ones_own_smith_career_does_not_create_a_self_commission_target() {
        let mut content = pack();
        content.careers[0].name = "smith".into();
        content.facts.push(FactKindDef { id: FactKindId(3), name: "player-occupation".into(), args: vec![], value: FactType::Occupation, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        let mut actor = view();
        let mut occupation = zone_belief(actor.me.id.0, 0);
        occupation.fact.kind = FactKindId(3);
        actor.beliefs.push(occupation);
        assert_eq!(best_smith(&actor, &content), None);
    }

    #[test]
    fn repeated_hunting_returns_to_its_bound_source_after_a_recovery_detour() {
        let mut content = pack();
        content.methods[0].steps[1].until = Some("level-at-least".into());
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.mind.intention.as_mut().unwrap().steps = vec![BoundStep::Action(Action::Travel { to: LocationId(1) }), BoundStep::Repeat { action: Action::Hunt { hours: 1 }, until: "level-at-least".into(), goal: actor.mind.goals[0].kind.clone(), target: actor.mind.goals[0].target }];
        actor.mind.intention.as_mut().unwrap().step = 1;
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn buying_frontier_information_requires_money_and_a_missing_fact() {
        let mut content = pack();
        content.goals[0].name = "discover".into();
        content.goals[0].complete = "ongoing".into();
        content.facts[1].price = 30;
        content.verbs[1].name = "propose".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("fact-buyers".into()), argument: Some("exchange".into()), until: None }];
        let mut actor = view();
        actor.me.col = 0;
        actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(1), name: "supplier".into() }, level: 1, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());
        actor.me.col = 100;
        actor.beliefs.clear();
        actor.inbox.push(InboxMessage { id: MessageId(0), from: actor.here.players[0].player.clone(), time: now(&actor), content: MessageContent::Proposal(Proposal::Exchange { give: Bundle { goods: vec![Good::Fact { fact: FactRef { kind: FactKindId(1), a: 1, b: 0 } }] }, want: Bundle { goods: vec![Good::Col { amount: 30 }] }, at: actor.me.location.id, window: window(&actor, &content) }), via: None });
        actor.mind.last_review_day = None;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::Exchange { give, want, .. }, .. } if give.goods == vec![Good::Col { amount: 30 }] && matches!(want.goods[0], Good::Fact { .. }))));
    }

    #[test]
    fn urgent_inn_recovery_reserves_its_quote_before_optional_potions() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "potion".into(), kind: ItemKind::Consumable, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 50, buy_price: 50, sell_price: 0 });
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let intention = actor.mind.intention.clone();
        actor.me.col = 50;
        actor.me.fatigue = 1000;
        actor.here.inn.as_mut().unwrap().fee = 10;
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "supplier".into() }, stock: vec![VendorStock { kind: NamedItemKind { id: ItemKindId(0), name: "potion".into() }, buy_price: 50, sell_price: 0 }], buyback: vec![], services: vec![] });
        let recovery = decide(&actor, &content);
        assert_eq!(recovery.action, Action::Rest { hours: 6 });
        assert!(!recovery.acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        actor.me.col = 60;
        let stocked_recovery = decide(&actor, &content);
        assert_eq!(stocked_recovery.action, Action::Rest { hours: 6 });
        assert!(stocked_recovery.acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        assert_eq!(actor.mind.intention, intention);
    }

    #[test]
    fn poor_recovery_sells_only_enough_surplus_to_pay_the_observed_inn_quote() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![(ItemKindId(0), 2)], base_success: Permille::ONE });
        let mut actor = view();
        actor.me.col = 0;
        actor.me.fatigue = 1000;
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "ore".into() }, qty: 4, plus: 0, durability: 0 });
        actor.here.inn = Some(InnQuote { fee: 10, minutes: 360 });
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "buyer".into() }, stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind.clone(), unit_price: 5 }], services: vec![] });
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 2 }));
        assert!(matches!(turn.action, Action::Rest { .. }));
        actor.me.inventory.clear();
        let penniless = decide(&actor, &content);
        assert!(!matches!(penniless.action, Action::Rest { .. }));
    }

    #[test]
    fn an_agent_already_in_a_party_declines_another_invitation() {
        let content = pack();
        let mut actor = view();
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, members: vec![], next_action: None });
        actor.inbox.push(InboxMessage { id: MessageId(0), from: NamedPlayer { id: PlayerId(1), name: "other-leader".into() }, time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn a_successful_planned_episode_is_not_failed_by_an_unrelated_social_act() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        actor.time.minute_of_day += 20;
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.last_outcome = Some(ActionOutcome { action: Action::Travel { to: LocationId(1) }, minutes: 20, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.failures.push(Failure::PartyFull);
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_ne!(cause, ReviewCause::Failure);
        assert_eq!(mind.intention.as_ref().unwrap().started, started);
        assert_eq!(mind.goals[0].failures, 0);
    }

    #[test]
    fn training_rejects_a_trivial_source_while_cash_hunting_can_still_use_it() {
        let mut content = pack();
        content.tuning.xp_danger = vec![(-3, 0), (-2, 50), (-1, 120), (0, 200), (1, 300), (2, 450), (3, 650)];
        let mut actor = view();
        actor.me.level = 6;
        actor.beliefs = vec![zone_belief(1, 1), zone_belief(2, 6)];
        assert_eq!(training_zone(&Deliberation::new(&actor, &content), &content), Some(LocationId(2)));
        actor.beliefs.pop();
        assert_eq!(training_zone(&Deliberation::new(&actor, &content), &content), None);
        assert_eq!(hunting_zone(&Deliberation::new(&actor, &content), &content, false), Some(LocationId(1)));
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "needs-new-training-zone", None), 1000);
    }

    #[test]
    fn routine_income_sales_keep_the_potion_that_the_reflex_would_repurchase() {
        let mut content = pack();
        content.population.potion = ItemKindId(1);
        for (id, kind) in [(0, ItemKind::Material), (1, ItemKind::Consumable)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("item-{id}"), kind, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 50, sell_price: 25 });
        }
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![(ItemKindId(0), 4)], base_success: Permille::ONE });
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "sell".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        for (id, quantity) in [(0, 4), (1, 1)] { actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(id), name: format!("item-{id}") }, qty: quantity, plus: 0, durability: 0 }); }
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "buyer".into() }, stock: vec![VendorStock { kind: actor.me.inventory[1].kind.clone(), buy_price: 50, sell_price: 25 }], buyback: actor.me.inventory.iter().map(|entry| BuybackQuote { kind: entry.kind.clone(), unit_price: 25 }).collect(), services: vec![] });
        actor.mind = review(&actor, &content);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Sell { .. } | Act::Buy { .. })));
        actor.me.inventory[1].qty = 3;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(1), qty: 2 }));
        actor.me.inventory[1].qty = 1;
        actor.me.fatigue = 1000;
        actor.me.col = 0;
        actor.here.inn.as_mut().unwrap().fee = 125;
        let recovery = decide(&actor, &content);
        assert_eq!(recovery.action, Action::Rest { hours: 6 });
        assert!(recovery.acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(1), qty: 1 }));
    }

    #[test]
    fn a_selected_vendor_sale_prevents_an_optional_trade_pledging_the_same_stack() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "hide".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 4 });
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "sell".into();
        content.verbs[1].kind = VerbKind::Act;
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        content.storylets.push(StoryletDef { id: StoryletId(0), name: "offer-surplus".into(), kind: StoryletKind::Offer, anchor: "here".into(), roles: vec![], requires: vec![], considerations: vec![], verb: None, offer: Some(OfferKind::SellMaterials), window_minutes: 360, quantity: 5, price_multiplier: 1000, base_price: 0, weight: 100, cooldown_minutes: 0, present: "offer-surplus".into() });
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "hide".into() }, qty: 5, plus: 0, durability: 0 });
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "buyer".into() }, stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind.clone(), unit_price: 4 }], services: vec![] });
        let sale = Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 5 };
        let trade = Act::Propose { to: PlayerId(1), proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 5 }] }, want: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location.id, window: window(&actor, &content) }, via: Some(StoryletId(0)) };
        actor.opportunities.push(Opportunity { storylet: NamedStorylet { id: StoryletId(0), name: "offer-surplus".into() }, description: "sell surplus".into(), cast: vec![], act: trade.clone() });
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&sale));
        assert!(!turn.acts.contains(&trade));
        assert!(!offer_respects_resources(&Deliberation::new(&actor, &content), &content, &trade, std::slice::from_ref(&sale)));
        actor.me.inventory[0].qty = 10;
        assert!(offer_respects_resources(&Deliberation::new(&actor, &content), &content, &trade, &[sale]));
    }

    #[test]
    fn a_vendor_sale_can_fund_income_without_selling_reserved_upgrade_materials() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![(ItemKindId(0), 2)], base_success: Permille::ONE });
        content.goals[0].complete = "wallet-at-least".into();
        content.verbs[1].name = "sell".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "ore".into() }, qty: 4, plus: 0, durability: 0 });
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "buyer".into() }, stock: vec![], buyback: vec![BuybackQuote { kind: actor.me.inventory[0].kind.clone(), unit_price: 5 }], services: vec![] });
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.contains(&Act::Sell { vendor: VendorId(0), item: ItemKindId(0), qty: 2 }));
    }

    #[test]
    fn a_planned_commission_prevents_an_optional_sale_of_the_same_materials() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![(ItemKindId(0), 4)], base_success: Permille::ONE });
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "ore".into() }, qty: 4, plus: 0, durability: 0 });
        let commission = Act::Propose { to: PlayerId(1), proposal: Proposal::Commission { item: ItemId(0), plus: 1, materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, payment: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location.id, window: window(&actor, &content) }, via: None };
        let offer = Act::Propose { to: PlayerId(1), proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, want: Bundle { goods: vec![Good::Col { amount: 16 }] }, at: actor.me.location.id, window: window(&actor, &content) }, via: Some(StoryletId(0)) };
        assert!(!offer_respects_resources(&Deliberation::new(&actor, &content), &content, &offer, &[commission]));
    }

    #[test]
    fn fair_payment_for_the_sole_training_weapon_does_not_cover_lost_progress() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "weapon".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 10, defense: 0, per_plus: 0, max_plus: 1, durability: 100, heal: 0, buy_price: 100, sell_price: 50 });
        content.tuning.proposal_threshold = 400;
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: NamedItemKind { id: ItemKindId(0), name: "weapon".into() }, plus: 0, durability: 100 });
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(0)), kind: actor.me.weapon.as_ref().unwrap().kind.clone(), qty: 1, plus: 0, durability: 100 });
        actor.mind.traits.push(TraitStatus { kind: NamedTrait { id: TraitId(2), name: "greed".into() }, value: Permille::new(500) });
        actor.inbox.push(InboxMessage { id: MessageId(0), from: NamedPlayer { id: PlayerId(1), name: "buyer".into() }, time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 100 }] }, want: Bundle { goods: vec![Good::Item { item: ItemId(0) }] }, at: actor.me.location.id, window: window(&actor, &content) }), via: None });
        assert!(decide(&actor, &content).acts.contains(&Act::Reply { message: MessageId(0), accept: false }));
    }

    #[test]
    fn a_ready_commission_uses_a_safe_workshop_then_returns_to_the_unsafe_meeting() {
        let mut content = pack();
        content.tuning.obligation_base = 2000;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        content.items.push(ItemKindDef { id: ItemKindId(1), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25 });
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![(ItemKindId(0), 4)], base_success: Permille::ONE });
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: NamedSkill { id: SkillId(1), name: "smithing".into() }, proficiency: Permille::ONE });
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: NamedItemKind { id: ItemKindId(1), name: "blade".into() }, qty: 1, plus: 0, durability: 100 });
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "ore".into() }, qty: 4, plus: 0, durability: 0 });
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        let smith = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: NamedPlayer { id: PlayerId(1), name: "client".into() }, recipient: smith.clone(), proposal: Proposal::Commission { item: ItemId(3), plus: 1, materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, payment: Bundle { goods: vec![] }, at: actor.me.location.id, window: window(&actor, &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith.clone(), duty: ObligationDuty::Upgrade { item: ItemId(3), plus: 1 }, state: ObligationState::Pending }, ObligationStatus { player: smith, duty: ObligationDuty::Return { item: ItemId(3) }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        actor.mind = review(&actor, &content);
        let mut before_handover = actor.clone();
        before_handover.me.inventory.remove(0);
        before_handover.me.location = NamedLocation { id: LocationId(0), name: "place-0".into() };
        before_handover.here.location = before_handover.me.location.clone();
        before_handover.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(1), name: "place-1".into() }, minutes: 20 }];
        assert_eq!(decide(&before_handover, &content).action, Action::Travel { to: LocationId(1) });
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.location = NamedLocation { id: LocationId(0), name: "place-0".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(1), name: "place-1".into() }, minutes: 20 }];
        assert_eq!(decide(&actor, &content).action, Action::Upgrade { item: ItemId(3), plus: 1, commission: Some(CommitmentId(0)) });
        actor.commitments[0].obligations[0].state = ObligationState::Kept;
        actor.me.inventory[0].plus = 1;
        actor.me.inventory[1].qty = 0;
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
        actor.me.location = actor.commitments[0].location.clone().unwrap();
        actor.here.location = actor.me.location.clone();
        assert!(matches!(decide(&actor, &content).action, Action::Wait { .. }));
    }

    #[test]
    fn a_follower_leaves_to_perform_preferred_ready_commission_work_at_the_same_town() {
        let mut content = pack();
        content.tuning.obligation_base = 2000;
        content.tuning.method_margin = 1000;
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25 });
        content.upgrades.push(UpgradeDef { plus: 1, needs: vec![], base_success: Permille::ONE });
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: NamedSkill { id: SkillId(1), name: "smithing".into() }, proficiency: Permille::ONE });
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: NamedItemKind { id: ItemKindId(0), name: "blade".into() }, qty: 1, plus: 0, durability: 100 });
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: PlayerId(2), name: "leader".into() }, members: vec![], next_action: Some(Action::HangOut { slot: 0 }) });
        let smith = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: NamedPlayer { id: PlayerId(1), name: "client".into() }, recipient: smith.clone(), proposal: Proposal::Commission { item: ItemId(3), plus: 1, materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![] }, at: actor.me.location.id, window: window(&actor, &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Upgrade { item: ItemId(3), plus: 1 }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        actor.mind = review(&actor, &content);
        let working = decide(&actor, &content);
        assert!(working.acts.contains(&Act::LeaveParty));
        assert_eq!(working.action, Action::Upgrade { item: ItemId(3), plus: 1, commission: Some(CommitmentId(0)) });
        content.tuning.obligation_base = 0;
        let staying = decide(&actor, &content);
        assert!(!staying.acts.contains(&Act::LeaveParty));
        assert!(matches!(staying.action, Action::Wait { .. }));
    }

    #[test]
    fn commission_work_reserves_the_clients_higher_tier_materials_after_handover() {
        let mut content = pack();
        content.upgrades.push(UpgradeDef { plus: 2, needs: vec![(ItemKindId(0), 2)], base_success: Permille::ONE });
        let mut actor = view();
        let client = NamedPlayer { id: PlayerId(1), name: "client".into() };
        let smith = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: client, recipient: smith.clone(), proposal: Proposal::Commission { item: ItemId(0), plus: 2, materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 2 }] }, payment: Bundle { goods: vec![] }, at: actor.me.location.id, window: window(&actor, &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Upgrade { item: ItemId(0), plus: 2 }, state: ObligationState::Pending }], offered_items: vec![], window: None, location: Some(actor.me.location.clone()) });
        assert_eq!(reserved_material(&actor, &content, ItemKindId(0)), 2);
    }

    #[test]
    fn accepting_one_party_invitation_defers_travel_and_declines_the_other() {
        let content = pack();
        let mut actor = view();
        for id in 0..2 { actor.inbox.push(InboxMessage { id: MessageId(id), from: NamedPlayer { id: PlayerId(id + 1), name: "leader".into() }, time: SimTime::ZERO, content: MessageContent::Proposal(Proposal::PartyInvite), via: None }); }
        let turn = finish_turn(&Deliberation::new(&actor, &content), &content, vec![], Action::Travel { to: LocationId(1) });
        assert_eq!(turn.acts.iter().filter(|act| matches!(act, Act::Reply { accept: true, .. })).count(), 1);
        assert!(matches!(turn.action, Action::Wait { .. }));
    }

    #[test]
    fn a_locally_visible_party_member_is_not_an_available_invitation_target() {
        let mut actor = view();
        actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(1), name: "grouped".into() }, level: 1, weapon: None, party: Some(PartyId(1)), raid: None, missing_parts: Vec::new() });
        assert!(!party_invite_available(&actor, PlayerId(1)));
    }

    #[test]
    fn an_applied_proposal_is_not_repeated_on_a_same_time_reply_wake() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("friend-to-accompany".into()), argument: Some("meet".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }];
        let mut actor = view();
        let partner = NamedPlayer { id: PlayerId(1), name: "partner".into() };
        actor.relationships.push(RelationshipStatus { player: partner.clone(), trust: 100, affinity: 100, respect: 0, familiarity: Permille::ONE, friend: true, memories: vec![] });
        actor.mind = review(&actor, &content);
        let initial = actor.mind.intention.as_ref().unwrap().started;
        let Act::Propose { proposal, .. } = &decide(&actor, &content).acts.iter().find(|act| matches!(act, Act::Propose { .. })).unwrap().clone() else { unreachable!() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(3), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: partner, proposal: proposal.clone(), state: CommitmentState::Proposed, obligations: vec![], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, initial);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { .. })));
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps[usize::from(actor.mind.intention.as_ref().unwrap().step)], BoundStep::Attend { commitment: CommitmentId(3) }));
    }

    #[test]
    fn a_refused_party_purpose_fails_the_plan_and_waits_for_its_existing_window() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }];
        let mut actor = view();
        let partner = NamedPlayer { id: PlayerId(1), name: "partner".into() };
        actor.here.players.push(PerceivedPlayer { player: partner.clone(), level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        let deadline = window(&actor, &content);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(3), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: partner, proposal: Proposal::PartyInvite, state: CommitmentState::Refused, obligations: vec![], offered_items: vec![], window: Some(deadline.clone()), location: Some(actor.me.location.clone()) });
        let (mind, cause) = review_with_cause(&actor, &content);
        assert_eq!(cause, ReviewCause::Failure);
        assert_eq!(mind.goals[0].failures, 1);
        assert!(mind.intention.is_none());
        assert!(!can_propose(&actor, &content, PlayerId(1), &Proposal::PartyInvite));
        assert!(can_propose(&actor, &content, PlayerId(2), &Proposal::PartyInvite));
        assert!(can_propose(&actor, &content, PlayerId(1), &Proposal::Friend));
        actor.time.minute_of_day += u32::from(content.tuning.max_episode_minutes);
        assert_eq!(now(&actor), deadline.end);
        assert!(can_propose(&actor, &content, PlayerId(1), &Proposal::PartyInvite));
        actor.mind = mind;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(1), proposal: Proposal::PartyInvite, .. })));
    }

    #[test]
    fn retained_plan_results_share_the_eight_proposal_slots_until_the_plan_ends() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let intention = actor.mind.intention.as_mut().unwrap();
        intention.steps = vec![BoundStep::Attend { commitment: CommitmentId(7) }, BoundStep::Action(Action::Wait { minutes: 60 }), BoundStep::Attend { commitment: CommitmentId(7) }];
        intention.step = 1;
        for id in 0..8 {
            actor.commitments.push(CommitmentStatus { id: CommitmentId(id), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: NamedPlayer { id: PlayerId(id + 100), name: format!("partner-{id}") }, proposal: Proposal::Friend,
                state: match id % 3 { 0 => CommitmentState::Proposed, 1 => CommitmentState::Accepted, _ => CommitmentState::Active }, obligations: vec![], offered_items: vec![], window: None, location: Some(actor.me.location.clone()) });
        }
        for terminal in [CommitmentState::Kept, CommitmentState::Broken, CommitmentState::Withdrawn, CommitmentState::Refused, CommitmentState::Expired] {
            actor.commitments[7].state = terminal;
            assert!(!can_propose(&actor, &content, PlayerId(1), &Proposal::Friend));
            let mut ended = actor.clone();
            ended.mind.intention = None;
            assert!(can_propose(&ended, &content, PlayerId(1), &Proposal::Friend));

            let mut one_slot = actor.clone();
            one_slot.commitments.remove(0);
            assert!(can_propose(&one_slot, &content, PlayerId(1), &Proposal::Friend));
            let selected = Act::Propose { to: PlayerId(2), proposal: Proposal::Friend, via: None };
            let offer = Act::Propose { to: PlayerId(1), proposal: Proposal::Friend, via: None };
            assert!(!offer_respects_resources(&Deliberation::new(&one_slot, &content), &content, &offer, &[selected]));
        }
    }

    #[test]
    fn an_unanswered_party_invitation_prevents_travel_and_ignores_other_completed_deals() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs.push(VerbDef { id: VerbId(2), name: "propose".into(), kind: VerbKind::Act, resolver: "propose".into(), describe: "Invite".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.insert(0, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None });
        content.methods[0].steps.insert(1, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None });
        let mut actor = view();
        let partner = NamedPlayer { id: PlayerId(1), name: "partner".into() };
        actor.here.players.push(PerceivedPlayer { player: partner.clone(), level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        for (id, proposal, state) in [(0, Proposal::Friend, CommitmentState::Kept), (1, Proposal::PartyInvite, CommitmentState::Proposed)] {
            actor.commitments.push(CommitmentStatus { id: CommitmentId(id), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: partner.clone(), proposal, state, obligations: vec![], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        }
        actor.time.minute_of_day += 60;
        actor.last_outcome = Some(ActionOutcome { action: Action::Wait { minutes: 60 }, minutes: 60, encounters_won: 0, xp: 0, damage_taken: 0, potions_used: 0, col: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps[usize::from(actor.mind.intention.as_ref().unwrap().step)], BoundStep::Attend { commitment: CommitmentId(1) }));
        assert!(matches!(decide(&actor, &content).action, Action::Wait { .. }));
    }

    #[test]
    fn armor_preparation_buys_and_equips_an_improvement_without_repeating_or_spending_promised_cash() {
        let mut content = pack();
        content.population.potion = ItemKindId(2);
        for (id, kind, defense, price) in [(0, ItemKind::Armor, 6, 150), (1, ItemKind::Armor, 12, 700), (2, ItemKind::Consumable, 0, 50)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("item-{id}"), kind, rarity: a2_content::ItemRarity::Common, attack: 0, defense, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: price, sell_price: 0 });
        }
        content.curves.push(CurveDef { id: CurveId(content.curves.len() as u16), name: "armor-value".into(), curve: Curve::new(&[(0, 0), (6, 1000), (20, 1000)]).unwrap() });
        let curve = content.curves.last().unwrap().id;
        content.considerations.push(ConsiderationDef { id: ConsiderationId(2), name: "armor-benefit".into(), input: "armor-defense-gain".into(), argument: None, curve, weight: 2000 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "buy".into(), kind: VerbKind::Act, resolver: "buy".into(), describe: "Buy".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods.push(MethodDef { id: MethodId(1), name: "buy-armor".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("known-armor-vendor-location".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: Some("armor".into()), until: None }] });
        content.goals[0].methods.push(MethodId(1));
        let mut actor = view();
        actor.me.col = 150;
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "supplier".into() }, stock: vec![VendorStock { kind: NamedItemKind { id: ItemKindId(0), name: "coat".into() }, buy_price: 150, sell_price: 0 }, VendorStock { kind: NamedItemKind { id: ItemKindId(1), name: "better coat".into() }, buy_price: 700, sell_price: 0 }], buyback: vec![], services: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(1));
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.me.fatigue = 1000;
        actor.here.inn.as_mut().unwrap().fee = 10;
        let recovery = decide(&actor, &content);
        assert_eq!(recovery.action, Action::Rest { hours: 6 });
        assert!(!recovery.acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        actor.me.fatigue = 0;
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: NamedItemKind { id: ItemKindId(0), name: "coat".into() }, qty: 1, plus: 0, durability: 0 });
        actor.me.col = 0;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(0));
        actor.me.inventory.clear();
        actor.me.col = 150;
        let customer = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: customer.clone(), recipient: NamedPlayer { id: PlayerId(1), name: "smith".into() }, proposal: Proposal::Pay { amount: 20, at: actor.me.location.id, window: window(&actor, &content) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: customer, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 20 }] } }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(0));
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Buy { .. })));
    }

    #[test]
    fn an_armor_supplier_requires_a_confident_price_and_a_known_affordable_route() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "coat".into(), kind: ItemKind::Armor, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 6, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 150, sell_price: 0 });
        content.facts.push(FactKindDef { id: FactKindId(3), name: "vendor-price".into(), args: vec![], value: FactType::Col, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        let mut actor = view();
        actor.me.col = 150;
        assert_eq!(location_selector(&Deliberation::new(&actor, &content), &content, "known-armor-vendor-location"), None);
        let mut price = zone_belief(2, 150);
        price.fact = FactRef { kind: FactKindId(3), a: 2, b: 0 };
        actor.beliefs.push(price);
        assert_eq!(location_selector(&Deliberation::new(&actor, &content), &content, "known-armor-vendor-location"), Some(LocationId(2)));
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "armor-defense-gain", None), 6);
        actor.beliefs.last_mut().unwrap().confidence = Permille::new(499);
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "armor-upgrade-available", None), 0);
        actor.beliefs.last_mut().unwrap().confidence = Permille::ONE;
        actor.me.col = 149;
        assert_eq!(input(&Deliberation::new(&actor, &content), &content, "armor-upgrade-available", None), 0);
        actor.me.col = 150;
        actor.here.routes.retain(|route| route.to.id != LocationId(2));
        assert_eq!(location_selector(&Deliberation::new(&actor, &content), &content, "known-armor-vendor-location"), None);
    }

    #[test]
    fn a_stronger_owned_quest_weapon_replaces_the_starting_weapon_by_effective_attack() {
        let mut content = pack();
        for (id, attack, per_plus) in [(0, 20, 4), (1, 32, 5)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("blade-{id}"), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack, defense: 0, per_plus, max_plus: 8, durability: 120, heal: 0, buy_price: 0, sell_price: 0 });
        }
        let mut actor = view();
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: NamedItemKind { id: ItemKindId(0), name: "starting blade".into() }, plus: 0, durability: 100 });
        for item in [4, 3] {
            actor.me.inventory.push(InventoryEntry { item: Some(ItemId(item)), kind: NamedItemKind { id: ItemKindId(1), name: "quest blade".into() }, qty: 1, plus: 0, durability: 120 });
        }
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
        actor.me.weapon.as_mut().unwrap().plus = 4;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Equip { .. })));
        actor.me.weapon.as_mut().unwrap().durability = 0;
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
    }

    #[test]
    fn owned_armor_uses_base_defense_and_does_not_delay_broken_weapon_repairs() {
        let mut content = pack();
        for (id, kind, defense) in [(0, ItemKind::Weapon, 0), (1, ItemKind::Armor, 6), (2, ItemKind::Armor, 12)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: format!("item-{id}"), kind, rarity: a2_content::ItemRarity::Common, attack: 20, defense, per_plus: 1, max_plus: 1, durability: 0, heal: 0, buy_price: 0, sell_price: 0 });
        }
        let mut actor = view();
        actor.me.skills.push(SkillStatus { slot: 1, skill: NamedSkill { id: SkillId(1), name: "smithing".into() }, proficiency: Permille::ONE });
        actor.me.weapon = Some(EquipmentStatus { item: ItemId(0), kind: NamedItemKind { id: ItemKindId(0), name: "blade".into() }, plus: 0, durability: 0 });
        for (item, kind, plus) in [(5, 1, 1), (4, 2, 0), (3, 2, 0)] {
            actor.me.inventory.push(InventoryEntry { item: Some(ItemId(item)), kind: NamedItemKind { id: ItemKindId(kind), name: "coat".into() }, qty: 1, plus, durability: 0 });
        }
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Equip { item: ItemId(3) }));
        assert_eq!(turn.action, Action::Repair { item: ItemId(0) });
    }

    #[test]
    fn a_weaponless_agent_buys_a_visible_replacement_then_equips_it() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25 });
        content.population.potion = ItemKindId(1);
        content.items.push(ItemKindDef { id: ItemKindId(1), name: "potion".into(), kind: ItemKind::Consumable, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 100, buy_price: 20, sell_price: 5 });
        let mut actor = view();
        actor.me.col = 100;
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "supplier".into() }, stock: vec![VendorStock { kind: NamedItemKind { id: ItemKindId(0), name: "blade".into() }, buy_price: 100, sell_price: 25 }], buyback: vec![], services: vec![] });
        let purchase = decide(&actor, &content);
        assert!(purchase.acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        assert!(matches!(purchase.action, Action::Wait { .. }));
        actor.me.inventory.push(InventoryEntry { item: Some(ItemId(3)), kind: NamedItemKind { id: ItemKindId(0), name: "blade".into() }, qty: 1, plus: 0, durability: 100 });
        actor.me.col = 0;
        assert!(decide(&actor, &content).acts.contains(&Act::Equip { item: ItemId(3) }));
    }

    #[test]
    fn an_unknown_information_supplier_is_not_asked_to_sell_an_unadvertised_fact() {
        let mut content = pack();
        content.goals[0].name = "discover".into();
        content.goals[0].complete = "ongoing".into();
        content.facts[1].price = 30;
        content.verbs[1].name = "propose".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("fact-buyers".into()), argument: Some("exchange".into()), until: None }];
        let mut actor = view();
        actor.beliefs.clear();
        actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(1), name: "stranger".into() }, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());
        let supplier = NamedPlayer { id: PlayerId(2), name: "supplier".into() };
        actor.here.players.push(PerceivedPlayer { player: supplier.clone(), level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        let mut stale = zone_belief(1, 4);
        stale.confidence = Permille::new(100);
        stale.source = BeliefSource::Told { source: supplier };
        actor.beliefs.push(stale);
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(2), proposal: Proposal::Exchange { .. }, .. })));
    }

    #[test]
    fn a_tavern_plan_waits_until_attendance_fits_the_authored_verb_without_losing_its_intention() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "hang-out".into();
        content.verbs[1].min_minutes = 1;
        content.verbs[1].max_minutes = 240;
        content.locations[0].tavern_sessions = vec![(420, 780), (900, 960)];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.time.day = 2;
        actor.time.minute_of_day = 460;
        actor.me.policy = policy(&actor, &content);
        let original_policy = actor.me.policy.clone();
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        let waiting = decide(&actor, &content);
        assert_eq!(waiting.action, Action::Wait { minutes: 80 });
        assert!(!waiting.acts.iter().any(|act| matches!(act, Act::SetPolicy { .. })));
        actor.time.minute_of_day = 540;
        actor.last_outcome = Some(ActionOutcome { action: waiting.action, minutes: 80, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(actor.mind.goals[0].failures, 0);
        assert_eq!(actor.me.policy, original_policy);
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 0 });
        actor.mind.intention = None;
        actor.time.minute_of_day = 460;
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 80 });
        actor.time.minute_of_day = 540;
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 0 });
        content.verbs[1].min_minutes = 30;
        actor.time.minute_of_day = 760;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 140 });
        actor.time.minute_of_day = 900;
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 1 });
    }

    #[test]
    fn a_tavern_plan_rebinds_a_session_that_elapsed_during_a_reply_wake() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "hang-out".into();
        content.verbs[1].min_minutes = 1;
        content.verbs[1].max_minutes = 240;
        content.locations[0].tavern_sessions = vec![(600, 660), (720, 780)];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.time.day = 1;
        actor.time.minute_of_day = 650;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 0 });
        actor.time.minute_of_day = 700;
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 20 });
        actor.time.minute_of_day = 720;
        assert_eq!(decide(&actor, &content).action, Action::HangOut { slot: 1 });
        actor.time.minute_of_day = 800;
        assert!(matches!(decide(&actor, &content).action, Action::Wait { .. }));
    }

    #[test]
    fn an_evicted_refusal_pauses_contact_until_the_authored_episode_horizon() {
        let content = pack();
        let mut actor = view();
        let partner = NamedPlayer { id: PlayerId(1), name: "partner".into() };
        let response = now(&actor);
        actor.relationships.push(RelationshipStatus { player: partner.clone(), trust: 0, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![MemoryStatus { kind: "refused-my-proposal".into(), event: EventId(0), time: response, weight: 10, text: "declined".into() }] });
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: partner, proposal: Proposal::PartyInvite, state: CommitmentState::Refused, obligations: vec![], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        assert!(can_propose(&actor, &content, PlayerId(1), &Proposal::Friend));
        actor.commitments.clear();
        assert!(!can_propose(&actor, &content, PlayerId(1), &Proposal::Friend));
        assert!(can_propose(&actor, &content, PlayerId(2), &Proposal::PartyInvite));
        actor.time.minute_of_day += u32::from(content.tuning.max_episode_minutes);
        assert!(can_propose(&actor, &content, PlayerId(1), &Proposal::PartyInvite));
    }

    #[test]
    fn an_invitation_method_can_select_another_partner_after_a_refusal() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("party-candidates".into()), argument: Some("party-invite".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: None, argument: None, until: None }];
        let mut actor = view();
        for id in 1..3 { actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(id), name: "partner".into() }, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() }); }
        actor.mind = review(&actor, &content);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: actor.here.players[0].player.clone(), proposal: Proposal::PartyInvite, state: CommitmentState::Refused, obligations: vec![], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(2), proposal: Proposal::PartyInvite, .. })));
        assert!(!turn.acts.iter().any(|act| matches!(act, Act::Propose { to: PlayerId(1), .. })));
    }

    #[test]
    fn souring_from_refusals_changes_party_partner_until_own_relationship_recovers() {
        let mut content=pack();content.goals[0].complete="ongoing".into();content.verbs[1].name="propose".into();
        content.methods[0].steps=vec![StepDef {operator:StepOperator::Verb(VerbId(1)),selector:Some("party-candidates".into()),argument:Some("party-invite".into()),until:None},StepDef {operator:StepOperator::Attend,selector:None,argument:None,until:None}];
        let mut actor=view();for id in 1..3 {actor.here.players.push(PerceivedPlayer {player:NamedPlayer {id:PlayerId(id),name:format!("partner-{id}")},level:3,weapon:None,party:None,raid:None, missing_parts: Vec::new() });}
        let response=now(&actor);actor.time.minute_of_day+=u32::from(content.tuning.max_episode_minutes);
        actor.relationships.push(RelationshipStatus {player:actor.here.players[0].player.clone(),trust:0,affinity:-20,respect:0,familiarity:Permille::new(100),friend:false,memories:vec![MemoryStatus {kind:"refused-my-proposal".into(),event:EventId(0),time:response,weight:10,text:"declined".into()}]});
        actor.mind=review(&actor,&content);let turn=decide(&actor,&content);
        assert!(turn.acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(2),proposal:Proposal::PartyInvite,..})));assert!(!turn.acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::PartyInvite,..})));
        assert!(can_propose(&actor,&content,PlayerId(1),&Proposal::Friend));
        actor.relationships[0].affinity=0;actor.mind.intention=None;actor.mind=review(&actor,&content);
        assert!(decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::PartyInvite,..})));
        actor.relationships[0].affinity = -20;actor.relationships[0].trust=20;actor.mind.intention=None;actor.mind=review(&actor,&content);
        assert!(decide(&actor,&content).acts.iter().any(|act|matches!(act,Act::Propose {to:PlayerId(1),proposal:Proposal::PartyInvite,..})));
    }

    #[test]
    fn waiting_for_a_future_tavern_session_respects_the_episode_limit() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "hang-out".into();
        content.locations[0].tavern_sessions = vec![(1200, 1320)];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.time.day = 1;
        actor.time.minute_of_day = 600;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: content.tuning.max_episode_minutes });
    }

    #[test]
    fn a_remembered_route_keeps_its_safe_waypoint_known_after_returning_home() {
        let mut content = pack();
        content.locations[2].safe = true;
        content.locations[2].kind = a2_content::LocationKind::Town;
        let mut actor = view();
        actor.here.routes.retain(|route| route.to.id == LocationId(1));
        actor.me.explored_locations.push(NamedLocation { id: LocationId(1), name: "place-1".into() });
        actor.beliefs.retain(|belief| belief.fact.a != 2);
        let mut remembered = zone_belief(1, 60);
        remembered.fact = FactRef { kind: FactKindId(2), a: 1, b: 2 };
        actor.beliefs.push(remembered);
        assert_eq!(frontier(&Deliberation::new(&actor, &content), &content), Some(LocationId(2)));
        assert_eq!(travel_minutes(&actor, &content, LocationId(2)), Some(80));
    }

    #[test]
    fn a_follower_keeps_its_party_for_the_advertised_safe_recovery_route() {
        let content = pack();
        let mut actor = view();
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        actor.me.fatigue = 900;
        actor.me.party = Some(PartyStatus { id: PartyId(0), suspended: false, leader: NamedPlayer { id: PlayerId(1), name: "leader".into() }, members: vec![], next_action: Some(Action::Travel { to: LocationId(0) }) });
        assert!(!decide(&actor, &content).acts.contains(&Act::LeaveParty));
        actor.me.party.as_mut().unwrap().next_action = Some(Action::Hunt { hours: 1 });
        assert!(decide(&actor, &content).acts.contains(&Act::LeaveParty));
    }

    #[test]
    fn a_training_repeat_replans_when_its_bound_source_no_longer_gives_xp() {
        let mut content = pack();
        content.tuning.xp_danger = vec![(-3, 0), (-2, 50), (-1, 120), (0, 200), (1, 300), (2, 450), (3, 650)];
        content.methods[0].steps[1].until = Some("level-at-least".into());
        let mut actor = view();
        actor.mind = review(&actor, &content);
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(2), name: "place-2".into() }, minutes: 30 }];
        actor.beliefs = vec![zone_belief(1, 1), zone_belief(2, 5)];
        actor.me.level = 4;
        actor.mind.goals[0].target = 8;
        let intention = actor.mind.intention.as_mut().unwrap();
        intention.step = 1;
        intention.assumptions.clear();
        intention.steps = vec![BoundStep::Action(Action::Travel { to: LocationId(1) }), BoundStep::Repeat { action: Action::Hunt { hours: 1 }, until: "level-at-least".into(), goal: actor.mind.goals[0].kind.clone(), target: 8 }];
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
    }

    #[test]
    fn a_friend_invitation_does_not_substitute_an_unrelated_stranger() {
        let mut content = pack();
        content.goals[0].complete = "ongoing".into();
        content.verbs[1].name = "propose".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: Some("friend-to-accompany".into()), argument: Some("party-invite".into()), until: None }];
        let mut actor = view();
        actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(1), name: "stranger".into() }, level: 3, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());
        content.methods[0].steps[0].selector = Some("party-candidates".into());
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_some());
    }

    #[test]
    fn commissions_cannot_pledge_the_same_unique_weapon_to_different_smiths() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "ore".into(), kind: ItemKind::Material, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: 20, sell_price: 5 });
        let mut actor = view();
        actor.me.inventory.push(InventoryEntry { item: None, kind: NamedItemKind { id: ItemKindId(0), name: "ore".into() }, qty: 12, plus: 0, durability: 0 });
        let proposal = Proposal::Commission { item: ItemId(0), plus: 1, materials: Bundle { goods: vec![Good::Items { kind: ItemKindId(0), qty: 4 }] }, payment: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location.id, window: window(&actor, &content) };
        let planned = Act::Propose { to: PlayerId(1), proposal: proposal.clone(), via: None };
        let duplicate = Act::Propose { to: PlayerId(2), proposal: proposal.clone(), via: Some(StoryletId(0)) };
        assert!(!offer_respects_resources(&Deliberation::new(&actor, &content), &content, &duplicate, &[planned]));
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: NamedPlayer { id: PlayerId(1), name: "smith".into() }, proposal: proposal.clone(), state: CommitmentState::Proposed, obligations: vec![], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        assert!(!can_propose(&actor, &content, PlayerId(2), &proposal));
    }

    #[test]
    fn evidence_covers_the_selected_risk_input_but_excludes_unused_and_recovery_facts() {
        let mut content = pack();
        content.considerations.push(ConsiderationDef { id: ConsiderationId(2), name: "selected-risk".into(), input: "believed-zone-danger-minus-risk-tolerance".into(), argument: None, curve: CurveId(1), weight: 1000 });
        content.methods[0].considerations.push(WeightedConsideration { consideration: ConsiderationId(2), gate: true });
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let (turn, evidence) = decide_with_evidence(&actor, &content);
        assert_eq!(turn, decide(&actor, &content));
        assert_eq!(evidence, vec![DecisionBeliefUse { decision_maker: actor.me.id, fact: FactRef { kind: FactKindId(1), a: 1, b: 0 }, value: 4 }]);
        content.methods[0].considerations.clear();
        assert!(decide_with_evidence(&actor, &content).1.is_empty());
        content.methods[0].considerations.push(WeightedConsideration { consideration: ConsiderationId(2), gate: true });
        actor.me.hp = 1;
        assert!(decide_with_evidence(&actor, &content).1.is_empty());
    }

    #[test]
    fn route_evidence_records_only_the_used_first_hop_and_not_a_matching_public_quote() {
        let content = pack();
        let mut actor = view();
        actor.mind = review(&actor, &content);
        for (a, b, minutes) in [(0, 1, 5), (1, 2, 10)] {
            let mut route = zone_belief(a, minutes);
            route.fact = FactRef { kind: FactKindId(2), a, b };
            actor.beliefs.push(route);
        }
        let (turn, evidence) = decide_with_evidence(&actor, &content);
        assert_eq!(turn.action, Action::Travel { to: LocationId(1) });
        assert_eq!(evidence, vec![DecisionBeliefUse { decision_maker: actor.me.id, fact: FactRef { kind: FactKindId(2), a: 0, b: 1 }, value: 5 }]);
        actor.beliefs.iter_mut().find(|belief| belief.fact == evidence[0].fact).unwrap().value = 20;
        assert!(decide_with_evidence(&actor, &content).1.is_empty());
    }

    #[test]
    fn boss_pattern_evidence_is_left_to_the_actual_phase_resolver() {
        let mut content = pack();
        content.verbs[1].name = "fight-boss".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.mind = review(&actor, &content);
        let (turn, evidence) = decide_with_evidence(&actor, &content);
        assert_eq!(turn.action, Action::FightBoss);
        assert!(evidence.is_empty());
    }

    #[test]
    fn routine_purchases_protect_accepted_cash_but_urgent_inn_recovery_can_use_it() {
        let mut content = pack();
        content.population.potion = ItemKindId(1);
        for (id, name, kind, price) in [(0, "page", ItemKind::Page, 100), (1, "potion", ItemKind::Consumable, 20)] {
            content.items.push(ItemKindDef { id: ItemKindId(id), name: name.into(), kind, rarity: a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 0, buy_price: price, sell_price: 0 });
        }
        content.verbs[1].name = "buy".into();
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: Some("page".into()), until: None }];
        let mut actor = view();
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "supplier".into() }, stock: vec![VendorStock { kind: NamedItemKind { id: ItemKindId(0), name: "page".into() }, buy_price: 100, sell_price: 0 }], buyback: vec![], services: vec![] });
        let customer = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: customer.clone(), recipient: NamedPlayer { id: PlayerId(1), name: "seller".into() }, proposal: Proposal::Pay { amount: 20, at: actor.me.location.id, window: window(&actor, &content) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: customer, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 20 }] } }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        actor.mind = review(&actor, &content);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        actor.commitments[0].state = CommitmentState::Proposed;
        actor.mind = review(&actor, &content);
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.commitments[0].state = CommitmentState::Accepted;
        actor.commitments[0].obligations[0].state = ObligationState::Kept;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.commitments[0].obligations[0].state = ObligationState::Pending;
        actor.here.vendors[0].stock[0].buy_price = 70;
        actor.here.vendors[0].stock.push(VendorStock { kind: NamedItemKind { id: ItemKindId(1), name: "potion".into() }, buy_price: 20, sell_price: 0 });
        let limited = decide(&actor, &content);
        assert!(limited.acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(1), qty: 1 }));
        assert!(!limited.acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.here.vendors[0].stock[1].buy_price = 10;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        let offer = Act::Propose { to: PlayerId(1), proposal: Proposal::Exchange { give: Bundle { goods: vec![Good::Col { amount: 70 }] }, want: Bundle { goods: vec![] }, at: actor.me.location.id, window: window(&actor, &content) }, via: None };
        assert!(!offer_respects_resources(&Deliberation::new(&actor, &content), &content, &offer, &[Act::Buy { vendor: VendorId(0), item: ItemKindId(1), qty: 2 }]));
        actor.me.hp = 1;
        actor.here.vendors[0].stock.pop();
        actor.here.inn.as_mut().unwrap().fee = 100;
        assert_eq!(decide(&actor, &content).action, Action::Rest { hours: 6 });
    }

    #[test]
    fn a_pending_commission_return_preserves_payment_before_replacement_shopping() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25 });
        content.population.potion = ItemKindId(1);
        content.items.push(ItemKindDef { id: ItemKindId(1), name: "potion".into(), kind: ItemKind::Consumable, rarity:a2_content::ItemRarity::Common, attack: 0, defense: 0, per_plus: 0, max_plus: 0, durability: 0, heal: 100, buy_price: 20, sell_price: 5 });
        let mut actor = view();
        actor.me.col = 100;
        actor.here.vendors.push(VendorStatus { vendor: NamedVendor { id: VendorId(0), name: "supplier".into() }, stock: vec![VendorStock { kind: NamedItemKind { id: ItemKindId(0), name: "blade".into() }, buy_price: 100, sell_price: 25 }], buyback: vec![], services: vec![] });
        let customer = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        let smith = NamedPlayer { id: PlayerId(1), name: "smith".into() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: customer.clone(), recipient: smith.clone(), proposal: Proposal::Commission { item: ItemId(0), plus: 1, materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![Good::Col { amount: 20 }] }, at: actor.me.location.id, window: window(&actor, &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Return { item: ItemId(0) }, state: ObligationState::Pending }, ObligationStatus { player: customer, duty: ObligationDuty::Give { goods: Bundle { goods: vec![Good::Col { amount: 20 }] } }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        let waiting = decide(&actor, &content);
        assert!(!waiting.acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        assert_eq!(waiting.action, Action::Wait { minutes: 360 });
        actor.commitments[0].obligations[0].state = ObligationState::Cancelled;
        actor.here.vendors[0].stock[0].buy_price = 80;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
        actor.here.vendors[0].stock[0].buy_price = 100;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Buy { .. })));
        actor.commitments[0].state = CommitmentState::Broken;
        assert!(decide(&actor, &content).acts.contains(&Act::Buy { vendor: VendorId(0), item: ItemKindId(0), qty: 1 }));
    }

    #[test]
    fn a_weapon_return_pending_from_a_smith_prevents_unarmed_dangerous_work() {
        let mut content = pack();
        content.items.push(ItemKindDef { id: ItemKindId(0), name: "blade".into(), kind: ItemKind::Weapon, rarity:a2_content::ItemRarity::Common, attack: 20, defense: 0, per_plus: 4, max_plus: 6, durability: 100, heal: 0, buy_price: 100, sell_price: 25 });
        let mut actor = view();
        actor.me.col = 0;
        actor.mind = review(&actor, &content);
        let smith = NamedPlayer { id: PlayerId(1), name: "smith".into() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: smith.clone(), proposal: Proposal::Commission { item: ItemId(0), plus: 1, materials: Bundle { goods: vec![] }, payment: Bundle { goods: vec![] }, at: actor.me.location.id, window: window(&actor, &content) }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: smith, duty: ObligationDuty::Return { item: ItemId(0) }, state: ObligationState::Pending }], offered_items: vec![], window: Some(window(&actor, &content)), location: Some(actor.me.location.clone()) });
        assert!(matches!(decide(&actor, &content).action, Action::Wait { minutes: 360 }));
        actor.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(0) });
        actor.me.location = NamedLocation { id: LocationId(0), name: "place-0".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(1), name: "place-1".into() }, minutes: 20 }];
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 360 });
        actor.commitments[0].state = CommitmentState::Broken;
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });
    }

    #[test]
    fn every_formed_raid_member_can_plan_the_known_boss_without_another_signup() {
        let mut content = pack();
        content.goals[0].name = "clear-boss".into();
        content.goals[0].complete = "boss-defeated".into();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "fight-boss".into(), kind: VerbKind::Action, resolver: "fight-boss".into(), describe: "Fight".into(), min_minutes: 1, max_minutes: 180, fatigue_per_hour: 200, learns: vec![], chronicles: vec![] });
        content.considerations.push(ConsiderationDef { id: ConsiderationId(2), name: "formed-raid-member".into(), input: "formed-raid-member".into(), argument: None, curve: CurveId(0), weight: 0 });
        content.methods[0].name = "continue-formed-raid".into();
        content.methods[0].considerations = vec![WeightedConsideration { consideration: ConsiderationId(2), gate: true }];
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("own-raid-boss-room".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.level = 8;
        let leader = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: NamedBoss { id: BossId(0), name: "boss".into() }, leader: leader.clone(), members: (0..6).map(|id| NamedPlayer { id: PlayerId(id), name: format!("member-{id}") }).collect(), next_action: None });
        actor.mind = review(&actor, &content);
        let started = actor.mind.intention.as_ref().unwrap().started;
        let travel = decide(&actor, &content);
        assert_eq!(travel.action, Action::Travel { to: LocationId(2) });
        assert!(!travel.acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::RaidSignup { .. }, .. } | Act::AnnounceRaid { .. })));
        actor.time.minute_of_day += 30;
        actor.me.location = NamedLocation { id: LocationId(2), name: "boss-room".into() };
        actor.here.location = actor.me.location.clone();
        actor.last_outcome = Some(ActionOutcome { action: travel.action, minutes: 30, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::FightBoss);
        assert_eq!(actor.mind.intention.as_ref().unwrap().started, started);
        assert_eq!(action_minutes(&Deliberation::new(&actor, &content), &content, &Action::FightBoss), 180);
        let mut follower = view();
        follower.me.level = 8;
        follower.me.raid = actor.me.raid.clone();
        follower.me.raid.as_mut().unwrap().leader.id = PlayerId(1);
        follower.me.raid.as_mut().unwrap().next_action = Some(Action::Travel { to: LocationId(2) });
        follower.mind = actor.mind.clone();
        follower.mind.intention = None;
        follower.mind = review(&follower, &content);
        assert_eq!(follower.mind.intention.as_ref().unwrap().method.id, MethodId(0));
        let following = decide(&follower, &content);
        assert!(!following.acts.contains(&Act::LeaveParty));
        assert!(matches!(following.action, Action::Wait { .. }));
        let mut outside = follower.clone();
        outside.me.raid = None;
        outside.mind.intention = None;
        assert_eq!(input(&Deliberation::new(&outside, &content), &content, "formed-raid-member", None), 0);
        assert!(!trace(&outside, &content).methods[0].allowed);
        let mut unknown_route = follower.clone();
        unknown_route.here.routes.clear();
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        unknown_route.beliefs.push(known_room);
        unknown_route.mind.intention = None;
        assert!(!trace(&unknown_route, &content).methods[0].allowed);

        let mut stronger_content = content.clone();
        stronger_content.goals.push(GoalDef { id: GoalKindId(1), name: "upgrade-weapon".into(), complete: "ongoing".into(), abandon_after_failures: 3, abandon_if: vec![], methods: vec![MethodId(1)] });
        stronger_content.careers[0].goals.push((GoalKindId(1), 1500));
        stronger_content.methods.push(MethodDef { id: MethodId(1), name: "gather-materials".into(), goal: GoalKindId(1), min_minutes: 60, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("best-hunting-zone".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(1)), selector: None, argument: None, until: None }] });
        let mut stronger = follower;
        stronger.beliefs[0].value = 9;
        stronger.time.day = 1;
        stronger.mind = review(&stronger, &stronger_content);
        assert_eq!(stronger.mind.intention.as_ref().unwrap().method.id, MethodId(1));
        assert!(decide(&stronger, &stronger_content).acts.contains(&Act::LeaveParty));
        actor.me.hp = 1;
        assert_ne!(decide(&actor, &content).action, Action::FightBoss);
        actor.me.hp = actor.me.hp_max;
        actor.me.location = NamedLocation { id: LocationId(0), name: "town".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes.clear();
        actor.beliefs.clear();
        let mut unprepared = actor.clone();
        unprepared.mind.intention = None;
        assert!(!trace(&unprepared, &content).methods.iter().any(|candidate| candidate.allowed));
    }

    #[test]
    fn a_known_boss_room_requires_a_held_route_before_starting_the_raid_trip() {
        let mut content = pack();
        content.goals[0].name = "clear-boss".into();
        content.goals[0].complete = "boss-defeated".into();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        content.verbs.push(VerbDef { id: VerbId(2), name: "fight-boss".into(), kind: VerbKind::Action, resolver: "fight-boss".into(), describe: "Fight".into(), min_minutes: 1, max_minutes: 180, fatigue_per_hour: 200, learns: vec![], chronicles: vec![] });
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("own-raid-boss-room".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(2)), selector: None, argument: None, until: None }];
        let mut actor = view();
        actor.me.level = 8;
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: NamedBoss { id: BossId(0), name: "boss".into() }, leader: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, members: vec![], next_action: None });
        actor.mind = review(&actor, &content);
        actor.mind.intention = None;
        actor.here.routes.retain(|route| route.to.id == LocationId(1));
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        actor.beliefs.push(known_room);
        assert!(!trace(&actor, &content).methods[0].allowed);
        actor.mind = review(&actor, &content);
        assert!(actor.mind.intention.is_none());

        let mut remembered_route = zone_belief(1, 20);
        remembered_route.fact = FactRef { kind: FactKindId(2), a: 1, b: 2 };
        actor.beliefs.push(remembered_route);
        assert!(trace(&actor, &content).methods[0].allowed);
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(1) });

        actor.me.location = NamedLocation { id: LocationId(2), name: "boss-room".into() };
        actor.here.location = actor.me.location.clone();
        actor.here.routes.clear();
        actor.beliefs.clear();
        actor.mind.intention = None;
        assert!(trace(&actor, &content).methods[0].allowed);
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::FightBoss);

        let mut later = view();
        later.mind = actor.mind.clone();
        later.mind.intention = None;
        later.me.raid = actor.me.raid.clone();
        content.methods[0].steps[0].selector = Some("nearest-safe-town".into());
        later.me.location = NamedLocation { id: LocationId(1), name: "place-1".into() };
        later.here.location = later.me.location.clone();
        later.here.routes = vec![RouteStatus { to: NamedLocation { id: LocationId(0), name: "place-0".into() }, minutes: 20 }];
        content.methods[0].steps.insert(1, StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("own-raid-boss-room".into()), argument: None, until: None });
        later.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(0), a: 2, b: 0 }, ..zone_belief(2, 1) });
        assert!(trace(&later, &content).methods[0].allowed);
        later.mind = review(&later, &content);
        assert_eq!(decide(&later, &content).action, Action::Travel { to: LocationId(0) });
        assert!(matches!(later.mind.intention.as_ref().unwrap().steps[1], BoundStep::Pending { step: 1, .. }));
    }

    fn raid_planning_fixture() -> (Content, Observation) {
        let mut content = pack();
        content.tuning.raid_min_level = 8;
        content.goals[0].complete = "ongoing".into();
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        for (id, name) in [(3, "raid-meeting"), (4, "raid-organizer")] {
            content.facts.push(FactKindDef { id: FactKindId(id), name: name.into(), args: vec![], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        }
        for (id, name) in [(2, "announce-raid"), (3, "propose")] {
            content.verbs.push(VerbDef { id: VerbId(id), name: name.into(), kind: VerbKind::Act, resolver: name.into(), describe: name.into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        }
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(2)), selector: Some("raid-meeting".into()), argument: None, until: None }];
        content.methods[0].considerations = vec![WeightedConsideration { consideration: ConsiderationId(0), gate: false }];
        content.methods.push(MethodDef { id: MethodId(1), name: "join".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(3)), selector: Some("raid-meeting".into()), argument: Some("raid-sign-up".into()), until: None }, StepDef { operator: StepOperator::Attend, selector: Some("raid-meeting".into()), argument: None, until: None }] });
        content.goals[0].methods.push(MethodId(1));
        let mut actor = view();
        actor.me.level = 8;
        actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(1), name: "organizer".into() }, level: 8, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        for (kind, value) in [(3, 120), (4, 1)] {
            actor.beliefs.push(BeliefStatus { fact: FactRef { kind: FactKindId(kind), a: 0, b: 0 }, value, ..zone_belief(0, 0) });
        }
        (content, actor)
    }

    #[test]
    fn an_organizer_scouts_before_announcing_when_its_known_boss_route_is_incomplete() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.beliefs.retain(|belief| belief.fact.kind.0 < 3);
        actor.here.players.clear();
        actor.here.routes.retain(|route| route.to.id == LocationId(1));
        let mut known_room = zone_belief(2, 1);
        known_room.fact.kind = FactKindId(0);
        actor.beliefs.push(known_room);
        content.edges.push(EdgeDef { id: EdgeId(0), from: LocationId(1), to: LocationId(2), minutes: 20, hidden: false, encounter_rate: 0 });
        content.verbs.push(VerbDef { id: VerbId(4), name: "explore".into(), kind: VerbKind::Action, resolver: "explore".into(), describe: "Explore".into(), min_minutes: 30, max_minutes: 60, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods.push(MethodDef { id: MethodId(2), name: "scout-route".into(), goal: GoalKindId(0), min_minutes: 60, considerations: vec![], steps: vec![StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("frontier-target".into()), argument: None, until: None }, StepDef { operator: StepOperator::Verb(VerbId(4)), selector: None, argument: None, until: None }] });
        content.goals[0].methods.push(MethodId(2));
        assert!(!can_announce_raid(&Deliberation::new(&actor, &content), &content, BossId(0)));
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(2));
        let scouting = decide(&actor, &content);
        assert_eq!(scouting.action, Action::Travel { to: LocationId(1) });
        assert!(!scouting.acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));

        let mut remembered_route = zone_belief(1, 20);
        remembered_route.fact = FactRef { kind: FactKindId(2), a: 1, b: 2 };
        actor.beliefs.push(remembered_route);
        actor.time.minute_of_day += 60;
        assert!(can_announce_raid(&Deliberation::new(&actor, &content), &content, BossId(0)));
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(0));
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::AnnounceRaid { boss: BossId(0), .. })));
    }

    #[test]
    fn a_kept_signup_that_did_not_form_a_raid_fails_before_the_boss_trip() {
        for organizing in [true, false] {
            let (content, mut actor) = raid_planning_fixture();
            actor.mind = review(&actor, &content);
            let participant = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
            let organizer = if organizing { participant.clone() } else { actor.here.players[0].player.clone() };
            actor.commitments.push(CommitmentStatus { id: CommitmentId(7), proposer: organizer.clone(), recipient: organizer, proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Kept,
                obligations: vec![ObligationStatus { player: participant, duty: ObligationDuty::Attend, state: ObligationState::Kept }], offered_items: vec![], window: Some(Window { start: SimTime(60), end: SimTime(120) }), location: Some(actor.me.location.clone()) });
            let intention = actor.mind.intention.as_mut().unwrap();
            intention.steps = vec![BoundStep::Attend { commitment: CommitmentId(7) }, BoundStep::Action(Action::Travel { to: LocationId(2) }), BoundStep::Action(Action::FightBoss)];
            intention.step = 0;
            actor.time.minute_of_day += 120;
            actor.last_outcome = Some(ActionOutcome { action: Action::Wait { minutes: 120 }, minutes: 120, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
            let (mind, cause) = review_with_cause(&actor, &content);
            assert_eq!(cause, ReviewCause::Failure);
            assert_eq!(mind.goals[0].failures, 1);
            assert!(goal_reasons(&actor, &content, &actor.mind.goals[0]).iter().any(|reason| reason.reference == ReasonRef::Commitment(CommitmentId(7))));
            let mut replanned = actor.clone();
            replanned.mind = mind;
            assert!(!matches!(decide(&replanned, &content).action, Action::FightBoss | Action::Travel { to: LocationId(2) }));
            actor.mind.intention.as_mut().unwrap().step = 1;
            assert_eq!(review_with_cause(&actor, &content).1, ReviewCause::Failure);
            actor.mind.intention.as_mut().unwrap().step = 2;
            assert_eq!(review_with_cause(&actor, &content).1, ReviewCause::Failure);
            actor.mind.intention.as_mut().unwrap().step = 0;
            // Absentees can make the aggregate commitment Broken despite enough
            // actual attendees forming a raid. Own membership proves the purpose.
            actor.commitments[0].state = CommitmentState::Broken;
            actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: NamedBoss { id: BossId(0), name: "boss".into() }, leader: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, members: (0..6).map(|id| NamedPlayer { id: PlayerId(id), name: format!("member-{id}") }).collect(), next_action: None });
            let (formed, cause) = review_with_cause(&actor, &content);
            assert_ne!(cause, ReviewCause::Failure);
            assert_eq!(formed.goals[0].failures, 0);
            actor.mind = formed;
            assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });
        }
    }

    #[test]
    fn a_reachable_trusted_meeting_is_joined_instead_of_creating_a_competing_announcement() {
        let (content, mut actor) = raid_planning_fixture();
        actor.mind = review(&actor, &content);
        assert_eq!(actor.mind.intention.as_ref().unwrap().method.id, MethodId(1));
        let turn = decide(&actor, &content);
        assert!(turn.acts.contains(&Act::Propose { to: PlayerId(1), proposal: Proposal::RaidSignup { boss: BossId(0) }, via: None }));
        assert!(!turn.acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));
        let goal = actor.mind.goals[0].clone();
        actor.time.minute_of_day += 120;
        assert!(bind_step(&Deliberation::new(&actor, &content), &content, &goal, &content.methods[0].steps[0], 0).is_some());
        actor.time.minute_of_day -= 120;
        actor.relationships.push(RelationshipStatus { player: actor.here.players[0].player.clone(), trust: -1, affinity: 0, respect: 0, familiarity: Permille::ZERO, friend: false, memories: vec![] });
        assert!(bind_step(&Deliberation::new(&actor, &content), &content, &goal, &content.methods[0].steps[0], 0).is_some());
        actor.relationships[0].trust = 0;
        actor.here.players.clear();
        assert!(bind_step(&Deliberation::new(&actor, &content), &content, &goal, &content.methods[0].steps[0], 0).is_some());
        actor.here.players.push(PerceivedPlayer { player: actor.relationships[0].player.clone(), level: 8, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(3)).unwrap().fact.b = 1;
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(3)).unwrap().value = 10;
        assert!(bind_step(&Deliberation::new(&actor, &content), &content, &goal, &content.methods[0].steps[0], 0).is_some());
    }

    #[test]
    fn accepted_raid_membership_advances_the_shared_signup_and_reuses_an_organizers_live_window() {
        let (content, mut actor) = raid_planning_fixture();
        actor.mind = review(&actor, &content);
        let organizer = actor.here.players[0].player.clone();
        let participant = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        let deadline = Window { start: SimTime(120), end: SimTime(360) };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(4), proposer: organizer.clone(), recipient: organizer.clone(), proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: organizer.clone(), duty: ObligationDuty::Attend, state: ObligationState::Pending }, ObligationStatus { player: participant.clone(), duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(deadline.clone()), location: Some(actor.me.location.clone()) });
        let mut intention = actor.mind.intention.clone().unwrap();
        intention.steps = vec![BoundStep::Act(Act::Propose { to: organizer.id, proposal: Proposal::RaidSignup { boss: BossId(0) }, via: None }), BoundStep::Attend { commitment: CommitmentId(4) }];
        actor.mind.intention = Some(intention.clone());
        assert!(planned_episode_succeeded(&actor, &intention));
        assert!(!can_propose(&actor, &content, organizer.id, &Proposal::RaidSignup { boss: BossId(0) }));
        advance(&Deliberation::new(&actor, &content), &content, &mut intention);
        assert_eq!(intention.step, 1);
        actor.mind.intention = Some(intention);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Propose { proposal: Proposal::RaidSignup { .. }, .. })));
        actor.commitments[0].proposer = participant.clone();
        actor.commitments[0].recipient = participant;
        actor.commitments[0].obligations.remove(0);
        let goal = &actor.mind.goals[0];
        let rebound = bind_step(&Deliberation::new(&actor, &content), &content, goal, &content.methods[0].steps[0], 0).unwrap();
        assert!(matches!(&rebound[0], BoundStep::Act(Act::AnnounceRaid { window, .. }) if *window == deadline));
    }

    #[test]
    fn organizing_attendance_waits_for_its_exact_announcement_not_an_unrelated_invite() {
        let (mut content, mut actor) = raid_planning_fixture();
        actor.beliefs.retain(|belief| belief.fact.kind.0 < 3);
        actor.here.players.clear();
        content.verbs.push(VerbDef { id: VerbId(4), name: "fight-boss".into(), kind: VerbKind::Action, resolver: "fight-boss".into(), describe: "Fight".into(), min_minutes: 1, max_minutes: 180, fatigue_per_hour: 200, learns: vec![], chronicles: vec![] });
        content.methods[0].steps.extend([
            StepDef { operator: StepOperator::Attend, selector: Some("raid-meeting".into()), argument: None, until: None },
            StepDef { operator: StepOperator::Verb(VerbId(0)), selector: Some("boss-room".into()), argument: None, until: None },
            StepDef { operator: StepOperator::Verb(VerbId(4)), selector: None, argument: None, until: None },
        ]);
        actor.mind = review(&actor, &content);
        let BoundStep::Act(Act::AnnounceRaid { boss, at, window }) = &actor.mind.intention.as_ref().unwrap().steps[0] else { panic!("organizer announces before attending"); };
        let (boss, at, announced_window) = (*boss, *at, window.clone());
        let organizer = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(3), proposer: NamedPlayer { id: PlayerId(1), name: "party-leader".into() }, recipient: organizer.clone(), proposal: Proposal::PartyInvite, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: organizer.clone(), duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(Window { start: SimTime::ZERO, end: SimTime(180) }), location: Some(actor.me.location.clone()) });
        let without_announcement = actor.clone();
        actor.commitments.push(CommitmentStatus { id: CommitmentId(7), proposer: organizer.clone(), recipient: organizer.clone(), proposal: Proposal::RaidSignup { boss }, state: CommitmentState::Active,
            obligations: vec![ObligationStatus { player: organizer.clone(), duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(announced_window.clone()), location: Some(NamedLocation { id: at, name: actor.me.location.name.clone() }) });
        actor.time.minute_of_day += 120;
        actor.last_outcome = Some(ActionOutcome { action: Action::Wait { minutes: 120 }, minutes: 120, encounters_won: 0, damage_taken: 0, potions_used: 0, col: 0, xp: 0, loot: vec![], learned: vec![], events: vec![] });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 240 });
        assert!(matches!(actor.mind.intention.as_ref().unwrap().steps[1], BoundStep::Attend { commitment: CommitmentId(7) }));
        actor.time.minute_of_day += 120;
        actor.commitments[0].state = CommitmentState::Kept;
        actor.commitments[0].obligations[0].state = ObligationState::Kept;
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Wait { minutes: 120 });

        actor.time.minute_of_day += 480;
        actor.commitments[1].state = CommitmentState::Kept;
        actor.commitments[1].obligations[0].state = ObligationState::Kept;
        actor.me.raid = Some(RaidStatus { id: RaidId(0), boss: NamedBoss { id: boss, name: "boss".into() }, leader: organizer, members: (0..6).map(|id| NamedPlayer { id: PlayerId(id), name: format!("member-{id}") }).collect(), next_action: None });
        actor.mind = review(&actor, &content);
        assert_eq!(decide(&actor, &content).action, Action::Travel { to: LocationId(2) });

        let mut absent = without_announcement;
        let attend = &content.methods[0].steps[1];
        assert!(bind_step(&Deliberation::new(&absent, &content), &content, &absent.mind.goals[0], attend, 0).is_none());
        let generic = StepDef { selector: None, ..attend.clone() };
        assert!(matches!(bind_step(&Deliberation::new(&absent, &content), &content, &absent.mind.goals[0], &generic, 0).unwrap()[0], BoundStep::Attend { commitment: CommitmentId(3) }));
        absent.time.minute_of_day += 120;
        absent.last_outcome = actor.last_outcome.clone();
        absent.mind = review(&absent, &content);
        assert!(matches!(absent.mind.intention.as_ref().unwrap().steps[1], BoundStep::Pending { step: 1, .. }));
        assert!(!matches!(decide(&absent, &content).action, Action::Travel { to: LocationId(2) } | Action::FightBoss));
        absent.time.minute_of_day += 240;
        absent.commitments[0].state = CommitmentState::Kept;
        absent.commitments[0].obligations[0].state = ObligationState::Kept;
        let (replanned, cause) = review_with_cause(&absent, &content);
        assert_eq!(cause, ReviewCause::Failure);
        assert_eq!(replanned.goals[0].failures, 1);
        absent.mind = replanned;
        assert!(!matches!(decide(&absent, &content).action, Action::Travel { to: LocationId(2) } | Action::FightBoss));
    }

    #[test]
    fn a_planned_raid_announcement_reserves_its_slot_and_prevents_another_offer() {
        let (mut content, mut actor) = raid_planning_fixture();
        content.tuning.raid_notice_minutes = 360;
        actor.beliefs.retain(|belief| belief.fact.kind.0 < 3);
        actor.here.players.clear();
        content.storylets.push(StoryletDef { id: StoryletId(0), name: "announce-meeting".into(), kind: StoryletKind::Offer, anchor: "here".into(), roles: vec![], requires: vec![], considerations: vec![], verb: None, offer: Some(OfferKind::AnnounceRaid), window_minutes: 60, quantity: 0, price_multiplier: 1000, base_price: 0, weight: 100, cooldown_minutes: 0, present: "announce-meeting".into() });
        let offer = Act::AnnounceRaid { boss: BossId(0), at: actor.me.location.id, window: Window { start: now(&actor).plus_minutes(720), end: now(&actor).plus_minutes(780) } };
        actor.opportunities.push(Opportunity { storylet: NamedStorylet { id: StoryletId(0), name: "announce-meeting".into() }, description: "announce meeting".into(), cast: vec![], act: offer.clone() });
        actor.mind = review(&actor, &content);
        let turn = decide(&actor, &content);
        assert_eq!(turn.acts.iter().filter(|act| matches!(act, Act::AnnounceRaid { .. })).count(), 1);
        assert!(turn.acts.iter().any(|act| matches!(act, Act::AnnounceRaid { window, .. } if window.start == now(&actor).plus_minutes(360))));
        assert!(!turn.acts.contains(&offer));
        let selected = turn.acts.iter().find(|act| matches!(act, Act::AnnounceRaid { .. })).unwrap().clone();
        let mut another_boss = content.bosses[0].clone();
        another_boss.id = BossId(1);
        another_boss.name = "another-boss".into();
        content.bosses.push(another_boss);
        let other_meeting = Act::AnnounceRaid { boss: BossId(1), at: actor.me.location.id, window: window(&actor, &content) };
        assert!(!offer_respects_resources(&Deliberation::new(&actor, &content), &content, &other_meeting, std::slice::from_ref(&selected)));

        for id in 0..8 {
            actor.commitments.push(CommitmentStatus { id: CommitmentId(id), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: NamedPlayer { id: PlayerId(id + 100), name: format!("partner-{id}") }, proposal: Proposal::Friend, state: CommitmentState::Accepted, obligations: vec![], offered_items: vec![], window: None, location: Some(actor.me.location.clone()) });
        }
        assert!(!can_announce_raid(&Deliberation::new(&actor, &content), &content, BossId(0)));
        actor.mind.intention = None;
        actor.mind = review(&actor, &content);
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));
        actor.commitments.pop();
        assert!(can_announce_raid(&Deliberation::new(&actor, &content), &content, BossId(0)));
        let proposal = Act::Propose { to: PlayerId(2), proposal: Proposal::Friend, via: None };
        assert!(!offer_respects_resources(&Deliberation::new(&actor, &content), &content, &offer, std::slice::from_ref(&proposal)));
        assert!(!offer_respects_resources(&Deliberation::new(&actor, &content), &content, &proposal, &[selected]));
    }

    #[test]
    fn explicit_raid_recruitment_reaches_local_peers_with_only_the_matching_held_meeting() {
        let mut content = pack();
        content.tuning.raid_min_level = 8;
        content.bosses.push(BossDef { id: BossId(0), name: "boss".into(), location: LocationId(2), phases: vec![], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 100 });
        for (id, name) in [(3, "raid-meeting"), (4, "raid-organizer")] {
            content.facts.push(FactKindDef { id: FactKindId(id), name: name.into(), args: vec![], value: FactType::Level, secrecy: Permille::ZERO, news: Permille::ONE, decay_per_day: 0, floor: 0, cap: 256, price: 0, lie_allowed: false, truth: None, track: false });
        }
        let mut actor = view();
        actor.me.level = 8;
        actor.mind = review(&actor, &content);
        actor.mind.intention.as_mut().unwrap().steps = vec![BoundStep::Action(Action::Wait { minutes: 60 })];
        content.verbs.push(VerbDef { id: VerbId(2), name: "tell".into(), kind: VerbKind::Act, resolver: "tell".into(), describe: "Tell".into(), min_minutes: 0, max_minutes: 0, fatigue_per_hour: 0, learns: vec![], chronicles: vec![] });
        content.methods[0].steps = vec![StepDef { operator: StepOperator::Verb(VerbId(2)), selector: Some("service-customers".into()), argument: Some("raid-meeting".into()), until: None }];
        let organizer = NamedPlayer { id: actor.me.id, name: actor.me.name.clone() };
        let deadline = Window { start: SimTime(60), end: SimTime(360) };
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: organizer.clone(), recipient: organizer.clone(), proposal: Proposal::RaidSignup { boss: BossId(0) }, state: CommitmentState::Accepted,
            obligations: vec![ObligationStatus { player: organizer, duty: ObligationDuty::Attend, state: ObligationState::Pending }], offered_items: vec![], window: Some(deadline), location: Some(actor.me.location.clone()) });
        let facts = [FactRef { kind: FactKindId(3), a: 0, b: 0 }, FactRef { kind: FactKindId(4), a: 0, b: 0 }, FactRef { kind: FactKindId(0), a: 2, b: 0 }];
        for (fact, value) in facts.iter().cloned().zip([60, 0, 1]) {
            actor.beliefs.push(BeliefStatus { fact, value, ..zone_belief(0, 0) });
        }
        for id in (1..=8).rev() {
            actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(id), name: format!("peer-{id}") }, level: if id <= 6 { 8 } else { 1 }, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        }
        actor.relationships.push(RelationshipStatus { player: actor.here.players[0].player.clone(), affinity: 100, trust: 100, respect: 0, familiarity: Permille::ONE, friend: true, memories: vec![] });
        let turn = decide(&actor, &content);
        let recipients: Vec<_> = turn.acts.iter().filter_map(|act| if let Act::Tell { to, facts: assertions, via: None } = act {
            assert_eq!(assertions.iter().map(|assertion| assertion.fact.clone()).collect::<Vec<_>>(), facts);
            assert!(assertions.iter().all(|assertion| assertion.value.is_none()));
            Some(*to)
        } else { None }).collect();
        assert_eq!(recipients, vec![PlayerId(1), PlayerId(2), PlayerId(3), PlayerId(4), PlayerId(5), PlayerId(6), PlayerId(8)]);
        let goal = &actor.mind.goals[0];
        let bound = bind_step(&Deliberation::new(&actor, &content), &content, goal, &content.methods[0].steps[0], 0).unwrap();
        assert!(matches!(&bound[0], BoundStep::Act(Act::Tell { to: PlayerId(1), facts: assertions, .. }) if assertions.len()==3));
        let announcement = Act::AnnounceRaid { boss: BossId(0), at: actor.me.location.id, window: actor.commitments[0].window.clone().unwrap() };
        actor.mind.intention.as_mut().unwrap().steps.insert(0, BoundStep::Act(announcement));
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::AnnounceRaid { .. })));
        let mut advanced = actor.mind.intention.clone().unwrap();
        advance(&Deliberation::new(&actor, &content), &content, &mut advanced);
        assert_eq!(advanced.step, 1);
        assert_eq!(advanced.started, actor.mind.intention.as_ref().unwrap().started);
        actor.mind.intention = Some(advanced);
        let one_tell = turn.acts.iter().find(|act| matches!(act, Act::Tell { .. })).unwrap().clone();
        let repeated = finish_decision(&Deliberation::new(&actor, &content), &content, vec![one_tell], Action::Wait { minutes: 60 }, false, true).0;
        assert_eq!(repeated.acts.len(), 7);
        for id in 10..50 {
            actor.here.players.push(PerceivedPlayer { player: NamedPlayer { id: PlayerId(id), name: format!("peer-{id}") }, level: 8, weapon: None, party: None, raid: None, missing_parts: Vec::new() });
        }
        actor.inbox.push(InboxMessage { id: MessageId(0), from: actor.here.players[0].player.clone(), time: now(&actor), content: MessageContent::Proposal(Proposal::Friend), via: None });
        let bounded = finish_decision(&Deliberation::new(&actor, &content), &content, vec![], Action::Wait { minutes: 60 }, false, true).0;
        assert_eq!(bounded.acts.len(), MAX_ACTS_PER_TURN);
        assert!(matches!(bounded.acts[0], Act::Reply { message: MessageId(0), .. }));
        assert_eq!(bounded.acts.iter().filter(|act| matches!(act, Act::Tell { .. })).count(), MAX_ACTS_PER_TURN-1);
        actor.inbox.clear();
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(4)).unwrap().value = 9;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
        actor.beliefs.iter_mut().find(|belief| belief.fact.kind == FactKindId(4)).unwrap().value = 0;
        actor.time.minute_of_day += 360;
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
        actor.time.minute_of_day -= 360;
        actor.mind.intention = None;
        assert!(decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
        actor.commitments[0].proposer = actor.here.players[0].player.clone();
        actor.commitments[0].recipient = actor.here.players[0].player.clone();
        assert!(!decide(&actor, &content).acts.iter().any(|act| matches!(act, Act::Tell { .. })));
    }

    #[test]
    fn attendance_waits_for_the_remaining_window_instead_of_polling_a_past_start() {
        let content = pack();
        let mut actor = view();
        let end = now(&actor).plus_minutes(300);
        actor.commitments.push(CommitmentStatus { id: CommitmentId(0), proposer: NamedPlayer { id: actor.me.id, name: actor.me.name.clone() }, recipient: NamedPlayer { id: PlayerId(1), name: "partner".into() }, proposal: Proposal::Meet { at: actor.me.location.id, window: Window { start: now(&actor), end } }, state: CommitmentState::Active,
            obligations: vec![], offered_items: vec![], window: Some(Window { start: now(&actor), end }), location: Some(actor.me.location.clone()) });
        actor.time.minute_of_day += 20;
        assert_eq!(attend(&Deliberation::new(&actor, &content), &content, CommitmentId(0)), Some(Action::Wait { minutes: 280 }));
        actor.commitments[0].window.as_mut().unwrap().start = now(&actor).plus_minutes(60);
        assert_eq!(attend(&Deliberation::new(&actor, &content), &content, CommitmentId(0)), Some(Action::Wait { minutes: 60 }));
    }

}
