//! What waits in a place beyond its creatures: traps, hidden rooms, and the things that
//! happen to whoever comes through.

use a2_base::ids::{ConditionId, ItemKindId, LocationId, MonsterId, RoomId, TrapId};
use serde::{Deserialize, Serialize};

spelled!(
    /// The kinds of trap. Each is one thing in the rules, however many are set.
    TrapKind { Pit => "pit", Dart => "dart", Snare => "snare", Alarm => "alarm", Gas => "gas", Charnel=>"charnel", Idol=>"idol", Snuffer=>"snuffer" }
);
spelled!(
    /// The kinds of thing that can happen to a group coming into a place.
    ChanceKind { Stranger => "wounded-stranger", Collapse => "collapsed-passage", Spring => "spring", Cache => "cache", Meeting => "met-in-the-dark", Flooded => "flooded-passage" }
);

/// What a kind of trap is, in the rules.
///
/// `disarm` is the searching reach it takes to make one safe, 0 for a kind that can only
/// be gone round. What it does to whoever springs it: `harm` permille of their most hit
/// points, `fatigue` added, a `condition` left on them, a `wound` (a part and a wound of
/// the body, by the battle rules' names), and `brings` more groups of the place's
/// creatures down on everyone there.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TrapKindDef { pub kind: TrapKind, pub title: String, pub describe: String, pub disarm: u16, pub harm: u16, pub fatigue: u16, pub condition: Option<ConditionId>, pub wound: Option<(String, String)>, pub brings: u8 }

/// One trap set in a place. `difficulty` is taken from the reach of whoever looks.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TrapDef { pub id: TrapId, pub name: String, pub location: LocationId, pub kind: TrapKind, pub difficulty: u16, pub describe: String }

/// What a hidden room holds: nothing; a cache of col and perhaps a thing, there once; a
/// place to rest, there every time; or a creature's lair, cleared once.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum RoomHolds { Quiet, Nothing, Cache { col: u32, item: Option<ItemKindId> }, Rest, Lair { monster: MonsterId, count: u16 } }

/// A room off a place that only searching finds, against `difficulty` as a hidden way is.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct HiddenRoomDef { pub id: RoomId, pub name: String, pub location: LocationId, pub difficulty: u16, pub holds: RoomHolds, pub describe: String }

/// One kind of chance event and its one number: the col a cache holds or a stranger's
/// party gives in thanks, the permille of hit points a spring gives back, the fatigue a
/// collapsed passage costs.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChanceDef { pub kind: ChanceKind, pub describe: String, pub amount: u32 }

/// That a kind of chance event can happen in a place, with the odds, permille, of it
/// happening to a group that comes in there.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ChanceAt { pub location: LocationId, pub kind: ChanceKind, pub odds: u16 }

/// What traps and hidden rooms run on.
///
/// Noticing a trap is the best searching reach in the group, plus `notice_walking` when
/// they are walking through or `notice_searching` when they are searching the place,
/// less the trap's difficulty, as odds permille; a trap someone in the group holds to
/// be there is looked for and found. A trap made safe stays safe for `rearm_minutes`.
/// A room to rest in gives back `rest_heals` permille of hit points and takes
/// `rest_eases` off fatigue. `practice` is the searching gained for a trap noticed or
/// made safe and a room found.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct DungeonRules { pub notice_walking: u16, pub notice_searching: u16, pub rearm_minutes: u32, pub rest_heals: u16, pub rest_eases: u16, pub practice: u16 }

impl crate::Content {
    pub fn trap_kind(&self, kind: TrapKind) -> Option<&TrapKindDef> { self.trap_kinds.iter().find(|def| def.kind == kind) }
    pub fn chance(&self, kind: ChanceKind) -> Option<&ChanceDef> { self.chances.iter().find(|def| def.kind == kind) }
    /// The traps set in a place, in the order of the trap table.
    pub fn traps_at(&self, location: LocationId) -> impl Iterator<Item = &TrapDef> { self.traps.iter().filter(move |trap| trap.location == location) }
    /// The hidden rooms off a place, in the order of their table.
    pub fn rooms_at(&self, location: LocationId) -> impl Iterator<Item = &HiddenRoomDef> { self.hidden_rooms.iter().filter(move |room| room.location == location) }
}
