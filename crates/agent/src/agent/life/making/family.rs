//! Family recipes, from the side of whoever hands one down: a person who can cook a home recipe
//! offers it, for nothing, to family standing with them. Whether they take it is theirs to weigh.

use a2_base::ids::*;
use a2_content::runtime::SkillName;
use a2_content::{Content, Made, RecipeDef};
use a2_protocol::{Act, MessageContent, Proposal, Window};
use crate::agent::life::Candidate;
use crate::agent::{can_propose, now, Deliberation};
use crate::view::AgentView;

/// Whether `other` is family to the person: their spouse, or someone they are courting.
pub(in crate::agent) fn family(view: &AgentView<'_>, other: PlayerId) -> bool {
    a2_model::reckon::family(view.me.romance.marriage.as_ref(), &view.me.romance.courtships, view.me.id, other)
}

/// A home recipe the person can cook, offered free to family here who have not been offered it:
/// the dish of the person's own home first, then the others by recipe id. Nothing goes back to the
/// one who handed it down, and nobody whose own offer of a lesson is waiting is offered one.
pub(in crate::agent) fn hand_down(view: &Deliberation, content: &Content) -> Option<Candidate> {
    if !content.locations[view.me.location.index()].safe { return None; }
    let cooking = content.runtime.skill(SkillName::Cooking)?;
    let kin: Vec<PlayerId> = view.here.players.iter().map(|player| player.player).filter(|other| family(view, *other)).collect();
    if kin.is_empty() { return None; }
    let of_home = |recipe: &RecipeDef| matches!(recipe.makes, Made::Item(kind) if content.dish(kind).and_then(|dish| dish.home_food) == Some(view.me.sheet.comfort_food()));
    let mut recipes: Vec<&RecipeDef> = content.runtime.recipes_for_skill(cooking).iter().map(|id| &content.recipes[id.index()])
        .filter(|recipe| content.home_recipe(recipe) && a2_model::craft::can_follow(view, content, recipe)).collect();
    recipes.sort_by_key(|recipe| (!of_home(recipe), recipe.id));
    let offered = |pupil: PlayerId, recipe: RecipeId| view.commitments.iter().any(|commitment| commitment.recipient == pupil && matches!(commitment.proposal, Proposal::Lesson { recipe: known, .. } if known == recipe));
    let offering = |player: PlayerId| view.inbox.iter().any(|message| message.from == player && matches!(message.content, MessageContent::Proposal(Proposal::Lesson { .. })));
    for pupil in kin.into_iter().filter(|pupil| !offering(*pupil)) {
        let from_them = |recipe: RecipeId| view.me.making.handed_down.iter().any(|handed| handed.recipe == recipe && handed.from == pupil);
        let Some(recipe) = recipes.iter().find(|recipe| !offered(pupil, recipe.id) && !from_them(recipe.id)) else { continue; };
        let start = now(view);
        let proposal = Proposal::Lesson { recipe: recipe.id, fee: 0, at: view.me.location, window: Window { start, end: start.plus_minutes(u32::from(content.materials_rules.lesson_minutes)) } };
        if can_propose(view, content, pupil, &proposal) {
            return Some(Candidate { score: content.agent_scoring.teach_recipe_priority, acts: vec![Act::Propose { to: pupil, proposal, via: None }], action: None });
        }
    }
    None
}
