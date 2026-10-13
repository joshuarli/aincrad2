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
use a2_content::runtime::FactName;
use a2_model::incident::{IncidentStore, Keeping, Kept};
use a2_model::state::{Belief, FactKey, Source};
use a2_protocol::{
    Act, Action, Assertion, Bundle, EvidenceId, EvidenceStatus, Good, Incident, IncidentAssertion, IncidentSource,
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
            id: "content-recipe-the-observer-was-not-taught",
            scenario: "A33",
            contracts: &["INF-03"],
            kind: Hidden,
            secret: s("privileged-diagnostic", "stranger", "beyond-band", false),
            observer: OBSERVER,
            wakes: 3,
            build: |w| {
                altered(w, |b| {
                    for recipe in &mut Arc::make_mut(&mut b.content).recipes {
                        recipe.difficulty = recipe.difficulty.saturating_add(300);
                    }
                })
            },
            probe: None,
            observed: Some("F04: decision code reads the recipes of untaught skills from content (craft.rs:168); policy-question"),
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
        let mut out = outcome(&format!("evidence-roots-{n}"), "A48", &["INF-13", "INF-04"], "conformance");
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

/// INF-13: a told incident is the teller's claim, not the act. A person is told of an act
/// they did not see; the engine's standing of what they hold is compared with the model's.
fn held_as_act_case(world: &World, oracle: &Oracle) -> Outcome {
    let mut out = outcome("told-incident-is-not-the-act", "A48", &["INF-13"], "conformance");
    let (teller, hearer, thief, victim) = (PlayerId(2), PlayerId(5), PlayerId(3), PlayerId(4));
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
                incidents: vec![IncidentAssertion { incident: seen.reference(), doer: None }],
                via: None,
            }],
            action: rest(),
        },
    );
    let held = w.observe(hearer).me.incidents;
    let Some(told) = held.iter().find(|i| i.doer == thief) else {
        out.status = "fail";
        out.detector = Some("telling-did-not-arrive");
        out.note = format!("{report:?}");
        return out;
    };
    // What production holds the incident as: the act itself when it was seen or taken part in.
    let as_act = matches!(told.source, IncidentSource::TookPart | IncidentSource::Saw);
    out.observed = format!("held-as-act {as_act} (source {:?})", told.source);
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
    let mut out = outcome("controller-kind-does-not-change-validation", "A37", &["INF-09"], "conformance");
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
    let mut out = outcome("reading-the-views-is-inert", "A37", &["INF-10"], "conformance");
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
    let mut out = outcome("journal-reasons-cite-known-events", "A35", &["INF-08", "INF-07"], "conformance");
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
    let mut out = outcome("scenario-register-resolves", "R8", &["INF-02"], "register");
    match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())) {
        Err(e) => {
            out.status = "fail";
            out.detector = Some("scenario-register-unreadable");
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
    if o.only.is_none() && !o.small_state {
        outcomes.extend(evidence_case(&world, &oracle));
        outcomes.push(held_as_act_case(&world, &oracle));
        outcomes.push(controller_kind_case(&world));
        outcomes.push(reading_is_inert_case(&world));
        outcomes.push(journal_reasons_case(&world));
        let known: std::collections::BTreeSet<String> = outcomes.iter().map(|r| r.id.clone()).collect();
        outcomes.extend(check_scenarios(&o.root, &known));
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
