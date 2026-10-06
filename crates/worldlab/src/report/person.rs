//! A person's sheet sections, in the order the reader encounters them.
use a2_base::ids::PlayerId;
use super::sheets::{Ctx,Entry,Ref,rank_attrs};
mod facts;
mod identity;
mod lifeline;
mod story;
mod works;
mod expeditions;
mod equipment;
mod belt;
mod pack;
mod whimsy;

struct Section {
    title:&'static str,
    render:fn(&Ctx<'_>,PlayerId,&str)->String,
}

const SECTIONS:&[Section]=&[
    Section {title:"Renown",render:|ctx,id,_|ctx.person_renown(id)},
    Section {title:"Nerve",render:|ctx,id,title|ctx.person_nerve(id,title)},
    Section {title:"Standing",render:|ctx,id,title|ctx.person_facts(id,title)},
    Section {title:"Who they are",render:|ctx,id,title|ctx.person_identity(id,title)},
    Section {title:"Livelihood",render:|ctx,id,_|ctx.livelihood(id)},
    Section {title:"Their company",render:|ctx,id,_|ctx.bands_of(id)},
    Section {title:"People who mattered",render:|ctx,id,_|ctx.ties_of(id)},
    Section {title:"What they knew",render:|ctx,id,_|ctx.knowledge_of(id)},
    Section {title:"Lifeline",render:|ctx,id,title|ctx.person_lifeline(id,title)},
    Section {title:"Journal of firsts",render:|ctx,id,title|ctx.person_whimsy(id,title)},
    Section {title:"Life story",render:|ctx,id,title|ctx.person_story(id,title)},
    Section {title:"Notable works",render:|ctx,id,title|ctx.person_works(id,title)},
    Section {title:"Expeditions",render:|ctx,id,title|ctx.person_expeditions(id,title)},
    Section {title:"Things of note",render:|ctx,id,_|ctx.things_of(id)},
    Section {title:"Equipment",render:|ctx,id,title|ctx.person_equipment(id,title)},
    Section {title:"Belt",render:|ctx,id,title|ctx.person_belt(id,title)},
    Section {title:"Pack",render:|ctx,id,title|ctx.person_pack(id,title)},
];

impl Ctx<'_> {
    pub(super) fn player_sheet(&self,id:PlayerId)->Entry {
        let standing=self.standings.players[id.index()];
        let life_line=self.life_line(&self.saved.world.players[id.index()]);
        let body=SECTIONS.iter().map(|section|(section.render)(self,id,section.title)).collect();
        Entry {kind:"player",eyebrow:"Player".into(),title:self.label(Ref::Player(id)),tip:format!("#{} · {}",standing.rank,life_line.text),body,attrs:rank_attrs(standing.rank)}
    }
}
