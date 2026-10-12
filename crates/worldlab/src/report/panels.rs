//! What a tab holds beyond its front page: each panel belongs to one destination of the guide,
//! which the page opens over the front page when it is asked for.
use super::{monument,work_bouts,whimsy,bands,economy,expedition,knowledge,renown,places,things,ties,works,Tab};
use super::sheets::Ctx;

/// Which list of the guide a destination is in.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum Group {Read,LookUp,Floor}

/// A place the guide leads to: its address, its words and the list it stands in. The guide
/// lists the destinations in this order, and leaves out those a tab has nothing for.
pub(super) struct Destination {pub(super) id:&'static str,pub(super) title:&'static str,pub(super) group:Group}

pub(super) const DESTINATIONS:&[Destination]=&[
    Destination {id:"stories",title:"Stories",group:Group::Read},
    Destination {id:"gazette",title:"Gazette",group:Group::Read},
    Destination {id:"timeline",title:"Timeline",group:Group::Read},
    Destination {id:"moments",title:"Small wonders",group:Group::Read},
    Destination {id:"places",title:"Places",group:Group::Floor},
    Destination {id:"monument",title:monument::TITLE,group:Group::LookUp},
    Destination {id:"companies",title:"Bands and guilds",group:Group::LookUp},
    Destination {id:"economy",title:economy::TITLE,group:Group::LookUp},
    Destination {id:"records",title:"Records",group:Group::LookUp},
    Destination {id:"renown",title:renown::TITLE,group:Group::LookUp},
    Destination {id:"knowledge",title:knowledge::TITLE,group:Group::LookUp},
];

struct Panel {
    /// The destination whose body this panel is, or is part of.
    goes_to:&'static str,
    anchor:&'static str,
    visible:fn(&Ctx<'_>,&Tab)->bool,
    render:fn(&Ctx<'_>,&Tab,&str)->String,
}

// The notable events and expeditions are listed once, on the world tab: a floor holds no list of them.
// A floor's places are drawn on its own tab; the world tab holds none of them.
const PANELS:&[Panel]=&[
    Panel {goes_to:"records",anchor:"work-bouts",visible:|ctx,tab|ctx.saved.world.work.records.iter().any(|record|tab.tells(record.time)),render:|ctx,tab,anchor|ctx.work_bouts_section(anchor,tab.scope())},
    Panel {goes_to:"timeline",anchor:"timeline",visible:|_,_|true,render:|ctx,_,anchor|ctx.timeline_figure(anchor,false)},
    Panel {goes_to:"places",anchor:"places",visible:|ctx,tab|tab.floor.is_some()&&!ctx.saved.content.floors.is_empty(),render:|ctx,_,anchor|ctx.places_section(anchor)},
    Panel {goes_to:"economy",anchor:"economy",visible:|ctx,_|!ctx.economy().is_quiet(),render:|ctx,_,anchor|ctx.economy_section(anchor)},
    Panel {goes_to:"records",anchor:works::Shelf::Events.anchor(),visible:|ctx,tab|tab.floor.is_none()&&works::any(ctx,works::Shelf::Events,|time|tab.tells(time),|id|!tab.claimed(id)),render:|ctx,tab,anchor|works::section(ctx,works::Shelf::Events,|time|tab.tells(time),|id|!tab.claimed(id),anchor)},
    Panel {goes_to:"records",anchor:works::Shelf::Works.anchor(),visible:|ctx,tab|works::any(ctx,works::Shelf::Works,|time|tab.tells(time),|id|!tab.claimed(id)),render:|ctx,tab,anchor|works::section(ctx,works::Shelf::Works,|time|tab.tells(time),|id|!tab.claimed(id),anchor)},
    Panel {goes_to:"records",anchor:"expeditions",visible:|ctx,tab|tab.floor.is_none()&&expedition::any(ctx,|time|tab.tells(time)),render:|ctx,tab,anchor|expedition::section(ctx,|time|tab.tells(time),anchor)},
    Panel {goes_to:"companies",anchor:"groups",visible:|ctx,tab|ties::any(ctx,tab.scope()),render:|ctx,tab,anchor|ctx.groups_section(anchor,tab.scope())},
    Panel {goes_to:"companies",anchor:"bands",visible:|ctx,tab|!ctx.scoped_bands(tab.scope()).is_empty(),render:|ctx,tab,anchor|ctx.bands_section(anchor,tab.scope())},
    Panel {goes_to:"monument",anchor:"monument",visible:|ctx,tab|monument::any(ctx,tab.scope()),render:|ctx,tab,anchor|ctx.monument_section(anchor,tab.scope())},
    Panel {goes_to:"renown",anchor:"renown",visible:|ctx,_|!ctx.saved.content.deeds.is_empty(),render:|ctx,tab,anchor|renown::section(ctx,anchor,tab.scope())},
    Panel {goes_to:"knowledge",anchor:"knowledge",visible:|ctx,tab|knowledge::any(ctx,tab.scope()),render:|ctx,tab,anchor|ctx.knowledge_section(anchor,tab.scope())},
    Panel {goes_to:"records",anchor:"things",visible:|ctx,tab|things::any(ctx,|time|tab.tells(time)),render:|ctx,tab,anchor|things::section(ctx,|time|tab.tells(time),anchor)},
    Panel {goes_to:"moments",anchor:"moments",visible:|ctx,tab|!ctx.found_moments(tab.scope()).is_empty(),render:|ctx,tab,anchor|ctx.moments_section(anchor,tab.scope())},
];

/// The panels of a tab, each with the destination it belongs to, the address of its own
/// section and its markup: in the order the panels are listed here.
pub(super) fn render(ctx:&Ctx,tab:&Tab)->Vec<(&'static str,String,String)> {
    PANELS.iter().filter(|panel|(panel.visible)(ctx,tab)).map(|panel|{
        let anchor=tab.anchor_of(panel.anchor);
        (panel.goes_to,anchor.clone(),(panel.render)(ctx,tab,&anchor))
    }).filter(|(_,_,body)|!body.trim().is_empty()).collect()
}
