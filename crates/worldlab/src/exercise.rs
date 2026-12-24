//! The authored campaign profile and its observable counter and performance gates.
use super::*;
use a2_cardinal::kdl::{Node,Value};

#[cfg(not(test))]
const PROFILE_PATH:&str="experiments/exercise-profile.kdl";
#[cfg(test)]
const PROFILE_PATH:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../experiments/exercise-profile.kdl");
struct Profile {digest:a2_release::Digest,day_cap:u32,probe_day_cap:u32,floors:u8,seeds:String,overlay:PathBuf,counters:PathBuf,budgets:Vec<Budget>}
#[derive(Serialize)]
struct Budget {name:String,reference:u64,target:u64,stop:u64}
struct Counter {name:String,rare:bool,gate:bool}
fn nodes(path:&Path,source:&str)->Result<Vec<Node>> {
    a2_cardinal::kdl::parse(source).map_err(|error|format!("{}:{error}",path.display()).into())
}
fn word(node:&Node)->Result<String> {
    node.arg(0).and_then(Value::as_string).map(str::to_owned).ok_or_else(||format!("{}:{} needs one string argument",PROFILE_PATH,node.line()).into())
}
fn integer(node:&Node)->Result<u64> {
    node.arg(0).and_then(Value::as_unsigned_integer).ok_or("expected a nonnegative integer argument in range").map_err(Into::into)
}
fn property(node:&Node,name:&str)->Result<u64> {
    node.prop(name).and_then(Value::as_unsigned_integer).ok_or_else(||format!("budget {} needs nonnegative integer {name} in range",node.name()).into())
}
fn shape(node:&Node,arguments:usize,properties:&[&str],children:bool)->Result<()> {
    if node.entries().iter().filter(|entry|entry.name().is_none()).count()!=arguments
        ||node.entries().iter().filter_map(|entry|entry.name()).any(|name|!properties.contains(&name))
        ||node.children().is_some()!=children {return Err(format!("invalid exercise {} row at line {}",node.name(),node.line()).into());}Ok(())
}
fn profile()->Result<Profile> {
    let source=fs::read_to_string(PROFILE_PATH)?;
    let parsed=nodes(Path::new(PROFILE_PATH),&source)?;
    let [root]=parsed.as_slice() else {return Err("exercise profile needs exactly one profile node".into());};
    shape(root,1,&[],true)?;
    if root.name()!="profile"||word(root)?!="exercise" {return Err("expected profile exercise".into());}
    let mut day_cap=None;let mut probe_day_cap=None;let mut floors=None;let mut seeds=None;let mut overlay=None;let mut counters=None;let mut budgets=Vec::new();let mut seen=hashbrown::HashSet::new();
    for node in root.children().expect("checked children") {
        if node.name()!="budget"&&!seen.insert(node.name().to_owned()) {return Err(format!("duplicate profile field {}",node.name()).into());}
        shape(node,1,if node.name()=="budget" {&["reference","target","stop"]} else {&[]},false)?;
        match node.name() {
            "day-cap"=>day_cap=Some(u32::try_from(integer(node)?)?),
            "probe-day-cap"=>probe_day_cap=Some(u32::try_from(integer(node)?)?),
            "floors"=>floors=Some(u8::try_from(integer(node)?)?),
            "seeds"=>seeds=Some(word(node)?),
            "overlay"=>overlay=Some(PathBuf::from(word(node)?)),
            "counters"=>counters=Some(PathBuf::from(word(node)?)),
            "budget"=>{let name=word(node)?;if !seen.insert(format!("budget:{name}")) {return Err(format!("duplicate budget {name}").into());}let budget=Budget {name,reference:property(node,"reference")?,target:property(node,"target")?,stop:property(node,"stop")?};if budget.reference==0||budget.target>budget.stop {return Err("budget needs a positive reference and target <= stop".into());}budgets.push(budget);},
            other=>return Err(format!("unknown exercise profile field {other}").into()),
        }
    }
    let profile=Profile {digest:a2_release::Digest::of(source.as_bytes()),day_cap:day_cap.ok_or("missing day-cap")?,probe_day_cap:probe_day_cap.ok_or("missing probe-day-cap")?,floors:floors.ok_or("missing floors")?,seeds:seeds.ok_or("missing seeds")?,overlay:Path::new(PROFILE_PATH).parent().expect("profile directory").join(overlay.ok_or("missing overlay")?),counters:Path::new(PROFILE_PATH).parent().expect("profile directory").join(counters.ok_or("missing counters")?),budgets};
    cap_time(profile.day_cap)?;cap_time(profile.probe_day_cap)?;if profile.floors==0||experiment_seeds(&profile.seeds)?.len()!=3 {return Err("exercise profile requires three distinct seeds and positive floors".into());}
    let required=["simulation_micros","wall_micros","day100_ns_per_decision","kept_fight_ns","directory_bytes","state_bytes_per_player"];
    if profile.budgets.len()!=required.len()||required.iter().any(|name|!profile.budgets.iter().any(|budget|budget.name==*name)) {return Err("exercise needs exactly the six documented performance budgets".into());}
    Ok(profile)
}
#[cfg(not(test))]
const REFERENCE_PROFILE_PATH:&str="experiments/reference-profile.kdl";
#[cfg(test)]
const REFERENCE_PROFILE_PATH:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../experiments/reference-profile.kdl");

#[cfg(not(test))]
const ACCELERATED_PROFILE_PATH:&str="experiments/accelerated-profile.kdl";
#[cfg(test)]
const ACCELERATED_PROFILE_PATH:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../experiments/accelerated-profile.kdl");

#[cfg(not(test))]
const SELECTIVE_PROFILE_PATH:&str="experiments/selective-profile.kdl";
#[cfg(test)]
const SELECTIVE_PROFILE_PATH:&str=concat!(env!("CARGO_MANIFEST_DIR"),"/../../experiments/selective-profile.kdl");

pub(super) fn apply_profile(options:&mut RunOptions,explicit_cap:bool)->Result<()> {
    match options.profile.as_deref() {
        Some("production")=>{
            options.profile_digest=None;
            Ok(())
        }
        Some(name@("reference"|"selective"|"accelerated"))=>{
            let path=match name {"reference"=>REFERENCE_PROFILE_PATH,"selective"=>SELECTIVE_PROFILE_PATH,_=>ACCELERATED_PROFILE_PATH};
            let source=fs::read_to_string(path)?;
            options.profile_digest=Some(a2_release::Digest::of(source.as_bytes()));
            options.overlay.insert(0,PathBuf::from(path));
            Ok(())
        }
        Some("exercise")=>{
            let profile=profile()?;
            options.profile_digest=Some(profile.digest);
            if !explicit_cap {options.day_cap=profile.day_cap;}
            if options.floors.is_none() {options.floors=Some(profile.floors);}
            options.overlay.insert(0,profile.overlay);
            Ok(())
        }
        _=>Err("supported run profiles are production, reference, selective, accelerated and exercise".into()),
    }
}
pub(super) fn apply_probe(options:&mut RunOptions,explicit_cap:bool)->Result<()> {
    if !explicit_cap {options.day_cap=profile()?.probe_day_cap;}Ok(())
}
pub(super) fn probe(options:&RunOptions)->Result<()> {
    let profile=profile()?;let root=options.output.as_ref().ok_or("probe requires --output")?;
    let content=compile(options)?;let battle=compile_battle(options,&content)?;let story=compile_story(options,&content)?;
    let rows=batch_kernel(&experiment_seeds(&profile.seeds)?,options,&content,&battle,&story)?;write_batch_metrics(root,&rows)?;
    for row in rows {if let Some(error)=row.invariant_error {return Err(format!("seed {}: {error}",row.seed).into());}}
    Ok(())
}
fn counters(path:&Path)->Result<Vec<Counter>> {
    let mut counters=Vec::new();let mut names=hashbrown::HashSet::new();
    for node in nodes(path,&fs::read_to_string(path)?)? {
        let gate=match node.name() {"counter"=>true,"seen"=>false,other=>return Err(format!("unknown exercise counter row {other}").into())};
        shape(&node,1,if gate {&["rare"]} else {&[]},false)?;
        let name=word(&node)?;if !names.insert(name.clone()) {return Err(format!("duplicate exercise counter {name}").into());}
        let rare=match node.prop("rare") {None=>false,Some(Value::Bool(value))=>*value,_=>return Err("rare must be #true or #false".into())};
        counters.push(Counter {name,rare,gate});
    }Ok(counters)
}
fn directory_bytes(root:&Path)->Result<u64> {
    let mut size=0u64;for entry in fs::read_dir(root)? {let entry=entry?;let meta=entry.metadata()?;let bytes=if meta.is_dir() {directory_bytes(&entry.path())?} else {meta.len()};size=size.checked_add(bytes).ok_or("run directory size overflow")?;}Ok(size)
}
fn counter_value(run:&SavedRun,metrics:&Metrics,name:&str)->Result<i64> {
    if let Some(kind)=name.strip_prefix("events.") {
        let kind=run.content.chronicle_kinds.iter().find(|row|row.name==kind).ok_or_else(||format!("exercise counter {name} names no chronicle kind"))?;
        return Ok(i64::try_from(run.world.chronicle.iter().filter(|event|event.kind==kind.id).count())?);
    }
    metrics.values.get(name).copied().ok_or_else(||format!("exercise counter {name} was not measured").into())
}
fn budget_status(value:u64,budget:&Budget)->&'static str {if value>budget.stop {"STOP"} else if value>budget.target {"OVER BUDGET"} else {"within budget"}}
pub(super) fn run(options:&RunOptions)->Result<()> {
    if a2_worldlab::BUILD_PROFILE!="iteration" {return Err("exercise performance evidence requires the iteration build profile".into());}
    let profile=profile()?;let counters=counters(&profile.counters)?;
    if options.day_cap!=profile.day_cap||options.floors!=Some(profile.floors)||options.players.is_some() {return Err("exercise uses the authored day cap, floors and shipped population".into());}
    let root=options.output.as_ref().ok_or("exercise requires --output")?;
    let start=Instant::now();let seeds=experiment_seeds(&profile.seeds)?;
    let content=compile(options)?;let battle=compile_battle(options,&content)?;let story=compile_story(options,&content)?;
    if content.population.count!=200 {return Err("exercise performance budget is measured at 200 people".into());}
    let rows=batch_kernel(&seeds,options,&content,&battle,&story)?;write_batch_metrics(root,&rows)?;
    let mut values=BTreeMap::new();let mut counts=Vec::new();let mut fight_nanos=0u128;let mut fights=0u64;
    for row in &rows {
        if let Some(error)=&row.invariant_error {return Err(format!("seed {}: {error}",row.seed).into());}
        let saved=storage::load(&root.join(format!("s{}",row.seed)))?;
        for counter in &counters {counts.push((row.seed,counter.name.clone(),counter_value(&saved,&row.metrics,&counter.name)?));}
        for fight in &saved.world.fights {let started=Instant::now();let outcome=fight.resolve(&saved.battle,a2_battle::Recorder::Log);fight_nanos+=started.elapsed().as_nanos();std::hint::black_box(outcome);fights+=1;}
        for (name,value) in [("simulation_micros",row.elapsed_micros),("directory_bytes",directory_bytes(&saved.root)?),("state_bytes_per_player",row.peak_state_bytes.div_ceil(u64::from(saved.meta.players))),("day100_ns_per_decision",u64::try_from(*row.metrics.values.get("day100_ns_per_decision").ok_or("day 100 decision cost was not measured")?)?)] {values.entry(name).and_modify(|old:&mut u64|*old=(*old).max(value)).or_insert(value);}
    }
    if fights==0 {return Err("no kept fights available for performance measurement".into());}
    values.insert("kept_fight_ns",u64::try_from(fight_nanos/u128::from(fights))?);
    values.insert("wall_micros",u64::try_from(start.elapsed().as_micros())?);
    println!("Exercise profile: exercise; {} days, {} floors",profile.day_cap,profile.floors);
    println!("counter | seed values | required positive seeds | status");let mut failed=false;
    for counter in &counters {let measured:Vec<_>=counts.iter().filter(|(_,name,_)|*name==counter.name).map(|(seed,_,value)|(*seed,*value)).collect();let positive=measured.iter().filter(|(_,value)|*value>0).count();let required=if counter.rare {1} else {2};let pass=!counter.gate||positive>=required;failed|=!pass;println!("{} | {:?} | {} | {}",counter.name,measured,if counter.gate {required.to_string()} else {"observed".into()},if pass {"pass"} else {"FAIL"});}
    println!("measure | A0 reference | measured | budget | stop | status");
    for budget in &profile.budgets {let value=values[budget.name.as_str()];let status=budget_status(value,budget);failed|=status=="STOP";println!("{} | {} | {} | {} | {} | {status}",budget.name,budget.reference,value,budget.target,budget.stop);}
    fs::write(root.join("exercise.json"),serde_json::to_vec_pretty(&serde_json::json!({"profile":"exercise","values":values,"budgets":profile.budgets,"counters":counts,"passed":!failed}))?)?;
    if failed {return Err("exercise counters or performance stop line failed".into());}Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_seed_lists_preserve_unsigned_limits_and_requested_order() {
        assert_eq!(experiment_seeds("18446744073709551615,0,9223372036854775808").unwrap(),vec![u64::MAX,0,1u64<<63]);
        assert_eq!(experiment_seeds("18446744073709551614..18446744073709551615").unwrap(),vec![u64::MAX-1,u64::MAX]);
        for text in ["-1","18446744073709551616","18446744073709551615,18446744073709551615"] {assert!(experiment_seeds(text).is_err(),"{text}");}
    }
    #[test]
    fn native_budgets_keep_unsigned_integer_limits() {
        let nodes=a2_cardinal::kdl::parse("budget \"time\" reference=18446744073709551615 target=9223372036854775808 stop=18446744073709551615").unwrap();
        assert_eq!(property(&nodes[0],"reference").unwrap(),u64::MAX);
        assert_eq!(property(&nodes[0],"target").unwrap(),1u64<<63);
        assert_eq!(property(&nodes[0],"stop").unwrap(),u64::MAX);
        for text in ["budget \"time\" reference=-1","budget \"time\" reference=word"] {
            let nodes=a2_cardinal::kdl::parse(text).unwrap();
            assert!(property(&nodes[0],"reference").is_err(),"{text}");
        }
        assert!(a2_cardinal::kdl::parse("budget \"time\" reference=18446744073709551616").is_err());
        let nodes=a2_cardinal::kdl::parse("day-cap -0").unwrap();
        assert_eq!(integer(&nodes[0]).unwrap(),0);
        let nodes=a2_cardinal::kdl::parse("day-cap 4294967296; floors 256").unwrap();
        assert!(u32::try_from(integer(&nodes[0]).unwrap()).is_err());
        assert!(u8::try_from(integer(&nodes[1]).unwrap()).is_err());
    }
    #[test] fn stop_line_is_strict_and_over_budget_reports_without_stopping() {
        let budget=Budget {name:"time".into(),reference:5,target:10,stop:15};
        assert_eq!(budget_status(10,&budget),"within budget");assert_eq!(budget_status(11,&budget),"OVER BUDGET");assert_eq!(budget_status(15,&budget),"OVER BUDGET");assert_eq!(budget_status(16,&budget),"STOP");
    }
    #[test] fn authored_profile_and_counter_table_load() {
        let profile=profile().unwrap();assert_eq!((profile.day_cap,profile.floors,experiment_seeds(&profile.seeds).unwrap()),(180,3,vec![1,2,42]));let rows=counters(&profile.counters).unwrap();assert!(rows.iter().any(|row|row.name=="renown.deed_holders"&&row.gate));assert!(rows.iter().any(|row|row.name=="whimsy.wanderers_moments_per_week_permille"&&!row.gate));assert!(rows.iter().any(|row|row.name=="groups.three_by_day20"&&row.gate&&!row.rare));assert!(rows.iter().any(|row|row.name=="groups.active"&&!row.gate));
        let mut options=RunOptions {profile:Some("exercise".into()),..Default::default()};apply_profile(&mut options,false).unwrap();assert_eq!((options.day_cap,options.floors),(180,Some(3)));assert_eq!(options.overlay,[Path::new(PROFILE_PATH).parent().unwrap().join("exercise.kdl")]);
    }
    #[test] fn exercise_continues_after_final_clear_without_changing_shipped_tuning() {
        let content=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut options=RunOptions {content,profile:Some("exercise".into()),..Default::default()};
        assert_eq!(compile(&options).unwrap().tuning.final_boss_ends_run,1);
        apply_profile(&mut options,false).unwrap();
        let exercise=compile(&options).unwrap();
        assert_eq!((options.day_cap,exercise.floors.len(),exercise.tuning.final_boss_ends_run),(180,3,0));
    }
    #[test] fn malformed_counter_configuration_fails_loudly() {
        let path=std::env::temp_dir().join(format!("a2-counter-config-{}",std::process::id()));
        for source in ["counter \"events.death\" rare=1","counter \"a\" typo=#true","counter \"a\"; seen \"a\"","unknown \"a\""] {fs::write(&path,source).unwrap();assert!(counters(&path).is_err(),"{source}");}fs::remove_file(path).unwrap();
    }
}
