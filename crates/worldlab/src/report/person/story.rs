use std::collections::BTreeSet;
use a2_base::ids::PlayerId;
use minijinja::context;
use super::super::assets::html;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    pub(super) fn person_story(&self,id:PlayerId)->String {
        let life=self.biographies.lines(id);
        if life.is_empty() {return String::new();}
        let opening=self.biographies.opening(id);
        let lines:Vec<_>=life.iter().map(|line|context! {
            days=>if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())},
            told=>html(self.told(&line.text,&line.mentions)),why=>html(self.why_link(id,line)),
            opens=>html(self.fights(&line.evidence,&mut BTreeSet::new())+&self.work_chips(&line.evidence)+&self.expedition_chips(&line.evidence)),
        }).collect();
        self.assets.render("life-story.html",context! {opening=>html(self.told(&opening.text,&opening.mentions)),lines})
    }
}
