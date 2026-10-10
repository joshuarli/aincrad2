use a2_analysis::{history,scales,told::Rule};
use a2_base::{fixed::mul_div,ids::PlayerId};
use a2_content::runtime::ScaleName;
use super::super::{grouped,codex::{Term,Word},sheets::{Ctx,Facts,Ref},works::plural};

impl Ctx<'_> {
    /// What takes a line to say of how they stand: a row each.
    pub(super) fn person_facts(&self,id:PlayerId)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let name=history::player_name(&saved.world,&saved.content,id);
        let read=|scale:ScaleName,value:i32,of:&str|self.reading(self.scale(scale).read(value),&format!("{name}{of}"));
        // Where they stand among everyone, then how the body and nerves stand.
        let standing=self.standings.players[id.index()];
        let mut held_facts=Facts::default().add(self.mention_as(Word::Rank,"Server rank"),format!("#{}",standing.rank)).add(self.mention_as(Word::Xp,"Total XP"),grouped(standing.xp));
        if let Some((_,karma))=self.renown_figures(id) {held_facts=held_facts.add(format!("Hidden {}",self.mention_as(Word::Karma,"karma")),karma);}
        // How the body and nerves stand is said of the living only, and in words: the figures are behind them.
        let known=a2_analysis::ties::acquaintances(&saved.world,id);
        if player.is_alive() {
            let said=|scale:ScaleName,value:i32|self.reading(self.scale(scale).read(value),&name);
            // `reveal` is what the bar says of itself to a reader who points at it: the figures behind the word.
            let bar=|kind:&str,share:i64,what:&str,reading:String,reveal:String|self.assets.render("reading-bar.html",minijinja::context! {kind,share,said=>what,reading=>super::super::assets::html(reading),reveal});
            let health=i32::try_from(mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max.max(1)))).expect("a share fits");
            let level=saved.world.nerve_level(id);
            held_facts=held_facts.add(self.mention_as(Word::Health,"Health"),bar("health",i64::from(health)/10,"Health",said(ScaleName::HealthBetweenFights,health),self.say_plain("facts-health",&[("{hp}",player.body.hp.to_string()),("{max}",player.body.hp_max.to_string())])))
                .add("Fatigue",bar("fatigue",i64::from(player.body.fatigue.min(1000))/10,"Fatigue",said(ScaleName::Fatigue,i32::from(player.body.fatigue)),self.say_plain("facts-fatigue",&[("{fatigue}",player.body.fatigue.to_string())])))
                // Stress is read on the track nerve is read on; the nerve level it has reached is behind the word.
                .add("Stress",bar("stress",i64::from(player.nerve.stress.min(100)),"Stress",said(ScaleName::Stress,i32::from(player.nerve.stress)),self.say_plain("facts-stress",&[("{stress}",player.nerve.stress.to_string()),("{level}",level.to_string())])));
        }
        held_facts=held_facts.add(if player.is_alive() {"Knows"} else {"Knew"},self.say_counted("sheet-players-known",known,&[]));
        let skills:Vec<String>=player.slots.iter().flatten().map(|skill|format!("{} {}",self.mention(Term::Skill(*skill)),read(ScaleName::SkillProficiency,player.proficiency.get(skill).map_or(0,|held|i32::from(held.get())),""))).collect();
        if !skills.is_empty() {held_facts=held_facts.add(self.mention_as(Word::SkillSlot,"Skills"),skills.join(" · "));}
        // What is being carried for now, with its grade where it has one and how long it still runs.
        if player.is_alive()&&!player.conditions.is_empty() {
            let carried:Vec<String>=player.conditions.iter().map(|held|{
                let def=&saved.content.conditions[held.kind.index()];
                self.meta(format!("{}{}",self.mention(Term::Condition(held.kind)),if def.graded {format!(" {}",scales::numeral(held.grade))} else {String::new()}),format!("({})",scales::time_left(held.until.0.saturating_sub(saved.world.time.0))))
            }).collect();
            held_facts=held_facts.add("Conditions",carried.join(" · "));
        }
        if !player.habits.is_empty() {
            held_facts=held_facts.add("Habits",player.habits.iter().map(|known|format!("{} {}",self.mention(Term::Habit(known.kind)),read(ScaleName::Habit,i32::from(known.level),&format!("'s {}",self.term_label(Term::Habit(known.kind)).to_lowercase())))).collect::<Vec<_>>().join(" · "));
        }
        // Of the three they know best, what they know. How they stand toward each is told with the people who mattered to them.
        if !player.relations.is_empty() {
            let mut best:Vec<&a2_sim::state::Relationship>=player.relations.iter().filter(|edge|edge.familiarity.get()>0&&(edge.seen.is_some()||edge.occupation.is_some()||edge.dead)).collect();
            best.sort_by_key(|edge|(std::cmp::Reverse(edge.friend),std::cmp::Reverse(edge.familiarity.get()),edge.to));
            if !best.is_empty() {
                held_facts=held_facts.add("Knows best",best.iter().take(3).map(|edge|{
                    let mut known=self.mention(Ref::Player(edge.to));
                    if let Some(career)=edge.occupation {known.push_str(&self.say_plain("facts-known-career",&[("{career}",self.mention(Term::Career(career)))]));}
                    if let Some(seen)=edge.seen {known.push_str(&self.say_plain("facts-known-seen",&[("{place}",self.mention(Ref::Location(seen.at))),("{day}",seen.time.day().to_string())]));}
                    if edge.dead {known.push_str(&self.say_plain("facts-known-dead",&[]));}
                    known
                }).collect::<Vec<_>>().join(&crate::report::presentation::line_break(self.assets)));
            }
        }
        // The map: where they have stood, and how many ways they have seen. None of it is a belief.
        let places:Vec<String>=player.map.places().map(|place|self.mention(Ref::Location(place))).collect();
        if !places.is_empty() {
            let (ways,barred)=(player.map.ways().count(),player.map.ways().filter(|way|player.map.shut(*way)).count());
            held_facts=held_facts.add("Map",self.say_counted("facts-map",ways,&[("{places}",places.join(" · ")),("{barred}",if barred>0 {self.say_plain("facts-map-barred",&[("{barred}",barred.to_string())])} else {String::new()})]));
        }
        if let Some(bridge)=&saved.battle.bridge {
            let body=saved.battle.species[bridge.player_species.index()].body;
            let hurts:Vec<String>=player.fighting.injuries.iter().map(|injury|{
                let part=self.mention(Rule::Part {body,part:a2_battle::PartId(injury.part)});
                let what=match injury.wound {Some(wound)=>self.say_plain("facts-injury-wound",&[("{wound}",self.mention(Rule::Wound(a2_battle::WoundId(wound)))),("{part}",part.clone())]),None=>self.say_plain("facts-injury-lost",&[("{part}",part.clone())])};
                // A wound whose skin is still broken says how it is dressed, and whether it has gone bad.
                let dressed=if injury.open(saved.world.time)||injury.infected {self.say_plain("facts-injury-dressed",&[("{dressing}",self.mention_as(Word::Dressing,a2_sim::life::medicine::dressing_word(injury.dressing)))])} else {String::new()};
                format!("{what}{dressed}{}",if injury.infected {self.say_plain("facts-injury-bad",&[("{bad}",self.mention_as(Word::Infection,&self.say_plain("facts-gone-bad",&[])))])} else {String::new()})
            }).collect();
            if !hurts.is_empty() {held_facts=held_facts.add(self.mention_as(Word::OldWounds,"Injuries"),hurts.join(" · "));}
            if saved.world.bleeding_out(player) {held_facts=held_facts.add(self.mention_as(Word::BleedingOut,"Bleeding out"),self.say_plain("facts-bleeding-out",&[]));}
            let tally=&player.medicine.tally;
            let mut tended=Vec::new();
            if let Some(at)=player.medicine.practice {tended.push(self.say_plain("facts-practice",&[("{practice}",self.mention_as(Word::PaidCare,"practice")),("{place}",self.mention(Ref::Location(at)))]));}
            if tally.patients>0 {tended.push(self.say_counted("facts-patients",tally.patients,&[("{fees}",grouped(u64::from(tally.fees)))]));}
            let (own,others)=(tally.dressed_own.iter().map(|count|u32::from(*count)).sum::<u32>(),tally.dressed_others.iter().map(|count|u32::from(*count)).sum::<u32>());
            if own+others>0 {tended.push(self.say_counted("facts-dressed",own,&[("{others}",others.to_string())]));}
            if tally.staunched>0 {tended.push(self.say_counted("facts-staunched",tally.staunched,&[]));}
            if tally.cured>0 {tended.push(self.say_counted("facts-cured",tally.cured,&[]));}
            if tally.limbs_taken>0 {tended.push(self.say_counted("facts-limbs",tally.limbs_taken,&[]));}
            if tally.infections>0 {tended.push(self.say_counted("facts-went-bad",tally.infections,&[]));}
            if tally.paid+tally.paid_town>0 {tended.push(self.say_plain("facts-paid",&[("{col}",grouped(u64::from(tally.paid+tally.paid_town)))]));}
            if tally.forage_minutes>0 {tended.push(self.say_plain("facts-forage",&[("{time}",scales::duration(tally.forage_minutes)),("{foraging}",self.mention_as(Word::Foraging,"foraging")),("{things}",self.say_counted("facts-things",tally.foraged,&[])),("{ways}",if tally.forage_finds>0 {self.say_counted("facts-forage-ways",tally.forage_finds,&[])} else {String::new()})]));}
            if !tended.is_empty() {held_facts=held_facts.add(self.mention_as(Word::Dressing,"Medicine"),tended.join(" · "));}
        }
        held_facts.html(self.assets,"wide")
    }
}
