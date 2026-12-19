//! Paired native experiments over validated content variants.
use super::*;
use a2_base::fixed::ceil_div;
use a2_content::stats::Stat;
use a2_sim::instrumentation::{Reason,Stage,SCHEMA_VERSION};
#[cfg(feature="authoring")]
use a2_worldlab::tuning_catalogue::{self,ParameterError};

pub(super) use a2_release::Subsystem;
pub(super) fn selection(text:Option<&str>)->Result<Vec<Subsystem>> {
    let Some(text)=text else {return Ok(Subsystem::ALL.to_vec());};
    if text=="none" {return Ok(Vec::new());}
    let mut selected=Vec::new();
    for name in text.split(',') {
        let found=Subsystem::ALL.into_iter().find(|system|system.name()==name).ok_or_else(||format!("unknown ablation subsystem {name}; expected eating, leisure, medicine, shelf, styles, cast, gossip or none"))?;
        if selected.contains(&found) {return Err(format!("duplicate ablation subsystem {name}").into());}selected.push(found);
    }
    Ok(selected)
}
pub(super) fn without(content:&Arc<Content>,disabled:&[Subsystem])->Result<Arc<Content>> {
    content.validate_runtime_cache()?;content.validate_runtime()?;
    if disabled.is_empty() {return Ok(Arc::clone(content));}
    let mut pack=content.as_ref().clone();
    for subsystem in disabled {match subsystem {
        // A countryside food's rule says what eating it does, and its finds are of foods with
        // a rule: without eating, neither has anything left to do.
        Subsystem::Eating=>{pack.fare=None;pack.countryside.rules.clear();pack.countryside.finds.clear();
            // A crop's stray is a countryside double, so with the finds gone no crop has one.
            for crop in &mut pack.garden.crops {crop.stray=None;}},
        Subsystem::Leisure=>{
            pack.leisure=Default::default();pack.pastimes.clear();pack.pastime_tastes.clear();pack.lifestyles.clear();
            // Enjoyment modifiers refer to removed pastime IDs; all other traits and
            // conditions retain their slots and their effects on the remaining world.
            for modifiers in pack.traits.iter_mut().map(|held|&mut held.modifiers).chain(pack.conditions.iter_mut().map(|held|&mut held.modifiers)) {modifiers.retain(|modifier|!matches!(modifier.stat,Stat::Enjoys(_)));}
        },
        Subsystem::Medicine=>pack.medicine=Default::default(),
        Subsystem::Shelf=>{pack.remedies.clear();pack.apothecary=Default::default();},
        Subsystem::Styles=>pack.styles.clear(),
        Subsystem::Cast=>pack.population.cast=false,
        Subsystem::Gossip=>pack.tuning.gossip_facts=0,
    }}
    pack.resolve_runtime()?;pack.validate_runtime()?;pack.validate_runtime_cache()?;
    Ok(Arc::new(pack))
}

#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct Sweep {pub parameter:String,pub values:Vec<i64>}
impl Sweep {
    pub(super) fn parse(text:&str)->Result<Self> {
        let (parameter,range)=text.split_once('=').ok_or("sweep requires NAME=A..B[:STEP]")?;
        if parameter.is_empty() {return Err("sweep parameter name is empty".into());}
        let (range,step)=range.rsplit_once(':').map_or((range,None),|(range,step)|(range,Some(step)));
        let (from,to)=range.split_once("..").ok_or("sweep requires a range A..B")?;
        let (from,to)=(number::<i64>(from,"sweep start").map_err(|error|error.to_string())?,number::<i64>(to,"sweep end").map_err(|error|error.to_string())?);
        let step=step.map(|step|number::<i64>(step,"sweep step").map_err(|error|error.to_string())).transpose()?.unwrap_or(if from<=to {1} else {-1});
        if step==0||(from<to&&step<0)||(from>to&&step>0) {return Err("sweep step must be nonzero and move toward the endpoint".into());}
        let mut values=Vec::new();let mut point=from;
        loop {
            if values.len()==10_001 {return Err("sweep range contains more than 10001 points".into());}
            values.push(point);
            if point==to {break;}
            // An overflowing step passes any endpoint in its requested direction.
            let Some(next)=point.checked_add(step) else {break;};
            if (step>0&&next>to)||(step<0&&next<to) {break;}point=next;
        }
        Ok(Self {parameter:parameter.into(),values})
    }
}

#[derive(Clone,Debug,Serialize)]
struct Sensitivity {target_change:Option<i64>,estimated_pairs:Option<u64>,observed_pairs:usize,status:String}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Effect {
    metric:String,requested_pairs:usize,pairs:usize,baseline_missing:usize,variant_missing:usize,
    exceeds_noise:Option<bool>,
    #[serde(flatten)]
    measured:Option<MeasuredEffect>,
}
#[derive(Clone,Debug,Serialize)]
struct MeasuredEffect {baseline:i64,variant:i64,difference:i64,interval:(i64,i64),sensitivity:Sensitivity}

fn inconclusive(pairs:usize,interval:(i64,i64))->Option<&'static str> {
    if pairs<3 {Some("inconclusive: fewer than three observed pairs")}
    else if interval.0==interval.1 {Some("inconclusive: pilot bootstrap has zero width; seed-population noise is unmeasured")}
    else {None}
}
#[derive(Clone,Copy)]
enum Count {Attempts,Passed,Refused}
fn count_key(name:&str)->Option<(Option<u32>,Stage,Count)> {
    let mut parts=name.strip_prefix("funnel.")?.split('.');let first=parts.next()?;
    let (boss,stage_name)=if let Some(boss)=first.strip_prefix("boss").and_then(|id|id.parse::<u32>().ok()) {
        if first!=format!("boss{boss}") {return None;}(Some(boss),parts.next()?)
    } else {(None,first)};
    let stage=Stage::ALL.into_iter().find(|stage|stage.name()==stage_name)?;
    let count=match parts.next()? {"attempts"=>Count::Attempts,"passed"=>Count::Passed,"refused"=>{let name=parts.next()?;Reason::ALL.into_iter().find(|reason|reason.name()==name)?;Count::Refused},_=>return None};
    parts.next().is_none().then_some((boss,stage,count))
}
fn value(row:&BatchRow,name:&str)->Option<i64> {
    if let Some(value)=row.metrics.values.get(name) {return Some(*value);}
    if row.metrics.unavailable.iter().any(|missing|missing==name) {return None;}
    if row.metrics.values.get("funnel.schema_version")!=Some(&i64::from(SCHEMA_VERSION)) {return None;}
    let bosses=*row.metrics.values.get("funnel.boss_count")?;
    if bosses<0||*row.metrics.values.get("instrumentation.state_bytes")?<=0 {return None;}
    let (boss,stage,count)=count_key(name)?;
    if !row.metrics.values.contains_key(&format!("funnel.{}.attempts",stage.name()))||!row.metrics.values.contains_key(&format!("funnel.{}.passed",stage.name())) {return None;}
    if boss.is_some_and(|boss|i64::from(boss)>=bosses) {return None;}
    match count {Count::Attempts|Count::Passed|Count::Refused=>Some(0)}
}
pub(crate) fn timing_metric(name:&str)->bool {name=="elapsed_micros"||name=="story.recognition_micros"||name=="decisions_per_second"||name.starts_with("ns_per_")||name.ends_with(".elapsed_nanos")||name.ends_with(".exclusive_nanos")||name.ends_with(".ns_per_invocation")}
fn outcome(name:&str)->bool {name=="deaths"||name=="day"||name.starts_with("clear_day")||name.ends_with(".fallen_day")}
fn rate(name:&str)->bool {name.starts_with("funnel.")&&name.ends_with("_permille")}
/// Scale the measured bootstrap half-width by the square root of the pair count.
/// This is a pilot planning estimate, not a power calculation: exchangeable seeds
/// and stable noise are assumptions, and a constant small pilot establishes no
/// population variance from which a seed requirement could be inferred.
fn sensitivity(name:&str,baseline:i64,difference:i64,interval:(i64,i64),pairs:usize)->Sensitivity {
    let target=if rate(name) {Some(100)} else if outcome(name)&&baseline!=0 {baseline.checked_abs().map(|value|ceil_div(value,10).max(1))} else {None};
    let mut result=Sensitivity {target_change:target,estimated_pairs:None,observed_pairs:pairs,status:"not-estimable: no relative tenth at a zero baseline or outside outcome/rate metrics".into()};
    if let Some(reason)=inconclusive(pairs,interval) {result.status=reason.into();return result;}
    let Some(target)=target else {return result;};
    let half=difference.checked_sub(interval.0).and_then(i64::checked_abs).zip(interval.1.checked_sub(difference).and_then(i64::checked_abs)).map(|(lo,hi)|lo.max(hi));
    let Some(half)=half else {result.status="inconclusive: interval magnitude exceeds numeric range".into();return result;};
    let numerator=i64::try_from(pairs).ok().and_then(|pairs|pairs.checked_mul(half)).and_then(|value|value.checked_mul(half));
    let denominator=target.checked_mul(target);
    if let (Some(numerator),Some(denominator))=(numerator,denominator) {result.estimated_pairs=u64::try_from(ceil_div(numerator,denominator).max(3)).ok();result.status="pilot estimate from bootstrap width; exchangeable-seed and square-root scaling assumptions, not proven power".into();}
    else {result.status="inconclusive: seed estimate exceeds numeric range".into();}
    result
}
pub(super) fn paired(a:&[BatchRow],b:&[BatchRow],timing:bool)->Result<Vec<Effect>> {
    fn indexed(rows:&[BatchRow])->Result<BTreeMap<u64,&BatchRow>> {
        let mut by=BTreeMap::new();for row in rows {if by.insert(row.seed,row).is_some() {return Err(format!("duplicate seed {} in comparison",row.seed).into());}}Ok(by)
    }
    let a=indexed(a)?;let b=indexed(b)?;
    if a.is_empty()||a.keys().ne(b.keys()) {return Err("comparison requires identical non-empty seed sets".into());}
    let names:BTreeSet<_>=a.values().chain(b.values()).flat_map(|row|row.metrics.values.keys().chain(&row.metrics.unavailable).cloned()).collect();
    let mut effects=Vec::new();
    for name in names {
        if !timing&&timing_metric(&name) {continue;}
        let (mut av,mut bv,mut differences)=(Vec::new(),Vec::new(),Vec::new());
        let (mut baseline_missing,mut variant_missing)=(0,0);
        for (seed,row) in &a {
            let (left,right)=(value(row,&name),value(b[seed],&name));
            baseline_missing+=usize::from(left.is_none());
            variant_missing+=usize::from(right.is_none());
            if let (Some(left),Some(right))=(left,right) {
                av.push(left);bv.push(right);
                differences.push(right.checked_sub(left).ok_or("paired difference overflows")?);
            }
        }
        let pairs=differences.len();
        let measured=if let Some(&first)=differences.first() {
            let interval=if differences.iter().all(|&d|d==first) {(first,first)} else {
                let key=u64::from_le_bytes(blake3::hash(name.as_bytes()).as_bytes()[..8].try_into()?);
                bootstrap(&differences,key)
            };
            let baseline=statistics::median(&av).expect("nonempty pairs");
            let variant=statistics::median(&bv).expect("nonempty pairs");
            let difference=statistics::median(&differences).expect("nonempty pairs");
            Some(MeasuredEffect {baseline,variant,difference,interval,sensitivity:sensitivity(&name,baseline,difference,interval,pairs)})
        } else {None};
        let exceeds_noise=measured.as_ref().map(|m|m.interval)
            .filter(|&interval|inconclusive(pairs,interval).is_none()).map(|(lo,hi)|lo>0||hi<0);
        effects.push(Effect {metric:name,requested_pairs:a.len(),pairs,baseline_missing,variant_missing,exceeds_noise,measured});
    }
    effects.sort_by_key(|effect|(!rate(&effect.metric),!outcome(&effect.metric),effect.metric.clone()));Ok(effects)
}
pub(super) fn print_effects(label:&str,effects:&[Effect],compact:bool) {
    println!("{label}");
    println!("metric | A median | B median | paired median difference | 95% bootstrap interval | exceeds noise | pairs/requested | missing A/B | tenth-change pilot estimate");
    let mut group=None;
    for effect in effects {
        let moved=effect.measured.as_ref().is_some_and(|m|m.difference!=0||m.interval!=(0,0));
        if compact&&!moved&&!rate(&effect.metric)&&!outcome(&effect.metric) {continue;}
        let next=if rate(&effect.metric) {"Funnel rates"} else if outcome(&effect.metric) {"Final outcomes"} else {"Other measured changes and counts"};
        if group!=Some(next) {println!("{next}");group=Some(next);}
        let coverage=format!("{}/{} | {}/{}",effect.pairs,effect.requested_pairs,effect.baseline_missing,effect.variant_missing);
        let Some(m)=&effect.measured else {
            println!("{} | n/a | n/a | n/a | n/a | inconclusive | {coverage} | no common observations",effect.metric);
            continue;
        };
        let estimate=m.sensitivity.estimated_pairs.map_or_else(||m.sensitivity.status.clone(),|pairs|format!("about {pairs} pairs for {} units, planning estimate",m.sensitivity.target_change.expect("an estimate has a target")));
        let verdict=match effect.exceeds_noise {None=>"inconclusive",Some(true)=>"true",Some(false)=>"false"};
        println!("{} | {} | {} | {} | [{}, {}] | {verdict} | {coverage} | {estimate}",effect.metric,m.baseline,m.variant,m.difference,m.interval.0,m.interval.1);
    }
    if group.is_none() {println!("No measured change in the available metrics.");}
    println!("Rates target 100/1000 (ten percentage points); final outcomes target a relative tenth of a nonzero baseline. Pilot estimates scale empirical bootstrap width and do not establish power or guarantee that three seeds can detect that change.");
}

#[derive(Serialize)]
#[serde(tag="status",rename_all="kebab-case")]
enum TrialStatus {Measured,Invalid {reason:String},Unsupported {reason:String}}
#[derive(Serialize)]
struct Trial {name:String,value:Option<i64>,disabled:Vec<Subsystem>,content_fingerprint:Option<String>,#[serde(flatten)] status:TrialStatus,effects:Vec<Effect>}
#[derive(Serialize)]
struct Report {format:u32,command:String,code:String,baseline_fingerprint:String,battle_fingerprint:String,seeds:Vec<u64>,day_cap:u32,players:u32,parameter:Option<String>,trials:Vec<Trial>,notes:String}
fn prepare(options:&RunOptions)->Result<PathBuf> {
    let root=options.output.clone().ok_or("experiments require --output to preserve their runs and compiled variants")?;
    if root.exists() {return Err(format!("experiment output already exists: {}",root.display()).into());}
    if let Some(parent)=root.parent().filter(|parent|!parent.as_os_str().is_empty()) {fs::create_dir_all(parent)?;}fs::create_dir(&root)?;Ok(root)
}
#[cfg(feature="authoring")]
fn measured(seeds:&[u64],options:&RunOptions,content:&Arc<Content>,battle:&BattleRules,root:&Path,development_variant:Option<a2_release::DevelopmentVariant>)->Result<Vec<BatchRow>> {
    content.validate_runtime_cache()?;content.validate_runtime()?;a2_cardinal::battle::check_bridge(content,&battle.pack)?;
    let mut options=options.clone();options.output=Some(root.to_owned());options.development_variant=development_variant;
    let story=compile_story(&options,content)?;
    let rows=batch_kernel(seeds,&options,content,battle,&story)?;write_batch_metrics(root,&rows)?;
    for row in &rows {if let Some(error)=&row.invariant_error {return Err(format!("experiment {} seed {} violates an invariant: {error}",root.display(),row.seed).into());}}
    Ok(rows)
}
fn report(command:&str,options:&RunOptions,content:&Content,battle:&BattleRules,seeds:Vec<u64>,parameter:Option<String>)->Result<Report> {
    Ok(Report {format:1,command:command.into(),code:storage::code_identity()?,baseline_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&battle.pack.fingerprint()),seeds,day_cap:options.day_cap,players:u32::from(content.population.count),parameter,trials:Vec::new(),notes:"Per-variant metrics and saved runs are preserved. Comparisons pair identical seeds and use deterministic median bootstrap intervals. Unsupported/invalid scalar points are explicit; setup/IO and invariant failures stop the command. Missing rates remain undefined. Seed sensitivity is a pilot estimate from observed bootstrap width, not a power guarantee. Only the variants listed here were measured.".into()})
}
fn checkpoint(root:&Path,report:&Report)->Result<()> {fs::write(root.join("experiment.json"),serde_json::to_vec_pretty(report)?).map_err(Into::into)}
#[cfg(feature="authoring")]
fn baseline_world_overlays(root:&Path,seed:u64)->Result<Vec<a2_release::SourceGroup>> {
    Ok(a2_release::inspect(&root.join("whole").join(format!("s{seed}")).join("release"))?.build_inputs().overlays.clone())
}
#[cfg(feature="authoring")]
pub(super) fn ablate(seed_text:&str,options:&RunOptions,only:Option<&str>)->Result<()> {
    let selected=selection(only)?;let seeds=experiment_seeds(seed_text)?;
    let content=compile(options)?;let battle=compile_battle(options,&content)?;let root=prepare(options)?;
    let mut report=report("ablate",options,&content,&battle,seeds.clone(),None)?;
    let baseline=measured(&seeds,options,&content,&battle,&root.join("whole"),None)?;checkpoint(&root,&report)?;
    let baseline_overlays=baseline_world_overlays(&root,seeds[0])?;
    let variants:Vec<Vec<Subsystem>>=if selected.is_empty() {vec![Vec::new()]} else {selected.into_iter().map(|system|vec![system]).collect()};
    for disabled in variants {
        let name=disabled.first().map_or("none",|system|system.name()).to_owned();let changed=without(&content,&disabled)?;
        let rows=measured(&seeds,options,&changed,&battle,&root.join(&name),Some(a2_release::DevelopmentVariant {baseline_world_overlays:baseline_overlays.clone(),format:a2_release::DEVELOPMENT_VARIANT_FORMAT,numeric_override:None,disabled_subsystems:disabled.clone()}))?;let effects=paired(&baseline,&rows,false)?;
        print_effects(&format!("Ablation: {name}"),&effects,true);
        report.trials.push(Trial {name,value:None,disabled,content_fingerprint:Some(a2_sim::world::hex(&changed.fingerprint())),status:TrialStatus::Measured,effects});checkpoint(&root,&report)?;
    }
    println!("experiment: {}",root.join("experiment.json").display());Ok(())
}
#[cfg(feature="authoring")]
pub(super) fn sweep(seed_text:&str,options:&RunOptions,sweep:&Sweep)->Result<()> {
    let parameter=tuning_catalogue::resolve_parameter(&options.content,&sweep.parameter)?;
    if options.players.is_some()&&parameter.category=="population"&&parameter.selector.ends_with(".count.arg[0]") {return Err("sweeping population count conflicts with the --players override".into());}
    let seeds=experiment_seeds(seed_text)?;let content=compile(options)?;let battle=compile_battle(options,&content)?;let root=prepare(options)?;
    let mut report=report("sweep",options,&content,&battle,seeds.clone(),Some(parameter.selector.clone()))?;
    fs::write(root.join("parameter.json"),serde_json::to_vec_pretty(&parameter)?)?;
    let baseline=measured(&seeds,options,&content,&battle,&root.join("whole"),None)?;checkpoint(&root,&report)?;
    let baseline_overlays=baseline_world_overlays(&root,seeds[0])?;
    for (index,&point) in sweep.values.iter().enumerate() {
        let name=format!("point-{index:04}");let scratch=root.join("variants").join(&name);
        let compiled=tuning_catalogue::compile_variant_with_overlays(&options.content,&scratch,&parameter.selector,point,&options.overlay);
        let (fingerprint,status,effects)=match compiled {
            Ok(mut changed)=>{
                apply_run_overrides(&mut changed,options)?;let changed=Arc::new(changed);
                let rows=measured(&seeds,options,&changed,&battle,&root.join(&name),Some(a2_release::DevelopmentVariant {baseline_world_overlays:baseline_overlays.clone(),format:a2_release::DEVELOPMENT_VARIANT_FORMAT,numeric_override:Some(a2_release::NumericOverride {canonical_selector:parameter.selector.clone(),value_decimal:point.to_string()}),disabled_subsystems:Vec::new()}))?;let effects=paired(&baseline,&rows,false)?;
                print_effects(&format!("Sweep: {}={point}",parameter.selector),&effects,true);
                (Some(a2_sim::world::hex(&changed.fingerprint())),TrialStatus::Measured,effects)
            },
            Err(ParameterError::Invalid {reason,..})=>{println!("Sweep: {}={point} invalid: {reason}",parameter.selector);(None,TrialStatus::Invalid {reason},Vec::new())},
            Err(ParameterError::Unsupported {reason,..})=>{println!("Sweep: {}={point} unsupported: {reason}",parameter.selector);(None,TrialStatus::Unsupported {reason},Vec::new())},
            Err(ParameterError::Setup(error))=>return Err(error),
        };
        report.trials.push(Trial {name,value:Some(point),disabled:Vec::new(),content_fingerprint:fingerprint,status,effects});checkpoint(&root,&report)?;
    }
    println!("experiment: {}",root.join("experiment.json").display());Ok(())
}

#[cfg(all(test,feature="authoring"))]
mod tests {
    use super::*;
    fn row(seed:u64,values:&[(&str,i64)],unavailable:&[&str])->BatchRow {
        let mut metrics=Metrics {values:values.iter().map(|(key,value)|((*key).into(),*value)).collect(),unavailable:unavailable.iter().map(|key|(*key).into()).collect()};
        if metrics.values.contains_key("instrumentation.state_bytes") {metrics.values.insert("funnel.schema_version".into(),i64::from(SCHEMA_VERSION));}
        if metrics.values.contains_key("instrumentation.state_bytes") {for stage in Stage::ALL {metrics.values.entry(format!("funnel.{}.attempts",stage.name())).or_insert(0);metrics.values.entry(format!("funnel.{}.passed",stage.name())).or_insert(0);}}
        BatchRow {seed,metrics,patterns:Vec::new(),elapsed_micros:0,final_hash:String::new(),invariant_error:None,peak_state_bytes:0}
    }
    fn packs()->&'static (Arc<Content>,BattleRules) {
        static PACKS:std::sync::OnceLock<(Arc<Content>,BattleRules)>=std::sync::OnceLock::new();
        PACKS.get_or_init(||{let options=options();let content=compile(&options).unwrap();let battle=compile_battle(&options,&content).unwrap();(content,battle)})
    }
    fn options()->RunOptions {
        let content=Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        RunOptions {content:content.clone(),battle_content:content.clone(),battle_text:content,players:Some(3),day_cap:1,..Default::default()}
    }
    #[test]
    fn sweep_ranges_are_signed_directional_bounded_and_never_default_bad_steps() {
        assert_eq!(Sweep::parse("raid-min-size=1..5:2").unwrap(),Sweep {parameter:"raid-min-size".into(),values:vec![1,3,5]});
        assert_eq!(Sweep::parse("value=2..-2").unwrap().values,vec![2,1,0,-1,-2]);
        assert_eq!(Sweep::parse("value=-3..2:2").unwrap().values,vec![-3,-1,1]);
        assert_eq!(Sweep::parse("value=4..4:-1").unwrap().values,vec![4]);
        for invalid in ["value=1..3:0","value=1..3:-1","value=3..1:1","value=0..10001","=1..2","value=1..","value=1","value=1..2:bad"] {assert!(Sweep::parse(invalid).is_err(),"{invalid}");}
    }
    #[test]
    fn sweep_endpoint_overshoot_preserves_the_entire_signed_domain() {
        for endpoint in [i64::MIN,i64::MAX] {
            assert_eq!(Sweep::parse(&format!("value={endpoint}..{endpoint}")).unwrap().values,vec![endpoint]);
        }
        assert_eq!(Sweep::parse(&format!("value={}..{}:2",i64::MAX-1,i64::MAX)).unwrap().values,vec![i64::MAX-1]);
        assert_eq!(Sweep::parse(&format!("value={}..{}:-2",i64::MIN+1,i64::MIN)).unwrap().values,vec![i64::MIN+1]);
        assert_eq!(Sweep::parse(&format!("value={}..{}:{}",i64::MIN,i64::MAX,i64::MAX)).unwrap().values,vec![i64::MIN,-1,i64::MAX-1]);
        assert_eq!(Sweep::parse(&format!("value={}..{}:{}",i64::MAX,i64::MIN,i64::MIN)).unwrap().values,vec![i64::MAX,-1]);
        assert_eq!(Sweep::parse("value=0..10000").unwrap().values.len(),10_001);
        assert!(Sweep::parse("value=0..10001").is_err());
    }
    #[test]
    fn experiment_commands_keep_run_options_and_reject_unrelated_flags() {
        let Parsed::Command(Cmd::Ablate {seeds,options,only})=parse(["ablate","--seeds","1,2,42","--only","eating,medicine","--day-cap","200","-o","off"].map(OsString::from)).unwrap() else {panic!("not ablate");};
        assert_eq!((seeds.as_str(),options.day_cap,options.output,only.as_deref()),("1,2,42",200,Some(PathBuf::from("off")),Some("eating,medicine")));
        let Parsed::Command(Cmd::Sweep {seeds,range,..})=parse(["sweep","wallet=300..302:2"].map(OsString::from)).unwrap() else {panic!("not sweep");};
        assert_eq!(seeds,"1..3");assert_eq!(range.values,vec![300,302]);
        assert!(parse(["sweep","wallet=1..2","--only","eating"].map(OsString::from)).is_err());
        assert_eq!(selection(Some("none")).unwrap(),Vec::new());
        for invalid in ["none,eating","eating,eating","unknown",""] {assert!(selection(Some(invalid)).is_err());}
    }
    #[test]
    fn pilot_sensitivity_uses_measured_width_and_reports_unmeasured_noise() {
        let measured=sensitivity("funnel.boss0.formed_per_called_permille",500,0,(-200,200),3);
        assert_eq!((measured.target_change,measured.estimated_pairs),(Some(100),Some(12)));
        assert_eq!(sensitivity("deaths",10,0,(-2,2),3).estimated_pairs,Some(12));
        for result in [sensitivity("deaths",10,0,(0,0),3),sensitivity("deaths",10,0,(-2,2),2),sensitivity("deaths",0,0,(-2,2),3)] {assert!(result.estimated_pairs.is_none());}
    }
    #[test]
    fn sparse_supported_counts_are_zero_but_rates_and_legacy_unavailability_are_not() {
        let measured=row(1,&[("funnel.boss_count",2),("instrumentation.state_bytes",48)],&["funnel.boss0.boss-win.rate_permille"]);
        for name in ["funnel.boss0.boss-win.passed","funnel.boss1.boss-arrival.refused.late","funnel.boss-signup.refused.under-level"] {assert_eq!(value(&measured,name),Some(0),"{name}");}
        for name in ["funnel.boss2.boss-win.passed","funnel.boss0.not-a-stage.passed","funnel.boss0.boss-win.refused.not-a-reason","funnel.boss0.boss-win.rate_permille","clear_day"] {assert_eq!(value(&measured,name),None,"{name}");}
        assert_eq!(value(&row(1,&[],&[]),"funnel.boss0.boss-win.passed"),None);
        let mut old_schema=measured.clone();old_schema.metrics.values.remove("funnel.schema_version");assert_eq!(value(&old_schema,"funnel.boss0.boss-win.passed"),None);
        old_schema.metrics.values.insert("funnel.schema_version".into(),2);assert_eq!(value(&old_schema,"funnel.boss0.boss-win.passed"),None);
        let mut old_stage=measured.clone();old_stage.metrics.values.remove("funnel.boss-arrival.attempts");assert_eq!(value(&old_stage,"funnel.boss1.boss-arrival.refused.late"),None);
        let unavailable=row(1,&[("funnel.boss_count",2),("instrumentation.state_bytes",48)],&["funnel.boss0.boss-win.passed"]);
        assert_eq!(value(&unavailable,"funnel.boss0.boss-win.passed"),None);
    }
    #[test]
    fn paired_effects_preserve_seed_identity_and_include_new_refusals_from_zero() {
        let baseline:Vec<_>=[1,2,3].into_iter().map(|seed|row(seed,&[("funnel.boss_count",1),("instrumentation.state_bytes",48)],&["clear_day"])).collect();
        let variant:Vec<_>=[3,1,2].into_iter().map(|seed|row(seed,&[("funnel.boss_count",1),("instrumentation.state_bytes",48),("funnel.boss0.boss-arrival.refused.late",5)],&[])).collect();
        let effects=paired(&baseline,&variant,false).unwrap();let late=effects.iter().find(|effect|effect.metric.ends_with("refused.late")).unwrap();
        let m=late.measured.as_ref().unwrap();
        assert_eq!((late.pairs,m.baseline,m.variant,m.difference,m.interval,late.exceeds_noise),(3,0,5,5,(5,5),None));
        let clear=effects.iter().find(|effect|effect.metric=="clear_day").unwrap();
        assert_eq!((clear.pairs,clear.baseline_missing,clear.variant_missing,clear.exceeds_noise),(0,3,3,None));
        assert!(clear.measured.is_none());
        assert!(paired(&baseline,&variant[..2],false).is_err());
        let duplicate=vec![variant[0].clone(),variant[0].clone()];assert!(paired(&duplicate,&duplicate,false).is_err());
    }
    #[test]
    fn paired_clear_coverage_distinguishes_missing_from_zero_and_noise() {
        let baseline=[row(1,&[("clear_day",10)],&[]),row(2,&[("clear_day",11)],&[]),row(3,&[],&["clear_day"])];
        let variant=[row(1,&[("clear_day",0)],&[]),row(2,&[],&["clear_day"]),row(3,&[("clear_day",9)],&[])];
        let effects=paired(&baseline,&variant,false).unwrap();
        let clear=effects.iter().find(|e|e.metric=="clear_day").unwrap();
        assert_eq!((clear.requested_pairs,clear.pairs,clear.baseline_missing,clear.variant_missing),(3,1,1,1));
        let json=serde_json::to_value(clear).unwrap();
        assert_eq!(json["difference"],-10);
        assert_eq!(json["exceeds_noise"],serde_json::Value::Null);
        let observed=|days:[i64;3]|days.into_iter().enumerate().map(|(i,d)|row(i as u64,&[("clear_day",d)],&[])).collect::<Vec<_>>();
        for (days,verdict) in [([1,2,3],true),([9,10,11],false)] {
            let effects=paired(&observed([10;3]),&observed(days),false).unwrap();
            assert_eq!(effects.iter().find(|e|e.metric=="clear_day").unwrap().exceeds_noise,Some(verdict));
        }
    }
    #[test]
    fn an_empty_ablation_preserves_the_pack_and_the_batchs_semantic_results() {
        let (content,battle)=packs();let unchanged=without(content,&[]).unwrap();assert_eq!(unchanged.to_bytes(),content.to_bytes());
        let options=options();let story=compile_story(&options,content).unwrap();
        let whole=batch_kernel(&[1,2,3],&options,content,battle,&story).unwrap();let neutral=batch_kernel(&[1,2,3],&options,&unchanged,battle,&story).unwrap();
        assert!(whole.iter().chain(&neutral).all(|row|row.invariant_error.is_none()));
        assert_eq!(whole.iter().map(|row|(&row.final_hash,&row.patterns,&row.invariant_error)).collect::<Vec<_>>(),neutral.iter().map(|row|(&row.final_hash,&row.patterns,&row.invariant_error)).collect::<Vec<_>>());
        assert!(paired(&whole,&neutral,false).unwrap().iter().all(|effect|effect.measured.as_ref().is_none_or(|m|m.difference==0&&m.interval==(0,0))));
    }
    #[test]
    fn a_requested_no_op_has_distinct_provenance_without_changing_any_pack() {
        let (content,battle)=packs();let options=options();let story=compile_story(&options,content).unwrap();
        let baseline=release_for_content(&options,content,battle,&story).unwrap();
        let mut variant_options=options.clone();
        variant_options.development_variant=Some(a2_release::DevelopmentVariant {format:a2_release::DEVELOPMENT_VARIANT_FORMAT,numeric_override:None,disabled_subsystems:Vec::new(),baseline_world_overlays:baseline.build_inputs().overlays.clone()});
        let variant=release_for_content(&variant_options,content,battle,&story).unwrap();
        assert_ne!(baseline.id(),variant.id());
        for role in [a2_release::PayloadRole::World,a2_release::PayloadRole::Battle,a2_release::PayloadRole::Narration,a2_release::PayloadRole::Story,a2_release::PayloadRole::Codex,a2_release::PayloadRole::Telling] {
            assert_eq!(baseline.payload_bytes(role),variant.payload_bytes(role));
        }
        let root=std::env::temp_dir().join(format!("a2-no-op-release-{}",std::process::id()));
        if root.exists() {fs::remove_dir_all(&root).unwrap();}variant.write_to(&root).unwrap();
        let loaded=a2_release::load(&root,&a2_release::EngineDescriptor::current()).unwrap();
        assert_eq!(loaded.build_inputs().development_variant,variant_options.development_variant);
        assert_eq!(loaded.id(),variant.id());fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn every_named_ablation_runs_with_invariants_and_preserves_battle_mirrors() {
        let (content,battle)=packs();
        for system in Subsystem::ALL {
            let off=without(content,&[system]).unwrap();assert_ne!(off.fingerprint(),content.fingerprint());a2_cardinal::battle::check_bridge(&off,&battle.pack).unwrap();let story=compile_story(&options(),&off).unwrap();story.check_world(&off.fingerprint()).unwrap();
            let mut world=World::new_shared(off,Arc::clone(&battle.pack),1);world.run_until(SimTime(1440));world.validate_invariants().unwrap();
            recognise(&story,&world).unwrap();
            match system {Subsystem::Gossip=>assert_eq!(world.content.tuning.gossip_facts,0),Subsystem::Eating=>assert!(world.content.fare.is_none()),Subsystem::Leisure=>assert!(world.observe(a2_base::ids::PlayerId(0)).here.life.leisure.pastimes.is_empty()),Subsystem::Medicine=>assert!(!world.content.medicine.on()),Subsystem::Shelf=>assert!(world.content.remedies.is_empty()),Subsystem::Styles=>assert!(world.content.styles.is_empty()),Subsystem::Cast=>assert!(world.players.iter().all(|player|!world.content.cast.iter().any(|member|member.handle==player.name)))}
        }
    }
    #[test]
    fn scalar_sweep_changes_saved_birth_money_records_invalid_points_and_preserves_sources() {
        let root=std::env::temp_dir().join(format!("a2-experiment-wallet-{}",std::process::id()));
        if root.exists() {fs::remove_dir_all(&root).unwrap();}
        let options=RunOptions {output:Some(root.clone()),..options()};
        let source=options.content.join("rules/world/population.kdl");let source_before=fs::read(&source).unwrap();let locks:Vec<_>=["ids.lock","battle.ids.lock","text.ids.lock"].into_iter().map(|name|{let path=options.content.join(name);let bytes=fs::read(&path).unwrap();(path,bytes)}).collect();
        let parameter=tuning_catalogue::parameters(&options.content).unwrap().into_iter().find(|number|number.category=="population"&&number.selector.ends_with(".wallet.arg[0]")).unwrap();
        sweep("1,2,42",&options,&Sweep {parameter:parameter.selector.clone(),values:vec![-1,parameter.value+7]}).unwrap();
        let report:serde_json::Value=serde_json::from_slice(&fs::read(root.join("experiment.json")).unwrap()).unwrap();
        assert_eq!(report["trials"][0]["status"],"invalid");assert!(!root.join("point-0000").exists());assert_eq!(report["trials"][1]["status"],"measured");
        for seed in [1,2,42] {
            let baseline=storage::load(&root.join(format!("whole/s{seed}"))).unwrap();let variant=storage::load(&root.join(format!("point-0001/s{seed}"))).unwrap();
            assert_eq!(variant.world.money_initial,baseline.world.money_initial+21);
            assert_eq!(a2_analysis::economy::economy(&variant.world,&variant.content).began_with,a2_analysis::economy::economy(&baseline.world,&baseline.content).began_with+21);
            assert_ne!(variant.world.hash(),baseline.world.hash());variant.world.validate_invariants().unwrap();
            let whole=a2_release::inspect(&baseline.root.join("release")).unwrap();
            let changed=a2_release::inspect(&variant.root.join("release")).unwrap();
            assert!(whole.build_inputs().development_variant.is_none());
            let recipe=changed.build_inputs().development_variant.as_ref().unwrap();
            assert_eq!(recipe.numeric_override,Some(a2_release::NumericOverride {canonical_selector:parameter.selector.clone(),value_decimal:(parameter.value+7).to_string()}));
            assert!(recipe.disabled_subsystems.is_empty());
            assert_eq!(recipe.baseline_world_overlays,whole.build_inputs().overlays);
            assert_ne!(changed.id(),whole.id());
        }
        assert_eq!(fs::read(source).unwrap(),source_before);for (lock,before) in locks {assert_eq!(fs::read(lock).unwrap(),before);}fs::remove_dir_all(root).unwrap();
    }
}
