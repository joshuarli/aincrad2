//! A persistent company's roster, holdings, and recorded changes.
use std::fmt::Write;
use a2_base::ids::{GroupId,PlayerId};
use a2_protocol::{Good,GroupLoot};
use super::{escape,sheets::{Ctx,Entry,Facts,Ref}};
pub(super) const TITLE:&str="Bands and guilds";
impl Ctx<'_> {
    fn band_histories(&self)->&[a2_analysis::guilds::GroupHistory] {self.bands.get_or_init(||a2_analysis::guilds::histories(&self.saved.world))}
    fn band_goods(&self,good:&Good)->String {
        match good {
            Good::Item {item}=>self.mention(Ref::Gear(*item)),
            Good::Items {kind,qty}|Good::Graded {kind,qty,..}=>format!("{qty} × {}",self.mention(Ref::Kind(*kind))),
            Good::Stock {stock,amount}=>format!("{amount} {}",stock.name()),
            Good::Parts {part,qty}=>format!("{qty} {}",part.name()),
            Good::Col {..}|Good::Fact {..}=>unreachable!("company stores contain physical goods"),
        }
    }
    pub(super) fn bands_section(&self,anchor:&str)->String {
        if self.saved.world.groups.is_empty(){return String::new();}
        let mut out=format!("<section id=\"{anchor}\" class=\"works\"><h2>{TITLE}</h2><ul class=\"worklist\">");
        for group in &self.saved.world.groups {
            write!(out,"<li><span class=\"day\">Day {}</span><span>{}<small>{} members{}</small></span><span class=\"number\">{} col</span></li>",group.founded.day(),self.mention(Ref::Group(group.id)),group.members.len(),group.dissolved.map_or(String::new(),|at|format!(" · ended day {}",at.day())),group.purse).expect("string write");
        }
        out.push_str("</ul></section>");out
    }
    pub(super) fn bands_of(&self,who:PlayerId)->String {
        let histories=self.band_histories();
        let groups:Vec<_>=histories.iter().filter(|history|history.events.iter().any(|event|self.saved.world.chronicle[event.index()].actors.contains(&who))).collect();
        if groups.is_empty(){return String::new();}
        let mut out=String::from("<h3>Their company</h3><ul>");
        for history in groups {write!(out,"<li>{}{}</li>",self.mention(Ref::Group(history.group)),if self.saved.world.players[who.index()].group.is_some_and(|member|member.group==history.group){" · member"}else{" · formerly"}).expect("string write");}
        out.push_str("</ul>");out
    }
    pub(super) fn band_sheet(&self,id:GroupId)->Entry {
        let group=&self.saved.world.groups[id.index()];
        let roster=group.members.iter().map(|member|format!("{}{}",self.mention(Ref::Player(*member)),if group.leader==Some(*member){" · leader"}else{""})).collect::<Vec<_>>().join(", ");
        let facts=Facts::default().add("Founded",format!("day {}",group.founded.day())).add("Members",roster)
            .add("Purse",format!("{} col",group.purse)).add("Dues",format!("{} tenths of weekly earnings",group.dues))
            .add("Loot",match group.loot {GroupLoot::ByTurn=>"by turn",GroupLoot::ByClaim=>"by claim",GroupLoot::ToTheStore=>"to the store"})
            .add("Store",self.mention(Ref::Location(group.address))).add("Ended",group.dissolved.map_or_else(||"still together".into(),|at|format!("day {}",at.day())));
        let mut body=facts.html("");body.push_str("<h3>In the store</h3><ul>");
        for lot in &group.store {write!(body,"<li>{} · put there by {}</li>",self.band_goods(&lot.good),self.mention(Ref::Player(lot.by))).expect("string write");}
        body.push_str("</ul><h3>History</h3><ol class=\"story\">");
        let history=&self.band_histories()[id.index()];
        for event in &history.events {let event=&self.saved.world.chronicle[event.index()];write!(body,"<li><span class=\"day\">Day {}</span>{}</li>",event.time.day(),self.told_event(event)).expect("string write");}
        body.push_str("</ol>");
        Entry {kind:"group",eyebrow:"Band".into(),title:self.label(Ref::Group(id)),tip:escape(&format!("{} members, {} col in the purse",group.members.len(),group.purse)),body,attrs:String::new()}
    }
}
