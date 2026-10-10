//! KDL reader for the story pack: observer patterns, the words they are told in, and the
//! fixtures every pattern is checked against whenever the pack is compiled.

use std::collections::{BTreeMap, BTreeSet};
use hashbrown::HashMap;
use std::path::{Path, PathBuf};
use a2_base::{SimTime, ids::EventId};
use a2_content::{ChronicleDomain, ChronicleValueType, Content, FactType, ItemKind};
use a2_story::{BeatDef, BindDef, PairDef, Standing, CastDef, Chapter, ConstantDef, DomainId, EntityId, EpisodeDef, Event, FieldDef, Form, Glue, HistoryDef, LinkDef, LinkKind, NegativeDef, OutcomeDef, OutcomeWhen, PatternDef, Phase, Program, ProgramDef, RoleDef, SchemaDef, StageDef, StoryPack, TableDef, TallyDef, ToldDef, Value, ValueType, WhyDef, WhyKind};
use crate::{Error, Result, kdl::Node, source::{self, Facet, SourceNode, children, integer, string}};

/// Compiles the observation half of the content into its independent story pack. The
/// pack carries the fingerprint of the world pack whose chronicle kinds and ids its
/// program was checked against. Every storylet of the tree must come with a fixture,
/// and every fixture, of the tree or of an overlay, must hold.
pub fn compile(tree: &Path, overlays: &[PathBuf], world: &Content) -> Result<StoryPack> {
    let authored: Vec<SourceNode> = source::read_facet(tree, Facet::Story)?.into_iter().flat_map(|file| file.nodes).collect();
    let mut tried = Vec::new();
    for path in overlays {
        if let Some(file)=source::read_overlay(path,Facet::Story)? { tried.extend(file.nodes); }
    }
    let mut patterns = Vec::new();
    let mut fixtures = Vec::new();
    let mut glue = None;
    for source in authored.iter().chain(&tried) {
        match source.category() {
            "storylet" => patterns.push(parse_pattern(source)?),
            "fixture" => fixtures.push(source),
            "words" => if glue.replace(parse_glue(source)?).is_some() { return Err(source.error("the pack's words for cards are declared once")); },
            other => return Err(source.error(format!("unknown story declaration `{other}`"))),
        }
    }
    let field = |name:&String,value_type:ChronicleValueType,optional:bool| FieldDef {name:name.clone(),optional,value_type:match value_type {
        ChronicleValueType::Number=>ValueType::Number,
        ChronicleValueType::Fact=>ValueType::Fact,
        ChronicleValueType::Id(domain)=>ValueType::Id(domain.name().into()),
        ChronicleValueType::Group {max}=>ValueType::Group {domain:ChronicleDomain::Person.name().into(),max},
    }};
    let schemas = world.chronicle_kinds.iter().map(|kind| SchemaDef {
        kind:kind.name.clone(),caused:kind.schema.caused,
        fields:kind.schema.roles.iter().map(|role|field(&role.name,role.value_type,role.optional)).chain(kind.schema.fields.iter().map(|slot|field(&slot.name,slot.value_type,slot.optional))).collect(),
    }).collect();
    let definition = ProgramDef { domains: ChronicleDomain::ALL.iter().map(|(_, name)| (*name).to_owned()).collect(), constants: constants(world), schemas, tables: tables(world), patterns, glue: glue.unwrap_or_default() };
    let program = Program::build(definition.clone()).map_err(Error::new)?;
    let telling = Telling::read(tree)?;
    for source in authored.iter().chain(&tried).filter(|source| source.category() == "storylet") { check_words(source, world, &program, &telling)?; }
    for source in &fixtures { check_fixture(source, world, &program)?; }
    for source in authored.iter().filter(|source| source.category() == "storylet") {
        let proven = |clause: &str| fixtures.iter().any(|fixture| string(&fixture.node, 0) == string(&source.node, 0) && children(&fixture.node).iter().any(|node| node.name() == clause));
        if !proven("expect") || !proven("miss") { return Err(source.error("a storylet enters the pack with a fixture that expects a match and one that names what a near miss lacked")); }
        let name = string(&source.node, 0).unwrap_or_default();
        let pattern = program.pattern_id(name).map(|index| &program.definition.patterns[usize::from(index)]);
        if let Some(episode) = pattern.and_then(|pattern| pattern.episode.as_ref()) {
            if !proven("expect-lead") { return Err(source.error("an episode enters the pack with its golden words: a fixture that says its lead with `expect-lead`")); }
            if episode.outcomes.iter().any(|outcome| outcome.when == OutcomeWhen::Lapsed) {
                let stands = |standing: &str| fixtures.iter().filter(|fixture| string(&fixture.node, 0) == string(&source.node, 0)).flat_map(|fixture| children(&fixture.node)).any(|node| node.name() == "expect-outcome" && node.prop("standing").and_then(|value| value.as_string()) == Some(standing));
                for standing in ["settled", "open", "lapsed"] {
                    if !stands(standing) { return Err(source.error(format!("an episode that awaits something enters the pack with a fixture that expects its ending when {standing}: `expect-outcome` with standing=\"{standing}\""))); }
                }
            }
            if episode.whys.iter().any(|why| why.kind != WhyKind::Motive) && !proven("miss-why") { return Err(source.error("an episode that gives a precedent or circumstance enters the pack with a fixture that names where it must not be told: `miss-why`")); }
        }
    }
    Ok(StoryPack { world_fingerprint: world.fingerprint(), definition })
}

/// The words cards are glued with: how a gap between events is said, how a roster runs over and how the day is divided.
fn parse_glue(source: &SourceNode) -> Result<Glue> {
    let mut glue = Glue::default();
    for node in children(&source.node) {
        let text = || { validate_string_args(source, node, 1, 1, &[], false)?; Ok::<String, Error>(string(node, 0).expect("validated").to_owned()) };
        match node.name() {
            "same-day" => glue.same_day = text()?,
            "one-day" => glue.one_day = text()?,
            "days" => glue.days = text()?,
            "day-after" => glue.day_after = text()?,
            "days-after" => glue.days_after = text()?,
            "more" => glue.more = text()?,
            "separator" => glue.separator = text()?,
            "last-separator" => glue.last_separator = text()?,
            "also-this-stretch" => glue.also_this_stretch = text()?,
            "day-part" => {
                validate_shape(source, node, 2, 2, &[], false)?;
                let hour = integer(node, 0).and_then(|hour| u8::try_from(hour).ok()).ok_or_else(|| source.error("a part of the day begins at an hour from 0 to 23"))?;
                let words = string(node, 1).filter(|words| !words.is_empty()).ok_or_else(|| source.error("a part of the day has words"))?;
                glue.day_parts.push((hour, words.to_owned()));
            }
            other => return Err(source.error(format!("unknown word for cards `{other}`"))),
        }
    }
    Ok(glue)
}

/// What the telling pack says of each chronicle kind, read from its source: the words of each wording and the frame of the kind.
struct Telling { sentences: BTreeMap<String, String>, frames: BTreeMap<String, String>, present: bool }

impl Telling {
    fn read(tree: &Path) -> Result<Self> {
        let mut telling = Telling { sentences: BTreeMap::new(), frames: BTreeMap::new(), present: false };
        for file in source::read_facet(tree, Facet::Telling)? {
            for node in file.nodes.iter().filter(|source| source.category() == "sentence") {
                let (Some(kind), Some(words)) = (string(&node.node, 0), string(&node.node, 1)) else { continue; };
                telling.present = true;
                telling.sentences.insert(kind.to_owned(), words.to_owned());
                if let Some(frame) = node.node.prop("frame").and_then(|value| value.as_string()) { telling.frames.insert(kind.to_owned(), frame.to_owned()); }
            }
        }
        Ok(telling)
    }

    /// Every wording of a kind: its own sentence, and `<kind>-2` and on.
    fn wordings<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a String> {
        self.sentences.iter().filter(move |(name, _)| name.as_str() == kind || name.strip_prefix(kind).and_then(|rest| rest.strip_prefix('-')).is_some_and(|rest| !rest.is_empty() && rest.chars().all(|character| character.is_ascii_digit()))).map(|(_, words)| words)
    }
}

/// A line with its tokens and spans taken out, to compare what is said and not who it is said of.
fn skeleton(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for character in text.chars() {
        match character {
            '{' => { if depth == 0 { out.push('_'); } depth += 1; }
            '}' => depth = depth.saturating_sub(1),
            _ if depth > 0 => {}
            other => out.push(other),
        }
    }
    out.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ").trim_matches(|character: char| !character.is_alphanumeric() && character != '_').to_owned()
}

/// The checks on an episode's words that need the telling pack: a lead is more than the chronicle's sentence for one of its events,
/// and a motive is told only of an event that records why it happened.
fn check_words(source: &SourceNode, world: &Content, program: &Program, telling: &Telling) -> Result<()> {
    let name = source.name()?;
    let Some(pattern) = program.pattern_id(name).map(|index| &program.definition.patterns[usize::from(index)]) else { return Ok(()); };
    let Some(episode) = &pattern.episode else { return Ok(()); };
    if !telling.present { return Ok(()); }
    let lead = skeleton(&episode.lead);
    for stage in &pattern.stages {
        for kind in &stage.kinds {
            if telling.wordings(kind).any(|words| skeleton(words) == lead) {
                return Err(source.error(format!("lead restates the chronicle's own sentence for `{kind}`; a lead says who, what, where and when across the episode")));
            }
        }
    }
    for why in episode.whys.iter().filter(|why| why.kind == WhyKind::Motive) {
        let stage = match &why.from { Some(from) => pattern.stages.iter().find(|stage| stage.name == *from), None => pattern.stages.last() };
        for kind in stage.into_iter().flat_map(|stage| &stage.kinds) {
            let records_why = world.chronicle_kinds.iter().find(|known| known.name == *kind).is_some_and(|known| known.schema.decided_by.is_some())
                || telling.frames.get(kind).is_some_and(|frame| matches!(frame.as_str(), "chose" | "answered" | "acted"));
            if !records_why { return Err(source.error(format!("a motive is told of `{kind}`, which records no reason of its own: it is only ever an ambient intention, or something that befell"))); }
        }
    }
    Ok(())
}

fn parse_pattern(source: &SourceNode) -> Result<PatternDef> {
    validate_shape(source,&source.node,1,1,&[],true)?;
    let mut pattern = PatternDef { name: source.name()?.to_owned(), ..PatternDef::default() };
    let mut per = Vec::new();
    let (mut distinct, mut at_least, mut span_minutes, mut weight) = (None, None, None, None);
    let mut seen = BTreeSet::new();
    let mut episode = EpisodeDef::default();
    let mut has_words = false;
    let number = |node: &Node| u32::try_from(integer(node,0).expect("validated")).map_err(|_|source.error(format!("{} is outside its valid range",node.name())));
    for node in children(&source.node) {
        match node.name() {
            "form" => { unique_child(source,node,&mut seen)?; validate_string_args(source,node,1,1,&[],false)?; pattern.form=Some(Form::parse(string(node,0).expect("validated")).ok_or_else(||source.error("form is episode, habit or moment"))?); }
            "family" => { unique_child(source,node,&mut seen)?; validate_string_args(source,node,1,1,&[],false)?; pattern.family=Some(string(node,0).expect("validated").to_owned()); }
            "stakes" => { unique_child(source,node,&mut seen)?; validate_integer(source,node,false)?; pattern.stakes=u16::try_from(integer(node,0).expect("validated")).map_err(|_|source.error("stakes are points, at most 65535"))?; }
            "role" => {
                validate_string_args(source,node,2,2,&[("optional",PropertyType::Bool),("many",PropertyType::Integer)],false)?;
                let many=node.prop("many").and_then(|value|value.as_integer()).map(|shown|u8::try_from(shown).ok().filter(|shown|*shown>0).ok_or_else(||source.error("a roster shows 1 to 255 names"))).transpose()?;
                pattern.roles.push(RoleDef { name: string(node,0).expect("validated").to_owned(), variable: string(node,1).expect("validated").to_owned(), optional: node.prop("optional").and_then(|value|value.as_bool()).unwrap_or(false), many });
            }
            "identity" => { unique_child(source,node,&mut seen)?; validate_string_args(source,node,1,usize::MAX,&[],false)?; pattern.identity=positional_strings(node).map(str::to_owned).collect(); }
            "episode-gap" => {
                unique_child(source,node,&mut seen)?;
                validate_string_args(source,node,0,0,&[("days",PropertyType::Integer)],false)?;
                let days=node.prop("days").and_then(|value|value.as_integer()).filter(|days|*days>0).ok_or_else(||source.error("episode-gap needs days=<a positive number>"))?;
                pattern.episode_gap_minutes=Some(days.checked_mul(1440).and_then(|minutes|u32::try_from(minutes).ok()).ok_or_else(||source.error("episode-gap exceeds simulation time"))?);
            }
            "title" | "lead" | "dek" | "why-gap" => {
                unique_child(source,node,&mut seen)?;
                validate_string_args(source,node,1,1,&[],false)?;
                let text=string(node,0).expect("validated").to_owned();
                has_words=true;
                match node.name() { "title" => episode.title=text, "lead" => episode.lead=text, "dek" => episode.dek=Some(text), _ => episode.why_gap=Some(text) }
            }
            "beat" | "feel" => {
                validate_string_args(source,node,2,2,&[],false)?;
                has_words=true;
                let line=BeatDef { stage: string(node,0).expect("validated").to_owned(), text: string(node,1).expect("validated").to_owned() };
                if node.name()=="beat" { episode.beats.push(line) } else { episode.feels.push(line) }
            }
            "why" => {
                validate_string_args(source,node,2,2,&[("from",PropertyType::String)],false)?;
                has_words=true;
                let kind=WhyKind::parse(string(node,0).expect("validated")).ok_or_else(||source.error("a reason is a motive, a precedent or a circumstance"))?;
                episode.whys.push(WhyDef { kind, from: node.prop("from").and_then(|value|value.as_string()).map(str::to_owned), text: string(node,1).expect("validated").to_owned() });
            }
            "outcome" => {
                validate_string_args(source,node,2,2,&[],false)?;
                has_words=true;
                let when=match string(node,0).expect("validated") { "lapsed" => OutcomeWhen::Lapsed, "open" => OutcomeWhen::Open, stage => OutcomeWhen::Stage(stage.to_owned()) };
                episode.outcomes.push(OutcomeDef { when, text: string(node,1).expect("validated").to_owned() });
            }
            "kind" => {
                unique_child(source,node,&mut seen)?;
                validate_string_args(source,node,1,1,&[],false)?;
                // Recognition that changes its holder's state would have to run inside the simulation, and nothing does yet.
                if string(node,0)!=Some("observe") { return Err(source.error("the story pack holds only patterns of kind \"observe\"")); }
            }
            "stage" => pattern.stages.push(parse_stage(source,node,false)?.0),
            "unless" => {
                let (stage,between)=parse_stage(source,node,true)?;
                pattern.unless.push(NegativeDef { stage, between: between.ok_or_else(|| source.error("unless requires a between clause"))? });
            }
            "per" => { validate_string_args(source,node,1,usize::MAX,&[],false)?; per.extend(positional_strings(node).map(str::to_owned)); }
            "distinct" => { unique_child(source,node,&mut seen)?; validate_string_args(source,node,1,1,&[],false)?; distinct=Some(string(node,0).expect("validated").to_owned()); }
            "at-least" => { unique_child(source,node,&mut seen)?; validate_integer(source,node,true)?; at_least=Some(number(node)?); }
            "span-days" => { unique_child(source,node,&mut seen)?; validate_integer(source,node,true)?; span_minutes=Some(number(node)?.checked_mul(1440).ok_or_else(|| source.error("span-days exceeds simulation time"))?); }
            "cast" => {
                validate_string_args(source,node,1,usize::MAX,&[("as",PropertyType::String)],false)?;
                let as_domain = node.prop("as").and_then(|value| value.as_string()).map(str::to_owned);
                pattern.cast.extend(positional_strings(node).map(|variable| CastDef { variable: variable.to_owned(), as_domain: as_domain.clone() }));
            }
            "weight" => {
                unique_child(source,node,&mut seen)?;
                validate_integer(source,node,false)?;
                weight=Some(u16::try_from(integer(node,0).expect("validated")).ok().filter(|weight|*weight<=1000).ok_or_else(||source.error("story pattern weight must be at most 1000"))?);
            }
            "cooldown-minutes" => { unique_child(source,node,&mut seen)?; validate_integer(source,node,false)?; pattern.cooldown_minutes=number(node)?; }
            "required" => { unique_child(source,node,&mut seen)?; validate_shape(source,node,0,0,&[],false)?; pattern.required=true; }
            // A line told of whoever holds one of the named cast variables; the last string is the line.
            "told" => {
                validate_string_args(source,node,2,usize::MAX,&[("many",PropertyType::String)],false)?;
                let mut of: Vec<String> = positional_strings(node).map(str::to_owned).collect();
                let text = of.pop().expect("validated");
                let many = node.prop("many").and_then(|value| value.as_string()).map(str::to_owned);
                pattern.told.push(ToldDef { of, text, many });
            }
            "history" => { validate_string_args(source,node,2,2,&[],false)?; pattern.history.push(HistoryDef { chapter: Chapter::parse(string(node,0).expect("validated")).ok_or_else(||source.error("history speaks in the company, work, consequences, reach or nerve chapter"))?, text: string(node,1).expect("validated").to_owned() }); }
            other => return Err(source.error(format!("unknown story pattern field `{other}`"))),
        }
    }
    if !seen.contains("kind") { return Err(source.error("story pattern requires kind \"observe\"")); }
    pattern.weight = weight.ok_or_else(|| source.error("story pattern requires weight"))?;
    if has_words {
        if episode.lead.is_empty() || episode.title.is_empty() { return Err(source.error("an episode is told with a title and a lead, and neither can be left out")); }
        pattern.episode = Some(episode);
    }
    if at_least.is_some() || !per.is_empty() || distinct.is_some() || span_minutes.is_some() {
        pattern.tally = Some(TallyDef { per, distinct, at_least: at_least.ok_or_else(|| source.error("a tally requires at-least"))?, span_minutes });
    }
    Ok(pattern)
}

fn parse_stage(source: &SourceNode, node: &Node, negative: bool) -> Result<(StageDef,Option<[String;2]>)> {
    validate_shape(source,node,1,1,&[],true)?;
    let name = string(node, 0).filter(|name|!name.is_empty()).ok_or_else(|| source.error(format!("{} requires a name", node.name())))?.to_owned();
    let mut stage = StageDef { name, ..StageDef::default() };
    let mut between=None;
    for clause in children(node) {
        let first = || string(clause,0).expect("validated").to_owned();
        match clause.name() {
            "phase" if !negative => { validate_string_args(source,clause,1,1,&[],false)?; stage.phase=Some(Phase::parse(&first()).ok_or_else(||source.error("a phase is setup, act, complication, turn, resolution, aftermath or feeling"))?); }
            "optional" if !negative => { validate_shape(source,clause,0,0,&[],false)?; stage.optional=true; }
            "many" if !negative => { validate_shape(source,clause,0,0,&[],false)?; stage.many=true; }
            "unordered" if !negative => { validate_shape(source,clause,0,0,&[],false)?; stage.unordered=true; }
            "kind" => { validate_string_args(source,clause,1,usize::MAX,&[],false)?; stage.kinds.extend(positional_strings(clause).map(str::to_owned)); }
            "bind" => {
                validate_string_args(source,clause,2,usize::MAX,&[],false)?;
                let mut values = positional_strings(clause).map(str::to_owned);
                stage.binds.push(BindDef { field: values.next().expect("validated"), variables: values.collect(), whole: false });
            }
            // The whole of a group field in one variable, to be joined to the same group elsewhere or asked about with `member`.
            "bind-group" if !negative => {
                validate_string_args(source,clause,2,2,&[],false)?;
                stage.binds.push(BindDef { field: first(), variables: vec![string(clause,1).expect("validated").to_owned()], whole: true });
            }
            // Two fields that name the same two people in either order, as a wedding names its spouses.
            "bind-pair" if !negative => {
                validate_string_args(source,clause,4,4,&[],false)?;
                let names: Vec<String> = positional_strings(clause).map(str::to_owned).collect();
                stage.pairs.push(PairDef { fields: [names[0].clone(), names[1].clone()], variables: [names[2].clone(), names[3].clone()] });
            }
            // How long after the core event a stage is awaited; it is read forward when a card is told.
            "horizon" if !negative => {
                validate_string_args(source,clause,0,0,&[("days",PropertyType::Integer)],false)?;
                let days=clause.prop("days").and_then(|value|value.as_integer()).filter(|days|*days>0).ok_or_else(||source.error("horizon needs days=<a positive number>"))?;
                stage.horizon_minutes=Some(days.checked_mul(1440).and_then(|minutes|u32::try_from(minutes).ok()).ok_or_else(||source.error("horizon exceeds simulation time"))?);
            }
            "where" => { validate_string_args(source,clause,1,1,&[],false)?; stage.filters.push(first()); }
            "because" => { validate_string_args(source,clause,1,1,&[],false)?; stage.links.push(LinkDef { kind: LinkKind::Because, stage: first(), minutes: 0 }); }
            "directly-because" => { validate_string_args(source,clause,1,1,&[],false)?; stage.links.push(LinkDef { kind: LinkKind::DirectlyBecause, stage: first(), minutes: 0 }); }
            "after" | "within" => {
                validate_string_args(source,clause,1,1,&[("days",PropertyType::Integer),("minutes",PropertyType::Integer)],false)?;
                let minutes = match (clause.prop("days").and_then(|value|value.as_integer()),clause.prop("minutes").and_then(|value|value.as_integer())) {
                    (Some(days),None)=>days.checked_mul(1440),
                    (None,Some(minutes))=>Some(minutes),
                    _=>return Err(source.error(format!("{} needs exactly one of days= or minutes=",clause.name()))),
                }.and_then(|minutes|u32::try_from(minutes).ok()).ok_or_else(||source.error(format!("{} needs a duration within simulation time",clause.name())))?;
                stage.links.push(LinkDef { kind: if clause.name()=="after" { LinkKind::After } else { LinkKind::Within }, stage: first(), minutes });
            }
            "between" if negative && between.is_none() => {
                validate_string_args(source,clause,2,2,&[],false)?;
                between=Some([first(),string(clause,1).expect("validated").to_owned()]);
            }
            other => return Err(source.error(format!("unknown or repeated stage clause `{other}`"))),
        }
    }
    Ok((stage,between))
}

#[derive(Clone,Copy)]
enum PropertyType { Integer, String, Bool }

fn validate_shape(source:&SourceNode,node:&Node,min:usize,max:usize,properties:&[(&str,PropertyType)],nested:bool)->Result<()> {
    let positional=node.entries().iter().filter(|entry|entry.name().is_none()).count();
    if positional<min||positional>max { return Err(source.error(format!("{} takes {min} to {max} positional argument(s)",node.name()))); }
    if !nested&&node.children().is_some() { return Err(source.error(format!("{} cannot contain a nested block",node.name()))); }
    let mut seen=std::collections::BTreeSet::new();
    for entry in node.entries().iter().filter(|entry|entry.name().is_some()) {
        let name=entry.name().unwrap();
        if !seen.insert(name) { return Err(source.error(format!("duplicate property {name} on {}",node.name()))); }
        let kind=properties.iter().find(|(known,_)|*known==name).map(|(_,kind)|*kind).ok_or_else(||source.error(format!("unknown property {name} on {}",node.name())))?;
        if matches!(kind,PropertyType::Integer)&&matches!(entry.value(),crate::kdl::Value::UnsignedInteger(_)) {return Err(source.error(format!("{name} on {} is outside the signed integer range",node.name())));}
        let valid=match kind { PropertyType::Integer=>entry.value().as_integer().is_some(),PropertyType::String=>entry.value().as_string().is_some(),PropertyType::Bool=>entry.value().as_bool().is_some() };
        if !valid { return Err(source.error(format!("invalid property type for {name} on {}",node.name()))); }
    }
    Ok(())
}

fn validate_string_args(source:&SourceNode,node:&Node,min:usize,max:usize,properties:&[(&str,PropertyType)],nested:bool)->Result<()> {
    validate_shape(source,node,min,max,properties,nested)?;
    if node.entries().iter().filter(|entry|entry.name().is_none()).any(|entry|entry.value().as_string().is_none()) { return Err(source.error(format!("{} arguments must be strings",node.name()))); }
    Ok(())
}

fn validate_integer(source:&SourceNode,node:&Node,positive:bool)->Result<()> {
    validate_shape(source,node,1,1,&[],false)?;
    let Some(value)=integer(node,0) else { return Err(source.error(format!("{} requires an integer within the signed integer range",node.name()))); };
    if (positive&&value<=0)||(!positive&&value<0) { return Err(source.error(format!("{} requires a {}integer",node.name(),if positive{"positive "}else{"nonnegative "}))); }
    Ok(())
}

fn positional_strings(node:&Node)->impl Iterator<Item=&str> {
    node.entries().iter().filter(|entry|entry.name().is_none()).filter_map(|entry|entry.value().as_string())
}

fn unique_child(source:&SourceNode,node:&Node,seen:&mut std::collections::BTreeSet<&'static str>)->Result<()> {
    let name=match node.name() { "kind"=>"kind","distinct"=>"distinct","at-least"=>"at-least","span-days"=>"span-days","weight"=>"weight","cooldown-minutes"=>"cooldown-minutes","required"=>"required",
        "form"=>"form","family"=>"family","stakes"=>"stakes","identity"=>"identity","episode-gap"=>"episode-gap","title"=>"title","lead"=>"lead","dek"=>"dek","why-gap"=>"why-gap",_=>unreachable!() };
    if !seen.insert(name) { return Err(source.error(format!("story pattern has one {name} field"))); }
    Ok(())
}

fn entity(domain: ChronicleDomain, id: u32) -> Value { Value::Entity(EntityId { domain: DomainId(domain as u16), id }) }

fn tables(content: &Content) -> Vec<TableDef> {
    let hidden = content.locations.iter().filter(|location| location.hidden && !content.is_retired(location.id))
        .map(|location| entity(ChronicleDomain::Location, u32::from(location.id.0))).collect();
    let books = content.items.iter().filter(|item| item.kind == ItemKind::Book && !content.is_retired(item.id))
        .map(|item| entity(ChronicleDomain::ItemKind, u32::from(item.id.0))).collect();
    let mut result=vec![TableDef { name: "hidden".into(), values: hidden }, TableDef { name: "book".into(), values: books }];
    for (name,kind) in [("boss-door",a2_content::LocationKind::Boss),("below",a2_content::LocationKind::Labyrinth)] {result.push(TableDef {name:name.into(),values:content.locations.iter().filter(|place|place.kind==kind).map(|place|entity(ChronicleDomain::Location,u32::from(place.id.0))).collect()});}
    for (name,effect) in [("ran",a2_content::NerveEffect::Solitary),("drinking",a2_content::NerveEffect::Drink),("never-dungeon",a2_content::NerveEffect::NeverDungeon)] {result.push(TableDef {name:name.into(),values:content.nerve_entries.iter().filter(|entry|if name=="ran" {entry.fight==Some(a2_content::NerveFightEffect::Run)} else {entry.effect==effect}).map(|entry|entity(ChronicleDomain::NerveEntry,u32::from(entry.id.0))).collect()});}
    result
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
    add!("method", content.methods);
    add!("recipe", content.recipes);
    add!("habit", content.habits);
    add!("feast", content.feast_days);
    add!("storylet", content.storylets);
    add!("stress-cause",content.stress_causes);
    add!("nerve-entry",content.nerve_entries);
    result
}


/// Day and minute offsets are combined before checking simulation time; signed
/// offsets may cancel, but every intermediate must fit the supported integer domain.
fn fixture_time(source:&SourceNode,node:&Node)->Result<SimTime> {
    let invalid=||source.error("a fixture event's time is within simulation time");
    let mut minutes=0i64;
    for (unit,each) in [("day",1440),("minute",1)] {
        if let Some(value)=node.prop(unit) {
            let count=value.as_integer().ok_or_else(invalid)?;
            let amount=count.checked_mul(each).ok_or_else(invalid)?;
            minutes=minutes.checked_add(amount).ok_or_else(invalid)?;
        }
    }
    Ok(SimTime(u32::try_from(minutes).map_err(|_|invalid())?))
}

/// Runs one fixture: a short chronicle written by hand, the events at which its storylet
/// must match, and for each near miss the clause that must be what stopped it.
///
/// ```kdl
/// fixture "specialist-smith" {
///     event "first" kind="upgrade" minute=10 { smith 1; customer 2; piece 0; piece-kind "Iron Sword"; plus 1 }
///     expect "fifth" 1
///     miss "fourth" at="tally"
/// }
/// ```
///
/// An event's children are its fields by name. An id is written as its number or, for
/// what the pack names, its name; a group as its members; a fact as its kind and then
/// its arguments. `because` lists the events that are its direct causes.
fn check_fixture(source: &SourceNode, world: &Content, program: &Program) -> Result<()> {
    let storylet = source.name()?;
    let pattern = program.pattern_id(storylet).ok_or_else(|| source.error(format!("fixture is for unknown storylet `{storylet}`")))?;
    let constant = |domain: ChronicleDomain, name: &str| program.definition.constants.iter().find(|constant| constant.domain == domain.name() && constant.name == name).map(|constant| constant.id)
        .ok_or_else(|| source.error(format!("fixture names `{name}`, which is no {} of the pack", domain.name())));
    let id = |domain: ChronicleDomain, value: &crate::kdl::Value| match value {
        crate::kdl::Value::Integer(id) => u32::try_from(*id).map_err(|_| source.error("a fixture id is a nonnegative number")),
        crate::kdl::Value::String(name) => constant(domain, name),
        crate::kdl::Value::UnsignedInteger(_) => Err(source.error("a fixture id is a nonnegative number within its valid range")),
        crate::kdl::Value::Bool(_) => Err(source.error("a fixture id is a number or a name")),
    };
    let mut names = HashMap::new();
    let mut events = Vec::new();
    let (mut expected, mut missed) = (Vec::new(), Vec::new());
    let (mut leads, mut told_whys, mut missed_whys) = (Vec::new(), Vec::new(), Vec::new());
    let mut outcomes: Vec<(EventId, u32, String, String)> = Vec::new();
    for node in children(&source.node) {
        let named = |names: &HashMap<String, u32>, name: &str| names.get(name).copied().map(EventId).ok_or_else(|| source.error(format!("fixture refers to event `{name}` before it happens")));
        match node.name() {
            "event" => {
                let name = string(node, 0).ok_or_else(|| source.error("a fixture event has a name"))?;
                let kind_name = node.prop("kind").and_then(|value| value.as_string()).ok_or_else(|| source.error("a fixture event has a kind"))?;
                let kind = program.kind_id(kind_name).ok_or_else(|| source.error(format!("fixture event `{name}` is of unknown kind `{kind_name}`")))?;
                let time = fixture_time(source,node)?;
                let place = node.prop("place").map_or(Ok(0), |value| id(ChronicleDomain::Location, value))?;
                let schema = &program.definition.schemas[usize::from(kind.0)];
                let mut values = vec![None; schema.fields.len()];
                let mut causes = Vec::new();
                for field in children(node) {
                    let args: Vec<&crate::kdl::Value> = field.entries().iter().filter(|entry| entry.name().is_none()).map(|entry| entry.value()).collect();
                    if field.name() == "because" {
                        for cause in &args { causes.push(named(&names, cause.as_string().ok_or_else(|| source.error("because names events"))?)?); }
                        continue;
                    }
                    let slot = schema.fields.iter().position(|known| known.name == field.name()).ok_or_else(|| source.error(format!("`{kind_name}` has no field `{}`", field.name())))?;
                    let one = || args.first().copied().filter(|_| args.len() == 1).ok_or_else(|| source.error(format!("fixture field `{}` takes one value", field.name())));
                    let domain_of = |name: &String| ChronicleDomain::parse(name).expect("a schema names a chronicle domain");
                    values[slot] = Some(match &schema.fields[slot].value_type {
                        ValueType::Number => Value::Number(one()?.as_integer().and_then(|number| i32::try_from(number).ok()).ok_or_else(|| source.error(format!("fixture field `{}` is a number", field.name())))?),
                        ValueType::Id(domain) => entity(domain_of(domain), id(domain_of(domain), one()?)?),
                        ValueType::Group { domain, .. } => {
                            let members = args.iter().map(|member| Ok(EntityId { domain: DomainId(domain_of(domain) as u16), id: id(domain_of(domain), member)? })).collect::<Result<BTreeSet<_>>>()?;
                            Value::Group(members.into_iter().collect())
                        }
                        ValueType::Fact => {
                            let kind = constant(ChronicleDomain::Fact, args.first().and_then(|kind| kind.as_string()).ok_or_else(|| source.error("a fixture fact begins with its kind's name"))?)?;
                            let definition = &world.facts[kind as usize];
                            if args.len() - 1 != definition.args.len() { return Err(source.error(format!("fact `{}` takes {} arguments", definition.name, definition.args.len()))); }
                            let mut parts = vec![entity(ChronicleDomain::Fact, kind)];
                            for (argument, value) in definition.args.iter().zip(&args[1..]) {
                                parts.push(match argument.domain() {
                                    Some(domain) => entity(domain, id(domain, value)?),
                                    None if *argument == FactType::Bool => Value::Bool(value.as_bool().ok_or_else(|| source.error("a fact's truth is #true or #false"))?),
                                    None => Value::Number(value.as_integer().and_then(|number| i32::try_from(number).ok()).ok_or_else(|| source.error("a fact's number is a number"))?),
                                });
                            }
                            Value::Fact(parts)
                        }
                    });
                }
                let event = u32::try_from(events.len()).expect("a fixture is short");
                if names.insert(name.to_owned(), event).is_some() { return Err(source.error(format!("fixture names two events `{name}`"))); }
                events.push(Event { id: EventId(event), time, kind, place: EntityId { domain: DomainId(ChronicleDomain::Location as u16), id: place }, values, causes });
            }
            "expect" => expected.push((named(&names, string(node, 0).ok_or_else(|| source.error("expect names an event"))?)?, node.entries()[1..].iter().map(|entry| entry.value().clone()).collect::<Vec<_>>())),
            "miss" => missed.push((named(&names, string(node, 0).ok_or_else(|| source.error("miss names an event"))?)?, node.prop("at").and_then(|value| value.as_string()).ok_or_else(|| source.error("miss says at=\"<the clause that stops it>\""))?)),
            "expect-lead" | "expect-why" => {
                let event = named(&names, string(node, 0).ok_or_else(|| source.error(format!("{} names an event", node.name())))?)?;
                let words = string(node, 1).ok_or_else(|| source.error(format!("{} gives the words it must tell", node.name())))?.to_owned();
                if node.name() == "expect-lead" { leads.push((event, words)); } else { told_whys.push((event, words)); }
            }
            "expect-outcome" => {
                let event = named(&names, string(node, 0).ok_or_else(|| source.error("expect-outcome names an event"))?)?;
                let day = node.prop("day").and_then(|value| value.as_integer()).and_then(|day| u32::try_from(day).ok()).ok_or_else(|| source.error("expect-outcome says day=<the day it is told on>"))?;
                let standing = node.prop("standing").and_then(|value| value.as_string()).filter(|standing| ["settled", "open", "lapsed"].contains(standing)).ok_or_else(|| source.error("expect-outcome says standing=\"settled\", \"open\" or \"lapsed\""))?;
                outcomes.push((event, day, standing.to_owned(), string(node, 1).ok_or_else(|| source.error("expect-outcome gives the ending it must tell"))?.to_owned()));
            }
            "miss-why" => missed_whys.push((named(&names, string(node, 0).ok_or_else(|| source.error("miss-why names an event"))?)?, node.prop("from").and_then(|value| value.as_string()).ok_or_else(|| source.error("miss-why says from=\"<the stage whose reason must not be told>\""))?)),
            other => return Err(source.error(format!("unknown fixture clause `{other}`"))),
        }
    }
    let said = |event: EventId| names.iter().find(|(_, known)| **known == event.0).map_or("?", |(name, _)| name.as_str());
    let matches: Vec<_> = a2_story::recognise(program, &events).map_err(|error| source.error(error))?.into_iter().filter(|matched| matched.pattern == pattern).collect();
    for (event, cast) in &expected {
        let fits = |matched: &&a2_story::StoryMatch| matched.completed == *event && (cast.is_empty() || cast.len() == matched.cast.len() && cast.iter().zip(&matched.cast).all(|(wanted, held)| match (wanted, held) {
            (crate::kdl::Value::Integer(wanted), Value::Entity(held)) => i64::from(held.id) == *wanted,
            (crate::kdl::Value::Integer(wanted), Value::Number(held)) => i64::from(*held) == *wanted,
            (crate::kdl::Value::String(wanted), Value::Event(held)) => names.get(wanted) == Some(&held.0),
            _ => false,
        }));
        if !matches.iter().any(|matched| fits(&matched)) { return Err(source.error(format!("`{storylet}` does not match at `{}` with the cast the fixture expects", said(*event)))); }
    }
    if let Some(stray) = matches.iter().find(|matched| !expected.iter().any(|(event, _)| *event == matched.completed)) { return Err(source.error(format!("`{storylet}` matches at `{}`, which the fixture does not expect", said(stray.completed)))); }
    let answers = program.why_not(storylet, &events, &BTreeMap::new()).map_err(|error| source.error(error))?;
    for (event, at) in missed {
        let answer = answers.iter().find(|answer| answer.event == event).ok_or_else(|| source.error(format!("`{}` is not an event that could complete `{storylet}`", said(event))))?;
        if answer.matched || answer.stopped_at.as_deref() != Some(at) {
            return Err(source.error(format!("`{storylet}` at `{}` was expected to stop at `{at}`, and {}", said(event), if answer.matched { "matched".to_owned() } else { format!("stopped at `{}`: {}", answer.stopped_at.as_deref().unwrap_or("nothing"), answer.detail) })));
        }
    }
    if (!leads.is_empty() || !told_whys.is_empty() || !missed_whys.is_empty() || !outcomes.is_empty()) && !program.has_card(pattern) { return Err(source.error(format!("`{storylet}` has no episode, so there are no words to expect"))); }
    if program.has_card(pattern) {
        let record = FixtureRecord(&events);
        let card = |matched: &a2_story::StoryMatch| a2_story::Facts::new(program, pattern, matched, &record, u32::try_from(events.len()).expect("a fixture is short"), events.last().map_or(SimTime::ZERO, |event| event.time)).card();
        let name = |value: &Value| fixture_name(program, &events, value);
        let say = |segs: &[a2_story::Seg]| a2_story::plain(segs, &name, &|event| format!("[{}]", program.definition.schemas[usize::from(events[event.0 as usize].kind.0)].kind), &|_| "[reasons]".to_owned());
        let at = |event: EventId| matches.iter().find(|matched| matched.completed == event);
        for (event, golden) in &leads {
            let matched = at(*event).ok_or_else(|| source.error(format!("expect-lead names `{}`, where `{storylet}` does not match", said(*event))))?;
            let lead = say(&card(matched).lead);
            if lead != *golden { return Err(source.error(format!("`{storylet}` tells its lead at `{}` as {lead:?}, and the fixture expects {golden:?}", said(*event)))); }
        }
        for (event, golden) in &told_whys {
            let matched = at(*event).ok_or_else(|| source.error(format!("expect-why names `{}`, where `{storylet}` does not match", said(*event))))?;
            let card = card(matched);
            if !card.whys.iter().any(|why| say(&why.segs) == *golden) { return Err(source.error(format!("`{storylet}` at `{}` tells its reasons as {:?}, and the fixture expects {golden:?}", said(*event), card.whys.iter().map(|why| say(&why.segs)).collect::<Vec<_>>()))); }
        }
        // An ending is told as of the end of a day of the world's clock, which begins at 18:00 of day 0: the events of that day and before had happened, and nothing later.
        for (event, day, standing, golden) in &outcomes {
            let matched = at(*event).ok_or_else(|| source.error(format!("expect-outcome names `{}`, where `{storylet}` does not match", said(*event))))?;
            let end = SimTime(((day + 1) * a2_base::time::MINUTES_PER_DAY).saturating_sub(a2_base::time::T0_MINUTE_OF_DAY + 1));
            let visible = u32::try_from(events.iter().take_while(|event| event.time <= end).count()).expect("a fixture is short");
            let told = a2_story::Facts::new(program, pattern, matched, &record, visible, end).card();
            let ending = told.outcome.as_deref().map(&say);
            let reached = match told.standing { Standing::Settled => "settled", Standing::Open => "open", Standing::Lapsed => "lapsed" };
            if reached != standing || ending.as_deref() != Some(golden.as_str()) {
                return Err(source.error(format!("`{storylet}` at `{}`, told on day {day}, is {reached} and ends {ending:?}; the fixture expects it {standing} and ending {golden:?}", said(*event))));
            }
        }
        for (event, from) in &missed_whys {
            let matched = at(*event).ok_or_else(|| source.error(format!("miss-why names `{}`, where `{storylet}` does not match", said(*event))))?;
            let stage = program.stage_names(pattern).iter().position(|stage| stage == from).ok_or_else(|| source.error(format!("miss-why names unknown stage `{from}`")))?;
            if card(matched).whys.iter().any(|why| why.from == stage) { return Err(source.error(format!("`{storylet}` at `{}` tells a reason from `{from}`, which the fixture says it must not", said(*event)))); }
        }
    }
    Ok(())
}

/// A fixture's chronicle, for telling a card without a world.
struct FixtureRecord<'a>(&'a [Event]);

impl a2_story::Record for FixtureRecord<'_> {
    fn event(&self, id: EventId) -> Event { self.0[id.0 as usize].clone() }
    fn causes(&self, id: EventId) -> Vec<EventId> { self.0[id.0 as usize].causes.clone() }
    fn later(&self, kinds: &[a2_story::KindId], after: EventId, until: SimTime, visible: u32) -> Vec<Event> {
        let from = (self.0[after.0 as usize].time, after);
        self.0.iter().filter(|event| kinds.contains(&event.kind) && (event.time, event.id) > from && event.time <= until && event.id.0 < visible).cloned().collect()
    }
}

/// How a fixture names a value in a golden line: people by number (`p3`), what the pack names by its name, numbers as they are.
fn fixture_name(program: &Program, events: &[Event], value: &Value) -> String {
    match value {
        Value::Number(number) => number.to_string(),
        Value::Bool(truth) => truth.to_string(),
        Value::Event(event) => events.get(event.0 as usize).map_or_else(|| "?".to_owned(), |event| program.definition.schemas[usize::from(event.kind.0)].kind.clone()),
        Value::Fact(parts) => parts.iter().map(|part| fixture_name(program, events, part)).collect::<Vec<_>>().join(" "),
        Value::Group(members) => members.iter().map(|member| fixture_name(program, events, &Value::Entity(*member))).collect::<Vec<_>>().join(", "),
        Value::Entity(entity) => {
            let domain = &program.definition.domains[usize::from(entity.domain.0)];
            match program.definition.constants.iter().find(|constant| constant.domain == *domain && constant.id == entity.id) {
                Some(constant) => constant.name.clone(),
                None if domain == "person" => format!("p{}", entity.id),
                None => format!("{domain}#{}", entity.id),
            }
        }
    }
}

#[cfg(test)]
mod nerve_tempo_tests {
    #[test]
    fn stage_time_limits_reject_signed_overflow_and_upper_unsigned_values() {
        for text in [
            "stage \"later\" { within \"first\" days=9223372036854775807; }",
            "stage \"later\" { within \"first\" minutes=9223372036854775808; }",
        ] {
            let node=crate::kdl::parse(text).unwrap().remove(0);
            let source=crate::source::SourceNode {node:node.clone(),path:"stage.kdl".into(),line:1};
            let error=super::parse_stage(&source,&node,false).unwrap_err().to_string();
            assert!(error.contains("stage.kdl:1"),"{error}");
        }
    }
    #[test]
    fn fixture_time_aggregation_is_checked_before_narrowing() {
        for (text,expected) in [
            ("event minute=4294967295",u32::MAX),
            ("event day=1 minute=-1",1439),
            ("event day=-1 minute=1440",0),
        ] {
            let node=crate::kdl::parse(text).unwrap().remove(0);
            let source=crate::source::SourceNode {node:node.clone(),path:"fixture.kdl".into(),line:1};
            assert_eq!(super::fixture_time(&source,&node).unwrap().0,expected);
        }
        for text in [
            "event day=9223372036854775807",
            "event day=-9223372036854775808",
            "event minute=9223372036854775807 day=1",
            "event minute=4294967296",
            "event day=9223372036854775808",
            "event minute=word",
        ] {
            let node=crate::kdl::parse(text).unwrap().remove(0);
            let source=crate::source::SourceNode {node:node.clone(),path:"fixture.kdl".into(),line:1};
            let error=super::fixture_time(&source,&node).unwrap_err().to_string();
            assert!(error.contains("fixture.kdl:1")&&error.contains("simulation time"),"{error}");
        }
    }
    #[test]
    fn shipped_nerve_tempo_story_fixtures_compile_and_use_the_nerve_chapter() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let world=crate::compile(&root).unwrap();let pack=super::compile(&root,&[],&world).unwrap();
        for name in ["broke-in-the-boss-room","held-where-the-others-ran","drank-to-sleep","never-went-down-again","pushed-past-then-broke","the-one-they-confide-in","the-one-who-turns-fights","never-the-same-after-the-rout","fights-better-beside-her","the-leader-they-stopped-following"] {assert!(pack.definition.patterns.iter().any(|pattern|pattern.name==name),"missing {name}");}
        assert!(pack.definition.patterns.iter().any(|pattern|pattern.history.iter().any(|line|line.chapter==a2_story::Chapter::Nerve)));
    }
}

#[cfg(test)]
mod episode_tests {
    use super::*;

    /// The shipped tree with one more storylet, tried as an overlay; says why it was refused, or nothing.
    fn tried(name: &str, text: &str) -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let world = crate::compile(&root).unwrap();
        let dir = std::env::temp_dir().join(format!("a2-story-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let overlay = dir.join("overlay.kdl");
        std::fs::write(&overlay, format!("pack \"story\"\n{text}")).unwrap();
        compile(&root, &[overlay], &world).err().map(|error| error.to_string()).unwrap_or_default()
    }

    /// A story tree of nothing but the pack's words and one storylet with its fixture; says why it was refused, or nothing.
    fn alone(name: &str, text: &str) -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let world = crate::compile(&root).unwrap();
        let dir = std::env::temp_dir().join(format!("a2-story-tree-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("words.kdl"), std::fs::read_to_string(root.join("rules/story/words.kdl")).unwrap()).unwrap();
        std::fs::write(dir.join("episode.kdl"), format!("pack \"story\"\n{text}")).unwrap();
        compile(&dir, &[], &world).err().map(|error| error.to_string()).unwrap_or_default()
    }

    #[test]
    fn a_lead_that_is_the_chronicles_own_sentence_does_not_build() {
        let error = tried("restated", r#"storylet "accusation-restated" {
    kind "observe"
    form "episode"
    stage "accusation" { kind "accused"; bind "accuser" "a"; bind "accused" "u"; }
    role "accuser" "a"
    role "accused" "u"
    weight 500
    title "{accuser} and {accused}"
    lead "{accuser} accused {accused} at the Registry in {accusation.place}, saying {accusation.what}."
    why-gap "Nothing recorded says why."
}"#);
        assert!(error.contains("restates the chronicle's own sentence for `accused`"), "{error}");
    }

    #[test]
    fn a_motive_is_told_only_of_an_event_that_records_a_reason_of_its_own() {
        let error = tried("befell", r#"storylet "death-explained" {
    kind "observe"
    form "episode"
    stage "death" { kind "death"; bind "who" "w"; bind "cause" "c"; }
    role "deceased" "w"
    role "cause" "c"
    weight 500
    title "{deceased} and {cause}"
    lead "{deceased} died of {cause} at {death.place}."
    why "motive" from="death" "{death.reasons}"
    why-gap "Nothing recorded says why."
}"#);
        assert!(error.contains("records no reason of its own"), "{error}");
    }

    #[test]
    fn an_episode_that_awaits_something_must_prove_each_way_it_can_stand() {
        let error = alone("awaits", r#"storylet "accusation-answered-once" {
    kind "observe"
    form "episode"
    stage "accusation" { kind "affair-accused"; bind "accuser" "a"; bind "accused" "u"; where "ne(a, u)"; }
    stage "denied" { horizon days=2; kind "affair-denied"; bind "denier" "u"; bind "listener" "a"; }
    role "accuser" "a"
    role "accused" "u"
    weight 500
    title "{accuser} and {accused}"
    lead "{accuser} stood up in {accusation.place} and named {accused} on day {accusation.day}."
    dek "{outcome}"
    why-gap "Nothing recorded says why."
    outcome "denied" "{accused} denied it on day {denied.day}."
    outcome "lapsed" "{accused} never answered."
    outcome "open" "{accused} had not yet answered."
}
fixture "accusation-answered-once" {
    event "accusation" kind="affair-accused" day=1 { accuser 1; accused 2; lover 3; claim 1 }
    event "denied" kind="affair-denied" day=1 minute=5 { denier 2; listener 1; lover 3 }
    event "oneself" kind="affair-accused" day=2 { accuser 7; accused 7; lover 8; claim 1 }
    event "stranger" kind="affair-accused" day=9 { accuser 4; accused 5; lover 6; claim 1 }
    expect "accusation" 1 2
    expect "stranger" 4 5
    expect-lead "accusation" "p1 stood up in Town of Beginnings and named p2 on day 1."
    miss "oneself" at="accusation"
}"#);
        assert!(error.contains("expect-outcome") && error.contains("settled"), "{error}");
    }

    #[test]
    fn an_ending_the_fixture_tells_as_another_standing_does_not_build() {
        let error = alone("standing", r#"storylet "accusation-answered-twice" {
    kind "observe"
    form "episode"
    stage "accusation" { kind "affair-accused"; bind "accuser" "a"; bind "accused" "u"; where "ne(a, u)"; }
    stage "denied" { horizon days=2; kind "affair-denied"; bind "denier" "u"; bind "listener" "a"; }
    role "accuser" "a"
    role "accused" "u"
    weight 500
    title "{accuser} and {accused}"
    lead "{accuser} stood up in {accusation.place} and named {accused} on day {accusation.day}."
    dek "{outcome}"
    why-gap "Nothing recorded says why."
    outcome "denied" "{accused} denied it on day {denied.day}."
    outcome "lapsed" "{accused} never answered."
    outcome "open" "{accused} had not yet answered."
}
fixture "accusation-answered-twice" {
    event "accusation" kind="affair-accused" day=1 { accuser 1; accused 2; lover 3; claim 1 }
    event "denied" kind="affair-denied" day=1 minute=5 { denier 2; listener 1; lover 3 }
    event "oneself" kind="affair-accused" day=2 { accuser 7; accused 7; lover 8; claim 1 }
    event "stranger" kind="affair-accused" day=9 { accuser 4; accused 5; lover 6; claim 1 }
    expect "accusation" 1 2
    expect "stranger" 4 5
    expect-lead "accusation" "p1 stood up in Town of Beginnings and named p2 on day 1."
    expect-outcome "stranger" day=9 standing="lapsed" "p5 never answered."
    expect-outcome "stranger" day=70 standing="lapsed" "p5 never answered."
    expect-outcome "accusation" day=1 standing="settled" "p2 denied it on day 1."
    miss "oneself" at="accusation"
}"#);
        // On the day it was made, the answer still had time to come: the fixture says it had lapsed.
        assert!(error.contains("is open") && error.contains("expects it lapsed"), "{error}");
    }

    #[test]
    fn a_sound_episode_tried_as_an_overlay_builds() {
        let error = tried("sound", r#"storylet "accusation-told" {
    kind "observe"
    form "episode"
    stage "accusation" { kind "accused"; bind "accuser" "a"; bind "accused" "u"; }
    role "accuser" "a"
    role "accused" "u"
    weight 500
    title "{accuser} and {accused}"
    lead "{accuser} stood up in {accusation.place} and named {accused} on day {accusation.day}."
    why "motive" from="accusation" "{accusation.reasons}"
    why-gap "Nothing recorded says why."
}"#);
        assert_eq!(error, "", "an episode that passes the checks builds");
    }
}
