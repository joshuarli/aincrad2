//! What a floor waited for: a way up that nobody had found, or people strong enough for its boss. Asked of every saved day of a run.
//! A day counts as waiting for a way when the floor's boss could be met by enough ready people and some hidden way of its labyrinth is known to
//! nobody alive, and as waiting for people when every hidden way is known and too few are ready. Read-only.
//!
//! Also how a found way spreads: of those ready on the last day the floor stood, how many knew every hidden way, and how many had found one themselves or walked it.
//!
//! usage: waits RUN_DIR FIRST_DAY LAST_DAY

use std::path::Path;
use a2_content::{runtime::FactName, LocationKind};
use a2_worldlab::{storage, Result};

#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Default)]
struct Floor { number: u8, ways: usize, both: u32, way: u32, people: u32, open: u32, ready: usize, know_all: usize, walked_all: usize, best: i32, hardest: u16 }

impl Floor {
    fn say(&self) {
        println!("| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |", self.number, self.ways, self.both, self.way, self.people, self.open, self.ready, self.know_all, self.walked_all, self.best, self.hardest);
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, root, first, last] = args.as_slice() else { return Err("usage: waits RUN_DIR FIRST_DAY LAST_DAY".into()); };
    let (first, last): (u32, u32) = (first.parse()?, last.parse()?);
    println!("| Floor | Hidden ways | Days short of both | Days short of a way | Days short of people | Days short of neither | Ready | Of them know every way | Of them have it on their own map | Best searcher | Hardest way asks |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
    let mut at = Floor::default();
    for day in first..=last {
        let world = storage::restore_day_for_timing(Path::new(root), day)?;
        let content = &world.content;
        let route = content.runtime.fact(FactName::Route).expect("a world has routes");
        let searching = content.skills.iter().find(|skill| skill.name.eq_ignore_ascii_case("searching")).expect("a world has searching").id;
        let Some((floor, boss)) = content.floors.iter().filter_map(|floor| Some((floor, floor.boss?))).find(|(_, boss)| world.bosses[boss.index()].fallen.is_none()) else { break; };
        let deep = |place: a2_base::ids::LocationId| floor.locations.contains(&place) && matches!(content.locations[place.index()].kind, LocationKind::Labyrinth | LocationKind::Boss);
        let hidden: Vec<_> = content.edges.iter().filter(|edge| edge.hidden && !content.is_retired(edge.id) && deep(edge.from) && deep(edge.to)).collect();
        let living = || world.players.iter().filter(|player| player.is_alive());
        let knows = |player: &a2_sim::state::Player, edge: &a2_content::EdgeDef| player.map.has_way(edge.id) || player.beliefs.iter().any(|belief| belief.key.kind == route && belief.value > 0
            && [(edge.from, edge.to), (edge.to, edge.from)].iter().any(|(a, b)| belief.key.a == u32::from(a.0) && belief.key.b == u32::from(b.0)));
        let boss = &content.bosses[boss.index()];
        let ready: Vec<_> = living().filter(|player| u16::from(player.body.level) >= boss.raid_min_level).collect();
        let found = hidden.iter().all(|edge| living().any(|player| knows(player, edge)));
        if floor.number != at.number { if at.number > 0 { at.say(); } at = Floor { number: floor.number, ..Floor::default() }; }
        match (found, ready.len() >= usize::from(boss.raid_min_size)) { (false, false) => at.both += 1, (false, true) => at.way += 1, (true, false) => at.people += 1, (true, true) => at.open += 1 }
        at.ways = hidden.len();
        at.ready = ready.len();
        at.know_all = ready.iter().filter(|player| hidden.iter().all(|edge| knows(player, edge))).count();
        at.walked_all = ready.iter().filter(|player| hidden.iter().all(|edge| player.map.has_way(edge.id))).count();
        at.best = living().filter_map(|player| player.proficiency.get(&searching)).map(|skill| i32::from(skill.get())).max().unwrap_or(0);
        at.hardest = hidden.iter().map(|edge| edge.difficulty.saturating_sub(1000)).max().unwrap_or(0);
    }
    at.say();
    Ok(())
}
