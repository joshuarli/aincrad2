//! The checks an episode must pass to be built. A flat card, one that restates a single event or names
//! half its people or claims a cause nobody recorded, does not compile.

use std::collections::BTreeSet;
use crate::{StoryError, build::{Compiler, Role, Stage, Type}, card::*, model::*};

fn fail<T>(message: String) -> Result<T, StoryError> { Err(StoryError(message)) }

/// Words that say one thing caused another. Only a stage that is a recorded cause licenses them, and a
/// precedent or circumstance, which are told as chronology, never does.
const CAUSAL_WORDS: [&str; 16] = ["because", "caused", "causing", "therefore", "so that", "as a result", "led to", "leading to", "due to", "owing to", "on account of", "for that reason", "hence", "thanks to", "as a consequence", "in consequence"];

fn causal_word(text: &str) -> Option<&'static str> {
    let lowered = text.to_lowercase();
    CAUSAL_WORDS.iter().copied().find(|word| {
        let mut from = 0;
        while let Some(at) = lowered[from..].find(word) {
            let (start, end) = (from + at, from + at + word.len());
            let edge = |character: Option<char>| character.is_none_or(|character| !character.is_alphanumeric());
            if edge(lowered[..start].chars().next_back()) && edge(lowered[end..].chars().next()) { return true; }
            from = start + 1;
        }
        false
    })
}

/// Visits the parts of a line, those inside spans too when asked. A span is visited as itself and then by its words.
fn walk<'a>(parts: &'a [Part], inside_spans: bool, found: &mut impl FnMut(&'a Part)) {
    for part in parts {
        match part {
            Part::Span(_, inner) => if inside_spans { found(part); walk(inner, inside_spans, found); },
            other => found(other),
        }
    }
}

impl CardPlan {
    /// Every line of the card with the name of its slot.
    fn slots(&self) -> Vec<(&'static str, &[Part])> {
        let mut slots = vec![("title", self.title.as_slice()), ("lead", self.lead.as_slice())];
        if let Some(dek) = &self.dek { slots.push(("dek", dek)); }
        slots.extend(self.beats.iter().map(|(_, parts)| ("beat", parts.as_slice())));
        slots.extend(self.feels.iter().map(|(_, parts)| ("feel", parts.as_slice())));
        slots.extend(self.whys.iter().map(|why| (why.kind.name(), why.parts.as_slice())));
        slots.extend(self.outcomes.iter().map(|(_, parts)| ("outcome", parts.as_slice())));
        slots
    }

    pub(crate) fn check(&self, compiler: &Compiler<'_>, roles: &[Role], stages: &[Stage]) -> Result<(), StoryError> {
        let person = compiler.program().domain_id("person");
        let is_person = |value_type: Type| matches!(value_type, Type::Id(domain) if Some(domain) == person);

        // What the lead says when only the stages every match has are found: the words outside every span.
        let mut named = BTreeSet::new();
        let mut nouns = 0usize;
        let mut distinct: Vec<&Part> = Vec::new();
        walk(&self.lead, false, &mut |part| {
            if matches!(part, Part::Text(_)) { return; }
            if !distinct.contains(&part) { distinct.push(part); }
            match part {
                Part::Variable(variable) => { named.insert(*variable); if !is_person(compiler.variables[*variable].1) && !matches!(compiler.variables[*variable].1, Type::Number) { nouns += 1; } }
                Part::Roster(role) => { named.insert(roles[*role].variable); }
                Part::Stage(_, StageWhat::Place | StageWhat::Count) => nouns += 1,
                Part::Stage(stage, StageWhat::Field(field)) => if !is_person(stages[*stage].fields[*field].1) && !matches!(stages[*stage].fields[*field].1, Type::Event | Type::Fact | Type::Group(..)) { nouns += 1; },
                _ => {}
            }
        });
        if named.len() < 2 { return fail(format!("lead names {} of the story's parts outside optional spans; it must name at least two", named.len())); }
        if nouns == 0 { return fail("lead names no place, item, amount or count besides its people".into()); }
        if distinct.len() < 3 { return fail(format!("lead has {} distinct token(s) outside optional spans; it needs at least three", distinct.len())); }

        let mut titled = false;
        walk(&self.title, false, &mut |part| titled |= matches!(part, Part::Variable(_) | Part::Roster(_)));
        if !titled { return fail("title names none of the story's parts".into()); }

        // Every part but a roster is told in some line; a required one outside every span.
        for role in roles.iter().filter(|role| role.many.is_none()) {
            let mut told = false;
            for (_, parts) in self.slots().into_iter().filter(|(name, _)| *name != "title") {
                walk(parts, role.optional, &mut |part| told |= matches!(part, Part::Variable(variable) if *variable == role.variable));
            }
            if !told { return fail(format!("role `{}` is never told: the lead, the dek, a reason, a beat or an ending must name it", role.name)); }
        }

        let cites_a_cause = compiler.source.stages.iter().any(|stage| stage.links.iter().any(|link| matches!(link.kind, LinkKind::Because | LinkKind::DirectlyBecause)));
        for (name, parts) in self.slots() {
            let chronology = matches!(name, "precedent" | "circumstance");
            let mut said = None;
            walk(parts, true, &mut |part| if let Part::Text(text) = part && said.is_none() { said = causal_word(text); });
            if let Some(word) = said && (chronology || !cites_a_cause) {
                return fail(format!("{name} says \"{word}\", a causal word; {}", if chronology { "a precedent or circumstance is told as chronology" } else { "no stage cites a cause with `because` or `directly-because`" }));
            }
        }

        let ends_with_outcome = self.dek.as_ref().is_some_and(|dek| { let mut uses = false; walk(dek, true, &mut |part| uses |= matches!(part, Part::Outcome)); uses });
        let always_ends = self.outcomes.iter().any(|(at, _)| matches!(at, OutcomeAt::Stage(stage) if !stages[*stage].optional))
            || (self.outcomes.iter().any(|(at, _)| *at == OutcomeAt::Lapsed) && self.outcomes.iter().any(|(at, _)| *at == OutcomeAt::Open));
        if ends_with_outcome && !always_ends {
            return fail("dek tells {outcome}, but no ending is kept for a stage every match has".into());
        }
        Ok(())
    }
}
