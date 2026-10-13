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
    /// Every death of the stretch: a strip of the days they fell on, then a row each in the order they fell with how many mourned.
    pub(super) fn monument_section(&self,anchor:&str,scope:Scope)->String {
        let dead=self.deaths_in(scope);
        if dead.is_empty() {return String::new();}
        let told=self.run();
        let axis=super::read::Axis::of(self,scope.since());
        let people=self.saved.world.players.len().max(1);
        let rows:Vec<_>=dead.iter().map(|(at,id)| {
            let card=&told.cards[id];
            // The row is dated by its first column, so the headline's own day is not said again.
            let headline=super::front::without_when(&card.headline);
            context! {
                day=>html(self.mention_as(Ref::Death(*id),&format!("Day {}",at.day()))),
                told=>html(super::rich(self,&headline)),
                mourners=>card.mourners,share=>(card.mourners*100/people).min(100),
            }
        }).collect();
        let marks:Vec<_>=dead.iter().map(|(at,_)|axis.at(*at)).collect();
        let mut days:Vec<u32>=dead.iter().map(|(at,_)|at.day()).collect();
        days.dedup();
        let said_days=match days.as_slice() {[one]=>one.to_string(),[rest@..,last]=>format!("{} and {last}",rest.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")),[]=>String::new()};
        let lede=match dead.len() {
            1=>format!("1 person died in these {} days. It opens how it came about, and what followed.",axis.span()),
            count=>format!("{count} people died in these {} days, in the order they fell. Each opens how it came about, and what followed.",axis.span()),
        };
        // A place that took several is said once, before the rows.
        let mut by_place=std::collections::BTreeMap::<a2_base::ids::LocationId,Vec<u32>>::new();
        for (at,id) in &dead {
            let story=why::death_story(&self.saved.world,&self.saved.content,&self.decisions,*id).expect("a death is of someone who died");
            by_place.entry(story.place).or_default().push(at.day());
        }
        let mut places:Vec<_>=by_place.into_iter().filter(|(_,days)|days.len()>=TOLL_FROM).collect();
        places.sort_by_key(|(place,days)|(std::cmp::Reverse(days.len()),*place));
        let tolls:Vec<_>=places.into_iter().map(|(place,days)|html(self.say_html("monument-toll",&[("{place}",self.mention(Ref::Location(place))),("{count}",a2_base::prose::number_word(days.len())),("{first}",days[0].to_string()),("{last}",days[days.len()-1].to_string())]))).collect();
        let after=a2_base::prose::number_word(a2_base::calibration::storytelling::AFTERMATH_DAYS as usize);
        self.assets.render("monument.html",context! {anchor,title=>TITLE,lede,tolls,rows,marks,said_days,span=>axis.span(),ticks=>axis.ticks(6),after})
    }
}

pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {!ctx.deaths_in(scope).is_empty()}
