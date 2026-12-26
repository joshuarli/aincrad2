//! One person's game: a decision, the choices it offers, and time that moves only when they choose.
//!
//! The person is an ordinary external controller of the world's lockstep. Offers read their own
//! `Observation` and the public pack, and the world's resolvers alone decide what comes of them.
use std::collections::BTreeSet;
use serde::{Deserialize,Serialize};
use a2_base::{ids::*,SimTime,time::MINUTES_PER_HOUR};
use a2_agent::PursuitState;
use a2_battle::BattlePack;
use a2_content::Content;
use a2_protocol::{Act,Action,ActionOutcome,Failure,FactRef,Good,JournalEntry,MessageContent,MindStatus,Observation,Proposal,Turn};
use a2_sim::World;
use a2_sim::world::MIN_CHRONICLE_WINDOW_DAYS;
pub use crate::offers::{Danger,Domain,Offer};

pub const PLAY_FORMAT:u32=2;
const MAGIC:[u8;4]=*b"A2PL";
/// The longest a goal may be pursued before its player is asked again.
pub const MAX_PURSUIT_HOURS:u16=24*14;

/// What a player sets the person to do.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Intent {
    /// One turn: instant acts and the action they ride on.
    Do {turn:Turn},
    /// Work toward a goal by the person's own methods, for at most `hours` and about `spend` col.
    Pursue {goal:GoalKindId,hours:u16,spend:u32},
    /// Go where the party's leader goes and fight beside them, within the same kind of limits.
    Follow {hours:u16,spend:u32},
    /// Pack, go to wild ground and work it, then come back to safety when `hours` have passed.
    Expedition {to:LocationId,work:Work,hours:u16,spend:u32},
    /// Go on with what was interrupted, taking things as they now are.
    Resume,
    /// Leave off an expedition and make for the nearest safety.
    TurnBack,
    /// Answer someone, then go on with what they interrupted.
    Answer {message:MessageId,accept:bool},
    /// Say whose proposals may interrupt. The others wait for the next decision.
    Heed {whom:Heed},
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Work {
    /// Hunt until it is time to go home.
    Hunt,
    /// Search the place once for its ways, rooms and traps.
    Search,
    /// Only get there.
    Reach,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Heed {Anyone,
    /// Friends, and whoever shares the person's party or guild.
    Known,
    Nobody}
/// Why time stopped.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Stop {
    Begun,
    Completed,
    Refused {failure:Failure},
    Achieved,
    /// The goal was given up: its methods failed, or what it needed is gone.
    Abandoned,
    TimeUp,
    SpendLimit,
    Proposal {message:MessageId},
    Wounded,
    Shaken,
    Tired,
    Fight,
    /// A member of the party is hurt, on an expedition or while following.
    CompanionHurt {who:PlayerId},
    /// Someone who set out on the expedition is no longer of the party.
    CompanionLost {who:PlayerId},
    /// The expedition has reached the ground it was sent to.
    Arrived,
    /// The ground has been searched; `found` is what that taught.
    Searched {found:Vec<FactRef>},
    /// The person knows no way on toward where they were going.
    NoWay,
    /// The expedition is over and they are safe.
    Home,
    /// Turn after turn took no time. Nothing more was tried.
    Stuck,
    /// There is no party to follow any more, or it is now this person's to lead.
    PartyOver,
    /// Someone else leads the person now, and only following is theirs to do.
    Led,
    Over {ending:Ending},
    /// The work budget ran out first; `advance` continues.
    Working,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Ending {Died,FloorCleared,AllDead,Stalled}
/// One turn the person took, and what the world answered.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Step {
    pub at:SimTime,
    pub method:Option<MethodId>,
    pub turn:Turn,
    pub act_failures:Vec<(u8,Failure)>,
    pub failure:Option<Failure>,
    pub outcome:Option<ActionOutcome>,
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Progress {pub from:SimTime,pub to:SimTime,pub steps:Vec<Step>,
    /// What the person came to know of that happened meanwhile.
    pub told:Vec<JournalEntry>,
    pub stop:Stop}
impl Progress {
    /// Joins on what `advance` did next.
    pub fn extend(&mut self,more:Self) {self.steps.extend(more.steps);self.told.extend(more.told);self.to=more.to;self.stop=more.stop;}
}
/// What an expedition or pursuit has come to so far.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub struct Tally {pub fights:u32,pub damage:u32,pub remedies:u32,pub xp:u32,pub col:i64}
/// Something interrupted or just ended, as it stands.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Underway {pub aim:Aim,pub until:SimTime,pub spend_left:u64,pub tally:Tally}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Aim {Goal(GoalKindId),Follow,Expedition {to:LocationId,work:Work,
    /// It is on its way back.
    turned:bool}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Decision {pub format:u32,pub revision:u32,pub at:SimTime,pub why:Stop,pub underway:Option<Underway>,pub heed:Heed,
    /// Keys of the few offers the moment calls for, most pressing first.
    pub focus:Vec<String>,
    pub offers:Vec<Offer>}
/// A choice that was not taken. Nothing in the world changed.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Refusal {
    Stale {revision:u32},
    /// An earlier choice is still under way.
    Busy,
    Over {ending:Ending},
    UnknownOffer {key:String},
    Blocked {reason:String},
    InvalidBounds,
    /// A fight waits for a battle move, or a battle move was given outside one.
    FightMismatch,
    /// There is nothing interrupted to go on with or turn back from.
    NothingUnderway,
}
/// A choice as it was made, enough to play the same game again.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Choice {pub revision:u32,pub intent:Intent}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct Pursuit {aim:Aim,until:SimTime,allowance:u64,state:Condition,tally:Tally,searched:bool,
    /// Turns taken since time last moved, and when that was.
    idle:(SimTime,u8)}
/// How the person and their company were when they last chose to go on. Only worse than this stops them again.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct Condition {wounds:usize,wounded:bool,shaken:bool,tired:bool,company:Vec<PlayerId>,hurt:Vec<PlayerId>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
enum Course {
    /// One turn. Afterwards whatever it interrupted goes on if `resume`.
    Once {resume:bool},
    Pursuit(Box<Pursuit>)}
/// Turns a pursuit may take without time passing before it is called stuck.
const MAX_IDLE_TURNS:u8=24;
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct State {actor:PlayerId,plan:Option<(GoalKindId,MindStatus)>,revision:u32,why:Stop,course:Option<Course>,held:Option<Box<Pursuit>>,heed:Heed,open:Option<Step>,noticed:BTreeSet<MessageId>,
    /// Events on record when the person was last told of them.
    heard:usize,log:Vec<Choice>}
#[derive(Clone,Debug)]
pub struct Play {world:World,state:State}

impl Play {
    /// Gives `actor` to a player. The person, their body and their standing stay as the world made them.
    pub fn new(mut world:World,actor:PlayerId)->Result<Self,String> {
        world.setup_external(actor,0)?;
        world.seal_chronicle_older_than(MIN_CHRONICLE_WINDOW_DAYS)?;
        let mut play=Self {state:State {actor,plan:None,revision:0,why:Stop::Begun,course:None,held:None,heed:Heed::Known,open:None,noticed:BTreeSet::new(),heard:0,log:Vec::new()},world};
        while play.world.pending_decision().is_none()&&play.ending().is_none() {play.pass(100_000)?;}
        play.state.heard=play.world.chronicle.len();
        Ok(play)
    }
    /// Gives a game taken up from a save the words its journal is told in, which a save leaves out.
    pub fn told_in(mut self,telling:std::sync::Arc<a2_content::telling::TellingPack>)->Self {self.world=self.world.told_in(telling);self}
    pub fn actor(&self)->PlayerId {self.state.actor}
    pub fn now(&self)->SimTime {self.world.time}
    /// The whole world, for observers and tests. A controller plays from `observe` and `decision`.
    pub fn world(&self)->&World {&self.world}
    pub fn choices(&self)->&[Choice] {&self.state.log}
    pub fn observe(&self)->Observation {self.world.observe(self.state.actor)}
    pub fn news(&self)->Vec<crate::news::News> {crate::news::news(&self.observe(),&self.world.content,self.now())}
    pub fn ending(&self)->Option<Ending> {
        match &self.world.ended {
            Some(a2_sim::EndReason::FloorCleared {..})=>return Some(Ending::FloorCleared),
            Some(a2_sim::EndReason::AllDead)=>return Some(Ending::AllDead),
            Some(a2_sim::EndReason::Stalled)=>return Some(Ending::Stalled),
            None=>{},
        }
        (!self.world.players[self.state.actor.index()].is_alive()).then_some(Ending::Died)
    }
    /// Reads the open decision. Asking changes nothing.
    pub fn decision(&self)->Result<Decision,Refusal> {
        if let Some(ending)=self.ending() {return Err(Refusal::Over {ending});}
        if self.state.course.is_some() {return Err(Refusal::Busy);}
        let actor=self.state.actor;let view=self.observe();
        let underway=self.state.held.as_ref().map(|held|Underway {aim:held.aim.clone(),until:held.until,spend_left:held.allowance.saturating_sub(self.debits()),tally:held.tally});
        let sight=crate::offers::Sight {view:&view,content:&self.world.content,now:self.now(),underway:underway.as_ref(),heed:self.state.heed,joining:self.world.waiting_to_join(actor),name:&|id|self.world.player_name(id).to_owned(),fact:&|fact|self.world.fact_words(fact.into()),tend:&|patient,care|self.world.start_treat(actor,patient,care).ok()};
        let offers=crate::offers::offers(&sight);let focus=crate::offers::focus(&sight,&self.state.why,&offers);
        Ok(Decision {format:PLAY_FORMAT,revision:self.state.revision,at:self.now(),why:self.state.why.clone(),underway,heed:self.state.heed,focus,offers})
    }
    /// Takes one of the open decision's offers by its key.
    pub fn take(&mut self,revision:u32,key:&str)->Result<(),Refusal> {
        let decision=self.decision()?;
        if decision.revision!=revision {return Err(Refusal::Stale {revision:decision.revision});}
        let offer=decision.offers.into_iter().find(|offer|offer.key==key).ok_or_else(||Refusal::UnknownOffer {key:key.to_owned()})?;
        if let Some(reason)=offer.blocked {return Err(Refusal::Blocked {reason});}
        self.choose(revision,offer.intent)
    }
    /// Sets the person to something, offered or not. What the world makes of it shows in `advance`.
    pub fn choose(&mut self,revision:u32,intent:Intent)->Result<(),Refusal> {
        if let Some(ending)=self.ending() {return Err(Refusal::Over {ending});}
        if self.state.course.is_some() {return Err(Refusal::Busy);}
        if revision!=self.state.revision {return Err(Refusal::Stale {revision:self.state.revision});}
        let view=self.observe();
        let moves=matches!(&intent,Intent::Do {turn} if matches!(turn.action,Action::BattleMove {..}));
        if moves!=view.battle.is_some() {return Err(Refusal::FightMismatch);}
        let course=match &intent {
            Intent::Do {..}=>Course::Once {resume:moves},
            Intent::Answer {..}=>Course::Once {resume:true},
            Intent::Heed {..}=>Course::Once {resume:false},
            Intent::Pursue {goal,hours,spend}=>{
                let content=&self.world.content;
                if goal.index()>=content.goals.len()||content.is_retired(*goal) {return Err(Refusal::InvalidBounds);}
                self.pursuit(&view,Aim::Goal(*goal),*hours,*spend)?
            }
            Intent::Follow {hours,spend}=>self.pursuit(&view,Aim::Follow,*hours,*spend)?,
            Intent::Expedition {to,work,hours,spend}=>{
                let content=&self.world.content;
                if to.index()>=content.locations.len()||content.is_retired(*to)||content.locations[to.index()].safe {return Err(Refusal::InvalidBounds);}
                self.pursuit(&view,Aim::Expedition {to:*to,work:*work,turned:false},*hours,*spend)?
            }
            Intent::Resume|Intent::TurnBack=>{
                let mut held=self.state.held.clone().ok_or(Refusal::NothingUnderway)?;
                if intent==Intent::TurnBack {let Aim::Expedition {turned,..}=&mut held.aim else {return Err(Refusal::NothingUnderway);};*turned=true;}
                held.state=condition(&view,&self.world.content);held.idle=(self.now(),0);Course::Pursuit(held)
            }
        };
        if matches!(course,Course::Pursuit(_)) {self.state.held=None;}
        self.state.noticed=view.inbox.iter().map(|message|message.id).collect();
        self.state.log.push(Choice {revision,intent:intent.clone()});
        self.state.revision=self.state.revision.checked_add(1).expect("decision revision fits");
        self.state.course=Some(course);
        match intent {
            Intent::Do {turn}=>self.send(None,turn),
            Intent::Answer {message,accept}=>self.send(None,Turn {acts:vec![Act::Reply {message,accept}],action:Action::Wait {minutes:1}}),
            Intent::Heed {whom}=>self.state.heed=whom,
            _=>{},
        }
        Ok(())
    }
    fn pursuit(&self,view:&Observation,aim:Aim,hours:u16,spend:u32)->Result<Course,Refusal> {
        if hours==0||hours>MAX_PURSUIT_HOURS {return Err(Refusal::InvalidBounds);}
        Ok(Course::Pursuit(Box::new(Pursuit {aim,until:later(self.now(),u32::from(hours)*MINUTES_PER_HOUR),allowance:self.debits().saturating_add(u64::from(spend)),state:condition(view,&self.world.content),tally:Tally::default(),searched:false,idle:(self.now(),0)})))
    }
    /// Lets time pass until the person must decide again or `budget` units of work are done.
    /// Everyone else lives through the same time.
    pub fn advance(&mut self,budget:u32)->Result<Progress,String> {
        let from=self.now();let mut steps=Vec::new();let mut left=budget;
        let stop=loop {
            if let Some(ending)=self.ending() {self.close(&mut steps);break Stop::Over {ending};}
            if self.state.course.is_none() {break self.state.why.clone();}
            if self.world.pending_decision().is_some() {
                if let Some(stop)=self.next_step(&mut steps) {break stop;}
            }else if left==0 {break Stop::Working;}
            else {left=left.saturating_sub(self.pass(left.min(10_000))?);}
        };
        if stop!=Stop::Working {
            if let Some(Course::Pursuit(held))=self.state.course.take()&&kept(&held.aim,&stop) {self.state.held=Some(held);}
            self.state.why=stop.clone();
        }
        let told=self.world.journal_from(self.state.actor,self.state.heard);self.state.heard=self.world.chronicle.len();
        Ok(Progress {from,to:self.now(),steps,told,stop})
    }
    /// With no last minute to reach, the world stops by itself at the person's next decision or their death.
    fn pass(&mut self,budget:u32)->Result<u32,String> {
        match self.world.advance_bounded(SimTime(u32::MAX),budget) {0=>Err("time ran on without a decision".into()),work=>Ok(work)}
    }
    /// Closes the step just finished and, in a pursuit, takes the next one.
    fn next_step(&mut self,steps:&mut Vec<Step>)->Option<Stop> {
        let open=self.state.open.as_ref();let failure=open.and_then(|step|step.failure.clone());
        let undone=open.and_then(|step|(step.act_failures.len()==step.turn.acts.len()).then(||step.act_failures.first().map(|(_,failure)|failure.clone())).flatten());
        self.close(steps);
        let view=self.observe();
        if view.battle.is_some() {
            if let Some(Course::Pursuit(held))=self.state.course.take() {self.state.held=Some(held);}
            return Some(Stop::Fight);
        }
        if let Some(Course::Once {resume})=self.state.course {
            if let Some(failure)=failure.or(undone) {return Some(Stop::Refused {failure});}
            let Some(held)=self.state.held.take_if(|_|resume) else {return Some(Stop::Completed);};
            self.state.course=Some(Course::Pursuit(held));
            return self.go_on(&view,None);
        }
        self.go_on(&view,failure)
    }
    /// Takes a pursuit's next turn, or says why it stops here.
    fn go_on(&mut self,view:&Observation,failure:Option<Failure>)->Option<Stop> {
        let now=self.now();let debits=self.debits();
        let Some(Course::Pursuit(pursuit))=&mut self.state.course else {unreachable!("only a pursuit goes on")};
        pursuit.idle=if pursuit.idle.0==now {(now,pursuit.idle.1+1)} else {(now,0)};
        if pursuit.idle.1>MAX_IDLE_TURNS {return Some(Stop::Stuck);}
        let content=&self.world.content;let expedition=matches!(pursuit.aim,Aim::Expedition {..});
        if let Some(message)=view.inbox.iter().find(|message|!self.state.noticed.contains(&message.id)&&asks(view,self.state.heed,message)) {return Some(Stop::Proposal {message:message.id});}
        let (was,is)=(&pursuit.state,condition(view,content));
        if is.wounds>was.wounds||is.wounded&&!was.wounded {return Some(Stop::Wounded);}
        if is.shaken&&!was.shaken {return Some(Stop::Shaken);}
        if expedition||pursuit.aim==Aim::Follow {if let Some(who)=is.hurt.iter().find(|who|!was.hurt.contains(who)) {return Some(Stop::CompanionHurt {who:*who});}}
        if expedition {
            if let Some(who)=was.company.iter().find(|who|!is.company.contains(who)) {return Some(Stop::CompanionLost {who:*who});}
            if is.tired&&!was.tired&&!content.locations[view.here.location.index()].safe {return Some(Stop::Tired);}
            if let Some(failure)=failure {return Some(Stop::Refused {failure});}
        }else if now>=pursuit.until {return Some(Stop::TimeUp);}
        if debits>pursuit.allowance {return Some(Stop::SpendLimit);}
        let left=pursuit.allowance-debits;
        let led=crate::offers::led(view);
        if led&&pursuit.aim!=Aim::Follow {return Some(Stop::Led);}
        let (method,mut turn)=match &mut pursuit.aim {
            Aim::Follow=>{
                if !led {return Some(Stop::PartyOver);}
                (None,Turn {acts:Vec::new(),action:Action::Wait {minutes:content.tuning.max_episode_minutes}})
            }
            Aim::Expedition {to,work,turned}=>{
                *turned|=now>=pursuit.until;
                let here=view.here.location;let safe=content.locations[here.index()].safe;
                if *turned&&safe {return Some(Stop::Home);}
                if !*turned&&here==*to {
                    let searched=std::mem::take(&mut pursuit.searched);
                    match work {
                        Work::Hunt=>(None,Turn {acts:Vec::new(),action:Action::Hunt {hours:crate::offers::hunt_hours(content)}}),
                        Work::Search if searched=>return Some(Stop::Searched {found:view.last_outcome.iter().flat_map(|outcome|&outcome.learned).map(|learned|learned.fact.clone()).collect()}),
                        Work::Search=>(None,Turn {acts:Vec::new(),action:Action::Explore}),
                        Work::Reach=>return Some(Stop::Arrived),
                    }
                }else {
                    let step=if *turned {a2_agent::safety_step(view,content)} else {a2_agent::wild_ground(view,content).into_iter().find(|ground|ground.place==*to).map(|ground|ground.step)};
                    let Some(step)=step else {return Some(Stop::NoWay);};
                    (None,Turn {acts:if safe&&!*turned {a2_agent::pack_for(view,content,step)} else {Vec::new()},action:Action::Travel {to:step}})
                }
            }
            Aim::Goal(goal)=>{
                let goal=*goal;
                let step=a2_agent::pursue(view,content,goal,self.state.plan.as_ref().filter(|(held,_)|*held==goal).map(|(_,mind)|mind));
                self.state.plan=(step.state==PursuitState::Underway).then_some((goal,step.mind));
                match step.state {PursuitState::Achieved=>return Some(Stop::Achieved),PursuitState::Abandoned=>return Some(Stop::Abandoned),PursuitState::Underway=>(step.method,step.turn)}
            }
        };
        turn.acts.retain(routine);
        if asking_price(view,&turn)>left {
            turn.acts.retain(|act|asking_price(view,&Turn {acts:vec![act.clone()],action:Action::Explore})==0);
            hang_what_is_held(view,&mut turn.acts);
            if asking_price(view,&turn)>left||turn.acts.is_empty()&&matches!(turn.action,Action::Wait {..}) {return Some(Stop::SpendLimit);}
        }
        self.send(method,turn);None
    }
    fn close(&mut self,steps:&mut Vec<Step>) {
        if let Some(mut step)=self.state.open.take() {
            if step.failure.is_none() {step.outcome=self.observe().last_outcome;}
            if let (Some(Course::Pursuit(pursuit)),Some(outcome))=(&mut self.state.course,&step.outcome) {
                let tally=&mut pursuit.tally;
                tally.fights=tally.fights.saturating_add(u32::from(outcome.encounters_won));tally.damage=tally.damage.saturating_add(outcome.damage_taken);
                tally.remedies=tally.remedies.saturating_add(u32::from(outcome.remedies_used));tally.xp=tally.xp.saturating_add(outcome.xp);tally.col+=i64::from(outcome.col);
                pursuit.searched=outcome.action==Action::Explore;
            }
            steps.push(step);
        }
    }
    fn debits(&self)->u64 {self.world.wallet_debits[self.state.actor.index()]}
    fn send(&mut self,method:Option<MethodId>,turn:Turn) {
        let at=self.now();let report=self.world.submit_external(self.state.actor,turn.clone());
        self.state.open=Some(Step {at,method,turn,act_failures:report.act_failures,failure:report.action_failure,outcome:None});
    }
    pub fn save(&self)->Vec<u8> {
        let mut bytes=Vec::from(MAGIC);bytes.extend_from_slice(&PLAY_FORMAT.to_le_bytes());
        postcard::to_extend(&(&self.state,self.world.snapshot()),bytes).expect("play serialization cannot fail")
    }
    pub fn restore(content:&Content,battle:&BattlePack,bytes:&[u8])->Result<Self,String> {
        let header=bytes.get(..8).ok_or("truncated game")?;
        if header[..4]!=MAGIC {return Err("not a saved game".into());}
        let version=u32::from_le_bytes(header[4..8].try_into().expect("four bytes"));
        if version!=PLAY_FORMAT {return Err(format!("saved game format {version}, expected {PLAY_FORMAT}"));}
        let (state,world):(State,Vec<u8>)=postcard::from_bytes(&bytes[8..]).map_err(|error|error.to_string())?;
        let mut world=World::restore(content,battle,&world)?;
        // A game long under way holds its old events compressed, as it did when it was saved.
        world.seal_chronicle_older_than(MIN_CHRONICLE_WINDOW_DAYS)?;world.seal_chronicle();
        let person=world.players.get(state.actor.index()).ok_or("the played person is not in this world")?;
        if !matches!(person.controller,a2_sim::Controller::External(_)) {return Err("the saved game does not control its person".into());}
        Ok(Self {world,state})
    }
    /// Identifies the whole game: the world, its inputs and the player's course.
    pub fn digest(&self)->[u8;32] {*blake3::hash(&self.save()).as_bytes()}
}

fn later(at:SimTime,minutes:u32)->SimTime {at.plus_minutes(minutes)}
fn badly_hurt(view:&Observation)->bool {u64::from(view.me.hp)*1000<u64::from(view.me.hp_max)*u64::try_from(view.me.policy.retreat_below.get()).expect("a share is not negative")}
/// Whether a proposal may interrupt. An invitation to a second party never does.
fn asks(view:&Observation,heed:Heed,message:&a2_protocol::InboxMessage)->bool {
    let MessageContent::Proposal(proposal)=&message.content else {return false;};
    if *proposal==Proposal::PartyInvite&&view.me.party.as_ref().is_some_and(|party|party.members.len()>1) {return false;}
    let from=message.from;
    match heed {
        Heed::Anyone=>true,Heed::Nobody=>false,
        Heed::Known=>view.me.party.as_ref().is_some_and(|party|party.members.contains(&from))
            ||view.relationships.iter().any(|known|known.player==from&&known.friend)
            ||view.here.players.iter().any(|seen|seen.player==from&&seen.group.is_some()&&seen.group==view.me.group.as_ref().map(|group|group.group)),
    }
}
fn shaken(view:&Observation)->bool {view.me.stress>=view.me.stress_shaken}
fn condition(view:&Observation,content:&Content)->Condition {
    let company:Vec<PlayerId>=view.me.party.as_ref().map_or_else(Vec::new,|party|party.members.iter().copied().filter(|member|*member!=view.me.id).collect());
    let hurt=view.here.players.iter().filter(|seen|company.contains(&seen.player)&&(seen.hurt.bleeding||seen.hurt.unset)).map(|seen|seen.player).collect();
    Condition {wounds:view.me.injuries.iter().filter(|wound|wound.severity>1||wound.infected).count(),wounded:badly_hurt(view),shaken:shaken(view),tired:view.me.fatigue>=content.tuning.fatigue_penalty_at.max(1),company,hurt}
}
/// Whether what stopped here can still be gone on with. An expedition lasts until it is home.
fn kept(aim:&Aim,stop:&Stop)->bool {
    match stop {
        Stop::Over {..}|Stop::Home|Stop::PartyOver|Stop::Led|Stop::Achieved=>false,
        Stop::Proposal {..}|Stop::Wounded|Stop::Shaken|Stop::CompanionHurt {..}|Stop::Fight=>true,
        _=>matches!(aim,Aim::Expedition {..}),
    }
}
/// What a pursuit may do without asking. Promises, quarrels, crimes, partings and the rule of a guild are the player's own.
fn routine(act:&Act)->bool {
    matches!(act,Act::Buy {..}|Act::Sell {..}|Act::BuyStock {..}|Act::SellStock {..}|Act::TakeQuest {..}|Act::TurnIn {..}|Act::Equip {..}|Act::Light {..}|Act::Use {..}|Act::Belt {..}
        |Act::Read {..}|Act::SetSkillSlot {..}|Act::Tell {..}|Act::NpcService {..}|Act::Consume {..}|Act::Collect {..}|Act::Stow {..}|Act::Take {..}|Act::AnnounceRaid {..}|Act::ThrowTreat {..}
        |Act::PostMenu {..}|Act::Order {..}
        |Act::Propose {proposal:Proposal::PartyInvite|Proposal::RaidSignup {..}|Proposal::Meet {..}|Proposal::Exchange {..}|Proposal::Commission {..}|Proposal::Pay {..},..})
}
/// Leaves on the belt only what is carried or taken along from home, once what was to be bought for it is not.
fn hang_what_is_held(view:&Observation,acts:&mut Vec<Act>) {
    let held:Vec<(ItemKindId,u8)>=view.me.larder.pantry.iter().map(|held|(held.kind,held.grade))
        .chain(acts.iter().flat_map(|act|if let Act::Take {goods}=act {goods.goods.as_slice()} else {&[]}).filter_map(|good|if let Good::Graded {kind,grade,..}=good {Some((*kind,*grade))} else {None})).collect();
    for act in acts.iter_mut() {if let Act::Belt {places}=act {places.retain(|place|held.contains(&(place.kind,place.grade)));}}
    acts.retain(|act|!matches!(act,Act::Belt {places} if places.is_empty()));
}
/// What the turn costs at the prices the person can see. What no one here quotes counts for nothing until it is paid.
fn asking_price(view:&Observation,turn:&Turn)->u64 {
    let vendor=|id:&VendorId|view.here.vendors.iter().find(|vendor|vendor.vendor==*id);
    let acts=turn.acts.iter().map(|act|match act {
        Act::Buy {vendor:from,item,qty}=>vendor(from).and_then(|vendor|vendor.stock.iter().find(|stock|stock.kind==*item)).map_or(0,|stock|u64::from(stock.buy_price)*u64::from(*qty)),
        Act::NpcService {vendor:at,item,..}=>vendor(at).and_then(|vendor|vendor.services.iter().find_map(|service|match service {
            a2_protocol::NpcServiceQuote::Repair {item:quoted,fee}|a2_protocol::NpcServiceQuote::Upgrade {item:quoted,fee,..} if quoted==item=>Some(u64::from(*fee)),_=>None})).unwrap_or(0),
        _=>0,
    }).sum::<u64>();
    acts+match &turn.action {
        Action::Rest {..}|Action::RestToHeal {..}=>view.here.inn.as_ref().map_or(0,|inn|u64::from(inn.fee)),
        Action::Travel {to}=>view.here.routes.iter().find(|route|route.to==*to).map_or(0,|route|u64::from(route.fee)),
        _=>0,
    }
}
#[cfg(test)] #[path="play_tests.rs"] mod tests;
