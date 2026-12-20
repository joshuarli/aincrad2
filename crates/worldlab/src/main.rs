//! Native simulation experiments, persistent runs and causal inspection.
#![allow(clippy::print_stdout)]

mod boss_draws;
mod continuation;
mod policy_lab;
mod client;
mod game;
mod incident;
mod packet;
mod reader;
mod stuck;
mod experiments;
mod release_experiments;
use release_experiments::screen::{Screen,InvalidState};
mod json_seed;
mod session_host;
#[cfg(feature="authoring")]
mod exercise;
mod health;
#[cfg(feature="authoring")]
mod matrix;
mod tuning;
mod progression_health;
mod stage_health;
mod balance_markers;
mod marker_life;
mod marker_catalogue;
mod marker_campaigns;
mod marker_economy;
mod marker_combat;
mod marker_knowledge;
mod marker_mind;
mod marker_tavern;
mod marker_tables;
mod subsystem_health;
mod meal_share;
mod gardens;
mod marker_patronage;
mod anomalies;
mod bar_markers;

#[cfg(not(feature="allocation-audit"))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature="allocation-audit")]
#[global_allocator]
static ALLOCATOR: a2_allocation_audit::AuditAllocator<mimalloc::MiMalloc> = a2_allocation_audit::AuditAllocator(mimalloc::MiMalloc);

use a2_base::fixed::try_mul_div_wide;
#[cfg(feature="allocation-audit")]
use a2_allocation_audit::unmeasured;
#[cfg(not(feature="allocation-audit"))]
#[inline]
fn unmeasured<R>(operation: impl FnOnce() -> R) -> R { operation() }

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
// Timing is native harness metadata and never enters causal simulation state.
#[allow(clippy::disallowed_types)]
use std::time::Instant;

use a2_analysis::{biography::BiographyIndex,floors,history::{self, ChronicleFilter}, metrics::{self, Metrics}, statistics, stories, trait_value};
use a2_base::ids::{EventId, ItemId, PlayerId};
use a2_base::SimTime;
use a2_content::Content;
use a2_sim::World;
use a2_worldlab::storage::{self, RunMeta, SavedRun};
use a2_worldlab::weekly;
use a2_worldlab::Result;
use lexopt::prelude::*;
use serde::{Deserialize, Serialize};

const HELP:&str="Run, inspect, explain and compare simulations

Usage: worldlab <COMMAND>

The presentation feature enables history, keep-decisions, motive, prose, notable and episodes.

Commands:
  run [RUN OPTIONS]
      Simulate and print the final world hash. Saves a run directory only when given -o.
  world [RUN OPTIONS] [--progress] [--no-history]
      Save a simulation in a new directory (-o required) and print its path. Builds with the presentation
      feature render and print the page instead unless --no-history is set.
  barrier-plan [RUN OPTIONS] [--workers <N,N,...>] [--census]
      With allocation-audit: time each company's work per minute and predict a minute barrier's speedup on each
      worker count (default 2,4,8,18); --census instead compares the world before and after each company's work
      and counts the fields it changed.
  history <RUN> [-o, --output <OUTPUT>] [--assets <DIR>] [--telling <DIR>] [--story <DIR>] [--no-decisions]
      Render a saved run as its history page; prints the page's path. --assets reads style, scripts and markup
      from DIR; the scoring of the decisions the page links to is replayed for it unless --no-decisions.
  motive <RUN> [--frame NAME] [--top N] [--all] [--per-kind] [--no-decisions] [--telling <DIR>]
      The digests of why for the most notable events of one frame the page links. --frame defaults to acted, --top to 10.
  keep-decisions <RUN>
      Replay detailed choice scores, keep them with the run and refresh its history page.
  verify <RUN>
      Replay a saved run and check that its final hash is the recorded one.
  health <RUN|BATCH> [--json]
      Read verified saved runs and write health.json: mechanical failures and behavioral review candidates.
  matrix <PLAN.json>
      Run one baseline per seed and the named candidates of an experiment plan; writes matrix.json with paired effects.
  experiment freeze <PLAN.json> -o <BUNDLE>
      Freeze identified releases, the consumer executable and a digested experiment request into BUNDLE.
  experiment run <BUNDLE> -o <OUTPUT>
      Execute a frozen experiment bundle offline into a new directory.
  experiment report <BUNDLE> <OUTPUT>
      Check retained experiment outputs and rebuild their machine-readable evidence.json.
  session run <SCENARIO.json> --release <PATH> -o <OUTPUT>
      Run a scripted controller session against a release and archive it.
  session verify <ARCHIVE>
      Verify an archived session by replaying it against its retained release.
  summary <RUN>
      Print a saved run's headline metrics.
  diagnose-from <RUN> <DAY|floor:N> <DAYS> [--tuning <DIR>] [--raid-trace] [--boss-draws <N>]
      Emit a validated continuation of a saved run's checkpoint as JSON. --tuning takes only the tuning and curves
      of the pack at DIR; --raid-trace adds the raid trace; --boss-draws replays N alternate boss draws (64 to 256).
  policy-capture (--control MAIN-BUNDLE | --historical) <RUN> <day:N|floor:N> <FROM-MINUTE> <UNTIL-MINUTE> <FLOOR> <OUTPUT> [--players ID,ID,...]
      Replay a saved checkpoint and export a bounded corpus of the agents' decisions; --players samples only those players.
  policy-prefix --historical <RUN> <day:N|floor:N> <FROM-MINUTE> <UNTIL-MINUTE> <FLOOR> <OUTPUT>
      Capture a prefix of at most 720 minutes from a checkpoint's frontier.
  policy-checkpoint --historical <RUN> <day:N|floor:N> <MINUTE> <MINUTE> <FLOOR> <OUTPUT>
      Capture the frontier state at one checkpoint minute.
  policy-transition --historical <RUN> <day:N|floor:N> <FROM-MINUTE> <UNTIL-MINUTE> <FLOOR> <OUTPUT> [--boss-draws <N>]
      Capture exactly 2,880 minutes from a checkpoint and report the frontier and boss counters.
  policy-eval (--control MAIN-BUNDLE | --historical) <CORPUS> <SOURCE-RELEASE> [--tuning <VARIANT-RELEASE> | --notice local|previous-gate | --position]
      Score a captured corpus under a release, a variant's tuning, a notice placement or the position alone.
  policy-identity
      Print this executable's code identity.
  policy-co-location --historical <RUN>
      Inspect retained day and floor checkpoints for co-location without replaying.
  policy-supply --historical <RUN>
      Bound daily level supply and inspect retained floor and activity snapshots.
  policy-capture-frontier --historical <RUN> <FLOOR> <NEW-OUTPUT-DIR>
      Capture a floor's frontier from a saved run into a new directory.
  time-from <RUN> <DAY> <DAYS> [--tuning <DIR>]
      Restore a saved run's day checkpoint under this build and time DAYS more days of simulation, with --tuning
      taking only the tuning and curves of the pack at DIR. Prints the final hash and each floor whose boss fell
      in them, saves nothing, and does not require the build that recorded the run.
  stuck <RUN> [--at <DAY>]
      List the people who are stuck at the end of the run or at a saved day.
  guilds <RUN>
      List each guild with its members, purse and chronicle.
  weekly <RUN>
      Print the run's weekly series (money, services, activity) as JSON.
  prose <RUN> [--packet] [--no-render] [--no-decisions] [--json] [--dump <DIR>] [--telling <DIR>] [--story <DIR>]
      Measure the page's sentences against the prose gate; fails when it is not met. --packet prints the reading
      packet instead; --dump writes each surface as text.
  notable <RUN> [--top <N>] [--explain <EVENT>]
      The most notable events of a run with the parts of each score (default 25); --explain says why one scored as it did.
  episodes <RUN> [--top <N>] [--telling <DIR>] [--story <DIR>]
      How the run groups into scenes and stories: cause coverage by kind, the largest scenes (default 10) and
      best stories, every death's counts.
  bio <RUN> <PLAYER> [--why] [--telling <DIR>] [--story <DIR>]
      One person's biography; --why adds the causes behind it.
  sample <RUN> [--alive <N>] [--dead <N>] [--why] [--telling <DIR>] [--story <DIR>]
      Biographies of a seeded sample of living and dead people (5 of each by default).
  player <RUN> <PLAYER> [--at <TIME>]
      One person's full record as JSON, now or replayed to a time, with the impressions they hold.
  chronicle <RUN> [--kind <KIND>] [--actor <ACTOR>] [--from <TIME>] [--to <TIME>] [--telling <DIR>]
      Print the chronicle's events, filtered by kind, actor and time.
  item <RUN> <ITEM>
      One item's record as JSON and the events it took part in.
  fact <RUN> <KIND> <A> [--b <B>]
      The propagation records of one fact (--b defaults to 0): who learned it, from whom, with what confidence.
  incident <RUN> <KIND> <DOER> [--target <PLAYER>] [--day <N>] [--holder <PLAYER>]
      Who holds an act of KIND laid to DOER, each traced to where the word began.
  packet <RUN> --rule <RULE> -o <DIR> [--other <RUN>] [--top <N>] [--lives <PLAYER,PLAYER,...>]
      Reading packets: one text file per chosen event (rules: refusals-naming-impression, refusals-naming-answer,
      warnings-told), its counterpart in another run, and ordinary lives.
  rel <RUN> <A> <B>
      The relation between two people in both directions, the acts they hold of each other and the events they share.
  stories <RUN> [--storylet <STORYLET>] [--actor <ACTOR>] [--cards] [--cut] [--story <DIR> [--overlay <OVERLAY>]...]
      The stories the run's observer patterns recognised, as JSON; --story tries another content tree's patterns on
      the finished run, --cards and --cut print the story cards and the cut.
  stories <RUN> why-not <STORYLET> [--bind <VAR>=<PLAYER>]...
      Why a storylet did not fire, given optional variable bindings.
  why <RUN> <EVENT> [--deep] [--roles] [--effects] [--max-hops <N>] [--max-nodes <N>] [--telling <DIR>]
      The causes of an event, walked back through the chronicle; --deep replays for the decision scoring.
  trace <RUN> --player <PLAYER> --from <TIME> --to <TIME>
      Replay a window with tracing on and print one JSON record per decision.
  exercise [RUN OPTIONS]
      Run the campaign exercise profile's seeds and check its counters and budgets; writes exercise.json.
  probe [RUN OPTIONS]
      Run the campaign smoke: the exercise profile's seeds for a short span.
  batch [--seeds <SEEDS>] [--progression-screen|--screen|--metrics-only|--save-runs] [RUN OPTIONS]
      Run seeds 1..3 by default. --progression-screen (default) skips stories, narration and saved runs.
      --screen keeps full metrics without saved runs. --metrics-only also saves each run with snapshots.
      --save-runs saves each run and performs full evaluation and review.
  ablate [--seeds <SEEDS>] [--only <SUBSYSTEMS>] [RUN OPTIONS]
      Run a baseline and one paired variant for each subsystem disabled.
  sweep <NAME=A..B[:STEP]> [--seeds <SEEDS>] [RUN OPTIONS]
      Run a baseline and one point for each value of a scalar content setting.
  compare <A> <B>
      Paired effects between two batches over the same seeds, with bootstrap intervals.
  trait-value <BATCH> [--json]
      What each trait is worth across a batch's runs; --json prints every measured row as data.
  cast <BATCH>
      The authored cast's outcomes across a batch's runs.
  bench [--players <PLAYERS>] [--content <CONTENT>] [--day-cap <DAYS>] [-o <OUTPUT>]
      Time seed 42 at each population over every built floor; writes the bench JSON (see Other defaults).
  play --as <PLAYER> [--json] [RUN OPTIONS]
      Control one character through the text client inside a separate offline run; --json prints the observation as the protocol carries it.
  game [--as <PERSON>] [--sheet <FILE>|--makings] [--json] [--load <SAVE>] [--policy <NAME|all> [--seeds <SEEDS>] [--check]] [RUN OPTIONS]
      Play one person's life: each decision shows what is offered, and time moves only when you choose (person 0
      by default). --sheet starts that person from a character sheet of your own, as JSON; --makings prints what
      one can hold and costs. --json carries decisions out and choices in as JSON lines. --load takes up a game kept with
      save, under the same content options. --policy lets built-in players (frontliner, organizer, merchant, crafter, explorer, cautious,
      reckless, adaptive, random) live to the day cap and reports each game; --check replays each from its
      choices, and -o DIR keeps the transcripts.
  help
      Print this help.

RUN OPTIONS (run, world, batch, ablate, sweep, play and game):
  --seed <SEED>                  [default: 1]
  --release <PATH>               Immutable compiled release; conflicts with source/build options
  --content <CONTENT>            [default: content]
  --battle-content <DIR>         The battle rules directory fights are resolved under [default: content]
  --battle-text <DIR>            The narration directory kept fights are told with [default: content]
  --players <PLAYERS>
  --floors <N>                   Highest floor to build and run to; floors the manifest leaves unbuilt are built when the tree holds them [default: the manifest's floors]
  --overlay <OVERLAY>            May be given more than once
  --day-cap <DAYS>               [default: 365]
  --profile exercise            Authored campaign overlay and defaults
  --barrier                      Experimental parallel run mode; changes outcomes
  -o, --output <OUTPUT>

world-only option:
  --progress                     Print each completed simulation day
  --no-history                   Save the run without rendering its page; `history RUN` renders it

Other defaults:
  batch --seeds 1..3 (a range A..B, or a comma list), sample --alive 5 --dead 5, fact --b 0,
  bench --players 100,1000 --content content --day-cap 60 -o experiments/bench.json

Build features:
  Builds with the memory-audit feature also have `audit-memory <RUN>`: replay a run and break down the world's allocated state.

Options:
  -h, --help  Print this help (also accepted after a command); a bare worldlab prints it too

Examples:
  worldlab run --seed 1 --day-cap 90 -o runs/seed-1
  worldlab world --seed 1 --day-cap 90 --no-history -o runs/seed-1
  worldlab barrier-plan --seed 1 --day-cap 30 --workers 2,4,8
  worldlab history runs/seed-1 --no-decisions
  worldlab motive runs/seed-1 --frame acted --top 10
  worldlab keep-decisions runs/seed-1
  worldlab verify runs/seed-1
  worldlab health batches/screen --json
  worldlab matrix experiments/tuning-campaign.json
  worldlab experiment freeze experiments/plan.json -o dist/bundle
  worldlab experiment run dist/bundle -o runs/experiment
  worldlab experiment report dist/bundle runs/experiment
  worldlab session run experiments/session.json --release dist/local.a2 -o runs/session
  worldlab session verify runs/session
  worldlab summary runs/seed-1
  worldlab diagnose-from runs/seed-1 30 10 --boss-draws 64
  worldlab policy-capture --control dist/main-control runs/seed-1 day:30 43200 44640 12 target/corpus --players 3,5
  worldlab policy-prefix --historical runs/seed-1 floor:12 43200 43920 12 target/prefix
  worldlab policy-checkpoint --historical runs/seed-1 floor:12 43200 43200 12 target/checkpoint
  worldlab policy-transition --historical runs/seed-1 day:30 43200 46080 12 target/transition --boss-draws 64
  worldlab policy-eval --historical target/corpus dist/local.a2 --position
  worldlab policy-identity
  worldlab policy-co-location --historical runs/seed-1
  worldlab policy-supply --historical runs/seed-1
  worldlab policy-capture-frontier --historical runs/seed-1 12 target/frontier
  worldlab time-from runs/seed-1 30 10 --tuning experiments/tuning
  worldlab stuck runs/seed-1 --at 30
  worldlab guilds runs/seed-1
  worldlab weekly runs/seed-1
  worldlab prose runs/seed-1 --json --no-decisions
  worldlab notable runs/seed-1 --top 25 --explain 1200
  worldlab episodes runs/seed-1 --top 10
  worldlab bio runs/seed-1 0 --why
  worldlab sample runs/seed-1 --alive 5 --dead 5 --why
  worldlab player runs/seed-1 0 --at d12
  worldlab chronicle runs/seed-1 --kind death --from d1 --to d30
  worldlab item runs/seed-1 17
  worldlab fact runs/seed-1 sighting 3 --b 0
  worldlab incident runs/seed-1 theft 4 --target 9
  worldlab packet runs/seed-1 --rule warnings-told -o target/packets --top 10
  worldlab rel runs/seed-1 0 1
  worldlab stories runs/seed-1 --storylet rivals --actor 3
  worldlab stories runs/seed-1 why-not rivals --bind a=0
  worldlab why runs/seed-1 1200 --deep --max-hops 6
  worldlab trace runs/seed-1 --player 0 --from d5 --to d6
  worldlab exercise
  worldlab probe
  worldlab batch --seeds 1..3 --screen --day-cap 60 -o batches/screen
  worldlab ablate --seeds 1,2,42 --day-cap 200 --only eating,medicine -o experiments/off
  worldlab sweep population=100..300:100 --seeds 1,2,42 --day-cap 200 -o experiments/number
  worldlab compare batches/a batches/b
  worldlab trait-value batches/screen --json
  worldlab cast batches/screen
  worldlab bench --players 100,1000 --day-cap 60 -o experiments/bench.json
  worldlab play --as 0 --seed 1 --day-cap 90 -o runs/human
  worldlab game --as 0 --seed 1
  worldlab game --policy all --seeds 1..3 --day-cap 30 --check -o target/games
  worldlab help
";

/// Every command name `parse` accepts, so an unknown one is reported before its options are read.
const COMMANDS:&[&str]=&["run","world","barrier-plan","history","keep-decisions",#[cfg(feature="memory-audit")] "audit-memory","verify","summary","health","matrix","experiment","session","stuck","guilds","weekly","prose","motive","notable","episodes","bio","sample","player","chronicle","item","fact","incident","packet","rel","stories","why","trace","batch","exercise","probe","ablate","sweep","compare","trait-value","cast","bench","time-from","diagnose-from","play","game"];

/// `run`, `world` and `batch` hold their chronicle's old events sealed while they simulate.
const SEALED_RUN:a2_sim::world::ChronicleKeeping=a2_sim::world::ChronicleKeeping::Seal {days:a2_sim::world::MIN_CHRONICLE_WINDOW_DAYS};

#[derive(Clone)]
struct RunOptions {
    seed:u64,
    release:Option<PathBuf>,
    development_variant:Option<a2_release::DevelopmentVariant>,
    content:PathBuf,
    /// The battle rules directory fights are resolved under.
    battle_content:PathBuf,
    /// The narration directory kept fights are told with.
    battle_text:PathBuf,
    players:Option<u16>,
    floors:Option<u8>,
    overlay:Vec<PathBuf>,
    day_cap:u32,
    output:Option<PathBuf>,
    profile:Option<String>,
    profile_digest:Option<a2_release::Digest>,
    /// Days of the chronicle a screen keeps whole; older events of the commonest kinds are counted and dropped.
    chronicle:a2_sim::world::ChronicleKeeping,
    /// Run minutes at the barrier between companies, on `A2_WORKERS` workers.
    barrier:bool,
}

impl Default for RunOptions {
    fn default()->Self { RunOptions {seed:1,release:None,development_variant:None,content:"content".into(),battle_content:"content".into(),battle_text:"content".into(),players:None,floors:None,overlay:Vec::new(),day_cap:365,output:None,profile:None,profile_digest:None,chronicle:a2_sim::world::ChronicleKeeping::Whole,barrier:false} }
}

enum Cmd {
    Run { options:RunOptions },
    Told { options:RunOptions, progress:bool, page:WorldPage },
    BarrierPlan { options:RunOptions, workers:String, census:bool },
    /// `assets` is a directory to read the page's stylesheet, scripts and markup from in place of the compiled-in set.
    #[cfg(feature="presentation")]
    History { run:PathBuf, output:Option<PathBuf>, assets:Option<PathBuf>, retell:Retell, no_decisions:bool },
    #[cfg(feature="presentation")]
    KeepDecisions { run:PathBuf },
    #[cfg(feature="memory-audit")]
    AuditMemory { run:PathBuf },
    Verify { run:PathBuf },
    Summary { run:PathBuf },
    TimeFrom { run:PathBuf, day:u32, days:u32, tuning:Option<PathBuf> },
    DiagnoseFrom { run:PathBuf, checkpoint:continuation::Checkpoint, days:u32, tuning:Option<PathBuf>, raid_trace:bool, boss_draws:Option<boss_draws::DrawCount> },
    Health { root:PathBuf, json:bool },
    Matrix { plan:PathBuf },
    Experiment {action:String,input:PathBuf,output:PathBuf},
    SessionRun {scenario:PathBuf,release:PathBuf,output:PathBuf},
    SessionVerify {archive:PathBuf},
    Guilds { run:PathBuf },
    Stuck { run:PathBuf, at:Option<u32> },
    Weekly { run:PathBuf },
    #[cfg(feature="presentation")]
    Motive { run:PathBuf, frame:String, top:usize, retell:Retell, no_decisions:bool, reading:a2_worldlab::report::prose::motive::Reading },
    #[cfg(feature="presentation")]
    Prose { run:PathBuf, packet:bool, render:bool, json:bool, dump:Option<PathBuf>, retell:Retell, no_decisions:bool },
    #[cfg(feature="presentation")]
    Notable { run:PathBuf, top:usize, explain:Option<u32> },
    #[cfg(feature="presentation")]
    Episodes { run:PathBuf, top:usize, retell:Retell },
    Bio { run:PathBuf, player:String, why:bool, retell:Retell },
    Sample { run:PathBuf, alive:usize, dead:usize, why:bool, retell:Retell },
    Player { run:PathBuf, player:String, at:Option<String> },
    Chronicle { run:PathBuf, kind:Option<String>, actor:Option<String>, from:Option<String>, to:Option<String>, retell:Retell },
    Item { run:PathBuf, item:u32 },
    Fact { run:PathBuf, kind:String, a:String, b:u32 },
    /// Who holds an act of `kind` laid to `doer`, each traced to where the word began.
    Incident { run:PathBuf, kind:String, doer:String, target:Option<String>, day:Option<u32>, holder:Option<String> },
    Packet { run:PathBuf, other:Option<PathBuf>, rule:String, top:usize, lives:Option<String>, output:PathBuf },
    Rel { run:PathBuf, a:String, b:String },
    /// `story` reads the run again with the story pack of another content tree, and the overlays tried on it.
    Stories { run:PathBuf, storylet:Option<String>, actor:Option<String>, why_not:Option<String>, bindings:Vec<String>, story:Option<PathBuf>, overlay:Vec<PathBuf>, cards:bool, cut:bool },
    Why { run:PathBuf, event:u32, deep:bool, roles:bool, effects:bool, limits:history::WalkLimits, retell:Retell },
    Trace { run:PathBuf, player:String, from:String, to:String },
    Batch { seeds:String, options:RunOptions, scope:BatchScope },
    Exercise { options:RunOptions },
    Probe { options:RunOptions },
    Ablate { seeds:String, options:RunOptions, only:Option<String> },
    #[cfg(feature="authoring")]
    Sweep { seeds:String, options:RunOptions, range:experiments::Sweep },
    Compare { a:PathBuf, b:PathBuf },
    /// `json` prints every measured row as data in place of the tables.
    TraitValue { batch:PathBuf, json:bool },
    Cast { batch:PathBuf },
    Bench { players:String, content:PathBuf, day_cap:u32, output:PathBuf },
    /// `json` prints what a controller receives, for a program driving the client, in place of the reading for a person.
    Play { player:String, options:RunOptions, json:bool },
    Game(game::Options),
}

enum Parsed { Help, Command(Cmd) }

/// The words and the observer patterns of a content tree, put to a saved run that was told in
/// others. Both are derived from the run and neither is part of its identity, so a run is told
/// again as often as the tree is edited and is never simulated again.
#[derive(Default)]
struct Retell { telling:Option<PathBuf>, story:Option<PathBuf> }
impl Retell {
    fn apply(&self,saved:&mut SavedRun)->Result<()> {
        #[cfg(not(feature="authoring"))]
        if self.telling.is_some()||self.story.is_some() {return Err("retelling from source requires the authoring feature".into());}
        #[cfg(feature="authoring")]
        if let Some(tree)=&self.telling {
            let pack=Arc::new(a2_cardinal::telling::compile(tree,&saved.content)?);
            saved.world.set_telling(Arc::clone(&pack));
            for floor in &mut saved.floors {floor.world.set_telling(Arc::clone(&pack));}
        }
        #[cfg(feature="authoring")]
        if let Some(tree)=&self.story {
            saved.story=a2_cardinal::story::compile(tree,&[],&saved.content)?;
            saved.story_program=saved.story.program()?;
            saved.recognised=stories::Recognised::of(&saved.story_program,&saved.world,&saved.content)?;
        }
        Ok(())
    }
}

type ParseResult<T>=std::result::Result<T,Box<dyn std::error::Error>>;

fn path(parser:&mut lexopt::Parser)->ParseResult<PathBuf> { Ok(parser.value()?.into()) }
fn text(parser:&mut lexopt::Parser)->ParseResult<String> { Ok(parser.value()?.string()?) }
/// `given` read as a `T`; the error names what it was for and what was given.
fn number<T:std::str::FromStr>(given:&str,what:&str)->ParseResult<T> where T::Err:std::fmt::Display {
    given.parse().map_err(|error|format!("invalid value '{given}' for {what}: {error}").into())
}
fn numeric<T:std::str::FromStr>(parser:&mut lexopt::Parser,flag:&str)->ParseResult<T> where T::Err:std::fmt::Display { number(&text(parser)?,flag) }
/// An option the command needs that was never given.
fn required<T>(value:Option<T>,flag:&str)->ParseResult<T> { value.ok_or_else(||format!("missing required option {flag}").into()) }
/// Exactly the positional arguments a command names, in order: too few or too many is an error.
fn positionals<const N:usize>(values:Vec<OsString>,names:[&str;N])->ParseResult<[String;N]> {
    if values.len()>N {return Err(format!("unexpected argument '{}'",values[N].to_string_lossy()).into());}
    let values=values.into_iter().map(|value|value.string()).collect::<std::result::Result<Vec<_>,_>>()?;
    Ok(<[String;N]>::try_from(values).map_err(|values|format!("missing argument <{}>",names[values.len()]))?)
}

fn parse(args:impl IntoIterator<Item=OsString>)->ParseResult<Parsed> {
    let mut parser=lexopt::Parser::from_args(args);
    let name=match parser.next()? {
        Some(Short('h')|Long("help"))=>return Ok(Parsed::Help),
        Some(Value(name))=>name.string()?,
        Some(arg)=>return Err(arg.unexpected().into()),
        None=>return Ok(Parsed::Help),
    };
    if name=="help" {return Ok(Parsed::Help);}
    if !COMMANDS.contains(&name.as_str()) {return Err(format!("unknown command '{name}'; see --help").into());}
    #[cfg(not(feature="presentation"))]
    if matches!(name.as_str(),"history"|"keep-decisions"|"prose"|"episodes"|"notable"|"motive") {
        while let Some(arg)=parser.next()? {if matches!(arg,Short('h')|Long("help")) {return Ok(Parsed::Help);}}
        return Err(format!("{name} requires the presentation feature").into());
    }
    let mut values=Vec::new();let mut scope=None;
    let mut options=RunOptions::default();
    let mut source_flags=Vec::new();
    let (mut seeds,mut bench_players,mut bench_content)=(None::<String>,None::<String>,None::<PathBuf>);
    let mut bench_day_cap=None;let mut explicit_cap=false;
    let (mut kind,mut actor,mut from,mut to,mut at,mut storylet,mut player)=(None::<String>,None::<String>,None::<String>,None::<String>,None::<String>,None::<String>,None::<String>);
    let mut bindings=Vec::new();let (mut cards_view,mut cut)=(false,false);let mut story=None::<PathBuf>;let mut telling=None::<PathBuf>;
    let (mut alive,mut dead,mut b)=(None::<usize>,None::<usize>,None::<u32>);
    let (mut about,mut on_day,mut held_by)=(None::<String>,None::<u32>,None::<String>);
    let (mut rule,mut other,mut lives)=(None::<String>,None::<PathBuf>,None::<String>);
    let (mut why,mut deep,mut json,mut progress)=(false,false,false,false);
    let mut page=WorldPage::default();
    let mut workers=None::<String>;let mut census=false;
    let (mut roles,mut effects,mut limits)=(false,false,history::WalkLimits::WHOLE);
    let mut top=None::<usize>;let mut only=None;let mut tuning_from=None::<PathBuf>;
    #[cfg(feature="presentation")]
    let (mut packet,mut no_render,mut no_decisions,mut explain,mut assets,mut frame,mut read_all,mut per_kind,mut dump)=
        (false,false,false,None::<u32>,None::<PathBuf>,None::<String>,false,false,None::<PathBuf>);
    let mut raid_trace=false;
    let (mut load,mut policy,mut check)=(None::<PathBuf>,None::<String>,false);let (mut sheet,mut makings)=(None::<PathBuf>,false);
    let mut boss_draws=None;
    while let Some(arg)=parser.next()? {
        let runs=matches!(name.as_str(),"run"|"world"|"barrier-plan"|"batch"|"exercise"|"probe"|"ablate"|"sweep"|"play"|"game");
        match arg {
            Short('h')|Long("help")=>return Ok(Parsed::Help),
            Value(value)=>values.push(value),
            Long("release") if runs||name=="session"=>options.release=Some(path(&mut parser)?),
            Long("seed") if runs=>options.seed=numeric(&mut parser,"--seed")?,
            Long("content") if name=="bench"=>bench_content=Some(path(&mut parser)?),
            Long("content") if runs=>{source_flags.push("--content");options.content=path(&mut parser)?;},
            Long("tuning") if name=="time-from"||name=="diagnose-from"=>tuning_from=Some(path(&mut parser)?),
            Long("raid-trace") if name=="diagnose-from"=>raid_trace=true,
            Long("boss-draws") if name=="diagnose-from"=>boss_draws=Some(numeric(&mut parser,"--boss-draws")?),
            Long("battle-content") if runs=>{source_flags.push("--battle-content");options.battle_content=path(&mut parser)?;},
            Long("battle-text") if runs=>{source_flags.push("--battle-text");options.battle_text=path(&mut parser)?;},
            Long("players") if name=="bench"=>bench_players=Some(text(&mut parser)?),
            Long("players") if runs=>{source_flags.push("--players");options.players=Some(numeric(&mut parser,"--players")?);},
            Long("floors") if runs=>{source_flags.push("--floors");options.floors=Some(numeric(&mut parser,"--floors")?);},
            Long("overlay") if runs||name=="stories"=>{source_flags.push("--overlay");options.overlay.push(path(&mut parser)?);},
            Long("story") if matches!(name.as_str(),"stories"|"history"|"prose"|"bio"|"sample"|"episodes")=>story=Some(path(&mut parser)?),
            Long("telling") if matches!(name.as_str(),"history"|"prose"|"bio"|"sample"|"chronicle"|"episodes"|"why"|"motive")=>telling=Some(path(&mut parser)?),
            Long("day-cap") if name=="bench"=>bench_day_cap=Some(numeric(&mut parser,"--day-cap")?),
            Long("day-cap") if runs=>{options.day_cap=numeric(&mut parser,"--day-cap")?;explicit_cap=true;},
            Long("save-runs") if name=="batch"=>scope=batch_scope(scope,BatchScope::Full)?,
            Long("metrics-only") if name=="batch"=>scope=batch_scope(scope,BatchScope::MetricsOnly)?,
            Long("screen") if name=="batch"=>scope=batch_scope(scope,BatchScope::Screen(ScreenMetrics::Full))?,
            Long("progression-screen") if name=="batch"=>scope=batch_scope(scope,BatchScope::Screen(ScreenMetrics::Progression))?,
            Long("profile") if runs=>{source_flags.push("--profile");options.profile=Some(text(&mut parser)?);},
            Long("progress") if name=="world"=>progress=true,
            Long("no-history") if name=="world"=>page=WorldPage::Skip,
            Long("workers") if name=="barrier-plan"=>workers=Some(text(&mut parser)?),
            Long("census") if name=="barrier-plan"=>census=true,
            Long("barrier") if matches!(name.as_str(),"run"|"world"|"batch"|"exercise"|"probe"|"ablate"|"sweep")=>options.barrier=true,
            Short('o')|Long("output") if runs||matches!(name.as_str(),"history"|"bench"|"experiment"|"session"|"packet")=>options.output=Some(path(&mut parser)?),
            #[cfg(feature="presentation")]
            Long("assets") if name=="history"=>assets=Some(path(&mut parser)?),
            Long("seeds") if matches!(name.as_str(),"batch"|"ablate"|"sweep"|"game")=>seeds=Some(text(&mut parser)?),
            Long("only") if name=="ablate"=>only=Some(text(&mut parser)?),
            Long("why") if matches!(name.as_str(),"bio"|"sample")=>why=true,
            Long("alive") if name=="sample"=>alive=Some(numeric(&mut parser,"--alive")?),
            Long("dead") if name=="sample"=>dead=Some(numeric(&mut parser,"--dead")?),
            Long("at") if matches!(name.as_str(),"player"|"stuck")=>at=Some(text(&mut parser)?),
            Long("kind") if name=="chronicle"=>kind=Some(text(&mut parser)?),
            Long("actor") if matches!(name.as_str(),"chronicle"|"stories")=>actor=Some(text(&mut parser)?),
            Long("from") if matches!(name.as_str(),"chronicle"|"trace")=>from=Some(text(&mut parser)?),
            Long("to") if matches!(name.as_str(),"chronicle"|"trace")=>to=Some(text(&mut parser)?),
            Long("b") if name=="fact"=>b=Some(numeric(&mut parser,"--b")?),
            Long("target") if name=="incident"=>about=Some(text(&mut parser)?),
            Long("day") if name=="incident"=>on_day=Some(numeric(&mut parser,"--day")?),
            Long("holder") if name=="incident"=>held_by=Some(text(&mut parser)?),
            Long("rule") if name=="packet"=>rule=Some(text(&mut parser)?),
            Long("other") if name=="packet"=>other=Some(path(&mut parser)?),
            Long("lives") if name=="packet"=>lives=Some(text(&mut parser)?),
            Long("storylet") if name=="stories"=>storylet=Some(text(&mut parser)?),
            Long("bind") if name=="stories"=>bindings.push(text(&mut parser)?),
            Long("cards") if name=="stories"=>cards_view=true,
            Long("cut") if name=="stories"=>cut=true,
            Long("deep") if name=="why"=>deep=true,
            Long("roles") if name=="why"=>roles=true,
            Long("effects") if name=="why"=>effects=true,
            Long("max-hops") if name=="why"=>limits.max_hops=numeric(&mut parser,"--max-hops")?,
            Long("max-nodes") if name=="why"=>{limits.max_nodes=numeric(&mut parser,"--max-nodes")?;if limits.max_nodes==0 {return Err("--max-nodes counts the event itself and must be at least 1".into());}},
            Long("top") if matches!(name.as_str(),"notable"|"episodes"|"motive"|"packet")=>top=Some(numeric(&mut parser,"--top")?),
            #[cfg(feature="presentation")]
            Long("explain") if name=="notable"=>explain=Some(numeric(&mut parser,"--explain")?),
            #[cfg(feature="presentation")]
            Long("packet") if name=="prose"=>packet=true,
            #[cfg(feature="presentation")]
            Long("no-render") if name=="prose"=>no_render=true,
            #[cfg(feature="presentation")]
            Long("no-decisions") if matches!(name.as_str(),"history"|"prose"|"motive")=>no_decisions=true,
            #[cfg(feature="presentation")]
            Long("frame") if name=="motive"=>frame=Some(text(&mut parser)?),
            #[cfg(feature="presentation")]
            Long("all") if name=="motive"=>read_all=true,
            #[cfg(feature="presentation")]
            Long("per-kind") if name=="motive"=>per_kind=true,
            #[cfg(feature="presentation")]
            Long("dump") if name=="prose"=>dump=Some(path(&mut parser)?),
            Long("player") if name=="trace"=>player=Some(text(&mut parser)?),
            Long("as") if matches!(name.as_str(),"play"|"game")=>player=Some(text(&mut parser)?),
            Long("load") if name=="game"=>load=Some(path(&mut parser)?),
            Long("policy") if name=="game"=>policy=Some(text(&mut parser)?),
            Long("sheet") if name=="game"=>sheet=Some(path(&mut parser)?),
            Long("makings") if name=="game"=>makings=true,
            Long("check") if name=="game"=>check=true,
            Long("json") if matches!(name.as_str(),"play"|"game"|"trait-value"|"health"|"prose")=>json=true,
            arg=>return Err(arg.unexpected().into()),
        }
    }
    if options.release.is_some() {
        if let Some(flag)=source_flags.first() {return Err(format!("--release conflicts with {flag}").into());}
        if !matches!(name.as_str(),"run"|"world"|"batch"|"play"|"game"|"session") {return Err(format!("--release conflicts with the source authoring command {name}").into());}
    }
    #[cfg(not(feature="authoring"))]
    {
        if matches!(name.as_str(),"exercise"|"probe"|"ablate"|"sweep"|"matrix"|"bench") {return Err(format!("{name} requires the authoring feature").into());}
        if !source_flags.is_empty()||story.is_some()||telling.is_some() {return Err("source options require the authoring feature".into());}
        if matches!(name.as_str(),"run"|"world"|"batch"|"play"|"game")&&options.release.is_none() {return Err("source input requires the authoring feature; supply --release <PATH>".into());}
    }
    #[cfg(feature="authoring")]
    if matches!(name.as_str(),"exercise"|"probe") {options.profile=Some("exercise".into());}
    #[cfg(feature="authoring")]
    if options.profile.is_some() {exercise::apply_profile(&mut options,explicit_cap).map_err(|error|error.to_string())?;}
    #[cfg(feature="authoring")]
    if name=="probe" {exercise::apply_probe(&mut options,explicit_cap).map_err(|error|error.to_string())?;}
    let retell=Retell {telling:telling.take(),story:if name=="stories" {None} else {story.take()}};
    let cmd=match name.as_str() {
        "run"=>{positionals(values,[])?;Cmd::Run {options:RunOptions {chronicle:SEALED_RUN,..options}}}
        "world"=>{positionals(values,[])?;Cmd::Told {options:RunOptions {chronicle:SEALED_RUN,..options},progress,page}}
        "barrier-plan"=>{positionals(values,[])?;Cmd::BarrierPlan {options,workers:workers.unwrap_or_else(||"2,4,8,18".to_owned()),census}}
        #[cfg(feature="presentation")]
        "history"=>{let [run]=positionals(values,["RUN"])?;Cmd::History {run:run.into(),output:options.output,assets,retell,no_decisions}}
        #[cfg(feature="presentation")]
        "keep-decisions"=>{let [run]=positionals(values,["RUN"])?;Cmd::KeepDecisions {run:run.into()}}
        #[cfg(feature="memory-audit")]
        "audit-memory"=>{let [run]=positionals(values,["RUN"])?;Cmd::AuditMemory {run:run.into()}}
        "verify"=>{let [run]=positionals(values,["RUN"])?;Cmd::Verify {run:run.into()}}
        "health"=>{let [root]=positionals(values,["RUN|BATCH"])?;Cmd::Health {root:root.into(),json}}
        "matrix"=>{let [plan]=positionals(values,["PLAN.json"])?;Cmd::Matrix {plan:plan.into()}}
        "experiment"=>{
            let (action,input,output)=if values.first().is_some_and(|value|value=="report") {
                if options.output.is_some() {return Err("experiment report takes an output directory as its last argument".into());}
                let [action,input,output]=positionals(values,["ACTION","BUNDLE","OUTPUT"])?;(action,input,PathBuf::from(output))
            } else {let [action,input]=positionals(values,["ACTION","PLAN|BUNDLE"])?;(action,input,required(options.output,"--output")?)};
            if !matches!(action.as_str(),"freeze"|"run"|"report") {return Err("experiment action must be freeze, run or report".into());}
            Cmd::Experiment {action,input:input.into(),output}
        }
        "session"=>{
            let [action,input]=positionals(values,["ACTION","SCENARIO|ARCHIVE"])?;
            match action.as_str() {
                "run"=>Cmd::SessionRun {scenario:input.into(),release:required(options.release,"--release")?,output:required(options.output,"--output")?},
                "verify"=>{if options.release.is_some()||options.output.is_some() {return Err("session verify reads the archived release and takes no run options".into());}Cmd::SessionVerify {archive:input.into()}},
                _=>return Err("session action must be run or verify".into()),
            }
        }
        "summary"=>{let [run]=positionals(values,["RUN"])?;Cmd::Summary {run:run.into()}}
        "diagnose-from"=>{let [run,start,days]=positionals(values,["RUN","DAY|floor:N","DAYS"])?;
            let checkpoint=if let Some(floor)=start.strip_prefix("floor:") {continuation::Checkpoint::Floor(number(floor,"floor")?)}
                else {continuation::Checkpoint::Day(number(&start,"DAY")?)};
            Cmd::DiagnoseFrom {run:run.into(),checkpoint,days:number(&days,"DAYS")?,tuning:tuning_from,raid_trace,boss_draws}}
        "time-from"=>{let [run,day,days]=positionals(values,["RUN","DAY","DAYS"])?;Cmd::TimeFrom {run:run.into(),day:number(&day,"DAY")?,days:number(&days,"DAYS")?,tuning:tuning_from}}
        "stuck"=>{let [run]=positionals(values,["RUN"])?;Cmd::Stuck {run:run.into(),at:at.as_deref().map(|day|number(day,"--at")).transpose()?}}
        "guilds"=>{let [run]=positionals(values,["RUN"])?;Cmd::Guilds {run:run.into()}}
        "weekly"=>{let [run]=positionals(values,["RUN"])?;Cmd::Weekly {run:run.into()}}
        #[cfg(feature="presentation")]
        "notable"=>{let [run]=positionals(values,["RUN"])?;Cmd::Notable {run:run.into(),top:top.unwrap_or(25),explain}}
        #[cfg(feature="presentation")]
        "episodes"=>{let [run]=positionals(values,["RUN"])?;Cmd::Episodes {run:run.into(),top:top.unwrap_or(10),retell}}
        #[cfg(feature="presentation")]
        "motive"=>{let [run]=positionals(values,["RUN"])?;Cmd::Motive {run:run.into(),frame:frame.unwrap_or_else(||"acted".to_owned()),top:top.unwrap_or(10),retell,no_decisions,reading:a2_worldlab::report::prose::motive::Reading {all:read_all,per_kind}}}
        #[cfg(feature="presentation")]
        "prose"=>{let [run]=positionals(values,["RUN"])?;Cmd::Prose {run:run.into(),packet,render:!no_render,json,dump,retell,no_decisions}}
        "bio"=>{let [run,player]=positionals(values,["RUN","PLAYER"])?;Cmd::Bio {run:run.into(),player,why,retell}}
        "sample"=>{let [run]=positionals(values,["RUN"])?;Cmd::Sample {run:run.into(),alive:alive.unwrap_or(5),dead:dead.unwrap_or(5),why,retell}}
        "player"=>{let [run,player]=positionals(values,["RUN","PLAYER"])?;Cmd::Player {run:run.into(),player,at}}
        "chronicle"=>{let [run]=positionals(values,["RUN"])?;Cmd::Chronicle {run:run.into(),kind,actor,from,to,retell}}
        "item"=>{let [run,item]=positionals(values,["RUN","ITEM"])?;Cmd::Item {run:run.into(),item:number(&item,"<ITEM>")?}}
        "fact"=>{let [run,kind,a]=positionals(values,["RUN","KIND","A"])?;Cmd::Fact {run:run.into(),kind,a,b:b.unwrap_or(0)}}
        "incident"=>{let [run,kind,doer]=positionals(values,["RUN","KIND","DOER"])?;Cmd::Incident {run:run.into(),kind,doer,target:about,day:on_day,holder:held_by}}
        "packet"=>{let [run]=positionals(values,["RUN"])?;
            Cmd::Packet {run:run.into(),other,rule:rule.ok_or("missing --rule")?,top:top.unwrap_or(10),lives,output:options.output.take().ok_or("missing -o <DIR>")?}},
        "rel"=>{let [run,a,b]=positionals(values,["RUN","A","B"])?;Cmd::Rel {run:run.into(),a,b}}
        "stories"=>{
            let (run,why_not)=match values.as_slice() {
                [run] => (PathBuf::from(run.clone()),None),
                [run,command,storylet] if command=="why-not" => (PathBuf::from(run.clone()),Some(storylet.to_str().ok_or("storylet names must be valid UTF-8")?.to_owned())),
                [_,command,..] if command=="why-not" => return Err("stories why-not needs exactly one storylet name".into()),
                [_,extra,..] => return Err(format!("unexpected stories argument '{}'",extra.to_string_lossy()).into()),
                [] => return Err("missing argument <RUN>".into()),
            };
            if why_not.is_some()&&storylet.is_some(){return Err("use the positional storylet after why-not, not --storylet".into());}
            if why_not.is_none()&&!bindings.is_empty(){return Err("--bind is only valid with stories why-not".into());}
            if story.is_none()&&!options.overlay.is_empty(){return Err("--overlay is tried on the story pack named by --story".into());}
            Cmd::Stories {run,storylet,actor,why_not,bindings,story,overlay:options.overlay,cards:cards_view,cut}
        }
        "why"=>{let [run,event]=positionals(values,["RUN","EVENT"])?;Cmd::Why {run:run.into(),event:number(&event,"<EVENT>")?,deep,roles,effects,limits,retell}}
        "trace"=>{let [run]=positionals(values,["RUN"])?;Cmd::Trace {run:run.into(),player:required(player,"--player")?,from:required(from,"--from")?,to:required(to,"--to")?}}
        "exercise"=>{positionals(values,[])?;Cmd::Exercise {options}}
        "probe"=>{positionals(values,[])?;Cmd::Probe {options}}
        "batch"=>{positionals(values,[])?;Cmd::Batch {seeds:seeds.unwrap_or_else(||"1..3".to_owned()),options:RunOptions {chronicle:SEALED_RUN,..options},scope:scope.unwrap_or(BatchScope::Screen(ScreenMetrics::Progression))}}
        "ablate"=>{positionals(values,[])?;Cmd::Ablate {seeds:seeds.unwrap_or_else(||"1..3".to_owned()),options,only}}
        #[cfg(feature="authoring")]
        "sweep"=>{let [range]=positionals(values,["NAME=A..B[:STEP]"])?;let range=experiments::Sweep::parse(&range).map_err(|error|error.to_string())?;Cmd::Sweep {seeds:seeds.unwrap_or_else(||"1..3".to_owned()),options,range}}
        "compare"=>{let [a,b]=positionals(values,["A","B"])?;Cmd::Compare {a:a.into(),b:b.into()}}
        "trait-value"=>{let [batch]=positionals(values,["BATCH"])?;Cmd::TraitValue {batch:batch.into(),json}}
        "cast"=>{let [batch]=positionals(values,["BATCH"])?;Cmd::Cast {batch:batch.into()}}
        "bench"=>{positionals(values,[])?;Cmd::Bench {players:bench_players.unwrap_or_else(||"100,1000".to_owned()),content:bench_content.unwrap_or_else(||"content".into()),day_cap:bench_day_cap.unwrap_or(60),output:options.output.unwrap_or_else(||"experiments/bench.json".into())}}
        "play"=>{positionals(values,[])?;Cmd::Play {player:required(player,"--as")?,options,json}}
        "game"=>{
            positionals(values,[])?;
            if policy.is_none()&&(check||seeds.is_some()||options.output.is_some()) {return Err("--check, --seeds and --output belong to --policy".into());}
            if policy.is_some()&&load.is_some() {return Err("--policy starts its own games and takes no --load".into());}
            if makings&&(sheet.is_some()||policy.is_some()||load.is_some()||player.is_some()||json) {return Err("--makings only prints what a sheet can hold; it goes with none of --sheet, --load, --policy, --as and --json".into());}
            if sheet.is_some()&&(policy.is_some()||load.is_some()) {return Err("--sheet makes the person of a new game; it goes with neither --load nor --policy".into());}
            let held=match &seeds {Some(held)=>self::seeds(held).map_err(|error|error.to_string())?,None=>vec![options.seed]};
            Cmd::Game(game::Options {person:player.unwrap_or_else(||"0".to_owned()),load,sheet,makings,json,policy,seeds:held,check,run:options})
        }
        other=>unreachable!("{other} is in COMMANDS but has no case"),
    };
    Ok(Parsed::Command(cmd))
}

#[derive(Clone, Serialize, Deserialize)]
struct BatchRow { seed:u64, metrics:Metrics, patterns:Vec<String>, elapsed_micros:u64, final_hash:String, invariant_error:Option<String>, peak_state_bytes:u64 }

/// Wall-clock time the tool spent in each stage of a run. These are tool timings for the
/// run's profile: they never enter simulation state, decisions or the world hash.
#[derive(Clone, Copy, Default)]
#[cfg_attr(not(feature="allocation-audit"),allow(dead_code))]
struct Stages {
    load: std::time::Duration,
    setup: std::time::Duration,
    simulation: std::time::Duration,
    validation: std::time::Duration,
    snapshot_submit: std::time::Duration,
    weekly: std::time::Duration,
    tuning: std::time::Duration,
    recognise: std::time::Duration,
    save_final: std::time::Duration,
    history_render: std::time::Duration,
}
/// Runs `operation` and adds its wall time to `slot`.
fn timed<R>(slot:&mut std::time::Duration,operation:impl FnOnce()->R)->R {
    #[allow(clippy::disallowed_types)]
    let start=Instant::now();
    let result=operation();
    *slot+=start.elapsed();
    result
}

struct MeasuredRun {
    world: World,
    /// What the story program recognised in the finished run.
    recognised: stories::Recognised,
    elapsed_micros: u64,
    /// How long recognising it took.
    recognition_micros: u64,
    peak_state: PeakState,
    day100_ns_per_decision: Option<u64>,
    stages: Stages,
    #[cfg(feature="allocation-audit")]
    allocations: a2_allocation_audit::RunCounts,
}

// Capture the components at the same sample that establishes the resident bound.
// Saved Worlds omit the live observer and may restore different spare capacities.
#[derive(Clone, Copy, Default)]
struct PeakState {bytes:u64,at:SimTime,propagation_bytes:u64,observer_bytes:u64,#[cfg(feature="memory-audit")]players_bytes:u64,#[cfg(feature="memory-audit")]content_bytes:u64,#[cfg(feature="memory-audit")]commitments_bytes:u64,#[cfg(feature="memory-audit")]commitment_storage_bytes:u64,#[cfg(feature="memory-audit")]commitment_details_bytes:u64,#[cfg(feature="memory-audit")]fights_bytes:u64,#[cfg(feature="memory-audit")]unclassified_bytes:u64}
impl PeakState {
    fn sample(&mut self,world:&World) {
        #[cfg(feature="memory-audit")]
        let allocation=a2_sim::memory::state_allocation_breakdown(world);
        #[cfg(feature="memory-audit")]
        let bytes=allocation.total_bytes;
        #[cfg(not(feature="memory-audit"))]
        let bytes=state_bytes(world);
        if bytes<=self.bytes {return;}
        self.bytes=bytes;
        self.at=world.time;
        #[cfg(feature="memory-audit")]
        {self.propagation_bytes=allocation.propagation_bytes;self.observer_bytes=allocation.observer_bytes;self.players_bytes=allocation.players_bytes;self.content_bytes=allocation.content_bytes;self.commitments_bytes=allocation.commitments_bytes;self.commitment_storage_bytes=allocation.commitment_storage_bytes;self.commitment_details_bytes=allocation.commitment_details_bytes;self.fights_bytes=allocation.fights_bytes;self.unclassified_bytes=allocation.other_bytes;}
        #[cfg(not(feature="memory-audit"))]
        {self.propagation_bytes=world.propagation.allocation_bytes();self.observer_bytes=a2_sim::memory::observer_allocation_bound(world);}
        assert!(self.propagation_bytes+self.observer_bytes<=bytes,"memory components belong to the total bound");
    }
}

#[derive(Serialize, Deserialize)]
struct BenchRow {
    code:String,
    target:String,
    seed:u64,
    players:u16,
    day_cap:u32,
    elapsed_micros:u64,
    final_hash:String,
    allocation_audit:bool,
    memory_audit:bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    content_pack_fingerprint:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    battle_content_fingerprint:Option<String>,
    metrics:Metrics,
}

fn main() -> ExitCode {
    let args:Vec<OsString>=std::env::args_os().skip(1).collect();
    // These commands read their own arguments, so help is answered for them before they run.
    if a2_help::wants_help(&args)&&args.first().and_then(|argument|argument.to_str()).is_some_and(|name|name.starts_with("policy-")) {a2_help::print(HELP);return ExitCode::SUCCESS;}
    match args.first().and_then(|argument|argument.to_str()) {
        Some("policy-capture" | "policy-prefix" | "policy-checkpoint" | "policy-transition" | "policy-eval" | "policy-identity" | "policy-co-location" | "policy-supply" | "policy-capture-frontier")=>return match policy_lab::cli(&args) {Ok(())=>ExitCode::SUCCESS,Err(error)=>{eprintln!("error: {error}");ExitCode::FAILURE}},
        _=>{},
    }
    match parse(args) {
        Ok(Parsed::Help) => { a2_help::print(HELP); ExitCode::SUCCESS }
        Ok(Parsed::Command(cmd)) => match execute(cmd) { Ok(()) => ExitCode::SUCCESS, Err(error) => { eprintln!("error: {error}"); ExitCode::FAILURE } },
        Err(error) => { eprintln!("error: {error}\n{}",a2_help::hint("worldlab")); ExitCode::from(2) }
    }
}

fn execute(cmd:Cmd)->Result<()> {
    match cmd {
        #[cfg(not(feature="authoring"))]
        Cmd::Matrix {..}|Cmd::Exercise {..}|Cmd::Probe {..}|Cmd::Ablate {..}|Cmd::Bench {..}=>return Err("command requires the authoring feature".into()),
        Cmd::Run { options } => { let measured = run(&options)?; println!("{}", a2_sim::world::hex(&measured.world.hash())); }
        Cmd::Told { options,progress,page } => { let path=run_world_with_progress(&options,progress,page)?;println!("{}",path.display()); }
        #[cfg(not(feature="allocation-audit"))]
        Cmd::BarrierPlan {..}=>return Err("barrier-plan requires the allocation-audit feature".into()),
        #[cfg(feature="allocation-audit")]
        Cmd::BarrierPlan { options,workers,census:false } => barrier_plan(&options,&workers)?,
        #[cfg(feature="allocation-audit")]
        Cmd::BarrierPlan { options,census:true,.. } => barrier_census(&options)?,
        #[cfg(feature="presentation")]
        Cmd::History { run,output,assets,retell,no_decisions } => {
            let start=Instant::now();
            eprintln!("Loading {}",run.display());
            let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;let path=output.unwrap_or_else(||run.join("history.html"));
            eprintln!("Rendering ({:.1}s to load)",start.elapsed().as_secs_f64());
            // What listing the decisions the page links to reads of the run's worlds is what rendering the page reads of them.
            a2_worldlab::report::reading(||->Result<()> {
                // The scoring of the decisions the page links to is replayed for it, unless asked not to.
                if !no_decisions {
                    let traced=Instant::now();
                    saved.decisions=a2_worldlab::decisions::for_page(&saved)?;
                    eprintln!("Replayed {} decisions in {:.1}s",saved.decisions.len(),traced.elapsed().as_secs_f64());
                }
                match assets {
                    Some(dir)=>fs::write(&path,a2_worldlab::report::render_with(&saved,&a2_worldlab::report::Assets::from_dir(&dir)?))?,
                    None=>write_history(&saved,&path)?,
                }
                storage::keep_stories(&saved,||observations(&saved.story,&saved.recognised.matches))
            })?;
            eprintln!("Done in {:.1}s",start.elapsed().as_secs_f64());
            println!("{}",path.display());
        }
        #[cfg(feature="presentation")]
        Cmd::KeepDecisions { run } => {
            let mut saved=storage::load(&run)?;
            saved.decisions=a2_worldlab::decisions::keep(&saved)?;
            a2_worldlab::decisions::write(&run,&saved.decisions)?;
            let path=run.join("history.html");write_history(&saved,&path)?;println!("{}",path.display());
        }
        #[cfg(feature="memory-audit")]
        Cmd::AuditMemory { run } => audit_memory(&run)?,
        Cmd::Verify { run:path } => { let saved=storage::load(&path)?; let replayed=replay(&saved, None, saved.world.time)?;
            if replayed.hash()!=saved.world.hash() { return Err(format!("replay final hash differs: {} != {}",a2_sim::world::hex(&replayed.hash()),saved.meta.final_hash).into()); }
            println!("verified {}",saved.meta.final_hash); }
        Cmd::Guilds {run}=>{
            let saved=storage::load(&run)?;
            for history in a2_analysis::guilds::histories(&saved.world) {
                let group=&saved.world.groups[history.group.index()];
                println!("#{} {} · {} members · {} col",group.id.0,group.title(&saved.content.bands),group.members.len(),group.purse);
                for event in history.events {println!("{}",history::render(&saved.world,&saved.content,&saved.world.chronicle[event.index()]));}
            }
        },
        Cmd::Health {root,json}=>health::show(&root,json)?,
        Cmd::Experiment {action,input,output}=>match action.as_str() {"freeze"=>release_experiments::freeze(&input,&output)?,"run"=>release_experiments::run(&input,&output)?,"report"=>release_experiments::report(&input,&output)?,_=>unreachable!("validated experiment action")},
        Cmd::SessionRun {scenario,release,output}=>session_host::run(&scenario,&release,&output)?,
        Cmd::SessionVerify {archive}=>session_host::verify(&archive)?,
        #[cfg(feature="authoring")]
        Cmd::Matrix {plan}=>matrix::run(&plan)?,
        Cmd::Summary { run } => { let saved=storage::load(&run)?; print_summary(&saved)?; }
        Cmd::TimeFrom { run,day,days,tuning } => time_from(&run,day,days,tuning.as_deref())?,
        Cmd::DiagnoseFrom { run,checkpoint,days,tuning,raid_trace,boss_draws } => continuation::run(&run,checkpoint,days,tuning.as_deref(),raid_trace,boss_draws)?,
        Cmd::Stuck { run,at } => stuck::show(&run,at)?,
        Cmd::Weekly { run } => {
            use a2_sim::ledger::{MoneySource,MoneySink,Service,Source,Loss};
            // Loading checked the recorded final hash against the final world.
            let saved=storage::load(&run)?;let series=weekly::read(&run,&saved.world,a2_release::Digest::parse(&saved.meta.final_hash)?.bytes())?;
            print_json(&serde_json::json!({"columns":{"money_sources":MoneySource::ALL.iter().map(|kind|kind.name()).collect::<Vec<_>>(),"money_sinks":MoneySink::ALL.iter().map(|kind|kind.name()).collect::<Vec<_>>(),"services":Service::ALL.iter().map(|kind|kind.name()).collect::<Vec<_>>(),"sources":Source::ALL.iter().map(|kind|kind.name()).collect::<Vec<_>>(),"losses":Loss::ALL.iter().map(|kind|kind.name()).collect::<Vec<_>>(),"stock_prices":a2_base::Stock::ALL.iter().map(|kind|kind.name()).collect::<Vec<_>>()},"series":series}))?;
        },
        #[cfg(feature="presentation")]
        Cmd::Motive { run,frame,top,retell,no_decisions,reading } => {
            let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;
            if !no_decisions&&saved.decisions.is_empty() {saved.decisions=a2_worldlab::decisions::for_page(&saved)?;}
            let frame=a2_content::telling::Frame::parse(&frame).ok_or_else(||format!("a frame is one of {}",a2_content::telling::Frame::ALL.map(a2_content::telling::Frame::name).join(", ")))?;
            print!("{}",a2_worldlab::report::prose::motive::packet(&saved,frame,top,reading));
        }
        #[cfg(feature="presentation")]
        Cmd::Prose { run,packet,render,json,dump,retell,no_decisions } => {
            let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;
            if packet {print!("{}",a2_worldlab::report::prose::packet(&saved));return Ok(());}
            if render||dump.is_some() {a2_worldlab::report::prose::stand_in_for_the_run(&mut saved)?;}
            // The measure reads the page as a history writes it, with the scoring of the decisions the page links to.
            if !no_decisions&&saved.decisions.is_empty() {saved.decisions=a2_worldlab::decisions::for_page(&saved)?;}
            if let Some(dir)=dump {return a2_worldlab::report::prose::dump(&saved,&dir);}
            let measured=a2_worldlab::report::prose::measure(&saved,render);
            if json {print_json(&measured.json())?;} else {print!("{}",measured.render());}
            if !measured.passes() {return Err("the prose gate is not met".into());}
        }
        #[cfg(feature="presentation")]
        Cmd::Episodes { run,top,retell } => {
            let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;
            print!("{}",a2_worldlab::report::diagnose(&saved,top));
        }
        #[cfg(feature="presentation")]
        Cmd::Notable { run,top,explain } => {
            let saved=storage::load(&run)?;
            print!("{}",a2_worldlab::report::prose::notable(&saved,top,explain)?);
        }
        Cmd::Bio { run,player,why,retell } => { let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;let scores=a2_analysis::notability::scores(&saved.world,&saved.content);let biographies=biography_index(&saved,&scores); print_bio(&saved,resolve_player(&saved,&player)?,why,&biographies); }
        Cmd::Sample { run,alive,dead,why,retell } => { let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;let scores=a2_analysis::notability::scores(&saved.world,&saved.content);let biographies=biography_index(&saved,&scores);
            for (living,count) in [(true,alive),(false,dead)] { let mut players:Vec<PlayerId>=saved.world.players.iter().filter(|p|p.is_alive()==living).map(|p|p.id).collect();
                let mut rng=a2_sim::rng::stream(saved.meta.seed,a2_sim::rng::RngTag::Storylet,u64::from(living),0);
                for i in (1..players.len()).rev() { let j=rng.range(0,(i+1) as u32) as usize; players.swap(i,j); }
                for player in players.iter().take(count) { print_bio(&saved,*player,why,&biographies); }
                if players.len()<count { println!("Only {} {} players available for {} requested biographies",players.len(),if living {"living"} else {"dead"},count); }
            }
        }
        Cmd::Player { run,player,at } => { let saved=storage::load(&run)?; let id=resolve_player(&saved,&player)?;
            let world=if let Some(at)=at { let at=parse_time(&at)?;if at>saved.world.time{return Err("requested time follows the end of the recorded run".into());}require_reproduction(&saved,at,at)?;replay(&saved,Some(at),at)? } else {(*saved.world).clone()};
            print_json(&world.players[id.index()])?;
            // What they make of whom, and the particular acts it rests on, which the record above holds only as references.
            let impressions=incident::impressions(&world,&saved.content,id);
            if !impressions.is_empty() {println!("impressions held:");}
            for line in impressions {println!("{line}");} }
        Cmd::Chronicle { run,kind,actor,from,to,retell } => { let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;
            let filter=ChronicleFilter {kind:kind.as_deref(),actor:actor.as_deref().map(|a|resolve_player(&saved,a)).transpose()?,from:from.as_deref().map(parse_time).transpose()?,to:to.as_deref().map(parse_time).transpose()?};
            for event in history::query(&saved.world,&saved.content,&filter) {println!("{}",history::render(&saved.world,&saved.content,event));} }
        Cmd::Item { run,item } => { let saved=storage::load(&run)?; let item=saved.world.items.get(ItemId(item).index()).ok_or_else(||format!("unknown item {item}"))?;
            print_json(item)?; for event in &saved.world.chronicle {if event.item==Some(item.id) {println!("{}",history::render(&saved.world,&saved.content,event));}} }
        Cmd::Fact { run,kind,a,b } => { let saved=storage::load(&run)?;
            let kind=saved.content.facts.iter().find(|f|f.name==kind).ok_or_else(||format!("unknown fact kind {kind}"))?;
            let a=match a.parse::<u32>() {Ok(id)=>id,Err(_)=>u32::from(saved.content.locations.iter().find(|l|l.name==a).ok_or_else(||format!("unknown fact argument {a}"))?.id.0)};
            for record in saved.world.propagation.iter().filter(|r|r.key().kind==kind.id&&r.key().a==a&&r.key().b==b) {print_json(&record)?;} }
        Cmd::Incident { run,kind,doer,target,day,holder } => { let saved=storage::load(&run)?;
            let kind=saved.content.incidents.iter().find(|known|known.name==kind).ok_or_else(||format!("unknown incident kind {kind}; one of {}",saved.content.incidents.iter().map(|known|known.name.as_str()).collect::<Vec<_>>().join(", ")))?.id;
            let doer=resolve_player(&saved,&doer)?;
            let target=target.as_deref().map(|target|resolve_player(&saved,target)).transpose()?;let holder=holder.as_deref().map(|holder|resolve_player(&saved,holder)).transpose()?;
            let lines=incident::report(&saved.world,&saved.content,kind,doer,target,day,holder);
            if lines.is_empty() {println!("nobody holds it");}
            for line in lines {println!("{line}");} }
        Cmd::Packet { run,other,rule,top,lives,output } => packet::write(&run,other.as_deref(),&rule,top,lives.as_deref(),&output)?,
        Cmd::Rel { run,a,b } => { let saved=storage::load(&run)?; let a=resolve_player(&saved,&a)?;let b=resolve_player(&saved,&b)?;
            for (from,to) in [(a,b),(b,a)] {println!("{} -> {}",history::player_name(&saved.world,&saved.content,from),history::player_name(&saved.world,&saved.content,to));
                if let Some(edge)=saved.world.players[from.index()].relations.iter().find(|r|r.to==to) { print_json(edge)?; }
                // The particular acts the one holds that the other did or had done to them.
                for held in saved.world.players[from.index()].incidents.held().iter().filter(|held|held.doer==to||held.target==Some(to)) {println!("  holds {}",incident::line(&saved.world,&saved.content,held));} }
            for event in &saved.world.chronicle {if event.actors.contains(&a)&&event.actors.contains(&b) {println!("{}",history::render(&saved.world,&saved.content,event));}} }
        Cmd::Stories { run,storylet,actor,why_not,bindings,story,overlay,cards,cut } => { let mut saved=storage::load(&run)?; let actor=actor.as_deref().map(|a|resolve_player(&saved,a)).transpose()?;
            // Matches are derived, so a pattern is tried on a finished run by reading it again and simulating nothing.
            #[cfg(feature="authoring")]
            if let Some(tree)=story {
                saved.story=a2_cardinal::story::compile(&tree,&overlay,&saved.content)?;
                saved.story_program=saved.story.program()?;
                saved.recognised=stories::Recognised::of(&saved.story_program,&saved.world,&saved.content)?;
            }
            if let Some(name)=why_not {
                let bindings=story_bindings(&saved,&bindings)?;
                let events=stories::typed_events(&saved.world,&saved.content,&saved.story_program)?;
                let answers=saved.story_program.why_not(&name,&events,&bindings)?;
                if answers.is_empty(){print_json(&serde_json::json!({"storylet":name,"status":"no-trigger-events"}))?;}
                else{for answer in &answers {print_json(answer)?;}}
            } else if cards||cut {
                if cards {a2_worldlab::story_cards::print_cards(&saved,storylet.as_deref())?;}
                if cut {a2_worldlab::story_cards::print_cut(&saved)?;}
            } else {
                let teller=stories::Teller {program:&saved.story_program,world:&saved.world,content:&saved.content};
                for matched in &saved.recognised.matches {
                    let name=&saved.story.definition.patterns[usize::from(matched.pattern)].name;
                    if storylet.as_ref().is_none_or(|wanted|wanted==name)&&actor.is_none_or(|id|teller.people(matched).contains(&id)) {let mut told=told_match(&saved.story,matched);told["says"]=said(&teller,matched).into();print_json(&told)?;}
                }
            }
        }
        Cmd::Why { run,event,deep,roles,effects,limits,retell } => { let mut saved=storage::load(&run)?;retell.apply(&mut saved)?;
            let event=saved.world.chronicle.iter().find(|e|e.id==EventId(event)).ok_or_else(||format!("unknown event {event}"))?;
            let causes=history::Causes::new(&saved.world);
            let back=causes.walk(event.id,history::Toward::Causes,limits);
            for linked in &back.events {
                println!("{}",history::render(&saved.world,&saved.content,linked));
                if roles {for line in why_role_lines(&saved.world,&saved.content,&causes,linked) {println!("{line}");}}
                print_json(&linked.reasons)?;
                for reason in &linked.reasons {
                    if let a2_protocol::ReasonRef::Belief(fact)=&reason.reference {
                        for actor in &linked.actors {
                            let chain=history::propagation_chain(&saved.world,*actor,fact.into(),linked.time);
                            if !chain.is_empty(){print_json(&serde_json::json!({"actor":actor,"belief":fact,"propagation":chain}))?;}
                        }
                    }
                }
            }
            println!("causes: {}",back.status());
            if effects {
                let on=causes.walk(event.id,history::Toward::Effects,limits);
                // The event itself is told above; what came of it follows.
                for linked in on.events.iter().filter(|linked|linked.id!=event.id) {
                    println!("{}",history::render(&saved.world,&saved.content,linked));
                    if roles {for line in why_role_lines(&saved.world,&saved.content,&causes,linked) {println!("{line}");}}
                }
                println!("effects: {}",on.status());
            }
            {
                let (decisions,ties,notable)=(a2_analysis::why::Decisions::new(saved.world.players.len(),&saved.decisions),a2_analysis::ties::Ties::new(&saved.world,&saved.content),a2_analysis::notability::Reckoning::new(&saved.world,&saved.content));
                let index=a2_analysis::motive::CauseIndex::new(&saved.world);let digest=a2_analysis::motive::Motive::new(&saved.world,&decisions,&ties,&notable,&index).digest(event);
                println!("digest ({}):",saved.world.telling.frame(event.kind).map_or("no frame",|frame|frame.name()));
                for line in &digest.lines {println!("  [{:?}, {:?}] {}",line.slot,line.provenance,line.told.text);}
                if digest.is_empty() {println!("  nothing is recorded that says why");}
            }
            if deep {let actor=event.actors.first().ok_or("system event has no player decision")?; trace(&saved,*actor,SimTime(event.time.0.saturating_sub(1440)),event.time)?;} }
        Cmd::Trace { run,player,from,to } => {let saved=storage::load(&run)?;trace(&saved,resolve_player(&saved,&player)?,parse_time(&from)?,parse_time(&to)?)?;}
        Cmd::Batch { seeds,options,scope } => batch(&seeds,&options,scope)?,
        #[cfg(feature="authoring")]
        Cmd::Exercise { options } => exercise::run(&options)?,
        #[cfg(feature="authoring")]
        Cmd::Probe { options } => exercise::probe(&options)?,
        #[cfg(feature="authoring")]
        Cmd::Ablate { seeds,options,only } => experiments::ablate(&seeds,&options,only.as_deref())?,
        #[cfg(feature="authoring")]
        Cmd::Sweep { seeds,options,range } => experiments::sweep(&seeds,&options,&range)?,
        Cmd::Compare { a,b } => compare(&a,&b)?,
        Cmd::TraitValue { batch,json } => trait_value(&batch,json)?,
        Cmd::Cast { batch } => cast(&batch)?,
        #[cfg(feature="authoring")]
        Cmd::Bench { players,content,day_cap,output } => bench(&players,&content,day_cap,&output)?,
        Cmd::Play { player,options,json } => play(&player,&options,json)?,
        Cmd::Game(options) => game::run(&options)?,
    }
    Ok(())
}

fn print_json(value:&impl Serialize)->Result<()> {println!("{}",serde_json::to_string_pretty(value)?);Ok(())}
fn biography_index(saved:&SavedRun,scores:&[i64])->BiographyIndex {BiographyIndex::with(&saved.world,&saved.content,scores,&saved.recognised.lines,&[])}
/// Every line a match gives: of each of its people, and of its world's history.
fn said(teller:&stories::Teller,matched:&a2_story::StoryMatch)->Vec<String> {
    teller.lines(std::slice::from_ref(matched)).into_iter().map(|line|format!("{}: {}",history::player_name(teller.world,teller.content,line.player),line.told.text))
        .chain(teller.program.history(matched.pattern).iter().map(|line|teller.say(matched,&line.pieces,&[]).text)).collect()
}
/// A match as a reader of the story log sees it: by its storylet's name.
fn observations(story:&a2_story::StoryPack,matches:&[a2_story::StoryMatch])->Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(&matches.iter().map(|matched|told_match(story,matched)).collect::<Vec<_>>())?)
}
fn told_match(story:&a2_story::StoryPack,matched:&a2_story::StoryMatch)->serde_json::Value {
    serde_json::json!({"storylet":story.definition.patterns[usize::from(matched.pattern)].name,"cast":matched.cast,"completed":matched.completed,"evidence":matched.evidence,"repeat":matched.repeat,"folds":matched.folds.iter().map(|fold|serde_json::json!({"stage":fold.stage,"events":fold.entries.len()})).collect::<Vec<_>>()})
}
fn story_bindings(saved:&SavedRun,bindings:&[String])->Result<BTreeMap<String,a2_story::Value>> {
    let person=saved.story_program.domain_id("person").ok_or("story program has no person domain")?;
    let mut values=BTreeMap::new();
    for binding in bindings {
        let (variable,player)=binding.split_once('=').ok_or_else(||format!("invalid story binding `{binding}`; expected VAR=PLAYER"))?;
        if variable.is_empty()||player.is_empty(){return Err(format!("invalid story binding `{binding}`; expected VAR=PLAYER").into());}
        let value=a2_story::Value::Entity(a2_story::EntityId {domain:person,id:resolve_player(saved,player)?.0});
        if values.insert(variable.to_owned(),value).is_some(){return Err(format!("story variable `{variable}` is bound more than once").into());}
    }
    Ok(values)
}
/// Times `days` days of simulation from a saved run's checkpoint at the end of `day`, under
/// this build, and prints the simulated days, the elapsed time and the final hash.
fn time_from(run:&std::path::Path,day:u32,days:u32,tuning:Option<&std::path::Path>)->Result<()> {
    if days==0 {return Err("DAYS must be positive".into());}
    let mut world=storage::restore_day_for_timing(run,day)?;
    if let Some(dir)=tuning {graft_tuning(&mut world,dir)?;}
    let until=day.checked_add(days).and_then(|end|end.checked_mul(a2_base::time::MINUTES_PER_DAY)).ok_or("the timed days exceed simulation time")?;
    let started=std::time::Instant::now();
    world.run_until(SimTime(until));
    let elapsed=started.elapsed();
    println!("days {day}..{} in {:.3} s; final hash {}",day+days,elapsed.as_secs_f64(),a2_sim::world::hex(&world.hash()));
    let mut fell:Vec<(u8,u32)>=world.content.bosses.iter().filter(|boss|!boss.field)
        .filter_map(|boss|world.bosses[boss.id.index()].fallen.map(|(at,_)|(world.content.runtime.floor_of(boss.location),at.day())))
        .filter(|(_,at)|*at>=day).collect();
    fell.sort_unstable();
    for (floor,at) in fell {println!("floor {floor} fell on day {at}");}
    Ok(())
}
#[cfg(feature="authoring")]
fn graft_tuning(world:&mut a2_sim::world::World,dir:&std::path::Path)->Result<()> {
    let pack=a2_cardinal::compile_with_overlays(dir,&[])?;
    let names=|curves:&[a2_content::CurveDef]|curves.iter().map(|curve|(curve.id,curve.name.clone())).collect::<Vec<_>>();
    if names(&pack.curves)!=names(&world.content.curves) {return Err(format!("{} names its curves otherwise than the saved run, so its tuning cannot be taken alone",dir.display()).into());}
    let content=std::sync::Arc::make_mut(&mut world.content);
    content.tuning=pack.tuning;content.curves=pack.curves;
    world.content_fp=world.content.fingerprint();
    Ok(())
}
#[cfg(not(feature="authoring"))]
fn graft_tuning(_:&mut a2_sim::world::World,_:&std::path::Path)->Result<()> {Err("--tuning needs a build with the authoring feature".into())}
fn parse_time(value:&str)->Result<SimTime> {
    if let Some(day)=value.strip_prefix('d') { let day:u32=day.parse()?;
        if day==0 {Ok(SimTime::ZERO)} else {Ok(SimTime(day.checked_mul(1440).and_then(|minute|minute.checked_sub(1080)).ok_or("day exceeds simulation time range")?))}
    } else {Ok(SimTime(value.parse()?))}
}
fn cap_time(days:u32)->Result<SimTime> {if days==0 {return Err("day cap must be positive".into());}Ok(SimTime(days.checked_mul(1440).ok_or("day cap exceeds time range")?))}
#[cfg(feature="authoring")]
fn compile(options:&RunOptions)->Result<Arc<Content>> {
    let mut content=a2_cardinal::compile_with_overlays(&options.content,&options.overlay)?;
    apply_run_overrides(&mut content,options)?;
    Ok(Arc::new(content))
}
#[cfg(feature="authoring")]
fn apply_run_overrides(content:&mut Content,options:&RunOptions)->Result<()> {
    if let Some(players)=options.players { if players==0 {return Err("players must be positive".into());}
        // A handle names only its owner, so the generated names are the rest, and only the people nobody wrote need one.
        content.population.count=players;let generated=content.names.len()-content.cast.len();
        if usize::from(players)-content.cast_present().count()>generated{return Err(format!("population {players} exceeds {generated} generated unique names").into());} }
    if let Some(highest_floor)=options.floors {
        if highest_floor==0 {return Err("floors must be positive".into());}
        if !content.floors.iter().any(|floor|floor.number==highest_floor) {return Err(format!("floor {highest_floor} is not built in the content pack").into());}
        // Runtime floor state and the run-ending boss both derive from this list.
        content.floors.retain(|floor|floor.number<=highest_floor);
    }
    // Run overrides change the floor index and boss ordering used by shared worlds.
    content.resolve_runtime()?;
    Ok(())
}
#[cfg(feature="authoring")]
fn compile_codex(options:&RunOptions,content:&Content)->Result<a2_content::codex::CodexPack> {
    Ok(a2_cardinal::codex::compile(&options.content,content)?)
}
#[cfg(feature="authoring")]
fn compile_telling(options:&RunOptions,content:&Content)->Result<Arc<a2_content::telling::TellingPack>> {
    Ok(Arc::new(a2_cardinal::telling::compile(&options.content,content)?))
}
#[cfg(feature="authoring")]
fn compile_story(options:&RunOptions,content:&Content)->Result<a2_story::StoryPack> {
    Ok(a2_cardinal::story::compile(&options.content,&options.overlay,content)?)
}
/// What fights are resolved under and told with.
struct BattleRules {pack:Arc<a2_battle::BattlePack>,text:a2_battle_text::NarrationPack}
/// The battle pack beside a world pack, refused unless it covers every monster and piece of gear in it.
#[cfg(feature="authoring")]
fn compile_battle(options:&RunOptions,content:&Content)->Result<BattleRules> {
    let pack=a2_cardinal::battle::compile_battle_for_world(&options.battle_content,content)?;
    a2_cardinal::battle::check_bridge(content,&pack)?;
    let text=a2_cardinal::battle::text::compile_text(&options.battle_text,&pack)?;
    Ok(BattleRules {pack:Arc::new(pack),text})
}
enum ContentInput<'a> {
    Release(&'a Path),
    #[cfg(feature="authoring")]
    Source(&'a RunOptions),
}
impl RunOptions {
    fn input(&self)->Result<ContentInput<'_>> {
        if let Some(path)=&self.release {return Ok(ContentInput::Release(path));}
        #[cfg(feature="authoring")]
        {Ok(ContentInput::Source(self))}
        #[cfg(not(feature="authoring"))]
        {Err("source input requires the authoring feature; supply --release <PATH>".into())}
    }
}
fn load_input(options:&RunOptions)->Result<a2_release::LoadedRelease> {
    let engine=a2_release::EngineDescriptor::current();
    let release=match options.input()? {
        ContentInput::Release(path)=>a2_release::load(path,&engine)?,
        #[cfg(feature="authoring")]
        ContentInput::Source(options)=>a2_cardinal::release::compile_release(a2_cardinal::release::BuildOptions {
            world:options.content.clone(),battle:options.battle_content.clone(),narration:options.battle_text.clone(),
            overlays:options.overlay.clone(),players:options.players,floors:options.floors,calibration:None,
        },&engine)?,
    };
    eprintln!("Release {}",release.id().hex());
    Ok(release)
}
/// Development experiments may construct a causal variant before freezing all six packs.
#[cfg(feature="authoring")]
fn release_for_content(options:&RunOptions,content:&Arc<Content>,battle:&BattleRules,story:&a2_story::StoryPack)->Result<a2_release::LoadedRelease> {
    let packs=a2_release::LoadedPacks::new(content.as_ref().clone(),battle.pack.as_ref().clone(),battle.text.clone(),story.clone(),compile_codex(options,content)?,compile_telling(options,content)?.as_ref().clone())?;
    let calibration=a2_release::EffectiveCalibration::new(&a2_base::calibration::CALIBRATION,&packs);
    let mut inputs=a2_cardinal::release::build_inputs(&a2_cardinal::release::BuildOptions {
        world:options.content.clone(),battle:options.battle_content.clone(),narration:options.battle_text.clone(),overlays:options.overlay.clone(),players:options.players,floors:options.floors,calibration:None,
    },&calibration)?;
    inputs.development_variant=options.development_variant.clone();
    Ok(a2_release::LoadedRelease::from_packs(packs,inputs,calibration,a2_release::EngineDescriptor::current())?)
}
fn run(options:&RunOptions)->Result<MeasuredRun> {
    run_with_progress(options,false)
}
fn run_with_progress(options:&RunOptions,progress:bool)->Result<MeasuredRun> {
    let mut load=std::time::Duration::ZERO;
    let release=timed(&mut load,||load_input(options))?;
    let mut run=run_with_release_progress(options,&release,progress)?;
    run.stages.load=load;
    Ok(run)
}
/// What a story pack recognises in a world as it stands, and how many microseconds finding it took.
fn recognise(story:&a2_story::StoryPack,world:&World)->Result<(stories::Recognised,u64)> {
    let program=story.program()?;
    #[allow(clippy::disallowed_types)]
    let start=Instant::now();
    let recognised=stories::Recognised::of(&program,world,&world.content)?;
    Ok((recognised,u64::try_from(start.elapsed().as_micros())?))
}
#[cfg(feature="authoring")]
fn run_with_content_progress(options:&RunOptions,content:&Arc<Content>,battle:&BattleRules,story:&a2_story::StoryPack,progress:bool)->Result<MeasuredRun> {
    let release=release_for_content(options,content,battle,story)?;
    run_with_release_progress(options,&release,progress)
}
fn run_with_release_progress(options:&RunOptions,release:&a2_release::LoadedRelease,progress:bool)->Result<MeasuredRun> {
    let packs=release.packs();let content=packs.content();let story=packs.story();
    let battle=packs.battle();
    let simulate=|| -> Result<(World,stories::Recognised,u64,u64,PeakState,Option<u64>,Stages)> {
    let mut stages=Stages::default();
    let setup_started=Instant::now();
    let mut world=World::new_shared(Arc::clone(content),Arc::clone(battle),options.seed).told_in(Arc::clone(packs.telling()));
    if options.barrier {world.enable_barrier()?;}
    match options.chronicle {
        a2_sim::world::ChronicleKeeping::Whole=>{}
        a2_sim::world::ChronicleKeeping::Seal {days}=>world.seal_chronicle_older_than(days)?,
    }
    let mut weekly=options.output.as_ref().map(|root|unmeasured(|| {storage::create_release(root,release,&world)?;weekly::Writer::resume(root,&world)})).transpose()?;
    let mut tuning=if world.barrier_enabled() {None}else {options.output.as_ref().map(|root|unmeasured(|| tuning::Writer::begin(root,&mut world))).transpose()?};
    let digests=storage::HistoryDigests::default();let mut checkpoints=storage::CheckpointWriter::sharing(&digests);
    let mut floors_written:Vec<storage::FloorMeta>=Vec::new();
    unmeasured(a2_sim::agent::forget_last_routes);
    stages.setup=setup_started.elapsed();
    let mut elapsed=std::time::Duration::ZERO; let _=cap_time(options.day_cap)?;let mut peak=PeakState::default();peak.sample(&world);let mut day100=None;
    for day in 1..=options.day_cap {
        #[allow(clippy::disallowed_types)]
        let before:u64=world.players.iter().map(|player|u64::from(player.cognition.decisions)).sum();
        let until=SimTime(day.checked_mul(1440).expect("validated cap"));let mut duration=std::time::Duration::ZERO;
        loop {
            let start=Instant::now();let fell=world.run_until_floor_falls(until);duration+=start.elapsed();
            if !fell {break;}
            // A floor's world is stored as its boss falls, so the save need not replay to it.
            if let Some(root)=&options.output {timed(&mut stages.snapshot_submit,||unmeasured(|| -> Result<()> {
                let now=world.time;
                let fallen:Vec<_>=floors::clears(&world,content).into_iter().filter(|clear|clear.time==now&&floors_written.iter().all(|written:&storage::FloorMeta|written.floor!=clear.floor)).collect();
                for clear in fallen {
                    floors_written.push(storage::write_floor(root,&clear,&mut world,&digests)?);
                }
                Ok(())
            }))?;}
        }
        elapsed+=duration;
        if day==100 {let decisions=world.players.iter().map(|player|u64::from(player.cognition.decisions)).sum::<u64>()-before;if decisions>0 {day100=Some(u64::try_from(duration.as_nanos()/u128::from(decisions))?);}}
        // Saved runs validate before reporting a completed day or publishing a checkpoint.
        // A due checkpoint validates the same state itself.
        if !(options.output.is_some()&&storage::daily_snapshot_due(day,&world)) {timed(&mut stages.validation,||unmeasured(||world.validate_invariants().map_err(|error|InvalidState(format!("day {day}: {error}")))))?;}
        peak.sample(&world);
        if storage::daily_snapshot_due(day,&world) {if let Some(root)=&options.output {timed(&mut stages.snapshot_submit,||unmeasured(|| checkpoints.submit(&root.join(format!("snapshots/d{day:03}.bin")),&mut world).map_err(|error|format!("day {day}: {error}"))))?;}}
        if let Some(weekly)=&mut weekly {timed(&mut stages.weekly,||unmeasured(|| weekly.sample_if_due(&world)))?;}
        if let Some(tuning)=&mut tuning {timed(&mut stages.tuning,||unmeasured(|| tuning.sample(&mut world)))?;}
        if progress {unmeasured(|| eprintln!("Day {day}/{}{}",options.day_cap,if world.ended.is_some() {" — simulation ended"} else {" complete"}));}
        if world.ended.is_some() {break;}
    }
    timed(&mut stages.snapshot_submit,||unmeasured(|| checkpoints.finish()))?;
    world.finish_stalled();peak.sample(&world);
    let final_hash=tuning.map(|tuning|timed(&mut stages.tuning,||unmeasured(|| tuning.finish(&mut world)))).transpose()?;
    stages.simulation=elapsed;
    let elapsed=u64::try_from(elapsed.as_micros())?;
    // Reading the finished chronicle for stories is no part of the simulation's time. It, the floors' stored worlds
    // and the run's histories each read the finished world and nothing else, so a saved run does them together;
    // `recognise` then counts only the time spent waiting for the stories after the rest was done.
    let whole=matches!(options.chronicle,a2_sim::world::ChronicleKeeping::Whole);
    let (recognised,recognition)=match &options.output {
        None if !whole=>(stories::Recognised::default(),0),
        None=>timed(&mut stages.recognise,||unmeasured(|| recognise(story,&world)))?,
        Some(root)=>{
            let mut waited=std::time::Duration::ZERO;
            let result=timed(&mut stages.save_final,||unmeasured(|| -> Result<_> {
                let (recognition,prepared)=std::thread::scope(|scope| {
                    let recognition=whole.then(||scope.spawn(|| recognise(story,&world).map_err(|error|error.to_string())));
                    let prepared=prepare_final(root,&world,&digests,&floors_written);
                    let started=Instant::now();let recognition=recognition.map(|recognition|recognition.join().expect("story recognition panicked")).transpose();
                    waited=started.elapsed();(recognition,prepared)
                });
                let recognised=recognition?;
                let saved_hash=match final_hash {
                    Some(hash)=>hash,
                    None if world.barrier_enabled()=>world.hash(),
                    None=>return Err("saved serial run did not close its tuning evidence".into()),
                };
                save_final_prepared(root,content,story,recognised.as_ref().map(|(recognised,_)|recognised),options.profile.as_deref(),options.day_cap,elapsed,peak.bytes,weekly.as_mut().expect("saved runs collect weekly state"),&mut world,prepared?,saved_hash,&mut checkpoints)?;
                Ok(recognised.unwrap_or_default())
            }));
            stages.recognise=waited;stages.save_final=stages.save_final.saturating_sub(waited);
            result?
        }
    };
    // Persistence allocations stay outside the runtime audit when their owner is released too.
    unmeasured(||drop(weekly));
    Ok((world,recognised,elapsed,recognition,peak,day100,stages))
    };
    // What a run allocates must not depend on the run before it, nor on whether it is being saved.
    a2_sim::agent::forget_last_routes();
    #[cfg(feature="allocation-audit")]
    let (result,allocations)=a2_allocation_audit::measure_run(simulate);
    #[cfg(not(feature="allocation-audit"))]
    let result=simulate();
    let (world,recognised,elapsed_micros,recognition_micros,peak_state,day100_ns_per_decision,stages)=result?;
    if world.barrier_enabled() {
        let report=world.barrier_report();
        eprintln!("Barrier: {} minutes, {} units, {} merged, {} fell back, fields {:?}; {} claims, {} refused; {} deliveries, {} refused",report.minutes,report.units,report.merged,report.fell_back,report.fallback_fields,report.claims,report.claim_refusals,report.deliveries,report.delivery_refusals);
    }
    Ok(MeasuredRun {world,recognised,elapsed_micros,recognition_micros,peak_state,day100_ns_per_decision,stages,#[cfg(feature="allocation-audit")] allocations})
}
/// The most state a player may account for at a run's sampled peak, chronicle apart.
/// A world keeps every commitment, message and story match of its run, so the bound
/// grows with a run's length; this leaves a floor-1 world of a hundred days inside it.
const MEMORY_GATE_BYTES_PER_PLAYER:u64=393_216;
fn state_bytes(world:&World)->u64 {a2_sim::memory::state_allocation_bound(world)}

fn run_metrics(run:&MeasuredRun)->Result<Metrics> {
    let mut measured=metrics::measure_recognised(&run.world,&run.world.content,&run.recognised);
    let elapsed=i64::try_from(run.elapsed_micros)?;
    measured.values.insert("elapsed_micros".into(),elapsed);
    measured.values.insert("story.recognition_micros".into(),i64::try_from(run.recognition_micros)?);
    if let Some(cost)=run.day100_ns_per_decision {measured.values.insert("day100_ns_per_decision".into(),i64::try_from(cost)?);}
    let decisions=measured.values["decision_count"];
    // Full-population decision totals and native elapsed time may need wide unit
    // conversion products even when their final rates fit the report contract.
    if elapsed>0 {measured.values.insert("decisions_per_second".into(),try_mul_div_wide(decisions,1_000_000,elapsed)?);}
    if decisions>0 {measured.values.insert("ns_per_decision".into(),try_mul_div_wide(elapsed,1000,decisions)?);}
    measured.values.insert("peak_allocation_bound_bytes".into(),i64::try_from(run.peak_state.bytes)?);
    for (name,value) in [("minute",u64::from(run.peak_state.at.0)),("propagation_bytes",run.peak_state.propagation_bytes),("observer_bytes",run.peak_state.observer_bytes),("other_bytes",run.peak_state.bytes-run.peak_state.propagation_bytes-run.peak_state.observer_bytes)] {
        measured.values.insert(format!("peak_allocation_bound.{name}"),i64::try_from(value)?);
    }
    #[cfg(feature="memory-audit")]
    for (name,value) in [("players_bytes",run.peak_state.players_bytes),("content_bytes",run.peak_state.content_bytes),("commitments_bytes",run.peak_state.commitments_bytes),("commitment_storage_bytes",run.peak_state.commitment_storage_bytes),("commitment_details_bytes",run.peak_state.commitment_details_bytes),("fights_bytes",run.peak_state.fights_bytes),("unclassified_bytes",run.peak_state.unclassified_bytes)] {
        measured.values.insert(format!("peak_allocation_bound.{name}"),i64::try_from(value)?);
    }
    #[cfg(feature="allocation-audit")]
    allocation_metrics(&mut measured,&run.allocations)?;
    Ok(measured)
}

#[cfg(feature="allocation-audit")]
fn allocation_metrics(metrics:&mut Metrics,counts:&a2_allocation_audit::RunCounts)->Result<()> {
    fn counters(metrics:&mut Metrics,prefix:&str,counts:a2_allocation_audit::Counters)->Result<()> {
        for (name,value) in [("allocations",counts.allocations),("reallocations",counts.reallocations),("requests",counts.allocation_requests()),("deallocations",counts.deallocations),("bytes",counts.requested_bytes)] {
            metrics.values.insert(format!("{prefix}.{name}"),i64::try_from(value)?);
        }
        Ok(())
    }
    fn ratio(metrics:&mut Metrics,name:String,numerator:u64,denominator:u64)->Result<()> {
        if denominator>0 {metrics.values.insert(name,a2_base::fixed::mul_div(i64::try_from(numerator)?,1,i64::try_from(denominator)?));}
        else {metrics.unavailable.push(name);}
        Ok(())
    }
    counters(metrics,"allocation.total",counts.total)?;
    metrics.values.insert("allocation_audit_enabled".into(),1);
    let decisions=u64::try_from(metrics.values["decision_count"])?;
    ratio(metrics,"allocations_per_decision".into(),counts.total.allocation_requests(),decisions)?;
    ratio(metrics,"direct_allocations_per_decision".into(),counts.decisions.gross.allocation_requests(),counts.decisions.invocations)?;
    ratio(metrics,"ns_per_direct_decision".into(),counts.decisions.elapsed_nanos,counts.decisions.invocations)?;
    ratio(metrics,"allocations_per_fight".into(),counts.fights.gross.allocation_requests(),counts.fights.invocations)?;
    ratio(metrics,"ns_per_fight".into(),counts.fights.elapsed_nanos,counts.fights.invocations)?;
    for (name,phase) in [("view",counts.views),("review",counts.reviews),("offers",counts.offers),("decision",counts.decisions),("fight",counts.fights)] {
        let prefix=format!("allocation.{name}");
        metrics.values.insert(format!("{prefix}.invocations"),i64::try_from(phase.invocations)?);
        counters(metrics,&format!("{prefix}.gross"),phase.gross)?;
        counters(metrics,&format!("{prefix}.exclusive"),phase.exclusive)?;
        metrics.values.insert(format!("{prefix}.elapsed_nanos"),i64::try_from(phase.elapsed_nanos)?);
        metrics.values.insert(format!("{prefix}.exclusive_nanos"),i64::try_from(phase.exclusive_nanos)?);
        ratio(metrics,format!("{prefix}.gross.requests_per_invocation"),phase.gross.allocation_requests(),phase.invocations)?;
        ratio(metrics,format!("{prefix}.exclusive.requests_per_invocation"),phase.exclusive.allocation_requests(),phase.invocations)?;
        ratio(metrics,format!("{prefix}.gross.ns_per_invocation"),phase.elapsed_nanos,phase.invocations)?;
        ratio(metrics,format!("{prefix}.exclusive.ns_per_invocation"),phase.exclusive_nanos,phase.invocations)?;
    }
    Ok(())
}
#[cfg(feature="allocation-audit")]
fn barrier_plan(options:&RunOptions,workers:&str)->Result<()> {
    let counts=workers.split(',').map(|count|match count.trim().parse::<usize>() {
        Ok(0)|Err(_)=>Err(format!("--workers takes a comma list of worker counts of at least 1, not `{workers}`")),
        Ok(count)=>Ok(count),
    }).collect::<std::result::Result<Vec<_>,_>>()?;
    let from_minute=a2_base::time::MINUTES_PER_DAY;
    let (measured,plan)=a2_allocation_audit::barrier::plan_barrier(&counts,from_minute,||run(options));
    let measured=measured?;
    let seconds=|nanos:u64|nanos as f64/1e9;
    let share=|part:u64|part as f64*100.0/plan.window_nanos.max(1) as f64;
    let outside:u64=plan.outside_nanos.iter().map(|(_,nanos)|nanos).sum();
    let remainder=plan.serial_remainder_nanos();
    println!("Barrier plan: seed {}, {} people, {} minutes counted from minute {from_minute}",options.seed,measured.world.players.len(),plan.minutes);
    println!("Simulation window {:.1} s; company work {:.1} s ({:.1}%); serial remainder {:.1} s ({:.1}%)",seconds(plan.window_nanos),seconds(plan.company_nanos),share(plan.company_nanos),seconds(remainder),share(remainder));
    let mut kinds=plan.outside_nanos.clone();kinds.sort_by_key(|(_,nanos)|std::cmp::Reverse(*nanos));
    for (kind,nanos) in kinds {println!("  {:<36} {:>8.1} s ({:.1}%)",kind.name(),seconds(nanos),share(nanos));}
    println!("  {:<36} {:>8.1} s ({:.1}%)","scheduler and between units",seconds(remainder.saturating_sub(outside)),share(remainder.saturating_sub(outside)));
    println!("Largest single company-minute {:.1} ms",plan.largest_company_minute_nanos as f64/1e6);
    println!("{:>7}  {:>18}  {:>13}  {:>17}","workers","slowest-worker sum","barrier ratio","predicted speedup");
    for bound in &plan.bounds {
        let mean=plan.company_nanos as f64/bound.workers as f64;
        println!("{:>7}  {:>16.1} s  {:>13.3}  {:>16.2}x",bound.workers,seconds(bound.slowest_nanos),bound.slowest_nanos as f64/mean.max(1.0),plan.predicted_speedup(bound));
    }
    let mut effects=plan.effects.clone();effects.sort_by_key(|effect|std::cmp::Reverse(effect.total));
    let (crossing,total)=effects.iter().fold((0u64,0u64),|(crossing,total),effect|(crossing+effect.crossing,total+effect.total));
    println!("Events recorded inside a company that name someone outside it: {crossing} of {total} ({:.1}%)",crossing as f64*100.0/total.max(1) as f64);
    for effect in effects.iter().take(20) {
        println!("  {:<36} {:>9} of {:>9} ({:.1}%)",measured.world.content.chronicle_kinds[usize::from(effect.kind)].name,effect.crossing,effect.total,effect.crossing as f64*100.0/effect.total.max(1) as f64);
    }
    let mut touches=plan.touches.clone();touches.sort_by_key(|touch|std::cmp::Reverse(touch.count));
    let reached:u64=touches.iter().map(|touch|touch.count).sum();
    println!("Reaches from inside a company to people outside it, by place in the source: {reached} in {} places",touches.len());
    for touch in touches.iter().filter(|touch|touch.touch!=a2_allocation_audit::barrier::Touch::Write).take(60) {println!("  {:>11} {:<5?} {}:{}:{}",touch.count,touch.touch,touch.file,touch.line,touch.column);}
    println!("Every place that writes to someone outside the acting company:");
    for touch in touches.iter().filter(|touch|touch.touch==a2_allocation_audit::barrier::Touch::Write) {println!("  {:>11} {}:{}:{}",touch.count,touch.file,touch.line,touch.column);}
    Ok(())
}
#[cfg(feature="allocation-audit")]
fn barrier_census(options:&RunOptions)->Result<()> {
    let (measured,census)=a2_sim::barrier::take_census(||run(options));
    let measured=measured?;
    println!("Barrier census: seed {}, {} people, {} company units compared",options.seed,measured.world.players.len(),census.units);
    println!("Units that changed someone outside their company: {} ({} people changed in all)",census.units_writing_outsiders,census.outsiders_written);
    println!("Units after which a member acts in another company: {}",census.units_changing_company);
    let mut fields:Vec<_>=census.fields.into_iter().collect();fields.sort_by_key(|(_,units)|std::cmp::Reverse(*units));
    for (field,units) in fields {println!("  {field:<28} {units:>9} ({:.1}%)",units as f64*100.0/census.units.max(1) as f64);}
    println!("What changed of the people outside the acting company, by person changed:");
    let mut fields:Vec<_>=census.outsider_fields.into_iter().collect();fields.sort_by_key(|(_,people)|std::cmp::Reverse(*people));
    for (field,people) in fields {println!("  {field:<28} {people:>9}");}
    let rehearsal=&census.rehearsal;let each=|nanos:u64|nanos as f64/rehearsal.units.max(1) as f64/1000.0;
    println!("Company units rehearsed on a company's copy: {}, copy {:.2} µs, run on the copy {:.2} µs, run on the world {:.2} µs each",rehearsal.units,each(rehearsal.copy_nanos),each(rehearsal.copied_run_nanos),each(rehearsal.run_nanos));
    for (field,units) in &rehearsal.differed {println!("  the copy ended otherwise in {field:<28} {units:>9}");}
    let mut clones:Vec<_>=rehearsal.clone_nanos.iter().collect();clones.sort_by_key(|(_,nanos)|std::cmp::Reverse(**nanos));
    for (field,nanos) in clones.into_iter().take(40) {println!("  cloning {field:<28} {:>9.2} µs",each(*nanos));}
    Ok(())
}
#[cfg(feature="presentation")]
fn write_history(saved:&SavedRun,path:&Path)->Result<()> {
    fs::write(path,a2_worldlab::report::render(saved)).map_err(Into::into)
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
enum WorldPage {
    #[cfg(feature="presentation")]
    Render,
    Skip,
}
impl Default for WorldPage {
    fn default()->Self {
        #[cfg(feature="presentation")]
        { Self::Render }
        #[cfg(not(feature="presentation"))]
        { Self::Skip }
    }
}

fn run_world_with_progress(options:&RunOptions,progress:bool,page:WorldPage)->Result<PathBuf> {
    let root=options.output.as_ref().ok_or("world requires -o RUN_DIR to preserve the run behind its history")?;
    #[allow(clippy::disallowed_types)]
    let started=Instant::now();
    let measured=run_with_progress(options,progress)?;
    #[cfg(feature="allocation-audit")]
    let (allocations,simulation_micros)=(measured.allocations,measured.elapsed_micros);
    let stages=measured.stages;
    drop(measured);
    let (path,stages)=match page {
        WorldPage::Skip=>(root.clone(),stages),
        #[cfg(feature="presentation")]
        WorldPage::Render=>{
            let path=root.join("history.html");
            let mut stages=stages;
            timed(&mut stages.history_render,||->Result<()> {
                let saved=storage::load(root)?;
                write_history(&saved,&path)?;
                storage::keep_stories(&saved,||observations(&saved.story,&saved.recognised.matches))
            })?;
            (path,stages)
        }
    };
    #[cfg(feature="allocation-audit")]
    phase_profile(root,&allocations,simulation_micros,&stages,started.elapsed())?;
    #[cfg(not(feature="allocation-audit"))]
    let _=(started,stages);
    Ok(path)
}
/// Writes where the simulation's time went, from the audit's phase clocks, to the run's
/// `profile-phases.txt`. The
/// clocks carry the instrumentation's own cost, so the shares rank phases; the milliseconds
/// are not the release speed.
#[cfg(feature="allocation-audit")]
fn phase_profile(root:&Path,counts:&a2_allocation_audit::RunCounts,simulation_micros:u64,stages:&Stages,wall:std::time::Duration)->Result<()> {
    use std::fmt::Write as _;
    let phases=[("view",counts.views),("review",counts.reviews),("offers",counts.offers),("decision",counts.decisions),("fight",counts.fights),("apply",counts.applies),("event",counts.events),("day start",counts.day_starts)];
    let simulation=u128::from(simulation_micros)*1_000;
    let in_phases:u128=phases.iter().map(|(_,phase)|u128::from(phase.exclusive_nanos)).sum();
    // Phase clocks only run inside the simulation's timed span, so more phase time than that means a clock leaked.
    let other=simulation.checked_sub(in_phases).ok_or("phase clocks exceed the simulation's elapsed time")?;
    let mut report=String::new();
    writeln!(report,"Simulation {} ms; exclusive phase time, shares of the simulation",millis(simulation))?;
    writeln!(report,"{:<10}{:>12}{:>12}{:>9}{:>12}","phase","calls","ms","share","allocs/call")?;
    for (name,phase) in phases {
        let nanos=u128::from(phase.exclusive_nanos);
        writeln!(report,"{:<10}{:>12}{:>12}{:>9}{:>12}",name,phase.invocations,millis(nanos),share(nanos,simulation),per_call(phase.exclusive.allocation_requests(),phase.invocations))?;
    }
    writeln!(report,"{:<10}{:>12}{:>12}{:>9}{:>12}","other","-",millis(other),share(other,simulation),"-")?;
    writeln!(report,"Measured run: {} allocation requests, {} requested bytes (world setup and state accounting included)",counts.total.allocation_requests(),counts.total.requested_bytes)?;
    // Wall-clock stages of the whole command, measured by the tool around existing steps. They
    // include the instrumentation's cost where the audit is counting, and `unaccounted` is whatever
    // no stage covers (final checkpoint drain excepted, which counts as snapshot submit).
    let wall=wall.as_nanos();
    let rows=[("content/release load",stages.load),("world and writer setup",stages.setup),("simulation",stages.simulation),("per-day validation",stages.validation),("snapshot submit",stages.snapshot_submit),("weekly sampling",stages.weekly),("tuning sampling",stages.tuning),("recognise",stages.recognise),("save_final",stages.save_final),("history load and render",stages.history_render)];
    let covered:u128=rows.iter().map(|(_,span)|span.as_nanos()).sum();
    let unaccounted=wall.checked_sub(covered).ok_or("stage clocks exceed the command's wall time")?;
    writeln!(report)?;
    writeln!(report,"Wall time {} ms; stages of the command, shares of the wall time",millis(wall))?;
    writeln!(report,"{:<26}{:>12}{:>9}","stage","ms","share")?;
    for (name,span) in rows {writeln!(report,"{:<26}{:>12}{:>9}",name,millis(span.as_nanos()),share(span.as_nanos(),wall))?;}
    writeln!(report,"{:<26}{:>12}{:>9}","unaccounted",millis(unaccounted),share(unaccounted,wall))?;
    fs::write(root.join("profile-phases.txt"),report)?;
    Ok(())
}
#[cfg(feature="allocation-audit")]
fn millis(nanos:u128)->String {format!("{}.{}",nanos/1_000_000,nanos/100_000%10)}
#[cfg(feature="allocation-audit")]
fn share(part:u128,whole:u128)->String {if whole==0 {"-".into()} else {let tenths=part*1_000/whole;format!("{}.{}%",tenths/10,tenths%10)}}
#[cfg(feature="allocation-audit")]
fn per_call(requests:u64,calls:u64)->String {if calls==0 {"-".into()} else {(requests/calls).to_string()}}
#[cfg(feature="memory-audit")]
fn audit_memory(path:&Path)->Result<()> {
    match fs::remove_file(path.join("memory-audit.json")) {
        Ok(())=>{},
        Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{},
        Err(error)=>return Err(error.into()),
    }
    let saved=storage::load(path)?;
    let (replayed,audit)=audit_saved_memory(&saved)?;
    if replayed.hash()!=saved.world.hash(){return Err("memory audit replay differs from saved final hash".into());}
    if audit.checkpoints==0{return Err("memory audit captured no states".into());}
    let sampled=fs::read_to_string(path.join("peak-state-bytes.txt"))?.trim().parse::<u64>()?;
    if audit.peak_bytes<sampled {return Err(format!("memory audit peak {} is below saved sampled bound {sampled}",audit.peak_bytes).into());}
    let below=audit.peak_bytes<MEMORY_GATE_BYTES_PER_PLAYER*u64::from(saved.meta.players);
    let report=serde_json::json!({"seed":saved.meta.seed,"code":saved.meta.code,"auditor_code":storage::code_identity()?,"content_fingerprint":saved.meta.content_fingerprint,"final_hash":saved.meta.final_hash,"players":saved.meta.players,"peak_bytes":audit.peak_bytes,"checkpoints":audit.checkpoints,"observed_below_gate_per_player":below,"peak_acceptance":"measured","measurement":"instrumented maximum observed conservative owned-state allocation bound, including validation decoded-page cache peaks and tuning observer finalization; excludes chronicle backing, allocator overhead, fragmentation and temporary allocations","speed_acceptance":"not-measured"});
    fs::write(path.join("memory-audit-diagnostic.json"),serde_json::to_vec_pretty(&report)?)?;
    print_json(&report)?;
    if !below {return Err(format!("memory audit peak {} exceeds {} bytes per player",audit.peak_bytes,MEMORY_GATE_BYTES_PER_PLAYER).into());}
    fs::write(path.join("memory-audit.json"),serde_json::to_vec_pretty(&report)?)?;
    Ok(())
}
#[cfg(feature="memory-audit")]
fn audit_saved_memory(saved:&SavedRun)->Result<(World,a2_sim::memory::MemoryAudit)> {
    storage::require_execution(saved)?;
    if saved.world.barrier_enabled() {return Err("tuning-based memory audit supports serial runs only; measure barrier memory on the original run".into());}
    let release=a2_release::load(&saved.root.join("release"),&a2_release::EngineDescriptor::current())?;
    let initial=World::restore(&saved.content,&saved.battle,&fs::read(saved.root.join("snapshots/d000.bin"))?).map_err(|error|error.to_string())?;
    let (result,audit)=a2_sim::memory::audit(||replay_for_memory_audit(saved,&release,&initial));
    Ok((result?,audit))
}
#[cfg(feature="memory-audit")]
fn replay_for_memory_audit(saved:&SavedRun,release:&a2_release::LoadedRelease,initial:&World)->Result<World> {
    let packs=release.packs();
    let mut world=World::new_shared(Arc::clone(packs.content()),Arc::clone(packs.battle()),saved.meta.seed).told_in(Arc::clone(packs.telling()));
    for player in &initial.players {if let a2_sim::state::Controller::External(slot)=player.controller {world.setup_external(player.id,slot).map_err(|error|error.to_string())?;}}
    world.validate_invariants()?;
    a2_sim::memory::capture(&world);
    if world.hash()!=initial.hash() {return Err("initial snapshot differs from fresh seeded world".into());}
    let mut progression=progression_health::Recorder::new(&world);
    world.enable_tuning_trace()?;
    let mut checkpoints=storage::CheckpointWriter::default();
    a2_sim::memory::capture(&world);
    let mut next_input=world.input_log.len();
    let horizon=saved.world.time.0;
    while world.time.0<horizon&&world.ended.is_none() {
        let day=world.time.0/a2_base::time::MINUTES_PER_DAY+1;
        let boundary=day.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("saved day exceeds simulation time range")?.min(horizon);
        while let Some(input)=saved.inputs.get(next_input).filter(|input|input.time.0<=boundary) {
            world.run_until(SimTime(boundary));
            let pending=world.pending_decision().ok_or_else(||format!("input {next_input} has no pending decision"))?;
            if world.time!=input.time||pending.player!=input.player||pending.seq!=input.seq||pending.attempt!=input.attempt {
                return Err(format!("input {next_input} does not match pending time, player, sequence and attempt").into());
            }
            let _=world.submit_external(input.player,input.turn.clone());
            next_input+=1;
        }
        world.run_until(SimTime(boundary));
        if storage::daily_snapshot_due(day,&world) {checkpoints.prepare_for_memory_audit(&mut world)?;} else {world.validate_invariants()?;}
        a2_sim::memory::capture(&world);
        let events=world.take_tuning_trace();
        progression.consume_events(&events);progression.sample(&world);
    }
    if world.ended.is_none()&&world.time.0<horizon {world.run_until(saved.world.time);}
    if saved.world.ended==Some(a2_sim::state::EndReason::Stalled) {world.finish_stalled();}
    a2_sim::memory::capture(&world);
    let events=world.finish_tuning_trace();
    progression.consume_events(&events);progression.sample(&world);
    checkpoints.prepare_for_memory_audit(&mut world)?;
    if world.hash()!=saved.world.hash() {return Err("memory audit replay differs from saved final hash".into());}
    Ok(world)
}
/// Stores the world at each completed floor's fall and lists the floors for the run's
/// metadata. The state kept is the end of the minute the boss fell in, not the end of that
/// day: it is reached by replaying from the last day boundary stored before it (or the
/// run's first state, when days were not stored) with the turns logged up to that minute,
/// so it is exactly what the run passed through. A floor already stored is read back.
fn store_floors(root:&Path,world:&World,digests:&storage::HistoryDigests,written:&[storage::FloorMeta])->Result<Vec<storage::FloorMeta>> {
    let content=&world.content;let mut clears=Vec::new();
    for clear in floors::clears(world,content) {
        // Until the run moves past that minute or ends in it, an external player may still act in it.
        if world.time==clear.time&&world.ended.is_none() {break;}
        clears.push(clear);
    }
    // Floors are independent worlds, each carrying a chronicle prefix, so only a few are replayed at once.
    const REPLAYED_AT_ONCE:usize=4;
    storage::map_worlds(&clears,REPLAYED_AT_ONCE,|clear|{
        if let Some(written)=written.iter().find(|written|written.floor==clear.floor) {return Ok(written.clone());}
        let path=storage::floor_path(root,clear.floor);
        let restore=|path:&Path|->Result<World> {storage::restore_snapshot_sharing(content,&world.battle,path,&world.chronicle,&world.propagation,digests).map(|restored|restored.told_in(world.telling.clone()))};
        if path.exists() {return storage::stored_floor_meta(root,clear,world);}
        let mut at=restore(&storage::preceding_day_path(root,clear.time)?)?;
        if at.time>clear.time {return Err(format!("no stored state precedes the fall of floor {}'s boss at minute {}",clear.floor,clear.time.0).into());}
        feed_inputs(&mut at,&world.input_log,clear.time)?;at.run_until(clear.time);
        if at.time!=clear.time||floors::clears(&at,content).last()!=Some(clear) {
            return Err(format!("replaying to minute {} does not arrive at the fall of floor {}'s boss",clear.time.0,clear.floor).into());
        }
        // The floor's checkpoint digests its histories from the run's, so the replay's must be the run's own.
        if !world.chronicle.prefix_eq(&at.chronicle,at.chronicle.len())||!world.propagation.prefix_eq(&at.propagation,at.propagation.len()) {
            return Err(format!("replaying to the fall of floor {}'s boss does not reproduce the run's histories",clear.floor).into());
        }
        storage::write_floor(root,clear,&mut at,digests)
    }).into_iter().collect()
}
/// What a saved run's finished world gives up to read alone: the floors it stores. The
/// histories are written by the same step.
struct PreparedFinal {floors:Vec<storage::FloorMeta>}
/// Writes the histories and the floors' stored worlds, which read the finished world and
/// change nothing in it, so they may run beside other readers of it.
fn prepare_final(root:&Path,world:&World,digests:&storage::HistoryDigests,written:&[storage::FloorMeta])->Result<PreparedFinal> {
    std::thread::scope(|scope| {
        let histories=scope.spawn(move || storage::write_histories(root,world).map_err(|error|error.to_string()));
        let floors=store_floors(root,world,digests,written);
        histories.join().expect("history writer panicked")?;
        Ok(PreparedFinal {floors:floors?})
    })
}
fn save_final(root:&Path,content:&Content,story:&a2_story::StoryPack,recognised:Option<&stories::Recognised>,profile:Option<&str>,day_cap:u32,elapsed:u64,peak:u64,weekly:&mut weekly::Writer,world:&mut World)->Result<()> {
    // Hashing a long run's final world is costly: it is hashed once, for the weekly series and the metadata.
    let final_hash=world.hash();
    let digests=storage::HistoryDigests::default();
    let prepared=prepare_final(root,world,&digests,&[])?;
    save_final_prepared(root,content,story,recognised,profile,day_cap,elapsed,peak,weekly,world,prepared,final_hash,&mut storage::CheckpointWriter::default())
}
/// Completes a saved run after `prepare_final`. `checkpoints` is the writer that followed the run's daily checkpoints.
fn save_final_prepared(root:&Path,content:&Content,story:&a2_story::StoryPack,recognised:Option<&stories::Recognised>,profile:Option<&str>,day_cap:u32,elapsed:u64,peak:u64,weekly:&mut weekly::Writer,world:&mut World,prepared:PreparedFinal,final_hash:[u8;32],checkpoints:&mut storage::CheckpointWriter)->Result<()> {
    weekly.checkpoint(world,&final_hash)?;
    let meta=RunMeta {run_mode:world.run_mode(),format:storage::RUN_FORMAT,seed:world.seed,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:storage::code_identity()?,players:world.players.len() as u32,day_cap,profile:profile.map(str::to_owned),
        end_reason:world.ended.as_ref().map_or_else(||if world.pending_decision().is_some(){"external-pending".into()}else{"running".into()},|reason|format!("{reason:?}")),final_hash:a2_sim::world::hex(&final_hash),elapsed_micros:elapsed,floors:prepared.floors};
    storage::write_binary(&root.join("fights.bin"),&world.fights)?;

    if let Some(recognised)=recognised {storage::write_stories(root,&meta.final_hash,&recognised.matches,&observations(story,&recognised.matches)?)?;}
    fs::write(root.join("peak-state-bytes.txt"),peak.to_string())?;
    storage::finish_after_histories(root,&meta,world,checkpoints)
}
/// Replay regenerates what a run did not store, so it is evidence only when this
/// executable behaves as the one that recorded the run. No build identity can show that
/// across tools, profiles or unrelated source edits; reproducing recorded state does. The
/// span from the snapshot before `from` to the first recorded state at or after `until`
/// is replayed and must arrive at the stored hash.
fn require_reproduction(saved:&SavedRun,from:SimTime,until:SimTime)->Result<()> {
    let following=storage::following_snapshot(saved,until)?;
    let expected=following.as_ref().unwrap_or(&saved.world);
    let replayed=replay(saved,Some(from),expected.time)?;
    if replayed.hash()!=expected.hash() {return Err(format!("this executable does not reproduce the recorded run between minute {} and minute {}: replay arrives at {}, the run stored {}. Replay and deep traces need a build that behaves as the one that recorded the run",from.0,expected.time.0,a2_sim::world::hex(&replayed.hash()),a2_sim::world::hex(&expected.hash())).into());}
    Ok(())
}
fn replay(saved:&SavedRun,nearest:Option<SimTime>,until:SimTime)->Result<World> {
    storage::require_execution(saved)?;
    let mut world=if let Some(time)=nearest {storage::nearest_snapshot(saved,time)?}else{
        let initial=World::restore(&saved.content,&saved.battle,&fs::read(saved.root.join("snapshots/d000.bin"))?).map_err(|e|e.to_string())?;
        let mut fresh=World::new(&saved.content,&saved.battle,saved.meta.seed).told_in(saved.world.telling.clone());
        if initial.barrier_enabled() {fresh.enable_barrier_with(initial.barrier_workers())?;}
        for player in &initial.players {if let a2_sim::state::Controller::External(slot)=player.controller {fresh.setup_external(player.id,slot).map_err(|e|e.to_string())?;}}
        if fresh.hash()!=initial.hash() {return Err("initial snapshot differs from fresh seeded world".into());}fresh
    };
    #[cfg(feature="memory-audit")]
    a2_sim::memory::capture(&world);
    feed_inputs(&mut world,&saved.inputs,until)?;
    if world.hash()!=saved.world.hash() || until!=saved.world.time {advance_replay_boundary(&mut world,saved,until,nearest.is_none());}
    if until==saved.world.time && saved.world.ended==Some(a2_sim::state::EndReason::Stalled) {world.finish_stalled();}
    Ok(world)
}
/// Gives each logged external turn made by `until`, and not yet in `world`'s own log, to
/// the decision it was made for. The world is left waiting on the first decision the log
/// does not answer, or wherever the last answered one left it.
fn feed_inputs(world:&mut World,inputs:&[storage::Input],until:SimTime)->Result<()> {
    let already=world.input_log.len();
    for (index,input) in inputs.iter().enumerate().skip(already).filter(|(_,input)|input.time<=until) {
        world.run_until(until);
        let pending=world.pending_decision().ok_or_else(||format!("input {index} has no pending decision"))?;
        if world.time!=input.time||pending.player!=input.player||pending.seq!=input.seq||pending.attempt!=input.attempt {return Err(format!("input {index} does not match pending time, player, sequence and attempt").into());}
        let _=world.submit_external(input.player,input.turn.clone());
    }
    Ok(())
}
// Controller sessions stop immediately when the last external player dies;
// bounded clock progression can consume queued survivor decisions at that minute.
fn advance_replay_boundary(world:&mut World,saved:&SavedRun,until:SimTime,exact_final:bool) {
    if exact_final&&until==saved.world.time&&saved.meta.end_reason=="external-dead"&&saved.world.ended.is_none() {
        world.advance_until_external();
    }else{world.run_until(until);}
}
fn resolve_player(saved:&SavedRun,value:&str)->Result<PlayerId> {
    if let Ok(id)=value.parse::<u32>() {return saved.world.players.get(id as usize).map(|p|p.id).ok_or_else(||format!("unknown player {id}").into());}
    let ids:Vec<_>=saved.world.players.iter().filter(|p|saved.content.names[p.name.index()]==value).map(|p|p.id).collect();
    match ids.as_slice() {[id]=>Ok(*id),[]=>Err(format!("unknown player {value}").into()),_=>Err(format!("player name {value} is ambiguous; use an ID").into())}
}
/// One line for each direct cause of an event: its ID, why it is a cause, and the kind it was recorded as.
fn why_role_lines(world:&a2_sim::World,content:&a2_content::Content,causes:&history::Causes<'_>,event:&a2_sim::state::ChronicleEvent)->Vec<String> {
    causes.direct_edges(event).into_iter().map(|edge|{
        let cause=&world.chronicle[causes.position_of(edge.cause).expect("a direct cause is recorded")];
        format!("    because #{} ({}) [{}]",edge.cause.0,edge.role.name(),content.chronicle_kinds[cause.kind.index()].name)
    }).collect()
}
fn print_bio(saved:&SavedRun,player:PlayerId,why:bool,biographies:&BiographyIndex) {
    let p=&saved.world.players[player.index()];
    let mut careers:Vec<_>=saved.world.chronicle.iter().filter(|event|event.actors.first()==Some(&player)&&saved.content.chronicle_kinds[event.kind.index()].name=="career-change")
        .filter_map(|event|u16::try_from(event.value).ok().and_then(|id|saved.content.careers.get(usize::from(id))).map(|career|career.name.as_str())).collect();careers.dedup();
    let outcome=match p.life {a2_sim::state::Life::Alive=>format!("survived to day {}",saved.world.time.day()),a2_sim::state::Life::Dead{at,..}=>format!("died day {}",at.day())};
    println!("{} ({}) — {}; {}",history::player_name(&saved.world,&saved.content,player),player.0,careers.join(" → "),outcome);
    println!("{}",biographies.opening(player).text);
    for line in biographies.lines(player) {println!("{}",line.render(why));}println!();
}
fn print_summary(saved:&SavedRun)->Result<()> {
    println!("Release {}",saved.release.release_id.hex());
    if saved.release.execution.engine!=a2_release::EngineDescriptor::current() {println!("Stored-state inspection; this engine differs from the recorded engine");}
    println!("Seed {}: {} at day {}; hash {}",saved.meta.seed,saved.meta.end_reason,saved.world.time.day(),saved.meta.final_hash);
    // Each floor that fell and when, then the floor the run was on when it stopped.
    let cleared=floors::clears(&saved.world,&saved.content);
    for clear in &cleared {println!("Floor {}: {} fell on day {} (minute {})",clear.floor,saved.content.bosses[clear.boss.index()].name,clear.time.day(),clear.time.0);}
    if let Some(floor)=floors::frontier(&saved.content,&cleared) {println!("Floor {}: not cleared",floor.number);}
    print_json(&metrics::measure_recognised(&saved.world,&saved.content,&saved.recognised))?;
    for (label,kind) in [("top_smiths","upgrade"),("top_brokers","fact-sold")] {
        let mut counts:BTreeMap<PlayerId,u32>=BTreeMap::new();
        for event in &saved.world.chronicle {
            let name=&saved.content.chronicle_kinds[event.kind.index()].name;
            if (name==kind||(label=="top_brokers"&&name=="guide-sold"))&&(kind!="upgrade"||event.value>0)
                && let Some(player)=event.actors.first(){*counts.entry(*player).or_default()+=1;}
        }
        let mut ranked:Vec<_>=counts.into_iter().collect();ranked.sort_by_key(|(player,count)|(std::cmp::Reverse(*count),*player));
        print_json(&serde_json::json!({(label):ranked.into_iter().take(5).map(|(player,count)|serde_json::json!({"player":player,"name":history::player_name(&saved.world,&saved.content,player),"count":count})).collect::<Vec<_>>()}))?;
    }
    print_json(&serde_json::json!({"raids":saved.world.raids,"raid_signups":saved.world.standing.commitments.iter().filter(|commitment|matches!(commitment.proposal,a2_protocol::Proposal::RaidSignup{..})).collect::<Vec<_>>(),"stories":saved.recognised.counts}))?;
    let scores=a2_analysis::notability::scores(&saved.world,&saved.content);
    let mut events:Vec<_>=saved.world.chronicle.iter().zip(scores).collect();events.sort_by_key(|(event,score)|(std::cmp::Reverse(*score),event.id));
    for (event,_) in events.into_iter().take(15) {println!("{}",history::render(&saved.world,&saved.content,event));}Ok(())
}
fn trace(saved:&SavedRun,player:PlayerId,from:SimTime,to:SimTime)->Result<()> {
    if saved.world.barrier_enabled() {return Err("barrier mode does not trace decisions".into());}
    if from>to {return Err("trace start follows end".into());}
    if to>saved.world.time{return Err("trace window extends beyond the recorded run".into());}
    require_reproduction(saved,from,to)?;
    let mut world=storage::nearest_snapshot(saved,from)?;
    world.trace_player=Some(player);
    let already=world.input_log.len();
    for (index,input) in saved.inputs.iter().enumerate().skip(already).filter(|(_,input)|input.time<=to) {
        world.run_until(to);
        let pending=world.pending_decision().ok_or_else(||format!("trace input {index} has no pending decision"))?;
        if world.time!=input.time||pending.player!=input.player||pending.seq!=input.seq||pending.attempt!=input.attempt {return Err(format!("trace input {index} differs from pending slot").into());}
        let report=world.submit_external(input.player,input.turn.clone());
        if input.player==player&&input.time>=from{print_json(&serde_json::json!({"time":input.time,"player":input.player,"sequence":input.seq,"attempt":input.attempt,"controller":"external","scoring":null,"turn":input.turn,"report":report}))?;}
    }
    advance_replay_boundary(&mut world,saved,to,true);
    for record in world.traces.iter().filter(|record|record.time>=from&&record.time<=to) {print_json(&serde_json::json!({"time":record.time,"player":record.player,"scoring":record.trace,"turn":record.turn,"report":record.report}))?;}
    Ok(())
}

fn seeds(value:&str)->Result<Vec<u64>> {
    if let Some((start,end))=value.split_once("..") {
        let start:u64=start.parse()?;let end:u64=end.parse()?;
        if start>end || end-start>10_000 {return Err("seed range must ascend and contain at most 10001 seeds".into());}
        Ok((start..=end).collect())
    }else{value.split(',').map(|s|s.parse().map_err(Into::into)).collect()}
}
/// How much of a batch is kept: everything, the saved runs and their metrics, or the metrics alone.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
enum BatchScope { Full, MetricsOnly, Screen(ScreenMetrics) }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
enum ScreenMetrics { Full, Progression }
fn batch_scope(current:Option<BatchScope>,asked:BatchScope)->ParseResult<Option<BatchScope>> {
    if current.is_some_and(|mode|mode!=asked) {return Err("choose only one of --save-runs, --metrics-only, --screen and --progression-screen".into());}
    Ok(Some(asked))
}
fn batch(seed_text:&str,options:&RunOptions,scope:BatchScope)->Result<()> {
    let root=options.output.as_ref().ok_or("batch requires --output")?;
    let seeds=experiment_seeds(seed_text)?;
    let release=load_input(options)?;
    let rows=if let BatchScope::Screen(metrics)=scope {
        let screen=Screen::freeze(root,&seeds,options,&release,metrics)?;
        let rows=batch_release_kernel(&seeds,&RunOptions {output:None,..options.clone()},&release,Some(&screen))?;
        screen.complete(&rows)?;
        rows
    } else {batch_release_kernel(&seeds,options,&release,None)?};
    write_batch_metrics(root,&rows)?;
    // Saved runs and invariant-checked measurements are complete; narrative review is optional.
    if scope!=BatchScope::Full {return Ok(());}
    biography_review(root,&rows)?;
    evaluation(root,&rows,release.packs().story())
}
fn experiment_seeds(text:&str)->Result<Vec<u64>> {
    let seeds=seeds(text)?;let mut seen=BTreeSet::new();
    if seeds.is_empty() {return Err("an experiment requires at least one seed".into());}
    for &seed in &seeds {if !seen.insert(seed) {return Err(format!("duplicate seed {seed}").into());}}
    Ok(seeds)
}
/// Independent worlds share frozen packs and are collected in requested seed order.
/// A caller may omit output when comparing semantic results in memory.
#[cfg(feature="authoring")]
fn batch_kernel(seeds:&[u64],options:&RunOptions,content:&Arc<Content>,battle:&BattleRules,story:&a2_story::StoryPack)->Result<Vec<BatchRow>> {
    let release=release_for_content(options,content,battle,story)?;
    batch_release_kernel(seeds,options,&release,None)
}
fn batch_release_kernel(seeds:&[u64],options:&RunOptions,release:&a2_release::LoadedRelease,screen:Option<&Screen>)->Result<Vec<BatchRow>> {
    if let Some(root)=&options.output {new_output_root(root)?;}
    let measuring=MeasuringSlots::new(CONCURRENT_MEASUREMENTS);
    let measure=|seed:u64| -> Result<(BatchRow,String)> {
        let mut per_run=options.clone();per_run.seed=seed;per_run.output=options.output.as_ref().map(|root|root.join(format!("s{seed}")));
        let run=run_with_release_progress(&per_run,release,false)?;
        let _slot=measuring.take();
        measure_batch_run(run,seed,release,screen.map_or(ScreenMetrics::Full,|s|s.metrics))
    };
    let operation=|&seed:&u64| {
        let result=measure(seed);
        match screen {Some(screen)=>screen.publish(seed,result),None=>result}
    };
    // The campaign loop runs each seed alone so its costs are comparable with the lone-seed budget.
    let results:Vec<_>=if options.profile.as_deref()==Some("exercise") {seeds.iter().map(operation).collect()} else {a2_base::native_parallel::map(seeds,operation)};
    let mut rows=Vec::with_capacity(results.len());
    for result in results {let (row,message)=result?;rows.push(row);println!("{message}");}
    Ok(rows)
}
const CONCURRENT_MEASUREMENTS:usize=2;
struct MeasuringSlots {free:std::sync::Mutex<usize>,freed:std::sync::Condvar}
struct MeasuringSlot<'a>(&'a MeasuringSlots);
impl MeasuringSlots {
    fn new(slots:usize)->Self { MeasuringSlots {free:std::sync::Mutex::new(slots),freed:std::sync::Condvar::new()} }
    fn take(&self)->MeasuringSlot<'_> {
        let mut free=self.freed.wait_while(self.free.lock().expect("measuring slots are never poisoned"),|free|*free==0).expect("measuring slots are never poisoned");
        *free-=1;MeasuringSlot(self)
    }
}
impl Drop for MeasuringSlot<'_> {
    fn drop(&mut self) { *self.0.free.lock().expect("measuring slots are never poisoned")+=1;self.0.freed.notify_one(); }
}
fn measure_batch_run(mut run:MeasuredRun,seed:u64,release:&a2_release::LoadedRelease,scope:ScreenMetrics)->Result<(BatchRow,String)> {
    let extraction = Instant::now();
    let (measured,patterns)=match scope {
        ScreenMetrics::Progression=>{
            let mut measured=metrics::measure_progression(&run.world,&run.world.content);
            measured.values.insert("screen.progression".into(),1);
            measured.unavailable.extend(["story.recognition_micros","narration.kept_fights","narration.summaries_citing"].map(String::from));
            (measured,Vec::new())
        }
        ScreenMetrics::Full=>{
            run.world.chronicle.unseal();
            (run.recognised,run.recognition_micros)=recognise(release.packs().story(),&run.world)?;
            let mut measured=run_metrics(&run)?;
            let world=&run.world;
            let recalled=a2_analysis::fights::recollection(world,&world.content,release.packs().narration()).map_err(|error|format!("seed {seed}: {error}"))?;
            measured.values.insert("narration.kept_fights".into(),i64::from(recalled.kept));
            measured.values.insert("narration.summaries_citing".into(),i64::from(recalled.citing));
            let patterns=run.recognised.counts.iter().filter(|(_,count)|**count>0).map(|(name,_)|name.clone()).collect();
            (measured,patterns)
        }
    };
    eprintln!("seed {seed} metric extraction {} us", extraction.elapsed().as_micros());
    let world=&run.world;let elapsed=run.elapsed_micros;let peak=run.peak_state.bytes;
    let row=BatchRow{seed,metrics:measured,patterns,elapsed_micros:elapsed,peak_state_bytes:peak,final_hash:a2_sim::world::hex(&world.hash()),invariant_error:world.validate_invariants().err()};
    let message=format!("seed {seed}: day {} {} ({} ms)",world.time.day(),world.ended.as_ref().map_or("day cap".into(),|r|format!("{r:?}")),elapsed/1000);
    Ok((row,message))
}
fn new_output_root(root:&Path)->Result<()> {
    if let Some(parent)=root.parent().filter(|parent|!parent.as_os_str().is_empty()) {fs::create_dir_all(parent)?;}
    fs::create_dir(root)?;Ok(())
}
fn write_batch_metrics(root:&Path,rows:&[BatchRow])->Result<()> {
    release_experiments::write_json(&root.join("metrics.json"),&rows)?;
    let names:BTreeSet<_>=rows.iter().flat_map(|row|row.metrics.values.keys().cloned()).collect();
    let mut csv=String::from("seed");for name in &names {csv.push(',');csv.push_str(&csv_cell(name));}csv.push('\n');
    for row in rows {csv.push_str(&row.seed.to_string());for name in &names {csv.push(',');if let Some(value)=row.metrics.values.get(name){csv.push_str(&value.to_string());}}csv.push('\n');}
    let pending=root.join("metrics.csv.tmp");
    fs::write(&pending,csv)?;
    fs::rename(pending,root.join("metrics.csv"))?;
    Ok(())
}
fn biography_review(root:&Path,rows:&[BatchRow])->Result<()> {
    let mut biographies=String::new();
    let mut grades=String::from("seed,player,alive,distinct,coherent,relational,epistemic,material,persistent\n");
    let mut sampled=0;
    for row in rows.iter().take(10) {
        let saved=storage::load(&root.join(format!("s{}",row.seed)))?;let scores=a2_analysis::notability::scores(&saved.world,&saved.content);let index=biography_index(&saved,&scores);
        for living in [true,false] {
            let mut players:Vec<_>=saved.world.players.iter().filter(|player|player.is_alive()==living).map(|player|player.id).collect();
            let mut rng=a2_sim::rng::stream(row.seed,a2_sim::rng::RngTag::Storylet,u64::from(living),0);
            for index in (1..players.len()).rev(){let other=rng.range(0,(index+1) as u32) as usize;players.swap(index,other);}
            for player in players.into_iter().take(5) {
                sampled+=1;
                biographies.push_str(&format!("Seed {} / {} ({}) / {}\n",row.seed,history::player_name(&saved.world,&saved.content,player),player.0,if living {"survived"}else{"died"}));
                biographies.push_str(&index.opening(player).text);biographies.push('\n');
                for line in index.lines(player){biographies.push_str(&line.render(true));biographies.push('\n');}
                biographies.push('\n');grades.push_str(&format!("{},{},{},,,,,,\n",row.seed,player.0,living));
            }
        }
    }
    fs::write(root.join("biographies.txt"),biographies)?;
    fs::write(root.join("biography-grades.csv"),grades)?;
    fs::write(root.join("qualitative-review.json"),serde_json::to_vec_pretty(&serde_json::json!({"sampled_biographies":sampled,"required":100,"status":"pending-human-grades","pass_threshold":{"median_total_at_least":8,"share_scoring_four_or_less_below_percent":10},"blind_lineup":"optional-not-run","blind_lineup_required_for_mvp":false}))?)?;
    Ok(())
}
fn csv_cell(value:&str)->String {if value.contains([',','"','\n']) {format!("\"{}\"",value.replace('"',"\"\""))}else{value.into()}}
/// Population statistics a full-length batch must show in enough of its worlds. They are
/// no story: a count over everyone is a metric, not a shape in anyone's life.
const REQUIRED_METRICS:&[&str]=&["town_stayers"];
fn evaluation(root:&Path,rows:&[BatchRow],story:&a2_story::StoryPack)->Result<()> {
    let mut native_determinism=true;let mut replay_ok=true;let mut full_acceptance=rows.len()>=3;
    let checks:Vec<Result<(bool,bool,bool,bool)>>=a2_base::native_parallel::map(rows, |row| {
        let saved=storage::load(&root.join(format!("s{}",row.seed)))?;
        let replayed=replay(&saved,None,saved.world.time)?;
        storage::require_execution(&saved)?;
        let mut duplicate=World::new(&saved.content,&saved.battle,saved.meta.seed);duplicate.run_until(cap_time(saved.meta.day_cap)?);duplicate.finish_stalled();
        Ok((saved.meta.players==u32::from(saved.content.population.count)&&saved.meta.day_cap==365,replayed.hash()==saved.world.hash(),duplicate.hash()==saved.world.hash(),!saved.inputs.is_empty()))
    });
    let mut external_runs=0;
    for check in checks {let (full,replay,native,external)=check?;full_acceptance &= full;replay_ok &= replay;native_determinism &= native;external_runs+=usize::from(external);}
    // Which storylets a batch must show is the story pack's to say; the rest are counted and gate nothing.
    let (required_patterns,diagnostic_patterns):(Vec<&str>,Vec<&str>)={let (required,diagnostic):(Vec<_>,Vec<_>)=story.definition.patterns.iter().partition(|pattern|pattern.required);
        (required.iter().map(|pattern|pattern.name.as_str()).collect(),diagnostic.iter().map(|pattern|pattern.name.as_str()).collect())};
    let counts:BTreeMap<String,usize>=story.definition.patterns.iter()
        .map(|pattern|(pattern.name.clone(),rows.iter().filter(|row|row.patterns.contains(&pattern.name)).count())).collect();
    let metric_counts:BTreeMap<String,usize>=REQUIRED_METRICS.iter()
        .map(|name|((*name).into(),rows.iter().filter(|row|row.metrics.values.get(*name).is_some_and(|count|*count>0)).count())).collect();
    // The clear the emergence gate counts is the first built floor's, which is what
    // `clear_day` measures. The floors above it are counted beside it and gate nothing.
    let clears:Vec<_>=rows.iter().filter_map(|r|r.metrics.values.get("clear_day").copied()).collect();
    let mut clears_by_floor=BTreeMap::<u32,usize>::new();
    for row in rows {
        for name in row.metrics.values.keys().chain(&row.metrics.unavailable) {
            if let Some(floor)=name.strip_prefix("clear_day.floor").and_then(|number|number.parse::<u32>().ok()) {*clears_by_floor.entry(floor).or_default()+=usize::from(row.metrics.values.contains_key(name));}
        }
    }
    let variation=clears.iter().max().zip(clears.iter().min()).map(|(max,min)|max-min);
    let seeds_without_clear_metric:Vec<_>=rows.iter().filter(|r|!r.metrics.values.contains_key("clear_day")).map(|r|r.seed).collect();
    let required_occurrences=rows.len().checked_mul(14).ok_or("batch is too large for emergence threshold calculation")?/20;
    let required_pattern_pass=full_acceptance&&required_patterns.iter().all(|name|counts[*name]>=required_occurrences);
    let required_metric_pass=full_acceptance&&REQUIRED_METRICS.iter().all(|name|metric_counts[*name]>=required_occurrences);
    let clear_count_pass=full_acceptance&&clears.len()>=required_occurrences;
    let emergence_pass=required_pattern_pass&&required_metric_pass&&clear_count_pass;
    let emergence_status=if !full_acceptance {"diagnostic"} else if emergence_pass {"pass"} else {"fail"};
    let emergence=serde_json::json!({"status":emergence_status,"seeds":rows.len(),"counts":counts,"diagnostic_patterns":diagnostic_patterns,
        "required_patterns":required_patterns,"required_metrics":REQUIRED_METRICS,"metric_counts":metric_counts,"required_occurrences":required_occurrences,
        "required_pattern_status":if !full_acceptance {"diagnostic"} else if required_pattern_pass {"pass"} else {"fail"},
        "required_metric_status":if !full_acceptance {"diagnostic"} else if required_metric_pass {"pass"} else {"fail"},
        "clear_count":clears.len(),"required_clear_count":required_occurrences,"clears_by_floor":clears_by_floor,
        "clear_count_status":if !full_acceptance {"diagnostic"} else if clear_count_pass {"pass"} else {"fail"},
        "seeds_without_clear_metric":seeds_without_clear_metric,
        "first_clear_day_range":variation,"first_clear_variation_status":"diagnostic",
        "first_clear_variation_target_days":10,"first_clear_variation_target_met":variation.is_some_and(|range|range>=10)});
    let speed_pass=rows.iter().all(|row|row.elapsed_micros<5_000_000);
    let instrumented=cfg!(any(feature="allocation-audit",feature="memory-audit"));
    let release_speed=a2_worldlab::BUILD_PROFILE=="release"&&!instrumented;
    let chronicle_pass=rows.iter().all(|row|row.metrics.values.get("chronicle_storage_bytes_per_player_day").is_some_and(|bytes|*bytes<2048));
    let state_per_player:Vec<_>=rows.iter().map(|row|row.peak_state_bytes/row.metrics.values["players"].max(1) as u64).collect();
    let result=serde_json::json!({
        "source":storage::code_identity()?, "hard_gates": {
            "native_determinism":{"status":if native_determinism {"pass"}else{"fail"}},
            "replay":{"status":if replay_ok {"pass"}else{"fail"},"external_input_runs":external_runs,"external_replay_status":"pending-local-scripted-inputs","external_replay_requirement":"local scripted external inputs replay to the same hash"},
            "speed":{"status":if instrumented {"pending-uninstrumented-build"} else if !release_speed {"pending-release-build"} else if speed_pass {"pass"}else{"fail"},"maximum_micros":rows.iter().map(|r|r.elapsed_micros).max(),"threshold_micros":5_000_000},
            "memory":{"status":if state_per_player.iter().all(|bytes|*bytes<MEMORY_GATE_BYTES_PER_PLAYER) {"pass-sampled-allocation-bound"}else{"fail-sampled-allocation-bound"},"peak_allocation_bound_bytes_per_player":state_per_player.iter().max(),"threshold_bytes_per_player":MEMORY_GATE_BYTES_PER_PLAYER,"note":"conservative owned allocation bound includes all world state and content except chronicle backing; sampled initially, daily and at the end; excludes allocator metadata, fragmentation and temporary allocations; an unsampled intra-day peak may be missed"},
            "chronicle":{"metric":"chronicle_storage_bytes_per_player_day","measurement":"lossless encoded chronicle bytes including version, content fingerprint and all dictionaries; raw canonical bytes remain a diagnostic","status":if chronicle_pass {"pass"}else{"fail"},"maximum_bytes_per_player_day":rows.iter().filter_map(|r|r.metrics.values.get("chronicle_storage_bytes_per_player_day")).max(),"threshold_bytes":2048},
            "invariants":{"status":if rows.iter().all(|r|r.invariant_error.is_none()) {"pass"}else{"fail"},"errors":rows.iter().filter_map(|r|r.invariant_error.as_ref()).collect::<Vec<_>>()}
        }, "emergence":emergence,
        "qualitative":{"biography_review":"pending-human-grades","required_biographies":100},
        "optional_experiments":{"blind_lineup":{"status":"not-required-for-mvp"}},
        "unavailable_metrics":rows.first().map(|r|&r.metrics.unavailable),"go_no_go":if !native_determinism||!replay_ok||(release_speed&&!speed_pass)||!chronicle_pass||state_per_player.iter().any(|bytes|*bytes>=MEMORY_GATE_BYTES_PER_PLAYER)||rows.iter().any(|row|row.invariant_error.is_some())||(full_acceptance&&!emergence_pass) {"no-go-automated-gates-failed"}else{"pending-hard-and-human-gates"}
    });
    fs::write(root.join("evaluation.json"),serde_json::to_vec_pretty(&result)?)?;
    println!("evaluation: {}",root.join("evaluation.json").display());Ok(())
}
fn read_rows(root:&Path)->Result<Vec<BatchRow>> {serde_json::from_slice(&fs::read(root.join("metrics.json"))?).map_err(Into::into)}
fn compare(a:&Path,b:&Path)->Result<()> {
    experiments::print_effects("A against B",&experiments::paired(&read_rows(a)?,&read_rows(b)?,true)?,false);Ok(())
}
/// What became of each authored person in every world of a batch, then one line for each
/// across them.
fn cast(root:&Path)->Result<()> {
    let seeds:Vec<u64>=read_rows(root)?.into_iter().map(|row|row.seed).collect();
    let worlds:Vec<Result<Vec<a2_analysis::cast::Fate>>>=a2_base::native_parallel::map(&seeds,|seed|{
        let saved=storage::load(&root.join(format!("s{seed}")))?;
        Ok(a2_analysis::cast::fates(&saved.world,&saved.content))
    });
    let worlds=worlds.into_iter().collect::<Result<Vec<_>>>()?;
    // Everyone written who is in any of the worlds, in the order of the first that has them.
    let mut handles:Vec<&str>=Vec::new();
    for fate in worlds.iter().flatten() {if !handles.contains(&fate.handle.as_str()) {handles.push(&fate.handle);}}
    if handles.is_empty() {println!("No authored people are in the worlds of {}",root.display());return Ok(());}
    let or_none=|text:Option<&str>|text.unwrap_or("-").to_owned();
    // The most common of `values` with how many times each, most common first and then by name.
    let tally=|values:Vec<String>|{let mut counts:BTreeMap<String,usize>=BTreeMap::new();for value in values {*counts.entry(value).or_default()+=1;}let mut ranked:Vec<_>=counts.into_iter().collect();ranked.sort_by_key(|(value,count)|(std::cmp::Reverse(*count),value.clone()));ranked};
    let listed=|ranked:&[(String,usize)]|ranked.iter().map(|(value,count)|format!("{value} {count}")).collect::<Vec<_>>().join(", ");
    let mut summary=Vec::new();
    for handle in &handles {
        let lives:Vec<(u64,&a2_analysis::cast::Fate)>=seeds.iter().zip(&worlds).filter_map(|(seed,fates)|fates.iter().find(|fate|fate.handle==*handle).map(|fate|(*seed,fate))).collect();
        println!("{handle}");
        for (seed,fate) in &lives {
            let end=fate.died.as_ref().map_or_else(||"alive".to_owned(),|(day,cause)|format!("died day {day} to {cause}"));
            let closest=fate.closest.as_ref().map(|(name,friend)|format!("{name}{}",if *friend {" (friend)"} else {""}));
            println!("  seed {seed}: {end} | level {} | {} | {} | closest to {} | {}",fate.level,or_none(fate.career.as_deref()),or_none(fate.weapon.as_deref()),or_none(closest.as_deref()),or_none(fate.known_for.as_deref()));
        }
        let outcomes=tally(lives.iter().map(|(_,fate)|fate.outcome()).collect());
        let mut levels:Vec<i64>=lives.iter().map(|(_,fate)|i64::from(fate.level)).collect();levels.sort_unstable();
        summary.push(format!("{handle} | alive {}/{} | level {}..{}, median {} | {} | {} | closest to {}",lives.iter().filter(|(_,fate)|fate.died.is_none()).count(),lives.len(),levels[0],levels[levels.len()-1],statistics::median(&levels).expect("someone in a world has a level"),
            listed(&tally(lives.iter().map(|(_,fate)|or_none(fate.career.as_deref())).collect())),listed(&outcomes.iter().filter(|(outcome,_)|outcome!="alive").cloned().collect::<Vec<_>>()),listed(&tally(lives.iter().filter_map(|(_,fate)|fate.closest.as_ref().map(|(name,_)|name.clone())).collect()).into_iter().take(3).collect::<Vec<_>>())));
    }
    println!("\nAcross {} worlds: who | alive | level | career | deaths | closest to",seeds.len());
    for line in summary {println!("{line}");}
    Ok(())
}
fn bootstrap(differences:&[i64],key:u64)->(i64,i64) {
    let mut rng=a2_sim::rng::stream(0,a2_sim::rng::RngTag::Storylet,key,1000);let mut samples=Vec::with_capacity(1000);
    for _ in 0..1000 {let sample:Vec<_>=(0..differences.len()).map(|_|differences[rng.range(0,differences.len() as u32) as usize]).collect();samples.push(statistics::median(&sample).expect("nonempty differences"));}
    samples.sort_unstable();(samples[25],samples[974])
}
/// The fewest people of a batch who must hold a trait at a level for it to be measured:
/// fewer than this say nothing an interval could tell from luck.
const HANDFUL:usize=5;
/// One measure of a group as a table shows it: the group's mean, then how far that is from
/// everyone else's and the interval the difference lies in. `say` words thousandths of
/// what the measure counts.
fn effect_cell(effect:Option<&trait_value::Effect>,say:&dyn Fn(i64)->String)->String {
    let Some(effect)=effect else {return "n/a".into();};
    // A difference too small to show is not shown as a loss.
    let signed=|value:i64|{let said=say(value.abs());format!("{}{said}",if value<0&&said.contains(|digit:char|('1'..='9').contains(&digit)) {"-"} else {"+"})};
    format!("{} ({}{})",say(effect.group),signed(effect.difference),effect.interval.map_or(String::new(),|(low,high)|format!(" [{}, {}]",signed(low),signed(high))))
}
fn effect_cells(measured:&trait_value::Measured)->String {
    trait_value::Measure::ALL.iter().map(|&measure|effect_cell(measured.of(measure),match measure {
        trait_value::Measure::Alive=>&a2_analysis::scales::percent,
        // Respect moves little, so standing is shown as finely as a level is.
        trait_value::Measure::Level|trait_value::Measure::Standing=>&|thousandths|format!("{}.{:02}",thousandths/1000,thousandths%1000/10),
        trait_value::Measure::Col=>&|thousandths|((thousandths+500)/1000).to_string(),
    })).collect::<Vec<_>>().join(" | ")
}
/// What each trait did to those who hold it, from the final state of every run saved in a
/// batch directory, and whether that agrees with what the trait costs.
fn trait_value(root:&Path,json:bool)->Result<()> {
    let mut seeds:Vec<u64>=fs::read_dir(root)?.filter_map(|entry|entry.ok()?.file_name().to_str()?.strip_prefix('s')?.parse().ok()).collect();
    seeds.sort_unstable();
    if seeds.is_empty() {return Err(format!("{} holds no saved runs (directories named s<seed>)",root.display()).into());}
    let runs:Vec<(usize,u64)>=seeds.into_iter().enumerate().collect();
    let loaded:Vec<Result<(String,Vec<trait_value::Person>,Content)>>=a2_base::native_parallel::map(&runs,|&(index,seed)|{
        let saved=storage::load(&root.join(format!("s{seed}")))?;
        Ok((saved.meta.content_fingerprint,trait_value::people(&saved.world,index),saved.content))
    });
    let loaded=loaded.into_iter().collect::<Result<Vec<_>>>()?;
    if loaded.iter().any(|(fingerprint,_,_)|*fingerprint!=loaded[0].0) {return Err("the runs of the batch were played under different content, so their traits are not the same traits".into());}
    let people:Vec<trait_value::Person>=loaded.iter().flat_map(|(_,people,_)|people.iter().cloned()).collect();
    let value=trait_value::measure(&loaded[0].2,&people,loaded.len(),HANDFUL);
    if json {return print_json(&value);}
    println!("{} people in {} runs. Each row sets those who hold a trait against everyone else; a cell is the holders' mean, then the difference and its 95% bootstrap interval over runs.",value.people,value.runs);
    println!("Standing is the mean respect, out of 1000, of everyone who holds an opinion of the person. Points are what the level costs; a negative price is given back.");
    println!("trait | level | points | holders | alive | level reached | col held | standing | verdict");
    for row in &value.traits {
        let (level,points)=row.level.map_or_else(||("any".to_owned(),format!("{:+} a unit",row.weight)),|level|(a2_analysis::scales::numeral(level).to_owned(),format!("{:+}",i32::from(row.weight)*a2_content::LEVEL_COST[usize::from(level)-1])));
        let verdict=match row.verdict {trait_value::Verdict::Liability=>"LIABILITY at a price",trait_value::Verdict::Advantage=>"ADVANTAGE for a refund",trait_value::Verdict::AsPriced=>"as priced",trait_value::Verdict::WithinNoise=>"within noise",trait_value::Verdict::TooFew=>"too few to judge"};
        println!("{} | {level} | {points} | {} | {} | {verdict}",row.title,row.measured.people,effect_cells(&row.measured));
    }
    let (flagged,judged)=(value.traits.iter().filter(|row|row.verdict.flagged()).count(),value.traits.iter().filter(|row|row.verdict!=trait_value::Verdict::TooFew).count());
    println!("{flagged} of {judged} judged rows flagged; a row held by fewer than {} is shown and not judged. Each is judged on survival and level at 95%, so about {} would be flagged by luck alone.",trait_value::JUDGED,judged/20);
    if !value.scarce.is_empty() {println!("Not measured, held by fewer than {} people: {}",value.handful,value.scarce.iter().map(|(name,holders)|format!("{name} ({holders})")).collect::<Vec<_>>().join(", "));}
    println!();
    println!("Temperament, by where on the axis a person stood when they arrived: low below 334 of 1000, high from 667, each third against the other two.");
    println!("axis | third | people | alive | level reached | col held | standing");
    for row in &value.temperament {println!("{} | {} | {} | {}",row.title,row.third,row.measured.people,effect_cells(&row.measured));}
    Ok(())
}
#[cfg(feature="authoring")]
fn bench(players:&str,path:&Path,day_cap:u32,output:&Path)->Result<()> {
    let _=cap_time(day_cap)?;
    let mut rows:Vec<BenchRow>=if output.exists() {serde_json::from_slice(&fs::read(output)?)?}else{Vec::new()};
    let code=storage::code_identity()?;
    for count in players.split(',') {
        let count:u16=count.parse()?;if count==0 {return Err("benchmark population must be positive".into());}
        let options=RunOptions {chronicle:a2_sim::world::ChronicleKeeping::Whole,release:None,development_variant:None,seed:42,content:path.to_owned(),players:Some(count),floors:None,battle_content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),battle_text:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),overlay:vec![],day_cap,output:None,profile:None,profile_digest:None,barrier:false};
        let run=run(&options)?;run.world.validate_invariants().map_err(|error|format!("benchmark population {count}: {error}"))?;
        let metrics=run_metrics(&run)?;
        println!("native {count}, cap {day_cap} days: {} µs, {} snapshot bytes",run.elapsed_micros,metrics.values["snapshot_bytes"]);
        rows.push(BenchRow {code:code.clone(),target:"native".into(),seed:options.seed,players:count,day_cap,elapsed_micros:run.elapsed_micros,final_hash:a2_sim::world::hex(&run.world.hash()),allocation_audit:cfg!(feature="allocation-audit"),memory_audit:cfg!(feature="memory-audit"),content_pack_fingerprint:Some(a2_sim::world::hex(&run.world.content.fingerprint())),battle_content_fingerprint:Some(a2_sim::world::hex(&run.world.battle_fp)),metrics});
    }
    if let Some(parent)=output.parent().filter(|parent|!parent.as_os_str().is_empty()) {fs::create_dir_all(parent)?;}
    fs::write(output,serde_json::to_vec_pretty(&rows)?)?;Ok(())
}
// External actions can span saved days. Advance through each boundary before returning
// the next decision so weekly samples use states that actually existed at that boundary.
fn advance_play(world:&mut World,until:SimTime,root:Option<&Path>,mut weekly:Option<&mut weekly::Writer>,peak:&mut u64)->Result<()> {
    loop {
        let day=world.time.0/a2_base::time::MINUTES_PER_DAY+1;
        let boundary=day.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or("saved day exceeds simulation time range")?;
        world.run_until(SimTime(boundary.min(until.0)));*peak=(*peak).max(state_bytes(world));
        if let Some(weekly)=&mut weekly {weekly.sample_if_due(world)?;}
        if storage::daily_snapshot_due(day,world) {if let Some(root)=root {storage::write_checkpoint(&root.join(format!("snapshots/d{day:03}.bin")),world)?;}}
        if world.pending_decision().is_some()||world.ended.is_some()||world.time>=until {return Ok(());}
    }
}

/// The text client. A person is shown each observation in words; with `json` every
/// observation, inspection and report is printed as the protocol carries it, which is what a
/// program driving the client parses.
fn play(player:&str,options:&RunOptions,json:bool)->Result<()> {
    let release=load_input(options)?;let packs=release.packs();let content=packs.content();let story=packs.story();let battle=packs.battle();
    let mut world=World::new_shared(Arc::clone(content),Arc::clone(battle),options.seed).told_in(Arc::clone(packs.telling()));
    let id=if let Ok(raw)=player.parse::<u32>() {PlayerId(raw)}else{let ids:Vec<_>=world.players.iter().filter(|p|content.names[p.name.index()]==player).map(|p|p.id).collect();match ids.as_slice(){[id]=>*id,_=>return Err("player name is absent or ambiguous; use an ID".into())}};
    world.setup_external(id,0).map_err(|e|e.to_string())?;
    let mut weekly=options.output.as_ref().map(|root|{storage::create_release(root,&release,&world)?;weekly::Writer::resume(root,&world)}).transpose()?;
    #[allow(clippy::disallowed_types)]
    let start=Instant::now();let until=cap_time(options.day_cap)?;let mut peak=state_bytes(&world);let stdin=io::stdin();let mut lines=stdin.lock().lines();let mut draft=Vec::new();let mut last_observation=None;
    loop {
        advance_play(&mut world,until,options.output.as_deref(),weekly.as_mut(),&mut peak)?;
        if world.pending_decision().is_none(){break;}
        let waiting=world.pending_decision().expect("pending decision").player;
        let pending=world.pending_decision().expect("pending decision");let marker=(world.time,pending.seq,pending.attempt);
        let show=|part:reader::Inspect,world:&World|->Result<()> {let view=world.observe(waiting);if json {print_json(&part.json(&view)?)} else {println!("{}",part.read(&view,world));Ok(())}};
        let told=|report:&a2_protocol::TurnReport|->Result<()> {if json {print_json(report)} else {println!("{}",reader::report(report));Ok(())}};
        if last_observation!=Some(marker){show(reader::Inspect::Look,&world)?;last_observation=Some(marker);}
        println!("Enter a command (help lists verbs), a Turn JSON object, or quit.");
        let Some(line)=lines.next() else {break;};let line=line?;
        match client::parse(&line,&world.observe(waiting),&world) {
            Ok(client::Command::Quit)=>break,
            Ok(client::Command::Help)=>{println!("look | status | mind | map | beliefs [kind] | relationships | messages | commitments | incidents | journal [days]");println!("tell-incident PLAYER KIND DOER TARGET-OR-NONE DAY; then choose an action to send it.");for verb in &content.verbs {println!("{}: {}",verb.name,verb.describe);}println!("Instant acts queue until the next action. JSON Turn input also supports every verb.");}
            Ok(client::Command::Inspect(part))=>show(part,&world)?,
            Ok(client::Command::Journal(days))=>{
                let entries=world.journal(waiting).into_iter().filter(|event|days.is_none_or(|days|event.time.day()>=world.time.day().saturating_sub(days))).collect::<Vec<_>>();
                if json {print_json(&entries)?;} else {println!("{}",reader::journal(&entries,&world));}
            }
            Ok(client::Command::Act(act))=>{draft.push(act);println!("{} acts queued for the next action",draft.len());}
            Ok(client::Command::Action(action))=>{let turn=a2_protocol::Turn{acts:std::mem::take(&mut draft),action};told(&world.submit_external(waiting,turn))?;}
            Ok(client::Command::Turn(mut turn))=>{let mut acts=std::mem::take(&mut draft);acts.append(&mut turn.acts);turn.acts=acts;told(&world.submit_external(waiting,turn))?;}
            Err(error)=>println!("{error}"),
        }
        if let Some(root)=&options.output {save_final(root,&content,&story,Some(&recognise(&story,&world)?.0),options.profile.as_deref(),options.day_cap,u64::try_from(start.elapsed().as_micros())?,peak,weekly.as_mut().expect("saved runs collect weekly state"),&mut world)?;}
    }
    if world.pending_decision().is_none()&&world.time>=until{world.finish_stalled();peak=peak.max(state_bytes(&world));}
    if let Some(root)=&options.output {save_final(root,&content,&story,Some(&recognise(&story,&world)?.0),options.profile.as_deref(),options.day_cap,u64::try_from(start.elapsed().as_micros())?,peak,weekly.as_mut().expect("saved runs collect weekly state"),&mut world)?;}
    println!("{}",a2_sim::world::hex(&world.hash()));Ok(())
}

#[cfg(test)]
mod test_support;

#[cfg(all(test,feature="authoring"))]
mod tests {
    use super::*;

    #[test]
    fn peak_memory_components_capture_the_live_observer_and_capacity_at_the_peak() {
        let mut world=World::new_shared(Arc::new(test_support::content().clone()),Arc::clone(&battle_rules().pack),1);
        let mut peak=PeakState::default();peak.sample(&world);
        assert_eq!(peak.bytes,state_bytes(&world));
        assert_eq!(peak.observer_bytes,0);
        world.enable_tuning_trace().unwrap();world.propagation.push(a2_sim::PropagationRecord::new(SimTime::ZERO,PlayerId(0),a2_sim::state::FactKey {kind:a2_base::ids::FactKindId(0),a:0,b:0},0,a2_base::Permille::ZERO,a2_sim::Source::Observed,0));
        let snapshot=world.snapshot();
        peak.sample(&world);
        assert_eq!(peak.bytes,state_bytes(&world));
        assert_eq!(peak.observer_bytes,a2_sim::memory::observer_allocation_bound(&world));
        assert!(peak.observer_bytes>0);
        assert_eq!(peak.propagation_bytes,world.propagation.allocation_bytes());
        assert_eq!(world.snapshot(),snapshot,"sampling and spare capacity do not change serialized simulation state");
        let old=peak;
        world.finish_tuning_trace();world.propagation.clear();
        peak.sample(&world);
        assert_eq!((peak.bytes,peak.at,peak.propagation_bytes,peak.observer_bytes),(old.bytes,old.at,old.propagation_bytes,old.observer_bytes),"a smaller sample cannot replace the peak's components");
    }

    #[test]
    #[ignore]
    fn capped_campaign_advances_through_raid_planning() {
        let mut options=RunOptions {content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),floors:Some(2),players:Some(200),profile:Some("exercise".into()),..RunOptions::default()};
        exercise::apply_profile(&mut options,true).unwrap();
        let content=compile(&options).unwrap();
        let mut world=World::new_shared(content,Arc::clone(&battle_rules().pack),1);
        world.run_until(SimTime(64021));
        assert_eq!(world.time,SimTime(64021));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn capped_runs_plan_only_against_bosses_on_built_floors() {
        for highest in [1,2] {
            let options=RunOptions {content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),floors:Some(highest),players:Some(1),..RunOptions::default()};
            let content=compile(&options).unwrap();
            assert!(content.runtime.boss_order().iter().all(|id|{let floor=content.runtime.floor_of(content.bosses[id.index()].location);floor>=1&&floor<=highest}),"floor cap {highest} retains a boss outside its built floors");
            let world=World::new_shared(Arc::clone(&content),Arc::clone(&battle_rules().pack),options.seed);
            let observer=world.observe(PlayerId(0));
            let view=a2_sim::view::AgentView::from_observation(&observer);
            let first=a2_sim::agent::standing_boss(&view,&content).unwrap();
            assert_eq!(content.runtime.floor_of(first.location),1);
        }
    }

    #[test]
    fn floorless_fixtures_retain_their_active_bosses() {
        let mut content=test_support::content().clone();
        content.floors.clear();
        content.resolve_runtime().unwrap();
        assert_eq!(content.runtime.boss_order().len(),content.bosses.iter().filter(|boss|!content.is_retired(boss.id)).count());
    }

    #[test]
    fn a_floor_cap_rebuilds_runtime_references_before_worlds_share_the_pack() {
        for players in [None,Some(1000)] {
            let options=RunOptions {content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),floors:Some(1),players,..RunOptions::default()};
            let content=compile(&options).unwrap();
            let world=World::new_shared(Arc::clone(&content),Arc::clone(&battle_rules().pack),options.seed);
            assert_eq!(world.floors.len(),1);
            assert_eq!(world.players.len(),usize::from(players.unwrap_or(content.population.count)));
        }
    }

    #[test]
    fn release_execution_archives_verified_bytes_and_survives_relocation() {
        let source=history_options("release-source");
        let base=source.output.as_ref().unwrap().with_extension("artifact");let moved=base.with_extension("moved");let artifact=base.with_extension("a2");
        for path in [source.output.as_ref().unwrap(),&base,&moved,&artifact] {let _=fs::remove_dir_all(path);}
        let release=load_input(&source).unwrap();release.write_to(&artifact).unwrap();
        let source_run=run(&source).unwrap();
        let artifact_options=RunOptions {release:Some(artifact.clone()),seed:source.seed,day_cap:source.day_cap,output:Some(base.clone()),..Default::default()};
        let retained=load_input(&artifact_options).unwrap();
        fs::write(artifact.join("content.pack"),b"original artifact changed after validation").unwrap();
        let candidate=run_with_release_progress(&artifact_options,&retained,false).unwrap();
        assert_eq!(source_run.world.hash(),candidate.world.hash());
        assert_eq!(source_run.world.content_fp,candidate.world.content_fp);assert_eq!(source_run.world.battle_fp,candidate.world.battle_fp);
        for role in a2_release::PayloadRole::ALL {assert_eq!(fs::read(source.output.as_ref().unwrap().join("release").join(role.filename())).unwrap(),fs::read(base.join("release").join(role.filename())).unwrap());}
        assert!(!base.join("content.pack").exists(),"release is the sole pack location");
        fs::rename(&base,&moved).unwrap();fs::remove_dir_all(&artifact).unwrap();
        let saved=storage::load(&moved).unwrap();assert_eq!(saved.release.release_id,release.id());
        assert_eq!(replay(&saved,None,saved.world.time).unwrap().hash(),saved.world.hash());
        #[cfg(feature="presentation")]
        assert!(!a2_worldlab::report::render(&saved).is_empty());
        for path in [source.output.as_ref().unwrap(),&moved] {fs::remove_dir_all(path).unwrap();}
    }

    #[test]
    fn release_presentation_changes_identity_without_changing_causal_records() {
        let baseline_options=history_options("presentation-baseline");
        let baseline_root=baseline_options.output.as_ref().unwrap();let changed_root=baseline_root.with_extension("changed");let copied=baseline_root.with_extension("source");
        for path in [baseline_root,&changed_root,&copied] {let _=fs::remove_dir_all(path);}
        fn copy_content(source:&Path,destination:&Path) {
            fs::create_dir(destination).unwrap();
            for entry in fs::read_dir(source).unwrap() {
                let entry=entry.unwrap();let target=destination.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {copy_content(&entry.path(),&target);} else {fs::copy(entry.path(),target).unwrap();}
            }
        }
        copy_content(&baseline_options.content,&copied);
        let words_path=copied.join("rules/telling/chronicle.kdl");let words=fs::read_to_string(&words_path).unwrap();
        let changed_words=words.replacen("{who} died in {loc} from {cause}","{who} passed away in {loc} from {cause}",1);
        assert_ne!(words,changed_words);fs::write(words_path,changed_words).unwrap();
        let changed_options=RunOptions {content:copied.clone(),output:Some(changed_root.clone()),..baseline_options.clone()};
        let baseline=load_input(&baseline_options).unwrap();let changed=load_input(&changed_options).unwrap();
        assert_ne!(baseline.id(),changed.id());assert_ne!(baseline.build_inputs().identity().unwrap(),changed.build_inputs().identity().unwrap());
        for role in [a2_release::PayloadRole::World,a2_release::PayloadRole::Battle,a2_release::PayloadRole::Narration,a2_release::PayloadRole::Story,a2_release::PayloadRole::Codex] {assert_eq!(baseline.payload_bytes(role),changed.payload_bytes(role));}
        assert_ne!(baseline.payload_bytes(a2_release::PayloadRole::Telling),changed.payload_bytes(a2_release::PayloadRole::Telling));
        let first=run_with_release_progress(&baseline_options,&baseline,false).unwrap();let second=run_with_release_progress(&changed_options,&changed,false).unwrap();
        assert_eq!(first.world.content_fp,second.world.content_fp);assert_eq!(first.world.battle_fp,second.world.battle_fp);assert_eq!(first.world.hash(),second.world.hash());
        for name in ["snapshots/d000.bin","snapshots/final.bin","chronicle.bin","fights.bin","propagation.bin","story-log.bin","weekly.bin","inputs.log"] {assert_eq!(fs::read(baseline_root.join(name)).unwrap(),fs::read(changed_root.join(name)).unwrap(),"{name}");}
        for path in [baseline_root,&changed_root,&copied] {fs::remove_dir_all(path).unwrap();}
    }

    #[test]
    fn moved_release_run_replays_its_actual_external_input() {
        let options=history_options("release-input");let root=options.output.as_ref().unwrap();let moved=root.with_extension("moved");
        for path in [root,&moved] {let _=fs::remove_dir_all(path);}
        let release=load_input(&options).unwrap();let packs=release.packs();
        let mut world=World::new_shared(packs.content().clone(),packs.battle().clone(),options.seed).told_in(packs.telling().clone());
        world.setup_external(PlayerId(0),0).unwrap();storage::create_release(root,&release,&world).unwrap();
        let mut weekly=weekly::Writer::resume(root,&world).unwrap();let mut peak=state_bytes(&world);
        let until=cap_time(options.day_cap).unwrap();advance_play(&mut world,until,Some(root),Some(&mut weekly),&mut peak).unwrap();
        let pending=world.pending_decision().expect("external player reaches a decision").player;
        let _=world.submit_external(pending,a2_protocol::Turn {acts:Vec::new(),action:a2_protocol::Action::Wait {minutes:60}});
        advance_play(&mut world,until,Some(root),Some(&mut weekly),&mut peak).unwrap();
        assert_eq!(world.input_log.len(),1);
        let recognised=recognise(packs.story(),&world).unwrap().0;
        save_final(root,packs.content(),packs.story(),Some(&recognised),None,options.day_cap,0,peak,&mut weekly,&mut world).unwrap();
        fs::rename(root,&moved).unwrap();let saved=storage::load(&moved).unwrap();
        assert_eq!(saved.inputs,world.input_log);assert_eq!(saved.release.scenario.external_players,vec![0]);
        assert_eq!(replay(&saved,None,saved.world.time).unwrap().hash(),world.hash());
        fs::remove_dir_all(moved).unwrap();
    }

    fn run_with_content(options:&RunOptions,content:&Arc<Content>,battle:&BattleRules)->Result<MeasuredRun> {run_with_content_progress(options,content,battle,&story_pack(content),false)}
    fn story_pack(content:&Content)->a2_story::StoryPack {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        a2_cardinal::story::compile(&root,&[],content).unwrap()
    }

    /// The shipped battle rules and narration, compiled once for the tests that run real worlds.
    pub(super) fn battle_rules()->&'static BattleRules {
        static RULES:std::sync::OnceLock<BattleRules>=std::sync::OnceLock::new();
        RULES.get_or_init(||{
            let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let pack=a2_cardinal::battle::compile_battle_unlocked(&root.join("content")).unwrap().0;
            let text=a2_cardinal::battle::text::compile_text_unlocked(&root.join("content"),&pack).unwrap().0;
            BattleRules {pack:Arc::new(pack),text}
        })
    }
    fn history_options(name:&str)->RunOptions {
        let tree=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        RunOptions {chronicle:a2_sim::world::ChronicleKeeping::Whole,release:None,development_variant:None,seed:42,content:tree.clone(),battle_content:tree.clone(),battle_text:tree,players:Some(6),day_cap:1,output:Some(std::env::temp_dir().join(format!("a2-{name}-{}",std::process::id()))),..Default::default()}
    }
    #[test]
    fn a_saved_barrier_run_verifies_in_its_recorded_mode() {
        let options=RunOptions {barrier:true,chronicle:SEALED_RUN,day_cap:2,..history_options("barrier-verify")};
        let root=options.output.as_ref().unwrap();
        #[cfg(feature="presentation")]
        let page=WorldPage::Skip;
        #[cfg(not(feature="presentation"))]
        let page=WorldPage::default();
        assert_eq!(run_world_with_progress(&options,false,page).unwrap(),*root);
        assert!(!root.join("history.html").exists());
        let saved=storage::load(root).unwrap();
        assert_eq!(saved.meta.run_mode,a2_sim::barrier::RunMode::Barrier);
        assert!(saved.world.barrier_enabled());
        assert_eq!(saved.world.barrier_workers(),1);
        assert!(tuning::read(&saved).unwrap().is_none());
        execute(Cmd::Verify {run:root.clone()}).unwrap();
        #[cfg(feature="presentation")]
        assert!(a2_worldlab::decisions::keep(&saved).unwrap_err().to_string().contains("barrier"));
        #[cfg(feature="presentation")]
        assert!(a2_worldlab::decisions::for_page(&saved).unwrap_err().to_string().contains("barrier"));
        assert!(trace(&saved,PlayerId(0),SimTime(0),saved.world.time).unwrap_err().to_string().contains("barrier"));
        #[cfg(feature="presentation")]
        assert!(a2_worldlab::decisions::trace((*saved.world).clone(),&[],&[],saved.world.time).unwrap_err().to_string().contains("barrier"));
        fs::remove_dir_all(root).unwrap();
    }
    #[cfg(feature="presentation")]
    #[test]
    fn default_world_history_preserves_recorded_reasons_without_replaying_choices() {
        let options=history_options("default-history");let root=options.output.as_ref().unwrap();
        let page=run_world_with_progress(&options,false,WorldPage::Render).unwrap();
        assert!(!a2_worldlab::decisions::path(root).exists());
        let saved=storage::load(root).unwrap();assert!(saved.decisions.is_empty());
        let recorded=a2_analysis::chronicle_storage::decode(&fs::read(root.join("chronicle.bin")).unwrap(),&saved.content.fingerprint()).unwrap();
        assert!(saved.world.chronicle.iter().eq(recorded.iter()));
        assert!(recorded.iter().any(|event|!event.reasons.is_empty()),"native decisions retain their reasons");
        let original=fs::read(&page).unwrap();
        let offline=root.join("offline.html");
        execute(Cmd::History {run:root.clone(),output:Some(offline.clone()),assets:None,retell:Retell::default(),no_decisions:true}).unwrap();
        assert_eq!(fs::read(offline).unwrap(),original,"offline history uses stored causes and reasons");
        // The notice belongs to the sheets of decisions and deaths that are partial for it, not to every tab's front page.
        let page=String::from_utf8(original).unwrap();
        let fronts:Vec<&str>=page.split("<main class=\"front\">").skip(1).map(|front|front.split("</main>").next().unwrap()).collect();
        assert!(!fronts.is_empty(),"every tab has a front page");
        assert!(fronts.iter().all(|front|!front.contains("saved without the scoring of its decisions")),"a front page does not carry the notice");
        assert!(!a2_worldlab::decisions::path(root).exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[cfg(feature="allocation-audit")]
    #[test]
    fn planning_a_barrier_changes_nothing_the_run_does() {
        let options=RunOptions {output:None,day_cap:2,players:Some(40),..history_options("barrier-plan")};
        let plain=run(&options).unwrap().world.hash();
        let (planned,plan)=a2_allocation_audit::barrier::plan_barrier(&[2,4],a2_base::time::MINUTES_PER_DAY,||run(&options).unwrap());
        assert_eq!(planned.world.hash(),plain);
        assert!(plan.minutes>0&&plan.company_nanos>0&&plan.company_nanos<=plan.window_nanos);
        assert!(plan.bounds.iter().all(|bound|bound.slowest_nanos<=plan.company_nanos&&bound.slowest_nanos*bound.workers as u64>=plan.company_nanos));
        assert!(plan.touches.iter().any(|touch|touch.file.ends_with(".rs")&&touch.count>0),"a plan finds where a company reaches outside itself");
        let (counted,census)=a2_sim::barrier::take_census(||run(&options).unwrap());
        assert_eq!(counted.world.hash(),plain);
        assert!(census.units>0&&census.fields.get("players").is_some_and(|units|*units>0),"a census sees companies change their own people");
        assert!(census.rehearsal.units>0&&census.rehearsal.differed.is_empty(),"a company unit run on a company's copy ends as the world does: {:?}",census.rehearsal.differed);
        assert_eq!(census.rehearsal.units,census.units,"every company unit, including wake completion, is rehearsed");
    }
    #[cfg(feature="presentation")]
    #[test]
    fn a_world_saved_without_its_page_renders_the_same_page_in_a_separate_history() {
        let rendered=history_options("page-in-process");let skipped=history_options("page-separately");
        let (rendered_root,skipped_root)=(rendered.output.clone().unwrap(),skipped.output.clone().unwrap());
        let page=run_world_with_progress(&rendered,false,WorldPage::Render).unwrap();
        assert_eq!(run_world_with_progress(&skipped,false,WorldPage::Skip).unwrap(),skipped_root);
        assert!(!skipped_root.join("history.html").exists());
        execute(Cmd::History {run:skipped_root.clone(),output:None,assets:None,retell:Retell::default(),no_decisions:true}).unwrap();
        assert_eq!(fs::read(skipped_root.join("history.html")).unwrap(),fs::read(page).unwrap());
        fs::remove_dir_all(rendered_root).unwrap();fs::remove_dir_all(skipped_root).unwrap();
    }
    #[cfg(feature="presentation")]
    #[test]
    fn keep_decisions_persists_scores_and_rewrites_history_without_changing_the_run() {
        let options=history_options("keep-decisions");let root=options.output.as_ref().unwrap();
        let page=run_world_with_progress(&options,false,WorldPage::Render).unwrap();
        let before=storage::load(root).unwrap();fs::write(&page,b"stale report").unwrap();
        execute(Cmd::KeepDecisions {run:root.clone()}).unwrap();
        #[cfg(feature="presentation")]
        assert!(a2_worldlab::decisions::path(root).exists());
        let after=storage::load(root).unwrap();
        assert!(after.decisions.iter().any(|decision|!decision.options.is_empty()),"requested scoring keeps the choices considered");
        assert_eq!(after.world.hash(),before.world.hash());assert_eq!(after.world.chronicle,before.world.chronicle);
        assert_eq!(String::from_utf8(fs::read(&page).unwrap()).unwrap(),a2_worldlab::report::render(&after),"keeping decisions rewrites a stale history with the saved run and scores");
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn saved_external_run_replays_rejections_slots_and_pending_final_decision() {
        use a2_base::ids::LocationId;
        use a2_protocol::{Action,Turn};
        let content=test_support::content().clone();
        let rules=battle_rules();
        let mut world=test_support::told_world(&content,&rules.pack,42);
        world.setup_external(PlayerId(0),7).unwrap();
        let root=std::env::temp_dir().join(format!("a2-external-run-test-{}",std::process::id()));
        let story=story_pack(&content);
        test_support::create(&root,&content,&rules.pack,&rules.text,&story,&a2_content::codex::CodexPack {world_fingerprint:content.fingerprint(),lore:Default::default()},&world).unwrap();
        let mut weekly=weekly::Writer::resume(&root,&world).unwrap();
        world.run_until(SimTime(60));
        let rejected=world.submit_external(PlayerId(0),Turn {acts:vec![],action:Action::Travel {to:LocationId(u16::MAX)}});
        assert!(rejected.action_failure.is_some());
        assert_eq!(world.pending_decision().unwrap().attempt,1);
        let accepted=world.submit_external(PlayerId(0),Turn {acts:vec![],action:Action::Wait {minutes:60}});
        assert!(accepted.action_failure.is_none());
        world.run_until(SimTime(60));
        assert!(world.pending_decision().is_some());
        save_final(&root,&content,&story,Some(&recognise(&story,&world).unwrap().0),None,1,0,state_bytes(&world),&mut weekly,&mut world).unwrap();
        let first_series=weekly::read(&root,&world,&world.hash()).unwrap();
        let rejected=world.submit_external(PlayerId(0),Turn {acts:vec![],action:Action::Travel {to:LocationId(u16::MAX)}});assert!(rejected.action_failure.is_some());
        save_final(&root,&content,&story,Some(&recognise(&story,&world).unwrap().0),None,1,0,state_bytes(&world),&mut weekly,&mut world).unwrap();
        assert_eq!(storage::load(&root).unwrap().world.hash(),world.hash());
        let changed_series=weekly::read(&root,&world,&world.hash()).unwrap();assert_eq!(changed_series.samples.len(),first_series.samples.len(),"same-minute rejected inputs must not add weekly history");
        let mut saved=storage::load(&root).unwrap();
        let replayed=replay(&saved,None,world.time).unwrap();
        assert_eq!(replayed.hash(),world.hash());
        assert_eq!(replayed.players[0].controller,a2_sim::state::Controller::External(7));
        saved.inputs[0].attempt=1;
        assert!(replay(&saved,None,world.time).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn external_group_death_preserves_survivor_decisions_at_the_final_boundary() {
        use a2_base::ids::PartyId;
        use a2_sim::state::{Party,PendingDecision};
        use a2_protocol::{Action,Turn};
        let mut content=test_support::content().clone();
        content.population.count=2;
        let location=content.locations.iter().find(|location|location.kind==a2_content::LocationKind::Field).unwrap().id;
        // Three at once: the one who went in all but dead falls, and the other leaves at the first scratch.
        let table=content.locations[location.index()].encounter_table.unwrap();
        content.encounter_tables[table.index()].groups.truncate(1);content.encounter_tables[table.index()].groups[0].count=3;
        let mut world=World::new(&content,&battle_rules().pack,0);world.setup_external(PlayerId(0),0).unwrap();world.queue.clear();
        world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],pending_members:vec![],active:true,suspended:false,hunts:0,loot_cursor:0});
        for player in &mut world.players {player.party=Some(PartyId(0));player.body.location=location;player.policy.retreat_below=a2_base::Permille::ZERO;player.apothecary.belt.clear();}
        world.players[0].body.hp=1;world.players[0].policy.encounters=a2_protocol::EncounterPolicy::AlwaysFight;world.players[1].body.level=4;world.players[1].body.hp_max=360;world.players[1].body.hp=360;world.players[1].policy.retreat_below=a2_base::Permille::new(990);
        world.pending=Some(PendingDecision {player:PlayerId(0),seq:0,attempt:0});
        assert!(world.submit_external(PlayerId(0),Turn {acts:vec![],action:Action::Hunt {hours:1}}).action_failure.is_none());
        let before_completion=world.clone();world.advance_until_external();
        assert!(!world.players[0].is_alive());assert!(world.players[1].is_alive());assert!(world.ended.is_none());assert_eq!(world.decision_queue,vec![PlayerId(1)]);
        let story=story_pack(&content);let story_program=story.program().unwrap();
        let saved=SavedRun {release:crate::test_support::binding(),decisions:Vec::new(),root:PathBuf::new(),meta:RunMeta {run_mode:a2_sim::barrier::RunMode::Serial,format:storage::RUN_FORMAT,seed:0,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:storage::code_identity().unwrap(),players:2,day_cap:365,end_reason:"external-dead".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()},content,battle:(*world.battle).clone(),text:battle_rules().text.clone(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,story_program,recognised:Default::default(),inputs:world.input_log.clone(),floors:Vec::new(),world:world.clone().into()};
        let mut replayed=before_completion.clone();advance_replay_boundary(&mut replayed,&saved,world.time,true);
        assert_eq!(replayed.hash(),world.hash(),"external driver stops before same-minute survivor decisions");
        let mut historical=before_completion;advance_replay_boundary(&mut historical,&saved,world.time,false);
        assert_ne!(historical.hash(),world.hash(),"bounded historical views include remaining work at that minute");
    }
    #[test]
    fn actual_declined_party_invitation_is_remembered_by_its_proposer() {
        use a2_protocol::{Act,Action,Proposal,Turn};
        let content=test_support::content().clone();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let proposed=world.apply(PlayerId(0),Turn {acts:vec![Act::Propose {to:PlayerId(1),proposal:Proposal::PartyInvite,via:None}],action:Action::Wait {minutes:360}});
        assert!(proposed.act_failures.is_empty());assert!(proposed.action_failure.is_none());
        let commitment=world.standing.commitments.last().unwrap().id;
        let message=world.players[1].standing.inbox.last().copied().unwrap();
        let refused=world.apply(PlayerId(1),Turn {acts:vec![Act::Reply {message,accept:false}],action:Action::Wait {minutes:360}});
        assert!(refused.act_failures.is_empty());assert!(refused.action_failure.is_none());
        let event=world.chronicle.iter().find(|event|event.commitment==Some(commitment)&&content.chronicle_kinds[event.kind.index()].name=="commitment-refused").unwrap();
        let memory_kind=content.memory_kinds.iter().find(|kind|kind.name=="refused-my-proposal").unwrap().id;
        let edge=world.players[0].relations.iter().find(|edge|edge.to==PlayerId(1)).unwrap();
        assert!(edge.memories.iter().any(|memory|memory.kind==memory_kind&&memory.event==event.id&&memory.commitment==Some(commitment)),"the proposer must retain who refused the invitation and its actual refusal event");
        let restored=World::restore(&content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap();
        assert_eq!(restored.players[0].relations.iter().find(|edge|edge.to==PlayerId(1)).unwrap().memories,edge.memories);
    }
    #[test]
    fn observations_carry_every_trait_of_the_population() {
        let content=test_support::content().clone();
        let world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let actual:BTreeSet<_>=world.observe(PlayerId(0)).mind.traits.iter().map(|trait_|trait_.kind).collect();
        let expected:BTreeSet<_>=content.population.trait_ranges.iter().map(|(kind,_,_,_)|*kind).collect();
        assert_eq!(actual,expected,"an observation holds every trait the pack defines");
    }
    #[test]
    fn concurrent_batch_preserves_requested_seed_order_and_serial_world_hashes() {
        let root=std::env::temp_dir().join(format!("a2-batch-order-{}",std::process::id()));
        let options=RunOptions {chronicle:a2_sim::world::ChronicleKeeping::Whole,release:None,development_variant:None,seed:1,content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),players:Some(6),floors:None,battle_content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),battle_text:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),overlay:vec![],day_cap:1,output:Some(root.clone()),profile:None,profile_digest:None,barrier:false};
        batch("42,1",&options,BatchScope::Full).unwrap();let rows=read_rows(&root).unwrap();
        assert_eq!(rows.iter().map(|row|row.seed).collect::<Vec<_>>(),vec![42,1]);
        let content=compile(&options).unwrap();
        for row in rows {let mut world=World::new(&content,&battle_rules().pack,row.seed);world.run_until(cap_time(1).unwrap());world.finish_stalled();assert_eq!(row.final_hash,a2_sim::world::hex(&world.hash()));}
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn no_more_seeds_measure_at_once_than_there_are_slots() {
        use std::sync::atomic::{AtomicUsize,Ordering};
        let (slots,measuring,most)=(MeasuringSlots::new(2),AtomicUsize::new(0),AtomicUsize::new(0));
        std::thread::scope(|scope|for _ in 0..8 {scope.spawn(||{
            let _slot=slots.take();
            most.fetch_max(measuring.fetch_add(1,Ordering::SeqCst)+1,Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(20));
            measuring.fetch_sub(1,Ordering::SeqCst);
        });});
        assert_eq!(most.load(Ordering::SeqCst),2);
    }
    #[test]
    fn progression_screen_preserves_sealed_run_identity_and_common_metrics() {
        let root=std::env::temp_dir().join(format!("a2-progression-screen-{}",std::process::id()));
        let shipped=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let options=|output|RunOptions {content:shipped.clone(),players:Some(6),battle_content:shipped.clone(),
            battle_text:shipped.clone(),day_cap:4,chronicle:SEALED_RUN,output:Some(output),..RunOptions::default()};
        let Cmd::Batch {scope,..}=command(&["batch"]) else {panic!("not batch")};
        batch("42",&options(root.join("fast")),scope).unwrap();
        assert!(!root.join("fast/s42").exists());
        let fast=read_rows(&root.join("fast")).unwrap().pop().unwrap();
        assert!(fast.patterns.is_empty());
        batch("42",&options(root.join("full")),BatchScope::Screen(ScreenMetrics::Full)).unwrap();
        let full=read_rows(&root.join("full")).unwrap().pop().unwrap();
        assert_eq!(fast.final_hash,full.final_hash);
        assert_eq!(fast.invariant_error,None);
        assert_eq!(fast.metrics.values["screen.progression"],1);
        assert!(fast.metrics.unavailable.iter().any(|name|name=="story.recognition_micros"));
        for (name,value) in &fast.metrics.values {
            if name!="screen.progression" {assert_eq!(full.metrics.values.get(name),Some(value),"{name}");}
        }
        assert!(!fast.metrics.values.contains_key("narration.kept_fights"));
        assert!(full.metrics.values.contains_key("narration.kept_fights"));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_screen_measures_what_a_saved_batch_does_and_saves_no_runs() {
        let root=std::env::temp_dir().join(format!("a2-batch-screen-{}",std::process::id()));
        let shipped=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let options=|output:PathBuf|RunOptions {seed:1,content:shipped.clone(),players:Some(6),battle_content:shipped.clone(),battle_text:shipped.clone(),day_cap:2,output:Some(output),..RunOptions::default()};
        batch("1,2",&options(root.join("saved")),BatchScope::MetricsOnly).unwrap();
        batch("1,2",&options(root.join("screen")),BatchScope::Screen(ScreenMetrics::Full)).unwrap();
        assert!(!root.join("screen/s1").exists()&&!root.join("screen/s2").exists());
        let complete:serde_json::Value=serde_json::from_slice(&fs::read(root.join("screen/complete.json")).unwrap()).unwrap();
        assert_eq!(complete["valid"],2);
        assert_eq!(read_rows(&root.join("screen")).unwrap().iter().map(|row|row.seed).collect::<Vec<_>>(),[1,2]);
        assert_eq!(fs::read_to_string(root.join("screen/metrics.csv")).unwrap().lines().skip(1).map(|line|line.split_once(',').unwrap().0).collect::<Vec<_>>(),["1","2"]);
        let observed=|name:&str|experiments::timing_metric(name)||name=="day100_ns_per_decision"||name.starts_with("peak_allocation_bound")||name.starts_with("allocation.total.")||name=="allocations_per_decision";
        for (saved,screened) in read_rows(&root.join("saved")).unwrap().into_iter().zip(read_rows(&root.join("screen")).unwrap()) {
            assert_eq!((saved.seed,&saved.final_hash,&saved.invariant_error),(screened.seed,&screened.final_hash,&screened.invariant_error));
            let kept=|row:&BatchRow|row.metrics.values.iter().filter(|(name,_)|!observed(name)).map(|(name,value)|(name.clone(),*value)).collect::<BTreeMap<_,_>>();
            assert_eq!(kept(&saved),kept(&screened));
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[cfg(feature="allocation-audit")]
    #[test]
    fn allocation_measurement_preserves_hash_and_excludes_persistence() {
        let content=Arc::new(test_support::content().clone());
        // The tree is named by path, as the other tests here do: they run from the crate directory.
        let shipped=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let options=RunOptions {seed:42,day_cap:1,content:shipped.clone(),battle_content:shipped.clone(),battle_text:shipped,..RunOptions::default()};
        let measured=run_with_content(&options,&content,battle_rules()).unwrap();
        let mut ordinary=World::new_shared(Arc::clone(&content),Arc::clone(&battle_rules().pack),options.seed);
        ordinary.run_until(cap_time(options.day_cap).unwrap());ordinary.finish_stalled();
        assert_eq!(measured.world.hash(),ordinary.hash());
        let metrics=run_metrics(&measured).unwrap();let counts=measured.allocations;
        assert!(counts.total.allocations>0);
        assert_eq!(counts.decisions.invocations,u64::try_from(metrics.values["decision_count"]).unwrap());
        assert_eq!(counts.fights.invocations,u64::from(measured.world.fight_count));
        assert_eq!(metrics.values["allocation.total.requests"],i64::try_from(counts.total.allocation_requests()).unwrap());
        assert_eq!(metrics.values["allocations_per_decision"],a2_base::fixed::mul_div(i64::try_from(counts.total.allocation_requests()).unwrap(),1,metrics.values["decision_count"]));
        for phase in [counts.views,counts.reviews,counts.offers,counts.decisions,counts.fights] {
            assert!(phase.gross.allocation_requests()<=counts.total.allocation_requests());
            assert!(phase.exclusive.allocation_requests()<=phase.gross.allocation_requests());
            assert!(phase.exclusive_nanos<=phase.elapsed_nanos);
        }
        let root=std::env::temp_dir().join(format!("a2-allocation-persistence-{}",std::process::id()));
        let stored=run_with_content(&RunOptions {output:Some(root.clone()),..options},&content,battle_rules()).unwrap();
        assert_eq!(stored.world.hash(),measured.world.hash());
        for (name,with,without) in [("views",stored.allocations.views,counts.views),("reviews",stored.allocations.reviews,counts.reviews),("offers",stored.allocations.offers,counts.offers),("decisions",stored.allocations.decisions,counts.decisions),("fights",stored.allocations.fights,counts.fights)] {
            assert_eq!(with.invocations,without.invocations,"{name} invocations");assert_eq!(with.gross,without.gross,"{name} gross");assert_eq!(with.exclusive,without.exclusive,"{name} exclusive");
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn benchmark_retains_cap_population_and_complete_metrics() {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.work/tmp").join(format!("a2-benchmark-metrics-{}",std::process::id()));
        fs::create_dir_all(root.parent().unwrap()).unwrap();
        let content=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        bench("6",&content,1,&root).unwrap();bench("7",&content,1,&root).unwrap();
        let rows:Vec<BenchRow>=serde_json::from_slice(&fs::read(&root).unwrap()).unwrap();
        assert_eq!(rows.iter().map(|row|(row.players,row.day_cap)).collect::<Vec<_>>(),vec![(6,1),(7,1)]);
        assert!(rows.iter().all(|row|row.metrics.values.contains_key("decision_count")&&row.metrics.values.contains_key("ns_per_decision")));
        assert!(rows.iter().all(|row|row.allocation_audit==cfg!(feature="allocation-audit")));
        assert!(rows.iter().all(|row|row.content_pack_fingerprint.as_ref().is_some_and(|value|value.len()==64)&&row.battle_content_fingerprint.as_ref().is_some_and(|value|value.len()==64)));
        let mut old_row=serde_json::to_value(&rows[0]).unwrap();
        let old_object=old_row.as_object_mut().unwrap();
        old_object.remove("content_pack_fingerprint");
        old_object.remove("battle_content_fingerprint");
        let old:BenchRow=serde_json::from_value(old_row).unwrap();
        assert!(old.content_pack_fingerprint.is_none()&&old.battle_content_fingerprint.is_none());
        let retained=serde_json::to_value(old).unwrap();
        assert!(retained.get("content_pack_fingerprint").is_none()&&retained.get("battle_content_fingerprint").is_none());
        fs::remove_file(root).unwrap();
    }
    #[test]
    fn duplicate_batch_seeds_fail_before_creating_run_outputs() {
        let root=std::env::temp_dir().join(format!("a2-batch-duplicates-{}",std::process::id()));
        let options=RunOptions {chronicle:a2_sim::world::ChronicleKeeping::Whole,release:None,development_variant:None,seed:1,content:"unused".into(),players:None,floors:None,battle_content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),battle_text:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),overlay:vec![],day_cap:1,output:Some(root.clone()),profile:None,profile_digest:None,barrier:false};
        assert!(batch("1,1",&options,BatchScope::Full).unwrap_err().to_string().contains("duplicate seed 1"));assert!(!root.exists());
    }
    #[cfg(feature="presentation")]
    #[test]
    fn world_writes_history_from_one_completed_saved_simulation() {
        let root=std::env::temp_dir().join(format!("a2-history-pipeline-{}",std::process::id()));
        let options=RunOptions {chronicle:a2_sim::world::ChronicleKeeping::Whole,release:None,development_variant:None,seed:2,content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),players:Some(6),floors:None,battle_content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),battle_text:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),overlay:vec![],day_cap:2,output:Some(root.clone()),profile:None,profile_digest:None,barrier:false};
        let path=run_world_with_progress(&options,false,WorldPage::Render).unwrap();let saved=storage::load(&root).unwrap();
        let evidence=tuning::read(&saved).unwrap().expect("saved native runs retain passive tuning evidence");
        assert!(!evidence.events.is_empty());
        assert_eq!(tuning::learning(&saved.world,Some(&evidence)).unwrap()["available"],true);
        assert_eq!(path,root.join("history.html"));
        assert_eq!(fs::read_to_string(path).unwrap(),a2_worldlab::report::render(&saved));
        assert_eq!(saved.world.ended,Some(a2_sim::state::EndReason::Stalled));
        assert_eq!(saved.world.chronicle.iter().filter(|event|saved.content.chronicle_kinds[event.kind.index()].name=="run-ended").count(),1);
        assert_eq!(saved.meta.final_hash,a2_sim::world::hex(&saved.world.hash()));
        let fights:Vec<a2_sim::bridge::FightRecord>=storage::read_binary(&root.join("fights.bin")).unwrap();
        assert_eq!(fights,*saved.world.fights);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn replay_is_trusted_only_where_it_arrives_at_the_recorded_state() {
        let root=std::env::temp_dir().join(format!("a2-reproduction-guard-{}",std::process::id()));
        let options=RunOptions {chronicle:a2_sim::world::ChronicleKeeping::Whole,release:None,development_variant:None,seed:4,content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),players:Some(6),floors:None,battle_content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),battle_text:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),overlay:vec![],day_cap:3,output:Some(root.clone()),profile:None,profile_digest:None,barrier:false};
        let _=run(&options).unwrap();let saved=storage::load(&root).unwrap();
        // Inside a recorded day, up to its stored boundary; and through to the final state.
        require_reproduction(&saved,SimTime(1500),SimTime(2000)).unwrap();
        require_reproduction(&saved,SimTime(1500),SimTime(2880)).unwrap();
        require_reproduction(&saved,SimTime(3000),saved.world.time).unwrap();
        // A stored boundary this build cannot arrive at: what an executable that behaves
        // otherwise would meet. Anything replayed across it is refused, and nothing before it.
        storage::write_snapshot(&root.join("snapshots/d001.bin"),&replay(&saved,Some(SimTime(1440)),SimTime(1440)).unwrap()).unwrap();
        let boundary=root.join("snapshots/d002.bin");
        let mut recorded=replay(&saved,Some(SimTime(2880)),SimTime(2880)).unwrap();
        recorded.players[0].nerve.stress+=1;storage::write_snapshot(&boundary,&recorded).unwrap();
        let refused=require_reproduction(&saved,SimTime(1500),SimTime(2000)).unwrap_err().to_string();
        assert!(refused.contains("does not reproduce the recorded run between minute 1500 and minute 2880"),"{refused}");
        require_reproduction(&saved,SimTime(100),SimTime(1440)).unwrap();
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[cfg(feature="memory-audit")]
    fn memory_audit_replays_exact_saved_world_and_writes_separate_peak_evidence() {
        let root=std::env::temp_dir().join(format!("a2-memory-audit-cli-{}",std::process::id()));
        let options=RunOptions {chronicle:a2_sim::world::ChronicleKeeping::Whole,release:None,development_variant:None,seed:3,content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),players:Some(12),floors:None,battle_content:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),battle_text:Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content"),overlay:vec![],day_cap:2,output:Some(root.clone()),profile:None,profile_digest:None,barrier:false};
        let normal=run(&options).unwrap();let original=fs::read(root.join("meta.json")).unwrap();
        let saved=storage::load(&root).unwrap();
        let (replayed,audited)=audit_saved_memory(&saved).unwrap();
        assert_eq!(a2_sim::memory::state_allocation_breakdown(&replayed).content_bytes,a2_sim::memory::state_allocation_breakdown(&normal.world).content_bytes,"the audit must retain the same release pack backing as the saved execution");
        assert!(audited.peak_bytes>=normal.peak_state.bytes,"audit peak {} must cover saved daily sample {}",audited.peak_bytes,normal.peak_state.bytes);
        assert!(!normal.world.fights.is_empty());
        assert_eq!(state_bytes(&replayed),state_bytes(&normal.world),"checkpoint validation must retain the same resident cache backing");
        let refused=audit_memory(&root).unwrap_err().to_string();
        assert!(refused.contains(&format!("memory audit peak {} exceeds {} bytes per player",audited.peak_bytes,MEMORY_GATE_BYTES_PER_PLAYER)),"{refused}");
        let saved=storage::load(&root).unwrap();
        let audit:serde_json::Value=serde_json::from_slice(&fs::read(root.join("memory-audit-diagnostic.json")).unwrap()).unwrap();
        assert!(!root.join("memory-audit.json").exists());
        assert_eq!(audit["final_hash"],saved.meta.final_hash);assert_eq!(audit["code"],saved.meta.code);
        assert_eq!(audit["auditor_code"],storage::code_identity().unwrap());
        assert_eq!(audit["peak_acceptance"],"measured");assert!(audit.get("below_gate_per_player").is_none());
        assert!(!audit["observed_below_gate_per_player"].as_bool().unwrap());
        assert_eq!(audit["peak_bytes"].as_u64().unwrap(),audited.peak_bytes);assert!(audit["checkpoints"].as_u64().unwrap()>2);
        assert_eq!(fs::read(root.join("meta.json")).unwrap(),original);
        fs::write(root.join("memory-audit.json"),b"stale certificate").unwrap();
        fs::write(root.join("peak-state-bytes.txt"),u64::MAX.to_string()).unwrap();
        assert!(audit_memory(&root).unwrap_err().to_string().contains("is below saved sampled bound"));
        assert!(!root.join("memory-audit.json").exists());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn real_pack_multi_seed_checkpoints_preserve_invariants_and_snapshot_continuations() {
        use a2_sim::state::OStatus;
        let content=test_support::content();
        // The seeds are separate worlds over the same pack, so they play side by side.
        std::thread::scope(|scope| {
            let seeds:Vec<_>=(0..4).map(|seed| scope.spawn(move || {
                let mut seed_content=content.clone();
                // A full population exercises overlapping invitations that sparse runs miss.
                if seed==1 {seed_content.population.count=100;}
                let mut world=World::new(&seed_content,&battle_rules().pack,seed);
                let mut restored=World::restore(&seed_content,&battle_rules().pack,&world.snapshot()).unwrap();
                for day in 1..=3 {
                    let until=SimTime(day*1440);world.run_until(until);restored.run_until(until);
                    world.validate_invariants().unwrap();restored.validate_invariants().unwrap();
                    assert_eq!(world.hash(),restored.hash(),"seed {seed} checkpoint {day}");
                    restored=World::restore(&seed_content,&battle_rules().pack,&world.snapshot()).unwrap();
                    assert_eq!(world.hash(),restored.hash(),"seed {seed} restored checkpoint {day}");
                }
                world.finish_stalled();world.validate_invariants().unwrap();
                assert!(world.standing.commitments.iter().all(|commitment|commitment.obligations.iter().all(|obligation|obligation.status!=OStatus::Pending)));
            })).collect();
            for seed in seeds {if let Err(panic)=seed.join() {std::panic::resume_unwind(panic);}}
        });
    }
    /// Exact daily fixture boundaries exercise floor completions inside arbitrary days;
    /// production runs retain weekly checkpoints and replay intervening days.
    fn run_days(root:&Path,world:&mut World,day_cap:u32) {
        let mut weekly=weekly::Writer::resume(root,world).unwrap();
        for day in 1..=day_cap {
            world.run_until(SimTime(day*1440));storage::write_snapshot(&root.join(format!("snapshots/d{day:03}.bin")),world).unwrap();
            weekly.sample_if_due(world).unwrap();
            if world.ended.is_some() {break;}
        }
        world.finish_stalled();
        let content=Arc::clone(&world.content);let story=story_pack(&content);save_final(root,&content,&story,Some(&recognise(&story,world).unwrap().0),None,day_cap,0,state_bytes(world),&mut weekly,world).unwrap();
    }
    #[test]
    fn weekly_checkpoints_share_history_restore_hashes_and_replay_across_missing_days() {
        let root=std::env::temp_dir().join(format!("a2-weekly-checkpoints-{}",std::process::id()));
        let tree=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let options=RunOptions {release:None,development_variant:None,seed:42,content:tree.clone(),battle_content:tree.clone(),battle_text:tree,players:Some(6),day_cap:15,output:Some(root.clone()),..Default::default()};
        let mut measured=run(&options).unwrap();let saved=storage::load(&root).unwrap();
        let mut names:Vec<_>=fs::read_dir(root.join("snapshots")).unwrap().map(|entry|entry.unwrap().file_name().into_string().unwrap()).collect();names.sort();
        let mut expected=(0..=15).map(|day|format!("d{day:03}.bin")).collect::<Vec<_>>();expected.push("final.bin".into());
        assert_eq!(names,expected);
        // Keep weekly boundaries to exercise replay when exact daily states are absent.
        for day in 1..=15 {if day%7!=0 {fs::remove_file(root.join(format!("snapshots/d{day:03}.bin"))).unwrap();}}
        let at=storage::nearest_snapshot(&saved,SimTime(9*1440)).unwrap();assert_eq!(at.time,SimTime(7*1440));
        assert!(saved.world.chronicle.prefix_eq(&at.chronicle,at.chronicle.len())&&!at.chronicle.is_sealed());
        let mut fresh=World::new(&saved.content,&saved.battle,42);fresh.run_until(at.time);assert_eq!(at.hash(),fresh.hash());
        assert_eq!(replay(&saved,Some(SimTime(9*1440)),saved.world.time).unwrap().hash(),measured.world.hash());
        require_reproduction(&saved,SimTime(9*1440),SimTime(10*1440)).unwrap();
        let mut wrong=saved.world.chronicle.clone();wrong[0].value+=1;
        assert!(storage::restore_snapshot(&saved.content,&saved.battle,&root.join("snapshots/d007.bin"),&wrong,&saved.world.propagation).unwrap_err().to_string().contains("chronicle prefix differs from the stored history"));
        let hash=measured.world.hash();assert!(storage::write_checkpoint(&root.join("missing/day.bin"),&mut measured.world).is_err());assert_eq!(measured.world.hash(),hash,"an IO failure restores the borrowed chronicle");
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn saved_native_runs_and_play_advancement_collect_each_elapsed_week() {
        let mut content=test_support::content().clone();content.population.count=0;content.population.cast=false;content.resolve_runtime().unwrap();
        let content=Arc::new(content);let rules=battle_rules();
        let native=std::env::temp_dir().join(format!("a2-weekly-native-{}",std::process::id()));
        let tree=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let options=RunOptions {content:tree.clone(),battle_content:tree.clone(),battle_text:tree,day_cap:15,output:Some(native.clone()),..RunOptions::default()};
        let measured=run_with_content(&options,&content,rules).unwrap();let saved=storage::load(&native).unwrap();assert_eq!(saved.world.hash(),measured.world.hash());
        assert_eq!(weekly::read(&native,&saved.world,&saved.world.hash()).unwrap().samples.iter().map(|sample|sample.time.0).collect::<Vec<_>>(),[0,7*1440,14*1440,15*1440]);
        fs::remove_dir_all(native).unwrap();
        let interactive=std::env::temp_dir().join(format!("a2-weekly-play-{}",std::process::id()));let mut world=test_support::told_world(&content,&rules.pack,1);
        test_support::create(&interactive,&content,&rules.pack,&rules.text,&story_pack(&content),&a2_content::codex::CodexPack {world_fingerprint:content.fingerprint(),lore:Default::default()},&world).unwrap();let mut weekly=weekly::Writer::resume(&interactive,&world).unwrap();let mut peak=state_bytes(&world);
        advance_play(&mut world,SimTime(15*1440),Some(&interactive),Some(&mut weekly),&mut peak).unwrap();save_final(&interactive,&content,&story_pack(&content),Some(&recognise(&story_pack(&content),&world).unwrap().0),None,15,0,peak,&mut weekly,&mut world).unwrap();
        assert_eq!({let loaded=storage::load(&interactive).unwrap();weekly::read(&interactive,&loaded.world,&loaded.world.hash())}.unwrap().samples.iter().map(|sample|sample.time.0).collect::<Vec<_>>(),[0,7*1440,14*1440,15*1440]);
        let day=storage::restore_snapshot(&content,&rules.pack,&interactive.join("snapshots/d007.bin"),&world.chronicle,&world.propagation).unwrap();assert_eq!(day.time,SimTime(7*1440));
        fs::remove_dir_all(interactive).unwrap();
    }
    #[test]
    fn a_floors_fall_is_stored_at_its_exact_minute_and_checked_when_the_run_is_loaded() {
        use a2_protocol::{Action,Turn};
        // A world of the first floor alone, so that the run ends when that floor falls.
        let first=test_support::first_floor();
        let mut content=first.content.clone();content.population.count=6;
        let rules=&BattleRules {pack:Arc::new(first.battle.clone()),text:first.text.clone()};let boss=content.floors[0].boss.unwrap();
        // One seasoned fighter walks in on a lord with a sliver of strength left; some seed's fight is a win.
        let poised=|seed:u64|{
            let mut world=test_support::told_world(&content,&rules.pack,seed);
            let lair=content.bosses[boss.index()].location;
            let fighter=&mut world.players[0];fighter.body.location=lair;fighter.map.stand_in(lair);fighter.body.level=12;fighter.body.hp_max=680;fighter.body.hp=680;
            world.bosses[boss.index()].hp=1;
            assert!(world.apply(PlayerId(0),Turn {acts:vec![],action:Action::FightBoss}).action_failure.is_none());world
        };
        let (start,ends)=(0..50).find_map(|seed|{let start=poised(seed);let mut trial=start.clone();trial.run_until(SimTime(1440));matches!(trial.ended,Some(a2_sim::state::EndReason::FloorCleared {..})).then_some((start,trial.time))}).expect("some seed's attempt clears the floor");
        assert!(ends.0>0&&ends.0<1440,"the boss falls inside the first day, at minute {}",ends.0);
        let root=std::env::temp_dir().join(format!("a2-floor-snapshot-{}",std::process::id()));
        let story=story_pack(&content);
        test_support::create(&root,&content,&rules.pack,&rules.text,&story,&a2_content::codex::CodexPack {world_fingerprint:content.fingerprint(),lore:Default::default()},&start).unwrap();
        let mut world=start;run_days(&root,&mut world,3);
        let saved=storage::load(&root).unwrap();
        let cleared=saved.world.chronicle.iter().find(|event|saved.content.chronicle_kinds[event.kind.index()].name=="boss-cleared").expect("the clear is recorded");
        assert_eq!(saved.meta.floors,vec![storage::FloorMeta {floor:1,boss:content.bosses[boss.index()].name.clone(),minute:cleared.time.0,day:cleared.time.day(),hash:saved.meta.final_hash.clone(),checkpoint:saved.meta.floors[0].checkpoint.clone()}],"the run ended at the clear, so the floor's world is the final one; loading checked the checkpoint digest");
        assert_eq!(cleared.time,ends);
        let [floor]=saved.floors.as_slice() else {panic!("one floor fell")};
        assert_eq!((floor.floor,floor.boss,floor.time),(1,boss,ends));assert_eq!(floor.world.hash(),saved.world.hash());
        assert_eq!(fs::read(storage::floor_path(&root,1)).unwrap(),fs::read(root.join("snapshots/final.bin")).unwrap());
        // The run is replayable to that minute from the state before it.
        assert_eq!(replay(&saved,Some(SimTime::ZERO),ends).unwrap().hash(),floor.world.hash());
        require_reproduction(&saved,SimTime::ZERO,ends).unwrap();
        // A stored floor that is not the state the metadata names is refused, and so is a missing one.
        let path=storage::floor_path(&root,1);let stored=fs::read(&path).unwrap();
        let mut other=floor.world.clone();other.players[1].nerve.stress+=1;storage::write_checkpoint(&path,&mut other).unwrap();
        assert!(storage::load(&root).err().expect("a changed floor snapshot is refused").to_string().contains("stored snapshot of floor 1 does not match run metadata"));
        fs::copy(root.join("snapshots/d000.bin"),&path).unwrap();
        assert!(storage::load(&root).is_err(),"the run's first state is not its first floor's fall");
        fs::remove_file(&path).unwrap();assert!(storage::load(&root).is_err());
        fs::write(&path,stored).unwrap();
        let meta_path=root.join("meta.json");
        let mut meta:serde_json::Value=serde_json::from_slice(&fs::read(&meta_path).unwrap()).unwrap();
        meta["floors"]=serde_json::json!([]);fs::write(meta_path,serde_json::to_vec_pretty(&meta).unwrap()).unwrap();
        assert!(storage::load(&root).err().expect("a completed floor must be listed").to_string().contains("run lacks the snapshot of floor 1"));
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn a_run_that_goes_on_past_a_floors_fall_keeps_the_world_of_that_minute_and_replays_through_it() {
        let mut content=test_support::content().clone();content.population.count=6;
        let rules=battle_rules();let boss=content.floors[0].boss.unwrap();
        // The simulation ends a run at its first clear, so the clear is written into the
        // chronicle by hand at minute 500 and the run then goes on for two more days.
        let mut world=test_support::told_world(&content,&rules.pack,5);
        let root=std::env::temp_dir().join(format!("a2-floor-then-on-{}",std::process::id()));
        let story=story_pack(&content);
        test_support::create(&root,&content,&rules.pack,&rules.text,&story,&a2_content::codex::CodexPack {world_fingerprint:content.fingerprint(),lore:Default::default()},&world).unwrap();
        let mut weekly=weekly::Writer::resume(&root,&world).unwrap();world.run_until(SimTime(500));
        let kind=content.chronicle_kinds.iter().find(|kind|kind.name=="boss-cleared").unwrap().id;
        world.chronicle.push(a2_sim::state::ChronicleEvent {id:EventId(u32::try_from(world.chronicle.len()).unwrap()),time:SimTime(500),kind,actors:vec![PlayerId(0)],location:content.bosses[boss.index()].location,reasons:vec![],item:None,commitment:None,value:i32::from(boss.0),expedition:None,fact:None,second:None});
        storage::write_checkpoint(&storage::floor_path(&root,1),&mut world).unwrap();
        weekly.checkpoint(&world,&world.hash()).unwrap();drop(weekly);
        run_days(&root,&mut world,2);
        let saved=storage::load(&root).unwrap();
        assert_eq!(saved.world.ended,Some(a2_sim::state::EndReason::Stalled));assert_eq!(saved.world.time,SimTime(2880));
        let [floor]=saved.floors.as_slice() else {panic!("one floor fell")};
        assert_eq!((floor.floor,floor.time,saved.meta.floors[0].minute,saved.meta.floors[0].day),(1,SimTime(500),500,SimTime(500).day()));
        assert_eq!(saved.meta.floors[0].hash,a2_sim::world::hex(&floor.world.hash()));
        // Neither the end of that day nor the end of the run: the world of that minute.
        let day_end=storage::restore_snapshot(&saved.content,&saved.battle,&root.join("snapshots/d001.bin"),&saved.world.chronicle,&saved.world.propagation).unwrap();
        assert_eq!(day_end.time,SimTime(1440));
        assert!(floor.world.chronicle.len()<day_end.chronicle.len()&&day_end.chronicle.len()<saved.world.chronicle.len());
        assert_ne!(floor.world.hash(),saved.world.hash());
        // A later moment is replayed from the floor's snapshot, the nearest state before it, and arrives where the run did.
        assert_eq!(storage::nearest_snapshot(&saved,SimTime(900)).unwrap().hash(),floor.world.hash());
        assert_eq!(replay(&saved,Some(SimTime(900)),SimTime(1440)).unwrap().hash(),day_end.hash());
        assert_eq!(replay(&saved,Some(SimTime(900)),saved.world.time).unwrap().hash(),saved.world.hash());
        require_reproduction(&saved,SimTime(900),SimTime(1000)).unwrap();
        // Saving again reads the stored floor back and does not replay it into something else.
        let before=fs::read(storage::floor_path(&root,1)).unwrap();
        assert_eq!(store_floors(&root,&saved.world,&storage::HistoryDigests::default(),&[]).unwrap(),saved.meta.floors);assert_eq!(fs::read(storage::floor_path(&root,1)).unwrap(),before);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn why_takes_how_far_to_walk_and_what_to_show_of_each_link() {
        let Cmd::Why {event,deep,roles,effects,limits,..}=command(&["why","runs/s1","7"]) else {panic!("not why")};
        assert_eq!((event,deep,roles,effects,limits),(7,false,false,false,history::WalkLimits::WHOLE),"with no limit the whole chain is walked");
        let Cmd::Why {roles,effects,limits,..}=command(&["why","runs/s1","7","--roles","--effects","--max-hops","2","--max-nodes","5"]) else {panic!("not why")};
        assert_eq!((roles,effects,limits),(true,true,history::WalkLimits {max_hops:2,max_nodes:5}));
        assert!(error(&["why","runs/s1","7","--max-nodes","0"]).contains("at least 1"));
        for flag in ["--roles","--effects"] {assert!(parsed(&["bio","runs/s1","0",flag]).is_err(),"{flag} is why's alone");}
    }
    #[test]
    fn why_names_each_cause_of_an_event_with_the_role_of_the_link() {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=1;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        let kind=|name:&str|content.chronicle_kinds.iter().find(|kind|kind.name==name).unwrap().id;
        let recorded=|id:u32,name:&str,causes:&[u32]|a2_sim::state::ChronicleEvent {id:EventId(id),time:SimTime(id),kind:kind(name),actors:vec![PlayerId(0)],location:world.players[0].body.location,
            reasons:causes.iter().map(|cause|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(EventId(*cause)),weight:1000}).collect(),item:None,commitment:None,value:0,expedition:None,fact:None,second:None};
        world.chronicle=vec![recorded(0,"conversation",&[]),recorded(1,"fact-learned",&[0]),recorded(2,"intention-change",&[1]),recorded(3,"lie",&[2,0])].into();
        let causes=history::Causes::new(&world);
        let lines=|id:usize|why_role_lines(&world,&content,&causes,&world.chronicle[id]);
        assert_eq!(lines(0),Vec::<String>::new());
        assert_eq!(lines(1),vec!["    because #0 (recorded) [conversation]"]);
        assert_eq!(lines(2),vec!["    because #1 (learned) [fact-learned]"]);
        assert_eq!(lines(3),vec!["    because #0 (recorded) [conversation]","    because #2 (plan) [intention-change]"]);
        let short=causes.walk(EventId(3),history::Toward::Causes,history::WalkLimits {max_hops:1,max_nodes:usize::MAX});
        assert_eq!((short.events.len(),format!("causes: {}",short.status())),(3,"causes: truncated at 3".to_owned()));
        assert_eq!(format!("effects: {}",causes.walk(EventId(0),history::Toward::Effects,history::WalkLimits::WHOLE).status()),"effects: complete");
    }
    #[test]fn seed_ranges_are_inclusive_and_invalid_ranges_fail(){assert_eq!(seeds("1..3").unwrap(),vec![1,2,3]);assert!(seeds("3..1").is_err());}
    #[test]fn paired_bootstrap_preserves_constant_effect(){assert_eq!(bootstrap(&[5,5,5,5],1),(5,5));assert_eq!(bootstrap(&[-3,-3],2),(-3,-3));}
    #[test]fn day_queries_use_calendar_midnight(){assert_eq!(parse_time("d1").unwrap(),SimTime(360));assert_eq!(parse_time("d0").unwrap(),SimTime::ZERO);}
    fn parsed(args:&[&str])->ParseResult<Parsed> { parse(args.iter().map(OsString::from)) }
    fn command(args:&[&str])->Cmd { match parsed(args) {Ok(Parsed::Command(cmd))=>cmd,Ok(Parsed::Help)=>panic!("{args:?} asked for help"),Err(error)=>panic!("{args:?}: {error}")} }
    fn error(args:&[&str])->String { match parsed(args) {Err(error)=>error.to_string(),Ok(_)=>panic!("{args:?} parsed")} }
    #[test]
    fn run_options_default_and_override_together() {
        let Cmd::Run {options}=command(&["run"]) else {panic!("not run")};
        assert_eq!((options.seed,options.day_cap,options.players,options.output,options.overlay.len()),(1,365,None,None,0));
        assert_eq!((options.content,options.battle_content,options.battle_text),(PathBuf::from("content"),PathBuf::from("content"),PathBuf::from("content")));
        let Cmd::Batch {seeds,options,scope}=command(&["batch","--overlay","a.kdl","--overlay=b.kdl","--seeds","1..3","-o","out","--players","6","--day-cap","1"]) else {panic!("not batch")};
        assert_eq!((seeds.as_str(),options.overlay,options.output,options.players,options.day_cap),("1..3",vec![PathBuf::from("a.kdl"),PathBuf::from("b.kdl")],Some(PathBuf::from("out")),Some(6),1));
        let Cmd::Batch {seeds,..}=command(&["batch"]) else {panic!("not batch")};
        assert_eq!(seeds,"1..3");
        let Cmd::Incident {kind,doer,target,day,holder,..}=command(&["incident","runs/s1","stole","Kirito","--target","4","--day","12"]) else {panic!("not incident")};
        assert_eq!((kind.as_str(),doer.as_str(),target.as_deref(),day,holder),("stole","Kirito",Some("4"),Some(12),None));
        assert_eq!(scope,BatchScope::Screen(ScreenMetrics::Progression));
        let Cmd::Batch {scope,..}=command(&["batch","--save-runs"]) else {panic!("not batch")};
        assert_eq!(scope,BatchScope::Full);
        for mode in ["--metrics-only","--screen","--progression-screen"] {
            assert!(parsed(&["batch","--save-runs",mode]).is_err());
            assert!(parsed(&["batch",mode,"--save-runs"]).is_err());
        }
        let Cmd::Batch {scope,..}=command(&["batch","--metrics-only"]) else {panic!("not batch")};
        assert_eq!(scope,BatchScope::MetricsOnly);
        let Cmd::Batch {scope,..}=command(&["batch","--screen"]) else {panic!("not batch")};
        assert_eq!(scope,BatchScope::Screen(ScreenMetrics::Full));
        let Cmd::Batch {scope,..}=command(&["batch","--progression-screen"]) else {panic!("not batch")};
        assert_eq!(scope,BatchScope::Screen(ScreenMetrics::Progression));
        assert!(parsed(&["batch","--progression-screen","--screen"]).is_err());
        assert!(parsed(&["batch","--screen","--metrics-only"]).is_err());
    }
    #[test]
    fn packet_takes_a_rule_and_a_directory_and_nothing_else_unasked() {
        let Cmd::Packet {run,other,rule,top,lives,output}=command(&["packet","runs/on","--rule","warnings-told","-o","out","--other","runs/off","--top","3","--lives","4,5,6"]) else {panic!("not packet")};
        assert_eq!((run,other,rule.as_str(),top,lives.as_deref(),output),(PathBuf::from("runs/on"),Some(PathBuf::from("runs/off")),"warnings-told",3,Some("4,5,6"),PathBuf::from("out")));
        let Cmd::Packet {top,other,lives,..}=command(&["packet","runs/on","--rule","warnings-told","-o","out"]) else {panic!("not packet")};
        assert_eq!((top,other,lives),(10,None,None));
        assert_eq!(error(&["packet","runs/on","-o","out"]),"missing --rule");
        assert_eq!(error(&["packet","runs/on","--rule","warnings-told"]),"missing -o <DIR>");
    }
    #[test]
    fn subcommand_options_default_and_positionals_keep_their_order() {
        let Cmd::Sample {alive,dead,why,..}=command(&["sample","runs/s1","--why"]) else {panic!("not sample")};
        assert_eq!((alive,dead,why),(5,5,true));
        let Cmd::Fact {kind,a,b,..}=command(&["fact","runs/s1","location-exists","Hidden Hollow"]) else {panic!("not fact")};
        assert_eq!((kind.as_str(),a.as_str(),b),("location-exists","Hidden Hollow",0));
        let Cmd::Trace {player,from,to,..}=command(&["trace","r","--player","17","--from","d6","--to","d7"]) else {panic!("not trace")};
        assert_eq!((player.as_str(),from.as_str(),to.as_str()),("17","d6","d7"));
        let Cmd::Bench {players,content,day_cap,output}=command(&["bench"]) else {panic!("not bench")};
        assert_eq!((players.as_str(),content,day_cap,output),("100,1000",PathBuf::from("content"),60,PathBuf::from("experiments/bench.json")));
        let Cmd::Bench {day_cap,output,..}=command(&["bench","--day-cap","2","-o","probe.json"]) else {panic!("not bench")};
        assert_eq!((day_cap,output),(2,PathBuf::from("probe.json")));
    }
    #[test]
    fn play_takes_the_run_options_and_its_player() {
        let Cmd::Play {player,options,json}=command(&["play","--as","17","--seed","42","--content","c"]) else {panic!("not play")};
        assert_eq!((player.as_str(),options.seed,options.content,json),("17",42,PathBuf::from("c"),false),"a person is shown words unless the wire form is asked for");
        let Cmd::Play {json,..}=command(&["play","--as","17","--json"]) else {panic!("not play")};
        assert!(json);
        assert!(error(&["run","--json"]).contains("--json"),"only the client has a wire form to print");
    }
    #[test]
    fn health_and_matrix_take_explicit_artifacts() {
        let Cmd::Health {root,json}=command(&["health","batches/a","--json"]) else {panic!("not health")};
        assert_eq!((root,json),(PathBuf::from("batches/a"),true));
        assert!(matches!(command(&["health","runs/a"]),Cmd::Health {json:false,..}));
        let Cmd::Matrix {plan}=command(&["matrix","experiments/a.json"]) else {panic!("not matrix")};
        assert_eq!(plan,PathBuf::from("experiments/a.json"));
        assert_eq!(error(&["health"]),"missing argument <RUN|BATCH>");
        assert_eq!(error(&["matrix"]),"missing argument <PLAN.json>");
        assert!(error(&["matrix","a.json","--json"]).contains("--json"));
    }
    #[test]
    fn trait_value_takes_a_batch_and_may_print_data() {
        let Cmd::TraitValue {batch,json}=command(&["trait-value","batches/a","--json"]) else {panic!("not trait-value")};
        assert_eq!((batch,json),(PathBuf::from("batches/a"),true));
        assert!(matches!(command(&["trait-value","batches/a"]),Cmd::TraitValue {json:false,..}));
        assert_eq!(error(&["trait-value"]),"missing argument <BATCH>");
    }
    #[test]
    fn stuck_takes_a_run_and_an_exact_saved_day() {
        let Cmd::Stuck {run,at}=command(&["stuck","--at","7","runs/s1"]) else {panic!("not stuck")};
        assert_eq!((run,at),(PathBuf::from("runs/s1"),Some(7)));
        assert!(matches!(command(&["stuck","r"]),Cmd::Stuck {at:None,..}));
        assert_eq!(error(&["stuck"]),"missing argument <RUN>");
        assert!(error(&["stuck","r","--at","d7"]).contains("'d7' for --at"));
        assert!(error(&["stuck","r","--at","-1"]).contains("--at"));
        assert!(error(&["stuck","r","--from","7"]).contains("--from"));
    }
    #[test]
    fn weekly_inspects_one_saved_run_without_accepting_simulation_options() {
        assert!(matches!(command(&["weekly","runs/s1"]),Cmd::Weekly {run} if run==PathBuf::from("runs/s1")));
        assert_eq!(error(&["weekly"]),"missing argument <RUN>");assert!(error(&["weekly","r","--seed","1"]).contains("--seed"));
    }
    #[cfg(feature="presentation")]
    #[test]
    fn keep_decisions_takes_one_saved_run_and_no_simulation_options() {
        assert!(matches!(command(&["keep-decisions","runs/s1"]),Cmd::KeepDecisions {run} if run==PathBuf::from("runs/s1")));
        assert_eq!(error(&["keep-decisions"]),"missing argument <RUN>");
        assert!(error(&["keep-decisions","r","extra"]).contains("extra"));
        assert!(error(&["keep-decisions","r","--seed","1"]).contains("--seed"));
        assert!(error(&["keep-decisions","r","-o","out"]).contains("-o"));
        assert!(matches!(parsed(&["keep-decisions","--help"]).unwrap(),Parsed::Help));
        assert!(HELP.contains("keep-decisions <RUN>"));
    }
    /// Commands read by their own modules before `parse` runs; their examples are checked against the documented options only.
    fn read_elsewhere(command:&str)->bool { command.starts_with("policy-") }
    #[test]
    fn every_documented_example_parses_and_every_command_has_one() {
        use a2_help::contract::{entries,entry_of,examples,undocumented_option};
        let (entries,shown)=(entries(HELP),examples(HELP,"worldlab"));
        for example in &shown {
            assert_eq!(undocumented_option(HELP, example),None,"{example:?}");
            if read_elsewhere(&example[0]) {continue;}
            let args:Vec<&str>=example.iter().map(String::as_str).collect();
            #[cfg(not(feature="presentation"))]
            if matches!(args[0],"history"|"keep-decisions"|"prose"|"episodes"|"notable"|"motive") {
                assert!(error(&args).contains("presentation feature"));
                continue;
            }
            #[cfg(feature="authoring")]
            match parsed(&args) {
                Ok(Parsed::Command(_))=>{},
                Ok(Parsed::Help)=>assert_eq!(args,["help"]),
                Err(error)=>panic!("{args:?} does not parse: {error}"),
            }
        }
        for name in COMMANDS {
            if cfg!(feature="memory-audit")&&*name=="audit-memory" {continue;}
            assert!(entries.iter().any(|entry|entry.path[0]==*name),"{name} is not in the help");
        }
        for entry in &entries {
            assert!(shown.iter().any(|example|entry_of(&entries,example).is_some_and(|owner|owner.path==entry.path)),"{} has no example",entry.path.join(" "));
        }
        assert!(HELP.contains("`audit-memory <RUN>`"));
    }
    #[test]
    fn a_bare_invocation_asks_for_the_help() {
        assert!(matches!(parsed(&[]),Ok(Parsed::Help)));
        assert!(matches!(parsed(&["help"]),Ok(Parsed::Help)));
    }
    #[test]
    fn help_is_accepted_at_the_top_and_after_a_command() {
        assert!(matches!(parsed(&["--help"]),Ok(Parsed::Help)));
        assert!(matches!(parsed(&["batch","-h"]),Ok(Parsed::Help)));
    }
    #[test]
    fn mistakes_name_the_offending_argument() {
        assert!(error(&["frobnicate"]).contains("frobnicate"));
        assert!(error(&["run","--bogus"]).contains("--bogus"));
        assert!(error(&["summary","r","--seed","1"]).contains("--seed"));
        assert!(error(&["run","--seed","abc"]).contains("'abc' for --seed"));
        assert!(error(&["run","--day-cap"]).contains("--day-cap"));
        assert!(error(&["play"]).contains("--as"));
        assert!(error(&["game","--check"]).contains("--policy"));assert!(error(&["game","--policy","all","--load","g"]).contains("--load"));assert!(error(&["game","--sheet","s","--load","g"]).contains("--sheet"));assert!(error(&["game","--makings","--load","g"]).contains("--makings"));
        let Cmd::Game(game)=command(&["game","--policy","random","--seeds","1..3","--as","4"]) else {panic!("not game")};assert_eq!((game.person.as_str(),game.seeds),("4",vec![1,2,3]));
        assert!(error(&["item","r","x"]).contains("'x'"));
        assert!(error(&["rel","r","a"]).contains("<B>"));
    }
}

#[cfg(test)]
mod release_cli_tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<OsString> { values.iter().map(OsString::from).collect() }

    #[test]
    fn release_rejects_every_explicit_source_option_in_both_orders() {
        for command in ["run", "world", "batch", "play"] {
            for (flag, value) in [("--content", "content"), ("--battle-content", "content"), ("--battle-text", "content"), ("--overlay", "overlay.kdl"), ("--profile", "exercise"), ("--players", "200"), ("--floors", "3")] {
                for before in [true, false] {
                    let mut values=vec![command];
                    if command=="play" { values.extend(["--as", "0"]); }
                    if before {values.extend([flag,value,"--release","missing.a2"]);} else {values.extend(["--release","missing.a2",flag,value]);}
                    let error=parse(args(&values)).err().expect("explicit source option conflicts");
                    assert!(error.to_string().contains("--release conflicts"), "{values:?}: {error}");
                }
            }
        }
    }

    #[test]
    fn release_cannot_apply_source_experiments_after_loading() {
        for command in ["exercise","probe","ablate","sweep"] {
            let error=parse(args(&[command,"--release","missing.a2"])).err().expect("artifact must remain frozen");
            assert!(error.to_string().contains("--release conflicts"),"{command}: {error}");
        }
    }

    #[cfg(not(feature="authoring"))]
    #[test]
    fn compiler_free_commands_reject_source_routes_before_reading_files() {
        for command in ["exercise","probe","ablate","sweep","matrix","bench"] {
            let error=parse(args(&[command])).err().expect("source command disabled");
            assert!(error.to_string().contains("authoring feature"),"{command}: {error}");
        }
        for values in [#[cfg(feature="presentation")] vec!["history","missing","--telling","content"],vec!["bio","missing","0","--story","content"],vec!["stories","missing","--story","content"],vec!["run"],vec!["world"],vec!["batch"],vec!["play","--as","0"]] {
            let error=parse(args(&values)).err().expect("source option disabled");
            assert!(error.to_string().contains("authoring feature"),"{values:?}: {error}");
        }
    }

    #[test]
    fn release_accepts_scenario_options_without_opening_artifact() {
        for command in ["run", "world", "batch", "play"] {
            let mut values=vec![command,"--release","missing.a2","--seed","42","--day-cap","1","-o","output"];
            if command=="play" {values.extend(["--as","0","--json"]);}
            if command=="batch" {values.extend(["--seeds","1,2","--metrics-only"]);}
            assert!(matches!(parse(args(&values)),Ok(Parsed::Command(_))), "{values:?}");
        }
    }
}
