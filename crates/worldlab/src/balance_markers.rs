//! Shared verified evidence for population and campaign measurements.
use super::*;
use a2_sim::tuning_trace::TuningEvent;
use serde_json::{Value,json};
use super::marker_catalogue::{CheckpointKind,Spec,SPECS};

pub(super) struct Context<'a> {
    pub saved:&'a SavedRun,
    pub events:Option<&'a [TuningEvent]>,
    pub trace_from_minute:Option<u32>,
    pub passive_gate_records:bool,
    pub progression:&'a Value,
    pub days:&'a [(u32,World)],
}

impl Context<'_> {
    /// Exact checkpoints preserve pending promises before same-minute terminal cleanup.
    /// A completed campaign contributes its final state to later checkpoints.
    /// A stalled or truncated campaign cannot substitute for an unseen day.
    pub(super) fn day(&self,day:u32)->Option<&World> {
        let minute=day.checked_mul(a2_base::time::MINUTES_PER_DAY)?;
        if let Some((_,world))=self.days.iter().find(|(stored,_)|*stored==day) {return Some(world);}
        if self.saved.world.time.0==minute {return Some(&self.saved.world);}
        if self.saved.world.time.0<minute&&matches!(self.saved.world.ended,Some(a2_sim::state::EndReason::FloorCleared {..})) {
            return Some(&self.saved.world);
        }
        None
    }
}

/// Old saved runs may omit daily checkpoints. A present checkpoint must verify.
pub(super) fn load_days(saved:&SavedRun)->Result<Vec<(u32,World)>> {
    let mut days=Vec::new();
    let horizon=(saved.world.time.0/a2_base::time::MINUTES_PER_DAY).min(30);
    for day in 0..=horizon {
        let path=saved.root.join(format!("snapshots/d{day:03}.bin"));
        match fs::metadata(&path) {
            Ok(_)=>days.push((day,storage::saved_day(saved,day)?)),
            Err(error) if error.kind()==std::io::ErrorKind::NotFound=>{},
            Err(error)=>return Err(format!("cannot inspect checkpoint {}: {error}",path.display()).into()),
        }
    }
    Ok(days)
}

pub(super) fn observe(context:&Context<'_>)->Result<Value> {
    let mut rows=stage_health::observe(context)?;
    rows.extend(marker_life::observe(context)?);
    rows.extend(marker_economy::observe(context)?);
    rows.extend(marker_combat::observe(context)?);
    rows.extend(marker_knowledge::observe(context)?);
    rows.extend(marker_mind::observe(context)?);
    rows.extend(marker_campaigns::observe(context)?);
    rows.extend(marker_tavern::observe(context)?);
    rows.extend(marker_tables::observe(context)?);
    for row in &mut rows {
        let day=row["day"].as_u64().and_then(|day|u32::try_from(day).ok());
        let world=if let Some(day)=day {context.day(day)} else {
            row["floor"].as_u64().and_then(|floor|context.saved.floors.iter().find(|saved|u64::from(saved.floor)==floor)).map(|floor|&*floor.world)
        };
        row["observed_minute"]=json!(world.map(|world|world.time.0));
        row["early_completed"]=json!(day.zip(world).is_some_and(|(day,world)|world.time.0<day*a2_base::time::MINUTES_PER_DAY));
    }
    normalize(rows)
}

fn checkpoint(spec:&Spec,index:usize)->u32 {
    match spec.kind {CheckpointKind::Day=>[7,14,30][index],CheckpointKind::Floor=>index as u32+1}
}
fn key(spec:&Spec)->&'static str {match spec.kind {CheckpointKind::Day=>"day",CheckpointKind::Floor=>"floor"}}
fn integer_or_null(row:&Value,field:&str)->Result<Option<i64>> {
    let value=row.get(field).ok_or_else(||format!("marker reading lacks {field}"))?;
    if value.is_null() {return Ok(None);}
    value.as_i64().map(Some).ok_or_else(||format!("marker {field} must be an integer or null").into())
}

// Reader rows must match the registry exactly. A malformed reading is a failed
// observation, never an excuse to report an unavailable or favorable value.
fn identity(row:&Value)->Result<(usize,usize)> {
    let section=row["section"].as_str().ok_or("marker reading lacks section")?;
    let marker=row["marker"].as_str().ok_or("marker reading lacks marker")?;
    let spec_index=SPECS.iter().position(|spec|spec.section==section&&spec.marker==marker).ok_or_else(||format!("unknown balance marker {section}: {marker}"))?;
    let spec=&SPECS[spec_index];
    let held=row[key(spec)].as_u64().ok_or_else(||format!("{section}: {marker} requires its {} checkpoint",key(spec)))?;
    let other=match spec.kind {CheckpointKind::Day=>"floor",CheckpointKind::Floor=>"day"};
    if !row[other].is_null() {return Err(format!("{section}: {marker} has two checkpoint kinds").into());}
    let index=(0..3).find(|index|u64::from(checkpoint(spec,*index))==held).ok_or_else(||format!("{section}: {marker} has unknown checkpoint {held}"))?;
    let numerator=integer_or_null(row,"numerator")?;
    let denominator=integer_or_null(row,"denominator")?;
    let value=integer_or_null(row,"value_milli")?;
    if denominator.is_some_and(|denominator|denominator<0) {return Err("marker denominator cannot be negative".into());}
    match row["status"].as_str() {
        Some("observed") if numerator.is_some()&&denominator.is_some_and(|denominator|denominator>0)&&value.is_some()&&row["reason"].is_null()=>{},
        Some("unobserved") if value.is_none()&&row["reason"].as_str().is_some_and(|reason|!reason.is_empty())=>{},
        _=>return Err(format!("{section}: {marker} has malformed status, evidence or absence reason").into()),
    }
    Ok((spec_index,index))
}

#[derive(Clone,Copy)]
struct Band {lower:Option<i64>,upper:Option<i64>}

fn decimal_milli(value:&str)->Option<i64> {
    let (whole,fraction)=value.split_once('.').unwrap_or((value,""));
    if fraction.len()>3||!fraction.bytes().all(|byte|byte.is_ascii_digit()) {return None;}
    let whole=whole.parse::<i64>().ok()?.checked_mul(1000)?;
    let fraction=if fraction.is_empty() {0} else {fraction.parse::<i64>().ok()?.checked_mul(10i64.pow(3-fraction.len() as u32))?};
    whole.checked_add(fraction)
}

// The registry uses percentages for shares and whole units for counts and days.
// Unsupported watch prose is retained verbatim without inventing a comparison.
fn band(text:&str)->Option<Band> {
    let lower=|value|Some(Band {lower:Some(value),upper:None});
    let upper=|value|Some(Band {lower:None,upper:Some(value)});
    if text=="none" {return upper(0);}
    if text=="at most a tenth" {return upper(100);}
    if text=="at least twice" {return lower(2000);}
    if let Some(value)=text.strip_prefix("by day ") {return upper(decimal_milli(value)?);}
    if let Some(value)=text.strip_prefix("within ").and_then(|value|value.strip_suffix(" days").or_else(||value.strip_suffix(" days of it"))) {return upper(decimal_milli(value)?);}
    let quantity=|value:&str|->Option<i64> {
        if let Some(value)=value.strip_suffix('%') {return Some(a2_base::fixed::mul_div(decimal_milli(value)?,1,100));}
        decimal_milli(value.strip_suffix(" people").unwrap_or(value))
    };
    if let Some(value)=text.strip_prefix("at least ") {return lower(quantity(value)?);}
    if let Some(value)=text.strip_prefix("at most ") {return upper(quantity(value)?);}
    if let Some((lo,hi))=text.split_once('–') {
        let percent=hi.ends_with('%');
        let lo=if percent {quantity(&format!("{lo}%"))?} else {quantity(lo)?};
        let hi=quantity(hi)?;
        return (lo<=hi).then_some(Band {lower:Some(lo),upper:Some(hi)});
    }
    None
}

fn review(spec:&Spec,index:usize,row:&Value)->Result<Value> {
    let text=spec.bands[index];
    if text=="n/a" {return Ok(json!({"status":"not-required","reason":"this checkpoint has no required band"}));}
    let Some(band)=band(text) else {
        if spec.gate {return Err(format!("gate marker has unsupported band: {}: {text}",spec.marker).into());}
        return Ok(json!({"status":"unsupported","reason":"watch band needs a metric-specific comparison"}));
    };
    if row["status"]!="observed" {return Ok(json!({"status":"unobserved","reason":row["reason"]}));}
    let value=row["value_milli"].as_i64().ok_or("observed marker lacks its integer value")?;
    let (mut low,mut high)=(value,value);
    let mut minute_bounds=None;
    if !row["details"]["minute_bounds"].is_null() {
        let bounds=row["details"]["minute_bounds"].as_array().ok_or("marker minute bounds must be an array")?;
        if bounds.len()!=2 {return Err("marker minute bounds must contain two integers".into());}
        let from=i64::from(u32::try_from(bounds[0].as_u64().ok_or("marker minute lower bound is not a simulation minute")?)?);
        let to=i64::from(u32::try_from(bounds[1].as_u64().ok_or("marker minute upper bound is not a simulation minute")?)?);
        if to<from {return Err("marker minute bounds run backward".into());}
        minute_bounds=Some((from,to));
        low=a2_base::fixed::mul_div(from,1000,i64::from(a2_base::time::MINUTES_PER_DAY));
        high=a2_base::fixed::mul_div(to,1000,i64::from(a2_base::time::MINUTES_PER_DAY));
    }
    if spec.marker=="Spread of a material's price between towns" {
        low=row["details"]["value_milli_min"].as_i64().ok_or("material spread lacks its lower value")?;
        high=row["details"]["value_milli_max"].as_i64().ok_or("material spread lacks its upper value")?;
        if high<low {return Err("material spread values run backward".into());}
        let met=band.lower.is_none_or(|bound|low>=bound)&&band.upper.is_none_or(|bound|high<=bound);
        return Ok(json!({"status":if met {"met"} else {"miss"},"lower_milli":band.lower,"upper_milli":band.upper,"observed_bounds_milli":[low,high],"comparison":"every material must satisfy both bounds"}));
    }
    // Simulation minutes are u32; the registry's literal day bands scaled by
    // minutes per day fit i64, preserving deadlines before display rounding.
    let (compare_low,compare_high,scale)=minute_bounds.map_or((low,high,1i64),|(from,to)|(from*1000,to*1000,i64::from(a2_base::time::MINUTES_PER_DAY)));
    let met=band.lower.is_none_or(|bound|compare_low>=bound.checked_mul(scale).expect("registry band fits simulation-minute comparison"))&&band.upper.is_none_or(|bound|compare_high<=bound.checked_mul(scale).expect("registry band fits simulation-minute comparison"));
    let miss=band.lower.is_some_and(|bound|compare_high<bound.checked_mul(scale).expect("registry band fits simulation-minute comparison"))||band.upper.is_some_and(|bound|compare_low>bound.checked_mul(scale).expect("registry band fits simulation-minute comparison"));
    Ok(json!({"status":if met {"met"} else if miss {"miss"} else {"uncertain"},"lower_milli":band.lower,"upper_milli":band.upper,
        "observed_bounds_milli":[low,high],"reason":if !met&&!miss {Some("sampled timestamp bounds straddle the band; no definitive pass or miss")} else {None}}))
}

fn normalize(rows:Vec<Value>)->Result<Value> {
    let mut readings=BTreeMap::new();
    for row in rows {
        let identity=identity(&row)?;
        if readings.insert(identity,row).is_some() {return Err(format!("duplicate balance marker reading: {} checkpoint {}",SPECS[identity.0].marker,checkpoint(&SPECS[identity.0],identity.1)).into());}
    }
    let mut rows=Vec::new();let mut implemented=0;let mut gate_observed=0;let mut gate_required=0;
    for (spec_index,spec) in SPECS.iter().enumerate() {
        if spec.gate&&(0..3).all(|index|readings.contains_key(&(spec_index,index))) {implemented+=1;}
        for index in 0..3 {
            let mut row=readings.remove(&(spec_index,index)).unwrap_or_else(||json!({"section":spec.section,"marker":spec.marker,key(spec):checkpoint(spec,index),
                "status":"unobserved","numerator":null,"denominator":null,"value_milli":null,"reason":"reader implementation pending","implementation":"pending"}));
            if row.get("implementation").is_none() {row["implementation"]=json!("implemented");}
            row["class"]=json!(if spec.gate {"gate"} else {"watch"});row["band"]=json!(spec.bands[index]);
            row["review"]=review(spec,index,&row)?;
            row["caption"]=json!(format!("{} {}; {}",key(spec),checkpoint(spec,index),
                if row["early_completed"]==true {format!("early completed campaign; actual minute {}",row["observed_minute"])}
                else if let Some(minute)=row["observed_minute"].as_u64() {format!("observed minute {minute}")} else {"observation minute unavailable".into()}));
            if spec.gate&&spec.bands[index]!="n/a" {gate_required+=1;if row["status"]=="observed" {gate_observed+=1;}}
            rows.push(row);
        }
    }
    let gates=SPECS.iter().filter(|spec|spec.gate).count();
    Ok(json!({"purpose":"B0 baseline; stage acceptance not evaluated","gate_markers":gates,"implemented_gate_markers":implemented,"gate_reader_coverage_complete":implemented==gates,
        "required_gate_readings":gate_required,"observed_gate_readings":gate_observed,"unobserved_gate_readings":gate_required-gate_observed,"rows":rows}))
}

pub(super) fn unavailable(reason:&str)->Result<Value> {
    let mut report=normalize(Vec::new())?;
    for row in report["rows"].as_array_mut().expect("normalized row array") {
        row["implementation"]=json!("not-evaluated");row["reason"]=json!(reason);
        if row["band"]!="n/a" {row["review"]=json!({"status":"unobserved","reason":reason});}
    }
    Ok(report)
}

pub(super) fn summarize(seeds:&[Value],requested_known:bool)->Result<Value> {
    let mut readings=Vec::new();
    for seed in seeds {
        let mut held=BTreeMap::new();
        if seed["status"]=="completed"&&seed["invariant_error"].is_null() {
            if let Some(rows)=seed["balance"]["rows"].as_array() {
                for row in rows {let identity=identity(row)?;if held.insert(identity,row).is_some() {return Err("duplicate marker in saved seed report".into());}}
            }
        }
        readings.push(held);
    }
    let mut rows=Vec::new();
    for (spec_index,spec) in SPECS.iter().enumerate() {for index in 0..3 {
        let matched:Vec<_>=readings.iter().filter_map(|held|held.get(&(spec_index,index)).copied()).collect();
        let values:Vec<_>=matched.iter().filter_map(|row|row["value_milli"].as_i64()).collect();
        let observed=values.len();let median=statistics::median(&values);
        let count=|status:&str|matched.iter().filter(|row|row["review"]["status"]==status).count();
        let pending=matched.iter().filter(|row|row["implementation"]=="pending").count();
        let seed_readings=seeds.iter().zip(&readings).map(|(seed,held)| {
            if let Some(row)=held.get(&(spec_index,index)) {
                json!({"seed":seed["seed"],"status":row["status"],"numerator":row["numerator"],"denominator":row["denominator"],"value_milli":row["value_milli"],"reason":row["reason"],"implementation":row["implementation"]})
            }else{
                json!({"seed":seed["seed"],"status":"unobserved","numerator":null,"denominator":null,"value_milli":null,"reason":seed.get("error").or_else(||seed.get("invariant_error")).filter(|reason|!reason.is_null()).cloned().unwrap_or_else(||json!("marker reading not evaluated for this run")),"implementation":"not-evaluated"})
            }
        }).collect::<Vec<_>>();
        let mut median_row=json!({"status":if median.is_some() {"observed"} else {"unobserved"},"value_milli":median,"reason":"no observed seed readings"});
        // Medians of sampled lower and upper bounds preserve uncertainty in the
        // batch, rather than promoting the conservative display value to a fact.
        let lower:Vec<_>=matched.iter().filter(|row|row["status"]=="observed").filter_map(|row|row["details"]["minute_bounds"][0].as_i64()).collect();
        let upper:Vec<_>=matched.iter().filter(|row|row["status"]=="observed").filter_map(|row|row["details"]["minute_bounds"][1].as_i64()).collect();
        if lower.len()==observed&&upper.len()==observed&&observed>0&&spec.section=="The way to the boss" {
            let lower=statistics::median(&lower).expect("nonempty lower values");
            let negatives=upper.iter().map(|value|-value).collect::<Vec<_>>();
            let upper=-statistics::median(&negatives).expect("nonempty upper values");
            median_row["details"]=json!({"minute_bounds":[lower,upper]});
        }
        let median_review=if spec.marker=="Spread of a material's price between towns" {
            json!({"status":"unsupported","reason":"per-material comparisons are per seed; a median of scalar maxima cannot establish both bounds"})
        }else{review(spec,index,&median_row)?};
        let row=json!({"section":spec.section,"marker":spec.marker,key(spec):checkpoint(spec,index),"class":if spec.gate {"gate"} else {"watch"},"band":spec.bands[index],
            "median_milli":median,"observed_values_milli":values,"seed_readings":seed_readings,"observed_seeds":observed,"unobserved_seed_artifacts":seeds.len()-observed,
            "requested_seeds":if requested_known {Some(seeds.len())} else {None},"unobserved_requested_seeds":if requested_known {Some(seeds.len()-observed)} else {None},
            "implementation_pending_seed_artifacts":pending,"met_seeds":count("met"),"miss_seeds":count("miss"),"uncertain_seeds":count("uncertain"),
            "unobserved_seeds":matched.iter().filter(|row|row["status"]=="unobserved").count()+seeds.len()-matched.len(),
            "non_met_requested_seeds":if requested_known&&spec.bands[index]!="n/a" {Some(seeds.len()-count("met"))} else {None},
            "requested_evidence_complete":requested_known&&observed==seeds.len()&&!seeds.is_empty(),"review":median_review});
        rows.push(row);
    }}
    let complete=!seeds.is_empty()&&seeds.iter().all(|seed|seed["status"]=="completed"&&seed["invariant_error"].is_null()&&seed["balance"]["gate_reader_coverage_complete"]==true);
    Ok(json!({"purpose":"B0 baseline; stage acceptance not evaluated","requested_seeds":if requested_known {Some(seeds.len())} else {None},
        "gate_markers":SPECS.iter().filter(|spec|spec.gate).count(),"gate_reader_coverage_complete":complete,"requested_run_coverage_complete":requested_known&&complete,
        "median_definition":"integer milli-units; midpoint of middle values rounded toward negative infinity; observed readings only, with all missing requested evidence counted separately",
        "rows":rows}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_daily_checkpoint_precedes_same_minute_terminal_cleanup() {
        let content=Content::empty("checkpoint before terminal cleanup");let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);
        world.time=SimTime(7*a2_base::time::MINUTES_PER_DAY);
        let days=vec![(7,world.clone())];world.finish_stalled();
        assert_eq!(world.time,days[0].1.time);assert!(world.ended.is_some());assert!(days[0].1.ended.is_none());
        let story=a2_story::StoryPack {world_fingerprint:content.fingerprint(),definition:a2_story::ProgramDef::default()};
        let saved=SavedRun {release:crate::test_support::binding(),root:PathBuf::new(),meta:RunMeta {format:storage::RUN_FORMAT,seed:1,content_fingerprint:String::new(),battle_fingerprint:String::new(),code:String::new(),players:0,day_cap:7,end_reason:"Stalled".into(),final_hash:String::new(),elapsed_micros:0,profile:None,floors:Vec::new()},
            battle:(*world.battle).clone(),text:a2_battle_text::NarrationPack::default(),story_program:story.program().unwrap(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,recognised:Default::default(),content,world:world.into(),inputs:Vec::new(),floors:Vec::new(),decisions:Vec::new()};
        let progression=Value::Null;
        let context=Context {saved:&saved,events:None,trace_from_minute:None,passive_gate_records:false,progression:&progression,days:&days};
        let selected=context.day(7).unwrap();
        assert!(selected.ended.is_none(),"day state must precede terminal cleanup at the same minute");
        assert!(std::ptr::eq(selected,&days[0].1));
    }
    fn observed(section:&str,marker:&str,day:u32,value:i64)->Value {
        json!({"section":section,"marker":marker,"day":day,"status":"observed","numerator":value,"denominator":1000,"value_milli":value})
    }
    #[test]
    fn sparse_and_zero_denominator_rows_keep_implementation_and_evidence_distinct() {
        let row=json!({"section":"Who is doing what","marker":"Front","day":7,"status":"unobserved","numerator":0,"denominator":0,"value_milli":null,"reason":"zero denominator"});
        let report=normalize(vec![row]).unwrap();let rows=report["rows"].as_array().unwrap();
        assert_eq!(rows[0]["implementation"],"implemented");assert_eq!(rows[0]["review"]["status"],"unobserved");
        assert_eq!(rows[1]["implementation"],"pending");assert_eq!(rows[1]["reason"],"reader implementation pending");
        assert_eq!(report["gate_reader_coverage_complete"],false);assert_eq!(report["observed_gate_readings"],0);
    }
    #[test]
    fn unknown_duplicate_and_malformed_readings_fail() {
        let row=observed("Who is doing what","Front",7,70);
        assert!(normalize(vec![row.clone(),row.clone()]).is_err());
        let mut changed=row.clone();changed["marker"]=json!("unknown");assert!(normalize(vec![changed]).is_err());
        let mut changed=row.clone();changed["denominator"]=json!(0);assert!(normalize(vec![changed]).is_err());
        let mut changed=row.clone();changed["value_milli"]=json!("70");assert!(normalize(vec![changed]).is_err());
        let mut changed=row;changed["status"]=json!("unobserved");changed["value_milli"]=Value::Null;assert!(normalize(vec![changed]).is_err());
    }
    #[test]
    fn all_gate_bands_have_a_review_and_all_gate_readers_complete_coverage() {
        let mut rows=Vec::new();
        assert_eq!(SPECS.iter().filter(|spec|spec.gate).count(),31);
        for spec in SPECS.iter().filter(|spec|spec.gate) {for index in 0..3 {
            assert!(spec.bands[index]=="n/a"||band(spec.bands[index]).is_some(),"{}: {}",spec.marker,spec.bands[index]);
            rows.push(json!({"section":spec.section,"marker":spec.marker,key(spec):checkpoint(spec,index),"status":"observed","numerator":0,"denominator":1,"value_milli":0}));
        }}
        let report=normalize(rows).unwrap();assert_eq!(report["gate_reader_coverage_complete"],true);assert_eq!(report["implemented_gate_markers"],31);
        let nonrequired=report["rows"].as_array().unwrap().iter().find(|row|row["marker"]=="Survivors of the previous floor's clear who meet this floor's ask within five days of that clear"&&row["floor"]==1).unwrap();
        assert_eq!(nonrequired["review"]["status"],"not-required");
    }
    #[test]
    fn sampled_deadline_bounds_preserve_uncertainty() {
        let spec=SPECS.iter().find(|spec|spec.marker=="First person meets the level ask").unwrap();
        let row=json!({"status":"observed","value_milli":31000,"details":{"minute_bounds":[41760,44640]}});
        assert_eq!(review(spec,0,&row).unwrap()["status"],"uncertain");
        let row=json!({"status":"observed","value_milli":31000,"details":{"minute_bounds":[44640,44640]}});
        assert_eq!(review(spec,0,&row).unwrap()["status"],"miss");
        let row=json!({"status":"observed","value_milli":30000,"details":{"minute_bounds":[43201,43201]}});
        assert_eq!(review(spec,0,&row).unwrap()["status"],"miss","rounding the day display must not make a late minute pass");
        assert!(review(spec,0,&json!({"status":"observed","value_milli":3000,"details":{"minute_bounds":"malformed"}})).is_err());
        let spec=SPECS.iter().find(|spec|spec.marker=="The floor falls").unwrap();
        let fell=|day:u32|json!({"status":"observed","value_milli":day*1000,"details":{"minute_bounds":[day*1440,day*1440]}});
        assert_eq!([3,28,40].map(|day|review(spec,0,&fell(day)).unwrap()["status"].clone()),["miss","met","miss"],"a floor may fall too soon as well as too late");
    }
    #[test]
    fn material_spread_checks_both_bounds_for_every_material() {
        let spec=SPECS.iter().find(|spec|spec.marker=="Spread of a material's price between towns").unwrap();
        let row=json!({"status":"observed","value_milli":300,"details":{"value_milli_min":0,"value_milli_max":300}});
        assert_eq!(review(spec,0,&row).unwrap()["status"],"miss");
        assert!(review(spec,0,&json!({"status":"observed","value_milli":300})).is_err(),"a scalar maximum cannot stand in for both material bounds");
        let mut row=observed("The economy",spec.marker,7,300);row["details"]=json!({"value_milli_min":0,"value_milli_max":300});
        let seed=json!({"seed":1,"status":"completed","invariant_error":null,"balance":normalize(vec![row]).unwrap()});
        let report=summarize(&[seed],true).unwrap();let row=report["rows"].as_array().unwrap().iter().find(|row|row["marker"]==spec.marker&&row["day"]==7).unwrap();
        assert_eq!(row["median_milli"],300);assert_eq!(row["review"]["status"],"unsupported");
    }
    #[test]
    fn missing_requested_runs_are_counted_beside_observed_medians() {
        let balance=normalize(vec![observed("Who is doing what","Front",7,70)]).unwrap();
        let report=summarize(&[json!({"status":"completed","invariant_error":null,"balance":balance}),json!({"status":"execution-failed"}),json!({"status":"missing"})],true).unwrap();
        let row=&report["rows"][0];assert_eq!(row["median_milli"],70);assert_eq!(row["observed_seeds"],1);assert_eq!(row["unobserved_requested_seeds"],2);
        assert_eq!(row["non_met_requested_seeds"],2);assert_eq!(row["requested_evidence_complete"],false);assert_eq!(report["requested_run_coverage_complete"],false);
        assert_eq!(row["seed_readings"][0]["numerator"],70);assert_eq!(row["seed_readings"][0]["denominator"],1000);
        assert_eq!(row["seed_readings"][1]["status"],"unobserved");assert!(row["seed_readings"][1]["value_milli"].is_null());
        assert_eq!(report["purpose"],"B0 baseline; stage acceptance not evaluated");
    }

    #[test]
    fn invalid_runs_have_evidence_gaps_instead_of_unimplemented_readers() {
        let report=unavailable("saved checkpoint is corrupt").unwrap();
        assert_eq!(report["rows"][0]["implementation"],"not-evaluated");
        assert_eq!(report["rows"][0]["reason"],"saved checkpoint is corrupt");
        assert_eq!(report["rows"][0]["review"]["status"],"unobserved");
        assert_eq!(report["gate_reader_coverage_complete"],false);
    }

    #[test]
    fn batch_deadline_bounds_do_not_round_a_late_half_minute_into_a_pass() {
        let seed=|upper| {
            let row=json!({"section":"The way to the boss","marker":"First person meets the level ask","floor":1,"status":"observed",
                "numerator":upper,"denominator":1440,"value_milli":30000,"details":{"minute_bounds":[43200,upper]}});
            json!({"status":"completed","invariant_error":null,"balance":normalize(vec![row]).unwrap()})
        };
        let report=summarize(&[seed(43200),seed(43201)],true).unwrap();
        let row=report["rows"].as_array().unwrap().iter().find(|row|row["marker"]=="First person meets the level ask"&&row["floor"]==1).unwrap();
        assert_eq!(row["review"]["status"],"uncertain");assert_eq!(row["observed_seeds"],2);
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn marker_deadlines_require_simulation_minutes_and_accept_full_time_range() {
        let spec=SPECS.iter().find(|spec|spec.marker=="First person meets the level ask").unwrap();
        for minute in [-1i64,i64::from(u32::MAX)+1,i64::MAX] {
            assert!(review(spec,0,&json!({"status":"observed","value_milli":0,"details":{"minute_bounds":[minute,minute]}})).is_err());
        }
        let row=json!({"status":"observed","value_milli":0,"details":{"minute_bounds":[u32::MAX,u32::MAX]}});
        assert_eq!(review(spec,0,&row).unwrap()["status"],"miss");
    }

}
