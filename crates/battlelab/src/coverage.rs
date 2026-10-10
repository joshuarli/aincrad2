//! Narration coverage: what a corpus of narrated fights actually said, and with what.
//! It answers which event kinds reach prose and through which phrase or storylet, which
//! kinds never do, which phrases are never chosen and which storylets never fire.

use hashbrown::HashMap;

use a2_battle::record::{Condition, Degree, EVENT_KEYS, EVENT_KINDS};
use a2_battle::scenario::Scenario;
use a2_battle::Recorder;
use a2_battle::pack::GuardKind;
use a2_battle_text::narrate::{Narration, Tier, narrate};
use a2_battle_text::pack::{Cond, Ending, KeyId};
use a2_battle_text::reading::{Reading, Source, Viewpoint};

use crate::lab::Lab;

/// What told an event: a phrase chosen for a moment, or a storylet's beat.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Teller {
    Phrase(KeyId),
    Storylet(u16),
}

#[derive(Clone, Debug)]
pub struct Coverage {
    pub fights: u64,
    /// Events of each kind in the corpus, indexed like `EventKind::index`.
    pub occurred: Vec<u64>,
    /// Those among them in the evidence of a full-tier sentence.
    pub narrated: Vec<u64>,
    /// How often each teller's sentences (in the full or headline tier) accounted for an event of each kind.
    pub tellers: HashMap<(usize, Teller), u64>,
    /// Times each variant of each phrase was said, in any tier.
    pub selected: Vec<Vec<u64>>,
    /// Beats each storylet recognized, and how many of them became a sentence in the full tier.
    pub fired: Vec<u64>,
    pub told: Vec<u64>,
    /// Sentences per phrase key in the full tier.
    keys: Vec<u64>,
}

impl Coverage {
    pub fn new(lab: &Lab) -> Coverage {
        Coverage {
            fights: 0, occurred: vec![0; EVENT_KINDS], narrated: vec![0; EVENT_KINDS], tellers: HashMap::new(),
            selected: lab.text.phrases.iter().map(|phrase| vec![0; phrase.texts.len()]).collect(),
            fired: vec![0; lab.text.storylets.len()], told: vec![0; lab.text.storylets.len()], keys: vec![0; lab.text.keys.len()],
        }
    }

    /// Adds one read fight and its narrations at each tier.
    pub fn add(&mut self, reading: &Reading<'_>, full: &Narration, headline: &Narration) {
        let source: Source<'_> = reading.source;
        self.fights += 1;
        for event in &source.log.events {
            self.occurred[event.kind.index()] += 1;
            if full.covers(event.id) { self.narrated[event.kind.index()] += 1; }
        }
        for beat in &reading.beats { if let Some(storylet) = beat.storylet { self.fired[usize::from(storylet)] += 1; } }
        for sentence in &full.sentences { if let Some(storylet) = sentence.storylet { self.told[usize::from(storylet)] += 1; } }
        for narration in [full, headline] {
            for sentence in &narration.sentences {
                self.selected[sentence.phrase as usize][usize::from(sentence.variant)] += 1;
                if narration.tier == Tier::Headline { continue; }
                self.keys[usize::from(sentence.key.0)] += 1;
                let teller = sentence.storylet.map_or(Teller::Phrase(sentence.key), Teller::Storylet);
                for kind in sentence.evidence.iter().filter_map(|id| source.log.get(*id)).map(|event| event.kind.index()) { *self.tellers.entry((kind, teller)).or_default() += 1; }
            }
        }
    }

    /// Kinds that occurred in the corpus and were never in a full-tier sentence's evidence.
    pub fn silent(&self) -> Vec<usize> { (0..EVENT_KINDS).filter(|&kind| self.occurred[kind] > 0 && self.narrated[kind] == 0).collect() }

    /// Sentences with this phrase key in the full tier.
    pub fn key_count(&self, key: KeyId) -> u64 { self.keys[usize::from(key.0)] }

    /// Phrase keys used by at least one full-tier sentence.
    pub fn distinct_keys(&self) -> usize { self.keys.iter().filter(|count| **count > 0).count() }
}

/// Fights the first cell of `scenario` over an inclusive seed range and narrates each
/// fight at every tier from the chronicler's viewpoint.
pub fn run(lab: &Lab, scenario: &Scenario, seeds: (u64, u64)) -> Coverage {
    let cell = scenario.cells().remove(0);
    let mut coverage = Coverage::new(lab);
    for seed in seeds.0..=seeds.1 {
        let (instance, outcome) = lab.fight(scenario, seed, &cell, Recorder::Log);
        let dossier = lab.dossier(&instance);
        let reading = Reading::new(Source { pack: &lab.pack, text: &lab.text, setup: &instance.setup, dossier: &dossier, log: &outcome.log, trace: None });
        let tell = |tier: Tier| narrate(&reading, tier, Viewpoint::Omniscient);
        coverage.add(&reading, &tell(Tier::Full), &tell(Tier::Headline));
    }
    coverage
}

/// A condition as it is written in the phrasebook.
fn cond_text(lab: &Lab, cond: &Cond) -> String {
    let pack = &lab.pack;
    let truth = |value: bool| if value { "true" } else { "false" };
    match *cond {
        Cond::Tide(band) => format!("tide={}",match band {a2_battle::tempo::TideBand::Routed=>"routed",a2_battle::tempo::TideBand::BackFoot=>"back-foot",a2_battle::tempo::TideBand::Even=>"even",a2_battle::tempo::TideBand::Pressing=>"pressing",a2_battle::tempo::TideBand::Surging=>"surging"}),
        Cond::Turn(value) => format!("turn={}",truth(value)),
        Cond::Shape(shape) => format!("shape={}",match shape {a2_battle_text::tempo::Shape::WireToWire=>"wire-to-wire",a2_battle_text::tempo::Shape::Comeback=>"comeback",a2_battle_text::tempo::Shape::Collapse=>"collapse",a2_battle_text::tempo::Shape::SeeSaw=>"see-saw",a2_battle_text::tempo::Shape::Grind=>"grind",a2_battle_text::tempo::Shape::Rout=>"rout",a2_battle_text::tempo::Shape::Ambush=>"ambush"}),
        Cond::NerveHeld(value) => format!("nerve-held={}",truth(value)),
        Cond::NerveBreak(effect) => format!("nerve-break={}",match effect {a2_battle_text::pack::NerveBreak::Hold=>"hold",a2_battle_text::pack::NerveBreak::Freeze=>"freeze",a2_battle_text::pack::NerveBreak::Run=>"run",a2_battle_text::pack::NerveBreak::Berserk=>"berserk",a2_battle_text::pack::NerveBreak::Drop=>"drop"}),
        Cond::Opening(kind) => format!("opening={}",match kind {a2_battle_text::pack::OpeningKind::Meeting=>"meeting",a2_battle_text::pack::OpeningKind::Drop=>"drop",a2_battle_text::pack::OpeningKind::Ambush=>"ambush",a2_battle_text::pack::OpeningKind::Blunder=>"blunder"}),
        Cond::Timely(value) => format!("timely={}",truth(value)),
        Cond::Deed(deed) => format!("deed={deed:?}"),
        Cond::Channel(channel) => format!("channel={}", pack.channels[channel.index()].name),
        Cond::Family(family) => format!("family={}", pack.families[family.index()].name),
        Cond::AbilityTag(tag) => format!("ability-tag={}", pack.tags[tag.index()]),
        Cond::Ability(ability) => format!("ability={}", pack.abilities[ability.index()].name),
        Cond::PartTag(tag) => format!("part-tag={}", pack.tags[tag.index()]),
        Cond::Degree(degree) => format!("degree={}", match degree { Degree::Miss => "miss", Degree::Graze => "graze", Degree::Hit => "hit", Degree::Precise => "precise" }),
        Cond::Severity(severity) => format!("severity={}", ["none", "light", "serious", "grave"].get(usize::from(severity)).copied().unwrap_or("grave")),
        Cond::Wound(wound) => format!("wound={}", pack.wounds[wound.index()].name),
        Cond::Status(status) => format!("status={}", pack.statuses[status.index()].name),
        Cond::Stance(status) => format!("stance={}", pack.statuses[status.index()].name),
        Cond::Heartening(value) => format!("heartening={}", truth(value)),
        Cond::Unnerving(value) => format!("unnerving={}", truth(value)),
        Cond::Mutual(value) => format!("mutual={}", truth(value)),
        Cond::Bleeding(value) => format!("bleeding={}", truth(value)),
        Cond::Blow(value) => format!("blow={}", truth(value)),
        Cond::Casualties(value) => format!("casualties={}", truth(value)),
        Cond::Ahead(value) => format!("ahead={}", truth(value)),
        Cond::Condition(condition) => format!("condition={}", condition_text(condition)),
        Cond::Guard(kind) => format!("guard={}", match kind { GuardKind::Block => "block", GuardKind::Parry => "parry" }),
        Cond::Held(value) => format!("held={}", truth(value)),
        Cond::Stopped(value) => format!("stopped={}", truth(value)),
        Cond::Finisher(value) => format!("finisher={}", truth(value)),
        Cond::Severed(value) => format!("severed={}", truth(value)),
        Cond::Made(value) => format!("made={}", truth(value)),
        Cond::Knows(value) => format!("knows={}", truth(value)),
        Cond::Person(value) => format!("person={}", truth(value)),
        Cond::Participant(value) => format!("participant={}", truth(value)),
        Cond::CountAtLeast(count) => format!("count-at-least={count}"),
        Cond::Duel(value) => format!("duel={}", truth(value)),
        Cond::Species(species) => format!("species={}", pack.species[species.index()].name),
        Cond::Desperate(value) => format!("desperate={}", truth(value)),
        Cond::Killed(value) => format!("killed={}", truth(value)),
        Cond::Dropped(value) => format!("dropped={}", truth(value)),
        Cond::Ending(ending) => format!("ending={}", match ending { Ending::Killed => "killed", Ending::Routed => "routed", Ending::Yielded => "yielded", Ending::Spared => "spared", Ending::Escaped => "escaped", Ending::Stalemate => "stalemate" }),
        Cond::PartWas(condition) => format!("part-was={}", condition_text(condition)),
        Cond::Destroyed(value) => format!("destroyed={}", truth(value)),
        Cond::Sight(value) => format!("sight={}", truth(value)),
        Cond::SourceKnown(value) => format!("source-known={}", truth(value)),
        Cond::ItemWeapon(value) => format!("item-weapon={}", truth(value)),
        Cond::SourceHandsAtLeast(hands) => format!("source-hands-at-least={hands}"),
        Cond::AnatomyChange(value) => format!("anatomy-change={}", truth(value)),
        Cond::Interruption(reason) => format!("interruption={}", match reason {
            a2_battle::record::InterruptionReason::SourceLost => "source-lost".into(),
            a2_battle::record::InterruptionReason::TargetLost => "target-lost".into(),
            a2_battle::record::InterruptionReason::Interrupted => "interrupted".into(),
            a2_battle::record::InterruptionReason::Control(a2_battle::state::ControlScope::Body) => "control-body".into(),
            a2_battle::record::InterruptionReason::Control(a2_battle::state::ControlScope::Part(part)) => format!("control-part-{}", part.0),
        }),
    }
}

fn condition_text(condition: Condition) -> &'static str {
    match condition { Condition::Sound => "sound", Condition::Wounded => "wounded", Condition::Crippled => "crippled", Condition::Gone => "gone" }
}

/// A phrase as its author would look for it: its key and its conditions.
pub fn phrase_label(lab: &Lab, phrase: usize) -> String {
    let phrase = &lab.text.phrases[phrase];
    let key = &lab.text.keys[usize::from(phrase.key.0)];
    if phrase.when.is_empty() { format!("\"{key}\"") } else { format!("\"{key}\" when=\"{}\"", phrase.when.iter().map(|cond| cond_text(lab, cond)).collect::<Vec<_>>().join(" ")) }
}

pub fn teller_label(lab: &Lab, teller: Teller) -> String {
    match teller {
        Teller::Phrase(key) => format!("phrase \"{}\"", lab.text.keys[usize::from(key.0)]),
        Teller::Storylet(storylet) => format!("storylet \"{}\"", lab.text.storylets[usize::from(storylet)].name),
    }
}

pub fn text(lab: &Lab, name: &str, coverage: &Coverage) -> String {
    let mut out = format!("{name}: {} fights narrated\n\nevent kinds told (events in a full-tier sentence / events that occurred), and what told them\n", coverage.fights);
    for kind in (0..EVENT_KINDS).filter(|&kind| coverage.occurred[kind] > 0 && coverage.narrated[kind] > 0) {
        let mut tellers: Vec<(u64, Teller)> = coverage.tellers.iter().filter(|((told, _), _)| *told == kind).map(|((_, teller), count)| (*count, *teller)).collect();
        tellers.sort_by_key(|&(count, teller)| (std::cmp::Reverse(count), teller));
        let tellers: Vec<String> = tellers.iter().map(|(count, teller)| format!("{} ×{count}", teller_label(lab, *teller))).collect();
        out.push_str(&format!("  {:<24} {:>6}/{:<6} {}\n", EVENT_KEYS[kind], coverage.narrated[kind], coverage.occurred[kind], tellers.join(", ")));
    }
    let weightless = |kind: &usize| lab.text.weight(*kind) < lab.text.line_threshold;
    let silent = coverage.silent();
    out.push_str("\nevent kinds that occurred and were never told\n");
    for kind in &silent { out.push_str(&format!("  {:<24} {:>6} events, weight {}{}\n", EVENT_KEYS[*kind], coverage.occurred[*kind], lab.text.weight(*kind), if weightless(kind) { " (below the line threshold: bookkeeping)" } else { "" })); }
    if silent.is_empty() { out.push_str("  none\n"); }
    let absent: Vec<&str> = (0..EVENT_KINDS).filter(|&kind| coverage.occurred[kind] == 0).map(|kind| EVENT_KEYS[kind]).collect();
    out.push_str(&format!("\nevent kinds that never occurred here\n  {}\n", if absent.is_empty() { "none".to_owned() } else { absent.join(", ") }));

    out.push_str("\nphrases never selected\n");
    let mut unused_variants = 0;
    let mut never = 0;
    for (phrase, counts) in coverage.selected.iter().enumerate() {
        if counts.iter().all(|count| *count == 0) { never += 1; out.push_str(&format!("  {} ({} variant{})\n", phrase_label(lab, phrase), counts.len(), if counts.len() == 1 { "" } else { "s" })); }
        else { unused_variants += counts.iter().filter(|count| **count == 0).count(); }
    }
    if never == 0 { out.push_str("  none\n"); }
    out.push_str(&format!("  ({never} of {} phrases; {unused_variants} further variants of phrases that were used)\n", coverage.selected.len()));

    out.push_str("\nstorylets (beats recognized, told in the full tier)\n");
    for (storylet, def) in lab.text.storylets.iter().enumerate() {
        out.push_str(&format!("  {:<28} {:>5} {:>5}{}\n", def.name, coverage.fired[storylet], coverage.told[storylet], if coverage.fired[storylet] == 0 { "   never fired" } else { "" }));
    }
    if lab.text.storylets.is_empty() { out.push_str("  none authored\n"); }
    out
}
