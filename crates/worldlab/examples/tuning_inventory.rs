//! Refresh completed numeric compiler proofs without rerunning every perturbation.
use std::collections::BTreeSet;
use std::path::{Path,PathBuf};
use a2_worldlab::{Result,tuning_catalogue::{self,Catalogue}};
use serde_json::{Value,json};

fn hash(path:&Path)->Result<[u8;32]> {Ok(*blake3::hash(std::fs::read_to_string(path)?.replace("\r\n","\n").as_bytes()).as_bytes())}
fn sources(repository:&Path,directories:&[&str])->Result<Vec<Value>> {
    fn walk(repository:&Path,path:&Path,out:&mut Vec<Value>)->Result<()> {
        for entry in std::fs::read_dir(path)? {
            let path=entry?.path();
            if path.is_dir() {walk(repository,&path,out)?;}
            else if path.extension().is_some_and(|extension|extension=="rs") {
                let metadata=std::fs::metadata(&path)?;
                out.push(json!({"path":path.strip_prefix(repository)?.to_string_lossy().replace('\\',"/"),"blake3":blake3::Hash::from(hash(&path)?).to_hex().to_string(),"mtime_unix_seconds":metadata.modified()?.duration_since(std::time::UNIX_EPOCH)?.as_secs()}));
            }
        }
        Ok(())
    }
    let mut out=Vec::new();for directory in directories {walk(repository,&repository.join(directory),&mut out)?;}
    out.sort_by(|a,b|a["path"].as_str().cmp(&b["path"].as_str()));Ok(out)
}

fn run()->Result<()> {
    let mut args=std::env::args_os().skip(1);
    let proof=PathBuf::from(args.next().ok_or("expected RAW_PROOF FROZEN_WORLD OUTPUT [--reviewed-io-compatibility]")?);
    let frozen=PathBuf::from(args.next().ok_or("missing frozen world directory")?);
    let output=PathBuf::from(args.next().ok_or("missing output JSON")?);
    let reviewed=match args.next() {None=>false,Some(flag) if flag=="--reviewed-io-compatibility"=>true,Some(_)=>return Err("unknown refresh option".into())};
    if args.next().is_some() {return Err("too many refresh arguments".into());}
    if output.exists() {return Err("refresh output already exists; preserve the existing evidence and choose another path".into());}
    let repository=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize()?;
    let raw=std::fs::read(&proof)?;let mut catalogue:Catalogue=serde_json::from_slice(&raw)?;
    let legacy=catalogue.compiler_fingerprint.is_none()||catalogue.source_files.is_none();
    if legacy && !reviewed {return Err("legacy proof lacks captured compiler/source identity; a reviewed IO-only compatibility record is required".into());}
    let compiler_before=tuning_catalogue::compiler_fingerprint(&repository)?;
    let readers_before=sources(&repository,&["crates/sim/src","crates/content/src","crates/base/src"])?;
    let compiled=a2_cardinal::compile(&frozen)?;
    let actual=blake3::Hash::from(compiled.fingerprint()).to_hex().to_string();
    if actual!=catalogue.source_fingerprint {return Err(format!("frozen baseline fingerprint differs: proof {}, current {actual}",catalogue.source_fingerprint).into());}
    if legacy {
        catalogue.compiler_fingerprint=Some(compiler_before.clone());
        let mut files=compiled.meta.sources.clone();
        if frozen.join("pack.kdl").is_file() {files.push(a2_content::SourceFile {path:"pack.kdl".into(),blake3:hash(&frozen.join("pack.kdl"))?});}
        catalogue.source_files=Some(files);
    }
    tuning_catalogue::refresh_read_sites(&mut catalogue,&repository)?;
    if compiler_before!=tuning_catalogue::compiler_fingerprint(&repository)? || readers_before!=sources(&repository,&["crates/sim/src","crates/content/src","crates/base/src"])? {return Err("source files changed while refreshing readers; repeat the refresh".into());}
    let compiler_sources=sources(&repository,&["crates/cardinal/src","crates/content/src","crates/base/src"])?;
    let mut value=serde_json::to_value(&catalogue)?;
    value.as_object_mut().ok_or("catalogue is not an object")?.insert("provenance".into(),json!({
        "raw_proof_blake3":blake3::hash(&raw).to_hex().to_string(),
        "raw_proof_bytes":raw.len(),
        "baseline_fingerprint_verified":actual,
        "legacy_identity_attached_after_review":legacy,
        "compatibility_review":if legacy {Some("The original proof did not capture a compiler hash. The reviewed subsequent Cardinal changes only preserve IO causes and classify IO failures; successful pack compilation and numeric resolution are unchanged. Exact serialized baseline identity was checked before attaching current frozen-source/compiler metadata. Perturbations were not recompiled during this refresh.")} else {None},
        "original_readers_reused":false,
        "reader_matcher_blake3":blake3::Hash::from(hash(&repository.join("crates/worldlab/src/tuning_catalogue.rs"))?).to_hex().to_string(),
        "compiler_sources_observed_at_refresh":compiler_sources,
        "reader_sources_observed_at_refresh":readers_before,
        "scope":"Static type-level evidence; not per-entity execution or causal reachability. Compiler outcomes are not measured world effects."
    }));
    let paths:BTreeSet<_>=catalogue.numbers.iter().map(|number|number.authored_path.as_str()).collect();
    std::fs::write(&output,serde_json::to_vec_pretty(&value)?)?;
    println!("baseline {actual}; refreshed {} numbers across {} authored files; {}",catalogue.numbers.len(),paths.len(),output.display());Ok(())
}
fn main() {if let Err(error)=run() {eprintln!("{error}");std::process::exit(1);}}
