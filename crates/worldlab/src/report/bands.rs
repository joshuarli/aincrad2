//! A persistent company's roster, holdings, and recorded changes.
use std::fmt::Write;
use a2_base::ids::{GroupId,PlayerId};
use a2_protocol::{Good,GroupLoot};
use super::{escape,grouped,works::plural,sheets::{Ctx,Entry,Facts,Ref}};
pub(super) const TITLE:&str="Bands and guilds";
/// How many companies the panel gives a card, and how many members a card names.
const SHOWN:usize=12;
const ROSTER:usize=6;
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
    /// The companies still together, the largest first, each with who is in it and what
    /// its purse holds. Those that ended or dwindled to one are named in a line under them.
    pub(super) fn bands_section(&self,anchor:&str)->String {
        let groups=&self.saved.world.groups;
        if groups.is_empty(){return String::new();}
        let (mut together,mut gone):(Vec<_>,Vec<_>)=groups.iter().partition(|group|group.dissolved.is_none()&&group.members.len()>1);
        together.sort_by_key(|group|(std::cmp::Reverse(group.members.len()),std::cmp::Reverse(group.purse),group.id));
        gone.extend(together.split_off(together.len().min(SHOWN)));
        let mut out=format!("<section id=\"{anchor}\"><p class=\"label\">Who stood together</p><h2>{TITLE}</h2><p class=\"note\">{} founded; {} still together with more than one member {}.</p>",plural(i64::try_from(groups.len()).expect("groups fit"),"band was","bands were"),groups.iter().filter(|group|group.dissolved.is_none()&&group.members.len()>1).count(),self.moment.when());
        if !together.is_empty() {
            out.push_str("<div class=\"field-grid\">");
            for group in together {
                let roster=group.members.iter().take(ROSTER).map(|member|self.mention(Ref::Player(*member))).collect::<Vec<_>>().join(", ");
                write!(out,"<article class=\"field band\"><h3>{}</h3><p class=\"field-by\">Founded day {} · {} members · {} col in the purse</p><p class=\"band-roster\">{roster}{}</p></article>",self.mention(Ref::Group(group.id)),group.founded.day(),group.members.len(),grouped(u64::from(group.purse)),if group.members.len()>ROSTER {format!(" and {} more",group.members.len()-ROSTER)} else {String::new()}).expect("string write");
            }
            out.push_str("</div>");
        }
        if !gone.is_empty() {
            gone.sort_by_key(|group|(group.founded,group.id));
            write!(out,"<details class=\"more\"><summary>{} more bands</summary><p class=\"band-rest\">",gone.len()).expect("string write");
            for group in gone {write!(out,"<span>{} <small>{}</small></span>",self.mention(Ref::Group(group.id)),group.dissolved.map_or_else(||plural(i64::try_from(group.members.len()).expect("members fit"),"member","members"),|at|format!("days {}–{}",group.founded.day(),at.day()))).expect("string write");}
            out.push_str("</p></details>");
        }
        out.push_str("</section>");out
    }
    pub(super) fn bands_of(&self,who:PlayerId)->String {
        let histories=self.band_histories();
        let groups:Vec<_>=histories.iter().filter(|history|history.events.iter().any(|event|self.saved.world.chronicle[event.index()].actors.contains(&who))).collect();
        if groups.is_empty(){return String::new();}
        let mut out=String::from("<h3>Bands</h3><ul class=\"gearlist\">");
        for history in groups {write!(out,"<li><span>{}</span><span class=\"slot\">{}</span></li>",self.mention(Ref::Group(history.group)),if self.saved.world.players[who.index()].group.is_some_and(|member|member.group==history.group){"member"}else{"formerly"}).expect("string write");}
        out.push_str("</ul>");out
    }
    pub(super) fn band_sheet(&self,id:GroupId)->Entry {
        let group=&self.saved.world.groups[id.index()];
        let roster=group.members.iter().map(|member|format!("{}{}",self.mention(Ref::Player(*member)),if group.leader==Some(*member){" · leader"}else{""})).collect::<Vec<_>>().join(", ");
        let facts=Facts::default().add("Founded",format!("day {}",group.founded.day())).add("Members",roster)
            .add("Purse",format!("{} col",grouped(u64::from(group.purse)))).add("Dues",format!("{} of weekly earnings",plural(i64::from(group.dues),"tenth","tenths")))
            .add("Loot",match group.loot {GroupLoot::ByTurn=>"by turn",GroupLoot::ByClaim=>"by claim",GroupLoot::ToTheStore=>"to the store"})
            .add("Store",self.mention(Ref::Location(group.address))).add("Ended",group.dissolved.map_or_else(||"still together".into(),|at|format!("day {}",at.day())));
        let mut body=facts.html("wide");
        if !group.store.is_empty() {
            body.push_str("<h3>In the store</h3><ul class=\"gearlist\">");
            for lot in &group.store {write!(body,"<li><span>{}</span><span class=\"slot\">put there by {}</span></li>",self.band_goods(&lot.good),self.mention(Ref::Player(lot.by))).expect("string write");}
            body.push_str("</ul>");
        }
        // What happened to the company itself is its history. The promises its members swore
        // to it, and their keeping, are many and alike, and wait behind a disclosure.
        let content=&self.saved.content;
        let names_it=|event:&a2_sim::state::ChronicleEvent|content.chronicle_kinds[event.kind.index()].schema.fields.iter().any(|field|field.value_type==a2_content::ChronicleValueType::Id(a2_content::ChronicleDomain::Group));
        let line=|event:&a2_sim::state::ChronicleEvent|format!("<li><span class=\"day\">Day {}</span>{}</li>",event.time.day(),self.told_event(event));
        let (own,sworn):(Vec<_>,Vec<_>)=self.band_histories()[id.index()].events.iter().map(|event|&self.saved.world.chronicle[event.index()]).partition(|event|names_it(event));
        body.push_str("<h3>History</h3><ol class=\"story\">");
        for event in own {body.push_str(&line(event));}
        body.push_str("</ol>");
        if !sworn.is_empty() {
            write!(body,"<details class=\"more\"><summary>Promises ({})</summary><ol class=\"story\">",sworn.len()).expect("string write");
            for event in sworn {body.push_str(&line(event));}
            body.push_str("</ol></details>");
        }
        Entry {kind:"group",eyebrow:"Band".into(),title:self.label(Ref::Group(id)),tip:escape(&format!("{} members, {} col in the purse",group.members.len(),group.purse)),body,attrs:String::new()}
    }
}
