//! The flow of people ready for the next boss between the saved days of a run.
//!
//! usage: ready_flow RUN_DIR DAY DAY...

use std::path::Path;
use a2_worldlab::{ready::Census, storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let Some((root, days)) = args.get(1).zip(args.get(2..)).filter(|(_, days)| days.len() > 1) else { return Err("usage: ready_flow RUN_DIR DAY DAY...".into()); };
    let mut before: Option<(u32, Census)> = None;
    for day in days {
        let day: u32 = day.parse()?;
        let now = Census::of(&storage::restore_day_for_timing(Path::new(root), day)?);
        if let Some((from, before)) = &before { println!("{from} to {day}: {}", before.flow(&now)); }
        before = Some((day, now));
    }
    Ok(())
}
