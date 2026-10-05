//! Loading packs and running scenario fights: what every battlelab command shares.

use std::path::{Path, PathBuf};

use a2_battle::scenario::{Cell, Instance, Scenario, ScenarioPack};
use a2_battle::{BattlePack, Doctrine, Outcome, Recorder};
use miette::{Result, miette};

/// Where the authored sources live. Every command accepts overrides.
#[derive(Clone, Debug, clap::Args)]
pub struct Sources {
    /// Battle rules directory.
    #[arg(long, default_value = "content/battle", global = true)]
    pub content: PathBuf,
    /// Scenario directory.
    #[arg(long, default_value = "tests/battle/scenarios", global = true)]
    pub scenarios: PathBuf,
    /// Narration directory.
    #[arg(long, default_value = "content/battle-text", global = true)]
    pub text: PathBuf,
}

pub struct Lab {
    pub pack: BattlePack,
    pub scenarios: ScenarioPack,
}

impl Lab {
    pub fn load(sources: &Sources) -> Result<Lab> {
        let pack = a2_cardinal::battle::compile_battle(&sources.content)?;
        let scenarios = a2_cardinal::battle::compile_scenarios(&sources.scenarios, &pack)?;
        Ok(Lab { pack, scenarios })
    }

    pub fn scenario(&self, name: &str) -> Result<&Scenario> {
        self.scenarios.get(name).ok_or_else(|| miette!("unknown scenario {name}; known: {}", self.scenarios.scenarios.iter().map(|scenario| scenario.name.as_str()).collect::<Vec<_>>().join(", ")))
    }

    pub fn fight(&self, scenario: &Scenario, seed: u64, cell: &Cell, recorder: Recorder) -> (Instance, Outcome) {
        let instance = scenario.instantiate(&self.pack, seed, cell);
        let outcome = a2_battle::resolve(&self.pack, &instance.setup, &mut Doctrine::new(&self.pack), recorder);
        (instance, outcome)
    }
}

pub fn recorder(name: &str) -> Result<Recorder> {
    match name { "off" => Ok(Recorder::Off), "log" => Ok(Recorder::Log), "full" => Ok(Recorder::Full), other => Err(miette!("unknown recorder {other}; use off, log or full")) }
}

/// The workspace root, for commands that read or write project files.
pub fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).expect("workspace root").to_path_buf() }
