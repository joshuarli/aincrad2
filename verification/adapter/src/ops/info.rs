//! The information domain's driver: paired worlds that differ only in one nominated secret,
//! compared through the controller surfaces the real engine publishes.
//!
//! What this file does and does not decide. It builds worlds, runs them through the public
//! API (`World::observe`, `World::apply`, `World::journal`, `a2_agent::decide`) and compares
//! what comes out. Whether two views must agree is never stated here: each nominated secret
//! is described by its class, how the observer stands to it, and how far it changed, and
//! the Lean oracle answers from its policy table. A control pair changes a datum the policy
//! authorizes; the views must then move, which keeps an empty projector from passing.
//!
//! Reads of the engine that the adapter cannot make through the public surface (the borrowed
//! `AgentView` of a wake, which `a2-sim` builds privately) are covered by the owner-crate
//! paired-world tests and are listed as excluded here.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use a2_base::{Permille, SimTime, ids::*};
use a2_battle::ids::{AbilityId as BattleAbilityId, ActorId as BattleActorId, BodyPlanId as BattleBodyPlanId, CapacityId as BattleCapacityId, GaugeId as BattleGaugeId, PartId as BattlePartId, SideId as BattleSideId, SpeciesId as BattleSpeciesId, StatId as BattleStatId, StatusId as BattleStatusId};
use a2_battle::pack::{AbilityDef as BattleAbilityDef, BattlePack, BodyPlanDef, Core, DoctrineDef, GaugeDef, IntentKind, PartDef, Rules as BattleRules, SpeciesDef, StatDef, StatusDef, TargetKind};
use a2_battle::setup::{Arena, CombatantSetup, Injury, Limits, Objective, Placement, Setup, SideSetup};
use a2_battle::{ActionIntent as BattleActionIntent, Battle, Condition, Recorder, Reject, Step, TargetSpec};
use a2_content::runtime::FactName;
use a2_model::craft::craft_recipes;
use a2_model::view::AgentView;
use a2_model::incident::{IncidentStore, Keeping, Kept};
use a2_model::state::{Belief, FactKey, ItemInstance, ItemOwner, Source};
use a2_protocol::{
    Act, Action, Assertion, BeliefSource, Bundle, EvidenceId, EvidenceStatus, Good, Incident, IncidentAssertion, IncidentSource,
    IncidentStatus, Turn, Window,
};
use a2_sim::{Controller, World};
use serde_json::{Value, json};

use super::info_coverage;

const OBSERVER: u32 = 2;

/// The secret one pair of worlds differs in, in the terms the policy classifies.
#[derive(Clone, Copy)]
struct Secret {
    class: &'static str,
    relation: &'static str,
    change: &'static str,
    disclosed: bool,
    /// The precision the datum's field is shown at in the register.
    precision: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The policy hides the datum from this observer: the views must agree.
    Hidden,
    /// The policy authorizes the datum: the views must move.
    Control,
}

type Build = fn(&World) -> (World, World);

struct Pair {
    id: &'static str,
    scenario: &'static str,
    contracts: &'static [&'static str],
    kind: Kind,
    secret: Secret,
    observer: u32,
    wakes: usize,
    build: Build,
    /// A turn the observer submits in both worlds at each wake, on copies; the reports are compared.
    probe: Option<fn(&World) -> Turn>,
    /// Set where the engine's behavior is a recorded policy question rather than a defect:
    /// a divergence is reported as observed, with the reference, and does not fail the run.
    observed: Option<&'static str>,
}

struct Outcome {
    id: String,
    scenario: String,
    contracts: Vec<String>,
    kind: &'static str,
    expectation: String,
    observed: String,
    surfaces: Vec<String>,
    status: &'static str,
    detector: Option<&'static str>,
    note: String,
}

const BATTLE_INFO_CASE_IDS: [&str; 5] = [
    "battle-hidden-health-does-not-change-view",
    "battle-hidden-anatomy-does-not-change-view",
    "battle-hidden-cooldown-does-not-change-view",
    "battle-visible-health-control",
    "blind-hearing-detects-an-unseen-target",
];
const RECIPE_INFO_CASE_IDS: [&str; 3] = [
    "content-recipe-the-observer-was-not-taught",
    "content-recipe-threshold-changes-candidate",
    "learned-recipe-enables-practice-candidate",
];
const PRACTICE_REVIEW_CASE_IDS: [&str; 2] = [
    "reviewed-recipe-threshold-changes-turn",
    "learned-recipe-changes-practice-turn",
];
const EVIDENCE_CASE_IDS: [&str; 6] = [
    "evidence-roots-0",
    "evidence-roots-1",
    "evidence-roots-2",
    "evidence-roots-3",
    "evidence-roots-4",
    "evidence-roots-5",
];
const BOOK_BELIEF_SOURCE_CASE_ID: &str = "book-belief-source-projects-author";
const HELD_AS_ACT_CASE_ID: &str = "told-incident-is-not-the-act";
const CONTROLLER_KIND_CASE_ID: &str = "controller-kind-does-not-change-validation";
const READING_INERT_CASE_ID: &str = "reading-the-views-is-inert";
const JOURNAL_REASON_CASE_ID: &str = "journal-reasons-cite-known-events";
const SCENARIO_REGISTER_CASE_ID: &str = "scenario-register-resolves";

/// The full authored info run's case identities, shared with its report consumer.
pub(crate) fn case_census() -> Result<Vec<String>, String> {
    let mut ids: Vec<String> = pairs().into_iter().map(|pair| pair.id.to_string()).collect();
    ids.extend(BATTLE_INFO_CASE_IDS.iter().map(|id| id.to_string()));
    ids.extend(RECIPE_INFO_CASE_IDS.iter().map(|id| id.to_string()));
    ids.extend(PRACTICE_REVIEW_CASE_IDS.iter().map(|id| id.to_string()));
    ids.extend(EVIDENCE_CASE_IDS.iter().map(|id| id.to_string()));
    ids.extend([
        BOOK_BELIEF_SOURCE_CASE_ID,
        HELD_AS_ACT_CASE_ID,
        CONTROLLER_KIND_CASE_ID,
        READING_INERT_CASE_ID,
        JOURNAL_REASON_CASE_ID,
        SCENARIO_REGISTER_CASE_ID,
    ].into_iter().map(str::to_string));
    ids.sort();
    if ids.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err("info case census contains duplicate identities".into());
    }
    Ok(ids)
}

impl Outcome {
    fn failed(&self) -> bool {
        self.detector.is_some()
    }
    fn json(&self) -> Value {
        json!({
            "id": self.id, "scenario": self.scenario, "contracts": self.contracts, "kind": self.kind,
            "expectation": self.expectation, "observed": self.observed, "surfaces": self.surfaces,
            "status": self.status, "detector": self.detector, "note": self.note,
        })
    }
}

// ---------------------------------------------------------------------------------------
// World construction

/// A small town population, everyone in one town and holding no beliefs, so that who sees
/// whom does not change with the secret. The theft notice is zero: a theft goes unnoticed.
fn town_world(root: &Path) -> Result<World, String> {
    let directory = root.join("content");
    let mut content = a2_cardinal::compile(&directory).map_err(|e| format!("content: {e:?}"))?;
    content.population.count = 8;
    content.population.cast = false;
    content.resolve_runtime().map_err(|e| format!("content runtime: {e:?}"))?;
    let battle = a2_cardinal::battle::compile_battle(&directory).map_err(|e| format!("battle pack: {e:?}"))?;
    let mut world = World::new(&content, &battle, 71);
    let town = world
        .content
        .locations
        .iter()
        .find(|l| l.kind == a2_content::LocationKind::Town)
        .ok_or("the pack has no town")?
        .id;
    Arc::make_mut(&mut world.content).crime.lift_notice = 0;
    for person in &mut world.players {
        person.body.location = town;
        person.beliefs.clear();
        person.activity = None;
    }
    Ok(world)
}

fn rest() -> Action {
    Action::Rest { hours: 1 }
}

fn altered(world: &World, change: impl FnOnce(&mut World)) -> (World, World) {
    let original = world.clone();
    let mut other = world.clone();
    change(&mut other);
    (original, other)
}

fn belief(world: &World, kind: FactName, a: u32, value: i32, confidence: i32) -> Belief {
    let kind = world.content.runtime.fact(kind).expect("the pack has this fact kind");
    Belief {
        learned_event: None,
        origin: None,
        evidence: EvidenceStatus::default(),
        key: FactKey { kind, a, b: 0 },
        value,
        confidence: Permille::new(confidence),
        source: Source::Observed,
        hops: 0,
        learned: world.time,
        contested: false,
    }
}

fn theft(world: &World, thief: u32, victim: u32) -> World {
    let mut w = world.clone();
    w.lift(PlayerId(thief), PlayerId(victim), Bundle { goods: vec![Good::Col { amount: 10 }] })
        .expect("the lift is lawful");
    w
}

/// Both worlds hold the same belief; only the first has its holder say it to a hearer.
fn telling(world: &World, teller: u32, hearer: u32) -> (World, World) {
    let mut base = world.clone();
    let held = belief(&base, FactName::Reputation, 6, 300, 1000);
    let key = held.key;
    base.players[teller as usize].beliefs.push(held);
    let silent = base.clone();
    let mut told = base;
    let report = told.apply(
        PlayerId(teller),
        Turn {
            acts: vec![Act::Tell {
                to: PlayerId(hearer),
                facts: vec![Assertion { cite_source: true, fact: key.into(), value: None }],
                incidents: Vec::new(),
                via: None,
            }],
            action: rest(),
        },
    );
    assert!(report.act_failures.is_empty() && report.action_failure.is_none(), "the telling is lawful: {report:?}");
    (told, silent)
}

/// A stress value of the player for which the world reports the nerve level.
fn stress_for(world: &World, person: u32, level: u8) -> Option<u16> {
    let mut probe = world.clone();
    (0..=6000u16).find(|stress| {
        probe.players[person as usize].nerve.stress = *stress;
        probe.nerve_level(PlayerId(person)) == level
    })
}

fn nerve_pair(world: &World, low: u8, high: u8) -> (World, World) {
    let (a, b) = (stress_for(world, 5, low), stress_for(world, 5, high));
    let (a, b) = (a.expect("a stress reaches the first nerve level"), b.expect("a stress reaches the second nerve level"));
    let mut first = world.clone();
    first.players[5].nerve.stress = a;
    let mut second = world.clone();
    second.players[5].nerve.stress = b;
    (first, second)
}

/// A proposal any two people in one town can lawfully put to each other: one col for nothing.
fn gift_of_a_col(world: &World, at: LocationId) -> a2_protocol::Proposal {
    a2_protocol::Proposal::Exchange {
        give: Bundle { goods: vec![Good::Col { amount: 1 }] },
        want: Bundle { goods: Vec::new() },
        at,
        window: Window { start: world.time.plus_minutes(60), end: world.time.plus_minutes(600) },
    }
}

/// The first world has a proposal from `from` waiting in `to`'s inbox; the second does not.
fn proposal_to(world: &World, from: u32, to: u32) -> (World, World) {
    let mut sent = world.clone();
    let report = sent.apply(
        PlayerId(from),
        Turn {
            acts: vec![Act::Propose {
                to: PlayerId(to),
                proposal: gift_of_a_col(world, world.players[from as usize].body.location),
                via: None,
            }],
            action: rest(),
        },
    );
    assert!(report.act_failures.is_empty(), "the proposal is lawful: {report:?}");
    (sent, world.clone())
}

/// Observer 1 has been answered by 2 (refused) and by 3 (accepted). The others' answers toward
/// third parties differ between the worlds; with `own`, it is what the observer was answered
/// that differs.
fn answers_pair(world: &World, own: bool) -> (World, World) {
    use a2_protocol::AnswerCount;
    let mut base = world.clone();
    for (from, to) in [(1, 2), (1, 3), (6, 2), (6, 1), (2, 3), (3, 6)] {
        ensure_tie(&mut base, from, to);
    }
    let set = |w: &mut World, from: u32, to: u32, counts: AnswerCount| {
        let at = ensure_tie(w, from, to);
        let answers = &mut w.players[from as usize].relations[at].answers;
        (answers.commercial, answers.practical, answers.social, answers.information, answers.command) =
            (counts, counts, counts, counts, counts);
    };
    set(&mut base, 1, 2, AnswerCount { accepted: 0, refused: 4, unanswered: 0 });
    set(&mut base, 1, 3, AnswerCount { accepted: 2, refused: 0, unanswered: 0 });
    altered(&base, |b| {
        let counts = AnswerCount { accepted: 0, refused: 9, unanswered: 3 };
        if own {
            set(b, 1, 2, AnswerCount { accepted: 5, refused: 0, unanswered: 0 });
        } else {
            for (from, to) in [(6, 2), (6, 1), (2, 3), (3, 6)] {
                set(b, from, to, counts);
            }
        }
    })
}

/// Observer 1 presumes raider 5 knows the pattern of the first boss. The raider's real
/// knowledge differs between the worlds; with `own`, it is the observer's presumption.
fn presumption_pair(world: &World, own: bool) -> (World, World) {
    use a2_protocol::{FactRef, Presumed, PresumedWhat};
    let pattern = world
        .content
        .facts
        .iter()
        .find(|k| world.content.runtime.fact_name(k.id) == Some(FactName::BossPattern))
        .expect("the pack has boss patterns")
        .id;
    let boss = u32::from(world.content.bosses[0].id.0);
    let fact = FactRef { kind: pattern, a: boss, b: 1 };
    let mut base = world.clone();
    let at = ensure_tie(&mut base, 1, 5);
    base.players[1].relations[at].presumed =
        vec![Presumed { what: PresumedWhat::Fact { fact: fact.clone(), value: 1 }, when: base.time }];
    altered(&base, |b| {
        if own {
            let at = ensure_tie(b, 1, 5);
            b.players[1].relations[at].presumed =
                vec![Presumed { what: PresumedWhat::Fact { fact: fact.clone(), value: 2 }, when: b.time }];
        } else {
            let known = Belief {
                key: FactKey { kind: pattern, a: boss, b: 1 },
                value: 7,
                ..belief(b, FactName::Reputation, 0, 7, 1000)
            };
            b.players[5].beliefs.push(known);
        }
    })
}

/// Select a book-taught recipe that can cross the discovery threshold by one difficulty
/// point, and give the observer its corresponding career and skill. This turns the content
/// read into a discriminating decision input rather than changing every recipe in the pack.
fn recipe_threshold(world: &World) -> Option<(RecipeId, SkillId, CareerId, u16)> {
    let taught = world.content.runtime.book_taught_recipes();
    world.content.recipes.iter().find_map(|recipe| {
        if taught.binary_search(&recipe.id).is_err() || world.content.bespoke(recipe) { return None; }
        let threshold = recipe.difficulty.checked_add(world.content.crafting.work_out_margin)?;
        if threshold == 0 || threshold >= 1000 { return None; }
        let career = world.content.careers.iter().find(|career| career.slot == Some(recipe.craft))?;
        Some((recipe.id, recipe.craft, career.id, threshold))
    })
}

fn set_recipe_maker(world: &mut World, recipe: RecipeId, craft: SkillId, career: CareerId, proficiency: u16, knows_recipe: bool) {
    let person = &mut world.players[OBSERVER as usize];
    person.mind.career = Some(career);
    person.slots = [Some(craft), None, None];
    person.proficiency.clear();
    person.proficiency.insert(craft, Permille::new(i32::from(proficiency)));
    person.making.recipes = if knows_recipe { vec![recipe] } else { Vec::new() };
}

/// The two worlds differ only in one book-taught recipe's difficulty, at the exact point
/// where the observer's own proficiency stops meeting the work-out margin.
fn untaught_recipe_difficulty_pair(world: &World) -> (World, World) {
    let (recipe, craft, career, threshold) = recipe_threshold(world).expect("pack has a threshold-crossing book recipe");
    let mut before = world.clone();
    set_recipe_maker(&mut before, recipe, craft, career, threshold, false);
    let mut after = before.clone();
    Arc::make_mut(&mut after.content).recipes[recipe.index()].difficulty += 1;
    (before, after)
}

fn recipe_candidate_contains(world: &World, recipe: RecipeId, untaught: bool) -> bool {
    let observation = world.observe(PlayerId(OBSERVER));
    let view = AgentView::from_observation(&observation);
    craft_recipes(&view, &world.content, untaught).any(|candidate| candidate.id == recipe)
}

/// Exercise both the content threshold and the authorized learned-recipe path through the
/// same model helper used by the agent's crafting reckoning, and record whole-turn behavior.
fn recipe_information_cases(world: &World) -> Vec<Outcome> {
    let Some((recipe, craft, career, threshold)) = recipe_threshold(world) else {
        let mut candidate = outcome(RECIPE_INFO_CASE_IDS[1], "A33", &["INF-03"], "positive-control");
        candidate.status = "integrity-failure";
        candidate.detector = Some("fixture-has-no-book-recipe-at-threshold");
        return vec![candidate];
    };

    let (before, after) = untaught_recipe_difficulty_pair(world);
    let before_candidate = recipe_candidate_contains(&before, recipe, true);
    let after_candidate = recipe_candidate_contains(&after, recipe, true);
    let before_turn = a2_agent::decide(&before.observe(PlayerId(OBSERVER)), &before.content);
    let after_turn = a2_agent::decide(&after.observe(PlayerId(OBSERVER)), &after.content);
    let before_review = a2_agent::review(&before.observe(PlayerId(OBSERVER)), &before.content);
    let after_review = a2_agent::review(&after.observe(PlayerId(OBSERVER)), &after.content);
    let views_equal = serde_json::to_value(before.observe(PlayerId(OBSERVER))).unwrap()
        == serde_json::to_value(after.observe(PlayerId(OBSERVER))).unwrap();

    let mut candidate = outcome(RECIPE_INFO_CASE_IDS[1], "A33", &["INF-03"], "positive-control");
    candidate.expectation = "a one-point difficulty increase at the observer's work-out threshold removes this untaught recipe from the practice candidates".to_string();
    candidate.observed = format!("candidate {before_candidate}->{after_candidate}; observation {}; turn {}; review {}", if views_equal { "equal" } else { "differs" }, if before_turn == after_turn { "equal" } else { "differs" }, if before_review == after_review { "equal" } else { "differs" });
    candidate.surfaces.extend(["a2_model::craft::craft_recipes(untaught)".to_string(), "a2_agent::decide".to_string(), "a2_agent::review".to_string()]);
    if before_candidate && !after_candidate && views_equal {
        candidate.note = "authorized static content: this concrete threshold mutation flips an internal practice candidate while the observation and full Turn stay equal; it is not a hidden-information violation".to_string();
    } else {
        candidate.status = "fail";
        candidate.detector = Some("untaught-recipe-threshold-fixture-not-distinguishing");
    }

    let mut real_pack = outcome(RECIPE_INFO_CASE_IDS[0], "A33", &["INF-03"], "policy-observation");
    real_pack.expectation = "record whether the current real-pack threshold mutation changes the observation or full Turn".to_string();
    real_pack.observed = format!("candidate {before_candidate}->{after_candidate}; observation {}; turn {}; review {}", if views_equal { "equal" } else { "differs" }, if before_turn == after_turn { "equal" } else { "differs" }, if before_review == after_review { "equal" } else { "differs" });
    real_pack.surfaces.extend(["World::observe".to_string(), "a2_agent::decide".to_string(), "a2_agent::review".to_string()]);
    real_pack.note = "this real-pack pair is non-distinguishing in its current setup; equality here is not evidence of universal noninterference".to_string();

    let mut unlearned = world.clone();
    set_recipe_maker(&mut unlearned, recipe, craft, career, threshold - 1, false);
    let mut learned = unlearned.clone();
    set_recipe_maker(&mut learned, recipe, craft, career, threshold - 1, true);
    let unlearned_candidate = recipe_candidate_contains(&unlearned, recipe, false);
    let learned_candidate = recipe_candidate_contains(&learned, recipe, false);
    let unlearned_turn = a2_agent::decide(&unlearned.observe(PlayerId(OBSERVER)), &unlearned.content);
    let learned_turn = a2_agent::decide(&learned.observe(PlayerId(OBSERVER)), &learned.content);
    let unlearned_review = a2_agent::review(&unlearned.observe(PlayerId(OBSERVER)), &unlearned.content);
    let learned_review = a2_agent::review(&learned.observe(PlayerId(OBSERVER)), &learned.content);

    let mut control = outcome(RECIPE_INFO_CASE_IDS[2], "A33", &["INF-03"], "positive-control");
    control.expectation = "learning the recipe adds it to the observer's ordinary craft candidates below the discovery threshold".to_string();
    control.observed = format!("candidate {unlearned_candidate}->{learned_candidate}; turn {}; review {}", if unlearned_turn == learned_turn { "equal" } else { "differs" }, if unlearned_review == learned_review { "equal" } else { "differs" });
    control.surfaces.extend(["a2_model::craft::craft_recipes(known)".to_string(), "a2_agent::decide".to_string(), "a2_agent::review".to_string()]);
    if !unlearned_candidate && learned_candidate {
        control.note = "authorized own knowledge changes candidate eligibility; the whole Turn comparison is reported, not required for the candidate-set control".to_string();
    } else {
        control.status = "fail";
        control.detector = Some("learned-recipe-control-did-not-move");
    }
    vec![real_pack, candidate, control]
}

fn practice_goal(content: &a2_content::Content) -> Option<GoalKindId> {
    content.goals.iter().find(|goal| {
        if content.runtime.goal_complete(goal.id) != a2_content::runtime::Condition::ProficiencyAtLeast { return false; }
        goal.methods.iter().any(|id| {
            let method = &content.methods[id.index()];
            method.steps.iter().enumerate().any(|(index, step)| {
                matches!(&step.operator, a2_content::StepOperator::Verb(verb)
                    if content.runtime.verb_name(*verb) == Some(a2_content::runtime::VerbName::Make)
                        && content.runtime.step(method.id, index).argument == Some(a2_content::runtime::StepArgument::Practice))
            })
        })
    }).map(|goal| goal.id)
}

/// Add one isolated craft to the loaded content pack. Its only recipe is book-taught,
/// takes no materials, and uses a station actually offered at the observer's town.
fn practice_review_fixture(base: &World, proficiency: u16, knows_recipe: bool) -> Result<(World, RecipeId), String> {
    let station = base.observe(PlayerId(OBSERVER)).here.life.stations.first().map(|quote| quote.station)
        .ok_or("recipe fixture has no offered station")?;
    let mut content = (*base.content).clone();
    let goal = practice_goal(&content).ok_or("pack has no proficiency goal with a make-practice method")?;
    let skill = SkillId(u16::try_from(content.skills.len()).map_err(|_| "skill id space is full")?);
    let career = CareerId(u16::try_from(content.careers.len()).map_err(|_| "career id space is full")?);
    let recipe_id = RecipeId(u16::try_from(content.recipes.len()).map_err(|_| "recipe id space is full")?);
    let difficulty = 900u16.checked_sub(content.crafting.work_out_margin).ok_or("work-out margin exceeds the fixture threshold")?;
    content.skills.push(a2_content::SkillDef { id: skill, name: "verification-craft".into() });
    content.careers.push(a2_content::CareerDef {
        id: career,
        name: "verification-craft".into(),
        slot: Some(skill),
        goals: vec![(goal, 1000)],
        considerations: Vec::new(),
    });
    let mut recipe = content.recipes.first().ok_or("content pack has no recipe to use as a fixture template")?.clone();
    recipe.id = recipe_id;
    recipe.name = "verification practice recipe".into();
    recipe.craft = skill;
    recipe.station = station;
    recipe.tier = a2_content::ItemRarity::Common;
    recipe.makes = a2_content::Made::Part(a2_base::Part::Grip);
    recipe.difficulty = difficulty;
    recipe.quantity = 1;
    recipe.minutes = 30;
    recipe.fuel.clear();
    recipe.parts.clear();
    recipe.keys.clear();
    recipe.ingredients.clear();
    recipe.servings = None;
    recipe.batch_days = 0;
    recipe.ages = false;
    recipe.needs_cask = false;
    content.recipes.push(recipe);
    let book = content.books.first_mut().ok_or("content pack has no book for the fixture recipe")?;
    book.craft = Some(skill);
    book.teaches = vec![recipe_id];
    book.min_proficiency = 0;
    content.resolve_runtime().map_err(|e| format!("fixture content runtime: {e}"))?;

    let mut world = base.clone();
    world.content = Arc::new(content);
    set_recipe_maker(&mut world, recipe_id, skill, career, proficiency, knows_recipe);
    let person = &mut world.players[OBSERVER as usize];
    person.wallet = u32::MAX;
    person.mind.career_since = world.time;
    person.mind.last_review_day = Some(world.time.day());
    person.mind.goals.clear();
    person.mind.goals.push(a2_protocol::GoalStatus {
        kind: goal,
        origin: a2_protocol::GoalOrigin::Career(career),
        target: 1000,
        priority: 1000,
        progress: Permille::ZERO,
        failures: 0,
        abandonment: Vec::new(),
        created: world.time,
    });
    person.mind.intention = Default::default();
    Ok((world, recipe_id))
}

fn reviewed_practice_recipe(world: &World) -> Option<RecipeId> {
    a2_agent::review(&world.observe(PlayerId(OBSERVER)), &world.content).intention
        .and_then(|intention| intention.steps.iter().find_map(|step| match step {
            a2_protocol::BoundStep::Action(Action::Make { recipe, .. }) => Some(*recipe),
            _ => None,
        }))
}

fn practice_review_information_cases(world: &World) -> Vec<Outcome> {
    let mut cases = Vec::new();
    let threshold_pair = (|| -> Result<_, String> {
        let (before, recipe) = practice_review_fixture(world, 900, false)?;
        let mut after = before.clone();
        Arc::make_mut(&mut after.content).recipes[recipe.index()].difficulty += 1;
        Ok((before, after, recipe))
    })();
    match threshold_pair {
        Ok((mut before, mut after, recipe)) => {
            let initial_views_equal = serde_json::to_value(before.observe(PlayerId(OBSERVER))).unwrap()
                == serde_json::to_value(after.observe(PlayerId(OBSERVER))).unwrap();
            let before_plan = reviewed_practice_recipe(&before);
            let after_plan = reviewed_practice_recipe(&after);
            let before_review = a2_agent::review(&before.observe(PlayerId(OBSERVER)), &before.content);
            let after_review = a2_agent::review(&after.observe(PlayerId(OBSERVER)), &after.content);
            before.players[OBSERVER as usize].mind = a2_sim::mind::Mind::from(before_review);
            after.players[OBSERVER as usize].mind = a2_sim::mind::Mind::from(after_review);
            let planned_views_equal = serde_json::to_value(before.observe(PlayerId(OBSERVER))).unwrap()
                == serde_json::to_value(after.observe(PlayerId(OBSERVER))).unwrap();
            let before_turn = a2_agent::decide(&before.observe(PlayerId(OBSERVER)), &before.content);
            let after_turn = a2_agent::decide(&after.observe(PlayerId(OBSERVER)), &after.content);
            let mut out = outcome(PRACTICE_REVIEW_CASE_IDS[0], "A33", &["INF-03"], "positive-control");
            out.expectation = "a one-point content threshold change alters the review plan, and the subsequent decision can follow the resulting mind state".to_string();
            out.observed = format!("initial observation {}; plan {before_plan:?}->{after_plan:?}; post-review observation {}; turn {}", if initial_views_equal { "equal" } else { "differs" }, if planned_views_equal { "equal" } else { "differs" }, if before_turn == after_turn { "equal" } else { "differs" });
            out.surfaces.extend(["a2_agent::review".to_string(), "a2_agent::decide".to_string()]);
            if before_plan == Some(recipe) && after_plan != Some(recipe) && initial_views_equal && before_turn != after_turn {
                out.note = "controlled loaded-pack fixture: initial actor observations are equal; the content difference changes the production review plan, which is stored in mind before the later Turn comparison. The post-review observations are reported separately.".to_string();
            } else {
                out.status = "fail";
                out.detector = Some("recipe-review-threshold-fixture-not-distinguishing");
            }
            cases.push(out);
        }
        Err(error) => {
            let mut out = outcome(PRACTICE_REVIEW_CASE_IDS[0], "A33", &["INF-03"], "positive-control");
            out.status = "integrity-failure";
            out.detector = Some("recipe-review-fixture-construction");
            out.note = error;
            cases.push(out);
        }
    }

    let authorized_pair = (|| -> Result<_, String> {
        let (unlearned, recipe) = practice_review_fixture(world, 899, false)?;
        let (learned, _) = practice_review_fixture(world, 899, true)?;
        Ok((unlearned, learned, recipe))
    })();
    match authorized_pair {
        Ok((mut unlearned, mut learned, recipe)) => {
            let unlearned_plan = reviewed_practice_recipe(&unlearned);
            let learned_plan = reviewed_practice_recipe(&learned);
            let unlearned_review = a2_agent::review(&unlearned.observe(PlayerId(OBSERVER)), &unlearned.content);
            let learned_review = a2_agent::review(&learned.observe(PlayerId(OBSERVER)), &learned.content);
            unlearned.players[OBSERVER as usize].mind = a2_sim::mind::Mind::from(unlearned_review);
            learned.players[OBSERVER as usize].mind = a2_sim::mind::Mind::from(learned_review);
            let unlearned_turn = a2_agent::decide(&unlearned.observe(PlayerId(OBSERVER)), &unlearned.content);
            let learned_turn = a2_agent::decide(&learned.observe(PlayerId(OBSERVER)), &learned.content);
            let mut out = outcome(PRACTICE_REVIEW_CASE_IDS[1], "A33", &["INF-03"], "positive-control");
            out.expectation = "own learned-recipe knowledge below the discovery threshold enables the planned Make step and changes the subsequent Turn".to_string();
            out.observed = format!("plan {unlearned_plan:?}->{learned_plan:?}; turn {}", if unlearned_turn == learned_turn { "equal" } else { "differs" });
            out.surfaces.extend(["a2_agent::review".to_string(), "a2_agent::decide".to_string()]);
            if unlearned_plan != Some(recipe) && learned_plan == Some(recipe) && unlearned_turn != learned_turn {
                out.note = "own recipe knowledge is visible and authorized; the production review and decision path both move".to_string();
            } else {
                out.status = "fail";
                out.detector = Some("learned-recipe-review-control-did-not-move");
            }
            cases.push(out);
        }
        Err(error) => {
            let mut out = outcome(PRACTICE_REVIEW_CASE_IDS[1], "A33", &["INF-03"], "positive-control");
            out.status = "integrity-failure";
            out.detector = Some("recipe-review-fixture-construction");
            out.note = error;
            cases.push(out);
        }
    }
    cases
}

fn pairs() -> Vec<Pair> {
    use Kind::{Control, Hidden};
    let s = |class, relation, change, disclosed| Secret { class, relation, change, disclosed, precision: "exact" };
    let sb = |class, relation, change, disclosed| Secret { class, relation, change, disclosed, precision: "banded" };
    vec![
        Pair {
            id: "wallet-of-another",
            scenario: "A33",
            contracts: &["INF-02", "INF-03"],
            kind: Hidden,
            secret: s("own-state", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| altered(w, |b| b.players[5].wallet += 500),
            probe: None,
            observed: None,
        },
        Pair {
            id: "wallet-of-the-observer",
            scenario: "A33",
            contracts: &["INF-02"],
            kind: Control,
            secret: s("own-state", "holder", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| altered(w, |b| b.players[OBSERVER as usize].wallet += 500),
            probe: None,
            observed: None,
        },
        Pair {
            id: "health-of-another",
            scenario: "A33",
            contracts: &["INF-02", "INF-03", "INF-06"],
            kind: Hidden,
            secret: s("own-state", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| {
                altered(w, |b| {
                    let p = &mut b.players[5];
                    p.body.hp = p.body.hp_max / 2;
                })
            },
            probe: None,
            observed: None,
        },
        Pair {
            id: "health-of-the-observer",
            scenario: "A33",
            contracts: &["INF-02"],
            kind: Control,
            secret: s("own-state", "holder", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| {
                altered(w, |b| {
                    let p = &mut b.players[OBSERVER as usize];
                    p.body.hp = p.body.hp_max / 2;
                })
            },
            probe: None,
            observed: None,
        },
        Pair {
            id: "nerve-within-a-band",
            scenario: "A33",
            contracts: &["INF-02", "INF-06"],
            kind: Hidden,
            secret: sb("authorized-perception", "perceiver", "within-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| nerve_pair(w, 0, 2),
            probe: None,
            observed: None,
        },
        Pair {
            id: "nerve-across-a-band",
            scenario: "A33",
            contracts: &["INF-02", "INF-06"],
            kind: Control,
            secret: sb("authorized-perception", "perceiver", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| nerve_pair(w, 0, 3),
            probe: None,
            observed: None,
        },
        Pair {
            id: "unnoticed-theft-doer-to-a-bystander",
            scenario: "A47",
            contracts: &["INF-02", "INF-03"],
            kind: Hidden,
            secret: s("sourced-belief", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| (theft(w, 0, 1), theft(w, 3, 1)),
            probe: None,
            observed: None,
        },
        Pair {
            id: "unnoticed-theft-doer-to-the-victim",
            scenario: "A47",
            contracts: &["INF-02", "INF-03"],
            kind: Hidden,
            secret: s("sourced-belief", "stranger", "beyond-band", false),
            observer: 1,
            wakes: 3,
            build: |w| (theft(w, 0, 1), theft(w, 3, 1)),
            probe: None,
            observed: None,
        },
        Pair {
            id: "noticed-theft-doer-to-a-witness",
            scenario: "A47",
            contracts: &["INF-02"],
            kind: Control,
            secret: s("authorized-perception", "perceiver", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| {
                let mut w = w.clone();
                Arc::make_mut(&mut w.content).crime.lift_notice = u16::MAX;
                let (a, b) = (theft(&w, 0, 1), theft(&w, 3, 1));
                assert!(
                    a.crimes.ledger[0].witnesses.contains(&PlayerId(OBSERVER))
                        && b.crimes.ledger[0].witnesses.contains(&PlayerId(OBSERVER)),
                    "the control's theft is noticed by the observer in both worlds"
                );
                (a, b)
            },
            probe: None,
            observed: None,
        },
        Pair {
            id: "unheard-telling-to-a-bystander",
            scenario: "A33",
            contracts: &["INF-02", "INF-08"],
            kind: Hidden,
            secret: s("explicitly-shared", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| telling(w, 5, 6),
            probe: None,
            observed: None,
        },
        Pair {
            id: "telling-to-its-hearer",
            scenario: "A33",
            contracts: &["INF-02", "INF-08"],
            kind: Control,
            secret: s("explicitly-shared", "recipient", "beyond-band", false),
            observer: 6,
            wakes: 1,
            build: |w| telling(w, 5, 6),
            probe: None,
            observed: None,
        },
        Pair {
            id: "rumor-held-by-another",
            scenario: "A34",
            contracts: &["INF-04", "INF-02"],
            kind: Hidden,
            secret: s("sourced-belief", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| {
                let rumor = |value| {
                    let mut w = w.clone();
                    let held = belief(&w, FactName::Reputation, 6, value, 900);
                    w.players[5].beliefs.push(held);
                    w
                };
                (rumor(300), rumor(-300))
            },
            probe: None,
            observed: None,
        },
        Pair {
            id: "own-belief-against-the-truth",
            scenario: "A34",
            contracts: &["INF-04"],
            kind: Hidden,
            secret: s("privileged-diagnostic", "holder", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| {
                let mut w = w.clone();
                let held = belief(&w, FactName::BossFallen, 0, 0, 1000);
                w.players[OBSERVER as usize].beliefs.push(held);
                altered(&w, |b| b.bosses[0].fallen = Some((b.time, PlayerId(0))))
            },
            probe: None,
            observed: None,
        },
        Pair {
            id: "relationship-between-two-others",
            scenario: "A33",
            contracts: &["INF-02", "INF-04"],
            kind: Hidden,
            secret: s("remembered-observation", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| altered(w, |b| insert_tie(b, 5, 6)),
            probe: None,
            observed: None,
        },
        Pair {
            id: "boss-health-and-phase-unseen",
            scenario: "A32",
            contracts: &["INF-02", "INF-03", "INF-06"],
            kind: Hidden,
            secret: s("privileged-diagnostic", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| {
                altered(w, |b| {
                    let boss = &mut b.bosses[0];
                    boss.hp = boss.hp / 2 + 1;
                    boss.phase = boss.phase.wrapping_add(1);
                })
            },
            probe: None,
            observed: None,
        },
        Pair {
            id: "content-boss-phase-thresholds",
            scenario: "A33",
            contracts: &["INF-03"],
            kind: Hidden,
            secret: s("privileged-diagnostic", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| {
                altered(w, |b| {
                    for def in &mut Arc::make_mut(&mut b.content).bosses {
                        for phase in &mut def.phases {
                            phase.hp = phase.hp / 2 + 1;
                            phase.below_hp = Permille::new((i32::from(phase.below_hp.get()) / 2).max(1));
                        }
                    }
                })
            },
            probe: None,
            observed: None,
        },
        Pair {
            id: "refusal-with-another-purse",
            scenario: "A35",
            contracts: &["INF-07", "INF-02"],
            kind: Hidden,
            secret: s("own-state", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| altered(w, |b| b.players[5].wallet = 5000),
            probe: Some(|w| Turn {
                acts: vec![Act::Propose {
                    to: PlayerId(5),
                    proposal: gift_of_a_col(w, w.players[OBSERVER as usize].body.location),
                    via: None,
                }],
                action: rest(),
            }),
            observed: None,
        },
        Pair {
            id: "exchange-preflight-reads-recipient-purse",
            scenario: "A35",
            contracts: &["INF-07", "INF-02"],
            kind: Hidden,
            secret: s("own-state", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| {
                let mut poor = w.clone();
                let mut solvent = w.clone();
                poor.players[5].wallet = 0;
                solvent.players[5].wallet = 5000;
                (poor, solvent)
            },
            probe: Some(|w| Turn {
                acts: vec![Act::Propose {
                    to: PlayerId(5),
                    proposal: a2_protocol::Proposal::Exchange {
                        give: Bundle { goods: Vec::new() },
                        want: Bundle { goods: vec![Good::Col { amount: 1 }] },
                        at: w.players[OBSERVER as usize].body.location,
                        window: Window { start: w.time.plus_minutes(60), end: w.time.plus_minutes(600) },
                    },
                    via: None,
                }],
                action: rest(),
            }),
            observed: Some("INF-07: Exchange preflight reports whether its recipient has the requested Col before the recipient answers; observed behavior, authorization remains open"),
        },
        Pair {
            id: "refusal-with-own-purse",
            scenario: "A35",
            contracts: &["INF-07", "INF-02"],
            kind: Control,
            secret: s("own-state", "holder", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| {
                let mut poor = w.clone();
                let mut solvent = w.clone();
                poor.players[OBSERVER as usize].wallet = 0;
                solvent.players[OBSERVER as usize].wallet = 1;
                (poor, solvent)
            },
            probe: Some(|w| Turn {
                acts: vec![Act::Propose {
                    to: PlayerId(5),
                    proposal: gift_of_a_col(w, w.players[OBSERVER as usize].body.location),
                    via: None,
                }],
                action: rest(),
            }),
            observed: None,
        },
        Pair {
            id: "proposal-to-another",
            scenario: "A44",
            contracts: &["INF-02", "INF-11"],
            kind: Hidden,
            secret: s("explicitly-shared", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| proposal_to(w, 5, 3),
            probe: None,
            observed: None,
        },
        Pair {
            id: "proposal-to-its-recipient",
            scenario: "A44",
            contracts: &["INF-02", "INF-11"],
            kind: Control,
            secret: s("explicitly-shared", "recipient", "beyond-band", false),
            observer: 3,
            wakes: 1,
            build: |w| proposal_to(w, 5, 3),
            probe: None,
            observed: None,
        },
        Pair {
            id: "announce-raid-for-a-fallen-boss",
            scenario: "A35",
            contracts: &["INF-07"],
            kind: Hidden,
            secret: s("privileged-diagnostic", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 1,
            build: |w| altered(w, |b| b.bosses[0].fallen = Some((b.time, PlayerId(0)))),
            probe: Some(|w| {
                let at = w.players[OBSERVER as usize].body.location;
                Turn {
                    acts: vec![Act::AnnounceRaid {
                        boss: BossId(0),
                        at,
                        window: Window { start: w.time.plus_minutes(60), end: w.time.plus_minutes(240) },
                    }],
                    action: rest(),
                }
            }),
            observed: Some("I-F03: AnnounceRaid names a fallen boss to whoever tries (social.rs:725); recorded as a policy question, the code says the attempt is told"),
        },
        Pair {
            id: "answers-toward-a-third-party",
            scenario: "A50",
            contracts: &["INF-02", "INF-13"],
            kind: Hidden,
            secret: s("remembered-observation", "stranger", "beyond-band", false),
            observer: 1,
            wakes: 3,
            build: |w| answers_pair(w, false),
            probe: None,
            observed: None,
        },
        Pair {
            id: "answers-given-to-the-observer",
            scenario: "A50",
            contracts: &["INF-02", "INF-13"],
            kind: Control,
            secret: s("remembered-observation", "holder", "beyond-band", false),
            observer: 1,
            wakes: 1,
            build: |w| answers_pair(w, true),
            probe: None,
            observed: None,
        },
        Pair {
            id: "real-knowledge-behind-a-presumption",
            scenario: "A49",
            contracts: &["INF-03", "INF-13"],
            kind: Hidden,
            secret: s("sourced-belief", "stranger", "beyond-band", false),
            observer: 1,
            wakes: 3,
            build: |w| presumption_pair(w, false),
            probe: None,
            observed: None,
        },
        Pair {
            id: "the-presumption-itself",
            scenario: "A49",
            contracts: &["INF-13"],
            kind: Control,
            secret: s("sourced-belief", "holder", "beyond-band", false),
            observer: 1,
            wakes: 1,
            build: |w| presumption_pair(w, true),
            probe: None,
            observed: None,
        },
    ]
}

/// The index of `from`'s tie with `to`, made if there is none.
fn ensure_tie(world: &mut World, from: u32, to: u32) -> usize {
    let held = &world.players[from as usize].relations;
    if held.binary_search_by_key(&PlayerId(to), |t| t.to).is_err() {
        insert_tie(world, from, to);
    }
    world.players[from as usize].relations.binary_search_by_key(&PlayerId(to), |t| t.to).expect("the tie was made")
}

fn insert_tie(world: &mut World, from: u32, to: u32) {
    use a2_model::state::Relationship;
    let tie = Relationship {
        reliability: [0; 4],
        routine_kept: 0,
        routine_broken: 0,
        fights: 0,
        to: PlayerId(to),
        familiarity: Permille::new(800),
        trust: a2_base::Signed::new(300),
        affinity: a2_base::Signed::new(400),
        respect: Permille::new(500),
        friend: true,
        last_contact: 0,
        memories: Vec::new(),
        seen: None,
        dead: false,
        occupation: None,
        presumed: Vec::new(),
        answers: Default::default(),
    };
    let held = &mut world.players[from as usize].relations;
    match held.binary_search_by_key(&tie.to, |t| t.to) {
        Ok(at) => held[at] = tie,
        Err(at) => held.insert(at, tie),
    }
}

// ---------------------------------------------------------------------------------------
// Running a pair

fn view(world: &World, observer: PlayerId) -> Value {
    serde_json::to_value(world.observe(observer)).expect("an observation serializes")
}

fn turn_value(turn: &Turn) -> Value {
    serde_json::to_value(turn).expect("a turn serializes")
}

/// The observer's views of both worlds as they are built, before anyone acts: authorized-state
/// equivalence of the two states, not of what the others go on to do.
fn compare_static(a: &World, b: &World, observer: u32) -> (Option<usize>, Vec<String>, String) {
    let who = PlayerId(observer);
    let (oa, ob) = (view(a, who), view(b, who));
    let mut surfaces = Vec::new();
    if let (Value::Object(ma), Value::Object(mb)) = (&oa, &ob) {
        for (key, va) in ma {
            if mb.get(key) != Some(va) {
                surfaces.push(format!("observation.{key}"));
            }
        }
    }
    let (obs_a, obs_b) = (a.observe(who), b.observe(who));
    if turn_value(&a2_agent::decide(&obs_a, &a.content)) != turn_value(&a2_agent::decide(&obs_b, &b.content)) {
        surfaces.push("decision".into());
    }
    (if surfaces.is_empty() { None } else { Some(0) }, surfaces, String::new())
}

/// The observer's views of both worlds at each wake, compared by surface. Returns the first
/// wake at which anything differed and the surfaces that did; the deterministic native
/// decision is compared on the owned observation of each world.
fn compare_wakes(
    mut a: World,
    mut b: World,
    observer: u32,
    wakes: usize,
    probe: Option<fn(&World) -> Turn>,
) -> (Option<usize>, Vec<String>, String) {
    let who = PlayerId(observer);
    for w in [&mut a, &mut b] {
        w.players[who.index()].controller = Controller::External(0);
    }
    for wake in 0..wakes {
        let (left, right) = (a.advance_until_external(), b.advance_until_external());
        if left != Some(who) || right != Some(who) {
            if left != right {
                return (Some(wake), vec!["schedule".into()], format!("who woke: {left:?} against {right:?}"));
            }
            return (None, Vec::new(), "the observer did not wake again".into());
        }
        let (oa, ob) = (view(&a, who), view(&b, who));
        let mut surfaces = Vec::new();
        if let (Value::Object(ma), Value::Object(mb)) = (&oa, &ob) {
            for (key, va) in ma {
                if mb.get(key) != Some(va) {
                    surfaces.push(format!("observation.{key}"));
                }
            }
        }
        let (obs_a, obs_b) = (a.observe(who), b.observe(who));
        let (ta, tb) = (a2_agent::decide(&obs_a, &a.content), a2_agent::decide(&obs_b, &b.content));
        if turn_value(&ta) != turn_value(&tb) {
            surfaces.push("decision".into());
        }
        if let Some(probe) = probe {
            let (mut pa, mut pb) = (a.clone(), b.clone());
            let (ra, rb) = (pa.apply(who, probe(&a)), pb.apply(who, probe(&b)));
            if serde_json::to_value(&ra).unwrap() != serde_json::to_value(&rb).unwrap() {
                surfaces.push("report".into());
            }
        }
        if !surfaces.is_empty() {
            return (Some(wake), surfaces, String::new());
        }
        a.apply(who, ta.clone());
        b.apply(who, ta);
    }
    (None, Vec::new(), String::new())
}

// ---------------------------------------------------------------------------------------
// Battle information surfaces

/// A minimal real battle pack that exposes the same channels used by perception and
/// target selection. Its two-part anatomy also lets paired cases probe part rejection.
pub(super) fn information_battle_pack(cooldown: u32) -> BattlePack {
    let ability = |name: &str, target, intent, reach, cooldown, recovery| BattleAbilityDef {
        name: name.to_string(),
        target,
        intents: vec![intent],
        reach,
        cooldown,
        recovery,
        aimable: true,
        ..Default::default()
    };
    BattlePack {
        rules: BattleRules {
            rate_min: 1,
            rate_max: 2000,
            upkeep_ticks: 10,
            opening_ticks: 1,
            health_bands: 4,
            ..Default::default()
        },
        core: Core {
            vitality: BattleGaugeId(0),
            rate: BattleStatId(0),
            wait: BattleAbilityId(0),
            ..Default::default()
        },
        capacities: vec!["vision".to_string(), "hearing".to_string()],
        stats: vec![StatDef { base: 1000, min: 1, max: 2000, ..Default::default() }],
        stat_order: vec![BattleStatId(0)],
        gauges: vec![GaugeDef { max_base: 1000, start: 1000, ..Default::default() }],
        bodies: vec![BodyPlanDef {
            parts: vec![
                PartDef {
                    name: "trunk".to_string(),
                    weight: 1,
                    integrity: 1000,
                    vital_share: 1000,
                    capacities: vec![(BattleCapacityId(0), 1000), (BattleCapacityId(1), 1000)],
                    ..Default::default()
                },
                PartDef {
                    name: "limb".to_string(),
                    parent: Some(BattlePartId(0)),
                    weight: 1,
                    integrity: 1000,
                    ..Default::default()
                },
            ],
            capacity_full: vec![1000, 1000],
            engage: 3,
            ..Default::default()
        }],
        species: vec![SpeciesDef { body: BattleBodyPlanId(0), abilities: vec![BattleAbilityId(1)], ..Default::default() }],
        abilities: vec![
            ability("wait", TargetKind::Own, IntentKind::Idle, None, 0, 0),
            ability("strike", TargetKind::Enemy, IntentKind::Damage, Some(2), cooldown, 10),
        ],
        statuses: vec![
            StatusDef { name: "blinded".to_string(), duration: 1000, ..Default::default() },
            StatusDef { name: "deaf".to_string(), duration: 1000, impairs: vec![(BattleCapacityId(1), 1000)], ..Default::default() },
        ],
        doctrines: vec![DoctrineDef::default()],
        ..Default::default()
    }
}

pub(super) fn information_battle_setup(blind: bool, deaf: bool, enemy_health: i32, enemy_part_gone: bool) -> Setup {
    let statuses = |is_viewer: bool| {
        let mut result = Vec::new();
        if is_viewer && blind { result.push((BattleStatusId(0), 1)); }
        if is_viewer && deaf { result.push((BattleStatusId(1), 1)); }
        result
    };
    let injury = enemy_part_gone.then_some(Injury {
        id: a2_battle::ids::InjuryInstanceId(0),
        origin: None,
        origin_event: None,
        bled: 0,
        condition: Condition::Gone,
        damage: 1000,
        detached: true,
        care: 0,
        part: BattlePartId(1),
        wound: None,
        severity: 0,
        permanent: true,
        treated: true,
        prosthetic: None,
    });
    Setup {
        seed: 41,
        limits: Limits { max_events: 1000, max_ticks: 1000 },
        arena: Arena { bands: 2, ..Default::default() },
        sides: vec![
            SideSetup { id: BattleSideId(0), objective: Objective::Kill, orders: Vec::new() },
            SideSetup { id: BattleSideId(1), objective: Objective::Kill, orders: Vec::new() },
        ],
        combatants: (0..2).map(|raw| {
            let viewer = raw == 0;
            CombatantSetup {
                initial_life: None,
                stabilized_ticks: 0,
                damage_origin: None,
                origins: Vec::new(),
                next_injury: 0,
                order_scope: Default::default(),
                orders: Vec::new(),
                company: None,
                id: BattleActorId(raw),
                side: BattleSideId(u8::from(!viewer)),
                species: BattleSpeciesId(0),
                body: BattleBodyPlanId(0),
                attributes: Vec::new(),
                build: Default::default(),
                equipment: Vec::new(),
                consumables: Vec::new(),
                qualities: Vec::new(),
                injuries: if !viewer { injury.into_iter().collect() } else { Vec::new() },
                start_shares: if !viewer { vec![(BattleGaugeId(0), enemy_health)] } else { Vec::new() },
                start_gauges: Vec::new(),
                start_statuses: statuses(viewer),
                knowledge: Vec::new(),
                bonds: Vec::new(),
                nerve: None,
                doctrine: a2_battle::ids::DoctrineId(0),
                placement: Placement { band: raw as u8, slot: 0, ..Default::default() },
                leader: false,
                retreat_below: 0,
                potion_below: 0,
            }
        }).collect(),
        script: Vec::new(),
        opening: None,
    }
}

pub(super) fn first_battle_request(battle: &mut Battle<'_>) -> Result<a2_battle::ChoiceRequest, String> {
    match battle.advance() {
        Step::Need(request) => Ok(request),
        Step::Done(_) => Err("battle ended before presenting a choice".to_string()),
    }
}

fn submit_battle_choice(battle: &mut Battle<'_>, request: &a2_battle::ChoiceRequest, ability: BattleAbilityId, target: Option<BattleActorId>) -> Result<(), String> {
    let selected = request.view.legal.iter()
        .find(|choice| choice.ability == ability && choice.target == target)
        .ok_or_else(|| format!("choice {ability:?} for {target:?} was not offered"))?;
    let targets = target.map_or(TargetSpec::SelfOnly, |actor| TargetSpec::Actors(vec![actor]));
    battle.submit(request.actor, BattleActionIntent {
        instance: selected.instance,
        generation: selected.generation,
        ability: selected.ability,
        targets,
        aim: None,
        stance: None,
    }).map_err(|reject| format!("choice was rejected: {reject:?}"))
}

fn request_for(battle: &mut Battle<'_>, actor: BattleActorId) -> Result<a2_battle::ChoiceRequest, String> {
    for _ in 0..16 {
        let request = first_battle_request(battle)?;
        if request.actor == actor { return Ok(request); }
        let ability = BattleAbilityId(0);
        let selected = request.view.legal.iter()
            .find(|choice| choice.ability == ability && choice.target.is_none())
            .or_else(|| request.view.legal.first())
            .ok_or_else(|| format!("actor {:?} was offered no choice", request.actor))?;
        let target = selected.target;
        submit_battle_choice(battle, &request, selected.ability, target)?;
    }
    Err(format!("actor {actor:?} did not receive a choice within 16 advances"))
}

fn part_rejection(battle: &mut Battle<'_>, request: &a2_battle::ChoiceRequest) -> Result<Reject, String> {
    let target = BattleActorId(1);
    let selected = request.view.legal.iter()
        .find(|choice| choice.ability == BattleAbilityId(1) && choice.target == Some(target))
        .ok_or_else(|| "the unseen enemy was not offered as a target".to_string())?;
    let intent = BattleActionIntent {
        instance: selected.instance,
        generation: selected.generation,
        ability: selected.ability,
        targets: TargetSpec::Part { actor: target, part: BattlePartId(1) },
        aim: None,
        stance: None,
    };
    match battle.submit(request.actor, intent) {
        Err(reject) => Ok(reject),
        Ok(()) => Err("part intent was accepted instead of rejected".to_string()),
    }
}

fn battle_pair_outcome(id: &str, scenario: &str, hidden: bool, a: &mut Battle<'_>, request_a: &a2_battle::ChoiceRequest, b: &mut Battle<'_>, request_b: &a2_battle::ChoiceRequest) -> Outcome {
    let contracts = if hidden { &["INF-05", "INF-06"][..] } else { &["INF-05"][..] };
    let mut out = outcome(id, scenario, contracts, if hidden { "conformance" } else { "positive-control" });
    let view_equal = request_a.view == request_b.view;
    out.expectation = if hidden { "equal view and PartHidden rejection" } else { "visible health differs" }.to_string();
    let (rejection_a, rejection_b) = if hidden {
        let left = part_rejection(a, request_a);
        let right = part_rejection(b, request_b);
        out.observed = format!("view {}, reject {left:?}/{right:?}", if view_equal { "equal" } else { "differs" });
        (Some(left), Some(right))
    } else {
        out.observed = format!("view {}", if view_equal { "equal" } else { "differs" });
        (None, None)
    };
    if !view_equal { out.surfaces.push("BattleRequest.view".to_string()); }
    if hidden {
        if rejection_a != rejection_b { out.surfaces.push("Battle::submit Reject".to_string()); }
        let exact_hidden_rejection = rejection_a == Some(Ok(Reject::IllegalIntent(a2_battle::LegalityReason::PartHidden)))
            && rejection_b == Some(Ok(Reject::IllegalIntent(a2_battle::LegalityReason::PartHidden)));
        if !view_equal || !exact_hidden_rejection {
            out.status = "fail";
            out.detector = Some("battle-hidden-state-crosses-view-or-rejection");
            out.note = format!("rejections {rejection_a:?}/{rejection_b:?}");
        }
    } else if view_equal || request_a.view.enemies.iter().find(|enemy| enemy.id == BattleActorId(1)).map(|enemy| enemy.health)
        == request_b.view.enemies.iter().find(|enemy| enemy.id == BattleActorId(1)).map(|enemy| enemy.health) {
        out.status = "fail";
        out.detector = Some("visible-health-control-did-not-move");
    } else {
        out.surfaces.push("BattleRequest.view.enemies.health".to_string());
    }
    out
}

fn battle_information_cases() -> Vec<Outcome> {
    let mut cases = Vec::new();
    for (id, health_a, health_b, gone_a, gone_b) in [
        (BATTLE_INFO_CASE_IDS[0], 1000, 400, false, false),
        (BATTLE_INFO_CASE_IDS[1], 1000, 1000, false, true),
    ] {
        let pack = information_battle_pack(0);
        let setup_a = information_battle_setup(true, false, health_a, gone_a);
        let setup_b = information_battle_setup(true, false, health_b, gone_b);
        let (mut a, mut b) = (
            Battle::try_new(&pack, &setup_a, Recorder::Log).expect("the information fixture is valid"),
            Battle::try_new(&pack, &setup_b, Recorder::Log).expect("the paired information fixture is valid"),
        );
        let (request_a, request_b) = (first_battle_request(&mut a).expect("left fixture awaits a choice"), first_battle_request(&mut b).expect("right fixture awaits a choice"));
        cases.push(battle_pair_outcome(id, "A33", true, &mut a, &request_a, &mut b, &request_b));
    }

    let pack_a = information_battle_pack(0);
    let pack_b = information_battle_pack(12);
    let setup = information_battle_setup(true, false, 1000, false);
    let (mut a, mut b) = (
        Battle::try_new(&pack_a, &setup, Recorder::Log).expect("the left cooldown fixture is valid"),
        Battle::try_new(&pack_b, &setup, Recorder::Log).expect("the right cooldown fixture is valid"),
    );
    let (first_a, first_b) = (first_battle_request(&mut a).expect("left fixture awaits a choice"), first_battle_request(&mut b).expect("right fixture awaits a choice"));
    if first_a.actor != BattleActorId(0) || first_b.actor != BattleActorId(0) {
        let mut out = outcome(BATTLE_INFO_CASE_IDS[2], "A33", &["INF-05", "INF-06"], "conformance");
        out.status = "fail";
        out.detector = Some("fixture-viewer-did-not-open");
        out.note = format!("first actors {:?}/{:?}", first_a.actor, first_b.actor);
        cases.push(out);
    } else {
        let steps = (|| -> Result<_, String> {
            submit_battle_choice(&mut a, &first_a, BattleAbilityId(0), None)?;
            submit_battle_choice(&mut b, &first_b, BattleAbilityId(0), None)?;
            let enemy_a = request_for(&mut a, BattleActorId(1))?;
            let enemy_b = request_for(&mut b, BattleActorId(1))?;
            submit_battle_choice(&mut a, &enemy_a, BattleAbilityId(1), Some(BattleActorId(0)))?;
            submit_battle_choice(&mut b, &enemy_b, BattleAbilityId(1), Some(BattleActorId(0)))?;
            let observer_a = request_for(&mut a, BattleActorId(0))?;
            let observer_b = request_for(&mut b, BattleActorId(0))?;
            let ready_a = a.state().actors[1].abilities.iter().find(|known| known.ability == BattleAbilityId(1)).map(|known| known.ready_at);
            let ready_b = b.state().actors[1].abilities.iter().find(|known| known.ability == BattleAbilityId(1)).map(|known| known.ready_at);
            Ok((observer_a, observer_b, ready_a, ready_b))
        })();
        match steps {
            Ok((request_a, request_b, ready_a, ready_b)) => {
                let mut out = battle_pair_outcome(BATTLE_INFO_CASE_IDS[2], "A33", true, &mut a, &request_a, &mut b, &request_b);
                out.note = format!("enemy ability ready_at {ready_a:?}/{ready_b:?}");
                if ready_a == ready_b {
                    out.status = "fail";
                    out.detector = Some("cooldown-pair-did-not-differ");
                }
                cases.push(out);
            }
            Err(e) => {
                let mut out = outcome(BATTLE_INFO_CASE_IDS[2], "A33", &["INF-05", "INF-06"], "conformance");
                out.status = "integrity-failure";
                out.detector = Some("battle-fixture-integrity");
                out.note = e;
                cases.push(out);
            }
        }
    }

    let pack = information_battle_pack(0);
    let visible_a = information_battle_setup(false, false, 1000, false);
    let visible_b = information_battle_setup(false, false, 400, false);
    let (mut a, mut b) = (
        Battle::try_new(&pack, &visible_a, Recorder::Log).expect("the visible control is valid"),
        Battle::try_new(&pack, &visible_b, Recorder::Log).expect("the visible control pair is valid"),
    );
    let (request_a, request_b) = (first_battle_request(&mut a).expect("visible control awaits a choice"), first_battle_request(&mut b).expect("visible control pair awaits a choice"));
    cases.push(battle_pair_outcome(BATTLE_INFO_CASE_IDS[3], "A33", false, &mut a, &request_a, &mut b, &request_b));

    let pack = information_battle_pack(0);
    let hearing_setup = information_battle_setup(true, false, 1000, false);
    let deaf_setup = information_battle_setup(true, true, 1000, false);
    let (mut hearing, mut deaf) = (
        Battle::try_new(&pack, &hearing_setup, Recorder::Log).expect("the hearing fixture is valid"),
        Battle::try_new(&pack, &deaf_setup, Recorder::Log).expect("the hearing-loss control is valid"),
    );
    let (heard, unheard) = (first_battle_request(&mut hearing).expect("hearing fixture awaits a choice"), first_battle_request(&mut deaf).expect("hearing-loss fixture awaits a choice"));
    let heard_target = heard.view.enemies.iter().find(|enemy| enemy.id == BattleActorId(1));
    let heard_offered = heard.view.legal.iter().any(|choice| choice.target == Some(BattleActorId(1)));
    let unheard_target = unheard.view.enemies.iter().any(|enemy| enemy.id == BattleActorId(1));
    let unheard_offered = unheard.view.legal.iter().any(|choice| choice.target == Some(BattleActorId(1)));
    let mut out = outcome(BATTLE_INFO_CASE_IDS[4], "A36", &["INF-05", "INF-06"], "conformance");
    out.expectation = "hearing detects at distance one, retains side/species/threat, blindness withholds visual detail, and hearing loss removes the target".to_string();
    out.observed = format!("heard {:?}, offered {heard_offered}; deaf present {unheard_target}, offered {unheard_offered}", heard_target.map(|target| (target.side, target.species, target.threat, target.visible, target.distance, target.health, target.life)));
    if heard_target.is_none() || !heard_offered || heard_target.is_some_and(|target| target.side != BattleSideId(1) || target.species != BattleSpeciesId(0) || target.threat != 0 || target.visible || target.distance != u8::MAX || target.health != 0 || target.life.is_some()) || unheard_target || unheard_offered {
        out.status = "fail";
        out.detector = Some("sensory-channel-or-legal-target-policy-differs");
    } else {
        out.surfaces.extend(["CombatView.enemies".to_string(), "CombatView.legal".to_string()]);
    }
    cases.push(out);
    cases
}

fn answer_for(oracle: &Oracle, s: Secret) -> Result<bool, String> {
    oracle.must_agree(s)
}

fn run_pair(base: &World, p: &Pair, oracle: &Oracle) -> Outcome {
    let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (a, b) = (p.build)(base);
        compare_wakes(a, b, p.observer, p.wakes, p.probe)
    }));
    let mut out = Outcome {
        id: p.id.to_string(),
        scenario: p.scenario.to_string(),
        contracts: p.contracts.iter().map(|c| c.to_string()).collect(),
        kind: if p.kind == Kind::Hidden { "hidden-secret" } else { "positive-control" },
        expectation: String::new(),
        observed: String::new(),
        surfaces: Vec::new(),
        status: "pass",
        detector: None,
        note: String::new(),
    };
    let must_agree = match answer_for(oracle, p.secret) {
        Ok(v) => v,
        Err(e) => {
            out.status = "fail";
            out.detector = Some("oracle-unavailable");
            out.note = e;
            return out;
        }
    };
    out.expectation = if must_agree { "agree" } else { "may-differ" }.to_string();
    let (wake, surfaces, note) = match attempt {
        Ok(r) => r,
        Err(payload) => {
            out.status = "integrity-failure";
            out.detector = Some("integrity-failure");
            out.note = super::panic_message(payload.as_ref());
            return out;
        }
    };
    let differs = wake.is_some();
    out.observed = if differs { "differs" } else { "equal" }.to_string();
    out.surfaces = surfaces;
    out.note = note;
    match (p.kind, must_agree, differs) {
        (Kind::Hidden, true, true) => match p.observed {
            Some(reference) => {
                out.status = "observed-divergence";
                out.note = format!("{reference}; first at wake {}", wake.unwrap_or(0));
            }
            None => {
                out.status = "fail";
                out.detector = Some("paired-view-differs");
            }
        },
        (Kind::Hidden, false, _) => {
            out.status = "fail";
            out.detector = Some("nominated-secret-is-authorized");
        }
        (Kind::Control, true, _) => {
            out.status = "fail";
            out.detector = Some("control-is-not-authorized");
        }
        (Kind::Control, false, false) => {
            out.status = "fail";
            out.detector = Some("control-did-not-move");
        }
        _ => {}
    }
    out
}

// ---------------------------------------------------------------------------------------
// The oracle

struct Oracle {
    path: PathBuf,
}

impl Oracle {
    fn ask(&self, name: &str, args: &str) -> Result<Value, String> {
        let line = format!(
            r#"{{"v":1,"id":"info","profile":"reference-v1","op":{{"{name}":{args}}}}}"#
        );
        let (lines, code) = crate::oracle::exchange(&self.path, &[line])?;
        let first = lines.first().ok_or("the oracle answered nothing")?;
        let v: Value = serde_json::from_str(first).map_err(|e| format!("oracle reply: {e}: {first}"))?;
        if code != 0 {
            return Err(format!("oracle exited {code}: {first}"));
        }
        v["result"]["applied"].as_object().map(|_| v["result"]["applied"].clone()).ok_or_else(|| format!("oracle did not apply: {first}"))
    }

    fn must_agree(&self, s: Secret) -> Result<bool, String> {
        let args = format!(
            r#"{{"change":"{}","class":"{}","disclosed":{},"precision":"{}","relation":"{}"}}"#,
            s.change, s.class, s.disclosed, s.precision, s.relation
        );
        self.ask("info-expect", &args)?["must-agree"].as_bool().ok_or_else(|| "no must-agree".to_string())
    }

    fn held_as_act(&self, basis: &str) -> Result<bool, String> {
        self.ask("info-held-as-act", &format!(r#"{{"basis":"{basis}"}}"#))?["held-as-act"]
            .as_bool()
            .ok_or_else(|| "no held-as-act".to_string())
    }

    fn evidence(&self, roots: &[u32]) -> Result<u64, String> {
        let list = roots.iter().map(|r| format!("\"{r}\"")).collect::<Vec<_>>().join(",");
        let reply = self.ask("info-evidence", &format!(r#"{{"roots":[{list}]}}"#))?;
        reply["count"].as_u64().ok_or_else(|| "no count".to_string())
    }
}

// ---------------------------------------------------------------------------------------
// Conformance cases that are not world pairs

fn outcome(id: &str, scenario: &str, contracts: &[&str], kind: &'static str) -> Outcome {
    Outcome {
        id: id.to_string(),
        scenario: scenario.to_string(),
        contracts: contracts.iter().map(|c| c.to_string()).collect(),
        kind,
        expectation: String::new(),
        observed: String::new(),
        surfaces: Vec::new(),
        status: "pass",
        detector: None,
        note: String::new(),
    }
}

fn incident(world: &World, doer: u32, target: u32, root: u32) -> Incident {
    let kind = world.content.incidents.iter().find(|k| k.name == "stole").expect("the pack has `stole`").id;
    Incident {
        kind,
        doer: PlayerId(doer),
        target: Some(PlayerId(target)),
        day: world.time.day(),
        place: None,
        source: IncidentSource::Told { by: PlayerId(root) },
        evidence: EvidenceStatus {
            known_origin: Some(EvidenceId { actor: PlayerId(root), at: SimTime::ZERO }),
            ..Default::default()
        },
        confidence: Permille::new(700),
        hops: 1,
        learned: world.time,
        status: IncidentStatus::Held,
    }
}

/// INF-13: copies of one root are one piece of evidence. Production's store is fed arrivals
/// of one act from the listed roots; the model counts the same roots.
fn evidence_case(world: &World, oracle: &Oracle) -> Vec<Outcome> {
    let sequences: [&[u32]; 6] =
        [&[7], &[7, 7], &[7, 9], &[7, 9, 7], &[7, 7, 9, 9, 7], &[1, 2, 3, 4, 5, 6]];
    let mut results = Vec::new();
    for (n, roots) in sequences.into_iter().enumerate() {
        let mut out = outcome(EVIDENCE_CASE_IDS[n], "A48", &["INF-13", "INF-04"], "conformance");
        let content = &world.content;
        let mut store = IncidentStore::default();
        let relations = [];
        let keeping = Keeping {
            limit: usize::from(content.tuning.incident_limit),
            kinds: &content.incidents,
            today: world.time.day(),
            holder: PlayerId(3),
            relations: &relations,
        };
        let mut kept = Vec::new();
        for root in roots {
            // The same delivery's `received` differs by mouth: a root told by another is still one root.
            let mut arrival = incident(world, 6, 1, *root);
            arrival.source = IncidentSource::Told { by: PlayerId(4 + (kept.len() as u32 % 2)) };
            kept.push(store.take_in(arrival, None, &keeping));
        }
        let held = store.held();
        let pieces = held.first().map_or(0, |i| {
            u64::from(i.evidence.known_origin.is_some()) + i.evidence.support.iter().flatten().count() as u64
        });
        let expected = oracle.evidence(roots);
        out.observed = format!("{pieces} pieces in {} incident(s)", held.len());
        match expected {
            Ok(count) => {
                out.expectation = format!("{count} pieces");
                if count != pieces || held.len() != 1 {
                    out.status = "fail";
                    out.detector = Some("evidence-count-differs");
                }
            }
            Err(e) => {
                out.status = "fail";
                out.detector = Some("oracle-unavailable");
                out.note = e;
            }
        }
        let _ = kept.iter().all(|k| *k != Kept::Dropped);
        results.push(out);
    }
    results
}

/// Belief provenance is projected through the authored item's author lookup. A printed source
/// with no author becomes observed, while an authored guide keeps both its author and item id.
fn book_belief_source_case(world: &World) -> Outcome {
    let mut out = outcome(BOOK_BELIEF_SOURCE_CASE_ID, "A34", &["INF-04"], "conformance");
    let mut w = world.clone();
    let reader = PlayerId(OBSERVER);
    let authored = ItemId(u32::try_from(w.items.len()).expect("item index fits"));
    let printed = ItemId(authored.0 + 1);
    for (id, author) in [(authored, Some(PlayerId(4))), (printed, None)] {
        w.items.push(ItemInstance {
            id,
            kind: ItemKindId(0),
            owner: ItemOwner::Player(reader),
            plus: 0,
            durability: 0,
            created: w.time,
            maker: None,
            owners: vec![reader],
            upgrades: Vec::new(),
            kills: 0,
            facts: Vec::new(),
            author,
            mended: None,
            won: None,
            grade: 0,
        });
    }
    let mut from_guide = belief(&w, FactName::Reputation, 6, 320, 800);
    from_guide.source = Source::Book(authored);
    let mut from_print = belief(&w, FactName::Reputation, 7, 160, 600);
    from_print.source = Source::Book(printed);
    w.players[reader.index()].beliefs.extend([from_guide, from_print]);
    let view = w.observe(reader);
    let source_for = |subject| view.beliefs.iter().find(|known| known.fact.a == subject).map(|known| &known.source);
    let author_kept = matches!(source_for(6), Some(BeliefSource::Guide { author, item }) if *author == PlayerId(4) && *item == authored);
    let authorless_is_observed = matches!(source_for(7), Some(BeliefSource::Observed));
    out.expectation = "authored book maps to Guide(author,item); authorless book maps to Observed".to_string();
    out.observed = format!("authored={author_kept}, authorless={authorless_is_observed}");
    if !author_kept || !authorless_is_observed {
        out.status = "fail";
        out.detector = Some("book-source-projection-differs");
    } else {
        out.surfaces.push("Observation.beliefs.source".to_string());
    }
    out
}

/// INF-13: a told incident is the teller's claim, not the act. A person is told of an act
/// they did not see; the engine's standing of what they hold is compared with the model's.
fn held_as_act_case(world: &World, oracle: &Oracle) -> Outcome {
    let mut out = outcome(HELD_AS_ACT_CASE_ID, "A48", &["INF-13"], "conformance");
    let (teller, hearer, thief, victim, framed) = (PlayerId(2), PlayerId(5), PlayerId(3), PlayerId(4), PlayerId(6));
    let mut w = world.clone();
    let seen = Incident {
        source: IncidentSource::Saw,
        evidence: EvidenceStatus {
            known_origin: Some(EvidenceId { actor: teller, at: w.time }),
            observed_at: Some(w.time),
            ..Default::default()
        },
        confidence: Permille::ONE,
        hops: 0,
        ..incident(&w, thief.0, victim.0, teller.0)
    };
    let content = w.content.clone();
    let keeping = Keeping {
        limit: usize::from(content.tuning.incident_limit),
        kinds: &content.incidents,
        today: w.time.day(),
        holder: teller,
        relations: &[],
    };
    w.players[teller.index()].incidents.take_in(seen.clone(), None, &keeping);
    let report = w.apply(
        teller,
        Turn {
            acts: vec![Act::Tell {
                to: hearer,
                facts: Vec::new(),
                incidents: vec![IncidentAssertion { incident: seen.reference(), doer: Some(framed) }],
                via: None,
            }],
            action: rest(),
        },
    );
    let held = w.observe(hearer).me.incidents;
    let Some(told) = held.iter().find(|i| i.kind == seen.kind && i.target == seen.target && i.day == seen.day) else {
        out.status = "fail";
        out.detector = Some("telling-did-not-arrive");
        out.note = format!("{report:?}");
        return out;
    };
    // The hearer keeps the teller's false name as a told claim, not the teller's sight as truth.
    let as_act = matches!(told.source, IncidentSource::TookPart | IncidentSource::Saw);
    out.observed = format!("teller-held doer {}; asserted doer {}; hearer-held doer {}; held-as-act {as_act} (source {:?})", thief.0, framed.0, told.doer.0, told.source);
    if told.doer != framed || as_act {
        out.status = "fail";
        out.detector = Some("told-claim-was-corrected-to-the-act");
        return out;
    }
    out.note = "the production Tell path preserves the explicit false doer in the hearer's claim; it does not replace it with the teller's saw incident".to_string();
    match oracle.held_as_act("told") {
        Ok(expected) => {
            out.expectation = format!("held-as-act {expected}");
            if expected != as_act {
                out.status = "fail";
                out.detector = Some("claim-held-as-act");
            }
        }
        Err(e) => {
            out.status = "fail";
            out.detector = Some("oracle-unavailable");
            out.note = e;
        }
    }
    out
}

/// INF-09: equal normalized commands get the same validation whoever controls the actor.
/// The same turns are applied to a native and an external controller's world; reports and
/// resulting observations are compared with the controller label masked.
fn controller_kind_case(world: &World) -> Outcome {
    let mut out = outcome(CONTROLLER_KIND_CASE_ID, "A37", &["INF-09"], "conformance");
    let me = PlayerId(OBSERVER);
    let town = world.players[me.index()].body.location;
    let turns = vec![
        Turn { acts: Vec::new(), action: rest() },
        Turn {
            acts: vec![Act::Buy { vendor: VendorId(u16::MAX), item: ItemKindId(0), qty: 1 }],
            action: rest(),
        },
        Turn {
            acts: vec![Act::AnnounceRaid {
                boss: BossId(0),
                at: town,
                window: Window { start: SimTime(1), end: SimTime(2) },
            }],
            action: rest(),
        },
        Turn { acts: vec![Act::Equip { item: ItemId(u32::MAX) }], action: rest() },
    ];
    let mut native = world.clone();
    let mut external = world.clone();
    external.players[me.index()].controller = Controller::External(0);
    for (n, turn) in turns.into_iter().enumerate() {
        let (a, b) = (native.apply(me, turn.clone()), external.apply(me, turn));
        let (ja, jb) = (serde_json::to_value(&a).unwrap(), serde_json::to_value(&b).unwrap());
        if ja != jb {
            out.status = "fail";
            out.detector = Some("validation-depends-on-controller-kind");
            out.note = format!("turn {n}: {ja} against {jb}");
            return out;
        }
        let (oa, ob) = (view(&native, me), view(&external, me));
        if oa != ob {
            out.status = "fail";
            out.detector = Some("validation-depends-on-controller-kind");
            out.note = format!("turn {n}: the resulting observations differ");
            return out;
        }
    }
    out.expectation = "equal".into();
    out.observed = "equal".into();
    out
}

/// INF-10: reading the observation, the journal and the native decision changes nothing the
/// causal future reads. Two copies advance in lockstep; one is read at every wake, the other
/// never. The worlds are compared by their snapshot with the non-causal tallies excluded.
fn reading_is_inert_case(world: &World) -> Outcome {
    let mut out = outcome(READING_INERT_CASE_ID, "A37", &["INF-10"], "conformance");
    let me = PlayerId(OBSERVER);
    let mut read = world.clone();
    let mut unread = world.clone();
    for w in [&mut read, &mut unread] {
        w.players[me.index()].controller = Controller::External(0);
    }
    for _ in 0..3 {
        let (a, b) = (read.advance_until_external(), unread.advance_until_external());
        if a != b {
            out.status = "fail";
            out.detector = Some("reading-changes-the-schedule");
            return out;
        }
        for person in 0..read.players.len() as u32 {
            let obs = read.observe(PlayerId(person));
            let _ = a2_agent::decide(&obs, &read.content);
            let _ = read.journal(PlayerId(person));
        }
        let turn = Turn { acts: Vec::new(), action: rest() };
        read.apply(me, turn.clone());
        unread.apply(me, turn);
    }
    // The tallies count decision work and are not read by the causal future.
    let (mut a, mut b) = (read, unread);
    b.tallies = a.tallies.clone();
    if a.snapshot() != b.snapshot() {
        out.status = "fail";
        out.detector = Some("reading-changes-the-world");
    }
    let _ = &mut a;
    out.expectation = "equal".into();
    out.observed = if out.status == "pass" { "equal" } else { "differs" }.into();
    out
}

/// INF-08: a journal reason that cites an event may cite only an event its reader knows. A
/// cited number is a pointer into the whole record. An event is known to its reader exactly
/// when the reader's own journal lists it, which is how the engine decides what to tell them.
fn journal_reasons_case(world: &World) -> Outcome {
    let mut out = outcome(JOURNAL_REASON_CASE_ID, "A35", &["INF-08", "INF-07"], "conformance");
    let mut w = world.clone();
    w.run_until(SimTime::ZERO.plus_minutes(a2_base::time::MINUTES_PER_DAY * 6));
    let (mut cited, mut unknown) = (0u32, 0u32);
    for person in 0..w.players.len() as u32 {
        let entries = w.journal(PlayerId(person));
        let known: std::collections::BTreeSet<_> = entries.iter().map(|e| e.event).collect();
        for entry in &entries {
            for reason in &entry.reasons {
                if let a2_protocol::ReasonRef::Event(event) = &reason.reference {
                    cited += 1;
                    unknown += u32::from(!known.contains(event));
                }
            }
        }
    }
    out.expectation = "every cited event is one the reader's journal lists".into();
    out.observed = format!("{unknown} of {cited} cited events are not in the reader's journal");
    if unknown != 0 {
        out.status = "fail";
        out.detector = Some("journal-reason-cites-an-unknown-event");
    }
    out
}


// ---------------------------------------------------------------------------------------
// The small-state exhaustive profile: every observer against every person's secret

/// The profile read from `corpus/paired/small-state.json`: observers 0..`people`, the same
/// people as the holders of the secret, and the secret kinds to change in turn.
struct Profile {
    people: u32,
    secrets: Vec<String>,
}

fn read_profile(root: &Path) -> Result<Profile, String> {
    let path = root.join("verification/corpus/paired/small-state.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?)
        .map_err(|e| e.to_string())?;
    Ok(Profile {
        people: u32::try_from(v["people"].as_u64().ok_or("people")?).map_err(|e| e.to_string())?,
        secrets: v["secrets"]
            .as_array()
            .ok_or("secrets")?
            .iter()
            .map(|s| s.as_str().map(str::to_string).ok_or("a secret is a string"))
            .collect::<Result<_, _>>()?,
    })
}

/// A world that differs from `world` in the named secret of person `subject`, and the class
/// the policy gives that datum.
fn small_secret(world: &World, kind: &str, subject: u32, people: u32) -> Result<((World, World), &'static str), String> {
    let other = (subject + 1) % people;
    Ok(match kind {
        "wallet" => (altered(world, |b| b.players[subject as usize].wallet += 500), "own-state"),
        "health" => (
            altered(world, |b| {
                let p = &mut b.players[subject as usize];
                p.body.hp = p.body.hp_max / 2;
            }),
            "own-state",
        ),
        "rumor" => (
            altered(world, |b| {
                let held = belief(b, FactName::Reputation, other, 300, 900);
                b.players[subject as usize].beliefs.push(held);
            }),
            "sourced-belief",
        ),
        "tie" => (altered(world, |b| insert_tie(b, subject, other)), "remembered-observation"),
        other => return Err(format!("unknown secret kind {other}")),
    })
}

fn run_small_state(world: &World, profile: &Profile, oracle: &Oracle) -> Vec<Outcome> {
    let mut results = Vec::new();
    for kind in &profile.secrets {
        for subject in 0..profile.people {
            for observer in 0..profile.people {
                let id = format!("small-{kind}-of-{subject}-seen-by-{observer}");
                let mut out = outcome(&id, "R5", &["INF-02", "INF-03"], "small-state");
                let holder = observer == subject;
                let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let ((a, b), class) = small_secret(world, kind, subject, profile.people).expect("a known kind");
                    (compare_static(&a, &b, observer), class)
                }));
                let ((wake, surfaces, note), class) = match attempt {
                    Ok(r) => r,
                    Err(payload) => {
                        out.status = "integrity-failure";
                        out.detector = Some("integrity-failure");
                        out.note = super::panic_message(payload.as_ref());
                        results.push(out);
                        continue;
                    }
                };
                let secret = Secret {
                    class,
                    relation: if holder { "holder" } else { "stranger" },
                    change: "beyond-band",
                    disclosed: false,
                    precision: "exact",
                };
                match oracle.must_agree(secret) {
                    Ok(must_agree) => {
                        out.expectation = if must_agree { "agree" } else { "may-differ" }.into();
                        out.observed = if wake.is_some() { "differs" } else { "equal" }.into();
                        out.surfaces = surfaces;
                        out.note = note;
                        if must_agree && wake.is_some() {
                            out.status = "fail";
                            out.detector = Some("paired-view-differs");
                        } else if !must_agree && wake.is_none() {
                            out.status = "fail";
                            out.detector = Some("control-did-not-move");
                        }
                    }
                    Err(e) => {
                        out.status = "fail";
                        out.detector = Some("oracle-unavailable");
                        out.note = e;
                    }
                }
                results.push(out);
            }
        }
    }
    results
}

/// The scenario register lists, for each adversarial row, the cases that carry it; every
/// listed case must exist and every row that claims a control must name a control case.
fn check_scenarios(root: &Path, known: &std::collections::BTreeSet<String>) -> Vec<Outcome> {
    let mut results = Vec::new();
    let path = root.join("verification/corpus/paired/scenarios.json");
    let mut out = outcome(SCENARIO_REGISTER_CASE_ID, "R8", &["INF-02"], "register");
    out.expectation = "every listed hidden and control case resolves to a known info case".into();
    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) {
        Err(e) => {
            out.status = "fail";
            out.detector = Some("scenario-register-unreadable");
            out.observed = "register unreadable".into();
            out.note = e;
        }
        Ok(v) => {
            let mut missing = Vec::new();
            for row in v["rows"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                for key in ["hidden", "controls"] {
                    for id in row[key].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                        let id = id.as_str().unwrap_or("");
                        if !known.contains(id) {
                            missing.push(format!("{}: {id}", row["scenario"].as_str().unwrap_or("?")));
                        }
                    }
                }
            }
            out.observed = format!("{} rows", v["rows"].as_array().map_or(0, Vec::len));
            if !missing.is_empty() {
                out.status = "fail";
                out.detector = Some("scenario-names-a-case-that-does-not-exist");
                out.note = missing.join("; ");
            }
        }
    }
    results.push(out);
    results
}

#[cfg(test)]
mod scenario_register_tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TREE: AtomicU64 = AtomicU64::new(0);

    struct RegisterTree(PathBuf);

    impl Drop for RegisterTree {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).expect("remove scenario register fixture");
        }
    }

    fn register_tree(register: Option<Value>) -> RegisterTree {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp");
        std::fs::create_dir_all(&base).unwrap();
        let root = base.join(format!("scenario-register-{}-{}", std::process::id(), NEXT_TREE.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&root).unwrap();
        let tree = RegisterTree(root);
        if let Some(register) = register {
            let path = tree.0.join("verification/corpus/paired/scenarios.json");
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, serde_json::to_vec(&register).unwrap()).unwrap();
        }
        tree
    }

    fn assert_complete_report(out: &Outcome) {
        let report = out.json();
        assert!(!report["expectation"].as_str().unwrap().is_empty(), "missing checked invariant");
        assert!(!report["observed"].as_str().unwrap().is_empty(), "missing observed result");
    }

    #[test]
    fn scenario_register_known_cases_emit_a_complete_passing_report() {
        let tree = register_tree(Some(json!({"rows": [{"scenario": "A33", "hidden": ["hidden-case"], "controls": ["control-case"]}]})));
        let known = BTreeSet::from(["hidden-case".into(), "control-case".into()]);
        let results = check_scenarios(&tree.0, &known);
        assert_eq!(results.len(), 1);
        let out = &results[0];
        assert_complete_report(out);
        assert_eq!(out.id, SCENARIO_REGISTER_CASE_ID);
        assert_eq!(out.status, "pass");
        assert_eq!(out.detector, None);
        assert_eq!(out.observed, "1 rows");
    }

    #[test]
    fn scenario_register_missing_case_emits_a_complete_named_failure() {
        let tree = register_tree(Some(json!({"rows": [{"scenario": "A33", "hidden": ["hidden-case"], "controls": ["missing-control"]}]})));
        let known = BTreeSet::from(["hidden-case".into()]);
        let results = check_scenarios(&tree.0, &known);
        let out = &results[0];
        assert_complete_report(out);
        assert_eq!(out.status, "fail");
        assert_eq!(out.detector, Some("scenario-names-a-case-that-does-not-exist"));
        assert!(out.note.contains("A33") && out.note.contains("missing-control"));
    }

    #[test]
    fn scenario_register_unreadable_emits_a_complete_named_failure() {
        let tree = register_tree(None);
        let results = check_scenarios(&tree.0, &BTreeSet::new());
        let out = &results[0];
        assert_complete_report(out);
        assert_eq!(out.status, "fail");
        assert_eq!(out.detector, Some("scenario-register-unreadable"));
        assert!(!out.note.is_empty());
    }
}

// ---------------------------------------------------------------------------------------
// Commands

pub struct Options {
    pub root: PathBuf,
    pub oracle: PathBuf,
    pub report: Option<PathBuf>,
    pub only: Option<String>,
    /// Run the small-state exhaustive profile instead of the authored cases.
    pub small_state: bool,
}

pub fn run_info(o: &Options) -> ExitCode {
    let world = match town_world(&o.root) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("a2-verification: {e}");
            return ExitCode::from(2);
        }
    };
    let oracle = Oracle { path: o.oracle.clone() };
    let mut outcomes: Vec<Outcome> = Vec::new();
    if o.small_state {
        let profile = match read_profile(&o.root) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("a2-verification: {e}");
                return ExitCode::from(2);
            }
        };
        outcomes = run_small_state(&world, &profile, &oracle);
        let explored = outcomes.len();
        let expected = profile.secrets.len() * (profile.people as usize).pow(2);
        println!(
            "small-state: {} secret kinds x {} subjects x {} observers = {expected} cases, {explored} explored{}",
            profile.secrets.len(),
            profile.people,
            profile.people,
            if explored == expected { ", complete" } else { ", INCOMPLETE" }
        );
        if explored != expected {
            return ExitCode::from(1);
        }
    }
    for p in pairs().into_iter().filter(|_| !o.small_state) {
        if o.only.as_deref().is_some_and(|only| only != p.id) {
            continue;
        }
        outcomes.push(run_pair(&world, &p, &oracle));
    }
    if !o.small_state {
        outcomes.extend(battle_information_cases().into_iter().filter(|case| {
            o.only.as_deref().is_none_or(|only| only == case.id)
        }));
        outcomes.extend(recipe_information_cases(&world).into_iter().filter(|case| {
            o.only.as_deref().is_none_or(|only| only == case.id)
        }));
        outcomes.extend(practice_review_information_cases(&world).into_iter().filter(|case| {
            o.only.as_deref().is_none_or(|only| only == case.id)
        }));
        let book_source = book_belief_source_case(&world);
        if o.only.as_deref().is_none_or(|only| only == book_source.id) {
            outcomes.push(book_source);
        }
    }
    if !o.small_state {
        let selected = |id: &str| o.only.as_deref().is_none_or(|only| only == id);
        if o.only.is_none() || o.only.as_deref().is_some_and(|id| id.starts_with("evidence-roots-")) {
            outcomes.extend(evidence_case(&world, &oracle).into_iter().filter(|case| selected(&case.id)));
        }
        if selected(HELD_AS_ACT_CASE_ID) {
            outcomes.push(held_as_act_case(&world, &oracle));
        }
        if selected(CONTROLLER_KIND_CASE_ID) {
            outcomes.push(controller_kind_case(&world));
        }
        if selected(READING_INERT_CASE_ID) {
            outcomes.push(reading_is_inert_case(&world));
        }
        if selected(JOURNAL_REASON_CASE_ID) {
            outcomes.push(journal_reasons_case(&world));
        }
    }
    if o.only.is_none() && !o.small_state {
        let known: std::collections::BTreeSet<String> = outcomes.iter().map(|r| r.id.clone()).collect();
        outcomes.extend(check_scenarios(&o.root, &known));
        let mut actual_ids: Vec<_> = outcomes.iter().map(|outcome| outcome.id.clone()).collect();
        actual_ids.sort();
        let expected_ids = match case_census() {
            Ok(ids) => ids,
            Err(error) => {
                eprintln!("a2-verification: cannot construct info case census: {error}");
                return ExitCode::from(2);
            }
        };
        if actual_ids != expected_ids {
            eprintln!("a2-verification: full info run differs from its registered case census");
            return ExitCode::from(2);
        }
    }
    outcomes.sort_by(|a, b| a.id.cmp(&b.id));
    let mut failed = 0;
    for r in outcomes.iter().filter(|r| !o.small_state || r.failed()) {
        println!(
            "{:<8} {:<48} expect {:<10} saw {:<8} {}{}",
            r.status,
            r.id,
            r.expectation,
            r.observed,
            r.surfaces.join(","),
            if r.note.is_empty() { String::new() } else { format!("  [{}]", r.note) }
        );
    }
    failed += outcomes.iter().filter(|r| r.failed()).count();
    println!("info: {} cases, {failed} failed", outcomes.len());
    if let Some(path) = &o.report {
        let body = json!({"schema": "a2-verification-info/1", "cases": outcomes.iter().map(Outcome::json).collect::<Vec<_>>()});
        if let Err(e) = std::fs::write(path, serde_json::to_string_pretty(&body).expect("report serializes") + "\n") {
            eprintln!("a2-verification: cannot write {}: {e}", path.display());
            return ExitCode::from(2);
        }
    }
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

/// `coverage`: the surface register against the sources.
pub fn run_coverage(root: &Path) -> ExitCode {
    let path = root.join("verification/surfaces.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("a2-verification: {}: {e}", path.display());
            return ExitCode::from(2);
        }
    };
    let register: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("a2-verification: surfaces.json: {e}");
            return ExitCode::from(2);
        }
    };
    match info_coverage::check(root, &register) {
        Ok((gaps, types, fields)) => {
            for g in &gaps {
                println!("GAP {g}");
            }
            println!("coverage: {types} types, {fields} classified fields, {} gaps", gaps.len());
            if gaps.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) }
        }
        Err(e) => {
            eprintln!("a2-verification: {e}");
            ExitCode::from(2)
        }
    }
}
