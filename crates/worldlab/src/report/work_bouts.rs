//! Kept cooking and fishing contests are opened without touching the world.
use std::fmt::Write;
use a2_sim::bridge::work::Subject;
use super::{escape,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="The kitchen and the line";
impl Ctx<'_> {
    pub(super) fn work_bouts_section(&self,anchor:&str)->String {
        if self.saved.world.work.records.is_empty() {return String::new();}
        let mut out=format!("<section id=\"{anchor}\"><h2>{TITLE}</h2>");
        for record in &self.saved.world.work.records {
            let name=match record.subject {Subject::Recipe(id)=>self.saved.content.recipes[id.index()].name.replace('-'," "),Subject::Fish(id)=>self.saved.content.items[id.index()].name.clone()};
            write!(out,"<details id=\"work-bout-{}\"><summary>Day {} · {} · {} · grade {}</summary><ol>",record.id.0,record.time.day(),self.mention(Ref::Player(record.player)),escape(&name),record.grade).expect("string write");
            for line in a2_analysis::work_bouts::telling(&self.saved.battle,&self.saved.content,record) {write!(out,"<li>{}</li>",escape(&line)).expect("string write");}
            out.push_str("</ol></details>");
        }
        out.push_str("</section>");out
    }
}
