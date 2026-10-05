//! Browser entry points. The JS side lives in `web/packages/engine`.
//!
//! These bootstrap exports report the shared contract versions and verify
//! deterministic initialization across browser, native and WASI targets.

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn protocol_version() -> u32 {
    a2_protocol::PROTOCOL_VERSION
}

#[wasm_bindgen]
pub fn projection_version() -> u32 {
    a2_protocol::projection::PROJECTION_VERSION
}

/// World hash for a seed with an empty pack — used to cross-check the browser
/// build against native and wasip1 runs.
#[wasm_bindgen]
pub fn bootstrap_hash(seed: u32) -> String {
    let content = a2_content::Content::empty("bootstrap");
    a2_sim::world::hex(&a2_sim::World::new(&content,&a2_battle::BattlePack::default(),u64::from(seed)).hash())
}

/// World hash after `days` for a seed under a compiled world pack and the compiled
/// battle pack that travels beside it: the browser's check against native runs.
#[wasm_bindgen]
pub fn run_hash(seed: u32, content: &[u8], battle: &[u8], days: u32) -> Result<String, JsError> {
    let content = a2_content::Content::from_bytes(content).map_err(|error| JsError::new(&error.to_string()))?;
    let battle = a2_battle::BattlePack::from_bytes(battle).map_err(|error| JsError::new(&error.to_string()))?;
    if battle.bridge.is_none() { return Err(JsError::new("the battle pack declares no bridge: it cannot stand beside a world pack")); }
    let minutes = days.checked_mul(a2_base::time::MINUTES_PER_DAY).ok_or_else(|| JsError::new("day cap exceeds simulation time range"))?;
    let mut world = a2_sim::World::new(&content, &battle, u64::from(seed));
    world.run_until(a2_base::SimTime(minutes));
    world.finish_stalled();
    Ok(a2_sim::world::hex(&world.hash()))
}
