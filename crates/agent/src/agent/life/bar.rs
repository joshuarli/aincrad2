//! What a bar would have a person do now beyond pouring: its keeper posts the news they
//! hold for sale over the counter, and someone standing at a bar being kept buys a rumour
//! that bears on what they hold or mean to do. All of it is read from the person's own view:
//! what they know, what they hold and mean to do, and the rumours posted where they stand.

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

/// What a bar offers a decision beyond pouring.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = Vec::new();
    if let Some(counter) = view.me.counter.as_deref() && let Some(posting) = post(view, content, counter) { offered.push(posting); }
    offered.extend(buy(view, content));
    offered
}

#[cfg(test)]
mod tests;
