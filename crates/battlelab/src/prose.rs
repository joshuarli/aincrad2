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
/// The summary is at most this share of the play-by-play's sentences, permille.
pub const SUMMARY_SHARE: usize = 400;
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
        // A blow is worded by a verb in a common frame or by a sentence of its own; either is one way of telling it.
        let wordings: std::collections::BTreeSet<(Option<&str>, u32, u16)> = full.sentences.iter().filter(|sentence| sentence.evidence.first().and_then(|id| source.log.get(*id)).is_some_and(|event| matches!(event.kind, EventKind::AttackResolved { degree, .. } if degree != Degree::Miss)))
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
        let (full, summary) = (narrate(&reading, Tier::Full, Viewpoint::Omniscient), narrate(&reading, Tier::Summary, Viewpoint::Omniscient));
        audit(source, &full, &summary, reading.hits).map_err(|error| format!("duel-mirror seed {seed}: {error}"))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_summary_names_the_limb_a_blow_crippled() {
        use a2_battle::record::{Event,Log,Condition};
        use a2_battle::{AbilityId,ChannelId,EventId,PartId,WoundId};
        let mut lab=crate::tests::lab();lab.text.summary_limit=2;
        let scenario=lab.scenario("party-vs-kobolds").unwrap();let instance=scenario.instantiate(&lab.pack,42,&scenario.cells().remove(0));let dossier=lab.dossier(&instance);
        let part=PartId(4);
        let kinds=[
            EventKind::BattleStarted,
            EventKind::AttackResolved {attacker:ActorId(0),target:ActorId(3),ability:AbilityId(0),location:Some(part),margin:0,degree:Degree::Hit},
            EventKind::DamageApplied {target:ActorId(3),by:Some(ActorId(0)),part:Some(part),channel:ChannelId(0),amount:40,vitality:40},
            EventKind::WoundCreated {target:ActorId(3),part,kind:WoundId(0),severity:3},
            EventKind::PartConditionChanged {actor:ActorId(3),part,from:Condition::Sound,to:Condition::Crippled},
            EventKind::BattleEnded {stalled:false},
        ];
        let log=Log {events:kinds.into_iter().enumerate().map(|(index,kind)|Event {id:EventId(index as u32),tick:match index {0=>0,5=>2,_=>1},cause:match index {2=>Some(EventId(1)),3|4=>Some(EventId(2)),_=>None},kind}).collect()};
        let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&instance.setup,dossier:&dossier,log:&log,trace:None});
        let summary=narrate(&reading,Tier::Summary,Viewpoint::Omniscient);
        assert!(summary.sentences.len()<=2);
        assert!(summary.sentences.iter().flat_map(|sentence|&sentence.spans).any(|span|matches!(span.mention,a2_battle_text::Mention::Part {part:known,..} if known==part)),"the summary counts a blow but omits the limb it crippled: {}",summary.text());
        for event in &log.events[1..] {assert!(summary.covers(event.id));}
    }

    #[test]
    fn a_short_summary_keeps_carried_wounds_without_recalling_them_twice() {
        use a2_battle::record::{Event,Log};
        use a2_battle::{EventId,Injury,PartId,WoundId};
        let mut lab=crate::tests::lab();lab.text.summary_limit=2;
        let scenario=lab.scenario("party-vs-kobolds").unwrap();let mut instance=scenario.instantiate(&lab.pack,42,&scenario.cells().remove(0));
        let parts=[PartId(0),PartId(1),PartId(4)];
        instance.setup.combatants[0].injuries=parts.iter().map(|part|Injury {part:*part,wound:Some(WoundId(0)),severity:1,permanent:false,treated:true,prosthetic:None}).collect();
        let dossier=Dossier {people:instance.setup.combatants.iter().map(|combatant|PersonCard {actor:combatant.id,name:format!("P{}",combatant.id.0),..Default::default()}).collect(),..Default::default()};
        let mut kinds=vec![EventKind::BattleStarted];
        kinds.extend(parts.iter().map(|part|EventKind::EnteredHurt {actor:ActorId(0),part:*part,wound:Some(WoundId(0)),prosthetic:None}));
        kinds.extend([
            EventKind::GaugeChanged {actor:ActorId(0),gauge:lab.pack.core.vitality,from:100,to:99},
            EventKind::GaugeChanged {actor:ActorId(0),gauge:lab.pack.core.vitality,from:99,to:98},
            EventKind::BattleEnded {stalled:false},
        ]);
        let log=Log {events:kinds.into_iter().enumerate().map(|(index,kind)|Event {id:EventId(index as u32),tick:index as u32,cause:None,kind}).collect()};
        let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&instance.setup,dossier:&dossier,log:&log,trace:None});
        let summary=narrate(&reading,Tier::Summary,Viewpoint::Omniscient);
        assert!(summary.sentences.len()<=2);
        for event in &log.events[1..=3] {assert!(summary.covers(event.id),"a redundant wound recall displaced the carried-wounds beat: {}",summary.text());}
        assert!(summary.covers(log.events.last().unwrap().id));
        assert_eq!(summary.sentences.iter().filter(|sentence|matches!(sentence.cites,Some(a2_battle_text::Citation::CarriedWound(..)))).count(),1);
    }

    #[test]
    fn compressed_consequences_keep_the_ending_that_carries_their_evidence() {
        use a2_battle::record::{Event,Log};
        use a2_battle::EventId;
        let mut lab=crate::tests::lab();lab.text.summary_limit=2;
        let scenario=lab.scenario("party-vs-kobolds").unwrap();let instance=scenario.instantiate(&lab.pack,42,&scenario.cells().remove(0));let dossier=lab.dossier(&instance);
        let log=Log {events:[EventKind::BattleStarted,EventKind::Died {actor:ActorId(3),by:Some(ActorId(0))},EventKind::Died {actor:ActorId(4),by:Some(ActorId(1))},EventKind::Routed {actor:ActorId(5)},EventKind::BattleEnded {stalled:false}].into_iter().enumerate().map(|(index,kind)|Event {id:EventId(index as u32),tick:index as u32,cause:None,kind}).collect()};
        let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&instance.setup,dossier:&dossier,log:&log,trace:None});
        let summary=narrate(&reading,Tier::Summary,Viewpoint::Omniscient);
        assert!(summary.sentences.len()<=2);
        for event in &log.events[1..] {assert!(summary.covers(event.id),"missing {} in compressed consequences",event.kind.key());}
    }

    #[test]
    fn a_party_summary_keeps_every_grave_event_when_compressed() {
        let lab=crate::tests::lab();let scenario=lab.scenario("party-vs-kobolds").unwrap();let cell=scenario.cells().remove(0);
        let (instance,outcome)=lab.fight(scenario,42,&cell,Recorder::Log);let dossier=lab.dossier(&instance);
        let reading=Reading::new(Source {pack:&lab.pack,text:&lab.text,setup:&instance.setup,dossier:&dossier,log:&outcome.log,trace:None});
        let summary=narrate(&reading,Tier::Summary,Viewpoint::Omniscient);
        for event in outcome.log.events.iter().filter(|event|matches!(event.kind,EventKind::Died {..}|EventKind::PartSevered {..}|EventKind::Routed {..}|EventKind::Stabilized {..})) {
            assert!(summary.covers(event.id),"missing #{} {}: {:?}; beats {:?}",event.id.0,event.kind.key(),summary.sentences.iter().map(|sentence|(&sentence.text,&sentence.evidence)).collect::<Vec<_>>(),reading.beats.iter().filter(|beat|beat.evidence.contains(&event.id)||beat.key=="battle-ended").map(|beat|(beat.id,beat.key,beat.significance,&beat.evidence)).collect::<Vec<_>>());
        }
        assert!(summary.sentences.len()<=crate::bounds::PARTY_SUMMARY_SENTENCES);
    }
}

/// Narration quality over the corpus: every event kind that occurs reaches prose or is
/// bookkeeping, summaries keep what matters, beats are varied, and nothing is said twice
/// in a row or too often.
pub fn quality(lab: &Lab, _: bool) -> SuiteResult {
    let text = &lab.text;
    let mut coverage = Coverage::new(lab);
    let (mut weighty, mut kept) = (0u64, 0u64);
    let mut worst_repeats = 0;
    // Every verb the pack can use for a blow, to see how many of them fights actually reach.
    let vocabulary: std::collections::BTreeSet<&str> = text.verbs.iter().flat_map(|table| table.tiers.iter().flatten().chain(&table.finishers)).map(String::as_str).collect();
    let mut used: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    let (mut runs, mut repeated_runs, mut summary_sentences) = (0u64, 0u64, 0u64);
    for name in crate::bounds::QUALITY_SCENARIOS {
        let scenario = lab.scenario(name).map_err(|error| error.to_string())?;
        let cell = scenario.cells().remove(0);
        for seed in 1..=crate::bounds::QUALITY_SEEDS {
            let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
            let dossier = lab.dossier(&instance);
            let reading = Reading::new(Source { pack: &lab.pack, text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: None });
            let tell = |tier: Tier| narrate(&reading, tier, Viewpoint::Omniscient);
            let (full, summary) = (tell(Tier::Full), tell(Tier::Summary));
            coverage.add(&reading, &full, &summary, &tell(Tier::Headline));
            for narration in [&full, &summary] {
                if let Some(pair) = narration.sentences.windows(2).find(|pair| pair[0].text == pair[1].text) { return Err(format!("{name} seed {seed}: `{}` is said twice in a row in the {:?} tier", pair[0].text, narration.tier)); }
            }
            let distinct: std::collections::BTreeSet<&str> = full.sentences.iter().map(|sentence| sentence.text.as_str()).collect();
            let repeats = (full.sentences.len() - distinct.len()) * 1000 / full.sentences.len().max(1);
            if repeats >= crate::bounds::REPEATED_SHARE { return Err(format!("{name} seed {seed}: {repeats}‰ of the full tier's {} sentences repeat an earlier one", full.sentences.len())); }
            worst_repeats = worst_repeats.max(repeats);
            // Five words in a row that an earlier sentence of the same telling already used: the
            // reader hears the template. Names are part of the count; a fight has few of them.
            let mut seen: std::collections::BTreeSet<[&str; 5]> = std::collections::BTreeSet::new();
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
            summary_sentences += summary.sentences.len() as u64;
            let heavy: std::collections::BTreeSet<a2_battle::EventId> = reading.beats.iter().filter(|beat| beat.significance >= text.beat_threshold).flat_map(|beat| beat.evidence.iter().copied()).collect();
            weighty += heavy.len() as u64;
            kept += heavy.iter().filter(|event| summary.covers(**event)).count() as u64;
        }
    }
    let silent = coverage.silent();
    if let Some(kind) = silent.iter().find(|kind| text.weight(**kind) >= text.line_threshold) { return Err(format!("`{}` occurred {} times and no full-tier sentence ever told it", EVENT_KEYS[*kind], coverage.occurred[*kind])); }
    let share = kept * 1000 / weighty.max(1);
    if share < crate::bounds::SUMMARY_COVERAGE { return Err(format!("summaries cover {share}‰ of the {weighty} events in beats at or above the beat threshold; {}‰ are required", crate::bounds::SUMMARY_COVERAGE)); }
    if coverage.keys.len() < crate::bounds::BEAT_KINDS { return Err(format!("only {} distinct beat kinds appear across the corpus", coverage.keys.len())); }
    let echo = repeated_runs * 1000 / runs.max(1);
    if echo > crate::bounds::ECHOED_RUNS { return Err(format!("{echo}‰ of five-word runs in the full tier repeat an earlier sentence of the same fight; at most {}‰ allowed", crate::bounds::ECHOED_RUNS)); }
    if used.len() < crate::bounds::VERBS_USED { return Err(format!("only {} of the pack's {} verbs for a blow appear across the corpus; {} wanted", used.len(), vocabulary.len(), crate::bounds::VERBS_USED)); }
    let per_fight = summary_sentences * 10 / coverage.fights.max(1);
    if !(crate::bounds::SUMMARY_LENGTH.0..=crate::bounds::SUMMARY_LENGTH.1).contains(&per_fight) { return Err(format!("a summary runs to {}.{} sentences on average; {}.{} to {}.{} wanted", per_fight / 10, per_fight % 10, crate::bounds::SUMMARY_LENGTH.0 / 10, crate::bounds::SUMMARY_LENGTH.0 % 10, crate::bounds::SUMMARY_LENGTH.1 / 10, crate::bounds::SUMMARY_LENGTH.1 % 10)); }
    let bookkeeping: Vec<&str> = silent.iter().map(|kind| EVENT_KEYS[*kind]).collect();
    let fired = coverage.fired.iter().filter(|count| **count > 0).count();
    Ok(format!("{} fights: every event kind that occurred is told except bookkeeping below the line threshold ({}); summaries cover {share}‰ of weighty events; {} beat kinds; {fired} of {} storylets fired; at most {worst_repeats}‰ repeated sentences in a fight; {echo}‰ of five-word runs echo an earlier sentence; {} of {} verbs used; summaries average {}.{} sentences",
        coverage.fights, bookkeeping.join(", "), coverage.keys.len(), coverage.fired.len(), used.len(), vocabulary.len(), per_fight / 10, per_fight % 10))
}
