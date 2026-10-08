//! A persistent company's roster, holdings, and recorded changes.
use minijinja::context;
use a2_base::ids::{GroupId,PlayerId};
use a2_protocol::{Good,GroupLoot};
use super::{Scope,assets::html,escape,grouped,works::plural,sheets::{Ctx,Entry,Facts,Ref}};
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
    /// The bands that existed in the stretch told: those that ended before it began are an earlier tab's.
    pub(super) fn scoped_bands(&self,scope:Scope)->Vec<&a2_sim::guilds::Group> {
        self.saved.world.groups.iter().filter(|group|group.dissolved.is_none_or(|at|scope.tells(at))).collect()
    }
    /// The companies still together, the largest first, each with who is in it and what
    /// its purse holds. Those that ended or dwindled to one are named in a line under them.
    pub(super) fn bands_section(&self,anchor:&str,scope:Scope)->String {
        let groups=self.scoped_bands(scope);
        if groups.is_empty(){return String::new();}
        let (mut together,mut gone):(Vec<&a2_sim::guilds::Group>,Vec<&a2_sim::guilds::Group>)=groups.iter().copied().partition(|group|group.dissolved.is_none()&&group.members.len()>1);
        together.sort_by_key(|group|(std::cmp::Reverse(group.members.len()),std::cmp::Reverse(group.purse),group.id));
        gone.extend(together.split_off(together.len().min(SHOWN)));
        gone.sort_by_key(|group|(group.founded,group.id));
        let name=|id:GroupId|html(self.mention(Ref::Group(id)));
        let members=|count:usize|plural(i64::try_from(count).expect("members fit"),"member","members");
        self.assets.render("bands.html",context! {
            anchor,title=>TITLE,when=>self.moment.when(),
            founded=>plural(i64::try_from(groups.len()).expect("groups fit"),"band was","bands were"),
            together=>groups.iter().filter(|group|group.dissolved.is_none()&&group.members.len()>1).count(),
            bands=>together.iter().map(|group|context! {
                name=>name(group.id),founded=>group.founded.day(),members=>group.members.len(),purse=>grouped(u64::from(group.purse)),
                roster=>group.members.iter().take(ROSTER).map(|member|html(self.mention(Ref::Player(*member)))).collect::<Vec<_>>(),
                unnamed=>group.members.len().saturating_sub(ROSTER),
            }).collect::<Vec<_>>(),
            rest=>gone.iter().map(|group|context! {name=>name(group.id),note=>group.dissolved.map_or_else(||members(group.members.len()),|at|format!("days {}–{}",group.founded.day(),at.day()))}).collect::<Vec<_>>(),
        })
    }
    /// The bands someone has been of: every one whose history names them.
    pub(super) fn band_memberships(&self,who:PlayerId)->Vec<&a2_analysis::guilds::GroupHistory> {
        self.band_histories().iter().filter(|history|history.events.iter().any(|event|self.saved.world.chronicle[event.index()].actors.contains(&who))).collect()
    }
    /// One person's bands as a sheet: each with whether they are still of it, then what the chronicle tells of them there.
    pub(super) fn bands_sheet(&self,who:PlayerId)->Entry {
        let world=&self.saved.world;let groups=self.band_memberships(who);
        let member=|group:GroupId|world.players[who.index()].group.is_some_and(|member|member.group==group);
        let mut told:Vec<&a2_sim::state::ChronicleEvent>=groups.iter().flat_map(|history|history.events.iter()).map(|event|&world.chronicle[event.index()]).filter(|event|event.actors.contains(&who)).collect();
        told.sort_by_key(|event|event.id);told.dedup_by_key(|event|event.id);
        let body=self.assets.render("bands-sheet.html",context! {
            bands=>groups.iter().map(|history|context! {name=>html(self.mention(Ref::Group(history.group))),slot=>if member(history.group) {"member"} else {"formerly"}}).collect::<Vec<_>>(),
            history=>self.dated_events(told),
        });
        let tip=format!("{}{}",plural(i64::try_from(groups.len()).expect("bands fit"),"band","bands"),if groups.iter().any(|history|member(history.group)) {" · in one now"} else {""});
        Entry {kind:"record",eyebrow:"Bands".into(),title:format!("{}: bands",self.label(Ref::Player(who))),tip,body,attrs:String::new()}
    }
    /// Chronicle events as the lines of a timeline, a long run cut before any of the cut part is told.
    fn dated_events(&self,events:Vec<&a2_sim::state::ChronicleEvent>)->Vec<minijinja::Value> {
        let line=|event:&a2_sim::state::ChronicleEvent|context! {day=>format!("Day {}",event.time.day()),told=>html(self.told_event(event))};
        let (front,between,back)=super::sheets::trimmed(events,super::sheets::STORY_HEAD,super::sheets::STORY_TAIL);
        let mut lines:Vec<_>=front.into_iter().map(line).collect();
        if between>0 {lines.push(context! {day=>"",told=>super::sheets::gap_said(between)});}
        lines.extend(back.into_iter().map(line));
        lines
    }
    pub(super) fn band_sheet(&self,id:GroupId)->Entry {
        let group=&self.saved.world.groups[id.index()];
        let roster=group.members.iter().map(|member|format!("{}{}",self.mention(Ref::Player(*member)),if group.leader==Some(*member){" · leader"}else{""})).collect::<Vec<_>>().join(", ");
        let facts=Facts::default().add("Founded",format!("day {}",group.founded.day())).add("Members",roster)
            .add("Purse",format!("{} col",grouped(u64::from(group.purse)))).add("Dues",format!("{} of weekly earnings",plural(i64::from(group.dues),"tenth","tenths")))
            .add("Loot",match group.loot {GroupLoot::ByTurn=>"by turn",GroupLoot::ByClaim=>"by claim",GroupLoot::ToTheStore=>"to the store"})
            .add("Store",self.mention(Ref::Location(group.address))).add("Ended",group.dissolved.map_or_else(||"still together".into(),|at|format!("day {}",at.day())));
        // What happened to the company itself is its history. The promises its members swore
        // to it, and their keeping, are many and alike, and wait behind a disclosure.
        let content=&self.saved.content;
        let names_it=|event:&a2_sim::state::ChronicleEvent|content.chronicle_kinds[event.kind.index()].schema.fields.iter().any(|field|field.value_type==a2_content::ChronicleValueType::Id(a2_content::ChronicleDomain::Group));
        let (own,sworn):(Vec<_>,Vec<_>)=self.band_histories()[id.index()].events.iter().map(|event|&self.saved.world.chronicle[event.index()]).partition(|event|names_it(event));
        let body=self.assets.render("band-sheet.html",context! {
            facts_rows=>facts.rows(),
            store=>group.store.iter().map(|lot|context! {name=>html(self.band_goods(&lot.good)),slot=>html(format!("put there by {}",self.mention(Ref::Player(lot.by))))}).collect::<Vec<_>>(),
            history=>self.dated_events(own),promises=>self.dated_events(sworn),
        });
        Entry {kind:"group",eyebrow:"Band".into(),title:self.label(Ref::Group(id)),tip:escape(&format!("{} members, {} col in the purse",group.members.len(),group.purse)),body,attrs:String::new()}
    }
}
