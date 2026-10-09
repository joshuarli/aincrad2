//! What a bar would have a person do now beyond pouring: its keeper posts the news they
//! hold for sale over the counter and makes songs of the deeds they hear of, and someone
//! standing at a bar being kept buys a rumour that bears on what they hold or mean to do. All
//! of it is read from the person's own view: what they know, what they hold and mean to do,
//! and the rumours posted and songs sung where they stand.

use a2_base::fixed::mul_pm;
use a2_base::Permille;
use a2_content::runtime::FactName;
use a2_content::Content;
use a2_protocol::{Act, CounterKind, CounterStatus, FactRef, RumourLine};
use super::Candidate;
use crate::agent::Deliberation;
use crate::view::AgentView;

/// What a fact is worth to the person who would sell it over a counter: its kind's price at
/// the confidence they hold it with.
fn asked(view: &AgentView<'_>, content: &Content, fact: &FactRef) -> Option<u32> {
    let held = view.knowledge_of(content, fact)?;
    u32::try_from(mul_pm(i32::from(content.facts[fact.kind.index()].price), held.confidence)).ok().filter(|price| *price > 0)
}
/// The rumours a bartender would post: the dearest of what they hold surely enough to sell, at
/// what each is worth at the confidence they hold it with, at most the bar's lines, as a bar
/// keeps them, ascending by fact.
fn rumours(view: &AgentView<'_>, content: &Content) -> Vec<RumourLine> {
    let mut offered: Vec<RumourLine> = crate::agent::social::guide_facts(view, content).into_iter().filter_map(|fact| asked(view, content, &fact).map(|price| RumourLine { fact, price })).collect();
    offered.sort_by_key(|line| (std::cmp::Reverse(line.price), line.fact.kind, line.fact.a, line.fact.b));
    offered.truncate(usize::from(content.bar.rumour_lines));
    offered.sort_by_key(|line| (line.fact.kind, line.fact.a, line.fact.b));
    offered
}
/// The keeper of a bar where they stand posts what they would sell when it is not what is
/// posted already. It takes no time and costs nothing.
fn post(view: &AgentView<'_>, content: &Content, counter: &CounterStatus) -> Option<Candidate> {
    if counter.kind != CounterKind::Bar || counter.at != view.me.location || content.bar.rumour_lines == 0 { return None; }
    let rumours = rumours(view, content);
    (rumours != counter.rumours).then(|| Candidate { score: 0, acts: vec![Act::PostRumours { rumours }], action: None })
}

/// Whether a fact bears on the person: it says whether something in their pantry harms whoever
/// eats it, it is a belief their plan rests on, or it says where the material their next
/// tempering lacks is to be had.
fn bears_on(view: &AgentView<'_>, content: &Content, fact: &FactRef) -> bool {
    match content.runtime.fact_name(fact.kind) {
        Some(FactName::IngredientHarm) => view.me.larder.pantry.iter().any(|held| u32::from(held.kind.0) == fact.a),
        Some(FactName::ZoneMaterial) if crate::agent::routes::missing_upgrade_material(view, content).is_some_and(|kind| u32::from(kind.0) == fact.b) => true,
        _ => view.mind.intention.as_ref().is_some_and(|intention| intention.assumptions.iter().any(|assumption| assumption.fact == *fact)),
    }
}
/// What a fact is worth to the person who would hear it: its kind's price, for as little as
/// they hold it already. What they hold too faintly for a plan to rest on is not held.
fn worth(view: &AgentView<'_>, content: &Content, fact: &FactRef) -> u32 {
    let held = view.knowledge_of(content, fact).map(|belief| belief.confidence).filter(|held| held.get() >= content.tuning.assumption_confidence).unwrap_or(Permille::ZERO);
    u32::try_from(mul_pm(i32::from(content.facts[fact.kind.index()].price), Permille::new(1000 - i32::from(held.get())))).unwrap_or(0)
}
/// A rumour posted at a bar being kept here that bears on the person and is worth to them what
/// it is asked, the dearest first: bought in passing, one a turn, out of what is spare. Its
/// score is what it is worth to them, so a meal comes first.
fn buy(view: &AgentView<'_>, content: &Content) -> Option<Candidate> {
    let spare = super::means(view, content).spare();
    view.here.life.counters.iter().filter(|quote| quote.kind == CounterKind::Bar && quote.places > 0 && quote.keeper != view.me.id)
        .flat_map(|quote| quote.rumours.iter().map(move |line| (quote.keeper, line)))
        .filter(|(_, line)| line.price <= spare && bears_on(view, content, &line.fact))
        .map(|(keeper, line)| (worth(view, content, &line.fact), keeper, line))
        .filter(|(worth, _, line)| *worth > 0 && *worth >= line.price)
        .max_by_key(|(worth, keeper, line)| (*worth, std::cmp::Reverse(line.price), std::cmp::Reverse(*keeper), std::cmp::Reverse((line.fact.kind, line.fact.a, line.fact.b))))
        .map(|(worth, keeper, line)| Candidate { score: i32::try_from(worth).unwrap_or(i32::MAX), acts: vec![Act::BuyRumour { keeper, fact: line.fact.clone() }], action: None })
}

/// The keeper of a bar in a town whose tavern sings makes a song, in passing, of the loudest
/// admired deed they hold surely of someone else that weighs enough to be sung and is not sung
/// here yet, when no song of theirs here is younger than the pack's `song-days`.
fn song(view: &AgentView<'_>, content: &Content, counter: &CounterStatus) -> Option<Candidate> {
    let rules = &content.bar;
    let here = view.me.location;
    if counter.kind != CounterKind::Bar || counter.at != here || rules.songs_per_town == 0 || content.locations[here.index()].tavern_sessions.is_empty() { return None; }
    let today = crate::agent::now(view).day();
    if view.here.life.songs.iter().any(|sung| sung.maker == view.me.id && sung.made + u32::from(rules.song_days) > today) { return None; }
    let deed_kind = content.runtime.fact(FactName::Deed)?;
    let (subject, deed) = view.beliefs.iter().filter(|held| held.fact.kind == deed_kind && held.value > 0 && held.confidence.get() >= content.tuning.assumption_confidence && held.fact.a != view.me.id.0)
        .filter_map(|held| {
            let deed = content.deeds.get(usize::try_from(held.fact.b).ok()?)?;
            let subject = a2_base::ids::PlayerId(held.fact.a);
            let sung = view.here.life.songs.iter().any(|song| song.subject == subject && song.deed == deed.id);
            (deed.weight >= rules.song_weight && deed.regard > 0 && !sung).then(|| (i64::from(deed.weight) * i64::from(held.value) * i64::from(held.confidence.get()), subject, deed.id))
        })
        .max_by_key(|(loud, subject, deed)| (*loud, std::cmp::Reverse((*subject, *deed))))
        .map(|(_, subject, deed)| (subject, deed))?;
    Some(Candidate { score: 0, acts: vec![Act::MakeSong { subject, deed }], action: None })
}

/// What a bar offers a decision beyond pouring.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = Vec::new();
    if let Some(counter) = view.me.counter.as_deref() {
        offered.extend(post(view, content, counter));
        offered.extend(song(view, content, counter));
    }
    offered.extend(buy(view, content));
    offered
}

#[cfg(test)]
mod tests;
