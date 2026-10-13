//! A persistent company's roster, holdings, and recorded changes.
use std::collections::BTreeMap;
use minijinja::{context,Value};
use a2_base::ids::{ChronicleKindId,GroupId,PlayerId};
use a2_content::runtime::ChronicleName;
use a2_protocol::Good;
use a2_sim::state::ChronicleEvent;
use super::{Scope,assets::html,escape,grouped,sheets::{Ctx,Entry,Facts,Ref}};
pub(super) const TITLE:&str="Bands and guilds";
/// How many companies the panel gives a line, and how many members a line names.
const SHOWN:usize=12;
const ROSTER:usize=3;
/// How many of a band's members its own sheet names before it says how many more there are.
const ROSTER_ROWS:usize=9;
/// How many lines of a company's history are told one by one, and how many of any one kind of
/// them: a company's dues, store and promises are the same line said again, and they are counted.
const LOG_SHOWN:usize=16;
const LOG_PER_KIND:usize=5;
/// How many of those lines are who came and went; a company that turned over more than this is told by lines spread across its life.
const LOG_LIFE:usize=10;
/// What the destination says of the bands themselves: how many, which are still together and how many more there are.
pub(super) struct BandListing {pub(super) founded:usize,pub(super) together:usize,pub(super) rows:Vec<Value>,pub(super) more_together:usize,pub(super) more_gone:usize}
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
    /// A company's name as the page uses it: the title it was given when it was founded, which no other
    /// company of the world shares.
    pub(super) fn group_name(&self,id:GroupId)->String {
        self.saved.world.groups[id.index()].title(&self.saved.content.bands)
    }
    /// The bands that existed in the stretch told: those that ended before it began are an earlier tab's.
    pub(super) fn scoped_bands(&self,scope:Scope)->Vec<&a2_sim::guilds::Group> {
        self.saved.world.groups.iter().filter(|group|group.dissolved.is_none_or(|at|scope.tells(at))).collect()
    }
    /// The companies still together for the destination: the founded count and the together count, the largest first (as many as
    /// the panel gives a line) each with its leading members and its purse, and how many more bands there are than the lines
    /// say: those still together and those gone or alone.
    pub(super) fn band_listing(&self,scope:Scope)->BandListing {
        let groups=self.scoped_bands(scope);
        let (mut together,mut rest):(Vec<&a2_sim::guilds::Group>,Vec<&a2_sim::guilds::Group>)=groups.iter().copied().partition(|group|group.dissolved.is_none()&&group.members.len()>1);
        let still=together.len();
        together.sort_by_key(|group|(std::cmp::Reverse(group.members.len()),std::cmp::Reverse(group.purse),group.id));
        rest.extend(together.split_off(together.len().min(SHOWN)));
        let rows=together.iter().map(|group|context! {
            name=>html(self.mention(Ref::Group(group.id))),founded=>group.founded.day(),members=>group.members.len(),purse=>grouped(u64::from(group.purse)),
            roster=>group.members.iter().take(ROSTER).map(|member|html(self.mention(Ref::Player(*member)))).collect::<Vec<_>>(),
            unnamed=>group.members.len().saturating_sub(ROSTER),
        }).collect();
        let more_together=rest.iter().filter(|group|group.dissolved.is_none()&&group.members.len()>1).count();
        BandListing {founded:groups.len(),together:still,rows,more_together,more_gone:rest.len()-more_together}
    }
    /// Every band of the stretch, the earliest founded first, with what became of it: the sheet the destination's "and more" opens.
    pub(super) fn band_roll(&self)->Entry {
        let groups=self.scoped_bands(Scope {since:self.since,places:None});
        let rows:Vec<Value>=groups.iter().map(|group|context! {
            name=>html(self.mention(Ref::Group(group.id))),
            note=>group.dissolved.map_or_else(||self.say_counted("bands-members",group.members.len(),&[]),|at|self.say_plain("expedition-days",&[("{from}",group.founded.day().to_string()),("{to}",at.day().to_string())]).to_lowercase()),
        }).collect();
        let tip=self.say_counted("bands-founded",groups.len(),&[]);
        let body=self.assets.render("bands.html",context! {rows});
        Entry {kind:"record",eyebrow:TITLE.into(),title:TITLE.into(),tip,body,attrs:String::new()}
    }
    /// The bands someone has been of: every one whose history names them.
    pub(super) fn band_memberships(&self,who:PlayerId)->Vec<&a2_analysis::guilds::GroupHistory> {
        let histories=self.band_histories();
        // Every history is read once for everyone it names, and not once for each person who asks.
        let of=self.band_of.get_or_init(||{
            let world=&self.saved.world;
            let mut of=vec![Vec::new();world.players.len()];
            for (at,history) in histories.iter().enumerate() {
                for event in &history.events {
                    for actor in &world.chronicle[event.index()].actors {
                        let bands=&mut of[actor.index()];
                        if bands.last()!=Some(&at) {bands.push(at);}
                    }
                }
            }
            of
        });
        of[who.index()].iter().map(|at|&histories[*at]).collect()
    }
    /// One person's ledger as a sheet: the bands they have been of, each with whether they are still of it, what they knew and what
    /// became of it, where they stand in each kind of work they did, and what the chronicle tells of them in their bands.
    pub(super) fn bands_sheet(&self,who:PlayerId)->Entry {
        let world=&self.saved.world;let groups=self.band_memberships(who);
        let member=|group:GroupId|world.players[who.index()].group.is_some_and(|member|member.group==group);
        let mut told:Vec<&ChronicleEvent>=groups.iter().flat_map(|history|history.events.iter()).map(|event|&world.chronicle[event.index()]).filter(|event|event.actors.contains(&who)&&!self.is_promise_to_self(event)).collect();
        told.sort_by_key(|event|event.id);told.dedup_by_key(|event|event.id);
        let (history,ledger)=self.band_log(told);
        let knowledge=self.knowledge_section_of(who).map(|(lead,_,body)|context! {lead=>html(lead),body=>html(body)});
        let body=self.assets.render("bands-sheet.html",context! {
            bands=>groups.iter().map(|history|context! {name=>html(self.mention(Ref::Group(history.group))),slot=>if member(history.group) {"member"} else {"formerly"}}).collect::<Vec<_>>(),
            knowledge,rankings=>html(self.person_rankings(who)),
            history,ledger=>html(ledger),
        });
        let tip=self.say_counted(if groups.iter().any(|history|member(history.group)) {"bands-tip-in-one"} else {"bands-tip"},groups.len(),&[]);
        Entry {kind:"record",eyebrow:"Ledger".into(),title:format!("{}: the ledger",self.label(Ref::Player(who))),tip,body,attrs:String::new()}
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
    pub(super) fn band_log(&self,events:Vec<&ChronicleEvent>)->(Vec<Value>,String) {
        let (shown,counted)=self.log_split(events);
        let entries:Vec<String>=counted.iter().map(|(kind,count)|self.ledger_entry(*kind,*count)).collect();
        let ledger=if entries.is_empty() {String::new()} else {self.say_html("band-ledger",&[("{entries}",escape(&entries.join("; ")))])};
        let rows=shown.into_iter().map(|event|(self.say_plain("expedition-day",&[("{day}",event.time.day().to_string())]),self.told_event(event),())).collect();
        let lines=super::works::fold_alike(rows).into_iter().map(|(day,told,())|context! {day,told=>html(told)}).collect();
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
        // Who is in it is a list of its own, the leader named; the purse and the head count are the lede's.
        let tip=self.say_counted("bands-card-tip",group.members.len(),&[("{purse}",grouped(u64::from(group.purse)))]);
        let members:Vec<Value>=group.members.iter().take(ROSTER_ROWS).map(|member|context! {name=>html(self.mention(Ref::Player(*member))),role=>if group.leader==Some(*member) {"leader"} else {""}}).collect();
        let facts=Facts::default().add("Founded",self.say_plain("timeline-day",&[("{day}",group.founded.day().to_string())]))
            .add("Store",self.mention(Ref::Location(group.address))).add("Dues",self.say_counted("bands-dues",group.dues,&[]))
            .add("Ended",group.dissolved.map_or_else(||self.say_plain("bands-together",&[]),|at|self.say_plain("timeline-day",&[("{day}",at.day().to_string())])));
        // What happened to the company, its members' promises to it and their keeping among it;
        // the many that are alike are counted and the notable are told.
        let (history,ledger)=self.band_log(self.band_histories()[id.index()].events.iter().map(|event|&self.saved.world.chronicle[event.index()]).filter(|event|!self.is_promise_to_self(event)).collect());
        let body=self.assets.render("band-sheet.html",context! {
            lede=>html(escape(&tip)),facts_rows=>facts.rows(),members,members_more=>group.members.len().saturating_sub(ROSTER_ROWS),
            store=>group.store.iter().map(|lot|context! {name=>html(self.band_goods(&lot.good)),slot=>html(self.say_plain("bands-put-by",&[("{who}",self.mention(Ref::Player(lot.by)))]))}).collect::<Vec<_>>(),
            history,ledger=>html(ledger),
        });
        Entry {kind:"group",eyebrow:"Band".into(),title:self.label(Ref::Group(id)),tip:escape(&tip),body,attrs:String::new()}
    }
}
