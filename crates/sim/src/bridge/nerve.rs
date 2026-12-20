//! Personal ties and armed crossing tables entering combat, and their saved results.
use super::*;
use a2_content::{NerveFightEffect,DrawKind};
use crate::receipt::Receipt;

/// Engine ledger cursors and causal sources survive every retained publication boundary.
#[derive(Clone,PartialEq,Eq,Debug,Default,serde::Serialize,serde::Deserialize)]
pub(crate) struct NervePublication {pub stress:u32,pub tests:u32,pub last:Vec<Option<EventId>>,pub causes:Vec<Option<StressCauseId>>,pub finalized:bool,pub anchor:Option<EventId>}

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
        let (reprieve_ticks,reprieve_remaining)=(u64::from(self.content.nerve.reprieve_minutes)*u64::from(self.battle.rules.nerve_ticks_per_minute),u64::from(course.reprieve_until.0.saturating_sub(self.time.0))*u64::from(self.battle.rules.nerve_ticks_per_minute));
        Some(NerveSetup {armed:course.armed,strain_share:i32::try_from(self.rate(id,a2_content::stats::Stat::StressGain)).expect("strain share fits"),levels,reprieve_ticks,reprieve_remaining})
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
                let (cause,source)=(fight_cause,publication.anchor);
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
    pub(crate) fn finalize_battle_nerve(&mut self,party:&[PlayerId],setup:&Setup,carryover:&[Carryover],publication:&mut NervePublication) {
        if publication.finalized {return;}
        for (slot,&id) in party.iter().enumerate() {
            if setup.combatants[slot].nerve.is_none() {continue;}
            let carry=&carryover[slot];
            if let Some(gauge)=self.battle.core.stress {assert_eq!(i32::from(self.players[id.index()].nerve.stress),carry.gauges.iter().find(|(id,_)|*id==gauge).expect("stress carried out").1,"stress ledger covers every change");}
            self.players[id.index()].nerve.course.armed=carry.nerve_armed;
            let minutes=u32::try_from(a2_base::fixed::ceil_div_u64(carry.nerve_reprieve_ticks,u64::from(self.battle.rules.nerve_ticks_per_minute))).expect("reprieve fits the world minute domain");
            self.players[id.index()].nerve.course.reprieve_until=SimTime(self.time.0.checked_add(minutes).expect("nerve reprieve deadline exceeds the world minute domain"));
            self.settle_nerve(id);self.trim_beliefs(id);self.tuning_nerve_state(id);
        }
        publication.finalized=true;
    }
    /// Terminal settlement records the fight without replaying already published stress or tests.
    pub(crate) fn battle_nerve_outcome(&mut self,party:&[PlayerId],setup:&Setup,outcome:&a2_battle::Outcome,location:LocationId,source:Option<EventId>)->EventId {
        self.consume_fight_inspiration(party,setup);
        let reasons=source.into_iter().map(|event|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect();
        let fought=self.record_with_evidence(Receipt::FightFought {members:party.iter().copied().collect()},location,reasons,None);
        let mut publication=NervePublication {anchor:Some(fought),..Default::default()};
        self.publish_battle_nerve(party,setup,location,&outcome.stress,&outcome.nerve_tests,&mut publication);self.finalize_battle_nerve(party,setup,&outcome.carryover,&mut publication);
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
            let location=world.players[id.index()].body.location;world.battle_nerve_outcome(&[id],&setup,&first,location,None);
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
        world.battle_nerve_outcome(&[PlayerId(0)],&setup,&outcome,location,None);assert_eq!(world.players[0].nerve.course.reprieve_until,SimTime(u32::MAX));
    }
    #[test]
    #[should_panic(expected="nerve reprieve deadline exceeds the world minute domain")]
    fn a_carried_reprieve_never_silently_shortens_past_the_world_clock_domain() {
        let (mut world,setup,outcome)=carried_reprieve_at_world_boundary(SimTime(u32::MAX));let location=world.players[0].body.location;
        world.battle_nerve_outcome(&[PlayerId(0)],&setup,&outcome,location,None);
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
        world.battle_nerve_outcome(&[id],&setup,&off,location,None);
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
