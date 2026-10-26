//! A persistent company's roster, holdings, and recorded changes.
use std::collections::BTreeMap;
use minijinja::{context,Value};
use a2_base::ids::{ChronicleKindId,GroupId,PlayerId};
use a2_content::runtime::ChronicleName;
use a2_protocol::Good;
use a2_sim::state::ChronicleEvent;
use super::{Scope,assets::html,escape,grouped,sheets::{Ctx,Entry,Facts,Ref},works::plural};
pub(super) const TITLE:&str="Bands and guilds";
/// How many companies the panel gives a line, and how many members a line names.
const SHOWN:usize=12;
const ROSTER:usize=3;
/// How many of a band's members its own sheet names before it says how many more there are.
const ROSTER_ROWS:usize=9;
/// How many people's lanes a band's sheet draws, and how many lots of its store it names before it counts the rest.
const BAND_LANES:usize=6;
const STORE_ROWS:usize=5;
/// About how wide the lanes of a band are drawn, in pixels, and how many kinds of record its footnote names.
const BAND_TRACK:f64=640.0;
const LEDGER_KINDS:usize=4;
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
    /// The chronicle's lines of one person's part in their bands, told one by one, and the sentence counting the rest.
    fn part_in_bands(&self,who:PlayerId)->(Vec<Value>,String) {
        let world=&self.saved.world;
        let mut told:Vec<&ChronicleEvent>=self.band_memberships(who).iter().flat_map(|history|history.events.iter()).map(|event|&world.chronicle[event.index()]).filter(|event|event.actors.contains(&who)&&!self.is_promise_to_self(event)).collect();
        told.sort_by_key(|event|event.id);told.dedup_by_key(|event|event.id);
        self.band_log(told)
    }
    /// Each band someone was a member of, with the stretches of days they were: from the event that joined them (or founded the band) to the one
    /// that left them, or to the moment told where they were still of it, or to their death. A band they were only invited to is no lane.
    fn membership_lanes(&self,who:PlayerId)->Vec<Value> {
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
            knowledge=>self.ledger_knowledge(who),lanes=>self.membership_lanes(who),reach,ticks,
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
    /// The few words a leaving is told in under its mark on a lane.
    fn leaving_word(reason:a2_protocol::GroupLeaveReason)->&'static str {
        use a2_protocol::GroupLeaveReason as Why;
        match reason {Why::Cost=>"cost",Why::Leader=>"leader",Why::Company=>"company",Why::Fear=>"fear",Why::Death=>"died",Why::Dismissed=>"let go",Why::Dissolved=>"the band's end"}
    }

    /// A band as lanes of marks, a lane for each person the record names and the run's days along the foot: a filled mark where they founded
    /// or joined, a hollow one where they left (and why), an amber one for dues paid with the amount over it, and a large dark one for
    /// the last to leave. Pointing at a mark says what it was. Returns the lanes drawn, how many people the record names beyond them, and
    /// the figures the sheet's strip is made of: dues paid, joined, left.
    fn band_lanes(&self,events:&[&ChronicleEvent])->(Vec<Value>,usize,u64,usize,usize) {
        use a2_protocol::GroupLeaveReason as Why;
        let (world,content)=(&self.saved.world,&self.saved.content);
        let span=world.time.day().max(1);
        // One mark of a person on a day; those alike on one day are one mark that says how many.
        struct Mark {day:u32,kind:&'static str,label:String,reveal:String,count:u32}
        let mut lanes:BTreeMap<PlayerId,Vec<Mark>>=BTreeMap::new();
        let (mut dues,mut joined,mut left)=(0u64,0usize,0usize);
        let name=|who:PlayerId|a2_analysis::history::player_name(world,content,who).to_owned();
        for event in events {
            let Some(&who)=event.actors.first() else {continue;};
            let day=event.time.day();
            let (kind,label,reveal)=match content.runtime.chronicle_name(event.kind) {
                Some(ChronicleName::BandFounded)=>("join",String::new(),format!("Day {day} · {} founded the band",name(who))),
                Some(ChronicleName::GroupJoined)=>{joined+=1;("join",String::new(),format!("Day {day} · {} joined",name(who)))},
                Some(ChronicleName::GroupLeft)=>{
                    let reason=event.second.and_then(|code|usize::try_from(code).ok()).and_then(|code|Why::ALL.get(code).copied());
                    left+=1;
                    // The last to leave is a mark of its own, told when the band ended.
                    if reason==Some(Why::Dissolved) {continue;}
                    let word=reason.map_or("", Self::leaving_word);
                    ("leave",word.to_owned(),format!("Day {day} · {} left{}",name(who),reason.map_or_else(String::new,|reason|format!(" over {}",reason.words()))))
                },
                Some(ChronicleName::GroupDues)=>{
                    let amount=u64::try_from(event.second.unwrap_or(0)).unwrap_or(0);
                    dues+=amount;
                    ("dues",grouped(amount),format!("Day {day} · {} paid {} in dues",name(who),super::works::col(i64::try_from(amount).unwrap_or(0))))
                },
                Some(ChronicleName::GroupDissolved)=>("last",String::new(),format!("Day {day} · {}, the last to leave; the purse went with them and the store was cleared",name(who))),
                _=>continue,
            };
            let marks=lanes.entry(who).or_default();
            // Two of a kind on one day with one label are one mark; dues paid twice on a day are two amounts and stay two.
            match marks.iter_mut().find(|mark|mark.day==day&&mark.kind==kind&&mark.label==label&&kind=="leave") {
                Some(mark)=>mark.count+=1,
                None=>marks.push(Mark {day,kind,label,reveal,count:1}),
            }
        }
        let mut ordered:Vec<(PlayerId,Vec<Mark>)>=lanes.into_iter().collect();
        ordered.sort_by_key(|(who,marks)|(marks.iter().map(|mark|mark.day).min(),*who));
        let beyond=ordered.len().saturating_sub(BAND_LANES);
        ordered.truncate(BAND_LANES);
        // A track is about this many pixels wide; a label that would meet the one before it on its side of the lane is left to the
        // mark's own tooltip.
        let per_day=BAND_TRACK/f64::from(span);
        let drawn=ordered.into_iter().map(|(who,marks)|{
            let mut edge=[f64::NEG_INFINITY;2];
            let marks:Vec<Value>=marks.into_iter().map(|mark|{
                let mut label=if mark.count>1 {format!("{} ×{}",mark.label,mark.count)} else {mark.label};
                if !label.is_empty() {
                    let (side,x)=(usize::from(mark.kind!="dues"),f64::from(mark.day.min(span))*per_day);
                    let half=label.chars().count() as f64*3.3+4.0;
                    if x-half<edge[side]+2.0 {label.clear();} else {edge[side]=x+half;}
                }
                let at=u64::from(mark.day.min(span))*10_000/u64::from(span);
                context! {kind=>mark.kind,label,reveal=>mark.reveal,at=>format!("{}.{:02}",at/100,at%100)}
            }).collect();
            context! {name=>html(self.mention(Ref::Player(who))),marks}
        }).collect();
        (drawn,beyond,dues,joined,left)
    }

    /// The kinds of record a band's sheet counts instead of telling: all but those its lanes and facts already draw.
    pub(super) fn sheet_ledger(&self,events:&[&ChronicleEvent])->Vec<(ChronicleKindId,usize)> {
        let content=&self.saved.content;
        self.log_split(events.iter().copied().filter(|event|!matches!(content.runtime.chronicle_name(event.kind),Some(ChronicleName::BandFounded|ChronicleName::GroupJoined|ChronicleName::GroupLeft|ChronicleName::GroupDues|ChronicleName::GroupDissolved|ChronicleName::CommitmentProposed|ChronicleName::CommitmentWithdrawn|ChronicleName::CommitmentKept))).collect()).1
    }
    pub(super) fn band_sheet(&self,id:GroupId)->Entry {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let group=&world.groups[id.index()];
        // Who is in it is a list of its own, the leader first; the purse and the head count are the lede's.
        let tip=self.say_counted("bands-card-tip",group.members.len(),&[("{purse}",grouped(u64::from(group.purse)))]);
        let mut roster:Vec<PlayerId>=group.members.clone();
        roster.sort_by_key(|member|group.leader!=Some(*member));
        let members:Vec<Value>=roster.iter().take(ROSTER_ROWS).map(|member|html(if group.leader==Some(*member) {format!("<span class=\"nowrap\">{} <span class=\"detail\">leader</span></span>",self.mention(Ref::Player(*member)))} else {self.mention(Ref::Player(*member))})).collect();
        let events:Vec<&ChronicleEvent>=self.band_histories()[id.index()].events.iter().map(|event|&world.chronicle[event.index()]).filter(|event|!self.is_promise_to_self(event)).collect();
        let founded=events.iter().find(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::BandFounded));
        let last=events.iter().find(|event|content.runtime.chronicle_name(event.kind)==Some(ChronicleName::GroupDissolved)).and_then(|event|event.actors.first().copied());
        // How it began, and how it stands or how it ended.
        let mut lede=match founded.and_then(|event|event.actors.first()) {
            Some(founder)=>format!("Founded by {} at {} on day {}",self.mention(Ref::Player(*founder)),self.mention(Ref::Location(group.address)),group.founded.day()),
            None=>format!("Founded at {} on day {}",self.mention(Ref::Location(group.address)),group.founded.day()),
        };
        match (group.dissolved,last) {
            (Some(at),Some(last))=>lede.push_str(&format!(" and ended on day {}, when {}, the last to leave, took the purse and the store was cleared.",at.day(),self.mention(Ref::Player(last)))),
            (Some(at),None)=>lede.push_str(&format!(" and ended on day {}.",at.day())),
            (None,_)=>lede.push_str(&format!(" and still together {}, with {} and {} in the purse.",self.moment.when(&world.telling),plural(i64::try_from(group.members.len()).expect("members fit"),"member","members"),super::works::col(i64::from(group.purse)))),
        }
        let (lanes,beyond,dues,joined,left)=self.band_lanes(&events);
        let promises=|name:ChronicleName|events.iter().filter(|event|content.runtime.chronicle_name(event.kind)==Some(name)).count();
        let (sworn,withdrawn,kept)=(promises(ChronicleName::CommitmentProposed),promises(ChronicleName::CommitmentWithdrawn),promises(ChronicleName::CommitmentKept));
        let mut facts=Facts::default().add("Dues",self.say_counted("bands-dues",group.dues,&[]));
        if dues>0 {facts=facts.add("Paid in dues",format!("<span class=\"col-n\">{}</span>",super::works::col(i64::try_from(dues).unwrap_or(i64::MAX))));}
        if joined+left>0 {facts=facts.add("Joined · left",format!("{joined} · {left}"));}
        if sworn+withdrawn+kept>0 {facts=facts.add("Promises sworn · withdrawn · kept",format!("{sworn} · {withdrawn} · {kept}"));}
        // What the lanes do not draw is counted by kind: the store, the purse, the guild's work and the rest are many and alike.
        let counted=self.sheet_ledger(&events);
        let mut entries:Vec<String>=counted.iter().take(LEDGER_KINDS).map(|(kind,count)|self.ledger_entry(*kind,*count)).collect();
        if counted.len()>LEDGER_KINDS {entries.push(format!("{} of other kinds",plural(i64::try_from(counted.len()-LEDGER_KINDS).expect("kinds fit"),"record","records")));}
        let ledger=if entries.is_empty() {String::new()} else {self.say_html("band-ledger",&[("{entries}",escape(&entries.join("; ")))])};
        // The days the lanes stand on, a tick every few.
        let span=world.time.day().max(1);
        let step=if span<=40 {5} else if span<=100 {10} else {30};
        let ticks:Vec<Value>=(0..=span).step_by(step as usize).map(|day|{let at=u64::from(day)*10_000/u64::from(span);context! {day,at=>format!("{}.{:02}",at/100,at%100)}}).collect();
        let body=self.assets.render("band-sheet.html",context! {
            lede=>html(lede),facts_rows=>facts.rows(),members,members_more=>group.members.len().saturating_sub(ROSTER_ROWS),
            store=>group.store.iter().take(STORE_ROWS).map(|lot|context! {name=>html(self.band_goods(&lot.good)),slot=>html(self.say_plain("bands-put-by",&[("{who}",self.mention(Ref::Player(lot.by)))]))}).collect::<Vec<_>>(),
            store_more=>group.store.len().saturating_sub(STORE_ROWS),
            lanes,lanes_more=>beyond,ticks,ended=>last.is_some(),ledger=>html(ledger),
        });
        Entry {kind:"group",eyebrow:"Band".into(),title:self.label(Ref::Group(id)),tip:escape(&tip),body,attrs:String::new()}
    }
}
