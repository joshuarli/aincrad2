//! The people who entered a kept fight, with their preparation and old wounds.
use std::fmt::Write;
use a2_analysis::{history,scales,told::Rule};
use a2_content::runtime::ScaleName;
use a2_sim::bridge::FightRecord;
use super::hp_bar;
use super::super::{escape,readable,codex::{Term,Word},sheets::{Ctx,Facts,Ref}};

impl Ctx<'_> {
    pub(super) fn fight_roster(&self,fight:&FightRecord,outcome:&a2_battle::Outcome,title:&str)->String {
        let saved=self.saved;let pack=&saved.battle;
        let mut body=String::new();
        write!(body,"<h3>{title}</h3><ul class=\"roster\">").expect("string write");
        let strength=saved.text.term(a2_battle_text::pack::TermKind::Gauge,u16::from(pack.core.vitality.0)).map_or("vitality",|term|term.text.as_str());
        for (player,combatant) in fight.players.iter().zip(&fight.setup.combatants) {
            let share=|gauge|combatant.start_shares.iter().find(|(known,_)|*known==gauge).map_or(1000,|(_,share)|*share);
            let wounds=combatant.injuries.iter().map(|injury|{
                let part=self.mention(Rule::Part {body:combatant.body,part:injury.part});
                match injury.wound {Some(wound)=>format!("{} on the {part}",self.mention(Rule::Wound(wound))),None=>format!("the {part} gone")}
            }).collect::<Vec<_>>();
            let draughts=combatant.consumables.iter().map(|(_,count)|u32::from(*count)).sum::<u32>();
            // The way of fighting their own sheet gave them when this fight began.
            let mut facts=Facts::default().add("Fights as",escape(&readable(&pack.doctrines[combatant.doctrine.index()].name)));
            if let Some(opening)=&fight.setup.opening {
                facts=facts.add("Approach",opening.approaches[0].words());
                let in_hand=combatant.equipment.iter().filter(|piece|matches!(pack.equipment[piece.equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_))).map(|piece|self.mention(Rule::Equipment(piece.equipment))).collect::<Vec<_>>();
                if !in_hand.is_empty() {facts=facts.add("In hand",in_hand.join(" · "));}
            }
            if draughts>0 {facts=facts.add(self.mention_as(Word::Draughts,"Draughts"),draughts).add(self.mention_as(Word::DrinkBelow,"Drinks"),format!("below {}",scales::percent(i64::from(combatant.potion_below))));}
            facts=facts.add(self.mention_as(Word::LeaveBelow,"Leaves"),format!("below {}",scales::percent(i64::from(combatant.retreat_below))));
            if !wounds.is_empty() {facts=facts.add(self.mention_as(Word::OldWounds,"Old wounds"),wounds.join(" · "));}
            if let Some(stress)=pack.core.stress {let entered_stress=combatant.start_shares.iter().find(|(gauge,_)|*gauge==stress).map_or(0,|(_,value)|u16::try_from(*value).unwrap_or(0)/10);facts=facts.add("Nerve on entering",super::super::nerve::bar(entered_stress,"On entering"));if let Some(carry)=outcome.carryover.iter().find(|carry|carry.actor==combatant.id)&&let Some((_,after))=carry.gauges.iter().find(|(gauge,_)|*gauge==stress) {facts=facts.add("Nerve after",super::super::nerve::bar(u16::try_from(*after).unwrap_or(0),"After fight"));}}
            let entered=share(pack.core.vitality);
            // How sound they went in is said as health is between fights, which is where it was left.
            let health=self.reading(self.scale(ScaleName::HealthBetweenFights).read(entered),&format!("{}'s {strength} on entering",history::player_name(&saved.world,&saved.content,*player)));
            // A status someone enters in is there because of a condition they carried to the fight.
            let carried=combatant.start_statuses.iter().map(|(status,stacks)|{
                let condition=saved.world.links.conditions.iter().position(|mirrored|*mirrored==Some(*status)).map(|index|&saved.content.conditions[index]);
                let grade=if condition.is_some_and(|condition|condition.graded) {format!(" {}",scales::numeral(*stacks))} else {String::new()};
                format!("enters {}{grade}{}",self.mention(Rule::Status(*status)),condition.map_or(String::new(),|condition|format!(" from {}",self.mention(Term::Condition(condition.id)))))
            }).collect::<Vec<_>>();
            let carried=if carried.is_empty() {String::new()} else {format!("<span class=\"meta carried\">{}</span>",carried.join(" · "))};
            write!(body,"<li><details class=\"fighter\"><summary><span class=\"who\">{}</span>{}<span class=\"hpn\">{}: {health}</span>{carried}</summary>{}</details></li>",
                self.mention(Ref::Player(*player)),hp_bar(entered,entered,1000,"Strength on entering"),self.mention_as(Rule::Gauge(pack.core.vitality),strength),facts.html(self.assets,"compact")).expect("string write");
        }
        body.push_str("</ul>");
        body
    }
}
