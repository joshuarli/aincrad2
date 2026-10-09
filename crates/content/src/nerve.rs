//! Authored nerve thresholds, causes, and permanent crossing outcomes.
use a2_base::ids::*;
use a2_base::Permille;
use serde::{Serialize,Deserialize};
use crate::stats::{ModifierDef,StressCauseName};
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct StressCauseDef {pub id:StressCauseId,pub name:String,pub title:String}
spelled!(NerveEffect {BadNight=>"bad-night",Snap=>"snap",OffFood=>"off-food",ShakingHand=>"shaking-hand",Quarrel=>"quarrel",Drink=>"drink",LetDown=>"let-down",Dreams=>"dreams",Fear=>"fear",Gamble=>"gamble",WalkOut=>"walk-out",Accuse=>"accuse",LoseSkill=>"lose-skill",Cling=>"cling",Solitary=>"solitary",Strike=>"strike",Collapse=>"collapse",NeverDungeon=>"never-dungeon",Wander=>"wander",Cold=>"cold",Hold=>"hold"});
spelled!(NerveNeed {Any=>"any",Company=>"company",Warm=>"warm",Purse=>"purse",Tavern=>"tavern",Exit=>"exit",Owed=>"owed",Party=>"party",Skill=>"skill",HardHeart=>"hard-heart",Wild=>"wild"});
spelled!(NerveFightEffect {Freeze=>"freeze",Run=>"run",Berserk=>"berserk",Drop=>"drop"});
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct NerveEntryDef {pub persistent:bool,pub id:NerveEntryId,pub fight:Option<NerveFightEffect>,pub name:String,pub title:String,pub level:u8,pub held:bool,pub weight:u16,pub need:NerveNeed,pub effect:NerveEffect,pub mark:TraitId,pub amount:u16,pub days:u8,pub relation:Option<RelRuleId>,pub leans:Vec<(TraitId,i16)>}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct NerveLevelDef {pub at:u16,pub title:String,pub modifiers:Vec<ModifierDef>}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct NerveRules {pub support_fatigue:u16,pub gain_share:Permille,pub levels:Vec<NerveLevelDef>,pub shaken_morale:u16,pub hold_odds:u16,pub resolve_step:u16,pub reprieve_minutes:u16,pub comfort_eases:u16,pub bath_share:u16,pub drink_return:u16,pub confide_eases:u16,pub wake_cost:u16,pub confide_days:u8,pub trust_from:i16,pub witness_strain:u16,pub quiet_eases:u16,pub camp_eases:u16,}
impl Default for NerveRules {fn default()->Self {Self {support_fatigue:0,gain_share:Permille::ONE,levels:Vec::new(),shaken_morale:0,hold_odds:0,resolve_step:0,reprieve_minutes:0,comfort_eases:0,bath_share:0,drink_return:0,confide_eases:0,wake_cost:0,confide_days:0,trust_from:0,witness_strain:0,quiet_eases:0,camp_eases:0}}}
impl crate::Content {
    pub fn stress_cause(&self,name:StressCauseName)->Option<StressCauseId> {self.stress_causes.iter().find(|row|row.name==name.name()).map(|row|row.id)}
}
