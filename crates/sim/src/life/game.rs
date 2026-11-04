//! Game: the wild animals of the fields, the head each place holds and how it comes back,
//! and stalking, by which a person comes on game, takes it in a bout and dresses it where
//! it fell. Game is not fought: it flees, and the only contest is the stalker's own.
use std::sync::Arc;
use a2_base::ids::*;
use a2_base::{Permille, SimTime, Stock};
use a2_base::fixed::mul_div;
use a2_content::{DrawKind, ToolDef, ToolKind};
use a2_content::runtime::{SkillName, VerbName};
use a2_content::stats::Stat;
use a2_model::reckon::{game_about, game_in_season, stalk_find, wants_a_game_tool};
use a2_protocol::{Failure, GameHere};
use serde::{Deserialize, Serialize};
use crate::receipt::Receipt;
use crate::rng::RngTag;
use crate::state::Player;
use crate::tuning_trace::SkillLearningSource;
use crate::World;

/// What a place holds of one game now, and what has come of it: the head left; how many
/// days in a row the day has turned on it hunted out, and the longest such run; and the
/// kills taken of it and of those, the ones whose meat was spoiled. Only `head` is read
/// by a rule; the rest is kept for the telling and the measures.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct GameStock { pub head:u16, pub low_days:u16, pub longest_low:u16, pub taken:u32, pub spoiled:u32 }
/// Every game of the pack at its full stock, as the world begins.
pub(crate) fn game_stocks(content:&a2_content::Content)->Vec<GameStock> {content.game.iter().map(|game|GameStock {head:game.stock,..GameStock::default()}).collect()}

/// What a person's stalking comes to: hours spent at it, kills taken and of those the ones
/// spoiled, the hide and bone dressed from them, and what they sold of game meat, cured
/// game and hide, and the col it brought. Read by no rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Stalking { pub hours:u16, pub taken:u16, pub spoiled:u16, pub hides:u16, pub bones:u16, pub sold_meat:u16, pub sold_cured:u16, pub sold_hide:u16, pub earned:u32 }

impl World {
    /// The tools of game someone holds, carried loose or as things of their own.
    fn game_tools_held(&self,player:&Player)->impl Iterator<Item=&ToolDef> {
        self.content.tools.iter().filter(move |tool|tool.kind==ToolKind::Game&&(player.inventory.contains_key(&tool.item)||player.unique_items.iter().any(|item|self.items[item.index()].kind==tool.item)))
    }
    /// What the best tool of game someone holds adds to a stalking bout; nothing, bare-handed.
    pub(crate) fn game_tool_shift(&self,player:&Player)->u8 {self.game_tools_held(player).map(|tool|tool.grade_shift).max().unwrap_or(0)}
    /// Whether someone could take a game's meat: no tool is needed for it, or they hold one that takes it.
    fn tool_takes(&self,player:&Player,meat:ItemKindId)->bool {!wants_a_game_tool(&self.content,meat)||self.game_tools_held(player).any(|tool|tool.opens.contains(&meat))}
    /// Whether a piece of food is game: its meat, or a dish whose recipe is made of game.
    pub(crate) fn is_game_meat(&self,kind:ItemKindId)->bool {self.content.ingredients.iter().any(|def|def.item==kind&&matches!(def.from,a2_content::Origin::Game(_)))}
    pub(crate) fn is_cured_game(&self,kind:ItemKindId)->bool {
        self.content.dishes.iter().any(|dish|dish.item==kind&&dish.keeps)&&self.content.recipes.iter().any(|recipe|recipe.makes==a2_content::Made::Item(kind)&&recipe.ingredients.iter().any(|(need,_)|matches!(need,a2_content::IngredientNeed::AnyOf(a2_content::FoodGroup::Game))||matches!(need,a2_content::IngredientNeed::Item(item) if self.is_game_meat(*item))))
    }
    /// The game of the place a person stands in that is in season today, and the head of each.
    pub(crate) fn observe_game(&self,player:&Player)->Vec<GameHere> {
        let day=self.time.day();
        self.content.game_at(player.body.location).iter().map(|game|&self.content.game[game.index()]).filter(|game|game_in_season(&self.content,game,day)).map(|game|GameHere {game:game.id,head:self.game[game.id.index()].head}).collect()
    }
    /// The day turns on every game: one that stands hunted out counts the day, and then each
    /// in season comes back toward what its place holds. Out of season it neither comes back nor is taken.
    pub(crate) fn day_game(&mut self) {
        let content=Arc::clone(&self.content);
        let day=self.time.day();
        for (state,game) in self.game.iter_mut().zip(&content.game) {
            let low=i64::from(state.head)*1000<i64::from(game.stock)*i64::from(content.stalking.hunted_out);
            if low&&game_in_season(&self.content,game,day) {state.low_days=state.low_days.saturating_add(1);state.longest_low=state.longest_low.max(state.low_days);} else {state.low_days=0;}
            if game_in_season(&self.content,game,day) {state.head=state.head.saturating_add(game.regrow).min(game.stock);}
        }
    }
    /// Checks that `id` can stalk where they stand and says how many minutes it takes. Game
    /// lives in the fields: a town, a village or a labyrinth has none to go after.
    pub(crate) fn start_stalk(&self,id:PlayerId,hours:u8)->Result<u32,Failure> {
        let place=&self.content.locations[self.players[id.index()].body.location.index()];
        if place.safe||place.kind!=a2_content::LocationKind::Field||!self.content.game.iter().any(|game|game.location==place.id) {return Err(Failure::NotAllowedHere);}
        if hours==0||hours>6 {return Err(Failure::InvalidParams);}
        Ok(u32::from(hours)*60)
    }
    /// The stalking is done. Whatever the place met the company with has been fought; those
    /// still standing who were not driven off have each, hour by hour, come on what game
    /// they could, taken it in a bout and dressed it.
    pub(crate) fn complete_stalk(&mut self,id:PlayerId,minutes:u32,episode:EpisodeId,members:&[PlayerId])->u16 {
        let content=Arc::clone(&self.content);
        let location=self.players[id.index()].body.location;
        let started=self.players[id.index()].activity.as_ref().map_or(self.time,|activity|activity.started);
        let rate=u16::try_from(mul_div(i64::from(content.locations[location.index()].encounters_per_hour),i64::from(content.stalking.encounters),1000)).expect("a share of a rate fits");
        let encounter=self.encounters(id,location,minutes,rate,episode);
        let tiring=content.runtime.verb(VerbName::Stalk).map_or(0,|verb|content.verbs[verb.index()].fatigue_per_hour);
        let hours=u32::try_from(mul_div(i64::from(minutes),1,60)).expect("hours fit");
        let mut taken=0u16;
        for &member in members {
            if !self.players[member.index()].is_alive() {continue;}
            self.fatigue(member,minutes,tiring);
            let tally=&mut self.players[member.index()].larder.stalking;tally.hours=tally.hours.saturating_add(u16::try_from(hours).expect("a bout's hours fit"));
            if !encounter.retreated {for hour in 0..hours {taken=taken.saturating_add(self.stalk_hour(member,location,episode,SimTime(started.0+hour*60),hour));}}
            // What the hours taught is known when they are over, and counted once.
            self.grow_skill(member,SkillName::Stalking,u16::try_from(u32::from(content.stalking.skill_gain)*hours).expect("a bout's gain fits"),SkillLearningSource::Stalking,Some(minutes));
            self.observe_facts(member);
        }
        self.record(Receipt::Stalk {stalkers:members.iter().copied().collect(),taken:i32::from(taken)},location);
        encounter.wins
    }
    /// One hour of one person's stalking: whether they come on game, which, and how the
    /// taking of it goes. The draws are the person's, the episode's and the hour's alone.
    fn stalk_hour(&mut self,id:PlayerId,location:LocationId,episode:EpisodeId,at:SimTime,hour:u32)->u16 {
        let content=Arc::clone(&self.content);
        let mut rng=self.chance_stream(RngTag::Stalking,u64::from(id.0)<<32|u64::from(episode.0),u64::from(hour));
        let (day,hour_of_day,weather)=(at.day(),at.minute_of_day()/60,self.weather());
        let player=&self.players[id.index()];
        // What is about now that this person could take, weighted by how much of it is left.
        let about:Vec<(GameId,ItemKindId,u32)>=content.game.iter().filter(|game|game.location==location&&game_about(&content,game,day,hour_of_day,weather))
            .filter_map(|game|{let head=self.game[game.id.index()].head;(head>0&&self.tool_takes(player,game.meat)).then_some((game.id,game.meat,u32::from(head)))}).collect();
        if about.is_empty() {return 0;}
        let (held,stock):(u32,u32)=about.iter().fold((0,0),|(held,stock),(game,_,head)|(held+head,stock+u32::from(content.game[game.index()].stock)));
        let notice=self.stat(id,Stat::Notice,0);
        let find=mul_div(stalk_find(&content,self.reach(id,SkillName::Stalking),notice),i64::from(held),i64::from(stock.max(1)));
        if !rng.roll(self,DrawKind::StalkFind,id,Permille::new(i32::try_from(find).expect("a chance fits"))) {return 0;}
        let mut roll=rng.range(self,DrawKind::StalkKind,id,0,held);
        let (game,meat,_)=*about.iter().find(|(_,_,head)|if roll<*head {true} else {roll-=*head;false}).expect("a roll under the total falls on a game");
        let def=&content.game[game.index()];
        let grade=self.stalking_bout(id,game);
        let state=&mut self.game[game.index()];state.head-=1;state.taken=state.taken.checked_add(1).expect("kills fit");
        let tally=&mut self.players[id.index()].larder.stalking;tally.taken=tally.taken.saturating_add(1);
        // A kill botched in the taking or the dressing gives no meat that keeps; its hide and bone are still had.
        if grade<content.stalking.spoiled_below {
            self.game[game.index()].spoiled+=1;
            let tally=&mut self.players[id.index()].larder.stalking;tally.spoiled=tally.spoiled.saturating_add(1);
        } else if self.gain_graded(id,meat,grade,1,Some(crate::ledger::Source::Found)).is_err() {
            self.ledger.item_source(meat,crate::ledger::Source::Found,1);self.ledger.item_loss(meat,crate::ledger::Loss::Discarded,1);self.left_behind(id,location,meat);
        }
        let hide=self.gain_stock(id,Stock::Hide,def.hide,Some(crate::ledger::Source::Found));
        let bone=self.gain_stock(id,Stock::Bone,def.bone,Some(crate::ledger::Source::Found));
        let tally=&mut self.players[id.index()].larder.stalking;tally.hides=tally.hides.saturating_add(hide);tally.bones=tally.bones.saturating_add(bone);
        1
    }
    /// Counts game meat and cured game sold to a vendor by whoever sells it.
    pub(crate) fn note_game_sold(&mut self,id:PlayerId,kind:ItemKindId,qty:u16,price:u32) {
        let (meat,cured)=(self.is_game_meat(kind),self.is_cured_game(kind));
        if !meat&&!cured {return;}
        let tally=&mut self.players[id.index()].larder.stalking;
        if meat {tally.sold_meat=tally.sold_meat.saturating_add(qty);} else {tally.sold_cured=tally.sold_cured.saturating_add(qty);}
        tally.earned=tally.earned.saturating_add(price);
    }
    /// Counts hide sold by someone who has dressed game, as the hide of what they took.
    pub(crate) fn note_hide_sold(&mut self,id:PlayerId,stock:Stock,amount:u16,price:u32) {
        let tally=&mut self.players[id.index()].larder.stalking;
        if stock!=Stock::Hide||tally.hides==0 {return;}
        tally.sold_hide=tally.sold_hide.saturating_add(amount);tally.earned=tally.earned.saturating_add(price);
    }
    pub(crate) fn validate_game(&self)->Result<(),String> {
        if self.game.len()!=self.content.game.len() {return Err("game stock violated".into());}
        for (state,game) in self.game.iter().zip(&self.content.game) {
            if state.head>game.stock||state.longest_low<state.low_days||state.spoiled>state.taken {return Err(format!("game stock of {} violated",game.name));}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
