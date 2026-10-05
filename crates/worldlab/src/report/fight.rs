//! A kept fight as a sheet: how everyone came out of it, who went in and as what, then
//! the fight as the narrator tells it from the record resolved again.
use std::fmt::Write;
use a2_analysis::fights;
use a2_analysis::told::Rule;
use a2_base::fixed::mul_div;
use a2_battle::{ActorId,EventKind,LifeState,Outcome,SideId,SideResult,SpeciesId};
use a2_battle_text::{Links,Mention,Reading,Source,Viewpoint};
use a2_sim::bridge::{FightRecord,FightResult};
use super::codex::{Term,Word};
use super::sheets::{Ctx,Entry,Facts,Prose,Ref};
use super::{escape,kind,proper_name};
use crate::storage::SavedRun;

/// How one combatant came out of a fight, in the engine's own units.
#[derive(Clone,Debug,PartialEq,Eq)]
pub(super) struct Tally {
    pub(super) actor:ActorId,pub(super) side:SideId,pub(super) species:SpeciesId,
    /// The tick at which the fight's script brought them in, for those not there at the start.
    pub(super) arrived:Option<u32>,
    pub(super) start:i32,pub(super) end:i32,pub(super) max:i32,pub(super) state:LifeState,
    /// Vitality their blows took from others, and vitality blows took from them.
    pub(super) dealt:i64,pub(super) taken:i64,pub(super) kills:u16,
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
        Tally {actor:carry.actor,side:entered.side,species:entered.species,arrived:None,start:carry.vitality_start,end:carry.vitality,max:carry.vitality_max,state:carry.status,dealt:0,taken:0,kills:carry.kills,last_blow:false,settled:true}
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
            EventKind::GaugeChanged {actor,gauge,to,..} if gauge==pack.core.vitality=>{let row=at(&rows,actor);left[row]=to;},
            EventKind::Died {by:Some(by),..}|EventKind::Downed {by:Some(by),..}=>last=Some(by),
            _=>{},
        }
    }
    if let Some(by)=last {let row=at(&rows,by);rows[row].last_blow=true;}
    for (row,left) in rows.iter_mut().zip(left) {row.settled=left==row.end;}
    rows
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
fn side_result_name(result:SideResult)->&'static str {
    match result {SideResult::Won=>"won",SideResult::Lost=>"lost",SideResult::Fled=>"fled",SideResult::Surrendered=>"yielded",SideResult::Stalemate=>"unresolved"}
}
fn fighters(count:usize)->String {format!("{count} fighter{}",if count==1 {""} else {"s"})}
fn fighters_sentence(count:usize)->String {if count==1 {"One fighter".into()} else {format!("{count} fighters")}}
/// Remaining strength over a lighter trace of what the fight removed.
fn hp_bar(before:i32,after:i32,max:i32,label:&str)->String {
    let pct=|value:i32|mul_div(i64::from(value.max(0)),100,i64::from(max.max(1))).min(100);
    format!("<span class=\"hp\" style=\"--before:{};--after:{}\" role=\"img\" aria-label=\"{}\"></span>",pct(before),pct(after),escape(label))
}

/// Turns what a fight's narration names into the report's links, through what the kept
/// fight knows of who and what it was about: a thing of the world opens its sheet, and a
/// term of the rules opens its explanation.
struct FightLinks<'c,'a> {ctx:&'c Ctx<'a>,fight:&'a FightRecord}
impl Links for FightLinks<'_,'_> {
    fn link(&self,mention:Mention,label:&str)->String {
        match fights::entity(&self.ctx.saved.world,self.fight,mention) {Some(entity)=>self.ctx.mention_as(Ref::from(entity),label),None=>escape(label)}
    }
    /// What a sentence tells of in other words is named beside it, by the rules' name for it.
    fn aside(&self,mention:Mention)->String {
        match fights::entity(&self.ctx.saved.world,self.fight,mention) {Some(entity)=>format!("<span class=\"tag about\">{}</span>",self.ctx.mention(Ref::from(entity))),None=>String::new()}
    }
}

impl<'a> Ctx<'a> {
    fn fight_enemy(&self,fight:&FightRecord)->String {
        match fight.boss {
            Some(boss)=>proper_name(&self.saved.content.bosses[boss.index()].name),
            None=>format!("{} ×{}",proper_name(&self.saved.content.monsters[fight.monster.index()].name),fight.count),
        }
    }
    /// What a fight was against, as links.
    fn fight_enemy_html(&self,fight:&FightRecord)->String {
        match fight.boss {
            Some(boss)=>self.mention(Ref::Boss(boss)),
            None=>format!("{} ×{}",self.mention(Ref::Monster(fight.monster)),fight.count),
        }
    }
    /// The health the world knows a combatant by, where it knows one: a creature's hit
    /// points as its kind is authored, and for a player the share of full health the
    /// world recorded on entering, carried through the fight the way the world carries
    /// it back out. The run does not keep what a player's full health was that day.
    fn world_health(&self,fight:&FightRecord,row:&Tally)->String {
        let saved=self.saved;let max=i64::from(row.max.max(1));
        if fight.player(row.actor).is_some() {
            let entered=fights::entrants(fight).find(|combatant|combatant.id==row.actor).expect("a tallied combatant entered");
            let start=entered.start_shares.iter().find(|(gauge,_)|*gauge==saved.battle.core.vitality).map_or(1000,|(_,share)|i64::from(*share));
            let end=if row.state==LifeState::Dead {0} else {(start+mul_div(i64::from(row.end-row.start),1000,max)).clamp(0,1000)};
            return format!("{start}‰ → {end}‰");
        }
        match saved.world.links.monsters.iter().position(|mirrored|*mirrored==Some(row.species)) {
            Some(monster)=>{
                let hp=i64::from(saved.content.monsters[monster].hp);
                format!("{} → {} of {hp}",mul_div(i64::from(row.start),hp,max),mul_div(i64::from(row.end.max(0)),hp,max))
            },
            None=>"—".into(),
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
        write!(out,"<p class=\"lede\"><span class=\"badge\" data-result=\"{result_key}\">{result}</span>Day {} at {}. {} faced {}.</p>",
            fight.time.day(),self.mention(Ref::Location(fight.location)),fighters_sentence(fight.players.len()),self.fight_enemy_html(fight)).expect("string write");
        if fight.result==FightResult::Won&&saved.world.chronicle.iter().any(|event|fight.events.contains(&event.id)&&kind(saved,event)=="retreated") {
            out.push_str("<p class=\"empty\">Hunting ended with a retreat after this victory.</p>");
        }
        let mut facts=Facts::default().add("Length",format!("{} {}",outcome.duration,self.mention_as(Rule::Concept(a2_battle_text::Concept::Tick),"ticks")));
        for (side,result) in &outcome.results {
            let dealt:i64=rows.iter().filter(|row|row.side==*side).map(|row|row.dealt).sum();
            facts=facts.add(format!("{} {}",side_name(*side),side_result_name(*result)),format!("{dealt} {}",self.mention_as(Word::DamageDealt,"damage dealt")));
        }
        let last=rows.iter().find(|row|row.last_blow).map_or_else(||"No one fell to a blow".to_owned(),|row|self.combatant(fight,&rows,row));
        facts=facts.add(self.mention_as(Word::LastBlow,"Last blow"),last)
            .add(self.mention_as(Word::KeptFight,"Kept as"),format!("{} · {} {}",label(saved,fight),self.mention_as(Word::Weight,"weight"),fight.significance));
        out.push_str(&facts.html("totals"));
        write!(out,"<div class=\"tally-scroll\"><table class=\"tally-table\"><thead><tr><th scope=\"col\">Combatant</th><th scope=\"col\">{}</th><th scope=\"col\" colspan=\"2\">{} start → end / max</th><th scope=\"col\">{}</th><th scope=\"col\">{}</th><th scope=\"col\" class=\"num\">{}</th><th scope=\"col\" class=\"num\">{}</th><th scope=\"col\" class=\"num\">{}</th></tr></thead><tbody>",
            self.mention_as(Word::Side,"Side"),self.mention_as(vitality,"Vitality"),self.mention_as(Word::Health,"World health"),self.mention_as(Word::Outcome,"Outcome"),
            self.mention_as(Word::DamageDealt,"Dealt"),self.mention_as(Word::DamageTaken,"Taken"),self.mention_as(Word::Kills,"Kills")).expect("string write");
        for row in &rows {
            let (state,state_key)=state_name(row.state);
            let arrived=row.arrived.map_or(String::new(),|tick|format!("<span class=\"meta\">arrived at tick {tick}</span>"));
            let blow=if row.last_blow {format!("<span class=\"tag\">{}</span>",self.mention_as(Word::LastBlow,"last blow"))} else {String::new()};
            write!(out,"<tr data-actor=\"{}\" data-outcome=\"{state_key}\"><th scope=\"row\">{}{arrived}</th><td>{}</td><td class=\"bar\">{}</td><td class=\"num\" data-vitality=\"{} {} {}\">{} → {} / {}</td><td class=\"num\">{}</td><td><span class=\"state\" data-state=\"{state_key}\">{state}</span></td><td class=\"num\" data-dealt=\"{}\">{}{blow}</td><td class=\"num\" data-taken=\"{}\">{}</td><td class=\"num\">{}</td></tr>",
                row.actor.0,self.combatant(fight,&rows,row),side_name(row.side),hp_bar(row.start,row.end,row.max,&format!("{} of {} vitality left",row.end,row.max)),
                row.start,row.end,row.max,row.start,row.end,row.max,self.world_health(fight,row),row.dealt,row.dealt,row.taken,row.taken,row.kills).expect("string write");
        }
        out.push_str("</tbody></table></div>");
        // Every technique, wound and status the fight saw, by the rules' names: the telling
        // below often says these in other words.
        let mut seen:[Vec<Rule>;3]=Default::default();
        for event in &outcome.log.events {
            let (group,rule)=match event.kind {
                EventKind::AttackResolved {ability,..}=>(0,Rule::Ability(ability)),
                EventKind::WoundCreated {kind,..}=>(1,Rule::Wound(kind)),
                EventKind::StatusApplied {status,..}=>(2,Rule::Status(status)),
                _=>continue,
            };
            if !seen[group].contains(&rule) {seen[group].push(rule);}
        }
        let mut happened=Facts::default();
        for (label,rules) in ["Techniques used","Wounds left","Statuses"].into_iter().zip(&seen) {
            if !rules.is_empty() {happened=happened.add(label,rules.iter().map(|rule|self.mention(*rule)).collect::<Vec<_>>().join(" · "));}
        }
        if seen.iter().any(|rules|!rules.is_empty()) {out.push_str(&happened.html("seen"));}
        if rows.iter().any(|row|!row.settled) {
            write!(out,"<p class=\"note\">Some {} here changed between blows without the log saying so, so damage taken does not add up to the change for everyone.</p>",self.mention_as(vitality,"vitality")).expect("string write");
        }
        out.push_str("</section>");out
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
        let saved=self.saved;let pack=&saved.battle;
        let links=FightLinks {ctx:self,fight};
        let outcome=fights::replay(pack,fight);
        let mut body=self.fight_summary(fight,&outcome);
        body.push_str("<h3>Fighters</h3><ul class=\"roster\">");
        let strength=saved.text.term(a2_battle_text::pack::TermKind::Gauge,u16::from(pack.core.vitality.0)).map_or("vitality",|term|term.text.as_str());
        for (player,combatant) in fight.players.iter().zip(&fight.setup.combatants) {
            let share=|gauge|combatant.start_shares.iter().find(|(known,_)|*known==gauge).map_or(1000,|(_,share)|*share);
            let carried=combatant.equipment.iter().map(|equipped|{
                let name=equipped.provenance.checked_sub(1).and_then(|item|saved.world.items.get(item as usize)).map_or_else(||pack.equipment[equipped.equipment.index()].name.replace('-'," "),|item|proper_name(&saved.content.items[item.kind.index()].name));
                format!("{} ({} of {})",links.link(Mention::Equipment {equipment:equipped.equipment,provenance:equipped.provenance},&name),equipped.integrity,pack.equipment[equipped.equipment.index()].integrity)
            }).collect::<Vec<_>>();
            let wounds=combatant.injuries.iter().map(|injury|{
                let part=self.mention(Rule::Part {body:combatant.body,part:injury.part});
                match injury.wound {Some(wound)=>format!("{} on the {part}",self.mention(Rule::Wound(wound))),None=>format!("the {part} gone")}
            }).collect::<Vec<_>>();
            let facts=Facts::default().add("Carried",if carried.is_empty() {"nothing".to_owned()} else {carried.join(" · ")})
                .add(self.mention_as(Word::Draughts,"Draughts"),combatant.consumables.iter().map(|(_,count)|u32::from(*count)).sum::<u32>())
                .add(self.mention_as(Word::DrinkBelow,"Drinks"),format!("below {}‰",combatant.potion_below)).add(self.mention_as(Word::LeaveBelow,"Leaves"),format!("below {}‰",combatant.retreat_below))
                .add(self.mention_as(Word::OldWounds,"Old wounds"),if wounds.is_empty() {"none".to_owned()} else {wounds.join(" · ")}).html("compact");
            let entered=share(pack.core.vitality);
            write!(body,"<li><details class=\"fighter\"><summary><span class=\"who\">{}</span>{}<span class=\"hpn\">{entered}‰ {}</span></summary>{facts}</details></li>",
                self.mention(Ref::Player(*player)),hp_bar(entered,entered,1000,"Strength on entering"),self.mention_as(Rule::Gauge(pack.core.vitality),strength)).expect("string write");
        }
        body.push_str("</ul>");
        write!(body,"<h3>The fight, as told</h3><p class=\"note\">{}</p>",self.prose(&Prose::new("Told in ").then(self.the(Word::Tiers)).say(": a headline, a summary, and the blow by blow, where a blow that wounded opens onto its calculation."))).expect("string write");
        let dossier=fights::dossier(&saved.world,&saved.content,fight);
        let reading=Reading::new(Source {pack,text:&saved.text,setup:&fight.setup,dossier:&dossier,log:&outcome.log,trace:outcome.trace.as_ref()});
        body.push_str(&a2_battle_text::sheet::sheet(&reading,Viewpoint::Omniscient,&links));
        let tip=format!("Day {} · {} · {} vs {}",fight.time.day(),proper_name(&saved.content.locations[fight.location.index()].name),fighters(fight.players.len()),self.fight_enemy(fight));
        Entry {kind:"battle",eyebrow:format!("{} · day {}",label(saved,fight),fight.time.day()),title:format!("{} against {}",label(saved,fight),self.fight_enemy(fight)),tip,body,
            attrs:format!(" data-size=\"wide\" data-result=\"{}\"",result_name(fight.result).1)}
    }
}
