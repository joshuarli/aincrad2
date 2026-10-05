use std::path::PathBuf;

use clap::{Parser, Subcommand};
use miette::{IntoDiagnostic, Result};

#[derive(Parser)]
#[command(name = "a2-cardinal", about = "Compile aincrad2 content packs")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Compile a pack directory into a .pack file.
    Build {
        dir: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        overlay: Vec<PathBuf>,
    },
    /// Compile a battle rules directory into a battle pack.
    BuildBattle {
        dir: PathBuf,
        /// Further directories layered on top of the first, in order.
        #[arg(long = "with")]
        layers: Vec<PathBuf>,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Fail unless every world monster, weapon, armor and potion has exactly one battle counterpart.
    CheckBridge {
        world: PathBuf,
        battle: PathBuf,
    },
    /// Compile a battle narration directory against a compiled battle pack.
    BuildBattleText {
        dir: PathBuf,
        #[arg(long)]
        battle_pack: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Compile scenario files against a compiled battle pack.
    BuildScenarios {
        dir: PathBuf,
        #[arg(long)]
        battle_pack: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
}

fn write(out: &std::path::Path, bytes: Vec<u8>, fingerprint: [u8; 32]) -> Result<()> {
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).into_diagnostic()?;
    }
    std::fs::write(out, bytes).into_diagnostic()?;
    #[allow(clippy::print_stdout)]
    {
        println!("{} {}", a2_battle::hex(&fingerprint), out.display());
    }
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().cmd {
        Cmd::Build { dir, out, overlay } => {
            let pack = a2_cardinal::compile_with_overlays(&dir, &overlay)?;
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).into_diagnostic()?;
            }
            std::fs::write(&out, pack.to_bytes()).into_diagnostic()?;
            #[allow(clippy::print_stdout)]
            {
                println!(
                    "{} {}",
                    a2_sim::world::hex(&pack.fingerprint()),
                    out.display()
                );
            }
            Ok(())
        }
        Cmd::BuildBattle { dir, layers, out } => {
            let dirs: Vec<&std::path::Path> = std::iter::once(dir.as_path()).chain(layers.iter().map(PathBuf::as_path)).collect();
            let pack = a2_cardinal::battle::compile_battle_layers(&dirs)?;
            write(&out, pack.to_bytes(), pack.fingerprint())
        }
        Cmd::CheckBridge { world, battle } => {
            let content = a2_cardinal::compile(&world)?;
            let pack = a2_cardinal::battle::compile_battle(&battle)?;
            a2_cardinal::battle::check_bridge(&content, &pack)?;
            #[allow(clippy::print_stdout)]
            {
                println!("every world monster, weapon, armor and potion has one battle counterpart");
            }
            Ok(())
        }
        Cmd::BuildBattleText { dir, battle_pack, out } => {
            let bytes = std::fs::read(&battle_pack).into_diagnostic()?;
            let pack = a2_battle::BattlePack::from_bytes(&bytes).map_err(|error| miette::miette!("{}: {error}", battle_pack.display()))?;
            let text = a2_cardinal::battle::text::compile_text(&dir, &pack)?;
            write(&out, text.to_bytes(), text.fingerprint())
        }
        Cmd::BuildScenarios { dir, battle_pack, out } => {
            let bytes = std::fs::read(&battle_pack).into_diagnostic()?;
            let pack = a2_battle::BattlePack::from_bytes(&bytes).map_err(|error| miette::miette!("{}: {error}", battle_pack.display()))?;
            let scenarios = a2_cardinal::battle::compile_scenarios(&dir, &pack)?;
            let bytes = scenarios.to_bytes();
            let fingerprint = *blake3::hash(&bytes).as_bytes();
            write(&out, bytes, fingerprint)
        }
    }
}
