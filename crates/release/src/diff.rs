use std::collections::{BTreeMap, BTreeSet};
use serde::Serialize;
use serde_json::Value;
use crate::{Digest, InspectedRelease, ReleaseError};

#[derive(Serialize)]
struct CodexView<'a> {world_fingerprint:&'a [u8;32],lore:&'a a2_content::codex::Lore}
#[derive(Serialize)]
struct TellingView<'a> {world_fingerprint:&'a [u8;32],words:&'a a2_content::telling::Words}

#[derive(Debug, Serialize)]
pub struct Change { pub path:String, pub before:Option<Value>, pub after:Option<Value> }
#[derive(Debug, Serialize)]
pub struct DefinitionChanges { pub added:Vec<String>, pub removed:Vec<String> }
#[derive(Debug, Serialize)]
pub struct ReleaseDiff {
    pub baseline:Digest,
    pub candidate:Digest,
    pub authored_inputs:Vec<Change>,
    pub effective_values:Vec<Change>,
    pub calibration:Vec<Change>,
    pub definitions:DefinitionChanges,
    pub formats:Vec<Change>,
    pub engine:Vec<Change>,
    pub provenance:Vec<Change>,
}
fn json<T: Serialize>(value:&T) -> Result<Value,ReleaseError> { serde_json::to_value(value).map_err(|error|ReleaseError::InvalidManifest {message:error.to_string()}) }
fn changes(before:&Value, after:&Value, path:&str, out:&mut Vec<Change>) {
    if before==after {return;}
    match (before,after) {
        (Value::Object(before),Value::Object(after))=>{
            let keys=before.keys().chain(after.keys()).collect::<BTreeSet<_>>();
            for key in keys { let path=format!("{path}/{key}"); match (before.get(key),after.get(key)) {
                (Some(before),Some(after))=>changes(before,after,&path,out),
                (before,after)=>out.push(Change {path,before:before.cloned(),after:after.cloned()}),
            } }
        }
        (Value::Array(before),Value::Array(after)) if before.len()==after.len()=>{
            for (index,(before,after)) in before.iter().zip(after).enumerate() {changes(before,after,&format!("{path}/{index}"),out);}
        }
        _=>out.push(Change {path:path.into(),before:Some(before.clone()),after:Some(after.clone())}),
    }
}
fn compare<T: Serialize>(before:&T, after:&T) -> Result<Vec<Change>,ReleaseError> {let mut out=Vec::new();changes(&json(before)?,&json(after)?,"",&mut out);Ok(out)}
fn definition_names(pack:&Value, role:&str) -> BTreeSet<String> {
    fn walk(value:&Value,path:&str,names:&mut BTreeSet<String>) {
        match value {
            Value::Object(fields)=>{for (key,value) in fields {if key!="sources" && key!="meta" {walk(value,&format!("{path}/{key}"),names);}}}
            Value::Array(rows)=>{for row in rows {
                if let Some(name)=row.get("name").and_then(Value::as_str) {let named=format!("{path}/{name}");names.insert(named.clone());walk(row,&named,names);}
                else {walk(row,path,names);}
            }}
            _=>{}
        }
    }
    let mut names=BTreeSet::new(); walk(pack,role,&mut names);
    names
}
/// Numeric and definition changes describe retained bytes. Engine differences
/// remain visible and never imply equivalence between implementations.
pub fn diff(before:&InspectedRelease, after:&InspectedRelease) -> Result<ReleaseDiff,ReleaseError> {
    let packs=|release:&InspectedRelease| -> Result<Vec<(&'static str,Value)>,ReleaseError> {
        Ok(vec![("world",json(release.packs().content().as_ref())?), ("battle",json(release.packs().battle().as_ref())?),
            ("narration",json(release.packs().narration().as_ref())?), ("story",json(release.packs().story().as_ref())?),
            ("codex",json(&CodexView {world_fingerprint:&release.packs().codex().world_fingerprint,lore:&release.packs().codex().lore})?), ("telling",json(&TellingView {world_fingerprint:&release.packs().telling().world_fingerprint,words:&release.packs().telling().words})?)])
    };
    let before_packs=packs(before)?;let after_packs=packs(after)?;
    let mut effective_values=Vec::new();let mut before_names=BTreeSet::new();let mut after_names=BTreeSet::new();
    for ((role,before),(after_role,after)) in before_packs.iter().zip(&after_packs) {
        debug_assert_eq!(role,after_role);changes(before,after,role,&mut effective_values);
        before_names.extend(definition_names(before,role));after_names.extend(definition_names(after,role));
    }
    let formats=|release:&InspectedRelease|release.manifest().core.entries.iter().map(|entry| (entry.role,entry.format_version)).collect::<BTreeMap<_,_>>();

    Ok(ReleaseDiff {
        baseline:before.id(),candidate:after.id(),authored_inputs:compare(&(&before.build_inputs().sources,&before.build_inputs().overlays),&(&after.build_inputs().sources,&after.build_inputs().overlays))?,effective_values,
        calibration:compare(&before.effective_calibration().profile,&after.effective_calibration().profile)?,
        definitions:DefinitionChanges {added:after_names.difference(&before_names).cloned().collect(),removed:before_names.difference(&after_names).cloned().collect()},
        formats:compare(&formats(before),&formats(after))?,engine:compare(&before.manifest().core.engine_requirement,&after.manifest().core.engine_requirement)?,
        provenance:compare(before.build_inputs(),after.build_inputs())?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn definition_names_track_authored_names_across_dense_id_changes() {
        let before=serde_json::json!({"monsters":[{"id":0,"name":"Boar"},{"id":1,"name":"Wolf"}]});
        let after=serde_json::json!({"monsters":[{"id":0,"name":"Wolf"},{"id":1,"name":"Bat"}]});
        let before=definition_names(&before,"world"); let after=definition_names(&after,"world");
        assert_eq!(after.difference(&before).cloned().collect::<Vec<_>>(),vec!["world/monsters/Bat"]);
        assert_eq!(before.difference(&after).cloned().collect::<Vec<_>>(),vec!["world/monsters/Boar"]);
    }
}
