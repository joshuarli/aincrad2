//! KDL reader for chronicle schemas and observational patterns.

use std::path::{Path, PathBuf};
use a2_content::{Content, FactType, ItemKind};
use a2_story::{Atom, ConstantDef, DomainDef, DomainId, EventSchemaDef, FieldDef, LinkDef, PatternDef, Program, ProgramDef, RoleDef, StageDef, StoryPack, TableDef, TallyDef, Value, ValueType};
use crate::{Error, Result, kdl::Node, source::{self, Facet, SourceNode, children, integer, string, text}};

const DOMAINS: &[&str] = &[
    "location", "person", "item", "item-kind", "commitment", "fact", "monster", "boss", "career", "goal", "condition", "pastime", "trait", "role", "quest", "skill", "water", "chest", "dwelling", "trap", "hidden-room", "pattern", "proposal",
];

/// Compiles the observation half of the world content into its independent story pack.
/// The pack carries the exact world fingerprint whose chronicle IDs and authored tables
/// its program was checked against.
pub fn compile(tree: &Path, overlays: &[PathBuf], world: &Content) -> Result<StoryPack> {
    let mut nodes: Vec<SourceNode> = source::read_facet(tree, Facet::Story)?.into_iter().flat_map(|file| file.nodes).collect();
    for path in overlays {
        if let Some(file)=source::read_overlay(path,Facet::Story)? { nodes.extend(file.nodes); }
    }
    let mut authored_schemas = std::collections::BTreeMap::new();
    let mut patterns = Vec::new();
    for source in &nodes {
        match source.category() {
            "chronicle" => {
                let schema = parse_schema(source)?;
                if authored_schemas.insert(schema.kind.clone(), schema).is_some() { return Err(source.error("duplicate chronicle schema")); }
            }
            "storylet" => {
                if text(&source.node, "kind").as_deref() != Some("observe") { return Err(source.error("the story facet accepts only observe patterns")); }
                patterns.push(parse_pattern(source)?);
            }
            other => return Err(source.error(format!("unknown story declaration `{other}`"))),
        }
    }
    let schemas = world.chronicle_kinds.iter().map(|kind| {
        authored_schemas.remove(&kind.name).unwrap_or_else(|| generic_schema(&kind.name))
    }).collect::<Vec<_>>();
    if let Some((kind, _)) = authored_schemas.into_iter().next() { return Err(Error::new(format!("story schema `{kind}` has no chronicle kind in the world pack"))); }
    let definition = ProgramDef {
        domains: DOMAINS.iter().map(|name| DomainDef { name: (*name).into() }).collect(),
        constants: constants(world),
        schemas,
        tables: tables(world),
        patterns,
    };
    Program::build(definition.clone()).map_err(Error::new)?;
    Ok(StoryPack { world_fingerprint: world.fingerprint(), definition })
}

fn parse_schema(source: &SourceNode) -> Result<EventSchemaDef> {
    validate_shape(source, &source.node, 1, 1, &[], true)?;
    let mut roles = Vec::new();
    let mut fields = Vec::new();
    let mut caused = false;
    for node in children(&source.node) {
        match node.name() {
            "actor" => {
                validate_shape(source,node,1,1,&[("optional",PropertyType::Bool)],false)?;
                roles.push(RoleDef { name: required_name(source, node)?, value_type: ValueType::Id("person".into()), optional: optional(source, node)? });
            }
            "actors" => {
                validate_shape(source,node,1,1,&[("optional",PropertyType::Bool),("max",PropertyType::Integer)],false)?;
                let max = node.prop("max").and_then(|value| value.as_integer()).and_then(|max| u8::try_from(max).ok()).ok_or_else(|| source.error("actors requires max=N within 1..=64"))?;
                if max == 0 || max > 64 { return Err(source.error("actors max must be within 1..=64")); }
                roles.push(RoleDef { name: required_name(source, node)?, value_type: ValueType::Group { domain: "person".into(), max }, optional: optional(source, node)? });
            }
            "item" => {
                validate_shape(source,node,1,1,&[("optional",PropertyType::Bool)],false)?;
                let name = required_name(source, node)?;
                let is_optional = optional(source, node)?;
                fields.push(FieldDef { name: name.clone(), value_type: ValueType::Id("item".into()), optional: is_optional });
                fields.push(FieldDef { name: format!("{name}-kind"), value_type: ValueType::Id("item-kind".into()), optional: is_optional });
            }
            "commitment" => {
                validate_shape(source,node,1,1,&[("optional",PropertyType::Bool)],false)?;
                fields.push(FieldDef { name: required_name(source, node)?, value_type: ValueType::Id("commitment".into()), optional: optional(source, node)? });
            }
            "fact" => {
                validate_shape(source,node,1,1,&[],false)?;
                fields.push(FieldDef { name: required_name(source, node)?, value_type: ValueType::Fact, optional: false });
            }
            "value" | "second" => {
                validate_shape(source,node,1,1,&[("type",PropertyType::String)],false)?;
                let name = required_name(source, node)?;
                let type_name = node.prop("type").and_then(|value| value.as_string()).ok_or_else(|| source.error(format!("{} needs a type", node.name())))?.to_owned();
                fields.push(FieldDef { name, value_type: parse_value_type(source, &type_name)?, optional: false });
            }
            "caused" => {
                validate_shape(source,node,0,0,&[],false)?;
                if caused { return Err(source.error("a chronicle schema has one caused declaration")); }
                caused = true;
            }
            "decided-by" => return Err(source.error("decided-by schemas are not supported by the current chronicle adapter")),
            other => return Err(source.error(format!("unknown chronicle schema field `{other}`"))),
        }
    }
    // Legacy chronicle kinds without role labels still expose their complete cast as one group.
    if roles.is_empty() {
        roles.push(RoleDef { name: "participants".into(), value_type: ValueType::Group { domain: "person".into(), max: 64 }, optional: true });
    }
    let mut seen = std::collections::BTreeSet::new();
    for role in &roles { if !seen.insert(role.name.clone()) { return Err(source.error(format!("duplicate actor role `{}`", role.name))); } }
    for field in &fields { if !seen.insert(field.name.clone()) { return Err(source.error(format!("duplicate event field `{}`", field.name))); } }
    if roles.iter().filter(|role| matches!(role.value_type, ValueType::Group { .. })).count() > 1 { return Err(source.error("a chronicle kind has at most one group role")); }
    if let Some(group) = roles.iter().position(|role| matches!(role.value_type, ValueType::Group { .. })) && group + 1 != roles.len() { return Err(source.error("the group actor role is last")); }
    if roles.iter().filter(|role| role.optional).count() > 1 { return Err(source.error("a chronicle kind has at most one optional actor role")); }
    if let Some(optional) = roles.iter().position(|role| role.optional) && optional + 1 != roles.len() { return Err(source.error("the optional actor role is last")); }
    if fields.iter().filter(|field| matches!(field.value_type, ValueType::Fact)).count() > 1 { return Err(source.error("a chronicle kind has at most one fact field")); }
    if fields.iter().filter(|field| matches!(field.name.as_str(), "value" | "second")).count() > 2 { return Err(source.error("a chronicle kind has at most two numeric fields")); }
    Ok(EventSchemaDef { kind: source.name()?.to_owned(), roles, fields, caused })
}

fn generic_schema(kind: &str) -> EventSchemaDef {
    EventSchemaDef {
        kind: kind.to_owned(),
        roles: vec![RoleDef { name: "actors".into(), value_type: ValueType::Group { domain: "person".into(), max: 64 }, optional: true }],
        fields: vec![
            FieldDef { name: "item".into(), value_type: ValueType::Id("item".into()), optional: true },
            FieldDef { name: "item-kind".into(), value_type: ValueType::Id("item-kind".into()), optional: true },
            FieldDef { name: "commitment".into(), value_type: ValueType::Id("commitment".into()), optional: true },
            FieldDef { name: "value".into(), value_type: ValueType::Number, optional: true },
        ],
        caused: false,
    }
}

fn parse_pattern(source: &SourceNode) -> Result<PatternDef> {
    validate_shape(source,&source.node,1,1,&[],true)?;
    let mut stages = Vec::new();
    let mut unless = Vec::new();
    let mut per = Vec::new();
    let mut distinct = None;
    let mut at_least = None;
    let mut span_minutes = None;
    let mut cast = Vec::new();
    let (mut weight,mut cooldown_minutes,mut present)=(None,None,None);
    let mut seen = std::collections::BTreeSet::new();
    for node in children(&source.node) {
        match node.name() {
            "kind" => {
                unique_child(source,node,&mut seen)?;
                validate_string_args(source,node,1,1,&[],false)?;
                if string(node,0)!=Some("observe") { return Err(source.error("a story pattern must have kind \"observe\"")); }
            }
            "stage" => {
                let (stage,boundaries)=parse_stage(source,node,false)?;
                debug_assert!(boundaries.is_none());
                stages.push(stage);
            }
            "unless" => {
                let (stage,boundaries)=parse_stage(source,node,true)?;
                unless.push(a2_story::NegativeDef { stage, between: boundaries.ok_or_else(|| source.error("unless requires a between clause"))? });
            }
            "per" => { validate_string_args(source,node,1,usize::MAX,&[],false)?; per.extend(positional_strings(node).map(str::to_owned)); }
            "distinct" => { unique_child(source,node,&mut seen)?; validate_string_args(source,node,1,1,&[],false)?; distinct=Some(string(node,0).unwrap().to_owned()); }
            "at-least" => { unique_child(source,node,&mut seen)?; validate_integer(source,node,1,true,&[],false)?; at_least=Some(u32::try_from(integer(node,0).unwrap()).map_err(Error::new)?); }
            "span-days" => { unique_child(source,node,&mut seen)?; validate_integer(source,node,1,true,&[],false)?; span_minutes=Some(u32::try_from(integer(node,0).unwrap()).map_err(Error::new)?.checked_mul(1440).ok_or_else(|| source.error("span-days exceeds simulation time"))?); }
            "cast" => {
                validate_string_args(source,node,1,usize::MAX,&[("as",PropertyType::String)],false)?;
                let as_domain = node.prop("as").and_then(|value| value.as_string()).map(str::to_owned);
                for variable in positional_strings(node) { cast.push(a2_story::CastDef { variable: variable.to_owned(), as_domain: as_domain.clone() }); }
            }
            "weight" => {
                unique_child(source,node,&mut seen)?;
                validate_integer(source,node,1,false,&[],false)?;
                let value=u16::try_from(integer(node,0).unwrap()).map_err(Error::new)?;
                if value>1000 { return Err(source.error("story pattern weight must be at most 1000")); }
                weight=Some(value);
            }
            "cooldown-minutes" => { unique_child(source,node,&mut seen)?; validate_integer(source,node,1,false,&[],false)?; cooldown_minutes=Some(u16::try_from(integer(node,0).unwrap()).map_err(Error::new)?); }
            "present" => { unique_child(source,node,&mut seen)?; validate_string_args(source,node,1,1,&[],false)?; present=Some(string(node,0).unwrap().to_owned()); }
            other => return Err(source.error(format!("unknown story pattern field `{other}`"))),
        }
    }
    if !seen.contains("kind") { return Err(source.error("story pattern requires kind \"observe\"")); }
    if present.as_deref().is_some_and(str::is_empty) { return Err(source.error("story pattern present key cannot be empty")); }
    let tally = if at_least.is_some() || !per.is_empty() || distinct.is_some() || span_minutes.is_some() {
        Some(TallyDef { per, distinct, at_least: at_least.ok_or_else(|| source.error("a tally requires at-least"))?, span_minutes })
    } else { None };
    Ok(PatternDef {
        name: source.name()?.to_owned(),
        stages,
        unless,
        tally,
        cast,
        weight: weight.ok_or_else(|| source.error("story pattern requires weight"))?,
        cooldown_minutes: cooldown_minutes.unwrap_or(0),
        present: present.ok_or_else(|| source.error("story pattern requires present"))?,
    })
}

fn parse_stage(source: &SourceNode, node: &Node, negative: bool) -> Result<(StageDef,Option<[String;2]>)> {
    validate_shape(source,node,1,1,&[],true)?;
    let name = string(node, 0).filter(|name|!name.is_empty()).ok_or_else(|| source.error(format!("{} requires a name", node.name())))?.to_owned();
    let mut kinds = Vec::new();
    let mut binds = Vec::new();
    let mut where_ = Vec::new();
    let mut links = Vec::new();
    let mut boundaries=None;
    for clause in children(node) {
        match clause.name() {
            "kind" => { validate_string_args(source,clause,1,usize::MAX,&[],false)?; kinds.extend(positional_strings(clause).map(str::to_owned)); }
            "bind" => {
                validate_string_args(source,clause,2,usize::MAX,&[],false)?;
                let mut values = positional_strings(clause);
                let field = values.next().unwrap().to_owned();
                let variables = values.map(str::to_owned).collect::<Vec<_>>();
                binds.push(a2_story::BindDef { field, variables });
            }
            "where" => { validate_string_args(source,clause,1,1,&[],false)?; where_.push(string(clause,0).unwrap().to_owned()); }
            "because" => { validate_string_args(source,clause,1,1,&[],false)?; links.push(LinkDef::Because { stage: string(clause,0).unwrap().to_owned() }); }
            "directly-because" => { validate_string_args(source,clause,1,1,&[],false)?; links.push(LinkDef::DirectlyBecause { stage: string(clause,0).unwrap().to_owned() }); }
            "after" | "within" => {
                validate_string_args(source,clause,1,1,&[("days",PropertyType::Integer),("minutes",PropertyType::Integer)],false)?;
                if clause.prop("days").is_some()==clause.prop("minutes").is_some() { return Err(source.error(format!("{} needs exactly one of days= or minutes=",clause.name()))); }
                let target=string(clause,0).unwrap().to_owned();
                let raw=clause.prop("minutes").and_then(|value|value.as_integer()).or_else(||clause.prop("days").and_then(|value|value.as_integer().and_then(|days|days.checked_mul(1440)))).ok_or_else(||source.error(format!("{} needs days= or minutes=",clause.name())))?;
                if raw<0 { return Err(source.error(format!("{} duration must be nonnegative",clause.name()))); }
                let minutes=u32::try_from(raw).map_err(Error::new)?;
                if clause.name()=="after" { links.push(LinkDef::After { stage:target,minimum_minutes:minutes }); }
                else { links.push(LinkDef::Within { stage:target,maximum_minutes:minutes }); }
            }
            "between" => {
                if !negative { return Err(source.error("between is valid only inside unless")); }
                validate_string_args(source,clause,2,2,&[],false)?;
                if boundaries.is_some() { return Err(source.error("unless has one between clause")); }
                boundaries=Some([string(clause,0).unwrap().to_owned(),string(clause,1).unwrap().to_owned()]);
            }
            other => return Err(source.error(format!("unknown stage clause `{other}`"))),
        }
    }
    if negative&&!links.is_empty() { return Err(source.error("an unless stage uses between, not causal or time links")); }
    Ok((StageDef { name,kinds,binds,where_,links },boundaries))
}

#[derive(Clone,Copy)]
enum PropertyType { Bool, Integer, String }

fn validate_shape(source:&SourceNode,node:&Node,min:usize,max:usize,properties:&[(&str,PropertyType)],nested:bool)->Result<()> {
    let positional=node.entries().iter().filter(|entry|entry.name().is_none()).count();
    if positional<min||positional>max { return Err(source.error(format!("{} takes {min} to {max} positional argument(s)",node.name()))); }
    if !nested&&node.children().is_some() { return Err(source.error(format!("{} cannot contain a nested block",node.name()))); }
    let mut seen=std::collections::BTreeSet::new();
    for entry in node.entries().iter().filter(|entry|entry.name().is_some()) {
        let name=entry.name().unwrap();
        if !seen.insert(name) { return Err(source.error(format!("duplicate property {name} on {}",node.name()))); }
        let kind=properties.iter().find(|(known,_)|*known==name).map(|(_,kind)|*kind).ok_or_else(||source.error(format!("unknown property {name} on {}",node.name())))?;
        let valid=match kind { PropertyType::Bool=>entry.value().as_bool().is_some(),PropertyType::Integer=>entry.value().as_integer().is_some(),PropertyType::String=>entry.value().as_string().is_some() };
        if !valid { return Err(source.error(format!("invalid property type for {name} on {}",node.name()))); }
    }
    Ok(())
}

fn validate_string_args(source:&SourceNode,node:&Node,min:usize,max:usize,properties:&[(&str,PropertyType)],nested:bool)->Result<()> {
    validate_shape(source,node,min,max,properties,nested)?;
    if node.entries().iter().filter(|entry|entry.name().is_none()).any(|entry|entry.value().as_string().is_none()) { return Err(source.error(format!("{} arguments must be strings",node.name()))); }
    Ok(())
}

fn validate_integer(source:&SourceNode,node:&Node,count:usize,positive:bool,properties:&[(&str,PropertyType)],nested:bool)->Result<()> {
    validate_shape(source,node,count,count,properties,nested)?;
    let Some(value)=integer(node,0) else { return Err(source.error(format!("{} requires an integer",node.name()))); };
    if (positive&&value<=0)||(!positive&&value<0) { return Err(source.error(format!("{} requires a {}integer",node.name(),if positive{"positive "}else{"nonnegative "}))); }
    Ok(())
}

fn positional_strings(node:&Node)->impl Iterator<Item=&str> {
    node.entries().iter().filter(|entry|entry.name().is_none()).filter_map(|entry|entry.value().as_string())
}

fn unique_child(source:&SourceNode,node:&Node,seen:&mut std::collections::BTreeSet<&'static str>)->Result<()> {
    let name=match node.name() { "kind"=>"kind","distinct"=>"distinct","at-least"=>"at-least","span-days"=>"span-days","weight"=>"weight","cooldown-minutes"=>"cooldown-minutes","present"=>"present",_=>unreachable!() };
    if !seen.insert(name) { return Err(source.error(format!("story pattern has one {name} field"))); }
    Ok(())
}

fn parse_value_type(source: &SourceNode, name: &str) -> Result<ValueType> {
    match name {
        "number" => Ok(ValueType::Number),
        "bool" => Ok(ValueType::Bool),
        "fact" => Ok(ValueType::Fact),
        other if DOMAINS.contains(&other) => Ok(ValueType::Id(other.into())),
        other => Err(source.error(format!("unknown chronicle field type `{other}`"))),
    }
}

fn required_name(source: &SourceNode, node: &Node) -> Result<String> {
    string(node, 0).filter(|name| !name.is_empty()).map(str::to_owned).ok_or_else(|| source.error(format!("{} needs a name", node.name())))
}

fn optional(source: &SourceNode, node: &Node) -> Result<bool> {
    node.prop("optional").map(|value| value.as_bool().ok_or_else(|| source.error("optional must be boolean"))).transpose().map(|value| value.unwrap_or(false))
}

fn tables(content: &Content) -> Vec<TableDef> {
    let domain = |name: &str| DomainId(u16::try_from(DOMAINS.iter().position(|candidate| *candidate == name).expect("story domain exists")).expect("domain count fits"));
    let hidden = content.locations.iter().filter(|location| location.hidden && !content.is_retired(location.id))
        .map(|location| Value::Entity(a2_story::EntityId { domain: domain("location"), id: u32::from(location.id.0) })).collect();
    let books = content.items.iter().filter(|item| item.kind == ItemKind::Book && !content.is_retired(item.id))
        .map(|item| Value::Entity(a2_story::EntityId { domain: domain("item-kind"), id: u32::from(item.id.0) })).collect();
    vec![TableDef { name: "hidden".into(), values: hidden }, TableDef { name: "book".into(), values: books }]
}

fn constants(content: &Content) -> Vec<ConstantDef> {
    let mut result = Vec::new();
    macro_rules! add {
        ($domain:literal, $table:expr) => { for value in $table.iter() { result.push(ConstantDef { domain: $domain.into(), name: value.name.clone(), id: u32::from(value.id.0) }); } };
    }
    add!("location", content.locations);
    add!("item-kind", content.items);
    add!("fact", content.facts);
    add!("monster", content.monsters);
    add!("boss", content.bosses);
    add!("career", content.careers);
    add!("goal", content.goals);
    add!("condition", content.conditions);
    add!("pastime", content.pastimes);
    add!("trait", content.traits);
    add!("role", content.rel_rules);
    add!("quest", content.quests);
    add!("skill", content.skills);
    add!("water", content.waters);
    add!("chest", content.chests);
    add!("dwelling", content.dwellings);
    add!("trap", content.traps);
    add!("hidden-room", content.hidden_rooms);
    add!("pattern", content.patterns);
    result
}

/// Turns a content fact argument into the domain its pack schema assigns it.
pub fn fact_atom(content: &Content, kind: a2_base::ids::FactKindId, value: u32, position: usize, program: &Program) -> Result<Atom> {
    let fact = content.facts.get(kind.index()).ok_or_else(|| Error::new(format!("fact kind {} is outside the world pack", kind.0)))?;
    let argument = *fact.args.get(position).ok_or_else(|| Error::new(format!("fact `{}` has no argument {position}", fact.name)))?;
    let number = || i32::try_from(value).map(Atom::Number).map_err(Error::new);
    let domain = match argument {
        FactType::Location => Some("location"), FactType::Item => Some("item-kind"), FactType::Boss => Some("boss"), FactType::Player => Some("person"),
        FactType::Skill => Some("skill"), FactType::Quest => Some("quest"), FactType::Pattern => Some("pattern"), FactType::Monster => Some("monster"),
        FactType::Water => Some("water"), FactType::Chest => Some("chest"), FactType::Dwelling => Some("dwelling"), FactType::Trap => Some("trap"), FactType::Room => Some("hidden-room"), FactType::Occupation => Some("career"),
        FactType::Bool => return Ok(Atom::Bool(value != 0)),
        FactType::Phase | FactType::Aspect | FactType::Minutes | FactType::Level | FactType::Yield | FactType::Col | FactType::Time | FactType::Opinion | FactType::Power | FactType::Proficiency | FactType::Stock => return number(),
    };
    let domain = domain.expect("fact domain arm is exhaustive");
    let domain = program.domain_id(domain).ok_or_else(|| Error::new(format!("story program has no `{domain}` value domain")))?;
    Ok(Atom::Entity(a2_story::EntityId { domain, id: value }))
}
