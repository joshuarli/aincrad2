//! How a kept fight ended, with the rewards and each combatant's tally.
use std::fmt::Write;
use a2_analysis::{fights,told::Rule};
use a2_battle_text::Mention;
use a2_battle::{ActorId,LifeState,Outcome,SideId};
use a2_sim::bridge::{FightRecord,FightResult};
use super::{doings,hp_bar,result_name,tally,Origin,Tally};
use super::super::{escape,kind,proper_name,codex::{Term,Word},sheets::{Ctx,Facts,Ref}};

fn state_name(state:LifeState)->(&'static str,&'static str) {
    match state {LifeState::Active=>("Alive","alive"),LifeState::Downed=>("Down","down"),LifeState::Dead=>("Dead","dead"),LifeState::Fled=>("Fled","fled"),LifeState::Surrendered=>("Yielded","yielded")}
}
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
impl<'a> Ctx<'a> {
    /// How everyone came out, at the head of the sheet: one row for each combatant on
    /// each side, then what the fight came to as a whole.
    pub(super) fn fight_summary(&self,fight:&'a FightRecord,outcome:&Outcome)->String {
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
        out.push_str(&facts.html(self.assets,"totals"));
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
    pub(in crate::report) fn fight_rewards(&self,fight:&FightRecord)->String {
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
}
