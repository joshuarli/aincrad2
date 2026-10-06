mod cards;
mod import;
mod import_floors;
mod import_goods;
mod import_life;
mod life;
mod life_check;
mod near;
mod pack;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use lexopt::prelude::*;

const HELP: &str = "Check and import aincrad2 content cards

Usage: a2-cards <COMMAND>

Commands:
  inventory <WORLD> <BATTLE>
      Print what the world and battle packs already define, as JSON: what a content pack is written against.
  cards-schema
      Print the JSON Schema of one part of a content-card pack.
  pack-prompt --world <WORLD> --battle <BATTLE> --template <TEMPLATE> --examples <EXAMPLES>
      Print the prompt that asks for a content-card pack, from its template and what exists now.
      --examples is a directory of example parts shown in the prompt; they must themselves pass the check.
  import-cards <DIR> --into <INTO> [--dry-run]
      Write a checked directory of content-card parts into a content tree as its own source files.
      An arsenal pack becomes weapon types, statuses, body plans and floors; a life pack becomes every
      kind the world pack has a table for, and its cast is checked and left to the files kept by hand.
      What is written is tried on a copy first, and the tree is touched only if the copy builds.
      --into is the content tree to read what exists from and to write into; --dry-run says what
      would be written and changes nothing.
  check-cards <DIR> --world <WORLD> --battle <BATTLE>
      Check a directory of content-card parts (`*.json`) against themselves and against what the packs already define.
      The cards say which kind of pack the directory is: an arsenal pack or a life pack, never both.

Options:
  -h, --help  Print this help (also accepted after a command)
";

/// Every command name `parse` accepts, so an unknown one is reported before its options are read.
const COMMANDS: [&str; 5] = ["inventory", "cards-schema", "pack-prompt", "import-cards", "check-cards"];

enum Cmd {
    Inventory { world: PathBuf, battle: PathBuf },
    CardsSchema,
    PackPrompt { world: PathBuf, battle: PathBuf, template: PathBuf, examples: PathBuf },
    ImportCards { dir: PathBuf, into: PathBuf, dry_run: bool },
    CheckCards { dir: PathBuf, world: PathBuf, battle: PathBuf },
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
    let (mut world, mut battle) = (None, None);
    let (mut template, mut examples, mut into) = (None, None, None);
    let mut dry_run = false;
    while let Some(arg) = parser.next()? {
        match (name.as_str(), arg) {
            (_, Short('h') | Long("help")) => return Ok(Parsed::Help),
            (_, Value(value)) => values.push(value),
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
        "inventory" => { let [world, battle] = positionals(values, ["WORLD", "BATTLE"])?; Cmd::Inventory { world, battle } }
        "cards-schema" => { positionals(values, [])?; Cmd::CardsSchema }
        "pack-prompt" => { positionals(values, [])?; Cmd::PackPrompt { world: required(world, "--world")?, battle: required(battle, "--battle")?, template: required(template, "--template")?, examples: required(examples, "--examples")? } }
        "import-cards" => { let [dir] = positionals(values, ["DIR"])?; Cmd::ImportCards { dir, into: required(into, "--into")?, dry_run } }
        "check-cards" => { let [dir] = positionals(values, ["DIR"])?; Cmd::CheckCards { dir, world: required(world, "--world")?, battle: required(battle, "--battle")? } }
        other => unreachable!("{other} is in COMMANDS but has no case"),
    };
    Ok(Parsed::Command(cmd))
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
        Cmd::Inventory { world, battle } => {
            let inventory = cards::Inventory::of(&a2_cardinal::compile(&world)?, &a2_cardinal::battle::compile_battle(&battle)?);
            #[allow(clippy::print_stdout)]
            {
                println!("{}", inventory.to_json());
            }
            Ok(())
        }
        Cmd::CardsSchema => {
            #[allow(clippy::print_stdout)]
            {
                println!("{}", cards::schema());
            }
            Ok(())
        }
        Cmd::PackPrompt { world, battle, template, examples } => {
            let inventory = cards::Inventory::of(&a2_cardinal::compile(&world)?, &a2_cardinal::battle::compile_battle(&battle)?);
            let parts = cards::read(&examples)?;
            let problems = cards::check(&parts, &inventory);
            if !problems.is_empty() { return Err(format!("the example parts do not pass the check:\n{}", problems.join("\n")).into()); }
            let mut shown = Vec::new();
            for path in cards::files(&examples)? {
                shown.push((path.file_name().and_then(|name| name.to_str()).unwrap_or("part.json").to_owned(), std::fs::read_to_string(&path)?));
            }
            let template = std::fs::read_to_string(&template)?;
            let prompt = cards::prompt(&template, &inventory, &shown)?;
            #[allow(clippy::print_stdout)]
            {
                print!("{prompt}");
            }
            Ok(())
        }
        Cmd::ImportCards { dir, into, dry_run } => {
            let (imported, kept) = match pack::read(&dir)? {
                pack::Pack::Arsenal(parts) => {
                    // The cards are read against the tree without what an earlier arsenal import
                    // wrote into it: that is the pack's own, to be written again.
                    let (inventory, engine) = import::authored(&into, import::owns)?;
                    let imported = import::import(&parts, &inventory, &engine);
                    let kept = if dry_run { Vec::new() } else { import::apply(&into, &imported, import::owns)? };
                    (imported, kept)
                }
                pack::Pack::Life(parts) => import_life::into(&into, &parts, dry_run)?,
            };
            #[allow(clippy::print_stdout)]
            {
                for note in &imported.notes { println!("note: {note}"); }
                for path in &kept { println!("kept: {path} is no longer an imported file and was left as it is"); }
                println!("{} files{}, {} notes", imported.files.len(), if dry_run { " would be written" } else { " written" }, imported.notes.len());
            }
            Ok(())
        }
        Cmd::CheckCards { dir, world, battle } => {
            let inventory = cards::Inventory::of(&a2_cardinal::compile(&world)?, &a2_cardinal::battle::compile_battle(&battle)?);
            // A pack is checked against what the packs hold apart from what an import of its own
            // kind wrote into them: a card is not a second definition of what it became.
            let authored = |owns: fn(&str) -> bool| -> Result<cards::Inventory> {
                let mut own = import::brought(&world, owns)?;
                if battle != world { own.extend(import::brought(&battle, owns)?); }
                Ok(inventory.clone().without(&own))
            };
            let (parts, cards, problems, allowed) = match pack::read(&dir)? {
                pack::Pack::Arsenal(parts) => (parts.len(), parts.iter().map(|part| part.cards.len()).sum::<usize>(), cards::check(&parts, &authored(import::owns)?), Vec::new()),
                pack::Pack::Life(parts) => { let checked = life_check::check(&parts, &authored(import_life::owns)?); (parts.len(), parts.iter().map(|part| part.cards.len()).sum::<usize>(), checked.problems, checked.allowed) }
            };
            #[allow(clippy::print_stdout)]
            {
                for allowance in &allowed { println!("allowed: {allowance}"); }
                for problem in &problems { println!("{problem}"); }
                println!("{parts} parts, {cards} cards, {} problems{}", problems.len(), if allowed.is_empty() { String::new() } else { format!(", {} allowed", allowed.len()) });
            }
            if problems.is_empty() { Ok(()) } else { Err(format!("the pack has {} problems", problems.len()).into()) }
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
    fn import_cards_dry_run_is_off_unless_given() {
        let Cmd::ImportCards { dry_run, .. } = command(&["import-cards", "d", "--into", "content"]) else { panic!("not import-cards") };
        assert!(!dry_run);
        let Cmd::ImportCards { dry_run, .. } = command(&["import-cards", "d", "--into", "content", "--dry-run"]) else { panic!("not import-cards") };
        assert!(dry_run);
    }

    #[test]
    fn card_commands_require_their_inputs() {
        assert!(error(&["check-cards", "cards", "--world", "content"]).contains("--battle"));
        assert!(error(&["cards-schema", "--out", "x"]).contains("--out"));
        assert!(error(&["build"]).contains("unknown command"));
        assert!(matches!(parsed(&["cards-schema", "--help"]), Ok(Parsed::Help)));
        assert!(matches!(command(&["inventory", "world", "battle"]), Cmd::Inventory { .. }));
    }
}
