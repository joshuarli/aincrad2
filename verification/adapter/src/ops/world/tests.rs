use super::*;
use crate::driver::step_record;
use crate::profiles::Profile;
use crate::wire::{ResultClass, encode_json, parse_record_with, V2_LIMITS};

fn parse(text: &str) -> Json {
    parse_record_with(text, V2_LIMITS).expect("test JSON parses")
}

/// The recipe of a small world: three people, wallets 10/0/20, and a band of the first two.
fn recipe() -> Json {
    let base = fresh(3);
    let kit: Vec<Json> = base
        .items
        .iter()
        .map(|item| {
            let a2_sim::ItemOwner::Player(owner) = item.owner else { unreachable!() };
            obj(vec![("class", s(class_of(&base, item.kind))), ("kind", n(item.kind.0)), ("owner", n(owner.0))])
        })
        .collect();
    let players: Vec<Json> = ["10", "0", "20"]
        .iter()
        .enumerate()
        .map(|(i, w)| obj(vec![("alive", Json::Bool(true)), ("wallet", s(w)), ("weapon", opt(base.players[i].weapon.map(|x| n(x.0))))]))
        .collect();
    obj(vec![
        (
            "bands",
            Json::Arr(vec![obj(vec![
                ("leader", n(0)),
                ("members", Json::Arr(vec![n(0), n(1)])),
                ("purse", s(5)),
            ])]),
        ),
        ("items", Json::Arr(kit)),
        ("players", Json::Arr(players)),
        ("rules", rules_json(&base)),
        ("schema", s(PARAMS_SCHEMA)),
    ])
}

fn small_world() -> World {
    DRIVER.init(&recipe()).expect("the small world builds")
}

#[test]
fn a_small_world_is_valid_and_projects_every_declared_key() {
    let w = small_world();
    assert_eq!(DRIVER.validity(&w), Ok(()));
    assert_eq!(crate::driver::coverage_gaps(&DRIVER, &w), Vec::new());
}

#[test]
fn a_recipe_that_disagrees_with_the_pack_is_unsupported() {
    let Json::Obj(mut ms) = recipe() else { unreachable!() };
    for (k, v) in ms.iter_mut() {
        if k == "players" {
            if let Json::Arr(rows) = v {
                rows.push(obj(vec![("alive", Json::Bool(true)), ("wallet", s(0)), ("weapon", Json::Null)]));
            }
        }
    }
    assert!(matches!(DRIVER.init(&Json::Obj(ms)), Err(StartError::Unsupported(_))));
}

#[test]
fn a_turn_is_applied_through_the_public_surface() {
    let mut w = small_world();
    let input = parse(r#"{"turn":{"actor":0,"acts":[{"give-purse":{"amount":"3"}}],"wait":10}}"#);
    let rec = step_record(&DRIVER, "t", Profile::ReferenceV1, &mut w, &input, &[]).expect("steps");
    assert_eq!(rec.result, ResultClass::Applied(Json::Obj(Vec::new())));
    assert_eq!(w.players[0].wallet, 7);
    assert_eq!(w.groups[0].purse, 8);
    assert_eq!(DRIVER.validity(&w), Ok(()));
}

#[test]
fn refusing_a_proposal_voids_its_duties_without_closing_it() {
    let mut world = small_world();
    let proposal = a2_protocol::Proposal::Meet {
        at: LocationId(0),
        window: a2_protocol::Window { start: SimTime(10), end: SimTime(30) },
    };
    let proposed = world.apply(
        PlayerId(0),
        Turn {
            acts: vec![Act::Propose { to: PlayerId(1), proposal, via: None }],
            action: Action::Wait { minutes: 1 },
        },
    );
    assert!(proposed.act_failures.is_empty());
    let message = *world.players[1].standing.inbox.last().expect("recipient has a proposal message");
    let commitment = world.standing.messages[message.index()].commitment;

    let report = world.apply(
        PlayerId(1),
        Turn {
            acts: vec![Act::Reply { message, accept: false }],
            action: Action::Wait { minutes: 10 },
        },
    );

    assert!(report.act_failures.is_empty());
    assert_eq!(report.action_failure, None);
    let refused = &world.standing.commitments[commitment.index()];
    assert_eq!(refused.phase, a2_sim::state::CPhase::Refused);
    assert_eq!(refused.obligations.len(), 2);
    assert!(refused.obligations.iter().all(|duty| duty.status == a2_sim::state::OStatus::Void));
    world.validate_invariants().expect("refused proposal remains valid");
}

fn base_projection() -> Json {
    project(&small_world())
}

#[test]
fn a_player_at_a_nonexistent_location_is_invalid() {
    let mut world = small_world();
    world.players[0].body.location = LocationId(u16::try_from(world.locations.len()).unwrap());
    assert_eq!(DRIVER.validity(&world), Err("player-body".to_string()));
}

fn with(projection: &Json, edit: impl Fn(&mut Vec<(String, Json)>)) -> Json {
    let Json::Obj(mut ms) = projection.clone() else { unreachable!() };
    edit(&mut ms);
    Json::Obj(ms)
}

/// Debt W-D1 (safety candidate): a band store lot request that names an item the world
/// does not hold must be refused as `missing-items`; the engine indexes its item table
/// with the unchecked identity and panics instead (`guild_works.rs`, `guild_store_used`).
#[test]
#[ignore = "debt W-D1: GroupStow of an unknown item panics (index out of bounds)"]
fn group_stow_of_an_unknown_item_is_refused() {
    let mut w = small_world();
    let input = parse(r#"{"turn":{"actor":0,"acts":[{"group-stow":{"items":[99]}}],"wait":5}}"#);
    let rec = step_record(&DRIVER, "w-d1", Profile::ReferenceV1, &mut w, &input, &[]).expect("steps");
    assert!(
        !matches!(rec.result, ResultClass::IntegrityFailure(_)),
        "the step panicked: {:?}",
        rec.result
    );
}

/// Debt W-D2 (behavior): the validator does not check that a dissolved band holds
/// nothing, which the model states because dissolution pays out the purse and leaves the
/// store at the band's address. The state is unreachable through the acts.
#[test]
#[ignore = "debt W-D2: validate_invariants accepts a dissolved band that still holds a purse"]
fn a_dissolved_band_that_holds_money_is_invalid() {
    let base = base_projection();
    let edited = with(&base, |ms| {
        for (k, v) in ms.iter_mut() {
            if k == "bands" {
                *v = Json::Arr(vec![obj(vec![
                    ("address", n(0)),
                    ("dissolved", Json::Bool(true)),
                    ("id", n(0)),
                    ("leader", Json::Null),
                    ("members", Json::Arr(Vec::new())),
                    ("purse", s(5)),
                    ("store", Json::Arr(Vec::new())),
                    ("store_other", n(0)),
                ])]);
            }
            if k == "players" {
                if let Json::Arr(rows) = v {
                    for row in rows.iter_mut() {
                        if let Json::Obj(fields) = row {
                            for (key, value) in fields.iter_mut() {
                                if key == "member" {
                                    *value = Json::Null;
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    // Membership commitments are all settled so only the band's holdings are wrong.
    let edited = with(&edited, |ms| {
        for (k, v) in ms.iter_mut() {
            if k == "commitments" {
                *v = Json::Arr(Vec::new());
            }
        }
    });
    let w = DRIVER.load(&edited).expect("the state builds");
    assert!(DRIVER.validity(&w).is_err(), "production accepted a dissolved band holding money");
}

// ── The finite domains ───────────────────────────────────────────────────────
//
// The small-state profile as recipes. A shard is named, its initial states, its input
// alphabet and its depth are fixed here, and every sequence of that depth over that
// alphabet from every initial state is a case: nothing is sampled. The counts are
// asserted against `corpus/world/domain.json`, so a change to a domain is visible.

use std::fmt::Write as _;

/// An initial state: wallets, then the band of the first two or three people.
struct Start {
    name: &'static str,
    alive: [bool; 3],
    wallets: [&'static str; 3],
    leader: u32,
    members: &'static [u32],
    purse: &'static str,
}

const STARTS: [Start; 4] = [
    Start { name: "pocket", alive: [true; 3], wallets: ["10", "0", "20"], leader: 0, members: &[0, 1], purse: "5" },
    Start { name: "empty", alive: [true; 3], wallets: ["0", "0", "0"], leader: 1, members: &[1, 2], purse: "0" },
    Start {
        name: "limit",
        alive: [true; 3],
        wallets: ["4294967295", "1", "0"],
        leader: 0,
        members: &[0, 1, 2],
        purse: "4294967295",
    },
    Start { name: "mourned", alive: [true, true, false], wallets: ["10", "0", "20"], leader: 0, members: &[0, 1], purse: "5" },
];

fn start_params(start: &Start) -> String {
    let base = fresh(3);
    let kit: Vec<String> = base
        .items
        .iter()
        .map(|item| {
            let a2_sim::ItemOwner::Player(owner) = item.owner else { unreachable!() };
            format!(
                r#"{{"class":"{}","kind":{},"owner":{}}}"#,
                class_of(&base, item.kind),
                item.kind.0,
                owner.0
            )
        })
        .collect();
    let players: Vec<String> = (0..3)
        .map(|i| {
            format!(
                r#"{{"alive":{},"wallet":"{}","weapon":{}}}"#,
                start.alive[i],
                start.wallets[i],
                base.players[i].weapon.map_or("null".to_string(), |w| w.0.to_string())
            )
        })
        .collect();
    let members: Vec<String> = start.members.iter().map(ToString::to_string).collect();
    format!(
        r#"{{"bands":[{{"leader":{},"members":[{}],"purse":"{}"}}],"items":[{}],"players":[{}],"rules":{},"schema":"{}"}}"#,
        start.leader,
        members.join(","),
        start.purse,
        kit.join(","),
        players.join(","),
        encode_json(&rules_json(&base)),
        PARAMS_SCHEMA
    )
}

/// One single-act turn of `actor`, or an empty turn with the given wait.
fn turn_text(actor: u32, acts: &str, wait: u32) -> String {
    format!(r#"{{"turn":{{"actor":{actor},"acts":[{acts}],"wait":{wait}}}}}"#)
}

/// The full alphabet: for each person twelve acts, an empty turn and an empty turn of
/// no minutes.
fn full_alphabet() -> Vec<String> {
    let mut out = Vec::new();
    for a in 0..3u32 {
        let o = (a + 1) % 3;
        let (lo, hi) = (a.min(o), a.max(o));
        for acts in [
            r#"{"give-purse":{"amount":"1"}}"#.to_string(),
            r#"{"give-purse":{"amount":"11"}}"#.to_string(),
            r#"{"pay-from-purse":{"amount":"1","to":0}}"#.to_string(),
            r#"{"pay-from-purse":{"amount":"1","to":2}}"#.to_string(),
            r#"{"pay-from-purse":{"amount":"6","to":1}}"#.to_string(),
            format!(r#"{{"equip":{{"item":{a}}}}}"#),
            format!(r#"{{"equip":{{"item":{o}}}}}"#),
            format!(r#"{{"group-stow":{{"items":[{a}]}}}}"#),
            format!(r#"{{"group-stow":{{"items":[{lo},{hi}]}}}}"#),
            format!(r#"{{"group-take":{{"items":[{a}]}}}}"#),
            format!(r#"{{"group-take":{{"items":[{o}]}}}}"#),
            r#"{"leave-group":{}}"#.to_string(),
        ] {
            out.push(turn_text(a, &acts, 5));
        }
        out.push(turn_text(a, "", 5));
        out.push(turn_text(a, "", 0));
    }
    out
}

/// The six turns that move money, items and membership between two people and a bystander.
fn core_alphabet() -> Vec<String> {
    vec![
        turn_text(0, r#"{"give-purse":{"amount":"1"}}"#, 5),
        turn_text(0, r#"{"pay-from-purse":{"amount":"1","to":2}}"#, 5),
        turn_text(1, r#"{"group-stow":{"items":[1]}}"#, 5),
        turn_text(0, r#"{"group-take":{"items":[1]}}"#, 5),
        turn_text(1, r#"{"leave-group":{}}"#, 5),
        turn_text(2, "", 5),
    ]
}

fn sequences(alphabet: &[String], depth: usize) -> Vec<Vec<usize>> {
    let mut all = vec![Vec::new()];
    for _ in 0..depth {
        all = all
            .into_iter()
            .flat_map(|prefix| {
                (0..alphabet.len()).map(move |i| {
                    let mut next = prefix.clone();
                    next.push(i);
                    next
                })
            })
            .collect();
    }
    all
}

/// The cases of a named shard, one JSON line each.
fn shard(name: &str) -> Vec<String> {
    let (alphabet, depth, starts): (Vec<String>, usize, &[usize]) = match name {
        "exh-d2" => (full_alphabet(), 2, &[0, 1, 2, 3]),
        "exh-d5" => (core_alphabet(), 5, &[0, 2]),
        other => panic!("no shard named {other}"),
    };
    let mut lines = Vec::new();
    for &s in starts {
        let params = start_params(&STARTS[s]);
        for seq in sequences(&alphabet, depth) {
            let mut id = format!("{name}-{}", STARTS[s].name);
            let mut steps = Vec::new();
            for i in &seq {
                let _ = write!(id, "-{i:02}");
                steps.push(format!(r#"{{"input":{},"random":[]}}"#, alphabet[*i]));
            }
            lines.push(format!(
                r#"{{"id":"{id}","profile":"reference-v1","domain":"world","params":{params},"steps":[{}]}}"#,
                steps.join(",")
            ));
        }
    }
    lines
}

#[test]
fn shard_counts_match_the_stated_domains() {
    assert_eq!(full_alphabet().len(), 42);
    assert_eq!(shard("exh-d2").len(), 4 * 42 * 42);
    assert_eq!(shard("exh-d5").len(), 2 * 6usize.pow(5));
    for line in shard("exh-d2").iter().take(3) {
        crate::trace::parse_case(line).expect("a generated case parses");
    }
}

/// Writes every shard under `$A2_WORLD_SHARDS` (default `.work/evidence/world`).
#[test]
#[ignore = "expands the finite domains to case files; run before `conform`"]
fn expand_the_world_shards() {
    let dir = std::env::var("A2_WORLD_SHARDS").unwrap_or_else(|_| {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/evidence/world").display().to_string()
    });
    std::fs::create_dir_all(&dir).expect("shard directory");
    for name in ["exh-d2", "exh-d5"] {
        let mut text = shard(name).join("\n");
        text.push('\n');
        std::fs::write(Path::new(&dir).join(format!("{name}.jsonl")), text).expect("shard file");
    }
}

#[test]
fn probe_time() {
    let mut w = fresh(3);
    for p in 0..3 { w.setup_external(a2_base::ids::PlayerId(p), p as u16).unwrap(); }
    let dump = |w: &World, tag: &str| {
        println!("{tag}: time {} seq {} pending {:?} dq {:?} sched ({},{}) ended {}", w.time.0, w.seq,
            w.pending.as_ref().map(|p| (p.player.0, p.seq, p.attempt)), w.decision_queue.iter().map(|p| p.0).collect::<Vec<_>>(),
            w.scheduler_minute.0, w.scheduler_decided, w.ended.is_some());
        println!("   players {:?}", w.players.iter().map(|p| (p.wake_gen, p.activity.as_ref().map(|a| (a.id.0, a.ends.0)))).collect::<Vec<_>>());
        for ((t, s), e) in w.queue.iter().take(14) { println!("   q {} {} {:?}", t.0, s, e); }
    };
    let waits = [30u16, 30, 45];
    for step in 0..14 {
        let who = w.advance_until_external();
        dump(&w, &format!("step {step} who {:?}", who.map(|p| p.0)));
        let Some(p) = who else { break };
        let r = w.submit_external(p, a2_protocol::Turn { acts: vec![], action: a2_protocol::Action::Wait { minutes: waits[p.0 as usize] } });
        println!("submit {} -> {:?}", p.0, r.action_failure);
    }
}
