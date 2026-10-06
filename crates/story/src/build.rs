use std::collections::{BTreeMap, BTreeSet};
use crate::{expr::{self, Expr}, model::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildError(pub String);

impl core::fmt::Display for BuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for BuildError {}

#[derive(Clone, Debug)]
pub(crate) struct CompiledSchema {
    pub id: KindId,
    pub name: String,
    pub roles: BTreeMap<String, ValueType>,
    pub optional_roles: BTreeSet<String>,
    pub fields: BTreeMap<String, ValueType>,
    pub optional_fields: BTreeSet<String>,
    pub caused: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum AccessPath { Scan, DirectCauses(usize), Ancestors(usize), Lookup { field: String, variable: String } }

#[derive(Clone, Debug)]
pub(crate) struct CompiledStage {
    pub source: StageDef,
    pub kinds: Vec<KindId>,
    pub filters: Vec<Expr>,
    pub access: AccessPath,
}

#[derive(Clone, Debug)]
pub(crate) struct CompiledNegative {
    pub source: NegativeDef,
    pub kinds: Vec<KindId>,
    pub filters: Vec<Expr>,
    pub key_field: String,
    pub key_variable: String,
}

#[derive(Clone, Debug)]
pub(crate) struct CompiledPattern { pub source: PatternDef, pub stages: Vec<CompiledStage>, pub negatives: Vec<CompiledNegative> }

#[derive(Clone, Debug)]
pub struct Program {
    pub definition: ProgramDef,
    pub(crate) schemas: Vec<CompiledSchema>,
    pub(crate) domain_ids: BTreeMap<String, DomainId>,
    pub(crate) constants: BTreeMap<String, Value>,
    pub(crate) tables: BTreeMap<String, Vec<Value>>,
    pub(crate) patterns: Vec<CompiledPattern>,
    pub(crate) kinds_by_name: BTreeMap<String, KindId>,
}

impl Program {
    pub fn build(definition: ProgramDef) -> Result<Self, BuildError> {
        let domain_names = definition.domains.iter().map(|domain| domain.name.clone()).collect::<Vec<_>>();
        let domain_positions = unique_names(&domain_names, "value domain")?;
        let domain_ids = domain_positions.into_iter().map(|(name, index)| (name, DomainId(u16::try_from(index).expect("domain count fits u16")))).collect::<BTreeMap<_, _>>();
        let mut schema_names = BTreeSet::new();
        let mut schemas = Vec::new();
        let mut kinds_by_name = BTreeMap::new();
        for (index, schema) in definition.schemas.iter().enumerate() {
            if !schema_names.insert(schema.kind.clone()) { return fail(format!("duplicate chronicle schema `{}`", schema.kind)); }
            let id = KindId(u16::try_from(index).map_err(|_| BuildError("chronicle kind capacity exhausted".into()))?);
            let roles = fields_map(&schema.roles.iter().map(|role| (role.name.clone(), role.value_type.clone())).collect::<Vec<_>>(), &schema.kind, "role")?;
            let optional_roles = schema.roles.iter().filter(|role| role.optional).map(|role| role.name.clone()).collect();
            let fields = fields_map(&schema.fields.iter().map(|field| (field.name.clone(), field.value_type.clone())).collect::<Vec<_>>(), &schema.kind, "field")?;
            let optional_fields = schema.fields.iter().filter(|field| field.optional).map(|field| field.name.clone()).collect();
            for role in &schema.roles { validate_type(&role.value_type, &domain_ids, &schema.kind)?; }
            for field in &schema.fields { validate_type(&field.value_type, &domain_ids, &schema.kind)?; }
            kinds_by_name.insert(schema.kind.clone(), id);
            schemas.push(CompiledSchema { id, name: schema.kind.clone(), roles, optional_roles, fields, optional_fields, caused: schema.caused });
        }
        let mut constants = BTreeMap::new();
        for constant in &definition.constants {
            let domain = *domain_ids.get(&constant.domain).ok_or_else(|| BuildError(format!("constant `{}` names unknown domain `{}`", constant.name, constant.domain)))?;
            let key = expr::constant_key(&constant.domain, &constant.name);
            if constants.insert(key.clone(), Value::Entity(EntityId { domain, id: constant.id })).is_some() { return fail(format!("duplicate constant `{key}`")); }
        }
        let mut tables = BTreeMap::new();
        for table in &definition.tables {
            if tables.insert(table.name.clone(), table.values.clone()).is_some() { return fail(format!("duplicate content table `{}`", table.name)); }
        }
        let mut names = BTreeSet::new();
        let mut patterns = Vec::new();
        for pattern in &definition.patterns {
            if !names.insert(pattern.name.clone()) { return fail(format!("duplicate storylet `{}`", pattern.name)); }
            patterns.push(compile_pattern(pattern, &schemas, &kinds_by_name, &domain_ids, &constants, &tables)?);
        }
        Ok(Self { definition, schemas, domain_ids, constants, tables, patterns, kinds_by_name })
    }

    pub fn kind_id(&self, name: &str) -> Option<KindId> { self.kinds_by_name.get(name).copied() }
    pub fn domain_id(&self, name: &str) -> Option<DomainId> { self.domain_ids.get(name).copied() }
    pub fn schema_def(&self, name: &str) -> Option<&EventSchemaDef> { self.definition.schemas.iter().find(|schema| schema.kind == name) }
    pub(crate) fn schema(&self, id: KindId) -> Option<&CompiledSchema> { self.schemas.get(usize::from(id.0)).filter(|schema| schema.id == id) }

    pub fn validate_event(&self, event: &Event) -> Result<(), RecognitionEventError> {
        if self.domain_ids.get("location") != Some(&event.place.domain) {
            return Err(RecognitionEventError::WrongType { event: event.id, field: "event place".into() });
        }
        let schema = self.schema(event.kind).ok_or(RecognitionEventError::UnknownKind(event.kind))?;
        validate_event_map(&event.roles, &schema.roles, &schema.optional_roles, &self.domain_ids, event.id, "role")?;
        validate_event_map(&event.fields, &schema.fields, &schema.optional_fields, &self.domain_ids, event.id, "field")?;
        if !schema.caused && !event.direct_causes.is_empty() { return Err(RecognitionEventError::UnexpectedCauses(event.id)); }
        for cause in &event.direct_causes {
            if *cause == event.id { return Err(RecognitionEventError::SelfCause(event.id)); }
        }
        Ok(())
    }

    pub fn explain(&self, name: &str) -> Result<crate::Explanation, BuildError> {
        crate::explain::explain(self, name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecognitionEventError {
    UnknownKind(KindId), MissingValue { event: a2_base::ids::EventId, field: String },
    UnexpectedValue { event: a2_base::ids::EventId, field: String },
    WrongType { event: a2_base::ids::EventId, field: String },
    UnexpectedCauses(a2_base::ids::EventId), SelfCause(a2_base::ids::EventId),
}

impl core::fmt::Display for RecognitionEventError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownKind(kind) => write!(f, "event uses unknown chronicle kind {}", kind.0),
            Self::MissingValue { event, field } => write!(f, "event {} has no required {field}", event.0),
            Self::UnexpectedValue { event, field } => write!(f, "event {} carries undeclared {field}", event.0),
            Self::WrongType { event, field } => write!(f, "event {} has the wrong type for {field}", event.0),
            Self::UnexpectedCauses(event) => write!(f, "event {} records causes for a kind that declares none", event.0),
            Self::SelfCause(event) => write!(f, "event {} names itself as a cause", event.0),
        }
    }
}

fn compile_pattern(
    pattern: &PatternDef,
    schemas: &[CompiledSchema],
    kinds_by_name: &BTreeMap<String, KindId>,
    domain_ids: &BTreeMap<String, DomainId>,
    constants: &BTreeMap<String, Value>,
    tables: &BTreeMap<String, Vec<Value>>,
) -> Result<CompiledPattern, BuildError> {
    if pattern.stages.is_empty() { return fail(format!("storylet `{}` has no stages", pattern.name)); }
    if pattern.cast.is_empty() { return fail(format!("storylet `{}` has no cast", pattern.name)); }
    unique_names(&pattern.stages.iter().map(|stage| stage.name.clone()).collect::<Vec<_>>(), "stage")?;
    let stage_indices: BTreeMap<String, usize> = pattern.stages.iter().enumerate().map(|(index, stage)| (stage.name.clone(), index)).collect();
    let mut stage_kinds = Vec::new();
    let mut stage_filters = Vec::new();
    for stage in &pattern.stages {
        let kinds = resolve_kinds(&stage.kinds, kinds_by_name)?;
        if kinds.is_empty() && stage.kinds.iter().any(|kind| !kind.is_empty()) { return fail(format!("storylet `{}` stage `{}` has no event kinds", pattern.name, stage.name)); }
        validate_stage_bindings(stage, &kinds, schemas, domain_ids)?;
        let filters = parse_filters(pattern, stage, constants, tables)?;
        stage_kinds.push(kinds);
        stage_filters.push(filters);
    }
    let trigger = pattern.stages.len() - 1;
    let mut known = BTreeMap::<String, ValueType>::new();
    add_bindings(&pattern.stages[trigger], &stage_kinds[trigger], schemas, domain_ids, &mut known, &pattern.name)?;
    let mut accesses = vec![AccessPath::Scan; pattern.stages.len()];
    for stage_index in (0..trigger).rev() {
        let stage = &pattern.stages[stage_index];
        let links_from_later: Vec<_> = pattern.stages[stage_index + 1..].iter().flat_map(|later| later.links.iter().map(move |link| (later, link)))
            .filter(|(_, link)| link_stage(link).is_some_and(|name| name == stage.name)).collect();
        let cause_link = links_from_later.iter().find_map(|(later, link)| match link {
            LinkDef::DirectlyBecause { .. } => Some(AccessPath::DirectCauses(stage_indices[&later.name])),
            LinkDef::Because { .. } => Some(AccessPath::Ancestors(stage_indices[&later.name])),
            _ => None,
        });
        let lookup = lookup_access(stage, &stage_kinds[stage_index], schemas, &known)?;
        accesses[stage_index] = if let Some(path) = cause_link { path } else if let Some(path) = lookup { path }
            else { return fail(format!("storylet `{}` stage `{}` cannot bind backwards; unbound variables: {}", pattern.name, stage.name, stage.binds.iter().flat_map(|binding| binding.variables.iter()).filter(|name| !known.contains_key(*name)).cloned().collect::<Vec<_>>().join(", "))); };
        for (later, link) in &links_from_later {
            if let Some(source) = link_stage(link) {
                let source_index = *stage_indices.get(source).ok_or_else(|| BuildError(format!("storylet `{}` stage `{}` refers to unknown stage `{source}`", pattern.name, stage.name)))?;
                if source_index >= stage_indices[&later.name] { return fail(format!("storylet `{}` stage `{}` must refer to an earlier stage", pattern.name, later.name)); }
            }
        }
        check_filters_bound(stage, &stage_kinds[stage_index], schemas, &stage_filters[stage_index], &known, pattern, &stage_indices, stage_index)?;
        add_bindings(stage, &stage_kinds[stage_index], schemas, domain_ids, &mut known, &pattern.name)?;
    }
    let trigger_stage = &pattern.stages[trigger];
    check_filters_bound(trigger_stage, &stage_kinds[trigger], schemas, &stage_filters[trigger], &known, pattern, &stage_indices, trigger)?;
    let mut stages = Vec::new();
    for (index, source) in pattern.stages.iter().enumerate() {
        stages.push(CompiledStage { source: source.clone(), kinds: stage_kinds[index].clone(), filters: stage_filters[index].clone(), access: accesses[index].clone() });
    }
    let negatives = compile_negatives(pattern, schemas, kinds_by_name, domain_ids, constants, tables, &known, &stage_indices)?;
    validate_tally(pattern, &known, domain_ids)?;
    for cast in &pattern.cast {
        if !known.contains_key(&cast.variable) { return fail(format!("storylet `{}` casts unbound variable `{}`", pattern.name, cast.variable)); }
        if let Some(domain) = &cast.as_domain { if !domain_ids.contains_key(domain) { return fail(format!("storylet `{}` casts variable `{}` as unknown domain `{domain}`", pattern.name, cast.variable)); } }
    }
    if let Some(tally) = &pattern.tally {
        if tally.per.is_empty() || tally.at_least == 0 { return fail(format!("storylet `{}` tally needs a key and a positive threshold", pattern.name)); }
        if let Some(variable) = &tally.distinct { if !known.contains_key(variable) { return fail(format!("storylet `{}` tally counts unbound variable `{variable}`", pattern.name)); } }
        if pattern.cast.iter().any(|cast| !tally.per.contains(&cast.variable)) { return fail(format!("storylet `{}` tally cast must be drawn from its key", pattern.name)); }
    }
    Ok(CompiledPattern { source: pattern.clone(), stages, negatives })
}

fn compile_negatives(
    pattern: &PatternDef, schemas: &[CompiledSchema], kinds_by_name: &BTreeMap<String, KindId>, domain_ids: &BTreeMap<String, DomainId>,
    constants: &BTreeMap<String, Value>, tables: &BTreeMap<String, Vec<Value>>, known: &BTreeMap<String, ValueType>, stage_indices: &BTreeMap<String, usize>,
) -> Result<Vec<CompiledNegative>, BuildError> {
    let mut out = Vec::new();
    for negative in &pattern.unless {
        let stage = &negative.stage;
        let kinds = resolve_kinds(&stage.kinds, kinds_by_name)?;
        if !stage_indices.contains_key(&negative.between[0]) || !stage_indices.contains_key(&negative.between[1]) { return fail(format!("storylet `{}` negative stage `{}` names an unknown boundary", pattern.name, stage.name)); }
        if stage_indices[&negative.between[0]] >= stage_indices[&negative.between[1]] { return fail(format!("storylet `{}` negative stage `{}` boundaries are out of order", pattern.name, stage.name)); }
        validate_stage_bindings(stage, &kinds, schemas, domain_ids)?;
        let filters = parse_filters(pattern, stage, constants, tables)?;
        let mut key = None;
        for binding in &stage.binds {
            for variable in &binding.variables {
                if !known.contains_key(variable) { return fail(format!("storylet `{}` negative stage `{}` uses unbound variable `{variable}`", pattern.name, stage.name)); }
            }
            if key.is_none() {
                if let Some(variable) = binding.variables.iter().find(|variable| known.contains_key(*variable)) {
                    let value_type = field_type(&binding.field, &kinds, schemas)?;
                    if matches!(value_type, ValueType::Number | ValueType::Bool | ValueType::Time) { return fail(format!("storylet `{}` negative stage `{}` has no keyed id binding", pattern.name, stage.name)); }
                    key = Some((binding.field.clone(), variable.clone()));
                }
            }
        }
        let (key_field, key_variable) = key.ok_or_else(|| BuildError(format!("storylet `{}` negative stage `{}` has no keyed binding", pattern.name, stage.name)))?;
        for expression in &filters { check_expr_names(expression, stage, &kinds, schemas, known, pattern, stage_indices, usize::MAX)?; }
        out.push(CompiledNegative { source: negative.clone(), kinds, filters, key_field, key_variable });
    }
    Ok(out)
}

fn validate_tally(pattern: &PatternDef, known: &BTreeMap<String, ValueType>, domains: &BTreeMap<String, DomainId>) -> Result<(), BuildError> {
    for variable in pattern.tally.as_ref().into_iter().flat_map(|tally| tally.per.iter().chain(tally.distinct.iter())) {
        let Some(value_type) = known.get(variable) else { return fail(format!("storylet `{}` tally uses unbound variable `{variable}`", pattern.name)); };
        if matches!(value_type, ValueType::Number | ValueType::Bool | ValueType::Time) { return fail(format!("storylet `{}` tally key `{variable}` must be an id or fact", pattern.name)); }
    }
    for cast in &pattern.cast {
        if let Some(domain) = &cast.as_domain {
            let expected = *domains.get(domain).expect("cast domain validated by caller");
            let actual = known.get(&cast.variable).and_then(|value_type| match value_type { ValueType::Id(name) => domains.get(name).copied(), _ => None });
            if actual.is_some_and(|actual| actual != expected) { return fail(format!("storylet `{}` casts `{}` as the wrong domain", pattern.name, cast.variable)); }
        }
    }
    Ok(())
}

fn parse_filters(pattern: &PatternDef, stage: &StageDef, constants: &BTreeMap<String, Value>, tables: &BTreeMap<String, Vec<Value>>) -> Result<Vec<Expr>, BuildError> {
    let mut out = Vec::new();
    for source in &stage.where_ {
        let expression = expr::parse(source).map_err(|error| BuildError(format!("storylet `{}` stage `{}` has invalid expression `{source}`: {error:?}", pattern.name, stage.name)))?;
        validate_function_names(&expression, tables, pattern, stage)?;
        let mut names = BTreeSet::new(); expression.names(&mut names);
        for name in names {
            if name.contains(':') && !constants.contains_key(&name) { return fail(format!("storylet `{}` stage `{}` names unknown content id `{name}`", pattern.name, stage.name)); }
        }
        out.push(expression);
    }
    Ok(out)
}

fn validate_function_names(expression: &Expr, tables: &BTreeMap<String, Vec<Value>>, pattern: &PatternDef, stage: &StageDef) -> Result<(), BuildError> {
    if let Expr::Call { name, args } = expression {
        if !matches!(name.as_str(), "eq" | "ne" | "lt" | "le" | "ge" | "gt" | "and" | "or" | "not") && !tables.contains_key(name) {
            return fail(format!("storylet `{}` stage `{}` calls unknown content table `{name}`", pattern.name, stage.name));
        }
        for arg in args { validate_function_names(arg, tables, pattern, stage)?; }
    }
    Ok(())
}

fn check_filters_bound(stage: &StageDef, kinds: &[KindId], schemas: &[CompiledSchema], filters: &[Expr], known: &BTreeMap<String, ValueType>, pattern: &PatternDef, stage_indices: &BTreeMap<String, usize>, current_index: usize) -> Result<(), BuildError> {
    for expression in filters { check_expr_names(expression, stage, kinds, schemas, known, pattern, stage_indices, current_index)?; }
    Ok(())
}

fn check_expr_names(expression: &Expr, stage: &StageDef, kinds: &[KindId], schemas: &[CompiledSchema], known: &BTreeMap<String, ValueType>, pattern: &PatternDef, stage_indices: &BTreeMap<String, usize>, current_index: usize) -> Result<(), BuildError> {
    let mut names = BTreeSet::new(); expression.names(&mut names);
    let stage_binding_names: BTreeSet<_> = stage.binds.iter().flat_map(|binding| binding.variables.iter().cloned()).collect();
    for name in names {
        if name.contains(':') || name.starts_with("event.") || name.starts_with("time.") || name.starts_with("place.") { continue; }
        if let Some((stage_name, field)) = name.split_once('.') {
            let Some(index) = stage_indices.get(stage_name) else { return fail(format!("storylet `{}` stage `{}` references unknown stage `{stage_name}`", pattern.name, stage.name)); };
            if *index > current_index { continue; }
            if !pattern.stages[*index].binds.iter().any(|binding| binding.field == field) && field != "event" && field != "time" && field != "place" {
                return fail(format!("storylet `{}` stage `{}` reads unbound field `{name}`", pattern.name, stage.name));
            }
            continue;
        }
        let current_has_field = field_type(&name, kinds, schemas).is_ok();
        if current_has_field { continue; }
        if !known.contains_key(&name) && !stage_binding_names.contains(&name) { return fail(format!("storylet `{}` stage `{}` reads unbound variable `{name}`", pattern.name, stage.name)); }
    }
    Ok(())
}

fn validate_stage_bindings(stage: &StageDef, kinds: &[KindId], schemas: &[CompiledSchema], domains: &BTreeMap<String, DomainId>) -> Result<(), BuildError> {
    let mut fields = BTreeSet::new();
    for binding in &stage.binds {
        if !fields.insert(binding.field.clone()) { return fail(format!("stage `{}` binds field `{}` twice", stage.name, binding.field)); }
        let ty = field_type(&binding.field, kinds, schemas)?;
        if binding.variables.is_empty() { return fail(format!("stage `{}` binds `{}` without a variable", stage.name, binding.field)); }
        match ty {
            ValueType::Group { domain, max } => {
                if usize::from(max) > 64 { return fail(format!("stage `{}` group binding can have more than 64 choices", stage.name)); }
                if binding.variables.len() > usize::from(max) { return fail(format!("stage `{}` binds {} members of `{}` whose largest size is {max}", stage.name, binding.variables.len(), binding.field)); }
                if binding.variables.len() > 1 && combinations(usize::from(max), binding.variables.len()) > 64 { return fail(format!("stage `{}` group binding exceeds 64 choices", stage.name)); }
                if !domains.contains_key(&domain) { return fail(format!("stage `{}` uses unknown group domain `{domain}`", stage.name)); }
            }
            _ if binding.variables.len() != 1 => return fail(format!("stage `{}` binds multiple variables from non-group field `{}`", stage.name, binding.field)),
            _ => {}
        }
    }
    Ok(())
}

fn add_bindings(stage: &StageDef, kinds: &[KindId], schemas: &[CompiledSchema], domains: &BTreeMap<String, DomainId>, known: &mut BTreeMap<String, ValueType>, pattern: &str) -> Result<(), BuildError> {
    for binding in &stage.binds {
        let mut ty = field_type(&binding.field, kinds, schemas)?;
        if let ValueType::Group { domain, .. } = &ty { ty = ValueType::Id(domain.clone()); }
        for variable in &binding.variables {
            if let Some(previous) = known.get(variable) {
                if previous != &ty { return fail(format!("storylet `{pattern}` binds `{variable}` with incompatible types")); }
            } else { known.insert(variable.clone(), ty.clone()); }
        }
    }
    let _ = domains;
    Ok(())
}

fn lookup_access(stage: &StageDef, kinds: &[KindId], schemas: &[CompiledSchema], known: &BTreeMap<String, ValueType>) -> Result<Option<AccessPath>, BuildError> {
    for binding in &stage.binds {
        let Some(variable) = binding.variables.iter().find(|variable| known.contains_key(*variable)) else { continue; };
        let ty = field_type(&binding.field, kinds, schemas)?;
        if matches!(ty, ValueType::Number | ValueType::Bool | ValueType::Time) { continue; }
        return Ok(Some(AccessPath::Lookup { field: binding.field.clone(), variable: variable.clone() }));
    }
    Ok(None)
}

fn field_type(name: &str, kinds: &[KindId], schemas: &[CompiledSchema]) -> Result<ValueType, BuildError> {
    match name {
        "event" => return Ok(ValueType::Event),
        "time" => return Ok(ValueType::Time),
        "place" => return Ok(ValueType::Id("location".into())),
        _ => {}
    }
    let mut found: Option<ValueType> = None;
    for kind in kinds {
        let schema = schemas.get(usize::from(kind.0)).ok_or_else(|| BuildError(format!("unknown chronicle kind {}", kind.0)))?;
        let ty = schema.roles.get(name).or_else(|| schema.fields.get(name)).cloned().or_else(|| {
            let (base, suffix) = name.rsplit_once('-')?;
            if !matches!(schema.roles.get(base).or_else(|| schema.fields.get(base)), Some(ValueType::Fact)) { return None; }
            match suffix {
                "kind" => Some(ValueType::Id("fact".into())),
                "first" | "second" => Some(ValueType::Any),
                _ => None,
            }
        }).ok_or_else(|| BuildError(format!("chronicle kind `{}` has no role or field `{name}`", schema.name)))?;
        if found.as_ref().is_some_and(|previous| previous != &ty) { return fail(format!("field `{name}` has different types in the same stage's kinds")); }
        found = Some(ty);
    }
    found.ok_or_else(|| BuildError(format!("field `{name}` is not declared by any event kind")))
}

fn resolve_kinds(names: &[String], kinds_by_name: &BTreeMap<String, KindId>) -> Result<Vec<KindId>, BuildError> {
    names.iter().map(|name| kinds_by_name.get(name).copied().ok_or_else(|| BuildError(format!("unknown chronicle kind `{name}`")))).collect()
}

fn link_stage(link: &LinkDef) -> Option<&str> { match link { LinkDef::Because { stage } | LinkDef::DirectlyBecause { stage } | LinkDef::After { stage, .. } | LinkDef::Within { stage, .. } => Some(stage) } }

fn validate_type(ty: &ValueType, domains: &BTreeMap<String, DomainId>, schema: &str) -> Result<(), BuildError> {
    match ty {
        ValueType::Id(domain) | ValueType::Group { domain, .. } if !domains.contains_key(domain) => fail(format!("chronicle schema `{schema}` names unknown value domain `{domain}`")),
        ValueType::Group { max: 0, .. } => fail(format!("chronicle schema `{schema}` has a group role with max=0")),
        _ => Ok(()),
    }
}

fn fields_map(fields: &[(String, ValueType)], kind: &str, category: &str) -> Result<BTreeMap<String, ValueType>, BuildError> {
    let mut out = BTreeMap::new();
    for (name, ty) in fields { if name.is_empty() || out.insert(name.clone(), ty.clone()).is_some() { return fail(format!("chronicle schema `{kind}` repeats or omits a {category} name")); } }
    Ok(out)
}

fn validate_event_map(values: &BTreeMap<String, Value>, declared: &BTreeMap<String, ValueType>, optional: &BTreeSet<String>, domains: &BTreeMap<String, DomainId>, event: a2_base::ids::EventId, category: &str) -> Result<(), RecognitionEventError> {
    for (name, ty) in declared {
        let Some(value) = values.get(name) else { if optional.contains(name) { continue; } return Err(RecognitionEventError::MissingValue { event, field: format!("{category} `{name}`") }); };
        if !value_matches(value, ty, domains) { return Err(RecognitionEventError::WrongType { event, field: format!("{category} `{name}`") }); }
    }
    if let Some(name) = values.keys().find(|name| !declared.contains_key(*name)) { return Err(RecognitionEventError::UnexpectedValue { event, field: format!("{category} `{name}`") }); }
    Ok(())
}

fn value_matches(value: &Value, ty: &ValueType, domains: &BTreeMap<String, DomainId>) -> bool { match (value, ty) {
    (Value::Number(_), ValueType::Number) | (Value::Bool(_), ValueType::Bool) | (Value::Fact(_), ValueType::Fact) => true,
    (Value::Entity(value), ValueType::Id(domain)) => domains.get(domain) == Some(&value.domain),
    (Value::Fact(_), ValueType::Any) | (Value::Entity(_), ValueType::Any) | (Value::Number(_), ValueType::Any) | (Value::Bool(_), ValueType::Any) => true,
    (Value::Group(values), ValueType::Group { domain, max }) => values.len() <= usize::from(*max) && values.windows(2).all(|pair| pair[0] < pair[1]) && values.iter().all(|value| domains.get(domain) == Some(&value.domain)),
    (Value::Event(_), ValueType::Event) | (Value::Time(_), ValueType::Time) => true,
    _ => false,
} }

fn unique_names(names: &[String], category: &str) -> Result<BTreeMap<String, usize>, BuildError> {
    let mut found = BTreeMap::new();
    for (index, name) in names.iter().enumerate() {
        if name.is_empty() || found.insert(name.clone(), index).is_some() { return fail(format!("empty or duplicate {category} name `{name}`")); }
    }
    Ok(found)
}

fn combinations(n: usize, k: usize) -> usize {
    if k > n { return 0; }
    let k = k.min(n - k);
    (0..k).fold(1_usize, |count, index| count.saturating_mul(n - index) / (index + 1))
}

fn fail<T>(message: String) -> Result<T, BuildError> { Err(BuildError(message)) }
