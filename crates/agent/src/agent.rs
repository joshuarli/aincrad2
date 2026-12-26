//! Subjective utility planning with persistent careers, goals and intentions.

use a2_base::fixed::{mul_div, mul_pm};
use a2_base::ids::*;
use a2_base::time::{MINUTES_PER_DAY, MINUTES_PER_HOUR, T0_MINUTE_OF_DAY};
use a2_base::{Permille, SimTime};
use a2_content::registry::MAX_INTENTION_STEPS;
use a2_content::runtime::*;
use a2_content::{ConsiderationArgument, Content, ItemKind, StepDef, StepOperator, WeightedConsideration};
use a2_protocol::*;
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;
use crate::view::AgentView;
use a2_model::stock::{bill_short, bulk_price, deals_in_bulk, good_for, stock_needed, stock_spare, stock_to_part_with, stock_worth};

mod routes;
mod scoring;
mod careers;
mod social;
mod romance;
mod methods;
mod actions;
mod bands;
mod briefing;
mod guild_admin;
mod guild_works;
mod guild_food;
mod guild_politics;
mod cohesion;
mod roster;
mod renown;
mod life;
mod presumption;
pub(crate) mod craft;
use routes::*;
use scoring::*;
use careers::*;
use social::*;
use methods::*;
use actions::*;
use craft::*;
pub use craft::{missing_material, kept_for, materials_for, recipe_cost};
pub use routes::{travel_minutes_view,boss_navigation_facts_view};
pub use careers::{career_reasons_view,goal_reasons_view,reasons_of_goals,trace_view,review_view,review_with_cause_view,review_with_transitions_view};
pub use careers::{raid_review_probe,pursue,PursuitState,PursuitStep};
pub use actions::{decide_view,decide_with_evidence_view,belief_uses_view};
pub use life::Candidate;
pub use routes::{willing_to_party_view,can_announce_raid,standing_boss};
pub use scoring::input;
pub use careers::{review_in_view,review_counted_in_view,review_counted_in_view_cached};
pub use actions::{answer_counted_view,decide_counted_view,decide_counted_view_cached};
pub use methods::has_bindable_method_view;
pub use social::reply_evidence_view;
pub use presumption::{presumes_fact,presumes_incident,presumes_viewer_fact};
pub use careers::{recent_career_shock,career_reasons_for_change_view};
#[cfg(test)] mod fixtures;
#[cfg(test)] mod armor_tests;

pub const MAX_DECISION_BELIEF_USES: usize = 4;

/// A belief a turn rested on. It is read from the view the turn was chosen over and the action
/// the turn takes, so it is the same whoever chose the turn.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DecisionBeliefUse {
    pub decision_maker: PlayerId,
    pub fact: FactRef,
    pub value: i32,
}

/// A decision trace is regenerated from the subjective observation; it stores no world state.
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

/// The wilderness dangers a person holds of one floor.
struct HeldFloorDanger { floor: u8, lowest: i32 }

/// The answer kept of a place, or the one reckoned now and kept.
fn kept_of_place<T: Copy>(kept: &std::cell::RefCell<Vec<(LocationId, T)>>, location: LocationId, reckon: impl FnOnce() -> T) -> T {
    if let Ok(at) = kept.borrow().binary_search_by_key(&location, |(place, _)| *place) { return kept.borrow()[at].1; }
    let answer = reckon();
    let mut kept = kept.borrow_mut();
    if let Err(at) = kept.binary_search_by_key(&location, |(place, _)| *place) { kept.insert(at, (location, answer)); }
    answer
}

/// What one deliberation has already worked out about its own observation.
///
/// A review or decision asks the same subjective questions over and over: how far is
/// that place, do I know it exists, how dangerous do I believe it is, where would I
/// train. Each answer depends only on the observation and the pack, and both are
/// borrowed here for as long as the answers are kept, so nothing kept can go stale and
/// Mind-independent caches shared across review, offer matching, and decision on one view.
#[derive(Default)]
pub struct DeliberationCache {
    diagnostic_boss: OnceCell<Option<BossId>>,
    routes: OnceCell<std::cell::RefCell<routes::RouteSearch>>,
    known: OnceCell<Vec<LocationId>>,
    danger_baseline: OnceCell<Vec<HeldFloorDanger>>,
    /// What was asked of places so far, by place.
    risks: std::cell::RefCell<Vec<(LocationId, i32)>>,
    dared: std::cell::RefCell<Vec<(LocationId, bool)>>,
    hears_of_raids: OnceCell<bool>,
    pub(in crate::agent) safe_town: [OnceCell<Option<LocationId>>; 2],
    pub(in crate::agent) means: OnceCell<life::Means>,
    stats: std::cell::RefCell<a2_base::FixedVec<(a2_content::stats::Stat, i32, i32), 16>>,
    /// The places and waters a decision goes back to. They rest on nothing of the mind a review may change.
    frontier: OnceCell<(Option<LocationId>, Vec<Result<(), crate::instrumentation::Reason>>)>,
    /// By whether the safest zone was asked for.
    hunting_zone: [OnceCell<Option<LocationId>>; 2],
    /// Beside the grounds the person had already worked out when it was asked, which a review may add to.
    training_zone: std::cell::RefCell<Vec<(Vec<UnproductiveTrainingStatus>, Option<LocationId>)>>,
    /// Whether a water the person knows has a line they could work with each bait asked about.
    workable_baits: std::cell::RefCell<Vec<(a2_base::ids::ItemKindId, bool)>>,
    /// The water most worth a bout of fishing, by whether the great fish is what is sought, once asked.
    fishing_waters: [OnceCell<Option<a2_base::ids::WaterId>>; 2],
    /// Whether there is any such water, once asked.
    waters_within_reach: [OnceCell<bool>; 2],
    /// Whether there is a field worth stalking, once asked.
    stalking_ground_known: OnceCell<bool>,
    /// What the person could cook where they stand if money were no object, by whether it is to keep, once asked.
    kitchen: [OnceCell<Vec<life::making::Cooking>>; 2],
    /// What there is to cook with here, once a kitchen is looked over.
    pub(in crate::agent) makings: OnceCell<life::making::Makings>,
    /// For the career the person came with, and for the one a review may leave them in.
    craft: [OnceCell<CraftAnswers>; 2],
}

/// What a decision works out about the person's craft, each once asked. Of the person's mind it rests on their career alone:
/// all else a review can change leaves these as they are.
struct CraftAnswers {
    career: Option<CareerId>,
    /// The next recipe worth making that only its stocks hold back.
    fuel_recipe: OnceCell<Option<a2_base::ids::RecipeId>>,
    /// The keys the craft would have them hold.
    keys: OnceCell<Vec<(a2_base::ids::ItemKindId, u16)>>,
    /// Where the person would go for what the craft wants next.
    material_zone: OnceCell<Option<LocationId>>,
    /// Whether the person has made things or parts to spare to offer.
    wares: OnceCell<bool>,
}

enum CacheRef<'a> {
    Owned(Box<DeliberationCache>),
    Borrowed(&'a DeliberationCache),
}

/// nothing has to be invalidated. It is working memory for one call: never stored, never
/// part of any state, and it reads nothing an observation does not hold.
pub struct Deliberation<'a, 'v> {
    observation: &'a AgentView<'v>,
    diagnostics: Option<&'a crate::instrumentation::DecisionTallies>,
    binding_refusal:std::cell::Cell<Option<crate::instrumentation::Reason>>,
    /// Set while a question already answered once for this decision is asked again, so the
    /// second asking is not counted as a second consideration.
    uncounted:std::cell::Cell<bool>,
    content: &'a Content,
    cache: CacheRef<'a>,
    /// Whether this look at the person has counted what stands between them and the floors above.
    ascent_counted: std::cell::Cell<bool>,
    /// What daily life would have them do, once asked: a turn asks before it settles on its action and again beside it.
    chores: OnceCell<life::Chores>,
}

impl<'a, 'v> Deliberation<'a, 'v> {
    #[inline]
    pub(in crate::agent) fn cache(&self) -> &DeliberationCache {
        match &self.cache {
            CacheRef::Owned(cache) => cache,
            CacheRef::Borrowed(cache) => cache,
        }
    }
    pub(crate) fn new(observation: &'a AgentView<'v>, content: &'a Content) -> Self {
        Deliberation { observation, diagnostics: None, binding_refusal:std::cell::Cell::new(None), uncounted:std::cell::Cell::new(false), content, cache: CacheRef::Owned(Box::default()),
            ascent_counted: std::cell::Cell::new(false), chores: OnceCell::new() }
    }
    pub fn counted(observation: &'a AgentView<'v>,content:&'a Content,diagnostics:Option<&'a crate::instrumentation::DecisionTallies>)->Self {let mut view=Self::new(observation,content);view.diagnostics=diagnostics;view}
    pub fn counted_cached(observation: &'a AgentView<'v>,content:&'a Content,diagnostics:Option<&'a crate::instrumentation::DecisionTallies>,cache:&'a DeliberationCache)->Self {
        Deliberation { observation, diagnostics, binding_refusal:std::cell::Cell::new(None), uncounted:std::cell::Cell::new(false), content, cache: CacheRef::Borrowed(cache),
            ascent_counted: std::cell::Cell::new(false), chores: OnceCell::new() }
    }
    #[inline]
    pub(crate) fn note(&self,stage:crate::instrumentation::Stage,boss:Option<BossId>,result:Result<(),crate::instrumentation::Reason>) {if let Some(counts)=self.diagnostics && !self.uncounted.get() {counts.note(stage,boss,result);}}
    /// The same answer about each of `count` things that were passed over together.
    pub(crate) fn note_amount(&self,stage:crate::instrumentation::Stage,result:Result<(),crate::instrumentation::Reason>,count:usize) {
        if let Some(counts)=self.diagnostics && !self.uncounted.get() {counts.note_amount(stage,None,result,u32::try_from(count).expect("a pack's recipes fit"));}
    }
    /// Asks again what the decision has already asked, leaving the tallies as the first asking left them.
    pub(crate) fn uncounted<T>(&self,ask:impl FnOnce()->T)->T {let before=self.uncounted.replace(true);let answer=ask();self.uncounted.set(before);answer}
    // Diagnostic attribution asks for the same subjective front for many candidates.
    // The view and pack are borrowed for this call, so one answer remains valid.
    fn diagnostic_boss(&self,content:&Content)->Option<BossId> {self.same_pack(content);*self.cache().diagnostic_boss.get_or_init(||standing_boss(self,content).map(|boss|boss.id))}
    fn binding_option<T>(&self,value:Option<T>,reason:crate::instrumentation::Reason)->Option<T> {if value.is_none()&&self.binding_refusal.get().is_none() {self.binding_refusal.set(Some(reason));}value}
    fn binding_none<T>(&self,reason:crate::instrumentation::Reason)->Option<T> {self.binding_refusal.set(Some(reason));None}
    #[inline]
    pub(crate) fn gate(&self,stage:crate::instrumentation::Stage,boss:Option<BossId>,allowed:bool,reason:crate::instrumentation::Reason)->bool {self.note(stage,boss,if allowed {Ok(())} else {Err(reason)});allowed}
    /// Answers are kept for the pack the deliberation was opened with and no other.
    fn same_pack(&self, content: &Content) { assert!(std::ptr::eq(self.content, content), "a deliberation answers for one pack"); }
    fn route_search(&self, content: &Content) -> &std::cell::RefCell<routes::RouteSearch> { self.same_pack(content); self.cache().routes.get_or_init(|| std::cell::RefCell::new(routes::RouteSearch::new(self.observation, content))) }
    /// The places the person knows, ascending, for a selector that must choose among them.
    fn known_locations(&self, content: &Content) -> &[LocationId] { self.same_pack(content); self.cache().known.get_or_init(|| known_location_list(self.observation, content)) }
    /// `AgentView::stat`, reckoned once for each stat and base: the sheet, conditions and
    /// strain it reads are the deliberation's own and do not change while it lasts.
    fn craft(&self) -> &CraftAnswers {
        let career = self.observation.mind.career;
        self.cache().craft.iter().map(|slot| slot.get_or_init(|| CraftAnswers { career, fuel_recipe: OnceCell::new(), keys: OnceCell::new(), material_zone: OnceCell::new(), wares: OnceCell::new() }))
            .find(|held| held.career == career).expect("a decision knows a person in one career and at most one other")
    }
    /// `craft::fuel_wanted`, reckoned once for the decision.
    pub(crate) fn fuel_wanted(&self) -> Option<&'a a2_content::RecipeDef> {
        self.craft().fuel_recipe.get_or_init(|| craft::fuel_wanted(self.observation, self.content).map(|recipe| recipe.id)).map(|recipe| &self.content.recipes[recipe.index()])
    }
    /// `craft::craft_keys`, reckoned once for the decision.
    pub(crate) fn craft_keys(&self) -> &[(a2_base::ids::ItemKindId, u16)] {
        self.craft().keys.get_or_init(|| craft::craft_keys(self.observation, self.content))
    }
    /// Whether a known water has a line taking `bait` that the person could work, reckoned
    /// once for each bait the deliberation asks about.
    pub(crate) fn workable_bait(&self, bait: a2_base::ids::ItemKindId, reckon: impl FnOnce() -> bool) -> bool {
        if let Some(&(_, workable)) = self.cache().workable_baits.borrow().iter().find(|(held, _)| *held == bait) { return workable; }
        let workable = reckon();
        self.cache().workable_baits.borrow_mut().push((bait, workable));
        workable
    }
    /// The best ground to train on, reckoned once for as long as the person has worked out no more of them.
    fn training_ground(&self, reckon: impl FnOnce() -> Option<LocationId>) -> Option<LocationId> {
        let (held, worked_out) = (&self.cache().training_zone, &self.observation.mind.unproductive_training);
        if let Some((_, ground)) = held.borrow().iter().find(|(before, _)| before == worked_out) { return *ground; }
        let ground = reckon();
        held.borrow_mut().push((worked_out.clone(), ground));
        ground
    }
    /// The water a bout of fishing would go to, reckoned once for each kind of bout.
    pub(crate) fn fishing_water(&self, named: bool, reckon: impl FnOnce() -> Option<a2_base::ids::WaterId>) -> Option<a2_base::ids::WaterId> {
        *self.cache().fishing_waters[usize::from(named)].get_or_init(reckon)
    }
    /// Whether any water is worth a bout, which is cheaper to say than which is worth it most.
    pub(in crate::agent) fn any_fishing_water(&self,named:bool,seek:impl FnOnce()->bool)->bool {
        let at=usize::from(named);
        let held=self.cache();held.fishing_waters[at].get().map_or_else(||*held.waters_within_reach[at].get_or_init(seek),Option::is_some)
    }
    /// Whether a field is worth stalking for the person at all, sought once a turn.
    pub(in crate::agent) fn any_stalking_ground(&self,seek:impl FnOnce()->bool)->bool {*self.cache().stalking_ground_known.get_or_init(seek)}
    pub(in crate::agent) fn craft_material_zone(&self,find:impl FnOnce()->Option<LocationId>)->Option<LocationId> {*self.craft().material_zone.get_or_init(find)}
    /// `craft::has_wares`, reckoned once for the decision.
    pub(crate) fn has_wares(&self) -> bool { *self.craft().wares.get_or_init(|| craft::has_wares(self.observation, self.content)) }
    pub(crate) fn stat(&self, content: &Content, stat: a2_content::stats::Stat, base: i32) -> i32 {
        self.same_pack(content);
        let stats = &self.cache().stats;
        if let Some(&(_, _, value)) = stats.borrow().iter().find(|(held, at, _)| *held == stat && *at == base) { return value; }
        let value = self.observation.stat(content, stat, base);
        let _ = stats.borrow_mut().try_push((stat, base, value));
        value
    }
    /// The risk of a place this deliberation has already reckoned, or a fresh reckoning kept for the next ask.
    fn risk_cached(&self, content: &Content, location: LocationId, reckon: impl FnOnce() -> i32) -> i32 {
        self.same_pack(content);
        kept_of_place(&self.cache().risks, location, reckon)
    }
    fn dared_cached(&self, content: &Content, location: LocationId, reckon: impl FnOnce() -> bool) -> bool {
        self.same_pack(content);
        kept_of_place(&self.cache().dared, location, reckon)
    }
    /// What an unknown wilderness place on `floor` is judged from: the lowest positive danger
    /// believed of a wilderness place on the highest floor up to it that the person holds any of,
    /// a level more for each floor past the one above that, else the person's own level.
    fn danger_baseline(&self, content: &Content, floor: u8) -> i32 {
        self.same_pack(content);
        let held = self.cache().danger_baseline.get_or_init(|| {
            let mut held: Vec<HeldFloorDanger> = Vec::new();
            let Some(kind) = fact_kind(content, FactName::ZoneDanger) else { return held; };
            let threshold = content.tuning.assumption_confidence;
            let mut last = None;
            for belief in self.beliefs.outlines_of_kind(kind).filter(|belief| belief.fact.b == 0).filter(|belief| {
                if last == Some(belief.fact.a) { return false; }
                last = Some(belief.fact.a);
                true
            }).filter(|belief| belief.confidence.get() >= threshold && belief.value > 0
                && content.locations.get(belief.fact.a as usize).is_some_and(|place| !place.safe)) {
                let floor = content.runtime.floor_of(LocationId(u16::try_from(belief.fact.a).expect("a place id fits")));
                match held.iter_mut().find(|known| known.floor == floor) {
                    Some(known) => known.lowest = known.lowest.min(belief.value),
                    None => held.push(HeldFloorDanger { floor, lowest: belief.value }),
                }
            }
            held
        });
        held.iter().filter(|known| known.floor <= floor).max_by_key(|known| known.floor)
            .map_or(i32::from(self.me.level), |known| known.lowest + i32::from(floor.saturating_sub(known.floor).saturating_sub(1)))
    }
}

impl<'v> std::ops::Deref for Deliberation<'_, 'v> {
    type Target = AgentView<'v>;
    fn deref(&self) -> &AgentView<'v> { self.observation }
}

fn assumptions_valid(view: &AgentView<'_>, intention: &IntentionStatus) -> bool {
    intention.assumptions.iter().all(|a| view.beliefs.any_outline_of(&a.fact, |b| b.value == a.value && b.confidence >= a.confidence_min))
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

fn now(view: &AgentView<'_>) -> SimTime {
    SimTime(view.time.day.checked_mul(MINUTES_PER_DAY).expect("simulation clock overflow")
        .checked_add(view.time.minute_of_day).expect("simulation clock overflow")
        .checked_sub(T0_MINUTE_OF_DAY).expect("clock precedes simulation start"))
}

fn trait_value(view: &AgentView<'_>, content: &Content, name: TraitName) -> i32 {
    let kind = content.runtime.trait_kind(name);
    view.mind.traits.iter().find(|t| Some(t.kind) == kind)
        .map_or(0, |t| i32::from(t.value.get()))
}

fn fact_kind(content: &Content, name: FactName) -> Option<FactKindId> { content.runtime.fact(name) }

/// What the observer holds that `player` does: of themself their own career, and of
/// anyone else what their relationship with them records.
fn occupation_of(view: &AgentView<'_>, player: PlayerId) -> Option<CareerId> {
    if player == view.me.id { return view.mind.career; }
    view.relationships.with(player).and_then(|known| known.occupation)
}

/// Whether the observer knows `player` to be dead. Of someone they have no relationship with they know nothing.
fn known_dead(view: &AgentView<'_>, player: PlayerId) -> bool { view.relationships.with(player).is_some_and(|known| known.dead) }

/// Where the observer last saw `player`, or last heard they were.
fn last_seen(view: &AgentView<'_>, player: PlayerId) -> Option<LocationId> { view.relationships.with(player).and_then(|known| known.seen).map(|seen| seen.at) }

fn belief(view: &AgentView<'_>, content: &Content, name: FactName, a: u32, b: u32) -> Option<a2_model::view::BeliefOutline> {
    let kind = fact_kind(content, name)?;
    view.beliefs.outline_of(&FactRef { kind, a, b })
}

fn belief_status(view: &AgentView<'_>, content: &Content, name: FactName, a: u32, b: u32) -> Option<BeliefStatus> {
    let kind = fact_kind(content, name)?;
    view.beliefs.of(&FactRef { kind, a, b })
}


pub fn safety_step(view:&Observation,content:&Content)->Option<LocationId> {routes::safety_step_view(&AgentView::from_observation(view),content)}
/// Wild ground a person knows a way to: how far it is, the first step there and how dangerous they believe it.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub struct Ground {pub place:LocationId,pub minutes:u32,pub step:LocationId,pub danger:Option<i32>}
pub fn wild_ground(view:&Observation,content:&Content)->Vec<Ground> {
    let view=AgentView::from_observation(view);let view=&Deliberation::new(&view,content);
    view.known_locations(content).iter().filter(|place|!content.locations[place.index()].safe&&!content.is_retired(**place))
        .filter_map(|&place|route(view,content,place).map(|(step,minutes)|Ground {place,minutes,step,danger:zone_danger(view,content,place)})).collect()
}
/// What a person would buy, hang from their belt and put by before they go out to `to`, by their own habits of packing.
pub fn pack_for(view:&Observation,content:&Content,to:LocationId)->Vec<Act> {
    let view=AgentView::from_observation(view);let mut acts=Vec::new();
    life::pack(&Deliberation::new(&view,content),content,&Action::Travel {to},&mut acts);acts
}
pub fn believed_standing_boss(view:&Observation,content:&Content)->Option<(a2_base::ids::BossId,u16)> {
    let view=AgentView::from_observation(view);
    routes::standing_boss(&view,content).map(|boss|(boss.id,routes::level_asked_of(&view,content,boss)))
}
pub use routes::TrainingBarrier;
pub fn unreachable_training_zone(view:&Observation,content:&Content)->Option<LocationId> {let view=AgentView::from_observation(view);routes::unreachable_training_zone(&Deliberation::new(&view,content),content)}
pub fn training_barrier(view:&Observation,content:&Content)->TrainingBarrier {let view=AgentView::from_observation(view);routes::training_barrier(&Deliberation::new(&view,content),content)}
pub fn travel_minutes(view: &Observation, content: &Content, target: LocationId) -> Option<u32> { travel_minutes_view(&AgentView::from_observation(view),content,target) }

#[derive(Serialize)]
pub struct PositionProbe {
    pub held_boss: Option<(BossId, u8, u16)>,
    pub recovery_due: bool,
    pub exploration_target: Option<LocationId>,
    pub boss_scouting_target: Option<LocationId>,
    pub floor_exploration_target: Option<LocationId>,
    pub known_floor_places: Vec<PositionPlace>,
}

#[derive(Serialize)]
pub struct PositionPlace {
    pub id: LocationId,
    pub visited: bool,
    pub route: Option<(LocationId, u32)>,
    pub risk: i32,
    pub information_gain: i32,
}

pub fn position_probe(view: &Observation, content: &Content, floor: u8) -> PositionProbe {
    let view = AgentView::from_observation(view);
    let view = Deliberation::new(&view, content);
    let on_floor = |id| content.runtime.floor_of(id) == floor;
    PositionProbe {
        held_boss: standing_boss(&view, content).map(|boss| (boss.id, content.runtime.floor_of(boss.location), level_asked_of(&view, content, boss))),
        recovery_due: needs_recovery(&view, content),
        exploration_target: frontier(&view, content),
        boss_scouting_target: boss_frontier(&view, content),
        floor_exploration_target: routes::frontier_among(&view, content, on_floor),
        known_floor_places: view.known_locations(content).iter().copied().filter(|&id| on_floor(id) && !content.is_retired(id))
            .map(|id| PositionPlace {id, visited:view.map.been(id), route:route(&view, content, id),
                risk:risk(&view, content, id), information_gain:information_gain(&view, content, id)}).collect(),
    }
}

pub fn career_reasons(view: &Observation, content: &Content, career: CareerId) -> Vec<Reason> { career_reasons_view(&AgentView::from_observation(view),content,career) }
pub fn goal_reasons(view: &Observation, content: &Content, goal: &GoalStatus) -> Vec<Reason> { goal_reasons_view(&AgentView::from_observation(view),content,goal) }
pub fn reply_evidence(view:&Observation,content:&Content,message:MessageId)->(Vec<Reason>,Vec<Reason>) { reply_evidence_view(&AgentView::from_observation(view),content,message) }
pub fn trace(view: &Observation, content: &Content) -> DecisionTrace { trace_view(&AgentView::from_observation(view),content) }
pub fn raid_policy_conditions(view: &Observation, content: &Content, boss: BossId, caller: PlayerId) -> (bool, bool, i32, u16) {
    let view = AgentView::from_observation(view);
    let deliberation = Deliberation::new(&view, content);
    (needs_recovery(&deliberation, content), can_propose(&view, content, caller, &Proposal::RaidSignup { boss }), roster::seen(&deliberation, content),
        level_asked_of(&view, content, &content.bosses[boss.index()]))
}

pub fn clear_boss_method_blockers(view: &Observation, content: &Content) -> Vec<(MethodId, &'static str, Option<ConsiderationId>)> {
    let view = AgentView::from_observation(view);
    let view = Deliberation::new(&view, content);
    view.mind.goals.iter().filter(|goal| content.runtime.goal_name(goal.kind) == Some(GoalName::ClearBoss))
        .flat_map(|goal| content.goals[goal.kind.index()].methods.iter().copied().map(move |method| (goal, method)))
        .filter(|(_, method)| !content.is_retired(*method))
        .filter_map(|(goal, id)| {
            let method = &content.methods[id.index()];
            if let Some((gate, reason)) = method.considerations.iter().find_map(|term| weigh(&view, content, term).refusal.map(|reason| (term.consideration, reason))) {
                return Some((id, reason.name(), Some(gate)));
            }
            bind_method(&view, content, goal, id, 0).is_none().then(|| (id, view.binding_refusal.get().unwrap_or(crate::instrumentation::Reason::NoEligibleMethod).name(), None))
        }).collect()
}
pub fn review(view: &Observation, content: &Content) -> MindStatus { review_view(&AgentView::from_observation(view),content) }
pub fn review_with_cause(view: &Observation, content: &Content) -> (MindStatus, ReviewCause) { review_with_cause_view(&AgentView::from_observation(view),content) }
pub fn review_with_transitions(view: &Observation, content: &Content) -> (MindStatus, ReviewCause, Vec<GoalTransition>) { review_with_transitions_view(&AgentView::from_observation(view),content) }
pub fn decide(view: &Observation, content: &Content) -> Turn { decide_view(&AgentView::from_observation(view),content) }
pub fn decide_with_evidence(view: &Observation, content: &Content) -> (Turn, Vec<DecisionBeliefUse>) { decide_with_evidence_view(&AgentView::from_observation(view),content) }
pub fn belief_uses(view: &Observation, content: &Content, turn: &Turn) -> Vec<DecisionBeliefUse> { belief_uses_view(&AgentView::from_observation(view),content,turn) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_observations_find_the_same_beliefs_in_any_order() {
        let content = fixtures::prepared(&fixtures::pack());
        let mut observation = fixtures::view();
        for locations in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
            observation.beliefs = locations.into_iter().map(|location| fixtures::zone_belief(location, i32::try_from(location + 2).unwrap())).collect();
            let view = AgentView::from_observation(&observation);
            for location in 0..3 {
                assert_eq!(belief(&view, &content, FactName::ZoneDanger, location, 0).map(|held| held.value), Some(i32::try_from(location + 2).unwrap()));
            }
            assert_eq!(belief(&view, &content, FactName::ZoneDanger, 3, 0), None);
        }
    }
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;
    use crate::instrumentation::{DecisionTallies,Tallies,Stage,Reason as Diagnostic};
    #[test]
    fn boss_call_vetoes_are_subjective_and_leave_the_public_decision_unchanged() {
        let mut content=fixtures::pack();
        content.bosses.push(a2_content::BossDef {id:BossId(0),name:"Boss".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:10,xp:0,col:0,field:false,raid_min_level:8,raid_min_size:2});
        for (level,known,way,reason) in [(3,true,true,Some(Diagnostic::UnderLevel)),(8,false,false,Some(Diagnostic::UnknownRoom)),(8,true,false,Some(Diagnostic::UnknownRoute)),(8,true,true,None)] {
            let mut actor=fixtures::view();actor.me.level=level;if !way {actor.here.routes.clear();}if known {actor.map.places.push(LocationId(1));}
            let seen=fixtures::subjective(&actor,&mut content);let mut local=DecisionTallies::default();let viewed=Deliberation::counted(&seen,&content,Some(&local));
            assert_eq!(can_announce_raid(&viewed,&content,BossId(0)),reason.is_none());
            let mut tallies=Tallies::new(1);tallies.merge(&mut local);let counted=tallies.boss(BossId(0),Stage::BossCallCandidate);
            assert_eq!(counted.attempts,1);if let Some(reason)=reason {assert_eq!(counted.refused(reason),1);}else{assert_eq!(counted.passed,1);}
            let local=DecisionTallies::default();assert_eq!(decide_counted_view(&seen,&content,&local).0,decide_view(&seen,&content));
        }
    }
    #[test]
    fn reading_what_a_turn_rested_on_tallies_nothing() {
        let mut content=fixtures::pack();
        let floor=|number,locations|a2_content::FloorDef {number,locations,monsters:Vec::new(),boss:None,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,vec![LocationId(0)]),floor(2,vec![LocationId(1),LocationId(2)])];
        // The plan weighs the frontier's danger, so reading what the turn rested on asks where the frontier is.
        content.considerations.push(a2_content::ConsiderationDef {says:String::new(),id:ConsiderationId(2),name:"frontier-risk".into(),input:"believed-frontier-danger-minus-risk-tolerance".into(),argument:None,curve:CurveId(1),weight:1000});
        content.methods[0].considerations.push(a2_content::WeightedConsideration {consideration:ConsiderationId(2),gate:true});
        let mut actor=fixtures::view();actor.mind=fixtures::review(&actor,&content);
        let seen=fixtures::subjective(&actor,&mut content);
        let tallied=|capture|{
            let mut local=DecisionTallies::default();let (turn,used)=actions::decide_internal(&Deliberation::counted(&seen,&content,Some(&local)),&content,capture);
            let mut tallies=Tallies::new(0);tallies.merge(&mut local);(turn,used,tallies)
        };
        let (plain,none,without)=tallied(false);let (captured,_,with)=tallied(true);
        assert!(matches!(captured.action,Action::Travel {..}|Action::Hunt {..}|Action::Explore),"the turn is one whose beliefs are read: {:?}",captured.action);
        assert_eq!(plain,captured);assert!(none.is_empty());
        assert_eq!(with.count(Stage::AscentCandidate),without.count(Stage::AscentCandidate),"the reading counted ascent candidates the decision never considered");
        assert!(with==without,"the reading moved a tally");
    }
    #[test]
    fn ascent_candidates_count_unknown_routes_and_risk_where_they_are_filtered() {
        let mut content=fixtures::pack();
        let floor=|number,locations|a2_content::FloorDef {number,locations,monsters:Vec::new(),boss:None,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.floors=vec![floor(1,vec![LocationId(0)]),floor(2,vec![LocationId(1),LocationId(2)])];
        for (way,danger,expected) in [(false,1,Some(Diagnostic::UnknownRoute)),(true,9,Some(Diagnostic::Risk)),(true,1,None)] {
            let mut actor=fixtures::view();actor.beliefs=vec![fixtures::zone_belief(1,danger),fixtures::zone_belief(2,danger)];actor.map.places.extend([LocationId(1),LocationId(2)]);if !way {actor.here.routes.clear();}
            let seen=fixtures::subjective(&actor,&mut content);let mut local=DecisionTallies::default();let destination=routes::frontier(&Deliberation::counted(&seen,&content,Some(&local)),&content);
            let mut tallies=Tallies::new(0);tallies.merge(&mut local);let counted=tallies.count(Stage::AscentCandidate);assert_eq!(counted.attempts,2);
            if let Some(reason)=expected {assert_eq!(counted.refused(reason),2);assert!(destination.is_none());}else{assert_eq!(counted.passed,2);assert_eq!(destination,Some(LocationId(1)));}
        }
    }
}
