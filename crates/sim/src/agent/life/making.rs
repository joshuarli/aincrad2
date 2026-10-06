//! What making would have a person do now: the small things, done in passing or in
//! an hour that is not spoken for. What a maker does for a living is a career's work. Each half says what it would have done: what
//! the world is made of and what is known about making it, and the making itself.

use a2_content::making::Output;
use a2_content::{Content, ItemKind};
use a2_content::runtime::SkillName;
use a2_protocol::{Act, Action};
use super::Candidate;
use crate::agent::craft::{can_follow, shortfall, station_here};
use crate::agent::Deliberation;

mod materials;
pub(in crate::agent) use materials::{book_worth, could_hunt, lesson_value, loan_value};

pub(super) fn candidates(view: &Deliberation, content: &Content) -> Vec<Candidate> {
    let mut offered = materials::candidates(view, content);
    // A batch that is ready where the person stands is taken in passing.
    if let Some(ready) = view.me.making.batches.iter().find(|batch| batch.at == view.me.location && batch.ready <= crate::agent::now(view)) {
        offered.push(Candidate { score: i32::from(content.crafting.collect_urgency), acts: vec![Act::Collect { batch: ready.batch }], action: None });
    }
    // Someone who cooks and has nothing cooked makes a meal where there is a fire for it,
    // from what they already hold.
    let cooking = content.runtime.skill(SkillName::Cooking);
    let cooks = cooking.is_some_and(|skill| view.me.skills.iter().any(|slotted| slotted.skill == skill));
    if cooks && !view.me.larder.pantry.iter().any(|held| content.items[held.kind.index()].kind == ItemKind::Food) {
        let meal = content.recipes.iter()
            .filter(|recipe| Some(recipe.craft) == cooking && recipe.batch_days == 0 && matches!(content.output(recipe), Some(Output::Graded(kind)) if content.items[kind.index()].kind == ItemKind::Food))
            .find(|recipe| {
                use crate::instrumentation::{Stage,Reason as R};
                if !view.gate(Stage::MakingRecipe,None,can_follow(view,content,recipe),R::UnknownRecipe) {return false;}
                let station=station_here(view,recipe.station);
                let refusal=match station {None=>Some(R::StationUnavailable),Some(fee) if fee>view.me.col=>Some(R::InsufficientCol),Some(_)=>None};
                view.note(Stage::MakingStationCandidate,None,refusal.map_or(Ok(()),Err));if refusal.is_some() {return false;}
                let short=shortfall(view,content,recipe);view.gate(Stage::MakingMaterials,None,short.total()==0,if short.fuel.iter().any(|amount|*amount>0) {R::MissingFuel}else{R::MissingKeys})
            });
        if let Some(recipe) = meal {
            offered.push(Candidate { score: i32::from(content.crafting.cook_urgency), acts: Vec::new(), action: Some(Action::Make { recipe: recipe.id, item: None, patient: None, commission: None }) });
        }
    }
    offered
}
