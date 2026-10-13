//! The log of a kept fight, reconstructed from its setup and recorded choices.
use a2_battle_text::{sheet::Overview,Reading,Viewpoint};
use a2_sim::bridge::FightRecord;
use super::FightLinks;
use super::super::sheets::Ctx;

impl<'a> Ctx<'a> {
    /// The fight told in rounds, and the same moves as one overview.
    pub(super) fn fight_told(&self,fight:&'a FightRecord,reading:&Reading<'_>,deferred:bool)->(String,Overview) {
        super::super::timed_fight(|| {
            let links=FightLinks {ctx:self,fight};
            // The battle reader prepares the telling; the page's asset set owns its layout.
            let told=if deferred {a2_battle_text::sheet::rounds_deferred_with_templates(reading,Viewpoint::Omniscient,&links,self.assets)} else {a2_battle_text::sheet::rounds_with_templates(reading,Viewpoint::Omniscient,&links,self.assets)};
            (format!("<div class=\"told\" data-battle-sheet>{}</div>",told.rounds),told.overview)
        })
    }
}
