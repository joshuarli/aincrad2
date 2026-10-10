//! Narration health: coverage and structure of what the narrator says, never its
//! exact words, so copy edits need no re-approval.

use a2_battle::record::{Degree, EVENT_KEYS, EventKind};
use a2_battle::{ActorId, Recorder};
use a2_battle_text::narrate::{Narration, Tier, narrate};
use a2_battle_text::pack::{Piece, guaranteed};
use a2_battle_text::reading::{Reading, Source, Viewpoint};
use a2_battle_text::sheet;
use a2_battle_text::{Dossier, PersonCard, Pronouns};

use crate::check::SuiteResult;
use crate::coverage::Coverage;
use crate::lab::Lab;

/// A sentence may be said at most this many times in one narration.
pub const SENTENCE_REPEATS: usize = 2;
/// A fight with at least `HITS_FOR_VARIETY` landed blows words them in at least this many
/// distinct ways: a verb in a shared frame, or a whole sentence of its own.
pub const DISTINCT_VERBS: usize = 6;
pub const HITS_FOR_VARIETY: u32 = 20;
/// Every event kind can always be said: a template with no conditions whose holes the
/// moment always fills.
pub fn fallbacks(lab: &Lab, _: bool) -> SuiteResult {
    for key in EVENT_KEYS {
        let id = lab.text.key(key).ok_or_else(|| format!("no phrase at all for `{key}`"))?;
        let found = lab.text.phrases.iter().any(|phrase| phrase.key == id && phrase.when.is_empty() && phrase.texts.iter().any(|template| template.pieces.iter().all(|piece| match piece { Piece::Text(_) => true, Piece::Hole(hole) => guaranteed(key, *hole) })));
        if !found { return Err(format!("`{key}` has no fallback template")); }
    }
    Ok(format!("{} event kinds each have a fallback template", EVENT_KEYS.len()))
}

/// What one narrated fight must satisfy, whatever it says.
/// What one narrated fight must satisfy, whatever it says.
pub fn audit(source: Source<'_>, full: &Narration, hits: u32) -> Result<(), String> {
    let mut counts = std::collections::BTreeMap::new();
    for sentence in &full.sentences {
        if sentence.text.contains('{') || sentence.text.contains('}') { return Err(format!("unresolved placeholder in `{}`", sentence.text)); }
        if sentence.text.trim().is_empty() { return Err("an empty sentence".to_owned()); }
        *counts.entry(sentence.text.as_str()).or_insert(0usize) += 1;
    }
    if let Some((text, count)) = counts.iter().find(|(_, count)| **count > SENTENCE_REPEATS) { return Err(format!("`{text}` is said {count} times in one {:?} narration", full.tier)); }
    for pair in full.sentences.windows(2) { if pair[0].text == pair[1].text { return Err(format!("`{}` is said twice in a row", pair[0].text)); } }
    for event in &source.log.events {
        if matches!(event.kind, EventKind::WoundCreated { .. } | EventKind::PartSevered { .. } | EventKind::Died { .. }) && !full.covers(event.id) {
            return Err(format!("event #{} ({}) is not told in the full tier", event.id.0, event.kind.key()));
        }
    }
    if hits >= HITS_FOR_VARIETY {
        // A blow is worded by a verb in a common frame or by a sentence of its own; either is one way of telling it.
        let wordings: hashbrown::HashSet<(Option<&str>, u32, u16)> = full.sentences.iter().filter(|sentence| sentence.evidence.first().and_then(|id| source.log.get(*id)).is_some_and(|event| matches!(event.kind, EventKind::AttackResolved { degree, .. } if degree != Degree::Miss)))
            .map(|sentence| match sentence.verb.as_deref() { Some(verb) => (Some(verb), 0, 0), None => (None, sentence.phrase, sentence.variant) }).collect();
        if wordings.len() < DISTINCT_VERBS { return Err(format!("{hits} blows landed but only {} distinct wordings told them", wordings.len())); }
    }
    Ok(())
}

/// A dossier whose names would break a page that forgot to escape them.
pub fn hostile_dossier(combatants: &[ActorId]) -> Dossier {
    Dossier {
        people: combatants.iter().map(|&actor| PersonCard { actor, name: format!("<b>R&n \"{}\"</b>", actor.0), pronouns: Pronouns::They, traits: Vec::new(), history: Vec::new() }).collect(),
        relations: Vec::new(),
        items: Vec::new(),
    }
}

/// A hundred narrated mirror duels: structure, coverage and escaping.
pub fn mirror_duels(lab: &Lab, _: bool) -> SuiteResult {
    let scenario = lab.scenario("duel-mirror").map_err(|error| error.to_string())?;
    let cell = scenario.cells().remove(0);
    let mut sentences = 0;
    for seed in 1..=100 {
        let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Full);
        let dossier = lab.dossier(&instance);
        let source = Source { pack: &lab.pack, text: &lab.text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: outcome.trace.as_ref() };
        let reading = Reading::new(source);
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        audit(source, &full, reading.hits).map_err(|error| format!("duel-mirror seed {seed}: {error}"))?;
        if narrate(&reading, Tier::Headline, Viewpoint::Omniscient).sentences.len() != 1 { return Err(format!("duel-mirror seed {seed}: the headline is not one sentence")); }
        sentences += full.sentences.len();
        // The same fight told about people whose names are markup: none of it may reach the page raw.
        let ids: Vec<ActorId> = instance.setup.combatants.iter().map(|combatant| combatant.id).collect();
        let hostile = hostile_dossier(&ids);
        let page = sheet::sheet(&Reading::new(Source { dossier: &hostile, ..source }), Viewpoint::Omniscient, &a2_battle_text::Plain);
        if page.contains("<b>R&n") || !page.contains("&lt;b&gt;R&amp;n") { return Err(format!("duel-mirror seed {seed}: a dossier name reached the sheet unescaped")); }
    }
    Ok(format!("100 duels narrated, {} full-tier sentences, structure and coverage hold", sentences))
}

/// Party fights: every death, severing, rout and rescue is told in the full play-by-play.
pub fn party_fights(lab: &Lab, _: bool) -> SuiteResult {
    let mut told = 0;
    for name in ["party-3v3-wolves", "party-vs-kobolds", "party-leader-death"] {
        let scenario = lab.scenario(name).map_err(|error| error.to_string())?;
        let cell = scenario.cells().remove(0);
        for seed in 1..=50 {
            let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
            let dossier = lab.dossier(&instance);
            let source = Source { pack: &lab.pack, text: &lab.text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: None };
            let reading = Reading::new(source);
            let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
            audit(source, &full, reading.hits).map_err(|error| format!("{name} seed {seed}: {error}"))?;
            for event in &outcome.log.events {
                if matches!(event.kind, EventKind::Died { .. } | EventKind::PartSevered { .. } | EventKind::Routed { .. } | EventKind::Stabilized { .. }) && !full.covers(event.id) {
                    return Err(format!("{name} seed {seed}: the play-by-play leaves out event #{} ({})", event.id.0, event.kind.key()));
                }
            }
            told += 1;
        }
    }
    Ok(format!("{told} party fights: every death, severing, rout and rescue is told"))
}

/// Narration quality over the corpus: every event kind that occurs reaches prose or is
/// bookkeeping, beats are varied, and nothing is said twice in a row or too often.
pub fn quality(lab: &Lab, _: bool) -> SuiteResult {
    let text = &lab.text;
    let mut coverage = Coverage::new(lab);
    let mut worst_repeats = 0;
    // Every verb the pack can use for a blow, to see how many of them fights actually reach.
    let mut vocabulary: Vec<&str> = text.verbs.iter().flat_map(|table| table.tiers.iter().flatten().chain(&table.finishers)).map(String::as_str).collect();
    vocabulary.sort_unstable();vocabulary.dedup();
    let mut used: hashbrown::HashSet<&str> = hashbrown::HashSet::new();
    let (mut runs, mut repeated_runs) = (0u64, 0u64);
    for name in crate::bounds::QUALITY_SCENARIOS {
        let scenario = lab.scenario(name).map_err(|error| error.to_string())?;
        let cell = scenario.cells().remove(0);
        for seed in 1..=crate::bounds::QUALITY_SEEDS {
            let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
            let dossier = lab.dossier(&instance);
            let reading = Reading::new(Source { pack: &lab.pack, text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: None });
            let tell = |tier: Tier| narrate(&reading, tier, Viewpoint::Omniscient);
            let full = tell(Tier::Full);
            coverage.add(&reading, &full, &tell(Tier::Headline));
            if let Some(pair) = full.sentences.windows(2).find(|pair| pair[0].text == pair[1].text) { return Err(format!("{name} seed {seed}: `{}` is said twice in a row in the {:?} tier", pair[0].text, full.tier)); }
            let distinct: hashbrown::HashSet<&str> = full.sentences.iter().map(|sentence| sentence.text.as_str()).collect();
            let repeats = (full.sentences.len() - distinct.len()) * 1000 / full.sentences.len().max(1);
            if repeats >= crate::bounds::REPEATED_SHARE { return Err(format!("{name} seed {seed}: {repeats}‰ of the full tier's {} sentences repeat an earlier one", full.sentences.len())); }
            worst_repeats = worst_repeats.max(repeats);
            // Five words in a row that an earlier sentence of the same telling already used: the
            // reader hears the template. Names are part of the count; a fight has few of them.
            let mut seen: hashbrown::HashSet<[&str; 5]> = hashbrown::HashSet::new();
            for sentence in &full.sentences {
                let words: Vec<&str> = sentence.text.split_whitespace().collect();
                let mut fresh = Vec::new();
                for run in words.windows(5) {
                    let run: [&str; 5] = run.try_into().expect("five words");
                    runs += 1;
                    if seen.contains(&run) { repeated_runs += 1; } else { fresh.push(run); }
                }
                seen.extend(fresh);
                for verb in &vocabulary { if !used.contains(verb) && sentence.text.contains(verb) { used.insert(verb); } }
            }
        }
    }
    let silent = coverage.silent();
    if let Some(kind) = silent.iter().find(|kind| text.weight(**kind) >= text.line_threshold) { return Err(format!("`{}` occurred {} times and no full-tier sentence ever told it", EVENT_KEYS[*kind], coverage.occurred[*kind])); }
    if coverage.distinct_keys() < crate::bounds::BEAT_KINDS { return Err(format!("only {} distinct beat kinds appear across the corpus", coverage.distinct_keys())); }
    let echo = repeated_runs * 1000 / runs.max(1);
    if echo > crate::bounds::ECHOED_RUNS { return Err(format!("{echo}‰ of five-word runs in the full tier repeat an earlier sentence of the same fight; at most {}‰ allowed", crate::bounds::ECHOED_RUNS)); }
    if used.len() < crate::bounds::VERBS_USED { return Err(format!("only {} of the pack's {} verbs for a blow appear across the corpus; {} wanted", used.len(), vocabulary.len(), crate::bounds::VERBS_USED)); }
    let bookkeeping: Vec<&str> = silent.iter().map(|kind| EVENT_KEYS[*kind]).collect();
    let fired = coverage.fired.iter().filter(|count| **count > 0).count();
    Ok(format!("{} fights: every event kind that occurred is told except bookkeeping below the line threshold ({}); {} beat kinds; {fired} of {} storylets fired; at most {worst_repeats}‰ repeated sentences in a fight; {echo}‰ of five-word runs echo an earlier sentence; {} of {} verbs used",
        coverage.fights, bookkeeping.join(", "), coverage.distinct_keys(), coverage.fired.len(), used.len(), vocabulary.len()))
}

/// What a reader would stumble on, over the standard scenarios: a pronoun with no one or two
/// to stand for, a gauge told in prose, "a" before a vowel, a headline that names or leaves out
/// what the telling does not, one sentence shape standing in too much of a long fight, and (rarely) a
/// sentence that says again what the one before it said.
pub fn reads_well(lab: &Lab, _: bool) -> SuiteResult {
    let (mut fights, mut restating, mut worst) = (0u64, 0u64, 0usize);
    for name in crate::measure::STANDARD {
        let measure = crate::measure::run(lab, name, 1..=crate::bounds::LINT_SEEDS)?;
        let found = &measure.found;
        for (kind, list) in [("unresolved pronoun", &found.unresolved), ("ambiguous pronoun", &found.ambiguous), ("gauge in prose", &found.gauge_prose), ("grammar", &found.grammar), ("headline", &found.headline), ("unchanged body", &found.unchanged_body), ("vague object", &found.vague), ("deed told twice", &found.deed_twice)] {
            if let Some(first) = list.first() { return Err(format!("{name}: {} {kind} finding(s) in seeds 1..={}, for instance {first}", list.len(), crate::bounds::LINT_SEEDS)); }
        }
        if measure.gauge_only > 0 { return Err(format!("{name}: {} sentence(s) tell only that a gauge moved", measure.gauge_only)); }
        if let Some(share) = measure.long_skeleton_share.iter().max().filter(|share| **share > crate::bounds::SKELETON_SHARE) {
            return Err(format!("{name}: one sentence shape makes up {share}\u{2030} of a long fight; at most {}\u{2030} allowed (`battlelab measure {name} --detail` names it)", crate::bounds::SKELETON_SHARE));
        }
        if let Some(share) = measure.nerve_share.iter().max().filter(|share| **share > crate::bounds::NERVE_SHARE) {
            return Err(format!("{name}: {share}\u{2030} of a fight's sentences are about nerve moving (courage taken or lost, a turn of the tide); at most {}\u{2030} allowed", crate::bounds::NERVE_SHARE));
        }
        if let Some(share) = measure.long_verb_share.iter().max().filter(|share| **share > crate::bounds::SKELETON_SHARE) {
            return Err(format!("{name}: one verb makes up {share}\u{2030} of a long fight; at most {}\u{2030} allowed", crate::bounds::SKELETON_SHARE));
        }
        worst = worst.max(measure.long_skeleton_share.iter().copied().max().unwrap_or(0));
        fights += measure.fights;
        restating += measure.fights_restating;
    }
    if restating * 1000 > fights * crate::bounds::RESTATING_FIGHTS { return Err(format!("{restating} of {fights} fights hold a sentence that says again what the one before it said; at most {}\u{2030} allowed", crate::bounds::RESTATING_FIGHTS)); }
    Ok(format!("{fights} fights over {} scenarios: no unresolved or ambiguous pronoun, gauge prose, grammar slip, headline fault, body told unchanged or vague object; {restating} restate; commonest shape at most {worst}\u{2030} of a long fight", crate::measure::STANDARD.len()))
}
