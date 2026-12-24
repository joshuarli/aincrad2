//! What a person can see to do from where they stand, and the few choices the moment calls for.
//!
//! Offers read the person's own view, the public pack and what has been interrupted. The world's resolvers alone decide what comes of them.
use serde::{Deserialize,Serialize};
use a2_base::{Permille,SimTime,ids::*,time::MINUTES_PER_HOUR};
use a2_content::{Content,ItemKind,LocationKind,RemedyKind,runtime::{FactName,VerbName}};
use a2_protocol::{Act,Action,BeliefSource,Care,CommitmentState,EncounterPolicy,FactRef,FightMode,MessageContent,Observation,Policy,Proposal,Turn};
use crate::news::News;
use crate::play::{Aim,Heed,Intent,Stop,Underway,Work};

#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Domain {Combat,Social,Party,Guild,Goals,Exploration,Daily,Economy,Gear}
/// What the person believes of the danger somewhere. Nothing is said of what they do not know.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="kebab-case")]
pub enum Danger {Safe,Unknown,Believed {level:i32,confidence:u16,source:BeliefSource,
    /// What winning there still teaches someone of the person's level, in permille of a fight with their equal.
    worth:u16}}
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
/// What offers are read from. `joining` says that they wait for a party that has taken them in. `name` is asked only for people in the view, `fact` for what it is about and not its value, and `tend` how many minutes care that can be given now would take.
pub struct Sight<'a> {pub view:&'a Observation,pub content:&'a Content,pub now:SimTime,pub underway:Option<&'a Underway>,pub heed:Heed,pub joining:bool,pub name:&'a dyn Fn(PlayerId)->String,pub fact:&'a dyn Fn(&FactRef)->String,pub tend:&'a dyn Fn(PlayerId,Care)->Option<u32>}

const MAX_FOCUS:usize=8;
const PARTY_SIZE:usize=6;
/// Whether someone else leads the person, so that only waiting on them is theirs to do.
pub fn led(view:&Observation)->bool {
    view.me.raid.as_ref().map_or_else(||view.me.party.as_ref().is_some_and(|party|!party.suspended&&party.leader!=view.me.id),|raid|raid.leader!=view.me.id)
}
pub fn hunt_hours(content:&Content)->u8 {content.runtime.verb(VerbName::Hunt).map_or(1,|verb|u8::try_from(content.verbs[verb.index()].max_minutes/60).unwrap_or(u8::MAX).max(1))}
/// An instant act with the shortest wait to carry it, so its answer comes at once.
pub(crate) fn act(act:Act)->Intent {Intent::Do {turn:Turn {acts:vec![act],action:Action::Wait {minutes:1}}}}
pub(crate) fn action(action:Action)->Intent {Intent::Do {turn:Turn {acts:Vec::new(),action}}}
fn danger(view:&Observation,content:&Content,place:LocationId)->Danger {
    if content.locations[place.index()].safe {return Danger::Safe;}
    content.runtime.fact(FactName::ZoneDanger).and_then(|kind|view.beliefs.iter().find(|belief|belief.fact.kind==kind&&belief.fact.a==u32::from(place.0)))
        .map_or(Danger::Unknown,|belief|Danger::Believed {level:belief.value,confidence:u16::try_from(belief.confidence.get()).expect("confidence fits"),source:belief.source.clone(),worth:worth(view,content,belief.value)})
}
fn worth(view:&Observation,content:&Content,level:i32)->u16 {content.tuning.xp_danger.iter().take_while(|(gap,_)|i32::from(*gap)<=level-i32::from(view.me.level)).last().map_or(0,|(_,share)|*share)}
/// Every choice the person can see.
pub fn offers(sight:&Sight)->Vec<Offer> {
    let &Sight {view,content,now,underway,heed,joining,name,tend,..}=sight;
    let mut offers=Vec::new();let led=led(view);
    let mut offer=|key:String,domain,label:String,intent:Intent,col:Option<u32>,minutes:Option<u32>,danger:Option<Danger>,why:Option<String>|{
        let own=match &intent {Intent::Do {turn}=>!matches!(turn.action,Action::Wait {..}|Action::BattleMove {..}),Intent::Pursue {..}|Intent::Expedition {..}|Intent::Resume|Intent::TurnBack=>true,_=>false};
        let asked=matches!(&intent,Intent::Do {turn} if turn.acts.iter().any(|act|matches!(act,Act::Propose {to,proposal,..} if view.commitments.iter().any(|held|held.state==CommitmentState::Proposed&&held.proposer==view.me.id&&held.recipient==*to&&std::mem::discriminant(&held.proposal)==std::mem::discriminant(proposal)))));
        let blocked=why.or_else(||asked.then(||"you have already asked".to_owned())).or_else(||(led&&own).then(||"your party's leader decides that".to_owned())).or_else(||(joining&&own).then(||"you are waiting to join a party".to_owned())).or_else(||col.filter(|price|*price>view.me.col).map(|price|format!("costs {price} col and you have {}",view.me.col)));
        offers.push(Offer {key,domain,label,intent,col,minutes,danger,blocked});
    };
    if let Some(battle)=&view.battle {
        for (index,option) in battle.options.iter().enumerate() {
            let Ok(option_id)=u32::try_from(index) else {break;};
            for source in &option.sources {for target in &battle.target_groups[option.target_group as usize] {
                let who=target.actor.map_or_else(||"self".into(),|actor|actor.to_string());
                offer(format!("move:{index}:{}:{who}",source.instance),Domain::Combat,format!("{} on {who}",option.ability),action(Action::BattleMove {option:option_id,instance:source.instance,target:target.actor,aim:None}),None,None,None,None);
            }}
        }
        return offers;
    }
    let here=view.here.location;let safe=content.locations[here.index()].safe;let place=|id:LocationId|content.locations[id.index()].name.as_str();
    let party=view.me.party.as_ref();let mates=|id:PlayerId|id!=view.me.id&&party.is_some_and(|party|party.members.contains(&id));
    if let Some(underway)=underway {
        let what=match &underway.aim {
            Aim::Goal(goal)=>format!("go on with {}",content.goals[goal.index()].name.replace('-'," ")),Aim::Follow=>"go on with the party".into(),
            Aim::Expedition {turned:true,..}=>"go on home".into(),
            Aim::Expedition {to,work,..}=>format!("press on: {} {}",match work {Work::Hunt=>"hunt",Work::Search=>"search",Work::Reach=>"reach"},place(*to)),
        };
        offer("resume".into(),Domain::Exploration,what,Intent::Resume,None,None,None,None);
        if matches!(underway.aim,Aim::Expedition {turned:false,..})&&!safe {offer("turn-back".into(),Domain::Exploration,"turn back for safety".into(),Intent::TurnBack,None,None,None,None);}
    }
    for message in &view.inbox {if let MessageContent::Proposal(proposal)=&message.content {
        let kind=proposal_words(proposal);
        let full=match proposal {Proposal::PartyInvite if party.is_some()=>Some("you already belong to a party"),Proposal::Membership if view.me.group.is_some()=>Some("you already belong to a guild"),Proposal::Meal {at,..} if *at!=here=>Some("only at their table"),_=>None};
        for (word,accept) in [("accept",true),("refuse",false)] {
            offer(format!("{word}:{}",message.id.0),Domain::Social,format!("{word} {kind} from {}",name(message.from)),Intent::Answer {message:message.id,accept},None,Some(1),None,full.filter(|_|accept).map(str::to_owned));
        }
    }}
    for (word,whom,said) in [("anyone",Heed::Anyone,"let anyone's proposals interrupt you"),("known",Heed::Known,"let only friends, party and guild interrupt you"),("nobody",Heed::Nobody,"let nobody's proposals interrupt you")] {
        if whom!=heed {offer(format!("heed:{word}"),Domain::Social,said.into(),Intent::Heed {whom},None,None,None,None);}
    }
    for (index,chance) in view.opportunities.iter().enumerate() {
        offer(format!("chance:{}:{index}",chance.storylet.0),Domain::Social,chance.cast.iter().enumerate().fold(chance.description.clone(),|said,(index,person)|said.replace(&format!("{{p{index}}}"),&name(*person))),act(chance.act.clone()),None,Some(1),None,None);
    }
    if view.me.raid.is_none()&&party.is_none_or(|party|party.leader==view.me.id&&party.members.len()<PARTY_SIZE) {
        for person in view.here.players.iter().filter(|person|person.party.is_none()&&person.raid.is_none()) {
            offer(format!("invite:{}",person.player.0),Domain::Party,format!("invite {} (level {}) to your party",name(person.player),person.level),act(Act::Propose {to:person.player,proposal:Proposal::PartyInvite,via:None}),None,Some(1),None,None);
        }
    }
    for told in crate::news::news(view,content,now) {if let News::Raid {boss,caller,at,starts,..}=told&&caller!=view.me.id&&view.here.players.iter().any(|person|person.player==caller) {
        offer(format!("join-raid:{}:{}",boss.0,caller.0),Domain::Party,format!("ask {} for a place in the raid on {}, day {} at {:02}:{:02}{}",name(caller),content.bosses[boss.index()].name,starts.day(),starts.minute_of_day()/60,starts.minute_of_day()%60,at.map_or_else(String::new,|at|format!(" from {}",place(at)))),act(Act::Propose {to:caller,proposal:Proposal::RaidSignup {boss},via:None}),None,Some(1),None,None);
    }}
    if led&&party.is_some() {
        offer("follow".into(),Domain::Party,"go with the party for up to a day".into(),Intent::Follow {hours:24,spend:view.me.col/4},None,Some(24*MINUTES_PER_HOUR),None,None);
        // Only someone shaken, somewhere in the climb, asks it, and once.
        let climbing=match content.locations[view.here.location.index()].kind {
            a2_content::LocationKind::Labyrinth=>true,
            a2_content::LocationKind::Boss=>!content.bosses.iter().any(|boss|boss.field&&boss.location==view.here.location),
            _=>false,
        };
        if climbing&&view.me.nerve.level>=3&&!view.me.nerve.asked_turnback {offer("ask-turn-back".into(),Domain::Party,"ask the party to turn back".into(),act(Act::AskTurnBack),None,Some(1),None,None);}
    }
    if party.is_some() {offer("leave-party".into(),Domain::Party,"leave the party".into(),act(Act::LeaveParty),None,Some(1),None,None);}
    for goal in content.goals.iter().filter(|goal|!content.is_retired(goal.id)) {
        offer(format!("pursue:{}",goal.name),Domain::Goals,format!("{} for up to a day",goal.name.replace('-'," ")),Intent::Pursue {goal:goal.id,hours:24,spend:view.me.col/2},None,Some(24*MINUTES_PER_HOUR),None,None);
    }
    let standing=a2_agent::believed_standing_boss(view,content).map(|(boss,_)|&content.bosses[boss.index()]);
    for ground in a2_agent::wild_ground(view,content) {
        let risk=Some(danger(view,content,ground.place));let id=ground.place.0;
        let mut go=|word:&str,label:String,work|offer(format!("{word}:{id}"),Domain::Exploration,label,Intent::Expedition {to:ground.place,work,hours:12,spend:view.me.col/4},None,Some(ground.minutes),risk.clone(),None);
        match content.locations[ground.place.index()].kind {
            LocationKind::Boss=>if let Some(boss)=standing.filter(|boss|boss.location==ground.place) {go("reach",format!("go to face {} at {}",boss.name,place(ground.place)),Work::Reach);},
            _=>{
                go("hunt-at",format!("hunt {} until it is time to come home",place(ground.place)),Work::Hunt);
                go("search-at",format!("search {}",place(ground.place)),Work::Search);
            }
        }
    }
    for route in &view.here.routes {
        offer(format!("travel:{}",route.to.0),Domain::Exploration,format!("travel to {}",place(route.to)),action(Action::Travel {to:route.to}),(route.fee>0).then_some(route.fee),Some(u32::from(route.minutes)),Some(danger(view,content,route.to)),None);
    }
    let risk=danger(view,content,here);let hunt=hunt_hours(content);
    if !safe&&content.locations[here.index()].encounter_table.is_some() {offer("hunt".into(),Domain::Combat,format!("hunt here, {} minutes",u32::from(hunt)*60),action(Action::Hunt {hours:hunt}),None,Some(u32::from(hunt)*60),Some(risk.clone()),None);}
    if !safe&&matches!(content.locations[here.index()].kind,LocationKind::Field|LocationKind::Labyrinth) {offer("explore".into(),Domain::Exploration,format!("explore {}",place(here)),action(Action::Explore),None,None,Some(risk),None);}
    if let Some(boss)=standing.filter(|boss|boss.location==here) {offer("fight-boss".into(),Domain::Combat,format!("fight {}",boss.name),action(Action::FightBoss),None,None,Some(Danger::Unknown),None);}
    let policy=|change:&dyn Fn(&mut Policy)|{let mut policy=view.me.policy.clone();change(&mut policy);act(Act::SetPolicy {policy})};
    for (word,share) in [("cautious",600),("steady",400),("bold",200)] {
        if i32::from(view.me.policy.retreat_below.get())!=share {offer(format!("risk:{word}"),Domain::Combat,format!("fight {word}: fall back below {}% health",share/10),policy(&|policy|policy.retreat_below=Permille::new(share)),None,Some(1),None,None);}
    }
    for (word,share) in [("early",600),("late",300)] {
        if i32::from(view.me.policy.potion_below.get())!=share {offer(format!("drink:{word}"),Domain::Combat,format!("drink remedies in a fight below {}% health",share/10),policy(&|policy|policy.potion_below=Permille::new(share)),None,Some(1),None,None);}
    }
    for (word,encounters,said) in [("avoid",EncounterPolicy::AvoidStronger,"slip past whatever looks stronger than you"),("pick",EncounterPolicy::TakeWeaker,"take on only what looks weaker than you"),("all",EncounterPolicy::AlwaysFight,"fight whatever you meet")] {
        if view.me.policy.encounters!=encounters {offer(format!("meet:{word}"),Domain::Combat,said.into(),policy(&|policy|policy.encounters=encounters.clone()),None,Some(1),None,None);}
    }
    let (word,fights)=if view.me.policy.fights==FightMode::ByHand {("habit",FightMode::Habit)} else {("by-hand",FightMode::ByHand)};
    offer(format!("fights:{word}"),Domain::Combat,format!("choose fight moves {word}"),policy(&|policy|policy.fights=fights.clone()),None,Some(1),None,None);
    let injured=!view.me.injuries.is_empty();
    if injured {
        if let Some(minutes)=tend(view.me.id,Care::Own) {offer("treat:own".into(),Domain::Daily,"tend your wounds".into(),action(Action::Treat {patient:view.me.id,care:Care::Own}),None,Some(minutes),None,None);}
        if let Some(minutes)=tend(view.me.id,Care::Town) {offer("treat:town".into(),Domain::Daily,"see the town's healer".into(),action(Action::Treat {patient:view.me.id,care:Care::Town}),view.here.life.care.healer.as_ref().map(|quote|quote.visit),Some(minutes),None,None);}
        for practice in &view.here.life.care.practices {let care=Care::Medic {medic:practice.medic};if let Some(minutes)=tend(view.me.id,care) {
            offer(format!("treat:{}",practice.medic.0),Domain::Daily,format!("have {} tend your wounds",name(practice.medic)),action(Action::Treat {patient:view.me.id,care}),Some(practice.quote.visit),Some(minutes),None,None);
        }}
    }
    for mate in view.here.players.iter().filter(|seen|mates(seen.player)&&(seen.hurt.bleeding||seen.hurt.open>0||seen.hurt.unset||seen.hurt.infection>0)) {
        if let Some(minutes)=tend(mate.player,Care::Own) {offer(format!("tend:{}",mate.player.0),Domain::Party,format!("tend {}'s wounds",name(mate.player)),action(Action::Treat {patient:mate.player,care:Care::Own}),None,Some(minutes),None,None);}
    }
    for held in view.me.larder.pantry.iter().filter(|held|held.qty>0&&matches!(content.remedy_kind(held.kind),Some(RemedyKind::Bandage|RemedyKind::Salve|RemedyKind::Poultice))) {
        for mate in view.here.players.iter().filter(|seen|mates(seen.player)&&(seen.hurt.bleeding||seen.hurt.open>0)) {
            offer(format!("aid:{}:{}:{}",mate.player.0,held.kind.0,held.grade),Domain::Party,format!("use {} on {}",content.items[held.kind.index()].name,name(mate.player)),act(Act::Use {kind:held.kind,grade:held.grade,on:Some(mate.player)}),None,Some(1),None,None);
        }
    }
    let hurt=view.me.hp<view.me.hp_max;
    for held in &view.me.larder.pantry {
        let useful=match content.remedy_kind(held.kind) {Some(RemedyKind::QuickDraught|RemedyKind::SlowDraught)=>hurt,Some(RemedyKind::Bandage|RemedyKind::Salve|RemedyKind::Poultice)=>injured,Some(RemedyKind::NerveDraught)=>view.me.stress>=view.me.stress_shaken,_=>false};
        if useful {offer(format!("use:{}:{}",held.kind.0,held.grade),Domain::Daily,format!("use {} ({} held)",content.items[held.kind.index()].name,held.qty),act(Act::Use {kind:held.kind,grade:held.grade,on:None}),None,Some(1),None,None);}
    }
    if let Some(inn)=&view.here.inn {offer("rest:inn".into(),Domain::Daily,"sleep six hours at the inn".into(),action(Action::RestToHeal {hours:6}),Some(inn.fee),Some(360),None,None);}
    let camps=content.locations[here.index()].kind==LocationKind::Labyrinth;
    if safe||camps {offer("rest".into(),Domain::Daily,if camps {"camp here six hours"} else {"rest six hours"}.into(),action(Action::Rest {hours:6}),None,Some(360),None,None);}
    offer("wait".into(),Domain::Daily,"wait an hour".into(),action(Action::Wait {minutes:60}),None,Some(60),None,None);
    let worn=|item:ItemId|view.me.weapon.iter().chain(view.me.armor.iter()).any(|held|held.item==item);
    for entry in &view.me.inventory {if let Some(item)=entry.item&&matches!(content.items[entry.kind.index()].kind,ItemKind::Weapon|ItemKind::Armor)&&!worn(item) {
        offer(format!("equip:{}",item.0),Domain::Gear,format!("equip {} +{}",content.items[entry.kind.index()].name,entry.plus),act(Act::Equip {item}),None,Some(1),None,None);
    }}
    if safe {for slot in 0..if content.materials_rules.third_slot_level>0&&view.me.level>=content.materials_rules.third_slot_level {3} else {2} {
        let held=view.me.skills.iter().find(|skill|skill.slot==slot);
        for skill in content.skills.iter().filter(|skill|!content.is_retired(skill.id)&&!view.me.skills.iter().any(|held|held.skill==skill.id)) {
            offer(format!("skill:{slot}:{}",skill.id.0),Domain::Gear,held.map_or_else(||format!("take up {}",skill.name),|held|format!("take up {} instead of {}",skill.name,content.skills[held.skill.index()].name)),act(Act::SetSkillSlot {slot,skill:skill.id}),None,Some(1),None,None);
        }
    }}
    crate::bonds::people(sight,&mut offer);crate::bonds::guild(sight,&mut offer);
    for vendor in &view.here.vendors {
        for stock in &vendor.stock {offer(format!("buy:{}:{}",vendor.vendor.0,stock.kind.0),Domain::Economy,format!("buy {}",content.items[stock.kind.index()].name),act(Act::Buy {vendor:vendor.vendor,item:stock.kind,qty:1}),Some(stock.buy_price),Some(1),None,None);}
        for quote in vendor.buyback.iter().filter(|quote|quote.unit_price>0&&view.me.inventory.iter().any(|entry|entry.kind==quote.kind&&entry.qty>0&&!entry.item.is_some_and(worn))) {offer(format!("sell:{}:{}",vendor.vendor.0,quote.kind.0),Domain::Economy,format!("sell {} for {} col",content.items[quote.kind.index()].name,quote.unit_price),act(Act::Sell {vendor:vendor.vendor,item:quote.kind,qty:1}),None,Some(1),None,None);}
    }
    offers
}
/// The few open choices the moment calls for, most pressing first: what stopped time, then the body, then company, then good ground and the goals the person holds.
pub fn focus(sight:&Sight,why:&Stop,offers:&[Offer])->Vec<String> {
    let &Sight {view,content,underway,..}=sight;
    let mut focus:Vec<String>=Vec::new();
    let mut put=|key:&str|{if focus.len()<MAX_FOCUS&&!focus.iter().any(|held|held==key)&&offers.iter().any(|offer|offer.key==key&&offer.blocked.is_none()) {focus.push(key.to_owned());}};
    if view.battle.is_some() {for offer in offers {put(&offer.key);}return focus;}
    let each=|prefix:&str,put:&mut dyn FnMut(&str)|{for offer in offers.iter().filter(|offer|offer.key.starts_with(prefix)) {put(&offer.key);}};
    if let Stop::Proposal {message}=why {put(&format!("accept:{}",message.0));put(&format!("refuse:{}",message.0));}
    let outside=!content.locations[view.here.location.index()].safe;
    let weak=u64::from(view.me.hp)*2<u64::from(view.me.hp_max);let tired=view.me.fatigue>=content.household.bedtime_fatigue.max(1);
    each("vote:",&mut put);each("confess:",&mut put);each("deny:",&mut put);
    if outside&&underway.is_some() {put("resume");put("turn-back");}
    put("fight-boss");
    each("treat:",&mut put);each("tend:",&mut put);if let Stop::CompanionHurt {who}=why {each(&format!("aid:{}:",who.0),&mut put);}
    if weak {each("use:",&mut put);}
    if weak||tired||!view.me.injuries.is_empty() {put("rest:inn");put("rest");}
    if outside&&weak {put("ask-turn-back");}
    if view.me.stress>=view.me.stress_shaken {each("confide:",&mut put);}
    put("resume");put("follow");each("join-raid:",&mut put);
    let level=i32::from(view.me.level);
    if !outside&&view.me.party.is_none() {if let Some(mate)=view.here.players.iter().filter(|person|offers.iter().any(|offer|offer.key==format!("invite:{}",person.player.0))).min_by_key(|person|((i32::from(person.level)-level).abs(),!view.relationships.iter().any(|known|known.player==person.player&&known.friend),person.player)) {put(&format!("invite:{}",mate.player.0));}}
    let mut wild=a2_agent::wild_ground(view,content);wild.retain(|ground|content.locations[ground.place.index()].kind!=LocationKind::Boss&&ground.danger.is_none_or(|danger|danger<=level+2&&worth(view,content,danger)>0));
    if let Some(best)=wild.iter().filter_map(|ground|Some(((ground.danger?-level-1).abs(),ground.minutes,ground.place))).min() {put(&format!("hunt-at:{}",best.2.0));}
    if let Some(ground)=wild.iter().filter(|ground|!view.me.explored_locations.contains(&ground.place)).min_by_key(|ground|(ground.minutes,ground.place)) {put(&format!("search-at:{}",ground.place.0));}
    for held in &view.mind.goals {put(&format!("pursue:{}",content.goals[held.kind.index()].name));}
    put("pursue:level-up");put("pursue:upgrade-weapon");put("pursue:earn-col");
    focus
}
fn proposal_words(proposal:&Proposal)->&'static str {match proposal {
    Proposal::Duel {..}=>"a duel",Proposal::Bribe {..}=>"a bribe",Proposal::Exchange {..}=>"a trade",Proposal::Commission {..}=>"a commission",Proposal::Pay {..}=>"a payment",Proposal::Meet {..}=>"a meeting",
    Proposal::Escort {..}=>"an escort",Proposal::GuildAttackOrder {..}=>"a guild attack order",Proposal::GuildBacking {..}=>"a call for guild backing",Proposal::GuildPact {..}=>"a guild pact",Proposal::GuildMerger {..}=>"a guild merger",
    Proposal::GuildOrder {..}=>"a guild order",Proposal::Membership=>"guild membership",Proposal::PartyInvite=>"a party invitation",Proposal::Friend=>"friendship",Proposal::RaidSignup {..}=>"a raid signup",Proposal::Lesson {..}=>"a lesson",
    Proposal::Apprenticeship {..}=>"an apprenticeship",Proposal::Outing {..}=>"an outing",Proposal::Spar {..}=>"a sparring bout",Proposal::Tenancy {..}=>"a shared home",Proposal::Loan {..}=>"a loan",Proposal::Date {..}=>"a date",
    Proposal::Marriage {..}=>"marriage",Proposal::Intimacy {..}=>"intimacy",Proposal::Reconcile {..}=>"a reconciliation",Proposal::Meal {..}=>"a meal",
}}
