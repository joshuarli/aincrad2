//! A kept fight as a sheet: how everyone came out of it, who went in and as what, then
//! the fight as the narrator tells it from the record resolved again.
use a2_analysis::{fights,history};
use a2_analysis::told::Rule;
use a2_battle::{AbilityId,ActorId,Degree,Event,EventKind,GaugeId,LifeState,Log,Outcome,PartId,SideId,SpeciesId,StatusId,WoundId};
use a2_battle_text::{DeferredLinks,Links,Mention,Reading,Source};
use a2_sim::bridge::{FightRecord,FightResult};
use super::codex::Term;
use super::sheets::{Ctx,Entry,Ref};
use super::{escape,proper_name};

mod summary;
mod roster;
mod told;

struct Section {
    title:&'static str,
    render:for<'a> fn(&Ctx<'a>,&'a FightRecord,&Outcome,&Reading<'_>,bool,&str)->String,
}

const SECTIONS:&[Section]=&[
    Section {title:"Summary",render:|ctx,fight,outcome,reading,_,_|ctx.fight_summary(fight,outcome,reading)},
    Section {title:"Fighters",render:|ctx,fight,outcome,reading,_,_|ctx.fight_roster(fight,outcome,reading)},
    Section {title:"The fight",render:|ctx,fight,_,reading,deferred,title|ctx.fight_told(fight,reading,deferred,title)},
];


/// How one combatant came out of a fight, in the engine's own units.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct Tally {
    pub(super) actor:ActorId,pub(super) side:SideId,pub(super) species:SpeciesId,
    /// The tick at which the fight's script brought them in, for those not there at the start.
    pub(super) arrived:Option<u32>,
    pub(super) start:i32,pub(super) end:i32,pub(super) max:i32,pub(super) state:LifeState,
    /// Vitality their blows took from others, took from them, and they recovered.
    pub(super) dealt:i64,pub(super) taken:i64,pub(super) healed:i64,pub(super) kills:u16,
    /// Theirs was the last blow of the fight that felled anyone.
    pub(super) last_blow:bool,
    /// Their vitality at the end is what the log's blows and announced changes leave it at.
    pub(super) settled:bool,
}

/// Everyone who was ever in a fight, in actor order, with what the fight did to them and
/// they to others. Damage is the vitality a blow actually removed: a blow that asked for
/// more than its target had left counts for what was left, as the engine counts it.
pub(super) fn tally(pack:&a2_battle::BattlePack,fight:&FightRecord,outcome:&Outcome)->Vec<Tally> {
    let mut rows:Vec<Tally>=outcome.carryover.iter().map(|carry|{
        let entered=fights::entrants(fight).find(|combatant|combatant.id==carry.actor).expect("everyone carried out of a fight entered it");
        Tally {actor:carry.actor,side:entered.side,species:entered.species,arrived:None,start:carry.vitality_start,end:carry.vitality,max:carry.vitality_max,state:carry.status,dealt:0,taken:0,healed:0,kills:carry.kills,last_blow:false,settled:true}
    }).collect();
    // Initial entrants exist even when they never act; missing statistics are an
    // integrity failure, unlike a planned summon whose trigger never fired.
    for combatant in &fight.setup.combatants {assert!(rows.iter().any(|row|row.actor==combatant.id),"the outcome must retain every initial combatant");}
    let at=|rows:&[Tally],actor:ActorId|rows.iter().position(|row|row.actor==actor).expect("the log names only combatants");
    // Vitality as the log lets it be followed, to know what each blow found left to take.
    let mut left:Vec<i32>=rows.iter().map(|row|row.start).collect();
    for event in &outcome.log.events {
        match event.kind {
            EventKind::Summoned {actor,..}=>{let row=at(&rows,actor);rows[row].arrived=Some(event.tick);},
            EventKind::DamageApplied {target,by,vitality,..}=>{
                let row=at(&rows,target);let lost=vitality.clamp(0,left[row]);
                left[row]-=lost;rows[row].taken+=i64::from(lost);
                if let Some(by)=by.filter(|by|*by!=target) {let dealer=at(&rows,by);rows[dealer].dealt+=i64::from(lost);}
            },
            EventKind::GaugeChanged {actor,gauge,from,to} if gauge==pack.core.vitality=>{let row=at(&rows,actor);rows[row].healed+=(i64::from(to)-i64::from(from)).max(0);left[row]=to;},
            _=>{},
        }
    }
    if let Some(by)=last_blow(&outcome.log.events) {let row=at(&rows,by);rows[row].last_blow=true;}
    for (row,left) in rows.iter_mut().zip(left) {row.settled=left==row.end;}
    rows
}

/// Whose blow felled the last to fall. Someone downed who then dies without being struck again bled out or faded: the death
/// credits whoever made the wound, but the blow that felled them was the one that downed them, and that is the one the log shows.
pub(super) fn last_blow(events:&[Event])->Option<ActorId> {
    let mut last=None;
    let mut unstruck:Vec<ActorId>=Vec::new();
    for event in events {
        match event.kind {
            EventKind::Downed {actor,by}=>{unstruck.push(actor);if by.is_some() {last=by;}},
            EventKind::DamageApplied {target,..}=>unstruck.retain(|actor|*actor!=target),
            EventKind::Died {actor,by:Some(by)} if !unstruck.contains(&actor)=>last=Some(by),
            _=>{},
        }
    }
    last
}

/// What put a wound or a status on someone.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Origin {
    /// A blow, or an effect, of another combatant.
    Actor(ActorId),
    /// A wound's own effect, such as bleeding.
    Wound(WoundId),
    /// A gauge crossing its line: poise breaking, nerve giving out.
    Gauge(GaugeId),
    /// Another status's own effect.
    Status(StatusId),
}

/// What one combatant did to others and what was done to them, read from the log.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub(super) struct Doings {
    /// Each technique struck with, in the order first used: how often, and how often it landed.
    pub(super) used:Vec<(AbilityId,u32,u32)>,
    /// Each wound taken, in the order first taken, with who or what left it and how often.
    pub(super) wounds:Vec<(PartId,WoundId,Option<Origin>,u32)>,
    /// Each status put on them by someone or something other than themselves.
    pub(super) statuses:Vec<(StatusId,Option<Origin>,u32)>,
}

/// What an event came of: the actor whose blow or effect it was, or the wound, gauge or
/// status whose own effect it was, found by following its causes back to the first that says.
fn origin(log:&Log,event:&Event)->Option<Origin> {
    let mut at=event;
    loop {
        let found=match at.kind {
            EventKind::AttackResolved {attacker,..}=>Some(Origin::Actor(attacker)),
            EventKind::DamageApplied {by:Some(by),..}=>Some(Origin::Actor(by)),
            EventKind::StatusApplied {by:Some(by),..}=>Some(Origin::Actor(by)),
            EventKind::StatusApplied {status,..} if at.id!=event.id=>Some(Origin::Status(status)),
            EventKind::WoundCreated {kind,..} if at.id!=event.id=>Some(Origin::Wound(kind)),
            EventKind::GaugeChanged {gauge,..} if at.id!=event.id=>Some(Origin::Gauge(gauge)),
            _=>None,
        };
        if found.is_some() {return found;}
        at=log.get(at.cause?)?;
    }
}

/// The techniques each combatant struck with, the wounds they took and the statuses put on
/// them, in actor order as `tally` has them. A status someone chose for themselves
/// (taking a guard) is not something done to them.
pub(super) fn doings(rows:&[Tally],outcome:&Outcome)->Vec<Doings> {
    let at=|actor:ActorId|rows.iter().position(|row|row.actor==actor).expect("the log names only combatants");
    let mut all=vec![Doings::default();rows.len()];
    let tally_up=|list:&mut Vec<(AbilityId,u32,u32)>,ability:AbilityId,landed:bool|match list.iter_mut().find(|(known,..)|*known==ability) {
        Some(entry)=>{entry.1+=1;entry.2+=u32::from(landed);},None=>list.push((ability,1,u32::from(landed))),
    };
    for event in &outcome.log.events {
        match event.kind {
            EventKind::AttackResolved {attacker,ability,degree,..}=>tally_up(&mut all[at(attacker)].used,ability,degree!=Degree::Miss),
            EventKind::WoundCreated {target,part,kind,..}=>{
                let by=origin(&outcome.log,event);let list=&mut all[at(target)].wounds;
                match list.iter_mut().find(|(known_part,known,known_by,_)|(*known_part,*known,*known_by)==(part,kind,by)) {Some(entry)=>entry.3+=1,None=>list.push((part,kind,by,1))}
            },
            EventKind::StatusApplied {actor,status,..}=>{
                let by=origin(&outcome.log,event);if by==Some(Origin::Actor(actor)) {continue;}
                let list=&mut all[at(actor)].statuses;
                match list.iter_mut().find(|(known,known_by,_)|(*known,*known_by)==(status,by)) {Some(entry)=>entry.2+=1,None=>list.push((status,by,1))}
            },
            _=>{},
        }
    }
    all
}

/// What made the run keep an encounter: a raid's, one somebody died in, or one that left its mark some other way.
pub(super) fn label(ctx:&Ctx,fight:&FightRecord)->&'static str {
    if fight.raid.is_some() {"Raid battle"}
    else if fight.boss.is_some() {"Boss battle"}
    else if ctx.death_events().iter().any(|event|fight.events.binary_search(event).is_ok()) {"Fatal battle"}
    else {"Hard battle"}
}
impl Ctx<'_> {
    /// Every death the chronicle holds, in order.
    pub(super) fn death_events(&self)->&[a2_base::ids::EventId] {
        self.death_events.get_or_init(||{
            let deaths=super::kinds_named(self.saved,"death");
            self.saved.world.chronicle.iter().filter(|event|deaths.contains(&event.kind)).map(|event|event.id).collect()
        })
    }
}
pub(super) fn result_name(result:FightResult)->(&'static str,&'static str) {
    match result {FightResult::Won=>("Victory","won"),FightResult::Stalemate=>("Unresolved","unresolved"),FightResult::Fled=>("Retreated","retreated"),FightResult::Defeated=>("Defeated","defeated")}
}
fn fighters(count:usize)->String {format!("{count} fighter{}",if count==1 {""} else {"s"})}
/// Turns what a fight's narration names into the report's links, through what the kept
/// fight knows of who and what it was about: a thing of the world opens its sheet, and a
/// term of the rules opens its explanation.
struct FightLinks<'c,'a> {ctx:&'c Ctx<'a>,fight:&'a FightRecord}
impl FightLinks<'_,'_> {
    fn target(&self,mention:Mention)->Option<Ref> {
        fights::entity(&self.ctx.saved.world,self.fight,mention).map(Ref::from)
    }
}
impl Links for FightLinks<'_,'_> {
    fn link(&self,mention:Mention,label:&str)->String {
        match self.target(mention) {Some(target)=>self.ctx.mention_as(target,label),None=>escape(label)}
    }
}
impl DeferredLinks for FightLinks<'_,'_> {
    fn deferred_reference(&self,mention:Mention)->Option<String> {
        let target=self.target(mention)?;
        match target {
            Ref::Term(Term::Rule(Rule::Status(_)|Rule::Ability(_)))=>Some(self.ctx.key(target)),
            Ref::Term(_)=>None,
            _=>Some(self.ctx.key(target)),
        }
    }
}

impl<'a> Ctx<'a> {
    /// The party against what it fought, by name: a bout between two people is the two of them.
    fn fight_title(&self,fight:&FightRecord)->String {
        let names:Vec<String>=fight.players.iter().map(|player|history::player_name(&self.saved.world,&self.saved.content,*player).to_owned()).collect();
        if fight.boss.is_none()&&fight.count==0 {return names.join(" vs ");}
        let party=match names.as_slice() {
            [] => String::new(),
            [one] => one.clone(),
            [first,second] => self.say_plain("fight-title-two",&[("{first}",first.clone()),("{second}",second.clone())]),
            [first,second,rest @ ..] => self.say_counted("fight-title-more",rest.len(),&[("{first}",first.clone()),("{second}",second.clone())]),
        };
        format!("{party} vs {}",self.fight_enemy(fight))
    }
    fn fight_enemy(&self,fight:&FightRecord)->String {
        match fight.boss {
            Some(boss)=>proper_name(&self.saved.content.bosses[boss.index()].name),
            // Two people and nothing met: a bout fought for practice.
            None if fight.count==0=>"A practice bout".into(),
            None=>format!("{} ×{}",proper_name(&self.saved.content.monsters[fight.monster.index()].name),fight.count),
        }
    }
    /// What a fight was against, as links.
    pub(super) fn fight_enemy_html(&self,fight:&FightRecord)->String {
        match fight.boss {
            Some(boss)=>self.mention(Ref::Boss(boss)),
            None if fight.count==0=>"each other, for practice".into(),
            None=>format!("{} ×{}",self.mention(Ref::Monster(fight.monster)),fight.count),
        }
    }
    /// An encounter the run kept: how it came out for everyone, who went in and as what,
    /// then the fight itself, told from the record by resolving it again.
    pub(super) fn fight_sheet(&self,fight:&'a FightRecord)->Entry {
        self.fight_sheet_with(fight,true)
    }
    #[cfg(test)]
    pub(super) fn legacy_fight_sheet(&self,fight:&'a FightRecord)->Entry {
        self.fight_sheet_with(fight,false)
    }
    fn fight_sheet_with(&self,fight:&'a FightRecord,deferred:bool)->Entry {
        let saved=self.saved;let pack=&saved.battle;
        let outcome=fights::replay(pack,fight);
        // The sections tell the one reading of the fight: preparing it is most of what telling a fight costs.
        let dossier=self.dossiers.get_or_init(||fights::DossierIndex::new(&saved.world,&saved.content)).dossier(fight);
        let reading=Reading::new(Source {pack,text:&saved.text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
        let body=SECTIONS.iter().map(|section|(section.render)(self,fight,&outcome,&reading,deferred,section.title)).collect();
        let tip=format!("{} · {}",proper_name(&saved.content.locations[fight.location.index()].name),fighters(fight.players.len()));
        Entry {kind:"battle",eyebrow:format!("{} · day {}",label(self,fight),fight.time.day()),title:self.fight_title(fight),tip,body,
            attrs:format!("{}{}",self.data("size","wide"),self.data("result",result_name(fight.result).1))}
    }
}
