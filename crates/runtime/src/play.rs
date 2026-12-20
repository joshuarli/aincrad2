//! One person's game: a decision, the choices it offers, and time that moves only when they choose.
//!
//! The person is an ordinary external controller of the world's lockstep. Offers read their own
//! `Observation` and the public pack, and the world's resolvers alone decide what comes of them.
use std::collections::BTreeSet;
use serde::{Deserialize,Serialize};
use a2_base::{ids::*,SimTime,time::MINUTES_PER_HOUR};
use a2_agent::PursuitState;
use a2_battle::BattlePack;
use a2_content::{Content,ItemKind,runtime::{FactName,VerbName}};
use a2_protocol::{Act,Action,ActionOutcome,BeliefSource,Care,Failure,FightMode,MessageContent,MindStatus,Observation,Policy,Proposal,Turn};
use a2_sim::World;
use crate::news::News;

pub const PLAY_FORMAT:u32=1;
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
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Domain {Combat,Social,Party,Goals,Exploration,Daily,Economy,Gear}
/// What the person believes of the danger somewhere. Nothing is said of what they do not know.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Danger {Safe,Unknown,Believed {level:i32,confidence:u16,source:BeliefSource}}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Offer {
    /// Names the same choice at every decision that offers it.
    pub key:String,
    pub domain:Domain,
    pub label:String,
    pub intent:Intent,
    pub col:Option<u32>,
    pub minutes:Option<u32>,
    pub danger:Option<Danger>,
    /// Why it cannot be chosen now, when that is plain to the person.
    pub blocked:Option<String>,
}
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
    Fight,
    /// There is no party to follow any more, or it is now this person's to lead.
    PartyOver,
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
pub struct Progress {pub from:SimTime,pub to:SimTime,pub steps:Vec<Step>,pub stop:Stop}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Decision {pub format:u32,pub revision:u32,pub at:SimTime,pub why:Stop,pub offers:Vec<Offer>}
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
}
/// A choice as it was made, enough to play the same game again.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Choice {pub revision:u32,pub intent:Intent}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct Pursuit {goal:Option<GoalKindId>,until:SimTime,allowance:u64,wounds:usize,wounded:bool,shaken:bool}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
enum Course {Once,Pursuit(Box<Pursuit>)}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
struct State {actor:PlayerId,plan:Option<(GoalKindId,MindStatus)>,revision:u32,why:Stop,course:Option<Course>,open:Option<Step>,noticed:BTreeSet<MessageId>,log:Vec<Choice>}
#[derive(Clone,Debug)]
pub struct Play {world:World,state:State}

impl Play {
    /// Gives `actor` to a player. The person, their body and their standing stay as the world made them.
    pub fn new(mut world:World,actor:PlayerId)->Result<Self,String> {
        world.setup_external(actor,0)?;
        let mut play=Self {state:State {actor,plan:None,revision:0,why:Stop::Begun,course:None,open:None,noticed:BTreeSet::new(),log:Vec::new()},world};
        while play.world.pending_decision().is_none()&&play.ending().is_none() {play.pass(100_000)?;}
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
        Ok(Decision {format:PLAY_FORMAT,revision:self.state.revision,at:self.now(),why:self.state.why.clone(),offers:offers(&self.observe(),&self.world.content,self.now(),&|id|self.world.player_name(id).to_owned())})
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
        let bounded=match &intent {
            Intent::Do {..}=>None,
            Intent::Pursue {goal,hours,spend}=>{
                let content=&self.world.content;
                if goal.index()>=content.goals.len()||content.is_retired(*goal) {return Err(Refusal::InvalidBounds);}
                Some((Some(*goal),*hours,*spend))
            }
            Intent::Follow {hours,spend}=>Some((None,*hours,*spend)),
        };
        let course=match bounded {
            None=>Course::Once,
            Some((_,hours,_)) if hours==0||hours>MAX_PURSUIT_HOURS=>return Err(Refusal::InvalidBounds),
            Some((goal,hours,spend))=>{
                let until=later(self.now(),u32::from(hours)*MINUTES_PER_HOUR);
                Course::Pursuit(Box::new(Pursuit {goal,until,allowance:self.debits().saturating_add(u64::from(spend)),wounds:view.me.injuries.len(),wounded:badly_hurt(&view),shaken:shaken(&view)}))
            }
        };
        self.state.noticed=view.inbox.iter().map(|message|message.id).collect();
        self.state.log.push(Choice {revision,intent:intent.clone()});
        self.state.revision=self.state.revision.checked_add(1).expect("decision revision fits");
        self.state.course=Some(course);
        if let Intent::Do {turn}=intent {self.send(None,turn);}
        Ok(())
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
        if stop!=Stop::Working {self.state.course=None;self.state.why=stop.clone();}
        Ok(Progress {from,to:self.now(),steps,stop})
    }
    /// With no last minute to reach, the world stops by itself at the person's next decision or their death.
    fn pass(&mut self,budget:u32)->Result<u32,String> {
        match self.world.advance_bounded(SimTime(u32::MAX),budget) {0=>Err("time ran on without a decision".into()),work=>Ok(work)}
    }
    /// Closes the step just finished and, in a pursuit, takes the next one.
    fn next_step(&mut self,steps:&mut Vec<Step>)->Option<Stop> {
        let failure=self.state.open.as_ref().and_then(|step|step.failure.clone().or_else(||(step.act_failures.len()==step.turn.acts.len()).then(||step.act_failures.first().map(|(_,failure)|failure.clone())).flatten()));
        self.close(steps);
        let view=self.observe();
        if view.battle.is_some() {return Some(Stop::Fight);}
        let Some(Course::Pursuit(pursuit))=&self.state.course else {return Some(failure.map_or(Stop::Completed,|failure|Stop::Refused {failure}));};
        if let Some(message)=view.inbox.iter().find(|message|asks(&view,&message.content)&&!self.state.noticed.contains(&message.id)) {return Some(Stop::Proposal {message:message.id});}
        if view.me.injuries.len()>pursuit.wounds||badly_hurt(&view)&&!pursuit.wounded {return Some(Stop::Wounded);}
        if shaken(&view)&&!pursuit.shaken {return Some(Stop::Shaken);}
        if self.now()>=pursuit.until {return Some(Stop::TimeUp);}
        let debits=self.debits();
        if debits>pursuit.allowance {return Some(Stop::SpendLimit);}
        let Some(goal)=pursuit.goal else {
            if view.me.party.as_ref().is_none_or(|party|party.leader==view.me.id) {return Some(Stop::PartyOver);}
            let minutes=self.world.content.tuning.max_episode_minutes;
            self.send(None,Turn {acts:Vec::new(),action:Action::Wait {minutes}});return None;
        };
        let step=a2_agent::pursue(&view,&self.world.content,goal,self.state.plan.as_ref().filter(|(held,_)|*held==goal).map(|(_,mind)|mind));
        if step.state!=PursuitState::Underway {self.state.plan=None;}
        match step.state {PursuitState::Achieved=>return Some(Stop::Achieved),PursuitState::Abandoned=>return Some(Stop::Abandoned),PursuitState::Underway=>{}}
        let mut turn=step.turn;turn.acts.retain(routine);
        let left=pursuit.allowance-debits;
        if asking_price(&view,&turn)>left {
            turn.acts.retain(|act|asking_price(&view,&Turn {acts:vec![act.clone()],action:Action::Explore})==0);
            if asking_price(&view,&turn)>left||turn.acts.is_empty()&&matches!(turn.action,Action::Wait {..}) {return Some(Stop::SpendLimit);}
        }
        self.state.plan=Some((goal,step.mind));
        self.send(step.method,turn);None
    }
    fn close(&mut self,steps:&mut Vec<Step>) {
        if let Some(mut step)=self.state.open.take() {
            if step.failure.is_none() {step.outcome=self.observe().last_outcome;}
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
        let world=World::restore(content,battle,&world)?;
        let person=world.players.get(state.actor.index()).ok_or("the played person is not in this world")?;
        if !matches!(person.controller,a2_sim::Controller::External(_)) {return Err("the saved game does not control its person".into());}
        Ok(Self {world,state})
    }
    /// Identifies the whole game: the world, its inputs and the player's course.
    pub fn digest(&self)->[u8;32] {*blake3::hash(&self.save()).as_bytes()}
}

fn later(at:SimTime,minutes:u32)->SimTime {at.plus_minutes(minutes)}
fn badly_hurt(view:&Observation)->bool {u64::from(view.me.hp)*1000<u64::from(view.me.hp_max)*u64::try_from(view.me.policy.retreat_below.get()).expect("a share is not negative")}
/// Whether a message wants an answer soon enough to stop for. An invitation to a second party does not.
fn asks(view:&Observation,content:&MessageContent)->bool {matches!(content,MessageContent::Proposal(proposal) if *proposal!=Proposal::PartyInvite||view.me.party.as_ref().is_none_or(|party|party.members.len()<2))}
fn shaken(view:&Observation)->bool {view.me.stress>=view.me.stress_shaken}
/// What a pursuit may do without asking. Promises, quarrels, crimes, partings and the rule of a guild are the player's own.
fn routine(act:&Act)->bool {
    matches!(act,Act::Buy {..}|Act::Sell {..}|Act::BuyStock {..}|Act::SellStock {..}|Act::TakeQuest {..}|Act::TurnIn {..}|Act::Equip {..}|Act::Light {..}|Act::Use {..}|Act::Belt {..}
        |Act::Read {..}|Act::SetSkillSlot {..}|Act::Tell {..}|Act::NpcService {..}|Act::Consume {..}|Act::Collect {..}|Act::Stow {..}|Act::Take {..}|Act::AnnounceRaid {..}|Act::ThrowTreat {..}
        |Act::PostMenu {..}|Act::Order {..}
        |Act::Propose {proposal:Proposal::PartyInvite|Proposal::RaidSignup {..}|Proposal::Meet {..}|Proposal::Exchange {..}|Proposal::Commission {..}|Proposal::Pay {..},..})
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
/// An instant act with the shortest wait to carry it, so its answer comes at once.
fn act(act:Act)->Intent {Intent::Do {turn:Turn {acts:vec![act],action:Action::Wait {minutes:1}}}}
fn action(action:Action)->Intent {Intent::Do {turn:Turn {acts:Vec::new(),action}}}
fn danger(view:&Observation,content:&Content,place:LocationId)->Danger {
    if content.locations[place.index()].safe {return Danger::Safe;}
    content.runtime.fact(FactName::ZoneDanger).and_then(|kind|view.beliefs.iter().find(|belief|belief.fact.kind==kind&&belief.fact.a==u32::from(place.0)))
        .map_or(Danger::Unknown,|belief|Danger::Believed {level:belief.value,confidence:u16::try_from(belief.confidence.get()).expect("confidence fits"),source:belief.source.clone()})
}
/// The choices a person can see from where they stand, most pressing first. `name` is asked only for people in the view.
pub fn offers(view:&Observation,content:&Content,now:SimTime,name:&dyn Fn(PlayerId)->String)->Vec<Offer> {
    let mut offers=Vec::new();
    let mut offer=|key:String,domain,label:String,intent,col:Option<u32>,minutes:Option<u32>,danger:Option<Danger>|{
        let blocked=col.filter(|price|*price>view.me.col).map(|price|format!("costs {price} col and you have {}",view.me.col));
        offers.push(Offer {key,domain,label,intent,col,minutes,danger,blocked});
    };
    if let Some(battle)=&view.battle {
        for (index,option) in battle.options.iter().enumerate() {
            let Ok(option_id)=u32::try_from(index) else {break;};
            for source in &option.sources {for target in &battle.target_groups[option.target_group as usize] {
                let who=target.actor.map_or_else(||"self".into(),|actor|actor.to_string());
                offer(format!("move:{index}:{}:{who}",source.instance),Domain::Combat,format!("{} on {who}",option.ability),action(Action::BattleMove {option:option_id,instance:source.instance,target:target.actor,aim:None}),None,None,None);
            }}
        }
        return offers;
    }
    let here=view.here.location;let place=|id:LocationId|content.locations[id.index()].name.as_str();
    for message in &view.inbox {if let MessageContent::Proposal(proposal)=&message.content {
        let kind=proposal_words(proposal);
        for (word,accept) in [("accept",true),("refuse",false)] {
            offer(format!("{word}:{}",message.id.0),Domain::Social,format!("{word} {kind} from {}",name(message.from)),act(Act::Reply {message:message.id,accept}),None,Some(1),None);
        }
    }}
    for (index,chance) in view.opportunities.iter().enumerate() {
        offer(format!("chance:{}:{index}",chance.storylet.0),Domain::Social,chance.cast.iter().enumerate().fold(chance.description.clone(),|said,(index,person)|said.replace(&format!("{{p{index}}}"),&name(*person))),act(chance.act.clone()),None,Some(1),None);
    }
    for person in &view.here.players {
        if person.party.is_none()&&view.me.party.as_ref().is_none_or(|party|party.leader==view.me.id) {
            offer(format!("invite:{}",person.player.0),Domain::Party,format!("invite {} (level {}) to your party",name(person.player),person.level),act(Act::Propose {to:person.player,proposal:Proposal::PartyInvite,via:None}),None,Some(1),None);
        }
    }
    for told in crate::news::news(view,content,now) {if let News::Raid {boss,caller,at,starts,..}=told&&caller!=view.me.id&&view.here.players.iter().any(|person|person.player==caller) {
        offer(format!("join-raid:{}:{}",boss.0,caller.0),Domain::Party,format!("ask {} for a place in the raid on {}, day {} at {:02}:{:02}{}",name(caller),content.bosses[boss.index()].name,starts.day(),starts.minute_of_day()/60,starts.minute_of_day()%60,at.map_or_else(String::new,|at|format!(" from {}",place(at)))),act(Act::Propose {to:caller,proposal:Proposal::RaidSignup {boss},via:None}),None,Some(1),None);
    }}
    if view.me.party.as_ref().is_some_and(|party|party.leader!=view.me.id) {offer("follow".into(),Domain::Party,"go with the party for up to a day".into(),Intent::Follow {hours:24,spend:view.me.col/4},None,Some(24*MINUTES_PER_HOUR),None);}
    if view.me.party.is_some() {offer("leave-party".into(),Domain::Party,"leave the party".into(),act(Act::LeaveParty),None,Some(1),None);}
    for goal in content.goals.iter().filter(|goal|!content.is_retired(goal.id)) {
        offer(format!("pursue:{}",goal.name),Domain::Goals,format!("{} for up to a day",goal.name.replace('-'," ")),Intent::Pursue {goal:goal.id,hours:24,spend:view.me.col/2},None,Some(24*MINUTES_PER_HOUR),None);
    }
    for route in &view.here.routes {
        offer(format!("travel:{}",route.to.0),Domain::Exploration,format!("travel to {}",place(route.to)),action(Action::Travel {to:route.to}),(route.fee>0).then_some(route.fee),Some(u32::from(route.minutes)),Some(danger(view,content,route.to)));
    }
    let risk=danger(view,content,here);
    let hunt=content.runtime.verb(VerbName::Hunt).map_or(1,|verb|u8::try_from(content.verbs[verb.index()].max_minutes/60).unwrap_or(u8::MAX).max(1));
    if risk!=Danger::Safe {
        offer("hunt".into(),Domain::Combat,format!("hunt here, {} minutes",hunt*60),action(Action::Hunt {hours:hunt}),None,Some(u32::from(hunt)*60),Some(risk.clone()));
        offer("explore".into(),Domain::Exploration,format!("explore {}",place(here)),action(Action::Explore),None,None,Some(risk));
    }
    if let Some((boss,_))=a2_agent::believed_standing_boss(view,content)&&content.bosses[boss.index()].location==here {
        offer("fight-boss".into(),Domain::Combat,format!("fight {}",content.bosses[boss.index()].name),action(Action::FightBoss),None,None,Some(Danger::Unknown));
    }
    for (name,retreat) in [("cautious",600),("steady",400),("bold",200)] {
        if i32::from(view.me.policy.retreat_below.get())!=retreat {offer(format!("risk:{name}"),Domain::Combat,format!("fight {name}: fall back below {}% health",retreat/10),act(Act::SetPolicy {policy:Policy {retreat_below:a2_base::Permille::new(retreat),..view.me.policy.clone()}}),None,Some(1),None);}
    }
    let (word,fights)=if view.me.policy.fights==FightMode::ByHand {("habit",FightMode::Habit)} else {("by-hand",FightMode::ByHand)};
    offer(format!("fights:{word}"),Domain::Combat,format!("choose fight moves {word}"),act(Act::SetPolicy {policy:Policy {fights,..view.me.policy.clone()}}),None,Some(1),None);
    if !view.me.injuries.is_empty() {
        offer("treat:own".into(),Domain::Daily,"tend your wounds".into(),action(Action::Treat {patient:view.me.id,care:Care::Own}),None,None,None);
        if content.locations[here.index()].safe {offer("treat:town".into(),Domain::Daily,"see the town's healer".into(),action(Action::Treat {patient:view.me.id,care:Care::Town}),None,None,None);}
    }
    if let Some(inn)=&view.here.inn {offer("rest:inn".into(),Domain::Daily,"sleep six hours at the inn".into(),action(Action::RestToHeal {hours:6}),Some(inn.fee),Some(360),None);}
    let camps=content.locations[here.index()].kind==a2_content::LocationKind::Labyrinth;
    offer("rest".into(),Domain::Daily,if camps {"camp here six hours"} else {"rest six hours"}.into(),action(Action::Rest {hours:6}),None,Some(360),None);
    offer("wait".into(),Domain::Daily,"wait an hour".into(),action(Action::Wait {minutes:60}),None,Some(60),None);
    for entry in &view.me.inventory {if let Some(item)=entry.item&&matches!(content.items[entry.kind.index()].kind,ItemKind::Weapon|ItemKind::Armor)&&!view.me.weapon.iter().chain(view.me.armor.iter()).any(|held|held.item==item) {
        offer(format!("equip:{}",item.0),Domain::Gear,format!("equip {} +{}",content.items[entry.kind.index()].name,entry.plus),act(Act::Equip {item}),None,Some(1),None);
    }}
    for vendor in &view.here.vendors {
        for stock in &vendor.stock {offer(format!("buy:{}:{}",vendor.vendor.0,stock.kind.0),Domain::Economy,format!("buy {}",content.items[stock.kind.index()].name),act(Act::Buy {vendor:vendor.vendor,item:stock.kind,qty:1}),Some(stock.buy_price),Some(1),None);}
        for quote in &vendor.buyback {offer(format!("sell:{}:{}",vendor.vendor.0,quote.kind.0),Domain::Economy,format!("sell {} for {} col",content.items[quote.kind.index()].name,quote.unit_price),act(Act::Sell {vendor:vendor.vendor,item:quote.kind,qty:1}),None,Some(1),None);}
    }
    offers
}
fn proposal_words(proposal:&Proposal)->&'static str {match proposal {
    Proposal::Duel {..}=>"a duel",Proposal::Bribe {..}=>"a bribe",Proposal::Exchange {..}=>"a trade",Proposal::Commission {..}=>"a commission",Proposal::Pay {..}=>"a payment",Proposal::Meet {..}=>"a meeting",
    Proposal::Escort {..}=>"an escort",Proposal::GuildAttackOrder {..}=>"a guild attack order",Proposal::GuildBacking {..}=>"a call for guild backing",Proposal::GuildPact {..}=>"a guild pact",Proposal::GuildMerger {..}=>"a guild merger",
    Proposal::GuildOrder {..}=>"a guild order",Proposal::Membership=>"guild membership",Proposal::PartyInvite=>"a party invitation",Proposal::Friend=>"friendship",Proposal::RaidSignup {..}=>"a raid signup",Proposal::Lesson {..}=>"a lesson",
    Proposal::Apprenticeship {..}=>"an apprenticeship",Proposal::Outing {..}=>"an outing",Proposal::Spar {..}=>"a sparring bout",Proposal::Tenancy {..}=>"a shared home",Proposal::Loan {..}=>"a loan",Proposal::Date {..}=>"a date",
    Proposal::Marriage {..}=>"marriage",Proposal::Intimacy {..}=>"intimacy",Proposal::Reconcile {..}=>"a reconciliation",Proposal::Meal {..}=>"a meal",
}}
#[cfg(test)] #[path="play_tests.rs"] mod tests;
