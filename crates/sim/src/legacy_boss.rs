//! Legacy: the boss fight under the exchange resolver, with the helpers only it still
//! uses. Encounters are resolved by the battle engine; this module goes when the boss
//! fight is too.
use a2_base::ids::*;
use a2_base::{Permille,SimTime};
use a2_base::fixed::mul_div;
use a2_base::rng::Pcg32;
use a2_protocol::{Reason,ReasonRef};
use crate::state::*;
use crate::rng::{stream,RngTag};
use crate::World;

impl World {
    fn attack(&self,id:PlayerId)->u32 {
        let player=&self.players[id.index()];
        let weapon=player.weapon.map_or(0,|item| {
            let instance=&self.items[item.index()];let kind=&self.content.items[instance.kind.index()];
            let attack=u32::from(kind.attack)+u32::from(kind.per_plus)*u32::from(instance.plus);
            if instance.durability==0 {scaled(attack,500)}else{attack}
        });
        let proficiency=mul_div(i64::from(self.skill(id,"combat")),1,i64::from(self.content.tuning.proficiency_attack_divisor));
        let attack=u32::from(player.body.level)*u32::from(self.content.tuning.attack_per_level)+weapon+u32::try_from(proficiency).expect("proficiency fits");
        if player.body.fatigue>self.content.tuning.fatigue_penalty_at {scaled(attack,self.content.tuning.fatigue_attack_multiplier)}else{attack}
    }

    fn defense(&self,id:PlayerId)->u32 {
        let player=&self.players[id.index()];
        u32::from(player.body.level)*u32::from(self.content.tuning.defense_per_level)+player.armor.map_or(0,|item|u32::from(self.content.items[self.items[item.index()].kind.index()].defense))
    }

    pub(crate) fn validate_battles(&self)->Result<(),String> {
        for (index,battle) in self.battles.iter().enumerate() {
            if battle.id.index()!=index||battle.time>self.time||battle.location.index()>=self.locations.len()||battle.boss.index()>=self.content.bosses.len()
                ||battle.raid.is_some_and(|id|id.index()>=self.raids.len())||battle.participants.is_empty()
                ||battle.participants.windows(2).any(|pair|pair[0].player>=pair[1].player)
                ||battle.events.windows(2).any(|pair|pair[0]>=pair[1]) {
                return Err("battle identity or ordering violated".into());
            }
            for participant in &battle.participants {
                if participant.player.index()>=self.players.len()||participant.level==0||participant.hp==0||participant.hp>participant.hp_max
                    ||[&participant.weapon,&participant.armor].into_iter().flatten().any(|item|!self.items.get(item.item.index()).is_some_and(|instance|instance.kind==item.kind)) {
                    return Err("battle participant violated".into());
                }
            }
            for &id in &battle.events {
                if !self.chronicle.get(id.index()).is_some_and(|event|event.id==id&&event.time==battle.time&&event.location==battle.location&&event.actors.iter().any(|id|battle.participants.iter().any(|participant|participant.player==*id))) {
                    return Err("battle event link violated".into());
                }
            }
            let mut players:Vec<_>=battle.participants.iter().map(|participant|(participant.player,participant.hp)).collect();
            let authored=&self.content.bosses[battle.boss.index()];
            let mut boss_hp=None;let mut phase=None;let mut previous_exchange=0;let mut deaths=Vec::new();
            for step in &battle.steps {
                match step {
                    BattleStep::Phase {phase:number,pattern,hp,attack,targets,surprise,prepared_pattern,prepared_confidence}=>{
                        let previous:u16=phase.unwrap_or(0);
                        if previous.checked_add(1)!=Some(*number)||boss_hp.is_some_and(|hp|hp!=0) {return Err("battle phase order violated".into());}
                        let Some(authored)=authored.phases.get(usize::from(*number)-1) else {return Err("battle phase identity violated".into());};
                        if pattern.index()>=self.content.patterns.len()||*pattern!=authored.pattern||*hp!=authored.hp||*attack!=u32::from(authored.attack)||*targets!=authored.targets
                            ||*surprise!=(*prepared_pattern!=Some(i32::from(pattern.0)))||prepared_pattern.is_some()!=prepared_confidence.is_some() {return Err("battle phase metadata violated".into());}
                        boss_hp=Some(*hp);phase=Some(*number);previous_exchange=0;
                    },
                    BattleStep::Hit(hit)=>{
                        let opposing=matches!((hit.attacker,hit.target),(BattleCombatant::Player(_),BattleCombatant::Boss)|(BattleCombatant::Boss,BattleCombatant::Player(_)));
                        if !opposing||hit.phase!=phase||hit.exchange<previous_exchange||hit.hp_before==0||hit.hp_after!=hit.hp_before.saturating_sub(hit.damage)
                            ||!battle_hp_mut(hit.attacker,&mut players,&mut boss_hp).is_some_and(|hp|*hp>0) {
                            return Err("battle hit violated".into());
                        }
                        let Some(hp)=battle_hp_mut(hit.target,&mut players,&mut boss_hp) else {return Err("battle target violated".into());};
                        if *hp!=hit.hp_before {return Err("battle hit HP continuity violated".into());}*hp=hit.hp_after;previous_exchange=hit.exchange;
                    },
                    BattleStep::Potion {player,item,healed,hp_before,hp_after}=>{
                        let Some(hp)=battle_hp_mut(BattleCombatant::Player(*player),&mut players,&mut boss_hp) else {return Err("battle potion participant violated".into());};
                        if item.index()>=self.content.items.len()||*hp==0||*hp!=*hp_before||hp_after.checked_sub(*hp_before)!=Some(*healed)||!battle.participants.iter().any(|participant|participant.player==*player&&*hp_after<=participant.hp_max) {return Err("battle healing violated".into());}*hp= *hp_after;
                    },
                    BattleStep::Death {player,event}=>{
                        if !players.iter().any(|(id,hp)|id==player&&*hp==0)||deaths.contains(player)||!battle.events.contains(event)
                            ||!self.players.get(player.index()).is_some_and(|player|matches!(player.life,Life::Dead {event:actual,..} if actual==*event)) {
                            return Err("battle death receipt violated".into());
                        }
                        deaths.push(*player);
                    },
                }
            }
            if players.iter().filter(|(_,hp)|*hp==0).count()!=deaths.len()||matches!(battle.result,BattleResult::Defeated)!=players.iter().all(|(_,hp)|*hp==0) {return Err("battle outcome violated".into());}
            if battle.result==BattleResult::Won&&!(boss_hp==Some(0)&&phase.map(usize::from)==Some(authored.phases.len())) {return Err("battle victory violated".into());}
        }
        Ok(())
    }

    fn battle_equipment(&self,item:ItemId)->BattleEquipment {
        let instance=&self.items[item.index()];let kind=&self.content.items[instance.kind.index()];
        let attack=u32::from(kind.attack)+u32::from(kind.per_plus)*u32::from(instance.plus);
        BattleEquipment {item,kind:instance.kind,plus:instance.plus,durability:instance.durability,
            attack:if instance.durability==0 {scaled(attack,500)}else{attack},defense:u32::from(kind.defense)}
    }

    fn begin_battle(&self,members:&[PlayerId],location:LocationId,episode:EpisodeId,boss:BossId,boss_hp:u32)->BattleRecord {
        let participants=self.living_members(members).into_iter().map(|id| {
            let player=&self.players[id.index()];
            BattleParticipant {player:id,level:player.body.level,hp:player.body.hp,hp_max:player.body.hp_max,fatigue:player.body.fatigue,
                attack:self.attack(id),defense:self.defense(id),combat_proficiency:self.skill(id,"combat"),searching_proficiency:if self.has_skill(id,"searching"){self.skill(id,"searching")}else{0},
                potion_count:player.inventory.get(&self.content.population.potion).copied().unwrap_or(0),potion_below:player.policy.potion_below,retreat_below:player.policy.retreat_below,
                weapon:player.weapon.map(|item|self.battle_equipment(item)),armor:player.armor.map(|item|self.battle_equipment(item))}
        }).collect();
        let raid=members.first().and_then(|id|self.players[id.index()].raid).filter(|id|self.raids[id.index()].active);
        BattleRecord {id:BattleId(u32::try_from(self.battles.len()).expect("battle count fits")),time:self.time,episode,location,raid,boss,boss_hp,participants,steps:Vec::new(),events:Vec::new(),result:BattleResult::Unresolved}
    }

    fn retain_battle(&mut self,mut battle:BattleRecord,event_start:usize,result:BattleResult) {
        battle.result=result;
        battle.events=self.chronicle[event_start..].iter().filter(|event|event.location==battle.location&&event.actors.iter().any(|id|battle.participants.iter().any(|participant|participant.player==*id))).map(|event|event.id).collect();
        self.battles.push(battle);
    }

    // Record the hit before automatic healing so the damage receipt remains literal.
    fn battle_damage(&mut self,members:&[PlayerId],reasons:&[Reason],cause:i32,hit:BattleHit,battle:&mut BattleRecord) {
        let BattleCombatant::Player(target)=hit.target else {panic!("incoming damage targets a player");};
        let damaged_hp=hit.hp_after;let potions=self.players[target.index()].episode_potions;
        let damage=hit.damage;battle.steps.push(BattleStep::Hit(hit));
        self.damage_with_reasons(target,damage,battle.location,members,reasons,cause);
        let player=&self.players[target.index()];
        if player.episode_potions>potions {
            battle.steps.push(BattleStep::Potion {player:target,item:self.content.population.potion,healed:player.body.hp-damaged_hp,hp_before:damaged_hp,hp_after:player.body.hp});
        }
        if let Life::Dead {event,..}=player.life {battle.steps.push(BattleStep::Death {player:target,event});}
    }

    // Stronger fighters draw more attention; ID order resolves cumulative ties.
    fn combat_target(&self,members:&[PlayerId],rng:&mut Pcg32)->Option<PlayerId> {
        let living=self.living_members(members);
        if living.is_empty(){return None;}
        let total:u32=living.iter().map(|&id|self.attack(id).max(1)).sum();
        let roll=rng.range(0,total);let mut cumulative=0;
        living.into_iter().find(|&id|{cumulative+=self.attack(id).max(1);roll<cumulative})
    }

    fn saved_survivors(&mut self,members:&[PlayerId],killer:PlayerId,location:LocationId,encounter:EventId) {
        let saved:Vec<_>=self.living_members(members).into_iter().filter(|&member| {
            let body=&self.players[member.index()].body;
            member!=killer&&mul_div(i64::from(body.hp),1000,i64::from(body.hp_max))<=i64::from(self.content.tuning.saved_hp_threshold)
        }).collect();
        for member in saved {
            let event=self.record("saved",vec![member,killer],location,self.players[killer.index()].weapon,None,0);
            self.chronicle[event.index()].reasons.push(Reason {reference:ReasonRef::Event(encounter),weight:1000});
            self.relation_effect(member,killer,"saved",event,None);self.apply_drift(member,"saved");
        }
    }

    #[cfg(test)]
    fn damage(&mut self,id:PlayerId,damage:u32,location:LocationId,members:&[PlayerId]) {self.damage_with_reasons(id,damage,location,members,&[],0);}

    fn damage_with_reasons(&mut self,id:PlayerId,damage:u32,location:LocationId,members:&[PlayerId],reasons:&[Reason],cause:i32) {
        if !self.players[id.index()].is_alive(){return;}
        let dealt=damage.min(self.players[id.index()].body.hp);
        self.players[id.index()].episode_damage=self.players[id.index()].episode_damage.checked_add(dealt).expect("episode damage fits");
        self.players[id.index()].body.hp-=dealt;
        if self.players[id.index()].body.hp==0 {self.die(id,location,members,members,reasons,cause);return;}
        let body=&self.players[id.index()].body;
        let threshold=mul_div(i64::from(body.hp_max),i64::from(self.players[id.index()].policy.potion_below.get()),1000);
        if i64::from(body.hp)<threshold {
            let potion=self.content.population.potion;
            if self.players[id.index()].inventory.get(&potion).copied().unwrap_or(0)>0 {
                self.consume(id,potion,1).expect("available potion");
                self.players[id.index()].episode_potions=self.players[id.index()].episode_potions.checked_add(1).expect("episode potions fit");
                self.players[id.index()].body.hp=self.players[id.index()].body.hp.saturating_add(u32::from(self.content.tuning.potion_heal)).min(self.players[id.index()].body.hp_max);
            }
        }
    }

    pub(crate) fn fight_boss(&mut self,id:PlayerId,episode:EpisodeId) {
        let location=self.players[id.index()].body.location;
        let boss=self.content.bosses.iter().filter(|boss|!self.content.is_retired(boss.id)).find(|boss|boss.location==location).expect("boss validated").clone();
        let members=self.living_members(&self.group_members(id));
        let event_start=self.chronicle.len();
        let mut battle=self.begin_battle(&members,location,episode,boss.id,boss.phases.iter().map(|phase|phase.hp).sum());
        let weapons:Vec<_>=members.iter().filter_map(|id|self.players[id.index()].weapon).collect();
        let raid=self.players[id.index()].raid.filter(|raid|self.raids[raid.index()].active);
        let prepared=raid.map(|raid|self.raids[raid.index()].prepared.clone()).unwrap_or_else(|| {
            boss.phases.iter().enumerate().filter_map(|(phase,_)|members.iter().flat_map(|&member|self.players[member.index()].beliefs.iter().map(move |belief|(member,belief))).filter(|(_,belief)|self.content.facts[belief.key.kind.index()].name=="boss-pattern"&&belief.key.a==u32::from(boss.id.0)&&belief.key.b==u32::try_from(phase+1).expect("phase fits")).max_by_key(|(member,belief)|(belief.confidence,std::cmp::Reverse(*member))).map(|(_,belief)|(u16::try_from(phase+1).expect("phase fits"),belief.value,belief.confidence))).collect()
        });
        let attempt=self.record("boss-attempt",members.clone(),location,None,None,i32::from(boss.id.0));
        let fact=self.content.facts.iter().find(|fact|fact.name=="boss-pattern").map(|fact|fact.id);
        let threshold=self.players[id.index()].policy.retreat_below;
        let mut contribution=std::collections::BTreeMap::<PlayerId,u32>::new();
        let mut rng=stream(self.seed,RngTag::Boss,u64::from(boss.id.0),u64::from(episode.0));
        let mut won=true;
        let mut killer=None;
        for (phase_index,phase) in boss.phases.iter().enumerate() {
            self.bosses[boss.id.index()].phase=u16::try_from(phase_index).expect("phase fits");
            let preparation=prepared.iter().find(|(index,_,_)|usize::from(*index)==phase_index+1);
            let surprise=preparation.map(|(_,pattern,_)|*pattern)!=Some(i32::from(phase.pattern.0));
            let phase_number=u16::try_from(phase_index+1).expect("phase fits");
            battle.steps.push(BattleStep::Phase {phase:phase_number,pattern:phase.pattern,hp:phase.hp,attack:u32::from(phase.attack),targets:phase.targets,surprise,prepared_pattern:preparation.map(|(_,pattern,_)|*pattern),prepared_confidence:preparation.map(|(_,_,confidence)|*confidence)});
            let mut reasons=vec![Reason {reference:ReasonRef::Event(attempt),weight:1000}];
            if let Some(kind)=fact {reasons.push(Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind,a:u32::from(boss.id.0),b:u32::try_from(phase_index+1).expect("phase fits")}),weight:preparation.map_or(0,|(_,_,confidence)|i32::from(confidence.get()))});}
            if surprise {let event=self.record("boss-surprise",members.clone(),location,None,None,i32::try_from(phase_index+1).expect("phase fits"));self.chronicle[event.index()].reasons.extend_from_slice(&reasons);reasons.push(Reason {reference:ReasonRef::Event(event),weight:1000});}
            let mut hp=phase.hp;
            for exchange in 0..self.content.tuning.combat_exchanges {
                for member in self.living_members(&members) {
                    let attack=self.attack(member);let before=hp;let damage=attack.min(hp);hp-=damage;
                    battle.steps.push(BattleStep::Hit(BattleHit {exchange:exchange+1,phase:Some(phase_number),attacker:BattleCombatant::Player(member),target:BattleCombatant::Boss,attack,defense:0,variance:1000,multiplier:1000,surprise:false,damage,hp_before:before,hp_after:hp}));
                    let dealt=contribution.entry(member).or_default();*dealt=dealt.checked_add(damage).expect("contribution fits");
                    if hp==0 {killer=Some(member);break;}
                }
                self.bosses[boss.id.index()].hp=hp+boss.phases.iter().skip(phase_index+1).map(|phase|phase.hp).sum::<u32>();
                if hp==0 {break;}
                let mut targeted=Vec::new();
                for _ in 0..phase.targets {
                    let available:Vec<_>=members.iter().copied().filter(|member|!targeted.contains(member)).collect();
                    let Some(target)=self.combat_target(&available,&mut rng) else {break;};targeted.push(target);
                    let variance=rng.range(u32::from(self.content.tuning.variance_min),u32::from(self.content.tuning.variance_max)+1);
                    let base=scaled(u32::from(phase.attack).saturating_sub(self.defense(target)).max(1),u16::try_from(variance).expect("variance fits")).max(1);
                    let boosted=surprise&&exchange<self.content.tuning.boss_surprise_exchanges;
                    let damage=if boosted {scaled(base,self.content.tuning.boss_surprise_multiplier)}else{base};
                    let hp=self.players[target.index()].body.hp;
                    self.record_combat_injury(target,damage.min(hp));
                    // Missing preparation is ignorance. Only extra HP lost to a wrong
                    // briefed pattern supplies evidence that misinformation hurt.
                    let extra=damage.min(hp).saturating_sub(base.min(hp));
                    if boosted&&extra>0&&let (Some(kind),Some((_,pattern,_)))=(fact,preparation) {
                        let key=FactKey {kind,a:u32::from(boss.id.0),b:u32::try_from(phase_index+1).expect("phase fits")};
                        self.record_combat_belief_harm(target,extra,damage>=hp&&base<hp,Some((key,*pattern,id)));
                    }
                    let hit=BattleHit {exchange:exchange+1,phase:Some(phase_number),attacker:BattleCombatant::Boss,target:BattleCombatant::Player(target),attack:u32::from(phase.attack),defense:self.defense(target),variance:u16::try_from(variance).expect("variance fits"),multiplier:if boosted {self.content.tuning.boss_surprise_multiplier}else{1000},surprise:boosted,damage,hp_before:hp,hp_after:hp.saturating_sub(damage)};
                    self.battle_damage(&members,&reasons,i32::from(boss.id.0),hit,&mut battle);
                }
                let living=self.living_members(&members);
                let losses=mul_div(i64::try_from(members.len()-living.len()).expect("raid fits"),1000,i64::try_from(members.len()).expect("raid fits"));
                if living.is_empty()||losses>i64::from(threshold.get()){break;}
            }
            if let Some(kind)=fact {for member in self.living_members(&members) {self.learn(member,Belief {key:FactKey {kind,a:u32::from(boss.id.0),b:u32::try_from(phase_index+1).expect("phase fits")},value:i32::from(phase.pattern.0),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}}
            if hp>0 {won=false;break;}
        }
        for item in weapons {self.items[item.index()].durability=self.items[item.index()].durability.saturating_sub(self.content.tuning.durability_per_encounter);}
        let living=self.living_members(&members);
        let cleared=won&&!living.is_empty();
        if cleared {
            let total:u32=living.iter().map(|id|contribution.get(id).copied().unwrap_or(0)).sum();
            let roll=stream(self.seed,RngTag::LastAttack,u64::from(boss.id.0),u64::from(episode.0)).range(0,total);let mut cumulative=0;
            let winner=*living.iter().find(|id|{cumulative+=contribution.get(id).copied().unwrap_or(0);roll<cumulative}).expect("raid contributed");
            let item=self.create_item(boss.reward,winner);
            if self.players[winner.index()].unique_items.len()>16 {self.transfer_item(item,ItemOwner::Location(location));}
            let last=self.record("last-attack",vec![winner],location,Some(item),None,i32::from(boss.id.0));
            let clear=self.record("boss-cleared",members.clone(),location,None,None,i32::from(boss.id.0));
            if let Some(killer)=killer {self.saved_survivors(&living,killer,location,clear);}
            for &member in &living {
                self.apply_drift(member,"clear-participation");self.apply_pending_drift(member);
                for &other in &living {if other!=member {self.relation_effect(member,other,"boss-clear",clear,None);}}
                if member!=winner {
                    self.relation_effect(member,winner,"last-attack-envy",last,None);
                    let ambition=self.content.traits.iter().find(|kind|kind.name=="ambition").and_then(|kind|self.players[member.index()].traits.get(&kind.id)).copied().unwrap_or(Permille::ZERO);
                    let envy=mul_div(i64::from(ambition.get()),1,i64::from(self.content.tuning.last_attack_envy_divisor));
                    if let Some(relation)=self.players[member.index()].relations.iter_mut().find(|relation|relation.to==winner) {relation.affinity=a2_base::Signed::new(i32::from(relation.affinity.get())-i32::try_from(envy).expect("envy fits"));}
                }
            }
            let absent:Vec<_>=self.players.iter().filter(|player|player.is_alive()&&!members.contains(&player.id)&&player.mind.goals.iter().any(|goal|self.content.goals[goal.kind.id.index()].name=="clear-boss")).map(|player|player.id).collect();
            for member in absent {self.record("clear-missed",vec![member],self.players[member.index()].body.location,None,None,i32::from(boss.id.0));}
            self.bosses[boss.id.index()].engaged_by=None;
        } else {
            self.record("boss-retreat",members.clone(),location,None,None,i32::from(boss.id.0));
            self.schedule(SimTime(self.time.0.checked_add(u32::from(self.content.tuning.boss_reset_minutes)).expect("reset time fits")),EventKind::BossReset {boss:boss.id});
        }
        let result=if cleared {BattleResult::Won}else if living.is_empty(){BattleResult::Defeated}else{BattleResult::Retreated};
        self.retain_battle(battle,event_start,result);
        if let Some(raid)=raid {self.dissolve_raid(raid);}
        if cleared {self.finish(EndReason::FloorCleared {boss:boss.id});}
    }
}

fn battle_hp_mut<'a>(combatant:BattleCombatant,players:&'a mut [(PlayerId,u32)],boss:&'a mut Option<u32>)->Option<&'a mut u32> {
    match combatant {BattleCombatant::Player(id)=>players.iter_mut().find(|(player,_)|*player==id).map(|(_,hp)|hp),BattleCombatant::Boss=>boss.as_mut()}
}

fn scaled(value:u32,multiplier:u16)->u32 {u32::try_from(mul_div(i64::from(value),i64::from(multiplier),1000)).expect("scaled combat value fits")}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_content::*;
    use crate::combat::tests::{battle_pack,boss_fixture,fixture};

    fn attribution_episode(world:&mut World,action:a2_protocol::Action) {
        for player in &mut world.players {player.activity=Some(Activity {id:EpisodeId(0),action:action.clone(),started:SimTime::ZERO,ends:SimTime(60),attribution:EpisodeAttribution::default()});}
    }

    #[test]
    fn every_boss_attempt_preserves_phase_preparation_and_outcome() {
        let mut world=boss_fixture();world.raids[0].prepared[2].1=99;
        world.fight_boss(PlayerId(0),EpisodeId(0));
        let battle=&world.battles[0];assert_eq!(battle.result,BattleResult::Won);
        let phases:Vec<_>=battle.steps.iter().filter_map(|step|if let BattleStep::Phase {phase,surprise,prepared_pattern,..}=step {Some((*phase,*surprise,*prepared_pattern))}else{None}).collect();
        assert_eq!(phases,vec![(1,false,Some(0)),(2,false,Some(1)),(3,true,Some(99))]);
        for name in ["boss-attempt","boss-surprise","boss-cleared"] {
            let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name==name).unwrap();
            assert!(battle.events.contains(&event.id));
        }
        world.validate_invariants().unwrap();
        let mut failed=boss_fixture();failed.content.bosses[0].phases[0].hp=10000;
        failed.fight_boss(PlayerId(0),EpisodeId(0));assert_eq!(failed.battles[0].result,BattleResult::Retreated);
    }

    #[test]
    fn boss_attempts_without_raids_are_retained() {
        let mut world=boss_fixture();world.raids[0].active=false;
        for player in &mut world.players {player.raid=None;}
        world.fight_boss(PlayerId(0),EpisodeId(0));
        assert_eq!(world.battles.len(),1);assert_eq!(world.battles[0].raid,None);
        assert_eq!(world.battles[0].boss,BossId(0));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn retained_battles_survive_restore_and_repeat_exactly() {
        let mut world=boss_fixture();world.content_fp=world.content.fingerprint();
        let before=world.snapshot();let content=world.content.clone();
        world.fight_boss(PlayerId(0),EpisodeId(0));
        let restored=World::restore(&content,battle_pack(),&world.snapshot()).unwrap();assert_eq!(restored.battles,world.battles);assert_eq!(restored.hash(),world.hash());
        let mut repeated=World::restore(&content,battle_pack(),&before).unwrap();repeated.fight_boss(PlayerId(0),EpisodeId(0));
        assert_eq!(repeated.hash(),world.hash());
        let mut invalid=world.clone();invalid.battles[0].events.push(EventId(u32::MAX));
        assert!(World::restore(&content,battle_pack(),&invalid.snapshot()).unwrap_err().contains("battle"));
    }

    #[test]
    fn lethal_boss_damage_cannot_be_reversed_by_a_potion() {
        let mut world=fixture(2);
        world.players[0].policy.potion_below=Permille::ONE;
        world.damage(PlayerId(0),200,LocationId(0),&[PlayerId(0),PlayerId(1)]);
        assert!(!world.players[0].is_alive());
        assert_eq!(world.players[0].inventory[&ItemKindId(1)],2);
        assert_eq!(world.items[0].owner,ItemOwner::Player(PlayerId(1)));
        assert_eq!(world.players[0].weapon,None);
        assert_eq!(world.players[0].body.hp,0);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn boss_uses_briefed_snapshot_and_stale_patterns_hurt() {
        let mut prepared=boss_fixture();let mut stale=prepared.clone();
        stale.raids[0].prepared[2].1=99;
        for member in 0..2 {stale.learn(PlayerId(member),Belief {key:FactKey {kind:FactKindId(0),a:0,b:3},value:2,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});}
        prepared.fight_boss(PlayerId(0),EpisodeId(0));stale.fight_boss(PlayerId(0),EpisodeId(0));
        assert!(matches!(prepared.ended,Some(EndReason::FloorCleared {..})));
        assert!(matches!(stale.ended,Some(EndReason::FloorCleared {..})));
        let prepared_hp:u32=prepared.players.iter().map(|player|player.body.hp).sum();
        let stale_hp:u32=stale.players.iter().map(|player|player.body.hp).sum();
        assert_eq!(prepared_hp-stale_hp,40);
        assert_eq!(stale.players[0].beliefs.iter().find(|belief|belief.key.b==3).unwrap().value,2);
        assert!(!stale.raids[0].active);assert!(stale.players.iter().all(|player|player.raid.is_none()));
        let surprise=stale.chronicle.iter().find(|event|stale.content.chronicle_kinds[event.kind.index()].name=="boss-surprise").unwrap();
        assert!(surprise.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::Belief(ref fact) if fact.b==3)));
        stale.validate_invariants().unwrap();
    }

    #[test]
    fn a_failed_attempt_observes_only_reached_phases_and_locks_until_reset() {
        let mut world=boss_fixture();world.content.bosses[0].phases[0].hp=10000;
        world.fight_boss(PlayerId(0),EpisodeId(0));
        assert_eq!(world.ended,None);
        assert_eq!(world.bosses[0].phase,0);
        assert!(world.bosses[0].hp>0);
        assert_eq!(world.bosses[0].engaged_by,Some(PlayerId(0)));
        assert_eq!(world.players[0].beliefs.len(),1);
        assert_eq!(world.players[0].beliefs[0].key.b,1);
        assert!(world.queue.iter().any(|((at,_),event)|*at==SimTime(60)&&matches!(event,EventKind::BossReset {boss:BossId(0)})));
    }

    #[test]
    fn boss_fight_potion_policy_applies_to_both_controller_kinds() {
        let mut heuristic=fixture(1);let mut external=heuristic.clone();
        heuristic.players[0].policy.potion_below=Permille::ONE;external.players[0].policy.potion_below=Permille::ONE;
        external.players[0].controller=Controller::External(0);
        heuristic.damage(PlayerId(0),150,LocationId(0),&[PlayerId(0)]);external.damage(PlayerId(0),150,LocationId(0),&[PlayerId(0)]);
        assert_eq!(heuristic.players[0].body,external.players[0].body);
        assert_eq!(heuristic.players[0].body.hp,200);
        assert_eq!(heuristic.players[0].inventory,external.players[0].inventory);
        assert_eq!(heuristic.players[0].inventory[&ItemKindId(1)],1);
    }

    #[test]
    fn a_second_group_cannot_engage_an_occupied_boss() {
        let mut world=boss_fixture();
        world.content.tuning.max_episode_minutes=360;
        world.bosses[0].engaged_by=None;
        world.raids[0].active=false;
        for player in &mut world.players {player.raid=None;}
        let fight=a2_protocol::Turn {acts:vec![],action:a2_protocol::Action::FightBoss};
        assert_eq!(world.apply(PlayerId(0),fight.clone()).action_failure,None);
        assert_eq!(world.apply(PlayerId(1),fight).action_failure,Some(a2_protocol::Failure::BossEngaged));
        assert_eq!(world.bosses[0].attempts,2);
    }

    #[test]
    fn last_attack_envy_scales_with_ambition() {
        let mut calm=boss_fixture();
        calm.content.traits.push(TraitDef {id:TraitId(0),name:"ambition".into()});
        calm.content.rel_rules.iter_mut().find(|rule|rule.name=="last-attack-envy").unwrap().respect=80;
        for player in &mut calm.players {player.traits.insert(TraitId(0),Permille::ZERO);}
        let mut ambitious=calm.clone();
        for player in &mut ambitious.players {player.traits.insert(TraitId(0),Permille::ONE);}
        calm.fight_boss(PlayerId(0),EpisodeId(0));ambitious.fight_boss(PlayerId(0),EpisodeId(0));
        let last=ambitious.chronicle.iter().find(|event|ambitious.content.chronicle_kinds[event.kind.index()].name=="last-attack").unwrap();
        let winner=last.actors[0];let loser=if winner==PlayerId(0){PlayerId(1)}else{PlayerId(0)};
        let calm_relation=calm.players[loser.index()].relations.iter().find(|relation|relation.to==winner).unwrap();
        let ambitious_relation=ambitious.players[loser.index()].relations.iter().find(|relation|relation.to==winner).unwrap();
        assert_eq!(calm_relation.affinity.get(),0);assert_eq!(ambitious_relation.affinity.get(),-100);
        assert_eq!(ambitious_relation.respect.get(),90);
    }

    #[test]
    fn an_injured_member_does_not_force_a_boss_retreat_without_losses() {
        let mut world=boss_fixture();
        world.players[0].body.hp=100;
        world.players[0].policy.retreat_below=Permille::new(900);
        world.fight_boss(PlayerId(0),EpisodeId(0));
        assert!(matches!(world.ended,Some(EndReason::FloorCleared {..})));
    }

    #[test]
    fn a_last_attack_bonus_is_preserved_when_the_winners_inventory_is_full() {
        let mut world=boss_fixture();
        for member in [PlayerId(0),PlayerId(1)] {while world.players[member.index()].unique_items.len()<16 {world.create_item(ItemKindId(0),member);}}
        world.fight_boss(PlayerId(0),EpisodeId(0));
        let award=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="last-attack").unwrap();
        assert_eq!(award.actors.len(),1);
        assert_eq!(world.items[award.item.unwrap().index()].owner,ItemOwner::Location(LocationId(0)));
        assert_eq!(world.players[award.actors[0].index()].unique_items.len(),16);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn boss_attempts_are_excluded_from_regular_combat_calibration() {
        let mut world=boss_fixture();world.fight_boss(PlayerId(0),EpisodeId(0));
        assert!(matches!(world.ended,Some(EndReason::FloorCleared {..})));
        assert_eq!(world.combat_metrics,CombatMetrics::default());
    }

    #[test]
    fn briefed_wrong_patterns_attribute_only_the_surprise_damage() {
        let mut stale=boss_fixture();stale.raids[0].prepared[2].1=99;
        attribution_episode(&mut stale,a2_protocol::Action::FightBoss);
        stale.fight_boss(PlayerId(0),EpisodeId(0));
        assert_eq!(stale.misinformation_metrics,MisinformationMetrics {injured_episodes:2,attributed_harms:2,unknown_episodes:0});
        let harms:Vec<_>=stale.chronicle.iter().filter(|event|stale.content.chronicle_kinds[event.kind.index()].name=="misinformation-harm").collect();
        assert_eq!(harms.len(),2);
        assert!(harms.iter().all(|event|event.value==20));
        let mut missing=boss_fixture();missing.raids[0].prepared.pop();
        attribution_episode(&mut missing,a2_protocol::Action::FightBoss);
        missing.fight_boss(PlayerId(0),EpisodeId(0));
        assert_eq!(missing.misinformation_metrics,MisinformationMetrics {injured_episodes:2,attributed_harms:0,unknown_episodes:2});
        assert_eq!(missing.players.iter().map(|player|player.episode_damage).collect::<Vec<_>>(),stale.players.iter().map(|player|player.episode_damage).collect::<Vec<_>>());
    }

    #[test]
    fn wrong_boss_preparation_is_not_blamed_when_base_damage_was_already_lethal() {
        let mut world=boss_fixture();world.raids[0].prepared[0].1=99;
        for player in &mut world.players {player.body.hp=5;}
        attribution_episode(&mut world,a2_protocol::Action::FightBoss);
        world.fight_boss(PlayerId(0),EpisodeId(0));
        assert!(world.players.iter().all(|player|!player.is_alive()));
        assert_eq!(world.misinformation_metrics,MisinformationMetrics {injured_episodes:2,attributed_harms:0,unknown_episodes:2});
    }

    #[test]
    fn the_killing_blow_on_the_boss_saves_a_member_at_the_authored_hp_threshold() {
        let mut world=fixture(2);
        world.content.traits.push(TraitDef {id:TraitId(0),name:"sociability".into()});
        world.content.drift.push(DriftRuleDef {id:DriftRuleId(0),name:"saved".into(),changes:vec![(TraitId(0),30)]});
        let rule=world.content.rel_rules.iter_mut().find(|rule|rule.name=="saved").unwrap();rule.trust=100;rule.affinity=150;rule.respect=60;
        world.players[0].body.hp=30;
        let clear=world.record("boss-cleared",vec![PlayerId(0),PlayerId(1)],LocationId(0),None,None,0);
        world.saved_survivors(&[PlayerId(0),PlayerId(1)],PlayerId(1),LocationId(0),clear);
        let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="saved").unwrap();
        assert_eq!(event.actors,vec![PlayerId(0),PlayerId(1)]);
        assert!(event.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(clear)));
        let relation=world.players[0].relations.iter().find(|relation|relation.to==PlayerId(1)).unwrap();
        assert_eq!(relation.trust.get(),100);assert_eq!(relation.affinity.get(),150);
        assert_eq!(world.players[0].pending_drift[&TraitId(0)],30);
    }
}
