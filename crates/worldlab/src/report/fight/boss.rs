//! Who came for a boss: each march that mustered against it, set on the days of the run, then the attempts no
//! march was behind. A boss few came for gets a lane for each march; one many came for gets one strip of days
//! and the rows that settled it.
use minijinja::{context,Value};
use a2_analysis::ties::{RaidCompany,RaidOutcome};
use a2_base::ids::{BossId,PlayerId};
use super::super::{assets::html,escape,livelihood,sheets::{Ctx,Entry,Ref},skeleton::{Row,MAX_ROWS}};

/// The days of the run a strip is ruled in, and the ticks along it: about six, on a round number of days.
fn ticks(days:u32)->Vec<u32> {
    let step=[1,2,5,10,15,20,25,30,50,100].into_iter().find(|step|step*6>=days).unwrap_or(100);
    (0..=days/step).map(|tick|tick*step).collect()
}

/// What a boss is called where the full name would crowd a line: its name before the title it is given.
fn short_name(name:&str)->&str {
    let lower=name.to_lowercase();
    lower.find(" the ").map_or(name,|at|&name[..at])
}

/// How a march ended, in the words of the strip and of its row.
fn ending(outcome:RaidOutcome)->&'static str {
    match outcome {
        RaidOutcome::Cleared(_)=>"took it",
        RaidOutcome::Repelled(_)=>"turned back",
        RaidOutcome::BrokeUp=>"broke up",
        RaidOutcome::Mustered=>"mustered",
    }
}
/// The day a march ended it, where it went in; none for one that broke up without going in.
fn went_in(outcome:RaidOutcome)->Option<u32> {
    match outcome {RaidOutcome::Cleared(at)|RaidOutcome::Repelled(at)=>Some(at.day()),_=>None}
}

/// What the section of a boss's marches says.
pub(in crate::report) struct Marches {
    pub(in crate::report) html:String,
    /// The marches are drawn a lane each, where the strip already says who struck the last blow and what the prize
    /// came to; so the row of the prize's new owner is not said again.
    pub(in crate::report) lanes:bool,
}

impl Ctx<'_> {
    /// Everyone who came for `boss`: each march that mustered, then the attempts no march was behind.
    pub(in crate::report) fn boss_marches(&self,boss:BossId)->Marches {
        let saved=self.saved;let world=&saved.world;
        let mut companies:Vec<&RaidCompany>=self.groups().raids.iter().filter(|company|company.boss==boss).collect();
        companies.sort_by_key(|company|(company.formed,company.raid));
        let attempts:Vec<_>=world.fights.iter().filter(|fight|fight.boss==Some(boss)&&!companies.iter().any(|company|Some(company.raid)==fight.raid)).collect();
        // Whoever else went in with the march that took it, with its caller, where the run kept the outing.
        let with=|company:&RaidCompany|{
            let mut others:Vec<PlayerId>=Vec::new();
            if matches!(company.outcome,RaidOutcome::Cleared(_)) {
                for outing in world.expeditions_of_raid(company.raid) {
                    for member in &outing.members {if *member!=company.leader&&!others.contains(member) {others.push(*member);}}
                }
            }
            others
        };
        let names=|people:&[PlayerId]|people.iter().map(|person|self.mention(Ref::Player(*person))).collect::<Vec<_>>();
        let said=|names:Vec<String>|match names.as_slice() {
            []=>String::new(),
            [only]=>only.clone(),
            [rest@..,last]=>format!("{} and {last}",rest.join(", ")),
        };
        let fell=world.bosses[boss.index()].fallen.map(|(at,_)|at.day());
        let days=world.time.day().max(1);
        let lanes=companies.len()+attempts.len()<=MAX_ROWS;
        let html_of=if lanes {
            let mut rows:Vec<Value>=Vec::new();
            for (at,company) in companies.iter().enumerate() {
                let took=matches!(company.outcome,RaidOutcome::Cleared(_));
                let went=went_in(company.outcome);
                let day=went.unwrap_or(company.formed.day());
                let others=with(company);
                let label=self.mention_as(Ref::Raid(company.raid),&livelihood::ordinal(&world.telling,at+1));
                let ending_said=if took {format!("<span class=\"good\">{}</span>",ending(company.outcome))} else {ending(company.outcome).to_owned()};
                rows.push(context! {
                    label=>html(if took {format!("<strong>{label}</strong>")} else {label}),
                    mustered=>company.formed.day(),went,day,left=>day*100>days*60,
                    said=>html(format!("{}<span class=\"detail\">{} mustered · {ending_said}</span>",self.mention(Ref::Player(company.leader)),company.mustered.len())),
                    with=>(!others.is_empty()).then(||html(format!("with {}",said(names(&others[..others.len().min(3)]))))),
                });
            }
            // An attempt no march was behind is a lane too, by the fight it was.
            for fight in &attempts {
                let day=fight.time.day();
                rows.push(context! {
                    label=>html(self.mention_as(Ref::Fight(fight.id),"fight")),mustered=>day,went=>Some(day),day,left=>day*100>days*60,
                    said=>html(format!("{}<span class=\"detail\">{}</span>",said(names(&fight.players[..fight.players.len().min(3)])),super::result_name(fight.result).0.to_lowercase())),
                    with=>Value::from(()),
                });
            }
            self.assets.render("boss-marches.html",context! {
                lanes=>true,rows,days,ticks=>ticks(days),fell=>fell.map(|day|context! {day,said=>format!("{} fell · day {day}",short_name(&saved.content.bosses[boss.index()].name))}),
            })
        } else {
            self.boss_strip_and_rows(boss,&companies,&attempts,days)
        };
        Marches {html:html_of,lanes}
    }

    pub(in crate::report) fn boss_marches_sheet(&self,boss:BossId)->Entry {
        let world=&self.saved.world;
        let mut companies:Vec<&RaidCompany>=self.groups().raids.iter().filter(|company|company.boss==boss).collect();
        companies.sort_by_key(|company|(company.formed,company.raid));
        let mut rows:Vec<(u32,Value)>=companies.iter().map(|company|{
            let (when,ending)=match company.outcome {
                RaidOutcome::Cleared(at)|RaidOutcome::Repelled(at)=>(format!("formed day {} · went in day {}",company.formed.day(),at.day()),ending(company.outcome)),
                outcome=>(format!("formed day {}",company.formed.day()),ending(outcome)),
            };
            (company.formed.0,context! {name=>html(self.mention(Ref::Raid(company.raid))),detail=>format!("{when} · {} mustered · {ending}",company.mustered.len())})
        }).collect();
        for fight in world.fights.iter().filter(|fight|fight.boss==Some(boss)&&!companies.iter().any(|company|Some(company.raid)==fight.raid)) {
            rows.push((fight.time.0,context! {name=>html(self.mention(Ref::Fight(fight.id))),detail=>format!("day {} · {}",fight.time.day(),super::result_name(fight.result).0.to_lowercase())}));
        }
        rows.sort_by_key(|(time,_)|*time);
        let total=rows.len();
        let body=self.assets.render("boss-march-list.html",context! {
            boss=>html(self.mention(Ref::Boss(boss))),rows=>rows.into_iter().map(|(_,row)|row).collect::<Vec<_>>(),
        });
        let title=format!("Marches on {}",self.label(Ref::Boss(boss)));
        Entry {kind:"group",eyebrow:"Boss marches".into(),tip:super::super::works::plural(i64::try_from(total).expect("march and attempt count fits"),"march and attempt","marches and attempts"),title,body,attrs:String::new()}
    }

    /// Many came: one strip of days with a ring for each march that mustered and a diamond for the one that took it,
    /// then the first few marches and the last, each a row, and a line for what was left out.
    fn boss_strip_and_rows(&self,boss:BossId,companies:&[&RaidCompany],attempts:&[&a2_sim::bridge::FightRecord],days:u32)->String {
        let saved=self.saved;let world=&saved.world;
        let ordinal=|nth:usize|if (1..=10).contains(&nth) {self.say_plain(&format!("ordinal-{nth}"),&[])} else {livelihood::ordinal(&world.telling,nth)};
        let mut marks:Vec<Value>=Vec::new();
        // One word under the rings for how those marches ended, where they are many of one ending.
        let mut endings:Vec<(&'static str,u32,usize)>=Vec::new();
        let mut rows:Vec<Row>=Vec::new();
        let mut note=None;
        for (at,company) in companies.iter().enumerate() {
            let took=matches!(company.outcome,RaidOutcome::Cleared(_));
            let day=went_in(company.outcome).unwrap_or(company.formed.day());
            marks.push(context! {day,took});
            if took {
                note=Some((day,format!("The {} march took it",ordinal(at+1))));
            } else {
                let word=ending(company.outcome);
                match endings.iter_mut().find(|(known,..)|*known==word) {Some(entry)=>entry.2+=1,None=>endings.push((word,day,1))}
            }
            let name=self.mention_as(Ref::Raid(company.raid),&format!("The {} march",ordinal(at+1)));
            let mut others:Vec<PlayerId>=Vec::new();
            if took {
                for outing in world.expeditions_of_raid(company.raid) {
                    for member in &outing.members {if *member!=company.leader&&!others.contains(member) {others.push(*member);}}
                }
            }
            let caller=self.mention(Ref::Player(company.leader));
            let detail=if others.is_empty() {format!(" {caller}")} else {
                let people=others.iter().take(3).map(|member|self.mention(Ref::Player(*member))).collect::<Vec<_>>();
                let joined=match people.as_slice() {[only]=>only.clone(),[rest@..,last]=>format!("{} and {last}",rest.join(", ")),[]=>String::new()};
                format!(" {caller}; {joined} went in")
            };
            let value=if took {format!("<span class=\"detail\"><span class=\"accent\">Day\u{a0}{day} · {}</span></span>",ending(company.outcome))} else {format!("<span class=\"detail\">Day\u{a0}{day} · {}</span>",ending(company.outcome))};
            rows.push(Row::Plain {name,detail,value});
        }
        for fight in attempts {
            let who=fight.players.iter().take(3).map(|player|self.mention(Ref::Player(*player))).collect::<Vec<_>>().join(", ");
            rows.push(Row::Plain {name:self.mention(Ref::Fight(fight.id)),detail:format!(" {who}"),value:format!("<span class=\"detail\">Day\u{a0}{} · {}</span>",fight.time.day(),super::result_name(fight.result).0.to_lowercase())});
        }
        // The last of the five stands for the end of it, so a long list keeps what settled it.
        let more=rows.len().saturating_sub(MAX_ROWS);
        if more>0 {rows.drain(MAX_ROWS-1..rows.len()-1);}
        let mut list=super::super::skeleton::rows(self.assets,rows,|_|unreachable!("the visible boss rows fit"));
        if more>0 {
            let key=self.key(Ref::BossMarches(boss));
            list.push_str(&format!("<a class=\"more\" data-ref=\"{key}\" data-kind=\"group\">{}</a>",escape(&format!("and {more} more marches before it"))));
        }
        let said:Vec<Value>=endings.into_iter().map(|(word,day,count)|{
            let cap=super::super::works::capital(word);
            context! {day,said=>match count {1=>cap,2=>format!("{cap}, twice"),_=>format!("{cap}, {} times",a2_battle_text::sheet::count_word(count))},left=>day*100>days*40}
        }).collect();
        self.assets.render("boss-marches.html",context! {
            lanes=>false,marks,said,took=>note.map(|(day,said)|context! {day,said,left=>day*100>days*85}),
            days,ticks=>ticks(days),rows=>html(list),
        })
    }
}
