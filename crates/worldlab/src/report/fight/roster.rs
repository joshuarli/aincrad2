//! The fighters of a kept fight as cards, the party's column beside the enemies': how each
//! went in, how each came out, what each did and what was done to each.
use minijinja::{context,Value};
use a2_analysis::{scales,told::Rule};
use a2_sim::bridge::FightRecord;
use super::super::{assets::html,codex::{Term,Word},escape,grouped,sheets::{Ctx,Ref}};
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
            // Wounds a fighter went in with are told once, in the log's opening; the card keeps what they came to.
            let is_weapon=|equipment:a2_battle::EquipmentId|matches!(pack.equipment[equipment.index()].kind,a2_battle::pack::EquipKind::Weapon(_));
            let carried_gear=combatant.equipment.iter().filter(|piece|is_weapon(piece.equipment)).chain(combatant.equipment.iter().filter(|piece|!is_weapon(piece.equipment))).map(|piece|{
                // A piece the world holds is that item, by its own name and rarity; any other is the battle's name for it.
                match a2_analysis::fights::entity(&saved.world,fight,a2_battle_text::Mention::Equipment {equipment:piece.equipment,provenance:piece.provenance}).map(Ref::from) {
                    // Named as the telling names it: the kind's own name, as the item's card in the dossier gives it.
                    Some(item @ Ref::Gear(id))=>self.mention_as(item,&saved.content.items[saved.world.items[id.index()].kind.index()].name.to_lowercase()),
                    _=>self.mention(Rule::Equipment(piece.equipment)),
                }
            });
            // The draughts carried, each by name and how many.
            let draughts=combatant.consumables.iter().filter(|(_,count)|*count>0).map(|(item,count)|format!("{}{}",self.mention(Term::Consumable(*item)),if *count>1 {format!(" ×{count}")} else {String::new()}));
            let gear:Vec<Value>=carried_gear.chain(draughts).map(html).collect();
            // A status someone enters in is there because of a condition they carried to the fight.
            let entered=combatant.start_statuses.iter().map(|(status,stacks)|{
                let condition=saved.world.links.conditions.iter().position(|mirrored|*mirrored==Some(*status)).map(|index|&saved.content.conditions[index]);
                let grade=if condition.is_some_and(|condition|condition.graded) {format!(" {}",scales::numeral(*stacks))} else {String::new()};
                // A status that only repeats the condition it came from ("hungry, from Hungry") is said once.
                let label=self.term_label(Term::Rule(Rule::Status(*status))).to_lowercase();
                let repeats=|title:&str|{let title=title.to_lowercase();label==title||label==format!("guild {title}")};
                format!("{}{grade}{}",self.mention(Rule::Status(*status)),condition.filter(|condition|!repeats(&condition.title)).map_or(String::new(),|condition|format!(", from {}",self.mention(Term::Condition(condition.id)))))
            }).collect::<Vec<_>>().join("; ");
            // What a party member took from the fight: col, and the loot they carried home.
            let reward=player.and_then(|player|fight.rewards.iter().find(|reward|reward.player==player));
            // The piece the last blow won is the facts' to name, not the card's.
            let prized=tallies.iter().find(|(actor,_)|*actor==combatant.id).is_some_and(|(_,tally)|tally.get_attr("last_blow").is_ok_and(|held|held.is_true()));
            let earned=reward.map(|reward|context! {col=>grouped(u64::from(reward.col)),loot=>reward.loot.iter().filter(|loot|!(prized&&matches!(loot,a2_sim::bridge::FightLoot::Unique {..}))).map(|loot|html(reward_loot(self,loot))).collect::<Vec<_>>()});
            // A person is told by what they do for a living; a creature by nothing but its name.
            let role=player.and_then(|player|saved.world.players[player.index()].mind.career).map(|held|escape(&self.term_label(Term::Career(held)).to_lowercase()));
            let tally=tallies.iter().find(|(actor,_)|*actor==combatant.id).map(|(_,tally)|tally.clone()).expect("every combatant is tallied");
            let fell=carry.status==a2_battle::LifeState::Dead;
            let fighter=context! {..tally,..context! {role,gear,entered=>html(entered),earned,foe=>player.is_none(),fell,fled=>carry.status==a2_battle::LifeState::Fled,yielded=>carry.status==a2_battle::LifeState::Surrendered}};
            match sides.iter_mut().find(|(side,_)|*side==combatant.side) {
                Some((_,fighters))=>fighters.push(fighter),
                None=>sides.push((combatant.side,vec![fighter])),
            }
        }
        // A party too big for one column of cards is set two to a row, so the sheet is not as long as the party is large.
        let spread=sides.iter().any(|(_,fighters)|fighters.len()>=4);
        let sides:Vec<_>=sides.into_iter().map(|(_,fighters)|context!{fighters}).collect();
        let word=|target:Ref,label:&str|html(self.mention_as(target,label));
        self.assets.render("fight-roster.html",context! {
            sides,spread,
            words=>context! {
                vitality=>word(Rule::Gauge(pack.core.vitality).into(),"Vitality"),nerve=>word(Rule::Gauge(pack.core.morale.expect("a pack that tracks nerve names its gauge")).into(),"Nerve"),
                last_blow=>word(Word::LastBlow.into(),"last blow"),dealt=>word(Word::DamageDealt.into(),"Dealt"),kills=>word(Word::Kills.into(),"Kills"),
            },
        })
    }
}
