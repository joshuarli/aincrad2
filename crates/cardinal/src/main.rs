use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use lexopt::prelude::*;

const HELP: &str = "Compile aincrad2 content packs

Usage: a2-cardinal <COMMAND>

Commands:
  calibration export-default --out <PROFILE>
      Write the baseline calibration profile as JSON.
  calibration validate <PROFILE>
      Check a calibration profile and print its digest.
  calibration catalogue --out <CATALOGUE>
      Write the catalogue of calibration parameters as JSON.
  calibration grid <PLAN> --parent <PROFILE> --out <DIR>
      Generate candidate profiles from a grid plan over a parent profile into a new directory DIR.
  release diff <BASELINE> <CANDIDATE> [--json]
      Compare two releases: calibration, effective values, authored inputs, engine, formats, provenance and definitions.
      --json prints the full difference as JSON.
  release build <DIR> --out <OUT> [--calibration <PROFILE>] [--overlay <OVERLAY>]... [--players <N>] [--floors <N>]
      Freeze all six packs into an experimental immutable release directory.
  release inspect <DIR> [--json]
      Inspect verified payloads and deterministic build provenance.
  release verify <DIR>
      Verify every payload and compatibility with this execution engine.
  scene export <RELEASE> --out <OUT>
      Write the release's compiled scene catalog for the client.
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
  telling-gaps <DIR>
      List every kind of chronicle event whose sentence still leaves a field of its own event unsaid (the kinds the telling pack marks `pending`).
  codex-gaps <DIR>
      List every item, place and creature of the tree's world pack the codex leaves unsaid.

Options:
  -h, --help  Print this help (also accepted after a command); a bare a2-cardinal prints it too

Examples:
  a2-cardinal calibration export-default --out target/baseline.json
  a2-cardinal calibration validate calibration/baseline.json
  a2-cardinal calibration catalogue --out target/catalogue.json
  a2-cardinal calibration grid calibration/example-grid.json --parent calibration/baseline.json --out target/candidates
  a2-cardinal release diff dist/baseline.a2 dist/candidate.a2 --json
  a2-cardinal release build content --out dist/local.a2 --players 200 --floors 3
  a2-cardinal release inspect dist/local.a2 --json
  a2-cardinal release verify dist/local.a2
  a2-cardinal scene export dist/local.a2 --out target/scenes.json
  a2-cardinal build content -o target/content/world.pack --overlay experiments/overlay
  a2-cardinal build-battle content -o target/content/battle.pack --with tests/battle/content
  a2-cardinal check-bridge content content
  a2-cardinal build-battle-text content --battle-pack target/content/battle.pack -o target/content/battle-text.pack
  a2-cardinal build-scenarios tests/battle/scenarios --battle-pack target/content/battle-test.pack -o target/content/scenarios.pack
  a2-cardinal build-story content --world-pack target/content/world.pack -o target/content/story.pack
  a2-cardinal story-explain content some-storylet
  a2-cardinal build-codex content -o target/content/codex.pack
  a2-cardinal build-telling content -o target/content/telling.pack
  a2-cardinal telling-gaps content
  a2-cardinal codex-gaps content
";

/// Every command name `parse` accepts, so an unknown one is reported before its options are read.
const COMMANDS: [&str; 14] = ["release", "calibration", "scene", "build", "build-battle", "check-bridge", "build-battle-text", "build-scenarios", "build-story", "story-explain", "build-codex", "build-telling", "codex-gaps", "telling-gaps"];

enum Cmd {
    ReleaseBuild { dir: PathBuf, out: PathBuf, overlay: Vec<PathBuf>, players: Option<u16>, floors: Option<u8>, calibration: Option<PathBuf> },
    Calibration(CalibrationCmd),
    ReleaseDiff { baseline: PathBuf, candidate: PathBuf, json: bool },
    ReleaseInspect { dir: PathBuf, json: bool },
    ReleaseVerify { dir: PathBuf },
    SceneExport { release: PathBuf, out: PathBuf },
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
    TellingGaps { dir: PathBuf },
}

enum CalibrationCmd {
    ExportDefault {out:PathBuf}, Validate {profile:PathBuf}, Catalogue {out:PathBuf},
    Grid {plan:PathBuf,parent:PathBuf,out:PathBuf},
}
#[derive(serde::Serialize)]
struct CatalogItem { kind: a2_base::ids::ItemKindId, name: String }
#[derive(serde::Serialize)]
struct CatalogVendor { vendor: a2_base::ids::VendorId, name: String, location: a2_base::ids::LocationId }
#[derive(serde::Serialize)]
struct SceneCatalog { release: String, scenes: Vec<a2_content::SceneDescription>, items: Vec<CatalogItem>, vendors: Vec<CatalogVendor> }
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
    let mut name = match parser.next()? {
        Some(Short('h') | Long("help")) => return Ok(Parsed::Help),
        Some(Value(name)) => name.string()?,
        Some(arg) => return Err(arg.unexpected().into()),
        None => return Ok(Parsed::Help),
    };
    if !COMMANDS.contains(&name.as_str()) { return Err(format!("unknown command '{name}'; see --help").into()); }
    if name=="release" || name=="calibration" || name=="scene" {
        let family=name.clone();
        let subcommand=match parser.next()? {
            Some(Short('h') | Long("help"))=>return Ok(Parsed::Help),
            Some(Value(value))=>value.string()?,
            Some(arg)=>return Err(arg.unexpected().into()),
            None=>return Err(format!("missing {family} command; use {}",if family=="release" {"build, inspect, verify or diff"}else if family=="scene" {"export"}else{"export-default, validate, catalogue or grid"}).into()),
        };
        if !(if family=="release" { &["build","inspect","verify","diff"][..] } else if family=="scene" { &["export"][..] } else { &["export-default","validate","catalogue","grid"][..] }).contains(&subcommand.as_str()) { return Err(format!("unknown {family} command '{subcommand}'").into()); }
        name=format!("{family}-{subcommand}");
    }
    let (mut players,mut floors,mut json)=(None,None,false);
    let (mut calibration, mut parent)=(None,None);
    let mut values = Vec::new();
    let (mut out, mut battle_pack, mut world_pack) = (None, None, None);
    let (mut overlay, mut layers) = (Vec::new(), Vec::new());
    while let Some(arg) = parser.next()? {
        match (name.as_str(), arg) {
            (_, Short('h') | Long("help")) => return Ok(Parsed::Help),
            (_, Value(value)) => values.push(value),
            ("calibration-export-default" | "calibration-catalogue" | "calibration-grid" | "release-build" | "scene-export" | "build" | "build-battle" | "build-battle-text" | "build-scenarios" | "build-story" | "build-codex" | "build-telling", Short('o') | Long("out")) => out = Some(path(&mut parser)?),
            ("release-build" | "build" | "build-story" | "story-explain", Long("overlay")) => overlay.push(path(&mut parser)?),
            ("build-battle", Long("with")) => layers.push(path(&mut parser)?),
            ("build-battle-text" | "build-scenarios", Long("battle-pack")) => battle_pack = Some(path(&mut parser)?),
            ("build-story", Long("world-pack")) => world_pack = Some(path(&mut parser)?),
            ("release-build",Long("players"))=>players=Some(parser.value()?.string()?.parse::<u16>().map_err(|_|"--players must fit an unsigned 16-bit integer")?),
            ("release-build",Long("floors"))=>floors=Some(parser.value()?.string()?.parse::<u8>().map_err(|_|"--floors must fit an unsigned 8-bit integer")?),
            ("release-build",Long("calibration"))=>calibration=Some(path(&mut parser)?),
            ("calibration-grid",Long("parent"))=>parent=Some(path(&mut parser)?),
            ("release-inspect" | "release-diff",Long("json"))=>json=true,
            (_, arg) => return Err(arg.unexpected().into()),
        }
    }
    let cmd = match name.as_str() {
        "release-build"=>{ let [dir]=positionals(values,["DIR"])?; Cmd::ReleaseBuild {dir,out:required(out,"--out")?,overlay,players,floors,calibration} }
        "calibration-export-default" | "calibration-catalogue"=>{ let []=positionals(values,[])?; let out=required(out,"--out")?; Cmd::Calibration(match name.as_str() {"calibration-export-default"=>CalibrationCmd::ExportDefault {out},_=>CalibrationCmd::Catalogue {out}}) }
        "calibration-validate"=>{ let [input]=positionals(values,["PROFILE"])?; Cmd::Calibration(CalibrationCmd::Validate {profile:input}) }
        "calibration-grid"=>{ let [input]=positionals(values,["PLAN"])?; Cmd::Calibration(CalibrationCmd::Grid {plan:input,parent:required(parent,"--parent")?,out:required(out,"--out")?}) }
        "release-diff"=>{ let [baseline,candidate]=positionals(values,["BASELINE","CANDIDATE"])?; Cmd::ReleaseDiff {baseline,candidate,json} }
        "release-inspect"=>{ let [dir]=positionals(values,["DIR"])?; Cmd::ReleaseInspect {dir,json} }
        "release-verify"=>{ let [dir]=positionals(values,["DIR"])?; Cmd::ReleaseVerify {dir} }
        "scene-export"=>{ let [release]=positionals(values,["RELEASE"])?; Cmd::SceneExport {release,out:required(out,"--out")?} }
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
        "telling-gaps" => { let [dir] = positionals(values, ["DIR"])?; Cmd::TellingGaps { dir } }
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
        Ok(Parsed::Help) => { a2_help::print(HELP); ExitCode::SUCCESS }
        Ok(Parsed::Command(cmd)) => match run(cmd) { Ok(()) => ExitCode::SUCCESS, Err(error) => { eprintln!("error: {error}"); ExitCode::FAILURE } },
        Err(error) => { eprintln!("error: {error}\n{}", a2_help::hint("a2-cardinal")); ExitCode::from(2) }
    }
}

fn run(cmd: Cmd) -> Result<()> {
    match cmd {
        Cmd::ReleaseBuild {dir,out,overlay,players,floors,calibration}=>{
            let options=a2_cardinal::release::BuildOptions {world:dir.clone(),battle:dir.clone(),narration:dir,overlays:overlay,players,floors,calibration:calibration.as_deref().map(a2_cardinal::calibration::read).transpose()?};
            let release=a2_cardinal::release::build_release(options,&a2_release::EngineDescriptor::current(),&out)?;
            println!("experimental release {} {}",release.manifest().release_id.hex(),out.display());
            Ok(())
        }
        Cmd::Calibration(command)=>{
            use a2_cardinal::calibration;
            let (out,value)=match command {
                CalibrationCmd::ExportDefault {out}=>(out,serde_json::to_value(a2_base::calibration::profile::CalibrationProfile::baseline())?),
                CalibrationCmd::Catalogue {out}=>(out,serde_json::to_value(calibration::catalogue())?),
                CalibrationCmd::Validate {profile}=>{ let profile=calibration::read(&profile)?; println!("validated profile {}",calibration::digest(&profile)?.hex()); return Ok(()); }
                CalibrationCmd::Grid {plan,parent,out}=>{
                    let plan=a2_release::decode_json(&std::fs::read(&plan)?,"calibration grid")?;
                    let parent=calibration::read(&parent)?;
                    let candidates=calibration::generate(&parent,&plan)?;
                    std::fs::create_dir(&out)?;
                    for candidate in &candidates { std::fs::write(out.join(format!("candidate-{:03}.json",candidate.index)),serde_json::to_vec_pretty(&candidate.profile)?)?; }
                    std::fs::write(out.join("candidates.json"),serde_json::to_vec_pretty(&candidates)?)?;
                    println!("generated {} candidates ({} invalid)",candidates.len(),candidates.iter().filter(|candidate|candidate.error.is_some()).count()); return Ok(());
                }
            };
            if let Some(parent)=out.parent().filter(|path|!path.as_os_str().is_empty()) {std::fs::create_dir_all(parent)?;}
            std::fs::write(&out,serde_json::to_vec_pretty(&value)?)?; Ok(())
        }
        Cmd::ReleaseDiff {baseline,candidate,json}=>{
            let diff=a2_release::diff(&a2_release::inspect(&baseline)?,&a2_release::inspect(&candidate)?)?;
            if json {println!("{}",serde_json::to_string_pretty(&diff)?);} else {println!("{} -> {}\ncalibration {} effective {} authored {} engine {} formats {} provenance {}\ndefinitions added {} removed {}",diff.baseline.hex(),diff.candidate.hex(),diff.calibration.len(),diff.effective_values.len(),diff.authored_inputs.len(),diff.engine.len(),diff.formats.len(),diff.provenance.len(),diff.definitions.added.len(),diff.definitions.removed.len());} Ok(())
        }
        Cmd::ReleaseInspect {dir,json}=>{
            let inspected=a2_release::inspect(&dir)?;
            if json { println!("{}",serde_json::to_string_pretty(&inspected)?); }
            else { println!("experimental release {}\norigin {:?}\npayloads {}",inspected.manifest().release_id.hex(),inspected.manifest().core.origin.class,inspected.manifest().core.entries.len()); }
            Ok(())
        }
        Cmd::ReleaseVerify {dir}=>{
            let release=a2_release::load(&dir,&a2_release::EngineDescriptor::current())?;
            println!("verified release {}",release.manifest().release_id.hex());
            Ok(())
        }
        Cmd::SceneExport {release,out}=>{
            let release=a2_release::load(&release,&a2_release::EngineDescriptor::current())?;
            let content=release.packs().content();
            let scenes=content.scenes.iter().map(|scene|scene.description(content).map_err(|error|->Box<dyn std::error::Error+Send+Sync>{format!("scene: {error}").into()})).collect::<Result<Vec<_>>>()?;
            let items=content.items.iter().map(|item|CatalogItem {kind:item.id,name:item.name.clone()}).collect();
            let vendors=content.vendors.iter().map(|vendor|CatalogVendor {vendor:vendor.id,name:vendor.name.clone(),location:vendor.location}).collect();
            let catalog=SceneCatalog {release:release.manifest().release_id.hex(),scenes,items,vendors};
            if let Some(parent)=out.parent().filter(|path|!path.as_os_str().is_empty()) {std::fs::create_dir_all(parent)?;}
            std::fs::write(&out,serde_json::to_vec_pretty(&catalog)?)?;
            println!("exported {} scene(s) to {}",catalog.scenes.len(),out.display());
            Ok(())
        }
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
            let pending = a2_cardinal::telling::gaps(&dir, &world)?.len();
            if pending > 0 { eprintln!("warning: {pending} kinds of chronicle event still leave a recorded field unsaid; `a2-cardinal telling-gaps {}` lists them", dir.display()); }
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
        Cmd::TellingGaps { dir } => {
            let world = a2_cardinal::compile(&dir)?;
            let gaps = a2_cardinal::telling::gaps(&dir, &world)?;
            #[allow(clippy::print_stdout)]
            { for gap in &gaps { println!("{gap}"); } println!("{} kinds still leave a field unsaid", gaps.len()); }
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
    fn release_commands_keep_ordered_inputs_and_validate_options() {
        let Cmd::ReleaseBuild {dir,out,overlay,players,floors,..}=command(&["release","build","content","--out","artifact","--players","6","--floors","1","--overlay","second.patch","--overlay","first.patch"]) else {panic!("not release build")};
        assert_eq!((dir,out,players,floors),(PathBuf::from("content"),PathBuf::from("artifact"),Some(6),Some(1)));
        assert_eq!(overlay,vec![PathBuf::from("second.patch"),PathBuf::from("first.patch")]);
        assert!(matches!(command(&["release","inspect","artifact","--json"]),Cmd::ReleaseInspect {json:true,..}));
        assert!(matches!(command(&["release","verify","artifact"]),Cmd::ReleaseVerify {..}));
        assert!(error(&["release","build","content"]).contains("--out"));
        assert!(error(&["release","verify","artifact","--players","6"]).contains("--players"));
        assert!(error(&["release","build","content","--out","artifact","--floors","256"]).contains("--floors"));
    }

    #[test]
    fn calibration_and_diff_commands_require_concrete_inputs() {
        assert!(matches!(command(&["calibration","export-default","--out","baseline.json"]),Cmd::Calibration(CalibrationCmd::ExportDefault {..})));
        assert!(matches!(command(&["calibration","validate","baseline.json"]),Cmd::Calibration(CalibrationCmd::Validate {..})));
        assert!(matches!(command(&["calibration","grid","grid.json","--parent","baseline.json","--out","candidates"]),Cmd::Calibration(CalibrationCmd::Grid {..})));
        assert!(matches!(command(&["release","diff","baseline.a2","candidate.a2","--json"]),Cmd::ReleaseDiff {json:true,..}));
        let Cmd::ReleaseBuild {calibration,..}=command(&["release","build","content","--out","candidate.a2","--calibration","profile.json"]) else {panic!("not release build")};
        assert_eq!(calibration,Some(PathBuf::from("profile.json")));
        assert!(error(&["calibration","grid","grid.json","--out","candidates"]).contains("--parent"));
        assert!(error(&["calibration","export-default"]).contains("--out"));
        assert!(error(&["calibration","validate","profile.json","--calibration","other.json"]).contains("--calibration"));
    }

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
    fn every_documented_example_parses_and_every_command_has_one() {
        use a2_help::contract::{entries, entry_of, examples, undocumented_option};
        let (entries, shown) = (entries(HELP), examples(HELP, "a2-cardinal"));
        for example in &shown {
            let args: Vec<&str> = example.iter().map(String::as_str).collect();
            assert!(matches!(parsed(&args), Ok(Parsed::Command(_))), "{args:?} does not parse");
            assert_eq!(undocumented_option(HELP, example), None, "{args:?}");
        }
        for name in COMMANDS {
            assert!(entries.iter().any(|entry| entry.path[0] == name), "{name} is not in the help");
            if !["release", "calibration", "scene"].contains(&name) { assert!(shown.iter().any(|example| example[0] == name), "{name} has no example"); }
        }
        for (family, subcommands) in [("release", &["build", "inspect", "verify", "diff"][..]), ("calibration", &["export-default", "validate", "catalogue", "grid"][..]), ("scene", &["export"][..])] {
            for subcommand in subcommands {
                assert!(shown.iter().any(|example| entry_of(&entries, example).is_some_and(|entry| entry.path == [family, subcommand])), "{family} {subcommand} has no example");
            }
        }
    }

    #[test]
    fn a_bare_invocation_asks_for_the_help() {
        assert!(matches!(parsed(&[]), Ok(Parsed::Help)));
        assert!(matches!(parsed(&["release", "--help"]), Ok(Parsed::Help)));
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
        assert!(error(&["calibration","schema","--out","profile.schema.json"]).contains("unknown calibration command"));
    }
}
