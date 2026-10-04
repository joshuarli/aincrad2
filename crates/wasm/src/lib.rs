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
    a2_sim::world::hex(&a2_sim::World::new(&content, u64::from(seed)).hash())
}
