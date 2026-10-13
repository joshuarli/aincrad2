//! The dish or catch a kept cooking or fishing bout was for, named as the page names it. The records ledger tallies the bouts.
use a2_sim::bridge::work::Subject;
use super::{assets::escape_into,sheets::{Ctx,Ref}};

impl Ctx<'_> {
    /// The dish or fish, as a mention of the thing where it is a thing.
    pub(super) fn work_subject(&self,subject:Subject)->String {
        let content=&self.saved.content;
        match subject {
            Subject::Fish(kind)=>self.mention(Ref::Kind(kind)),
            Subject::Game(game)=>{let mut text=String::new();escape_into(&mut text,&content.game[game.index()].name).expect("a string takes text");text},
            Subject::Recipe(id)=>{
                let recipe=&content.recipes[id.index()];
                let name=self.work_subject_name(subject);
                match recipe.makes {
                    a2_content::Made::Item(kind)=>self.mention_as(Ref::Kind(kind),&name),
                    _=>{let mut text=String::new();escape_into(&mut text,&name).expect("a string takes text");text},
                }
            },
        }
    }

    fn work_subject_name(&self,subject:Subject)->String {
        match subject {
            Subject::Recipe(id)=>self.saved.content.recipes[id.index()].name.replace('-'," "),
            Subject::Fish(kind)=>self.saved.content.items[kind.index()].name.clone(),
            Subject::Game(game)=>self.saved.content.game[game.index()].name.clone(),
        }
    }
}
