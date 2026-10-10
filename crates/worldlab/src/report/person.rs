//! A person's sheet, in the shape every sheet has: a lede that says who they are and the one fact
//! worth keeping, the figures a reader looks for first, then the life told in its chapters and
//! how they stand, each section headed by a sentence of its own.
use a2_base::ids::PlayerId;
use super::sheets::{Ctx,Entry,Ref,rank_attrs};
use super::skeleton::Skeleton;
use super::works::{plural,Shelf};
mod facts;
mod identity;
mod lifeline;
pub(in crate::report) mod story;
mod summary;
mod kit;
mod way;

impl Ctx<'_> {
    /// Whether this person has the brief sheet in this tab.
    pub(super) fn is_brief(&self,id:PlayerId)->bool {!self.all_full&&!(self.featured.borrow()[id.index()]&&self.standings.players[id.index()].rank<=super::sheets::FULL_SHEETS)}

    /// The chips of what the world noted of them, events and works: under a small heading each where there are both.
    fn marks_of(&self,id:PlayerId)->(usize,String) {
        let (events,works)=(self.works_of(id,Shelf::Events),self.works_of(id,Shelf::Works));
        let headed=|label:&str,chips:String|if !events.is_empty()&&!works.is_empty() {format!("<h4>{label}</h4>{chips}")} else {chips};
        (events.len()+works.len(),headed("Events",self.work_chips(&events))+&headed("Works",self.work_chips(&works)))
    }

    pub(super) fn player_sheet(&self,id:PlayerId)->Entry {
        let standing=self.standings.players[id.index()];
        let life_line=self.life_line(&self.saved.world.players[id.index()]);
        let mut sheet=Skeleton::new(self.person_lede(id));
        for (label,value) in self.person_highlights(id) {sheet=sheet.highlight(label,value);}
        // In a very large world someone the page does not itself name has the brief sheet: who they are in a line and their figures.
        let body=if self.is_brief(id) {
            sheet.html(self.assets)+"<p class=\"note\">A brief sheet. In a world this large the page keeps the full sheet for the people its own story, panels and standings name.</p>"
        } else {
            // A section with nothing to say is left out, and the first written is open: the life, then how it was drawn and who was in it.
            if let Some((lead,chapters,body))=self.person_story(id) {sheet=sheet.section("story",lead,Some(chapters).filter(|chapters|*chapters>0),body);}
            sheet=sheet.section("lifeline",self.lifeline_lead(id),None,self.person_lifeline(id));
            if let Some((lead,count,body))=self.ties_section(id) {sheet=sheet.section("relationships",lead,Some(count),body);}
            if let Some((lead,count,body))=self.knowledge_section_of(id) {sheet=sheet.section("knowledge",lead,Some(count),body);}
            let (marks,body)=self.marks_of(id);
            sheet=sheet.section("noted",plural(i64::try_from(marks).expect("works fit"),"thing of theirs the world noted","things of theirs the world noted"),Some(marks),body);
            // How they stand, each a sentence over what it holds.
            sheet=sheet.section("kit",self.kit_lead(id),None,self.person_kit(id));
            sheet=sheet.section("character",self.identity_lead(id),None,self.person_identity(id));
            sheet=sheet.section("standing",self.standing_lead(id),None,self.person_facts(id));
            let (work,living)=self.livelihood(id);
            sheet=sheet.section("work",self.work_lead(id),None,work).section("living",self.living_lead(id),None,living);
            if let Some((count,body))=self.things_section(id) {
                sheet=sheet.section("things",plural(i64::try_from(count).expect("things fit"),"thing of note passed through their hands","things of note passed through their hands"),Some(count),body);
            }
            sheet.html(self.assets)
        };
        Entry {kind:"player",eyebrow:"Player".into(),title:self.label(Ref::Player(id)),tip:format!("#{} · {}",standing.rank,life_line.text),body,attrs:format!("{}{}{}",self.data("size","sheet"),rank_attrs(self.assets,standing.rank),if self.saved.world.players[id.index()].is_alive() {String::new()} else {self.data("gone","true")})}
    }
}
