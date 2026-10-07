//! The public record of first discoveries, assembled without changing a run.
use minijinja::context;
use super::{assets::html,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="Small wonders";
impl Ctx<'_> {
    pub(super) fn moments_section(&self,anchor:&str)->String {
        let mut found:Vec<_>=self.saved.content.moments.iter().zip(&self.saved.world.moments).filter_map(|(def,held)|Some((held.found?,def,held,held.first_finder?))).collect();
        found.sort_by_key(|(at,def,..)|(*at,def.id));
        let wonders:Vec<_>=found.into_iter().map(|(at,def,held,finder)|context! {
            day=>at.day(),name=>held.name.as_deref().unwrap_or(&def.title),described=>def.describe,
            place=>html(self.mention(Ref::Location(def.location))),finder=>html(self.mention(Ref::Player(finder))),
        }).collect();
        self.assets.render("moments.html",context! {anchor,title=>TITLE,wonders})
    }
}
