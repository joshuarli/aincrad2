//! Applies shared global calibration to resolved source declarations before parsing.

use std::collections::{BTreeMap,BTreeSet};
use a2_base::{calibration::*, fixed::{ceil_div, mul_div}};
use crate::{Error, Result, kdl::{Node, Value}, source::{self, SourceNode, Facet}};

pub(crate) const SOURCE_PATH: &str = a2_base::calibration::SOURCE_PATH;

pub(crate) struct Calibrator<'a>(&'a Calibration<'a>);
impl<'a> Calibrator<'a> { pub(crate) fn new(calibration: &'a Calibration<'a>) -> Self { Self(calibration) } }
impl<'a> std::ops::Deref for Calibrator<'a> { type Target = Calibration<'a>; fn deref(&self) -> &Calibration<'a> { self.0 } }
impl Calibrator<'_> {
    pub(crate) fn validate(&self) -> Result<()> {
        for (name,value) in [
            ("agent.broken_weapon_attack_share",self.agent_scoring.broken_weapon_attack_share),
            ("agent.career_shock_margin_share",self.agent_scoring.career_shock_margin_share),
            ("agent.career_shock_reviews_share",self.agent_scoring.career_shock_reviews_share),
            ("agent.sleep_purchase_stress_share",self.agent_scoring.sleep_purchase_stress_share),
            ("world.lifestyle_demotion_share",self.world_physics.lifestyle_demotion_share),
            ("world.affair_denial_confidence_share",self.world_physics.affair_denial_confidence_share),
            ("remedy_grade_floor",self.remedy_grade_floor),
            ("world.prior_friend_familiarity",self.world_physics.prior_friend_familiarity),
            ("world.prior_friend_respect",self.world_physics.prior_friend_respect),
            ("world.guarded_sharing_secrecy",self.world_physics.guarded_sharing_secrecy),
            ("world.tool_turn_vitality_below",self.world_physics.tool_turn_vitality_below),
            ("battle.armor_worn_protection_floor",self.battle_physics.armor_worn_protection_floor),
            ("battle.pressed_stress_vitality_below",self.battle_physics.pressed_stress_vitality_below),
            ("battle.wounded_integrity_estimate",self.battle_physics.wounded_integrity_estimate),
            ("battle.crippled_integrity_estimate",self.battle_physics.crippled_integrity_estimate),
            ("agent.sleeping_remedy_stress_share",self.agent_scoring.sleeping_remedy_stress_share),
            ("agent.quiet_home_boldness",self.agent_scoring.quiet_home_boldness),
            ("agent.information_reliability_midpoint",self.agent_scoring.information_reliability_midpoint),
            ("agent.herb_refill_share",self.agent_scoring.herb_refill_share),
            ("doctrine.defense_injury_share",self.doctrine_scoring.defense_injury_share),
            ("doctrine.escape_injury_share",self.doctrine_scoring.escape_injury_share),
            ("doctrine.low_resource_utility_share",self.doctrine_scoring.low_resource_utility_share),
        ] {if value>1000 {return Err(Error::new(format!("calibration {name} must be within 0..=1000")));}}
        let cohesion=&self.agent_scoring.guild_cohesion;
        if cohesion.prestige_scale==0||cohesion.leader_fame_scale==0 {
            return Err(Error::new("guild cohesion fame and prestige scales must be positive"));
        }
        if cohesion.maximum<=0||cohesion.maximum>i32::from(i16::MAX) {
            return Err(Error::new("guild cohesion maximum must fit positive signed standing points"));
        }
        // Negative leadership pressure floors away from zero, so its largest
        // magnitude rounds the positive exposure upward.
        let leadership=ceil_div(i64::from(cohesion.maximum)*i64::from(cohesion.leader_resolve_multiplier),1000);
        if leadership>i64::from(i16::MAX) {
            return Err(Error::new("guild leadership pressure must fit signed standing points"));
        }
        if cohesion.contribution_share>1000 {
            return Err(Error::new("guild cohesion contribution share must be within 0..=1000"));
        }
        if [cohesion.loyalty_weight,cohesion.sociability_weight,cohesion.pride_weight,
            cohesion.leadership_weight,cohesion.leader_fame_weight,cohesion.standing_weight,
            cohesion.prestige_ambition_weight].iter().any(|weight|*weight<0) {
            return Err(Error::new("guild cohesion weights must be nonnegative"));
        }
        if self.world_physics.battle_tick_millis==0 {return Err(Error::new("battle_tick_millis must be positive"));}
        if self.world_physics.starting_tavern_talk>4 {return Err(Error::new("starting_tavern_talk must be within 0..=4"));}
        if self.world_physics.withdrawal_hold_after_days==0 {return Err(Error::new("withdrawal_hold_after_days must be positive"));}
        if self.world_physics.fight_attribute_step>i16::MAX as u16 {return Err(Error::new("fight_attribute_step must fit a signed combat attribute adjustment"));}
        // A native turn reserves its policy act and a possible shop purchase.
        if self.agent_scoring.evening_drink_servings==0||usize::from(self.agent_scoring.evening_drink_servings)>a2_protocol::MAX_ACTS_PER_TURN-2 {return Err(Error::new("evening_drink_servings must be positive and fit the turn after policy and purchase"));}
        for (name,value) in [
            ("guild_combat_order_days",self.world_physics.guild_combat_order_days),
            ("forage_grade_skill_divisor",self.world_physics.forage_grade_skill_divisor),
            ("forage_grade_jitter_span",self.world_physics.forage_grade_jitter_span),
            ("guild_offer_days",self.agent_scoring.guild_offer_days),
        ] {if value==0 {return Err(Error::new(format!("{name} must be positive")));}}
        if !(1..=1000).contains(&self.world_physics.treatment_min_time_share) {return Err(Error::new("treatment_min_time_share must be within 1..=1000"));}
        if self.world_physics.guild_missed_fee_downgrade==0 {return Err(Error::new("guild_missed_fee_downgrade must be positive"));}
        if !(1..=5).contains(&self.world_physics.rare_fish_success_grade) {return Err(Error::new("rare_fish_success_grade must be within 1..=5"));}
        if self.battle_physics.narrow_melee_capacity==0 {return Err(Error::new("narrow_melee_capacity must be positive"));}
        if self.world_physics.rejected_turn_wait_minutes==0 {return Err(Error::new("rejected_turn_wait_minutes must be positive"));}
        if [self.world_physics.prior_friend_trust,self.world_physics.prior_friend_affinity].iter().any(|value|!(-1000..=1000).contains(value)) {return Err(Error::new("prior friend trust and affinity must be within -1000..=1000"));}
        if self.battle_physics.crippled_integrity_estimate>self.battle_physics.wounded_integrity_estimate {return Err(Error::new("crippled integrity estimate must not exceed wounded estimate"));}
        Ok(())
    }
}

impl Calibrator<'_> {
    pub(crate) fn fingerprint(&self) -> [u8; 32] {
        let mut bytes=self.identity_bytes();
        bytes.extend_from_slice(blake3::hash(include_bytes!("../../base/src/calibration.rs")).as_bytes());
        bytes.extend_from_slice(blake3::hash(include_bytes!("calibrate.rs")).as_bytes());
        *blake3::hash(&bytes).as_bytes()
    }
}

trait ApplyTuning { fn apply(self, node: &mut Node) -> Result<()>; }
impl ApplyTuning for TuningOverrides {
    fn apply(self, node: &mut Node) -> Result<()> {
        if let Some(value)=self.hp_base {override_child(node,"hp-base",i64::from(value))?;}
        if let Some(value)=self.hp_per_level {override_child(node,"hp-per-level",i64::from(value))?;}
        if let Some(value)=self.xp_first_level {override_child(node,"xp-first-level",i64::from(value))?;}
        if let Some(value)=self.xp_growth {override_child(node,"xp-growth",i64::from(value))?;}
        if let Some(value)=self.encounter_xp {override_child(node,"encounter-xp",i64::from(value))?;}
        if let Some(value)=self.discovery_xp {override_child(node,"discovery-xp",i64::from(value))?;}
        if let Some(value)=self.fled_xp_share {override_child(node,"fled-xp-share",i64::from(value))?;}
        if let Some(value)=self.hunt_fatigue {override_child(node,"hunt-fatigue",i64::from(value))?;}
        if let Some(value)=self.explore_fatigue {override_child(node,"explore-fatigue",i64::from(value))?;}
        if let Some(value)=self.travel_fatigue {override_child(node,"travel-fatigue",i64::from(value))?;}
        if let Some(value)=self.fatigue_penalty_at {override_child(node,"fatigue-penalty-at",i64::from(value))?;}
        if let Some(value)=self.rest_fatigue_per_hour {override_child(node,"rest-fatigue-per-hour",i64::from(value))?;}
        if let Some(value)=self.rest_full_hp_minutes {override_child(node,"rest-full-hp-minutes",i64::from(value))?;}
        if let Some(value)=self.explore_minutes {override_child(node,"explore-minutes",i64::from(value))?;}
        if let Some(value)=self.dungeon_explore_minutes {override_child(node,"dungeon-explore-minutes",i64::from(value))?;}
        if let Some(value)=self.repair_minutes {override_child(node,"repair-minutes",i64::from(value))?;}
        if let Some(value)=self.write_guide_minutes {override_child(node,"write-guide-minutes",i64::from(value))?;}
        if let Some(value)=self.copy_guide_minutes {override_child(node,"copy-guide-minutes",i64::from(value))?;}
        if let Some(value)=self.max_episode_minutes {override_child(node,"max-episode-minutes",i64::from(value))?;}
        if let Some(value)=self.npc_success_multiplier {override_child(node,"npc-success-multiplier",i64::from(value))?;}
        if let Some(value)=self.npc_upgrade_fee {override_child(node,"npc-upgrade-fee",i64::from(value))?;}
        if let Some(value)=self.npc_repair_fee {override_child(node,"npc-repair-fee",i64::from(value))?;}
        if let Some(value)=self.prosthetic_fee {override_child(node,"prosthetic-fee",i64::from(value))?;}
        if let Some(value)=self.player_repair_fee {override_child(node,"player-repair-fee",i64::from(value))?;}
        if let Some(value)=self.combat_skill_gain {override_child(node,"combat-skill-gain",i64::from(value))?;}
        if let Some(value)=self.searching_skill_gain {override_child(node,"searching-skill-gain",i64::from(value))?;}
        if let Some(value)=self.smithing_skill_gain {override_child(node,"smithing-skill-gain",i64::from(value))?;}
        if let Some(value)=self.boss_reset_minutes {override_child(node,"boss-reset-minutes",i64::from(value))?;}
        if let Some(value)=self.career_margin {override_child(node,"career-margin",i64::from(value))?;}
        if let Some(value)=self.method_margin {override_child(node,"method-margin",i64::from(value))?;}
        if let Some(value)=self.trait_drift_limit {override_child(node,"trait-drift-limit",i64::from(value))?;}
        if let Some(value)=self.confidence_tell {override_child(node,"confidence-tell",i64::from(value))?;}
        if let Some(value)=self.gossip_facts {override_child(node,"gossip-facts",i64::from(value))?;}
        if let Some(value)=self.default_retreat_below {override_child(node,"default-retreat-below",i64::from(value))?;}
        if let Some(value)=self.default_potion_below {override_child(node,"default-potion-below",i64::from(value))?;}
        if let Some(value)=self.gate_fee {override_child(node,"gate-fee",i64::from(value))?;}
        if let Some(value)=self.career_reviews {override_child(node,"career-reviews",i64::from(value))?;}
        if let Some(value)=self.assumption_confidence {override_child(node,"assumption-confidence",i64::from(value))?;}
        if let Some(value)=self.emergency_hp {override_child(node,"emergency-hp",i64::from(value))?;}
        if let Some(value)=self.emergency_fatigue {override_child(node,"emergency-fatigue",i64::from(value))?;}
        if let Some(value)=self.offer_threshold {override_child(node,"offer-threshold",i64::from(value))?;}
        if let Some(value)=self.proposal_threshold {override_child(node,"proposal-threshold",i64::from(value))?;}
        if let Some(value)=self.obligation_base {override_child(node,"obligation-base",i64::from(value))?;}
        if let Some(value)=self.obligation_loyalty_weight {override_child(node,"obligation-loyalty-weight",i64::from(value))?;}
        if let Some(value)=self.obligation_relationship_weight {override_child(node,"obligation-relationship-weight",i64::from(value))?;}
        if let Some(value)=self.offer_trait_threshold {override_child(node,"offer-trait-threshold",i64::from(value))?;}
        if let Some(value)=self.raid_grace_minutes {override_child(node,"raid-grace-minutes",i64::from(value))?;}
        if let Some(value)=self.raid_notice_minutes {override_child(node,"raid-notice-minutes",i64::from(value))?;}
        if let Some(value)=self.hop_decay {override_child(node,"hop-decay",i64::from(value))?;}
        if let Some(value)=self.relationship_familiarity_decay {override_child(node,"relationship-familiarity-decay",i64::from(value))?;}
        if let Some(value)=self.relationship_trust_decay {override_child(node,"relationship-trust-decay",i64::from(value))?;}
        if let Some(value)=self.relationship_affinity_decay {override_child(node,"relationship-affinity-decay",i64::from(value))?;}
        if let Some(value)=self.last_attack_envy_divisor {override_child(node,"last-attack-envy-divisor",i64::from(value))?;}
        if let Some(value)=self.narrow_survival_hp_threshold {override_child(node,"narrow-survival-hp-threshold",i64::from(value))?;}
        if let Some(value)=self.wealth_loss_threshold {override_child(node,"wealth-loss-threshold",i64::from(value))?;}
        if let Some(value)=self.trait_drift_significance {override_child(node,"trait-drift-significance",i64::from(value))?;}
        if let Some(value)=self.knowledge_sales_week_target {override_child(node,"knowledge-sales-week-target",i64::from(value))?;}
        if let Some(value)=self.player_upgrade_success_base {override_child(node,"player-upgrade-success-base",i64::from(value))?;}
        if let Some(value)=self.player_upgrade_skill_divisor {override_child(node,"player-upgrade-skill-divisor",i64::from(value))?;}
        if let Some(value)=self.smithing_success_gain_multiplier {override_child(node,"smithing-success-gain-multiplier",i64::from(value))?;}
        if let Some(value)=self.conflicting_evidence_divisor {override_child(node,"conflicting-evidence-divisor",i64::from(value))?;}
        if let Some(value)=self.misinformation_trust_divisor {override_child(node,"misinformation-trust-divisor",i64::from(value))?;}
        if let Some(value)=self.encounter_group_danger_after {override_child(node,"encounter-group-danger-after",i64::from(value))?;}
        if let Some(value)=self.encounter_group_danger_cap {override_child(node,"encounter-group-danger-cap",i64::from(value))?;}
        if let Some(value)=self.belief_capacity_step {override_child(node,"belief-capacity-step",i64::from(value))?;}
        if let Some(value)=self.haggle_step {override_child(node,"haggle-step",i64::from(value))?;}
        if let Some(value)=self.persuasion_weight {override_child(node,"persuasion-weight",i64::from(value))?;}
        if let Some(value)=self.weapon_type_margin {override_child(node,"weapon-type-margin",i64::from(value))?;}
        Ok(())
    }
}


#[derive(Clone, Copy)]
enum Rounding { Floor, Duration }

fn scaled(value: i64, factor: u32, minimum: i64, maximum: i64, rounding: Rounding) -> Result<i64> {
    if !(minimum..=maximum).contains(&value) { return Err(Error::new(format!("authored calibration input {value} is outside {minimum}..={maximum}"))); }
    let product = value.checked_mul(i64::from(factor)).ok_or_else(|| Error::new("calibration multiplication overflow"))?;
    let result = match rounding {
        Rounding::Floor => mul_div(value, i64::from(factor), 1000),
        Rounding::Duration => ceil_div(product, 1000),
    };
    if !(minimum..=maximum).contains(&result) { return Err(Error::new(format!("calibrated value {result} is outside {minimum}..={maximum}"))); }
    if matches!(rounding, Rounding::Duration) && value > 0 && result == 0 { return Err(Error::new("calibration would erase a positive duration")); }
    Ok(result)
}

fn argument(node: &mut Node, index: usize, factor: u32, minimum: i64, maximum: i64, rounding: Rounding) -> Result<()> {
    if factor == 1000 { return Ok(()); }
    let name = node.name().to_owned();
    let value = node.arg_mut(index).ok_or_else(|| Error::new(format!("calibration requires argument {index} of {name}")))?;
    let Value::Integer(number) = value else { return Err(Error::new(format!("calibration requires an integer argument of {name}"))); };
    *number = scaled(*number, factor, minimum, maximum, rounding)?;
    Ok(())
}

fn property(node: &mut Node, key: &str, factor: u32, minimum: i64, maximum: i64, rounding: Rounding) -> Result<()> {
    if factor == 1000 { return Ok(()); }
    if let Some(value) = node.prop_mut(key) {
        let Value::Integer(number) = value else { return Err(Error::new(format!("calibration requires integer property {key}"))); };
        *number = scaled(*number, factor, minimum, maximum, rounding)?;
    }
    Ok(())
}

fn children(node: &mut Node, names: &[&str], factor: u32, maximum: i64, rounding: Rounding) -> Result<()> {
    if factor == 1000 { return Ok(()); }
    for child in node.ensure_children().iter_mut().filter(|child| names.contains(&child.name())) {
        argument(child, 0, factor, 0, maximum, rounding)?;
    }
    Ok(())
}

/// Encounter rates stay authored integers; validate exact scaled exposure before
/// rounding can hide a fractional rate above its maximum.
fn validate_encounter_rate(node:&Node,name:&str,frequency:u32,maximum:i64)->Result<()> {
    for child in node.children().unwrap_or_default().iter().filter(|child|child.name()==name) {
        let rate=child.arg(0).and_then(Value::as_integer).ok_or_else(||Error::new(format!("calibration requires an integer argument of {name}")))?;
        if !(0..=maximum).contains(&rate) {return Err(Error::new(format!("authored {name} {rate} is outside 0..={maximum}")));}
        let effective=rate.checked_mul(i64::from(frequency)).ok_or_else(||Error::new("encounter frequency multiplication overflow"))?;
        let limit=maximum.checked_mul(1000).ok_or_else(||Error::new("encounter frequency bound overflow"))?;
        if effective>limit {return Err(Error::new(format!("effective {name} encounter frequency {effective}/1000 is outside 0..={maximum}")));}
    }
    Ok(())
}

fn override_child(node: &mut Node, name: &str, number: i64) -> Result<()> {
    let child = node.ensure_children().iter_mut().find(|child| child.name() == name)
        .ok_or_else(|| Error::new(format!("calibration override {name} requires its authored tuning field")))?;
    let value = child.arg_mut(0).ok_or_else(|| Error::new(format!("calibration override {name} requires an argument")))?;
    let Value::Integer(_) = value else { return Err(Error::new(format!("calibration override {name} requires an authored integer"))); };
    if tuning_probability(name) && !(0..=1000).contains(&number) { return Err(Error::new(format!("calibration override {name} must be within 0..=1000"))); }
    *value = Value::Integer(number);
    Ok(())
}

fn tuning_probability(name: &str) -> bool {
    matches!(name, "fled-xp-share" | "fatigue-penalty-at" | "npc-success-multiplier" | "confidence-tell" | "default-retreat-below" | "default-potion-below" | "assumption-confidence" | "emergency-hp" | "emergency-fatigue" | "offer-trait-threshold" | "hop-decay" | "narrow-survival-hp-threshold" | "wealth-loss-threshold" | "player-upgrade-success-base")
}

/// Classification follows the world's declarations, including bosses that bar a
/// labyrinth level. Battle tags are descriptive and are not authoritative here.
pub(crate) fn boss_classes(nodes: &[SourceNode]) -> Result<BTreeMap<String, bool>> {
    let mut classes = BTreeMap::new();
    for source in nodes.iter().filter(|source| source.category() == "boss") {
        let field = source.node.children().unwrap_or_default().iter().find(|child| child.name() == "field")
            .and_then(|child| child.arg(0)).and_then(Value::as_bool).unwrap_or(false);
        classes.insert(source.name()?.to_owned(), field);
    }
    for source in nodes.iter().filter(|source| source.category() == "labyrinth") {
        for level in source.node.children().unwrap_or_default().iter().filter(|child| child.name() == "level") {
            if let Some(name) = level.prop("barred-by").and_then(Value::as_string) {
                let field = classes.get_mut(name).ok_or_else(|| source.error(format!("labyrinth bars an unknown boss {name}")))?;
                *field = true;
            }
        }
    }
    Ok(classes)
}

pub(crate) fn read_boss_classes(directory: &std::path::Path) -> Result<BTreeMap<String, bool>> {
    let nodes: Vec<_> = source::read_facet(directory, Facet::World)?.into_iter().flat_map(|file| file.nodes).collect();
    boss_classes(&nodes)
}

const U16: i64 = u16::MAX as i64;
const U32: i64 = u32::MAX as i64;
const I32: i64 = i32::MAX as i64;
const I16: i64 = i16::MAX as i64;

impl Calibrator<'_> {
    pub(crate) fn world(&self, nodes: &mut [SourceNode]) -> Result<()> {
        let classes = boss_classes(nodes)?;
        let guild_conditions: BTreeSet<String> = nodes.iter().filter(|source|source.category()=="guilds").flat_map(|source|source.node.children().unwrap_or_default()).filter(|child|child.name()=="standard").flat_map(|standard|standard.children().unwrap_or_default()).filter(|child|child.name()=="condition").filter_map(|child|child.arg(0).and_then(Value::as_string).map(str::to_owned)).collect();
        self.world_policy.require_active_categories(nodes)?;
        for source in nodes.iter_mut() {
            let location = format!("{}:{}", source.path, source.line);
            if source.category()=="condition" && source.name().ok().is_some_and(|name|guild_conditions.contains(name)) {
                scale_modifiers(&mut source.node,self.guilds.effects,I16)?;
            }
            self.world_node(&mut source.node, &classes).and_then(|_|self.world_policy.apply(&mut source.node)).map_err(|error| Error::new(format!("{location}: {error}")))?;
        }
        self.global_tables(nodes)?;
        self.fixed_duration_bounds(nodes)?;
        self.explore_bounds(nodes)?;
        Ok(())
    }

    fn world_node(&self, node: &mut Node, classes: &BTreeMap<String, bool>) -> Result<()> {
        use Rounding::{Duration, Floor};
        match node.name() {
            "tuning" => {
                children(node, &["hp-base", "hp-per-level"], self.combat.player_vitality, U16, Floor)?;
                children(node, &["xp-first-level"], self.progression.level_cost, U16, Floor)?;
                children(node, &["encounter-xp"], self.progression.encounter_xp, U16, Floor)?;
                children(node, &["discovery-xp"], self.progression.discovery_xp, U16, Floor)?;
                children(node, &["combat-skill-gain"], self.progression.combat_learning, U16, Floor)?;
                children(node, &["searching-skill-gain"], self.progression.searching_learning, U16, Floor)?;
                children(node, &["smithing-skill-gain"], self.progression.crafting_learning, U16, Floor)?;
                children(node, &["explore-minutes"], self.pacing.field_exploration, U16, Duration)?;
                children(node, &["dungeon-explore-minutes"], self.pacing.dungeon_exploration, U16, Duration)?;
                children(node, &["repair-minutes"], self.pacing.work, U16, Duration)?;
                children(node, &["write-guide-minutes", "copy-guide-minutes"], self.pacing.guides, U16, Duration)?;
                children(node, &["raid-notice-minutes", "raid-grace-minutes"], self.pacing.raid_notice, U16, Duration)?;
                children(node, &["npc-upgrade-fee", "npc-repair-fee", "prosthetic-fee", "player-repair-fee", "gate-fee"], self.economy.prices, U16, Floor)?;
                children(node, &["hunt-fatigue", "explore-fatigue", "travel-fatigue"], self.recovery.fatigue, U16, Floor)?;
                children(node, &["rest-fatigue-per-hour"], self.recovery.fatigue_recovery, U16, Floor)?;
                inverse_children(node, &["rest-full-hp-minutes"], self.recovery.health_recovery, U16)?;
                children(node, &["assumption-confidence", "hop-decay"], self.knowledge.confidence, 1000, Floor)?;
                children(node, &["relationship-familiarity-decay", "relationship-trust-decay", "relationship-affinity-decay"], self.relationships.decay, U16, Floor)?;
                self.tuning.apply(node)?;
            }
            "edge" => {
                children(node, &["minutes"], self.pacing.travel, U16, Duration)?;
                children(node, &["difficulty"], self.difficulty.routes, U16, Floor)?;
                validate_encounter_rate(node,"encounter-rate",self.supplies.encounter_frequency,1000)?;
            }
            "verb" => {
                children(node, &["fatigue-per-hour"], self.recovery.fatigue, U16, Floor)?;
                let resolver=node.children().unwrap_or_default().iter().find(|child|child.name()=="resolver").and_then(|child|child.arg(0)).and_then(Value::as_string);
                if matches!(resolver,Some("confide"|"keep-wake")) {children(node,&["min-minutes","max-minutes"],self.pacing.relationship_activities,U16,Duration)?;}
            }
            "location" => {
                children(node, &["difficulty"], self.difficulty.location, U16, Floor)?;
                children(node, &["level-min", "level-max"], self.difficulty.enemy_levels, U16, Floor)?;
                children(node, &["inn-price"], self.economy.prices, U32, Floor)?;
                validate_encounter_rate(node,"encounters-per-hour",self.supplies.encounter_frequency,U16)?;
                children(node, &["spawn-pool"], self.supplies.encounter_capacity, U16, Floor)?;
                children(node, &["respawn-per-hour"], self.supplies.encounter_replenishment, U16, Floor)?;
            }
            "monster" => {
                children(node, &["level"], self.difficulty.enemy_levels, U16, Floor)?;
                children(node, &["col-min", "col-max"], self.economy.rewards, U32, Floor)?;
                for drop in node.ensure_children().iter_mut().filter(|child| child.name() == "drop") {
                    property(drop, "quantity", self.supplies.drop_quantity, 0, U16, Floor)?;
                    property(drop,"chance",self.supplies.drop_chance,0,1000,Floor)?;
                }
            }
            "encounter-table" => {
                for group in node.ensure_children().iter_mut().filter(|child|child.name()=="group") {property(group,"count",self.supplies.encounter_group_count,1,U16,Floor)?;}
            }
            "key" => children(node,&["chance"],self.supplies.key_chance,1000,Floor)?,
            "chance-at" => {
                for happens in node.ensure_children().iter_mut().filter(|child|child.name()=="happens") {property(happens,"odds",self.supplies.chance_odds,0,1000,Floor)?;}
            }
            "goal" => {
                children(node,&["abandon-after-failures"],self.coordination.goal_patience,U16,Floor)?;
                for abandon in node.ensure_children().iter_mut().filter(|child|child.name()=="abandon-if") {property(abandon,"days",self.coordination.goal_patience,0,U16,Duration)?;}
            }
            "storylet" => {
                children(node,&["weight"],self.coordination.storylet_weights,U16,Floor)?;
                children(node,&["cooldown-minutes","window-minutes"],self.coordination.storylet_cooldown,U16,Duration)?;
                children(node,&["base-price"],self.economy.prices,U16,Floor)?;
            }
            "commitment" => children(node,&["grace-minutes"],self.coordination.commitment_grace,U16,Duration)?,
            "deed" => {
                children(node,&["weight"],self.renown.deed_gain,U16,Floor)?;
                children(node,&["decay-per-day"],self.renown.deed_decay,U16,Floor)?;
            }
            "fortune-kind" => children(node,&["col"],self.economy.rewards,U16,Floor)?,
            "chance" => {
                match node.arg(0).and_then(Value::as_string) {
                    Some("cache"|"wounded-stranger")=>children(node,&["amount"],self.economy.rewards,U32,Floor)?,
                    Some("spring")=>children(node,&["amount"],self.recovery.health_recovery,1000,Floor)?,
                    Some("collapsed-passage")=>children(node,&["amount"],self.recovery.fatigue,U32,Floor)?,
                    _=>{}
                }
            }
            "condition" => {
                children(node,&["lasts-minutes"],self.conditions.duration,U16,Duration)?;
                scale_modifiers(node,self.conditions.strength,I16)?;
            }
            "chronicle" => {
                for ease in node.ensure_children().iter_mut().filter(|child|child.name()=="ease") {argument(ease,1,self.stress.relief,0,U16,Floor)?;}
            }
            "habit" => {
                children(node,&["gain-per-use"],self.habits.buildup,U16,Floor)?;
                children(node,&["fade-per-day"],self.habits.fade,U16,Floor)?;
                children(node,&["tolerance-at","dependence-at"],self.habits.thresholds,1000,Floor)?;
                children(node,&["dry-days-to-clear"],self.habits.dry_days,U16,Duration)?;
            }
            "trap-kind" => {
                children(node,&["disarm"],self.trap_kinds.disarm_threshold,1000,Floor)?;
                children(node,&["harm"],self.trap_kinds.harm,1000,Floor)?;
                children(node,&["fatigue"],self.trap_kinds.fatigue,1000,Floor)?;
                children(node,&["brings"],self.trap_kinds.reinforcements,4,Floor)?;
            }
            "dressing" => {
                children(node,&["points"],self.dressings.points,i64::from(u8::MAX),Floor)?;
                for uses in node.ensure_children().iter_mut().filter(|child|child.name()=="uses") {argument(uses,0,self.dressings.uses,1,i64::from(u8::MAX),Floor)?;}
            }
            "chance-draw" => children(node,&["lean"],self.luck.draw_lean,U16,Floor)?,
            "boss" => {
                let name = node.arg(0).and_then(Value::as_string).ok_or_else(|| Error::new("boss calibration requires its name"))?;
                let field = classes.get(name).copied().ok_or_else(|| Error::new("boss calibration requires its world classification"))?;
                let (vitality, attributes) = if field {(self.combat.field_boss_vitality, self.combat.field_boss_attributes)} else {(self.combat.floor_boss_vitality, self.combat.floor_boss_attributes)};
                let (size, level) = if field {(self.boss_asks.field_min_size, self.boss_asks.field_min_level)} else {(self.boss_asks.floor_min_size, self.boss_asks.floor_min_level)};
                for (name, value) in [("raid-min-size", size), ("raid-min-level", level)] {
                    if let Some(value) = value {
                        if value == 0 {return Err(Error::new("boss entry asks must be positive"));}
                        override_child(node, name, i64::from(value))?;
                    }
                }
                children(node, &["recommended-power"], attributes, U32, Floor)?;
                children(node, &["xp"], self.progression.boss_xp, U32, Floor)?;
                children(node, &["col"], self.economy.rewards, U32, Floor)?;
                for phase in node.ensure_children().iter_mut().filter(|child| child.name() == "phase") {
                    property(phase, "hp", vitality, 1, U32, Floor)?;
                }
            }
            "item" => {
                children(node, &["attack", "per-plus"], self.combat.weapons, U16, Floor)?;
                children(node, &["per-plus"], self.combat.weapon_upgrades, U16, Floor)?;
                children(node, &["defense"], self.combat.armor, U16, Floor)?;
                children(node, &["durability"], self.combat.durability, U16, Floor)?;
                children(node, &["heal"], self.recovery.remedy_healing, U16, Floor)?;
                children(node, &["buy-price", "sell-price"], self.economy.prices, U32, Floor)?;
            }
            "vendor" | "shelf" => {
                for stock in node.ensure_children().iter_mut().filter(|child| child.name() == "stock") {
                    property(stock, "price", self.economy.prices, 0, U32, Floor)?;
                }
            }
            "population" => children(node, &["wallet"], self.economy.starting_money, U32, Floor)?,
            "consideration" => children(node, &["weight"], self.agents.consideration_weights, U16, Floor)?,
            "career" => {
                for goal in node.ensure_children().iter_mut().filter(|child| child.name() == "goal") {
                    property(goal, "weight", self.agents.goal_weights, 0, U16, Floor)?;
                }
            }
            "fact" => {
                children(node, &["decay-per-day"], self.knowledge.decay, U16, Floor)?;
                children(node, &["price"], self.economy.prices, U16, Floor)?;
                children(node, &["price"], self.knowledge.prices, U16, Floor)?;
            }
            "rel-rule" => {
                for child in node.ensure_children().iter_mut().filter(|child| matches!(child.name(), "trust" | "affinity" | "respect" | "familiarity")) {
                    argument(child, 0, self.relationships.gains, i16::MIN as i64, I16, Floor)?;
                }
            }
            "relationships" => {
                children(node, &["date-minutes", "wedding-minutes", "intimacy-minutes", "reconcile-minutes", "care-minutes"], self.pacing.relationship_activities, U16, Duration)?;
                children(node, &["date-cost", "wedding-cost"], self.economy.prices, U32, Floor)?;
                children(node, &["care-eases"], self.stress.relief, U16, Floor)?;
                children(node, &["care-recovers"], self.recovery.fatigue_recovery, U16, Floor)?;
                children(node, &["grief-strain", "guilt-strain"], self.stress.gains, U16, Floor)?;
                for child in node.ensure_children().iter_mut().filter(|child| matches!(child.name(), "date-affinity" | "marriage-affinity" | "marriage-trust" | "intimacy-affinity" | "company-affinity" | "company-trust" | "betrayal-trust" | "separation-trust" | "forgive-trust" | "recovery-trust")) {
                    argument(child, 0, self.relationships.gains, i16::MIN as i64, I16, Floor)?;
                }
                children(node, &["familiarity"], self.relationships.gains, U16, Floor)?;
            }
            "recipe" => {
                children(node, &["minutes"], self.pacing.work, U16, Duration)?;
                children(node, &["difficulty"], self.difficulty.recipes, 1000, Floor)?;
            }
            "trap" => children(node, &["difficulty"], self.difficulty.traps, U16, Floor)?,
            "hidden-room" => {
                children(node,&["difficulty"],self.difficulty.rooms,U16,Floor)?;
                for cache in node.ensure_children().iter_mut().filter(|child|child.name()=="cache") {property(cache,"col",self.economy.rewards,0,U32,Floor)?;}
            }
            "labyrinth" => {
                for level in node.ensure_children().iter_mut().filter(|child| child.name() == "level") { property(level, "difficulty", self.difficulty.routes, 0, U16, Floor)?; }
            }
            "crafting" => {
                children(node, &["practice-gain"], self.progression.crafting_learning, U16, Floor)?;
                for station in node.ensure_children().iter_mut().filter(|child| child.name() == "station") {
                    property(station, "fee", self.economy.prices, 0, U16, Floor)?;
                }
            }
            "angling" => {
                children(node, &["skill-gain"], self.progression.fishing_learning, U16, Floor)?;
                children(node, &["bait-stock"], self.supplies.vendor_stock, U16, Floor)?;
            }
            "water" => children(node, &["stock-per-day"], self.supplies.fishing_stock, U16, Floor)?,
            "dish" | "book" => children(node, &["price"], self.economy.prices, U32, Floor)?,
            "stock-market" => {
                for price in node.ensure_children().iter_mut().filter(|child| child.name() == "price") { argument(price, 1, self.economy.prices, 0, U16, Floor)?; }
            }
            "pastime" => {
                children(node, &["fee"], self.economy.prices, U16, Floor)?;
                children(node, &["eases-per-hour"], self.stress.relief, U16, Floor)?;
            }
            "town" => {
                children(node, &["bathhouse-fee"], self.economy.prices, U32, Floor)?;
                children(node, &["kitchen-fee"], self.economy.prices, U16, Floor)?;
            }
            "dwelling" => children(node, &["rent-weekly", "price"], self.economy.prices, U32, Floor)?,
            "chest" | "errand" => children(node, &["col", "reward-col"], self.economy.rewards, U32, Floor)?,
            "remedy" => {
                children(node, &["heals"], self.recovery.remedy_healing, U16, Floor)?;
                children(node, &["eases"], self.stress.relief, U16, Floor)?;
            }
            "apothecary" => {
                children(node, &["shelf-stock"], self.supplies.vendor_stock, U16, Floor)?;
                for aid in node.ensure_children().iter_mut().filter(|child| child.name() == "first-aid") {
                    property(aid, "gain", self.progression.aid_learning, 0, U16, Floor)?;
                }
            }
            "medicine" => {
                children(node, &["close-days"], self.recovery.wound_duration, u8::MAX as i64, Duration)?;
                for child in node.ensure_children() {
                    match child.name() {
                        "town-healer" => for key in ["visit", "staunch"] { property(child, key, self.economy.prices, 0, U16, Floor)?; },
                        "stage" => property(child, "fee", self.economy.prices, 0, U16, Floor)?,
                        "forage" => {
                            property(child, "per-hour", self.supplies.forage_yield, 0, U16, Floor)?;
                            property(child, "gain", self.progression.foraging_learning, 0, U16, Floor)?;
                            property(child, "discovery", self.knowledge.discovery, 0, U16, Floor)?;
                        }
                        _ => {}
                    }
                }
            }
            "dungeon" => {
                children(node, &["practice"], self.progression.searching_learning, U16, Floor)?;
                for child in node.ensure_children() {
                    match child.name() {
                        "rest" => {
                            property(child, "heals", self.recovery.health_recovery, 0, 1000, Floor)?;
                            property(child, "eases", self.recovery.fatigue_recovery, 0, U16, Floor)?;
                        }
                        "notice" => for key in ["walking", "searching"] { property(child, key, self.knowledge.discovery, 0, 1000, Floor)?; },
                        _ => {}
                    }
                }
            }
            "nerve" => {
                children(node, &["comfort-eases", "confide-eases", "quiet-eases", "camp-eases"], self.stress.relief, U16, Floor)?;
                children(node, &["witness-strain"], self.stress.gains, U16, Floor)?;
            }
            "leisure" => {
                for weather in node.ensure_children().iter_mut().filter(|child| child.name() == "weather") {property(weather, "clear-eases", self.stress.relief, 0, U16, Floor)?;}
                children(node, &["practice-per-hour"], self.progression.crafting_learning, U16, Floor)?;
                for strain in node.ensure_children().iter_mut().filter(|child| child.name() == "strain") {
                    argument(strain, 1, self.stress.gains, 0, U16, Floor)?;
                }
            }
            "guilds" => self.world_guilds(node)?,
            _ => {}
        }
        Ok(())
    }

    fn world_guilds(&self, node: &mut Node) -> Result<()> {
        use Rounding::Floor;
        children(node, &["registration-fee"], self.economy.guild_costs, U32, Floor)?;
        children(node, &["registration-fame", "prestige-shelter-penalty"], self.guilds.fame_requirements, U32, Floor)?;
        for child in node.ensure_children() {
            match child.name() {
                "level" => {
                    children(child, &["prestige"], self.guilds.fame_requirements, U32, Floor)?;
                    children(child, &["fee", "weekly"], self.economy.guild_costs, U32, Floor)?;
                }
                "work" | "standard" => {
                    children(child, &["cost", "upkeep"], self.economy.guild_costs, U32, Floor)?;
                    for effect in child.ensure_children().iter_mut().filter(|effect| effect.name() == "effect") {
                        argument(effect, 0, self.guilds.effects, i16::MIN as i64, I16, Floor)?;
                    }
                }
                "aim-weight" => argument(child, 0, self.guilds.coordination_weights, 0, U16, Floor)?,
                "member-weight" | "standing-benefit" | "standing-cost" | "grievance-weight" => argument(child, 0, self.guilds.coordination_weights, i16::MIN as i64, I16, Floor)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn explore_bounds(&self, nodes: &mut [SourceNode]) -> Result<()> {
        if self.pacing.field_exploration == 1000 && self.pacing.dungeon_exploration == 1000 && self.tuning.explore_minutes.is_none() && self.tuning.dungeon_explore_minutes.is_none() { return Ok(()); }
        let Some(tuning) = nodes.iter().find(|source| source.category() == "tuning") else { return Ok(()); };
        let minutes = |name: &str| tuning.node.children().unwrap_or_default().iter().find(|child| child.name() == name).and_then(|child| child.arg(0)).and_then(Value::as_integer);
        let (Some(field), Some(dungeon)) = (minutes("explore-minutes"), minutes("dungeon-explore-minutes")) else { return Err(tuning.error("exploration calibration requires both authored durations")); };
        let Some(explore) = nodes.iter_mut().find(|source| source.category() == "verb" && source.node.children().unwrap_or_default().iter().any(|child| child.name() == "resolver" && child.arg(0).and_then(Value::as_string) == Some("explore"))) else { return Err(Error::new("exploration calibration requires the shared explore verb")); };
        let minimum = field.min(dungeon);
        let maximum = field.max(dungeon);
        // These are the two resolver durations. Both controllers must be able to
        // submit either one through the same authored verb contract.
        override_child(&mut explore.node, "min-minutes", minimum)?;
        override_child(&mut explore.node, "max-minutes", maximum)?;
        Ok(())
    }
}

fn inverse_children(node: &mut Node, names: &[&str], factor: u32, maximum: i64) -> Result<()> {
    if factor == 1000 { return Ok(()); }
    if factor == 0 { return Err(Error::new("health recovery multiplier must be positive")); }
    for child in node.ensure_children().iter_mut().filter(|child| names.contains(&child.name())) {
        let Some(Value::Integer(number)) = child.arg_mut(0) else { return Err(Error::new("recovery duration requires an authored integer")); };
        let value = *number;
        if !(1..=maximum).contains(&value) { return Err(Error::new("authored recovery duration must be positive")); }
        let changed = ceil_div(value.checked_mul(1000).ok_or_else(|| Error::new("recovery duration overflow"))?, i64::from(factor));
        if !(1..=maximum).contains(&changed) { return Err(Error::new("calibrated recovery duration overflow")); }
        *number = changed;
    }
    Ok(())
}

impl Calibrator<'_> {
    pub(crate) fn needs_boss_classes(&self) -> bool {
        self.combat.field_boss_vitality != 1000 || self.combat.field_boss_attributes != 1000 || self.combat.floor_boss_vitality != 1000 || self.combat.floor_boss_attributes != 1000 || self.combat.field_boss_damage != 1000 || self.combat.floor_boss_damage != 1000 || self.combat.field_boss_resilience != 1000 || self.combat.floor_boss_resilience != 1000 || self.combat.field_boss_body_resilience != 1000 || self.combat.floor_boss_body_resilience != 1000 || self.accuracy.field_boss != 0 || self.accuracy.floor_boss != 0
    }

    pub(crate) fn stamp(&self, classes: &BTreeMap<String, bool>) -> [u8; 32] {
        let fingerprint = self.fingerprint();
        if !self.needs_boss_classes() { return fingerprint; }
        let mut bytes = fingerprint.to_vec();
        for (name, field) in classes {
            bytes.extend_from_slice(&(name.len() as u64).to_le_bytes());
            bytes.extend_from_slice(name.as_bytes());
            bytes.push(u8::from(*field));
        }
        *blake3::hash(&bytes).as_bytes()
    }

    pub(crate) fn battle(&self, nodes: &mut [SourceNode], classes: &BTreeMap<String, bool>) -> Result<()> {
        self.battle_policy.require_active_categories(nodes)?;
        let mut boss_species = BTreeMap::new();
        for source in nodes.iter().filter(|source| source.category() == "boss" || source.category() == "bridge") {
            let mappings: Vec<&Node> = if source.category() == "boss" {vec![&source.node]} else {source.node.children().unwrap_or_default().iter().filter(|child| child.name() == "boss").collect()};
            for mapping in mappings {
                let Some(name) = mapping.prop("mirrors-boss").and_then(Value::as_string) else { continue; };
                let Some(species) = mapping.prop("species").and_then(Value::as_string) else { continue; };
                if let Some(field) = classes.get(name) {
                    if let Some(earlier) = boss_species.insert(species.to_owned(), *field) && earlier != *field { return Err(source.error("one battle species cannot have both field and floor boss calibration")); }
                } else if self.needs_boss_classes() { return Err(source.error(format!("boss calibration requires the world classification of {name}"))); }
                else {boss_species.insert(species.to_owned(),false);}
            }
        }
        let guild_tags: BTreeSet<String> = nodes.iter().find(|source|source.category()=="core").and_then(|source|source.node.children()).and_then(|children|children.iter().find(|child|child.name()=="guild-standards")).map(|standards|standards.entries().iter().filter_map(|entry|entry.value().as_string().map(str::to_owned)).collect()).unwrap_or_default();
        for status in nodes.iter_mut().filter(|source|source.category()=="status") {
            if status.node.prop("tags").and_then(Value::as_string).is_some_and(|tags|tags.split_whitespace().any(|tag|guild_tags.contains(tag))) {scale_modifiers(&mut status.node,self.guilds.effects,I32)?;}
        }
        let player = nodes.iter().find(|source| source.category() == "bridge").and_then(|source| source.node.children()).and_then(|children| children.iter().find(|child| child.name() == "player")).and_then(|player| player.prop("species")).and_then(Value::as_string).map(str::to_owned);
        if player.is_none() && (self.combat.player_vitality != 1000 || self.combat.player_attributes != 1000) { return Err(Error::new("player combat calibration requires an authored world bridge")); }
        let stress = nodes.iter().find(|source|source.category()=="core").and_then(|source|source.node.children()).and_then(|children|children.iter().find(|child|child.name()=="stress")).and_then(|stress|stress.arg(0)).and_then(Value::as_string).map(str::to_owned);
        let vitality = nodes.iter().find(|source| source.category() == "core").and_then(|source| source.node.children()).and_then(|children| children.iter().find(|child| child.name() == "vitality")).and_then(|vitality| vitality.arg(0)).and_then(Value::as_string).map(str::to_owned);
        self.creature_modifiers(nodes, &boss_species, player.as_deref())?;
        let resilience_gauges = nodes.iter().find(|source| source.category() == "core").and_then(|source| source.node.children()).map(|children| children.iter().filter(|child| matches!(child.name(), "poise" | "shock")).filter_map(|child| child.arg(0).and_then(Value::as_string).map(str::to_owned)).collect::<Vec<_>>()).unwrap_or_default();
        let blood_gauge = nodes.iter().find(|source| source.category() == "core").and_then(|source| source.node.children()).and_then(|children| children.iter().find(|child| child.name() == "blood")).and_then(|child| child.arg(0)).and_then(Value::as_string).map(str::to_owned);
        for source in nodes.iter_mut().filter(|source| source.category() == "species") {
            let name = source.node.arg(0).and_then(Value::as_string).unwrap_or_default();
            let factor = if Some(name) == player.as_deref() {1000} else if let Some(field) = boss_species.get(name) {
                if *field {self.combat.field_boss_resilience} else {self.combat.floor_boss_resilience}
            } else if source.node.prop("mirrors-monster").is_some() {self.combat.ordinary_resilience} else {1000};
            if factor != 1000 && resilience_gauges.is_empty() {return Err(source.error("resilience calibration requires core poise or shock gauges"));}
            let body = if Some(name) == player.as_deref() {1000} else if let Some(field) = boss_species.get(name) {
                if *field {self.combat.field_boss_body_resilience} else {self.combat.floor_boss_body_resilience}
            } else if source.node.prop("mirrors-monster").is_some() {self.combat.ordinary_body_resilience} else {1000};
            for gauge in &resilience_gauges { scale_species_gauge(&mut source.node, gauge, factor)?; }
            if body != 1000 {
                if source.node.prop("bulk").is_none() {source.node.push_prop("bulk", Value::Integer(1000));}
                property(&mut source.node, "bulk", body, 1, I32, Rounding::Floor)?;
                if let Some(gauge) = &blood_gauge {scale_species_gauge(&mut source.node, gauge, body)?;}
            }
        }
        for source in nodes {
            let location = format!("{}:{}", source.path, source.line);
            self.battle_node(&mut source.node, classes, &boss_species, player.as_deref(), vitality.as_deref(),stress.as_deref()).and_then(|_|self.battle_policy.apply(&mut source.node)).map_err(|error| Error::new(format!("{location}: {error}")))?;
        }
        Ok(())
    }

    fn battle_node(&self, node: &mut Node, _classes: &BTreeMap<String, bool>, bosses: &BTreeMap<String, bool>, player: Option<&str>, vitality_gauge: Option<&str>,stress_gauge:Option<&str>) -> Result<()> {
        use Rounding::{Duration, Floor};
        match node.name() {
            "species" => {
                let name = node.arg(0).and_then(Value::as_string).ok_or_else(|| Error::new("species calibration requires a name"))?;
                let (vitality, attributes) = if Some(name) == player {(self.combat.player_vitality, self.combat.player_attributes)} else if let Some(field) = bosses.get(name) {
                    if *field {(self.combat.field_boss_vitality, self.combat.field_boss_attributes)} else {(self.combat.floor_boss_vitality, self.combat.floor_boss_attributes)}
                } else if node.prop("mirrors-monster").is_some() {(self.combat.ordinary_vitality, self.combat.ordinary_attributes)} else {(1000, 1000)};
                for attribute in node.ensure_children().iter_mut().filter(|child| child.name() == "attribute") {
                    argument(attribute, 1, attributes, i32::MIN as i64, I32, Floor)?;
                }
                if vitality != 1000 {
                    let gauge = vitality_gauge.ok_or_else(|| Error::new("combat vitality calibration requires the core vitality gauge"))?;
                    let scales = node.ensure_children();
                    if let Some(scale) = scales.iter_mut().find(|child| child.name() == "scale" && child.arg(0).and_then(Value::as_string) == Some(gauge)) {
                        argument(scale, 1, vitality, 1, I32, Floor)?;
                    } else {
                        let mut scale = Node::new("scale");
                        scale.push(gauge.to_owned());
                        scale.push(Value::Integer(scaled(1000, vitality, 1, I32, Floor)?));
                        scales.push(scale);
                    }
                }
            }
            "equipment" => {
                if self.combat.durability != 1000 && node.prop("integrity").is_none() {node.push_prop("integrity", Value::Integer(100));}
                property(node, "integrity", self.combat.durability, 1, I32, Floor)?;
                for kind in node.ensure_children() {
                    match kind.name() {
                        "weapon" => property(kind, "power", self.combat.weapons, 0, I32, Floor)?,
                        "armor" => {
                            for protection in kind.ensure_children().iter_mut().filter(|child| child.name() == "protection") {
                                argument(protection, 1, self.combat.armor, 0, I32, Floor)?;
                            }
                        }
                        _ => {}
                    }
                }
            }
            "ability" => self.battle_effects(node,vitality_gauge,stress_gauge,1000)?,
            "status" => {
                if node.arg(0).and_then(Value::as_string)==Some("stabilized") {
                    if let Some(duration)=node.ensure_children().iter_mut().find(|child|child.name()=="duration") {
                        let value=duration.arg_mut(0).ok_or_else(||Error::new("stabilized duration requires an integer"))?;
                        *value=Value::Integer(i64::from(a2_base::calibration::STABILIZATION_TICKS));
                    } else {
                        let mut duration=Node::new("duration");duration.push(Value::Integer(i64::from(a2_base::calibration::STABILIZATION_TICKS)));node.ensure_children().push(duration);
                    }
                }
                children(node,&["duration"],self.conditions.duration,U32,Duration)?;
                scale_modifiers(node,self.conditions.strength,I32)?;
                self.battle_effects(node,vitality_gauge,stress_gauge,self.conditions.strength)?;
            }
            "wound" => children(node, &["heal-days"], self.recovery.wound_duration, U16, Duration)?,
            "bridge" => {
                children(node, &["use-gain"], self.progression.combat_learning, I32, Floor)?;
                children(node, &["stress-fade"], self.stress.relief, I32, Floor)?;
                for child in node.ensure_children() {
                    match child.name() {
                        "attribute" => {
                            for key in ["base", "per-level"] { property(child, key, self.combat.player_attributes, 0, I32, Floor)?; }
                        }
                        "convalesce" => {
                            property(child, "mending", self.recovery.health_recovery, 0, I32, Floor)?;
                            property(child, "stress", self.stress.relief, 0, I32, Floor)?;
                        }
                        _ => {}
                    }
                }
            }
            "rules" => {
                children(node,&["guild-scouts-watch"],self.guilds.effects,I32,Floor)?;
                children(node,&["guild-rescue-upkeeps"],self.guilds.effects,U16,Floor)?;
                for discipline in node.ensure_children().iter_mut().filter(|child|matches!(child.name(),"guild-discipline-strain-share"|"guild-cover-share")) {
                    if self.guilds.effects!=1000 {
                        let Some(Value::Integer(value))=discipline.arg_mut(0) else {return Err(Error::new("guild discipline calibration requires an integer"));};
                        *value=1000+scaled(*value-1000,self.guilds.effects,-1000,I32-1000,Floor)?;
                    }
                }
                children(node, &["nerve-pressed-strain", "nerve-routed-strain", "nerve-terrible-strain", "nerve-dreadful-strain", "tempo-surprise-stress", "guild-abandon-strain", "stress-hurt", "stress-ally-fell"], self.stress.gains, I32, Floor)?;
                children(node, &["nerve-deed-ease", "nerve-held-ease"], self.stress.relief, I32, Floor)?;
                children(node, &["signature-gain", "signature-read", "pattern-read"], self.knowledge.discovery, I32, Floor)?;

            }
            _ => {}
        }
        Ok(())
    }
}


impl Calibrator<'_> {
    fn creature_modifiers(&self, nodes: &mut [SourceNode], bosses: &BTreeMap<String, bool>, player: Option<&str>) -> Result<()> {
        let bound = |name: &str| nodes.iter().find(|source| source.category() == "core").and_then(|source| source.node.children()).and_then(|children| children.iter().find(|child| child.name() == name)).and_then(|child| child.arg(0)).and_then(Value::as_string).map(str::to_owned);
        let accuracy_stat = bound("accuracy");
        for species in nodes.iter_mut().filter(|source| source.category() == "species") {
            let name = species.name()?;
            let (damage, accuracy) = if Some(name) == player {(1000, 0)} else if let Some(field) = bosses.get(name) {
                if *field {(self.combat.field_boss_damage, self.accuracy.field_boss)} else {(self.combat.floor_boss_damage, self.accuracy.floor_boss)}
            } else if species.node.prop("mirrors-monster").is_some() {(self.combat.ordinary_damage, self.accuracy.ordinary)} else {(1000, 0)};
            if damage != 1000 {
                if species.node.prop("damage-scale").is_none() {species.node.push_prop("damage-scale", Value::Integer(1000));}
                property(&mut species.node,"damage-scale",damage,0,I32,Rounding::Floor)?;
            }
            if accuracy != 0 {
                let stat = accuracy_stat.as_ref().ok_or_else(|| species.error("accuracy calibration requires the core accuracy stat"))?;
                species.node.ensure_children().push(intrinsic_modifier(stat,"flat",accuracy));
            }
        }
        Ok(())
    }

    fn battle_effects(&self, node: &mut Node, vitality: Option<&str>,stress:Option<&str>,strength:u32) -> Result<()> {
        for child in node.ensure_children() {
            if child.name() == "effect" {
                if matches!(child.arg(0).and_then(Value::as_string),Some("apply-status"|"protect"|"cover")) {property(child,"ticks",self.conditions.duration,0,U32,Rounding::Duration)?;}
                let kind = child.arg(0).and_then(Value::as_string);
                if strength!=1000 {
                    match kind {
                        Some("damage")=>{
                            if child.prop("scale").is_none() {child.push_prop("scale",Value::Integer(1000));}
                            property(child,"scale",strength,0,I32,Rounding::Floor)?;
                        }
                        Some("heal"|"restore"|"drain")=>{
                            if child.prop("quantity").is_some() {return Err(Error::new("condition strength calibration requires a numeric amount or share"));}
                            for key in ["amount","share"] {property(child,key,strength,0,I32,Rounding::Floor)?;}
                        }
                        Some("strain"|"ease")=>property(child,"amount",strength,0,I32,Rounding::Floor)?,
                        Some("rouse")=>property(child,"vitality",strength,0,I32,Rounding::Floor)?,
                        _=>{}
                    }
                }
                let kind = child.arg(0).and_then(Value::as_string);
                let gauge = child.prop("gauge").and_then(Value::as_string).map(str::to_owned);
                match kind {
                    Some("strain") => property(child, "amount", self.stress.gains, 0, I32, Rounding::Floor)?,
                    Some("ease") => property(child, "amount", self.stress.relief, 0, I32, Rounding::Floor)?,
                    _ => {}
                }
                if gauge.as_deref()==stress&&gauge.is_some() {
                    let factor=match child.arg(0).and_then(Value::as_string) {Some("drain")=>self.stress.relief,Some("restore"|"heal")=>self.stress.gains,_=>1000};
                    if factor!=1000&&child.prop("quantity").is_some() {return Err(Error::new("stress calibration requires a numeric amount or share"));}
                    for key in ["amount","share"] {property(child,key,factor,0,I32,Rounding::Floor)?;}
                }
                if child.arg(0).and_then(Value::as_string)==Some("rouse") {property(child,"vitality",self.recovery.remedy_healing,0,I32,Rounding::Floor)?;}
                let kind = child.arg(0).and_then(Value::as_string);
                if (kind == Some("heal") && gauge.is_none()) || (matches!(kind, Some("heal" | "restore")) && gauge.as_deref() == vitality) {
                    for key in ["amount", "share"] { property(child, key, self.recovery.remedy_healing, 0, I32, Rounding::Floor)?; }
                    if self.recovery.remedy_healing != 1000 && child.prop("quantity").is_some() { return Err(Error::new("remedy healing calibration requires a numeric amount or share")); }
                }
            }
            if child.children().is_some() {self.battle_effects(child,vitality,stress,strength)?;}
        }
        Ok(())
    }
}

fn intrinsic_modifier(stat: &str, kind: &str, amount: i32) -> Node {
    let mut modifier = Node::new("modifier");
    modifier.push_prop("stat", Value::String(stat.to_owned()));
    modifier.push_prop("kind", Value::String(kind.to_owned()));
    modifier.push_prop("amount", Value::Integer(i64::from(amount)));
    modifier
}

fn scale_species_gauge(node: &mut Node, gauge: &str, factor: u32) -> Result<()> {
    if factor == 1000 {return Ok(());}
    let scales = node.ensure_children();
    if let Some(scale) = scales.iter_mut().find(|child| child.name() == "scale" && child.arg(0).and_then(Value::as_string) == Some(gauge)) {
        argument(scale, 1, factor, 1, I32, Rounding::Floor)?;
    } else {
        let mut scale = Node::new("scale");
        scale.push(gauge.to_owned());
        scale.push(Value::Integer(scaled(1000, factor, 1, I32, Rounding::Floor)?));
        scales.push(scale);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn nodes(text: &str) -> Vec<SourceNode> { crate::kdl::parse(text).unwrap().into_iter().map(|node| SourceNode {line:node.line(), node, path:"calibration-fixture".into()}).collect() }

    #[test]
    fn neutral_calibration_preserves_authored_numbers() {
        let mut world = nodes(r#"edge "route" { minutes 3; }
boss "chief" { phase 1 hp=7; }
"#);
        let original = world.iter().map(|source| source.node.clone()).collect::<Vec<_>>();
        Calibrator::new(&CALIBRATION).world(&mut world).unwrap();
        assert_eq!(world.iter().map(|source| source.node.clone()).collect::<Vec<_>>(), original);
    }

    #[test]
    fn duration_rounding_preserves_positive_time_and_instant_routes() {
        let mut world = nodes(r#"edge "route" { minutes 3; }
edge "instant" { minutes 0; }
"#);
        let mut calibration = CALIBRATION;
        calibration.pacing.travel = 500;
        Calibrator::new(&calibration).world(&mut world).unwrap();
        assert_eq!(world[0].node.children().unwrap()[0].arg(0).and_then(Value::as_integer), Some(2));
        assert_eq!(world[1].node.children().unwrap()[0].arg(0).and_then(Value::as_integer), Some(0));
        calibration.pacing.travel = 0;
        assert!(Calibrator::new(&calibration).world(&mut world).unwrap_err().to_string().contains("positive duration"));
    }

    #[test]
    fn bounds_overflow_and_signed_floor_rounding_are_explicit() {
        assert!(scaled(1000, 1500, 0, 1000, Rounding::Floor).is_err());
        assert!(scaled(i64::MAX, u32::MAX, 0, i64::MAX, Rounding::Floor).is_err());
        assert_eq!(scaled(-3, 500, -1000, 1000, Rounding::Floor).unwrap(), -2);
        assert_eq!(scaled(0, 1500, 0, 1000, Rounding::Floor).unwrap(), 0);
    }

    #[test]
    fn modifier_strength_respects_each_pack_numeric_width() {
        let mut profile = CALIBRATION;
        profile.conditions.strength = 2000;
        let mut battle = nodes("status \"strength\" { modifier stat=\"power\" kind=\"flat\" amount=20000; }\n");
        Calibrator::new(&profile).battle(&mut battle,&BTreeMap::new()).unwrap();
        assert_eq!(battle[0].node.children().unwrap()[0].prop("amount").unwrap().as_integer(),Some(40000));
        let mut world = nodes("condition \"strength\" { modifier stat=\"fatigue-rate\" kind=\"flat\" amount=20000; }\n");
        assert!(Calibrator::new(&profile).world(&mut world).unwrap_err().to_string().contains("outside"));
    }

    #[test]
    fn boss_kind_comes_from_labyrinth_and_world_field_declarations() {
        let world = nodes(r#"boss "floor" {}
boss "field" {}
labyrinth "climb" { level "entry" barred-by="field"; }
"#);
        let classes = boss_classes(&world).unwrap();
        let mut battle = nodes(r#"boss mirrors-boss="floor" species="lord"
boss mirrors-boss="field" species="guard"
core { vitality "hp"; }
species "lord" tags="boss fieldboss" { scale "hp" 1000; }
species "guard" { scale "hp" 2000; }
"#);
        let mut calibration = CALIBRATION;
        calibration.combat.floor_boss_vitality = 2000;
        Calibrator::new(&calibration).battle(&mut battle, &classes).unwrap();
        assert_eq!(battle[3].node.children().unwrap()[0].arg(1).and_then(Value::as_integer), Some(2000));
        assert_eq!(battle[4].node.children().unwrap()[0].arg(1).and_then(Value::as_integer), Some(2000));
        assert!(Calibrator::new(&calibration).battle(&mut battle, &BTreeMap::new()).unwrap_err().to_string().contains("classification"));
    }

    #[test]
    fn identity_changes_with_controls_and_overrides() {
        let mut calibration = CALIBRATION;
        calibration.economy.prices = 900;
        assert_ne!(Calibrator::new(&calibration).fingerprint(), Calibrator::new(&CALIBRATION).fingerprint());
        calibration = CALIBRATION;
        calibration.tuning.raid_grace_minutes = Some(90);
        assert_ne!(Calibrator::new(&calibration).fingerprint(), Calibrator::new(&CALIBRATION).fingerprint());
    }
    fn root() -> std::path::PathBuf { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

    struct Fixture { directory: std::path::PathBuf }
    impl Fixture {
        fn new(name: &str) -> Self {
            fn copy(source: &std::path::Path, destination: &std::path::Path) {
                std::fs::create_dir_all(destination).unwrap();
                for entry in std::fs::read_dir(source).unwrap() {
                    let path = entry.unwrap().path();
                    let target = destination.join(path.file_name().unwrap());
                    if path.is_dir() { copy(&path, &target); }
                    else if path.extension().is_some_and(|extension| extension == "kdl") { std::fs::copy(path, target).unwrap(); }
                }
            }
            let directory = std::env::temp_dir().join(format!("a2-calibration-{name}-{}", std::process::id()));
            if directory.exists() { std::fs::remove_dir_all(&directory).unwrap(); }
            copy(&root().join("content"), &directory);
            Self { directory }
        }
        fn world(&self, profile: &Calibration) -> a2_content::Content { crate::compile_with_calibration(&self.directory, &[], profile).unwrap() }
        fn battle(&self, profile: &Calibration) -> a2_battle::BattlePack { crate::battle::compile_layers_unlocked_with_calibration(&[&self.directory], profile).unwrap().0 }
    }
    impl Drop for Fixture { fn drop(&mut self) { std::fs::remove_dir_all(&self.directory).unwrap(); } }

    #[test]
    fn encounter_frequency_rejects_extreme_profiles_before_pack_is_created() {
        let fixture=Fixture::new("encounter-frequency-overflow");
        let mut profile=CALIBRATION;
        profile.supplies.encounter_frequency=u32::MAX;
        let error=crate::compile_with_calibration(&fixture.directory,&[],&profile)
            .err().expect("effective encounter rates must stay within their schema bounds");
        assert!(error.to_string().contains("encounter frequency"));
    }

    #[test]
    fn encounter_frequency_checks_exact_effective_rate_boundaries() {
        for (category,name,rate,frequency,accepted) in [
            ("edge","encounter-rate",2,500_000,true),
            ("edge","encounter-rate",2,500_001,false),
            ("edge","encounter-rate",1000,1000,true),
            ("edge","encounter-rate",1000,1001,false),
            ("edge","encounter-rate",0,u32::MAX,true),
            ("location","encounters-per-hour",1,65_535_000,true),
            ("location","encounters-per-hour",1,65_535_001,false),
            ("location","encounters-per-hour",65535,1000,true),
            ("location","encounters-per-hour",65535,1001,false),
            ("location","encounters-per-hour",0,u32::MAX,true),
        ] {
            let mut world=nodes(&format!("{category} \"place\" {{ {name} {rate}; }}\n"));
            let authored=world[0].node.clone();
            let mut profile=Calibration::default();
            profile.supplies.encounter_frequency=frequency;
            let result=Calibrator::new(&profile).world(&mut world);
            assert_eq!(result.is_ok(),accepted,"{category}: {rate} * {frequency}/1000");
            if accepted {assert_eq!(world[0].node,authored);}
        }
    }

    #[test]
    fn half_encounter_frequency_changes_only_frequency_and_ordinary_drop_quantity() {
        let fixture=Fixture::new("half-encounters");
        let mut profile=CALIBRATION;
        profile.supplies.encounter_frequency=1000;
        profile.supplies.drop_quantity=1000;
        let baseline=fixture.world(&profile);
        let baseline_battle=fixture.battle(&profile);
        profile.supplies.encounter_frequency=500;
        profile.supplies.drop_quantity=2000;
        let content=fixture.world(&profile);
        let battle=fixture.battle(&profile);
        assert_eq!(content.encounter_frequency,500);
        assert!(content.locations.iter().any(|location|location.encounters_per_hour==1),"the compiled pack retains low authored encounter rates");
        assert_eq!(content.locations,baseline.locations);
        assert_eq!(content.edges,baseline.edges);
        assert_eq!(content.encounter_tables,baseline.encounter_tables);
        assert_eq!(content.bosses,baseline.bosses);
        assert_eq!(content.keys,baseline.keys);
        assert_eq!(content.tuning,baseline.tuning);
        assert_eq!(content.medicine,baseline.medicine);
        assert_eq!(content.waters,baseline.waters);
        assert_eq!(content.vendors,baseline.vendors);
        let mut expected_battle=baseline_battle;
        expected_battle.sources=battle.sources.clone();
        assert_eq!(battle,expected_battle);
        let mut expected=baseline.clone();
        expected.meta.sources=content.meta.sources.clone();
        expected.encounter_frequency=500;
        let mut drops=0;
        let mut high_chance=false;
        for monster in &mut expected.monsters {
            for drop in &mut monster.drops {
                drop.quantity=drop.quantity.checked_mul(2).expect("doubled ordinary drops fit");
                drops+=1;
                high_chance|=drop.chance.get()>500;
            }
        }
        assert!(drops>0&&high_chance,"ordinary drops include chances that doubling would cap");
        assert_eq!(content,expected);
        assert_ne!(content.fingerprint(),baseline.fingerprint());
        let archived=a2_content::Content::from_bytes(&content.to_bytes()).unwrap();
        assert_eq!(archived,content);
    }

    #[test]
    fn guild_cohesion_controls_are_validated_and_persisted_with_the_world() {
        let fixture=Fixture::new("guild-cohesion");
        let mut profile=CALIBRATION;
        profile.agent_scoring.guild_cohesion.prestige_scale=80_000_000;
        profile.agent_scoring.guild_cohesion.leader_fame_weight=900;
        profile.agent_scoring.guild_cohesion.contribution_share=300;
        let pack=fixture.world(&profile);
        assert_eq!(pack.agent_scoring.guild_cohesion,profile.agent_scoring.guild_cohesion);
        let bytes=pack.to_bytes();
        let restored=a2_content::Content::from_bytes(&bytes).unwrap();
        assert_eq!(restored.agent_scoring.guild_cohesion,profile.agent_scoring.guild_cohesion);
        assert_eq!(restored.fingerprint(),pack.fingerprint());

        macro_rules! invalid {($field:ident,$value:expr)=>{
            let mut bad=profile;
            bad.agent_scoring.guild_cohesion.$field=$value;
            assert!(Calibrator::new(&bad).validate().is_err(),stringify!($field));
        };}
        invalid!(prestige_scale,0);
        invalid!(leader_fame_scale,0);
        invalid!(maximum,0);
        invalid!(maximum,32768);
        invalid!(leader_resolve_multiplier,u16::MAX);
        invalid!(contribution_share,1001);
        invalid!(loyalty_weight,-1);
        invalid!(sociability_weight,-1);
        invalid!(pride_weight,-1);
        invalid!(leadership_weight,-1);
        invalid!(leader_fame_weight,-1);
        invalid!(standing_weight,-1);
        invalid!(prestige_ambition_weight,-1);
    }

    #[test]
    fn guild_cohesion_leadership_pressure_checks_the_negative_floor_boundary() {
        let mut profile=CALIBRATION;
        profile.agent_scoring.guild_cohesion.maximum=21844;
        profile.agent_scoring.guild_cohesion.leader_resolve_multiplier=1500;
        assert!(Calibrator::new(&profile).validate().is_ok());
        profile.agent_scoring.guild_cohesion.maximum=21845;
        let error=Calibrator::new(&profile).validate().unwrap_err();
        assert!(error.to_string().contains("guild leadership pressure"));
    }

    #[test]
    fn neutral_profile_preserves_all_compiled_world_values() {
        let fixture = Fixture::new("neutral");
        let mut authored = Vec::new();
        let mut placed = Vec::new();
        for file in source::read_facet(&fixture.directory, Facet::World).unwrap() {
            if let Some(floor) = source::floor_of(&file.path).unwrap() {
                for node in file.nodes.iter().filter(|node| crate::FLOOR_CATEGORIES.contains(&node.category())) { placed.push((floor, node.clone())); }
            }
            crate::absorb(file.nodes, false, &mut authored).unwrap();
        }
        crate::expand_names(&mut authored).unwrap();
        let ids = source::assign_dense_ids(&authored, crate::CATEGORIES).unwrap().0;
        let mut raw = crate::compile_tables(&fixture.directory, &authored, &placed, &ids, crate::IdPolicy::Dense).unwrap();
        let neutral = Calibration::default();
        // This policy comes from the selected profile, rather than an authored value.
        raw.encounter_frequency = neutral.supplies.encounter_frequency;
        let mut calibrated = fixture.world(&neutral);
        calibrated.meta.sources.clear();
        assert_eq!(calibrated, raw);
        let battle = fixture.battle(&neutral);
        let authored=source::read_facet(&fixture.directory,Facet::Battle).unwrap();
        for species in &battle.species {
            let definition=authored.iter().flat_map(|file|&file.nodes).find(|source|source.category()=="species"&&source.name().ok()==Some(species.name.as_str())).unwrap();
            assert_eq!(i64::from(species.damage_scale),definition.node.prop("damage-scale").and_then(Value::as_integer).unwrap_or(1000));
            assert_eq!(species.modifiers.len(),definition.node.children().unwrap_or(&[]).iter().filter(|child|child.name()=="modifier").count());
        }
    }

    #[test]
    fn effective_pacing_prices_rewards_and_weights_survive_archived_pack_loading() {
        let fixture = Fixture::new("world-values");
        let baseline = fixture.world(&CALIBRATION);
        let mut profile = CALIBRATION;
        profile.pacing.travel = 500;
        profile.pacing.dungeon_exploration = 500;
        profile.economy.prices = 500;
        profile.economy.rewards = 500;
        profile.agents.consideration_weights = 1500;
        profile.world_policy.medicine.forage_gain = Some(19);
        profile.tuning.raid_grace_minutes = Some(90);
        let content = fixture.world(&profile);
        for (raw, effective) in baseline.edges.iter().zip(&content.edges) {assert_eq!(i64::from(effective.minutes),ceil_div(i64::from(raw.minutes),2));}
        assert_eq!(content.tuning.dungeon_explore_minutes, baseline.tuning.dungeon_explore_minutes / 2);
        let explore = content.verbs.iter().find(|verb| verb.resolver == "explore").unwrap();
        assert_eq!((explore.min_minutes,explore.max_minutes),(content.tuning.dungeon_explore_minutes,content.tuning.explore_minutes));
        assert_eq!(content.tuning.raid_grace_minutes,90);
        assert_eq!(content.tuning.npc_upgrade_fee,u16::try_from(mul_div(i64::from(baseline.tuning.npc_upgrade_fee),500,1000)).unwrap());
        assert_eq!(i64::from(content.monsters[0].col_min),mul_div(i64::from(baseline.monsters[0].col_min),500,1000));
        assert_eq!(content.considerations[0].weight,u16::try_from(mul_div(i64::from(baseline.considerations[0].weight),1500,1000)).unwrap());
        assert_eq!(content.medicine.forage_gain,19);
        assert_ne!(content.fingerprint(),baseline.fingerprint());
        let archived = a2_content::Content::from_bytes(&content.to_bytes()).unwrap();
        assert_eq!(archived,content);
        assert_eq!(archived.tuning.npc_upgrade_fee,content.tuning.npc_upgrade_fee);
        assert_ne!(archived.tuning.npc_upgrade_fee,baseline.tuning.npc_upgrade_fee);
    }

    #[test]
    fn player_vitality_scales_world_health_and_actual_battle_capacity() {
        use a2_base::ids::{EpisodeId,MonsterId,PlayerId};
        let fixture = Fixture::new("player-vitality");
        let raw_world = fixture.world(&CALIBRATION);
        let raw_battle = fixture.battle(&CALIBRATION);
        let mut profile = CALIBRATION;
        profile.combat.player_vitality = 2000;
        let world = fixture.world(&profile);
        let battle = fixture.battle(&profile);
        crate::battle::check_bridge(&world,&battle).unwrap();
        let initial = a2_sim::World::new(&raw_world,&raw_battle,1);
        let effective = a2_sim::World::new(&world,&battle,1);
        assert_eq!(effective.players[0].body.hp_max,initial.players[0].body.hp_max*2);
        let first = initial.encounter_setup(&[PlayerId(0)],MonsterId(0),1,EpisodeId(0),0);
        let second = effective.encounter_setup(&[PlayerId(0)],MonsterId(0),1,EpisodeId(0),0);
        let raw = a2_battle::Battle::new(&raw_battle,&first,a2_battle::Recorder::Off);
        let scaled = a2_battle::Battle::new(&battle,&second,a2_battle::Recorder::Off);
        assert_eq!(scaled.state().actors[0].gauges[battle.core.vitality.index()].max,raw.state().actors[0].gauges[raw_battle.core.vitality.index()].max*2);
    }

    #[test]
    fn all_boss_categories_scale_intrinsically_even_when_weapons_are_shared() {
        let fixture = Fixture::new("boss-intrinsics");
        let baseline = fixture.battle(&CALIBRATION);
        let mut profile = CALIBRATION;
        profile.combat.floor_boss_damage = 2000;
        profile.combat.floor_boss_vitality = 2000;
        profile.combat.field_boss_damage = 1500;
        profile.combat.field_boss_resilience = 2000;
        profile.accuracy.floor_boss = 5;
        profile.boss_asks.floor_min_size = Some(4);
        let world = fixture.world(&profile);
        let battle = fixture.battle(&profile);
        crate::battle::check_bridge(&world,&battle).unwrap();
        for boss in &world.bosses {
            let mapping = battle.bridge.as_ref().unwrap().bosses.iter().find(|mapped| mapped.mirrors == boss.name).unwrap();
            let species = &battle.species[mapping.species.index()];
            assert_eq!(species.damage_scale,if boss.field {1500}else{2000},"{}",boss.name);
            if !boss.field {
                assert_eq!(boss.raid_min_size,4);
                assert!(species.modifiers.iter().any(|modifier| modifier.stat == battle.core.accuracy.unwrap() && modifier.amount == 5));
                assert_eq!(species.gauge_scale(battle.core.vitality),baseline.species[mapping.species.index()].gauge_scale(battle.core.vitality)*2);
            }
        }
        assert!(world.bosses.iter().any(|boss| boss.name.contains("Fuscus")));
        assert_eq!(battle.equipment,baseline.equipment,"intrinsic damage and accuracy cannot mutate shared equipment");
        assert_eq!(a2_battle::BattlePack::from_bytes(&battle.to_bytes()).unwrap(),battle);
    }

    #[test]
    fn source_overlays_precede_multipliers_and_exact_overrides() {
        let fixture = Fixture::new("overlay-order");
        let overlay = fixture.directory.join("overlay.patch");
        std::fs::write(&overlay,"patch tuning { npc-upgrade-fee 25; raid-grace-minutes 20; }\n").unwrap();
        let mut profile = CALIBRATION;
        profile.economy.prices = 500;
        profile.tuning.raid_grace_minutes = Some(90);
        let content = crate::compile_with_calibration(&fixture.directory,&[overlay],&profile).unwrap();
        assert_eq!(content.tuning.npc_upgrade_fee,12);
        assert_eq!(content.tuning.raid_grace_minutes,90);
    }

    #[test]
    fn layered_battle_compilation_applies_multipliers_once_and_checks_profile_identity() {
        let fixture = Fixture::new("layers");
        let mut profile = CALIBRATION;
        profile.combat.weapons = 2000;
        profile.battle_policy.rules.graze_damage = Some(300);
        let baseline = fixture.battle(&CALIBRATION);
        let base = fixture.battle(&profile);
        let layered = crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory,&root().join("tests/battle/content")],&profile).unwrap().0;
        for (index,equipment) in base.equipment.iter().enumerate() {
            assert_eq!(&layered.equipment[index],equipment);
            if let a2_battle::pack::EquipKind::Weapon(weapon) = &equipment.kind {
                let a2_battle::pack::EquipKind::Weapon(raw) = &baseline.equipment[index].kind else {panic!("kind changed");};
                assert_eq!(weapon.power,raw.power*2);
            }
        }
        assert_eq!(base.rules.graze_damage,300);
        let world = fixture.world(&profile);
        crate::battle::check_bridge(&world,&base).unwrap();
        assert!(crate::battle::check_bridge(&world,&baseline).unwrap_err().to_string().contains("different calibration"));
        assert_ne!(base.fingerprint(),baseline.fingerprint());
        let archived = a2_battle::BattlePack::from_bytes(&base.to_bytes()).unwrap();
        assert_eq!(archived,base);
    }

    #[test]
    fn nonneutral_configuration_cannot_repair_invalid_authored_content() {
        let fixture = Fixture::new("invalid-source");
        let path = fixture.directory.join("rules/world/tuning.kdl");
        let source = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path,source.replace("xp-growth 1150","xp-growth 1000")).unwrap();
        let mut profile = CALIBRATION;
        profile.tuning.xp_growth = Some(1150);
        assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("xp-growth must exceed"));
    }

    #[test]
    fn policy_curves_and_rank_tables_use_effective_validation_and_identity() {
        let fixture = Fixture::new("policy-tables");
        let mut profile = CALIBRATION;
        profile.curves.craft_training_ceiling_by_tier = Some(&[(0,100),(1,250),(2,500),(3,1000),(4,1000),(5,1000)]);
        profile.progression_tables.party_xp = Some([1000;6]);
        profile.progression_tables.skill_proficiency_ranks = Some([1,220,440,650,900]);
        let world = fixture.world(&profile);
        assert_eq!(world.tuning.party_xp,[1000;6]);
        assert_eq!(world.scales.iter().find(|scale|scale.name=="skill-proficiency").unwrap().rungs[1].at,220);
        profile.curves.craft_training_ceiling_by_tier = Some(&[(0,2000),(1,2000)]);
        assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("0..1000"));
    }

    #[test]
    fn invalid_scoring_shares_are_rejected_before_baking_either_pack() {
        let fixture = Fixture::new("invalid-profile");
        let mut profile = CALIBRATION;
        profile.agent_scoring.herb_refill_share = 1001;
        assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("herb_refill_share"));
        assert!(crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory],&profile).unwrap_err().to_string().contains("herb_refill_share"));
        profile = CALIBRATION;
        profile.world_physics.starting_tavern_talk = 5;
        assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("starting_tavern_talk"));
        assert!(crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory],&profile).unwrap_err().to_string().contains("starting_tavern_talk"));
        profile = CALIBRATION;
        profile.world_physics.withdrawal_hold_after_days = 0;
        assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("withdrawal_hold_after_days"));
        assert!(crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory],&profile).unwrap_err().to_string().contains("withdrawal_hold_after_days"));
        profile = CALIBRATION;
        profile.agent_scoring.evening_drink_servings = u16::try_from(a2_protocol::MAX_ACTS_PER_TURN).unwrap();
        assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("evening_drink_servings"));
        assert!(crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory],&profile).unwrap_err().to_string().contains("evening_drink_servings"));
    }

    fn first_boss_force(pack: &a2_battle::BattlePack) -> i32 {
        let scenarios=crate::battle::compile_scenarios(&root().join("tests/battle/scenarios"),pack).unwrap();
        let scenario=scenarios.get("boss-floor1-prepared").unwrap();
        let cell=scenario.cells().into_iter().next().unwrap();
        let mut instance=scenario.instantiate(pack,1,&cell);
        let boss_species=pack.bridge.as_ref().unwrap().bosses.iter().find(|mapped|mapped.mirrors=="Illfang the Kobold Lord").unwrap().species;
        let boss=instance.setup.combatants.iter().find(|actor|actor.species==boss_species).unwrap().id;
        let enraged=a2_battle::StatusId(u16::try_from(pack.statuses.iter().position(|status|status.name=="lord-enraged").unwrap()).unwrap());
        instance.setup.combatants.iter_mut().find(|actor|actor.id==boss).unwrap().start_statuses.push((enraged,1));
        // Contact is fixed so this measures the authored strike rather than travel tactics.
        for actor in &mut instance.setup.combatants {actor.placement.band=0;}
        instance.setup.limits.max_ticks=400;
        instance.setup.script.clear();
        let mut battle=a2_battle::Battle::new(pack,&instance.setup,a2_battle::Recorder::Full);
        let power=pack.core.power.unwrap();
        assert!(battle.state().actors.iter().find(|actor|actor.id==boss).unwrap().stats[power.index()]*2>pack.stats[power.index()].max,"the source power cap must distinguish a force multiplier from an intrinsic power bonus");
        let force = |log:&a2_battle::Log,trace:&a2_battle::Trace| log.events.iter().filter(|event|matches!(event.kind,a2_battle::EventKind::DamageApplied {by:Some(by),..} if by==boss)).find_map(|event|trace.for_event(event.id).find_map(|detail|match detail {a2_battle::Detail::Penetration {power,..}=>Some(*power),_=>None}));
        for _ in 0..5000 {
            let step=battle.advance();
            if let Some(power)=force(&battle.state().log,&battle.state().trace) {return power;}
            let request=match step {
                a2_battle::Step::Need(request)=>request,
                a2_battle::Step::Done(outcome)=>{
                    if let Some(power)=force(&outcome.log,outcome.trace.as_ref().unwrap()) {return power;}
                    let attacks=outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::AttackResolved {attacker,..} if attacker==boss));
                    let damage=outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::DamageApplied {by:Some(by),amount,..} if by==boss&&amount>0));
                    if attacks&&!damage {return 0;}
                    break;
                }
            };
            let legal=if request.actor==boss {
                request.view.legal.iter().find(|legal|pack.abilities[legal.ability.index()].intents.contains(&a2_battle::pack::IntentKind::Damage))
            } else {None}.or_else(||request.view.legal.iter().find(|legal|legal.ability==pack.core.wait)).or_else(||request.view.legal.iter().find(|legal|pack.abilities[legal.ability.index()].intents.contains(&a2_battle::pack::IntentKind::Idle))).or_else(||request.view.legal.first()).expect("every choice has a legal intent");
            let intent=a2_battle::ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:legal.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target])),aim:None,stance:None};
            battle.submit(request.actor,intent).unwrap();
        }
        panic!("the boss never delivered the controlled first blow");
    }

    #[test]
    fn status_duration_scales_defaults_and_explicit_applications() {
        let mut battle = nodes("status \"slow\" { duration 3; }\nability \"cast\" { effect \"apply-status\" \"slow\" ticks=5; effect \"protect\" status=\"slow\" ticks=7; effect \"cover\" ticks=9; }\n");
        let mut profile = CALIBRATION;
        profile.conditions.duration = 500;
        Calibrator::new(&profile).battle(&mut battle,&BTreeMap::new()).unwrap();
        assert_eq!(battle[0].node.children().unwrap()[0].arg(0).and_then(Value::as_integer),Some(2));
        let durations=battle[1].node.children().unwrap().iter().map(|node|node.prop("ticks").unwrap().as_integer().unwrap()).collect::<Vec<_>>();
        assert_eq!(durations,vec![3,4,5]);
    }

    #[test]
    fn stabilization_duration_is_packed_from_the_central_safety_window() {
        for (factor,expected) in [(1000,120),(500,60),(2000,240)] {
            let mut battle=nodes("status \"stabilized\"\n");let mut profile=CALIBRATION;profile.conditions.duration=factor;
            Calibrator::new(&profile).battle(&mut battle,&BTreeMap::new()).unwrap();
            let duration=battle[0].node.children().unwrap().iter().find(|child|child.name()=="duration").unwrap().arg(0).and_then(Value::as_integer);
            assert_eq!(duration,Some(expected));
        }
    }

    #[test]
    fn rouse_healing_uses_absolute_vitality_points() {
        let mut battle = nodes("core { vitality \"hp\"; }\nability \"rouse\" { effect \"rouse\" vitality=800; }\n");
        let mut profile = CALIBRATION;
        profile.recovery.remedy_healing = 2000;
        Calibrator::new(&profile).battle(&mut battle,&BTreeMap::new()).unwrap();
        assert_eq!(battle[1].node.children().unwrap()[0].prop("vitality").unwrap().as_integer(),Some(1600));
    }

    #[test]
    fn active_stress_calibration_rejects_unsupported_quantity_expressions() {
        let mut battle = nodes("core { vitality \"hp\"; stress \"stress\"; }\nability \"strain\" { effect \"restore\" gauge=\"stress\" quantity=\"const(8)\"; }\n");
        let mut profile = CALIBRATION;
        profile.stress.gains = 2000;
        assert!(Calibrator::new(&profile).battle(&mut battle,&BTreeMap::new()).unwrap_err().to_string().contains("numeric amount or share"));
    }

    #[test]
    fn condition_strength_reaches_ongoing_harm_and_compounds_with_healing() {
        use a2_battle::{expr::Quantity,pack::Effect};
        let fixture = Fixture::new("ongoing-strength");
        let mut profile = CALIBRATION;
        profile.conditions.strength = 2000;
        profile.recovery.remedy_healing = 2000;
        let battle = fixture.battle(&profile);
        let status=|name:&str|battle.statuses.iter().find(|status|status.name==name).unwrap();
        for name in ["poisoned","burning"] {
            let Effect::Damage(effect)=&status(name).periodic[0] else {panic!("the status must inflict harm");};
            assert_eq!(effect.scale,2000);
        }
        let Effect::Gauge {amount:Quantity::Const(amount),..}=&status("bleeding").periodic[0] else {panic!("bleeding must drain blood");};
        assert_eq!(*amount,-4);
        let Effect::Gauge {amount:Quantity::Const(amount),..}=&status("mending").periodic[0] else {panic!("mending must heal");};
        assert_eq!(*amount,20);
    }

    #[test]
    fn habit_trap_dressing_and_luck_families_preserve_authored_differences() {
        let fixture = Fixture::new("small-families");
        let baseline = fixture.world(&CALIBRATION);
        let mut profile = CALIBRATION;
        profile.habits=Habits {buildup:2000,fade:2000,thresholds:500,dry_days:500};
        profile.trap_kinds=TrapKinds {disarm_threshold:500,harm:2000,fatigue:500,reinforcements:2000};
        profile.dressings=Dressings {points:2000,uses:2000};
        profile.luck.draw_lean=500;
        let world = fixture.world(&profile);
        for (raw,effective) in baseline.habits.iter().zip(&world.habits) {
            assert_eq!(effective.gain_per_use,raw.gain_per_use*2);
            assert_eq!(effective.fade_per_day,raw.fade_per_day*2);
            assert_eq!(effective.tolerance_at,raw.tolerance_at/2);
            assert_eq!(effective.dependence_at,raw.dependence_at/2);
            assert_eq!(i64::from(effective.dry_days_to_clear),ceil_div(i64::from(raw.dry_days_to_clear),2));
        }
        for (raw,effective) in baseline.trap_kinds.iter().zip(&world.trap_kinds) {
            assert_eq!(effective.disarm,raw.disarm/2);
            assert_eq!(effective.harm,raw.harm*2);
            assert_eq!(effective.fatigue,raw.fatigue/2);
            assert_eq!(effective.brings,raw.brings*2);
        }
        for (raw,effective) in baseline.medicine.dressings.iter().zip(&world.medicine.dressings) {
            assert_eq!(effective.points,raw.points*2);
            assert_eq!(effective.uses,raw.uses*2);
        }
        for (raw,effective) in baseline.chance_rules.iter().zip(&world.chance_rules) {assert_eq!(effective.lean,raw.lean/2);}
        profile.luck.draw_lean=2000;
        assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("chance lean exceeds"));
    }

    #[test]
    fn normal_boss_force_scales_after_power_clamps_and_can_be_disabled() {
        let fixture=Fixture::new("first-force");
        let layer=root().join("tests/battle/content");
        let baseline=crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory,&layer],&CALIBRATION).unwrap().0;
        let initial=first_boss_force(&baseline);
        assert!(initial>0);
        let mut profile=CALIBRATION;
        profile.combat.floor_boss_damage=2000;
        let doubled=crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory,&layer],&profile).unwrap().0;
        assert_eq!(first_boss_force(&doubled),initial*2);
        profile.combat.floor_boss_damage=0;
        let disabled=crate::battle::compile_layers_unlocked_with_calibration(&[&fixture.directory,&layer],&profile).unwrap().0;
        assert_eq!(first_boss_force(&disabled),0);
    }

    #[test]
    fn work_and_guide_pacing_keep_the_shared_action_contract_valid() {
        let fixture=Fixture::new("fixed-actions");
        let mut profile=CALIBRATION;
        profile.pacing.work=500;
        profile.pacing.guides=500;
        let content=fixture.world(&profile);
        for (resolver,minutes) in [("repair",content.tuning.repair_minutes),("write-guide",content.tuning.write_guide_minutes),("copy-guide",content.tuning.copy_guide_minutes)] {
            let verb=content.verbs.iter().find(|verb|verb.resolver==resolver).unwrap();
            assert_eq!((verb.min_minutes,verb.max_minutes),(minutes,minutes));
        }
    }

    #[test]
    fn foraging_and_guild_effects_reach_their_distinct_consumers() {
        let fixture=Fixture::new("families");
        let original=fixture.world(&CALIBRATION);
        let base_battle=fixture.battle(&CALIBRATION);
        let mut profile=CALIBRATION;
        profile.progression.foraging_learning=2000;
        profile.guilds.effects=2000;
        let content=fixture.world(&profile);
        let battle=fixture.battle(&profile);
        assert_eq!(content.medicine.forage_gain,original.medicine.forage_gain*2);
        assert_eq!(content.apothecary.aid_gain,original.apothecary.aid_gain);
        assert_eq!(battle.rules.guild_scouts_watch,base_battle.rules.guild_scouts_watch*2);
        let shield=|pack:&a2_battle::BattlePack|pack.statuses.iter().find(|status|status.name=="guild-shield-wall").unwrap().modifiers[0].amount;
        assert_eq!(shield(&battle),shield(&base_battle)*2);
        crate::battle::check_bridge(&content,&battle).unwrap();
    }

    #[test]
    fn guild_effect_strength_scales_the_bonus_above_the_neutral_rate() {
        let fixture = Fixture::new("guild-strength");
        let baseline = fixture.battle(&CALIBRATION);
        for factor in [0,500,2000] {
            let mut profile = CALIBRATION;
            profile.guilds.effects = factor;
            let battle = fixture.battle(&profile);
            for (raw,effective) in [(baseline.rules.guild_cover_share,battle.rules.guild_cover_share),(baseline.rules.guild_discipline_strain_share,battle.rules.guild_discipline_strain_share)] {
                assert_eq!(i64::from(effective),1000+mul_div(i64::from(raw-1000),i64::from(factor),1000));
            }
            // Unit station bonuses cannot be represented below one in the world schema.
            if factor<1000 {
                assert!(crate::compile_with_calibration(&fixture.directory,&[],&profile).unwrap_err().to_string().contains("guild effects and standard cooldowns are positive"));
            } else {
                crate::battle::check_bridge(&fixture.world(&profile),&battle).unwrap();
            }
        }
    }

    #[test]
    fn paired_exported_battle_uses_the_effective_world_boss_kind() {
        let fixture = Fixture::new("paired-facet");
        let mut profile = CALIBRATION;
        profile.combat.floor_boss_damage = 2000;
        profile.combat.field_boss_damage = 1500;
        let raw_battle = fixture.battle(&profile);
        let overlay = fixture.directory.join("boss-kind.patch");
        std::fs::write(&overlay,"patch boss \"Illfang the Kobold Lord\" { field #true; }\n").unwrap();
        let world = crate::compile_with_calibration(&fixture.directory,&[overlay],&profile).unwrap();
        assert!(world.bosses.iter().find(|boss|boss.name=="Illfang the Kobold Lord").unwrap().field);
        assert!(crate::battle::check_bridge(&world,&raw_battle).is_err());
        let exported = fixture.directory.join("battle-only");
        crate::export_facet(&fixture.directory,"battle",&exported).unwrap();
        let paired = crate::battle::compile_layers_unlocked_for_world_with_calibration(&[&exported],&world,&profile).unwrap().0;
        let mapped = paired.bridge.as_ref().unwrap().bosses.iter().find(|mapped|mapped.mirrors=="Illfang the Kobold Lord").unwrap();
        assert_eq!(paired.species[mapped.species.index()].damage_scale,1500);
        crate::battle::check_bridge(&world,&paired).unwrap();
        assert!(crate::battle::compile_layers_unlocked_for_world_with_calibration(&[&exported],&world,&CALIBRATION).unwrap_err().to_string().contains("does not match"));
        let neutral = crate::battle::compile_layers_unlocked_with_calibration(&[&exported],&CALIBRATION).unwrap().0;
        assert!(neutral.species.iter().all(|species|species.damage_scale==1000));
    }

}

trait ApplyWorldPolicy { fn apply(&self, node: &mut Node) -> Result<()>; }
macro_rules! world_policy {
    ($name:ident $(<$lt:lifetime>)? { $($field:ident: $ty:ty => $setter:ident($($selector:expr),*)),* $(,)? }) => {
        impl ApplyWorldPolicy for $name $(<$lt>)? {
            fn apply(&self, node: &mut Node) -> Result<()> {
                $(if let Some(value)=self.$field { $setter(node,$($selector,)*value)?; })*
                Ok(())
            }
        }
    };
}
fn policy_child<'a>(node: &'a mut Node, name: &str) -> Result<&'a mut Node> {
    let category = node.name().to_owned();
    let count = node.children().unwrap_or_default().iter().filter(|row| row.name() == name).count();
    if count != 1 { return Err(Error::new(format!("policy {category}.{name} requires exactly one existing child"))); }
    Ok(node.ensure_children().iter_mut().find(|row| row.name() == name).expect("counted child exists"))
}
fn policy_set_arg<T: Into<i64>>(node: &mut Node, index: usize, value: T) -> Result<()> {
    let name = node.name().to_owned();
    let Some(Value::Integer(number)) = node.arg_mut(index) else {
        return Err(Error::new(format!("policy {name} requires existing integer argument {index}")));
    };
    *number = value.into();
    Ok(())
}
fn policy_set_prop<T: Into<i64>>(node: &mut Node, name: &str, value: T) -> Result<()> {
    let category = node.name().to_owned();
    let Some(Value::Integer(number)) = node.prop_mut(name) else {
        return Err(Error::new(format!("policy {category} requires existing integer property {name}")));
    };
    *number = value.into();
    Ok(())
}
fn policy_child_value<T: Into<i64>>(node: &mut Node, name: &str, index: usize, value: T) -> Result<()> {
    policy_set_arg(policy_child(node, name)?, index, value)
}
fn policy_property_value<T: Into<i64>>(node: &mut Node, name: &str, property: &str, value: T) -> Result<()> {
    policy_set_prop(policy_child(node, name)?, property, value)
}
fn policy_values<T: Into<i64> + Copy, const N: usize>(node: &mut Node, name: &str, values: [T; N]) -> Result<()> {
    let row = policy_child(node, name)?;
    if row.entries().len() != N { return Err(Error::new(format!("policy {name} requires exactly {N} authored numeric arguments"))); }
    for (index, value) in values.into_iter().enumerate() { policy_set_arg(row, index, value)?; }
    Ok(())
}
fn policy_rows<'a>(node: &'a mut Node, name: &str, count: usize) -> Result<Vec<&'a mut Node>> {
    let rows: Vec<_> = node.ensure_children().iter_mut().filter(|row| row.name() == name).collect();
    if rows.len() != count || count == 0 { return Err(Error::new(format!("policy {name} requires {count} authored rows, found {}", rows.len()))); }
    Ok(rows)
}
fn policy_row_values<T: Into<i64> + Copy>(node: &mut Node, name: &str, index: usize, values: & [T]) -> Result<()> {
    for (row, value) in policy_rows(node, name, values.len())?.into_iter().zip(values) { policy_set_arg(row, index, *value)?; }
    Ok(())
}
fn policy_row_properties<T: Into<i64> + Copy>(node: &mut Node, name: &str, property: &str, values: & [T]) -> Result<()> {
    for (row, value) in policy_rows(node, name, values.len())?.into_iter().zip(values) { policy_set_prop(row, property, *value)?; }
    Ok(())
}
fn policy_row_children<T: Into<i64> + Copy>(node: &mut Node, name: &str, child: &str, values: & [T]) -> Result<()> {
    for (row, value) in policy_rows(node, name, values.len())?.into_iter().zip(values) { policy_child_value(row, child, 0, *value)?; }
    Ok(())
}

world_policy!(FarePolicy {
    arrive_grade: u8 => policy_child_value("arrive-grade", 0),
    ration_fed: u16 => policy_child_value("ration-fed", 0),
    ration_grade: u8 => policy_child_value("ration-grade", 0),
    ration_savour: u16 => policy_child_value("ration-savour", 0),
    plain_difficulty: u16 => policy_child_value("plain-difficulty", 0),
    raw_risk: u16 => policy_child_value("raw-risk", 0),
    game_chance: u16 => policy_child_value("game-chance", 0),
    last_meals: u8 => policy_child_value("last-meals", 0),
    repeat_savour: u16 => policy_child_value("repeat-savour", 0),
    shop_grade: u8 => policy_child_value("shop-grade", 0),
    house_grade: u8 => policy_child_value("house-grade", 0),
    comfort_grade: u8 => policy_child_value("comfort-grade", 0),
    fine_grade: u8 => policy_child_value("fine-grade", 0),
    favourite_multiple: u16 => policy_child_value("favourite-multiple", 0),
    favourite_odds: u16 => policy_child_value("favourite-odds", 0),
    drinking_age: u8 => policy_child_value("drinking-age", 0),
    tolerance: u16 => policy_child_value("tolerance", 0),
    tipsy_share: u16 => policy_child_value("tipsy-share", 0),
    habit_tolerance: u16 => policy_child_value("habit-tolerance", 0),
    slip_chance: u16 => policy_child_value("slip-chance", 0),
    loose_proposals: u16 => policy_child_value("loose-proposals", 0),
    eat_score: u16 => policy_child_value("eat-score", 0),
    drink_score: u16 => policy_child_value("drink-score", 0),
    cup_score: u16 => policy_child_value("cup-score", 0),
    fed_margin: u16 => policy_child_value("fed-margin", 0),
    departure_margin: u16 => policy_child_value("departure-margin", 0),
    meal_budget: u16 => policy_child_value("meal-budget", 0),
    cup_budget: u16 => policy_child_value("cup-budget", 0),
    drink_budget: u16 => policy_child_value("drink-budget", 0),
    reserve_meals: u8 => policy_child_value("reserve-meals", 0),
    cup_from: u16 => policy_child_value("cup-from", 0),
    cup_until: u16 => policy_child_value("cup-until", 0),
    cup_habit: u16 => policy_child_value("cup-habit", 0),
    cup_ambition: u16 => policy_child_value("cup-ambition", 0),
    evening_from: u16 => policy_child_value("evening-from", 0),
    drink_sociability: u16 => policy_child_value("drink-sociability", 0),
    drink_stress: u16 => policy_child_value("drink-stress", 0),
});

world_policy!(HouseholdPolicy<'_> {
    bed_comfort: & [u8] => policy_row_properties("bed", "comfort"),
    bed_price: & [u16] => policy_row_properties("bed", "price"),
    bed_rest: & [u16] => policy_row_properties("bed", "rest"),
    tenure_comfort_cap: & [u8] => policy_row_properties("tenure", "comfort-cap"),
    tenure_places: & [u16] => policy_row_properties("tenure", "places"),
    places_stack: u16 => policy_property_value("places", "stack"),
    places_stock: u16 => policy_property_value("places", "stock"),
    places_parts: u8 => policy_property_value("places", "parts"),
    places_remedy: u8 => policy_optional_property_value("places", "remedy"),
    storing_places: & [u16] => policy_row_properties("storing", "places"),
    storing_per_grade: & [u16] => policy_row_properties("storing", "per-grade"),
    keeps_places: & [u16] => policy_row_properties("keeps", "places"),
    comfort_need: u8 => policy_child_value("comfort-need", 0),
    badly_short: u8 => policy_child_value("badly-short", 0),
    night_minutes: u16 => policy_child_value("night-minutes", 0),
    evict_after: u8 => policy_child_value("evict-after", 0),
    estate_markdown: u16 => policy_child_value("estate-markdown", 0),
    estate_days: u8 => policy_child_value("estate-days", 0),
    station_shift: i8 => policy_child_value("station-shift", 0),
    reserve_weeks: u8 => policy_child_value("reserve-weeks", 0),
    room_nights: u16 => policy_child_value("room-nights", 0),
    bedtime_fatigue: u16 => policy_child_value("bedtime-fatigue", 0),
    leave_after_nights: u8 => policy_child_value("leave-after-nights", 0),
    heir_affinity: i16 => policy_child_value("heir-affinity", 0),
});

world_policy!(MaterialsRulesPolicy<'_> {
    stock_spread: u16 => policy_child_value("stock-spread", 0),
    stock_swing: u16 => policy_child_value("stock-swing", 0),
    game_grades: & [u16] => policy_row_values("game-grade", 0),
    third_slot_level: u8 => policy_child_value("third-slot-level", 0),
    chest_notice: u16 => policy_child_value("chest-notice", 0),
    lesson_minutes: u16 => policy_child_value("lesson-minutes", 0),
    lesson_fee: u16 => policy_child_value("lesson-fee", 0),
    loan_minutes: u16 => policy_child_value("loan-minutes", 0),
    order_days: u8 => policy_child_value("order-days", 0),
    order_markup: u16 => policy_child_value("order-markup", 0),
    order_offer: u16 => policy_child_value("order-offer", 0),
    book_resale: u16 => policy_child_value("book-resale", 0),
    purchase_share: u16 => policy_child_value("purchase-share", 0),
    hunt_hours: u8 => policy_child_value("hunt-hours", 0),
    leaning: u16 => policy_child_value("leaning", 0),
    errand_grade: u8 => policy_child_value("errand-grade", 0),
    apprentice_fee: u16 => policy_child_value("apprentice-fee", 0),
    apprentice_days: u16 => policy_child_value("apprentice-days", 0),
    apprentice_max_days: u16 => policy_child_value("apprentice-max-days", 0),
    apprentice_labour: u16 => policy_child_value("apprentice-labour", 0),
    apprentice_lesson_gain: u16 => policy_child_value("apprentice-lesson-gain", 0),
    graduation_lessons: u16 => policy_child_value("graduation-lessons", 0),
    pupils_for_name: u16 => policy_child_value("pupils-for-name", 0),
});

world_policy!(CrimePolicy {
    theft_strain: u16 => policy_child_value("theft-strain", 0),
    bribe_strain: u16 => policy_child_value("bribe-strain", 0),
    lie_strain: u16 => policy_child_value("lie-strain", 0),
    stolen_sale_share: u16 => policy_child_value("stolen-sale-share", 0),
    lift_notice: u16 => policy_child_value("lift-notice", 0),
    take_notice: u16 => policy_child_value("take-notice", 0),
    accusation_threshold: u16 => policy_child_value("accusation-threshold", 0),
    accusation_base: u16 => policy_child_value("accusation-base", 0),
    accusation_name_weight: u16 => policy_child_value("accusation-name-weight", 0),
    penance_days: u16 => policy_child_value("penance-days", 0),
    bribe_break_odds: u16 => policy_child_value("bribe-break-odds", 0),
    bribe_price: u16 => policy_child_value("bribe-price", 0),
    theft_col: u16 => policy_child_value("theft-col", 0),
    robbery_fear: u16 => policy_child_value("robbery-fear", 0),
    restitution: u32 => policy_child_value("restitution", 0),
    evil_chance: u16 => policy_child_value("evil-chance", 0),
    selfless_chance: u16 => policy_child_value("selfless-chance", 0),
    vain_chance: u16 => policy_child_value("vain-chance", 0),
    light_fingered_chance: u16 => policy_child_value("light-fingered-chance", 0),
    theft_weight_resentment: u16 => policy_child_value("theft-weight-resentment", 0),
    theft_weight_purse: u16 => policy_child_value("theft-weight-purse", 0),
    theft_weight_unnoticed: u16 => policy_child_value("theft-weight-unnoticed", 0),
    theft_weight_alone: u16 => policy_child_value("theft-weight-alone", 0),
    theft_purse_per_level: u16 => policy_child_value("theft-purse-per-level", 0),
    theft_purse_kit_share: u16 => policy_child_value("theft-purse-kit-share", 0),
    theft_purse_scale: u16 => policy_child_value("theft-purse-scale", 0),
    theft_level_edge: u16 => policy_child_value("theft-level-edge", 0),
    theft_take_share: u16 => policy_child_value("theft-take-share", 0),
    theft_need_share: u16 => policy_child_value("theft-need-share", 0),
    theft_need_col: u16 => policy_child_value("theft-need-col", 0),
    theft_take_cap: u16 => policy_child_value("theft-take-cap", 0),
});

world_policy!(ViolencePolicy {
    passing_strain: u16 => policy_child_value("passing-strain", 0),
    harm_strain: u16 => policy_child_value("harm-strain", 0),
    kill_strain: u16 => policy_child_value("kill-strain", 0),
    duel_kill_strain: u16 => policy_child_value("duel-kill-strain", 0),
    righteous_kill_strain: u16 => policy_child_value("righteous-kill-strain", 0),
    evil_kill_ease: u16 => policy_child_value("evil-kill-ease", 0),
    kill_ceiling: i16 => policy_child_value("kill-ceiling", 0),
    unseen_kill_karma: i16 => policy_child_value("unseen-kill-karma", 0),
    righteousness_karma: i16 => policy_child_value("righteousness-karma", 0),
    duel_kill_karma: i16 => policy_child_value("duel-kill-karma", 0),
    duel_fame_divisor: u16 => policy_child_value("duel-fame-divisor", 0),
    vengeance_days: u16 => policy_child_value("vengeance-days", 0),
    equal_strength: u16 => policy_child_value("equal-strength", 0),
    callous_strain: u16 => policy_child_value("callous-strain", 0),
});

world_policy!(RenownPolicy {
    karma_limit: i16 => policy_child_value("karma-limit", 0),
    karma_settle: u16 => policy_child_value("karma-settle", 0),
    board_days: u16 => policy_child_value("board-days", 0),
    board_size: u16 => policy_child_value("board-size", 0),
    board_confidence: u16 => policy_child_value("board-confidence", 0),
    brag_confidence: u16 => policy_child_value("brag-confidence", 0),
    proposal_weight: u16 => policy_child_value("proposal-weight", 0),
    cost_threshold: u32 => policy_child_value("cost-threshold", 0),
    envy: u16 => policy_child_value("envy", 0),
    failure_strain: u16 => policy_child_value("failure-strain", 0),
    fortune_odds: u16 => policy_child_value("fortune-odds", 0),
});

world_policy!(BandsPolicy {
    dues: u8 => policy_child_value("dues", 0),
    store_places: u16 => policy_child_value("store-places", 0),
    invitation_affinity: i16 => policy_child_value("invitation-affinity", 0),
    leave_affinity: i16 => policy_child_value("leave-affinity", 0),
    reserve_col: u32 => policy_child_value("reserve-col", 0),
});

world_policy!(WhimsyPolicy {
    notice: u16 => policy_child_value("notice", 0),
    chance: u16 => policy_child_value("chance", 0),
    echo_chance: u16 => policy_child_value("echo-chance", 0),
    cooldown_minutes: u16 => policy_child_value("cooldown-minutes", 0),
    first_grade: u8 => policy_child_value("first-grade", 0),
    picnic_grade: u8 => policy_child_value("picnic-grade", 0),
    echo_grade: u8 => policy_child_value("echo-grade", 0),
    keepsake_comfort: u16 => policy_child_value("keepsake-comfort", 0),
});

world_policy!(CraftingPolicy {
    grade_step: u16 => policy_child_value("grade-step", 0),
    input_bonus: u8 => policy_child_value("input-bonus", 0),
    quality_per_grade: u16 => policy_child_value("quality-per-grade", 0),
    practice_gain: u16 => policy_child_value("practice-gain", 0),
    age_days: u8 => policy_child_value("age-days", 0),
    age_cap: u8 => policy_child_value("age-cap", 0),
    work_out_margin: u16 => policy_child_value("work-out-margin", 0),
    work_out_minutes: u16 => policy_child_value("work-out-minutes", 0),
    take_apart_base: u16 => policy_child_value("take-apart-base", 0),
    take_apart_floor: u16 => policy_child_value("take-apart-floor", 0),
    maker_discount: u16 => policy_child_value("maker-discount", 0),
    stock_pieces: u8 => policy_child_value("stock-pieces", 0),
    collect_urgency: u16 => policy_child_value("collect-urgency", 0),
    cook_urgency: u16 => policy_child_value("cook-urgency", 0),
    campfire_cap: u8 => policy_child_value("campfire-cap", 0),
    public_kitchen_cap: u8 => policy_child_value("public-kitchen-cap", 0),
    home_kitchen_cap: u8 => policy_child_value("home-kitchen-cap", 0),
});

world_policy!(CounterPolicy {
    diners_per_hour: u16 => policy_child_value("diners-per-hour", 0),
    menu_lines: u8 => policy_child_value("menu-lines", 0),
    stall_grade: u8 => policy_child_value("stall-grade", 0),
    stall_price: u16 => policy_child_value("stall-price", 0),
    stall_fee: u16 => policy_child_value("stall-fee", 0),
    restaurant_kitchen_cap: u8 => policy_child_value("restaurant-kitchen-cap", 0),
    markup: u16 => policy_child_value("markup", 0),
    signature_grade: u8 => policy_child_value("signature-grade", 0),
    signature_praise: u16 => policy_child_value("signature-praise", 0),
    regular_visits: u16 => policy_child_value("regular-visits", 0),
});

world_policy!(PatronagePolicy {
    want_days: u8 => policy_child_value("want-days", 0),
    want_markup: u16 => policy_child_value("want-markup", 0),
    alms_below: u16 => policy_child_value("alms-below", 0),
    alms_wait: u16 => policy_child_value("alms-wait", 0),
    out_of_season: u16 => policy_child_value("out-of-season", 0),
    review_days: u8 => policy_child_value("review-days", 0),
    review_stands: u16 => policy_child_value("review-stands", 0),
    praise_stars: u8 => policy_child_value("praise-stars", 0),
    pan_stars: u8 => policy_child_value("pan-stars", 0),
    critic_curiosity: u16 => policy_child_value("critic-curiosity", 0),
});

world_policy!(MedicinePolicy<'_> {
    quality_hand: u8 => policy_property_value("quality", "hand"),
    quality_step: u8 => policy_property_value("quality", "step"),
    quality_per_grade: u8 => policy_property_value("quality", "per-grade"),
    place_points: & [i8] => policy_row_values("place", 1),
    mends: [u16; 6] => policy_values("mends"),
    close_days: u8 => policy_child_value("close-days", 0),
    chance: [u16; 6] => policy_values("chance"),
    rise: [u16; 6] => policy_values("rise"),
    severity: [u16; 3] => policy_values("severity"),
    stage_throws_off: & [u16] => policy_row_properties("stage", "throws-off"),
    stage_cures_at: & [u8] => policy_row_properties("stage", "cures-at"),
    stage_fee: & [u16] => policy_row_properties("stage", "fee"),
    poultice_cures: u8 => policy_child_value("poultice-cures", 0),
    rot_limb: u16 => policy_child_value("rot-limb", 0),
    bleeding_out_minutes: u16 => policy_property_value("bleeding-out", "minutes"),
    bleeding_out_floor: u16 => policy_property_value("bleeding-out", "floor"),
    bleeding_out_heavy: u8 => policy_property_value("bleeding-out", "heavy"),
    town_healer_quality: u8 => policy_property_value("town-healer", "quality"),
    town_healer_visit: u16 => policy_property_value("town-healer", "visit"),
    town_healer_staunch: u16 => policy_property_value("town-healer", "staunch"),
    practice_share: u16 => policy_property_value("practice", "share"),
    practice_level: u8 => policy_property_value("practice", "level"),
    forage_per_hour: u16 => policy_property_value("forage", "per-hour"),
    forage_skill: u16 => policy_property_value("forage", "skill"),
    forage_aid: u16 => policy_property_value("forage", "aid"),
    forage_gain: u16 => policy_property_value("forage", "gain"),
    forage_encounters: u16 => policy_property_value("forage", "encounters"),
    forage_discovery: u16 => policy_property_value("forage", "discovery"),
});

world_policy!(AnglingPolicy {
    skill_gain: u16 => policy_child_value("skill-gain", 0),
    empty_at_novice: u16 => policy_child_value("empty-at-novice", 0),
    empty_at_master: u16 => policy_child_value("empty-at-master", 0),
    rare_shift: u16 => policy_child_value("rare-shift", 0),
    grade_step: u16 => policy_child_value("grade-step", 0),
    grade_luck: u16 => policy_child_value("grade-luck", 0),
    contest_rounds: u8 => policy_child_value("contest-rounds", 0),
    contest_even: u16 => policy_child_value("contest-even", 0),
    contest_floor: u16 => policy_child_value("contest-floor", 0),
    contest_cap: u16 => policy_child_value("contest-cap", 0),
    rod_pull: u16 => policy_child_value("rod-pull", 0),
    find_base: u16 => policy_child_value("find-base", 0),
    worth_by_grade: [u16; 5] => policy_values("worth-by-grade"),
    cook_premium: u16 => policy_child_value("cook-premium", 0),
    ask_premium: u16 => policy_child_value("ask-premium", 0),
    bait_stock: u16 => policy_child_value("bait-stock", 0),
    creel: u16 => policy_child_value("creel", 0),
});

world_policy!(ApothecaryPolicy {
    pack_places: u16 => policy_property_value("pack", "places"),
    pack_per_carry: u16 => policy_property_value("pack", "per-carry"),
    belt_places: u8 => policy_property_value("belt", "places"),
    draught_sick_share: u16 => policy_property_value("draught-sick", "share"),
    per_grade: u16 => policy_child_value("per-grade", 0),
    kit_places: u8 => policy_property_value("kit", "places"),
    kit_units: u8 => policy_property_value("kit", "units"),
    kit_units_per_danger: u8 => policy_property_value("kit", "units-per-danger"),
    kit_far_minutes: u16 => policy_property_value("kit", "far-minutes"),
    loot_room: u8 => policy_child_value("loot-room", 0),
    spend_share: u16 => policy_child_value("spend-share", 0),
    drink_below: u16 => policy_child_value("drink-below", 0),
    shelf_stock: u16 => policy_child_value("shelf-stock", 0),
    first_aid_step: u16 => policy_property_value("first-aid", "step"),
    first_aid_care: u16 => policy_property_value("first-aid", "care"),
    first_aid_mends: u16 => policy_property_value("first-aid", "mends"),
    first_aid_speed: u16 => policy_property_value("first-aid", "speed"),
    first_aid_gain: u16 => policy_property_value("first-aid", "gain"),
    first_aid_devotion: u8 => policy_property_value("first-aid", "devotion"),
});

world_policy!(NervePolicy<'_> {
    gain_share: u16 => policy_child_value("gain-share", 0),
    shaken_morale: u16 => policy_child_value("shaken-morale", 0),
    level_thresholds: & [u16] => policy_row_values("level", 0),
    standing_effect_amounts: & [i16] => policy_row_values("level-effect", 2),
    hold_odds: u16 => policy_child_value("hold-odds", 0),
    resolve_step: u16 => policy_child_value("resolve-step", 0),
    support_fatigue: u16 => policy_child_value("support-fatigue", 0),
    reprieve_minutes: u16 => policy_child_value("reprieve-minutes", 0),
    comfort_eases: u16 => policy_child_value("comfort-eases", 0),
    bath_share: u16 => policy_child_value("bath-share", 0),
    drink_return: u16 => policy_child_value("drink-return", 0),
    confide_eases: u16 => policy_child_value("confide-eases", 0),
    wake_cost: u16 => policy_child_value("wake-cost", 0),
    confide_days: u8 => policy_child_value("confide-days", 0),
    trust_from: i16 => policy_child_value("trust-from", 0),
    witness_strain: u16 => policy_child_value("witness-strain", 0),
    quiet_eases: u16 => policy_child_value("quiet-eases", 0),
    camp_eases: u16 => policy_child_value("camp-eases", 0),
});

world_policy!(RelationshipsPolicy {
    date_minutes: u16 => policy_child_value("date-minutes", 0),
    wedding_minutes: u16 => policy_child_value("wedding-minutes", 0),
    intimacy_minutes: u16 => policy_child_value("intimacy-minutes", 0),
    reconcile_minutes: u16 => policy_child_value("reconcile-minutes", 0),
    care_minutes: u16 => policy_child_value("care-minutes", 0),
    date_affinity: i16 => policy_child_value("date-affinity", 0),
    marriage_affinity: i16 => policy_child_value("marriage-affinity", 0),
    marriage_trust: i16 => policy_child_value("marriage-trust", 0),
    intimacy_affinity: i16 => policy_child_value("intimacy-affinity", 0),
    familiarity: u16 => policy_child_value("familiarity", 0),
    dates_before_marriage: u8 => policy_child_value("dates-before-marriage", 0),
    date_cost: u32 => policy_child_value("date-cost", 0),
    wedding_cost: u32 => policy_child_value("wedding-cost", 0),
    care_eases: u16 => policy_child_value("care-eases", 0),
    care_recovers: u16 => policy_child_value("care-recovers", 0),
    company_affinity: i16 => policy_child_value("company-affinity", 0),
    company_trust: i16 => policy_child_value("company-trust", 0),
    betrayal_trust: i16 => policy_child_value("betrayal-trust", 0),
    separation_trust: i16 => policy_child_value("separation-trust", 0),
    forgive_trust: i16 => policy_child_value("forgive-trust", 0),
    recovery_trust: i16 => policy_child_value("recovery-trust", 0),
    invitation_days: u8 => policy_child_value("invitation-days", 0),
    faithfulness: u16 => policy_child_value("faithfulness", 0),
    affair_interest: u16 => policy_child_value("affair-interest", 0),
    accusation_confidence: u16 => policy_child_value("accusation-confidence", 0),
    grief_strain: u16 => policy_child_value("grief-strain", 0),
    guilt_strain: u16 => policy_child_value("guilt-strain", 0),
    cooldown_days: u8 => policy_child_value("cooldown-days", 0),
});

world_policy!(GuildsPolicy<'_> {
    registration_members: u8 => policy_child_value("registration-members", 0),
    registration_fame: u32 => policy_child_value("registration-fame", 0),
    registration_fee: u32 => policy_child_value("registration-fee", 0),
    probation_days: u16 => policy_child_value("probation-days", 0),
    mess_minute: u16 => policy_child_value("mess-minute", 0),
    aim_weight: u16 => policy_child_value("aim-weight", 0),
    member_weight: i16 => policy_child_value("member-weight", 0),
    dismissal_cost: u32 => policy_child_value("dismissal-cost", 0),
    standing_benefit: i16 => policy_child_value("standing-benefit", 0),
    standing_cost: i16 => policy_child_value("standing-cost", 0),
    grievance_weight: i16 => policy_child_value("grievance-weight", 0),
    leave_standing: i16 => policy_child_value("leave-standing", 0),
    meeting_minutes: u16 => policy_child_value("meeting-minutes", 0),
    backing_threshold: i16 => policy_child_value("backing-threshold", 0),
    prestige_shelter_penalty: u32 => policy_child_value("prestige-shelter-penalty", 0),
    level_members: & [u8] => policy_row_children("level", "members"),
    level_officers: & [u8] => policy_row_children("level", "officers"),
    level_standards: & [u8] => policy_row_children("level", "standards"),
    level_works: & [u8] => policy_row_children("level", "works"),
    level_prestige: & [u32] => policy_row_children("level", "prestige"),
    level_fee: & [u32] => policy_row_children("level", "fee"),
    level_weekly: & [u32] => policy_row_children("level", "weekly"),
    work_cost: & [u32] => policy_row_children("work", "cost"),
    work_upkeep: & [u32] => policy_row_children("work", "upkeep"),
    work_effect: & [i16] => policy_row_children("work", "effect"),
    standard_cost: & [u32] => policy_row_children("standard", "cost"),
    standard_cooldown_days: & [u16] => policy_row_children("standard", "cooldown-days"),
    standard_effect: & [i16] => policy_row_children("standard", "effect"),
});

world_policy!(DungeonPolicy {
    notice_walking: u16 => policy_property_value("notice", "walking"),
    notice_searching: u16 => policy_property_value("notice", "searching"),
    rearm_minutes: u32 => policy_child_value("rearm-minutes", 0),
    rest_heals: u16 => policy_property_value("rest", "heals"),
    rest_eases: u16 => policy_property_value("rest", "eases"),
    practice: u16 => policy_child_value("practice", 0),
});

world_policy!(LeisurePolicy<'_> {
    strain: & [u16] => policy_row_values("strain", 1),
    grief_from: i16 => policy_property_value("grief", "from"),
    grief_days: u8 => policy_property_value("grief", "days"),
    grief_warmest: u16 => policy_property_value("grief", "warmest"),
    homesick_first_day: u16 => policy_optional_property_value("homesick", "first-day"),
    homesick_every_days: u16 => policy_property_value("homesick", "every-days"),
    homesick_from: u16 => policy_property_value("homesick", "from"),
    good_spirits_below: u16 => policy_property_value("good-spirits", "below"),
    worn_down_at: u16 => policy_property_value("worn-down", "at"),
    broken_at: u16 => policy_property_value("broken", "at"),
    broken_days: u8 => policy_property_value("broken", "days"),
    freshness_per_repeat: u16 => policy_property_value("freshness", "per-repeat"),
    freshness_days: u8 => policy_property_value("freshness", "days"),
    freshness_floor: u16 => policy_property_value("freshness", "floor"),
    company_from: i16 => policy_property_value("company", "from"),
    company_bonus: u16 => policy_property_value("company", "bonus"),
    comfort_step: u16 => policy_property_value("comfort", "step"),
    comfort_town: u8 => policy_property_value("comfort", "town"),
    feast_bonus: u16 => policy_optional_child_value("feast-bonus", 0),
    practice_per_hour: u16 => policy_optional_child_value("practice-per-hour", 0),
    weather_clear_eases: u16 => policy_property_value("weather", "clear-eases"),
    weather_rain_indoors: u16 => policy_property_value("weather", "rain-indoors"),
    weather_fog_danger: u16 => policy_property_value("weather", "fog-danger"),
    lifestyle_fade_days: u16 => policy_optional_child_value("lifestyle-fade-days", 0),
    seek_relax_from: u16 => policy_property_value("seek", "relax-from"),
    seek_urge_per_stress: u16 => policy_property_value("seek", "urge-per-stress"),
    seek_evening_from: u16 => policy_property_value("seek", "evening-from"),
    seek_evening_urge: u16 => policy_property_value("seek", "evening-urge"),
    seek_hours: u8 => policy_property_value("seek", "hours"),
    seek_daily_minutes: u16 => policy_property_value("seek", "daily-minutes"),
    seek_travel_from: u16 => policy_property_value("seek", "travel-from"),
    seek_walk_minutes: u16 => policy_property_value("seek", "walk-minutes"),
    day_wake: u16 => policy_property_value("day", "wake"),
    day_night_from: u16 => policy_property_value("day", "night-from"),
    day_late_per_level: u16 => policy_property_value("day", "late-per-level"),
    day_night_urge: u16 => policy_property_value("day", "night-urge"),
    day_work_urge: u16 => policy_property_value("day", "work-urge"),
    day_keep_days: u8 => policy_property_value("day", "keep-days"),
    day_meals: u8 => policy_property_value("day", "meals"),
    outing_notice_minutes: u16 => policy_property_value("outing", "notice-minutes"),
    outing_window_minutes: u16 => policy_property_value("outing", "window-minutes"),
    spar_below: u16 => policy_optional_child_value("spar-below", 0),
});

world_policy!(FightingPolicy {
    feared_danger_per_level: u16 => policy_child_value("feared-danger-per-level", 0),
});

world_policy!(PopulationPolicy<'_> {
    gender_weights: & [u16] => policy_row_properties("gender","share"),
    background_weights: & [u16] => policy_row_properties("background","share"),
    weapon_type_weights: & [u16] => policy_row_properties("weapon-type","share"),
    purchase_weights: & [u16] => policy_row_properties("buy","share"),
    starting_kit_quantities: & [u16] => policy_row_values("kit",1),
    temperament_ranges: & [[u16;3]] => population_temperament_ranges("trait"),

    wallet: u32 => policy_child_value("wallet", 0),
    friend_count: u16 => policy_child_value("friend-count", 0),
    friend_min: u16 => policy_child_value("friend-min", 0),
    friend_max: u16 => policy_child_value("friend-max", 0),
    sheet_budget: u8 => policy_child_value("sheet-budget", 0),
    refund_cap: u16 => policy_child_value("refund-cap", 0),
    flaw_chance: u16 => policy_child_value("flaw-chance", 0),
    flaw_level_two: u16 => policy_child_value("flaw-level-two", 0),
});

trait WorldPolicyApplication {fn apply(&self,node:&mut Node)->Result<()>;fn require_active_categories(&self,nodes:&[SourceNode])->Result<()>;}
impl WorldPolicyApplication for WorldPolicies<'_> {
    fn apply(&self, node: &mut Node) -> Result<()> {
        match node.name() {
            "fare" => self.fare.apply(node),
            "household" => self.household.apply(node),
            "materials-rules" => self.materials_rules.apply(node),
            "crime" => self.crime.apply(node),
            "violence" => self.violence.apply(node),
            "renown" => self.renown.apply(node),
            "bands" => self.bands.apply(node),
            "whimsy" => self.whimsy.apply(node),
            "crafting" => self.crafting.apply(node),
            "counter" => self.counter.apply(node),
            "medicine" => self.medicine.apply(node),
            "angling" => self.angling.apply(node),
            "apothecary" => self.apothecary.apply(node),
            "nerve" => self.nerve.apply(node),
            "relationships" => self.relationships.apply(node),
            "guilds" => self.guilds.apply(node),
            "dungeon" => self.dungeon.apply(node),
            "leisure" => self.leisure.apply(node),
            "fighting" => self.fighting.apply(node),
            "population" => self.population.apply(node),
            "patronage" => self.patronage.apply(node),
            _ => Ok(()),
        }
    }
    fn require_active_categories(&self, nodes: &[SourceNode]) -> Result<()> {
        if self.fare.active() && !nodes.iter().any(|source| source.category() == "fare") { return Err(Error::new("active fare policy requires its authored category")); }
        if self.household.active() && !nodes.iter().any(|source| source.category() == "household") { return Err(Error::new("active household policy requires its authored category")); }
        if self.materials_rules.active() && !nodes.iter().any(|source| source.category() == "materials-rules") { return Err(Error::new("active materials-rules policy requires its authored category")); }
        if self.crime.active() && !nodes.iter().any(|source| source.category() == "crime") { return Err(Error::new("active crime policy requires its authored category")); }
        if self.violence.active() && !nodes.iter().any(|source| source.category() == "violence") { return Err(Error::new("active violence policy requires its authored category")); }
        if self.renown.active() && !nodes.iter().any(|source| source.category() == "renown") { return Err(Error::new("active renown policy requires its authored category")); }
        if self.bands.active() && !nodes.iter().any(|source| source.category() == "bands") { return Err(Error::new("active bands policy requires its authored category")); }
        if self.whimsy.active() && !nodes.iter().any(|source| source.category() == "whimsy") { return Err(Error::new("active whimsy policy requires its authored category")); }
        if self.crafting.active() && !nodes.iter().any(|source| source.category() == "crafting") { return Err(Error::new("active crafting policy requires its authored category")); }
        if self.counter.active() && !nodes.iter().any(|source| source.category() == "counter") { return Err(Error::new("active counter policy requires its authored category")); }
        if self.medicine.active() && !nodes.iter().any(|source| source.category() == "medicine") { return Err(Error::new("active medicine policy requires its authored category")); }
        if self.angling.active() && !nodes.iter().any(|source| source.category() == "angling") { return Err(Error::new("active angling policy requires its authored category")); }
        if self.apothecary.active() && !nodes.iter().any(|source| source.category() == "apothecary") { return Err(Error::new("active apothecary policy requires its authored category")); }
        if self.nerve.active() && !nodes.iter().any(|source| source.category() == "nerve") { return Err(Error::new("active nerve policy requires its authored category")); }
        if self.relationships.active() && !nodes.iter().any(|source| source.category() == "relationships") { return Err(Error::new("active relationships policy requires its authored category")); }
        if self.guilds.active() && !nodes.iter().any(|source| source.category() == "guilds") { return Err(Error::new("active guilds policy requires its authored category")); }
        if self.dungeon.active() && !nodes.iter().any(|source| source.category() == "dungeon") { return Err(Error::new("active dungeon policy requires its authored category")); }
        if self.leisure.active() && !nodes.iter().any(|source| source.category() == "leisure") { return Err(Error::new("active leisure policy requires its authored category")); }
        if self.fighting.active() && !nodes.iter().any(|source| source.category() == "fighting") { return Err(Error::new("active fighting policy requires its authored category")); }
        if self.population.active() && !nodes.iter().any(|source| source.category() == "population") { return Err(Error::new("active population policy requires its authored category")); }
        if self.patronage.active() && !nodes.iter().any(|source| source.category() == "patronage") { return Err(Error::new("active patronage policy requires its authored category")); }
        Ok(())
    }
}

fn battle_policy_bool(node: &mut Node, name: &str, value: bool) -> Result<()> {
    let row = policy_child(node, name)?;
    if row.entries().is_empty() {
        row.push(Value::Bool(value));
        return Ok(());
    }
    if row.entries().len() != 1 {
        return Err(Error::new(format!("policy {name} requires one Boolean argument or a bare flag")));
    }
    let Some(Value::Bool(flag)) = row.arg_mut(0) else {
        return Err(Error::new(format!("policy {name} requires an authored Boolean or a bare flag")));
    };
    *flag = value;
    Ok(())
}

fn battle_policy_argument_values(node: &mut Node, name: &str, values: & [i32]) -> Result<()> {
    let row = policy_child(node, name)?;
    if values.is_empty() || row.entries().len() != values.len()
        || row.entries().iter().any(|entry| entry.name().is_some() || entry.value().as_integer().is_none()) {
        return Err(Error::new(format!("policy {name} requires the existing nonempty numeric argument list of length {}", values.len())));
    }
    for (index, value) in values.iter().copied().enumerate() { policy_set_arg(row, index, value)?; }
    Ok(())
}

fn battle_policy_named_property<T: Into<i64>>(node: &mut Node, category: &str, name: &str, property: &str, value: T) -> Result<()> {
    let count = node.children().unwrap_or_default().iter().filter(|row| row.name() == category && row.arg(0).and_then(Value::as_string) == Some(name)).count();
    if count != 1 { return Err(Error::new(format!("policy {category} {name} requires exactly one existing named child"))); }
    let row = node.ensure_children().iter_mut().find(|row| row.name() == category && row.arg(0).and_then(Value::as_string) == Some(name)).expect("counted named child exists");
    policy_set_prop(row, property, value)
}

world_policy!(BattleRulesPolicy<'_> {
    guild_scouts_watch: i32 => policy_child_value("guild-scouts-watch", 0),
    guild_cover_share: i32 => policy_child_value("guild-cover-share", 0),
    guild_rescue_upkeeps: u16 => policy_child_value("guild-rescue-upkeeps", 0),
    guild_discipline_strain_share: i32 => policy_child_value("guild-discipline-strain-share", 0),
    guild_abandon_strain: i32 => policy_child_value("guild-abandon-strain", 0),
    tempo_bond_share: i32 => policy_child_value("tempo-bond-share", 0),
    tempo_switch_delay: u32 => policy_child_value("tempo-switch-delay", 0),
    tempo_switch_history_ticks: u32 => policy_child_value("tempo-switch-history-ticks", 0),
    tempo_switch_history_cap: u32 => policy_child_value("tempo-switch-history-cap", 0),
    nerve_freeze_ticks: u32 => policy_child_value("nerve-freeze-ticks", 0),
    nerve_berserk_ticks: u32 => policy_child_value("nerve-berserk-ticks", 0),
    nerve_deed_ease: i32 => policy_child_value("nerve-deed-ease", 0),
    nerve_held_ease: i32 => policy_child_value("nerve-held-ease", 0),
    nerve_pressed_strain: i32 => policy_child_value("nerve-pressed-strain", 0),
    nerve_routed_strain: i32 => policy_child_value("nerve-routed-strain", 0),
    nerve_terrible_strain: i32 => policy_child_value("nerve-terrible-strain", 0),
    nerve_win_ease_share: i32 => policy_child_value("nerve-win-ease-share", 0),
    nerve_comeback_ease_share: i32 => policy_child_value("nerve-comeback-ease-share", 0),
    nerve_dreadful_strain: i32 => policy_child_value("nerve-dreadful-strain", 0),
    nerve_dreadful_unknown_share: i32 => policy_child_value("nerve-dreadful-unknown-share", 0),
    tempo_heartened_retreat_share: i32 => policy_child_value("tempo-heartened-retreat-share", 0),
    tempo_first_ticks: i32 => policy_child_value("tempo-first-ticks", 0),
    tempo_experience_delay: i32 => policy_child_value("tempo-experience-delay", 0),
    tempo_open_distance: i32 => policy_child_value("tempo-open-distance", 0),
    tempo_wooded_distance: i32 => policy_child_value("tempo-wooded-distance", 0),
    tempo_close_distance: i32 => policy_child_value("tempo-close-distance", 0),
    tempo_tide_pressing: i32 => policy_child_value("tempo-tide-pressing", 0),
    tempo_tide_surging: i32 => policy_child_value("tempo-tide-surging", 0),
    tempo_fallen_leader_share: i32 => policy_child_value("tempo-fallen-leader-share", 0),
    tempo_fatigue_watch: i32 => policy_child_value("tempo-fatigue-watch", 0),
    tempo_stress_watch: i32 => policy_child_value("tempo-stress-watch", 0),
    tempo_surprise_stress: i32 => policy_child_value("tempo-surprise-stress", 0),
    tempo_heartened_stress: i32 => policy_child_value("tempo-heartened-stress", 0),
    tempo_winded_share: i32 => policy_child_value("tempo-winded-share", 0),
    tempo_hunting_watch: i32 => policy_child_value("tempo-hunting-watch", 0),
    tempo_arrayed_watch: i32 => policy_child_value("tempo-arrayed-watch", 0),
    tempo_occupied_watch: i32 => policy_child_value("tempo-occupied-watch", 0),
    tempo_roused_watch: i32 => policy_child_value("tempo-roused-watch", 0),
    tempo_waiting_stealth: i32 => policy_child_value("tempo-waiting-stealth", 0),
    tempo_party_noise: i32 => policy_child_value("tempo-party-noise", 0),
    tempo_ground_obscurity: i32 => policy_child_value("tempo-ground-obscurity", 0),
    tempo_soft_toll: i32 => policy_child_value("tempo-soft-toll", 0),
    tempo_broken_flee: i32 => policy_child_value("tempo-broken-flee", 0),
    tempo_high_guard: i32 => policy_child_value("tempo-high-guard", 0),
    tempo_notice_drop: i32 => policy_child_value("tempo-notice-drop", 0),
    tempo_notice_ambush: i32 => policy_child_value("tempo-notice-ambush", 0),
    tempo_notice_blunder: i32 => policy_child_value("tempo-notice-blunder", 0),
    tempo_notice_spread: i32 => policy_child_value("tempo-notice-spread", 0),
    tempo_surprise_ticks: i32 => policy_child_value("tempo-surprise-ticks", 0),
    tempo_surprise_morale: i32 => policy_child_value("tempo-surprise-morale", 0),
    tempo_first_blood: i32 => policy_child_value("tempo-first-blood", 0),
    tempo_first_blood_personal_share: i32 => policy_child_value("tempo-first-blood-personal-share", 0),
    tempo_telling_deed: i32 => policy_child_value("tempo-telling-deed", 0),
    tempo_fell_deed: i32 => policy_child_value("tempo-fell-deed", 0),
    tempo_part_deed: i32 => policy_child_value("tempo-part-deed", 0),
    tempo_guard_deed: i32 => policy_child_value("tempo-guard-deed", 0),
    tempo_rescue_deed: i32 => policy_child_value("tempo-rescue-deed", 0),
    tempo_telling_share: i32 => policy_child_value("tempo-telling-share", 0),
    tempo_tide_step: i32 => policy_child_value("tempo-tide-step", 0),
    tempo_tide_bound: i32 => policy_child_value("tempo-tide-bound", 0),
    tempo_tide_settle: i32 => policy_child_value("tempo-tide-settle", 0),
    tempo_tide_drift: i32 => policy_child_value("tempo-tide-drift", 0),
    tempo_heartened_share: i32 => policy_child_value("tempo-heartened-share", 0),
    tempo_exultant_share: i32 => policy_child_value("tempo-exultant-share", 0),
    tempo_second_wind_share: i32 => policy_child_value("tempo-second-wind-share", 0),
    tempo_cornered_share: i32 => policy_child_value("tempo-cornered-share", 0),
    tempo_leader_deed_share: i32 => policy_child_value("tempo-leader-deed-share", 0),
    tempo_underdog_deed_share: i32 => policy_child_value("tempo-underdog-deed-share", 0),
    tempo_favourite_deed_share: i32 => policy_child_value("tempo-favourite-deed-share", 0),
    tempo_witness_watch: i32 => policy_child_value("tempo-witness-watch", 0),
    tempo_company_deed_share: i32 => policy_child_value("tempo-company-deed-share", 0),
    tempo_company_deed_cap: i32 => policy_child_value("tempo-company-deed-cap", 0),
    tempo_company_momentum: i32 => policy_child_value("tempo-company-momentum", 0),
    tempo_first_quickness: i32 => policy_child_value("tempo-first-quickness", 0),
    tempo_first_weight: i32 => policy_child_value("tempo-first-weight", 0),
    tempo_surprise_knowledge_share: i32 => policy_child_value("tempo-surprise-knowledge-share", 0),
    upkeep_ticks: u32 => policy_child_value("upkeep-ticks", 0),
    rate_min: i32 => policy_child_value("rate-band", 0),
    rate_max: i32 => policy_child_value("rate-band", 1),
    recovery_floor: u32 => policy_child_value("recovery-floor", 0),
    weapon_wear: i32 => policy_child_value("weapon-wear", 0),
    worn_power: i32 => policy_child_value("worn-power", 0),
    read_evasion: i32 => policy_child_value("read-evasion", 0),
    misread_evasion: i32 => policy_child_value("misread-evasion", 0),
    read_slack: u32 => policy_child_value("read-slack", 0),
    read_lead: u32 => policy_child_value("read-lead", 0),
    pattern_read: i32 => policy_child_value("pattern-read", 0),
    pattern_cap: i32 => policy_child_value("pattern-cap", 0),
    pattern_habit: u32 => policy_child_value("pattern-habit", 0),
    resist_share: i32 => policy_child_value("resist-share", 0),
    resist_gain: u8 => policy_child_value("resist-gain", 0),
    tempo_credits: bool => battle_policy_bool("tempo-credits"),
    margin_spread: i32 => policy_child_value("margin-spread", 0),
    graze_band: i32 => policy_child_value("graze-band", 0),
    crit_margin: i32 => policy_child_value("crit-margin", 0),
    graze_damage: i32 => policy_child_value("graze-damage", 0),
    crit_coverage: i32 => policy_child_value("crit-coverage", 0),
    open_crit_shift: i32 => policy_child_value("open-crit-shift", 0),
    evasion_startup: i32 => policy_child_value("evasion-startup", 0),
    evasion_recovery: i32 => policy_child_value("evasion-recovery", 0),
    aim_focus: i32 => policy_child_value("aim-focus", 0),
    aim_penalty: i32 => policy_child_value("aim-penalty", 0),
    capacity_wounded: i32 => policy_child_value("capacity-wounded", 0),
    capacity_crippled: i32 => policy_child_value("capacity-crippled", 0),
    debt_ticks: i32 => policy_child_value("debt-ticks", 0),
    health_bands: u8 => policy_child_value("health-bands", 0),
    poise_reset: i32 => policy_child_value("poise-reset", 0),
    downed_upkeeps: u16 => optional_battle_child_value("downed-upkeeps", 0),
    read_thresholds: & [i32] => battle_policy_argument_values("read-thresholds"),
    flee_edge: i32 => policy_child_value("flee-edge", 0),
    known_confidence: u8 => policy_child_value("known-confidence", 0),
    opening_ticks: u32 => policy_child_value("opening-ticks", 0),
    morale_ally_fell: i32 => policy_child_value("morale-ally-fell", 0),
    morale_leader_fell: i32 => policy_child_value("morale-leader-fell", 0),
    morale_ally_fled: i32 => policy_child_value("morale-ally-fled", 0),
    morale_hurt: i32 => policy_child_value("morale-hurt", 0),
    momentum_gain: i32 => policy_child_value("momentum-gain", 0),
    momentum_loss: i32 => policy_child_value("momentum-loss", 0),
    rage_hurt: i32 => policy_child_value("rage-hurt", 0),
    rage_ally_fell: i32 => policy_child_value("rage-ally-fell", 0),
    stress_hurt: i32 => policy_child_value("stress-hurt", 0),
    stress_ally_fell: i32 => policy_child_value("stress-ally-fell", 0),
    precise_depth: i32 => policy_child_value("precise-depth", 0),
    signature_gain: u8 => policy_child_value("signature-gain", 0),
    signature_read: i32 => policy_child_value("signature-read", 0),
    unread_eta: u32 => policy_child_value("unread-eta", 0),
    threshold_slack: i32 => policy_child_value("threshold-slack", 0),
    collision_poise: i32 => policy_child_value("collision-poise", 0),
    threat_step: i32 => policy_child_value("threat-step", 0),
});

world_policy!(BridgePolicy {
    proficiency: i32 => policy_child_value("proficiency", 0),
    use_gain: i32 => policy_child_value("use-gain", 0),
    searching_points: i32 => policy_property_value("searching", "points"),
    experience_base: i32 => battle_policy_named_property("attribute", "experience", "base"),
    experience_per_level: i32 => battle_policy_named_property("attribute", "experience", "per-level"),
    flee_share: i32 => policy_child_value("flee-share", 0),
    fatigue_stamina: i32 => policy_child_value("fatigue-stamina", 0),
    wear: i32 => policy_child_value("wear", 0),
    stress_fade: i32 => policy_child_value("stress-fade", 0),
    untreated_heal: i32 => policy_child_value("untreated-heal", 0),
    convalesce: i32 => policy_property_value("convalesce", "mending"),
    convalesce_stress: i32 => policy_property_value("convalesce", "stress"),
    stress_shaken: i32 => policy_child_value("stress-shaken", 0),
    shaken_retreat: i32 => policy_property_value("stress-shaken", "retreat"),
    repair_base: i32 => policy_property_value("repair", "base"),
    repair_skill: i32 => policy_property_value("repair", "skill"),
    repair_npc: i32 => policy_property_value("repair", "npc"),
    loot_claim: i32 => policy_child_value("loot-claim", 0),
});

trait BattlePolicyApplication {fn apply(&self,node:&mut Node)->Result<()>;fn require_active_categories(&self,nodes:&[SourceNode])->Result<()>;}
impl BattlePolicyApplication for BattlePolicies<'_> {
    fn apply(&self, node: &mut Node) -> Result<()> {
        match node.name() {
            "rules" => self.rules.apply(node),
            "bridge" => self.bridge.apply(node),
            _ => Ok(()),
        }
    }
    fn require_active_categories(&self, nodes: &[SourceNode]) -> Result<()> {
        if self.rules.active() && !nodes.iter().any(|source| source.category() == "rules") {
            return Err(Error::new("active battle rules policy requires its authored category"));
        }
        if self.bridge.active() && !nodes.iter().any(|source| source.category() == "bridge") {
            return Err(Error::new("active bridge policy requires its authored category"));
        }
        Ok(())
    }
}

impl Calibrator<'_> {
    fn global_tables(&self,nodes:&mut [SourceNode])->Result<()> {
        macro_rules! curve {($field:ident,$name:expr)=>{if let Some(points)=self.curves.$field {
            let source=nodes.iter_mut().find(|source|source.category()=="curve"&&source.name().ok()==Some($name)).ok_or_else(||Error::new(format!("calibration curve {} requires its authored definition",$name)))?;
            a2_base::Curve::new(points).ok_or_else(||source.error("calibration curve requires 2..8 points with strictly ascending input and i64 interior interpolation products"))?;
            let children=source.node.ensure_children();
            children.retain(|child|child.name()!="point");
            for &(x,y) in points {let mut point=Node::new("point");point.push(Value::Integer(i64::from(x)));point.push(Value::Integer(i64::from(y)));children.push(point);}
        }};}
        curve!(longing_for_outside,"longing-for-outside");
        curve!(at_home_here,"at-home-here");
        curve!(armor_preparation_value,"armor-preparation-value");
        curve!(dungeon_caution_by_companions,"dungeon-caution-by-companions");
        curve!(friendship_eligibility,"friendship-eligibility");
        curve!(gossip_stake_by_relevance,"gossip-stake-by-relevance");
        curve!(gossip_worth_by_price,"gossip-worth-by-price");
        curve!(policy_potion_by_boldness,"policy-potion-by-boldness");
        curve!(policy_retreat_by_boldness,"policy-retreat-by-boldness");
        curve!(policy_share_by_greed,"policy-share-by-greed");
        curve!(policy_talk_by_sociability,"policy-talk-by-sociability");
        curve!(proposal_commercial_by_greed,"proposal-commercial-by-greed");
        curve!(proposal_exchange_surplus,"proposal-exchange-surplus");
        curve!(readiness_met,"readiness-met");
        curve!(readiness_needed,"readiness-needed");
        curve!(risk_acceptance,"risk-acceptance");
        curve!(risk_levels_by_boldness,"risk-levels-by-boldness");
        curve!(slot_cost,"slot-cost");
        curve!(specialist_interest,"specialist-interest");
        curve!(trust_factor,"trust-factor");
        curve!(uncertainty_danger_by_travel_minutes,"uncertainty-danger-by-travel-minutes");
        curve!(wallet_need,"wallet-need");
        curve!(craft_practice_by_tier,"craft-practice-by-tier");
        curve!(craft_training_ceiling_by_tier,"craft-training-ceiling-by-tier");
        curve!(local_attention_strangers,"local-attention-strangers");
        if self.progression_tables.danger_xp_shares.is_some()||self.progression_tables.party_xp.is_some() {
            let tuning=nodes.iter_mut().find(|source|source.category()=="tuning").ok_or_else(||Error::new("XP table calibration requires authored tuning"))?;
            if let Some(shares)=self.progression_tables.danger_xp_shares {
                let rows=policy_rows(&mut tuning.node,"xp-danger",7)?;
                for (row,share) in rows.into_iter().zip(shares) {policy_set_arg(row,1,share)?;}
            }
            if let Some(shares)=self.progression_tables.party_xp {policy_values(&mut tuning.node,"party-xp",shares)?;}
        }
        for (name,values) in [("skill-proficiency",self.progression_tables.skill_proficiency_ranks),("temperament-level",self.progression_tables.temperament_levels)] {
            if let Some(values)=values {
                let scale=nodes.iter_mut().find(|source|source.category()=="scale"&&source.name().ok()==Some(name)).ok_or_else(||Error::new(format!("rank calibration requires authored scale {name}")))?;
                for (row,value) in policy_rows(&mut scale.node,"rung",5)?.into_iter().zip(values) {policy_set_arg(row,0,value)?;}
            }
        }
        Ok(())
    }
}

fn optional_battle_child_value<T:Into<i64>>(node:&mut Node,name:&str,index:usize,value:T)->Result<()> {
    if !node.children().unwrap_or_default().iter().any(|child|child.name()==name) {
        let mut child=Node::new(name);child.push(Value::Integer(0));node.ensure_children().push(child);
    }
    policy_child_value(node,name,index,value)
}

fn scale_modifiers(node:&mut Node,factor:u32,maximum:i64)->Result<()> {
    if factor==1000 {return Ok(());}
    for modifier in node.ensure_children().iter_mut().filter(|child|child.name()=="modifier") {
        property(modifier,"amount",factor,-maximum-1,maximum,Rounding::Floor)?;
    }
    Ok(())
}

impl Calibrator<'_> {
    fn fixed_duration_bounds(&self,nodes:&mut [SourceNode])->Result<()> {
        for (field,resolver,active) in [
            ("repair-minutes","repair",self.pacing.work!=1000||self.tuning.repair_minutes.is_some()),
            ("write-guide-minutes","write-guide",self.pacing.guides!=1000||self.tuning.write_guide_minutes.is_some()),
            ("copy-guide-minutes","copy-guide",self.pacing.guides!=1000||self.tuning.copy_guide_minutes.is_some()),
        ] {
            if !active {continue;}
            let minutes=nodes.iter().find(|source|source.category()=="tuning").and_then(|source|source.node.children()).and_then(|children|children.iter().find(|child|child.name()==field)).and_then(|child|child.arg(0)).and_then(Value::as_integer).ok_or_else(||Error::new(format!("duration calibration requires tuning {field}")))?;
            if minutes<=0 {return Err(Error::new(format!("calibrated {field} must remain positive")));}
            let verb=nodes.iter_mut().find(|source|source.category()=="verb"&&source.node.children().unwrap_or_default().iter().any(|child|child.name()=="resolver"&&child.arg(0).and_then(Value::as_string)==Some(resolver))).ok_or_else(||Error::new(format!("duration calibration requires shared verb {resolver}")))?;
            override_child(&mut verb.node,"min-minutes",minutes)?;override_child(&mut verb.node,"max-minutes",minutes)?;
        }
        Ok(())
    }
}

fn policy_optional_child_value<T:Into<i64>>(node:&mut Node,name:&str,index:usize,value:T)->Result<()> {
    let value=value.into();
    if !node.children().unwrap_or_default().iter().any(|child|child.name()==name) {
        if index!=0 {return Err(Error::new("an optional policy scalar occupies argument zero"));}
        let mut child=Node::new(name);child.push(Value::Integer(value));node.ensure_children().push(child);return Ok(());
    }
    policy_child_value(node,name,index,value)
}
fn policy_optional_property_value<T:Into<i64>>(node:&mut Node,name:&str,key:&str,value:T)->Result<()> {
    let child=policy_child(node,name)?;
    if child.prop(key).is_none() {child.push_prop(key,Value::Integer(value.into()));Ok(())}else{policy_set_prop(child,key,value)}
}

fn population_temperament_ranges(node:&mut Node,name:&str,ranges:& [[u16;3]])->Result<()> {
    for (row,range) in policy_rows(node,name,ranges.len())?.into_iter().zip(ranges) {
        for (index,&value) in range.iter().enumerate() {policy_set_arg(row,index+1,value)?;}
    }
    Ok(())
}
