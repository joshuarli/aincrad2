//! What a person can do with and about other people: friends, love and quarrels, rumours, and the guild they belong to.
//!
//! Like every offer these read only the person's own view and the public pack. What the other side thinks is never said.
use a2_base::{GroupLoot,Permille,SimTime,ids::*,time::MINUTES_PER_DAY};
use a2_content::{Content,LocationKind,runtime::CurveName};
use a2_protocol::{Act,Action,FactRef,Gift,GroupLeaveReason,GroupStatus,GuildAim,GuildCombatOrder,GuildPower,GuildRank,GuildRule,Observation,PerceivedPlayer,Proposal,Window};
use crate::offers::{Danger,Domain,Sight,act,action};
use crate::play::Intent;

pub(crate) type Put<'a>=dyn FnMut(String,Domain,String,Intent,Option<u32>,Option<u32>,Option<Danger>,Option<String>)+'a;

const POWERS:[(GuildPower,&str);6]=[(GuildPower::Treasurer,"treasurer"),(GuildPower::Quartermaster,"quartermaster"),(GuildPower::Recruiter,"recruiter"),(GuildPower::Marshal,"marshal"),(GuildPower::Loremaster,"loremaster"),(GuildPower::Steward,"steward")];
const RULES:[(GuildRule,&str,&str);3]=[(GuildRule::Founder,"founder","its founder decides"),(GuildRule::Council,"council","its officers vote"),(GuildRule::Assembly,"assembly","its members vote")];

fn propose(to:PlayerId,proposal:Proposal)->Intent {act(Act::Propose {to,proposal,via:None})}

pub(crate) fn people(sight:&Sight,put:&mut Put) {
    let &Sight {view,content,now,name,fact,..}=sight;
    let here=view.here.location;let safe=content.locations[here.index()].safe;
    let romance=&view.me.romance;let rules=&content.relationships;
    let window=|minutes:u16|Window {start:now,end:now.plus_minutes(u32::from(minutes)+u32::from(content.tuning.max_episode_minutes))};
    let friendly=content.runtime.curve(CurveName::FriendshipEligibility).map(|id|&content.curves[id.index()].curve);
    let spouse=romance.marriage.as_ref().and_then(|marriage|marriage.other(view.me.id));
    for seen in &view.here.players {
        let id=seen.player;let key=|word:&str|format!("{word}:{}",id.0);let who=name(id);
        let Some(known)=view.relationships.iter().find(|known|known.player==id) else {continue;};
        if !known.friend&&friendly.is_some_and(|curve|curve.eval(i32::from(known.familiarity.get()))>0) {put(key("befriend"),Domain::Social,format!("ask {who} to be your friend"),propose(id,Proposal::Friend),None,Some(1),None,None);}
        if let Some(best)=view.me.larder.pantry.iter().filter(|held|held.qty>0&&content.remedy_kind(held.kind).is_none()&&matches!(content.items[held.kind.index()].kind,a2_content::ItemKind::Food|a2_content::ItemKind::Drink)).max_by_key(|held|(held.grade,held.kind)) {
            put(key("gift"),Domain::Social,format!("give {who} {} to eat or drink",content.items[best.kind.index()].name),act(Act::GiveGift {gift:Gift::Food {kind:best.kind,grade:best.grade},to:id}),None,Some(1),None,None);
        }
        if !safe {continue;}
        if known.trust>=content.nerve.trust_from&&view.me.stress>0 {put(key("confide"),Domain::Social,format!("tell {who} what weighs on you"),action(Action::Confide {to:id}),None,None,None,None);}
        put(key("spar"),Domain::Social,format!("ask {who} for a sparring bout"),propose(id,Proposal::Spar {at:here,window:window(0)}),None,Some(1),None,None);
        let apart=view.me.party.is_some().then(||"not while you are in a party".to_owned());
        let grown=view.me.sheet.age>=18&&seen.age>=18&&romance.preference.accepts(seen.gender);
        let courtship=romance.courtships.iter().find(|courtship|courtship.partner==id);
        if grown&&(known.friend||courtship.is_some()||spouse==Some(id)) {put(key("date"),Domain::Social,format!("ask {who} out"),propose(id,Proposal::Date {at:here,window:window(rules.date_minutes)}),Some(rules.date_cost),Some(1),None,apart.clone());}
        if grown&&spouse.is_none()&&seen.spouse.is_none()&&courtship.is_some_and(|courtship|courtship.dates>=u16::from(rules.dates_before_marriage)) {
            put(key("marry"),Domain::Social,format!("ask {who} to marry you"),propose(id,Proposal::Marriage {exclusive:true,at:here,window:window(rules.wedding_minutes)}),Some(rules.wedding_cost),Some(1),None,apart.clone());
        }
        for held in &romance.evidence {
            let lover=name(held.lover);
            if held.accused==id&&held.claim&&!held.confronted&&held.confidence.get()>=rules.accusation_confidence {put(format!("confront:{}:{}",id.0,held.lover.0),Domain::Social,format!("face {who} with what you know of them and {lover}"),act(Act::AccuseAffair {accused:id,lover:held.lover}),None,Some(1),None,None);}
            if let Some(incident)=held.incident&&spouse==Some(id)&&[id,view.me.id].contains(&held.accused)&&held.confronted&&held.answered&&!held.forgiven {
                put(format!("reconcile:{}",incident.0),Domain::Social,format!("ask {who} to talk it through"),propose(id,Proposal::Reconcile {incident,at:here,window:window(rules.reconcile_minutes)}),None,Some(1),None,apart.clone());
            }
        }
    }
    for held in &romance.evidence {
        if held.accused==view.me.id&&held.confronted&&!held.answered&&let a2_protocol::AffairSource::Disclosure {speaker,..}=held.source {
            for (word,confess,said) in [("confess",true,"own up to"),("deny",false,"deny to")] {put(format!("{word}:{}:{}",speaker.0,held.lover.0),Domain::Social,format!("{said} {} what they say of you and {}",name(speaker),name(held.lover)),act(Act::AnswerAccusation {to:speaker,lover:held.lover,confess}),None,Some(1),None,None);}
        }
        if let Some(incident)=held.incident&&held.accused!=view.me.id&&held.confronted&&held.answered&&!held.forgiven {put(format!("forgive:{}",incident.0),Domain::Social,format!("forgive {}",name(held.accused)),act(Act::ForgiveIncident {incident}),None,Some(1),None,None);}
    }
    if let Some(spouse)=spouse {put("separate".into(),Domain::Social,format!("end your marriage to {}",name(spouse)),act(Act::Separate),None,Some(1),None,None);}
    for counter in &view.here.life.counters {for rumour in &counter.rumours {
        let FactRef {kind,a,b}=rumour.fact;
        put(format!("rumour:{}:{}:{a}:{b}",counter.keeper.0,kind.0),Domain::Social,format!("buy a rumour from {}: {}",name(counter.keeper),fact(&rumour.fact)),act(Act::BuyRumour {keeper:counter.keeper,fact:rumour.fact.clone()}),Some(rumour.price),Some(1),None,None);
    }}
}

/// Whether the person holds a power of their guild: the office if someone has it, and the leadership otherwise.
fn holds(view:&Observation,group:&GroupStatus,power:GuildPower)->bool {
    match group.guild.officers.iter().find(|office|office.power==power) {
        Some(office) if group.guild.level>0=>office.person==view.me.id,
        _=>group.leader==Some(view.me.id),
    }
}

pub(crate) fn guild(sight:&Sight,put:&mut Put) {
    let &Sight {view,content,now,name,..}=sight;let me=view.me.id;let here=view.here.location;
    let known=|id:PlayerId|view.relationships.iter().any(|known|known.player==id);
    let Some(group)=&view.me.group else {
        for seen in view.here.players.iter().filter(|seen|seen.group.is_none()&&known(seen.player)) {
            put(format!("found-band:{}",seen.player.0),Domain::Guild,format!("ask {} to start a band with you",name(seen.player)),act(Act::FoundBand {to:seen.player}),None,Some(1),None,None);
        }
        return;
    };
    let state=&group.guild;let leader=group.leader==Some(me);let chartered=state.level>0;
    let mut offer=|key:String,label:String,deed:Act,why:Option<String>|put(key,Domain::Guild,label,act(deed),None,Some(1),None,why);
    offer("leave-guild".into(),format!("leave {}",group.name),Act::LeaveGroup {reason:GroupLeaveReason::Company},None);
    if view.me.col>=10 {let amount=view.me.col/4;if amount>0 {offer("give-purse".into(),format!("put {amount} col into the purse of {}",group.name),Act::GivePurse {amount},None);}}
    if holds(view,group,GuildPower::Recruiter) {
        let shut=if chartered&&!state.open_admission {Some("the guild takes nobody in at present".to_owned())} else if group.members.len()>=usize::from(state.capacity) {Some("the guild is full".to_owned())} else {None};
        for seen in view.here.players.iter().filter(|seen|known(seen.player)&&seen.group!=Some(group.group)&&(chartered||seen.group.is_none())) {recruit(&mut offer,seen,&name(seen.player),&group.name,shut.clone());}
        for member in group.members.iter().filter(|member|**member!=me&&group.leader!=Some(**member)) {offer(format!("let-go:{}",member.0),format!("put {} out of {}",name(*member),group.name),Act::LetGo {member:*member},None);}
    }
    if holds(view,group,GuildPower::Treasurer)&&group.purse>=4 {
        let amount=group.purse/4;
        for seen in view.here.players.iter().filter(|seen|seen.group==Some(group.group)) {offer(format!("pay:{}",seen.player.0),format!("pay {} {amount} col from the purse",name(seen.player)),Act::PayFromPurse {to:seen.player,amount},None);}
    }
    if chartered&&holds(view,group,GuildPower::Marshal) {
        for friend in view.relationships.iter().filter(|known|known.friend&&group.members.contains(&known.player)&&!view.here.players.iter().any(|seen|seen.player==known.player)) {
            offer(format!("summon:{}",friend.player.0),format!("order {} to come to {} within a day",name(friend.player),content.locations[here.index()].name),Act::GuildOrder {to:friend.player,at:here,window:Window {start:now,end:now.plus_minutes(MINUTES_PER_DAY)}},None);
        }
    }
    if state.level>=3&&(holds(view,group,GuildPower::Marshal)||state.rank==GuildRank::Captain) {
        for (word,order,said) in [("focus",GuildCombatOrder::FocusTarget,"strike one enemy together"),("rear",GuildCombatOrder::HoldRear,"hold the rear"),("retreat",GuildCombatOrder::RetreatAt(Permille::new(400)),"fall back below 40% health")] {
            if !state.combat_commands.iter().any(|held|held.issuer==me&&held.order==order) {offer(format!("guild-fights:{word}"),format!("have the guild {said}"),Act::SetGuildCombatOrder {order},None);}
        }
    }
    politics(view,group,now,name,&mut offer);
    if leader {lead(view,content,group,name,&mut offer);}
}
fn recruit(offer:&mut dyn FnMut(String,String,Act,Option<String>),seen:&PerceivedPlayer,who:&str,guild:&str,shut:Option<String>) {
    offer(format!("recruit:{}",seen.player.0),format!("ask {who} (level {}) to join {guild}",seen.level),Act::Propose {to:seen.player,proposal:Proposal::Membership,via:None},shut);
}
/// Meetings that decide who leads, and the votes in them.
fn politics(view:&Observation,group:&GroupStatus,now:SimTime,name:&dyn Fn(PlayerId)->String,offer:&mut dyn FnMut(String,String,Act,Option<String>)) {
    let state=&group.guild;let me=view.me.id;let leader=group.leader==Some(me);
    let votes=match state.rule {GuildRule::Council=>state.officers.iter().any(|office|office.person==me),GuildRule::Assembly=>state.rank!=GuildRank::Recruit,_=>return};
    if state.level==0 {return;}
    if let Some(meeting)=&state.meeting {
        if votes&&now<meeting.until&&!meeting.votes.iter().any(|(voter,_)|*voter==me) {
            let what=meeting.proposed_rule.map_or_else(||format!("{} leading the guild",name(meeting.challenger)),|_|"the new rule of the guild".into());
            for (word,support) in [("for",true),("against",false)] {offer(format!("vote:{word}"),format!("vote {word} {what}"),Act::GuildVote {support},None);}
        }
        return;
    }
    if leader {
        for member in group.members.iter().filter(|member|**member!=me) {offer(format!("stand-down-for:{}",member.0),format!("call a vote to have {} lead",name(*member)),Act::CallMeeting {challenger:*member},None);}
    }else if votes {
        offer("stand-for-leader".into(),"call a vote to lead the guild yourself, if most who vote already stand behind you".into(),Act::CallMeeting {challenger:me},None);
        for seen in view.here.players.iter().filter(|seen|seen.group==Some(group.group)&&group.leader!=Some(seen.player)) {offer(format!("seek-backing:{}",seen.player.0),format!("ask {} to stand behind you as leader",name(seen.player)),Act::Propose {to:seen.player,proposal:Proposal::GuildBacking {challenger:me,bribe:0},via:None},None);}
    }
}
/// What only the leader decides.
fn lead(view:&Observation,content:&Content,group:&GroupStatus,name:&dyn Fn(PlayerId)->String,offer:&mut dyn FnMut(String,String,Act,Option<String>)) {
    let state=&group.guild;let me=view.me.id;let town=content.locations[view.here.location.index()].kind==LocationKind::Town;
    for dues in [0,5,10] {if group.dues!=dues {offer(format!("dues:{dues}"),format!("set the dues of {} to {dues}%",group.name),Act::GroupPolicy {dues,loot:group.loot},None);}}
    for loot in GroupLoot::ALL.iter().copied() {if group.loot!=loot {offer(format!("loot:{}",loot.name()),format!("share what is found {}",loot.name().replace('-'," ")),Act::GroupPolicy {dues:group.dues,loot},None);}}
    let purse=|fee:u32|(group.purse<fee).then(||format!("the purse holds {} of {fee} col",group.purse));
    if state.level==0 {
        let why=if !town {Some("only in a town".to_owned())} else if group.members.len()<usize::from(state.registration_members) {Some(format!("it takes {} members and you have {}",state.registration_members,group.members.len()))}
            else if state.registration_shortfall>0 {Some(format!("{} is not well enough known yet, by {}",group.name,state.registration_shortfall))} else {purse(state.registration_fee)};
        for (rule,word,said) in RULES {offer(format!("register-guild:{word}"),format!("register {} as a guild where {said}, {} col from the purse",group.name,state.registration_fee),Act::RegisterGuild {rule},why.clone());}
        return;
    }
    if let Some(fee)=state.next_level_fee {
        let why=if !town {Some("only in a town".to_owned())} else if let Some(mark)=state.next_level_mark.filter(|mark|state.prestige<*mark) {Some(format!("the guild's name stands at {} of {mark}",state.prestige))} else {purse(fee)};
        offer("raise-guild".into(),format!("raise the guild to level {}, {fee} col from the purse",state.level+1),Act::RaiseGuildLevel,why);
    }
    let room=content.guilds.levels.get(usize::from(state.level)).map_or(0,|level|usize::from(level.officers));
    for (power,word) in POWERS {
        let held=state.officers.iter().find(|office|office.power==power);
        if held.is_none()&&state.officers.len()>=room {continue;}
        for member in group.members.iter().filter(|member|**member!=me&&!state.officers.iter().any(|office|office.person==**member)) {
            offer(format!("appoint:{word}:{}",member.0),format!("make {} {word}{}",name(*member),held.map_or_else(String::new,|office|format!(" in place of {}",name(office.person)))),Act::Appoint {member:*member,power},None);
        }
    }
    if state.rule==GuildRule::Founder {for member in group.members.iter().filter(|member|**member!=me) {offer(format!("heir:{}",member.0),format!("name {} to lead after you",name(*member)),Act::NameGuildHeir {heir:*member},None);}}
    let (word,open)=if state.open_admission {("close",false)} else {("open",true)};
    offer(format!("admission:{word}"),format!("{word} the guild to new members"),Act::GuildPolicy {probation_days:state.probation_days,open_admission:open,shelter:state.shelter},None);
    let boss=a2_agent::believed_standing_boss(view,content).map(|(boss,_)|(GuildAim::Boss(boss),"boss",format!("bring down {}",content.bosses[boss.index()].name)));
    let full=u8::try_from(group.members.len()).unwrap_or(u8::MAX).max(1);
    for (aim,word,said) in boss.into_iter().chain([(GuildAim::Recruits(full.min(state.capacity).min(48)),"recruits","find more members".into()),(GuildAim::Purse(group.purse.max(1000).saturating_mul(2)),"purse","fill the purse".into())]) {
        if state.aim.as_ref()!=Some(&aim) {offer(format!("aim:{word}"),format!("set the guild to {said}"),Act::SetAim {aim:Some(aim)},None);}
    }
    if state.aim.is_some() {offer("aim:none".into(),"give up the guild's aim".into(),Act::SetAim {aim:None},None);}
}
