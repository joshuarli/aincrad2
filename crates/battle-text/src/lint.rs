//! Reading a telling the way a reader would, to find what a template got wrong: a pronoun with
//! nobody to stand for, a gauge read out in prose, a sentence that says the one before it
//! again, an article that disagrees with the word after it, a headline that names a party the
//! telling never mentions or leaves out who fell. It looks only at rendered sentences, their
//! mentions and the log, so it holds for any pack without knowing its phrases.

use hashbrown::{HashMap, HashSet};

use a2_battle::ids::*;
use a2_battle::record::EventKind;

use crate::dossier::Pronouns;
use crate::mention::Mention;
use crate::narrate::{Narration, Sentence};
use crate::reading::Source;

/// What is wrong with a telling, each finding naming the sentence it found it in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Findings {
    /// A pronoun with no one in its sentence to stand for.
    pub unresolved: Vec<String>,
    /// A pronoun with two or more different things in its sentence it could stand for.
    pub ambiguous: Vec<String>,
    /// A sentence that gives a gauge's old and new figures, or tells only that a gauge moved.
    pub gauge_prose: Vec<String>,
    /// A sentence that says nearly what the one before it said.
    pub restated: Vec<String>,
    /// "a" before a vowel sound, "an" before a consonant sound, or a reflexive in the singular
    /// that reads as an error to many readers.
    pub grammar: Vec<String>,
    /// What the headline names that the telling never mentions, or leaves out of the outcome.
    pub headline: Vec<String>,
}

impl Findings {
    pub fn all(&self) -> Vec<(&'static str, &str)> {
        let mut every: Vec<(&'static str, &str)> = Vec::new();
        for (name, list) in [("unresolved pronoun", &self.unresolved), ("ambiguous pronoun", &self.ambiguous), ("gauge in prose", &self.gauge_prose), ("restated", &self.restated), ("grammar", &self.grammar), ("headline", &self.headline)] {
            every.extend(list.iter().map(|item| (name, item.as_str())));
        }
        every
    }
    pub fn is_empty(&self) -> bool { self.all().is_empty() }
}

/// The sentence with each thing it names masked by its kind, figures masked, and the article
/// before a name dropped: what two sentences share when they are the same sentence with
/// different people in it.
pub fn skeleton(sentence: &Sentence) -> String {
    let mut out = String::with_capacity(sentence.text.len());
    let mut at = 0;
    for span in &sentence.spans {
        if span.range.start < at { continue; }
        out.push_str(&sentence.text[at..span.range.start]);
        out.push(match span.mention {
            Mention::Combatant(_) | Mention::Species(_) | Mention::Outsider(_) => 'X',
            Mention::Equipment { .. } => 'W',
            Mention::Ability(_) => 'A',
            Mention::Part { .. } => 'P',
            Mention::Wound(_) => 'N',
            Mention::Status(_) => 'S',
            Mention::Damage { .. } => '#',
            _ => '_',
        });
        at = span.range.end;
    }
    out.push_str(&sentence.text[at..]);
    let mut masked = String::with_capacity(out.len());
    let mut digits = false;
    for c in out.chars() {
        if c.is_ascii_digit() { if !digits { masked.push('#'); } digits = true; } else { digits = false; masked.push(c); }
    }
    masked.replace("the X", "X").replace("The X", "X").replace("another X", "X")
}

/// The most common skeleton among `sentences` and how many have it.
pub fn commonest_skeleton(narration: &Narration) -> (String, usize) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for sentence in &narration.sentences { *counts.entry(skeleton(sentence)).or_default() += 1; }
    counts.into_iter().max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0))).unwrap_or_default()
}

/// Whether the sentence only says that a gauge moved. Bookkeeping like this belongs in a
/// ledger beside the prose.
pub fn only_gauges(source: Source<'_>, sentence: &Sentence) -> bool {
    sentence.storylet.is_none()
        && !sentence.evidence.is_empty()
        && sentence.evidence.iter().filter_map(|id| source.log.get(*id)).all(|event| matches!(event.kind, EventKind::GaugeChanged { .. }))
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Class { They, She, He, It }

impl Class {
    fn of_word(word: &str) -> Option<Class> {
        Some(match word {
            "they" | "them" | "their" | "theirs" | "themself" | "themselves" => Class::They,
            "she" | "her" | "hers" | "herself" => Class::She,
            "he" | "him" | "his" | "himself" => Class::He,
            "it" | "its" | "itself" => Class::It,
            _ => return None,
        })
    }
    fn of_pronouns(pronouns: Pronouns) -> Class { match pronouns { Pronouns::They => Class::They, Pronouns::She => Class::She, Pronouns::He => Class::He, Pronouns::It => Class::It } }
}

/// What a pronoun in the sentence could be standing for: one thing, or one group named
/// together ("Ren, Kaito and two others").
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Entity {
    Actor(ActorId),
    Kind(SpeciesId),
    Thing(String),
    Group(Vec<ActorId>),
}

fn number(word: &str) -> bool { matches!(word, "two" | "three" | "four" | "five" | "six" | "seven" | "eight" | "nine" | "ten" | "eleven" | "twelve") }

/// The things of each pronoun class a sentence names, with people named together as one group.
fn entities(source: Source<'_>, sentence: &Sentence) -> Vec<(Class, Entity)> {
    let text = &sentence.text;
    let class_of = |actor: ActorId| Class::of_pronouns(source.dossier.person(actor).map_or(Pronouns::It, |card| card.pronouns));
    let mut found: Vec<(Class, Entity, usize, usize)> = Vec::new();
    for span in &sentence.spans {
        let (class, entity) = match span.mention {
            Mention::Combatant(actor) => (class_of(actor), Entity::Actor(actor)),
            Mention::Species(species) => {
                let before = text[..span.range.start].trim_end().rsplit(' ').next().unwrap_or("");
                (if number(before) { Class::They } else { Class::It }, Entity::Kind(species))
            }
            Mention::Equipment { .. } | Mention::Ability(_) => (Class::It, Entity::Thing(format!("{:?}", span.mention))),
            _ => continue,
        };
        found.push((class, entity, span.range.start, span.range.end));
    }
    // People named together ("Ren, Kaito and Mei", "Ren and two others") are one group.
    let mut out: Vec<(Class, Entity)> = Vec::new();
    let mut index = 0;
    while index < found.len() {
        let (class, ref entity, _, mut end) = found[index];
        let mut members: Vec<ActorId> = match entity { Entity::Actor(actor) if class == Class::They => vec![*actor], _ => Vec::new() };
        let mut next = index + 1;
        let mut grouped = !members.is_empty();
        while grouped && next < found.len() {
            let joined = found[next].0 == Class::They && matches!(found[next].1, Entity::Actor(_)) && matches!(&text[end..found[next].2], ", " | " and " | ", and ");
            if !joined { break; }
            if let Entity::Actor(actor) = found[next].1 { members.push(actor); }
            end = found[next].3;
            next += 1;
        }
        // "and two others" after a list makes it a group of more than the names.
        if grouped && text[end..].starts_with(" and ") && text[end + 5..].split(' ').nth(1) == Some("others") { members.push(ActorId(u16::MAX)); }
        grouped &= members.len() > 1;
        if grouped { out.push((Class::They, Entity::Group(members))); index = next; } else { out.push((class, entity.clone())); index += 1; }
    }
    let mut seen = HashSet::new();
    out.retain(|entry| seen.insert(entry.clone()));
    out
}

fn words(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut start = None;
    for (at, c) in text.char_indices() {
        let part = c.is_alphanumeric() || c == '\'';
        match (start, part) { (None, true) => start = Some(at), (Some(from), false) => { out.push((from, at, text[from..at].to_lowercase())); start = None; } _ => {} }
    }
    if let Some(from) = start { out.push((from, text.len(), text[from..].to_lowercase())); }
    out
}

fn stems(text: &str) -> HashSet<String> {
    const SMALL: [&str; 24] = ["that", "this", "with", "from", "into", "have", "their", "there", "were", "when", "then", "than", "them", "they", "what", "been", "will", "would", "could", "about", "again", "still", "only", "just"];
    words(text).into_iter().map(|(_, _, word)| word.trim_end_matches("'s").to_owned()).filter(|word| word.len() >= 4 && !SMALL.contains(&word.as_str())).collect()
}

fn pronoun_findings(source: Source<'_>, sentence: &Sentence, out: &mut Findings) {
    let named = entities(source, sentence);
    for (from, to, word) in words(&sentence.text) {
        let Some(class) = Class::of_word(&word) else { continue; };
        if sentence.spans.iter().any(|span| span.range.start < to && from < span.range.end) { continue; }
        let candidates = named.iter().filter(|(known, _)| *known == class).count();
        let note = format!("`{word}` in `{}`", sentence.text);
        if candidates == 0 { out.unresolved.push(note); } else if candidates > 1 { out.ambiguous.push(note); }
    }
}

fn grammar_findings(sentence: &Sentence, out: &mut Findings) {
    let list = words(&sentence.text);
    for pair in list.windows(2) {
        let (article, next) = (pair[0].2.as_str(), pair[1].2.as_str());
        let vowel = next.starts_with(['a', 'e', 'i', 'o', 'u']);
        let silent_h = ["hour", "honest", "heir", "honor"].iter().any(|prefix| next.starts_with(prefix));
        let consonant_vowel = ["one", "once", "use", "user", "usual", "unit", "union", "uniform", "eulogy", "ewe", "european"].iter().any(|prefix| next.starts_with(prefix));
        let spans_next = sentence.spans.iter().any(|span| span.range.start == pair[1].0 && matches!(span.mention, Mention::Damage { .. }));
        if spans_next { continue; }
        if (article == "a" && ((vowel && !consonant_vowel) || silent_h)) || (article == "an" && ((!vowel && !silent_h) || consonant_vowel)) {
            out.grammar.push(format!("`{article} {next}` in `{}`", sentence.text));
        }
    }
    if list.iter().any(|(_, _, word)| word == "themself") { out.grammar.push(format!("`themself` in `{}`", sentence.text)); }
}

/// Everything a reader would stumble on in a telling and its headline.
pub fn findings(source: Source<'_>, full: &Narration, headline: &Narration) -> Findings {
    let mut out = Findings::default();
    let mut previous: Option<(&Sentence, HashSet<String>)> = None;
    for sentence in &full.sentences {
        pronoun_findings(source, sentence, &mut out);
        grammar_findings(sentence, &mut out);
        let gauge_figures = sentence.spans.iter().any(|span| matches!(span.mention, Mention::Gauge(_))) && sentence.text.chars().any(|c| c.is_ascii_digit());
        if only_gauges(source, sentence) || gauge_figures { out.gauge_prose.push(format!("`{}`", sentence.text)); }
        let content = stems(&sentence.text);
        if let Some((before, earlier)) = &previous {
            let shared = content.intersection(earlier).count();
            let smaller = content.len().min(earlier.len());
            if smaller >= 3 && shared * 10 >= smaller * 7 { out.restated.push(format!("`{}` after `{}`", sentence.text, before.text)); }
        }
        previous = Some((sentence, content));
    }
    headline_findings(source, full, headline, &mut out);
    out
}

fn headline_findings(source: Source<'_>, full: &Narration, headline: &Narration, out: &mut Findings) {
    let told_actors: HashSet<ActorId> = full.sentences.iter().flat_map(|sentence| sentence.spans.iter()).filter_map(|span| match span.mention { Mention::Combatant(actor) => Some(actor), _ => None }).collect();
    let told_kinds: HashSet<SpeciesId> = full.sentences.iter().flat_map(|sentence| sentence.spans.iter()).filter_map(|span| match span.mention {
        Mention::Species(species) => Some(species),
        Mention::Combatant(actor) => source.species(actor),
        _ => None,
    }).collect();
    let mut named_by_headline: HashSet<ActorId> = HashSet::new();
    let mut kinds_by_headline: HashSet<SpeciesId> = HashSet::new();
    for sentence in &headline.sentences {
        for span in &sentence.spans {
            match span.mention {
                Mention::Combatant(actor) => {
                    named_by_headline.insert(actor);
                    if !told_actors.contains(&actor) && !source.species(actor).is_some_and(|kind| told_kinds.contains(&kind) && !crate::naming::named(source, actor)) {
                        out.headline.push(format!("`{}` names {} but the telling never mentions them", sentence.text, &sentence.text[span.range.clone()]));
                    }
                }
                Mention::Species(species) => {
                    kinds_by_headline.insert(species);
                    if !told_kinds.contains(&species) { out.headline.push(format!("`{}` names {} but the telling never mentions them", sentence.text, &sentence.text[span.range.clone()])); }
                }
                _ => {}
            }
        }
    }
    if headline.sentences.is_empty() { return; }
    for event in &source.log.events {
        let EventKind::Died { actor, .. } = event.kind else { continue; };
        let said = named_by_headline.contains(&actor) || source.species(actor).is_some_and(|kind| kinds_by_headline.contains(&kind) && !crate::naming::named(source, actor));
        if !said { out.headline.push(format!("`{}` does not say that {} fell", headline.text(), crate::naming::combatant(source, actor).as_str())); }
    }
}
