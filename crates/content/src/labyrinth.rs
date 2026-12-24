//! The climb: a floor's labyrinth as a chain of levels, the boss that bars the way into
//! it, and what the ground of a place is.

use a2_base::ids::{BossId, EdgeId, LocationId, TraitId};
use serde::{Deserialize, Serialize};
use crate::{ChestDef, Content, LocationKind, TraitAbout};

spelled!(
    /// What the ground of a place is to whoever crosses or fights on it. A fear may be of
    /// any of these, as it may be of a kind of place.
    Ground { Open => "open", Wooded => "wooded", Narrow => "narrow", Overlooked => "overlooked", LooseFooting => "loose-footing", Dark => "dark", DeepWater => "deep-water", Heights => "heights", Broken => "broken", Slick => "slick" }
);

/// What the ground of one place is, and in `note` what makes it so. A place has at most
/// one entry, and one without an entry has ground nobody has anything to say about.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct GroundDef { pub location: LocationId, pub ground: Vec<Ground>, pub note: String }

/// One level of a labyrinth: a place of its own, with the band, the pool and the table of
/// wandering groups its location says.
///
/// `stair` is the way on from here: to the next level, or from the last level to the
/// room of the floor's boss. It is a hidden edge, found by whoever searches the level with a
/// searching past `stair_difficulty`: the edge's own `difficulty` is a thousand more. `barred_by` is the boss that must have fallen once before
/// anybody enters this level at all. `describe` is what the level looks and sounds like,
/// and `holds` the one thing on it worth knowing before going.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LevelDef { pub location: LocationId, pub stair: EdgeId, pub stair_difficulty: u16, pub barred_by: Option<BossId>, pub describe: String, pub holds: String }

/// A floor's labyrinth: its levels in the order they are climbed, the first entered by
/// `entrance` from the open country. A floor has at most one.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LabyrinthDef { pub name: String, pub floor: u8, pub entrance: EdgeId, pub levels: Vec<LevelDef> }

impl LabyrinthDef {
    /// The way into the level at `order`, counted from 0: the entrance for the first, and
    /// for every other the stair of the level before it.
    pub fn way_into(&self, order: usize) -> EdgeId { if order == 0 { self.entrance } else { self.levels[order - 1].stair } }
}

impl Content {
    /// The labyrinth of a floor, if the floor has one.
    pub fn labyrinth(&self, floor: u8) -> Option<&LabyrinthDef> { self.labyrinths.iter().find(|def| def.floor == floor) }

    /// The labyrinth a place is a level of, and which of its levels, counted from 0.
    pub fn level(&self, location: LocationId) -> Option<(&LabyrinthDef, usize)> {
        self.labyrinths.iter().find_map(|def| def.levels.iter().position(|level| level.location == location).map(|order| (def, order)))
    }

    /// The boss whose first fall opens a way that is barred until then: the field boss of
    /// the labyrinth the way leads into. Nothing bars any other way.
    pub fn barred_by(&self, edge: EdgeId) -> Option<BossId> {
        self.labyrinths.iter().find_map(|def| def.levels.iter().enumerate().find_map(|(order, level)| level.barred_by.filter(|_| def.way_into(order) == edge)))
    }

    /// The way a boss bars, if it is a field boss. A boss that bars nothing is the one
    /// whose fall completes its floor.
    pub fn bars(&self, boss: BossId) -> Option<EdgeId> {
        self.labyrinths.iter().find_map(|def| def.levels.iter().position(|level| level.barred_by == Some(boss)).map(|order| def.way_into(order)))
    }

    /// The chests that stand in a place, in the order of the chest table.
    pub fn chests_on(&self, location: LocationId) -> impl Iterator<Item = &ChestDef> { self.chests.iter().filter(move |chest| chest.location == location) }

    /// What the ground of a place is: nothing where nobody has said.
    pub fn ground(&self, location: LocationId) -> &[Ground] { self.grounds.iter().find(|def| def.location == location).map_or(&[], |def| &def.ground) }

    /// How afraid being at `location` makes someone holding `traits`: the level of the
    /// worst fear of theirs that is of a place of its kind or of ground such as it has, 0
    /// when none is.
    pub fn fear_at(&self, traits: impl Iterator<Item = (TraitId, u8)>, location: LocationId) -> u8 {
        let (kind, ground): (LocationKind, &[Ground]) = (self.locations[location.index()].kind, self.ground(location));
        traits.filter(|(held, _)| matches!(&self.traits[held.index()].about, TraitAbout::Feared(feared) if feared.places.contains(&kind) || feared.ground.iter().any(|feared| ground.contains(feared)))).map(|(_, level)| level).max().unwrap_or(0)
    }

    /// How many levels more dangerous than it is believed to be `location` seems to
    /// someone holding `traits`, for its kind and its ground together.
    pub fn feared_danger_at(&self, traits: impl Iterator<Item = (TraitId, u8)>, location: LocationId) -> i32 {
        i32::from(self.fear_at(traits, location)) * i32::from(self.fighting.feared_danger_per_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{ChestId, MonsterId, ItemKindId};
    use crate::{BossDef, EdgeDef, FearedDef, FightingDef, LocationDef, TraitDef, TraitFamily};

    const DARK: TraitId = TraitId(0);
    const HEIGHTS: TraitId = TraitId(1);
    const CAVE: LocationId = LocationId(0);
    const FIRST: LocationId = LocationId(1);
    const SECOND: LocationId = LocationId(2);
    const ROOM: LocationId = LocationId(3);
    const DOOR: EdgeId = EdgeId(0);
    const STAIR: EdgeId = EdgeId(1);
    const LAST: EdgeId = EdgeId(2);
    const FIELD_BOSS: BossId = BossId(0);
    const LORD: BossId = BossId(1);

    /// A cave, two levels and a boss room in a line, the door into the first level barred.
    fn content() -> Content {
        let mut content = Content::empty("labyrinth");
        let place = |id: LocationId, kind: LocationKind| LocationDef { id, name: format!("place-{}", id.0), kind, safe: false, level_min: 1, level_max: 2, hidden: false, difficulty: 0, inn_price: 0, encounter_table: None, encounters_per_hour: 0, spawn_pool: 0, respawn_per_hour: 0, tavern_sessions: Vec::new(), monument: false };
        content.locations = vec![place(CAVE, LocationKind::Field), place(FIRST, LocationKind::Labyrinth), place(SECOND, LocationKind::Labyrinth), place(ROOM, LocationKind::Boss)];
        content.edges = [(DOOR, CAVE, FIRST), (STAIR, FIRST, SECOND), (LAST, SECOND, ROOM)].into_iter().map(|(id, from, to)| EdgeDef { id, from, to, minutes: 30, hidden: id != DOOR, encounter_rate: 0, difficulty: 0, opens: Default::default() }).collect();
        content.monsters.push(crate::MonsterDef {id:MonsterId(0),name:"Sentinel".into(),level:1,col_min:0,col_max:0,drops:Vec::new()});
        content.items.push(crate::ItemKindDef {id:ItemKindId(0),name:"Reward".into(),kind:crate::ItemKind::Material,rarity:crate::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0,weapon_type:None,armor_slot:None});
        content.patterns.push(crate::PatternDef {id:a2_base::ids::PatternId(0),name:"Pattern".into()});
        content.bosses = [(FIELD_BOSS, CAVE), (LORD, ROOM)].into_iter().map(|(id, location)| BossDef { id, name: format!("boss-{}", id.0), location, phases: vec![crate::BossPhaseDef {below_hp:a2_base::Permille::ONE,pattern:a2_base::ids::PatternId(0),hp:1}], sentinel: MonsterId(0), reward: ItemKindId(0), recommended_power: 0, xp: 0, col: 0, field: false, raid_min_level: 1, raid_min_size: 1 }).collect();
        content.floors.push(crate::FloorDef {number:2,locations:vec![CAVE,FIRST,SECOND,ROOM],monsters:vec![MonsterId(0)],boss:Some(LORD),items:vec![ItemKindId(0)],vendors:Vec::new(),quests:Vec::new()});
        let level = |location, stair, stair_difficulty, barred_by| LevelDef { location, stair, stair_difficulty, barred_by, describe: String::new(), holds: String::new() };
        content.labyrinths = vec![LabyrinthDef { name: "tower".into(), floor: 2, entrance: DOOR, levels: vec![level(FIRST, STAIR, 250, Some(FIELD_BOSS)), level(SECOND, LAST, 290, None)] }];
        content.grounds = vec![GroundDef { location: CAVE, ground: vec![Ground::Dark, Ground::Narrow], note: String::new() }, GroundDef { location: SECOND, ground: vec![Ground::Heights], note: String::new() }];
        let fear = |id: TraitId, name: &str, places: Vec<LocationKind>, ground: Vec<Ground>| TraitDef { family: TraitFamily::Fear, about: TraitAbout::Feared(FearedDef { what: name.into(), creatures: Vec::new(), places, ground }), ..TraitDef::axis(id, name) };
        content.traits = vec![fear(DARK, "afraid-of-dark-places", vec![LocationKind::Boss], vec![Ground::Dark]), fear(HEIGHTS, "afraid-of-heights", Vec::new(), vec![Ground::Heights])];
        content.chests = vec![ChestDef { id: ChestId(0), name: "coffer".into(), location: SECOND, describe: String::new(), searching_min: 0, book: None, key: None, gear: None, items: Vec::new(), col: 0 }];
        content.fighting = FightingDef { afraid: None, feared_danger_per_level: 2 };
        content
    }

    #[test]
    fn a_labyrinth_is_climbed_level_by_level_and_its_field_boss_bars_one_way_in() {
        let content = content();
        let tower = content.labyrinth(2).unwrap();
        assert!(content.labyrinth(1).is_none());
        assert_eq!((tower.way_into(0), tower.way_into(1)), (DOOR, STAIR));
        assert_eq!(content.level(SECOND).map(|(def, order)| (def.name.as_str(), order)), Some(("tower", 1)));
        assert!(content.level(CAVE).is_none() && content.level(ROOM).is_none(), "the country and the boss room are no level");
        assert_eq!((content.barred_by(DOOR), content.barred_by(STAIR), content.barred_by(LAST)), (Some(FIELD_BOSS), None, None));
        assert_eq!((content.bars(FIELD_BOSS), content.bars(LORD)), (Some(DOOR), None), "the boss that bars nothing is the floor's");
        assert_eq!(content.chests_on(SECOND).map(|chest| chest.name.as_str()).collect::<Vec<_>>(), ["coffer"]);
        assert_eq!(content.chests_on(FIRST).count(), 0);
        // What is read back is the same pack: its indexes are rebuilt on loading and are no part of what is written.
        assert_eq!(Content::from_bytes(&content.to_bytes()).unwrap().to_bytes(), content.to_bytes());
    }

    #[test]
    fn a_place_is_feared_for_its_kind_or_for_its_ground() {
        let content = content();
        assert_eq!(content.ground(CAVE), [Ground::Dark, Ground::Narrow]);
        assert_eq!(content.ground(FIRST), [], "nobody has said what the first level's ground is");
        let fear = |held: &[(TraitId, u8)], location| content.fear_at(held.iter().copied(), location);
        assert_eq!(fear(&[(DARK, 2)], CAVE), 2, "open country, and dark");
        assert_eq!(fear(&[(DARK, 2)], ROOM), 2, "a boss room, whatever its ground");
        assert_eq!(fear(&[(DARK, 2)], SECOND), 0);
        assert_eq!(fear(&[(DARK, 2), (HEIGHTS, 4)], SECOND), 4);
        assert_eq!(fear(&[(HEIGHTS, 4)], FIRST), 0);
        assert_eq!(content.feared_danger_at([(HEIGHTS, 3)].into_iter(), SECOND), 6);
        assert_eq!(Ground::parse("loose-footing"), Some(Ground::LooseFooting));
        assert_eq!(Ground::parse("broken"), Some(Ground::Broken));
        assert_eq!(Ground::parse("slick"), Some(Ground::Slick));
        assert_eq!(Ground::ALL.len(), 10);
    }

    #[test]
    fn slick_ground_round_trips_in_world_pack() {
        let mut content = content();
        content.grounds.push(GroundDef { location: FIRST, ground: vec![Ground::Slick], note: String::new() });
        let loaded = Content::from_bytes(&content.to_bytes()).unwrap();
        assert_eq!(loaded.ground(FIRST), [Ground::Slick]);
    }
}
