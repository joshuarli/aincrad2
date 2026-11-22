use std::path::Path;

use a2_base::ids::PlayerId;
use a2_worldlab::{Result, storage};
use serde_json::json;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let root = Path::new(&args[1]);
    let day: u32 = args[2].parse()?;
    let player = PlayerId(args[3].parse()?);
    let minutes: Vec<u32> = args[4..].iter().map(|minute| minute.parse()).collect::<std::result::Result<_, _>>()?;
    let world = storage::restore_day_for_timing(root, day)?;
    let mut rows = Vec::new();
    for event in world.chronicle.held(..) {
        if !event.actors.contains(&player) { continue; }
        let name = world.content.runtime.chronicle_name(event.kind);
        if minutes.iter().any(|minute| event.time.0.abs_diff(*minute) <= 120) || name == Some(a2_content::runtime::ChronicleName::LevelReached) {
            rows.push(json!([event.time, format!("{name:?}"), event.actors, event.location, event.value, event.commitment]));
        }
    }
    let p = &world.players[player.index()];
    println!("{}", json!({"player":player, "measured_at":world.time, "level_at_checkpoint":p.body.level, "events":rows}));
    Ok(())
}
