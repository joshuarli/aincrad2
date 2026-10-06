//! What making would have a person do now: the small things, done in passing or in
//! an hour that is not spoken for. What a maker does for a living is a career's work.

use a2_content::making::Output;
use a2_content::{Content, ItemKind};
use a2_content::runtime::SkillName;
use a2_protocol::{Act, Action};
use super::Candidate;
use crate::agent::craft::{can_follow, shortfall, station_here};
use crate::agent::Deliberation;

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = Vec::new();
    // A batch that is ready where the person stands is taken in passing.
    if let Some(ready) = view.me.making.batches.iter().find(|batch| batch.at == view.me.location && batch.ready <= crate::agent::now(view)) {
        offered.push(Candidate { score: i32::from(content.crafting.collect_urgency), acts: vec![Act::Collect { batch: ready.batch }], action: None });
    }
    // Someone who cooks and has nothing cooked makes a meal where there is a fire for it,
    // from what is already in the pantry.
    let cooks = content.runtime.skill(SkillName::Cooking).is_some_and(|skill| view.me.skills.iter().any(|slotted| slotted.skill == skill));
    if cooks && !view.me.making.recipes.is_empty() && !view.me.larder.pantry.is_empty() && !view.me.larder.pantry.iter().any(|held| content.items[held.kind.index()].kind == ItemKind::Food) {
        let cooking = content.runtime.skill(SkillName::Cooking);
        let meal = view.me.making.recipes.iter().map(|id| &content.recipes[id.index()])
            .filter(|recipe| Some(recipe.craft) == cooking && recipe.batch_days == 0 && matches!(content.output(recipe), Some(Output::Graded(kind)) if content.items[kind.index()].kind == ItemKind::Food))
            .find(|recipe| can_follow(view, content, recipe) && station_here(view, recipe.station).is_some_and(|fee| fee <= view.me.col) && shortfall(view, content, recipe).total() == 0);
        if let Some(recipe) = meal {
            offered.push(Candidate { score: i32::from(content.crafting.cook_urgency), acts: Vec::new(), action: Some(Action::Make { recipe: recipe.id, item: None, patient: None, commission: None }) });
        }
    }
    offered
}
