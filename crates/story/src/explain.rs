use crate::{build::{AccessPath, BuildError, CompiledPattern, Program}, model::*};
use a2_base::ids::EventId;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation { pub pattern: String, pub trigger: String, pub steps: Vec<String>, pub cast: Vec<String> }

impl core::fmt::Display for Explanation {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "{}", self.pattern)?;
        writeln!(f, "  trigger  {}", self.trigger)?;
        for step in &self.steps { writeln!(f, "  then     {step}")?; }
        writeln!(f, "  cast {}", self.cast.join(", "))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WhyNot { pub event: EventId, pub matched: bool, pub stopped_at: Option<String>, pub nearest: Option<EventId>, pub detail: String }

pub(crate) fn explain(program: &Program, name: &str) -> Result<Explanation, BuildError> {
    let pattern = program.patterns.iter().find(|pattern| pattern.source.name == name).ok_or_else(|| BuildError(format!("unknown storylet `{name}`")))?;
    let trigger = stage_description(program, pattern, pattern.stages.len() - 1);
    let mut steps = Vec::new();
    for index in (0..pattern.stages.len() - 1).rev() { steps.push(stage_description(program, pattern, index)); }
    for negative in &pattern.negatives {
        let filters=negative.source.stage.where_.iter().map(|filter|format!("where {filter}")).collect::<Vec<_>>();
        steps.push(format!("unless {}: {} with {} = {} between {} and {}{}", negative.source.stage.name,
            negative.source.stage.kinds.join(", "), negative.key_field, negative.key_variable,
            negative.source.between[0], negative.source.between[1],
            if filters.is_empty(){String::new()}else{format!("; {}",filters.join("; "))}));
    }
    if let Some(tally) = &pattern.source.tally {
        let measure = tally.distinct.as_ref().map_or("instances".to_owned(), |value| format!("distinct {value}"));
        steps.push(format!("tally {measure} per {} at least {}{}", tally.per.join(", "), tally.at_least,
            tally.span_minutes.map_or(String::new(), |minutes| format!(" in {minutes} minutes"))));
    }
    let cast = pattern.source.cast.iter().map(|cast| cast.variable.clone()).collect();
    Ok(Explanation { pattern: pattern.source.name.clone(), trigger, steps, cast })
}

fn stage_description(program: &Program, pattern: &CompiledPattern, index: usize) -> String {
    let stage = &pattern.stages[index];
    let access = match &stage.access {
        AccessPath::Scan => "every event of its kind, in order".to_owned(),
        AccessPath::DirectCauses(later) => format!("direct causes of {}", pattern.stages[*later].source.name),
        AccessPath::Ancestors(later) => format!("ancestors of {} (at most eight links)", pattern.stages[*later].source.name),
        AccessPath::Lookup { field, variable } => format!("events with {field} = {variable}"),
    };
    let kind = if stage.source.kinds.is_empty() { "any cause".to_owned() } else { stage.source.kinds.join(", ") };
    let binds = stage.source.binds.iter().map(|bind| {
        let group_max=stage.kinds.iter().find_map(|kind|program.schemas.get(usize::from(kind.0))
            .and_then(|schema|schema.roles.get(&bind.field))
            .and_then(|value_type|match value_type {ValueType::Group {max,..}=>Some(*max),_=>None}));
        match group_max {
            Some(max)=>format!("{} <- {} (distinct group members, max {max})",bind.variables.join(", "),bind.field),
            None=>format!("{} <- {}",bind.variables.join(", "),bind.field),
        }
    }).collect::<Vec<_>>();
    let clauses = stage.source.where_.iter().map(|filter| format!("where {filter}")).chain(stage.source.links.iter().map(|link| match link {
        LinkDef::Because { stage } => format!("because {stage}"),
        LinkDef::DirectlyBecause { stage } => format!("directly-because {stage}"),
        LinkDef::After { stage, minimum_minutes } => format!("after {stage} by at least {minimum_minutes} minutes"),
        LinkDef::Within { stage, maximum_minutes } => format!("within {stage} by at most {maximum_minutes} minutes"),
    })).collect::<Vec<_>>();
    format!("{}  {access}  {kind}; {}; {}", stage.source.name, binds.join("; "), clauses.join("; "))
}

impl Program {
    pub fn why_not(&self, name: &str, events: &[Event], bindings: &std::collections::BTreeMap<String, Value>) -> Result<Vec<WhyNot>, crate::RecognitionError> {
        crate::recognize::why_not(self, name, events, bindings)
    }
}
