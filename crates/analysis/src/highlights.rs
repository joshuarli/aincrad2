//! What a frame tells of itself: which of the things that happened in it are worth a line,
//! and how one landed on the people it happened to.
//!
//! A frame is a life, a tie between two people, an outing. Each thing that happened in it is a
//! candidate scored on four parts (how unusual it was, what it put at stake, how much it can
//! name, and whether a reaction was recorded), less a discount where the same kind of thing
//! about the same object has already been told to an earlier life. Everything here is whole
//! numbers over recorded events and an authored pack: the same chronicle always chooses the
//! same lines.
use a2_base::{SimTime,calibration::highlights as weigh,ids::{ChronicleKindId,EventId,ExpeditionId,LocationId,NerveEntryId,PlayerId,StressCauseId}};
use a2_content::{Content,runtime::ChronicleName};
use a2_sim::state::ChronicleEvent;
use std::collections::BTreeSet;

/// The parts of one candidate's score. `discount` is taken off the sum.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Parts {pub surprise:i32,pub stakes:i32,pub specificity:i32,pub emotion:i32,pub discount:i32}
impl Parts {
    pub fn total(self)->i32 {self.surprise+self.stakes+self.specificity+self.emotion-self.discount}
    /// A significance score (already rare, consequential and weighty by the notability reckoning) as the surprise part.
    pub fn surprise_of(significance:i64)->i32 {i32::try_from((significance/weigh::SURPRISE_DIVISOR).clamp(0,i64::from(weigh::SURPRISE_CAP))).expect("a capped surprise fits")}
    /// What a line that names `named` distinct things beyond who and where is worth.
    pub fn specificity_of(named:usize)->i32 {i32::try_from(named).unwrap_or(i32::MAX).saturating_mul(weigh::SPECIFICITY_EACH).min(weigh::SPECIFICITY_CAP)}
    /// What the earlier tellings of one kind of line about one object cost the next: `earlier` is how many came before it.
    pub fn discount_of(earlier:usize)->i32 {i32::try_from(earlier).unwrap_or(i32::MAX).min(weigh::REPEAT_CAP)*weigh::REPEAT_DISCOUNT}
}

/// One thing that could be told, as the choice sees it. `family` is what the line is about: no two
/// lines of one family are chosen unless they must be told. `order` breaks ties, earliest first.
#[derive(Clone,Copy,Debug)]
pub struct Entry {pub parts:Parts,pub family:u8,pub mandatory:bool,pub order:(u32,u32)}

/// What was chosen, as positions in the entries given: `told` in the order given, and `counted`,
/// the lines that had to be told but did not fit, to be said as a count.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Chosen {pub told:Vec<usize>,pub counted:Vec<usize>}

/// Choose from `entries`: the events that must be told first, the heaviest stakes first and up to
/// `max_mandatory` of them, then the highest scores among the rest that reach `floor`, one to a
/// family, until `max_total` are told. Ties go to the earlier, then to the lower position.
pub fn select(entries:&[Entry],max_mandatory:usize,max_total:usize,floor:i32)->Chosen {
    select_inner(entries,None,max_mandatory,max_total,floor)
}

pub(crate) fn select_by_recall(entries:&[Entry],recall:&[BTreeSet<EventId>],max_mandatory:usize,max_total:usize,floor:i32)->Chosen {
    assert_eq!(entries.len(),recall.len(),"one recall set per highlight");
    select_inner(entries,Some(recall),max_mandatory,max_total,floor)
}

fn select_inner(entries:&[Entry],recall:Option<&[BTreeSet<EventId>]>,max_mandatory:usize,max_total:usize,floor:i32)->Chosen {
    let mut must:Vec<usize>=(0..entries.len()).filter(|at|entries[*at].mandatory).collect();
    must.sort_by_key(|at|(std::cmp::Reverse(entries[*at].parts.stakes),std::cmp::Reverse(entries[*at].parts.total()),entries[*at].order,*at));
    let mut told=Vec::new();
    if let Some(recall)=recall {
        let mut covered=BTreeSet::new();
        while told.len()<max_mandatory {
            let best=must.iter().enumerate().max_by_key(|(_,at)|{
                let newly_covered=recall[**at].difference(&covered).count();
                (newly_covered,entries[**at].parts.stakes,entries[**at].parts.total(),std::cmp::Reverse(entries[**at].order),std::cmp::Reverse(**at))
            }).map(|(position,_)|position);
            let Some(position)=best else {break;};
            let at=must.remove(position);
            covered.extend(recall[at].iter().copied());
            told.push(at);
        }
    }
    for at in must.drain(..) {
        if told.len()>=max_mandatory {break;}
        told.push(at);
    }
    let selected:BTreeSet<usize>=told.iter().copied().collect();
    let counted:Vec<usize>= (0..entries.len()).filter(|at|entries[*at].mandatory&&!selected.contains(at)).collect();
    let mut families:Vec<u8>=told.iter().map(|at|entries[*at].family).collect();
    let mut rest:Vec<usize>=(0..entries.len()).filter(|at|!entries[*at].mandatory).collect();
    rest.sort_by_key(|at|(std::cmp::Reverse(entries[*at].parts.total()),entries[*at].order,*at));
    for at in rest {
        if told.len()>=max_total {break;}
        let entry=&entries[at];
        if entry.parts.total()<floor||families.contains(&entry.family) {continue;}
        families.push(entry.family);told.push(at);
    }
    told.sort_unstable();
    let mut counted=counted;counted.sort_unstable();
    Chosen {told,counted}
}

/// How a person felt about what happened, from one event that is theirs. Each carries the event it
/// was read from, so that a page can show where the feeling is recorded and a gate can refuse one that is not.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Felt {
    /// Their nerve reached a higher level under a cause.
    Strain {who:PlayerId,to:u8,cause:StressCauseId,event:EventId},
    Broke {who:PlayerId,entry:NerveEntryId,cause:StressCauseId,event:EventId},
    Held {who:PlayerId,cause:StressCauseId,event:EventId},
    /// `by` put heart back into `who`.
    Steadied {by:PlayerId,who:PlayerId,event:EventId},
    Eased {who:PlayerId,cause:StressCauseId,event:EventId},
    Mourned {who:PlayerId,of:PlayerId,event:EventId},
}
impl Felt {
    pub fn event(self)->EventId {
        match self {Self::Strain {event,..}|Self::Broke {event,..}|Self::Held {event,..}|Self::Steadied {event,..}|Self::Eased {event,..}|Self::Mourned {event,..}=>event}
    }
    /// The person who felt it.
    pub fn who(self)->PlayerId {
        match self {Self::Strain {who,..}|Self::Broke {who,..}|Self::Held {who,..}|Self::Steadied {who,..}|Self::Eased {who,..}|Self::Mourned {who,..}=>who}
    }
    /// The cause of stress or relief it was read from, where it has one.
    pub fn cause(self)->Option<StressCauseId> {
        match self {Self::Strain {cause,..}|Self::Broke {cause,..}|Self::Held {cause,..}|Self::Eased {cause,..}=>Some(cause),Self::Steadied {..}|Self::Mourned {..}=>None}
    }
    /// Which is told when more than one is recorded near a line: a break, a hold, a mourning, a level crossed, a heartening, a relief.
    fn rank(self)->u8 {
        match self {Self::Broke {..}=>0,Self::Held {..}=>1,Self::Mourned {..}=>2,Self::Strain {..}=>3,Self::Steadied {..}=>4,Self::Eased {..}=>5}
    }
}

/// The level of the nerve ladder a stress figure stands at: how many rungs it has reached.
pub fn nerve_level(content:&Content,stress:i32)->u8 {
    u8::try_from(content.nerve.levels.iter().filter(|level|i32::from(level.at)<=stress).count()).expect("the nerve ladder is short")
}

/// Every event of one person's, in chronicle order, kept so that the events near a moment and the events before one
/// are found without reading the whole life. Chronicle order is time order in a recorded run; where a run's
/// events are not in time order the lookups read the whole life instead and answer the same.
pub struct OwnEvents<'a> {events:Vec<&'a ChronicleEvent>,in_time_order:bool}
impl<'a> OwnEvents<'a> {
    pub fn new(events:impl IntoIterator<Item=&'a ChronicleEvent>)->Self {
        let events:Vec<&ChronicleEvent>=events.into_iter().collect();
        let in_time_order=events.windows(2).all(|pair|pair[0].time<=pair[1].time);
        Self {events,in_time_order}
    }
    /// Every event that can have happened from `from` to `to` minutes: a superset of them where time order is not known.
    fn window(&self,from:u32,to:u32)->&[&'a ChronicleEvent] {
        if !self.in_time_order {return &self.events;}
        let start=self.events.partition_point(|event|event.time.0<from);
        let end=self.events.partition_point(|event|event.time.0<=to);
        &self.events[start..end.max(start)]
    }
    /// The events that come before `event` in chronicle order, or all of them where it is not one of them.
    fn before(&self,event:&ChronicleEvent)->&[&'a ChronicleEvent] {
        let from=if self.in_time_order {self.events.partition_point(|earlier|earlier.time<event.time)} else {0};
        match self.events[from..].iter().position(|earlier|earlier.id==event.id) {Some(at)=>&self.events[..from+at],None=>&self.events}
    }
}

/// The feeling `event` records for `person`, where it records one: a break or a hold of their nerve, a mourning, being put
/// heart back into, a relief, a level of strain newly reached. `own` is every event of the person's.
pub fn felt_of<'a>(content:&Content,person:PlayerId,own:&OwnEvents<'a>,event:&ChronicleEvent)->Option<Felt> {
    felt_with_before(content,person,event,||own.before(event).iter().rev().find(|earlier|earlier.actors.first()==Some(&person)&&matches!(content.runtime.chronicle_name(earlier.kind),Some(ChronicleName::NerveStrained|ChronicleName::NerveEased))).map_or(0,|earlier|earlier.value))
}

fn felt_with_before(content:&Content,person:PlayerId,event:&ChronicleEvent,before:impl FnOnce()->i32)->Option<Felt> {
    let name=content.runtime.chronicle_name(event.kind)?;
    let primary=event.actors.first().copied();
    let cause=event.second.and_then(|id|u16::try_from(id).ok()).map(StressCauseId);
    match name {
        ChronicleName::Broke if primary==Some(person)=>cause.zip(u16::try_from(event.value).ok()).map(|(cause,entry)|Felt::Broke {who:person,entry:NerveEntryId(entry),cause,event:event.id}),
        ChronicleName::Held if primary==Some(person)=>cause.map(|cause|Felt::Held {who:person,cause,event:event.id}),
        ChronicleName::Grief if primary==Some(person)=>event.actors.get(1).map(|of|Felt::Mourned {who:person,of:*of,event:event.id}),
        ChronicleName::Heartened if event.actors.get(1)==Some(&person)=>primary.map(|by|Felt::Steadied {by,who:person,event:event.id}),
        ChronicleName::NerveEased if primary==Some(person)=>cause.map(|cause|Felt::Eased {who:person,cause,event:event.id}),
        ChronicleName::NerveStrained if primary==Some(person)=>{
            let (was,now)=(nerve_level(content,before()),nerve_level(content,event.value));
            cause.filter(|_|now>was).map(|cause|Felt::Strain {who:person,to:now,cause,event:event.id})
        }
        _=>None,
    }
}

/// Whether an event happened in the place or on the outing that `anchor` did.
pub fn is_there(event:&ChronicleEvent,anchor:&ChronicleEvent)->bool {event.location==anchor.location||event.expedition.is_some()&&event.expedition==anchor.expedition}

/// The feeling of `person` recorded close to `anchor`: an event of their own, from `FELT_BEFORE_MINUTES`
/// before it to `FELT_AFTER_MINUTES` after. One in the same place or outing is told first, and is the only kind a
/// line may say happened "there"; one at another place in that hour is told as around then. `own` is every
/// event of the person's, in chronicle order. Nothing is read from anywhere else, and a person with
/// no such event has no felt clause. `sayable` says which feelings the pack has words for.
pub fn felt_near<'a>(content:&Content,person:PlayerId,own:&OwnEvents<'a>,anchor:&ChronicleEvent,sayable:impl Fn(&Felt)->bool)->Option<Felt> {
    let (from,to)=(anchor.time.0.saturating_sub(weigh::FELT_BEFORE_MINUTES),anchor.time.0.saturating_add(weigh::FELT_AFTER_MINUTES));
    let near=|event:&ChronicleEvent|event.id!=anchor.id&&(from..=to).contains(&event.time.0);
    let mut found:Vec<(Felt,SimTime,bool)>=Vec::new();
    for event in own.window(from,to).iter().copied().filter(|event|near(event)) {
        if let Some(felt)=felt_of(content,person,own,event).filter(|felt|sayable(felt)) {found.push((felt,event.time,is_there(event,anchor)));}
    }
    found.into_iter().min_by_key(|(felt,time,there)|(!*there,felt.rank(),*time,felt.event())).map(|(felt,..)|felt)
}

#[derive(Clone,Copy)]
pub(crate) struct FeelingAnchor {pub(crate) time:SimTime,pub(crate) location:LocationId,pub(crate) expedition:Option<ExpeditionId>,pub(crate) kind:Option<ChronicleKindId>}
impl FeelingAnchor {
    pub(crate) fn at(position:usize,event:Option<&ChronicleEvent>)->Self {
        match event.filter(|event|event.id.index()==position) {
            Some(event)=>Self::from_event(event),
            None=>Self {time:SimTime(0),location:LocationId(0),expedition:None,kind:None},
        }
    }
    fn from_event(event:&ChronicleEvent)->Self {Self {time:event.time,location:event.location,expedition:event.expedition,kind:Some(event.kind)}}
}

struct FeelingPosition {id:EventId,time:SimTime,before:i32}
struct FeelingEvent {felt:Felt,time:SimTime,location:LocationId,expedition:Option<ExpeditionId>,value:i32,lead:bool}
struct PersonFeelings {positions:Vec<FeelingPosition>,feelings:Vec<FeelingEvent>,leads:Box<[usize]>,last:i32,last_time:Option<SimTime>,in_time_order:bool}

pub(crate) struct FeelingIndex {people:Vec<PersonFeelings>}
pub(crate) struct FeelingBuilder {people:Vec<PersonFeelings>}
impl FeelingBuilder {
    pub(crate) fn new(people:usize)->Self {
        Self {people:(0..people).map(|_|PersonFeelings {positions:Vec::new(),feelings:Vec::new(),leads:Box::default(),last:0,last_time:None,in_time_order:true}).collect()}
    }
    pub(crate) fn push(&mut self,content:&Content,log:&a2_model::chronicle::ChronicleLog,position:usize,event:&ChronicleEvent) {
        let name=content.runtime.chronicle_name(event.kind);
        for person in event.actors.iter().copied().enumerate().filter(|(at,person)|!event.actors[..*at].contains(person)).map(|(_,person)|person) {
            let own=&mut self.people[person.index()];
            own.in_time_order &= own.last_time.is_none_or(|time|time<=event.time);
            own.last_time=Some(event.time);
            own.positions.push(FeelingPosition {id:event.id,time:event.time,before:own.last});
            let feeling=if name==Some(ChronicleName::NerveStrained)&&event.actors.first()==Some(&person) {
                event.second.and_then(|id|u16::try_from(id).ok()).map(|cause|Felt::Strain {who:person,to:nerve_level(content,event.value),cause:StressCauseId(cause),event:event.id})
            } else {felt_with_before(content,person,event,||own.last)};
            if let Some(felt)=feeling {
                let lead=matches!(felt,Felt::Broke {..}|Felt::Held {..}|Felt::Mourned {..}|Felt::Steadied {..})&&log.get(event.id.index()).map_or(position==event.id.index(),|source|source==event);
                own.feelings.push(FeelingEvent {felt,time:event.time,location:event.location,expedition:event.expedition,value:event.value,lead});
            }
            if event.actors.first()==Some(&person)&&matches!(name,Some(ChronicleName::NerveStrained|ChronicleName::NerveEased)) {own.last=event.value;}
        }
    }
    pub(crate) fn finish(mut self,content:&Content)->FeelingIndex {
        for own in &mut self.people {
            own.positions.sort_by_key(|position|position.id);
            let positions=&own.positions;let in_time_order=own.in_time_order;let last=own.last;
            own.feelings.retain(|feeling|!matches!(feeling.felt,Felt::Strain {..})||nerve_level(content,feeling.value)>nerve_level(content,FeelingIndex::before(positions,in_time_order,last,feeling.felt.event(),feeling.time)));
            let mut leads=Vec::with_capacity(own.feelings.iter().filter(|feeling|feeling.lead).count());
            leads.extend(own.feelings.iter().enumerate().filter_map(|(at,feeling)|feeling.lead.then_some(at)));
            leads.sort_unstable_by_key(|at|own.feelings[*at].felt.event());
            own.leads=leads.into_boxed_slice();
        }
        FeelingIndex {people:self.people}
    }
}
impl FeelingIndex {
    #[cfg(test)]
    pub(crate) fn new(content:&Content,people:usize,log:&a2_model::chronicle::ChronicleLog)->Self {
        let mut builder=FeelingBuilder::new(people);
        for (position,event) in log.held(..).enumerate() {builder.push(content,log,position,&event);}
        builder.finish(content)
    }
    fn before(positions:&[FeelingPosition],in_time_order:bool,last:i32,id:EventId,time:SimTime)->i32 {
        let start=positions.partition_point(|position|position.id<id);
        positions[start..].iter().take_while(|position|position.id==id).find(|position|!in_time_order||position.time>=time).map_or(last,|position|position.before)
    }
    #[cfg(test)]
    pub(crate) fn felt_of(&self,content:&Content,person:PlayerId,event:&ChronicleEvent)->Option<Felt> {
        let own=&self.people[person.index()];
        felt_with_before(content,person,event,||Self::before(&own.positions,own.in_time_order,own.last,event.id,event.time))
    }
    pub(crate) fn lead_felt(&self,person:PlayerId,id:EventId)->Option<Felt> {
        let own=&self.people[person.index()];
        let at=own.leads.binary_search_by_key(&id,|at|own.feelings[*at].felt.event()).ok()?;
        Some(own.feelings[own.leads[at]].felt)
    }
    pub(crate) fn felt_near(&self,person:PlayerId,id:EventId,anchor:&FeelingAnchor,sayable:impl Fn(&Felt)->bool)->Option<Felt> {
        let (from,to)=(anchor.time.0.saturating_sub(weigh::FELT_BEFORE_MINUTES),anchor.time.0.saturating_add(weigh::FELT_AFTER_MINUTES));
        let own=&self.people[person.index()];
        let feelings=&own.feelings;
        let (start,end)=if own.in_time_order {(feelings.partition_point(|feeling|feeling.time.0<from),feelings.partition_point(|feeling|feeling.time.0<=to))} else {(0,feelings.len())};
        feelings[start..end].iter().filter(|feeling|feeling.felt.event()!=id&&(from..=to).contains(&feeling.time.0)&&sayable(&feeling.felt)).min_by_key(|feeling| {
            let there=feeling.location==anchor.location||feeling.expedition.is_some()&&feeling.expedition==anchor.expedition;
            (!there,feeling.felt.rank(),feeling.time,feeling.felt.event())
        }).map(|feeling|feeling.felt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(total:i32,stakes:i32,family:u8,mandatory:bool,at:u32)->Entry {Entry {parts:Parts {surprise:total-stakes,stakes,..Parts::default()},family,mandatory,order:(at,0)}}

    #[test]
    fn what_must_be_told_comes_first_the_heaviest_stakes_first_and_the_overflow_is_counted() {
        let entries=[entry(2000,1500,0,true,5),entry(1500,700,1,true,1),entry(1700,1000,2,true,3),entry(1600,700,3,true,2),entry(1400,700,4,true,4),entry(5000,0,5,false,0)];
        let chosen=select(&entries,3,4,0);
        // The death, the injury and the heavier wedding fit; the other two are counted, and the best of the rest fills the one place left.
        assert_eq!(chosen.told,[0,2,3,5]);
        assert_eq!(chosen.counted,[1,4]);
    }

    #[test]
    fn nothing_below_the_floor_is_told_and_no_two_of_a_family_are_chosen() {
        let entries=[entry(1000,0,1,false,0),entry(1200,0,1,false,1),entry(950,0,2,false,2),entry(400,0,3,false,3)];
        let chosen=select(&entries,4,5,900);
        assert_eq!(chosen.told,[1,2],"the better of a family, and what clears the floor");
        assert!(select(&entries,4,5,2000).told.is_empty(),"a life with nothing above the floor tells no highlight");
    }

    #[test]
    fn a_recall_highlight_precedes_a_non_recall_mandatory_highlight() {
        let entries=[entry(3000,1500,0,true,1),entry(2000,1000,1,true,2),entry(1000,500,2,true,3)];
        let recall=[BTreeSet::new(),[EventId(1)].into_iter().collect(),[EventId(2)].into_iter().collect()];
        assert_eq!(select_by_recall(&entries,&recall,1,1,0).told,[1]);
    }

    #[test]
    fn recall_selection_maximizes_distinct_events_across_its_slots() {
        let entries=[entry(4000,1200,0,true,0),entry(3000,1100,1,true,1),entry(2900,1000,2,true,2)];
        let recall=[
            [EventId(1),EventId(2),EventId(3),EventId(4)].into_iter().collect(),
            [EventId(1),EventId(2),EventId(3)].into_iter().collect(),
            [EventId(4),EventId(5),EventId(6)].into_iter().collect(),
        ];
        assert_eq!(select_by_recall(&entries,&recall,2,2,0).told,[0,2]);
    }

    #[test]
    fn equal_scores_go_to_the_earlier_then_the_lower_position() {
        let entries=[entry(1000,0,1,false,9),entry(1000,0,2,false,3),entry(1000,0,3,false,3)];
        assert_eq!(select(&entries,4,2,0).told,[1,2]);
    }

    #[test]
    fn the_repeat_discount_and_the_surprise_are_capped() {
        assert_eq!(Parts::discount_of(0),0);
        assert_eq!(Parts::discount_of(2),2*weigh::REPEAT_DISCOUNT);
        assert_eq!(Parts::discount_of(500),weigh::REPEAT_CAP*weigh::REPEAT_DISCOUNT);
        assert_eq!(Parts::surprise_of(-5),0);
        assert_eq!(Parts::surprise_of(1_000_000),weigh::SURPRISE_CAP);
        assert_eq!(Parts::specificity_of(9),weigh::SPECIFICITY_CAP);
    }

    fn world() -> (Content,Vec<ChronicleEvent>) {
        let content=a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap();
        (content,Vec::new())
    }
    fn at(content:&Content,id:u32,minute:u32,kind:ChronicleName,actors:&[u32],value:i32,second:Option<i32>)->ChronicleEvent {
        ChronicleEvent {id:EventId(id),time:SimTime(minute),kind:content.runtime.chronicle(kind).unwrap(),actors:actors.iter().copied().map(PlayerId).collect(),location:a2_base::ids::LocationId(0),reasons:Vec::new(),item:None,commitment:None,value,expedition:None,fact:None,second}
    }

    #[test]
    fn compact_feelings_match_own_events_for_whole_and_sealed_histories() {
        let (content,_)=world();
        let rung=content.nerve.levels.iter().map(|level|i32::from(level.at)).find(|at|*at>0).expect("a positive nerve rung");
        let entry=i32::from(content.nerve_entries[0].id.0);
        let mut events=vec![
            at(&content,0,1000,ChronicleName::BossAttempt,&[0,1,0],0,None),
            at(&content,1,1010,ChronicleName::NerveStrained,&[0],rung,Some(1)),
            at(&content,2,1010,ChronicleName::NerveStrained,&[0],rung,Some(1)),
            at(&content,3,1020,ChronicleName::NerveEased,&[0],0,None),
            at(&content,4,1000,ChronicleName::NerveStrained,&[0],rung,Some(2)),
            at(&content,5,1010,ChronicleName::Heartened,&[1,0],0,None),
            at(&content,6,1010,ChronicleName::Broke,&[0],entry,Some(2)),
            at(&content,7,1010,ChronicleName::Held,&[1],0,Some(1)),
            at(&content,8,1020,ChronicleName::Grief,&[0,1],0,None),
            at(&content,9,1100,ChronicleName::NerveEased,&[0],0,Some(2)),
        ];
        events[6].location=a2_base::ids::LocationId(1);
        events[6].expedition=Some(a2_base::ids::ExpeditionId(3));
        events[0].expedition=Some(a2_base::ids::ExpeditionId(3));
        let compare=|events:&[ChronicleEvent],log:&a2_model::chronicle::ChronicleLog| {
            let index=FeelingIndex::new(&content,3,log);
            let mut builder=FeelingBuilder::new(3);
            for (position,event) in log.held(..).enumerate() {builder.push(&content,log,position,&event);}
            let shared=builder.finish(&content);
            let absent=at(&content,999,1010,ChronicleName::NerveStrained,&[0],rung,Some(1));
            let mut same_id=absent.clone();same_id.id=events[2].id;same_id.time=SimTime(5000);
            for person in (0..3).map(PlayerId) {
                let own=OwnEvents::new(events.iter().filter(|event|event.actors.contains(&person)));
                for event in events.iter().chain([&absent,&same_id]) {
                    assert_eq!(shared.felt_of(&content,person,event),index.felt_of(&content,person,event));
                    assert_eq!(shared.lead_felt(person,event.id),index.lead_felt(person,event.id));
                    assert_eq!(index.felt_of(&content,person,event),felt_of(&content,person,&own,event),"felt_of {person:?} {event:?}");
                    for excluded in [None,Some(StressCauseId(1)),Some(StressCauseId(2))] {
                        let sayable=|felt:&Felt|excluded.is_none()||felt.cause()!=excluded;
                        assert_eq!(shared.felt_near(person,event.id,&FeelingAnchor::from_event(event),sayable),index.felt_near(person,event.id,&FeelingAnchor::from_event(event),sayable));
                        assert_eq!(index.felt_near(person,event.id,&FeelingAnchor::from_event(event),sayable),felt_near(&content,person,&own,event,sayable),"felt_near {person:?} {event:?} {excluded:?}");
                    }
                    let calls=std::cell::RefCell::new(Vec::new());
                    let expected=felt_near(&content,person,&own,event,|felt|{calls.borrow_mut().push(felt.event());true});
                    let expected_calls=calls.replace(Vec::new());
                    assert_eq!(index.felt_near(person,event.id,&FeelingAnchor::from_event(event),|felt|{calls.borrow_mut().push(felt.event());true}),expected);
                    assert_eq!(*calls.borrow(),expected_calls);
                }
            }
        };
        let whole:a2_model::chronicle::ChronicleLog=events.clone().into();
        compare(&events,&whole);
        let mut sealed=whole.clone();sealed.seal(4,|event|event.id==EventId(1));sealed.seal(events.len(),|_|false);
        assert!(sealed.get(0).is_none());
        compare(&events,&sealed);
        for (at,event) in events.iter_mut().enumerate() {event.id=EventId([0,2,50,6,4,8,90,20,23,15][at]);}
        let non_dense:a2_model::chronicle::ChronicleLog=events.clone().into();
        compare(&events,&non_dense);
        let mut non_dense_sealed=non_dense.clone();non_dense_sealed.seal(4,|event|event.id==EventId(2));non_dense_sealed.seal(events.len(),|_|false);
        assert!(non_dense_sealed.held(..).map(|event|event.into_owned()).eq(events.iter().cloned()));
        compare(&events,&non_dense_sealed);
        events.sort_by_key(|event|event.time);
        let ordered:a2_model::chronicle::ChronicleLog=events.clone().into();
        compare(&events,&ordered);
        events[2].id=events[1].id;
        let repeated:a2_model::chronicle::ChronicleLog=events.clone().into();
        compare(&events,&repeated);
        let mut repeated_sealed=repeated.clone();repeated_sealed.seal(events.len(),|_|false);
        assert!(repeated_sealed.held(..).map(|event|event.into_owned()).eq(events.iter().cloned()));
        compare(&events,&repeated_sealed);
    }

    #[test]
    fn indexed_feelings_preserve_window_place_rank_identity_and_ties() {
        let (content,_)=world();
        let entry=i32::from(content.nerve_entries[0].id.0);
        let mut anchor=at(&content,10,1000,ChronicleName::BossAttempt,&[0],0,None);anchor.expedition=Some(ExpeditionId(3));
        let relief=at(&content,11,970,ChronicleName::NerveEased,&[0],0,Some(1));
        let mut later=at(&content,16,1090,ChronicleName::Broke,&[0],entry,Some(2));later.location=LocationId(1);later.expedition=anchor.expedition;
        let mut tied=later.clone();tied.id=EventId(12);
        let mut elsewhere=at(&content,13,980,ChronicleName::Broke,&[0],entry,Some(2));elsewhere.location=LocationId(1);
        let mut before=tied.clone();before.id=EventId(14);before.time=SimTime(969);
        let mut after=tied.clone();after.id=EventId(15);after.time=SimTime(1091);
        let events=vec![anchor.clone(),relief,later,tied,elsewhere,before,after];
        let log:a2_model::chronicle::ChronicleLog=events.clone().into();
        let index=FeelingIndex::new(&content,1,&log);
        let own=OwnEvents::new(events.iter());
        for id in [EventId(10),EventId(12)] {
            let mut probe=anchor.clone();probe.id=id;
            for excluded in [None,Some(StressCauseId(2))] {
                let sayable=|felt:&Felt|excluded.is_none()||felt.cause()!=excluded;
                assert_eq!(index.felt_near(PlayerId(0),id,&FeelingAnchor::from_event(&probe),sayable),felt_near(&content,PlayerId(0),&own,&probe,sayable));
            }
        }
        assert_eq!(index.felt_near(PlayerId(0),anchor.id,&FeelingAnchor::from_event(&anchor),|_|true).map(Felt::event),Some(EventId(12)));
        assert_eq!(index.felt_near(PlayerId(0),anchor.id,&FeelingAnchor::from_event(&anchor),|felt|felt.cause()!=Some(StressCauseId(2))).map(Felt::event),Some(EventId(11)));
        assert_eq!(index.felt_near(PlayerId(0),EventId(12),&FeelingAnchor::from_event(&anchor),|_|true).map(Felt::event),Some(EventId(16)));
    }

    #[test]
    fn reaction_lead_index_memory_is_bounded_by_indexed_feelings() {
        struct PreviousFeelingEvent {_felt:Felt,_time:SimTime,_location:LocationId,_expedition:Option<ExpeditionId>,_value:i32}
        let (content,_)=world();
        let events=vec![at(&content,0,1,ChronicleName::Grief,&[0,1],0,None),at(&content,1,2,ChronicleName::Held,&[0],0,Some(0)),at(&content,2,3,ChronicleName::NerveEased,&[0],0,Some(0))];
        let log:a2_model::chronicle::ChronicleLog=events.into();
        let index=FeelingIndex::new(&content,2,&log);
        let feelings:usize=index.people.iter().map(|own|own.feelings.len()).sum();
        let leads:usize=index.people.iter().map(|own|own.leads.len()).sum();
        assert_eq!((feelings,leads),(3,2));
        assert!(index.people.iter().all(|own|own.leads.len()<=own.feelings.len()));
        let before=std::mem::size_of::<PreviousFeelingEvent>();let after=std::mem::size_of::<FeelingEvent>();
        eprintln!("feeling bytes before={before} after={after}; lead slice bytes/person={}; lead index bytes/entry={}; fixture lead entries={leads}",std::mem::size_of::<Box<[usize]>>(),std::mem::size_of::<usize>());
        assert!(after<=before+std::mem::align_of::<PreviousFeelingEvent>());
    }

    #[test]
    fn a_felt_clause_is_read_only_from_the_persons_own_event_near_the_anchor_and_a_break_outranks_a_relief() {
        let (content,_)=world();
        let entry=i32::from(content.nerve_entries[0].id.0);
        let anchor=at(&content,10,1000,ChronicleName::BossAttempt,&[0],0,None);
        let relief=at(&content,11,1010,ChronicleName::NerveEased,&[0],5,Some(0));
        let broke=at(&content,12,1030,ChronicleName::Broke,&[0],entry,Some(2));
        let elsewhere=at(&content,13,1020,ChronicleName::Broke,&[1],entry,Some(2));
        let late=at(&content,14,1000+weigh::FELT_AFTER_MINUTES+1,ChronicleName::Broke,&[0],entry,Some(3));
        let all=[&anchor,&relief,&broke,&elsewhere,&late];
        let felt=felt_near(&content,PlayerId(0),&OwnEvents::new(all.iter().copied()),&anchor,|_|true).expect("a break near the anchor is felt");
        assert!(matches!(felt,Felt::Broke {who,event,..} if who==PlayerId(0)&&event==EventId(12)),"{felt:?}");
        // Someone else's break, a break outside the window and the anchor itself are no one's feeling.
        assert_eq!(felt_near(&content,PlayerId(2),&OwnEvents::new(all.iter().copied()),&anchor,|_|true),None);
        assert_eq!(felt_near(&content,PlayerId(0),&OwnEvents::new([&anchor,&elsewhere,&late]),&anchor,|_|true),None);
        assert_eq!(felt.who(),PlayerId(0));
        // The relief alone is felt as itself.
        assert!(matches!(felt_near(&content,PlayerId(0),&OwnEvents::new([&anchor,&relief]),&anchor,|_|true),Some(Felt::Eased {event,..}) if event==EventId(11)));
    }

    #[test]
    fn a_life_not_in_time_order_is_read_in_full() {
        let (content,_)=world();
        let anchor=at(&content,40,1000,ChronicleName::BossAttempt,&[0],0,None);
        let relief=at(&content,41,1010,ChronicleName::NerveEased,&[0],5,Some(0));
        let late=at(&content,42,1000+weigh::FELT_AFTER_MINUTES+1,ChronicleName::NerveEased,&[0],5,Some(0));
        let felt=felt_near(&content,PlayerId(0),&OwnEvents::new([&late,&anchor,&relief]),&anchor,|_|true);
        assert!(matches!(felt,Some(Felt::Eased {event,..}) if event==EventId(41)),"{felt:?}");
    }

    #[test]
    fn a_feeling_the_pack_has_no_words_for_is_not_told_and_the_next_one_is() {
        let (content,_)=world();
        let entry=i32::from(content.nerve_entries[0].id.0);
        let anchor=at(&content,30,2000,ChronicleName::BossAttempt,&[0],0,None);
        let broke=at(&content,31,2010,ChronicleName::Broke,&[0],entry,Some(2));
        let relief=at(&content,32,2020,ChronicleName::NerveEased,&[0],5,Some(0));
        let felt=felt_near(&content,PlayerId(0),&OwnEvents::new([&anchor,&broke,&relief]),&anchor,|felt|felt.cause()!=Some(StressCauseId(2)));
        assert!(matches!(felt,Some(Felt::Eased {event,..}) if event==EventId(32)),"{felt:?}");
        assert_eq!(felt_near(&content,PlayerId(0),&OwnEvents::new([&anchor,&broke,&relief]),&anchor,|_|false),None);
    }

    #[test]
    fn a_heartening_is_felt_by_the_one_lifted_and_a_crossing_only_where_the_level_rose() {
        let (content,_)=world();
        let Some(rung)=content.nerve.levels.iter().map(|level|i32::from(level.at)).find(|at|*at>0) else {return;};
        let anchor=at(&content,20,5000,ChronicleName::Hunt,&[0,1],0,None);
        let lifted=at(&content,21,5010,ChronicleName::Heartened,&[1,0],0,None);
        assert!(matches!(felt_near(&content,PlayerId(0),&OwnEvents::new([&anchor,&lifted]),&anchor,|_|true),Some(Felt::Steadied {by,who,..}) if by==PlayerId(1)&&who==PlayerId(0)));
        assert_eq!(felt_near(&content,PlayerId(1),&OwnEvents::new([&anchor,&lifted]),&anchor,|_|true),None,"whoever lifted another is not the one steadied");
        let up=at(&content,22,5020,ChronicleName::NerveStrained,&[0],rung,Some(1));
        let same=at(&content,23,5030,ChronicleName::NerveStrained,&[0],rung,Some(1));
        assert!(matches!(felt_near(&content,PlayerId(0),&OwnEvents::new([&anchor,&up]),&anchor,|_|true),Some(Felt::Strain {event,..}) if event==EventId(22)));
        assert_eq!(felt_near(&content,PlayerId(0),&OwnEvents::new([&anchor,&up,&same]),&anchor,|_|true).map(Felt::event),Some(EventId(22)),"the second event stays at the level the first reached");
    }
}
