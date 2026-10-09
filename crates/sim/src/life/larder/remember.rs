//! Food that remembers. A meal is one to remember for what was true when it was cooked: someone
//! the cook loves stood at the table, or it was the first the cook made after a boss they fought
//! fell. The cook remembers it once they eat of it, a few such meals at most; every other meal
//! stays a count. A remembered dish is eaten again for what it remembers: in mourning for the one
//! it was cooked with, or in a raid again.

use a2_base::ids::*;
use a2_protocol::{MealMemory, Reason, ReasonRef, RememberedMeal};
use crate::receipt::Receipt;
use crate::World;

impl World {
    /// Someone the person loves who stands with them now: their spouse, a courtship partner or a
    /// friend, the warmest first and then the lowest id.
    fn loved_at_table(&self,id:PlayerId)->Option<PlayerId> {
        let player=&self.players[id.index()];
        let here=player.body.location;
        let spouse=self.spouse(id);
        player.relations.iter().filter(|tie|{
            let other=&self.players[tie.to.index()];
            other.is_alive()&&other.body.location==here&&(tie.friend||Some(tie.to)==spouse||player.romance.courtships.iter().any(|courtship|courtship.partner==tie.to))
        }).max_by_key(|tie|(tie.affinity.get(),std::cmp::Reverse(tie.to))).map(|tie|tie.to)
    }
    /// A dish cooked to be eaten at once has just been made into the cook's pantry: what makes the
    /// cooking one to remember is set on their sitting. Someone loved at the table comes before a
    /// boss's fall; either way this is the first meal the cook has made since the fall.
    pub(crate) fn tag_meal(&mut self,id:PlayerId) {
        let memory=self.loved_at_table(id).map(|loved|MealMemory::WithLoved {loved})
            .or_else(||self.players[id.index()].larder.after_boss.map(|boss|MealMemory::AfterBoss {boss}));
        self.players[id.index()].larder.after_boss=None;
        if let Some(sitting)=self.players[id.index()].larder.sitting.as_mut()&&memory.is_some() {sitting.memory=memory;}
    }
    /// The person took part in a boss's fall: the next meal they cook is the first after it.
    pub(crate) fn boss_fell_for(&mut self,id:PlayerId,boss:BossId) {self.players[id.index()].larder.after_boss=Some(boss);}
    /// The cook has eaten of a meal that was one to remember: it is remembered and told, unless the
    /// same dish is already remembered for the same thing. The newest pushes out the oldest.
    pub(crate) fn remember_meal(&mut self,id:PlayerId,dish:ItemKindId,memory:MealMemory) {
        if let Some(sitting)=self.players[id.index()].larder.sitting.as_mut() {sitting.memory=None;}
        if self.players[id.index()].larder.remembered.iter().flatten().any(|meal|meal.dish==dish&&meal.memory==memory) {return;}
        let location=self.players[id.index()].body.location;
        let event=match memory {
            MealMemory::WithLoved {loved}=>self.record(Receipt::MealShared {cook:id,loved,dish_kind:dish},location),
            MealMemory::AfterBoss {boss}=>self.record(Receipt::VictoryMeal {cook:id,dish_kind:dish,boss},location),
            MealMemory::CookOffWon {..}=>unreachable!("a cook-off's dish is remembered when it is judged"),
        };
        self.keep_memory(id,RememberedMeal {dish,memory,event,recalled:false});
    }
    /// A meal to remember goes first among those remembered, and the oldest of more than the bound goes.
    pub(crate) fn keep_memory(&mut self,id:PlayerId,meal:RememberedMeal) {
        let remembered=&mut self.players[id.index()].larder.remembered;
        if remembered.iter().flatten().any(|held|held.dish==meal.dish&&held.memory==meal.memory) {return;}
        remembered.rotate_right(1);
        remembered[0]=Some(meal);
    }
    /// A remembered dish eaten while what it remembers is live. One cooked with someone now mourned
    /// eases as the food of home does; one from after a boss's fall, eaten in a raid again, is the
    /// custom kept. The first time each memory is eaten so is told, caused by the memory.
    pub(crate) fn recall_meal(&mut self,id:PlayerId,dish:ItemKindId) {
        let player=&self.players[id.index()];
        let cook_off=self.cook_off_open(player.body.location)&&!self.entered_cook_off(id);
        let live=|meal:&RememberedMeal|meal.dish==dish&&a2_model::reckon::memory_live(&meal.memory,&player.nerve.course.losses,player.raid.is_some(),cook_off);
        let Some(at)=player.larder.remembered.iter().position(|meal|meal.as_ref().is_some_and(live)) else {return;};
        let meal=player.larder.remembered[at].clone().expect("a remembered meal was found");
        if matches!(meal.memory,MealMemory::WithLoved {..}) {self.ease_nerve_from(id,self.content.nerve.camp_eases,self.cause_named("meal"));}
        if meal.recalled {return;}
        self.players[id.index()].larder.remembered[at].as_mut().expect("a remembered meal was found").recalled=true;
        let location=self.players[id.index()].body.location;
        let loved=match meal.memory {MealMemory::WithLoved {loved}=>Some(loved),MealMemory::AfterBoss {..}|MealMemory::CookOffWon {..}=>None};
        self.record_with_causes(Receipt::MealRecalled {eater:id,loved,dish_kind:dish},location,Some(Vec::new()),vec![Reason {reference:ReasonRef::Event(meal.event),weight:1000}],None);
    }
}

#[cfg(test)]
mod tests;
