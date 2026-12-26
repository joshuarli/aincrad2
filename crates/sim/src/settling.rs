//! The day of someone in town whom nothing reaches, passed without deciding it.
use a2_base::{Permille,SimTime};
use a2_base::ids::{LocationId,PlayerId};
use a2_base::time::MINUTES_PER_HOUR;
use a2_content::runtime::GoalName;
use a2_protocol::{Action,Proposal,Turn};
use serde::{Deserialize,Serialize};
use crate::state::{CPhase,Commitment,Duty,OStatus};
use crate::tuning_trace::{SkillLearningSource,TuningEvent};
use crate::World;

const MORNING:u32=6*MINUTES_PER_HOUR;
const EVENING:u32=21*MINUTES_PER_HOUR;
const WAKE_BEFORE_COMMITMENT:u32=MINUTES_PER_HOUR;
const SHORTEST_WAIT:u32=30;
/// From this many minutes between full decisions a world is accelerated: mail no longer makes someone waiting think their day over.
pub const ACCELERATED:u16=1440;
/// An accelerated world that settles nobody who climbs. The minute more only tells the two apart, so that one setting still names a profile.
pub const SELECTIVE:u16=ACCELERATED+1;
/// How many levels short of the next boss's ask someone may be and still count as climbing, whatever their career.
const CLIMBING_WITHIN:u16=6;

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

/// How a promise falling due is kept without thinking about it.
enum Kept {Going(LocationId),There(SimTime)}

impl World {
    /// Credits a settled stretch that has ended and, while the person may still be settled, passes
    /// their next stretch: a wait by day, a rest by night. None leaves the turn to be decided in full.
    pub(crate) fn settle(&mut self,player:PlayerId)->Option<Turn> {
        let since=self.players[player.index()].settling.settled_since.take();
        if let Some(since)=since {self.credit_settled(player,self.time.0-since.0);}
        if self.content.tuning.settle_full_every==SELECTIVE&&self.climbs(player) {self.players[player.index()].settling.last_decided=Some(self.time);return None;}
        let town=self.town_day(player);
        let settled=self.settled_action(player,town).and_then(|action|{
            let by_day=matches!(action,Action::Wait {..});
            let turn=if town.is_none()||self.players[player.index()].standing.inbox.is_empty()||self.just_answered(player) {Turn {acts:Vec::new(),action:action.clone()}} else {self.answered(player,action.clone())};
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
        // From midnight to midnight: a settled night runs on into the morning of a lived day, and whoever is up at the end of one goes to bed.
        let day=self.time.day().checked_sub(1)?;
        Some(if (day+u32::from(floor)).is_multiple_of(TOWN_CYCLE) {TownDay::Lived} else {TownDay::Settled})
    }
    /// Whether someone, or anyone in their company, lives by going out to fight or is near the level the next boss asks.
    /// What they gain and what they risk is lived in a selective world and never credited.
    fn climbs(&self,player:PlayerId)->bool {
        let ask=self.content.runtime.boss_order().iter().find(|boss|self.bosses[boss.index()].fallen.is_none()).map_or(u16::MAX,|boss|self.content.bosses[boss.index()].raid_min_level);
        let climber=|id:PlayerId|{
            let person=&self.players[id.index()];
            u16::from(person.body.level).saturating_add(CLIMBING_WITHIN)>=ask
                ||person.mind.career.is_some_and(|career|self.content.careers[career.index()].settled.as_ref().is_some_and(|day|!day.at_the_front))
        };
        climber(player)||self.group_members(player).into_iter().any(climber)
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
    /// Whether someone has just said yes to something and it could not be: they leave it rather than say so again each minute.
    fn just_answered(&self,player:PlayerId)->bool {
        self.players[player.index()].last_outcome.as_ref().is_some_and(|last|matches!(last.action,Action::Wait {minutes:1})&&last.minutes==1)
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
            // Most of what a person was ever party to is over, which is seen without reading it.
            let Some(promise)=self.standing.commitments.get_pending(id.index()).filter(|promise|!matches!(promise.proposal,Proposal::Membership)) else {continue;};
            let wakes=promise.window.start.0.saturating_sub(WAKE_BEFORE_COMMITMENT);
            if !town||wakes>self.time.0 {until=until.min(wakes);continue;}
            match self.kept_by_rule(player,&promise)? {
                Kept::Going(to)=>return Some(Action::Travel {to}),
                Kept::There(over)=>until=until.min(over.0.max(self.time.0+1)),
            }
        }
        let minutes=until.saturating_sub(self.time.0).min(u32::from(self.content.tuning.max_episode_minutes));
        if town&&minutes<MINUTES_PER_HOUR {return Some(Action::Wait {minutes:u16::try_from(minutes).expect("part of an hour fits")});}
        if night {(minutes>=MINUTES_PER_HOUR).then(||Action::Rest {hours:u8::try_from(minutes/MINUTES_PER_HOUR).expect("a night's rest fits")})}
        else {(minutes>=SHORTEST_WAIT).then(||Action::Wait {minutes:u16::try_from(minutes).expect("a day's wait fits")})}
    }

    /// What a promise falling due asks of someone on a settled day, when being there is all that is left for them to do:
    /// to go to the place, one road away and safe, or to stay at it until the time is over. None when it asks for more.
    fn kept_by_rule(&self,player:PlayerId,promise:&Commitment)->Option<Kept> {
        let here=self.players[player.index()].body.location;
        if promise.phase==CPhase::Proposed {return Some(Kept::There(promise.window.end));}
        if crate::relationships::romantic(&promise.proposal)||!promise.obligations.iter().filter(|duty|duty.who==player&&duty.status==OStatus::Pending).all(|duty|match &duty.duty {
            Duty::BePresent=>true,
            Duty::Pay(due)=>self.players[player.index()].wallet>=*due,
            Duty::Give(bundle)=>self.validate_bundle(player,&self.order_goods(promise,player,bundle)).is_ok(),
            _=>false,
        }) {return None;}
        match promise.location {
            Some(at) if at!=here=>{
                let place=&self.content.locations[at.index()];
                (place.safe&&self.content.runtime.floor_of(at)==self.content.runtime.floor_of(here)&&self.edge_between(here,at).is_some_and(|road|!road.hidden)).then_some(Kept::Going(at))
            },
            _=>Some(Kept::There(promise.window.end)),
        }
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
        // A settled town's day is credited whole over its waking hours, and what it taught at what a level costs by now.
        let town=self.content.tuning.settle_full_every>=ACCELERATED&&self.content.runtime.floor_of(person.body.location)<self.front();
        let (day,level)=if town {(EVENING-MORNING,person.body.level)} else {(a2_base::time::MINUTES_PER_DAY,1)};
        let share=|per_day:u16|u32::try_from(a2_base::fixed::mul_div(i64::from(per_day),i64::from(minutes),i64::from(day))).expect("a settled credit fits");
        let cost=|level:u8|i64::from(self.content.tuning.xp_to_next(level));
        let xp=u32::try_from(a2_base::fixed::mul_div(i64::from(share(rates.xp)),cost(level),cost(1).max(1))).expect("a settled credit fits");
        let (col,skill)=(share(rates.col),share(rates.skill));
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

    /// An accelerated world whose front is floor 2, with everyone in the town of floor 1 at noon of `day`, the first of them 1.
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
        world.time=SimTime(day*a2_base::time::MINUTES_PER_DAY+12*MINUTES_PER_HOUR-a2_base::time::T0_MINUTE_OF_DAY);
        for person in &mut world.players {person.mind.career=Some(CareerId(0));person.activity=None;}
        world
    }

    #[test]
    fn a_town_behind_the_front_lives_one_day_in_four_and_is_settled_for_the_rest() {
        let settled:Vec<bool>=(1..9).map(|day|town_behind_the_front(day).settle(PlayerId(0)).is_some()).collect();
        assert_eq!(settled,[true,true,true,false,true,true,true,false]);
        for (hours,lived) in [(11,false),(12,true),(35,true),(36,false)] {
            let mut world=town_behind_the_front(3);world.time=SimTime(world.time.0+hours*MINUTES_PER_HOUR);
            assert_eq!(world.town_day(PlayerId(0)),Some(if lived {TownDay::Lived} else {TownDay::Settled}),"{hours} hours after noon");
        }
        let mut production=town_behind_the_front(1);std::sync::Arc::make_mut(&mut production.content).tuning.settle_full_every=480;
        assert_eq!(production.settle(PlayerId(0)),None,"only an accelerated world settles towns");
        // Neither having outgrown the fields, nor company, nor a long time since the last full decision is a reason to live the day.
        let mut world=town_behind_the_front(1);world.players[0].body.level=40;world.join_party(PlayerId(0),PlayerId(1)).unwrap();
        assert_eq!(world.settle(PlayerId(0)).map(|turn|turn.action),Some(Action::Wait {minutes:u16::try_from((EVENING-12*MINUTES_PER_HOUR).min(u32::from(world.content.tuning.max_episode_minutes))).unwrap()}));
        assert!(world.settle(PlayerId(1)).is_some(),"and so does whoever is with them");
    }

    #[test]
    fn a_selective_world_settles_nobody_who_climbs_nor_their_company() {
        let selective=|world:&mut World|{let content=std::sync::Arc::make_mut(&mut world.content);content.tuning.settle_full_every=SELECTIVE;content.careers[0].settled.as_mut().unwrap().at_the_front=true;};
        let fights=|world:&mut World|{let scout=CareerDef {id:CareerId(1),name:"scout".into(),settled:Some(SettledDay {xp:0,col:0,skill:0,at_the_front:false}),..world.content.careers[0].clone()};std::sync::Arc::make_mut(&mut world.content).careers.push(scout);};
        let mut world=town_behind_the_front(1);selective(&mut world);
        assert!(world.settle(PlayerId(0)).is_some(),"who keeps to town is settled as in an accelerated world");
        let mut world=town_behind_the_front(1);fights(&mut world);world.players[1].mind.career=Some(CareerId(1));
        assert!(world.settle(PlayerId(1)).is_some(),"an accelerated world settles a scout behind the front");
        let mut world=town_behind_the_front(1);fights(&mut world);world.players[1].mind.career=Some(CareerId(1));selective(&mut world);
        assert_eq!(world.settle(PlayerId(1)),None);assert_eq!(world.players[1].settling.last_decided,Some(world.time));
        world.join_party(PlayerId(1),PlayerId(0)).unwrap();
        assert_eq!(world.settle(PlayerId(0)),None,"nor whoever is with them");
        // A person of level 1 is near a boss that asks for 7 and not one that asks for 8.
        for (ask,settled) in [(1+CLIMBING_WITHIN,false),(2+CLIMBING_WITHIN,true)] {
            let mut world=town_behind_the_front(1);selective(&mut world);world.bosses[0].fallen=None;world.players[0].settling.last_decided=Some(world.time);
            std::sync::Arc::make_mut(&mut world.content).bosses[0].raid_min_level=ask;
            assert_eq!(world.settle(PlayerId(0)).is_some(),settled,"the boss asks for {ask}");
        }
    }

    #[test]
    fn who_has_a_reason_lives_the_day_their_town_is_settled_for() {
        let reasons:[(&str,fn(&mut World));4]=[
            ("badly hurt",|world|world.players[0].body.hp=world.players[0].body.hp_max/2-1),
            ("out in a field",|world|world.players[0].body.location=LocationId(1)),
            ("a broken nerve",|world|world.players[0].nerve.course.collapse_until=world.time.day()+1),
            ("no settled day",|world|std::sync::Arc::make_mut(&mut world.content).careers[0].settled=None),
        ];
        for (why,change) in reasons {let mut world=town_behind_the_front(1);change(&mut world);assert_eq!(world.settle(PlayerId(0)),None,"{why}");}
    }

    /// Someone of a settled town with an accepted promise to meet at `at` whose time has come.
    fn due_to_meet(at:LocationId,safe:bool)->World {
        let mut world=town_behind_the_front(1);
        std::sync::Arc::make_mut(&mut world.content).locations[1].safe=safe;
        let window=a2_protocol::Window {start:world.time,end:SimTime(world.time.0+90)};
        world.propose(PlayerId(1),PlayerId(0),Proposal::Meet {at,window},None).unwrap();
        // The other is out when it is agreed, or it would be kept at once.
        world.players[1].body.location=LocationId(1);
        let message=*world.players[0].standing.inbox.last().unwrap();world.reply(PlayerId(0),message,true).unwrap();
        world.queue.clear();world.decision_queue.clear();
        for person in &mut world.players {person.activity=None;}
        world
    }

    #[test]
    fn a_promise_to_be_somewhere_is_kept_on_a_settled_day_without_deciding() {
        assert_eq!(due_to_meet(LocationId(0),true).settle(PlayerId(0)).map(|turn|turn.action),Some(Action::Wait {minutes:90}),"they are there and wait for the other until it is over");
        assert_eq!(due_to_meet(LocationId(1),true).settle(PlayerId(0)).map(|turn|turn.action),Some(Action::Travel {to:LocationId(1)}),"they go where they said they would be");
        assert_eq!(due_to_meet(LocationId(1),false).settle(PlayerId(0)),None,"a way out of the town is decided");
    }

    #[test]
    fn a_promise_that_asks_for_more_than_being_there_is_decided() {
        let mut world=due_to_meet(LocationId(0),true);
        let id=*world.players[0].standing.commitments.last().unwrap();
        world.standing.commitments.get_mut(id.index()).unwrap().obligations.push(crate::state::Obligation {who:PlayerId(0),duty:Duty::Pay(u32::MAX),status:OStatus::Pending});
        assert_eq!(world.settle(PlayerId(0)),None);
    }

    #[test]
    fn a_yes_that_could_not_be_is_not_said_again_each_minute() {
        let mut world=town_behind_the_front(1);
        let window=a2_protocol::Window {start:SimTime(world.time.0+300),end:SimTime(world.time.0+400)};
        world.propose(PlayerId(1),PlayerId(0),Proposal::Meet {at:LocationId(0),window},None).unwrap();
        world.queue.clear();for person in &mut world.players {person.activity=None;}
        world.apply(PlayerId(0),Turn {acts:Vec::new(),action:Action::Wait {minutes:1}});
        world.time=SimTime(world.time.0+1);world.complete_episode(PlayerId(0));
        let turn=world.settle(PlayerId(0)).unwrap();
        assert!(turn.acts.is_empty()&&!world.players[0].standing.inbox.is_empty());
        assert!(matches!(turn.action,Action::Wait {minutes} if minutes>1));
    }

    #[test]
    fn a_settled_town_day_is_credited_whole_by_evening_at_what_a_level_costs() {
        for level in [1,5] {
            let mut world=town_behind_the_front(1);
            std::sync::Arc::make_mut(&mut world.content).careers[0].settled=Some(SettledDay {xp:40,col:30,skill:0,at_the_front:false});
            world.players[0].body.level=level;world.players[0].body.xp=0;let wallet=world.players[0].wallet;
            let tuning=&world.content.tuning;let gain=40*tuning.xp_to_next(level)/tuning.xp_to_next(1);
            world.credit_settled(PlayerId(0),EVENING-MORNING);
            assert_eq!((world.players[0].body.xp,world.players[0].wallet),(gain,wallet+30),"level {level}");
        }
    }

    #[test]
    fn the_last_minutes_of_a_settled_day_are_waited_out() {
        let mut world=town_behind_the_front(1);
        world.time=SimTime(world.time.0+EVENING-12*MINUTES_PER_HOUR-10);
        assert_eq!(world.settle(PlayerId(0)).map(|turn|turn.action),Some(Action::Wait {minutes:10}));
    }
}
