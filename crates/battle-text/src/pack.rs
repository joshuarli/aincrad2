//! The compiled narration pack: phrasebook, battle storylets, verb tables, display terms
//! and weights.
//! No prose lives anywhere else; the engine never sees any of this.

use a2_battle::ids::*;
use a2_battle::pack::{GuardKind, LoadError, frame, unframe_bounded};
use a2_battle::record::{Condition, Degree, EVENT_KINDS};
use serde::{Deserialize, Serialize};

use crate::storylet::Storylet;

pub const NARRATION_FORMAT: u32 = 16;
pub const NARRATION_MAGIC: [u8; 4] = *b"A2BN";

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct NarrationPack {
    pub name: String,
    pub sources: Vec<(String, [u8; 32])>,
    /// Fingerprint of the battle pack the ids in here belong to.
    pub battle: [u8; 32],
    /// Beats at or above this significance get their own sentence in the full tier.
    pub line_threshold: i32,
    /// Story shapes at or above this weight are worth a line in the life of whoever was in them.
    pub promote_threshold: i32,
    /// Base significance of each event kind, indexed like `EventKind::index`.
    pub weights: Vec<i32>,
    pub keys: Vec<String>,
    pub phrases: Vec<Phrase>,
    pub verbs: Vec<VerbTable>,
    pub terms: Vec<Term>,
    /// Recognizers of story shapes; a storylet's id is its index here.
    pub storylets: Vec<Storylet>,
    /// The tags a technique's standing is read from.
    pub ranks: Ranks,
}

/// The ability tags that say where a technique stands, as the battle pack numbers them.
/// A pack that does not use one has none.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Ranks {
    pub basic: Option<TagId>,
    pub skill: Option<TagId>,
    pub heavy: Option<TagId>,
    pub ultimate: Option<TagId>,
}

/// How much a technique stands out among everything its user can do: what it costs and how
/// seldom it can be used. A telling names whatever stands above `Basic`, and a page marks
/// each rank its own way.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Standing {
    /// An ordinary blow or action, free to repeat: told by its verb, not by a name.
    Basic,
    /// A technique with a name: learned to a proficiency, or not usable again at once.
    Skill,
    /// The heavy blow a fighter or creature is known for, or one that is rationed: a fixed
    /// number of uses in a fight, or a price in momentum.
    Signature,
    Ultimate,
}

impl Standing {
    pub const ALL: [Standing; 4] = [Standing::Basic, Standing::Skill, Standing::Signature, Standing::Ultimate];
    /// The key a page marks the rank by.
    pub fn name(self) -> &'static str { match self { Standing::Basic => "basic", Standing::Skill => "skill", Standing::Signature => "signature", Standing::Ultimate => "ultimate" } }
}

/// Index into `NarrationPack::keys`: an event kind key or a `present` key.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct KeyId(pub u16);

/// What a template can require of the moment it describes. All must hold; the template
/// with the most conditions wins.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Cond {
    Deed(a2_battle::tempo::Deed),
    Tide(a2_battle::tempo::TideBand),
    Turn(bool),
    Shape(crate::tempo::Shape),
    NerveHeld(bool),
    NerveBreak(NerveBreak),
    Opening(OpeningKind),
    Timely(bool),
    Channel(ChannelId),
    Family(FamilyId),
    AbilityTag(TagId),
    Ability(AbilityId),
    PartTag(TagId),
    Degree(Degree),
    /// Wound severity of the moment: 0 none, 1 light, 2 serious, 3 grave.
    Severity(u8),
    Wound(WoundId),
    Status(StatusId),
    /// The one struck was holding this stance (a dodge, a guard) when the blow came.
    Stance(StatusId),
    /// Someone watching took heart from the deed.
    Heartening(bool),
    /// Someone watching lost heart at the deed.
    Unnerving(bool),
    /// A run of exchanges in which blows landed from both sides.
    Mutual(bool),
    /// A run of exchanges that opened at least one wound.
    Bleeding(bool),
    /// The moment holds a blow (rather than, say, a death from wounds taken earlier).
    Blow(bool),
    /// Someone fell in the fight.
    Casualties(bool),
    /// A run of exchanges in which the first striker's side landed more blows.
    Ahead(bool),
    Condition(Condition),
    Guard(GuardKind),
    /// The guard held (or failed).
    Held(bool),
    /// Armor took the whole blow.
    Stopped(bool),
    /// The blow dropped or killed its target.
    Finisher(bool),
    /// The part was severed.
    Severed(bool),
    /// The part is a made one, worn where a lost part was.
    Made(bool),
    /// The viewpoint knows the technique by name.
    Knows(bool),
    /// The subject is a named person rather than a creature.
    Person(bool),
    /// The moment is told from inside the fight.
    Participant(bool),
    /// How many times the moment repeated, at least.
    CountAtLeast(u16),
    /// The battle was fought between exactly two combatants.
    Duel(bool),
    Species(SpeciesId),
    /// The target was already hurt badly (health band 1 of the pack's bands or below).
    Desperate(bool),
    /// The blow killed rather than dropped.
    Killed(bool),
    /// Something was dropped in the same moment.
    Dropped(bool),
    Ending(Ending),
    /// What the part the moment is about had already come to before it: `Wounded` once it
    /// carried any wound, `Sound` while it was untouched.
    PartWas(Condition),
    Destroyed(bool),
    Sight(bool),
    SourceHandsAtLeast(u8),
    SourceKnown(bool),
    AnatomyChange(bool),
    Interruption(a2_battle::record::InterruptionReason),
    ItemWeapon(bool),
}

/// The visible consequence of an armed nerve test.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum NerveBreak { Hold, Freeze, Run, Berserk, Drop }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OpeningKind { Meeting, Drop, Ambush, Blunder }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
/// How a battle ended for those who did not win it.
pub enum Ending {
    Killed,
    Routed,
    Yielded,
    Spared,
    /// The side that won did so by getting away.
    Escaped,
    Stalemate,
}

/// A functional assertion whose evidence must exist in the moment being worded.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum MechanicalClaim { Severed, Destroyed, Blinded, Disarmed, TwoHanded }

impl MechanicalClaim {
    pub const ALL: [Self; 5] = [Self::Severed, Self::Destroyed, Self::Blinded, Self::Disarmed, Self::TwoHanded];
    pub fn key(self) -> &'static str { match self { Self::Severed => "severed", Self::Destroyed => "destroyed", Self::Blinded => "blinded", Self::Disarmed => "disarmed", Self::TwoHanded => "two-handed" } }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Phrase {
    pub key: KeyId,
    pub when: Vec<Cond>,
    pub texts: Vec<Template>,
    pub claims: Vec<MechanicalClaim>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Template {
    pub pieces: Vec<Piece>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Piece {
    Text(String),
    Hole(Hole),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Role {
    Actor,
    Target,
    Other,
    /// Only storylets cast a fourth person.
    Fourth,
}

impl Role {
    /// The person slots of a beat, in the order a storylet's roles fill them.
    pub const SLOTS: [Role; 4] = [Role::Actor, Role::Target, Role::Other, Role::Fourth];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Form {
    Name,
    They,
    Them,
    Their,
    Theirs,
    Themself,
    /// Possessive of the name: "Ren's", "the wolf's".
    Possessive,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Hole {
    Person(Role, Form),
    Shape,
    Part,
    SourcePart,
    SourceClock,
    LiveHeads,
    WorkingHeads,
    LiveEyes,
    WorkingEyes,
    /// The acting combatant's weapon.
    Weapon,
    /// The piece of equipment the moment is about (dropped, recovered, damaged).
    Item,
    Armor,
    Ability,
    Status,
    Wound,
    Verb,
    Cue,
    Count,
    /// Everyone in the fight, by side.
    Parties,
    Winners,
    Losers,
    Gauge,
    Fact,
    /// Who made the acting combatant's weapon, when the dossier knows.
    Maker,
    /// Who last mended it.
    Mender,
    /// What a blow took from whoever it struck, said by a `dealt` phrase, with what it left
    /// them in after it (a `left` phrase). Only a blow that took something fills it.
    Damage,
    /// The figure of the damage, inside a `dealt` phrase.
    Amount,
    /// The channel or channels that carried it, inside a `dealt` phrase.
    Channel,
    /// How the blow came out, by the pack's word for it: a graze, a precise hit, a miss.
    Degree,
    /// The pack's word for the guard the blow met: `{ward}`, a guard or a parry.
    Ward,
    /// The statuses a blow put on whoever it struck, inside a `left` phrase.
    States,
    /// Everyone a technique reached at once and what it did to each, inside a `sweep` phrase.
    Reached,
    /// Everyone such a technique was meant for and did not reach.
    Missed,
    /// The gauge value before a `gauge-changed` event.
    GaugeFrom,
    /// The gauge value after a `gauge-changed` event.
    GaugeTo,
    /// A movement's starting range band.
    BandFrom,
    /// A movement's ending range band.
    BandTo,
    /// The morale state reached by a `morale-state-changed` event.
    Morale,
    /// The consumable used by an `item-used` event.
    Consumable,
    /// The distinct body parts an entrant already had hurt or missing.
    HurtParts,
    /// The prosthetic replacing an absent body part when someone entered.
    Prosthetic,
    /// The witnesses of a deed whose nerve rose.
    Heartened,
    /// The witnesses of a deed whose nerve fell.
    Unnerved,
    /// The other side of a run of exchanges, as a group.
    Rivals,
    /// How many wounds a run of exchanges opened, as a number word.
    Wounds,
    /// The first side of the fight, and the rest of it, as groups.
    FirstSide,
    SecondSide,
    /// Everyone who died in the fight.
    Fallen,
    /// How a fight ended and what it cost, worded by the `outcome` phrases.
    Outcome,
    /// The side that saw the other first at the opening of a fight, and everyone else.
    LeadingSide,
    OtherSide,
}

/// Verbs for one way of striking, by how much the blow did.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct VerbTable {
    pub name: String,
    pub families: Vec<FamilyId>,
    pub channels: Vec<ChannelId>,
    pub abilities: Vec<AbilityId>,
    /// Tier 0 graze, 1 light, 2 solid, 3 grave.
    pub tiers: [Vec<String>; 4],
    pub finishers: Vec<String>,
    pub claims: Vec<MechanicalClaim>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum TermKind {
    Part,
    Equipment,
    Ability,
    Species,
    Status,
    Wound,
    Channel,
    Cue,
    Family,
    Gauge,
    Fact,
    Item,
    /// How a blow came out, by `Degree as u16`.
    Degree,
    /// A way of guarding, by `GuardKind as u16`.
    Guard,
}

/// How something in the rules pack is called in prose. Anything without a term is
/// called by its key with the hyphens read as spaces.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Term {
    /// One short sentence saying what the thing is, for a reader who has never met it.
    pub note: Option<String>,
    pub claims: Vec<MechanicalClaim>,
    pub kind: TermKind,
    pub id: u16,
    pub text: String,
    /// The proper name, used only by a viewpoint that knows it.
    pub known: Option<String>,
    /// Plural form; the text with an `s` when absent.
    pub plural: Option<String>,
}

impl NarrationPack {
    pub fn to_bytes(&self) -> Vec<u8> { frame(NARRATION_MAGIC, NARRATION_FORMAT, self) }
    pub fn from_bytes(bytes: &[u8]) -> Result<NarrationPack, LoadError> {
        Self::from_bytes_bounded(bytes, &mut a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED))
    }
    /// Decodes one complete pack while charging the caller's shared allocation budget.
    pub fn from_bytes_bounded(bytes: &[u8], budget: &mut a2_base::decode::DecodeBudget) -> Result<NarrationPack, LoadError> {
        unframe_bounded(NARRATION_MAGIC, NARRATION_FORMAT, bytes, budget)
    }
    pub fn fingerprint(&self) -> [u8; 32] { *blake3::hash(&self.to_bytes()).as_bytes() }
    pub fn key(&self, name: &str) -> Option<KeyId> { self.keys.iter().position(|key| key == name).map(|index| KeyId(index as u16)) }
    pub fn weight(&self, kind: usize) -> i32 { self.weights.get(kind).copied().unwrap_or(0) }
    pub fn term(&self, kind: TermKind, id: u16) -> Option<&Term> { self.terms.iter().find(|term| term.kind == kind && term.id == id) }

    /// Where a technique stands, from what the battle pack says of it. The `ultimate` tag
    /// outranks everything. Then comes whatever is rationed: a `heavy` blow, one with a fixed
    /// number of uses in a fight, or one paid for in momentum, which only fighting builds. A
    /// technique tagged `basic` is basic whatever else it carries. Anything else is a skill
    /// once it is tagged `skill`, has a cooldown or asks a proficiency. What is left (an aimed
    /// blow, an answering cut, a guard, a step) is basic.
    pub fn standing(&self, pack: &a2_battle::BattlePack, ability: AbilityId) -> Standing {
        let def = &pack.abilities[ability.index()];
        let tagged = |tag: Option<TagId>| tag.is_some_and(|tag| def.tags.contains(&tag));
        let built = def.costs.iter().any(|(gauge, amount)| *amount > 0 && Some(*gauge) == pack.core.momentum);
        if tagged(self.ranks.ultimate) { Standing::Ultimate }
        else if tagged(self.ranks.heavy) || def.charges > 0 || built { Standing::Signature }
        else if tagged(self.ranks.basic) { Standing::Basic }
        else if tagged(self.ranks.skill) || def.cooldown > 0 || def.proficiency > 0 { Standing::Skill }
        else { Standing::Basic }
    }
}

/// Event kinds whose bare wording (a phrase with no conditions) exists only so the pack can say any
/// event at all. The telling leaves such a moment unsaid unless a wording that asks something of
/// it fits: a status nobody wrote a line for, a deed that moved no one, a gauge that only changed.
pub const BARE_KEYS: [&str; 7] = ["deed", "status-applied", "status-expired", "gauge-changed", "tide-changed", "speech-act", "morale-state-changed"];

/// Phrase keys that word a part of a sentence rather than a sentence: what a blow dealt and
/// left behind it, how a blow that took nothing came out, and a technique that reached
/// several at once with what it did to each.
pub const CLAUSE_KEYS: [&str; 6] = ["dealt", "left", "spent", "sweep", "sweep-struck", "outcome"];

/// Which roles a phrase for an event kind may mention, and under what names.
/// `actor` is whoever the event is about; the aliases read better in templates.
pub fn roles(key: &str) -> &'static [(&'static str, Role)] {
    const A: Role = Role::Actor;
    const T: Role = Role::Target;
    const O: Role = Role::Other;
    match key {
        "attack-resolved" | "exchange-run" | "damage-applied" | "wound-created" | "part-destroyed" | "part-severed" | "dealt" | "left" | "spent" | "sweep" | "sweep-struck" => &[("attacker", A), ("actor", A), ("victim", T), ("target", T)],
        "guard-resolved" => &[("defender", A), ("actor", A), ("attacker", T), ("target", T)],
        "switched" | "covered" | "deed" | "action-started" | "action-resolved" | "action-launched" | "reacted" | "speech-act" | "engaged" | "disengaged" | "mercy-shown" => &[("actor", A), ("target", T)],
        "action-intent-observed" => &[("observer", A), ("actor", A), ("source", T), ("target", T)],
        "defeat-reported" => &[("actor", A), ("defeated", T), ("victim", T), ("target", T)],
        "action-interrupted" | "status-applied" | "downed" | "died" | "stabilized" | "treated" | "summoned" | "tempo-granted" | "surrender-refused" | "caught" | "part-condition-changed" => &[("actor", A), ("victim", A), ("by", T), ("target", T)],
        "meanwhile" => &[("victim", T), ("target", T)],
        "recall-friend" | "recall-saved-by" => &[("actor", A), ("friend", T), ("savior", T), ("target", T)],
        "intercepted" => &[("protector", A), ("actor", A), ("protected", T), ("target", T), ("attacker", O), ("other", O)],
        _ => &[("actor", A)],
    }
}

/// The holes a wording for `key` has or lacks according to the moment, never by taste: a
/// strike says what it took when it took something and names its technique when the
/// technique has a name; a clause says exactly what its sentence has left to say. A pack
/// needs a wording for every combination that can arise.
pub fn owed(key: &str) -> &'static [Hole] {
    match key {
        "attack-resolved" => &[Hole::Damage, Hole::Ability],
        "sweep-struck" => &[Hole::Damage],
        "sweep" => &[Hole::Reached, Hole::Missed],
        "dealt" => &[Hole::Degree, Hole::Ward],
        "left" => &[Hole::Wound, Hole::States],
        "spent" => &[Hole::Degree],
        "outcome" => &[Hole::Fallen],
        _ => &[],
    }
}

/// Whether a phrase for `key` may use `hole` at all: the holes that word a blow's outcome
/// mean something only where a blow is being told.
pub fn offered(key: &str, hole: Hole) -> bool {
    match hole {
        Hole::SourcePart | Hole::SourceClock => matches!(key, "action-started" | "action-interrupted" | "action-resolved" | "action-launched" | "action-intent-observed" | "reacted" | "attack-resolved" | "sweep-struck"),
        Hole::LiveHeads | Hole::WorkingHeads | Hole::LiveEyes | Hole::WorkingEyes => matches!(key, "anatomy-changed" | "anatomy-observed"),
        Hole::Damage => matches!(key, "attack-resolved" | "sweep-struck"),
        Hole::Amount | Hole::Channel => key == "dealt",
        Hole::Degree => matches!(key, "attack-resolved" | "sweep-struck" | "dealt" | "spent"),
        Hole::Ward => matches!(key, "attack-resolved" | "sweep-struck" | "dealt"),
        Hole::States => key == "left",
        Hole::Reached | Hole::Missed => key == "sweep",
        Hole::GaugeFrom | Hole::GaugeTo => key == "gauge-changed",
        Hole::BandFrom | Hole::BandTo => key == "moved",
        Hole::Morale => key == "morale-state-changed",
        Hole::Consumable => key == "item-used",
        Hole::HurtParts => key == "entered-hurt",
        Hole::Prosthetic => key == "entered-hurt",
        Hole::Heartened | Hole::Unnerved => key == "deed",
        Hole::Rivals | Hole::Wounds => key == "exchange-run",
        Hole::FirstSide | Hole::SecondSide => matches!(key, "battle-started" | "battle-ended" | "fight-shape" | "opening"),
        Hole::Fallen => matches!(key, "battle-ended" | "fight-shape" | "outcome"),
        Hole::Outcome => matches!(key, "battle-ended" | "fight-shape"),
        Hole::LeadingSide | Hole::OtherSide => key == "opening",
        _ => true,
    }
}

/// Number of event kinds a pack must weigh and give a fallback template for.
pub const KINDS: usize = EVENT_KINDS;

/// Holes every phrase for a key can rely on, whatever the moment. An unconditional
/// (fallback) template may use only these, so narration can never leave a hole unfilled.
pub fn guaranteed(key: &str, hole: Hole) -> bool {
    let person = |role: Role| match (key, role) {
        ("battle-started" | "battle-ended" | "side-resolved" | "objective-met" | "zone-changed" | "script-event" | "toll" | "meanwhile", _) => false,
        // Harm can come from nobody in particular (a bleed, a fall): only the one harmed is certain.
        ("damage-applied" | "wound-created" | "part-destroyed" | "part-severed", role) => role == Role::Target,
        (_, Role::Actor) => true,
        ("defeat-reported" | "switched" | "covered" | "deed" | "attack-resolved" | "sweep-struck" | "dealt" | "left" | "spent" | "exchange-run" | "guard-resolved" | "intercepted" | "mercy-shown" | "caught" | "surrender-refused" | "stabilized" | "treated" | "tempo-granted" | "engaged" | "disengaged" | "reacted", Role::Target) => true,
        ("intercepted", Role::Other) => true,
        ("recall-friend" | "recall-saved-by", Role::Target) => true,
        _ => false,
    };
    match hole {
        Hole::SourcePart | Hole::SourceClock => false,
        // Authoritative tuples have every count; observer tuples can conceal any of them.
        Hole::LiveHeads | Hole::WorkingHeads | Hole::LiveEyes | Hole::WorkingEyes => key=="anatomy-changed",
        Hole::Shape => matches!(key, "battle-ended" | "fight-shape"),
        Hole::Person(role, _) => person(role),
        Hole::Verb => matches!(key, "attack-resolved" | "sweep-struck"),
        Hole::Amount | Hole::Channel => key == "dealt",
        // What a clause is for is owed to it, never guaranteed: the narrator picks the wording that says exactly what there is to say.
        Hole::Damage | Hole::Degree | Hole::Ward | Hole::States | Hole::Reached | Hole::Missed => false,
        Hole::Count => matches!(key, "exchange-run" | "toll" | "meanwhile" | "held"),
        Hole::Parties => true,
        // A stalemate has no winners, so not even the ending can count on them.
        Hole::Winners | Hole::Losers => false,
        Hole::Part => matches!(key, "part-condition-changed" | "part-destroyed" | "part-severed" | "wound-created" | "item-recovered" | "entered-hurt" | "recall-wound"),
        Hole::Weapon => matches!(key, "recall-maker" | "recall-mender"),
        Hole::Maker => key == "recall-maker",
        Hole::Mender => key == "recall-mender",
        Hole::Item => matches!(key, "item-dropped" | "item-recovered" | "weapon-worn" | "weapon-drawn"),
        Hole::Consumable => key == "item-used",
        Hole::Armor => matches!(key, "armor-damaged"),
        Hole::Ability => matches!(key, "action-started" | "action-resolved" | "action-launched" | "action-interrupted" | "speech-act" | "reacted" | "intent-rejected" | "attack-resolved" | "sweep"),
        Hole::Status => matches!(key, "status-applied" | "status-expired"),
        Hole::Wound => matches!(key, "wound-created" | "recall-wound"),
        Hole::Cue => matches!(key, "action-intent-observed"),
        Hole::Gauge => matches!(key, "gauge-changed"),
        Hole::GaugeFrom | Hole::GaugeTo => key == "gauge-changed",
        Hole::BandFrom | Hole::BandTo => key == "moved",
        Hole::Morale => key == "morale-state-changed",
        Hole::HurtParts => key == "entered-hurt",
        Hole::Prosthetic | Hole::Heartened | Hole::Unnerved | Hole::Rivals | Hole::Wounds | Hole::Fallen | Hole::LeadingSide | Hole::OtherSide => false,
        Hole::Outcome => matches!(key, "battle-ended" | "fight-shape"),
        Hole::FirstSide | Hole::SecondSide => matches!(key, "battle-started" | "battle-ended" | "fight-shape" | "opening"),
        Hole::Fact => matches!(key, "fact-learned"),
    }
}

#[cfg(test)]
mod strict_decode_tests {
    use super::*;

    #[test]
    fn trailing_pack_bytes_are_rejected() {
        let pack = NarrationPack::default();
        let mut bytes = pack.to_bytes();
        bytes.push(0);
        assert!(matches!(NarrationPack::from_bytes(&bytes), Err(LoadError::TrailingBytes { remaining: 1 })));
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(matches!(NarrationPack::from_bytes_bounded(&bytes, &mut budget), Err(LoadError::TrailingBytes { remaining: 1 })));
    }
    #[test]
    fn bounded_pack_decoding_enforces_limits() {
        let bytes = NarrationPack::default().to_bytes();
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits::UNLIMITED);
        assert!(NarrationPack::from_bytes_bounded(&bytes, &mut budget).is_ok());
        let mut budget = a2_base::decode::DecodeBudget::new(a2_base::decode::DecodeLimits { max_depth: 0, ..a2_base::decode::DecodeLimits::UNLIMITED });
        assert!(matches!(NarrationPack::from_bytes_bounded(&bytes, &mut budget), Err(LoadError::Limit(limit)) if limit.kind == a2_base::decode::LimitKind::Depth));
    }

}
