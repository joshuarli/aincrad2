use std::{collections::{BTreeMap, BTreeSet}, ffi::OsString, fs, io::{BufReader, BufWriter, Write}, path::Path, process::Command};

use a2_base::{SimTime, ids::{BossId, CommitmentId, EventId, LocationId, PlayerId}};
use a2_content::{Content, runtime::{ChronicleName, FactName}};
use a2_protocol::{Act, Action, CommitmentState, Observation, ObligationDuty, ObligationState, Proposal, Turn, TurnReport, Window};
use a2_sim::{World, agent::{self, DecisionTrace}, decision_corpus::DecisionInput, state::{BreakReason, CPhase, OStatus}, world::hex};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{Result, boss_draws::{BossDraws, DrawCount}, storage::{self, RunMeta}};

#[path = "policy_notice.rs"]
mod notice;
#[path = "policy_model.rs"]
mod model;
#[path = "policy_co_location.rs"]
mod co_location;
#[path = "policy_supply.rs"]
mod supply;

use notice::NoticePlacement;

const FORMAT: u32 = 1;
const MAX_MINUTES: u32 = 4320;
const MAX_ROWS: usize = 768;
const MAX_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Copy, Eq, PartialEq)]
enum CaptureKind {
    Corpus,
    Checkpoint,
    Prefix,
    Transition(Option<DrawCount>),
}

impl CaptureKind {
    fn allows_span(self, minutes: u32) -> bool {
        match self {
            Self::Corpus => (1..=MAX_MINUTES).contains(&minutes),
            Self::Checkpoint => minutes == 0,
            Self::Prefix => (1..=720).contains(&minutes),
            Self::Transition(_) => minutes == 2880,
        }
    }
}

pub fn cli(args: &[OsString]) -> Result<()> {
    if args.len() == 1 && args[0] == "policy-identity" {
        println!("{}", storage::code_identity()?);
        return Ok(());
    }
    let (command, control, args) = match args {
        [command, flag, bundle, args @ ..] if flag == "--control" =>
            (command, Some(MainControl::load(Path::new(bundle))?), args),
        [command, flag, args @ ..] if flag == "--historical" && command != "policy-model" =>
            (command, None, args),
        _ => return Err("policy commands require --control MAIN-BUNDLE or --historical (not a control)".into()),
    };
    match (command.to_str(), args) {
        (Some("policy-capture"), [run, start, from, until, floor, out, options @ ..]) => {
            capture(Path::new(run), start.to_str().ok_or("invalid checkpoint")?,
                from.to_str().ok_or("invalid first minute")?.parse()?, until.to_str().ok_or("invalid last minute")?.parse()?,
                floor.to_str().ok_or("invalid floor")?.parse()?, Path::new(out), focus_players(options)?, control.as_ref(), CaptureKind::Corpus)
        },
        (Some(kind @ ("policy-checkpoint" | "policy-prefix" | "policy-transition")), [run, start, from, until, floor, out, options @ ..]) if control.is_none() =>
            capture(Path::new(run), start.to_str().ok_or("invalid checkpoint")?,
                from.to_str().ok_or("invalid first minute")?.parse()?, until.to_str().ok_or("invalid last minute")?.parse()?,
                floor.to_str().ok_or("invalid floor")?.parse()?, Path::new(out), BTreeSet::new(), None,
                match (kind, options) {
                    ("policy-checkpoint", []) => CaptureKind::Checkpoint,
                    ("policy-prefix", []) => CaptureKind::Prefix,
                    ("policy-transition", []) => CaptureKind::Transition(None),
                    ("policy-transition", [flag, draws]) if flag == "--boss-draws" =>
                        CaptureKind::Transition(Some(draws.to_str().ok_or("invalid boss draw count")?.parse()?)),
                    _ => return Err("only policy-transition accepts --boss-draws N".into()),
                }),
        (Some("policy-capture-frontier"), [run, floor, out]) if control.is_none() =>
            capture_frontier(Path::new(run), floor.to_str().ok_or("invalid floor")?.parse()?, Path::new(out)),
        (Some("policy-eval"), [corpus, release]) => evaluate(Path::new(corpus), Path::new(release), None, None, false, control.as_ref()),
        (Some("policy-eval"), [corpus, release, flag]) if flag == "--position" =>
            evaluate(Path::new(corpus), Path::new(release), None, None, true, control.as_ref()),
        (Some("policy-eval"), [corpus, release, flag, tuning]) if flag == "--tuning" =>
            evaluate(Path::new(corpus), Path::new(release), Some(Path::new(tuning)), None, false, control.as_ref()),
        (Some("policy-eval"), [corpus, release, flag, placement]) if flag == "--notice" => {
            let placement = match placement.to_str() {
                Some("local") => NoticePlacement::Local,
                Some("previous-gate") => NoticePlacement::PreviousGate,
                _ => return Err("expected --notice local or previous-gate".into()),
            };
            evaluate(Path::new(corpus), Path::new(release), None, Some(placement), false, control.as_ref())
        }
        (Some("policy-model"), [manifest]) => model::run(Path::new(manifest), control.as_ref().ok_or("policy-model requires a main control")?),
        (Some("policy-co-location"), [run]) if control.is_none() => co_location::run(Path::new(run)),
        (Some("policy-supply"), [run]) if control.is_none() => supply::run(Path::new(run)),
        _ => Err("invalid policy command arguments; see worldlab help".into()),
    }
}

#[derive(Deserialize)]
struct MainControl {
    source_commit: String,
    source_binding: String,
    dirty: bool,
    executable_blake3: String,
}

impl MainControl {
    fn load(bundle: &Path) -> Result<Self> {
        let control: Self = serde_json::from_reader(BufReader::new(fs::File::open(bundle.join("identity.json"))?))?;
        let main = Command::new("git").args(["rev-parse", "--verify", "refs/remotes/origin/main"]).output()?;
        if !main.status.success() { return Err("cannot resolve origin/main; run from the campaign checkout".into()); }
        control.require_main(std::str::from_utf8(&main.stdout)?.trim())?;
        control.require_capture(&hex(blake3::hash(&fs::read(bundle.join("worldlab"))?).as_bytes()))?;
        Ok(control)
    }

    fn require_main(&self, main: &str) -> Result<()> {
        if self.source_binding != "isolated-main-build" || self.dirty || self.source_commit != main {
            return Err("control requires a clean origin/main build made by bench.py freeze-main".into());
        }
        Ok(())
    }

    fn require_capture(&self, executable: &str) -> Result<()> {
        if self.executable_blake3 != executable {
            return Err("capture executable does not match frozen origin/main control".into());
        }
        Ok(())
    }

    fn require_saved(&self, executable: &str) -> Result<()> {
        if self.executable_blake3 != executable {
            return Err("saved executable does not match frozen origin/main control".into());
        }
        Ok(())
    }
}

fn focus_players(args: &[OsString]) -> Result<BTreeSet<PlayerId>> {
    match args {
        [] => Ok(BTreeSet::new()),
        [flag, players] if flag == "--players" => {
            let players: BTreeSet<_> = players.to_str().ok_or("invalid player IDs")?.split(',')
                .map(|id| id.parse().map(PlayerId)).collect::<std::result::Result<_, _>>()?;
            if players.len() > 32 { return Err("policy capture can focus on at most 32 players".into()); }
            Ok(players)
        }
        _ => Err("policy capture accepts only --players ID,ID,... after OUTPUT".into()),
    }
}

#[derive(Serialize, Deserialize)]
struct Corpus {
    format: u32,
    protocol: u32,
    seed: u64,
    saved_executable: String,
    capture_executable: String,
    content: String,
    battle: String,
    checkpoint: String,
    endpoint: String,
    verified_saved_endpoint: bool,
    from: SimTime,
    until: SimTime,
    floor: u8,
    cap: usize,
    per_player: usize,
    #[serde(default)]
    focus_players: BTreeSet<PlayerId>,
    calls: Vec<Call>,
    rows: Vec<Row>,
}

#[derive(Serialize, Deserialize)]
struct Row {
    input: DecisionInput,
    baseline: DecisionTrace,
}

#[derive(Serialize, Deserialize)]
struct Call {
    id: CommitmentId,
    boss: BossId,
    caller: PlayerId,
    location: LocationId,
    opened: SimTime,
    meeting: Window,
    duties: Vec<(PlayerId, OStatus)>,
    requests: Vec<(PlayerId, SimTime)>,
    formed: Option<EventId>,
    active_at_end: Option<bool>,
    attempt: Option<EventId>,
    muster: Option<(SimTime, Vec<(PlayerId, Option<String>)>)>,
}

fn capture(run: &Path, checkpoint: &str, from: u32, until: u32, floor: u8, out: &Path, focus_players: BTreeSet<PlayerId>, control: Option<&MainControl>, kind: CaptureKind) -> Result<()> {
    if until.checked_sub(from).is_none_or(|minutes| !kind.allows_span(minutes)) {
        return Err(format!("expected 1–{MAX_MINUTES} minutes for capture, 0 for checkpoint, 1–720 for prefix, or exactly 2880 for transition").into());
    }
    let meta: RunMeta = serde_json::from_reader(BufReader::new(fs::File::open(run.join("meta.json"))?))?;
    let capture_executable = storage::code_identity()?;
    if let Some(control) = control {
        control.require_capture(&capture_executable)?;
        control.require_saved(&meta.code)?;
    }
    let (checkpoint_kind, number) = checkpoint.split_once(':').ok_or("expected day:N or floor:N")?;
    let mut world = match checkpoint_kind {
        "day" => storage::restore_day_for_timing(run, number.parse()?)?,
        "floor" => storage::restore_floor_for_timing(run, number.parse()?)?,
        _ => return Err("expected day:N or floor:N".into()),
    };
    if world.seed != meta.seed || hex(&world.content_fp) != meta.content_fingerprint ||
        hex(&world.battle_fp) != meta.battle_fingerprint || !storage::read_inputs(&run.join("inputs.log"))?.is_empty() ||
        world.time.0 > from || from - world.time.0 > MAX_MINUTES {
        return Err("checkpoint identity, input-free replay, or capture lead-in does not match".into());
    }
    let checkpoint_hash = hex(&world.hash());
    if checkpoint_kind == "floor" && !meta.floors.iter().any(|f| f.floor.to_string() == number && f.minute == world.time.0 && f.hash == checkpoint_hash) {
        return Err("floor checkpoint does not match archived hash".into());
    }
    let definition = world.content.floors.iter().find(|f| f.number == floor).ok_or("unknown floor")?;
    let authored = definition.boss.ok_or("floor has no authored boss")?;
    let model_window = kind != CaptureKind::Corpus;
    if model_window && (from != world.time.0 ||
        world.content.floors.iter().find_map(|f| f.boss.filter(|boss| world.bosses[boss.index()].fallen.is_none())) != Some(authored)) {
        return Err("model windows require the checkpoint's current frontier and no lead-in".into());
    }
    let initial = model_window.then(|| forecast_snapshot(&world, definition, authored));
    let boss_draws = match kind {
        CaptureKind::Transition(Some(draws)) => Some(BossDraws::start(&world, draws)),
        _ => None,
    };
    let (cap, per_player) = if kind == CaptureKind::Checkpoint { (64, 1) } else { (MAX_ROWS, 128) };
    let min_level = u8::try_from(world.content.bosses[authored.index()].raid_min_level)?.saturating_sub(2);
    let chronicle_start = world.chronicle.len();
    if focus_players.iter().any(|p| p.index() >= world.players.len()) { return Err("focused player outside saved population".into()); }
    let observed = if kind == CaptureKind::Checkpoint {
        checkpoint_inputs(&world, floor, min_level, cap)
    } else {
        a2_sim::decision_corpus::capture(&mut world, SimTime(from), SimTime(until), floor, min_level, cap, per_player, focus_players.clone())?
    };
    if world.time.0 != until || (!model_window && observed.decisions.is_empty()) { return Err("capture did not reach its boundary with any decisions".into()); }
    world.validate_invariants()?;
    let endpoint = hex(&world.hash());
    if kind == CaptureKind::Checkpoint && endpoint != checkpoint_hash {
        return Err("read-only checkpoint probe changed the world".into());
    }
    let (calls, rows) = captured_window(&world, observed, chronicle_start, from, floor)?;
    let content = hex(&world.content_fp);
    let battle = hex(&world.battle_fp);
    let final_state = model_window.then(|| {
        let definition = world.content.floors.iter().find(|f| f.number == floor).expect("captured floor");
        forecast_snapshot(&world, definition, authored)
    });
    let boss_score = boss_draws.map(|draws| draws.score(&world)).transpose()?;
    drop(world);
    let verified_saved_endpoint = if !model_window && until.is_multiple_of(a2_base::time::MINUTES_PER_DAY) &&
        run.join(format!("snapshots/d{:03}.bin", until / a2_base::time::MINUTES_PER_DAY)).is_file() {
        let expected = storage::restore_day_for_timing(run, until / a2_base::time::MINUTES_PER_DAY)?.hash();
        if hex(&expected) != endpoint { return Err("capture did not reproduce archived endpoint".into()); }
        true
    } else { false };
    let corpus = Corpus { format: FORMAT, protocol: a2_protocol::PROTOCOL_VERSION, seed: meta.seed,
        saved_executable: meta.code, capture_executable, content, battle,
        checkpoint: checkpoint_hash, endpoint, verified_saved_endpoint, from: SimTime(from), until: SimTime(until),
        floor, cap, per_player, focus_players, calls, rows };
    write_corpus(out, &corpus)?;
    if let (Some(initial), Some(final_state)) = (initial, final_state) {
        let mut report = json!({"seed":corpus.seed,"floor":floor,"from":from,"until":until,
            "initial":initial,"final":final_state,"checkpoint":corpus.checkpoint,"endpoint":corpus.endpoint,
            "capture_executable":corpus.capture_executable,"content":corpus.content,"battle":corpus.battle,
            "rows":corpus.rows.len(),"matched_attempt":corpus.calls.iter().any(|call| call.boss == authored && call.formed.is_some() && call.attempt.is_some())});
        if let Some(score) = boss_score { report["boss_draws"] = score; }
        println!("{report}");
    } else {
        println!("seed {} floor {}: {} decisions, {} calls; saved endpoint verified: {}", corpus.seed, floor,
            corpus.rows.len(), corpus.calls.len(), verified_saved_endpoint);
    }
    Ok(())
}

fn checkpoint_inputs(world: &World, floor: u8, min_level: u8, cap: usize) -> a2_sim::decision_corpus::ReplayInputs {
    let people_on = |distance| world.players.iter().filter(move |person| {
        person.is_alive() && person.body.level >= min_level &&
            world.content.runtime.floor_of(person.body.location).abs_diff(floor) == distance
    });
    let decisions = people_on(0).chain(people_on(1)).take(cap).map(|person| {
        let before_review = world.observe(person.id);
        let mut before_decide = before_review.clone();
        before_decide.mind = agent::review(&before_review, &world.content);
        let chosen = agent::decide(&before_decide, &world.content);
        DecisionInput {
            minute: world.time, before_review, before_decide, chosen,
            applied: TurnReport { act_failures: Vec::new(), action_failure: None }, next_free: None,
        }
    }).collect();
    a2_sim::decision_corpus::ReplayInputs { decisions, ..Default::default() }
}

fn forecast_snapshot(world: &World, floor: &a2_content::FloorDef, boss: BossId) -> serde_json::Value {
    use a2_sim::instrumentation::Stage;
    let mut row = co_location::floor_row(world, floor, boss);
    let passed = |stage| world.tallies.boss(boss, stage).passed;
    row["tallies"] = json!({"signup":passed(Stage::BossSignup),
        "muster":passed(Stage::BossMuster),"attempt":passed(Stage::BossAttempt),
        "wins":passed(Stage::BossWin),"failed_attempt":world.tallies.boss(boss, Stage::BossWin).attempts - passed(Stage::BossWin),
        "failed_muster":world.tallies.boss(boss, Stage::BossMuster).attempts - passed(Stage::BossMuster)});
    row["cleared_minute"] = json!(world.bosses[boss.index()].fallen.map(|(at, _)| at.0));
    row
}

#[test]
fn model_capture_windows_cannot_read_past_their_declared_horizon() {
    assert!(CaptureKind::Checkpoint.allows_span(0));
    assert!(!CaptureKind::Checkpoint.allows_span(1));
    assert!(!CaptureKind::Prefix.allows_span(0));
    assert!(CaptureKind::Prefix.allows_span(720));
    assert!(!CaptureKind::Prefix.allows_span(721));
    assert!(!CaptureKind::Transition(None).allows_span(720));
    assert!(CaptureKind::Transition(None).allows_span(2880));
    assert!(!CaptureKind::Transition(None).allows_span(2881));
}

fn captured_window(world: &World, observed: a2_sim::decision_corpus::ReplayInputs, chronicle_start: usize, from: u32, floor: u8) -> Result<(Vec<Call>, Vec<Row>)> {
    let until = world.time.0;
    let mut candidate_calls: BTreeSet<_> = observed.open_calls.into_iter().collect();
    let rows = observed.decisions.into_iter().map(|input| -> Result<Row> {
            if agent::decide(&input.before_decide, &world.content) != input.chosen {
                return Err(format!("owned view does not replay player {} at {}", input.before_decide.me.id.0, input.minute.0).into());
            }
            let baseline = agent::trace(&input.before_decide, &world.content);
            Ok(Row { input, baseline })
        }).collect::<Result<Vec<_>>>()?;
    let mut formed = BTreeMap::new();
    for event in world.chronicle.resident_from(chronicle_start) {
        let Some(id) = event.commitment else { continue; };
        match world.content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::RaidAnnounced) => { candidate_calls.insert(id); }
            Some(ChronicleName::RaidFormed) => { formed.insert(id, event.id); }
            _ => {}
        }
    }
    let mut requests = BTreeMap::<_, Vec<_>>::new();
    for message in world.standing.messages.iter().filter(|_| !candidate_calls.is_empty()) {
        if candidate_calls.contains(&message.commitment) {
            requests.entry(message.commitment).or_default().push((message.from, message.created));
        }
    }
    let mut calls = Vec::new();
    for id in candidate_calls {
        let c = world.standing.commitments.get(id.index()).ok_or("archived call absent from replay")?;
        let Proposal::RaidSignup { boss } = c.proposal else { continue; };
        if c.window.end.0 < from || c.created.0 > until || world.content.runtime.floor_of(world.content.bosses[boss.index()].location) != floor ||
            c.phase == CPhase::Proposed { continue; }
        let Some(location) = c.location else { continue; };
        let formed = formed.get(&c.id).copied();
        let attempt = formed.and_then(|id| observed.attempts.get(&id).copied());
        let active_at_end = formed.and_then(|id| world.raids.iter().find(|raid| raid.muster == Some(id))).map(|raid| raid.active);
        let muster = observed.muster.get(&c.id).map(|(at, people)|
            (*at, people.iter().map(|(player, reason)| (*player, reason.map(str::to_owned))).collect()));
        calls.push(Call { id: c.id, boss, caller: c.created_by, location, opened: c.created, meeting: c.window.clone(),
            duties: c.obligations.iter().map(|duty| (duty.who, duty.status.clone())).collect(),
            requests: requests.remove(&id).unwrap_or_default(), formed, active_at_end, attempt, muster });
    }
    calls.sort_by_key(|call| call.id);
    Ok((calls, rows))
}

fn capture_frontier(run: &Path, floor: u8, out: &Path) -> Result<()> {
    const STEP: u32 = 360;
    const DAYS: u32 = 15;
    let previous = floor.checked_sub(1).ok_or("invalid frontier floor")?;
    let meta = storage::retained_meta(run)?;
    let mut world = storage::restore_floor_for_timing(run, previous)?;
    let capture_executable = storage::code_identity()?;
    let mut checkpoint = hex(&world.hash());
    if world.seed != meta.seed || world.players.len() != meta.players as usize ||
        hex(&world.content_fp) != meta.content_fingerprint || hex(&world.battle_fp) != meta.battle_fingerprint ||
        !storage::read_inputs(&run.join("inputs.log"))?.is_empty() ||
        !meta.floors.iter().any(|f| f.floor == previous && f.minute == world.time.0 && f.hash == checkpoint) {
        return Err("frontier capture requires a matching input-free retained floor checkpoint".into());
    }
    let (target, boss) = world.content.floors.iter().filter_map(|f| f.boss.map(|boss| (f.number, boss)))
        .find(|&(_, boss)| world.bosses[boss.index()].fallen.is_none()).ok_or("no uncleared floor boss")?;
    if floor != target { return Err("requested floor is not the checkpoint frontier".into()); }
    let end = world.time.0.checked_add(DAYS * a2_base::time::MINUTES_PER_DAY).ok_or("frontier capture time overflow")?;
    fs::create_dir(out)?;
    let (mut total, mut shards) = (0, 0);
    while world.time.0 < end && world.bosses[boss.index()].fallen.is_none() && world.ended.is_none() {
        let from = world.time;
        let chronicle_start = world.chronicle.len();
        let observed = a2_sim::decision_corpus::capture_frontier(&mut world, SimTime(end.min(from.0 + STEP)), boss, MAX_ROWS)?;
        world.validate_invariants()?;
        let (calls, rows) = captured_window(&world, observed, chronicle_start, from.0, floor)?;
        let endpoint = hex(&world.hash());
        let corpus = Corpus { format: FORMAT, protocol: a2_protocol::PROTOCOL_VERSION, seed: meta.seed,
            saved_executable: meta.code.clone(), capture_executable: capture_executable.clone(),
            content: hex(&world.content_fp), battle: hex(&world.battle_fp), checkpoint,
            endpoint: endpoint.clone(), verified_saved_endpoint: false, from, until: world.time,
            floor, cap: MAX_ROWS, per_player: MAX_ROWS, focus_players: BTreeSet::new(), calls, rows };
        write_corpus(&out.join(format!("{:06}.json", from.0)), &corpus)?;
        total += corpus.rows.len();
        shards += 1;
        checkpoint = endpoint;
    }
    println!("seed {} floor {}: {total} decisions in {shards} shards; end minute {}; floor fell: {}; endpoint: {checkpoint}",
        meta.seed, floor, world.time.0, world.bosses[boss.index()].fallen.is_some());
    Ok(())
}

fn write_corpus(out: &Path, corpus: &Corpus) -> Result<()> {
    let file = fs::OpenOptions::new().write(true).create_new(true).open(out)?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer(&mut writer, corpus)?;
    writer.flush()?;
    Ok(())
}

#[cfg(test)]
#[test]
fn dense_frontier_capture_preserves_world_and_refuses_to_sample() {
    let mut content = crate::test_support::content().clone();
    content.population.count = 4;
    let boss = content.floors[0].boss.unwrap();
    let level = u8::try_from(content.bosses[boss.index()].raid_min_level).unwrap();
    let battle = a2_battle::BattlePack::default();
    let mut control = World::new(&content, &battle, 1);
    for player in &mut control.players { player.body.level = level; }
    let mut captured = control.clone();
    let mut insufficient = control.clone();
    let until = SimTime(1);
    control.run_until_floor_falls(until);
    let rows = a2_sim::decision_corpus::capture_frontier(&mut captured, until, boss, MAX_ROWS).unwrap().decisions;
    assert!(rows.len() > 1);
    assert_eq!(captured.hash(), control.hash());
    assert_eq!(a2_sim::decision_corpus::capture_frontier(&mut insufficient, until, boss, 1).err(),
        Some("dense capture row limit exceeded; reduce the window"));
    assert_eq!(insufficient.hash(), control.hash());
}

fn knows_call(view: &Observation, content: &Content, call: &Call) -> bool {
    let held = |name, value| content.runtime.fact(name).is_some_and(|kind| view.beliefs.iter().any(|b|
        b.fact.kind == kind && b.fact.a == u32::from(call.boss.0) && b.fact.b == call.caller.0 &&
        i64::from(b.value) == value && b.confidence.get() >= content.tuning.assumption_confidence));
    held(FactName::RaidMeeting, i64::from(call.meeting.start.0)) &&
        held(FactName::RaidMeetingLocation, i64::from(call.location.0))
}

fn signed(view: &Observation, call: &Call) -> bool {
    view.commitments.iter().any(|c| c.id == call.id && matches!(c.state, CommitmentState::Accepted | CommitmentState::Active) &&
        c.obligations.iter().any(|o| o.player == view.me.id && o.duty == ObligationDuty::Attend && o.state == ObligationState::Pending))
}

fn contact(view: &Observation, call: &Call) -> bool {
    view.here.players.iter().any(|p| p.player == call.caller) ||
        view.relationships.iter().any(|r| r.player == call.caller && r.friend && !r.dead)
}

fn joins(turn: &Turn, call: &Call) -> bool {
    turn.acts.iter().any(|act| matches!(act, Act::Propose { to, proposal: Proposal::RaidSignup { boss }, .. }
        if *to == call.caller && *boss == call.boss))
}

#[derive(Default, Serialize)]
struct Person {
    heard: bool,
    contact: bool,
    signup_allowed: bool,
    signup_turn: bool,
    signed: bool,
    recovering: bool,
    subjective_roster: i32,
    windows: Vec<AttendanceWindow>,
    wakes: Vec<AttendanceWake>,
}

#[derive(Serialize)]
struct AttendanceWake {
    free_at: SimTime,
    location: LocationId,
    travel_minutes: Option<u32>,
    earliest_arrival: Option<SimTime>,
    observed_action_ends: Option<SimTime>,
    heard: bool,
    contact: bool,
    signed: bool,
    level: u8,
    level_asked: u16,
    recovering: bool,
    grouped: bool,
    can_propose: bool,
    proposes_signup: bool,
}

impl AttendanceWake {
    fn available_to_plan(&self) -> bool {
        !self.recovering && !self.grouped && (self.signed || u16::from(self.level) >= self.level_asked)
    }

    fn potential_recruit(&self, at: SimTime) -> bool {
        !self.signed && self.available_to_plan() && self.can_propose && self.free_at < at
    }

    fn could_arrive(&self, at: SimTime) -> bool {
        self.earliest_arrival.is_some_and(|ready| ready <= at)
    }
}

fn arrival(free: SimTime, travel: Option<u32>) -> Option<SimTime> {
    free.0.checked_add(travel?).map(SimTime)
}

#[derive(Clone, Copy, Serialize)]
struct AttendanceWindow {
    ready: SimTime,
    available_until: SimTime,
    informed: bool,
    consent: bool,
    observed: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct AttendanceBound {
    possible: usize,
    informed: usize,
    signed: usize,
    observed: usize,
}

fn attendance_bound(people: &BTreeMap<PlayerId, Person>, at: SimTime) -> AttendanceBound {
    let mut bound = AttendanceBound { possible: 0, informed: 0, signed: 0, observed: 0 };
    for person in people.values() {
        let mut covering = person.windows.iter().filter(|w| w.ready <= at && at < w.available_until).peekable();
        if covering.peek().is_none() { continue; }
        bound.possible += 1;
        let (mut informed, mut signed, mut observed) = (false, false, false);
        for w in covering {
            informed |= w.informed;
            signed |= w.consent;
            observed |= w.observed;
        }
        bound.informed += usize::from(informed);
        bound.signed += usize::from(signed);
        bound.observed += usize::from(observed);
    }
    bound
}

fn temporal(call: &Call, rows: &[Row], turns: &[Turn], content: &Content) -> Value {
    let required = usize::from(content.bosses[call.boss.index()].raid_min_size);
    let mut people = BTreeMap::<PlayerId, Person>::new();
    for (row, turn) in rows.iter().zip(turns) {
        let row = &row.input;
        if !matching_through(row, content, call, call.muster.as_ref().map_or(call.meeting.start, |(at, _)| *at)) { continue; }
        let view = &row.before_decide;
        let (recovering, can_propose, roster, asked) = agent::raid_policy_conditions(view, content, call.boss, call.caller);
        let signed = signed(view, call);
        let person = people.entry(view.me.id).or_default();
        let heard = knows_call(view, content, call) || signed || view.me.id == call.caller;
        person.heard |= heard;
        person.recovering |= recovering;
        person.signed |= signed;
        person.subjective_roster = person.subjective_roster.max(roster);
        let travel_minutes = agent::travel_minutes(view, content, call.location);
        let wake = AttendanceWake {
            free_at: row.minute, location: view.me.location, travel_minutes,
            earliest_arrival: arrival(row.minute, travel_minutes), observed_action_ends: row.next_free,
            heard, contact: contact(view, call), signed, level: view.me.level, level_asked: asked,
            recovering, grouped: view.me.raid.is_some(), can_propose, proposes_signup: joins(turn, call),
        };
        person.contact |= wake.contact;
        person.signup_allowed |= wake.potential_recruit(call.meeting.start) && heard && wake.contact && wake.could_arrive(call.meeting.start);
        person.signup_turn |= wake.proposes_signup;
        if wake.available_to_plan() && let Some(ready) = wake.earliest_arrival &&
            let Some(available_until) = call.muster.as_ref().map_or(call.meeting.start, |(at, _)| *at).0.checked_add(1).map(SimTime) {
            person.windows.push(AttendanceWindow { ready, available_until, informed: heard, consent: signed, observed: false });
        }
        if signed && view.me.location == call.location && view.me.raid.is_none() &&
            row.applied.action_failure.is_none() &&
            matches!(row.chosen.action, Action::Wait { .. } | Action::HangOut { .. }) &&
            !row.chosen.acts.iter().any(|act| matches!(act, Act::Withdraw { commitment } if *commitment == call.id)) &&
            let Some(available_until) = row.next_free {
            person.windows.push(AttendanceWindow { ready: row.minute, available_until, informed: true, consent: true, observed: true });
        }
        person.wakes.push(wake);
    }
    let met = call.duties.iter().filter(|(_, status)| *status == OStatus::Met).map(|(id, _)| *id).collect::<BTreeSet<_>>().len();
    let signed_count = call.duties.iter().map(|(id, _)| *id).collect::<BTreeSet<_>>().len();
    let bound = attendance_bound(&people, call.meeting.start);
    let classification = observed_outcome(call, required, met);
    let conditional = (classification == "uncertain").then(|| sampled_failure(&people, call, required)).flatten();
    let recruits: Vec<_> = people.iter()
        .filter(|(id, person)| **id != call.caller && !person.signed && !call.duties.iter().any(|(signer, _)| signer == *id))
        .filter_map(|(id, person)| person.wakes.iter().any(|wake| wake.potential_recruit(call.meeting.start) &&
            wake.heard && wake.contact && wake.could_arrive(call.meeting.start)).then_some(id)).collect();
    json!({"id":call.id,"boss":call.boss,"caller":call.caller,"meeting":call.meeting,"authored_minimum":required,
        "classification":classification,"formed":call.formed,"attempt":call.attempt,
        "observed_signers":signed_count,"observed_attendees":met,"actual_muster":call.muster,
        "signing_shortfall":required.saturating_sub(signed_count),
        "observed_attendance_failure":observed_attendance_failure(call),
        "sampled_attendance_bound_at_start":bound,
        "sampled_attendance_bound_at_muster":call.muster.as_ref().map(|(at, _)| attendance_bound(&people, *at)),
        "sampled_recruit_windows":recruits,"conditional_classification":conditional,
        "people":people,"requests":call.requests,
        "missing":if classification=="uncertain" {Some("Complete wakes, notice delivery, consent, and activity intervals through muster; sampled nonexposure cannot rule out an eligible turn.")} else {None}})
}

fn observed_attendance_failure(call: &Call) -> Option<&'static str> {
    (call.formed.is_none() && call.muster.is_some() &&
        call.duties.iter().any(|(_, status)| *status == OStatus::Broken(BreakReason::NoShow)))
        .then_some("accepted-but-can't-attend-together")
}

fn sampled_failure(people: &BTreeMap<PlayerId, Person>, call: &Call, required: usize) -> Option<&'static str> {
    let at = call.meeting.start;
    let count = |test: &dyn Fn(&AttendanceWake) -> bool| people.iter().filter(|(id, p)| p.wakes.iter().any(|wake|
        wake.available_to_plan() && (wake.signed || **id == call.caller || wake.potential_recruit(at) && wake.contact) && test(wake))).count();
    let informed = count(&|wake| wake.heard);
    let arrived = count(&|wake| wake.heard && wake.could_arrive(at));
    if arrived >= required { return None; }
    if count(&|wake| wake.could_arrive(at)) >= required { return Some("feasible-but-can't-perceive"); }
    (informed >= required).then_some("heard-but-can't-arrive")
}

fn observed_outcome(call: &Call, required: usize, met: usize) -> &'static str {
    if call.attempt.is_some() { "attempted" }
    else if call.formed.is_some() && call.active_at_end == Some(false) { "dissolved-before-attempt" }
    else if call.formed.is_some() { "mustered" }
    else if call.muster.as_ref().is_some_and(|(_, assessed)| assessed.iter().map(|(player, _)| *player).collect::<BTreeSet<_>>().len() >= required && met < required) {
        "accepted-but-can't-attend-together"
    } else { "uncertain" }
}

fn matching(row: &DecisionInput, content: &Content, call: &Call) -> bool {
    matching_through(row, content, call, call.meeting.start)
}

fn matching_through(row: &DecisionInput, content: &Content, call: &Call, until: SimTime) -> bool {
    let view = &row.before_decide;
    call.opened <= row.minute && row.minute <= until &&
        (view.me.id == call.caller || signed(view, call) || knows_call(view, content, call) ||
            view.me.location == call.location || call.requests.iter().any(|(p, _)| *p == view.me.id))
}

fn crossed(before: &DecisionTrace, after: &DecisionTrace) -> Value {
    let methods: Vec<_> = before.methods.iter().filter_map(|old| {
        let new = after.methods.iter().find(|m| (m.id, m.goal) == (old.id, old.goal))?;
        (old.allowed != new.allowed).then_some((old.id, old.goal, old.allowed, new.allowed))
    }).collect();
    let proposals: Vec<_> = before.proposals.iter().filter_map(|old| {
        let new = after.proposals.iter().find(|m| m.message == old.message)?;
        (old.accept != new.accept).then_some((old.message, old.utility, new.utility, old.accept, new.accept))
    }).collect();
    let best = |trace: &DecisionTrace| trace.methods.iter().find(|m| m.allowed).map(|m| (m.id, m.goal, m.utility));
    let (old, new) = (best(before), best(after));
    let placement = |method: Option<(u16, Option<u8>, i32)>| method.map(|(id, goal, _)| (id, goal));
    let retained = (before.retention.as_ref().map(|r| r.retained), after.retention.as_ref().map(|r| r.retained));
    json!({"method_gate_or_binding":methods,"proposal_acceptance":proposals,
        "top_bindable_changed":if placement(old)!=placement(new) {Some((old,new))} else {None},
        "retention_changed":(retained.0!=retained.1).then_some(retained)})
}

fn apply_tuning(content: &mut Content, variant: &Content) -> Result<()> {
    if content.curves.iter().map(|c| (c.id, &c.name)).ne(variant.curves.iter().map(|c| (c.id, &c.name))) {
        return Err("tuning variant changes curve identities".into());
    }
    let mut compatible = variant.clone();
    compatible.curves.clone_from(&content.curves);
    compatible.tuning = content.tuning.clone();
    compatible.meta.sources.clone_from(&content.meta.sources);
    if compatible.fingerprint() != content.fingerprint() {
        return Err("tuning variant changes more than tuning and curves; capture compatible observations separately".into());
    }
    content.tuning = variant.tuning.clone();
    content.curves.clone_from(&variant.curves);
    Ok(())
}

fn load_corpus(corpus: &Path, release: &a2_release::InspectedRelease) -> Result<Corpus> {
    let file = fs::File::open(corpus)?;
    if file.metadata()?.len() > MAX_BYTES { return Err("policy corpus exceeds 1 GiB".into()); }
    let corpus: Corpus = serde_json::from_reader(BufReader::new(file))?;
    if corpus.format != FORMAT || corpus.protocol != a2_protocol::PROTOCOL_VERSION || corpus.rows.len() > MAX_ROWS {
        return Err("unsupported policy corpus format, protocol, or row count".into());
    }
    if hex(&release.packs().content().fingerprint()) != corpus.content || hex(&release.packs().battle().fingerprint()) != corpus.battle {
        return Err("policy corpus and source pack fingerprints differ; supply its source release".into());
    }
    Ok(corpus)
}

fn evaluate(corpus: &Path, release: &Path, tuning: Option<&Path>, placement: Option<NoticePlacement>, position: bool, control: Option<&MainControl>) -> Result<()> {
    let release = a2_release::inspect(release)?;
    let corpus = load_corpus(corpus, &release)?;
    if let Some(control) = control {
        control.require_capture(&corpus.capture_executable)?;
        control.require_saved(&corpus.saved_executable)?;
    }
    let mut content = release.packs().content().as_ref().clone();
    if let Some(tuning) = tuning {
        let variant = a2_release::inspect(tuning)?;
        apply_tuning(&mut content, variant.packs().content())?;
    }
    let mut people = BTreeSet::new();
    let mut affected_calls = BTreeSet::new();
    let mut changes = 0;
    let mut after_review_changes = 0;
    let mut decisions = Vec::new();
    let mut evaluations = Vec::new();
    let mut notice_turns = Vec::new();
    for row in &corpus.rows {
        let view = &row.input.before_decide;
        if view.protocol != corpus.protocol || view.me.id != row.input.before_review.me.id {
            return Err("invalid decision identity".into());
        }
        let turn = agent::decide(view, &content);
        let mut reviewed = view.clone();
        let (mind, review_cause) = agent::review_with_cause(&row.input.before_review, &content);
        reviewed.mind = mind;
        let reviewed_turn = agent::decide(&reviewed, &content);
        let trace = agent::trace(view, &content);
        if let Some((mut overlay, exposure)) = placement.and_then(|p| p.overlay(view, row.input.minute, &corpus.calls, &content)) {
            notice::refresh_signup_offers(&mut overlay, view, &content, corpus.seed);
            let next = agent::decide(&overlay, &content);
            let signup: Vec<_> = corpus.calls.iter().filter(|call| exposure.contains(&call.id) && joins(&next, call) && !joins(&turn, call))
                .map(|call| {
                    let route = agent::travel_minutes(&overlay, &content, call.location);
                    let (recovering, can_propose, _, level_asked) = agent::raid_policy_conditions(&overlay, &content, call.boss, call.caller);
                    json!({"call":call.id,"contact_perceived":contact(&overlay, call),"free_at":row.input.minute,"travel_minutes":route,
                        "earliest_arrival":arrival(row.input.minute, route),"advertised_start":call.meeting.start,
                        "recovering":recovering,"can_propose":can_propose,"level":overlay.me.level,"level_asked":level_asked})
                }).collect();
            notice_turns.push(json!({"player":view.me.id,"minute":row.input.minute,"calls":exposure,
                "changed":next != turn,"turn":(next != turn).then_some(next),"new_signup":signup}));
        }
        let changed = turn != row.input.chosen;
        let reviewed_changed = reviewed_turn != row.input.chosen;
        changes += usize::from(changed);
        after_review_changes += usize::from(reviewed_changed);
        let calls: Vec<_> = corpus.calls.iter().filter(|call| matching(&row.input, &content, call)).map(|call| call.id).collect();
        people.insert(view.me.id);
        affected_calls.extend(calls.iter().copied());
        let mut decision = json!({"player":view.me.id,"minute":row.input.minute,"calls":calls,
            "changed":changed,"change":changed.then_some((&row.input.chosen,&turn)),
            "after_review_change":reviewed_changed.then_some(&reviewed_turn),
            "crossed":crossed(&row.baseline,&trace),
            "clear_boss_blockers":agent::clear_boss_method_blockers(view,&content)});
        if position {
            let floor_of = |location| content.runtime.floor_of(location);
            decision["position"] = json!({"probe":agent::position_probe(view,&content,corpus.floor),
                "location_floor":floor_of(view.me.location),
                "travel_floor":match turn.action {Action::Travel {to} => Some(floor_of(to)), _ => None},
                "review_cause":review_cause,
                "reviewed_method":reviewed.mind.intention.as_ref().map(|i| i.method),
                "hub":content.floor_hub(corpus.floor)});
        }
        decisions.push(decision);
        evaluations.push(turn);
    }
    let calls: Vec<_> = corpus.calls.iter().map(|call| temporal(call, &corpus.rows, &evaluations, &content)).collect();
    let ladder = a2_content::ladder::rung(corpus.floor).map(|r| json!({"floor":r.floor,"lord_level":r.lord_level,"field_boss_level":r.field_boss_level,"inn_bed_col":r.bed_price}));
    serde_json::to_writer(std::io::stdout().lock(), &json!({"format":FORMAT,"seed":corpus.seed,"floor":corpus.floor,
        "checkpoint":corpus.checkpoint,"endpoint":corpus.endpoint,"verified_saved_endpoint":corpus.verified_saved_endpoint,
        "source_executable":corpus.saved_executable,"source_content":corpus.content,"source_battle":corpus.battle,
        "from":corpus.from,"until":corpus.until,"row_cap":corpus.cap,"per_player_cap":corpus.per_player,
        "focus_players":corpus.focus_players,
        "capture_executable":corpus.capture_executable,"evaluator_executable":storage::code_identity()?,
        "control_source":control.map(|control| &control.source_commit),
        "candidate_pack":hex(&content.fingerprint()),"ladder":ladder,"distinct_people":people.len(),"distinct_calls_exposed":affected_calls.len(),
        "changes":changes,"changes_after_review_with_frozen_perception":after_review_changes,
        "exact":"Production decide and trace on the recorded post-review observation only",
        "conditional":"Review keeps derived opportunities frozen. Attendance at the advertised start uses sampled known routes and assumes candidate stays and consent where not recorded. Observed wait intervals are scheduled, not proof against interruption; actual muster is separate.",
        "unresolved":"Changed observations, new wakes, new contact or consent, later trajectory and anything absent from the bounded capture",
        "notice_trial":placement.map(|placement| json!({"placement":placement,"verdict":"conditional",
            "assumptions":"The relevant posting remains live and is read at this sampled wake, the actor recalls both published facts, and newly generated signup offers pass cooldown. Mind, routes, company and other opportunities stay frozen. No resolver outcome is replayed.",
            "turns":notice_turns})),
        "decisions":decisions,"calls":calls}))?;
    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_rejects_a_non_main_source_or_another_capture_executable() {
        let mut control = MainControl { source_commit: "main".into(), source_binding: "isolated-main-build".into(),
            dirty: false, executable_blake3: "expected".into() };
        assert!(control.require_main("main").is_ok());
        assert!(control.require_capture("expected").is_ok());
        assert!(control.require_capture("candidate").is_err());
        assert!(control.require_saved("candidate").is_err());
        assert!(control.require_main("other-revision").is_err());
        control.dirty = true;
        assert!(control.require_main("main").is_err());
        control.dirty = false;
        control.source_binding = "recorded source".into();
        assert!(control.require_main("main").is_err());
    }

    fn call() -> Call {
        Call { id: CommitmentId(1), boss: BossId(0), caller: PlayerId(0), location: LocationId(0), opened: SimTime(1),
            meeting: Window { start: SimTime(60), end: SimTime(120) }, duties: vec![], requests: vec![],
            formed: None, active_at_end: None, attempt: None, muster: None }
    }

    #[test]
    fn arrival_bound_requires_a_known_route() {
        assert_eq!(arrival(SimTime(40), None), None);
        assert_eq!(arrival(SimTime(40), Some(20)), Some(SimTime(60)));
        assert_eq!(arrival(SimTime(u32::MAX), Some(1)), None);
    }

    #[test]
    fn a_recruit_needs_contact_and_timely_arrival_at_the_same_wake() {
        let call = call();
        let wake = |minute, contact, heard| AttendanceWake {
            free_at: SimTime(minute), location: call.location,
            travel_minutes: Some(10), earliest_arrival: Some(SimTime(minute + 10)),
            observed_action_ends: None, heard, contact, signed: false, level: 10, level_asked: 10,
            recovering: false, grouped: false, can_propose: true, proposes_signup: false,
        };
        let mut people = BTreeMap::from([(PlayerId(1), Person {
            wakes: vec![wake(40, false, true), wake(55, true, true)], ..Person::default()
        })]);
        assert_eq!(sampled_failure(&people, &call, 1), Some("heard-but-can't-arrive"));
        people.get_mut(&PlayerId(1)).unwrap().wakes.push(wake(40, true, false));
        assert_eq!(sampled_failure(&people, &call, 1), Some("feasible-but-can't-perceive"));
        people.get_mut(&PlayerId(1)).unwrap().wakes.push(wake(40, true, true));
        assert_eq!(sampled_failure(&people, &call, 1), None);
    }

    #[test]
    fn tuning_accepts_overlay_provenance_but_not_a_changed_world_rule() {
        let mut base = Content::empty("test");
        let mut overlay = base.clone();
        overlay.meta.sources.push(a2_content::SourceFile { path: "overlay/tuning.kdl".into(), blake3: [1; 32] });
        overlay.tuning.offer_threshold = 250;
        apply_tuning(&mut base, &overlay).unwrap();
        assert_eq!(base.tuning.offer_threshold, 250);
        assert!(base.meta.sources.is_empty());
        overlay.interactive_scene = true;
        overlay.tuning.offer_threshold = 300;
        assert!(apply_tuning(&mut base, &overlay).is_err());
        assert_eq!(base.tuning.offer_threshold, 250);
    }

    #[test]
    fn attendance_intersects_intervals_at_the_meeting_and_counts_distinct_people() {
        let call = call();
        let window = AttendanceWindow { ready: SimTime(40), available_until: SimTime(80), informed: true, consent: true, observed: true };
        let third = AttendanceWindow { informed: false, consent: false, observed: false, ..window };
        let wake = |window: AttendanceWindow| AttendanceWake {
            free_at: SimTime(30), location: call.location, travel_minutes: Some(window.ready.0 - 30),
            earliest_arrival: Some(window.ready), observed_action_ends: Some(window.available_until),
            heard: window.informed, contact: true, signed: window.consent, level: 10, level_asked: 10,
            recovering: false, grouped: false, can_propose: true, proposes_signup: false,
        };
        let mut people = BTreeMap::from([
            (PlayerId(1), Person { windows: vec![window, window], wakes: vec![wake(window), wake(window)], ..Person::default() }),
            (PlayerId(2), Person { windows: vec![window], wakes: vec![wake(window)], ..Person::default() }),
            (PlayerId(3), Person { windows: vec![third], wakes: vec![wake(third)], ..Person::default() }),
        ]);
        let bound = attendance_bound(&people, SimTime(60));
        assert_eq!(bound, AttendanceBound { possible: 3, informed: 2, signed: 2, observed: 2 });
        assert_eq!(sampled_failure(&people, &call, 3), Some("feasible-but-can't-perceive"));
        let person = people.get_mut(&PlayerId(3)).unwrap();
        person.windows[0] = AttendanceWindow { ready: SimTime(61), informed: true, ..third };
        person.wakes[0] = wake(person.windows[0]);
        assert_eq!(sampled_failure(&people, &call, 3), Some("heard-but-can't-arrive"));
        assert_eq!(attendance_bound(&people, SimTime(80)).possible, 0);
    }

    #[test]
    fn failed_muster_needs_distinct_pending_signers() {
        let mut call = call();
        call.muster = Some((SimTime(65), vec![(PlayerId(0), None), (PlayerId(1), None), (PlayerId(1), Some("busy".into()))]));
        assert_eq!(observed_outcome(&call, 3, 2), "uncertain");
        call.muster.as_mut().unwrap().1[2].0 = PlayerId(2);
        assert_eq!(observed_outcome(&call, 3, 2), "accepted-but-can't-attend-together");
    }

    #[test]
    fn a_no_show_is_reported_even_when_filling_the_roster_was_also_a_problem() {
        let mut call = call();
        call.duties = vec![(PlayerId(0), OStatus::Met), (PlayerId(1), OStatus::Broken(BreakReason::NoShow))];
        assert_eq!(observed_attendance_failure(&call), None);
        call.muster = Some((SimTime(60), vec![(PlayerId(0), None), (PlayerId(1), Some("busy".into()))]));
        assert_eq!(observed_outcome(&call, 3, 1), "uncertain");
        assert_eq!(observed_attendance_failure(&call), Some("accepted-but-can't-attend-together"));
    }

    #[test]
    fn dissolution_is_only_before_attempt_when_no_attempt_was_recorded() {
        let mut call = call();
        call.formed = Some(EventId(2));
        call.active_at_end = Some(false);
        assert_eq!(observed_outcome(&call, 3, 3), "dissolved-before-attempt");
        call.attempt = Some(EventId(3));
        assert_eq!(observed_outcome(&call, 3, 3), "attempted");
    }
}
