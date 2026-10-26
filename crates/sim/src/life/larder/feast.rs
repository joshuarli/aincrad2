//! Feast-day cook-offs, and the feast cooked by many hands. On a feast day that holds one, each
//! town's cook-off takes entries until it is judged: an entrant presents a cooked serving they
//! hold and their recipe is put to the cooking bout, whose grade is their entry's. At the judging
//! the best entry wins (with two or more), the winner remembers the dish, and the entrants' spare
//! servings are dealt out at the table to those of the town who have none. No col changes hands.

use a2_base::ids::*;
use a2_base::FixedVec;
use a2_protocol::{CookOffStatus, Failure, MealMemory, RememberedMeal};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::state::EventKind;
use crate::World;

/// One entry of a cook-off: who presented what, by which recipe, at what grade, and what the
/// cooking bout made of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Entry { pub cook:PlayerId, pub dish:ItemKindId, pub recipe:RecipeId, pub grade:u8, pub judged:u8 }
/// A town's cook-off on one feast day, its entries in the order they came.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct CookOff { pub at:LocationId, pub day:u32, pub entries:Vec<Entry> }

impl World {
    /// The minute today's cook-off is judged, if today is a feast day that holds one. The judging
    /// minute is a minute of the day, and the clock counts from the evening of day 0, so a
    /// judging that would fall before the clock began holds no cook-off.
    fn cook_off_judged_at(&self)->Option<a2_base::SimTime> {
        let day=self.time.day();
        let judged=self.content.feast_on(day)?.cook_off?;
        let minute=day.checked_mul(a2_base::time::MINUTES_PER_DAY).and_then(|start|start.checked_add(u32::from(judged))).expect("a judging minute fits the clock");
        minute.checked_sub(a2_base::time::T0_MINUTE_OF_DAY).map(a2_base::SimTime)
    }
    /// Whether a cook-off is open where someone stands: a town, on a feast day that holds one,
    /// before it is judged.
    pub(crate) fn cook_off_open(&self,at:LocationId)->bool {
        self.content.town(at).is_some()&&self.cook_off_judged_at().is_some_and(|judged|self.time<judged)
    }
    /// Whether the person has entered a cook-off today.
    pub(crate) fn entered_cook_off(&self,id:PlayerId)->bool {
        let today=self.time.day();
        self.cook_offs.iter().any(|cook_off|cook_off.day==today&&cook_off.entries.iter().any(|entry|entry.cook==id))
    }
    pub(crate) fn observe_cook_off(&self,id:PlayerId)->Option<CookOffStatus> {
        let at=self.players[id.index()].body.location;
        if !self.cook_off_open(at) {return None;}
        let today=self.time.day();
        let entrants=self.cook_offs.iter().find(|cook_off|cook_off.at==at&&cook_off.day==today).map_or(0,|cook_off|cook_off.entries.len());
        Some(CookOffStatus {judged_at:self.cook_off_judged_at().expect("an open cook-off is judged today"),entrants:u16::try_from(entrants).expect("entrants fit"),entered:self.entered_cook_off(id)})
    }
    /// A feast day that holds a cook-off begins: its judging is set for its minute.
    pub(crate) fn day_feasts(&mut self) {
        self.cook_offs.clear();
        if let Some(judged)=self.cook_off_judged_at().filter(|judged|*judged>self.time) {self.schedule(judged,EventKind::CookOffJudged {day:self.time.day()});}
    }
    /// Presents a cooked serving the person holds at the cook-off where they stand. The dish's
    /// recipe is put to the cooking bout, with the cook's own skill and nerve; the serving stays
    /// theirs. Refused off a feast day, out of a town, after the judging, a second time today,
    /// for a serving not held or not cooked, for a dish no recipe makes, and for one the person
    /// knows harms.
    pub(crate) fn enter_cook_off(&mut self,id:PlayerId,kind:ItemKindId,grade:u8)->Result<(),Failure> {
        let at=self.players[id.index()].body.location;
        if !self.cook_off_open(at)||self.entered_cook_off(id) {return Err(Failure::NotAllowedHere);}
        if !self.content.cooked_dish(kind) {return Err(Failure::InvalidParams);}
        if !self.players[id.index()].larder.pantry.iter().any(|held|held.kind==kind&&held.grade==grade) {return Err(Failure::MissingItems);}
        self.refuse_harmful_food(id,kind)?;
        let recipe=self.content.recipes.iter().find(|recipe|recipe.makes==a2_content::Made::Item(kind)).map(|recipe|recipe.id).ok_or(Failure::InvalidParams)?;
        // The judges' tasting is the cooking bout: the entrant's hand on the recipe, under the eye of the town.
        let judged=match self.links.cooking_bouts.get(recipe.index()).copied().flatten() {
            Some(profile)=>{let record=self.work_record(id,crate::bridge::work::Subject::Recipe(recipe),profile);let judged=record.grade;self.keep_work_record(record);judged}
            None=>grade,
        };
        let today=self.time.day();
        let entry=Entry {cook:id,dish:kind,recipe,grade,judged};
        match self.cook_offs.binary_search_by_key(&at,|cook_off|cook_off.at) {
            Ok(found)=>self.cook_offs[found].entries.push(entry),
            Err(slot)=>self.cook_offs.insert(slot,CookOff {at,day:today,entries:vec![entry]}),
        }
        // A dish that won a cook-off before, presented again, is recalled for it: told the first time.
        if let Some(at)=self.players[id.index()].larder.remembered.iter().position(|meal|meal.as_ref().is_some_and(|meal|meal.dish==kind&&matches!(meal.memory,MealMemory::CookOffWon {..})&&!meal.recalled)) {
            let meal=self.players[id.index()].larder.remembered[at].as_mut().expect("a remembered meal was found");
            meal.recalled=true;
            let won=meal.event;
            let location=self.players[id.index()].body.location;
            self.record_with_causes(Receipt::MealRecalled {eater:id,loved:None,dish_kind:kind},location,Some(Vec::new()),vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(won),weight:1000}],None);
        }
        Ok(())
    }
    /// The cook-offs of the day are judged, in town order. The entries rank by the bout's grade,
    /// then the presented grade, then the harder recipe, then the earlier entry; with two or
    /// more the first wins and remembers the dish. Then the feast is shared.
    pub(crate) fn judge_cook_offs(&mut self,day:u32) {
        if self.time.day()!=day {return;}
        for cook_off in std::mem::take(&mut self.cook_offs) {
            if cook_off.day!=day {continue;}
            let mut ranked:Vec<(usize,Entry)>=cook_off.entries.iter().copied().enumerate().collect();
            ranked.sort_by_key(|(order,entry)|(std::cmp::Reverse(entry.judged),std::cmp::Reverse(entry.grade),std::cmp::Reverse(self.content.recipes[entry.recipe.index()].difficulty),*order));
            if ranked.len()>=2 {
                let winner=ranked[0].1;
                let mut rivals=FixedVec::<PlayerId,4>::new();
                for (_,rival) in ranked.iter().skip(1).take(4) {rivals.push(rival.cook);}
                let event=self.record(Receipt::CookOffWon {winner:winner.cook,rivals,dish_kind:winner.dish,entrants:i32::try_from(ranked.len()).expect("entrants fit")},cook_off.at);
                if let Some(feast)=self.content.feast_on(day).map(|feast|feast.id) {self.keep_memory(winner.cook,RememberedMeal {dish:winner.dish,memory:MealMemory::CookOffWon {feast},event,recalled:false});}
            }
            self.share_feast(&cook_off);
        }
    }
    /// The feast cooked by many hands: each entrant still in the town keeps one cooked serving and
    /// deals the rest, one at a time in entry order, to the living there who hold none, ascending.
    /// Nothing a cook knows harms is dealt.
    fn share_feast(&mut self,cook_off:&CookOff) {
        let at=cook_off.at;
        let mut diners:Vec<PlayerId>=self.players_at(at).iter().map(|present|&self.players[present.index()]).filter(|person|person.is_alive()&&person.body.location==at&&self.cooked_held(person.id)==0).map(|person|person.id).collect();
        diners.retain(|id|!cook_off.entries.iter().any(|entry|entry.cook==*id));
        let mut cooks:Vec<PlayerId>=Vec::new();
        let mut dealt=0usize;
        let mut next=diners.into_iter();
        'deal: loop {
            let mut any=false;
            for entry in &cook_off.entries {
                let cook=entry.cook;
                if !self.players[cook.index()].is_alive()||self.players[cook.index()].body.location!=at||self.cooked_held(cook)<=1 {continue;}
                let Some((kind,grade))=self.players[cook.index()].larder.pantry.iter().find(|held|self.content.cooked_dish(held.kind)&&self.refuse_harmful_food(cook,held.kind).is_ok()).map(|held|(held.kind,held.grade)) else {continue;};
                let Some(diner)=next.next() else {break 'deal;};
                self.take_graded(cook,kind,grade,1,None).expect("the serving is held");
                self.add_graded(diner,kind,grade,1,None).expect("a diner at the table has room for a serving");
                if !cooks.contains(&cook) {cooks.push(cook);}
                dealt+=1;any=true;
            }
            if !any {break;}
        }
        if dealt==0 {return;}
        let Some(feast)=self.content.feast_on(cook_off.day).map(|feast|feast.id) else {return;};
        let mut rest=FixedVec::<PlayerId,7>::new();
        for cook in cooks.iter().skip(1).take(7) {rest.push(*cook);}
        self.record(Receipt::FeastShared {cook:cooks[0],cooks:rest,feast,servings:i32::try_from(dealt).expect("servings fit")},at);
    }
    pub(crate) fn validate_cook_offs(&self)->Result<(),String> {
        if self.cook_offs.windows(2).any(|pair|pair[0].at>=pair[1].at) {return Err("cook-offs out of town order".into());}
        for cook_off in &self.cook_offs {
            // The turn of the day is the one minute a cook-off of yesterday may still stand, until the day begins.
            let today=cook_off.day==self.time.day()||cook_off.day+1==self.time.day()&&self.time.minute_of_day()==0;
            if !today||self.content.town(cook_off.at).is_none()||cook_off.entries.is_empty() {return Err("a cook-off outlives its feast or stands outside a town".into());}
            if cook_off.entries.iter().enumerate().any(|(at,entry)|entry.cook.index()>=self.players.len()||!(1..=5).contains(&entry.grade)||!(1..=5).contains(&entry.judged)||cook_off.entries[..at].iter().any(|earlier|earlier.cook==entry.cook)) {return Err("cook-off entries violated".into());}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
