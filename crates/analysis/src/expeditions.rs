//! Expeditions as a history tells them: one outing's lines in order, a raid from its
//! call to what came after, and which outings of a run are worth listing.
use a2_base::SimTime;
use a2_base::ids::{BossId,ChronicleKindId,CommitmentId,EventId,ExpeditionId,FightId,ItemId,LocationId,MonsterId,PatternId,PlayerId,RaidId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::bridge::FightResult;
use a2_sim::expedition::{mark_of,Band,Ending,Expedition,Logged,Mark};
use a2_sim::state::{ChronicleEvent,OStatus};
use crate::verdicts::Verdict;

/// One line of an outing, as it is told.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Line<'a> {
    /// A fight, with what it came to. `fight` is kept or not; whoever tells it asks.
    Fight {time:SimTime,fight:FightId,place:LocationId,monster:MonsterId,count:u16,boss:Option<BossId>,result:FightResult,harm:u32,remedies:u16,xp:u32,col:u32},
    Event {time:SimTime,mark:Mark,event:&'a ChronicleEvent},
}
impl Line<'_> {
    pub fn time(&self)->SimTime {match self {Line::Fight {time,..}|Line::Event {time,..}=>*time}}
}

#[derive(Clone,Copy,Debug)]
pub(crate) struct EventEvidence {
    pub id:EventId,
    pub time:SimTime,
    pub kind:ChronicleKindId,
    pub location:LocationId,
    pub value:i32,
    pub item:Option<ItemId>,
    pub actor:Option<PlayerId>,
}
impl From<&ChronicleEvent> for EventEvidence {
    fn from(event:&ChronicleEvent)->Self {
        Self {id:event.id,time:event.time,kind:event.kind,location:event.location,value:event.value,item:event.item,actor:event.actors.first().copied()}
    }
}

#[derive(Clone,Copy)]
pub(crate) enum EvidenceLine {
    Fight {monster:MonsterId,count:u16,result:FightResult,harm:u32},
    Event {mark:Mark,id:EventId,kind:ChronicleKindId},
}
impl From<Line<'_>> for EvidenceLine {
    fn from(line:Line<'_>)->Self {
        match line {
            Line::Fight {monster,count,result,harm,..}=>Self::Fight {monster,count,result,harm},
            Line::Event {mark,event,..}=>Self::Event {mark,id:event.id,kind:event.kind},
        }
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum PurposeLookup { Unavailable, Absent, Found(crate::verdicts::Purpose) }

/// Which chronicle events name each expedition, found once for a frozen chronicle: reading the chronicle through an outing's whole
/// span for every question asked of the outing is most of what telling outings costs.
pub struct Chronicled {
    /// For each expedition by its place among the run's, the positions in the chronicle of the events that name it, ascending.
    slots:Vec<Vec<u32>>,
    /// The positions of the musterings of raids, in order: the `n`th is the `n`th raid's.
    musterings:Vec<u32>,
    /// The position of the first call to a raid for each promise a call carries.
    calls:std::collections::BTreeMap<CommitmentId,u32>,
    /// The positions of everyone's leaving a raid, ascending.
    departures:Vec<u32>,
    stayed:std::collections::BTreeMap<ExpeditionId,Vec<(SimTime,LocationId,PlayerId)>>,
    evidence:Vec<(u32,EventEvidence)>,
    positional:bool,
    purposes:Option<std::collections::BTreeMap<PlayerId,Vec<(SimTime,Option<i32>)>>>,
}
impl Chronicled {
    pub fn of(world:&World)->Self { Self::build(world,None,None) }

    pub(crate) fn with_purposes(world:&World,content:&Content)->Self { Self::build(world,Some(content),None) }

    pub(crate) fn with_purposes_view(world:&World,content:&Content,view:&a2_model::chronicle::ChronicleViewCell<'_>)->Self { Self::build(world,Some(content),Some(view)) }

    fn build(world:&World,content:Option<&Content>,view:Option<&a2_model::chronicle::ChronicleViewCell<'_>>)->Self {
        let kind=content.filter(|_|world.expeditions.iter().any(|outing|outing.purpose.is_none() && outing.raid().is_none()))
            .and_then(|content|content.runtime.chronicle(ChronicleName::IntentionChange));
        let mut previous=None;
        let mut count=0usize;
        let runtime=&world.content.runtime;
        let (formed,announced,left)=(runtime.chronicle(ChronicleName::RaidFormed),runtime.chronicle(ChronicleName::RaidAnnounced),runtime.chronicle(ChronicleName::RaidLeft));
        let party_left=runtime.chronicle(ChronicleName::PartyLeft);
        let referenced:std::collections::BTreeSet<u32>=world.expeditions.iter().filter_map(|outing|outing.detail.as_ref()).flat_map(|detail|detail.log.iter()).filter_map(|entry|match entry.what {Logged::Event {event,..}=>Some(event.0),_=>None}).collect();
        let mut found=Self {slots:Vec::new(),musterings:Vec::new(),calls:Default::default(),departures:Vec::new(),stayed:Default::default(),evidence:Default::default(),positional:true,purposes:kind.map(|_|Default::default())};
        crate::walk::for_each_event(world,view,|position,event| {
            count=position+1;
            if let Some(purposes)=found.purposes.as_mut() {
                if event.id.index()!=position || previous.is_some_and(|time|time>event.time) || world.chronicle.get(position).is_some_and(|resident|!std::ptr::eq(resident,event) && resident!=event) {
                    found.purposes=None;
                } else if Some(event.kind)==kind && let Some(actor)=event.actors.first() {
                    purposes.entry(*actor).or_default().push((event.time,event.second));
                }
            }
            previous=Some(event.time);
            let position=u32::try_from(position).expect("chronicle fits");
            found.positional &= event.id.0==position;
            let relevant=event.expedition.and_then(|id|world.expedition(id)).is_some_and(|outing|event.time>=outing.started && event.time<=outing.ended.unwrap_or(world.time));
            if relevant || referenced.contains(&position) {found.evidence.push((position,EventEvidence::from(event)));}
            if let Some(expedition)=event.expedition {
                if found.slots.len()<=expedition.index() {found.slots.resize_with(expedition.index()+1,Vec::new);}
                found.slots[expedition.index()].push(position);
            }
            if (Some(event.kind)==left || Some(event.kind)==party_left) && let (Some(expedition),Some(who))=(event.expedition,event.actors.first()) {
                found.stayed.entry(expedition).or_default().push((event.time,event.location,*who));
            }
            if Some(event.kind)==formed {found.musterings.push(position);}
            else if Some(event.kind)==announced {if let Some(call)=event.commitment {found.calls.entry(call).or_insert(position);}}
            else if Some(event.kind)==left {found.departures.push(position);}
        });
        if count!=world.chronicle.len() {found.purposes=None;}
        found
    }

    pub(crate) fn purpose(&self,content:&Content,outing:&Expedition)->PurposeLookup {
        let Some(purposes)=self.purposes.as_ref() else {return PurposeLookup::Unavailable;};
        if let Some(method)=outing.purpose {return PurposeLookup::Found(crate::verdicts::Purpose::Recorded(method));}
        let events=purposes.get(&outing.leader).map(Vec::as_slice).unwrap_or_default();
        let end=events.partition_point(|(time,_)|*time<=outing.started);
        let method=events[..end].last().filter(|(time,_)|outing.started.0-time.0<=2*1440).and_then(|(_,method)|*method);
        crate::verdicts::inferred_purpose(content,method).map_or(PurposeLookup::Absent,PurposeLookup::Found)
    }

    /// Every chronicle event that names an expedition, in order.
    /// The returned references require those events to be resident in the chronicle.
    pub fn events<'a>(&self,world:&'a World,expedition:&Expedition)->Vec<&'a ChronicleEvent> {
        let until=expedition.ended.unwrap_or(world.time);
        self.slots.get(expedition.id.index()).map_or_else(Vec::new,|slots|slots.iter().map(|slot|&world.chronicle[*slot as usize])
            .filter(|event|event.time>=expedition.started&&event.time<=until).collect())
    }

    pub(crate) fn visit_events(&self,world:&World,expedition:&Expedition,mut visit:impl FnMut(&ChronicleEvent)->bool) {
        let until=expedition.ended.unwrap_or(world.time);
        let mut reader=world.chronicle.reader();
        for slot in self.slots.get(expedition.id.index()).into_iter().flatten() {
            let event=reader.get(*slot as usize).expect("indexed event exists");
            if event.time>=expedition.started&&event.time<=until&&!visit(event) {break;}
        }
    }

    pub(crate) fn visit_lines(&self,world:&World,content:&Content,expedition:&Expedition,mut visit:impl FnMut(Line<'_>)) {
        match &expedition.detail {
            Some(detail)=>{
                let mut reader=world.chronicle.reader();
                for entry in &detail.log {
                    match entry.what {
                        Logged::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col}=>visit(Line::Fight {time:entry.time,fight,place,monster,count,boss,result,harm,remedies,xp,col}),
                        Logged::Event {mark,event}=>visit(Line::Event {time:entry.time,mark,event:reader.get(event.index()).expect("logged event exists")}),
                    }
                }
            }
            None=>self.visit_events(world,expedition,|event| {
                if let Some(mark)=content.runtime.chronicle_name(event.kind).and_then(mark_of) {visit(Line::Event {time:event.time,mark,event});}
                true
            }),
        }
    }

    pub(crate) fn projected(&self)->bool {self.positional}

    fn at(&self,position:u32)->Option<&EventEvidence> {
        self.evidence.binary_search_by_key(&position,|(at,_)|*at).ok().map(|at|&self.evidence[at].1)
    }

    pub(crate) fn evidence(&self,id:EventId)->EventEvidence {
        *self.at(id.0).expect("indexed outing evidence exists")
    }

    pub(crate) fn visit_world_lines(&self,world:&World,content:&Content,outing:&Expedition,mut visit:impl FnMut(EvidenceLine)) {
        match &outing.detail {
            Some(detail)=>for entry in &detail.log {
                match entry.what {
                    Logged::Fight {monster,count,result,harm,..}=>visit(EvidenceLine::Fight {monster,count,result,harm}),
                    Logged::Event {mark,event}=>{let event=self.evidence(event);visit(EvidenceLine::Event {mark,id:event.id,kind:event.kind});},
                }
            },
            None=>for slot in self.slots.get(outing.id.index()).into_iter().flatten() {
                if let Some(event)=self.at(*slot) && event.time>=outing.started && event.time<=outing.ended.unwrap_or(world.time)
                    && let Some(mark)=content.runtime.chronicle_name(event.kind).and_then(mark_of) {
                    visit(EvidenceLine::Event {mark,id:event.id,kind:event.kind});
                }
            },
        }
    }

    pub(crate) fn world_injury(&self,world:&World,content:&Content,outing:&Expedition)->Option<EventId> {
        self.slots.get(outing.id.index()).into_iter().flatten().filter_map(|slot|self.at(*slot)).find(|event|
            event.time>=outing.started && event.time<=outing.ended.unwrap_or(world.time) && content.runtime.chronicle_name(event.kind)==Some(ChronicleName::LastingInjury)).map(|event|event.id)
    }

    /// Who went on an outing: those it was made up of, less those recorded leaving the party or the raid where it began, in the minute it set
    /// out. They were on the call and never went anywhere, so they are neither among those who came back nor among those who did not.
    pub fn went(&self,world:&World,expedition:&Expedition)->Vec<PlayerId> {
        let until=expedition.ended.unwrap_or(world.time);
        let stayed=self.stayed.get(&expedition.id);
        let went:Vec<PlayerId>=expedition.members.iter().copied().filter(|member|!stayed.is_some_and(|stayed|stayed.iter().any(|(time,place,who)|*time==expedition.started && *time<=until && *place==expedition.origin && who==member))).collect();
        // An outing everyone left was still made by its leader.
        if went.is_empty() {vec![expedition.leader]} else {went}
    }

    /// The lines of an outing in the order they happened. One whose log was kept is told
    /// from it. One whose log was not kept is told from the chronicle events that name it:
    /// its arrivals and whatever else a log would hold. Its fights are not among them,
    /// because a fight that was not kept left nothing that says what it came to; they are in
    /// its tally.
    /// The returned event references require the referenced events to be resident in the chronicle.
    pub fn lines<'a>(&self,world:&'a World,content:&Content,expedition:&Expedition)->Vec<Line<'a>> {
        match &expedition.detail {
            Some(detail)=>detail.log.iter().map(|entry|match entry.what {
                Logged::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col}=>Line::Fight {time:entry.time,fight,place,monster,count,boss,result,harm,remedies,xp,col},
                Logged::Event {mark,event}=>Line::Event {time:entry.time,mark,event:&world.chronicle[event.index()]},
            }).collect(),
            None=>self.events(world,expedition).into_iter().filter_map(|event|content.runtime.chronicle_name(event.kind).and_then(mark_of).map(|mark|Line::Event {time:event.time,mark,event})).collect(),
        }
    }
}

/// Writes `expedition.*`, `trap.*`, `room.*` and `chance.*`.
pub fn measure(world:&World,content:&Content,values:&mut std::collections::BTreeMap<String,i64>) { measure_with_view(world,content,values,None) }

/// As `measure`, reading the chronicle through the batch view when one is at hand.
pub(crate) fn measure_with_view(world:&World,content:&Content,values:&mut std::collections::BTreeMap<String,i64>,view:Option<&a2_model::chronicle::ChronicleViewCell<'_>>) {
    let counts=&world.outings;
    let mut put=|name:String,value:i64|{values.insert(name,value);};
    put("expedition.begun".into(),i64::from(world.expedition_count));
    put("expedition.ended".into(),i64::from(counts.ended));
    put("expedition.out".into(),world.expeditions.iter().filter(|expedition|expedition.open()).count() as i64);
    put("expedition.kept".into(),world.expeditions.iter().filter(|expedition|!expedition.open()).count() as i64);
    put("expedition.told".into(),world.told.len() as i64);
    for (name,count) in ["1","2","3-4","5-plus"].iter().zip(counts.sizes) {put(format!("expedition.size.{name}"),i64::from(count));}
    for (depth,count) in counts.depths.iter().enumerate() {put(format!("expedition.depth.{depth}"),i64::from(*count));}
    for (name,count) in ["home","turned-back","fled","wiped-out","boss-fell"].iter().zip(counts.endings) {put(format!("expedition.ending.{name}"),i64::from(count));}
    put("expedition.fights".into(),i64::from(counts.fights));
    put("expedition.lost".into(),i64::from(counts.lost));
    put("expedition.col".into(),i64::from(counts.col));
    put("expedition.minutes_mean".into(),if counts.ended==0 {0} else {a2_base::fixed::mul_div(i64::from(counts.minutes),1,i64::from(counts.ended))});
    put("expedition.raids".into(),world.expeditions.iter().filter(|expedition|expedition.raid().is_some()).count() as i64);
    // What the run holds of them, as the memory bound counts it.
    let bytes:usize=world.expeditions.iter().map(|expedition|size_of::<Expedition>()+4*(expedition.members.len()+expedition.lost.len())+expedition.detail.as_ref().map_or(0,|detail|56+8*detail.path.len()+36*detail.log.len())).sum();
    put("expedition.state_bytes_per_player".into(),a2_base::fixed::mul_div(bytes as i64,1,(world.players.len() as i64).max(1)));
    if content.traps.is_empty()&&content.hidden_rooms.is_empty()&&content.chances.is_empty() {return;}
    let total=|of:&dyn Fn(&a2_sim::dungeon::TrapState)->u16|world.traps.iter().map(|trap|i64::from(of(trap))).sum::<i64>();
    put("trap.set".into(),content.traps.len() as i64);
    put("trap.sprung".into(),total(&|trap|trap.sprung));put("trap.spotted".into(),total(&|trap|trap.spotted));put("trap.disarmed".into(),total(&|trap|trap.disarmed));
    for kind in a2_content::TrapKind::ALL {
        put(format!("trap.sprung.{}",kind.name()),content.traps.iter().filter(|trap|trap.kind==*kind).map(|trap|i64::from(world.traps[trap.id.index()].sprung)).sum());
    }
    let died=content.runtime.chronicle(ChronicleName::Death);
    let chances=[(a2_content::ChanceKind::Stranger,ChronicleName::ChanceStranger),(a2_content::ChanceKind::Collapse,ChronicleName::ChanceCollapse),(a2_content::ChanceKind::Spring,ChronicleName::ChanceSpring),(a2_content::ChanceKind::Cache,ChronicleName::ChanceCache),(a2_content::ChanceKind::Meeting,ChronicleName::ChanceMeeting)];
    let chance_events=chances.map(|(_,name)|content.runtime.chronicle(name));
    let mut chance_counts=[0i64;5];let mut trap_deaths=0i64;
    crate::walk::for_each_event(world,view,|_,event| {
        if Some(event.kind)==died&&crate::medicine::death_cause(content,event.value)==Some("trap") {trap_deaths+=1;}
        for (kind,count) in chance_events.iter().zip(&mut chance_counts) {if Some(event.kind)==*kind {*count+=1;}}
    });
    put("trap.deaths".into(),trap_deaths);
    put("trap.known_by".into(),content.runtime.fact(a2_content::runtime::FactName::TrapSet).map_or(0,|kind|world.players.iter().filter(|player|player.beliefs.iter().any(|belief|belief.key.kind==kind)).count() as i64));
    put("room.hidden".into(),content.hidden_rooms.len() as i64);
    put("room.found".into(),world.rooms.iter().filter(|room|room.found.is_some()).count() as i64);
    put("room.emptied".into(),world.rooms.iter().filter(|room|room.emptied).count() as i64);
    for ((kind,_),count) in chances.into_iter().zip(chance_counts) {put(format!("chance.{}",kind.name()),count);}
}

/// What a trap is called in a sentence: its kind's title, in lower case ("pit", "dart trap").
pub fn trap_words(content:&Content,value:i32)->String {
    usize::try_from(value).ok().and_then(|at|content.traps.get(at)).and_then(|trap|content.trap_kind(trap.kind)).map_or_else(||"trap".to_owned(),|kind|kind.title.to_lowercase())
}
/// What a hidden room is called in a sentence: its name, as words ("dry cistern").
pub fn room_words(content:&Content,value:i32)->String {
    usize::try_from(value).ok().and_then(|at|content.hidden_rooms.get(at)).map_or_else(||"hidden room".to_owned(),|room|room.name.replace('-'," "))
}

/// Whether an outing was a retreat: it fled, or it turned back and brought nothing home. One that turned back
/// with takings, a find or a boss's fall behind it came home, and is not called a retreat. `verdict` is how the outing went.
pub fn retreated(expedition:&Expedition,verdict:Option<Verdict>)->bool {
    match expedition.ending {
        Ending::Fled=>true,
        Ending::TurnedBack(_)=>!verdict.is_some_and(Verdict::paid),
        _=>false,
    }
}

/// How an expedition ended, in a word for a badge and a phrase for a sentence. `verdict` is how the outing went:
/// it decides whether turning back was a retreat.
pub fn ending_words(world:&World,content:&Content,expedition:&Expedition,verdict:Option<Verdict>)->(&'static str,String) {
    let say=|name:&str,values:&[(&str,&str)]| {
        let mut text=world.telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text.clone();
        for (token,value) in values {text=text.replace(token,value);}
        text
    };
    if expedition.open() {return ("out",say("expedition-ending-out",&[]));}
    match expedition.ending {
        Ending::Home=>("home",say("expedition-ending-home",&[])),
        Ending::TurnedBack(why)=>{
            let why=say(match why {
                a2_sim::expedition::Why::Hurt=>"expedition-why-hurt",
                a2_sim::expedition::Why::PackFull=>"expedition-why-pack",
                a2_sim::expedition::Why::RemediesGone=>"expedition-why-remedies",
                a2_sim::expedition::Why::LostSomeone=>"expedition-why-lost",
                a2_sim::expedition::Why::Nerve=>"expedition-why-nerve",
                a2_sim::expedition::Why::Trapped=>"expedition-why-trapped",
            },&[]);
            if retreated(expedition,verdict) {("turned-back",say("expedition-ending-turned",&[("{why}",&why)]))} else {("home",say("expedition-ending-home-with",&[("{why}",&why)]))}
        },
        Ending::Fled=>("fled",say("expedition-ending-fled",&[])),
        Ending::WipedOut=>("wiped-out",say("expedition-ending-wiped",&[])),
        Ending::BossFell(boss)=>("boss-fell",say("expedition-ending-boss",&[("{boss}",&content.bosses[boss.index()].name)])),
    }
}

/// Why an outing is on the page's list.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Note {Raid,Deepest,Deadliest,Richest,Finds}
impl Note {
    pub const ALL:[Note;5]=[Note::Raid,Note::Deepest,Note::Deadliest,Note::Richest,Note::Finds];
    pub fn title(self)->&'static str {match self {Note::Raid=>"Fights with a boss",Note::Deepest=>"The furthest down",Note::Deadliest=>"The deadliest",Note::Richest=>"The richest",Note::Finds=>"What was found"}}
    pub fn name(self)->&'static str {match self {Note::Raid=>"raid",Note::Deepest=>"deepest",Note::Deadliest=>"deadliest",Note::Richest=>"richest",Note::Finds=>"finds"}}
}

/// The fewest people a raid's march carries to be listed when it neither brought down its
/// boss nor lost anyone: the raid call is signed by one person as often as by a company,
/// and a lone signer who walks out and home again is an errand, not an assault.
pub const RAID_COMPANY:usize=3;
/// The fewest people an outing loses to be listed as the deadliest: one death is the
/// ordinary price of going out alone and is on that person's own story.
pub const DEADLIEST_LOST:usize=2;
/// The fewest hidden things one outing finds to be listed for its finds. Most outings that
/// find anything find one or two; a chest is not a find.
pub const FINDS_LEAST:u8=3;

/// The outings of a run worth listing, by why: the raids that brought down their boss,
/// lost someone or went in force, and under each other heading the `per` that lead it
/// among the outings that began in the stretch `tells` covers. The deepest and the richest
/// are the best of the stretch itself and not records set against every earlier outing: a
/// record list is filled by the first days of a run, when anything is a first. Equal
/// measures go to the outing that took more, then to the earlier. None is listed under a
/// heading it has nothing of.
pub fn notable(world:&World,content:&Content,chronicled:&Chronicled,tells:impl Fn(SimTime)->bool,per:usize)->Vec<(Note,ExpeditionId)> {
    let depth=|expedition:&Expedition|->u64 {if expedition.depth==0 {0} else {u64::from(content.runtime.floor_of(expedition.deepest))*1000+u64::from(expedition.depth)}};
    let col=|expedition:&Expedition|u64::from(expedition.tally.col);
    // An outing still out has no story yet, and nothing is listed twice: it stands under the first heading it earns.
    let told:Vec<&Expedition>=world.expeditions.iter().filter(|expedition|tells(expedition.started)&&!expedition.open()).collect();
    let mut listed=Vec::new();
    for note in Note::ALL {
        // What ranks an outing under a heading, or nothing when it does not qualify for it.
        let measure=|expedition:&Expedition|->Option<(u64,u64,u64)> {
            let fights=u64::from(expedition.tally.fights());
            match note {
                // A boss brought down first, then the dead, then the size of the company and the fights it fought.
                // Whoever brought a boss down is listed here, a lone fighter too; a raid that did not is listed for its dead or its size.
                Note::Raid=>{
                    let fell=matches!(expedition.ending,Ending::BossFell(_));
                    let heads=chronicled.went(world,expedition).len();
                    let in_force=expedition.raid().is_some()&&(!expedition.lost.is_empty()||heads>=RAID_COMPANY);
                    (fell||in_force).then_some((u64::from(fell)*(1<<32)+expedition.lost.len() as u64,heads as u64,fights))
                }
                // Higher floors over lower, then how far down; of two as deep, the one that took more.
                Note::Deepest=>(depth(expedition)>0).then(||(depth(expedition),col(expedition)+u64::from(expedition.tally.xp),0)),
                Note::Deadliest=>(expedition.lost.len()>=DEADLIEST_LOST).then(||(expedition.lost.len() as u64,0,0)),
                // What a boss paid is told with the boss, not as the richest of the stretch's hunting.
                Note::Richest=>(col(expedition)>0&&!matches!(expedition.ending,Ending::BossFell(_))).then(||(col(expedition),0,0)),
                Note::Finds=>(expedition.tally.finds>=FINDS_LEAST).then(||(u64::from(expedition.tally.finds),u64::from(expedition.tally.chests),0)),
            }
        };
        let mut ranked:Vec<_>=told.iter().filter(|expedition|!listed.iter().any(|(_,known)|*known==expedition.id)).filter_map(|expedition|measure(expedition).map(|measured|(measured,expedition.id))).collect();
        ranked.sort_by_key(|(measured,id)|(std::cmp::Reverse(*measured),*id));
        // The furthest down is a place and the outing there that took most; three outings to one place are not three furthest.
        if note==Note::Deepest {
            let mut places=Vec::new();
            ranked.retain(|(_,id)|{let place=world.expedition(*id).map(|expedition|expedition.deepest);let new=!places.contains(&place);places.push(place);new});
        }
        ranked.truncate(per);
        listed.extend(ranked.into_iter().map(|(_,id)|(note,id)));
    }
    listed
}

/// A raid from its call to what came after its last march.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RaidStory<'a> {
    pub raid:RaidId,pub boss:BossId,
    /// The call it mustered from, when the chronicle holds its mustering.
    pub call:Option<CommitmentId>,pub announced:Option<&'a ChronicleEvent>,pub mustered:Option<&'a ChronicleEvent>,
    /// Everyone who put their name to the call, with what became of the promise.
    pub signed:Vec<(PlayerId,OStatus)>,
    /// Who was there when it mustered.
    pub came:Vec<PlayerId>,
    /// The plan it agreed at the muster: for each phase it had word of, the pattern
    /// believed, how sure, and the pattern the boss in truth has there.
    pub plan:Vec<(u16,i32,i32,Option<PatternId>)>,
    /// Each time it set out, in order.
    pub marches:Vec<ExpeditionId>,
    /// Who left it before it was over.
    pub left:Vec<&'a ChronicleEvent>,
}

/// The `n`th mustering in the chronicle is the `n`th raid: a raid is made where its
/// mustering is recorded, and nowhere else.
pub fn raid_story<'a>(world:&'a World,content:&Content,chronicled:&Chronicled,raid:RaidId)->RaidStory<'a> {
    let record=&world.raids[raid.index()];
    let mustered=chronicled.musterings.get(raid.index()).map(|position|&world.chronicle[*position as usize]);
    let call=mustered.and_then(|event|event.commitment);
    let announced=call.and_then(|call|chronicled.calls.get(&call)).map(|position|&world.chronicle[*position as usize]);
    let signed=call.map(|call|world.standing.commitments.get(call.index()).expect("commitment ID is valid").obligations.iter().map(|duty|(duty.who,duty.status.clone())).collect()).unwrap_or_default();
    let came=mustered.map(|event|event.actors.clone()).unwrap_or_default();
    let phases=&content.bosses[record.boss.index()].phases;
    // A raid keeps no frozen plan: what its members now hold is the nearest reading of it.
    let plan=world.boss_preparation(record.boss,&record.members).iter().map(|&(phase,pattern,confidence)|(phase,pattern,i32::from(confidence.get()),phases.get(usize::from(phase.saturating_sub(1))).map(|phase|phase.pattern))).collect();
    let marches:Vec<ExpeditionId>=world.expeditions.iter().filter(|expedition|matches!(expedition.company,Band::Raid {raid:of,..} if of==raid)).map(|expedition|expedition.id).collect();
    // Leaving a raid is told of whoever left; it is this raid's when they were of it and it had mustered and not yet ended.
    let (from,until)=(mustered.map_or(SimTime::ZERO,|event|event.time),marches.last().and_then(|id|world.expedition(*id)).and_then(|expedition|expedition.ended).unwrap_or(world.time));
    let departures=chronicled.departures.partition_point(|position|world.chronicle[*position as usize].time<from);
    let left=chronicled.departures[departures..].iter().map(|position|&world.chronicle[*position as usize]).take_while(|event|event.time<=until)
        .filter(|event|event.actors.first().is_some_and(|who|came.contains(who))).collect();
    RaidStory {raid,boss:record.boss,call,announced,mustered,signed,came,plan,marches,left}
}

/// What happened to an outing's people once it was over, for as long as `minutes` after:
/// who died, who left a party or a raid, what changed hands from the dead.
pub fn aftermath<'a>(world:&'a World,content:&Content,expedition:&Expedition,minutes:u32)->Vec<&'a ChronicleEvent> {
    let Some(ended)=expedition.ended else {return Vec::new();};
    let from=world.chronicle.partition_point(|event|event.time<=ended);
    // What happened on another outing is told on that outing's sheet: a death on the march that followed is not an aftermath of this one.
    world.chronicle.range(from..).take_while(|event|event.time.0<=ended.0.saturating_add(minutes))
        .filter(|event|event.expedition.is_none_or(|other|other==expedition.id))
        .filter(|event|matches!(content.runtime.chronicle_name(event.kind),Some(ChronicleName::PartyLeft|ChronicleName::RaidLeft|ChronicleName::Death|ChronicleName::Grief|ChronicleName::NerveBroken|ChronicleName::ClearMissed))
            &&event.actors.first().is_some_and(|who|expedition.members.contains(who))).collect()
}

/// The fights among an outing's lines by how they ended: won, run from, lost, unresolved.
pub fn fights_by_outcome(lines:&[Line<'_>])->[u32;4] {
    let mut counts=[0u32;4];
    for line in lines {if let Line::Fight {result,..}=line {counts[match result {FightResult::Won=>0,FightResult::Fled=>1,FightResult::Defeated=>2,FightResult::Stalemate=>3}]+=1;}}
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use a2_base::ids::{EventId,PartyId};
    use a2_sim::expedition::{Detail,Tally};
    use a2_sim::state::Life;

    /// Turning back is a retreat only when nothing was brought home: an outing that turned back with takings came home, and the
    /// badge and the sentence say so, while one that came home with nothing turned back.
    #[test]
    fn turning_back_is_a_retreat_only_when_nothing_was_brought_home() {
        use crate::verdicts::Verdict;
        let (content,world)=crate::test_run::twelve_days();
        let mut outing=world.expeditions.iter().find(|outing|!outing.open()).cloned().expect("an ended outing");
        outing.ending=Ending::TurnedBack(a2_sim::expedition::Why::Hurt);
        assert!(retreated(&outing,Some(Verdict::Wasted)) && retreated(&outing,Some(Verdict::Narrow)) && retreated(&outing,None));
        assert!(!retreated(&outing,Some(Verdict::GoodDay)) && !retreated(&outing,Some(Verdict::PaidFor)));
        assert_eq!(ending_words(world,content,&outing,Some(Verdict::Wasted)),("turned-back","turned back, too hurt to go on".to_owned()));
        assert_eq!(ending_words(world,content,&outing,Some(Verdict::GoodDay)),("home","came home, too hurt to go on".to_owned()));
        outing.ending=Ending::Fled;
        assert!(retreated(&outing,Some(Verdict::GoodDay)),"a flight is a retreat whatever it carried off");
        outing.ending=Ending::Home;
        assert!(!retreated(&outing,Some(Verdict::Wasted)));
    }

    /// The shipped pack with five people in it, nobody yet gone anywhere.
    fn shipped()->(Content,World) {
        let mut content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        content.population.count=5;content.population.cast=false;content.resolve_runtime().unwrap();
        let world=crate::test_run::told_world(&content,&a2_battle::BattlePack::default(),1);
        (content,world)
    }
    fn outing(content:&Content,id:u32,company:Band,members:&[u32],deepest:&str,depth:u8,tally:Tally)->Expedition {
        let place=|name:&str|content.locations.iter().find(|place|place.name==name).unwrap().id;
        Expedition {nerve:Vec::new(),id:ExpeditionId(id),started:SimTime(id*100),ended:Some(SimTime(id*100+90)),origin:place("Tolbana"),deepest:place(deepest),depth,leader:PlayerId(members[0]),purpose:None,company,members:members.iter().map(|id|PlayerId(*id)).collect(),lost:Vec::new(),ending:Ending::Home,tally,significance:1,detail:None}
    }

    #[test]
    fn a_life_tells_an_outing_by_how_they_went_how_far_and_how_it_went() {
        let (content,mut world)=shipped();
        let deepest=content.floors[0].locations.iter().copied().filter(|place|content.locations[place.index()].kind==a2_content::LocationKind::Labyrinth).max_by_key(|place|world.depth_of(*place)).unwrap();
        let depth=world.depth_of(deepest);let place=&content.locations[deepest.index()].name;
        let boss=content.floors[0].boss.unwrap();let room=content.bosses[boss.index()].location;
        let boss_depth=world.depth_of(room);let boss_room=&content.locations[room.index()].name;
        let mut delve=outing(&content,0,Band::Party(PartyId(0)),&[1,2,3],place,depth,Tally {won:6,fled:1,sprung:1,chests:1,finds:1,..Tally::default()});
        delve.lost=vec![PlayerId(3)];delve.ending=Ending::TurnedBack(a2_sim::expedition::Why::LostSomeone);
        world.players[3].life=Life::Dead {at:SimTime(50),event:EventId(0)};world.players[3].body.hp=0;
        let name=|id:u32|crate::history::player_name(&world,&content,PlayerId(id)).to_owned();
        let outings=crate::outings::Outings::new(&world,&content);
        let told=|outing:&Expedition,who:u32|outings.tell(outing,Some(PlayerId(who))).map(|(verdict,told)|(verdict,told.text));
        let (verdict,leader)=told(&delve,1).unwrap();
        assert_eq!(verdict,crate::verdicts::Verdict::PaidFor,"someone was lost, and a chest and a find came of it");
        assert!(leader.contains(&format!("leading a party with {}",name(2)))&&leader.contains(&format!("{place}, on level {depth}"))&&leader.contains(&format!("{} did not come back",name(3))),"{leader}");
        let (_,follower)=told(&delve,2).unwrap();
        assert!(follower.contains(&format!("with {}",name(1))),"{follower}");
        let (_,anonymous)=outings.tell(&delve,None).map(|(v,t)|(v,t.text)).unwrap();
        assert!(anonymous.contains(&format!("with {}'s party of 3",name(1))),"{anonymous}");
        let raid=outing(&content,1,Band::Raid {raid:RaidId(0),boss},&[0,1],boss_room,boss_depth,Tally {won:1,..Tally::default()});
        let (_,marched)=told(&raid,0).unwrap();
        assert!(marched.contains(&format!("on the raid against {}",content.bosses[boss.index()].name))&&marched.contains(&format!("{boss_room}, on level {boss_depth}")),"{marched}");
        let walk=outing(&content,2,Band::Alone,&[4],"West Field",0,Tally::default());
        let (verdict,walked)=told(&walk,4).unwrap();
        assert_eq!(verdict,crate::verdicts::Verdict::Uneventful);
        assert!(walked.contains("alone")&&walked.contains("West Field"),"{walked}");
        // A trap and a hidden room are told by what they are.
        let pit=content.traps.iter().find(|trap|trap.kind==a2_content::TrapKind::Pit).unwrap();
        assert_eq!((trap_words(&content,i32::from(pit.id.0)),room_words(&content,0),trap_words(&content,-1)),("pit".to_owned(),"dry cistern".to_owned(),"trap".to_owned()));
    }

    #[test]
    fn the_run_measures_its_outings_its_traps_and_its_rooms_and_lists_the_ones_worth_opening() {
        let (content,mut world)=shipped();
        let levels=||content.floors[0].locations.iter().copied().filter(|place|content.locations[place.index()].kind==a2_content::LocationKind::Labyrinth);
        let deepest=levels().max_by_key(|place|world.depth_of(*place)).unwrap();let first=levels().min_by_key(|place|world.depth_of(*place)).unwrap();
        let boss=content.floors[0].boss.unwrap();let room=content.bosses[boss.index()].location;
        let deep=outing(&content,3,Band::Party(PartyId(0)),&[1,2],&content.locations[deepest.index()].name,world.depth_of(deepest),Tally {won:9,col:900,chests:2,finds:3,..Tally::default()});
        let mut dead=outing(&content,5,Band::Party(PartyId(1)),&[2,3],&content.locations[first.index()].name,world.depth_of(first),Tally {lost:2,sprung:2,..Tally::default()});
        dead.lost=vec![PlayerId(2),PlayerId(3)];dead.ending=Ending::WipedOut;dead.detail=Some(Box::new(Detail::default()));
        for dead in [2,3] {world.players[dead].life=Life::Dead {at:SimTime(550),event:EventId(0)};world.players[dead].body.hp=0;}
        let mut raid=outing(&content,7,Band::Raid {raid:RaidId(0),boss},&[0,4],&content.locations[room.index()].name,world.depth_of(room),Tally {won:1,col:4800,..Tally::default()});
        raid.ending=Ending::BossFell(boss);
        // It took less than the raid and more than the deep one: the richest of what is left once each outing stands under one heading.
        let rich=outing(&content,8,Band::Alone,&[4],"West Field",0,Tally {won:3,col:4000,finds:1,..Tally::default()});
        world.expeditions=vec![deep,dead,raid,rich].into();world.told=vec![ExpeditionId(5)].into();world.expedition_count=40;world.time=SimTime(2000);
        world.outings=a2_sim::shared::Shared::from(a2_sim::expedition::OutingCounts {ended:40,sizes:[30,6,3,1],depths:[33,2,2,1,1,1,0,0],endings:[35,2,1,1,1],fights:120,lost:1,minutes:12000,col:20000});
        world.traps[0].sprung=3;world.traps[1].spotted=2;world.traps[1].disarmed=1;world.rooms[0].found=Some(a2_sim::state::Opening {at:SimTime(10),by:Some(PlayerId(1))});
        let mut values=BTreeMap::new();measure(&world,&content,&mut values);
        let read=|name:&str|values[name];
        assert_eq!((read("expedition.begun"),read("expedition.ended"),read("expedition.out"),read("expedition.kept"),read("expedition.told"),read("expedition.raids")),(40,40,0,4,1,1));
        assert_eq!((read("expedition.size.1"),read("expedition.size.5-plus"),read("expedition.depth.0"),read("expedition.depth.5"),read("expedition.ending.wiped-out"),read("expedition.minutes_mean")),(30,1,33,1,1,300));
        assert_eq!((read("trap.set"),read("trap.sprung"),read("trap.spotted"),read("trap.disarmed"),read("trap.deaths"),read("room.found"),read("room.hidden")),(i64::try_from(content.traps.len()).unwrap(),3,2,1,0,1,i64::try_from(content.hidden_rooms.len()).unwrap()));
        assert_eq!(read(&format!("trap.sprung.{}",content.traps[0].kind.name())),3);
        // What the run holds of them: four records, nine 4 B names, one empty log of 56 B, shared among five.
        assert_eq!(read("expedition.state_bytes_per_player"),(i64::try_from(4*size_of::<Expedition>()).unwrap()+4*9+56)/5);
        // The list: the raids that count, then what leads each heading, the earlier first among equals; nothing under a heading it has nothing of.
        let listed=notable(&world,&content,&Chronicled::of(&world),|_|true,2);
        let under=|note:Note|listed.iter().filter(|(of,_)|*of==note).map(|(_,id)|id.0).collect::<Vec<_>>();
        assert_eq!((under(Note::Raid),under(Note::Deepest),under(Note::Deadliest),under(Note::Richest),under(Note::Finds)),(vec![7],vec![3,5],vec![],vec![8],vec![]),"an outing stands under the first heading it earns, and is listed once");
        assert_eq!(notable(&world,&content,&Chronicled::of(&world),|time|time<SimTime(400),2).iter().map(|(note,id)|(*note,id.0)).collect::<Vec<_>>(),vec![(Note::Deepest,3)],"an outing is listed in the stretch it set out in");
    }

    #[test]
    fn a_raid_is_listed_for_felling_its_boss_losing_someone_or_going_in_force_and_never_for_a_lone_walk() {
        let (content,mut world)=shipped();
        let raid=|id:u32,members:&[u32],tally:Tally|outing(&content,id,Band::Raid {raid:RaidId(0),boss:BossId(0)},members,"Illfang's Chamber",5,tally);
        let errand=raid(1,&[0],Tally::default());
        let company=raid(2,&[0,1,2],Tally {won:2,..Tally::default()});
        let mut costly=raid(3,&[0,1],Tally {lost:1,..Tally::default()});costly.lost=vec![PlayerId(1)];costly.ending=Ending::WipedOut;
        let mut felled=raid(4,&[0],Tally {won:1,..Tally::default()});felled.ending=Ending::BossFell(BossId(0));
        world.expeditions=vec![errand,company,costly,felled].into();
        let raids=|per:usize|notable(&world,&content,&Chronicled::of(&world),|_|true,per).into_iter().filter(|(note,_)|*note==Note::Raid).map(|(_,id)|id.0).collect::<Vec<_>>();
        assert_eq!(raids(9),vec![4,3,2],"a boss's fall first, then a loss, then the company; the lone walk is left out");
        assert_eq!(raids(2),vec![4,3],"a heading is capped");
    }

    fn recorded(content:&Content,world:&mut World,name:ChronicleName,time:u32,actors:&[u32],on:Option<u32>,place:LocationId)->EventId {
        let id=EventId(u32::try_from(world.chronicle.len()).unwrap());
        world.chronicle.push(ChronicleEvent {id,time:SimTime(time),kind:content.runtime.chronicle(name).unwrap(),actors:actors.iter().copied().map(PlayerId).collect(),location:place,reasons:Vec::new(),item:None,commitment:None,value:0,expedition:on.map(ExpeditionId),fact:None,second:None});
        id
    }

    #[test]
    fn outings_preserve_evidence_and_telling_across_sealed_segments() {
        use a2_sim::expedition::{LogEntry,Logged};
        use crate::verdicts::{Beat,Purpose};
        let (content,mut whole)=shipped();
        whole.chronicle.clear();
        let place=content.population.start;
        let method=content.methods.iter().find(|method|!method.says.is_empty()).unwrap().id;
        recorded(&content,&mut whole,ChronicleName::IntentionChange,5,&[0],None,place);
        whole.chronicle.last_mut().unwrap().second=Some(i32::from(method.0));
        let left=recorded(&content,&mut whole,ChronicleName::PartyLeft,10,&[1],Some(0),place);
        let found=recorded(&content,&mut whole,ChronicleName::Discovery,20,&[0],Some(0),place);
        let injury=recorded(&content,&mut whole,ChronicleName::LastingInjury,30,&[0],Some(1),place);
        let recent=recorded(&content,&mut whole,ChronicleName::Discovery,40,&[0],Some(0),place);
        let mut indexed=outing(&content,0,Band::Party(PartyId(0)),&[0,1],"West Field",0,Tally::default());
        indexed.started=SimTime(10);indexed.ended=Some(SimTime(50));indexed.origin=place;
        let mut detailed=indexed.clone();
        detailed.detail=Some(Box::new(Detail {log:vec![LogEntry {time:SimTime(20),what:Logged::Event {mark:Mark::Found,event:found}},LogEntry {time:SimTime(25),what:Logged::Fight {fight:FightId(0),place,monster:MonsterId(0),count:2,boss:None,result:FightResult::Won,harm:25,remedies:0,xp:5,col:10}},LogEntry {time:SimTime(40),what:Logged::Event {mark:Mark::Found,event:recent}}],..Detail::default()}));
        let mut limited=detailed.clone();
        limited.detail.as_mut().unwrap().log.remove(0);
        let mut wounded=outing(&content,1,Band::Alone,&[0],"West Field",0,Tally {wounds:1,harm:400,..Tally::default()});
        wounded.started=SimTime(10);wounded.ended=Some(SimTime(50));wounded.origin=place;
        whole.expeditions=vec![indexed.clone(),wounded.clone()].into();
        let mut sealed=whole.clone();
        sealed.chronicle.seal(2,|event|event.id==left);
        sealed.chronicle.seal(4,|_|false);
        assert!(sealed.chronicle.get(found.index()).is_none()&&sealed.chronicle.get(injury.index()).is_none());
        assert!(sealed.chronicle.get(left.index()).is_some()&&sealed.chronicle.get(recent.index()).is_some());
        let resident=sealed.chronicle.resident();
        let mut shared=sealed.clone();shared.chronicle=sealed.chronicle.copy();
        let expected=crate::outings::Outings::new(&whole,&content);
        let actual=crate::outings::Outings::new(&sealed,&content);
        let shared_teller=crate::outings::Outings::new(&shared,&content);
        assert_eq!(crate::verdicts::purpose(&sealed,&content,&indexed),Some(Purpose::Inferred(method)));
        assert_eq!(actual.chronicled().went(&sealed,&indexed),vec![PlayerId(0)]);
        let mut without_events=sealed.clone();without_events.chronicle.clear();
        assert_eq!(actual.chronicled().went(&without_events,&indexed),vec![PlayerId(0)]);
        let event_ids=|world:&World,chronicled:&Chronicled,outing:&Expedition| {let mut ids=Vec::new();chronicled.visit_events(world,outing,|event| {ids.push(event.id);true});ids};
        assert_eq!(event_ids(&sealed,actual.chronicled(),&indexed),vec![left,found,recent]);
        for outing in [&indexed,&detailed,&limited,&wounded] {
            assert_eq!(actual.judged(outing),expected.judged(outing));
            assert_eq!(shared_teller.judged(outing),expected.judged(outing));
            for viewpoint in [None,Some(PlayerId(0)),Some(PlayerId(1))] {assert_eq!(actual.tell(outing,viewpoint),expected.tell(outing,viewpoint));assert_eq!(shared_teller.tell(outing,viewpoint),expected.tell(outing,viewpoint));}
            assert_eq!(actual.facet(Note::Finds,outing),expected.facet(Note::Finds,outing));
            let lines=|world:&World,chronicled:&Chronicled| {let mut lines=Vec::new();chronicled.visit_lines(world,&content,outing,|line|lines.push(format!("{line:?}")));lines};
            assert_eq!(lines(&sealed,actual.chronicled()),lines(&whole,expected.chronicled()));
            assert_eq!(lines(&whole,expected.chronicled()),expected.chronicled().lines(&whole,&content,outing).iter().map(|line|format!("{line:?}")).collect::<Vec<_>>());
            assert_eq!(event_ids(&sealed,actual.chronicled(),outing),expected.chronicled().events(&whole,outing).iter().map(|event|event.id).collect::<Vec<_>>());
        }
        for outing in [&indexed,&wounded] {
            for viewpoint in std::iter::once(None).chain((0..sealed.players.len()).map(|id|Some(PlayerId(id as u32)))) {
                assert_eq!(actual.judged_world(outing.id),expected.judged(outing));
                assert_eq!(actual.tell_world(outing.id,viewpoint),expected.tell(outing,viewpoint));
            }
        }
        let mut visited=Vec::new();
        actual.chronicled().visit_lines(&sealed,&content,&detailed,|line|visited.push(match line {Line::Event {event,..}=>Some(event.id),Line::Fight {..}=>None}));
        assert_eq!(visited,vec![Some(found),None,Some(recent)]);
        assert_eq!(actual.judged(&indexed).unwrap().beat,Beat::Found(found));
        assert_eq!(actual.judged(&detailed).unwrap().event,Some(found));
        assert_eq!(actual.judged(&limited).unwrap().event,Some(recent));
        assert_eq!(actual.judged(&wounded).unwrap().beat,Beat::Injury(injury));
        assert_eq!(sealed.chronicle.resident(),resident);
        assert!(sealed.chronicle.is_sealed());
    }

    #[test]
    fn purpose_index_matches_reader_and_complete_outing_telling() {
        use crate::verdicts::Purpose;
        let (content,mut whole)=shipped();
        whole.chronicle.clear();
        let place=content.population.start;
        let method=content.methods.iter().find(|method|!method.says.is_empty()).unwrap().id;
        let add=|world:&mut World,time,actors:&[u32],value| {
            recorded(&content,world,ChronicleName::IntentionChange,time,actors,None,place);
            world.chronicle.last_mut().unwrap().second=value;
        };
        add(&mut whole,10,&[0],Some(i32::from(method.0)));
        add(&mut whole,10,&[1,0],Some(i32::from(method.0)));
        add(&mut whole,20,&[0],Some(i32::from(method.0)));
        add(&mut whole,20,&[0],None);
        add(&mut whole,30,&[0],Some(-1));
        add(&mut whole,40,&[0],Some(65536));
        add(&mut whole,50,&[0],Some(i32::from(method.0)));
        add(&mut whole,60,&[],Some(i32::from(method.0)));
        recorded(&content,&mut whole,ChronicleName::Discovery,70,&[1],None,place);
        let starts=[0,10,19,20,29,30,40,49,50,60,70,2930,2931];
        let mut outings:Vec<_>=starts.into_iter().enumerate().map(|(id,start)| {
            let mut outing=outing(&content,id as u32,Band::Alone,&[0],"West Field",0,Tally::default());
            outing.started=SimTime(start);outing.ended=Some(SimTime(start+1));outing
        }).collect();
        let mut other=outings[1].clone();other.id=ExpeditionId(outings.len() as u32);other.leader=PlayerId(1);other.members=vec![PlayerId(1)];outings.push(other);
        let mut recorded_outing=outings[3].clone();recorded_outing.id=ExpeditionId(outings.len() as u32);recorded_outing.purpose=Some(method);outings.push(recorded_outing);
        let mut raid=outings[8].clone();raid.id=ExpeditionId(outings.len() as u32);raid.company=Band::Raid {raid:RaidId(0),boss:BossId(0)};outings.push(raid);
        whole.expeditions=outings.into();
        let mut sealed=whole.clone();sealed.chronicle.seal(4,|event|event.id==EventId(0));sealed.chronicle.seal(8,|_|false);
        let mut retained=sealed.clone();retained.chronicle[0].second=None;
        assert_eq!(crate::verdicts::purpose(&retained,&content,&retained.expeditions[1]),None);
        let mut shared=sealed.clone();let _copy=shared.chronicle.copy();
        add(&mut shared,80,&[0],Some(i32::from(method.0)));
        let mut shared_retained=retained.clone();let _copy=shared_retained.chronicle.copy();
        let mut shifted=whole.clone();shifted.chronicle[2].id=EventId(99);
        let mut nonmonotonic=whole.clone();nonmonotonic.chronicle[8].time=SimTime(55);
        for (world,indexed) in [(&whole,true),(&sealed,true),(&shared,true),(&retained,false),(&shared_retained,false),(&shifted,false),(&nonmonotonic,false)] {
            let teller=crate::outings::Outings::new(world,&content);
            assert_eq!(teller.chronicled().purposes.is_some(),indexed);
            for outing in world.expeditions.iter() {
                let expected=crate::verdicts::purpose(world,&content,outing);
                if indexed {assert_eq!(teller.chronicled().purpose(&content,outing),expected.map_or(PurposeLookup::Absent,PurposeLookup::Found));}
                else {assert_eq!(teller.chronicled().purpose(&content,outing),PurposeLookup::Unavailable);}
                for viewpoint in [None,Some(outing.leader),Some(PlayerId(1))] {
                    assert_eq!(teller.tell_world(outing.id,viewpoint),teller.tell(outing,viewpoint));
                    assert_eq!(teller.tell_world(outing.id,viewpoint),teller.tell(outing,viewpoint));
                }
            }
        }
        let mut malformed=whole.clone();malformed.chronicle[0].id=EventId(1);malformed.chronicle.seal(4,|_|false);
        let teller=crate::outings::Outings::new(&malformed,&content);
        assert!(teller.chronicled().purposes.is_none());
        let outing=&malformed.expeditions[8];
        assert_eq!(teller.tell_world(outing.id,None),teller.tell(outing,None));
        let missing=&malformed.expeditions[0];
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||crate::verdicts::purpose(&malformed,&content,missing))).is_err());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||teller.tell_world(missing.id,None))).is_err());
        let mut truncated=whole.clone();truncated.chronicle.clear();
        for id in [0,1,10,2,2] {
            recorded(&content,&mut truncated,ChronicleName::IntentionChange,10,&[0],None,place);
            truncated.chronicle.last_mut().unwrap().id=EventId(id);
        }
        truncated.chronicle.last_mut().unwrap().kind=content.runtime.chronicle(ChronicleName::Discovery).unwrap();
        truncated.chronicle.seal(2,|_|false);truncated.chronicle.seal(4,|event|event.id==EventId(2));
        let teller=crate::outings::Outings::new(&truncated,&content);
        assert!(teller.chronicled().purposes.is_none());
        let missing=&truncated.expeditions[8];
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||crate::verdicts::purpose(&truncated,&content,missing))).is_err());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||teller.tell_world(missing.id,None))).is_err());
        let mut other_content=content.clone();other_content.methods[method.index()].says="a different goal".into();
        let teller=crate::outings::Outings::new(&whole,&other_content);
        let outing=&whole.expeditions[8];
        let told=teller.tell_world(outing.id,None);
        assert_eq!(told,teller.tell(outing,None));
        assert!(told.unwrap().1.text.contains("a different goal"));
        let mut no_outings=whole.clone();no_outings.expeditions=Vec::new().into();
        assert!(crate::outings::Outings::new(&no_outings,&content).chronicled().purposes.is_none());
        let mut no_inference=whole.clone();
        no_inference.expeditions=vec![whole.expeditions[14].clone(),whole.expeditions[15].clone()].into();
        let teller=crate::outings::Outings::new(&no_inference,&content);
        assert!(teller.chronicled().purposes.is_none());
        for outing in no_inference.expeditions.iter() {
            assert_eq!(teller.chronicled().purpose(&content,outing),PurposeLookup::Unavailable);
            for viewpoint in [None,Some(outing.leader)] {assert_eq!(teller.tell_world(outing.id,viewpoint),teller.tell(outing,viewpoint));}
        }
        let index=Chronicled::with_purposes(&whole,&content);
        let result=|at|match index.purpose(&content,&whole.expeditions[at]) {PurposeLookup::Found(purpose)=>Some(purpose),PurposeLookup::Absent=>None,PurposeLookup::Unavailable=>panic!("index unavailable")};
        assert_eq!(result(0),None);
        assert_eq!(result(1),Some(Purpose::Inferred(method)));
        assert_eq!(result(3),None);
        assert_eq!(result(5),None);
        assert_eq!(result(6),None);
        assert_eq!(result(11),Some(Purpose::Inferred(method)));
        assert_eq!(result(12),None);
        assert_eq!(result(14),Some(Purpose::Recorded(method)));
    }

    #[test]
    fn streamed_verdicts_preserve_all_beats_and_order_on_sealed_chronicles() {
        use a2_sim::expedition::{LogEntry,Logged};
        use crate::verdicts::{Beat,Judged,Met,Ordinary,Verdict,judge};
        let (content,mut whole)=shipped();
        whole.chronicle.clear();
        let place=content.population.start;
        let first=recorded(&content,&mut whole,ChronicleName::Discovery,20,&[0],Some(0),place);
        let second=recorded(&content,&mut whole,ChronicleName::Discovery,30,&[0],Some(0),place);
        let fight=|time,fight,monster,result|LogEntry {time:SimTime(time),what:Logged::Fight {fight:FightId(fight),place,monster:MonsterId(monster),count:2,boss:None,result,harm:50,remedies:0,xp:0,col:0}};
        let event=|id,mark|LogEntry {time:SimTime(25),what:Logged::Event {mark,event:id}};
        let mut base=outing(&content,0,Band::Party(PartyId(0)),&[0,1,2],"West Field",0,Tally::default());
        base.started=SimTime(10);base.ended=Some(SimTime(50));base.origin=place;
        base.detail=Some(Box::new(Detail {log:vec![event(second,Mark::BossFell),event(first,Mark::BossFell),event(second,Mark::Death),event(first,Mark::Death),event(second,Mark::TrapSprung),event(first,Mark::TrapSprung),fight(26,0,0,FightResult::Fled),fight(27,1,1,FightResult::Fled)],..Detail::default()}));
        let mut sealed=whole.clone();sealed.chronicle.seal(1,|_|false);sealed.chronicle.seal(2,|_|false);
        let ordinary=Ordinary::same_everywhere(100,50);
        let indexes=[Chronicled::of(&whole),Chronicled::of(&sealed)];
        let cases=[
            (Ending::BossFell(BossId(0)),Tally::default(),vec![],Judged {verdict:Verdict::Triumph,beat:Beat::BossFell,event:Some(second)}),
            (Ending::Home,Tally {col:900,..Tally::default()},vec![],Judged {verdict:Verdict::GoodDay,beat:Beat::Takings {col:900,xp:0},event:None}),
            (Ending::Home,Tally {col:900,..Tally::default()},vec![PlayerId(2)],Judged {verdict:Verdict::PaidFor,beat:Beat::Lost(PlayerId(2)),event:Some(second)}),
            (Ending::Home,Tally {harm:3000,..Tally::default()},vec![],Judged {verdict:Verdict::Narrow,beat:Beat::Cost {harm:3000,hardest:Some(Met {monster:MonsterId(1),count:2})},event:None}),
            (Ending::Fled,Tally::default(),vec![],Judged {verdict:Verdict::Rout,beat:Beat::Ran(Some(Met {monster:MonsterId(0),count:2})),event:None}),
            (Ending::WipedOut,Tally::default(),vec![PlayerId(2)],Judged {verdict:Verdict::Disaster,beat:Beat::Lost(PlayerId(2)),event:Some(second)}),
            (Ending::TurnedBack(a2_sim::expedition::Why::Trapped),Tally {sprung:1,..Tally::default()},vec![],Judged {verdict:Verdict::Wasted,beat:Beat::Trap,event:Some(second)}),
            (Ending::Home,Tally::default(),vec![],Judged {verdict:Verdict::Uneventful,beat:Beat::Nothing,event:None}),
            (Ending::Home,Tally {chests:1,..Tally::default()},vec![],Judged {verdict:Verdict::GoodDay,beat:Beat::FoundCounted {chests:1,finds:0},event:None}),
            (Ending::Home,Tally {finds:2,..Tally::default()},vec![],Judged {verdict:Verdict::GoodDay,beat:Beat::FoundCounted {chests:0,finds:2},event:None}),
            (Ending::Home,Tally {chests:1,finds:2,..Tally::default()},vec![],Judged {verdict:Verdict::GoodDay,beat:Beat::FoundCounted {chests:1,finds:2},event:None}),
            (Ending::TurnedBack(a2_sim::expedition::Why::Hurt),Tally::default(),vec![],Judged {verdict:Verdict::Wasted,beat:Beat::Turned(a2_sim::expedition::Why::Hurt),event:None}),
        ];
        for (ending,tally,lost,expected) in cases {
            let mut outing=base.clone();outing.ending=ending;outing.tally=tally;outing.lost=lost;
            for (world,index) in [(&whole,&indexes[0]),(&sealed,&indexes[1])] {
                assert_eq!(judge(world,&content,&ordinary,index,&outing),Some(expected));
            }
            assert_eq!(crate::outings::Outings::new(&sealed,&content).tell(&outing,None),crate::outings::Outings::new(&whole,&content).tell(&outing,None));
            outing.id=ExpeditionId(97);
            let mut resident=whole.clone();resident.expeditions=vec![outing.clone()].into();
            let mut segmented=resident.clone();segmented.chronicle.seal(1,|_|false);segmented.chronicle.seal(2,|_|false);
            let mut shared=segmented.clone();shared.chronicle=segmented.chronicle.copy();
            for world in [&resident,&segmented,&shared] {
                let teller=crate::outings::Outings::new(world,&content);
                assert_eq!(teller.judged_world(outing.id),Some(expected));
                assert_eq!(teller.tell_world(outing.id,None),teller.tell(&outing,None));
                let index=Chronicled::of(world);
                let mut without=world.clone();without.chronicle.clear();
                assert_eq!(crate::verdicts::judge_world(&without,&content,&ordinary,&index,&outing),Some(expected));
            }
        }
        let mut found=base.clone();
        found.detail.as_mut().unwrap().log=vec![event(second,Mark::Found),event(first,Mark::Found)];
        for (world,index) in [(&whole,&indexes[0]),(&sealed,&indexes[1])] {
            assert_eq!(judge(world,&content,&ordinary,index,&found),Some(Judged {verdict:Verdict::GoodDay,beat:Beat::Found(second),event:Some(second)}));
        }
        found.id=ExpeditionId(97);
        let mut resident=whole.clone();resident.expeditions=vec![found.clone()].into();
        let mut segmented=resident.clone();segmented.chronicle.seal(1,|_|false);segmented.chronicle.seal(2,|_|false);
        let mut shared=segmented.clone();shared.chronicle=segmented.chronicle.copy();
        for world in [&resident,&segmented,&shared] {
            let teller=crate::outings::Outings::new(world,&content);
            assert_eq!(teller.judged_world(found.id),teller.judged(&found));
            assert_eq!(teller.judged_world(found.id).unwrap().beat,Beat::Found(second));
            assert_eq!(teller.tell_world(found.id,None),teller.tell(&found,None));
            let mut variant=found.clone();variant.detail.as_mut().unwrap().log.reverse();
            assert_eq!(teller.judged(&variant).unwrap().beat,Beat::Found(first));
        }
    }

    #[test]
    fn projected_world_inferred_lines_respect_bounds_and_injury_order() {
        use crate::verdicts::{Beat,Ordinary,judge,judge_world};
        let (content,mut whole)=shipped();whole.chronicle.clear();
        let place=content.population.start;
        recorded(&content,&mut whole,ChronicleName::Discovery,9,&[0],Some(91),place);
        let first=recorded(&content,&mut whole,ChronicleName::Discovery,10,&[0],Some(91),place);
        recorded(&content,&mut whole,ChronicleName::Discovery,50,&[0],Some(91),place);
        recorded(&content,&mut whole,ChronicleName::Discovery,51,&[0],Some(91),place);
        let mut found=outing(&content,91,Band::Alone,&[0],"West Field",0,Tally::default());
        found.started=SimTime(10);found.ended=Some(SimTime(50));
        whole.expeditions=vec![found.clone()].into();
        let mut sealed=whole.clone();sealed.chronicle.seal(2,|_|false);sealed.chronicle.seal(4,|_|false);
        let mut shared=sealed.clone();shared.chronicle=sealed.chronicle.copy();
        let ordinary=Ordinary::same_everywhere(100,50);
        for world in [&whole,&sealed,&shared] {
            let index=Chronicled::of(world);
            let expected=judge(world,&content,&ordinary,&index,&found);
            assert_eq!(expected.unwrap().beat,Beat::Found(first));
            let mut without=world.clone();without.chronicle.clear();
            assert_eq!(judge_world(&without,&content,&ordinary,&index,&found),expected);
            let teller=crate::outings::Outings::new(world,&content);
            assert_eq!(teller.judged_world(found.id),teller.judged(&found));
            assert_eq!(teller.tell_world(found.id,None),teller.tell(&found,None));
            let mut variant=found.clone();variant.started=SimTime(11);
            assert_ne!(teller.judged(&variant),teller.judged_world(found.id));
        }
        let mut irregular=whole.clone();
        irregular.chronicle[0].id=EventId(1);irregular.chronicle[1].id=EventId(0);
        let index=Chronicled::of(&irregular);
        assert!(!index.projected());
        let teller=crate::outings::Outings::new(&irregular,&content);
        assert_eq!(teller.judged_world(found.id),teller.judged(&found));
        assert_eq!(teller.tell_world(found.id,None),teller.tell(&found,None));
        let mut injured=whole.clone();injured.chronicle.clear();
        recorded(&content,&mut injured,ChronicleName::LastingInjury,9,&[0],Some(91),place);
        let injury=recorded(&content,&mut injured,ChronicleName::LastingInjury,10,&[0],Some(91),place);
        recorded(&content,&mut injured,ChronicleName::LastingInjury,50,&[0],Some(91),place);
        found.tally=Tally {wounds:1,harm:100,..Tally::default()};injured.expeditions=vec![found.clone()].into();
        let mut sealed_injury=injured.clone();sealed_injury.chronicle.seal(2,|_|false);
        let mut shared_injury=sealed_injury.clone();shared_injury.chronicle=sealed_injury.chronicle.copy();
        for world in [&injured,&sealed_injury,&shared_injury] {
            let index=Chronicled::of(world);
            let expected=judge(world,&content,&ordinary,&index,&found);
            assert_eq!(expected.unwrap().beat,Beat::Injury(injury));
            let mut without=world.clone();without.chronicle.clear();
            assert_eq!(judge_world(&without,&content,&ordinary,&index,&found),expected);
            let teller=crate::outings::Outings::new(world,&content);
            assert_eq!(teller.tell_world(found.id,None),teller.tell(&found,None));
        }
    }

    #[test]
    fn batch_measures_include_events_across_sealed_segments() {
        let (content,mut world)=shipped();
        world.chronicle.clear();
        let place=content.population.start;
        for name in [ChronicleName::ChanceStranger,ChronicleName::ChanceCollapse,ChronicleName::ChanceStranger,ChronicleName::ChanceSpring] {
            recorded(&content,&mut world,name,0,&[0],None,place);
        }
        recorded(&content,&mut world,ChronicleName::Death,0,&[0],None,place);
        world.chronicle.last_mut().unwrap().value=i32::try_from(content.monsters.len()+content.bosses.len()).unwrap();
        recorded(&content,&mut world,ChronicleName::ChanceCache,0,&[0],None,place);
        let mut whole=BTreeMap::new();measure(&world,&content,&mut whole);
        world.chronicle.seal(1,|_|false);world.chronicle.seal(5,|_|false);
        let mut sealed=BTreeMap::new();measure(&world,&content,&mut sealed);
        assert_eq!(sealed,whole);
        assert_eq!(sealed["trap.deaths"],1);
        assert_eq!(sealed["chance.wounded-stranger"],2);
        assert_eq!(sealed["chance.collapsed-passage"],1);
        assert_eq!(sealed["chance.spring"],1);
        assert_eq!(sealed["chance.cache"],1);
    }

    /// Three mustered and two walked away where it began, as it set out: it was a march of one, and what it counts is of those who went.
    #[test]
    fn those_who_left_where_an_outing_began_as_it_set_out_never_went_and_are_not_counted_among_those_who_did() {
        let (content,mut world)=shipped();
        let boss=content.floors[0].boss.unwrap();
        let march=outing(&content,1,Band::Raid {raid:RaidId(0),boss},&[0,1,2],"Hornet Cave",3,Tally::default());
        let origin=march.origin;
        world.chronicle.clear();
        recorded(&content,&mut world,ChronicleName::RaidLeft,march.started.0,&[1],Some(1),origin);
        recorded(&content,&mut world,ChronicleName::RaidLeft,march.started.0,&[2],Some(1),origin);
        // Someone who left on the way, or left it somewhere else, went.
        let mut later=march.clone();later.members=vec![PlayerId(0),PlayerId(1),PlayerId(2),PlayerId(3)];
        recorded(&content,&mut world,ChronicleName::RaidLeft,march.started.0+30,&[3],Some(1),origin);
        let chronicled=Chronicled::of(&world);
        assert_eq!(chronicled.went(&world,&march),[PlayerId(0)]);
        assert_eq!(chronicled.went(&world,&later),[PlayerId(0),PlayerId(3)]);
        world.expeditions=vec![march].into();
    }

    /// The events that name an outing are those the chronicle records between its start and its end, whichever way they are found.
    #[test]
    fn the_events_that_name_an_outing_are_found_by_expedition_as_by_reading_the_chronicle() {
        let (content,world)=crate::test_run::twelve_days();
        let chronicled=Chronicled::of(world);
        let mut checked=0;
        for outing in &world.expeditions {
            let until=outing.ended.unwrap_or(world.time);
            let scanned:Vec<_>=world.chronicle.iter().filter(|event|event.expedition==Some(outing.id)&&event.time>=outing.started&&event.time<=until).map(|event|event.id).collect();
            assert_eq!(chronicled.events(world,outing).into_iter().map(|event|event.id).collect::<Vec<_>>(),scanned);
            let _=chronicled.lines(world,content,outing);
            checked+=usize::from(!scanned.is_empty());
        }
        assert!(checked>0,"a real run names its outings in the chronicle");
    }

    /// A death on the next march of the same company is told on that march's sheet, not as the aftermath of this one.
    #[test]
    fn what_happened_on_another_outing_is_not_the_aftermath_of_this_one() {
        let (content,mut world)=shipped();
        let boss=content.floors[0].boss.unwrap();
        let first=outing(&content,1,Band::Raid {raid:RaidId(0),boss},&[0,1],"Hornet Cave",3,Tally::default());
        let (origin,ended)=(first.origin,first.ended.unwrap().0);
        world.chronicle.clear();
        let on_the_next=recorded(&content,&mut world,ChronicleName::Death,ended+10,&[0],Some(2),origin);
        let at_home=recorded(&content,&mut world,ChronicleName::Death,ended+20,&[1],None,origin);
        let told:Vec<EventId>=aftermath(&world,&content,&first,1440).into_iter().map(|event|event.id).collect();
        assert_eq!(told,[at_home],"{on_the_next:?} belongs to the outing it was on");
    }

    /// The furthest down is a place, named once; what a boss paid is not the richest of the hunting.
    #[test]
    fn the_furthest_down_names_each_place_once_and_a_boss_falls_under_the_fights_with_a_boss_and_not_the_richest() {
        let (content,mut world)=shipped();
        let boss=content.floors[0].boss.unwrap();
        let levels:Vec<_>=content.floors[0].locations.iter().copied().filter(|place|content.locations[place.index()].kind==a2_content::LocationKind::Labyrinth).collect();
        let (deep,shallow)=(levels.iter().copied().max_by_key(|place|world.depth_of(*place)).unwrap(),levels.iter().copied().min_by_key(|place|world.depth_of(*place)).unwrap());
        let at=|id:u32,place:LocationId,col:u32|outing(&content,id,Band::Party(PartyId(0)),&[1,2],&content.locations[place.index()].name,world.depth_of(place),Tally {col,..Tally::default()});
        // Three outings to the deepest place, and one to a shallower one.
        let mut felled=outing(&content,4,Band::Alone,&[3],&content.locations[shallow.index()].name,world.depth_of(shallow),Tally {won:1,col:9000,..Tally::default()});
        felled.ending=Ending::BossFell(boss);
        world.expeditions=vec![at(1,deep,10),at(2,deep,20),at(3,deep,30),felled].into();
        let listed=notable(&world,&content,&Chronicled::of(&world),|_|true,3);
        let under=|note:Note|listed.iter().filter(|(of,_)|*of==note).map(|(_,id)|id.0).collect::<Vec<_>>();
        assert_eq!(under(Note::Deepest),[3],"one place, once, by the outing there that took most");
        assert_eq!(under(Note::Raid),[4],"a lone fighter who brought a boss down is listed with the boss fights");
        assert!(!under(Note::Richest).contains(&4),"{listed:?}");
    }
}
