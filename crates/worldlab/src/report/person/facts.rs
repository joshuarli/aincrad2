use std::collections::BTreeMap;
use a2_analysis::{history,scales,told::Rule};
use a2_base::{fixed::mul_div,ids::PlayerId};
use a2_content::runtime::ScaleName;
use a2_sim::state::Life;
use super::super::{grouped,codex::{Term,Word},sheets::{Ctx,Facts,Ref}};

impl Ctx<'_> {
    pub(super) fn person_facts(&self,id:PlayerId,_title:&str)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let standing=self.standings.players[id.index()];
        let known=a2_analysis::ties::acquaintances(&saved.world,id);
        let col=|amount:u32|format!("{amount} {}",self.mention(Word::Col));
        let name=history::player_name(&saved.world,&saved.content,id);
        let read=|scale:ScaleName,value:i32,of:&str|self.reading(self.scale(scale).read(value),&format!("{name}{of}"));
        let mut facts=Facts::default().add(self.mention_as(Word::Rank,"Server rank"),format!("#{}",standing.rank)).add(self.mention_as(Word::Xp,"Total XP"),grouped(standing.xp));
        facts=match player.life {
            // How the body and nerves stand is said of the living only, and in words: the figures are behind them.
            Life::Alive=>facts.add("Wallet",col(player.wallet)).add("Location",self.mention(Ref::Location(player.body.location))).add("Knows",format!("{known} players"))
                .add(self.mention_as(Word::Health,"Health"),read(ScaleName::HealthBetweenFights,i32::try_from(mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max.max(1)))).expect("a share fits"),""))
                .add("Fatigue",read(ScaleName::Fatigue,i32::from(player.body.fatigue),"")).add("Stress",read(ScaleName::Stress,i32::from(player.nerve.stress),"")),
            Life::Dead {..}=>facts.add("Held",col(player.wallet)).add("Knew",format!("{known} players")),
        };
        // What takes a line to say gets a row of its own under the short facts.
        let mut held_facts=Facts::default();
        let skills:Vec<String>=player.slots.iter().flatten().map(|skill|format!("{} {}",self.mention(Term::Skill(*skill)),read(ScaleName::SkillProficiency,player.proficiency.get(skill).map_or(0,|held|i32::from(held.get())),""))).collect();
        if !skills.is_empty() {held_facts=held_facts.add(self.mention_as(Word::SkillSlot,"Skills"),skills.join(" · "));}
        // What is being carried for now, with its grade where it has one and how long it still runs.
        if player.is_alive()&&!player.conditions.is_empty() {
            let carried:Vec<String>=player.conditions.iter().map(|held|{
                let def=&saved.content.conditions[held.kind.index()];
                format!("{}{} <span class=\"meta\">({})</span>",self.mention(Term::Condition(held.kind)),if def.graded {format!(" {}",scales::numeral(held.grade))} else {String::new()},scales::time_left(held.until.0.saturating_sub(saved.world.time.0)))
            }).collect();
            held_facts=held_facts.add("Conditions",carried.join(" · "));
        }
        if !player.habits.is_empty() {
            held_facts=held_facts.add("Habits",player.habits.iter().map(|known|format!("{} {}",self.mention(Term::Habit(known.kind)),read(ScaleName::Habit,i32::from(known.level),&format!("'s {}",self.term_label(Term::Habit(known.kind)).to_lowercase())))).collect::<Vec<_>>().join(" · "));
        }
        // Of everyone they know: how many they could say where they last saw, what they do, and that they are dead.
        if !player.relations.is_empty() {
            let (seen,trades,dead)=(player.relations.iter().filter(|edge|edge.seen.is_some()).count(),player.relations.iter().filter(|edge|edge.occupation.is_some()).count(),player.relations.iter().filter(|edge|edge.dead).count());
            held_facts=held_facts.add("Knows of people",format!("{} known · where {seen} were last seen · what {trades} do · {dead} dead",player.relations.len()));
            // And of the three they know best, what that is. How they stand toward each is told with the people who mattered to them.
            let mut best:Vec<&a2_sim::state::Relationship>=player.relations.iter().filter(|edge|edge.familiarity.get()>0&&(edge.seen.is_some()||edge.occupation.is_some()||edge.dead)).collect();
            best.sort_by_key(|edge|(std::cmp::Reverse(edge.friend),std::cmp::Reverse(edge.familiarity.get()),edge.to));
            if !best.is_empty() {
                held_facts=held_facts.add("Knows of them",best.iter().take(3).map(|edge|{
                    let mut known=self.mention(Ref::Player(edge.to));
                    if let Some(career)=edge.occupation {known.push_str(&format!(" · {}",self.mention(Term::Career(career))));}
                    if let Some(seen)=edge.seen {known.push_str(&format!(" · last seen in {} on day {}",self.mention(Ref::Location(seen.at)),seen.time.day()));}
                    if edge.dead {known.push_str(" · known to be dead");}
                    known
                }).collect::<Vec<_>>().join("<br>"));
            }
        }
        // The map: where they have stood, and how many ways they have seen. None of it is a belief.
        let places:Vec<String>=player.map.places().map(|place|self.mention(Ref::Location(place))).collect();
        if !places.is_empty() {
            let (ways,barred)=(player.map.ways().count(),player.map.ways().filter(|way|player.map.shut(*way)).count());
            held_facts=held_facts.add("Map",format!("{} · {ways} way{} known{}",places.join(" · "),if ways==1 {""} else {"s"},if barred>0 {format!(", {barred} barred when last seen")} else {String::new()}));
        }
        if let Some(bridge)=&saved.battle.bridge {
            let body=saved.battle.species[bridge.player_species.index()].body;
            let hurts:Vec<String>=player.fighting.injuries.iter().map(|injury|{
                let part=self.mention(Rule::Part {body,part:a2_battle::PartId(injury.part)});
                let what=match injury.wound {Some(wound)=>format!("{} in the {part}",self.mention(Rule::Wound(a2_battle::WoundId(wound)))),None=>format!("the {part} lost")};
                // A wound whose skin is still broken says how it is dressed, and whether it has gone bad.
                let dressed=if injury.open(saved.world.time)||injury.infected {format!(", {}",self.mention_as(Word::Dressing,a2_sim::life::medicine::dressing_word(injury.dressing)))} else {String::new()};
                format!("{what}{dressed}{}",if injury.infected {format!(", {}",self.mention_as(Word::Infection,"gone bad"))} else {String::new()})
            }).collect();
            if !hurts.is_empty() {held_facts=held_facts.add(self.mention_as(Word::OldWounds,"Injuries"),hurts.join(" · "));}
            if saved.world.bleeding_out(player) {held_facts=held_facts.add(self.mention_as(Word::BleedingOut,"Bleeding out"),"a stump or a deep wound unbound");}
            let tally=&player.medicine.tally;
            let mut tended=Vec::new();
            if let Some(at)=player.medicine.practice {tended.push(format!("keeps a {} in {}",self.mention_as(Word::PaidCare,"practice"),self.mention(Ref::Location(at))));}
            if tally.patients>0 {tended.push(format!("{} patients seen for {} col",tally.patients,tally.fees));}
            let (own,others)=(tally.dressed_own.iter().map(|count|u32::from(*count)).sum::<u32>(),tally.dressed_others.iter().map(|count|u32::from(*count)).sum::<u32>());
            if own+others>0 {tended.push(format!("{own} wounds of their own dressed and {others} of other people's"));}
            if tally.staunched>0 {tended.push(format!("{} bleeds stopped",tally.staunched));}
            if tally.cured>0 {tended.push(format!("{} infections ended",tally.cured));}
            if tally.limbs_taken>0 {tended.push(format!("{} limbs taken off",tally.limbs_taken));}
            if tally.infections>0 {tended.push(format!("{} wounds of their own gone bad",tally.infections));}
            if tally.paid+tally.paid_town>0 {tended.push(format!("{} col paid to be tended",tally.paid+tally.paid_town));}
            if tally.forage_minutes>0 {tended.push(format!("{} of {}, {} things found{}",scales::duration(tally.forage_minutes),self.mention_as(Word::Foraging,"foraging"),tally.foraged,if tally.forage_finds>0 {format!(" and {} hidden ways",tally.forage_finds)} else {String::new()}));}
            if !tended.is_empty() {held_facts=held_facts.add(self.mention_as(Word::Dressing,"Medicine"),tended.join(" · "));}
        }
        let mut held=BTreeMap::<a2_base::ids::FactKindId,usize>::new();
        for belief in a2_analysis::knowledge::held(&saved.world,id) {*held.entry(belief.key.kind).or_default()+=1;}
        if !held.is_empty() {
            held_facts=held_facts.add(self.mention_as(Word::Belief,"Beliefs"),held.into_iter().map(|(kind,count)|format!("{} ×{count}",self.mention(Term::Fact(kind)))).collect::<Vec<_>>().join(" · "));
        }
        let life_line=self.life_line(player);
        format!("<p class=\"lede\">{}</p>{}{}",self.prose(&life_line),facts.html(""),held_facts.html("wide"))
    }
}
