use a2_base::{SimTime, ids::EventId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct KindId(pub u16);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct DomainId(pub u16);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub struct EntityId { pub domain: DomainId, pub id: u32 }

/// A value of an event's field or of a pattern's variable. A fact is its kind followed
/// by its arguments; a group is its members in ascending order.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Value { Number(i32), Bool(bool), Entity(EntityId), Event(EventId), Fact(Vec<Value>), Group(Vec<EntityId>) }

/// One chronicle event as recognition reads it. `values` holds the kind's schema fields
/// in their declared order, with an absent optional field as `None`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Event {
    pub id: EventId,
    pub time: SimTime,
    pub kind: KindId,
    pub place: EntityId,
    pub values: Vec<Option<Value>>,
    pub causes: Vec<EventId>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ValueType { Number, Id(String), Fact, Group { domain: String, max: u16 } }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FieldDef { pub name: String, pub value_type: ValueType, pub optional: bool }

/// What one chronicle kind carries: its roles and then its fields, in the order an
/// event's values are given.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SchemaDef { pub kind: String, pub fields: Vec<FieldDef>, pub caused: bool }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ConstantDef { pub domain: String, pub name: String, pub id: u32 }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TableDef { pub name: String, pub values: Vec<Value> }

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct ProgramDef {
    /// Value domains by name; a `DomainId` is a position in this list.
    pub domains: Vec<String>,
    pub constants: Vec<ConstantDef>,
    pub schemas: Vec<SchemaDef>,
    pub tables: Vec<TableDef>,
    pub patterns: Vec<PatternDef>,
    /// The words cards are glued with; needed only by a pack that has an episode.
    pub glue: Glue,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StoryPack { pub world_fingerprint: [u8; 32], pub definition: ProgramDef }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BindDef {
    pub field: String,
    pub variables: Vec<String>,
    /// For a group field: the one variable takes the whole group and not a member of it.
    pub whole: bool,
}

/// Two fields of an event that name the same two things in either order, as a wedding names its spouses: the stage fits when
/// the pair of values is the pair of variables, whichever way round.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PairDef { pub fields: [String; 2], pub variables: [String; 2] }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LinkKind { Because, DirectlyBecause, After, Within }

/// A relation from a stage to an earlier one. `minutes` is the least gap of `After`
/// and the greatest of `Within`, and unused by the causal links.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LinkDef { pub kind: LinkKind, pub stage: String, pub minutes: u32 }

/// The part a stage plays in the telling of an episode. A stage lists where it stands in
/// the order things happened; its phase says what it is for in the telling.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Phase { Setup, Act, Complication, Turn, Resolution, Aftermath, Feeling }

impl Phase {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name { "setup" => Self::Setup, "act" => Self::Act, "complication" => Self::Complication, "turn" => Self::Turn, "resolution" => Self::Resolution, "aftermath" => Self::Aftermath, "feeling" => Self::Feeling, _ => return None })
    }
    /// The phases whose presence makes an episode more than its act.
    pub fn closes(self) -> bool { matches!(self, Self::Turn | Self::Resolution | Self::Aftermath | Self::Feeling) }
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct StageDef {
    pub name: String,
    /// Empty means any event, which can then be reached only as a cause.
    pub kinds: Vec<String>,
    pub binds: Vec<BindDef>,
    pub filters: Vec<String>,
    pub links: Vec<LinkDef>,
    pub phase: Option<Phase>,
    /// The stage may be absent. It is found backwards from the stages after it, and a match without it is the same match.
    pub optional: bool,
    /// Every event that fits the stage, as a fold, instead of the latest one. A fold constrains nothing after it.
    pub many: bool,
    pub pairs: Vec<PairDef>,
    /// The stage happened at some time before the stages after it and not in any order with the stages between: it is bounded by the core
    /// alone, and the stages before it are not bounded by it. For things that happen during a scene and are not one after another.
    pub unordered: bool,
    /// A stage after the core: how long after the core event it is awaited. It is read forward when a card is told, as of that moment, and is
    /// never part of recognition.
    pub horizon_minutes: Option<u32>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NegativeDef { pub stage: StageDef, pub between: [String; 2] }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TallyDef { pub per: Vec<String>, pub distinct: Option<String>, pub at_least: u32, pub span_minutes: Option<u32> }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CastDef { pub variable: String, pub as_domain: Option<String> }

/// How a match reads in the life of one of its cast: the cast variables whose holder the
/// line is told of, and its words.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ToldDef { pub of: Vec<String>, pub text: String, pub many: Option<String> }

/// The chapters of a world's history a storylet can speak in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Chapter { Company, Work, Consequences, Reach, Nerve }

impl Chapter {
    pub fn parse(name: &str) -> Option<Self> { match name { "company" => Some(Self::Company), "work" => Some(Self::Work), "consequences" => Some(Self::Consequences), "reach" => Some(Self::Reach), "nerve"=>Some(Self::Nerve), _ => None } }
}

/// How a match reads in the history of its world, and the chapter it belongs to.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct HistoryDef { pub chapter: Chapter, pub text: String }

/// What a storylet is: an episode with a card of its own, a habit told in the lives it touches, or a single moment.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Form { Episode, Habit, Moment }

impl Form {
    pub fn parse(name: &str) -> Option<Self> { Some(match name { "episode" => Self::Episode, "habit" => Self::Habit, "moment" => Self::Moment, _ => return None }) }
}

/// A named part of an episode. A role with `many` is a roster: the distinct values the
/// folded stage that binds it found, at most that many shown.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RoleDef { pub name: String, pub variable: String, pub optional: bool, pub many: Option<u8> }

/// The three kinds of reason an episode may give for itself. A motive is the recorded reasons of a stage's event; a precedent is
/// an earlier event between the same people and a circumstance a state read through the events that made it; both are told as chronology.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum WhyKind { Motive, Precedent, Circumstance }

impl WhyKind {
    pub fn parse(name: &str) -> Option<Self> { Some(match name { "motive" => Self::Motive, "precedent" => Self::Precedent, "circumstance" => Self::Circumstance, _ => return None }) }
    pub fn name(self) -> &'static str { match self { Self::Motive => "motive", Self::Precedent => "precedent", Self::Circumstance => "circumstance" } }
}

/// A reason told when its stage was found. A motive without `from` is the core's.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WhyDef { pub kind: WhyKind, pub from: Option<String>, pub text: String }

/// A line told when its stage was found: a beat of the episode, or its cost.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BeatDef { pub stage: String, pub text: String }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum OutcomeWhen { Stage(String), Lapsed, Open }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct OutcomeDef { pub when: OutcomeWhen, pub text: String }

/// The words of an episode: everything a card says beyond the match. Tokens are checked against the pattern when the program is built.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct EpisodeDef {
    pub title: String,
    pub lead: String,
    pub dek: Option<String>,
    pub beats: Vec<BeatDef>,
    pub feels: Vec<BeatDef>,
    pub whys: Vec<WhyDef>,
    /// What the record lacks to say why, when no reason is given.
    pub why_gap: Option<String>,
    pub outcomes: Vec<OutcomeDef>,
}

/// Words the cards of a pack are glued with: how long between two events is said, how a day is divided, how a roster runs over.
/// Every field is authored, so rewording a gap changes no code.
#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Glue {
    pub same_day: String,
    pub one_day: String,
    /// With `{n}` for the number of days.
    pub days: String,
    pub day_after: String,
    /// With `{n}` for the number of days.
    pub days_after: String,
    /// With `{n}` for how many are not named: "and {n} more".
    pub more: String,
    /// Between the names of a roster, and before its last.
    pub separator: String,
    pub last_separator: String,
    /// The part of the day each hour begins, by the hour it starts at, ascending from 0.
    pub day_parts: Vec<(u8, String)>,
    /// The heading of the lines of what else was said in a stretch, after the chapters of its cards. A pack may leave it unsaid.
    pub also_this_stretch: String,
}

impl Glue {
    pub fn is_empty(&self) -> bool { self.day_parts.is_empty() }
    pub fn day_part(&self, minute_of_day: u32) -> &str {
        let hour = minute_of_day / 60;
        self.day_parts.iter().rev().find(|(from, _)| u32::from(*from) <= hour).map_or("", |(_, words)| words.as_str())
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct PatternDef {
    pub name: String,
    pub stages: Vec<StageDef>,
    pub unless: Vec<NegativeDef>,
    pub tally: Option<TallyDef>,
    pub cast: Vec<CastDef>,
    pub weight: u16,
    pub cooldown_minutes: u32,
    /// Whether a batch of full-length worlds must show this pattern to pass.
    pub required: bool,
    pub told: Vec<ToldDef>,
    pub history: Vec<HistoryDef>,
    /// Inferred when absent: a tally is a habit, one stage a moment, anything else an episode.
    pub form: Option<Form>,
    pub family: Option<String>,
    /// What the shape puts at risk, in the same points as a telling sentence's stakes.
    pub stakes: u16,
    /// Names for the parts of the shape. Roles replace `cast`.
    pub roles: Vec<RoleDef>,
    /// The variables whose values make two matches one episode.
    pub identity: Vec<String>,
    /// How long a quiet stretch ends an episode, in minutes.
    pub episode_gap_minutes: Option<u32>,
    pub episode: Option<EpisodeDef>,
}

/// What a folded stage found: each event, and the value its roster variable took there.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Fold { pub stage: u16, pub entries: Vec<(EventId, Option<Value>)> }

/// One recognised shape. `values` is aligned with `Program::variables` of its pattern:
/// every variable for a staged match, and the key alone under a tally.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StoryMatch {
    pub pattern: u16,
    pub cast: Vec<Value>,
    pub values: Vec<Option<Value>>,
    pub completed: EventId,
    /// The stage events in stage order, or under a tally the counted trigger events.
    pub evidence: Vec<EventId>,
    pub repeat: bool,
    /// For a staged match, the event of each stage in stage order; none for an optional stage that was absent.
    /// A folded stage stands by its earliest event here and keeps all of its events in `folds`.
    pub stage_events: Vec<Option<EventId>>,
    pub folds: Vec<Fold>,
}

/// A piece of an authored line, resolved against its pattern.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Piece {
    Text(String),
    Variable(usize),
    /// The people of the cast other than the one a line is told of.
    Others,
    FirstDay,
    LastDay,
    /// How many matches of the pattern a counted line stands for.
    Count,
    /// The day of one stage's event; staged matches only.
    StageDay(usize),
}
