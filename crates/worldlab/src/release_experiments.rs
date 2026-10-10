//! Frozen release experiments with complete requested-run accounting.
use super::*;
use a2_release::{Digest,EngineDescriptor};
use std::process::{Command,Stdio};
use std::time::Duration;

#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    format:u32,name:String,releases:Vec<ReleaseInput>,scenarios:Vec<Scenario>,
    #[serde(with="super::json_seed::many")] selection_seeds:Vec<u64>,
    #[serde(with="super::json_seed::many")] confirmation_seeds:Vec<u64>,gates:Vec<Gate>,required_outputs:Vec<RequiredOutput>,
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseInput {name:String,path:PathBuf,release_id:Digest}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {name:String,controllers:Controllers,day_cap:u32,timeout_seconds:u32}
#[derive(Clone,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="kebab-case",deny_unknown_fields)]
enum Controllers {Native {players:u16}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
enum RequiredOutput {SavedRun,Metrics}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
enum Phase {Selection,Confirmation}
impl Phase {fn name(self)->&'static str {match self {Self::Selection=>"selection",Self::Confirmation=>"confirmation"}}}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Gate {name:String,dimension:Dimension,release:String,scenario:String,phase:Phase,criterion:Criterion}
#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
enum Dimension {PreparedPartyCombat,NativeOrganization,SpecialistContribution,EconomicViability,Mortality,PermanentInjury,RecoveryBurden,KnowledgeQuality,FrontierProgress,CoherentLives,ExecutionIntegrity}
#[derive(Clone,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="kebab-case",deny_unknown_fields)]
enum Criterion {MetricRange {metric:String,#[serde(deserialize_with="required_bound")] minimum:Option<i64>,#[serde(deserialize_with="required_bound")] maximum:Option<i64>},Unmeasured {reason:String}}
fn required_bound<'de,D:serde::Deserializer<'de>>(deserializer:D)->std::result::Result<Option<i64>,D::Error> {Option::deserialize(deserializer)}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct ResolvedPlan {format:u32,plan:Plan,runtime_engine:EngineDescriptor,runtime_binary_digest:Digest}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct FrozenPlan {digest:Digest,resolved:ResolvedPlan}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct RunIdentity {release:String,release_id:Digest,runtime_build:Digest,engine:EngineDescriptor,scenario:String,scenario_id:Digest,phase:Phase,#[serde(with="super::json_seed")] seed:u64}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct RunResult {identity:RunIdentity,artifact:PathBuf,status:RunStatus}
#[derive(Clone,Serialize,Deserialize)]
#[serde(tag="status",rename_all="kebab-case")]
enum RunStatus {Missing {attempted:bool,reason:String},Running,Valid {#[serde(with="measurement_json")] row:BatchRow},Invalid {reason:String},Timeout {reason:String},Error {reason:String}}
impl RunStatus {fn attempted(&self)->bool {match self {Self::Missing {attempted,..}=>*attempted,_=>true}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="kebab-case")]
enum GateStatus {Passed,Failed,Incomplete}
#[derive(Serialize)]
struct GateResult {name:String,dimension:Dimension,status:GateStatus,expected:usize,observed:usize,#[serde(with="super::json_seed::many")] violations:Vec<u64>,#[serde(with="super::json_seed::many")] unavailable:Vec<u64>,reason:Option<String>}
#[derive(Serialize)]
struct Evidence {format:u32,plan_digest:Digest,status:GateStatus,requested:usize,attempted:usize,valid:usize,invalid:usize,timeouts:usize,errors:usize,missing:usize,gates:Vec<GateResult>,runs:Vec<RunResult>,comparisons:Vec<Comparison>,notes:&'static str}
#[derive(Serialize)]
struct Comparison {baseline:String,candidate:String,scenario:String,phase:Phase,requested_pairs:usize,valid_pairs:usize,effects:Vec<experiments::Effect>,error:Option<String>}

// The experiment's measurement boundary uses exact string seeds while the
// established native batch row remains available to its existing readers.
mod measurement_json {
    use super::*;
    pub(super) fn serialize<S:serde::Serializer>(row:&BatchRow,serializer:S)->std::result::Result<S::Ok,S::Error> {
        let mut value=serde_json::to_value(row).map_err(<S::Error as serde::ser::Error>::custom)?;value["seed"]=row.seed.to_string().into();value.serialize(serializer)
    }
    pub(super) fn deserialize<'de,D:serde::Deserializer<'de>>(deserializer:D)->std::result::Result<BatchRow,D::Error> {
        let mut value=serde_json::Value::deserialize(deserializer)?;
        let seed=value.get("seed").and_then(serde_json::Value::as_str).ok_or_else(||<D::Error as serde::de::Error>::custom("measurement seed must be a canonical unsigned decimal string"))?;
        let seed=super::super::json_seed::parse(seed).map_err(<D::Error as serde::de::Error>::custom)?;value["seed"]=seed.into();serde_json::from_value(value).map_err(<D::Error as serde::de::Error>::custom)
    }
}

fn safe_name(name:&str)->bool {!name.is_empty()&&name!="."&&name!=".."&&name.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'-'||byte==b'_')}
fn unique_names<'a>(names:impl Iterator<Item=&'a str>,kind:&str)->Result<()> {
    let mut seen=BTreeSet::new();for name in names {if !safe_name(name)||!seen.insert(name) {return Err(format!("invalid or duplicate {kind} name {name:?}").into());}}Ok(())
}
fn validate(plan:&Plan)->Result<()> {
    if plan.format!=1||!safe_name(&plan.name) {return Err("unsupported experiment format or invalid name".into());}
    if plan.releases.is_empty()||plan.scenarios.is_empty()||plan.gates.is_empty() {return Err("experiment requires explicit releases, scenarios and gates".into());}
    unique_names(plan.releases.iter().map(|release|release.name.as_str()),"release")?;
    unique_names(plan.scenarios.iter().map(|scenario|scenario.name.as_str()),"scenario")?;
    unique_names(plan.gates.iter().map(|gate|gate.name.as_str()),"gate")?;
    let mut seen=BTreeSet::new();
    for (label,seeds) in [("selection",&plan.selection_seeds),("confirmation",&plan.confirmation_seeds)] {
        if seeds.is_empty() {return Err(format!("{label} seed set must be explicit and nonempty").into());}
        for seed in seeds {if !seen.insert(*seed) {return Err(format!("duplicate seed {seed}: selection and confirmation seeds must be disjoint").into());}}
    }
    for scenario in &plan.scenarios {
        cap_time(scenario.day_cap)?;
        let Controllers::Native {players}=scenario.controllers;
        if players==0||scenario.timeout_seconds==0 {return Err("controller populations and execution timeouts must be positive".into());}
    }
    if plan.required_outputs.len()!=2||!plan.required_outputs.contains(&RequiredOutput::SavedRun)||!plan.required_outputs.contains(&RequiredOutput::Metrics) {return Err("experiments require exactly saved-run and metrics outputs".into());}
    for gate in &plan.gates {
        if !plan.releases.iter().any(|release|release.name==gate.release)||!plan.scenarios.iter().any(|scenario|scenario.name==gate.scenario) {return Err(format!("gate {} names an undeclared release or scenario",gate.name).into());}
        match &gate.criterion {
            Criterion::MetricRange {metric,minimum,maximum}=>{
                if metric.is_empty()||(minimum.is_none()&&maximum.is_none())||minimum.zip(*maximum).is_some_and(|(lo,hi)|lo>hi) {return Err(format!("gate {} requires a metric and valid bounds",gate.name).into());}
            },
            Criterion::Unmeasured {reason}=>if reason.trim().is_empty() {return Err("unmeasured evidence requires a reason".into());},
        }
    }
    Ok(())
}
fn identity<T:Serialize>(domain:&[u8],value:&T)->Result<Digest> {
    let payload=a2_release::canonical_json(value)?;let mut hash=blake3::Hasher::new();
    hash.update(domain);hash.update(&u64::try_from(payload.len())?.to_le_bytes());hash.update(&payload);
    Ok(Digest::from(*hash.finalize().as_bytes()))
}
fn plan_digest(resolved:&ResolvedPlan)->Result<Digest> {identity(b"aincrad2-experiment-plan-v1\0",resolved)}
fn read_json<T:serde::de::DeserializeOwned>(path:&Path)->Result<T> {Ok(a2_release::decode_json(&fs::read(path)?,&path.display().to_string())?)}
fn write_json<T:Serialize>(path:&Path,value:&T)->Result<()> {
    let pending=path.with_extension("json.tmp");fs::write(&pending,serde_json::to_vec_pretty(value)?)?;fs::rename(pending,path)?;Ok(())
}
fn new_root(root:&Path)->Result<()> {
    if let Some(parent)=root.parent().filter(|parent|!parent.as_os_str().is_empty()) {fs::create_dir_all(parent)?;}fs::create_dir(root)?;Ok(())
}
pub(super) fn freeze(path:&Path,root:&Path)->Result<()> {
    let mut plan:Plan=read_json(path)?;validate(&plan)?;
    let engine=EngineDescriptor::current();let executable=std::env::current_exe()?;let executable_digest=Digest::of(&fs::read(&executable)?);
    let mut releases=Vec::new();
    for input in &mut plan.releases {
        let source=path.parent().unwrap_or(Path::new(".")).join(&input.path);
        let release=a2_release::load(&source,&engine)?;
        if release.id()!=input.release_id {return Err(format!("release {} identity differs from requested {}",input.name,input.release_id).into());}
        for scenario in &plan.scenarios {let Controllers::Native {players}=scenario.controllers;if release.packs().content().population.count!=players {return Err(format!("release {} has {} players; scenario {} requires {players}; build a distinct release",input.name,release.packs().content().population.count,scenario.name).into());}}
        input.path=PathBuf::from("releases").join(&input.name);releases.push(release);
    }
    let resolved=ResolvedPlan {format:1,plan,runtime_engine:engine,runtime_binary_digest:executable_digest};let digest=plan_digest(&resolved)?;
    new_root(root)?;fs::create_dir(root.join("releases"))?;
    for (input,release) in resolved.plan.releases.iter().zip(releases) {release.write_to(&root.join(&input.path))?;}
    fs::copy(executable,root.join("worldlab"))?;
    if Digest::of(&fs::read(root.join("worldlab"))?)!=executable_digest {return Err("runtime binary changed while freezing the experiment".into());}
    write_json(&root.join("plan.json"),&FrozenPlan {digest,resolved})?;
    println!("Frozen experiment {digest} at {}",root.display());Ok(())
}
fn frozen(root:&Path)->Result<FrozenPlan> {
    let frozen:FrozenPlan=read_json(&root.join("plan.json"))?;validate(&frozen.resolved.plan)?;
    if frozen.resolved.format!=1||plan_digest(&frozen.resolved)?!=frozen.digest {return Err("frozen experiment plan digest mismatch".into());}
    for release in &frozen.resolved.plan.releases {if release.path!=PathBuf::from("releases").join(&release.name) {return Err("frozen releases must use bundle-relative artifact paths".into());}}
    Ok(frozen)
}
fn requested(resolved:&ResolvedPlan)->Vec<RunResult> {
    let mut runs=Vec::new();
    for release in &resolved.plan.releases {for scenario in &resolved.plan.scenarios {for (phase,seeds) in [(Phase::Selection,&resolved.plan.selection_seeds),(Phase::Confirmation,&resolved.plan.confirmation_seeds)] {for &seed in seeds {
        let scenario_id=identity(b"aincrad2-experiment-scenario-v1\0",&(scenario,seed.to_string())).expect("scenario serializes");
        let identity=RunIdentity {release:release.name.clone(),release_id:release.release_id,runtime_build:resolved.runtime_binary_digest,engine:resolved.runtime_engine.clone(),scenario:scenario.name.clone(),scenario_id,phase,seed};
        let artifact=PathBuf::from(&release.name).join(&scenario.name).join(phase.name()).join(format!("s{seed}"));
        runs.push(RunResult {identity,artifact,status:RunStatus::Missing {attempted:false,reason:"requested run has no result".into()}});
    }}}}
    runs
}
fn evaluate(resolved:&ResolvedPlan,runs:&[RunResult])->Evidence {
    let mut gates=Vec::new();
    for gate in &resolved.plan.gates {
        let selected:Vec<_>=runs.iter().filter(|run|run.identity.release==gate.release&&run.identity.scenario==gate.scenario&&run.identity.phase==gate.phase).collect();
        let mut violations=Vec::new();let mut unavailable=Vec::new();let mut observed=0;
        for run in &selected {
            let measured=match (&gate.criterion,&run.status) { (Criterion::MetricRange {metric,..},RunStatus::Valid {row})=>row.metrics.values.get(metric).copied(),_=>None };
            let Some(value)=measured else {unavailable.push(run.identity.seed);continue;};observed+=1;
            if let Criterion::MetricRange {minimum,maximum,..}=&gate.criterion {if minimum.is_some_and(|lo|value<lo)||maximum.is_some_and(|hi|value>hi) {violations.push(run.identity.seed);}}
        }
        let status=if !violations.is_empty() {GateStatus::Failed} else if !unavailable.is_empty() {GateStatus::Incomplete} else {GateStatus::Passed};
        gates.push(GateResult {name:gate.name.clone(),dimension:gate.dimension.clone(),status,expected:selected.len(),observed,violations,unavailable,reason:match &gate.criterion {Criterion::Unmeasured {reason}=>Some(reason.clone()),_=>None}});
    }
    let valid=runs.iter().filter(|run|matches!(run.status,RunStatus::Valid {..})).count();
    let invalid=runs.iter().filter(|run|matches!(run.status,RunStatus::Invalid {..})).count();let errors=runs.iter().filter(|run|matches!(run.status,RunStatus::Error {..})).count();
    let timeouts=runs.iter().filter(|run|matches!(run.status,RunStatus::Timeout {..})).count();
    let comparisons=comparisons(resolved,runs);
    let status=if gates.iter().any(|gate|gate.status==GateStatus::Failed)||invalid>0 {GateStatus::Failed} else if valid!=runs.len()||gates.iter().any(|gate|gate.status==GateStatus::Incomplete)||comparisons.iter().any(|comparison|comparison.error.is_some()) {GateStatus::Incomplete} else {GateStatus::Passed};
    Evidence {format:1,plan_digest:plan_digest(resolved).expect("resolved plan serializes"),status,requested:runs.len(),attempted:runs.iter().filter(|run|run.status.attempted()).count(),valid,invalid,timeouts,errors,missing:runs.len()-valid-invalid-errors-timeouts,gates,runs:runs.to_vec(),comparisons,notes:"Local offline evidence for the explicitly frozen gates only; short pilots do not establish reliability, prepared-party difficulty, or human biography quality. Pairing preserves seed identity, not identical random draws after histories diverge. No aggregate score can override a failed guardrail."}
}
fn comparisons(resolved:&ResolvedPlan,runs:&[RunResult])->Vec<Comparison> {
    let Some(baseline)=resolved.plan.releases.first() else {return Vec::new();};let mut comparisons=Vec::new();
    for candidate in resolved.plan.releases.iter().skip(1) {for scenario in &resolved.plan.scenarios {for (phase,seeds) in [(Phase::Selection,&resolved.plan.selection_seeds),(Phase::Confirmation,&resolved.plan.confirmation_seeds)] {
        let rows=|release:&str| -> BTreeMap<u64,BatchRow> {runs.iter().filter(|run|run.identity.release==release&&run.identity.scenario==scenario.name&&run.identity.phase==phase).filter_map(|run|match &run.status {RunStatus::Valid {row}=>Some((run.identity.seed,row.clone())),_=>None}).collect()};
        let a=rows(&baseline.name);let b=rows(&candidate.name);let paired_seeds:Vec<_>=seeds.iter().filter(|seed|a.contains_key(*seed)&&b.contains_key(*seed)).collect();
        let av:Vec<_>=paired_seeds.iter().map(|seed|a[*seed].clone()).collect();let bv:Vec<_>=paired_seeds.iter().map(|seed|b[*seed].clone()).collect();
        let (effects,error)=if av.is_empty() {(Vec::new(),None)} else {match experiments::paired(&av,&bv,false) {Ok(effects)=>(effects,None),Err(error)=>(Vec::new(),Some(error.to_string()))}};
        comparisons.push(Comparison {baseline:baseline.name.clone(),candidate:candidate.name.clone(),scenario:scenario.name.clone(),phase,requested_pairs:seeds.len(),valid_pairs:av.len(),effects,error});
    }}}
    comparisons
}
fn validate_result(resolved:&ResolvedPlan,job:&RunResult,root:&Path)->Result<BatchRow> {
    let rows:Vec<BatchRow>=read_json(&root.join(&job.artifact).join("work/metrics.json"))?;
    let [row]=rows.as_slice() else {return Err("run must have exactly one measured result".into());};
    let scenario=resolved.plan.scenarios.iter().find(|scenario|scenario.name==job.identity.scenario).expect("declared scenario");
    let saved=storage::load(&root.join(&job.artifact).join(format!("work/s{}",job.identity.seed)))?;
    let Controllers::Native {players}=scenario.controllers;
    if row.seed!=job.identity.seed||row.invariant_error.is_some()||row.final_hash!=saved.meta.final_hash||saved.release.release_id!=job.identity.release_id||saved.release.execution.executable_digest!=job.identity.runtime_build||saved.release.execution.engine!=job.identity.engine||saved.meta.seed!=job.identity.seed||saved.meta.day_cap!=scenario.day_cap||saved.meta.players!=u32::from(players)||!saved.release.scenario.external_players.is_empty()||saved.meta.profile.is_some() {return Err("result violates frozen release, runtime, scenario, hash or invariant contract".into());}
    if row.elapsed_micros!=saved.meta.elapsed_micros||row.metrics.values.get("elapsed_micros")!=Some(&i64::try_from(row.elapsed_micros)?) {return Err("elapsed measurement differs from archived run metadata".into());}
    let peak:u64=fs::read_to_string(saved.root.join("peak-state-bytes.txt"))?.parse()?;
    if row.peak_state_bytes!=peak||row.metrics.values.get("peak_allocation_bound_bytes")!=Some(&i64::try_from(peak)?) {return Err("allocation bound differs from archived run measurement".into());}
    let canonical=metrics::measure_recognised(&saved.world,&saved.content,&saved.recognised);
    // Restoring a checkpoint rebuilds scratch buffers and spare capacities. Their
    // resident bounds remain execution measurements, rather than restored-state facts.
    for (name,value) in canonical.values {
        if matches!(name.as_str(),"instrumentation.state_bytes"|"ledger.state_bytes") {continue;}
        if row.metrics.values.get(&name)!=Some(&value) {return Err(format!("metric {name} differs from saved observable state").into());}
    }
    for name in canonical.unavailable {if !row.metrics.unavailable.contains(&name)||row.metrics.values.contains_key(&name) {return Err(format!("metric {name} availability differs from saved observable state").into());}}
    Ok(row.clone())
}
fn result_status(resolved:&ResolvedPlan,job:&RunResult,output:&Path)->RunStatus {
    let work=output.join(&job.artifact).join("work");let saved=work.join(format!("s{}",job.identity.seed));
    for path in [work.join("metrics.json"),saved.join("meta.json"),saved.join("snapshots/final.bin")] {
        if !path.exists() {return RunStatus::Missing {attempted:true,reason:format!("required output is missing: {}",path.display())};}
    }
    match validate_result(resolved,job,output) {Ok(row)=>RunStatus::Valid {row},Err(error)=>RunStatus::Invalid {reason:error.to_string()}}
}
fn execute_job(bundle:&Path,resolved:&ResolvedPlan,job:&RunResult,output:&Path)->Result<RunStatus> {
    let binary=bundle.join("worldlab");if Digest::of(&fs::read(&binary)?)!=resolved.runtime_binary_digest {return Ok(RunStatus::Invalid {reason:"frozen runtime binary digest mismatch".into()});}
    let input=resolved.plan.releases.iter().find(|release|release.name==job.identity.release).expect("declared release");
    let release=match a2_release::load(&bundle.join(&input.path),&resolved.runtime_engine) {Ok(release)=>release,Err(error)=>return Ok(RunStatus::Invalid {reason:error.to_string()})};
    if release.id()!=job.identity.release_id {return Ok(RunStatus::Invalid {reason:"frozen release identity mismatch".into()});}
    let scenario=resolved.plan.scenarios.iter().find(|scenario|scenario.name==job.identity.scenario).expect("declared scenario");
    let root=output.join(&job.artifact);let stdout=fs::File::create(root.join("stdout.log"))?;let stderr=fs::File::create(root.join("stderr.log"))?;
    let mut child=Command::new(&binary).args(["batch","--release"]).arg(bundle.join(&input.path)).args(["--seeds",&job.identity.seed.to_string(),"--day-cap",&scenario.day_cap.to_string(),"--metrics-only","-o"]).arg(root.join("work")).stdin(Stdio::null()).stdout(stdout).stderr(stderr).current_dir(bundle).spawn()?;
    let started=Instant::now();
    loop {
        if let Some(status)=child.try_wait()? {
            if !status.success() {return Ok(RunStatus::Error {reason:format!("runtime exited with {status}; see stderr.log")});}
            return Ok(result_status(resolved,job,output));
        }
        if started.elapsed()>=Duration::from_secs(u64::from(scenario.timeout_seconds)) {child.kill()?;child.wait()?;return Ok(RunStatus::Timeout {reason:format!("execution exceeded {} seconds",scenario.timeout_seconds)});}
        std::thread::sleep(Duration::from_millis(20));
    }
}
pub(super) fn run(bundle:&Path,output:&Path)->Result<()> {
    let bundle=fs::canonicalize(bundle)?;let frozen=frozen(&bundle)?;new_root(output)?;let output=fs::canonicalize(output)?;
    write_json(&output.join("plan.json"),&frozen)?;
    let mut runs=requested(&frozen.resolved);write_json(&output.join("evidence.json"),&evaluate(&frozen.resolved,&runs))?;
    for index in 0..runs.len() {
        let job=&mut runs[index];let root=output.join(&job.artifact);fs::create_dir_all(&root)?;job.status=RunStatus::Running;write_json(&root.join("result.json"),job)?;
        job.status=match execute_job(&bundle,&frozen.resolved,job,&output) {Ok(status)=>status,Err(error)=>RunStatus::Error {reason:error.to_string()}};
        write_json(&root.join("result.json"),job)?;
        write_json(&output.join("evidence.json"),&evaluate(&frozen.resolved,&runs))?;
    }
    report(&bundle,&output)
}
pub(super) fn report(bundle:&Path,output:&Path)->Result<()> {
    let frozen=frozen(bundle)?;let recorded:FrozenPlan=read_json(&output.join("plan.json"))?;
    if recorded.digest!=frozen.digest||plan_digest(&recorded.resolved)?!=frozen.digest {return Err("result set belongs to a different frozen plan".into());}
    let mut runs=requested(&frozen.resolved);
    for job in &mut runs {
        let result=output.join(&job.artifact).join("result.json");
        if !result.exists() {if output.join(&job.artifact).exists() {job.status=RunStatus::Missing {attempted:true,reason:"result record is missing from an attempted run".into()};}continue;}
        match read_json::<RunResult>(&result) {
            Ok(recorded) if recorded.identity==job.identity&&recorded.artifact==job.artifact=>{
                job.status=match recorded.status {RunStatus::Running=>RunStatus::Missing {attempted:true,reason:"execution was interrupted before producing a result".into()},RunStatus::Valid {..}=>result_status(&frozen.resolved,job,output),status=>status};
            },
            Ok(_)=>job.status=RunStatus::Invalid {reason:"run identity differs from requested workload".into()},
            Err(error)=>job.status=RunStatus::Invalid {reason:format!("invalid result record: {error}")},
        }
    }
    let evidence=evaluate(&frozen.resolved,&runs);write_json(&output.join("evidence.json"),&evidence)?;
    println!("Experiment {}: {:?}; {} requested, {} valid, {} invalid, {} errors, {} timeouts, {} missing",frozen.digest,evidence.status,evidence.requested,evidence.valid,evidence.invalid,evidence.errors,evidence.timeouts,evidence.missing);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan()->Plan {
        Plan {format:1,name:"pilot".into(),releases:vec![ReleaseInput {name:"baseline".into(),path:"baseline.a2".into(),release_id:Digest::of(b"baseline")}],scenarios:vec![Scenario {name:"native".into(),controllers:Controllers::Native {players:3},day_cap:1,timeout_seconds:30}],selection_seeds:vec![1,2,3],confirmation_seeds:vec![11,12,13],gates:vec![Gate {name:"mortality".into(),dimension:Dimension::Mortality,release:"baseline".into(),scenario:"native".into(),phase:Phase::Confirmation,criterion:Criterion::MetricRange {metric:"deaths".into(),minimum:Some(0),maximum:Some(0)}}],required_outputs:vec![RequiredOutput::SavedRun,RequiredOutput::Metrics]}
    }
    #[test]
    fn fresh_seeds_and_complete_strict_plans_are_required() {
        let mut p=plan();validate(&p).unwrap();p.confirmation_seeds.push(2);assert!(validate(&p).unwrap_err().to_string().contains("selection"));
        let mut json=serde_json::to_value(plan()).unwrap();json.as_object_mut().unwrap().remove("confirmation_seeds");assert!(a2_release::decode_json::<Plan>(&serde_json::to_vec(&json).unwrap(),"experiment plan").is_err());
        json=serde_json::to_value(plan()).unwrap();json["optimizer_score"]=1.into();assert!(a2_release::decode_json::<Plan>(&serde_json::to_vec(&json).unwrap(),"experiment plan").is_err());
    }
    #[test]
    fn mortality_failure_overrides_missing_evidence_without_reducing_denominators() {
        let p=plan();let resolved=resolved_for_test(p.clone());let mut runs=requested(&resolved);
        assert_eq!(runs.len(),6);assert_eq!(evaluate(&resolved,&runs).status,GateStatus::Incomplete);
        for run in &mut runs {run.status=RunStatus::Valid {row:row(run.identity.seed,0)};}
        assert_eq!(evaluate(&resolved,&runs).status,GateStatus::Passed);
        runs[3].status=RunStatus::Valid {row:row(runs[3].identity.seed,1)};
        runs[4].status=RunStatus::Timeout {reason:"deadline".into()};
        let report=evaluate(&resolved,&runs);assert_eq!(report.status,GateStatus::Failed);assert_eq!(report.requested,6);assert_eq!(report.valid,5);assert_eq!(report.timeouts,1);assert_eq!(report.gates[0].expected,3);assert_eq!(report.gates[0].observed,2);
        runs[3].status=RunStatus::Missing {attempted:true,reason:"lost result".into()};assert_eq!(evaluate(&resolved,&runs).status,GateStatus::Incomplete);
    }
    #[test]
    fn frozen_digest_covers_gates_seeds_build_and_horizons() {
        let resolved=resolved_for_test(plan());let digest=plan_digest(&resolved).unwrap();
        let mut changed=resolved.clone();changed.plan.scenarios[0].day_cap=2;assert_ne!(digest,plan_digest(&changed).unwrap());
        changed=resolved.clone();changed.runtime_binary_digest=Digest::of(b"other executable");assert_ne!(digest,plan_digest(&changed).unwrap());
        changed=resolved.clone();changed.plan.gates[0].criterion=Criterion::Unmeasured {reason:"prepared party evidence absent".into()};assert_ne!(digest,plan_digest(&changed).unwrap());
    }
    #[test]
    fn the_full_seed_domain_survives_frozen_plans_scenario_identities_and_evidence() {
        let mut p=plan();p.selection_seeds=vec![u64::MAX];p.confirmation_seeds=vec![0];validate(&p).unwrap();
        let resolved=resolved_for_test(p);let digest=plan_digest(&resolved).unwrap();let frozen=FrozenPlan {digest,resolved};
        let bytes=a2_release::canonical_json(&frozen).unwrap();let decoded:FrozenPlan=a2_release::decode_json(&bytes,"frozen maximum seed").unwrap();
        assert_eq!(decoded.resolved.plan.selection_seeds,vec![u64::MAX]);assert_eq!(decoded.resolved.plan.confirmation_seeds,vec![0]);assert_eq!(plan_digest(&decoded.resolved).unwrap(),digest);
        let mut runs=requested(&decoded.resolved);let run_bytes=a2_release::canonical_json(&runs[0]).unwrap();let run:RunResult=a2_release::decode_json(&run_bytes,"maximum seed identity").unwrap();
        assert_eq!(run.identity.seed,u64::MAX);assert_eq!(run.identity.scenario_id,runs[0].identity.scenario_id);
        runs[0].status=RunStatus::Valid {row:row(u64::MAX,0)};let bytes=a2_release::canonical_json(&evaluate(&decoded.resolved,&runs)).unwrap();let json:serde_json::Value=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["runs"][0]["identity"]["seed"],u64::MAX.to_string());assert_eq!(json["runs"][0]["status"]["row"]["seed"],u64::MAX.to_string());assert_eq!(json["gates"][0]["unavailable"][0],"0");
        let saved:RunResult=a2_release::decode_json(&serde_json::to_vec(&json["runs"][0]).unwrap(),"maximum seed measurement").unwrap();
        assert!(matches!(saved.status,RunStatus::Valid {row} if row.seed==u64::MAX));
    }
    #[test]
    fn report_retains_crashes_timeouts_corruption_and_interrupted_or_absent_results() {
        let resolved=resolved_for_test(plan());let frozen=FrozenPlan {digest:plan_digest(&resolved).unwrap(),resolved};
        let root=std::env::temp_dir().join(format!("a2-frozen-evidence-{}",std::process::id()));
        if root.exists() {fs::remove_dir_all(&root).unwrap();}fs::create_dir(&root).unwrap();
        let bundle=root.join("bundle");let output=root.join("results");fs::create_dir(&bundle).unwrap();fs::create_dir(&output).unwrap();
        write_json(&bundle.join("plan.json"),&frozen).unwrap();write_json(&output.join("plan.json"),&frozen).unwrap();
        let mut runs=requested(&frozen.resolved);
        runs[0].status=RunStatus::Error {reason:"runtime crashed".into()};runs[1].status=RunStatus::Timeout {reason:"deadline".into()};runs[2].status=RunStatus::Running;
        runs[3].status=RunStatus::Valid {row:row(runs[3].identity.seed,0)};
        for run in runs.iter().take(4) {let dir=output.join(&run.artifact);fs::create_dir_all(&dir).unwrap();write_json(&dir.join("result.json"),run).unwrap();}
        let corrupt=output.join(&runs[4].artifact);fs::create_dir_all(&corrupt).unwrap();fs::write(corrupt.join("result.json"),b"{}").unwrap();
        report(&bundle,&output).unwrap();
        let json:serde_json::Value=read_json(&output.join("evidence.json")).unwrap();
        assert_eq!(json["requested"],6);assert_eq!(json["attempted"],5);assert_eq!(json["errors"],1);assert_eq!(json["timeouts"],1);assert_eq!(json["invalid"],1);assert_eq!(json["missing"],3);assert_eq!(json["status"],"failed");
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn completed_native_measurements_validate_against_their_restored_archive() {
        let tree=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let release=a2_cardinal::release::compile_release(a2_cardinal::release::BuildOptions {world:tree.clone(),battle:tree.clone(),narration:tree,overlays:Vec::new(),players:Some(3),floors:Some(1),calibration:None},&EngineDescriptor::current()).unwrap();
        let mut resolved=resolved_for_test(plan());resolved.plan.releases[0].release_id=release.id();resolved.runtime_binary_digest=Digest::parse(&storage::code_identity().unwrap()).unwrap();
        let job=requested(&resolved).remove(3);let root=std::env::temp_dir().join(format!("a2-restored-experiment-{}",std::process::id()));
        if root.exists() {fs::remove_dir_all(&root).unwrap();}let work=root.join(&job.artifact).join("work");fs::create_dir_all(&work).unwrap();
        let options=RunOptions {seed:job.identity.seed,day_cap:1,output:Some(work.join(format!("s{}",job.identity.seed))),..Default::default()};
        let run=run_with_release_progress(&options,&release,false).unwrap();
        let row=BatchRow {seed:job.identity.seed,metrics:run_metrics(&run).unwrap(),patterns:Vec::new(),elapsed_micros:run.elapsed_micros,final_hash:a2_sim::world::hex(&run.world.hash()),invariant_error:None,peak_state_bytes:run.peak_state.bytes};
        write_json(&work.join("metrics.json"),&vec![row]).unwrap();validate_result(&resolved,&job,&root).unwrap();
        release.write_to(&root.join("baseline.a2")).unwrap();let mut maximum=plan();maximum.releases[0].release_id=release.id();maximum.selection_seeds=vec![u64::MAX];maximum.confirmation_seeds=vec![0];
        write_json(&root.join("maximum.json"),&maximum).unwrap();freeze(&root.join("maximum.json"),&root.join("frozen")).unwrap();
        let maximum=frozen(&root.join("frozen")).unwrap();assert_eq!(maximum.resolved.plan.selection_seeds,vec![u64::MAX]);assert_eq!(maximum.resolved.plan.confirmation_seeds,vec![0]);assert_eq!(plan_digest(&maximum.resolved).unwrap(),maximum.digest);assert_eq!(requested(&maximum.resolved)[0].identity.seed,u64::MAX);
        fs::remove_dir_all(root).unwrap();
    }
    fn row(seed:u64,deaths:i64)->BatchRow {BatchRow {seed,metrics:Metrics {values:[("deaths".into(),deaths)].into_iter().collect(),unavailable:Vec::new()},patterns:Vec::new(),elapsed_micros:0,final_hash:Digest::of(b"world").hex(),invariant_error:None,peak_state_bytes:0}}
    fn resolved_for_test(mut plan:Plan)->ResolvedPlan {for release in &mut plan.releases {release.path=PathBuf::from("releases").join(&release.name);}ResolvedPlan {format:1,plan,runtime_engine:EngineDescriptor::current(),runtime_binary_digest:Digest::of(b"binary")}}
}
