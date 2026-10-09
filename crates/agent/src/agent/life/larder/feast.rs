//! A feast day's cook-off, from the side of whoever is in a town where one is open: anyone holding
//! a cooked serving enters the best of it, and a cook holding none cooks for it. A dish that won a
//! cook-off before is the one presented and cooked again.

use std::cmp::Reverse;
use a2_base::ids::*;
use a2_content::runtime::SkillName;
use a2_content::{Content, Made};
use a2_protocol::{Act, MealMemory};
use super::super::{outweighs, Candidate};
use crate::agent::Deliberation;
use crate::view::AgentView;

/// Whether the person once won a cook-off with this dish.
fn won_with(view: &AgentView<'_>, dish: ItemKindId) -> bool {
    view.me.larder.remembered.iter().any(|meal| meal.dish == dish && matches!(meal.memory, MealMemory::CookOffWon { .. }))
}

/// What the open cook-off here would have the person do: enter a cooked serving they hold, the
/// dish that once won first, then the better; or, a cook holding none, cook for it out of what
/// is `spare`: the dish that once won first, then the finest they can follow, then the cheaper.
pub(super) fn candidates(view: &Deliberation, content: &Content, spare: u32, failed: bool) -> Vec<Candidate> {
    if !view.here.life.leisure.cook_off.as_ref().is_some_and(|open| !open.entered) { return Vec::new(); }
    let score = content.agent_scoring.enter_cook_off_priority;
    let held = view.me.larder.pantry.iter().filter(|held| content.cooked_dish(held.kind) && !super::knows_harm(view, content, held.kind)
        && content.recipes.iter().any(|recipe| recipe.makes == Made::Item(held.kind)))
        .max_by_key(|held| (won_with(view, held.kind), held.grade, Reverse(held.kind)));
    if let Some(held) = held {
        return vec![Candidate { score, acts: vec![Act::EnterCookOff { kind: held.kind, grade: held.grade }], action: None }];
    }
    let cook = content.runtime.skill(SkillName::Cooking).filter(|cooking| view.me.skills.iter().any(|skill| skill.skill == *cooking));
    if cook.is_none() || failed { return Vec::new(); }
    let finest = super::super::making::cookings(view, content, spare, &|recipe| super::super::making::makes_dish(content, recipe, false)).into_iter()
        .max_by_key(|cooking| {
            let recipe = match &cooking.action { a2_protocol::Action::Make { recipe, .. } => Some(&content.recipes[recipe.index()]), _ => None };
            (won_with(view, cooking.dish), recipe.map(|recipe| recipe.tier), recipe.map(|recipe| recipe.difficulty), Reverse(cooking.cost), Reverse(cooking.dish))
        });
    finest.filter(|cooking| outweighs(view, content, score, &cooking.action)).map(|cooking| Candidate { score, acts: cooking.acts, action: Some(cooking.action) }).into_iter().collect()
}
