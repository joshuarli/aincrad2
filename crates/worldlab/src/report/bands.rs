//! A persistent company's roster, holdings, and recorded changes.
use std::collections::BTreeMap;
use minijinja::{context,Value};
use a2_base::ids::{ChronicleKindId,GroupId,PlayerId};
use a2_content::runtime::ChronicleName;
use a2_protocol::Good;
use a2_sim::state::ChronicleEvent;
use super::{Scope,assets::html,escape,grouped,sheets::{Ctx,Entry,Facts,Ref},works::plural};
pub(super) const TITLE:&str="Bands and guilds";
/// How many companies the panel gives a card, and how many members a card names.
const SHOWN:usize=12;
const ROSTER:usize=6;
/// How many of a band's members its own sheet names before it says how many more there are.
const ROSTER_ROWS:usize=9;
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
    /// A company's name as the page uses it: the title it was given when it was founded, which no other
    /// company of the world shares.
    pub(super) fn group_name(&self,id:GroupId)->String {
        self.saved.world.groups[id.index()].title(&self.saved.content.bands)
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
        let members=|count:usize|self.say_counted("bands-members",count,&[]);
        self.assets.render("bands.html",context! {
            anchor,title=>TITLE,when=>self.moment.when(&self.saved.world.telling),
            founded=>self.say_counted("bands-founded",groups.len(),&[]),
            together=>groups.iter().filter(|group|group.dissolved.is_none()&&group.members.len()>1).count(),
            bands=>together.iter().map(|group|context! {
                name=>name(group.id),founded=>group.founded.day(),members=>group.members.len(),purse=>grouped(u64::from(group.purse)),
                roster=>group.members.iter().take(ROSTER).map(|member|html(self.mention(Ref::Player(*member)))).collect::<Vec<_>>(),
                unnamed=>group.members.len().saturating_sub(ROSTER),
            }).collect::<Vec<_>>(),
            rest=>gone.iter().map(|group|context! {name=>name(group.id),note=>group.dissolved.map_or_else(||members(group.members.len()),|at|self.say_plain("expedition-days",&[("{from}",group.founded.day().to_string()),("{to}",at.day().to_string())]).to_lowercase())}).collect::<Vec<_>>(),
        })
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
    /// The chronicle's lines of one person's part in their bands, told one by one, and the sentence counting the rest.
    fn part_in_bands(&self,who:PlayerId)->(Vec<Value>,String) {
        let world=&self.saved.world;
        let mut told:Vec<&ChronicleEvent>=self.band_memberships(who).iter().flat_map(|history|history.events.iter()).map(|event|&world.chronicle[event.index()]).filter(|event|event.actors.contains(&who)&&!self.is_promise_to_self(event)).collect();
        told.sort_by_key(|event|event.id);told.dedup_by_key(|event|event.id);
        self.band_log(told)
    }
    /// Each band someone was a member of, with the stretches of days they were: from the event that joined them (or founded the band) to the one
    /// that left them, or to the moment told where they were still of it, or to their death. A band they were only invited to is no lane.
    fn band_lanes(&self,who:PlayerId)->Vec<Value> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let died=match world.players[who.index()].life {a2_sim::state::Life::Dead {at,..}=>Some(at.day()),a2_sim::state::Life::Alive=>None};
        let now=world.time.day();
        let named=|event:&ChronicleEvent|content.runtime.chronicle_name(event.kind);
        let mut lanes:Vec<(u32,Value)>=Vec::new();
        for history in self.band_memberships(who) {
            let (mut stretches,mut open):(Vec<(u32,u32,bool)>,Option<u32>)=(Vec::new(),None);
            let mut officer=None;
            for event in history.events.iter().map(|event|&world.chronicle[event.index()]) {
                let day=event.time.day();
                match named(event) {
                    Some(ChronicleName::BandFounded|ChronicleName::GroupJoined) if event.actors.first()==Some(&who)=>{open.get_or_insert(day);},
                    Some(ChronicleName::GroupLeft|ChronicleName::GroupDissolved) if event.actors.first()==Some(&who)=>if let Some(from)=open.take() {stretches.push((from,day,false));},
                    Some(ChronicleName::GuildAppointed) if event.actors.get(1)==Some(&who)=>{officer.get_or_insert(day);},
                    _=>{},
                }
            }
            // A stretch still open is theirs to the moment told, or to their death; one closed on the day of their death is how it ended.
            let fell=died.is_some_and(|death|open.is_some()||stretches.last().is_some_and(|(_,to,_)|*to>=death));
            if let Some(from)=open {stretches.push((from,died.unwrap_or(now),true));}
            let Some(first)=stretches.first().map(|(from,..)|*from) else {continue;};
            let mut notes=Vec::new();
            if let Some(day)=officer {notes.push(format!("officer from day {day}"));}
            if fell {notes.push(format!("died on day {}",died.expect("someone who fell died")));}
            let bars:Vec<Value>=stretches.iter().map(|(from,to,open)|context! {from,to,now=>*open&&!fell}).collect();
            lanes.push((first,context! {name=>html(self.mention(Ref::Group(history.group))),note=>notes.join(", "),bars,fell,end=>stretches.last().map(|(_,to,_)|*to)}));
        }
        lanes.sort_by_key(|(first,_)|*first);
        lanes.into_iter().map(|(_,lane)|lane).collect()
    }
    /// One person's ledger as a sheet: the bands they were of as lanes on the run's days, what they knew and what became of it, where they stand
    /// in each kind of work they did, and a link to what the chronicle tells of them in their bands, line by line.
    pub(super) fn bands_sheet(&self,who:PlayerId)->Entry {
        let world=&self.saved.world;let groups=self.band_memberships(who);
        let member=|group:GroupId|world.players[who.index()].group.is_some_and(|member|member.group==group);
        let (lines,ledger)=self.part_in_bands(who);
        let reach=world.time.day().max(1);
        // The days along the foot: a few evenly spaced marks, a multiple of five apart, ending on the last day told.
        let step=(reach.div_ceil(6)).div_ceil(5)*5;
        let ticks:Vec<u32>=(0..=reach).step_by(usize::try_from(step).expect("a step fits")).chain((reach%step!=0).then_some(reach)).collect();
        let body=self.assets.render("bands-sheet.html",context! {
            view=>"ledger",
            knowledge=>self.ledger_knowledge(who),lanes=>self.band_lanes(who),reach,ticks,
            rankings=>self.ranking_rows(who),lines=>lines.len(),lines_key=>self.key(Ref::BandLines(who)),
            ledger=>html(ledger),
        });
        let tip=self.say_counted(if groups.iter().any(|history|member(history.group)) {"bands-tip-in-one"} else {"bands-tip"},groups.len(),&[]);
        let gone=!world.players[who.index()].is_alive();
        Entry {kind:"record",eyebrow:"Ledger".into(),title:format!("{}: the ledger",self.label(Ref::Player(who))),tip,body,attrs:if gone {self.data("gone","true")} else {String::new()}}
    }
    /// The same person's part in their bands as the ledger links to it: every line told one by one, in the order they happened.
    pub(super) fn band_lines_sheet(&self,who:PlayerId)->Entry {
        let (lines,_)=self.part_in_bands(who);
        let body=self.assets.render("bands-sheet.html",context! {view=>"lines",lines=>lines.clone()});
        let gone=!self.saved.world.players[who.index()].is_alive();
        Entry {kind:"record",eyebrow:"Ledger".into(),title:self.label(Ref::BandLines(who)),tip:plural(i64::try_from(lines.len()).expect("a count fits"),"line","lines"),body,attrs:if gone {self.data("gone","true")} else {String::new()}}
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
