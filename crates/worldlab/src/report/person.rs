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

/// Where a section sits on the sheet: in the wide column that tells the life in order, or
/// in the narrow one beside it that says how the person stands.
#[derive(Clone,Copy,PartialEq,Eq)]
enum Column {Main,Aside}

struct Section {
    title:&'static str,
    /// Whether the sheet heads the section with its title. One that is several blocks heads each itself.
    headed:bool,
    column:Column,
    render:fn(&Ctx<'_>,PlayerId,&str)->String,
}

const SECTIONS:&[Section]=&[
    Section {title:"Lifeline",headed:true,column:Column::Main,render:|ctx,id,_|ctx.person_lifeline(id)},
    Section {title:"Life story",headed:true,column:Column::Main,render:|ctx,id,_|ctx.person_story(id)},
    Section {title:"Expeditions",headed:true,column:Column::Main,render:|ctx,id,_|ctx.person_expeditions(id)},
    Section {title:"Notable works",headed:true,column:Column::Main,render:|ctx,id,_|ctx.person_works(id)},
    Section {title:"Relationships",headed:false,column:Column::Main,render:|ctx,id,_|ctx.ties_of(id)},
    Section {title:"Knowledge",headed:false,column:Column::Main,render:|ctx,id,_|ctx.knowledge_of(id)},
    Section {title:"Figures",headed:false,column:Column::Aside,render:|ctx,id,_|ctx.person_figures(id)},
    Section {title:"Character",headed:true,column:Column::Aside,render:|ctx,id,_|ctx.person_identity(id)},
    Section {title:"Standing",headed:true,column:Column::Aside,render:|ctx,id,_|ctx.person_facts(id)},
    Section {title:"Renown",headed:false,column:Column::Aside,render:|ctx,id,title|ctx.person_renown(id,title)},
    Section {title:"Livelihood",headed:false,column:Column::Aside,render:|ctx,id,_|ctx.livelihood(id)},
    Section {title:"Things of note",headed:false,column:Column::Aside,render:|ctx,id,_|ctx.things_of(id)},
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
        // A section with nothing to say is left out; one that heads itself comes with no title here.
        let column=|name:&str,column:Column|minijinja::context! {
            name,brief=>brief&&column==Column::Main,
            sections=>SECTIONS.iter().filter(|section|section.column==column&&(!brief||BRIEF.contains(&section.title))).filter_map(|section|{
                let body=(section.render)(self,id,section.title);
                (!body.is_empty()).then(||minijinja::context! {title=>if section.headed {section.title} else {""},body=>super::assets::html(body)})
            }).collect::<Vec<_>>(),
        };
        // The life is told beside how the person stands, which opens on who they are and their figures.
        let body=self.assets.render("person-sheet.html",minijinja::context! {columns=>[column("main",Column::Main),column("aside",Column::Aside)]});
        Entry {kind:"player",eyebrow:"Player".into(),title:self.label(Ref::Player(id)),tip:format!("#{} · {}",standing.rank,life_line.text),body,attrs:format!(" data-size=\"sheet\"{}{}",rank_attrs(standing.rank),if self.saved.world.players[id.index()].is_alive() {""} else {" data-gone=\"true\""})}
    }
}
