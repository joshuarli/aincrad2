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
    /// A sentence about a body that says it is as it was: counts of heads and eyes with nothing lost or regained.
    pub unchanged_body: Vec<String>,
    /// A sentence whose object is "something": a part broken or a harm done that it does not name.
    pub vague: Vec<String>,
    /// A sentence that tells again what an earlier sentence of the fight told: a part destroyed in the very blow that killed its owner.
    pub deed_twice: Vec<String>,
}

impl Findings {
    pub fn all(&self) -> Vec<(&'static str, &str)> {
        let mut every: Vec<(&'static str, &str)> = Vec::new();
        for (name, list) in [("unresolved pronoun", &self.unresolved), ("ambiguous pronoun", &self.ambiguous), ("gauge in prose", &self.gauge_prose), ("restated", &self.restated), ("grammar", &self.grammar), ("headline", &self.headline), ("unchanged body", &self.unchanged_body), ("vague", &self.vague), ("deed told twice", &self.deed_twice)] {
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

/// Which wording told a sentence, for finding it in the pack: ` [phrase 12 variant 3]`.
fn origin(sentence: &Sentence) -> String { format!(" [phrase {} variant {}]", sentence.phrase, sentence.variant) }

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
    /// A technique or a piece of equipment: something that can be the subject of "it went through".
    Technique(String),
    /// A part of a body.
    Part(String),
    Group(Vec<ActorId>),
}

fn number(word: &str) -> bool { matches!(word, "two" | "three" | "four" | "five" | "six" | "seven" | "eight" | "nine" | "ten" | "eleven" | "twelve") }

/// The things of each pronoun class a sentence names, with people named together as one group.
fn entities(source: Source<'_>, sentence: &Sentence, within: std::ops::Range<usize>) -> Vec<(Class, Entity)> {
    let text = &sentence.text;
    let class_of = |actor: ActorId| Class::of_pronouns(source.dossier.person(actor).map_or(Pronouns::It, |card| card.pronouns));
    let mut found: Vec<(Class, Entity, usize, usize)> = Vec::new();
    for span in sentence.spans.iter().filter(|span| within.contains(&span.range.start)) {
        let (class, entity) = match span.mention {
            Mention::Combatant(actor) => (class_of(actor), Entity::Actor(actor)),
            Mention::Species(species) => {
                let before = text[..span.range.start].trim_end().rsplit(' ').next().unwrap_or("");
                (if number(before) { Class::They } else { Class::It }, Entity::Kind(species))
            }
            // A technique's verb stands in the verb's place ("finished the wolf"); it is not a thing in the sentence.
            Mention::Ability(_) if sentence.verb.as_deref() == Some(&text[span.range.clone()]) => continue,
            Mention::Equipment { .. } | Mention::Ability(_) => (Class::It, Entity::Technique(format!("{:?}", span.mention))),
            Mention::Part { .. } => (Class::It, Entity::Part(format!("{:?}", span.mention))),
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

/// The people and parts a sentence is about.
fn named_things(sentence: &Sentence) -> HashSet<String> {
    sentence.spans.iter().filter(|span| matches!(span.mention, Mention::Combatant(_) | Mention::Species(_) | Mention::Part { .. })).map(|span| format!("{:?}", span.mention)).collect()
}

/// The words a sentence says besides the things it names: what two sentences say alike once
/// their people, parts, figures and techniques are set aside.
fn stems(sentence: &Sentence) -> HashSet<String> {
    const SMALL: [&str; 30] = ["first", "second", "third", "fourth", "fifth", "sixth", "that", "this", "with", "from", "into", "have", "their", "there", "were", "when", "then", "than", "them", "they", "what", "been", "will", "would", "could", "about", "again", "still", "only", "just"];
    words(&sentence.text).into_iter().filter(|(from, to, _)| !sentence.spans.iter().any(|span| span.range.start < *to && *from < span.range.end))
        .map(|(_, _, word)| word.trim_end_matches("'s").to_owned()).filter(|word| word.len() >= 4 && !SMALL.contains(&word.as_str())).collect()
}

/// The stretches of a text between its full stops: a pronoun looks for what it stands for in its own.
fn segments(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (at, _) in text.match_indices(". ") {
        if text[at + 2..].chars().next().is_some_and(|next| next.is_uppercase() || next == '"') { out.push(start..at + 2); start = at + 2; }
    }
    out.push(start..text.len());
    out
}

fn pronoun_findings(source: Source<'_>, sentence: &Sentence, out: &mut Findings) {
    let parts = segments(&sentence.text);
    let entities_of: Vec<Vec<(Class, Entity)>> = parts.iter().map(|part| entities(source, sentence, part.clone())).collect();
    for (from, to, word) in words(&sentence.text) {
        let Some(class) = Class::of_word(&word) else { continue; };
        if sentence.spans.iter().any(|span| span.range.start < to && from < span.range.end) { continue; }
        let here = parts.iter().position(|part| part.contains(&from)).unwrap_or(0);
        let named = &entities_of[here];
        let of_class = || named.iter().filter(|(known, _)| *known == class).map(|(_, entity)| entity);
        // Of the things "it" can be, a creature is what a reader takes it for; techniques, equipment and
        // parts stand in only where there is no creature. A creature and a technique both in the sentence
        // leave an "it" that starts a clause open to either.
        let creatures = of_class().filter(|entity| matches!(entity, Entity::Actor(_) | Entity::Kind(_))).count();
        let techniques = of_class().filter(|entity| matches!(entity, Entity::Technique(_))).count();
        let parts = of_class().filter(|entity| matches!(entity, Entity::Part(_))).count();
        let candidates = if class == Class::It && creatures > 0 { creatures } else if class == Class::It { techniques + parts } else { of_class().count() };
        let before = sentence.text[..from].trim_end();
        let opens_clause = word == "it" && (before.is_empty() || before.ends_with([';', ',', ':', '.']) || ["and", "but", "until", "as", "when", "while", "then", "so", "because", "before", "after", "if", "where", "though"].iter().any(|lead| before.to_lowercase().ends_with(&format!(" {lead}")) || before.eq_ignore_ascii_case(lead)));
        let reflexive = word.ends_with("self") || word == "themselves";
        let note = format!("`{word}` in `{}`", skeleton(sentence)) + &origin(sentence);
        if candidates == 0 { out.unresolved.push(note); } else if (candidates > 1 && !reflexive) || (opens_clause && creatures > 0 && techniques > 0) { out.ambiguous.push(note); }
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
            out.grammar.push(format!("`{article} {next}` in `{}`", skeleton(sentence)) + &origin(sentence));
        }
    }
    // "the third windwasp's fourth eye" names two places in an order for one thing: only one ordinal of a possessive pair is a reader's to follow.
    const ORDINALS: [&str; 8] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"];
    for (at, pair) in list.windows(2).enumerate() {
        if pair[0].2.ends_with("'s") && ORDINALS.contains(&pair[1].2.as_str()) && list[at.saturating_sub(3)..=at].iter().any(|(_, _, word)| ORDINALS.contains(&word.as_str())) {
            out.grammar.push(format!("two ordinals for one thing in `{}`", skeleton(sentence)) + &origin(sentence));
        }
    }
    if list.iter().any(|(_, _, word)| word == "themself") { out.grammar.push(format!("`themself` in `{}`", skeleton(sentence)) + &origin(sentence)); }
}

/// Words that tell the fight's nerve moved: courage taken or lost, a turn of the tide. Told for what they decided
/// they are the story; told after every blow they are chatter.
const NERVE_WORDS: [&str; 7] = ["took heart", "faltered", "wavered", "turned the fight", "lost heart", "steadied", "stood straighter"];

/// How many sentences of the telling are about nerve moving, and how many it has.
pub fn nerve_chatter(narration: &Narration) -> (usize, usize) {
    (narration.sentences.iter().filter(|sentence| sentence.storylet.is_none() && NERVE_WORDS.iter().any(|words| sentence.text.contains(words))).count(), narration.sentences.len())
}

/// The most used verb of a telling and how many sentences used it.
pub fn commonest_verb(narration: &Narration) -> (String, usize) {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for verb in narration.sentences.iter().filter_map(|sentence| sentence.verb.as_deref()) { *counts.entry(verb).or_default() += 1; }
    counts.into_iter().max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0))).map(|(verb, count)| (verb.to_owned(), count)).unwrap_or_default()
}

/// A sentence that tells a body to be as it was, or whose object is a bare "something".
fn body_and_object_findings(source: Source<'_>, sentence: &Sentence, out: &mut Findings) {
    let anatomy = source.text.keys.get(usize::from(sentence.key.0)).is_some_and(|key| key == "anatomy-changed" || key == "anatomy-observed");
    if anatomy {
        let unchanged = sentence.evidence.iter().filter_map(|id| source.log.get(*id)).find_map(|event| {
            let EventKind::AnatomyChanged { actor, live_heads, live_eyes, sight, .. } = event.kind else { return None; };
            let before = source.log.events[..source.index_of(event.id)?].iter().rev().find_map(|prior| match prior.kind {
                EventKind::AnatomyChanged { actor: known, live_heads, live_eyes, sight, .. } if known == actor => Some((live_heads, live_eyes, sight)), _ => None,
            })?;
            Some(before == (live_heads, live_eyes, sight))
        }).unwrap_or(false);
        if unchanged || sentence.text.contains("in working order") || sentence.text.contains("still attached") { out.unchanged_body.push(format!("`{}`", skeleton(sentence)) + &origin(sentence)); }
    }
    let list = words(&sentence.text);
    for pair in list.windows(2) {
        if pair[1].2 == "something" && matches!(pair[0].2.as_str(), "broken" | "broke" | "break" | "hurt" | "damaged" | "done" | "did" | "torn") { out.vague.push(format!("`{}`", skeleton(sentence)) + &origin(sentence)); }
    }
}

/// A part destroyed in the same instant as its owner's death is the manner of the fall, which the fall's own sentence tells.
fn part_destroyed_after_kill(source: Source<'_>, sentence: &Sentence, out: &mut Findings) {
    if source.text.keys.get(usize::from(sentence.key.0)).is_none_or(|key| key != "part-destroyed") { return; }
    for event in sentence.evidence.iter().filter_map(|id| source.log.get(*id)) {
        let EventKind::PartDestroyed { actor, .. } = event.kind else { continue; };
        if source.log.events.iter().any(|other| other.tick == event.tick && matches!(other.kind, EventKind::Died { actor: dead, .. } if dead == actor)) {
            out.deed_twice.push(format!("`{}`", skeleton(sentence)) + &origin(sentence));
        }
    }
}

/// A number word's value, for the groups a headline counts ("two kobolds").
fn numeral(word: &str) -> Option<usize> {
    ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"].iter().position(|known| *known == word)
}

/// Everything a reader would stumble on in a telling and its headline.
pub fn findings(source: Source<'_>, full: &Narration, headline: &Narration) -> Findings {
    let mut out = Findings::default();
    let mut previous: Option<(&Sentence, HashSet<String>)> = None;
    for sentence in &full.sentences {
        pronoun_findings(source, sentence, &mut out);
        grammar_findings(sentence, &mut out);
        body_and_object_findings(source, sentence, &mut out);
        part_destroyed_after_kill(source, sentence, &mut out);
        let gauge_figures = sentence.spans.iter().any(|span| matches!(span.mention, Mention::Gauge(_))) && sentence.text.chars().any(|c| c.is_ascii_digit());
        if only_gauges(source, sentence) || gauge_figures { out.gauge_prose.push(format!("`{}`", skeleton(sentence)) + &origin(sentence)); }
        let content = stems(sentence);
        if let Some((before, earlier)) = &previous {
            let shared = content.intersection(earlier).count();
            let smaller = content.len().min(earlier.len());
            // Saying the same kind of thing about someone else is the skeleton share's concern; restating is saying it of the same people.
            let (named, earlier_named) = (named_things(sentence), named_things(before));
            let same_subjects = named == earlier_named;
            if smaller >= 3 && shared * 10 >= smaller * 7 && same_subjects { out.restated.push(format!("`{}` after `{}`", skeleton(sentence), skeleton(before)) + &origin(sentence)); }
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
    for sentence in &headline.sentences {
        for span in &sentence.spans {
            match span.mention {
                Mention::Combatant(actor) => {
                    if !told_actors.contains(&actor) && !source.species(actor).is_some_and(|kind| told_kinds.contains(&kind) && !crate::naming::named(source, actor)) {
                        out.headline.push(format!("`{}` names {} but the telling never mentions them", sentence.text, &sentence.text[span.range.clone()]));
                    }
                }
                Mention::Species(species) => {
                    if !told_kinds.contains(&species) { out.headline.push(format!("`{}` names {} but the telling never mentions them", sentence.text, &sentence.text[span.range.clone()])); }
                }
                _ => {}
            }
        }
    }
    let Some(sentence) = headline.sentences.first() else { return; };
    // The sides come first: a label before them ("a rout:") does not say whose, and over a victory reads as a defeat.
    if let Some(first) = sentence.spans.first() && sentence.text[..first.range.start].contains(':') {
        out.headline.push(format!("`{}` opens with a label before the sides", sentence.text));
    }
    // How the fight ended and what it cost is the headline's last clause, after its last semicolon.
    let outcome_at = sentence.text.rfind("; ");
    let (mut said_actors, mut said_kinds): (HashSet<ActorId>, HashSet<SpeciesId>) = (HashSet::new(), HashSet::new());
    for span in sentence.spans.iter().filter(|span| outcome_at.is_some_and(|at| span.range.start > at)) {
        match span.mention { Mention::Combatant(actor) => { said_actors.insert(actor); } Mention::Species(species) => { said_kinds.insert(species); } _ => {} }
    }
    if outcome_at.is_none() { out.headline.push(format!("`{}` has no clause for how the fight ended", sentence.text)); }
    // No one is counted twice in what the ending says: not as having run and having fallen, nor as more of a kind than came.
    if let Some(at) = outcome_at {
        let mut named: HashSet<ActorId> = HashSet::new();
        let mut kinds: HashMap<SpeciesId, usize> = HashMap::new();
        for span in sentence.spans.iter().filter(|span| span.range.start > at) {
            match span.mention {
                Mention::Combatant(actor) => {
                    if !named.insert(actor) { out.headline.push(format!("`{}` counts {} twice in how it ended", sentence.text, crate::naming::combatant(source, actor).as_str())); }
                    if let Some(kind) = source.species(actor).filter(|_| !crate::naming::named(source, actor)) { *kinds.entry(kind).or_default() += 1; }
                }
                Mention::Species(kind) => {
                    let before = sentence.text[..span.range.start].trim_end().rsplit(' ').next().unwrap_or("");
                    *kinds.entry(kind).or_default() += numeral(before).unwrap_or(1);
                }
                _ => {}
            }
        }
        for (kind, said) in kinds {
            let came = source.entrants().filter(|combatant| source.species(combatant.id) == Some(kind) && !crate::naming::named(source, combatant.id)).count();
            if said > came { out.headline.push(format!("`{}` counts {said} of a kind of which {came} came", sentence.text)); }
        }
    }
    for event in &source.log.events {
        let EventKind::Died { actor, .. } = event.kind else { continue; };
        let said = said_actors.contains(&actor) || source.species(actor).is_some_and(|kind| said_kinds.contains(&kind) && !crate::naming::named(source, actor));
        if !said { out.headline.push(format!("`{}` does not say that {} fell", headline.text(), crate::naming::combatant(source, actor).as_str())); }
    }
}
