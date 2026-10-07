//! The public record of first discoveries, assembled without changing a run.
use std::fmt::Write;
use super::{escape,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="Small wonders";
impl Ctx<'_> {
    pub(super) fn moments_section(&self,anchor:&str)->String {
        let mut out=format!("<section id=\"{anchor}\"><h2>{TITLE}</h2><p>The discoveries people stopped to notice, and who saw each first.</p><ul class=\"wonder-list\">");
        for (def,held) in self.saved.content.moments.iter().zip(&self.saved.world.moments) {
            let Some(finder)=held.first_finder else {continue;};
            let title=held.name.as_deref().unwrap_or(&def.title);
            write!(out,"<li><span class=\"day\">Day {3}</span><h3>{0}</h3><p class=\"wonder-by\">{1} · first found by {2}</p><p>{4}</p></li>",escape(title),self.mention(Ref::Location(def.location)),self.mention(Ref::Player(finder)),held.found.expect("first discovery has a time").day(),escape(&def.describe)).expect("string write");
        }
        out.push_str("</ul></section>");out
    }
}
