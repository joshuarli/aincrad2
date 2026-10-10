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
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StoryPack { pub world_fingerprint: [u8; 32], pub definition: ProgramDef }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BindDef { pub field: String, pub variables: Vec<String> }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LinkKind { Because, DirectlyBecause, After, Within }

/// A relation from a stage to an earlier one. `minutes` is the least gap of `After`
/// and the greatest of `Within`, and unused by the causal links.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LinkDef { pub kind: LinkKind, pub stage: String, pub minutes: u32 }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StageDef {
    pub name: String,
    /// Empty means any event, which can then be reached only as a cause.
    pub kinds: Vec<String>,
    pub binds: Vec<BindDef>,
    pub filters: Vec<String>,
    pub links: Vec<LinkDef>,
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

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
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
}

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
