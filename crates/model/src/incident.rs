//! The incidents one person holds: particular acts, each with who is said to have done it, to
//! whom, when, where and on whose word. The store only keeps, merges and lets go; who is given
//! an incident, and why, is the world's to decide.
use a2_base::fixed::mul_div;
use a2_base::ids::{EventId,IncidentKindId,PlayerId};
use a2_base::Permille;
use a2_content::IncidentDef;
use a2_protocol::{Incident,IncidentStatus};
use serde::{Deserialize,Serialize};
use crate::state::Relationship;

/// What identifies an incident: its kind, doer, target and day.
pub type IncidentKey=(IncidentKindId,PlayerId,Option<PlayerId>,u32);

/// What became of an incident handed to a store.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Kept {
    /// Held for the first time.
    New,
    /// Already held, and this arrival goes back to a root the holder had not heard it from.
    Supported,
    /// Already held, and this arrival adds no root: the same delivery again, or the same root by another mouth.
    Repeated,
    /// Not held afterwards: the store keeps none, or this was the first to go from a full one.
    Dropped,
}

/// The bounds a store is held to and what decides which incident goes: the pack's cap and
/// kinds, the day it is, and whose store it is with the people they know, ascending by whom
/// each tie is with as a person holds them.
#[derive(Clone,Copy)]
pub struct Keeping<'a> {pub limit:usize,pub kinds:&'a [IncidentDef],pub today:u32,pub holder:PlayerId,pub relations:&'a [Relationship]}
impl Keeping<'_> {
    /// An act done to the holder or to a friend of theirs is the last they let go.
    fn close(&self,incident:&Incident)->bool {incident.target.is_some_and(|target|target==self.holder||crate::state::befriended(self.relations,target))}
}

/// Ascending by key. Beside each incident, and never shown to a controller, is the chronicle
/// event at which its holder came by it: the act itself for someone who took part or saw.
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct IncidentStore {held:Vec<Incident>,learned_events:Vec<Option<EventId>>}
impl IncidentStore {
    pub fn held(&self)->&[Incident] {&self.held}
    pub fn len(&self)->usize {self.held.len()}
    pub fn is_empty(&self)->bool {self.held.is_empty()}
    fn slot(&self,key:IncidentKey)->Result<usize,usize> {self.held.binary_search_by_key(&key,Incident::key)}
    pub fn get(&self,key:IncidentKey)->Option<&Incident> {self.slot(key).ok().map(|at|&self.held[at])}
    /// The event at which the holder came by the incident, if any was recorded.
    pub fn learned_event(&self,key:IncidentKey)->Option<EventId> {self.slot(key).ok().and_then(|at|self.learned_events[at])}
    /// Each incident with the event its holder learned it at, in key order.
    pub fn with_events(&self)->impl Iterator<Item=(&Incident,Option<EventId>)> {self.held.iter().zip(self.learned_events.iter().copied())}
    /// Names the event at which the holder came by an incident they hold.
    pub fn set_learned_event(&mut self,key:IncidentKey,event:EventId) {if let Ok(at)=self.slot(key) {self.learned_events[at]=Some(event);}}
    /// Changes whether the holder still takes an incident to be so. False when it is not held.
    pub fn set_status(&mut self,key:IncidentKey,status:IncidentStatus)->bool {
        let Ok(at)=self.slot(key) else {return false;};
        self.held[at].status=status;true
    }
    /// The bytes the store's backing takes at its capacity.
    pub fn backing(&self)->u64 {crate::vec_backing(&self.held)+crate::vec_backing(&self.learned_events)}
    /// What a restored store must satisfy before anything reads it.
    pub fn validate(&self,kinds:usize)->Result<(),String> {
        if self.held.len()!=self.learned_events.len() {return Err("an incident store's incidents and learning events disagree".into());}
        if self.held.windows(2).any(|pair|pair[0].key()>=pair[1].key()) {return Err("an incident store is not in key order".into());}
        if self.held.iter().any(|incident|incident.kind.index()>=kinds) {return Err("an incident store names an unknown kind".into());}
        Ok(())
    }

    /// Takes in one arrival of an incident with the event it arrived at. The same kind, doer,
    /// target and day is the incident already held: a root not heard from before supports it,
    /// and anything else is the same word again. A new incident may push another out, or be
    /// the one that goes.
    pub fn take_in(&mut self,incoming:Incident,learned_event:Option<EventId>,keeping:&Keeping<'_>)->Kept {self.take_in_letting_go(incoming,learned_event,keeping,&mut |_|{})}
    /// `take_in`, handing `let_go` each incident let go to make room before it goes.
    pub fn take_in_letting_go(&mut self,mut incoming:Incident,learned_event:Option<EventId>,keeping:&Keeping<'_>,let_go:&mut dyn FnMut(&Incident))->Kept {
        if keeping.limit==0 {return Kept::Dropped;}
        let key=incoming.key();
        match self.slot(key) {
            Ok(at)=>{
                let old=&self.held[at];
                let receipt=incoming.evidence.received;
                if receipt.is_some()&&(old.evidence.received==receipt||old.evidence.prior_receipts.contains(&receipt)) {return Kept::Repeated;}
                let root=incoming.evidence.known_origin;
                let repeated=root.is_none_or(|root|old.evidence.known_origin==Some(root)||old.evidence.support.contains(&Some(root))||old.evidence.support.iter().all(Option::is_some));
                let mut evidence=old.evidence.clone();
                if evidence.received.is_some()&&evidence.received!=receipt {evidence.prior_receipts.rotate_left(1);evidence.prior_receipts[3]=evidence.received;}
                if receipt.is_some() {evidence.received=receipt;}
                evidence.repetitions=evidence.repetitions.saturating_add(1);
                if let Some(root)=root && !repeated {let slot=evidence.support.iter().position(Option::is_none).expect("an unrepeated root has a free slot");evidence.support[slot]=Some(root);}
                let confidence=if repeated {old.confidence.max(incoming.confidence)} else {Permille::new(i32::from(old.confidence.get())+i32::try_from(mul_div(i64::from(1000-old.confidence.get()),i64::from(incoming.confidence.get()),1000)).expect("a confidence fits"))};
                // Whoever stood nearer the act is the one the holder has it from. Coming nearer
                // makes that arrival the learning; otherwise the first learning stands.
                let nearer=incoming.source.distance()<old.source.distance();
                let (status,place)=(old.status,old.place.or(incoming.place));
                if nearer {
                    if incoming.evidence.observed_at.is_some() {evidence.observed_at=incoming.evidence.observed_at;}
                    // The old root is one of two now: it supports what the nearer one says.
                    if !repeated {let old_root=evidence.known_origin;evidence.known_origin=root;if let Some(slot)=evidence.support.iter().position(|held|*held==root) {evidence.support[slot]=old_root;}}
                    incoming.place=incoming.place.or(place);
                    self.learned_events[at]=learned_event.or(self.learned_events[at]);
                } else {
                    let old=&self.held[at];
                    incoming.source=old.source;incoming.hops=old.hops;incoming.learned=old.learned;incoming.place=place;
                }
                incoming.evidence=evidence;incoming.confidence=confidence;incoming.status=status;
                self.held[at]=incoming;
                if repeated {Kept::Repeated} else {Kept::Supported}
            },
            Err(insert_at)=>{
                // Room is made before the arrival is put in, so a full store never grows past its bound.
                let kind=key.0;
                let mut evicted=false;
                if let Some(cap)=keeping.kinds[kind.index()].cap {
                    let start=self.held.partition_point(|held|held.kind<kind);
                    let end=start+self.held[start..].partition_point(|held|held.kind<=kind);
                    if end-start>=usize::from(cap) {
                        if self.held.len()<=keeping.limit {
                            let Some(gone)=self.find_victim(start..end,&incoming,keeping) else {return Kept::Dropped;};
                            let_go(&self.held[gone]);
                            self.replace_and_rotate(gone,insert_at,incoming,learned_event);
                            return Kept::New;
                        }
                        if !self.make_room(start..end,&incoming,keeping,let_go) {return Kept::Dropped;}
                        evicted=true;
                    }
                }
                if !evicted && self.held.len()==keeping.limit {
                    let Some(gone)=self.find_victim(0..self.held.len(),&incoming,keeping) else {return Kept::Dropped;};
                    let_go(&self.held[gone]);
                    self.replace_and_rotate(gone,insert_at,incoming,learned_event);
                    return Kept::New;
                }
                while self.held.len()>=keeping.limit {
                    if !self.make_room(0..self.held.len(),&incoming,keeping,let_go) {return Kept::Dropped;}
                    evicted=true;
                }
                if self.held.len()==self.held.capacity() {
                    let more=(keeping.limit-self.held.len()).min(self.held.len().max(4));
                    self.held.reserve_exact(more);self.learned_events.reserve_exact(more);
                }
                let at=if evicted {self.slot(key).expect_err("a new incident is not held")} else {insert_at};
                self.held.insert(at,incoming);self.learned_events.insert(at,learned_event);
                Kept::New
            },
        }
    }
    fn replace_and_rotate(&mut self,gone:usize,insert_at:usize,incoming:Incident,learned_event:Option<EventId>) {
        self.held[gone]=incoming;
        self.learned_events[gone]=learned_event;
        if insert_at<=gone {
            self.held[insert_at..=gone].rotate_right(1);
            self.learned_events[insert_at..=gone].rotate_right(1);
        } else {
            self.held[gone..insert_at].rotate_left(1);
            self.learned_events[gone..insert_at].rotate_left(1);
        }
    }
    /// Finds the first-to-go incident in `range`, returning `None` if `incoming` itself would go first.
    /// Defers `befriended` binary searches whenever `(worth, learned)` is already dominated by a non-close victim.
    fn find_victim(&self,range:std::ops::Range<usize>,incoming:&Incident,keeping:&Keeping<'_>)->Option<usize> {
        const FRESHNESS:[u16;32]=[1000,500,333,250,200,166,142,125,111,100,90,83,76,71,66,62,58,55,52,50,47,45,43,41,40,38,37,35,34,33,32,31];
        let worth_of=|incident:&Incident|->i64 {
            let age=keeping.today.saturating_sub(incident.day);
            let freshness=if let Some(&f)=FRESHNESS.get(age as usize) {i64::from(f)} else {1000/(i64::from(age)+1)};
            i64::from(incident.confidence.get())*i64::from(keeping.kinds[incident.kind.index()].weight)*freshness
        };
        let mut best:Option<(usize,bool,i64,a2_base::SimTime)>=None;
        for at in range {
            let item=&self.held[at];
            let worth=worth_of(item);
            match best {
                None=>{best=Some((at,keeping.close(item),worth,item.learned));}
                Some((_,false,best_worth,best_learned))=>{
                    // `self.held` is ascending by key, so ties on `(worth, learned)` favor the earlier index.
                    if (worth,item.learned)<(best_worth,best_learned)&&!keeping.close(item) {
                        best=Some((at,false,worth,item.learned));
                    }
                }
                Some((_,true,best_worth,best_learned))=>{
                    let close=keeping.close(item);
                    if !close||(worth,item.learned)<(best_worth,best_learned) {
                        best=Some((at,close,worth,item.learned));
                    }
                }
            }
        }
        let (gone,gone_close,gone_worth,gone_learned)=best.expect("a full store holds something");
        let inc_close=keeping.close(incoming);
        if (inc_close,worth_of(incoming),incoming.learned,incoming.key())<(gone_close,gone_worth,gone_learned,self.held[gone].key()) {return None;}
        Some(gone)
    }
    /// Lets go of the first to go among the incidents in `range` and the arrival. False when
    /// that is the arrival itself, which is then not taken in.
    fn make_room(&mut self,range:std::ops::Range<usize>,incoming:&Incident,keeping:&Keeping<'_>,let_go:&mut dyn FnMut(&Incident))->bool {
        let Some(gone)=self.find_victim(range,incoming,keeping) else {return false;};
        let_go(&self.held[gone]);
        self.learned_events.remove(gone);self.held.remove(gone);true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::{Signed,SimTime};
    use a2_protocol::{EvidenceId,EvidenceStatus,IncidentSource};

    const HOLDER:PlayerId=PlayerId(0);
    fn kinds()->Vec<IncidentDef> {
        [("stole",700,None),("kept-word",150,Some(2)),("killed",1000,None)].into_iter().enumerate().map(|(id,(name,weight,cap))|IncidentDef {id:IncidentKindId(u16::try_from(id).unwrap()),name:name.into(),deed:None,weight,cap,lie_allowed:false}).collect()
    }
    fn friend(to:PlayerId)->Relationship {
        Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to,familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None}
    }
    /// An incident as `root` saw it and passed it on, arriving from `by` at `minute`.
    fn told(kind:u16,doer:u32,target:Option<u32>,day:u32,root:u32,by:u32,minute:u32,confidence:i32)->Incident {
        let evidence=EvidenceStatus {known_origin:Some(EvidenceId {actor:PlayerId(root),at:SimTime(day*1440)}),received:Some(EvidenceId {actor:PlayerId(by),at:SimTime(minute)}),..Default::default()};
        Incident {kind:IncidentKindId(kind),doer:PlayerId(doer),target:target.map(PlayerId),day,place:None,source:IncidentSource::Told {by:PlayerId(by)},evidence,confidence:Permille::new(confidence),hops:1,learned:SimTime(minute),status:IncidentStatus::Held}
    }
    fn keeping<'a>(limit:usize,kinds:&'a [IncidentDef],today:u32,relations:&'a [Relationship])->Keeping<'a> {Keeping {limit,kinds,today,holder:HOLDER,relations}}
    fn keys(store:&IncidentStore)->Vec<IncidentKey> {store.held().iter().map(Incident::key).collect()}

    #[test]
    fn two_records_from_one_root_are_one_and_from_two_roots_support_each_other() {
        let kinds=kinds();let keeping=keeping(8,&kinds,3,&[]);let mut store=IncidentStore::default();
        assert_eq!(store.take_in(told(0,5,Some(6),2,7,7,3000,600),Some(EventId(11)),&keeping),Kept::New);
        // The same delivery handed in again changes nothing at all.
        let before=store.clone();
        assert_eq!(store.take_in(told(0,5,Some(6),2,7,7,3000,600),Some(EventId(12)),&keeping),Kept::Repeated);assert_eq!(store,before);
        // The same root by another mouth is the same word: counted as heard again, no surer.
        assert_eq!(store.take_in(told(0,5,Some(6),2,7,8,3100,500),Some(EventId(13)),&keeping),Kept::Repeated);
        let held=&store.held()[0];
        assert_eq!((store.len(),held.confidence,held.evidence.repetitions),(1,Permille::new(600),1));
        assert_eq!(held.evidence.support,[None;4]);assert_eq!(held.source,IncidentSource::Told {by:PlayerId(7)});
        assert_eq!(held.evidence.prior_receipts[3],Some(EvidenceId {actor:PlayerId(7),at:SimTime(3000)}));
        // A second root supports it: one incident still, surer, and the first learning stands.
        assert_eq!(store.take_in(told(0,5,Some(6),2,9,9,3200,500),Some(EventId(14)),&keeping),Kept::Supported);
        let held=&store.held()[0];
        assert_eq!((store.len(),held.confidence,held.learned),(1,Permille::new(800),SimTime(3000)));
        assert_eq!(held.evidence.support[0],Some(EvidenceId {actor:PlayerId(9),at:SimTime(2*1440)}));
        assert_eq!(store.learned_event(held.key()),Some(EventId(11)));
        // That root again, by anyone, supports nothing further.
        assert_eq!(store.take_in(told(0,5,Some(6),2,9,8,3300,900),None,&keeping),Kept::Repeated);
        assert_eq!(store.held()[0].evidence.support.iter().flatten().count(),1);
        // Another day, another target or another doer is another incident.
        for other in [told(0,5,Some(6),3,7,7,3400,600),told(0,5,None,2,7,7,3400,600),told(0,4,Some(6),2,7,7,3400,600)] {assert_eq!(store.take_in(other,None,&keeping),Kept::New);}
        assert_eq!(store.len(),4);store.validate(kinds.len()).unwrap();
    }

    #[test]
    fn seeing_what_was_told_makes_the_holder_its_witness_and_keeps_the_teller_root_as_support() {
        let kinds=kinds();let keeping=keeping(8,&kinds,2,&[]);let mut store=IncidentStore::default();
        store.take_in(told(0,5,None,2,7,7,3000,600),Some(EventId(11)),&keeping);
        let own=EvidenceId {actor:HOLDER,at:SimTime(3050)};
        let seen=Incident {source:IncidentSource::Saw,hops:0,confidence:Permille::ONE,learned:SimTime(3050),place:Some(a2_base::ids::LocationId(4)),evidence:EvidenceStatus {known_origin:Some(own),observed_at:Some(SimTime(3050)),..Default::default()},..told(0,5,None,2,0,0,0,0)};
        assert_eq!(store.take_in(seen,Some(EventId(20)),&keeping),Kept::Supported);
        let held=&store.held()[0];
        assert_eq!((held.source,held.hops,held.confidence,held.learned,held.place),(IncidentSource::Saw,0,Permille::ONE,SimTime(3050),Some(a2_base::ids::LocationId(4))));
        assert_eq!(held.evidence.known_origin,Some(own));assert_eq!(held.evidence.support[0],Some(EvidenceId {actor:PlayerId(7),at:SimTime(2*1440)}));
        assert_eq!(store.learned_event(held.key()),Some(EventId(20)));
        // Being told afterwards does not make a witness a hearer.
        assert_eq!(store.take_in(told(0,5,None,2,9,9,3300,500),Some(EventId(30)),&keeping),Kept::Supported);
        assert_eq!((store.held()[0].source,store.learned_event(store.held()[0].key())),(IncidentSource::Saw,Some(EventId(20))));
    }

    #[test]
    fn a_full_store_evicts_by_worth_then_oldest_learned_then_key() {
        let kinds=kinds();let mut store=IncidentStore::default();
        // Worth is confidence times weight times freshness: a sure killing outlasts a sure theft, a
        // fresh theft an old one, and a doubtful one goes before a sure one of the same age.
        let rows=[told(2,1,None,10,7,7,100,1000),told(0,2,None,10,7,7,100,1000),told(0,3,None,1,7,7,100,1000),told(0,4,None,10,7,7,100,300)];
        for row in &rows {assert_eq!(store.take_in(row.clone(),None,&keeping(4,&kinds,10,&[])),Kept::New);}
        // 1000*1000*1000, 1000*700*1000, 1000*700*100, 300*700*1000: the old theft is worth least.
        assert_eq!(store.take_in(told(2,5,None,10,7,7,200,1000),None,&keeping(4,&kinds,10,&[])),Kept::New);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[2,4,1,5]);
        assert_eq!(store.take_in(told(2,6,None,10,7,7,200,1000),None,&keeping(4,&kinds,10,&[])),Kept::New);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[2,1,5,6]);
        // Equal worth: the one learned first goes; learned together, the lowest key.
        let mut store=IncidentStore::default();
        for (doer,minute) in [(3,500),(1,400),(2,400)] {store.take_in(told(0,doer,None,10,7,7,minute,1000),None,&keeping(3,&kinds,10,&[]));}
        assert_eq!(store.take_in(told(2,9,None,10,7,7,900,1000),None,&keeping(3,&kinds,10,&[])),Kept::New);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[2,3,9]);
        store.take_in(told(2,8,None,10,7,7,900,1000),None,&keeping(3,&kinds,10,&[]));
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[3,8,9]);
        // An arrival worth less than everything held is itself the one that goes.
        assert_eq!(store.take_in(told(0,7,None,1,7,7,950,100),None,&keeping(3,&kinds,10,&[])),Kept::Dropped);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[3,8,9]);store.validate(kinds.len()).unwrap();
    }

    #[test]
    fn incidents_done_to_the_holder_or_a_friend_go_last() {
        let kinds=kinds();let friends=[friend(PlayerId(4))];let mut store=IncidentStore::default();
        let keeping=keeping(3,&kinds,30,&friends);
        // Old, doubtful thefts from the holder and from a friend; a sure, fresh killing of a stranger.
        store.take_in(told(0,1,Some(0),1,7,7,100,200),None,&keeping);
        store.take_in(told(0,2,Some(4),1,7,7,100,200),None,&keeping);
        store.take_in(told(2,3,Some(5),30,7,7,100,1000),None,&keeping);
        assert_eq!(store.take_in(told(2,6,Some(5),30,7,7,200,1000),None,&keeping),Kept::New);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[1,2,6],"the stranger's goes before either that is close");
        // With nothing else left to go, the close ones go too, least worth first, so the cap holds.
        assert_eq!(store.take_in(told(2,8,Some(0),30,7,7,300,1000),None,&keeping),Kept::New);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[1,2,8]);
        assert_eq!(store.take_in(told(2,9,Some(4),30,7,7,300,1000),None,&keeping),Kept::New);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[2,8,9]);
        // Someone merely known is not a friend.
        let mut known=friend(PlayerId(5));known.friend=false;let known=[known];
        let mut store=IncidentStore::default();let keeping=super::Keeping {relations:&known,..keeping};
        for doer in [1,2,3] {store.take_in(told(2,doer,Some(5),30,7,7,100+doer,1000),None,&keeping);}
        store.take_in(told(2,4,None,30,7,7,200,1000),None,&keeping);
        assert_eq!(keys(&store).iter().map(|key|key.1 .0).collect::<Vec<_>>(),[2,3,4]);
    }

    #[test]
    fn a_kind_at_its_own_cap_evicts_within_the_kind() {
        let kinds=kinds();let keeping=keeping(8,&kinds,10,&[]);let mut store=IncidentStore::default();
        store.take_in(told(0,1,None,1,7,7,100,100),None,&keeping);
        for (doer,confidence) in [(2,500),(3,900)] {store.take_in(told(1,doer,None,10,7,7,100,confidence),None,&keeping);}
        // The store has room and holds a theft worth less than any kept word; the kind's cap of two still binds.
        assert_eq!(store.take_in(told(1,4,None,10,7,7,200,700),None,&keeping),Kept::New);
        assert_eq!(keys(&store).iter().map(|key|(key.0 .0,key.1 .0)).collect::<Vec<_>>(),[(0,1),(1,3),(1,4)]);
        assert_eq!(store.take_in(told(1,5,None,10,7,7,300,100),None,&keeping),Kept::Dropped);
        assert_eq!(keys(&store).iter().map(|key|(key.0 .0,key.1 .0)).collect::<Vec<_>>(),[(0,1),(1,3),(1,4)]);
        // A kind with no cap of its own is bounded by the store alone.
        for doer in 10..15 {assert_eq!(store.take_in(told(2,doer,None,10,7,7,400,1000),None,&keeping),Kept::New);}
        assert_eq!(store.len(),8);
    }

    #[test]
    fn a_zero_limit_stores_nothing() {
        let kinds=kinds();let mut store=IncidentStore::default();
        assert_eq!(store.take_in(told(2,1,Some(0),1,7,7,100,1000),Some(EventId(1)),&keeping(0,&kinds,1,&[])),Kept::Dropped);
        assert_eq!(store,IncidentStore::default());assert!(!store.set_status((IncidentKindId(2),PlayerId(1),Some(HOLDER),1),IncidentStatus::Withdrawn));
    }

    #[test]
    fn a_status_is_kept_through_later_arrivals_and_a_malformed_store_is_refused() {
        let kinds=kinds();let keeping=keeping(8,&kinds,3,&[]);let mut store=IncidentStore::default();
        let first=told(0,5,Some(6),2,7,7,3000,600);let key=first.key();
        store.take_in(first,None,&keeping);assert!(store.set_status(key,IncidentStatus::Withdrawn));
        store.take_in(told(0,5,Some(6),2,9,9,3200,500),None,&keeping);
        assert_eq!(store.get(key).unwrap().status,IncidentStatus::Withdrawn);
        assert!(store.validate(0).unwrap_err().contains("unknown kind"));
        let mut reversed=store.clone();reversed.take_in(told(0,4,None,2,7,7,1,1),None,&keeping);reversed.held.reverse();
        assert!(reversed.validate(kinds.len()).unwrap_err().contains("key order"));
        store.learned_events.clear();assert!(store.validate(kinds.len()).unwrap_err().contains("disagree"));
    }

    #[test]
    fn take_in_letting_go_matches_reference_across_randomized_sequences() {
        let kinds=kinds();
        let mut rng=a2_base::rng::Pcg32::new(0x494e_4349_4445_4e54,1);
        let ref_worth=|inc:&Incident,today:u32|->i64 {
            let age=today.saturating_sub(inc.day);
            let freshness=1000/(i64::from(age)+1);
            i64::from(inc.confidence.get())*i64::from(kinds[inc.kind.index()].weight)*freshness
        };
        for case in 0..120 {
            let limit=usize::try_from(rng.range(0,12)).unwrap();
            let mut rels:Vec<Relationship>=(1..=8).filter(|_|rng.range(0,3)==0).map(|id|friend(PlayerId(id))).collect();
            rels.sort_by_key(|r|r.to);
            let mut fast=IncidentStore::default();
            let mut ref_store=IncidentStore::default();
            for step in 0..45u32 {
                let today=10+step/5;
                let keep=keeping(limit,&kinds,today,&rels);
                let kind=u16::try_from(rng.range(0,3)).unwrap();
                let doer=rng.range(1,9);
                let target=match rng.range(0,5) {0=>None,1=>Some(HOLDER.0),_=>Some(rng.range(1,9))};
                let day=today.saturating_sub(rng.range(0,8));
                let root=rng.range(1,6);
                let by=rng.range(1,6);
                let minute=rng.range(0,10)*60;
                let conf=rng.range(1,11) as i32 * 100;
                let inc=told(kind,doer,target,day,root,by,minute,conf);
                let ev=Some(EventId(step+1));
                let mut fast_dropped=Vec::new();
                let fast_kept=fast.take_in_letting_go(inc.clone(),ev,&keep,&mut |gone|fast_dropped.push(gone.key()));
                // Straightforward reference: direct min_by_key with full tuple + remove/insert.
                let mut ref_dropped=Vec::new();
                let ref_kept=if keep.limit==0 {
                    Kept::Dropped
                } else if let Ok(at)=ref_store.slot(inc.key()) {
                    let prev=ref_store.held[at].clone();
                    let kept=ref_store.take_in(inc.clone(),ev,&keep);
                    let _=prev;
                    kept
                } else {
                    let mut dropped_incoming=false;
                    let kind_cap=kinds[inc.kind.index()].cap.map(usize::from);
                    let ref_evict=|st:&mut IncidentStore,range:std::ops::Range<usize>,arr:&Incident,out:&mut Vec<IncidentKey>|->bool {
                        let best=range.min_by_key(|&i| {
                            let h=&st.held[i];
                            (keep.close(h),ref_worth(h,today),h.learned,h.key())
                        }).unwrap();
                        let h=&st.held[best];
                        if (keep.close(arr),ref_worth(arr,today),arr.learned,arr.key())<(keep.close(h),ref_worth(h,today),h.learned,h.key()) {
                            return false;
                        }
                        out.push(h.key());
                        st.held.remove(best);
                        st.learned_events.remove(best);
                        true
                    };
                    if let Some(cap)=kind_cap {
                        loop {
                            let start=ref_store.held.partition_point(|h|h.kind<inc.kind);
                            let end=start+ref_store.held[start..].partition_point(|h|h.kind==inc.kind);
                            if end-start<cap {break;}
                            if !ref_evict(&mut ref_store,start..end,&inc,&mut ref_dropped) {dropped_incoming=true;break;}
                        }
                    }
                    if !dropped_incoming {
                        while ref_store.held.len()>=keep.limit {
                            let len=ref_store.held.len();
                            if !ref_evict(&mut ref_store,0..len,&inc,&mut ref_dropped) {dropped_incoming=true;break;}
                        }
                    }
                    if dropped_incoming {
                        Kept::Dropped
                    } else {
                        let at=ref_store.slot(inc.key()).unwrap_err();
                        ref_store.held.insert(at,inc);
                        ref_store.learned_events.insert(at,ev);
                        Kept::New
                    }
                };
                assert_eq!(fast_kept,ref_kept,"kept mismatch case={case} step={step}");
                assert_eq!(fast_dropped,ref_dropped,"dropped mismatch case={case} step={step}");
                assert_eq!(fast,ref_store,"store mismatch case={case} step={step}");
                fast.validate(kinds.len()).unwrap();
            }
        }
    }
}
