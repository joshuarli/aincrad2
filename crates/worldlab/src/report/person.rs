//! A person's sheet sections, in the order the reader encounters them.
use a2_base::ids::PlayerId;
use super::sheets::{Ctx,Entry,Ref,rank_attrs};
use super::works::Shelf;
mod facts;
mod identity;
mod lifeline;
pub(in crate::report) mod story;
mod works;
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
    render:fn(&Ctx<'_>,PlayerId)->String,
}

const SECTIONS:&[Section]=&[
    Section {title:"Lifeline",headed:true,column:Column::Main,render:|ctx,id|ctx.person_lifeline(id)},
    Section {title:"Life story",headed:true,column:Column::Main,render:|ctx,id|ctx.person_story(id)},
    Section {title:"Notable events",headed:true,column:Column::Main,render:|ctx,id|ctx.person_works(id,Shelf::Events)},
    Section {title:"Notable works",headed:true,column:Column::Main,render:|ctx,id|ctx.person_works(id,Shelf::Works)},
    Section {title:"Relationships",headed:false,column:Column::Main,render:|ctx,id|ctx.ties_of(id)},
    Section {title:"Knowledge",headed:false,column:Column::Main,render:|ctx,id|ctx.knowledge_of(id)},
    Section {title:"Figures",headed:false,column:Column::Aside,render:|ctx,id|ctx.person_figures(id)},
    Section {title:"Kit",headed:true,column:Column::Aside,render:|ctx,id|ctx.person_kit(id)},
    Section {title:"Character",headed:true,column:Column::Aside,render:|ctx,id|ctx.person_identity(id)},
    Section {title:"Standing",headed:true,column:Column::Aside,render:|ctx,id|ctx.person_facts(id)},
    Section {title:"Livelihood",headed:false,column:Column::Aside,render:|ctx,id|ctx.livelihood(id)},
    Section {title:"Things of note",headed:false,column:Column::Aside,render:|ctx,id|ctx.things_of(id)},
];

/// The sections a brief sheet keeps. The lifeline and the life story are left to full sheets: its drawings and its long lines are most of what a sheet weighs, and every tab stores its own copy.
const BRIEF:&[&str]=&["Figures"];

impl Ctx<'_> {
    /// Whether this person has the brief sheet in this tab.
    pub(super) fn is_brief(&self,id:PlayerId)->bool {!self.all_full&&!(self.featured.borrow()[id.index()]&&self.standings.players[id.index()].rank<=super::sheets::FULL_SHEETS)}
    pub(super) fn player_sheet(&self,id:PlayerId)->Entry {
        let standing=self.standings.players[id.index()];
        let life_line=self.life_line(&self.saved.world.players[id.index()]);
        // In a very large world someone the page does not itself name has the brief sheet: who
        // they are in a line, their figures, their lifeline and their story.
        let brief=self.is_brief(id);
        // A section with nothing to say is left out; one that heads itself comes with no title here.
        let column=|name:&str,column:Column|minijinja::context! {
            name,brief=>brief&&column==Column::Main,
            sections=>SECTIONS.iter().filter(|section|section.column==column&&(!brief||BRIEF.contains(&section.title))).filter_map(|section|{
                let body=(section.render)(self,id);
                (!body.is_empty()).then(||minijinja::context! {title=>if section.headed {section.title} else {""},body=>super::assets::html(body)})
            }).collect::<Vec<_>>(),
        };
        // The life is told beside how the person stands, which opens on who they are and their figures.
        let body=self.assets.render("person-sheet.html",minijinja::context! {columns=>[column("main",Column::Main),column("aside",Column::Aside)]});
        Entry {kind:"player",eyebrow:"Player".into(),title:self.label(Ref::Player(id)),tip:format!("#{} · {}",standing.rank,life_line.text),body,attrs:format!("{}{}{}",self.data("size","sheet"),rank_attrs(self.assets,standing.rank),if self.saved.world.players[id.index()].is_alive() {String::new()} else {self.data("gone","true")})}
    }
}
