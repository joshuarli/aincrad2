//! Expeditions as a history tells them: one outing's lines in order, a raid from its
//! call to what came after, and which outings of a run are worth listing.
use a2_base::SimTime;
use a2_base::ids::{BossId,CommitmentId,ExpeditionId,FightId,LocationId,MonsterId,PatternId,PlayerId,RaidId};
use a2_content::Content;
use a2_content::runtime::ChronicleName;
use a2_sim::World;
use a2_sim::bridge::FightResult;
use a2_sim::expedition::{mark_of,Band,Ending,Expedition,Logged,Mark};
use a2_sim::state::{ChronicleEvent,OStatus};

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

/// Every chronicle event that names an expedition, in order.
pub fn events<'a>(world:&'a World,expedition:&Expedition)->Vec<&'a ChronicleEvent> {
    let from=world.chronicle.partition_point(|event|event.time<expedition.started);
    let until=expedition.ended.unwrap_or(world.time);
    world.chronicle[from..].iter().take_while(|event|event.time<=until).filter(|event|event.expedition==Some(expedition.id)).collect()
}

/// The lines of an outing in the order they happened. One whose log was kept is told
/// from it. One whose log was not kept is told from the chronicle events that name it:
/// its arrivals and whatever else a log would hold. Its fights are not among them,
/// because a fight that was not kept left nothing that says what it came to; they are in
/// its tally.
pub fn lines<'a>(world:&'a World,content:&Content,expedition:&Expedition)->Vec<Line<'a>> {
    match &expedition.detail {
        Some(detail)=>detail.log.iter().map(|entry|match entry.what {
            Logged::Fight {fight,place,monster,count,boss,result,harm,remedies,xp,col}=>Line::Fight {time:entry.time,fight,place,monster,count,boss,result,harm,remedies,xp,col},
            Logged::Event {mark,event}=>Line::Event {time:entry.time,mark,event:&world.chronicle[event.index()]},
        }).collect(),
        None=>events(world,expedition).into_iter().filter_map(|event|content.runtime.chronicle_name(event.kind).and_then(mark_of).map(|mark|Line::Event {time:event.time,mark,event})).collect(),
    }
}

/// How an expedition ended, in a word for a badge and a phrase for a sentence.
pub fn ending_words(content:&Content,expedition:&Expedition)->(&'static str,String) {
    if expedition.open() {return ("out","was still out".into());}
    match expedition.ending {
        Ending::Home=>("home","came home".into()),
        Ending::TurnedBack(why)=>("turned-back",format!("turned back, {}",match why {
            a2_sim::expedition::Why::Hurt=>"too hurt to go on",
            a2_sim::expedition::Why::PackFull=>"with a pack that would hold no more",
            a2_sim::expedition::Why::RemediesGone=>"with nothing left on the belt",
            a2_sim::expedition::Why::LostSomeone=>"having lost one of its own",
            a2_sim::expedition::Why::Trapped=>"after a trap was sprung on it",
        })),
        Ending::Fled=>("fled","was driven off".into()),
        Ending::WipedOut=>("wiped-out","did not come back".into()),
        Ending::BossFell(boss)=>("boss-fell",format!("brought down {}",content.bosses[boss.index()].name)),
    }
}

/// Why an outing is on the page's list.
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum Note {Raid,Deepest,Deadliest,Richest,Finds,Traps}
impl Note {
    pub const ALL:[Note;6]=[Note::Raid,Note::Deepest,Note::Deadliest,Note::Richest,Note::Finds,Note::Traps];
    pub fn title(self)->&'static str {match self {Note::Raid=>"Raids on a boss",Note::Deepest=>"The deepest",Note::Deadliest=>"The deadliest",Note::Richest=>"The richest",Note::Finds=>"What was found",Note::Traps=>"Traps met"}}
    pub fn name(self)->&'static str {match self {Note::Raid=>"raid",Note::Deepest=>"deepest",Note::Deadliest=>"deadliest",Note::Richest=>"richest",Note::Finds=>"finds",Note::Traps=>"traps"}}
}

/// The outings of a run worth listing, by why: every raid that marched, then under each
/// other heading the `per` that lead it, the earlier first among equals. Only outings
/// that began in the stretch `tells` covers are listed, and none under a heading it has
/// nothing of.
pub fn notable(world:&World,content:&Content,tells:impl Fn(SimTime)->bool,per:usize)->Vec<(Note,ExpeditionId)> {
    let told:Vec<&Expedition>=world.expeditions.iter().filter(|expedition|tells(expedition.started)).collect();
    let mut listed=Vec::new();
    for note in Note::ALL {
        let measure=|expedition:&Expedition|->u64 {match note {
            Note::Raid=>u64::from(expedition.raid().is_some()),
            // Higher floors over lower, then how far down.
            Note::Deepest=>if expedition.depth==0 {0} else {u64::from(content.runtime.floor_of(expedition.deepest))*1000+u64::from(expedition.depth)},
            Note::Deadliest=>expedition.lost.len() as u64,
            Note::Richest=>u64::from(expedition.tally.col),
            Note::Finds=>u64::from(expedition.tally.finds)*1000+u64::from(expedition.tally.chests),
            Note::Traps=>u64::from(expedition.tally.sprung)+u64::from(expedition.tally.spotted)+u64::from(expedition.tally.disarmed),
        }};
        let mut ranked:Vec<(u64,ExpeditionId)>=told.iter().map(|expedition|(measure(expedition),expedition.id)).filter(|(measured,_)|*measured>0).collect();
        if note==Note::Raid {ranked.sort_by_key(|(_,id)|*id);} else {ranked.sort_by_key(|(measured,id)|(std::cmp::Reverse(*measured),*id));ranked.truncate(per);}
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
pub fn raid_story<'a>(world:&'a World,content:&Content,raid:RaidId)->RaidStory<'a> {
    let record=&world.raids[raid.index()];
    let of_kind=|name:ChronicleName|content.runtime.chronicle(name);
    let mustered=of_kind(ChronicleName::RaidFormed).and_then(|kind|world.chronicle.iter().filter(|event|event.kind==kind).nth(raid.index()));
    let call=mustered.and_then(|event|event.commitment);
    let announced=call.and_then(|call|of_kind(ChronicleName::RaidAnnounced).and_then(|kind|world.chronicle.iter().find(|event|event.kind==kind&&event.commitment==Some(call))));
    let signed=call.map(|call|world.commitments[call.index()].obligations.iter().map(|duty|(duty.who,duty.status.clone())).collect()).unwrap_or_default();
    let came=mustered.map(|event|event.actors.clone()).unwrap_or_default();
    let phases=&content.bosses[record.boss.index()].phases;
    let plan=record.prepared.iter().map(|&(phase,pattern,confidence)|(phase,pattern,i32::from(confidence.get()),phases.get(usize::from(phase.saturating_sub(1))).map(|phase|phase.pattern))).collect();
    let marches:Vec<ExpeditionId>=world.expeditions.iter().filter(|expedition|matches!(expedition.company,Band::Raid {raid:of,..} if of==raid)).map(|expedition|expedition.id).collect();
    // Leaving a raid is told of whoever left; it is this raid's when they were of it and it had mustered and not yet ended.
    let (from,until)=(mustered.map_or(SimTime::ZERO,|event|event.time),marches.last().and_then(|id|world.expedition(*id)).and_then(|expedition|expedition.ended).unwrap_or(world.time));
    let left=of_kind(ChronicleName::RaidLeft).map(|kind|world.chronicle.iter().filter(|event|event.kind==kind&&event.time>=from&&event.time<=until&&event.actors.first().is_some_and(|who|came.contains(who))).collect()).unwrap_or_default();
    RaidStory {raid,boss:record.boss,call,announced,mustered,signed,came,plan,marches,left}
}

/// What happened to an outing's people once it was over, for as long as `minutes` after:
/// who died, who left a party or a raid, what changed hands from the dead.
pub fn aftermath<'a>(world:&'a World,content:&Content,expedition:&Expedition,minutes:u32)->Vec<&'a ChronicleEvent> {
    let Some(ended)=expedition.ended else {return Vec::new();};
    let from=world.chronicle.partition_point(|event|event.time<=ended);
    world.chronicle[from..].iter().take_while(|event|event.time.0<=ended.0.saturating_add(minutes))
        .filter(|event|matches!(content.runtime.chronicle_name(event.kind),Some(ChronicleName::PartyLeft|ChronicleName::RaidLeft|ChronicleName::Death|ChronicleName::LevelMilestone|ChronicleName::Grief|ChronicleName::NerveBroken|ChronicleName::ClearMissed))
            &&event.actors.first().is_some_and(|who|expedition.members.contains(who))).collect()
}

/// The fights among an outing's lines by how they ended: won, run from, lost, unresolved.
pub fn fights_by_outcome(lines:&[Line<'_>])->[u32;4] {
    let mut counts=[0u32;4];
    for line in lines {if let Line::Fight {result,..}=line {counts[match result {FightResult::Won=>0,FightResult::Fled=>1,FightResult::Defeated=>2,FightResult::Stalemate=>3}]+=1;}}
    counts
}
