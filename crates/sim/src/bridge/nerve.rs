//! Personal ties and armed crossing tables entering combat, and their saved results.
use super::*;
use a2_content::{NerveFightEffect,DrawKind};
use crate::receipt::Receipt;

/// Engine ledger cursors and causal sources survive every retained publication boundary.
#[derive(Clone,PartialEq,Eq,Debug,Default,serde::Serialize,serde::Deserialize)]
pub(crate) struct NervePublication {pub stress:u32,pub tests:u32,pub last:Vec<Option<EventId>>,pub causes:Vec<Option<StressCauseId>>,pub sources:Vec<NerveSource>,pub finalized:bool,pub anchor:Option<EventId>}
#[derive(Clone,PartialEq,Eq,Debug,serde::Serialize,serde::Deserialize)]
pub(crate) struct NerveSource {pub engine_event:a2_battle::EventId,pub cause:Option<StressCauseId>,pub source:Option<EventId>,pub at:a2_base::SimInstant}

impl World {
    pub(crate) fn battle_nerve_setup(&self,id:PlayerId)->Option<a2_battle::setup::NerveSetup> {
        use a2_battle::setup::{NerveSetup,NerveLevel,NerveEntry,NerveEffect};
        if self.content.nerve.levels.len()!=5 {return None;}
        let course=&self.players[id.index()].nerve.course;
        let odds=a2_base::Permille::new(self.nerve_hold_odds(id));
        let hold_permille=self.chance_roll_odds(DrawKind::NerveHold,id,odds).get();
        let levels=(0..5).map(|at| {
            let mut entries=Vec::new();
            for held in [false,true] {
                let eligible:Vec<_>=self.content.nerve_entries.iter().filter(|row|usize::from(row.level)==at+1&&row.held==held&&(held||row.fight.is_some())&&self.nerve_eligible(id,row)).collect();
                for row in eligible {
                    let effect=match row.fight {
                        None=>{assert!(held,"a combat break has a fight effect");NerveEffect::Hold},
                        Some(NerveFightEffect::Freeze)=>NerveEffect::Freeze {ticks:self.battle.rules.nerve_freeze_ticks},
                        Some(NerveFightEffect::Run)=>NerveEffect::Run,
                        Some(NerveFightEffect::Drop)=>NerveEffect::Drop,
                        Some(NerveFightEffect::Berserk)=>NerveEffect::Berserk {status:a2_battle::StatusId(u16::try_from(self.battle.statuses.iter().position(|status|status.name=="berserk").expect("fight berserk has a status")).expect("status fits")),ticks:self.battle.rules.nerve_berserk_ticks},
                    };
                    entries.push(NerveEntry {entry:row.id.0,mark:row.mark.0,weight:self.nerve_entry_weight(id,row),held,effect});
                }
            }
            NerveLevel {level:u8::try_from(at+1).expect("five levels"),threshold:i32::from(self.nerve_threshold(id,at)),rearm_below:i32::from(self.nerve_threshold(id,at.saturating_sub(1))),hold_permille,entries}
        }).collect();
        let (reprieve_ticks,reprieve_remaining)=if self.live_encounters {self.live_nerve_ticks(id,self.time.into())} else {(u64::from(self.content.nerve.reprieve_minutes)*u64::from(self.battle.rules.nerve_ticks_per_minute),u64::from(course.reprieve_until.0.saturating_sub(self.time.0))*u64::from(self.battle.rules.nerve_ticks_per_minute))};
        Some(NerveSetup {armed:course.armed,strain_share:i32::try_from(self.rate(id,a2_content::stats::Stat::StressGain)).expect("strain share fits"),levels,reprieve_ticks,reprieve_remaining})
    }
    fn live_nerve_ticks(&self,id:PlayerId,anchor:a2_base::SimInstant)->(u64,u64) {
        let millis=u64::from(self.battle_tick_millis);
        let duration=u64::from(self.content.nerve.reprieve_minutes)*60_000;
        let deadline=u64::from(self.players[id.index()].nerve.course.reprieve_until.0)*60_000;
        let entered=u64::from(anchor.minute.0)*60_000+u64::from(anchor.subminute_millis);
        (a2_base::fixed::ceil_div_u64(duration,millis),a2_base::fixed::ceil_div_u64(deadline.saturating_sub(entered),millis))
    }
    /// Admission fixes the real tick duration and the fraction already elapsed before entry.
    /// The stored setup then replays without consulting the world clock again.
    pub(crate) fn retime_live_nerve(&self,party:&[PlayerId],setup:&mut Setup,anchor:a2_base::SimInstant) {
        for (slot,&id) in party.iter().enumerate() {if let Some(nerve)=&mut setup.combatants[slot].nerve {
            let (duration,remaining)=self.live_nerve_ticks(id,anchor);nerve.reprieve_ticks=duration;nerve.reprieve_remaining=remaining;
        }}
    }
    /// A native boundary can cross nerve between combat ticks. Its actual delivery
    /// time fixes the window; later grid occurrences cannot move that deadline.
    pub(crate) fn live_nerve_deadline(&self,id:PlayerId,actor:ActorId,setup:&Setup,tests:&[a2_battle::setup::NerveTest],publication:&NervePublication,anchor:a2_base::SimInstant)->u64 {
        let Some(test)=tests.iter().rev().find(|test|test.actor==actor) else {return u64::from(self.players[id.index()].nerve.course.reprieve_until.0)*60_000;};
        let started=publication.sources.iter().find(|source|source.engine_event==test.cause).map_or_else(||u64::from(anchor.minute.0)*60_000+u64::from(anchor.subminute_millis)+u64::from(test.tick)*u64::from(self.battle_tick_millis),|source|u64::from(source.at.minute.0)*60_000+u64::from(source.at.subminute_millis));
        let ticks=setup.combatants[actor.index()].nerve.as_ref().expect("tested combat nerve supplied").reprieve_ticks;
        started.checked_add(ticks.checked_mul(u64::from(self.battle_tick_millis)).expect("nerve reprieve deadline exceeds the world minute domain")).expect("nerve reprieve deadline exceeds the world minute domain")
    }
    pub(crate) fn prepare_bonds(&self,setup:&mut Setup,party:&[PlayerId]) {
        for (slot,&id) in party.iter().enumerate() {
            let side=setup.combatants[slot].side;
            // Front, support and rear are the field's existing three formation roles.
            let reach=setup.combatants[slot].equipment.iter().filter_map(|gear|match &self.battle.equipment[gear.equipment.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.reach),_=>None}).max().unwrap_or(0);
            let longest=setup.combatants.iter().take(party.len()).flat_map(|actor|&actor.equipment).filter_map(|gear|match &self.battle.equipment[gear.equipment.index()].kind {EquipKind::Weapon(weapon)=>Some(weapon.reach),_=>None}).max().unwrap_or(0);
            setup.combatants[slot].placement.slot=if setup.combatants[slot].leader||party.len()==1 {0} else if longest>0&&reach==longest {2} else {1};
            setup.combatants[slot].bonds=party.iter().enumerate().filter_map(|(other_slot,&other)| {
                if id==other||setup.combatants[other_slot].side!=side {return None;}
                let tie=self.players[id.index()].relations.iter().find(|tie|tie.to==other)?;
                Some(a2_battle::setup::Bond {other:setup.combatants[other_slot].id,strength:i32::try_from(mul_div(i64::from(tie.affinity.get()).max(i64::from(tie.respect.get())).max(0),i64::from(tie.familiarity.get()),1000)).expect("bond strength fits"),fights:tie.fights})
            }).collect();
        }
    }
    /// A prepared mood belongs to one committed fight. Projections and declined
    /// encounters never consume it; replay and pending choices retain the setup.
    pub(crate) fn consume_fight_inspiration(&mut self,party:&[PlayerId],setup:&Setup) {
        let Some(status)=self.battle.core.inspired_resolve else {return;};
        if !setup.combatants.iter().take(party.len()).any(|actor|actor.start_statuses.iter().any(|(held,_)|*held==status)) {return;}
        let condition=ConditionId(u16::try_from(self.links.conditions.iter().position(|mirror|*mirror==Some(status)).expect("resolve has its mirrored world condition")).expect("condition fits"));
        for (slot,&id) in party.iter().enumerate() {
            if setup.combatants[slot].start_statuses.iter().any(|(held,_)|*held==status) {self.lift_condition(id,condition);}
        }
    }
    /// Publish only new engine-tested changes; the world never draws another combat crossing.
    pub(crate) fn publish_battle_nerve(&mut self,party:&[PlayerId],setup:&Setup,location:LocationId,stress:&[a2_battle::setup::StressChange],tests:&[a2_battle::setup::NerveTest],publication:&mut NervePublication) {
        assert!(!publication.finalized,"finalized combat nerve cannot publish another change");
        assert!(publication.stress as usize<=stress.len()&&publication.tests as usize<=tests.len(),"combat nerve publication cursor exceeds its ledger");
        if publication.last.is_empty() {publication.last=vec![publication.anchor;party.len()];}
        assert_eq!(publication.last.len(),party.len(),"nerve publication follows participant bindings");
        let fight_cause=self.cause_named("fight");
        if publication.causes.is_empty() {publication.causes=vec![fight_cause;party.len()];}
        assert_eq!(publication.causes.len(),party.len(),"nerve causes follow participant bindings");
        let mut lines:Vec<_>=stress.iter().enumerate().skip(publication.stress as usize).map(|(at,line)|(line.tick,line.cause,0u8,at)).chain(tests.iter().enumerate().skip(publication.tests as usize).map(|(at,line)|(line.tick,line.cause,1u8,at))).collect();
        lines.sort_by_key(|line|*line);
        for (_,_,kind,at) in lines {
            if kind==0 {
                let line=stress[at];let Some(slot)=setup.combatants.iter().position(|actor|actor.id==line.actor).filter(|slot|*slot<party.len()) else {continue;};
                if setup.combatants[slot].nerve.is_none() {continue;}
                let origin=publication.sources.iter().find(|source|source.engine_event==line.cause);
                let (cause,source)=origin.map_or((fight_cause,publication.anchor),|origin|(origin.cause,origin.source));
                let id=party[slot];let before=self.players[id.index()].nerve.stress;
                self.players[id.index()].nerve.stress=u16::try_from((i32::from(before)+line.delta).clamp(0,100)).expect("bounded stress");
                publication.last[slot]=self.nerve_record_change(id,before,cause,source);publication.causes[slot]=cause;
                let levels=&setup.combatants[slot].nerve.as_ref().expect("combat nerve supplied").levels;
                for level in levels {if i32::from(self.players[id.index()].nerve.stress)<level.rearm_below {self.players[id.index()].nerve.course.armed|=1<<(level.level-1);}
                if i32::from(before)<level.threshold&&i32::from(self.players[id.index()].nerve.stress)>=level.threshold {
                    self.players[id.index()].nerve.course.highest=self.players[id.index()].nerve.course.highest.max(level.level);
                    let reasons=publication.last[slot].into_iter().map(|event|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect();
                    self.record_with_causes(Receipt::LevelReached {who:id,value:i32::from(level.level)},location,Some(Vec::new()),reasons,None);
                }}
            } else {
                let test=tests[at];let Some(slot)=setup.combatants.iter().position(|actor|actor.id==test.actor).filter(|slot|*slot<party.len()) else {continue;};
                let row=self.content.nerve_entries[NerveEntryId(test.entry).index()].clone();
                assert_eq!((row.level,row.mark.0,row.held),(test.level,test.mark,test.held),"combat test retains the supplied entry");
                self.players[party[slot].index()].nerve.course.armed&=!(1<<(test.level-1));
                self.nerve_mark_outcome(party[slot],&row,publication.causes[slot].or(fight_cause).expect("combat stress has an authored cause"),publication.last[slot]);
            }
        }
        publication.stress=u32::try_from(stress.len()).expect("stress ledger fits");publication.tests=u32::try_from(tests.len()).expect("nerve test ledger fits");
    }
    /// Arm/reprieve carryover finishes before post-combat world callbacks can change nerve again.
    pub(crate) fn finalize_battle_nerve(&mut self,party:&[PlayerId],setup:&Setup,carryover:&[Carryover],publication:&mut NervePublication,live_clock:Option<(a2_base::SimInstant,a2_base::SimInstant,u32)>,tests:&[a2_battle::setup::NerveTest]) {
        if publication.finalized {return;}
        for (slot,&id) in party.iter().enumerate() {
            if setup.combatants[slot].nerve.is_none() {continue;}
            let carry=&carryover[slot];
            if let Some(gauge)=self.battle.core.stress {assert_eq!(i32::from(self.players[id.index()].nerve.stress),carry.gauges.iter().find(|(id,_)|*id==gauge).expect("stress carried out").1,"stress ledger covers every change");}
            self.players[id.index()].nerve.course.armed=carry.nerve_armed;
            let until=if let Some((anchor,at,tick))=live_clock {
                let imported=setup.combatants[slot].nerve.as_ref().expect("combat nerve supplied").reprieve_remaining;
                let deadline_tick=u64::from(tick).checked_add(carry.nerve_reprieve_ticks).expect("nerve reprieve deadline exceeds the world minute domain");
                // An imported timer is rounded to the tick grid only inside combat.
                // Preserve its existing world deadline unless the engine reset it.
                if !tests.iter().any(|test|test.actor==carry.actor)||carry.nerve_reprieve_ticks>0&&deadline_tick==imported {self.players[id.index()].nerve.course.reprieve_until} else {
                    let deadline=self.live_nerve_deadline(id,carry.actor,setup,tests,publication,anchor);
                    let current=u64::from(at.minute.0)*60_000+u64::from(at.subminute_millis);
                    if deadline<=current {self.players[id.index()].nerve.course.reprieve_until.min(self.time)} else {SimTime(u32::try_from(a2_base::fixed::ceil_div_u64(deadline,60_000)).expect("nerve reprieve deadline exceeds the world minute domain"))}
                }
            } else {
                let minutes=u32::try_from(a2_base::fixed::ceil_div_u64(carry.nerve_reprieve_ticks,u64::from(self.battle.rules.nerve_ticks_per_minute))).expect("reprieve fits the world minute domain");
                SimTime(self.time.0.checked_add(minutes).expect("nerve reprieve deadline exceeds the world minute domain"))
            };
            self.players[id.index()].nerve.course.reprieve_until=until;
            self.settle_nerve(id);self.trim_beliefs(id);self.tuning_nerve_state(id);
        }
        publication.finalized=true;
    }
    /// Terminal settlement records the fight without replaying already published stress or tests.
    pub(crate) fn battle_nerve_outcome(&mut self,party:&[PlayerId],setup:&Setup,outcome:&a2_battle::Outcome,location:LocationId,source:Option<EventId>,publication:Option<&mut NervePublication>)->EventId {
        self.consume_fight_inspiration(party,setup);
        let reasons=source.into_iter().map(|event|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect();
        let fought=self.record_with_evidence(Receipt::FightFought {members:party.iter().copied().collect()},location,reasons,None);
        let mut fresh=NervePublication {anchor:Some(fought),..Default::default()};let publication=publication.unwrap_or(&mut fresh);
        if !publication.finalized {self.publish_battle_nerve(party,setup,location,&outcome.stress,&outcome.nerve_tests,publication);self.finalize_battle_nerve(party,setup,&outcome.carryover,publication,None,&outcome.nerve_tests);}
        fought
    }
    pub(crate) fn fought_together(&mut self,party:&[PlayerId],setup:&Setup) {
        for (slot,&id) in party.iter().enumerate() {for (other_slot,&other) in party.iter().enumerate() {
            if id==other||setup.combatants[slot].side!=setup.combatants[other_slot].side {continue;}
            if let Some(at)=self.ensure_relationship(id,other) {let tie=&mut self.players[id.index()].relations[at];tie.fights=tie.fights.saturating_add(1);tie.last_contact=self.time.day();}
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Relationship;
    use a2_base::{Permille,Signed};
    use a2_battle::{Recorder,ScriptStep,ScriptWhen,ScriptAction};
    fn world()->World {
        static PACK:std::sync::OnceLock<(a2_content::Content,a2_battle::BattlePack)>=std::sync::OnceLock::new();
        let (content,battle)=PACK.get_or_init(|| {let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&root).unwrap(),a2_cardinal::battle::compile_battle(&root).unwrap())});
        let mut content=content.clone();content.population.count=3;for background in &mut content.backgrounds {background.grants.clear();}content.nerve.hold_odds=0;content.nerve.resolve_step=0;
        let mut world=World::new(&content,battle,71);
        for player in &mut world.players {player.sheet.traits.clear();player.sheet.budget=u8::try_from(a2_content::sheet::cost(&world.content,&player.sheet)).expect("sheet budget");player.conditions.clear();player.nerve.stress=0;player.nerve.leisure.lifestyle.clear();player.relations.clear();}
        world
    }
    #[test]
    fn live_reprieve_finalization_preserves_the_subminute_deadline() {
        for (millis,crossing,ending,remaining,deadline) in [(1000,85,89,596,12),(2048,3,7,289,11)] {
        let mut world=world();world.live_encounters=true;world.battle_tick_millis=millis;
        std::sync::Arc::make_mut(&mut world.content).world_physics.battle_tick_millis=millis;
        std::sync::Arc::make_mut(&mut world.content).nerve.reprieve_minutes=10;
        world.content_fp=world.content.fingerprint();world.queue.clear();world.players[0].nerve.course.reprieve_until=SimTime::ZERO;world.players[0].nerve.course.armed=31;
        let id=PlayerId(0);let episode=EpisodeId(world.next_episode);world.next_episode+=1;
        let location=world.players[0].body.location;let monster=world.content.monsters[0].id;
        let mut prepared=world.prepare_engagement(&[id],location,crate::combat::Met::Monsters {monster,count:1},episode,0,None).unwrap();
        let idle=a2_battle::DoctrineId(u16::try_from(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap()).unwrap());
        for actor in &mut prepared.setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}
        prepared.setup.opening=None;prepared.setup.limits.max_ticks=ending;
        let nerve=prepared.setup.combatants[0].nerve.as_mut().unwrap();nerve.strain_share=1000;nerve.levels.truncate(1);nerve.levels[0].threshold=50;nerve.levels[0].hold_permille=1000;nerve.levels[0].entries.retain(|entry|entry.held);
        prepared.setup.script=vec![
            ScriptStep {when:ScriptWhen::At(crossing),action:ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Strain {amount:10000,who:a2_battle::pack::Who::Actor})},
            ScriptStep {when:ScriptWhen::At(ending),action:ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Gauge {gauge:world.battle.core.vitality,amount:a2_battle::expr::Quantity::Const(0),share:false,who:a2_battle::pack::Who::Actor})},
        ];
        let engine=a2_battle::Battle::try_new(&world.battle,&prepared.setup,Recorder::Log).unwrap();
        let encounter=crate::encounters::EncounterId {episode,index:0};world.encounter_owners[0]=Some(crate::encounters::EncounterBinding {id:encounter,actor:ActorId(0),instant:a2_base::SimInstant::ZERO,terminal:false});
        world.active_encounters.push(crate::encounters::ActiveEncounter {nerve:Default::default(),id:encounter,generation:1,battle_fingerprint:world.battle_fp,anchor:a2_base::SimInstant::ZERO,frontier:a2_base::SimInstant::ZERO,participants:vec![id],engine_snapshot:engine.snapshot(),settled:false,event_watermark:0,choices:Vec::new(),queued:Vec::new(),boundaries:Vec::new(),boss:None,owner:crate::encounters::EncounterOwner::World(prepared)});
        while !world.active_encounters[0].settled {let next=world.next_encounter_instant().unwrap();world.advance_encounters_through(next,1).unwrap();}
        let engine=a2_battle::Battle::try_restore(&world.battle,&world.active_encounters[0].engine_snapshot).unwrap();
        assert_eq!(engine.now(),ending);assert_eq!(engine.state().nerve_tests[0].tick,crossing);assert_eq!(engine.carryover()[0].nerve_reprieve_ticks,remaining);
        assert_eq!(world.players[0].nerve.course.reprieve_until,SimTime(deadline),"round the absolute deadline after converting real tick milliseconds");
        }
    }

    #[test]
    fn live_reprieve_setup_uses_the_selected_2048_millisecond_clock() {
        let mut world=world();world.live_encounters=true;world.battle_tick_millis=2048;
        std::sync::Arc::make_mut(&mut world.content).world_physics.battle_tick_millis=2048;
        std::sync::Arc::make_mut(&mut world.content).nerve.reprieve_minutes=10;
        world.players[0].nerve.course.reprieve_until=SimTime(10);
        let nerve=world.battle_nerve_setup(PlayerId(0)).unwrap();
        assert_eq!(nerve.reprieve_ticks,293);assert_eq!(nerve.reprieve_remaining,293);
        world.time=SimTime(9);let mut setup=world.encounter_setup(&[PlayerId(0)],world.content.monsters[0].id,1,EpisodeId(0),0);
        world.retime_live_nerve(&[PlayerId(0)],&mut setup,a2_base::SimInstant::new(SimTime(9),59999).unwrap());
        let nerve=setup.combatants[0].nerve.as_ref().unwrap();assert_eq!(nerve.reprieve_ticks,293);assert_eq!(nerve.reprieve_remaining,1,"entry subtracts the actual fine fraction");
    }

    #[test]
    fn an_off_grid_crossing_keeps_one_deadline_after_later_work_and_terminal_cleanup() {
        let mut world=world();world.live_encounters=true;world.battle_tick_millis=2048;world.queue.clear();world.players[0].nerve.course.reprieve_until=SimTime::ZERO;world.players[0].nerve.course.armed=31;
        let content=std::sync::Arc::make_mut(&mut world.content);content.world_physics.battle_tick_millis=2048;content.nerve.reprieve_minutes=10;world.content_fp=world.content.fingerprint();
        let mut battle=world.player_battle(PlayerId(0),PlayerId(1),Some(a2_protocol::DuelTerms::Death));battle.setup.opening=None;
        let idle=a2_battle::DoctrineId(u16::try_from(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap()).unwrap());for actor in &mut battle.setup.combatants {actor.doctrine=idle;}
        let nerve=battle.setup.combatants[0].nerve.as_mut().unwrap();nerve.strain_share=1000;nerve.levels.truncate(1);nerve.levels[0].threshold=50;nerve.levels[0].hold_permille=1000;nerve.levels[0].entries.retain(|entry|entry.held);
        let id=world.live_admit_player_violence(crate::violence::PendingViolence {battle,groups:[None,None],kind:crate::violence::ViolenceKind::Attack {attacker:PlayerId(0),situation:a2_protocol::AttackSituation::Defense,exempt:true},witnesses:Vec::new(),event_start:u32::try_from(world.chronicle.len()).unwrap()}).unwrap();
        let boundary=a2_base::SimInstant::new(SimTime(0),59393).unwrap();world.advance_encounters_through(boundary,200).unwrap();
        let cause=world.cause_named("fight");world.encounter_boundaries.push(crate::encounters::PendingBoundary {id,at:boundary,event:a2_battle::engine::BoundaryEvent::FeltStress {actor:ActorId(0),delta:100},cause,source:None});world.advance_encounters_through(boundary,1).unwrap();
        world.encounter_boundaries.push(crate::encounters::PendingBoundary {id,at:boundary,event:a2_battle::engine::BoundaryEvent::FeltStress {actor:ActorId(0),delta:1},cause,source:None});world.advance_encounters_through(boundary,1).unwrap();
        assert!(matches!(world.active_encounters[0].boundaries.last().unwrap().event,a2_battle::engine::BoundaryEvent::FeltStress {delta:0,..}),"protected native stress records its replayable zero effect");
        let content=world.content.clone();let pack=world.battle.clone();let snapshot=world.snapshot();
        for terminal_at in [boundary,a2_base::SimInstant::new(SimTime(1),1440).unwrap()] {
            let mut trial=World::restore(&content,&pack,&snapshot).unwrap();if terminal_at>boundary {trial.advance_encounters_through(terminal_at,1).unwrap();}
            assert!(trial.encounter_medical_death(PlayerId(1)));assert_eq!(trial.next_encounter_instant(),Some(terminal_at));
            trial=World::restore(&content,&pack,&trial.snapshot()).unwrap();trial.advance_encounters_through(terminal_at,1).unwrap();
            assert!(trial.encounter_owners[0].is_none());assert!(trial.encounter_owners[1].is_none());assert_eq!(trial.players[0].nerve.course.reprieve_until,SimTime(11),"the same 59393ms crossing expires at 659457ms");
            assert_eq!(trial.next_encounter_instant(),Some(terminal_at));trial.advance_encounters_through(terminal_at,1).unwrap();assert!(trial.active_encounters.is_empty());
            let record=trial.fights.last().unwrap();assert_eq!(record.digest,record.resolve(&pack,Recorder::Log).state_digest);World::restore(&content,&pack,&trial.snapshot()).unwrap();
        }
    }

    #[test]
    fn live_imported_reprieve_keeps_its_existing_coarse_deadline() {
        let mut world=world();world.live_encounters=true;world.battle_tick_millis=2048;world.time=SimTime(2);world.players[0].nerve.course.reprieve_until=SimTime(12);
        let mut setup=world.encounter_setup(&[PlayerId(0)],world.content.monsters[0].id,1,EpisodeId(0),0);setup.opening=None;setup.limits.max_ticks=1;
        let anchor=a2_base::SimInstant::new(SimTime(2),512).unwrap();world.retime_live_nerve(&[PlayerId(0)],&mut setup,anchor);
        let idle=a2_battle::DoctrineId(u16::try_from(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap()).unwrap());for actor in &mut setup.combatants {actor.doctrine=idle;}
        setup.script=vec![ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Gauge {gauge:world.battle.core.vitality,amount:a2_battle::expr::Quantity::Const(0),share:false,who:a2_battle::pack::Who::Actor})}];
        let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);assert!(outcome.nerve_tests.is_empty());assert_eq!(outcome.duration,1);assert_eq!(outcome.carryover[0].nerve_reprieve_ticks,292);
        let mut publication=Default::default();let location=world.players[0].body.location;
        world.publish_battle_nerve(&[PlayerId(0)],&setup,location,&outcome.stress,&outcome.nerve_tests,&mut publication);
        world.finalize_battle_nerve(&[PlayerId(0)],&setup,&outcome.carryover,&mut publication,Some((anchor,anchor.checked_add_millis(2048).unwrap(),outcome.duration)),&outcome.nerve_tests);
        assert_eq!(world.players[0].nerve.course.reprieve_until,SimTime(12),"rounding an imported deadline to ticks never grants another world minute");
    }

    #[test]
    fn live_reprieve_conversion_preserves_the_full_world_minute_domain() {
        let mut world=world();world.live_encounters=true;world.battle_tick_millis=1;
        world.players[0].nerve.course.reprieve_until=SimTime(u32::MAX);
        let setup=world.encounter_setup(&[PlayerId(0)],world.content.monsters[0].id,1,EpisodeId(0),0);
        let ticks=u64::from(u32::MAX)*60_000;assert_eq!(setup.combatants[0].nerve.as_ref().unwrap().reprieve_remaining,ticks);
        let pack=world.battle.clone();let engine=a2_battle::Battle::try_new(&pack,&setup,Recorder::Off).unwrap();
        let restored=a2_battle::Battle::try_restore(&pack,&engine.snapshot()).unwrap();assert_eq!(restored.carryover()[0].nerve_reprieve_ticks,ticks);
        world.finalize_battle_nerve(&[PlayerId(0)],&setup,&restored.carryover(),&mut Default::default(),Some((a2_base::SimInstant::ZERO,a2_base::SimInstant::ZERO,restored.now())),&restored.state().nerve_tests);
        assert_eq!(world.players[0].nerve.course.reprieve_until,SimTime(u32::MAX));
    }

    #[test]
    #[should_panic(expected="nerve reprieve deadline exceeds the world minute domain")]
    fn live_reprieve_never_shortens_an_unrepresentable_absolute_deadline() {
        let mut world=world();world.live_encounters=true;world.players[0].nerve.course.reprieve_until=SimTime::ZERO;
        let mut setup=world.encounter_setup(&[PlayerId(0)],world.content.monsters[0].id,1,EpisodeId(0),0);setup.opening=None;setup.limits.max_ticks=0;
        let nerve=setup.combatants[0].nerve.as_mut().unwrap();nerve.armed=31;nerve.levels.truncate(1);nerve.levels[0].threshold=1;nerve.levels[0].rearm_below=0;nerve.levels[0].hold_permille=1000;nerve.levels[0].entries.retain(|entry|entry.held);
        setup.script=vec![ScriptStep {when:ScriptWhen::At(0),action:ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Strain {amount:10000,who:a2_battle::pack::Who::Actor})}];
        let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
        world.players[0].nerve.stress=u16::try_from(outcome.carryover[0].gauges.iter().find(|(gauge,_)|Some(*gauge)==world.battle.core.stress).unwrap().1).unwrap();world.time=SimTime(u32::MAX);
        world.finalize_battle_nerve(&[PlayerId(0)],&setup,&outcome.carryover,&mut Default::default(),Some((a2_base::SimInstant::new(SimTime(u32::MAX),1).unwrap(),a2_base::SimInstant::new(SimTime(u32::MAX),1).unwrap(),outcome.duration)),&outcome.nerve_tests);
    }

    #[test]
    fn a_live_participant_death_routes_survivor_stress_through_the_retained_engine() {
        let mut world=world();world.live_encounters=true;
        world.queue.retain(|_,event|matches!(event,crate::state::EventKind::ConditionEnd {..}));
        let location=world.content.locations.iter().find(|location|!location.safe).unwrap().id;
        for player in &mut world.players {player.body.location=location;}
        let pair=[PlayerId(0),PlayerId(1)];let episode=EpisodeId(world.next_episode);world.next_episode+=1;
        world.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:pair[1],familiarity:Permille::ONE,trust:Signed::new(700),affinity:Signed::new(700),respect:Permille::ONE,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        let monster=world.content.monsters.iter().find(|monster|monster.name=="Frenzy Boar").unwrap().id;
        let mut prepared=world.prepare_engagement(&pair,location,crate::combat::Met::Monsters {monster,count:1},episode,0,None).unwrap();
        let idle=a2_battle::DoctrineId(u16::try_from(world.battle.doctrines.iter().position(|doctrine|doctrine.name=="idle").unwrap()).unwrap());
        for actor in &mut prepared.setup.combatants {actor.doctrine=idle;actor.retreat_below=0;}
        prepared.setup.opening=None;prepared.setup.limits.max_ticks=3;
        prepared.setup.script=vec![ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(1),a2_battle::pack::Effect::Gauge {gauge:world.battle.core.blood.unwrap(),amount:a2_battle::expr::Quantity::Const(-10000),share:false,who:a2_battle::pack::Who::Actor})}];
        let engine=a2_battle::Battle::try_new(&world.battle,&prepared.setup,Recorder::Log).unwrap();
        for (slot,player) in pair.iter().enumerate() {world.encounter_owners[player.index()]=Some(crate::encounters::EncounterBinding {id:crate::encounters::EncounterId {episode,index:0},actor:ActorId(u16::try_from(slot).unwrap()),instant:world.time.into(),terminal:false});}
        world.active_encounters.push(crate::encounters::ActiveEncounter {nerve:Default::default(),id:crate::encounters::EncounterId {episode,index:0},generation:1,battle_fingerprint:world.battle_fp,anchor:world.time.into(),frontier:world.time.into(),participants:pair.to_vec(),engine_snapshot:engine.snapshot(),settled:false,event_watermark:0,choices:Vec::new(),queued:Vec::new(),boundaries:Vec::new(),boss:None,owner:crate::encounters::EncounterOwner::World(prepared)});
        let content=world.content.clone();let battle=world.battle.clone();let mut saw_death=false;
        while world.active_encounters.iter().any(|encounter|!encounter.settled) {
            let next=world.next_encounter_instant().unwrap();world.advance_encounters_through(next,1).unwrap();
            if !world.players[1].is_alive() {saw_death=true;assert!(world.players[0].is_alive());}
            world=World::restore(&content,&battle,&world.snapshot()).unwrap();
        }
        assert!(saw_death);
        let encounter=&world.active_encounters[0];let engine=a2_battle::Battle::try_restore(&battle,&encounter.engine_snapshot).unwrap();
        let stress=battle.core.stress.unwrap();assert_eq!(i32::from(world.players[0].nerve.stress),engine.state().actors[0].gauges[stress.index()].cur);
        assert!(encounter.boundaries.iter().any(|boundary|matches!(boundary.event,a2_battle::engine::BoundaryEvent::FeltStress {actor:ActorId(0),delta} if delta>0)));
        assert!(encounter.boundaries.iter().any(|boundary|matches!(boundary.event,a2_battle::engine::BoundaryEvent::CarriedStatus {actor:ActorId(0),..}|a2_battle::engine::BoundaryEvent::Attribute {actor:ActorId(0),..})));
        let record=world.fights.last().unwrap();let replay=record.resolve(&battle,Recorder::Log);
        assert_eq!(replay.state_digest,record.digest);assert_eq!(replay.stress,engine.state().stress);assert_eq!(replay.nerve_tests,engine.state().nerve_tests);
        let deaths=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Death)).count();assert_eq!(deaths,1);
        let snapshot=world.snapshot();assert_eq!(world.advance_encounters_through(a2_base::SimInstant::new(SimTime(1),0).unwrap(),0).unwrap(),0);assert_eq!(snapshot,world.snapshot());
        let restored=World::restore(&content,&battle,&snapshot).unwrap();assert_eq!(restored.chronicle.iter().filter(|event|restored.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Death)).count(),1);
    }
    #[test]
    fn stress_to_another_fight_is_due_at_the_current_publication_instant() {
        let mut world=world();let recipient=PlayerId(2);
        let earlier=a2_base::SimInstant::new(SimTime(0),5000).unwrap();let now=a2_base::SimInstant::new(SimTime(0),17000).unwrap();
        world.encounter_owners[0]=Some(crate::encounters::EncounterBinding {id:crate::encounters::EncounterId {episode:EpisodeId(0),index:0},actor:ActorId(0),instant:now,terminal:true});
        world.encounter_owners[recipient.index()]=Some(crate::encounters::EncounterBinding {id:crate::encounters::EncounterId {episode:EpisodeId(1),index:0},actor:ActorId(0),instant:earlier,terminal:false});
        world.strain(recipient,a2_content::stats::StressCauseName::SawDeath);
        assert_eq!(world.players[recipient.index()].nerve.stress,0);
        assert_eq!(world.encounter_boundaries.len(),1);assert_eq!(world.encounter_boundaries[0].at,now);
    }
    #[test]
    fn general_gain_share_reaches_the_engine_once_and_keeps_relief() {
        let mut normal=world();let mut half=world();let id=PlayerId(0);
        std::sync::Arc::make_mut(&mut normal.content).nerve.gain_share=Permille::ONE;
        std::sync::Arc::make_mut(&mut half.content).nerve.gain_share=Permille::new(500);
        for (world,share) in [(&mut normal,1000),(&mut half,500)] {
            world.players[id.index()].nerve.stress=10;
            let mut setup=world.encounter_setup(&[id],world.content.monsters[0].id,1,EpisodeId(0),0);
            setup.opening=None;
            assert_eq!(setup.combatants[0].nerve.as_ref().unwrap().strain_share,share);
            setup.script=vec![
                ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Strain {amount:8,who:a2_battle::pack::Who::Actor})},
                ScriptStep {when:ScriptWhen::At(2),action:ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Strain {amount:-4,who:a2_battle::pack::Who::Actor})},
            ];setup.limits.max_ticks=3;
            let first=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
            let again=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
            assert_eq!(first.state_digest,again.state_digest);
            let own:Vec<_>=first.stress.iter().filter(|line|line.actor==ActorId(0)).map(|line|line.delta).collect();
            assert_eq!(own,if share==1000 {vec![8,-4]} else {vec![4,-4]});
            let location=world.players[id.index()].body.location;world.battle_nerve_outcome(&[id],&setup,&first,location,None,None);
            assert_eq!(world.players[id.index()].nerve.stress,if share==1000 {14} else {10});
        }
    }
    fn carried_reprieve_at_world_boundary(at:SimTime)->(World,Setup,a2_battle::Outcome) {
        let mut world=crate::combat::tests::fixture(1);let id=PlayerId(0);
        let mut setup=world.encounter_setup(&[id],world.content.monsters[0].id,1,EpisodeId(0),0);setup.limits.max_ticks=1;
        let ticks=world.battle.rules.nerve_ticks_per_minute;assert!(ticks>1);
        setup.combatants[0].nerve=Some(a2_battle::setup::NerveSetup {armed:0,strain_share:1000,levels:Vec::new(),reprieve_ticks:0,reprieve_remaining:u64::from(ticks)});
        let outcome=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
        assert!(outcome.carryover[0].nerve_reprieve_ticks>0&&outcome.carryover[0].nerve_reprieve_ticks<=u64::from(ticks));world.time=at;
        (world,setup,outcome)
    }
    #[test]
    fn a_carried_reprieve_can_end_at_the_final_representable_world_minute() {
        let (mut world,setup,outcome)=carried_reprieve_at_world_boundary(SimTime(u32::MAX-1));let location=world.players[0].body.location;
        world.battle_nerve_outcome(&[PlayerId(0)],&setup,&outcome,location,None,None);assert_eq!(world.players[0].nerve.course.reprieve_until,SimTime(u32::MAX));
    }
    #[test]
    #[should_panic(expected="nerve reprieve deadline exceeds the world minute domain")]
    fn a_carried_reprieve_never_silently_shortens_past_the_world_clock_domain() {
        let (mut world,setup,outcome)=carried_reprieve_at_world_boundary(SimTime(u32::MAX));let location=world.players[0].body.location;
        world.battle_nerve_outcome(&[PlayerId(0)],&setup,&outcome,location,None,None);
    }
    #[test]
    fn combat_nerve_bridge_records_engine_crossings_once_and_keeps_saved_marks() {
        let mut world=world();let id=PlayerId(0);let monster=world.content.monsters[0].id;
        let location=world.players[id.index()].body.location;
        let mut setup=world.encounter_setup(&[id],monster,1,EpisodeId(0),0);
        let row=world.content.nerve_entries.iter().find(|entry|entry.level==1&&entry.fight==Some(NerveFightEffect::Freeze)).unwrap().clone();
        let nerve=setup.combatants[0].nerve.as_mut().unwrap();nerve.strain_share=1000;nerve.levels.truncate(1);nerve.levels[0].hold_permille=0;
        nerve.levels[0].entries.retain(|entry|entry.entry==row.id.0||entry.held);
        setup.script=vec![ScriptStep {when:ScriptWhen::At(1),action:ScriptAction::Effect(ActorId(0),a2_battle::pack::Effect::Strain {amount:i32::from(world.nerve_threshold(id,0)),who:a2_battle::pack::Who::Actor})}];
        setup.limits.max_ticks=2;
        let off=a2_battle::resolve(&world.battle,&setup,&mut a2_battle::Doctrine::new(&world.battle),Recorder::Off);
        assert_eq!(off.nerve_tests.iter().filter(|test|test.actor==ActorId(0)).count(),1);
        world.battle_nerve_outcome(&[id],&setup,&off,location,None,None);
        assert_eq!(world.players[id.index()].nerve.course.breaks,[1,0,0,0,0]);
        assert_eq!(world.players[id.index()].nerve.course.marks[0].entry,row.id);
        assert_eq!(world.players[id.index()].nerve.course.armed&1,0);
        let broke:Vec<_>=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Broke)).collect();assert_eq!(broke.len(),1);
        assert!(broke[0].reasons.iter().any(|reason|matches!(reason.reference,a2_protocol::ReasonRef::Event(event) if world.content.runtime.chronicle_name(world.chronicle[event.index()].kind)==Some(ChronicleName::NerveStrained))));
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.hash(),world.hash());
    }
    #[test]
    fn bonds_are_personal_and_history_counts_same_side_fights_only() {
        let mut world=world();let pair=[PlayerId(0),PlayerId(1)];
        world.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:6,to:pair[1],familiarity:Permille::new(300),trust:Signed::new(0),affinity:Signed::new(400),respect:Permille::ZERO,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
        let mut setup=world.encounter_setup(&pair,world.content.monsters[0].id,1,EpisodeId(0),0);world.prepare_bonds(&mut setup,&pair);
        assert_eq!(setup.combatants[0].bonds,vec![a2_battle::setup::Bond {other:ActorId(1),strength:120,fights:6}]);assert!(setup.combatants[1].bonds.is_empty());
        world.fought_together(&pair,&setup);assert_eq!(world.players[0].relations[0].fights,7);
        setup.combatants[1].side=MONSTERS;world.fought_together(&pair,&setup);assert_eq!(world.players[0].relations[0].fights,7);
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.players[0].relations[0].fights,7);
        assert_eq!(world.observe(pair[0]).relationships.iter().find(|tie|tie.player==pair[1]).unwrap().fights,7);
    }
}

#[cfg(test)]
mod resolve_tests {
    use super::*;
    use a2_battle::Decider;
    #[test]
    fn resolve_survives_pending_and_snapshot_then_is_spent_by_the_completed_fight() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let mut content=a2_cardinal::compile(&root).unwrap();content.population.count=3;for background in &mut content.backgrounds {background.grants.clear();}
        let battle=a2_cardinal::battle::compile_battle(&root).unwrap();let mut world=World::new(&content,&battle,71);let id=PlayerId(0);
        for player in &mut world.players {player.sheet.traits.clear();player.sheet.budget=u8::try_from(a2_content::sheet::cost(&world.content,&player.sheet)).unwrap();player.conditions.clear();}
        let resolve=content.conditions.iter().find(|condition|condition.name=="inspired-resolve").unwrap().id;
        world.apply_condition(id,resolve,4);world.setup_external(id,0).unwrap();world.players[0].policy.fights=a2_protocol::FightMode::ByHand;
        let monster=content.monsters.iter().find(|monster|monster.name=="Frenzy Boar").unwrap().id;
        let location=world.players[0].body.location;let entered=world.encounter_setup(&[id],monster,1,EpisodeId(0),0);
        let status=world.battle.core.inspired_resolve.unwrap();assert!(entered.combatants[0].start_statuses.iter().any(|(held,_)|*held==status));
        let morale=world.battle.core.morale.unwrap();let preview=a2_battle::Battle::new(&world.battle,&entered,a2_battle::Recorder::Off);
        let gauge=preview.state().actors[0].gauges[morale.index()];assert!(a2_battle::num::share(gauge.cur,gauge.max)>=world.battle.rules.tempo_heartened_share);
        assert!(world.players[0].conditions.iter().any(|held|held.kind==resolve),"building a projection does not spend a mood");
        let mut asked=0;
        loop {
            world.combat(&[id],location,monster,1,EpisodeId(0),0,None);
            let Some(waiting)=world.pending_battle().cloned() else {break;};
            assert!(world.players[0].conditions.iter().any(|held|held.kind==resolve),"an unresolved fight retains its entered mood");
            if asked==0 {
                let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.hash(),world.hash());assert!(restored.players[0].conditions.iter().any(|held|held.kind==resolve));
                let mut projected=waiting.clone();projected.view.me.incoming_switch=Some(ActorId(1));projected.view.me.switch_enemy=Some(ActorId(1));projected.view.me.scoped_orders=vec![a2_battle::ScopedOrder {by:ActorId(0),order:a2_battle::Order::FocusTarget(ActorId(1)),authority:0}];world.pending_battle=Some(projected);
                let owned=world.observe(id).battle.unwrap();assert_eq!((owned.me.incoming_switch,owned.me.switch_enemy),(Some(1),Some(1)),"external combat state is exactly the engine's subjective state");
                assert_eq!(owned.me.orders,vec![a2_protocol::BattleOrder {by:Some(0),kind:a2_protocol::BattleOrderKind::FocusTarget(1),authority:0}],"external orders retain their known issuer and even zero regard");
                world.pending_battle=Some(waiting.clone());
            }
            let intent=a2_battle::Doctrine::new(&world.battle).choose(&waiting.view);
            world.battle_inputs.push(crate::state::BattleInput {episode:EpisodeId(0),index:0,actor:0,intent});world.pending_battle=None;
            asked+=1;assert!(asked<2000,"the fight must finish");
        }
        assert!(asked>0,"the test exercises a real pending decision");
        assert!(!world.players[0].conditions.iter().any(|held|held.kind==resolve));
        if world.players[0].is_alive() {let next=world.encounter_setup(&[id],monster,1,EpisodeId(1),0);assert!(!next.combatants[0].start_statuses.iter().any(|(held,_)|*held==status));}
    }
}
