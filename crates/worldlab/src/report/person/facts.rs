use a2_analysis::{history,scales,told::Rule};
use a2_base::{fixed::mul_div,ids::PlayerId};
use a2_battle::record::Condition;
use a2_content::runtime::ScaleName;
use minijinja::{context,Value};
use super::super::{assets::html,codex::{Term,Word},sheets::Ctx};

impl Ctx<'_> {
    /// How they stand: the gauges of the body, nerve and karma, then a row each of what they bear. Gauges are for what
    /// fills (health, fatigue, stress) or leans either side of nothing (karma); the words for them are the gauges' own
    /// tooltips. Someone who fell has no body to gauge, and only the karma they had.
    pub(super) fn person_facts(&self,id:PlayerId)->String {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);let player=&world.players[id.index()];
        let name=history::player_name(world,content,id);
        let alive=player.is_alive();
        let mut gauges:Vec<Value>=Vec::new();
        let read=|scale:ScaleName,value:i32|self.scale(scale).read(value).explain(name);
        if alive {
            let health=i32::try_from(mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max.max(1)))).expect("a share fits");
            let current=u64::from(player.body.hp);
            let maximum=u64::from(player.body.hp_max);
            gauges.push(context! {label=>"Health",figure=>format!("{} / {}",super::super::grouped(current),super::super::grouped(maximum)),kind=>"hp",share=>health,reveal=>read(ScaleName::HealthBetweenFights,health)});
            gauges.push(context! {label=>"Fatigue",figure=>format!("{} / 1000",player.body.fatigue),kind=>"fatigue",share=>i32::from(player.body.fatigue.min(1000)),reveal=>read(ScaleName::Fatigue,i32::from(player.body.fatigue))});
            gauges.push(context! {label=>"Stress",figure=>format!("{} / 100",player.nerve.stress),kind=>"stress",share=>i32::from(player.nerve.stress.min(100))*10,reveal=>read(ScaleName::Stress,i32::from(player.nerve.stress))});
        }
        // The course is the world's own reckoning, a killing's cost included, so what it ends on at the fall is their karma then, where the record lets the course be exact: else nothing is said.
        let limit=i32::from(content.renown.karma_limit);
        let karma=match player.life {
            a2_sim::state::Life::Alive=>Some(i32::from(player.renown.karma)),
            a2_sim::state::Life::Dead {at,..}=>self.karma_course_exact(id,at).then(||i32::from(self.karma_course(id,at).last().expect("a start").1)),
        };
        if let Some(karma)=karma.filter(|_|!content.deeds.is_empty()&&limit>0) {
            let at=mul_div(i64::from(karma+limit),1000,i64::from(2*limit)).clamp(0,1000);
            gauges.push(context! {label=>"Karma",figure=>format!("{karma:+}"),kind=>"karma",share=>at,reveal=>format!("Hidden karma: {karma:+}, on a scale from -{limit} to +{limit}")});
        }
        let mut rows:Vec<Value>=Vec::new();
        let mut row=|label:&str,value:String|rows.push(context! {label,value=>html(value)});
        // The marks nerve left on them when a test broke, each once.
        let mut marks:Vec<a2_base::ids::TraitId>=Vec::new();
        for event in self.events_led_by(id) {
            if content.runtime.chronicle_name(event.kind)!=Some(a2_content::runtime::ChronicleName::Broke) {continue;}
            let Some(entry)=usize::try_from(event.value).ok().and_then(|entry|content.nerve_entries.get(entry)) else {continue;};
            // A mark that is also a way of life they hold is named in their character, and not again here.
            let held=player.sheet.traits.iter().chain(&player.nerve.leisure.lifestyle).chain(&player.whimsy.ways).any(|(kind,_)|*kind==entry.mark);
            if !held&&!marks.contains(&entry.mark) {marks.push(entry.mark);}
        }
        if !marks.is_empty() {row("Marks",marks.iter().map(|way|self.mention_as(Term::Trait(*way),&self.term_label(Term::Trait(*way)).to_lowercase())).collect::<Vec<_>>().join(" · "));}
        let skills:Vec<String>=player.slots.iter().flatten().map(|skill|{
            let proficiency=self.scale(ScaleName::SkillProficiency).read(player.proficiency.get(skill).map_or(0,|held|i32::from(held.get())));
            format!("{} {}",self.mention_as(Term::Skill(*skill),&self.term_label(Term::Skill(*skill)).to_lowercase()),proficiency.rank().unwrap_or_else(||proficiency.word()))
        }).collect();
        if !skills.is_empty() {row("Skills",skills.join(" · "));}
        if alive&&!player.conditions.is_empty() {
            let carried:Vec<String>=player.conditions.iter().map(|held|{
                let def=&content.conditions[held.kind.index()];
                if def.graded {format!("{} {}",self.mention(Term::Condition(held.kind)),scales::numeral(held.grade))} else {self.mention(Term::Condition(held.kind))}
            }).collect();
            row("Conditions",carried.join(" · "));
        }
        if let Some(bridge)=&saved.battle.bridge {
            let body=saved.battle.species[bridge.player_species.index()].body;
            // A part is lost when it is gone or a made part stands in its place. Only then is a bare injury a loss: a part that is
            // hurt but whole is carried the same way, with no wound. A wound on a lost part is the loss and is not told again, and a
            // bare hurt on a part a wound is already telling is that wound.
            let lost=|injury:&a2_sim::bridge::Wounding|injury.condition==Condition::Gone||injury.prosthetic.is_some();
            let told_here=player.fighting.injuries.iter().filter(|injury|match injury.wound {
                Some(_)=>!lost(injury),
                None=>lost(injury)||!player.fighting.injuries.iter().any(|other|other.part==injury.part&&other.wound.is_some()),
            });
            let hurts:Vec<String>=told_here.map(|injury|{
                let part=self.mention(Rule::Part {body,part:a2_battle::PartId(injury.part)});
                let what=match (injury.wound,lost(injury),injury.condition) {
                    (Some(wound),..)=>self.say_plain("facts-injury-wound",&[("{wound}",self.mention(Rule::Wound(a2_battle::WoundId(wound)))),("{part}",part.clone())]),
                    (None,true,_)=>self.say_plain("facts-injury-lost",&[("{part}",part.clone())]),
                    (None,false,Condition::Crippled)=>self.say_plain("facts-injury-crippled",&[("{part}",part.clone())]),
                    (None,false,_)=>self.say_plain("facts-injury-hurt",&[("{part}",part.clone())]),
                };
                // A wound whose skin is still broken says how it is dressed, and whether it has gone bad.
                let dressed=if injury.open(world.time)||injury.infected {self.say_plain("facts-injury-dressed",&[("{dressing}",self.mention_as(Word::Dressing,a2_sim::life::medicine::dressing_word(injury.dressing)))])} else {String::new()};
                format!("{what}{dressed}{}",if injury.infected {self.say_plain("facts-injury-bad",&[("{bad}",self.mention_as(Word::Infection,&self.say_plain("facts-gone-bad",&[])))])} else {String::new()})
            }).collect();
            // Two hurts of one kind on one part read alike, so the row says them once and how many.
            let mut folded:Vec<(String,usize)>=Vec::new();
            for hurt in hurts {match folded.iter_mut().find(|(seen,_)|*seen==hurt) {Some((_,times))=>*times+=1,None=>folded.push((hurt,1))}}
            if !folded.is_empty() {row("Injuries",folded.into_iter().map(|(hurt,times)|if times>1 {format!("{hurt} ×{times}")} else {hurt}).collect::<Vec<_>>().join(" · "));}
            if alive&&world.bleeding_out(player) {row("Bleeding out",self.say_plain("facts-bleeding-out",&[]));}
        }
        self.assets.render("reading-bar.html",context! {gauges,rows})
    }
}
