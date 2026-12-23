//! What each hunting ground is held to be worth to someone training there, beside what its meetings pay.
//!
//! usage: training_ground RUN_DIR DAY LAST_FLOOR

use std::path::Path;
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let (Some(root), Some(day), Some(last)) = (args.get(1), args.get(2), args.get(3)) else { return Err("usage: training_ground RUN_DIR DAY LAST_FLOOR".into()); };
    let (day, last): (u32, u8) = (day.parse()?, last.parse()?);
    let world = storage::restore_day_for_timing(Path::new(root), day)?;
    let (content, tuning) = (&world.content, &world.content.tuning);
    let share = |gap: i32| tuning.xp_danger.iter().filter(|(least, _)| i32::from(*least) <= gap).map(|(_, share)| u32::from(*share)).next_back().unwrap_or(0);
    println!("floor place: danger as truth holds it, the mean danger of a meeting; for a person that many levels below the danger, share expected and share paid (permille)");
    for place in &content.locations {
        let floor = content.runtime.floor_of(place.id);
        let Some(table) = place.encounter_table.filter(|_| floor <= last && !content.is_retired(place.id)) else { continue; };
        let groups = &content.encounter_tables[table.index()].groups;
        let all: u32 = groups.iter().map(|group| u32::from(group.weight)).sum();
        let danger = |group: &a2_content::EncounterGroupDef| i32::from(content.monsters[group.monster.index()].level)
            + i32::from(group.count.saturating_sub(tuning.encounter_group_danger_after).min(tuning.encounter_group_danger_cap));
        let mut meetings: Vec<_> = groups.iter().map(|group| (danger(group), u32::from(group.weight))).collect();
        meetings.sort_unstable_by_key(|(danger, _)| std::cmp::Reverse(*danger));
        let mut seen = 0;
        let worst = meetings.iter().find(|(_, weight)| { seen += weight; seen * 10 >= all }).expect("a table has meetings").0;
        let mean = meetings.iter().map(|(danger, weight)| f64::from(*danger) * f64::from(*weight)).sum::<f64>() / f64::from(all);
        let paid = |level: i32| meetings.iter().map(|(danger, weight)| share(danger - level) * weight).sum::<u32>() / all;
        let row: Vec<_> = (0..=2).map(|above| format!("{:+}: {}/{}", above, share(-above), paid(worst + above))).collect();
        println!("{floor:3} {:28} {worst:3} {mean:5.1}  {}", place.name, row.join("  "));
    }
    Ok(())
}
