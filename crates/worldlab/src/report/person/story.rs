use std::collections::BTreeSet;
use a2_base::ids::PlayerId;
use minijinja::context;
use super::super::assets::html;
use super::super::sheets::Ctx;

/// One item of a life story: a line of the biography, or an outing the biography does not tell.
pub(in crate::report) enum StoryItem<'l,'e> {Line(&'l a2_analysis::biography::BiographyLine),Outing(&'e a2_sim::expedition::Expedition)}

impl Ctx<'_> {
    /// The life as one chronology: each line of the biography and each expedition they went
    /// on, in the order they began. An outing a line already tells, by the events it rests
    /// on, is told once, as that line; the outing's own sheet opens from the line.
    pub(in crate::report) fn story_items(&self,id:PlayerId)->Vec<StoryItem<'_,'_>> {
        let life=self.biographies.lines(id);
        let told:BTreeSet<_>=life.iter().flat_map(|line|&line.evidence).filter_map(|event|self.saved.world.chronicle.get(event.index()).and_then(|event|event.expedition)).collect();
        let outings=self.expeditions_of(id).into_iter().filter(|expedition|!told.contains(&expedition.id));
        // The lines and the outings between them, in the order they began.
        let mut outings=outings.peekable();
        let mut merged=Vec::with_capacity(life.len());
        for line in life {
            while let Some(expedition)=outings.next_if(|expedition|expedition.started<line.from) {merged.push(StoryItem::Outing(expedition));}
            merged.push(StoryItem::Line(line));
        }
        merged.extend(outings.map(StoryItem::Outing));
        merged
    }

    pub(super) fn person_story(&self,id:PlayerId)->String {
        let merged=self.story_items(id);
        let nerve=self.biographies.nerve(id);
        if merged.is_empty()&&nerve.is_empty() {return String::new();}
        let opening=self.biographies.opening(id);
        // A long life is cut before anything in the cut part is mentioned, so it queues no entries of its own.
        let (front,between,back)=super::super::sheets::trimmed(merged,super::super::sheets::STORY_HEAD,super::super::sheets::STORY_TAIL);
        let told=|item:StoryItem|match item {
            StoryItem::Outing(expedition)=>{let (days,told)=self.expedition_told(expedition,id);context! {days,told=>html(told),why=>"",opens=>""}},
            StoryItem::Line(line)=>context! {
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
