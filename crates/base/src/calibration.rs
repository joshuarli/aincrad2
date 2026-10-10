//! Shared global calibration controls and the baseline exported to complete profiles.
//!
//! Multipliers use thousandths: 500 is half, 1000 preserves authored values,
//! and 1500 adds half. Exact policy overrides apply after multipliers; None keeps
//! authored differences. Compilers bake effective values into fingerprinted packs.
//! Runtime decisions and resolvers read those packs, including archived runs.

pub mod profile;

/// Logical provenance entry identifying the effective calibration and creature classes.
pub const SOURCE_PATH:&str="@calibration/v1";

/// A rescue halts active decline for a short safety window. Cardinal
/// stores the calibrated duration in the stabilization status; runtime reads it there.
pub const STABILIZATION_TICKS:u32=120;

macro_rules! multipliers {
    ($name:ident { $($field:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct $name { $(pub $field: u32,)+ }
        impl $name {
            pub const NEUTRAL: Self = Self { $($field: 1000,)+ };
            fn write_identity(self, bytes: &mut Vec<u8>) { $(bytes.extend_from_slice(&self.$field.to_le_bytes());)+ }
        }
        impl Default for $name { fn default() -> Self { Self::NEUTRAL } }
    };
}
multipliers!(Pacing { travel, field_exploration, dungeon_exploration, work, guides, raid_notice, relationship_activities });
multipliers!(Combat { ordinary_vitality, ordinary_attributes, field_boss_vitality, field_boss_attributes, floor_boss_vitality, floor_boss_attributes, ordinary_damage, field_boss_damage, floor_boss_damage, ordinary_resilience, field_boss_resilience, floor_boss_resilience, ordinary_body_resilience, field_boss_body_resilience, floor_boss_body_resilience, player_vitality, player_attributes, weapons, weapon_upgrades, armor, durability });
multipliers!(Progression { level_cost, encounter_xp, discovery_xp, boss_xp, combat_learning, searching_learning, crafting_learning, fishing_learning, foraging_learning, aid_learning });
multipliers!(Economy { prices, rewards, starting_money, guild_costs });
multipliers!(Supplies { encounter_frequency, encounter_capacity, encounter_replenishment, drop_quantity, vendor_stock, forage_yield, fishing_stock, drop_chance, key_chance, chance_odds, encounter_group_count });
multipliers!(Recovery { fatigue, fatigue_recovery, health_recovery, wound_duration, remedy_healing });
multipliers!(Stress { gains, relief });
multipliers!(Knowledge { confidence, decay, prices, discovery });
multipliers!(Relationships { gains, decay });
multipliers!(Guilds { coordination_weights, fame_requirements, effects });
multipliers!(Agents { consideration_weights, goal_weights });
multipliers!(Conditions { duration, strength });
multipliers!(Renown { deed_gain, deed_decay });
multipliers!(Coordination { goal_patience, storylet_weights, storylet_cooldown, commitment_grace });
multipliers!(Difficulty { location, routes, traps, rooms, recipes, enemy_levels });
multipliers!(Habits { buildup, fade, thresholds, dry_days });
multipliers!(TrapKinds { disarm_threshold, harm, fatigue, reinforcements });
multipliers!(Dressings { points, uses });
multipliers!(Luck { draw_lean });

macro_rules! tuning_overrides {
    ($($field:ident: $ty:ty),+ $(,)?) => {
        /// Exact world tuning values, in the same units as the authored tuning block.
        /// HP overrides change the world health unit; use combat.player_vitality for
        /// combat survivability. Record caps and presentation weights are excluded.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
        #[serde(deny_unknown_fields)]
        pub struct TuningOverrides { $(#[serde(deserialize_with = "profile::required_option")] pub $field: Option<$ty>,)+ }
        impl TuningOverrides {
            pub const NONE: Self = Self { $($field: None,)+ };
            fn write_identity(self, bytes: &mut Vec<u8>) {
                $(match self.$field { Some(value) => {bytes.push(1); bytes.extend_from_slice(&u32::from(value).to_le_bytes());}, None => bytes.push(0) })+
            }

        }
        impl Default for TuningOverrides { fn default() -> Self { Self::NONE } }
    };
}
tuning_overrides!(
    hp_base: u16,
    hp_per_level: u16,
    xp_first_level: u16,
    xp_growth: u16,
    encounter_xp: u16,
    discovery_xp: u16,
    fled_xp_share: u16,
    hunt_fatigue: u16,
    explore_fatigue: u16,
    travel_fatigue: u16,
    fatigue_penalty_at: u16,
    rest_fatigue_per_hour: u16,
    rest_full_hp_minutes: u16,
    explore_minutes: u16,
    dungeon_explore_minutes: u16,
    repair_minutes: u16,
    write_guide_minutes: u16,
    copy_guide_minutes: u16,
    max_episode_minutes: u16,
    npc_success_multiplier: u16,
    npc_upgrade_fee: u16,
    npc_repair_fee: u16,
    prosthetic_fee: u16,
    player_repair_fee: u16,
    combat_skill_gain: u16,
    searching_skill_gain: u16,
    smithing_skill_gain: u16,
    boss_reset_minutes: u16,
    career_margin: u16,
    method_margin: u16,
    trait_drift_limit: u16,
    confidence_tell: u16,
    gossip_facts: u16,
    default_retreat_below: u16,
    default_potion_below: u16,
    gate_fee: u16,
    career_reviews: u8,
    assumption_confidence: u16,
    emergency_hp: u16,
    emergency_fatigue: u16,
    offer_threshold: u16,
    proposal_threshold: u16,
    obligation_base: u16,
    obligation_loyalty_weight: u16,
    obligation_relationship_weight: u16,
    offer_trait_threshold: u16,
    raid_grace_minutes: u16,
    raid_notice_minutes: u16,
    hop_decay: u16,
    relationship_familiarity_decay: u16,
    relationship_trust_decay: u16,
    relationship_affinity_decay: u16,
    last_attack_envy_divisor: u16,
    narrow_survival_hp_threshold: u16,
    wealth_loss_threshold: u16,
    trait_drift_significance: u16,
    knowledge_sales_week_target: u16,
    player_upgrade_success_base: u16,
    player_upgrade_skill_divisor: u16,
    smithing_success_gain_multiplier: u16,
    conflicting_evidence_divisor: u16,
    misinformation_trust_divisor: u16,
    encounter_group_danger_after: u16,
    encounter_group_danger_cap: u16,
    belief_capacity_step: u16,
    haggle_step: u16,
    persuasion_weight: u16,
    weapon_type_margin: u16,
 );

/// Global boss entry asks. None preserves each boss's authored minimum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BossAsks {
    #[serde(deserialize_with = "profile::required_option")] pub floor_min_size: Option<u16>, #[serde(deserialize_with = "profile::required_option")] pub floor_min_level: Option<u16>,
    #[serde(deserialize_with = "profile::required_option")] pub field_min_size: Option<u16>, #[serde(deserialize_with = "profile::required_option")] pub field_min_level: Option<u16>,
}
impl BossAsks {
    fn write_identity(self, bytes: &mut Vec<u8>) {
        for value in [self.floor_min_size, self.floor_min_level, self.field_min_size, self.field_min_level] {
            match value {Some(value) => {bytes.push(1);bytes.extend_from_slice(&value.to_le_bytes());}, None => bytes.push(0)}
        }
    }
}

/// Intrinsic flat accuracy bonuses apply to each creature of the category.
/// Signed points add to accuracy; they do not multiply existing penalties.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Accuracy { pub ordinary: i32, pub field_boss: i32, pub floor_boss: i32 }

macro_rules! world_policy {
    ($name:ident $(<$lt:lifetime>)? { $($field:ident: $ty:ty),* $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
        pub struct $name $(<$lt>)? { $(pub $field: Option<$ty>,)* }
        impl $(<$lt>)? $name $(<$lt>)? {
            pub const NONE: Self = Self { $($field: None,)* };
            pub fn active(&self) -> bool { false $(|| self.$field.is_some())* }
            fn write_identity(&self, bytes: &mut Vec<u8>) {
                $(match self.$field { None => bytes.push(0), Some(value) => {bytes.push(1);PolicyIdentity::policy_identity(value,bytes);} })*
            }
        }
        impl $(<$lt>)? Default for $name $(<$lt>)? { fn default() -> Self { Self::NONE } }
    };
}
trait PolicyIdentity { fn policy_identity(self, bytes: &mut Vec<u8>); }
macro_rules! policy_integer_identity {
    ($($ty:ty),*) => { $(impl PolicyIdentity for $ty {
        fn policy_identity(self, bytes: &mut Vec<u8>) { bytes.extend_from_slice(&self.to_le_bytes()); }
    })* };
}
policy_integer_identity!(u8, u16, u32, i8, i16);
impl<T: PolicyIdentity + Copy, const N: usize> PolicyIdentity for [T; N] {
    fn policy_identity(self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&(N as u64).to_le_bytes());
        for value in self { value.policy_identity(bytes); }
    }
}
impl<T: PolicyIdentity + Copy> PolicyIdentity for &[T] {
    fn policy_identity(self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&(self.len() as u64).to_le_bytes());
        for value in self { value.policy_identity(bytes); }
    }
}

world_policy!(FarePolicy {
    arrive_grade: u8,
    ration_fed: u16,
    ration_grade: u8,
    ration_savour: u16,
    plain_difficulty: u16,
    raw_risk: u16,
    game_chance: u16,
    last_meals: u8,
    repeat_savour: u16,
    shop_grade: u8,
    house_grade: u8,
    comfort_grade: u8,
    fine_grade: u8,
    favourite_multiple: u16,
    favourite_odds: u16,
    drinking_age: u8,
    tolerance: u16,
    tipsy_share: u16,
    habit_tolerance: u16,
    slip_chance: u16,
    loose_proposals: u16,
    eat_score: u16,
    drink_score: u16,
    cup_score: u16,
    fed_margin: u16,
    departure_margin: u16,
    meal_budget: u16,
    cup_budget: u16,
    drink_budget: u16,
    reserve_meals: u8,
    cup_from: u16,
    cup_until: u16,
    cup_habit: u16,
    cup_ambition: u16,
    evening_from: u16,
    drink_sociability: u16,
    drink_stress: u16,
});

world_policy!(HouseholdPolicy<'a> {
    bed_comfort: &'a [u8],
    bed_price: &'a [u16],
    bed_rest: &'a [u16],
    tenure_comfort_cap: &'a [u8],
    tenure_places: &'a [u16],
    places_stack: u16,
    places_stock: u16,
    places_parts: u8,
    places_remedy: u8,
    storing_places: &'a [u16],
    storing_per_grade: &'a [u16],
    keeps_places: &'a [u16],
    comfort_need: u8,
    badly_short: u8,
    night_minutes: u16,
    evict_after: u8,
    estate_markdown: u16,
    estate_days: u8,
    station_shift: i8,
    reserve_weeks: u8,
    room_nights: u16,
    bedtime_fatigue: u16,
    leave_after_nights: u8,
    heir_affinity: i16,
});

world_policy!(MaterialsRulesPolicy<'a> {
    stock_spread: u16,
    stock_swing: u16,
    game_grades: &'a [u16],
    third_slot_level: u8,
    chest_notice: u16,
    lesson_minutes: u16,
    lesson_fee: u16,
    loan_minutes: u16,
    order_days: u8,
    order_markup: u16,
    order_offer: u16,
    book_resale: u16,
    purchase_share: u16,
    hunt_hours: u8,
    leaning: u16,
    errand_grade: u8,
    apprentice_fee: u16,
    apprentice_days: u16,
    apprentice_max_days: u16,
    apprentice_labour: u16,
    apprentice_lesson_gain: u16,
    graduation_lessons: u16,
    pupils_for_name: u16,
});

world_policy!(CrimePolicy {
    theft_strain: u16,
    bribe_strain: u16,
    lie_strain: u16,
    stolen_sale_share: u16,
    lift_notice: u16,
    take_notice: u16,
    accusation_threshold: u16,
    accusation_base: u16,
    accusation_name_weight: u16,
    penance_days: u16,
    bribe_break_odds: u16,
    bribe_price: u16,
    theft_col: u16,
    robbery_fear: u16,
    restitution: u32,
    evil_chance: u16,
    selfless_chance: u16,
    vain_chance: u16,
    light_fingered_chance: u16,
});

world_policy!(ViolencePolicy {
    passing_strain: u16,
    harm_strain: u16,
    kill_strain: u16,
    duel_kill_strain: u16,
    righteous_kill_strain: u16,
    evil_kill_ease: u16,
    kill_ceiling: i16,
    unseen_kill_karma: i16,
    righteousness_karma: i16,
    duel_kill_karma: i16,
    duel_fame_divisor: u16,
    vengeance_days: u16,
    equal_strength: u16,
    callous_strain: u16,
});

world_policy!(RenownPolicy {
    karma_limit: i16,
    karma_settle: u16,
    board_days: u16,
    board_size: u16,
    board_confidence: u16,
    brag_confidence: u16,
    proposal_weight: u16,
    cost_threshold: u32,
    envy: u16,
    failure_strain: u16,
    fortune_odds: u16,
});

world_policy!(BandsPolicy {
    dues: u8,
    store_places: u16,
    invitation_affinity: i16,
    leave_affinity: i16,
    reserve_col: u32,
});

world_policy!(WhimsyPolicy {
    notice: u16,
    chance: u16,
    echo_chance: u16,
    cooldown_minutes: u16,
    first_grade: u8,
    picnic_grade: u8,
    echo_grade: u8,
    keepsake_comfort: u16,
});

world_policy!(CraftingPolicy {
    grade_step: u16,
    input_bonus: u8,
    quality_per_grade: u16,
    practice_gain: u16,
    age_days: u8,
    age_cap: u8,
    work_out_margin: u16,
    work_out_minutes: u16,
    take_apart_base: u16,
    take_apart_floor: u16,
    maker_discount: u16,
    stock_pieces: u8,
    collect_urgency: u16,
    cook_urgency: u16,
    campfire_cap: u8,
    public_kitchen_cap: u8,
    home_kitchen_cap: u8,
});

world_policy!(CounterPolicy {
    diners_per_hour: u16,
    menu_lines: u8,
    stall_grade: u8,
    stall_price: u16,
    stall_fee: u16,
    restaurant_kitchen_cap: u8,
    markup: u16,
    signature_grade: u8,
    signature_praise: u16,
    regular_visits: u16,
});

world_policy!(PatronagePolicy {
    want_days: u8,
    want_markup: u16,
    alms_below: u16,
    alms_wait: u16,
    out_of_season: u16,
    review_days: u8,
    review_stands: u16,
    praise_stars: u8,
    pan_stars: u8,
    critic_curiosity: u16,
});

world_policy!(MedicinePolicy<'a> {
    quality_hand: u8,
    quality_step: u8,
    quality_per_grade: u8,
    place_points: &'a [i8],
    mends: [u16; 6],
    close_days: u8,
    chance: [u16; 6],
    rise: [u16; 6],
    severity: [u16; 3],
    stage_throws_off: &'a [u16],
    stage_cures_at: &'a [u8],
    stage_fee: &'a [u16],
    poultice_cures: u8,
    rot_limb: u16,
    bleeding_out_minutes: u16,
    bleeding_out_floor: u16,
    bleeding_out_heavy: u8,
    town_healer_quality: u8,
    town_healer_visit: u16,
    town_healer_staunch: u16,
    practice_share: u16,
    practice_level: u8,
    forage_per_hour: u16,
    forage_skill: u16,
    forage_aid: u16,
    forage_gain: u16,
    forage_encounters: u16,
    forage_discovery: u16,
});

world_policy!(AnglingPolicy {
    skill_gain: u16,
    empty_at_novice: u16,
    empty_at_master: u16,
    rare_shift: u16,
    grade_step: u16,
    grade_luck: u16,
    contest_rounds: u8,
    contest_even: u16,
    contest_floor: u16,
    contest_cap: u16,
    rod_pull: u16,
    find_base: u16,
    worth_by_grade: [u16; 5],
    cook_premium: u16,
    ask_premium: u16,
    bait_stock: u16,
    creel: u16,
});

world_policy!(ApothecaryPolicy {
    pack_places: u16,
    pack_per_carry: u16,
    belt_places: u8,
    draught_sick_share: u16,
    per_grade: u16,
    kit_places: u8,
    kit_units: u8,
    kit_units_per_danger: u8,
    kit_far_minutes: u16,
    loot_room: u8,
    spend_share: u16,
    drink_below: u16,
    shelf_stock: u16,
    first_aid_step: u16,
    first_aid_care: u16,
    first_aid_mends: u16,
    first_aid_speed: u16,
    first_aid_gain: u16,
    first_aid_devotion: u8,
});

world_policy!(NervePolicy<'a> {
    support_fatigue:u16,
    gain_share: u16,
    shaken_morale: u16,
    level_thresholds: &'a [u16],
    standing_effect_amounts: &'a [i16],
    hold_odds: u16,
    resolve_step: u16,
    reprieve_minutes: u16,
    comfort_eases: u16,
    bath_share: u16,
    drink_return: u16,
    confide_eases: u16,
    wake_cost: u16,
    confide_days: u8,
    trust_from: i16,
    witness_strain: u16,
    quiet_eases: u16,
    camp_eases: u16,
});

world_policy!(RelationshipsPolicy {
    date_minutes: u16,
    wedding_minutes: u16,
    intimacy_minutes: u16,
    reconcile_minutes: u16,
    care_minutes: u16,
    date_affinity: i16,
    marriage_affinity: i16,
    marriage_trust: i16,
    intimacy_affinity: i16,
    familiarity: u16,
    dates_before_marriage: u8,
    date_cost: u32,
    wedding_cost: u32,
    care_eases: u16,
    care_recovers: u16,
    company_affinity: i16,
    company_trust: i16,
    betrayal_trust: i16,
    separation_trust: i16,
    forgive_trust: i16,
    recovery_trust: i16,
    invitation_days: u8,
    faithfulness: u16,
    affair_interest: u16,
    accusation_confidence: u16,
    grief_strain: u16,
    guilt_strain: u16,
    cooldown_days: u8,
});

world_policy!(GuildsPolicy<'a> {
    dismissal_cost:u32,
    registration_members: u8,
    registration_fame: u32,
    registration_fee: u32,
    probation_days: u16,
    mess_minute: u16,
    aim_weight: u16,
    member_weight: i16,
    standing_benefit: i16,
    standing_cost: i16,
    grievance_weight: i16,
    leave_standing: i16,
    meeting_minutes: u16,
    backing_threshold: i16,
    prestige_shelter_penalty: u32,
    level_members: &'a [u8],
    level_officers: &'a [u8],
    level_standards: &'a [u8],
    level_works: &'a [u8],
    level_prestige: &'a [u32],
    level_fee: &'a [u32],
    level_weekly: &'a [u32],
    work_cost: &'a [u32],
    work_upkeep: &'a [u32],
    work_effect: &'a [i16],
    standard_cost: &'a [u32],
    standard_cooldown_days: &'a [u16],
    standard_effect: &'a [i16],
});

world_policy!(DungeonPolicy {
    notice_walking: u16,
    notice_searching: u16,
    rearm_minutes: u32,
    rest_heals: u16,
    rest_eases: u16,
    practice: u16,
});

world_policy!(LeisurePolicy<'a> {
    strain: &'a [u16],
    grief_from: i16,
    grief_days: u8,
    grief_warmest: u16,
    homesick_first_day: u16,
    homesick_every_days: u16,
    homesick_from: u16,
    good_spirits_below: u16,
    worn_down_at: u16,
    broken_at: u16,
    broken_days: u8,
    freshness_per_repeat: u16,
    freshness_days: u8,
    freshness_floor: u16,
    company_from: i16,
    company_bonus: u16,
    comfort_step: u16,
    comfort_town: u8,
    feast_bonus: u16,
    practice_per_hour: u16,
    weather_clear_eases: u16,
    weather_rain_indoors: u16,
    weather_fog_danger: u16,
    lifestyle_fade_days: u16,
    seek_relax_from: u16,
    seek_urge_per_stress: u16,
    seek_evening_from: u16,
    seek_evening_urge: u16,
    seek_hours: u8,
    seek_daily_minutes: u16,
    seek_travel_from: u16,
    seek_walk_minutes: u16,
    day_wake: u16,
    day_night_from: u16,
    day_late_per_level: u16,
    day_night_urge: u16,
    day_work_urge: u16,
    day_keep_days: u8,
    day_meals: u8,
    outing_notice_minutes: u16,
    outing_window_minutes: u16,
    spar_below: u16,
});

world_policy!(FightingPolicy {
    feared_danger_per_level: u16,
});

world_policy!(PopulationPolicy<'a> {
    gender_weights: &'a [u16],
    background_weights: &'a [u16],
    weapon_type_weights: &'a [u16],
    purchase_weights: &'a [u16],
    starting_kit_quantities: &'a [u16],
    temperament_ranges: &'a [[u16;3]],

    wallet: u32,
    friend_count: u16,
    friend_min: u16,
    friend_max: u16,
    sheet_budget: u8,
    refund_cap: u16,
    flaw_chance: u16,
    flaw_level_two: u16,
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize)]
pub struct WorldPolicies<'a> {
    pub fare: FarePolicy,
    pub household: HouseholdPolicy<'a>,
    pub materials_rules: MaterialsRulesPolicy<'a>,
    pub crime: CrimePolicy,
    pub violence: ViolencePolicy,
    pub renown: RenownPolicy,
    pub bands: BandsPolicy,
    pub whimsy: WhimsyPolicy,
    pub crafting: CraftingPolicy,
    pub counter: CounterPolicy,
    pub medicine: MedicinePolicy<'a>,
    pub angling: AnglingPolicy,
    pub apothecary: ApothecaryPolicy,
    pub nerve: NervePolicy<'a>,
    pub relationships: RelationshipsPolicy,
    pub guilds: GuildsPolicy<'a>,
    pub dungeon: DungeonPolicy,
    pub leisure: LeisurePolicy<'a>,
    pub fighting: FightingPolicy,
    pub population: PopulationPolicy<'a>,
    pub patronage: PatronagePolicy,
}
impl<'a> WorldPolicies<'a> {
    pub const NONE: Self = Self {
        fare: FarePolicy::NONE,
        household: HouseholdPolicy::NONE,
        materials_rules: MaterialsRulesPolicy::NONE,
        crime: CrimePolicy::NONE,
        violence: ViolencePolicy::NONE,
        renown: RenownPolicy::NONE,
        bands: BandsPolicy::NONE,
        whimsy: WhimsyPolicy::NONE,
        crafting: CraftingPolicy::NONE,
        counter: CounterPolicy::NONE,
        medicine: MedicinePolicy::NONE,
        angling: AnglingPolicy::NONE,
        apothecary: ApothecaryPolicy::NONE,
        nerve: NervePolicy::NONE,
        relationships: RelationshipsPolicy::NONE,
        guilds: GuildsPolicy::NONE,
        dungeon: DungeonPolicy::NONE,
        leisure: LeisurePolicy::NONE,
        fighting: FightingPolicy::NONE,
        population: PopulationPolicy::NONE,
        patronage: PatronagePolicy::NONE,
    };
    fn write_identity(&self, bytes: &mut Vec<u8>) {
        self.fare.write_identity(bytes);
        self.household.write_identity(bytes);
        self.materials_rules.write_identity(bytes);
        self.crime.write_identity(bytes);
        self.violence.write_identity(bytes);
        self.renown.write_identity(bytes);
        self.bands.write_identity(bytes);
        self.whimsy.write_identity(bytes);
        self.crafting.write_identity(bytes);
        self.counter.write_identity(bytes);
        self.medicine.write_identity(bytes);
        self.angling.write_identity(bytes);
        self.apothecary.write_identity(bytes);
        self.nerve.write_identity(bytes);
        self.relationships.write_identity(bytes);
        self.guilds.write_identity(bytes);
        self.dungeon.write_identity(bytes);
        self.leisure.write_identity(bytes);
        self.fighting.write_identity(bytes);
        self.population.write_identity(bytes);
        self.patronage.write_identity(bytes);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Calibration<'a> {
    pub habits: Habits,
    pub trap_kinds: TrapKinds,
    pub dressings: Dressings,
    pub luck: Luck,
    pub conditions: Conditions,
    pub renown: Renown,
    pub coordination: Coordination,
    pub world_physics: WorldPhysics,
    pub battle_physics: BattlePhysics,
    pub curves: CurvePolicies<'a>,
    pub progression_tables: ProgressionTables,
    /// Lowest graded remedy potency, in multiplier thousandths.
    pub remedy_grade_floor: u16,
    pub agent_scoring: AgentScoring,
    pub doctrine_scoring: DoctrineScoring,
    pub pacing: Pacing,
    pub combat: Combat,
    pub progression: Progression,
    pub economy: Economy,
    pub supplies: Supplies,
    pub recovery: Recovery,
    pub stress: Stress,
    pub knowledge: Knowledge,
    pub relationships: Relationships,
    pub guilds: Guilds,
    pub agents: Agents,
    pub difficulty: Difficulty,
    pub boss_asks: BossAsks,
    pub accuracy: Accuracy,
    pub world_policy: WorldPolicies<'a>,
    pub battle_policy: BattlePolicies<'a>,
    pub tuning: TuningOverrides,
}

/// Neutral authored quantities and exact overrides. Packed mechanics without an
/// authored source use the central defaults, so they have no second baseline.
impl<'a> Default for Calibration<'a> {
    fn default() -> Self {
        Self {
            habits: Habits::NEUTRAL,
            trap_kinds: TrapKinds::NEUTRAL,
            dressings: Dressings::NEUTRAL,
            luck: Luck::NEUTRAL,
            conditions: Conditions::NEUTRAL,
            renown: Renown::NEUTRAL,
            coordination: Coordination::NEUTRAL,
            world_physics: CALIBRATION.world_physics,
            battle_physics: CALIBRATION.battle_physics,
            curves: CurvePolicies::NONE,
            progression_tables: ProgressionTables::NONE,
            remedy_grade_floor: CALIBRATION.remedy_grade_floor,
            agent_scoring: CALIBRATION.agent_scoring,
            doctrine_scoring: CALIBRATION.doctrine_scoring,
            pacing: Pacing::NEUTRAL,
            combat: Combat::NEUTRAL,
            progression: Progression::NEUTRAL,
            economy: Economy::NEUTRAL,
            supplies: Supplies::NEUTRAL,
            recovery: Recovery::NEUTRAL,
            stress: Stress::NEUTRAL,
            knowledge: Knowledge::NEUTRAL,
            relationships: Relationships::NEUTRAL,
            guilds: Guilds::NEUTRAL,
            agents: Agents::NEUTRAL,
            difficulty: Difficulty::NEUTRAL,
            boss_asks: BossAsks::default(),
            accuracy: Accuracy::default(),
            world_policy: WorldPolicies::NONE,
            battle_policy: BattlePolicies::NONE,
            tuning: TuningOverrides::NONE,
        }
    }
}

/// The default producer profile. Rates and counts use multiplier
/// thousandths; durations use multiplier thousandths of authored minutes or days.
/// Keep neutral values when comparing authored content with the same executable.
pub const CALIBRATION: Calibration<'static> = Calibration {
    habits: Habits {
        buildup: 1000,
        fade: 1000,
        thresholds: 1000,
        dry_days: 1000,
    },
    trap_kinds: TrapKinds {
        disarm_threshold: 1000,
        harm: 1000,
        fatigue: 1000,
        reinforcements: 1000,
    },
    dressings: Dressings {
        points: 1000,
        uses: 1000,
    },
    luck: Luck {
        draw_lean: 1000,
    },
    // Duration scales world minutes, status lifetimes and explicit application ticks.
    // Strength scales modifiers and numeric status effects; recovery/stress factors also apply.
    conditions: Conditions {
        duration: 1000,
        strength: 1000,
    },
    renown: Renown {
        deed_gain: 1000,
        deed_decay: 1000,
    },
    coordination: Coordination {
        goal_patience: 1000,
        storylet_weights: 1000,
        storylet_cooldown: 1000,
        commitment_grace: 1000,
    },
    world_physics: WorldPhysics {
        fallback_retail_share: 2000,
        guild_combat_order_days: 7,
        lifestyle_demotion_share: 500,
        treatment_min_time_share: 100,
        forage_grade_skill_divisor: 2,
        forage_grade_jitter_span: 2,
        cultured_domains: 3,
        birth_flaw_draws: 2,
        guild_missed_fee_downgrade: 2,
        affair_denial_confidence_share: 500,
        rare_fish_success_grade: 3,
        fight_attribute_step: 2,
        withdrawal_hold_after_days: 2,
        starting_tavern_talk: 1,
        gossip_partner_jitter_span: 100,
        prior_friend_familiarity: 600,
        prior_friend_trust: 400,
        prior_friend_affinity: 400,
        prior_friend_respect: 0,
        guarded_sharing_secrecy: 300,
        tool_turn_vitality_below: 500,
        tool_turn_min_foes: 3,
        rejected_turn_wait_minutes: 30,
        tavern_rent_nights: 10,
        tavern_standing_start: 400,
        tavern_standing_patron: 60,
        tavern_standing_keeper: 200,
        tavern_standing_event: 250,
        tavern_standing_weight: 200,
        tavern_walk_per_standing: 10,
        tavern_regular_evenings: 3,
        tavern_regulars: 8,
        tab_nights: 2,
        tab_days: 7,
        tab_patrons: 4,
        keep_reserve_weeks: 3,
        keep_loss_weeks: 2,
        keep_sociability: 650,
        keep_guild_loyalty: 600,
        battle_tick_millis: 1000,
    },
    battle_physics: BattlePhysics {
        narrow_melee_capacity: 2,
        armor_worn_protection_floor: 500,
        flee_fleet_weight: 100,
        pressed_stress_vitality_below: 100,
        wounded_integrity_estimate: 600,
        crippled_integrity_estimate: 250,
    },

    curves: CurvePolicies::NONE,
    progression_tables: ProgressionTables::NONE,
    remedy_grade_floor: 100,
    agent_scoring: AgentScoring {
        broken_weapon_attack_share: 500,
        career_shock_margin_share: 500,
        career_shock_reviews_share: 500,
        maker_spare_stock: 2,
        home_trade_weight: 2,
        home_quiet_weight: 1,
        home_company_weight: 1,
        sleep_purchase_stress_share: 750,
        guild_offer_days: 7,
        fish_sale_lots: 4,
        herb_sale_lots: 4,
        storylet_offer_limit: 2,
        raid_call_route_limit: 4,
        evening_drink_servings: 8,
        medic_herb_stock_multiple: 2,
        spare_bandage_minimum: 2,
        herb_refill_share: 500,
        read_book_priority: 900,
        third_skill_slot_priority: 850,
        withdraw_materials_priority: 800,
        take_errand_priority: 700,
        buy_book_priority: 600,
        buy_stock_priority: 550,
        ask_stock_dealer_priority: 560,
        sell_bulk_stock_priority: 380,
        fill_key_order_priority: 500,
        open_chest_priority: 450,
        seek_key_priority: 420,
        place_key_order_priority: 400,
        teach_recipe_priority: 350,
        enter_cook_off_priority: 400,
        pass_on_book_priority: 250,
        leave_home_priority: 70,
        rent_home_priority: 60,
        claim_bequest_priority: 55,
        retrieve_weapon_priority: 45,
        furnish_home_priority: 40,
        buy_home_storage_priority: 35,
        invite_tenant_priority: 30,
        name_heir_priority: 20,
        stow_home_goods_priority: 10,
        drink_remedy_priority: 80,
        set_wound_priority: 62,
        unload_full_pack_priority: 58,
        brew_remedy_priority: 36,
        steady_nerve_priority: 34,
        salve_wound_priority: 32,
        buy_home_remedy_priority: 26,
        slot_remedy_skill_priority: 24,
        sleeping_remedy_priority: 22,
        poultice_priority: 70,
        open_medic_practice_priority: 30,
        forage_herbs_priority: 28,
        sell_herbs_priority: 20,
        sell_catch_priority: 900,
        sell_drink_priority: 400,
        sell_makings_priority: 400,
        buy_fishing_bait_priority: 800,
        lesson_surplus_bonus: 500,
        lesson_refused_value: -1000,
        lesson_surplus_limit: 1000,
        useful_book_loan_value: 1000,
        unwanted_book_loan_value: -1000,
        quiet_home_boldness: 500,
        information_reliability_midpoint: 500,
        danger_level_weight: 100,
        sleeping_remedy_stress_share: 500,
        vengeance_nerve_level: 4,
        guild_attack_without_oath_value: -1000,
        tenancy_refusal_margin: 1000,
        offer_apprenticeship_priority: 340,
        apprentice_work_priority: 1000,
        apprenticeship_value: 600,
        master_proficiency: 100,
        master_lead: 50,
        table_friend_meals: 3,
        place_ingredient_order_priority: 390,
        fill_ingredient_order_priority: 500,
        critic_review_priority: 300,
        guild_cohesion: GuildCohesionScoring {
            loyalty_weight: 800,
            sociability_weight: 600,
            pride_weight: 1200,
            leadership_weight: 1000,
            leader_fame_weight: 600,
            standing_weight: 1000,
            prestige_scale: 100_000_000,
            leader_fame_scale: 100_000,
            maximum: 4000,
            leader_resolve_multiplier: 1500,
            contribution_share: 200,
            prestige_ambition_weight: 3600,
        },
    },
    doctrine_scoring: DoctrineScoring {
        heartened_damage_startup_weight: 1,
        tide_damage_startup_weight: 1,
        tide_defense_weight: 1,
        fallen_target_damage: 50,
        active_target_damage: 1000,
        injured_target_damage_bonus: 300,
        exposed_target_damage_bonus: 400,
        focused_companion_damage_bonus: 150,
        focused_companion_cap: 3,
        engaged_target_damage_bonus: 100,
        ordered_focus_damage_bonus: 500,
        threat_damage_bonus: 100,
        threat_damage_cap: 5,
        guarded_target_damage_penalty: 200,
        active_target_control: 900,
        incoming_threat_defense: 1400,
        unthreatened_defense: 250,
        defense_injury_share: 500,
        healing_injury_weight: 2,
        downed_ally_treatment: 2500,
        standing_ally_treatment: 600,
        engaged_mobility: 100,
        unengaged_mobility: 1200,
        broken_morale_escape: 4000,
        escape_injury_share: 250,
        ordered_retreat_escape_bonus: 2500,
        active_ally_support: 700,
        unsteady_ally_speech: 1100,
        steady_ally_speech: 200,
        idle_work: 100,
        cautious_defense_baseline: 1500,
        low_resource_cost_multiple: 2,
        low_resource_utility_share: 750,
    },

    pacing: Pacing {
        travel: 1000,
        field_exploration: 1000,
        dungeon_exploration: 1000,
        work: 1000,
        guides: 1000,
        raid_notice: 2000,
        relationship_activities: 1000,
    },
    // Damage scales normal strike force after derived power, before defenses.
    // Unavoidable ongoing harm keeps its authored amount; body resilience scales bulk and blood.
    combat: Combat {
        ordinary_vitality: 1000,
        ordinary_attributes: 1000,
        field_boss_vitality: 1000,
        field_boss_attributes: 1000,
        floor_boss_vitality: 1000,
        floor_boss_attributes: 1000,
        ordinary_damage: 1000,
        field_boss_damage: 1000,
        floor_boss_damage: 1000,
        ordinary_resilience: 1000,
        field_boss_resilience: 1000,
        floor_boss_resilience: 1000,
        ordinary_body_resilience: 1000,
        field_boss_body_resilience: 1000,
        floor_boss_body_resilience: 1000,
        player_vitality: 1000,
        player_attributes: 1000,
        weapons: 1000,
        weapon_upgrades: 1000,
        armor: 1000,
        durability: 1000,
    },
    progression: Progression {
        level_cost: 1000,
        encounter_xp: 1000,
        discovery_xp: 1000,
        boss_xp: 1000,
        combat_learning: 1000,
        searching_learning: 1000,
        crafting_learning: 1000,
        fishing_learning: 1000,
        foraging_learning: 1000,
        aid_learning: 1000,
    },
    economy: Economy {
        prices: 1000,
        rewards: 1000,
        starting_money: 1000,
        guild_costs: 1000,
    },
    supplies: Supplies {
        encounter_frequency: 500,
        encounter_capacity: 1000,
        encounter_replenishment: 1000,
        drop_quantity: 2000,
        vendor_stock: 1000,
        forage_yield: 1000,
        fishing_stock: 1000,
        drop_chance: 1000,
        key_chance: 1000,
        chance_odds: 1000,
        encounter_group_count: 1000,
    },
    recovery: Recovery {
        fatigue: 1000,
        fatigue_recovery: 1000,
        health_recovery: 1000,
        wound_duration: 1000,
        remedy_healing: 1000,
    },
    stress: Stress {
        gains: 1000,
        relief: 1000,
    },
    knowledge: Knowledge {
        confidence: 1000,
        decay: 1000,
        prices: 1000,
        discovery: 1000,
    },
    relationships: Relationships {
        gains: 1000,
        decay: 1000,
    },
    guilds: Guilds {
        coordination_weights: 2000,
        fame_requirements: 1000,
        // Numeric bonus/cost strength. Rates scale their deviation from the neutral1000.
        effects: 1000,
    },
    agents: Agents {
        consideration_weights: 1000,
        goal_weights: 1000,
    },
    difficulty: Difficulty {
        location: 1000,
        routes: 1000,
        traps: 1000,
        rooms: 1000,
        recipes: 1000,
        enemy_levels: 1000,
    },
    boss_asks: BossAsks {
        floor_min_size: None,
        floor_min_level: None,
        field_min_size: None,
        field_min_level: None,
    },
    accuracy: Accuracy {
        ordinary: 0,
        field_boss: 0,
        floor_boss: 0,
    },
    world_policy: WorldPolicies::NONE,
    battle_policy: BattlePolicies::NONE,
    // Put exact scalar overrides here, for example raid_grace_minutes: Some(90).
    tuning: TuningOverrides {
        raid_grace_minutes: Some(180),
        gossip_facts: Some(2),
        ..TuningOverrides::NONE
    },
};

impl<'a> Calibration<'a> {
    pub fn identity_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"aincrad2-calibration-v1");
        bytes.extend_from_slice(&self.remedy_grade_floor.to_le_bytes());
        self.pacing.write_identity(&mut bytes);
        self.combat.write_identity(&mut bytes);
        self.progression.write_identity(&mut bytes);
        self.economy.write_identity(&mut bytes);
        self.supplies.write_identity(&mut bytes);
        self.recovery.write_identity(&mut bytes);
        self.stress.write_identity(&mut bytes);
        self.knowledge.write_identity(&mut bytes);
        self.relationships.write_identity(&mut bytes);
        self.guilds.write_identity(&mut bytes);
        self.agents.write_identity(&mut bytes);
        for offset in [self.accuracy.ordinary, self.accuracy.field_boss, self.accuracy.floor_boss] { bytes.extend_from_slice(&offset.to_le_bytes()); }
        self.difficulty.write_identity(&mut bytes);
        self.boss_asks.write_identity(&mut bytes);
        self.tuning.write_identity(&mut bytes);
        self.world_policy.write_identity(&mut bytes);
        self.battle_policy.write_identity(&mut bytes);
        self.conditions.write_identity(&mut bytes);
        self.habits.write_identity(&mut bytes);
        self.trap_kinds.write_identity(&mut bytes);
        self.dressings.write_identity(&mut bytes);
        self.luck.write_identity(&mut bytes);
        self.renown.write_identity(&mut bytes);
        self.coordination.write_identity(&mut bytes);
        self.world_physics.write_identity(&mut bytes);
        self.battle_physics.write_identity(&mut bytes);
        self.curves.write_identity(&mut bytes);
        self.progression_tables.write_identity(&mut bytes);
        self.agent_scoring.write_identity(&mut bytes);
        self.doctrine_scoring.write_identity(&mut bytes);
        bytes
    }
}

/// Personal attachment to a community uses held leadership and posted prestige.
/// Weights and the leadership multiplier use thousandths. Normalization scales
/// give a name half of its asymptotic one-thousand-point influence; final utility is bounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GuildCohesionScoring {
    #[schemars(range(min = 0))]
    pub loyalty_weight: i32,
    #[schemars(range(min = 0))]
    pub sociability_weight: i32,
    #[schemars(range(min = 0))]
    pub pride_weight: i32,
    #[schemars(range(min = 0))]
    pub leadership_weight: i32,
    #[schemars(range(min = 0))]
    pub leader_fame_weight: i32,
    #[schemars(range(min = 0))]
    pub standing_weight: i32,
    #[schemars(range(min = 1))]
    pub prestige_scale: u32,
    #[schemars(range(min = 1))]
    pub leader_fame_scale: u32,
    #[schemars(range(min = 1, max = 32767))]
    pub maximum: i32,
    pub leader_resolve_multiplier: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub contribution_share: u16,
    #[schemars(range(min = 0))]
    pub prestige_ambition_weight: i32,
}
impl GuildCohesionScoring {
    fn write_identity(self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self.loyalty_weight.to_le_bytes());
        bytes.extend_from_slice(&self.sociability_weight.to_le_bytes());
        bytes.extend_from_slice(&self.pride_weight.to_le_bytes());
        bytes.extend_from_slice(&self.leadership_weight.to_le_bytes());
        bytes.extend_from_slice(&self.leader_fame_weight.to_le_bytes());
        bytes.extend_from_slice(&self.standing_weight.to_le_bytes());
        bytes.extend_from_slice(&self.prestige_scale.to_le_bytes());
        bytes.extend_from_slice(&self.leader_fame_scale.to_le_bytes());
        bytes.extend_from_slice(&self.maximum.to_le_bytes());
        bytes.extend_from_slice(&self.leader_resolve_multiplier.to_le_bytes());
        bytes.extend_from_slice(&self.contribution_share.to_le_bytes());
        bytes.extend_from_slice(&self.prestige_ambition_weight.to_le_bytes());
    }
}

/// Native priorities, subjective utility weights and decision policy cutoffs.
/// Materials favor things already in hand and promises already made. Housing
/// favors obtaining a roof before improvements and storage. Remedy priorities
/// favor survival before comfort and tidying.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AgentScoring {
    #[schemars(range(min = 0, max = 1000))]
    pub broken_weapon_attack_share: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub career_shock_margin_share: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub career_shock_reviews_share: u16,
    pub maker_spare_stock: u16,
    pub home_trade_weight: i32,
    pub home_quiet_weight: i32,
    pub home_company_weight: i32,
    #[schemars(range(min = 0, max = 1000))]
    pub sleep_purchase_stress_share: u16,
    #[schemars(range(min = 1))]
    pub guild_offer_days: u16,
    pub fish_sale_lots: u16,
    pub herb_sale_lots: u16,
    pub storylet_offer_limit: u16,
    pub raid_call_route_limit: u16,
    pub evening_drink_servings: u16,
    pub medic_herb_stock_multiple: u16,
    pub spare_bandage_minimum: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub herb_refill_share: u16,
    pub read_book_priority: i32,
    pub third_skill_slot_priority: i32,
    pub withdraw_materials_priority: i32,
    pub take_errand_priority: i32,
    pub buy_book_priority: i32,
    pub buy_stock_priority: i32,
    pub ask_stock_dealer_priority: i32,
    pub sell_bulk_stock_priority: i32,
    pub fill_key_order_priority: i32,
    pub open_chest_priority: i32,
    pub seek_key_priority: i32,
    pub place_key_order_priority: i32,
    pub teach_recipe_priority: i32,
    /// Entering a feast's cook-off, and cooking a dish for it.
    pub enter_cook_off_priority: i32,
    pub pass_on_book_priority: i32,
    pub leave_home_priority: i32,
    pub rent_home_priority: i32,
    pub claim_bequest_priority: i32,
    pub retrieve_weapon_priority: i32,
    pub furnish_home_priority: i32,
    pub buy_home_storage_priority: i32,
    pub invite_tenant_priority: i32,
    pub name_heir_priority: i32,
    pub stow_home_goods_priority: i32,
    pub drink_remedy_priority: i32,
    pub set_wound_priority: i32,
    pub unload_full_pack_priority: i32,
    pub brew_remedy_priority: i32,
    pub steady_nerve_priority: i32,
    pub salve_wound_priority: i32,
    pub buy_home_remedy_priority: i32,
    pub slot_remedy_skill_priority: i32,
    pub sleeping_remedy_priority: i32,
    pub poultice_priority: i32,
    pub open_medic_practice_priority: i32,
    pub forage_herbs_priority: i32,
    pub sell_herbs_priority: i32,
    pub sell_catch_priority: i32,
    /// How much it matters to a brewer, among the small things of a day, to sell the cups a cask gave beyond what they keep.
    pub sell_drink_priority: i32,
    /// How much it matters to a gatherer, among the small things of a day, to offer a brewer here the makings of a brew no shelf here sells.
    pub sell_makings_priority: i32,
    pub buy_fishing_bait_priority: i32,
    pub lesson_surplus_bonus: i32,
    pub lesson_refused_value: i32,
    pub lesson_surplus_limit: u16,
    pub useful_book_loan_value: i32,
    pub unwanted_book_loan_value: i32,
    #[schemars(range(min = 0, max = 1000))]
    pub quiet_home_boldness: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub information_reliability_midpoint: u16,
    pub danger_level_weight: i32,
    #[schemars(range(min = 0, max = 1000))]
    pub sleeping_remedy_stress_share: u16,
    pub vengeance_nerve_level: u8,
    pub guild_attack_without_oath_value: i32,
    pub tenancy_refusal_margin: u16,
    /// Offering a term, and ending one, beside the other things done in passing.
    pub offer_apprenticeship_priority: i32,
    /// An apprentice's working day beside their master, against what else they meant to do.
    pub apprentice_work_priority: i32,
    /// What a term is worth to whoever is free to take it.
    pub apprenticeship_value: i32,
    /// The least proficiency at which someone offers terms, and how far below theirs they
    /// believe a pupil must be to learn from them.
    pub master_proficiency: u16,
    pub master_lead: u16,
    /// How many meals at a table (either one's) a person's tie with someone must remember
    /// before they offer that person friendship.
    pub table_friend_meals: u8,
    /// Asking a gatherer for an ingredient a counter's finer dish needs, and going after one
    /// promised: a promise to bring something is kept like the promise of a key.
    pub place_ingredient_order_priority: i32,
    pub fill_ingredient_order_priority: i32,
    /// Posting a review of a counter meal, in passing.
    pub critic_review_priority: i32,
    pub guild_cohesion: GuildCohesionScoring,
}
impl Default for AgentScoring { fn default() -> Self { CALIBRATION.agent_scoring } }
impl AgentScoring {
    fn write_identity(self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self.broken_weapon_attack_share.to_le_bytes());
        bytes.extend_from_slice(&self.career_shock_margin_share.to_le_bytes());
        bytes.extend_from_slice(&self.career_shock_reviews_share.to_le_bytes());
        bytes.extend_from_slice(&self.maker_spare_stock.to_le_bytes());
        bytes.extend_from_slice(&self.home_trade_weight.to_le_bytes());
        bytes.extend_from_slice(&self.home_quiet_weight.to_le_bytes());
        bytes.extend_from_slice(&self.home_company_weight.to_le_bytes());
        bytes.extend_from_slice(&self.sleep_purchase_stress_share.to_le_bytes());
        bytes.extend_from_slice(&self.guild_offer_days.to_le_bytes());
        bytes.extend_from_slice(&self.fish_sale_lots.to_le_bytes());
        bytes.extend_from_slice(&self.herb_sale_lots.to_le_bytes());
        bytes.extend_from_slice(&self.storylet_offer_limit.to_le_bytes());
        bytes.extend_from_slice(&self.raid_call_route_limit.to_le_bytes());
        bytes.extend_from_slice(&self.evening_drink_servings.to_le_bytes());
        bytes.extend_from_slice(&self.medic_herb_stock_multiple.to_le_bytes());
        bytes.extend_from_slice(&self.spare_bandage_minimum.to_le_bytes());
        bytes.extend_from_slice(&self.herb_refill_share.to_le_bytes());
        bytes.extend_from_slice(&self.read_book_priority.to_le_bytes());
        bytes.extend_from_slice(&self.third_skill_slot_priority.to_le_bytes());
        bytes.extend_from_slice(&self.withdraw_materials_priority.to_le_bytes());
        bytes.extend_from_slice(&self.take_errand_priority.to_le_bytes());
        bytes.extend_from_slice(&self.buy_book_priority.to_le_bytes());
        bytes.extend_from_slice(&self.buy_stock_priority.to_le_bytes());
        bytes.extend_from_slice(&self.ask_stock_dealer_priority.to_le_bytes());
        bytes.extend_from_slice(&self.sell_bulk_stock_priority.to_le_bytes());
        bytes.extend_from_slice(&self.fill_key_order_priority.to_le_bytes());
        bytes.extend_from_slice(&self.open_chest_priority.to_le_bytes());
        bytes.extend_from_slice(&self.seek_key_priority.to_le_bytes());
        bytes.extend_from_slice(&self.place_key_order_priority.to_le_bytes());
        bytes.extend_from_slice(&self.teach_recipe_priority.to_le_bytes());
        bytes.extend_from_slice(&self.enter_cook_off_priority.to_le_bytes());
        bytes.extend_from_slice(&self.pass_on_book_priority.to_le_bytes());
        bytes.extend_from_slice(&self.leave_home_priority.to_le_bytes());
        bytes.extend_from_slice(&self.rent_home_priority.to_le_bytes());
        bytes.extend_from_slice(&self.claim_bequest_priority.to_le_bytes());
        bytes.extend_from_slice(&self.retrieve_weapon_priority.to_le_bytes());
        bytes.extend_from_slice(&self.furnish_home_priority.to_le_bytes());
        bytes.extend_from_slice(&self.buy_home_storage_priority.to_le_bytes());
        bytes.extend_from_slice(&self.invite_tenant_priority.to_le_bytes());
        bytes.extend_from_slice(&self.name_heir_priority.to_le_bytes());
        bytes.extend_from_slice(&self.stow_home_goods_priority.to_le_bytes());
        bytes.extend_from_slice(&self.drink_remedy_priority.to_le_bytes());
        bytes.extend_from_slice(&self.set_wound_priority.to_le_bytes());
        bytes.extend_from_slice(&self.unload_full_pack_priority.to_le_bytes());
        bytes.extend_from_slice(&self.brew_remedy_priority.to_le_bytes());
        bytes.extend_from_slice(&self.steady_nerve_priority.to_le_bytes());
        bytes.extend_from_slice(&self.salve_wound_priority.to_le_bytes());
        bytes.extend_from_slice(&self.buy_home_remedy_priority.to_le_bytes());
        bytes.extend_from_slice(&self.slot_remedy_skill_priority.to_le_bytes());
        bytes.extend_from_slice(&self.sleeping_remedy_priority.to_le_bytes());
        bytes.extend_from_slice(&self.poultice_priority.to_le_bytes());
        bytes.extend_from_slice(&self.open_medic_practice_priority.to_le_bytes());
        bytes.extend_from_slice(&self.forage_herbs_priority.to_le_bytes());
        bytes.extend_from_slice(&self.sell_herbs_priority.to_le_bytes());
        bytes.extend_from_slice(&self.sell_catch_priority.to_le_bytes());
        bytes.extend_from_slice(&self.sell_drink_priority.to_le_bytes());
        bytes.extend_from_slice(&self.sell_makings_priority.to_le_bytes());
        bytes.extend_from_slice(&self.buy_fishing_bait_priority.to_le_bytes());
        bytes.extend_from_slice(&self.lesson_surplus_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.lesson_refused_value.to_le_bytes());
        bytes.extend_from_slice(&self.lesson_surplus_limit.to_le_bytes());
        bytes.extend_from_slice(&self.useful_book_loan_value.to_le_bytes());
        bytes.extend_from_slice(&self.unwanted_book_loan_value.to_le_bytes());
        bytes.extend_from_slice(&self.quiet_home_boldness.to_le_bytes());
        bytes.extend_from_slice(&self.information_reliability_midpoint.to_le_bytes());
        bytes.extend_from_slice(&self.danger_level_weight.to_le_bytes());
        bytes.extend_from_slice(&self.sleeping_remedy_stress_share.to_le_bytes());
        bytes.extend_from_slice(&self.vengeance_nerve_level.to_le_bytes());
        bytes.extend_from_slice(&self.guild_attack_without_oath_value.to_le_bytes());
        bytes.extend_from_slice(&self.tenancy_refusal_margin.to_le_bytes());
        bytes.extend_from_slice(&self.offer_apprenticeship_priority.to_le_bytes());
        bytes.extend_from_slice(&self.apprentice_work_priority.to_le_bytes());
        bytes.extend_from_slice(&self.apprenticeship_value.to_le_bytes());
        bytes.extend_from_slice(&self.master_proficiency.to_le_bytes());
        bytes.extend_from_slice(&self.master_lead.to_le_bytes());
        bytes.extend_from_slice(&self.table_friend_meals.to_le_bytes());
        bytes.extend_from_slice(&self.place_ingredient_order_priority.to_le_bytes());
        bytes.extend_from_slice(&self.fill_ingredient_order_priority.to_le_bytes());
        bytes.extend_from_slice(&self.critic_review_priority.to_le_bytes());
        self.guild_cohesion.write_identity(bytes);
    }
}



/// Combat doctrine utility coefficients applied to the subjective combat view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DoctrineScoring {
    pub heartened_damage_startup_weight: i32,
    pub tide_damage_startup_weight: i32,
    pub tide_defense_weight: i32,
    pub fallen_target_damage: i32,
    pub active_target_damage: i32,
    pub injured_target_damage_bonus: i32,
    pub exposed_target_damage_bonus: i32,
    pub focused_companion_damage_bonus: i32,
    pub focused_companion_cap: u8,
    pub engaged_target_damage_bonus: i32,
    pub ordered_focus_damage_bonus: i32,
    pub threat_damage_bonus: i32,
    pub threat_damage_cap: u8,
    pub guarded_target_damage_penalty: i32,
    pub active_target_control: i32,
    pub incoming_threat_defense: i32,
    pub unthreatened_defense: i32,
    #[schemars(range(min = 0, max = 1000))]
    pub defense_injury_share: u16,
    pub healing_injury_weight: i32,
    pub downed_ally_treatment: i32,
    pub standing_ally_treatment: i32,
    pub engaged_mobility: i32,
    pub unengaged_mobility: i32,
    pub broken_morale_escape: i32,
    #[schemars(range(min = 0, max = 1000))]
    pub escape_injury_share: u16,
    pub ordered_retreat_escape_bonus: i32,
    pub active_ally_support: i32,
    pub unsteady_ally_speech: i32,
    pub steady_ally_speech: i32,
    pub idle_work: i32,
    pub cautious_defense_baseline: u16,
    pub low_resource_cost_multiple: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub low_resource_utility_share: u16,
}
impl Default for DoctrineScoring { fn default() -> Self { CALIBRATION.doctrine_scoring } }
impl DoctrineScoring {
    fn write_identity(self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self.heartened_damage_startup_weight.to_le_bytes());
        bytes.extend_from_slice(&self.tide_damage_startup_weight.to_le_bytes());
        bytes.extend_from_slice(&self.tide_defense_weight.to_le_bytes());
        bytes.extend_from_slice(&self.fallen_target_damage.to_le_bytes());
        bytes.extend_from_slice(&self.active_target_damage.to_le_bytes());
        bytes.extend_from_slice(&self.injured_target_damage_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.exposed_target_damage_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.focused_companion_damage_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.focused_companion_cap.to_le_bytes());
        bytes.extend_from_slice(&self.engaged_target_damage_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.ordered_focus_damage_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.threat_damage_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.threat_damage_cap.to_le_bytes());
        bytes.extend_from_slice(&self.guarded_target_damage_penalty.to_le_bytes());
        bytes.extend_from_slice(&self.active_target_control.to_le_bytes());
        bytes.extend_from_slice(&self.incoming_threat_defense.to_le_bytes());
        bytes.extend_from_slice(&self.unthreatened_defense.to_le_bytes());
        bytes.extend_from_slice(&self.defense_injury_share.to_le_bytes());
        bytes.extend_from_slice(&self.healing_injury_weight.to_le_bytes());
        bytes.extend_from_slice(&self.downed_ally_treatment.to_le_bytes());
        bytes.extend_from_slice(&self.standing_ally_treatment.to_le_bytes());
        bytes.extend_from_slice(&self.engaged_mobility.to_le_bytes());
        bytes.extend_from_slice(&self.unengaged_mobility.to_le_bytes());
        bytes.extend_from_slice(&self.broken_morale_escape.to_le_bytes());
        bytes.extend_from_slice(&self.escape_injury_share.to_le_bytes());
        bytes.extend_from_slice(&self.ordered_retreat_escape_bonus.to_le_bytes());
        bytes.extend_from_slice(&self.active_ally_support.to_le_bytes());
        bytes.extend_from_slice(&self.unsteady_ally_speech.to_le_bytes());
        bytes.extend_from_slice(&self.steady_ally_speech.to_le_bytes());
        bytes.extend_from_slice(&self.idle_work.to_le_bytes());
        bytes.extend_from_slice(&self.cautious_defense_baseline.to_le_bytes());
        bytes.extend_from_slice(&self.low_resource_cost_multiple.to_le_bytes());
        bytes.extend_from_slice(&self.low_resource_utility_share.to_le_bytes());
    }
}




impl PolicyIdentity for i32 {fn policy_identity(self,bytes:&mut Vec<u8>){bytes.extend_from_slice(&self.to_le_bytes());}}
impl PolicyIdentity for bool {fn policy_identity(self,bytes:&mut Vec<u8>){bytes.push(u8::from(self));}}
world_policy!(BattleRulesPolicy<'a> {
    guild_scouts_watch: i32,
    guild_cover_share: i32,
    guild_rescue_upkeeps: u16,
    guild_discipline_strain_share: i32,
    guild_abandon_strain: i32,
    tempo_bond_share: i32,
    tempo_switch_delay: u32,
    tempo_switch_history_ticks: u32,
    tempo_switch_history_cap: u32,
    nerve_freeze_ticks: u32,
    nerve_berserk_ticks: u32,
    nerve_deed_ease: i32,
    nerve_held_ease: i32,
    nerve_pressed_strain: i32,
    nerve_routed_strain: i32,
    nerve_terrible_strain: i32,
    nerve_win_ease_share: i32,
    nerve_comeback_ease_share: i32,
    nerve_dreadful_strain: i32,
    nerve_dreadful_unknown_share: i32,
    tempo_heartened_retreat_share: i32,
    tempo_first_ticks: i32,
    tempo_experience_delay: i32,
    tempo_open_distance: i32,
    tempo_wooded_distance: i32,
    tempo_close_distance: i32,
    tempo_tide_pressing: i32,
    tempo_tide_surging: i32,
    tempo_fallen_leader_share: i32,
    tempo_fatigue_watch: i32,
    tempo_stress_watch: i32,
    tempo_surprise_stress: i32,
    tempo_heartened_stress: i32,
    tempo_winded_share: i32,
    tempo_hunting_watch: i32,
    tempo_arrayed_watch: i32,
    tempo_occupied_watch: i32,
    tempo_roused_watch: i32,
    tempo_waiting_stealth: i32,
    tempo_party_noise: i32,
    tempo_ground_obscurity: i32,
    tempo_soft_toll: i32,
    tempo_broken_flee: i32,
    tempo_high_guard: i32,
    tempo_notice_drop: i32,
    tempo_notice_ambush: i32,
    tempo_notice_blunder: i32,
    tempo_notice_spread: i32,
    tempo_surprise_ticks: i32,
    tempo_surprise_morale: i32,
    tempo_first_blood: i32,
    tempo_first_blood_personal_share: i32,
    tempo_telling_deed: i32,
    tempo_fell_deed: i32,
    tempo_part_deed: i32,
    tempo_guard_deed: i32,
    tempo_rescue_deed: i32,
    tempo_telling_share: i32,
    tempo_tide_step: i32,
    tempo_tide_bound: i32,
    tempo_tide_settle: i32,
    tempo_tide_drift: i32,
    tempo_heartened_share: i32,
    tempo_exultant_share: i32,
    tempo_second_wind_share: i32,
    tempo_cornered_share: i32,
    tempo_leader_deed_share: i32,
    tempo_underdog_deed_share: i32,
    tempo_favourite_deed_share: i32,
    tempo_witness_watch: i32,
    tempo_company_deed_share: i32,
    tempo_company_deed_cap: i32,
    tempo_company_momentum: i32,
    tempo_first_quickness: i32,
    tempo_first_weight: i32,
    tempo_surprise_knowledge_share: i32,
    upkeep_ticks: u32,
    rate_min: i32,
    rate_max: i32,
    recovery_floor: u32,
    weapon_wear: i32,
    worn_power: i32,
    read_evasion: i32,
    misread_evasion: i32,
    read_slack: u32,
    read_lead: u32,
    pattern_read: i32,
    pattern_cap: i32,
    pattern_habit: u32,
    resist_share: i32,
    resist_gain: u8,
    tempo_credits: bool,
    margin_spread: i32,
    graze_band: i32,
    crit_margin: i32,
    graze_damage: i32,
    crit_coverage: i32,
    open_crit_shift: i32,
    evasion_startup: i32,
    evasion_recovery: i32,
    aim_focus: i32,
    aim_penalty: i32,
    capacity_wounded: i32,
    capacity_crippled: i32,
    debt_ticks: i32,
    health_bands: u8,
    poise_reset: i32,
    downed_upkeeps: u16,
    read_thresholds: &'a [i32],
    flee_edge: i32,
    known_confidence: u8,
    opening_ticks: u32,
    morale_ally_fell: i32,
    morale_leader_fell: i32,
    morale_ally_fled: i32,
    morale_hurt: i32,
    momentum_gain: i32,
    momentum_loss: i32,
    rage_hurt: i32,
    rage_ally_fell: i32,
    stress_hurt: i32,
    stress_ally_fell: i32,
    precise_depth: i32,
    signature_gain: u8,
    signature_read: i32,
    unread_eta: u32,
    threshold_slack: i32,
    collision_poise: i32,
    threat_step: i32,
});

world_policy!(BridgePolicy {
    proficiency: i32,
    use_gain: i32,
    searching_points: i32,
    experience_base: i32,
    experience_per_level: i32,
    flee_share: i32,
    fatigue_stamina: i32,
    wear: i32,
    stress_fade: i32,
    untreated_heal: i32,
    convalesce: i32,
    convalesce_stress: i32,
    stress_shaken: i32,
    shaken_retreat: i32,
    repair_base: i32,
    repair_skill: i32,
    repair_npc: i32,
    loot_claim: i32,
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize)]
pub struct BattlePolicies<'a> {
    pub rules: BattleRulesPolicy<'a>,
    pub bridge: BridgePolicy,
}
impl<'a> BattlePolicies<'a> {
    pub const NONE: Self = Self { rules: BattleRulesPolicy::NONE, bridge: BridgePolicy::NONE };
    fn write_identity(&self, bytes: &mut Vec<u8>) {
        self.rules.write_identity(bytes);
        self.bridge.write_identity(bytes);
    }
}


/// Complete point tables for named gameplay policies. Keys and values retain
/// their authored units. None preserves the authored curve; selected tables
/// must have strictly ascending input points and pass the same domain checks.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default,serde::Serialize)]
pub struct CurvePolicies<'a> {
    pub longing_for_outside:Option<&'a [(i32,i32)]>,
    pub at_home_here:Option<&'a [(i32,i32)]>,
    pub armor_preparation_value: Option<&'a [(i32,i32)]>,
    pub dungeon_caution_by_companions: Option<&'a [(i32,i32)]>,
    pub friendship_eligibility: Option<&'a [(i32,i32)]>,
    pub gossip_stake_by_relevance: Option<&'a [(i32,i32)]>,
    pub gossip_worth_by_price: Option<&'a [(i32,i32)]>,
    pub policy_potion_by_boldness: Option<&'a [(i32,i32)]>,
    pub policy_retreat_by_boldness: Option<&'a [(i32,i32)]>,
    pub policy_share_by_greed: Option<&'a [(i32,i32)]>,
    pub policy_talk_by_sociability: Option<&'a [(i32,i32)]>,
    pub proposal_commercial_by_greed: Option<&'a [(i32,i32)]>,
    pub proposal_exchange_surplus: Option<&'a [(i32,i32)]>,
    pub readiness_met: Option<&'a [(i32,i32)]>,
    pub readiness_needed: Option<&'a [(i32,i32)]>,
    pub risk_acceptance: Option<&'a [(i32,i32)]>,
    pub risk_levels_by_boldness: Option<&'a [(i32,i32)]>,
    pub slot_cost: Option<&'a [(i32,i32)]>,
    pub specialist_interest: Option<&'a [(i32,i32)]>,
    pub trust_factor: Option<&'a [(i32,i32)]>,
    pub uncertainty_danger_by_travel_minutes: Option<&'a [(i32,i32)]>,
    pub wallet_need: Option<&'a [(i32,i32)]>,
    pub craft_practice_by_tier: Option<&'a [(i32,i32)]>,
    pub craft_training_ceiling_by_tier: Option<&'a [(i32,i32)]>,
    pub local_attention_strangers: Option<&'a [(i32,i32)]>,
}
impl<'a> CurvePolicies<'a> {
    pub const NONE:Self=Self {
        longing_for_outside:None,
        at_home_here:None,
        armor_preparation_value:None,
        dungeon_caution_by_companions:None,
        friendship_eligibility:None,
        gossip_stake_by_relevance:None,
        gossip_worth_by_price:None,
        policy_potion_by_boldness:None,
        policy_retreat_by_boldness:None,
        policy_share_by_greed:None,
        policy_talk_by_sociability:None,
        proposal_commercial_by_greed:None,
        proposal_exchange_surplus:None,
        readiness_met:None,
        readiness_needed:None,
        risk_acceptance:None,
        risk_levels_by_boldness:None,
        slot_cost:None,
        specialist_interest:None,
        trust_factor:None,
        uncertainty_danger_by_travel_minutes:None,
        wallet_need:None,
        craft_practice_by_tier:None,
        craft_training_ceiling_by_tier:None,
        local_attention_strangers:None,
    };
    fn write_identity(&self,bytes:&mut Vec<u8>) {
        for points in [self.longing_for_outside,self.at_home_here] {match points {None=>bytes.push(0),Some(points)=>{bytes.push(1);points.policy_identity(bytes);}}}
        match self.armor_preparation_value {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.dungeon_caution_by_companions {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.friendship_eligibility {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.gossip_stake_by_relevance {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.gossip_worth_by_price {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.policy_potion_by_boldness {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.policy_retreat_by_boldness {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.policy_share_by_greed {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.policy_talk_by_sociability {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.proposal_commercial_by_greed {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.proposal_exchange_surplus {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.readiness_met {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.readiness_needed {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.risk_acceptance {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.risk_levels_by_boldness {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.slot_cost {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.specialist_interest {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.trust_factor {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.uncertainty_danger_by_travel_minutes {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.wallet_need {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.craft_practice_by_tier {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.craft_training_ceiling_by_tier {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
        match self.local_attention_strangers {None=>bytes.push(0),Some(points)=>{bytes.push(1);PolicyIdentity::policy_identity(points,bytes);}}
    }
}

impl PolicyIdentity for (i32,i32) {fn policy_identity(self,bytes:&mut Vec<u8>){self.0.policy_identity(bytes);self.1.policy_identity(bytes);}}

/// XP shares follow the existing ordered danger and party-size rows. Rank
/// thresholds follow the existing named rungs, retaining their labels and IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProgressionTables {
    #[serde(deserialize_with = "profile::required_option")] pub danger_xp_shares: Option<[u16;7]>,
    #[serde(deserialize_with = "profile::required_option")] pub party_xp: Option<[u16;6]>,
    #[serde(deserialize_with = "profile::required_option")] pub skill_proficiency_ranks: Option<[i32;5]>,
    #[serde(deserialize_with = "profile::required_option")] pub temperament_levels: Option<[i32;5]>,
}
impl ProgressionTables {
    pub const NONE:Self=Self {danger_xp_shares:None,party_xp:None,skill_proficiency_ranks:None,temperament_levels:None};
    fn write_identity(&self,bytes:&mut Vec<u8>) {
        macro_rules! row {($field:ident)=>{match self.$field {None=>bytes.push(0),Some(values)=>{bytes.push(1);values.policy_identity(bytes);}}};}
        row!(danger_xp_shares);row!(party_xp);row!(skill_proficiency_ranks);row!(temperament_levels);
    }
}

/// Shared world prices, recovery, social policies, population and combat projections.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorldPhysics {
    /// Retail estimate in thousandths of sale value; may exceed 1000.
    pub fallback_retail_share: u16,
    #[schemars(range(min = 1))]
    pub guild_combat_order_days: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub lifestyle_demotion_share: u16,
    #[schemars(range(min = 1, max = 1000))]
    pub treatment_min_time_share: u16,
    #[schemars(range(min = 1))]
    pub forage_grade_skill_divisor: u16,
    #[schemars(range(min = 1))]
    pub forage_grade_jitter_span: u16,
    pub cultured_domains: u8,
    pub birth_flaw_draws: u8,
    #[schemars(range(min = 1))]
    pub guild_missed_fee_downgrade: u8,
    #[schemars(range(min = 0, max = 1000))]
    pub affair_denial_confidence_share: u16,
    #[schemars(range(min = 1, max = 5))]
    pub rare_fish_success_grade: u8,
    /// Largest signed combat attribute adjustment granted by one world modifier source.
    #[schemars(range(min = 0, max = 32767))]
    pub fight_attribute_step: u16,
    /// First dry day that withholds stress fade for dependence; at least one.
    #[schemars(range(min = 1))]
    pub withdrawal_hold_after_days: u32,
    #[schemars(range(min = 0, max = 4))]
    pub starting_tavern_talk: u8,
    pub gossip_partner_jitter_span: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub prior_friend_familiarity: u16,
    #[schemars(range(min = -1000, max = 1000))]
    pub prior_friend_trust: i16,
    #[schemars(range(min = -1000, max = 1000))]
    pub prior_friend_affinity: i16,
    #[schemars(range(min = 0, max = 1000))]
    pub prior_friend_respect: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub guarded_sharing_secrecy: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub tool_turn_vitality_below: u16,
    pub tool_turn_min_foes: u16,
    #[schemars(range(min = 1))]
    pub rejected_turn_wait_minutes: u16,
    /// A tavern's weekly rent to its town, in nights of the town's bunk.
    pub tavern_rent_nights: u16,
    /// The standing, per mille, a tavern has before anyone has spent an evening in it.
    pub tavern_standing_start: u16,
    /// What each patron of an evening adds to the standing that evening makes, per mille.
    pub tavern_standing_patron: u16,
    /// What its keeper sitting in adds to it.
    pub tavern_standing_keeper: u16,
    /// What a house event held that evening adds to it.
    pub tavern_standing_event: u16,
    /// How much of a tavern's standing one evening sets, per mille; the rest is kept.
    pub tavern_standing_weight: u16,
    /// The minutes further someone walks to a tavern for each hundred of the standing
    /// they believe it has.
    pub tavern_walk_per_standing: u16,
    /// Evenings at a house that make someone one of its regulars.
    pub tavern_regular_evenings: u8,
    /// How many of its regular crowd a house keeps track of.
    pub tavern_regulars: u8,
    /// What a keeper stands a regular on the tab at most, in nights of the town's bunk.
    pub tab_nights: u8,
    /// The days a tab runs before it must be settled.
    pub tab_days: u8,
    /// How many regulars a keeper lets run a tab at once.
    pub tab_patrons: u8,
    /// Weeks of a tavern's rent someone keeps in hand, beyond a few days' board, before
    /// taking it on.
    pub keep_reserve_weeks: u8,
    /// Weeks in a row a keeper's takings fall short of the rent before they give it up.
    pub keep_loss_weeks: u8,
    /// The sociability from which someone settled in a town would keep its tavern.
    pub keep_sociability: u16,
    /// The loyalty from which a keeper who belongs to a guild gives the house to it.
    pub keep_guild_loyalty: u16,
    /// Positive simulation milliseconds per battle tick, shared by every live encounter.
    #[schemars(range(min = 1))]
    pub battle_tick_millis: u16,
}
impl Default for WorldPhysics { fn default() -> Self { CALIBRATION.world_physics } }
impl WorldPhysics {
    fn write_identity(self, bytes: &mut Vec<u8>) {
        bytes.extend_from_slice(&self.fallback_retail_share.to_le_bytes());
        bytes.extend_from_slice(&self.guild_combat_order_days.to_le_bytes());
        bytes.extend_from_slice(&self.lifestyle_demotion_share.to_le_bytes());
        bytes.extend_from_slice(&self.treatment_min_time_share.to_le_bytes());
        bytes.extend_from_slice(&self.forage_grade_skill_divisor.to_le_bytes());
        bytes.extend_from_slice(&self.forage_grade_jitter_span.to_le_bytes());
        bytes.push(self.cultured_domains);
        bytes.push(self.birth_flaw_draws);
        bytes.push(self.guild_missed_fee_downgrade);
        bytes.extend_from_slice(&self.affair_denial_confidence_share.to_le_bytes());
        bytes.push(self.rare_fish_success_grade);
        bytes.extend_from_slice(&self.fight_attribute_step.to_le_bytes());
        bytes.extend_from_slice(&self.withdrawal_hold_after_days.to_le_bytes());
        bytes.push(self.starting_tavern_talk);
        bytes.extend_from_slice(&self.gossip_partner_jitter_span.to_le_bytes());
        bytes.extend_from_slice(&self.prior_friend_familiarity.to_le_bytes());
        bytes.extend_from_slice(&self.prior_friend_trust.to_le_bytes());
        bytes.extend_from_slice(&self.prior_friend_affinity.to_le_bytes());
        bytes.extend_from_slice(&self.prior_friend_respect.to_le_bytes());
        bytes.extend_from_slice(&self.guarded_sharing_secrecy.to_le_bytes());
        bytes.extend_from_slice(&self.tool_turn_vitality_below.to_le_bytes());
        bytes.extend_from_slice(&self.tool_turn_min_foes.to_le_bytes());
        bytes.extend_from_slice(&self.rejected_turn_wait_minutes.to_le_bytes());
        for value in [self.tavern_rent_nights, self.tavern_standing_start, self.tavern_standing_patron, self.tavern_standing_keeper, self.tavern_standing_event, self.tavern_standing_weight, self.tavern_walk_per_standing, self.keep_sociability, self.keep_guild_loyalty] { bytes.extend_from_slice(&value.to_le_bytes()); }
        bytes.extend_from_slice(&[self.tavern_regular_evenings, self.tavern_regulars, self.tab_nights, self.tab_days, self.tab_patrons, self.keep_reserve_weeks, self.keep_loss_weeks]);
        bytes.extend_from_slice(&self.battle_tick_millis.to_le_bytes());
    }
}



/// Shared combat protection, escape sensitivity, stress thresholds and subjective injury estimates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BattlePhysics {
    /// Maximum admission of new melee targets on narrow ground. Movement
    /// interception keeps each body's authored capacity.
    #[schemars(range(min = 1))]
    pub narrow_melee_capacity: u8,
    #[schemars(range(min = 0, max = 1000))]
    pub armor_worn_protection_floor: u16,
    pub flee_fleet_weight: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub pressed_stress_vitality_below: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub wounded_integrity_estimate: u16,
    #[schemars(range(min = 0, max = 1000))]
    pub crippled_integrity_estimate: u16,
}
impl Default for BattlePhysics { fn default() -> Self { CALIBRATION.battle_physics } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_guild_cohesion_control_changes_profile_identity() {
        let original=CALIBRATION.identity_bytes();
        macro_rules! changed {($field:ident)=>{
            let mut profile=CALIBRATION;
            profile.agent_scoring.guild_cohesion.$field+=1;
            assert_ne!(profile.identity_bytes(),original,stringify!($field));
        };}
        changed!(loyalty_weight);
        changed!(sociability_weight);
        changed!(pride_weight);
        changed!(leadership_weight);
        changed!(leader_fame_weight);
        changed!(standing_weight);
        changed!(prestige_scale);
        changed!(leader_fame_scale);
        changed!(maximum);
        changed!(leader_resolve_multiplier);
        changed!(contribution_share);
        changed!(prestige_ambition_weight);
    }

    #[test]
    fn neutral_profile_keeps_central_defaults_for_packed_mechanics() {
        let profile = Calibration::default();
        assert_eq!(profile.remedy_grade_floor, CALIBRATION.remedy_grade_floor);
        assert_eq!(profile.agent_scoring, CALIBRATION.agent_scoring);
        assert_eq!(profile.doctrine_scoring, CALIBRATION.doctrine_scoring);
        assert_eq!(profile.world_physics, CALIBRATION.world_physics);
        assert_eq!(profile.battle_physics, CALIBRATION.battle_physics);
        assert_eq!(profile.combat, Combat::NEUTRAL);
        assert_eq!(profile.tuning, TuningOverrides::NONE);
    }
}
impl BattlePhysics {
    fn write_identity(self, bytes: &mut Vec<u8>) {
        bytes.push(self.narrow_melee_capacity);
        bytes.extend_from_slice(&self.armor_worn_protection_floor.to_le_bytes());
        bytes.extend_from_slice(&self.flee_fleet_weight.to_le_bytes());
        bytes.extend_from_slice(&self.pressed_stress_vitality_below.to_le_bytes());
        bytes.extend_from_slice(&self.wounded_integrity_estimate.to_le_bytes());
        bytes.extend_from_slice(&self.crippled_integrity_estimate.to_le_bytes());
    }
}

/// How a history chooses what to tell of a life or a tie. These weigh words on a page and
/// never touch a rule of the world, so they are not baked into any pack and do not move a
/// fingerprint. All are whole numbers in the one unit of a highlight's score.
pub mod highlights {
    /// What an event of a kind must put at risk for the person it happens to (a life, a limb, a
    /// tie that turned) for their life to tell it whatever else it holds.
    pub const MANDATORY_STAKES: u16 = 700;
    /// From this much at stake an event is told one by one whatever its score; below it, only if it was notable in its world.
    pub const MANDATORY_ALWAYS: u16 = 1000;
    /// How notable (the notability reckoning's total) an event that puts 700 at stake must be to be told one by one.
    pub const NOTABLE_SCORE: i64 = 300;
    /// The most events a life must tell one by one; the rest of what it must tell is counted in one line.
    pub const MAX_MANDATORY: usize = 4;
    /// The most highlights a life tells in all, those it must tell included.
    pub const MAX_LIFE_HIGHLIGHTS: usize = 5;
    /// The least a chosen highlight must score, parts summed: a life with nothing above it is told plainly.
    pub const LIFE_FLOOR: i32 = 900;
    /// A candidate's surprise is its significance score divided by this, up to the cap.
    pub const SURPRISE_DIVISOR: i64 = 2;
    pub const SURPRISE_CAP: i32 = 600;
    /// For each distinct thing a line names beyond who and where (a monster, an item, a boss, another person), up to the cap.
    pub const SPECIFICITY_EACH: i32 = 100;
    pub const SPECIFICITY_CAP: i32 = 300;
    /// A line whose event is a recorded reaction (a break, a hold, a grief, a heartening), or that carries a felt clause.
    pub const EMOTION: i32 = 250;
    /// Taken off a line for each earlier life that was told the same kind of line about the same object, up to the cap: a
    /// vignette is told in full to whoever came on it first and fades in the lives that follow.
    pub const REPEAT_DISCOUNT: i32 = 150;
    pub const REPEAT_CAP: i32 = 4;
    /// Taken off a frame of the working life for each earlier life that was told that frame about the same place, so that a
    /// world is not told the same few ways of getting by; in the unit of a frame's own weights, which differ by a few.
    pub const WORKING_REPEAT: i64 = 2;
    pub const WORKING_REPEAT_CAP: i64 = 6;
    /// Taken off a line about where someone slept, a way of life or a pastime: bookkeeping, told only where nothing else is.
    pub const TRIVIA_PENALTY: i32 = 600;
    /// A felt clause is built only from the person's own recorded event this many minutes before and after the line's event.
    pub const FELT_BEFORE_MINUTES: u32 = 30;
    pub const FELT_AFTER_MINUTES: u32 = 90;
    /// The most ties a person's sheet tells in words.
    pub const MAX_TIES_TOLD: usize = 3;
}

/// How history is grouped into stories and how much of each is shown. These shape only what a reader is told: the
/// simulation never reads them and no pack stores them, so retuning one never moves a world's fingerprint.
pub mod storytelling {
    /// Two events of one outing at one place, or a cause and its effect wherever each happened, belong to one scene when they
    /// are no further apart than this many minutes.
    pub const SCENE_MINUTES: u32 = 120;
    /// What follows a death (grief, wakes, an inherited home, loot) is told with the death when it comes within this many days.
    pub const AFTERMATH_DAYS: u32 = 3;
    /// Events resting on one promise belong to one scene when no further apart than this many days.
    pub const PROMISE_DAYS: u32 = 1;
    /// Scenes about the same two people and the same kind of thing are one story when no further apart than this many days.
    pub const PAIR_DAYS: u32 = 14;
    /// Scenes about the same person and the same kind of thing are one story when no further apart than this many days.
    pub const PERSON_DAYS: u32 = 3;
    /// Scenes at the same place of the same kind of march are one story when no further apart than this many days.
    pub const PLACE_DAYS: u32 = 21;
    /// An event with more people than this is joined to others only through its first actors, so a crowd does not tie a town together.
    pub const SCENE_ACTORS: usize = 6;
    /// The most events one scene gathers before what would join it is left to stand alone.
    pub const SCENE_EVENTS: usize = 400;
    /// The most scenes one story gathers.
    pub const STORY_SCENES: usize = 40;
    /// The dated lines a story card shows before the rest wait behind a count.
    pub const BEATS_SHOWN: usize = 5;
    /// Stories a tab tells in full, and how many of them may be of one telling family.
    pub const STORIES_SHOWN: usize = 8;
    pub const STORIES_A_FAMILY: usize = 2;
    /// How the ranked cards of a tab are placed: the top few lead the front page and have a chapter each, the next have a chapter, the
    /// next are a line each in what else was said, and the rest are told only in lives and the people index.
    pub const CARDS_LEAD: usize = 3;
    pub const CARDS_CHAPTER: usize = 5;
    pub const CARDS_ALSO: usize = 12;
    /// Deaths of a tab told in full; the rest are one row each on the Monument.
    pub const DEATHS_IN_FULL: usize = 3;
    /// A roster of more names than this is its first names and "N others".
    pub const ROSTER_SHOWN: usize = 3;
    /// A story's worth: its best this many lines in full and the rest by a quarter.
    pub const SCORED_IN_FULL: usize = 6;
    /// A story is a headline of the front page only when the event that turns it is worth at least this much in the telling pack's stakes;
    /// a band named or a standard chosen is the band's own news.
    pub const HEADLINE_STAKES: u16 = 150;
}
