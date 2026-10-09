//! An attempt on a floor boss. The fight is a fight like any other, resolved by the
//! battle engine through the same path as every encounter; this module is the world's
//! part of it: what the group goes in believing, what the boss still has left from
//! earlier attempts, and what follows from how it ends.
use crate::receipt::Receipt;
use a2_content::runtime::*;
use a2_base::ids::*;
use a2_base::{Permille,SimTime};
use a2_base::fixed::mul_div;
use a2_battle::pack::BossBridge;
use a2_battle::{ActorId,Arena,Build,CombatantSetup,Equipped,KnowledgeFact,Limits,Objective,Outcome,Placement,Provenance,Setup,SideSetup,Subject};
use a2_protocol::{Reason,ReasonRef};
use crate::bridge::{FightLoot,MONSTERS,PARTY,confidence_byte};
use crate::combat::Met;
use crate::state::*;
use crate::World;

/// Structural bounds on a boss fight: it is the longest fight a floor has, and still ends
/// far inside these.
const LIMITS:Limits=Limits {max_events:160_000,max_ticks:16_000};

impl World {
    fn boss_mapping(&self,boss:BossId)->&BossBridge {
        let index=self.links.bosses[boss.index()].expect("every world boss has a battle counterpart");
        &self.bridge().bosses[usize::from(index)]
    }

    /// What a group goes in believing about each phase, as `(phase, pattern, confidence)`:
    /// the plan a raid agreed on when it formed, or else what its surest member believes.
    /// A phase nobody believes anything about is absent.
    pub(crate) fn boss_preparation(&self,boss:BossId,members:&[PlayerId])->Vec<(u16,i32,Permille)> {
        let raid=members.first().and_then(|id|self.players[id.index()].raid).filter(|raid|self.raids[raid.index()].active);
        if let Some(raid)=raid {return self.raids[raid.index()].prepared.clone();}
        let Some(kind)=self.content.runtime.fact(FactName::BossPattern) else {return Vec::new();};
        (0..self.content.bosses[boss.index()].phases.len()).filter_map(|phase| {
            let number=u16::try_from(phase+1).expect("phase fits");
            members.iter().flat_map(|&member|self.players[member.index()].beliefs.iter().map(move |belief|(member,belief)))
                .filter(|(_,belief)|belief.key.kind==kind&&belief.key.a==u32::from(boss.0)&&belief.key.b==u32::from(number))
                .max_by_key(|(member,belief)|(belief.confidence,std::cmp::Reverse(*member))).map(|(_,belief)|(number,belief.value,belief.confidence))
        }).collect()
    }

    /// The fight for an attempt: the living group in id order with what they believe of
    /// each phase as knowledge of its techniques, then the boss with whatever earlier
    /// attempts left of it, and the script that carries it through its phases.
    pub fn boss_setup(&self,party:&[PlayerId],boss:BossId,episode:EpisodeId,index:u16)->Setup {
        let (pack,mapping,authored)=(&self.battle,self.boss_mapping(boss),&self.content.bosses[boss.index()]);
        // Believing a phase follows a pattern is knowing the look of the techniques that pattern is made of.
        let mut briefing:Vec<KnowledgeFact>=Vec::new();
        if let Some(signature)=pack.core.signature {
            for (_,pattern,confidence) in self.boss_preparation(boss,party) {
                let Some(pattern)=u16::try_from(pattern).ok().map(PatternId) else {continue;};
                let Some(&(_,tag))=self.links.boss_patterns[boss.index()].iter().find(|(known,_)|*known==pattern) else {continue;};
                let confidence=confidence_byte(i32::from(confidence.get()));
                for (ability,def) in pack.abilities.iter().enumerate() {
                    if !def.tags.contains(&tag)||!def.telegraph.iter().any(|cue|cue.specificity>=2) {continue;}
                    let subject=Subject::Ability(a2_battle::AbilityId(u16::try_from(ability).expect("abilities fit")));
                    match briefing.iter_mut().find(|fact|fact.subject==subject) {
                        Some(fact)=>fact.confidence=fact.confidence.max(confidence),
                        None=>briefing.push(KnowledgeFact {key:signature,subject,value:1,confidence,provenance:Provenance::Briefed,last_confirmed:0}),
                    }
                }
            }
        }
        let leader=party.first().and_then(|id|{let player=&self.players[id.index()];player.raid.filter(|raid|self.raids[raid.index()].active).map(|raid|self.raids[raid.index()].leader).or(player.party.filter(|group|self.parties[group.index()].active).map(|group|self.parties[group.index()].leader))});
        let mut combatants:Vec<CombatantSetup>=party.iter().enumerate().map(|(slot,&id)|{
            let mut combatant=self.combatant(id,ActorId(u16::try_from(slot).expect("party fits")),party.len()>1&&leader==Some(id),&[]);
            combatant.knowledge.extend(briefing.iter().copied());
            combatant
        }).collect();
        let lord=ActorId(u16::try_from(party.len()).expect("raid fits"));
        let species=&pack.species[mapping.species.index()];
        // What earlier attempts took from it is still gone until it has had time to recover.
        let total:u32=authored.phases.iter().map(|phase|phase.hp).sum();
        let share=i32::try_from(mul_div(i64::from(self.bosses[boss.index()].hp.min(total)),1000,i64::from(total.max(1)))).expect("share fits").clamp(0,1000);
        combatants.push(CombatantSetup {order_scope:a2_battle::OrderScope::Side,orders:Vec::new(),company:None,id:lord,side:MONSTERS,species:mapping.species,body:species.body,attributes:Vec::new(),build:Build::default(),
            equipment:if self.bosses[boss.index()].equipment_kept {self.bosses[boss.index()].gear.clone()} else {species.loadout.iter().map(|&equipment|{let def=&pack.equipment[equipment.index()];Equipped {visor_open:false,part:None,slot:def.slot,equipment,integrity:def.integrity,quality:1000,provenance:0}}).collect()},
            consumables:Vec::new(),qualities:Vec::new(),injuries:self.bosses[boss.index()].injuries.clone(),start_shares:vec![(pack.core.vitality,share)],start_gauges:Vec::new(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,doctrine:mapping.phases[0].doctrine,
            placement:Placement::default(),leader:species.commander,retreat_below:0,potion_below:0});
        let state=&self.bosses[boss.index()];
        let current=usize::from(state.phase).min(mapping.phases.len()-1);
        if state.equipment_kept {combatants[party.len()].doctrine=mapping.phases[current].doctrine;combatants[party.len()].start_statuses=mapping.phases.iter().take(current+1).filter_map(|phase|phase.status.map(|status|(status,1))).collect();}
        for (index,guard) in state.guards.iter().enumerate() {let mut guard=guard.clone();guard.id=ActorId(lord.0+1+index as u16);combatants.push(guard);}
        let mut script=mapping.script(pack,lord,MONSTERS,lord.0+1+state.guards.len() as u16,party.len());
        // Previous phase transitions and reinforcements persist; corpses do not start new forms.
        let threshold=|predicate:&a2_battle::expr::Predicate|match predicate {
            a2_battle::expr::Predicate::Cmp(_,a2_battle::expr::Op::Lt,a2_battle::expr::Quantity::Const(below))=>Some(*below),
            a2_battle::expr::Predicate::And(parts)=>parts.iter().find_map(|predicate|match predicate {a2_battle::expr::Predicate::Cmp(_,a2_battle::expr::Op::Lt,a2_battle::expr::Quantity::Const(below))=>Some(*below),_=>None}),_=>None,
        };
        script.retain(|step|state.hp>0&&!(state.equipment_kept&&matches!(&step.when,a2_battle::setup::ScriptWhen::Once(_,predicate) if threshold(predicate).is_some_and(|below|mapping.phases.iter().position(|phase|phase.below==below).is_some_and(|phase|phase<=current)))));
        let mut next=lord.0+1+state.guards.len() as u16;for step in &mut script {if let a2_battle::setup::ScriptAction::Spawn(actor)=&mut step.action {actor.id=ActorId(next);next+=1;}}
        Setup { opening: None,seed:a2_base::rng::stream_key(self.seed,crate::rng::RngTag::BattleSeed as u64,u64::from(episode.0),u64::from(index)),limits:LIMITS,arena:Arena {zones:Vec::new(),bands:1},
            sides:vec![SideSetup {id:PARTY,objective:Objective::Kill,orders:self.harvest_orders(party,a2_content::Origin::BossPart(boss),species.body)},SideSetup {id:MONSTERS,objective:Objective::Kill,orders:Vec::new()}],combatants,script}
    }

    pub(crate) fn validate_boss_carry(&self)->Result<(),String> {
        if self.bosses.len()!=self.content.bosses.len() {return Err("boss carry roster differs from content".into());}
        for (index,state) in self.bosses.iter().enumerate() {
            let id=BossId(index as u16);let authored=&self.content.bosses[index];
            // The world pack may author a boss with no phases; it stands at phase 0, the only one it has.
            if state.hp>authored.phases.iter().map(|phase|phase.hp).sum()||usize::from(state.phase)>=authored.phases.len().max(1)||state.killer.is_some_and(|id|id.index()>=self.players.len()) {return Err("invalid boss vitality, phase or killer".into());}
            let Some(mapping)=self.links.bosses.get(index).copied().flatten() else {
                if state.equipment_kept||!state.injuries.is_empty()||!state.gear.is_empty()||!state.guards.is_empty()||!state.extracted.is_empty()||state.killer.is_some() {return Err("unmapped boss retains battle carry".into());}
                continue;
            };
            let body=&self.battle.bodies[self.battle.species[self.bridge().bosses[usize::from(mapping)].species.index()].body.index()];
            if state.extracted.iter().any(|part|part.index()>=body.parts.len())||state.extracted.iter().enumerate().any(|(i,part)|state.extracted[..i].contains(part)) {return Err("invalid extracted boss instance".into());}
            if state.equipment_kept {let setup=self.boss_setup(&[],id,EpisodeId(0),0);setup.validate(&self.battle).map_err(|error|format!("boss carry: {error}"))?;}
        }Ok(())
    }

    /// The belief a fight proved wrong, if the group went in with a plan for a phase it
    /// reached and that phase was something else: `(fact, what was believed, whose plan)`.
    /// Having no plan for a phase is ignorance, not misinformation.
    pub(crate) fn misleading_briefing(&self,boss:BossId,party:&[PlayerId],outcome:&Outcome)->Option<(FactKey,i32,PlayerId)> {
        let kind=self.content.runtime.fact(FactName::BossPattern)?;
        let actor=outcome.carryover.get(party.len())?.actor;
        let planner=party.first().and_then(|id|self.players[id.index()].raid).filter(|raid|self.raids[raid.index()].active).map(|raid|self.raids[raid.index()].leader).or(party.first().copied())?;
        self.boss_preparation(boss,party).into_iter().filter(|(phase,_,_)|self.boss_mapping(boss).phases.get(usize::from(*phase).saturating_sub(1)).is_some_and(|phase|outcome.phases.iter().any(|entered|entered.actor==actor&&entered.doctrine==phase.doctrine&&entered.observers.iter().any(|actor|actor.index()<party.len()))))
            .find(|(phase,believed,_)|*believed!=i32::from(self.content.bosses[boss.index()].phases[usize::from(*phase)-1].pattern.0))
            .map(|(phase,believed,_)|(FactKey {kind,a:u32::from(boss.0),b:u32::from(phase)},believed,planner))
    }

    /// One attempt on the boss of the room the group stands in.
    pub(crate) fn attempt_boss(&mut self,id:PlayerId,episode:EpisodeId) {
        let location=self.players[id.index()].body.location;
        let boss=self.content.bosses.iter().filter(|boss|!self.content.is_retired(boss.id)).find(|boss|boss.location==location).expect("boss validated").clone();
        assert!(self.bosses[boss.id.index()].fallen.is_none(),"a fallen boss is not fought again");
        let members=self.living_members(&self.group_members(id));
        let raid=self.players[id.index()].raid.filter(|raid|self.raids[raid.index()].active);
        let prepared=self.boss_preparation(boss.id,&members);
        let fact=self.content.runtime.fact(FactName::BossPattern);
        let attempt=self.record_with_decision(Receipt::BossAttempt {raiders:members.iter().copied().collect(),boss:boss.id},location,id);
        let fight=FightId(self.fight_count);
        let engaged=self.engage(&members,location,Met::Boss(boss.id),episode,0,Some(attempt));
        // The fight is waiting on someone's choice: nothing has happened yet, and whoever
        // is trying this episode will throw the attempt away and ask.
        let Some(outcome)=engaged.outcome else {return;};
        self.tallies.note(crate::instrumentation::Stage::BossAttempt,Some(boss.id),Ok(()));
        let party=engaged.party;
        let lord=&outcome.carryover[party.len()];
        let reached=self.boss_mapping(boss.id).phases.iter().enumerate().filter(|(_,phase)|outcome.phases.iter().any(|entered|entered.actor==lord.actor&&entered.doctrine==phase.doctrine)).map(|(index,_)|index).max().unwrap_or(0);
        self.bosses[boss.id.index()].phase=self.bosses[boss.id.index()].phase.max(u16::try_from(reached).expect("phase fits"));
        // Each phase the fight got to is now something everyone who lived has seen; where the
        // plan said otherwise, or nothing, it came as a surprise.
        for (phase,authored) in boss.phases.iter().enumerate() {
            let doctrine=self.boss_mapping(boss.id).phases[phase].doctrine;
            let witnesses:Vec<_>=outcome.phases.iter().filter(|entered|entered.actor==lord.actor&&entered.doctrine==doctrine).flat_map(|entered|entered.observers.iter()).filter_map(|actor|party.get(actor.index()).copied()).collect();
            if witnesses.is_empty() {continue;}
            let number=u16::try_from(phase+1).expect("phase fits");
            let preparation=prepared.iter().find(|(known,_,_)|*known==number);
            if preparation.map(|(_,pattern,_)|*pattern)!=Some(i32::from(authored.pattern.0)) {
                // The plan that was wrong, and how sure of it they were: nothing where the pack has no such fact, and no confidence where nobody had a plan.
                let plan=fact.map(|kind|FactKey {kind,a:u32::from(boss.id.0),b:u32::from(number)});
                let confidence=plan.map(|_|preparation.map_or(0,|(_,_,confidence)|i32::from(confidence.get())));
                self.record_with_causes(Receipt::BossSurprise {raiders:members.iter().copied().collect(),phase:i32::from(number),plan:(plan).map(|value|value),confidence},location,Some(Vec::new()),vec![Reason {reference:ReasonRef::Event(attempt),weight:1000}],None);
            }
            if let Some(kind)=fact {
                for member in self.living_members(&witnesses) {
                    self.learn_with_causes(member,Belief {origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(boss.id.0),b:u32::from(number)},value:i32::from(authored.pattern.0),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[attempt]);
                }
            }
        }
        // What the fight took from the boss stays taken until it resets.
        let total:u32=boss.phases.iter().map(|phase|phase.hp).sum();
        self.bosses[boss.id.index()].hp=if lord.alive {u32::try_from(mul_div(i64::from(lord.vitality.max(0)),i64::from(total),i64::from(lord.vitality_max.max(1)))).expect("boss hp fits").clamp(1,total)}else{0};
        self.bosses[boss.id.index()].injuries=lord.injuries.clone();
        self.bosses[boss.id.index()].gear=lord.equipment.clone();self.bosses[boss.id.index()].equipment_kept=true;
        let mut guards=Vec::new();
        for carry in outcome.carryover.iter().skip(party.len()+1).filter(|carry|matches!(carry.status,a2_battle::LifeState::Active|a2_battle::LifeState::Downed)) {
            let mut guard=self.monster_combatant(boss.sentinel,carry.actor);guard.injuries=carry.injuries.clone();guard.equipment=carry.equipment.clone();guard.start_shares=vec![(self.battle.core.vitality,a2_battle::num::share(carry.vitality,carry.vitality_max))];guard.start_gauges=carry.gauges.clone();guard.start_statuses=carry.statuses.iter().map(|status|(*status,1)).collect();guards.push(guard);
        }
        self.bosses[boss.id.index()].guards=guards;
        if self.bosses[boss.id.index()].killer.is_none() {self.bosses[boss.id.index()].killer=outcome.deaths.iter().find(|death|death.target==lord.actor).and_then(|death|death.by).and_then(|actor|party.get(actor.index()).copied());}
        let living=self.living_members(&members);
        // A part of it broken off is a thing someone carries home, whoever's turn it is.
        if !living.is_empty()&&outcome.results.iter().any(|(side,result)|*side==PARTY&&*result==a2_battle::SideResult::Won) {
            let (pack,mapping)=(&self.battle,self.boss_mapping(boss.id));
            let body=&pack.bodies[pack.species[mapping.species.index()].body.index()];
            let mut yielded_parts:Vec<_>=lord.injuries.iter().filter(|injury|injury.detached&&!self.bosses[boss.id.index()].extracted.contains(&injury.part)).map(|injury|injury.part).collect();
            yielded_parts.sort_unstable();yielded_parts.dedup();
            let yielded:Vec<ItemKindId>=yielded_parts.iter().flat_map(|part|self.links.boss_drops[boss.id.index()].iter().filter(|(tag,_)|body.parts[part.index()].tags.contains(tag)).map(|(_,item)|*item)).collect();
            self.bosses[boss.id.index()].extracted.extend(yielded_parts);
            for kind in yielded {if let Some((owner,loot))=self.combat_drop(&living,location,kind,None) {self.record_fight_loot(fight,owner,loot);}}
            self.guard_keys(&living,location,boss.sentinel,&outcome.carryover[party.len()+1..],episode);
        }
        let cleared=!lord.alive&&!living.is_empty()&&outcome.results.iter().any(|(side,result)|*side==PARTY&&*result==a2_battle::SideResult::Won);
        let mut fallen_to=None;
        if cleared {
            // The prize goes to whoever struck the blow that ended it, or failing that to whoever did the most.
            let standing=|actor:ActorId|party.get(usize::from(actor.0)).copied().filter(|id|living.contains(id));
            let winner=self.bosses[boss.id.index()].killer.filter(|id|living.contains(id))
                .or_else(||outcome.contribution.iter().filter_map(|share|standing(share.actor).map(|id|(share.damage_share,std::cmp::Reverse(id)))).max().map(|(_,id)|id.0))
                .unwrap_or(living[0]);
            self.find_book(winner,location);
            let item=self.create_item(boss.reward,winner, crate::ledger::Source::Dropped);
            if self.players[winner.index()].unique_items.len()>16 {self.transfer_item(item,ItemOwner::Location(location));}
            if self.items[item.index()].owner==ItemOwner::Player(winner) {self.record_fight_loot(fight,winner,FightLoot::Unique {item});}
            // Its fall is worth the same experience to each who saw the fight through, and
            // what it leaves is shared among them; whoever ran has part of the experience.
            let held:Vec<PlayerId>=party.iter().zip(&outcome.carryover).filter(|(id,carry)|matches!(carry.status,a2_battle::LifeState::Active|a2_battle::LifeState::Downed)&&living.contains(id)).map(|(id,_)|*id).collect();
            let each=boss.col/u32::try_from(held.len().max(1)).expect("raid fits");
            for (slot,&member) in party.iter().enumerate() {
                if !living.contains(&member) {continue;}
                let stayed=held.contains(&member);
                if !stayed&&outcome.carryover[slot].status!=a2_battle::LifeState::Fled {continue;}
                let earned=if stayed {boss.xp} else {crate::combat::fled_xp(boss.xp,outcome.contribution[slot].effort_share,party.len(),self.content.tuning.fled_xp_share)};
                // The first to have stayed takes what does not divide.
                let col=if stayed {each+if held.first()==Some(&member) {boss.col-each*u32::try_from(held.len()).expect("raid fits")} else {0}} else {0};
                self.players[member.index()].wallet=self.players[member.index()].wallet.checked_add(col).expect("wallet fits");self.money_sources+=u64::from(col);self.ledger.money_source(crate::ledger::MoneySource::Boss,u64::from(col));self.note_group_earnings(member,col);
                let gained=self.gain_xp(member,earned);
                self.tuning_fight_gain(fight,member,gained,col);
                if let Some(record)=self.fights.iter_mut().find(|record|record.id==fight) {crate::combat::record_gain(&mut record.rewards,member,gained,col);}
                self.expedition_gain(member,fight,gained,col);
            }
            let last=self.record(Receipt::LastAttack {winner,reward:item,boss:boss.id},location);
            let mut cleared=members.clone();cleared.retain(|member|*member!=id);cleared.insert(0,id);
            let clear=self.record_with_causes({let mut receipt_actors:std::vec::IntoIter<PlayerId>=(cleared).into_iter();let receipt=Receipt::BossCleared {leader:receipt_actors.next().expect("receipt requires leader"),raiders:receipt_actors.by_ref().collect(),boss:boss.id};assert!(receipt_actors.next().is_none(),"receipt has too many actors");receipt},location,None,vec![Reason {reference:ReasonRef::Event(attempt),weight:1000}],Some(id));
            for &member in &living {
                // Bringing down what stood in a way is a fight won; only a floor's own boss is a clear.
                if !boss.field {self.apply_drift(member,DriftName::ClearParticipation);self.apply_pending_drift(member);}
                self.boss_fell_for(member,boss.id);
                for &other in &living {if other!=member {self.relation_effect(member,other,RelRuleName::BossClear,clear,None);}}
                if member!=winner {
                    self.relation_effect(member,winner,RelRuleName::LastAttackEnvy,last,None);
                    let ambition=self.content.runtime.trait_kind(TraitName::Ambition).map(|id|&self.content.traits[id.index()]).and_then(|kind|self.players[member.index()].traits.get(&kind.id)).copied().unwrap_or(Permille::ZERO);
                    let envy=mul_div(i64::from(ambition.get()),1,i64::from(self.content.tuning.last_attack_envy_divisor));
                    if let Some(relation)=self.players[member.index()].relations.iter_mut().find(|relation|relation.to==winner) {relation.affinity=a2_base::Signed::new(i32::from(relation.affinity.get())-i32::try_from(envy).expect("envy fits"));}
                }
            }
            // A clear is missed by whoever wanted one and was fit for this one; nobody misses the fall of a boss they were not yet up to.
            let absent:Vec<_>=self.players.iter().filter(|player|!boss.field&&player.is_alive()&&!members.contains(&player.id)&&u16::from(player.body.level)>=boss.raid_min_level&&player.mind.goals.iter().any(|goal|self.content.runtime.goal_name(goal.kind)==Some(GoalName::ClearBoss))).map(|player|player.id).collect();
            for member in absent {self.record(Receipt::ClearMissed {absentee:member,boss:boss.id},self.players[member.index()].body.location);}
            // Everyone who lived saw it fall, and the way it barred stands open before them.
            for &member in &living {self.learn_fallen(member,boss.id);}
            self.bosses[boss.id.index()].engaged_by=None;
            self.tallies.note(crate::instrumentation::Stage::BossWin,Some(boss.id),Ok(()));
            fallen_to=Some(winner);
        } else {
            self.tallies.note(crate::instrumentation::Stage::BossWin,Some(boss.id),Err(if living.is_empty() {crate::instrumentation::Reason::WipedOut}else{crate::instrumentation::Reason::Fled}));
            self.record_with_causes(Receipt::BossRetreat {raiders:members.iter().copied().collect(),boss:boss.id},location,None,vec![Reason {reference:ReasonRef::Event(attempt),weight:1000}],Some(id));
            // The room is open again to whoever comes next, and the boss is as this fight
            // left it until it has had its time undisturbed: a later attempt starts that time over.
            self.bosses[boss.id.index()].engaged_by=None;
            self.queue.retain(|_,event|!matches!(event,EventKind::BossReset {boss:pending} if *pending==boss.id));
            self.schedule(SimTime(self.time.0.checked_add(u32::from(self.content.tuning.boss_reset_minutes)).expect("reset time fits")),EventKind::BossReset {boss:boss.id});
        }
        // Everything the attempt left in the chronicle belongs to the kept fight: whoever
        // reads the fight reads the attempt.
        let recorded:Vec<EventId>=self.chronicle.iter().rev().take_while(|event|event.id>=attempt).filter(|event|event.location==location&&event.actors.iter().any(|actor|party.contains(actor))).map(|event|event.id).collect();
        if let Some(kept)=self.fights.iter_mut().find(|kept|kept.id==fight) {kept.events.extend(recorded);kept.events.sort();kept.events.dedup();}
        if let Some(raid)=raid {self.dissolve_raid(raid);}
        if let Some(winner)=fallen_to {self.boss_fell(boss.id,winner);for &member in &living {self.observe_facts(member);}}
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use a2_content::*;
    use a2_battle::Recorder;
    use a2_protocol::{Action,Failure,Turn};
    use crate::bridge::FightResult;
    use crate::combat::tests::{battle_pack,fixture_content,world_of};

    const LORD:BossId=BossId(0);
    const BLADE:ItemKindId=ItemKindId(2);
    const COAT:ItemKindId=ItemKindId(3);
    /// The lord in his room with `count` seasoned fighters at the door, no raid called and
    /// nobody believing anything about him yet.
    pub(crate) fn chamber(count:u16)->World {
        let mut content=fixture_content(count);
        content.verbs.push(VerbDef {id:VerbId(0),name:"fight-boss".into(),kind:VerbKind::Action,resolver:"fight-boss".into(),describe:"Fight".into(),min_minutes:1,max_minutes:180,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        content.facts.push(FactKindDef {id:FactKindId(0),name:"boss-pattern".into(),args:vec![FactType::Boss,FactType::Phase],value:FactType::Pattern,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("boss-pattern".into()),track:true,floor:0,cap:1000});
        content.patterns=["Axe and Buckler","Sentinels","Nodachi","Talwar"].iter().enumerate().map(|(id,name)|PatternDef {id:PatternId(u16::try_from(id).unwrap()),name:(*name).into()}).collect();
        content.items.push(ItemKindDef {id:ItemKindId(4),name:"Lord's Tail Spine".into(),kind:ItemKind::Material,rarity:ItemRarity::Rare,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:400, weapon_type: None, armor_slot:None});
        content.bosses.push(BossDef {id:LORD,name:"Illfang the Kobold Lord".into(),location:LocationId(0),phases:[(1000,0,1500),(500,1,750),(250,2,250)].iter().map(|&(below,pattern,hp)|BossPhaseDef {below_hp:Permille::new(below),pattern:PatternId(pattern),hp}).collect(),sentinel:MonsterId(1),reward:COAT,recommended_power:1200,xp:600,col:700,field:false,raid_min_level:0,raid_min_size:0});
        // The lord is worth less than a level here, so that nobody grows in the telling of something else.
        content.tuning.fled_xp_share=500;
        let mut world=world_of(&content);
        world.bosses[0]=BossState {guards:Vec::new(),killer:None,equipment_kept:false,injuries:Vec::new(),gear:Vec::new(),extracted:Vec::new(),hp:2500,phase:0,engaged_by:Some(PlayerId(0)),attempts:1,fallen:None};
        for id in 0..count {
            let id=PlayerId(u32::from(id));let blade=world.create_item(BLADE,id, crate::ledger::Source::Birth);
            let player=&mut world.players[id.index()];
            player.body.level=10;player.body.hp_max=560;player.body.hp=560;player.weapon=Some(blade);
            player.proficiency.insert(SkillId(0),Permille::new(700));player.slots=[Some(SkillId(0)),None,None];
            player.inventory.insert(ItemKindId(1),3);world.ledger.item_source(ItemKindId(1),crate::ledger::Source::Birth,3);
            player.policy.retreat_below=Permille::new(350);player.policy.potion_below=Permille::new(500);
        }
        world
    }
    /// Everyone told, and sure of, what each phase really is.
    pub(crate) fn briefed(world:&mut World) {
        let phases:Vec<_>=world.content.bosses[0].phases.iter().map(|phase|i32::from(phase.pattern.0)).collect();
        for player in 0..world.players.len() {
            for (phase,&pattern) in phases.iter().enumerate() {
                let key=FactKey {kind:FactKindId(0),a:0,b:u32::try_from(phase+1).unwrap()};
                world.learn(PlayerId(u32::try_from(player).unwrap()),Belief {origin:None,evidence:Default::default(),key,value:pattern,confidence:Permille::ONE,source:Source::Told(PlayerId(0)),hops:1,learned:SimTime::ZERO,contested:false});
            }
        }
    }
    fn kind<'a>(world:&'a World,event:&ChronicleEvent)->&'a str {&world.content.chronicle_kinds[event.kind.index()].name}
    fn events<'a>(world:&'a World,name:&str)->Vec<&'a ChronicleEvent> {world.chronicle.iter().filter(|event|kind(world,event)==name).collect()}
    /// The first episode, from 0, whose attempt ends the way `wanted` asks. Each episode
    /// draws its own fight, so this is a seeded search and always finds the same one.
    fn attempt_where(world:&World,wanted:impl Fn(&World)->bool)->World {
        (0..200).find_map(|episode|{let mut trial=world.clone();trial.attempt_boss(PlayerId(0),EpisodeId(episode));wanted(&trial).then_some(trial)}).expect("some seeded attempt ends as asked")
    }
    pub(crate) fn cleared(world:&World)->bool {matches!(world.ended,Some(EndReason::FloorCleared {..}))}

    /// Everyone here hunting as one party under the first of them.
    pub(crate) fn company(world:&mut World) {
        let members:Vec<PlayerId>=world.players.iter().map(|player|player.id).collect();
        world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members,pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
        for player in &mut world.players {player.party=Some(PartyId(0));}
    }
    /// Everyone here in a raid called on the lord, agreed on `plan` as `(phase, pattern)`.
    pub(crate) fn raid(world:&mut World,plan:&[(u16,i32)]) {
        let members:Vec<PlayerId>=world.players.iter().map(|player|player.id).collect();
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members,active:true,boss:LORD,prepared:plan.iter().map(|&(phase,pattern)|(phase,pattern,Permille::ONE)).collect(),loot_cursor:0});
        for player in &mut world.players {player.raid=Some(RaidId(0));}
    }
    pub(crate) const TRUE_PLAN:[(u16,i32);3]=[(1,0),(2,1),(3,2)];
    /// Everyone in the chamber at `level`. The chamber's own fighters are far past a lord
    /// who asks for level 2; near his level, how a fight goes turns on who comes and what they know.
    fn at_level(world:&mut World,level:u8) {for player in &mut world.players {player.body.level=level;}}
    pub(crate) fn living(world:&World)->usize {world.players.iter().filter(|player|player.is_alive()).count()}
    fn attribution_episode(world:&mut World) {
        for player in &mut world.players {player.activity=Some(Activity {id:EpisodeId(0),action:Action::FightBoss,started:SimTime::ZERO,ends:SimTime(60),attribution:EpisodeAttribution::default(),expedition:None});}
    }
    /// How `tries` attempts from the same start go: `(clears, deaths)`.
    pub(crate) fn tally(world:&World,tries:u32)->(u32,usize) {
        (0..tries).fold((0,0),|(clears,deaths),episode|{let mut trial=world.clone();let before=living(&trial);trial.attempt_boss(PlayerId(0),EpisodeId(episode));(clears+u32::from(cleared(&trial)),deaths+before-living(&trial))})
    }

    #[test]
    fn an_attempt_is_a_kept_fight_that_carries_its_chronicle_whether_or_not_a_raid_was_called() {
        for called in [false,true] {
            let mut world=chamber(3);
            if called {raid(&mut world,&TRUE_PLAN);} else {briefed(&mut world);company(&mut world);}
            let world=attempt_where(&world,cleared);
            let fight=&world.fights[0];
            assert_eq!((fight.boss,fight.result,fight.raid),(Some(LORD),FightResult::Won,called.then_some(RaidId(0))));
            assert_eq!(fight.players,vec![PlayerId(0),PlayerId(1),PlayerId(2)]);
            assert_eq!(fight.setup.combatants.len(),4,"the three of them and the lord; his sentinels come when he calls them");
            for name in ["boss-attempt","last-attack","boss-cleared"] {
                let event=events(&world,name)[0].id;
                assert!(fight.events.contains(&event),"{name} belongs to the fight");assert_eq!(world.fight_for_event(event),Some(fight));
            }
            // What is kept is what went in; resolving it again reaches the recorded end.
            let again=fight.resolve(&world.battle,Recorder::Off);
            assert_eq!(again.state_digest,fight.digest);assert!(!again.carryover[3].alive);
            assert_eq!(world.bosses[0].hp,0);
            let entered=again.phases.iter().filter(|phase|phase.actor==again.carryover[3].actor).filter_map(|phase|world.boss_mapping(LORD).phases.iter().position(|form|form.doctrine==phase.doctrine)).max().unwrap();
            assert_eq!(usize::from(world.bosses[0].phase),entered,"only actually entered forms survive the world bridge");
            world.validate_invariants().unwrap();
        }
    }

    #[test]
    fn a_kept_attempt_survives_restore_and_repeats_exactly() {
        let mut world=chamber(3);raid(&mut world,&TRUE_PLAN);world.content_fp=world.content.fingerprint();
        let before=world.snapshot();let content=world.content.clone();
        world.attempt_boss(PlayerId(0),EpisodeId(0));
        let restored=World::restore(&content,battle_pack(),&world.snapshot()).unwrap();
        assert_eq!(restored.fights,world.fights);assert_eq!(restored.hash(),world.hash());
        let mut repeated=World::restore(&content,battle_pack(),&before).unwrap();repeated.attempt_boss(PlayerId(0),EpisodeId(0));
        assert_eq!(repeated.hash(),world.hash());
        let mut invalid=world.clone();invalid.fights[0].events.push(EventId(u32::MAX));
        assert!(World::restore(&content,battle_pack(),&invalid.snapshot()).unwrap_err().contains("fight"));
    }

    #[test]
    fn a_raid_fights_on_the_plan_it_agreed_and_a_stale_plan_costs_it() {
        // One fighter three levels past what the lord asks: whether they come home turns on the plan.
        let mut sound=chamber(1);at_level(&mut sound,5);raid(&mut sound,&TRUE_PLAN);
        // The plan was agreed when the raid formed: what its members have learned since does not change it.
        let mut stale=chamber(1);at_level(&mut stale,5);raid(&mut stale,&[(1,3),(2,1),(3,3)]);briefed(&mut stale);
        let knows=|world:&World|world.boss_setup(&[PlayerId(0)],LORD,EpisodeId(0),0).combatants[0].knowledge.clone();
        assert!(!knows(&sound).is_empty());assert_ne!(knows(&sound),knows(&stale));
        let (sound_clears,sound_deaths)=tally(&sound,40);let (stale_clears,stale_deaths)=tally(&stale,40);
        assert!(sound_clears>=stale_clears+8&&stale_deaths>sound_deaths,"a true plan clears {sound_clears}/40 losing {sound_deaths}; a stale one {stale_clears}/40 losing {stale_deaths}");
        // What the plan had wrong came as a surprise, the plan is the reason, and whoever lived knows better now.
        let after=attempt_where(&stale,|world|living(world)>0);
        let surprises=events(&after,"boss-surprise");
        assert_eq!(surprises[0].value,1,"the first phase was not what the plan said");
        assert!(surprises[0].fact.is_some_and(|plan|plan.b==1)&&surprises[0].second==Some(1000),"the plan that was wrong is on the event, with how sure of it they were");
        assert!(surprises.iter().all(|event|event.value!=2),"the phase the plan had right surprised nobody");
        let survivor=after.players.iter().find(|player|player.is_alive()).unwrap();
        let first=survivor.beliefs.iter().find(|belief|belief.key.b==1).unwrap();
        assert_eq!((first.value,&first.source),(0,&Source::Observed));
        assert!(!after.raids[0].active&&after.players.iter().all(|player|player.raid.is_none()),"the raid is over with the attempt");
        after.validate_invariants().unwrap();
    }

    #[test]
    fn a_failed_attempt_teaches_only_the_phases_it_reached_and_leaves_the_lord_hurt_until_he_is_left_alone() {
        // Two of the lord's own level, who can hurt him and can be driven off by him.
        let mut world=chamber(2);at_level(&mut world,2);company(&mut world);
        let after=attempt_where(&world,|world|!cleared(world)&&living(world)>0&&world.bosses[0].phase==0&&world.bosses[0].hp<2500);
        assert_eq!(after.ended,None);
        assert!(after.bosses[0].hp>1250,"he never fell below half: {}",after.bosses[0].hp);
        assert_eq!(after.bosses[0].engaged_by,None,"the room is open to whoever comes next");
        let resets=|world:&World|->Vec<SimTime> {world.queue.iter().filter(|(_,event)|matches!(event,EventKind::BossReset {boss:LORD})).map(|((at,_),_)|*at).collect()};
        assert_eq!(resets(&after),vec![SimTime(60)],"he is whole again once he has been left alone that long");
        assert_eq!(events(&after,"boss-retreat").len(),1);
        let survivor=after.players.iter().find(|player|player.is_alive()).unwrap();
        let known:Vec<_>=survivor.beliefs.iter().filter(|belief|belief.key.kind==FactKindId(0)).map(|belief|(belief.key.b,belief.value)).collect();
        assert_eq!(known,vec![(1,0)],"the first phase was seen and nothing past it");
        let fight=&after.fights[0];assert!(matches!(fight.result,FightResult::Fled|FightResult::Defeated));
        assert!(fight.events.contains(&events(&after,"boss-retreat")[0].id));
        // Whoever goes back in meets him as that fight left him, knowing what it showed them.
        let next=after.boss_setup(&[survivor.id],LORD,EpisodeId(1),0);
        assert!(next.combatants[1].start_shares[0].1<1000);
        assert!(!next.combatants[0].knowledge.is_empty());
        assert!(world.boss_setup(&[survivor.id],LORD,EpisodeId(1),0).combatants[0].knowledge.is_empty());
        // Going back in before he has had that time starts it over.
        let mut again=after.clone();again.time=SimTime(45);
        let again=(0..200).find_map(|episode|{let mut trial=again.clone();trial.attempt_boss(survivor.id,EpisodeId(episode));(!cleared(&trial)).then_some(trial)}).expect("one alone does not finish him");
        assert_eq!(resets(&again),vec![SimTime(105)]);
        assert!(again.bosses[0].hp<=after.bosses[0].hp);
        after.validate_invariants().unwrap();
    }

    #[test]
    fn what_a_failed_attempt_taught_raises_the_odds_of_the_next() {
        // Three of the level the lord asks, as a company that has not been told anything.
        let mut fresh=chamber(3);at_level(&mut fresh,2);company(&mut fresh);
        let members=[PlayerId(0),PlayerId(1),PlayerId(2)];
        assert!(fresh.boss_preparation(LORD,&members).is_empty());
        // Someone comes back from a fight that got as far as his last phase...
        let after=attempt_where(&fresh,|world|!cleared(world)&&living(world)>0&&world.bosses[0].phase==2);
        let witness=after.players.iter().find(|player|player.is_alive()).unwrap();
        let seen:Vec<Belief>=witness.beliefs.iter().filter(|belief|belief.key.kind==FactKindId(0)).cloned().collect();
        assert_eq!(seen.iter().map(|belief|(belief.key.b,belief.value)).collect::<Vec<_>>(),vec![(1,0),(2,1),(3,2)]);
        // ...and tells the next company what they saw. The lord is whole again; only what they know has changed.
        let mut told=fresh.clone();
        for listener in members {
            for belief in &seen {told.learn(listener,Belief {source:Source::Told(witness.id),hops:1,learned:SimTime::ZERO,..belief.clone()});}
        }
        assert_eq!(told.boss_preparation(LORD,&members).len(),3);
        let ((before,lost_before),(next,lost_next))=(tally(&fresh,60),tally(&told,60));
        assert!(next>=before+10&&lost_next<lost_before,"told nothing they clear {before}/60 losing {lost_before}; told what the last attempt saw, {next}/60 losing {lost_next}");
    }

    #[test]
    fn a_pending_boss_reset_cannot_unlock_an_attempt_in_progress() {
        for external in [false,true] {
            let mut world=chamber(2);
            std::sync::Arc::make_mut(&mut world.content).tuning.max_episode_minutes=360;
            world.queue.clear();world.decision_queue.clear();
            if external {world.setup_external(PlayerId(0),0).unwrap();world.setup_external(PlayerId(1),1).unwrap();}
            world.bosses[0].engaged_by=None;world.bosses[0].hp=1250;world.bosses[0].phase=1;
            world.schedule(SimTime(60),EventKind::BossReset {boss:LORD});
            let fight=Turn {acts:Vec::new(),action:Action::FightBoss};
            assert_eq!(world.apply(PlayerId(0),fight.clone()).action_failure,None);
            assert!(world.players[0].activity.as_ref().unwrap().ends>SimTime(60));
            world.run_until(SimTime(60));
            assert_eq!(world.bosses[0].engaged_by,Some(PlayerId(0)),"recovery from an earlier attempt must not release the occupied room");
            assert_eq!((world.bosses[0].hp,world.bosses[0].phase),(1250,1),"a boss in a new attempt has not been left alone to recover");
            assert_eq!(world.apply(PlayerId(1),fight).action_failure,Some(Failure::BossEngaged));
            assert!(world.players[1].activity.is_none());assert_eq!(world.bosses[0].attempts,2);
        }
    }

    #[test]
    fn a_second_group_cannot_engage_an_occupied_boss() {
        let mut world=chamber(2);std::sync::Arc::make_mut(&mut world.content).tuning.max_episode_minutes=360;world.bosses[0].engaged_by=None;
        let fight=Turn {acts:vec![],action:Action::FightBoss};
        assert_eq!(world.apply(PlayerId(0),fight.clone()).action_failure,None);
        assert_eq!(world.apply(PlayerId(1),fight).action_failure,Some(Failure::BossEngaged));
        assert_eq!(world.bosses[0].attempts,2);
    }

    #[test]
    fn the_prize_goes_to_whoever_struck_the_last_blow_and_the_envy_of_it_scales_with_ambition() {
        let mut calm=chamber(3);raid(&mut calm,&TRUE_PLAN);
        std::sync::Arc::make_mut(&mut calm.content).traits.push(TraitDef::axis(TraitId(0),"ambition"));std::sync::Arc::make_mut(&mut calm.content).resolve_runtime().unwrap();
        std::sync::Arc::make_mut(&mut calm.content).rel_rules.iter_mut().find(|rule|rule.name=="last-attack-envy").unwrap().respect=80;
        // Heartening is credited separately; this fixture isolates the clear and
        // last-blow relationship effects from the fight's witnessed deeds.
        std::sync::Arc::make_mut(&mut calm.content).rel_rules.iter_mut().find(|rule|rule.name=="heartened").unwrap().respect=0;
        for player in &mut calm.players {player.traits.insert(TraitId(0),Permille::ZERO);}
        let calm=attempt_where(&calm,|world|cleared(world)&&living(world)==3);
        let episode=calm.fights[0].episode;
        let mut ambitious=chamber(3);raid(&mut ambitious,&TRUE_PLAN);ambitious.content=calm.content.clone();
        for player in &mut ambitious.players {player.traits.insert(TraitId(0),Permille::ONE);}
        ambitious.attempt_boss(PlayerId(0),episode);
        let last=events(&ambitious,"last-attack")[0];let winner=last.actors[0];
        assert_eq!(events(&calm,"last-attack")[0].actors,vec![winner],"what people want does not change the fight");
        let outcome=ambitious.fights[0].resolve(&ambitious.battle,Recorder::Off);
        let struck=outcome.contribution.iter().find(|share|share.last_hit).expect("someone ended it");
        assert_eq!(ambitious.fights[0].players[usize::from(struck.actor.0)],winner);
        let prize=&ambitious.items[last.item.unwrap().index()];
        assert_eq!((prize.kind,&prize.owner),(COAT,&ItemOwner::Player(winner)));
        let receipt=ambitious.fights[0].rewards.iter().find(|reward|reward.player==winner).unwrap();
        assert!(receipt.loot.contains(&FightLoot::Unique {item:last.item.unwrap()}),"the boss prize is included in the fight receipt");
        let loser=ambitious.players.iter().find(|player|player.id!=winner).unwrap().id;
        let relation=|world:&World|world.players[loser.index()].relations.iter().find(|relation|relation.to==winner).unwrap().clone();
        assert_eq!(relation(&calm).affinity.get(),0);assert_eq!(relation(&ambitious).affinity.get(),-100);
        assert_eq!(relation(&ambitious).respect.get(),90);
    }

    #[test]
    fn a_prize_the_winner_cannot_carry_is_left_in_the_room() {
        let mut world=chamber(3);raid(&mut world,&TRUE_PLAN);
        for member in 0..3 {while world.players[member].unique_items.len()<16 {world.create_item(ItemKindId(0),PlayerId(u32::try_from(member).unwrap()), crate::ledger::Source::Birth);}}
        let world=attempt_where(&world,cleared);
        let award=events(&world,"last-attack")[0];
        assert_eq!(award.actors.len(),1);
        assert_eq!(world.items[award.item.unwrap().index()].owner,ItemOwner::Location(LocationId(0)));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn one_member_leaving_hurt_does_not_end_the_attempt_for_the_rest() {
        let mut world=chamber(4);raid(&mut world,&TRUE_PLAN);
        world.players[3].body.hp=100;world.players[3].policy.retreat_below=Permille::new(900);
        let left=|world:&World|->Vec<bool> {world.fights[0].resolve(&world.battle,Recorder::Off).carryover[..4].iter().map(|carry|carry.status==a2_battle::LifeState::Fled).collect()};
        let world=attempt_where(&world,|world|cleared(world)&&living(world)==4&&left(world)==[false,false,false,true]);
        assert_eq!(events(&world,"boss-cleared")[0].actors.len(),4,"and is among those who cleared it");
    }

    #[test]
    fn boss_attempts_are_excluded_from_regular_combat_calibration() {
        let mut world=chamber(3);raid(&mut world,&TRUE_PLAN);
        let world=attempt_where(&world,cleared);
        assert!(world.combat_metrics.bands.is_empty()&&world.combat_metrics.wins_by_level.is_empty());
    }

    #[test]
    fn the_lords_fall_is_worth_experience_and_col_to_each_who_saw_it_through() {
        let mut world=chamber(3);raid(&mut world,&TRUE_PLAN);
        let before:Vec<u32>=world.players.iter().map(|player|player.wallet).collect();
        let stayed=|world:&World|world.fights[0].resolve(&world.battle,Recorder::Off).carryover[..3].iter().all(|carry|matches!(carry.status,a2_battle::LifeState::Active|a2_battle::LifeState::Downed));
        let world=attempt_where(&world,|world|cleared(world)&&living(world)==3&&stayed(world));
        let receipt=&world.fights[0].rewards;
        assert_eq!(receipt.iter().map(|reward|(reward.player,reward.xp,reward.col)).collect::<Vec<_>>(),[(PlayerId(0),600,234),(PlayerId(1),600,233),(PlayerId(2),600,233)],"the same experience each, and the col shared with the odd coin to the first");
        for (player,had) in world.players.iter().zip(before) {assert_eq!(player.wallet-had,receipt[player.id.index()].col);}
        world.validate_invariants().unwrap();
    }

    #[test]
    fn whoever_ran_from_the_lord_has_half_of_what_their_part_earned_and_none_of_the_col() {
        let mut world=chamber(4);raid(&mut world,&TRUE_PLAN);
        world.players[3].body.hp=100;world.players[3].policy.retreat_below=Permille::new(900);
        let left=|world:&World|->Vec<bool> {world.fights[0].resolve(&world.battle,Recorder::Off).carryover[..4].iter().map(|carry|carry.status==a2_battle::LifeState::Fled).collect()};
        let world=attempt_where(&world,|world|cleared(world)&&living(world)==4&&left(world)==[false,false,false,true]);
        let effort=world.fights[0].resolve(&world.battle,Recorder::Off).contribution[3].effort_share;
        let earned=crate::combat::fled_xp(600,effort,4,500);
        let ran=world.fights[0].rewards.iter().find(|reward|reward.player==PlayerId(3)).map_or((0,0),|reward|(reward.xp,reward.col));
        assert_eq!(ran,(earned,0));
        assert!(earned<=300,"never more than half of what staying was worth: {earned}");
        assert!(world.fights[0].rewards.iter().filter(|reward|reward.player!=PlayerId(3)).all(|reward|reward.xp==600&&reward.col>0));
        assert_eq!(world.fights[0].rewards.iter().map(|reward|reward.col).sum::<u32>(),700);
    }

    #[test]
    fn harm_taken_on_a_wrong_plan_is_laid_to_the_plan_and_having_no_plan_is_not_being_misled() {
        // Fighters two levels past what the lord asks: near enough to him to be hurt.
        let mut stale=chamber(2);at_level(&mut stale,4);raid(&mut stale,&[(1,3),(2,1),(3,2)]);attribution_episode(&mut stale);
        stale.attempt_boss(PlayerId(0),EpisodeId(0));
        let hurt=stale.misinformation_metrics.injured_episodes;
        assert!(hurt>0);
        assert_eq!(stale.misinformation_metrics,MisinformationMetrics {injured_episodes:hurt,attributed_harms:hurt,unknown_episodes:0});
        let uses=events(&stale,"wrong-belief-use");
        assert!(uses.iter().all(|event|event.actors==vec![PlayerId(0)]),"the plan was the leader's");
        assert!(uses[0].fact.is_some_and(|fact|fact.kind==FactKindId(0)&&fact.b==1));
        for harm in events(&stale,"misinformation-harm") {assert!(harm.reasons.iter().any(|reason|uses.iter().any(|event|reason.reference==ReasonRef::Event(event.id))));}
        // A plan wrong about a phase the fight never got to misled nobody.
        let mut later=chamber(1);at_level(&mut later,4);raid(&mut later,&[(1,0),(2,1),(3,3)]);attribution_episode(&mut later);
        let later=attempt_where(&later,|world|world.bosses[0].phase<2&&world.misinformation_metrics.injured_episodes>0);
        assert_eq!(later.misinformation_metrics.attributed_harms,0);
        let mut blank=chamber(2);at_level(&mut blank,4);raid(&mut blank,&[]);attribution_episode(&mut blank);
        blank.attempt_boss(PlayerId(0),EpisodeId(0));
        let hurt=blank.misinformation_metrics.injured_episodes;
        assert!(hurt>0);
        assert_eq!(blank.misinformation_metrics,MisinformationMetrics {injured_episodes:hurt,attributed_harms:0,unknown_episodes:hurt});
    }

    #[test]
    fn a_part_broken_off_the_lord_is_carried_home_by_someone_who_lived() {
        let mut world=chamber(4);raid(&mut world,&TRUE_PLAN);
        // A tail that gives at the first good blow, so that the fight is about what follows from it.
        let plan=world.battle.species.iter().find(|species|species.name=="illfang").unwrap().body;
        let tail=std::sync::Arc::make_mut(&mut world.battle).bodies[plan.index()].parts.iter_mut().find(|part|part.name=="tail").unwrap();
        tail.integrity=8;tail.weight=40;
        let spine=ItemKindId(4);
        let carried=|world:&World|->Vec<PlayerId> {world.players.iter().filter(|player|player.inventory.get(&spine).copied().unwrap_or(0)>0).map(|player|player.id).collect()};
        assert!(carried(&world).is_empty());
        let world=attempt_where(&world,|world|!carried(world).is_empty());
        let outcome=world.fights[0].resolve(&world.battle,Recorder::Off);
        let body=&world.battle.bodies[plan.index()];
        assert!(outcome.carryover[4].broken.iter().any(|part|body.parts[part.index()].name=="tail"));
        let holders=carried(&world);
        assert_eq!(holders.len(),1,"one tail, one spine");
        assert_eq!(world.players[holders[0].index()].inventory[&spine],1);
        assert!(world.players[holders[0].index()].is_alive(),"the dead carry nothing out");
        // With his tail whole there is no spine to be had, however the fight goes.
        let mut whole=chamber(4);raid(&mut whole,&TRUE_PLAN);
        let whole=attempt_where(&whole,|world|cleared(world)&&world.fights[0].resolve(&world.battle,Recorder::Off).carryover[4].broken.is_empty());
        assert!(carried(&whole).is_empty());
        world.validate_invariants().unwrap();
    }

    #[test]
    fn whoever_chooses_for_themself_is_asked_inside_the_boss_fight_like_any_other() {
        let mut world=chamber(1);std::sync::Arc::make_mut(&mut world.content).tuning.max_episode_minutes=360;world.bosses[0].engaged_by=None;
        let me=PlayerId(0);
        world.setup_external(me,0).unwrap();
        assert_eq!(world.advance_until_external(),Some(me));
        let by_hand=a2_protocol::Policy {fights:a2_protocol::FightMode::ByHand,..world.players[0].policy.clone()};
        let begun=world.submit_external(me,Turn {acts:vec![a2_protocol::Act::SetPolicy {policy:by_hand}],action:Action::FightBoss});
        assert_eq!((begun.act_failures.len(),begun.action_failure),(0,None));
        let mut asked=0usize;
        while world.advance_until_external()==Some(me) {
            let Some(request)=world.observe(me).battle else {break;};
            assert!(events(&world,"boss-attempt").is_empty(),"nothing of the attempt has happened while its fight waits on a choice");
            assert_eq!(request.enemies.len(),1,"the lord, alone until he calls for help");
            assert_eq!(world.submit_external(me,Turn {acts:Vec::new(),action:Action::BattleMove {option:0,aim:None}}).action_failure,None);
            asked+=1;
            assert!(asked<5000,"the attempt ends");
        }
        assert!(asked>3,"the attempt was fought by hand: {asked} choices");
        assert_eq!(events(&world,"boss-attempt").len(),1);
        let fight=world.fights.iter().find(|fight|fight.boss==Some(LORD)).expect("an attempt is always kept");
        assert_eq!(fight.choices.len(),asked);
        assert_eq!(fight.resolve(&world.battle,Recorder::Off).state_digest,fight.digest);
        world.validate_invariants().unwrap();
    }
    #[test]
    fn audit_retry_preserves_the_boss_form_body_and_empty_loadout() {
        let mut world=chamber(3);let mapping=world.boss_mapping(LORD).clone();let body=world.battle.species[mapping.species.index()].body;let tail=a2_battle::PartId(world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="tail").unwrap() as u8);
        world.bosses[0].phase=2;world.bosses[0].hp=300;world.bosses[0].equipment_kept=true;world.bosses[0].gear.clear();world.bosses[0].injuries.push(a2_battle::Injury {part:tail,wound:None,severity:3,permanent:true,treated:true,prosthetic:None,condition:a2_battle::Condition::Gone,damage:40,detached:true,care:0});
        let setup=world.boss_setup(&[PlayerId(0),PlayerId(1),PlayerId(2)],LORD,EpisodeId(0),0);setup.validate(&world.battle).unwrap();let boss=&setup.combatants[3];assert_eq!(boss.doctrine,mapping.phases[2].doctrine);assert!(boss.equipment.is_empty());assert_eq!(boss.injuries,world.bosses[0].injuries);
        let mut battle=a2_battle::Battle::new(&world.battle,&setup,Recorder::Log);let outcome=battle.run(&mut a2_battle::Doctrine::new(&world.battle));assert!(outcome.phases.iter().filter(|phase|phase.actor==boss.id).all(|phase|phase.doctrine==mapping.phases[2].doctrine));
    }
    #[test]
    fn audit_dead_boss_does_not_spawn_or_teach_unseen_later_forms_on_retry() {
        let mut world=chamber(3);world.bosses[0].hp=0;world.bosses[0].equipment_kept=true;let guard=world.monster_combatant(MonsterId(1),ActorId(4));world.bosses[0].guards.push(guard);
        let setup=world.boss_setup(&[PlayerId(0),PlayerId(1),PlayerId(2)],LORD,EpisodeId(0),0);assert_eq!(setup.combatants.len(),5);assert!(setup.script.is_empty());let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Log);assert!(outcome.phases.is_empty());assert!(!outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::BossDefeated {..}|a2_battle::EventKind::Summoned {..})));
    }
    /// A lord who kept the guards an earlier attempt left standing meets the next attempt
    /// with them beside him; the record still names the lord alone, and is a fight like any other.
    #[test]
    fn an_attempt_on_a_lord_who_kept_his_guards_is_kept_as_a_sound_fight() {
        let mut world=chamber(3);company(&mut world);let guard=world.monster_combatant(MonsterId(1),ActorId(4));world.bosses[0].guards.push(guard);
        world.attempt_boss(PlayerId(0),EpisodeId(0));
        let fight=world.fights.iter().find(|fight|fight.boss==Some(LORD)).expect("an attempt is always kept");
        assert_eq!((fight.count,fight.setup.combatants.len()),(1,5),"three people, the lord and his guard; the record counts the lord alone");
        world.validate_fights().unwrap();
    }
    #[test]
    fn audit_boss_material_extraction_deduplicates_one_detached_instance() {
        let mut world=chamber(3);briefed(&mut world);company(&mut world);let body=world.battle.species[world.boss_mapping(LORD).species.index()].body;let tail=a2_battle::PartId(world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="tail").unwrap() as u8);let fracture=a2_battle::WoundId(world.battle.wounds.iter().position(|wound|wound.name=="fracture").unwrap() as u8);
        let injury=a2_battle::Injury {part:tail,wound:None,severity:3,permanent:true,treated:true,prosthetic:None,condition:a2_battle::Condition::Gone,damage:40,detached:true,care:0};world.bosses[0].injuries=vec![injury.clone(),a2_battle::Injury {wound:Some(fracture),..injury}];let world=attempt_where(&world,cleared);assert_eq!(world.bosses[0].extracted.iter().filter(|part|**part==tail).count(),1);assert_eq!(world.players.iter().map(|player|u32::from(player.inventory.get(&ItemKindId(4)).copied().unwrap_or(0))).sum::<u32>(),1);
    }

}
