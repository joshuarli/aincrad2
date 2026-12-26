//! Who is ready for the next boss, and where from: the people who come to the level it asks, those of them who die,
//! and those whom a harder boss leaves behind, with how each band of levels below it grows and dies.

use a2_sim::World;

/// The least gap to the ask each band starts at: ready, one or two short, three to five, six to nine, and further.
const BANDS: [(i32, &str); 5] = [(0, "ready"), (-2, "short-1-2"), (-5, "short-3-5"), (-9, "short-6-9"), (i32::MIN, "short-10-up")];

/// What the next boss asks and what level each living person is at.
pub struct Census { ask: u16, levels: Vec<Option<u8>> }

impl Census {
    pub fn of(world: &World) -> Self {
        let ask = world.content.runtime.boss_order().iter().find(|id| world.bosses[id.index()].fallen.is_none())
            .map_or(0, |id| world.content.bosses[id.index()].raid_min_level);
        Self { ask, levels: world.players.iter().map(|player| player.is_alive().then_some(player.body.level)).collect() }
    }

    /// How many are ready.
    pub fn stock(&self) -> usize { self.levels.iter().flatten().filter(|level| u16::from(**level) >= self.ask).count() }

    /// What happened to everyone between this census and a `later` one of the same world.
    pub fn flow(&self, later: &Self) -> serde_json::Value {
        let (mut became, mut died, mut fell_behind) = (0, 0, 0);
        let mut bands = [(0_u32, 0_i32, 0_u32); BANDS.len()];
        for (index, level) in self.levels.iter().enumerate().filter_map(|(index, level)| Some((index, (*level)?))) {
            let now = later.levels[index];
            let ready = u16::from(level) >= self.ask;
            let gap = i32::from(level) - i32::from(self.ask);
            let band = &mut bands[BANDS.iter().position(|(least, _)| gap >= *least).expect("the last band takes everyone")];
            band.0 += 1;
            match now {
                None => { band.2 += 1; died += usize::from(ready); }
                Some(now) => {
                    band.1 += i32::from(now) - i32::from(level);
                    became += usize::from(!ready && u16::from(now) >= self.ask);
                    fell_behind += usize::from(u16::from(now) >= self.ask && u16::from(now) < later.ask);
                }
            }
        }
        assert_eq!(self.stock() + became, later.stock() + died + fell_behind, "everyone ready came from somewhere and went somewhere");
        let bands: serde_json::Map<_, _> = BANDS.iter().zip(bands).map(|((_, name), (people, levels, deaths))| {
            ((*name).to_owned(), serde_json::json!({"people": people, "levels": levels, "deaths": deaths}))
        }).collect();
        serde_json::json!({"ask": later.ask, "stock": later.stock(), "became": became, "died": died, "fell_behind": fell_behind, "bands": bands})
    }
}

#[cfg(test)]
mod tests {
    use super::Census;

    #[test]
    fn everyone_who_stops_being_ready_died_or_was_left_behind() {
        let before = Census { ask: 10, levels: vec![Some(10), Some(11), Some(12), Some(9), Some(4), None] };
        let after = Census { ask: 12, levels: vec![Some(10), None, Some(12), Some(12), Some(5), None] };
        let flow = before.flow(&after);
        assert_eq!((&flow["ask"], &flow["stock"]), (&12.into(), &2.into()));
        assert_eq!((&flow["became"], &flow["died"], &flow["fell_behind"]), (&1.into(), &1.into(), &1.into()));
        assert_eq!(flow["bands"]["ready"], serde_json::json!({"people": 3, "levels": 0, "deaths": 1}));
        assert_eq!(flow["bands"]["short-1-2"], serde_json::json!({"people": 1, "levels": 3, "deaths": 0}));
        assert_eq!(flow["bands"]["short-6-9"], serde_json::json!({"people": 1, "levels": 1, "deaths": 0}));
    }
}
