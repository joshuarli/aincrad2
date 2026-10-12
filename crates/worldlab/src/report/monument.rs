//! The Monument: one page section listing every death of a stretch in the order they came. A row is the death's headline, the one the
//! chapter and the sheet open with, and how many mourned, counted as they are on every surface and every tab.
use minijinja::context;
use a2_analysis::why;
use a2_base::SimTime;
use a2_sim::state::Life;
use super::assets::html;
use super::sheets::{Ctx,Ref};
use super::Scope;

pub(super) const TITLE:&str="The Monument";
/// A place that has killed this many in a stretch is told of before the rows.
const TOLL_FROM:usize=3;

impl Ctx<'_> {
    /// Who died in the stretch, in the order they died.
    pub(super) fn deaths_in(&self,scope:Scope)->Vec<(SimTime,a2_base::ids::PlayerId)> {
        let mut dead:Vec<_>=self.saved.world.players.iter().filter_map(|player|match player.life {Life::Dead {at,..} if scope.tells(at)=>Some((at,player.id)),_=>None}).collect();
        dead.sort();dead
    }
    pub(super) fn monument_section(&self,anchor:&str,scope:Scope)->String {
        if self.deaths_in(scope).is_empty() {return String::new();}
        let told=self.run();
        let rows:Vec<_>=self.deaths_in(scope).into_iter().map(|(at,id)| {
            let card=&told.cards[&id];
            let who=self.mention(Ref::Death(id));
            let line=match &card.mourned {Some(mourned)=>format!("{} {mourned}",card.headline),None=>card.headline.clone()};
            context! {when=>format!("Day {}",at.day()),told=>html(format!("{} {who}",super::rich(self,&line)))}
        }).collect();
        // A place that took several is said once, before the rows.
        let mut by_place=std::collections::BTreeMap::<a2_base::ids::LocationId,Vec<u32>>::new();
        for (at,id) in self.deaths_in(scope) {
            let story=why::death_story(&self.saved.world,&self.saved.content,&self.decisions,id).expect("a death is of someone who died");
            by_place.entry(story.place).or_default().push(at.day());
        }
        let mut places:Vec<_>=by_place.into_iter().filter(|(_,days)|days.len()>=TOLL_FROM).collect();
        places.sort_by_key(|(place,days)|(std::cmp::Reverse(days.len()),*place));
        let tolls:Vec<_>=places.into_iter().map(|(place,days)|html(self.say_html("monument-toll",&[("{place}",self.mention(Ref::Location(place))),("{count}",a2_base::prose::number_word(days.len())),("{first}",days[0].to_string()),("{last}",days[days.len()-1].to_string())]))).collect();
        self.assets.render("monument.html",context! {anchor,title=>TITLE,note=>self.say_plain("monument-note",&[]),tolls,rows})
    }
}

pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {!ctx.deaths_in(scope).is_empty()}
