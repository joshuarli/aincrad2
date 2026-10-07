//! The history panels share one order between the guide and the reading column.
use std::fmt::Write;
use super::{whimsy,bands,board,economy,expedition,knowledge,renown,places,things,ties,works,Tab};
use super::sheets::Ctx;

#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum Place {Header,BeforeChapters,AfterChapters}

struct Panel {
    title:&'static str,
    place:Place,
    anchor:&'static str,
    visible:fn(&Ctx<'_>,&Tab)->bool,
    render:fn(&Ctx<'_>,&Tab,&str)->String,
}

const PANELS:&[Panel]=&[
    Panel {title:"The run in time",place:Place::Header,anchor:"timeline",visible:|_,_|true,render:|ctx,_,anchor|ctx.timeline_figure(anchor)},
    Panel {title:board::TITLE,place:Place::BeforeChapters,anchor:"fields",visible:|ctx,_|!ctx.fields().is_empty(),render:|ctx,_,anchor|ctx.board(anchor)},
    Panel {title:economy::TITLE,place:Place::BeforeChapters,anchor:"economy",visible:|ctx,_|!ctx.economy().is_quiet(),render:|ctx,_,anchor|ctx.economy_section(anchor)},
    Panel {title:places::TITLE,place:Place::BeforeChapters,anchor:"places",visible:|ctx,_|!ctx.saved.content.floors.is_empty(),render:|ctx,_,anchor|ctx.places_section(anchor)},
    Panel {title:works::TITLE,place:Place::AfterChapters,anchor:"works",visible:|ctx,tab|works::any(ctx,|time|tab.tells(time)),render:|ctx,tab,anchor|works::section(ctx,|time|tab.tells(time),anchor)},
    Panel {title:expedition::TITLE,place:Place::AfterChapters,anchor:"expeditions",visible:|ctx,tab|expedition::any(ctx,|time|tab.tells(time)),render:|ctx,tab,anchor|expedition::section(ctx,|time|tab.tells(time),anchor)},
    Panel {title:ties::TITLE,place:Place::AfterChapters,anchor:"groups",visible:|ctx,_|ties::any(ctx),render:|ctx,_,anchor|ctx.groups_section(anchor)},
    Panel {title:bands::TITLE,place:Place::AfterChapters,anchor:"bands",visible:|ctx,_|!ctx.saved.world.groups.is_empty(),render:|ctx,_,anchor|ctx.bands_section(anchor)},
    Panel {title:renown::TITLE,place:Place::AfterChapters,anchor:"renown",visible:|ctx,_|!ctx.saved.content.deeds.is_empty(),render:|ctx,_,anchor|renown::section(ctx,anchor)},
    Panel {title:knowledge::TITLE,place:Place::AfterChapters,anchor:"knowledge",visible:|ctx,_|knowledge::any(ctx),render:|ctx,_,anchor|ctx.knowledge_section(anchor)},
    Panel {title:things::TITLE,place:Place::AfterChapters,anchor:"things",visible:|ctx,tab|things::any(ctx,|time|tab.tells(time)),render:|ctx,tab,anchor|things::section(ctx,|time|tab.tells(time),anchor)},
    Panel {title:whimsy::TITLE,place:Place::AfterChapters,anchor:"moments",visible:|ctx,_|ctx.saved.world.moments.iter().any(|state|state.first_finder.is_some()),render:|ctx,_,anchor|ctx.moments_section(anchor)},
];

pub(super) fn nav(ctx:&Ctx,tab:&Tab,place:Place)->String {
    let mut out=String::new();
    for panel in PANELS.iter().filter(|panel|panel.place==place&&(panel.visible)(ctx,tab)) {
        let anchor=tab.anchor_of(panel.anchor);
        write!(out,"<li><a href=\"#{anchor}\" data-chapter=\"{anchor}\">{}</a></li>",panel.title).expect("string write");
    }
    out
}

pub(super) fn render(ctx:&Ctx,tab:&Tab,place:Place)->String {
    PANELS.iter().filter(|panel|panel.place==place).map(|panel|(panel.render)(ctx,tab,&tab.anchor_of(panel.anchor))).collect()
}
