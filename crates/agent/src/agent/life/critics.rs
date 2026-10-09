//! What a critic does, and what a house's name is worth to a diner. The curious review what
//! they eat: in a town, with a meal at a counter still fresh enough to review and no review of
//! their own of that house on the town's notice board, they post one in passing. A diner weighs
//! a counter's serving a grade better for a keeper they hold praised more than panned, and a
//! grade worse the other way. All of it is read from the person's own view: their temperament,
//! their last counter meal, the board they see and the deeds they hold.

use a2_base::ids::{DeedKindId, PlayerId};
use a2_content::runtime::{FactName, TraitName};
use a2_content::{Content, LocationKind};
use a2_protocol::Act;
use super::Candidate;
use crate::agent::{belief, trait_value, Deliberation};
use crate::view::AgentView;

/// What a house's name is worth to the person, in grades: one better for a keeper they hold
/// praised more often than panned, one worse for one panned more often than praised, and
/// nothing for a serving that is no counter's or a keeper they have heard nothing of.
pub(in crate::agent) fn reviewed(view: &AgentView<'_>, content: &Content, keeper: Option<PlayerId>) -> i32 {
    let (Some(keeper), Some(praise), Some(pan)) = (keeper, content.patronage.praise_deed, content.patronage.pan_deed) else { return 0; };
    let held = |deed: DeedKindId| belief(view, content, FactName::Deed, keeper.0, u32::from(deed.0)).map_or(0, |held| held.value.max(0));
    (held(praise) - held(pan)).signum()
}

/// A review posted in passing by someone curious enough to rate what they eat, standing in a
/// town with no crime mark (the Registry serves no one marked), whose last counter meal is
/// still fresh enough to review and whose own review of that house is not already on the
/// town's board.
pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let rules = &content.patronage;
    if rules.review_days == 0 || trait_value(view, content, TraitName::Curiosity) < i32::from(rules.critic_curiosity) { return Vec::new(); }
    if view.me.mark != a2_protocol::Mark::Clear || content.locations[view.me.location.index()].kind != LocationKind::Town { return Vec::new(); }
    let Some(visit) = view.me.larder.last_counter else { return Vec::new(); };
    if view.time.day > visit.day + u32::from(rules.review_days) || visit.keeper == view.me.id { return Vec::new(); }
    if view.me.registry.as_ref().is_some_and(|board| board.reviews.iter().any(|posted| posted.keeper == visit.keeper && posted.critic == view.me.id)) { return Vec::new(); }
    vec![Candidate { score: content.agent_scoring.critic_review_priority, acts: vec![Act::Review { keeper: visit.keeper }], action: None }]
}
