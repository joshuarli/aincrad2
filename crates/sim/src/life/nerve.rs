//! Crossing tests, permanent marks, and one bounded ledger of a person's nerve.
use crate::receipt::Receipt;
use a2_base::{ids::*,SimTime,Permille};
use a2_base::fixed::mul_div;
use a2_content::{NerveEntryDef,NerveNeed,NerveEffect,DrawKind};
use a2_content::runtime::{ChronicleName};
use a2_content::stats::{Stat,FightAttribute};
use serde::{Serialize,Deserialize};
use crate::{World,chance::Odds,rng::RngTag};
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct LedgerLine {pub minute:u32,pub cause:Option<StressCauseId>,pub change:i16,pub after:u16}
#[derive(Clone,Copy,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct MarkGrade {pub entry:NerveEntryId,pub grade:u8,pub day:u32,pub cause:StressCauseId}
#[derive(Clone,PartialEq,Eq,Debug,Serialize,Deserialize)]
pub struct Course {pub armed:u8,pub highest:u8,pub breaks:[u16;5],pub holds:[u16;5],pub recent:Vec<LedgerLine>,pub marks:Vec<MarkGrade>,pub reprieve_until:SimTime,pub poor_sleep_until:u32,pub no_rest_until:SimTime,pub unfed_until:u32,pub next_grade_loss:bool,pub drink_return:u16,pub bathed_day:Option<u32>,pub confided_day:Option<u32>,pub light_until:SimTime,pub dungeon_strain_remainder:u16,pub collapse_until:u32,pub wandering_until:u32,pub ignored_by:Option<PlayerId>,pub asked_turnback:bool,pub light_from:SimTime,pub fire_until:SimTime}
impl Default for Course {fn default()->Self {Self {armed:31,highest:0,breaks:[0;5],holds:[0;5],recent:Vec::new(),marks:Vec::new(),reprieve_until:SimTime(0),poor_sleep_until:0,no_rest_until:SimTime::ZERO,unfed_until:0,next_grade_loss:false,drink_return:0,bathed_day:None,confided_day:None,light_until:SimTime(0),dungeon_strain_remainder:0,collapse_until:0,wandering_until:0,ignored_by:None,asked_turnback:false,light_from:SimTime(0),fire_until:SimTime(0)}}}
impl World {
    pub fn nerve_threshold(&self,id:PlayerId,level:usize)->u16 {let base=i32::from(self.content.nerve.levels[level].at);u16::try_from(self.stat(id,Stat::Steadiness,base).clamp(1,100)).expect("threshold fits")}
    // Pack masks omit sources whose steadiness reduction only adds zero.
    // Kept sources retain their order and ordinary checked arithmetic.
    pub fn nerve_level(&self,id:PlayerId)->u8 {
        if self.content.nerve.levels.is_empty() {return 0;}
        let player=&self.players[id.index()];
        let traits=player.sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).chain(&player.whimsy.ways).copied().filter(|(kind,_)|self.content.runtime.trait_modifies_steadiness(*kind));
        let conditions=player.conditions.iter().filter(|held|self.content.runtime.condition_modifies_steadiness(held.kind)).map(|held|(held.kind,held.grade));
        a2_model::reckon::nerve_level_of(&self.content,traits,conditions,player.nerve.stress)
    }
    pub fn ease_nerve(&mut self,id:PlayerId,amount:u16) {self.ease_nerve_from(id,amount,None);}
    pub fn ease_nerve_from(&mut self,id:PlayerId,amount:u16,source:Option<StressCauseId>) {self.ease_nerve_caused(id,amount,source,None);}
    pub(crate) fn ease_nerve_caused(&mut self,id:PlayerId,amount:u16,source:Option<StressCauseId>,event:Option<EventId>) {let before=self.players[id.index()].nerve.stress;self.players[id.index()].nerve.stress=before.saturating_sub(amount);self.nerve_changed_caused(id,before,source,event);if self.content.nerve.levels.len()==5 {self.settle_nerve(id);}}
    pub(crate) fn nerve_changed(&mut self,id:PlayerId,before:u16,cause:Option<StressCauseId>) {self.nerve_changed_caused(id,before,cause,None);}
    pub(crate) fn nerve_changed_caused(&mut self,id:PlayerId,before:u16,cause:Option<StressCauseId>,event:Option<EventId>) {
        let after=self.players[id.index()].nerve.stress;
        let source_event=self.nerve_record_change(id,before,cause,event);
        for level in 0..self.content.nerve.levels.len() {let threshold=self.nerve_threshold(id,level);let rearm=self.nerve_threshold(id,level.saturating_sub(1));
            if after<rearm {self.players[id.index()].nerve.course.armed|=1<<level;}
            if before>=threshold||after<threshold {continue;}
            self.players[id.index()].nerve.course.highest=self.players[id.index()].nerve.course.highest.max(level as u8+1);
            self.record_with_causes(Receipt::LevelReached {who:id,value:i32::try_from(level+1).expect("level fits")},self.players[id.index()].body.location,Some(Vec::new()),source_event.map(|event|vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}]).unwrap_or_default(),None);
            if self.players[id.index()].nerve.course.armed&(1<<level)==0 {continue;}
            self.players[id.index()].nerve.course.armed&=!(1<<level);
            self.nerve_test(id,level,cause.expect("a rising crossing has a cause"),source_event);
        }
        self.trim_beliefs(id);
        self.tuning_nerve_state(id);
    }
    /// Record an engine-tested change without drawing another crossing test.
    pub(crate) fn nerve_record_change(&mut self,id:PlayerId,before:u16,cause:Option<StressCauseId>,event:Option<EventId>)->Option<EventId> {
        let after=self.players[id.index()].nerve.stress;
        let mut source_event=None;
        if after!=before {if !self.content.nerve.levels.is_empty() {source_event=Some(self.record_with_causes(if after>before {Receipt::NerveStrained {who:id,value:i32::from(after),source:cause.expect("increased stress has a source")}} else {Receipt::NerveEased {who:id,value:i32::from(after),source:cause}},self.players[id.index()].body.location,Some(Vec::new()),event.map(|event|vec![a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}]).unwrap_or_default(),None));}self.expedition_nerve(id,before,after);let course=&mut self.players[id.index()].nerve.course;if course.recent.len()==16 {course.recent.remove(0);}course.recent.push(LedgerLine {minute:self.time.0,cause,change:i16::try_from(i32::from(after)-i32::from(before)).expect("stress delta fits"),after});}
        source_event
    }
    /// A strike needs a present provoker whom the shared attack resolver can accept.
    pub(crate) fn nerve_eligible(&self,id:PlayerId,row:&NerveEntryDef)->bool {
        let player=&self.players[id.index()];
        if row.effect==NerveEffect::Fear {let a2_content::TraitAbout::Feared(feared)=&self.content.traits[row.mark.index()].about else {panic!("acquired fear names a fear trait");};let place=self.content.locations[player.body.location.index()].kind;let ground=self.content.ground(player.body.location);let creature=self.content.locations[player.body.location.index()].encounter_table.is_some_and(|table|self.content.encounter_tables[table.index()].groups.iter().any(|group|self.links.monster_fears[group.monster.index()].contains(&row.mark)));let blood=feared.creatures.is_empty()&&feared.places.is_empty()&&feared.ground.is_empty()&&self.players.iter().any(|person|person.is_alive()&&person.body.location==player.body.location&&person.fighting.injuries.iter().any(|injury|injury.severity>=2));if !feared.places.contains(&place)&&!feared.ground.iter().any(|kind|ground.contains(kind))&&!creature&&!blood {return false;}}
        let nearby=self.players.iter().any(|other|other.id!=id&&other.is_alive()&&other.body.location==player.body.location);
        match row.need {NerveNeed::Any=>true,NerveNeed::Company=>nearby,NerveNeed::Warm=>player.relations.iter().any(|tie|tie.affinity.get()>=self.content.leisure.company_from&&self.players[tie.to.index()].is_alive()&&self.players[tie.to.index()].body.location==player.body.location),NerveNeed::Purse=>player.wallet>0,NerveNeed::Tavern=>player.wallet>0&&self.content.town(player.body.location).is_some(),NerveNeed::Exit=>!self.content.locations[player.body.location.index()].safe||self.content.edges.iter().any(|edge|!edge.hidden&&self.edge_open(edge)&&((edge.from==player.body.location&&!self.content.locations[edge.to.index()].safe)||(edge.to==player.body.location&&!self.content.locations[edge.from.index()].safe))),NerveNeed::Owed=>player.standing.commitments.iter().any(|cid|self.standing.commitments[cid.index()].obligations.iter().any(|owed|owed.who==id&&owed.status==crate::state::OStatus::Pending)),NerveNeed::Party=>player.group.is_some()||player.party.is_some()||player.home.dwelling.is_some(),NerveNeed::Skill=>player.proficiency.len()>1,NerveNeed::HardHeart=>self.can_nerve_strike(id),NerveNeed::Wild=>!self.content.locations[player.body.location.index()].safe}
    }
    pub(crate) fn nerve_hold_odds(&self,id:PlayerId)->i32 {
        let rules=&self.content.nerve;
        i32::from(rules.hold_odds)+self.stat(id,Stat::Fight(FightAttribute::Will),0)*i32::from(rules.resolve_step)-i32::try_from(self.players[id.index()].nerve.course.marks.len()).expect("marks bounded")*i32::from(rules.mark_penalty)
    }
    pub(crate) fn nerve_entry_weight(&self,id:PlayerId,row:&NerveEntryDef)->u32 {
        let lean:i32=row.leans.iter().map(|&(kind,amount)|i32::try_from(mul_div(i64::from(self.players[id.index()].traits.get(&kind).map_or(0,|value|value.get())),i64::from(amount),1000)).expect("lean fits")).sum();
        u32::try_from((i32::from(row.weight)+lean).max(1)).expect("weight fits")
    }
    fn nerve_test(&mut self,id:PlayerId,level:usize,cause:StressCauseId,source:Option<EventId>) {
        let content=self.content.clone();
        let course=&self.players[id.index()].nerve.course;
        let count=u32::from(course.breaks[level])+u32::from(course.holds[level]);
        let key=(u64::from(count)<<8)|level as u64;
        let odds=self.nerve_hold_odds(id);
        let held=self.chance(DrawKind::NerveHold,id,u64::from(id.0),key,Odds::roll(Permille::new(odds))).happened();
        let eligible:Vec<_>=content.nerve_entries.iter().filter(|row|row.level==level as u8+1&&row.held==held&&self.nerve_eligible(id,row)).collect();
        let fresh=eligible.iter().any(|row|!self.players[id.index()].nerve.leisure.lifestyle.iter().any(|&(kind,_)|kind==row.mark));
        let weighted:Vec<_>=eligible.into_iter().filter(|row|!fresh||!self.players[id.index()].nerve.leisure.lifestyle.iter().any(|&(kind,_)|kind==row.mark)).map(|row|{
            (row,self.nerve_entry_weight(id,row))}).collect();
        let total:u32=weighted.iter().map(|(_,weight)|*weight).sum();assert!(total>0,"each level has an eligible nerve outcome");
        let mut rng=self.chance_stream(RngTag::Break,u64::from(id.0),key|1<<63);let roll=rng.range(self,DrawKind::NerveEntry,id,0,total);let mut cumulative=0;
        let row=weighted.iter().find(|(_,weight)|{cumulative+=weight;roll<cumulative}).expect("weighted nerve entry").0;
        self.nerve_mark_outcome(id,row,cause,source);
    }
    /// Apply the permanent result exactly once, whether tested here or during combat.
    pub(crate) fn nerve_mark_outcome(&mut self,id:PlayerId,row:&NerveEntryDef,cause:StressCauseId,source:Option<EventId>) {
        let content=self.content.clone();let level=usize::from(row.level-1);let held=row.held;
        let course=&mut self.players[id.index()].nerve.course;
        let counter=if held {&mut course.holds[level]} else {&mut course.breaks[level]};*counter=counter.checked_add(1).expect("nerve test counter exhausted");
        course.reprieve_until=self.time.plus_minutes(u32::from(content.nerve.reprieve_minutes));
        let grade=if let Some((_,grade))=self.players[id.index()].nerve.leisure.lifestyle.iter_mut().find(|(kind,_)|*kind==row.mark) {*grade=grade.saturating_add(1).min(3);*grade} else {self.players[id.index()].nerve.leisure.lifestyle.push((row.mark,1));self.players[id.index()].nerve.leisure.lifestyle.sort_by_key(|held|held.0);1};
        if !self.players[id.index()].nerve.course.marks.iter().any(|mark|content.nerve_entries[mark.entry.index()].mark==row.mark&&mark.grade==grade) {self.players[id.index()].nerve.course.marks.push(MarkGrade {entry:row.id,grade,day:self.time.day(),cause});}
        self.trim_beliefs(id);
        self.tuning_nerve_state(id);
        let mut causes:Vec<_>=source.into_iter().map(|event|a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect();
        if let Some(leader)=self.players[id.index()].nerve.course.ignored_by
            &&let Some(pushed)=self.chronicle.iter().rev().find(|prior|content.runtime.chronicle_name(prior.kind)==Some(ChronicleName::PushedOn)&&prior.actors==[leader,id]).map(|prior|prior.id) {
            causes.push(a2_protocol::Reason {reference:a2_protocol::ReasonRef::Event(pushed),weight:1000});
        }
        let receipt=if held {Receipt::Held {who:id,entry:row.id,strain:cause}} else {Receipt::Broke {who:id,entry:row.id,strain:cause}};
        let event=self.record_with_causes(receipt,self.players[id.index()].body.location,Some(Vec::new()),causes,None);
        self.nerve_outcome(id,row,event);
    }
    pub(crate) fn nerve_outcome(&mut self,id:PlayerId,row:&NerveEntryDef,event:EventId) {
        let day=self.time.day();let until=day+u32::from(row.days)+1;
        if matches!(row.effect,NerveEffect::WalkOut|NerveEffect::Solitary|NerveEffect::Collapse|NerveEffect::Wander)&&let Some(episode)=self.players[id.index()].romance.episode {self.interrupt_romantic(id,episode);}
        match row.effect {
            NerveEffect::Hold=>{},
            NerveEffect::Strike=>self.nerve_strike(id,event),
            NerveEffect::BadNight=>{
                let wake=u32::from(self.content.leisure.day.wake);
                let minute=self.time.minute_of_day();
                let minutes=if minute<wake {wake-minute} else {a2_base::time::MINUTES_PER_DAY-minute+wake};
                self.players[id.index()].nerve.course.no_rest_until=SimTime(self.time.0.checked_add(minutes).expect("bad night expiry fits"));
            },
            NerveEffect::Dreams=>self.players[id.index()].nerve.course.poor_sleep_until=until,
            NerveEffect::OffFood=>self.players[id.index()].nerve.course.unfed_until=until,
            NerveEffect::ShakingHand=>self.players[id.index()].nerve.course.next_grade_loss=true,
            NerveEffect::Snap|NerveEffect::Quarrel|NerveEffect::Accuse|NerveEffect::Cling=>{
                let here=self.players[id.index()].body.location;
                let warm=row.need==NerveNeed::Warm;
                let target=self.players[id.index()].relations.iter().filter(|tie|!warm||tie.affinity.get()>=self.content.leisure.company_from).map(|tie|tie.to).find(|other|self.players[other.index()].is_alive()&&self.players[other.index()].body.location==here).or_else(||self.players.iter().find(|other|other.id!=id&&other.is_alive()&&other.body.location==here).map(|other|other.id));
                if let Some(other)=target {for (from,to) in [(id,other),(other,id)] {self.relation_effect_id(from,to,row.relation.expect("a relational nerve outcome has its authored rule"),event,None);}if row.effect==NerveEffect::Accuse&&let Some(kind)=self.content.runtime.fact(a2_content::runtime::FactName::Reputation) {self.learn(id,crate::state::Belief {key:crate::state::FactKey {kind,a:other.0,b:0},value:-i32::from(row.amount),confidence:Permille::ONE,source:crate::state::Source::Told(id),hops:0,learned:self.time,contested:false});}}
            },
            NerveEffect::Drink|NerveEffect::Gamble=>{let cost=mul_div(i64::from(self.players[id.index()].wallet),i64::from(row.amount),1000) as u32;self.pay_sink(id,cost,crate::ledger::MoneySink::Pastime).expect("a share of a purse is affordable");if row.effect==NerveEffect::Drink {if let Some(fare)=self.content.fare.clone() {let before=self.habit_level(id,fare.alcohol);self.use_habit(id,fare.alcohol);let habit=&self.content.habits[fare.alcohol.index()];let next=[habit.tolerance_at,habit.dependence_at,1000].into_iter().find(|threshold|*threshold>before).unwrap_or(1000);self.players[id.index()].habits.iter_mut().find(|held|held.kind==fare.alcohol).expect("drinking creates its habit").level=next;self.apply_condition(id,fare.drunk,1);}self.players[id.index()].nerve.course.drink_return=self.players[id.index()].nerve.course.drink_return.saturating_add(self.content.leisure.strain_of(self.cause_named("drink-return").expect("drink return is authored")));}},
            NerveEffect::LetDown=>{let due=self.players[id.index()].standing.commitments.iter().copied().find_map(|cid|self.standing.commitments[cid.index()].obligations.iter().position(|o|o.who==id&&o.status==crate::state::OStatus::Pending).map(|at|(cid,at)));if let Some((cid,at))=due {self.terminal_obligation(cid,at,crate::state::OStatus::Broken(crate::state::BreakReason::NoShow));}},
            NerveEffect::Fear=>{},
            NerveEffect::WalkOut=>{if self.players[id.index()].group.is_some() {self.leave_group_caused(id,a2_protocol::GroupLeaveReason::Fear,Some(event)).expect("walking out ends membership");}if let Some(raid)=self.players[id.index()].raid {self.leave_raid(id,raid);}self.leave_party(id);if let Some(dwelling)=self.players[id.index()].home.dwelling {self.leave(id,dwelling,false);}},
            NerveEffect::LoseSkill=>{let second=self.players[id.index()].proficiency.keys().nth(1).copied();if let Some(skill)=second {let before=self.players[id.index()].proficiency.remove(&skill).expect("selected skill is present").get();for slot in &mut self.players[id.index()].slots {if *slot==Some(skill) {*slot=None;}}if self.tuning_trace.is_some() {self.tuning_event(crate::tuning_trace::TuningEvent::SkillLost {time:self.time,player:id,skill,before,cause:event});}}},

            NerveEffect::Solitary=>{if let Some(raid)=self.players[id.index()].raid {self.leave_raid(id,raid);}self.leave_party(id);},
            NerveEffect::Collapse=>{self.players[id.index()].nerve.course.collapse_until=until;self.players[id.index()].nerve.leisure.withdrawn_until=until;},
            NerveEffect::NeverDungeon|NerveEffect::Cold=>{},
            NerveEffect::Wander=>{self.players[id.index()].nerve.course.wandering_until=until;self.cancel_intention_caused(id,event);if let Some(raid)=self.players[id.index()].raid {self.leave_raid(id,raid);}self.leave_party(id);},
        }
    }
}

impl World {
    pub(crate) fn cause_named(&self,name:&str)->Option<StressCauseId> {self.content.stress_causes.iter().find(|row|row.name==name).map(|row|row.id)}
    pub(crate) fn daily_nerve(&mut self,id:PlayerId) {
        let back=std::mem::take(&mut self.players[id.index()].nerve.course.drink_return);
        if let Some(cause)=self.cause_named("drink-return") {self.strain_by(id,cause,i64::from(back));}
        let sick=self.players[id.index()].fighting.injuries.iter().any(|injury|injury.infected||injury.severity>=2)||self.players[id.index()].conditions.iter().any(|held|self.content.conditions[held.kind.index()].slot==Some(a2_content::stats::ConditionSlot::Infection));
        if sick&&let Some(cause)=self.cause_named("sickness") {self.strain_by(id,cause,i64::from(self.content.leisure.strain_of(cause)));}
        if self.time.day()<self.players[id.index()].nerve.course.unfed_until {if let Some(condition)=self.content.leisure.unfed.first().copied() {self.apply_condition(id,condition,1);}}
    }
    pub(crate) fn can_confide(&self,id:PlayerId,to:PlayerId)->Result<(),a2_protocol::Failure> {
        let a=&self.players[id.index()];let b=self.players.get(to.index()).ok_or(a2_protocol::Failure::TargetUnavailable)?;
        if id==to||!b.is_alive()||a.body.location!=b.body.location||!self.content.locations[a.body.location.index()].safe||b.activity.as_ref().is_some_and(|activity|!matches!(activity.action,a2_protocol::Action::Relax {..}|a2_protocol::Action::Rest {..}|a2_protocol::Action::HangOut {..}|a2_protocol::Action::Wait {..})) {return Err(a2_protocol::Failure::NotAllowedHere);}
        for (from,target) in [(a,to),(b,id)] {if from.nerve.course.confided_day.is_some_and(|day|self.time.day()<day+u32::from(self.content.nerve.confide_days))||!from.relations.iter().any(|tie|tie.to==target&&tie.trust.get()>=self.content.nerve.trust_from) {return Err(a2_protocol::Failure::InvalidParams);}}
        Ok(())
    }
    pub(crate) fn complete_confide(&mut self,id:PlayerId,to:PlayerId)->Result<(),a2_protocol::Failure> {
        self.can_confide(id,to)?;let event=self.record(Receipt::Confided {who:id,other:to,value:0},self.players[id.index()].body.location);
        for (from,target) in [(id,to),(to,id)] {self.ease_nerve_from(from,self.content.nerve.confide_eases,self.cause_named("confiding"));self.players[from.index()].nerve.course.confided_day=Some(self.time.day());self.relation_effect(from,target,a2_content::runtime::RelRuleName::Confided,event,None);}
        Ok(())
    }
    pub(crate) fn can_keep_wake(&self,id:PlayerId,dead:PlayerId)->Result<(),a2_protocol::Failure> {
        let person=self.players.get(dead.index()).ok_or(a2_protocol::Failure::TargetUnavailable)?;let player=&self.players[id.index()];
        if person.is_alive()||!self.content.locations[player.body.location.index()].safe||!player.relations.iter().any(|tie|tie.to==dead&&tie.affinity.get()>=self.content.leisure.company_from) {return Err(a2_protocol::Failure::InvalidParams);}
        if self.wake_guests(id,dead).len()<2 {return Err(a2_protocol::Failure::NotAllowedHere);}
        if player.wallet<u32::from(self.content.nerve.wake_cost) {return Err(a2_protocol::Failure::InsufficientCol);}Ok(())
    }
    pub(crate) fn complete_wake(&mut self,id:PlayerId,dead:PlayerId)->Result<(),a2_protocol::Failure> {
        self.can_keep_wake(id,dead)?;self.pay_sink(id,u32::from(self.content.nerve.wake_cost),crate::ledger::MoneySink::Pastime)?;
        let here=self.players[id.index()].body.location;
        let guests=self.wake_guests(id,dead);
        self.record(Receipt::WakeKept {who:id,other:dead,value:i32::try_from(guests.len()).expect("guests fit")},here);
        for guest in guests {self.players[guest.index()].nerve.leisure.mourning_until=self.time.day();let memorial=u16::try_from(self.guild_work_effect(guest,a2_protocol::GuildWork::Memorial).max(0)).expect("memorial ease fits");self.ease_nerve_from(guest,self.content.nerve.confide_eases.saturating_add(memorial),self.cause_named("wake"));}Ok(())
    }
    pub(crate) fn light_nerve(&mut self,id:PlayerId,kind:ItemKindId)->Result<(),a2_protocol::Failure> {
        let tool=self.content.tools.iter().find(|tool|tool.item==kind&&tool.kind==a2_content::ToolKind::Light).ok_or(a2_protocol::Failure::InvalidParams)?;
        if self.players[id.index()].inventory.get(&kind).copied().unwrap_or(0)==0 {return Err(a2_protocol::Failure::MissingItems);}
        let (fuel,minutes,flame)=(tool.fuel.unwrap_or(kind),tool.burn_minutes,tool.fuel.is_none());
        self.consume(id,fuel,1,Some(crate::ledger::Loss::Used))?;if self.players[id.index()].nerve.course.light_until<=self.time {self.players[id.index()].nerve.course.light_from=self.time;}if flame {self.players[id.index()].nerve.course.fire_until=self.time.plus_minutes(u32::from(minutes));}self.players[id.index()].nerve.course.light_until=self.players[id.index()].nerve.course.light_until.max(self.time.plus_minutes(u32::from(minutes)));Ok(())
    }
}

impl World {
    // Only the affected authored night blocks recovery. Naps and the hours after
    // morning still count, including those in an episode that crosses dawn.
    pub(crate) fn blocked_rest_minutes(&self,id:PlayerId,minutes:u32)->u32 {
        let until=self.players[id.index()].nerve.course.no_rest_until.0;
        let day=&self.content.leisure.day;
        let (wake,night)=(u32::from(day.wake),u32::from(day.night_from));
        let length=if wake>=night {wake-night} else {a2_base::time::MINUTES_PER_DAY-night+wake};
        self.time.0.min(until).saturating_sub(self.time.0.saturating_sub(minutes).max(until.saturating_sub(length)))
    }

    pub(crate) fn observe_nerve(&self,id:PlayerId)->a2_protocol::NerveStatus {
        let course=&self.players[id.index()].nerve.course;
        let marks=self.players[id.index()].nerve.leisure.lifestyle.iter().filter(|(kind,_)|course.marks.iter().any(|mark|self.content.nerve_entries[mark.entry.index()].mark==*kind)).map(|&(kind,level)|a2_protocol::SheetTrait {kind,level}).collect();
        a2_protocol::NerveStatus {poor_sleep_until:(course.poor_sleep_until>self.time.day()).then_some(course.poor_sleep_until),no_rest_until:(course.no_rest_until>self.time).then_some(course.no_rest_until),unfed_until:(course.unfed_until>self.time.day()).then_some(course.unfed_until),asked_turnback:course.asked_turnback,level:self.nerve_level(id),highest:course.highest,armed:course.armed,breaks:course.breaks,holds:course.holds,marks,light_until:(course.light_until>self.time).then_some(course.light_until),confided_day:course.confided_day,collapse_until:(course.collapse_until>self.time.day()).then_some(course.collapse_until),wandering_until:(course.wandering_until>self.time.day()).then_some(course.wandering_until)}
    }
}

impl World {
    pub(crate) fn nerve_mark(&self,id:PlayerId,effect:NerveEffect)->bool {self.players[id.index()].nerve.course.marks.iter().any(|mark|self.content.nerve_entries[mark.entry.index()].effect==effect)}
    fn expedition_nerve(&mut self,id:PlayerId,before:u16,after:u16) {
        let Some(outing)=self.players[id.index()].expedition else {return;};let Some(at)=self.expeditions.iter().position(|entry|entry.id==outing) else {return;};
        let entry=&mut self.expeditions[at];let Some(member)=entry.nerve.iter_mut().find(|member|member.player==id) else {return;};
        member.after=after;if after>before {member.strain=member.strain.saturating_add(u32::from(after-before));} else {member.eased=member.eased.saturating_add(u32::from(before-after));}
        if let Some(detail)=&mut entry.detail&&detail.nerve.len()<usize::from(self.content.expeditions.log_entries) {detail.nerve.push(crate::expedition::NerveStage {time:self.time,player:id,stress:after});}
    }
    pub(crate) fn dungeon_nerve(&mut self,members:&[PlayerId],location:LocationId,minutes:u32) {
        let depth=self.depth_of(location);if depth==0||self.content.nerve.levels.is_empty() {return;}
        for &id in members {if !self.players[id.index()].is_alive() {continue;}
            let start=self.time.0.saturating_sub(minutes);
            let mut intervals:Vec<_>=members.iter().filter(|member|self.players[member.index()].is_alive()).map(|member|&self.players[member.index()].nerve.course).map(|course|(course.light_from.0.max(start),course.light_until.0.min(self.time.0))).filter(|(from,until)|from<until).collect();intervals.sort_unstable();let (mut lit,mut covered)=(0u32,start);for (from,until) in intervals {let from=from.max(covered);if until>from {lit=lit.saturating_add(until-from);covered=until;}}
            let dark=minutes-lit;
            let dungeon=self.cause_named("dungeon").expect("dungeon strain is authored");let darkness=self.cause_named("dark").expect("dark strain is authored");
            let weighted=i64::from(lit)*i64::from(self.content.leisure.strain_of(dungeon))+i64::from(dark)*i64::from(self.content.leisure.strain_of(darkness));
            let cause=if dark>0 {darkness} else {dungeon};
            let share=mul_div(self.rate(id,Stat::StressGain),self.rate(id,Stat::StressGainFrom(cause)),1000);
            // Carry felt strain in minute-permille units so short visits keep
            // their fractional gain even when a whole point would round to zero.
            let carried=i64::from(self.players[id.index()].nerve.course.dungeon_strain_remainder)+weighted*i64::from(depth)*share;
            let amount=mul_div(carried,1,60_000);self.players[id.index()].nerve.course.dungeon_strain_remainder=u16::try_from(carried%60_000).expect("fractional strain fits");
            self.strain_felt_caused(id,cause,amount,None);
            if self.content.traps_at(location).any(|trap|trap.kind==a2_content::TrapKind::Idol&&self.traps[trap.id.index()].idol_active)&&let Some(cause)=self.cause_named("trap") {self.strain_by(id,cause,mul_div(i64::from(minutes)*i64::from(self.content.leisure.strain_of(cause)),1,60));}
        }
    }
    pub(crate) fn camp_nerve(&mut self,members:&[PlayerId],location:LocationId,minutes:u32) {
        for &id in members {let quiet=self.content.rooms_at(location).any(|room|room.holds==a2_content::RoomHolds::Quiet&&self.holds_dungeon(id,a2_content::runtime::FactName::HiddenRoom,room.id.0));
            let fire=members.iter().any(|member|self.players[member.index()].nerve.course.fire_until>self.time);
            let food=self.players[id.index()].conditions.iter().any(|held|self.content.conditions[held.kind.index()].slot==Some(a2_content::stats::ConditionSlot::Meal));
            let song=members.iter().any(|member|self.players[member.index()].nerve.leisure.recent.iter().any(|had|had.day==self.time.day()&&self.content.pastimes[had.pastime.index()].name=="music"));
            let ease=if quiet {self.content.nerve.quiet_eases} else if fire||food||song {self.content.nerve.camp_eases} else {0};self.ease_nerve_from(id,u16::try_from(mul_div(i64::from(ease),i64::from(minutes),60)).expect("camp ease fits"),self.cause_named(if quiet {"quiet-room"} else {"camp"}));
        }
    }
    pub(crate) fn trap_nerve(&mut self,victim:PlayerId,members:&[PlayerId],trap:&a2_content::TrapDef,_location:LocationId) {
        let Some(cause)=self.cause_named("trap") else {return;};
        for &id in members {self.strain_by(id,cause,i64::from(if id==victim {self.content.leisure.strain_of(cause)} else {self.content.nerve.witness_strain}));}
        if trap.kind==a2_content::TrapKind::Snuffer {for &id in members {self.players[id.index()].nerve.course.light_until=self.time;self.players[id.index()].nerve.course.fire_until=self.time;}}
        if trap.kind==a2_content::TrapKind::Idol {self.traps[trap.id.index()].idol_active=true;}
    }
}

impl World {
    pub(crate) fn nerve_party_choice(&mut self,leader:PlayerId,action:&a2_protocol::Action) {
        let Some(party)=self.players[leader.index()].party else {return;};let members=self.parties[party.index()].members.clone();
        for member in members {if member==leader||!self.players[member.index()].is_alive()||!self.players[member.index()].nerve.course.asked_turnback {continue;}
            let leaving=matches!(action,a2_protocol::Action::Travel {to} if self.depth_of(*to)<self.depth_of(self.players[member.index()].body.location)||self.content.locations[to.index()].safe);
            if leaving {self.record(Receipt::TurnedBack {who:leader,other:member,value:0},self.players[leader.index()].body.location);self.players[member.index()].nerve.course.ignored_by=None;} else if matches!(action,a2_protocol::Action::Hunt {..}|a2_protocol::Action::Explore|a2_protocol::Action::FightBoss) {self.record(Receipt::PushedOn {who:leader,other:member,value:0},self.players[leader.index()].body.location);self.players[member.index()].nerve.course.ignored_by=Some(leader);if self.nerve_level(member)>=4 {self.leave_party(member);}}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::state::{Combatant,DeathCause};
    use super::*;
    use crate::state::Relationship;
    use a2_base::Signed;
    use a2_content::runtime::{TraitName,VerbName};
    use a2_protocol::{Action,Act,Turn};
    const P:PlayerId=PlayerId(0);
    const Q:PlayerId=PlayerId(1);
    fn world(held:bool)->World {
        static PACK:std::sync::OnceLock<(a2_content::Content,a2_battle::BattlePack)>=std::sync::OnceLock::new();
        let (content,battle)=PACK.get_or_init(||{let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");(a2_cardinal::compile(&root).unwrap(),a2_cardinal::battle::compile_battle(&root).unwrap())});
        let mut content=content.clone();content.population.count=3;content.population.wallet=500;content.nerve.gain_share=Permille::ONE;for background in &mut content.backgrounds {background.grants.clear();}content.nerve.hold_odds=if held {1000}else{0};content.nerve.resolve_step=0;content.nerve.mark_penalty=0;
        let mut world=World::new(&content,battle,77);
        for player in &mut world.players {player.sheet.traits.clear();player.sheet.budget=u8::try_from(a2_content::sheet::cost(&world.content,&player.sheet)).unwrap();player.conditions.clear();player.nerve.stress=0;player.activity=None;player.relations.clear();}
        world
    }
    fn cause(world:&World)->StressCauseId {world.cause_named("dungeon").unwrap()}
    fn cross(world:&mut World,amount:i64) {world.strain_by(P,cause(world),amount);}
    fn friendly(world:&mut World) {
        for (from,to) in [(P,Q),(Q,P)] {world.players[from.index()].relations.push(Relationship {fights:0,to,familiarity:Permille::ONE,trust:Signed::new(700),affinity:Signed::new(700),respect:Permille::ONE,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});}
    }
    #[test]
    fn general_gain_share_halves_causes_and_keeps_relief_and_thresholds() {
        let mut normal=world(false);let mut half=world(false);
        std::sync::Arc::make_mut(&mut half.content).nerve.gain_share=Permille::new(500);
        for name in ["dungeon","near-death","friend-died","betrayed"] {
            for world in [&mut normal,&mut half] {
                world.players[P.index()].nerve.stress=0;
                let cause=world.cause_named(name).unwrap();world.strain_by(P,cause,12);
            }
            assert_eq!(normal.players[P.index()].nerve.stress,12);
            assert_eq!(half.players[P.index()].nerve.stress,6);
        }
        for level in 0..5 {assert_eq!(normal.nerve_threshold(P,level),half.nerve_threshold(P,level));}
        for world in [&mut normal,&mut half] {world.players[P.index()].nerve.stress=15;world.ease_nerve(P,4);}
        assert_eq!(normal.players[P.index()].nerve.stress,11);assert_eq!(half.players[P.index()].nerve.stress,11);
        assert_eq!(normal.rate(P,Stat::StressFade),half.rate(P,Stat::StressFade));
    }
    #[test]
    fn half_gain_keeps_fractional_dungeon_strain_between_short_visits() {
        let mut world=world(false);let place=world.content.locations.iter().find(|place|place.kind==a2_content::LocationKind::Labyrinth).unwrap().id;
        let dark=world.cause_named("dark").unwrap();
        let content=std::sync::Arc::make_mut(&mut world.content);content.nerve.gain_share=Permille::new(500);
        content.leisure.strain.iter_mut().find(|(cause,_)|*cause==dark).unwrap().1=1;
        assert_eq!(world.depth_of(place),1);
        world.content_fp=world.content.fingerprint();
        world.queue.clear();world.decision_queue.clear();
        let mut whole=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        world.move_clock(SimTime(60));world.dungeon_nerve(&[P],place,60);
        assert_eq!(world.players[P.index()].nerve.stress,0);
        world.move_clock(SimTime(120));world.dungeon_nerve(&[P],place,60);
        assert_eq!(world.players[P.index()].nerve.stress,1);
        whole.move_clock(SimTime(120));whole.dungeon_nerve(&[P],place,120);
        assert_eq!(world.players[P.index()].nerve,whole.players[P.index()].nerve);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.traits[0].modifiers=vec![a2_content::stats::ModifierDef {stat:Stat::StressGainFrom(dark),kind:a2_content::stats::ModifierKind::Scale,amount:-500,per_level:false}];
        world.players[P.index()].sheet.traits.push((TraitId(0),1));
        world.players[P.index()].sheet.budget=u8::try_from(a2_content::sheet::cost(&world.content,&world.players[P.index()].sheet)).unwrap();
        world.move_clock(SimTime(240));world.dungeon_nerve(&[P],place,120);assert_eq!(world.players[P.index()].nerve.stress,1);
        world.move_clock(SimTime(360));world.dungeon_nerve(&[P],place,120);assert_eq!(world.players[P.index()].nerve.stress,2);
        world.content_fp=world.content.fingerprint();
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.hash(),world.hash());
    }
    #[test]
    fn nerve_level_matches_scalar_thresholds_after_each_personal_source_changes() {
        use a2_content::stats::{ModifierDef,ModifierKind};
        let modifier=|kind,amount,per_level|ModifierDef {stat:Stat::Steadiness,kind,amount,per_level};
        let mut world=world(true);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.traits[0].modifiers=vec![modifier(ModifierKind::Flat,-3,true),modifier(ModifierKind::Scale,125,false)];
        content.traits[1].modifiers=vec![modifier(ModifierKind::Flat,4,false),modifier(ModifierKind::Scale,137,true)];
        content.traits[2].modifiers=vec![modifier(ModifierKind::Flat,1,true),modifier(ModifierKind::Scale,-39,false)];
        content.traits[3].modifiers=vec![ModifierDef {stat:Stat::HpRecovery,kind:ModifierKind::Flat,amount:i16::MAX,per_level:true},ModifierDef {stat:Stat::HpRecovery,kind:ModifierKind::Scale,amount:i16::MAX,per_level:true}];
        content.conditions[0].modifiers=vec![modifier(ModifierKind::Flat,2,true),modifier(ModifierKind::Scale,-63,true)];
        content.conditions[1].modifiers=vec![ModifierDef {stat:Stat::FatigueRate,kind:ModifierKind::Flat,amount:i16::MAX,per_level:true}];
        for (raw,row) in content.nerve.levels.iter_mut().enumerate() {row.modifiers=vec![modifier(ModifierKind::Flat,raw as i16-2,false),modifier(ModifierKind::Scale,75-raw as i16*40,false)];}
        content.resolve_runtime().unwrap();
        world.players[Q.index()].nerve.stress=100;
        for source in 0..4 {for grade in [0,1,5,255] {
            let player=&mut world.players[P.index()];
            player.sheet.traits=vec![(TraitId(0),if source==0 {grade}else{1}),(TraitId(3),255)];
            player.nerve.leisure.lifestyle=vec![(TraitId(1),if source==1 {grade}else{1})];
            player.whimsy.ways=vec![(TraitId(2),if source==2 {grade}else{1})];
            player.conditions=vec![crate::state::ActiveCondition {kind:ConditionId(0),grade:if source==3 {grade}else{1},until:SimTime(100)},crate::state::ActiveCondition {kind:ConditionId(1),grade:255,until:SimTime(100)}];
            for stress in 0..=101 {
                world.players[P.index()].nerve.stress=stress;
                let expected=(0..world.content.nerve.levels.len()).rev().find(|&level|stress>=world.nerve_threshold(P,level)).map_or(0,|level|level as u8+1);
                assert_eq!(world.nerve_level(P),expected,"source={source} grade={grade} stress={stress}");
            }
        }}
        std::sync::Arc::make_mut(&mut world.content).nerve.levels.clear();
        assert_eq!(world.nerve_level(PlayerId(u32::MAX)),0,"empty levels do not read a player");
    }
    #[test]
    fn bad_night_ends_at_the_next_authored_morning_without_changing_dreams() {
        let mut world=world(true);
        world.queue.clear();
        let row=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::BadNight).unwrap().clone();
        world.players[P.index()].nerve.course.poor_sleep_until=11;
        let wake=u32::from(world.content.leisure.day.wake);
        let first_morning=a2_base::time::MINUTES_PER_DAY-a2_base::time::T0_MINUTE_OF_DAY+wake;
        for (at,until) in [(SimTime::ZERO,first_morning),(SimTime(first_morning-1),first_morning),(SimTime(first_morning),first_morning+a2_base::time::MINUTES_PER_DAY)] {
            world.move_clock(at);
            let source=cause(&world);
            let event=world.record(Receipt::Broke {who:P,entry:row.id,strain:source},world.players[P.index()].body.location);
            world.nerve_outcome(P,&row,event);
            assert_eq!(world.players[P.index()].nerve.course.no_rest_until,SimTime(until));
            assert_eq!(world.observe_nerve(P).no_rest_until,Some(SimTime(until)));
            assert_eq!(world.players[P.index()].nerve.course.poor_sleep_until,11);
        }
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(restored.observe_nerve(P),world.observe_nerve(P));
        assert_eq!(restored.hash(),world.hash());
        let mut previous=world.snapshot();previous[4..8].copy_from_slice(&39u32.to_le_bytes());
        assert!(World::restore(&world.content,&world.battle,&previous).unwrap_err().contains(&format!("snapshot format 39, expected {}",crate::world::SAVE_FORMAT)));
        world.move_clock(world.players[P.index()].nerve.course.no_rest_until);
        assert_eq!(world.observe_nerve(P).no_rest_until,None);
    }

    #[test]
    fn dreams_and_a_bad_night_leave_poor_sleep_without_zeroing_all_day_recovery() {
        for effect in [NerveEffect::Dreams,NerveEffect::BadNight] {
            let mut world=world(true);
            let row=world.content.nerve_entries.iter().find(|row|row.effect==effect).unwrap().clone();
            let source=cause(&world);
            let event=world.record(Receipt::Broke {who:P,entry:row.id,strain:source},world.players[P.index()].body.location);
            world.nerve_outcome(P,&row,event);
            let wake=u32::from(world.content.leisure.day.wake);
            world.time=SimTime(a2_base::time::MINUTES_PER_DAY-a2_base::time::T0_MINUTE_OF_DAY+wake);
            world.take_beds(&[P]).unwrap();
            world.slept(&[P],u32::from(world.content.household.night_minutes));
            let badly=world.content.household.slept_badly.unwrap();
            assert!(world.players[P.index()].conditions.iter().any(|held|held.kind==badly));
        }
    }
    #[test]
    fn tuning_trace_records_authored_skill_loss_and_relearning_from_zero() {
        use crate::tuning_trace::{TuningEvent,SkillLearningSource};
        let mut world=world(false);let combat=world.players[P.index()].slots[0].unwrap();
        let skill=world.content.skills.iter().find(|skill|skill.id>combat).expect("another authored skill").id;
        world.players[P.index()].slots[1]=Some(skill);world.players[P.index()].proficiency.insert(skill,Permille::new(371));
        let row=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::LoseSkill).expect("authored loss outcome").clone();
        for other in &mut std::sync::Arc::make_mut(&mut world.content).nerve_entries {if other.level==row.level&&!other.held&&other.id!=row.id {other.need=NerveNeed::HardHeart;}}
        let mut plain=world.clone();world.enable_tuning_trace();let strain=cause(&world);
        for state in [&mut plain,&mut world] {state.nerve_test(P,usize::from(row.level-1),strain,None);}
        assert_eq!(world.snapshot(),plain.snapshot());assert_eq!(world.hash(),plain.hash());
        let events=world.take_tuning_trace();let losses:Vec<_>=events.iter().filter(|event|matches!(event,TuningEvent::SkillLost {player,skill:lost,..} if *player==P&&*lost==skill)).collect();assert_eq!(losses.len(),1);
        let TuningEvent::SkillLost {before,cause:outcome,..}=losses[0] else {unreachable!()};assert_eq!(*before,371);
        let source=&world.chronicle[outcome.index()];assert_eq!(source.actors,[P]);assert_eq!(source.value,i32::from(row.id.0));assert_eq!(world.content.runtime.chronicle_name(source.kind),Some(ChronicleName::Broke));
        assert!(!world.players[P.index()].proficiency.contains_key(&skill));assert!(!world.players[P.index()].slots.contains(&Some(skill)));
        let report=world.apply(P,Turn {acts:vec![Act::SetSkillSlot {slot:1,skill}],action:Action::Wait {minutes:1}});assert!(report.act_failures.is_empty());
        world.grow_skill_id(P,skill,10,SkillLearningSource::Pastime,Some(60));
        assert!(world.take_tuning_trace().iter().any(|event|matches!(event,TuningEvent::SkillGain {player,skill:learned,before:0,after,..} if *player==P&&*learned==skill&&*after>0)));
    }
    #[test]
    fn every_armed_level_gets_a_test_and_a_permanent_mark_without_harming_the_body() {
        let mut world=world(false);let hp=world.players[P.index()].body.hp;
        cross(&mut world,100);
        assert_eq!(world.players[P.index()].nerve.course.breaks,[1;5]);
        assert_eq!(world.players[P.index()].nerve.course.highest,5);
        assert_eq!(world.players[P.index()].nerve.course.armed,0);
        assert_eq!(world.players[P.index()].nerve.course.marks.len(),5);
        assert_eq!(world.players[P.index()].body.hp,hp);
        assert!(world.players[P.index()].is_alive());
        let setup=world.encounter_setup(&[P],MonsterId(0),1,EpisodeId(0),0);let morale=world.battle.core.morale.unwrap();assert!(setup.combatants[0].start_shares.contains(&(morale,i32::from(world.content.nerve.shaken_morale))));
        assert_eq!(world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::LevelReached)).map(|event|event.value).collect::<Vec<_>>(),[1,2,3,4,5]);
        world.validate_leisure().unwrap();
    }
    #[test]
    fn hovering_does_not_retest_until_stress_falls_below_the_previous_level() {
        let mut world=world(false);world.players[P.index()].nerve.stress=39;cross(&mut world,1);
        assert_eq!(world.players[P.index()].nerve.course.breaks[1],1);
        world.ease_nerve(P,1);world.time=world.time.plus_minutes(61);cross(&mut world,1);
        assert_eq!(world.players[P.index()].nerve.course.breaks[1],1);
        world.ease_nerve(P,21);assert_ne!(world.players[P.index()].nerve.course.armed&2,0);
        world.time=world.time.plus_minutes(61);cross(&mut world,21);
        assert_eq!(world.players[P.index()].nerve.course.breaks[1],2);
    }
    #[test]
    fn repeated_breaks_deepen_the_same_mark_to_three_and_never_erase_it() {
        let mut world=world(false);let mut content=(*world.content).clone();
        content.nerve_entries.retain(|row|row.held||matches!(row.name.as_str(),"bad-night"|"bad-dreams"|"acquired-fear"|"solitary"|"collapse"));
        // Keep dense entry slots: rows ineligible for this test remain in their authored slots.
        let original=world.content.clone();let keep:Vec<_>=content.nerve_entries.iter().map(|row|row.id).collect();let mut content=(*original).clone();for row in &mut content.nerve_entries {if !keep.contains(&row.id) {row.need=NerveNeed::Skill;}}
        let place=world.content.locations.iter().find(|place|place.kind==a2_content::LocationKind::Labyrinth).unwrap().id;world.players[P.index()].body.location=place;
        for player in &mut world.players {player.proficiency.clear();}
        world.content=std::sync::Arc::new(content);
        for _ in 0..4 {world.ease_nerve(P,100);world.time=world.time.plus_minutes(61);cross(&mut world,100);}
        assert_eq!(world.players[P.index()].nerve.course.breaks,[4;5]);
        assert!(world.players[P.index()].nerve.leisure.lifestyle.iter().all(|(_,grade)|*grade==3));
        assert_eq!(world.players[P.index()].nerve.course.marks.len(),15);
        world.ease_nerve(P,100);assert_eq!(world.players[P.index()].nerve.course.marks.len(),15);
        world.validate_leisure().unwrap();
    }
    #[test]
    fn holding_is_a_real_draw_with_its_own_gifts_and_saved_provenance() {
        let mut world=world(true);cross(&mut world,100);
        assert_eq!(world.players[P.index()].nerve.course.holds,[1;5]);assert_eq!(world.players[P.index()].nerve.course.breaks,[0;5]);
        assert!(world.players[P.index()].nerve.course.marks.iter().all(|mark|world.content.nerve_entries[mark.entry.index()].held));
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.hash(),world.hash());
    }
    #[test]
    fn reprieve_prevents_cascades_and_relief_ledger_is_bounded() {
        let mut world=world(false);cross(&mut world,20);let stress=world.players[P.index()].nerve.stress;cross(&mut world,100);assert_eq!(world.players[P.index()].nerve.stress,stress);
        for _ in 0..30 {world.players[P.index()].nerve.stress=10;world.ease_nerve(P,1);}
        assert_eq!(world.players[P.index()].nerve.course.recent.len(),16);
    }
    #[test]
    fn confiding_uses_the_shared_hour_action_eases_both_and_has_a_cooldown() {
        let mut world=world(true);friendly(&mut world);world.players[P.index()].nerve.stress=50;world.players[Q.index()].nerve.stress=50;
        let report=world.apply(P,Turn {acts:Vec::new(),action:Action::Confide {to:Q}});assert_eq!(report.action_failure,None);
        assert_eq!(world.players[P.index()].activity.as_ref().unwrap().ends,world.time.plus_minutes(60));
        world.time=world.time.plus_minutes(60);world.complete_episode(P);
        assert_eq!((world.players[P.index()].nerve.stress,world.players[Q.index()].nerve.stress),(26,26));
        assert!(world.can_confide(P,Q).is_err());
        let loyalty=world.content.runtime.trait_kind(TraitName::Loyalty).and_then(|kind|world.players[P.index()].traits.get(&kind)).unwrap().get();
        assert_eq!(i64::from(world.players[P.index()].relations[0].trust.get()),730+mul_div(30,i64::from(loyalty),1000));
    }
    #[test]
    fn authored_social_episode_duration_completes_confiding_and_eases_both() {
        let mut world=world(true);friendly(&mut world);
        let verb=world.content.runtime.verb(VerbName::Confide).unwrap();
        std::sync::Arc::make_mut(&mut world.content).verbs[verb.index()].max_minutes=30;
        for person in [P,Q] {world.players[person.index()].nerve.stress=50;}
        let report=world.apply(P,Turn {acts:Vec::new(),action:Action::Confide {to:Q}});
        assert_eq!(report.action_failure,None);
        assert_eq!(world.players[P.index()].activity.as_ref().unwrap().ends,world.time.plus_minutes(30));
        world.time=world.time.plus_minutes(30);world.complete_episode(P);
        assert_eq!((world.players[P.index()].nerve.stress,world.players[Q.index()].nerve.stress),(26,26));
        assert!(world.can_confide(P,Q).is_err());
    }
    #[test]
    fn paid_light_burns_down_and_halves_dungeon_strain() {
        let mut dark=world(true);let place=dark.content.locations.iter().find(|place|place.kind==a2_content::LocationKind::Labyrinth).unwrap().id;
        let mut lit=world(true);for world in [&mut dark,&mut lit] {world.players[P.index()].body.location=place;world.time=SimTime(60);}
        let torch=lit.content.tools.iter().find(|tool|tool.kind==a2_content::ToolKind::Light&&tool.fuel.is_none()).unwrap().item;
        lit.players[P.index()].inventory.insert(torch,1);
        assert_eq!(lit.apply(P,Turn {acts:vec![Act::Light {kind:torch}],action:Action::Wait {minutes:1}}).act_failures,Vec::new());
        dark.time=dark.time.plus_minutes(60);lit.time=lit.time.plus_minutes(60);dark.dungeon_nerve(&[P],place,60);lit.dungeon_nerve(&[P],place,60);
        assert_eq!(dark.players[P.index()].nerve.stress,lit.players[P.index()].nerve.stress*2);
        lit.time=lit.players[P.index()].nerve.course.light_until.plus_minutes(60);let before=lit.players[P.index()].nerve.stress;lit.dungeon_nerve(&[P],place,60);
        assert_eq!(lit.players[P.index()].nerve.stress-before,dark.players[P.index()].nerve.stress);
    }
    #[test]
    fn a_crossing_names_its_actual_strain_event() {
        let mut world=world(true);cross(&mut world,20);
        let source=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::NerveStrained)).unwrap();
        assert_eq!(source.second,Some(i32::from(cause(&world).0)));
        for event in world.chronicle.iter().filter(|event|matches!(world.content.runtime.chronicle_name(event.kind),Some(ChronicleName::LevelReached|ChronicleName::Held))) {assert!(event.reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Event(source.id)));}
    }
    #[test]
    fn pushing_on_is_remembered_and_turning_back_is_a_nerve_event() {
        let mut world=world(true);world.join_party(P,Q).unwrap();let party=world.players[P.index()].party.unwrap();
        let below=world.content.locations.iter().find(|place|place.kind==a2_content::LocationKind::Labyrinth).unwrap().id;
        for id in [P,Q] {world.players[id.index()].body.location=below;}world.players[Q.index()].nerve.stress=60;
        world.ask_turn_back(Q).unwrap();world.nerve_party_choice(P,&Action::Explore);
        assert_eq!(world.players[Q.index()].nerve.course.ignored_by,Some(P));
        world.time=world.time.plus_minutes(61);world.strain_by(Q,cause(&world),20);
        let held=world.chronicle.iter().rev().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Held)).unwrap();
        assert!(held.reasons.iter().any(|reason|matches!(reason.reference,a2_protocol::ReasonRef::Event(event) if world.content.runtime.chronicle_name(world.chronicle[event.index()].kind)==Some(ChronicleName::PushedOn))));
        let home=world.content.locations.iter().find(|place|place.safe).unwrap().id;world.nerve_party_choice(P,&Action::Travel {to:home});
        assert_eq!(world.players[Q.index()].nerve.course.ignored_by,None);assert!(world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::TurnedBack)));
        assert!(world.parties[party.index()].members.contains(&Q));
    }
    #[test]
    fn a_snuffer_extinguishes_light_and_camp_needs_food_fire_song_or_a_known_quiet_room() {
        let mut world=world(true);let trap=world.content.traps.iter().find(|trap|trap.kind==a2_content::TrapKind::Snuffer).unwrap().clone();
        world.players[P.index()].nerve.stress=50;world.players[P.index()].nerve.course.light_until=world.time.plus_minutes(180);world.players[P.index()].nerve.course.fire_until=world.time.plus_minutes(180);
        world.trap_nerve(P,&[P,Q],&trap,trap.location);assert_eq!(world.players[P.index()].nerve.course.light_until,world.time);assert!(world.players[P.index()].nerve.stress>50);assert!(world.players[Q.index()].nerve.stress>0);
        for id in [P,Q] {world.players[id.index()].conditions.clear();}let before=world.players[P.index()].nerve.stress;
        world.camp_nerve(&[P],trap.location,60);assert_eq!(world.players[P.index()].nerve.stress,before);
        world.players[P.index()].nerve.course.fire_until=world.time.plus_minutes(180);world.camp_nerve(&[P],trap.location,60);assert_eq!(world.players[P.index()].nerve.stress,before-world.content.nerve.camp_eases);
        let quiet=world.content.hidden_rooms.iter().find(|room|room.holds==a2_content::RoomHolds::Quiet).unwrap().clone();world.learn(P,crate::state::Belief {key:crate::state::FactKey {kind:world.content.runtime.fact(a2_content::runtime::FactName::HiddenRoom).unwrap(),a:u32::from(quiet.id.0),b:0},value:1,confidence:Permille::ONE,source:crate::state::Source::Observed,hops:0,learned:world.time,contested:false});
        let before=world.players[P.index()].nerve.stress;world.camp_nerve(&[P],quiet.location,60);assert_eq!(world.players[P.index()].nerve.stress,before-world.content.nerve.quiet_eases);
    }
    #[test]
    fn a_wake_is_a_paid_shared_hour_and_eases_every_friend_who_stays() {
        let mut world=world(true);let dead=PlayerId(2);let death=world.record(Receipt::Death {who:dead,cause:DeathCause::Combatant(Combatant::Monster(MonsterId(0))),danger:None,believed_danger:None},world.players[dead.index()].body.location);
        world.players[dead.index()].life=crate::state::Life::Dead {at:world.time,event:death};
        for id in [P,Q] {world.players[id.index()].relations.push(Relationship {fights:0,to:dead,familiarity:Permille::ONE,trust:Signed::new(700),affinity:Signed::new(700),respect:Permille::ONE,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:true,occupation:None});world.players[id.index()].nerve.stress=50;world.players[id.index()].nerve.leisure.mourning_until=7;}
        let before=world.players[P.index()].wallet;let report=world.apply(P,Turn {acts:Vec::new(),action:Action::KeepWake {dead}});assert_eq!(report.action_failure,None);
        world.time=world.time.plus_minutes(60);world.complete_episode(P);
        assert_eq!(world.players[P.index()].wallet,before-u32::from(world.content.nerve.wake_cost));
        for id in [P,Q] {assert!(world.players[id.index()].nerve.stress<50);assert_eq!(world.players[id.index()].nerve.leisure.mourning_until,0);}
        assert!(world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::WakeKept)));
        world.ledger.validate(&world.ledger_holdings()).unwrap();
    }
    #[test]
    fn authored_social_episode_duration_completes_a_paid_wake() {
        let mut world=world(true);let dead=PlayerId(2);
        let verb=world.content.runtime.verb(VerbName::KeepWake).unwrap();
        std::sync::Arc::make_mut(&mut world.content).verbs[verb.index()].max_minutes=30;
        let death=world.record(Receipt::Death {who:dead,cause:DeathCause::Combatant(Combatant::Monster(MonsterId(0))),danger:None,believed_danger:None},world.players[dead.index()].body.location);
        world.players[dead.index()].life=crate::state::Life::Dead {at:world.time,event:death};
        for person in [P,Q] {
            world.players[person.index()].relations.push(Relationship {fights:0,to:dead,familiarity:Permille::ONE,trust:Signed::new(700),affinity:Signed::new(700),respect:Permille::ONE,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:true,occupation:None});
            world.players[person.index()].nerve.stress=50;world.players[person.index()].nerve.leisure.mourning_until=7;
        }
        let before=world.players[P.index()].wallet;
        let report=world.apply(P,Turn {acts:Vec::new(),action:Action::KeepWake {dead}});
        assert_eq!(report.action_failure,None);
        assert_eq!(world.players[P.index()].activity.as_ref().unwrap().ends,world.time.plus_minutes(30));
        world.time=world.time.plus_minutes(30);world.complete_episode(P);
        assert_eq!(world.players[P.index()].wallet,before-u32::from(world.content.nerve.wake_cost));
        for person in [P,Q] {assert!(world.players[person.index()].nerve.stress<50);assert_eq!(world.players[person.index()].nerve.leisure.mourning_until,0);}
        assert!(world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::WakeKept)));
        world.ledger.validate(&world.ledger_holdings()).unwrap();
    }
    #[test]
    fn standing_strain_enforces_a_lower_memory_bound_at_the_crossing() {
        let mut world=world(false);let limit=world.belief_limit(P);world.players[P.index()].beliefs=(0..limit).map(|raw|crate::state::Belief {key:crate::state::FactKey {kind:FactKindId(0),a:u32::try_from(raw).unwrap(),b:0},value:1,confidence:Permille::new(500),source:crate::state::Source::Told(Q),hops:1,learned:world.time,contested:false}).collect();
        cross(&mut world,100);assert!(world.belief_limit(P)<limit);assert_eq!(world.players[P.index()].beliefs.len(),world.belief_limit(P));
    }
    #[test]
    fn a_night_of_drinking_and_gambling_spends_on_pastimes_without_inventing_goods() {
        let mut world=world(true);let source=cause(&world);
        for effect in [NerveEffect::Drink,NerveEffect::Gamble] {let row=world.content.nerve_entries.iter().find(|row|row.effect==effect).unwrap().clone();let before=world.players[P.index()].wallet;let event=world.record(Receipt::Broke {who:P,entry:row.id,strain:source},world.players[P.index()].body.location);world.nerve_outcome(P,&row,event);assert!(world.players[P.index()].wallet<before);world.ledger.validate(&world.ledger_holdings()).unwrap();}
        let alcohol=world.content.fare.as_ref().unwrap().alcohol;assert!(world.habit_level(P,alcohol)>=world.content.habits[alcohol.index()].tolerance_at);assert_eq!(world.players[P.index()].nerve.course.drink_return,world.content.leisure.strain_of(world.cause_named("drink-return").unwrap()));
    }
    #[test]
    fn wandering_cancels_the_plan_and_its_causal_reference_together() {
        let mut world=world(true);let method=MethodId(0);
        world.players[P.index()].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method,step:0,steps:a2_base::FixedVec::new(),last_step_at:world.time,assumptions:a2_base::FixedVec::new(),utility:0,started:world.time,protected_until:world.time,failures:0,reasons:a2_base::FixedVec::new()}).into();
        let adopted=world.record(Receipt::IntentionChange {planner:P,active:1,method:Some(method)},world.players[P.index()].body.location);world.players[P.index()].mind.intention.record_adoption(adopted);
        world.validate_invariants().unwrap();
        let row=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::Wander).unwrap().clone();let source=cause(&world);
        let broke=world.record(Receipt::Broke {who:P,entry:row.id,strain:source},world.players[P.index()].body.location);
        world.nerve_outcome(P,&row,broke);
        world.validate_invariants().unwrap();
        assert!(world.players[P.index()].mind.intention.is_none());assert!(world.players[P.index()].mind.intention.receipt().is_none());
        let cancelled=world.chronicle.iter().rev().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::IntentionChange)).unwrap();
        assert_eq!((cancelled.value,cancelled.second),(0,None));assert!(cancelled.reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Event(broke)));
        assert_eq!(World::restore(&world.content,&world.battle,&world.snapshot()).unwrap().hash(),world.hash());
    }
    #[test]
    fn walking_out_ends_a_band_membership_with_the_fear_reason() {
        let mut world=world(true);
        world.propose(P,Q,a2_protocol::Proposal::Membership,None).unwrap();
        let message=*world.players[Q.index()].standing.inbox.last().unwrap();world.reply(Q,message,true).unwrap();
        let group=world.players[P.index()].group.unwrap().group;
        world.leave_party(P);assert!(world.players[P.index()].party.is_none());
        let row=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::WalkOut).unwrap().clone();
        assert!(world.nerve_eligible(P,&row));
        let source=cause(&world);let event=world.record(Receipt::Broke {who:P,entry:row.id,strain:source},world.players[P.index()].body.location);
        world.nerve_outcome(P,&row,event);
        assert!(world.players[P.index()].group.is_none());assert_eq!(world.groups[group.index()].members,vec![Q]);
        assert!(world.chronicle.iter().any(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::GroupLeft)&&event.actors==[P]&&event.second==Some(a2_protocol::GroupLeaveReason::Fear as i32)));
        world.validate_groups().unwrap();world.ledger.validate(&world.ledger_holdings()).unwrap();world.validate_invariants().unwrap();
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();assert_eq!(restored.hash(),world.hash());
    }
    #[test]
    fn collapse_precedes_overlapping_wandering_until_it_expires() {
        let mut world=world(false);
        let collapsed=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::Collapse).unwrap().clone();
        let wandered=world.content.nerve_entries.iter().find(|row|row.effect==NerveEffect::Wander).unwrap().clone();
        let source=cause(&world);
        let event=world.record(Receipt::Broke {who:P,entry:collapsed.id,strain:source},world.players[P.index()].body.location);
        world.nerve_outcome(P,&collapsed,event);
        let collapse_until=world.players[P.index()].nerve.course.collapse_until;
        world.time=SimTime((collapse_until-1)*a2_base::time::MINUTES_PER_DAY-a2_base::time::T0_MINUTE_OF_DAY);
        assert!(world.nerve_eligible(P,&wandered));
        let event=world.record(Receipt::Broke {who:P,entry:wandered.id,strain:source},world.players[P.index()].body.location);
        world.nerve_outcome(P,&wandered,event);
        assert!(world.players[P.index()].nerve.course.wandering_until>collapse_until);
        let to=world.content.edges.iter().filter(|edge|!edge.hidden&&world.edge_open(edge)).find_map(|edge|{
            let here=world.players[P.index()].body.location;
            let to=if edge.from==here {edge.to} else if edge.to==here {edge.from} else {return None;};
            (!world.content.locations[to.index()].safe).then_some(to)
        }).unwrap();
        let turn=|action|Turn {acts:Vec::new(),action};
        assert_eq!(world.apply(P,turn(Action::Travel {to})).action_failure,Some(a2_protocol::Failure::NotAllowedHere));
        assert_eq!(world.apply(P,turn(Action::Rest {hours:1})).action_failure,None);
        world.players[P.index()].activity=None;
        world.time=SimTime(collapse_until*a2_base::time::MINUTES_PER_DAY-a2_base::time::T0_MINUTE_OF_DAY);
        assert_eq!(world.apply(P,turn(Action::Rest {hours:1})).action_failure,Some(a2_protocol::Failure::NotAllowedHere));
        assert_eq!(world.apply(P,turn(Action::Travel {to})).action_failure,None);
    }
    #[test]
    fn held_nerve_is_witnessed_as_a_deed_and_karma_leans_the_hold_draw() {
        let mut world=world(true);cross(&mut world,20);
        let deed=world.content.deeds.iter().find(|deed|deed.name=="held-nerve").unwrap().id;
        assert!(world.players[P.index()].renown.deeds[deed.index()]>0);
        let kind=world.content.runtime.fact(a2_content::runtime::FactName::Deed).unwrap();
        assert!(world.players[Q.index()].beliefs.iter().any(|held|held.key==crate::state::FactKey {kind,a:P.0,b:u32::from(deed.0)}&&held.confidence==Permille::ONE));
        let draw=|world:&World|world.chance(DrawKind::NerveHold,P,0,0,Odds::roll(Permille::new(500)));
        world.players[P.index()].renown.karma=world.content.renown.karma_limit;let good=draw(&world);
        world.players[P.index()].renown.karma=-world.content.renown.karma_limit;let bad=draw(&world);
        assert_eq!((good.lean,bad.lean),(15,-15));
        assert_eq!((good.odds,bad.odds),(crate::chance::DrawOdds::Roll(Permille::new(515)),crate::chance::DrawOdds::Roll(Permille::new(485))));
    }
    #[test]
    fn drinking_return_is_delayed_and_inspiration_ease_can_rearm_a_level() {
        let mut world=world(true);world.players[P.index()].nerve.stress=40;world.players[P.index()].nerve.course.armed=0;world.players[P.index()].nerve.course.drink_return=10;
        world.daily_nerve(P);assert_eq!(world.players[P.index()].nerve.stress,50);assert_eq!(world.players[P.index()].nerve.course.drink_return,0);
        world.ease_nerve(P,40);assert_ne!(world.players[P.index()].nerve.course.armed&2,0);
    }
}

impl World {
    pub(crate) fn break_nerve_duties(&mut self,id:PlayerId) {
        let until=self.players[id.index()].nerve.leisure.withdrawn_until.saturating_mul(a2_base::time::MINUTES_PER_DAY);
        let owed:Vec<_>=self.players[id.index()].standing.commitments.iter().copied().flat_map(|cid|self.standing.commitments[cid.index()].obligations.iter().enumerate().filter(move |(_,owed)|owed.who==id&&owed.status==crate::state::OStatus::Pending).map(move |(at,_)|(cid,at))).filter(|(cid,_)|self.standing.commitments[cid.index()].window.start.0<until).collect();
        for (cid,at) in owed {self.terminal_obligation(cid,at,crate::state::OStatus::Broken(crate::state::BreakReason::NoShow));}
    }
}

impl World {
    pub(crate) fn ask_turn_back(&mut self,id:PlayerId)->Result<(),a2_protocol::Failure> {
        let player=&self.players[id.index()];let party=player.party.ok_or(a2_protocol::Failure::NotAllowedHere)?;let leader=self.parties[party.index()].leader;
        if leader==id||self.nerve_level(id)<3||self.depth_of(player.body.location)==0||player.nerve.course.asked_turnback {return Err(a2_protocol::Failure::NotAllowedHere);}
        self.players[id.index()].nerve.course.asked_turnback=true;
        self.record(Receipt::TurnBackAsked {who:id,leader,level:i32::from(self.nerve_level(id))},self.players[id.index()].body.location);Ok(())
    }
}

impl World {
    fn wake_guests(&self,id:PlayerId,dead:PlayerId)->Vec<PlayerId> {
        let here=self.players[id.index()].body.location;self.players.iter().filter(|person|person.is_alive()&&person.body.location==here&&(person.id==id||person.activity.as_ref().is_none_or(|activity|matches!(activity.action,a2_protocol::Action::Relax {..}|a2_protocol::Action::Rest {..}|a2_protocol::Action::Wait {..}|a2_protocol::Action::HangOut {..})))&&person.relations.iter().any(|tie|tie.to==dead&&tie.affinity.get()>=self.content.leisure.company_from)).map(|person|person.id).collect()
    }
}

impl World {
    pub(crate) fn validate_nerve(&self,id:PlayerId)->Result<(),String> {
        let player=&self.players[id.index()];let course=&player.nerve.course;
        if !self.content.nerve.levels.is_empty()&&player.nerve.stress>100 {return Err("stress leaves its 0..100 scale".into());}
        if course.armed&!31!=0||course.highest>5||course.dungeon_strain_remainder>=60_000||course.recent.len()>16||course.recent.windows(2).any(|pair|pair[0].minute>pair[1].minute) {return Err("nerve bounds violated".into());}
        for line in &course.recent {if line.minute>self.time.0||line.cause.is_some_and(|cause|cause.index()>=self.content.stress_causes.len()) {return Err("nerve ledger names an unknown source or future time".into());}}
        for (at,mark) in course.marks.iter().enumerate() {let row=self.content.nerve_entries.get(mark.entry.index()).ok_or("nerve mark names an unknown entry")?;if !(1..=3).contains(&mark.grade)||mark.day>self.time.day()||mark.cause.index()>=self.content.stress_causes.len()||player.nerve.leisure.level(row.mark)<mark.grade||course.marks[..at].iter().any(|earlier|self.content.nerve_entries[earlier.entry.index()].mark==row.mark&&earlier.grade==mark.grade) {return Err("nerve mark provenance violated".into());}}
        Ok(())
    }
}
