//! The compiled battle pack: every authored rule table the engine reads.
//!
//! Cardinal produces this from KDL; the engine only ever indexes it by id. Names are
//! kept as keys for tools and narration and are never read by the rules.

use serde::{Deserialize, Serialize};

use crate::expr::{Predicate, Quantity, Selector};
use crate::ids::*;

/// Version of the battle pack binary layout. Bump on any layout change.
pub const BATTLE_PACK_FORMAT: u32 = 24;
pub const BATTLE_PACK_MAGIC: [u8; 4] = *b"A2BP";

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct BattlePack {
    pub battle_physics:a2_base::calibration::BattlePhysics,
    pub doctrine_scoring: a2_base::calibration::DoctrineScoring,
    pub work: Vec<crate::work::Profile>,
    pub name: String,
    /// `(relative path, blake3)` of every source file, so a fingerprint names its inputs.
    pub sources: Vec<(String, [u8; 32])>,
    pub rules: Rules,
    pub core: Core,
    pub tags: Vec<String>,
    pub attributes: Vec<String>,
    pub capacities: Vec<String>,
    pub stats: Vec<StatDef>,
    /// Stats in dependency order: every stat appears after the stats it reads.
    pub stat_order: Vec<StatId>,
    pub channels: Vec<ChannelDef>,
    pub gauges: Vec<GaugeDef>,
    pub bodies: Vec<BodyPlanDef>,
    pub wounds: Vec<WoundDef>,
    pub prosthetics: Vec<ProstheticDef>,
    pub slots: Vec<String>,
    pub families: Vec<FamilyDef>,
    pub equipment: Vec<EquipmentDef>,
    pub items: Vec<ItemDef>,
    pub abilities: Vec<AbilityDef>,
    pub statuses: Vec<StatusDef>,
    pub stances: Vec<StanceDef>,
    pub cues: Vec<CueDef>,
    pub facts: Vec<FactDef>,
    pub doctrines: Vec<DoctrineDef>,
    pub species: Vec<SpeciesDef>,
    pub variants: Vec<VariantDef>,
    pub spec_nodes: Vec<SpecNodeDef>,
    pub zone_tags: Vec<ZoneTagDef>,
    pub reactions: Vec<EnvReactionDef>,
    /// How a world's people become combatants. Absent in packs no world fights with.
    pub bridge: Option<BridgeDef>,
}

/// Someone who has hardly fought enters a fight `points` of an attribute short, and has made the last of it up
/// by the time their proficiency with what is in their hand is `until`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Untried { pub attribute: AttributeId, pub points: i32, pub until: i32 }

impl Untried {
    /// Points short at this proficiency: a part of a point still counts as one.
    pub fn short(self, proficiency: i32) -> i32 { (self.points * (self.until - proficiency).max(0) + self.until - 1) / self.until }
}

/// What the world bridge needs authored rather than coded: who a player is in battle
/// terms and how the world's numbers become the engine's.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BridgeDef {
    pub player_species: SpeciesId,
    pub player_doctrine: DoctrineId,
    /// A player's attribute is `base + per_level × (level − 1) / 1000`.
    pub attributes: Vec<(AttributeId, i32, i32)>,
    /// Proficiency with the weapon in hand per point of the world's combat skill, permille.
    pub proficiency: i32,
    /// The attribute an equipped searching skill sharpens, and the points a fully trained
    /// searcher gains in it; less skill gains its share.
    pub searching: Option<(AttributeId, i32)>,
    /// What being new to fighting takes off a person.
    pub untried: Option<Untried>,
    /// Proficiency with a weapon family gained per action resolved with it, permille of
    /// what is still to learn.
    pub use_gain: i32,
    /// The share of a person's retreat threshold at which they break off a fight already
    /// joined, permille. The threshold itself decides whether they go on to the next one.
    pub flee_share: i32,
    /// Share of stamina a fully fatigued combatant starts without, permille.
    pub fatigue_stamina: i32,
    /// Durability a piece loses per point of integrity lost in a fight, permille.
    pub wear: i32,
    /// Points of carried stress that fade each day.
    pub stress_fade: i32,
    /// How much longer a wound that needs treatment takes to mend without it, permille of its authored days.
    pub untreated_heal: i32,
    /// Minutes of mending an hour of bed rest adds on top of the hour itself.
    pub convalesce: i32,
    /// Points of carried stress an hour of bed rest eases.
    pub convalesce_stress: i32,
    /// Carried stress at or above which nerve is shaken: the person breaks off a fight
    /// sooner, their retreat threshold scaled by `shaken_retreat` permille.
    pub stress_shaken: i32,
    pub shaken_retreat: i32,
    /// How whole a mended piece is, permille of its full durability: `repair_base` plus
    /// `repair_skill` permille of the smith's proficiency, or `repair_npc` from a shop.
    pub repair_base: i32,
    pub repair_skill: i32,
    pub repair_npc: i32,
    /// Share of a side's damage, permille, at which a combatant has a claim on what the
    /// fight wins: the drop still goes by turn, but they see it go.
    pub loot_claim: i32,
    /// Most injuries one person keeps a record of.
    /// Most fights a run keeps the full record of.
    pub retained_fights: u16,
    /// What makes a fight worth keeping: its weight is the sum over what happened in it.
    /// A fight weighing nothing is not kept.
    pub retain: RetainWeights,
    /// The world's bosses, as fights.
    pub bosses: Vec<BossBridge>,
}

/// A world boss as a fight: the species it is, how it fights from each of the world's
/// phase thresholds on, what each of the world's named patterns is knowledge of, and
/// what breaking a part of it yields.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct BossBridge {
    /// The world boss this stands for.
    pub mirrors: String,
    pub species: SpeciesId,
    /// What arrives when a phase calls for company.
    pub sentinel: Option<SpeciesId>,
    /// One per world phase, in order.
    pub phases: Vec<BossPhase>,
    /// World pattern name to the tag its techniques carry: believing a phase follows a
    /// pattern is knowing the look of the techniques with that tag.
    pub patterns: Vec<(String, TagId)>,
    /// `(part tag, world item)`: breaking a part with the tag yields the item.
    pub drops: Vec<(TagId, String)>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct BossPhase {
    pub draw: Option<EquipmentId>,
    /// The phase begins when the boss's vitality falls below this share, permille. The
    /// first phase is the one the fight opens in.
    pub below: i32,
    pub doctrine: DoctrineId,
    /// The distinct species that enter when this phase begins.
    pub reinforcements: Vec<BossReinforcement>,
    /// A lasting status the phase puts on the boss (an enrage).
    pub status: Option<StatusId>,
    pub ground: Option<crate::tempo::Ground>,
}

/// One species and the number that arrives with a boss phase.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BossReinforcement {
    pub species: SpeciesId,
    pub count: u16,
    pub per_raiders: u16,
}

impl BossPhase {
    /// Build this phase's arriving combatants, advancing `next` for each actor.
    pub fn arrivals(&self, pack: &BattlePack, side: SideId, next: &mut u16, against: usize) -> Vec<crate::setup::CombatantSetup> {
        use crate::setup::{CombatantSetup, Equipped};
        let mut arrivals = Vec::new();
        for reinforcement in &self.reinforcements {
            let species_id = reinforcement.species;
            let species = &pack.species[species_id.index()];
            let count = if reinforcement.per_raiders == 0 { usize::from(reinforcement.count) } else { usize::from(reinforcement.count) * (against / usize::from(reinforcement.per_raiders)) };
            for _ in 0..count {
                let equipment = species.loadout.iter().map(|&equipment| { let def = &pack.equipment[equipment.index()]; Equipped {visor_open:false,part:None, slot: def.slot, equipment, integrity: def.integrity, quality: 1000, provenance: 0 } }).collect();
                arrivals.push(CombatantSetup {initial_life:None,stabilized_ticks:0,damage_origin:None,origins:Vec::new(),next_injury:0,
                    id: ActorId(*next), side, species: species_id, body: species.body, attributes: Vec::new(), build: Default::default(), equipment, consumables: Vec::new(), qualities: Vec::new(), injuries: Vec::new(),
                    start_shares: Vec::new(), start_gauges: Vec::new(), start_statuses: Vec::new(), order_scope:crate::setup::OrderScope::Side, orders: Vec::new(), company: None, bonds: Vec::new(), nerve: None, knowledge: Vec::new(), doctrine: species.doctrine, secondary_doctrine: species.secondary_doctrine, placement: Default::default(), leader: false, retreat_below: 0, potion_below: 0,
                });
                *next += 1;
            }
        }
        arrivals
    }
}

impl SpeciesDef {
    pub fn gauge_scale(&self, gauge: GaugeId) -> i32 { self.scales.iter().find(|(known, _)| *known == gauge).map_or(1000, |(_, scale)| *scale) }
}

impl BossBridge {
    /// The game layer's part in the fight. At each later phase's threshold the boss takes
    /// up that phase's way of fighting, its lasting status takes hold, and its company
    /// arrives on the boss's side with ids from `next` on. Everything here acts through
    /// the script, so the log records it as authored and not as anyone's doing.
    pub fn script(&self, pack: &BattlePack, boss: ActorId, side: SideId, next: u16, against: usize) -> Vec<crate::setup::ScriptStep> {
        use crate::expr::{Op, Predicate, Quantity};
        use crate::setup::{ScriptAction, ScriptStep, ScriptWhen};
        let mut steps = Vec::new();
        let mut arriving = next;
        for (index, phase) in self.phases.iter().enumerate().skip(1) {
            let when = || ScriptWhen::Once(boss, Predicate::And(vec![Predicate::Cmp(Quantity::GaugeShare(pack.core.vitality),Op::Gt,Quantity::Const(0)),Predicate::Cmp(Quantity::GaugeShare(pack.core.vitality), Op::Lt, Quantity::Const(phase.below))]));
            steps.push(ScriptStep { when: when(), action: ScriptAction::Doctrine(boss, phase.doctrine) });
            if let Some(equipment)=phase.draw {steps.push(ScriptStep {when:when(),action:ScriptAction::Effect(boss,Effect::Draw {equipment})});}
            if let Some(status) = phase.status { steps.push(ScriptStep { when: when(), action: ScriptAction::Effect(boss, Effect::ApplyStatus { status, ticks: 0, stacks: 1, who: Who::Target, scope:StatusScope::Body }) }); }
            let previous = self.phases[index - 1].ground;
            if previous != phase.ground {
                if let Some(ground) = previous { steps.push(ScriptStep { when: when(), action: ScriptAction::Effect(boss, Effect::Zone { state: pack.core.ground[ground.index()].expect("boss phase ground has a core binding"), present: false }) }); }
                if let Some(ground) = phase.ground { steps.push(ScriptStep { when: when(), action: ScriptAction::Effect(boss, Effect::Zone { state: pack.core.ground[ground.index()].expect("boss phase ground has a core binding"), present: true }) }); }
            }
            for actor in phase.arrivals(pack, side, &mut arriving, against) {
                steps.push(ScriptStep { when: when(), action: ScriptAction::Spawn(Box::new(actor)) });
            }
        }
        steps
    }
}

#[cfg(test)]
mod boss_bridge_tests {
    use super::*;

    #[test]
    fn later_phase_spawns_each_authored_species() {
        let mut pack=BattlePack::default();
        pack.species=vec![SpeciesDef::default(),SpeciesDef::default()];
        let bridge=BossBridge {phases:vec![
            BossPhase {below:1000,doctrine:DoctrineId(0),..Default::default()},
            BossPhase {below:500,doctrine:DoctrineId(0),reinforcements:vec![
                BossReinforcement {species:SpeciesId(0),count:2,per_raiders:0},
                BossReinforcement {species:SpeciesId(1),count:1,per_raiders:0},
            ],..Default::default()},
        ],..Default::default()};
        let script=bridge.script(&pack,ActorId(1),SideId(0),2,1);
        let arrivals:Vec<_>=script.iter().filter_map(|step|match &step.action {
            crate::setup::ScriptAction::Spawn(actor)=>Some((actor.species,actor.id)),
            _=>None,
        }).collect();
        assert_eq!(arrivals,[(SpeciesId(0),ActorId(2)),(SpeciesId(0),ActorId(3)),(SpeciesId(1),ActorId(4))]);
    }

    #[test]
    fn phase_ground_changes_are_scripted_in_battle_state() {
        let mut pack=BattlePack::default();
        pack.core.ground[crate::tempo::Ground::Soft.index()]=Some(7);
        let bridge=BossBridge {phases:vec![
            BossPhase {below:1000,doctrine:DoctrineId(0),..Default::default()},
            BossPhase {below:500,doctrine:DoctrineId(0),ground:Some(crate::tempo::Ground::Soft),..Default::default()},
            BossPhase {below:250,doctrine:DoctrineId(0),..Default::default()},
        ],..Default::default()};
        let script=bridge.script(&pack,ActorId(1),SideId(0),2,1);
        let terrain:Vec<_>=script.iter().filter_map(|step|match &step.action {
            crate::setup::ScriptAction::Effect(_,Effect::Zone {state,present})=>Some((*state,*present)),
            _=>None,
        }).collect();
        assert_eq!(terrain,[(7,true),(7,false)]);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct RetainWeights {
    /// Per death.
    pub death: u32,
    /// Per injury that will never mend.
    pub maimed: u32,
    /// Fought as part of a raid.
    pub raid: u32,
    /// Per rescue, abandonment, blow on an ally, mercy or surrender.
    pub social: u32,
}

/// Global rule numbers. They are authored, not constants, so a pack can retune the
/// margin ladder or the rate band without an engine change.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Rules {
    pub guild_scouts_watch:i32,
    pub guild_cover_share:i32,
    pub guild_rescue_upkeeps:u16,
    pub guild_discipline_strain_share:i32,
    pub guild_abandon_strain:i32,
    pub tempo_bond_share: i32,
    pub tempo_switch_delay: u32,
    pub tempo_switch_history_ticks: u32,
    pub tempo_switch_history_cap: u32,
    pub nerve_ticks_per_minute: u32,
    pub nerve_freeze_ticks: u32,
    pub nerve_berserk_ticks: u32,
    pub nerve_deed_ease: i32,
    pub nerve_held_ease: i32,
    pub nerve_pressed_strain: i32,
    pub nerve_routed_strain: i32,
    pub nerve_terrible_strain: i32,
    pub nerve_win_ease_share: i32,
    pub nerve_comeback_ease_share: i32,
    pub nerve_dreadful_strain: i32,
    pub nerve_dreadful_unknown_share: i32,
    pub tempo_heartened_retreat_share:i32,
    pub tempo_first_ticks: i32,
    pub tempo_experience_delay: i32,
    pub tempo_open_distance: i32,
    pub tempo_wooded_distance: i32,
    pub tempo_close_distance: i32,
    pub tempo_tide_pressing: i32,
    pub tempo_tide_surging: i32,
    pub tempo_fallen_leader_share: i32,
    pub tempo_fatigue_watch: i32,
    pub tempo_stress_watch: i32,
    pub tempo_surprise_stress: i32,
    pub tempo_heartened_stress: i32,
    pub tempo_winded_share: i32,
    pub tempo_hunting_watch: i32,
    pub tempo_arrayed_watch: i32,
    pub tempo_occupied_watch: i32,
    pub tempo_roused_watch: i32,
    pub tempo_waiting_stealth: i32,
    pub tempo_party_noise: i32,
    pub tempo_ground_obscurity: i32,
    pub tempo_soft_toll: i32,
    pub tempo_broken_flee: i32,
    pub tempo_high_guard: i32,
    pub tempo_notice_drop: i32,
    pub tempo_notice_ambush: i32,
    pub tempo_notice_blunder: i32,
    pub tempo_notice_spread: i32,
    pub tempo_surprise_ticks: i32,
    pub tempo_surprise_morale: i32,
    pub tempo_first_blood: i32,
    pub tempo_first_blood_personal_share: i32,
    pub tempo_telling_deed: i32,
    pub tempo_fell_deed: i32,
    pub tempo_part_deed: i32,
    pub tempo_guard_deed: i32,
    pub tempo_rescue_deed: i32,
    pub tempo_telling_share: i32,
    pub tempo_tide_step: i32,
    pub tempo_tide_bound: i32,
    pub tempo_tide_settle: i32,
    pub tempo_tide_drift: i32,
    pub tempo_heartened_share: i32,
    pub tempo_exultant_share: i32,
    pub tempo_second_wind_share: i32,
    pub tempo_cornered_share: i32,
    pub tempo_leader_deed_share: i32,
    pub tempo_underdog_deed_share: i32,
    pub tempo_favourite_deed_share: i32,
    pub tempo_witness_watch: i32,
    /// Extra friendly nerve per eligible companion, capped in permille.
    pub tempo_company_deed_share: i32,
    pub tempo_company_deed_cap: i32,
    /// Momentum shared with friendly witnesses of successful combat deeds.
    pub tempo_company_momentum: i32,
    pub tempo_first_quickness: i32,
    pub tempo_first_weight: i32,
    pub tempo_surprise_knowledge_share: i32,
    /// Ticks between a combatant's upkeep occurrences (regeneration, bleeding, periodic effects).
    pub upkeep_ticks: u32,
    /// Ordinary action-rate band, permille.
    pub rate_min: i32,
    pub rate_max: i32,
    /// Shortest recovery any action can have after scaling, ticks.
    pub recovery_floor: u32,
    /// Integrity a carried weapon loses each time a blow struck with it lands or is stopped.
    pub weapon_wear: i32,
    /// Share of its power and block a weapon with no integrity left still delivers, permille.
    pub worn_power: i32,
    /// Perception gained, when reading a cue, per time this same opponent was watched doing
    /// the same thing before, and the most times that count.
    /// Evasion a watcher gains against a blow they had timed to within `read_slack` ticks,
    /// and loses against one they had timed for some other moment.
    pub read_evasion: i32,
    pub misread_evasion: i32,
    pub read_slack: u32,
    /// Ticks a timing must have been held before the blow lands for either to apply: a
    /// quick cut read as it arrives is not a warning.
    pub read_lead: u32,
    pub pattern_read: i32,
    pub pattern_cap: i32,
    /// Times a habit must have been watched before it is expected.
    pub pattern_habit: u32,
    /// A blow counts as shrugged off when a body's own armor stopped at least this share of it, permille.
    pub resist_share: i32,
    /// Confidence that a kind of creature resists a channel, gained per blow seen shrugged off.
    pub resist_gain: u8,
    /// Whether an effect may hand a combatant an early decision.
    pub tempo_credits: bool,
    /// Largest absolute margin perturbation.
    pub margin_spread: i32,
    /// A margin in `-graze_band..0` grazes instead of missing.
    pub graze_band: i32,
    /// A margin at or above this is a precise hit.
    pub crit_margin: i32,
    /// Share of power a graze delivers, permille.
    pub graze_damage: i32,
    /// Multiplier on armor coverage against a precise hit, permille.
    pub crit_coverage: i32,
    /// How far an opening (staggered, helpless) lowers the precise-hit threshold.
    pub open_crit_shift: i32,
    /// Share of evasion kept while committed to startup / recovery, permille.
    pub evasion_startup: i32,
    pub evasion_recovery: i32,
    /// Called shot: weight multiplier for the aimed parts (permille) and accuracy cost.
    pub aim_focus: i32,
    pub aim_penalty: i32,
    /// Share of a part's capacity contribution kept at each condition, permille.
    pub capacity_wounded: i32,
    pub capacity_crippled: i32,
    /// Extra recovery ticks per point of stamina an action could not pay, permille.
    pub debt_ticks: i32,
    /// How many coarse bands other combatants' gauges are perceived in.
    pub health_bands: u8,
    /// Vitality share lost to pain per point of part damage that reached the body, by default.
    pub shock_per_damage: i32,
    /// Poise restored when a stagger ends, permille of maximum.
    pub poise_reset: i32,
    /// Upkeeps a downed combatant survives untreated when nothing else kills them first.
    pub downed_upkeeps: u16,
    /// Perception needed per telegraph specificity level.
    pub read_thresholds: Vec<i32>,
    /// Margin a fleeing combatant starts with against each pursuer.
    pub flee_edge: i32,
    /// Confidence (0..=255) at which a recalled fact is treated as known.
    pub known_confidence: u8,
    /// Base ticks before a combatant's first decision, scaled by its rate.
    pub opening_ticks: u32,
    /// Morale lost when an ally falls, when the leader falls, and when an ally flees.
    pub morale_ally_fell: i32,
    pub morale_leader_fell: i32,
    pub morale_ally_fled: i32,
    /// Morale lost per point of vitality share lost to one blow, permille.
    pub morale_hurt: i32,
    /// Momentum gained by landing a blow or guarding one, and lost by missing or being hit.
    pub momentum_gain: i32,
    pub momentum_loss: i32,
    /// Rage gained per point of vitality lost (permille) and when an ally falls.
    pub rage_hurt: i32,
    pub rage_ally_fell: i32,
    /// Stress gained per point of vitality share lost to one blow (permille) and when an ally falls.
    pub stress_hurt: i32,
    pub stress_ally_fell: i32,
    /// Depth multiplier for a precise hit when choosing the wound, permille.
    pub precise_depth: i32,
    /// Confidence gained each time a telegraph is watched through to its result.
    pub signature_gain: u8,
    /// Perception a fully known signature is worth when reading that technique.
    pub signature_read: i32,
    /// Ticks from first sight a watcher assumes a blow needs when it could not time it.
    pub unread_eta: u32,
    /// How far past a gauge threshold (permille of maximum) the gauge must return before a
    /// status the threshold holds is lifted, so a gauge hovering at the line does not flicker.
    pub threshold_slack: i32,
    /// Poise lost by a combatant driven against the edge of the field.
    pub collision_poise: i32,
    /// Vitality one enemy must have cost a combatant to count as one step of threat.
    pub threat_step: i32,
    /// Accuracy lost by a `ranged`-tagged ability when its target is engaged with the
    /// attacker, extra travel ticks per band of distance at launch, and accuracy lost
    /// by a `ranged` shot at a target on dim ground.
    pub ranged_engaged_penalty: i32,
    pub missile_travel_per_band: u32,
    pub missile_dim_penalty: i32,
}

/// Ids of the pack entries the engine itself gives meaning to. Optional ones switch a
/// subsystem off when absent, so a tiny pack needs only vitality and a rate.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Core {
    pub guild_standards:[Option<TagId>;8],
    pub dreadful:Option<TagId>,
    pub inspired_resolve:Option<StatusId>,
    pub experience:Option<AttributeId>,
    /// Narrow, soft, broken, dim, and high ground as environment-state IDs.
    pub ground:[Option<u8>;5],
    pub surprised: Option<StatusId>,
    pub heartened: Option<StatusId>,
    pub exultant: Option<StatusId>,
    pub cornered: Option<StatusId>,
    pub vitality: GaugeId,
    pub blood: Option<GaugeId>,
    pub stamina: Option<GaugeId>,
    pub shock: Option<GaugeId>,
    pub poise: Option<GaugeId>,
    pub morale: Option<GaugeId>,
    pub momentum: Option<GaugeId>,
    pub barrier: Option<GaugeId>,
    pub control: Option<GaugeId>,
    pub rage: Option<GaugeId>,
    pub stress: Option<GaugeId>,
    pub rate: StatId,
    pub accuracy: Option<StatId>,
    pub evasion: Option<StatId>,
    pub guard: Option<StatId>,
    pub power: Option<StatId>,
    pub perception: Option<StatId>,
    pub resolve: Option<StatId>,
    pub leadership: Option<StatId>,
    /// "This kind of creature shrugs off this channel": learned by watching blows stopped by a body's own armor.
    pub resists: Option<FactKey>,
    /// How hard a combatant is to run from or to run down, on the scale of `rate`. Flight
    /// compares it between the one leaving and each one that could follow; `rate` stands in
    /// when a pack names none.
    pub fleet: Option<StatId>,
    /// How sturdily built a combatant is against its species, permille: scales the
    /// integrity of every part. Read once, when the combatant enters.
    pub frame: Option<StatId>,
    pub wait: AbilityId,
    pub flee: Option<AbilityId>,
    pub surrender: Option<AbilityId>,
    pub tag_vital: Option<TagId>,
    pub tag_limb: Option<TagId>,
    pub tag_head: Option<TagId>,
    /// Carried by whoever has an untreated wound that is still bleeding.
    pub tag_bleeding: Option<TagId>,
    pub staggered: Option<StatusId>,
    pub downed: Option<StatusId>,
    pub shaken: Option<StatusId>,
    pub broken: Option<StatusId>,
    /// Held while a dropped weapon lies within reach of a hand that could wield it.
    pub disarmed: Option<StatusId>,
    /// Marks a downed combatant whose decline has been halted.
    pub stabilized: Option<StatusId>,
    pub grip: Option<CapacityId>,
    pub mobility: Option<CapacityId>,
    /// The fact kind that records how well a technique's telegraph is known.
    pub signature: Option<FactKey>,
    pub defeat: Option<FactKey>,
}

/// A derived stat: `clamp((base + Σ source × permille) × Π capacity share)`.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct StatDef {
    pub name: String,
    pub base: i32,
    pub terms: Vec<StatTerm>,
    /// Capacities whose share of the body's full value scales the stat.
    pub scale_by: Vec<CapacityId>,
    pub min: i32,
    pub max: i32,
    /// Size of one categorical stage, permille of the pre-stage value.
    pub stage_step: i32,
    /// Stages are clamped to `-stage_cap..=stage_cap`.
    pub stage_cap: i8,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StatTerm {
    pub source: StatSource,
    pub permille: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StatSource {
    Attribute(AttributeId),
    Stat(StatId),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ModKind {
    Flat,
    /// Categorical step; stages from every source sum and are then clamped.
    Stage,
    Permille,
}

/// One contribution to a stat. Modifiers that share a nonzero `category` do not stack:
/// only the largest magnitude applies.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Modifier {
    pub stat: StatId,
    pub kind: ModKind,
    pub amount: i32,
    pub category: u16,
    pub per_stack: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ChannelDef {
    pub name: String,
    /// Share of armor-absorbed damage that wears the armor, permille.
    pub ablation: i32,
    /// Share of armor-absorbed damage that still reaches vitality as blunt trauma, permille.
    pub transfer: i32,
    /// Poise damage per point of delivered force, permille.
    pub poise: i32,
    /// Accumulated part damage, permille of part integrity, at which this channel takes a
    /// severable part off (or ruins a part that cannot be severed).
    pub sever_at: i32,
    /// Pain per point of damage that reached the body, permille.
    pub shock: i32,
    pub elemental: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Visibility {
    /// Others perceive the gauge in coarse bands.
    #[default]
    Banded,
    /// Others never perceive it.
    Hidden,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct GaugeDef {
    pub name: String,
    /// Maximum: `max_base + max_stat`.
    pub max_base: i32,
    pub max_stat: Option<StatId>,
    /// Starting share of maximum, permille.
    pub start: i32,
    /// Change per upkeep (negative decays), and the share it drifts toward.
    pub regen: i32,
    pub regen_stat: Option<StatId>,
    pub rest: i32,
    pub visibility: Visibility,
    /// Carried out of the fight in `Carryover.gauges`.
    pub persistent: bool,
    pub thresholds: Vec<GaugeThreshold>,
}

/// While the gauge's share is on the stated side of `share`, the combatant has `status`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct GaugeThreshold {
    pub share: i32,
    pub below: bool,
    pub status: StatusId,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct BodyPlanDef {
    pub name: String,
    pub parts: Vec<PartDef>,
    /// Accumulated damage shares (permille of integrity) for each rung of the ladder.
    pub wounded_at: i32,
    pub crippled_at: i32,
    /// Full value of each capacity on an uninjured body.
    pub capacity_full: Vec<i32>,
    /// How many enemies this body can hold in engagement at once.
    pub engage: u8,
    /// Blood lost at each upkeep through the stump of every part cut off this body, until
    /// someone binds it; 0 for a body whose lost parts do not bleed so.
    pub stump_bleed: i32,
    /// The class of treatment that binds a stump.
    pub stump_treat: Option<TagId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum BodySide {
    #[default]
    Center,
    Left,
    Right,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PartDef {
    pub inherit_protection:bool,
    /// Material and physiology tags, independent of anatomical role.
    pub tissues: Vec<TagId>,
    /// Required redundant survival group; at least one member must remain.
    pub survival: Option<TagId>,
    /// Standing contact height: 0 low, 1 middle, 2 high.
    pub height: u8,
    pub name: String,
    /// The tag that names exactly this part, for called shots.
    pub name_tag: TagId,
    pub parent: Option<PartId>,
    pub weight: u16,
    pub integrity: i32,
    pub tags: Vec<TagId>,
    pub severable: bool,
    /// Share of damage to this part that vitality also loses, permille.
    pub vital_share: i32,
    pub capacities: Vec<(CapacityId, i32)>,
    /// Equipment slots mounted on this part.
    pub slots: Vec<EquipSlot>,
    pub side: BodySide,
    /// An independent action clock anchored on this part, if any.
    pub source: Option<u8>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct WoundDef {
    pub tissues: Vec<TagId>,
    /// Empty means all capacities of this part.
    pub impairs: Vec<CapacityId>,
    /// A destruction injury consumes this anatomical instance once.
    pub destroys: bool,
    pub name: String,
    pub channels: Vec<ChannelId>,
    /// Depth band: the blow's damage to the part as permille of part integrity.
    pub depth_min: i32,
    pub depth_max: i32,
    /// The part must carry every one of these tags.
    pub part_tags: Vec<TagId>,
    pub severity: u8,
    /// Blood lost per upkeep.
    pub bleed: i32,
    /// Upkeeps after which the bleeding stops by itself; 0 bleeds until treated.
    pub clots: u16,
    /// Share of the part's capacity contribution removed, permille.
    pub penalty: i32,
    pub shock: i32,
    pub permanent: bool,
    /// Days of rest before it mends; treatment is required when `needs_treatment`.
    pub heal_days: u16,
    pub needs_treatment: bool,
    /// Treatment classes that close or set it.
    pub treat_tags: Vec<TagId>,
    pub weight: u16,
    /// Counts as a fracture for crippling: the part cannot be better than crippled.
    pub cripples: bool,
}

/// A made part worn where a lost one was. It stands for the lost part and everything
/// that hung below it, and gives back only what it is built to give.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ProstheticDef {
    pub name: String,
    /// The lost part must carry every one of these tags.
    pub part_tags: Vec<TagId>,
    /// What it restores, as permille of what the natural part and all below it gave to
    /// each capacity. A capacity not listed is not restored.
    pub capacities: Vec<(CapacityId, i32)>,
    /// How much it takes before it is knocked off, permille of the natural part's integrity.
    pub integrity: i32,
    /// The world item this is the fighting form of.
    pub mirrors: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct FamilyDef {
    pub name: String,
    pub abilities: Vec<AbilityId>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum EquipKind {
    Weapon(WeaponDef),
    Armor(ArmorDef),
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct WeaponDef {
    pub family: FamilyId,
    pub power: i32,
    pub channel: ChannelId,
    /// Share of armor protection this weapon ignores, permille.
    pub penetration: i32,
    /// Farthest band distance it strikes at.
    pub reach: u8,
    pub hands: u8,
    /// Damage a block with this piece absorbs, and the stage it adds to guard.
    pub block: i32,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ArmorDef {
    pub occludes:Vec<TagId>,
    /// Parts carrying any of these tags are covered, each at the stated permille.
    pub covers: Vec<(TagId, i32)>,
    pub protection: Vec<(ChannelId, i32)>,
    /// Outer layers are struck first.
    pub layer: u8,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct EquipmentDef {
    pub name: String,
    pub slot: EquipSlot,
    pub kind: EquipKind,
    pub integrity: i32,
    /// Slows the wearer: subtracted from the action rate, permille.
    pub encumbrance: i32,
    pub abilities: Vec<AbilityId>,
    pub modifiers: Vec<Modifier>,
    pub tags: Vec<TagId>,
    /// Part of the body rather than something carried; never dropped, lost with its part.
    pub natural: bool,
    /// The world item kind this equipment stands for.
    pub mirrors: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ItemDef {
    pub name: String,
    pub ability: Option<AbilityId>,
    /// The world item kind this consumable stands for.
    pub mirrors: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum TargetKind {
    #[default]
    Enemy,
    Ally,
    Own,
    Zone,
}

/// What an ability is for, in terms the decision layer can score without knowing the
/// ability. Every ability carries at least one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum IntentKind {
    Damage,
    Control,
    Defense,
    Heal,
    Treat,
    Mobility,
    Escape,
    Support,
    Speech,
    Idle,
    Work,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct AbilityDef {
    pub delivery: Delivery,
    /// A body hit must contact a selected live part with this role.
    pub restricted: Option<PartTag>,
    /// Surface height crossed by this action; prone bodies expose all surfaces low.
    pub height: Option<u8>,
    pub name: String,
    pub tags: Vec<TagId>,
    pub intents: Vec<IntentKind>,
    pub costs: Vec<(GaugeId, i32)>,
    /// A cost the actor cannot pay becomes recovery debt instead of forbidding the action.
    pub overdraw: bool,
    pub startup: u32,
    /// Ticks the action stays active after resolving (a guard held, a channel).
    pub active: u32,
    pub recovery: u32,
    pub requires: Predicate,
    /// What must hold of the primary target for it to be a legal one.
    pub target_requires: Predicate,
    pub target: TargetKind,
    pub shape: Selector,
    /// Farthest band distance to the primary target; `None` takes the weapon's reach.
    pub reach: Option<u8>,
    pub effects: Vec<Effect>,
    pub telegraph: Vec<Telegraph>,
    pub interrupt: Interrupt,
    pub cooldown: u32,
    /// Uses per battle; 0 is unlimited.
    pub charges: u8,
    /// Hands the wielded weapon must occupy; 0 places no demand on grip.
    pub hands: u8,
    /// Minimum proficiency in the granting weapon family, permille.
    pub proficiency: i32,
    pub reaction: Option<Reaction>,
    /// May be aimed at a part.
    pub aimable: bool,
    pub stance: Option<StanceId>,
    /// Ammunition spent at launch: items that are not the ability itself.
    pub ammo: Vec<(ItemRef, i32)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Delivery {
    #[default]
    Contact,
    Projectile { travel_ticks: u32 },
    Sustained { interval_ticks: u32 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum StatusScope {
    #[default]
    Body,
    Contact,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Telegraph {
    /// Ticks after the action starts, before rate scaling.
    pub at: u32,
    pub cue: CueId,
    pub specificity: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Interrupt {
    /// A stagger during startup cancels the action.
    pub by_stagger: bool,
    /// Any damage that reaches the body during startup cancels it.
    pub by_damage: bool,
    pub refund: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum TriggerKind {
    /// The owner is about to be struck.
    Attacked,
    /// An ally the owner protects is about to be struck.
    AllyAttacked,
    /// An engaged enemy leaves the owner's reach.
    LeavesReach,
    /// An enemy within reach begins an action carrying the reaction's tag.
    ActionBegun,
    HitTaken,
    HitDealt,
    PartLost,
    Kill,
    AllyDown,
    Applied,
    Expired,
    /// The owner parried a blow.
    Parried,
}

/// A reaction is an ability that fires on a trigger instead of on its owner's clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Reaction {
    pub on: TriggerKind,
    /// Only actions carrying this tag set it off, when present.
    pub tag: Option<TagId>,
    /// Ticks added to the reactor's next ready time.
    pub delay: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Who {
    /// The combatant the effect is being applied to.
    Target,
    /// The combatant whose action or trigger produced the effect.
    Actor,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Power {
    /// The power of the weapon the ability was used with.
    Weapon,
    Fixed(i32),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DamageSpec {
    pub guard_damage:i32,
    /// Anatomy required for local follow-ups, independent of actor-level status rules.
    pub local_tags: Vec<TagId>,
    pub local_tissues:Vec<TagId>,
    pub on_contact: Vec<Effect>,
    pub on_guard: Vec<Effect>,
    pub on_miss: Vec<Effect>,
    pub power: Power,
    /// Share of the power delivered, permille.
    pub scale: i32,
    /// `None` takes the weapon's channel.
    pub channel: Option<ChannelId>,
    pub accuracy: i32,
    pub penetration: i32,
    /// Skips the margin ladder and every avoidance and guard layer (a burn, a poison tick).
    pub unavoidable: bool,
    pub on_hit: Vec<Effect>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MoveDir {
    Toward,
    Away,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Leave {
    Flee,
    Surrender,
}

/// The closed effect vocabulary. Abilities, statuses, items and scripts are all lists of these.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Effect {
    Strain { amount: i32, who: Who },
    Ease { amount: i32, who: Who },
    Switch,
    Cover { ticks: u32 },
    Damage(DamageSpec),
    /// Restores (positive) or drains (negative) a gauge; `share` reads the amount as permille of maximum.
    Gauge { gauge: GaugeId, amount: Quantity, share: bool, who: Who },
    /// Closes wounds and removes statuses that answer to the treatment class. Never restores a gauge.
    Treat { class: TagId, who: Who },
    ApplyStatus { status: StatusId, ticks: u32, stacks: u8, who: Who, scope: StatusScope },
    RemoveStatus { tag: TagId, who: Who },
    Wound { wound: WoundId, part: TagId },
    Sever { part: TagId },
    /// Moves the subject's next ready time: positive delays, negative advances.
    ShiftTime { ticks: i32, who: Who },
    /// The actor moves. A careful move gives up speed to deny engaged enemies their reaction.
    Move { dir: MoveDir, bands: u8, careful: bool },
    Push { bands: u8 },
    Pull { bands: u8 },
    Summon { species: SpeciesId, count: u8 },
    Reveal { fact: FactKey, value: i32 },
    Trigger { ability: AbilityId },
    If { when: Predicate, then: Vec<Effect>, otherwise: Vec<Effect> },
    Repeat { times: u8, effects: Vec<Effect> },
    /// The actor leaves the fight; engaged enemies get their reactions first.
    Leave(Leave),
    /// Halts a downed subject's decline without restoring fighting condition.
    Stabilize,
    /// The actor steps in front of blows aimed at the target while the status lasts.
    Protect { status: StatusId, ticks: u32 },
    /// Grants the target an immediate decision.
    Tempo,
    /// The actor takes a dropped weapon back up in whatever hand can still hold it.
    Rearm,
    /// Brings a stabilized, downed subject back to their feet with this much vitality.
    Rouse { vitality: i32 },
    /// Adds or clears an environment state on the ground where the target stands.
    Zone { state: u8, present: bool },
    /// The actor stows the weapon in hand and draws one it carries stowed.
    Swap,
    Draw {equipment:EquipmentId},
    Visor {open:bool},
    /// The target is given the actor's reading of every blow in flight the actor has read
    /// more sharply than they have. Words carry timing; they move nothing.
    Warn,
    /// The target hears what the actor is sure of about the enemies still fighting, and
    /// holds it as a briefing at this share of the actor's confidence, permille.
    Tell { share: i32 },
    /// A confident account of a witnessed decisive death, heard by nearby allies.
    ReportDefeat { share: i32 },
    /// A leader's word to the whole side: go for the target, or for a part when one is
    /// named. It replaces the earlier order of its kind; from anyone else it is only noise.
    Order { part: Option<PartTag> },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Stacking {
    /// Reapplying resets the duration.
    #[default]
    Refresh,
    /// Reapplying adds stacks up to the cap and resets the duration.
    Add,
    /// Reapplying keeps whichever instance ends later.
    Replace,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum GuardKind {
    Block,
    Parry,
}

/// A guard layer a status provides while it lasts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Defend {
    pub kind: GuardKind,
    /// Added to the guard score.
    pub bonus: i32,
    /// Stamina the guard costs per point of blocked force, permille.
    pub stamina: i32,
    /// Poise the guard costs per point of blocked force, permille: enough blocked blows break it.
    pub poise: i32,
}

/// How a status bends decisions rather than rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Bias {
    /// Only abilities with this intent may be chosen while any is legal.
    Compel(IntentKind),
    /// Abilities with this intent may not be chosen while anything else is legal.
    Forbid(IntentKind),
    /// Hostile abilities must target whoever applied the status while they can be reached.
    Fixate,
    /// Targets are chosen from both sides.
    Confuse,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct StatusDef {
    pub impairs: Vec<(CapacityId, i32)>,
    pub name: String,
    pub tags: Vec<TagId>,
    pub stacking: Stacking,
    pub max_stacks: u8,
    /// Default duration; 0 lasts until removed.
    pub duration: u32,
    pub modifiers: Vec<Modifier>,
    /// Cannot avoid, guard or react.
    pub helpless: bool,
    /// Cannot begin actions; a queued decision is pushed past the status.
    pub no_act: bool,
    pub no_move: bool,
    /// Abilities carrying any of these tags cannot be begun.
    pub seals: Vec<TagId>,
    pub defend: Option<Defend>,
    /// Effects applied to the bearer every `interval` ticks.
    pub interval: u32,
    pub periodic: Vec<Effect>,
    pub triggers: Vec<(TriggerKind, Vec<Effect>)>,
    /// A control effect: resisted by control protection and followed by immunity.
    pub control: bool,
    /// Ticks after it ends during which statuses sharing a control tag cannot be applied.
    pub immunity: u32,
    pub bias: Vec<Bias>,
    /// Treatment classes that remove it.
    pub treat_tags: Vec<TagId>,
    /// An opening: lowers the precise-hit threshold against the bearer.
    pub open: bool,
    /// Carried out of the fight in the bearer's carryover.
    pub lasting: bool,
    /// The world condition a person holding it walks into a fight with this status for.
    pub mirrors: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct StanceDef {
    pub name: String,
    pub modifiers: Vec<Modifier>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct CueDef {
    pub name: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct FactDef {
    pub name: String,
    /// How much an observation of the fact matters when memory is full.
    pub salience: u16,
    /// A fact that cannot be true of the same subject with the same value as this one.
    /// Being sure of either from one's own eyes discards the other held on someone's word.
    pub contradicts: Option<FactKey>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AbilityRef {
    Id(AbilityId),
    /// The first legal ability carrying the tag, in ascending id order.
    Tag(TagId),
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Rule {
    pub when: Predicate,
    pub ability: AbilityRef,
    pub target: Selector,
    pub aim: Option<PartTag>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct DoctrineDef {
    pub name: String,
    pub rules: Vec<Rule>,
    /// Weight per intent kind for the utility fallback, permille.
    pub utility: Vec<(IntentKind, i32)>,
    /// Default thresholds for combatants that bring none of their own: the vitality shares
    /// (permille) the `retreat-threshold` and `potion-threshold` quantities read. A
    /// doctrine acts on them only through its rules.
    pub retreat_below: i32,
    pub potion_below: i32,
    /// How much the actor discounts danger to itself, permille (1000 ignores it).
    pub boldness: i32,
    /// Accepts an enemy's surrender instead of pressing the attack.
    pub mercy: bool,
    /// Prefers the target its allies are already attacking.
    pub focus: bool,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SpeciesDef {
    /// True defeat changes the encounter even without attribution or witnesses.
    pub decisive: bool,
    pub commander: bool,
    /// Multiplier of normal strike force after derived combat power. Ongoing
    /// unavoidable harm uses its authored amount independently of the striker.
    pub damage_scale: i32,
    /// Intrinsic stat adjustments apply to every combatant of this species,
    /// independently of carried equipment or controller choices.
    pub modifiers: Vec<Modifier>,
    pub watch:i32,
    pub stealth:i32,
    pub nerve: crate::tempo::NerveProfile,
    pub name: String,
    pub body: BodyPlanId,
    pub attributes: Vec<i32>,
    pub gauges: Vec<GaugeId>,
    pub equipment: Vec<EquipmentId>,
    pub abilities: Vec<AbilityId>,
    pub doctrine: DoctrineId,
    pub secondary_doctrine: Option<DoctrineId>,
    pub tags: Vec<TagId>,
    /// Falls unconscious at zero vitality instead of dying.
    pub downed: bool,
    /// How sturdy this kind's parts are next to the body plan's authored integrity, permille.
    pub bulk: i32,
    /// Names of the body's independent action clocks; one unnamed clock when empty.
    pub sources: Vec<String>,
    /// How much more of a gauge this kind of body holds than its stats alone give, permille.
    /// A body many times a person's size takes that many times as much to bleed out, to
    /// stun and to stagger: that, and nothing categorical, is what makes it hard to stop.
    pub scales: Vec<(GaugeId, i32)>,
    /// The world monster this species stands for.
    pub mirrors: Option<String>,
    /// Carried gear a member of the species brings when whoever builds the fight says nothing else.
    pub loadout: Vec<EquipmentId>,
}

impl Default for SpeciesDef {
    fn default()->Self {Self {decisive:false,commander:false,damage_scale:i32::from(a2_base::Permille::ONE.get()),modifiers:Vec::new(),watch:0,stealth:0,nerve:Default::default(),name:String::new(),body:BodyPlanId(0),attributes:Vec::new(),gauges:Vec::new(),equipment:Vec::new(),abilities:Vec::new(),doctrine:DoctrineId(0),secondary_doctrine:None,tags:Vec::new(),downed:false,bulk:0,sources:Vec::new(),scales:Vec::new(),mirrors:None,loadout:Vec::new()}}
}

/// A rare prefix applied when an encounter is spawned: scaled strength, an extra
/// move, a status, and commander for a pack leader. Data, not code.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct VariantDef {
    pub name: String,
    pub prefix: String,
    /// Permille chance per spawn draw.
    pub chance: i32,
    /// Attribute and gauge scales, permille.
    pub attribute_scales: Vec<(AttributeId, i32)>,
    pub gauge_scales: Vec<(GaugeId, i32)>,
    pub status: Option<(StatusId, u8)>,
    pub ability: Option<AbilityId>,
    pub commander: bool,
}

impl BattlePack {
    /// Applies a variant to a combatant setup: scales attributes from the species base,
    /// adds the variant status and ability, and makes a commander the side's leader.
    pub fn apply_variant(&self, setup: &mut crate::setup::CombatantSetup, variant: &VariantDef) {
        let species = &self.species[setup.species.index()];
        for &(attr, scale) in &variant.attribute_scales {
            let base = setup.attributes.iter().find(|(id, _)| *id == attr).map(|(_, value)| *value).unwrap_or_else(|| species.attributes.get(usize::from(attr.0)).copied().unwrap_or(1000));
            let scaled = crate::num::pm(base, scale);
            if let Some(entry) = setup.attributes.iter_mut().find(|(id, _)| *id == attr) { entry.1 = scaled; } else { setup.attributes.push((attr, scaled)); }
        }
        if let Some((status, stacks)) = variant.status {
            if !setup.start_statuses.iter().any(|(id, _)| *id == status) { setup.start_statuses.push((status, stacks)); }
        }
        if let Some(ability) = variant.ability {
            if !setup.build.abilities.contains(&ability) { setup.build.abilities.push(ability); }
        }
        if variant.commander { setup.leader = true; }
    }
}

/// Something a person has made their own beyond what their weapon teaches everyone. A
/// node is held at a level from 1 to `levels`; what it gives applies only while its
/// holder has a weapon of `requires_family` in hand, when it names one.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SpecNodeDef {
    pub name: String,
    /// Techniques the holder gains. Under `requires_family` they are used through the
    /// carried weapon of that family, and someone carrying none does not gain them.
    pub abilities: Vec<AbilityId>,
    /// Stat modifiers. One marked `per_stack` counts once per level held.
    pub modifiers: Vec<Modifier>,
    /// Changes to the holder's own use of techniques carrying a tag.
    pub tunes: Vec<Tune>,
    pub requires_family: Option<FamilyId>,
    /// The highest level the node can be held at; at least 1.
    pub levels: u8,
}

/// What of a technique a node changes for its holder.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Tuned {
    /// Added to the accuracy of a blow struck with the technique.
    Accuracy,
    /// Added to the share of power a blow struck with the technique delivers, permille.
    Power,
    /// Added to the guard score while the technique is held.
    Guard,
    /// Added to evasion while the technique is held.
    Evasion,
    /// Added to what a guard held with the technique costs its holder in stamina and
    /// poise per point stopped, permille of the authored price.
    Toll,
    /// Added to the technique's startup, permille of the authored ticks.
    Startup,
    /// Added to what the technique restores and to how long what it puts on lasts,
    /// permille: the same measure by which a better-made remedy does more.
    Care,
}

/// One change a node makes to its holder's use of the techniques carrying `tag`. A
/// technique nobody holds under that tag leaves the node doing nothing.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Tune {
    pub tag: TagId,
    /// What must hold of the holder at the moment of use for the change to apply.
    pub when: Predicate,
    pub what: Tuned,
    pub amount: i32,
    /// Counts once per level held, not once.
    pub per_level: bool,
}

/// An environment state a zone can carry (wet, oil, burning, smoke).
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ZoneTagDef {
    pub name: String,
    /// Applied to anyone who acts while standing in the zone.
    pub status: Option<StatusId>,
}

/// One row of the environment reaction table: a channel meeting a zone state.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct EnvReactionDef {
    pub state: u8,
    pub channel: ChannelId,
    pub becomes: Option<u8>,
    pub effects: Vec<Effect>,
}

#[derive(Debug)]
pub enum LoadError {
    Magic,
    Format { found: u32, expected: u32 },
    Decode(postcard::Error),
    Limit(a2_base::decode::LimitExceeded),
    TrailingBytes { remaining: usize },
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LoadError::Magic => write!(f, "not the expected pack kind (bad magic)"),
            LoadError::Format { found, expected } => write!(f, "pack format {found}, expected {expected}"),
            LoadError::Limit(error) => write!(f, "pack decode limit: {error}"),
            LoadError::TrailingBytes { remaining } => write!(f, "pack has {remaining} trailing bytes"),
            LoadError::Decode(e) => write!(f, "pack decode error: {e}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Frames a serialized value with a magic and a little-endian format number, checked
/// before decoding so a layout change is a clear error instead of garbage.
pub fn frame<T: Serialize>(magic: [u8; 4], format: u32, value: &T) -> Vec<u8> {
    let mut bytes = Vec::from(magic);
    bytes.extend_from_slice(&format.to_le_bytes());
    bytes.extend(postcard::to_allocvec(value).expect("pack types serialize"));
    bytes
}

pub fn unframe<'a, T: Deserialize<'a>>(magic: [u8; 4], format: u32, bytes: &'a [u8]) -> Result<T, LoadError> {
    unframe_bounded(magic, format, bytes, &mut a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED))
}

pub fn unframe_bounded<'a, T: Deserialize<'a>>(magic: [u8; 4], format: u32, bytes: &'a [u8], budget: &mut a2_base::decode::DecodeBudget) -> Result<T, LoadError> {
    if bytes.len() < 8 || bytes[..4] != magic { return Err(LoadError::Magic); }
    let found = u32::from_le_bytes(bytes[4..8].try_into().expect("four bytes"));
    if found != format { return Err(LoadError::Format { found, expected: format }); }
    let mut decoder = postcard::Deserializer::from_bytes(&bytes[8..]);
    let value = a2_base::decode::bounded(&mut decoder, budget).map_err(|error| match budget.failure() {
        Some(limit) => LoadError::Limit(limit),
        None => LoadError::Decode(error),
    })?;
    let remaining = decoder.finalize().map_err(LoadError::Decode)?;
    if !remaining.is_empty() { return Err(LoadError::TrailingBytes { remaining: remaining.len() }); }
    Ok(value)
}

impl BattlePack {
    pub fn to_bytes(&self) -> Vec<u8> { frame(BATTLE_PACK_MAGIC, BATTLE_PACK_FORMAT, self) }
    pub fn from_bytes(bytes: &[u8]) -> Result<BattlePack, LoadError> {
        Self::from_bytes_bounded(bytes, &mut a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED))
    }
    /// Decodes one complete pack while charging the caller's shared allocation budget.
    /// Execution requires separate runtime validation against the full pack set.
    pub fn from_bytes_bounded(bytes: &[u8], budget: &mut a2_base::decode::DecodeBudget) -> Result<BattlePack, LoadError> {
        unframe_bounded(BATTLE_PACK_MAGIC, BATTLE_PACK_FORMAT, bytes, budget)
    }
    /// Identifies the rules a battle was fought under.
    pub fn fingerprint(&self) -> [u8; 32] { *blake3::hash(&self.to_bytes()).as_bytes() }

    pub fn tag(&self, name: &str) -> Option<TagId> {
        self.tags.iter().position(|tag| tag == name).map(|index| TagId(index as u16))
    }
}

#[cfg(test)]
mod strict_decode_tests {
    use super::*;
    fn small_budget() -> a2_base::decode::DecodeBudget {
        a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits { max_container_items: 4, max_total_items: 32, max_string_bytes: 32, max_depth: 8 })
    }

    #[test]
    fn boss_phase_layout_rejects_format_17_and_roundtrips_format_24() {
        let mut old = Vec::from(BATTLE_PACK_MAGIC);
        old.extend_from_slice(&17u32.to_le_bytes());
        old.push(0xff);
        assert!(matches!(BattlePack::from_bytes(&old), Err(LoadError::Format { found: 17, expected: 24 })));

        let mut pack = BattlePack::default();
        pack.bridge = Some(BridgeDef {
            player_species: SpeciesId(0),
            player_doctrine: DoctrineId(0),
            attributes: Vec::new(),
            proficiency: 0,
            searching: None,
            untried: None,
            use_gain: 0,
            flee_share: 0,
            fatigue_stamina: 0,
            wear: 0,
            stress_fade: 0,
            untreated_heal: 0,
            convalesce: 0,
            convalesce_stress: 0,
            stress_shaken: 0,
            shaken_retreat: 0,
            repair_base: 0,
            repair_skill: 0,
            repair_npc: 0,
            loot_claim: 0,
            retained_fights: 0,
            retain: RetainWeights::default(),
            bosses: vec![BossBridge {
                phases: vec![BossPhase {
                    below: 500,
                    reinforcements: vec![BossReinforcement {
                        species: SpeciesId(0),
                        count: 2,
                        per_raiders: 3,
                    }],
                    ground: Some(crate::tempo::Ground::Soft),
                    ..Default::default()
                }],
                ..Default::default()
            }],
        });
        let bytes = pack.to_bytes();
        assert_eq!(BattlePack::from_bytes(&bytes).unwrap(), pack);
    }

    #[test]
    fn trailing_pack_bytes_are_rejected() {
        let pack = BattlePack::default();
        let mut bytes = pack.to_bytes();
        bytes.push(0);
        assert!(matches!(BattlePack::from_bytes(&bytes), Err(LoadError::TrailingBytes { remaining: 1 })));
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(matches!(BattlePack::from_bytes_bounded(&bytes, &mut budget), Err(LoadError::TrailingBytes { remaining: 1 })));
    }
    #[test]
    fn tiny_encoding_cannot_expand_into_huge_zero_sized_collection() {
        let bytes = frame(*b"TEST", 1, &vec![(); 100_000]);
        assert!(bytes.len() < 16);
        let mut budget = small_budget();
        assert!(matches!(unframe_bounded::<Vec<()>>(*b"TEST", 1, &bytes, &mut budget), Err(LoadError::Limit(_))));
    }

    #[test]
    fn nested_map_collection_is_bounded() {
        let mut value = std::collections::BTreeMap::new();
        value.insert((), vec![(); 100_000]);
        let bytes = frame(*b"TEST", 1, &value);
        assert!(bytes.len() < 16);
        let mut budget = small_budget();
        assert!(matches!(unframe_bounded::<std::collections::BTreeMap<(), Vec<()>>>(*b"TEST", 1, &bytes, &mut budget), Err(LoadError::Limit(_))));
    }

    fn decode<T: serde::de::DeserializeOwned>(value: &impl Serialize, limits: a2_base::decode::DecodeLimits) -> (Result<T, LoadError>, a2_base::decode::DecodeBudget) {
        let bytes = frame(*b"TEST", 1, value);
        let mut budget = a2_base::decode::DecodeBudget::new(limits);
        let result = unframe_bounded(*b"TEST", 1, &bytes, &mut budget);
        (result, budget)
    }

    #[test]
    fn exact_sequence_and_map_limits_allow_the_final_none() {
        use a2_base::decode::DecodeLimits;
        let limits = DecodeLimits { max_container_items: 2, max_total_items: 2, max_string_bytes: 0, max_depth: 2 };
        let (result, budget) = decode::<Vec<()>>(&vec![(); 2], limits);
        assert_eq!(result.unwrap(), vec![(); 2]);
        assert_eq!(budget.total_items(), 2);
        let map = std::collections::BTreeMap::from([(1u8, ()), (2, ())]);
        let (result, budget) = decode::<std::collections::BTreeMap<u8, ()>>(&map, limits);
        assert_eq!(result.unwrap(), map);
        assert_eq!(budget.total_items(), 2);
        let empty = Vec::<()>::new();
        let (result, _) = decode::<Vec<()>>(&empty, DecodeLimits { max_container_items: 0, max_total_items: 0, ..limits });
        assert_eq!(result.unwrap(), empty);
    }

    #[test]
    fn nested_containers_share_total_item_budget() {
        use a2_base::decode::{DecodeLimits, LimitKind};
        let value = vec![vec![(), ()], vec![()]];
        let limits = DecodeLimits { max_container_items: 2, max_total_items: 5, max_string_bytes: 0, max_depth: 3 };
        assert_eq!(decode::<Vec<Vec<()>>>(&value, limits).0.unwrap(), value);
        let (result, budget) = decode::<Vec<Vec<()>>>(&value, DecodeLimits { max_total_items: 4, ..limits });
        assert!(matches!(result, Err(LoadError::Limit(limit)) if limit.kind == LimitKind::TotalItems));
        assert_eq!(budget.total_items(), 4);
    }

    #[test]
    fn text_bytes_are_aggregate_utf8_bytes() {
        use a2_base::decode::{DecodeLimits, LimitKind};
        let value = vec!["é".to_string(), "abc".to_string()];
        let limits = DecodeLimits { max_container_items: 2, max_total_items: 2, max_string_bytes: 5, max_depth: 2 };
        let (result, budget) = decode::<Vec<String>>(&value, limits);
        assert_eq!(result.unwrap(), value);
        assert_eq!(budget.string_bytes(), 5);
        let (result, budget) = decode::<Vec<String>>(&value, DecodeLimits { max_string_bytes: 4, ..limits });
        assert!(matches!(result, Err(LoadError::Limit(limit)) if limit.kind == LimitKind::StringBytes));
        assert_eq!(budget.string_bytes(), 2);
    }

    #[test]
    fn budget_spans_payloads_and_preserves_first_failure() {
        use a2_base::decode::{DecodeBudget, DecodeLimits, LimitKind};
        let bytes = frame(*b"TEST", 1, &vec![()]);
        let mut budget = DecodeBudget::new(DecodeLimits { max_container_items: 1, max_total_items: 1, max_string_bytes: 0, max_depth: 2 });
        assert!(unframe_bounded::<Vec<()>>(*b"TEST", 1, &bytes, &mut budget).is_ok());
        assert!(matches!(unframe_bounded::<Vec<()>>(*b"TEST", 1, &bytes, &mut budget), Err(LoadError::Limit(limit)) if limit.kind == LimitKind::TotalItems));
        let failure = budget.failure().unwrap();
        let bytes = frame(*b"TEST", 1, &"other".to_string());
        assert!(matches!(unframe_bounded::<String>(*b"TEST", 1, &bytes, &mut budget), Err(LoadError::Limit(limit)) if limit == failure));
        assert_eq!(budget.failure(), Some(failure));
    }

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Newtype(Vec<String>);
    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    enum Wrapped {
        Unit,
        Newtype(Option<Newtype>),
        Tuple(Vec<String>, u8),
        Struct { values: Vec<String> },
    }

    #[test]
    fn options_newtypes_and_every_enum_variant_keep_the_budget() {
        use a2_base::decode::{DecodeLimits, LimitKind};
        let limits = DecodeLimits { max_container_items: 8, max_total_items: 16, max_string_bytes: 3, max_depth: 8 };
        for value in [Wrapped::Unit, Wrapped::Newtype(Some(Newtype(vec!["abc".into()]))), Wrapped::Tuple(vec!["abc".into()], 0), Wrapped::Struct { values: vec!["abc".into()] }] {
            assert_eq!(decode::<Wrapped>(&value, limits).0.unwrap(), value);
            if value != Wrapped::Unit {
                assert!(matches!(decode::<Wrapped>(&value, DecodeLimits { max_string_bytes: 2, ..limits }).0, Err(LoadError::Limit(limit)) if limit.kind == LimitKind::StringBytes));
            }
        }
        let value = Wrapped::Newtype(Some(Newtype(vec!["abc".into()])));
        assert!(matches!(decode::<Wrapped>(&value, DecodeLimits { max_depth: 3, ..limits }).0, Err(LoadError::Limit(limit)) if limit.kind == LimitKind::Depth));
    }

    #[test]
    fn deeply_nested_empty_containers_are_bounded() {
        use a2_base::decode::{DecodeLimits, LimitKind};
        let value = vec![vec![Vec::<()>::new()]];
        let limits = DecodeLimits { max_container_items: 1, max_total_items: 2, max_string_bytes: 0, max_depth: 3 };
        assert_eq!(decode::<Vec<Vec<Vec<()>>>>(&value, limits).0.unwrap(), value);
        assert!(matches!(decode::<Vec<Vec<Vec<()>>>>(&value, DecodeLimits { max_depth: 2, ..limits }).0, Err(LoadError::Limit(limit)) if limit.kind == LimitKind::Depth));
    }

    #[test]
    fn malformed_encoding_and_trailing_data_have_distinct_errors() {
        let mut bytes = Vec::from(*b"TEST");
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.push(0x80);
        assert!(matches!(unframe_bounded::<Vec<()>>(*b"TEST", 1, &bytes, &mut small_budget()), Err(LoadError::Decode(_))));
        let mut bytes = frame(*b"TEST", 1, &vec![()]);
        bytes.extend_from_slice(&[0, 1]);
        assert!(matches!(unframe_bounded::<Vec<()>>(*b"TEST", 1, &bytes, &mut small_budget()), Err(LoadError::TrailingBytes { remaining: 2 })));
    }

    #[test]
    fn bounded_pack_decoding_enforces_limits() {
        let bytes = BattlePack::default().to_bytes();
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(BattlePack::from_bytes_bounded(&bytes, &mut budget).is_ok());
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits { max_depth: 0, ..a2_base::decode::DecodeLimits::UNLIMITED });
        assert!(matches!(BattlePack::from_bytes_bounded(&bytes, &mut budget), Err(LoadError::Limit(limit)) if limit.kind == a2_base::decode::LimitKind::Depth));
    }

    struct HintlessSequence;
    impl<'de> Deserialize<'de> for HintlessSequence {
        fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
            struct Check;
            impl<'de> serde::de::Visitor<'de> for Check {
                type Value = HintlessSequence;
                fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str("a sequence") }
                fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
                    assert_eq!(access.size_hint(), None);
                    while access.next_element::<()>()?.is_some() {}
                    Ok(HintlessSequence)
                }
            }
            decoder.deserialize_seq(Check)
        }
    }
    struct HintlessMap;
    impl<'de> Deserialize<'de> for HintlessMap {
        fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
            struct Check;
            impl<'de> serde::de::Visitor<'de> for Check {
                type Value = HintlessMap;
                fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str("a map") }
                fn visit_map<A: serde::de::MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
                    assert_eq!(access.size_hint(), None);
                    while access.next_entry::<u8, HintlessSequence>()?.is_some() {}
                    Ok(HintlessMap)
                }
            }
            decoder.deserialize_map(Check)
        }
    }
    #[test]
    fn nested_sequence_and_map_allocation_hints_are_suppressed() {
        let value = std::collections::BTreeMap::from([(1u8, vec![(); 2])]);
        assert!(decode::<HintlessMap>(&value, a2_base::decode::DecodeLimits::UNLIMITED).0.is_ok());
    }

    struct NoOwnedText;
    impl<'de> Deserialize<'de> for NoOwnedText {
        fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
            struct Construct;
            impl<'de> serde::de::Visitor<'de> for Construct {
                type Value = NoOwnedText;
                fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str("owned text") }
                fn visit_str<E: serde::de::Error>(self, _: &str) -> Result<Self::Value, E> {
                    panic!("owned destination must not be constructed after a byte limit");
                }
            }
            decoder.deserialize_string(Construct)
        }
    }

    #[test]
    fn byte_limit_precedes_owned_text_construction() {
        use a2_base::decode::{DecodeLimits, LimitKind};
        let limits = DecodeLimits { max_string_bytes: 2, ..DecodeLimits::UNLIMITED };
        assert!(matches!(decode::<NoOwnedText>(&"abc", limits).0, Err(LoadError::Limit(limit)) if limit.kind == LimitKind::StringBytes));
    }

}
