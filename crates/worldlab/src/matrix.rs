//! Bounded independent experiments with one baseline and durable per-seed results.
use super::*;
use a2_worldlab::tuning_catalogue::{self,ParameterError};
use std::sync::{atomic::{AtomicUsize,Ordering},mpsc};

#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    output:PathBuf,
    #[serde(default="default_content")] content:PathBuf,
    #[serde(default="default_content")] battle_content:PathBuf,
    #[serde(default="default_content")] battle_text:PathBuf,
    #[serde(default="default_players")] players:u16,
    #[serde(default="default_floors")] floors:u8,
    #[serde(default="default_days")] day_cap:u32,
    // Applied, in order, to the baseline and to every candidate before the candidate's own, so that a
    // matrix compares variations of one authored world rather than of the bare pack.
    #[serde(default)] overlays:Vec<PathBuf>,
    seeds:Vec<u64>,
    #[serde(default="default_jobs")] jobs:usize,
    variants:Vec<Variant>,
}
fn default_content()->PathBuf {"content".into()}
fn default_players()->u16 {200}
fn default_floors()->u8 {3}
fn default_days()->u32 {180}
fn default_jobs()->usize {1}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Variant {
    name:String,
    #[serde(default)] overlays:Vec<PathBuf>,
    #[serde(default)] disable:Vec<String>,
    #[serde(default)] changes:Vec<Change>,
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {parameter:String,value:i64}

#[derive(Clone,Serialize,Deserialize)]
#[serde(tag="status",rename_all="kebab-case")]
enum JobStatus {Pending,Complete {row:BatchRow},Failed {kind:String,reason:String}}
#[derive(Clone,Serialize,Deserialize)]
struct Job {variant:String,seed:u64,artifact:PathBuf,#[serde(flatten)] status:JobStatus}
#[derive(Serialize)]
struct Candidate {
    name:String,status:String,reason:Option<String>,content_fingerprint:Option<String>,story_fingerprint:Option<String>,effects:Vec<experiments::Effect>,paired_seeds:Vec<u64>,
}
#[derive(Serialize)]
struct Report {
    format:u32,code:String,plan:Plan,battle_fingerprint:Option<String>,status:String,error:Option<String>,candidates:Vec<Candidate>,jobs:Vec<Job>,notes:&'static str,
}
struct Prepared {name:String,options:RunOptions,content:Arc<Content>,story:a2_story::StoryPack}

fn validate(plan:&Plan)->Result<()> {
    if plan.jobs==0 {return Err("matrix jobs must be positive".into());}
    if plan.players==0 {return Err("matrix players must be positive".into());}
    if plan.floors==0 {return Err("matrix floors must be positive".into());}
    cap_time(plan.day_cap)?;
    if plan.seeds.is_empty() {return Err("matrix requires explicit nonempty seeds".into());}
    let mut seeds=hashbrown::HashSet::new();
    for seed in &plan.seeds {if !seeds.insert(seed) {return Err(format!("duplicate matrix seed {seed}").into());}}
    if plan.variants.is_empty() {return Err("matrix requires at least one variant".into());}
    let mut names:hashbrown::HashSet<_>=["baseline","variants","matrix.json","matrix.json.tmp"].into_iter().collect();
    for variant in &plan.variants {
        if variant.name.is_empty()||variant.name=="."||variant.name==".."||!variant.name.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'-'||byte==b'_'||byte==b'.') {return Err(format!("invalid matrix variant name {:?}; use ASCII letters, digits, '.', '-' and '_'",variant.name).into());}
        if !names.insert(variant.name.as_str()) {return Err(format!("duplicate or reserved matrix variant name {}",variant.name).into());}
        if !variant.disable.is_empty() {
            if variant.disable.iter().any(|name|name=="none") {return Err("matrix disable lists name actual subsystems; omit the list for no ablation".into());}
            experiments::selection(Some(&variant.disable.join(",")))?;
        }
        if variant.changes.len()>1 {return Err(format!("variant {} has multiple scalar changes; combine authored overlays for multiple knobs",variant.name).into());}
        if variant.changes.iter().any(|change|change.parameter.is_empty()) {return Err("matrix scalar parameter is empty".into());}
        let mut overlays=hashbrown::HashSet::new();for overlay in &variant.overlays {if !overlays.insert(overlay) {return Err(format!("duplicate overlay in variant {}: {}",variant.name,overlay.display()).into());}}
    }
    Ok(())
}
fn options(plan:&Plan)->RunOptions {
    RunOptions {content:plan.content.clone(),battle_content:plan.battle_content.clone(),battle_text:plan.battle_text.clone(),players:Some(plan.players),floors:Some(plan.floors),day_cap:plan.day_cap,overlay:plan.overlays.clone(),..Default::default()}
}
fn checkpoint(root:&Path,report:&Report)->Result<()> {
    let pending=root.join("matrix.json.tmp");fs::write(&pending,serde_json::to_vec_pretty(report)?)?;fs::rename(pending,root.join("matrix.json"))?;Ok(())
}
fn candidate(name:&str)->Candidate {Candidate {name:name.into(),status:"pending".into(),reason:None,content_fingerprint:None,story_fingerprint:None,effects:Vec::new(),paired_seeds:Vec::new()}}
fn prepared(name:&str,options:RunOptions,content:Arc<Content>,battle:&BattleRules)->Result<Prepared> {
    content.validate_runtime_cache()?;content.validate_runtime()?;a2_cardinal::battle::check_bridge(&content,&battle.pack)?;
    let story=compile_story(&options,&content)?;
    Ok(Prepared {name:name.into(),options,content,story})
}
fn compile_candidates(plan:&Plan,root:&Path,report:&mut Report)->Result<(Vec<Prepared>,BattleRules)> {
    let options=options(plan);let baseline=compile(&options)?;let battle=compile_battle(&options,&baseline)?;
    report.battle_fingerprint=Some(a2_sim::world::hex(&battle.pack.fingerprint()));
    let mut packs=vec![prepared("baseline",options.clone(),baseline,&battle)?];
    for (index,variant) in plan.variants.iter().enumerate() {
        let mut changed_options=options.clone();changed_options.overlay.extend(variant.overlays.iter().cloned());
        let content=if let Some(change)=variant.changes.first() {
            let parameter=tuning_catalogue::resolve_parameter(&plan.content,&change.parameter)?;
            changed_options.development_variant=Some(a2_release::DevelopmentVariant {baseline_world_overlays:Vec::new(),format:a2_release::DEVELOPMENT_VARIANT_FORMAT,numeric_override:Some(a2_release::NumericOverride {canonical_selector:parameter.selector.clone(),value_decimal:change.value.to_string()}),disabled_subsystems:Vec::new()});
            if parameter.category=="population"&&parameter.selector.ends_with(".count.arg[0]") {return Err("matrix scalar population count conflicts with players".into());}
            match tuning_catalogue::compile_variant_with_overlays(&plan.content,&root.join("variants").join(&variant.name),&parameter.selector,change.value,&changed_options.overlay) {
                Ok(mut content)=>{apply_run_overrides(&mut content,&changed_options)?;Arc::new(content)},
                Err(ParameterError::Invalid {reason,..})=>{report.candidates[index+1].status="invalid".into();report.candidates[index+1].reason=Some(reason);continue;},
                Err(ParameterError::Unsupported {reason,..})=>{report.candidates[index+1].status="unsupported".into();report.candidates[index+1].reason=Some(reason);continue;},
                Err(ParameterError::Setup(error))=>return Err(error),
            }
        } else {compile(&changed_options)?};
        let disabled=if variant.disable.is_empty() {Vec::new()} else {experiments::selection(Some(&variant.disable.join(",")))?};
        let content=experiments::without(&content,&disabled)?;
        if changed_options.development_variant.is_some()||!variant.disable.is_empty()||!variant.overlays.is_empty() {
            let recipe=changed_options.development_variant.get_or_insert(a2_release::DevelopmentVariant {baseline_world_overlays:Vec::new(),format:a2_release::DEVELOPMENT_VARIANT_FORMAT,numeric_override:None,disabled_subsystems:Vec::new()});
            recipe.disabled_subsystems=disabled;
        }
        packs.push(prepared(&variant.name,changed_options,content,&battle)?);
    }
    for pack in &packs {
        let candidate=report.candidates.iter_mut().find(|candidate|candidate.name==pack.name).expect("declared candidate");
        candidate.status="ready".into();candidate.content_fingerprint=Some(a2_sim::world::hex(&pack.content.fingerprint()));
        candidate.story_fingerprint=Some(a2_sim::world::hex(&pack.story.fingerprint()));
        fs::create_dir(root.join(&pack.name))?;
        fs::write(root.join(&pack.name).join("requested-seeds.json"),serde_json::to_vec_pretty(&plan.seeds)?)?;
    }
    Ok((packs,battle))
}
fn execute(pack:&Prepared,battle:&BattleRules,job:&Job,root:&Path)->Result<BatchRow> {
    let mut options=pack.options.clone();options.seed=job.seed;options.output=Some(root.join(&job.artifact));
    let run=run_with_content_progress(&options,&pack.content,battle,&pack.story,false)?;
    let world=&run.world;let mut measured=run_metrics(&run)?;
    let recalled=a2_analysis::fights::recollection(world,&world.content,&battle.text)?;
    measured.values.insert("narration.kept_fights".into(),i64::from(recalled.kept));measured.values.insert("narration.summaries_citing".into(),i64::from(recalled.citing));
    Ok(BatchRow {seed:job.seed,metrics:measured,patterns:run.recognised.counts.iter().filter(|(_,count)|**count>0).map(|(name,_)|name.clone()).collect(),elapsed_micros:run.elapsed_micros,final_hash:a2_sim::world::hex(&world.hash()),invariant_error:world.validate_invariants().err(),peak_state_bytes:run.peak_state.bytes})
}
fn caught(operation:impl FnOnce()->Result<BatchRow>)->JobStatus {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation)) {
        Ok(Ok(row))=>match &row.invariant_error {Some(reason)=>JobStatus::Failed {kind:"invariant".into(),reason:reason.clone()},None=>JobStatus::Complete {row}},
        Ok(Err(error))=>JobStatus::Failed {kind:"execution".into(),reason:error.to_string()},
        Err(panic)=>JobStatus::Failed {kind:"panic".into(),reason:panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|message|(*message).to_owned())).unwrap_or_else(||"non-string panic payload".into())},
    }
}
/// Workers mutate only their own worlds. The coordinator persists every finished
/// job immediately, while report arrays retain the requested variant/seed order.
fn schedule(packs:&[Prepared],battle:&BattleRules,root:&Path,report:&mut Report)->Result<()> {
    let tasks:Vec<_>=packs.iter().enumerate().flat_map(|(pack_index,pack)|report.plan.seeds.iter().map(move |&seed|(pack_index,Job {variant:pack.name.clone(),seed,artifact:PathBuf::from(&pack.name).join(format!("s{seed}")),status:JobStatus::Pending}))).collect();
    report.jobs=tasks.iter().map(|(_,job)|job.clone()).collect();report.status="running".into();checkpoint(root,report)?;
    let next=AtomicUsize::new(0);let (sender,receiver)=mpsc::channel();
    std::thread::scope(|scope|->Result<()> {
        for _ in 0..report.plan.jobs.min(tasks.len()) {
            let sender=sender.clone();let tasks=&tasks;let next=&next;
            scope.spawn(move || {
                loop {let index=next.fetch_add(1,Ordering::Relaxed);let Some((pack,job))=tasks.get(index) else {break;};
                    let status=caught(||execute(&packs[*pack],battle,job,root));if sender.send((index,status)).is_err() {break;}
                }
            });
        }
        drop(sender);
        for (index,status) in receiver {
            report.jobs[index].status=status;
            let job=&report.jobs[index];let directory=root.join(&job.artifact);fs::create_dir_all(&directory)?;
            let pending=directory.join("job.json.tmp");fs::write(&pending,serde_json::to_vec_pretty(job)?)?;fs::rename(pending,directory.join("job.json"))?;
            let label=match &job.status {JobStatus::Complete {..}=>"complete",JobStatus::Failed {..}=>"failed",JobStatus::Pending=>"pending"};
            eprintln!("matrix {} seed {}: {label}",job.variant,job.seed);
            checkpoint(root,report)?;
        }
        Ok(())
    })
}
fn rows(report:&Report,name:&str)->Vec<BatchRow> {
    report.jobs.iter().filter(|job|job.variant==name).filter_map(|job|match &job.status {JobStatus::Complete {row}=>Some(row.clone()),_=>None}).collect()
}
fn finish(root:&Path,report:&mut Report)->Result<()> {
    let baseline=rows(report,"baseline");
    println!("candidate | valid/requested | F1/F2/F3 clears | F1/F2/F3 clear-day medians (cleared only) | deaths median | paired seeds");
    for index in 0..report.candidates.len() {
        let name=report.candidates[index].name.clone();let rows=rows(report,&name);
        if report.candidates[index].status=="invalid"||report.candidates[index].status=="unsupported" {println!("{name} | {}: {}",report.candidates[index].status,report.candidates[index].reason.as_deref().unwrap_or("unspecified"));continue;}
        write_batch_metrics(&root.join(&name),&rows)?;
        let health=health::assemble(&root.join(&name))?;
        for row in &rows {
            if !health.seeds.iter().any(|seed|seed["seed"].as_u64()==Some(row.seed)&&seed["status"]=="completed"&&seed["invariant_error"].is_null()) {return Err(format!("matrix {name} seed {} completed but its saved evidence failed health verification",row.seed).into());}
        }
        fs::write(root.join(&name).join("health.json"),serde_json::to_vec_pretty(&health)?)?;
        report.candidates[index].status=if rows.len()==report.plan.seeds.len() {"complete"} else {"failed"}.into();
        if rows.len()!=report.plan.seeds.len() {report.candidates[index].reason=Some(format!("{} valid seeds of {} requested; failed jobs are excluded from measured outcomes",rows.len(),report.plan.seeds.len()));}
        let variant_seeds:hashbrown::HashSet<_>=rows.iter().map(|row|row.seed).collect();let paired_baseline:Vec<_>=baseline.iter().filter(|row|variant_seeds.contains(&row.seed)).cloned().collect();
        let baseline_seeds:hashbrown::HashSet<_>=paired_baseline.iter().map(|row|row.seed).collect();let paired_variant:Vec<_>=rows.iter().filter(|row|baseline_seeds.contains(&row.seed)).cloned().collect();
        report.candidates[index].paired_seeds=paired_variant.iter().map(|row|row.seed).collect();
        if !paired_baseline.is_empty()&&name!="baseline" {report.candidates[index].effects=experiments::paired(&paired_baseline,&paired_variant,false)?;}
        let clears:Vec<_>=(1..=3).map(|floor|if floor>report.plan.floors {"not-built".into()} else {rows.iter().filter(|row|row.metrics.values.contains_key(&format!("clear_day.floor{floor}"))).count().to_string()}).collect();
        let days:Vec<_>=(1..=3).map(|floor|{if floor>report.plan.floors {return "not-built".into();}let values:Vec<_>=rows.iter().filter_map(|row|row.metrics.values.get(&format!("clear_day.floor{floor}")).copied()).collect();statistics::median(&values).map_or_else(||"unavailable".into(),|value|value.to_string())}).collect();
        let deaths:Vec<_>=rows.iter().filter_map(|row|row.metrics.values.get("deaths").copied()).collect();
        println!("{name} | {}/{} | {} | {} | {} | {}",rows.len(),report.plan.seeds.len(),clears.join("/"),days.join("/"),statistics::median(&deaths).map_or_else(||"unavailable".into(),|value|value.to_string()),paired_variant.len());
    }
    for candidate in &report.candidates {if candidate.name!="baseline"&&candidate.status!="invalid"&&candidate.status!="unsupported"&&candidate.paired_seeds.is_empty() {println!("{}: paired effects unavailable; no common valid baseline and candidate seeds",candidate.name);}if !candidate.effects.is_empty() {experiments::print_effects(&format!("{} versus baseline",candidate.name),&candidate.effects,true);}}
    report.status=if report.candidates.iter().all(|candidate|candidate.status=="complete") {"complete"} else {"incomplete"}.into();checkpoint(root,report)?;
    println!("matrix: {}",root.join("matrix.json").display());
    if report.status!="complete" {return Err("matrix contains failed, invalid or unsupported candidates; see matrix.json and per-seed job.json".into());}Ok(())
}
pub(super) fn run(path:&Path)->Result<()> {
    let mut plan:Plan=serde_json::from_slice(&fs::read(path)?)?;
    // Paths are relative to the invocation directory, matching other worldlab commands.
    validate(&plan)?;
    if plan.output.exists() {return Err(format!("matrix output already exists: {}; resume is not implemented",plan.output.display()).into());}
    plan.output=std::path::absolute(&plan.output)?;
    fs::create_dir_all(plan.output.parent().ok_or("matrix output has no parent")?)?;fs::create_dir(&plan.output)?;
    let root=plan.output.clone();
    let candidates=std::iter::once(candidate("baseline")).chain(plan.variants.iter().map(|variant|candidate(&variant.name))).collect();
    let mut report=Report {format:1,code:storage::code_identity()?,plan,battle_fingerprint:None,status:"preparing".into(),error:None,candidates,jobs:Vec::new(),notes:"Baseline is run once per seed. Parallel wall timings include contention and are not performance evidence. Complete jobs retain saved runs and existing batch metrics; failed jobs never enter outcome denominators. Paired effects use only common valid seeds, with deterministic bootstrap uncertainty; inspect coverage. Multiple scalar changes require authored overlay combinations. CPU concurrency is bounded by jobs; memory budgets and verified resume are not implemented. Existing output is rejected. No campaign acceptance or interaction inference is automated."};
    checkpoint(&root,&report)?;
    let result=(|| {let (packs,battle)=compile_candidates(&report.plan.clone(),&root,&mut report)?;checkpoint(&root,&report)?;schedule(&packs,&battle,&root,&mut report)?;finish(&root,&mut report)})();
    if let Err(error)=result {report.error=Some(error.to_string());if report.status!="incomplete" {report.status="failed".into();}checkpoint(&root,&report)?;return Err(error);}Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(root:&Path)->Plan {
        let content=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        Plan {output:root.into(),content:content.clone(),battle_content:content.clone(),battle_text:content,players:3,floors:3,day_cap:1,overlays:Vec::new(),seeds:vec![42,1],jobs:1,variants:vec![Variant {name:"neutral".into(),overlays:Vec::new(),disable:Vec::new(),changes:Vec::new()},Variant {name:"without-eating".into(),overlays:Vec::new(),disable:vec!["eating".into()],changes:Vec::new()}]}
    }
    fn scratch(label:&str)->PathBuf {std::env::temp_dir().join(format!("a2-matrix-{label}-{}",std::process::id()))}
    fn jobs(root:&Path)->Vec<Job> {let report:serde_json::Value=serde_json::from_slice(&fs::read(root.join("matrix.json")).unwrap()).unwrap();serde_json::from_value(report["jobs"].clone()).unwrap()}
    #[test]
    fn strict_manifest_rejects_ambiguity_before_simulation() {
        let original=plan(Path::new("unused"));validate(&original).unwrap();
        let mut cases=Vec::new();
        let mut changed=original.clone();changed.jobs=0;cases.push(changed);
        let mut changed=original.clone();changed.seeds.push(42);cases.push(changed);
        let mut changed=original.clone();changed.seeds.clear();cases.push(changed);
        let mut changed=original.clone();changed.variants[0].name="baseline".into();cases.push(changed);
        let mut changed=original.clone();changed.variants[0].name="../escape".into();cases.push(changed);
        let mut changed=original.clone();changed.variants[0].name="variants".into();cases.push(changed);
        let mut changed=original.clone();changed.variants[0].disable=vec!["eating".into(),"eating".into()];cases.push(changed);
        let mut changed=original.clone();changed.variants[0].disable=vec!["bogus".into()];cases.push(changed);
        let mut changed=original.clone();changed.variants[0].changes=vec![Change {parameter:"hp-base".into(),value:200},Change {parameter:"hp-base".into(),value:201}];cases.push(changed);
        for invalid in cases {assert!(validate(&invalid).is_err());}
        let mut json=serde_json::to_value(&original).unwrap();json["resume"]=serde_json::json!(true);assert!(serde_json::from_value::<Plan>(json).is_err());
        let mut json=serde_json::to_value(&original).unwrap();json["variants"][0]["typo"]=serde_json::json!(true);assert!(serde_json::from_value::<Plan>(json).is_err());
        let mut json=serde_json::to_value(&original).unwrap();json["seeds"]=serde_json::json!(["bad"]);assert!(serde_json::from_value::<Plan>(json).is_err());
    }
    #[test]
    fn failures_and_panics_are_explicit_without_outcome_rows() {
        assert!(matches!(caught(||Err("execution broke".into())),JobStatus::Failed {kind,reason} if kind=="execution"&&reason=="execution broke"));
        assert!(matches!(caught(||panic!("simulation broke")),JobStatus::Failed {kind,reason} if kind=="panic"&&reason=="simulation broke"));
    }
    #[test]
    fn parallel_matrix_preserves_serial_semantics_and_requested_order() {
        let root=scratch("parallel");if root.exists() {fs::remove_dir_all(&root).unwrap();}fs::create_dir(&root).unwrap();
        for (label,count) in [("serial",1),("parallel",3)] {
            let mut plan=plan(&root.join(label));plan.jobs=count;
            let manifest=root.join(format!("{label}.json"));fs::write(&manifest,serde_json::to_vec(&plan).unwrap()).unwrap();run(&manifest).unwrap();
            assert!(run(&manifest).is_err());
        }
        let serial=jobs(&root.join("serial"));let parallel=jobs(&root.join("parallel"));
        assert_eq!(serial.len(),6);assert_eq!(parallel.len(),6);
        assert_eq!(parallel.iter().map(|job|(job.variant.as_str(),job.seed)).collect::<Vec<_>>(),vec![("baseline",42),("baseline",1),("neutral",42),("neutral",1),("without-eating",42),("without-eating",1)]);
        for (a,b) in serial.iter().zip(&parallel) {
            let (JobStatus::Complete {row:a},JobStatus::Complete {row:b})=(&a.status,&b.status) else {panic!("both runs must complete");};
            assert_eq!((&a.final_hash,&a.patterns,&a.invariant_error),(&b.final_hash,&b.patterns,&b.invariant_error));
            assert!(experiments::paired(std::slice::from_ref(a),std::slice::from_ref(b),false).unwrap().iter().all(|effect|{let value=serde_json::to_value(effect).unwrap();if value["pairs"]==0 {
                value["baseline_missing"]==1&&value["variant_missing"]==1&&value.get("difference").is_none()
            } else {value["difference"]==0&&value["interval"]==serde_json::json!([0,0])}}));
        }
        for name in ["baseline","neutral","without-eating"] {
            let rows:Vec<BatchRow>=serde_json::from_slice(&fs::read(root.join("parallel").join(name).join("metrics.json")).unwrap()).unwrap();assert_eq!(rows.iter().map(|row|row.seed).collect::<Vec<_>>(),vec![42,1]);
            for seed in [42,1] {assert!(root.join("parallel").join(name).join(format!("s{seed}/job.json")).exists());}
        }
        let baseline=a2_release::inspect(&root.join("parallel/baseline/s42/release")).unwrap();
        let ablated=a2_release::inspect(&root.join("parallel/without-eating/s42/release")).unwrap();
        assert!(baseline.build_inputs().development_variant.is_none());
        let recipe=ablated.build_inputs().development_variant.as_ref().unwrap();
        assert_eq!(recipe.disabled_subsystems,vec![a2_release::Subsystem::Eating]);
        assert!(recipe.numeric_override.is_none());assert!(recipe.baseline_world_overlays.is_empty());
        assert_ne!(baseline.id(),ablated.id());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn setup_failure_preserves_report_and_starts_no_worlds() {
        let root=scratch("setup");if root.exists() {fs::remove_dir_all(&root).unwrap();}fs::create_dir(&root).unwrap();
        let mut plan=plan(&root.join("output"));plan.variants[0].overlays.push(root.join("missing.kdl"));
        let manifest=root.join("plan.json");fs::write(&manifest,serde_json::to_vec(&plan).unwrap()).unwrap();assert!(run(&manifest).is_err());
        let report:serde_json::Value=serde_json::from_slice(&fs::read(plan.output.join("matrix.json")).unwrap()).unwrap();assert_eq!(report["status"],"failed");assert_eq!(report["jobs"],serde_json::json!([]));assert!(report["error"].is_string());assert!(!plan.output.join("baseline/s42").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
