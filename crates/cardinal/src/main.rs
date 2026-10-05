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
    /// Print what the world and battle packs already define, as JSON: what a content pack is written against.
    Inventory {
        world: PathBuf,
        battle: PathBuf,
    },
    /// Print the JSON Schema of one part of a content-card pack.
    CardsSchema,
    /// Print the prompt that asks for a content-card pack, from its template and what exists now.
    PackPrompt {
        #[arg(long)]
        world: PathBuf,
        #[arg(long)]
        battle: PathBuf,
        #[arg(long)]
        template: PathBuf,
        /// A directory of example parts shown in the prompt; they must themselves pass the check.
        #[arg(long)]
        examples: PathBuf,
    },
    /// Write a checked directory of content-card parts into a content tree as its own source files.
    ImportCards {
        dir: PathBuf,
        /// The content tree to read what exists from and to write into.
        #[arg(long)]
        into: PathBuf,
        /// Say what would be written and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Check a directory of content-card parts (`*.json`) against themselves and against what the packs already define.
    CheckCards {
        dir: PathBuf,
        #[arg(long)]
        world: PathBuf,
        #[arg(long)]
        battle: PathBuf,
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
        Cmd::Inventory { world, battle } => {
            let inventory = a2_cardinal::cards::Inventory::of(&a2_cardinal::compile(&world)?, &a2_cardinal::battle::compile_battle(&battle)?);
            #[allow(clippy::print_stdout)]
            {
                println!("{}", inventory.to_json());
            }
            Ok(())
        }
        Cmd::CardsSchema => {
            #[allow(clippy::print_stdout)]
            {
                println!("{}", a2_cardinal::cards::schema());
            }
            Ok(())
        }
        Cmd::PackPrompt { world, battle, template, examples } => {
            let inventory = a2_cardinal::cards::Inventory::of(&a2_cardinal::compile(&world)?, &a2_cardinal::battle::compile_battle(&battle)?);
            let parts = a2_cardinal::cards::read(&examples).map_err(|error| miette::miette!("{error}"))?;
            let problems = a2_cardinal::cards::check(&parts, &inventory);
            if !problems.is_empty() { return Err(miette::miette!("the example parts do not pass the check:\n{}", problems.join("\n"))); }
            let mut shown = Vec::new();
            for path in a2_cardinal::cards::files(&examples).map_err(|error| miette::miette!("{error}"))? {
                shown.push((path.file_name().and_then(|name| name.to_str()).unwrap_or("part.json").to_owned(), std::fs::read_to_string(&path).into_diagnostic()?));
            }
            let template = std::fs::read_to_string(&template).into_diagnostic()?;
            let prompt = a2_cardinal::cards::prompt(&template, &inventory, &shown).map_err(|error| miette::miette!("{error}"))?;
            #[allow(clippy::print_stdout)]
            {
                print!("{prompt}");
            }
            Ok(())
        }
        Cmd::ImportCards { dir, into, dry_run } => {
            if !dry_run { a2_cardinal::import::clear(&into).map_err(|error| miette::miette!("{error}"))?; }
            // What exists is read without touching the locks: they describe the tree with the
            // pack in it, which is only true again once the import has been written.
            let battle = a2_cardinal::battle::compile_battle_unlocked(&into)?.0;
            let inventory = a2_cardinal::cards::Inventory::of(&a2_cardinal::compile(&into)?, &battle);
            let parts = a2_cardinal::cards::read(&dir).map_err(|error| miette::miette!("{error}"))?;
            let engine = a2_cardinal::import::Engine::of(&battle);
            let imported = a2_cardinal::import::import(&parts, &inventory, &engine);
            let kept = if dry_run { Vec::new() } else { a2_cardinal::import::write(&into, &imported).map_err(|error| miette::miette!("{error}"))? };
            if !dry_run {
                // What was written has to build, and the locks have to say so.
                let battle = a2_cardinal::battle::compile_battle(&into)?;
                a2_cardinal::battle::text::compile_text(&into, &battle)?;
                a2_cardinal::battle::check_bridge(&a2_cardinal::compile(&into)?, &battle)?;
            }
            #[allow(clippy::print_stdout)]
            {
                for note in &imported.notes { println!("note: {note}"); }
                for path in &kept { println!("kept: {path} is no longer an imported file and was left as it is"); }
                println!("{} files{}, {} notes", imported.files.len(), if dry_run { " would be written" } else { " written" }, imported.notes.len());
            }
            Ok(())
        }
        Cmd::CheckCards { dir, world, battle } => {
            let inventory = a2_cardinal::cards::Inventory::of(&a2_cardinal::compile(&world)?, &a2_cardinal::battle::compile_battle(&battle)?);
            let parts = a2_cardinal::cards::read(&dir).map_err(|error| miette::miette!("{error}"))?;
            let problems = a2_cardinal::cards::check(&parts, &inventory);
            #[allow(clippy::print_stdout)]
            {
                for problem in &problems { println!("{problem}"); }
                println!("{} parts, {} cards, {} problems", parts.len(), parts.iter().map(|part| part.cards.len()).sum::<usize>(), problems.len());
            }
            if problems.is_empty() { Ok(()) } else { Err(miette::miette!("the pack has {} problems", problems.len())) }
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
