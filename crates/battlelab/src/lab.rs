//! Loading packs and running scenario fights: what every battlelab command shares.

use std::path::{Path, PathBuf};

use a2_battle::scenario::{Cell, Instance, Scenario, ScenarioPack};
use a2_battle::{BattlePack, Doctrine, Outcome, Recorder};
use a2_battle_text::{Dossier, NarrationPack, PersonCard, Pronouns};
use miette::{Result, miette};

/// Where the authored sources live. Every command accepts overrides.
#[derive(Clone, Debug, clap::Args)]
pub struct Sources {
    /// Battle rules directory.
    #[arg(long, default_value = "content/battle", global = true)]
    pub content: PathBuf,
    /// A further rules directory layered on the battle rules: what tests need and Floor 1 does not ship.
    #[arg(long, default_value = "tests/battle/content", global = true)]
    pub layer: PathBuf,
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
    pub text: NarrationPack,
}

impl Lab {
    pub fn load(sources: &Sources) -> Result<Lab> {
        // Compiling the base alone keeps its own lock current; the layered pack is what tools use.
        a2_cardinal::battle::compile_battle(&sources.content)?;
        let pack = if sources.layer.is_dir() { a2_cardinal::battle::compile_battle_layers(&[&sources.content, &sources.layer])? } else { a2_cardinal::battle::compile_battle(&sources.content)? };
        let scenarios = a2_cardinal::battle::compile_scenarios(&sources.scenarios, &pack)?;
        let text = a2_cardinal::battle::text::compile_text(&sources.text, &pack)?;
        Ok(Lab { pack, scenarios, text })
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

/// Names for people in fights that have no world behind them.
const NAMES: [&str; 24] = ["Ren", "Kaito", "Mei", "Sora", "Haru", "Aki", "Yuna", "Riku", "Nao", "Tomo", "Hina", "Daichi", "Emi", "Kenta", "Mio", "Shun", "Rin", "Yuto", "Saki", "Jun", "Kana", "Itsuki", "Noa", "Takumi"];

impl Lab {
    /// A stand-in dossier: people (species tagged `person`) get names by id, creatures
    /// are called by their kind. Pronouns stay the default.
    pub fn dossier(&self, instance: &Instance) -> Dossier {
        let person = self.pack.tag("person");
        Dossier {
            people: instance.setup.combatants.iter().map(|combatant| {
                let named = person.is_some_and(|tag| self.pack.species[combatant.species.index()].tags.contains(&tag));
                PersonCard { actor: combatant.id, name: if named { NAMES[usize::from(combatant.id.0) % NAMES.len()].to_owned() } else { String::new() }, pronouns: if named { Pronouns::They } else { Pronouns::It }, traits: Vec::new(), history: Vec::new() }
            }).collect(),
            relations: Vec::new(),
            items: Vec::new(),
        }
    }
}
