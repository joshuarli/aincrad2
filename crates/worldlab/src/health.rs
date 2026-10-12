//! Campaign observations assembled from verified saved worlds and clear snapshots.
use super::*;
use serde_json::{Value,json};
use a2_base::fixed::{mul_div,mul_div_wide};

#[derive(Debug,Serialize)]
pub(super) struct Report {
    pub format:u32,
    pub root:String,
    pub coverage:Value,
    pub floors:Vec<Value>,
    pub balance:Value,
    pub seeds:Vec<Value>,
    pub unavailable:Vec<String>,
}

// Vendor income is a lifetime ledger total; preserve the final report range
// when scaling its rate requires a wider temporary product.
fn ratio(numerator:Option<i64>,denominator:Option<i64>,unit:&str)->Value {
    let value=match (numerator,denominator) {(Some(n),Some(d)) if d>0=>Some(mul_div_wide(n,1000,d)),_=>None};
    json!({"numerator":numerator,"denominator":denominator,"value_milli":value,"unit":unit,
        "unavailable":if value.is_some() {None} else {Some(if denominator==Some(0) {"zero denominator"} else {"missing observation"})}})
}

fn burden(world:&World)->Value {
    json!({"minute":world.time.0,"deaths":world.players.iter().filter(|player|!player.is_alive()).count(),
        "living_injured":world.players.iter().filter(|player|player.is_alive()&&!player.fighting.injuries.is_empty()).count(),
        "living_injury_count":world.players.iter().filter(|player|player.is_alive()).map(|player|player.fighting.injuries.len()).sum::<usize>(),
        "cohort":"initial population; injury counts among living players at this minute"})
}

fn ranks(world:&World)->Value {
    let Some(scale)=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).map(|id|&world.content.scales[id.index()]) else {
        return json!({"available":false,"reason":"saved pack has no skill proficiency scale"});
    };
    let threshold=|name|scale.rungs.iter().find(|rung|rung.rank.as_deref()==Some(name)).map(|rung|rung.at);
    let (Some(ii),Some(v))=(threshold("II"),threshold("V")) else {
        return json!({"available":false,"reason":"saved scale lacks rank II or V"});
    };
    let mut histogram=BTreeMap::<String,usize>::new();
    let mut living_ii=Vec::new();let mut retained_ii=Vec::new();let mut living_v=Vec::new();let mut retained_v=Vec::new();
    let mut practitioners=0i64;
    for player in &world.players {
        let maximum=player.proficiency.values().map(|value|i32::from(value.get())).max().unwrap_or(0);
        let (rank,word)=scale.read(maximum);
        *histogram.entry(rank.unwrap_or(word).to_owned()).or_default()+=1;
        if player.is_alive()&&maximum>0 {practitioners+=1;}
        if maximum>=ii {retained_ii.push(player.id.0);if player.is_alive() {living_ii.push(player.id.0);}}
        if maximum>=v {retained_v.push(player.id.0);if player.is_alive() {living_v.push(player.id.0);}}
    }
    let per_skill:Vec<_>=world.content.skills.iter().map(|skill|{
        let mut living_histogram=BTreeMap::<String,usize>::new();let mut casualties_histogram=BTreeMap::<String,usize>::new();
        let mut living_ii=Vec::new();let mut casualty_ii=Vec::new();let mut living_v=Vec::new();let mut casualty_v=Vec::new();
        for player in &world.players {
            let value=player.proficiency.get(&skill.id).map_or(0,|value|i32::from(value.get()));let (rank,word)=scale.read(value);
            let histogram=if player.is_alive() {&mut living_histogram} else {&mut casualties_histogram};
            *histogram.entry(rank.unwrap_or(word).to_owned()).or_default()+=1;
            let (qualifiers,masters)=if player.is_alive() {(&mut living_ii,&mut living_v)} else {(&mut casualty_ii,&mut casualty_v)};
            if value>=ii {qualifiers.push(player.id.0);}if value>=v {masters.push(player.id.0);}
        }
        json!({"skill":skill.name,"skill_id":skill.id.0,"living_rank_histogram":living_histogram,"casualty_rank_histogram_at_death":casualties_histogram,
            "living_ii_or_above":living_ii,"casualty_ii_or_above_at_death":casualty_ii,"living_v_or_above":living_v,"casualty_v_or_above_at_death":casualty_v})
    }).collect();
    let initial=world.players.len() as i64;let living=world.players.iter().filter(|player|player.is_alive()).count() as i64;
    json!({"available":true,"minute":world.time.0,"observation":"living proficiency at saved snapshot; casualty proficiency retained at death; each player counted once by highest skill",
        "thresholds":{"II":ii,"V":v},"highest_rank_histogram_initial_population":histogram,
        "per_skill":per_skill,
        "living_ii_or_above":living_ii,"retained_ii_or_above_including_casualties":retained_ii,
        "living_v_or_above":living_v,"retained_v_or_above_including_casualties":retained_v,
        "share_initial":ratio(Some(living_ii.len() as i64),Some(initial),"fraction of initial players"),
        "share_survivors":ratio(Some(living_ii.len() as i64),Some(living),"fraction of living players"),
        "share_practitioners":ratio(Some(living_ii.len() as i64),Some(practitioners),"fraction of living players with positive proficiency"),
        "target_initial_share_milli":20,"target_people":mul_div(initial,20,1000),"canonical_target_people":20})
}

fn fishing(measured:&Metrics,minute:u32)->Value {
    let get=|name:&str|measured.values.get(&format!("water.{name}")).copied();
    let mut counts=BTreeMap::new();
    for name in ["people_who_fished","hours","empty_hours","caught","traded","traded_to_cooks","sold_to_vendors","col_from_vendors"] {counts.insert(name,get(name));}
    json!({"window":{"from_minute":0,"to_minute":minute},"cohort":"all initial players, including casualties","counts":counts,
        "catches_per_practitioner_hour":ratio(get("caught"),get("hours"),"fish per practitioner-hour"),
        "empty_hour_share":ratio(get("empty_hours"),get("hours"),"fraction of practitioner-hours"),
        "cook_transfers_per_practitioner_hour":ratio(get("traded_to_cooks"),get("hours"),"fish transferred to cooks per practitioner-hour"),
        "vendor_income_per_practitioner_hour":ratio(get("col_from_vendors"),get("hours"),"gross vendor col per practitioner-hour"),
        "unavailable":["net income and full labor costs","fish-attributed consumption, meal benefits and spoilage"]})
}

fn progression(world:&World)->Value {
    let diagnosis=a2_analysis::stuck::inspect(world);
    let Some(frontier)=diagnosis.frontier else {return json!({"minute":world.time.0,"frontier":null});};
    json!({"minute":world.time.0,"floor":frontier.floor,"boss":world.content.bosses[frontier.boss.index()].name,
        "first_current_shortfall":frontier.first_shortfall().map(|check|check.name()),
        "steps":frontier.steps.iter().map(|step|json!({"check":step.check.name(),"count":step.count,"needed":step.needed})).collect::<Vec<_>>(),
        "current_route_ready":frontier.route_ready,"current_hurt_ready":frontier.hurt_ready,
        "boss_gates":frontier.gates.iter().map(|(stage,counts)|json!({"stage":stage.name(),"evaluations":counts.attempts,"passed":counts.passed,
            "refusals":counts.reasons.iter().map(|(reason,count)|json!({"reason":reason.name(),"count":count})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        "observation":"present-state readiness and retained milestones; refusal tallies are cumulative gate evaluations, not individual or historical causes"})
}

fn observe(saved:&SavedRun)->Result<Value> {
    let world=&saved.world;let measured=metrics::measure(world,&saved.content);
    let evidence=tuning::read(saved)?;
    let events=evidence.as_ref().map(|evidence|evidence.events.as_slice());
    let learning_history=tuning::learning(world,evidence.as_ref())?;
    let progression_history=progression_health::observe(saved,evidence.as_ref().map(|evidence|&evidence.progression),events)?;
    let subsystem_delivery=subsystem_health::report(world,events)?;
    let anomaly_report=anomalies::report(world,events)?;
    let days=balance_markers::load_days(saved)?;
    let meals=meal_share::report(world,events,evidence.as_ref().map(tuning::Evidence::from_minute),&days)?;
    let balance=balance_markers::observe(&balance_markers::Context {saved,events,
        trace_from_minute:evidence.as_ref().map(tuning::Evidence::from_minute),
        passive_gate_records:evidence.as_ref().is_some_and(tuning::Evidence::passive_gate_records),
        progression:&progression_history,days:&days})?;
    let numbers:Vec<_>=saved.content.floors.iter().map(|floor|floor.number).collect();
    let canonical_configuration=saved.meta.players==1000&&numbers==[1,2,3]&&matches!(saved.meta.day_cap,7|14|30|180)&&saved.meta.profile.is_none();
    let mut previous=Some(0u32);
    let floors:Vec<_>=(1..=3).map(|number|{
        let stored=saved.floors.iter().find(|floor|floor.floor==number);
        let interval=stored.and_then(|floor|previous.map(|minute|floor.time.0-minute));
        previous=stored.map(|floor|floor.time.0);
        json!({"floor":number,"in_scope":numbers.contains(&number),"clear_minute":stored.map(|floor|floor.time.0),"clear_day":stored.map(|floor|floor.time.day()),
            "interval_minutes":interval,"censored_at_minute":if stored.is_none()&&numbers.contains(&number) {Some(world.time.0)} else {None},
            "clear_burden":stored.map(|floor|burden(&floor.world)),"clear_ranks":stored.map_or_else(||json!({"available":false,"reason":if numbers.contains(&number) {"no recorded floor clear"} else {"floor outside saved pack scope"}}),|floor|ranks(&floor.world))})
    }).collect();
    let mut anomalies=Vec::new();
    if let Some(floor)=saved.floors.iter().find(|floor|floor.floor==1) {
        let rank=ranks(&floor.world);
        if rank["retained_v_or_above_including_casualties"].as_array().is_some_and(|people|!people.is_empty()) {anomalies.push(json!({"class":"behavioral","kind":"rank V retained at Floor 1 clear","minute":floor.time.0,"players":rank["retained_v_or_above_including_casualties"]}));}
    }
    Ok(json!({"seed":saved.meta.seed,"status":"completed","identity":{"code":saved.meta.code,"content":saved.meta.content_fingerprint,"battle":saved.meta.battle_fingerprint,"final_hash":saved.meta.final_hash},
        "configuration":{"players":saved.meta.players,"floors":numbers,"day_cap":saved.meta.day_cap,"profile":saved.meta.profile,
            "classification":if canonical_configuration {"canonical configuration; overlay and starting-condition provenance unavailable"} else {"noncanonical"}},
        "terminal_reason":saved.meta.end_reason,"observed_horizon_minute":world.time.0,"invariant_error":world.validate_invariants().err(),
        "floors":floors,"horizon_burden":burden(world),"horizon_ranks":ranks(world),"progression":progression(world),"fishing":fishing(&measured,world.time.0),"anomalies":anomalies,
        "passive_trace_available":evidence.is_some(),"learning_history":learning_history,"progression_history":progression_history,"subsystem_delivery":subsystem_delivery,"meals":meals,"gardens":gardens::report(world),"anomaly_report":anomaly_report,"balance":balance,"narrative":narrative(world,&saved.content),"forecast":forecast(world,&saved.content)}))
}

/// How readable the world's record is: how often an event says why it happened, and whether
/// the words that describe ties tell them apart.
fn narrative(world:&World,content:&Content)->Value {
    let causes=a2_analysis::history::cause_shares(world,content);
    let crowding=a2_analysis::ties::descriptor_crowding(world,content);
    let (events,caused,chained)=causes.iter().fold((0u64,0u64,0u64),|(events,caused,chained),share|(events+u64::from(share.events),caused+u64::from(share.caused),chained+u64::from(share.chained)));
    json!({
        "cause_share":{"events":events,"caused":caused,"chained":chained,
            "by_kind":causes.iter().map(|share|json!({"kind":share.kind,"events":share.events,"caused":share.caused,"chained":share.chained})).collect::<Vec<_>>()},
        "descriptor_crowding":crowding.iter().map(|crowd|json!({"scale":crowd.scale,"word":crowd.word,"ties":crowd.held,"of":crowd.of,"value_milli":mul_div(i64::from(crowd.held),1000,i64::from(crowd.of.max(1)))})).collect::<Vec<_>>(),
    })
}

/// What proposers expected of the people they asked against how those people answered: per class
/// of proposal and per band of two hundred per mille of the expected answer, how many proposals
/// there were and how many were taken up, refused and left unanswered. Rows with no proposals are left out.
fn forecast(world:&World,content:&Content)->Value {
    use a2_analysis::forecast::{band_name,class_name,forecast_rows};
    Value::Array(forecast_rows(world,content).into_iter().filter(|row|row.proposals>0).map(|row|
        json!({"class":class_name(row.class),"band":band_name(row.band),"proposals":row.proposals,"accepted":row.accepted,"refused":row.refused,"unanswered":row.unanswered})).collect())
}

fn distribution(values:&[i64])->Value {
    json!({"observations":values.len(),"min":values.iter().min(),"median":statistics::median(values),"max":values.iter().max(),"values":values})
}

fn completion_interval(successes:usize,total:usize)->Value {
    if total==0 {return json!({"method":"Wilson 95%","available":false,"reason":"zero denominator"});}
    let n=total as f64;let p=successes as f64/n;let z=1.959963984540054;let denominator=1.0+z*z/n;
    let center=(p+z*z/(2.0*n))/denominator;let half=z*((p*(1.0-p)+z*z/(4.0*n))/n).sqrt()/denominator;
    json!({"method":"Wilson 95%","lower":(center-half).max(0.0),"upper":(center+half).min(1.0),"available":true})
}

pub(super) fn assemble(root:&Path)->Result<Report> {
    let paths:Vec<(Option<u64>,PathBuf,Option<String>)>=if root.join("meta.json").exists() {vec![(None,root.to_owned(),None)]}
        else if root.join("requested-seeds.json").exists() {
            let requested:Vec<u64>=serde_json::from_slice(&fs::read(root.join("requested-seeds.json"))?)?;
            let rows=if root.join("metrics.json").exists() {read_rows(root)?} else {Vec::new()};
            requested.into_iter().map(|seed|{let invariant=rows.iter().find(|row|row.seed==seed).and_then(|row|row.invariant_error.clone());(Some(seed),root.join(format!("s{seed}")),invariant)}).collect()
        }
        else if root.join("metrics.json").exists() {read_rows(root)?.into_iter().map(|row|(Some(row.seed),root.join(format!("s{}",row.seed)),row.invariant_error)).collect()}
        else {
            let mut paths=Vec::new();
            for entry in fs::read_dir(root)? {let entry=entry?;if entry.file_type()?.is_dir() {if let Some(seed)=entry.file_name().to_str().and_then(|name|name.strip_prefix('s')).and_then(|seed|seed.parse::<u64>().ok()) {paths.push((Some(seed),entry.path(),None));}}}
            paths.sort_by_key(|path|path.0);if paths.is_empty() {return Err("health requires a saved run or batch with seed directories".into());}paths
        };
    let requested_known=root.join("meta.json").exists()||root.join("metrics.json").exists()||root.join("requested-seeds.json").exists();
    let mut seeds=Vec::new();let mut seen=hashbrown::HashSet::new();
    for (seed,path,invariant) in paths {
        if let Some(seed)=seed {if !seen.insert(seed) {return Err(format!("duplicate batch seed {seed}").into());}}
        let job:Option<Value>=if path.join("job.json").exists() {Some(serde_json::from_slice(&fs::read(path.join("job.json"))?)?)} else {None};
        let seed=seed.or_else(||job.as_ref().and_then(|job|job["seed"].as_u64()));
        if let Some(job)=&job {
            if job["seed"].as_u64()!=seed||!matches!(job["status"].as_str(),Some("pending"|"complete"|"failed")) {return Err(format!("invalid matrix job identity or status in {}",path.join("job.json").display()).into());}
        }
        let mut value=if let Some(job)=job.as_ref().filter(|job|job["status"]=="failed") {json!({"seed":seed,"status":if job["kind"]=="invariant" {"invalid"} else {"execution-failed"},"error":job["reason"],"failure_kind":job["kind"],"artifact":path})}
            else if job.as_ref().is_some_and(|job|job["status"]=="pending") {json!({"seed":seed,"status":"pending","error":"matrix job has no completed result","artifact":path})}
            else if !path.join("meta.json").exists() {json!({"seed":seed,"status":"missing","error":"completed run metadata missing","artifact":path})}
            else if let Some(error)=invariant {json!({"seed":seed,"status":"invalid","invariant_error":error,"artifact":path})}
            else {match storage::load(&path) {Ok(saved) if seed.is_none_or(|seed|seed==saved.meta.seed)=>match observe(&saved) {Ok(value)=>value,Err(error)=>json!({"seed":saved.meta.seed,"status":"invalid","error":error.to_string(),"artifact":path})},Ok(_)=>json!({"seed":seed,"status":"invalid","error":"batch seed differs from saved metadata","artifact":path}),Err(error)=>json!({"seed":seed,"status":"invalid","error":error.to_string(),"artifact":path})}};
        if value["status"]!="completed" {
            let reason=value.get("error").or_else(||value.get("invariant_error")).map_or_else(||"run evidence unavailable".to_owned(),|reason|reason.as_str().map_or_else(||reason.to_string(),str::to_owned));
            value["balance"]=balance_markers::unavailable(&reason)?;
        }
        seeds.push(value);
    }
    summarize(root,&seeds,requested_known)
}

fn summarize(root:&Path,seeds:&[Value],requested_known:bool)->Result<Report> {
    let balance=balance_markers::summarize(seeds,requested_known)?;
    let valid:Vec<_>=seeds.iter().filter(|seed|seed["status"]=="completed"&&seed["invariant_error"].is_null()).collect();
    let mut terminal=BTreeMap::<String,usize>::new();for seed in &valid {if let Some(reason)=seed["terminal_reason"].as_str() {*terminal.entry(reason.to_owned()).or_default()+=1;}}
    let floors=(0..3).map(|index|{
        let rows:Vec<_>=valid.iter().filter(|seed|seed["floors"][index]["in_scope"]==true).collect();
        let days:Vec<_>=rows.iter().filter_map(|seed|seed["floors"][index]["clear_day"].as_i64()).collect();
        let intervals:Vec<_>=rows.iter().filter_map(|seed|seed["floors"][index]["interval_minutes"].as_i64()).collect();
        let complete=requested_known&&rows.len()==seeds.len();
        let mut fraction=ratio(Some(days.len() as i64),if requested_known {Some(seeds.len() as i64)} else {None},"fraction of requested seeds");
        if !complete {fraction["value_milli"]=Value::Null;fraction["unavailable"]=json!("requested seed evidence incomplete or floor out of scope");}
        json!({"floor":index+1,"completed":days.len(),"requested":if requested_known {Some(seeds.len())} else {None},"valid_in_scope":rows.len(),
            "completion_fraction":fraction,
            "confirmed_clear_fraction_requested_lower_bound":if requested_known {ratio(Some(days.len() as i64),Some(seeds.len() as i64),"confirmed clears per requested seed; unresolved outcomes are not failures")} else {ratio(None,None,"confirmed clears per requested seed")},
            "clear_days_successful_only":distribution(&days),"interval_minutes_successful_only":distribution(&intervals),
            "valid_uncleared":rows.len()-days.len(),"reliability_interval":if index==2&&complete {completion_interval(days.len(),seeds.len())} else {json!({"available":false,"reason":"complete in-scope requested seed evidence required"})}})
    }).collect();
    Ok(Report {format:2,root:root.display().to_string(),coverage:json!({"requested_seeds":if requested_known {Some(seeds.len())} else {None},"observed_seed_artifacts":seeds.len(),"completed_valid":valid.len(),"missing":seeds.iter().filter(|seed|seed["status"]=="missing").count(),"pending":seeds.iter().filter(|seed|seed["status"]=="pending").count(),"execution_failed":seeds.iter().filter(|seed|seed["status"]=="execution-failed").count(),"invalid":seeds.iter().filter(|seed|seed["status"]=="invalid"||!seed["invariant_error"].is_null()).count(),"terminal_reasons":terminal,
        "requested_runs_complete":requested_known&&valid.len()==seeds.len(),
        "passive_trace_runs":valid.iter().filter(|seed|seed["passive_trace_available"]==true).count(),
        "mechanical_failures":valid.iter().filter_map(|seed|seed["anomaly_report"]["mechanical_failures"].as_array()).map(Vec::len).sum::<usize>(),
        "trace_evidence_complete":requested_known&&valid.len()==seeds.len()&&valid.iter().all(|seed|seed["passive_trace_available"]==true&&seed["anomaly_report"]["mechanical_failures"].as_array().is_some_and(Vec::is_empty)),"requested_seed_source":if root.join("meta.json").exists() {"saved run meta.json"} else if root.join("requested-seeds.json").exists() {"requested-seeds.json"} else if root.join("metrics.json").exists() {"batch metrics.json rows"} else if requested_known {"provided seed records"} else {"unavailable; discovered seed directories only"}}),floors,balance,seeds:seeds.to_vec(),
        unavailable:[(!seeds.iter().all(|seed|seed["learning_history"]["available"]==true),"first-attainment and source history unavailable in one or more requested runs; clear-time proficiency is separate"),
            (true,"historical first failed decision gate; present readiness, route milestones and cumulative refusals are separate observations"),
            (true,"continuous injury burden and full net income including opportunity costs"),
            (true,"overlay and authored-start provenance unavailable in saved run metadata"),
            (true,"population, front, route, economy, cohesion and cost markers without readers remain unread; clear coverage does not establish a sound clear or balance acceptance"),
            (true,"watch markers without complete evidence or an implemented reader remain explicitly unobserved")].into_iter().filter(|(missing,_)|*missing).map(|(_,reason)|reason.to_owned()).collect()})
}

fn render(report:&Report)->String {
    let mut out=format!("Campaign health: {}\nCoverage: {} valid, {} invalid, {} execution failed, {} pending, {} missing / {} observed seed artifacts\n",report.root,report.coverage["completed_valid"],report.coverage["invalid"],report.coverage["execution_failed"],report.coverage["pending"],report.coverage["missing"],report.coverage["observed_seed_artifacts"]);
    for floor in &report.floors {
        let share=floor["completion_fraction"]["value_milli"].as_i64().map(a2_analysis::scales::percent).unwrap_or_else(||"unavailable".into());
        out.push_str(&format!("F{}: {} clears / {} requested ({share}); clear days min/median/max {}/{}/{}; {} valid uncleared\n",floor["floor"],floor["completed"],floor["requested"],floor["clear_days_successful_only"]["min"],floor["clear_days_successful_only"]["median"],floor["clear_days_successful_only"]["max"],floor["valid_uncleared"]));
    }
    out.push_str(&format!("Terminal reasons: {}\n",report.coverage["terminal_reasons"]));
    for seed in &report.seeds {
        if seed["status"]!="completed" {out.push_str(&format!("seed {}: {} — {}\n",seed["seed"],seed["status"],seed.get("error").unwrap_or(&seed["invariant_error"])));render_balance(&mut out,&seed["balance"],false);continue;}
        let clear=&seed["floors"][0]["clear_ranks"];
        let ii=clear["living_ii_or_above"].as_array().map(|people|people.len().to_string()).unwrap_or_else(||"unavailable".into());
        let v=clear["retained_v_or_above_including_casualties"].as_array().map(|people|people.len().to_string()).unwrap_or_else(||"unavailable".into());
        let clear_days=seed["floors"].as_array().expect("observed floor array").iter().map(|floor|floor["clear_day"].as_u64().map(|day|day.to_string()).unwrap_or_else(||"uncleared/out of scope".into())).collect::<Vec<_>>().join("/");
        out.push_str(&format!("seed {}: F1/2/3 {clear_days}; deaths {}; F1 living II+ {ii}, retained V+ {v}; current shortfall {}; fishing {} h / {} catches / {} to cooks / {} vendor col\n",seed["seed"],seed["horizon_burden"]["deaths"],seed["progression"]["first_current_shortfall"],seed["fishing"]["counts"]["hours"],seed["fishing"]["counts"]["caught"],seed["fishing"]["counts"]["traded_to_cooks"],seed["fishing"]["counts"]["col_from_vendors"]));
        let mechanical=seed["anomaly_report"]["mechanical_failures"].as_array();
        let candidates=seed["anomaly_report"]["behavioral_review_candidates"].as_array();
        out.push_str(&format!("  anomalies: {} mechanical failures, {} behavioral review candidates; attainment history {}\n",mechanical.map_or(0,Vec::len),candidates.map_or(0,Vec::len),if seed["learning_history"]["available"]==true {"captured"} else {"unavailable"}));
        if let Some(candidates)=candidates {for candidate in candidates.iter().take(5) {
            out.push_str(&format!("    actor {}: {} (evidence and window in health.json)\n",candidate["player_id"],candidate["kind"].as_str().unwrap_or("unnamed review candidate")));
        }}
        render_balance(&mut out,&seed["balance"],false);
        let narrative=&seed["narrative"];
        let crowded=narrative["descriptor_crowding"].as_array().map(|rungs|rungs.iter().map(|rung|format!("{} '{}' {}",rung["scale"].as_str().unwrap_or("?"),rung["word"].as_str().unwrap_or("?"),a2_analysis::scales::percent(rung["value_milli"].as_i64().unwrap_or(0)))).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        let cause=&narrative["cause_share"];
        out.push_str(&format!("  narrative: events with a recorded cause {} of {}, reaching a second link {}; most common tie words: {crowded}\n",cause["caused"],cause["events"],cause["chained"]));
        for row in seed["forecast"].as_array().into_iter().flatten() {
            out.push_str(&format!("  forecast {} expected {}: {} proposed, {} accepted, {} refused, {} unanswered\n",row["class"].as_str().unwrap_or("?"),row["band"].as_str().unwrap_or("?"),row["proposals"],row["accepted"],row["refused"],row["unanswered"]));
        }
    }
    out.push_str("Batch balance markers: observed medians with requested evidence coverage; B0 baseline judges no stage.\n");
    render_balance(&mut out,&report.balance,true);
    out.push_str("Campaign targets (1000 players, three floors): F1 by day 7 (~90%); F2 by day 14 (~75%); F3 by day 30 (~90%); fresh-seed confirmation over 180 days.\nF1 clear ranks: distinct living II+ about 2% of initial players (20/1000); rank V effectively absent. Missing clear-time ranks stay unavailable.\nHealth markers without readers remain unread; clear coverage does not establish a sound clear or balance acceptance.\nConfiguration, uncertainty, gate refusals, yield denominators and unsupported measurements: health.json.\n");out
}

fn render_balance(out:&mut String,balance:&Value,batch:bool) {
    if let Some(rows)=balance["rows"].as_array() {for row in rows {
        let checkpoint=if let Some(day)=row["day"].as_u64() {format!("day {day}")} else {format!("floor {}",row["floor"])};
        let reading=if batch {format!("median {} milli; {} observed, {} unobserved / {} requested; {} met, {} miss, {} uncertain",row["median_milli"],row["observed_seeds"],row["unobserved_requested_seeds"],row["requested_seeds"],row["met_seeds"],row["miss_seeds"],row["uncertain_seeds"])}
            else {format!("{} / {}; {} milli; {}; {}",row["numerator"],row["denominator"],row["value_milli"],row["status"].as_str().expect("validated reading status"),row["caption"].as_str().expect("normalized reading caption"))};
        out.push_str(&format!("  [{}] {} — {} ({checkpoint}): {reading}; band {}; review {}",row["class"].as_str().expect("registered marker class"),row["section"].as_str().expect("registered section"),row["marker"].as_str().expect("registered marker"),row["band"].as_str().expect("registered band"),row["review"]["status"].as_str().expect("computed band review")));
        if let Some(reason)=row["reason"].as_str().or_else(||row["review"]["reason"].as_str()) {out.push_str(&format!("; {reason}"));}
        if batch {
            let counts=row["seed_readings"].as_array().expect("batch seed reading list").iter().map(|seed|format!("seed {}: {}/{} ({})",seed["seed"],seed["numerator"],seed["denominator"],seed["status"].as_str().expect("batch reading status"))).collect::<Vec<_>>().join(", ");
            out.push_str(&format!("; {counts}"));
        }
        out.push('\n');
    }}
}

pub(super) fn show(root:&Path,json_output:bool)->Result<()> {
    let report=assemble(root)?;let bytes=serde_json::to_vec_pretty(&report)?;
    fs::write(root.join("health.json"),&bytes)?;
    if json_output {println!("{}",String::from_utf8(bytes)?);} else {print!("{}",render(&report));}
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_or_missing_participation_has_no_yield() {
        let mut measured=Metrics::default();
        assert!(fishing(&measured,0)["catches_per_practitioner_hour"]["value_milli"].is_null());
        measured.values.insert("water.hours".into(),0);measured.values.insert("water.caught".into(),0);
        assert_eq!(fishing(&measured,10)["catches_per_practitioner_hour"]["unavailable"],"zero denominator");
        measured.values.insert("water.hours".into(),4);measured.values.insert("water.caught".into(),0);
        assert_eq!(fishing(&measured,10)["catches_per_practitioner_hour"]["value_milli"],0);
    }

    #[test]
    fn ranks_count_people_once_with_authored_thresholds_and_keep_casualties() {
        let content=crate::test_support::content();let mut world=World::new(content,&a2_battle::BattlePack::default(),1);
        for player in &mut world.players {player.proficiency.clear();}
        let scale=world.content.runtime.scale(a2_content::runtime::ScaleName::SkillProficiency).unwrap();
        let ii=world.content.scales[scale.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some("II")).unwrap().at;
        let v=world.content.scales[scale.index()].rungs.iter().find(|rung|rung.rank.as_deref()==Some("V")).unwrap().at;
        let skills=world.content.skills.iter().take(2).map(|skill|skill.id).collect::<Vec<_>>();
        world.players[0].proficiency.insert(skills[0],a2_base::Permille::new(ii));world.players[0].proficiency.insert(skills[1],a2_base::Permille::new(ii));
        world.players[1].proficiency.insert(skills[0],a2_base::Permille::new(v));world.players[1].life=a2_sim::state::Life::Dead {at:SimTime(1),event:EventId(0)};
        let report=ranks(&world);
        assert_eq!(report["living_ii_or_above"],json!([0]));assert_eq!(report["retained_ii_or_above_including_casualties"],json!([0,1]));
        assert_eq!(report["retained_v_or_above_including_casualties"],json!([1]));assert_eq!(report["share_initial"]["denominator"],world.players.len());
    }

    #[test]
    fn rank_target_scales_with_initial_population_without_changing_the_canonical_target() {
        let mut content=crate::test_support::content().clone();
        for (population,target) in [(200,4),(1000,20),(125,2),(0,0)] {
            content.population.count=population;
            let world=World::new(&content,&a2_battle::BattlePack::default(),1);
            let report=ranks(&world);
            assert_eq!(report["target_initial_share_milli"],20);
            assert_eq!(report["target_people"],target);
            assert_eq!(report["canonical_target_people"],20);
            assert_eq!(report["share_initial"]["denominator"],population);
        }
    }

    #[test]
    fn rendered_targets_describe_the_current_campaign_and_unread_markers() {
        let report=summarize(Path::new("fixture"),&[],true).unwrap();
        let text=render(&report);
        assert!(text.contains("F1 by day 7 (~90%); F2 by day 14 (~75%); F3 by day 30 (~90%)"));
        assert!(text.contains("20/1000"));
        assert!(text.contains("rank V effectively absent"));
        assert!(text.contains("unread"));
    }

    #[test]
    fn an_uncleared_floor_has_no_clear_time_rank_observation() {
        // A run of the campaign's scope: a thousand people and floors 1 to 3, as `--floors 3` builds it.
        let mut content=crate::test_support::content().clone();content.population.count=1000;content.floors.retain(|floor|floor.number<=3);content.resolve_runtime().unwrap();let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.set_telling(crate::test_support::telling(&content));
        let story=a2_story::StoryPack {world_fingerprint:content.fingerprint(),definition:a2_story::ProgramDef::default()};
        let mut saved=SavedRun {release:crate::test_support::binding(),root:PathBuf::new(),meta:RunMeta {format:storage::RUN_FORMAT,seed:1,content_fingerprint:String::new(),battle_fingerprint:String::new(),code:String::new(),players:world.players.len() as u32,day_cap:180,end_reason:"running".into(),final_hash:String::new(),elapsed_micros:0,profile:None,floors:Vec::new()},
            battle:(*world.battle).clone(),text:a2_battle_text::NarrationPack::default(),story_program:story.program().unwrap(),codex:a2_content::codex::CodexPack {world_fingerprint:story.world_fingerprint,lore:Default::default()},story,recognised:Default::default(),content,world:world.into(),inputs:Vec::new(),floors:Vec::new(),decisions:Vec::new()};
        let report=observe(&saved).unwrap();
        assert_eq!(report["balance"]["gate_markers"],31);assert_eq!(report["balance"]["gate_reader_coverage_complete"],true);
        assert_eq!(report["floors"][0]["clear_ranks"]["available"],false);
        assert_eq!(report["floors"][0]["clear_ranks"]["reason"],"no recorded floor clear");
        assert!(report["floors"][0]["clear_day"].is_null());assert_eq!(report["horizon_ranks"]["available"],true);
        for cap in [7,14,30,180] {
            saved.meta.day_cap=cap;
            assert_eq!(observe(&saved).unwrap()["configuration"]["classification"],"canonical configuration; overlay and starting-condition provenance unavailable");
        }
        saved.meta.day_cap=60;
        assert_eq!(observe(&saved).unwrap()["configuration"]["classification"],"noncanonical");
        saved.meta.day_cap=180;saved.meta.players=200;
        assert_eq!(observe(&saved).unwrap()["configuration"]["classification"],"noncanonical");
        saved.meta.players=1000;saved.meta.profile=Some("exercise".into());
        assert_eq!(observe(&saved).unwrap()["configuration"]["classification"],"noncanonical");
        saved.meta.profile=None;saved.content.floors.retain(|floor|floor.number!=3);
        assert_eq!(observe(&saved).unwrap()["configuration"]["classification"],"noncanonical");
    }

    #[test]
    fn missing_runs_remain_in_completion_denominator_and_uncleared_times_are_absent() {
        let seed=json!({"seed":1,"status":"completed","invariant_error":null,"terminal_reason":"day-cap","floors":[{"in_scope":true,"clear_day":null},{"in_scope":true,"clear_day":null},{"in_scope":true,"clear_day":null}]});
        let report=summarize(Path::new("fixture"),&[seed,json!({"seed":2,"status":"missing"})],true).unwrap();
        assert_eq!(report.floors[0]["completion_fraction"]["denominator"],2);
        assert!(report.floors[0]["clear_days_successful_only"]["median"].is_null());assert_eq!(report.coverage["missing"],1);
        assert_eq!(report.coverage["requested_runs_complete"],false);
    }

    #[test]
    fn execution_failure_preserves_requested_coverage_without_becoming_a_stall() {
        let completed=|seed|json!({"seed":seed,"status":"completed","invariant_error":null,"terminal_reason":"FloorCleared","floors":[{"in_scope":true,"clear_day":30,"interval_minutes":43200},{"in_scope":true,"clear_day":60,"interval_minutes":43200},{"in_scope":true,"clear_day":90,"interval_minutes":43200}]});
        let report=summarize(Path::new("matrix"),&[completed(1),completed(2),json!({"seed":3,"status":"execution-failed","error":"worker panicked"})],true).unwrap();
        assert_eq!(report.coverage["requested_seeds"],3);assert_eq!(report.coverage["execution_failed"],1);assert_eq!(report.coverage["requested_runs_complete"],false);
        assert_eq!(report.floors[2]["completion_fraction"]["denominator"],3);assert_eq!(report.floors[2]["completed"],2);assert_eq!(report.floors[2]["valid_uncleared"],0);
        assert!(report.floors[2]["completion_fraction"]["value_milli"].is_null());assert_eq!(report.floors[2]["reliability_interval"]["available"],false);
    }

    #[test]
    fn a_matrix_seed_can_be_inspected_as_one_saved_run() {
        let root=std::env::temp_dir().join(format!("a2-health-matrix-seed-{}",std::process::id())).join("baseline/s1");
        let release=super::test_support::quiet_release();let content=release.packs().content();
        let mut world=World::new_shared(content.clone(),release.packs().battle().clone(),1).told_in(release.packs().telling().clone());
        storage::create_release(&root,release,&world).unwrap();
        storage::write_binary(&root.join("story-log.bin"),&Vec::<a2_story::StoryMatch>::new()).unwrap();
        let meta=RunMeta {format:storage::RUN_FORMAT,seed:1,content_fingerprint:a2_sim::world::hex(&content.fingerprint()),battle_fingerprint:a2_sim::world::hex(&world.battle_fp),code:storage::code_identity().unwrap(),players:0,day_cap:180,end_reason:"running".into(),final_hash:a2_sim::world::hex(&world.hash()),elapsed_micros:0,profile:None,floors:Vec::new()};
        storage::finish(&root,&meta,&mut world).unwrap();
        fs::write(root.join("job.json"),serde_json::to_vec(&json!({"variant":"baseline","seed":1,"status":"complete"})).unwrap()).unwrap();
        let report=assemble(&root).unwrap();
        assert_eq!(report.format,2);assert_eq!(report.balance["gate_markers"],31);
        assert_eq!(report.seeds[0]["seed"],1);assert_eq!(report.coverage["completed_valid"],1);assert_eq!(report.coverage["requested_seed_source"],"saved run meta.json");
        fs::write(root.join("snapshots/d000.bin"),b"corrupt checkpoint").unwrap();
        let invalid=assemble(&root).unwrap();assert_eq!(invalid.seeds[0]["status"],"invalid");
        assert_eq!(invalid.seeds[0]["balance"]["rows"][0]["implementation"],"not-evaluated");
        fs::remove_file(root.join("snapshots/d000.bin")).unwrap();
        fs::write(root.join("job.json"),serde_json::to_vec(&json!({"variant":"baseline","seed":2,"status":"complete"})).unwrap()).unwrap();
        assert_eq!(assemble(&root).unwrap().seeds[0]["status"],"invalid");
        fs::remove_dir_all(root.parent().unwrap().parent().unwrap()).unwrap();
    }
}
