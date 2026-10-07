//! The public record of first discoveries, assembled without changing a run.
use std::fmt::Write;
use super::{escape,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="Small wonders";
impl Ctx<'_> {
    pub(super) fn moments_section(&self,anchor:&str)->String {
        let mut out=format!("<section id=\"{anchor}\"><p class=\"label\">What people stopped for</p><h2>{TITLE}</h2><p class=\"note\">The discoveries people stopped to notice, in the order they were first seen.</p><div class=\"field-grid\">");
        let mut found:Vec<_>=self.saved.content.moments.iter().zip(&self.saved.world.moments).filter_map(|(def,held)|Some((held.found?,def,held,held.first_finder?))).collect();
        found.sort_by_key(|(at,def,..)|(*at,def.id));
        for (at,def,held,finder) in found {
            let title=held.name.as_deref().unwrap_or(&def.title);
            write!(out,"<article class=\"field wonder\"><span class=\"day\">Day {3}</span><h3>{0}</h3><p class=\"field-by\">{1} · first found by {2}</p><p class=\"wonder-text\">{4}</p></article>",escape(title),self.mention(Ref::Location(def.location)),self.mention(Ref::Player(finder)),at.day(),escape(&def.describe)).expect("string write");
        }
        out.push_str("</div></section>");out
    }
}
