//! Player fights carry the same bodies, habits and choices as every other battle.
use super::*;
use a2_protocol::{DuelTerms,FightMode};

/// Frozen admission bodies and damage origins prevent intermediate publication from applying harm twice.
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct PlayerBattle {pub pair:[PlayerId;2],pub episode:EpisodeId,pub location:LocationId,pub setup:Setup,pub starting_hp:[u32;2],pub origins:Vec<WoundOrigin>}
impl PlayerBattle {pub(crate) fn backing(&self)->u64 {self.setup.heap_bytes()+u64::try_from(self.origins.capacity()*std::mem::size_of::<WoundOrigin>()).expect("player origin allocation fits")}}

pub(crate) struct PlayerFight {pub death_origins:[Option<WoundOrigin>;2],pub killers:[Option<PlayerId>;2],pub id:FightId,pub pair:[PlayerId;2],pub winner:Option<PlayerId>,pub dead:[bool;2],pub harmed:[bool;2]}

impl World {
    pub(crate) fn player_battle(&mut self,first:PlayerId,second:PlayerId,terms:Option<DuelTerms>)->PlayerBattle {
        let mut pair=[first,second];pair.sort();
        let location=self.players[first.index()].body.location;
        let episode=EpisodeId(self.next_episode);self.next_episode=self.next_episode.checked_add(1).expect("episodes fit");
        let combatants=pair.iter().enumerate().map(|(slot,&id)| {
            let mut actor=self.combatant(id,ActorId(u16::try_from(slot).expect("two people fit")),false,&[]);
            actor.side=SideId(u8::try_from(slot).expect("two sides fit"));
            actor.retreat_below=match terms {
                Some(DuelTerms::FirstBlood)=>i32::try_from(mul_div(i64::from(self.players[id.index()].body.hp),1000,i64::from(self.players[id.index()].body.hp_max))).expect("vitality share fits"),
                Some(DuelTerms::Half)=>500,
                Some(DuelTerms::Death)=>0,
                None=>actor.retreat_below,
            };
            actor
        }).collect();
        let objective=match terms {Some(DuelTerms::FirstBlood)=>Objective::FirstBlood,Some(DuelTerms::Half)=>Objective::Half,_=>Objective::Kill};
        let mut setup=Setup {seed:a2_base::rng::stream_key(self.seed,crate::rng::RngTag::BattleSeed as u64,u64::from(episode.0),0),limits:LIMITS,arena:Arena {zones:Vec::new(),bands:1},
            sides:vec![SideSetup {id:PARTY,objective,orders:Vec::new()},SideSetup {id:MONSTERS,objective,orders:Vec::new()}],combatants,script:Vec::new(),opening:None};
        if terms.is_some() {self.prepare_guild_support(&mut setup,&pair);}
        if terms.is_none() {
            self.prepare_opening(&mut setup,&pair,false,location);
            let attacking_side=usize::from(first!=pair[0]);
            let opening=setup.opening.as_mut().expect("an attack has an opening");
            opening.approaches[attacking_side]=a2_battle::tempo::Approach::Hunting;
            opening.approaches[1-attacking_side]=a2_battle::tempo::Approach::Occupied;
        }
        let origins=self.prepare_damage_origins(&mut setup,&pair,None,episode,0);
        let starting_hp=pair.map(|id|self.players[id.index()].body.hp);
        PlayerBattle {pair,episode,location,setup,starting_hp,origins}
    }

    pub(crate) fn resolve_player_battle(&mut self,battle:&PlayerBattle,mark:Option<(PlayerId,bool)>,witnesses:&[PlayerId])->Option<PlayerFight> {
        let pair=battle.pair;let origins=&battle.origins;let setup=&battle.setup;
        let choosers:Vec<_>=pair.iter().enumerate().filter(|(_,id)|self.players[id.index()].policy.fights==FightMode::ByHand).map(|(slot,_)|ActorId(u16::try_from(slot).expect("two fit"))).collect();
        let choices:Vec<_>=self.battle_inputs.iter().filter(|input|input.episode==battle.episode&&input.index==0).map(|input|(ActorId(input.actor),input.intent.clone())).collect();
        let pack=self.battle.clone();
        let mut deciders=Chosen::new(&pack,&choosers,choices.iter().cloned());
        let mut engine=a2_battle::Battle::new(&pack,setup,a2_battle::Recorder::Off);
        let outcome=loop {match engine.advance() {
            a2_battle::Step::Done(outcome)=>break *outcome,
            a2_battle::Step::Need(request)=> {
                if let Some((attacker,false))=mark {
                    let victim=engine.state().actors.iter().find(|actor|pair[usize::from(actor.id.0)]!=attacker).expect("an attack has a victim");
                    if engine.state().deaths.iter().any(|death|death.target==victim.id&&death.origin.is_some_and(|origin|origins[origin.index()].source==WorldDamageSource::Player(attacker)&&origins[origin.index()].episode==battle.episode&&origins[origin.index()].index==0)) {self.mark_criminal(attacker,a2_protocol::Mark::Red);}
                    else if engine.state().impacts.iter().any(|impact|impact.target==victim.id&&impact.vitality>0&&pair[impact.attacker.index()]==attacker) {self.mark_criminal(attacker,a2_protocol::Mark::Orange);}
                }
                let intent=a2_battle::Deciders::decider(&mut deciders,request.actor).choose(&request.view);
                if let Some((actor,view))=deciders.waiting {
                    self.pending_battle=Some(crate::state::PendingBattle {player:pair[usize::from(actor.0)],episode:battle.episode,index:0,actor:actor.0,view:Box::new(view),party:pair.to_vec()});return None;
                }
                engine.submit(request.actor,intent).expect("habit and recorded choices are legal in the offered view");
            },
        }};
        Some(self.settle_player_battle(battle,outcome,choices,witnesses,None))
    }

    /// Both live and laboratory fights settle one retained engine outcome through the same carryover rules.
    pub(crate) fn settle_player_battle(&mut self,battle:&PlayerBattle,outcome:a2_battle::Outcome,choices:Vec<(ActorId,a2_battle::ActionIntent)>,witnesses:&[PlayerId],nerve:Option<&mut crate::bridge::NervePublication>)->PlayerFight {
        self.begin_player_violence_settlement();
        let pair=battle.pair;let origins=&battle.origins;let setup=&battle.setup;let location=battle.location;
        let event_start=self.chronicle.len();
        let fought=self.battle_nerve_outcome(&pair,setup,&outcome,location,None,nerve);
        self.complete_guild_support(setup,&pair,&outcome);
        let winner=outcome.results.iter().find(|(_,result)|*result==a2_battle::SideResult::Won).map(|(side,_)|pair[usize::from(side.0)]);
        let dead=std::array::from_fn(|slot|!outcome.carryover[slot].alive);
        let harmed=std::array::from_fn(|slot|outcome.impacts.iter().any(|impact|impact.target.index()==slot&&impact.attacker.index()==1-slot&&impact.vitality>0));
        let death_origins=std::array::from_fn(|slot|outcome.deaths.iter().find(|death|death.target.index()==slot).and_then(|death|death.origin).map(|origin|origins[origin.index()]));
        let killers=std::array::from_fn(|slot|outcome.deaths.iter().find(|death|death.target.index()==slot).and_then(|death|death.origin).and_then(|origin|match origins[origin.index()].source {WorldDamageSource::Player(player)=>Some(player),_=>None}));
        let bindings=self.fight_dressings(&pair,&outcome);let foul=self.foul_at(location,0);
        for (slot,&id) in pair.iter().enumerate() {
            let carry=&outcome.carryover[slot];let entered=&setup.combatants[slot];
            let after=self.aftermath_at_hp(id,carry,entered,origins,battle.starting_hp[slot]);
            self.settle_belt(id,location,carry,crate::life::apothecary::Ending {fled:carry.status==LifeState::Fled,won:winner==Some(id),foes:1});
            if let Some(contribution)=outcome.contribution.iter().find(|contribution|contribution.actor==entered.id) {self.count_aid(id,contribution);}
            self.wear_equipment(id,location,carry,entered);
            self.retain_carried_injuries(id,carry,&origins);
            for part in after.unmade {
                let Some(at)=self.players[id.index()].fighting.injuries.iter().position(|injury|injury.part==part&&injury.prosthetic.is_some()) else {continue;};
                let item=self.players[id.index()].fighting.injuries[at].prosthetic.take().expect("prosthetic present");self.destroy_item(item,crate::ledger::Loss::Lost);
                if carry.alive {self.record(crate::receipt::Receipt::ProstheticLost {wearer:id,prosthetic:item,part:i32::from(part)},location);}
            }
            self.practise_families(id,&carry.proficiency);
            self.players[id.index()].body.hp=after.hp;
            self.players[id.index()].episode_damage=self.players[id.index()].episode_damage.checked_add(after.harm).expect("episode damage fits");
            let before=self.players[id.index()].nerve.stress;
            if entered.nerve.is_none()&&let Some(stress)=self.battle.core.stress&&let Some((_,value))=carry.gauges.iter().find(|(gauge,_)|*gauge==stress) {
                let brought=entered.start_gauges.iter().find(|(gauge,_)|*gauge==stress).map_or(0,|(_,value)|i64::from(*value));
                let out=i64::from(*value).max(0);
                let scaled=if out>brought {brought+mul_div(out-brought,self.rate(id,Stat::StressGain),1000)} else {out};
                let limit=if self.content.nerve.levels.len()==5 {100} else {i64::from(self.battle.gauges[stress.index()].max_base)};
                self.players[id.index()].nerve.stress=u16::try_from(scaled.min(limit.max(out))).expect("stress fits");
            }
            self.count_fared(entered,false,crate::fighting::Fared {died:!carry.alive,fled:carry.status==LifeState::Fled,won:winner==Some(id)});
            if !carry.alive {continue;}
            if entered.nerve.is_none() {let cause=self.cause_named("fight");self.nerve_changed(id,before,cause);}
            let fresh=after.fresh.clone();
            for mut wound in after.fresh {
                if self.players[id.index()].fighting.injuries.iter().any(|known|known.id==wound.id) {continue;}
                self.open_wound(&mut wound,foul,bindings[slot].0);
                if wound.dressing>0 {self.count_dressed(bindings[slot].1,id,wound.dressing,1,true);}
                wound.dealt_in=Some(fought);
                self.players[id.index()].fighting.injuries.push(wound);
                if wound.lasting(&self.battle) {self.record_with_causes(crate::receipt::Receipt::LastingInjury {injured:id,injury:wound.chronicle_value()},location,Some(Vec::new()),vec![crate::receipt::event_reason(fought)],None);}
            }
            self.after_fight_bleeding(id,&fresh,carry);
            // Active impairment and injury history are not evicted for presentation.
        }
        for (slot,&id) in pair.iter().enumerate() {if dead[slot] {
            if self.players[id.index()].is_alive() {self.die(id,location,&[],&[],&[crate::receipt::event_reason(fought)],World::battle_death_cause(ActorId(slot as u16),&outcome,&origins));self.hand_party_to_survivor(id);}
            if let Some(origin)=death_origins[slot].filter(|origin|origin.episode!=battle.episode||origin.index!=0) {
                let crate::state::Life::Dead {event,..}=self.players[id.index()].life else {unreachable!("death receipt just recorded");};
                self.delayed_player_killing(id,origin,event,witnesses);
            }
        }}
        let id=FightId(self.fight_count);self.fight_count=self.fight_count.checked_add(1).expect("fight count fits");
        let result=match winner {Some(winner) if winner==pair[0]=>FightResult::Won,Some(_)=>FightResult::Fled,None=>FightResult::Stalemate};
        let events=self.chronicle[event_start..].iter().filter(|event|event.location==location&&event.actors.iter().any(|id|pair.contains(id))).map(|event|event.id).collect();
        self.retain_fight(FightRecord {boundaries:Vec::new(),id,started:self.time,time:self.time,episode:battle.episode,encounter_index:0,location,raid:None,expedition:None,monster:MonsterId(0),count:0,boss:None,players:pair.to_vec(),setup:setup.clone(),result,events,significance:self.bridge().retain.social.max(1),digest:outcome.state_digest,choices,rewards:Vec::new()});
        self.battle_inputs.retain(|input|input.episode!=battle.episode);
        PlayerFight {death_origins,killers,id,pair,winner,dead,harmed}
    }
}
