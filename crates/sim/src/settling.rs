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
/// From this many minutes between full decisions a world is accelerated: mail no longer makes someone waiting think their day over.
pub const ACCELERATED:u16=1440;

/// In an accelerated world a floor behind the front lives one day in this many in full, all its people on the same one,
/// and is settled for the others.
const TOWN_CYCLE:u32=4;

#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct Settling {
    last_decided:Option<SimTime>,
    settled_since:Option<SimTime>,
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
enum TownDay {Lived,Settled}

impl World {
    /// Credits a settled stretch that has ended and, while the person may still be settled, passes
    /// their next stretch: a wait by day, a rest by night. None leaves the turn to be decided in full.
    pub(crate) fn settle(&mut self,player:PlayerId)->Option<Turn> {
        let since=self.players[player.index()].settling.settled_since.take();
        if let Some(since)=since {self.credit_settled(player,self.time.0-since.0);}
        let town=self.town_day(player);
        let settled=self.settled_action(player,town).and_then(|action|{
            let by_day=matches!(action,Action::Wait {..});
            let turn=if town.is_none()||self.players[player.index()].standing.inbox.is_empty() {Turn {acts:Vec::new(),action:action.clone()}} else {self.answered(player,action.clone())};
            if town==Some(TownDay::Settled) {self.board(player);}
            self.apply(player,turn.clone()).action_failure.is_none().then(||{
                if by_day&&turn.action==action {self.players[player.index()].settling.settled_since=Some(self.time);}
                turn
            })
        }).or_else(||self.wait_on(player,since.is_some()));
        if settled.is_none() {self.players[player.index()].settling.last_decided=Some(self.time);}
        settled
    }

    /// Whether the floor someone is on is behind the front of an accelerated world, and lives this day in full or is settled.
    fn town_day(&self,player:PlayerId)->Option<TownDay> {
        if self.content.tuning.settle_full_every<ACCELERATED {return None;}
        let floor=self.content.runtime.floor_of(self.players[player.index()].body.location);
        if floor>=self.front() {return None;}
        // A day of the town goes from one morning to the next.
        let day=self.time.0.checked_sub(MORNING)?/a2_base::time::MINUTES_PER_DAY;
        Some(if (day+u32::from(floor)).is_multiple_of(TOWN_CYCLE) {TownDay::Lived} else {TownDay::Settled})
    }
    /// The first floor whose boss stands.
    fn front(&self)->u8 {
        self.content.floors.iter().find(|held|held.boss.is_none_or(|boss|self.bosses[boss.index()].fallen.is_none())).map_or(u8::MAX,|held|held.number)
    }
    /// Whether someone has their own reason to live a day their town is settled for: a wound to see to, or a way to go.
    fn has_to_live(&self,player:PlayerId)->bool {
        let person=&self.players[player.index()];
        let floor=self.content.runtime.floor_of(person.body.location);
        u64::from(person.body.hp)*2<u64::from(person.body.hp_max)||person.fighting.injuries.iter().any(|injury|injury.infected)
            ||person.nerve.course.collapse_until.max(person.nerve.course.wandering_until)>self.time.day()||person.romance.episode.is_some()
            ||person.mind.intention.as_ref().is_some_and(|plan|plan.steps.iter().any(|step|matches!(step,a2_protocol::BoundStep::Action(Action::Travel {to}) if self.content.runtime.floor_of(*to)>floor)))
    }
    /// What someone eats on a settled day, at the price their career's settled day already counts.
    fn board(&mut self,player:PlayerId) {
        if self.players[player.index()].larder.ate_today {return;}
        let Some(fed)=self.content.fare.as_ref().map(|fare|fare.fed) else {return;};
        self.players[player.index()].larder.ate_today=true;self.apply_condition(player,fed,1);
    }
    /// A turn that only answers what someone was sent and then goes on with `action`.
    fn answered(&mut self,player:PlayerId,action:Action)->Turn {
        let mind=self.players[player.index()].mind.status();let mut diagnostics=self.decision_scratch.take();
        let turn=crate::agent::answer_counted_view(&self.observe_view_minding(player,mind),&self.content,&diagnostics,action);
        self.tallies.merge(&mut diagnostics);self.decision_scratch.put(diagnostics);turn
    }

    fn settled_action(&self,player:PlayerId,town:Option<TownDay>)->Option<Action> {
        let every=u32::from(self.content.tuning.settle_full_every);
        let person=&self.players[player.index()];
        if every==0||town==Some(TownDay::Lived) {return None;}
        let town=town.is_some();
        if town&&self.has_to_live(player)||!town&&person.settling.last_decided.is_none_or(|at|self.time.0-at.0>=every) {return None;}
        let career=&self.content.careers[person.mind.career?.index()];
        let day=career.settled.as_ref()?;
        let location=person.body.location;
        let floor=self.content.runtime.floor_of(location);
        let fields_top=self.content.runtime.fields_top(floor,self.content.locations.len()).unwrap_or_else(||self.content.locations.iter().filter(|place|!place.safe&&self.content.runtime.floor_of(place.id)==floor).map(|place|place.level_max).max().unwrap_or(0));
        let goes_to_the_boss=person.mind.goals.iter().any(|goal|self.content.runtime.goal_name(goal.kind)==Some(GoalName::ClearBoss));
        let front=self.front();
        if floor>=front&&!day.at_the_front {return None;}
        if !self.content.locations[location.index()].safe||person.raid.is_some()||goes_to_the_boss {return None;}
        if !town&&(person.party.is_some()||u16::from(person.body.level)>u16::from(fields_top)
            ||person.standing.inbox.iter().any(|id|!self.standing.messages[id.index()].read)) {return None;}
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

    /// Takes up a wait that mail to someone of the company cut short, for as long as it had to run, once whoever got
    /// the mail has answered it. None when that is not what woke them, or the layer is not accelerated.
    fn wait_on(&mut self,player:PlayerId,settled:bool)->Option<Turn> {
        let every=self.content.tuning.settle_full_every;
        let person=&self.players[player.index()];
        if every<ACCELERATED||person.settling.last_decided.is_none_or(|at|self.time.0-at.0>=u32::from(every)) {return None;}
        if person.nerve.course.collapse_until.max(person.nerve.course.wandering_until)>self.time.day()||person.romance.episode.is_some() {return None;}
        let outcome=person.last_outcome.as_ref()?;
        let Action::Wait {minutes}=outcome.action else {return None;};
        let left=u32::from(minutes).checked_sub(outcome.minutes).filter(|&left|left>0)?;
        let mail=|who:PlayerId|self.players[who.index()].standing.inbox.last().is_some_and(|id|{let message=&self.standing.messages[id.index()];!message.read&&message.created==self.time});
        let (own,company)=(mail(player),self.group_members(player).into_iter().any(mail));
        if !own&&!company {return None;}
        let wait=Action::Wait {minutes:u16::try_from(left).expect("part of a wait fits")};
        let turn=if person.standing.inbox.is_empty() {Turn {acts:Vec::new(),action:wait.clone()}} else {self.answered(player,wait.clone())};
        self.apply(player,turn.clone()).action_failure.is_none().then(||{
            if settled&&turn.action==wait {self.players[player.index()].settling.settled_since=Some(self.time);}
            turn
        })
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

    /// Someone who has waited ten of sixty minutes when an offer to meet, one they turn down or take up, wakes them.
    fn interrupted(every:u16)->World {
        let mut world=settled_world(None);
        std::sync::Arc::make_mut(&mut world.content).tuning.settle_full_every=every;
        world.queue.clear();world.decision_queue.clear();
        for person in &mut world.players {person.activity=None;}
        assert!(world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        world.time=SimTime(world.time.0+10);
        let window=a2_protocol::Window {start:SimTime(world.time.0+300),end:SimTime(world.time.0+400)};
        world.propose(PlayerId(1),PlayerId(0),Proposal::Meet {at:LocationId(0),window},None).unwrap();
        assert!(world.players[0].activity.is_none(),"the offer ends the wait");
        world
    }

    #[test]
    fn in_an_accelerated_world_mail_is_answered_and_the_wait_goes_on() {
        let mut world=interrupted(ACCELERATED);let decided=world.players[0].settling.last_decided;
        let turn=world.settle(PlayerId(0)).expect("the mail is answered without a full decision");
        let accepted=turn.acts.iter().any(|act|matches!(act,a2_protocol::Act::Reply {accept:true,..}));
        assert!(turn.acts.iter().any(|act|matches!(act,a2_protocol::Act::Reply {..})));
        if !accepted {assert_eq!(turn.action,Action::Wait {minutes:50},"the rest of the wait");}
        assert!(world.players[0].standing.inbox.is_empty());assert!(world.players[0].activity.is_some());
        assert_eq!(world.players[0].settling.last_decided,decided,"no full decision was taken");
        world.validate_invariants().unwrap();
    }

    #[test]
    fn only_mail_that_has_just_come_lets_a_wait_go_on() {
        assert_eq!(interrupted(ACCELERATED-1).settle(PlayerId(0)),None,"the shipped layer decides anew");
        let excluded:[(&str,fn(&mut World));4]=[
            ("the mail came earlier",|world|world.time=SimTime(world.time.0+1)),
            ("the full decision is due",|world|world.players[0].settling.last_decided=Some(SimTime(world.time.0-u32::from(ACCELERATED)))),
            ("they were not waiting",|world|world.players[0].last_outcome.as_mut().unwrap().action=Action::Explore),
            ("the wait had run its length",|world|world.players[0].last_outcome.as_mut().unwrap().minutes=60),
        ];
        for (why,exclude) in excluded {let mut world=interrupted(ACCELERATED);exclude(&mut world);assert_eq!(world.settle(PlayerId(0)),None,"{why}");}
    }

    #[test]
    fn a_company_takes_up_its_shared_wait_again() {
        let mut world=settled_world(None);
        std::sync::Arc::make_mut(&mut world.content).tuning.settle_full_every=ACCELERATED;
        world.queue.clear();world.decision_queue.clear();
        for person in &mut world.players {person.activity=None;}
        world.join_party(PlayerId(1),PlayerId(0)).unwrap();world.queue.clear();
        assert!(world.apply(PlayerId(1),Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        world.time=SimTime(world.time.0+10);
        let window=a2_protocol::Window {start:SimTime(world.time.0+300),end:SimTime(world.time.0+400)};
        world.propose(PlayerId(1),PlayerId(0),Proposal::Meet {at:LocationId(0),window},None).unwrap();
        assert_eq!(world.settle(PlayerId(1)).map(|turn|turn.action),Some(Action::Wait {minutes:50}),"the leader had no mail and waits on");
        assert!(world.settle(PlayerId(0)).is_some(),"the member answers");
        let shared=world.players[1].activity.as_ref().unwrap().id;
        assert_eq!(world.players[0].activity.as_ref().unwrap().id,shared);
        world.validate_invariants().unwrap();
    }

    /// An accelerated world whose front is floor 2, with everyone in the town of floor 1 at noon of `day`.
    fn town_behind_the_front(day:u32)->World {
        use a2_base::ids::BossId;
        let mut content=crate::tests::fixture();
        content.tuning.settle_full_every=ACCELERATED;
        content.careers.push(CareerDef {id:CareerId(0),name:"keeper".into(),slot:None,goals:Vec::new(),considerations:Vec::new(),settled:Some(SettledDay {xp:0,col:0,skill:0,at_the_front:false})});
        let floor=|number,locations,boss|a2_content::FloorDef {number,locations,monsters:Vec::new(),boss,items:Vec::new(),vendors:Vec::new(),quests:Vec::new()};
        content.bosses.push(a2_content::BossDef {id:BossId(0),name:"Lord".into(),location:LocationId(1),phases:Vec::new(),sentinel:a2_base::ids::MonsterId(0),reward:a2_base::ids::ItemKindId(0),recommended_power:1,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:0});
        content.floors=vec![floor(1,vec![LocationId(0),LocationId(1)],Some(BossId(0))),floor(2,Vec::new(),None)];
        content.resolve_runtime().unwrap();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),3);
        world.bosses[0].fallen=Some((world.time,PlayerId(1)));
        world.queue.clear();world.decision_queue.clear();
        world.time=SimTime(day*a2_base::time::MINUTES_PER_DAY+12*MINUTES_PER_HOUR);
        for person in &mut world.players {person.mind.career=Some(CareerId(0));person.activity=None;}
        world
    }

    #[test]
    fn a_town_behind_the_front_lives_one_day_in_four_and_is_settled_for_the_rest() {
        let settled:Vec<bool>=(0..8).map(|day|town_behind_the_front(day).settle(PlayerId(0)).is_some()).collect();
        assert_eq!(settled,[true,true,true,false,true,true,true,false]);
        let mut production=town_behind_the_front(0);std::sync::Arc::make_mut(&mut production.content).tuning.settle_full_every=480;
        assert_eq!(production.settle(PlayerId(0)),None,"only an accelerated world settles towns");
        // Neither having outgrown the fields, nor company, nor a long time since the last full decision is a reason to live the day.
        let mut world=town_behind_the_front(0);world.players[0].body.level=40;world.join_party(PlayerId(0),PlayerId(1)).unwrap();
        assert_eq!(world.settle(PlayerId(0)).map(|turn|turn.action),Some(Action::Wait {minutes:u16::try_from((EVENING-12*MINUTES_PER_HOUR).min(u32::from(world.content.tuning.max_episode_minutes))).unwrap()}));
        assert!(world.settle(PlayerId(1)).is_some(),"and so does whoever is with them");
    }

    #[test]
    fn who_has_a_reason_lives_the_day_their_town_is_settled_for() {
        let reasons:[(&str,fn(&mut World));4]=[
            ("badly hurt",|world|world.players[0].body.hp=world.players[0].body.hp_max/2-1),
            ("out in a field",|world|world.players[0].body.location=LocationId(1)),
            ("a broken nerve",|world|world.players[0].nerve.course.collapse_until=world.time.day()+1),
            ("no settled day",|world|std::sync::Arc::make_mut(&mut world.content).careers[0].settled=None),
        ];
        for (why,change) in reasons {let mut world=town_behind_the_front(0);change(&mut world);assert_eq!(world.settle(PlayerId(0)),None,"{why}");}
    }
}
