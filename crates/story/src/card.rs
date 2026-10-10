//! The words of an episode. A storylet that has a `lead` is told as a card: a title, a lead,
//! a dek, beats, reasons and an ending, all written with tokens that this module checks
//! against the pattern when the program is built and fills in from a match when a card is told.
//!
//! A match says what was recognised; a card is that match with everything attached as of the
//! moment being told. Nothing here is saved: a card is computed again whenever it is told.

use crate::{StoryError, build::{Compiler, Role, Stage}, model::*};

fn fail<T>(message: String) -> Result<T, StoryError> { Err(StoryError(message)) }

/// What of a stage's events a token reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StageWhat {
    Place,
    /// The stage's event told as the chronicle tells it.
    Sentence,
    /// The part of the day the event fell in.
    TimeOfDay,
    Day,
    /// How many events a folded stage found.
    Count,
    FirstDay,
    LastDay,
    /// How many days a folded stage's events run over, first day to last counted: "four days".
    Span,
    /// The recorded reasons of the event; a motive line reads them and no other line may.
    Reasons,
    /// A field of the event, by its place in the stage's field list.
    Field(usize),
}

/// What must have been found for a span of words to be told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Guard {
    Variable(usize),
    Roster(usize),
    Stage(usize),
    /// A field of a stage's event that is there and not zero: an amount that was taken, an item that was.
    Field(usize, usize),
    /// A folded stage that found more than one event.
    Again(usize),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Part {
    Text(String),
    /// A variable's value in the match.
    Variable(usize),
    /// The distinct values a folded stage found for a role, a few named and the rest counted.
    Roster(usize),
    Stage(usize, StageWhat),
    /// How many events a folded stage found, with the noun that agrees with the number: "one theft", "three thefts".
    Counted(usize, String, String),
    /// The time between two stages' events, in days.
    Gap(usize, usize),
    /// The same, said from the later event's side.
    Since(usize, usize),
    AsOfDay,
    Outcome,
    Span(Guard, Vec<Part>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OutcomeAt { Stage(usize), Lapsed, Open }

#[derive(Clone, Debug)]
pub struct PlannedWhy { pub kind: WhyKind, pub from: Option<usize>, pub parts: Vec<Part> }

/// An episode's words with their tokens resolved against its pattern.
#[derive(Clone, Debug)]
pub struct CardPlan {
    pub title: Vec<Part>,
    pub lead: Vec<Part>,
    pub dek: Option<Vec<Part>>,
    pub beats: Vec<(usize, Vec<Part>)>,
    pub feels: Vec<(usize, Vec<Part>)>,
    pub whys: Vec<PlannedWhy>,
    pub why_gap: Option<String>,
    pub outcomes: Vec<(OutcomeAt, Vec<Part>)>,
}

/// Where a line is told, which decides the tokens it may use and what is implied to have been found.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Slot { Title, Lead, Dek, Beat(usize), Why(WhyKind, Option<usize>), Outcome(usize) }

impl Compiler<'_> {
    /// Resolves an episode's words. `stages` are borrowed mutably only because reading a field of a stage's
    /// event adds it to the stage's list of fields.
    pub(crate) fn card(&self, words: &EpisodeDef, roles: &[Role], stages: &mut [Stage]) -> Result<CardPlan, StoryError> {
        let source = self.source;
        if words.title.is_empty() || words.lead.is_empty() { return fail("an episode needs a title and a lead".into()); }
        let index_of = |name: &str| source.stages.iter().position(|stage| stage.name == name).ok_or_else(|| StoryError(format!("names unknown stage `{name}`")));
        let trigger = self.core;
        let compile = |text: &str, slot: Slot, guards: Vec<Guard>, stages: &mut [Stage]| -> Result<Vec<Part>, StoryError> {
            self.parts(text, slot, guards, roles, stages).map_err(|error| StoryError(format!("{}: `{text}`", error.0)))
        };
        let title = compile(&words.title, Slot::Title, Vec::new(), stages).map_err(|error| StoryError(format!("title {}", error.0)))?;
        let lead = compile(&words.lead, Slot::Lead, Vec::new(), stages).map_err(|error| StoryError(format!("lead {}", error.0)))?;
        let mut beats = Vec::new();
        for beat in &words.beats {
            let stage = index_of(&beat.stage)?;
            if beats.iter().any(|(known, _)| *known == stage) { return fail(format!("has two beats for stage `{}`", beat.stage)); }
            beats.push((stage, compile(&beat.text, Slot::Beat(stage), vec![Guard::Stage(stage)], stages)?));
        }
        let mut feels = Vec::new();
        for feel in &words.feels {
            let stage = index_of(&feel.stage)?;
            if feels.iter().any(|(known, _)| *known == stage) { return fail(format!("has two feelings for stage `{}`", feel.stage)); }
            if source.stages[stage].phase != Some(Phase::Feeling) { return fail(format!("tells a feeling at stage `{}`, which is not in the feeling phase", feel.stage)); }
            feels.push((stage, compile(&feel.text, Slot::Beat(stage), vec![Guard::Stage(stage)], stages)?));
        }
        let mut whys = Vec::new();
        for why in &words.whys {
            let from = why.from.as_deref().map(index_of).transpose()?;
            if why.kind != WhyKind::Motive && from.is_none() { return fail(format!("{} is told from a stage and names none", why.kind.name())); }
            let guards = from.map(|stage| vec![Guard::Stage(stage)]).unwrap_or_default();
            // A motive without a source is the core's.
            let from = if why.kind == WhyKind::Motive { Some(from.unwrap_or(trigger)) } else { from };
            let slot = Slot::Why(why.kind, from);
            whys.push(PlannedWhy { kind: why.kind, from, parts: compile(&why.text, slot, guards, stages)? });
        }
        // A precedent or circumstance read from a stage every match has is there whenever the card is; a motive, and anything read from an
        // optional stage, is there only if the record has it. Where nothing is surely there, the card says what the record lacks.
        let surely = whys.iter().any(|why| why.kind != WhyKind::Motive && why.from.is_some_and(|stage| !source.stages[stage].optional));
        if !surely && words.why_gap.is_none() { return fail("gives no reason that is surely there and does not say what the record lacks: write a precedent or circumstance from a stage every match has, or a `why-gap`".into()); }
        if surely && words.why_gap.is_some() { return fail("gives a reason that is surely there and also says the record lacks one".into()); }
        if words.why_gap.as_deref().is_some_and(|gap| gap.is_empty() || gap.contains('{')) { return fail("says what the record lacks in plain words, with no tokens".into()); }
        let mut outcomes: Vec<(OutcomeAt, Vec<Part>)> = Vec::new();
        for outcome in &words.outcomes {
            let (at, guards) = match &outcome.when {
                OutcomeWhen::Stage(name) => { let stage = index_of(name)?; (OutcomeAt::Stage(stage), vec![Guard::Stage(stage)]) }
                OutcomeWhen::Lapsed => (OutcomeAt::Lapsed, Vec::new()),
                OutcomeWhen::Open => (OutcomeAt::Open, Vec::new()),
            };
            if outcomes.iter().any(|(known, _)| *known == at) { return fail("tells one ending twice".into()); }
            if !matches!(at, OutcomeAt::Stage(_)) && !source.stages[trigger + 1..].iter().any(|stage| words.outcomes.iter().any(|outcome| outcome.when == OutcomeWhen::Stage(stage.name.clone()))) {
                return fail("tells a lapsed or open ending, which needs a stage after the core with an ending of its own to wait for".into());
            }
            let slot = Slot::Outcome(match at { OutcomeAt::Stage(stage) => stage, _ => trigger });
            outcomes.push((at, compile(&outcome.text, slot, guards, stages)?));
        }
        let awaits = outcomes.iter().any(|(at, _)| matches!(at, OutcomeAt::Stage(stage) if *stage > trigger));
        if awaits && !(outcomes.iter().any(|(at, _)| *at == OutcomeAt::Lapsed) && outcomes.iter().any(|(at, _)| *at == OutcomeAt::Open)) {
            return fail("awaits something after its core and so says how it stands while it is open and when it lapsed: write both a `lapsed` and an `open` outcome".into());
        }
        outcomes.sort_by_key(|(at, _)| match at { OutcomeAt::Stage(stage) => *stage, _ => usize::MAX });
        let dek = words.dek.as_deref().map(|text| compile(text, Slot::Dek, Vec::new(), stages)).transpose().map_err(|error| StoryError(format!("dek {}", error.0)))?;
        let plan = CardPlan { title, lead, dek, beats, feels, whys, why_gap: words.why_gap.clone(), outcomes };
        plan.check(self, roles, stages)?;
        Ok(plan)
    }

    /// Resolves the tokens of one line.
    fn parts(&self, text: &str, slot: Slot, guards: Vec<Guard>, roles: &[Role], stages: &mut [Stage]) -> Result<Vec<Part>, StoryError> {
        let mut guards = guards;
        self.parts_in(text, slot, &mut guards, roles, stages)
    }

    fn parts_in(&self, text: &str, slot: Slot, guards: &mut Vec<Guard>, roles: &[Role], stages: &mut [Stage]) -> Result<Vec<Part>, StoryError> {
        let mut parts = Vec::new();
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            if open > 0 { parts.push(Part::Text(rest[..open].to_owned())); }
            // Spans nest: `{?victim| from {victim}}` holds a token of its own.
            let mut depth = 0usize;
            let mut close = None;
            for (at, character) in rest[open..].char_indices() {
                match character { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { close = Some(open + at); break; } } _ => {} }
            }
            let close = close.ok_or_else(|| StoryError("has an unclosed token".into()))?;
            let token = &rest[open + 1..close];
            if let Some(span) = token.strip_prefix('?') {
                let (key, words) = span.split_once('|').ok_or_else(|| StoryError(format!("span `{{{token}}}` is written {{?name|words}}")))?;
                let guard = self.guard(key, roles, stages)?;
                guards.push(guard);
                let inner = self.parts_in(words, slot, guards, roles, stages);
                guards.pop();
                parts.push(Part::Span(guard, inner?));
            } else {
                parts.push(self.token(token, slot, guards, roles, stages)?);
            }
            rest = &rest[close + 1..];
        }
        if !rest.is_empty() { parts.push(Part::Text(rest.to_owned())); }
        Ok(parts)
    }

    fn guard(&self, key: &str, roles: &[Role], stages: &mut [Stage]) -> Result<Guard, StoryError> {
        if let Some(stage) = self.source.stages.iter().position(|stage| stage.name == key) { return Ok(Guard::Stage(stage)); }
        if let Some((stage_name, field)) = key.split_once('.') {
            let stage = self.stage_index(stage_name)?;
            if field == "again" {
                if !self.source.stages[stage].many { return fail(format!("span is kept for `{key}`, and stage `{stage_name}` is not `many`")); }
                return Ok(Guard::Again(stage));
            }
            let field = self.field(&mut stages[stage], field)?.ok_or_else(|| StoryError(format!("span is kept for `{key}`, and stage `{stage_name}` has no such field")))?;
            return Ok(Guard::Field(stage, field));
        }
        if let Some(index) = roles.iter().position(|role| role.name == key) {
            return Ok(if roles[index].many.is_some() { Guard::Roster(index) } else { Guard::Variable(roles[index].variable) });
        }
        self.variables.iter().position(|(known, _)| known == key).map(Guard::Variable).ok_or_else(|| StoryError(format!("span is kept for `{key}`, which is no stage, role or variable")))
    }

    fn stage_index(&self, name: &str) -> Result<usize, StoryError> {
        self.source.stages.iter().position(|stage| stage.name == name).ok_or_else(|| StoryError(format!("token names unknown stage `{name}`")))
    }

    /// Whether a stage's event can be missing, so that a token reading it needs a span kept for it.
    fn may_lack(&self, stage: usize) -> bool { self.source.stages[stage].optional }

    fn token(&self, token: &str, slot: Slot, guards: &[Guard], roles: &[Role], stages: &mut [Stage]) -> Result<Part, StoryError> {
        let told_stage = |stage: usize| -> Result<(), StoryError> {
            if self.may_lack(stage) && !guards.contains(&Guard::Stage(stage)) { return fail(format!("reads stage `{}`, which may be absent: write it inside {{?{}|…}}", self.source.stages[stage].name, self.source.stages[stage].name)); }
            Ok(())
        };
        if token == "outcome" {
            if slot != Slot::Dek { return fail("`{outcome}` belongs to the dek".into()); }
            return Ok(Part::Outcome);
        }
        if token == "as-of.day" { return Ok(Part::AsOfDay); }
        if let Some(counted) = token.strip_prefix('#') {
            let (count, nouns) = counted.split_once(' ').ok_or_else(|| StoryError(format!("`{{{token}}}` is written {{#stage.count one|many}}")))?;
            let (singular, plural) = nouns.split_once('|').ok_or_else(|| StoryError(format!("`{{{token}}}` is written {{#stage.count one|many}}")))?;
            let stage = count.strip_suffix(".count").map(|name| self.stage_index(name)).transpose()?.ok_or_else(|| StoryError(format!("`{{{token}}}` counts `stage.count`")))?;
            if !self.source.stages[stage].many { return fail(format!("`{{{token}}}` counts a stage that is not `many`")); }
            told_stage(stage)?;
            return Ok(Part::Counted(stage, singular.to_owned(), plural.to_owned()));
        }
        for (word, gap) in [(".gap ", true), (".since ", false)] {
            if let Some((from, to)) = token.split_once(word) {
                let (from, to) = (self.stage_index(from)?, self.stage_index(to)?);
                if from == to { return fail(format!("`{{{token}}}` measures a stage against itself")); }
                told_stage(from)?;
                told_stage(to)?;
                return Ok(if gap { Part::Gap(from, to) } else { Part::Since(from, to) });
            }
        }
        if let Some((stage_name, what)) = token.split_once('.') {
            let stage = self.stage_index(stage_name)?;
            told_stage(stage)?;
            let folded = self.source.stages[stage].many;
            let what = match what {
                "place" => StageWhat::Place,
                "sentence" => StageWhat::Sentence,
                "time-of-day" => StageWhat::TimeOfDay,
                "day" => StageWhat::Day,
                "count" | "first-day" | "last-day" | "span" if !folded => return fail(format!("`{{{token}}}` counts a stage that is not `many`")),
                "count" => StageWhat::Count,
                "first-day" => StageWhat::FirstDay,
                "last-day" => StageWhat::LastDay,
                "span" => StageWhat::Span,
                "reasons" => {
                    if !matches!(slot, Slot::Why(WhyKind::Motive, _)) { return fail("`.reasons` belongs to a motive line".into()); }
                    StageWhat::Reasons
                }
                "people" => {
                    let role = roles.iter().position(|role| role.stage == Some(stage)).ok_or_else(|| StoryError(format!("`{{{token}}}`: no roster is bound by stage `{stage_name}`")))?;
                    return Ok(Part::Roster(role));
                }
                field => {
                    let index = self.field(&mut stages[stage], field)?.ok_or_else(|| StoryError(format!("`{{{token}}}`: stage `{stage_name}` has no `{field}`")))?;
                    StageWhat::Field(index)
                }
            };
            if matches!(slot, Slot::Why(WhyKind::Precedent | WhyKind::Circumstance, _)) && what == StageWhat::Reasons { return fail("only a motive reads reasons".into()); }
            return Ok(Part::Stage(stage, what));
        }
        if let Some(index) = roles.iter().position(|role| role.name == token) {
            let role = &roles[index];
            if role.many.is_some() {
                let stage = role.stage.expect("a roster has its folded stage");
                if self.may_lack(stage) && !guards.contains(&Guard::Roster(index)) && !guards.contains(&Guard::Stage(stage)) { return fail(format!("roster `{token}` may be empty: write it inside {{?{token}|…}}")); }
                return Ok(Part::Roster(index));
            }
            if role.optional && !guards.contains(&Guard::Variable(role.variable)) && !self.told_by_its_stage(role.variable, guards) { return fail(format!("role `{token}` is optional: write it inside {{?{token}|…}}")); }
            return Ok(Part::Variable(role.variable));
        }
        let variable = self.variables.iter().position(|(known, _)| known == token).filter(|variable| self.binders_known(*variable)).ok_or_else(|| StoryError(format!("has unknown token `{{{token}}}`")))?;
        if self.firm_binders[variable].is_none() && !guards.contains(&Guard::Variable(variable)) && !self.told_by_its_stage(variable, guards) { return fail(format!("`{{{token}}}` may be unbound: write it inside {{?{token}|…}}")); }
        Ok(Part::Variable(variable))
    }

    /// Whether a line is guarded by the stage that binds the variable: where that stage was found, the variable is there.
    fn told_by_its_stage(&self, variable: usize, guards: &[Guard]) -> bool {
        self.binding[variable].iter().any(|stage| guards.contains(&Guard::Stage(*stage)))
    }

    fn binders_known(&self, variable: usize) -> bool { !self.binding[variable].is_empty() }
}
