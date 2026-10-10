use a2_analysis::{history,scales,told::Rule};
use a2_base::{fixed::mul_div,ids::PlayerId};
use a2_content::runtime::ScaleName;
use a2_sim::state::Life;
use super::super::{grouped,codex::{Term,Word},sheets::{Ctx,Facts,Ref},works::plural};

impl Ctx<'_> {
    /// Who this is in a line, then the few figures a reader looks for first: where they
    /// stand, what they hold, what the world makes of them and whom they are with.
    pub(in super::super) fn person_figures(&self,id:PlayerId)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let standing=self.standings.players[id.index()];
        let col=|amount:u32|format!("{} {}",grouped(u64::from(amount)),self.mention(Word::Col));
        let mut facts=Facts::default().add(self.mention_as(Word::Rank,"Server rank"),format!("#{}",standing.rank)).add(self.mention_as(Word::Xp,"Total XP"),grouped(standing.xp));
        facts=match player.life {
            Life::Alive=>facts.add("Wallet",col(player.wallet)).add("Location",self.mention(Ref::Location(player.body.location))),
            Life::Dead {..}=>facts.add("Held",col(player.wallet)),
        };
        if let Some((fame,karma))=self.renown_figures(id) {facts=facts.add("Fame",fame).add(format!("Hidden {}",self.mention_as(Word::Karma,"karma")),karma);}
        // The band they are in, and beside it the way into every band they have been of.
        // A brief sheet names the band and leaves its history to the band's own sheet.
        let bands=if self.is_brief(id)||self.band_memberships(id).is_empty() {String::new()} else {format!(" ({})",self.mention_as(Ref::Bands(id),"history"))};
        match player.group {
            Some(member)=>facts=facts.add("Band",format!("{}{bands}",self.mention(Ref::Group(member.group)))),
            None if !bands.is_empty()=>facts=facts.add("Band",format!("none now{bands}")),
            None=>{},
        }
        self.assets.render("figures.html",minijinja::context! {lede=>super::super::assets::html(self.prose(&self.life_line(player))),figures=>facts.rows()})
    }

    /// What takes a line to say of how they stand: a row each.
    pub(super) fn person_facts(&self,id:PlayerId)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let name=history::player_name(&saved.world,&saved.content,id);
        let read=|scale:ScaleName,value:i32,of:&str|self.reading(self.scale(scale).read(value),&format!("{name}{of}"));
        let mut held_facts=Facts::default();
        // How the body and nerves stand is said of the living only, and in words: the figures are behind them.
        let known=a2_analysis::ties::acquaintances(&saved.world,id);
        if player.is_alive() {
            let said=|scale:ScaleName,value:i32|self.reading(self.scale(scale).read(value),&name);
            // `reveal` is what the bar says of itself to a reader who points at it: the figures behind the word.
            let bar=|kind:&str,share:i64,what:&str,reading:String,reveal:String|self.assets.render("reading-bar.html",minijinja::context! {kind,share,said=>what,reading=>super::super::assets::html(reading),reveal});
            let health=i32::try_from(mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max.max(1)))).expect("a share fits");
            let level=saved.world.nerve_level(id);
            held_facts=held_facts.add(self.mention_as(Word::Health,"Health"),bar("health",i64::from(health)/10,"Health",said(ScaleName::HealthBetweenFights,health),format!("Health {} of {} HP",player.body.hp,player.body.hp_max)))
                .add("Fatigue",bar("fatigue",i64::from(player.body.fatigue.min(1000))/10,"Fatigue",said(ScaleName::Fatigue,i32::from(player.body.fatigue)),format!("Fatigue {} of 1000",player.body.fatigue)))
                // Stress is read on the track nerve is read on; the nerve level it has reached is behind the word.
                .add("Stress",bar("stress",i64::from(player.nerve.stress.min(100)),"Stress",said(ScaleName::Stress,i32::from(player.nerve.stress)),format!("Stress {} of 100 · nerve level {level}",player.nerve.stress)));
        }
        held_facts=held_facts.add(if player.is_alive() {"Knows"} else {"Knew"},plural(i64::try_from(known).expect("acquaintances fit"),"player","players"));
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
                    if let Some(career)=edge.occupation {known.push_str(&format!(" · {}",self.mention(Term::Career(career))));}
                    if let Some(seen)=edge.seen {known.push_str(&format!(" · last seen in {} on day {}",self.mention(Ref::Location(seen.at)),seen.time.day()));}
                    if edge.dead {known.push_str(" · known to be dead");}
                    known
                }).collect::<Vec<_>>().join(&crate::report::presentation::line_break(self.assets)));
            }
        }
        // The map: where they have stood, and how many ways they have seen. None of it is a belief.
        let places:Vec<String>=player.map.places().map(|place|self.mention(Ref::Location(place))).collect();
        if !places.is_empty() {
            let (ways,barred)=(player.map.ways().count(),player.map.ways().filter(|way|player.map.shut(*way)).count());
            held_facts=held_facts.add("Map",format!("{} · {} known{}",places.join(" · "),plural(i64::try_from(ways).expect("ways fit"),"way","ways"),if barred>0 {format!(", {barred} barred when last seen")} else {String::new()}));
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
            if tally.patients>0 {tended.push(format!("{} seen for {} col",plural(i64::from(tally.patients),"patient","patients"),grouped(u64::from(tally.fees))));}
            let (own,others)=(tally.dressed_own.iter().map(|count|u32::from(*count)).sum::<u32>(),tally.dressed_others.iter().map(|count|u32::from(*count)).sum::<u32>());
            if own+others>0 {tended.push(format!("{} of their own dressed and {others} of other people's",plural(i64::from(own),"wound","wounds")));}
            if tally.staunched>0 {tended.push(format!("{} stopped",plural(i64::from(tally.staunched),"bleed","bleeds")));}
            if tally.cured>0 {tended.push(format!("{} ended",plural(i64::from(tally.cured),"infection","infections")));}
            if tally.limbs_taken>0 {tended.push(format!("{} taken off",plural(i64::from(tally.limbs_taken),"limb","limbs")));}
            if tally.infections>0 {tended.push(format!("{} of their own gone bad",plural(i64::from(tally.infections),"wound","wounds")));}
            if tally.paid+tally.paid_town>0 {tended.push(format!("{} col paid to be tended",grouped(u64::from(tally.paid+tally.paid_town))));}
            if tally.forage_minutes>0 {tended.push(format!("{} of {}, {} found{}",scales::duration(tally.forage_minutes),self.mention_as(Word::Foraging,"foraging"),plural(i64::from(tally.foraged),"thing","things"),if tally.forage_finds>0 {format!(" and {}",plural(i64::from(tally.forage_finds),"hidden way","hidden ways"))} else {String::new()}));}
            if !tended.is_empty() {held_facts=held_facts.add(self.mention_as(Word::Dressing,"Medicine"),tended.join(" · "));}
        }
        held_facts.html(self.assets,"wide")
    }
}
