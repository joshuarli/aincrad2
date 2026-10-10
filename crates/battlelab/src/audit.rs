//! Named mechanical contracts and independently versioned semantic review evidence.
use std::collections::{BTreeMap,BTreeSet};
use std::path::Path;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use crate::lab::Result;
use a2_cardinal::kdl::{Node,Value as KdlValue};

pub fn inventory(pack:&a2_battle::BattlePack,text:&a2_battle_text::NarrationPack)->Value {
    json!({"schema":2,"pack_format":a2_battle::pack::BATTLE_PACK_FORMAT,"fingerprint":pack.fingerprint(),
        "abilities":pack.abilities,"families":pack.families,"spec_nodes":pack.spec_nodes,"equipment":pack.equipment,
        "body_plans":pack.bodies,"species":pack.species,"wounds":pack.wounds,"statuses":pack.statuses,
        "bosses":pack.bridge.as_ref().map(|bridge|&bridge.bosses),"narrative_claims":text,
        "tags":pack.tags,"capacities":pack.capacities,"channels":pack.channels,"slots":pack.slots
    })
}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub category:String,
    pub name:String,
    pub digest:String,
    pub source:String,
    pub mechanics:Value,
}

fn kdl_value(value:&KdlValue)->Value {
    match value {KdlValue::String(text)=>json!(text),KdlValue::Bool(flag)=>json!(flag),KdlValue::Integer(integer)=>json!(integer.to_string()),KdlValue::UnsignedInteger(integer)=>json!(integer.to_string())}
}

// Canonical authored names survive dense-ID shifts. Numeric values are decimal strings
// to retain the KDL reader's full integer range without lossy JSON conversion.
fn normalized(node:&Node)->Value {
    let mut props=BTreeMap::new();let mut args=Vec::new();let mut children:BTreeMap<String,Vec<Value>>=BTreeMap::new();
    for entry in node.entries() {match entry.name() {Some(name)=>{props.insert(name,kdl_value(entry.value()));},None=>args.push(kdl_value(entry.value()))}}
    for child in node.children().unwrap_or(&[]) {children.entry(child.name().to_owned()).or_default().push(normalized(child));}
    json!({"args":args,"props":props,"children":children})
}

fn digest(value:&Value)->String {blake3::hash(&serde_json::to_vec(value).expect("JSON values serialize")).to_hex().to_string()}
fn named(node:&Node)->&str {node.arg(0).and_then(KdlValue::as_string).unwrap_or("")}
fn children<'a>(node:&'a Node,name:&'a str)->impl Iterator<Item=&'a Node> {node.children().unwrap_or(&[]).iter().filter(move |child|child.name()==name)}
fn string_prop<'a>(node:&'a Node,name:&str)->Option<&'a str> {node.prop(name).and_then(KdlValue::as_string)}

fn references(node:&Node,definitions:&BTreeMap<(&str,&str),Value>,context:&mut BTreeMap<String,String>) {
    let mut include=|category:&str,name:&str|if let Some(definition)=definitions.get(&(category,name)) {context.insert(format!("{category}:{name}"),digest(definition));};
    for (category,field) in [("equipment","equipment"),("species","species"),("status","status"),("wound","wound"),("ability","ability"),("family","family"),("stat","stat"),("gauge","gauge"),("channel","channel")] {
        if let Some(name)=string_prop(node,field) {include(category,name);}
    }
    if node.name()=="effect"&&named(node)=="apply-status" {if let Some(name)=node.arg(1).and_then(KdlValue::as_string) {include("status",name);}}
    for child in node.children().unwrap_or(&[]) {references(child,definitions,context);}
}

/// Sources are read with the compiler's effective calibration and built-floor filter.
/// The context digest includes named body, grant, doctrine and effect definitions, so
/// a shared template edit invalidates each reviewed consumer without relying on IDs.
pub fn contracts(content:&Path)->Result<Vec<Contract>> {
    let declarations=a2_cardinal::battle::semantic_declarations(content)?;
    let definitions:BTreeMap<_,_>=declarations.iter().filter(|entry|!entry.name.is_empty()).map(|entry|((entry.category.as_str(),entry.name.as_str()),normalized(&entry.definition))).collect();
    // Default power, resource bounds and capacities depend on shared definitions
    // even when the consumer has no explicit property naming that dependency.
    let shared:BTreeMap<_,_>=declarations.iter().filter(|entry|matches!(entry.category.as_str(),"core"|"rules"|"fact"|"attribute"|"stat"|"gauge"|"capacity")).map(|entry| {
        let key=if entry.name.is_empty() {entry.category.clone()}else {format!("{}:{}",entry.category,entry.name)};
        (key,digest(&normalized(&entry.definition)))
    }).collect();
    let mut rows=Vec::new();
    for entry in &declarations {
        if !matches!(entry.category.as_str(),"ability"|"equipment"|"body-plan"|"species"|"wound"|"status") {continue;}
        let mut context=shared.clone();
        references(&entry.definition,&definitions,&mut context);
        for (category,field) in [("body-plan","body"),("doctrine","doctrine")] {
            if let Some(name)=string_prop(&entry.definition,field) {if let Some(definition)=definitions.get(&(category,name)) {context.insert(format!("{category}:{name}"),digest(definition));}}
        }
        if entry.category=="species" {
            for (category,field) in [("equipment","natural"),("equipment","carries"),("ability","ability")] {
                for child in children(&entry.definition,field) {let name=named(child);if let Some(definition)=definitions.get(&(category,name)) {context.insert(format!("{category}:{name}"),digest(definition));}}
            }
        }
        if entry.category=="equipment" {for weapon in children(&entry.definition,"weapon") {if let Some(family)=string_prop(weapon,"family") {if let Some(definition)=definitions.get(&("family",family)) {context.insert(format!("family:{family}"),digest(definition));}}}}
        if entry.category=="ability" {
            let mut equipment_names=BTreeSet::new();
            for grant in &declarations {
                let direct=children(&grant.definition,"ability").any(|child|named(child)==entry.name)||children(&grant.definition,"grants").any(|child|child.entries().iter().any(|argument|argument.value().as_string()==Some(entry.name.as_str())));
                if direct {context.insert(format!("{}:{}",grant.category,grant.name),digest(&normalized(&grant.definition)));}
                if grant.category=="equipment" {
                    let family_grants=children(&grant.definition,"weapon").any(|weapon|string_prop(weapon,"family").is_some_and(|family|declarations.iter().any(|candidate|candidate.category=="family"&&candidate.name==family&&children(&candidate.definition,"ability").any(|child|named(child)==entry.name))));
                    if direct||family_grants {equipment_names.insert(grant.name.as_str());context.insert(format!("equipment:{}",grant.name),digest(&normalized(&grant.definition)));}
                }
            }
            for species in declarations.iter().filter(|candidate|candidate.category=="species") {
                if children(&species.definition,"ability").any(|child|named(child)==entry.name)||children(&species.definition,"natural").chain(children(&species.definition,"carries")).any(|child|equipment_names.contains(named(child))) {
                    context.insert(format!("species:{}",species.name),digest(&normalized(&species.definition)));
                    if let Some(body)=string_prop(&species.definition,"body") {if let Some(definition)=definitions.get(&("body-plan",body)) {context.insert(format!("body-plan:{body}"),digest(definition));}}
                }
            }
        }
        if entry.category=="status" {
            for applicator in &declarations {
                let mut dependencies=BTreeMap::new();references(&applicator.definition,&definitions,&mut dependencies);
                if dependencies.contains_key(&format!("status:{}",entry.name)) {context.insert(format!("{}:{}",applicator.category,applicator.name),digest(&normalized(&applicator.definition)));}
            }
        }
        let mechanics=json!({"definition":normalized(&entry.definition),"context":context});
        rows.push(Contract {category:entry.category.clone(),name:entry.name.clone(),digest:digest(&mechanics),source:entry.path.clone(),mechanics});
    }
    for species in declarations.iter().filter(|entry|entry.category=="species") {
        for natural in children(&species.definition,"natural") {
            let name=named(natural);let equipment=definitions.get(&("equipment",name)).ok_or_else(||format!("natural grant references missing equipment {name}"))?;
            let body=string_prop(&species.definition,"body").ok_or("species has no body")?;
            let mechanics=json!({"grant":normalized(natural),"species":normalized(&species.definition),"equipment":equipment,"body":definitions.get(&("body-plan",body)).ok_or("species body is absent")?,"context":shared});
            rows.push(Contract {category:"natural-grant".into(),name:format!("{}::{name}",species.name),digest:digest(&mechanics),source:species.path.clone(),mechanics});
        }
    }
    for source in &declarations {
        let bosses:Vec<_>=if source.category=="boss" {vec![&source.definition]}else if source.category=="bridge" {children(&source.definition,"boss").collect()}else{Vec::new()};
        for boss in bosses {
            let name=string_prop(boss,"mirrors-boss").ok_or("boss has no world identity")?;
            let species=string_prop(boss,"species").ok_or("boss has no species")?;
            for (index,phase) in children(boss,"phase").enumerate() {
                let mut context:BTreeMap<String,Value>=shared.iter().map(|(key,value)|(key.clone(),json!(value))).collect();
                for (category,field) in [("doctrine","doctrine"),("equipment","draw"),("status","status")] {if let Some(name)=string_prop(phase,field) {context.insert(format!("{category}:{name}"),definitions.get(&(category,name)).ok_or_else(||format!("phase reference {category}:{name} is absent"))?.clone());}}
                let mechanics=json!({"definition":normalized(phase),"species":definitions.get(&("species",species)).ok_or("phase species is absent")?,"context":context});
                rows.push(Contract {category:"boss-phase".into(),name:format!("{name}::phase-{index}"),digest:digest(&mechanics),source:source.path.clone(),mechanics});
            }
        }
    }
    rows.sort_by(|left,right|(&left.category,&left.name).cmp(&(&right.category,&right.name)));
    Ok(rows)
}

pub fn subjects(category:&str)->&'static [&'static str] {
    match category {
        "ability"=>&["source","effects","channel","target","contact","control","delivery","grip","costs","telegraph","care"],
        "equipment"=>&["mount","channel","grip","grants","protection"],
        "body-plan"=>&["tissue","senses","survival","attachment","sources","grip"],
        "species"=>&["anatomy","sources","mounts","loadout","doctrine","physiology","nerve","reset","extraction"],
        "natural-grant"=>&["mount","source","channel","grip","abilities"],
        "wound"=>&["eligibility","function","physiology","care"],
        "status"=>&["activation","function","scope","lifecycle","care"],
        "boss-phase"=>&["trigger","loadout","doctrine","reinforcement","status","observation"],
        _=>&[],
    }
}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {pub schema:u32,pub conversion_rules:BTreeMap<String,String>,pub rows:Vec<ReviewRow>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewRow {pub category:String,pub name:String,pub digest:String,pub conversion_rule:String,pub subjects:Vec<Subject>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subject {
    pub field:String,
    pub claim:String,
    pub disposition:Disposition,
    pub reason:String,
    pub evidence:Vec<Evidence>,
    pub fixtures:Vec<Fixture>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Disposition {Enforced,WordingCorrected,ExplicitNotApplicable,Missing}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {pub pointer:String,#[serde(default,skip_serializing_if="Option::is_none")] pub value:Option<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {pub path:String,pub test:String}

fn fixture_exists(root:&Path,fixture:&Fixture)->bool {
    let path=Path::new(&fixture.path);
    if path.is_absolute()||path.components().any(|part|!matches!(part,std::path::Component::Normal(_)))||path.extension().is_none_or(|extension|extension!="rs") {return false;}
    let Ok(source)=std::fs::read_to_string(root.join(path)) else {return false;};
    let marker=format!("fn {}(",fixture.test);
    let Some(index)=source.find(&marker) else {return false;};
    source[..index].trim_end().ends_with("#[test]")
}

pub fn validate(review:&Review,contracts:&[Contract],root:&Path)->Result<()> {
    if review.schema!=2 {return Err("semantic review schema must be 2".into());}
    let mut reviewed=BTreeMap::new();
    for row in &review.rows {
        let key=(&row.category,&row.name);
        if reviewed.insert(key,row).is_some() {return Err(format!("duplicate review {}:{}",row.category,row.name).into());}
    }
    for contract in contracts {
        let key=(&contract.category,&contract.name);let label=format!("{}:{}",contract.category,contract.name);
        let row=reviewed.remove(&key).ok_or_else(||format!("{label}: missing semantic review"))?;
        if row.digest!=contract.digest {return Err(format!("{label}: stale normalized mechanical digest").into());}
        if !review.conversion_rules.get(&row.conversion_rule).is_some_and(|reason|!reason.trim().is_empty()) {return Err(format!("{label}: conversion rule is missing its justification").into());}
        let mut fields=BTreeSet::new();
        for subject in &row.subjects {
            let field=format!("{label}.{}",subject.field);
            if !subjects(&contract.category).contains(&subject.field.as_str())||!fields.insert(subject.field.as_str()) {return Err(format!("{field}: unknown or duplicate review field").into());}
            if subject.disposition==Disposition::Missing {return Err(format!("{field}: missing mechanism: {}",subject.reason).into());}
            if subject.claim.trim().is_empty()||subject.reason.trim().is_empty() {return Err(format!("{field}: claim and field-specific reason must be nonempty").into());}
            if subject.evidence.is_empty() {return Err(format!("{field}: requires exact mechanical field evidence, including the parent object for an absent field").into());}
            for evidence in &subject.evidence {
                if evidence.pointer.is_empty() {return Err(format!("{field}: evidence must name a mechanical field").into());}
                let value=contract.mechanics.pointer(&evidence.pointer).ok_or_else(||format!("{field}: impossible evidence reference {}",evidence.pointer))?;
                if evidence.value.as_ref().is_some_and(|expected|value!=expected) {return Err(format!("{field}: stale evidence value at {}",evidence.pointer).into());}
            }
            if subject.fixtures.is_empty() {return Err(format!("{field}: no required acceptance fixture").into());}
            for fixture in &subject.fixtures {if !fixture_exists(root,fixture) {return Err(format!("{field}: impossible fixture {}::{}",fixture.path,fixture.test).into());}}
        }
        for field in subjects(&contract.category) {if !fields.contains(field) {return Err(format!("{label}.{field}: missing review field").into());}}
    }
    if let Some(((category,name),_))=reviewed.first_key_value() {return Err(format!("{category}:{name}: review refers to no production definition").into());}
    Ok(())
}

pub fn check(content:&Path,review_path:&Path,root:&Path)->Result<usize> {
    a2_cardinal::battle::compile_battle_unlocked(content)?;
    let contracts=contracts(content)?;
    let review:Review=serde_json::from_slice(&std::fs::read(review_path)?)?;
    validate(&review,&contracts,root)?;
    Ok(contracts.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_integers_keep_exact_signed_and_unsigned_domains() {
        assert_eq!(kdl_value(&KdlValue::Integer(i64::MIN)),json!(i64::MIN.to_string()));
        assert_eq!(kdl_value(&KdlValue::UnsignedInteger(u64::MAX)),json!(u64::MAX.to_string()));
    }
    use crate::lab::Lab;
    fn fixture()->Fixture {Fixture {path:"crates/battlelab/src/audit.rs".into(),test:"review_rejects_missing_stale_and_impossible_evidence".into()}}
    fn reviewed()->(Contract,Review) {
        let contract=Contract {category:"wound".into(),name:"review-fixture".into(),digest:"digest".into(),source:"fixture.kdl".into(),mechanics:json!({"definition":{"tissues":["bone"]}})};
        let subjects=subjects("wound").iter().map(|field|Subject {field:(*field).into(),claim:"Explicit bone tissue contract".into(),reason:format!("{field} is defined by this fixture's bone tissue requirement"),disposition:Disposition::Enforced,evidence:vec![Evidence {pointer:"/definition/tissues".into(),value:Some(json!(["bone"]))}],fixtures:vec![fixture()]}).collect();
        let review=Review {schema:2,conversion_rules:BTreeMap::from([("fixture".into(),"A bounded review validator fixture".into())]),rows:vec![ReviewRow {category:contract.category.clone(),name:contract.name.clone(),digest:contract.digest.clone(),conversion_rule:"fixture".into(),subjects}]};
        (contract,review)
    }
    #[test]
    fn review_rejects_missing_stale_and_impossible_evidence() {
        let root=crate::lab::root();let (contract,review)=reviewed();validate(&review,std::slice::from_ref(&contract),&root).unwrap();
        let mut missing=review.clone();missing.rows.clear();assert!(validate(&missing,std::slice::from_ref(&contract),&root).unwrap_err().to_string().contains("missing semantic review"));
        let mut stale=review.clone();stale.rows[0].digest="old".into();assert!(validate(&stale,std::slice::from_ref(&contract),&root).unwrap_err().to_string().contains("stale normalized"));
        let mut impossible=review.clone();impossible.rows[0].subjects[0].evidence[0].pointer="/definition/absent".into();assert!(validate(&impossible,std::slice::from_ref(&contract),&root).unwrap_err().to_string().contains("impossible evidence"));
        let mut wrong=review.clone();wrong.rows[0].subjects[0].evidence[0].value=Some(json!(["stone"]));assert!(validate(&wrong,std::slice::from_ref(&contract),&root).unwrap_err().to_string().contains("stale evidence value"));
    }
    #[test]
    fn review_rejects_field_omission_missing_disposition_and_impossible_fixtures() {
        let root=crate::lab::root();let (contract,review)=reviewed();
        let mut omitted=review.clone();omitted.rows[0].subjects.pop();assert!(validate(&omitted,std::slice::from_ref(&contract),&root).unwrap_err().to_string().contains("care: missing review field"));
        let mut missing=review.clone();missing.rows[0].subjects[0].disposition=Disposition::Missing;assert!(validate(&missing,std::slice::from_ref(&contract),&root).unwrap_err().to_string().contains("missing mechanism"));
        let mut impossible=review;impossible.rows[0].subjects[0].fixtures[0].test="absent_test".into();assert!(validate(&impossible,&[contract],&root).unwrap_err().to_string().contains("impossible fixture"));
    }
    #[test]
    fn ability_review_requires_its_complete_effect_tree_subject() {
        let root=crate::lab::root();let (mut contract,mut review)=reviewed();contract.category="ability".into();review.rows[0].category=contract.category.clone();
        let model=review.rows[0].subjects[0].clone();review.rows[0].subjects=subjects("ability").iter().map(|field|Subject {field:(*field).into(),..model.clone()}).collect();
        validate(&review,std::slice::from_ref(&contract),&root).unwrap();
        review.rows[0].subjects.retain(|subject|subject.field!="effects");
        assert!(validate(&review,&[contract],&root).unwrap_err().to_string().contains("ability:review-fixture.effects: missing review field"));
    }
    #[test]
    fn normalized_contracts_ignore_comments_locations_and_property_order() {
        let left=a2_cardinal::kdl::parse("ability \"same\" tags=\"melee\" enabled=#true {\n hands 2\n}\n").unwrap();
        let right=a2_cardinal::kdl::parse("// moved\n\nability \"same\" enabled=#true tags=\"melee\" {\n hands 2\n}\n").unwrap();
        assert_eq!(digest(&normalized(&left[0])),digest(&normalized(&right[0])));
        let changed=a2_cardinal::kdl::parse("ability \"same\" tags=\"melee\" enabled=#true {\n hands 1\n}\n").unwrap();assert_ne!(digest(&normalized(&left[0])),digest(&normalized(&changed[0])));
    }
    #[test]
    fn fact_policy_changes_invalidate_the_report_action_contract() {
        let dir=std::env::temp_dir().join(format!("a2-report-fact-review-{}",std::process::id()));
        if dir.exists() {std::fs::remove_dir_all(&dir).unwrap();}
        std::fs::create_dir_all(&dir).unwrap();a2_cardinal::export_facet(&crate::lab::root().join("content"),"battle",&dir).unwrap();
        let before=contracts(&dir).unwrap().into_iter().find(|entry|entry.category=="ability"&&entry.name=="report-defeat").unwrap();
        let path=dir.join("rules/battle/rules.kdl");let text=std::fs::read_to_string(&path).unwrap();let fact="fact \"decisive-defeat\" salience=40";assert!(text.contains(fact));std::fs::write(path,text.replacen(fact,"fact \"decisive-defeat\" salience=41",1)).unwrap();
        let after=contracts(&dir).unwrap().into_iter().find(|entry|entry.category=="ability"&&entry.name=="report-defeat").unwrap();
        assert_ne!(before.digest,after.digest);assert_ne!(before.mechanics["context"]["fact:decisive-defeat"],after.mechanics["context"]["fact:decisive-defeat"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn default_weapon_power_changes_invalidate_an_implicit_power_attack_contract() {
        let dir=std::env::temp_dir().join(format!("a2-default-power-review-{}",std::process::id()));
        if dir.exists() {std::fs::remove_dir_all(&dir).unwrap();}
        std::fs::create_dir_all(&dir).unwrap();a2_cardinal::export_facet(&crate::lab::root().join("content"),"battle",&dir).unwrap();
        let before=contracts(&dir).unwrap().into_iter().find(|entry|entry.category=="ability"&&entry.name=="punch").unwrap();
        let path=dir.join("rules/battle/rules.kdl");let text=std::fs::read_to_string(&path).unwrap();let power="stat \"power\" {\n    base 1050";assert!(text.contains(power));
        std::fs::write(path,text.replacen(power,"stat \"power\" {\n    base 1051",1)).unwrap();
        let after=contracts(&dir).unwrap().into_iter().find(|entry|entry.category=="ability"&&entry.name=="punch").unwrap();
        assert_ne!(before.digest,after.digest,"the implicit weapon power depends on the effective shared power definition");
        assert_ne!(before.mechanics["context"]["stat:power"],after.mechanics["context"]["stat:power"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn reviewed_production_contracts_match_their_fields_and_acceptance_fixtures() {
        let root=crate::lab::root();
        check(&root.join("content"),&root.join("docs/battle/semantic-review.json"),&root).unwrap();
    }
    #[test]
    fn production_layer_alias_loads_the_production_pack_once() {
        let root=crate::lab::root();let scenarios=std::env::temp_dir().join(format!("a2-production-alias-{}",std::process::id()));
        std::fs::create_dir_all(&scenarios).unwrap();
        let content=root.join("content");
        let sources=crate::lab::Sources {content:content.clone(),layer:content.clone(),text:content.clone(),scenarios:scenarios.clone()};
        let lab=Lab::load(&sources).unwrap();
        assert_eq!(lab.pack.fingerprint(),a2_cardinal::battle::compile_battle_unlocked(&content).unwrap().0.fingerprint());
        std::fs::remove_dir_all(scenarios).unwrap();
    }
}
