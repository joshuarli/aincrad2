//! Carried stress is changed and tested here; world table identities remain opaque.
use crate::{engine::Battle, ids::*, num::{pm,stream,RngTag}, pack::{EquipKind,Leave}, record::EventKind, setup::*, tempo::Deed};

impl Battle<'_> {
    pub(crate) fn nerve_at_five(&self,actor:usize)->bool {
        let Some(stress)=self.pack.core.stress else {return false};
        self.st.actors[actor].nerve.as_ref().is_some_and(|nerve|nerve.levels.iter().any(|level|level.level==5&&self.st.actors[actor].gauges[stress.index()].cur>=level.threshold))
    }
    pub(crate) fn nerve_crossing(&mut self,actor:usize,from:i32,to:i32,cause:EventId) {
        let Some(nerve)=self.st.actors[actor].nerve.as_mut() else {return};
        for level in &nerve.levels {if to<level.rearm_below {nerve.armed|=1<<(level.level-1);}}
        let crossed:Vec<_>=nerve.levels.iter().filter(|level|from<level.threshold&&to>=level.threshold&&nerve.armed&(1<<(level.level-1))!=0).cloned().collect();
        for level in crossed {
            self.st.actors[actor].nerve.as_mut().expect("nerve setup").armed&=!(1<<(level.level-1));
            let id=self.st.actors[actor].id;let counter=self.st.actors[actor].nerve_counter;
            self.st.actors[actor].nerve_counter+=1;
            let mut draws=stream(self.st.seed,RngTag::NerveTest,u64::from(id.0),u64::from(counter));
            let held=draws.range(0,1000)<u32::from(level.hold_permille);
            let fresh=level.entries.iter().any(|entry|entry.held==held&&!self.st.nerve_tests.iter().any(|test|test.actor==id&&test.mark==entry.mark));
            let eligible=|entry:&&NerveEntry|entry.held==held&&(!fresh||!self.st.nerve_tests.iter().any(|test|test.actor==id&&test.mark==entry.mark));
            let total=level.entries.iter().filter(eligible).map(|entry|entry.weight).try_fold(0u32,u32::checked_add).expect("nerve weights fit");
            assert!(total>0,"an armed nerve level must have eligible entries for its result");
            let mut roll=draws.range(0,total);
            let entry=*level.entries.iter().filter(eligible).find(|entry|{if roll<entry.weight {true} else {roll-=entry.weight;false}}).expect("weighted entry");
            let event=self.emit(EventKind::NerveTest {actor:id,level:level.level,entry:entry.entry,mark:entry.mark,held},Some(cause));
            self.st.nerve_tests.push(NerveTest {actor:id,level:level.level,entry:entry.entry,mark:entry.mark,held,cause:event,tick:self.st.now});
            self.st.actors[actor].nerve_reprieve_until=u64::from(self.st.now)+self.st.actors[actor].nerve.as_ref().expect("nerve setup").reprieve_ticks;
            match entry.effect {
                NerveEffect::Hold=>{
                    if let Some(other)=self.st.actors.iter().find(|other|other.id!=id&&other.side==self.st.actors[actor].side&&other.life==LifeState::Active).map(|other|other.id) {self.emit(EventKind::Deed {actor:id,target:other,kind:Deed::Held},Some(event));}
                }
                NerveEffect::Freeze {ticks}=>{
                    self.st.actors[actor].frozen_until=self.st.now+ticks;
                    self.interrupt(actor,None,true,event);
                    for clock in 0..self.st.actors[actor].clocks.len() {self.reset_clock(actor,clock as u8,self.st.now+ticks);}
                }
                NerveEffect::Run=>{
                    self.st.actors[actor].nerve_running=true;
                    let ctx=crate::engine::Ctx {source_part:None,offense:None,owner:None,actor,ability:None,via:None,aim:None,part:None,contact:None,cause:event,depth:0,counter:self.bump(actor),quality:1000};
                    self.apply_effect(&crate::pack::Effect::Leave(Leave::Flee),ctx,actor);
                }
                NerveEffect::Berserk {status,ticks}=>{self.st.actors[actor].nerve_berserk_until=self.st.now+ticks;self.apply_status(actor,crate::statuses::Applying {ticks,carried:true,..crate::statuses::Applying::new(status,Some(actor))},event);}
                NerveEffect::Drop=>{
                    let gear:Vec<_>=self.st.actors[actor].gear.iter().enumerate().filter(|(_,gear)|gear.usable&&!gear.lost&&!self.pack.equipment[gear.def.index()].natural&&matches!(self.pack.equipment[gear.def.index()].kind,EquipKind::Weapon(_))).map(|(index,gear)|(index,*gear)).collect();
                    for (index,gear) in gear {self.st.actors[actor].gear[index].lost=true;self.st.actors[actor].gear[index].dropped_at=Some(self.st.actors[actor].band);self.emit(EventKind::ItemDropped {actor:id,equipment:gear.def,slot:gear.slot},Some(event));}
                    self.st.actors[actor].mods_dirty=true;self.refresh(actor);
                }
            }
        }
        let broken=self.nerve_at_five(actor);
        if broken&&let Some(status)=self.pack.core.broken {self.apply_status(actor,crate::statuses::Applying {held:true,..crate::statuses::Applying::new(status,None)},cause);}
        if let Some(morale)=self.pack.core.morale {self.gauge_thresholds(actor,morale,cause);self.nerve_rung(actor,cause);}
    }
    pub(crate) fn dreadful_opening(&mut self) {
        let (Some(tag),Some(stress))=(self.pack.core.dreadful,self.pack.core.stress) else {return};
        for actor in 0..self.st.actors.len() {
            let seen=self.st.actors.iter().filter(|other|other.side!=self.st.actors[actor].side&&self.pack.species[other.species.index()].tags.contains(&tag)).map(|other|other.species).collect::<Vec<_>>();
            for species in seen {
                let warned=self.st.actors[actor].facts.iter().any(|fact|fact.confidence>=self.pack.rules.known_confidence&&match fact.subject {Subject::Species(known)=>known==species,Subject::Ability(ability)=>self.pack.species[species.index()].abilities.contains(&ability),_=>false});
                let share=if warned {1000} else {self.pack.rules.nerve_dreadful_unknown_share};
                self.change_gauge(actor,stress,pm(self.pack.rules.nerve_dreadful_strain,share),self.st.root,true);
            }
        }
    }
    pub(crate) fn nerve_aftermath(&mut self) {
        let Some(stress)=self.pack.core.stress else {return};
        for actor in 0..self.st.actors.len() {
            let side=usize::from(self.st.actors[actor].side);
            if self.st.sides[side].result!=Some(SideResult::Won) {continue;}
            let gained:i32=self.st.stress.iter().filter(|change|change.actor==self.st.actors[actor].id&&change.delta>0).map(|change|change.delta).sum();
            let share=self.pack.rules.nerve_win_ease_share+if self.st.tempo.behind.get(side).copied().unwrap_or(false) {self.pack.rules.nerve_comeback_ease_share} else {0};
            self.change_gauge(actor,stress,-pm(gained,share),self.st.root,true);
        }
    }
}
