//! How a kept fight ended, with the rewards and each combatant's tally.
use minijinja::{context,Value};
use a2_base::fixed::mul_div;
use a2_analysis::{fights,told::Rule};
use a2_battle_text::Mention;
use a2_battle::{ActorId,LifeState,Outcome,SideId};
use a2_sim::bridge::{FightRecord,FightResult};
use super::{doings,result_name,tally,Origin,Tally};
use super::super::{assets::html,escape,kind,proper_name,codex::{Term,Word},sheets::{Ctx,Facts,Ref}};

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
        let (result_name,result)=result_name(fight.result);
        let last=rows.iter().find(|row|row.last_blow).map_or_else(||"No one fell to a blow".to_owned(),|row|self.combatant(fight,&rows,row));
        let totals=Facts::default().add("Length",format!("{} {}",outcome.duration,self.mention_as(Rule::Concept(a2_battle_text::Concept::Tick),"ticks")))
            .add(self.mention_as(Word::LastBlow,"Last blow"),last);
        // The outing it was fought on, where the run still holds it.
        let totals=match fight.expedition.filter(|id|saved.world.expedition(*id).is_some()) {Some(id)=>totals.add("Fought on",self.mention(Ref::Expedition(id))),None=>totals};
        // A figure stands out by where it falls among the fight's own.
        let mut damage_values:Vec<i64>=rows.iter().flat_map(|row|[row.dealt,row.taken]).filter(|value|*value>0).collect();damage_values.sort_unstable();
        let mut healing_values:Vec<i64>=rows.iter().map(|row|row.healed).filter(|value|*value>0).collect();healing_values.sort_unstable();
        let share=|value:i32,max:i32|mul_div(i64::from(value.max(0)),100,i64::from(max.max(1))).min(100);
        let word=|target:Ref,label:&str|html(self.mention_as(target,label));
        self.assets.render("fight-summary.html",context! {
            result,result_name,place=>html(self.mention(Ref::Location(fight.location))),fighters=>fighters_sentence(fight.players.len()),enemy=>html(self.fight_enemy_html(fight)),
            retreated=>fight.result==FightResult::Won&&saved.world.chronicle.iter().any(|event|fight.events.contains(&event.id)&&kind(saved,event)=="retreated"),
            totals=>totals.rows(),rewards=>html(self.fight_rewards(fight)),
            words=>context! {side=>word(Word::Side.into(),"Side"),vitality=>word(vitality.into(),"Vitality"),vitality_lower=>word(vitality.into(),"vitality"),outcome=>word(Word::Outcome.into(),"Outcome"),dealt=>word(Word::DamageDealt.into(),"Dealt"),taken=>word(Word::DamageTaken.into(),"Taken"),kills=>word(Word::Kills.into(),"Kills"),last_blow=>word(Word::LastBlow.into(),"last blow")},
            rows=>rows.iter().map(|row| {
                let (state_name,state)=state_name(row.state);
                context! {
                    actor=>row.actor.0,state,state_name,name=>html(self.combatant(fight,&rows,row)),arrived=>row.arrived,side=>side_name(row.side),
                    before=>share(row.start,row.max),after=>share(row.end,row.max),start=>row.start,end=>row.end,max=>row.max,
                    dealt=>row.dealt,dealt_emphasis=>relative_emphasis(&damage_values,row.dealt),taken=>row.taken,taken_emphasis=>relative_emphasis(&damage_values,row.taken),
                    healed=>row.healed,healed_emphasis=>relative_emphasis(&healing_values,row.healed),kills=>row.kills,last_blow=>row.last_blow,
                }
            }).collect::<Vec<_>>(),
            doings=>self.doings_rows(fight,&rows,outcome),unsettled=>rows.iter().any(|row|!row.settled),
        })
    }
    pub(in crate::report) fn fight_rewards(&self,fight:&FightRecord)->String {
        self.assets.render("fight-rewards.html",context! {rewards=>fight.rewards.iter().map(|reward|context! {player=>reward.player.0,name=>html(self.mention(Ref::Player(reward.player))),xp=>reward.xp,col=>reward.col,loot=>reward.loot.iter().map(|loot|html(reward_loot(self,loot))).collect::<Vec<_>>()}).collect::<Vec<_>>()})
    }
    /// Who did what to whom: for each combatant who struck, was wounded or had a status put
    /// on them, the techniques they used with how many landed, the wounds they took with
    /// who or what left each, and the statuses put on them with the same.
    fn doings_rows(&self,fight:&FightRecord,rows:&[Tally],outcome:&Outcome)->Vec<Value> {
        let said=doings(rows,outcome);
        let by=|origin:Option<Origin>|match origin {
            Some(Origin::Actor(actor))=>format!(" by {}",self.combatant(fight,rows,&rows[rows.iter().position(|row|row.actor==actor).expect("the log names only combatants")])),
            Some(Origin::Wound(wound))=>format!(" from {}",self.mention(Rule::Wound(wound))),
            Some(Origin::Gauge(gauge))=>format!(" as {} ran out",self.mention(Rule::Gauge(gauge))),
            Some(Origin::Status(status))=>format!(" from {}",self.mention(Rule::Status(status))),
            None=>String::new(),
        };
        let times=|count:u32|if count>1 {format!(" ×{count}")} else {String::new()};
        rows.iter().zip(&said).filter(|(_,said)|!(said.used.is_empty()&&said.wounds.is_empty()&&said.statuses.is_empty())).map(|(row,said)| {
            let body=fights::entrants(fight).find(|combatant|combatant.id==row.actor).expect("a tallied combatant entered").body;
            context! {
                actor=>row.actor.0,name=>html(self.combatant(fight,rows,row)),
                used=>said.used.iter().map(|(ability,count,landed)|html(format!("{} {landed} of {count} landed",self.mention(Rule::Ability(*ability))))).collect::<Vec<_>>(),
                wounds=>said.wounds.iter().map(|(part,wound,origin,count)|html(format!("{} on the {}{}{}",self.mention(Rule::Wound(*wound)),self.mention(Rule::Part {body,part:*part}),by(*origin),times(*count)))).collect::<Vec<_>>(),
                statuses=>said.statuses.iter().map(|(status,origin,count)|html(format!("{}{}{}",self.mention(Rule::Status(*status)),by(*origin),times(*count)))).collect::<Vec<_>>(),
            }
        }).collect()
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
