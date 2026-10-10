//! Profile authoring stays outside simulation state and resolves to borrowed controls.
use std::path::Path;
use a2_base::calibration::profile::CalibrationProfile;
use a2_release::Digest;
use crate::{Error, Result};

#[cfg(test)]
mod tests {
    use super::*;
    fn encoded(profile: &CalibrationProfile) -> Vec<u8> { serde_json::to_vec(profile).unwrap() }
    #[test]
    fn complete_profile_round_trips_every_control_and_identity() {
        let mut profile=CalibrationProfile::baseline();
        profile.controls.accuracy.ordinary=i32::MIN;
        profile.controls.world_policy.household.station_shift=Some(-7);
        profile.controls.tuning.gossip_facts=Some(0);
        profile.controls.curves.longing_for_outside=Some(vec![(-5,-8),(6,9)]);
        let decoded=decode(&encoded(&profile)).unwrap();
        assert_eq!(decoded,profile);
        assert_eq!(decoded.borrowed().identity_bytes(),profile.borrowed().identity_bytes());
    }
    #[test]
    fn baseline_reuses_the_existing_binary_calibration_identity() {
        assert_eq!(CalibrationProfile::baseline().borrowed().identity_bytes(),a2_base::calibration::CALIBRATION.identity_bytes());
    }
    #[test]
    fn profile_rejects_duplicate_unknown_missing_and_integer_overflow() {
        let profile=CalibrationProfile::baseline();
        let original=String::from_utf8(encoded(&profile)).unwrap();
        for invalid in [original.replacen("\"format\":1","\"format\":1,\"format\":1",1),original.replacen("\"format\":1","\"format\":1,\"surprise\":1",1),original.replacen("\"parent_digest\":null,","",1),original.replacen("\"gossip_facts\":2,","",1),original.replacen("\"travel\":1000","\"travel\":4294967296",1)] {
            assert!(decode(invalid.as_bytes()).is_err(),"{invalid}");
        }
        let mut invalid=profile.clone(); invalid.controls.world_physics.treatment_min_time_share=0;
        assert!(decode(&encoded(&invalid)).is_err());
        invalid=profile.clone(); invalid.parent_digest=Some("not-a-digest".into());
        assert!(decode(&encoded(&invalid)).is_err());
        invalid=profile; invalid.parent_digest=Some("a".repeat(64));
        assert!(decode(&encoded(&invalid)).is_ok());
    }
    #[test]
    fn live_tick_policy_has_positive_integer_bounds_and_is_excluded_from_grid() {
        let mut value=serde_json::to_value(CalibrationProfile::baseline()).unwrap();
        for ticks in [1,1000,65535] {
            value["controls"]["world_physics"]["battle_tick_millis"]=serde_json::json!(ticks);
            assert!(decode(&serde_json::to_vec(&value).unwrap()).is_ok(),"{ticks} milliseconds must be accepted");
        }
        for ticks in [0,65536] {
            value["controls"]["world_physics"]["battle_tick_millis"]=serde_json::json!(ticks);
            assert!(decode(&serde_json::to_vec(&value).unwrap()).is_err(),"{ticks} milliseconds must be rejected");
        }
        let parameter=catalogue().into_iter().find(|parameter|parameter.key=="controls.world_physics.battle_tick_millis").unwrap();
        assert_eq!(parameter.units,"milliseconds-per-battle-tick");
        assert_eq!(parameter.classification,"structural");
        assert!(serde_json::from_value::<GridParameter>(serde_json::json!("controls.world_physics.battle_tick_millis")).is_err());
    }
    #[test]
    fn checked_in_exports_match_the_rust_profile_contract() {
        assert_eq!(decode(include_bytes!("../../../calibration/baseline.json")).unwrap(),CalibrationProfile::baseline());
        let checked_schema:serde_json::Value=serde_json::from_slice(include_bytes!("../../../calibration/profile.schema.json")).unwrap();
        assert!(checked_schema==schema(),"generated profile schema is stale; run calibration schema");
        let checked_catalogue:serde_json::Value=serde_json::from_slice(include_bytes!("../../../calibration/parameters.json")).unwrap();
        assert!(checked_catalogue==serde_json::to_value(catalogue()).unwrap(),"generated parameter catalogue is stale; run calibration catalogue");
    }
    #[test]
    fn generated_schema_requires_explicit_nullable_overrides_and_catalogues_them() {
        let schema=schema();
        let required=schema["required"].as_array().unwrap();
        assert!(required.contains(&serde_json::json!("parent_digest")));
        assert_eq!(schema["properties"]["parent_digest"]["type"],serde_json::json!(["string","null"]));
        assert_eq!(schema["$defs"]["Pacing"]["properties"]["travel"]["maximum"],serde_json::json!(u32::MAX));
        assert_eq!(schema["$defs"]["Accuracy"]["properties"]["ordinary"]["minimum"],serde_json::json!(i32::MIN));
        let tuning=&schema["$defs"]["TuningOverrides"];
        assert!(tuning["required"].as_array().unwrap().contains(&serde_json::json!("gossip_facts")));
        assert!(tuning["properties"]["gossip_facts"]["type"].as_array().unwrap().contains(&serde_json::json!("null")));
        let catalogue=catalogue();
        assert!(catalogue.windows(2).all(|pair|pair[0].key<pair[1].key));
        assert!(catalogue.iter().any(|parameter|parameter.key=="controls.tuning.gossip_facts"));
        assert!(catalogue.iter().any(|parameter|parameter.key=="controls.world_policy.nerve.support_fatigue"));
        assert!(catalogue.iter().any(|parameter|parameter.key=="controls.world_policy.guilds.dismissal_cost"));
    }
    #[test]
    fn grid_retains_invalid_candidates_in_deterministic_order_and_bounds_work() {
        let parent=CalibrationProfile::baseline();
        let plan=GridPlan { format:1, parent_digest:digest(&parent).unwrap().hex(), maximum_candidates:3, axes:vec![GridAxis {key:GridParameter::TreatmentMinTimeShare,values:vec![serde_json::json!(0),serde_json::json!(500),serde_json::json!(1000)]}] };
        let first=generate(&parent,&plan).unwrap();
        assert_eq!(serde_json::to_value(&first).unwrap(),serde_json::to_value(generate(&parent,&plan).unwrap()).unwrap());
        assert_eq!(first.len(),3); assert!(first[0].error.is_some()); assert!(first[1].error.is_none());
        let mut too_many=plan; too_many.maximum_candidates=2;
        assert!(generate(&parent,&too_many).is_err());
        too_many.maximum_candidates=3; too_many.parent_digest="a".repeat(64);
        assert!(generate(&parent,&too_many).is_err());
    }
}

pub fn validate(profile: &CalibrationProfile) -> Result<()> {
    if profile.format!=CalibrationProfile::FORMAT { return Err(Error::new(format!("unsupported calibration profile format {}",profile.format))); }
    if let Some(parent)=&profile.parent_digest {
        if parent.len()!=64 || !parent.bytes().all(|byte|byte.is_ascii_digit()||(b'a'..=b'f').contains(&byte)) { return Err(Error::new("parent_digest must be 64 lowercase hexadecimal digits")); }
    }
    crate::calibrate::Calibrator::new(&profile.borrowed()).validate()
}
pub fn decode(bytes: &[u8]) -> Result<CalibrationProfile> {
    let profile=a2_release::decode_json(bytes,"calibration profile").map_err(Error::new)?;
    validate(&profile)?; Ok(profile)
}
pub fn read(path: &Path) -> Result<CalibrationProfile> {
    let metadata=std::fs::metadata(path)?;
    if metadata.len()>a2_release::MAX_JSON_PAYLOAD_BYTES { return Err(Error::new("calibration profile exceeds JSON input limit")); }
    decode(&std::fs::read(path)?)
}
pub fn digest(profile: &CalibrationProfile) -> Result<Digest> { a2_release::calibration_profile_digest(profile).map_err(Error::new) }
pub fn schema() -> serde_json::Value {
    // Complete serialization emits null overrides too. Its schema therefore
    // requires every field while retaining null as an explicit authored choice.
    let settings=schemars::generate::SchemaSettings::default().with(|settings|settings.contract=schemars::generate::Contract::Serialize);
    let mut schema=serde_json::to_value(settings.into_generator().into_root_schema_for::<CalibrationProfile>()).expect("schema is JSON");
    fn integer_bounds(value:&mut serde_json::Value) {
        match value {
            serde_json::Value::Object(fields)=>{
                let bounds:Option<(i64,i64)>=match fields.get("format").and_then(serde_json::Value::as_str) {
                    Some("uint8")=>Some((0,255)),Some("uint16")=>Some((0,65535)),Some("uint32")=>Some((0,4294967295)),
                    Some("int8")=>Some((-128,127)),Some("int16")=>Some((-32768,32767)),Some("int32")=>Some((-2147483648,2147483647)),_=>None,
                };
                if let Some((minimum,maximum))=bounds {
                    fields.entry("minimum").or_insert_with(||serde_json::json!(minimum));
                    fields.entry("maximum").or_insert_with(||serde_json::json!(maximum));
                }
                for value in fields.values_mut() {integer_bounds(value);}
            }
            serde_json::Value::Array(values)=>{for value in values {integer_bounds(value);}}
            _=>{}
        }
    }
    integer_bounds(&mut schema);
    schema["properties"]["format"]["const"]=serde_json::json!(CalibrationProfile::FORMAT);
    schema["properties"]["parent_digest"]["pattern"]=serde_json::json!("^[0-9a-f]{64}$");
    schema["x-validation"]=serde_json::json!("Complete profile fields are mandatory. Profile domain and cross-field checks run before compilation; authored domain checks run before calibration.");
    schema
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Parameter {
    pub key: String,
    pub units: String,
    pub scope: String,
    pub affected_packs: Vec<String>,
    pub classification: &'static str,
    pub legal_range: serde_json::Value,
    pub validation: &'static str,
}
/// The schema supplies integer widths and nullability. Pack compilation supplies
/// authored domain and cross-field checks that cannot be inferred from a scalar.
pub fn catalogue() -> Vec<Parameter> {
    fn walk(node: &serde_json::Value, root: &serde_json::Value, path: &str, out: &mut Vec<Parameter>) {
        if let Some(reference)=node.get("$ref").and_then(serde_json::Value::as_str) {
            walk(root.pointer(reference.trim_start_matches('#')).expect("generated schema reference exists"),root,path,out); return;
        }
        if let Some(properties)=node.get("properties").and_then(serde_json::Value::as_object) {
            for (key,value) in properties { walk(value,root,&format!("{path}.{key}"),out); }
            return;
        }
        let key=path.trim_start_matches('.');
        if !key.starts_with("controls.") { return; }
        let parts=key.split('.').collect::<Vec<_>>(); let group=parts[1]; let field=parts.last().expect("control has a field");
        let multiplier=matches!(group,"habits"|"trap_kinds"|"dressings"|"luck"|"conditions"|"renown"|"coordination"|"pacing"|"combat"|"progression"|"economy"|"supplies"|"recovery"|"stress"|"knowledge"|"relationships"|"guilds"|"agents"|"difficulty");
        let structural=!multiplier && (field.ends_with("_cap")||field.ends_with("_capacity")||field.ends_with("_history_cap")||matches!(*field,"cultured_domains"|"birth_flaw_draws"|"health_bands"|"turn_acts"|"last_meals"|"board_size"|"tavern_regulars"|"tab_patrons"|"battle_tick_millis"));
        let native=(group=="coordination"&&*field=="storylet_weights") || matches!(group,"agent_scoring"|"doctrine_scoring"|"agents") || group=="curves" || field.ends_with("_score")||field.ends_with("_urgency");
        let classification=if structural {"structural"} else if native {"native-policy-weight"} else {"balance"};
        let units=if *field=="battle_tick_millis" {"milliseconds-per-battle-tick"} else if multiplier {"multiplier-thousandths"} else if field.ends_with("_minutes") {"minutes"} else if field.ends_with("_ticks") {"ticks"} else if field.ends_with("_days") {"days"} else if field.ends_with("_share")||field.ends_with("_confidence") {"thousandths"} else if group=="accuracy" {"signed-accuracy-points"} else {"authored-policy-units"};
        let affected_packs=if matches!(group,"combat"|"conditions") {vec!["world".into(),"battle".into()]} else if matches!(group,"accuracy"|"battle_physics"|"doctrine_scoring"|"battle_policy") {vec!["battle".into()]} else {vec!["world".into()]};
        out.push(Parameter {key:key.into(),units:units.into(),scope:group.into(),affected_packs,classification,legal_range:node.clone(),validation:"profile ranges and cross-field checks; authored world/battle domain checks at compilation"});
    }
    let schema=schema(); let mut out=Vec::new(); walk(&schema,&schema,"",&mut out); out.sort_by(|a,b|a.key.cmp(&b.key)); out
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridPlan { pub format:u32, pub parent_digest:String, pub maximum_candidates:u16, pub axes:Vec<GridAxis> }
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridAxis { pub key:GridParameter, pub values:Vec<serde_json::Value> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum GridParameter {
    #[serde(rename="controls.pacing.travel")] Travel,
    #[serde(rename="controls.combat.floor_boss_vitality")] FloorBossVitality,
    #[serde(rename="controls.combat.floor_boss_damage")] FloorBossDamage,
    #[serde(rename="controls.economy.rewards")] Rewards,
    #[serde(rename="controls.world_physics.treatment_min_time_share")] TreatmentMinTimeShare,
    #[serde(rename="controls.agent_scoring.guild_cohesion.contribution_share")] GuildContributionShare,
}
impl GridParameter {
    pub const fn key(self) -> &'static str { match self {
        Self::Travel=>"controls.pacing.travel",Self::FloorBossVitality=>"controls.combat.floor_boss_vitality",
        Self::FloorBossDamage=>"controls.combat.floor_boss_damage",Self::Rewards=>"controls.economy.rewards",
        Self::TreatmentMinTimeShare=>"controls.world_physics.treatment_min_time_share",
        Self::GuildContributionShare=>"controls.agent_scoring.guild_cohesion.contribution_share",
    } }
}
#[derive(Clone, Debug, serde::Serialize)]
pub struct Candidate { pub index:usize, pub profile:serde_json::Value, pub profile_digest:Digest, pub error:Option<String> }
/// The authoring grid is deliberately bounded and has a small typed scalar surface.
/// Validation failures keep their exact proposed bytes and occupy their grid slot.
pub fn generate(parent: &CalibrationProfile, plan: &GridPlan) -> Result<Vec<Candidate>> {
    validate(parent)?;
    if plan.format!=1 || plan.maximum_candidates==0 || plan.maximum_candidates>64 || plan.axes.is_empty() || plan.axes.len()>4 { return Err(Error::new("grid requires format 1, 1..=64 candidates and 1..=4 axes")); }
    if plan.parent_digest!=digest(parent)?.hex() { return Err(Error::new("grid parent digest does not match the supplied complete profile")); }
    let mut count=1usize; let mut seen=std::collections::BTreeSet::new();
    for axis in &plan.axes {
        if !seen.insert(axis.key) || axis.values.is_empty() { return Err(Error::new(format!("grid axis {} is unsupported, duplicate or empty",axis.key.key()))); }
        count=count.checked_mul(axis.values.len()).ok_or_else(||Error::new("grid cardinality overflow"))?;
        if count>usize::from(plan.maximum_candidates) { return Err(Error::new("grid exceeds maximum_candidates")); }
    }
    let mut initial=serde_json::to_value(parent).map_err(Error::new)?;
    initial["parent_digest"]=serde_json::Value::String(plan.parent_digest.clone());
    let mut profiles=vec![initial];
    for axis in &plan.axes {
        let pointer=format!("/{}",axis.key.key().replace('.',"/")); let mut next=Vec::new();
        for profile in profiles { for value in &axis.values { let mut candidate=profile.clone(); *candidate.pointer_mut(&pointer).expect("typed axis exists")=value.clone(); next.push(candidate); } }
        profiles=next;
    }
    profiles.into_iter().enumerate().map(|(index,profile)| {
        let bytes=a2_release::canonical_json(&profile).map_err(Error::new)?;
        let error=decode(&bytes).err().map(|error|error.to_string());
        let profile_digest=a2_release::calibration_proposal_digest(&profile).map_err(Error::new)?;
        Ok(Candidate {index,profile,profile_digest,error})
    }).collect()
}
