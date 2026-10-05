#![allow(clippy::print_stdout)]

use std::path::PathBuf;
use std::process::ExitCode;

use a2_battlelab::lab::{Lab, Sources, recorder, root};
use a2_battlelab::{bench, check, coverage, diff, sweep, tell};
use clap::{Parser, Subcommand};
use miette::{IntoDiagnostic, Result, miette};

#[derive(Parser)]
#[command(name = "battlelab", about = "Workbench for the battle engine")]
struct Cli {
    #[command(flatten)]
    sources: Sources,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run one fight and print its events.
    Run {
        scenario: String,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value = "log")]
        recorder: String,
        /// Which cell of a vary/matrix scenario to run.
        #[arg(long, default_value_t = 0)]
        cell: usize,
        /// Save the recorded outcome for `trace-diff`.
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Print one digest per scenario marked for the determinism run: the state and log
    /// of every cell at this seed. Two processes must print the same lines.
    Digests {
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Run every cell of a scenario over a seed range and count what happened.
    Sweep {
        scenario: String,
        /// Inclusive range `A..B`; defaults to the scenario's own.
        #[arg(long)]
        seeds: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Tell one fight as prose.
    Narrate {
        scenario: String,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value = "full")]
        tier: String,
        /// `omniscient`, or a combatant's scenario name.
        #[arg(long, default_value = "omniscient")]
        viewpoint: String,
        /// After each sentence, show the template and evidence behind it.
        #[arg(long)]
        explain: bool,
        #[arg(long, default_value_t = 0)]
        cell: usize,
    },
    /// Narrate a seed range and report what told which events, and what never spoke.
    Coverage {
        scenario: String,
        /// Inclusive range `A..B`; defaults to the scenario's own.
        #[arg(long)]
        seeds: Option<String>,
    },
    /// Show an event, everything it caused, and the recorded calculation behind each step.
    Explain {
        scenario: String,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long)]
        event: u32,
        #[arg(long, default_value_t = 0)]
        cell: usize,
    },
    /// Write one fight as a standalone HTML page.
    Html {
        scenario: String,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value = "omniscient")]
        viewpoint: String,
        #[arg(long, default_value_t = 0)]
        cell: usize,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Write the gallery: a page for each curated fight and an index of what to look for.
    Demo {
        /// The directory the pages are written into.
        #[arg(short, long, default_value = "runs/battle-demo")]
        out: PathBuf,
    },
    /// Report the first event at which two saved runs diverge.
    TraceDiff { a: PathBuf, b: PathBuf },
    /// Time fights under each recorder.
    Bench {
        scenario: String,
        #[arg(long, default_value_t = 2000)]
        fights: u64,
        /// Append the result to docs/battle/BENCH.md.
        #[arg(long)]
        write: bool,
    },
    /// Fight every weapon against every weapon and every doctrine against every doctrine; report who beats whom and whether anything beats nearly everything.
    Tournament {
        /// Seeds a pairing is fought over; each is fought from both sides.
        #[arg(long, default_value_t = a2_battlelab::bounds::TOURNAMENT_SEEDS)]
        seeds: u32,
        /// Also write the tables and the technique budget as a standalone HTML page.
        #[arg(long)]
        dashboard: Option<PathBuf>,
        /// Print the tables as JSON instead of standings.
        #[arg(long)]
        json: bool,
    },
    /// Run the health suites; nonzero exit on any failure.
    Check {
        /// Include the heavy sweeps.
        #[arg(long)]
        full: bool,
        /// Check the project records instead of the engine.
        #[arg(long)]
        docs: bool,
        /// Run a single suite by name.
        #[arg(long)]
        only: Option<String>,
    },
}

fn main() -> Result<ExitCode> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Run { scenario, seed, recorder: mode, cell, out } => {
            let lab = Lab::load(&cli.sources)?;
            let scenario = lab.scenario(&scenario)?;
            let cells = scenario.cells();
            let cell = cells.get(cell).ok_or_else(|| miette!("{} has {} cells", scenario.name, cells.len()))?;
            let (instance, outcome) = lab.fight(scenario, seed, cell, recorder(&mode)?);
            for event in &outcome.log.events {
                println!("{:>5} #{:<4} {} {:?}", event.tick, event.id.0, event.cause.map_or("     ".to_owned(), |cause| format!("<{:<4}", cause.0)), event.kind);
            }
            for (name, id) in &instance.actors { println!("actor {name} = {}", id.0); }
            for (side, result) in &outcome.results { println!("side {} {:?}", instance.sides.iter().find(|(_, id)| id == side).map_or("?", |(name, _)| name), result); }
            println!("duration {} ticks, state {}", outcome.duration, a2_battle::hex(&outcome.state_digest));
            if let Some(out) = out { std::fs::write(&out, postcard_bytes(&outcome)).into_diagnostic()?; }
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
            let seeds = seeds.map(|seeds| sweep::parse_seeds(&seeds)).transpose().map_err(|error| miette!("{error}"))?;
            let result = sweep::run(&lab, scenario, seeds);
            if json { println!("{}", serde_json::to_string_pretty(&result).into_diagnostic()?); } else { print!("{}", sweep::text(&result)); }
        }
        Cmd::Narrate { scenario, seed, tier, viewpoint, explain, cell } => {
            let lab = Lab::load(&cli.sources)?;
            let told = tell::Told::new(&lab, lab.scenario(&scenario)?, seed, cell)?;
            print!("{}", tell::prose(&lab, &told, tell::tier(&tier)?, told.viewpoint(&viewpoint)?, explain));
        }
        Cmd::Coverage { scenario, seeds } => {
            let lab = Lab::load(&cli.sources)?;
            let scenario = lab.scenario(&scenario)?;
            let seeds = seeds.map(|seeds| sweep::parse_seeds(&seeds)).transpose().map_err(|error| miette!("{error}"))?.unwrap_or(scenario.seeds);
            print!("{}", coverage::text(&lab, &scenario.name, &coverage::run(&lab, scenario, seeds)));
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
            if let Some(parent) = out.parent() { std::fs::create_dir_all(parent).into_diagnostic()?; }
            std::fs::write(&out, page).into_diagnostic()?;
            println!("{}", out.display());
        }
        Cmd::Demo { out } => {
            let lab = Lab::load(&cli.sources)?;
            let hung = a2_battlelab::demo::hang(&lab).map_err(|error| miette::miette!("{error}"))?;
            std::fs::create_dir_all(&out).into_diagnostic()?;
            for (file, page) in a2_battlelab::demo::pages(&lab, &hung) { std::fs::write(out.join(file), page).into_diagnostic()?; }
            for piece in &hung { println!("{:<20} {} seed {}", piece.exhibit.slug, piece.exhibit.scenario, piece.seed); }
            println!("{}", out.join("index.html").display());
        }
        Cmd::TraceDiff { a, b } => {
            let load = |path: &PathBuf| -> Result<a2_battle::Outcome> { serde_json::from_slice(&std::fs::read(path).into_diagnostic()?).into_diagnostic() };
            println!("{}", diff::report(&load(&a)?.log, &load(&b)?.log));
        }
        Cmd::Tournament { seeds, dashboard, json } => {
            let lab = Lab::load(&cli.sources)?;
            let tables = a2_battlelab::tournament::standard(&lab, seeds).map_err(|error| miette::miette!("{error}"))?;
            if json { println!("{}", serde_json::to_string_pretty(&tables).into_diagnostic()?); }
            else { for table in &tables { print!("{}", a2_battlelab::tournament::report(table)); } }
            if let Some(path) = dashboard {
                if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).into_diagnostic()?; }
                std::fs::write(&path, a2_battlelab::tournament::dashboard(&tables, &a2_cardinal::battle::lint::budget_report(&lab.pack))).into_diagnostic()?;
                println!("dashboard: {}", path.display());
            }
            if tables.iter().any(|table| !table.dominant().is_empty()) { std::process::exit(1); }
        }
        Cmd::Bench { scenario, fights, write } => {
            let lab = Lab::load(&cli.sources)?;
            let scenario = lab.scenario(&scenario)?;
            let table = bench::table(&scenario.name, fights, &bench::measure(&lab, scenario, fights));
            print!("{table}");
            if write {
                let path = root().join("docs/battle/BENCH.md");
                let mut text = std::fs::read_to_string(&path).unwrap_or_else(|_| "# Battle benchmarks\n\nPer-fight cost under each recorder, from `battlelab bench <scenario> --write`\n(release build). Absolute times are machine-specific; the ratios are what gates read.\n".to_owned());
                text.push_str(&format!("\n{table}"));
                std::fs::write(&path, text).into_diagnostic()?;
            }
        }
        Cmd::Check { full, docs, only } => {
            if docs {
                return Ok(match check::docs() {
                    Ok(notes) => { for note in notes { println!("ok    {note}"); } ExitCode::SUCCESS }
                    Err(failure) => { println!("FAIL  {failure}"); ExitCode::FAILURE }
                });
            }
            let lab = match Lab::load(&cli.sources) { Ok(lab) => { println!("ok    {:<24} both packs compile and lint clean", "content"); lab } Err(error) => { println!("FAIL  {:<24} {error:?}", "content"); return Ok(ExitCode::FAILURE); } };
            if !check::run(&lab, full, only.as_deref()) { return Ok(ExitCode::FAILURE); }
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Saved runs are JSON so they can be read without the binary that wrote them.
fn postcard_bytes(outcome: &a2_battle::Outcome) -> Vec<u8> { serde_json::to_vec(outcome).expect("an outcome serializes") }
