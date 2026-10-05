//! Narration commands: prose at a tier and viewpoint, the explain views, and the
//! standalone HTML page.

use a2_battle::scenario::{Instance, Scenario};
use a2_battle::{EventId, Outcome, Recorder};
use a2_battle_text::explain;
use a2_battle_text::narrate::{Narration, Tier, narrate};
use a2_battle_text::reading::{Reading, Source, Viewpoint};
use a2_battle_text::{Dossier, sheet};
use miette::{Result, miette};

use crate::lab::Lab;

/// One fought and recorded fight with everything needed to tell it.
pub struct Told {
    pub instance: Instance,
    pub outcome: Outcome,
    pub dossier: Dossier,
}

impl Told {
    pub fn new(lab: &Lab, scenario: &Scenario, seed: u64, cell: usize) -> Result<Told> {
        let cells = scenario.cells();
        let cell = cells.get(cell).ok_or_else(|| miette!("{} has {} cells", scenario.name, cells.len()))?;
        let (instance, outcome) = lab.fight(scenario, seed, cell, Recorder::Full);
        let dossier = lab.dossier(&instance);
        Ok(Told { instance, outcome, dossier })
    }

    pub fn source<'a>(&'a self, lab: &'a Lab) -> Source<'a> {
        Source { pack: &lab.pack, text: &lab.text, setup: &self.instance.setup, dossier: &self.dossier, log: &self.outcome.log, trace: self.outcome.trace.as_ref() }
    }

    /// `omniscient`, or the scenario name of a combatant to tell it from inside.
    pub fn viewpoint(&self, name: &str) -> Result<Viewpoint> {
        if name == "omniscient" { return Ok(Viewpoint::Omniscient); }
        self.instance.actors.iter().find(|(known, _)| known == name).map(|(_, id)| Viewpoint::Participant(*id))
            .ok_or_else(|| miette!("unknown viewpoint {name}; use omniscient or one of: {}", self.instance.actors.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ")))
    }
}

pub fn tier(name: &str) -> Result<Tier> {
    match name { "headline" => Ok(Tier::Headline), "summary" => Ok(Tier::Summary), "full" => Ok(Tier::Full), other => Err(miette!("unknown tier {other}; use headline, summary or full")) }
}

/// The narration as text; with `explain`, each sentence is followed by what produced it.
pub fn prose(lab: &Lab, told: &Told, tier: Tier, viewpoint: Viewpoint, explain: bool) -> String {
    let reading = Reading::new(told.source(lab));
    let narration = narrate(&reading, tier, viewpoint);
    if !explain { return narration.sentences.iter().map(|sentence| sentence.text.as_str()).collect::<Vec<_>>().join("\n") + "\n"; }
    explained(lab, &narration)
}

/// For every sentence: the template or storylet behind it and its evidence events.
pub fn explained(lab: &Lab, narration: &Narration) -> String {
    let mut out = String::new();
    for sentence in &narration.sentences {
        let phrase = &lab.text.phrases[sentence.phrase as usize];
        let evidence: Vec<String> = sentence.evidence.iter().map(|id| format!("#{}", id.0)).collect();
        out.push_str(&format!("{}\n    from phrase \"{}\" variant {} ({} condition{}), beat {}; evidence {}\n", sentence.text, lab.text.keys[usize::from(sentence.key.0)], sentence.variant, phrase.when.len(), if phrase.when.len() == 1 { "" } else { "s" }, sentence.beat, evidence.join(" ")));
    }
    out
}

pub fn explain_event(lab: &Lab, told: &Told, event: u32) -> Result<String> {
    let lines = explain::explain(told.source(lab), EventId(event));
    if lines.is_empty() { return Err(miette!("no event #{event} in this fight; it has {} events", told.outcome.log.events.len())); }
    Ok(explain::text(&lines))
}

const STYLE: &str = include_str!("../../worldlab/src/report/style.css");

/// The tier switch: nothing but toggling which panel is hidden.
const SCRIPT: &str = "for (const sheet of document.querySelectorAll('[data-battle-sheet]')) for (const button of sheet.querySelectorAll('[data-tier]')) button.addEventListener('click', () => { for (const other of sheet.querySelectorAll('[data-tier]')) other.setAttribute('aria-selected', String(other === button)); for (const panel of sheet.querySelectorAll('[data-tier-panel]')) panel.hidden = panel.dataset.tierPanel !== button.dataset.tier; });";

/// Wraps sheet fragments in a standalone page that shares the report's stylesheet.
pub fn page(title: &str, sheets: &[(String, String)]) -> String {
    let mut body = String::new();
    for (heading, fragment) in sheets {
        body.push_str(&format!("<section class=\"fight\"><h2>{}</h2>{fragment}</section>", sheet::escape(heading)));
    }
    format!("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title><style>{STYLE}\nbody {{ max-width: var(--column); margin: var(--space-6) auto; padding: 0 var(--space-4); }}\n.fight {{ margin-block: var(--space-7); }}\n.fight > h2 {{ font: 600 var(--text-xs) / 1.2 var(--font-sans); letter-spacing: .1em; text-transform: uppercase; color: var(--text-muted); margin-bottom: var(--space-3); }}</style></head><body><main>{body}</main><script>{SCRIPT}</script></body></html>", sheet::escape(title))
}

pub fn html(lab: &Lab, told: &Told, viewpoint: Viewpoint, title: &str) -> String {
    let reading = Reading::new(told.source(lab));
    page(title, &[(title.to_owned(), sheet::sheet(&reading, viewpoint))])
}
