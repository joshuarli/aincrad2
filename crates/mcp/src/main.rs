//! A stdio controller session backed by the shared lockstep simulation.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
#[allow(clippy::disallowed_types, reason = "Host elapsed time is diagnostic metadata, outside simulation state.")]
use std::time::Instant;

use a2_base::ids::PlayerId;
use a2_content::Content;
use a2_mcp::{ControllerSession, verb_parameter_schemas};
use a2_protocol::{JournalEntry, Observation, Turn};
use a2_sim::{World, world::hex};
use clap::Parser;
use serde_json::{Value, json};

#[derive(Parser)]
#[command(about = "Control a player through subjective MCP tools over stdio")]
struct Args {
    #[arg(long)] content: PathBuf,
    /// The battle rules fights are resolved under: a directory of rules or a compiled pack.
    #[arg(long, default_value = "content")] battle_content: PathBuf,
    #[arg(long)] seed: u64,
    #[arg(long)] external: u32,
    #[arg(long)] run: PathBuf,
}

struct Session {
    world: World,
    player: PlayerId,
    root: PathBuf,
    #[allow(clippy::disallowed_types, reason = "Host elapsed time is diagnostic metadata, outside simulation state.")]
    started: Instant,
    code: String,
}

impl Session {
    fn save(&self) -> Result<(), String> {
        let write = |name: &str, bytes: Vec<u8>| fs::write(self.root.join(name), bytes).map_err(|err| err.to_string());
        write("snapshots/final.bin", self.world.snapshot())?;
        write("chronicle.bin", postcard::to_allocvec(&self.world.chronicle).map_err(|err| err.to_string())?)?;
        write("propagation.bin", postcard::to_allocvec(&self.world.propagation).map_err(|err| err.to_string())?)?;
        write("story-log.bin", postcard::to_allocvec(&a2_analysis::stories::observe(&self.world, &self.world.content)).map_err(|err| err.to_string())?)?;
        let mut inputs = Vec::new();
        for input in &self.world.input_log {
            let frame = postcard::to_allocvec(input).map_err(|err| err.to_string())?;
            let length = u32::try_from(frame.len()).map_err(|err| err.to_string())?;
            inputs.extend_from_slice(&length.to_le_bytes());
            inputs.extend_from_slice(&frame);
        }
        write("inputs.log", inputs)?;
        let end_reason = match &self.world.ended {
            Some(a2_sim::state::EndReason::FloorCleared { .. }) => "floor-cleared",
            Some(a2_sim::state::EndReason::AllDead) => "all-dead",
            Some(a2_sim::state::EndReason::Stalled) => "stalled",
            None if !self.world.players[self.player.index()].is_alive() => "external-dead",
            None => "external-pending",
        };
        let meta = json!({
            "format":1,"seed":self.world.seed,"content_fingerprint":hex(&self.world.content_fp),"battle_fingerprint":hex(&self.world.battle_fp),
            "code":self.code,"players":self.world.players.len(),"day_cap":365,
            "end_reason":end_reason,"final_hash":hex(&self.world.hash()),
            "elapsed_micros":u64::try_from(self.started.elapsed().as_micros()).map_err(|err| err.to_string())?
        });
        write("meta.json", serde_json::to_vec_pretty(&meta).map_err(|err| err.to_string())?)
    }
}

impl ControllerSession for Session {
    fn observation(&self) -> Result<Observation, String> { Ok(self.world.observe(self.player)) }

    fn submit(&mut self, turn: Turn) -> Result<Observation, String> {
        let pending = self.world.pending_decision().ok_or("run has no pending decision")?;
        if pending.player != self.player { return Err("another external player has the pending decision".into()); }
        let _report = self.world.submit_external(self.player, turn);
        self.world.advance_until_external();
        self.save()?;
        self.observation()
    }

    fn journal(&self, days: Option<u32>) -> Result<Vec<JournalEntry>, String> {
        let minimum = days.map(|days| self.world.time.day().saturating_sub(days));
        Ok(self.world.journal(self.player).into_iter()
            .filter(|event| minimum.is_none_or(|day| event.time.day() >= day)).collect())
    }

    fn verbs(&self) -> Result<Value, String> {
        let schemas = verb_parameter_schemas();
        let mut authored: Vec<_> = self.world.content.verbs.iter().map(|verb| verb.name.as_str()).collect();
        authored.sort();
        let expected: Vec<_> = schemas.iter().map(|(name, _)| name.as_str()).collect();
        if authored != expected { return Err("content and protocol verb sets differ".into()); }
        let mut verbs = Vec::new();
        for verb in self.world.content.verbs.iter().filter(|verb| !self.world.content.is_retired(verb.id)) {
            let schema = &schemas.iter().find(|(name, _)| *name == verb.name)
                .ok_or_else(|| format!("content verb {} has no protocol schema", verb.name))?.1;
            verbs.push(json!({"id":verb.id,"name":verb.name,"description":verb.describe,"kind":verb.kind,"min_minutes":verb.min_minutes,"max_minutes":verb.max_minutes,"fatigue_per_hour":verb.fatigue_per_hour,"parameters":schema}));
        }

        Ok(Value::Array(verbs))
    }
}

// Reserve a fresh run directory so earlier artifacts cannot be overwritten.
fn create_run_directory(root: &Path) -> Result<(), String> {
    if let Some(parent) = root.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    fs::create_dir(root).map_err(|err| err.to_string())?;
    fs::create_dir(root.join("snapshots")).map_err(|err| err.to_string())
}

fn run(args: Args) -> Result<(), String> {
    let content = if args.content.is_dir() {
        a2_cardinal::compile(&args.content).map_err(|err| format!("{err:?}"))?
    } else {
        Content::from_bytes(&fs::read(&args.content).map_err(|err| err.to_string())?).map_err(|err| err.to_string())?
    };
    let battle = if args.battle_content.is_dir() {
        a2_cardinal::battle::compile_battle(&args.battle_content).map_err(|err| format!("{err:?}"))?
    } else {
        a2_battle::BattlePack::from_bytes(&fs::read(&args.battle_content).map_err(|err| err.to_string())?).map_err(|err| err.to_string())?
    };
    a2_cardinal::battle::check_bridge(&content, &battle).map_err(|err| format!("{err:?}"))?;
    let mut world = World::new(&content, &battle, args.seed);
    let player = PlayerId(args.external);
    world.setup_external(player, 0)?;
    let initial = world.snapshot();
    // The run names the exact program that made it: the digest of this executable's bytes.
    let code = hex(blake3::hash(&fs::read(std::env::current_exe().map_err(|err| err.to_string())?).map_err(|err| err.to_string())?).as_bytes());
    create_run_directory(&args.run)?;
    fs::write(args.run.join("content.pack"), content.to_bytes()).map_err(|err| err.to_string())?;
    fs::write(args.run.join("battle.pack"), battle.to_bytes()).map_err(|err| err.to_string())?;
    fs::write(args.run.join("snapshots/d000.bin"), initial).map_err(|err| err.to_string())?;
    world.advance_until_external();
    #[allow(clippy::disallowed_types, reason = "Host elapsed time is diagnostic metadata, outside simulation state.")]
    let started = Instant::now();
    let mut session = Session { world, player, root: args.run, started, code };
    session.save()?;
    a2_mcp::serve(&mut session, io::stdin().lock(), io::stdout().lock()).map_err(|err| err.to_string())?;
    session.save()
}

fn main() {
    if let Err(err) = run(Args::parse()) {
        eprintln!("a2-mcp: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One `tools/call` over the wire, and what the tool returned.
    fn call(session: &mut Session, name: &str, arguments: Value) -> Value {
        let line = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":arguments}}).to_string();
        let response = a2_mcp::handle_line(session, &line).expect("a call is answered");
        assert_eq!(response["result"]["isError"], false, "{name}: {response}");
        response["result"]["structuredContent"]["data"].clone()
    }

    #[test]
    fn a_fight_is_played_to_its_end_through_the_tools_every_controller_has() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let content = a2_cardinal::compile(&root.join("content")).unwrap();
        let battle = a2_cardinal::battle::compile_battle_unlocked(&root.join("content")).unwrap().0;
        let mut world = World::new(&content, &battle, 1);
        let player = PlayerId(0);
        world.setup_external(player, 0).unwrap();
        world.advance_until_external();
        let run = std::env::temp_dir().join(format!("a2-mcp-fight-{}", std::process::id()));
        let _ = fs::remove_dir_all(&run);
        create_run_directory(&run).unwrap();
        #[allow(clippy::disallowed_types, reason = "Host elapsed time is diagnostic metadata, outside simulation state.")]
        let mut session = Session { world, player, root: run.clone(), started: Instant::now(), code: String::new() };
        // Out to the nearest place where things are met, and an hour's hunting there.
        let status = call(&mut session, "status", json!({}));
        assert!(status["battle"].is_null());
        let field = status["here"]["routes"].as_array().unwrap().iter().map(|route| route["to"]["id"].as_u64().unwrap())
            .find(|id| { let place = &content.locations[*id as usize]; !place.safe && place.encounter_table.is_some() }).expect("a field lies next to the first town");
        // Fighting by hand is a policy, set like any other; the rest of the policy stays as it was.
        let mut policy = status["self"]["policy"].clone();
        assert_eq!(policy["fights"], "habit");
        policy["fights"] = json!("by-hand");
        let arrived = call(&mut session, "act", json!({"turn":{"acts":[{"set-policy":{"policy":policy}}],"action":{"travel":{"to":field}}}}));
        // The road itself may be fought over: every question, on the road or in the field, is answered the same way.
        let mut view = arrived;
        let (mut answered, mut hunted) = (0, false);
        for _ in 0..3000 {
            if view["self"]["alive"] == false { break; }
            if let Some(request) = view["battle"].as_object() {
                let options = request["options"].as_array().unwrap();
                assert!(!options.is_empty() && options.len() <= 48);
                let foes: Vec<u64> = request["enemies"].as_array().unwrap().iter().map(|enemy| enemy["actor"].as_u64().unwrap()).collect();
                let cut = options.iter().position(|option| option["target"].as_u64().is_some_and(|target| foes.contains(&target)) && option["ability"] == "slash").unwrap_or(0);
                view = call(&mut session, "act", json!({"turn":{"acts":[],"action":{"battle-move":{"option":cut,"aim":null}}}}));
                answered += 1;
            } else if !hunted {
                view = call(&mut session, "act", json!({"turn":{"acts":[],"action":{"hunt":{"hours":1}}}}));
                hunted = true;
            } else { break; }
        }
        assert!(hunted && answered > 3, "fights were played by hand through the tools: {answered} choices");
        assert!(session.world.pending_battle().is_none(), "and played to their end");
        assert!(session.world.fight_count > 0);
        let moves = session.world.input_log.iter().filter(|input| matches!(input.turn.action, a2_protocol::Action::BattleMove { .. })).count();
        assert_eq!(moves, answered, "each choice is one logged turn");
        session.world.validate_invariants().unwrap();
        fs::remove_dir_all(run).unwrap();
    }

    #[test]
    fn new_run_creates_missing_parents_and_preserves_existing_artifacts() {
        let base = std::env::temp_dir().join(format!("a2-mcp-directory-{}", std::process::id()));
        fs::create_dir(&base).unwrap();
        let root = base.join("missing-parent/run");
        create_run_directory(&root).unwrap();
        fs::write(root.join("existing"), b"preserve").unwrap();
        assert!(create_run_directory(&root).is_err());
        assert_eq!(fs::read(root.join("existing")).unwrap(), b"preserve");
        assert!(root.join("snapshots").is_dir());
        fs::remove_dir_all(base).unwrap();
    }
}
