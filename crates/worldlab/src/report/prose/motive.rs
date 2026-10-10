//! Measures on the motive digests of the events the page opens a why on: that none of them is built from
//! a plan the event only inherited, that each keeps to its budget, that a decision or a reply the page
//! shows names a reason, and that no row offers a why with nothing in it.
use a2_analysis::motive::{self,Motive};
use a2_content::telling::Frame;
use a2_protocol::ReasonRef;
use crate::storage::SavedRun;
use super::table::{Cell,Report,Row};

/// Which events of a frame a packet reads, and how many to a kind.
#[derive(Clone,Copy,Default)]
pub struct Reading {
    /// Every event of the run, not only those the page opens a why on.
    pub all:bool,
    /// The most notable of each kind in turn, so that one kind that is often told does not fill the packet.
    pub per_kind:bool,
}

/// The digests of the most notable events of one frame that the page opens a why on, as plain text: what was told, then why.
pub fn packet(saved:&SavedRun,frame:Frame,top:usize,reading:Reading)->String {
    use std::fmt::Write;
    let (world,content)=(&saved.world,&saved.content);
    let decisions=a2_analysis::why::Decisions::new(world.players.len(),&saved.decisions);
    let ties=a2_analysis::ties::Ties::new(world,content);
    let notable=a2_analysis::notability::Reckoning::new(world,content);
    let index=motive::CauseIndex::new(world);
    let reader=Motive::new(world,&decisions,&ties,&notable,&index);
    let candidates:Vec<a2_base::ids::EventId>=if reading.all {world.chronicle.iter().filter(|event|!event.actors.is_empty()).map(|event|event.id).collect()} else {super::super::explained(saved)};
    let mut shown:Vec<_>=candidates.into_iter().filter(|id|world.telling.frame(world.chronicle[id.index()].kind)==Some(frame)).collect();
    shown.sort_by_key(|id|(std::cmp::Reverse(notable.parts(id.index()).total()),*id));
    // The most notable event of each kind first, then the rest as they rank.
    if reading.per_kind {
        let mut seen=std::collections::BTreeSet::new();
        let (first,rest):(Vec<_>,Vec<_>)=shown.into_iter().partition(|id|seen.insert(world.chronicle[id.index()].kind));
        shown=first.into_iter().chain(rest).collect();
    }
    let mut out=String::new();
    let mut told=0;
    for id in shown {
        let event=&world.chronicle[id.index()];
        let digest=reader.digest(event);
        if !digest.speaks() {continue;}
        told+=1;
        writeln!(out,"#{} day {} [{}]\n  {}",event.id.0,event.time.day(),content.chronicle_kinds[event.kind.index()].name,a2_analysis::history::recorded_sentence(world,event,&[])).expect("string write");
        for line in &digest.lines {writeln!(out,"  - ({:?}, {}) {}",line.slot,if line.provenance==motive::Provenance::Recorded {"recorded"} else {"worked out again"},line.told.text).expect("string write");}
        out.push('\n');
        if told==top {break;}
    }
    if told==0 {writeln!(out,"no {} event the page opens a why on has a digest that speaks",frame.name()).expect("string write");}
    out
}

pub fn measure(saved:&SavedRun,report:&mut Report) {
    let (world,content)=(&saved.world,&saved.content);
    let decisions=a2_analysis::why::Decisions::new(world.players.len(),&saved.decisions);
    let ties=a2_analysis::ties::Ties::new(world,content);
    let notable=a2_analysis::notability::Reckoning::new(world,content);
    let index=motive::CauseIndex::new(world);
    let reader=Motive::new(world,&decisions,&ties,&notable,&index);
    let shown=super::super::explained(saved);
    let (mut ambient,mut over_budget,mut silent)=(0usize,0usize,0usize);
    let (mut weighed,mut weighed_named,mut listed)=(0usize,0usize,0usize);
    let mut examples:Vec<String>=Vec::new();
    for id in &shown {
        let event=&world.chronicle[id.index()];
        let digest=reader.digest(event);
        ambient+=usize::from(digest.ambient);
        let sentence_cap=digest.lines.iter().any(|line|line.told.text.split_whitespace().count()>motive::MAX_SENTENCE_WORDS);
        over_budget+=usize::from(digest.lines.len()>motive::MAX_SENTENCES||digest.words()>motive::MAX_WORDS||sentence_cap);
        silent+=usize::from(!digest.speaks());
        if matches!(digest.frame,Frame::Chose|Frame::Answered) {
            listed+=1;
            let named=digest.lines.iter().any(|line|line.slot==motive::Slot::Want);
            // A row links to the digest only where it speaks, so a linked one names a reason; the rest are rows with no link.
            if digest.speaks() {weighed+=1;weighed_named+=usize::from(named);}
            else if examples.len()<3 {examples.push(format!("#{} {}",event.id.0,content.chronicle_kinds[event.kind.index()].name));}
        }
    }
    // The data behind it: considerations recorded on kinds that are neither a scored decision nor one of the few that weigh their reasons.
    let mut by_kind=std::collections::BTreeMap::<&str,usize>::new();
    let inherited=world.chronicle.iter().filter(|event|{
        let kind=&content.chronicle_kinds[event.kind.index()];
        let inherits=kind.schema.decided_by.is_none()
            &&!content.runtime.chronicle_name(event.kind).is_some_and(|name|motive::WEIGHED.contains(&name))
            &&event.reasons.iter().any(|reason|matches!(reason.reference,ReasonRef::Consideration {..}));
        if inherits {*by_kind.entry(kind.name.as_str()).or_default()+=1;}
        inherits
    }).count();
    let mut kinds:Vec<_>=by_kind.into_iter().collect();
    kinds.sort_by_key(|(name,count)|(std::cmp::Reverse(*count),*name));
    if !kinds.is_empty() {report.notes.push(format!("considerations are recorded on kinds that are no decision: {}",kinds.iter().take(6).map(|(name,count)|format!("{name} {count}")).collect::<Vec<_>>().join(", ")));}
    report.rows.push(Row::new("motive-ambient","motive lines built from ambient reasons (a plan the event only inherited)","0")
        .value("all",Cell::of(ambient,shown.len())).gate(ambient==0,"P4"));
    report.rows.push(Row::new("motive-inherited-reasons","events recorded with the considerations of a plan though their kind is no decision","0")
        .value("all",Cell::of(inherited,world.chronicle.len())).gate(inherited==0,"P4"));
    report.rows.push(Row::new("motive-budget","digests over four sentences, 75 words, 28 words a sentence","0")
        .value("all",Cell::of(over_budget,shown.len())).gate(over_budget==0,"P4"));
    report.rows.push(Row::new("motive-silent-rows","events a row could open a why on whose digest has nothing to say, so that the row has no link","watch")
        .value("all",Cell::of(silent,shown.len())).watch());
    report.rows.push(Row::new("motive-unlinked-decisions","chosen or answered events in a list whose record names no reason, so that the row has no link","watch")
        .value("all",Cell::of(listed-weighed,listed)).watch());
    report.rows.push(Row::new("motive-named-reason","chosen or answered events the page links a why on whose digest names a reason",if saved.decisions.is_empty() {"every one (without the replayed decisions only the recorded reasons count)"} else {"every one"})
        .value("all",Cell::of(weighed_named,weighed)).gate(weighed_named==weighed,"P4"));
    for example in examples {report.notes.push(format!("a chosen or answered event in a list with no reason on record: {example}"));}
}
