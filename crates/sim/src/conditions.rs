//! What a person is carrying for the moment: timed conditions and the habits that grow
//! on them, and through those and the person's sheet, the person's stats. A condition
//! ends by one scheduled event; nothing here is polled.

use a2_base::ids::*;
use a2_base::SimTime;
use a2_base::fixed::{ceil_div,mul_div};
use a2_content::Content;
use a2_content::runtime::SkillName;
use a2_content::stats::Stat;
use crate::World;
use crate::state::*;

pub(crate) fn player_stat(content:&Content,player:&Player,stat:Stat,base:i32)->i32 {
    a2_model::reckon::resolved_nerve_stat_of(content,player.sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).chain(&player.whimsy.ways).copied(),player.conditions.iter().map(|held|(held.kind,held.grade)),player.nerve.stress,stat,base)
}
// Steadiness can move a person across a strain threshold, whose effects can
// reduce memory even when the condition has no direct memory modifier.
fn changes_memory(modifiers:&[a2_content::stats::ModifierDef])->bool {
    modifiers.iter().any(|modifier|matches!(modifier.stat,Stat::BeliefCapacity|Stat::Steadiness))
}
/// A price with `points` of haggling taken off it (`sign` -1) or put on it (`sign` 1), each worth `step` permille.
pub(crate) fn haggled(price:u32,points:i32,step:u16,sign:i64)->u32 {
    u32::try_from(mul_div(i64::from(price),(1000+sign*i64::from(points)*i64::from(step)).max(0),1000)).expect("a haggled price fits")
}

impl World {
    /// A person's value of `stat` over `base`. With nothing on them that touches it, this is `base`.
    pub fn stat(&self,player:PlayerId,stat:Stat,base:i32)->i32 {player_stat(&self.content,&self.players[player.index()],stat,base)}

    /// Strain changes access, not stored evidence. Direct knowledge survives recovery.
    pub(crate) fn retrieval_share(&self,player:PlayerId)->a2_base::Permille {
        let base=i64::from(self.content.tuning.belief_limit).max(1);
        let penalty=i64::from(self.stat(player,Stat::BeliefCapacity,0).min(0))*i64::from(self.content.tuning.belief_capacity_step);
        a2_base::Permille::new(mul_div((base+penalty).max(0),1000,base) as i32)
    }
    /// How many beliefs this person holds at most: the pack's limit, more or fewer by their memory.
    pub fn belief_limit(&self,player:PlayerId)->usize {
        let limit=i64::from(self.content.tuning.belief_limit)+i64::from(self.stat(player,Stat::BeliefCapacity,0))*i64::from(self.content.tuning.belief_capacity_step);
        usize::try_from(limit.clamp(i64::from(self.content.tuning.belief_limit),MAX_BELIEFS)).expect("a bounded limit fits")
    }
    /// What a system vendor charges this person for something it lists at `price`, and
    /// what it pays them for something it buys at `price`: haggling moves both their way.
    pub(crate) fn vendor_charge(&self,player:PlayerId,price:u32)->u32 {haggled(price,self.stat(player,Stat::Haggle,0),self.content.tuning.haggle_step,-1)}
    pub(crate) fn vendor_payment(&self,player:PlayerId,price:u32)->u32 {haggled(price,self.stat(player,Stat::Haggle,0),self.content.tuning.haggle_step,1)}
    /// A skill's proficiency as far as it reaches for this person in what it finds or makes.
    pub(crate) fn reach(&self,player:PlayerId,skill:SkillName)->u16 {
        let Some(id)=self.content.runtime.skill(skill) else {return 0;};
        u16::try_from(mul_div(i64::from(self.skill(player,skill)),self.rate(player,Stat::Reach(id)),1000).min(1000)).expect("a proficiency fits")
    }

    /// A rate-like stat as a share of the ordinary rate, permille, never negative.
    pub(crate) fn rate(&self,player:PlayerId,stat:Stat)->i64 {i64::from(self.stat(player,stat,1000).max(0))}

    /// How long `minutes` of work in `skill` takes this person at their own pace.
    pub(crate) fn paced_minutes(&self,player:PlayerId,skill:SkillName,minutes:u32)->u32 {
        let Some(skill)=self.content.runtime.skill(skill) else {return minutes;};
        let speed=self.rate(player,Stat::Speed(skill)).max(1);
        u32::try_from(ceil_div(i64::from(minutes)*1000,speed)).expect("a paced duration fits")
    }

    /// Puts a condition on a living person from now for its authored time, and schedules
    /// its end. `grade` counts only for a graded condition and is held within 1..=5.
    ///
    /// A condition with a slot takes the place of whatever held that slot. One without a
    /// slot renews itself if already held; otherwise it is added, and past the bound on
    /// those it takes the place of the one that would have ended soonest (lowest id on a
    /// tie). Whatever it displaces simply goes: only running out leads to a `then`.
    pub fn apply_condition(&mut self,player:PlayerId,condition:ConditionId,grade:u8) {
        let minutes=u32::from(self.content.conditions[condition.index()].lasts_minutes);
        self.apply_condition_lasting(player,condition,grade,minutes);
    }
    /// Puts a condition on as [`World::apply_condition`] does, to last `minutes` from now
    /// whatever its authored time.
    pub fn apply_condition_lasting(&mut self,player:PlayerId,condition:ConditionId,grade:u8,minutes:u32) {
        if !self.players[player.index()].is_alive() {return;}
        let content=&self.content;
        let def=&content.conditions[condition.index()];
        let fresh=ActiveCondition {kind:condition,grade:if def.graded {grade.clamp(1,5)}else{1},until:SimTime(self.time.0.checked_add(minutes).expect("time fits"))};
        let slot_of=|held:&ActiveCondition|content.conditions[held.kind.index()].slot;
        let held=&mut self.players[player.index()].conditions;
        let place=match def.slot {
            Some(slot)=>held.iter().position(|known|slot_of(known)==Some(slot)),
            None=>held.iter().position(|known|known.kind==condition).or_else(||{
                let loose=||held.iter().enumerate().filter(|(_,known)|slot_of(known).is_none());
                if loose().count()<MAX_UNSLOTTED_CONDITIONS {None}else{loose().min_by_key(|(_,known)|(known.until,known.kind)).map(|(index,_)|index)}
            }),
        };
        let memory_changed=changes_memory(&def.modifiers)||place.is_some_and(|index|changes_memory(&content.conditions[held[index].kind.index()].modifiers));
        let replaced=place.map(|index|held[index].kind);
        match place {Some(index)=>held[index]=fresh,None=>held.push(fresh)}
        if let Some(replaced)=replaced {self.sync_encounter_condition(player,replaced,0);}
        self.sync_encounter_condition(player,condition,fresh.grade);
        if memory_changed {self.trim_beliefs(player);}
        self.tuning_nerve_state(player);
        self.schedule(fresh.until,EventKind::ConditionEnd {player,condition,until:fresh.until});
    }

    /// A scheduled end has come due. It ends the condition it was scheduled for and
    /// nothing else: if that one was replaced or renewed since, this end is stale.
    pub(crate) fn end_condition(&mut self,player:PlayerId,condition:ConditionId,until:SimTime) {
        let held=&mut self.players[player.index()].conditions;
        let Some(index)=held.iter().position(|known|known.kind==condition&&known.until==until) else {return;};
        held.remove(index);
        self.sync_encounter_condition(player,condition,0);
        self.tuning_nerve_state(player);
        // A bleed or an infection that has run its time has its own say in what follows.
        let memory_changed=changes_memory(&self.content.conditions[condition.index()].modifiers);
        if self.ran_its_course(player,condition) {if memory_changed {self.trim_beliefs(player);}return;}
        if let Some(next)=self.content.conditions[condition.index()].then {self.apply_condition(player,next,1);}
        if memory_changed {self.trim_beliefs(player);}
    }
    /// Takes a condition off someone before its time. The end scheduled for it finds
    /// nothing to end, and nothing follows it. Says whether it was held.
    pub(crate) fn lift_condition(&mut self,player:PlayerId,condition:ConditionId)->bool {
        let held=&mut self.players[player.index()].conditions;
        let Some(index)=held.iter().position(|known|known.kind==condition) else {return false;};
        held.remove(index);
        self.sync_encounter_condition(player,condition,0);
        self.tuning_nerve_state(player);
        if changes_memory(&self.content.conditions[condition.index()].modifiers) {self.trim_beliefs(player);}
        true
    }

    /// How far `habit` has hold of this person, 0..=1000.
    pub fn habit_level(&self,player:PlayerId,habit:HabitId)->u16 {
        self.players[player.index()].habits.iter().find(|known|known.kind==habit).map_or(0,|known|known.level)
    }

    /// The person gives in to `habit` once, today. A person carries only so many habits:
    /// one more takes the place of the one with the least hold (lowest id on a tie).
    pub fn use_habit(&mut self,player:PlayerId,habit:HabitId) {
        let gain=mul_div(i64::from(self.content.habits[habit.index()].gain_per_use),self.rate(player,Stat::HabitGain(habit)),1000);
        let today=self.time.day();
        let habits=&mut self.players[player.index()].habits;
        let at=match habits.binary_search_by_key(&habit,|known|known.kind) {
            Ok(at)=>at,
            Err(_)=>{
                if habits.len()>=MAX_HABITS {
                    let least=habits.iter().enumerate().min_by_key(|(_,known)|(known.level,known.kind)).map(|(index,_)|index).expect("a full list has a least");
                    habits.remove(least);
                }
                let at=habits.partition_point(|known|known.kind<habit);
                habits.insert(at,HabitState {kind:habit,level:0,last_use_day:today});
                at
            }
        };
        habits[at].level=u16::try_from((i64::from(habits[at].level)+gain).min(1000)).expect("a habit level fits");
        habits[at].last_use_day=today;
    }

    /// A day has turned for every habit of the living: its hold eases; after enough days
    /// without, it lifts; and while it still has hold of someone who went without all of
    /// the day just ended, going without is felt.
    pub(crate) fn habits_day(&mut self) {
        let today=self.time.day();
        for raw in 0..self.players.len() {
            if self.players[raw].habits.is_empty()||!self.players[raw].is_alive() {continue;}
            let id=self.players[raw].id;
            let mut missed=Vec::new();
            let content=&self.content;
            self.players[raw].habits.retain_mut(|known|{
                let def=&content.habits[known.kind.index()];
                known.level=known.level.saturating_sub(def.fade_per_day);
                let dry=today.saturating_sub(known.last_use_day);
                if dry>=u32::from(def.dry_days_to_clear) {return false;}
                if known.level>=def.dependence_at&&dry>=content.world_physics.withdrawal_hold_after_days {missed.push(def.without);}
                true
            });
            for condition in missed {self.apply_condition(id,condition,1);}
        }
    }

    // Scheduled ends arrive sorted by the full player, condition and expiry key.
    pub(crate) fn validate_conditions(&self,p:&Player,ends:&[(PlayerId,ConditionId,SimTime)])->Result<(),String> {
        let slot_of=|held:&ActiveCondition|self.content.conditions[held.kind.index()].slot;
        if p.conditions.len()>MAX_CONDITIONS||p.conditions.iter().any(|held|held.kind.index()>=self.content.conditions.len()) {return Err("condition bound or identity violated".into());}
        if p.conditions.iter().any(|held|!(1..=5).contains(&held.grade)||(held.grade!=1&&!self.content.conditions[held.kind.index()].graded)) {return Err("condition grade violated".into());}
        for (index,held) in p.conditions.iter().enumerate() {
            let clash=|other:&ActiveCondition|other.kind==held.kind||slot_of(held).is_some()&&slot_of(other)==slot_of(held);
            if p.conditions[..index].iter().any(clash) {return Err("two conditions share a slot or a kind".into());}
            // Each is held until an end that is still to come, and that end is scheduled.
            if held.until<self.time||ends.binary_search(&(p.id,held.kind,held.until)).is_err() {return Err("a held condition has no end scheduled".into());}
        }
        if p.conditions.iter().filter(|held|slot_of(held).is_none()).count()>MAX_UNSLOTTED_CONDITIONS {return Err("unslotted condition bound violated".into());}
        if p.habits.len()>MAX_HABITS||p.habits.windows(2).any(|pair|pair[0].kind>=pair[1].kind)||p.habits.iter().any(|known|known.kind.index()>=self.content.habits.len()||known.level>1000||known.last_use_day>self.time.day()) {return Err("habit bound, order or identity violated".into());}
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use a2_content::stats::ModifierDef;
    use super::*;
    use a2_content::stats::{ConditionSlot,FightAttribute,ModifierKind};
    use a2_content::{ConditionDef,HabitDef,VerbDef,VerbKind};
    use a2_protocol::{Action,Turn};

    const FED:ConditionId=ConditionId(0);
    const PECKISH:ConditionId=ConditionId(1);
    const HUNGRY:ConditionId=ConditionId(2);
    const TIPSY:ConditionId=ConditionId(3);
    const CRAVING:ConditionId=ConditionId(4);
    /// The first of five conditions that hold no slot.
    const LOOSE:u16=5;
    const ALE:HabitId=HabitId(0);
    const P:PlayerId=PlayerId(0);

    fn modifier(stat:Stat,kind:ModifierKind,amount:i16,per_level:bool)->ModifierDef {ModifierDef {stat,kind,amount,per_level}}
    fn condition(content:&mut Content,name:&str,slot:Option<ConditionSlot>,lasts_minutes:u16,graded:bool,modifiers:Vec<ModifierDef>,then:Option<ConditionId>)->ConditionId {
        let id=ConditionId(u16::try_from(content.conditions.len()).unwrap());
        content.conditions.push(ConditionDef {id,name:name.into(),title:name.into(),slot,describe:name.into(),lasts_minutes,graded,modifiers,in_a_fight:None,then});
        id
    }
    /// The shared fixture with a meal chain, a drink, a craving, five loose conditions and a habit.
    fn content()->Content {
        let mut content=crate::tests::fixture();
        condition(&mut content,"fed",Some(ConditionSlot::Meal),600,true,vec![modifier(Stat::FatigueRate,ModifierKind::Scale,-15,true),modifier(Stat::HpRecovery,ModifierKind::Scale,15,true)],Some(PECKISH));
        condition(&mut content,"peckish",Some(ConditionSlot::Meal),240,false,vec![modifier(Stat::FatigueRate,ModifierKind::Scale,10,false)],Some(HUNGRY));
        condition(&mut content,"hungry",Some(ConditionSlot::Meal),1440,false,vec![modifier(Stat::FatigueRate,ModifierKind::Scale,30,false),modifier(Stat::RestRate,ModifierKind::Scale,-200,false)],None);
        condition(&mut content,"tipsy",Some(ConditionSlot::Drink),180,false,vec![modifier(Stat::HabitGain(ALE),ModifierKind::Scale,500,false)],None);
        condition(&mut content,"craving",Some(ConditionSlot::Mood),360,false,Vec::new(),None);
        for index in 0..5 {condition(&mut content,&format!("loose-{index}"),None,100+index*10,true,Vec::new(),None);}
        content.habits.push(HabitDef {id:ALE,name:"ale".into(),title:"Ale".into(),describe:"ale".into(),gain_per_use:300,fade_per_day:10,tolerance_at:400,dependence_at:700,without:CRAVING,dry_days_to_clear:5});
        content.tuning.travel_fatigue=300;
        content
    }
    /// A world with nothing scheduled, so the only events are the ones a test causes.
    fn world()->World {let mut world=World::new(&content(),&a2_battle::BattlePack::default(),7);world.queue.clear();world}
    fn held(world:&World)->Vec<(ConditionId,u8,u32)> {world.players[0].conditions.iter().map(|held|(held.kind,held.grade,held.until.0)).collect()}
    fn ends(world:&World)->Vec<(u32,ConditionId)> {world.queue.iter().filter_map(|(&(time,_),event)|match event {EventKind::ConditionEnd {condition,..}=>Some((time.0,*condition)),_=>None}).collect()}

    fn raw_player_stat(content:&Content,player:&Player,stat:Stat,base:i32)->i32 {
        a2_model::reckon::nerve_stat_of(content,player.sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).chain(&player.whimsy.ways).copied(),player.conditions.iter().map(|held|(held.kind,held.grade)),player.nerve.stress,stat,base)
    }

    fn stat_world()->(World,[TraitId;5]) {
        let mut world=world();
        let content=std::sync::Arc::make_mut(&mut world.content);
        let first=u16::try_from(content.traits.len()).unwrap();
        let ids=std::array::from_fn(|index|TraitId(first+u16::try_from(index).unwrap()));
        for (index,id) in ids.into_iter().enumerate() {content.traits.push(a2_content::TraitDef::axis(id,&format!("stat-source-{index}")));}
        let stats=[Stat::Steadiness,Stat::HpRecovery,Stat::DutyWeight,Stat::StressGain,Stat::StressGainFrom(StressCauseId(0)),Stat::WarmthGain,Stat::Fight(FightAttribute::Will),Stat::Speed(SkillId(0))];
        for stat in stats {
            content.traits[ids[0].index()].modifiers.extend([modifier(stat,ModifierKind::Flat,-3,true),modifier(stat,ModifierKind::Scale,125,false)]);
            content.traits[ids[1].index()].modifiers.extend([modifier(stat,ModifierKind::Flat,4,false),modifier(stat,ModifierKind::Scale,-39,true)]);
            content.conditions[FED.index()].modifiers.extend([modifier(stat,ModifierKind::Flat,2,true),modifier(stat,ModifierKind::Scale,-63,true)]);
        }
        content.traits[ids[2].index()].modifiers.push(modifier(Stat::Steadiness,ModifierKind::Flat,0,true));
        content.traits[ids[4].index()].modifiers.push(modifier(Stat::Haggle,ModifierKind::Flat,2,true));
        content.nerve.levels=[80,20,100,20,0].into_iter().enumerate().map(|(index,at)|a2_content::NerveLevelDef {at,title:String::new(),modifiers:stats.into_iter().flat_map(|stat|[modifier(stat,ModifierKind::Flat,index as i16-2,false),modifier(stat,ModifierKind::Scale,75-index as i16*40,false)]).collect()}).collect();
        content.nerve_entries.push(a2_content::NerveEntryDef {persistent:false,id:NerveEntryId(u16::try_from(content.nerve_entries.len()).unwrap()),fight:None,name:"stat-cold".into(),title:String::new(),level:5,held:false,weight:1,need:a2_content::NerveNeed::Any,effect:a2_content::NerveEffect::Cold,mark:ids[3],amount:0,days:0,relation:None,leans:Vec::new()});
        content.nerve.gain_share=a2_base::Permille::new(375);
        content.resolve_runtime().unwrap();
        let player=&mut world.players[P.index()];
        player.sheet.traits=vec![(ids[0],1),(ids[4],255)];
        player.nerve.leisure.lifestyle=vec![(ids[1],1),(ids[3],0)];
        player.whimsy.ways=vec![(ids[2],255)];
        player.conditions=vec![ActiveCondition {kind:FED,grade:1,until:SimTime(0)},ActiveCondition {kind:PECKISH,grade:255,until:SimTime(0)}];
        (world,ids)
    }

    #[test]
    fn native_stat_matches_live_model_reads_for_every_personal_source() {
        let (mut world,_)=stat_world();
        let stats=[Stat::Steadiness,Stat::HpRecovery,Stat::DutyWeight,Stat::StressGain,Stat::StressGainFrom(StressCauseId(0)),Stat::WarmthGain,Stat::Fight(FightAttribute::Will),Stat::Speed(SkillId(0)),Stat::Haggle,Stat::Carry];
        for level in [0,1,5,255] {for grade in [0,1,5,255] {
            let player=&mut world.players[P.index()];
            player.sheet.traits[0].1=level;player.nerve.leisure.lifestyle[0].1=grade;player.conditions[0].grade=grade;
            for stress in [0,1,19,20,39,40,79,80,99,100,101,u16::MAX] {
                player.nerve.stress=stress;
                for stat in stats {for base in [-13,-1,0,1,20,40,80,100,1000] {
                    assert_eq!(player_stat(&world.content,player,stat,base),raw_player_stat(&world.content,player,stat,base),"stat={stat:?} base={base} stress={stress} level={level} grade={grade}");
                }}
            }
        }}
        std::sync::Arc::make_mut(&mut world.content).nerve.levels.clear();
        assert_eq!(world.stat(P,Stat::Carry,i32::MAX),i32::MAX);
        assert_eq!(world.stat(P,Stat::Carry,i32::MIN),i32::MIN);
    }

    fn checked_stat(read:impl FnOnce()->i32)->Result<i32,String> {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)).map_err(|panic|panic.downcast_ref::<String>().cloned().or_else(||panic.downcast_ref::<&str>().map(|message|(*message).to_owned())).expect("stat panic carries a message"))
    }

    #[test]
    fn native_stat_preserves_lazy_threshold_and_early_return_failures() {
        let (mut world,ids)=stat_world();
        let check=|world:&World,stat,base,expected:Option<i32>| {
            let player=&world.players[P.index()];
            let actual=checked_stat(||player_stat(&world.content,player,stat,base));
            assert_eq!(actual,checked_stat(||raw_player_stat(&world.content,player,stat,base)));
            match expected {Some(value)=>assert_eq!(actual,Ok(value)),None=>assert!(actual.is_err())}
        };
        let overflowing=|stat|vec![modifier(stat,ModifierKind::Flat,i16::MAX,true),modifier(stat,ModifierKind::Scale,i16::MAX,true)];
        let content=std::sync::Arc::make_mut(&mut world.content);
        for trait_def in &mut content.traits {trait_def.modifiers.clear();}
        for condition in &mut content.conditions {condition.modifiers.clear();}
        content.traits[ids[0].index()].modifiers=overflowing(Stat::Steadiness);
        content.resolve_runtime().unwrap();
        world.players[P.index()].sheet.traits[0].1=255;world.players[P.index()].nerve.stress=100;
        check(&world,Stat::WarmthGain,1000,Some(0));
        check(&world,Stat::HpRecovery,1000,None);
        std::sync::Arc::make_mut(&mut world.content).nerve.levels.clear();
        check(&world,Stat::HpRecovery,1000,Some(1000));
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.traits[ids[0].index()].modifiers=overflowing(Stat::WarmthGain);
        content.resolve_runtime().unwrap();
        check(&world,Stat::WarmthGain,1000,None);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.traits[ids[0].index()].modifiers=overflowing(Stat::DutyWeight);
        content.nerve.levels=[20,40].into_iter().map(|at|a2_content::NerveLevelDef {at,title:String::new(),modifiers:Vec::new()}).collect();
        content.resolve_runtime().unwrap();
        world.players[P.index()].nerve.stress=39;
        check(&world,Stat::DutyWeight,i32::MAX,Some(i32::MAX));
        world.players[P.index()].nerve.stress=40;
        check(&world,Stat::DutyWeight,i32::MAX,None);
    }

    #[test]
    fn memory_is_trimmed_when_a_condition_expires_is_lifted_or_replaced() {
        for loss in 0..4 {
            let mut content=content();content.tuning.belief_limit=4;content.tuning.belief_capacity_step=4;
            content.facts.push(a2_content::FactKindDef {id:FactKindId(0),name:"remembered-place".into(),args:vec![a2_content::FactType::Location],value:a2_content::FactType::Bool,secrecy:a2_base::Permille::ZERO,news:a2_base::Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:128});
            let focus=condition(&mut content,"focus",Some(ConditionSlot::Mood),60,false,vec![modifier(Stat::BeliefCapacity,ModifierKind::Flat,1,false)],None);
            let replacement=condition(&mut content,"ordinary-mood",Some(ConditionSlot::Mood),60,false,Vec::new(),None);
            let distraction=condition(&mut content,"distraction",Some(ConditionSlot::Drink),60,false,vec![modifier(Stat::BeliefCapacity,ModifierKind::Flat,-1,false)],None);
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
            world.apply_condition(P,focus,1);assert_eq!(world.belief_limit(P),8);
            world.players[0].beliefs=(0..8).map(|a|Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind:FactKindId(0),a,b:0},value:1,confidence:a2_base::Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false}).collect();
            match loss {
                0=>world.run_until(SimTime(60)),
                1=>{assert!(world.lift_condition(P,focus));},
                2=>world.apply_condition(P,replacement,1),
                3=>world.apply_condition(P,distraction,1),
                _=>unreachable!(),
            }
            assert_eq!(world.belief_limit(P),4);
            assert_eq!(world.players[0].beliefs.iter().map(|belief|belief.key.a).collect::<Vec<_>>(),vec![4,5,6,7],"condition loss {loss}");
        }
    }

    #[test]
    fn a_condition_scales_the_fatigue_gained_by_its_authored_share() {
        let mut world=world();
        world.fatigue(P,60,200);assert_eq!(world.players[0].body.fatigue,200,"nothing held: the tuning number");
        world.players[0].body.fatigue=0;world.apply_condition(P,FED,2);
        assert_eq!(world.stat(P,Stat::FatigueRate,1000),970);
        world.fatigue(P,60,200);assert_eq!(world.players[0].body.fatigue,194);
        world.players[0].body.fatigue=0;world.apply_condition(P,HUNGRY,1);
        world.fatigue(P,60,200);assert_eq!(world.players[0].body.fatigue,206);
        // One division for the time and the share together: nothing is lost to rounding twice.
        world.players[0].body.fatigue=0;world.fatigue(P,7,100);assert_eq!(world.players[0].body.fatigue,12);
        // The other person holds nothing and tires as before.
        world.fatigue(PlayerId(1),60,200);assert_eq!(world.players[1].body.fatigue,200);
    }

    #[test]
    fn travel_and_rest_read_a_persons_rates_through_the_ordinary_verbs() {
        let run=|condition:Option<(ConditionId,u8)>|{
            let mut content=content();
            content.verbs.push(VerbDef {id:VerbId(0),name:"rest".into(),kind:VerbKind::Action,resolver:"rest".into(),describe:"Rest".into(),min_minutes:60,max_minutes:360,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
            if let Some((condition,grade))=condition {world.apply_condition(P,condition,grade);}
            // Straight to the end of each episode: nobody decides anything in between.
            let act=|world:&mut World,action:Action|{
                let report=world.apply(P,Turn {acts:Vec::new(),action});assert_eq!((report.act_failures.len(),report.action_failure),(0,None));
                world.time=world.players[0].activity.as_ref().expect("the action began").ends;world.complete_episode(P);
            };
            act(&mut world,Action::Travel {to:LocationId(1)});
            let walked=world.players[0].body.fatigue;
            act(&mut world,Action::Travel {to:LocationId(0)});
            world.players[0].body.fatigue=600;world.players[0].body.hp=10;
            act(&mut world,Action::Rest {hours:1});
            assert_eq!(world.time,SimTime(100));
            (walked,world.players[0].body.fatigue,world.players[0].body.hp)
        };
        // 20 minutes at 300 an hour; an hour's rest gives back 150 fatigue and a sixth of 240 hit points.
        assert_eq!(run(None),(100,450,50));
        assert_eq!(run(Some((FED,4))),(94,450,52),"well fed: tires 6% slower and heals 6% faster");
        assert_eq!(run(Some((HUNGRY,1))),(103,480,50),"hungry: tires faster and rests a fifth worse");
    }

    #[test]
    fn a_slot_holds_one_condition_and_the_newcomer_takes_its_place() {
        let mut world=world();
        world.apply_condition(P,FED,3);world.apply_condition(P,TIPSY,1);
        assert_eq!(held(&world),[(FED,3,600),(TIPSY,1,180)]);
        world.time=SimTime(50);world.apply_condition(P,HUNGRY,4);
        assert_eq!(held(&world),[(HUNGRY,1,1490),(TIPSY,1,180)],"the meal slot changed hands in place; an ungraded condition is grade 1 whatever was asked");
        assert_eq!(world.stat(P,Stat::FatigueRate,1000),1030,"what was displaced modifies nothing");
        world.validate_invariants().unwrap();
        // The displaced meal's end comes and goes without touching its successor or starting its chain.
        world.run_until(SimTime(600));
        assert_eq!(held(&world),[(HUNGRY,1,1490)]);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_grade_is_held_within_one_to_five() {
        let mut world=world();
        world.apply_condition(P,FED,0);assert_eq!(held(&world),[(FED,1,600)]);
        world.apply_condition(P,FED,9);assert_eq!(held(&world),[(FED,5,600)]);
        assert_eq!(world.stat(P,Stat::FatigueRate,1000),925);
    }

    #[test]
    fn an_unslotted_condition_renews_itself_and_a_fourth_displaces_the_soonest_to_end() {
        let mut world=world();let loose=|index:u16|ConditionId(LOOSE+index);
        world.apply_condition(P,loose(2),1);world.apply_condition(P,loose(0),2);
        assert_eq!(held(&world),[(loose(2),1,120),(loose(0),2,100)]);
        world.time=SimTime(40);world.apply_condition(P,loose(0),5);
        assert_eq!(held(&world),[(loose(2),1,120),(loose(0),5,140)],"held again: a new grade and a new end, one entry");
        world.apply_condition(P,loose(4),1);
        assert_eq!(held(&world),[(loose(2),1,120),(loose(0),5,140),(loose(4),1,180)]);
        world.apply_condition(P,loose(1),1);
        assert_eq!(held(&world),[(loose(1),1,150),(loose(0),5,140),(loose(4),1,180)],"three is the bound: the one ending soonest gave way");
        // On a tie for soonest, the lower id goes.
        let mut world=World::new(&content(),&a2_battle::BattlePack::default(),7);world.queue.clear();
        world.apply_condition(P,loose(3),1);world.time=SimTime(10);world.apply_condition(P,loose(2),1);world.time=SimTime(15);world.apply_condition(P,loose(4),1);
        assert_eq!(held(&world),[(loose(3),1,130),(loose(2),1,130),(loose(4),1,155)]);
        world.apply_condition(P,loose(0),1);
        assert_eq!(held(&world),[(loose(3),1,130),(loose(0),1,115),(loose(4),1,155)]);
        // Slots are apart from the bound: all five and three loose make the eight a person can hold.
        world.apply_condition(P,FED,1);world.apply_condition(P,TIPSY,1);world.apply_condition(P,CRAVING,1);
        assert_eq!(world.players[0].conditions.len(),6);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_condition_ends_at_its_minute_and_not_before_and_a_chain_runs_by_events_alone() {
        let mut world=world();
        world.apply_condition(P,FED,2);
        assert_eq!(ends(&world),[(600,FED)],"one end, scheduled when it was taken on");
        world.run_until(SimTime(599));assert_eq!(held(&world),[(FED,2,600)]);
        world.run_until(SimTime(600));assert_eq!(held(&world),[(PECKISH,1,840)],"what it becomes starts where it stopped, at grade 1");
        assert_eq!(ends(&world),[(840,PECKISH)]);
        world.run_until(SimTime(839));assert_eq!(held(&world),[(PECKISH,1,840)]);
        world.run_until(SimTime(840));assert_eq!(held(&world),[(HUNGRY,1,2280)]);
        world.run_until(SimTime(2279));assert_eq!(held(&world),[(HUNGRY,1,2280)]);
        world.validate_invariants().unwrap();
        world.run_until(SimTime(2280));assert!(held(&world).is_empty());assert!(world.queue.is_empty(),"the chain is over and nothing is left scheduled");
    }

    #[test]
    fn the_shipped_meal_chain_runs_from_well_fed_to_hungry_and_stops() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        // Nobody arrives fed here: the meal whose chain is followed is the one given below.
        let mut content=a2_cardinal::compile(&directory).unwrap();content.fare=None;
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        let named=|name:&str|content.conditions.iter().find(|condition|condition.name==name).unwrap();
        let (fed,peckish,hungry)=(named("well-fed"),named("peckish"),named("hungry"));
        // Whatever this person's sheet does to how they tire, the meal's share is added to it.
        let own=world.stat(P,Stat::FatigueRate,1000);
        world.apply_condition(P,fed.id,3);
        let mut now=u32::from(fed.lasts_minutes);
        assert_eq!(world.stat(P,Stat::FatigueRate,1000),own-45);
        world.run_until(SimTime(now));assert_eq!(held(&world),[(peckish.id,1,now+u32::from(peckish.lasts_minutes))]);
        now+=u32::from(peckish.lasts_minutes);
        world.run_until(SimTime(now));assert_eq!(held(&world),[(hungry.id,1,now+u32::from(hungry.lasts_minutes))]);
        assert_eq!(world.stat(P,Stat::FatigueRate,1000),own+30);
        world.run_until(SimTime(now+u32::from(hungry.lasts_minutes)));
        assert!(held(&world).is_empty()&&world.queue.is_empty());
    }

    #[test]
    fn a_stale_end_does_nothing() {
        let mut world=world();
        world.apply_condition(P,FED,2);
        world.time=SimTime(100);world.apply_condition(P,FED,2);
        assert_eq!(ends(&world),[(600,FED),(700,FED)]);
        world.run_until(SimTime(650));
        assert_eq!(held(&world),[(FED,2,700)],"the first end named a minute this meal no longer ends at");
        // An end for something not held at all, and one for the right kind at the wrong minute.
        world.schedule(SimTime(660),EventKind::ConditionEnd {player:P,condition:TIPSY,until:SimTime(660)});
        world.schedule(SimTime(660),EventKind::ConditionEnd {player:P,condition:FED,until:SimTime(660)});
        world.run_until(SimTime(699));assert_eq!(held(&world),[(FED,2,700)]);
        world.run_until(SimTime(700));assert_eq!(held(&world),[(PECKISH,1,940)],"the end it was renewed to is the one that counts, once");
        // Taken on twice in one minute: two ends for the same minute, one condition to end.
        let mut world=World::new(&content(),&a2_battle::BattlePack::default(),7);world.queue.clear();
        world.apply_condition(P,FED,1);world.apply_condition(P,FED,1);
        world.run_until(SimTime(600));assert_eq!(held(&world),[(PECKISH,1,840)]);assert_eq!(ends(&world),[(840,PECKISH)]);
    }

    #[test]
    fn the_dead_take_on_nothing_and_what_they_held_ends_without_a_successor() {
        let mut world=world();
        world.apply_condition(P,FED,1);
        world.players[0].life=Life::Dead {at:SimTime(5),event:EventId(0)};world.players[0].body.hp=0;
        world.apply_condition(P,TIPSY,1);assert_eq!(held(&world),[(FED,1,600)]);
        world.run_until(SimTime(600));assert!(held(&world).is_empty()&&ends(&world).is_empty());
    }

    #[test]
    fn a_snapshot_taken_mid_condition_restores_to_the_same_world_and_the_end_still_comes() {
        let content=content();let battle=a2_battle::BattlePack::default();
        let mut world=World::new(&content,&battle,7);world.queue.clear();
        world.apply_condition(P,FED,4);world.use_habit(P,ALE);
        world.run_until(SimTime(300));
        let mut restored=World::restore(&content,&battle,&world.snapshot()).unwrap();
        assert_eq!(restored.hash(),world.hash());
        assert_eq!(held(&restored),[(FED,4,600)]);assert_eq!(restored.habit_level(P,ALE),300);
        for world in [&mut world,&mut restored] {world.run_until(SimTime(600));assert_eq!(held(world),[(PECKISH,1,840)]);}
        assert_eq!(restored.hash(),world.hash());
    }

    #[test]
    fn packed_withdrawal_onset_controls_the_craving_condition() {
        for (onset,expected) in [(2,false),(1,true),(3,false)] {
            let mut world=world();std::sync::Arc::make_mut(&mut world.content).world_physics.withdrawal_hold_after_days=onset;
            world.players[0].habits.push(HabitState {kind:ALE,level:900,last_use_day:0});
            world.time=SimTime(1440);world.habits_day();
            assert_eq!(world.players[0].conditions.iter().any(|held|held.kind==CRAVING),expected);
            if expected {assert_eq!(held(&world),[(CRAVING,1,1800)]);}
        }
    }

    #[test]
    fn a_habit_grows_with_use_fades_by_the_day_and_lifts_after_enough_days_without() {
        let mut world=world();
        assert_eq!(world.habit_level(P,ALE),0);
        world.use_habit(P,ALE);assert_eq!(world.habit_level(P,ALE),300);
        world.apply_condition(P,TIPSY,1);world.use_habit(P,ALE);
        assert_eq!(world.habit_level(P,ALE),750,"what raises the gain raises it by its share");
        world.use_habit(P,ALE);world.use_habit(P,ALE);assert_eq!(world.habit_level(P,ALE),1000,"a level tops out");
        assert_eq!(world.players[0].habits,[HabitState {kind:ALE,level:1000,last_use_day:0}]);
        world.validate_invariants().unwrap();
        // Day 1 begins at minute 360. Used on the day just ended: the hold eases and nothing is missed.
        world.schedule(SimTime(360),EventKind::DayStart);
        world.run_until(SimTime(360));
        assert_eq!((world.time.day(),world.habit_level(P,ALE)),(1,990));assert!(held(&world).is_empty());
        // A whole day without: the next morning it is felt.
        world.run_until(SimTime(360+1440));
        assert_eq!(world.habit_level(P,ALE),980);assert_eq!(held(&world),[(CRAVING,1,360+1440+360)]);
        // Giving in settles the next morning; the craving already begun runs its own time.
        world.use_habit(P,ALE);assert_eq!(world.players[0].habits[0].last_use_day,2);
        world.run_until(SimTime(360+2*1440));
        assert_eq!(world.habit_level(P,ALE),990);assert!(held(&world).is_empty());
        // Below dependence, going without is not felt at all.
        world.players[0].habits[0].level=600;
        world.run_until(SimTime(360+4*1440));
        assert_eq!(world.habit_level(P,ALE),580);assert!(held(&world).is_empty());
        // Five dry days after the last use on day 2, it has lifted.
        world.run_until(SimTime(360+5*1440));assert_eq!(world.players[0].habits.len(),1);
        world.run_until(SimTime(360+6*1440));assert!(world.players[0].habits.is_empty());assert_eq!(world.habit_level(P,ALE),0);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_fifth_habit_takes_the_place_of_the_one_with_the_least_hold() {
        let mut content=content();
        for index in 1..5 {content.habits.push(HabitDef {id:HabitId(index),gain_per_use:100*index,..content.habits[0].clone()});}
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        for index in [3,1,4,2] {world.use_habit(P,HabitId(index));}
        assert_eq!(world.players[0].habits.iter().map(|known|(known.kind.0,known.level)).collect::<Vec<_>>(),[(1,100),(2,200),(3,300),(4,400)],"kept in id order");
        world.use_habit(P,ALE);
        assert_eq!(world.players[0].habits.iter().map(|known|(known.kind.0,known.level)).collect::<Vec<_>>(),[(0,300),(2,200),(3,300),(4,400)]);
        world.validate_invariants().unwrap();
    }

    #[test]
    fn invariants_refuse_what_a_person_cannot_hold() {
        let refused=|change:&dyn Fn(&mut World)|{let mut world=world();world.apply_condition(P,FED,2);world.use_habit(P,ALE);world.validate_invariants().unwrap();change(&mut world);world.validate_invariants().unwrap_err()};
        let extra=|world:&mut World,kind:ConditionId|{world.players[0].conditions.push(ActiveCondition {kind,grade:1,until:SimTime(50)});world.schedule(SimTime(50),EventKind::ConditionEnd {player:P,condition:kind,until:SimTime(50)});};
        assert_eq!(refused(&|world|extra(world,HUNGRY)),"two conditions share a slot or a kind");
        assert_eq!(refused(&|world|extra(world,FED)),"two conditions share a slot or a kind");
        assert_eq!(refused(&|world|for index in 0..4 {extra(world,ConditionId(LOOSE+index));}),"unslotted condition bound violated");
        assert_eq!(refused(&|world|{for index in 0..5 {extra(world,ConditionId(LOOSE+index));}for kind in [TIPSY,CRAVING,TIPSY,CRAVING,TIPSY] {extra(world,kind);}}),"condition bound or identity violated","an eleventh");
        assert_eq!(refused(&|world|extra(world,ConditionId(99))),"condition bound or identity violated");
        assert_eq!(refused(&|world|world.players[0].conditions[0].grade=6),"condition grade violated");
        assert_eq!(refused(&|world|world.players[0].conditions[0].grade=0),"condition grade violated");
        assert_eq!(refused(&|world|{extra(world,TIPSY);world.players[0].conditions[1].grade=2;}),"condition grade violated","an ungraded condition has no grade but 1");
        assert_eq!(refused(&|world|world.players[0].conditions[0].until=SimTime(601)),"a held condition has no end scheduled");
        assert_eq!(refused(&|world|world.queue.clear()),"a held condition has no end scheduled");
        assert_eq!(refused(&|world|world.players[0].habits[0].level=1001),"habit bound, order or identity violated");
        assert_eq!(refused(&|world|world.players[0].habits.push(HabitState {kind:ALE,level:1,last_use_day:0})),"habit bound, order or identity violated");
        assert_eq!(refused(&|world|world.players[0].habits[0].kind=HabitId(9)),"habit bound, order or identity violated");
        assert_eq!(refused(&|world|world.players[0].habits[0].last_use_day=1),"habit bound, order or identity violated");
    }

    #[test]
    fn a_persons_pace_shortens_or_lengthens_work_and_never_to_nothing() {
        use a2_content::LocationKind;
        let mut content=content();
        let quick=condition(&mut content,"quick",None,60,false,vec![modifier(Stat::Speed(SkillId(2)),ModifierKind::Scale,20,false)],None);
        let slow=condition(&mut content,"slow",None,60,false,vec![modifier(Stat::Speed(SkillId(2)),ModifierKind::Scale,-20,false)],None);
        let stopped=condition(&mut content,"stopped",None,60,false,vec![modifier(Stat::Speed(SkillId(2)),ModifierKind::Scale,-1000,false)],None);
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        assert_eq!(world.paced_minutes(P,SkillName::Searching,120),120);
        world.apply_condition(P,quick,1);assert_eq!(world.paced_minutes(P,SkillName::Searching,120),118);
        assert_eq!(world.paced_minutes(P,SkillName::Smithing,120),120,"speed is of one skill");
        world.apply_condition(P,slow,1);assert_eq!(world.paced_minutes(P,SkillName::Searching,120),120,"the two cancel");
        world.players[0].conditions.remove(0);assert_eq!(world.paced_minutes(P,SkillName::Searching,120),123);
        world.apply_condition(P,stopped,1);assert_eq!(world.paced_minutes(P,SkillName::Searching,120),120_000);
        // Exploring takes the explorer's own time. The verb's bounds are on the work, so a
        // pace on either side of them is still allowed.
        let explore=|kind,held:Option<ConditionId>|{
            let mut content=content.clone();content.tuning.explore_minutes=120;content.tuning.dungeon_explore_minutes=60;content.locations[1].kind=kind;
            content.verbs.push(VerbDef {id:VerbId(0),name:"explore".into(),kind:VerbKind::Action,resolver:"explore".into(),describe:"Explore".into(),min_minutes:60,max_minutes:120,fatigue_per_hour:0,learns:Vec::new(),chronicles:Vec::new()});
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();world.players[0].body.location=LocationId(1);
            if let Some(held)=held {world.apply_condition(P,held,1);}
            let report=world.apply(P,Turn {acts:Vec::new(),action:Action::Explore});assert_eq!((report.act_failures.len(),report.action_failure),(0,None));
            world.players[0].activity.as_ref().unwrap().ends.0
        };
        assert_eq!((explore(LocationKind::Field,None),explore(LocationKind::Field,Some(quick)),explore(LocationKind::Field,Some(slow))),(120,118,123));
        assert_eq!((explore(LocationKind::Labyrinth,None),explore(LocationKind::Labyrinth,Some(quick)),explore(LocationKind::Labyrinth,Some(slow))),(60,59,62));
    }

    #[test]
    fn warmth_gained_is_scaled_and_warmth_lost_is_not() {
        use a2_content::runtime::RelRuleName;
        let mut content=content();
        let cold=condition(&mut content,"cold",None,60,false,vec![modifier(Stat::WarmthGain,ModifierKind::Scale,-200,false)],None);
        let affinity=|world:&World|world.players[0].relations.iter().find(|edge|edge.to==PlayerId(1)).unwrap().affinity.get();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),7);world.queue.clear();
        world.relation_effect(P,PlayerId(1),RelRuleName::Conversation,EventId(0),None);assert_eq!(affinity(&world),10);
        world.apply_condition(P,cold,1);
        world.relation_effect(P,PlayerId(1),RelRuleName::Conversation,EventId(0),None);assert_eq!(affinity(&world),18);
        // It is the one whose edge it is that warms, not the one warmed to.
        world.relation_effect(PlayerId(1),P,RelRuleName::Conversation,EventId(0),None);
        assert_eq!(world.players[1].relations[0].affinity.get(),10);
        std::sync::Arc::make_mut(&mut world.content).rel_rules[0].affinity= -10;
        world.relation_effect(P,PlayerId(1),RelRuleName::Conversation,EventId(0),None);assert_eq!(affinity(&world),8);
    }

    #[test]
    fn a_condition_moves_a_fight_attribute_and_one_with_a_status_walks_into_the_fight_with_it() {
        use crate::combat::tests::{battle_pack,fixture_content,world_of};
        use a2_battle::{ActorId,EventKind as Fought,Recorder};
        let mut content=fixture_content(1);
        let steeled=condition(&mut content,"steeled",None,600,true,vec![modifier(Stat::Fight(FightAttribute::Will),ModifierKind::Flat,1,true),modifier(Stat::Fight(FightAttribute::Agility),ModifierKind::Flat,-1,false)],None);
        // Named as the battle pack's statuses say they mirror.
        let rough=condition(&mut content,"slept-rough",Some(ConditionSlot::Sleep),720,false,Vec::new(),None);
        let hungry=condition(&mut content,"hungry",Some(ConditionSlot::Meal),1440,true,Vec::new(),None);
        let plain=condition(&mut content,"plain",None,600,false,Vec::new(),None);
        let mut world=world_of(&content);world.queue.clear();
        let pack=battle_pack();
        let attribute=|name:&str|a2_battle::AttributeId(u8::try_from(pack.attributes.iter().position(|known|known==name).unwrap()).unwrap());
        let status=|name:&str|a2_battle::StatusId(u16::try_from(pack.statuses.iter().position(|known|known.name==name).unwrap()).unwrap());
        let before=world.combatant(P,ActorId(0),false,&[]);
        assert!(before.start_statuses.is_empty());
        let value=|setup:&a2_battle::CombatantSetup,name:&str|setup.attributes.iter().find(|(known,_)|*known==attribute(name)).map_or(pack.species[setup.species.index()].attributes[attribute(name).index()],|(_,value)|*value);
        world.apply_condition(P,plain,1);
        assert_eq!(world.combatant(P,ActorId(0),false,&[]),before,"a condition that touches nothing a fight reads leaves the setup as it was");
        world.apply_condition(P,steeled,5);world.apply_condition(P,hungry,3);world.apply_condition(P,rough,1);
        let entered=world.combatant(P,ActorId(0),false,&[]);
        assert_eq!(value(&entered,"will"),value(&before,"will")+2,"five levels of one point each, held to two");
        assert_eq!(value(&entered,"agility"),value(&before,"agility")-1);
        assert_eq!(value(&entered,"might"),value(&before,"might"));
        assert_eq!(entered.start_statuses,[(status("hungry"),3),(status("slept-rough"),1)],"in the order held, at the grade held");
        // The fight itself: the statuses are on the fighter before anything else happens.
        let setup=world.encounter_setup(&[P],MonsterId(0),1,EpisodeId(0),0);
        let outcome=a2_battle::resolve(pack,&setup,&mut a2_battle::Doctrine::new(pack),Recorder::Log);
        let walked_in:Vec<_>=outcome.log.events.iter().filter_map(|event|match event.kind {Fought::StatusApplied {actor,status,by,..} if event.tick==0&&actor==ActorId(0)=>Some((status,by)),_=>None}).collect();
        assert_eq!(walked_in,[(status("hungry"),Some(ActorId(0))),(status("slept-rough"),Some(ActorId(0)))]);
        let battle=a2_battle::Battle::new(pack,&setup,Recorder::Off);
        let fighter=&battle.state().actors[0];
        assert_eq!(fighter.statuses.iter().map(|held|held.status).collect::<Vec<_>>(),[status("hungry"),status("slept-rough")],"held at the start, before any tick");
        let unburdened=a2_battle::Battle::new(pack,&a2_battle::Setup { opening: None,combatants:vec![before.clone(),setup.combatants[1].clone()],..setup.clone()},Recorder::Off);
        let wind=pack.stats.iter().position(|stat|stat.name=="wind").unwrap();
        assert!(fighter.stats[wind]<unburdened.state().actors[0].stats[wind],"and already telling on what the fighter can do");
        // The same fight twice is the same fight.
        assert_eq!(a2_battle::resolve(pack,&setup,&mut a2_battle::Doctrine::new(pack),Recorder::Off).state_digest,outcome.state_digest);
    }

    #[test]
    fn nerve_is_judged_against_a_persons_own_threshold() {
        use crate::combat::tests::{fixture_content,world_of};
        use a2_battle::ActorId;
        let mut content=fixture_content(1);
        let frayed=condition(&mut content,"frayed",None,600,false,vec![modifier(Stat::ShakenAt,ModifierKind::Flat,-2,false)],None);
        let mut world=world_of(&content);world.queue.clear();
        let shaken=u16::try_from(world.bridge().stress_shaken).unwrap();
        world.players[0].nerve.stress=shaken-2;world.players[0].policy.retreat_below=a2_base::Permille::new(300);
        let steady=world.combatant(P,ActorId(0),false,&[]).retreat_below;
        assert_eq!(world.observe(P).me.stress_shaken,shaken);
        world.apply_condition(P,frayed,1);
        assert_eq!(world.observe(P).me.stress_shaken,shaken-2);
        assert!(world.combatant(P,ActorId(0),false,&[]).retreat_below>steady,"the same stress is past a lowered threshold");
    }

    #[test]
    fn the_shipped_world_applies_no_condition_but_what_a_nights_sleep_leaves() {
        let directory=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        // An authored person may begin with a condition, so nobody here is authored; and
        // meeting what one fears is taking one on, so nobody here is made afraid; and where a
        // pack has rules for eating everyone arrives fed, so this one has none.
        let mut content=a2_cardinal::compile(&directory).unwrap();content.population.cast=false;content.fighting.afraid=None;content.fare=None;
        // Stress brings on moods of its own, so here nothing does.
        content.leisure=a2_content::LeisureDef::default();
        // A pastime had, alone or at a house's night, leaves its mood too, so here none does.
        for pastime in &mut content.pastimes {pastime.leaves=None;}
        // And a remedy leaves one on whoever used it, so here none does.
        for remedy in &mut content.remedies {remedy.condition=None;}
        content.apothecary.draught_sick=None;content.medicine=Default::default();
        // A sprung gas trap leaves a condition too; isolate sleep from that source.
        for trap in &mut content.trap_kinds {trap.condition=None;}
        // Noticing a moment brings inspiration, so this world has no moments to notice.
        content.moments.clear();
        let battle=a2_cardinal::battle::compile_battle(&directory).unwrap();
        let shortest=u32::from(content.conditions.iter().map(|condition|condition.lasts_minutes).min().unwrap());
        let mut world=World::new(&content,&battle,42);
        // Any condition taken on would still be held one shortest duration later. A rest is
        // the one thing that leaves one, in the sleep slot, and each has its end scheduled.
        let mut slept=0;
        for step in 1..=(3*1440/shortest) {
            world.run_until(SimTime(step*shortest));
            let held:Vec<_>=world.players.iter().flat_map(|player|player.conditions.iter().map(|held|(player.id,*held))).collect();
            assert!(held.iter().all(|(_,held)|content.conditions[held.kind.index()].slot==Some(ConditionSlot::Sleep)),"minute {}: {:?}",world.time.0,held.iter().map(|(player,held)|(*player,&content.conditions[held.kind.index()].name)).collect::<Vec<_>>());
            let scheduled:Vec<_>=world.queue.iter().filter_map(|(&(time,_),event)|match event {EventKind::ConditionEnd {player,condition,until}=>Some((time,*player,*condition,*until)),_=>None}).collect();
            assert!(held.iter().all(|(player,held)|scheduled.contains(&(held.until,*player,held.kind,held.until))),"minute {}",world.time.0);
            assert!(world.players.iter().all(|player|player.habits.is_empty()),"minute {}",world.time.0);
            slept+=held.len();
        }
        assert!(slept>0,"somebody slept in three days");
    }
}
