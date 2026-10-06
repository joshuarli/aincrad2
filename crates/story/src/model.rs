use std::collections::BTreeMap;
use a2_base::{SimTime, ids::EventId};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct KindId(pub u16);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct DomainId(pub u16);

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct EntityId { pub domain: DomainId, pub id: u32 }

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Atom { Number(i32), Entity(EntityId), Bool(bool) }

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub struct FactValue { pub kind: EntityId, pub arguments: Vec<Atom> }

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Value { Number(i32), Entity(EntityId), Fact(FactValue), Group(Vec<EntityId>), Bool(bool), Event(EventId), Time(u32) }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub time: SimTime,
    pub kind: KindId,
    pub place: EntityId,
    pub roles: BTreeMap<String, Value>,
    pub fields: BTreeMap<String, Value>,
    pub direct_causes: Vec<EventId>,
}

impl Event {
    pub fn value(&self, field: &str) -> Option<Value> {
        match field {
            "event" => Some(Value::Event(self.id)),
            "time" => Some(Value::Time(self.time.0)),
            "place" => Some(Value::Entity(self.place.clone())),
            name => {
                if let Some(value) = self.roles.get(name).or_else(|| self.fields.get(name)) { return Some(value.clone()); }
                let (base, suffix) = name.rsplit_once('-')?;
                let Value::Fact(fact) = self.roles.get(base).or_else(|| self.fields.get(base))? else { return None; };
                match suffix {
                    "kind" => Some(Value::Entity(fact.kind.clone())),
                    "first" => fact.arguments.first().map(atom_value),
                    "second" => fact.arguments.get(1).map(atom_value),
                    _ => None,
                }
            }
        }
    }
}

fn atom_value(atom: &Atom) -> Value { match atom {
    Atom::Number(value) => Value::Number(*value),
    Atom::Entity(value) => Value::Entity(value.clone()),
    Atom::Bool(value) => Value::Bool(*value),
} }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DomainDef { pub name: String }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ValueType {
    Number,
    Bool,
    Any,
    Id(String),
    Fact,
    Group { domain: String, max: u8 },
    Event,
    Time,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct RoleDef { pub name: String, pub value_type: ValueType, pub optional: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum FieldSlot { Item, ItemKind, Commitment, Fact, Value, Second }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct FieldDef { pub name: String, pub value_type: ValueType, pub optional: bool, pub slot: FieldSlot }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct EventSchemaDef {
    pub kind: String,
    pub roles: Vec<RoleDef>,
    pub fields: Vec<FieldDef>,
    pub caused: bool,
    pub decided_by: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ConstantDef { pub domain: String, pub name: String, pub id: u32 }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TableDef { pub name: String, pub values: Vec<Value> }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct ProgramDef {
    pub domains: Vec<DomainDef>,
    pub constants: Vec<ConstantDef>,
    pub schemas: Vec<EventSchemaDef>,
    pub tables: Vec<TableDef>,
    pub patterns: Vec<PatternDef>,
}

impl Default for ProgramDef {
    fn default() -> Self { Self { domains: Vec::new(), constants: Vec::new(), schemas: Vec::new(), tables: Vec::new(), patterns: Vec::new() } }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StoryPack { pub world_fingerprint: [u8; 32], pub definition: ProgramDef }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct BindDef { pub field: String, pub variables: Vec<String> }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LinkDef {
    Because { stage: String },
    DirectlyBecause { stage: String },
    After { stage: String, minimum_minutes: u32 },
    Within { stage: String, maximum_minutes: u32 },
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StageDef {
    pub name: String,
    /// Empty means any event reached through the cause graph.
    pub kinds: Vec<String>,
    pub binds: Vec<BindDef>,
    pub where_: Vec<String>,
    pub links: Vec<LinkDef>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct NegativeDef { pub stage: StageDef, pub between: [String; 2] }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct TallyDef {
    pub per: Vec<String>,
    pub distinct: Option<String>,
    pub at_least: u32,
    pub span_minutes: Option<u32>,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CastDef { pub variable: String, pub as_domain: Option<String> }

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PatternDef {
    pub name: String,
    pub stages: Vec<StageDef>,
    pub unless: Vec<NegativeDef>,
    pub tally: Option<TallyDef>,
    pub cast: Vec<CastDef>,
    pub weight: u16,
    pub cooldown_minutes: u16,
    pub present: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct StoryMatch {
    pub pattern: u16,
    pub name: String,
    pub cast: Vec<Value>,
    pub completed: EventId,
    pub evidence: Vec<EventId>,
    pub repeat: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings(pub BTreeMap<String, Value>);

impl Default for Bindings { fn default() -> Self { Self(BTreeMap::new()) } }
