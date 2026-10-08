//! The narration of a kept fight, reconstructed from its setup and recorded choices.
use a2_analysis::fights;
use a2_battle::Outcome;
use a2_battle_text::{Reading,Source,Viewpoint};
use a2_sim::bridge::FightRecord;
use super::FightLinks;
use super::super::sheets::Ctx;

impl<'a> Ctx<'a> {
    pub(super) fn fight_told(&self,fight:&'a FightRecord,outcome:&Outcome,deferred:bool,title:&str)->String {
        super::super::timed_fight(|| {
        let saved=self.saved;let pack=&saved.battle;
        let links=FightLinks {ctx:self,fight};
        let dossier=self.dossiers.get_or_init(||fights::DossierIndex::new(&saved.world,&saved.content)).dossier(fight);
        let reading=Reading::new(Source {pack,text:&saved.text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
        // The battle reader prepares the telling; the page's asset set owns its layout.
        let told=if deferred {a2_battle_text::sheet::sheet_deferred_with_templates(&reading,Viewpoint::Omniscient,&links,self.assets)} else {a2_battle_text::sheet::sheet_with_templates(&reading,Viewpoint::Omniscient,&links,self.assets)};
        super::super::sheets::Blocks::default().markup(format!("<h3 class=\"headline\">{}</h3>{told}",super::super::escape(title))).html(self.assets)
        })
    }
}
