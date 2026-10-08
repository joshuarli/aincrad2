use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use lexopt::prelude::*;

const HELP: &str = "Compile aincrad2 content packs

Usage: a2-cardinal <COMMAND>

Commands:
  build <DIR> -o, --out <OUT> [--overlay <OVERLAY>]...
      Compile a pack directory into a .pack file.
  build-battle <DIR> -o, --out <OUT> [--with <LAYER>]...
      Compile a battle rules directory into a battle pack. Each --with is a further
      directory layered on top of the first, in order.
  check-bridge <WORLD> <BATTLE>
      Fail unless every world monster, weapon, armor, remedy and field tool has exactly one battle counterpart.
  build-battle-text <DIR> --battle-pack <BATTLE_PACK> -o, --out <OUT>
      Compile a battle narration directory against a compiled battle pack.
  build-scenarios <DIR> --battle-pack <BATTLE_PACK> -o, --out <OUT>
      Compile scenario files against a compiled battle pack.
  build-story <DIR> --world-pack <WORLD_PACK> -o, --out <OUT> [--overlay <OVERLAY>]...
      Compile observer patterns against a world pack's chronicle schemas.
  story-explain <DIR> <STORYLET> [--overlay <OVERLAY>]...
      Show the backward binding plan for an observer pattern.
  build-codex <DIR> -o, --out <OUT>
      Compile what is said of the world's things against the world pack of the same tree.
  build-telling <DIR> -o, --out <OUT>
      Compile the words the world is told in against the world pack of the same tree.
  codex-gaps <DIR>
      List every item, place and creature of the tree's world pack the codex leaves unsaid.

Options:
  -h, --help  Print this help (also accepted after a command)
";

/// Every command name `parse` accepts, so an unknown one is reported before its options are read.
const COMMANDS: [&str; 10] = ["build", "build-battle", "check-bridge", "build-battle-text", "build-scenarios", "build-story", "story-explain", "build-codex", "build-telling", "codex-gaps"];

enum Cmd {
    Build { dir: PathBuf, out: PathBuf, overlay: Vec<PathBuf> },
    BuildBattle { dir: PathBuf, layers: Vec<PathBuf>, out: PathBuf },
    CheckBridge { world: PathBuf, battle: PathBuf },
    BuildBattleText { dir: PathBuf, battle_pack: PathBuf, out: PathBuf },
    BuildScenarios { dir: PathBuf, battle_pack: PathBuf, out: PathBuf },
    BuildStory { dir: PathBuf, world_pack: PathBuf, out: PathBuf, overlay: Vec<PathBuf> },
    StoryExplain { dir: PathBuf, storylet: String, overlay: Vec<PathBuf> },
    BuildCodex { dir: PathBuf, out: PathBuf },
    BuildTelling { dir: PathBuf, out: PathBuf },
    CodexGaps { dir: PathBuf },
}

enum Parsed { Help, Command(Cmd) }

type ParseResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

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
    let (mut out, mut battle_pack, mut world_pack) = (None, None, None);
    let (mut overlay, mut layers) = (Vec::new(), Vec::new());
    while let Some(arg) = parser.next()? {
        match (name.as_str(), arg) {
            (_, Short('h') | Long("help")) => return Ok(Parsed::Help),
            (_, Value(value)) => values.push(value),
            ("build" | "build-battle" | "build-battle-text" | "build-scenarios" | "build-story" | "build-codex" | "build-telling", Short('o') | Long("out")) => out = Some(path(&mut parser)?),
            ("build" | "build-story" | "story-explain", Long("overlay")) => overlay.push(path(&mut parser)?),
            ("build-battle", Long("with")) => layers.push(path(&mut parser)?),
            ("build-battle-text" | "build-scenarios", Long("battle-pack")) => battle_pack = Some(path(&mut parser)?),
            ("build-story", Long("world-pack")) => world_pack = Some(path(&mut parser)?),
            (_, arg) => return Err(arg.unexpected().into()),
        }
    }
    let cmd = match name.as_str() {
        "build" => { let [dir] = positionals(values, ["DIR"])?; Cmd::Build { dir, out: required(out, "--out")?, overlay } }
        "build-battle" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildBattle { dir, layers, out: required(out, "--out")? } }
        "check-bridge" => { let [world, battle] = positionals(values, ["WORLD", "BATTLE"])?; Cmd::CheckBridge { world, battle } }
        "build-battle-text" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildBattleText { dir, battle_pack: required(battle_pack, "--battle-pack")?, out: required(out, "--out")? } }
        "build-scenarios" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildScenarios { dir, battle_pack: required(battle_pack, "--battle-pack")?, out: required(out, "--out")? } }
        "build-story" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildStory { dir, world_pack: required(world_pack, "--world-pack")?, out: required(out, "--out")?, overlay } }
        "story-explain" => { let [dir, storylet] = <[OsString; 2]>::try_from(values).map_err(|values| format!("{}", if values.is_empty() { "missing argument <DIR>" } else if values.len()==1 { "missing argument <STORYLET>" } else { "unexpected extra argument" }))?; Cmd::StoryExplain { dir: PathBuf::from(dir), storylet: storylet.into_string().map_err(|_| "storylet names must be valid UTF-8")?, overlay } }
        "build-codex" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildCodex { dir, out: required(out, "--out")? } }
        "build-telling" => { let [dir] = positionals(values, ["DIR"])?; Cmd::BuildTelling { dir, out: required(out, "--out")? } }
        "codex-gaps" => { let [dir] = positionals(values, ["DIR"])?; Cmd::CodexGaps { dir } }
        other => unreachable!("{other} is in COMMANDS but has no case"),
    };
    Ok(Parsed::Command(cmd))
}

fn write(out: &std::path::Path, bytes: Vec<u8>, fingerprint: [u8; 32]) -> Result<()> {
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, bytes)?;
    #[allow(clippy::print_stdout)]
    {
        println!("{} {}", a2_battle::hex(&fingerprint), out.display());
    }
    Ok(())
}

fn main() -> ExitCode {
    match parse(std::env::args_os().skip(1)) {
        Ok(Parsed::Help) => { #[allow(clippy::print_stdout)] { print!("{HELP}"); } ExitCode::SUCCESS }
        Ok(Parsed::Command(cmd)) => match run(cmd) { Ok(()) => ExitCode::SUCCESS, Err(error) => { eprintln!("error: {error}"); ExitCode::FAILURE } },
        Err(error) => { eprintln!("error: {error}"); ExitCode::from(2) }
    }
}

fn run(cmd: Cmd) -> Result<()> {
    match cmd {
        Cmd::Build { dir, out, overlay } => {
            let pack = a2_cardinal::compile_with_overlays(&dir, &overlay)?;
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&out, pack.to_bytes())?;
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
                println!("every world monster, weapon, armor, remedy and field tool has one battle counterpart");
            }
            Ok(())
        }
        Cmd::BuildBattleText { dir, battle_pack, out } => {
            let bytes = std::fs::read(&battle_pack)?;
            let pack = a2_battle::BattlePack::from_bytes(&bytes).map_err(|error| format!("{}: {error}", battle_pack.display()))?;
            let text = a2_cardinal::battle::text::compile_text(&dir, &pack)?;
            write(&out, text.to_bytes(), text.fingerprint())
        }
        Cmd::BuildScenarios { dir, battle_pack, out } => {
            let bytes = std::fs::read(&battle_pack)?;
            let pack = a2_battle::BattlePack::from_bytes(&bytes).map_err(|error| format!("{}: {error}", battle_pack.display()))?;
            let scenarios = a2_cardinal::battle::compile_scenarios(&dir, &pack)?;
            let bytes = scenarios.to_bytes();
            let fingerprint = *blake3::hash(&bytes).as_bytes();
            write(&out, bytes, fingerprint)
        }
        Cmd::BuildStory { dir, world_pack, out, overlay } => {
            let world_bytes = std::fs::read(&world_pack)?;
            let world = a2_content::Content::from_bytes(&world_bytes).map_err(|error| format!("{}: {error}", world_pack.display()))?;
            let pack = a2_cardinal::story::compile(&dir, &overlay, &world)?;
            if let Some(parent) = out.parent() { std::fs::create_dir_all(parent)?; }
            let bytes = pack.to_bytes();
            std::fs::write(&out, &bytes)?;
            #[allow(clippy::print_stdout)] { println!("{} {}", a2_battle::hex(&pack.fingerprint()), out.display()); }
            Ok(())
        }
        Cmd::BuildCodex { dir, out } => {
            let world = a2_cardinal::compile(&dir)?;
            let pack = a2_cardinal::codex::compile(&dir, &world)?;
            write(&out, pack.to_bytes(), pack.fingerprint())
        }
        Cmd::BuildTelling { dir, out } => {
            let world = a2_cardinal::compile(&dir)?;
            let pack = a2_cardinal::telling::compile(&dir, &world)?;
            write(&out, pack.to_bytes(), pack.fingerprint())
        }
        Cmd::CodexGaps { dir } => {
            let world = a2_cardinal::compile(&dir)?;
            let pack = a2_cardinal::codex::compile(&dir, &world)?;
            let gaps = a2_cardinal::codex::gaps(&world, &pack);
            #[allow(clippy::print_stdout)]
            { for gap in &gaps { println!("{gap}"); } println!("{} unsaid", gaps.len()); }
            Ok(())
        }
        Cmd::StoryExplain { dir, storylet, overlay } => {
            let world = a2_cardinal::compile_with_overlays(&dir, &overlay)?;
            let pack = a2_cardinal::story::compile(&dir, &overlay, &world)?;
            println!("{}", pack.program()?.explain(&storylet)?);
            Ok(())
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
        assert!(error(&["cards-schema"]).contains("unknown command"));
    }
}
