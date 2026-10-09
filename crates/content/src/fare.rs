//! The rules of the table and the cup: what eating and drinking do to a person, and what
//! a person does about them. A pack has one, or none and then nothing is eaten or drunk.

use a2_base::ids::{ConditionId, HabitId};
use serde::{Deserialize, Serialize};
use crate::FoodGroup;

/// The most meals back a person remembers what they ate.
pub const MAX_LAST_MEALS: usize = 4;

/// Every number is the pack's. Grades run 1..=5, shares are permille, and times of day
/// are minutes after midnight.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FareDef {
    // ── The table ──
    /// What a dish leaves in the meal slot, at the dish's grade, and the grade everyone
    /// arrives holding it at.
    pub fed: ConditionId, pub arrive_grade: u8,
    /// A dish that keeps (dried, cured, hard-baked) is better than something raw and worse
    /// than a meal cooked to be eaten at once: it leaves the meal slot held for
    /// `ration_fed` permille of the time a meal does, at no more than `ration_grade`, and
    /// gives its savour at `ration_savour` permille of the grade a cooked dish would.
    pub ration_fed: u16, pub ration_grade: u8, pub ration_savour: u16,
    /// The hardest recipe, by its difficulty, that still counts as plain fare when it is
    /// the craft's own trade of the common tier: anyone with the ingredients and a fire may
    /// make it, skilled or not.
    pub plain_difficulty: u16,
    /// Where a cooked meal may be eaten. A meal is made for a sitting, and a sitting is
    /// held only at one of these.
    pub seats: Vec<crate::SeatPlace>,
    /// What going without comes down to and stays at.
    pub floor: ConditionId,
    /// What something eaten raw leaves in the meal slot.
    pub raw: ConditionId,
    /// The condition each savour gives, beside being fed.
    pub savours: Vec<(FoodGroup, ConditionId)>,
    /// A dish eaten again within this many meals gives its savour at `repeat_savour` of
    /// its grade, rounded down, and none at all below grade 1.
    pub last_meals: u8, pub repeat_savour: u16,
    /// The chance that a raw ingredient which carries a risk brings it on.
    pub raw_risk: u16,
    /// The chance that a creature that falls leaves whoever felled it each ingredient the
    /// pack says comes from it.
    pub game_chance: u16,
    /// The grade something is bought at, and the grade of a tavern's own dish or drink.
    pub shop_grade: u8, pub house_grade: u8,
    /// What a person's food of home lifts, when it is made at `comfort_grade` or better.
    pub homesick: ConditionId, pub comfort_grade: u8,
    /// The grade from which a meal is one to remember.
    pub fine_grade: u8,
    /// Someone who eats the genuine dish of their own home gets this many times the ease,
    /// the fullness and the savour of an ordinary meal; and of every thousand chests opened,
    /// `favourite_odds` also hold a genuine dish of home, chosen at random.
    pub favourite_multiple: u16, pub favourite_odds: u16,
    // ── The cup ──
    /// A stimulant leaves `alert`, or `jittery` on someone already alert, and feeds `caffeine`.
    pub alert: ConditionId, pub jittery: ConditionId, pub caffeine: HabitId,
    /// Drink leaves `tipsy` and then `drunk`, and feeds `alcohol`.
    pub tipsy: ConditionId, pub drunk: ConditionId, pub alcohol: HabitId,
    /// Nobody younger drinks alcohol.
    pub drinking_age: u8,
    /// The strength drunk in one day that makes an ordinary person drunk; `tipsy_share`
    /// of a person's own measure makes them tipsy; and a habit past its tolerance
    /// threshold scales that measure to `habit_tolerance`.
    pub tolerance: u16, pub tipsy_share: u16, pub habit_tolerance: u16,
    /// The chance that someone drunk at a tavern session lets slip something they keep.
    pub slip_chance: u16,
    /// How much readier someone drunk is to agree to what is proposed to them.
    pub loose_proposals: u16,
    // ── What people do ──
    /// How much eating and a cup matter among what else is seen to in passing, and how
    /// much sitting down to drink matters to someone in want of it, on the scale a plan's
    /// utility is on.
    pub eat_score: u16, pub cup_score: u16, pub drink_score: u16,
    /// A person eats again this many minutes before a meal runs out when a fight is planned.
    pub fed_margin: u16,
    /// Someone about to leave a safe place for the wild eats a meal cooked to be eaten at
    /// once, one that cannot go with them, when fewer than this many minutes of the last meal
    /// are left.
    pub departure_margin: u16,
    /// The share of what they have beyond their keep that a person will pay for one
    /// meal, for a cup and for an evening's drink for the company; and the servings they
    /// keep by them for the road.
    pub meal_budget: u16, pub cup_budget: u16, pub drink_budget: u16, pub reserve_meals: u8,
    /// The hours a first cup is taken between, the hold of the habit from which it is
    /// taken every day, and the ambition from which someone takes it without the habit.
    pub cup_from: u16, pub cup_until: u16, pub cup_habit: u16, pub cup_ambition: u16,
    /// The hour from which a tavern session is an evening's drinking, the sociability
    /// from which a person drinks for the company, and the stress from which they drink
    /// to be drunk.
    pub evening_from: u16, pub drink_sociability: u16, pub drink_stress: u16,
}

impl FareDef {
    pub fn savour(&self, group: FoodGroup) -> Option<ConditionId> { self.savours.iter().find(|(known, _)| *known == group).map(|(_, condition)| *condition) }
    /// The grade a repeated dish's savour is given at; 0 is none.
    pub fn repeated_grade(&self, grade: u8) -> u8 { u8::try_from(a2_base::fixed::mul_div(i64::from(grade), i64::from(self.repeat_savour), 1000)).expect("a share of a grade fits") }
    /// The strength that makes tipsy someone whose own measure is `tolerance`.
    /// The measure comes from a nonnegative personal stat, optionally multiplied
    /// by its authored habit coefficient. Even the largest such measure and
    /// share fit the signed product used here.
    pub fn tipsy_at(&self, tolerance: i64) -> i64 {
        let maximum=a2_base::fixed::mul_div(i64::from(i32::MAX),i64::from(u16::MAX),1000);
        assert!((0..=maximum).contains(&tolerance),"alcohol tolerance exceeds its personal-stat and habit domain");
        a2_base::fixed::mul_div(tolerance, i64::from(self.tipsy_share), 1000)
    }
}

#[cfg(test)]
mod numeric_boundary_tests {
    use super::*;
    #[test]
    fn tipsiness_accepts_the_full_personal_stat_and_habit_domain() {
        let fare=FareDef {
            fed:ConditionId(0),arrive_grade:1,ration_fed:0,ration_grade:1,ration_savour:0,plain_difficulty:0,seats:Vec::new(),departure_margin:0,
            floor:ConditionId(0),raw:ConditionId(0),savours:Vec::new(),last_meals:0,repeat_savour:0,raw_risk:0,game_chance:0,
            shop_grade:1,house_grade:1,homesick:ConditionId(0),comfort_grade:1,fine_grade:1,favourite_multiple:1,favourite_odds:0,
            alert:ConditionId(0),jittery:ConditionId(0),caffeine:HabitId(0),tipsy:ConditionId(0),drunk:ConditionId(0),alcohol:HabitId(0),drinking_age:0,
            tolerance:u16::MAX,tipsy_share:u16::MAX,habit_tolerance:u16::MAX,slip_chance:0,loose_proposals:0,eat_score:0,cup_score:0,drink_score:0,fed_margin:0,
            meal_budget:0,cup_budget:0,drink_budget:0,reserve_meals:0,cup_from:0,cup_until:0,cup_habit:0,cup_ambition:0,evening_from:0,drink_sociability:0,drink_stress:0,
        };
        let maximum=i64::from(i32::MAX)*i64::from(u16::MAX)/1000;
        assert_eq!(fare.tipsy_at(maximum),maximum*i64::from(u16::MAX)/1000);
        assert_eq!(fare.tipsy_at(0),0);
        for invalid in [-1,maximum+1,i64::MAX] {
            assert!(std::panic::catch_unwind(||fare.tipsy_at(invalid)).is_err());
        }
    }

}
