mod cards;
mod frontier;
mod frontier_check;
mod frontier_scale;
mod import;
mod import_floors;
mod import_frontier;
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
  pack-prompt --world <WORLD> --battle <BATTLE> --template <TEMPLATE> --examples <EXAMPLES> --floors <FIRST-LAST>
      Print the prompt that asks for a content-card pack of floors FIRST to LAST (11 to 100), from its template, what exists
      now and the ladder's levels and money for those floors.
      --examples is a directory of example parts shown in the prompt; they must themselves pass the check.
  import-cards <DIR>... --into <INTO> [--dry-run] [--deepen <FLOOR>]...
      Write a checked pack of content-card parts into a content tree as its own source files.
      An arsenal pack becomes weapon types, statuses, body plans and floors; a life pack becomes every
      kind the world pack has a table for, and its cast is checked and left to the files kept by hand.
      A pack that lies in several directories is given as all of them, and they are read as one pack:
      an import writes the whole of its kind of pack, so what is left out is removed from the tree.
      What is written is tried on a copy first, and the tree is touched only if the copy builds, both
      as the tree builds and with every floor the tree holds built.
      --into is the content tree to read what exists from and to write into; --dry-run says what
      would be written and changes nothing.
      A frontier pack (parts named floor-NN-bestiary, -country, -places) is given beside the arsenal
      pack whose floors it rewrites, and the two are written as one. A floor the tree keeps by hand
      gets only its new places to live, unless --deepen names it: then its field boss, new creatures
      and labyrinth levels are written too, in files of their own, and every way kept by hand that
      would skip the levels now written between two places of its climb is taken out of its file.
  check-cards <DIR>... --world <WORLD> --battle <BATTLE>
      Check a pack of content-card parts (`*.json`) against themselves and against what the packs already define.
      A frontier pack is given beside the arsenal pack whose floors it rewrites: the arsenal parts
      are read as what it is written against, and only the frontier parts are checked.
      The cards say which kind of pack it is: an arsenal pack or a life pack, never both. Several
      directories are read as one pack. A life pack is checked against the trees with every floor it
      describes built, whether or not a tree's manifest lists that floor.

Options:
  -h, --help  Print this help (also accepted after a command)
";

/// Every command name `parse` accepts, so an unknown one is reported before its options are read.
const COMMANDS: [&str; 4] = ["inventory", "pack-prompt", "import-cards", "check-cards"];

enum Cmd {
    Inventory { world: PathBuf, battle: PathBuf },
    PackPrompt { world: PathBuf, battle: PathBuf, template: PathBuf, examples: PathBuf, floors: frontier_scale::RequestedFloors },
    ImportCards { dirs: Vec<PathBuf>, into: PathBuf, dry_run: bool, deepen: Vec<u8> },
    CheckCards { dirs: Vec<PathBuf>, world: PathBuf, battle: PathBuf },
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

/// The directories a pack lies in: one at least.
fn directories(values: Vec<OsString>) -> ParseResult<Vec<PathBuf>> {
    if values.is_empty() { return Err("missing argument <DIR>".into()); }
    Ok(values.into_iter().map(PathBuf::from).collect())
}

fn requested_floors(text: &str) -> ParseResult<frontier_scale::RequestedFloors> {
    let (first, last) = text.split_once('-').ok_or_else(|| format!("--floors takes FIRST-LAST, such as 11-20, not '{text}'"))?;
    Ok(frontier_scale::RequestedFloors::new(first.parse()?, last.parse()?)?)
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
    let (mut template, mut examples, mut into, mut floors) = (None, None, None, None);
    let mut dry_run = false;
    let mut deepen = Vec::new();
    while let Some(arg) = parser.next()? {
        match (name.as_str(), arg) {
            (_, Short('h') | Long("help")) => return Ok(Parsed::Help),
            (_, Value(value)) => values.push(value),
            ("pack-prompt" | "check-cards", Long("world")) => world = Some(path(&mut parser)?),
            ("pack-prompt" | "check-cards", Long("battle")) => battle = Some(path(&mut parser)?),
            ("pack-prompt", Long("template")) => template = Some(path(&mut parser)?),
            ("pack-prompt", Long("examples")) => examples = Some(path(&mut parser)?),
            ("pack-prompt", Long("floors")) => floors = Some(requested_floors(&parser.value()?.string()?)?),
            ("import-cards", Long("into")) => into = Some(path(&mut parser)?),
            ("import-cards", Long("dry-run")) => dry_run = true,
            ("import-cards", Long("deepen")) => deepen.push(parser.value()?.parse()?),
            (_, arg) => return Err(arg.unexpected().into()),
        }
    }
    let cmd = match name.as_str() {
        "inventory" => { let [world, battle] = positionals(values, ["WORLD", "BATTLE"])?; Cmd::Inventory { world, battle } }
        "pack-prompt" => { positionals(values, [])?; Cmd::PackPrompt { world: required(world, "--world")?, battle: required(battle, "--battle")?, template: required(template, "--template")?, examples: required(examples, "--examples")?, floors: required(floors, "--floors")? } }
        "import-cards" => Cmd::ImportCards { dirs: directories(values)?, into: required(into, "--into")?, dry_run, deepen },
        "check-cards" => Cmd::CheckCards { dirs: directories(values)?, world: required(world, "--world")?, battle: required(battle, "--battle")? },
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
        Cmd::PackPrompt { world, battle, template, examples, floors } => {
            let inventory = cards::Inventory::of(&a2_cardinal::compile(&world)?, &a2_cardinal::battle::compile_battle(&battle)?);
            let parts = cards::read(&examples)?;
            let problems = cards::check(&parts, &inventory);
            if !problems.is_empty() { return Err(format!("the example parts do not pass the check:\n{}", problems.join("\n")).into()); }
            let mut shown = Vec::new();
            for path in cards::files(&examples)? {
                shown.push((path.file_name().and_then(|name| name.to_str()).unwrap_or("part.json").to_owned(), std::fs::read_to_string(&path)?));
            }
            let template = std::fs::read_to_string(&template)?;
            let prompt = cards::prompt(&template, &inventory, &shown, floors)?;
            #[allow(clippy::print_stdout)]
            {
                print!("{prompt}");
            }
            Ok(())
        }
        Cmd::ImportCards { dirs, into, dry_run, deepen } => {
            let (imported, kept) = match pack::read(&dirs)? {
                pack::Pack::Arsenal(parts, rewrites) => import::into(&into, &parts, &rewrites, &deepen, dry_run)?,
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
        Cmd::CheckCards { dirs, world, battle } => {
            let pack = pack::read(&dirs)?;
            // A life pack names the zones, creatures and shops of every floor it describes,
            // so it is read against the trees with those floors built.
            let floors = match &pack { pack::Pack::Arsenal(_, rewrites) => rewrites.iter().filter_map(|part| frontier::part_of(&part.part)).map(|(floor, _)| floor).collect(), pack::Pack::Life(parts) => import_life::floors(parts) };
            let read_world = import::Reading::of(&world, &floors)?;
            let read_battle = if battle == world { None } else { Some(import::Reading::of(&battle, &floors)?) };
            let (world, battle) = (read_world.path(), read_battle.as_ref().map_or(read_world.path(), import::Reading::path));
            let compiled = a2_cardinal::compile(world)?;
            let inventory = cards::Inventory::of(&compiled, &a2_cardinal::battle::compile_battle(battle)?);
            // A pack is checked against what the packs hold apart from what an import of its own
            // kind wrote into them: a card is not a second definition of what it became.
            let brought = |owns: fn(&str) -> bool| -> Result<Vec<(String, String, String)>> {
                let mut own = import::brought(world, owns)?;
                if battle != world { own.extend(import::brought(battle, owns)?); }
                Ok(own)
            };
            let authored = |owns: fn(&str) -> bool| -> Result<cards::Inventory> { Ok(inventory.clone().without(&brought(owns)?)) };
            let (parts, cards, problems, allowed, superseded) = match pack {
                pack::Pack::Arsenal(parts, rewrites) if rewrites.is_empty() => (parts.len(), parts.iter().map(|part| part.cards.len()).sum::<usize>(), cards::check(&parts, &authored(import::owns)?), Vec::new(), Vec::new()),
                // The arsenal parts beside a frontier pack are what it is written against: they are read, and checked by themselves.
                pack::Pack::Arsenal(parts, rewrites) => { let own = brought(import::owns)?; let checked = frontier_check::check(&rewrites, &parts, &inventory, &inventory.clone().without(&own), &compiled, &own, &import::taken_over(world, import::any_path)?); (rewrites.len(), rewrites.iter().map(|part| part.cards.len()).sum::<usize>(), checked.problems, checked.allowed, checked.superseded) }
                pack::Pack::Life(parts) => { let checked = life_check::check(&parts, &authored(import_life::owns)?, &import::taken_over(world, import_life::owns)?); (parts.len(), parts.iter().map(|part| part.cards.len()).sum::<usize>(), checked.problems, checked.allowed, checked.superseded) }
            };
            #[allow(clippy::print_stdout)]
            {
                for allowance in &allowed { println!("allowed: {allowance}"); }
                for card in &superseded { println!("superseded by what the tree keeps by hand: {card}"); }
                for problem in &problems { println!("{problem}"); }
                let mut tally = String::new();
                if !allowed.is_empty() { tally.push_str(&format!(", {} allowed", allowed.len())); }
                if !superseded.is_empty() { tally.push_str(&format!(", {} superseded", superseded.len())); }
                println!("{parts} parts, {cards} cards, {} problems{tally}", problems.len());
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
        assert!(error(&["pack-prompt", "--world", "w", "--battle", "b", "--template", "t"]).contains("--examples"));
        assert!(error(&["build"]).contains("unknown command"));
        assert!(error(&["cards-schema"]).contains("unknown command"));
        assert!(matches!(parsed(&["pack-prompt", "--help"]), Ok(Parsed::Help)));
        assert!(matches!(command(&["inventory", "world", "battle"]), Cmd::Inventory { .. }));
    }

    #[test]
    fn a_prompt_is_asked_for_floors_the_ladder_scales() {
        let ask = |floors: &[&str]| { let mut args = vec!["pack-prompt", "--world", "w", "--battle", "b", "--template", "t", "--examples", "e"]; args.extend_from_slice(floors); parsed(&args) };
        let Ok(Parsed::Command(Cmd::PackPrompt { floors, .. })) = ask(&["--floors", "11-20"]) else { panic!("11-20 did not parse") };
        assert_eq!((floors.first(), floors.last()), (11, 20));
        let refused = |floors: &str| match ask(&["--floors", floors]) { Err(error) => error.to_string(), Ok(_) => panic!("{floors} parsed") };
        assert!(match ask(&[]) { Err(error) => error.to_string(), Ok(_) => panic!("floors were not required") }.contains("--floors"));
        for floors in ["1-10", "10-20", "11-101", "0-11", "20-11"] { assert!(refused(floors).contains("floors"), "{floors}"); }
        assert!(refused("11").contains("FIRST-LAST") && refused("a-b").contains("invalid digit"));
    }

    #[test]
    fn a_pack_is_given_as_every_directory_it_lies_in() {
        let Cmd::CheckCards { dirs, .. } = command(&["check-cards", "first", "second", "--world", "w", "--battle", "b"]) else { panic!("not check-cards") };
        assert_eq!(dirs, [PathBuf::from("first"), PathBuf::from("second")]);
        let Cmd::ImportCards { dirs, deepen, .. } = command(&["import-cards", "first", "--into", "content", "second", "--deepen", "1"]) else { panic!("not import-cards") };
        assert_eq!(deepen, [1]);
        assert_eq!(dirs, [PathBuf::from("first"), PathBuf::from("second")]);
        assert!(error(&["check-cards", "--world", "w", "--battle", "b"]).contains("<DIR>"));
        assert!(error(&["import-cards", "--into", "content"]).contains("<DIR>"));
    }
}
