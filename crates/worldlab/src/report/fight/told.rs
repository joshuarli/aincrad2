//! The narration of a kept fight, reconstructed from its setup and recorded choices.
use a2_analysis::fights;
use a2_battle::Outcome;
use a2_battle_text::{Reading,Source,Viewpoint};
use a2_sim::bridge::FightRecord;
use super::FightLinks;
use super::super::sheets::Ctx;

impl<'a> Ctx<'a> {
    pub(super) fn fight_told(&self,fight:&'a FightRecord,outcome:&Outcome,deferred:bool,title:&str)->String {
        let saved=self.saved;let pack=&saved.battle;
        let links=FightLinks {ctx:self,fight};
        let dossier=self.dossiers.get_or_init(||fights::DossierIndex::new(&saved.world,&saved.content)).dossier(fight);
        let reading=Reading::new(Source {pack,text:&saved.text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
        // The telling itself is the battle crate's own markup: it is written there, beside the narration it lays out.
        let told=if deferred {a2_battle_text::sheet::sheet_deferred(&reading,Viewpoint::Omniscient,&links)} else {a2_battle_text::sheet::sheet(&reading,Viewpoint::Omniscient,&links)};
        super::super::sheets::Blocks::default().heading(title).markup(told).html(self.assets)
    }
}
