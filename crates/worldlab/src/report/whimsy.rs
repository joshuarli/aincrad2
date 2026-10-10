//! The public record of first discoveries, assembled without changing a run.
use minijinja::context;
use super::{Scope,assets::html,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="Small wonders";
impl Ctx<'_> {
    /// The wonders first found in the stretch told, on the floor told.
    pub(super) fn found_moments(&self,scope:Scope)->Vec<(a2_base::SimTime,&a2_content::MomentDef,&a2_sim::life::whimsy::MomentState)> {
        self.saved.content.moments.iter().zip(&self.saved.world.moments).filter_map(|(def,held)|Some((held.found?,def,held,held.first_finder?))).filter(|(at,def,..)|scope.tells(*at)&&scope.holds(def.location)).map(|(at,def,held,_)|(at,def,held)).collect()
    }
    /// What a wonder is headed with: its title, or the name its finder gave it. A finder who named it for themselves
    /// ("Misaki Suzuki's The baker whistles back") puts a possessive on a title that is a phrase of its own, so the heading
    /// keeps the title and says who found it.
    fn wonder_heading(&self,def:&a2_content::MomentDef,held:&a2_sim::life::whimsy::MomentState)->String {
        let Some(name)=held.name.as_deref() else {return def.title.clone();};
        let finder=held.first_finder.map(|who|a2_analysis::history::player_name(&self.saved.world,&self.saved.content,who));
        match finder.filter(|finder|name==format!("{finder}'s {}",def.title)) {
            Some(finder)=>format!("{}, found by {finder}",def.title),
            None=>name.to_owned(),
        }
    }
    pub(super) fn moments_section(&self,anchor:&str,scope:Scope)->String {
        let mut found=self.found_moments(scope);
        found.sort_by_key(|(at,def,..)|(*at,def.id));
        let wonders:Vec<_>=found.into_iter().map(|(at,def,held)|context! {
            day=>at.day(),name=>self.wonder_heading(def,held),described=>def.describe.clone(),
            place=>html(self.mention(Ref::Location(def.location))),
        }).collect();
        self.assets.render("moments.html",context! {anchor,title=>TITLE,wonders})
    }
}
