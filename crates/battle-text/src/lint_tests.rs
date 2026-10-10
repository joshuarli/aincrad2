use crate::dossier::{Dossier, PersonCard, Pronouns};
use crate::lint::{Findings, findings, skeleton};
use crate::mention::{Marked, Mention, marked};
use crate::narrate::{Narration, Sentence, Tier};
use crate::pack::{KeyId, NarrationPack};
use crate::reading::Source;
use a2_battle::ids::*;
use a2_battle::record::Log;
use a2_battle::setup::{Arena, Limits, Setup};
use a2_battle::BattlePack;

fn said(parts: Marked) -> Sentence {
    let (text, spans) = parts.into_parts();
    Sentence { text, spans, beat: 0, evidence: Vec::new(), phrase: 0, variant: 0, key: KeyId(0), storylet: None, verb: None, cites: None }
}

fn person(id: u16, name: &str) -> Marked { Marked::mention(name, Mention::Combatant(ActorId(id))) }

fn findings_for(sentences: Vec<Sentence>) -> Findings {
    let pack = BattlePack::default();
    let text = NarrationPack::default();
    let setup = Setup { seed: 1, limits: Limits { max_events: 10, max_ticks: 10 }, arena: Arena::default(), sides: Vec::new(), combatants: Vec::new(), script: Vec::new(), opening: None };
    let card = |actor: u16, name: &str, pronouns| PersonCard { actor: ActorId(actor), name: name.into(), pronouns, traits: Vec::new(), history: Vec::new() };
    let dossier = Dossier { people: vec![card(0, "Ren", Pronouns::They), card(1, "Mei", Pronouns::They), card(2, "", Pronouns::It), card(3, "Kaito", Pronouns::They)], ..Dossier::default() };
    let log = Log::default();
    let source = Source { pack: &pack, text: &text, setup: &setup, dossier: &dossier, log: &log, trace: None };
    findings(source, &Narration { tier: Tier::Full, sentences }, &Narration { tier: Tier::Headline, sentences: Vec::new() })
}

#[test]
fn a_pronoun_needs_exactly_one_thing_to_stand_for() {
    let own = said(marked!(person(0, "Ren"), " set their feet."));
    let nobody = said(marked!("It worked: the wolf was gone."));
    let two = said(marked!(person(0, "Ren"), " stepped in front of ", person(1, "Mei"), " and took what was meant for them."));
    let group = said(marked!(person(0, "Ren"), ", ", person(1, "Mei"), " and ", person(3, "Kaito"), " held; their feet stayed planted."));
    let found = findings_for(vec![own, nobody, two, group]);
    assert_eq!((found.unresolved.len(), found.ambiguous.len()), (1, 1), "{found:?}");
    assert!(found.unresolved[0].contains("It worked") && found.ambiguous[0].contains("meant for"));
}

#[test]
fn a_gauge_read_out_in_prose_is_found() {
    let gauge = said(marked!(person(0, "Ren"), "'s ", Marked::mention("nerve", Mention::Gauge(GaugeId(1))), " stood at 66, having been 67."));
    assert_eq!(findings_for(vec![gauge]).gauge_prose.len(), 1);
}

#[test]
fn articles_and_the_singular_reflexive_are_checked() {
    let found = findings_for(vec![said(marked!(person(0, "Ren"), " began a ambush and set themself.")), said(marked!("An usual hour, a hour, an hour, a unit, an apple."))]);
    let list: Vec<&str> = found.grammar.iter().map(String::as_str).collect();
    assert!(list.iter().any(|note| note.contains("`a ambush`")) && list.iter().any(|note| note.contains("themself")), "{list:?}");
    assert!(list.iter().any(|note| note.contains("`an usual`")) && list.iter().any(|note| note.contains("`a hour`")), "{list:?}");
    assert!(!list.iter().any(|note| note.contains("`an hour`") || note.contains("`a unit`") || note.contains("`an apple`")), "{list:?}");
}

#[test]
fn a_sentence_that_says_the_one_before_again_is_found_and_a_new_fact_is_not() {
    let first = said(marked!(person(0, "Ren"), " cut the wolf across the shoulder badly."));
    let again = said(marked!(person(0, "Ren"), " cut the wolf across the shoulder badly once more."));
    let next = said(marked!(person(1, "Mei"), " caught a staggering lunge and fell back."));
    assert_eq!(findings_for(vec![first.clone(), again]).restated.len(), 1);
    assert!(findings_for(vec![first, next]).restated.is_empty());
}

#[test]
fn skeletons_mask_names_and_figures() {
    let a = said(marked!("The ", person(0, "Ren"), " cut ", person(1, "Mei"), " for 12 damage."));
    let b = said(marked!(person(3, "Kaito"), " cut ", person(0, "Ren"), " for 7 damage."));
    assert_eq!(skeleton(&a), skeleton(&b));
}
