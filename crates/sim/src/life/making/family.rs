//! Family recipes. A home recipe (a dish cooked to be eaten at once that is not plain fare) is
//! handed down between family by an ordinary lesson, to a pupil who need not practise its craft;
//! the pupil may cook it unslotted ever after, at a beginner's hand. Each hand-down is told with
//! how many people the recipe has passed through and is caused by the teacher's own hand-down of
//! it, so the chronicle keeps the line of it.

use a2_base::ids::*;
use a2_protocol::{HandedDown, Reason, ReasonRef};
use crate::receipt::Receipt;
use crate::World;

impl World {
    /// Whether two people are family: married to each other, or one courting the other.
    pub(crate) fn family(&self,id:PlayerId,other:PlayerId)->bool {
        let romance=&self.players[id.index()].romance;
        a2_model::reckon::family(romance.marriage.map(|bond|&self.marriages[bond.index()]),&romance.courtships,id,other)
    }
    /// Whether a lesson of this recipe from this teacher to this pupil is a hand-down: they are
    /// family and it is a home recipe, which family may learn without practising its craft.
    pub(crate) fn may_hand_down(&self,teacher:PlayerId,pupil:PlayerId,recipe:RecipeId)->bool {
        self.family(teacher,pupil)&&self.content.recipes.get(recipe.index()).is_some_and(|def|self.content.home_recipe(def))
    }
    /// Whether the teacher has a recipe to teach this pupil: they know it, or, handing a home recipe
    /// down to family, it is the trade of a craft they have slotted.
    pub(crate) fn can_teach(&self,teacher:PlayerId,pupil:PlayerId,recipe:RecipeId)->bool {
        self.knows_recipe(teacher,recipe)||self.may_hand_down(teacher,pupil,recipe)&&{
            let def=&self.content.recipes[recipe.index()];
            self.content.trade_recipe(def)&&self.players[teacher.index()].slots.contains(&Some(def.craft))
        }
    }
    /// Whether family handed the recipe down to the person, who may then cook it unslotted.
    pub(crate) fn handed_down(&self,id:PlayerId,recipe:RecipeId)->bool {self.players[id.index()].making.handed.iter().any(|handed|handed.recipe==recipe)}
    /// A lesson between family of a home recipe has settled: the pupil holds it handed down, and it
    /// is told as one more hand in its line, caused by the lesson and by the teacher's own hand-down.
    pub(crate) fn hand_down(&mut self,teacher:PlayerId,pupil:PlayerId,recipe:RecipeId,lesson:EventId) {
        if self.handed_down(pupil,recipe) {return;}
        let before=self.players[teacher.index()].making.handed.iter().find(|handed|handed.recipe==recipe).map(|handed|(handed.hands,handed.event));
        let hands=before.map_or(1,|(hands,_)|hands.saturating_add(1));
        let mut causes=vec![Reason {reference:ReasonRef::Event(lesson),weight:1000}];
        causes.extend(before.map(|(_,event)|Reason {reference:ReasonRef::Event(event),weight:1000}));
        let location=self.players[pupil.index()].body.location;
        let event=self.record_with_causes(Receipt::RecipeHandedDown {teacher,pupil,recipe,hands:i32::from(hands)},location,Some(Vec::new()),causes,None);
        self.players[pupil.index()].making.handed.push(HandedDown {recipe,from:teacher,event,hands,cooked:false});
    }
    /// The person has cooked a recipe: if family handed it down to them, they have now cooked it.
    pub(crate) fn cooked_handed_down(&mut self,id:PlayerId,recipe:RecipeId) {
        if let Some(handed)=self.players[id.index()].making.handed.iter_mut().find(|handed|handed.recipe==recipe) {handed.cooked=true;}
    }
}

#[cfg(test)]
mod tests;
