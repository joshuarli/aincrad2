//! Encounters: who meets what in the wild, what the fight leaves on them, and what
//! winning pays. The fight itself belongs to the battle engine; the bridge carries
//! people into it and back.
use crate::tuning_trace::{SkillLearningSource,TuningEvent,EpisodeEnd,EncounterOutcome as TracedOutcome,WoundTrace};
use crate::receipt::Receipt;
use a2_content::runtime::*;
use a2_base::ids::*;
use a2_base::Permille;
use a2_base::fixed::mul_div;
use a2_battle::{ActorId,LifeState,Recorder,SideResult,SocialKind};
use a2_content::ItemKind;
use a2_content::stats::Stat;
use a2_protocol::{Reason,ReasonRef};
use crate::bridge::{FightLoot,FightRecord,FightResult,FightReward,PARTY};
use crate::state::*;
use crate::rng::RngTag;
use a2_content::DrawKind;
use crate::World;

/// The stress a person carries out of a fight. What the fight added to what they brought
/// in is scaled by how hard things land on them (`gain`, permille); what they brought is
/// theirs either way, and a fight that added nothing leaves it as it came out. `limit`
/// is the top of the scale stress is kept on, which a scaled gain does not pass.
fn stress_after(entered:&a2_battle::CombatantSetup,gauge:a2_battle::GaugeId,carried_out:i32,gain:i64,limit:i64)->i64 {
    let out=i64::from(carried_out.max(0));
    let carried_in=entered.start_gauges.iter().find(|(known,_)|*known==gauge).map_or(0,|(_,value)|i64::from(*value));
    if out<=carried_in||gain==1000 {return out;}
    (carried_in+mul_div(out-carried_in,gain,1000)).min(limit.max(out))
}

pub(crate) struct EncounterOutcome {pub wins:u16,pub retreated:bool,pub danger_share:u16}
/// How one encounter ended for the group that met it. A group that neither won nor
/// died broke off, and its episode ends there.
#[derive(Clone)]
pub(crate) struct Fought {pub won:bool,pub broke_off:bool}
/// What a group has met.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum Met {Monsters {monster:MonsterId,count:u16},Boss(BossId)}
/// How a meeting came out, and for a boss what the fight left, for whoever settles the attempt.
#[derive(Clone)]
pub(crate) struct Engaged {pub origins:Vec<crate::bridge::WoundOrigin>,pub fought:Fought,pub outcome:Option<Box<a2_battle::Outcome>>,pub party:Vec<PlayerId>}

/// Frozen admission facts survive concurrent world events and checkpoint recovery.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct PreparedEngagement {
    pub members:Vec<PlayerId>,pub party:Vec<PlayerId>,pub location:LocationId,pub met:Met,
    pub episode:EpisodeId,pub index:u16,pub decision:Option<EventId>,pub event_start:u32,
    pub outings:Vec<(ExpeditionId,u32)>,pub remedies_before:u32,pub levels:Vec<(PlayerId,u8)>,
    pub starting_hp:Vec<u32>,pub share:u16,pub frightened:Vec<(PlayerId,TraitId)>,pub setup:a2_battle::Setup,
    pub origins:Vec<crate::bridge::WoundOrigin>,
}

/// The experience someone who left a fight their side went on to win has of it. `full` is
/// what each who stayed earned, `effort` their own share of everything the party did
/// (blows landed and others mended, permille), and `party` how many went in: they have
/// `kept` of `full` in the measure their effort came to an even share, and never more.
pub(crate) fn fled_xp(full:u32,effort:u16,party:usize,kept:u16)->u32 {
    let part=(i64::from(effort)*i64::try_from(party).expect("party fits")).min(1000);
    u32::try_from(mul_div(mul_div(i64::from(full),part,1000),i64::from(kept),1000)).expect("xp fits")
}

/// Keep fractional encounter exposure until the count draw. Reducing the multiplier
/// retains the original 0..60 draw at neutral frequency and bounds every draw by 60,000.
pub(crate) fn encounter_budget(rate:u16,minutes:u32,frequency:u32)->(i64,u32,u32) {
    let (mut a,mut b)=(frequency,1000);
    while b!=0 {let remainder=a%b;a=b;b=remainder;}
    let multiplier=mul_div(i64::from(frequency),1,i64::from(a));
    let denominator=u32::try_from(60*mul_div(1000,1,i64::from(a))).expect("encounter denominator fits");
    let numerator=(i64::from(rate)*i64::from(minutes)).checked_mul(multiplier).expect("encounter exposure fits");
    let whole=mul_div(numerator,1,i64::from(denominator));
    let remainder=u32::try_from(numerator%i64::from(denominator)).expect("encounter remainder fits");
    (whole,remainder,denominator)
}

/// Adds experience and col to one person's line of a fight's receipt, making the line if
/// they had none.
pub(crate) fn record_gain(rewards:&mut Vec<FightReward>,player:PlayerId,xp:u32,col:u32) {
    let index=match rewards.binary_search_by_key(&player,|reward|reward.player) {
        Ok(index)=>index,
        Err(index)=>{rewards.insert(index,FightReward {player,xp:0,col:0,loot:Vec::new()});index},
    };
    rewards[index].xp=rewards[index].xp.checked_add(xp).expect("fight xp fits");
    rewards[index].col=rewards[index].col.checked_add(col).expect("fight col fits");
}

fn record_loot(rewards:&mut Vec<FightReward>,player:PlayerId,loot:FightLoot) {
    let index=match rewards.binary_search_by_key(&player,|reward|reward.player) {
        Ok(index)=>index,
        Err(index)=>{rewards.insert(index,FightReward {player,xp:0,col:0,loot:Vec::new()});index},
    };
    let receipt=&mut rewards[index].loot;
    match loot {
        FightLoot::Stack {kind,quantity}=>match receipt.iter_mut().find(|known|matches!(known,FightLoot::Stack {kind:known,..} if *known==kind)) {
            Some(FightLoot::Stack {quantity:known,..})=>*known=known.checked_add(quantity).expect("fight stack reward fits"),
            _=>receipt.push(FightLoot::Stack {kind,quantity}),
        },
        FightLoot::Unique {item}=>receipt.push(FightLoot::Unique {item}),
    }
}

impl World {
    pub(crate) fn living_members(&self,members:&[PlayerId])->Vec<PlayerId> {
        let mut living:Vec<_>=members.iter().copied().filter(|id|self.players[id.index()].is_alive()).collect();living.sort();living.dedup();living
    }

    fn retreat_below(&self,members:&[PlayerId],threshold:Permille)->bool {
        self.living_members(members).iter().any(|id| {
            let body=&self.players[id.index()].body;
            mul_div(i64::from(body.hp),1000,i64::from(body.hp_max))<i64::from(threshold.get())
        })
    }

    pub(crate) fn effective_monster_danger(&self,monster:MonsterId,count:u16)->i32 {i32::from(self.content.monsters[monster.index()].level)+i32::from(count.saturating_sub(self.content.tuning.encounter_group_danger_after).min(self.content.tuning.encounter_group_danger_cap))}
    fn danger_share(&self,members:&[PlayerId],monster:MonsterId,count:u16)->u16 {
        let level=self.effective_monster_danger(monster,count);
        let highest=members.iter().map(|id|i32::from(self.players[id.index()].body.level)).max().expect("combat group exists");
        self.content.tuning.xp_danger.iter().filter(|(danger,_)|i32::from(*danger)<=level-highest).map(|(_,share)|*share).next_back().unwrap_or(0)
    }

    /// What a win in open country is worth while a feast's hunt is on.
    pub(crate) fn hunt_experience(&self,location:LocationId,xp:i64)->i64 {
        if self.content.locations[location.index()].kind!=a2_content::LocationKind::Field {return xp;}
        self.content.hunt_on(self.time.day()).map_or(xp,|(_,hunt)|mul_div(xp,i64::from(hunt.experience),1000))
    }
    pub(crate) fn encounters(&mut self,id:PlayerId,location:LocationId,minutes:u32,rate:u16,episode:EpisodeId)->EncounterOutcome {
        let mut outcome=EncounterOutcome {wins:0,retreated:false,danger_share:0};
        let Some(table)=self.content.locations[location.index()].encounter_table else{return outcome;};
        let (whole,remainder,denominator)=encounter_budget(rate,minutes,self.content.encounter_frequency);
        let mut rng=self.chance_stream(RngTag::Encounter,u64::from(id.0),u64::from(episode.0));
        let extra=rng.range(self,DrawKind::EncounterCount,id,0,denominator)<remainder;
        let count=u16::try_from((whole+i64::from(extra)).min(i64::from(self.locations[location.index()].pool))).expect("encounters fit the pool");
        let mut groups=self.content.encounter_tables[table.index()].groups.clone();
        let greatest=groups.iter().map(|group|i64::from(self.content.monsters[group.monster.index()].level)*i64::from(group.count)).max().unwrap_or(1);
        for group in &mut groups {let danger=i64::from(self.content.monsters[group.monster.index()].level)*i64::from(group.count);let merit=-i32::try_from(a2_base::fixed::mul_div(danger,1000,greatest)).expect("relative danger fits");group.weight=u16::try_from(self.chance_weight(DrawKind::EncounterKind,id,u32::from(group.weight),merit)).expect("encounter weight fits");}
        let weight:u32=groups.iter().map(|group|u32::from(group.weight)).sum();
        let threshold=self.players[id.index()].policy.retreat_below;
        let mut danger_total=0u32;
        for index in 0..count {
            let members=self.living_members(&self.group_members(id));if members.is_empty(){break;}
            let roll=rng.range(self,DrawKind::EncounterKind,id,0,weight);let mut cumulative=0;
            let group=groups.iter().find(|group|{cumulative+=u32::from(group.weight);roll<cumulative}).expect("weighted group");
            self.locations[location.index()].pool-=1;
            if self.countryside_encounter(&members,location,group.monster) {continue;}
            let share=self.danger_share(&members,group.monster,group.count);
                    let fight=FightId(self.fight_count);
            let decision=self.players[id.index()].mind.intention.receipt();
            let fought=self.combat(&members,location,group.monster,group.count,episode,index,decision);
            if fought.won {outcome.wins+=1;danger_total+=u32::from(share);}
            // An episode can stop after a victory: the group won and is too hurt to go on.
            if fought.broke_off||self.retreat_below(&members,threshold)||!self.players[id.index()].is_alive() {
                outcome.retreated=true;
                // Only the living fall back: a death is told as a death, and a party's dead do not retreat with it.
                let retreaters:Vec<_>=self.living_members(&members);
                if !retreaters.is_empty() {
                    let causes=decision.into_iter().map(|event|Reason {reference:ReasonRef::Event(event),weight:1000}).collect();
                    let event=self.record_with_evidence(Receipt::Retreated {retreaters:retreaters.into_iter().collect(),monster:group.monster},location,causes,None);
                    if let Some(kept)=self.fights.iter_mut().find(|kept|kept.id==fight) {kept.events.push(event);}
                }
                break;
            }
        }
        if outcome.wins>0 {outcome.danger_share=u16::try_from(mul_div(i64::from(danger_total),1,i64::from(outcome.wins))).expect("danger share fits");}
        outcome
    }

    /// Resolves one encounter with the battle engine and applies everything it left
    /// behind: hit points, wounds, wear, what was drunk, who died, how people treated
    /// each other, and for the winners experience, col and drops.
    pub(crate) fn combat(&mut self,members:&[PlayerId],location:LocationId,monster:MonsterId,count:u16,episode:EpisodeId,index:u16,decision:Option<EventId>)->Fought {
        self.engage(members,location,Met::Monsters {monster,count},episode,index,decision).fought
    }

    /// How strong a meeting is to a company of `party_size`: as a fight reckons the pack, less as much again for the company.
    fn judged_meeting(&self,monster:MonsterId,count:u16,party_size:u16)->u16 {
        let company=i32::from(party_size.saturating_sub(self.content.tuning.encounter_group_danger_after).min(self.content.tuning.encounter_group_danger_cap));
        u16::try_from((self.effective_monster_danger(monster,count)-company).max(0)).expect("a judged meeting fits a level")
    }
    fn encounter_policy_avoids(&self,id:PlayerId,level:u16)->bool {
        let own=u16::from(self.players[id.index()].body.level);
        match self.players[id.index()].policy.encounters {a2_protocol::EncounterPolicy::AlwaysFight=>false,a2_protocol::EncounterPolicy::AvoidStronger=>level>own,a2_protocol::EncounterPolicy::TakeWeaker=>level>=own}
    }
    fn remember_encounter_disagreement(&mut self,party:&[PlayerId],leader:PlayerId,monster:MonsterId,level:u16,avoid:bool,location:LocationId,decision:Option<EventId>) {
        for &member in party {if member!=leader&&self.encounter_policy_avoids(member,level)!=avoid {
            let causes=decision.into_iter().map(|event|Reason {reference:ReasonRef::Event(event),weight:1000}).collect();
            let event=self.record_with_causes(Receipt::EncounterDisagreed {member,leader,monster,declined:i32::from(avoid)},location,Some(Vec::new()),causes,None);
            self.relation_effect(member,leader,RelRuleName::EncounterDisagreed,event,None);
        }}
    }
    /// Resolves a meeting, whatever was met, and applies everything the fight left on the
    /// people in it. What only a kind of meeting has (a hunt's experience and drops, a
    /// boss's phases and prize) is settled around this, not inside the fight.
    pub(crate) fn prepare_engagement(&mut self,members:&[PlayerId],location:LocationId,met:Met,episode:EpisodeId,index:u16,decision:Option<EventId>)->Option<PreparedEngagement> {
        let hunted=match met {Met::Monsters {monster,count}=>Some((monster,count,self.content.monsters[monster.index()].clone())),Met::Boss(_)=>None};
        let event_start=u32::try_from(self.chronicle.len()).expect("chronicle event index fits");
        let party=self.living_members(members);
        if self.tuning_trace.is_some() {for &player in &party {let armor=self.players[player.index()].armor;let equipment=[self.players[player.index()].weapon,armor.head,armor.torso,armor.arms,armor.legs,armor.shield];for item in equipment.into_iter().flatten() {self.tuning_item_used(player,item);}}}
        // The outings this fight belongs to are the ones its people are on as it begins: a fight's dead are off theirs before it is logged.
        let outings=self.outings_entering(&party).into_iter().map(|(id,at)|(id,u32::try_from(at).expect("expedition entry fits"))).collect();
        let remedies_before:u32=party.iter().map(|id|u32::from(self.players[id.index()].episode_remedies)).sum();
        let levels:Vec<_>=party.iter().map(|&id|(id,self.players[id.index()].body.level)).collect();
        let party_size=u16::try_from(party.len()).expect("party fits population limit");
        let share=hunted.as_ref().map_or(0,|&(monster,count,_)|self.danger_share(members,monster,count));
        // Whoever fears what they have met takes that into the fight with them.
        let frightened=self.frighten(&party,location,met);
        let mut setup=match met {Met::Monsters {monster,count}=>self.encounter_setup(&party,monster,count,episode,index),Met::Boss(boss)=>self.boss_setup(&party,boss,episode,index)};
        let origins=self.prepare_damage_origins(&mut setup,&party,match met {Met::Boss(boss)=>Some(boss),_=>None},episode,index);
        self.prepare_opening(&mut setup,&party,matches!(met,Met::Boss(_)),location);
        if let (Some(opening),Some((monster,count,_)))=(&setup.opening,&hunted) {
            let reading=opening.reading(&self.battle,setup.seed);
            if matches!(reading,a2_battle::tempo::Meeting::Drop(0)|a2_battle::tempo::Meeting::Ambush(0)) {
                let leader=party.iter().copied().find(|id|self.players[id.index()].party.is_some_and(|group|self.parties[group.index()].leader==*id)).or(party.first().copied());
                if let Some(leader)=leader {
                    let judged=self.judged_meeting(*monster,*count,party_size);
                    let avoid=self.encounter_policy_avoids(leader,judged);
                    self.remember_encounter_disagreement(&party,leader,*monster,judged,avoid,location,decision);
                    if avoid {
                        self.combat_metrics.tempo.declined+=1;
                        self.record(Receipt::SlippedPast {who:party.iter().copied().collect(),monster:*monster},location);
                        return None;
                    }
                }
            }
        }
        // A boss is not an encounter of a level: it is left out of what the floor's fights are calibrated by.
        if let Some((_,_,definition))=&hunted {
            for &(_,level) in &levels {
                let band=(i32::from(level)-i32::from(definition.level),party_size);
                let counts=self.combat_metrics.bands.entry(band).or_default();
                counts.attempts=counts.attempts.checked_add(1).expect("combat attempts fit");
            }
        }
        let starting_hp=party.iter().map(|id|self.players[id.index()].body.hp).collect();
        Some(PreparedEngagement {members:members.to_vec(),starting_hp,party,location,met,episode,index,decision,event_start,outings,remedies_before,levels,share,frightened,setup,origins})
    }

    pub(crate) fn engage(&mut self,members:&[PlayerId],location:LocationId,met:Met,episode:EpisodeId,index:u16,decision:Option<EventId>)->Engaged {
        let Some(prepared)=self.prepare_engagement(members,location,met,episode,index,decision) else {return Engaged {origins:Vec::new(),fought:Fought {won:false,broke_off:false},outcome:None,party:self.living_members(members)};};
        let (party,setup)=(&prepared.party,&prepared.setup);
        // Whoever fights by hand fights by the choices they have made; everyone else by habit.
        let choosers:Vec<ActorId>=party.iter().enumerate().filter(|(_,id)|self.players[id.index()].policy.fights==a2_protocol::FightMode::ByHand).map(|(slot,_)|ActorId(u16::try_from(slot).expect("party fits"))).collect();
        let choices:Vec<(ActorId,a2_battle::ActionIntent)>=self.battle_inputs.iter().filter(|input|input.episode==episode&&input.index==index).map(|input|(ActorId(input.actor),input.intent.clone())).collect();
        let outcome=if choosers.is_empty() {crate::allocation::phase(crate::allocation::Phase::Fight, || a2_battle::resolve(&self.battle,&setup,&mut a2_battle::Doctrine::new(&self.battle),Recorder::Off))}else{
            let mut deciders=crate::bridge::Chosen::new(&self.battle,&choosers,choices.iter().cloned());
            let outcome=crate::allocation::phase(crate::allocation::Phase::Fight, || a2_battle::resolve(&self.battle,&setup,&mut deciders,Recorder::Off));
            if let Some((actor,view))=deciders.waiting {
                // The fight cannot go on without a choice. Nothing of it is applied: the caller is
                // working on a copy of the world, and will throw it away on seeing the question.
                self.pending_battle=Some(crate::state::PendingBattle {player:party[usize::from(actor.0)],episode,index,actor:actor.0,view:Box::new(view),party:party.to_vec()});
                return Engaged {origins:Vec::new(),fought:Fought {won:false,broke_off:true},outcome:None,party:party.to_vec()};
            }
            outcome
        };
        self.settle_engagement(prepared,outcome,choices)
    }

    pub(crate) fn settle_engagement(&mut self,prepared:PreparedEngagement,outcome:a2_battle::Outcome,choices:Vec<(ActorId,a2_battle::ActionIntent)>)->Engaged {
        let PreparedEngagement {members,party,location,met,episode,index,decision,event_start,outings,remedies_before,levels,starting_hp,share,frightened,setup,origins}=prepared;
        let event_start=usize::try_from(event_start).expect("chronicle event index fits");
        let outings:Vec<_>=outings.into_iter().map(|(id,at)|(id,usize::try_from(at).expect("expedition entry fits"))).collect();
        let members=members.as_slice();
        let party_size=u16::try_from(party.len()).expect("party fits population limit");
        let hunted=match met {Met::Monsters {monster,count}=>Some((monster,count,self.content.monsters[monster.index()].clone())),Met::Boss(_)=>None};
        let choosers:Vec<ActorId>=choices.iter().map(|(actor,_)|*actor).collect();
        let mut harm_done=0u32;
        self.tuning_battle_support(&party,&setup,&choosers,&choices,&outcome);
        let tempo=&mut self.combat_metrics.tempo;tempo.openings+=1;
        let meeting=setup.opening.as_ref().map(|o|o.reading(&self.battle,setup.seed));
        let deaths=outcome.carryover.iter().take(party.len()).filter(|carry|!carry.alive).count() as u32;
        if matches!(meeting,Some(a2_battle::tempo::Meeting::Ambush(_))) {tempo.ambushes+=1;tempo.ambush_deaths+=deaths;} else if matches!(meeting,Some(a2_battle::tempo::Meeting::Meeting)) {tempo.meeting_deaths+=deaths;}
        if setup.opening.as_ref().is_some_and(|opening|matches!(opening.approaches[0],a2_battle::tempo::Approach::Travelling|a2_battle::tempo::Approach::Occupied|a2_battle::tempo::Approach::Roused)) {tempo.unchosen_fights+=1;tempo.unchosen_deaths+=deaths;}
        if matches!(meeting,Some(a2_battle::tempo::Meeting::Blunder)) {tempo.blunders+=1;}
        let won_side=|side:a2_battle::SideId|outcome.results.iter().any(|(id,result)|*id==side&&*result==a2_battle::SideResult::Won);
        if let Some(side)=outcome.tempo.first_blood_side {tempo.first_blood_fights+=1;tempo.first_blood_wins+=u32::from(won_side(side));}
        if let Some(side)=outcome.tempo.first_heartened_side {tempo.first_heartened_fights+=1;tempo.first_heartened_wins+=u32::from(won_side(side));}
        match outcome.tempo.turns {0=>tempo.no_turn+=1,1=>tempo.one_turn+=1,_=>tempo.several_turns+=1}
        let fight=FightId(self.fight_count);self.fight_count=self.fight_count.checked_add(1).expect("fight count fits");
        let zone_reasons:Vec<_>=self.content.runtime.fact(FactName::ZoneDanger).map(|id|&self.content.facts[id.index()]).into_iter().map(|fact|Reason {reference:ReasonRef::Belief(a2_protocol::FactRef {kind:fact.id,a:u32::from(location.0),b:0}),weight:0}).collect();
        let combatant=match met {Met::Monsters {monster,..}=>Combatant::Monster(monster),Met::Boss(boss)=>Combatant::Boss(boss)};
        // Harm taken on a briefing that was wrong about a phase the fight reached is laid to that fighter's own briefing.
        let misled:Vec<_>=party.iter().map(|&fighter|match met {Met::Boss(boss)=>self.misleading_briefing(boss,&party,fighter,&outcome),Met::Monsters {..}=>None}).collect();
        let bridge=self.bridge();
        let (weights,stress_gauge)=(bridge.retain,self.battle.core.stress);
        // Whoever is still on the field when it ends shares what was won and inherits what the dead carried.
        let held:Vec<PlayerId>=party.iter().zip(&outcome.carryover).filter(|(_,carry)|matches!(carry.status,LifeState::Active|LifeState::Downed)).map(|(id,_)|*id).collect();
        let fought_event=self.battle_nerve_outcome(&party,&setup,&outcome,location,decision);
        self.complete_guild_support(&setup,&party,&outcome);
        let stress_gain:Vec<i64>=party.iter().map(|&id|self.rate(id,Stat::StressGain)).collect();
        let stress_limit=stress_gauge.map_or(0,|gauge|i64::from(self.battle.gauges[gauge.index()].max_base));
        let mut maimed=0u32;
        let mut traced_wounds=crate::tuning_trace::observer(||if self.tuning_trace.is_some() {vec![Vec::new();party.len()]} else {Vec::new()});
        // How well whoever was bound in the fight was bound, read before the belts are settled.
        let bindings=self.fight_dressings(&party,&outcome);
        let foul=self.foul_at(location,match met {Met::Monsters {monster,..}=>self.links.monster_foul[monster.index()],Met::Boss(boss)=>self.links.boss_foul[boss.index()]});
        for (slot,&id) in party.iter().enumerate() {
            let (carry,entered)=(&outcome.carryover[slot],&setup.combatants[slot]);
            assert_eq!(carry.actor,entered.id,"carryover follows the order combatants entered in");
            let aftermath=self.aftermath_at_hp(id,carry,entered,&origins,starting_hp[slot]);
            if self.tuning_trace.is_some() {crate::tuning_trace::observer(|| {traced_wounds[slot]=aftermath.fresh.iter().map(|wound|WoundTrace {part:wound.part,wound:wound.wound,severity:wound.severity,permanent:wound.permanent}).collect();});}
            self.record_combat_belief_harm(id,aftermath.harm,!carry.alive,misled[slot]);
            let ending=crate::life::apothecary::Ending {fled:carry.status==LifeState::Fled,won:carry.alive&&matches!(carry.status,LifeState::Active|LifeState::Downed)&&outcome.results.iter().any(|(side,result)|*side==PARTY&&*result==SideResult::Won),foes:u16::try_from(setup.combatants.len().saturating_sub(party.len())).expect("an encounter fits")};
            self.settle_belt(id,location,carry,ending);
            if let Some(share)=outcome.contribution.iter().find(|share|share.actor==entered.id) {self.count_aid(id,share);}
            self.wear_equipment(id,location,carry,entered);
            // A made part that did not come back is gone for good: the loss it covered is bare again.
            for &part in &aftermath.unmade {
                let Some(at)=self.players[id.index()].fighting.injuries.iter().position(|injury|injury.part==part&&injury.prosthetic.is_some()) else {continue;};
                let item=self.players[id.index()].fighting.injuries[at].prosthetic.take().expect("found worn");
                self.destroy_item(item,crate::ledger::Loss::Lost);
                if carry.alive {self.record(Receipt::ProstheticLost {wearer:id,prosthetic:item,part:i32::from(part)},location);}
            }
            self.practise_families(id,&carry.proficiency);
            let nerve_before=self.players[id.index()].nerve.stress;
            let player=&mut self.players[id.index()];
            player.episode_damage=player.episode_damage.checked_add(aftermath.harm).expect("episode damage fits");
            harm_done=harm_done.saturating_add(aftermath.harm);
            player.body.hp=aftermath.hp;
            if entered.nerve.is_none()&&let Some(stress)=stress_gauge&&let Some((_,value))=carry.gauges.iter().find(|(gauge,_)|*gauge==stress) {player.nerve.stress=u16::try_from(stress_after(entered,stress,*value,stress_gain[slot],if self.content.nerve.levels.len()==5 {stress_limit.min(100)} else {stress_limit})).expect("stress fits");}
            if !carry.alive {self.trim_beliefs(id);continue;}
            if entered.nerve.is_none()&&let Some(cause)=self.content.stress_causes.iter().find(|row|row.name=="fight").map(|row|row.id) {self.nerve_changed(id,nerve_before,Some(cause));}
            self.retain_carried_injuries(id,carry,&origins);
            let fresh=aftermath.fresh.clone();
            for mut wound in aftermath.fresh {
                if self.players[id.index()].fighting.injuries.iter().any(|known|known.id==wound.id) {continue;}
                self.open_wound(&mut wound,foul,bindings[slot].0);
                if wound.dressing>0 {self.count_dressed(bindings[slot].1,id,wound.dressing,1,true);}
                let counts=&mut self.combat_metrics.injuries;
                let counter=if wound.permanent {maimed+=1;&mut counts.permanent}else if wound.severity>=2 {&mut counts.serious}else{&mut counts.light};
                *counter=counter.checked_add(1).expect("injury count fits");
                // Removed tissue remains injury history, with its active physiology retired.
                wound.dealt_in=Some(fought_event);
                self.players[id.index()].fighting.injuries.push(wound);
                if wound.lasting(&self.battle) {self.record_with_causes(Receipt::LastingInjury {injured:id,injury:wound.chronicle_value()},location,Some(Vec::new()),vec![crate::receipt::event_reason(fought_event)],None);}
            }
            self.after_fight_bleeding(id,&fresh,carry);
            // Active impairment is never discarded to meet a presentation budget.
            // Explicit mending retires healed entries; the chronicle retains their history.
        }
        // Whoever came through a fight with something that poisons knows the place holds one.
        if let Some(&(monster,_,_))=hunted.as_ref() {self.learn_venom(&party,location,monster);}
        // What the living watched closely enough to know better next time becomes belief:
        // seen with their own eyes, as sure as the fight left them.
        if let (Some(kind),Some(signature),Some(&(monster,_,_)))=(self.links.technique_fact,self.battle.core.signature,hunted.as_ref()) {
            let key=FactKey {kind,a:u32::from(monster.0),b:0};
            for (slot,&id) in party.iter().enumerate() {
                if !outcome.carryover[slot].alive {continue;}
                // Several techniques of one kind are one thing known about it: the surest reading stands.
                let Some(surest)=outcome.learned.iter().filter(|(actor,fact)|usize::from(actor.0)==slot&&fact.key==signature&&matches!(fact.subject,a2_battle::Subject::Ability(ability) if self.links.techniques[monster.index()].contains(&ability))).map(|(_,fact)|fact.confidence).max() else {continue;};
                let confidence=Permille::new(crate::bridge::confidence_permille(surest));
                // The fighter went in with what they already held, so the fight's reading already
                // contains it: it replaces the held confidence instead of compounding with it as
                // independent evidence would.
                match self.players[id.index()].beliefs.iter_mut().find(|belief|belief.key==key&&belief.value==1) {
                    Some(held)=>if confidence>held.confidence {held.confidence=confidence;held.source=Source::Observed;held.hops=0;held.learned=self.time;},
                    None=>self.learn(id,Belief {learned_event:None,evidence:Default::default(),key,value:1,confidence,source:Source::Observed,hops:0,learned:self.time,contested:false}),
                }
            }
        }
        for (slot,&(id,level)) in levels.iter().enumerate() {
            let carry=&outcome.carryover[slot];
            if carry.status==LifeState::Fled {
                self.combat_metrics.flights=self.combat_metrics.flights.checked_add(1).expect("flight count fits");
                self.record(Receipt::Flight {fugitive:id,opponent:combatant},location);
            }
            // Someone who went in afraid and ran or fell: the fear had its part in that.
            let fear=frightened.iter().find(|(afraid,_)|*afraid==id).map(|(_,fear)|*fear);
            let fled=carry.status==LifeState::Fled;
            if let Some(fear)=fear&&(fled||!carry.alive) {self.record(Receipt::OvercomeByFear {fighter:id,fear},location);}
            let won=carry.alive&&matches!(carry.status,LifeState::Active|LifeState::Downed)&&outcome.results.iter().any(|(side,result)|*side==PARTY&&*result==SideResult::Won);
            self.count_fared(&setup.combatants[slot],fear.is_some(),crate::fighting::Fared {died:!carry.alive,fled,won});
            if carry.alive {continue;}
            if self.players[id.index()].is_alive() {
                // The fight is what killed them, and the attempt or hunt it was fought for is what sent them in.
                let mut reasons=zone_reasons.clone();
                reasons.extend(std::iter::once(fought_event).chain(decision).map(crate::receipt::event_reason));
                self.die(id,location,members,&held,&reasons,World::battle_death_cause(carry.actor,&outcome,&origins));
            }
            if let Some(origin)=outcome.deaths.iter().find(|death|death.target==carry.actor).and_then(|death|death.origin).map(|origin|origins[origin.index()]) {
                let Life::Dead {event,..}=self.players[id.index()].life else {unreachable!("death receipt just recorded");};self.delayed_player_killing(id,origin,event,&party);
            }
            if let Some((_,_,definition))=&hunted {
                let counts=self.combat_metrics.bands.get_mut(&(i32::from(level)-i32::from(definition.level),party_size)).expect("combat attempt recorded");
                counts.deaths=counts.deaths.checked_add(1).expect("combat deaths fit");
            }
        }
        let survivors=self.living_members(&party);
        let won=outcome.results.iter().any(|(side,result)|*side==PARTY&&*result==SideResult::Won)&&!survivors.is_empty();
        let mut hunt=None;
        let mut rewards=Vec::new();
        if won&&let Some((monster,_,definition))=&hunted {
            let monster=*monster;
            let winners=self.living_members(&held);
            for &(member,level) in &levels {
                if winners.contains(&member) {
                    let wins=self.combat_metrics.wins_by_level.entry(level).or_default();
                    *wins=wins.checked_add(1).expect("combat wins fit");
                }
            }
            let slain=u32::try_from(outcome.carryover.iter().skip(party.len()).filter(|carry|carry.status==LifeState::Dead).count()).expect("monsters fit");
            let party_factor=self.content.tuning.party_xp[members.len().saturating_sub(1).min(self.content.tuning.party_xp.len()-1)];
            let xp=mul_div(i64::from(self.content.tuning.encounter_xp),i64::from(share),1000);
            let xp=mul_div(xp,i64::from(self.content.tuning.xp_to_next(u8::try_from(definition.level.max(1)).expect("a creature level fits the XP curve"))),i64::from(self.content.tuning.xp_first_level));
            let xp=self.hunt_experience(location,xp);
            let xp=u32::try_from(mul_div(xp,i64::from(party_factor),1000)).expect("xp fits");
            let mut rng=self.chance_stream(RngTag::Drop,u64::from(episode.0),u64::from(index));
            let col=rng.range(self,DrawKind::DropCol,winners[0],definition.col_min,definition.col_max+1).checked_mul(slain).expect("kill pay fits");
            let each=u32::try_from(mul_div(i64::from(col),1,i64::try_from(winners.len()).expect("party fits"))).expect("col fits");
            rewards=Vec::with_capacity(winners.len());
            let causes=decision.into_iter().map(|event|Reason {reference:ReasonRef::Event(event),weight:1000}).collect();
            let event=self.record_with_evidence(Receipt::Hunt {hunters:winners.iter().copied().collect(),opponent:combatant},location,causes,None);hunt=Some(event);
            for (position,&member) in winners.iter().enumerate() {
                let reward=each+if position==0 {col-each*u32::try_from(winners.len()).expect("party fits")}else{0};
                self.players[member.index()].wallet=self.players[member.index()].wallet.checked_add(reward).expect("wallet fits");self.money_sources+=u64::from(reward);self.ledger.money_source(crate::ledger::MoneySource::Monster,u64::from(reward));self.note_group_earnings(member,reward);
                let gained=self.gain_xp(member,xp);
                rewards.push(FightReward {player:member,xp:gained,col:reward,loot:Vec::new()});
                let gain=u16::try_from(a2_base::fixed::ceil_div(i64::from(self.content.tuning.combat_skill_gain)*i64::from(share),1000)).expect("skill gain fits");self.grow_skill(member,a2_content::runtime::SkillName::Combat,gain,SkillLearningSource::Combat,None);
                for &other in &winners {if other!=member {self.relation_effect(member,other,RelRuleName::PartyHunt,event,None);}}
            }
            // Whoever ran before it was won has part of the experience and none of the takings.
            for (slot,&member) in party.iter().enumerate() {
                if outcome.carryover[slot].status!=LifeState::Fled||!self.players[member.index()].is_alive() {continue;}
                let earned=fled_xp(xp,outcome.contribution[slot].effort_share,party.len(),self.content.tuning.fled_xp_share);
                if earned>0 {let gained=self.gain_xp(member,earned);rewards.push(FightReward {player:member,xp:gained,col:0,loot:Vec::new()});}
            }
            rewards.sort_by_key(|reward|reward.player);
            // Whoever did most of the work has a claim on what falls, whoever's turn it is to take it.
            let claim=u16::try_from(self.bridge().loot_claim.clamp(0,1000)).expect("clamped");
            let claimant=outcome.contribution.iter().take(party.len()).filter(|share|share.damage_share>=claim).max_by_key(|share|(share.damage_share,std::cmp::Reverse(share.actor))).map(|share|party[usize::from(share.actor.0)]).filter(|id|winners.contains(id));
            // Each fallen creature is judged by its own body: a key falls only from one the
            // fight left as the key needs, whatever became of the others.
            let mut spoiled=Vec::new();
            for fallen in outcome.carryover.iter().skip(party.len()).filter(|carry|carry.status==LifeState::Dead) {
                for drop in &definition.drops {if rng.roll(self,DrawKind::DropItem,winners[0],drop.chance)&&self.body_yields(monster,drop.item,fallen) {for _ in 0..drop.quantity {
                    if let Some((owner,loot))=self.combat_drop(&winners,location,drop.item,claimant.map(|by|(by,monster))) {record_loot(&mut rewards,owner,loot);}
                }}}
                self.key_drops(&winners,location,monster,fallen,&mut rng,&mut spoiled);
                self.game_drops(&winners,monster,&mut rng);
            }
            self.note_spoiled(&winners,location,&spoiled);
        }
        // What people did to each other, as the engine's rules saw it.
        let who=|actor:ActorId|party.get(usize::from(actor.0)).copied();
        let mut fight_cause=vec![Reason {reference:ReasonRef::Event(fought_event),weight:1000}];
        fight_cause.extend(hunt.or(decision).into_iter().map(|event|Reason {reference:ReasonRef::Event(event),weight:1000}));
        if won&&outcome.tempo.behind[0] {self.record_with_evidence(Receipt::FightComeback {who:survivors.iter().copied().collect()},location,fight_cause.clone(),None);}
        if outcome.results.iter().any(|(side,result)|*side==PARTY&&*result==SideResult::Fled)&&!survivors.is_empty() {self.record_with_evidence(Receipt::FightRout {who:survivors.iter().copied().collect()},location,fight_cause.clone(),None);}
        if outcome.results.iter().any(|(side,result)|*side==PARTY&&matches!(result,SideResult::Lost|SideResult::Fled|SideResult::Surrendered))&&outcome.tempo.behind[1]&&!party.is_empty() {
            let leader=setup.combatants.iter().take(party.len()).position(|actor|actor.leader).unwrap_or(0);
            self.record_with_evidence(Receipt::FightCollapse {leader:party[leader],companions:party.iter().enumerate().filter(|(slot,_)|*slot!=leader).map(|(_,id)|*id).collect()},location,fight_cause.clone(),None);
        }
        let mut social=0u32;
        for act in &outcome.social {
            let Some(subject)=who(act.subject) else {continue;};
            match (act.kind,act.object.and_then(who)) {
                (SocialKind::AllyRescued,Some(saved))=>{
                    self.combat_metrics.rescues=self.combat_metrics.rescues.checked_add(1).expect("rescue count fits");
                    if !self.players[saved.index()].is_alive() {continue;}
                    let event=self.record_with_evidence(Receipt::Saved {saved,rescuer:subject,weapon:(self.players[subject.index()].weapon),opponent:combatant},location,fight_cause.clone(),None);
                    self.medic_saved(subject,saved,location);
                    self.relation_effect(saved,subject,RelRuleName::Saved,event,None);self.witness_incidents(event,&[saved]);self.apply_drift(saved,DriftName::Saved);event
                },
                (SocialKind::AllyAbandoned,Some(left))=>{
                    let event=self.record_with_evidence(Receipt::Abandoned {abandoned:left,deserter:subject,opponent:combatant},location,fight_cause.clone(),None);
                    for &witness in &survivors {if witness!=subject {self.relation_effect(witness,subject,RelRuleName::Abandoned,event,None);self.witness_incidents(event,&[witness]);}}
                    event
                },
                (SocialKind::FriendlyFire,Some(struck))=>{
                    let event=self.record_with_evidence(Receipt::FriendlyFire {victim:struck,striker:subject},location,fight_cause.clone(),None);
                    if self.players[struck.index()].is_alive() {self.relation_effect(struck,subject,RelRuleName::FriendlyFire,event,None);}
                    event
                },
                (SocialKind::MercyShown,Some(spared))=>{
                    let event=self.record_with_evidence(Receipt::Mercy {spared,merciful:subject},location,fight_cause.clone(),None);
                    if self.players[spared.index()].is_alive() {self.relation_effect(spared,subject,RelRuleName::Spared,event,None);}
                    event
                },
                (SocialKind::TurnedFight,_)=>self.record_with_evidence(Receipt::TurnedFight {who:subject},location,fight_cause.clone(),None),
                (SocialKind::Heartened,Some(lifted))=>{let event=self.record_with_evidence(Receipt::Heartened {who:subject,companion:lifted},location,fight_cause.clone(),None);self.relation_effect(lifted,subject,RelRuleName::Heartened,event,None);event},
                (SocialKind::LostHeartFirst,_)=>self.record_with_evidence(Receipt::LostHeartFirst {who:subject},location,fight_cause.clone(),None),
                (SocialKind::Surrendered,_)=>self.record_with_evidence(Receipt::Surrender {surrenderer:subject,opponent:combatant},location,fight_cause.clone(),None),
                _=>continue,
            };
            social+=1;
        }
        let deaths=u32::try_from(party.len()-survivors.len()).expect("party fits");
        let raid=party.first().and_then(|id|self.players[id.index()].raid).filter(|id|self.raids[id.index()].active);
        let significance=deaths*weights.death+maimed*weights.maimed+u32::from(raid.is_some())*weights.raid+social*weights.social;
        let result=if won {FightResult::Won}else if survivors.is_empty() {FightResult::Defeated}else if outcome.stalled {FightResult::Stalemate}else{FightResult::Fled};
        self.fought_together(&party,&setup);
        let events:Vec<EventId>=self.chronicle.range(event_start..).filter(|event|event.location==location&&event.actors.iter().any(|id|party.contains(id))).map(|event|event.id).collect();
        // The dead are off their outing as soon as they are counted lost, but what the fight
        // records of them afterwards is still of the outing it was fought on.
        for &event in &events {
            if self.chronicle[event.index()].expedition.is_some() {continue;}
            let Some(outing)=self.outing_of_event(&outings,event) else {continue;};
            self.chronicle[event.index()].expedition=Some(outing);
            let (kind,value)=(self.chronicle[event.index()].kind,self.chronicle[event.index()].value);
            if let Some(name)=self.content.runtime.chronicle_name(kind) {self.expedition_event(outing,name,event,value);}
        }
        // A boss fight is always worth keeping: it is the floor's one fight everyone will ask about.
        let (monster,count,boss,significance)=match met {
            Met::Monsters {monster,count}=>(monster,count,None,significance),
            Met::Boss(boss)=>(self.content.bosses[boss.index()].sentinel,1,Some(boss),significance.max(weights.raid.max(1))),
        };
        let remedies=u16::try_from(party.iter().map(|id|u32::from(self.players[id.index()].episode_remedies)).sum::<u32>().saturating_sub(remedies_before)).unwrap_or(u16::MAX);
        let (xp,col)=rewards.iter().fold((0u32,0u32),|(xp,col),reward|(xp.saturating_add(reward.xp),col.saturating_add(reward.col)));
        if self.tuning_trace.is_some() {crate::tuning_trace::observer(|| {
            let effective_danger=Some(self.effective_monster_danger(monster,count));
            for (slot,&(player,starting_level)) in levels.iter().enumerate() {
                let reward=rewards.iter().find(|reward|reward.player==player);
                let actor_outcome=match outcome.carryover[slot].status {LifeState::Active=>TracedOutcome::Active,LifeState::Downed=>TracedOutcome::Downed,LifeState::Fled=>TracedOutcome::Fled,LifeState::Dead=>TracedOutcome::Dead,LifeState::Surrendered=>TracedOutcome::Surrendered};
                self.tuning_event(TuningEvent::Encounter {fight,episode:Some(episode),index,time:self.time,player,starting_level,effective_danger,monster:Some(monster),count,location,boss,party_size,nonlethal:false,result,actor_outcome,xp:reward.map_or(0,|reward|reward.xp),col:reward.map_or(0,|reward|reward.col),new_wounds:std::mem::take(&mut traced_wounds[slot]),combat_ticks:outcome.duration});
            }
        });}
        crate::tuning_trace::observer(||drop(traced_wounds));
        self.retain_fight(FightRecord {id:fight,started:self.time,time:self.time,episode,encounter_index:index,location,raid,expedition:outings.first().map(|(id,_)|*id),monster,count,boss,players:party.clone(),setup,result,events,significance,digest:outcome.state_digest,choices,rewards});
        let kept=self.fights.iter().any(|kept|kept.id==fight);
        self.expedition_fought(&outings,crate::expedition::Fought {fight,place:location,monster,count,boss,result,harm:harm_done,remedies,xp,col,kept});
        let fought=Fought {won,broke_off:!won&&!survivors.is_empty()};
        Engaged {origins,fought,outcome:boss.map(|_|Box::new(outcome)),party}
    }

    pub(crate) fn loot_owner(&mut self,members:&[PlayerId],accept:impl Fn(&Player)->bool)->Option<PlayerId> {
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

    /// Hands one drop to whoever's turn it is. A thing of its own (a blade, a coat) keeps
    /// where it came from: `won` is who did most to win it and from what. When the turn
    /// falls to someone else, the one with the claim sees it go, and remembers.
    pub(crate) fn combat_drop(&mut self,members:&[PlayerId],location:LocationId,kind:ItemKindId,won:Option<(PlayerId,MonsterId)>)->Option<(PlayerId,FightLoot)> {
        // Bulk and ingredients are never things: they go straight to a stock or a pantry.
        if self.store_drop(members,kind) {return None;}
        // A remedy or a field tool that falls is as plain as a shop's, and goes with what its taker carries at a grade.
        if self.content.items[kind.index()].kind==ItemKind::Consumable {
            let content=self.content.clone();
            let (plain,good)=(a2_content::making::PLAIN,a2_protocol::Good::Graded {kind,grade:a2_content::making::PLAIN,qty:1});
            let owner=self.loot_owner(members,|player|(player.larder.pantry.len()<crate::life::MAX_PANTRY||player.larder.pantry.iter().any(|held|(held.kind,held.grade)==(kind,plain)))&&crate::life::apothecary::fits(&content,player,&good));
            let Some(owner)=owner else {if let Some(&first)=members.first() {self.left_behind(first,location,kind);}return None;};
            self.add_graded(owner,kind,plain,1, Some(crate::ledger::Source::Dropped)).expect("whoever takes it has room for it");
            return Some((owner,FightLoot::Stack {kind,quantity:1}));
        }
        let unique=matches!(self.content.items[kind.index()].kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Guide|ItemKind::Book);
        let content=self.content.clone();
        // A key goes first to whoever in the group is after it.
        let company=self.fighting_group(members);
        let designated=company.and_then(|group|match self.groups[group.index()].loot {
            a2_protocol::GroupLoot::ByTurn=>None,
            a2_protocol::GroupLoot::ByClaim=>won.map(|(who,_)|who),
            a2_protocol::GroupLoot::ToTheStore=>self.groups[group.index()].leader.filter(|leader|members.contains(leader)),
        }).filter(|who|unique&&crate::life::apothecary::thing_fits(&content,&self.players[who.index()]));
        let owner=if let Some(seeker)=self.key_seeker(members,kind) {Some(seeker)} else if designated.is_some() {designated} else {self.loot_owner(members,|player|if unique {crate::life::apothecary::thing_fits(&content,player)}else{(player.inventory.get(&kind).is_some_and(|qty|*qty<u16::MAX)||(!player.inventory.contains_key(&kind)&&i64::try_from(player.inventory.len()).expect("stacks fit")<MAX_STACK_KINDS))&&crate::life::apothecary::fits(&content,player,&a2_protocol::Good::Items {kind,qty:1})})};
        if let Some(owner)=owner {
            if unique {
                let item=self.create_item(kind,owner, crate::ledger::Source::Dropped);self.items[item.index()].won=won;
                if let Some(group)=company.filter(|group|self.groups[group.index()].loot==a2_protocol::GroupLoot::ToTheStore) {self.carry_group_loot(group,owner,item);}
                if let Some((claimant,_))=won&&claimant!=owner {
                    let event=self.record(Receipt::LootClaim {claimant,recipient:owner,piece:item},location);
                    self.relation_effect(claimant,owner,RelRuleName::LootEnvy,event,None);
                }
                Some((owner,FightLoot::Unique {item}))
            }else {*self.players[owner.index()].inventory.entry(kind).or_default()+=1;self.ledger.item_source(kind,crate::ledger::Source::Dropped,1);self.tuning_good_added(owner,crate::tuning_trace::TraceGood::Items(kind),1,Some(crate::ledger::Source::Dropped));self.key_gained(owner,kind,location);Some((owner,FightLoot::Stack {kind,quantity:1}))}
        }
        else {
            // Nobody had a place for it: it lies where it fell.
            if let Some(&first)=members.first() {self.left_behind(first,location,kind);}
            if unique {let item=self.create_item(kind,members[0], crate::ledger::Source::Dropped);self.items[item.index()].won=won;self.transfer_item(item,ItemOwner::Location(location));}else{self.ledger.item_source(kind,crate::ledger::Source::Dropped,1);self.ledger.item_loss(kind,crate::ledger::Loss::Discarded,1);}None}
    }

    /// Adds a world-awarded boss drop to its fight's receipt, where the fight was kept: one
    /// that mattered less than every fight already kept has no record to add to.
    pub(crate) fn record_fight_loot(&mut self,fight:FightId,player:PlayerId,loot:FightLoot) {
        if let Some(record)=self.fights.iter_mut().find(|record|record.id==fight) {record_loot(&mut record.rewards,player,loot);}
    }

    /// Death: the receipt and its reasons, what the dead carried passing to `heirs` (or
    /// lying where they fell), and what it does to everyone in `members` still alive.
    pub(crate) fn die(&mut self,id:PlayerId,location:LocationId,members:&[PlayerId],heirs:&[PlayerId],reasons:&[Reason],cause:DeathCause) {
        let danger=reasons.iter().find_map(|reason|match &reason.reference {ReasonRef::Belief(fact)=>Some(FactKey::from(fact)),_=>None});
        let believed=danger.and_then(|key|self.players[id.index()].beliefs.iter().find(|belief|belief.key==key).map(|belief|belief.value));
        let mut causes=reasons.to_vec();
        if let Some(harm)=self.players[id.index()].activity.as_ref().and_then(|activity|activity.attribution.harm) {causes.push(Reason {reference:ReasonRef::Event(harm),weight:1000});}
        let event=self.record_with_causes(Receipt::Death {who:id,cause,danger:(danger).map(|value|value),believed_danger:believed},location,None,causes,None);
        let fame_before=self.held_fame(id);
        self.players[id.index()].fighting.life=Some(a2_battle::LifeState::Dead);self.players[id.index()].fighting.stabilized_ticks=0;self.players[id.index()].life=Life::Dead {at:self.time,event};self.wanted_board.take();self.update_held_fame(id,fame_before);self.death_romance(id);self.tuning_nerve_state(id);
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.current_episode_ended(id,EpisodeEnd::Death);
        self.cancel_picnic_on_death(id);
        self.players[id.index()].activity=None;self.activity_changed(id);self.tuning_activity_state(id);
        self.players[id.index()].wake_gen=self.players[id.index()].wake_gen.checked_add(1).expect("wake generation fits");
        let (survivors,heirs)=(self.living_members(members),self.living_members(heirs));
        for item in self.players[id.index()].unique_items.clone() {
            let owner=self.loot_owner(&heirs,|player|player.unique_items.len()<16);
            self.transfer_item(item,owner.map(ItemOwner::Player).unwrap_or(ItemOwner::Location(location)));
            if let Some(owner)=owner {self.record_with_evidence(Receipt::LootAfterDeath {heir:owner,deceased:id,piece:item},location,vec![Reason {reference:ReasonRef::Event(event),weight:1000}],None);}
        }
        for survivor in survivors {self.apply_drift(survivor,DriftName::PartyMemberDied);self.relation_effect(survivor,id,RelRuleName::PartyMemberDied,event,None);self.learn_death(survivor,id);self.strain(survivor,a2_content::stats::StressCauseName::SawDeath);}
        let mut reader=self.standing.commitments.reader();
        let commitments:Vec<_>=self.live_commitments.refresh(&self.standing.commitments).iter().filter_map(|open|reader.get(open.index())).filter(|c|!matches!(c.proposal,a2_protocol::Proposal::Membership)&&c.obligations.iter().any(|o|o.who==id)).map(|c|c.id).collect();
        for cid in commitments {let signup=matches!(self.standing.commitments.get(cid.index()).expect("commitment ID is valid").proposal,a2_protocol::Proposal::RaidSignup {..});let indices:Vec<_>=self.standing.commitments.get(cid.index()).expect("commitment ID is valid").obligations.iter().enumerate().filter(|(_,o)|o.status==OStatus::Pending&&(!signup||o.who==id)).map(|(index,_)|index).collect();for index in indices {self.terminal_obligation(cid,index,OStatus::Void);}}
        self.life_death(id);
        // Last, so that everything their death set going is told as part of the outing they died on.
        self.expedition_lost(id);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use a2_base::SimTime;
    use a2_protocol::{Action,Failure};
    use a2_content::*;
    use a2_battle::ActorId;
    use a2_battle::num::pm;

    #[test]
    fn encounter_frequency_halves_the_expected_count_including_odd_rates() {
        for rate in [1,3,5,19] {
            let (whole,remainder,denominator)=encounter_budget(rate,60,500);
            assert_eq!(denominator,120);
            let counts:Vec<_>=(0..denominator).map(|draw|whole+i64::from(draw<remainder)).collect();
            assert_eq!(counts.iter().sum::<i64>()*2,i64::from(rate)*i64::from(denominator));
            assert!(counts.iter().any(|count|*count>0),"an odd hourly rate remains live");
            assert_eq!(counts.iter().max().unwrap()-counts.iter().min().unwrap(),1);
        }
    }

    #[test]
    fn encounter_frequency_neutral_keeps_the_original_budget_and_draw_range() {
        for rate in [0,1,3,19,u16::MAX] {
            for minutes in [0,1,30,59,60,61,360] {
                let numerator=i64::from(rate)*i64::from(minutes);
                let (whole,remainder,denominator)=encounter_budget(rate,minutes,1000);
                assert_eq!((whole,i64::from(remainder),denominator),(mul_div(numerator,1,60),numerator%60,60));
            }
        }
    }

    #[test]
    fn encounter_frequency_zero_produces_no_encounters() {
        let (whole,remainder,denominator)=encounter_budget(u16::MAX,u32::MAX,0);
        for draw in 0..denominator {assert_eq!(whole+i64::from(draw<remainder),0);}
    }

    #[test]
    fn encounter_frequency_applies_the_finite_pool_before_narrowing_the_count() {
        let mut world=fixture(1);
        world.locations[0].pool=1;
        let _=world.encounters(PlayerId(0),LocationId(0),u32::MAX,u16::MAX,EpisodeId(0));
        assert_eq!(world.locations[0].pool,0);
        assert_eq!(world.combat_metrics.bands.values().map(|counts|counts.attempts).sum::<u32>(),1);
    }

    #[test]
    fn encounter_frequency_preserves_sub_hour_fractional_exposure() {
        for (rate,minutes,frequency) in [(1,1,500),(3,17,500),(7,29,333),(11,59,1500)] {
            let (whole,remainder,denominator)=encounter_budget(rate,minutes,frequency);
            let total=(0..denominator).map(|draw|whole+i64::from(draw<remainder)).sum::<i64>();
            assert_eq!(total*60*1000,i64::from(rate)*i64::from(minutes)*i64::from(frequency)*i64::from(denominator));
            assert!(denominator<=60_000);
        }
    }

    /// The compiled Floor 1 battle rules, built once: encounters in these tests are real fights. The people in them have no practice written down
    /// and are not meant for beginners, so what being new to fighting costs is left out; `someone_new_to_fighting_...` is where it is tried.
    pub(crate) fn battle_pack()->&'static a2_battle::BattlePack {
        static PACK:std::sync::OnceLock<a2_battle::BattlePack>=std::sync::OnceLock::new();
        PACK.get_or_init(|| {let mut pack=shipped_battle_pack();pack.bridge.as_mut().expect("the shipped rules have a bridge").untried=None;pack})
    }
    fn shipped_battle_pack()->a2_battle::BattlePack {
        a2_cardinal::battle::compile_battle_unlocked(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).expect("the battle rules compile").0
    }

    #[test]
    fn someone_new_to_fighting_enters_a_fight_short_and_makes_it_up_by_practice_alone() {
        let content=fixture_content(1);let pack=shipped_battle_pack();
        let untried=pack.bridge.as_ref().unwrap().untried.expect("the shipped rules say what being new costs");
        let mut world=World::new(&content,&pack,71);
        let mut enters=|known:i32,level:u8| {
            world.players[0].body.level=level;world.players[0].proficiency.insert(world.content.runtime.skill(SkillName::Combat).unwrap(),Permille::new(known));
            let setup=world.combatant(PlayerId(0),a2_battle::ActorId(0),false,&[]);
            setup.attributes.iter().find(|(attribute,_)|*attribute==untried.attribute).unwrap().1
        };
        let practised=enters(untried.until,1);
        assert_eq!(enters(1000,1),practised,"there is nothing more to make up past that");
        assert_eq!(enters(0,1),practised-untried.points);
        assert_eq!(enters(untried.until-1,1),practised-1,"the last of it goes with the last of the practice");
        assert_eq!(enters(untried.until/2,1),practised-(untried.points+1)/2);
        assert!(enters(0,2)>enters(0,1)&&enters(0,2)<enters(untried.until,2),"a level is worth what it was, and practises nobody");
    }

    #[test]
    fn a_journal_says_a_lasting_injury_in_words() {
        let content=fixture_content(1);
        let mut world=world_of(&content);world.queue.clear();crate::tests::tell(&mut world,&[("lasting-injury","{injured} came away from {loc} with {injury}.")]);
        // The first wound in the first part of a person, and then that part gone.
        for value in [1<<8,0] {world.record(Receipt::LastingInjury {injured:PlayerId(0),injury:value},LocationId(0));}
        let told:Vec<_>=world.journal(PlayerId(0)).into_iter().map(|entry|entry.text).collect();
        let (part,wound)=(battle_pack().bodies[battle_pack().species[battle_pack().bridge.as_ref().unwrap().player_species.index()].body.index()].parts[0].name.replace('-'," "),battle_pack().wounds[0].name.replace('-'," "));
        assert_eq!(told.len(),2);
        assert!(told[0].starts_with("player-0 came away from field with ")&&told[0].ends_with(&format!("{wound} in the {part}.")),"{}",told[0]);
        assert_eq!(told[1],format!("player-0 came away from field with the loss of the {part}."));
    }

    /// A small world whose monsters and gear carry Floor 1 names, so the battle pack knows them.
    pub(crate) fn fixture(count:u16)->World {world_of(&fixture_content(count))}

    pub(crate) fn world_of(content:&Content)->World {
        let mut world=World::new(content,battle_pack(),4);
        for player in &mut world.players {player.policy.encounters=a2_protocol::EncounterPolicy::AlwaysFight;player.slots[1]=Some(SkillId(1));player.proficiency.insert(SkillId(1),Permille::ONE);}
        world
    }

    pub(crate) fn fixture_content(count:u16)->Content {
        let mut content=crate::tests::empty_content("combat-test");
        content.names=(0..count).map(|n|format!("player-{n}")).collect();
        content.population=PopulationDef {gender_weights:vec![(a2_base::Gender::Man,1),(a2_base::Gender::Woman,1)],count,kit:vec![(ItemKindId(1),2)],..PopulationDef::default()};
        // The draught everyone carries is a quick draught, and there is a belt to hang it on.
        content.remedies.push(RemedyDef {item:ItemKindId(1),kind:RemedyKind::QuickDraught,potency:1000,heals:150,eases:0,condition:None});content.apothecary.belt_places=4;content.give_blank_background();
        // As in the shipped tuning, the fall of the highest boss ends the run.
        content.tuning=TuningDef {encounter_group_danger_after:2,encounter_group_danger_cap:2,hp_base:200,xp_first_level:1000,xp_growth:1150,encounter_xp:1000,xp_danger:vec![(-3,0),(-2,50),(-1,120),(0,200),(1,300),(2,450),(3,650)],party_xp:vec![1000,750,600,500,450,400],combat_skill_gain:30,fatigue_penalty_at:700,belief_limit:64,relationship_limit:64,boss_reset_minutes:60,last_attack_envy_divisor:10,trait_drift_limit:200,final_boss_ends_run:1,..TuningDef::default()};
        content.locations.push(LocationDef {id:LocationId(0),name:"field".into(),kind:LocationKind::Field,safe:false,level_min:1,level_max:4,hidden:false,difficulty:0,inn_price:0,encounter_table:Some(EncounterTableId(0)),encounters_per_hour:4,spawn_pool:12,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
        content.items.push(ItemKindDef {id:ItemKindId(0),name:"Recruit's Practice Blade".into(),kind:ItemKind::Weapon, rarity:a2_content::ItemRarity::Common,attack:30,defense:0,per_plus:0,max_plus:0,durability:100,heal:0,buy_price:0,sell_price:0, weapon_type: None, armor_slot:None});
        content.items.push(ItemKindDef {id:ItemKindId(1),name:"Herbal Draught".into(),kind:ItemKind::Consumable, rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:150,buy_price:0,sell_price:0, weapon_type: None, armor_slot:None});
        content.skills=vec![SkillDef {id:SkillId(0),name:"combat".into()},SkillDef {id:SkillId(1),name:"searching".into()}];
        content.monsters.push(MonsterDef {id:MonsterId(0),name:"Frenzy Boar".into(),level:1,col_min:5,col_max:5,drops:vec![DropDef {item:ItemKindId(1),chance:Permille::ONE,quantity:1}]});
        content.monsters.push(MonsterDef {id:MonsterId(1),name:"Ruin Kobold Sentinel".into(),level:10,col_min:80,col_max:80,drops:vec![]});
        content.monsters.push(MonsterDef {id:MonsterId(2),name:"Hill Wolf".into(),level:7,col_min:28,col_max:28,drops:vec![]});
        content.items.push(ItemKindDef {id:ItemKindId(2),name:"Anneal Blade".into(),kind:ItemKind::Weapon,rarity:a2_content::ItemRarity::Rare,attack:32,defense:0,per_plus:5,max_plus:8,durability:120,heal:0,buy_price:0,sell_price:0, weapon_type: None, armor_slot:None});
        content.items.push(ItemKindDef {id:ItemKindId(3),name:"Coat of Midnight".into(),kind:ItemKind::Armor,rarity:a2_content::ItemRarity::Epic,attack:0,defense:20,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0, weapon_type: None, armor_slot:Some(a2_base::ArmorSlot::Torso)});
        content.encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"field".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]});
        for name in ["death","loot-after-death","retreated","boss-attempt","boss-surprise","boss-retreat","boss-cleared","last-attack","clear-missed","hunt","hunt-episode","item-transferred","fact-learned","run-ended","saved","wrong-belief-use","misinformation-harm","misinformation-attribution-unknown","lasting-injury","flight","abandoned","friendly-fire","mercy","surrender","loot-claim","slipped-past","turned-fight","heartened","lost-heart-first","fight-comeback","fight-rout","fight-collapse","fight-fought","encounter-disagreed"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        for name in ["party-hunt","hunted-together","party-member-died","boss-clear","last-attack-envy","saved","abandoned","friendly-fire","spared","loot-envy","heartened"] {content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:0,affinity:0,respect:10,familiarity:1,memory:false});}
        let kind=MemoryKindId(u16::try_from(content.memory_kinds.len()).unwrap());
        content.memory_kinds.push(a2_content::MemoryKindDef {id:kind,name:"encounter-disagreed".into()});
        content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:"encounter-disagreed".into(),trust:-10,affinity:-5,respect:0,familiarity:5,memory:true});
        content
    }

    const TOWN:LocationId=LocationId(1);
    const SMITHING:SkillId=SkillId(2);
    const COAT:ItemKindId=ItemKindId(3);
    /// The combat fixture with a town in it: a safe place with a bed, the smith's trade,
    /// armor that wears, and the verbs that see to a body. Everyone starts in the town.
    fn ward(count:u16)->World {
        let mut content=fixture_content(count);
        content.locations.push(LocationDef {id:TOWN,name:"town".into(),kind:LocationKind::Town,safe:true,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![],monument:false});
        content.skills.push(SkillDef {id:SMITHING,name:"smithing".into()});
        content.items[COAT.index()].durability=140;
        for name in ["Iron Hand","Braced Arm","Peg Leg"] {content.items.push(ItemKindDef {id:ItemKindId(u16::try_from(content.items.len()).unwrap()),name:name.into(),kind:ItemKind::Prosthetic,rarity:a2_content::ItemRarity::Uncommon,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:0,sell_price:0, weapon_type: None, armor_slot:None});}
        for (name,min,max) in [("treat",45,45),("rest-to-heal",240,360),("rest",60,360),("repair",20,20)] {content.verbs.push(VerbDef {id:VerbId(u16::try_from(content.verbs.len()).unwrap()),name:name.into(),kind:VerbKind::Action,resolver:name.into(),describe:String::new(),min_minutes:min,max_minutes:max,fatigue_per_hour:0,learns:vec![],chronicles:vec![]});}
        for name in ["treated","convalesced","prosthetic-made","prosthetic-lost","repair","rest"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        for name in ["treated-me","made-my-limb"] {content.rel_rules.push(RelRuleDef {id:RelRuleId(u16::try_from(content.rel_rules.len()).unwrap()),name:name.into(),trust:50,affinity:50,respect:10,familiarity:1,memory:false});}
        // Each made part has its recipe, in the order the parts were named, and the town has a forge for it.
        crate::tests::workshop(&mut content,TOWN);
        for name in ["Iron Hand","Braced Arm","Peg Leg"] {let made=content.items.iter().find(|item|item.name==name).unwrap().id;crate::tests::recipe(&mut content,SMITHING,a2_content::Station::Forge,a2_content::Made::Item(made));}
        content.tuning=TuningDef {prosthetic_fee:200,repair_minutes:20,smithing_skill_gain:20,max_episode_minutes:360,rest_fatigue_per_hour:150,rest_full_hp_minutes:360,..content.tuning};
        let mut world=world_of(&content);
        for player in &mut world.players {player.body.location=TOWN;}
        world
    }
    /// A wound of the named kind on the named part, as a fight that ended now would have left it.
    fn wounded(world:&mut World,id:PlayerId,part:&str,wound:Option<&str>)->crate::bridge::Wounding {
        let pack=&world.battle;
        let body=&pack.bodies[pack.species[world.bridge().player_species.index()].body.index()];
        let part=a2_battle::PartId(u8::try_from(body.parts.iter().position(|def|def.name==part).unwrap()).unwrap());
        let wound=wound.map(|name|a2_battle::WoundId(u8::try_from(pack.wounds.iter().position(|def|def.name==name).unwrap()).unwrap()));
        let injury=a2_battle::Injury {id:a2_battle::InjuryInstanceId(world.players[id.index()].fighting.next_injury),origin:None,origin_event:None,bled:0,condition:if wound.is_none() {a2_battle::record::Condition::Gone}else{a2_battle::record::Condition::Sound},damage:0,detached:false,care:0,part,wound,severity:wound.map_or(3,|wound|pack.wounds[wound.index()].severity),permanent:wound.is_none_or(|wound|pack.wounds[wound.index()].permanent),treated:false,prosthetic:None};
        let entered=world.combatant(id,ActorId(0),false,&[]);
        let mut carry=a2_battle::resolve(pack,&world.encounter_setup(&[id],BOAR,1,EpisodeId(0),0),&mut a2_battle::Doctrine::new(pack),a2_battle::Recorder::Off).carryover.remove(0);
        carry.injuries=entered.injuries.iter().copied().chain([injury]).collect();
        let fresh=world.aftermath(id,&carry,&entered,&[]).fresh;
        assert_eq!(fresh.len(),1,"one new injury");
        world.players[id.index()].fighting.next_injury=fresh[0].id.0+1;world.players[id.index()].fighting.injuries.push(fresh[0]);
        fresh[0]
    }
    fn act(world:&mut World,id:PlayerId,action:Action) {
        let report=world.apply(id,a2_protocol::Turn {acts:Vec::new(),action});
        assert_eq!((report.act_failures.len(),report.action_failure),(0,None));
        let ends=world.players[id.index()].activity.as_ref().expect("the action began").ends;
        // Straight to the end of it: nobody here is deciding anything in between, so what the
        // scheduler held for them up to then is dropped with the time it was held for.
        world.time=ends;world.complete_episode(id);world.queue.retain(|&(time,_),_|time>ends);
        assert!(world.players[id.index()].failures.is_empty(),"{:?}",world.players[id.index()].failures);
    }
    const DAY:u32=1440;

    #[test]
    fn a_party_member_remembers_when_the_leaders_policy_overrides_theirs() {
        let mut world=fixture(2);let leader=PlayerId(0);let member=PlayerId(1);let location=LocationId(0);
        world.players[member.index()].policy.encounters=a2_protocol::EncounterPolicy::AlwaysFight;
        let before=world.players[member.index()].relations.iter().find(|edge|edge.to==leader).map_or(0,|edge|edge.memories.len());
        world.remember_encounter_disagreement(&[leader,member],leader,BOAR,20,true,location,None);
        let edge=world.players[member.index()].relations.iter().find(|edge|edge.to==leader).unwrap();
        assert_eq!(edge.memories.len(),before+1);
        let event=&world.chronicle[edge.memories.last().unwrap().event.index()];
        assert_eq!((event.actors.as_slice(),event.second),(&[member,leader][..],Some(1)));
        assert_eq!(world.content.runtime.chronicle_name(event.kind),Some(ChronicleName::EncounterDisagreed));
        let count=world.chronicle.len();
        world.remember_encounter_disagreement(&[leader,member],leader,BOAR,20,false,location,None);
        assert_eq!(world.chronicle.len(),count);
    }

    #[test]
    fn tempo_a_standing_policy_can_decline_and_the_same_act_can_choose_to_fight() {
        use a2_protocol::{EncounterPolicy,Act,Turn,Action};
        let mut world=fixture(1);world.queue.clear();world.players[0].policy.encounters=EncounterPolicy::AvoidStronger;
        let me=PlayerId(0);let location=LocationId(0);
        let species=world.battle.bridge.as_ref().unwrap().player_species;
        std::sync::Arc::make_mut(&mut world.battle).species[species.index()].watch=200;
        std::sync::Arc::make_mut(&mut world.content).monsters[BOAR.index()].level=20;
        let hp=world.players[0].body.hp;
        let declined=world.engage(&[me],location,Met::Monsters {monster:BOAR,count:1},EpisodeId(100),0,None);
        assert!(declined.outcome.is_none());assert_eq!(world.players[0].body.hp,hp);
        assert_eq!(world.combat_metrics.tempo.declined,1);
        assert!(world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::SlippedPast)));
        world.players[0].activity=None;
        let policy=a2_protocol::Policy {encounters:EncounterPolicy::AlwaysFight,..world.players[0].policy.clone()};
        let report=world.apply(me,Turn {acts:vec![Act::SetPolicy {policy}],action:Action::Wait {minutes:30}});
        assert!(report.act_failures.is_empty());
        assert_eq!(world.players[0].policy.encounters,EncounterPolicy::AlwaysFight);
        let fought=world.engage(&[me],location,Met::Monsters {monster:BOAR,count:1},EpisodeId(101),0,None);
        assert_eq!(world.fight_count,1);assert_eq!(world.combat_metrics.tempo.openings,1);
        assert_eq!(fought.party,vec![me]);
    }

    #[test]
    fn a_bruise_mends_in_its_days_an_unset_bone_takes_twice_its_days_and_what_is_lost_stays_lost() {
        let mut world=ward(1);let me=PlayerId(0);let start=world.time;
        let days=|world:&World,name:&str|u32::from(world.battle.wounds.iter().find(|wound|wound.name==name).unwrap().heal_days);
        let (bruise_days,bone_days)=(days(&world,"bruise"),days(&world,"fracture"));
        let bruise=wounded(&mut world,me,"torso",Some("bruise"));
        let bone=wounded(&mut world,me,"left-arm",Some("fracture"));
        let hand=wounded(&mut world,me,"right-hand",None);
        assert_eq!(bruise.mends,Some(SimTime(start.0+bruise_days*DAY)));
        assert_eq!(bone.mends,Some(SimTime(start.0+2*bone_days*DAY)),"nobody set it");
        assert_eq!((hand.mends,hand.permanent),(None,true));
        let carried=|world:&World|world.players[0].fighting.injuries.iter().map(|injury|(injury.part,injury.wound)).collect::<Vec<_>>();
        world.time=SimTime(start.0+bruise_days*DAY-1);world.mend();
        assert_eq!(carried(&world).len(),3,"a minute short of its days the bruise is still there");
        world.time=SimTime(start.0+bruise_days*DAY);world.mend();
        assert_eq!(carried(&world),[(bone.part,bone.wound),(hand.part,None)],"the bruise is gone on its day");
        world.time=SimTime(start.0+bone_days*DAY+DAY);world.mend();
        assert_eq!(carried(&world).len(),2,"past the days a set bone would have taken, the unset one has not knit");
        world.time=SimTime(start.0+2*bone_days*DAY);world.mend();
        assert_eq!(carried(&world),[(hand.part,None)],"it knits in the end, in twice the time");
        world.time=SimTime(start.0+400*DAY);world.mend();
        assert_eq!(carried(&world),[(hand.part,None)],"a hand does not grow back");
    }

    #[test]
    fn treating_a_broken_bone_starts_its_authored_days_from_the_setting() {
        let mut world=ward(2);let (me,friend)=(PlayerId(0),PlayerId(1));
        let bone_days=u32::from(world.battle.wounds.iter().find(|wound|wound.name=="fracture").unwrap().heal_days);
        wounded(&mut world,friend,"left-arm",Some("fracture"));
        wounded(&mut world,friend,"torso",Some("bruise"));
        // Nothing to treat on someone whole, and nobody treats from another place.
        assert_eq!(world.apply(me,a2_protocol::Turn {acts:vec![],action:Action::Treat { patient: me, care: a2_protocol::Care::Own }}).action_failure,Some(Failure::InvalidParams));
        world.players[1].body.location=LocationId(0);
        assert_eq!(world.apply(me,a2_protocol::Turn {acts:vec![],action:Action::Treat { patient: friend, care: a2_protocol::Care::Own }}).action_failure,Some(Failure::TargetUnavailable));
        world.players[1].body.location=TOWN;
        // Three days on, a friend sets it.
        world.time=SimTime(world.time.0+3*DAY);
        let bruise_before=world.players[1].fighting.injuries[1].mends;
        act(&mut world,me,Action::Treat { patient: friend, care: a2_protocol::Care::Own });
        let set_at=world.time.0-45;
        let bone=world.players[1].fighting.injuries[0];
        assert!(bone.treated);assert_eq!(bone.mends,Some(SimTime(set_at+45+bone_days*DAY)),"its days run from the setting");
        assert_eq!(world.players[1].fighting.injuries[1].mends,bruise_before,"a bruise wanted no setting and is as it was");
        let event=events(&world,"treated")[0];assert_eq!((event.actors.clone(),event.value),(vec![me,friend],1));
        assert!(world.players[1].relations.iter().any(|edge|edge.to==me&&edge.trust.get()>0),"the patient remembers who did it");
        // Set once is set: there is nothing left to treat.
        assert_eq!(world.apply(me,a2_protocol::Turn {acts:vec![],action:Action::Treat { patient: friend, care: a2_protocol::Care::Own }}).action_failure,Some(Failure::InvalidParams));
    }

    /// Adds a condition carrying `modifiers` to a world already built, and puts it on its first person.
    fn afflict(world:&mut World,modifiers:Vec<a2_content::stats::ModifierDef>) {
        let content=std::sync::Arc::make_mut(&mut world.content);
        let id=ConditionId(u16::try_from(content.conditions.len()).unwrap());
        content.conditions.push(ConditionDef {id,name:format!("test-{}",id.0),title:String::new(),slot:None,describe:String::new(),lasts_minutes:10080,graded:false,modifiers,in_a_fight:None,then:None});
        world.links.conditions.push(None);
        world.apply_condition(PlayerId(0),id,1);
    }
    fn scaled(stat:Stat,amount:i16)->a2_content::stats::ModifierDef {a2_content::stats::ModifierDef {stat,kind:a2_content::stats::ModifierKind::Scale,amount,per_level:false}}

    #[test]
    fn a_persons_own_rates_scale_what_bed_rest_and_the_days_do_for_wounds_and_nerves() {
        let mut world=ward(1);let me=PlayerId(0);
        let (gain,ease,fade)=(i64::from(world.bridge().convalesce),i64::from(world.bridge().convalesce_stress),i64::from(world.bridge().stress_fade));
        afflict(&mut world,vec![scaled(Stat::MendingRate,250),scaled(Stat::StressFade,-500)]);
        let cut=wounded(&mut world,me,"torso",Some("deep-cut"));
        let bone=wounded(&mut world,me,"left-arm",Some("fracture"));
        world.players[0].nerve.stress=70;
        act(&mut world,me,Action::RestToHeal {hours:6});
        let abed=u32::try_from(mul_div(360*gain,1250,60_000)).unwrap();
        assert_eq!(world.players[0].fighting.injuries[0].mends,Some(SimTime(cut.mends.unwrap().0-abed)),"a quarter more mending for the same hours abed");
        assert_eq!(world.players[0].fighting.injuries[1].mends,bone.mends,"and none for a bone still unset");
        let settled=70-u16::try_from(mul_div(360*ease,500,60_000)).unwrap();
        assert_eq!(world.players[0].nerve.stress,settled,"nerves that settle at half the rate");
        // Each morning takes a quarter of a day more off every wound that is mending, and no less than now.
        let before=world.players[0].fighting.injuries[0].mends.unwrap();
        world.mend();
        assert_eq!(world.players[0].fighting.injuries[0].mends,Some(SimTime(before.0-360)));
        assert_eq!(world.players[0].fighting.injuries[1].mends,bone.mends);
        assert_eq!(world.players[0].nerve.stress,settled-u16::try_from(mul_div(fade,500,1000)).unwrap());
        world.players[0].fighting.injuries[0].mends=Some(SimTime(world.time.0+100));world.players[0].fighting.injuries.truncate(1);
        world.mend();
        assert!(world.players[0].fighting.injuries.is_empty(),"a wound brought forward to this morning has closed");
        // A slow mender has the difference put on instead.
        let mut slow=ward(1);afflict(&mut slow,vec![scaled(Stat::MendingRate,-100)]);
        let cut=wounded(&mut slow,me,"torso",Some("deep-cut"));
        slow.mend();
        assert_eq!(slow.players[0].fighting.injuries[0].mends,Some(SimTime(cut.mends.unwrap().0+144)));
        // The dead are not mending.
        slow.players[0].life=crate::Life::Dead {at:slow.time,event:EventId(0)};slow.mend();
        assert_eq!(slow.players[0].fighting.injuries[0].mends,Some(SimTime(cut.mends.unwrap().0+144)));
    }

    #[test]
    fn only_what_a_fight_added_to_stress_is_scaled_by_how_hard_things_land() {
        let mut world=fixture(1);let stress=world.battle.core.stress.expect("the battle rules carry stress");
        world.players[0].nerve.stress=30;
        let entered=world.combatant(PlayerId(0),ActorId(0),false,&[]);
        assert_eq!(stress_after(&entered,stress,48,1000,100),48,"as it came out");
        assert_eq!(stress_after(&entered,stress,48,1500,100),57,"the eighteen the fight added, half again");
        assert_eq!(stress_after(&entered,stress,48,500,100),39);
        assert_eq!(stress_after(&entered,stress,49,500,100),39,"a share of the gain floors");
        assert_eq!(stress_after(&entered,stress,30,1500,100),30);
        assert_eq!(stress_after(&entered,stress,12,1500,100),12,"what a fight eased is not scaled back up");
        assert_eq!(stress_after(&entered,stress,90,1500,100),100,"a scaled gain stops at the top of the scale");
        assert_eq!(stress_after(&entered,stress,-4,1000,100),0);
        // Through a real fight: the same fight, and a person on whom everything lands twice as hard.
        let run=|gain:Option<i16>|{
            let mut world=fixture(1);world.players[0].nerve.stress=30;
            if let Some(gain)=gain {afflict(&mut world,vec![scaled(Stat::StressGain,gain)]);}
            world.engage(&[PlayerId(0)],LocationId(0),Met::Monsters {monster:BOAR,count:1},EpisodeId(0),0,None);
            i64::from(world.players[0].nerve.stress)
        };
        let (plain,hard)=(run(None),run(Some(1000)));
        assert_eq!(hard,if plain>30 {(30+2*(plain-30)).min(100)}else{plain},"gains are scaled, and accepted relief stays unscaled");
    }

    #[test]
    fn bed_rest_brings_mending_forward_and_settles_the_nerves_but_does_not_knit_an_unset_bone() {
        let mut world=ward(1);let me=PlayerId(0);
        let (gain,ease)=(u32::try_from(world.bridge().convalesce).unwrap(),u16::try_from(world.bridge().convalesce_stress).unwrap());
        let cut=wounded(&mut world,me,"torso",Some("deep-cut"));
        let bone=wounded(&mut world,me,"left-arm",Some("fracture"));
        world.players[0].nerve.stress=70;world.players[0].body.hp=1;
        act(&mut world,me,Action::RestToHeal {hours:6});
        let after=&world.players[0];
        assert_eq!(after.fighting.injuries[0].mends,Some(SimTime(cut.mends.unwrap().0-6*gain)),"six hours abed are worth that many more of mending");
        assert_eq!(after.fighting.injuries[1].mends,bone.mends,"lying still does not set a bone");
        assert_eq!(after.nerve.stress,70-6*ease);
        assert_eq!(after.body.hp,after.body.hp_max,"it is still a rest");
        assert_eq!(events(&world,"convalesced")[0].value,1,"one wound was the better for it");
        // Too short to be bed rest at all.
        assert_eq!(world.apply(me,a2_protocol::Turn {acts:vec![],action:Action::RestToHeal {hours:2}}).action_failure,Some(Failure::InvalidParams));
    }

    #[test]
    fn a_smith_makes_a_hand_for_whoever_lost_one_and_it_goes_into_the_next_fight_until_it_is_knocked_off() {
        let mut world=ward(2);let (smith,patient)=(PlayerId(0),PlayerId(1));
        world.players[0].slots[0]=Some(SMITHING);world.players[0].proficiency.insert(SMITHING,Permille::new(500));
        world.players[1].wallet=150;world.money_initial+=150;world.ledger.money_sources[crate::ledger::MoneySource::Birth as usize]=world.money_initial;
        let hand=wounded(&mut world,patient,"left-hand",None);
        let grip=world.battle.core.grip.unwrap();
        let closes=|world:&World|{let setup=world.encounter_setup(&[patient],BOAR,1,EpisodeId(0),0);a2_battle::Battle::new(&world.battle,&setup,a2_battle::Recorder::Off).state().actors[0].capacities[grip.index()]};
        let bare=closes(&world);
        let limb=|recipe:u16|Action::Make {recipe:RecipeId(recipe),item:None,patient:Some(patient),commission:None};
        // Only a smith can, only the part that fits what is gone, and only at a forge.
        assert_eq!(world.apply(patient,a2_protocol::Turn {acts:vec![],action:limb(0)}).action_failure,Some(Failure::MissingSkill));
        assert_eq!(world.apply(smith,a2_protocol::Turn {acts:vec![],action:limb(2)}).action_failure,Some(Failure::InvalidParams),"a leg is not made for a hand");
        std::sync::Arc::make_mut(&mut world.content).towns.clear();
        assert_eq!(world.apply(smith,a2_protocol::Turn {acts:vec![],action:limb(0)}).action_failure,Some(Failure::NotAllowedHere));
        crate::tests::workshop(std::sync::Arc::make_mut(&mut world.content),TOWN);
        act(&mut world,smith,limb(0));
        let item=world.players[1].fighting.injuries[0].prosthetic.expect("fitted");
        let made=&world.items[item.index()];
        assert_eq!((world.content.items[made.kind.index()].name.as_str(),made.maker,made.owner.clone()),("Iron Hand",Some(smith),ItemOwner::Player(patient)));
        assert_eq!((world.players[1].wallet,world.players[0].wallet),(0,150),"the smith takes the fee, or what there is of it");
        let event=events(&world,"prosthetic-made")[0];assert_eq!((event.actors.clone(),event.item,event.value),(vec![smith,patient],Some(item),i32::from(hand.part)));
        assert!(world.players[1].relations.iter().any(|edge|edge.to==smith&&edge.respect.get()>0));
        assert!(world.observe(smith).here.players[0].missing_parts.is_empty()&&world.observe(patient).me.injuries[0].prosthetic==Some(item));
        assert_eq!(world.apply(smith,a2_protocol::Turn {acts:vec![],action:limb(0)}).action_failure,Some(Failure::InvalidParams),"one hand per wrist");
        let fitted=closes(&world);
        assert!(bare<fitted,"it closes on a hilt again: {bare} < {fitted}");
        world.validate_invariants().unwrap();
        // Carried through fights, it stays until some blow takes it; then the loss is bare again and the thing is gone.
        // A fighter of the hill wolves' own level, whom a pair of them can hurt.
        world.players[1].body.location=LocationId(0);world.players[1].body.level=2;
        let (kept,_)=episode_where(&world,&[patient],BOAR,1,|_,fought|fought.won);
        assert_eq!(kept.players[1].fighting.injuries[0].prosthetic,Some(item),"a fight it came through leaves it where it was");
        // Iron outlasts any one fight here, so this one is made brittle to see what losing it does.
        for made in &mut std::sync::Arc::make_mut(&mut world.battle).prosthetics {made.integrity=40;}
        let (lost,_)=episode_where(&world,&[patient],HILL_WOLF,2,|world,_|world.players[1].is_alive()&&world.items[item.index()].owner==ItemOwner::Destroyed);
        assert_eq!(events(&lost,"prosthetic-lost")[0].item,Some(item));
        assert!(!lost.players[1].fighting.injuries.iter().any(|injury|injury.prosthetic.is_some()),"nothing is worn any more");
        // The hand is still lost, unless the arm above it went this time and took the record of it along.
        let arm_gone=lost.players[1].fighting.injuries.iter().any(|injury|injury.wound.is_none()&&injury.condition==a2_battle::record::Condition::Gone&&lost.parts_below(injury.part).contains(&hand.part));
        assert_eq!(lost.players[1].fighting.injuries.iter().filter(|injury|injury.part==hand.part).count(),usize::from(!arm_gone));
        lost.validate_invariants().unwrap();
    }

    #[test]
    fn a_prosthetic_wearer_who_dies_leaves_no_dangling_limb_behind() {
        let mut world=ward(2);let (smith,patient)=(PlayerId(0),PlayerId(1));
        world.players[0].slots[0]=Some(SMITHING);world.players[0].proficiency.insert(SMITHING,Permille::new(500));
        world.players[1].wallet=150;world.money_initial+=150;world.ledger.money_sources[crate::ledger::MoneySource::Birth as usize]=world.money_initial;
        let _=wounded(&mut world,patient,"left-hand",None);
        let limb=|recipe:u16|Action::Make {recipe:RecipeId(recipe),item:None,patient:Some(patient),commission:None};
        act(&mut world,smith,limb(0));
        let item=world.players[1].fighting.injuries[0].prosthetic.expect("fitted");
        world.players[1].body.hp=0;
        world.die(patient,TOWN,&[smith],&[smith],&[],DeathCause::Bleeding);
        assert_ne!(world.items[item.index()].owner,ItemOwner::Player(patient),"the dead are looted");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn armor_wears_in_fights_and_a_mending_is_as_whole_as_the_smith_is_practiced() {
        let mut world=ward(1);let me=PlayerId(0);
        let coat=world.create_item(COAT,me, crate::ledger::Source::Birth);world.players[0].armor.torso=Some(coat);
        let full=world.content.items[COAT.index()].durability;
        world.players[0].body.location=LocationId(0);veteran(&mut world,me);
        let hp=world.content.tuning.hp_at_level(6);world.players[0].body.hp_max=hp;world.players[0].body.hp=hp;
        // A beast's teeth barely mark a coat; a kobold's iron does.
        let (mut worn,_)=episode_where(&world,&[me],SENTINEL,1,|world,_|world.players[0].is_alive()&&world.items[coat.index()].durability<full);
        let left=worn.items[coat.index()].durability;
        // What is left of it is what the next fight starts with.
        let entered=worn.combatant(me,ActorId(0),false,&[]);
        let piece=entered.equipment.iter().find(|equipped|equipped.provenance==coat.0+1).unwrap();
        let whole=worn.battle.equipment[piece.equipment.index()].integrity;
        assert_eq!(i64::from(piece.integrity),a2_base::fixed::ceil_div(i64::from(whole)*i64::from(left),i64::from(full)));
        // A beginner's mending leaves it short of whole; a master's does not.
        worn.players[0].body.location=TOWN;worn.players[0].slots[0]=Some(SMITHING);
        worn.items[coat.index()].durability=0;
        let (base,by_skill)=(worn.bridge().repair_base,worn.bridge().repair_skill);
        let mut master=worn.clone();master.players[0].proficiency.insert(SMITHING,Permille::ONE);
        act(&mut worn,me,Action::Repair {item:coat});
        act(&mut master,me,Action::Repair {item:coat});
        assert_eq!(i32::from(worn.items[coat.index()].durability),a2_battle::num::pm(i32::from(full),base));
        assert_eq!(i32::from(master.items[coat.index()].durability),a2_battle::num::pm(i32::from(full),(base+by_skill).min(1000)));
        let mended=master.items[coat.index()].mended.unwrap();
        assert_eq!((mended.by,mended.count),(Some(me),1),"the piece remembers whose work it was");
        // Mending never makes a piece worse than it was.
        master.items[coat.index()].durability=full;master.players[0].proficiency.insert(SMITHING,Permille::ZERO);
        act(&mut master,me,Action::Repair {item:coat});
        assert_eq!((master.items[coat.index()].durability,master.items[coat.index()].mended.unwrap().count),(full,2));
    }

    #[test]
    fn shaken_nerve_breaks_off_a_fight_sooner_and_eases_with_days() {
        let mut world=ward(1);let me=PlayerId(0);
        let (shaken,scale,fade)=(u16::try_from(world.bridge().stress_shaken).unwrap(),world.bridge().shaken_retreat,u16::try_from(world.bridge().stress_fade).unwrap());
        let steady=world.combatant(me,ActorId(0),false,&[]).retreat_below;
        world.players[0].nerve.stress=shaken-1;
        assert_eq!(world.combatant(me,ActorId(0),false,&[]).retreat_below,steady,"short of shaken, a person is as steady as they chose to be");
        world.players[0].nerve.stress=shaken;
        assert_eq!(world.combatant(me,ActorId(0),false,&[]).retreat_below,a2_battle::num::pm(steady,scale).min(1000));
        assert_eq!(world.observe(me).me.stress_shaken,shaken);
        world.mend();
        assert_eq!(world.players[0].nerve.stress,shaken-fade);
        assert_eq!(world.combatant(me,ActorId(0),false,&[]).retreat_below,steady,"a day on, it has eased");
    }

    const BOAR:MonsterId=MonsterId(0);
    const SENTINEL:MonsterId=MonsterId(1);
    const HILL_WOLF:MonsterId=MonsterId(2);
    fn kind(world:&World,event:&ChronicleEvent)->String {world.content.chronicle_kinds[event.kind.index()].name.clone()}
    fn events<'a>(world:&'a World,name:&str)->Vec<&'a ChronicleEvent> {world.chronicle.iter().filter(|event|kind(world,event)==name).collect()}
    /// Someone strong enough that a boar or two is no danger to them.
    fn veteran(world:&mut World,id:PlayerId) {
        let player=&mut world.players[id.index()];player.body.level=6;player.body.hp_max=440;player.body.hp=440;
    }
    /// The first episode, from 0, in which the same encounter ends the way `wanted` asks.
    /// Each episode draws its own fight, so this is a seeded search and always finds the same one.
    fn episode_where(world:&World,members:&[PlayerId],monster:MonsterId,count:u16,wanted:impl Fn(&World,&Fought)->bool)->(World,EpisodeId) {
        (0..400).find_map(|episode|{let mut trial=world.clone();let fought=trial.combat(members,LocationId(0),monster,count,EpisodeId(episode),0,None);wanted(&trial,&fought).then_some((trial,EpisodeId(episode)))}).expect("some seeded encounter ends as asked")
    }

    #[test]
    fn a_routine_win_is_fought_and_counted_but_not_kept() {
        let mut world=fixture(1);veteran(&mut world,PlayerId(0));
        assert!(world.combat(&[PlayerId(0)],LocationId(0),BOAR,1,EpisodeId(0),0,None).won);
        assert!(world.fights.is_empty());assert_eq!(world.fight_count,1);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_casualtys_final_stress_preserves_retained_memory() {
        let mut world=fixture(1);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.tuning.belief_limit=8;content.tuning.belief_capacity_step=1;
        content.nerve.levels=[1,20,40,60,80].into_iter().enumerate().map(|(level,at)|a2_content::NerveLevelDef {at,title:format!("level {level}"),modifiers:if level==0 {vec![a2_content::stats::ModifierDef {stat:a2_content::stats::Stat::BeliefCapacity,kind:a2_content::stats::ModifierKind::Flat,amount:-1,per_level:false}]}else{Vec::new()}}).collect();
        // Crossing tables are complete; holding keeps this test focused on the
        // casualty's final belief capacity rather than a fleeing outcome.
        content.nerve.hold_odds=1000;
        content.stress_causes.push(a2_content::StressCauseDef {id:StressCauseId(0),name:"fight".into(),title:"a fight".into()});
        for level in 1..=5u8 {
            let mark=TraitId(u16::try_from(content.traits.len()).unwrap());content.traits.push(TraitDef {family:a2_content::TraitFamily::Gift,..TraitDef::axis(mark,&format!("held-{level}"))});
            for held in [false,true] {content.nerve_entries.push(a2_content::NerveEntryDef {persistent:false,id:NerveEntryId(u16::try_from(content.nerve_entries.len()).unwrap()),fight:if held {None}else{Some(a2_content::NerveFightEffect::Drop)},name:format!("level-{level}-{held}"),title:format!("level {level}"),level,held,weight:1,need:a2_content::NerveNeed::Any,effect:if held {a2_content::NerveEffect::Hold}else{a2_content::NerveEffect::ShakingHand},mark,amount:0,days:0,relation:None,leans:Vec::new()});}
        }
        for name in ["nerve-strained","nerve-eased","level-reached","held","broke"] {content.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap()),name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        content.facts.push(FactKindDef {id:FactKindId(0),name:"remembered-place".into(),args:vec![FactType::Location],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:0,cap:32});content.resolve_runtime().unwrap();
        world.players[0].body.hp=10;
        world.players[0].beliefs=(0..8).map(|a|Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind:FactKindId(0),a,b:0},value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false}).collect();
        world.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,None);
        assert!(!world.players[0].is_alive());assert!(world.players[0].nerve.stress>0);
        assert_eq!(world.belief_limit(PlayerId(0)),8);
        assert_eq!(world.players[0].beliefs.len(),8);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_fatal_fight_is_kept_with_its_death_receipt_and_resolves_again_to_the_same_end() {
        let mut world=fixture(1);world.players[0].body.hp=10;
        // This checks lethal attribution; keep its victim from winning or fleeing before the lethal hit.
        let idle=world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap();std::sync::Arc::make_mut(&mut world.battle).bridge.as_mut().unwrap().player_doctrine=a2_battle::DoctrineId(idle as u16);world.players[0].policy.retreat_below=Permille::ZERO;world.players[0].policy.potion_below=Permille::ZERO;
        let fought=world.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,None);
        assert!(!fought.won&&!fought.broke_off);
        let fight=&world.fights[0];
        assert_eq!((fight.id,fight.result,fight.monster,fight.count),(FightId(0),FightResult::Defeated,SENTINEL,3));
        assert_eq!(fight.players,vec![PlayerId(0)]);assert_eq!(fight.setup.combatants.len(),4);
        let Life::Dead {event,..}=world.players[0].life else {panic!("three sentinels kill a wounded novice");};
        assert_eq!(world.players[0].body.hp,0);
        assert!(fight.events.contains(&event));assert_eq!(world.fight_for_event(event),Some(fight));
        // The record is what went in; resolving it again must reach the recorded end.
        let again=a2_battle::resolve(&world.battle,&fight.setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Log);
        assert_eq!(again.state_digest,fight.digest);
        assert!(again.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::Died {actor,..} if actor==ActorId(0))));
        world.validate_invariants().unwrap();
        // A fight that passed once is resolved again when its record changes, and its death
        // receipts are counted against the chronicle on every validation.
        let mut changed=world.clone();changed.fights[0].digest[0]^=1;
        assert_eq!(changed.validate_invariants().unwrap_err(),"kept fight does not resolve to its recorded end");
        let mut unreceipted=world.clone();unreceipted.fights[0].events.retain(|id|*id!=event);
        assert_eq!(unreceipted.validate_invariants().unwrap_err(),"kept fight death receipts violated");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_death_in_a_fight_cites_the_fight_and_the_decision_that_sent_them_in() {
        let mut world=fixture(1);world.players[0].body.hp=10;
        let idle=world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap();std::sync::Arc::make_mut(&mut world.battle).bridge.as_mut().unwrap().player_doctrine=a2_battle::DoctrineId(idle as u16);world.players[0].policy.retreat_below=Permille::ZERO;world.players[0].policy.potion_below=Permille::ZERO;
        let decision=world.record(Receipt::Hunt {hunters:vec![PlayerId(0)].into_iter().collect(),opponent:Combatant::Monster(SENTINEL)},LocationId(0));
        world.time=world.time.plus_minutes(1);
        let fought=world.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,Some(decision));
        assert!(!fought.won&&!fought.broke_off);
        let Life::Dead {event,..}=world.players[0].life else {panic!("three sentinels kill a wounded novice");};
        let causes:Vec<EventId>=world.chronicle[event.index()].reasons.iter().filter_map(|reason|match reason.reference {ReasonRef::Event(cause)=>Some(cause),_=>None}).collect();
        let fight=*causes.first().expect("the death names its fight");
        assert_eq!(kind(&world,&world.chronicle[fight.index()]),"fight-fought");assert_eq!(world.chronicle[fight.index()].actors,vec![PlayerId(0)]);
        assert_eq!(&causes[1..],&[decision],"the decision that sent them in is the only other cause");
    }

    #[test]
    fn a_raid_fight_is_kept_and_what_it_cost_in_vitality_is_what_it_cost_in_hit_points() {
        let mut world=boss_fixture();
        let members=[PlayerId(0),PlayerId(1)];let before:Vec<u32>=world.players.iter().map(|player|player.body.hp).collect();
        assert!(world.combat(&members,LocationId(0),BOAR,2,EpisodeId(0),0,None).won);
        let fight=&world.fights[0];assert_eq!(fight.raid,Some(RaidId(0)));assert_eq!(fight.result,FightResult::Won);
        let outcome=a2_battle::resolve(&world.battle,&fight.setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
        for (slot,player) in world.players.iter().enumerate() {
            let carry=&outcome.carryover[slot];
            let change=mul_div(i64::from(carry.vitality-carry.vitality_start),i64::from(player.body.hp_max),i64::from(carry.vitality_max));
            assert_eq!(i64::from(player.body.hp),(i64::from(before[slot])+change).clamp(1,i64::from(player.body.hp_max)));
            assert_eq!(player.episode_damage,before[slot]-player.body.hp);
        }
        world.validate_invariants().unwrap();
    }

    #[test]
    fn searching_sharpens_perception_only_while_its_skill_is_equipped() {
        let mut world=fixture(1);
        let (attribute,points)=world.bridge().searching.expect("the shipped bridge maps searching");
        let perception=|world:&World|world.combatant(PlayerId(0),ActorId(0),false,&[]).attributes.iter().find(|(known,_)|*known==attribute).map(|(_,value)|*value);
        let plain=world.battle.species[world.bridge().player_species.index()].attributes[attribute.index()];
        assert_eq!(perception(&world),Some(plain+points));
        world.players[0].slots[1]=None;
        assert_eq!(perception(&world),None,"stored proficiency alone sharpens nothing");
    }

    #[test]
    fn a_person_enters_a_fight_as_their_level_gear_and_policy_make_them() {
        let mut world=fixture(1);
        let blade=world.create_item(ItemKindId(2),PlayerId(0), crate::ledger::Source::Birth);world.items[blade.index()].plus=2;world.items[blade.index()].durability=60;world.players[0].weapon=Some(blade);
        let coat=world.create_item(ItemKindId(3),PlayerId(0), crate::ledger::Source::Birth);world.players[0].armor.torso=Some(coat);
        world.players[0].body.level=4;world.players[0].body.hp=50;world.players[0].body.fatigue=1000;
        world.players[0].policy.retreat_below=Permille::new(360);world.players[0].policy.potion_below=Permille::new(450);
        world.players[0].proficiency.insert(SkillId(0),Permille::new(400));
        let pack=&world.battle;let bridge=world.bridge();
        let entered=world.combatant(PlayerId(0),ActorId(3),true,&[]);
        assert_eq!((entered.id,entered.side,entered.species,entered.doctrine,entered.leader),(ActorId(3),crate::bridge::PARTY,bridge.player_species,bridge.player_doctrine,true));
        for &(attribute,base,per_level) in &bridge.attributes {if bridge.searching.is_none_or(|(sharpened,_)|sharpened!=attribute) {assert!(entered.attributes.contains(&(attribute,base+pm(3,per_level))));}}
        let (anneal,midnight)=(world.links.equipment[2].unwrap(),world.links.equipment[3].unwrap());
        let weapon=entered.equipment.iter().find(|equipped|equipped.equipment==anneal).unwrap();
        assert_eq!((weapon.integrity,weapon.quality,weapon.provenance),(pack.equipment[anneal.index()].integrity/2,1000+1000*2*5/32,blade.0+1));
        let armor=entered.equipment.iter().find(|equipped|equipped.equipment==midnight).unwrap();
        assert_eq!((armor.integrity,armor.quality),(pack.equipment[midnight.index()].integrity,1000));
        assert_eq!(entered.consumables,vec![(world.links.consumables[1].unwrap(),2)]);
        assert_eq!((entered.retreat_below,entered.potion_below),(pm(360,bridge.flee_share),450));
        assert!(entered.start_shares.contains(&(pack.core.vitality,250)));
        assert!(entered.start_shares.contains(&(pack.core.stamina.unwrap(),1000-bridge.fatigue_stamina)));
        let a2_battle::pack::EquipKind::Weapon(sword)=&pack.equipment[anneal.index()].kind else {panic!("a blade is a weapon");};
        assert!(entered.build.proficiency.contains(&(sword.family,pm(400,bridge.proficiency))));
    }

    #[test]
    fn the_same_policy_makes_the_same_combatant_whoever_controls_the_player() {
        let mut heuristic=fixture(1);heuristic.players[0].policy.potion_below=Permille::new(700);heuristic.players[0].policy.retreat_below=Permille::new(200);
        let mut external=heuristic.clone();external.players[0].controller=Controller::External(0);
        assert_eq!(heuristic.combatant(PlayerId(0),ActorId(0),false,&[]),external.combatant(PlayerId(0),ActorId(0),false,&[]));
        assert_eq!(heuristic.encounter_setup(&[PlayerId(0)],BOAR,2,EpisodeId(3),1),external.encounter_setup(&[PlayerId(0)],BOAR,2,EpisodeId(3),1));
    }

    #[test]
    fn an_encounter_draws_its_fight_from_the_episode_and_its_place_in_it() {
        let world=fixture(1);let setup=|episode,index|world.encounter_setup(&[PlayerId(0)],BOAR,1,EpisodeId(episode),index);
        assert_eq!(setup(4,2),setup(4,2));
        assert_ne!(setup(4,2).seed,setup(4,3).seed);assert_ne!(setup(4,2).seed,setup(5,2).seed);
        assert_eq!(setup(4,2).seed,a2_base::rng::stream_key(world.seed,RngTag::BattleSeed as u64,4,2));
    }

    #[test]
    fn a_win_that_leaves_someone_too_hurt_to_go_on_stays_a_win_and_ends_the_episode() {
        let mut world=boss_fixture();veteran(&mut world,PlayerId(0));veteran(&mut world,PlayerId(1));
        // Hurt enough that the leader will not go on, but not so hurt as to break off mid-fight.
        world.players[1].body.hp=200;world.players[0].policy.retreat_below=Permille::new(600);world.players[1].policy.retreat_below=Permille::new(100);
        let outcome=world.encounters(PlayerId(0),LocationId(0),60,4,EpisodeId(0));
        assert!(outcome.retreated);assert_eq!(outcome.wins,1);
        let fight=&world.fights[0];assert_eq!(fight.result,FightResult::Won);
        let retreat=events(&world,"retreated")[0];
        assert!(fight.events.contains(&retreat.id));
        assert_eq!(world.locations[0].pool,11,"turning back spends only the encounter that was fought");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn breaking_off_a_fight_is_a_flight_and_ends_the_episode_without_a_win() {
        // Hurt enough coming in that a pair of boars is reason to leave at once, and with no draught to change that.
        let mut base=fixture(1);std::sync::Arc::make_mut(&mut base.content).encounter_tables[0].groups[0].count=2;base.players[0].policy.retreat_below=Permille::new(300);base.players[0].inventory.clear();
        base.players[0].body.hp=u32::try_from(mul_div(i64::from(base.players[0].body.hp_max),i64::from(base.retreat_share(PlayerId(0))-1),1000)).unwrap().max(1);
        let (world,outcome)=(0..400).find_map(|episode|{let mut trial=base.clone();let outcome=trial.encounters(PlayerId(0),LocationId(0),60,4,EpisodeId(episode));(trial.players[0].is_alive()&&outcome.retreated&&outcome.wins==0).then_some((trial,outcome))}).expect("a hurt novice gets away from two boars in some seeded encounter");
        assert_eq!(outcome.wins,0);
        assert_eq!(events(&world,"flight")[0].actors,vec![PlayerId(0)]);
        assert_eq!(events(&world,"retreated").len(),1);assert!(events(&world,"hunt").is_empty());
        assert_eq!(world.combat_metrics.flights,1);
        assert_eq!(world.combat_metrics.bands[&(0,1)],EncounterCounts {attempts:1,deaths:0});
        assert!(world.combat_metrics.wins_by_level.is_empty());
        assert_eq!(world.locations[0].pool,11);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_fight_that_kills_the_leader_records_no_retreat_of_the_dead() {
        let mut base=fixture(1);{let groups=&mut std::sync::Arc::make_mut(&mut base.content).encounter_tables[0].groups[0];groups.monster=SENTINEL;groups.count=3;}
        base.players[0].body.hp=10;base.players[0].inventory.clear();
        let (world,outcome)=(0..400).find_map(|episode|{let mut trial=base.clone();let outcome=trial.encounters(PlayerId(0),LocationId(0),60,4,EpisodeId(episode));(!trial.players[0].is_alive()).then_some((trial,outcome))}).expect("a hurt novice dies to three sentinels in some seeded encounter");
        assert!(outcome.retreated,"the dead leader ends the episode");
        assert_eq!(events(&world,"death").len(),1);
        // A death is told once, as a death: the dead did not fall back from anything.
        assert!(events(&world,"retreated").iter().all(|event|event.actors.iter().all(|&who|world.players[who.index()].is_alive())),"retreated: {:?}",events(&world,"retreated"));
        assert!(events(&world,"retreated").is_empty());
        world.validate_invariants().unwrap();
    }

    #[test]
    fn kept_fights_survive_restore_and_repeat_exactly() {
        let mut world=fixture(1);world.content_fp=world.content.fingerprint();world.players[0].body.hp=10;
        let before=world.snapshot();let content=world.content.clone();
        world.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,None);
        let restored=World::restore(&content,battle_pack(),&world.snapshot()).unwrap();assert_eq!(restored.fights,world.fights);assert_eq!(restored.hash(),world.hash());
        let mut repeated=World::restore(&content,battle_pack(),&before).unwrap();repeated.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,None);
        assert_eq!(repeated.hash(),world.hash());
        let mut unlinked=world.clone();unlinked.fights[0].events.push(EventId(u32::MAX));
        assert!(World::restore(&content,battle_pack(),&unlinked.snapshot()).unwrap_err().contains("fight"));
        let mut rewritten=world.clone();rewritten.fights[0].setup.combatants[0].start_shares[0].1=1000;
        assert!(World::restore(&content,battle_pack(),&rewritten.snapshot()).unwrap_err().contains("fight"));
        assert!(World::restore(&content,&a2_battle::BattlePack::default(),&world.snapshot()).unwrap_err().contains("battle pack"));
    }

    #[test]
    fn only_the_most_significant_fights_are_kept_once_the_bound_is_reached() {
        let mut world=fixture(1);let limit=usize::from(world.bridge().retained_fights);
        let record=|id:u32,significance:u32|{let mut trial=fixture(1);trial.players[0].body.hp=10;trial.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,None);let mut fight=trial.fights.remove(0);fight.id=FightId(id);fight.significance=significance;fight.events.clear();fight};
        for id in 0..u32::try_from(limit).unwrap() {world.retain_fight(record(id,10+id%2));}
        world.retain_fight(record(1000,0));assert_eq!(world.fights.len(),limit,"a fight of no weight is never kept");
        world.retain_fight(record(1001,50));
        assert_eq!(world.fights.len(),limit);assert!(world.fights.iter().all(|fight|fight.id!=FightId(0)),"the oldest of the least significant made room");
        assert!(world.fights.iter().any(|fight|fight.id==FightId(1001))&&world.fights.iter().any(|fight|fight.id==FightId(1)));
        assert!(world.fights.windows(2).all(|pair|pair[0].id<pair[1].id));
        // Every attempt on a boss weighs less than a death and is kept all the same, won or not, however many deaths follow it,
        // and does not use up the room the ordinary fights have.
        for (id,result) in [(2000,FightResult::Won),(2001,FightResult::Defeated),(2002,FightResult::Fled)] {
            let mut attempt=record(id,1);attempt.boss=Some(BossId(0));attempt.result=result;
            world.retain_fight(attempt);
        }
        for id in 0..u32::try_from(limit).unwrap()*2 {world.retain_fight(record(3000+id,1000));}
        assert_eq!(world.fights.len(),limit+3);
        for id in 2000..2003 {assert!(world.fights.iter().any(|fight|fight.id==FightId(id)),"attempt {id} on a boss is kept");}
        assert!(world.fights.iter().all(|fight|fight.boss.is_some()||fight.significance==1000));
    }

    #[test]
    fn leaving_a_won_fight_keeps_a_part_of_its_experience_by_what_one_did_in_it() {
        // In a party of four an even share of the effort is a quarter: with that or more,
        // the whole of what is kept; with half of it, half; with none, nothing.
        assert_eq!([250,400,125,0].map(|effort|fled_xp(1000,effort,4,500)),[500,500,250,0]);
        // Alone there is nobody to leave the fight to, and the rule still holds its bound.
        assert_eq!(fled_xp(301,1000,1,500),150);
    }

    #[test]
    fn a_feasts_hunt_fills_the_fields_and_pays_more_until_it_closes_by_itself() {
        let mut content=fixture_content(1);
        content.locations[0].respawn_per_hour=1;
        content.feast_days.push(a2_content::FeastDayDef {id:a2_base::ids::FeastDayId(0),name:"midwinter".into(),title:"Midwinter".into(),day_of_year:2,describe:String::new(),served:ItemKindId(1),cook_off:None,hunt:Some(a2_content::FeastHuntDef {days:3,spawns:2000,experience:1500})});
        let mut world=world_of(&content);
        let field=LocationId(0);
        let seen:Vec<_>=(1..=7).map(|day|{
            world.time=SimTime(day*1440);world.replenish();
            (world.locations[0].pool,world.hunt_experience(field,100))
        }).collect();
        assert_eq!(seen,[(12,100),(24,150),(24,150),(24,150),(24,100),(24,100),(24,100)],"twice as many and half as much again for three days; what came stays until it is hunted");
        world.locations[0].pool=0;world.time=SimTime(8*1440);world.replenish();
        assert_eq!(world.locations[0].pool,12,"and then the fields fill as they always did");
        assert!(content.hunt_on(365+2).is_some()&&content.hunt_on(365+5).is_none()&&content.hunt_on(1).is_none(),"each year's feast opens its own, and none was open before the first");
    }

    #[test]
    fn xp_progression_changes_body_without_chronicle_emission() {
        let mut world=fixture(1);std::sync::Arc::make_mut(&mut world.content).tuning.hp_per_level=20;
        world.players[0].body.hp_max=220;world.players[0].body.hp=100;
        let events=world.chronicle.clone();world.gain_xp(PlayerId(0),2500);
        assert_eq!((world.players[0].body.level,world.players[0].body.xp,world.players[0].body.hp,world.players[0].body.hp_max),(3,350,140,260));
        assert_eq!(world.chronicle,events);
    }

    #[test]
    fn exponential_progression_spends_each_boundary_and_preserves_total_xp() {
        let mut world=fixture(1);
        let player=PlayerId(0);
        for (award,level,remainder) in [(999,1,999),(1,2,0),(1149,2,1149),(1,3,0),(1321,3,1321),(1,4,0)] {
            let before=world.content.tuning.total_xp(world.players[0].body.level,world.players[0].body.xp);
            assert_eq!(world.gain_xp(player,award),award);
            let body=&world.players[0].body;
            assert_eq!((body.level,body.xp),(level,remainder));
            assert_eq!(world.content.tuning.total_xp(body.level,body.xp),before+u64::from(award));
            let observed=world.observe_state(player);
            assert_eq!(observed.me.xp_next,world.content.tuning.xp_to_next(level));
            let native=world.borrow_projection(player,observed.clone());
            let external=crate::view::AgentView::from_observation(&observed);
            assert_eq!((native.me.level,native.me.xp,native.me.xp_next),(external.me.level,external.me.xp,external.me.xp_next));
        }
    }

    #[test]
    fn exponential_progression_accepts_a_large_award_with_a_nonzero_remainder() {
        let mut world=fixture(1);
        world.gain_xp(PlayerId(0),999);
        world.gain_xp(PlayerId(0),u32::MAX);
        let body=&world.players[0].body;
        assert_eq!(world.content.tuning.total_xp(body.level,body.xp),u64::from(u32::MAX)+999);
        assert!(body.xp<world.content.tuning.xp_to_next(body.level));
        assert_eq!(body.hp,body.hp_max);
    }

    #[test]
    fn compiled_frontier_uses_the_same_experience_scale_for_players_and_monsters() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let content=a2_cardinal::compile(&root).expect("world content compiles");
        let battle=battle_pack();
        let links=crate::bridge::Links::new(&content,battle);
        let experience=battle.core.experience.expect("experience attribute");
        let bridge=battle.bridge.as_ref().unwrap();
        let (_,base,growth)=bridge.attributes.iter().find(|entry|entry.0==experience).copied().unwrap();
        assert_eq!((base,growth),(1,4000));
        let mason=content.monsters.iter().find(|monster|monster.name=="Quarry Seam Mason").expect("the authored experience override").id;
        let mason_source=std::fs::read_to_string(root.join("floors/6/bestiary/quarry-seam-mason.kdl")).expect("the mason's declaration");
        assert!(mason_source.lines().any(|line|line.trim()==r#"attribute "experience" 18"#),"the combat experience exception is explicitly authored");
        for monster in &content.monsters {
            let species=links.monsters[monster.id.index()].expect("monster has a battle counterpart");
            // The mason lowers its authored experience so a disabled one remains
            // hittable by the level-six reference. Other creatures use the common scale as
            // far as floor 7; those of floors 8 to 10 stay at the twenty-five most of that floor has.
            let seventh=root.join(format!("floors/7/bestiary/{}.kdl",monster.name.to_lowercase().replace(' ',"-"))).exists();
            let level=if seventh {monster.level}else{monster.level.min(7)};
            let expected=if monster.id==mason {18}else{base+i32::try_from(a2_base::fixed::mul_div(i64::from(level)-1,i64::from(growth),1000)).unwrap()};
            assert_eq!(battle.species[species.index()].attributes[experience.index()],expected,"{}",monster.name);
        }
        assert_eq!(content.floors.len(),10);
        for floor in &content.floors {
            let boss=&content.bosses[floor.boss.unwrap().index()];
            assert_eq!(boss.raid_min_level,u16::from(floor.number)+1,"{}",boss.name);
            let mapped=&bridge.bosses[usize::from(links.bosses[boss.id.index()].expect("boss counterpart"))];
            let expected=base+i32::try_from(a2_base::fixed::mul_div(i64::from(boss.raid_min_level)-1,i64::from(growth),1000)).unwrap();
            assert_eq!(battle.species[mapped.species.index()].attributes[experience.index()],expected,"{}",boss.name);
        }
    }

    #[test]
    fn tuning_trace_captures_weak_unretained_encounters_with_effective_danger() {
        let mut world=fixture(1);world.players[0].body.level=30;world.players[0].body.hp=5000;world.players[0].body.hp_max=5000;world.players[0].policy.encounters=a2_protocol::EncounterPolicy::AlwaysFight;
        world.enable_tuning_trace().unwrap();world.combat(&[PlayerId(0)],LocationId(0),BOAR,4,EpisodeId(0),0,None);
        let events=world.take_tuning_trace();let rows:Vec<_>=events.iter().filter(|event|matches!(event,TuningEvent::Encounter {fight:FightId(0),..})).collect();
        assert_eq!(rows.len(),1);assert!(matches!(rows[0],TuningEvent::Encounter {starting_level:30,effective_danger:Some(3),xp:0,..}));
        assert!(world.fights.is_empty(),"weak uneventful fights do not enter retained history");
    }
    #[test]
    fn authored_group_danger_changes_encounter_xp_rewards() {
        let mut w=fixture(1);std::sync::Arc::make_mut(&mut w.content).tuning.encounter_group_danger_after=2;std::sync::Arc::make_mut(&mut w.content).tuning.encounter_group_danger_cap=0;
        assert_eq!(w.danger_share(&[PlayerId(0)],BOAR,4),200);
        std::sync::Arc::make_mut(&mut w.content).tuning.encounter_group_danger_after=1;std::sync::Arc::make_mut(&mut w.content).tuning.encounter_group_danger_cap=3;
        assert_eq!(w.danger_share(&[PlayerId(0)],BOAR,4),650);
    }

    #[test]
    fn whether_to_slip_past_weighs_the_pack_and_the_company_as_the_fight_does() {
        let mut w=fixture(1);std::sync::Arc::make_mut(&mut w.content).tuning.encounter_group_danger_after=2;std::sync::Arc::make_mut(&mut w.content).tuning.encounter_group_danger_cap=1;
        let level=w.content.monsters[BOAR.index()].level;
        assert_eq!(w.judged_meeting(BOAR,2,1),level,"a pair met alone is its level");
        assert_eq!(w.judged_meeting(BOAR,4,1),level+1,"a pack of four is a level stronger");
        assert_eq!(w.judged_meeting(BOAR,4,3),level,"and a company of three takes that level back");
        w.players[0].body.level=u8::try_from(level).unwrap();w.players[0].policy.encounters=a2_protocol::EncounterPolicy::AvoidStronger;
        assert!(!w.encounter_policy_avoids(PlayerId(0),w.judged_meeting(BOAR,2,1)));
        assert!(w.encounter_policy_avoids(PlayerId(0),w.judged_meeting(BOAR,4,1)),"someone who avoids the stronger slips past a pack of their own level");
    }

    #[test]
    fn every_kill_is_counted_on_the_weapon_that_made_it() {
        let mut world=fixture(1);veteran(&mut world,PlayerId(0));
        assert!(world.combat(&[PlayerId(0)],LocationId(0),BOAR,2,EpisodeId(0),0,None).won);
        assert_eq!(world.items[0].kills,2);
        assert!(world.items[0].durability<100,"a blade that struck is a blade that wore");
    }

    #[test]
    fn a_weapon_loses_the_share_of_its_durability_that_the_fight_took_from_its_integrity() {
        let mut world=fixture(1);veteran(&mut world,PlayerId(0));
        let setup=world.encounter_setup(&[PlayerId(0)],BOAR,2,EpisodeId(0),0);
        let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
        let entered=setup.combatants[0].equipment[0];
        let left=outcome.carryover[0].integrity.iter().find(|(slot,_)|*slot==entered.slot).unwrap().1;
        let whole=world.battle.equipment[entered.equipment.index()].integrity;
        world.combat(&[PlayerId(0)],LocationId(0),BOAR,2,EpisodeId(0),0,None);
        let expected=a2_base::fixed::ceil_div(i64::from(entered.integrity-left)*100*i64::from(world.bridge().wear),i64::from(whole)*1000);
        assert_eq!(i64::from(100-world.items[0].durability),expected);
    }

    #[test]
    fn carrying_a_weak_member_cannot_create_xp() {
        let mut world=fixture(2);veteran(&mut world,PlayerId(0));
        assert!(world.combat(&[PlayerId(0),PlayerId(1)],LocationId(0),BOAR,1,EpisodeId(0),0,None).won);
        assert_eq!(world.players[0].body.xp,0);
        assert_eq!(world.players[1].body.xp,0);
        assert_eq!(world.players[1].proficiency[&SkillId(0)],Permille::ZERO);
        world.validate_invariants().unwrap();
    }

    /// What someone playing a fight by hand might pick, and habit would not: a guard every
    /// third time they are asked, otherwise a cut at whatever is in front of them, otherwise
    /// the first thing offered.
    fn pick(request:&a2_protocol::BattleRequest,asked:usize)->Action {
        let enemies:Vec<u16>=request.enemies.iter().map(|enemy|enemy.actor).collect();
        let guard=request.options.iter().position(|option|option.ability=="guard").filter(|_|asked%3==2);
        let cut=request.options.iter().position(|option|option.ability=="slash"&&request.target_groups[option.target_group as usize].iter().any(|target|target.actor.is_some_and(|target|enemies.contains(&target))));
        let option=guard.or(cut).unwrap_or(0);let selected=&request.options[option];let target=request.target_groups[selected.target_group as usize].iter().find(|target|target.actor.is_some_and(|target|enemies.contains(&target))).unwrap_or(&request.target_groups[selected.target_group as usize][0]).actor;
        Action::BattleMove {option:u32::try_from(option).unwrap(),instance:selected.sources[0].instance,target,aim:None}
    }

    #[test]
    fn a_fight_played_by_hand_through_turns_is_the_fight_the_same_choices_make_in_the_engine() {
        let mut world=boss_fixture();let members=[PlayerId(0),PlayerId(1)];
        world.setup_external(PlayerId(0),0).unwrap();world.players[0].policy.fights=a2_protocol::FightMode::ByHand;
        // The fight stops at each of the first player's decisions and is resolved again with one more choice.
        let mut asked=0;
        let fought=loop {
            let fought=world.combat(&members,LocationId(0),BOAR,2,EpisodeId(0),0,None);
            let Some(waiting)=world.pending_battle().cloned() else {break fought;};
            assert_eq!((waiting.player,waiting.actor,waiting.party.clone()),(PlayerId(0),0,members.to_vec()));
            assert!(world.fights.is_empty()&&world.chronicle.is_empty(),"a fight that is waiting has not happened yet");
            let view=world.observe(PlayerId(0));let request=view.battle.expect("the one asked sees the question");
            assert!(world.observe(PlayerId(1)).battle.is_none(),"and nobody else does");
            // An option gathers every source of one technique against one target list, so it
            // stands for each of its sources against each of its targets: no more and no fewer
            // than the engine's legal choices.
            let offered:usize=request.options.iter().map(|option|option.sources.len()*request.target_groups[option.target_group as usize].len()).sum();
            assert_eq!((request.actor,offered,request.allies.len(),request.enemies.len()),(0,usize::try_from(waiting.view.legal.len()).unwrap(),1,2));
            assert_eq!(request.allies[0].name,world.observe(PlayerId(1)).me.name);
            assert!(request.enemies.iter().all(|enemy|enemy.name.is_empty()&&enemy.kind=="frenzy-boar"),"what was met is known by its kind");
            // What is offered is exactly what the engine offers, by name.
            for legal in waiting.view.legal.iter() {assert!(request.options.iter().any(|option|option.ability==world.battle.abilities[legal.ability.index()].name&&option.sources.iter().any(|source|source.instance==legal.instance.0)&&request.target_groups[option.target_group as usize].iter().any(|target|target.actor==legal.target.map(|target|target.0))));}
            let Action::BattleMove {option,instance,target,aim}=pick(&request,asked) else {unreachable!()};
            world.battle_move(option,instance,target,aim.as_deref()).unwrap();
            asked+=1;
            assert!(asked<2000,"the fight ends");
        };
        assert!(asked>3&&world.battle_inputs.len()==asked,"each answer is one more choice: {asked}");
        // A raid's fight is kept, with every choice made in it.
        let fight=world.fights[0].clone();
        assert_eq!(fight.choices.len(),asked);
        assert_eq!(fight.result==FightResult::Won,fought.won);
        // The same choices handed straight to the engine, with habit deciding for the rest, are the same fight.
        struct ByHand<'p> {habit:a2_battle::Doctrine<'p>,mine:std::collections::VecDeque<a2_battle::ActionIntent>,asked:ActorId}
        impl a2_battle::Deciders for ByHand<'_> {fn decider(&mut self,actor:ActorId)->&mut dyn a2_battle::Decider {self.asked=actor;self}}
        impl a2_battle::Decider for ByHand<'_> {fn choose(&mut self,view:&a2_battle::CombatView)->a2_battle::ActionIntent {if self.asked==ActorId(0) {self.mine.pop_front().expect("one choice per question")}else{self.habit.choose(view)}}}
        let mut by_hand=ByHand {habit:a2_battle::Doctrine::new(&world.battle),mine:fight.choices.iter().map(|(_,intent)|intent.clone()).collect(),asked:ActorId(0)};
        let direct=a2_battle::resolve(&world.battle,&fight.setup,&mut by_hand,Recorder::Off);
        assert!(by_hand.mine.is_empty());
        assert_eq!(direct.state_digest,fight.digest);
        assert_eq!(fight.resolve(&world.battle,Recorder::Log).state_digest,fight.digest,"and the kept record resolves to it again");
        world.validate_invariants().unwrap();
        // Habit alone would have fought it differently: the choices mattered.
        assert_ne!(a2_battle::resolve(&world.battle,&fight.setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off).state_digest,fight.digest);
    }

    #[test]
    fn an_episode_stops_inside_a_fight_for_whoever_chooses_for_themself_and_its_turns_replay_the_world() {
        let mut content=fixture_content(1);content.tuning.max_episode_minutes=360;let me=PlayerId(0);
        let turn=|action:Action|a2_protocol::Turn {acts:Vec::new(),action};
        let mut world=World::new(&content,battle_pack(),4);
        world.setup_external(me,0).unwrap();
        assert_eq!(world.advance_until_external(),Some(me));
        assert!(world.observe(me).battle.is_none());
        assert_eq!(world.submit_external(me,turn(Action::BattleMove {option:0,instance:0,target:None,aim:None})).action_failure,Some(Failure::NotAllowedHere),"there is no fight to move in");
        // Fighting by hand is a policy anyone may set; until it is set, habit fights and nothing waits.
        let by_hand=a2_protocol::Policy {fights:a2_protocol::FightMode::ByHand,..world.players[0].policy.clone()};
        let hunt=world.submit_external(me,a2_protocol::Turn {acts:vec![a2_protocol::Act::SetPolicy {policy:by_hand}],action:Action::Hunt {hours:1}});
        assert_eq!((hunt.act_failures.len(),hunt.action_failure),(0,None));
        let (mut asked,mut refused)=(0usize,false);
        while world.advance_until_external()==Some(me) {
            let Some(request)=world.observe(me).battle else {break;};
            let waiting=world.pending_battle().cloned().expect("the question is a fight's");
            assert!(world.players[0].activity.is_some(),"the episode has not ended: it is waiting inside a fight");
            if !refused {
                // Nothing but a choice is taken while a fight waits, and only a choice that was offered.
                let hash=world.hash();
                let hold=world.submit_external(me,a2_protocol::Turn {acts:vec![a2_protocol::Act::LeaveParty],action:Action::Wait {minutes:30}});
                assert_eq!((hold.act_failures,hold.action_failure),(vec![(0,Failure::NotAllowedHere)],Some(Failure::NotAllowedHere)));
                assert_eq!(world.submit_external(me,turn(Action::BattleMove {option:999,instance:0,target:None,aim:None})).action_failure,Some(Failure::InvalidParams));
                assert_eq!(world.pending_battle(),Some(&waiting),"a refused answer leaves the question standing");
                assert_ne!(world.hash(),hash,"but it was said, and the log has it");
                // The world can be put away and taken out again in the middle of the fight.
                let restored=World::restore(&content,battle_pack(),&world.snapshot()).unwrap();
                assert_eq!((restored.hash(),restored.observe(me).battle),(world.hash(),Some(request.clone())));
                // Refused a third time, habit takes the choice and the fight goes on.
                let mut left=world.clone();
                let metrics=&left.players[me.index()].cognition;
                let before=(metrics.turn_attempts,metrics.rejected_actions,metrics.rejected_acts,metrics.retry_fallbacks);
                assert_eq!(left.submit_external(me,turn(Action::Wait {minutes:30})).action_failure,Some(Failure::NotAllowedHere));
                let metrics=&left.players[me.index()].cognition;
                assert_eq!((metrics.turn_attempts,metrics.rejected_actions,metrics.rejected_acts,metrics.retry_fallbacks),(before.0+1,before.1+1,before.2,before.3+1));
                assert!(left.pending_battle().is_none()&&left.pending_decision().is_none()&&left.battle_inputs.len()==1);
                refused=true;
            }
            assert_eq!(world.submit_external(me,turn(pick(&request,asked))).action_failure,None);
            asked+=1;
            assert!(asked<5000,"the hunt ends");
        }
        assert!(asked>3,"the hunt was fought by hand: {asked} choices");
        assert!(world.pending_battle().is_none()&&world.battle_inputs.is_empty(),"a finished episode keeps no loose choices");
        assert!(world.fight_count>0);
        let moves=world.input_log.iter().filter(|input|matches!(input.turn.action,Action::BattleMove {..})).count();
        assert_eq!(moves,asked+2,"every answer is in the log, the two refused ones too");
        world.validate_invariants().unwrap();
        // The log of turns, with nothing else, makes the same world again. It is compared at a
        // moment when nobody is being asked anything.
        if world.pending_decision().is_some() {assert_eq!(world.submit_external(me,turn(Action::Wait {minutes:30})).action_failure,None);world.run_until(SimTime(world.time.0+10));}
        let again=World::replay(&content,battle_pack(),4,&world.input_log,world.time).unwrap();
        assert_eq!(again.hash(),world.hash());
    }

    #[test]
    fn whoever_did_the_killing_has_a_claim_on_what_falls_even_when_the_turn_is_anothers() {
        let mut world=fixture(2);veteran(&mut world,PlayerId(0));
        // A boar that drops a blade: a thing of its own, which remembers where it came from.
        std::sync::Arc::make_mut(&mut world.content).monsters[BOAR.index()].drops=vec![DropDef {item:ItemKindId(2),chance:Permille::ONE,quantity:1}];
        let members=[PlayerId(0),PlayerId(1)];
        let partied=|cursor:u32|{let mut world=world.clone();world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members:members.to_vec(),pending_members:vec![],suspended:false,active:true,hunts:0,loot_cursor:cursor});for player in &mut world.players {player.party=Some(PartyId(0));}world};
        let claim=world.bridge().loot_claim;
        let clean=|world:&World,fought:&Fought|fought.won&&world.players.iter().all(|player|player.is_alive())&&events(world,"flight").is_empty();
        // The novice's turn: the veteran, who did the killing, sees the blade go.
        let (other,_)=episode_where(&partied(1),&members,BOAR,1,|world,fought|clean(world,fought)&&!events(world,"loot-claim").is_empty());
        let event=events(&other,"loot-claim")[0];
        let blade=&other.items[event.item.unwrap().index()];
        assert_eq!((event.actors.clone(),blade.owner.clone(),blade.won),(vec![PlayerId(0),PlayerId(1)],ItemOwner::Player(PlayerId(1)),Some((PlayerId(0),BOAR))));
        assert!(other.players[0].relations.iter().any(|edge|edge.to==PlayerId(1)),"the one with the claim remembers who took it");
        assert!(claim>500,"a claim is doing most of the work");
        // The veteran's own turn: the blade is theirs by turn and by right, and nobody minds.
        let (own,_)=episode_where(&partied(0),&members,BOAR,1,|world,fought|clean(world,fought)&&world.items.iter().any(|item|item.won==Some((PlayerId(0),BOAR))));
        assert!(events(&own,"loot-claim").is_empty());
        let blade=own.items.iter().find(|item|item.won.is_some()).unwrap();
        assert_eq!((blade.owner.clone(),blade.won),(ItemOwner::Player(PlayerId(0)),Some((PlayerId(0),BOAR))));
        own.validate_invariants().unwrap();other.validate_invariants().unwrap();
    }

    #[test]
    fn fair_fights_pay_a_share_of_a_level_and_party_loot_rotates() {
        let mut world=fixture(2);
        world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],pending_members:vec![],suspended:false,active:true,hunts:0,loot_cursor:0});
        for player in &mut world.players {player.party=Some(PartyId(0));}
        let members=[PlayerId(0),PlayerId(1)];
        // Two encounters both members come through: a level-one pair against a lone boar usually does.
        let mut episode=0;
        for _ in 0..2 {
            let (next,found)=(episode..400).find_map(|episode|{let mut trial=world.clone();let fought=trial.combat(&members,LocationId(0),BOAR,1,EpisodeId(episode),0,None);(fought.won&&trial.players.iter().all(|player|player.is_alive())&&events(&trial,"flight").is_empty()).then_some((trial,episode))}).expect("a pair beats a boar");
            world=next;episode=found+1;
        }
        assert_eq!(world.players[0].body.xp,300);assert_eq!(world.players[1].body.xp,300);
        let carried=|player:&Player|player.larder.pantry.iter().filter(|held|held.kind==ItemKindId(1)).map(|held|held.qty).sum::<u16>();
        assert_eq!(carried(&world.players[0])+carried(&world.players[1])+world.players.iter().map(|player|player.episode_remedies).sum::<u16>(),6,"two draughts each, one more each from the drops, less what was drunk");
        assert_eq!(world.players[0].wallet,6);assert_eq!(world.players[1].wallet,4);
        assert_eq!(world.parties[0].loot_cursor,2);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn kept_hunts_record_the_xp_and_loot_the_world_awarded() {
        let mut world=fixture(1);
        let wallet_before=world.players[0].wallet;
        std::sync::Arc::make_mut(&mut world.battle).bridge.as_mut().unwrap().retain.raid=1;
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0)],active:true,muster:None,boss:BossId(0),loot_cursor:0});
        world.players[0].raid=Some(RaidId(0));
        let (world,_)=episode_where(&world,&[PlayerId(0)],BOAR,1,|_,fought|fought.won);
        let fight=&world.fights[0];
        assert_eq!(fight.rewards.len(),1);
        assert_eq!((fight.rewards[0].player,fight.rewards[0].xp),(PlayerId(0),world.players[0].body.xp));
        assert_eq!(fight.rewards[0].col,world.players[0].wallet-wallet_before,"the receipt records the currency added by the hunt");
        assert!(fight.rewards[0].loot.iter().any(|loot|matches!(loot,crate::bridge::FightLoot::Stack {kind:ItemKindId(1),quantity:1})),"the draught drop is on the receipt for whoever received it");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_kill_pays_by_its_creatures_level_as_a_level_costs() {
        for level in [1u8,3] {
            let mut world=fixture(1);
            std::sync::Arc::make_mut(&mut world.content).monsters[BOAR.index()].level=u16::from(level);
            world.players[0].body.level=level;
            let blade=world.create_item(ItemKindId(2),PlayerId(0), crate::ledger::Source::Birth);world.items[blade.index()].plus=8;world.players[0].weapon=Some(blade);
            let coat=world.create_item(ItemKindId(3),PlayerId(0), crate::ledger::Source::Birth);world.players[0].armor.torso=Some(coat);
            let (world,_)=episode_where(&world,&[PlayerId(0)],BOAR,1,|_,fought|fought.won);
            let tuning=&world.content.tuning;
            assert_eq!(i64::from(world.players[0].body.xp),i64::from(200u32)*i64::from(tuning.xp_to_next(level))/i64::from(tuning.xp_first_level));
        }
    }

    #[test]
    fn larger_monster_groups_raise_danger_rewards() {
        for (count,xp) in [(1,200),(2,200),(3,300),(4,450)] {
            let mut world=fixture(1);
            // A level-one fighter who can still clear four boars: the best blade on the floor, well made, and a coat to match.
            let blade=world.create_item(ItemKindId(2),PlayerId(0), crate::ledger::Source::Birth);world.items[blade.index()].plus=8;world.players[0].weapon=Some(blade);
            let coat=world.create_item(ItemKindId(3),PlayerId(0), crate::ledger::Source::Birth);world.players[0].armor.torso=Some(coat);
            let (world,_)=episode_where(&world,&[PlayerId(0)],BOAR,count,|_,fought|fought.won);
            assert_eq!(world.players[0].body.xp,xp);
            assert_eq!(world.items[blade.index()].kills,u32::from(count));
        }
    }

    pub(crate) fn boss_fixture()->World {
        let mut world=fixture(2);
        std::sync::Arc::make_mut(&mut world.content).verbs.push(VerbDef {id:VerbId(0),name:"fight-boss".into(),kind:VerbKind::Action,resolver:"fight-boss".into(),describe:"Fight".into(),min_minutes:1,max_minutes:180,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});std::sync::Arc::make_mut(&mut world.content).resolve_runtime().unwrap();
        std::sync::Arc::make_mut(&mut world.content).facts.push(FactKindDef {id:FactKindId(0),name:"boss-pattern".into(),args:vec![FactType::Boss,FactType::Phase],value:FactType::Pattern,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("boss-pattern".into()),track:true,floor:0,cap:1000});std::sync::Arc::make_mut(&mut world.content).resolve_runtime().unwrap();
        std::sync::Arc::make_mut(&mut world.content).patterns=(0..3).map(|id|PatternDef {id:PatternId(id),name:format!("pattern-{id}")}).collect();
        std::sync::Arc::make_mut(&mut world.content).bosses.push(BossDef {id:BossId(0),name:"boss".into(),location:LocationId(0),phases:(0..3).map(|phase|BossPhaseDef {below_hp:Permille::ONE,pattern:PatternId(phase),hp:100}).collect(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:80,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:0});
        world.bosses.push(BossState {life:a2_battle::LifeState::Active,blood:None,stabilized_ticks:0,contribution:Vec::new(),origins:Vec::new(),next_injury:0,injured_at:SimTime::ZERO,guards:Vec::new(),killer:None,equipment_kept:false,injuries:Vec::new(),gear:Vec::new(),extracted:Vec::new(),hp:300,phase:0,engaged_by:Some(PlayerId(0)),attempts:1,fallen:None});
        world.tallies=crate::instrumentation::Tallies::new(world.bosses.len());
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],active:true,muster:None,boss:BossId(0),loot_cursor:0});
        for player in &mut world.players {player.raid=Some(RaidId(0));}
        for member in 0..2 {for phase in 1..=3u32 {world.players[member].beliefs.push(Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind:FactKindId(0),a:0,b:phase},value:phase as i32-1,confidence:Permille::ONE,source:Source::Told(PlayerId(0)),hops:1,learned:SimTime::ZERO,contested:false});}}
        world
    }

    #[test]
    fn a_companion_reached_in_time_is_saved_and_remembers_who_reached_them() {
        let mut world=fixture(2);veteran(&mut world,PlayerId(1));
        std::sync::Arc::make_mut(&mut world.content).traits.push(TraitDef::axis(TraitId(0),"sociability"));std::sync::Arc::make_mut(&mut world.content).resolve_runtime().unwrap();
        std::sync::Arc::make_mut(&mut world.content).drift.push(DriftRuleDef {id:DriftRuleId(0),name:"saved".into(),changes:vec![(TraitId(0),30)]});std::sync::Arc::make_mut(&mut world.content).resolve_runtime().unwrap();
        let rule=std::sync::Arc::make_mut(&mut world.content).rel_rules.iter_mut().find(|rule|rule.name=="saved").unwrap();rule.trust=100;rule.affinity=150;rule.respect=60;
        world.players[0].body.hp=4;
        let members=[PlayerId(0),PlayerId(1)];
        let (world,_)=episode_where(&world,&members,HILL_WOLF,1,|world,fought|fought.won&&world.players[0].is_alive()&&world.combat_metrics.rescues==1);
        let saved=events(&world,"saved")[0];
        assert_eq!(saved.actors,vec![PlayerId(0),PlayerId(1)]);
        assert_eq!(saved.value,i32::from(HILL_WOLF.0),"the rescue records what the companion was rescued from");
        let hunt=events(&world,"hunt")[0];
        assert!(saved.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(hunt.id)));
        assert!(hunt.actors.contains(&PlayerId(0)),"someone carried off the field alive still held it");
        let relation=world.players[0].relations.iter().find(|relation|relation.to==PlayerId(1)).unwrap();
        assert_eq!(relation.trust.get(),100);assert_eq!(relation.affinity.get(),150);
        assert_eq!(world.players[0].pending_drift[&TraitId(0)],30);
        assert_eq!(world.players[0].body.hp,1,"down and brought back is alive with nothing to spare");
    }

    #[test]
    fn combat_metrics_count_deaths_and_wins_by_the_level_each_fighter_started_at() {
        let mut dead=fixture(1);dead.players[0].body.hp=10;
        assert!(!dead.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,None).won);
        assert_eq!(dead.combat_metrics.bands[&(-9,1)],EncounterCounts {attempts:1,deaths:1});
        assert!(dead.combat_metrics.wins_by_level.is_empty());
        let mut leveling=fixture(1);leveling.players[0].body.xp=950;
        let (leveling,_)=episode_where(&leveling,&[PlayerId(0)],BOAR,1,|_,fought|fought.won);
        assert_eq!(leveling.players[0].body.level,2);
        assert_eq!(leveling.combat_metrics.bands[&(0,1)],EncounterCounts {attempts:1,deaths:0});
        assert_eq!(leveling.combat_metrics.wins_by_level.get(&1),Some(&1));
        assert!(!leveling.combat_metrics.wins_by_level.contains_key(&2));
        // A pair: one goes down and is brought back, and both count as having won at the level they came with.
        let mut group=fixture(2);veteran(&mut group,PlayerId(1));group.players[0].body.hp=4;
        let (group,_)=episode_where(&group,&[PlayerId(0),PlayerId(1)],HILL_WOLF,1,|world,fought|fought.won&&world.combat_metrics.rescues==1);
        assert_eq!(group.combat_metrics.bands[&(-6,2)],EncounterCounts {attempts:1,deaths:0});
        assert_eq!(group.combat_metrics.bands[&(-1,2)],EncounterCounts {attempts:1,deaths:0});
        assert_eq!((group.combat_metrics.wins_by_level.get(&6),group.combat_metrics.wins_by_level.get(&1)),(Some(&1),Some(&1)));
        group.validate_invariants().unwrap();
    }

    fn attribution_episode(world:&mut World,action:a2_protocol::Action) {
        for player in &mut world.players {player.activity=Some(Activity {id:EpisodeId(0),action:action.clone(),started:SimTime::ZERO,ends:SimTime(60),attribution:EpisodeAttribution::default(),expedition:None});}
    }

    #[test]
    fn an_injured_episode_is_counted_once_however_many_blows_landed() {
        let mut world=fixture(1);
        attribution_episode(&mut world,a2_protocol::Action::Hunt {hours:1});
        let (world,_)=episode_where(&world,&[PlayerId(0)],BOAR,2,|world,fought|fought.won&&world.players[0].body.hp<=180);
        assert_eq!(world.players[0].episode_damage,200-world.players[0].body.hp);
        assert_eq!(world.misinformation_metrics,crate::shared::Shared::from(MisinformationMetrics {injured_episodes:1,attributed_harms:0,unknown_episodes:1}));
    }

    #[test]
    fn a_lethal_fight_preserves_selected_wrong_belief_evidence() {
        let mut world=fixture(1);world.players[0].body.hp=10;
        // This checks lethal attribution; keep its victim from winning or fleeing before the lethal hit.
        let idle=world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap();std::sync::Arc::make_mut(&mut world.battle).bridge.as_mut().unwrap().player_doctrine=a2_battle::DoctrineId(idle as u16);world.players[0].policy.retreat_below=Permille::ZERO;world.players[0].policy.potion_below=Permille::ZERO;
        std::sync::Arc::make_mut(&mut world.content).facts.push(FactKindDef {id:FactKindId(0),name:"zone-danger".into(),args:vec![FactType::Location],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("zone-danger".into()),track:true,floor:0,cap:1000});std::sync::Arc::make_mut(&mut world.content).resolve_runtime().unwrap();
        attribution_episode(&mut world,a2_protocol::Action::Travel {to:LocationId(0)});
        let cause=world.record(Receipt::WrongBeliefUse {user:PlayerId(0),what:FactKey {kind:FactKindId(0),a:0,b:0},actual:1,believed:0},LocationId(0));
        let attribution=&mut world.players[0].activity.as_mut().unwrap().attribution;
        attribution.known=true;attribution.wrong_belief_causes=vec![cause];
        assert!(!world.combat(&[PlayerId(0)],LocationId(0),SENTINEL,3,EpisodeId(0),0,None).won);
        assert!(world.players[0].activity.is_none());
        assert_eq!(world.misinformation_metrics,crate::shared::Shared::from(MisinformationMetrics {injured_episodes:1,attributed_harms:1,unknown_episodes:0}));
        let harm=events(&world,"misinformation-harm")[0];
        assert_eq!(harm.value,10,"the harm is the hit points the fight took");
        assert!(harm.reasons.iter().any(|reason|reason.reference==ReasonRef::Event(cause)));
        let Life::Dead {event,..}=world.players[0].life else {panic!("the fight must be lethal");};
        assert!(harm.id<event);
        let death=&world.chronicle[event.index()];
        assert!(death.fact.is_some_and(|fact|fact.kind==FactKindId(0)),"the zone's danger is on the receipt");
    }

    #[test]
    fn what_the_dead_carried_passes_to_those_who_held_the_field_and_never_to_those_who_ran() {
        let mut world=fixture(2);world.players[0].body.hp=0;
        world.die(PlayerId(0),LocationId(0),&[PlayerId(0),PlayerId(1)],&[],&[],DeathCause::Unknown);
        assert_eq!(world.items[0].owner,ItemOwner::Location(LocationId(0)),"nobody held the field, so the blade lies where its owner fell");
        assert!(events(&world,"loot-after-death").is_empty());
        let mut held=fixture(2);held.players[0].body.hp=0;
        held.die(PlayerId(0),LocationId(0),&[PlayerId(0),PlayerId(1)],&[PlayerId(1)],&[],DeathCause::Unknown);
        assert_eq!(held.items[0].owner,ItemOwner::Player(PlayerId(1)));
        assert_eq!(held.players[0].weapon,None);
        held.validate_invariants().unwrap();
    }

    #[test]
    fn a_maiming_is_chronicled_carried_and_brought_into_every_later_fight() {
        // A novice among kobold sentinels, whose blows can cost a part of someone who lives through them.
        let base=fixture(1);assert_eq!(base.players[0].body.level,1);
        let (mut world,_)=episode_where(&base,&[PlayerId(0)],SENTINEL,2,|world,_|world.players[0].is_alive()&&world.players[0].fighting.injuries.iter().any(|injury|injury.permanent));
        let injury=*world.players[0].fighting.injuries.iter().find(|injury|injury.permanent).unwrap();
        let novice=&base.players[0].body;let body=&mut world.players[0].body;
        (body.level,body.xp,body.hp_max)=(novice.level,novice.xp,novice.hp_max);body.hp=body.hp.min(body.hp_max);
        assert_eq!(injury.mends,None);assert!(world.combat_metrics.injuries.permanent>=1);
        let chronicled=events(&world,"lasting-injury");
        assert!(chronicled.iter().any(|event|event.actors==vec![PlayerId(0)]&&crate::bridge::injury_of_value(event.value)==(injury.part,injury.wound)));
        assert!(world.fights.iter().any(|fight|fight.players==vec![PlayerId(0)]),"a fight that maimed someone is kept");
        // Days later it has not mended, and the next fight is fought with it.
        world.time=SimTime(world.time.0+30*1440);world.mend();
        assert!(world.players[0].fighting.injuries.contains(&injury));
        world.players[0].body.hp=world.players[0].body.hp_max;
        let setup=world.encounter_setup(&[PlayerId(0)],BOAR,1,EpisodeId(900),0);
        let carried=setup.combatants[0].injuries.iter().find(|carried|carried.part.0==injury.part&&carried.wound.map(|wound|wound.0)==injury.wound).expect("the injury enters the fight");
        let blood=world.battle.core.blood.expect("the body retains its blood measurement");
        let initial=a2_battle::Battle::new(&world.battle,&setup,Recorder::Off).state().actors[0].gauges[blood.index()].cur;
        let mut quiet=setup.clone();let idle=a2_battle::DoctrineId(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap() as u16);for actor in &mut quiet.combatants {actor.doctrine=idle;}quiet.limits.max_ticks=world.battle.rules.upkeep_ticks+1;
        let quiet=a2_battle::resolve(&world.battle,&quiet,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
        assert_eq!(quiet.carryover[0].blood,initial,"the closed old injury causes no blood loss on a real upkeep");
        assert!(quiet.carryover[0].injuries.iter().any(|known|known.id==carried.id&&known.permanent),"its permanent injury identity remains while the bleeding stays closed");
        let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Log);
        assert!(outcome.log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::EnteredHurt {actor,part,..} if actor==ActorId(0)&&part.0==injury.part)));
        let whole=a2_battle::Battle::new(&world.battle,&{let mut sound=setup.clone();sound.combatants[0].injuries.clear();sound},Recorder::Off);
        let hurt=a2_battle::Battle::new(&world.battle,&setup,Recorder::Off);
        assert!(hurt.state().actors[0].capacities.iter().zip(&whole.state().actors[0].capacities).any(|(hurt,whole)|hurt<whole),"what was lost shows in what the body can do");
        // A clean win adds no categorical wound or functional loss. Plain structural
        // scuffs remain exact receipts, and every old injury keeps its identity and source.
        let before=world.players[0].fighting.injuries.iter().filter(|carried|carried.permanent).count();
        let mut rejected_wounding_win=false;
        let (after,_)=(900..1300).find_map(|episode| {
            let mut trial=world.clone();let fought=trial.combat(&[PlayerId(0)],LocationId(0),BOAR,1,EpisodeId(episode),0,None);
            let old=&world.players[0].fighting.injuries;let carried=&trial.players[0].fighting.injuries;
            let same_old=old.iter().all(|known|carried.iter().any(|after|after.id==known.id&&after.origin==known.origin&&after.origin_event==known.origin_event));
            let clean=carried.iter().filter(|after|!old.iter().any(|known|known.id==after.id)).all(|after|after.wound.is_none()&&after.condition==a2_battle::Condition::Sound&&!after.permanent);
            if fought.won&&carried.iter().any(|after|after.wound.is_some()&&!old.iter().any(|known|known.id==after.id)) {assert!(!clean,"a new categorical wound must fail the clinical criterion");rejected_wounding_win=true;}
            (fought.won&&same_old&&clean).then_some((trial,episode))
        }).expect("a win without a new wound or impaired part");
        assert!(rejected_wounding_win,"an actual win with a new categorical wound is rejected before accepting a sound structural scuff");
        for known in &world.players[0].fighting.injuries {assert!(after.players[0].fighting.injuries.iter().any(|carried|carried.id==known.id&&carried.origin==known.origin&&carried.origin_event==known.origin_event),"the old injury keeps its exact identity, source and historic event");}
        let new:Vec<_>=after.players[0].fighting.injuries.iter().filter(|carried|!world.players[0].fighting.injuries.iter().any(|known|known.id==carried.id)).collect();
        assert!(!new.is_empty(),"a raw structural scuff is retained even though it leaves the part sound");assert!(new.iter().all(|carried|carried.wound.is_none()&&carried.condition==a2_battle::Condition::Sound&&!carried.permanent));
        assert_eq!(after.players[0].fighting.injuries.iter().filter(|carried|carried.permanent).count(),before);
    }

    #[test]
    fn what_a_fight_teaches_about_a_monster_becomes_belief_and_returns_as_a_briefing() {
        use crate::bridge::{confidence_byte,confidence_permille};
        use a2_battle::{KnowledgeFact,Provenance,Subject};
        let mut world=fixture(1);veteran(&mut world,PlayerId(0));
        let kind=FactKindId(0);
        std::sync::Arc::make_mut(&mut world.content).facts.push(FactKindDef {id:kind,name:"monster-technique".into(),args:vec![FactType::Monster],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some("monster-technique".into()),track:false,floor:0,cap:16});std::sync::Arc::make_mut(&mut world.content).resolve_runtime().unwrap();
        world.links=crate::shared::Shared::from(crate::bridge::Links::new(&world.content,&world.battle));
        let techniques=world.links.techniques[BOAR.index()].clone();
        assert!(!techniques.is_empty(),"a boar has something worth learning to read");
        assert!(world.combatant(PlayerId(0),ActorId(0),false,&[BOAR]).knowledge.is_empty(),"nothing is known before anything is seen");
        // A fight in which the boar's charge was watched to the end.
        let (mut world,_)=episode_where(&world,&[PlayerId(0)],BOAR,2,|world,fought|fought.won&&world.players[0].beliefs.iter().any(|belief|belief.key.kind==kind));
        let belief=world.players[0].beliefs.iter().find(|belief|belief.key.kind==kind).unwrap().clone();
        assert_eq!((belief.key.a,belief.value,belief.source.clone(),belief.hops),(u32::from(BOAR.0),1,Source::Observed,0));
        let gain=world.battle.rules.signature_gain;
        // Each watching adds the same, until the fighter is as sure as anyone can be.
        let sure=|times:u8|u8::try_from((u16::from(times)*u16::from(gain)).min(255)).unwrap();
        let watched=(1..=7u8).find(|times|confidence_permille(sure(*times))==i32::from(belief.confidence.get())).unwrap_or_else(||panic!("the belief is as sure as the watching made the fighter: {} with gain {gain}",belief.confidence.get()));
        // Into the next fight with that kind it goes back as what it was: seen, and that sure.
        let signature=world.battle.core.signature.unwrap();
        let entered=world.combatant(PlayerId(0),ActorId(0),false,&[BOAR]);
        assert_eq!(entered.knowledge.len(),techniques.len());
        for &ability in &techniques {
            let fact=entered.knowledge.iter().find(|fact|fact.subject==Subject::Ability(ability)).expect("each technique of the kind is briefed");
            assert_eq!((fact.key,fact.value,fact.provenance),(signature,1,Provenance::Observed));
            assert!(fact.confidence.abs_diff(sure(watched))<=1,"confidence survives the round trip: {} for {}",fact.confidence,sure(watched));
            assert_eq!(*fact,KnowledgeFact {key:signature,subject:Subject::Ability(ability),value:1,confidence:confidence_byte(i32::from(belief.confidence.get())),provenance:Provenance::Observed,last_confirmed:0});
        }
        assert!(world.combatant(PlayerId(0),ActorId(0),false,&[HILL_WOLF]).knowledge.is_empty(),"knowing boars says nothing of wolves");
        // The same belief had from someone is a briefing; had at third hand, a rumor.
        let told=|world:&mut World,hops:u8|{let held=world.players[0].beliefs.iter_mut().find(|belief|belief.key.kind==kind).unwrap();held.source=Source::Told(PlayerId(0));held.hops=hops;world.combatant(PlayerId(0),ActorId(0),false,&[BOAR]).knowledge[0].provenance};
        assert_eq!(told(&mut world,1),Provenance::Briefed);assert_eq!(told(&mut world,3),Provenance::Rumor);
        // Watching it again makes the fighter surer, never less sure.
        world.players[0].beliefs.iter_mut().find(|belief|belief.key.kind==kind).unwrap().source=Source::Observed;
        let (again,_)=(500..900).find_map(|episode|{let mut trial=world.clone();let fought=trial.combat(&[PlayerId(0)],LocationId(0),BOAR,2,EpisodeId(episode),0,None);fought.won.then_some((trial,episode))}).expect("a second fight won in some seeded encounter");
        let held:Vec<_>=again.players[0].beliefs.iter().filter(|held|held.key.kind==kind).collect();
        assert_eq!(held.len(),1,"still one thing known about the kind");
        assert!(held[0].confidence>=belief.confidence&&(held[0].confidence>belief.confidence||belief.confidence==Permille::ONE),"surer, or already as sure as can be");
    }

    #[test]
    fn wounds_mend_on_their_day_and_stress_eases_while_what_is_permanent_stays() {
        let mut world=fixture(1);let now=world.time;
        let wound=|mends,permanent|crate::bridge::Wounding {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,blood_checked:now,condition:a2_battle::record::Condition::Sound,damage:0,detached:false,care:0,part:1,wound:Some(0),severity:1,permanent,treated:false,since:now,mends,prosthetic:None,dressing:0,open_until:None,tended:a2_base::SimTime(0),foul:0,infected:false,dealt_in:None};
        world.players[0].fighting.injuries=vec![wound(Some(SimTime(now.0+1440)),false),wound(Some(SimTime(now.0+3*1440)),false),wound(None,true)];for (index,injury) in world.players[0].fighting.injuries.iter_mut().enumerate() {injury.id=a2_battle::InjuryInstanceId(index as u32);}world.players[0].fighting.next_injury=3;
        world.players[0].nerve.stress=25;let fade=u16::try_from(world.bridge().stress_fade).unwrap();
        world.time=SimTime(now.0+1440);world.mend();
        assert_eq!(world.players[0].fighting.injuries.len(),2);assert_eq!(world.players[0].nerve.stress,25-fade);
        world.time=SimTime(now.0+10*1440);world.mend();
        // A wound keeps the identity it was given; the permanent one was the third.
        assert_eq!(world.players[0].fighting.injuries,vec![crate::bridge::Wounding {id:a2_battle::InjuryInstanceId(2),..wound(None,true)}]);
    }
}
