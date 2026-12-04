#![allow(clippy::print_stdout)]

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use a2_battlelab::lab::{Lab, Result, Sources, recorder};
use a2_battlelab::{bench, check, coverage, diff, sweep, tell};
use lexopt::prelude::*;

const HELP: &str = "Workbench for the battle engine

Usage: battlelab [SOURCES] <COMMAND> [SOURCES]

Commands:
  run <SCENARIO> [--seed <SEED>] [--recorder <RECORDER>] [--cell <CELL>] [-o, --out <OUT>]
      Run one fight and print its events. --seed defaults to 1, --recorder (off, log or full)
      to log, --cell (which cell of a vary/matrix scenario to run) to 0. -o saves the recorded
      outcome for `trace-diff`.
  digests [--seed <SEED>]
      Print one digest per scenario marked for the determinism run: the state and log
      of every cell at this seed. Two processes must print the same lines. --seed defaults to 1.
  sweep <SCENARIO> [--seeds <A..B>] [--json]
      Run every cell of a scenario over a seed range and count what happened. The range is
      inclusive and defaults to the scenario's own.
  narrate <SCENARIO> [--seed <SEED> | --seeds <A..B>] [--tier <TIER>] [--viewpoint <VIEWPOINT>] [--explain] [--cell <CELL>]
      Tell one fight as prose. --seed defaults to 1, --tier to full, --viewpoint to omniscient
      (or a combatant's scenario name), --cell to 0. --explain shows, after each sentence,
      the template and evidence behind it. --seeds tells every fight of an inclusive range, each
      under a line naming its seed and followed by its headline, to read many fights in one go.
  coverage <SCENARIO> [--seeds <A..B>]
      Narrate a seed range and report what told which events, and what never spoke. The range
      is inclusive and defaults to the scenario's own.
  measure [SCENARIO...] [--seeds <A..B>] [--detail]
      How the narration of each scenario reads over a seed range: prose rows per fight, the share of
      the commonest sentence shape, gauge-only sentences and what the narration lint finds. With no
      scenario, the standard set. --seeds defaults to 1..20; --detail lists the findings.
  explain <SCENARIO> --event <EVENT> [--seed <SEED>] [--cell <CELL>]
      Show an event, everything it caused, and the recorded calculation behind each step.
      --seed defaults to 1, --cell to 0.
  html <SCENARIO> -o, --out <OUT> [--seed <SEED>] [--viewpoint <VIEWPOINT>] [--cell <CELL>]
      Write one fight as a standalone HTML page. --seed defaults to 1, --viewpoint to
      omniscient, --cell to 0.
  trace-diff <A> <B>
      Report the first event at which two saved runs diverge.
  bench <SCENARIO> [--fights <FIGHTS>]
      Time fights under each recorder. --fights defaults to 2000.
  tournament [--seeds <SEEDS>] [--only <TITLE>] [--json]
      Fight every weapon against every weapon and every doctrine against every doctrine; report
      who beats whom and whether anything beats nearly everything. --seeds is the number of
      seeds a pairing is fought over, each from both sides (default 150). --json prints the
      tables as JSON instead of standings.
  check [--full] [--docs] [--only <SUITE>]
      Run the health suites; nonzero exit on any failure. --full includes the heavy sweeps,
      --docs checks that every crate is in the layout blocks instead of running the engine, --only runs a single suite by name.
  audit [--check] [--review <JSON>]
      Export the versioned inventory and named production contracts as JSON. --check validates
      every production semantic review field against its contract and required fixture.
      --review defaults to docs/battle/semantic-review.json.
  help
      Print this help.

Sources (accepted before or after the command, for every command):
  --content <DIR>    Battle rules directory [default: content]
  --layer <DIR>      A further rules directory layered on the battle rules: what tests need and Floor 1 does not ship [default: tests/battle/content]
  --scenarios <DIR>  Scenario directory [default: tests/battle/scenarios]
  --text <DIR>       Narration directory [default: content]

Options:
  -h, --help  Print this help (also accepted after a command); a bare battlelab prints it too

Examples:
  battlelab run duel-mirror --seed 7 --recorder full -o target/duel.json
  battlelab digests --seed 1
  battlelab sweep duel-mirror --seeds 1..20 --json
  battlelab narrate duel-mirror --seed 3 --tier full --explain
  battlelab coverage duel-mirror --seeds 1..20
  battlelab measure duel-mirror --seeds 1..20 --detail
  battlelab explain duel-mirror --event 12 --seed 3
  battlelab html duel-mirror -o target/duel.html --seed 3
  battlelab trace-diff target/duel.json target/duel-b.json
  battlelab bench duel-mirror --fights 500
  battlelab tournament --seeds 20 --only Knacks --json
  battlelab check --only boss-tail
  battlelab audit --check --review docs/battle/semantic-review.json
  battlelab help
";

/// Every command name `parse` accepts, so an unknown one is reported before its options are read.
const COMMANDS: [&str; 13] = ["run", "digests", "sweep", "narrate", "coverage", "measure", "explain", "html", "trace-diff", "bench", "tournament", "check", "audit"];

struct Cli {
    sources: Sources,
    cmd: Cmd,
}

enum Cmd {
    Audit { check:bool, review:PathBuf },
    Run { scenario: String, seed: u64, recorder: String, cell: usize, out: Option<PathBuf> },
    Digests { seed: u64 },
    Sweep { scenario: String, seeds: Option<String>, json: bool },
    Narrate { scenario: String, seed: u64, seeds: Option<String>, tier: String, viewpoint: String, explain: bool, cell: usize },
    Coverage { scenario: String, seeds: Option<String> },
    Measure { scenarios: Vec<String>, seeds: Option<String>, detail: bool },
    Explain { scenario: String, seed: u64, event: u32, cell: usize },
    Html { scenario: String, seed: u64, viewpoint: String, cell: usize, out: PathBuf },
    TraceDiff { a: PathBuf, b: PathBuf },
    Bench { scenario: String, fights: u64 },
    Tournament { seeds: u32, only: Option<String>, json: bool },
    Check { full: bool, docs: bool, only: Option<String> },
}

enum Parsed { Help, Run(Cli) }

type ParseResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn path(parser: &mut lexopt::Parser) -> ParseResult<PathBuf> { Ok(parser.value()?.into()) }

fn text(parser: &mut lexopt::Parser) -> ParseResult<String> { Ok(parser.value()?.string()?) }

/// The value after `flag`, read as a `T`; the error names the flag and what was given.
fn number<T: std::str::FromStr>(parser: &mut lexopt::Parser, flag: &str) -> ParseResult<T> where T::Err: std::fmt::Display {
    let given = text(parser)?;
    given.parse().map_err(|error| format!("invalid value '{given}' for {flag}: {error}").into())
}

/// An option the command needs that was never given.
fn required<T>(value: Option<T>, flag: &str) -> ParseResult<T> { value.ok_or_else(|| format!("missing required option {flag}").into()) }

/// Exactly the positional arguments a command names, in order: too few or too many is an error.
fn positionals<const N: usize>(values: Vec<OsString>, names: [&str; N]) -> ParseResult<[String; N]> {
    if values.len() > N { return Err(format!("unexpected argument '{}'", values[N].to_string_lossy()).into()); }
    let values = values.into_iter().map(|value| value.string()).collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(<[String; N]>::try_from(values).map_err(|values| format!("missing argument <{}>", names[values.len()]))?)
}

fn parse(args: impl IntoIterator<Item = OsString>) -> ParseResult<Parsed> {
    let mut parser = lexopt::Parser::from_args(args);
    let mut sources = Sources::default();
    let mut name: Option<String> = None;
    let mut values = Vec::new();
    let (mut seed, mut cell, mut fights, mut seed_count, mut event) = (None::<u64>, None::<usize>, None::<u64>, None::<u32>, None::<u32>);
    let (mut recorder_mode, mut tier, mut viewpoint, mut seeds, mut only) = (None, None, None, None, None);
    let (mut out, mut review) = (None::<PathBuf>, None::<PathBuf>);
    let (mut json, mut explain, mut full, mut docs, mut audit_check, mut detail) = (false, false, false, false, false, false);
    while let Some(arg) = parser.next()? {
        // Sources and help are accepted anywhere: before the command they set the defaults for it, after it they override.
        let command = name.as_deref();
        match (command, arg) {
            (_, Short('h') | Long("help")) => return Ok(Parsed::Help),
            (_, Long("content")) => sources.content = path(&mut parser)?,
            (_, Long("layer")) => sources.layer = path(&mut parser)?,
            (_, Long("scenarios")) => sources.scenarios = path(&mut parser)?,
            (_, Long("text")) => sources.text = path(&mut parser)?,
            (None, Value(value)) => {
                let value = value.string()?;
                if value == "help" { return Ok(Parsed::Help); }
                if !COMMANDS.contains(&value.as_str()) { return Err(format!("unknown command '{value}'; see --help").into()); }
                name = Some(value);
            }
            (Some(_), Value(value)) => values.push(value),
            (Some("run" | "digests" | "narrate" | "explain" | "html"), Long("seed")) => seed = Some(number(&mut parser, "--seed")?),
            (Some("run" | "narrate" | "explain" | "html"), Long("cell")) => cell = Some(number(&mut parser, "--cell")?),
            (Some("run"), Long("recorder")) => recorder_mode = Some(text(&mut parser)?),
            (Some("run" | "html"), Short('o') | Long("out")) => out = Some(path(&mut parser)?),
            (Some("narrate"), Long("tier")) => tier = Some(text(&mut parser)?),
            (Some("narrate" | "html"), Long("viewpoint")) => viewpoint = Some(text(&mut parser)?),
            (Some("narrate"), Long("explain")) => explain = true,
            (Some("sweep" | "coverage" | "measure" | "narrate"), Long("seeds")) => seeds = Some(text(&mut parser)?),
            (Some("sweep" | "tournament"), Long("json")) => json = true,
            (Some("explain"), Long("event")) => event = Some(number(&mut parser, "--event")?),
            (Some("bench"), Long("fights")) => fights = Some(number(&mut parser, "--fights")?),
            (Some("tournament"), Long("seeds")) => seed_count = Some(number(&mut parser, "--seeds")?),
            (Some("measure"), Long("detail")) => detail = true,
            (Some("check"), Long("full")) => full = true,
            (Some("check"), Long("docs")) => docs = true,
            (Some("check" | "tournament"), Long("only")) => only = Some(text(&mut parser)?),
            (Some("audit"),Long("check"))=>audit_check=true,
            (Some("audit"),Long("review"))=>review=Some(path(&mut parser)?),
            (_, arg) => return Err(arg.unexpected().into()),
        }
    }
    let Some(name) = name else { return Ok(Parsed::Help) };
    let (seed, cell) = (seed.unwrap_or(1), cell.unwrap_or(0));
    let cmd = match name.as_str() {
        "run" => { let [scenario] = positionals(values, ["SCENARIO"])?; Cmd::Run { scenario, seed, recorder: recorder_mode.unwrap_or_else(|| "log".to_owned()), cell, out } }
        "digests" => { positionals(values, [])?; Cmd::Digests { seed } }
        "sweep" => { let [scenario] = positionals(values, ["SCENARIO"])?; Cmd::Sweep { scenario, seeds, json } }
        "narrate" => { let [scenario] = positionals(values, ["SCENARIO"])?; Cmd::Narrate { scenario, seed, seeds, tier: tier.unwrap_or_else(|| "full".to_owned()), viewpoint: viewpoint.unwrap_or_else(|| "omniscient".to_owned()), explain, cell } }
        "coverage" => { let [scenario] = positionals(values, ["SCENARIO"])?; Cmd::Coverage { scenario, seeds } }
        "measure" => Cmd::Measure { scenarios: values.into_iter().map(|value| value.string()).collect::<std::result::Result<Vec<_>, _>>()?, seeds, detail },
        "explain" => { let [scenario] = positionals(values, ["SCENARIO"])?; Cmd::Explain { scenario, seed, event: required(event, "--event")?, cell } }
        "html" => { let [scenario] = positionals(values, ["SCENARIO"])?; Cmd::Html { scenario, seed, viewpoint: viewpoint.unwrap_or_else(|| "omniscient".to_owned()), cell, out: required(out, "--out")? } }
        "trace-diff" => { let [a, b] = positionals(values, ["A", "B"])?; Cmd::TraceDiff { a: a.into(), b: b.into() } }
        "bench" => { let [scenario] = positionals(values, ["SCENARIO"])?; Cmd::Bench { scenario, fights: fights.unwrap_or(2000) } }
        "tournament" => { positionals(values, [])?; Cmd::Tournament { seeds: seed_count.unwrap_or(a2_battlelab::bounds::TOURNAMENT_SEEDS), only, json } }
        "audit" => {positionals(values,[])?;Cmd::Audit {check:audit_check,review:review.unwrap_or_else(||"docs/battle/semantic-review.json".into())}}
        "check" => {
            positionals(values, [])?;
            if let Some(name) = &only && !check::suites().iter().any(|suite| suite.name == name) {
                return Err(format!("unknown check suite '{name}'").into());
            }
            Cmd::Check { full, docs, only }
        }
        other => unreachable!("{other} is in COMMANDS but has no case"),
    };
    Ok(Parsed::Run(Cli { sources, cmd }))
}

fn main() -> ExitCode {
    match parse(std::env::args_os().skip(1)) {
        Ok(Parsed::Help) => { a2_help::print(HELP); ExitCode::SUCCESS }
        Ok(Parsed::Run(cli)) => match run(cli) { Ok(code) => code, Err(error) => { eprintln!("error: {error}"); ExitCode::FAILURE } },
        Err(error) => { eprintln!("error: {error}\n{}", a2_help::hint("battlelab")); ExitCode::from(2) }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.cmd {
        Cmd::Run { scenario, seed, recorder: mode, cell, out } => {
            let lab = Lab::load(&cli.sources)?;
            let scenario = lab.scenario(&scenario)?;
            let cells = scenario.cells();
            let cell = cells.get(cell).ok_or_else(|| format!("{} has {} cells", scenario.name, cells.len()))?;
            let (instance, outcome) = lab.fight(scenario, seed, cell, recorder(&mode)?);
            for event in &outcome.log.events {
                println!("{:>5} #{:<4} {} {:?}", event.tick, event.id.0, event.cause.map_or("     ".to_owned(), |cause| format!("<{:<4}", cause.0)), event.kind);
            }
            for (name, id) in &instance.actors { println!("actor {name} = {}", id.0); }
            for (side, result) in &outcome.results { println!("side {} {:?}", instance.sides.iter().find(|(_, id)| id == side).map_or("?", |(name, _)| name), result); }
            println!("duration {} ticks, state {}", outcome.duration, a2_battle::hex(&outcome.state_digest));
            if let Some(out) = out { std::fs::write(&out, postcard_bytes(&outcome))?; }
        }
        Cmd::Digests { seed } => {
            let lab = Lab::load(&cli.sources)?;
            for scenario in lab.scenarios.scenarios.iter().filter(|scenario| scenario.determinism) {
                let mut hasher = blake3::Hasher::new();
                for cell in scenario.cells() {
                    let (_, outcome) = lab.fight(scenario, seed, &cell, a2_battle::Recorder::Log);
                    hasher.update(&outcome.state_digest);
                    hasher.update(&outcome.log_digest.expect("a recorded battle has a log digest"));
                }
                println!("{} {}", scenario.name, a2_battle::hex(hasher.finalize().as_bytes()));
            }
        }
        Cmd::Sweep { scenario, seeds, json } => {
            let lab = Lab::load(&cli.sources)?;
            let scenario = lab.scenario(&scenario)?;
            let seeds = seeds.map(|seeds| sweep::parse_seeds(&seeds)).transpose().map_err(|error| error.to_string())?;
            let result = sweep::run(&lab, scenario, seeds);
            if json { println!("{}", serde_json::to_string_pretty(&result)?); } else { print!("{}", sweep::text(&result)); }
        }
        Cmd::Narrate { scenario, seed, seeds, tier, viewpoint, explain, cell } => {
            let lab = Lab::load(&cli.sources)?;
            if let Some(seeds) = seeds {
                let (from, to) = sweep::parse_seeds(&seeds).map_err(|error| error.to_string())?;
                for seed in from..=to {
                    let told = tell::Told::new(&lab, lab.scenario(&scenario)?, seed, cell)?;
                    println!("== {scenario} seed {seed}");
                    println!("{}", tell::prose(&lab, &told, tell::Tier::Headline, told.viewpoint(&viewpoint)?, false).trim_end());
                    print!("{}", tell::prose(&lab, &told, tell::tier(&tier)?, told.viewpoint(&viewpoint)?, explain));
                }
            } else {
                let told = tell::Told::new(&lab, lab.scenario(&scenario)?, seed, cell)?;
                print!("{}", tell::prose(&lab, &told, tell::tier(&tier)?, told.viewpoint(&viewpoint)?, explain));
            }
        }
        Cmd::Coverage { scenario, seeds } => {
            let lab = Lab::load(&cli.sources)?;
            let scenario = lab.scenario(&scenario)?;
            let seeds = seeds.map(|seeds| sweep::parse_seeds(&seeds)).transpose().map_err(|error| error.to_string())?.unwrap_or(scenario.seeds);
            print!("{}", coverage::text(&lab, &scenario.name, &coverage::run(&lab, scenario, seeds)));
        }
        Cmd::Measure { scenarios, seeds, detail } => {
            let lab = Lab::load(&cli.sources)?;
            let (from, to) = seeds.map(|seeds| sweep::parse_seeds(&seeds)).transpose().map_err(|error| error.to_string())?.unwrap_or((1, 20));
            let names: Vec<String> = if scenarios.is_empty() { a2_battlelab::measure::STANDARD.iter().map(|name| (*name).to_owned()).collect() } else { scenarios };
            for name in names { print!("{}", a2_battlelab::measure::text(&lab, &name, &a2_battlelab::measure::run(&lab, &name, from..=to)?, detail)); }
        }
        Cmd::Explain { scenario, seed, event, cell } => {
            let lab = Lab::load(&cli.sources)?;
            let told = tell::Told::new(&lab, lab.scenario(&scenario)?, seed, cell)?;
            print!("{}", tell::explain_event(&lab, &told, event)?);
        }
        Cmd::Html { scenario, seed, viewpoint, cell, out } => {
            let lab = Lab::load(&cli.sources)?;
            let told = tell::Told::new(&lab, lab.scenario(&scenario)?, seed, cell)?;
            let page = tell::html(&lab, &told, told.viewpoint(&viewpoint)?, &format!("{scenario} · seed {seed}"));
            if let Some(parent) = out.parent() { std::fs::create_dir_all(parent)?; }
            std::fs::write(&out, page)?;
            println!("{}", out.display());
        }
        Cmd::TraceDiff { a, b } => {
            let load = |path: &PathBuf| -> Result<a2_battle::Outcome> { serde_json::from_slice(&std::fs::read(path)?).map_err(Into::into) };
            println!("{}", diff::report(&load(&a)?.log, &load(&b)?.log));
        }
        Cmd::Tournament { seeds, only, json } => {
            let lab = Lab::load(&cli.sources)?;
            let tables = a2_battlelab::tournament::standard(&lab, seeds, only.as_deref()).map_err(|error| error.to_string())?;
            if json { println!("{}", serde_json::to_string_pretty(&tables)?); }
            else {
                for table in &tables { print!("{}", a2_battlelab::tournament::report(table)); }
                if only.as_deref().is_none_or(|wanted| "Knacks".contains(wanted)) { print!("{}", a2_battlelab::tournament::knack_report(&lab, a2_battlelab::bounds::KNACK_SEEDS)?); }
            }
            let failures = a2_battlelab::tournament::failures(&tables);
            for failure in &failures { eprintln!("FAIL {failure}"); }
            if !failures.is_empty() { std::process::exit(1); }
        }
        Cmd::Bench { scenario, fights } => {
            let lab = Lab::load(&cli.sources)?;
            let scenario = lab.scenario(&scenario)?;
            print!("{}", bench::table(&scenario.name, fights, &bench::measure(&lab, scenario, fights)));
        }
        Cmd::Audit {check,review} => {
            if check {
                let entries=a2_battlelab::audit::check(&cli.sources.content,&review,&a2_battlelab::lab::root())?;
                println!("{entries} production mechanical contracts have complete current semantic review evidence");
            } else {
                let (pack,text)=Lab::load_packs(&cli.sources)?;let mut inventory=a2_battlelab::audit::inventory(&pack,&text);
                inventory["production_fingerprint"]=serde_json::to_value(a2_cardinal::battle::compile_battle_unlocked(&cli.sources.content)?.0.fingerprint())?;
                inventory["production_contracts"]=serde_json::to_value(a2_battlelab::audit::contracts(&cli.sources.content)?)?;
                println!("{}",serde_json::to_string_pretty(&inventory)?);
            }
        }
        Cmd::Check { full, docs, only } => {
            if docs {
                return Ok(match check::docs() {
                    Ok(notes) => { for note in notes { println!("ok    {note}"); } ExitCode::SUCCESS }
                    Err(failure) => { println!("FAIL  {failure}"); ExitCode::FAILURE }
                });
            }
            let lab = match Lab::load(&cli.sources) { Ok(lab) => { println!("ok    {:<24} both packs compile and lint clean", "content"); lab } Err(error) => { println!("FAIL  {:<24} {error}", "content"); return Ok(ExitCode::FAILURE); } };
            if !check::run(&lab, full, only.as_deref()) { return Ok(ExitCode::FAILURE); }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Saved runs are JSON so they can be read without the binary that wrote them.
fn postcard_bytes(outcome: &a2_battle::Outcome) -> Vec<u8> { serde_json::to_vec(outcome).expect("an outcome serializes") }

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> ParseResult<Parsed> { parse(args.iter().map(OsString::from)) }
    fn cli(args: &[&str]) -> Cli { match parsed(args) { Ok(Parsed::Run(cli)) => cli, Ok(Parsed::Help) => panic!("{args:?} asked for help"), Err(error) => panic!("{args:?}: {error}") } }
    fn error(args: &[&str]) -> String { match parsed(args) { Err(error) => error.to_string(), Ok(_) => panic!("{args:?} parsed") } }

    #[test]
    fn a_removed_or_unknown_check_suite_is_rejected() {
        assert!(error(&["check", "--only", "boss-clears"]).contains("unknown check suite 'boss-clears'"));
        assert!(error(&["check", "--only", "misspelled"]).contains("unknown check suite 'misspelled'"));
        assert!(matches!(cli(&["check", "--only", "boss-tail"]).cmd, Cmd::Check { only: Some(name), .. } if name == "boss-tail"));
    }

    #[test]
    fn omitted_options_take_their_defaults() {
        let cli = cli(&["run", "duel-mirror"]);
        let Cmd::Run { scenario, seed, recorder, cell, out } = cli.cmd else { panic!("not run") };
        assert_eq!((scenario.as_str(), seed, recorder.as_str(), cell, out), ("duel-mirror", 1, "log", 0, None));
        assert_eq!((cli.sources.content, cli.sources.layer), (PathBuf::from("content"), PathBuf::from("tests/battle/content")));
        let Cmd::Tournament { seeds, only, json } = self::cli(&["tournament"]).cmd else { panic!("not tournament") };
        assert_eq!((seeds, only, json), (a2_battlelab::bounds::TOURNAMENT_SEEDS, None, false));
    }

    #[test]
    fn a_source_is_accepted_before_and_after_the_command() {
        assert_eq!(cli(&["--content", "a", "sweep", "s"]).sources.content, PathBuf::from("a"));
        assert_eq!(cli(&["sweep", "s", "--content", "b"]).sources.content, PathBuf::from("b"));
        let both = cli(&["--text", "t", "check", "--layer=l", "--full"]);
        assert_eq!((both.sources.text, both.sources.layer), (PathBuf::from("t"), PathBuf::from("l")));
        assert!(matches!(both.cmd, Cmd::Check { full: true, docs: false, only: None }));
    }

    #[test]
    fn options_are_read_in_their_own_types() {
        let Cmd::Sweep { seeds, json, .. } = cli(&["sweep", "s", "--seeds", "1..20", "--json"]).cmd else { panic!("not sweep") };
        assert_eq!((seeds.as_deref(), json), (Some("1..20"), true));
        let Cmd::Html { out, cell, .. } = cli(&["html", "s", "-o", "x.html", "--cell", "2"]).cmd else { panic!("not html") };
        assert_eq!((out, cell), (PathBuf::from("x.html"), 2));
    }

    #[test]
    fn every_documented_example_parses_and_every_command_has_one() {
        use a2_help::contract::{entries, examples, undocumented_option};
        let (entries, shown) = (entries(HELP), examples(HELP, "battlelab"));
        for example in &shown {
            let args: Vec<&str> = example.iter().map(String::as_str).collect();
            assert!(matches!(parsed(&args), Ok(_)), "{args:?} does not parse");
            assert_eq!(undocumented_option(HELP, example), None, "{args:?}");
        }
        for name in COMMANDS.iter().chain(&["help"]) {
            assert!(entries.iter().any(|entry| entry.path == [*name]), "{name} is not in the help");
            assert!(shown.iter().any(|example| example[0] == *name), "{name} has no example");
        }
        assert_eq!(entries.len(), COMMANDS.len() + 1);
    }

    #[test]
    fn a_bare_invocation_asks_for_the_help() {
        assert!(matches!(parsed(&[]), Ok(Parsed::Help)));
        assert!(matches!(parsed(&["--content", "content"]), Ok(Parsed::Help)));
    }

    #[test]
    fn help_is_accepted_at_the_top_and_after_a_command() {
        assert!(matches!(parsed(&["--help"]), Ok(Parsed::Help)));
        assert!(matches!(parsed(&["sweep", "-h"]), Ok(Parsed::Help)));
    }

    #[test]
    fn mistakes_name_the_offending_argument() {
        assert!(error(&["frobnicate"]).contains("frobnicate"));
        assert!(error(&["run", "s", "--bogus"]).contains("--bogus"));
        assert!(error(&["sweep", "s", "--seed", "1"]).contains("--seed"));
        assert!(error(&["run", "s", "--seed", "abc"]).contains("'abc' for --seed"));
        assert!(error(&["explain", "s"]).contains("--event"));
        assert!(error(&["run"]).contains("SCENARIO"));
        assert!(error(&["run", "a", "b"]).contains("'b'"));
    }
}
