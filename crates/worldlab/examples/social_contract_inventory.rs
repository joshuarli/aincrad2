//! Print the effective compiled campaign contracts; never infer them from source text.
use std::path::Path;
use serde_json::json;
fn main()->Result<(),Box<dyn std::error::Error>> {
    let root=std::env::args().nth(1).unwrap_or_else(||"content".into());
    let content=a2_cardinal::compile(Path::new(&root))?;let raw=serde_json::to_value(&content)?;
    let fingerprint=content.fingerprint().iter().map(|byte|format!("{byte:02x}")).collect::<String>();
    let mut inventory=json!({"world_fingerprint":fingerprint,"protocol_version":a2_protocol::PROTOCOL_VERSION,"snapshot_format":a2_sim::world::SAVE_FORMAT,"pack_format":a2_content::PACK_FORMAT});
    for field in ["tuning","facts","nerve","nerve_entries","relationships","guilds","careers","verbs","considerations","world_physics","agent_scoring","leisure"] {if let Some(value)=raw.get(field) {inventory[field]=value.clone();}}
    inventory["channels"]=json!({"tell":"shared Turn/Act, evidence citations optional", "guide":"paid/public authored item with retained evidence", "guild_pool":"explicit member contribution and consultation", "gossip_facts_per_speaker":content.tuning.gossip_facts});
    println!("{}",serde_json::to_string_pretty(&inventory)?);Ok(())
}
