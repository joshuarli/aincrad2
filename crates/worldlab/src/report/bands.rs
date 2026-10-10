//! A persistent company's roster, holdings, and recorded changes.
use std::collections::BTreeMap;
use minijinja::{context,Value};
use a2_base::ids::{ChronicleKindId,GroupId,PlayerId};
use a2_content::runtime::ChronicleName;
use a2_protocol::{Good,GroupLoot};
use a2_sim::state::ChronicleEvent;
use super::{Scope,assets::html,escape,grouped,works::{ordinal,plural},sheets::{Ctx,Entry,Facts,Ref}};
pub(super) const TITLE:&str="Bands and guilds";
/// How many companies the panel gives a card, and how many members a card names.
const SHOWN:usize=12;
const ROSTER:usize=6;
/// How many lines of a company's history are told one by one, and how many of any one kind of
/// them: a company's dues, store and promises are the same line said again, and they are counted.
const LOG_SHOWN:usize=16;
const LOG_PER_KIND:usize=5;
/// How many of those lines are who came and went; a company that turned over more than this is told by lines spread across its life.
const LOG_LIFE:usize=10;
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
    /// Who founded a company: the one the founding is recorded of.
    fn founder(&self,id:GroupId)->Option<PlayerId> {
        let world=&self.saved.world;
        self.band_histories()[id.index()].events.iter().map(|event|&world.chronicle[event.index()])
            .find(|event|self.saved.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::BandFounded)).and_then(|event|event.actors.first().copied())
    }
    /// A company's name as the page uses it. The bank of names is shorter than the companies of
    /// a long run, so a name that more than one company holds is told with its founder
    /// ("Kibaou's First Light"), and a company whose founder already has one of that name by its
    /// place among them ("the second First Light").
    pub(super) fn group_name(&self,id:GroupId)->String {
        let world=&self.saved.world;
        let name=&self.saved.content.bands.names[world.groups[id.index()].name.index()];
        let mut namesakes:Vec<&a2_sim::guilds::Group>=world.groups.iter().filter(|group|group.name==world.groups[id.index()].name).collect();
        if namesakes.len()==1 {return name.clone();}
        namesakes.sort_by_key(|group|(group.founded,group.id));
        let mut named:Vec<PlayerId>=Vec::new();
        for (place,group) in namesakes.iter().enumerate() {
            let founder=self.founder(group.id).filter(|founder|!named.contains(founder));
            if group.id!=id {named.extend(founder);continue;}
            return match founder {
                Some(founder)=>self.say_plain("band-name-founder",&[("{founder}",self.label(Ref::Player(founder))),("{name}",name.clone())]),
                None=>self.say_plain("band-name-nth",&[("{ordinal}",ordinal(u8::try_from(place+1).unwrap_or(u8::MAX))),("{name}",name.clone())]),
            };
        }
        unreachable!("a company is among those that share its name")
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
        let mut told:Vec<&ChronicleEvent>=groups.iter().flat_map(|history|history.events.iter()).map(|event|&world.chronicle[event.index()]).filter(|event|event.actors.contains(&who)&&!self.is_promise_to_self(event)).collect();
        told.sort_by_key(|event|event.id);told.dedup_by_key(|event|event.id);
        let (history,ledger)=self.band_log(told);
        let body=self.assets.render("bands-sheet.html",context! {
            bands=>groups.iter().map(|history|context! {name=>html(self.mention(Ref::Group(history.group))),slot=>if member(history.group) {"member"} else {"formerly"}}).collect::<Vec<_>>(),
            history,ledger=>html(ledger),
        });
        let tip=format!("{}{}",plural(i64::try_from(groups.len()).expect("bands fit"),"band","bands"),if groups.iter().any(|history|member(history.group)) {" · in one now"} else {""});
        Entry {kind:"record",eyebrow:"Bands".into(),title:format!("{}: bands",self.label(Ref::Player(who))),tip,body,attrs:String::new()}
    }
    /// Whether a promise was sworn to the one who swore it. A company's leader owes their own
    /// dues to its purse and records the promise like anyone's; it is no promise to tell.
    pub(super) fn is_promise_to_self(&self,event:&ChronicleEvent)->bool {
        self.saved.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::CommitmentProposed)&&matches!(event.actors[..],[proposer,recipient] if proposer==recipient)
    }
    /// A company's recorded changes split for telling: to tell line by line, in the order they
    /// happened, who came and went (spread across the company's life when there were many) and
    /// then the most notable of the rest, at most a few of any one kind; and the count of every
    /// other record by kind, the most numerous first. Nothing is cut for being early or late.
    pub(super) fn log_split<'e>(&self,events:Vec<&'e ChronicleEvent>)->(Vec<&'e ChronicleEvent>,Vec<(ChronicleKindId,usize)>) {
        let (reckoning,world)=(self.notability(),&self.saved.world);
        // Who comes and goes, and whatever the telling pack puts something at stake in, is the company's life and comes first.
        let of_its_life=|event:&ChronicleEvent|matches!(self.saved.content.runtime.chronicle_name(event.kind),Some(ChronicleName::BandFounded|ChronicleName::GroupJoined|ChronicleName::GroupLeft|ChronicleName::GroupDissolved))||world.telling.stakes(event.kind)>0;
        let (mut life,mut rest):(Vec<&ChronicleEvent>,Vec<&ChronicleEvent>)=events.into_iter().partition(|event|of_its_life(event));
        life.sort_by_key(|event|event.id);
        let mut shown:Vec<&ChronicleEvent>=Vec::new();
        let mut counted=BTreeMap::<ChronicleKindId,usize>::new();
        if life.len()<=LOG_LIFE {shown.append(&mut life);} else {
            let last=life.len()-1;
            let spread:Vec<usize>=(0..LOG_LIFE).map(|slot|slot*last/(LOG_LIFE-1)).collect();
            for (at,event) in life.into_iter().enumerate() {if spread.contains(&at) {shown.push(event);} else {*counted.entry(event.kind).or_default()+=1;}}
        }
        let mut of_kind=BTreeMap::<ChronicleKindId,usize>::new();
        rest.sort_by_key(|event|(std::cmp::Reverse(reckoning.parts(event.id.index()).total()),event.id));
        for event in rest {
            let taken=of_kind.entry(event.kind).or_default();
            if shown.len()<LOG_SHOWN&&*taken<LOG_PER_KIND {*taken+=1;shown.push(event);} else {*counted.entry(event.kind).or_default()+=1;}
        }
        shown.sort_by_key(|event|event.id);
        let mut counted:Vec<(ChronicleKindId,usize)>=counted.into_iter().collect();
        counted.sort_by_key(|(kind,count)|(std::cmp::Reverse(*count),*kind));
        (shown,counted)
    }
    /// A company's recorded changes as the lines of a timeline, and a sentence counting the rest.
    fn band_log(&self,events:Vec<&ChronicleEvent>)->(Vec<Value>,String) {
        let (shown,counted)=self.log_split(events);
        let entries:Vec<String>=counted.iter().map(|(kind,count)|self.ledger_entry(*kind,*count)).collect();
        let ledger=if entries.is_empty() {String::new()} else {self.say_html("band-ledger",&[("{entries}",escape(&entries.join("; ")))])};
        let lines=shown.into_iter().map(|event|context! {day=>format!("Day {}",event.time.day()),told=>html(self.told_event(event))}).collect();
        (lines,ledger)
    }
    /// Some number of one kind of record, in the telling pack's words for that kind where it has them.
    fn ledger_entry(&self,kind:ChronicleKindId,count:usize)->String {
        let telling=&self.saved.world.telling;
        let name=&self.saved.content.chronicle_kinds[kind.index()].name;
        let (template,kind_words)=match telling.template(&format!("band-ledger-{name}")) {Some(template)=>(template,None),None=>(telling.template("band-ledger-other").expect("the telling pack words the kinds it has no words for"),Some(name.replace('-'," ")))};
        let said=if count==1 {&template.text} else {template.many.as_ref().unwrap_or(&template.text)};
        let said=said.replace("{count}",&grouped(count as u64));
        match kind_words {Some(words)=>said.replace("{kind}",&words),None=>said}
    }
    pub(super) fn band_sheet(&self,id:GroupId)->Entry {
        let group=&self.saved.world.groups[id.index()];
        let roster=group.members.iter().map(|member|format!("{}{}",self.mention(Ref::Player(*member)),if group.leader==Some(*member){" · leader"}else{""})).collect::<Vec<_>>().join(", ");
        let facts=Facts::default().add("Founded",format!("day {}",group.founded.day())).add("Members",roster)
            .add("Purse",format!("{} col",grouped(u64::from(group.purse)))).add("Dues",format!("{} of weekly earnings",plural(i64::from(group.dues),"tenth","tenths")))
            .add("Loot",match group.loot {GroupLoot::ByTurn=>"by turn",GroupLoot::ByClaim=>"by claim",GroupLoot::ToTheStore=>"to the store"})
            .add("Store",self.mention(Ref::Location(group.address))).add("Ended",group.dissolved.map_or_else(||"still together".into(),|at|format!("day {}",at.day())));
        // What happened to the company, its members' promises to it and their keeping among it;
        // the many that are alike are counted and the notable are told.
        let (history,ledger)=self.band_log(self.band_histories()[id.index()].events.iter().map(|event|&self.saved.world.chronicle[event.index()]).filter(|event|!self.is_promise_to_self(event)).collect());
        let body=self.assets.render("band-sheet.html",context! {
            facts_rows=>facts.rows(),
            store=>group.store.iter().map(|lot|context! {name=>html(self.band_goods(&lot.good)),slot=>html(format!("put there by {}",self.mention(Ref::Player(lot.by))))}).collect::<Vec<_>>(),
            history,ledger=>html(ledger),
        });
        Entry {kind:"group",eyebrow:"Band".into(),title:self.label(Ref::Group(id)),tip:escape(&format!("{}, {} col in the purse",plural(i64::try_from(group.members.len()).expect("members fit"),"member","members"),grouped(u64::from(group.purse)))),body,attrs:String::new()}
    }
}
