//! Person stats: the closed set of quantities the world's rules read about one person,
//! and the modifiers content places on them. The set is defined here, in Rust; content
//! chooses among its members and never adds one.

use a2_base::fixed::mul_div;
use a2_base::ids::{HabitId, PastimeId, SkillId, WeaponTypeId};
use crate::FoodGroup;
use serde::{Deserialize, Serialize};

macro_rules! spelled {
    ($(#[$meta:meta])* $kind:ident { $($variant:ident => $name:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
        pub enum $kind { $($variant),* }
        impl $kind {
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];
            pub const fn name(self) -> &'static str { match self { $(Self::$variant => $name),* } }
            pub fn parse(name: &str) -> Option<Self> { match name { $($name => Some(Self::$variant),)* _ => None } }
        }
    };
}

spelled!(
    /// A person holds at most one condition in each slot: a new one replaces the old.
    ConditionSlot { Meal => "meal", Drink => "drink", Stimulant => "stimulant", Mood => "mood", Sleep => "sleep", Bleeding => "bleeding", Infection => "infection" }
);
spelled!(
    /// The attributes of a fighter that a person's state may shift. The battle pack's
    /// attribute of the same name is the one moved.
    FightAttribute { Might => "might", Agility => "agility", Endurance => "endurance", Perception => "perception", Will => "will" }
);
spelled!(
    /// What put stress on someone.
    StressCauseName { FriendDied => "friend-died", SawDeath => "saw-death", NearDeath => "near-death", Betrayed => "betrayed", Debt => "debt", SleptRough => "slept-rough", Unfed => "unfed", Craving => "craving", Homesick => "homesick", Fear => "fear", Alone => "alone" }
);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Stat {
    FatigueRate, RestRate, MendingRate, HpRecovery,
    StressGain, StressGainFrom(a2_base::ids::StressCauseId), StressFade, ShakenAt, Steadiness, LeisureNeed,
    WarmthGain, TrustGain, ProposalValue, DutyWeight, PlainFood, Persuasion, ComfortNeed,
    Speed(SkillId), HabitGain(HabitId), Fight(FightAttribute),
    XpGain, ProficiencyGain(SkillId), FamilyGain(WeaponTypeId), Carry, BeliefCapacity, Haggle,
    /// How far a skill's proficiency reaches in what it can find or make, and how much of it comes.
    Reach(SkillId), Yield(SkillId),
    /// How much more a pastime eases, and how much more a dish of a food group pleases.
    Enjoys(PastimeId), EnjoysFood(FoodGroup),
    /// How much drink it takes to be drunk.
    AlcoholTolerance,
    /// Attention paid to quiet discoveries, on a permille scale.
    Notice,
}

/// Why an authored stat spelling names nothing. Each carries the offending name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum StatError { Stat(String), Cause(String), Skill(String), Habit(String), WeaponType(String), Enjoyed(String) }
impl core::fmt::Display for StatError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            StatError::Stat(name) => write!(f, "unknown stat {name}"),
            StatError::Cause(name) => write!(f, "unknown stress cause {name}"),
            StatError::Skill(name) => write!(f, "unknown skill {name}"),
            StatError::Habit(name) => write!(f, "unknown habit {name}"),
            StatError::WeaponType(name) => write!(f, "unknown weapon type {name}"),
            StatError::Enjoyed(name) => write!(f, "unknown pastime or food group {name}"),
        }
    }
}

impl Stat {
    /// Reads an authored spelling: a bare name, or `family:argument` for the stats that
    /// are one per stress cause, skill, habit, weapon type, pastime or food group. Skills,
    /// habits, weapon types and pastimes are the pack's own, so the caller resolves their
    /// names. What is enjoyed is a pastime if the pack has one of that name, and otherwise
    /// a food group.
    pub fn parse(spelling: &str, skill: impl Fn(&str) -> Option<SkillId>, habit: impl Fn(&str) -> Option<HabitId>, weapon_type: impl Fn(&str) -> Option<WeaponTypeId>, pastime: impl Fn(&str) -> Option<PastimeId>, cause: impl Fn(&str) -> Option<a2_base::ids::StressCauseId>) -> Result<Stat, StatError> {
        if let Some((family, argument)) = spelling.split_once(':') {
            let of_skill = |stat: fn(SkillId) -> Stat| skill(argument).map(stat).ok_or_else(|| StatError::Skill(argument.to_owned()));
            return match family {
                "stress-gain" => cause(argument).map(Stat::StressGainFrom).ok_or_else(|| StatError::Cause(argument.to_owned())),
                "speed" => of_skill(Stat::Speed),
                "proficiency-gain" => of_skill(Stat::ProficiencyGain),
                "reach" => of_skill(Stat::Reach),
                "yield" => of_skill(Stat::Yield),
                "habit-gain" => habit(argument).map(Stat::HabitGain).ok_or_else(|| StatError::Habit(argument.to_owned())),
                "family-gain" => weapon_type(argument).map(Stat::FamilyGain).ok_or_else(|| StatError::WeaponType(argument.to_owned())),
                "enjoys" => pastime(argument).map(Stat::Enjoys).or_else(|| FoodGroup::parse(argument).map(Stat::EnjoysFood)).ok_or_else(|| StatError::Enjoyed(argument.to_owned())),
                _ => Err(StatError::Stat(spelling.to_owned())),
            };
        }
        Ok(match spelling {
            "fatigue-rate" => Stat::FatigueRate, "rest-rate" => Stat::RestRate, "mending-rate" => Stat::MendingRate, "hp-recovery" => Stat::HpRecovery,
            "stress-gain" => Stat::StressGain, "stress-fade" => Stat::StressFade, "shaken-at" => Stat::ShakenAt, "steadiness" => Stat::Steadiness, "leisure-need" => Stat::LeisureNeed,
            "warmth-gain" => Stat::WarmthGain, "trust-gain"=>Stat::TrustGain, "proposal-value"=>Stat::ProposalValue, "duty-weight"=>Stat::DutyWeight, "plain-food"=>Stat::PlainFood, "persuasion" => Stat::Persuasion, "comfort-need" => Stat::ComfortNeed,
            "xp-gain" => Stat::XpGain, "carry" => Stat::Carry, "belief-capacity" => Stat::BeliefCapacity, "haggle" => Stat::Haggle,
            "alcohol-tolerance" => Stat::AlcoholTolerance,
            "notice" => Stat::Notice,
            other => Stat::Fight(FightAttribute::parse(other).ok_or_else(|| StatError::Stat(spelling.to_owned()))?),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ModifierKind { Flat, Scale }

/// One change to one stat. `amount` is points when flat and permille when a scale; with
/// `per_level` it is taken once for each level of whatever carries it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ModifierDef { pub stat: Stat, pub kind: ModifierKind, pub amount: i16, pub per_level: bool }

/// Summed effects for one stat, with fight-attribute flats clamped per source.
/// Fight attributes sit near ten, so one source that scales with its level could
/// otherwise decide a fight on its own. The pack supplies that source limit.
/// Reuse across bases only while the source modifiers, levels and source limit are identical.
#[derive(Clone, Copy, Debug)]
pub struct ModifierTotals { flat:i64, scale:i64 }

impl ModifierTotals {
    #[inline]
    pub fn from_parts(flat:i64,scale:i64)->Self {Self {flat,scale}}
    pub fn collect<'a>(stat:Stat,fight_attribute_step:u16,sources:impl IntoIterator<Item=(&'a [ModifierDef],u8)>)->Self {
        let (mut flat, mut scale) = (0i64, 0i64);
        for (modifiers, level) in sources {
            let (mut own_flat, mut own_scale) = (0i64, 0i64);
            for modifier in modifiers.iter().filter(|modifier| modifier.stat == stat) {
                let amount = i64::from(modifier.amount) * if modifier.per_level { i64::from(level) } else { 1 };
                match modifier.kind { ModifierKind::Flat => own_flat += amount, ModifierKind::Scale => own_scale += amount }
            }
            if matches!(stat, Stat::Fight(_)) { own_flat = own_flat.clamp(-i64::from(fight_attribute_step), i64::from(fight_attribute_step)); }
            flat += own_flat;
            scale += own_scale;
        }
        Self {flat,scale}
    }

    #[inline]
    pub fn apply(self,base:i32)->i32 {
        let value=i64::from(base)+self.flat;
        if self.scale==0 {return i32::try_from(value).expect("a modified stat fits");}
        i32::try_from(mul_div(value, (1000 + self.scale).max(0), 1000)).expect("a modified stat fits")
    }
}

/// A person's value of `stat`: `floor((base + flats) * max(0, 1000 + scales) / 1000)`.
///
/// Each source is a list of modifiers and the level it is held at. Both sums commute, so
/// the order sources are given in never changes the result, and with no modifier on
/// `stat` the result is `base` exactly. A source's flat total on a fight attribute is
/// clamped to the supplied per-source fight attribute limit before it is added.
pub fn modified<'a>(stat: Stat, base: i32, fight_attribute_step:u16, sources: impl IntoIterator<Item = (&'a [ModifierDef], u8)>) -> i32 {
    ModifierTotals::collect(stat,fight_attribute_step,sources).apply(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modifier(stat: Stat, kind: ModifierKind, amount: i16, per_level: bool) -> ModifierDef { ModifierDef { stat, kind, amount, per_level } }

    #[test]
    fn a_stat_nothing_modifies_is_its_base() {
        let other = [modifier(Stat::RestRate, ModifierKind::Scale, 500, false), modifier(Stat::Speed(SkillId(1)), ModifierKind::Flat, 9, true)];
        for base in [-7, 0, 1, 60, 999, 1000, 1001, i32::MAX, i32::MIN] {
            assert_eq!(modified(Stat::FatigueRate, base,2, []), base);
            assert_eq!(modified(Stat::FatigueRate, base,2, [(&other[..], 5)]), base);
            assert_eq!(modified(Stat::Speed(SkillId(0)), base,2, [(&other[..], 5)]), base, "a stat's argument is part of which stat it is");
        }
    }

    #[test]
    fn flats_are_added_before_the_summed_scales_and_the_result_floors() {
        let first = [modifier(Stat::ShakenAt, ModifierKind::Flat, 3, false), modifier(Stat::ShakenAt, ModifierKind::Scale, 100, false)];
        let second = [modifier(Stat::ShakenAt, ModifierKind::Scale, 150, false), modifier(Stat::ShakenAt, ModifierKind::Flat, -1, false)];
        // (60 + 3 - 1) * (1000 + 100 + 150) / 1000 = 77.5
        assert_eq!(modified(Stat::ShakenAt, 60,2, [(&first[..], 1), (&second[..], 1)]), 77);
        assert_eq!(modified(Stat::ShakenAt, 60,2, [(&second[..], 1), (&first[..], 1)]), 77, "sources commute");
        // Scales add to each other; they do not compound.
        let twice = [modifier(Stat::FatigueRate, ModifierKind::Scale, 500, false), modifier(Stat::FatigueRate, ModifierKind::Scale, 500, false)];
        assert_eq!(modified(Stat::FatigueRate, 1000,2, [(&twice[..], 1)]), 2000);
        // Floor, not truncation, below zero.
        let down = [modifier(Stat::Persuasion, ModifierKind::Flat, -3, false), modifier(Stat::Persuasion, ModifierKind::Scale, -500, false)];
        assert_eq!(modified(Stat::Persuasion, 0,2, [(&down[..], 1)]), -2);
        // A scale cannot turn a quantity inside out.
        let gone = [modifier(Stat::RestRate, ModifierKind::Scale, -1500, false)];
        assert_eq!(modified(Stat::RestRate, 1000,2, [(&gone[..], 1)]), 0);
    }

    #[test]
    fn a_levelled_modifier_counts_once_for_each_level_of_its_source() {
        let fed = [modifier(Stat::FatigueRate, ModifierKind::Scale, -15, true), modifier(Stat::FatigueRate, ModifierKind::Scale, -4, false)];
        assert_eq!(modified(Stat::FatigueRate, 1000,2, [(&fed[..], 1)]), 981);
        assert_eq!(modified(Stat::FatigueRate, 1000,2, [(&fed[..], 4)]), 936);
        assert_eq!(modified(Stat::FatigueRate, 1000,2, [(&fed[..], 4), (&fed[..], 2)]), 902);
    }

    #[test]
    fn collected_modifiers_apply_to_each_base_with_the_same_floor_rounding() {
        let first=[modifier(Stat::Steadiness,ModifierKind::Flat,3,true),modifier(Stat::Steadiness,ModifierKind::Scale,125,true)];
        let second=[modifier(Stat::Steadiness,ModifierKind::Flat,-4,false),modifier(Stat::Steadiness,ModifierKind::Scale,-375,false)];
        let totals=ModifierTotals::collect(Stat::Steadiness,2,[(&first[..],2),(&second[..],5)]);
        for (base,expected) in [(-13,-10),(-3,-1),(0,1),(20,19),(40,36),(60,54),(80,71),(100,89)] {
            assert_eq!(totals.apply(base),expected);
        }
    }

    #[test]
    fn collected_modifiers_preserve_checked_result_overflow() {
        let scale=[modifier(Stat::RestRate,ModifierKind::Scale,1000,false)];
        let totals=ModifierTotals::collect(Stat::RestRate,2,[(&scale[..],1)]);
        for base in [i32::MAX,i32::MIN] {
            assert!(std::panic::catch_unwind(||totals.apply(base)).is_err());
            assert!(std::panic::catch_unwind(||modified(Stat::RestRate,base,2,[(&scale[..],1)])).is_err());
        }
    }

    #[test]
    fn unscaled_flat_totals_preserve_results_and_overflow() {
        for flat in [-17,0,17,i64::MIN,i64::MAX] {for base in [i32::MIN,-7,0,7,i32::MAX] {
            let expected=std::panic::catch_unwind(||i32::try_from(mul_div(i64::from(base)+flat,1000,1000)).expect("a modified stat fits"));
            let actual=std::panic::catch_unwind(||ModifierTotals {flat,scale:0}.apply(base));
            match (actual,expected) {(Ok(actual),Ok(expected))=>assert_eq!(actual,expected),(Err(_),Err(_))=>{},_=>panic!("unscaled total changed overflow behavior")}
        }}
    }

    #[test]
    fn one_source_moves_a_fight_attribute_by_two_at_most_and_several_add_up() {
        let will = Stat::Fight(FightAttribute::Will);
        let savour = [modifier(will, ModifierKind::Flat, 1, true)];
        assert_eq!(modified(will, 0,2, [(&savour[..], 1)]), 1);
        assert_eq!(modified(will, 0,2, [(&savour[..], 5)]), 2);
        let ruin = [modifier(will, ModifierKind::Flat, -2, false), modifier(will, ModifierKind::Flat, -2, false)];
        assert_eq!(modified(will, 0,2, [(&ruin[..], 1)]), -2);
        assert_eq!(modified(will, 10,2, [(&ruin[..], 1), (&ruin[..], 1), (&savour[..], 1)]), 7);
        // The clamp is on fight attributes alone.
        let nerve = [modifier(Stat::ShakenAt, ModifierKind::Flat, 1, true)];
        assert_eq!(modified(Stat::ShakenAt, 60,2, [(&nerve[..], 5)]), 65);
        assert_eq!(modified(Stat::Fight(FightAttribute::Might), 0,2, [(&savour[..], 5)]), 0);
    }

    #[test]
    fn every_authored_spelling_reads_and_an_unknown_one_names_what_is_wrong() {
        let skill = |name: &str| (name == "searching").then_some(SkillId(2));
        let habit = |name: &str| (name == "alcohol").then_some(HabitId(0));
        let weapon_type = |name: &str| (name == "curved-sword").then_some(WeaponTypeId(4));
        // A pastime may share its name with a food group; the pastime is the one meant.
        let pastime = |name: &str| match name { "fishing" => Some(PastimeId(3)), "sweet" => Some(PastimeId(5)), _ => None };
        let read = |spelling: &str| Stat::parse(spelling, skill, habit, weapon_type, pastime, |name|StressCauseName::parse(name).map(|cause|a2_base::ids::StressCauseId(cause as u16)));
        for (spelling, stat) in [("fatigue-rate", Stat::FatigueRate), ("rest-rate", Stat::RestRate), ("mending-rate", Stat::MendingRate), ("hp-recovery", Stat::HpRecovery),
            ("stress-gain", Stat::StressGain), ("stress-fade", Stat::StressFade), ("shaken-at", Stat::ShakenAt), ("leisure-need", Stat::LeisureNeed),
            ("warmth-gain", Stat::WarmthGain), ("persuasion", Stat::Persuasion), ("comfort-need", Stat::ComfortNeed),
            ("speed:searching", Stat::Speed(SkillId(2))), ("habit-gain:alcohol", Stat::HabitGain(HabitId(0))),
            ("xp-gain", Stat::XpGain), ("carry", Stat::Carry), ("belief-capacity", Stat::BeliefCapacity), ("haggle", Stat::Haggle),
            ("proficiency-gain:searching", Stat::ProficiencyGain(SkillId(2))), ("reach:searching", Stat::Reach(SkillId(2))), ("yield:searching", Stat::Yield(SkillId(2))),
            ("family-gain:curved-sword", Stat::FamilyGain(WeaponTypeId(4))), ("alcohol-tolerance", Stat::AlcoholTolerance),
            ("enjoys:fishing", Stat::Enjoys(PastimeId(3))), ("enjoys:sweet", Stat::Enjoys(PastimeId(5))), ("enjoys:fish", Stat::EnjoysFood(FoodGroup::Fish)), ("enjoys:red-meat", Stat::EnjoysFood(FoodGroup::RedMeat))] {
            assert_eq!(read(spelling), Ok(stat), "{spelling}");
        }
        for &cause in StressCauseName::ALL { assert_eq!(read(&format!("stress-gain:{}", cause.name())), Ok(Stat::StressGainFrom(a2_base::ids::StressCauseId(cause as u16)))); }
        for &attribute in FightAttribute::ALL { assert_eq!(read(attribute.name()), Ok(Stat::Fight(attribute))); }
        assert_eq!(read("luck"), Err(StatError::Stat("luck".into())));
        assert_eq!(read("carry:searching"), Err(StatError::Stat("carry:searching".into())));
        assert_eq!(read("stress-gain:boredom"), Err(StatError::Cause("boredom".into())));
        assert_eq!(read("speed:carpentry"), Err(StatError::Skill("carpentry".into())));
        assert_eq!(read("habit-gain:dice"), Err(StatError::Habit("dice".into())));
        assert_eq!(read("enjoys:chess"), Err(StatError::Enjoyed("chess".into())));
        assert_eq!(StatError::Enjoyed("chess".into()).to_string(), "unknown pastime or food group chess");
        for family in ["proficiency-gain", "reach", "yield"] { assert_eq!(read(&format!("{family}:carpentry")), Err(StatError::Skill("carpentry".into()))); }
        assert_eq!(read("family-gain:sword"), Err(StatError::WeaponType("sword".into())), "a weapon type is the pack's own, and this pack's is not that one");
        assert_eq!(StatError::WeaponType("whip".into()).to_string(), "unknown weapon type whip");
        assert_eq!(StatError::Skill("carpentry".into()).to_string(), "unknown skill carpentry");
        for &slot in ConditionSlot::ALL { assert_eq!(ConditionSlot::parse(slot.name()), Some(slot)); }
        assert_eq!(ConditionSlot::parse("snack"), None);
    }
}
