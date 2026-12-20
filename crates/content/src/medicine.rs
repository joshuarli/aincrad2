//! Medicine: how well a wound is dressed, how one left open goes bad, bleeding out, what
//! a town's healer and a medic's practice charge, and foraging.

use a2_base::fixed::{ceil_div,mul_div};
use a2_base::ids::{ConditionId, ItemKindId, LocationId};
use serde::{Deserialize, Serialize};
use crate::Content;

/// One count for a wound nobody has dressed and one for each quality a dressing can have:
/// every table kept by how a wound is dressed has this length, undressed first.
pub const QUALITIES: usize = 6;

spelled!(
    /// Where a wound is dressed. A fight is the worst place for it and a practice the best.
    CarePlace { Fight => "fight", Road => "road", Town => "town", Practice => "practice" }
);

/// Something a wound can be dressed with, by its item: how much it adds to the dressing
/// and how many dressings one of it holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DressingDef { pub item: ItemKindId, pub points: u8, pub uses: u8 }

/// Something that fouls a wound: what made it, by a tag of the creature's species in
/// the fight rules, or where it was taken. A wound so made goes bad `share` permille as
/// readily as a clean one. `word` is how it is told.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FoulDef { pub creature: Option<String>, pub place: Option<LocationId>, pub share: u16, pub word: String }

/// The numbers medicine runs on. All zero in a pack that has none of it, where a wound
/// is dressed by nobody and nothing goes bad.
///
/// Dressing. A wound that broke the skin is open until someone dresses it. The quality
/// of a dressing is 1 and one more for every `quality_step` points, to 5: `hand_points`
/// for each level of first aid in the hand that did it, what it was done with (a
/// `dressings` entry's points, `kit_per_grade` more or fewer for each grade it was made
/// above or below plain; bare hands add nothing), and `place_points` for where, in the
/// order of [`CarePlace`]. A wound mends in `mend_share` permille of its authored days,
/// by how it is dressed. One that never mends (a stump) has closed over after
/// `close_days` by the same share.
///
/// Infection. Each day an open wound has `chance` permille of going bad, by how it is
/// dressed, and `rise` more for every day it has stayed so, scaled by `severity_share`
/// for how grave it is (light, serious, grave) and by what fouled it. An infection is
/// the conditions of `stages` in order, each becoming the next when it runs out. When a
/// stage runs out the body has `throws_off` permille (by stage) of ending it unaided;
/// when the last one does and the body has not, a wound in a limb has `rot_limb`
/// permille of taking the limb and sparing the life, and anything else kills. A
/// treatment ends a stage when its dressing is at least `cures_at` for that stage; a
/// poultice ends the first `poultice_cures` stages. A treatment that cannot end the last
/// stage of a wound in a limb takes the limb off.
///
/// Bleeding out. Whoever leaves a fight with a severed part unbound, or with an
/// unclosed wound that loses `heavy_bleed` blood or more at each upkeep and does not
/// clot, takes on `bleeding_out` for `bleed_minutes` scaled by the blood they have
/// left, never less than `bleed_floor`; it kills when it runs out.
///
/// Care for pay. A town's healer dresses at `town_quality` and charges `visit_fee`,
/// `staunch_fee` more for stopping a bleed and `cure_fees` more by the stage ended. A
/// medic who keeps a practice charges `practice_share` permille of that. Opening one
/// asks for `practice_level` levels of first aid.
///
/// Foraging. An hour of it finds `forage_per_hour` permille of one thing, `forage_skill`
/// permille more at full reach and `forage_aid` more for each level of first aid; it
/// teaches `forage_gain` an hour, meets `forage_encounters` permille of what the place
/// would have a hunter meet, and for the time an exploring takes has `forage_discovery`
/// permille of an explorer's chance of each hidden way out of a place where something
/// is foraged.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct MedicineDef {
    pub hand_points: u8, pub place_points: [i8; 4], pub quality_step: u8, pub kit_per_grade: u8, pub dressings: Vec<DressingDef>,
    pub mend_share: [u16; QUALITIES], pub close_days: u8,
    pub chance: [u16; QUALITIES], pub rise: [u16; QUALITIES], pub severity_share: [u16; 3], pub fouls: Vec<FoulDef>,
    pub stages: Vec<ConditionId>, pub throws_off: Vec<u16>, pub cures_at: Vec<u8>, pub poultice_cures: u8, pub rot_limb: u16,
    pub bleeding_out: Option<ConditionId>, pub bleed_minutes: u16, pub bleed_floor: u16, pub heavy_bleed: u8,
    pub town_quality: u8, pub visit_fee: u16, pub staunch_fee: u16, pub cure_fees: Vec<u16>, pub practice_share: u16, pub practice_level: u8,
    pub forage_per_hour: u16, pub forage_skill: u16, pub forage_aid: u16, pub forage_gain: u16, pub forage_encounters: u16, pub forage_discovery: u16,
}

impl MedicineDef {
    /// Whether the pack has medicine at all.
    pub fn on(&self) -> bool { self.quality_step > 0 }
    /// The quality of a dressing from a hand of `hand` levels, with `kit` points of what
    /// it was done with, at `place`: 1..=5.
    pub fn quality(&self, hand: u8, kit: i32, place: CarePlace) -> u8 {
        let points = i32::from(hand) * i32::from(self.hand_points) + kit + i32::from(self.place_points[place as usize]);
        u8::try_from((1 + mul_div(i64::from(points.max(0)), 1, i64::from(self.quality_step.max(1)))).clamp(1, 5)).expect("clamped")
    }
    /// The points a thing of `item` made at `grade` adds to a dressing done with it; `None` for what dresses nothing.
    pub fn kit_points(&self, item: ItemKindId, grade: u8) -> Option<i32> {
        let kit = self.dressings.iter().find(|kit| kit.item == item)?;
        Some((i32::from(kit.points) + (i32::from(grade.max(1)) - i32::from(crate::making::PLAIN)) * i32::from(self.kit_per_grade)).max(0))
    }
    /// How many dressings one of `item` holds; 1 for anything that is not a kit.
    pub fn uses(&self, item: ItemKindId) -> u8 { self.dressings.iter().find(|kit| kit.item == item).map_or(1, |kit| kit.uses.max(1)) }
    /// The chance, permille, that an open wound goes bad today: by how it is dressed
    /// (0 undressed), how many whole days it has stayed so, how grave it is (1..=3) and
    /// what fouled it (1000 for nothing).
    pub fn infection_chance(&self, dressing: u8, days: u32, severity: u8, foul: u16) -> u16 {
        let at = usize::from(dressing).min(QUALITIES - 1);
        let base = i64::from(self.chance[at])
            .checked_add(i64::from(self.rise[at]).checked_mul(i64::from(days)).expect("infection base overflows i64"))
            .expect("infection base overflows i64");
        let grave = i64::from(self.severity_share[usize::from(severity.clamp(1, 3)) - 1]);
        let weighted = base.checked_mul(grave).expect("infection weighted value overflows i64");
        let foul=i64::from(foul);
        if foul==0 {return 0;}
        // Severity is checked first; certainty bounds the remaining fouling product.
        if weighted>=ceil_div(1_000_000_000,foul) {return 1000;}
        u16::try_from(mul_div(weighted,foul,1_000_000)).expect("below certainty")
    }
    /// Which stage of an infection a condition is, counted from 0; `None` for any other condition.
    pub fn stage(&self, condition: ConditionId) -> Option<usize> { self.stages.iter().position(|stage| *stage == condition) }
    /// What a town's healer charges for a visit that stops a bleed (`staunch`) and ends
    /// an infection at `stage`.
    pub fn town_fee(&self, staunch: bool, stage: Option<usize>) -> u32 {
        u32::from(self.visit_fee) + if staunch { u32::from(self.staunch_fee) } else { 0 } + stage.and_then(|stage| self.cure_fees.get(stage)).map_or(0, |fee| u32::from(*fee))
    }
    /// What a medic who keeps a practice charges for the same visit.
    pub fn practice_fee(&self, staunch: bool, stage: Option<usize>) -> u32 {
        u32::try_from(mul_div(i64::from(self.town_fee(staunch, stage)), i64::from(self.practice_share), 1000)).expect("a share of a fee fits")
    }
}

impl Content {
    /// Whether a town's healer is to be found at a place: every safe town and village has one.
    pub fn healer_at(&self, location: LocationId) -> bool {
        self.medicine.on() && self.medicine.town_quality > 0 && self.locations.get(location.index()).is_some_and(|place| place.safe && matches!(place.kind, crate::LocationKind::Town | crate::LocationKind::Village))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> MedicineDef {
        MedicineDef { hand_points: 1, place_points: [-2, 0, 2, 3], quality_step: 3, kit_per_grade: 1, dressings: vec![DressingDef { item: ItemKindId(4), points: 4, uses: 4 }, DressingDef { item: ItemKindId(2), points: 2, uses: 1 }],
            mend_share: [1400, 1250, 1100, 1000, 900, 800], chance: [60, 30, 12, 4, 2, 1], rise: [40, 10, 2, 0, 0, 0], severity_share: [500, 1000, 1600],
            visit_fee: 60, staunch_fee: 40, cure_fees: vec![60, 200, 500], practice_share: 700, ..MedicineDef::default() }
    }

    #[test]
    fn a_dressing_is_as_good_as_the_hand_the_kit_and_the_place() {
        let rules = rules();
        assert_eq!(rules.quality(0, 0, CarePlace::Road), 1, "bare hands on the road");
        assert_eq!(rules.quality(0, 0, CarePlace::Fight), 1, "never worse than crude");
        assert_eq!(rules.quality(0, rules.kit_points(ItemKindId(4), 2).unwrap(), CarePlace::Road), 2);
        assert_eq!(rules.quality(0, rules.kit_points(ItemKindId(4), 2).unwrap(), CarePlace::Town), 3);
        assert_eq!(rules.quality(3, rules.kit_points(ItemKindId(2), 2).unwrap(), CarePlace::Fight), 2);
        assert_eq!(rules.quality(5, rules.kit_points(ItemKindId(4), 4).unwrap(), CarePlace::Practice), 5);
        assert_eq!((rules.kit_points(ItemKindId(2), 1), rules.kit_points(ItemKindId(2), 5), rules.kit_points(ItemKindId(9), 2)), (Some(1), Some(5), None));
        assert_eq!((rules.uses(ItemKindId(4)), rules.uses(ItemKindId(2)), rules.uses(ItemKindId(9))), (4, 1, 1));
    }

    #[test]
    fn an_open_wounds_chance_rises_by_the_day_and_a_well_dressed_one_rarely_goes_bad() {
        let rules = rules();
        let open: Vec<u16> = (0..5).map(|days| rules.infection_chance(0, days, 2, 1000)).collect();
        assert_eq!(open, [60, 100, 140, 180, 220]);
        assert!(open.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!((0..5).map(|days| rules.infection_chance(3, days, 2, 1000)).collect::<Vec<_>>(), [4; 5], "a sound dressing does not worsen with time");
        assert_eq!(rules.infection_chance(1, 2, 2, 1000), 50, "a crude one does, slowly");
        assert_eq!((rules.infection_chance(0, 0, 1, 1000), rules.infection_chance(0, 0, 3, 1000)), (30, 96), "a scratch is half as likely and a grave wound more than half again");
        assert_eq!(rules.infection_chance(0, 0, 2, 1500), 90, "a bite is half again as likely as a clean cut");
        assert_eq!(rules.infection_chance(0, 200, 3, 2000), 1000, "a chance is never more than certain");
        // Over the six days a gash takes: nobody dressing it, against a sound dressing on the first day.
        let survives = |dressing: u8| (0..6).fold(1_000_000i64, |left, day| mul_div(left, i64::from(1000 - rules.infection_chance(dressing, day, 2, 1000)), 1000));
        assert!(survives(0) < 400_000 && survives(3) > 970_000, "{} {}", survives(0), survives(3));
    }

    #[test]
    fn a_practice_charges_its_share_of_what_the_town_does() {
        let rules = rules();
        assert_eq!((rules.town_fee(false, None), rules.town_fee(true, None), rules.town_fee(false, Some(1)), rules.town_fee(true, Some(2))), (60, 100, 260, 600));
        assert_eq!((rules.practice_fee(false, None), rules.practice_fee(true, Some(2))), (42, 420));
        assert_eq!(CarePlace::ALL.iter().map(|place| place.name()).collect::<Vec<_>>(), ["fight", "road", "town", "practice"]);
    }
}

#[cfg(test)]
mod infection_numeric_tests {
    use super::*;
    #[test]
    fn capped_infection_matches_one_exact_floor_across_thresholds_and_full_time() {
        let mut rules=MedicineDef::default();
        for (chance,rise,grave,foul) in [(1,0,999,1001),(999,1,1000,1000),(1000,1,1000,1000),(u16::MAX,u16::MAX,u16::MAX,u16::MAX),(0,u16::MAX,0,u16::MAX),(u16::MAX,u16::MAX,u16::MAX,0)] {
            rules.chance.fill(chance);rules.rise.fill(rise);rules.severity_share.fill(grave);
            for days in [0,1,2,1000,u32::MAX/1440,u32::MAX] {
                let base=i128::from(chance)+i128::from(rise)*i128::from(days);
                let weighted=base*i128::from(grave);
                if i64::try_from(weighted).is_err() {
                    assert!(std::panic::catch_unwind(||rules.infection_chance(0,days,3,foul)).is_err());
                } else {
                    let exact=(weighted*i128::from(foul)).div_euclid(1_000_000).clamp(0,1000);
                    assert_eq!(i128::from(rules.infection_chance(0,days,3,foul)),exact);
                }
            }
        }
    }
}
