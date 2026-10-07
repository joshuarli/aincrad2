//! The closed vocabulary authored content composes: typed quantities, predicates and
//! selectors. There is no scripting; adding a variant here is an engine change.
//!
//! Each is evaluated through a [`Lens`], which is either truth (rules: requirements,
//! conditional effects) or a combatant's perception (decisions). The same authored
//! expression therefore means "what is" to the resolver and "what I can tell" to a mind.

use serde::{Deserialize, Serialize};

use crate::ids::*;

/// Moments a combatant keeps the time of, for `ticks-since`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Moment {
    HitTaken,
    HitDealt,
    Missed,
    Guarded,
    Acted,
    Wounded,
    AllyFell,
    BattleStart,
}
pub const MOMENTS: usize = 8;

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Quantity {
    Const(i32),
    Stat(StatId),
    Gauge(GaugeId),
    /// Permille of maximum.
    GaugeShare(GaugeId),
    StatusStacks(StatusId),
    /// Worst condition among parts carrying the tag: 0 sound, 1 wounded, 2 crippled, 3 gone.
    PartCondition(TagId),
    /// Lowest remaining integrity share among parts carrying the tag, permille.
    PartIntegrityShare(TagId),
    /// Permille of the body's full capacity.
    Capacity(CapacityId),
    Count(Box<Selector>),
    TicksSince(Moment),
    /// 0..=255; 0 when the fact is not recalled.
    KnownConfidence(FactKey),
    /// Ticks until the earliest hostile action the subject has seen coming lands; a
    /// large number when it sees none.
    ThreatEta,
    /// Reads the acting combatant instead of the subject (inside an effect the subject is the target).
    OfActor(Box<Quantity>),
    /// Proficiency with the weapon family in hand, permille.
    Proficiency,
    /// The vitality share below which this combatant means to leave, permille; 0 never.
    RetreatThreshold,
    /// The vitality share below which this combatant means to drink, permille; 0 never.
    PotionThreshold,
    /// How much the subject has hurt whoever is asking, in coarse steps. Only meaningful of
    /// someone a mind perceives; truth reads it as 0.
    Threat,
    /// Band distance from whoever is asking to the subject.
    Distance,
    /// How specifically the subject has read the sharpest hostile action coming at it:
    /// 0 nothing seen, 1 that something is coming, 2 when, 3 what.
    ThreatRead,
    /// The same reading of the sharpest hostile action the subject has seen coming at
    /// someone else: what there is to warn a companion of.
    WatchedRead,
    /// The run of play from the subject's own side.
    Tide,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Op { Lt, Le, Eq, Ge, Gt }

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Predicate {
    #[default]
    True,
    Cmp(Quantity, Op, Quantity),
    /// The subject carries the tag through its species, a status or its equipment.
    HasTag(TagId),
    Not(Box<Predicate>),
    And(Vec<Predicate>),
    Or(Vec<Predicate>),
    Known(FactKey),
    /// A part carrying the tag (any part when `None`) has no working armor over it.
    /// Asked of a mind, it is about the enemies it perceives.
    Exposed(Option<TagId>),
    /// An enemy stands within this many bands.
    InRange(u8),
    AbilityReady(AbilityId),
    /// An enemy within this many bands is open, helpless, or recovering from its own action.
    Opening(u8),
    /// The subject holds the fact with this value, surely enough to act on it. Asked of a
    /// mind, the fact is about the kind of thing it is weighing or, weighing nobody, facing.
    Believes(FactKey, i32),
    /// The subject has watched an enemy still fighting do the same tagged thing often
    /// enough to expect it again.
    Expects(TagId),
    /// The subject leads its side.
    Leads,
    /// A standing companion visibly has shaken or broken morale.
    AllyShaken,
    AwaitingSwitch,
    SwitchOpening,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Selector {
    Own,
    Ally,
    /// A single enemy; with nothing else to go on, the lowest id.
    #[default]
    Enemy,
    Allies,
    Enemies,
    Lowest(Quantity),
    Highest(Quantity),
    Nearest,
    /// An enemy with such a part exposed (any part when `None`); the choice also aims at it.
    Part(Option<TagId>),
    /// Everyone on the primary target's side in that formation slot.
    Row(u8),
    /// Everyone standing in the primary target's band.
    Lane(u8),
    /// The primary target's band and this many bands beyond it.
    Cone(u8),
    /// Everyone standing between the actor and the primary target, and the target.
    Line,
    /// The primary target, then up to this many nearest others, hopping band to band.
    Chain(u8),
    Zone(ZoneId),
}

/// What an expression can read about its subject.
pub trait Lens {
    fn stat(&self, stat: StatId) -> i32;
    /// `(current, maximum)`.
    fn gauge(&self, gauge: GaugeId) -> (i32, i32);
    fn status_stacks(&self, status: StatusId) -> i32;
    fn part_condition(&self, tag: TagId) -> i32;
    fn part_integrity_share(&self, tag: TagId) -> i32;
    fn capacity(&self, capacity: CapacityId) -> i32;
    fn count(&self, selector: &Selector) -> i32;
    fn ticks_since(&self, moment: Moment) -> i32;
    fn known_confidence(&self, fact: FactKey) -> i32;
    fn threat_eta(&self) -> i32;
    fn proficiency(&self) -> i32;
    /// `(retreat, potion)` thresholds the subject carries.
    fn thresholds(&self) -> (i32, i32);
    /// `(threat, distance)` of the subject as the one asking perceives it.
    fn regard(&self) -> (i32, i32);
    fn has_tag(&self, tag: TagId) -> bool;
    fn exposed(&self, tag: Option<TagId>) -> bool;
    fn in_range(&self, bands: u8) -> bool;
    fn ability_ready(&self, ability: AbilityId) -> bool;
    fn opening(&self, bands: u8) -> bool;
    fn known_threshold(&self) -> i32;
    fn threat_read(&self) -> i32;
    fn believes(&self, fact: FactKey, value: i32) -> bool;
    fn expects(&self, tag: TagId) -> bool;
    fn watched_read(&self) -> i32;
    fn leads(&self) -> bool;
    fn ally_shaken(&self) -> bool;
    fn awaiting_switch(&self) -> bool;
    fn switch_opening(&self) -> bool;
    fn tide(&self) -> i32;
    /// Evaluates a quantity against the acting combatant.
    fn of_actor(&self, quantity: &Quantity) -> i32;
}

/// Stands in for "never" in tick quantities without risking overflow in comparisons.
pub const FAR: i32 = 1_000_000;

pub fn quantity(q: &Quantity, lens: &dyn Lens) -> i32 {
    match q {
        Quantity::Const(value) => *value,
        Quantity::Tide => lens.tide(),
        Quantity::Stat(stat) => lens.stat(*stat),
        Quantity::Gauge(gauge) => lens.gauge(*gauge).0,
        Quantity::GaugeShare(gauge) => { let (cur, max) = lens.gauge(*gauge); crate::num::share(cur, max) }
        Quantity::StatusStacks(status) => lens.status_stacks(*status),
        Quantity::PartCondition(tag) => lens.part_condition(*tag),
        Quantity::PartIntegrityShare(tag) => lens.part_integrity_share(*tag),
        Quantity::Capacity(capacity) => lens.capacity(*capacity),
        Quantity::Count(selector) => lens.count(selector),
        Quantity::TicksSince(moment) => lens.ticks_since(*moment),
        Quantity::KnownConfidence(fact) => lens.known_confidence(*fact),
        Quantity::ThreatEta => lens.threat_eta(),
        Quantity::OfActor(inner) => lens.of_actor(inner),
        Quantity::Proficiency => lens.proficiency(),
        Quantity::RetreatThreshold => lens.thresholds().0,
        Quantity::PotionThreshold => lens.thresholds().1,
        Quantity::Threat => lens.regard().0,
        Quantity::Distance => lens.regard().1,
        Quantity::ThreatRead => lens.threat_read(),
        Quantity::WatchedRead => lens.watched_read(),
    }
}

pub fn holds(p: &Predicate, lens: &dyn Lens) -> bool {
    match p {
        Predicate::True => true,
        Predicate::Cmp(a, op, b) => {
            let (a, b) = (quantity(a, lens), quantity(b, lens));
            match op { Op::Lt => a < b, Op::Le => a <= b, Op::Eq => a == b, Op::Ge => a >= b, Op::Gt => a > b }
        }
        Predicate::HasTag(tag) => lens.has_tag(*tag),
        Predicate::Not(inner) => !holds(inner, lens),
        Predicate::And(all) => all.iter().all(|p| holds(p, lens)),
        Predicate::Or(any) => any.iter().any(|p| holds(p, lens)),
        Predicate::Known(fact) => lens.known_confidence(*fact) >= lens.known_threshold(),
        Predicate::Exposed(tag) => lens.exposed(*tag),
        Predicate::InRange(bands) => lens.in_range(*bands),
        Predicate::AbilityReady(ability) => lens.ability_ready(*ability),
        Predicate::Opening(bands) => lens.opening(*bands),
        Predicate::Believes(fact, value) => lens.believes(*fact, *value),
        Predicate::Expects(tag) => lens.expects(*tag),
        Predicate::Leads => lens.leads(),
        Predicate::AllyShaken => lens.ally_shaken(),
        Predicate::AwaitingSwitch => lens.awaiting_switch(),
        Predicate::SwitchOpening => lens.switch_opening(),
    }
}
