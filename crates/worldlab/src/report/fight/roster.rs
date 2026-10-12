//! The fighters of a kept fight, a column a side: how each went in, how each came out, what
//! each did and what was done to each.
use minijinja::{context,Value};
use a2_analysis::{scales,told::Rule};
use a2_sim::bridge::FightRecord;
use super::super::{assets::html,codex::{Term,Word},sheets::{Ctx,Facts,Ref}};
use super::summary::reward_loot;

impl<'a> Ctx<'a> {
    pub(super) fn fight_roster(&self,fight:&'a FightRecord,outcome:&a2_battle::Outcome,reading:&a2_battle_text::Reading<'_>)->String {
        let saved=self.saved;let pack=&saved.battle;
        let tallies=self.fighter_tallies(fight,outcome,reading);
        // Sides in the order their first fighter entered, so the party's column comes first.
        let mut sides:Vec<(a2_battle::SideId,Vec<Value>)>=Vec::new();
        // Monsters enter a fight without a world player; they are listed by their species.
        // Script definitions can name arrivals that never occurred. The outcome keeps
        // every actual entrant, including a summoned guard and those who later died.
        for carry in &outcome.carryover {
            let combatant=a2_analysis::fights::entrants(fight).find(|combatant|combatant.id==carry.actor).expect("every actual entrant has a setup definition");
            let player=fight.players.get(usize::from(combatant.id.0)).copied();
            // An injury with no wound kind is a part's state, which is not always that it is gone.
            let mut wounds:Vec<(String,u32)>=Vec::new();
            for injury in &combatant.injuries {
                // A part sound again but still carrying damage is not an old wound; only a made part stands for a loss.
                if injury.wound.is_none()&&injury.prosthetic.is_none()&&injury.condition==a2_battle::Condition::Sound {continue;}
                let part=self.mention(Rule::Part {body:combatant.body,part:injury.part});
                let said=match (injury.wound,injury.condition) {
                    (Some(wound),_)=>format!("{} on the {part}",self.mention(Rule::Wound(wound))),
                    (None,a2_battle::Condition::Gone)=>self.say_plain("roster-the-gone",&[("{part}",(part).to_string())]),
                    (None,a2_battle::Condition::Crippled)=>self.say_plain("roster-the-crippled",&[("{part}",(part).to_string())]),
                    (None,a2_battle::Condition::Wounded)=>self.say_plain("roster-the-hurt",&[("{part}",(part).to_string())]),
                    (None,a2_battle::Condition::Sound)=>self.say_plain("roster-the-made-good",&[("{part}",(part).to_string())]),
                };
                match wounds.iter_mut().find(|(known,_)|*known==said) {Some(entry)=>entry.1+=1,None=>wounds.push((said,1))}
            }
            let wounds=wounds.into_iter().map(|(said,count)|if count>1 {format!("{said} ×{count}")} else {said}).collect::<Vec<_>>();
            let draughts=combatant.consumables.iter().map(|(_,count)|u32::from(*count)).sum::<u32>();
            // The way of fighting their own sheet gave them when this fight began.
            let mut facts=Facts::default().add("Fights as",self.mention(Term::Doctrine(combatant.doctrine)));
            if let Some(opening)=&fight.setup.opening {
                if let Some(approach)=opening.approaches.get(combatant.side.index()) {facts=facts.add("Approach",self.mention(Term::Approach(*approach)));}
                let in_hand=combatant.equipment.iter().filter(|piece|matches!(pack.equipment[piece.equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_))).map(|piece|self.mention(Rule::Equipment(piece.equipment))).collect::<Vec<_>>();
                if !in_hand.is_empty() {facts=facts.add("In hand",in_hand.join(" · "));}
            }
            // The rest of the kit: armour and other gear worn, and the draughts carried, each by name.
            let worn=combatant.equipment.iter().filter(|piece|!matches!(pack.equipment[piece.equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_))).map(|piece|self.mention(Rule::Equipment(piece.equipment))).collect::<Vec<_>>();
            if !worn.is_empty() {facts=facts.add("Worn",worn.join(" · "));}
            if draughts>0 {
                let carried=combatant.consumables.iter().filter(|(_,count)|*count>0).map(|(item,count)|format!("{}{}",self.mention(Term::Consumable(*item)),if *count>1 {format!(" ×{count}")} else {String::new()})).collect::<Vec<_>>().join(" · ");
                facts=facts.add(self.mention_as(Word::Draughts,"Draughts"),carried);
            }
            // A status someone enters in is there because of a condition they carried to the fight.
            let carried=combatant.start_statuses.iter().map(|(status,stacks)|{
                let condition=saved.world.links.conditions.iter().position(|mirrored|*mirrored==Some(*status)).map(|index|&saved.content.conditions[index]);
                let grade=if condition.is_some_and(|condition|condition.graded) {format!(" {}",scales::numeral(*stacks))} else {String::new()};
                format!("{}{grade}{}",self.mention(Rule::Status(*status)),condition.map_or(String::new(),|condition|format!(" from {}",self.mention(Term::Condition(condition.id)))))
            }).collect::<Vec<_>>();
            if !carried.is_empty() {facts=facts.add("Entered with",carried.join(" · "));}
            if !wounds.is_empty() {facts=facts.add(self.mention_as(Word::OldWounds,"Old wounds"),wounds.join(" · "));}
            // What a party member took from the fight: experience, col, and the loot they carried home.
            let earned=player.and_then(|player|fight.rewards.iter().find(|reward|reward.player==player)).map(|reward|context! {xp=>reward.xp,col=>reward.col,loot=>reward.loot.iter().map(|loot|html(reward_loot(self,loot))).collect::<Vec<_>>()});
            let tally=tallies.iter().find(|(actor,_)|*actor==combatant.id).map(|(_,tally)|tally.clone()).expect("every combatant is tallied");
            let fighter=context! {..tally,..context! {facts=>facts.rows(),earned}};
            match sides.iter_mut().find(|(side,_)|*side==combatant.side) {
                Some((_,fighters))=>fighters.push(fighter),
                None=>sides.push((combatant.side,vec![fighter])),
            }
        }
        let sides:Vec<_>=sides.into_iter().map(|(_,fighters)|context!{fighters}).collect();
        let word=|target:Ref,label:&str|html(self.mention_as(target,label));
        self.assets.render("fight-roster.html",context! {
            sides,
            words=>context! {
                vitality=>word(Rule::Gauge(pack.core.vitality).into(),"Vitality"),last_blow=>word(Word::LastBlow.into(),"last blow"),
                dealt=>word(Word::DamageDealt.into(),"Dealt"),taken=>word(Word::DamageTaken.into(),"Taken"),kills=>word(Word::Kills.into(),"Kills"),
                struck=>"Landed",wounds=>"Wounds taken",statuses=>"Statuses put on them",
            },
        })
    }
}
