//! One person's game from the terminal: played by someone in words, by a program in JSON lines, or by a built-in player.
use std::collections::BTreeMap;
use std::io::{self,BufRead,Write};
use std::path::{Path,PathBuf};
use std::sync::Arc;
#[expect(clippy::disallowed_types,reason="waits are timed for the report and never enter the game")]
use std::time::Instant;
use serde::{Deserialize,Serialize};
use a2_base::{SimTime,ids::*,time::MINUTES_PER_DAY};
use a2_content::runtime::GoalName;
use a2_protocol::{BeliefSource,MessageContent,Observation,Proposal};
use a2_runtime::news::{Hearing,News};
use a2_runtime::play::{Aim,Choice,Decision,Domain,Ending,Intent,Play,Progress,Refusal,Step,Stop,Tally,Work};
use a2_sim::World;
use crate::{Result,RunOptions,reader};

pub struct Options {pub person:String,pub load:Option<PathBuf>,pub sheet:Option<PathBuf>,pub makings:bool,pub json:bool,pub policy:Option<String>,pub seeds:Vec<u64>,pub check:bool,pub run:RunOptions}

/// What a program sends, one JSON value on each line.
#[derive(Deserialize)]
#[serde(rename_all="kebab-case",deny_unknown_fields)]
enum Request {Take {revision:u32,key:String},Choose(Choice),Observe,News,History,Save(PathBuf),Quit}
/// What it is sent back.
#[derive(Serialize)]
#[serde(rename_all="kebab-case")]
enum Reply<'a> {
    Decision {observation:&'a Observation,decision:&'a Decision},
    Progress(&'a Progress),
    Refused(&'a Refusal),
    Invalid(String),
    News(&'a [News]),
    History(&'a [a2_protocol::JournalEntry]),
    Saved(&'a Path),
    Over {ending:Ending,digest:String},
}

const GOAL_HOURS:u16=24;
const FIELD_HOURS:u16=12;
/// Decisions in a row at one instant after which a built-in player is caught in a loop.
const MAX_STILL:u32=40;
/// Work done between looks at the clock; its size never shows in the outcome.
const SLICE:u32=1_000_000;

/// Plays the choice just made out to the next decision.
pub fn settle(play:&mut Play,slice:u32)->Result<Progress> {
    let mut whole=play.advance(slice)?;
    while whole.stop==Stop::Working {whole.extend(play.advance(slice)?);}
    Ok(whole)
}

pub fn run(options:&Options)->Result<()> {
    let release=crate::load_input(&options.run)?;let packs=release.packs();
    let fresh=|seed:u64|World::new_shared(Arc::clone(packs.content()),Arc::clone(packs.battle()),seed).told_in(Arc::clone(packs.telling()));
    if options.makings {println!("{}",serde_json::to_string_pretty(&a2_runtime::birth::makings(packs.content()))?);return Ok(());}
    let until=crate::cap_time(options.run.day_cap)?;
    let person=|world:&World|->Result<PlayerId> {
        if let Ok(raw)=options.person.parse::<u32>() {return world.players.get(raw as usize).map(|person|person.id).ok_or_else(||format!("unknown person {raw}").into());}
        let held:Vec<_>=world.players.iter().filter(|person|world.player_name(person.id)==options.person).map(|person|person.id).collect();
        match held.as_slice() {[id]=>Ok(*id),_=>Err("that name is absent or ambiguous; use an ID".into())}
    };
    if let Some(policy)=&options.policy {
        let personas:Vec<&Persona>=if policy=="all" {PERSONAS.iter().collect()} else {vec![PERSONAS.iter().find(|persona|persona.name==policy).ok_or_else(||format!("unknown policy {policy}; choose all or one of {}",PERSONAS.iter().map(|persona|persona.name).collect::<Vec<_>>().join(", ")))?]};
        if let Some(root)=&options.run.output {std::fs::create_dir_all(root)?;}
        let mut reports=Vec::new();
        for &seed in &options.seeds {
            let world=fresh(seed);let first=person(&world)?;
            for (index,persona) in personas.iter().enumerate() {
                let who=PlayerId((first.0+u32::try_from(index)?)%u32::try_from(world.players.len())?);
                let start=Play::new(world.clone(),who)?;
                let report=watch(start,persona,seed,until,options.check,options.run.output.as_deref())?;
                if options.json {println!("{}",serde_json::to_string(&report)?);} else {println!("{}",report.line());}
                reports.push(report);
            }
        }
        if !options.json {println!("{}",totals(&reports));}
        if let Some(broken)=reports.iter().find(|report|report.replayed==Some(false)) {return Err(format!("{} on seed {} did not replay to the same game",broken.persona,broken.seed).into());}
        return Ok(());
    }
    let mut play=if let Some(path)=&options.load {Play::restore(packs.content(),packs.battle(),&std::fs::read(path)?)?.told_in(Arc::clone(packs.telling()))} else {
        let mut world=fresh(options.run.seed);let who=person(&world)?;
        if let Some(path)=&options.sheet {
            let sheet=std::fs::read(path).map_err(|error|error.to_string()).and_then(|bytes|serde_json::from_slice::<a2_runtime::birth::Birth>(&bytes).map_err(|error|error.to_string()))
                .and_then(|birth|birth.sheet(packs.content())).map_err(|error|format!("{}: {error}",path.display()))?;
            world=World::new_shared_given(Arc::clone(packs.content()),Arc::clone(packs.battle()),options.run.seed,&[(who,sheet)])?.told_in(Arc::clone(packs.telling()));
        }
        Play::new(world,who)?
    };
    if options.json {converse(&mut play,until)} else {narrate(&mut play,until)}
}

fn line(reply:&Reply)->Result<()> {let mut out=io::stdout().lock();serde_json::to_writer(&mut out,reply)?;out.write_all(b"\n")?;out.flush()?;Ok(())}
/// Keeps a game whole: a save that fails or is interrupted leaves the one before it.
fn save(play:&Play,path:&Path)->Result<()> {
    let mut part=path.as_os_str().to_owned();part.push(".part");let part=PathBuf::from(part);
    let kept=keep(&part,path,&play.save());
    if kept.is_err() {let _=std::fs::remove_file(&part);}
    kept.map_err(|error|format!("{} could not be saved: {error}",path.display()).into())
}
fn keep(part:&Path,path:&Path,bytes:&[u8])->io::Result<()> {
    if let Err(error)=std::fs::remove_file(part)&&error.kind()!=io::ErrorKind::NotFound {return Err(error);}
    let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(part)?;
    file.write_all(bytes)?;file.sync_all()?;std::fs::rename(part,path)?;
    let folder=path.parent().filter(|folder|!folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::File::open(folder)?.sync_all()
}
fn over(play:&Play)->Option<Reply<'static>> {play.ending().map(|ending|Reply::Over {ending,digest:a2_sim::world::hex(&play.digest())})}

fn converse(play:&mut Play,until:SimTime)->Result<()> {
    let show=|play:&Play|->Result<()> {match play.decision() {Ok(decision)=>line(&Reply::Decision {observation:&play.observe(),decision:&decision}),Err(refusal)=>line(&Reply::Refused(&refusal))}};
    if play.ending().is_none() {show(play)?;}
    for request in io::stdin().lock().lines() {
        let taken=match serde_json::from_str::<Request>(&request?) {
            Err(error)=>{line(&Reply::Invalid(error.to_string()))?;continue;}
            Ok(Request::Quit)=>return Ok(()),
            Ok(Request::Observe)=>{show(play)?;continue;}
            Ok(Request::News)=>{line(&Reply::News(&play.news()))?;continue;}
            Ok(Request::History)=>{line(&Reply::History(&play.world().journal(play.actor())))?;continue;}
            Ok(Request::Save(path))=>{save(play,&path)?;line(&Reply::Saved(&path))?;continue;}
            Ok(Request::Take {revision,key})=>play.take(revision,&key),
            Ok(Request::Choose(choice))=>play.choose(choice.revision,choice.intent),
        };
        if let Err(refusal)=taken {line(&Reply::Refused(&refusal))?;continue;}
        line(&Reply::Progress(&settle(play,SLICE)?))?;
        if let Some(over)=over(play) {line(&over)?;} else if play.now()>=until {return Ok(());} else {show(play)?;}
    }
    Ok(())
}

const TEXT_HELP:&str="KEY or NUMBER         take an offer
offers [DOMAIN]       list every offer: combat, social, party, goals, exploration, daily, economy or gear
pursue GOAL [HOURS] [COL]   work toward a goal, within a time and a spending limit
hunt PLACE [HOURS] [COL] | search PLACE [HOURS] [COL]   go out to a place you know a way to, and come back
resume | turn-back    go on with what was interrupted, or leave off an expedition
look | status | mind | map | relationships | messages | commitments | incidents
news                  what you have heard of the front, of raids being called and of your dead
history [DAYS]        what you have lived through
save PATH | help | quit
{\"do\":{\"turn\":...}}    any turn the protocol has, as JSON";

fn narrate(play:&mut Play,until:SimTime)->Result<()> {
    let mut lines=io::stdin().lock().lines();let mut shown=None;
    loop {
        let decision=match play.decision() {Ok(decision)=>decision,Err(Refusal::Over {ending})=>{println!("{}\n{}",ended(ending),reader::journal(&recent(play,7),play.world()));return Ok(());}Err(refusal)=>return Err(format!("{refusal:?}").into())};
        if play.now()>=until {println!("The last day has come. {}",a2_sim::world::hex(&play.digest()));return Ok(());}
        if shown!=Some(decision.revision) {println!("{}",scene(play,&decision));shown=Some(decision.revision);}
        print!("> ");io::stdout().flush()?;
        let Some(typed)=lines.next() else {return Ok(());};let typed=typed?;let words:Vec<&str>=typed.split_whitespace().collect();
        let part=|part:reader::Inspect|println!("{}",part.read(&play.observe(),play.world()));
        let taken=match words.as_slice() {
            []=>continue,
            ["quit"]=>return Ok(()),
            ["help"]=>{println!("{TEXT_HELP}");continue;}
            ["look"]=>{part(reader::Inspect::Look);continue;}
            ["status"]=>{part(reader::Inspect::Status);continue;}
            ["mind"]=>{part(reader::Inspect::Mind);continue;}
            ["map"]=>{part(reader::Inspect::Map);continue;}
            ["relationships"]=>{part(reader::Inspect::Relationships);continue;}
            ["messages"]=>{part(reader::Inspect::Messages);continue;}
            ["commitments"]=>{part(reader::Inspect::Commitments);continue;}
            ["incidents"]=>{part(reader::Inspect::Incidents);continue;}
            ["news"]=>{println!("{}",heard(&play.news(),play.world()));continue;}
            ["offers"]=>{println!("{}",listed(&decision,None));continue;}
            ["offers",only]=>{match serde_json::from_value::<Domain>((*only).into()) {Ok(only)=>println!("{}",listed(&decision,Some(only))),Err(_)=>println!("There is no domain {only}; help lists them.")}continue;}
            ["history",days @ ..]=>{match days.first().map_or(Ok(7),|days|days.parse()) {Ok(days)=>println!("{}",reader::journal(&recent(play,days),play.world())),Err(error)=>println!("days: {error}")}continue;}
            ["save",path]=>{match save(play,Path::new(path)) {Ok(())=>println!("Saved to {path}."),Err(error)=>println!("{error}")}continue;}
            ["pursue",goal,bounds @ ..]=>{
                let Some(definition)=play.world().content.goals.iter().find(|held|held.name==*goal) else {println!("There is no goal {goal}; see offers goals.");continue;};
                let limits=(bounds.first().map_or(Ok(GOAL_HOURS),|hours|hours.parse()),bounds.get(1).map_or(Ok(play.observe().me.col/2),|spend|spend.parse()));
                let (Ok(hours),Ok(spend))=limits else {println!("pursue GOAL [HOURS] [COL]");continue;};
                play.choose(decision.revision,Intent::Pursue {goal:definition.id,hours,spend})
            }
            [word @ ("hunt"|"search"),place,bounds @ ..]=>{
                let known=a2_sim::agent::wild_ground(&play.observe(),&play.world().content);
                let Some(to)=known.iter().map(|ground|ground.place).find(|id|place.parse()==Ok(id.0)||play.world().content.locations[id.index()].name.replace(' ',"-").eq_ignore_ascii_case(place)) else {println!("You know no way to {place}; write its name with hyphens, as offers exploration lists it.");continue;};
                let limits=(bounds.first().map_or(Ok(FIELD_HOURS),|hours|hours.parse()),bounds.get(1).map_or(Ok(play.observe().me.col/4),|spend|spend.parse()));
                let (Ok(hours),Ok(spend))=limits else {println!("{word} PLACE [HOURS] [COL]");continue;};
                play.choose(decision.revision,Intent::Expedition {to,work:if *word=="hunt" {Work::Hunt} else {Work::Search},hours,spend})
            }
            _ if typed.trim_start().starts_with('{')=>match serde_json::from_str::<Intent>(&typed) {Ok(intent)=>play.choose(decision.revision,intent),Err(error)=>{println!("{error}");continue;}},
            [key]=>{
                let key=key.parse::<usize>().ok().and_then(|number|decision.offers.get(number.checked_sub(1)?)).map_or(*key,|offer|offer.key.as_str());
                play.take(decision.revision,key)
            }
            _=>{println!("{TEXT_HELP}");continue;}
        };
        match taken {Ok(())=>{let progress=settle(play,SLICE)?;println!("{}",told(&progress,play.world()));}Err(refusal)=>println!("{}",refused(&refusal))}
    }
}

fn recent(play:&Play,days:u32)->Vec<a2_protocol::JournalEntry> {
    let since=play.now().day().saturating_sub(days);
    play.world().journal_since(play.actor(),since)
}
fn heard(news:&[News],world:&World)->String {
    let boss=|id:&BossId|{let boss=&world.content.bosses[id.index()];format!("{} on floor {}",boss.name,world.content.runtime.floor_of(boss.location))};let who=|id:&PlayerId|world.player_name(*id);
    let source=|heard:&Hearing|format!("{} ({}% sure, {})",match &heard.source {BeliefSource::Observed=>"you saw it yourself".to_owned(),BeliefSource::Told {source}=>format!("{} told you",who(source)),
        BeliefSource::Registry {location}=>format!("read in {}",world.content.locations[location.index()].name),BeliefSource::Guide {author,..}=>format!("from a guide by {}",who(author))},heard.confidence/10,clock(heard.learned));
    news.iter().map(|news|match news {
        News::Front {fallen,standing}=>format!("{} {}",fallen.as_ref().map_or_else(||"You have heard of no boss falling.".into(),|(id,heard)|format!("{} has fallen: {}.",boss(id),source(heard))),
            standing.as_ref().map_or_else(||"None is left, as far as you know.".into(),|id|format!("As far as you know {} bars the way.",boss(id)))),
        News::Raid {boss:id,caller,at,starts,heard}=>format!("{} calls a raid on {} for {}{}: {}.",who(caller),boss(id),clock(*starts),at.map_or_else(String::new,|at|format!(" from {}",world.content.locations[at.index()].name)),source(heard)),
        News::TurnedBack {boss:id,level,heard}=>format!("{} drove back a company of up to level {level}: {}.",boss(id),source(heard)),
        News::Death {person}=>format!("{} is dead.",who(person)),
    }).collect::<Vec<_>>().join("\n")
}
fn clock(time:SimTime)->String {let minute=time.minute_of_day();format!("day {}, {:02}:{:02}",time.day(),minute.div_euclid(60),minute.rem_euclid(60))}
/// A value's own name on the wire.
fn word(value:&impl Serialize)->String {
    match serde_json::to_value(value).expect("a protocol value serializes") {
        serde_json::Value::String(word)=>word,
        serde_json::Value::Object(fields)=>fields.keys().next().cloned().unwrap_or_default(),
        other=>other.to_string(),
    }
}
fn ended(ending:Ending)->&'static str {match ending {Ending::Died=>"You have died.",Ending::FloorCleared=>"The last floor is cleared.",Ending::AllDead=>"No one is left alive.",Ending::Stalled=>"The world has come to a standstill."}}
fn refused(refusal:&Refusal)->String {match refusal {
    Refusal::Stale {revision}=>format!("That belonged to an earlier decision; this is decision {revision}."),
    Refusal::Busy=>"You are already busy.".into(),Refusal::Over {ending}=>ended(*ending).into(),
    Refusal::UnknownOffer {key}=>format!("{key} is not offered here; offers lists what is, and help lists commands."),
    Refusal::Blocked {reason}=>format!("You cannot: {reason}."),Refusal::InvalidBounds=>"A goal takes between 1 hour and 14 days.".into(),
    Refusal::NothingUnderway=>"Nothing was interrupted.".into(),
    Refusal::FightMismatch=>"A battle move is for a fight, and a fight takes nothing else.".into(),
}}
fn stopped(stop:&Stop,world:&World)->String {match stop {
    Stop::Begun=>"Your game begins.".into(),Stop::Completed=>"Done.".into(),Stop::Refused {failure}=>format!("It did not happen: {}.",word(failure).replace('-'," ")),
    Stop::Achieved=>"You have reached your goal.".into(),Stop::Abandoned=>"You see no way on toward that goal now.".into(),Stop::TimeUp=>"The time you gave it is up.".into(),
    Stop::SpendLimit=>"The next step would cost more than you allowed.".into(),Stop::Proposal {..}=>"Someone wants an answer from you.".into(),Stop::Wounded=>"You are hurt.".into(),
    Stop::Shaken=>"Your nerve is going.".into(),Stop::Tired=>"You are worn out.".into(),Stop::CompanionHurt {who}=>format!("{} is hurt.",world.player_name(*who)),
    Stop::CompanionLost {who}=>format!("{} is no longer with you.",world.player_name(*who)),Stop::Arrived=>"You are there.".into(),
    Stop::Searched {found}=>if found.is_empty() {"You have searched the place and learned nothing new.".into()} else {format!("You have searched the place and learned {} new things.",found.len())},
    Stop::NoWay=>"You know no way on from here.".into(),Stop::Home=>"You are back in safety.".into(),Stop::Stuck=>"Nothing you try moves things on.".into(),Stop::Led=>"Someone else leads you now.".into(),Stop::Fight=>"You are in a fight.".into(),Stop::PartyOver=>"There is no one to follow.".into(),Stop::Over {ending}=>ended(*ending).into(),Stop::Working=>"Time is passing.".into(),
}}
fn deed(step:&Step,times:u32,world:&World)->String {
    let did=match &step.turn.action {a2_protocol::Action::Travel {to}=>world.content.locations.get(to.index()).map_or_else(||"travel".into(),|place|format!("travel to {}",place.name)),other=>word(other).replace('-'," ")};
    let mut said=format!("  {} · ",clock(step.at));
    for (index,act) in step.turn.acts.iter().enumerate() {
        said+=&word(act).replace('-'," ");
        if let Some((_,failure))=step.act_failures.iter().find(|(failed,_)|usize::from(*failed)==index) {said+=&format!(" (refused: {})",word(failure).replace('-'," "));}
        said+=", ";
    }
    said+=&did;if times>1 {said+=&format!(" ×{times}");}
    if let Some(failure)=&step.failure {said+=&format!(" (refused: {})",word(failure).replace('-'," "));}
    if let Some(outcome)=&step.outcome {
        for (count,unit) in [(i64::from(outcome.encounters_won),"fights won"),(i64::from(outcome.damage_taken),"damage taken"),(i64::from(outcome.xp),"xp"),(i64::from(outcome.col),"col"),(i64::try_from(outcome.loot.len()).expect("loot fits"),"things found")] {if count!=0 {said+=&format!(" · {count} {unit}");}}
    }
    said
}
const MOST_TOLD:usize=12;
fn told(progress:&Progress,world:&World)->String {
    let mut runs:Vec<(Step,u32)>=Vec::new();
    for step in &progress.steps {
        if let Some((first,times))=runs.last_mut().filter(|(first,_)|first.turn.action==step.turn.action&&step.turn.acts.is_empty()&&first.failure.is_none()&&step.failure.is_none())&&let (Some(sum),Some(more))=(&mut first.outcome,&step.outcome) {
            *times+=1;sum.encounters_won=sum.encounters_won.saturating_add(more.encounters_won);sum.damage_taken=sum.damage_taken.saturating_add(more.damage_taken);
            sum.xp=sum.xp.saturating_add(more.xp);sum.col=sum.col.saturating_add(more.col);sum.loot.extend(more.loot.iter().cloned());
        }else {runs.push((step.clone(),1));}
    }
    let mut lines:Vec<String>=runs.iter().map(|(step,times)|deed(step,*times,world)).collect();
    if !progress.told.is_empty() {
        let skipped=progress.told.len().saturating_sub(MOST_TOLD);
        if skipped>0 {lines.push(format!("  … {skipped} earlier; history lists them"));}
        lines.extend(progress.told.iter().skip(skipped).map(|entry|format!("  {} · {}",clock(entry.time),entry.text)));
    }
    lines.push(stopped(&progress.stop,world));lines.join("\n")
}
fn offered(index:usize,offer:&a2_runtime::play::Offer)->String {
    let mut said=format!("  {:>3} {}",index+1,offer.label);
    if let Some(col)=offer.col {said+=&format!(" · {col} col");}
    if let Some(minutes)=offer.minutes.filter(|minutes|*minutes>1) {said+=&format!(" · {}h{:02}",minutes/60,minutes%60);}
    match &offer.danger {None=>{}Some(a2_runtime::play::Danger::Safe)=>said+=" · safe",Some(a2_runtime::play::Danger::Unknown)=>said+=" · danger unknown to you",
        Some(a2_runtime::play::Danger::Believed {level,confidence,worth,..})=>said+=&format!(" · you believe it suits level {level} ({}% sure){}",confidence/10,if *worth==0 {", too easy to teach you anything"} else {""})}
    if let Some(reason)=&offer.blocked {said+=&format!(" · {reason}");}
    said+&format!(" [{}]",offer.key)
}
fn listed(decision:&Decision,only:Option<Domain>)->String {
    let mut groups:BTreeMap<Domain,Vec<String>>=BTreeMap::new();
    for (index,offer) in decision.offers.iter().enumerate() {groups.entry(offer.domain).or_default().push(offered(index,offer));}
    groups.into_iter().filter(|(domain,_)|only.is_none_or(|only|*domain==only)).map(|(domain,offers)|format!("{}\n{}",word(&domain),offers.join("\n"))).collect::<Vec<_>>().join("\n")
}
fn came_to(tally:&Tally)->String {
    [(i64::from(tally.fights),"fights won"),(i64::from(tally.xp),"xp"),(tally.col,"col"),(i64::from(tally.damage),"damage taken"),(i64::from(tally.remedies),"remedies used")].into_iter().filter(|(count,_)|*count!=0).map(|(count,unit)|format!("{count} {unit}")).collect::<Vec<_>>().join(", ")
}
/// Where the person stands and the few choices the moment calls for, with a count of the rest.
fn scene(play:&Play,decision:&Decision)->String {
    let view=play.observe();let me=&view.me;let place=|id:LocationId|play.world().content.locations[id.index()].name.clone();
    let weary=if me.fatigue>=play.world().content.tuning.fatigue_penalty_at {" · worn out"} else if me.fatigue>=play.world().content.household.bedtime_fatigue {" · tired"} else {""};
    let mut said=format!("\n{} · {} · level {} · health {}/{}{weary} · {} col{}",clock(decision.at),place(view.here.location),me.level,me.hp,me.hp_max,me.col,
        me.party.as_ref().filter(|party|party.members.len()>1).map_or_else(String::new,|party|format!(" · in a party of {}",party.members.len())));
    if let Some(underway)=&decision.underway {
        let what=match &underway.aim {Aim::Goal(goal)=>play.world().content.goals[goal.index()].name.replace('-'," "),Aim::Follow=>"following the party".into(),Aim::Expedition {turned:true,..}=>"on the way home".into(),Aim::Expedition {to,work,..}=>format!("out to {} {}",word(work),place(*to))};
        said+=&format!("\nInterrupted: {what}, until {}{}",clock(underway.until),Some(came_to(&underway.tally)).filter(|so_far|!so_far.is_empty()).map_or_else(String::new,|so_far|format!(" · so far {so_far}")));
    }
    for key in &decision.focus {if let Some((index,offer))=decision.offers.iter().enumerate().find(|(_,offer)|offer.key==*key) {said+="\n";said+=&offered(index,offer);}}
    let mut rest:BTreeMap<Domain,usize>=BTreeMap::new();
    for offer in decision.offers.iter().filter(|offer|!decision.focus.contains(&offer.key)) {*rest.entry(offer.domain).or_default()+=1;}
    if !rest.is_empty() {said+=&format!("\nAlso, with offers DOMAIN: {}",rest.iter().map(|(domain,count)|format!("{} {count}",word(domain))).collect::<Vec<_>>().join(", "));}
    said
}

#[derive(Clone,Copy)]
enum Risk {Cautious,Steady,Bold}
impl Risk {const fn offer(self)->&'static str {match self {Self::Cautious=>"risk:cautious",Self::Steady=>"risk:steady",Self::Bold=>"risk:bold"}}}
/// How a built-in player plays. It sees only what the contract shows any player.
/// `field` is the work of their expeditions, taken in turn with their goals.
struct Persona {name:&'static str,goals:&'static [GoalName],field:Option<Work>,company:bool,risk:Risk,rest_below:u32,chance:bool,
    /// Whether they found and run a guild.
    leads:bool}
const PERSONAS:&[Persona]=&[
    Persona {name:"frontliner",goals:&[GoalName::LevelUp,GoalName::ClearBoss,GoalName::UpgradeWeapon],field:Some(Work::Hunt),company:true,risk:Risk::Steady,rest_below:500,chance:false,leads:false},
    Persona {name:"organizer",goals:&[GoalName::KeepCompany,GoalName::LevelUp,GoalName::SellKnowledge],field:Some(Work::Hunt),company:true,risk:Risk::Steady,rest_below:500,chance:false,leads:true},
    Persona {name:"merchant",goals:&[GoalName::TradeForProfit,GoalName::EarnCol],field:None,company:false,risk:Risk::Cautious,rest_below:600,chance:false,leads:false},
    Persona {name:"crafter",goals:&[GoalName::PracticeCraft,GoalName::EarnCol],field:None,company:false,risk:Risk::Cautious,rest_below:600,chance:false,leads:false},
    Persona {name:"explorer",goals:&[GoalName::Discover,GoalName::LevelUp],field:Some(Work::Search),company:false,risk:Risk::Steady,rest_below:500,chance:false,leads:false},
    Persona {name:"cautious",goals:&[GoalName::StaySafe,GoalName::EarnCol],field:None,company:false,risk:Risk::Cautious,rest_below:800,chance:false,leads:false},
    Persona {name:"reckless",goals:&[GoalName::ClearBoss,GoalName::LevelUp],field:Some(Work::Hunt),company:true,risk:Risk::Bold,rest_below:150,chance:false,leads:false},
    Persona {name:"adaptive",goals:&[GoalName::LevelUp,GoalName::UpgradeWeapon,GoalName::EarnCol,GoalName::Discover],field:Some(Work::Hunt),company:true,risk:Risk::Steady,rest_below:600,chance:false,leads:false},
    Persona {name:"random",goals:&[],field:None,company:false,risk:Risk::Steady,rest_below:0,chance:true,leads:false},
];
#[derive(Default)]
struct Habits {goal:usize,tended:u32,seen:SimTime,idle:usize,
    /// How often in a row every goal came to nothing at once, and the hours still to let pass before trying them again.
    fruitless:u32,rests:u32,waited:bool,
    /// Whether the last thing begun was an expedition.
    out:bool,asked:u32,
    /// What they did for the guild today, so nothing is asked twice a day.
    led:(u32,std::collections::BTreeSet<String>)}
impl Persona {
    fn choose(&self,view:&Observation,decision:&Decision,content:&a2_content::Content,habits:&mut Habits,seed:u64)->Intent {
        let open:Vec<_>=decision.offers.iter().filter(|offer|offer.blocked.is_none()).collect();
        let find=|key:&str|open.iter().find(|offer|offer.key==key).map(|offer|offer.intent.clone());
        if self.chance {
            let mut domains:Vec<Domain>=open.iter().map(|offer|offer.domain).collect();domains.sort_unstable();domains.dedup();
            let draw=|salt:u8,among:usize|{let mut hash=blake3::Hasher::new();hash.update(&seed.to_le_bytes());hash.update(&view.me.id.0.to_le_bytes());hash.update(&decision.revision.to_le_bytes());hash.update(&[salt]);
                usize::try_from(u64::from_le_bytes(hash.finalize().as_bytes()[..8].try_into().expect("eight bytes"))%u64::try_from(among).expect("count fits")).expect("index fits")};
            let domain=domains[draw(0,domains.len())];let held:Vec<_>=open.iter().filter(|offer|offer.domain==domain).collect();
            return held[draw(1,held.len())].intent.clone();
        }
        habits.idle=if decision.at==habits.seen {habits.idle+1} else {0};
        // Time that a goal took and not a wait: there is something to do again.
        if habits.idle==0&&!habits.waited {habits.fruitless=0;}
        habits.seen=decision.at;habits.waited=false;
        if view.battle.is_some() {return open.first().expect("a fight offers a move").intent.clone();}
        if let Some(set)=find(self.risk.offer()) {return set;}
        if let Stop::Proposal {message}=&decision.why {
            let welcome=self.company&&view.inbox.iter().any(|held|held.id==*message&&matches!(&held.content,MessageContent::Proposal(Proposal::PartyInvite|Proposal::RaidSignup {..}|Proposal::Meet {..}|Proposal::Membership)));
            if let Some(answer)=find(&format!("{}:{}",if welcome {"accept"} else {"refuse"},message.0)) {return answer;}
        }
        let weak=u64::from(view.me.hp)*1000<u64::from(view.me.hp_max)*u64::from(self.rest_below);
        let worn=content.locations[view.here.location.index()].safe&&view.me.fatigue>=content.household.bedtime_fatigue.max(1);
        let hurt=weak||worn||matches!(decision.why,Stop::Wounded|Stop::Shaken|Stop::Tired|Stop::CompanionHurt {..}|Stop::CompanionLost {..});
        if let Some(Aim::Expedition {turned,..})=decision.underway.as_ref().map(|underway|&underway.aim) {
            if hurt&&habits.tended<3 {
                habits.tended+=1;
                if let Some(care)=decision.focus.iter().find(|key|["aid:","treat:","tend:","use:"].iter().any(|care|key.starts_with(care))).and_then(|key|find(key)) {return care;}
                if let Some(camp)=find("rest") {return camp;}
            }
            habits.tended=0;
            let searched=matches!(decision.why,Stop::Searched {..});
            if !turned&&searched&&self.field==Some(Work::Search)&&!hurt {if let Some(next)=decision.focus.iter().find(|key|key.starts_with("search-at:")).and_then(|key|find(key)) {return next;}}
            if hurt||searched||matches!(decision.why,Stop::Refused {..}|Stop::NoWay|Stop::SpendLimit) {if let Some(back)=find("turn-back") {return back;}}
            if !matches!(decision.why,Stop::Refused {..}|Stop::NoWay|Stop::SpendLimit|Stop::Stuck) {if let Some(on)=find("resume") {return on;}}
        }
        if hurt&&habits.tended<4 {
            habits.tended+=1;
            let order:&[&str]=if habits.tended%2==1 {&["treat:own","treat:town","rest:inn","rest"]} else {&["rest:inn","rest"]};
            if let Some(tend)=order.iter().find_map(|key|find(key)) {return tend;}
        }
        habits.tended=0;
        // Nothing they want can be had: let an hour pass, and twice as many each time it is still so, up to eight.
        if habits.idle>self.goals.len()+1 {habits.rests=1<<habits.fruitless.min(3);habits.fruitless+=1;}
        if habits.rests>0&&let Some(wait)=find("wait") {habits.rests-=1;habits.waited=true;return wait;}
        let led=view.me.party.as_ref().is_some_and(|party|party.leader!=view.me.id);
        if led&&self.company&&!matches!(decision.why,Stop::PartyOver) {if let Some(follow)=find("follow") {return follow;}}
        if led&&!self.company {if let Some(leave)=find("leave-party") {return leave;}}
        if self.leads {
            let today=decision.at.day();if habits.led.0!=today {habits.led=(today,Default::default());}
            let deeds=["vote:against","register-guild:council","raise-guild","appoint:marshal:","appoint:recruiter:","recruit:","found-band:","aim:boss","seek-backing:","stand-for-leader","give-purse"];
            if habits.led.1.len()<3&&let Some(deed)=deeds.iter().find_map(|deed|open.iter().find(|offer|offer.key.starts_with(deed)&&!habits.led.1.contains(&offer.key))) {habits.led.1.insert(deed.key.clone());return deed.intent.clone();}
        }
        let pick=|prefix:&str|decision.focus.iter().find(|key|key.starts_with(prefix)).and_then(|key|find(key));
        if self.company&&self.field.is_some()&&!habits.out&&view.me.party.is_none()&&habits.asked<2 {
            habits.asked+=1;
            if let Some(next)=if habits.asked==1 {pick("invite:")} else {find("wait")} {return next;}
        }
        habits.out=!habits.out&&self.field.is_some();habits.asked=0;
        if habits.out {
            let outing=if self.field==Some(Work::Search) {["search-at:","hunt-at:"]} else {["hunt-at:","search-at:"]};
            if let Some(go)=outing.into_iter().find_map(pick) {return go;}
        }
        if matches!(decision.why,Stop::Abandoned|Stop::Refused {..}|Stop::Achieved|Stop::SpendLimit|Stop::TimeUp) {habits.goal+=1;}
        let goal=content.runtime.goal(self.goals[habits.goal%self.goals.len()]).expect("the pack has the goals built-in players hold");
        Intent::Pursue {goal,hours:GOAL_HOURS,spend:view.me.col/2}
    }
}

#[derive(Serialize)]
struct Latency {p50:u64,p95:u64,max:u64}
/// How one built-in player's game went. Times are of this host and no part of the game.
#[derive(Serialize)]
struct Report {
    persona:&'static str,seed:u64,person:u32,ending:Option<Ending>,days_milli:u32,level:i32,col:u32,encounters_won:u32,decisions:u32,decisions_per_day_milli:u32,steps:u32,
    /// Expeditions that came home, and the most decisions in a row that took no time.
    outings:u32,still:u32,choices:BTreeMap<String,u32>,
    stops:BTreeMap<String,u32>,refusals:BTreeMap<String,u32>,advance_us:Latency,save_bytes:usize,save_us:u64,restore_us:u64,state_bytes:u64,digest:String,transcript:String,replayed:Option<bool>,
}
impl Report {
    fn line(&self)->String {
        format!("{:<11} seed {} person {:<4} {:<9} {:>3}.{} days · level {} · {} col · {} fights won · {} outings · {} decisions ({}.{} a day, {} at once) · {} refusals · wait p50 {} ms, p95 {} ms, max {} ms · save {} KiB{}",
            self.persona,self.seed,self.person,self.ending.map_or_else(||"alive".into(),|ending|word(&ending)),self.days_milli/1000,self.days_milli%1000/100,self.level,self.col,self.encounters_won,self.outings,self.decisions,
            self.decisions_per_day_milli/1000,self.decisions_per_day_milli%1000/100,self.still,self.refusals.values().sum::<u32>(),self.advance_us.p50/1000,self.advance_us.p95/1000,self.advance_us.max/1000,self.save_bytes/1024,
            match self.replayed {None=>"",Some(true)=>" · replays",Some(false)=>" · DOES NOT REPLAY"})
    }
}
fn totals(reports:&[Report])->String {
    let mut stops:BTreeMap<&str,u32>=BTreeMap::new();let mut refusals:BTreeMap<&str,u32>=BTreeMap::new();
    for report in reports {for (name,count) in &report.stops {*stops.entry(name).or_default()+=count;}for (name,count) in &report.refusals {*refusals.entry(name).or_default()+=count;}}
    let said=|counts:BTreeMap<&str,u32>|{let mut counts:Vec<_>=counts.into_iter().collect();counts.sort_by_key(|(name,count)|(std::cmp::Reverse(*count),*name));counts.into_iter().map(|(name,count)|format!("{name} {count}")).collect::<Vec<_>>().join(", ")};
    format!("{} of {} alive at the end\nStops: {}\nRefusals: {}",reports.iter().filter(|report|report.ending!=Some(Ending::Died)).count(),reports.len(),said(stops),said(refusals))
}
#[expect(clippy::disallowed_types,reason="waits are timed for the report and never enter the game")]
fn micros<T>(work:impl FnOnce()->T)->(T,u64) {let start=Instant::now();let done=work();(done,u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX))}
fn percentile(sorted:&[u64],share:usize)->u64 {if sorted.is_empty() {0} else {sorted[(sorted.len()-1)*share/100]}}

fn watch(start:Play,persona:&'static Persona,seed:u64,until:SimTime,check:bool,output:Option<&Path>)->Result<Report> {
    let mut play=start.clone();let person=play.actor();let mut habits=Habits::default();let mut waits=Vec::new();
    let (mut stops,mut refusals)=(BTreeMap::<String,u32>::new(),BTreeMap::<String,u32>::new());let (mut steps,mut won)=(0_u32,0_u32);
    let mut choices=BTreeMap::<String,u32>::new();let (mut outings,mut still,mut most_still)=(0_u32,0_u32,0_u32);
    let mut transcript=blake3::Hasher::new();
    let mut files=output.map(|root|->Result<_> {let name=format!("{}-s{seed}-p{}",persona.name,person.0);Ok((io::BufWriter::new(std::fs::File::create(root.join(format!("{name}.jsonl")))?),io::BufWriter::new(std::fs::File::create(root.join(format!("{name}.txt")))?)))}).transpose()?;
    while play.now()<until {
        let Ok(decision)=play.decision() else {break;};
        let intent=persona.choose(&play.observe(),&decision,&play.world().content,&mut habits,seed);
        let key=decision.offers.iter().find(|offer|offer.intent==intent).map_or_else(||word(&intent),|offer|offer.key.clone());
        let opened=files.is_some().then(||scene(&play,&decision));
        if let Err(refusal)=play.choose(decision.revision,intent.clone()) {return Err(format!("{} was refused a choice it was offered: {refusal:?}",persona.name).into());}
        let (progress,waited)=micros(||settle(&mut play,SLICE));let progress=progress?;waits.push(waited);
        *stops.entry(word(&progress.stop)).or_default()+=1;*choices.entry(key.split(|mark:char|mark==':'&&!key.starts_with("pursue:")).next().unwrap_or_default().to_owned()).or_default()+=1;
        outings+=u32::from(progress.stop==Stop::Home);still=if progress.from==progress.to {still+1} else {0};most_still=most_still.max(still);
        if still>MAX_STILL&&!persona.chance {return Err(format!("{} on seed {seed} is caught at {}: {key} again and again",persona.name,clock(progress.to)).into());}
        steps+=u32::try_from(progress.steps.len())?;
        for step in &progress.steps {
            for failure in step.act_failures.iter().map(|(_,failure)|failure).chain(&step.failure) {*refusals.entry(word(failure)).or_default()+=1;}
            won+=step.outcome.as_ref().map_or(0,|outcome|u32::from(outcome.encounters_won));
        }
        let turn=serde_json::to_string(&(&key,&intent,&progress))?;transcript.update(turn.as_bytes());
        if let Some((data,text))=&mut files {writeln!(data,"{turn}")?;writeln!(text,"{}\n> {key}\n{}",opened.expect("a kept transcript has its scene"),told(&progress,play.world()))?;}
    }
    if let Some((data,text))=&mut files {data.flush()?;text.flush()?;}
    let (saved,save_us)=micros(||play.save());let (restored,restore_us)=micros(||Play::restore(&play.world().content,&play.world().battle,&saved));
    let mut same=restored?.digest()==play.digest();
    if check {
        let mut again=start;
        for (index,choice) in play.choices().to_vec().into_iter().enumerate() {
            again.choose(choice.revision,choice.intent).map_err(|refusal|format!("replay was refused: {refusal:?}"))?;
            if index%16==0 {again.advance(1)?;again=Play::restore(&again.world().content,&again.world().battle,&again.save())?;}
            settle(&mut again,5_000)?;
        }
        same&=again.digest()==play.digest();
    }
    waits.sort_unstable();let view=play.observe();let decisions=u32::try_from(waits.len())?;let minutes=play.now().0.max(1);
    Ok(Report {persona:persona.name,seed,person:person.0,ending:play.ending(),days_milli:u32::try_from(u64::from(minutes)*1000/u64::from(MINUTES_PER_DAY))?,level:i32::from(view.me.level),col:view.me.col,encounters_won:won,decisions,
        decisions_per_day_milli:u32::try_from(u64::from(decisions)*1000*u64::from(MINUTES_PER_DAY)/u64::from(minutes))?,steps,outings,still:most_still,choices,stops,refusals,
        advance_us:Latency {p50:percentile(&waits,50),p95:percentile(&waits,95),max:percentile(&waits,100)},save_bytes:saved.len(),save_us,restore_us,state_bytes:crate::state_bytes(play.world()),
        digest:a2_sim::world::hex(&play.digest()),transcript:transcript.finalize().to_hex().to_string(),replayed:if check||!same {Some(same)} else {None}})
}

#[cfg(all(test,feature="authoring"))]
mod tests {
    use super::*;

    #[test]
    fn built_in_players_live_by_the_contract_and_replay() {
        let world=World::new_shared(Arc::new(crate::test_support::content().clone()),Arc::clone(&crate::tests::battle_rules().pack),2);
        for (index,persona) in PERSONAS.iter().enumerate() {
            let person=PlayerId(u32::try_from(index).unwrap());
            let report=watch(Play::new(world.clone(),person).unwrap(),persona,2,SimTime(3*MINUTES_PER_DAY),true,None).unwrap();
            assert_eq!(report.replayed,Some(true),"{}",persona.name);assert!(report.decisions>0&&report.decisions<300,"{}: {} decisions",persona.name,report.decisions);
            assert!(report.ending.is_some()||report.days_milli>=3000,"{} stopped short",persona.name);
        }
    }
    #[test]
    fn a_save_replaces_the_game_before_it_whole_and_a_failed_one_leaves_it() {
        let world=World::new_shared(Arc::new(crate::test_support::content().clone()),Arc::clone(&crate::tests::battle_rules().pack),2);
        let play=Play::new(world,PlayerId(0)).unwrap();
        let folder=std::env::temp_dir().join(format!("a2-game-save-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
        let path=folder.join("game");std::fs::write(&path,b"older").unwrap();std::fs::write(folder.join("game.part"),b"left by a stopped save").unwrap();
        save(&play,&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(),play.save());assert!(!folder.join("game.part").exists());
        let taken=folder.join("taken");std::fs::create_dir_all(taken.join("inside")).unwrap();
        assert!(save(&play,&taken).unwrap_err().to_string().contains("could not be saved"));
        assert!(taken.join("inside").exists()&&!folder.join("taken.part").exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }
    #[test]
    fn help_names_every_built_in_player() {for persona in PERSONAS {assert!(crate::HELP.contains(persona.name),"{}",persona.name);}}
    #[test]
    fn requests_are_read_strictly() {
        assert!(matches!(serde_json::from_str(r#"{"take":{"revision":3,"key":"hunt"}}"#).unwrap(),Request::Take {revision:3,..}));
        assert!(matches!(serde_json::from_str(r#"{"choose":{"revision":3,"intent":{"follow":{"hours":2,"spend":0}}}}"#).unwrap(),Request::Choose(Choice {intent:Intent::Follow {hours:2,spend:0},..})));
        assert!(serde_json::from_str::<Request>(r#"{"take":{"key":"hunt"}}"#).is_err());
    }
}
