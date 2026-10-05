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
use crate::lab::Lab;

/// A sentence may be said at most this many times in one narration.
pub const SENTENCE_REPEATS: usize = 2;
/// The summary is at most this share of the play-by-play's sentences, permille.
pub const SUMMARY_SHARE: usize = 400;
/// A fight with at least `HITS_FOR_VARIETY` landed blows uses at least this many distinct verbs for them.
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
pub fn audit(source: Source<'_>, full: &Narration, summary: &Narration, hits: u32) -> Result<(), String> {
    for narration in [full, summary] {
        let mut counts = std::collections::BTreeMap::new();
        for sentence in &narration.sentences {
            if sentence.text.contains('{') || sentence.text.contains('}') { return Err(format!("unresolved placeholder in `{}`", sentence.text)); }
            if sentence.text.trim().is_empty() { return Err("an empty sentence".to_owned()); }
            *counts.entry(sentence.text.as_str()).or_insert(0usize) += 1;
        }
        if let Some((text, count)) = counts.iter().find(|(_, count)| **count > SENTENCE_REPEATS) { return Err(format!("`{text}` is said {count} times in one {:?} narration", narration.tier)); }
        for pair in narration.sentences.windows(2) { if pair[0].text == pair[1].text { return Err(format!("`{}` is said twice in a row", pair[0].text)); } }
    }
    for event in &source.log.events {
        if matches!(event.kind, EventKind::WoundCreated { .. } | EventKind::PartSevered { .. } | EventKind::Died { .. }) && !full.covers(event.id) {
            return Err(format!("event #{} ({}) is not told in the full tier", event.id.0, event.kind.key()));
        }
    }
    if summary.sentences.len() * 1000 > full.sentences.len() * SUMMARY_SHARE && summary.sentences.len() > 1 { return Err(format!("the summary has {} sentences against {} in full", summary.sentences.len(), full.sentences.len())); }
    if hits >= HITS_FOR_VARIETY {
        let mut verbs: Vec<&str> = full.sentences.iter().filter(|sentence| sentence.evidence.first().and_then(|id| source.log.get(*id)).is_some_and(|event| matches!(event.kind, EventKind::AttackResolved { degree, .. } if degree != Degree::Miss)))
            .filter_map(|sentence| sentence.verb.as_deref()).collect();
        verbs.sort_unstable();
        verbs.dedup();
        if verbs.len() < DISTINCT_VERBS { return Err(format!("{hits} blows landed but only {} distinct verbs told them: {verbs:?}", verbs.len())); }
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
        let (full, summary) = (narrate(&reading, Tier::Full, Viewpoint::Omniscient), narrate(&reading, Tier::Summary, Viewpoint::Omniscient));
        audit(source, &full, &summary, reading.hits).map_err(|error| format!("duel-mirror seed {seed}: {error}"))?;
        if narrate(&reading, Tier::Headline, Viewpoint::Omniscient).sentences.len() != 1 { return Err(format!("duel-mirror seed {seed}: the headline is not one sentence")); }
        sentences += full.sentences.len();
        // The same fight told about people whose names are markup: none of it may reach the page raw.
        let ids: Vec<ActorId> = instance.setup.combatants.iter().map(|combatant| combatant.id).collect();
        let hostile = hostile_dossier(&ids);
        let page = sheet::sheet(&Reading::new(Source { dossier: &hostile, ..source }), Viewpoint::Omniscient);
        if page.contains("<b>R&n") || !page.contains("&lt;b&gt;R&amp;n") { return Err(format!("duel-mirror seed {seed}: a dossier name reached the sheet unescaped")); }
    }
    Ok(format!("100 duels narrated, {} full-tier sentences, structure and coverage hold", sentences))
}

/// Party fights told short: the summary stays within its limit and still tells every
/// death, severing, rout and rescue.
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
            let (full, summary) = (narrate(&reading, Tier::Full, Viewpoint::Omniscient), narrate(&reading, Tier::Summary, Viewpoint::Omniscient));
            audit(source, &full, &summary, reading.hits).map_err(|error| format!("{name} seed {seed}: {error}"))?;
            if summary.sentences.len() > crate::bounds::PARTY_SUMMARY_SENTENCES { return Err(format!("{name} seed {seed}: the summary runs to {} sentences", summary.sentences.len())); }
            for event in &outcome.log.events {
                if matches!(event.kind, EventKind::Died { .. } | EventKind::PartSevered { .. } | EventKind::Routed { .. } | EventKind::Stabilized { .. }) && !summary.covers(event.id) {
                    return Err(format!("{name} seed {seed}: the summary leaves out event #{} ({})", event.id.0, event.kind.key()));
                }
            }
            told += 1;
        }
    }
    Ok(format!("{told} party fights: every summary is within {} sentences and tells every death, severing, rout and rescue", crate::bounds::PARTY_SUMMARY_SENTENCES))
}
