//! The history panels share one order between the guide and the reading column.
use super::{monument,work_bouts,whimsy,bands,economy,expedition,knowledge,renown,places,things,ties,works,Tab};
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

// The notable events and expeditions are listed once, on the world tab: a floor's front page carries no heading for them.
const PANELS:&[Panel]=&[
    Panel {title:work_bouts::TITLE,place:Place::AfterChapters,anchor:"work-bouts",visible:|ctx,tab|ctx.saved.world.work.records.iter().any(|record|tab.tells(record.time)),render:|ctx,tab,anchor|ctx.work_bouts_section(anchor,tab.scope())},
    Panel {title:"Timeline",place:Place::Header,anchor:"timeline",visible:|_,_|true,render:|ctx,_,anchor|ctx.timeline_figure(anchor)},
    Panel {title:places::TITLE,place:Place::BeforeChapters,anchor:"places",visible:|ctx,_|!ctx.saved.content.floors.is_empty(),render:|ctx,_,anchor|ctx.places_section(anchor)},
    Panel {title:economy::TITLE,place:Place::BeforeChapters,anchor:"economy",visible:|ctx,_|!ctx.economy().is_quiet(),render:|ctx,_,anchor|ctx.economy_section(anchor)},
    Panel {title:works::Shelf::Events.title(),place:Place::AfterChapters,anchor:works::Shelf::Events.anchor(),visible:|ctx,tab|tab.floor.is_none()&&works::any(ctx,works::Shelf::Events,|time|tab.tells(time),|id|!tab.claimed(id)),render:|ctx,tab,anchor|works::section(ctx,works::Shelf::Events,|time|tab.tells(time),|id|!tab.claimed(id),anchor)},
    Panel {title:works::Shelf::Works.title(),place:Place::AfterChapters,anchor:works::Shelf::Works.anchor(),visible:|ctx,tab|works::any(ctx,works::Shelf::Works,|time|tab.tells(time),|id|!tab.claimed(id)),render:|ctx,tab,anchor|works::section(ctx,works::Shelf::Works,|time|tab.tells(time),|id|!tab.claimed(id),anchor)},
    Panel {title:expedition::TITLE,place:Place::AfterChapters,anchor:"expeditions",visible:|ctx,tab|tab.floor.is_none()&&expedition::any(ctx,|time|tab.tells(time)),render:|ctx,tab,anchor|expedition::section(ctx,|time|tab.tells(time),anchor)},
    Panel {title:ties::TITLE,place:Place::AfterChapters,anchor:"groups",visible:|ctx,tab|ties::any(ctx,tab.scope()),render:|ctx,tab,anchor|ctx.groups_section(anchor,tab.scope())},
    Panel {title:bands::TITLE,place:Place::AfterChapters,anchor:"bands",visible:|ctx,tab|!ctx.scoped_bands(tab.scope()).is_empty(),render:|ctx,tab,anchor|ctx.bands_section(anchor,tab.scope())},
    Panel {title:monument::TITLE,place:Place::AfterChapters,anchor:"monument",visible:|ctx,tab|monument::any(ctx,tab.scope()),render:|ctx,tab,anchor|ctx.monument_section(anchor,tab.scope())},
    Panel {title:renown::TITLE,place:Place::AfterChapters,anchor:"renown",visible:|ctx,_|!ctx.saved.content.deeds.is_empty(),render:|ctx,tab,anchor|renown::section(ctx,anchor,tab.scope())},
    Panel {title:knowledge::TITLE,place:Place::AfterChapters,anchor:"knowledge",visible:|ctx,tab|knowledge::any(ctx,tab.scope()),render:|ctx,tab,anchor|ctx.knowledge_section(anchor,tab.scope())},
    Panel {title:things::TITLE,place:Place::AfterChapters,anchor:"things",visible:|ctx,tab|things::any(ctx,|time|tab.tells(time)),render:|ctx,tab,anchor|things::section(ctx,|time|tab.tells(time),anchor)},
    Panel {title:whimsy::TITLE,place:Place::AfterChapters,anchor:"moments",visible:|ctx,tab|!ctx.found_moments(tab.scope()).is_empty(),render:|ctx,tab,anchor|ctx.moments_section(anchor,tab.scope())},
];

/// The panels a tab shows at one place, as the guide links to them: an anchor and a title each.
pub(super) fn nav(ctx:&Ctx,tab:&Tab,place:Place)->Vec<minijinja::Value> {
    PANELS.iter().filter(|panel|panel.place==place&&(panel.visible)(ctx,tab)).map(|panel|minijinja::context! {anchor=>tab.anchor_of(panel.anchor),title=>panel.title}).collect()
}

pub(super) fn render(ctx:&Ctx,tab:&Tab,place:Place)->String {
    PANELS.iter().filter(|panel|panel.place==place&&(panel.visible)(ctx,tab)).map(|panel|(panel.render)(ctx,tab,&tab.anchor_of(panel.anchor))).collect()
}
