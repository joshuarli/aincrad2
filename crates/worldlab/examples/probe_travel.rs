//! The minutes any single travel leg costs across a whole recorded run.
//! Read-only: restores the saved world at the requested day, reads, writes nothing.
//!
//! usage: probe_travel RUN_DIR DAY

use std::path::Path;
use a2_content::runtime::ChronicleName;
use a2_worldlab::{storage, Result};
use serde_json::json;

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 { return Err("usage: probe_travel RUN_DIR DAY".into()); }
    let root = Path::new(&args[1]);
    let day: u32 = args[2].parse().map_err(|_| "day must be a number")?;
    let world = storage::restore_day_for_timing(root, day)?;
    world.validate_invariants()?;
    let content = &world.content;
    let mut legs: Vec<u32> = Vec::new();
    for event in world.chronicle.held(..) {
        let Some(name) = content.runtime.chronicle_name(event.kind) else { continue };
        if name != ChronicleName::TravelArrived { continue; }
        let Ok(minutes) = u32::try_from(event.value) else { continue };
        legs.push(minutes);
    }
    legs.sort_unstable();
    let n = legs.len();
    let mean = legs.iter().map(|&m| u64::from(m)).sum::<u64>() as f64 / n as f64;
    let pct = |p: f64| legs[((n - 1) as f64 * p) as usize];
    let report = json!({
        "day": day,
        "legs": n,
        "mean_minutes": mean,
        "p50": pct(0.50),
        "p90": pct(0.90),
        "p99": pct(0.99),
        "max": legs[n - 1],
        "legs_over_360": legs.iter().filter(|&&m| m > 360).count(),
        "legs_over_1440": legs.iter().filter(|&&m| m > 1440).count(),
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
