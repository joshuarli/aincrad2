//! The day of someone in town whom nothing reaches, passed without deciding it.
use a2_base::{Permille,SimTime};
use a2_base::ids::PlayerId;
use a2_base::time::MINUTES_PER_HOUR;
use a2_content::runtime::GoalName;
use a2_protocol::{Action,Proposal,Turn};
use serde::{Deserialize,Serialize};
use crate::state::CPhase;
use crate::tuning_trace::{SkillLearningSource,TuningEvent};
use crate::World;

const MORNING:u32=6*MINUTES_PER_HOUR;
const EVENING:u32=21*MINUTES_PER_HOUR;
const WAKE_BEFORE_COMMITMENT:u32=MINUTES_PER_HOUR;
const SHORTEST_WAIT:u32=30;

#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct Settling {
    last_decided:Option<SimTime>,
    settled_since:Option<SimTime>,
}

impl World {
    /// Credits a settled stretch that has ended and, while the person may still be settled, passes
    /// their next stretch: a wait by day, a rest by night. None leaves the turn to be decided in full.
    pub(crate) fn settle(&mut self,player:PlayerId)->Option<Turn> {
        if let Some(since)=self.players[player.index()].settling.settled_since.take() {self.credit_settled(player,self.time.0-since.0);}
        let settled=self.settled_action(player).and_then(|action|{
            let by_day=matches!(action,Action::Wait {..});
            let turn=Turn {acts:Vec::new(),action};
            self.apply(player,turn.clone()).action_failure.is_none().then(||{
                if by_day {self.players[player.index()].settling.settled_since=Some(self.time);}
                turn
            })
        });
        if settled.is_none() {self.players[player.index()].settling.last_decided=Some(self.time);}
        settled
    }

    fn settled_action(&self,player:PlayerId)->Option<Action> {
        let every=u32::from(self.content.tuning.settle_full_every);
        let person=&self.players[player.index()];
        if every==0||person.settling.last_decided.is_none_or(|at|self.time.0-at.0>=every) {return None;}
        let career=&self.content.careers[person.mind.career?.index()];
        let day=career.settled.as_ref()?;
        let location=person.body.location;
        let floor=self.content.runtime.floor_of(location);
        let fields_top=self.content.runtime.fields_top(floor,self.content.locations.len()).unwrap_or_else(||self.content.locations.iter().filter(|place|!place.safe&&self.content.runtime.floor_of(place.id)==floor).map(|place|place.level_max).max().unwrap_or(0));
        let goes_to_the_boss=person.mind.goals.iter().any(|goal|self.content.runtime.goal_name(goal.kind)==Some(GoalName::ClearBoss));
        let front=self.content.floors.iter().find(|held|held.boss.is_none_or(|boss|self.bosses[boss.index()].fallen.is_none())).map_or(u8::MAX,|held|held.number);
        if floor>=front&&!day.at_the_front {return None;}
        if !self.content.locations[location.index()].safe||person.party.is_some()||person.raid.is_some()||goes_to_the_boss
            ||u16::from(person.body.level)>u16::from(fields_top)
            ||person.standing.inbox.iter().any(|id|!self.standing.messages[id.index()].read) {return None;}
        let minute=self.time.minute_of_day();
        let night=!(MORNING..EVENING).contains(&minute);
        let ends=if night {(MORNING+a2_base::time::MINUTES_PER_DAY-minute)%a2_base::time::MINUTES_PER_DAY} else {EVENING-minute};
        let mut until=self.time.0+ends;
        for id in &person.standing.commitments {
            let promise=self.standing.commitments.get(id.index()).expect("commitment ID is valid");
            if matches!(promise.phase,CPhase::Open|CPhase::Proposed)&&!matches!(promise.proposal,Proposal::Membership) {until=until.min(promise.window.start.0.saturating_sub(WAKE_BEFORE_COMMITMENT));}
        }
        let minutes=until.saturating_sub(self.time.0).min(u32::from(self.content.tuning.max_episode_minutes));
        if night {(minutes>=MINUTES_PER_HOUR).then(||Action::Rest {hours:u8::try_from(minutes/MINUTES_PER_HOUR).expect("a night's rest fits")})}
        else {(minutes>=SHORTEST_WAIT).then(||Action::Wait {minutes:u16::try_from(minutes).expect("a day's wait fits")})}
    }

    fn credit_settled(&mut self,player:PlayerId,minutes:u32) {
        let person=&self.players[player.index()];
        let Some(career)=person.mind.career else {return;};
        let Some(rates)=self.content.careers[career.index()].settled.clone() else {return;};
        let share=|per_day:u16|u32::try_from(a2_base::fixed::mul_div(i64::from(per_day),i64::from(minutes),i64::from(a2_base::time::MINUTES_PER_DAY))).expect("a settled credit fits");
        let (xp,col,skill)=(share(rates.xp),share(rates.col),share(rates.skill));
        if xp>0 {self.gain_xp(player,xp);}
        if col>0 {
            let wallet=&mut self.players[player.index()].wallet;*wallet=wallet.checked_add(col).expect("wallet fits");
            self.money_sources+=u64::from(col);self.ledger.money_source(crate::ledger::MoneySource::Settled,u64::from(col));
        }
        if skill>0 && let Some(slot)=self.content.careers[career.index()].slot {
            let (before,after)={let held=self.players[player.index()].proficiency.entry(slot).or_insert(Permille::ZERO);let before=held.get();*held=Permille::new((i32::from(before)+i32::try_from(skill).expect("a skill credit fits")).min(Permille::ONE.get().into()));(before,held.get())};
            if self.tuning_trace.is_some() {
                self.tuning_event(TuningEvent::SkillGain {time:self.time,player,skill:slot,before,after,source:SkillLearningSource::Settled,practice_minutes:Some(minutes)});
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{CareerId,PartyId,SkillId,LocationId};
    use a2_content::{CareerDef,SettledDay};

    fn settled_world(rates:Option<SettledDay>)->World {
        let mut content=crate::tests::fixture();
        content.tuning.settle_full_every=720;
        content.careers.push(CareerDef {id:CareerId(0),name:"keeper".into(),slot:Some(SkillId(1)),goals:Vec::new(),considerations:Vec::new(),settled:rates});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
        for person in &mut world.players {person.mind.career=Some(CareerId(0));person.settling.last_decided=Some(world.time);person.slots[1]=Some(SkillId(1));}
        world
    }
    fn rates()->Option<SettledDay> {Some(SettledDay {xp:1440,col:1440,skill:1440,at_the_front:true})}

    #[test]
    fn a_settled_day_is_passed_without_a_decision_and_credited_by_the_minute() {
        let mut world=settled_world(rates());
        let (start,wallet)=(world.time,world.players[0].wallet);
        assert_eq!(start.minute_of_day(),18*MINUTES_PER_HOUR);
        let turn=world.settle(PlayerId(0)).expect("a person in town with nothing to answer is settled");
        assert_eq!(turn.action,Action::Wait {minutes:180},"the day's stretch ends at evening");
        world.run_until(SimTime(start.0+180));
        let person=&world.players[0];
        assert_eq!(person.proficiency[&SkillId(1)],Permille::new(180));
        assert!(person.body.level>1||person.body.xp>0);
        assert!(person.wallet>=wallet+180-u32::from(world.content.locations[0].inn_price));
        assert!(matches!(person.activity.as_ref().map(|activity|&activity.action),Some(Action::Rest {hours:6})),"the night is a rest");
    }

    #[test]
    fn the_front_floor_settles_only_careers_that_may_be_settled_there() {
        use a2_base::ids::{BossId,ItemKindId,MonsterId};
        for (fallen,at_the_front,settled) in [(false,false,false),(false,true,true),(true,false,false),(true,true,true)] {
            let mut content=crate::tests::fixture();
            content.tuning.settle_full_every=720;
            content.careers.push(CareerDef {id:CareerId(0),name:"keeper".into(),slot:None,goals:Vec::new(),considerations:Vec::new(),settled:Some(SettledDay {xp:0,col:0,skill:0,at_the_front})});
            content.bosses.push(a2_content::BossDef {id:BossId(0),name:"Lord".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:1,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:0});
            let floor=|number,locations,boss|a2_content::FloorDef {number,locations,monsters:Vec::new(),boss,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
            content.floors=vec![floor(1,Vec::new(),Some(BossId(0))),floor(2,vec![LocationId(0),LocationId(1)],None)];
            content.resolve_runtime().unwrap();
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
            world.players[0].mind.career=Some(CareerId(0));world.players[0].settling.last_decided=Some(world.time);
            if fallen {world.bosses[0].fallen=Some((world.time,PlayerId(1)));}
            assert_eq!(world.settle(PlayerId(0)).is_some(),settled,"first boss fallen {fallen}, may be settled at the front {at_the_front}");
        }
    }

    #[test]
    fn nobody_is_settled_who_has_to_decide() {
        let excluded:[(&str,fn(&mut World)) ;7]=[
            ("the layer is off",|world|{std::sync::Arc::make_mut(&mut world.content).tuning.settle_full_every=0;}),
            ("no full decision yet",|world|world.players[0].settling.last_decided=None),
            ("the full decision is due",|world|world.players[0].settling.last_decided=Some(SimTime(world.time.0.saturating_sub(720)))),
            ("outgrown the fields here",|world|world.players[0].body.level=4),
            ("in a party",|world|world.players[0].party=Some(PartyId(0))),
            ("out in a field",|world|world.players[0].body.location=LocationId(1)),
            ("a career with no settled day",|world|std::sync::Arc::make_mut(&mut world.content).careers[0].settled=None),
        ];
        for (why,exclude) in excluded {
            let mut world=settled_world(rates());
            world.time=SimTime(world.time.0+720);world.players[0].settling.last_decided=Some(SimTime(world.time.0-60));
            exclude(&mut world);
            assert_eq!(world.settle(PlayerId(0)),None,"{why}");
            assert_eq!(world.players[0].settling.last_decided,Some(world.time),"{why}: a full decision is taken now");
        }
    }
}
