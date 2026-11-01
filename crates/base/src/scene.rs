//! Scene geometry shared by compiled content, world state and the controller contract.

use serde::{Deserialize, Serialize};

use crate::SimInstant;

/// A tile on a scene's grid. The origin is the north-west corner.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct TilePoint {
    pub x: u16,
    pub y: u16,
}

impl TilePoint {
    pub const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }

    pub fn offset(self, dx: i32, dy: i32) -> Option<Self> {
        let x = i64::from(self.x).checked_add(i64::from(dx))?;
        let y = i64::from(self.y).checked_add(i64::from(dy))?;
        Some(Self { x: u16::try_from(x).ok()?, y: u16::try_from(y).ok()? })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Facing {
    North,
    East,
    South,
    West,
}

impl Facing {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "north" => Self::North,
            "east" => Self::East,
            "south" => Self::South,
            "west" => Self::West,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }

    /// The grid step this facing takes.
    pub const fn step(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
        }
    }

    /// The facing of a single grid step, or none for a still or diagonal pair.
    pub fn between(from: TilePoint, to: TilePoint) -> Option<Self> {
        let dx = i64::from(to.x) - i64::from(from.x);
        let dy = i64::from(to.y) - i64::from(from.y);
        Some(match (dx, dy) {
            (0, -1) => Self::North,
            (1, 0) => Self::East,
            (0, 1) => Self::South,
            (-1, 0) => Self::West,
            _ => return None,
        })
    }
}

/// One captured walk: the whole remaining path, when it began, when it arrives and which
/// movement of this actor it is. The first path tile is where the actor stood when the
/// segment began.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneMotion {
    pub path: Vec<TilePoint>,
    pub started: SimInstant,
    pub arrival: SimInstant,
    pub generation: u32,
}

impl SceneMotion {
    pub fn steps(&self) -> usize {
        self.path.len().saturating_sub(1)
    }

    /// The tile reached at `at`, by integer millisecond arithmetic.
    pub fn position_at(&self, at: SimInstant) -> TilePoint {
        let steps = self.steps();
        let Some(first) = self.path.first().copied() else { return TilePoint::new(0, 0); };
        if steps == 0 || at <= self.started {
            return first;
        }
        let last = self.path[steps];
        if at >= self.arrival {
            return last;
        }
        let total = self.arrival.millis_since(self.started);
        if total == 0 {
            return last;
        }
        let elapsed = at.millis_since(self.started);
        let index = u64::try_from(steps).expect("path length fits").saturating_mul(elapsed) / total;
        self.path[usize::try_from(index).expect("step index fits").min(steps)]
    }

    /// Which way the next step faces, or none at the end of the segment.
    pub fn facing_at(&self, at: SimInstant) -> Option<Facing> {
        let steps = self.steps();
        if steps == 0 || at >= self.arrival {
            return None;
        }
        let total = self.arrival.millis_since(self.started);
        if total == 0 {
            return None;
        }
        let elapsed = at.millis_since(self.started);
        let index = usize::try_from(u64::try_from(steps).expect("path length fits").saturating_mul(elapsed) / total)
            .expect("step index fits")
            .min(steps - 1);
        Facing::between(self.path[index], self.path[index + 1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimTime;

    fn motion(path: &[(u16, u16)], started: u32, step: u32) -> SceneMotion {
        let path: Vec<TilePoint> = path.iter().map(|&(x, y)| TilePoint::new(x, y)).collect();
        let started = SimInstant::new(SimTime::ZERO, u16::try_from(started).unwrap()).unwrap();
        let arrival = started.checked_add_millis(step * u32::try_from(path.len() - 1).unwrap()).unwrap();
        SceneMotion { path, started, arrival, generation: 1 }
    }

    #[test]
    fn a_motion_reaches_each_tile_at_its_share_of_the_interval() {
        let walk = motion(&[(0, 0), (1, 0), (2, 0)], 0, 250);
        assert_eq!(walk.position_at(walk.started), TilePoint::new(0, 0));
        assert_eq!(walk.position_at(SimInstant::new(SimTime::ZERO, 249).unwrap()), TilePoint::new(0, 0));
        assert_eq!(walk.position_at(SimInstant::new(SimTime::ZERO, 250).unwrap()), TilePoint::new(1, 0));
        assert_eq!(walk.position_at(SimInstant::new(SimTime::ZERO, 499).unwrap()), TilePoint::new(1, 0));
        assert_eq!(walk.position_at(SimInstant::new(SimTime::ZERO, 500).unwrap()), TilePoint::new(2, 0));
        assert_eq!(walk.position_at(walk.arrival), TilePoint::new(2, 0));
        assert_eq!(walk.facing_at(SimInstant::new(SimTime::ZERO, 400).unwrap()), Some(Facing::East));
        assert_eq!(walk.facing_at(walk.arrival), None);
    }

    #[test]
    fn a_facing_is_only_a_single_grid_step() {
        assert_eq!(Facing::between(TilePoint::new(3, 3), TilePoint::new(3, 2)), Some(Facing::North));
        assert_eq!(Facing::between(TilePoint::new(3, 3), TilePoint::new(4, 3)), Some(Facing::East));
        assert_eq!(Facing::between(TilePoint::new(3, 3), TilePoint::new(3, 4)), Some(Facing::South));
        assert_eq!(Facing::between(TilePoint::new(3, 3), TilePoint::new(2, 3)), Some(Facing::West));
        assert_eq!(Facing::between(TilePoint::new(3, 3), TilePoint::new(3, 3)), None);
        assert_eq!(Facing::between(TilePoint::new(3, 3), TilePoint::new(4, 4)), None);
    }
}
