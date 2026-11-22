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
use a2_battle::{ActorId,Arena,Build,CombatantSetup,Equipped,KnowledgeFact,Limits,Objective,Outcome,Placement,Provenance,Setup,SideSetup,Subject,ZoneDef,ZoneId};
use a2_protocol::{Reason,ReasonRef};
use crate::bridge::{FightLoot,MONSTERS,PARTY,confidence_byte};
use crate::combat::Met;
use crate::state::*;
use crate::World;

/// Structural bounds on a boss fight: it is the longest fight a floor has, and still ends
/// far inside these.
const LIMITS:Limits=Limits {max_events:160_000,max_ticks:16_000};

impl World {
    pub(crate) fn boss_mapping(&self,boss:BossId)->&BossBridge {
        let index=self.links.bosses[boss.index()].expect("every world boss has a battle counterpart");
        &self.bridge().bosses[usize::from(index)]
    }

    /// What a group goes in believing about each phase, as `(phase, pattern, confidence)`:
    /// what its surest member believes. A phase nobody believes anything about is absent.
    /// This is the group's plan as the record of a surprise reads it; what each fighter knows
    /// of the techniques is `fighter_preparation`.
    pub fn boss_preparation(&self,boss:BossId,members:&[PlayerId])->Vec<(u16,i32,Permille)> {
        let Some(kind)=self.content.runtime.fact(FactName::BossPattern) else {return Vec::new();};
        (0..self.content.bosses[boss.index()].phases.len()).filter_map(|phase| {
            let number=u16::try_from(phase+1).expect("phase fits");
            members.iter().flat_map(|&member|self.players[member.index()].beliefs.iter().map(move |belief|(member,belief)))
                .filter(|(_,belief)|belief.key.kind==kind&&belief.key.a==u32::from(boss.0)&&belief.key.b==u32::from(number))
                .max_by_key(|(member,belief)|(belief.confidence,std::cmp::Reverse(*member))).map(|(_,belief)|(number,belief.value,belief.confidence))
        }).collect()
    }

    /// What one fighter goes in believing about each phase, as `(phase, pattern, confidence)`: the
    /// patterns they hold themselves, and so what they were told by whoever briefed them. Under the
    /// pooled-briefing switch it is the group's surest belief instead, as every fighter of a raid
    /// or a party had it before a briefing was a telling.
    pub(crate) fn fighter_preparation(&self,boss:BossId,fighter:PlayerId,group:&[PlayerId])->Vec<(u16,i32,Permille)> {
        if self.content.tuning.pooled_muster_briefing!=0 {return self.boss_preparation(boss,group);}
        self.boss_preparation(boss,&[fighter])
    }

    /// The fight for an attempt: the living group in id order with what they believe of
    /// each phase as knowledge of its techniques, then the boss with whatever earlier
    /// attempts left of it, and the script that carries it through its phases.
    pub fn boss_setup(&self,party:&[PlayerId],boss:BossId,episode:EpisodeId,index:u16)->Setup {
        let (pack,mapping,authored)=(&self.battle,self.boss_mapping(boss),&self.content.bosses[boss.index()]);
        // Believing a phase follows a pattern is knowing the look of the techniques that pattern is made of.
        let briefed=|fighter:PlayerId|->Vec<KnowledgeFact> {
            let mut briefing:Vec<KnowledgeFact>=Vec::new();
            let Some(signature)=pack.core.signature else {return briefing;};
            for (_,pattern,confidence) in self.fighter_preparation(boss,fighter,party) {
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
            briefing
        };
        let leader=party.first().and_then(|id|{let player=&self.players[id.index()];player.raid.filter(|raid|self.raids[raid.index()].active).map(|raid|self.raids[raid.index()].leader).or(player.party.filter(|group|self.parties[group.index()].active).map(|group|self.parties[group.index()].leader))});
        let mut combatants:Vec<CombatantSetup>=party.iter().enumerate().map(|(slot,&id)|{
            let mut combatant=self.combatant(id,ActorId(u16::try_from(slot).expect("party fits")),party.len()>1&&leader==Some(id),&[]);
            combatant.knowledge.extend(briefed(id));
            combatant
        }).collect();
        let lord=ActorId(u16::try_from(party.len()).expect("raid fits"));
        let species=&pack.species[mapping.species.index()];
        // What earlier attempts took from it is still gone until it has had time to recover.
        let total:u32=authored.phases.iter().map(|phase|phase.hp).sum();
        let share=i32::try_from(mul_div(i64::from(self.bosses[boss.index()].hp.min(total)),1000,i64::from(total.max(1)))).expect("share fits").clamp(0,1000);
        combatants.push(CombatantSetup {initial_life:Some(if matches!(self.bosses[boss.index()].life,a2_battle::LifeState::Fled|a2_battle::LifeState::Surrendered) {a2_battle::LifeState::Active}else{self.bosses[boss.index()].life}),stabilized_ticks:self.bosses[boss.index()].stabilized_ticks.saturating_sub(self.time.0.saturating_sub(self.bosses[boss.index()].injured_at.0).saturating_mul(pack.rules.nerve_ticks_per_minute)),damage_origin:None,origins:Vec::new(),next_injury:self.bosses[boss.index()].next_injury,order_scope:a2_battle::OrderScope::Side,orders:Vec::new(),company:None,id:lord,side:MONSTERS,species:mapping.species,body:species.body,attributes:Vec::new(),build:Build::default(),
            equipment:if self.bosses[boss.index()].equipment_kept {self.bosses[boss.index()].gear.clone()} else {species.loadout.iter().map(|&equipment|{let def=&pack.equipment[equipment.index()];Equipped {visor_open:false,part:None,slot:def.slot,equipment,integrity:def.integrity,quality:1000,provenance:0}}).collect()},
            consumables:Vec::new(),qualities:Vec::new(),injuries:self.bosses[boss.index()].injuries.clone(),start_shares:vec![(pack.core.vitality,share)],start_gauges:pack.core.blood.zip(self.bosses[boss.index()].blood).into_iter().chain((self.bosses[boss.index()].life==a2_battle::LifeState::Downed).then_some((pack.core.vitality,0))).collect(),start_statuses:Vec::new(),knowledge:Vec::new(),bonds:Vec::new(),nerve:None,doctrine:mapping.phases[0].doctrine,secondary_doctrine:None,
            placement:Placement::default(),leader:species.commander,retreat_below:0,potion_below:0});
        let state=&self.bosses[boss.index()];
        let elapsed=self.time.0.saturating_sub(state.injured_at.0);let upkeeps=crate::bridge::elapsed_blood_upkeeps(elapsed,pack);for injury in &mut combatants[party.len()].injuries {injury.bled=injury.bled.saturating_add(upkeeps);}
        let current=usize::from(state.phase).min(mapping.phases.len()-1);
        if state.equipment_kept {combatants[party.len()].doctrine=mapping.phases[current].doctrine;combatants[party.len()].start_statuses=mapping.phases.iter().take(current+1).filter_map(|phase|phase.status.map(|status|(status,1))).collect();}
        for (index,guard) in state.guards.iter().enumerate() {let mut guard=guard.clone();for injury in &mut guard.injuries {injury.bled=injury.bled.saturating_add(upkeeps);}guard.stabilized_ticks=guard.stabilized_ticks.saturating_sub(elapsed.saturating_mul(pack.rules.nerve_ticks_per_minute));guard.origins.clear();guard.id=ActorId(lord.0+1+index as u16);combatants.push(guard);}
        let mut next=lord.0+1+state.guards.len() as u16;
        if current==0&&!state.equipment_kept {combatants.extend(mapping.phases[0].arrivals(pack,MONSTERS,&mut next,party.len()));}
        let mut script=mapping.script(pack,lord,MONSTERS,next,party.len());
        // Previous phase transitions and reinforcements persist; corpses do not start new forms.
        let threshold=|predicate:&a2_battle::expr::Predicate|match predicate {
            a2_battle::expr::Predicate::Cmp(_,a2_battle::expr::Op::Lt,a2_battle::expr::Quantity::Const(below))=>Some(*below),
            a2_battle::expr::Predicate::And(parts)=>parts.iter().find_map(|predicate|match predicate {a2_battle::expr::Predicate::Cmp(_,a2_battle::expr::Op::Lt,a2_battle::expr::Quantity::Const(below))=>Some(*below),_=>None}),_=>None,
        };
        script.retain(|step|state.life!=a2_battle::LifeState::Dead&&!(state.equipment_kept&&matches!(&step.when,a2_battle::setup::ScriptWhen::Once(_,predicate) if threshold(predicate).is_some_and(|below|mapping.phases.iter().position(|phase|phase.below==below).is_some_and(|phase|phase<=current)))));
        for step in &mut script {if let a2_battle::setup::ScriptAction::Spawn(actor)=&mut step.action {actor.id=ActorId(next);next+=1;}}
        let zones=mapping.phases[current].ground.map(|ground|ZoneDef {id:ZoneId(0),from:0,to:0,features:Vec::new(),states:vec![pack.core.ground[ground.index()].expect("boss phase ground has a core binding")]}).into_iter().collect();
        let mut setup=Setup { opening: None,seed:a2_base::rng::stream_key(self.seed,crate::rng::RngTag::BattleSeed as u64,u64::from(episode.0),u64::from(index)),limits:LIMITS,arena:Arena {zones,bands:1},
            sides:vec![SideSetup {id:PARTY,objective:Objective::Kill,orders:self.harvest_orders(party,a2_content::Origin::BossPart(boss),species.body)},SideSetup {id:MONSTERS,objective:Objective::Kill,orders:Vec::new()}],combatants,script};
        self.prepare_damage_origins(&mut setup,party,Some(boss),episode,index);setup
    }

    pub(crate) fn validate_boss_carry(&self)->Result<(),String> {
        if self.bosses.len()!=self.content.bosses.len() {return Err("boss carry roster differs from content".into());}
        for (index,state) in self.bosses.iter().enumerate() {
            let id=BossId(index as u16);let authored=&self.content.bosses[index];
            // The world pack may author a boss with no phases; it stands at phase 0, the only one it has.
            if state.injured_at>self.time||state.origins.windows(2).any(|pair|pair[0]>=pair[1])||state.origins.iter().any(|origin|match origin.source {crate::bridge::WorldDamageSource::Player(id)=>id.index()>=self.players.len(),crate::bridge::WorldDamageSource::Boss(id)=>id.index()>=self.bosses.len(),crate::bridge::WorldDamageSource::Monster {monster,..}=>monster.index()>=self.content.monsters.len(),_=>false})||state.injuries.iter().any(|injury|injury.origin.is_some_and(|origin|origin.index()>=state.origins.len()))||state.guards.iter().any(|guard|guard.damage_origin.is_some_and(|origin|origin.index()>=state.origins.len())||guard.injuries.iter().any(|injury|injury.origin.is_some_and(|origin|origin.index()>=state.origins.len()))) {return Err("invalid retained boss damage origin".into());}
            let injury_ids_valid=|injuries:&[a2_battle::Injury],next:u32|injuries.iter().enumerate().all(|(at,injury)|injury.id.0<next&&injuries[..at].iter().all(|known|known.id!=injury.id));
            if !injury_ids_valid(&state.injuries,state.next_injury)||state.guards.iter().any(|guard|!injury_ids_valid(&guard.injuries,guard.next_injury)) {return Err("invalid retained boss injury identity".into());}
            if state.contribution.windows(2).any(|pair|pair[0].0>=pair[1].0)||state.contribution.iter().any(|(id,damage)|id.index()>=self.players.len()||*damage==0) {return Err("invalid boss contribution".into());}
            if state.blood.is_some_and(|blood|blood<0)||state.stabilized_ticks>self.battle.core.stabilized.map_or(0,|status|self.battle.statuses[status.index()].duration)||state.hp>authored.phases.iter().map(|phase|phase.hp).sum()||usize::from(state.phase)>=authored.phases.len().max(1)||state.killer.is_some_and(|id|id.index()>=self.players.len()) {return Err("invalid boss vitality, phase or killer".into());}
            let Some(mapping)=self.links.bosses.get(index).copied().flatten() else {
                if state.equipment_kept||!state.injuries.is_empty()||!state.gear.is_empty()||!state.guards.is_empty()||!state.extracted.is_empty()||!state.origins.is_empty()||!state.contribution.is_empty()||state.killer.is_some() {return Err("unmapped boss retains battle carry".into());}
                continue;
            };
            let species=self.bridge().bosses[usize::from(mapping)].species;let mapping=&self.bridge().bosses[usize::from(mapping)];
            if state.guards.iter().any(|guard|mapping.sentinel!=Some(guard.species)&&!mapping.phases.iter().any(|phase|phase.reinforcements.iter().any(|reinforcement|reinforcement.species==guard.species))||guard.species.index()>=self.battle.species.len()||guard.body!=self.battle.species[guard.species.index()].body) {return Err("invalid retained guard species or body".into());}
            if state.equipment_kept||!state.injuries.is_empty()||!state.gear.is_empty()||!state.guards.is_empty() {self.boss_setup(&[],id,EpisodeId(0),0).validate(&self.battle).map_err(|error|format!("boss carry: {error}"))?;}
            for guard in &state.guards {
                let blood=self.battle.core.blood.and_then(|blood|guard.start_gauges.iter().rev().find(|(gauge,_)|*gauge==blood).map(|(_,value)|*value));
                if guard.initial_life.is_some()&&self.battle.core.blood.is_some()&&blood.is_none()||!self.carried_blood_valid(blood,guard.species,||guard.clone()) {return Err("invalid retained guard physiology".into());}
            }
            if state.equipment_kept&&state.blood.is_none()||!self.carried_blood_valid(state.blood,species,||self.boss_setup(&[],id,EpisodeId(0),0).combatants.into_iter().next().expect("a boss setup contains its boss"))||state.life==a2_battle::LifeState::Dead&&state.hp!=0||state.fallen.is_some()&&state.life!=a2_battle::LifeState::Dead||state.stabilized_ticks>0&&state.life!=a2_battle::LifeState::Downed {return Err("invalid retained boss physiology".into());}
            let body=&self.battle.bodies[self.battle.species[species.index()].body.index()];
            if state.extracted.iter().any(|part|part.index()>=body.parts.len())||state.extracted.iter().enumerate().any(|(i,part)|state.extracted[..i].contains(part)) {return Err("invalid extracted boss instance".into());}
        }Ok(())
    }

    /// The killing source wins if still alive; otherwise actual damage to this boss decides,
    /// with ascending player identity breaking equal contributions.
    fn boss_prize_winner(&self,boss:BossId,living:&[PlayerId])->PlayerId {
        let state=&self.bosses[boss.index()];
        state.killer.filter(|id|living.contains(id)).or_else(||state.contribution.iter().filter(|(id,_)|living.contains(id)).max_by_key(|(id,damage)|(*damage,std::cmp::Reverse(*id))).map(|(id,_)|*id)).unwrap_or(*living.first().expect("a prize requires a surviving recipient"))
    }

    /// The belief a fight proved wrong, if this fighter went in with a plan for a phase they
    /// reached and that phase was something else: `(fact, what was believed, whose plan)`. The
    /// plan is the fighter's own belief and whose it is whoever told them, or they themselves
    /// when they held it from their own sight or another route than a telling. Having no plan
    /// for a phase is ignorance, not misinformation.
    pub(crate) fn misleading_briefing(&self,boss:BossId,party:&[PlayerId],fighter:PlayerId,outcome:&Outcome)->Option<(FactKey,i32,PlayerId)> {
        let kind=self.content.runtime.fact(FactName::BossPattern)?;
        let actor=outcome.carryover.get(party.len())?.actor;
        let pooled=self.content.tuning.pooled_muster_briefing!=0;
        self.fighter_preparation(boss,fighter,party).into_iter().filter(|(phase,_,_)|self.boss_mapping(boss).phases.get(usize::from(*phase).saturating_sub(1)).is_some_and(|phase|outcome.phases.iter().any(|entered|entered.actor==actor&&entered.doctrine==phase.doctrine&&entered.observers.iter().any(|actor|actor.index()<party.len()))))
            .find(|(phase,believed,_)|*believed!=i32::from(self.content.bosses[boss.index()].phases[usize::from(*phase)-1].pattern.0))
            .map(|(phase,believed,_)|{
                let key=FactKey {kind,a:u32::from(boss.0),b:u32::from(phase)};
                // The pooled plan is the group's and the leader laid it; a fighter's own belief is theirs or its teller's.
                let planner=if pooled {
                    party.first().and_then(|id|self.players[id.index()].raid).filter(|raid|self.raids[raid.index()].active).map(|raid|self.raids[raid.index()].leader).unwrap_or(party[0])
                } else {
                    match self.players[fighter.index()].beliefs.binary_search_by_key(&key,|belief|belief.key) {Ok(at)=>match self.players[fighter.index()].beliefs[at].source {Source::Told(teller)=>teller,_=>fighter},Err(_)=>fighter}
                };
                (key,believed,planner)
            })
    }

    /// One attempt on the boss of the room the group stands in.
    pub(crate) fn attempt_boss(&mut self,id:PlayerId,episode:EpisodeId) {
        let location=self.players[id.index()].body.location;
        let boss=self.content.bosses.iter().filter(|boss|!self.content.is_retired(boss.id)).find(|boss|boss.location==location).expect("boss validated").clone();
        if self.bosses[boss.id.index()].fallen.is_some() {return;}
        let members=self.living_members(&self.group_members(id));
        let raid=self.players[id.index()].raid.filter(|raid|self.raids[raid.index()].active);
        let prepared=self.boss_preparation(boss.id,&members);
        let attempt=self.record_with_decision(Receipt::BossAttempt {raiders:members.iter().copied().collect(),boss:boss.id},location,id);
        crate::decision_corpus::attempt(raid.and_then(|raid|self.raids[raid.index()].muster),attempt);
        let fight=FightId(self.fight_count);
        let engaged=self.engage(&members,location,Met::Boss(boss.id),episode,0,Some(attempt));
        // The fight is waiting on someone's choice: nothing has happened yet, and whoever
        // is trying this episode will throw the attempt away and ask.
        let mut engaged=engaged;let Some(outcome)=engaged.outcome.take() else {return;};
        self.settle_boss_attempt(id,boss.id,members,episode,raid,prepared,attempt,fight,engaged,*outcome);
    }

    pub(crate) fn release_unfought_boss(&mut self,player:PlayerId,activity:&crate::state::Activity) {
        if !matches!(activity.action,a2_protocol::Action::FightBoss) {return;}
        let Some(boss)=self.bosses.iter().position(|state|state.engaged_by==Some(player)) else {return;};
        if self.active_encounters.iter().any(|encounter|encounter.id.episode==activity.id&&!encounter.settled) {return;}
        if self.players.iter().any(|other|other.id!=player&&other.is_alive()&&other.activity.as_ref().is_some_and(|held|held.id==activity.id)) {return;}
        let boss=self.content.bosses[boss].id;
        self.bosses[boss.index()].engaged_by=None;
        self.unschedule(|event|matches!(event,EventKind::BossReset {boss:pending} if *pending==boss));
        self.schedule(SimTime(self.time.0.checked_add(u32::from(self.content.tuning.boss_reset_minutes)).expect("reset time fits")),EventKind::BossReset {boss});
    }

    pub(crate) fn settle_boss_attempt(&mut self,id:PlayerId,boss_id:BossId,members:Vec<PlayerId>,episode:EpisodeId,raid:Option<RaidId>,prepared:Vec<(u16,i32,Permille)>,attempt:EventId,fight:FightId,engaged:crate::combat::Engaged,outcome:a2_battle::Outcome) {
        let boss=self.content.bosses[boss_id.index()].clone();
        let location=boss.location;
        let fact=self.content.runtime.fact(FactName::BossPattern);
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
                    self.learn_with_causes(member,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(boss.id.0),b:u32::from(number)},value:i32::from(authored.pattern.0),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false},&[attempt]);
                }
            }
        }
        // What the fight took from the boss stays taken until it resets.
        let total:u32=boss.phases.iter().map(|phase|phase.hp).sum();
        let living=self.living_members(&members);
        let won=!living.is_empty()&&outcome.results.iter().any(|(side,result)|*side==PARTY&&*result==a2_battle::SideResult::Won);
        // A lord the raid beat who is still in the room can no longer fight, and they finish him where he lies.
        let survives=lord.alive&&!(won&&matches!(lord.status,a2_battle::LifeState::Active|a2_battle::LifeState::Downed));
        self.bosses[boss.id.index()].hp=if survives {u32::try_from(mul_div(i64::from(lord.vitality.max(0)),i64::from(total),i64::from(lord.vitality_max.max(1)))).expect("boss hp fits").clamp(1,total)}else{0};
        self.bosses[boss.id.index()].life=if survives {lord.status} else {a2_battle::LifeState::Dead};self.bosses[boss.id.index()].blood=Some(lord.blood);self.bosses[boss.id.index()].stabilized_ticks=lord.stabilized_ticks;self.bosses[boss.id.index()].injuries=lord.injuries.clone();self.bosses[boss.id.index()].origins=engaged.origins.clone();self.bosses[boss.id.index()].next_injury=lord.next_injury;self.bosses[boss.id.index()].injured_at=self.time;
        self.bosses[boss.id.index()].gear=lord.equipment.clone();self.bosses[boss.id.index()].equipment_kept=true;
        let mut guards=Vec::new();
        for carry in outcome.carryover.iter().skip(party.len()+1).filter(|carry|matches!(carry.status,a2_battle::LifeState::Active|a2_battle::LifeState::Downed)) {
            let actor=self.fights.iter().find(|record|record.id==fight).expect("boss fight is retained").setup.combatants.iter().chain(self.fights.iter().find(|record|record.id==fight).expect("boss fight is retained").setup.script.iter().filter_map(|step|match &step.action {a2_battle::setup::ScriptAction::Spawn(actor)=>Some(actor.as_ref()),_=>None})).find(|actor|actor.id==carry.actor).expect("a carried guard came from the fight setup");
            let mut guard=actor.clone();guard.initial_life=Some(carry.status);guard.injuries=carry.injuries.clone();guard.next_injury=carry.next_injury;guard.stabilized_ticks=carry.stabilized_ticks;guard.damage_origin=actor.damage_origin;guard.equipment=carry.equipment.clone();guard.start_shares=vec![(self.battle.core.vitality,a2_battle::num::share(carry.vitality,carry.vitality_max))];guard.start_gauges=carry.gauges.iter().copied().chain(self.battle.core.blood.map(|blood|(blood,carry.blood))).collect();guard.start_statuses=carry.statuses.iter().filter(|status|Some(**status)!=self.battle.core.stabilized).map(|status|(*status,1)).collect();guards.push(guard);
        }
        self.bosses[boss.id.index()].guards=guards;
        if self.bosses[boss.id.index()].killer.is_none() {self.bosses[boss.id.index()].killer=outcome.deaths.iter().find(|death|death.target==lord.actor).and_then(|death|death.origin).and_then(|origin|engaged.origins.get(origin.index())).and_then(|origin|match origin.source {crate::bridge::WorldDamageSource::Player(player)=>Some(player),_=>None});}
        for impact in outcome.impacts.iter().filter(|impact|impact.target==lord.actor&&impact.vitality>0) {
            let Some(&player)=party.get(impact.attacker.index()) else {continue;};
            let contribution=&mut self.bosses[boss.id.index()].contribution;
            let at=match contribution.binary_search_by_key(&player,|(player,_)|*player) {Ok(at)=>at,Err(at)=>{contribution.insert(at,(player,0));at}};
            contribution[at].1=contribution[at].1.checked_add(u32::try_from(impact.vitality).expect("positive vitality damage")).expect("boss contribution fits");
        }
        // A part of it broken off is a thing someone carries home, whoever's turn it is.
        if won {
            let (pack,mapping)=(&self.battle,self.boss_mapping(boss.id));
            let body=&pack.bodies[pack.species[mapping.species.index()].body.index()];
            let mut yielded_parts:Vec<_>=lord.injuries.iter().filter(|injury|injury.detached&&!self.bosses[boss.id.index()].extracted.contains(&injury.part)).map(|injury|injury.part).collect();
            yielded_parts.sort_unstable();yielded_parts.dedup();
            let yielded:Vec<ItemKindId>=yielded_parts.iter().flat_map(|part|self.links.boss_drops[boss.id.index()].iter().filter(|(tag,_)|body.parts[part.index()].tags.contains(tag)).map(|(_,item)|*item)).collect();
            self.bosses[boss.id.index()].extracted.extend(yielded_parts);
            for kind in yielded {if let Some((owner,loot))=self.combat_drop(&living,location,kind,None) {self.record_fight_loot(fight,owner,loot);}}
            self.guard_keys(&living,location,boss.sentinel,&outcome.carryover[party.len()+1..],episode);
        }
        let cleared=won&&!survives;
        let mut fallen_to=None;
        if cleared {
            // The prize goes to whoever struck the blow that ended it, or failing that to whoever did the most.
            let winner=self.boss_prize_winner(boss.id,&living);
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
            let retreat=self.record_with_causes(Receipt::BossRetreat {raiders:members.iter().copied().collect(),boss:boss.id},location,None,vec![Reason {reference:ReasonRef::Event(attempt),weight:1000}],Some(id));
            self.learn_turned_back(&members,&living,boss.id,retreat);
            // The room is open again to whoever comes next, and the boss is as this fight
            // left it until it has had its time undisturbed: a later attempt starts that time over.
            self.bosses[boss.id.index()].engaged_by=None;
            self.unschedule(|event|matches!(event,EventKind::BossReset {boss:pending} if *pending==boss.id));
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
        world.bosses[0]=BossState {life:a2_battle::LifeState::Active,blood:None,stabilized_ticks:0,contribution:Vec::new(),origins:Vec::new(),next_injury:0,injured_at:SimTime::ZERO,guards:Vec::new(),killer:None,equipment_kept:false,injuries:Vec::new(),gear:Vec::new(),extracted:Vec::new(),hp:2500,phase:0,engaged_by:Some(PlayerId(0)),attempts:1,fallen:None};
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
                world.learn(PlayerId(u32::try_from(player).unwrap()),Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:pattern,confidence:Permille::ONE,source:Source::Told(PlayerId(0)),hops:1,learned:SimTime::ZERO,contested:false});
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

    #[test]
    fn live_boss_settlement_keeps_the_frontier_realm_running() {
        let mut world=chamber(3);company(&mut world);world.queue.clear();world.live_encounters=true;
        std::sync::Arc::make_mut(&mut world.content).tuning.max_episode_minutes=60;world.content_fp=world.content.fingerprint();
        for player in &mut world.players {player.body.level=100;player.policy.retreat_below=Permille::ZERO;player.activity=Some(Activity {id:EpisodeId(0),action:Action::FightBoss,started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});}
        world.next_episode=1;world.begin_live_episode(PlayerId(0));let content=world.content.clone();let pack=world.battle.clone();
        while let Some(next)=world.next_encounter_instant() {world.advance_encounters_through(next,1).unwrap();world=World::restore(&content,&pack,&world.snapshot()).unwrap();}
        assert!(world.bosses[LORD.index()].fallen.is_some());assert_eq!(world.bosses[LORD.index()].hp,0);assert_eq!(world.bosses[LORD.index()].engaged_by,None);
        assert_eq!(events(&world,"boss-cleared").len(),1);assert_eq!(events(&world,"last-attack").len(),1);assert_eq!(world.ended,None,"securing the live frontier leaves its inhabitants running");
        let settled=world.hash();assert_eq!(world.advance_encounters_through(SimTime(60).into(),100).unwrap(),0);assert_eq!(world.hash(),settled);
    }

    /// Everyone here hunting as one party under the first of them.
    pub(crate) fn company(world:&mut World) {
        let members:Vec<PlayerId>=world.players.iter().map(|player|player.id).collect();
        world.parties.push(Party {id:PartyId(0),leader:PlayerId(0),members,pending_members:Vec::new(),active:true,suspended:false,hunts:0,loot_cursor:0});
        for player in &mut world.players {player.party=Some(PartyId(0));}
    }
    /// Everyone here in a raid called on the lord, each told `plan` as `(phase, pattern)` by its leader.
    pub(crate) fn raid(world:&mut World,plan:&[(u16,i32)]) {
        let members:Vec<PlayerId>=world.players.iter().map(|player|player.id).collect();
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:members.clone(),active:true,muster:None,boss:LORD,loot_cursor:0});
        for player in &mut world.players {player.raid=Some(RaidId(0));}
        for member in members {for &(phase,pattern) in plan {
            let key=FactKey {kind:FactKindId(0),a:0,b:u32::from(phase)};
            world.learn(member,Belief {learned_event:None,origin:None,evidence:Default::default(),key,value:pattern,confidence:Permille::ONE,source:Source::Told(PlayerId(0)),hops:1,learned:SimTime::ZERO,contested:false});
        }}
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
    fn boss_arena_starts_with_the_current_phase_battle_ground() {
        let mut world=chamber(1);
        let bridge=world.links.bosses[LORD.index()].expect("the lord has a battle bridge");
        let pack=std::sync::Arc::make_mut(&mut world.battle);
        let state=pack.core.ground[a2_battle::tempo::Ground::Soft.index()].expect("soft is bound in battle rules");
        pack.bridge.as_mut().unwrap().bosses[usize::from(bridge)].phases[0].ground=Some(a2_battle::tempo::Ground::Soft);
        let setup=world.boss_setup(&[PlayerId(0)],LORD,EpisodeId(0),0);
        assert_eq!(setup.arena.zones.iter().map(|zone|zone.states.as_slice()).collect::<Vec<_>>(),[&[state][..]]);
    }

    #[test]
    fn opening_phase_reinforcements_start_in_the_encounter() {
        let mut world=chamber(3);
        let bridge=world.links.bosses[LORD.index()].expect("the lord has a battle bridge");
        let species=[world.links.monster(MonsterId(0)),world.links.monster(MonsterId(1)),world.links.monster(MonsterId(2))];
        let pack=std::sync::Arc::make_mut(&mut world.battle);
        pack.bridge.as_mut().unwrap().bosses[usize::from(bridge)].phases[0].reinforcements=species.into_iter().map(|species|a2_battle::pack::BossReinforcement {species,count:1,per_raiders:0}).collect();
        let setup=world.boss_setup(&[PlayerId(0)],LORD,EpisodeId(0),0);
        assert_eq!(setup.combatants[2..].iter().map(|actor|actor.species).collect::<Vec<_>>(),species);
        assert!(setup.script.iter().all(|step|!matches!(&step.action,a2_battle::setup::ScriptAction::Spawn(_))));
        setup.validate(&world.battle).unwrap();
    }

    #[test]
    fn restored_opening_phase_guards_are_not_spawned_again() {
        let mut world=chamber(1);
        let bridge=world.links.bosses[LORD.index()].expect("the lord has a battle bridge");
        let species=world.links.monster(MonsterId(1));
        std::sync::Arc::make_mut(&mut world.battle).bridge.as_mut().unwrap().bosses[usize::from(bridge)].phases[0].reinforcements=vec![a2_battle::pack::BossReinforcement {species,count:1,per_raiders:0}];
        let guard=world.monster_combatant(MonsterId(1),ActorId(2));
        world.bosses[0].equipment_kept=true;
        world.bosses[0].blood=Some(if world.battle.core.blood.is_some() {1} else {0});
        world.bosses[0].guards.push(guard);
        world.battle_fp=world.battle.fingerprint();
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        let setup=restored.boss_setup(&[PlayerId(0)],LORD,EpisodeId(1),0);
        assert_eq!(setup.combatants[1..].iter().map(|actor|actor.species).collect::<Vec<_>>(),[restored.boss_mapping(LORD).species,species]);
        setup.validate(&restored.battle).unwrap();
    }

    #[test]
    fn a_company_arriving_after_the_lord_fell_finds_nothing_to_fight() {
        let mut world=chamber(3);raid(&mut world,&TRUE_PLAN);
        world.bosses[LORD.index()].hp=0;world.boss_fell(LORD,PlayerId(0));
        assert!(world.bosses[LORD.index()].fallen.is_some());
        let settled=world.hash();
        world.attempt_boss(PlayerId(1),EpisodeId(0));
        assert_eq!(world.hash(),settled,"an attempt on a lord who is down changes nothing");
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
        // Each of them was told the plan when the raid formed, and goes in on what they hold.
        let mut stale=chamber(1);at_level(&mut stale,5);raid(&mut stale,&[(1,3),(2,1),(3,3)]);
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
    fn whoever_lives_through_a_retreat_holds_the_lord_to_ask_more_than_the_highest_level_among_them() {
        let mut world=chamber(2);at_level(&mut world,2);world.players[1].body.level=3;company(&mut world);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.facts.push(FactKindDef {id:FactKindId(1),name:"boss-turned-back".into(),args:vec![FactType::Boss],value:FactType::Level,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:0,cap:16});
        content.resolve_runtime().unwrap();
        let turned_back=|world:&World,player:&Player|player.beliefs.iter().find(|belief|belief.key.kind==FactKindId(1)).map(|belief|belief.value);
        let after=attempt_where(&world,|world|!cleared(world)&&living(world)>0);
        for player in &after.players {assert_eq!(turned_back(&after,player),player.is_alive().then_some(3),"each survivor holds the higher of the two levels turned back");}
        let mut sure=world.clone();
        for id in [PlayerId(0),PlayerId(1)] {sure.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:FactKindId(1),a:0,b:0},value:7,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});}
        let after=attempt_where(&sure,|world|!cleared(world)&&living(world)>0);
        assert!(after.players.iter().filter(|player|player.is_alive()).all(|player|turned_back(&after,player)==Some(7)),"a lower company turned back does not unlearn a higher one");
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
    fn a_lord_left_alive_but_unable_to_fight_falls_to_the_raid_that_beat_him() {
        let mut world=chamber(1);company(&mut world);
        let species=world.boss_mapping(LORD).species;let body=&world.battle.bodies[world.battle.species[species.index()].body.index()];
        let sources:Vec<a2_battle::PartId>=body.parts.iter().enumerate().filter(|(_,part)|part.source.is_some()).map(|(at,_)|a2_battle::PartId(u8::try_from(at).unwrap())).collect();
        assert!(!sources.is_empty(),"the lord acts through his parts");
        world.bosses[LORD.index()].injuries=sources.iter().enumerate().map(|(at,&part)|a2_battle::Injury {id:a2_battle::InjuryInstanceId(u32::try_from(at).unwrap()),origin:None,origin_event:None,bled:0,condition:a2_battle::Condition::Crippled,damage:0,detached:false,care:0,part,wound:None,severity:3,permanent:false,treated:true,prosthetic:None}).collect();
        world.bosses[LORD.index()].next_injury=u32::try_from(sources.len()).unwrap();
        world.attempt_boss(PlayerId(0),EpisodeId(0));
        assert!(world.bosses[LORD.index()].fallen.is_some(),"a lord who cannot lift a hand is finished where he lies");
        assert_eq!(world.bosses[LORD.index()].hp,0);
        assert_eq!(events(&world,"boss-cleared").len(),1);assert!(events(&world,"boss-retreat").is_empty());
        world.validate_invariants().unwrap();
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
        // The next companies are one level above the lord: both can win and either can be hurt.
        // The lord is whole again; their equipment and level agree, and only the briefing differs.
        let mut next_company=fresh.clone();at_level(&mut next_company,3);
        let mut told=next_company.clone();
        for listener in members {
            for belief in &seen {told.learn(listener,Belief {source:Source::Told(witness.id),hops:1,learned:SimTime::ZERO,..belief.clone()});}
        }
        assert_eq!(told.boss_preparation(LORD,&members).len(),3);
        let ((before,lost_before),(next,lost_next))=(tally(&next_company,60),tally(&told,60));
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
    fn an_attempt_interrupted_before_its_fight_frees_the_room_and_lets_the_boss_recover() {
        let mut world=chamber(2);
        std::sync::Arc::make_mut(&mut world.content).tuning.max_episode_minutes=360;
        world.queue.clear();world.decision_queue.clear();
        world.bosses[0].engaged_by=None;world.bosses[0].hp=1250;world.bosses[0].phase=1;
        world.schedule(SimTime(60),EventKind::BossReset {boss:LORD});
        let fight=Turn {acts:Vec::new(),action:Action::FightBoss};
        assert_eq!(world.apply(PlayerId(0),fight.clone()).action_failure,None);
        world.interrupt_activity_for_live_combat(PlayerId(0));
        assert_eq!(world.bosses[0].engaged_by,None,"nobody is fighting the boss once the attempt is cut off");
        let recovered=SimTime(world.time.0+u32::from(world.content.tuning.boss_reset_minutes));
        world.run_until(recovered);
        assert_eq!(world.bosses[0].phase,0,"the boss left alone recovers from the earlier attempt");
        assert_eq!(world.apply(PlayerId(1),fight).action_failure,None);
    }

    #[test]
    fn a_party_whose_leader_is_cut_off_keeps_the_room_for_the_rest_of_its_attempt() {
        let mut world=chamber(3);
        std::sync::Arc::make_mut(&mut world.content).tuning.max_episode_minutes=360;
        world.queue.clear();world.decision_queue.clear();world.bosses[0].engaged_by=None;
        company(&mut world);
        let fight=Turn {acts:Vec::new(),action:Action::FightBoss};
        assert_eq!(world.apply(PlayerId(0),fight).action_failure,None);
        assert!(world.players[1].activity.as_ref().is_some_and(|held|matches!(held.action,Action::FightBoss)));
        world.interrupt_activity_for_live_combat(PlayerId(0));
        assert_eq!(world.bosses[0].engaged_by,Some(PlayerId(0)),"the rest of the party are still at the attempt");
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
        assert_eq!(stale.misinformation_metrics,crate::shared::Shared::from(MisinformationMetrics {injured_episodes:hurt,attributed_harms:hurt,unknown_episodes:0}));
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
        assert_eq!(blank.misinformation_metrics,crate::shared::Shared::from(MisinformationMetrics {injured_episodes:hurt,attributed_harms:0,unknown_episodes:hurt}));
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
            assert_eq!(world.submit_external(me,Turn {acts:Vec::new(),action:Action::BattleMove {option:0,instance:request.options[0].sources[0].instance,target:request.target_groups[request.options[0].target_group as usize][0].actor,aim:None}}).action_failure,None);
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
    fn retained_boss_and_guard_clotting_keeps_exact_full_clock_division() {
        let mut world=chamber(3);let cut=a2_battle::WoundId(world.battle.wounds.iter().position(|wound|wound.name=="cut"&&wound.clots>0).unwrap() as u8);
        let part=|species:a2_battle::SpeciesId|a2_battle::PartId(world.battle.bodies[world.battle.species[species.index()].body.index()].parts.iter().position(|part|part.name=="torso").unwrap() as u8);
        let boss_part=part(world.boss_mapping(LORD).species);let mut guard=world.monster_combatant(MonsterId(1),ActorId(4));let guard_part=part(guard.species);
        let injury=|part|a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,part,wound:Some(cut),severity:1,permanent:false,treated:false,prosthetic:None,condition:a2_battle::Condition::Sound,damage:0,detached:false,care:0};
        world.bosses[0].injuries.push(injury(boss_part));world.bosses[0].next_injury=1;
        guard.injuries.push(injury(guard_part));guard.next_injury=1;world.bosses[0].guards.push(guard);
        let pack=std::sync::Arc::make_mut(&mut world.battle);pack.rules.nerve_ticks_per_minute=u32::MAX;pack.rules.upkeep_ticks=u32::MAX;world.time=SimTime(u32::MAX);
        let setup=world.boss_setup(&[PlayerId(0),PlayerId(1),PlayerId(2)],LORD,EpisodeId(1),0);
        assert_eq!((setup.combatants[3].injuries[0].bled,setup.combatants[4].injuries[0].bled),(u16::MAX,u16::MAX),"tick products are divided before the bounded clot counter saturates");
    }

    #[test]
    fn the_lord_can_offer_and_apply_an_actual_blow_to_a_waiting_person() {
        let mut world=chamber(1);at_level(&mut world,2);let mut setup=world.boss_setup(&[PlayerId(0)],LORD,EpisodeId(0),0);setup.limits.max_ticks=200;
        let mut engine=a2_battle::Battle::new(&world.battle,&setup,Recorder::Log);
        let admission:Vec<_>=engine.state().actors.iter().map(|actor|(actor.id,actor.side,actor.life,actor.gauges.clone(),actor.clocks.clone(),actor.anatomy)).collect();
        assert!(engine.state().actors.iter().all(|actor|actor.life==a2_battle::LifeState::Active),"a fresh chamber admits two active sides: {admission:?}");
        for _ in 0..1000 {
            let step=engine.advance();
            let log=match &step {a2_battle::Step::Done(outcome)=>&outcome.log,a2_battle::Step::Need(_)=>engine.log()};
            if log.events.iter().any(|event|matches!(event.kind,a2_battle::EventKind::DamageApplied {target:ActorId(0),by:Some(ActorId(1)),vitality,..} if vitality>0)) {return;}
            let a2_battle::Step::Need(request)=&step else {
                let starts:Vec<_>=log.events.iter().filter(|event|matches!(event.kind,a2_battle::EventKind::ActionStarted {actor:ActorId(1),..})).take(5).collect();
                let resolves:Vec<_>=log.events.iter().filter(|event|matches!(event.kind,a2_battle::EventKind::ActionResolved {actor:ActorId(1),..})).take(5).collect();
                let attacks:Vec<_>=log.events.iter().filter(|event|matches!(event.kind,a2_battle::EventKind::AttackResolved {attacker:ActorId(1),..})).take(5).collect();
                panic!("the lord must deliver a real blow before this controlled fight ends at {}: admission={admission:?}, final actors={:?}, starts={starts:?}, resolves={resolves:?}, attacks={attacks:?}",engine.state().now,engine.state().actors.iter().map(|actor|(actor.id,actor.life,actor.clocks.clone())).collect::<Vec<_>>());
            };
            let legal=(request.actor==ActorId(1)).then(||request.view.legal.iter().find(|legal|legal.target==Some(ActorId(0))&&world.battle.abilities[legal.ability.index()].effects.iter().any(|effect|matches!(effect,a2_battle::pack::Effect::Damage(_))))).flatten()
                .or_else(||(request.actor==ActorId(1)).then(||request.view.legal.iter().find(|legal|world.battle.abilities[legal.ability.index()].name=="advance")).flatten())
                .or_else(||request.view.legal.iter().find(|legal|legal.ability==world.battle.core.wait)).expect("each waiting source can advance or wait until its blow is available");
            engine.submit(request.actor,a2_battle::ActionIntent {instance:legal.instance,generation:legal.generation,ability:legal.ability,targets:legal.target.map_or(a2_battle::TargetSpec::SelfOnly,|target|a2_battle::TargetSpec::Actors(vec![target])),aim:world.battle.abilities[legal.ability.index()].restricted,stance:None}).unwrap();
        }
        panic!("the first boss phase must admit and resolve an actual blow");
    }

    #[test]
    fn retained_guard_retry_keeps_a_strict_replayable_fight_identity() {
        let mut world=chamber(3);briefed(&mut world);company(&mut world);
        let guard=world.monster_combatant(MonsterId(1),ActorId(4));
        world.bosses[0].guards.push(guard);
        world.attempt_boss(PlayerId(0),EpisodeId(0));
        let fight=&world.fights[0];
        assert_eq!(fight.count,1,"the encounter count names the boss alone");
        assert_eq!(fight.setup.combatants.len(),fight.players.len()+2,"the retained guard is an initial participant");
        let outcome=fight.resolve(&world.battle,Recorder::Off);assert_eq!(outcome.state_digest,fight.digest);
        let mut actual=std::collections::BTreeMap::<PlayerId,u32>::new();
        for impact in outcome.impacts.iter().filter(|impact|impact.target.index()==fight.players.len()&&impact.vitality>0) {
            if let Some(&player)=fight.players.get(impact.attacker.index()) {*actual.entry(player).or_default()+=u32::try_from(impact.vitality).unwrap();}
        }
        assert!(!actual.is_empty(),"the retry includes actual harm to the lord");
        assert_eq!(world.bosses[0].contribution,actual.into_iter().collect::<Vec<_>>(),"guard harm never enters retained boss contribution");
        let lord=&outcome.carryover[fight.players.len()];assert_eq!((world.bosses[0].life,world.bosses[0].blood,world.bosses[0].stabilized_ticks),(lord.status,Some(lord.blood),lord.stabilized_ticks));
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        let retry=restored.boss_setup(&fight.players,LORD,EpisodeId(1),0);let engine=a2_battle::Battle::new(&restored.battle,&retry,Recorder::Off);
        assert_eq!(engine.state().actors[fight.players.len()].gauges[world.battle.core.blood.unwrap().index()].cur,lord.blood,"retained boss blood never resets on retry");
        world.validate_fights().unwrap();
        let mut corrupt=world.clone();corrupt.fights[0].setup.combatants.last_mut().unwrap().species=world.bridge().player_species;
        assert_eq!(corrupt.validate_fights().unwrap_err(),"kept fight initial roster violated");
        let mut corrupt=world.clone();corrupt.fights[0].setup.combatants[0].species=world.links.monster(MonsterId(1));
        assert_eq!(corrupt.validate_fights().unwrap_err(),"kept fight initial roster violated");
        let mut corrupt=world.clone();corrupt.fights[0].count=2;
        assert_eq!(corrupt.validate_fights().unwrap_err(),"kept fight initial roster violated");
        let mut corrupt=world.clone();corrupt.fights[0].id=FightId(corrupt.fight_count);
        assert_eq!(corrupt.validate_fights().unwrap_err(),"kept fight identity or ordering violated");
    }

    #[test]
    fn a_retained_boss_and_guard_cannot_restore_without_their_measured_blood() {
        let mut world=chamber(1);let guard_species=world.links.monster(MonsterId(1));
        let pack=std::sync::Arc::make_mut(&mut world.battle);let idle=a2_battle::DoctrineId(pack.doctrines.iter().position(|def|def.name=="idle").unwrap() as u16);
        pack.bridge.as_mut().unwrap().player_doctrine=idle;pack.bridge.as_mut().unwrap().bosses[0].phases[0].doctrine=idle;for phase in &mut pack.bridge.as_mut().unwrap().bosses[0].phases {phase.reinforcements.clear();}pack.species[guard_species.index()].doctrine=idle;
        let guard=world.monster_combatant(MonsterId(1),ActorId(2));world.bosses[0].guards.push(guard);world.battle_fp=world.battle.fingerprint();
        world.attempt_boss(PlayerId(0),EpisodeId(0));assert!(world.bosses[0].equipment_kept);assert_eq!(world.bosses[0].guards.len(),1);World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        let mut missing_boss=world.clone();missing_boss.bosses[0].blood=None;
        assert!(World::restore(&missing_boss.content,&missing_boss.battle,&missing_boss.snapshot()).is_err(),"a measured retained boss cannot regain blood by removing its receipt");
        let blood=world.battle.core.blood.unwrap();world.bosses[0].guards[0].start_gauges.retain(|(gauge,_)|*gauge!=blood);
        assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"a measured retained guard cannot regain blood by removing its receipt");
    }

    #[test]
    fn a_retained_guard_rejects_foreign_species_before_building_its_origin_registry() {
        let mut world=chamber(1);let mut guard=world.monster_combatant(MonsterId(1),ActorId(2));guard.species=world.bridge().player_species;world.bosses[0].guards.push(guard);world.bosses[0].equipment_kept=true;
        assert!(World::restore(&world.content,&world.battle,&world.snapshot()).is_err(),"a boss guard must retain its authored sentinel species");
    }

    #[test]
    fn boss_prize_fallback_uses_only_retained_boss_damage_and_stable_ties() {
        let mut world=chamber(3);let survivors=[PlayerId(0),PlayerId(1),PlayerId(2)];
        world.bosses[0].contribution=vec![(PlayerId(0),40),(PlayerId(1),50),(PlayerId(2),50)];
        assert_eq!(world.boss_prize_winner(LORD,&survivors),PlayerId(1));
        world.bosses[0].killer=Some(PlayerId(2));assert_eq!(world.boss_prize_winner(LORD,&survivors),PlayerId(2));
        assert_eq!(world.boss_prize_winner(LORD,&survivors[..2]),PlayerId(1));
        world.bosses[0].contribution.clear();world.bosses[0].killer=None;
        assert_eq!(world.boss_prize_winner(LORD,&survivors),PlayerId(0));
    }

    /// Exact release timing isolates world death attribution from the authored lord's
    /// changing techniques. Every lethal result still comes from a released native hit.
    fn death_receipt_chamber(mutual:bool)->World {
        use a2_battle::expr::{Moment,Op,Predicate,Quantity,Selector};
        use a2_battle::pack::{AbilityRef,DamageSpec,DoctrineDef,Effect,Power,Rule,TargetKind,Who};
        let mut world=chamber(if mutual {1}else{2});if !mutual {company(&mut world);}
        for player in &mut world.players {player.policy.retreat_below=Permille::ZERO;player.policy.potion_below=Permille::ZERO;player.nerve.stress=0;}
        let lord=world.boss_mapping(LORD).species;let sentinel=world.links.monster(MonsterId(1));
        let pack=std::sync::Arc::make_mut(&mut world.battle);
        let rate=&mut pack.stats[pack.core.rate.index()];rate.base=1000;rate.terms.clear();rate.scale_by.clear();rate.min=1000;rate.max=1000;
        let role=a2_battle::TagId(pack.tags.len() as u16);pack.tags.push("death-receipt-technique".into());
        let boss_tag=a2_battle::TagId(pack.tags.len() as u16);pack.tags.push("death-receipt-lord".into());pack.species[lord.index()].tags.push(boss_tag);
        let blood=pack.core.blood.expect("the fixture has measured blood");
        let mut add=|name:&str,startup:u32,target_requires:Predicate| {
            let id=a2_battle::AbilityId(pack.abilities.len() as u16);let mut ability=pack.abilities[pack.core.wait.index()].clone();
            ability.name=name.into();ability.tags=vec![role];ability.startup=startup;ability.recovery=100;ability.costs.clear();ability.requires=Predicate::True;ability.target_requires=target_requires;ability.target=TargetKind::Enemy;ability.shape=Selector::Enemy;ability.reach=Some(255);ability.hands=0;ability.proficiency=0;
            ability.effects=vec![Effect::Damage(DamageSpec {guard_damage:0,local_tags:Vec::new(),local_tissues:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new(),power:Power::Fixed(100_000),scale:1000,channel:None,accuracy:1000,penetration:100_000,unavoidable:true,on_hit:vec![Effect::Gauge {gauge:blood,amount:Quantity::Const(-100_000),share:false,who:Who::Target}]})];
            pack.abilities.push(ability);id
        };
        let boss_killing=add("death-receipt-lord-hit",5,if mutual {Predicate::True}else{Predicate::HasTag(boss_tag)});
        let guard_killing=(!mutual).then(||add("death-receipt-guard-hit",25,Predicate::Not(Box::new(Predicate::HasTag(boss_tag)))));
        let waiting=Rule {when:Predicate::Cmp(Quantity::TicksSince(Moment::BattleStart),Op::Lt,Quantity::Const(10)),ability:AbilityRef::Id(pack.core.wait),target:Selector::Own,aim:None};
        let doctrine=a2_battle::DoctrineId(pack.doctrines.len() as u16);pack.doctrines.push(DoctrineDef {name:"death-receipt-release".into(),rules:vec![waiting,Rule {when:Predicate::True,ability:AbilityRef::Tag(role),target:Selector::Enemy,aim:None},Rule {when:Predicate::True,ability:AbilityRef::Id(pack.core.wait),target:Selector::Own,aim:None}],..DoctrineDef::default()});
        let idle=a2_battle::DoctrineId(pack.doctrines.iter().position(|def|def.name=="idle").unwrap() as u16);
        let bridge=pack.bridge.as_mut().unwrap();bridge.player_doctrine=doctrine;
        bridge.bosses[0].phases[0].doctrine=if mutual {doctrine}else{idle};for phase in &mut bridge.bosses[0].phases {phase.reinforcements.clear();}
        if mutual {pack.species[lord.index()].abilities.push(boss_killing);}else{pack.species[sentinel.index()].doctrine=idle;}
        world.players[if mutual {0}else{1}].fighting.build.abilities.push(boss_killing);
        if let Some(ability)=guard_killing {world.players[0].fighting.build.abilities.push(ability);let guard=world.monster_combatant(MonsterId(1),ActorId(3));world.bosses[0].guards.push(guard);}
        world.battle_fp=world.battle.fingerprint();world
    }

    /// Both sides release a lethal blow on the same tick. The blow that resolves first kills; the
    /// fallen side's own due blow is dropped, so the trade has one victor and one death receipt.
    #[test]
    fn simultaneous_lethal_blows_leave_one_victor_and_the_fallen_lords_blow_lands_nothing() {
        let mut world=death_receipt_chamber(true);world.attempt_boss(PlayerId(0),EpisodeId(0));
        let fight=&world.fights[0];let outcome=fight.resolve(&world.battle,Recorder::Log);
        assert_eq!(outcome.deaths.len(),1,"the dropped blow kills nobody: {:?}",outcome.deaths);
        let lord=outcome.deaths.iter().find(|death|death.target==ActorId(1)).expect("the person's blow resolved first and killed the lord");
        assert_eq!(lord.by,Some(ActorId(0)));
        let fell=outcome.log.events.iter().position(|event|event.id==lord.cause).unwrap();
        assert!(!outcome.log.events[fell..].iter().any(|event|matches!(event.kind,a2_battle::record::EventKind::ActionResolved {actor:ActorId(1),..}|a2_battle::record::EventKind::AttackResolved {attacker:ActorId(1),..})),"the fallen lord landed nothing");
        assert_eq!(world.bosses[0].life,a2_battle::LifeState::Dead);assert_eq!(world.bosses[0].killer,Some(PlayerId(0)));
        assert!(world.players[0].is_alive());assert_eq!(world.players[0].fighting.life,Some(a2_battle::LifeState::Active));
        assert!(cleared(&world));assert_eq!(events(&world,"last-attack").len(),1);
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.bosses[0].life,a2_battle::LifeState::Dead);assert!(restored.boss_setup(&[],LORD,EpisodeId(1),0).script.is_empty());
    }

    #[test]
    fn a_later_guard_killing_never_takes_the_prize_from_the_actual_boss_killer() {
        let mut world=death_receipt_chamber(false);world.attempt_boss(PlayerId(0),EpisodeId(0));
        let outcome=world.fights[0].resolve(&world.battle,Recorder::Log);
        let lord=outcome.deaths.iter().find(|death|death.target==ActorId(2)).expect("the lord has an actual killing receipt");
        let guard=outcome.deaths.iter().find(|death|death.target==ActorId(3)).expect("the retained sentinel is killed later");
        assert_eq!((lord.by,guard.by),(Some(ActorId(1)),Some(ActorId(0))));assert!(outcome.log.events.iter().find(|event|event.id==lord.cause).unwrap().tick<outcome.log.events.iter().find(|event|event.id==guard.cause).unwrap().tick);
        assert_eq!(world.bosses[0].killer,Some(PlayerId(1)));assert!(!world.bosses[0].contribution.iter().any(|(id,_)|*id==PlayerId(0)),"guard damage never becomes boss contribution");
        let prize=world.items.iter().find(|item|item.kind==COAT).expect("the cleared lord yields its real unique prize");assert_eq!(prize.owner,ItemOwner::Player(PlayerId(1)));
        assert_eq!(events(&world,"last-attack")[0].actors,vec![PlayerId(1)]);assert!(cleared(&world));
        assert_eq!(world.bosses[0].phase,0,"a lethal first-phase blow does not enter a later form");
        assert!(outcome.phases.iter().filter(|phase|phase.actor==ActorId(2)).all(|phase|phase.doctrine==world.boss_mapping(LORD).phases[0].doctrine));
        for player in &world.players {assert_eq!(player.beliefs.iter().filter(|belief|belief.key.kind==FactKindId(0)).map(|belief|belief.key.b).collect::<Vec<_>>(),vec![1],"survivors learn only the first form they actually observed");}
        World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    }

    #[test]
    fn surviving_retreat_after_the_boss_dies_requires_holding_the_field_for_a_prize() {
        use a2_battle::expr::{Moment,Op,Predicate,Quantity,Selector};use a2_battle::pack::{AbilityRef,Rule};
        let mut world=death_receipt_chamber(false);world.players[0].fighting.build.abilities.clear();
        let pack=std::sync::Arc::make_mut(&mut world.battle);let doctrine=pack.bridge.as_ref().unwrap().player_doctrine;let flee=pack.core.flee.expect("the fixture has the shared escape action");
        pack.doctrines[doctrine.index()].rules.insert(0,Rule {when:Predicate::Cmp(Quantity::TicksSince(Moment::BattleStart),Op::Ge,Quantity::Const(30)),ability:AbilityRef::Id(flee),target:Selector::Own,aim:None});world.battle_fp=world.battle.fingerprint();
        world.attempt_boss(PlayerId(0),EpisodeId(0));let outcome=world.fights[0].resolve(&world.battle,Recorder::Log);
        let lord=outcome.deaths.iter().find(|death|death.target==ActorId(2)).expect("the boss was killed before anyone retreated");let killed=outcome.log.events.iter().find(|event|event.id==lord.cause).unwrap().tick;
        assert_eq!(lord.by,Some(ActorId(1)));assert!(world.players.iter().all(|player|player.is_alive()));assert!(outcome.carryover[..2].iter().all(|carry|carry.status==a2_battle::LifeState::Fled));
        for person in [ActorId(0),ActorId(1)] {assert!(outcome.log.events.iter().any(|event|event.tick>killed&&matches!(event.kind,a2_battle::EventKind::Fled {actor} if actor==person)));}
        assert_eq!(world.bosses[0].life,a2_battle::LifeState::Dead);assert_eq!(world.bosses[0].killer,Some(PlayerId(1)));assert_eq!(world.bosses[0].guards.len(),1);
        assert!(events(&world,"last-attack").is_empty());assert!(!world.items.iter().any(|item|item.kind==COAT));assert!(!cleared(&world),"living raiders who leave the guarded room have not held the field");World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
    }

    #[test]
    fn a_disabled_attached_tail_yields_no_detached_material() {
        let mut world=chamber(4);briefed(&mut world);company(&mut world);
        let body=world.battle.species[world.boss_mapping(LORD).species.index()].body;
        let tail=world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="tail").unwrap() as u8;
        std::sync::Arc::make_mut(&mut world.battle).bodies[body.index()].parts[usize::from(tail)].integrity=10000;
        world.bosses[0].injuries.push(a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,part:a2_battle::PartId(tail),wound:None,severity:2,permanent:false,treated:true,prosthetic:None,condition:a2_battle::Condition::Crippled,damage:1,detached:false,care:0});world.bosses[0].next_injury=1;
        let world=attempt_where(&world,cleared);
        assert!(world.bosses[0].extracted.is_empty());
        assert!(world.players.iter().all(|player|!player.inventory.contains_key(&ItemKindId(4))));
    }

    #[test]
    fn explicit_boss_reset_restores_anatomy_without_recycling_injury_identity() {
        let mut world=chamber(1);world.queue.clear();world.decision_queue.clear();
        let body=world.battle.species[world.boss_mapping(LORD).species.index()].body;
        let tail=a2_battle::PartId(world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="tail").unwrap() as u8);
        world.bosses[0].injuries.push(a2_battle::Injury {id:a2_battle::InjuryInstanceId(8),origin:None,origin_event:None,bled:0,part:tail,wound:None,severity:3,permanent:true,treated:true,prosthetic:None,condition:a2_battle::Condition::Gone,damage:40,detached:true,care:0});world.bosses[0].next_injury=9;world.bosses[0].extracted.push(tail);world.bosses[0].engaged_by=None;
        let before=world.boss_setup(&[PlayerId(0)],LORD,EpisodeId(0),0);assert_eq!(before.combatants[1].injuries[0].part,tail);
        world.schedule(SimTime(1),EventKind::BossReset {boss:LORD});world.run_until(SimTime(1));
        let after=world.boss_setup(&[PlayerId(0)],LORD,EpisodeId(1),0);assert!(after.combatants[1].injuries.is_empty());assert_eq!(after.combatants[1].next_injury,9);assert!(world.bosses[0].extracted.is_empty());
    }

    #[test]
    fn audit_retry_preserves_the_boss_form_body_and_empty_loadout() {
        let mut world=chamber(3);let mapping=world.boss_mapping(LORD).clone();let body=world.battle.species[mapping.species.index()].body;let tail=a2_battle::PartId(world.battle.bodies[body.index()].parts.iter().position(|part|part.name=="tail").unwrap() as u8);
        world.bosses[0].phase=2;world.bosses[0].hp=300;world.bosses[0].equipment_kept=true;world.bosses[0].gear.clear();world.bosses[0].injuries.push(a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,part:tail,wound:None,severity:3,permanent:true,treated:true,prosthetic:None,condition:a2_battle::Condition::Gone,damage:40,detached:true,care:0});world.bosses[0].next_injury=1;
        let setup=world.boss_setup(&[PlayerId(0),PlayerId(1),PlayerId(2)],LORD,EpisodeId(0),0);setup.validate(&world.battle).unwrap();let boss=&setup.combatants[3];assert_eq!(boss.doctrine,mapping.phases[2].doctrine);assert!(boss.equipment.is_empty());assert_eq!(boss.injuries,world.bosses[0].injuries);
        let mut battle=a2_battle::Battle::new(&world.battle,&setup,Recorder::Log);let outcome=battle.run(&mut a2_battle::Doctrine::new(&world.battle));assert!(outcome.phases.iter().filter(|phase|phase.actor==boss.id).all(|phase|phase.doctrine==mapping.phases[2].doctrine));
    }
    #[test]
    fn audit_dead_boss_does_not_spawn_or_teach_unseen_later_forms_on_retry() {
        let mut world=chamber(3);world.bosses[0].hp=0;world.bosses[0].life=a2_battle::LifeState::Dead;world.bosses[0].equipment_kept=true;let guard=world.monster_combatant(MonsterId(1),ActorId(4));world.bosses[0].guards.push(guard);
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
        let injury=a2_battle::Injury {id:a2_battle::InjuryInstanceId(0),origin:None,origin_event:None,bled:0,part:tail,wound:None,severity:3,permanent:true,treated:true,prosthetic:None,condition:a2_battle::Condition::Gone,damage:40,detached:true,care:0};world.bosses[0].injuries=vec![injury.clone(),a2_battle::Injury {id:a2_battle::InjuryInstanceId(1),wound:Some(fracture),..injury}];world.bosses[0].next_injury=2;let world=attempt_where(&world,cleared);assert_eq!(world.bosses[0].extracted.iter().filter(|part|**part==tail).count(),1);assert_eq!(world.players.iter().map(|player|u32::from(player.inventory.get(&ItemKindId(4)).copied().unwrap_or(0))).sum::<u32>(),1);
    }

}
