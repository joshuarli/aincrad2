//! Combat resolution shared by every controller.
use a2_base::ids::*;
use a2_base::{Permille,SimTime};
use a2_base::fixed::mul_div;
use a2_base::rng::Pcg32;
use a2_content::ItemKind;
use a2_protocol::{Reason,ReasonRef};
use crate::state::*;
use crate::rng::{stream,RngTag};
use crate::World;

pub(crate) struct EncounterOutcome {pub wins:u16,pub retreated:bool,pub danger_share:u16}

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
            if battle.id.index()!=index||battle.time>self.time||battle.location.index()>=self.locations.len()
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
            let mut monsters=match battle.enemy {
                BattleEnemy::Monster {kind,count,hp,..}=>{
                    if kind.index()>=self.content.monsters.len()||count==0||battle.encounter_index.is_none(){return Err("battle monster violated".into());}
                    vec![hp;usize::from(count)]
                },
                BattleEnemy::Boss {kind,..}=>{
                    if kind.index()>=self.content.bosses.len()||battle.encounter_index.is_some(){return Err("battle boss violated".into());}
                    Vec::new()
                },
            };
            let mut boss_hp=None;let mut phase=None;let mut previous_exchange=0;let mut deaths=Vec::new();
            for step in &battle.steps {
                match step {
                    BattleStep::Phase {phase:number,pattern,hp,attack,targets,surprise,prepared_pattern,prepared_confidence}=>{
                        let BattleEnemy::Boss {kind,..}=battle.enemy else {return Err("battle phase has no boss".into());};
                        let previous:u16=phase.unwrap_or(0);
                        if previous.checked_add(1)!=Some(*number)||boss_hp.is_some_and(|hp|hp!=0) {return Err("battle phase order violated".into());}
                        let Some(authored)=self.content.bosses[kind.index()].phases.get(usize::from(*number)-1) else {return Err("battle phase identity violated".into());};
                        if pattern.index()>=self.content.patterns.len()||*pattern!=authored.pattern||*hp!=authored.hp||*attack!=u32::from(authored.attack)||*targets!=authored.targets
                            ||*surprise!=(*prepared_pattern!=Some(i32::from(pattern.0)))||prepared_pattern.is_some()!=prepared_confidence.is_some() {return Err("battle phase metadata violated".into());}
                        boss_hp=Some(*hp);phase=Some(*number);previous_exchange=0;
                    },
                    BattleStep::Hit(hit)=>{
                        let opposing=matches!((hit.attacker,hit.target),(BattleCombatant::Player(_),BattleCombatant::Monster(_)|BattleCombatant::Boss)|(BattleCombatant::Monster(_)|BattleCombatant::Boss,BattleCombatant::Player(_)));
                        if !opposing||hit.phase!=phase||hit.exchange<previous_exchange||hit.hp_before==0||hit.hp_after!=hit.hp_before.saturating_sub(hit.damage)
                            ||!battle_hp_mut(hit.attacker,&mut players,&mut monsters,&mut boss_hp).is_some_and(|hp|*hp>0) {
                            return Err("battle hit violated".into());
                        }
                        let Some(hp)=battle_hp_mut(hit.target,&mut players,&mut monsters,&mut boss_hp) else {return Err("battle target violated".into());};
                        if *hp!=hit.hp_before {return Err("battle hit HP continuity violated".into());}*hp=hit.hp_after;previous_exchange=hit.exchange;
                    },
                    BattleStep::Potion {player,item,healed,hp_before,hp_after}=>{
                        let Some(hp)=battle_hp_mut(BattleCombatant::Player(*player),&mut players,&mut monsters,&mut boss_hp) else {return Err("battle potion participant violated".into());};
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
            if battle.raid.is_none()&&!matches!(battle.enemy,BattleEnemy::Boss {..})&&deaths.is_empty() {return Err("routine battle was retained".into());}
            if players.iter().filter(|(_,hp)|*hp==0).count()!=deaths.len()||matches!(battle.result,BattleResult::Defeated)!=players.iter().all(|(_,hp)|*hp==0) {return Err("battle outcome violated".into());}
            if battle.result==BattleResult::Won {
                let cleared=match battle.enemy {BattleEnemy::Monster {..}=>monsters.iter().all(|hp|*hp==0),BattleEnemy::Boss {kind,..}=>boss_hp==Some(0)&&phase.map(usize::from)==Some(self.content.bosses[kind.index()].phases.len())};
                if !cleared {return Err("battle victory violated".into());}
            }
        }
        Ok(())
    }

    fn battle_equipment(&self,item:ItemId)->BattleEquipment {
        let instance=&self.items[item.index()];let kind=&self.content.items[instance.kind.index()];
        let attack=u32::from(kind.attack)+u32::from(kind.per_plus)*u32::from(instance.plus);
        BattleEquipment {item,kind:instance.kind,plus:instance.plus,durability:instance.durability,
            attack:if instance.durability==0 {scaled(attack,500)}else{attack},defense:u32::from(kind.defense)}
    }

    fn begin_battle(&self,members:&[PlayerId],location:LocationId,episode:EpisodeId,encounter_index:Option<u16>,enemy:BattleEnemy)->BattleRecord {
        let participants=self.living_members(members).into_iter().map(|id| {
            let player=&self.players[id.index()];
            BattleParticipant {player:id,level:player.body.level,hp:player.body.hp,hp_max:player.body.hp_max,fatigue:player.body.fatigue,
                attack:self.attack(id),defense:self.defense(id),combat_proficiency:self.skill(id,"combat"),searching_proficiency:if self.has_skill(id,"searching"){self.skill(id,"searching")}else{0},
                potion_count:player.inventory.get(&self.content.population.potion).copied().unwrap_or(0),potion_below:player.policy.potion_below,retreat_below:player.policy.retreat_below,
                weapon:player.weapon.map(|item|self.battle_equipment(item)),armor:player.armor.map(|item|self.battle_equipment(item))}
        }).collect();
        let raid=members.first().and_then(|id|self.players[id.index()].raid).filter(|id|self.raids[id.index()].active);
        BattleRecord {id:BattleId(u32::try_from(self.battles.len()).expect("battle count fits")),time:self.time,episode,encounter_index,location,raid,enemy,participants,steps:Vec::new(),events:Vec::new(),result:BattleResult::Unresolved}
    }

    fn retain_battle(&mut self,mut battle:BattleRecord,event_start:usize,result:BattleResult) {
        if battle.raid.is_none()&&!matches!(battle.enemy,BattleEnemy::Boss {..})&&!battle.steps.iter().any(|step|matches!(step,BattleStep::Death {..})){return;}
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

    fn living_members(&self,members:&[PlayerId])->Vec<PlayerId> {
        let mut living:Vec<_>=members.iter().copied().filter(|id|self.players[id.index()].is_alive()).collect();living.sort();living.dedup();living
    }

    // Stronger fighters draw more attention; ID order resolves cumulative ties.
    fn combat_target(&self,members:&[PlayerId],rng:&mut Pcg32)->Option<PlayerId> {
        let living=self.living_members(members);
        if living.is_empty(){return None;}
        let total:u32=living.iter().map(|&id|self.attack(id).max(1)).sum();
        let roll=rng.range(0,total);let mut cumulative=0;
        living.into_iter().find(|&id|{cumulative+=self.attack(id).max(1);roll<cumulative})
    }

    fn retreat_below(&self,members:&[PlayerId],threshold:Permille)->bool {
        self.living_members(members).iter().any(|id| {
            let body=&self.players[id.index()].body;
            mul_div(i64::from(body.hp),1000,i64::from(body.hp_max))<i64::from(threshold.get())
        })
    }

    fn danger_share(&self,members:&[PlayerId],monster:MonsterId,count:u16)->u16 {
        let level=i32::from(self.content.monsters[monster.index()].level)+i32::from(count.saturating_sub(self.content.tuning.encounter_group_danger_after).min(self.content.tuning.encounter_group_danger_cap));
        let highest=members.iter().map(|id|i32::from(self.players[id.index()].body.level)).max().expect("combat group exists");
        self.content.tuning.xp_danger.iter().filter(|(danger,_)|i32::from(*danger)<=level-highest).map(|(_,share)|*share).next_back().unwrap_or(0)
    }

    pub(crate) fn encounters(&mut self,id:PlayerId,location:LocationId,minutes:u32,rate:u16,episode:EpisodeId)->EncounterOutcome {
        let mut outcome=EncounterOutcome {wins:0,retreated:false,danger_share:0};
        let Some(table)=self.content.locations[location.index()].encounter_table else{return outcome;};
        let numerator=u64::from(rate)*u64::from(minutes);
        let whole=mul_div(i64::try_from(numerator).expect("encounters fit"),1,60);
        let mut rng=stream(self.seed,RngTag::Encounter,u64::from(id.0),u64::from(episode.0));
        let extra=rng.range(0,60)<u32::try_from(numerator%60).expect("remainder fits");
        let count=u16::try_from(whole+i64::from(extra)).expect("encounters fit").min(self.locations[location.index()].pool);
        let groups=self.content.encounter_tables[table.index()].groups.clone();
        let weight:u32=groups.iter().map(|group|u32::from(group.weight)).sum();
        let threshold=self.players[id.index()].policy.retreat_below;
        let mut danger_total=0u32;
        for index in 0..count {
            let members=self.living_members(&self.group_members(id));if members.is_empty(){break;}
            let roll=rng.range(0,weight);let mut cumulative=0;
            let group=groups.iter().find(|group|{cumulative+=u32::from(group.weight);roll<cumulative}).expect("weighted group");
            self.locations[location.index()].pool-=1;
            let share=self.danger_share(&members,group.monster,group.count);
            let battle_start=self.battles.len();
            if self.combat(&members,location,group.monster,group.count,episode,index){outcome.wins+=1;danger_total+=u32::from(share);}
            if self.retreat_below(&members,threshold)||!self.players[id.index()].is_alive() {
                outcome.retreated=true;
                let event=self.record("retreated",members.clone(),location,None,None,i32::from(group.monster.0));
                if self.battles.len()>battle_start {
                    let battle=self.battles.last_mut().expect("retained encounter");
                    battle.events.push(event);
                    // An episode can stop after a victory; only unfinished battles retreat.
                    if battle.result==BattleResult::Unresolved {battle.result=BattleResult::Retreated;}
                }
                break;
            }
        }
        if outcome.wins>0 {outcome.danger_share=u16::try_from(mul_div(i64::from(danger_total),1,i64::from(outcome.wins))).expect("danger share fits");}
        outcome
    }

    fn combat(&mut self,members:&[PlayerId],location:LocationId,monster:MonsterId,count:u16,episode:EpisodeId,index:u16)->bool {
        let definition=self.content.monsters[monster.index()].clone();
        let event_start=self.chronicle.len();
        let mut battle=self.begin_battle(members,location,episode,Some(index),BattleEnemy::Monster {kind:monster,count,level:definition.level,hp:u32::from(definition.hp),attack:u32::from(definition.attack),defense:u32::from(definition.defense)});
        let participants:Vec<_>=self.living_members(members).into_iter().map(|id|(id,self.players[id.index()].body.level)).collect();
        let party_size=u16::try_from(participants.len()).expect("party fits population limit");
        for &(_,level) in &participants {
            let band=(i32::from(level)-i32::from(definition.level),party_size);
            let counts=self.combat_metrics.bands.entry(band).or_default();
            counts.attempts=counts.attempts.checked_add(1).expect("combat attempts fit");
        }
        let share=self.danger_share(members,monster,count);
        let weapons:Vec<_>=members.iter().filter_map(|id|self.players[id.index()].weapon).collect();
        let mut monsters=vec![u32::from(definition.hp);usize::from(count)];
        let mut killer=None;
        let mut rng=stream(self.seed,RngTag::Combat,u64::from(episode.0),u64::from(index));
        let searching=members.iter().filter(|&&id|self.has_skill(id,"searching")).map(|&id|self.skill(id,"searching")).max().unwrap_or(0);
        let zone_reasons:Vec<_>=self.content.facts.iter().find(|fact|fact.name=="zone-danger").into_iter().map(|fact|Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:fact.id,a:u32::from(location.0),b:0}),weight:0}).collect();
        if !rng.roll(Permille::new(i32::from(searching))) {self.monster_exchange(members,&monsters,&mut rng,&zone_reasons,&mut battle,(0,true));}
        for exchange in 0..self.content.tuning.combat_exchanges {
            if self.living_members(members).is_empty(){break;}
            for member in self.living_members(members) {
                let Some((target_index,target))=monsters.iter_mut().enumerate().find(|(_,hp)|**hp>0) else {break;};
                let variance=rng.range(u32::from(self.content.tuning.variance_min),u32::from(self.content.tuning.variance_max)+1);
                let damage=scaled(self.attack(member).saturating_sub(u32::from(definition.defense)).max(1),u16::try_from(variance).expect("variance fits")).max(1);
                let before=*target;*target=target.saturating_sub(damage);
                battle.steps.push(BattleStep::Hit(BattleHit {exchange:exchange+1,phase:None,attacker:BattleCombatant::Player(member),target:BattleCombatant::Monster(u16::try_from(target_index).expect("monster index fits")),attack:self.attack(member),defense:u32::from(definition.defense),variance:u16::try_from(variance).expect("variance fits"),multiplier:1000,surprise:false,damage,hp_before:before,hp_after:*target}));
                if *target==0 {
                    killer=Some(member);
                    if let Some(weapon)=self.players[member.index()].weapon {self.items[weapon.index()].kills=self.items[weapon.index()].kills.checked_add(1).expect("kill count fits");}
                }
            }
            if monsters.iter().all(|hp|*hp==0){break;}
            self.monster_exchange(members,&monsters,&mut rng,&zone_reasons,&mut battle,(exchange+1,false));
        }
        for item in weapons {self.items[item.index()].durability=self.items[item.index()].durability.saturating_sub(self.content.tuning.durability_per_encounter);}
        for &(member,level) in &participants {
            if !self.players[member.index()].is_alive() {
                let band=(i32::from(level)-i32::from(definition.level),party_size);
                let counts=self.combat_metrics.bands.get_mut(&band).expect("combat attempt recorded");
                counts.deaths=counts.deaths.checked_add(1).expect("combat deaths fit");
            }
        }
        let survivors=self.living_members(members);
        if monsters.iter().any(|hp|*hp>0)||survivors.is_empty(){
            let result=if survivors.is_empty(){BattleResult::Defeated}else{BattleResult::Unresolved};
            self.retain_battle(battle,event_start,result);return false;
        }
        for &(member,level) in &participants {
            if self.players[member.index()].is_alive() {
                let wins=self.combat_metrics.wins_by_level.entry(level).or_default();
                *wins=wins.checked_add(1).expect("combat wins fit");
            }
        }
        let party_factor=self.content.tuning.party_xp[members.len().saturating_sub(1).min(self.content.tuning.party_xp.len()-1)];
        let xp=mul_div(i64::from(self.content.tuning.xp_per_level),i64::from(share),1000);
        let xp=u32::try_from(mul_div(xp,i64::from(party_factor),1000)).expect("xp fits");
        let mut rng=stream(self.seed,RngTag::Drop,u64::from(episode.0),u64::from(index));
        let col=rng.range(u32::from(definition.col_min),u32::from(definition.col_max)+1)*u32::from(count);
        let each=u32::try_from(mul_div(i64::from(col),1,i64::try_from(survivors.len()).expect("party fits"))).expect("col fits");
        let event=self.record("hunt",survivors.clone(),location,None,None,i32::from(monster.0));
        if let Some(killer)=killer {self.saved_survivors(&survivors,killer,location,event);}
        for (index,&member) in survivors.iter().enumerate() {
            let reward=each+if index==0 {col-each*u32::try_from(survivors.len()).expect("party fits")}else{0};
            self.players[member.index()].wallet=self.players[member.index()].wallet.checked_add(reward).expect("wallet fits");self.money_sources+=u64::from(reward);
            self.gain_xp(member,xp);
            let gain=u16::try_from(mul_div(i64::from(self.content.tuning.combat_skill_gain),i64::from(share),1000)).expect("skill gain fits");self.grow_skill(member,"combat",gain);
            for &other in &survivors {if other!=member {self.relation_effect(member,other,"party-hunt",event,None);}}
        }
        for _ in 0..count {for drop in &definition.drops {if rng.roll(drop.chance) {for _ in 0..drop.quantity {self.combat_drop(&survivors,location,drop.item);}}}}
        self.retain_battle(battle,event_start,BattleResult::Won);
        true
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

    fn monster_exchange(&mut self,members:&[PlayerId],monsters:&[u32],rng:&mut Pcg32,reasons:&[Reason],battle:&mut BattleRecord,exchange:(u16,bool)) {
        let BattleEnemy::Monster {kind:monster,attack,..}=battle.enemy else {panic!("monster exchange has a monster");};
        for (index,_) in monsters.iter().enumerate().filter(|(_,hp)|**hp>0) {
            let Some(target)=self.combat_target(members,rng) else {break;};
            let variance=rng.range(u32::from(self.content.tuning.variance_min),u32::from(self.content.tuning.variance_max)+1);
            let defense=self.defense(target);
            let damage=scaled(attack.saturating_sub(defense).max(1),u16::try_from(variance).expect("variance fits")).max(1);
            let hp=self.players[target.index()].body.hp;
            self.record_combat_belief_harm(target,damage.min(hp),damage>=hp,None);
            let hit=BattleHit {exchange:exchange.0,phase:None,attacker:BattleCombatant::Monster(u16::try_from(index).expect("monster index fits")),target:BattleCombatant::Player(target),attack,defense,variance:u16::try_from(variance).expect("variance fits"),multiplier:1000,surprise:exchange.1,damage,hp_before:hp,hp_after:hp.saturating_sub(damage)};
            self.battle_damage(members,reasons,i32::from(monster.0),hit,battle);
        }
    }

    fn loot_owner(&mut self,members:&[PlayerId],accept:impl Fn(&Player)->bool)->Option<PlayerId> {
        let leader=*members.first()?;
        let raid=self.players[leader.index()].raid.filter(|id|self.raids[id.index()].active);
        let party=self.players[leader.index()].party.filter(|id|self.parties[id.index()].active);
        let cursor=if let Some(id)=raid {self.raids[id.index()].loot_cursor}else if let Some(id)=party {self.parties[id.index()].loot_cursor}else{0};
        let start=usize::try_from(cursor).expect("cursor fits")%members.len();
        let selected=(0..members.len()).find(|offset|accept(&self.players[members[(start+offset)%members.len()].index()]));
        let offset=selected?;
        let next=cursor.checked_add(u32::try_from(offset+1).expect("group fits")).expect("loot cursor fits");
        if let Some(id)=raid {self.raids[id.index()].loot_cursor=next;}else if let Some(id)=party {self.parties[id.index()].loot_cursor=next;}
        Some(members[(start+offset)%members.len()])
    }

    fn combat_drop(&mut self,members:&[PlayerId],location:LocationId,kind:ItemKindId) {
        let unique=matches!(self.content.items[kind.index()].kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide);
        let owner=self.loot_owner(members,|player|if unique {player.unique_items.len()<16}else{player.inventory.get(&kind).is_some_and(|qty|*qty<u16::MAX)||(!player.inventory.contains_key(&kind)&&player.inventory.len()<24)});
        if let Some(owner)=owner {if unique {self.create_item(kind,owner);}else {*self.players[owner.index()].inventory.entry(kind).or_default()+=1;}}
        else if unique {let item=self.create_item(kind,members[0]);self.transfer_item(item,ItemOwner::Location(location));}
    }

    #[cfg(test)]
    fn damage(&mut self,id:PlayerId,damage:u32,location:LocationId,members:&[PlayerId]) {self.damage_with_reasons(id,damage,location,members,&[],0);}

    fn damage_with_reasons(&mut self,id:PlayerId,damage:u32,location:LocationId,members:&[PlayerId],reasons:&[Reason],cause:i32) {
        if !self.players[id.index()].is_alive(){return;}
        let dealt=damage.min(self.players[id.index()].body.hp);
        self.players[id.index()].episode_damage=self.players[id.index()].episode_damage.checked_add(dealt).expect("episode damage fits");
        self.players[id.index()].body.hp-=dealt;
        if self.players[id.index()].body.hp==0 {self.die(id,location,members,reasons,cause);return;}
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

    fn die(&mut self,id:PlayerId,location:LocationId,members:&[PlayerId],reasons:&[Reason],cause:i32) {
        let event=self.record("death",vec![id],location,None,None,cause);
        let reasons:Vec<_>=reasons.iter().cloned().map(|mut reason|{if reason.weight==0 && let ReasonRef::Belief(ref fact)=reason.reference {reason.weight=self.players[id.index()].beliefs.iter().find(|belief|belief.key==FactKey::from(fact)).map_or(0,|belief|i32::from(belief.confidence.get()));}reason}).collect();
        self.chronicle[event.index()].reasons.extend(reasons);
        self.players[id.index()].life=Life::Dead {at:self.time,event};
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.players[id.index()].activity=None;
        self.players[id.index()].wake_gen=self.players[id.index()].wake_gen.checked_add(1).expect("wake generation fits");
        let survivors=self.living_members(members);
        for item in self.players[id.index()].unique_items.clone() {
            let owner=self.loot_owner(&survivors,|player|player.unique_items.len()<16);
            self.transfer_item(item,owner.map(ItemOwner::Player).unwrap_or(ItemOwner::Location(location)));
            if let Some(owner)=owner {let loot=self.record("loot-after-death",vec![owner,id],location,Some(item),None,0);self.chronicle[loot.index()].reasons.push(Reason {reference:ReasonRef::Event(event),weight:1000});}
        }
        for survivor in survivors {self.apply_drift(survivor,"party-member-died");self.relation_effect(survivor,id,"party-member-died",event,None);}
        let commitments:Vec<_>=self.commitments.iter().filter(|c|matches!(c.phase,CPhase::Proposed|CPhase::Open)&&c.obligations.iter().any(|o|o.who==id)).map(|c|c.id).collect();
        for cid in commitments {let signup=matches!(self.commitments[cid.index()].proposal,a2_protocol::Proposal::RaidSignup {..});let indices:Vec<_>=self.commitments[cid.index()].obligations.iter().enumerate().filter(|(_,o)|o.status==OStatus::Pending&&(!signup||o.who==id)).map(|(index,_)|index).collect();for index in indices {self.terminal_obligation(cid,index,OStatus::Void);}}
    }

    pub(crate) fn fight_boss(&mut self,id:PlayerId,episode:EpisodeId) {
        let location=self.players[id.index()].body.location;
        let boss=self.content.bosses.iter().filter(|boss|!self.content.is_retired(boss.id)).find(|boss|boss.location==location).expect("boss validated").clone();
        let members=self.living_members(&self.group_members(id));
        let event_start=self.chronicle.len();
        let mut battle=self.begin_battle(&members,location,episode,None,BattleEnemy::Boss {kind:boss.id,hp:boss.phases.iter().map(|phase|phase.hp).sum()});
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

fn battle_hp_mut<'a>(combatant:BattleCombatant,players:&'a mut [(PlayerId,u32)],monsters:&'a mut [u32],boss:&'a mut Option<u32>)->Option<&'a mut u32> {
    match combatant {BattleCombatant::Player(id)=>players.iter_mut().find(|(player,_)|*player==id).map(|(_,hp)|hp),BattleCombatant::Monster(index)=>monsters.get_mut(usize::from(index)),BattleCombatant::Boss=>boss.as_mut()}
}

fn scaled(value:u32,multiplier:u16)->u32 {u32::try_from(mul_div(i64::from(value),i64::from(multiplier),1000)).expect("scaled combat value fits")}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_content::*;

    fn fixture(count:u16)->World {
        let mut content=Content::empty("combat-test");
        content.names=(0..count).map(|n|format!("player-{n}")).collect();
        content.population=PopulationDef {count,potion:ItemKindId(1),potion_count:2,..PopulationDef::default()};
        content.tuning=TuningDef {encounter_group_danger_after:2,encounter_group_danger_cap:2,hp_base:200,attack_per_level:10,proficiency_attack_divisor:20,xp_per_level:1000,xp_danger:vec![(-3,0),(-2,50),(-1,120),(0,200),(1,300),(2,450),(3,650)],party_xp:vec![1000,750,600,500,450,400],combat_exchanges:10,variance_min:1000,variance_max:1000,combat_skill_gain:30,durability_per_encounter:6,fatigue_penalty_at:700,fatigue_attack_multiplier:850,potion_heal:150,belief_limit:64,relationship_limit:64,boss_surprise_multiplier:3000,boss_surprise_exchanges:2,boss_reset_minutes:60,saved_hp_threshold:150,last_attack_envy_divisor:10,trait_drift_limit:200,..TuningDef::default()};
        content.locations.push(LocationDef {id:LocationId(0),name:"field".into(),kind:LocationKind::Field,safe:false,level_min:1,level_max:4,hidden:false,difficulty:0,inn_price:0,encounter_table:Some(EncounterTableId(0)),encounters_per_hour:4,spawn_pool:12,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
        content.items.push(ItemKindDef {id:ItemKindId(0),name:"weapon".into(),kind:ItemKind::Weapon, rarity:a2_content::ItemRarity::Common,attack:30,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:0,sell_price:0});
        content.items.push(ItemKindDef {id:ItemKindId(1),name:"potion".into(),kind:ItemKind::Consumable, rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:150,buy_price:0,sell_price:0});
        content.skills=vec![SkillDef {id:SkillId(0),name:"combat".into()},SkillDef {id:SkillId(1),name:"searching".into()}];
        content.monsters.push(MonsterDef {id:MonsterId(0),name:"monster".into(),level:1,hp:40,attack:15,defense:0,col_min:5,col_max:5,drops:vec![DropDef {item:ItemKindId(1),chance:Permille::ONE,quantity:1}]});
        content.encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"field".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]});
        for name in ["death","loot-after-death","retreated","boss-attempt","boss-surprise","boss-retreat","boss-cleared","last-attack","clear-missed","hunt","item-transferred","fact-learned","run-ended","saved","wrong-belief-use","misinformation-harm","misinformation-attribution-unknown"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,template:name.into(),magnitude_curve:None});}
        for name in ["party-hunt","hunted-together","party-member-died","boss-clear","last-attack-envy","saved"] {content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:10,familiarity:1,memory:false});}
        let mut world=World::new(&content,4);
        for player in &mut world.players {player.slots[1]=Some(SkillId(1));player.proficiency.insert(SkillId(1),Permille::ONE);}
        world
    }

    #[test]
    fn routine_encounters_leave_no_battle_records() {
        let mut world=fixture(1);
        assert!(world.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert!(world.battles.is_empty());
    }

    #[test]
    fn fatal_encounter_preserves_ordered_hits_and_death_receipt() {
        let mut world=fixture(1);world.players[0].body.hp=10;
        world.players[0].proficiency.insert(SkillId(1),Permille::ZERO);
        assert!(!world.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        let battle=&world.battles[0];
        assert_eq!(battle.participants[0].hp,10);
        assert_eq!(battle.participants[0].attack,40);
        assert_eq!(battle.result,BattleResult::Defeated);
        let BattleStep::Hit(hit)=&battle.steps[0] else {panic!("ambush is the first hit");};
        assert_eq!(hit.attacker,BattleCombatant::Monster(0));assert_eq!(hit.target,BattleCombatant::Player(PlayerId(0)));
        assert!(hit.surprise);assert_eq!((hit.attack,hit.defense,hit.variance,hit.damage),(15,0,1000,15));
        assert_eq!((hit.hp_before,hit.hp_after),(10,0));
        let Life::Dead {event,..}=world.players[0].life else {panic!("lethal encounter");};
        assert!(battle.events.contains(&event));assert_eq!(world.battle_for_event(event),Some(battle));
        assert!(matches!(battle.steps[1],BattleStep::Death {player:PlayerId(0),event:e} if e==event));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_won_encounter_with_one_death_is_retained() {
        let mut world=fixture(2);world.players[0].body.hp=1;
        world.players[0].proficiency.insert(SkillId(1),Permille::ZERO);world.players[1].proficiency.insert(SkillId(1),Permille::ZERO);
        world.content.monsters[0].hp=1;
        let armor=ItemKindId(u16::try_from(world.content.items.len()).unwrap());
        world.content.items.push(ItemKindDef {id:armor,name:"armor".into(),kind:ItemKind::Armor,rarity:ItemRarity::Common,attack:0,defense:100,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:0,sell_price:0});
        let item=world.create_item(armor,PlayerId(1));world.players[1].armor=Some(item);
        assert!(world.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),MonsterId(0),10,EpisodeId(0),0));
        assert!(!world.players[0].is_alive());assert!(world.players[1].is_alive());
        let battle=&world.battles[0];assert_eq!(battle.result,BattleResult::Won);assert_eq!(battle.raid,None);
        assert!(battle.steps.iter().any(|step|matches!(step,BattleStep::Death {player:PlayerId(0),..})));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn raid_encounters_preserve_healing_and_exact_player_damage() {
        let mut world=boss_fixture();world.content.monsters[0].hp=120;
        world.players[0].body.hp=100;world.players[0].policy.potion_below=Permille::ONE;
        world.players[1].body.hp=100;world.players[1].policy.potion_below=Permille::ONE;
        assert!(world.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        let battle=&world.battles[0];assert_eq!(battle.raid,Some(RaidId(0)));assert_eq!(battle.result,BattleResult::Won);
        let hits:Vec<_>=battle.steps.iter().filter_map(|step|if let BattleStep::Hit(hit)=step {Some(hit)}else{None}).collect();
        assert_eq!((hits[0].attacker,hits[0].hp_before,hits[0].hp_after),(BattleCombatant::Player(PlayerId(0)),120,80));
        assert_eq!((hits[1].attacker,hits[1].hp_before,hits[1].hp_after),(BattleCombatant::Player(PlayerId(1)),80,40));
        assert!(battle.steps.iter().any(|step|matches!(step,BattleStep::Potion {healed:115,hp_before:85,hp_after:200,..})));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn battle_searching_strength_uses_only_equipped_proficiency() {
        let mut world=boss_fixture();
        for player in &mut world.players {player.slots[1]=None;}
        assert!(world.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        let battle=&world.battles[0];assert!(battle.participants.iter().all(|participant|participant.searching_proficiency==0));
        assert!(matches!(&battle.steps[0],BattleStep::Hit(hit) if hit.surprise&&matches!(hit.attacker,BattleCombatant::Monster(_))));
    }

    #[test]
    fn victory_before_episode_retreat_keeps_its_result_and_receipt() {
        let mut world=boss_fixture();world.players[0].body.hp=100;
        world.players[0].policy.retreat_below=Permille::ONE;
        assert!(world.encounters(PlayerId(0),LocationId(0),60,4,EpisodeId(0)).retreated);
        let battle=&world.battles[0];assert_eq!(battle.result,BattleResult::Won);
        let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="retreated").unwrap();
        assert!(battle.events.contains(&event.id));world.validate_invariants().unwrap();
    }

    #[test]
    fn retreat_from_an_unfinished_raid_encounter_records_retreat() {
        let mut world=boss_fixture();world.players[0].body.hp=100;
        world.players[0].policy.retreat_below=Permille::ONE;
        world.content.monsters[0].hp=10000;world.content.monsters[0].attack=0;
        let outcome=world.encounters(PlayerId(0),LocationId(0),60,4,EpisodeId(0));
        assert!(outcome.retreated);assert_eq!(outcome.wins,0);
        let battle=&world.battles[0];assert_eq!(battle.result,BattleResult::Retreated);
        let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="retreated").unwrap();
        assert!(battle.events.contains(&event.id));world.validate_invariants().unwrap();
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
        assert!(matches!(world.battles[0].enemy,BattleEnemy::Boss {kind:BossId(0),..}));
        world.validate_invariants().unwrap();
    }

    #[test]
    fn retained_battles_survive_restore_and_repeat_exactly() {
        let mut world=boss_fixture();world.content_fp=world.content.fingerprint();
        let before=world.snapshot();let content=world.content.clone();
        world.fight_boss(PlayerId(0),EpisodeId(0));
        let restored=World::restore(&content,&world.snapshot()).unwrap();assert_eq!(restored.battles,world.battles);assert_eq!(restored.hash(),world.hash());
        let mut repeated=World::restore(&content,&before).unwrap();repeated.fight_boss(PlayerId(0),EpisodeId(0));
        assert_eq!(repeated.hash(),world.hash());
        let mut invalid=world.clone();invalid.battles[0].events.push(EventId(u32::MAX));
        assert!(World::restore(&content,&invalid.snapshot()).unwrap_err().contains("battle"));
    }

    #[test]
    fn xp_progression_changes_body_without_chronicle_emission() {
        let mut world=fixture(1);world.content.tuning.hp_per_level=20;
        world.players[0].body.hp_max=220;world.players[0].body.hp=100;
        let events=world.chronicle.clone();world.gain_xp(PlayerId(0),2500);
        assert_eq!((world.players[0].body.level,world.players[0].body.xp,world.players[0].body.hp,world.players[0].body.hp_max),(3,500,140,260));
        assert_eq!(world.chronicle,events);
    }

    #[test]
    fn authored_group_danger_changes_encounter_xp_rewards() {
        let mut w=fixture(1);w.content.tuning.encounter_group_danger_after=2;w.content.tuning.encounter_group_danger_cap=0;
        assert_eq!(w.danger_share(&[PlayerId(0)],MonsterId(0),4),200);
        w.content.tuning.encounter_group_danger_after=1;w.content.tuning.encounter_group_danger_cap=3;
        assert_eq!(w.danger_share(&[PlayerId(0)],MonsterId(0),4),650);
    }
    #[test]
    fn defeated_monsters_stop_attacking_the_group() {
        let mut world=fixture(1);
        assert!(world.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),2,EpisodeId(0),0));
        assert_eq!(world.players[0].body.hp,185);
        assert_eq!(world.items[0].kills,2);
    }

    #[test]
    fn lethal_damage_cannot_be_reversed_by_a_potion() {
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
    fn carrying_a_weak_member_cannot_create_xp() {
        let mut world=fixture(2);
        world.players[0].body.level=4;
        assert!(world.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert_eq!(world.players[0].body.xp,0);
        assert_eq!(world.players[1].body.xp,0);
        assert_eq!(world.players[1].proficiency[&SkillId(0)],Permille::ZERO);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn retreat_consumes_only_the_encounters_actually_fought() {
        let mut world=fixture(1);
        world.players[0].policy.retreat_below=Permille::ONE;
        world.players[0].body.hp=100;
        let outcome=world.encounters(PlayerId(0),LocationId(0),60,4,EpisodeId(0));
        assert!(outcome.retreated);
        assert_eq!(outcome.wins,1);
        assert_eq!(world.locations[0].pool,11);
    }

    fn boss_fixture()->World {
        let mut world=fixture(2);
        world.content.verbs.push(VerbDef {id:VerbId(0),name:"fight-boss".into(),kind:VerbKind::Action,resolver:"fight-boss".into(),describe:"Fight".into(),min_minutes:1,max_minutes:180,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
        world.content.facts.push(FactKindDef {id:FactKindId(0),name:"boss-pattern".into(),args:vec![FactType::Boss,FactType::Phase],value:FactType::Pattern,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("boss-pattern".into()),track:true,floor:0,cap:1000});
        world.content.patterns=(0..3).map(|id|PatternDef {id:PatternId(id),name:format!("pattern-{id}")}).collect();
        world.content.bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(0),phases:(0..3).map(|phase|BossPhaseDef {below_hp:Permille::ONE,pattern:PatternId(phase),hp:100,attack:10,targets:2}).collect(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:80});
        world.bosses.push(BossState {hp:300,phase:0,engaged_by:Some(PlayerId(0)),attempts:1});
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],active:true,boss:BossId(0),prepared:vec![(1,0,Permille::ONE),(2,1,Permille::ONE),(3,2,Permille::ONE)],loot_cursor:0});
        for player in &mut world.players {player.raid=Some(RaidId(0));}
        world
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
    fn combat_policies_apply_to_both_controller_kinds() {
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
    fn fair_fights_pay_a_share_of_a_level_and_party_loot_rotates() {
        let mut world=fixture(2);
        world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],pending_members:vec![],suspended:false,active:true,hunts:0,loot_cursor:0});
        for player in &mut world.players {player.party=Some(PartyId(0));}
        for episode in 0..2 {assert!(world.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),MonsterId(0),1,EpisodeId(episode),0));}
        assert_eq!(world.players[0].body.xp,300);assert_eq!(world.players[1].body.xp,300);
        assert_eq!(world.players[0].inventory[&ItemKindId(1)],3);assert_eq!(world.players[1].inventory[&ItemKindId(1)],3);
        assert_eq!(world.players[0].wallet,6);assert_eq!(world.players[1].wallet,4);
        assert_eq!(world.parties[0].loot_cursor,2);
        world.validate_invariants().unwrap();
    }


    #[test]
    fn larger_monster_groups_raise_danger_rewards() {
        for (count,xp) in [(1,200),(2,200),(3,300),(4,450)] {
            let mut world=fixture(1);
            assert!(world.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),count,EpisodeId(0),0));
            assert_eq!(world.players[0].body.xp,xp);
            assert_eq!(world.items[0].kills,u32::from(count));
        }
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
    fn the_killing_blow_saves_a_member_at_the_authored_hp_threshold() {
        let mut world=fixture(2);
        world.content.traits.push(TraitDef {id:TraitId(0),name:"sociability".into()});
        world.content.drift.push(DriftRuleDef {id:DriftRuleId(0),name:"saved".into(),changes:vec![(TraitId(0),30)]});
        let rule=world.content.rel_rules.iter_mut().find(|rule|rule.name=="saved").unwrap();rule.trust=100;rule.affinity=150;rule.respect=60;
        world.players[0].body.hp=30;world.items[0].durability=0;
        assert!(world.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        let event=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="saved").unwrap();
        assert_eq!(event.actors,vec![PlayerId(0),PlayerId(1)]);
        assert!(event.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::Event(_))));
        let relation=world.players[0].relations.iter().find(|relation|relation.to==PlayerId(1)).unwrap();
        assert_eq!(relation.trust.get(),100);assert_eq!(relation.affinity.get(),150);
        assert_eq!(world.players[0].pending_drift[&TraitId(0)],30);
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
    fn combat_metrics_count_ambush_deaths_and_nonlethal_losses() {
        let mut ambushed=fixture(1);
        ambushed.players[0].slots[1]=None;ambushed.content.monsters[0].attack=200;
        assert!(!ambushed.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert_eq!(ambushed.combat_metrics.bands[&(0,1)],EncounterCounts {attempts:1,deaths:1});
        assert!(ambushed.combat_metrics.wins_by_level.is_empty());
        let mut exhausted=fixture(1);
        exhausted.content.tuning.combat_exchanges=1;exhausted.content.monsters[0].hp=1000;
        assert!(!exhausted.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert_eq!(exhausted.combat_metrics.bands[&(0,1)],EncounterCounts {attempts:1,deaths:0});
        assert!(exhausted.combat_metrics.wins_by_level.is_empty());
    }

    #[test]
    fn combat_metrics_use_each_participants_start_level_and_surviving_wins() {
        let mut leveling=fixture(1);leveling.players[0].body.xp=950;
        assert!(leveling.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert_eq!(leveling.players[0].body.level,2);
        assert_eq!(leveling.combat_metrics.bands[&(0,1)],EncounterCounts {attempts:1,deaths:0});
        assert_eq!(leveling.combat_metrics.wins_by_level.get(&1),Some(&1));
        assert!(!leveling.combat_metrics.wins_by_level.contains_key(&2));
        let mut group=fixture(2);
        for player in &mut group.players {player.slots[1]=None;}
        group.content.monsters[0].attack=200;
        assert!(group.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert_eq!(group.combat_metrics.bands[&(0,2)],EncounterCounts {attempts:2,deaths:1});
        assert_eq!(group.combat_metrics.wins_by_level.get(&1),Some(&1));
        group.validate_invariants().unwrap();
    }

    #[test]
    fn boss_attempts_are_excluded_from_regular_combat_calibration() {
        let mut world=boss_fixture();world.fight_boss(PlayerId(0),EpisodeId(0));
        assert!(matches!(world.ended,Some(EndReason::FloorCleared {..})));
        assert_eq!(world.combat_metrics,CombatMetrics::default());
    }

    fn attribution_episode(world:&mut World,action:a2_protocol::Action) {
        for player in &mut world.players {player.activity=Some(Activity {id:EpisodeId(0),action:action.clone(),started:SimTime::ZERO,ends:SimTime(60),attribution:EpisodeAttribution::default()});}
    }

    #[test]
    fn regular_injury_is_counted_once_even_with_multiple_monster_hits() {
        let mut world=fixture(1);world.players[0].slots[1]=None;world.content.monsters[0].hp=80;
        attribution_episode(&mut world,a2_protocol::Action::Hunt {hours:1});
        assert!(world.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert_eq!(world.players[0].episode_damage,30);
        assert_eq!(world.misinformation_metrics,MisinformationMetrics {injured_episodes:1,attributed_harms:0,unknown_episodes:1});
    }

    #[test]
    fn a_lethal_ambush_preserves_selected_wrong_belief_evidence() {
        let mut world=fixture(1);world.players[0].slots[1]=None;world.content.monsters[0].attack=250;
        world.content.facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("zone-danger".into()),track:true,floor:0,cap:1000});
        attribution_episode(&mut world,a2_protocol::Action::Travel {to:LocationId(0)});
        let cause=world.record("wrong-belief-use",vec![PlayerId(0)],LocationId(0),None,None,1);
        world.chronicle[cause.index()].reasons.push(Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:FactKindId(0),a:0,b:0}),weight:0});
        let attribution=&mut world.players[0].activity.as_mut().unwrap().attribution;
        attribution.known=true;attribution.wrong_belief_causes=vec![cause];
        assert!(!world.combat(&[PlayerId(0)],LocationId(0),MonsterId(0),1,EpisodeId(0),0));
        assert!(world.players[0].activity.is_none());
        assert_eq!(world.misinformation_metrics,MisinformationMetrics {injured_episodes:1,attributed_harms:1,unknown_episodes:0});
        let harm=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="misinformation-harm").unwrap();
        assert_eq!(harm.value,200);
        assert!(harm.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(cause)));
        let Life::Dead {event,..}=world.players[0].life else {panic!("ambush must be lethal");};
        assert!(harm.id<event);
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

}
