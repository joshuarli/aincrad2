use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use a2_base::ids::*;

use crate::Content;

/// The largest scene side the compiled format accepts, so a malformed pack cannot
/// reserve an unbounded tile table.
pub const MAX_SCENE_SIDE: u16 = 256;
pub const MAX_SCENE_TILES: usize = MAX_SCENE_SIDE as usize * MAX_SCENE_SIDE as usize;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct TilePoint {
    pub x: u16,
    pub y: u16,
}

impl TilePoint {
    pub const fn new(x: u16, y: u16) -> Self {
        Self { x, y }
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
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tile {
    Floor,
    Grass,
    Wall,
    Roof,
    Door,
    Gate,
    Water,
    Stall,
    Workstation,
    Table,
    Bed,
    Tree,
}

impl Tile {
    pub const ALL: [Tile; 12] = [
        Tile::Floor,
        Tile::Grass,
        Tile::Wall,
        Tile::Roof,
        Tile::Door,
        Tile::Gate,
        Tile::Water,
        Tile::Stall,
        Tile::Workstation,
        Tile::Table,
        Tile::Bed,
        Tile::Tree,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Tile::Floor => "floor",
            Tile::Grass => "grass",
            Tile::Wall => "wall",
            Tile::Roof => "roof",
            Tile::Door => "door",
            Tile::Gate => "gate",
            Tile::Water => "water",
            Tile::Stall => "stall",
            Tile::Workstation => "workstation",
            Tile::Table => "table",
            Tile::Bed => "bed",
            Tile::Tree => "tree",
        }
    }

    pub const fn code(self) -> u8 {
        match self {
            Tile::Floor => 0,
            Tile::Grass => 1,
            Tile::Wall => 2,
            Tile::Roof => 3,
            Tile::Door => 4,
            Tile::Gate => 5,
            Tile::Water => 6,
            Tile::Stall => 7,
            Tile::Workstation => 8,
            Tile::Table => 9,
            Tile::Bed => 10,
            Tile::Tree => 11,
        }
    }

    pub const fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0 => Tile::Floor,
            1 => Tile::Grass,
            2 => Tile::Wall,
            3 => Tile::Roof,
            4 => Tile::Door,
            5 => Tile::Gate,
            6 => Tile::Water,
            7 => Tile::Stall,
            8 => Tile::Workstation,
            9 => Tile::Table,
            10 => Tile::Bed,
            11 => Tile::Tree,
            _ => return None,
        })
    }

    pub const fn parse_char(code: char) -> Option<Self> {
        Some(match code {
            '.' => Tile::Floor,
            ',' => Tile::Grass,
            '#' => Tile::Wall,
            '=' => Tile::Roof,
            '+' => Tile::Door,
            'G' => Tile::Gate,
            '~' => Tile::Water,
            's' => Tile::Stall,
            'w' => Tile::Workstation,
            't' => Tile::Table,
            'b' => Tile::Bed,
            'T' => Tile::Tree,
            _ => return None,
        })
    }

    pub const fn walkable(self) -> bool {
        matches!(self, Tile::Floor | Tile::Grass | Tile::Door | Tile::Gate)
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneSpawn {
    pub name: String,
    pub at: TilePoint,
    pub facing: Facing,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnchorKind {
    Vendor,
    Smith,
    Tavern,
    Inn,
    Quest,
    Dwelling,
}

impl AnchorKind {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "vendor" => Self::Vendor,
            "smith" => Self::Smith,
            "tavern" => Self::Tavern,
            "inn" => Self::Inn,
            "quest" => Self::Quest,
            "dwelling" => Self::Dwelling,
            _ => return None,
        })
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Vendor => "vendor",
            Self::Smith => "smith",
            Self::Tavern => "tavern",
            Self::Inn => "inn",
            Self::Quest => "quest",
            Self::Dwelling => "dwelling",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnchorTarget {
    Vendor(VendorId),
    Location(LocationId),
    Quest(QuestId),
    Dwelling(DwellingId),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneAnchor {
    pub name: String,
    pub kind: AnchorKind,
    pub target: AnchorTarget,
    pub label: Option<String>,
    pub at: TilePoint,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneExit {
    pub edge: EdgeId,
    pub to: LocationId,
    pub at: TilePoint,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneDef {
    pub id: SceneId,
    pub location: LocationId,
    pub revision: u16,
    pub width: u16,
    pub height: u16,
    pub tiles: Vec<Tile>,
    pub map_digest: [u8; 32],
    pub spawns: Vec<SceneSpawn>,
    pub anchors: Vec<SceneAnchor>,
    pub exits: Vec<SceneExit>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneSpawnDescription {
    pub name: String,
    pub at: TilePoint,
    pub facing: Facing,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneAnchorDescription {
    pub name: String,
    pub kind: AnchorKind,
    pub label: String,
    pub target: String,
    pub at: TilePoint,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneExitDescription {
    pub edge: EdgeId,
    pub to: LocationId,
    pub to_name: String,
    pub at: TilePoint,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SceneDescription {
    pub scene: SceneId,
    pub location: LocationId,
    pub location_name: String,
    pub revision: u16,
    pub width: u16,
    pub height: u16,
    pub map_digest: String,
    pub tiles: Vec<String>,
    pub spawns: Vec<SceneSpawnDescription>,
    pub anchors: Vec<SceneAnchorDescription>,
    pub exits: Vec<SceneExitDescription>,
}

impl SceneDef {
    pub fn computed_map_digest(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"a2-scene-map-v1");
        hasher.update(&self.width.to_le_bytes());
        hasher.update(&self.height.to_le_bytes());
        for tile in &self.tiles {
            hasher.update(&[tile.code()]);
        }
        *hasher.finalize().as_bytes()
    }

    pub fn map_hex(&self) -> String {
        let mut text = String::with_capacity(64);
        for byte in self.map_digest {
            use std::fmt::Write;
            write!(text, "{byte:02x}").expect("writing to a String cannot fail");
        }
        text
    }

    pub fn contains(&self, point: TilePoint) -> bool {
        point.x < self.width && point.y < self.height
    }

    pub fn tile(&self, point: TilePoint) -> Option<Tile> {
        if !self.contains(point) {
            return None;
        }
        self.tiles.get(usize::from(point.y) * usize::from(self.width) + usize::from(point.x)).copied()
    }

    pub fn walkable(&self, point: TilePoint) -> bool {
        self.tile(point).is_some_and(Tile::walkable)
    }

    pub fn path(&self, from: TilePoint, to: TilePoint) -> Option<Vec<TilePoint>> {
        if !self.contains(from) || !self.contains(to) || !self.walkable(from) || !self.walkable(to) {
            return None;
        }
        if from == to {
            return Some(vec![from]);
        }
        let width = usize::from(self.width);
        let mut distance = vec![u32::MAX; self.tiles.len()];
        let mut parent = vec![None; self.tiles.len()];
        let index = |point: TilePoint| usize::from(point.y) * width + usize::from(point.x);
        distance[index(from)] = 0;
        let mut frontier = BTreeSet::from([(from.y, from.x)]);
        while !frontier.is_empty() {
            let mut next = BTreeSet::new();
            for &(y, x) in &frontier {
                let current = TilePoint::new(x, y);
                if current == to {
                    let mut path = vec![to];
                    let mut cursor = to;
                    while cursor != from {
                        cursor = parent[index(cursor)]?;
                        path.push(cursor);
                    }
                    path.reverse();
                    return Some(path);
                }
                let candidate = [
                    (Some(x), y.checked_sub(1)),
                    (x.checked_add(1), Some(y)),
                    (Some(x), y.checked_add(1)),
                    (x.checked_sub(1), Some(y)),
                ];
                for (nx, ny) in candidate {
                    let (Some(nx), Some(ny)) = (nx, ny) else { continue };
                    let point = TilePoint::new(nx, ny);
                    if !self.walkable(point) {
                        continue;
                    }
                    let at = index(point);
                    if distance[at] != u32::MAX {
                        continue;
                    }
                    distance[at] = distance[index(current)] + 1;
                    parent[at] = Some(current);
                    next.insert((ny, nx));
                }
            }
            frontier = next;
        }
        None
    }

    pub fn validate_geometry(&self) -> Result<(), String> {
        if self.revision == 0 {
            return Err("scene revision must be positive".into());
        }
        if self.width == 0 || self.height == 0 || self.width > MAX_SCENE_SIDE || self.height > MAX_SCENE_SIDE {
            return Err(format!("scene dimensions must be within 1..={MAX_SCENE_SIDE}"));
        }
        let cells = usize::from(self.width) * usize::from(self.height);
        if self.tiles.len() != cells {
            return Err(format!("scene has {} tiles for {cells} cells", self.tiles.len()));
        }
        if self.map_digest != self.computed_map_digest() {
            return Err("scene map digest does not match its geometry".into());
        }
        if self.spawns.is_empty() {
            return Err("scene requires at least one spawn".into());
        }
        let mut names = BTreeSet::new();
        for spawn in &self.spawns {
            if spawn.name.trim().is_empty() {
                return Err("scene spawn requires a nonempty name".into());
            }
            if !names.insert(spawn.name.as_str()) {
                return Err(format!("duplicate scene spawn {}", spawn.name));
            }
            if !self.walkable(spawn.at) {
                return Err(format!("scene spawn {} is outside the scene or on a blocked tile", spawn.name));
            }
        }
        let mut names = BTreeSet::new();
        for anchor in &self.anchors {
            if anchor.name.trim().is_empty() {
                return Err("scene anchor requires a nonempty name".into());
            }
            if !names.insert(anchor.name.as_str()) {
                return Err(format!("duplicate scene anchor {}", anchor.name));
            }
            if !self.walkable(anchor.at) {
                return Err(format!("scene anchor {} is outside the scene or on a blocked tile", anchor.name));
            }
        }
        for exit in &self.exits {
            if !self.walkable(exit.at) || !(exit.at.x == 0 || exit.at.y == 0 || exit.at.x + 1 == self.width || exit.at.y + 1 == self.height) {
                return Err("scene exit must be a walkable boundary tile".into());
            }
        }
        let start = self.spawns[0].at;
        for point in self.spawns.iter().map(|spawn| spawn.at).chain(self.anchors.iter().map(|anchor| anchor.at)).chain(self.exits.iter().map(|exit| exit.at)) {
            if self.path(start, point).is_none() {
                return Err(format!("scene target at {},{} is unreachable from the first spawn", point.x, point.y));
            }
        }
        Ok(())
    }

    pub fn validate_targets(&self, content: &Content) -> Result<(), String> {
        for anchor in &self.anchors {
            match (anchor.kind, anchor.target) {
                (AnchorKind::Vendor, AnchorTarget::Vendor(id)) | (AnchorKind::Smith, AnchorTarget::Vendor(id)) => {
                    let vendor = content.vendors.get(id.index()).ok_or("scene anchor names a missing vendor")?;
                    if vendor.location != self.location {
                        return Err(format!("scene anchor {} names a vendor outside this location", anchor.name));
                    }
                    if (anchor.kind == AnchorKind::Smith) != vendor.smith {
                        return Err(format!("scene anchor {} does not match the vendor's smith flag", anchor.name));
                    }
                }
                (AnchorKind::Tavern | AnchorKind::Inn, AnchorTarget::Location(id)) => {
                    if id != self.location {
                        return Err(format!("scene anchor {} names a tavern outside this location", anchor.name));
                    }
                    let town = content.towns.iter().find(|town| town.location == id).ok_or("scene anchor names a location without a tavern")?;
                    if anchor.kind == AnchorKind::Inn && town.rooms == 0 {
                        return Err(format!("scene anchor {} names an inn with no rooms", anchor.name));
                    }
                }
                (AnchorKind::Quest, AnchorTarget::Quest(id)) => {
                    let quest = content.quests.get(id.index()).ok_or("scene anchor names a missing quest")?;
                    if quest.location != self.location {
                        return Err(format!("scene anchor {} names a quest outside this location", anchor.name));
                    }
                }
                (AnchorKind::Dwelling, AnchorTarget::Dwelling(id)) => {
                    let dwelling = content.dwellings.get(id.index()).ok_or("scene anchor names a missing dwelling")?;
                    if dwelling.location != self.location {
                        return Err(format!("scene anchor {} names a dwelling outside this location", anchor.name));
                    }
                }
                _ => return Err(format!("scene anchor {} has a target of the wrong kind", anchor.name)),
            }
        }
        for exit in &self.exits {
            let edge = content.edges.get(exit.edge.index()).ok_or("scene exit names a missing route")?;
            let connected = (edge.from == self.location && edge.to == exit.to) || (edge.to == self.location && edge.from == exit.to);
            if !connected || exit.to == self.location {
                return Err("scene exit must name a route that leaves this location for its destination".into());
            }
        }
        Ok(())
    }

    pub fn description(&self, content: &Content) -> Result<SceneDescription, String> {
        let location = content.locations.get(self.location.index()).ok_or("scene names a missing location")?;
        let anchors = self.anchors.iter().map(|anchor| {
            let (label, target) = match anchor.target {
                AnchorTarget::Vendor(id) => {
                    let vendor = content.vendors.get(id.index()).ok_or("scene anchor names a missing vendor")?;
                    (vendor.name.clone(), vendor.name.clone())
                }
                AnchorTarget::Location(id) => {
                    let town = content.towns.iter().find(|town| town.location == id && id == self.location).ok_or("scene anchor names a location without a tavern")?;
                    (town.tavern.clone(), location.name.clone())
                }
                AnchorTarget::Quest(id) => {
                    let quest = content.quests.get(id.index()).ok_or("scene anchor names a missing quest")?;
                    (quest.name.clone(), quest.name.clone())
                }
                AnchorTarget::Dwelling(id) => {
                    let dwelling = content.dwellings.get(id.index()).ok_or("scene anchor names a missing dwelling")?;
                    (dwelling.name.clone(), dwelling.name.clone())
                }
            };
            Ok(SceneAnchorDescription { name: anchor.name.clone(), kind: anchor.kind, label: anchor.label.clone().unwrap_or(label), target, at: anchor.at })
        }).collect::<Result<Vec<_>, String>>()?;
        let exits = self.exits.iter().map(|exit| {
            let destination = content.locations.get(exit.to.index()).ok_or("scene exit names a missing location")?;
            Ok(SceneExitDescription { edge: exit.edge, to: exit.to, to_name: destination.name.clone(), at: exit.at })
        }).collect::<Result<Vec<_>, String>>()?;
        Ok(SceneDescription {
            scene: self.id,
            location: self.location,
            location_name: location.name.clone(),
            revision: self.revision,
            width: self.width,
            height: self.height,
            map_digest: self.map_hex(),
            tiles: self.tiles.iter().map(|tile| tile.name().to_owned()).collect(),
            spawns: self.spawns.iter().map(|spawn| SceneSpawnDescription { name: spawn.name.clone(), at: spawn.at, facing: spawn.facing }).collect(),
            anchors,
            exits,
        })
    }
}

impl Content {
    pub fn scene_at(&self, location: LocationId) -> Option<&SceneDef> {
        self.scenes.iter().find(|scene| scene.location == location)
    }

    pub(crate) fn validate_scenes(&self) -> Result<(), String> {
        let mut locations = BTreeSet::new();
        for scene in &self.scenes {
            if !locations.insert(scene.location) {
                return Err("a location has more than one scene".into());
            }
            if self.locations.get(scene.location.index()).is_none() {
                return Err("scene names a missing location".into());
            }
            scene.validate_geometry()?;
            scene.validate_targets(self)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(width: u16, height: u16) -> SceneDef {
        SceneDef {
            id: SceneId(0),
            location: LocationId(0),
            revision: 1,
            width,
            height,
            tiles: vec![Tile::Floor; usize::from(width) * usize::from(height)],
            map_digest: [0; 32],
            spawns: vec![SceneSpawn { name: "start".into(), at: TilePoint::new(0, 0), facing: Facing::North }],
            anchors: Vec::new(),
            exits: Vec::new(),
        }
    }

    fn sealed(scene: &mut SceneDef) {
        scene.map_digest = scene.computed_map_digest();
    }

    #[test]
    fn floor_grass_doors_and_gates_are_walkable_while_structures_and_water_are_not() {
        for tile in [Tile::Floor, Tile::Grass, Tile::Door, Tile::Gate] {
            assert!(tile.walkable(), "{} should be walkable", tile.name());
        }
        for tile in [Tile::Wall, Tile::Roof, Tile::Water, Tile::Stall, Tile::Workstation, Tile::Table, Tile::Bed, Tile::Tree] {
            assert!(!tile.walkable(), "{} should block", tile.name());
        }
    }

    #[test]
    fn points_outside_the_scene_and_blocked_endpoints_have_no_path() {
        let mut map = scene(3, 3);
        sealed(&mut map);
        assert!(map.path(TilePoint::new(0, 0), TilePoint::new(3, 0)).is_none());
        assert!(map.path(TilePoint::new(0, 3), TilePoint::new(0, 0)).is_none());
        map.tiles[4] = Tile::Water;
        assert!(map.path(TilePoint::new(0, 0), TilePoint::new(1, 1)).is_none());
    }

    #[test]
    fn a_walled_target_is_unreachable_even_when_it_is_walkable() {
        let mut map = scene(5, 5);
        for y in 1..=3 {
            for x in 1..=3 {
                if x != 2 || y != 2 {
                    map.tiles[y * 5 + x] = Tile::Wall;
                }
            }
        }
        sealed(&mut map);
        assert!(map.walkable(TilePoint::new(2, 2)));
        assert!(map.path(TilePoint::new(0, 0), TilePoint::new(2, 2)).is_none());
    }

    #[test]
    fn equal_cost_paths_break_by_lower_y_then_lower_x_at_each_expansion() {
        let mut map = scene(3, 3);
        sealed(&mut map);
        assert_eq!(map.path(TilePoint::new(0, 0), TilePoint::new(2, 2)), Some(vec![
            TilePoint::new(0, 0),
            TilePoint::new(1, 0),
            TilePoint::new(2, 0),
            TilePoint::new(2, 1),
            TilePoint::new(2, 2),
        ]));
    }

    #[test]
    fn a_changed_tile_without_its_digest_is_a_map_mismatch() {
        let mut map = scene(3, 3);
        sealed(&mut map);
        assert_eq!(map.validate_geometry(), Ok(()));
        map.tiles[1] = Tile::Wall;
        assert!(map.validate_geometry().unwrap_err().contains("map digest"));
    }

    #[test]
    fn scene_geometry_is_part_of_the_content_fingerprint() {
        let mut content = Content::empty("scene-fingerprint");
        let mut map = scene(3, 3);
        sealed(&mut map);
        content.scenes.push(map);
        let before = content.fingerprint();
        content.scenes[0].tiles[0] = Tile::Wall;
        content.scenes[0].map_digest = content.scenes[0].computed_map_digest();
        assert_ne!(content.fingerprint(), before);
    }
}
