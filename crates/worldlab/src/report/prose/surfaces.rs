//! The surfaces of a page: every tab's chapters, panels and library sheets as the lines a person
//! reads, each named for what it is so a measure can be printed per tab and per surface.
use std::sync::Arc;
use crate::storage::SavedRun;
use super::super::{assets::Assets,chapters,economy,stored_sheets,page,tabs,Chapter,Page,Tab};
use super::html::{self,Block,EntryHead};

/// Whether a surface tells something that happened, where a reader meets sentences made for
/// this run, or is reference material (a rule, an item's figures) that is authored once.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Voice {Told,Reference}

/// One surface of one tab, or one sheet of the library.
pub struct Surface {
    /// The tab it is on: `world` or `floor-N`. A sheet is of the tab whose page library holds it.
    pub tab:String,
    /// The tabs that show it: its own for a chapter or a panel, every tab whose library holds
    /// this very body for a sheet.
    pub served:Vec<String>,
    /// What kind of surface it is, as the measures group them.
    pub group:&'static str,
    /// Its own name: a chapter's title, a sheet's key.
    pub name:String,
    pub voice:Voice,
    pub blocks:Vec<Block>,
    /// For a chapter: its place in the tab's chapters. For a sheet: unused.
    pub chapter:Option<usize>,
    /// For a sheet: its key and head.
    pub head:Option<EntryHead>,
}

/// The chapters of a tab, named by what they are by their titles in the telling pack.
fn chapter_group(tab:&Tab,title:&str,index:usize,count:usize)->&'static str {
    let said=|name:&str|tab.saved.world.telling.template(name).map(|template|template.text.as_str());
    if Some(title)==said("front-title") {"front page"}
    else if Some(title)==said("meanwhile-title")||title==tab.saved.story_program.definition.glue.also_this_stretch {"meanwhile"}
    else if Some(title)==said("records-title") {"records"}
    else if Some(title)==said("gazette-title") {"gazette"}
    else if index==0 {"overview"}
    else if index+1==count {"ending"}
    else {"thread"}
}

/// A panel of the reading column, by the address of its section with the tab's prefix taken off.
fn panel_group(anchor:&str)->(&'static str,Voice) {
    let base=anchor.rsplit('/').next().unwrap_or(anchor);
    match base {
        "events"=>("notable events",Voice::Told),"works"=>("notable works",Voice::Told),"expeditions"=>("notable expeditions",Voice::Told),
        "things"=>("notable things",Voice::Told),"companies"=>("companies",Voice::Told),"bands"=>("bands list",Voice::Told),
        "monument"=>("monument",Voice::Told),"renown"=>("fame and karma",Voice::Told),"knowledge"=>("what was known",Voice::Told),
        "moments"=>("small wonders",Voice::Told),"work-bouts"=>("kitchen and line",Voice::Told),"economy"=>("economy",Voice::Reference),
                // A destination that holds several sections is headed by its own title and holds the others under it; the stories list is links.
        "records"|"stories"=>("destination heading",Voice::Reference),
        _=>("other panel",Voice::Reference),
    }
}

/// A library sheet by what it is.
fn sheet_group(key:&str,kind:&str)->(&'static str,Voice) {
    if key.contains('-') {return ("rule or word sheet",Voice::Reference);}
    let letter=key.chars().next().unwrap_or(' ');
    match letter {
        'p'=>("player sheet",Voice::Told),'d'=>("death sheet",Voice::Told),'y'=>("why sheet",Voice::Told),'x'=>("outing sheet",Voice::Told),
        'c'=>("company sheet",Voice::Told),'r'=>("raid sheet",Voice::Told),'u'=>("guild sheet",Voice::Told),'n'=>("bands of a person sheet",Voice::Told),
        'h'=>("household sheet",Voice::Told),'w'=>("work sheet",Voice::Told),'f'=>("fact sheet",Voice::Told),'q'=>("craft sheet",Voice::Told),
        'a'=>("way of life sheet",Voice::Told),'e'=>("fight sheet",Voice::Reference),
        'l'=>("place sheet",Voice::Reference),'b'|'m'=>("creature sheet",Voice::Reference),'k'|'g'|'s'|'t'=>("item sheet",Voice::Reference),
        _=>match kind {"directory"=>("directory sheet",Voice::Reference),_=>("other sheet",Voice::Reference)},
    }
}

/// The tab name a sheet is filed under: the library every tab's mentions open into.
pub const LIBRARY:&str="library";

/// Every tab's surfaces, made the way the page is made but never joined into one document.
/// A sheet that reads the same in several tabs is one surface of the library.
pub struct Rendered {
    pub surfaces:Vec<Surface>,
    pub tabs:Vec<TabNames>,
}
/// A tab's name.
pub struct TabNames {pub key:String}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn company_panels_are_told_surfaces() {
        assert_eq!(panel_group("world/companies"),("companies",Voice::Told));
    }
}

pub(super) fn render(saved:&SavedRun)->(Rendered,Vec<Tab>) {
    let assets=Assets::built_in();
    let tabs=tabs(saved);
    let (moments,moment_of)=super::super::board::progression(&tabs);
    let progression=Arc::new(moments);
    let snapshots=Arc::new(economy::DailyEconomies::default());
    let mut surfaces=Vec::new();let mut names=Vec::new();
    let mut pages=Vec::<Page>::new();
    for (index,tab) in tabs.iter().enumerate() {
        let scores=a2_analysis::notability::scores(&tab.saved.world,&tab.saved.content);
        let told=chapters(tab,&scores);
        let made:Page=page(tab,index.checked_sub(1).map(|before|&tabs[before]),tabs.len()>1,&told,&scores,progression.clone(),moment_of[index],snapshots.clone(),assets);
        names.push(TabNames {key:tab.key.clone()});
        surfaces.extend(story_surfaces(tab,&told,&made.story));
        pages.push(made);
    }
    // The sheets as the page stores them: one body for each key.
    for sheet in stored_sheets(&pages) {
        let markup=sheet.template.html(assets,None);
        let head=html::entry_head(&markup);
        let (group,voice)=sheet_group(&sheet.key,&head.kind);
        let served=sheet.serves.unwrap_or_else(||pages.iter().map(|page|page.key.clone()).collect());
        surfaces.push(Surface {tab:LIBRARY.into(),served,group,name:sheet.key,voice,blocks:html::blocks(&markup),chapter:None,head:Some(head)});
    }
    (Rendered {surfaces,tabs:names},tabs)
}

/// The reading column of a tab split at its sections: one surface for each chapter and panel.
fn story_surfaces(tab:&Tab,told:&[Chapter],story:&str)->Vec<Surface> {
    let mut by_section=Vec::<(String,Vec<Block>)>::new();
    for block in html::blocks(story) {
        match by_section.last_mut() {
            Some((section,blocks)) if *section==block.section=>blocks.push(block),
            _=>by_section.push((block.section.clone(),vec![block])),
        }
    }
    by_section.into_iter().map(|(section,blocks)| {
        let chapter=told.iter().enumerate().position(|(at,_)|tab.anchor(at)==section);
        match chapter {
            Some(at)=>{
                let title=told[at].title.clone();
                Surface {tab:tab.key.clone(),served:vec![tab.key.clone()],group:chapter_group(tab,&title,at,told.len()),name:title,voice:Voice::Told,blocks,chapter:Some(at),head:None}
            },
            None=>{
                // What stands outside every section is the tab's front page: its claim, its figures, its lead and its strip.
                let (group,voice)=if section.is_empty() {("front",Voice::Told)} else {panel_group(&section)};
                Surface {tab:tab.key.clone(),served:vec![tab.key.clone()],group,name:section,voice,blocks,chapter:None,head:None}
            }
        }
    }).collect()
}

/// A surface as plain text, one line to a block, for a person to read.
pub fn dump(surface:&Surface)->String {
    let mut out=String::new();
    for block in &surface.blocks {
        let heading=matches!(block.tag.as_str(),"h1"|"h2"|"h3"|"h4"|"h5"|"h6");
        if heading {out.push_str("## ");}
        if !block.gutter.is_empty() {out.push_str(&block.gutter);out.push_str(" | ");}
        out.push_str(&block.text);
        for chip in &block.chips {out.push_str(&format!("  [{}]",chip.text));}
        out.push('\n');
    }
    out
}
