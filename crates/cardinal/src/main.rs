use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use lexopt::prelude::*;
use miette::{IntoDiagnostic, Result};

const HELP: &str = "Compile aincrad2 content packs

Usage: a2-cardinal <COMMAND>

Commands:
  build <DIR> -o, --out <OUT> [--overlay <OVERLAY>]...
      Compile a pack directory into a .pack file.
  build-battle <DIR> -o, --out <OUT> [--with <LAYER>]...
      Compile a battle rules directory into a battle pack. Each --with is a further
      directory layered on top of the first, in order.
  check-bridge <WORLD> <BATTLE>
      Fail unless every world monster, weapon, armor and potion has exactly one battle counterpart.
  build-battle-text <DIR> --battle-pack <BATTLE_PACK> -o, --out <OUT>
      Compile a battle narration directory against a compiled battle pack.
  build-scenarios <DIR> --battle-pack <BATTLE_PACK> -o, --out <OUT>
      Compile scenario files against a compiled battle pack.
  inventory <WORLD> <BATTLE>
      Print what the world and battle packs already define, as JSON: what a content pack is written against.
  cards-schema
      Print the JSON Schema of one part of a content-card pack.
  pack-prompt --world <WORLD> --battle <BATTLE> --template <TEMPLATE> --examples <EXAMPLES>
      Print the prompt that asks for a content-card pack, from its template and what exists now.
      --examples is a directory of example parts shown in the prompt; they must themselves pass the check.
  import-cards <DIR> --into <INTO> [--dry-run]
      Write a checked directory of content-card parts into a content tree as its own source files.
      --into is the content tree to read what exists from and to write into; --dry-run says what
      would be written and changes nothing.
  check-cards <DIR> --world <WORLD> --battle <BATTLE>
      Check a directory of content-card parts (`*.json`) against themselves and against what the packs already define.

Options:
  -h, --help  Print this help (also accepted after a command)
";

/// Every command name `parse` accepts, so an unknown one is reported before its options are read.
const COMMANDS: [&str; 10] = ["build", "build-battle", "check-bridge", "build-battle-text", "build-scenarios", "inventory", "cards-schema", "pack-prompt", "import-cards", "check-cards"];

enum Cmd {
    Build { dir: PathBuf, out: PathBuf, overlay: Vec<PathBuf> },
    BuildBattle { dir: PathBuf, layers: Vec<PathBuf>, out: PathBuf },
    CheckBridge { world: PathBuf, battle: PathBuf },
    BuildBattleText { dir: PathBuf, battle_pack: PathBuf, out: PathBuf },
    BuildScenarios { dir: PathBuf, battle_pack: PathBuf, out: PathBuf },
    Inventory { world: PathBuf, battle: PathBuf },
    CardsSchema,
    PackPrompt { world: PathBuf, battle: PathBuf, template: PathBuf, examples: PathBuf },
    ImportCards { dir: PathBuf, into: PathBuf, dry_run: bool },
    CheckCards { dir: PathBuf, world: PathBuf, battle: PathBuf },
}

enum Parsed { Help, Command(Cmd) }

type ParseResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn path(parser: &mut lexopt::Parser) -> ParseResult<PathBuf> { Ok(parser.value()?.into()) }

/// An option the command needs that was never given.
fn required<T>(value: Option<T>, flag: &str) -> ParseResult<T> { value.ok_or_else(|| format!("missing required option {flag}").into()) }

/// Exactly the positional arguments a command names, in order: too few or too many is an error.
fn positionals<const N: usize>(values: Vec<OsString>, names: [&str; N]) -> ParseResult<[PathBuf; N]> {
    if values.len() > N { return Err(format!("unexpected argument '{}'", values[N].to_string_lossy()).into()); }
    let values = <[OsString; N]>::try_from(values).map_err(|values| format!("missing argument <{}>", names[values.len()]))?;
    Ok(values.map(PathBuf::from))
}

fn parse(args: impl IntoIterator<Item = OsString>) -> ParseResult<Parsed> {
    let mut parser = lexopt::Parser::from_args(args);
    let name = match parser.next()? {
        Some(Short('h') | Long("help")) => return Ok(Parsed::Help),
        Some(Value(name)) => name.string()?,
        Some(arg) => return Err(arg.unexpected().into()),
        None => return Err("missing command; see --help".into()),
    };
    if !COMMANDS.contains(&name.as_str()) { return Err(format!("unknown command '{name}'; see --help").into()); }
    let mut values = Vec::new();
    let (mut out, mut battle_pack, mut world, mut battle) = (None, None, None, None);
    let (mut template, mut examples, mut into) = (None, None, None);
    let (mut overlay, mut layers, mut dry_run) = (Vec::new(), Vec::new(), false);
    while let Some(arg) = parser.next()? {
        match (name.as_str(), arg) {
            (_, Short('h') | Long("help")) => return Ok(Parsed::Help),
            (_, Value(value)) => values.push(value),
            ("build" | "build-battle" | "build-battle-text" | "build-scenarios", Short('o') | Long("out")) => out = Some(path(&mut parser)?),
            ("build", Long("overlay")) => overlay.push(path(&mut parser)?),
            ("build-battle", Long("with")) => layers.push(path(&mut parser)?),
            ("build-battle-text" | "build-scenarios", Long("battle-pack")) => battle_pack = Some(path(&mut parser)?),
            ("pack-prompt" | "check-cards", Long("world")) => world = Some(path(&mut parser)?),
            ("pack-prompt" | "check-cards", Long("battle")) => battle = Some(path(&mut parser)?),
            ("pack-prompt", Long("template")) => template = Some(path(&mut parser)?),
            ("pack-prompt", Long("examples")) => examples = Some(path(&mut parser)?),
            ("import-cards", Long("into")) => into = Some(path(&mut parser)?),
            ("import-cards", Long("dry-run")) => dry_run = true,
            (_, arg) => return Err(arg.unexpected().into()),
        }
    }
    let cmd = match name.as_str() {
        "build" => { let [dir] = positionals(values, ["DIR"])?; Cmd::Build { dir, out: required(out, "--out")?, overlay } }
        "build-battle" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildBattle { dir, layers, out: required(out, "--out")? } }
        "check-bridge" => { let [world, battle] = positionals(values, ["WORLD", "BATTLE"])?; Cmd::CheckBridge { world, battle } }
        "build-battle-text" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildBattleText { dir, battle_pack: required(battle_pack, "--battle-pack")?, out: required(out, "--out")? } }
        "build-scenarios" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildScenarios { dir, battle_pack: required(battle_pack, "--battle-pack")?, out: required(out, "--out")? } }
        "inventory" => { let [world, battle] = positionals(values, ["WORLD", "BATTLE"])?; Cmd::Inventory { world, battle } }
        "cards-schema" => { positionals(values, [])?; Cmd::CardsSchema }
        "pack-prompt" => { positionals(values, [])?; Cmd::PackPrompt { world: required(world, "--world")?, battle: required(battle, "--battle")?, template: required(template, "--template")?, examples: required(examples, "--examples")? } }
        "import-cards" => { let [dir] = positionals(values, ["DIR"])?; Cmd::ImportCards { dir, into: required(into, "--into")?, dry_run } }
        "check-cards" => { let [dir] = positionals(values, ["DIR"])?; Cmd::CheckCards { dir, world: required(world, "--world")?, battle: required(battle, "--battle")? } }
        other => unreachable!("{other} is in COMMANDS but has no case"),
    };
    Ok(Parsed::Command(cmd))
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

fn main() -> Result<ExitCode> {
    match parse(std::env::args_os().skip(1)) {
        Ok(Parsed::Help) => { #[allow(clippy::print_stdout)] { print!("{HELP}"); } Ok(ExitCode::SUCCESS) }
        Ok(Parsed::Command(cmd)) => { run(cmd)?; Ok(ExitCode::SUCCESS) }
        Err(error) => { eprintln!("error: {error}"); Ok(ExitCode::from(2)) }
    }
}

fn run(cmd: Cmd) -> Result<()> {
    match cmd {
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
                    a2_battle::hex(&pack.fingerprint()),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> ParseResult<Parsed> { parse(args.iter().map(OsString::from)) }
    fn command(args: &[&str]) -> Cmd { match parsed(args) { Ok(Parsed::Command(cmd)) => cmd, Ok(Parsed::Help) => panic!("{args:?} asked for help"), Err(error) => panic!("{args:?}: {error}") } }
    fn error(args: &[&str]) -> String { match parsed(args) { Err(error) => error.to_string(), Ok(_) => panic!("{args:?} parsed") } }

    #[test]
    fn options_come_in_any_order_and_either_spelling() {
        let Cmd::Build { dir, out, overlay } = command(&["build", "-o", "a.pack", "content", "--overlay", "x.kdl", "--overlay=y.kdl"]) else { panic!("not build") };
        assert_eq!((dir, out, overlay), (PathBuf::from("content"), PathBuf::from("a.pack"), vec![PathBuf::from("x.kdl"), PathBuf::from("y.kdl")]));
        let Cmd::Build { out, overlay, .. } = command(&["build", "content", "--out=b.pack"]) else { panic!("not build") };
        assert_eq!((out, overlay.is_empty()), (PathBuf::from("b.pack"), true));
    }

    #[test]
    fn layers_keep_their_order() {
        let Cmd::BuildBattle { layers, .. } = command(&["build-battle", "content", "--with", "b", "--with", "a", "-o", "o"]) else { panic!("not build-battle") };
        assert_eq!(layers, [PathBuf::from("b"), PathBuf::from("a")]);
    }

    #[test]
    fn import_cards_dry_run_is_off_unless_given() {
        let Cmd::ImportCards { dry_run, .. } = command(&["import-cards", "d", "--into", "content"]) else { panic!("not import-cards") };
        assert!(!dry_run);
        let Cmd::ImportCards { dry_run, .. } = command(&["import-cards", "d", "--into", "content", "--dry-run"]) else { panic!("not import-cards") };
        assert!(dry_run);
    }

    #[test]
    fn help_is_accepted_at_the_top_and_after_a_command() {
        assert!(matches!(parsed(&["--help"]), Ok(Parsed::Help)));
        assert!(matches!(parsed(&["build", "-h"]), Ok(Parsed::Help)));
    }

    #[test]
    fn mistakes_name_the_offending_argument() {
        assert!(error(&["frobnicate"]).contains("frobnicate"));
        assert!(error(&["build", "content", "-o", "x", "--bogus"]).contains("--bogus"));
        assert!(error(&["build", "content", "--overlay", "x"]).contains("--out"));
        assert!(error(&["build", "content", "--out"]).contains("--out"));
        assert!(error(&["build", "content", "-o"]).contains("-o"));
        assert!(error(&["build", "a", "b", "-o", "x"]).contains("'b'"));
        assert!(error(&["check-bridge", "content"]).contains("BATTLE"));
        assert!(error(&["cards-schema", "--out", "x"]).contains("--out"));
    }
}
