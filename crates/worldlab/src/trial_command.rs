//! `worldlab trial`: freezes a trial before its first world, runs the worlds that are due one at a time, and judges them.
use super::*;
use a2_worldlab::research::trial::{Attempt,Cost,Frozen,Holds,Receipt,Run,Runs,Status,Trial};
use a2_release::Digest;
use release_experiments::write_json;
use std::process::Command;
use std::time::Duration;

const TRIAL:&str="trial.json";
const FROZEN:&str="frozen.json";
const PROGRAM:&str="worldlab";
const RECEIPT:&str="receipt.json";
/// Days a finished world keeps, besides its last: enough to go on from or to look into.
const KEPT_EVERY:u32=30;

enum Action {
    Begin {trial:PathBuf,output:PathBuf,arms:BTreeMap<String,PathBuf>,program:Option<PathBuf>},
    Run {output:PathBuf},
    Judge {output:PathBuf},
}

pub(super) fn cli(args:&[OsString])->ExitCode {
    match parse(args) {
        Err(error)=>{eprintln!("error: {error}\n{}",a2_help::hint("worldlab"));ExitCode::from(2)}
        Ok(action)=>match execute(action) {Ok(code)=>code,Err(error)=>{eprintln!("error: {error}");ExitCode::FAILURE}},
    }
}
fn parse(args:&[OsString])->ParseResult<Action> {
    let mut parser=lexopt::Parser::from_args(args.iter().skip(1));
    let mut values=Vec::new();let mut arms=BTreeMap::new();let mut program=None;
    while let Some(arg)=parser.next()? {
        let begins=values.first().is_some_and(|value|value=="begin");
        match arg {
            Value(value)=>values.push(value),
            Long("arm") if begins=>{
                let arm=text(&mut parser)?;let (name,from)=arm.split_once('=').ok_or("--arm needs NAME=DIR")?;
                if arms.insert(name.to_owned(),PathBuf::from(from)).is_some() {return Err(format!("arm {name} is given twice").into());}
            }
            Long("program") if begins=>program=Some(path(&mut parser)?),
            arg=>return Err(arg.unexpected().into()),
        }
    }
    if values.is_empty() {return Err("missing argument <ACTION>: begin, run or judge".into());}
    let action=values.remove(0).string()?;
    Ok(match action.as_str() {
        "begin"=>{let [trial,output]=positionals(values,["TRIAL.json","OUT"])?;Action::Begin {trial:trial.into(),output:output.into(),arms,program}}
        "run"=>{let [output]=positionals(values,["OUT"])?;Action::Run {output:output.into()}}
        "judge"=>{let [output]=positionals(values,["OUT"])?;Action::Judge {output:output.into()}}
        other=>return Err(format!("unknown trial action '{other}': begin, run or judge").into()),
    })
}
fn read<T:serde::de::DeserializeOwned>(path:&Path)->Result<T> {
    serde_json::from_slice(&fs::read(path).map_err(|error|format!("{}: {error}",path.display()))?).map_err(|error|format!("{}: {error}",path.display()).into())
}
/// The release of one arm: one that is there already, or one built from a pack for the trial's people, floors and profile.
fn release(trial:&Trial,from:&Path)->Result<a2_release::InspectedRelease> {
    let mut options=RunOptions {content:from.into(),battle_content:from.into(),battle_text:from.into(),players:Some(u16::try_from(trial.worlds.players)?),floors:Some(u8::try_from(trial.worlds.floors)?),profile:Some(trial.profile.clone()),..RunOptions::default()};
    exercise::apply_profile(&mut options,true)?;
    if !from.join("release.json").exists() {return Ok(load_input(&options)?.into_inspected());}
    let release=a2_release::inspect(from)?;let inputs=release.build_inputs();
    let overlays:Vec<Digest>=inputs.overlays.iter().flat_map(|group|&group.sources).map(|source|source.blake3).collect();
    if inputs.players!=options.players||inputs.floors!=options.floors||overlays!=options.profile_digest.into_iter().collect::<Vec<_>>()||inputs.development_variant.is_some() {
        return Err(format!("{} was not built for {} people, {} floors and profile {} alone",from.display(),trial.worlds.players,trial.worlds.floors,trial.profile).into());
    }
    Ok(release)
}
fn world_path(output:&Path,arm:&str,seed:u64)->PathBuf {output.join("worlds").join(format!("{arm}-{seed}"))}

fn begin(trial:&Path,output:&Path,arms:&BTreeMap<String,PathBuf>,program:Option<&Path>)->Result<()> {
    let trial:Trial=read(trial)?;trial.validate()?;
    let named:BTreeSet<&str>=arms.keys().map(String::as_str).collect();
    if named!=trial.arms().into() {return Err(format!("the trial needs --arm {}=DIR and --arm {}=DIR, and no other",trial.arms()[0],trial.arms()[1]).into());}
    let program=match program {Some(program)=>program.to_owned(),None=>std::env::current_exe()?};
    let program=fs::read(&program).map_err(|error|format!("{}: {error}",program.display()))?;
    let releases=arms.iter().map(|(arm,from)|Ok((arm.clone(),release(&trial,from)?))).collect::<Result<BTreeMap<_,_>>>()?;
    let engines:BTreeSet<String>=releases.values().map(|release|release.manifest().core.engine_requirement.semantics_source_id.hex()).collect();
    let mut engines=engines.into_iter();
    let (Some(engine),None)=(engines.next(),engines.next()) else {return Err("the arms were built for different engines".into());};
    let ids:BTreeMap<String,String>=releases.iter().map(|(arm,release)|(arm.clone(),release.id().hex())).collect();
    if ids.values().collect::<BTreeSet<_>>().len()!=ids.len() {return Err("the change changes nothing: both arms are the same release".into());}
    crate::new_output_root(output)?;fs::create_dir(output.join("releases"))?;fs::create_dir(output.join("worlds"))?;
    for (arm,release) in &releases {release.write_to(&output.join("releases").join(arm))?;}
    let copy=output.join(PROGRAM);fs::write(&copy,&program)?;
    #[cfg(unix)]
    fs::set_permissions(&copy,std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    write_json(&output.join(TRIAL),&trial)?;let trial=Digest::of(&fs::read(output.join(TRIAL))?).hex();
    // Last: without it nothing has begun.
    write_json(&output.join(FROZEN),&Frozen {trial,engine,program:Digest::of(&program).hex(),releases:ids})
}
fn frozen(output:&Path)->Result<(Trial,Frozen)> {
    let (trial,frozen):(Trial,Frozen)=(read(&output.join(TRIAL))?,read(&output.join(FROZEN))?);trial.validate()?;
    for (name,digest) in [(TRIAL,&frozen.trial),(PROGRAM,&frozen.program)] {if Digest::of(&fs::read(output.join(name))?).hex()!=*digest {return Err(format!("the frozen {name} was changed").into());}}
    for arm in trial.arms() {
        let id=a2_release::inspect(&output.join("releases").join(arm))?.id().hex();
        if frozen.releases.get(arm)!=Some(&id) {return Err(format!("the frozen release of {arm} was changed").into());}
    }
    Ok((trial,frozen))
}
fn receipt(world:&Path)->Result<Receipt> {
    let path=world.with_extension(RECEIPT);if path.exists() {read(&path)} else {Ok(Receipt::default())}
}

/// What a process has used so far, from the kernel. A process that has ended and is not yet waited for still says its times, and no
/// longer its memory.
#[cfg(target_os="linux")]
fn usage(id:u32,cost:&mut Cost)->bool {
    // The kernel counts in hundredths of a second whatever its own clock does.
    const TICK_MILLIS:u64=10;
    let stat=fs::read_to_string(format!("/proc/{id}/stat")).unwrap_or_default();
    // The name before the last bracket may hold spaces.
    let fields:Vec<&str>=stat.rsplit_once(')').map_or(Vec::new(),|(_,rest)|rest.split_whitespace().collect());
    let ticks=|at:usize|fields.get(at).and_then(|field|field.parse::<u64>().ok());
    if let (Some(user),Some(system))=(ticks(11),ticks(12)) {cost.cpu_millis=Some((user+system)*TICK_MILLIS);}
    if let Some(peak)=fs::read_to_string(format!("/proc/{id}/status")).ok().and_then(|status|status.lines().find_map(|line|line.strip_prefix("VmHWM:")?.split_whitespace().next()?.parse().ok())) {cost.peak_kib=Some(peak);}
    fields.first()==Some(&"Z")
}
#[cfg(not(target_os="linux"))]
fn usage(_:u32,_:&mut Cost)->bool {false}

/// Drops the days nobody will ask for, but the newest two of a world that still runs.
fn thin(world:&Path,days:u32,ended:bool)->Result<()> {
    let Ok(entries)=fs::read_dir(world.join("snapshots")) else {return Ok(());};
    let mut saved:Vec<(u32,PathBuf)>=entries.filter_map(|entry|{let path=entry.ok()?.path();let day=path.file_name()?.to_str()?.strip_prefix('d')?.strip_suffix(".bin")?.parse().ok()?;Some((day,path))}).collect();
    saved.sort();if !ended {saved.truncate(saved.len().saturating_sub(2));}
    for (day,path) in saved {if day%KEPT_EVERY!=0&&day!=days {fs::remove_file(path)?;}}
    Ok(())
}
fn run(output:&Path)->Result<()> {
    let output=fs::canonicalize(output)?;let (trial,frozen)=frozen(&output)?;
    let running=fs::File::create(output.join("running"))?;
    running.try_lock().map_err(|_|"this trial is already running")?;
    for (arm,seed) in trial.jobs() {
        let world=world_path(&output,arm,seed);let record=world.with_extension(RECEIPT);let mut receipt=receipt(&world)?;
        if !receipt.due() {continue;}
        // What a stopped try left cannot be gone on from as the same world, so the world starts over. Its receipt keeps the try.
        if world.exists() {fs::remove_dir_all(&world)?;}
        println!("{arm} {seed}");
        receipt.attempts.push(Attempt {status:Status::Running,cost:Cost::default()});write_json(&record,&receipt)?;
        let log=fs::File::create(world.with_extension("log"))?;let started=Instant::now();
        let mut child=Command::new(output.join(PROGRAM)).args(["world","--no-history","--release"]).arg(output.join("releases").join(arm)).args(["--seed",&seed.to_string(),"--day-cap",&trial.worlds.days.to_string(),"-o"]).arg(&world)
            // A world whose runner is killed goes on by itself, so it holds the lock with the runner until it ends.
            .stdin(running.try_clone()?).stdout(log.try_clone()?).stderr(log).spawn()?;
        let mut cost=Cost::default();let mut written=Instant::now();
        let status=loop {
            let ended=usage(child.id(),&mut cost);
            if let Some(status)=if ended {Some(child.wait()?)} else {child.try_wait()?} {break status;}
            cost.wall_millis=Some(u64::try_from(started.elapsed().as_millis())?);
            // A try that is stopped still says what it had cost by then.
            if written.elapsed()>=Duration::from_secs(20) {
                written=Instant::now();receipt.attempts.last_mut().expect("a try was begun").cost=cost;write_json(&record,&receipt)?;thin(&world,trial.worlds.days,false)?;
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        cost.wall_millis=Some(u64::try_from(started.elapsed().as_millis())?);
        // A signal is somebody's hand or a full machine and says nothing of the world. It stays due.
        let ended=if status.success() {thin(&world,trial.worlds.days,true)?;look(&trial,&frozen,&output,arm,seed).map_or_else(|error|Status::Invalid(error.to_string()),|_|Status::Completed)}
            else if status.code().is_none() {Status::Running} else {Status::Failed(status.to_string())};
        let stopped=ended==Status::Running;
        *receipt.attempts.last_mut().expect("a try was begun")=Attempt {status:ended,cost};write_json(&record,&receipt)?;
        if stopped {return Err(format!("{arm} {seed} was stopped by {status}; run the trial again to go on").into());}
    }
    Ok(())
}
/// Reads a finished world, and refuses one that is not the frozen release, program, seed and days.
fn look(trial:&Trial,frozen:&Frozen,output:&Path,arm:&str,seed:u64)->Result<Vec<Option<f64>>> {
    let root=world_path(output,arm,seed);let (meta,binding)=storage::retained_binding(&root)?;
    let said=[("release",binding.release_id.hex(),frozen.releases[arm].clone()),("program",binding.execution.executable_digest.hex(),frozen.program.clone()),("engine",binding.execution.engine.semantics_source_id.hex(),frozen.engine.clone()),
        ("seed",meta.seed.to_string(),seed.to_string()),("days",meta.day_cap.to_string(),trial.worlds.days.to_string()),("people",meta.players.to_string(),trial.worlds.players.to_string())];
    for (what,found,asked) in said {if found!=asked {return Err(format!("its {what} is {found} and not {asked}").into());}}
    let world=storage::restore_final_to_run(&root)?;
    if a2_sim::world::hex(&world.hash())!=meta.final_hash {return Err("the world of its last day is not the one it ended with".into());}
    Ok(trial.read(&world))
}
fn judge(output:&Path)->Result<Holds> {
    let (trial,frozen)=frozen(output)?;let mut runs=Runs::new();
    for (arm,seed) in trial.jobs() {
        let mut receipt=receipt(&world_path(output,arm,seed))?;let mut values=None;
        if receipt.last()==Some(&Status::Completed) {match look(&trial,&frozen,output,arm,seed) {
            Ok(found)=>values=Some(found),
            Err(error)=>receipt.attempts.last_mut().expect("it completed").status=Status::Invalid(error.to_string()),
        }}
        runs.insert((arm.to_owned(),seed),Run {receipt,values});
    }
    let judged=trial.judge(&runs)?;let verdict=Trial::verdict(&judged);let table=trial.table(&runs,&judged);
    fs::write(output.join("verdict.tsv"),&table)?;print!("{table}");
    fs::write(output.join("experiment.json"),trial.experiment(&frozen,&runs,std::env::consts::OS)?.full_json())?;
    let measures:Vec<_>=trial.measures.iter().map(|measure|&measure.name).collect();
    let worlds:Vec<_>=runs.iter().map(|((arm,seed),run)|serde_json::json!({"arm":arm,"seed":seed,"run":run})).collect();
    write_json(&output.join("judgment.json"),&serde_json::json!({"trial":trial.name,"version":trial.version,"frozen":frozen,"verdict":verdict,"rule":judged,"measures":measures,"worlds":worlds}))?;
    Ok(verdict)
}
fn execute(action:Action)->Result<ExitCode> {
    match action {
        Action::Begin {trial,output,arms,program}=>begin(&trial,&output,&arms,program.as_deref())?,
        Action::Run {output}=>run(&output)?,
        Action::Judge {output}=>if judge(&output)?==Holds::Undecided {return Ok(ExitCode::from(3));},
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;
    const PACK:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../content");
    fn parsed(args:&[&str])->ParseResult<Action> {parse(&std::iter::once("trial").chain(args.iter().copied()).map(OsString::from).collect::<Vec<_>>())}
    #[test]
    fn only_begin_takes_arms_and_each_once() {
        assert!(matches!(parsed(&["begin","t.json","out","--arm","unchanged=content","--arm","mend=../mend"]),Ok(Action::Begin {arms,program:None,..}) if arms.len()==2));
        assert!(parsed(&["begin","t.json","out","--arm","unchanged=a","--arm","unchanged=b"]).is_err());assert!(parsed(&["begin","t.json","out","--arm","content"]).is_err());
        assert!(parsed(&["run","out","--arm","unchanged=a"]).is_err());assert!(parsed(&["judge"]).is_err());assert!(parsed(&["weigh"]).is_err());
    }
    /// A program that ends in error stands for one that crashed: its worlds are tried once, keep their cost and leave the change undecided.
    #[cfg(unix)]
    #[test]
    fn a_begun_trial_is_not_changed_and_a_failed_world_is_not_tried_again() {
        let root=std::env::temp_dir().join(format!("a2-trial-{}",std::process::id()));let _=fs::remove_dir_all(&root);fs::create_dir(&root).unwrap();
        let (plan,program,output)=(root.join("plan.json"),root.join("program"),root.join("out"));
        let trial=serde_json::json!({"format":1,"name":"tiny","version":1,"class":"content","profile":"reference","change":"bolder","worlds":{"players":60,"floors":1,"grown_days":0,"days":1},
            "seeds":{"development":[1],"confirmation":[2,3],"reserve":[4]},"measures":[{"name":"dead","domain":"mortality","worse":"more","read":{"deaths":[0,1]}}],"rule":[{"measure":"dead","over":"sum","at-most-share":1000}]});
        write_json(&plan,&trial).unwrap();fs::write(&program,"#!/bin/sh\nexit 7\n").unwrap();
        // The release of each arm, built once from the pack for two profiles, stands for a pack and its change.
        let options=|profile:&str| {let mut options=RunOptions {content:PACK.into(),battle_content:PACK.into(),battle_text:PACK.into(),players:Some(60),floors:Some(1),profile:Some(profile.into()),..RunOptions::default()};exercise::apply_profile(&mut options,true).unwrap();options};
        for profile in ["reference","accelerated"] {load_input(&options(profile)).unwrap().write_to(&root.join(profile)).unwrap();}
        let arms=|changed:&Path|BTreeMap::from([("unchanged".to_owned(),root.join("reference")),("bolder".to_owned(),changed.to_owned())]);
        let refused=|changed:&Path,because:&str| {let error=begin(&plan,&output,&arms(changed),Some(&program)).unwrap_err().to_string();assert!(error.contains(because),"{error}");assert!(!output.exists());};
        refused(&root.join("accelerated"),"profile reference alone");refused(&root.join("reference"),"changes nothing");
        // What `begin` writes, with a second profile in place of a second pack.
        fs::create_dir_all(output.join("worlds")).unwrap();fs::create_dir(output.join("releases")).unwrap();
        for (arm,name) in [("unchanged","reference"),("bolder","accelerated")] {fs::rename(root.join(name),output.join("releases").join(arm)).unwrap();}
        let ids:BTreeMap<String,String>=["unchanged","bolder"].map(|arm|(arm.to_owned(),a2_release::inspect(&output.join("releases").join(arm)).unwrap().id().hex())).into();
        fs::copy(&program,output.join(PROGRAM)).unwrap();fs::set_permissions(output.join(PROGRAM),std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();fs::copy(&plan,output.join(TRIAL)).unwrap();
        let digest=|name:&str|Digest::of(&fs::read(output.join(name)).unwrap()).hex();
        write_json(&output.join(FROZEN),&Frozen {trial:digest(TRIAL),engine:"e".into(),program:digest(PROGRAM),releases:ids}).unwrap();
        run(&output).unwrap();run(&output).unwrap();
        for (arm,seed) in [("unchanged",2),("bolder",3)] {let kept=receipt(&world_path(&output,arm,seed)).unwrap();assert!(kept.attempts.len()==1&&matches!(kept.last(),Some(Status::Failed(_)))&&kept.attempts[0].cost.wall_millis.is_some());}
        assert_eq!(judge(&output).unwrap(),Holds::Undecided);
        fs::write(output.join(TRIAL),"{}").unwrap();assert!(run(&output).is_err());fs::copy(&plan,output.join(TRIAL)).unwrap();
        fs::write(output.join(PROGRAM),"#!/bin/sh\nexit 0\n").unwrap();assert!(run(&output).unwrap_err().to_string().contains("worldlab was changed"));
        fs::remove_dir_all(root).unwrap();
    }
}
