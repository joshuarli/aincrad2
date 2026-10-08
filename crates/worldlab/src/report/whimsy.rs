//! The public record of first discoveries, assembled without changing a run.
use minijinja::context;
use super::{Scope,assets::html,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="Small wonders";
impl Ctx<'_> {
    /// The wonders first found in the stretch told, on the floor told.
    pub(super) fn found_moments(&self,scope:Scope)->Vec<(a2_base::SimTime,&a2_content::MomentDef,&a2_sim::life::whimsy::MomentState)> {
        self.saved.content.moments.iter().zip(&self.saved.world.moments).filter_map(|(def,held)|Some((held.found?,def,held,held.first_finder?))).filter(|(at,def,..)|scope.tells(*at)&&scope.holds(def.location)).map(|(at,def,held,_)|(at,def,held)).collect()
    }
    pub(super) fn moments_section(&self,anchor:&str,scope:Scope)->String {
        let mut found=self.found_moments(scope);
        found.sort_by_key(|(at,def,..)|(*at,def.id));
        let wonders:Vec<_>=found.into_iter().map(|(at,def,held)|context! {
            day=>at.day(),name=>held.name.as_deref().unwrap_or(&def.title),described=>def.describe.clone(),
            place=>html(self.mention(Ref::Location(def.location))),
        }).collect();
        self.assets.render("moments.html",context! {anchor,title=>TITLE,wonders})
    }
}
