use a2_base::rng::stream_key;
use a2_battle::{Doctrine, LifeState, Recorder, SideResult};
use a2_sim::{World, bridge::PARTY, instrumentation::Stage, world::hex};
use serde_json::{Value, json};

use crate::{Result, storage};

const DRAW_KEY: u64 = 20261120;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DrawCount(u16);

impl std::str::FromStr for DrawCount {
    type Err = &'static str;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        let draws = value.parse().map_err(|_| "expected 64–256 boss draws")?;
        if (64..=256).contains(&draws) { Ok(Self(draws)) } else { Err("expected 64–256 boss draws") }
    }
}

pub(crate) struct BossDraws {
    draws: DrawCount,
    first_fight: u32,
    counters: Vec<(u64, u64)>,
    deaths: usize,
}

fn passed(world: &World, boss: a2_base::ids::BossId) -> (u64, u64) {
    (world.tallies.boss(boss, Stage::BossAttempt).passed, world.tallies.boss(boss, Stage::BossWin).passed)
}

fn draw_seed(seed: u64, boss: u16, index: u16) -> u64 {
    stream_key(DRAW_KEY, seed, u64::from(boss), u64::from(index))
}

fn clear(won: bool, lord_alive: bool, lord_status: LifeState) -> bool {
    won && (!lord_alive || matches!(lord_status, LifeState::Active | LifeState::Downed))
}

fn classify(outcome: &a2_battle::Outcome, party: usize) -> Result<(bool, bool)> {
    let lord = outcome.carryover.get(party).ok_or("boss draw missing lord carryover")?;
    let won = outcome.carryover[..party].iter().any(|actor| actor.alive)
        && outcome.results.contains(&(PARTY, SideResult::Won));
    Ok((won, clear(won, lord.alive, lord.status)))
}

impl BossDraws {
    pub(crate) fn start(world: &World, draws: DrawCount) -> Self {
        Self { draws, first_fight: world.fight_count,
            counters: world.content.bosses.iter().map(|boss| passed(world, boss.id)).collect(),
            deaths: world.players.iter().filter(|player| !player.is_alive()).count() }
    }

    pub(crate) fn score(self, world: &World) -> Result<Value> {
        use a2_content::runtime::ChronicleName;

        let n = self.draws.0;
        let mut recorded = vec![(0, 0); self.counters.len()];
        let mut attempts = Vec::new();
        let mut clear_draws = 0_u64;
        let mut floor_win_draws = 0_u64;
        let mut floor_clear_draws = 0_u64;
        let mut actual_clears = 0_u64;
        let mut actual_progression = 0_u64;
        for fight in world.fights.iter().filter(|fight| fight.id.0 >= self.first_fight) {
            let Some(boss) = fight.boss else { continue; };
            if !fight.choices.is_empty() || !fight.boundaries.is_empty() {
                return Err(format!("boss fight {} is not a native autonomous fight", fight.id.0).into());
            }
            let actual = fight.resolve(&world.battle, Recorder::Off);
            if actual.state_digest != fight.digest {
                return Err(format!("boss fight {} has a different replay digest", fight.id.0).into());
            }
            let party = fight.players.len();
            let (actual_win, actual_clear) = classify(&actual, party)?;
            let cleared_in_world = fight.events.iter().filter_map(|id| world.chronicle.get(id.index()))
                .any(|event| world.content.runtime.chronicle_name(event.kind) == Some(ChronicleName::BossCleared));
            if actual_clear != cleared_in_world {
                return Err(format!("boss fight {} clear disagrees with native settlement", fight.id.0).into());
            }
            let counts = &mut recorded[boss.index()];
            counts.0 += 1;
            counts.1 += u64::from(actual_clear);
            let definition = &world.content.bosses[boss.index()];
            let floor = world.content.floors.iter().find(|floor| floor.boss == Some(boss)).map(|floor| floor.number);
            let progression = floor.is_some() && !definition.field;
            let mut setup = fight.setup.clone();
            let setup_blake3 = blake3::hash(&storage::encode(&setup)?).to_hex().to_string();
            let mut wins = 0_u16;
            let mut clears = 0_u16;
            let mut stalls = 0_u16;
            for index in 0..n {
                setup.seed = draw_seed(world.seed, boss.0, index);
                let outcome = a2_battle::resolve(&world.battle, &setup, &mut Doctrine::new(&world.battle), Recorder::Off);
                let (won, cleared) = classify(&outcome, party)?;
                wins += u16::from(won);
                clears += u16::from(cleared);
                stalls += u16::from(outcome.stalled);
            }
            clear_draws += u64::from(clears);
            actual_clears += u64::from(actual_clear);
            if progression {
                floor_win_draws += u64::from(wins);
                floor_clear_draws += u64::from(clears);
                actual_progression += u64::from(actual_clear);
            }
            attempts.push(json!({
                "fight": fight.id, "episode": fight.episode, "boss": boss, "field": definition.field,
                "floor": floor, "started": fight.started, "settled": fight.time, "players": fight.players,
                "setup_blake3": setup_blake3, "battle_seed": fight.setup.seed.to_string(),
                "original_digest": hex(&fight.digest), "actual_result": fight.result,
                "actual_win": actual_win, "actual_clear": actual_clear, "actual_stall": actual.stalled,
                "wins": wins, "clears": clears, "stalls": stalls,
                "p_win": f64::from(wins) / f64::from(n), "p_clear": f64::from(clears) / f64::from(n)
            }));
        }
        for boss in &world.content.bosses {
            let (attempts, clears) = passed(world, boss.id);
            let (prior_attempts, prior_clears) = self.counters[boss.id.index()];
            let (recorded_attempts, recorded_clears) = recorded[boss.id.index()];
            if attempts.checked_sub(prior_attempts) != Some(recorded_attempts)
                || clears.checked_sub(prior_clears) != Some(recorded_clears) {
                return Err(format!("boss {} native counters do not match scored fights", boss.id.0).into());
            }
        }
        let deaths = world.players.iter().filter(|player| !player.is_alive()).count()
            .checked_sub(self.deaths).ok_or("boss-draw window death count decreased")?;
        Ok(json!({
            "draws_per_attempt": n, "key": DRAW_KEY, "draw_key_fields": ["key", "world_seed", "boss_id", "draw_index"],
            "scope": "Conditional on exact encountered setups on the realized world path; later trajectories are not marginalized. Repeated attempts contribute separately.",
            "actual_clears": actual_clears, "actual_floor_progression": actual_progression, "actual_world_deaths": deaths,
            "clear_draws": clear_draws, "floor_win_draws": floor_win_draws, "floor_clear_draws": floor_clear_draws,
            "expected_clears": clear_draws as f64 / f64::from(n),
            "p_win_weighted_progression": floor_win_draws as f64 / f64::from(n),
            "p_clear_weighted_progression": floor_clear_draws as f64 / f64::from(n),
            "attempts": attempts
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_draw_keys_ignore_arm_and_attempt_timing() {
        let seq = (0..256).map(|i| draw_seed(60951, 20, i)).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(seq.len(), 256);
        assert_ne!(draw_seed(60951, 20, 0), draw_seed(60952, 20, 0));
        assert_ne!(draw_seed(60951, 20, 0), draw_seed(60951, 21, 0));
        assert!("63".parse::<DrawCount>().is_err());
        assert!("64".parse::<DrawCount>().is_ok());
        assert!("256".parse::<DrawCount>().is_ok());
        assert!("257".parse::<DrawCount>().is_err());
    }

    #[test]
    fn side_victory_does_not_clear_an_escaped_lord() {
        assert!(!clear(true, true, LifeState::Fled));
        assert!(!clear(false, false, LifeState::Dead));
        assert!(clear(true, true, LifeState::Downed));
        assert!(clear(true, false, LifeState::Dead));
    }
}
