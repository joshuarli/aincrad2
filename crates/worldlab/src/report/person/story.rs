use std::collections::BTreeSet;
use a2_base::ids::PlayerId;
use minijinja::context;
use super::super::assets::html;
use super::super::{escape,sheets::Ctx,works::plural};
use super::super::Shown;

/// One item of a life story: a line of the biography, or an outing the biography does not tell.
pub(in crate::report) enum StoryItem<'l,'e> {Line(&'l a2_analysis::biography::BiographyLine),Outing(&'e a2_sim::expedition::Expedition)}

/// How many outings a life story tells beside its lines. A life tells its highlights, and an outing is one of them
/// only if its lines chose it; the one outing the lines did not tell that the boss fell in or someone was lost in is told as well.
const OUTINGS_TOLD:usize=1;

impl Ctx<'_> {
    /// The outings of a life that its lines do not tell, those most worth telling, in the order they began: an
    /// outing the boss fell in or someone was lost in first, then the ones that went best or worst.
    fn outings_told(&self,id:PlayerId,covered:&BTreeSet<a2_base::ids::ExpeditionId>)->Vec<&a2_sim::expedition::Expedition> {
        let mut outings:Vec<_>=self.expeditions_of(id).into_iter().filter(|expedition|!covered.contains(&expedition.id)).collect();
        let interest=|expedition:&a2_sim::expedition::Expedition|self.outings.judged(expedition).map_or((false,0),|judged|(matches!(judged.beat,a2_analysis::verdicts::Beat::BossFell|a2_analysis::verdicts::Beat::Lost(_)),judged.verdict.goodness().abs_diff(4)));
        // Only an outing the boss fell in or someone was lost in is a turn of a life that its lines did not choose.
        outings.retain(|expedition|interest(expedition).0);
        outings.sort_by_key(|expedition|(std::cmp::Reverse(interest(expedition)),expedition.id));
        outings.truncate(OUTINGS_TOLD);
        outings.sort_by_key(|expedition|(expedition.started,expedition.id));
        outings
    }
    /// The life as one chronology: each line of the biography and each expedition they went
    /// on, in the order they began. An outing a line already tells, by the events it rests
    /// on, is told once, as that line; the outing's own sheet opens from the line.
    pub(in crate::report) fn story_items(&self,id:PlayerId)->Vec<StoryItem<'_,'_>> {
        let life=self.biographies.lines(id);
        let told:BTreeSet<_>=life.iter().flat_map(|line|&line.evidence).filter_map(|event|self.saved.world.chronicle.get(event.index()).and_then(|event|event.expedition)).collect();
        let outings=self.outings_told(id,&told).into_iter();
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

    /// The life as paragraphs: each chapter of the biography with the outings that fell within its days.
    fn story_chapters(&self,id:PlayerId)->Vec<Vec<StoryItem<'_,'_>>> {
        let chapters=self.biographies.chapters(id);
        let covered:BTreeSet<_>=self.biographies.lines(id).iter().flat_map(|line|&line.evidence).filter_map(|event|self.saved.world.chronicle.get(event.index()).and_then(|event|event.expedition)).collect();
        let mut outings=self.outings_told(id,&covered).into_iter().peekable();
        let mut out:Vec<Vec<StoryItem>>=Vec::new();
        for (at,chapter) in chapters.iter().enumerate() {
            let until=chapters.get(at+1).map(|next|next[0].from);
            let mut items=Vec::new();
            for line in *chapter {
                while let Some(expedition)=outings.next_if(|expedition|expedition.started<line.from) {items.push(StoryItem::Outing(expedition));}
                items.push(StoryItem::Line(line));
            }
            // An outing that began before the next chapter does, and after this one's last line, ends this chapter.
            while let Some(expedition)=outings.next_if(|expedition|until.is_none_or(|until|expedition.started<until)) {items.push(StoryItem::Outing(expedition));}
            out.push(items);
        }
        let rest:Vec<_>=outings.map(StoryItem::Outing).collect();
        if !rest.is_empty() {out.push(rest);}
        out
    }

    /// The life as a section of the sheet: the sentence that heads it (where the life ends, as the biography closes it), how many
    /// chapters it has, and the chapters with the nerve lines under them. Nothing for a life with nothing told.
    pub(super) fn person_story(&self,id:PlayerId)->Option<(String,usize,String)> {
        let chapters=self.story_chapters(id);
        let nerve=self.biographies.nerve(id);
        if chapters.is_empty()&&nerve.is_empty() {return None;}
        let opening=self.biographies.opening(id);
        // Through the whole life each fight, work and outing is offered once, and an outing told in its own line is not offered again by a line that rests on it.
        let told=|item:&StoryItem,shown:&mut Shown|match item {
            StoryItem::Outing(expedition)=>{shown.told_outing(expedition.id);let (_,told)=self.expedition_told(expedition,id);context! {told=>html(told),why=>"",opens=>""}},
            StoryItem::Line(line)=>context! {
                told=>html(self.told(&line.text,&line.mentions)),why=>html(self.why_link(id,line)),
                opens=>html(self.chips(&line.evidence,shown)),
            },
        };
        let days=|items:&[StoryItem]|{
            let day=|item:&StoryItem|match item {StoryItem::Line(line)=>(line.from.day(),line.to.day()),StoryItem::Outing(e)=>(e.started.day(),e.ended.map_or(e.started.day(),|at|at.day()))};
            let (from,to)=(items.iter().map(|item|day(item).0).min().unwrap_or(0),items.iter().map(|item|day(item).1).max().unwrap_or(0));
            if from==to {format!("Day {from}")} else {format!("Days {from}–{to}")}
        };
        let mut shown=Shown::default();
        let paragraphs:Vec<_>=chapters.iter().map(|items|context! {days=>days(items),lines=>items.iter().map(|item|told(item,&mut shown)).collect::<Vec<_>>()}).collect();
        let mut nerve_fights=BTreeSet::new();
        let nerve:Vec<_>=nerve.iter().map(|line|context! {
            days=>if line.from.day()==line.to.day() {format!("Day {}",line.from.day())} else {format!("Days {}–{}",line.from.day(),line.to.day())},
            told=>html(self.told(&line.text,&line.mentions)),why=>html(self.why_link(id,line)),
            opens=>html(self.fights(&line.evidence,&mut nerve_fights)),
        }).collect();
        // The close says where the life stands, which is the claim the section makes; it is not told again below.
        let lead=self.biographies.closing(id).map_or_else(||escape(&plural(i64::try_from(chapters.len()).expect("chapters fit"),"chapter","chapters")),|closing|escape(&closing.text));
        let body=self.assets.render("life-story.html",context! {opening=>html(self.told(&opening.text,&opening.mentions)),paragraphs,nerve});
        Some((lead,chapters.len(),body))
    }
}
