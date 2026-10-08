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
        // The lines and the outings between them, in the order they began; a long one is cut before
        // anything in the cut part is mentioned, so it queues no entries of its own.
        enum Item<'l,'e> {Line(&'l a2_analysis::biography::BiographyLine),Outing(&'e a2_sim::expedition::Expedition)}
        let mut outings=outings.into_iter().peekable();
        let mut merged=Vec::with_capacity(life.len());
        for line in life {
            while let Some(expedition)=outings.next_if(|expedition|expedition.started<line.from) {merged.push(Item::Outing(expedition));}
            merged.push(Item::Line(line));
        }
        merged.extend(outings.map(Item::Outing));
        // A brief sheet keeps a short story.
        let (head,tail)=if self.is_brief(id) {(super::super::sheets::BRIEF_STORY_HEAD,super::super::sheets::BRIEF_STORY_TAIL)} else {(super::super::sheets::STORY_HEAD,super::super::sheets::STORY_TAIL)};
        let (front,between,back)=super::super::sheets::trimmed(merged,head,tail);
        let told=|item:Item|match item {
            Item::Outing(expedition)=>{let (days,told)=self.expedition_told(expedition);context! {days,told=>html(told),why=>"",opens=>""}},
            Item::Line(line)=>context! {
                days=>if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())},
                told=>html(self.told(&line.text,&line.mentions)),why=>html(self.why_link(id,line)),
                opens=>html(self.fights(&line.evidence,&mut BTreeSet::new())+&self.work_chips(&line.evidence)+&self.expedition_chips(&line.evidence)),
            },
        };
        let mut lines:Vec<_>=front.into_iter().map(told).collect();
        if between>0 {lines.push(context! {days=>"",told=>super::super::sheets::gap_said(between),why=>"",opens=>""});}
        lines.extend(back.into_iter().map(told));
        let nerve:Vec<_>=nerve.iter().map(|line|context! {
            days=>if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())},
            told=>html(self.told(&line.text,&line.mentions)),why=>html(self.why_link(id,line)),
            opens=>html(self.fights(&line.evidence,&mut BTreeSet::new())),
        }).collect();
        self.assets.render("life-story.html",context! {opening=>html(self.told(&opening.text,&opening.mentions)),lines,nerve})
    }
}
