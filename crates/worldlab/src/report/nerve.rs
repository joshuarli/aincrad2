//! The same greyscale nerve track on every page that shows a person's state.
use std::fmt::Write;
use a2_base::ids::PlayerId;
use super::{escape,works::plural,sheets::{Ctx,Ref}};
#[derive(Default)]
pub(super) struct History {pub changes:Vec<a2_sim::life::nerve::LedgerLine>,pub tests:Vec<(u32,u8,bool,u16)>}
/// How many of a person's changes of stress their sheet lists: the chart above them shows the rest.
const LARGEST:usize=5;
/// How many people a nerve card on the board of fields ranks.
const BOARD:usize=5;
/// Plot the stress course with eased cubic segments between its recorded values.
/// Thousandths of a viewBox unit keep nearby events distinct before drawing.
fn course_path(changes:&[a2_sim::life::nerve::LedgerLine],until:u32)->String {
    let mut points=Vec::with_capacity(changes.len()+2);points.push((28_000_u64,112_i32));
    for line in changes {
        let x=28_000+u64::from(line.minute)*320_000/u64::from(until);
        points.push((x,112-i32::from(line.after.min(100))));
    }
    let final_y=112-i32::from(changes.last().map_or(0,|line|line.after.min(100)));
    if points.last()!=Some(&(348_000,final_y)) {points.push((348_000,final_y));}
    let mut path=String::new();write!(path,"M28 112").expect("string write");
    for pair in points.windows(2) {
        let (x0,y0)=pair[0];let (x1,y1)=pair[1];let third=(x1-x0)/3;
        path.push_str(" C");write_x(&mut path,x0+third);write!(path," {y0} ").expect("string write");write_x(&mut path,x1-third);write!(path," {y1} ").expect("string write");write_x(&mut path,x1);write!(path," {y1}").expect("string write");
    }
    path
}
fn write_x(out:&mut String,x:u64) {write!(out,"{}.{:03}",x/1000,x%1000).expect("string write");}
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
        // A way of life a test left is one row however often it deepened: the grade it reached,
        // when and from what it first came, and every deepening behind the row for whoever hovers.
        let mut left:Vec<(a2_base::ids::TraitId,&a2_sim::life::nerve::MarkGrade,u8,String)>=Vec::new();
        for mark in &course.marks {
            let entry=&content.nerve_entries[mark.entry.index()];
            let said=format!("Day {}: {} — {}",mark.day,content.stress_causes[mark.cause.index()].title,entry.title);
            match left.iter_mut().find(|(kind,..)|*kind==entry.mark) {
                Some((_,_,grade,all))=>{*grade=(*grade).max(mark.grade);all.push_str("; ");all.push_str(&said);},
                None=>left.push((entry.mark,mark,mark.grade,said)),
            }
        }
        if !left.is_empty() {
            write!(out,"<details class=\"more\"><summary>Lasting marks ({})</summary><ul class=\"ledger nerve-marks\">",left.len()).expect("string write");
            for (kind,first,grade,all) in &left {
                let entry=&content.nerve_entries[first.entry.index()];
                write!(out,"<li data-level=\"{}\" data-held=\"{}\" title=\"{}\"><span>{} {}</span><small>day {} · {}</small></li>",entry.level,entry.held,escape(all),self.mention(super::codex::Term::Trait(*kind)),a2_analysis::scales::numeral(*grade),first.day,escape(&content.stress_causes[first.cause.index()].title.to_lowercase())).expect("string write");
            }
            out.push_str("</ul></details>");
        }
        let history=&self.nerve_histories()[id.index()];
        let lived=match player.life {a2_sim::Life::Alive=>self.saved.world.time.0,a2_sim::Life::Dead {at,..}=>at.0};
        let until=lived.max(history.changes.last().map_or(0,|line|line.minute)).max(1);
        out.push_str("<h4>Stress over time</h4><figure class=\"nerve-history\"><svg class=\"nerve-course\" viewBox=\"0 0 360 136\" role=\"img\" aria-label=\"Stress course over the run, with crossing tests\">");
        for threshold in &content.nerve.levels {write!(out,"<path class=\"nerve-grid\" d=\"M28 {}H348\"/>",112-threshold.at.min(100)).expect("string write");}
        out.push_str("<text class=\"chart-label\" x=\"20\" y=\"16\" text-anchor=\"end\">100</text><text class=\"chart-label\" x=\"20\" y=\"115\" text-anchor=\"end\">0</text><text class=\"chart-label\" x=\"28\" y=\"130\">Day 0</text>");
        write!(out,"<text class=\"chart-label\" x=\"348\" y=\"130\" text-anchor=\"end\">Day {}</text>",until/1440).expect("string write");
        let path=course_path(&history.changes,until);
        write!(out,"<path class=\"nerve-area\" d=\"{path} L348 112Z\"/><path class=\"nerve-line\" d=\"{path}\"/>").expect("string write");
        for &(minute,level,held,stress) in &history.tests {let x=28_000+u64::from(minute)*320_000/u64::from(until);write!(out,"<circle class=\"nerve-test\" data-held=\"{held}\" cx=\"").expect("string write");write_x(&mut out,x);write!(out,"\" cy=\"{}\" r=\"2.5\"><title>Day {}: {} at level {level}</title></circle>",112-stress.min(100),minute/1440,if held {"Held"} else {"Broke"}).expect("string write");}
        out.push_str("</svg><figcaption>Stress by day, ruled where each level begins. A hollow mark is a test held, a filled one a break.</figcaption></figure>");
        if history.changes.is_empty() {return out;}
        out.push_str("<h4>Biggest changes</h4><ol class=\"nerve-changes\">");
        let mut lines:Vec<_>=history.changes.iter().collect();lines.sort_by_key(|line|(std::cmp::Reverse(line.change.unsigned_abs()),line.minute));
        for line in lines.iter().take(LARGEST) {let cause=line.cause.map_or("Relief",|cause|content.stress_causes[cause.index()].title.as_str());write!(out,"<li><span class=\"day\">Day {}</span><span>{}<small>leaving {} of 100</small></span><strong data-valence=\"{}\">{:+}</strong></li>",line.minute/1440,escape(cause),line.after,if line.change<0 {"good"} else {"bad"},line.change).expect("string write");}out.push_str("</ol>");out
    }
    pub(super) fn nerve_histories(&self)->&Vec<History> {
        self.nerve.get_or_init(||{let content=&self.saved.content;let mut histories:Vec<_>=(0..self.saved.world.players.len()).map(|_|History::default()).collect();let mut previous=vec![0u16;histories.len()];
            for event in &self.saved.world.chronicle {let Some(&id)=event.actors.first() else {continue;};match content.runtime.chronicle_name(event.kind) {
                Some(a2_content::runtime::ChronicleName::NerveStrained|a2_content::runtime::ChronicleName::NerveEased)=>{let after=u16::try_from(event.value).expect("stress fits");let change=i16::try_from(i32::from(after)-i32::from(previous[id.index()])).expect("change fits");previous[id.index()]=after;histories[id.index()].changes.push(a2_sim::life::nerve::LedgerLine {minute:event.time.0,cause:event.second.map(|source|a2_base::ids::StressCauseId(u16::try_from(source).expect("source fits"))),change,after});},
                Some(kind@ (a2_content::runtime::ChronicleName::Broke|a2_content::runtime::ChronicleName::Held))=>{let entry=&content.nerve_entries[usize::try_from(event.value).expect("entry fits")];histories[id.index()].tests.push((event.time.0,entry.level,kind==a2_content::runtime::ChronicleName::Held,previous[id.index()]));},_=>{},
            }}histories})
    }

    /// Three more cards for the board of fields: who is most worn, who went to the edge, and who held most often.
    pub(super) fn nerve_board(&self)->String {
        let players=&self.saved.world.players;
        let mut people:Vec<_>=players.iter().filter(|player|player.is_alive()&&player.nerve.stress>0).collect();people.sort_by_key(|player|(std::cmp::Reverse(player.nerve.stress),player.id));
        let card=|title:&str,by:String,rows:Vec<(PlayerId,String)>|{
            if rows.is_empty() {return String::new();}
            let mut out=format!("<article class=\"field\"><h3>{title}</h3><p class=\"field-by\">{by}</p><ol>");
            for (rank,(id,note)) in rows.iter().enumerate() {write!(out,"<li><span class=\"field-rank\">{}</span><div class=\"field-person\">{}<small>{note}</small></div></li>",rank+1,self.mention(Ref::Player(*id))).expect("string write");}
            out.push_str("</ol></article>");out
        };
        let holds=|player:&a2_sim::state::Player|player.nerve.course.holds.iter().map(|count|u32::from(*count)).sum::<u32>();
        let mut held:Vec<_>=players.iter().filter(|player|holds(player)>0).collect();held.sort_by_key(|player|(std::cmp::Reverse(holds(player)),player.id));
        let mut edge:Vec<_>=players.iter().filter(|player|player.nerve.course.highest==5).collect();edge.sort_by_key(|player|(std::cmp::Reverse(player.nerve.course.marks.len()),player.id));
        let mut out=card("Most stressed","By the strain still carried.".into(),people.iter().take(BOARD).map(|player|{
            let course:Vec<i64>=self.nerve_histories()[player.id.index()].changes.iter().map(|line|i64::from(line.after.min(100))).collect();
            (player.id,format!("{}{}",bar(player.nerve.stress,"Nerve"),super::timeline::spark(&course,"Their stress over the run")))
        }).collect());
        out.push_str(&card("Held under strain",format!("By nerve tests come through unbroken. {}.",plural(i64::try_from(held.len()).expect("people fit"),"person","people")),held.iter().take(BOARD).map(|player|(player.id,plural(i64::from(holds(player)),"test held","tests held"))).collect()));
        out.push_str(&card("Reached the edge",format!("By the marks it left. {} reached the edge.",plural(i64::try_from(edge.len()).expect("people fit"),"person","people")),edge.iter().take(BOARD).map(|player|(player.id,plural(i64::try_from(player.nerve.course.marks.len()).expect("marks fit"),"lasting mark","lasting marks"))).collect()));
        out
    }
}
