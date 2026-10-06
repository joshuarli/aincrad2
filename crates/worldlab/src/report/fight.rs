//! A kept fight as a sheet: how everyone came out of it, who went in and as what, then
//! the fight as the narrator tells it from the record resolved again.
use std::fmt::Write;
use a2_analysis::{fights,history,scales};
use a2_analysis::told::Rule;
use a2_base::fixed::mul_div;
use a2_battle::{AbilityId,ActorId,Degree,Event,EventKind,GaugeId,LifeState,Log,Outcome,PartId,SideId,SpeciesId,StatusId,WoundId};
use a2_battle_text::{DeferredLinks,Links,Mention,Reading,Source,Viewpoint};
use a2_content::runtime::ScaleName;
use a2_sim::bridge::{FightRecord,FightResult};
use super::codex::{Term,Word};
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::{escape,kind,proper_name,readable};
use crate::storage::SavedRun;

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
    let at=|rows:&[Tally],actor:ActorId|rows.iter().position(|row|row.actor==actor).expect("the log names only combatants");
    // Vitality as the log lets it be followed, to know what each blow found left to take.
    let mut left:Vec<i32>=rows.iter().map(|row|row.start).collect();
    let mut last=None;
    for event in &outcome.log.events {
        match event.kind {
            EventKind::Summoned {actor,..}=>{let row=at(&rows,actor);rows[row].arrived=Some(event.tick);},
            EventKind::DamageApplied {target,by,vitality,..}=>{
                let row=at(&rows,target);let lost=vitality.clamp(0,left[row]);
                left[row]-=lost;rows[row].taken+=i64::from(lost);
                if let Some(by)=by.filter(|by|*by!=target) {let dealer=at(&rows,by);rows[dealer].dealt+=i64::from(lost);}
            },
            EventKind::GaugeChanged {actor,gauge,from,to} if gauge==pack.core.vitality=>{let row=at(&rows,actor);rows[row].healed+=(i64::from(to)-i64::from(from)).max(0);left[row]=to;},
            EventKind::Died {by:Some(by),..}|EventKind::Downed {by:Some(by),..}=>last=Some(by),
            _=>{},
        }
    }
    if let Some(by)=last {let row=at(&rows,by);rows[row].last_blow=true;}
    for (row,left) in rows.iter_mut().zip(left) {row.settled=left==row.end;}
    rows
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
pub(super) fn label(saved:&SavedRun,fight:&FightRecord)->&'static str {
    if fight.raid.is_some() {"Raid battle"}
    else if fight.boss.is_some() {"Boss battle"}
    else if saved.world.chronicle.iter().any(|event|fight.events.binary_search(&event.id).is_ok()&&kind(saved,event)=="death") {"Fatal battle"}
    else {"Hard battle"}
}
pub(super) fn result_name(result:FightResult)->(&'static str,&'static str) {
    match result {FightResult::Won=>("Victory","won"),FightResult::Stalemate=>("Unresolved","unresolved"),FightResult::Fled=>("Retreated","retreated"),FightResult::Defeated=>("Defeated","defeated")}
}
fn state_name(state:LifeState)->(&'static str,&'static str) {
    match state {LifeState::Active=>("Alive","alive"),LifeState::Downed=>("Down","down"),LifeState::Dead=>("Dead","dead"),LifeState::Fled=>("Fled","fled"),LifeState::Surrendered=>("Yielded","yielded")}
}
fn fighters(count:usize)->String {format!("{count} fighter{}",if count==1 {""} else {"s"})}
fn fighters_sentence(count:usize)->String {if count==1 {"One fighter".into()} else {format!("{count} fighters")}}
fn relative_emphasis(values:&[i64],value:i64)->&'static str {
    if values.is_empty()||value<=values[(values.len()-1)/2] {return "usual";}
    if values.len()>=5&&value>=values[values.len()-values.len()/10-1] {"extreme"} else {"high"}
}
fn reward_loot(ctx:&Ctx<'_>,loot:&a2_sim::bridge::FightLoot)->String {
    use a2_sim::bridge::FightLoot;
    match *loot {
        FightLoot::Stack {kind,quantity}=>format!("{}{}",ctx.mention(Ref::Kind(kind)),if quantity>1 {format!(" ×{quantity}")} else {String::new()}),
        FightLoot::Unique {item}=>ctx.mention(Ref::Gear(item)),
    }
}
/// Remaining strength over a lighter trace of what the fight removed.
fn hp_bar(before:i32,after:i32,max:i32,label:&str)->String {
    let pct=|value:i32|mul_div(i64::from(value.max(0)),100,i64::from(max.max(1))).min(100);
    format!("<span class=\"hp\" style=\"--before:{};--after:{}\" role=\"img\" aria-label=\"{}\"></span>",pct(before),pct(after),escape(label))
}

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
    /// How everyone came out, at the head of the sheet: one row for each combatant on
    /// each side, then what the fight came to as a whole.
    fn fight_summary(&self,fight:&'a FightRecord,outcome:&Outcome)->String {
        let saved=self.saved;let pack=&saved.battle;let rows=tally(pack,fight,outcome);
        let party=fight.players.first().and_then(|_|rows.first()).map(|row|row.side);
        let side_name=|side:SideId|if Some(side)==party {"Party".to_owned()} else if outcome.results.len()<=2 {"Enemies".to_owned()} else {format!("Side {}",side.0)};
        let vitality=Rule::Gauge(pack.core.vitality);
        let mut out=String::from("<section class=\"tally\" data-battle-summary>");
        let (result,result_key)=result_name(fight.result);
        write!(out,"<p class=\"lede\"><span class=\"badge\" data-result=\"{result_key}\">{result}</span>{}. {} faced {}.</p>",
            self.mention(Ref::Location(fight.location)),fighters_sentence(fight.players.len()),self.fight_enemy_html(fight)).expect("string write");
        if fight.result==FightResult::Won&&saved.world.chronicle.iter().any(|event|fight.events.contains(&event.id)&&kind(saved,event)=="retreated") {
            out.push_str("<p class=\"empty\">Hunting ended with a retreat after this victory.</p>");
        }
        let last=rows.iter().find(|row|row.last_blow).map_or_else(||"No one fell to a blow".to_owned(),|row|self.combatant(fight,&rows,row));
        let facts=Facts::default().add("Length",format!("{} {}",outcome.duration,self.mention_as(Rule::Concept(a2_battle_text::Concept::Tick),"ticks")))
            .add(self.mention_as(Word::LastBlow,"Last blow"),last);
        // The outing it was fought on, where the run still holds it.
        let facts=match fight.expedition.filter(|id|saved.world.expedition(*id).is_some()) {Some(id)=>facts.add("Fought on",self.mention(Ref::Expedition(id))),None=>facts};
        out.push_str(&facts.html("totals"));
        out.push_str(&self.fight_rewards(fight));
        let mut damage_values:Vec<i64>=rows.iter().flat_map(|row|[row.dealt,row.taken]).filter(|value|*value>0).collect();damage_values.sort_unstable();
        let mut healing_values:Vec<i64>=rows.iter().map(|row|row.healed).filter(|value|*value>0).collect();healing_values.sort_unstable();
        write!(out,"<div class=\"tally-scroll\"><table class=\"tally-table\"><thead><tr><th scope=\"col\">Combatant</th><th scope=\"col\">{}</th><th scope=\"col\" colspan=\"2\">{} start → end / max</th><th scope=\"col\">{}</th><th scope=\"col\" class=\"num\">{}</th><th scope=\"col\" class=\"num\">{}</th><th scope=\"col\" class=\"num\">Healed</th><th scope=\"col\" class=\"num\">{}</th></tr></thead><tbody>",
            self.mention_as(Word::Side,"Side"),self.mention_as(vitality,"Vitality"),self.mention_as(Word::Outcome,"Outcome"),
            self.mention_as(Word::DamageDealt,"Dealt"),self.mention_as(Word::DamageTaken,"Taken"),self.mention_as(Word::Kills,"Kills")).expect("string write");
        for row in &rows {
            let (state,state_key)=state_name(row.state);
            let arrived=row.arrived.map_or(String::new(),|tick|format!("<span class=\"meta\">arrived at tick {tick}</span>"));
            let blow=if row.last_blow {format!("<span class=\"tag\">{}</span>",self.mention_as(Word::LastBlow,"last blow"))} else {String::new()};
            write!(out,"<tr data-actor=\"{}\" data-outcome=\"{state_key}\"><th scope=\"row\">{}{arrived}</th><td>{}</td><td class=\"hp-column\">{}</td><td class=\"num\" data-vitality=\"{} {} {}\">{} → {} / {}</td><td><span class=\"state\" data-state=\"{state_key}\">{state}</span></td><td class=\"num\"><span class=\"damage-value\" data-damage=\"{}\" data-emphasis=\"{}\">{}</span>{blow}</td><td class=\"num\"><span class=\"damage-value\" data-damage=\"{}\" data-emphasis=\"{}\">{}</span></td><td class=\"num\"><span class=\"healing-value\" data-healing=\"{}\" data-emphasis=\"{}\">+{}</span></td><td class=\"num\">{}</td></tr>",
                row.actor.0,self.combatant(fight,&rows,row),side_name(row.side),hp_bar(row.start,row.end,row.max,&format!("{} of {} vitality left",row.end,row.max)),
                row.start,row.end,row.max,row.start,row.end,row.max,row.dealt,relative_emphasis(&damage_values,row.dealt),row.dealt,row.taken,relative_emphasis(&damage_values,row.taken),row.taken,
                row.healed,relative_emphasis(&healing_values,row.healed),row.healed,row.kills).expect("string write");
        }
        out.push_str("</tbody></table></div>");
        out.push_str(&self.doings_table(fight,&rows,outcome));
        if rows.iter().any(|row|!row.settled) {
            write!(out,"<p class=\"note\">Some {} here changed between blows without the log saying so, so damage taken does not add up to the change for everyone.</p>",self.mention_as(vitality,"vitality")).expect("string write");
        }
        out.push_str("</section>");out
    }
    pub(super) fn fight_rewards(&self,fight:&FightRecord)->String {
        let mut out=String::from("<div class=\"reward-summary\" data-rewards><h3>XP and loot</h3>");
        if fight.rewards.is_empty() {
            out.push_str("<p class=\"empty\">No XP or loot was awarded.</p>");
        } else {
            out.push_str("<ul class=\"reward-list\">");
            for reward in &fight.rewards {
                let loot=if reward.loot.is_empty() {"No loot".to_owned()} else {reward.loot.iter().map(|loot|reward_loot(self,loot)).collect::<Vec<_>>().join(" · ")};
                write!(out,"<li data-reward-player=\"{}\"><span class=\"reward-recipient\">{}</span><span class=\"xp-gain\" data-xp=\"{}\">{} XP</span><span class=\"col-gain\" data-col=\"{}\">+{} col</span><span class=\"loot-obtained\" data-loot>Loot: {loot}</span></li>",reward.player.0,self.mention(Ref::Player(reward.player)),reward.xp,reward.xp,reward.col,reward.col).expect("string write");
            }
            out.push_str("</ul>");
        }
        out.push_str("</div>");out
    }
    /// Who did what to whom: for each combatant who struck, was wounded or had a status put
    /// on them, the techniques they used with how many landed, the wounds they took with
    /// who or what left each, and the statuses put on them with the same.
    fn doings_table(&self,fight:&FightRecord,rows:&[Tally],outcome:&Outcome)->String {
        let said=doings(rows,outcome);
        let by=|origin:Option<Origin>|match origin {
            Some(Origin::Actor(actor))=>format!(" by {}",self.combatant(fight,rows,&rows[rows.iter().position(|row|row.actor==actor).expect("the log names only combatants")])),
            Some(Origin::Wound(wound))=>format!(" from {}",self.mention(Rule::Wound(wound))),
            Some(Origin::Gauge(gauge))=>format!(" as {} ran out",self.mention(Rule::Gauge(gauge))),
            Some(Origin::Status(status))=>format!(" from {}",self.mention(Rule::Status(status))),
            None=>String::new(),
        };
        let times=|count:u32|if count>1 {format!(" ×{count}")} else {String::new()};
        let mut out=String::new();
        for (row,said) in rows.iter().zip(&said) {
            if said.used.is_empty()&&said.wounds.is_empty()&&said.statuses.is_empty() {continue;}
            let body=fights::entrants(fight).find(|combatant|combatant.id==row.actor).expect("a tallied combatant entered").body;
            let used=said.used.iter().map(|(ability,count,landed)|format!("{} {landed} of {count} landed",self.mention(Rule::Ability(*ability)))).collect::<Vec<_>>().join("<br>");
            let wounds=said.wounds.iter().map(|(part,wound,origin,count)|format!("{} on the {}{}{}",self.mention(Rule::Wound(*wound)),self.mention(Rule::Part {body,part:*part}),by(*origin),times(*count))).collect::<Vec<_>>().join("<br>");
            let statuses=said.statuses.iter().map(|(status,origin,count)|format!("{}{}{}",self.mention(Rule::Status(*status)),by(*origin),times(*count))).collect::<Vec<_>>().join("<br>");
            write!(out,"<tr data-actor=\"{}\"><th scope=\"row\">{}</th><td>{used}</td><td>{wounds}</td><td>{statuses}</td></tr>",row.actor.0,self.combatant(fight,rows,row)).expect("string write");
        }
        if out.is_empty() {return out;}
        format!("<div class=\"tally-scroll\"><table class=\"tally-table doings\"><thead><tr><th scope=\"col\">Combatant</th><th scope=\"col\">Struck with</th><th scope=\"col\">Wounds taken</th><th scope=\"col\">Statuses put on them</th></tr></thead><tbody>{out}</tbody></table></div>")
    }
    /// A combatant by name: a player by theirs, a creature or boss by the world's name for
    /// it, anything the world does not know by its kind in the rules; and by its place
    /// among those of its kind when there are several.
    fn combatant(&self,fight:&FightRecord,rows:&[Tally],row:&Tally)->String {
        if let Some(player)=fight.player(row.actor) {return self.mention(Ref::Player(player));}
        let name=match fights::entity(&self.saved.world,fight,Mention::Species(row.species)).map(Ref::from) {
            Some(Ref::Term(term))=>self.mention_as(term,&proper_name(&self.term_label(term))),
            Some(known)=>self.mention(known),
            None=>escape(&proper_name(&self.term_label(Term::Rule(Rule::Species(row.species))))),
        };
        let alike:Vec<ActorId>=rows.iter().filter(|other|other.species==row.species&&fight.player(other.actor).is_none()).map(|other|other.actor).collect();
        if alike.len()<=1 {return name;}
        format!("{name} <span class=\"meta\">{} of {}</span>",alike.iter().position(|actor|*actor==row.actor).expect("the row is among its kind")+1,alike.len())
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
        let links=FightLinks {ctx:self,fight};
        let outcome=fights::replay(pack,fight);
        let mut body=self.fight_summary(fight,&outcome);
        body.push_str("<h3>Fighters</h3><ul class=\"roster\">");
        let strength=saved.text.term(a2_battle_text::pack::TermKind::Gauge,u16::from(pack.core.vitality.0)).map_or("vitality",|term|term.text.as_str());
        for (player,combatant) in fight.players.iter().zip(&fight.setup.combatants) {
            let share=|gauge|combatant.start_shares.iter().find(|(known,_)|*known==gauge).map_or(1000,|(_,share)|*share);
            let wounds=combatant.injuries.iter().map(|injury|{
                let part=self.mention(Rule::Part {body:combatant.body,part:injury.part});
                match injury.wound {Some(wound)=>format!("{} on the {part}",self.mention(Rule::Wound(wound))),None=>format!("the {part} gone")}
            }).collect::<Vec<_>>();
            let draughts=combatant.consumables.iter().map(|(_,count)|u32::from(*count)).sum::<u32>();
            // The way of fighting their own sheet gave them when this fight began.
            let mut facts=Facts::default().add("Fights as",escape(&readable(&pack.doctrines[combatant.doctrine.index()].name)));
            if draughts>0 {facts=facts.add(self.mention_as(Word::Draughts,"Draughts"),draughts).add(self.mention_as(Word::DrinkBelow,"Drinks"),format!("below {}",scales::percent(i64::from(combatant.potion_below))));}
            facts=facts.add(self.mention_as(Word::LeaveBelow,"Leaves"),format!("below {}",scales::percent(i64::from(combatant.retreat_below))));
            if !wounds.is_empty() {facts=facts.add(self.mention_as(Word::OldWounds,"Old wounds"),wounds.join(" · "));}
            let entered=share(pack.core.vitality);
            // How sound they went in is said as health is between fights, which is where it was left.
            let health=self.reading(self.scale(ScaleName::HealthBetweenFights).read(entered),&format!("{}'s {strength} on entering",history::player_name(&saved.world,&saved.content,*player)));
            // A status someone enters in is there because of a condition they carried to the fight.
            let carried=combatant.start_statuses.iter().map(|(status,stacks)|{
                let condition=saved.world.links.conditions.iter().position(|mirrored|*mirrored==Some(*status)).map(|index|&saved.content.conditions[index]);
                let grade=if condition.is_some_and(|condition|condition.graded) {format!(" {}",scales::numeral(*stacks))} else {String::new()};
                format!("enters {}{grade}{}",self.mention(Rule::Status(*status)),condition.map_or(String::new(),|condition|format!(" from {}",self.mention(Term::Condition(condition.id)))))
            }).collect::<Vec<_>>();
            let carried=if carried.is_empty() {String::new()} else {format!("<span class=\"meta carried\">{}</span>",carried.join(" · "))};
            write!(body,"<li><details class=\"fighter\"><summary><span class=\"who\">{}</span>{}<span class=\"hpn\">{}: {health}</span>{carried}</summary>{}</details></li>",
                self.mention(Ref::Player(*player)),hp_bar(entered,entered,1000,"Strength on entering"),self.mention_as(Rule::Gauge(pack.core.vitality),strength),facts.html("compact")).expect("string write");
        }
        body.push_str("</ul>");
        body.push_str("<h3>The fight, as told</h3>");
        let dossier=fights::dossier(&saved.world,&saved.content,fight);
        let reading=Reading::new(Source {pack,text:&saved.text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
        if deferred {body.push_str(&a2_battle_text::sheet::sheet_deferred(&reading,Viewpoint::Omniscient,&links));}
        else {body.push_str(&a2_battle_text::sheet::sheet(&reading,Viewpoint::Omniscient,&links));}
        let tip=format!("{} · {}",proper_name(&saved.content.locations[fight.location.index()].name),fighters(fight.players.len()));
        Entry {kind:"battle",eyebrow:format!("{} · day {}",label(saved,fight),fight.time.day()),title:self.fight_enemy(fight),tip,body,
            attrs:format!(" data-size=\"wide\" data-result=\"{}\"",result_name(fight.result).1)}
    }
}
