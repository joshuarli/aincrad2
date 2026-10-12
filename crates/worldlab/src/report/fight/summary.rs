//! How a kept fight ended, and each combatant's tally of it.
use minijinja::{context,Value};
use a2_base::fixed::mul_div;
use a2_analysis::{fights,told::Rule};
use a2_battle_text::{sheet,Mention,Reading,Viewpoint};
use a2_battle::{ActorId,LifeState,Outcome,PartId,StatusId,WoundId};
use a2_sim::bridge::{FightRecord,FightResult};
use super::{doings,tally,Origin,Tally};
use super::super::{assets::html,escape,kind,proper_name,codex::Term,sheets::{Ctx,Directory,Ref},skeleton::Skeleton};

/// A sheet's facts strip from labelled values.
fn facts_of(facts:Vec<(&'static str,String)>,sheet:Skeleton)->Skeleton {
    facts.into_iter().fold(sheet,|sheet,(label,value)|sheet.highlight(label,value))
}

/// Names listed as prose lists them: "a", "a and b", "a, b and c".
fn join_names(mut names:Vec<String>)->String {
    let Some(last)=names.pop() else {return String::new();};
    if names.is_empty() {last} else {format!("{} and {last}",names.join(", "))}
}
/// Each wound taken from each source as one entry: the parts it was taken in, in the order first taken, and how many times in all.
fn folded_wounds(wounds:&[(PartId,WoundId,Option<Origin>,u32)])->Vec<(WoundId,Option<Origin>,Vec<PartId>,u32)> {
    let mut folded:Vec<(WoundId,Option<Origin>,Vec<PartId>,u32)>=Vec::new();
    for (part,wound,origin,count) in wounds {
        match folded.iter_mut().find(|(known,by,..)|(*known,*by)==(*wound,*origin)) {
            Some(entry)=>{if !entry.2.contains(part) {entry.2.push(*part);} entry.3+=count;},
            None=>folded.push((*wound,*origin,vec![*part],*count)),
        }
    }
    folded
}
/// Each status as one entry with its sources, the most frequent first (ties in the order first seen).
fn folded_statuses(statuses:&[(StatusId,Option<Origin>,u32)])->Vec<(StatusId,Vec<(Option<Origin>,u32)>)> {
    let mut folded:Vec<(StatusId,Vec<(Option<Origin>,u32)>)>=Vec::new();
    for (status,origin,count) in statuses {
        match folded.iter_mut().find(|(known,_)|known==status) {
            Some((_,sources))=>match sources.iter_mut().find(|(known,_)|known==origin) {Some(entry)=>entry.1+=count,None=>sources.push((*origin,*count))},
            None=>folded.push((*status,vec![(*origin,*count)])),
        }
    }
    for (_,sources) in &mut folded {sources.sort_by_key(|(_,count)|std::cmp::Reverse(*count));}
    folded
}

fn state_name(state:LifeState)->&'static str {
    match state {LifeState::Active=>"alive",LifeState::Downed=>"down",LifeState::Dead=>"dead",LifeState::Fled=>"fled",LifeState::Surrendered=>"yielded"}
}
/// A loot line as a fighter's card names it: a stack by its kind and how many, a unique piece by its name.
pub(super) fn reward_loot(ctx:&Ctx<'_>,loot:&a2_sim::bridge::FightLoot)->String {
    use a2_sim::bridge::FightLoot;
    match *loot {
        FightLoot::Stack {kind,quantity}=>format!("{}{}",ctx.mention(Ref::Kind(kind)),if quantity>1 {format!(" ×{quantity}")} else {String::new()}),
        FightLoot::Unique {item}=>ctx.mention(Ref::Gear(item)),
    }
}
impl<'a> Ctx<'a> {
    /// Every outing the run still holds that a fight was fought on. People from several outings
    /// can meet one creature together: each outing's log holds the fight, while the fight's
    /// record names only the first. An outing is one of them when one of the fighters was on it
    /// as the fight began, and, where its log was kept, when its log holds the fight.
    pub(super) fn outings_fought_on(&self,fight:&FightRecord)->Vec<a2_base::ids::ExpeditionId> {
        let world=&self.saved.world;
        let mut outings:Vec<_>=world.expeditions.iter().filter(|outing| {
            let on=outing.members.iter().any(|member|fight.players.contains(member))&&outing.started<=fight.started&&outing.ended.is_none_or(|ended|ended>=fight.started);
            on&&outing.detail.as_ref().is_none_or(|_|outing.fights().any(|logged|logged==fight.id))
        }).map(|outing|outing.id).collect();
        if let Some(first)=fight.expedition.filter(|id|world.expedition(*id).is_some()&&!outings.contains(id)) {outings.push(first);}
        // The one the record names leads, then the rest in the order they set out.
        outings.sort_by_key(|id|(Some(*id)!=fight.expedition,*id));
        outings
    }
    /// The sentence the sheet opens on: what happened, as the telling headlines it, and the
    /// hunt that ran on after a win, which is said once here.
    fn fight_lede(&self,fight:&'a FightRecord,reading:&Reading<'_>)->String {
        let saved=self.saved;
        let links=super::FightLinks {ctx:self,fight};
        let told=sheet::headline_with_templates(reading,Viewpoint::Omniscient,&links,self.assets).trim_end_matches('.').to_owned();
        let lead=if told.is_empty() {"A fight".to_owned()} else {told};
        // The events a fight left name it, and are read by their place in the chronicle and not by reading the chronicle through.
        let retreated=fight.result==FightResult::Won&&fight.events.iter().any(|id|saved.world.chronicle.get(id.index()).is_some_and(|event|event.id==*id&&kind(saved,event)=="retreated"));
        if retreated {format!("{lead}. Hunting ended with a retreat after this victory.")} else {format!("{lead}.")}
    }
    /// Where it was fought, on which outings, and what the last blow won: the facts under the lede.
    fn fight_facts(&self,fight:&'a FightRecord,outcome:&Outcome)->Vec<(&'static str,String)> {
        let rows=tally(&self.saved.battle,fight,outcome);
        let mut facts=vec![("Where",self.mention(Ref::Location(fight.location)))];
        let outings:Vec<String>=self.outings_fought_on(fight).into_iter().map(|id|self.mention_plain(id)).collect();
        if !outings.is_empty() {facts.push(("Expedition",outings.join(" · ")));}
        // The prize of the blow that ended it is a piece the one who struck it carried away.
        let prize=rows.iter().find(|row|row.last_blow).and_then(|row|fight.player(row.actor)).and_then(|player|fight.rewards.iter().find(|reward|reward.player==player))
            .and_then(|reward|reward.loot.iter().find_map(|loot|match loot {a2_sim::bridge::FightLoot::Unique {item}=>Some(self.mention(Ref::Gear(*item))),_=>None}));
        if let Some(prize)=prize {facts.push(("Prize for the last blow",prize));}
        facts
    }
    /// The whole sheet of a fight: its lede and facts, the fighters' cards, then the log.
    pub(super) fn fight_page(&self,fight:&'a FightRecord,outcome:&Outcome,reading:&Reading<'_>,deferred:bool)->String {
        let page=facts_of(self.fight_facts(fight,outcome),Skeleton::new(self.fight_lede(fight,reading)));
        // Where the rest of it is kept, and a note the log cannot settle: some vitality moved between blows with nothing said.
        let unsettled=tally(&self.saved.battle,fight,outcome).iter().any(|row|!row.settled);
        let mut onward:Vec<String>=Vec::new();
        if let Some(raid)=fight.raid {onward.push(self.mention(Ref::Raid(raid)));}
        onward.push(self.mention_as(Ref::Directory(Directory::Floor),"Every fighter"));
        let note=self.assets.render("fight-summary.html",context! {onward=>onward.into_iter().map(html).collect::<Vec<_>>(),unsettled,words=>context! {vitality_lower=>html(self.mention_as(Rule::Gauge(self.saved.battle.core.vitality),"vitality"))}});
        page.section("fighters","",None,self.fight_roster(fight,outcome,reading))
            .section("log","",None,self.fight_told(fight,reading,deferred))
            .section("note","",None,note)
            .html(self.assets)
    }
    /// Each combatant's tally of the fight, in the order the fight tallies them: how it came
    /// out, the vitality it went in and left with, the nerve it ended on, what it dealt, took
    /// and recovered, and what it struck with, was wounded by and had put on it.
    pub(super) fn fighter_tallies(&self,fight:&'a FightRecord,outcome:&Outcome,reading:&Reading<'_>)->Vec<(ActorId,Value)> {
        let saved=self.saved;let pack=&saved.battle;let rows=tally(pack,fight,outcome);
        let links=super::FightLinks {ctx:self,fight};
        let nerve=sheet::nerve_bars(reading,Viewpoint::Omniscient);
        // A gauge as thousandths of its whole, for the meter.
        let share=|value:i32,max:i32|mul_div(i64::from(value.max(0)),1000,i64::from(max.max(1))).min(1000);
        let said=doings(&rows,outcome);
        // A source of harm is named as the telling names it: a monster by its place among its kind.
        let by=|origin:Option<Origin>|match origin {
            Some(Origin::Actor(actor))=>format!(" by {}",a2_battle_text::sheet::combatant_name(reading,actor,&links)),
            Some(Origin::Wound(wound))=>format!(" from {}",self.mention(Rule::Wound(wound))),
            Some(Origin::Gauge(gauge))=>format!(" as {} ran out",self.mention(Rule::Gauge(gauge))),
            Some(Origin::Status(status))=>format!(" from {}",self.mention(Rule::Status(status))),
            None=>String::new(),
        };
        let times=|count:u32|if count>1 {format!(" ×{count}")} else {String::new()};
        rows.iter().zip(&said).map(|(row,said)| {
            let state=state_name(row.state);
            let body=fights::entrants(fight).find(|combatant|combatant.id==row.actor).expect("a tallied combatant entered").body;
            let tally=context! {
                actor=>row.actor.0,state,name=>html(self.combatant(fight,&rows,row)),arrived=>row.arrived.map(sheet::round_of),last_blow=>row.last_blow,
                vitality=>context! {share=>share(row.end,row.max),said=>format!("{} / {}",row.end,row.max),label=>format!("{} of {} vitality left",row.end,row.max)},
                nerve=>nerve.iter().find(|bar|bar.actor==row.actor).map(|bar|context! {share=>share(bar.end,bar.max),said=>format!("{} / {}",bar.end,bar.max),label=>format!("{} of {} nerve",bar.end,bar.max)}),
                dealt=>row.dealt,kills=>row.kills,
                used=>html(said.used.iter().map(|(ability,count,landed)|format!("{} {landed} of {count}",self.mention(Rule::Ability(*ability)))).collect::<Vec<_>>().join("; ")),
                // One line for each wound by each source, naming every part it was taken in; one for each status, with its sources counted.
                wounds=>folded_wounds(&said.wounds).iter().map(|(wound,origin,parts,count)|html(format!("{} on the {}{}{}",self.mention(Rule::Wound(*wound)),join_names(parts.iter().map(|part|self.mention(Rule::Part {body,part:*part})).collect()),by(*origin),times(*count)))).collect::<Vec<_>>(),
                statuses=>folded_statuses(&said.statuses).iter().map(|(status,sources)|html(match sources.as_slice() {
                    [(origin,count)]=>format!("{}{}{}",self.mention(Rule::Status(*status)),by(*origin),times(*count)),
                    // Several sources: the total once, then who put it on and how often.
                    _=>{
                        let from:Vec<String>=sources.iter().filter(|(origin,_)|origin.is_some()).map(|(origin,count)|format!("{}{}",by(*origin).trim_start(),times(*count))).collect();
                        let named=!from.is_empty()&&from.iter().all(|source|source.starts_with("by "));
                        let said=if named {format!("by {}",join_names(from.iter().map(|source|source["by ".len()..].to_owned()).collect()))} else {from.join(", ")};
                        format!("{}{}{}",self.mention(Rule::Status(*status)),times(sources.iter().map(|(_,count)|count).sum()),if said.is_empty() {String::new()} else {format!(" {said}")})
                    },
                })).collect::<Vec<_>>(),
            };
            (row.actor,tally)
        }).collect()
    }
    /// What a fight paid, each recipient by name, for the sheets that list rewards outside a fight.
    pub(in crate::report) fn fight_rewards(&self,fight:&FightRecord)->String {
        self.assets.render("fight-rewards.html",context! {rewards=>fight.rewards.iter().map(|reward|context! {player=>reward.player.0,name=>html(self.mention(Ref::Player(reward.player))),xp=>reward.xp,col=>reward.col,loot=>reward.loot.iter().map(|loot|html(reward_loot(self,loot))).collect::<Vec<_>>()}).collect::<Vec<_>>()})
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
        self.meta(name,format!("{} of {}",alike.iter().position(|actor|*actor==row.actor).expect("the row is among its kind")+1,alike.len()))
    }
}
