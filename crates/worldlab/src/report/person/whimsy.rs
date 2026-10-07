//! The breadth and small discoveries a person actually lived through.
use std::fmt::Write;
use a2_base::ids::PlayerId;
use a2_sim::life::whimsy::First;
use super::super::{escape,sheets::{Ctx,Facts,Ref}};
impl Ctx<'_> {
    pub(super) fn person_whimsy(&self,id_of:PlayerId,title:&str)->String {
        let world=&self.saved.world;let content=&self.saved.content;let state=&world.players[id_of.index()].whimsy;
        let mut out=String::new();
        let mut firsts:Vec<_>=state.journal.iter().collect();firsts.sort_by_key(|row|(row.day,row.first));
        // A discovery is told whole; every other first is a name among its kind.
        let mut moments=String::new();
        let mut kinds:[(&str,Vec<String>);2]=[("Heard",vec![]),("Kept from",vec![])];
        for row in firsts {
            match row.first {
                First::Moment(id)=>{
                    let def=&content.moments[id.index()];let held=&world.moments[id.index()];
                    let name=held.name.as_ref().map_or_else(||escape(&def.title),|name|escape(name));
                    write!(moments,"<li><span class=\"day\">Day {}</span>{name} in {}. {}{}</li>",row.day,self.mention(Ref::Location(def.location)),escape(&def.describe),held.first_finder.filter(|finder|*finder!=id_of).map_or(String::new(),|finder|format!(" First found by {}.",self.mention(Ref::Player(finder))))).expect("string write");
                },
                // What was first eaten, caught and gathered is told with how they lived; a place first stood in is on their lifeline.
                First::Place(_)|First::Dish(_)|First::Fish(_)|First::Plant(_)=>{},
                First::Song(id)=>kinds[0].1.push(escape(&content.moments[id.index()].title)),
                First::Keepsake(id)=>kinds[1].1.push(escape(&content.moments[id.index()].title)),
            }
        }
        if !moments.is_empty() {write!(out,"<ol class=\"story\">{moments}</ol>").expect("string write");}
        let mut rows=Facts::default();
        for (label,names) in kinds {if !names.is_empty() {rows=rows.add(format!("{label} ({})",names.len()),names.join(" · "));}}
        let rows=rows.html(self.assets,"wide");
        if rows.contains("<dt>") {out.push_str(&rows);}
        // A journal of nothing but meals, catches and places has nothing left to say here.
        if out.is_empty() {out} else {format!("<h3>{title}</h3>{out}")}
    }
}
