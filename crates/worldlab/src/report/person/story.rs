use std::collections::BTreeSet;
use a2_base::ids::PlayerId;
use minijinja::context;
use super::super::assets::html;
use super::super::sheets::Ctx;

impl Ctx<'_> {
    /// The life as one chronology: each line of the biography and each expedition they went
    /// on, in the order they began.
    pub(super) fn person_story(&self,id:PlayerId)->String {
        let life=self.biographies.lines(id);
        let outings=self.expeditions_of(id);
        let nerve=self.biographies.nerve(id);
        if life.is_empty()&&outings.is_empty()&&nerve.is_empty() {return String::new();}
        let opening=self.biographies.opening(id);
        let mut outings=outings.into_iter().peekable();
        let mut lines=Vec::with_capacity(life.len());
        let outing=|expedition|{let (days,told)=self.expedition_told(expedition);context! {days,told=>html(told),why=>"",opens=>""}};
        for line in life {
            while let Some(expedition)=outings.next_if(|expedition|expedition.started<line.from) {lines.push(outing(expedition));}
            lines.push(context! {
                days=>if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())},
                told=>html(self.told(&line.text,&line.mentions)),why=>html(self.why_link(id,line)),
                opens=>html(self.fights(&line.evidence,&mut BTreeSet::new())+&self.work_chips(&line.evidence)+&self.expedition_chips(&line.evidence)),
            });
        }
        lines.extend(outings.map(outing));
        let nerve:Vec<_>=nerve.iter().map(|line|context! {
            days=>if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())},
            told=>html(self.told(&line.text,&line.mentions)),why=>html(self.why_link(id,line)),
            opens=>html(self.fights(&line.evidence,&mut BTreeSet::new())),
        }).collect();
        self.assets.render("life-story.html",context! {opening=>html(self.told(&opening.text,&opening.mentions)),lines,nerve})
    }
}
