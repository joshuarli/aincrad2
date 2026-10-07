//! A person's sheet sections, in the order the reader encounters them.
use a2_base::ids::PlayerId;
use super::sheets::{Ctx,Entry,Ref,rank_attrs};
mod facts;
mod identity;
mod lifeline;
mod story;
mod works;
mod expeditions;
mod kit;
mod way;
mod whimsy;

/// Where a section sits on the sheet: in the wide column that tells the life in order, or
/// in the narrow one beside it that says how the person stands.
#[derive(Clone,Copy,PartialEq,Eq)]
enum Column {Main,Aside}

struct Section {
    title:&'static str,
    column:Column,
    render:fn(&Ctx<'_>,PlayerId,&str)->String,
}

const SECTIONS:&[Section]=&[
    Section {title:"Carried",column:Column::Main,render:|ctx,id,title|ctx.person_kit(id,title)},
    Section {title:"Lifeline",column:Column::Main,render:|ctx,id,title|ctx.person_lifeline(id,title)},
    Section {title:"Life story",column:Column::Main,render:|ctx,id,title|ctx.person_story(id,title)},
    Section {title:"Expeditions",column:Column::Main,render:|ctx,id,title|ctx.person_expeditions(id,title)},
    Section {title:"Notable works",column:Column::Main,render:|ctx,id,title|ctx.person_works(id,title)},
    Section {title:"Relationships",column:Column::Main,render:|ctx,id,_|ctx.ties_of(id)},
    Section {title:"Knowledge",column:Column::Main,render:|ctx,id,_|ctx.knowledge_of(id)},
    Section {title:"Journal of firsts",column:Column::Main,render:|ctx,id,title|ctx.person_whimsy(id,title)},
    Section {title:"Figures",column:Column::Aside,render:|ctx,id,_|ctx.person_figures(id)},
    Section {title:"Character",column:Column::Aside,render:|ctx,id,title|ctx.person_identity(id,title)},
    Section {title:"Standing",column:Column::Aside,render:|ctx,id,title|ctx.person_facts(id,title)},
    Section {title:"Renown",column:Column::Aside,render:|ctx,id,title|ctx.person_renown(id,title)},
    Section {title:"Livelihood",column:Column::Aside,render:|ctx,id,_|ctx.livelihood(id)},
    Section {title:"Bands",column:Column::Aside,render:|ctx,id,_|ctx.bands_of(id)},
    Section {title:"Things of note",column:Column::Aside,render:|ctx,id,_|ctx.things_of(id)},
];

/// The sections a brief sheet keeps.
const BRIEF:&[&str]=&["Figures","Lifeline","Life story"];

impl Ctx<'_> {
    pub(super) fn player_sheet(&self,id:PlayerId)->Entry {
        let standing=self.standings.players[id.index()];
        let life_line=self.life_line(&self.saved.world.players[id.index()]);
        // In a very large world someone the page does not itself name has the brief sheet: who
        // they are in a line, their figures, their lifeline and their story.
        let brief=!self.all_full&&!self.featured.borrow()[id.index()];
        let column=|column:Column,open:&str,close:&str|{
            let mut parts:String=SECTIONS.iter().filter(|section|section.column==column&&(!brief||BRIEF.contains(&section.title))).map(|section|(section.render)(self,id,section.title)).collect();
            if brief&&column==Column::Main {parts.push_str("<p class=\"note\">A brief sheet. In a world this large the page keeps the full sheet for the people its own story, panels and standings name.</p>");}
            if parts.is_empty() {parts} else {format!("{open}{parts}{close}")}
        };
        // The life is told beside how the person stands, which opens on who they are and their figures.
        let body=format!("<div class=\"sheet\">{}{}</div>",column(Column::Main,"<div class=\"sheet-main\">","</div>"),column(Column::Aside,"<div class=\"sheet-aside\">","</div>"));
        Entry {kind:"player",eyebrow:"Player".into(),title:self.label(Ref::Player(id)),tip:format!("#{} · {}",standing.rank,life_line.text),body,attrs:format!(" data-size=\"sheet\"{}{}",rank_attrs(standing.rank),if self.saved.world.players[id.index()].is_alive() {""} else {" data-gone=\"true\""})}
    }
}
