//! The same greyscale nerve track on every page that shows a person's state.
use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::{escape,sheets::{Ctx,Ref}};
#[derive(Default)]
pub(super) struct History {pub changes:Vec<a2_sim::life::nerve::LedgerLine>,pub tests:Vec<(u32,u8,bool,u16)>}
pub(super) fn bar(stress:u16,label:&str)->String {
    let stress=stress.min(100);let width=u32::from(stress)*120/100;
    let mut out=format!("<span class=\"nerve-reading\"><svg class=\"nerve-bar\" viewBox=\"0 0 122 16\" role=\"img\" aria-label=\"{}: {stress}/100, five nerve levels\"><title>{}: {stress}/100</title><rect class=\"nerve-rail\" x=\"1\" y=\"2\" width=\"120\" height=\"12\" rx=\"3\"/>",escape(label),escape(label));
    for at in 0..5 {let x=at*24;let filled=width.saturating_sub(x).min(24);write!(out,"<rect class=\"nerve-segment\" data-level=\"{}\" x=\"{}\" y=\"3\" width=\"{filled}\" height=\"10\"/>",at+1,x+1).expect("string write");}
    out.push_str("<path class=\"nerve-divisions\" d=\"M25 3v10M49 3v10M73 3v10M97 3v10\"/></svg>");write!(out,"<span class=\"nerve-number\">{stress}/100</span></span>").expect("string write");out
}

impl Ctx<'_> {
    pub(super) fn person_nerve(&self,id:PlayerId,title:&str)->String {
        let player=&self.saved.world.players[id.index()];let course=&player.nerve.course;let content=&self.saved.content;
        let level=self.saved.world.nerve_level(id);let label=if level==0 {"calm"} else {&content.nerve.levels[usize::from(level)-1].title};
        let mut out=format!("<h3>{}</h3><div class=\"nerve-status\">{}<span class=\"nerve-level\">{} · level {level}</span></div>",escape(title),bar(player.nerve.stress,label),escape(label));
        if !course.marks.is_empty() {out.push_str("<ul class=\"nerve-marks\">");
            for mark in &course.marks {let entry=&content.nerve_entries[mark.entry.index()];let cause=&content.stress_causes[mark.cause.index()];write!(out,"<li data-level=\"{}\" data-held=\"{}\" title=\"Day {}: {} — {}\"><span class=\"mark-name\">{} <small>grade {}</small></span><span class=\"mark-origin\">Day {} · {}</span></li>",entry.level,entry.held,mark.day,escape(&cause.title),escape(&entry.title),escape(&content.traits[entry.mark.index()].title),mark.grade,mark.day,escape(&cause.title)).expect("string write");}
            out.push_str("</ul>");
        }
        let history=&self.nerve_histories()[id.index()];
        let lived=match player.life {a2_sim::Life::Alive=>self.saved.world.time.0,a2_sim::Life::Dead {at,..}=>at.0};
        let until=lived.max(history.changes.last().map_or(0,|line|line.minute)).max(1);
        out.push_str("<h4>Course over the run</h4><figure class=\"nerve-history\"><svg class=\"nerve-course\" viewBox=\"0 0 360 136\" role=\"img\" aria-label=\"Stress course over the run, with crossing tests\">");
        for threshold in &content.nerve.levels {write!(out,"<path class=\"nerve-grid\" d=\"M28 {}H348\"/>",112-threshold.at.min(100)).expect("string write");}
        out.push_str("<text class=\"chart-label\" x=\"20\" y=\"16\" text-anchor=\"end\">100</text><text class=\"chart-label\" x=\"20\" y=\"115\" text-anchor=\"end\">0</text><text class=\"chart-label\" x=\"28\" y=\"130\">Day 0</text>");
        write!(out,"<text class=\"chart-label\" x=\"348\" y=\"130\" text-anchor=\"end\">Day {}</text><path class=\"nerve-area\" d=\"M28 112",until/1440).expect("string write");
        for line in &history.changes {write!(out," H{} V{}",28+u64::from(line.minute)*320/u64::from(until),112-line.after.min(100)).expect("string write");}
        let final_y=112-history.changes.last().map_or(0,|line|line.after.min(100));
        write!(out," H348 V{final_y} L348 112Z\"/><path class=\"nerve-line\" d=\"M28 112").expect("string write");
        for line in &history.changes {write!(out," H{} V{}",28+u64::from(line.minute)*320/u64::from(until),112-line.after.min(100)).expect("string write");}
        out.push_str(" H348\"/>");
        for &(minute,level,held,stress) in &history.tests {let x=28+u64::from(minute)*320/u64::from(until);write!(out,"<circle class=\"nerve-test\" data-held=\"{held}\" cx=\"{x}\" cy=\"{}\" r=\"2.5\"><title>Day {}: {} at level {level}</title></circle>",112-stress.min(100),minute/1440,if held {"Held"} else {"Broke"}).expect("string write");}
        out.push_str("</svg><figcaption>Hollow marks: held. Filled marks: broke.</figcaption></figure><h4>Ten largest strains and reliefs</h4><ol class=\"nerve-changes\">");
        let mut lines:Vec<_>=history.changes.iter().collect();lines.sort_by_key(|line|(std::cmp::Reverse(line.change.unsigned_abs()),line.minute));
        for line in lines.iter().take(10) {let cause=line.cause.map_or("Relief",|cause|content.stress_causes[cause.index()].title.as_str());write!(out,"<li><span class=\"day\">Day {}</span><span>{}<small>{}/100 afterwards</small></span><strong data-relief=\"{}\">{:+}</strong></li>",line.minute/1440,escape(cause),line.after,line.change<0,line.change).expect("string write");}out.push_str("</ol>");out
    }
    fn nerve_histories(&self)->&Vec<History> {
        self.nerve.get_or_init(||{let content=&self.saved.content;let mut histories:Vec<_>=(0..self.saved.world.players.len()).map(|_|History::default()).collect();let mut previous=vec![0u16;histories.len()];
            for event in &self.saved.world.chronicle {let Some(&id)=event.actors.first() else {continue;};match content.runtime.chronicle_name(event.kind) {
                Some(a2_content::runtime::ChronicleName::NerveStrained|a2_content::runtime::ChronicleName::NerveEased)=>{let after=u16::try_from(event.value).expect("stress fits");let change=i16::try_from(i32::from(after)-i32::from(previous[id.index()])).expect("change fits");previous[id.index()]=after;histories[id.index()].changes.push(a2_sim::life::nerve::LedgerLine {minute:event.time.0,cause:event.second.map(|source|a2_base::ids::StressCauseId(u16::try_from(source).expect("source fits"))),change,after});},
                Some(kind@ (a2_content::runtime::ChronicleName::Broke|a2_content::runtime::ChronicleName::Held))=>{let entry=&content.nerve_entries[usize::try_from(event.value).expect("entry fits")];histories[id.index()].tests.push((event.time.0,entry.level,kind==a2_content::runtime::ChronicleName::Held,previous[id.index()]));},_=>{},
            }}histories})
    }

    pub(super) fn nerve_board(&self)->String {
        let mut people:Vec<_>=self.saved.world.players.iter().filter(|player|player.is_alive()).collect();people.sort_by_key(|player|(std::cmp::Reverse(player.nerve.stress),player.id));
        let mut out=String::from("<div class=\"field-grid nerve-board\"><article class=\"field\"><h3>Most worn</h3><p class=\"field-by\">The strain still carried at the close.</p><ol>");
        for (rank,player) in people.iter().take(5).enumerate() {write!(out,"<li><span class=\"field-rank\">{}</span><div class=\"field-person\">{}<small>{}</small></div></li>",rank+1,self.mention(Ref::Player(player.id)),bar(player.nerve.stress,"Nerve")).expect("string write");}
        out.push_str("</ol></article><article class=\"field\"><h3>Through all five levels</h3><p class=\"field-by\">The people whose strain reached the edge.</p><ol>");
        for (rank,player) in self.saved.world.players.iter().filter(|player|player.nerve.course.highest==5).take(10).enumerate() {write!(out,"<li><span class=\"field-rank\">{}</span><div class=\"field-person\">{}</div></li>",rank+1,self.mention(Ref::Player(player.id))).expect("string write");}
        out.push_str("</ol></article><article class=\"field\"><h3>Held under strain</h3><p class=\"field-by\">The crossings they came through without breaking.</p><ol>");
        for (rank,player) in self.saved.world.players.iter().filter(|player|player.nerve.course.holds.iter().any(|count|*count>0)).take(10).enumerate() {write!(out,"<li><span class=\"field-rank\">{}</span><div class=\"field-person\">{}<small>{} holds</small></div></li>",rank+1,self.mention(Ref::Player(player.id)),player.nerve.course.holds.iter().map(|count|u32::from(*count)).sum::<u32>()).expect("string write");}
        out.push_str("</ol></article></div>");out
    }
}
