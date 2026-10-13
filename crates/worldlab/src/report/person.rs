//! A person's sheet, in the shape every sheet has: a lede that says who they are and the one fact
//! worth keeping, the figures a reader looks for first, then the life told in its chapters and
//! how they stand, each section headed by a sentence of its own.
use a2_base::ids::PlayerId;
use super::sheets::{Ctx,Entry,Ref,rank_attrs};
use super::escape;
use super::skeleton::{Column,Skeleton};
mod facts;
mod identity;
mod lifeline;
pub(in crate::report) mod story;
mod summary;
mod kit;

impl Ctx<'_> {
    /// Whether this person has the brief sheet in this tab.
    pub(super) fn is_brief(&self,id:PlayerId)->bool {!self.all_full&&!(self.featured.borrow()[id.index()]&&self.standings.players[id.index()].rank<=super::sheets::FULL_SHEETS)}

    /// A link under the columns that opens an entry and is named by what it holds, not by a person or a thing.
    fn onward_link(&self,target:Ref,label:&str)->String {
        // The kind a link names is the entry's own, which `entity_kind` in sheets.rs says (private there): of the links here,
        // a raid's company is a group and a person's ledger a record.
        let kind=match target {Ref::Raid(_)=>"group",_=>"record"};
        format!("<a class=\"more\" data-ref=\"{}\" data-kind=\"{kind}\">{}</a>",self.key(target),escape(label))
    }

    pub(super) fn player_sheet(&self,id:PlayerId)->Entry {
        let standing=self.standings.players[id.index()];
        let life_line=self.life_line(&self.saved.world.players[id.index()]);
        let player=&self.saved.world.players[id.index()];
        let mut sheet=Skeleton::new(self.person_lede(id));
        for (label,value) in self.person_highlights(id) {sheet=sheet.highlight(label,value);}
        // In a very large world someone the page does not itself name has the brief sheet: who they are in a line and their figures.
        let body=if self.is_brief(id) {
            sheet.html(self.assets)+&format!("<p class=\"note\">{}</p>",self.say_html("sheet-brief-note",&[]))
        } else {
            // Two columns of what is told and what is held. The left is the life, its drawing and the people in it; the right is
            // what they have, what they are and how they stand, and what they did with their days. A part with nothing to say is left out.
            let (life,turn)=self.person_life(id);
            sheet=sheet.section_in(Column::Left,"story","Life",None,life);
            sheet=sheet.section_in(Column::Left,"lifeline","",None,self.person_lifeline(id,turn));
            if let Some(body)=self.ties_section(id) {sheet=sheet.section_in(Column::Left,"relationships","Closest",None,body);}
            sheet=sheet.section_in(Column::Right,"kit","",None,self.person_kit(id));
            sheet=sheet.section_in(Column::Right,"character","",None,self.person_identity(id));
            sheet=sheet.section_in(Column::Right,"standing","",None,self.person_facts(id));
            let (work,living)=self.livelihood(id);
            sheet=sheet.section_in(Column::Right,"work","",None,work).section_in(Column::Right,"living","",None,living);
            // What they made and what they carried, of the things the run followed, in the rows of the same kind.
            if let Some((_,things))=self.things_section(id) {sheet=sheet.section_in(Column::Right,"things","",None,things);}
            // The few links that are not a name in a row, each opening the ledger of their sheet: what they knew, where they ranked
            // and the bands they were of; and the march they last mustered for.
            let mut onward:Vec<String>=Vec::new();
            // What they knew and where they ranked are two sections of one ledger, so both are one link: a second link to the same
            // sheet in one card would be drawn as a label that opens nothing.
            let ledger=match (self.knowledge_section_of(id),!self.person_rankings(id).is_empty()) {
                (Some((_,facts,_)),true)=>Some(self.say_counted("sheet-onward-knew-and-work",facts,&[])),
                (Some((_,facts,_)),false)=>Some(self.say_counted("sheet-onward-knew",facts,&[])),
                (None,true)=>Some(self.say_plain("sheet-onward-work",&[])),
                (None,false)=>None,
            };
            if let Some(label)=ledger {onward.push(self.onward_link(Ref::Bands(id),&label));}
            // Where their band's history is not already the name of the band they are without, it is a link of its own.
            if onward.is_empty()&&player.group.is_some()&&!self.band_memberships(id).is_empty() {onward.push(self.onward_link(Ref::Bands(id),"The bands they have been of"));}
            if let Some(raid)=self.groups().raids.iter().rev().find(|company|company.mustered.contains(&id)) {onward.push(self.onward_link(Ref::Raid(raid.raid),"Marches they mustered for"));}
            let onward=if onward.is_empty() {String::new()} else {format!("<p class=\"onward\">{}</p>",onward.join(" · "))};
            sheet.html(self.assets)+&onward
        };
        // The place is the directory's first order, fighting (level and experience); the fame figure has an order of its own, so the
        // place beside the name says which it is.
        // A person who fell is no longer ranked: where they stood is where they stood at the end, which is not where they fell.
        let eyebrow=if player.is_alive() {format!("Player · #{} of {} in fighting",standing.rank,self.saved.world.players.len())} else {"Player".to_owned()};
        Entry {kind:"player",eyebrow,title:self.label(Ref::Player(id)),tip:format!("#{} in fighting · {}",standing.rank,life_line.text),body,attrs:format!("{}{}{}",self.data("size","sheet"),rank_attrs(self.assets,standing.rank),if player.is_alive() {String::new()} else {self.data("gone","true")})}
    }
}
