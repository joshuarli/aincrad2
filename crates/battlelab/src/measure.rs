//! `battlelab measure`: how a scenario's fights read, in numbers. Lines per fight, how much
//! of a fight is one sentence shape, and what the narration lint finds. Used to judge a change
//! to the phrasebook or the narrator over a seed range before and after.

use a2_battle::Recorder;
use a2_battle_text::lint::{self, Findings};
use a2_battle_text::narrate::{Tier, narrate};
use a2_battle_text::reading::{Reading, Source, Viewpoint};
use a2_battle_text::sheet;

use crate::lab::Lab;

/// The scenarios a change to the narration is judged on.
pub const STANDARD: [&str; 15] = ["floor1-frenzy-boar", "floor1-ruin-kobold-trooper-pair", "party-vs-kobolds", "party-3v3-wolves", "boss-floor1", "boss-floor2", "duel-mirror", "party-leader-death", "flee-from-many", "tempo-ambush", "floor1-hill-wolf-party", "floor3-dark-elf-skirmisher", "floor2-storm-hornet", "party-vs-windwasps", "solo-vs-windwasps"];

/// What one scenario's fights came to over a seed range.
#[derive(Default, Debug)]
pub struct Measure {
    pub fights: u64,
    /// Sentences of prose the sheet shows, per fight.
    pub prose: Vec<usize>,
    /// Rows of damage that no sentence tells, per fight.
    pub between: Vec<usize>,
    /// Sentences the full tier holds that the sheet leaves out because they only move a gauge.
    pub gauge_only: usize,
    /// The share, permille, of a fight's sentences that have its commonest skeleton, per fight.
    pub skeleton_share: Vec<usize>,
    /// The same, for the fights long enough that one shape in every few sentences is a pattern.
    pub long_skeleton_share: Vec<usize>,
    /// The share, permille, of a fight's sentences that tell nerve moving (courage taken or lost, a turn of the tide), per fight.
    pub nerve_share: Vec<usize>,
    /// The share, permille, of a long fight's sentences that use its commonest verb, per fight.
    pub long_verb_share: Vec<usize>,
    /// Sentences the full tier tells over the whole range.
    pub sentences: usize,
    /// How many different skeletons those sentences have between them.
    pub distinct_skeletons: usize,
    pub found: Findings,
    pub fights_with_findings: u64,
    pub fights_restating: u64,
    pub commonest: Vec<(String, usize)>,
}

pub fn run(lab: &Lab, name: &str, seeds: std::ops::RangeInclusive<u64>) -> Result<Measure, String> {
    let scenario = lab.scenario(name).map_err(|error| error.to_string())?;
    let mut measure = Measure::default();
    let mut skeletons: hashbrown::HashMap<String, usize> = hashbrown::HashMap::new();
    let mut all_skeletons: hashbrown::HashSet<String> = hashbrown::HashSet::new();
    for seed in seeds {
        let cell = scenario.cells().remove(0);
        let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Full);
        let dossier = lab.dossier(&instance);
        let source = Source { pack: &lab.pack, text: &lab.text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: outcome.trace.as_ref() };
        let reading = Reading::new(source);
        let full = narrate(&reading, Tier::Full, Viewpoint::Omniscient);
        let headline = narrate(&reading, Tier::Headline, Viewpoint::Omniscient);
        let (prose, between) = sheet::row_counts(&reading, Viewpoint::Omniscient);
        measure.fights += 1;
        measure.prose.push(prose);
        measure.between.push(between);
        measure.gauge_only += full.sentences.iter().filter(|sentence| lint::only_gauges(source, sentence)).count();
        let (skeleton, count) = lint::commonest_skeleton(&full);
        measure.skeleton_share.push(count * 1000 / full.sentences.len().max(1));
        if full.sentences.len() >= crate::bounds::SKELETON_MIN_SENTENCES { measure.long_skeleton_share.push(count * 1000 / full.sentences.len()); }
        *skeletons.entry(skeleton).or_default() += count;
        measure.sentences += full.sentences.len();
        all_skeletons.extend(full.sentences.iter().map(lint::skeleton));
        let (nerve, total) = lint::nerve_chatter(&full);
        measure.nerve_share.push(nerve * 1000 / total.max(1));
        if total >= crate::bounds::SKELETON_MIN_SENTENCES { measure.long_verb_share.push(lint::commonest_verb(&full).1 * 1000 / total); }
        let found = lint::findings(source, &full, &headline);
        if !found.is_empty() { measure.fights_with_findings += 1; }
        if !found.restated.is_empty() { measure.fights_restating += 1; }
        measure.found.unresolved.extend(found.unresolved);
        measure.found.ambiguous.extend(found.ambiguous);
        measure.found.gauge_prose.extend(found.gauge_prose);
        measure.found.restated.extend(found.restated);
        measure.found.grammar.extend(found.grammar);
        measure.found.headline.extend(found.headline);
        measure.found.unchanged_body.extend(found.unchanged_body);
        measure.found.vague.extend(found.vague);
        measure.found.deed_twice.extend(found.deed_twice);
    }
    let mut commonest: Vec<(String, usize)> = skeletons.into_iter().collect();
    commonest.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    commonest.truncate(3);
    measure.commonest = commonest;
    measure.distinct_skeletons = all_skeletons.len();
    Ok(measure)
}

fn mean(values: &[usize]) -> usize { values.iter().sum::<usize>() * 10 / values.len().max(1) }

/// One line per scenario, then with `detail` what the lint found and the commonest skeletons.
pub fn text(lab: &Lab, name: &str, measure: &Measure, detail: bool) -> String {
    let found = &measure.found;
    let mut out = format!(
        "{name:<28} fights {:>3}  prose/fight {:>4.1} (max {:>3})  between {:>4.1}  skeleton {:>3.0}‰ mean {:>3}‰ worst  distinct/100 {:>5.1}  gauge-only {:>4}  gauge-prose {:>3}  unresolved {:>3}  ambiguous {:>3}  restated {:>3}  grammar {:>2}  headline {:>2}  body {:>2}  vague {:>2}  twice {:>2}  nerve {:>3.0}‰ worst  verb {:>3}‰ worst\n",
        measure.fights, mean(&measure.prose) as f64 / 10.0, measure.prose.iter().max().copied().unwrap_or(0), mean(&measure.between) as f64 / 10.0,
        mean(&measure.skeleton_share) as f64 / 10.0, measure.skeleton_share.iter().max().copied().unwrap_or(0), measure.distinct_skeletons as f64 * 100.0 / measure.sentences.max(1) as f64, measure.gauge_only,
        found.gauge_prose.len(), found.unresolved.len(), found.ambiguous.len(), found.restated.len(), found.grammar.len(), found.headline.len(),
        found.unchanged_body.len(), found.vague.len(), found.deed_twice.len(), measure.nerve_share.iter().max().copied().unwrap_or(0), measure.long_verb_share.iter().max().copied().unwrap_or(0),
    );
    if detail {
        for (label, list) in [("unresolved", &found.unresolved), ("ambiguous", &found.ambiguous), ("gauge in prose", &found.gauge_prose), ("restated", &found.restated), ("grammar", &found.grammar), ("headline", &found.headline), ("unchanged body", &found.unchanged_body), ("vague", &found.vague), ("deed told twice", &found.deed_twice)] {
            let mut counts: std::collections::BTreeMap<&String, usize> = std::collections::BTreeMap::new();
            for item in list { *counts.entry(item).or_default() += 1; }
            let mut ranked: Vec<(&String, usize)> = counts.into_iter().collect();
            ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
            for (item, count) in ranked.iter().take(40) { out.push_str(&format!("    {label} x{count}: {}\n", with_wording(lab, item))); }
            if ranked.len() > 40 { out.push_str(&format!("    {label}: and {} more shapes\n", ranked.len() - 40)); }
        }
        for (skeleton, count) in &measure.commonest { out.push_str(&format!("    skeleton x{count}: {skeleton}\n")); }
    }
    out
}

/// A finding with the pack's wording behind it spelled out: the phrase's key and conditions, and
/// the template with its holes in braces.
fn with_wording(lab: &Lab, note: &str) -> String {
    let Some((head, tail)) = note.rsplit_once(" [phrase ") else { return note.to_owned(); };
    let numbers: Vec<usize> = tail.trim_end_matches(']').split(" variant ").filter_map(|part| part.parse().ok()).collect();
    let [phrase, variant] = numbers[..] else { return note.to_owned(); };
    let Some(wording) = lab.text.phrases.get(phrase) else { return note.to_owned(); };
    let template: String = wording.texts[variant].pieces.iter().map(|piece| match piece { a2_battle_text::pack::Piece::Text(text) => text.clone(), a2_battle_text::pack::Piece::Hole(hole) => format!("{{{hole:?}}}") }).collect();
    format!("{head}\n        = phrase \"{}\" {:?} text {variant}: {template}", lab.text.keys[usize::from(wording.key.0)], wording.when)
}
