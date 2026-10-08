//! Kept cooking and fishing contests are opened without touching the world.
use minijinja::context;
use a2_sim::bridge::work::Subject;
use super::{assets::html,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="The kitchen and the line";
impl Ctx<'_> {
    pub(super) fn work_bouts_section(&self,anchor:&str)->String {
        if self.saved.world.work.records.is_empty() {return String::new();}
        let records=self.saved.world.work.records.iter().map(|record| {
            let name=match record.subject {Subject::Recipe(id)=>self.saved.content.recipes[id.index()].name.replace('-'," "),Subject::Fish(id)=>self.saved.content.items[id.index()].name.clone()};
            context! {id=>record.id.0,day=>record.time.day(),player=>html(self.mention(Ref::Player(record.player))),name,grade=>record.grade,lines=>a2_analysis::work_bouts::telling(&self.saved.battle,&self.saved.content,record)}
        }).collect::<Vec<_>>();
        self.assets.render("work-bouts.html",context! {anchor,title=>TITLE,records})
    }
}
