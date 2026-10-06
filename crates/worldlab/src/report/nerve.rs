//! The same greyscale nerve track on every page that shows a person's state.
use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::{escape,sheets::{Ctx,Ref}};
#[derive(Default)]
pub(super) struct History {pub changes:Vec<a2_sim::life::nerve::LedgerLine>,pub tests:Vec<(u32,u8,bool,u16)>}
pub(super) fn bar(stress:u16,label:&str)->String {
    let stress=stress.min(100);let width=u32::from(stress)*120/100;
    let mut out=format!("<span class=\"nerve-reading\"><svg class=\"nerve-bar\" viewBox=\"0 0 122 16\" width=\"122\" height=\"16\" role=\"img\" aria-label=\"{}: {stress}/100, five nerve levels\"><title>{}: {stress}/100</title><rect x=\"1\" y=\"1\" width=\"120\" height=\"14\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"0.5\"/>",escape(label),escape(label));
    for (at,shade) in ["#ddd","#aaa","#777","#444","#000"].iter().enumerate() {let x=at as u32*24;let filled=width.saturating_sub(x).min(24);write!(out,"<rect x=\"{}\" y=\"1\" width=\"{filled}\" height=\"14\" fill=\"{shade}\"/>",x+1).expect("string write");}
    out.push_str("<path d=\"M25 1v14M49 1v14M73 1v14M97 1v14\" stroke=\"currentColor\" stroke-width=\"0.5\"/></svg>");write!(out,"<span>{stress}/100</span></span>").expect("string write");out
}

impl Ctx<'_> {
    pub(super) fn person_nerve(&self,id:PlayerId,title:&str)->String {
        let player=&self.saved.world.players[id.index()];let course=&player.nerve.course;let content=&self.saved.content;
        let level=self.saved.world.nerve_level(id);let label=if level==0 {"calm"} else {&content.nerve.levels[usize::from(level)-1].title};
        let mut out=format!("<h3>{title}</h3>{} <span>{} · level {level}</span><ul class=\"nerve-marks\">",bar(player.nerve.stress,label),escape(label));
        for mark in &course.marks {let entry=&content.nerve_entries[mark.entry.index()];let cause=&content.stress_causes[mark.cause.index()];write!(out,"<li style=\"grid-column:{}\" title=\"Day {}: {} — {}\">{} {} {} · day {}</li>",entry.level,mark.day,escape(&cause.title),escape(&entry.title),if entry.held {"□"} else {"▪"},escape(&content.traits[entry.mark.index()].title),mark.grade,mark.day).expect("string write");}
        let history=&self.nerve_histories()[id.index()];let until=history.changes.last().map_or(1,|line|line.minute.max(1));
        out.push_str("</ul><h4>Course over the run</h4><svg class=\"nerve-course\" viewBox=\"0 0 320 100\" role=\"img\" aria-label=\"Stress course over the run, with crossing tests\"><path fill=\"#999\" fill-opacity=\"0.35\" stroke=\"currentColor\" stroke-width=\"0.5\" d=\"M0 100");
        for line in &history.changes {write!(out," L{} {}",u64::from(line.minute)*320/u64::from(until),100-line.after.min(100)).expect("string write");}out.push_str(" L320 100Z\"/>");
        for &(minute,level,held,stress) in &history.tests {let x=u64::from(minute)*320/u64::from(until);write!(out,"<rect x=\"{x}\" y=\"{}\" width=\"3\" height=\"3\" fill=\"{}\" stroke=\"currentColor\"><title>{} at level {level}</title></rect>",100-stress.min(100),if held {"none"} else {"currentColor"},if held {"Held"} else {"Broke"}).expect("string write");}out.push_str("</svg><h4>Ten largest strains and reliefs</h4><ol>");
        let mut lines:Vec<_>=history.changes.iter().collect();lines.sort_by_key(|line|(std::cmp::Reverse(line.change.unsigned_abs()),line.minute));
        for line in lines.iter().take(10) {let cause=line.cause.map_or("Relief",|cause|content.stress_causes[cause.index()].title.as_str());write!(out,"<li>Day {} · {} {:+} · {}/100</li>",line.minute/1440,escape(cause),line.change,line.after).expect("string write");}out.push_str("</ol>");out
    }
    fn nerve_histories(&self)->&Vec<History> {
        self.nerve.get_or_init(||{let content=&self.saved.content;let mut histories:Vec<_>=(0..self.saved.world.players.len()).map(|_|History::default()).collect();let mut previous=vec![0u16;histories.len()];
            for event in &self.saved.world.chronicle {let Some(&id)=event.actors.first() else {continue;};match content.runtime.chronicle_name(event.kind) {
                Some(a2_content::runtime::ChronicleName::NerveStrained|a2_content::runtime::ChronicleName::NerveEased)=>{let after=u16::try_from(event.value).expect("stress fits");let change=i16::try_from(i32::from(after)-i32::from(previous[id.index()])).expect("change fits");previous[id.index()]=after;histories[id.index()].changes.push(a2_sim::life::nerve::LedgerLine {minute:event.time.0,cause:event.second.map(|source|a2_base::ids::StressCauseId(u16::try_from(source).expect("source fits"))),change,after});},
                Some(kind@ (a2_content::runtime::ChronicleName::Broke|a2_content::runtime::ChronicleName::Held))=>{let entry=&content.nerve_entries[usize::try_from(event.value).expect("entry fits")];histories[id.index()].tests.push((event.time.0,entry.level,kind==a2_content::runtime::ChronicleName::Held,previous[id.index()]));},_=>{},
            }}histories})
    }

    pub(super) fn nerve_board(&self)->String {
        let mut people:Vec<_>=self.saved.world.players.iter().filter(|player|player.is_alive()).collect();people.sort_by_key(|player|(std::cmp::Reverse(player.nerve.stress),player.id));let mut out=String::from("<h3>Most worn</h3><ol>");
        for player in people.iter().take(5) {write!(out,"<li>{} {}</li>",self.mention(Ref::Player(player.id)),bar(player.nerve.stress,"Nerve")).expect("string write");}out.push_str("</ol><h3>Through all five levels</h3><ul>");
        for player in self.saved.world.players.iter().filter(|player|player.nerve.course.highest==5).take(10) {write!(out,"<li>{}</li>",self.mention(Ref::Player(player.id))).expect("string write");}out.push_str("</ul><h3>Held under strain</h3><ul>");
        for player in self.saved.world.players.iter().filter(|player|player.nerve.course.holds.iter().any(|count|*count>0)).take(10) {write!(out,"<li>{} · {} holds</li>",self.mention(Ref::Player(player.id)),player.nerve.course.holds.iter().map(|count|u32::from(*count)).sum::<u32>()).expect("string write");}out.push_str("</ul>");out
    }
}
