use super::{Digest,RunStatus};
use crate::{BatchRow,RunOptions,ScreenMetrics,json_seed};
use a2_worldlab::Result;
use serde::{Deserialize,Serialize};
use std::fs;
use std::path::{Path,PathBuf};
use a2_sim::world::ChronicleKeeping;

#[derive(Debug)]
pub(crate) struct InvalidState(pub(crate) String);
impl std::fmt::Display for InvalidState {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {f.write_str(&self.0)}
}
impl std::error::Error for InvalidState {}

#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    metrics:ScreenMetrics,
    format:u32,
    #[serde(with="json_seed::many")]
    seeds:Vec<u64>,
    release_id:Digest,
    runtime_binary_digest:Digest,
    day_cap:u32,
    seal_after_days:Option<u32>,
    barrier:bool,
    requested_workers:Option<std::num::NonZeroUsize>,
    profile_digest:Option<Digest>,
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    request:Digest,
    #[serde(with="json_seed")]
    seed:u64,
    outcome:RunStatus,
}

pub(crate) struct Screen<'a> {root:&'a Path,digest:Digest,seeds:Vec<u64>,pub(crate) metrics:ScreenMetrics}
impl<'a> Screen<'a> {
    pub(crate) fn freeze(root:&'a Path,seeds:&[u64],options:&RunOptions,release:&a2_release::LoadedRelease,metrics:ScreenMetrics)->Result<Self> {
        let mut binary=blake3::Hasher::new();
        binary.update_reader(fs::File::open(std::env::current_exe()?)?)?;
        let requested_workers=match std::env::var("A2_WORKERS") {
            Ok(value)=>Some(value.parse().map_err(|_|"A2_WORKERS must be a positive integer")?),
            Err(std::env::VarError::NotPresent)=>None,
            Err(error)=>return Err(error.into()),
        };
        let request=Request {
            format:1,metrics,seeds:seeds.to_vec(),release_id:release.id(),
            runtime_binary_digest:Digest::from(*binary.finalize().as_bytes()),requested_workers,
            day_cap:options.day_cap,barrier:options.barrier,profile_digest:options.profile_digest,
            seal_after_days:match options.chronicle {ChronicleKeeping::Whole=>None,ChronicleKeeping::Seal {days}=>Some(days)},
        };
        Self::start(root,request)
    }

    fn start(root:&'a Path,request:Request)->Result<Self> {
        let digest=super::identity(b"aincrad2-screen-v1\0",&request)?;
        crate::new_output_root(root)?;
        super::write_json(&root.join("request.json"),&serde_json::json!({"digest":digest,"resolved":request}))?;
        Ok(Self {root,digest,seeds:request.seeds,metrics:request.metrics})
    }

    fn path(&self,seed:u64)->PathBuf {self.root.join(format!("seed-{seed}.json"))}

    pub(crate) fn publish(&self,seed:u64,result:Result<(BatchRow,String)>)->Result<(BatchRow,String)> {
        let (row,message)=match result.and_then(|(mut row,message)|match row.invariant_error.take() {
            None=>Ok((row,message)),
            Some(reason)=>Err(InvalidState(reason).into()),
        }) {
            Ok(pair)=>pair,
            Err(error)=>{
                let reason=error.to_string();
                let outcome=if error.is::<InvalidState>() {RunStatus::Invalid {reason}} else {RunStatus::Error {reason}};
                super::write_json(&self.path(seed),&Record {request:self.digest,seed,outcome})?;
                return Err(error);
            }
        };
        super::write_json(&self.path(seed),&Record {request:self.digest,seed,outcome:RunStatus::Valid {row}})?;
        Ok((self.read(seed)?,message))
    }

    fn read(&self,seed:u64)->Result<BatchRow> {
        let record:Record=super::read_json(&self.path(seed))?;
        if record.request!=self.digest||record.seed!=seed {return Err(format!("seed {seed}: screen identity mismatch").into());}
        match record.outcome {
            RunStatus::Valid {row} if row.seed==seed&&row.invariant_error.is_none()=>Ok(row),
            RunStatus::Invalid {reason}|RunStatus::Error {reason}=>Err(format!("seed {seed}: {reason}").into()),
            _=>Err(format!("seed {seed}: invalid screen result").into()),
        }
    }

    pub(crate) fn complete(&self,rows:&[BatchRow])->Result<()> {
        if !rows.iter().map(|row|row.seed).eq(self.seeds.iter().copied()) {return Err("screen rows differ from requested seeds".into());}
        super::write_json(&self.root.join("complete.json"),&serde_json::json!({"request":self.digest,"valid":rows.len()}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_analysis::metrics::Metrics;

    #[test]
    fn failed_and_interrupted_screen_keeps_the_original_denominator() {
        let root=std::env::temp_dir().join(format!("a2-partial-screen-{}",std::process::id()));
        let request=Request {
            format:1,metrics:ScreenMetrics::Full,seeds:vec![u64::MAX,2,3,4],release_id:Digest::of(b"release"),
            runtime_binary_digest:Digest::of(b"binary"),day_cap:2,seal_after_days:None,barrier:false,profile_digest:None,requested_workers:None,
        };
        let screen=Screen::start(&root,request).unwrap();
        let row=BatchRow {
            seed:u64::MAX,metrics:Metrics {values:[("deaths".into(),3)].into_iter().collect(),unavailable:Vec::new()},
            patterns:Vec::new(),elapsed_micros:5,final_hash:Digest::of(b"world").hex(),invariant_error:None,peak_state_bytes:8,
        };
        screen.publish(u64::MAX,Ok((row,String::new()))).unwrap();
        assert!(screen.publish(2,Err("worker failed".into())).is_err());
        assert!(screen.publish(3,Err(InvalidState("bad world".into()).into())).is_err());
        fs::write(screen.path(4).with_extension("json.tmp"),b"{").unwrap();
        let frozen:serde_json::Value=crate::release_experiments::read_json(&root.join("request.json")).unwrap();
        assert_eq!(frozen["resolved"]["seeds"],serde_json::json!([u64::MAX.to_string(),"2","3","4"]));
        let retained=screen.read(u64::MAX).unwrap();
        assert_eq!(retained.metrics.values["deaths"],3);
        let record=|seed|crate::release_experiments::read_json::<Record>(&screen.path(seed)).unwrap().outcome;
        assert!(matches!(record(2),RunStatus::Error {reason} if reason=="worker failed"));
        assert!(matches!(record(3),RunStatus::Invalid {reason} if reason=="bad world"));
        assert!(screen.read(4).is_err()&&!screen.path(4).exists());
        assert!(screen.complete(&[retained]).is_err());
        for name in ["complete.json","metrics.json","metrics.csv"] {assert!(!root.join(name).exists(),"{name}");}
        let other=Screen {digest:Digest::of(b"different"),..screen};
        assert!(other.read(u64::MAX).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
