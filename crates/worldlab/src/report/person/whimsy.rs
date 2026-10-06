//! The breadth and small discoveries a person actually lived through.
use std::fmt::Write;
use a2_base::ids::PlayerId;
use a2_sim::life::whimsy::First;
use super::super::{escape,sheets::{Ctx,Ref}};
impl Ctx<'_> {
    pub(super) fn person_whimsy(&self,id:PlayerId,title:&str)->String {
        let world=&self.saved.world;let content=&self.saved.content;let state=&world.players[id.index()].whimsy;
        if state.journal.is_empty() {return String::new();}
        let mut out=format!("<h3>{title}</h3><p>{} different firsts.</p>",state.journal.len());
        if !state.ways.is_empty() {
            out.push_str("<p>");
            for &(kind,level) in &state.ways {write!(out,"{} (level {level}) · ",escape(&content.traits[kind.index()].title)).expect("string write");}
            out.push_str("</p>");
        }
        out.push_str("<ol class=\"story\">");
        let mut firsts:Vec<_>=state.journal.iter().collect();firsts.sort_by_key(|row|(row.day,row.first));
        for row in firsts {
            let text=match row.first {
                First::Moment(id)=>{
                    let def=&content.moments[id.index()];let held=&world.moments[id.index()];
                    let name=held.name.as_ref().map_or_else(||escape(&def.title),|name|escape(name));
                    format!("{name} in {}. {}{}",self.mention(Ref::Location(def.location)),escape(&def.describe),held.first_finder.map_or(String::new(),|finder|format!(" First found by {}.",self.mention(Ref::Player(finder)))))
                },
                First::Keepsake(id)=>format!("Kept something from {}.",escape(&content.moments[id.index()].title)),
                First::Dish(id)=>format!("Tasted {}.",escape(&content.items[id.index()].name)),
                First::Fish(id)=>format!("Landed {}.",escape(&content.items[id.index()].name)),
                First::Plant(id)=>format!("Learned {} by gathering it.",escape(&content.items[id.index()].name)),
                First::Place(id)=>format!("Stood in {}.",self.mention(Ref::Location(id))),
                First::Song(id)=>format!("Heard {}.",escape(&content.moments[id.index()].title)),
            };
            write!(out,"<li><span class=\"day\">Day {}</span>{text}</li>",row.day).expect("string write");
        }
        out.push_str("</ol>");out
    }
}
