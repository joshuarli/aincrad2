//! Belief acquisition, communication, and obligations resolved against truth.
use crate::kept::KeptFew;
use crate::pages::{Ledger,Page,Pages};
use crate::receipt::Receipt;
use crate::tuning_trace::EpisodeEnd;
use a2_content::runtime::*;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::sync::Arc;
use a2_base::fixed::{mul_div, Permille, Signed};
use a2_base::ids::*;
use a2_content::{FactType, ItemKind};
use a2_content::stats::Stat;
use a2_protocol::{Action, Answer, Bundle, CommitmentStatus, Failure, Good, ObligationDuty, PresumedWhat, Proposal, Reason, Window};
use a2_content::DrawKind;
use crate::chance::Odds;
use crate::state::*;
use crate::World;

const BELIEF_ALLOCATION_STEP:usize=32;

fn insert_belief_with_growth(beliefs:&mut Vec<Belief>,index:usize,belief:Belief) {
    if beliefs.len()==beliefs.capacity(){beliefs.reserve_exact(BELIEF_ALLOCATION_STEP);}
    beliefs.insert(index,belief);
}

/// How many of the things an answer weighed about its asker it names the learning of: beliefs
/// about them and the incidents behind impressions of them, reckoned together.
const REPLY_BELIEF_CAUSES:usize=3;
const WORST_COMMON_MEETINGS_PERMILLE:i64=100;
/// One thing an answer weighed that its holder learned somewhere. Of two that weighed alike a
/// belief comes first, by its fact; then an incident, by its impression and how new it is.
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum Weighed {Belief(FactKey),Incident(ImpressionId,u8)}

/// The bounded references a person keeps to their promises and received messages.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Standing {pub commitments:Vec<CommitmentId>,pub inbox:Vec<MessageId>}

/// The full promise and message histories, retaining dense IDs and the flat sequence encoding.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct CommitmentHistory {pub commitments:CommitmentStore,pub messages:Ledger<Message>}

pub(crate) const COMMITMENT_PAGE_RECORDS:usize=256;
const COMMITMENT_MUTABLE_TAIL:usize=64;
const COMMITMENT_PAGE_RESERVE:usize=64;
/// How many commitments a page may still be waiting on and be sealed around them: one friendship or
/// guild membership would otherwise hold the 255 meals and outings made beside it in full for good.
const COMMITMENT_PAGE_PENDING:usize=16;
pub(crate) const COMMITMENT_DECODED_PAGE_CACHE:usize=64;
/// People go on listing what they promised after it is settled. With 10,000 of them on day 60, one page to 20 people was missed 140,000
/// times in a day, one to six under a third as often, and one to three was no faster.
const PEOPLE_PER_DECODED_PAGE:usize=6;
/// How many settled commitments are kept as their parties see them, for each page kept unpacked: four to a person, who lists about that many.
const SEEN_PER_DECODED_PAGE:usize=4*PEOPLE_PER_DECODED_PAGE;
const COMMITMENT_COMPRESSION_LEVEL:i32=1;

#[derive(Clone)]
enum CommitmentPage {Live(Vec<Commitment>),Sealed(CommitmentChunk)}

/// A page as it was when sealed, and by id those of it that were not settled then, as they are now.
#[derive(Clone)]
struct CommitmentChunk {records:u16,decoded_bytes:usize,encoded:Page,pending:Vec<Commitment>}

/// A sealed page unpacked but not decoded, and where each of its records begins, so that reading one makes only that one. It is a
/// fifth of the size of the records themselves.
struct UnpackedPage {bytes:Vec<u8>,starts:Vec<u32>}
impl UnpackedPage {
    fn record(&self,offset:usize)->Commitment {postcard::from_bytes(&self.bytes[self.starts[offset] as usize..]).expect("commitment record decodes")}
}

/// Every open commitment by who made and who received it, kept from the ids `push` and `get_mut` touch.
#[derive(Clone,Default)]
struct OpenCommitments {touched:Vec<u32>,filed:BTreeMap<CommitmentId,(PlayerId,PlayerId)>,by_person:Vec<Vec<CommitmentId>>}
impl OpenCommitments {
    fn refile(&mut self,id:CommitmentId,now:Option<(PlayerId,PlayerId)>) {
        if let Some((created_by,recipient))=self.filed.remove(&id) {
            for person in [created_by,recipient] {let held=&mut self.by_person[person.index()];if let Ok(at)=held.binary_search(&id) {held.remove(at);}}
        }
        if let Some((created_by,recipient))=now {
            self.filed.insert(id,(created_by,recipient));
            for person in [created_by,recipient] {
                if person.index()>=self.by_person.len() {self.by_person.resize_with(person.index()+1,Vec::new);}
                let held=&mut self.by_person[person.index()];if let Err(at)=held.binary_search(&id) {held.insert(at,id);}
            }
        }
    }
    fn backing_bytes(&self)->u64 {
        allocation_bytes(self.touched.capacity(),std::mem::size_of::<u32>())
            +u64::try_from(self.filed.len()*std::mem::size_of::<(CommitmentId,(PlayerId,PlayerId))>()).expect("index size fits")
            +allocation_bytes(self.by_person.capacity(),std::mem::size_of::<Vec<CommitmentId>>())
            +self.by_person.iter().map(|held|allocation_bytes(held.capacity(),std::mem::size_of::<CommitmentId>())).sum::<u64>()
    }
}

#[derive(Default)]
pub struct CommitmentStore {pages:Vec<CommitmentPage>,len:usize,open_index:OpenCommitments,dirty:Vec<u64>,dirty_words:Vec<usize>,eligible_pages:usize,decoded_pages:usize,decoded:std::sync::Mutex<KeptFew<UnpackedPage>>,seen:std::sync::Mutex<KeptFew<CommitmentStatus>>,#[cfg(feature="memory-audit")] decoded_high_water:std::sync::Mutex<u64>}

impl Clone for CommitmentStore {
    fn clone(&self)->Self {Self {pages:self.pages.clone(),len:self.len,open_index:self.open_index.clone(),dirty:self.dirty.clone(),dirty_words:self.dirty_words.clone(),eligible_pages:self.eligible_pages,decoded_pages:self.decoded_pages,decoded:Default::default(),seen:Default::default(),#[cfg(feature="memory-audit")] decoded_high_water:std::sync::Mutex::new(0)}}
}

impl std::fmt::Debug for CommitmentStore {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.debug_struct("CommitmentStore").field("len",&self.len()).field("live_pages",&self.pages.iter().filter(|page|matches!(page,CommitmentPage::Live(_))).count()).field("sealed_pages",&self.pages.iter().filter(|page|matches!(page,CommitmentPage::Sealed(_))).count()).finish()}
}
impl PartialEq for CommitmentStore {
    fn eq(&self,other:&Self)->bool {self.iter().eq(other.iter())}
}
impl Eq for CommitmentStore {}

impl FromIterator<Commitment> for CommitmentStore {
    fn from_iter<T:IntoIterator<Item=Commitment>>(records:T)->Self {let mut store=Self::default();for record in records{store.push(record);}store}
}

impl CommitmentStore {
    pub fn len(&self)->usize {self.len}
    pub(crate) fn size_decoded_cache(&mut self,people:usize) {self.decoded_pages=(people/PEOPLE_PER_DECODED_PAGE).max(COMMITMENT_DECODED_PAGE_CACHE);}
    fn decoded_limit(&self)->usize {self.decoded_pages.max(COMMITMENT_DECODED_PAGE_CACHE)}
    pub fn is_empty(&self)->bool {self.len==0}
    fn open(&self)->impl Iterator<Item=&Commitment> {
        self.live_records().filter(|commitment|commitment.phase==CPhase::Open)
    }
    fn is_open(&self,index:usize)->Option<bool> {self.in_phase(index,|phase|*phase==CPhase::Open)}
    /// Whether the commitment is proposed or open, read without decoding: a sealed page keeps apart those not settled.
    pub(crate) fn is_pending(&self,index:usize)->Option<bool> {self.in_phase(index,|phase|matches!(phase,CPhase::Proposed|CPhase::Open))}
    fn in_phase(&self,index:usize,live:impl Fn(&CPhase)->bool)->Option<bool> {
        if index>=self.len {return None;}
        match &self.pages[index/COMMITMENT_PAGE_RECORDS] {
            CommitmentPage::Live(records)=>Some(live(&records[index%COMMITMENT_PAGE_RECORDS].phase)),
            CommitmentPage::Sealed(chunk)=>Some(chunk.pending_at(index).is_some_and(|at|live(&chunk.pending[at].phase))),
        }
    }
    pub fn clear(&mut self) {*self=Self::default();}
    pub fn push(&mut self,commitment:Commitment) {
        assert_eq!(commitment.id.index(),self.len,"commitment IDs stay dense and append-only");
        let page_index=self.len/COMMITMENT_PAGE_RECORDS;
        self.invalidate_decoded_page(page_index);
        if page_index==self.pages.len() {
            if self.pages.len()==self.pages.capacity(){self.pages.try_reserve_exact(COMMITMENT_PAGE_RESERVE).expect("commitment pages fit memory");}
            self.pages.push(CommitmentPage::Live(Vec::new()));
        }
        if matches!(self.pages[page_index],CommitmentPage::Sealed(_)) {
            let page=std::mem::replace(&mut self.pages[page_index],CommitmentPage::Live(Vec::new()));
            let CommitmentPage::Sealed(chunk)=page else {unreachable!("only a sealed terminal page is reopened")};
            self.pages[page_index]=CommitmentPage::Live(chunk.whole());
        }
        let CommitmentPage::Live(records)=&mut self.pages[page_index] else {unreachable!("the appended commitment page is live")};
        if records.capacity()<COMMITMENT_PAGE_RECORDS {records.try_reserve_exact(COMMITMENT_PAGE_RECORDS-records.len()).expect("live commitment page fits memory");}
        records.push(commitment);
        self.open_index.touched.push(u32::try_from(self.len).expect("commitment ID fits"));
        self.len=self.len.checked_add(1).expect("commitment history length fits usize");
        self.mark_dirty(page_index);
    }
    /// The commitment if it is open, without reading one that is not.
    pub(crate) fn get_open(&self,index:usize)->Option<Commitment> {if self.is_open(index)? {self.get(index)} else {None}}
    /// The commitment if it is proposed or open, without reading one that is over.
    pub(crate) fn get_pending(&self,index:usize)->Option<Commitment> {if self.is_pending(index)? {self.get(index)} else {None}}
    pub fn get(&self,index:usize)->Option<Commitment> {self.reader().get(index).map(|record|record.to_owned_record())}
    /// Whether the commitment can never change again: it was settled when its page was sealed, and the page is full. `get_mut` hands out
    /// nothing of a sealed page but what it still waits on, and only a last page with room left is opened again, by `push`.
    fn settled_for_good(&self,index:usize)->bool {
        index/COMMITMENT_PAGE_RECORDS<self.len/COMMITMENT_PAGE_RECORDS
            &&matches!(&self.pages[index/COMMITMENT_PAGE_RECORDS],CommitmentPage::Sealed(chunk) if chunk.pending_at(index).is_none())
    }
    /// How a commitment looks to its parties, as `told` tells it from the record. One settled for good is told once and kept, so `told`
    /// may read nothing of it but what the record itself says; everything else is told anew each time.
    pub(crate) fn seen<'a>(&'a self,reader:&mut CommitmentReader<'a>,index:usize,told:impl FnOnce(&Commitment)->CommitmentStatus)->CommitmentStatus {
        let for_good=self.settled_for_good(index);
        let seen=||self.seen.lock().expect("seen commitments lock is not poisoned");
        if for_good&&let Some(status)=seen().get(index) {return status.as_ref().clone();}
        let status=told(&reader.get(index).expect("commitment ID is valid"));
        if for_good {seen().keep(index,Arc::new(status.clone()),self.decoded_limit()*SEEN_PER_DECODED_PAGE);}
        status
    }
    fn decoded_page(&self,page:usize,chunk:&CommitmentChunk)->Arc<UnpackedPage> {
        let kept=self.decoded.lock().expect("commitment page cache lock is not poisoned").get(page);
        if let Some(records)=kept {return records;}
        let records=Arc::new(chunk.unpack());
        let mut decoded=self.decoded.lock().expect("commitment page cache lock is not poisoned");
        #[cfg(feature="memory-audit")]
        if decoded.len()>=self.decoded_limit() {self.note_decoded_high_water(decoded_resident_bytes(&decoded)+unpacked_bytes(&records));}
        decoded.keep(page,Arc::clone(&records),self.decoded_limit());
        records
    }
    #[cfg(feature="memory-audit")]
    fn note_decoded_high_water(&self,resident:u64) {
        let mut high=self.decoded_high_water.lock().expect("commitment page cache lock is not poisoned");
        *high=(*high).max(resident);
    }
    #[cfg(feature="memory-audit")]
    pub(crate) fn take_decoded_cache_extra(&self)->u64 {
        let current=decoded_resident_bytes(&self.decoded.lock().expect("commitment page cache lock is not poisoned"));
        let mut high=self.decoded_high_water.lock().expect("commitment page cache lock is not poisoned");
        let extra=high.saturating_sub(current);
        *high=0;
        extra
    }
    fn invalidate_decoded_page(&mut self,page:usize) {
        self.decoded.get_mut().expect("commitment page cache lock is not poisoned").forget(page);
    }
    pub fn get_mut(&mut self,index:usize)->Option<&mut Commitment> {
        if index>=self.len{return None;}
        let page_index=index/COMMITMENT_PAGE_RECORDS;
        match &self.pages[page_index] {
            CommitmentPage::Live(_)=>{self.invalidate_decoded_page(page_index);self.mark_dirty(page_index);},
            CommitmentPage::Sealed(chunk)=>if chunk.pending_at(index).is_some() {self.mark_dirty(page_index);},
        }
        let record=match self.pages.get_mut(page_index)? {
            CommitmentPage::Live(records)=>records.get_mut(index%COMMITMENT_PAGE_RECORDS)?,
            CommitmentPage::Sealed(chunk)=>{let at=chunk.pending_at(index)?;&mut chunk.pending[at]},
        };
        self.open_index.touched.push(u32::try_from(index).expect("commitment ID fits"));
        Some(record)
    }
    /// The other party to each open commitment `who` made or received, read after bringing the index up to date.
    /// Who `who` holds open commitments with, by the filed index; `file_touched` brings it up to date.
    pub(crate) fn open_counterparts(&self,who:PlayerId)->impl Iterator<Item=PlayerId>+'_ {
        assert!(self.open_index.touched.is_empty(),"open counterparts are read from a filed index");
        let open=&self.open_index;
        open.by_person.get(who.index()).into_iter().flatten().map(move |id|{let (created_by,recipient)=open.filed[id];if created_by==who {recipient} else {created_by}})
    }
    /// Files each commitment touched since the last filing by whether it is open now.
    pub(crate) fn unfiled(&self)->bool {!self.open_index.touched.is_empty()}
    pub(crate) fn file_touched(&mut self) {
        let mut touched=std::mem::take(&mut self.open_index.touched);touched.sort_unstable();touched.dedup();
        let mut reader=CommitmentReader {store:self,cached:None};let mut changes=Vec::new();
        for &index in &touched {
            let now=if self.is_open(index as usize)==Some(true) {let c=reader.get(index as usize).expect("touched commitment exists");Some((c.created_by,c.recipient))} else {None};
            if self.open_index.filed.get(&CommitmentId(index)).copied()!=now {changes.push((CommitmentId(index),now));}
        }
        for (id,now) in changes {self.open_index.refile(id,now);}
        touched.clear();self.open_index.touched=touched;
    }
    #[cfg(test)]
    pub(crate) fn validate_open_index(&mut self)->Result<(),String> {
        self.file_touched();
        let expected:BTreeMap<CommitmentId,(PlayerId,PlayerId)>=self.open().map(|c|(c.id,(c.created_by,c.recipient))).collect();
        if expected!=self.open_index.filed {return Err("the open commitment index differs from the open commitments".into());}
        for (raw,ids) in self.open_index.by_person.iter().enumerate() {
            let person=PlayerId(u32::try_from(raw).expect("person fits"));
            let held:Vec<CommitmentId>=expected.iter().filter(|(_,(a,b))|*a==person||*b==person).map(|(id,_)|*id).collect();
            if *ids!=held {return Err(format!("the open commitments filed under {raw} differ"));}
        }
        Ok(())
    }
    pub fn last(&self)->Option<Commitment> {self.len.checked_sub(1).and_then(|index|self.get(index))}
    pub fn last_mut(&mut self)->Option<&mut Commitment> {self.len.checked_sub(1).and_then(|index|self.get_mut(index))}
    pub fn reader(&self)->CommitmentReader<'_> {CommitmentReader {store:self,cached:None}}
    pub fn iter(&self)->CommitmentIter<'_> {CommitmentIter {store:self,page:None,front:0,back:self.len()}}
    /// Every commitment held in full, by id: all that are not settled, and those settled on a page not yet sealed.
    pub(crate) fn live_records(&self)->impl Iterator<Item=&Commitment> {
        self.pages.iter().flat_map(CommitmentPage::resident)
    }
    pub fn storage_backing_bytes(&self)->u64 {
        let decoded=decoded_resident_bytes(&self.decoded.lock().expect("commitment page cache lock is not poisoned"));
        allocation_bytes(self.pages.capacity(),std::mem::size_of::<CommitmentPage>())
            +allocation_bytes(self.dirty.capacity(),std::mem::size_of::<u64>())
            +allocation_bytes(self.dirty_words.capacity(),std::mem::size_of::<usize>())
            +self.open_index.backing_bytes()
            +self.pages.iter().map(|page|match page {
                CommitmentPage::Live(records)=>allocation_bytes(records.capacity(),std::mem::size_of::<Commitment>()),
                CommitmentPage::Sealed(chunk)=>allocation_bytes(chunk.encoded.resident(),1)+allocation_bytes(chunk.pending.capacity(),std::mem::size_of::<Commitment>()),
            }).sum::<u64>()
            +decoded+self.seen.lock().expect("seen commitments lock is not poisoned").backing(seen_bytes)
    }
    pub(crate) fn seal_terminal(&mut self) {
        self.file_touched();
        let eligible_pages=self.len.saturating_sub(COMMITMENT_MUTABLE_TAIL)/COMMITMENT_PAGE_RECORDS;
        while self.eligible_pages<eligible_pages {self.mark_dirty(self.eligible_pages);self.eligible_pages+=1;}
        self.seal_terminal_pages(eligible_pages);
    }
    pub(crate) fn seal_all_terminal(&mut self) {
        self.file_touched();
        for page in 0..self.pages.len(){self.mark_dirty(page);}
        self.seal_terminal_pages(self.pages.len());
    }
    fn seal_terminal_pages(&mut self,eligible_pages:usize) {
        if self.dirty_words.is_empty(){return;}
        while let Some(word)=self.dirty_words.pop() {
            let mut bits=self.dirty[word];
            self.dirty[word]=0;
            while bits!=0 {
                let bit=bits.trailing_zeros() as usize;bits&=bits-1;
                let page=word*64+bit;
                if page<eligible_pages {self.seal_page(page);}
            }
        }
    }
    /// Seals a page that waits on few enough commitments, and one sealed already when some it waited on are settled since.
    fn seal_page(&mut self,page:usize) {
        let records=match self.pages.get(page) {
            Some(CommitmentPage::Live(records)) if !records.is_empty()&&records.iter().filter(|commitment|!settled(commitment)).count()<=COMMITMENT_PAGE_PENDING=>Cow::Borrowed(records),
            Some(CommitmentPage::Sealed(chunk)) if chunk.pending.iter().any(settled)=>Cow::Owned(chunk.whole()),
            _=>return,
        };
        let raw=postcard::to_allocvec(records.as_ref()).expect("commitment records serialize");
        let decoded_bytes=raw.len();
        let compressed=zstd::bulk::compress(&raw,COMMITMENT_COMPRESSION_LEVEL).expect("commitment page compresses");
        let encoded=Page::new(compressed,&Pages::default());
        let mut pending:Vec<Commitment>=records.iter().filter(|commitment|!settled(commitment)).cloned().collect();pending.shrink_to_fit();
        let chunk=CommitmentChunk {records:u16::try_from(records.len()).expect("commitment page size fits"),decoded_bytes,encoded,pending};
        self.pages[page]=CommitmentPage::Sealed(chunk);
        self.invalidate_decoded_page(page);
    }
    /// Moves to `pages` each sealed page that waits on nothing: it will not be sealed again.
    pub(crate) fn put_away(&mut self,pages:&Pages) {
        for page in &mut self.pages {if let CommitmentPage::Sealed(chunk)=page && chunk.pending.is_empty() {chunk.encoded.put_away(pages);}}
    }
    fn mark_dirty(&mut self,page:usize) {
        let word=page/64;let mask=1u64<<(page%64);
        if word>=self.dirty.len(){self.dirty.resize(word+1,0);}
        if self.dirty[word]&mask==0 {self.dirty[word]|=mask;self.dirty_words.push(word);}
    }
}

fn decoded_resident_bytes(decoded:&KeptFew<UnpackedPage>)->u64 {decoded.backing(unpacked_bytes)}
fn unpacked_bytes(page:&UnpackedPage)->u64 {allocation_bytes(page.bytes.capacity(),1)+allocation_bytes(page.starts.capacity(),std::mem::size_of::<u32>())}
fn seen_bytes(status:&CommitmentStatus)->u64 {
    let goods=|duty:&ObligationDuty|if let ObligationDuty::Give {goods}=duty {allocation_bytes(goods.goods.capacity(),std::mem::size_of::<Good>())} else {0};
    crate::memory::proposal_backing(&status.proposal)+allocation_bytes(status.obligations.capacity(),std::mem::size_of::<a2_protocol::ObligationStatus>())
        +status.obligations.iter().map(|obligation|goods(&obligation.duty)).sum::<u64>()
}
fn allocation_bytes(capacity:usize,item_size:usize)->u64 {
    u64::try_from(capacity.checked_mul(item_size).expect("commitment allocation fits")).expect("commitment allocation fits")
}

pub struct CommitmentRef<'a> {source:CommitmentRefSource<'a>}
enum CommitmentRefSource<'a> {Live(&'a Commitment),Page(Arc<Vec<Commitment>>,usize),One(Box<Commitment>)}
impl Deref for CommitmentRef<'_> {
    type Target=Commitment;
    fn deref(&self)->&Self::Target {match &self.source {CommitmentRefSource::Live(record)=>record,CommitmentRefSource::Page(records,index)=>&records[*index],CommitmentRefSource::One(record)=>record}}
}
impl Clone for CommitmentRef<'_> {
    fn clone(&self)->Self {match &self.source {CommitmentRefSource::Live(record)=>Self {source:CommitmentRefSource::Live(record)},CommitmentRefSource::Page(records,index)=>Self {source:CommitmentRefSource::Page(Arc::clone(records),*index)},CommitmentRefSource::One(record)=>Self {source:CommitmentRefSource::One(record.clone())}}}
}
impl std::fmt::Debug for CommitmentRef<'_> {
    fn fmt(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {self.deref().fmt(formatter)}
}
impl PartialEq for CommitmentRef<'_> {
    fn eq(&self,other:&Self)->bool {self.deref()==other.deref()}
}
impl Eq for CommitmentRef<'_> {}
impl CommitmentRef<'_> {
    fn to_owned_record(&self)->Commitment {self.deref().clone()}
}
impl serde::Serialize for CommitmentRef<'_> {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {serde::Serialize::serialize(self.deref(),serializer)}
}

pub struct CommitmentReader<'a> {store:&'a CommitmentStore,cached:Option<(usize,Arc<UnpackedPage>)>}
impl<'a> CommitmentReader<'a> {
    pub fn get(&mut self,index:usize)->Option<CommitmentRef<'a>> {
        if index>=self.store.len{return None;}
        let page= index/COMMITMENT_PAGE_RECORDS;
        let offset=index%COMMITMENT_PAGE_RECORDS;
        match self.store.pages.get(page)? {
            CommitmentPage::Live(records)=>Some(CommitmentRef {source:CommitmentRefSource::Live(records.get(offset)?)}),
            CommitmentPage::Sealed(chunk)=>{
                if let Some(at)=chunk.pending_at(index) {return Some(CommitmentRef {source:CommitmentRefSource::Live(&chunk.pending[at])});}
                if self.cached.as_ref().is_none_or(|(cached,_)|*cached!=page) {self.cached=Some((page,self.store.decoded_page(page,chunk)));}
                let unpacked=&self.cached.as_ref().expect("commitment chunk was unpacked").1;
                Some(CommitmentRef {source:CommitmentRefSource::One(Box::new(unpacked.record(offset)))})
            }
        }
    }
}

/// Every commitment in turn. It decodes whole pages and leaves the cache to those who read a few.
pub struct CommitmentIter<'a> {store:&'a CommitmentStore,page:Option<(usize,Arc<Vec<Commitment>>)>,front:usize,back:usize}
impl<'a> CommitmentIter<'a> {
    fn at(&mut self,index:usize)->Option<CommitmentRef<'a>> {
        let page=index/COMMITMENT_PAGE_RECORDS;
        let chunk=match &self.store.pages[page] {
            CommitmentPage::Live(records)=>return Some(CommitmentRef {source:CommitmentRefSource::Live(&records[index%COMMITMENT_PAGE_RECORDS])}),
            CommitmentPage::Sealed(chunk)=>chunk,
        };
        if let Some(at)=chunk.pending_at(index) {return Some(CommitmentRef {source:CommitmentRefSource::Live(&chunk.pending[at])});}
        if self.page.as_ref().is_none_or(|(held,_)|*held!=page) {self.page=Some((page,Arc::new(chunk.decode())));}
        self.page.as_ref().map(|(_,records)|CommitmentRef {source:CommitmentRefSource::Page(Arc::clone(records),index%COMMITMENT_PAGE_RECORDS)})
    }
}
impl<'a> Iterator for CommitmentIter<'a> {
    type Item=CommitmentRef<'a>;
    fn next(&mut self)->Option<Self::Item> {
        if self.front>=self.back{return None;}
        let index=self.front;self.front+=1;self.at(index)
    }
    fn size_hint(&self)->(usize,Option<usize>) {let remaining=self.back-self.front;(remaining,Some(remaining))}
}
impl ExactSizeIterator for CommitmentIter<'_> {}
impl DoubleEndedIterator for CommitmentIter<'_> {
    fn next_back(&mut self)->Option<Self::Item> {
        if self.front>=self.back{return None;}
        self.back-=1;self.at(self.back)
    }
}
impl<'a> IntoIterator for &'a CommitmentStore {
    type Item=CommitmentRef<'a>;
    type IntoIter=CommitmentIter<'a>;
    fn into_iter(self)->Self::IntoIter {self.iter()}
}

/// Whether nothing more can happen to a commitment, so that it is read and never written.
fn settled(commitment:&Commitment)->bool {commitment.receipt.is_some()&&matches!(commitment.phase,CPhase::Refused|CPhase::Expired|CPhase::Closed)}
impl CommitmentPage {
    fn resident(&self)->&[Commitment] {match self {Self::Live(records)=>records,Self::Sealed(chunk)=>&chunk.pending}}
}
impl CommitmentChunk {
    /// Where the commitment of that index stands among those kept apart.
    fn pending_at(&self,index:usize)->Option<usize> {self.pending.binary_search_by_key(&index,|commitment|commitment.id.index()).ok()}
    /// Every record of the page as it is now.
    fn whole(&self)->Vec<Commitment> {
        let mut records=self.decode();
        for commitment in &self.pending {records[commitment.id.index()%COMMITMENT_PAGE_RECORDS]=commitment.clone();}
        records
    }
    fn unzip(&self)->Vec<u8> {
        let bytes=crate::pages::unzip(&self.encoded.bytes(),self.decoded_bytes);
        assert_eq!(bytes.len(),self.decoded_bytes,"commitment page keeps its decoded byte count");bytes
    }
    /// The page with its records found. They are not self-delimiting, so finding them costs a decoding of each.
    fn unpack(&self)->UnpackedPage {
        let mut bytes=self.unzip();bytes.shrink_to_fit();
        let (records,mut rest)=postcard::take_from_bytes::<u32>(&bytes).expect("commitment page counts its records");
        assert_eq!(records,u32::from(self.records),"commitment page keeps its record count");
        let starts=(0..records).map(|_|{
            let start=u32::try_from(bytes.len()-rest.len()).expect("commitment page size fits");
            rest=postcard::take_from_bytes::<Commitment>(rest).expect("commitment record decodes").1;start
        }).collect();
        UnpackedPage {bytes,starts}
    }
    fn decode(&self)->Vec<Commitment> {
        let bytes=self.unzip();
        let records:Vec<Commitment>=postcard::from_bytes(&bytes).expect("commitment chunk decodes");
        assert_eq!(records.len(),usize::from(self.records),"commitment page keeps its record count");records
    }
}

impl serde::Serialize for CommitmentStore {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {
        use serde::ser::SerializeSeq;
        if a2_base::ids::events_held_walk() {return serializer.collect_seq(self.pages.iter().map(CommitmentPage::resident));}
        let mut sequence=serializer.serialize_seq(Some(self.len()))?;
        for commitment in self {sequence.serialize_element(&commitment)?;}
        sequence.end()
    }
}
impl<'de> serde::Deserialize<'de> for CommitmentStore {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        struct Records;
        impl<'de> serde::de::Visitor<'de> for Records {
            type Value=CommitmentStore;
            fn expecting(&self,formatter:&mut std::fmt::Formatter<'_>)->std::fmt::Result {formatter.write_str("an ordered commitment history")}
            fn visit_seq<A:serde::de::SeqAccess<'de>>(self,mut sequence:A)->Result<Self::Value,A::Error> {
                let mut store=CommitmentStore::default();
                while let Some(record)=sequence.next_element::<Commitment>()? {
                    if record.id.index()!=store.len(){return Err(serde::de::Error::custom("commitment IDs are not dense and ordered"));}
                    store.push(record);
                    // A long history is never all held in full, as it was not in the world that saved it.
                    if store.len()%COMMITMENT_PAGE_RECORDS==COMMITMENT_MUTABLE_TAIL {store.seal_terminal();}
                }
                Ok(store)
            }
        }
        deserializer.deserialize_seq(Records)
    }
}

/// The commitments that may still be open, ascending: each that was proposed or open when
/// last read, and each made since. A commitment is made proposed or open and is opened only
/// from proposed; once closed, refused or expired it is never either again, so one this
/// drops stays dropped and none open is missed. It is derived from the history alone, so
/// snapshots omit it, comparisons ignore it, and a restored world reads it afresh.
#[derive(Default, Clone)]
pub(crate) struct LiveCommitments {read:usize,ids:Vec<CommitmentId>,raid_read:usize,raid_ids:Vec<CommitmentId>}
impl PartialEq for LiveCommitments {fn eq(&self,_other:&Self)->bool {true}}
impl Eq for LiveCommitments {}
impl std::fmt::Debug for LiveCommitments {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {f.write_str("LiveCommitments")}}
impl LiveCommitments {
    /// Brings the list up to `commitments` and returns it.
    pub(crate) fn refresh(&mut self,commitments:&CommitmentStore)->&[CommitmentId] {
        assert!(self.read<=commitments.len(),"the commitment history only grows");
        let mut reader=commitments.reader();
        self.ids.extend((self.read..commitments.len()).map(|index|reader.get(index).expect("commitment slot exists").id));self.read=commitments.len();
        self.ids.retain(|id|reader.get(id.index()).is_some_and(|commitment|matches!(commitment.phase,CPhase::Proposed|CPhase::Open)));
        &self.ids
    }
    pub(crate) fn backing(&self)->u64 {crate::memory::vec_backing(&self.ids)+crate::memory::vec_backing(&self.raid_ids)}
    pub(crate) fn refresh_raid_calls(&mut self,commitments:&CommitmentStore) {
        assert!(self.raid_read<=commitments.len(),"the commitment history only grows");
        let mut reader=commitments.reader();
        for index in self.raid_read..commitments.len() {
            let commitment=reader.get(index).expect("commitment slot exists");
            if matches!(commitment.proposal,Proposal::RaidSignup {..}) {self.raid_ids.push(commitment.id);}
        }
        self.raid_read=commitments.len();
        self.raid_ids.retain(|id|reader.get(id.index()).is_some_and(|commitment|matches!(commitment.phase,CPhase::Proposed|CPhase::Open)));
    }
    pub(crate) fn raid_calls<'a>(&'a self,commitments:&'a CommitmentStore)->impl Iterator<Item=CommitmentRef<'a>>+'a {
        assert!(self.raid_read<=commitments.len(),"the commitment history only grows");
        let ids=self.raid_ids.iter().copied().chain((self.raid_read..commitments.len()).map(|index|CommitmentId(u32::try_from(index).expect("commitment ID fits"))));let mut reader=commitments.reader();
        ids.map(move |id|reader.get(id.index()).expect("raid call slot exists")).filter(|commitment|matches!(commitment.proposal,Proposal::RaidSignup {..}))
    }
}

/// The parties someone may be waiting to join, ascending: each that had someone waiting when
/// the list was last brought up, each someone has been put waiting for since, and each made
/// since. Nobody is put waiting for a party except by `join_party`, which notes it here, and
/// waiting only ever ends otherwise; so a party not among these has nobody waiting. It is
/// derived from the parties alone, so snapshots omit it, comparisons ignore it, and a restored
/// world reads every party afresh.
#[derive(Default, Clone)]
pub(crate) struct WaitingParties {read:usize,ids:Vec<PartyId>}
impl PartialEq for WaitingParties {fn eq(&self,_other:&Self)->bool {true}}
impl Eq for WaitingParties {}
impl std::fmt::Debug for WaitingParties {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {f.write_str("WaitingParties")}}
impl WaitingParties {
    /// Notes that someone was put waiting for `id`, dropping each listed party nobody waits for.
    fn note(&mut self,parties:&Ledger<Party>,id:PartyId) {
        self.file(parties);
        if let Err(at)=self.ids.binary_search(&id) {self.ids.insert(at,id);}
    }
    fn unfiled(&self,parties:&Ledger<Party>)->bool {self.read<parties.len()}
    fn file(&mut self,parties:&Ledger<Party>) {
        assert!(self.read<=parties.len(),"parties are only added to");
        self.ids.extend((self.read..parties.len()).map(|at|parties[at].id));self.read=parties.len();
        self.ids.retain(|listed|!parties[listed.index()].pending_members.is_empty());
    }
    /// Every party of `parties` someone may be waiting to join.
    fn listed<'a>(&'a self,parties:&'a Ledger<Party>)->impl Iterator<Item=&'a Party>+'a {
        assert!(self.read<=parties.len(),"parties are only added to");
        self.ids.iter().map(|id|&parties[id.index()]).chain((self.read..parties.len()).map(|at|&parties[at]))
    }
    pub(crate) fn backing(&self)->u64 {crate::memory::vec_backing(&self.ids)}
}

impl World {
    /// Whether a party has taken this person in and they wait for whoever leads it to be free: until then they can only wait.
    pub fn waiting_to_join(&self,player:PlayerId)->bool {self.waiting_parties.listed(&self.parties).any(|party|party.pending_members.contains(&player))}
    pub(crate) fn file_waiting_parties(&mut self) {if self.waiting_parties.unfiled(&self.parties) {let parties=&self.parties;self.waiting_parties.file(parties);}}
    /// Memory capacity can fall when strain rises or a learned way of life fades.
    /// Keep protected facts; evict the rest by news, confidence, age and key.
    pub(crate) fn trim_beliefs(&mut self,id:PlayerId) {
        let limit=self.belief_limit(id);
        if self.players[id.index()].beliefs.count()<=limit {return;}
        let fame_before=self.held_fame(id);
        while self.players[id.index()].beliefs.len()>limit {
            let player=&self.players[id.index()];
            let victim=player.beliefs.iter().enumerate().filter(|(_,belief)|!player.mind.intention.as_ref().is_some_and(|intention|intention.assumptions.iter().any(|assumption|crate::state::FactKey::from(&assumption.fact)==belief.key))&&!(self.content.facts[belief.key.kind.index()].args.first()==Some(&a2_content::FactType::Player)&&a2_model::state::befriended(&player.relations,PlayerId(belief.key.a)))).min_by_key(|(_,belief)|{let news=self.content.facts[belief.key.kind.index()].news.get();let freshness=mul_div(1000,1,i64::from(self.time.day().saturating_sub(belief.evidence.observed_at().unwrap_or(belief.learned).day()))+1);(i64::from(belief.confidence.get())*i64::from(news)*freshness,belief.learned,belief.key)}).map(|(at,_)|at).expect("memory capacity holds its protected facts");
            self.players[id.index()].beliefs.remove(victim);
        }
        self.update_held_fame(id,fame_before);
    }

    /// Takes in something seen, told or read. What the person's own map already answers
    /// is not a belief: they have walked it, and nothing said of it is kept.
    pub(crate) fn learn(&mut self, player:PlayerId, incoming:Belief) {
        self.learn_with_causes(player,incoming,&[]);
    }
    // Causes need owned storage only when a changed, retained fact is recorded.
    pub(crate) fn learn_with_causes(&mut self,player:PlayerId,incoming:Belief,causes:&[EventId]) {
        if self.map_answers(player,&incoming.key) {return;}
        self.learn_belief_with_causes(player,incoming,causes);
    }
    /// `learn`, of a belief the map does not answer or is about to.
    pub(crate) fn learn_belief(&mut self, player:PlayerId, incoming:Belief) {
        self.learn_belief_with_causes(player,incoming,&[]);
    }
    pub(crate) fn learn_belief_with_causes(&mut self, player:PlayerId, incoming:Belief,causes:&[EventId]) {
        self.learn_belief_with_causes_at(player,incoming,causes,None);
    }
    pub(crate) fn learn_belief_with_causes_at(&mut self, player:PlayerId, mut incoming:Belief,causes:&[EventId],existing_hint:Option<Result<usize,usize>>) {
        let kind=self.content.facts.get(incoming.key.kind.index()).expect("belief kind exists");
        let (kind_id,floor,cap,player_argument)=(kind.id,kind.floor,kind.cap,kind.args.first()==Some(&FactType::Player));
        let tracked=kind.track&&(self.content.runtime.fact_name(kind.id)!=Some(FactName::LocationExists)||self.content.locations.get(incoming.key.a as usize).is_some_and(|l|l.hidden));
        // What arrives is often a copy of its teller's belief, whose learning is not this one's. The
        // delivery's own event is the first it was given; plain sight has none.
        incoming.learned_event=causes.first().copied();
        let delivered=incoming.value;
        let mut first_learning_stands=false;
        if incoming.source==Source::Observed && incoming.evidence.known_origin().is_none() {
            let own=a2_protocol::EvidenceId {actor:player,at:incoming.learned};
            if incoming.evidence==StoredEvidence::default() {incoming.evidence=StoredEvidence::seen(own);}
            else {let at=incoming.learned;incoming.evidence.amend(|origin,held|{*origin=Some(own);held.known_origin=Some(own);held.observed_at=Some(at);});}
        }
        if incoming.confidence.get()<floor{return;}
        // Each kind occupies one sorted range of the memory: the held key is looked for directly,
        // and the range is only computed when cap eviction might apply.
        let kind_range=|beliefs:&[Belief]|{let start=beliefs.partition_point(|b|b.key.kind<kind_id);(start,start+beliefs[start..].partition_point(|b|b.key.kind<=kind_id))};
        let search=existing_hint.unwrap_or_else(||self.players[player.index()].beliefs.binary_search_by_key(&incoming.key,|b|b.key));
        let existing=search.ok();
        let mut misinformation=None;
        let receipt=incoming.evidence.received();
        // An unchanged repeat delivery with matching receipt teaches nothing new.
        // Decide from the held belief so no copy is made only to discard it.
        if let Some(i)=existing {
            let old=&self.players[player.index()].beliefs[i];
            if old.value==incoming.value && let Some(r)=receipt && (old.evidence.received()==Some(r)||old.evidence.has_prior_receipt(r)) {return;}
            if old.value!=incoming.value && incoming.source==Source::Observed && !matches!(old.source,Source::Told(_)) {
                incoming.contested=true;
            } else {
                let old=old.clone();
                // A caller's changed appointment supersedes their earlier direct notice.
                // Keep this delivery's trust-adjusted confidence: certainty about the old
                // appointment is no evidence for its replacement. Equal-minute deliveries
                // follow the causal order in which the caller announces and tells them.
                let owner_revised_notice=matches!(self.content.runtime.fact_name(incoming.key.kind),Some(FactName::RaidMeeting|FactName::RaidMeetingLocation))
                    &&matches!(incoming.source,Source::Told(owner) if owner.0==incoming.key.b)
                    &&(old.source==Source::Observed||(old.source==incoming.source&&old.hops==1))&&incoming.hops==1&&incoming.learned>=old.learned;
                if old.value==incoming.value {
                    let origin=incoming.evidence.known_origin();
                    let repeated=origin.is_some_and(|origin|old.evidence.known_origin()==Some(origin)||old.evidence.has_support(origin)||old.evidence.support_full())
                        ||(origin.is_none()&&old.source==incoming.source);
                    let (incoming_origin,came)=incoming.evidence.parts();
                    let (old_origin,mut held)=old.evidence.parts();
                    if let Some(prev)=held.received && Some(prev)!=receipt {held.push_prior_receipt(prev);}
                    held.received=receipt;
                    held.repetitions=held.repetitions.saturating_add(1);
                    if let Some(origin)=origin && !repeated {held.push_support(origin);}
                    if came.observed_at.is_some() {held.observed_at=came.observed_at;held.observed_remainder=came.observed_remainder;}
                    incoming.confidence=if repeated {old.confidence.max(incoming.confidence)}else{Permille::new(i32::from(old.confidence.get())+mul_div(i64::from(1000-old.confidence.get()),i64::from(incoming.confidence.get()),1000) as i32)};
                    // Reinforcement increases confidence without renewing the selected source's
                    // receipt time. Direct observation alone refreshes same-day contradiction protection.
                    if source_rank(&old)<source_rank(&incoming)||(source_rank(&old)==source_rank(&incoming)&&incoming.source!=Source::Observed) {incoming.source=old.source.clone();incoming.hops=old.hops;incoming.learned=old.learned;}
                    let same=incoming.source==old.source&&incoming.learned==old.learned;
                    if !same {held.known_origin=origin;}
                    incoming.evidence=StoredEvidence::of(if same {old_origin} else {incoming_origin},held);
                    incoming.contested|=old.contested;
                    // Hearing or seeing again what is already held teaches nothing: the first learning stands.
                    first_learning_stands=old.learned_event.is_some();
                    incoming.learned_event=old.learned_event.or(incoming.learned_event);
                } else if incoming.source==Source::Observed {
                    if let Source::Told(teller)=old.source && teller!=player && old.hops==1 {
                        let location=self.players[player.index()].body.location;
                        let event=self.record(Receipt::Misinformed {learner:player,teller,what:old.key,confidence:i32::from(old.confidence.get()),actual:incoming.value},location);
                        misinformation=Some((teller,event,old.confidence));
                    }
                    incoming.contested=true;
                } else if !owner_revised_notice && old.source==Source::Observed && old.evidence.observed_at().is_some_and(|at|at>=incoming.learned) {
                    let mut retained=old;retained.contested=true;incoming=retained;
                } else if !owner_revised_notice {
                    let losing=old.confidence.min(incoming.confidence);
                    if old.confidence>=incoming.confidence {incoming=old;}
                    incoming.confidence=Permille::new(i32::from(incoming.confidence.get())-mul_div(i64::from(losing.get()),1,i64::from(self.content.tuning.conflicting_evidence_divisor)) as i32);
                    incoming.contested=true;
                }
            }
        }
        let beliefs=&self.players[player.index()].beliefs;
        let search=if misinformation.is_some() {beliefs.binary_search_by_key(&incoming.key,|b|b.key)} else {search};
        let existing=search.ok();
        let changed=existing.is_none_or(|i|{let old=&beliefs[i];old.value!=incoming.value||old.confidence!=incoming.confidence||old.source!=incoming.source||old.hops!=incoming.hops||old.contested!=incoming.contested});
        // The record below needs the delivery's scalars after the delivery itself
        // is stored by move. All copies but the small source clone.
        let (key,value,confidence,hops)=(incoming.key,incoming.value,incoming.confidence,incoming.hops);
        let source=incoming.source.clone();
        // No memory holds fewer than the pack's limit, so a memory with room for one more under
        // it decides nothing by its own, larger limit, which need not be reckoned.
        let floor_limit=usize::from(self.content.tuning.belief_limit);
        let limit=if beliefs.len()<floor_limit {floor_limit} else {self.belief_limit(player)};
        let has_room=beliefs.len()<=limit;
        let mut fame=self.fame_touch(player);
        // Replacing a retained key cannot increase either bound. Overfull pinned sets
        // still need eviction when a friendship or intention stops protecting them.
        let fast_replace=existing.is_some_and(|index|incoming.confidence.get()>=floor&&has_room&&{
            let beliefs=&self.players[player.index()].beliefs;
            let c=usize::from(cap);
            if beliefs.len()<=c {true}
            else if index>=c&&beliefs[index-c].key.kind==kind_id {false}
            else if beliefs.get(index+c).is_some_and(|b|b.key.kind==kind_id) {false}
            else {
                let low=index.saturating_sub(c);
                let high=(index+c).min(beliefs.len());
                let s=low+beliefs[low..index].partition_point(|b|b.key.kind<kind_id);
                let e=index+1+beliefs[index+1..high].partition_point(|b|b.key.kind==kind_id);
                e-s<=c
            }
        });
        if fast_replace {
            let index=existing.expect("fast_replace requires existing");
            let content=&self.content;
            let beliefs=&mut self.players[player.index()].beliefs;
            fame.replace(content,&beliefs[index],&incoming);
            beliefs[index]=incoming;
        } else {
            // Protection is asked of very few beliefs: only one that would otherwise be
            // the next to go. It is answered from the few assumptions and the relationship
            // list directly, so a new fact costs no allocation and no set to build.
            let content=&self.content;let today=self.time.day();
            let today_start_min=today.saturating_mul(a2_base::time::MINUTES_PER_DAY).saturating_sub(a2_base::time::T0_MINUTE_OF_DAY);
            let learner=&mut self.players[player.index()];
            let (beliefs,mind,relations)=(&mut learner.beliefs,&learner.mind,&learner.relations);
            let assumptions=mind.intention.as_ref().map(|intention|&intention.assumptions).filter(|a|!a.is_empty());
            let pinned=|key:&FactKey|assumptions.is_some_and(|a|a.iter().any(|assumption|FactKey::from(&assumption.fact)==*key));
            let friend=|id:u32|a2_model::state::befriended(relations,PlayerId(id));
            if incoming.confidence.get()<floor&&!pinned(&incoming.key)&&!(player_argument&&friend(incoming.key.a)) {if let Some(index)=existing{fame.remove(content,&beliefs[index]);beliefs.remove(index);}self.settle_fame(fame);return;}
            // Evaluate retention with the incoming key present, but allocate its slot only
            // after eviction. Inserting a temporary extra entry can double a full Vec's backing.
            #[derive(Clone, Copy)]
            enum Candidate {Held(usize),Incoming}
            // The unprotected belief with the least rank, the earliest of equals. A belief is
            // ranked before it is asked about protection, which most never are.
            fn least<'a,R:Ord>(candidates:impl Iterator<Item=(Candidate,&'a Belief)>,rank:impl Fn(&Belief)->R,protected:impl Fn(&Belief)->bool)->Option<Candidate> {
                let mut least:Option<(R,Candidate)>=None;
                for (candidate,belief) in candidates {
                    let rank=rank(belief);
                    if least.as_ref().is_none_or(|(held,_)|rank<*held)&&!protected(belief) {least=Some((rank,candidate));}
                }
                least.map(|(_,candidate)|candidate)
            }
            // The eviction that makes room for the newcomer: it takes the evicted slot and the
            // beliefs between the two places move by one, which leaves the order removing one and
            // inserting the other would, without moving the rest of the memory twice.
            fn take_place(beliefs:&mut [Belief],index:usize,retained:&Belief) {
                let at=beliefs.binary_search_by_key(&retained.key,|b|b.key).expect_err("incoming key is new");
                beliefs[index]=retained.clone();
                if at<=index {beliefs[at..=index].rotate_right(1);} else {beliefs[index..at].rotate_left(1);}
            }
            let (start,mut end)=if beliefs.len()+usize::from(existing.is_none())<=usize::from(cap) {(0,0)} else {kind_range(beliefs)};
            let mut pending=match existing {Some(i)=>{fame.replace(content,&beliefs[i],&incoming);beliefs[i]=incoming;None},None=>Some(&incoming)};
            let mut evicted=false;
            // Evictions for the kind's cap stay inside its range, so only its end moves.
            loop {
                if end-start+usize::from(pending.is_some())<=usize::from(cap){break;}
                let victim=least(beliefs[start..end].iter().enumerate().map(|(i,b)|(Candidate::Held(start+i),b)).chain(pending.iter().map(|b|(Candidate::Incoming,*b))),
                    |b|(b.confidence,b.learned,b.key),|b|pinned(&b.key)||(player_argument&&friend(b.key.a)));
                let Some(victim)=victim else {break;};
                match (victim,pending) {
                    // The last eviction the cap asks for, in a memory that then has room: the
                    // newcomer takes the place made for it.
                    (Candidate::Held(index),Some(retained)) if end-start<=usize::from(cap)&&beliefs.len()<=limit=>{fame.remove(content,&beliefs[index]);fame.insert(content,retained);take_place(beliefs,index,retained);pending=None;evicted=true;},
                    (Candidate::Held(index),_)=>{fame.remove(content,&beliefs[index]);beliefs.remove(index);end-=1;evicted=true;},
                    (Candidate::Incoming,_)=>pending=None,
                }
            }
            const FRESHNESS:[u16;32]=[1000,500,333,250,200,166,142,125,111,100,90,83,76,71,66,62,58,55,52,50,47,45,43,41,40,38,37,35,34,33,32,31];
            let deed=content.runtime.fact(FactName::Deed);
            while beliefs.len()+usize::from(pending.is_some())>limit {
                let victim=least(beliefs.iter().enumerate().map(|(i,b)|(Candidate::Held(i),b)).chain(pending.iter().map(|b|(Candidate::Incoming,*b))),
                    |b| {
                        let news=if Some(b.key.kind)==deed {content.deeds[b.key.b as usize].news.get()} else {content.facts[b.key.kind.index()].news.get()};
                        let t=b.evidence.observed_at().unwrap_or(b.learned);
                        let age=if t.0>=today_start_min {0} else {today.saturating_sub(t.day())};
                        let freshness=if let Some(&f)=FRESHNESS.get(age as usize) {u64::from(f)} else {1000/(u64::from(age)+1)};
                        (u64::from(b.confidence.get())*u64::from(news)*freshness,b.learned,b.key)
                    },
                    |b|pinned(&b.key)||(content.facts[b.key.kind.index()].args.first()==Some(&FactType::Player)&&friend(b.key.a))).expect("overfull belief set");
                match victim {
                    Candidate::Held(index)=>{
                        fame.remove(content,&beliefs[index]);
                        evicted=true;
                        match pending {
                            Some(retained) if beliefs.len()==limit=>{fame.insert(content,retained);take_place(beliefs,index,retained);pending=None;},
                            _=>{beliefs.remove(index);},
                        }
                    },
                    Candidate::Incoming=>pending=None,
                }
            }
            if let Some(retained)=pending {
                fame.insert(content,retained);
                let index=if evicted {beliefs.binary_search_by_key(&retained.key,|b|b.key).expect_err("incoming key is new")} else {search.expect_err("incoming key is new")};
                insert_belief_with_growth(beliefs,index,retained.clone());
            }
        }
        self.settle_fame(fame);
        if changed && tracked && (fast_replace || self.players[player.index()].beliefs.binary_search_by_key(&key,|b|b.key).is_ok()) {
            {self.propagation.push(PropagationRecord::new(self.time,player,key,value,confidence,source.clone(),hops));}
            let seen_tally=source==Source::Observed&&matches!(self.content.runtime.fact_name(kind_id),Some(FactName::Deed|FactName::GuildDeed));
            if !seen_tally {
                let causes=causes.iter().copied().map(|event|Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect();
                let event=self.record_with_causes(Receipt::FactLearned {learner:player,what:key,value,hops:i32::from(hops)},self.players[player.index()].body.location,Some(Vec::new()),causes,None);
                // The recorded learning is where the value was taken in. Not when the value was held already and this
                // only made it surer, nor when this delivery lost to what was held and the record is of a doubt: then
                // the earlier learning stands.
                let beliefs=&mut self.players[player.index()].beliefs;
                if value==delivered && !first_learning_stands && let Ok(at)=beliefs.binary_search_by_key(&key,|b|b.key) {beliefs[at].learned_event=Some(event);}
            }
        }
        // Relationship feedback learns an observed reputation and can correct another claim.
        // Commit this correction first so mutually sourced reputations cannot blame stale claims forever.
        if let Some((teller,event,confidence))=misinformation {self.blame_misinformer(player,teller,event,confidence);}
    }
    /// What finding a first-hand teller wrong does to how `player` holds them: the memory of it, the act
    /// held as theirs, and less reliance on their word, by how sure the false word had made them.
    pub(crate) fn blame_misinformer(&mut self,player:PlayerId,teller:PlayerId,event:EventId,confidence:Permille) {
        self.relation_effect(player,teller,RelRuleName::MisinformedMe,event,None);
        self.witness_incidents(event,&[player]);
        if let Some(edge)=self.players[player.index()].relations.iter_mut().find(|r|r.to==teller) {edge.reliability[0]=Signed::new(i32::from(edge.reliability[0])-mul_div(i64::from(confidence.get()),1,i64::from(self.content.tuning.misinformation_trust_divisor)) as i32).get();}
    }

    /// What is so of a fact in this minute, where the pack says how it is known. A reader
    /// of a finished run may ask; a decision never holds a world to ask it of.
    pub fn truth(&self,key:&FactKey)->Option<i32> {
        if !self.valid_world_fact(&(*key).into()){return None;}
        let truth=self.content.runtime.truth(key.kind)?;
        match truth {
            // Every kind of monster has a way of fighting that can be learned: there is something to know.
            Truth::MomentPlace=>self.content.moments.get(key.a as usize).map(|row|i32::from(row.location.0)),
            Truth::MonsterTechnique=>Some(1),
            Truth::ZoneVenom=>self.venom_truth(key.a),
            Truth::IngredientHarm=>self.harm_truth(key.a),
            Truth::LocationExists=>self.content.locations.get(usize::try_from(key.a).ok()?).map(|_|1),
            // A way that has not opened is no way yet: there is nothing true to say of it.
            Truth::Route=>self.content.edges.iter().find(|e|(u32::from(e.from.0)==key.a&&u32::from(e.to.0)==key.b)||(u32::from(e.to.0)==key.a&&u32::from(e.from.0)==key.b)).filter(|e|self.edge_open(e)).map(|e|i32::from(e.minutes)),
            // Only a fall is news: of a boss still standing there is nothing to hold.
            Truth::BossFallen=>self.bosses.get(usize::try_from(key.a).ok()?)?.fallen.map(|_|1),
            Truth::ZoneDanger=> {
                let location=self.content.locations.get(usize::try_from(key.a).ok()?)?;
                if self.content.is_retired(location.id){return None;}
                if location.safe{return Some(0);}
                // Where nothing wanders nothing is met: a boss's room is as dangerous as its boss, which is another fact.
                let Some(table_id)=location.encounter_table else {return Some(0);};
                if self.content.is_retired(table_id){return None;}
                let table=self.content.encounter_tables.get(table_id.index())?;
                let mut meetings=Vec::new();
                for group in &table.groups {if self.content.is_retired(group.monster)||group.count==0||group.weight==0{continue;}self.content.monsters.get(group.monster.index())?;meetings.push((self.effective_monster_danger(group.monster,group.count),i64::from(group.weight)));}
                let weight:i64=meetings.iter().map(|(_,weight)|weight).sum();
                if weight==0{return None;}
                meetings.sort_by_key(|(danger,_)|std::cmp::Reverse(*danger));
                let mut reached=0i64;
                meetings.into_iter().find(|(_,weight_of)|{reached+=weight_of;reached*1000>=weight*WORST_COMMON_MEETINGS_PERMILLE}).map(|(danger,_)|danger)
            },
            Truth::ZoneMaterial=> {
                let location=self.content.locations.get(usize::try_from(key.a).ok()?)?;
                let table=self.content.encounter_tables.get(location.encounter_table?.index())?;
                // A key something there carries is to be had there too, one at a time.
                let carried=|monster:MonsterId|self.content.keys.iter().any(|def|u32::from(def.item.0)==key.b&&def.from==a2_content::Origin::Drop(monster)).then_some(1);
                Some(i32::from(table.groups.iter().filter_map(|g|self.content.monsters[g.monster.index()].drops.iter().find(|d|u32::from(d.item.0)==key.b).map(|d|d.quantity).or_else(||carried(g.monster))).max().unwrap_or(0)))
            },
            Truth::QuestAvailable=>self.content.quests.get(usize::try_from(key.b).ok()?).map(|q|i32::from(u32::from(q.location.0)==key.a)),
            Truth::VendorPrice=>match u16::try_from(key.a).ok().and_then(|at|self.content.runtime.vendors_at(LocationId(at),self.content.vendors.len())) {
                Some(ids)=>ids.iter().flat_map(|id|&self.content.vendors[id.index()].stock).find(|s|u32::from(s.item.0)==key.b).map(|s|i32::try_from(s.price).expect("a vendor price fits a belief")),
                None=>self.content.vendors.iter().filter(|v|u32::from(v.location.0)==key.a).flat_map(|v|&v.stock).find(|s|u32::from(s.item.0)==key.b).map(|s|i32::try_from(s.price).expect("a vendor price fits a belief")),
            },
            Truth::MarketPrice=> {
                let prices=self.market.get(usize::try_from(key.a).ok()?)?;
                if prices.is_empty(){return None;}
                let total=prices.iter().try_fold(0i64,|sum,price|sum.checked_add(i64::from(*price))).expect("market price sum overflow");
                let count=i64::try_from(prices.len()).expect("market sample count fits");
                Some(i32::try_from(mul_div(total,1,count)).expect("market price fits belief"))
            },
            Truth::BossPattern=>self.content.bosses.get(usize::try_from(key.a).ok()?)?.phases.get(usize::try_from(key.b.checked_sub(1)?).ok()?).map(|p|i32::from(p.pattern.0)),
            Truth::BossStrength=>self.content.bosses.get(usize::try_from(key.a).ok()?).map(|b|i32::try_from(b.recommended_power).expect("power fits fact")),
            Truth::RaidMeeting=>self.live_commitments.raid_calls(&self.standing.commitments).find(|c|c.phase==CPhase::Open&&c.created_by.0==key.b&&matches!(c.proposal,Proposal::RaidSignup {boss} if u32::from(boss.0)==key.a)).map(|c|i32::try_from(c.window.start.0).expect("meeting time fits fact")),
            Truth::RaidMeetingLocation=>self.live_commitments.raid_calls(&self.standing.commitments).find(|c|c.phase==CPhase::Open&&c.created_by.0==key.b&&matches!(c.proposal,Proposal::RaidSignup {boss} if u32::from(boss.0)==key.a)).and_then(|c|c.location).map(|at|i32::from(at.0)),
            Truth::DwellingHolder=>self.dwelling_holder(key.a),
            Truth::TavernStanding=>self.tavern_standing(LocationId(u16::try_from(key.a).ok()?)),
            Truth::TavernGuild=>self.tavern_at(LocationId(u16::try_from(key.a).ok()?)).and_then(|index|self.taverns[index].guild).map(|group|i32::try_from(group.0).expect("a group fits a fact")),
            Truth::StockPrice=>self.stock_price(LocationId(u16::try_from(key.a).ok()?),*a2_base::Stock::ALL.get(usize::try_from(key.b).ok()?)?).map(|price|i32::try_from(price).expect("a price fits a fact")),
            Truth::KeySource=>self.content.key(ItemKindId(u16::try_from(key.a).ok()?)).and_then(|key|self.key_source(key)).map(|location|i32::from(location.0)),
            Truth::TrapSet=>self.traps.get(usize::try_from(key.a).ok()?).map(|_|1),
            Truth::HiddenRoom=>self.rooms.get(usize::try_from(key.a).ok()?).map(|_|1),
            Truth::ChestUnopened=>self.chests.get(usize::try_from(key.a).ok()?).map(|chest|i32::from(chest.opened_by.is_none())),
            Truth::PlayerSkill=>{let skill=SkillId(u16::try_from(key.b).ok()?);self.players.get(usize::try_from(key.a).ok()?).map(|p|i32::from(p.proficiency.get(&skill).copied().unwrap_or(Permille::ZERO).get()))},
        }
    }

    pub(crate) fn observe_facts(&mut self,player:PlayerId) {
        let location=self.players[player.index()].body.location;
        self.chart_here(player);self.see_people(player);
        let mut keys=Vec::new();
        if let Some(briefing)=self.content.public_briefings.iter().find(|briefing|briefing.location==location) {
            keys.extend(briefing.teaches.iter().map(|fact|{
                let key=FactKey {kind:fact.kind,a:fact.a,b:fact.b};
                self.truth(&key).expect("public briefing requires authored geographic truth");
                key
            }));
        }
        for &(kind, name) in self.content.runtime.named_facts() {
            match name {
                FactName::ZoneDanger=>keys.push(FactKey {kind,a:u32::from(location.0),b:0}),
                FactName::ZoneMaterial=>if matches!(self.players[player.index()].activity.as_ref().map(|a|&a.action),Some(Action::Hunt {..}|Action::Explore)) && let Some(table)=self.content.locations[location.index()].encounter_table {for group in &self.content.encounter_tables[table.index()].groups {for drop in &self.content.monsters[group.monster.index()].drops {keys.push(FactKey {kind,a:u32::from(location.0),b:u32::from(drop.item.0)});}}},
                FactName::BossFallen=>keys.extend(self.fallen_seen_from(location).into_iter().map(|boss|FactKey {kind,a:u32::from(boss.0),b:0})),
                FactName::QuestAvailable=>keys.extend(self.content.quests_at(location).iter().map(|quest|FactKey {kind,a:u32::from(location.0),b:u32::from(quest.0)})),
                FactName::VendorPrice=>match self.content.runtime.vendors_at(location,self.content.vendors.len()) {
                    Some(here)=>if !here.is_empty() {self.price_keys(player,location,kind,&mut keys,here.iter().map(|id|&self.content.vendors[id.index()]))},
                    None=>if self.content.vendors.iter().any(|vendor|vendor.location==location) {self.price_keys(player,location,kind,&mut keys,self.content.vendors.iter().filter(|vendor|vendor.location==location))},
                },
                FactName::DwellingHolder=>match self.content.runtime.dwellings_at(location,self.content.dwellings.len()) {
                    Some(standing)=>keys.extend(standing.iter().filter(|id|!self.dwellings[id.index()].tenants.is_empty()).map(|id|FactKey {kind,a:u32::from(id.0),b:0})),
                    None=>keys.extend(self.held_dwellings(kind,location)),
                },
                FactName::TavernStanding=>if self.tavern_at(location).is_some() {keys.push(FactKey {kind,a:u32::from(location.0),b:0});},
                FactName::TavernGuild=>if self.tavern_at(location).is_some() {keys.push(FactKey {kind,a:u32::from(location.0),b:0});},
                _=>{},
            }
        }
        keys.sort();keys.dedup();
        for key in keys {if let Some(value)=self.truth(&key){self.learn(player,Belief {learned_event:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}}
        self.forget_neutral_tavern(player,location);
        self.forget_empty_dwellings(player,location);
        self.read_registry(player);
    }
    fn price_keys<'a>(&self,player:PlayerId,location:LocationId,kind:FactKindId,keys:&mut Vec<FactKey>,vendors:impl Iterator<Item=&'a a2_content::VendorDef>) {
        let shopping=self.shopping(player);
        for vendor in vendors {for stock in vendor.stock.iter().filter(|stock|self.price_is_kept(player,&shopping,stock.item)) {keys.push(FactKey {kind,a:u32::from(location.0),b:u32::from(stock.item.0)});}}
    }

    pub(crate) fn read_raid_board(&mut self,player:PlayerId) {
        let location=self.players[player.index()].body.location;
        let mut posted:Vec<(BossId,PlayerId)>=Vec::new();let mut first_call_of:BTreeMap<(BossId,PlayerId),(a2_base::SimTime,Option<LocationId>)>=BTreeMap::new();
        self.live_commitments.refresh_raid_calls(&self.standing.commitments);
        for call in self.live_commitments.raid_calls(&self.standing.commitments).filter(|call|call.phase==CPhase::Open) {
            let Proposal::RaidSignup {boss}=call.proposal else {continue;};
            first_call_of.entry((boss,call.created_by)).or_insert((call.window.start,call.location));
            if call.location==Some(location) {posted.push((boss,call.created_by));}
        }
        if posted.is_empty() {return;}
        let kinds=[FactName::RaidMeeting,FactName::RaidMeetingLocation].map(|name|self.content.runtime.fact(name).expect("raid fact kind exists"));
        for (boss,organizer) in posted {
            let (start,at)=first_call_of[&(boss,organizer)];
            for kind in kinds {
                let key=FactKey {kind,a:u32::from(boss.0),b:organizer.0};
                if !self.valid_world_fact(&key.into()) {continue;}
                let value=match self.content.runtime.truth(kind) {
                    Some(a2_content::runtime::Truth::RaidMeeting)=>Some(i32::try_from(start.0).expect("meeting time fits fact")),
                    Some(a2_content::runtime::Truth::RaidMeetingLocation)=>at.map(|at|i32::from(at.0)),
                    _=>unreachable!("raid board facts are raid meetings"),
                };
                if let Some(value)=value {self.learn(player,Belief {learned_event:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});}
            }
        }
    }

    pub(crate) fn social_can_talk(&self,from:PlayerId,to:PlayerId)->bool {
        let (Some(a),Some(b))=(self.players.get(from.index()),self.players.get(to.index())) else {return false;};
        let traveling=|p:&Player|matches!(p.activity.as_ref().map(|a|&a.action),Some(Action::Travel {..}));
        from!=to&&a.is_alive()&&b.is_alive()&&(a.relations.iter().any(|r|r.to==to&&r.friend)||(a.body.location==b.body.location&&!traveling(a)&&!traveling(b)))
    }

    pub(crate) fn tell_fact(&mut self,from:PlayerId,to:PlayerId,belief:Belief) {
        self.tell_fact_with_cause(from,to,belief,None);
    }
    pub(crate) fn admit_fabrication(&mut self,from:PlayerId,to:PlayerId,key:FactKey)->Result<(),Failure> {
        if !self.social_can_talk(from,to) {return Err(Failure::TargetUnavailable);}
        // What is owned to is something the listener has from this speaker: a fact they were told, or, named by
        // its deed, a particular act the speaker laid to someone.
        let told_fact=self.knowledge_of(to,&key).is_some_and(|held|held.source==Source::Told(from));
        let charged=(Some(key.kind)==self.content.runtime.fact(FactName::Deed)).then(||u16::try_from(key.b).ok().map(DeedKindId)).flatten().filter(|deed|deed.index()<self.content.deeds.len());
        let told_act=charged.is_some_and(|deed|self.players[to.index()].incidents.held().iter().any(|held|held.doer.0==key.a&&held.source==a2_protocol::IncidentSource::Told {by:from}&&self.content.incidents[held.kind.index()].deed==Some(deed)&&held.evidence.known_origin().is_some_and(|origin|origin.actor==from)));
        if !told_fact&&!told_act {return Err(Failure::InvalidParams);}
        let event=self.record(Receipt::FabricationAdmitted {speaker:from,listener:to,what:key},self.players[from.index()].body.location);
        // A delivered self-admission warrants a different judgment from mere inaccuracy.
        // The engine does not inspect hidden intent or assert this confession is true.
        self.relation_effect(to,from,RelRuleName::AdmittedFabrication,event,None);
        // The listener no longer takes the speaker's word for those acts; they keep them as what they were once told.
        if let Some(deed)=charged {self.withdraw_word_of(to,from,PlayerId(key.a),deed);}
        Ok(())
    }
    /// How sure `to` is of something `from` tells them at the teller's own `confidence`: what the teller can
    /// call to mind of it, taken at the hearer's trust in the teller (or, of a stranger, at the name the hearer
    /// holds for them, or at the pack's plain share), and lessened by one retelling. A fact and an incident
    /// are reckoned alike.
    pub(crate) fn told_confidence(&self,from:PlayerId,to:PlayerId,confidence:Permille)->Permille {
        let trust=self.players[to.index()].relations.iter().find(|r|r.to==from).map(|r|i32::from(Signed::new(i32::from(r.trust.get())+i32::from(r.reliability[0])).get()));
        let name=self.held_name(to,from);
        let reputation=(name.weight>0).then_some(name.standing);
        let factor=trust.or(reputation).map(|t|self.content.runtime.curve(CurveName::TrustFactor).map(|id|&self.content.curves[id.index()]).expect("trust curve exists").curve.eval(t)).unwrap_or(i32::from(self.content.tuning.confidence_tell));
        let accessible=mul_div(i64::from(confidence.get()),i64::from(self.retrieval_share(from).get()),1000);
        let trusted=mul_div(accessible,i64::from(factor),1000);
        Permille::new(mul_div(trusted,i64::from(self.content.tuning.hop_decay),1000) as i32)
    }
    pub(crate) fn tell_fact_with_cause(&mut self,from:PlayerId,to:PlayerId,mut belief:Belief,cause:Option<EventId>) {
        if from==to {return;}
        let own=Some(a2_protocol::EvidenceId {actor:from,at:belief.learned});let seen=belief.source==Source::Observed;
        belief.evidence.amend(|origin,held|{
            if seen&&origin.is_none() {*origin=own;held.known_origin=own;held.observed_at=own.map(|own|own.at);}
            held.observed_remainder=0;held.received=own;
        });
        belief.confidence=self.told_confidence(from,to,belief.confidence);
        if Some(belief.key.kind)==self.content.runtime.fact(FactName::Deed)&&belief.key.a==from.0 {belief.confidence=belief.confidence.min(Permille::new(i32::from(self.content.renown.brag_confidence)));}
        belief.source=Source::Told(from);belief.hops=belief.hops.saturating_add(1);belief.learned=self.time;
        self.learn_with_causes(to,belief,cause.as_slice());
    }

    pub(crate) fn relation_effect(&mut self,from:PlayerId,to:PlayerId,rule:RelRuleName,event:EventId,commitment:Option<CommitmentId>) {
        if from==to{return;}
        let rule_id=self.content.runtime.rel_rule(rule).unwrap_or_else(||panic!("missing relationship rule {}",rule.name()));
        self.relation_effect_id(from,to,rule_id,event,commitment);
    }
    /// Shared encounters and social rules retain ties under the same eviction bound.
    pub(crate) fn ensure_relationship(&mut self,from:PlayerId,to:PlayerId)->Option<usize> {
        if from==to {return None;}
        let limit=usize::from(self.content.tuning.relationship_limit);
        #[cfg(feature = "memory-audit")]
        if self.players[from.index()].relations.len()>=limit&&!self.players[from.index()].relations.iter().any(|edge|edge.to==to) {crate::memory::capture(self);}
        if let Some(at)=a2_model::state::tie(&self.players[from.index()].relations,to) {return Some(at);}
        if self.players[from.index()].relations.len()>=limit {
            if self.standing.commitments.unfiled() {self.standing.commitments.file_touched();}
            let bound_by_agreement:Vec<PlayerId>=self.standing.commitments.open_counterparts(from).collect();
            let edges=&mut self.players[from.index()].relations;
            let eviction=edges.iter().enumerate().filter(|(_,r)|!r.friend&&!bound_by_agreement.contains(&r.to)).min_by_key(|(_,r)|(i32::from(r.familiarity.get())+i32::from(r.trust.get()).abs()+i32::from(r.affinity.get()).abs(),r.to)).map(|(i,_)|i);
            if let Some(index)=eviction {edges.remove(index);}else{return None;}
        }
        let edges=&mut self.players[from.index()].relations;
        edges.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to,familiarity:Permille::ZERO,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:false,last_contact:self.time.day(),memories:Vec::new(),seen:None,dead:false,occupation:None});edges.sort_by_key(|r|r.to);
        a2_model::state::tie(&self.players[from.index()].relations,to)
    }
    pub(crate) fn relation_effect_id(&mut self,from:PlayerId,to:PlayerId,rule_id:RelRuleId,event:EventId,commitment:Option<CommitmentId>) {
        if from==to {return;}
        let definition=&self.content.rel_rules[rule_id.index()];
        let domain=match definition.name.as_str() {"misinformed-me"=>Some(0),"made-my-limb"|"fair-trade"=>Some(1),"treated-me"|"saved"=>Some(2),"commitment-kept"|"commitment-broken"=>Some(3),_=>None};
        let kept=definition.name=="commitment-kept";let broken=definition.name=="commitment-broken";
        let (trust_delta,affinity_delta,respect_delta,familiarity_delta,retain_memory)=(definition.trust,definition.affinity,definition.respect,definition.familiarity,definition.memory);
        let loyalty=self.content.runtime.trait_kind(TraitName::Loyalty).map(|id|&self.content.traits[id.index()]).and_then(|t|self.players[from.index()].traits.get(&t.id)).copied().unwrap_or(Permille::ZERO);
        let mut trust=i32::from(trust_delta);
        if trust>0 {trust+=mul_div(i64::from(trust),i64::from(loyalty.get()),1000) as i32;}
        // Negative evidence retains its authored strength at every loyalty endpoint.
        if trust>0 {trust=i32::try_from(mul_div(i64::from(trust),self.rate(from,Stat::TrustGain),1000)).expect("trust change fits");}
        let memory_kind=self.content.runtime.rel_memory(rule_id);
        // How readily this person warms to anyone: it scales what they gain, never what they lose.
        let warmed=if affinity_delta>0 {i32::try_from(mul_div(i64::from(affinity_delta),self.rate(from,Stat::WarmthGain),1000)).expect("affinity change fits")}else{i32::from(affinity_delta)};
        let Some(at)=self.ensure_relationship(from,to) else {return;};
        let edge=&mut self.players[from.index()].relations[at];
        if let Some(domain)=domain {edge.reliability[domain]=Signed::new(i32::from(edge.reliability[domain])+i32::from(trust_delta)).get();}
        if kept {edge.routine_kept=edge.routine_kept.saturating_add(1);}
        if broken {edge.routine_broken=edge.routine_broken.saturating_add(1);}
        edge.familiarity=Permille::new(i32::from(edge.familiarity.get())+i32::from(familiarity_delta));
        edge.trust=Signed::new(i32::from(edge.trust.get())+trust);edge.affinity=Signed::new(i32::from(edge.affinity.get())+warmed);
        edge.respect=Permille::new(i32::from(edge.respect.get())+i32::from(respect_delta));edge.last_contact=self.time.day();
        if retain_memory {
            let kind=memory_kind.unwrap_or_else(||panic!("missing memory kind for relationship rule {}",rule_id.0));
            let magnitude=[trust_delta,affinity_delta,respect_delta].into_iter().reduce(|strongest,delta|if delta.unsigned_abs()>strongest.unsigned_abs() {delta}else{strongest}).expect("three deltas");
            if edge.memories.len()==4 {let weakest=edge.memories.iter().enumerate().filter(|(_,memory)|memory.commitment.is_none_or(|id|!self.standing.commitments.is_open(id.index()).expect("commitment ID is valid"))).min_by_key(|(_,m)|(m.magnitude.unsigned_abs(),m.day,m.event)).map(|(i,_)|i);let Some(weakest)=weakest else {return;};if edge.memories[weakest].magnitude.unsigned_abs()>magnitude.unsigned_abs(){return;}edge.memories.remove(weakest);}
            edge.memories.push(Memory {kind,event,day:self.time.day(),magnitude,commitment});
            let reputation=edge.trust.get();
            if let Some(kind)=self.content.runtime.fact(FactName::Reputation) {
                self.learn(from,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:to.0,b:0},value:i32::from(reputation),confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
            }
        }
    }

    pub(crate) fn propose(&mut self,player:PlayerId,to:PlayerId,proposal:Proposal,via:Option<StoryletId>)->Result<(),Failure> {
        if !self.social_can_talk(player,to) {return Err(Failure::TargetUnavailable);}
        if self.players[to.index()].standing.inbox.len()>=32 {return Err(Failure::TargetUnavailable);}
        if let Proposal::RaidSignup {boss}=proposal {
            if self.nerve_level(player)>=4 {return Err(Failure::NotAllowedHere);}
            let id=self.standing.commitments.open().find(|c|c.created_by==to&&matches!(c.proposal,Proposal::RaidSignup {boss:b} if b==boss)&&self.time<c.window.start).map(|c|c.id).ok_or(Failure::TargetUnavailable)?;
            // A refusal resolves this applicant's request for this call. Resending it
            // would wake waiting companions again without advancing the meeting.
            if self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.iter().any(|o|o.who==player)||self.messages_since(self.standing.commitments.get(id.index()).expect("commitment ID is valid").created).any(|m|m.from==player&&m.to==to&&m.commitment==id) {return Err(Failure::InvalidParams);}
            self.send_proposal_message(player,to,id);
            return Ok(());
        }
        self.validate_commitment_capacity(player)?;self.validate_commitment_capacity(to)?;
        let (window,location,obligations)=match &proposal {
            Proposal::Duel {terms,public,at,window}=>return self.propose_duel(player,to,*terms,*public,*at,window,via),
            Proposal::Bribe {amount,purpose,at,window}=>{
                self.validate_bribe(player,to,*amount,purpose,*at,window)?;
                (window.clone(),Some(*at),vec![obligation(player,Duty::BePresent),obligation(to,Duty::BePresent),obligation(player,Duty::Pay(*amount))])
            },
            Proposal::Exchange {give,want,at,window}=> {
                // An order is an exchange agreed before the thing exists: a key the other
                // does not hold yet may be asked for by a day that has not come.
                let ordered=window.start>self.time&&self.is_order(to,want);
                self.validate_bundle(player,give)?;
                if !ordered {self.validate_bundle(to,want)?;}
                // A cooked serving is promised only across the table it is on.
                if self.bundle_known_harmful(player,give) {return Err(Failure::HarmfulFood);}
                if !self.cooked_hand_over_ok(player,to,give)||!self.cooked_hand_over_ok(to,player,want) {return Err(Failure::NotAllowedHere);}
                if !self.bundle_fits(to,give,if ordered {None} else {Some(want)})||!self.bundle_fits(player,want,Some(give)){return Err(Failure::InvalidParams);}
                (window.clone(),Some(*at),vec![obligation(player,Duty::BePresent),obligation(to,Duty::BePresent),obligation(player,Duty::Give(give.clone())),obligation(to,Duty::Give(want.clone()))])
            },
            Proposal::Commission {recipe,item,materials,payment,at,window}=> {
                let def=self.content.recipes.get(recipe.index()).ok_or(Failure::InvalidParams)?;
                let output=self.content.output(def).ok_or(Failure::InvalidParams)?;
                let mut collateral=materials.clone();collateral.goods.extend(payment.goods.clone());
                let mut handover=materials.clone();
                let delivery=match (output,item) {
                    // A piece of the customer's goes to be worked on and comes back.
                    (a2_content::making::Output::Tempering {plus},Some(item))=>{
                        let weapon=self.items.get(item.index()).ok_or(Failure::MissingItems)?;
                        if weapon.owner!=ItemOwner::Player(player)||u16::from(plus)>self.content.max_plus(weapon.kind,weapon.grade)||u16::from(plus)!=u16::from(weapon.plus)+1 {return Err(Failure::InvalidParams);}
                        if materials.goods.iter().chain(&payment.goods).any(|g|matches!(g,Good::Item {item:id} if id==item)) {return Err(Failure::InvalidParams);}
                        collateral.goods.push(Good::Item {item:*item});handover.goods.push(Good::Item {item:*item});
                        Duty::ReturnItem(*item)
                    }
                    // Anything else is made new and handed over. A limb is made for whoever is to wear it and what stands for days is its maker's, so neither is ordered.
                    (a2_content::making::Output::Tempering {..},None)|(_,Some(_))=>return Err(Failure::InvalidParams),
                    (a2_content::making::Output::Unique(kind),None) if self.content.items[kind.index()].kind==ItemKind::Prosthetic=>return Err(Failure::InvalidParams),
                    (_,None)=>{if def.batch_days>0 {return Err(Failure::InvalidParams);}Duty::Deliver}
                };
                self.validate_bundle(player,&collateral)?;
                if !self.bundle_fits(to,&handover,None){return Err(Failure::InvalidParams);}
                (window.clone(),Some(*at),vec![obligation(player,Duty::Give(handover)),obligation(to,Duty::Make {recipe:*recipe,item:*item}),obligation(to,delivery),obligation(player,Duty::Give(payment.clone()))])
            },
            Proposal::Pay {amount,at,window}=> {if *amount>i32::MAX as u32{return Err(Failure::InvalidParams);} (window.clone(),Some(*at),vec![obligation(player,Duty::Pay(*amount))])},
            Proposal::Meet {at,window}=> (window.clone(),Some(*at),vec![obligation(player,Duty::BePresent),obligation(to,Duty::BePresent)]),
            Proposal::Escort {to:destination,payment,window}=> {
                self.validate_bundle(player,payment)?;
                if destination.index()>=self.content.locations.len(){return Err(Failure::InvalidParams);}
                (window.clone(),Some(*destination),vec![obligation(player,Duty::BePresent),obligation(to,Duty::BePresent),obligation(player,Duty::Give(payment.clone()))])
            },
            Proposal::GuildAttackOrder {target}=>return self.propose_guild_attack_order(player,to,*target,via),
            Proposal::GuildBacking {challenger,bribe}=>return self.propose_guild_backing(player,to,*challenger,*bribe,via),
            Proposal::GuildPact {group,until}=>return self.propose_guild_pact(player,to,*group,*until,via),
            Proposal::GuildMerger {group}=>return self.propose_guild_merger(player,to,*group,via),
            Proposal::GuildOrder {at,window}=>return self.guild_order(player,to,*at,window.clone()),
            Proposal::Membership=>return self.propose_membership(player,to,via),
            Proposal::PartyInvite=> {
                self.validate_party_invitation(player,to)?;
                (Window {start:self.time,end:self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))},Some(self.players[player.index()].body.location),vec![obligation(player,Duty::BePresent),obligation(to,Duty::BePresent)])
            },
            Proposal::Friend=> {
                self.validate_friendship(player,to)?;
                (Window {start:self.time,end:self.time.plus_minutes(u32::from(self.content.tuning.max_episode_minutes))},None,vec![obligation(player,Duty::BePresent),obligation(to,Duty::BePresent)])
            },
            Proposal::RaidSignup {..}=>unreachable!(),
            Proposal::Lesson {recipe,fee,at,window}=>return self.propose_lesson(player,to,*recipe,*fee,*at,window),
            Proposal::Apprenticeship {skill,fee,days,at,window}=>return self.propose_apprenticeship(player,to,*skill,*fee,*days,*at,window),
            Proposal::Outing {pastime,at,window}=>return self.propose_outing(player,to,*pastime,*at,window),
            Proposal::Spar {at,window}=>return self.propose_spar(player,to,*at,window),
            Proposal::Tenancy {dwelling}=>return self.propose_tenancy(player,to,*dwelling),
            Proposal::Loan {item,at,window}=>return self.propose_loan(player,to,*item,*at,window),
            Proposal::Date {..}|Proposal::Marriage {..}|Proposal::Intimacy {..}|Proposal::Reconcile {..}=>return self.propose_romantic(player,to,proposal.clone(),via),
            Proposal::Meal {dish,at,window}=>return self.propose_meal(player,to,*dish,*at,window),
        };
        let bribe=if let Proposal::Bribe {amount,..}=&proposal {Some(*amount)} else {None};
        self.commit_proposal(player,to,proposal,(window,location,obligations),via)?;
        if let Some(amount)=bribe {self.note_crime_attempt(player);let promise=self.standing.commitments.last().expect("proposal exists").id;let Proposal::Bribe {purpose,..}=&self.standing.commitments.get(promise.index()).expect("commitment ID is valid").proposal else {unreachable!("a bribe was just proposed")};let evidence=self.bribe_offer_evidence(player,purpose);let event=self.record_with_evidence(Receipt::BribeOffered {briber:player,witness:to,promise,amount:i32::try_from(amount).expect("validated bribe fits")},self.players[player.index()].body.location,evidence,None);self.harm_strain(player,self.content.crime.bribe_strain,event);}
        Ok(())
    }

    /// Puts a proposal whose terms have been checked before the one it is made to, as a
    /// commitment neither has yet agreed to. Its terms are when it runs, where it is
    /// kept if it is kept somewhere, and what each owes.
    pub(crate) fn commit_proposal(&mut self,player:PlayerId,to:PlayerId,proposal:Proposal,terms:(Window,Option<LocationId>,Vec<Obligation>),via:Option<StoryletId>)->Result<(),Failure> {
        let (window,location,obligations)=terms;
        if window.start>window.end||window.end<=self.time||location.is_some_and(|l|l.index()>=self.content.locations.len()) {return Err(Failure::InvalidParams);}
        self.validate_commitment_capacity(player)?;self.validate_commitment_capacity(to)?;
        let id=CommitmentId(u32::try_from(self.standing.commitments.len()).expect("commitments fit"));
        
        self.standing.commitments.push(Commitment {receipt:None,id,created:self.time,created_by:player,recipient:to,proposal,window:window.clone(),location,obligations,phase:CPhase::Proposed,via});
        self.compact_commitment_refs(player);self.compact_commitment_refs(to);
        self.players[player.index()].standing.commitments.push(id);self.players[to.index()].standing.commitments.push(id);
        self.send_proposal_message(player,to,id);
        self.schedule(window.end,EventKind::CommitmentDeadline {id});
        let (expected,class)=(self.expected_answer(player,to,&self.standing.commitments.get(id.index()).expect("commitment ID is valid").proposal),self.standing.commitments.get(id.index()).expect("commitment ID is valid").proposal.class());
        let receipt=Receipt::CommitmentProposed {proposer:player,recipient:to,promise:id,expected_answer:expected};
        let location=self.players[player.index()].body.location;
        // A challenge is not a scored choice, so the plan the challenger holds says nothing of it.
        if matches!(self.standing.commitments.get(id.index()).expect("commitment ID is valid").proposal,Proposal::Duel {..}) {let evidence=self.challenge_evidence(player,to);self.record_weighed(receipt,location,player,evidence,Vec::new());}
        else {
            // Whom to depend on was weighed with what the proposer holds them to be: where an impression of
            // the other weighs on that, the proposal names it beside the plan it came from.
            let mut held=self.impression_terms(player,to,a2_content::ImpressionHook::Approach);
            // So was what they expected the other to answer, where they had an expectation and it is on.
            let tuning=&self.content.tuning;
            if let Some(expected)=expected.filter(|_|tuning.expect_weight!=0||tuning.approach_floor!=0) {
                held.push(Reason {reference:a2_protocol::ReasonRef::ExpectedAnswer {of:to,class},weight:a2_protocol::expected_answer_weight(expected,tuning.expect_weight)});
            }
            if held.is_empty() {self.record(receipt,location);} else {self.record_holding(receipt,location,player,held);}
        }
        Ok(())
    }

    /// The messages sent at or after `from`, in the order they were sent: none about a commitment precedes it.
    pub(crate) fn messages_since(&self,from:a2_base::SimTime)->impl Iterator<Item=&Message> {
        self.standing.messages.since(move |message|message.created<from)
    }
    pub(crate) fn send_proposal_message(&mut self,from:PlayerId,to:PlayerId,commitment:CommitmentId) {
        let id=MessageId(u32::try_from(self.standing.messages.len()).expect("messages fit"));
        let appeal=i8::try_from(self.stat(from,Stat::Persuasion,0).clamp(i32::from(i8::MIN),i32::from(i8::MAX))).expect("clamped to fit");
        self.standing.messages.push(Message {id,from,to,created:self.time,commitment,read:false,appeal});self.players[to.index()].standing.inbox.push(id);
        if let Some(episode)=self.players[to.index()].activity.as_ref().filter(|activity|matches!(activity.action,Action::Wait {..})&&!self.waiting_to_join(to)).map(|activity|activity.id) {
            let mut waiting:Vec<_>=self.group_members(to).into_iter().filter(|member|self.players[member.index()].activity.as_ref().is_some_and(|activity|activity.id==episode&&matches!(activity.action,Action::Wait {..}))).collect();
            let leader=self.group_leader(to).unwrap_or(to);waiting.sort_by_key(|&member|(member!=leader,member));
            for &member in &waiting {
                self.finish_wait(member);self.players[member.index()].wake_gen=self.players[member.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
            }
            if waiting.len()>1 {
                // A shared wait has one completion wake. Interrupt everyone together;
                // direct decisions survive the leader starting the next shared episode.
                self.decision_queue.retain(|player|!waiting.contains(player));self.decision_queue.splice(0..0,waiting);
            } else {
                let generation=self.players[to.index()].wake_gen;self.schedule(self.time,EventKind::Wake {player:to,generation});
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn reply(&mut self,player:PlayerId,message:MessageId,accept:bool)->Result<(),Failure> {
        self.reply_with_projection(player,message,accept,None)
    }

    pub(crate) fn reply_with_projection(&mut self,player:PlayerId,message:MessageId,accept:bool,cached_projection:Option<&a2_protocol::Observation>)->Result<(),Failure> {
        let msg=self.standing.messages.get(message.index()).ok_or(Failure::TargetUnavailable)?.clone();
        if msg.to!=player||msg.read||accept&&!self.players[msg.from.index()].is_alive() {return Err(Failure::TargetUnavailable);}
        let c=self.standing.commitments.get(msg.commitment.index()).expect("commitment ID is valid").clone();
        // What weighed against the proposal is recorded with a refusal and nowhere else. It is
        // read from the world as it stands before the answer changes anything; the offers the
        // person could make bear on no reply, so they are not worked out for it.
        let refusal_evidence=(!accept).then(||{
            let mind=self.players[player.index()].mind.status();
            let view=match cached_projection {
                Some(projection)=>self.borrow_frozen_projection(player,projection,mind),
                None=>self.observe_view_minding(player,mind),
            };
            crate::agent::reply_evidence_view(&view,&self.content,message)
        });
        if matches!(c.proposal,Proposal::RaidSignup {..})&&c.phase==CPhase::Open {
            if self.time>=c.window.start {return Err(Failure::TargetUnavailable);}
            if !accept {let Proposal::RaidSignup {boss}=c.proposal else {unreachable!()};self.tallies.note(crate::instrumentation::Stage::CommitmentAccepted,Some(boss),Err(crate::instrumentation::Reason::Refused));}
            if accept {
                if self.players[msg.from.index()].raid.is_some()||!self.players[msg.from.index()].is_alive(){return Err(Failure::TargetUnavailable);}
                if c.obligations.iter().filter(|o|o.status==OStatus::Pending).count()>=48{return Err(Failure::PartyFull);}
                self.validate_commitment_capacity(msg.from)?;self.compact_commitment_refs(msg.from);
                let Proposal::RaidSignup {boss}=c.proposal else {unreachable!()};self.tallies.note(crate::instrumentation::Stage::CommitmentAccepted,Some(boss),Ok(()));
                self.standing.commitments.get_mut(c.id.index()).expect("accepted commitment remains mutable").obligations.push(obligation(msg.from,Duty::BePresent));self.players[msg.from.index()].standing.commitments.push(c.id);
            }
        } else {
            if c.phase!=CPhase::Proposed||self.time>=c.window.end {return Err(Failure::TargetUnavailable);}
            if accept {
                if crate::relationships::romantic(&c.proposal) {self.accept_romantic(c.id)?;}
                match c.proposal {Proposal::Bribe {..}=>self.validate_bribe_acceptance(c.id)?,Proposal::GuildAttackOrder {target}=>self.validate_guild_attack_order(c.created_by,c.recipient,target)?,Proposal::GuildBacking {challenger,bribe}=>self.validate_guild_backing(c.created_by,c.recipient,challenger,bribe)?,Proposal::GuildPact {group,until}=>self.validate_guild_pact(c.created_by,c.recipient,group,until)?,Proposal::GuildMerger {group}=>self.validate_guild_merger(c.created_by,c.recipient,group)?,Proposal::Membership=>self.validate_membership(c.created_by,c.recipient)?,Proposal::Friend=>self.validate_friendship(c.created_by,c.recipient)?,Proposal::PartyInvite=>self.validate_party_join(c.created_by,c.recipient)?,Proposal::Meal {dish,at,..}=>self.meal_can_be_served(c.created_by,c.recipient,dish,at).map_err(|_|Failure::TargetUnavailable)?,_=>{}}
                self.tallies.note(crate::instrumentation::Stage::CommitmentAccepted,None,Ok(()));
                self.standing.commitments.get_mut(c.id.index()).expect("accepted commitment remains mutable").phase=CPhase::Open;
                if c.window.start>self.time {self.schedule(c.window.start,EventKind::CommitmentWindowOpen {id:c.id});}
                else {self.open_commitment(c.id);}
            } else {
                self.tallies.note(crate::instrumentation::Stage::CommitmentAccepted,None,Err(crate::instrumentation::Reason::Refused));
                let commitment=self.standing.commitments.get_mut(c.id.index()).expect("answered commitment remains mutable");commitment.phase=CPhase::Refused;for o in &mut commitment.obligations {o.status=OStatus::Void;}
            }
        }
        if !accept {
            if matches!(c.proposal,Proposal::Duel {..}) {self.refused_duel(c.id);}
            if matches!(c.proposal,Proposal::Bribe {..}) {self.bribe_refused(c.id);}
            // A raid applicant owns the request even though the shared call belongs
            // to its organizer. Refusing that request leaves the call open.
            let (mut reasons,refusal_causes)=refusal_evidence.expect("a refusal reads its evidence");
            // An answer names where it learned what it weighed of whoever asked: of the beliefs about them among its
            // terms, the three that weighed most, ties to the lower fact. Three, because four memories of them and
            // the answerer's own plan can stand beside them and a record keeps eight causes.
            // The incidents behind an impression of them that weighed stand in the same reckoning, each at its
            // impression's weight: a belief before an incident of equal weight, then the lower impression and its
            // newer incident. The three are shared, so the record's causes stay within their bound.
            let refuser=&self.players[player.index()];
            let mut weighed:Vec<(std::cmp::Reverse<u32>,Weighed,Option<EventId>)>=reasons.iter().filter_map(|reason|match &reason.reference {
                a2_protocol::ReasonRef::Belief(fact) if fact.a==msg.from.0&&self.content.facts[fact.kind.index()].args.first()==Some(&FactType::Player)=>{
                    let key=FactKey::from(fact);
                    Some((std::cmp::Reverse(reason.weight.unsigned_abs()),Weighed::Belief(key),refuser.beliefs.binary_search_by_key(&key,|belief|belief.key).ok().and_then(|at|refuser.beliefs[at].learned_event)))
                },
                _=>None,
            }).collect();
            weighed.extend(self.weighed_incidents(player,&reasons).into_iter().map(|(weight,impression,slot,event)|(std::cmp::Reverse(weight),Weighed::Incident(impression,slot),event)));
            weighed.sort();
            let learned:Vec<Reason>=weighed.iter().take(REPLY_BELIEF_CAUSES).filter_map(|(_,_,event)|*event).map(crate::receipt::event_reason).collect();
            reasons.extend(refusal_causes);
            let ground=match c.proposal {Proposal::RaidSignup {boss}=>Some(self.content.bosses[boss.index()].location),Proposal::Escort {to,..}=>Some(to),Proposal::Meet {at,..}=>Some(at),_=>None};
            let event=self.record_weighed(Receipt::CommitmentRefused {refuser:player,proposer:msg.from,promise:c.id,ground},self.players[player.index()].body.location,player,reasons,learned);
            self.relation_effect(msg.from,player,RelRuleName::RefusedMyProposal,event,Some(c.id));
            // Only these proposals ask the recipient to provide assistance.
            // Declining an invitation or negotiation breaks no accepted word.
            if matches!(c.proposal,Proposal::Commission {..}|Proposal::Escort {..}) {self.witness_incidents(event,&[msg.from]);self.witness_refusal(event,player);}
        }
        // The proposer is told the answer as it is given, and it is theirs to count if they are there to hear it.
        self.note_answer(msg.from,player,&c.proposal,if accept {Answer::Accepted} else {Answer::Refused});
        self.standing.messages[message.index()].read=true;self.players[player.index()].standing.inbox.retain(|id|*id!=message);
        Ok(())
    }

    pub(crate) fn announce_raid(&mut self,player:PlayerId,boss:BossId,at:LocationId,window:Window)->Result<(),Failure> {
        let result=if self.nerve_level(player)>=4 {Err(Failure::NotAllowedHere)} else {self.call_raid(player,boss,at,window)};
        self.tallies.note(crate::instrumentation::Stage::BossCalled,(boss.index()<self.bosses.len()).then_some(boss),result.as_ref().map(|_|()).map_err(crate::instrumentation::Reason::from));result
    }
    fn call_raid(&mut self,player:PlayerId,boss:BossId,at:LocationId,window:Window)->Result<(),Failure> {
        if boss.index()>=self.content.bosses.len()||at.index()>=self.content.locations.len()||window.start<=self.time||window.end<window.start||self.standing.commitments.open().any(|c|c.created_by==player&&matches!(c.proposal,Proposal::RaidSignup {..})) {return Err(Failure::InvalidParams);}
        // No raid is called against what has fallen, and whoever tries is told so.
        if self.bosses[boss.index()].fallen.is_some() {self.learn_fallen(player,boss);return Err(Failure::BossFallen);}
        // A raid musters in a safe place on its boss's floor, and that floor has to be open.
        let floor=self.content.runtime.floor_of(self.content.bosses[boss.index()].location);
        if self.content.floors.iter().position(|built|built.number==floor).is_some_and(|index|self.floors[index].opened.is_none()) {return Err(Failure::RouteBarred);}
        if !self.content.locations[at.index()].safe||self.content.runtime.floor_of(at)!=floor||self.players[player.index()].body.location!=at {return Err(Failure::NotAllowedHere);}
        self.validate_commitment_capacity(player)?;
        let meeting_time=i32::try_from(window.start.0).map_err(|_|Failure::InvalidParams)?;
        let id=CommitmentId(u32::try_from(self.standing.commitments.len()).expect("commitments fit"));
        
        self.standing.commitments.push(Commitment {receipt:None,id,created:self.time,created_by:player,recipient:player,proposal:Proposal::RaidSignup {boss},window:window.clone(),location:Some(at),obligations:vec![obligation(player,Duty::BePresent)],phase:CPhase::Open,via:None});
        self.compact_commitment_refs(player);self.players[player.index()].standing.commitments.push(id);
        self.schedule(window.start,EventKind::CommitmentWindowOpen {id});self.schedule(window.end,EventKind::CommitmentDeadline {id});
        for (name,value) in [(FactName::RaidMeeting,meeting_time),(FactName::RaidMeetingLocation,i32::from(at.0))] {
            let kind=self.content.runtime.fact(name).expect("raid fact kind exists");
            self.learn(player,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(boss.0),b:player.0},value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
        }
        self.record(Receipt::RaidAnnounced {organizer:player,promise:id},at);Ok(())
    }

    pub(crate) fn withdraw(&mut self,player:PlayerId,id:CommitmentId)->Result<(),Failure> {
        let c=self.standing.commitments.get(id.index()).ok_or(Failure::TargetUnavailable)?;
        if crate::relationships::romantic(&c.proposal)&&matches!(c.phase,CPhase::Open|CPhase::Proposed)&&[c.created_by,c.recipient].contains(&player) {self.interrupt_romantic(player,id);return Ok(());}
        if c.phase!=CPhase::Open||self.time>=c.window.start||!c.obligations.iter().any(|o|o.who==player&&o.status==OStatus::Pending) {return Err(Failure::InvalidParams);}
        let indices:Vec<usize>=c.obligations.iter().enumerate().filter(|(_,o)|o.who==player&&o.status==OStatus::Pending).map(|(i,_)|i).collect();
        for index in indices {self.terminal_obligation(id,index,OStatus::Withdrawn);}
        if !matches!(self.standing.commitments.get(id.index()).expect("commitment ID is valid").proposal,Proposal::RaidSignup {..}) {for index in 0..self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations.len() {self.terminal_obligation(id,index,OStatus::Void);}}Ok(())
    }

    /// What kept a person from a duty, read from truth the minute it was written off: in nerve
    /// withdrawal, or hurt or spent past the thresholds at which the native agent puts rest before
    /// any appointment. `Ok` is an absence with neither.
    fn absence_state(&self,who:PlayerId)->Result<(),crate::instrumentation::Reason> {
        let person=&self.players[who.index()];let day=self.time.day();
        if person.nerve.course.collapse_until>day||person.nerve.course.wandering_until>day||self.withdrawn(person) {return Err(crate::instrumentation::Reason::NerveWithdrawn);}
        let tuning=&self.content.tuning;
        if mul_div(i64::from(person.body.hp),1000,i64::from(person.body.hp_max.max(1)))<=i64::from(tuning.emergency_hp)||person.body.fatigue>=tuning.emergency_fatigue {return Err(crate::instrumentation::Reason::Hurt);}
        Ok(())
    }

    /// For a muster that failed for want of signatures, read from truth who else met the boss's level ask:
    /// living, not signed to this call and in no raid. `roster-unsigned` sums them, `roster-unsigned-present`
    /// those standing where the caller stands, and `roster-could-form` passes when the unsigned alone would
    /// have filled the missing places. Nothing reads these counts back.
    fn note_roster(&mut self,call:&Commitment,boss:BossId) {
        use crate::instrumentation::{Stage,Reason as Diagnostic};
        let def=&self.content.bosses[boss.index()];let (ask,size)=(def.raid_min_level,usize::from(def.raid_min_size));
        let signed=|who:PlayerId|who==call.created_by||call.obligations.iter().any(|o|o.who==who);
        let meets=|p:&Player|p.is_alive()&&u16::from(p.body.level)>=ask;
        let signed_eligible=self.players.iter().filter(|p|signed(p.id)&&meets(p)).count();
        let caller_at=self.players[call.created_by.index()].body.location;
        let open:Vec<&Player>=self.players.iter().filter(|p|meets(p)&&!signed(p.id)&&p.raid.is_none()).collect();
        self.tallies.note_amount(Stage::RosterUnsigned,Some(boss),Ok(()),open.len() as u64);
        self.tallies.note_amount(Stage::RosterUnsignedPresent,Some(boss),Ok(()),open.iter().filter(|p|p.body.location==caller_at).count() as u64);
        self.tallies.note(Stage::RosterCouldForm,Some(boss),if signed_eligible+open.len()>=size {Ok(())}else{Err(Diagnostic::TooFewSigned)});
    }

    pub(crate) fn terminal_obligation(&mut self,id:CommitmentId,index:usize,status:OStatus) {
        let (who,boss,others,return_item)={
            let mut reader=self.standing.commitments.reader();
            let c=reader.get(id.index()).expect("commitment ID is valid");
            if c.obligations[index].status!=OStatus::Pending {return;}
            assert!(status!=OStatus::Pending);
            let who=c.obligations[index].who;
            let boss=match c.proposal {Proposal::RaidSignup {boss}=>Some(boss),_=>None};
            let mut others:Vec<PlayerId>=c.obligations.iter().map(|o|o.who).chain([c.created_by,c.recipient]).filter(|p|*p!=who).collect();
            others.sort_unstable();others.dedup();
            let return_item=if matches!(status,OStatus::Broken(_)) {
                match c.obligations[index].duty {
                    Duty::ReturnItem(item)=>Some((item,if who==c.created_by {c.recipient}else{c.created_by})),
                    _=>None,
                }
            } else {None};
            (who,boss,others,return_item)
        };
        self.standing.commitments.get_mut(id.index()).expect("open commitment remains mutable").obligations[index].status=status.clone();
        use crate::instrumentation::{Stage,Reason as Diagnostic};
        let outcome=match &status {OStatus::Met=>Ok(()),OStatus::Withdrawn=>Err(Diagnostic::Withdrawn),OStatus::Void=>Err(Diagnostic::Void),OStatus::Broken(BreakReason::InsufficientCol)=>Err(Diagnostic::InsufficientCol),OStatus::Broken(BreakReason::GoodsUnavailable)=>Err(Diagnostic::MissingItems),OStatus::Broken(_)=>Err(Diagnostic::Late),OStatus::Pending=>unreachable!()};
        self.tallies.note(Stage::CommitmentOutcome,boss,outcome);
        // A broken duty is counted under its own reason, and an absence under the state its keeper was in.
        if let OStatus::Broken(reason)=&status {
            self.tallies.note(Stage::PromiseBroken,boss,Err(match reason {BreakReason::NoShow=>Diagnostic::NoShow,BreakReason::GoodsUnavailable=>Diagnostic::MissingItems,BreakReason::InsufficientCol=>Diagnostic::InsufficientCol,BreakReason::LeftEarly=>Diagnostic::LeftEarly}));
            if *reason==BreakReason::NoShow {self.tallies.note(Stage::NoShowFitness,boss,self.absence_state(who));}
        }
        let (name,rule)=match status {OStatus::Met=>(ChronicleName::CommitmentKept,Some(RelRuleName::CommitmentKept)),OStatus::Broken(BreakReason::InsufficientCol|BreakReason::GoodsUnavailable)=>(ChronicleName::CommitmentBroken,None),OStatus::Broken(_)=>(ChronicleName::CommitmentBroken,Some(RelRuleName::CommitmentBroken)),OStatus::Withdrawn=>(ChronicleName::CommitmentWithdrawn,Some(RelRuleName::WithdrewInAdvance)),OStatus::Void=>(ChronicleName::CommitmentVoid,None),OStatus::Pending=>unreachable!()};
        let participants=others.iter().copied().collect();
        let receipt=match name {
            ChronicleName::CommitmentKept=>Receipt::CommitmentKept {keeper:who,beneficiaries:participants,promise:id},
            ChronicleName::CommitmentBroken=>Receipt::CommitmentBroken {breaker:who,wronged:participants,promise:id},
            ChronicleName::CommitmentWithdrawn=>Receipt::CommitmentWithdrawn {withdrawer:who,participants,promise:id},
            ChronicleName::CommitmentVoid=>Receipt::CommitmentVoid {promiser:who,participants,promise:id},
            _=>unreachable!("terminal obligation statuses have a lifecycle receipt"),
        };
        let event=self.record_obligation(receipt,self.players[who.index()].body.location,&status);
        if let OStatus::Broken(reason)=&status {
            self.word_broken(id,who,&others,reason);
            if let Some((item,lender))=return_item {
                self.kept_entrusted_item(who,lender,item,event);
            }
        }
        if rule.is_none()&&matches!(status,OStatus::Broken(_)) {let delta=self.content.runtime.rel_rule(RelRuleName::CommitmentBroken).map_or(0,|id|self.content.rel_rules[id.index()].trust);for &other in &others {if let Some(at)=self.ensure_relationship(other,who) {let tie=&mut self.players[other.index()].relations[at];tie.routine_broken=tie.routine_broken.saturating_add(1);tie.reliability[3]=Signed::new(i32::from(tie.reliability[3])+i32::from(delta)).get();}}}
        if let Some(rule)=rule {for other in others {self.relation_effect(other,who,rule,event,Some(id));self.witness_incidents(event,&[other]);if matches!(status,OStatus::Broken(_)){self.apply_drift(other,DriftName::Betrayed);}}}
        let all_done=self.standing.commitments.reader().get(id.index()).expect("commitment ID is valid").obligations.iter().all(|o|o.status!=OStatus::Pending);
        if all_done {self.standing.commitments.get_mut(id.index()).expect("terminal commitment remains mutable").phase=CPhase::Closed;}
    }

    pub(crate) fn open_commitment(&mut self,id:CommitmentId) {
        if !self.standing.commitments.is_open(id.index()).expect("commitment ID is valid") {return;}
        let action={
            let mut reader=self.standing.commitments.reader();
            let c=reader.get(id.index()).expect("commitment ID is valid");
            match c.proposal {
                Proposal::RaidSignup {..}=>0u8,
                Proposal::GuildAttackOrder {..}=>1,
                Proposal::GuildBacking {..}=>2,
                Proposal::GuildPact {..}=>3,
                Proposal::GuildMerger {..}=>4,
                Proposal::Membership=>5,
                Proposal::Friend=>6,
                _=>7,
            }
        };
        match action {
            0=>{
                let window=self.standing.commitments.reader().get(id.index()).expect("commitment ID is valid").window.clone();
                let grace=self.content.commitment_kinds[self.content.runtime.commitment(CommitmentName::RaidSignUp).expect("raid commitment kind exists")].grace_minutes;
                let formation=window.start.plus_minutes(u32::from(grace)).min(window.end);
                if self.time<formation {self.schedule(formation,EventKind::CommitmentWindowOpen {id});return;}
                self.form_raid(id);
            }
            1=>self.accept_guild_attack_order(id),
            2=>self.guild_accept_backing(id),
            3=>self.guild_accept_pact(id),
            4=>self.guild_accept_merger(id),
            5=>self.accept_membership(id),
            6=>{
                let (created_by,recipient,ob_len)={
                    let mut reader=self.standing.commitments.reader();
                    let c=reader.get(id.index()).expect("commitment ID is valid");
                    (c.created_by,c.recipient,c.obligations.len())
                };
                for (a,b) in [(created_by,recipient),(recipient,created_by)] {
                    let evidence=self.companionship_evidence(a,b);let event=self.record_weighed(Receipt::FriendAdded {befriender:a,friend:b,promise:id},self.players[a.index()].body.location,a,evidence,Vec::new());
                    self.relation_effect(a,b,RelRuleName::Conversation,event,Some(id));
                    self.players[a.index()].relations.iter_mut().find(|r|r.to==b).expect("friendship edge").friend=true;
                    // What was done to a friend counts toward some impressions, and this person is one now.
                    self.read_impressions(a);
                }
                self.exchange_news(created_by,recipient);
                for i in 0..ob_len {self.terminal_obligation(id,i,OStatus::Met);}
            }
            _=>self.settle_one(id),
        }
    }

    pub(crate) fn settle_commitments(&mut self,player:PlayerId) {
        if let Some(party)=self.players[player.index()].party {self.refresh_suspended_party(party);}
        let ids=self.players[player.index()].standing.commitments.clone();
        for id in ids {self.settle_one(id);}
    }

    fn settle_one(&mut self,id:CommitmentId) {
        if !self.standing.commitments.is_open(id.index()).expect("commitment ID is valid") {return;}
        let c=self.standing.commitments.get(id.index()).expect("commitment ID is valid");
        if c.phase!=CPhase::Open||self.time<c.window.start||self.time>c.window.end||matches!(c.proposal,Proposal::Membership|Proposal::RaidSignup {..}|Proposal::Friend) {return;}
        if !crate::relationships::romantic(&c.proposal)&&[c.created_by,c.recipient].into_iter().any(|player|self.players[player.index()].romance.episode.is_some()) {return;}
        if !self.players[c.created_by.index()].is_alive()||!self.players[c.recipient.index()].is_alive() {
            for (i,o) in c.obligations.iter().enumerate(){if o.status==OStatus::Pending {self.terminal_obligation(id,i,OStatus::Void);}}return;
        }
        let colocated=self.players[c.created_by.index()].body.location==self.players[c.recipient.index()].body.location;
        let at=c.location.is_none_or(|at|self.players[c.created_by.index()].body.location==at);
        if let Proposal::Escort {..}=c.proposal && colocated&&self.players[c.created_by.index()].party.is_none()&&self.join_party(c.recipient,c.created_by).is_err(){return;}
        if !colocated||!at {return;}
        match &c.proposal {
            Proposal::Exchange {give,want,..}=> {
                // An order of something gathered is met by as good as was asked, or better.
                let (give,want)=(&self.order_goods(&c,c.created_by,give),&self.order_goods(&c,c.recipient,want));
                if self.validate_bundle(c.created_by,give).is_err()||self.validate_bundle(c.recipient,want).is_err()||!self.bundle_fits(c.recipient,give,Some(want))||!self.bundle_fits(c.created_by,want,Some(give))||!self.cooked_hand_over_ok(c.created_by,c.recipient,give)||!self.cooked_hand_over_ok(c.recipient,c.created_by,want){return;}
                let offered=if give.goods.iter().any(|g|matches!(g,Good::Fact {..})) {self.players[c.created_by.index()].beliefs.to_vec()} else {Vec::new()};
                let requested=if want.goods.iter().any(|g|matches!(g,Good::Fact {..})) {self.players[c.recipient.index()].beliefs.to_vec()} else {Vec::new()};
                let (gave,wanted)=(self.debit_bundle(c.created_by,give),self.debit_bundle(c.recipient,want));
                self.credit_bundle(c.created_by,c.recipient,give,&offered,&gave,id);self.credit_bundle(c.recipient,c.created_by,want,&requested,&wanted,id);
                for i in 0..c.obligations.len(){self.terminal_obligation(id,i,OStatus::Met);}
                self.record_paid_knowledge_exchange(c.created_by,c.recipient,give,want,id);self.record_paid_knowledge_exchange(c.recipient,c.created_by,want,give,id);
                // A deal is told by the col that changed hands in it, whichever way it went.
                let col:u64=give.goods.iter().chain(&want.goods).filter_map(|good|if let Good::Col {amount}=good {Some(u64::from(*amount))}else{None}).sum();
                let event=self.record(Receipt::FairTrade {proposer:c.created_by,recipient:c.recipient,trade:id,payment:i32::try_from(col).unwrap_or(i32::MAX)},self.players[c.created_by.index()].body.location);
                self.relation_effect(c.created_by,c.recipient,RelRuleName::FairTrade,event,Some(id));self.relation_effect(c.recipient,c.created_by,RelRuleName::FairTrade,event,Some(id));
                self.record_ingredient_brought(&c,give,want);
            },
            Proposal::Commission {..}=> {
                if c.obligations[0].status==OStatus::Pending {
                    let Duty::Give(bundle)=&c.obligations[0].duty else {unreachable!()};
                    if self.can_hand_over(c.created_by,c.recipient,bundle,None){self.move_bundle(c.created_by,c.recipient,bundle,id);self.terminal_obligation(id,0,OStatus::Met);}
                }
                if self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations[1].status==OStatus::Met&&self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations[2].status==OStatus::Pending {
                    // The piece that was worked on goes back, or what was made to order is handed over.
                    match self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations[2].duty.clone() {
                        Duty::ReturnItem(item) if self.items[item.index()].owner==ItemOwner::Player(c.recipient)&&self.players[c.created_by.index()].unique_items.len()<16=>{self.transfer_item(item,ItemOwner::Player(c.created_by));self.terminal_obligation(id,2,OStatus::Met);}
                        Duty::Give(bundle) if self.can_hand_over(c.recipient,c.created_by,&bundle,None)=>{self.move_bundle(c.recipient,c.created_by,&bundle,id);self.terminal_obligation(id,2,OStatus::Met);}
                        _=>{}
                    }
                }
                if self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations[2].status==OStatus::Met&&self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations[3].status==OStatus::Pending {
                    let Duty::Give(bundle)=&c.obligations[3].duty else {unreachable!()};
                    if self.can_hand_over(c.created_by,c.recipient,bundle,None){self.move_bundle(c.created_by,c.recipient,bundle,id);self.terminal_obligation(id,3,OStatus::Met);}
                }
            },
            Proposal::Pay {amount,..}=>if self.players[c.created_by.index()].wallet>=*amount {self.players[c.created_by.index()].wallet-=*amount;self.players[c.recipient.index()].wallet=self.players[c.recipient.index()].wallet.checked_add(*amount).expect("wallet overflow");self.note_group_earnings(c.recipient,*amount);self.terminal_obligation(id,0,OStatus::Met);},
            Proposal::Meet {..}|Proposal::PartyInvite|Proposal::Escort {..}=> {
                if self.join_party(c.created_by,c.recipient).is_err(){return;}
                if self.players[c.created_by.index()].party.is_none()||self.players[c.created_by.index()].party!=self.players[c.recipient.index()].party{return;}
                for (i,o) in c.obligations.iter().enumerate(){if o.status!=OStatus::Pending{continue;}
        if let Duty::Give(bundle)=&o.duty {let other=if o.who==c.created_by {c.recipient}else{c.created_by};if !self.can_hand_over(o.who,other,bundle,None){return;}self.move_bundle(o.who,other,bundle,id);}self.terminal_obligation(id,i,OStatus::Met);}
            },
            Proposal::Friend|Proposal::RaidSignup {..}=>{},
            Proposal::Tenancy {dwelling}=>self.settle_tenancy(id,*dwelling),
            Proposal::Lesson {..}=>self.settle_lesson(id),
            Proposal::Apprenticeship {..}=>self.settle_apprenticeship(id),
            Proposal::GuildOrder {..}=>{for (index,obligation) in c.obligations.iter().enumerate(){if obligation.status==OStatus::Pending&&self.players[obligation.who.index()].body.location==c.location.expect("order location"){self.terminal_obligation(id,index,OStatus::Met);}}},
            Proposal::GuildAttackOrder {..}|Proposal::GuildBacking {..}|Proposal::GuildPact {..}|Proposal::GuildMerger {..}=>{},
            Proposal::Membership=>{},
            Proposal::Loan {..}=>self.settle_loan(id),
            Proposal::Outing {..}|Proposal::Spar {..}=>self.settle_leisure(id),
            Proposal::Date {..}|Proposal::Marriage {..}|Proposal::Intimacy {..}|Proposal::Reconcile {..}=>{},
            Proposal::Duel {..}=>self.settle_duel(id),
            Proposal::Bribe {..}=>self.settle_bribe(id),
            Proposal::Meal {..}=>self.settle_meal(id),
        }
    }

    pub(crate) fn deadline(&mut self,id:CommitmentId) {
        let due=self.standing.commitments.get(id.index()).expect("commitment ID is valid");
        if crate::relationships::romantic(&due.proposal) {let player=due.created_by;if self.players[player.index()].activity.as_ref().is_some_and(|activity|matches!(activity.action,Action::Relationship {commitment} if commitment==id)&&activity.ends<=self.time) {self.complete_romantic(id);}else {self.interrupt_romantic(player,id);}return;}
        if due.phase==CPhase::Open&&let Proposal::GuildPact {group,..}=due.proposal {self.guild_stance_review(group);return;}
        if due.phase==CPhase::Open&&matches!(due.proposal,Proposal::Membership|Proposal::GuildBacking {..}|Proposal::GuildPact {..}|Proposal::GuildMerger {..}) {return;}
        let pending:Vec<(MessageId,PlayerId)>=self.messages_since(due.created).filter(|m|m.commitment==id&&!m.read).map(|m|(m.id,m.to)).collect();
        for (message,to) in pending {self.standing.messages[message.index()].read=true;self.players[to.index()].standing.inbox.retain(|m|*m!=message);}
        if due.phase==CPhase::Proposed {
            // Nobody answered before the window closed. A reply is never due the one who proposed to themself.
            self.note_answer(due.created_by,due.recipient,&due.proposal,Answer::Unanswered);
            let commitment=self.standing.commitments.get_mut(id.index()).expect("expired commitment remains mutable");commitment.phase=CPhase::Expired;for o in &mut commitment.obligations {o.status=OStatus::Void;}return;
        }
        // Final-grace attendance precedes no-show penalties even when the
        // deadline event was queued before the formation event at this time.
        if matches!(due.proposal,Proposal::RaidSignup {..}) {self.open_commitment(id);}else{self.settle_one(id);}
        if matches!(due.proposal,Proposal::Commission {..}) {self.wind_up_commission(id);}
        let c=self.standing.commitments.get(id.index()).expect("commitment ID is valid");
        if c.phase!=CPhase::Open{return;}
        // An agreement to be somewhere together: whoever is there when its time runs out
        // came. Someone who came did not fail to show, whatever else failed: with the
        // other elsewhere they kept their word to be there, and nothing else they owed
        // there could be asked of them. An agreement nobody came to lapses, and nobody is
        // wronged by it; so does one both came to that still could not be done.
        let meeting=c.location.filter(|_|c.obligations.iter().any(|o|matches!(o.duty,Duty::BePresent))&&!matches!(c.proposal,Proposal::RaidSignup {..}));
        let came:Vec<bool>=c.obligations.iter().map(|o|meeting.is_some_and(|at|{let who=&self.players[o.who.index()];who.is_alive()&&who.body.location==at})).collect();
        let (anyone,everyone)=(came.contains(&true),!came.contains(&false));
        for (i,o) in c.obligations.iter().enumerate() {
            if o.status!=OStatus::Pending {continue;}
            let other=if o.who==c.created_by {c.recipient}else{c.created_by};
            let dependency_void=matches!(c.proposal,Proposal::Commission {..})&&((i==1||i==2)&&c.obligations[0].status!=OStatus::Met||i==3&&c.obligations[2].status!=OStatus::Met)
                // What was never lent is not owed back.
                ||matches!(c.proposal,Proposal::Loan {..})&&i==1&&c.obligations[0].status!=OStatus::Met;
            let status=if dependency_void||!self.players[o.who.index()].is_alive()||!self.players[other.index()].is_alive(){OStatus::Void}else{
                let met=|bundle:&Bundle|self.order_goods(&c,o.who,bundle);
                let reason=match &o.duty {Duty::Make {..}|Duty::Deliver=>BreakReason::GoodsUnavailable,Duty::Pay(n) if self.players[o.who.index()].wallet<*n=>BreakReason::InsufficientCol,Duty::Give(bundle) if {let bundle=&met(bundle);self.validate_bundle(o.who,bundle).is_err()||!self.cooked_hand_over_ok(o.who,other,bundle)||!self.bundle_fits(other,bundle,match &c.proposal {Proposal::Exchange {give,want,..}=>Some(if o.who==c.created_by{want}else{give}),_=>None})}=>BreakReason::GoodsUnavailable,_=>BreakReason::NoShow};
                if meeting.is_none()||reason!=BreakReason::NoShow {OStatus::Broken(reason)}
                else if !anyone {OStatus::Void}
                else if !came[i] {OStatus::Broken(reason)}
                else if matches!(o.duty,Duty::BePresent)&&!everyone {OStatus::Met} else {OStatus::Void}
            };
            self.terminal_obligation(id,i,status);
        }
    }

    /// An order runs out with the customer's things still at the maker's. Nothing of the
    /// customer's stays there: work that was done is left for them and paid for as it
    /// would have been had they come for it, and where the work was never done, the
    /// piece and whatever else was handed over and is still held go back to them. The
    /// two need not be standing together for this; the day agreed is the end of it.
    fn wind_up_commission(&mut self,id:CommitmentId) {
        let c=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();
        if c.phase!=CPhase::Open {return;}
        let (customer,maker)=(c.created_by,c.recipient);
        if !self.players[customer.index()].is_alive()||!self.players[maker.index()].is_alive() {return;}
        if c.obligations[0].status!=OStatus::Met {
            let Duty::Give(handed)=&c.obligations[0].duty else {unreachable!("an order begins with a handing over")};
            if c.obligations[0].status==OStatus::Pending&&c.location==Some(self.players[customer.index()].body.location)&&c.location.is_some_and(|at|self.players[maker.index()].body.location!=at)&&self.validate_bundle(customer,handed).is_ok() {
                // A ready giver cannot hand things to an absent receiver. Close
                // unreachable duties before the failed work can trigger a break.
                for index in [0,2,3] {self.terminal_obligation(id,index,OStatus::Void);}
                self.terminal_obligation(id,1,OStatus::Broken(BreakReason::NoShow));
            }
            return;
        }
        if c.obligations[1].status==OStatus::Met {
            if c.obligations[2].status==OStatus::Pending {
                match c.obligations[2].duty.clone() {
                    Duty::ReturnItem(item) if self.items[item.index()].owner==ItemOwner::Player(maker)&&self.players[customer.index()].unique_items.len()<16=>{self.transfer_item(item,ItemOwner::Player(customer));self.terminal_obligation(id,2,OStatus::Met);}
                    Duty::Give(bundle) if self.can_hand_over(maker,customer,&bundle,None)=>{self.move_bundle(maker,customer,&bundle,id);self.terminal_obligation(id,2,OStatus::Met);}
                    _=>{}
                }
            }
            if self.standing.commitments.get(id.index()).expect("commitment ID is valid").obligations[2].status==OStatus::Met&&c.obligations[3].status==OStatus::Pending {
                let Duty::Give(payment)=&c.obligations[3].duty else {unreachable!("an order is paid for in goods")};
                if self.can_hand_over(customer,maker,payment,None) {self.move_bundle(customer,maker,payment,id);self.terminal_obligation(id,3,OStatus::Met);}
            }
            return;
        }
        let Duty::Give(handed)=&c.obligations[0].duty else {unreachable!("an order begins with a handing over")};
        for good in &handed.goods {
            let back=Bundle {goods:vec![good.clone()]};
            if self.can_hand_over(maker,customer,&back,None) {self.move_bundle(maker,customer,&back,id);}
        }
        // There is nothing worked to hand back and nothing to pay for; the work not done is the maker's word broken.
        self.terminal_obligation(id,2,OStatus::Void);self.terminal_obligation(id,3,OStatus::Void);
    }

    // Attendance results remain evidence for every later step of the current
    // intention, including after its attendance step has completed.
    // A person's own refused proposal holds its place until its window closes: it is
    // all that tells them the same offer was just turned down. Were it compacted away,
    // the offer would go out again at once and wake the one who refused it, who could
    // answer and offer back in the same minute for as long as both kept refusing.
    fn required_commitment_refs(&self,player:PlayerId)->BTreeSet<CommitmentId> {
        let p=&self.players[player.index()];
        let mut reader=self.standing.commitments.reader();
        p.standing.commitments.iter().copied().filter(|id|{
            self.standing.commitments.is_pending(id.index()).expect("commitment ID is valid")
                ||p.mind.intention.as_ref().is_some_and(|intention|intention.steps.iter().any(|step|matches!(step,a2_protocol::BoundStep::Attend {commitment} if commitment==id)))
                ||reader.get(id.index()).is_some_and(|commitment|commitment.phase==CPhase::Refused&&commitment.created_by==player&&self.time<commitment.window.end)
        }).collect()
    }

    pub(crate) fn validate_commitment_capacity(&self,player:PlayerId)->Result<(),Failure> {
        if self.required_commitment_refs(player).len()>=8 {return Err(Failure::InvalidParams);}Ok(())
    }

    // Unreferenced terminal agreements stay in global history while active work
    // and the current intention's attendance evidence share the bounded local list.
    pub(crate) fn compact_commitment_refs(&mut self,player:PlayerId) {
        if self.players[player.index()].standing.commitments.len()>=8 {let required=self.required_commitment_refs(player);self.players[player.index()].standing.commitments.retain(|id|required.contains(id));}
    }

    pub(crate) fn validate_bundle(&self,player:PlayerId,bundle:&Bundle)->Result<(),Failure> {
        let p=&self.players[player.index()];
        let mut col=0u64;let mut stacks=BTreeMap::<ItemKindId,u32>::new();let mut items=BTreeSet::new();let mut facts=BTreeSet::new();
        let (mut stocks,mut parts,mut graded)=([0u32;5],[0u32;5],BTreeMap::<(ItemKindId,u8),u32>::new());
        for good in &bundle.goods {match good {
            Good::Col {amount}=>{if *amount>i32::MAX as u32{return Err(Failure::InvalidParams);}col=col.checked_add(u64::from(*amount)).ok_or(Failure::InvalidParams)?;},
            // Bulk is never a thing to hand over: it changes hands as so much of its stock.
            Good::Items {kind,qty}=> {if *qty==0||kind.index()>=self.content.items.len()||self.content.material(*kind).is_some(){return Err(Failure::InvalidParams);}*stacks.entry(*kind).or_default()+=u32::from(*qty);},
            Good::Item {item}=>if !items.insert(*item)||self.items.get(item.index()).is_none_or(|i|i.owner!=ItemOwner::Player(player)){return Err(Failure::MissingItems);},
            Good::Fact {fact}=> {let key=FactKey::from(fact);if !facts.insert(key)||!self.valid_world_fact(fact)||self.knowledge_of(p.id,&key).is_none(){return Err(Failure::InvalidParams);}},
            Good::Stock {stock,amount}=>{if *amount==0{return Err(Failure::InvalidParams);}stocks[stock.index()]+=u32::from(*amount);},
            Good::Parts {part,qty}=>{if *qty==0{return Err(Failure::InvalidParams);}parts[part.index()]+=u32::from(*qty);},
            Good::Graded {kind,grade,qty}=>{if *qty==0||!(1..=5).contains(grade)||kind.index()>=self.content.items.len(){return Err(Failure::InvalidParams);}*graded.entry((*kind,*grade)).or_default()+=u32::from(*qty);},
        }}
        if a2_base::Stock::ALL.iter().any(|stock|stocks[stock.index()]>u32::from(p.making.stocks[stock.index()]))||a2_base::Part::ALL.iter().any(|part|parts[part.index()]>u32::from(p.making.parts[part.index()])) {return Err(Failure::MissingItems);}
        if graded.iter().any(|(&(kind,grade),&qty)|qty>p.larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|u32::from(held.qty))) {return Err(Failure::MissingItems);}
        if col>i32::MAX as u64{return Err(Failure::InvalidParams);}
        if col>u64::from(p.wallet){return Err(Failure::InsufficientCol);}
        for (kind,qty) in stacks {if qty>u32::from(p.inventory.get(&kind).copied().unwrap_or(0)){return Err(Failure::MissingItems);}}
        Ok(())
    }

    pub(crate) fn bundle_fits(&self,receiver:PlayerId,incoming:&Bundle,outgoing:Option<&Bundle>)->bool {
        let p=&self.players[receiver.index()];let mut wallet=i64::from(p.wallet);let mut stacks:BTreeMap<ItemKindId,i64>=p.inventory.iter().map(|(k,q)|(*k,i64::from(*q))).collect();let mut unique=p.unique_items.len() as i64;
        let (mut stocks,mut parts)=(p.making.stocks.map(i64::from),p.making.parts.map(i64::from));
        let mut pantry:BTreeMap<(ItemKindId,u8),i64>=p.larder.pantry.iter().map(|held|((held.kind,held.grade),i64::from(held.qty))).collect();
        for (bundle,sign) in [(outgoing,-1),(Some(incoming),1)] {if let Some(bundle)=bundle {for good in &bundle.goods {match good {Good::Col {amount}=>wallet+=sign*i64::from(*amount),Good::Items {kind,qty}=>*stacks.entry(*kind).or_default()+=sign*i64::from(*qty),Good::Item {..}=>unique+=sign,Good::Fact {..}=>{},
            Good::Stock {stock,amount}=>stocks[stock.index()]+=sign*i64::from(*amount),
            Good::Parts {part,qty}=>parts[part.index()]+=sign*i64::from(*qty),
            Good::Graded {kind,grade,qty}=>*pantry.entry((*kind,*grade)).or_default()+=sign*i64::from(*qty)}}}}
        // What comes in has to be carried away: with it, the pack holds no more than it has
        // places for, or no more than it held before.
        let places=&self.content.household.places;
        let count=|held:i64|u32::try_from(held.max(0)).expect("a holding fits");
        let carried=count(unique).saturating_sub(u32::try_from(p.unique_items.len()).expect("things fit")-crate::life::apothecary::things_used(&self.content,p))
            +stacks.iter().map(|(kind,held)|self.content.item_places(*kind,count(*held))).sum::<u32>()+pantry.iter().map(|((kind,_),held)|self.content.item_places(*kind,count(*held))).sum::<u32>()
            +stocks.iter().map(|held|places.bulk(u16::try_from(count(*held)).unwrap_or(u16::MAX))).sum::<u32>()+parts.iter().map(|held|places.made(u8::try_from(count(*held)).unwrap_or(u8::MAX))).sum::<u32>();
        if self.content.apothecary.pack_places>0&&carried>crate::life::apothecary::pack_places(&self.content,p).max(crate::life::apothecary::pack_used(&self.content,p)) {return false;}
        if stocks.iter().any(|held|!(0..=i64::from(u16::MAX)).contains(held))||parts.iter().any(|held|!(0..=i64::from(u8::MAX)).contains(held))||pantry.values().any(|held|!(0..=i64::from(u16::MAX)).contains(held))||pantry.values().filter(|held|**held>0).count()>crate::life::MAX_PANTRY {return false;}
        (0..=i64::from(u32::MAX)).contains(&wallet)&&stacks.values().all(|q|(0..=i64::from(u16::MAX)).contains(q))&&(0..=16).contains(&unique)&&i64::try_from(stacks.values().filter(|q|**q>0).count()).expect("stacks fit")<=MAX_STACK_KINDS
    }

    // Both sides are validated before either mutates, so duplicate goods cannot spend collateral twice.
    fn move_bundle(&mut self,from:PlayerId,to:PlayerId,bundle:&Bundle,under:CommitmentId) {
        let facts=self.players[from.index()].beliefs.clone();
        // What of it was grown is counted before it leaves the giver's pantry, and followed into the taker's.
        let grown:Vec<(ItemKindId,u16)>=bundle.goods.iter().filter_map(|good|match good {Good::Graded {kind,qty,..}=>Some((*kind,self.grown_cut(from,*kind,*qty))),_=>None}).filter(|(_,qty)|*qty>0).collect();
        // A bad serving handed over is as bad in the taker's hands, with the giver as its server.
        let bad:Vec<crate::life::bad_servings::BadServing>=bundle.goods.iter().filter_map(|good|match good {Good::Graded {kind,grade,qty}=>Some(self.bad_cut(from,*kind,*grade,*qty)),_=>None}).flatten().collect();
        let lots=self.debit_bundle(from,bundle);self.credit_bundle(from,to,bundle,&facts,&lots,under);
        self.pass_bad(from,to,&bad);
        for (kind,qty) in grown {self.grown_passed(from,to,kind,qty);}
    }

    /// Takes a bundle from whoever gives it, and says what of it was of lots they held.
    fn debit_bundle(&mut self,from:PlayerId,bundle:&Bundle)->Vec<crate::life::LotHeld> {
        self.tuning_bundle_debit(from,bundle);
        let mut lots=Vec::new();
        for good in &bundle.goods {match good {Good::Col {amount}=>self.players[from.index()].wallet-=amount,Good::Items {kind,qty}=>*self.players[from.index()].inventory.get_mut(kind).expect("validated stock")-=qty,Good::Item {..}|Good::Fact {..}=>{},
            Good::Stock {stock,amount}=>self.spend_stock(from,*stock,*amount, None).expect("validated stock"),
            Good::Parts {part,qty}=>self.take_parts(from,*part,*qty, None).expect("validated parts"),
            Good::Graded {kind,grade,qty}=>{lots.extend(self.lots_cut(from,*kind,*grade,*qty));self.take_graded(from,*kind,*grade,*qty, None).expect("validated pantry")}}}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.players[from.index()].inventory.retain(|_,qty|*qty>0);
        lots
    }

    /// Gives a bundle to whoever it is for. `lots` is what of it was of lots its giver
    /// held, which are the taker's now, and `under` the agreement it changed hands by.
    fn credit_bundle(&mut self,from:PlayerId,to:PlayerId,bundle:&Bundle,facts:&[Belief],lots:&[crate::life::LotHeld],under:CommitmentId) {
        for good in &bundle.goods {match good {
            Good::Col {amount}=>{self.players[to.index()].wallet=self.players[to.index()].wallet.checked_add(*amount).expect("wallet overflow");self.note_group_earnings(to,*amount);},
            Good::Items {kind,qty}=>{let stack=self.players[to.index()].inventory.entry(*kind).or_default();*stack=stack.checked_add(*qty).expect("inventory overflow");self.tuning_good_added(to,crate::tuning_trace::TraceGood::Items(*kind),*qty,None);},
            Good::Item {item}=>self.transfer_item(*item,ItemOwner::Player(to)),
            Good::Fact {fact}=>{let key=FactKey::from(fact);let belief=self.map_states(from,&key).or_else(||facts.iter().find(|b|b.key==key).cloned()).expect("validated belief");let value=belief.value;self.tell_fact(from,to,belief);self.presume_told_fact(from,to,key,value);},
            Good::Stock {stock,amount}=>self.add_stock(to,*stock,*amount, None).expect("the holding was checked to fit"),
            Good::Parts {part,qty}=>self.add_parts(to,*part,*qty, None).expect("the holding was checked to fit"),
            Good::Graded {kind,grade,qty}=>{self.add_graded(to,*kind,*grade,*qty, None).expect("the pantry was checked to fit");self.note_graded_given(from,to,*kind,*qty);},
        }}
        self.tuning_bundle_received(from,to,bundle,under);
        self.pass_lots(from,to,lots,Some(under));
        // A key that changed hands is a key gained, however it was come by.
        let keys:Vec<ItemKindId>=bundle.goods.iter().filter_map(|good|match good {Good::Items {kind,..} if self.content.key(*kind).is_some()=>Some(*kind),_=>None}).collect();
        for kind in keys {self.learn_key_source(to,kind,Source::Told(from),Permille::new(i32::from(self.content.tuning.confidence_tell)));}
    }

    /// Whether what is asked of `to` is an order: they hold everything asked of them but
    /// some key, or some gathered ingredient (a fish, a find, game, produce), which is still
    /// to be found, caught or grown. Nothing a shop sells is ever awaited, and an ingredient
    /// only in a pack whose houses ask gatherers for them (its patronage rules).
    fn is_order(&self,to:PlayerId,want:&Bundle)->bool {
        let held=|kind:&ItemKindId|self.players[to.index()].inventory.get(kind).copied().unwrap_or(0);
        let graded=|kind:ItemKindId,grade:u8|self.players[to.index()].larder.pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
        let (awaited,rest):(Vec<Good>,Vec<Good>)=want.goods.iter().cloned().partition(|good|match good {
            Good::Items {kind,qty}=>held(kind)<*qty&&self.content.key(*kind).is_some(),
            Good::Graded {kind,grade,qty}=>self.content.patronage.want_days>0&&(1..=5).contains(grade)&&*qty>0&&self.content.gathered(*kind)&&graded(*kind,*grade)<*qty,
            _=>false,
        });
        !awaited.is_empty()&&self.validate_bundle(to,&Bundle {goods:rest}).is_ok()
    }

    /// What `giver` hands over under an order of something gathered: an ingredient asked for
    /// at a grade they do not hold enough of is met by the same kind at that grade or better,
    /// the lowest grades first, so that what is better than asked stays theirs where it can.
    /// Anything else, and anything owed under an agreement that is not an order (one whose
    /// window began as it was made), is handed over as it was agreed.
    pub(crate) fn order_goods(&self,c:&Commitment,giver:PlayerId,bundle:&Bundle)->Bundle {
        if self.content.patronage.want_days==0||c.window.start<=c.created||!matches!(c.proposal,Proposal::Exchange {..}) {return bundle.clone();}
        let pantry=&self.players[giver.index()].larder.pantry;
        let mut goods=Vec::with_capacity(bundle.goods.len());
        for good in &bundle.goods {
            let Good::Graded {kind,grade,qty}=*good else {goods.push(good.clone());continue;};
            let exact=pantry.iter().find(|held|(held.kind,held.grade)==(kind,grade)).map_or(0,|held|held.qty);
            if !self.content.gathered(kind)||exact>=qty {goods.push(good.clone());continue;}
            let mut reaching:Vec<(u8,u16)>=pantry.iter().filter(|held|held.kind==kind&&held.grade>=grade).map(|held|(held.grade,held.qty)).collect();
            reaching.sort_unstable();
            if reaching.iter().map(|(_,held)|u32::from(*held)).sum::<u32>()<u32::from(qty) {goods.push(good.clone());continue;}
            let mut left=qty;
            for (held_grade,held) in reaching {
                if left==0 {break;}
                let taken=held.min(left);left-=taken;
                goods.push(Good::Graded {kind,grade:held_grade,qty:taken});
            }
        }
        Bundle {goods}
    }

    /// An order of a gathered ingredient has been brought and paid for: told, with what the
    /// one who asked for it paid.
    fn record_ingredient_brought(&mut self,c:&Commitment,give:&Bundle,want:&Bundle) {
        if self.content.patronage.want_days==0||c.window.start<=c.created {return;}
        let Some(kind)=want.goods.iter().find_map(|good|match good {Good::Graded {kind,..} if self.content.gathered(*kind)=>Some(*kind),_=>None}) else {return;};
        let price:u64=give.goods.iter().filter_map(|good|if let Good::Col {amount}=good {Some(u64::from(*amount))}else{None}).sum();
        self.record(Receipt::IngredientBrought {gatherer:c.recipient,orderer:c.created_by,ingredient_kind:kind,price:i32::try_from(price).unwrap_or(i32::MAX)},self.players[c.created_by.index()].body.location);
    }

    // A paid transaction is one sale even when several facts and guides change hands together.
    // Each transfer event carries the whole incoming bundle payment, not an allocated unit price.
    fn record_paid_knowledge_exchange(&mut self,seller:PlayerId,buyer:PlayerId,give:&Bundle,received:&Bundle,commitment:CommitmentId) {
        let payment:u64=received.goods.iter().filter_map(|good|if let Good::Col {amount}=good{Some(u64::from(*amount))}else{None}).sum();
        if payment==0{return;}let payment=i32::try_from(payment).expect("validated bundle payment fits chronicle");
        let facts:Vec<_>=give.goods.iter().filter_map(|good|if let Good::Fact {fact}=good{Some(fact.clone())}else{None}).collect();
        let guides:Vec<_>=give.goods.iter().filter_map(|good|if let Good::Item {item}=good && self.content.items[self.items[item.index()].kind.index()].kind==a2_content::ItemKind::Guide{Some(*item)}else{None}).collect();
        self.note_books_sold(seller,buyer,give,commitment,payment);
        if facts.is_empty()&&guides.is_empty(){return;}
        self.note_knowledge_sale(seller);
        let location=self.players[seller.index()].body.location;
        for fact in facts {self.note_fact_sold(seller,buyer,&fact,commitment,payment);self.record(Receipt::FactSold {seller,buyer,sale:commitment,what:FactKey::from(&fact),price:payment},location);}
        for guide in guides {self.record(Receipt::GuideSold {seller,buyer,guide,sale:commitment,price:payment},location);}
    }

    fn validate_friendship(&self,a:PlayerId,b:PlayerId)->Result<(),Failure> {
        let curve=&self.content.runtime.curve(CurveName::FriendshipEligibility).map(|id|&self.content.curves[id.index()]).expect("friendship curve exists").curve;
        for (from,to) in [(a,b),(b,a)] {
            let edges=&self.players[from.index()].relations;
            if edges.iter().filter(|r|r.friend).count()>=32||edges.iter().find(|r|r.to==to).is_none_or(|r|r.friend||curve.eval(i32::from(r.familiarity.get()))==0) {return Err(Failure::TargetUnavailable);}
        }
        Ok(())
    }

    // Invitation delivery queues a decision; it does not interrupt an episode.
    fn validate_party_invitation(&self,leader:PlayerId,member:PlayerId)->Result<(),Failure> {
        let a=&self.players[leader.index()];let b=&self.players[member.index()];
        if a.romance.episode.is_some()||b.romance.episode.is_some(){return Err(Failure::TargetUnavailable);}
        if !a.is_alive()||!b.is_alive()||a.body.location!=b.body.location||a.raid.is_some()||b.raid.is_some(){return Err(Failure::NotAtLocation);}
        if a.party.is_some_and(|id|self.parties[id.index()].suspended){return Err(Failure::TargetUnavailable);}
        if a.party.is_some()&&a.party==b.party{return Ok(());}
        if b.party.is_some(){return Err(Failure::PartyFull);}
        if let Some(id)=a.party && self.parties[id.index()].pending_members.contains(&member){return Ok(());}
        if self.waiting_to_join(member){return Err(Failure::PartyFull);}
        if a.party.is_some_and(|id|self.parties[id.index()].members.len()+self.parties[id.index()].pending_members.len()>=6){return Err(Failure::PartyFull);}
        Ok(())
    }

    fn validate_party_join(&self,leader:PlayerId,member:PlayerId)->Result<(),Failure> {
        self.validate_party_invitation(leader,member)?;
        let a=&self.players[leader.index()];let b=&self.players[member.index()];
        if a.party.is_some()&&a.party==b.party{return Ok(());}
        if b.activity.as_ref().is_some_and(|activity|!matches!(activity.action,Action::Wait {..}|Action::HangOut {..})){return Err(Failure::InvalidParams);}
        Ok(())
    }

    pub(crate) fn join_party(&mut self,leader:PlayerId,member:PlayerId)->Result<(),Failure> {
        self.validate_party_join(leader,member)?;
        if self.players[leader.index()].party.is_some()&&self.players[leader.index()].party==self.players[member.index()].party{return Ok(());}
        let id=if let Some(id)=self.players[leader.index()].party {id}else {
            let id=PartyId(u32::try_from(self.parties.len()).expect("parties fit"));
            self.parties.push(Party {id,leader,members:vec![leader],pending_members:Vec::new(),suspended:false,active:true,hunts:0,loot_cursor:0});self.players[leader.index()].party=Some(id);id
        };
        let party_leader=self.parties[id.index()].leader;
        // A repeated acceptance must leave activation to the party's completion,
        // including when another event runs at the episode-end timestamp first.
        if self.parties[id.index()].pending_members.contains(&member){return Ok(());}
        if let Some(activity)=self.players[party_leader.index()].activity.as_ref() && activity.ends>self.time {
            let ends=activity.ends;self.finish_wait(member);
            let episode=EpisodeId(self.next_episode);self.next_episode=self.next_episode.checked_add(1).expect("episode IDs exhausted");
            self.episode_started_for(episode,&[member]);
            let duration=u16::try_from(ends.0-self.time.0).expect("party episode duration fits");
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            let p=&mut self.players[member.index()];p.activity=Some(Activity {id:episode,action:Action::Wait {minutes:duration},started:self.time,ends,attribution:Default::default(),expedition:p.expedition});p.wake_gen=p.wake_gen.checked_add(1).expect("wake generations exhausted");let generation=p.wake_gen;
            self.activity_changed(member);self.tuning_episode_started(member);self.parties[id.index()].pending_members.push(member);self.parties[id.index()].pending_members.sort();self.waiting_parties.note(&self.parties,id);self.schedule(ends,EventKind::Wake {player:member,generation});return Ok(());
        }
        self.finish_wait(member);self.attach_party_member(id,member);
        self.players[member.index()].wake_gen=self.players[member.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
        let generation=self.players[member.index()].wake_gen;self.schedule(self.time,EventKind::Wake {player:member,generation});
        if self.players[party_leader.index()].activity.is_none(){self.reschedule_group_episode(party_leader);}Ok(())
    }

    fn attach_party_member(&mut self,id:PartyId,member:PlayerId) {
        self.parties[id.index()].members.push(member);self.parties[id.index()].members.sort();self.players[member.index()].party=Some(id);
        self.record_with_decision(Receipt::PartyFormed {members:self.parties[id.index()].members.iter().copied().collect()},self.players[member.index()].body.location,member);
    }

    // Cancelling a social wait accounts only the elapsed time; the old wake becomes stale.
    pub(crate) fn finish_wait(&mut self,player:PlayerId) {
        if !matches!(self.players[player.index()].activity.as_ref().map(|a|&a.action),Some(Action::Wait {..}|Action::HangOut {..})){return;}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let activity=self.players[player.index()].activity.take().expect("waiting activity");self.activity_changed(player);self.episode_ended(player,&activity,EpisodeEnd::Interrupted);let p=&mut self.players[player.index()];
        crate::cognition_metrics::record_episode(&mut p.cognition,&activity,self.time,&p.mind,&self.content);
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let p=&mut self.players[player.index()];
        p.last_outcome=Some(a2_protocol::ActionOutcome {action:activity.action,minutes:self.time.0-activity.started.0,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:Vec::new(),learned:Vec::new(),events:Vec::new()});self.tuning_activity_state(player);
    }

    // Combat resolves before pending recruits join, so only living members
    // can receive them. An empty party releases recruits at the episode boundary.
    pub(crate) fn activate_party_joins(&mut self,party:PartyId)->Vec<PlayerId> {
        if !self.parties[party.index()].active||self.parties[party.index()].suspended{return Vec::new();}
        let living:Vec<_>=self.parties[party.index()].members.iter().copied().filter(|player|self.players[player.index()].is_alive()).collect();
        let old_leader=self.parties[party.index()].leader;let leader=if living.contains(&old_leader){Some(old_leader)}else{living.first().copied()};
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.parties[party.index()].members=living;
        if let Some(leader)=leader {self.parties[party.index()].leader=leader;}else{self.parties[party.index()].active=false;}
        let at=leader.map(|leader|self.players[leader.index()].body.location);
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        let pending=std::mem::take(&mut self.parties[party.index()].pending_members);let mut joined=Vec::new();
        for player in pending {
            if self.players[player.index()].romance.episode.is_some() {continue;}
            self.finish_wait(player);self.players[player.index()].wake_gen=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
            if self.players[player.index()].is_alive()&&Some(self.players[player.index()].body.location)==at&&self.players[player.index()].party.is_none()&&self.players[player.index()].raid.is_none(){self.attach_party_member(party,player);joined.push(player);}
            else if self.players[player.index()].is_alive(){let generation=self.players[player.index()].wake_gen;self.schedule(self.time,EventKind::Wake {player,generation});}
        }
        joined
    }

    pub(crate) fn leave_party(&mut self,player:PlayerId) {
        if let Some(raid)=self.players[player.index()].raid {
            self.leave_raid(player,raid);return;
        }
        let Some(id)=self.players[player.index()].party.take() else {
            let waited:Vec<PartyId>=self.waiting_parties.listed(&self.parties).filter(|party|party.pending_members.contains(&player)).map(|party|party.id).collect();
            for id in waited {self.parties[id.index()].pending_members.retain(|p|*p!=player);}return;
        };
        let old_leader=self.parties[id.index()].leader;
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.drop_episode(player);
        self.players[player.index()].wake_gen=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
        let party=&mut self.parties[id.index()];party.members.retain(|p|*p!=player);
        if party.members.len()<2 {party.active=false;for member in party.members.clone(){self.players[member.index()].party=None;}}else if party.leader==player {party.leader=party.members[0];}
        if (old_leader==player||!self.parties[id.index()].active) && let Some(next)=self.parties[id.index()].members.first().copied(){self.reschedule_group_episode(next);}
        if !self.parties[id.index()].active {
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            for pending in std::mem::take(&mut self.parties[id.index()].pending_members){self.finish_wait(pending);self.players[pending.index()].wake_gen=self.players[pending.index()].wake_gen.checked_add(1).expect("wake generations exhausted");let generation=self.players[pending.index()].wake_gen;self.schedule(self.time,EventKind::Wake {player:pending,generation});}}
        self.reschedule_group_episode(player);
        // A party of two or more is left one person at a time; leaving it with one other person or none is its end.
        // The hunts it had made tell a party that did something together from one that was left as soon as it formed.
        let came_apart=i32::from(self.parties[id.index()].members.len()<2);
        self.record(Receipt::PartyLeft {leaver:player,hunts:i32::try_from(self.parties[id.index()].hunts).expect("party hunts fit"),came_apart},self.players[player.index()].body.location);
        let commitments=self.players[player.index()].standing.commitments.clone();
        for cid in commitments {let c=self.standing.commitments.get(cid.index()).expect("commitment ID is valid").clone();if c.phase==CPhase::Open&&matches!(c.proposal,Proposal::Escort {..})&&self.time>=c.window.start {for (i,o) in c.obligations.iter().enumerate(){if o.who==player&&o.status==OStatus::Pending{self.terminal_obligation(cid,i,OStatus::Broken(BreakReason::LeftEarly));}}}}
    }

    // A group change can cancel an episode outside the actor's own turn. With no
    // episode to finish, retain a bounded later review instead of orphaning them.
    pub(crate) fn reschedule_group_episode(&mut self,player:PlayerId) {
        if !self.players[player.index()].is_alive(){return;}
        let ends=if let Some(activity)=self.players[player.index()].activity.as_ref() {
            if matches!(activity.action,Action::HangOut {..}){return;}activity.ends.max(self.time)
        }else{
            let generation=self.players[player.index()].wake_gen;
            if self.decision_queue.contains(&player)||self.wake_pending(player,generation){return;}
            let interval=self.content.tuning.max_episode_minutes;assert!(interval>0,"idle group review interval must be positive");self.time.plus_minutes(u32::from(interval))
        };
        self.players[player.index()].wake_gen=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");let generation=self.players[player.index()].wake_gen;self.schedule(ends,EventKind::Wake {player,generation});
    }

    pub(crate) fn hand_party_to_survivor(&mut self,dead:PlayerId) {
        let Some(party)=self.players[dead.index()].party else {return;};
        let state=&self.parties[party.index()];
        if !state.active||state.suspended||state.leader!=dead {return;}
        let Some(heir)=state.members.iter().copied().find(|member|self.players[member.index()].is_alive()) else {return;};
        self.parties[party.index()].leader=heir;
        self.reschedule_group_episode(heir);
    }

    fn respected_leader(&self,members:&[PlayerId])->PlayerId {
        members.iter().copied().max_by_key(|candidate|{let respect:u32=members.iter().filter(|p|*p!=candidate).map(|p|self.players[p.index()].relations.iter().find(|r|r.to==*candidate).map_or(0,|r|u32::from(r.respect.get()))).sum();(respect,std::cmp::Reverse(*candidate))}).expect("group has members")
    }

    /// What this person was at ends unfinished, with only the time it took counted.
    fn drop_episode(&mut self,player:PlayerId) {
        let Some(activity)=self.players[player.index()].activity.take() else {return;};
        self.activity_changed(player);self.episode_ended(player,&activity,EpisodeEnd::Interrupted);
        let p=&mut self.players[player.index()];crate::cognition_metrics::record_episode(&mut p.cognition,&activity,self.time,&p.mind,&self.content);
    }

    pub(crate) fn leave_raid(&mut self,player:PlayerId,raid:RaidId) {
        let was_leader=self.raids[raid.index()].leader==player;self.players[player.index()].raid=None;
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.drop_episode(player);
        self.players[player.index()].wake_gen=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
        self.raids[raid.index()].members.retain(|p|*p!=player);let members=self.raids[raid.index()].members.clone();
        let muster=self.raids[raid.index()].muster.map(crate::receipt::event_reason);
        self.record_with_causes(Receipt::RaidLeft {leaver:player},self.players[player.index()].body.location,Some(Vec::new()),muster.into_iter().collect(),None);
        if members.len()<usize::from(self.content.bosses[self.raids[raid.index()].boss.index()].raid_min_size){self.dissolve_raid(raid);for member in members {self.stop_short_of_the_lord(member);self.reschedule_group_episode(member);}}
        else if was_leader {let leader=self.respected_leader(&members);self.raids[raid.index()].leader=leader;self.reschedule_group_episode(leader);}
        if let Some(party)=self.players[player.index()].party {self.refresh_suspended_party(party);}
        self.reschedule_group_episode(player);
    }

    /// Whoever was making ready to fight a lord with a raid that has broken up thinks again now, rather than going at him alone.
    fn stop_short_of_the_lord(&mut self,player:PlayerId) {
        if !self.players[player.index()].activity.as_ref().is_some_and(|held|matches!(held.action,Action::FightBoss)) {return;}
        self.drop_episode(player);
        self.players[player.index()].wake_gen=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");
        let generation=self.players[player.index()].wake_gen;self.schedule(self.time,EventKind::Wake {player,generation});
    }

    pub(crate) fn dissolve_raid(&mut self,raid:RaidId) {
        self.raids[raid.index()].active=false;
        let mut parties=Vec::new();for player in self.raids[raid.index()].members.clone(){self.players[player.index()].raid=None;if let Some(party)=self.players[player.index()].party{parties.push(party);}}
        parties.sort();parties.dedup();for party in parties {self.refresh_suspended_party(party);}
    }

    fn refresh_suspended_party(&mut self,party:PartyId) {
        if !self.parties[party.index()].suspended{return;}
        let members=self.parties[party.index()].members.clone();let alive:Vec<_>=members.iter().copied().filter(|p|self.players[p.index()].is_alive()).collect();
        if alive.iter().any(|p|self.players[p.index()].raid.is_some()){return;}
        if alive.len()<2 {self.parties[party.index()].active=false;self.parties[party.index()].suspended=false;for player in alive{self.players[player.index()].party=None;}return;}
        let leader=if alive.contains(&self.parties[party.index()].leader){self.parties[party.index()].leader}else{alive[0]};
        if alive.iter().any(|p|self.players[p.index()].body.location!=self.players[leader.index()].body.location){return;}
        #[cfg(feature = "memory-audit")] crate::memory::capture(self);
        self.parties[party.index()].members=alive;self.parties[party.index()].leader=leader;self.parties[party.index()].suspended=false;
    }

    fn form_raid(&mut self,id:CommitmentId) {
        let c=self.standing.commitments.get(id.index()).expect("commitment ID is valid").clone();let Proposal::RaidSignup {boss}=c.proposal else {unreachable!()};let at=c.location.expect("raid location");
        let mut present=Vec::new();
        use crate::instrumentation::{Stage,Reason as Diagnostic};
        self.tallies.note(Stage::BossCallerPresent,Some(boss),if self.players[c.created_by.index()].is_alive()&&self.players[c.created_by.index()].body.location==at {Ok(())}else{Err(Diagnostic::CallerAbsent)});
        for (i,o) in c.obligations.iter().enumerate() {
            if o.status!=OStatus::Pending {continue;}
            let player=&self.players[o.who.index()];
            let refusal=if !player.is_alive() {Some(Diagnostic::Dead)}else if player.body.location!=at {Some(if self.content.runtime.floor_of(player.body.location)!=self.content.runtime.floor_of(at) {Diagnostic::AnotherFloor}else{Diagnostic::Late})}
                else if player.romance.episode.is_some()||player.activity.as_ref().is_some_and(|a|!matches!(a.action,Action::Wait {..}|Action::HangOut {..})) {Some(Diagnostic::Busy)}else if player.raid.is_some() {Some(Diagnostic::AlreadyGrouped)}else{None};
            self.tallies.note(Stage::BossArrival,Some(boss),refusal.map_or(Ok(()),Err));
            crate::decision_corpus::muster(self.time,id,o.who,refusal);
            if refusal==Some(Diagnostic::Dead) {self.terminal_obligation(id,i,OStatus::Void);}
            else if refusal.is_some() {self.terminal_obligation(id,i,OStatus::Broken(BreakReason::NoShow));}
            else {present.push(o.who);self.terminal_obligation(id,i,OStatus::Met);}
        }
        present.sort();present.dedup();
        if present.len()<usize::from(self.content.bosses[boss.index()].raid_min_size) {
            let too_few_signed=c.obligations.len()<usize::from(self.content.bosses[boss.index()].raid_min_size);
            self.tallies.note(Stage::BossMuster,Some(boss),Err(if too_few_signed {Diagnostic::TooFewSigned}else{Diagnostic::TooFewPresent}));
            if too_few_signed {self.note_roster(&c,boss);}
            return;
        }
        self.tallies.note(Stage::BossMuster,Some(boss),Ok(()));
        let leader=if present.contains(&c.created_by){c.created_by}else{self.respected_leader(&present)};
        let raid_id=RaidId(u32::try_from(self.raids.len()).expect("raids fit"));
        // Sharing can reinforce or contest a donor's held belief. Preserve each
        // original sender with its frozen claim before modifying any listener.
        // Pooling is the earlier muster, kept for the paired experiment; otherwise the
        // leader's briefing is a telling the leader makes in their own turn.
        let briefed=self.content.tuning.pooled_muster_briefing!=0&&self.content.tuning.withhold_muster_briefing==0;
        let patterns:Vec<(PlayerId,Belief)>=if briefed {present.iter().flat_map(|p|self.players[p.index()].beliefs.iter().filter(|b|self.content.runtime.fact_name(b.key.kind)==Some(FactName::BossPattern)&&b.key.a==u32::from(boss.0)).map(move |belief|(*p,belief.clone()))).collect()}else{Vec::new()};
        // Every belief of a pattern goes to every other raider: one count for each telling, or one refusal when nobody held any.
        if briefed {
            if patterns.is_empty() {self.tallies.note(Stage::MusterBriefing,Some(boss),Err(Diagnostic::NoUsefulFact));}
            else {self.tallies.note_amount(Stage::MusterBriefing,Some(boss),Ok(()),(patterns.len()*(present.len()-1)) as u64);}
        }
        for listener in &present {for (sender,belief) in &patterns {if sender!=listener{self.tell_fact(*sender,*listener,belief.clone());self.presume_told_fact(*sender,*listener,belief.key,belief.value);}}}
        let mut suspended_parties:Vec<_>=present.iter().filter_map(|p|self.players[p.index()].party).collect();suspended_parties.sort();suspended_parties.dedup();
        for p in &present {if let Some(party)=self.players[p.index()].party {self.parties[party.index()].suspended=true;
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            for pending in std::mem::take(&mut self.parties[party.index()].pending_members){self.finish_wait(pending);self.players[pending.index()].wake_gen=self.players[pending.index()].wake_gen.checked_add(1).expect("wake generations exhausted");let generation=self.players[pending.index()].wake_gen;self.schedule(self.time,EventKind::Wake {player:pending,generation});}}self.finish_wait(*p);self.players[p.index()].raid=Some(raid_id);}
        // Told here, before the march exists, so that whoever leaves it later can cite its muster.
        let muster=self.record(Receipt::RaidFormed {raiders:present.iter().copied().collect(),signup:id,size:present.len() as i32},at);
        self.raids.push(Raid {id:raid_id,leader,members:present.clone(),active:true,muster:Some(muster),boss,loot_cursor:0});
        // A suspended party no longer shares its leader's completion wake.
        // Members staying behind finish their retained episodes independently.
        for party in suspended_parties {
            let remaining:Vec<_>=self.parties[party.index()].members.iter().copied().filter(|p|!present.contains(p)&&self.players[p.index()].is_alive()).collect();
            for player in remaining {self.reschedule_group_episode(player);}
        }
        // The new company changes what its members can pursue. Let their next
        // ordinary career review renew authored purposes even if an earlier
        // failed plan left no goals before the next calendar review.
        for player in &present {self.players[player.index()].mind.last_review_day=None;}
        present.sort_by_key(|p|(*p!=leader,*p));
        for player in &present {self.players[player.index()].wake_gen=self.players[player.index()].wake_gen.checked_add(1).expect("wake generations exhausted");}
        self.decision_queue.retain(|p|!present.contains(p));
        self.decision_queue.splice(0..0,present);
    }

    // Charted places and open ways are knowledge a speaker can pass on, even though
    // they no longer occupy belief slots. Freeze them before any conversation so a
    // listener cannot relay something learned earlier in this same session.
    pub(crate) fn gossip_knowledge(&self,id:PlayerId)->Vec<Belief> {
        let player=&self.players[id.index()];
        let mut facts:Vec<_>=player.beliefs.iter().filter(|belief|self.can_tell_crime_fact(id,belief.key)).cloned().collect();
        if let Some(kind)=self.content.runtime.fact(FactName::LocationExists) {
            for place in player.map.shown() {
                facts.push(self.map_states(id,&FactKey {kind,a:u32::from(place.0),b:0}).expect("charted place is known"));
            }
        }
        if let Some(kind)=self.content.runtime.fact(FactName::Route) {
            for way in player.map.ways().filter(|way|player.map.open(*way)) {
                let edge=&self.content.edges[way.index()];
                facts.push(self.map_states(id,&FactKey {kind,a:u32::from(edge.from.0),b:u32::from(edge.to.0)}).expect("charted open way is known"));
            }
        }
        facts
    }

    /// The incidents a speaker may pass on at a tavern table: those they still take to be so, less any whose
    /// deed they have been paid to keep quiet about.
    pub(crate) fn gossip_incidents(&self,id:PlayerId)->Vec<a2_protocol::Incident> {
        self.players[id.index()].incidents.held().iter().filter(|incident|incident.status!=a2_protocol::IncidentStatus::Withdrawn&&self.incident_deed_key(incident).is_none_or(|deed|self.can_tell_crime_fact(id,deed))).cloned().collect()
    }

    // Jittered initiator order shares the same keyed draw contract as partner choice.
    // A zero authored span deliberately retains ascending-ID ties.
    fn gossip_order(&self,attendees:&[PlayerId])->Vec<usize> {
        let span=u32::from(self.content.world_physics.gossip_partner_jitter_span);let mut order:Vec<_>=(0..attendees.len()).collect();
        if span>0 {order.sort_by_key(|&at|{let person=attendees[at];let rank=self.chance(DrawKind::Gossip,person,(u64::from(person.0)<<32)|u64::from(person.0),u64::from(self.time.0),Odds::range(0,span)).value;(std::cmp::Reverse(rank),person)});}
        order
    }

    pub(crate) fn gossip(&mut self,location:LocationId,slot:u8) {
        let mut attendees:Vec<PlayerId>=self.players_at(location).iter().map(|present|&self.players[present.index()]).filter(|p|p.is_alive()&&p.body.location==location&&p.activity.as_ref().is_some_and(|a|a.ends==self.time&&matches!(a.action,Action::HangOut {slot:s} if s==slot))).map(|p|p.id).collect();
        attendees.sort_unstable();
        let exchange_facts=self.content.tuning.gossip_facts>0&&self.content.tuning.withhold_gossip==0;
        self.slips(location,&attendees);
        self.sing(location,&attendees);
        self.sat_together(&attendees);
        self.tavern_evening(location,slot,&attendees);
        // Incidents pass in talk only where talk passes anything and people keep any.
        let exchange_incidents=self.content.tuning.gossip_incidents>0&&self.content.tuning.withhold_gossip==0&&self.content.tuning.incident_limit>0;
        let mut capacity:Vec<u8>=attendees.iter().map(|p|self.players[p.index()].policy.tavern_talk.min(4)).collect();
        let mut originals:Vec<Vec<Belief>>=attendees.iter().filter(|_|exchange_facts).map(|&p|self.gossip_knowledge(p)).collect();
        // What each can say of particular acts is frozen with the rest, so nothing heard tonight is passed on tonight.
        let mut acts:Vec<Vec<a2_protocol::Incident>>=attendees.iter().filter(|_|exchange_incidents).map(|&p|self.gossip_incidents(p)).collect();
        // Earlier conversations cannot rewrite the stakes or beliefs used by later pairs.
        let contexts:Vec<_>=attendees.iter().filter(|_|exchange_facts||exchange_incidents).map(|&id|crate::topics::TopicContext::of_player(&self.players[id.index()],self.time)).collect();
        // The frozen topics and stakes give each speaker one ordering. Delay its
        // scoring until they actually speak, after that pair's conversation receipt.
        let mut ordered=vec![false;originals.len()];let mut acts_ordered=vec![false;acts.len()];
        let jitter_span=u32::from(self.content.world_physics.gossip_partner_jitter_span);
        let mut pairs=BTreeSet::new();
        for a_index in self.gossip_order(&attendees) {let a=&attendees[a_index];
            while capacity[a_index]>0 {
                let b=attendees.iter().copied().enumerate().filter(|(b_index,b)|b!=a&&capacity[*b_index]>0&&!pairs.contains(&((*a).min(*b),(*a).max(*b)))).max_by_key(|(_,b)| {
                    let relation=self.players[a.index()].relations.iter().find(|r|r.to==*b);
                    let base=relation.map(|r|i32::from(r.familiarity.get())+i32::from(r.affinity.get())).unwrap_or(0);
                    let jitter=if jitter_span==0 {0} else {i32::try_from(self.chance(DrawKind::Gossip,*a,(u64::from(a.0)<<32)|u64::from(b.0),u64::from(self.time.0),Odds::range(0,jitter_span)).value).expect("gossip jitter fits")};
                    (base+jitter,std::cmp::Reverse(*b))
                });
                let Some((b_index,b))=b else {break;};capacity[a_index]-=1;capacity[b_index]-=1;pairs.insert(((*a).min(b),(*a).max(b)));
            }
        }
        for (a,b) in pairs {
            let event=self.record(Receipt::Conversation {speaker:a,partner:b},location);
            // What each said is presumed held by the other once the talk has made them acquainted.
            let mut said:Vec<(PlayerId,PlayerId,PresumedWhat)>=Vec::new();
            for (speaker,listener) in [(a,b),(b,a)].into_iter().filter(|_|exchange_facts) {
                let index=attendees.binary_search(&speaker).expect("conversation speaker attended");
                if !ordered[index] {
                    let scorer=crate::topics::TopicScorer::new(&self.content,&contexts[index]);
                    originals[index].sort_by_cached_key(|fact|(std::cmp::Reverse(scorer.score(&fact.key.into(),fact.value,fact.evidence.observed_at().unwrap_or(fact.learned))),fact.key));
                    ordered[index]=true;
                }
                let share=self.players[speaker.index()].policy.share.clone();
                // What the listener is taken to hold already, at this value, is not said again.
                for fact in originals[index].iter().filter(|f| {
                    !crate::life::larder::withheld(&self.content,&share,f)
                        &&!self.presumes(speaker,listener,&PresumedWhat::Fact {fact:a2_protocol::FactRef::from(f.key),value:f.value})
                }).take(usize::from(self.content.tuning.gossip_facts)).cloned().collect::<Vec<_>>() {
                    said.push((speaker,listener,PresumedWhat::Fact {fact:a2_protocol::FactRef::from(fact.key),value:fact.value}));
                    self.tell_fact_with_cause(speaker,listener,fact,Some(event));
                }
            }
            // Acts are said after the facts have gone both ways, so that nothing about them can move what a fact is heard at.
            for (speaker,listener) in [(a,b),(b,a)].into_iter().filter(|_|exchange_incidents) {
                let index=attendees.binary_search(&speaker).expect("conversation speaker attended");
                if !acts_ordered[index] {
                    let scorer=crate::topics::TopicScorer::new(&self.content,&contexts[index]);
                    acts[index].sort_by_cached_key(|incident|(std::cmp::Reverse(scorer.score_incident(incident)),incident.key()));
                    acts_ordered[index]=true;
                }
                let share=self.players[speaker.index()].policy.share.clone();
                // Someone who would keep a deed to themself keeps the act to themself.
                let deeds=self.content.runtime.fact(FactName::Deed);
                let kept_back=deeds.map_or(share==a2_protocol::ShareMode::Secretive,|kind|crate::life::larder::withheld_kind(&self.content,&share,kind));
                if kept_back {continue;}
                for incident in acts[index].iter().filter(|incident|!self.presumes(speaker,listener,&PresumedWhat::Incident {incident:incident.reference()}))
                    .take(usize::from(self.content.tuning.gossip_incidents)).cloned().collect::<Vec<_>>() {
                    said.push((speaker,listener,PresumedWhat::Incident {incident:incident.reference()}));
                    self.tell_incident(speaker,listener,incident,None,Some(event));
                }
            }
            self.relation_effect(a,b,RelRuleName::Conversation,event,None);self.relation_effect(b,a,RelRuleName::Conversation,event,None);
            for (speaker,listener,what) in said {self.presume_told(speaker,listener,what);}
            self.met_on_neutral_ground(location,a,b);
            self.exchange_news(a,b);
        }
        for player in attendees {
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            let activity=self.players[player.index()].activity.take().expect("attended session");
            let p=&mut self.players[player.index()];crate::cognition_metrics::record_episode(&mut p.cognition,&activity,self.time,&p.mind,&self.content);
            #[cfg(feature = "memory-audit")] crate::memory::capture(self);
            let outcome=a2_protocol::ActionOutcome {action:activity.action.clone(),minutes:self.time.0-activity.started.0,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:Vec::new(),learned:Vec::new(),events:vec!["conversation".into()]};
            self.players[player.index()].last_outcome=Some(outcome);
            self.episode_ended(player,&activity,EpisodeEnd::Completed);
            self.players[player.index()].activity=None;self.activity_changed(player);self.tuning_activity_state(player);self.players[player.index()].wake_gen+=1;let generation=self.players[player.index()].wake_gen;self.schedule(self.time,EventKind::Wake {player,generation});}
    }
}

// Source kind and hop count establish directness; source IDs settle equal directness deterministically.
fn source_rank(b:&Belief)->(u8,u8,u32) {let (source,id)=match b.source {Source::Observed=>(0,0),Source::Registry(location)=>(1,u32::from(location.0)),Source::Book(item)=>(2,item.0),Source::Told(player)=>(3,player.0)};(source,b.hops,id)}
fn obligation(who:PlayerId,duty:Duty)->Obligation {Obligation {who,duty,status:OStatus::Pending}}

pub(crate) fn valid_fact(content:&a2_content::Content,fact:&a2_protocol::FactRef)->bool {
    let Some(def)=content.facts.get(fact.kind.index()) else {return false;};
    let arguments=[fact.a,fact.b];
    if def.args.len()>2||arguments.iter().skip(def.args.len()).any(|a|*a!=0){return false;}
    def.args.iter().zip(arguments).all(|(kind,value)|match kind {FactType::Group=>true,FactType::Location=>value<(content.locations.len() as u32),FactType::Item=>value<(content.items.len() as u32),FactType::Boss=>value<(content.bosses.len() as u32),FactType::Skill=>value<(content.skills.len() as u32),FactType::Quest=>value<(content.quests.len() as u32),FactType::Player=>value<u32::from(content.population.count),FactType::Phase=>content.bosses.get(fact.a as usize).is_some_and(|b|value>0&&value<=(b.phases.len() as u32)),FactType::Aspect=>value<4,FactType::Trap=>value<(content.traps.len() as u32),FactType::Moment=>value<(content.moments.len() as u32),FactType::Room=>value<(content.hidden_rooms.len() as u32),FactType::Deed=>value<(content.deeds.len() as u32),FactType::Monster=>value<(content.monsters.len() as u32),FactType::Water=>value<(content.waters.len() as u32),FactType::Stock=>value<(a2_base::Stock::ALL.len() as u32),FactType::Chest=>value<(content.chests.len() as u32),FactType::Dwelling=>value<(content.dwellings.len() as u32),_=>false})
}

#[cfg(test)]
mod tests {
    include!("social_campaign_tests.rs");
    include!("presumption_gossip_tests.rs");
    use super::*;
    use a2_base::{Curve, SimTime};
    use a2_protocol::ShareMode;
    use a2_content::*;

    #[test]
    fn commitment_store_preserves_flat_postcard_history_after_sealing() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct FlatHistory { commitments:Vec<Commitment>, messages:Vec<Message> }

        let records:Vec<_>=(0..800).map(|raw| {
            let id=CommitmentId(raw);
            Commitment {
                id,
                created:SimTime(raw),
                created_by:PlayerId(raw%10),
                recipient:PlayerId((raw+1)%10),
                proposal:Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(100),end:SimTime(200)}},
                window:Window {start:SimTime(100),end:SimTime(200)},
                location:Some(LocationId(0)),
                obligations:Vec::new(),
                phase:match raw%3 {0=>CPhase::Closed,1=>CPhase::Expired,_=>CPhase::Refused},
                via:None,
                receipt:Some(EventId(raw)),
            }
        }).collect();
        let flat=FlatHistory {commitments:records.clone(),messages:Vec::new()};
        let flat_bytes=postcard::to_allocvec(&flat).unwrap();
        let mut history=CommitmentHistory {commitments:records.iter().cloned().collect(),messages:Ledger::default()};

        assert_eq!(postcard::to_allocvec(&history).unwrap(),flat_bytes);
        history.commitments.seal_terminal();
        assert_eq!(history.commitments.live_records().count(),records.len()-2*COMMITMENT_PAGE_RECORDS);
        assert!(history.commitments.get_mut(0).is_none());
        assert!(history.commitments.get_mut(2*COMMITMENT_PAGE_RECORDS).is_some());
        assert!(history.commitments.get_mut(records.len()-1).is_some());
        assert_eq!(history.commitments.iter().map(|record|record.to_owned_record()).collect::<Vec<_>>(),records);
        assert_eq!(history.commitments.iter().rev().map(|record|record.to_owned_record()).collect::<Vec<_>>(),records.iter().rev().cloned().collect::<Vec<_>>());
        assert_eq!(postcard::to_allocvec(&history).unwrap(),flat_bytes);

        #[derive(Default)]
        struct Shelf(std::sync::Mutex<Vec<Vec<u8>>>);
        impl crate::pages::PageStore for Shelf {
            fn put(&self,page:&[u8])->Option<u64> {let mut held=self.0.lock().unwrap();held.push(page.to_vec());Some(held.len() as u64-1)}
            fn get(&self,at:u64,_:usize)->Vec<u8> {self.0.lock().unwrap()[usize::try_from(at).unwrap()].clone()}
        }
        let mut away=history.clone();away.commitments.put_away(&Pages::new(Shelf::default()));
        for page in &away.commitments.pages {
            if let CommitmentPage::Sealed(chunk)=page {assert_eq!(chunk.encoded.resident()==0,chunk.pending.is_empty(),"only what will not be sealed again goes");}
        }
        assert!(away.commitments.storage_backing_bytes()<history.commitments.storage_backing_bytes());
        assert_eq!(postcard::to_allocvec(&away).unwrap(),flat_bytes);

        let restored:CommitmentHistory=postcard::from_bytes(&flat_bytes).unwrap();
        assert_eq!(restored.commitments.iter().map(|record|record.to_owned_record()).collect::<Vec<_>>(),records);
        assert_eq!(postcard::to_allocvec(&restored).unwrap(),flat_bytes);
    }

    #[test]
    fn only_what_is_settled_for_good_is_kept_as_it_was_seen() {
        let record=|raw:u32,phase|Commitment {
            id:CommitmentId(raw),created:SimTime(raw),created_by:PlayerId(raw),recipient:PlayerId(1),proposal:Proposal::Friend,
            window:Window {start:SimTime(0),end:SimTime(1)},location:None,obligations:Vec::new(),phase,via:None,receipt:Some(EventId(raw)),
        };
        let status=|commitment:&Commitment,state|CommitmentStatus {id:commitment.id,proposer:commitment.created_by,recipient:commitment.recipient,proposal:commitment.proposal.clone(),state,obligations:Vec::new(),offered_items:Vec::new(),window:None,location:None};
        use a2_protocol::CommitmentState::{Active,Kept};
        // Seven waits on its page; the second page is sealed with room left, and the third is not there yet.
        let mut store:CommitmentStore=(0..300).map(|raw|record(raw,if raw==7 {CPhase::Open} else {CPhase::Expired})).collect();
        let told=|store:&CommitmentStore,index:usize|{let asked=std::cell::Cell::new(false);let seen=store.seen(&mut store.reader(),index,|commitment|{asked.set(true);status(commitment,if settled(commitment) {Kept} else {Active})});assert_eq!(seen.proposer.index(),index);(asked.get(),seen.state)};
        assert_eq!((told(&store,3),told(&store,3)),((true,Kept),(true,Kept)),"a page not sealed yet may change");
        store.seal_all_terminal();
        assert_eq!((told(&store,3),told(&store,3)),((true,Kept),(false,Kept)));
        assert_eq!((told(&store,7),told(&store,7)),((true,Active),(true,Active)),"it still waits");
        assert_eq!((told(&store,299),told(&store,299)),((true,Kept),(true,Kept)),"its page has room and may be opened again");
        assert!((0..300).all(|index|!store.settled_for_good(index)||store.get_mut(index).is_none()),"nothing settled for good can be changed");
        store.get_mut(7).unwrap().phase=CPhase::Expired;
        assert_eq!((told(&store,7),told(&store,7)),((true,Kept),(true,Kept)),"settled, but its page has not been sealed around it");
        store.push(record(300,CPhase::Expired));store.seal_all_terminal();
        assert_eq!((told(&store,7),told(&store,7),told(&store,3)),((true,Kept),(false,Kept),(false,Kept)));
        assert!((0..300).all(|index|!store.settled_for_good(index)||store.get_mut(index).is_none()));
        assert!(told(&store.clone(),3).0,"a copy starts without them");
        let before=store.storage_backing_bytes();told(&store,4);assert!(store.storage_backing_bytes()>before,"what is kept is counted");
        store.clear();
        store=(0..300).map(|raw|{let mut other=record(raw,CPhase::Expired);other.recipient=PlayerId(2);other}).collect();store.seal_all_terminal();
        assert_eq!(store.seen(&mut store.reader(),3,|commitment|status(commitment,Kept)).recipient,PlayerId(2),"an emptied store remembers nothing");
    }

    #[cfg(feature="memory-audit")]
    #[test]
    fn decoded_page_excess_is_folded_once() {
        let count=u32::try_from((COMMITMENT_DECODED_PAGE_CACHE+1)*COMMITMENT_PAGE_RECORDS).unwrap();
        let records:Vec<_>=(0..count).map(|raw| Commitment {
            id:CommitmentId(raw), created:SimTime(raw), created_by:PlayerId(0), recipient:PlayerId(0),
            proposal:Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(0),end:SimTime(1)}},
            window:Window {start:SimTime(0),end:SimTime(1)}, location:None, obligations:Vec::new(),
            phase:CPhase::Closed, via:None, receipt:Some(EventId(raw)),
        }).collect();
        let mut store:CommitmentStore=records.into_iter().collect();
        store.seal_all_terminal();
        let mut reader=store.reader();
        assert!((0..store.len()).all(|index|reader.get(index).is_some_and(|commitment|commitment.id.index()==index)));
        let page=u64::try_from(std::mem::size_of::<u32>()*COMMITMENT_PAGE_RECORDS).unwrap();
        assert!(store.take_decoded_cache_extra()>=page);
        *store.decoded.lock().expect("commitment page cache lock is not poisoned")=KeptFew::default();
        assert_eq!(store.take_decoded_cache_extra(),0);
    }

    #[test]
    fn the_other_parties_to_open_commitments_follow_every_change_of_phase_and_a_restore() {
        let record=|raw:u32,created_by:u32,recipient:u32,phase|Commitment {
            id:CommitmentId(raw),created:SimTime(raw),created_by:PlayerId(created_by),recipient:PlayerId(recipient),
            proposal:Proposal::Membership,window:Window {start:SimTime(0),end:SimTime(u32::MAX)},
            location:Some(LocationId(0)),obligations:Vec::new(),phase,via:None,receipt:None,
        };
        let mut store:CommitmentStore=(0..300).map(|raw|record(raw,raw%5,5,if raw<290 {CPhase::Closed} else {CPhase::Proposed})).collect();
        let parties=|store:&mut CommitmentStore,who:u32|{store.file_touched();let mut held:Vec<u32>=store.open_counterparts(PlayerId(who)).map(|person|person.0).collect();held.sort_unstable();held};
        assert_eq!(parties(&mut store,5),Vec::<u32>::new(),"a proposal binds nobody yet");
        store.get_mut(290).unwrap().phase=CPhase::Open;store.get_mut(291).unwrap().phase=CPhase::Open;store.get_mut(297).unwrap().phase=CPhase::Open;
        assert_eq!(parties(&mut store,5),vec![0,1,2]);
        assert_eq!(parties(&mut store,2),vec![5]);
        store.get_mut(291).unwrap().phase=CPhase::Closed;store.seal_all_terminal();
        assert_eq!(parties(&mut store,5),vec![0,2]);assert_eq!(parties(&mut store,1),Vec::<u32>::new());
        store.push(record(300,3,4,CPhase::Open));
        assert_eq!(parties(&mut store,4),vec![3]);
        store.validate_open_index().unwrap();
        let mut restored:CommitmentStore=postcard::from_bytes(&postcard::to_allocvec(&store).unwrap()).unwrap();
        assert_eq!(parties(&mut restored,5),vec![0,2]);assert_eq!(parties(&mut restored,3),vec![4]);
        restored.validate_open_index().unwrap();
    }

    #[test]
    fn a_page_sealed_around_what_it_waits_on_reads_and_changes_as_a_flat_history() {
        let mut flat:Vec<Commitment>=Vec::new();let mut store=CommitmentStore::default();
        // A small congruential sequence: which record is touched, and how, repeats from run to run.
        let mut state=1u32;let mut next=|bound:u32|{state=state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);(state>>8)%bound};
        let settle=[CPhase::Refused,CPhase::Expired,CPhase::Closed];
        for raw in 0..1500u32 {
            // One in forty lasts; the second page has more of them than it may be sealed around.
            let lasts=raw%40==7||(256..512).contains(&raw)&&raw%9==0;
            let commitment=Commitment {
                id:CommitmentId(raw),created:SimTime(raw),created_by:PlayerId(next(9)),recipient:PlayerId(9),proposal:Proposal::Friend,
                window:Window {start:SimTime(0),end:SimTime(raw)},location:None,obligations:Vec::new(),
                phase:if lasts {CPhase::Open} else {settle[next(3) as usize].clone()},via:None,receipt:Some(EventId(raw)),
            };
            flat.push(commitment.clone());store.push(commitment);
            if raw%5==0 {
                let at=next(raw+1) as usize;
                if !settled(&flat[at]) {
                    let phase=if next(4)==0 {CPhase::Closed} else {CPhase::Proposed};let location=Some(LocationId(u16::try_from(next(50)).unwrap()));
                    for record in [&mut flat[at],store.get_mut(at).expect("one not settled can change")] {record.phase=phase.clone();record.location=location;}
                }
            }
            if raw%37==0 {
                store.seal_terminal();
                assert!(store.iter().map(|record|record.to_owned_record()).eq(flat.iter().cloned()),"after {raw}");
                assert!(store.open().eq(flat.iter().filter(|commitment|commitment.phase==CPhase::Open)));
                for (index,commitment) in flat.iter().enumerate() {assert_eq!(store.is_pending(index),Some(matches!(commitment.phase,CPhase::Proposed|CPhase::Open)));}
                store.validate_open_index().unwrap();
            }
        }
        store.seal_all_terminal();
        assert!(matches!(store.pages[0],CommitmentPage::Sealed(_)));assert!(matches!(store.pages[1],CommitmentPage::Live(_)),"too much of it lasts");
        let late=CommitmentId(1500);let mut more=flat[0].clone();more.id=late;flat.push(more.clone());store.push(more);
        assert_eq!(postcard::to_allocvec(&store).unwrap(),postcard::to_allocvec(&flat).unwrap());
        for (index,commitment) in flat.iter_mut().enumerate() {if !settled(commitment) {commitment.phase=CPhase::Closed;store.get_mut(index).unwrap().phase=CPhase::Closed;}}
        store.seal_all_terminal();
        assert!(store.pages.iter().all(|page|page.resident().is_empty()));
        assert!(store.iter().map(|record|record.to_owned_record()).eq(flat.iter().cloned()));
    }

    #[test]
    fn open_commitments_exclude_terminal_history_across_sealing_and_restore() {
        let mut store:CommitmentStore=(0..258).map(|raw|Commitment {
            id:CommitmentId(raw),created:SimTime(raw),created_by:PlayerId(0),recipient:PlayerId(1),
            proposal:Proposal::RaidSignup {boss:BossId(0)},window:Window {start:SimTime(1000),end:SimTime(1100)},
            location:Some(LocationId(0)),obligations:Vec::new(),
            phase:match raw%3 {0=>CPhase::Closed,1=>CPhase::Expired,_=>CPhase::Refused},
            via:None,receipt:Some(EventId(raw)),
        }).collect();
        store.get_mut(256).unwrap().phase=CPhase::Open;
        store.get_mut(257).unwrap().phase=CPhase::Proposed;
        let check=|store:&CommitmentStore,expected:&[CommitmentId]| {
            assert_eq!(store.open().map(|commitment|commitment.id).collect::<Vec<_>>(),expected);
            for index in 0..store.len() {assert_eq!(store.is_open(index),Some(expected.contains(&CommitmentId(u32::try_from(index).unwrap()))));}
            assert_eq!(store.is_open(store.len()),None);
        };
        check(&store,&[CommitmentId(256)]);
        store.seal_all_terminal();
        check(&store,&[CommitmentId(256)]);
        let restored:CommitmentStore=postcard::from_bytes(&postcard::to_allocvec(&store).unwrap()).unwrap();
        check(&restored,&[CommitmentId(256)]);
        store.get_mut(256).unwrap().phase=CPhase::Closed;
        store.get_mut(257).unwrap().phase=CPhase::Open;
        check(&store,&[CommitmentId(257)]);
        store.get_mut(257).unwrap().phase=CPhase::Closed;
        store.seal_all_terminal();
        check(&store,&[]);
    }

    fn fixture()->World {
        let mut c=crate::tests::empty_content("social-tests");
        c.skills.push(SkillDef {id:SkillId(0),name:"combat".into()});
        c.population.gender_weights=vec![(a2_base::Gender::Man,1),(a2_base::Gender::Woman,1)];c.population.count=3;c.population.wallet=300;c.names=vec!["One".into(),"Two".into(),"Three".into()];c.give_blank_background();
        c.tuning.conflicting_evidence_divisor=2;c.tuning.misinformation_trust_divisor=5;c.tuning.hp_base=100;c.tuning.xp_first_level=100;c.tuning.xp_growth=1150;c.tuning.encounter_xp=100;c.tuning.belief_limit=256;c.tuning.relationship_limit=64;c.tuning.max_episode_minutes=240;c.tuning.confidence_tell=600;c.tuning.hop_decay=900;c.tuning.gossip_facts=3;
        for raw in 0..2 {c.locations.push(LocationDef {id:LocationId(raw),name:format!("Town {raw}"),kind:LocationKind::Town,safe:true,level_min:1,level_max:1,hidden:false,difficulty:0,inn_price:0,encounter_table:None,encounters_per_hour:0,spawn_pool:0,respawn_per_hour:0,tavern_sessions:vec![(0,60)],monument:false});}
        for (raw,kind) in [(0,ItemKind::Weapon),(1,ItemKind::Material)] {c.items.push(ItemKindDef {id:ItemKindId(raw),name:format!("Item {raw}"),kind,rarity:a2_content::ItemRarity::Common,attack:1,defense:0,per_plus:1,max_plus:8,durability:100,heal:0,buy_price:1,sell_price:1, weapon_type: None, armor_slot:if kind==a2_content::ItemKind::Armor {Some(a2_base::ArmorSlot::Torso)}else{None}});}
        for (raw,name,args,value,truth) in [(0,"zone-danger",vec![FactType::Location],FactType::Level,Some("zone-danger")),(1,"reputation",vec![FactType::Player,FactType::Aspect],FactType::Opinion,None),(2,"raid-meeting",vec![FactType::Boss,FactType::Player],FactType::Time,Some("raid-meeting")),(3,"raid-meeting-location",vec![FactType::Boss,FactType::Player],FactType::Location,Some("raid-meeting-location"))] {c.facts.push(FactKindDef {id:FactKindId(raw),name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:truth.map(str::to_owned),track:true,floor:1,cap:256});}
        for (raw,name,trust,memory) in [(0,"misinformed-me",0,true),(1,"commitment-kept",40,true),(2,"commitment-broken",-150,true),(3,"withdrew-in-advance",-50,false),(4,"conversation",0,false),(5,"fair-trade",20,false),(6,"refused-my-proposal",0,false)] {c.rel_rules.push(RelRuleDef {id:RelRuleId(raw),name:name.into(),trust,affinity:0,respect:0,familiarity:10,memory});c.memory_kinds.push(MemoryKindDef {id:MemoryKindId(raw),name:name.into()});}
        for (raw,name) in ["misinformed","commitment-proposed","commitment-kept","commitment-broken","commitment-withdrawn","commitment-void","commitment-refused","fair-trade","friend-added","party-formed","party-left","raid-announced","raid-formed","conversation","fact-sold","guide-sold","item-transferred","fact-learned","raid-left","death","hunt-episode"].iter().enumerate() {c.chronicle_kinds.push(ChronicleKindDef {id:ChronicleKindId(raw as u16),name:(*name).into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});}
        c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"trust-factor".into(),curve:Curve::new(&[(-1000,0),(0,600),(1000,1000)]).unwrap()});
        c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"friendship-eligibility".into(),curve:Curve::new(&[(0,0),(299,0),(300,1000),(1000,1000)]).unwrap()});
        c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"proposal-commercial-by-greed".into(),curve:Curve::new(&[(0,0),(1000,1000)]).unwrap()});
        c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:"proposal-exchange-surplus".into(),curve:Curve::new(&[(-1000,-1000),(0,0),(1000,1000)]).unwrap()});
        for (name,points) in [("gossip-worth-by-price",vec![(0,0),(40,2000),(120,6000)]),("gossip-stake-by-relevance",vec![(0,0),(1000,2000)])] {c.curves.push(CurveDef {id:CurveId(u16::try_from(c.curves.len()).unwrap()),name:name.into(),curve:Curve::new(&points).unwrap()});}
        c.commitment_kinds.push(CommitmentKindDef {name:"raid-sign-up".into(),grace_minutes:30});
        c.bosses.push(BossDef {id:BossId(0),name:"Boss".into(),location:LocationId(1),phases:Vec::new(),sentinel:MonsterId(0),reward:ItemKindId(0),recommended_power:10,xp:0,col:0,field:false,raid_min_level:0,raid_min_size:2});
        let mut world=World::new(&c,&a2_battle::BattlePack::default(),1);world.queue.clear();world
    }

    #[test]
    fn restored_raid_obligations_allow_every_signer_and_reject_more_than_the_roster() {
        let mut content=fixture().content.as_ref().clone();
        content.bosses[0].phases.push(BossPhaseDef {below_hp:Permille::ONE,pattern:PatternId(0),hp:10});
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.queue.clear();
        world.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
        for raw in 1..world.players.len() {
            world.propose(PlayerId(u32::try_from(raw).unwrap()),PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();
            reply_latest(&mut world,PlayerId(0));
        }
        assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.len(),world.players.len());
        let content=world.content.clone();let battle=world.battle.clone();
        World::restore(&content,&battle,&world.snapshot()).unwrap();
        let duplicate=world.standing.commitments.get(0).expect("commitment ID is valid").obligations[0].clone();
        world.standing.commitments.get_mut(0).expect("commitment remains mutable").obligations.push(duplicate);
        assert!(World::restore(&content,&battle,&world.snapshot()).unwrap_err().contains("raid signup obligations exceed"));
        assert!(World::restore_decoded(&content,&battle,world).unwrap_err().contains("raid signup obligations exceed"));
    }

    #[test]
    fn replacement_raid_signers_retain_every_historical_participant_in_receipts() {
        let mut content=fixture().content.as_ref().clone();
        content.population.count=51;content.names=(0..51).map(|id|format!("Player {id}")).collect();
        let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.queue.clear();
        world.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
        for raw in 1..51 {
            let signer=PlayerId(raw);
            world.propose(signer,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();
            reply_latest(&mut world,PlayerId(0));
            world.withdraw(signer,CommitmentId(0)).unwrap();
        }
        assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.len(),51);
        let receipt=world.chronicle.last().unwrap();
        assert_eq!(world.content.chronicle_kinds[receipt.kind.index()].name,"commitment-withdrawn");
        assert_eq!(receipt.actors,std::iter::once(PlayerId(50)).chain((0..50).map(PlayerId)).collect::<Vec<_>>());
        world.validate_invariants().unwrap();
        let restored=World::restore(&world.content,&world.battle,&world.snapshot()).unwrap();
        assert_eq!(restored.chronicle.last().unwrap(),receipt);
    }

    fn native_fixture()->World {
        let mut content=fixture().content.as_ref().clone();
        for name in ["policy-potion-by-boldness","policy-retreat-by-boldness","policy-talk-by-sociability","policy-share-by-greed"] {
            content.curves.push(CurveDef {id:CurveId(content.curves.len() as u16),name:name.into(),curve:Curve::new(&[(0,0),(1000,0)]).unwrap()});
        }
        content.resolve_runtime().unwrap();let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.queue.clear();world
    }

    #[test]
    fn a_raid_call_is_made_from_where_it_musters() {
        let mut w=fixture();
        w.players[0].body.location=LocationId(1);
        assert_eq!(w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()),Err(Failure::NotAllowedHere),"a caller away from the muster town cannot lead the call");
        w.players[0].body.location=LocationId(0);
        assert!(w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).is_ok());
    }

    #[test]
    fn concurrent_true_raid_calls_retain_each_organizers_facts_without_conflict() {
        let mut world=fixture();let listener=PlayerId(2);let boss=BossId(0);
        for (caller,start) in [(PlayerId(0),60),(PlayerId(1),120)] {
            world.announce_raid(caller,boss,LocationId(0),Window {start:SimTime(start),end:SimTime(start+30)}).unwrap();
            let facts=world.players[caller.index()].beliefs.iter().filter(|belief|matches!(belief.key.kind,FactKindId(2)|FactKindId(3))).map(|belief|a2_protocol::Assertion {cite_source:true,fact:belief.key.into(),value:None}).collect();
            let report=world.apply(caller,a2_protocol::Turn {acts:vec![a2_protocol::Act::Tell {to:listener,facts,incidents:Vec::new(),via:None}],action:Action::Wait {minutes:1}});assert!(report.act_failures.is_empty());
        }
        let calls:Vec<_>=world.players[listener.index()].beliefs.iter().filter(|belief|matches!(belief.key.kind,FactKindId(2)|FactKindId(3))).collect();
        assert_eq!(calls.len(),4,"the listener retains both complete calls");
        for caller in [PlayerId(0),PlayerId(1)] {
            for kind in [FactKindId(2),FactKindId(3)] {
                let key=FactKey {kind,a:0,b:caller.0};let held=world.knowledge_of(listener,&key).unwrap();
                assert_eq!(held.confidence,Permille::new(540));assert!(!held.contested);assert_eq!(world.truth(&key),Some(held.value));
            }
        }
        world.validate_invariants().unwrap();
    }

    #[test]
    fn renewed_raid_notice_replaces_previous_direct_owner_claims_at_current_trust() {
        for (trust,confidence) in [(0,540),(-500,270)] {
            let mut world=fixture();let caller=PlayerId(0);let listener=PlayerId(2);
            let edge=world.ensure_relationship(listener,caller).unwrap();world.players[listener.index()].relations[edge].trust=Signed::new(trust);
            world.announce_raid(caller,BossId(0),LocationId(0),Window {start:SimTime(60),end:SimTime(90)}).unwrap();
            let previous:Vec<_>=world.players[caller.index()].beliefs.iter().filter(|held|matches!(held.key.kind,FactKindId(2)|FactKindId(3))).cloned().collect();
            world.time=SimTime(1);
            for _ in 0..12 {for held in &previous {world.tell_fact(caller,listener,held.clone());}}
            assert!(world.players[listener.index()].beliefs.iter().filter(|held|matches!(held.key.kind,FactKindId(2)|FactKindId(3))).all(|held|i32::from(held.confidence.get())==confidence));
            world.time=SimTime(100);world.deadline(CommitmentId(0));
            world.players[caller.index()].body.location=LocationId(1);
            world.announce_raid(caller,BossId(0),LocationId(1),Window {start:SimTime(160),end:SimTime(190)}).unwrap();
            let current:Vec<_>=world.players[caller.index()].beliefs.iter().filter(|held|matches!(held.key.kind,FactKindId(2)|FactKindId(3))).cloned().collect();
            let misinformation=world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="misinformed").count();
            for held in current {world.tell_fact(caller,listener,held);}
            for (kind,value) in [(FactKindId(2),160),(FactKindId(3),1)] {
                let held=world.knowledge_of(listener,&FactKey {kind,a:0,b:caller.0}).unwrap();
                assert_eq!(held.value,value,"a successor call replaces the owner's previous appointment");
                assert_eq!(held.confidence,Permille::new(confidence),"previous agreement cannot lend confidence to a different appointment");
                assert_eq!(held.source,Source::Told(caller));assert_eq!(held.hops,1);assert_eq!(held.learned,world.time);
            }
            assert_eq!(i32::from(world.players[listener.index()].relations[edge].trust.get()),trust);
            assert_eq!(world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="misinformed").count(),misinformation);
            assert!(world.players[listener.index()].standing.commitments.is_empty());assert!(world.players[listener.index()].raid.is_none());
        }
    }

    #[test]
    fn renewed_raid_notice_below_retention_floor_preserves_the_previous_claim() {
        let mut world=fixture();let caller=PlayerId(0);let listener=PlayerId(2);
        let edge=world.ensure_relationship(listener,caller).unwrap();world.players[listener.index()].relations[edge].trust=Signed::new(-900);
        world.time=SimTime(1);
        for (kind,value) in [(FactKindId(2),60),(FactKindId(3),0)] {
            std::sync::Arc::make_mut(&mut world.content).facts[kind.index()].floor=100;
            world.learn(listener,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:0,b:caller.0},value,confidence:Permille::new(900),source:Source::Told(caller),hops:1,learned:SimTime(1),contested:false});
        }
        let previous=world.players[listener.index()].beliefs.clone();let propagated=world.propagation.len();let events=world.chronicle.len();
        world.time=SimTime(100);
        for (kind,value) in [(FactKindId(2),160),(FactKindId(3),1)] {
            world.tell_fact(caller,listener,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:0,b:caller.0},value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});
        }
        assert_eq!(world.players[listener.index()].beliefs,previous);assert_eq!(world.propagation.len(),propagated);assert_eq!(world.chronicle.len(),events);
    }

    #[test]
    fn raid_notice_revision_requires_direct_claims_from_the_same_keyed_owner() {
        for kind in [FactKindId(2),FactKindId(3)] {
            for (old_source,old_hops,source,hops,owner,learned) in [
                (Source::Told(PlayerId(0)),1,Source::Told(PlayerId(1)),1,0,20),
                (Source::Told(PlayerId(0)),1,Source::Told(PlayerId(0)),2,0,20),
                (Source::Told(PlayerId(1)),1,Source::Told(PlayerId(0)),1,0,20),
                (Source::Told(PlayerId(0)),2,Source::Told(PlayerId(0)),1,0,20),
                (Source::Book(ItemId(0)),1,Source::Told(PlayerId(0)),1,0,20),
                (Source::Told(PlayerId(0)),1,Source::Told(PlayerId(0)),1,1,20),
                (Source::Told(PlayerId(0)),1,Source::Told(PlayerId(0)),1,0,1),
            ] {
                let mut world=fixture();let listener=PlayerId(2);let key=FactKey {kind,a:0,b:owner};world.time=SimTime(20);
                world.learn(listener,Belief {learned_event:None,evidence:Default::default(),key,value:0,confidence:Permille::new(900),source:old_source,hops:old_hops,learned:SimTime(10),contested:false});
                world.learn(listener,Belief {learned_event:None,evidence:Default::default(),key,value:1,confidence:Permille::new(300),source,hops,learned:SimTime(learned),contested:false});
                let held=world.knowledge_of(listener,&key).unwrap();assert_eq!(held.value,0);assert_eq!(held.confidence,Permille::new(750));assert!(held.contested);
            }
            let mut world=fixture();let listener=PlayerId(2);let key=FactKey {kind,a:0,b:0};world.time=SimTime(20);
            world.learn(listener,Belief {learned_event:None,evidence:Default::default(),key,value:0,confidence:Permille::new(900),source:Source::Observed,hops:0,learned:SimTime(10),contested:false});
            world.learn(listener,Belief {learned_event:None,evidence:Default::default(),key,value:1,confidence:Permille::new(300),source:Source::Told(PlayerId(0)),hops:1,learned:world.time,contested:false});
            let held=world.knowledge_of(listener,&key).unwrap();assert_eq!(held.value,1);assert_eq!(held.confidence,Permille::new(300));assert_eq!(held.source,Source::Told(PlayerId(0)));assert!(!held.contested);
        }
    }

    #[test]
    fn raid_notice_revision_in_the_same_minute_follows_withdraw_announce_tell_order() {
        let mut world=fixture();let caller=PlayerId(0);let listener=PlayerId(2);let key=FactKey {kind:FactKindId(2),a:0,b:caller.0};
        world.announce_raid(caller,BossId(0),LocationId(0),Window {start:SimTime(60),end:SimTime(90)}).unwrap();
        world.tell_fact(caller,listener,world.knowledge_of(caller,&key).unwrap());
        let report=world.apply(caller,a2_protocol::Turn {acts:vec![
            a2_protocol::Act::Withdraw {commitment:CommitmentId(0)},
            a2_protocol::Act::AnnounceRaid {boss:BossId(0),at:LocationId(0),window:Window {start:SimTime(120),end:SimTime(150)}},
            a2_protocol::Act::Tell {to:listener,facts:vec![a2_protocol::Assertion {cite_source:true,fact:key.into(),value:None}],incidents:Vec::new(),via:None}],action:Action::Wait {minutes:1}});
        assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        let held=world.knowledge_of(listener,&key).unwrap();assert_eq!(held.value,120);assert_eq!(held.confidence,Permille::new(540));assert_eq!(held.learned,SimTime::ZERO);
    }

    #[test]
    fn observed_raid_notice_contradictions_still_blame_the_previous_direct_teller() {
        for kind in [FactKindId(2),FactKindId(3)] {
            let mut world=fixture();let listener=PlayerId(2);let caller=PlayerId(0);let key=FactKey {kind,a:0,b:caller.0};
            world.learn(listener,Belief {learned_event:None,evidence:Default::default(),key,value:0,confidence:Permille::new(800),source:Source::Told(caller),hops:1,learned:SimTime::ZERO,contested:false});
            world.time=SimTime(1);world.learn(listener,Belief {learned_event:None,evidence:Default::default(),key,value:1,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});
            let held=world.knowledge_of(listener,&key).unwrap();assert_eq!(held.value,1);assert_eq!(held.confidence,Permille::ONE);assert_eq!(held.source,Source::Observed);assert!(held.contested);
            assert_eq!(world.players[listener.index()].relations.iter().find(|edge|edge.to==caller).unwrap().reliability[0],-160);
            assert_eq!(world.chronicle.iter().filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="misinformed").count(),1);
        }
    }

    #[test]
    fn an_announcement_can_tell_its_new_facts_in_the_same_turn() {
        let mut world=fixture();let caller=PlayerId(0);let recruit=PlayerId(1);let boss=BossId(0);
        let meeting=FactKey {kind:FactKindId(2),a:0,b:0};let organizer=FactKey {kind:FactKindId(3),a:0,b:0};
        assert!(world.knowledge_of(caller,&meeting).is_none());
        let report=world.apply(caller,a2_protocol::Turn {acts:vec![
            a2_protocol::Act::AnnounceRaid {boss,at:LocationId(0),window:Window {start:SimTime(60),end:SimTime(90)}},
            a2_protocol::Act::Tell {to:recruit,facts:vec![a2_protocol::Assertion {cite_source:true,fact:meeting.into(),value:None},a2_protocol::Assertion {cite_source:true,fact:organizer.into(),value:None}],incidents:Vec::new(),via:None}],
            action:Action::Wait {minutes:30}});
        assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        for (key,value) in [(meeting,60),(organizer,0)] {let held=world.knowledge_of(recruit,&key).expect("the recruit hears the newly established call");assert_eq!(held.value,value);assert_eq!(held.source,Source::Told(caller));}
        world.validate_invariants().unwrap();
    }

    #[test]
    fn a_refused_signup_records_the_applicant_without_closing_the_call() {
        let mut world=fixture();let caller=PlayerId(0);let applicant=PlayerId(1);let other=PlayerId(2);let boss=BossId(0);
        std::sync::Arc::make_mut(&mut world.content).rel_rules.iter_mut().find(|rule|rule.name=="refused-my-proposal").unwrap().memory=true;
        world.announce_raid(caller,boss,LocationId(0),Window {start:SimTime(60),end:SimTime(90)}).unwrap();
        world.propose(applicant,caller,Proposal::RaidSignup {boss},None).unwrap();
        let message=*world.players[caller.index()].standing.inbox.last().unwrap();world.reply(caller,message,false).unwrap();
        let refused=world.chronicle.iter().find(|event|world.content.chronicle_kinds[event.kind.index()].name=="commitment-refused").expect("the applicant receives a refusal receipt");
        assert_eq!(refused.actors,vec![caller,applicant]);assert_eq!(refused.commitment,Some(CommitmentId(0)));
        let edge=world.players[applicant.index()].relations.iter().find(|edge|edge.to==caller).unwrap();
        assert!(edge.memories.iter().any(|memory|memory.event==refused.id&&memory.commitment==Some(CommitmentId(0))));
        assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Open);assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.len(),1);
        assert!(world.players[applicant.index()].standing.commitments.is_empty());
        world.propose(other,caller,Proposal::RaidSignup {boss},None).unwrap();reply_latest(&mut world,caller);
        assert_eq!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.len(),2);world.validate_invariants().unwrap();
    }

    #[test]
    fn a_refused_signup_cannot_request_the_same_call_again() {
        let mut world=fixture();
        world.queue.clear();
        let caller=PlayerId(0);let applicant=PlayerId(1);let boss=BossId(0);
        world.announce_raid(caller,boss,LocationId(0),Window {start:SimTime(60),end:SimTime(90)}).unwrap();
        world.propose(applicant,caller,Proposal::RaidSignup {boss},None).unwrap();
        let message=*world.players[caller.index()].standing.inbox.last().unwrap();
        world.reply(caller,message,false).unwrap();
        let messages=world.standing.messages.len();let queued=world.queue.len();
        assert_eq!(world.propose(applicant,caller,Proposal::RaidSignup {boss},None),Err(Failure::InvalidParams));
        assert_eq!(world.standing.messages.len(),messages);
        assert_eq!(world.queue.len(),queued);
        world.time=SimTime(100);
        world.deadline(CommitmentId(0));
        world.announce_raid(caller,boss,LocationId(0),Window {start:SimTime(160),end:SimTime(190)}).unwrap();
        assert_eq!(world.propose(applicant,caller,Proposal::RaidSignup {boss},None),Ok(()));
    }
    fn belief(value:i32,confidence:i32,source:Source)->Belief {Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind:FactKindId(0),a:0,b:0},value,confidence:Permille::new(confidence),source,hops:1,learned:SimTime::ZERO,contested:false}}
    fn window()->Window {Window {start:SimTime(10),end:SimTime(100)}}
    fn reply_latest(w:&mut World,to:PlayerId) {let msg=*w.players[to.index()].standing.inbox.last().unwrap();w.reply(to,msg,true).unwrap();}

    #[test]
    fn shared_proposal_boundary_rejects_either_full_participant_atomically() {
        for blocked in [PlayerId(0),PlayerId(1)] {
            let mut world=fixture();let proposal=Proposal::Meet {at:LocationId(0),window:window()};
            for _ in 0..8 {world.propose(blocked,PlayerId(2),proposal.clone(),None).unwrap();}
            let held=world.players[blocked.index()].standing.commitments.clone();assert_eq!(held.len(),8);
            assert!(held.iter().all(|id|world.standing.commitments.get(id.index()).expect("commitment ID is valid").phase==CPhase::Proposed));
            let before=world.snapshot();let obligations=vec![obligation(PlayerId(0),Duty::BePresent),obligation(PlayerId(1),Duty::BePresent)];
            assert_eq!(world.commit_proposal(PlayerId(0),PlayerId(1),proposal,(window(),Some(LocationId(0)),obligations),None),Err(Failure::InvalidParams));
            assert_eq!(world.players[blocked.index()].standing.commitments,held);assert_eq!(world.snapshot(),before);world.validate_invariants().unwrap();
        }
    }

    fn known_help_recipient()->(World,LocationId,Window,FactKey) {
        static CONTENT:std::sync::OnceLock<Content>=std::sync::OnceLock::new();
        let mut content=CONTENT.get_or_init(||a2_cardinal::compile(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")).unwrap()).clone();
        content.population.count=3;content.population.cast=false;content.population.friend_count=0;
        let mut world=World::new(&content,crate::combat::tests::battle_pack(),751);world.queue.clear();
        let at=world.content.locations.iter().find(|location|location.kind==LocationKind::Town).unwrap().id;
        for person in &mut world.players {person.body.location=at;person.activity=None;person.beliefs.clear();person.sheet.traits.clear();person.nerve.stress=0;}
        let deed=world.content.deeds.iter().find(|deed|deed.name=="boss-last-attack").unwrap().id;
        let key=FactKey {kind:world.content.runtime.fact(FactName::Deed).unwrap(),a:1,b:u32::from(deed.0)};
        world.learn(PlayerId(0),Belief {learned_event:None,evidence:Default::default(),key,value:2,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:world.time,contested:false});world.sync_fame_fixture();
        assert!(world.fame(PlayerId(1))>=u64::from(world.content.renown.cost_threshold));
        let window=Window {start:world.time.plus_minutes(1),end:world.time.plus_minutes(60)};(world,at,window,key)
    }

    #[test]
    fn ordinary_invitation_and_negotiation_refusals_do_not_claim_refused_help_or_strain() {
        let (base,at,window,fact)=known_help_recipient();
        for proposal in [Proposal::PartyInvite,Proposal::Meet {at,window:window.clone()},Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:1}]},want:Bundle {goods:vec![Good::Col {amount:1}]},at,window:window.clone()},Proposal::Bribe {amount:1,purpose:a2_protocol::BribePurpose::Silence {fact:fact.into()},at,window:window.clone()}] {
            let mut world=base.clone();let label=format!("{proposal:?}");world.propose(PlayerId(0),PlayerId(1),proposal,None).unwrap();
            let message=*world.players[1].standing.inbox.last().unwrap();let before=world.players[1].nerve.stress;world.reply(PlayerId(1),message,false).unwrap();
            let refusal=world.content.renown.refusal_deed.unwrap();assert_eq!(world.players[1].nerve.stress,before,"{label}");assert_eq!(world.players[1].renown.deeds.get(refusal.index()).copied().unwrap_or(0),0,"{label}");
            assert!(!world.players.iter().any(|person|person.beliefs.iter().any(|belief|belief.key==FactKey {kind:fact.kind,a:1,b:u32::from(refusal.0)})),"{label}");
            assert!(world.chronicle.iter().any(|event|world.content.chronicle_kinds[event.kind.index()].name=="commitment-refused"&&event.actors==vec![PlayerId(1),PlayerId(0)]),"{label}");
            assert!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.status==OStatus::Void),"{label}");
            assert!(world.players[0].relations.iter().any(|tie|tie.to==PlayerId(1)),"{label}");
        }
    }

    #[test]
    fn known_commission_and_escort_refusals_still_cost_name_and_strain() {
        let (base,at,window,_)=known_help_recipient();
        let recipe=base.content.recipes.iter().find(|recipe|recipe.batch_days==0&&matches!(base.content.output(recipe),Some(a2_content::making::Output::Graded(_)))).unwrap().id;
        for proposal in [Proposal::Commission {recipe,item:None,materials:Bundle {goods:Vec::new()},payment:Bundle {goods:Vec::new()},at,window:window.clone()},Proposal::Escort {to:at,payment:Bundle {goods:Vec::new()},window:window.clone()}] {
            let mut world=base.clone();world.propose(PlayerId(0),PlayerId(1),proposal,None).unwrap();let message=*world.players[1].standing.inbox.last().unwrap();let before=world.players[1].nerve.stress;
            world.reply(PlayerId(1),message,false).unwrap();assert!(world.players[1].nerve.stress>before);let deed=world.content.renown.refusal_deed.unwrap();assert_eq!(world.players[1].renown.deeds[deed.index()],1);
        }
    }

    #[test]
    fn a_known_accepted_meeting_failure_still_costs_name_and_strain() {
        let (mut world,at,window,_)=known_help_recipient();world.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at,window:window.clone()},None).unwrap();reply_latest(&mut world,PlayerId(1));
        world.players[1].body.location=world.content.locations.iter().find(|location|location.id!=at).unwrap().id;world.time=window.end;let before=world.players[1].nerve.stress;world.deadline(CommitmentId(0));
        assert!(world.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().any(|obligation|obligation.who==PlayerId(1)&&matches!(obligation.status,OStatus::Broken(_))));assert!(world.players[1].nerve.stress>before);
        let deed=world.content.deeds.iter().find(|deed|deed.name=="broken-word").unwrap().id;assert!(world.players[1].renown.deeds[deed.index()]>0);
    }

    #[test]
    fn retained_learning_keeps_receipt_cause_order_with_repeated_inputs() {
        let mut w=fixture();w.players[0].beliefs.clear();
        let first=w.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));
        let second=w.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(2)},LocationId(0));
        let events=w.chronicle.len();let propagated=w.propagation.len();
        let incoming=belief(9,500,Source::Told(PlayerId(1)));
        w.learn_with_causes(PlayerId(0),incoming.clone(),&[second,first,second]);
        assert_eq!(w.players[0].beliefs,vec![Belief {learned_event:Some(w.chronicle.last().unwrap().id),..incoming}]);assert_eq!(w.propagation.len(),propagated+1);assert_eq!(w.chronicle.len(),events+1);
        let learned=w.chronicle.last().unwrap();
        assert_eq!(w.content.chronicle_kinds[learned.kind.index()].name,"fact-learned");
        assert_eq!(learned.fact,Some(FactKey {kind:FactKindId(0),a:0,b:0}));assert_eq!(learned.value,9);
        assert_eq!(learned.reasons,vec![second,first].into_iter().map(|event|Reason {reference:a2_protocol::ReasonRef::Event(event),weight:1000}).collect::<Vec<_>>());
    }
    #[test]
    fn reinforced_learning_records_causes_only_when_confidence_changes() {
        let mut w=fixture();w.players[0].beliefs.clear();w.learn(PlayerId(0),belief(1,500,Source::Observed));
        let cause=w.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));
        let events=w.chronicle.len();let propagated=w.propagation.len();
        w.learn_with_causes(PlayerId(0),belief(1,500,Source::Told(PlayerId(1))),&[cause]);
        assert_eq!(w.players[0].beliefs[0].confidence.get(),750);assert_eq!(w.players[0].beliefs[0].source,Source::Observed);
        assert_eq!(w.chronicle.len(),events+1);assert_eq!(w.propagation.len(),propagated+1);
        assert_eq!(w.chronicle.last().unwrap().reasons,vec![Reason {reference:a2_protocol::ReasonRef::Event(cause),weight:1000}]);
        w.learn_with_causes(PlayerId(0),belief(1,1000,Source::Observed),&[cause]);
        let events=w.chronicle.len();let propagated=w.propagation.len();
        w.time=SimTime(61);let mut observed=belief(1,1000,Source::Observed);observed.learned=w.time;
        w.learn_with_causes(PlayerId(0),observed,&[cause]);
        assert_eq!(w.players[0].beliefs[0].learned,w.time);assert_eq!(w.chronicle.len(),events);assert_eq!(w.propagation.len(),propagated);
    }
    #[test]
    fn a_belief_remembers_the_event_that_taught_it() {
        let mut w=fixture();w.players[0].beliefs.clear();
        let talk=|w:&mut World,partner|w.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(partner)},LocationId(0));
        let (first,second)=(talk(&mut w,1),talk(&mut w,2));
        let held=|w:&World,a:u32|w.players[0].beliefs.iter().find(|held|held.key.a==a).unwrap().learned_event;
        let at=|a:u32,value,confidence,source|{let mut told=belief(value,confidence,source);told.key.a=a;told};
        // A kind the chronicle follows names its recorded learning, which in turn names the telling.
        w.learn_with_causes(PlayerId(0),at(0,9,500,Source::Told(PlayerId(1))),&[second,first]);
        let learned=w.chronicle.last().unwrap().id;
        assert_eq!(w.content.chronicle_kinds[w.chronicle[learned.index()].kind.index()].name,"fact-learned");assert_eq!(held(&w,0),Some(learned));
        assert_eq!(World::restore(&w.content,&w.battle,&w.snapshot()).unwrap().players[0].beliefs,w.players[0].beliefs,"a saved world keeps it");
        // The same value from someone else makes it surer and is recorded, and the first learning stands.
        w.learn_with_causes(PlayerId(0),at(0,9,500,Source::Told(PlayerId(2))),&[first]);
        let surer=w.chronicle.last().unwrap().id;
        assert!(surer>learned);assert_eq!((w.players[0].beliefs[0].confidence.get(),held(&w,0)),(750,Some(learned)));
        // A delivery that loses to what is held is recorded as a doubt and leaves the learning where it was.
        w.learn_with_causes(PlayerId(0),at(0,4,100,Source::Told(PlayerId(2))),&[second]);
        assert!(w.chronicle.last().unwrap().id>surer);assert!(w.players[0].beliefs[0].contested);assert_eq!(held(&w,0),Some(learned));
        // A kind it does not follow names the first event the delivery was given, whatever came with the copy.
        std::sync::Arc::make_mut(&mut w.content).facts[0].track=false;let events=w.chronicle.len();
        let mut copied=at(1,9,500,Source::Told(PlayerId(1)));copied.learned_event=Some(learned);
        w.learn_with_causes(PlayerId(0),copied.clone(),&[second,first]);assert_eq!(held(&w,1),Some(second));
        w.learn_with_causes(PlayerId(0),Belief {key:FactKey {a:2,..copied.key},..copied},&[]);assert_eq!(held(&w,2),None,"plain delivery names no event");
        // The same value heard again teaches nothing; another value that wins is a new learning, and one that loses is none.
        w.learn_with_causes(PlayerId(0),at(1,9,500,Source::Told(PlayerId(2))),&[first]);assert_eq!(held(&w,1),Some(second));
        w.learn_with_causes(PlayerId(0),at(1,3,100,Source::Told(PlayerId(2))),&[first]);assert_eq!((w.players[0].beliefs[1].value,held(&w,1)),(9,Some(second)));
        w.learn_with_causes(PlayerId(0),at(1,3,1000,Source::Told(PlayerId(2))),&[first]);assert_eq!((w.players[0].beliefs[1].value,held(&w,1)),(3,Some(first)));
        assert_eq!(w.chronicle.len(),events,"an unfollowed kind records nothing");
        w.learn(PlayerId(0),at(1,5,1000,Source::Observed));assert_eq!((w.players[0].beliefs[1].value,held(&w,1)),(5,None),"what is seen for oneself names no event");
    }
    #[test]
    fn discarded_or_map_answered_learning_emits_no_receipt_or_propagation() {
        let mut w=fixture();w.players[0].beliefs.clear();
        let cause=w.record(Receipt::Conversation {speaker:PlayerId(0),partner:PlayerId(1)},LocationId(0));
        std::sync::Arc::make_mut(&mut w.content).facts[0].floor=100;
        let events=w.chronicle.len();let propagated=w.propagation.len();
        w.learn_with_causes(PlayerId(0),belief(9,99,Source::Told(PlayerId(1))),&[cause]);
        assert!(w.players[0].beliefs.is_empty());assert_eq!(w.chronicle.len(),events);assert_eq!(w.propagation.len(),propagated);
        w.learn(PlayerId(0),belief(1,1000,Source::Observed));std::sync::Arc::make_mut(&mut w.content).facts[0].cap=1;
        let retained=w.players[0].beliefs.clone();let events=w.chronicle.len();let propagated=w.propagation.len();
        let mut incoming=belief(9,100,Source::Told(PlayerId(1)));incoming.key.a=1;
        w.learn_with_causes(PlayerId(0),incoming,&[cause]);
        assert_eq!(w.players[0].beliefs,retained);assert_eq!(w.chronicle.len(),events);assert_eq!(w.propagation.len(),propagated);
        let kind=FactKindId(w.content.facts.len() as u16);let mut exists=w.content.facts[0].clone();exists.id=kind;exists.name="location-exists".into();exists.value=FactType::Bool;exists.truth=Some("location-exists".into());
        std::sync::Arc::make_mut(&mut w.content).facts.push(exists);std::sync::Arc::make_mut(&mut w.content).resolve_runtime().unwrap();w.players[0].map.show(LocationId(0));
        let mut incoming=belief(0,1000,Source::Told(PlayerId(1)));incoming.key.kind=kind;
        assert!(w.map_answers(PlayerId(0),&incoming.key));w.learn_with_causes(PlayerId(0),incoming,&[cause]);
        assert_eq!(w.players[0].beliefs,retained);assert_eq!(w.chronicle.len(),events);assert_eq!(w.propagation.len(),propagated);
    }

    #[test]
    fn authored_evidence_penalties_change_confidence_and_source_trust() {
        let mut w=fixture();std::sync::Arc::make_mut(&mut w.content).tuning.conflicting_evidence_divisor=4;std::sync::Arc::make_mut(&mut w.content).tuning.misinformation_trust_divisor=10;w.players[0].beliefs.clear();
        w.learn(PlayerId(0),belief(9,800,Source::Told(PlayerId(1))));w.learn(PlayerId(0),belief(1,400,Source::Told(PlayerId(2))));
        let held=w.players[0].beliefs.iter().find(|b|b.key.kind==FactKindId(0)).unwrap();assert_eq!(held.value,9);assert_eq!(held.confidence.get(),700);assert!(held.contested);
        w.learn(PlayerId(0),belief(1,1000,Source::Observed));
        let edge=w.players[0].relations.iter().find(|edge|edge.to==PlayerId(1)).unwrap();assert_eq!(edge.reliability[0],-70);assert_eq!(edge.memories.len(),1);
    }
    #[test]
    fn observed_contradiction_corrects_belief_and_blames_direct_source() {
        let mut w=fixture();w.players[0].beliefs.clear();w.learn(PlayerId(0),belief(9,800,Source::Told(PlayerId(1))));w.learn(PlayerId(0),belief(1,1000,Source::Observed));
        let held=w.players[0].beliefs.iter().find(|b|b.key.kind==FactKindId(0)).unwrap();assert_eq!(held.value,1);assert_eq!(held.source,Source::Observed);assert!(held.contested);
        let relation=w.players[0].relations.iter().find(|r|r.to==PlayerId(1)).unwrap();assert_eq!(relation.reliability[0],-160);assert_eq!(relation.memories.len(),1);assert!(w.propagation.iter().any(|p|p.learner==PlayerId(0)&&p.source()==Source::Told(PlayerId(1))));
    }
    #[test]
    fn correcting_mutually_sourced_reputations_commits_before_relationship_feedback() {
        let mut w=fixture();w.players[0].beliefs.clear();
        for (subject,teller,confidence) in [(PlayerId(1),PlayerId(2),800),(PlayerId(2),PlayerId(1),600)] {let mut heard=belief(900,confidence,Source::Told(teller));heard.key=FactKey {kind:FactKindId(1),a:subject.0,b:0};w.players[0].beliefs.push(heard);}
        let propagation=w.propagation.len();let mut observed=belief(0,1000,Source::Observed);observed.key=FactKey {kind:FactKindId(1),a:1,b:0};observed.hops=0;w.learn(PlayerId(0),observed);
        assert_eq!(w.players[0].beliefs.len(),2);for held in &w.players[0].beliefs {assert_eq!(held.source,Source::Observed);assert_eq!(held.value,0);assert!(held.contested);}
        for (teller,trust) in [(PlayerId(1),-120),(PlayerId(2),-160)] {let edge=w.players[0].relations.iter().find(|edge|edge.to==teller).unwrap();assert_eq!(edge.reliability[0],trust);assert_eq!(edge.memories.len(),1);}
        let misinformed=w.content.chronicle_kinds.iter().find(|kind|kind.name=="misinformed").unwrap().id;assert_eq!(w.chronicle.iter().filter(|event|event.kind==misinformed).count(),2);assert_eq!(w.propagation.len(),propagation+2);
    }
    #[test]
    fn repeated_agreement_combines_confidence_and_keeps_direct_source() {
        let mut w=fixture();w.players[0].beliefs.clear();w.learn(PlayerId(0),belief(1,500,Source::Observed));w.learn(PlayerId(0),belief(1,500,Source::Told(PlayerId(1))));
        assert_eq!(w.players[0].beliefs[0].confidence.get(),750);assert_eq!(w.players[0].beliefs[0].source,Source::Observed);
    }
    #[test]
    fn repeated_observation_refreshes_time_without_duplicate_propagation_or_losing_direct_source() {
        let mut w=fixture();w.players[0].beliefs.clear();w.learn(PlayerId(0),belief(1,1000,Source::Observed));let propagated=w.propagation.len();let events=w.chronicle.len();w.time=SimTime(61);let mut observed=belief(1,1000,Source::Observed);observed.learned=w.time;w.learn(PlayerId(0),observed);assert_eq!(w.players[0].beliefs[0].learned,SimTime(61));assert_eq!(w.propagation.len(),propagated);assert_eq!(w.chronicle.len(),events);
        w.time=SimTime(62);let mut told=belief(1,1000,Source::Told(PlayerId(1)));told.learned=w.time;w.learn(PlayerId(0),told);assert_eq!(w.players[0].beliefs[0].learned,SimTime(61));assert_eq!(w.players[0].beliefs[0].source,Source::Observed);assert_eq!(w.propagation.len(),propagated);
    }
    #[test]
    fn existing_belief_update_still_applies_floor_and_unpinned_overfull_kind_retention() {
        let mut w=fixture();w.players[0].beliefs.clear();std::sync::Arc::make_mut(&mut w.content).facts[0].floor=100;w.learn(PlayerId(0),belief(1,100,Source::Told(PlayerId(1))));w.learn(PlayerId(0),belief(2,100,Source::Told(PlayerId(2))));assert!(w.players[0].beliefs.is_empty());
        std::sync::Arc::make_mut(&mut w.content).facts[1].cap=1;for player in [PlayerId(1),PlayerId(2)] {w.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:player,familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});let mut known=belief(1,if player.0==1{100}else{1000},Source::Observed);known.key=FactKey {kind:FactKindId(1),a:player.0,b:0};w.learn(PlayerId(0),known);}assert_eq!(w.players[0].beliefs.len(),2);
        for relation in &mut w.players[0].relations {relation.friend=false;}let mut known=belief(1,100,Source::Observed);known.key=FactKey {kind:FactKindId(1),a:1,b:0};w.learn(PlayerId(0),known);assert_eq!(w.players[0].beliefs.len(),1);assert_eq!(w.players[0].beliefs[0].key.a,2);
    }
    #[test]
    fn full_belief_set_evicts_before_inserting_without_spare_capacity_growth() {
        let mut content=fixture().content.as_ref().clone();content.population.count=33;content.names=(0..33).map(|id|format!("Player {id}")).collect();content.tuning.belief_limit=128;
        let mut w=World::new(&content,&a2_battle::BattlePack::default(),1);w.players[0].beliefs=Vec::with_capacity(128).into();
        for key in 0..128 {let mut known=belief(1,1000,Source::Observed);known.key=FactKey {kind:FactKindId(1),a:key/4,b:key%4};w.learn(PlayerId(0),known);}
        let retained=w.players[0].beliefs.clone();let propagation=w.propagation.len();let events=w.chronicle.len();
        let mut weakest=belief(1,1,Source::Told(PlayerId(1)));weakest.key=FactKey {kind:FactKindId(1),a:32,b:0};w.learn(PlayerId(0),weakest);
        assert_eq!(w.players[0].beliefs,retained);assert_eq!(w.propagation.len(),propagation);assert_eq!(w.chronicle.len(),events);assert_eq!(w.players[0].beliefs.capacity(),128);
        for aspect in 0..4 {let mut incoming=belief(1,1000,Source::Observed);incoming.key=FactKey {kind:FactKindId(1),a:32,b:aspect};w.learn(PlayerId(0),incoming);
            let first=aspect+1;assert_eq!(w.players[0].beliefs.len(),128);assert_eq!(w.players[0].beliefs.capacity(),128);assert_eq!(w.players[0].beliefs.first().unwrap().key,FactKey {kind:FactKindId(1),a:first/4,b:first%4});
            assert_eq!(w.propagation.len(),propagation+usize::try_from(aspect+1).unwrap());assert_eq!(w.chronicle.len(),events+usize::try_from(aspect+1).unwrap());
        }
    }
    #[test]
    fn growing_beliefs_reserves_at_most_one_step_of_unused_records() {
        let mut beliefs=Vec::new();
        for raw in 0..129 {
            let mut held=belief(1,1000,Source::Observed);
            held.key=FactKey {kind:FactKindId(1),a:0,b:raw};
            let index=beliefs.len();
            insert_belief_with_growth(&mut beliefs,index,held);
            assert!(beliefs.capacity()-beliefs.len()<BELIEF_ALLOCATION_STEP);
        }
        assert_eq!(beliefs.len(),129);
        assert_eq!(beliefs.capacity(),160);
    }
    #[test]
    fn a_newcomer_to_a_full_memory_lands_in_key_order_on_either_side_of_the_evicted_belief() {
        // The weakest of four is the third; a newcomer may sort before it, onto its place or after it.
        for (newcomer,expected) in [(0,[0,1,3,7]),(4,[1,3,4,7]),(6,[1,3,6,7]),(9,[1,3,7,9])] {
            let mut w=fixture();std::sync::Arc::make_mut(&mut w.content).tuning.belief_limit=4;std::sync::Arc::make_mut(&mut w.content).facts[1].cap=10;
            w.players[0].beliefs=[(1,1000),(3,1000),(5,100),(7,1000)].into_iter().map(|(a,confidence)|{let mut held=belief(1,confidence,Source::Observed);held.key=FactKey {kind:FactKindId(1),a,b:0};held}).collect();
            let mut incoming=belief(1,1000,Source::Observed);incoming.key=FactKey {kind:FactKindId(1),a:newcomer,b:0};w.learn(PlayerId(0),incoming);
            assert_eq!(w.players[0].beliefs.iter().map(|held|held.key.a).collect::<Vec<_>>(),expected,"newcomer {newcomer}");
        }
    }
    #[test]
    fn a_newcomer_to_a_full_kind_lands_in_key_order_on_either_side_of_the_evicted_belief() {
        // The weakest of the kind's four is the third; other kinds' beliefs sit on both sides.
        for (newcomer,expected) in [(0,[0,1,3,7]),(4,[1,3,4,7]),(6,[1,3,6,7]),(9,[1,3,7,9])] {
            let mut w=fixture();std::sync::Arc::make_mut(&mut w.content).facts[1].cap=4;
            let held=|kind:u16,a:u32,confidence:i32|{let mut held=belief(1,confidence,Source::Observed);held.key=FactKey {kind:FactKindId(kind),a,b:0};held};
            w.players[0].beliefs=std::iter::once(held(0,0,1000)).chain([(1,1000),(3,1000),(5,100),(7,1000)].map(|(a,confidence)|held(1,a,confidence))).chain([held(2,0,1000)]).collect();
            w.learn(PlayerId(0),held(1,newcomer,1000));
            let kept:Vec<_>=w.players[0].beliefs.iter().map(|held|(held.key.kind.0,held.key.a)).collect();
            assert_eq!(kept,std::iter::once((0,0)).chain(expected.map(|a|(1,a))).chain([(2,0)]).collect::<Vec<_>>(),"newcomer {newcomer}");
        }
    }
    #[test]
    fn kind_eviction_preserves_surrounding_kinds_pins_and_friends_after_multiple_removals() {
        for confidence in [50,300] {
            let mut w=fixture();std::sync::Arc::make_mut(&mut w.content).facts[1].cap=3;
            let known=|kind,a,b,confidence|Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind:FactKindId(kind),a,b},value:1,confidence:Permille::new(confidence),source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false};
            let before=known(0,0,0,1);let after=known(2,0,0,1);
            w.players[0].beliefs=vec![before.clone(),known(1,0,0,1),known(1,0,1,100),known(1,1,0,1),known(1,2,0,100),known(1,2,1,200),after.clone()].into();
            w.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
            w.players[0].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:a2_base::FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:[a2_protocol::AssumptionStatus {fact:FactKey {kind:FactKindId(1),a:0,b:0}.into(),value:1,confidence_min:Permille::ZERO}].into(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:a2_base::FixedVec::new()}).into();
            let mut incoming=known(1,2,2,confidence);incoming.evidence=StoredEvidence::seen(a2_protocol::EvidenceId {actor:PlayerId(0),at:incoming.learned});
            w.learn(PlayerId(0),incoming.clone());
            assert_eq!(w.players[0].beliefs,vec![before,known(1,0,0,1),known(1,1,0,1),if confidence==50{known(1,2,1,200)}else{Belief {learned_event:w.chronicle.last().map(|event|event.id),..incoming}},after]);
        }
    }
    #[test]
    fn pre_eviction_preserves_insert_then_evict_results_for_protected_and_kind_limits() {
        // This reference retains the previous insertion order to compare final beliefs
        // and learning events while the production path avoids the temporary extra slot.
        fn reference(w:&World,incoming:&Belief)->Vec<Belief> {
            let kind=&w.content.facts[incoming.key.kind.index()];let player=&w.players[0];
            let pinned:BTreeSet<FactKey>=player.mind.intention.as_ref().map(|i|i.assumptions.iter().map(|a|FactKey::from(&a.fact)).collect()).unwrap_or_default();
            let friends:BTreeSet<_>=player.relations.iter().filter(|r|r.friend).map(|r|r.to).collect();let mut retained=player.beliefs.clone();
            let index=retained.binary_search_by_key(&incoming.key,|b|b.key).unwrap_err();retained.insert(index,incoming.clone());
            while retained.iter().filter(|b|b.key.kind==kind.id).count()>usize::from(kind.cap) {
                let victim=retained.iter().enumerate().filter(|(_,b)|b.key.kind==kind.id&&!pinned.contains(&b.key)&&!(kind.args.first()==Some(&FactType::Player)&&friends.contains(&PlayerId(b.key.a)))).min_by_key(|(_,b)|(b.confidence,b.learned,b.key)).map(|(index,_)|index);
                let Some(victim)=victim else {break;};retained.remove(victim);
            }
            while retained.len()>usize::from(w.content.tuning.belief_limit) {
                let victim=retained.iter().enumerate().filter(|(_,b)|!pinned.contains(&b.key)&&!(w.content.facts[b.key.kind.index()].args.first()==Some(&FactType::Player)&&friends.contains(&PlayerId(b.key.a)))).min_by_key(|(_,b)| {
                    let freshness=mul_div(1000,1,i64::from(w.time.day().saturating_sub(b.learned.day()))+1) as u64;
                    (u64::from(b.confidence.get())*u64::from(w.content.facts[b.key.kind.index()].news.get())*freshness,b.learned,b.key)
                }).map(|(index,_)|index).unwrap();retained.remove(victim);
            }
            retained.into_inner()
        }
        for (cap,confidence,pin_incoming,pin_held,friend) in [(3,1000,false,false,None),(3,1,false,false,None),(1,1000,false,true,Some(PlayerId(1))),(1,1,true,false,Some(PlayerId(1))),(1,1,true,true,Some(PlayerId(1))),(4,1000,true,true,Some(PlayerId(1)))] {
            let mut w=fixture();w.players[0].beliefs=Vec::with_capacity(4).into();std::sync::Arc::make_mut(&mut w.content).tuning.belief_limit=4;std::sync::Arc::make_mut(&mut w.content).facts[1].cap=cap;
            for subject in 0..3 {let mut held=belief(1,100*(subject as i32+1),Source::Observed);held.key=FactKey {kind:FactKindId(1),a:subject,b:0};w.players[0].beliefs.push(held);}
            w.players[0].beliefs.push(belief(1,400,Source::Observed));w.players[0].beliefs.sort_by_key(|b|b.key);
            let mut incoming=belief(1,confidence,Source::Observed);incoming.key=FactKey {kind:FactKindId(1),a:2,b:1};
            if let Some(friend)=friend {w.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:friend,familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});}
            let mut assumptions=Vec::new();for (pinned,key) in [(pin_incoming,incoming.key),(pin_held,FactKey {kind:FactKindId(1),a:0,b:0})] {if pinned {assumptions.push(a2_protocol::AssumptionStatus {fact:key.into(),value:1,confidence_min:Permille::ZERO});}}
            if !assumptions.is_empty(){w.players[0].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:a2_base::FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:assumptions.into_iter().collect(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:a2_base::FixedVec::new()}).into();}
            incoming.evidence=StoredEvidence::seen(a2_protocol::EvidenceId {actor:PlayerId(0),at:incoming.learned});let mut expected=reference(&w,&incoming);let learned=usize::from(expected.iter().any(|b|b.key==incoming.key));let propagation=w.propagation.len();let events=w.chronicle.len();
            // A kept fact of a followed kind names the learning this delivery records.
            for kept in expected.iter_mut().filter(|b|b.key==incoming.key) {kept.learned_event=Some(EventId(u32::try_from(events).unwrap()));}
            w.learn(PlayerId(0),incoming);assert_eq!(w.players[0].beliefs,expected);assert_eq!(w.players[0].beliefs.capacity(),4);assert_eq!(w.propagation.len(),propagation+learned);assert_eq!(w.chronicle.len(),events+learned);
        }
    }
    #[test]
    fn equally_direct_tellers_choose_lower_id_in_either_arrival_order() {
        for first in [PlayerId(1),PlayerId(2)] {
            let mut w=fixture();w.players[0].beliefs.clear();let second=if first==PlayerId(1){PlayerId(2)}else{PlayerId(1)};
            for (teller,time) in [(first,SimTime(10)),(second,SimTime(20))] {w.time=time;let mut told=belief(1,1000,Source::Told(teller));told.learned=time;w.learn(PlayerId(0),told);}
            let held=&w.players[0].beliefs[0];assert_eq!(held.source,Source::Told(PlayerId(1)));assert_eq!(held.confidence,Permille::ONE);assert_eq!(held.learned,if first==PlayerId(1){SimTime(10)}else{SimTime(20)});
        }
    }
    #[test]
    fn fully_confident_reinforcement_preserves_provenance_time_and_history() {
        let mut w=fixture();w.players[0].beliefs.clear();w.learn(PlayerId(0),belief(1,1000,Source::Told(PlayerId(1))));let propagation=w.propagation.len();let events=w.chronicle.len();
        for teller in [PlayerId(1),PlayerId(2),PlayerId(1)] {w.time=w.time.plus_minutes(61);let mut told=belief(1,1000,Source::Told(teller));told.learned=w.time;w.learn(PlayerId(0),told);
            assert_eq!(w.players[0].beliefs[0].source,Source::Told(PlayerId(1)));assert_eq!(w.players[0].beliefs[0].learned,SimTime::ZERO);assert_eq!(w.propagation.len(),propagation);assert_eq!(w.chronicle.len(),events);
        }
    }
    #[test]
    fn equally_direct_books_keep_lower_item_and_combine_confidence() {
        let mut w=fixture();w.players[0].beliefs.clear();w.learn(PlayerId(0),belief(1,500,Source::Book(ItemId(1))));
        w.time=SimTime(61);let mut read=belief(1,500,Source::Book(ItemId(2)));read.learned=w.time;w.learn(PlayerId(0),read);
        let held=&w.players[0].beliefs[0];assert_eq!(held.source,Source::Book(ItemId(1)));assert_eq!(held.learned,SimTime::ZERO);assert_eq!(held.confidence.get(),750);
    }
    #[test]
    fn more_direct_reinforcement_records_real_provenance_transition() {
        let mut w=fixture();w.players[0].beliefs.clear();let mut indirect=belief(1,1000,Source::Told(PlayerId(1)));indirect.hops=2;w.learn(PlayerId(0),indirect);let propagation=w.propagation.len();let events=w.chronicle.len();
        w.time=SimTime(61);let mut direct=belief(1,1000,Source::Told(PlayerId(2)));direct.learned=w.time;w.learn(PlayerId(0),direct);
        let held=&w.players[0].beliefs[0];assert_eq!(held.source,Source::Told(PlayerId(2)));assert_eq!(held.hops,1);assert_eq!(held.learned,w.time);assert_eq!(w.propagation.len(),propagation+1);assert_eq!(w.chronicle.len(),events+1);
    }
    #[test]
    fn duplicate_col_and_items_cannot_double_spend_bundle() {
        let mut w=fixture();let before=w.snapshot();
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:200},Good::Col {amount:200}]},want:Bundle {goods:Vec::new()},at:LocationId(0),window:window()};
        assert_eq!(w.propose(PlayerId(0),PlayerId(1),proposal,None),Err(Failure::InsufficientCol));assert_eq!(w.snapshot(),before);
        w.players[0].inventory.insert(ItemKindId(1),2);
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Items {kind:ItemKindId(1),qty:2},Good::Items {kind:ItemKindId(1),qty:2}]},want:Bundle {goods:Vec::new()},at:LocationId(0),window:window()};
        assert_eq!(w.propose(PlayerId(0),PlayerId(1),proposal,None),Err(Failure::MissingItems));
    }
    #[test]
    fn exchange_revalidates_both_sides_before_atomic_swap() {
        let mut w=fixture();let item=w.players[0].weapon.unwrap();
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Item {item}]},want:Bundle {goods:vec![Good::Col {amount:200}]},at:LocationId(0),window:window()};
        w.propose(PlayerId(0),PlayerId(1),proposal,None).unwrap();reply_latest(&mut w,PlayerId(1));w.time=SimTime(10);
        w.players[1].wallet=0;w.money_sinks=300;w.settle_commitments(PlayerId(0));assert_eq!(w.items[item.index()].owner,ItemOwner::Player(PlayerId(0)));assert!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().all(|o|o.status==OStatus::Pending));
        w.players[1].wallet=300;w.money_sinks=0;w.settle_commitments(PlayerId(0));assert_eq!(w.items[item.index()].owner,ItemOwner::Player(PlayerId(1)));assert_eq!(w.players[0].wallet,500);assert_eq!(w.players[1].wallet,100);assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);w.queue.retain(|(time,_),_|*time>=w.time);w.validate_invariants().unwrap();
    }
    #[test]
    fn commission_hands_over_custody_without_doing_work_then_returns_and_pays() {
        let mut w=fixture();let item=w.players[0].weapon.unwrap();w.players[0].inventory.insert(ItemKindId(1),2);w.ledger.item_source(ItemKindId(1),crate::ledger::Source::Birth,2);
        let temper=crate::tests::recipe(std::sync::Arc::make_mut(&mut w.content),SkillId(0),Station::Forge,Made::Tempering {plus:1,success:Permille::ONE});
        let proposal=Proposal::Commission {recipe:temper,item:Some(item),materials:Bundle {goods:vec![Good::Items {kind:ItemKindId(1),qty:2}]},payment:Bundle {goods:vec![Good::Col {amount:50}]},at:LocationId(0),window:window()};
        w.propose(PlayerId(0),PlayerId(1),proposal,None).unwrap();reply_latest(&mut w,PlayerId(1));w.time=SimTime(10);w.settle_commitments(PlayerId(0));
        assert_eq!(w.items[item.index()].owner,ItemOwner::Player(PlayerId(1)));assert_eq!(w.items[item.index()].plus,0);assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations[1].status,OStatus::Pending);assert_eq!(w.players[0].wallet,300);
        w.terminal_obligation(CommitmentId(0),1,OStatus::Met);w.settle_commitments(PlayerId(1));assert_eq!(w.items[item.index()].owner,ItemOwner::Player(PlayerId(0)));assert_eq!(w.players[0].wallet,250);assert_eq!(w.players[1].wallet,350);assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);w.queue.retain(|(time,_),_|*time>=w.time);w.validate_invariants().unwrap();
    }
    #[test]
    fn raid_forms_only_from_accepted_present_attendees_after_grace() {
        let mut w=fixture();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
        for p in [PlayerId(1),PlayerId(2)] {w.propose(p,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}
        w.players[2].body.location=LocationId(1);w.time=SimTime(10);w.open_commitment(CommitmentId(0));assert!(w.raids.is_empty());w.time=SimTime(40);w.open_commitment(CommitmentId(0));
        assert_eq!(w.raids[0].members,vec![PlayerId(0),PlayerId(1)]);assert_eq!(w.players[2].raid,None);assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations[2].status,OStatus::Broken(BreakReason::NoShow));assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);w.queue.retain(|(time,_),_|*time>=w.time);w.validate_invariants().unwrap();
    }
    #[test]
    fn an_absent_signer_is_counted_by_reason_and_by_the_state_they_were_in() {
        use crate::instrumentation::{Stage,Reason as R};
        // Hurt past the emergency line, spent in nerve, and absent for no reason the world can read.
        for (case,hp,withdrawn) in [(0,20,false),(1,100,false),(2,20,true)] {
            let mut w=fixture();{let c=std::sync::Arc::make_mut(&mut w.content);c.tuning.emergency_hp=300;c.tuning.emergency_fatigue=850;c.tuning.pooled_muster_briefing=1;}
            w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
            for p in [PlayerId(1),PlayerId(2)] {w.propose(p,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}
            w.players[2].body.location=LocationId(1);w.players[2].body.hp_max=100;w.players[2].body.hp=hp;
            if withdrawn {w.players[2].nerve.course.collapse_until=w.time.day()+1;}
            w.time=SimTime(40);w.open_commitment(CommitmentId(0));
            let broken=w.tallies.boss(BossId(0),Stage::PromiseBroken);assert_eq!((broken.attempts,broken.refused(R::NoShow)),(1,1));
            let fitness=w.tallies.boss(BossId(0),Stage::NoShowFitness);
            assert_eq!((fitness.attempts,fitness.passed,fitness.refused(R::Hurt),fitness.refused(R::NerveWithdrawn)),match case {0=>(1,0,1,0),1=>(1,1,0,0),_=>(1,0,0,1)});
            // Nobody held a boss pattern, so the muster had nothing to tell.
            assert_eq!(w.tallies.boss(BossId(0),Stage::MusterBriefing).refused(R::NoUsefulFact),1);
        }
    }
    #[test]
    fn a_new_muster_lets_a_goal_less_leader_review_authored_purposes_before_travel() {
        let mut w=native_fixture();
        let c=std::sync::Arc::make_mut(&mut w.content);
        c.tuning.emergency_hp=200;c.tuning.emergency_fatigue=800;
        c.careers=vec![CareerDef {id:CareerId(0),name:"frontliner".into(),slot:None,goals:vec![(GoalKindId(0),700)],considerations:vec![],settled:None}];
        c.goals=vec![GoalDef {id:GoalKindId(0),name:"clear-boss".into(),complete:"boss-defeated".into(),abandon_after_failures:3,abandon_if:vec![],methods:vec![MethodId(0)]}];
        c.verbs=vec![VerbDef {id:VerbId(0),name:"travel".into(),kind:VerbKind::Action,resolver:"travel".into(),describe:String::new(),min_minutes:1,max_minutes:60,fatigue_per_hour:0,learns:vec![],chronicles:vec![]}];
        c.methods=vec![MethodDef {id:MethodId(0),name:"continue-formed-raid".into(),says:String::new(),goal:GoalKindId(0),min_minutes:60,considerations:vec![],steps:vec![StepDef {operator:StepOperator::Verb(VerbId(0)),selector:Some("own-raid-boss-room".into()),argument:None,until:None}]}];
        c.edges=vec![EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(1),minutes:20,hidden:false,encounter_rate:0,difficulty:0,opens:Opens::Always}];
        c.resolve_runtime().unwrap();
        for player in &mut w.players {player.mind.career=Some(CareerId(0));player.mind.last_review_day=Some(w.time.day());player.map.show(LocationId(1));}
        assert!(crate::agent::review(&w.observe(PlayerId(0)),&w.content).goals.is_empty(),"ordinary reviews retain the daily retry cadence before a muster");
        w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
        let mut short=w.clone();short.time=SimTime(40);short.open_commitment(CommitmentId(0));
        assert!(short.raids.is_empty());
        assert!(crate::agent::review(&short.observe(PlayerId(0)),&short.content).goals.is_empty(),"an unsuccessful muster does not renew abandoned purposes");
        w.propose(PlayerId(1),PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));
        w.time=SimTime(40);w.open_commitment(CommitmentId(0));
        assert_eq!(w.raids[0].members,vec![PlayerId(0),PlayerId(1)]);
        let mut seen=w.observe(PlayerId(0));seen.mind=crate::agent::review(&seen,&w.content);
        assert!(seen.mind.goals.iter().any(|goal|goal.kind==GoalKindId(0)&&goal.priority==700),"a formed company must not wait behind its leader's empty daily goal list");
        assert_eq!(crate::agent::decide(&seen,&w.content).action,Action::Travel {to:LocationId(1)});
    }

    #[test]
    fn raid_pattern_sharing_keeps_original_senders_when_donors_learn_conflicting_claims() {
        let mut w=fixture();let kind=FactKindId(w.content.facts.len() as u16);
        std::sync::Arc::make_mut(&mut w.content).tuning.pooled_muster_briefing=1;
        std::sync::Arc::make_mut(&mut w.content).facts.push(FactKindDef {id:kind,name:"boss-pattern".into(),args:vec![FactType::Boss,FactType::Phase],value:FactType::Pattern,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:true,floor:1,cap:256});std::sync::Arc::make_mut(&mut w.content).resolve_runtime().unwrap();
        for raw in 0..2 {std::sync::Arc::make_mut(&mut w.content).patterns.push(PatternDef {id:PatternId(raw),name:format!("Pattern {raw}")});}
        std::sync::Arc::make_mut(&mut w.content).bosses[0].phases.push(BossPhaseDef {below_hp:Permille::ONE,pattern:PatternId(0),hp:10});
        let key=FactKey {kind,a:0,b:1};
        let original=Belief {learned_event:None,evidence:Default::default(),key,value:0,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false};
        let conflicting=Belief {learned_event:None,evidence:Default::default(),key,value:1,confidence:Permille::new(800),source:Source::Observed,..original.clone()};
        w.learn(PlayerId(0),original.clone());w.learn(PlayerId(1),conflicting.clone());
        w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
        for player in [PlayerId(1),PlayerId(2)] {w.propose(player,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}
        w.time=SimTime(40);let mut repeated=w.clone();
        // Withheld, nothing is told and no plan is frozen.
        let mut withheld=w.clone();std::sync::Arc::make_mut(&mut withheld.content).tuning.withhold_muster_briefing=1;withheld.open_commitment(CommitmentId(0));
        assert!(withheld.players[2].beliefs.iter().all(|belief|belief.key!=key)&&withheld.tallies.boss(BossId(0),crate::instrumentation::Stage::MusterBriefing).attempts==0);
        w.open_commitment(CommitmentId(0));repeated.open_commitment(CommitmentId(0));
        assert_eq!(w.hash(),repeated.hash());assert_eq!(w.raids[0].members,vec![PlayerId(0),PlayerId(1),PlayerId(2)]);
        // Two raiders each held a claim and told it to the two others.
        assert_eq!(w.tallies.boss(BossId(0),crate::instrumentation::Stage::MusterBriefing).passed,4);
        let held=|player:usize|w.players[player].beliefs.iter().find(|belief|belief.key==key).unwrap();
        assert!(held(0).contested);assert_ne!(held(0),&original);assert_ne!(held(1),&conflicting);
        assert_eq!(held(2).value,0);assert_eq!(held(2).source,Source::Told(PlayerId(0)));assert!(held(2).contested);
        assert_eq!(w.boss_preparation(BossId(0),&w.raids[0].members),vec![(1,0,Permille::new(779))]);
        for member in 0..3 {assert_eq!(w.fighter_preparation(BossId(0),PlayerId(member),&w.raids[0].members),vec![(1,0,Permille::new(779))],"pooled, each fighter has the group's plan");}
        w.queue.retain(|(time,_),_|*time>=w.time);w.validate_invariants().unwrap();
    }
    #[test]
    fn raid_attendance_resolves_before_deadline_when_meeting_window_equals_grace() {
        let mut content=fixture().content.as_ref().clone();content.population.count=6;content.names=(0..6).map(|id|format!("Player {id}")).collect();content.bosses[0].raid_min_size=6;content.commitment_kinds[0].grace_minutes=60;
        let mut w=World::new(&content,&a2_battle::BattlePack::default(),1);w.queue.clear();let meeting=Window {start:SimTime(10),end:SimTime(70)};w.announce_raid(PlayerId(0),BossId(0),LocationId(0),meeting.clone()).unwrap();
        for raw in 1..6 {w.propose(PlayerId(raw),PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}
        for raw in 0..6 {let player=PlayerId(raw);w.setup_external(player,u16::try_from(raw).unwrap()).unwrap();assert!(w.apply(player,a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:70}}).action_failure.is_none());}
        w.run_until(meeting.end);
        for _ in 0..6 {assert_eq!(w.time,meeting.start);let player=w.pending_decision().unwrap().player;assert!(w.submit_external(player,a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());w.run_until(meeting.end);}
        assert_eq!(w.time,meeting.end);assert_eq!(w.raids.len(),1);assert_eq!(w.raids[0].members,(0..6).map(PlayerId).collect::<Vec<_>>());assert!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.status==OStatus::Met));assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);
        let formed:Vec<_>=w.chronicle.iter().filter(|event|w.content.chronicle_kinds[event.kind.index()].name=="raid-formed").collect();assert_eq!(formed.len(),1);assert_eq!(formed[0].time,meeting.end);let recorded=w.chronicle.len();w.deadline(CommitmentId(0));w.open_commitment(CommitmentId(0));assert_eq!(w.raids.len(),1);assert_eq!(w.chronicle.len(),recorded);w.validate_invariants().unwrap();
    }
    #[test]
    fn withdrawal_and_expiry_finish_every_obligation_once() {
        let mut w=fixture();w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();reply_latest(&mut w,PlayerId(1));w.withdraw(PlayerId(0),CommitmentId(0)).unwrap();w.time=SimTime(100);w.deadline(CommitmentId(0));assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations[0].status,OStatus::Withdrawn);assert!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations.iter().all(|o|o.status!=OStatus::Pending));
        w.time=SimTime(101);w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(110),end:SimTime(120)}},None).unwrap();w.time=SimTime(120);w.deadline(CommitmentId(1));assert_eq!(w.standing.commitments.get(1).expect("commitment ID is valid").phase,CPhase::Expired);assert!(w.standing.commitments.get(1).expect("commitment ID is valid").obligations.iter().all(|o|o.status==OStatus::Void));
    }
    #[test]
    fn hops_reduce_confidence_and_kind_cap_evicts_lowest_value() {
        let mut w=fixture();w.players[0].beliefs.clear();w.players[1].beliefs.clear();w.players[2].beliefs.clear();
        w.learn(PlayerId(0),belief(9,1000,Source::Observed));let sent=w.players[0].beliefs[0].clone();w.tell_fact(PlayerId(0),PlayerId(1),sent);
        assert_eq!(w.players[1].beliefs[0].confidence.get(),540);assert_eq!(w.players[1].beliefs[0].hops,2);
        let sent=w.players[1].beliefs[0].clone();w.tell_fact(PlayerId(1),PlayerId(2),sent);assert_eq!(w.players[2].beliefs[0].confidence.get(),291);
        std::sync::Arc::make_mut(&mut w.content).facts[0].cap=1;let mut second=belief(2,800,Source::Observed);second.key.a=1;w.learn(PlayerId(1),second);assert_eq!(w.players[1].beliefs.len(),1);assert_eq!(w.players[1].beliefs[0].key.a,1);
    }
    #[test]
    fn indirect_misinformation_correction_does_not_blame_last_teller() {
        let mut w=fixture();w.players[0].beliefs.clear();let mut bad=belief(9,800,Source::Told(PlayerId(1)));bad.hops=2;w.learn(PlayerId(0),bad);w.learn(PlayerId(0),belief(1,1000,Source::Observed));assert!(w.players[0].relations.is_empty());
    }
    // Compare pairing and mutation against the ordered-map resolver, with both
    // speaking from the same frozen subjective knowledge.
    fn reference_gossip(w:&mut World,location:LocationId,slot:u8) {
        let attendees:Vec<PlayerId>=w.players.iter().filter(|p|p.is_alive()&&p.body.location==location&&p.activity.as_ref().is_some_and(|a|a.ends==w.time&&matches!(a.action,Action::HangOut {slot:s} if s==slot))).map(|p|p.id).collect();
        let exchange_facts=w.content.tuning.gossip_facts>0;
        w.slips(location,&attendees);
        w.sat_together(&attendees);
        let mut capacity:BTreeMap<PlayerId,u8>=attendees.iter().map(|p|(*p,w.players[p.index()].policy.tavern_talk.min(4))).collect();
        let originals:BTreeMap<PlayerId,Vec<Belief>>=attendees.iter().filter(|_|exchange_facts).map(|&p|(p,w.gossip_knowledge(p))).collect();
        // Earlier conversations cannot rewrite the stakes or beliefs used by later pairs.
        let contexts:BTreeMap<_,_>=attendees.iter().filter(|_|exchange_facts).map(|&id|{let player=&w.players[id.index()];(id,crate::topics::TopicContext {time:w.time,subjects:player.relations.iter().map(|edge|(edge.to,edge.familiarity.max(Permille::new(i32::from(edge.memories.iter().map(|memory|memory.magnitude.unsigned_abs()).max().unwrap_or(0)))))).collect(),assumptions:player.mind.intention.as_ref().map_or_else(Vec::new,|intention|intention.assumptions.iter().map(|assumption|assumption.fact.clone()).collect())})}).collect();
        let mut pairs=BTreeSet::new();
        for a_index in w.gossip_order(&attendees) {let a=&attendees[a_index];
            while capacity[a]>0 {
                let b=attendees.iter().copied().filter(|b|b!=a&&capacity[b]>0&&!pairs.contains(&((*a).min(*b),(*a).max(*b)))).max_by_key(|b| {
                    let relation=w.players[a.index()].relations.iter().find(|r|r.to==*b);
                    let base=relation.map(|r|i32::from(r.familiarity.get())+i32::from(r.affinity.get())).unwrap_or(0);
                    let span=u32::from(w.content.world_physics.gossip_partner_jitter_span);
                    let jitter=if span==0 {0} else {i32::try_from(w.chance(DrawKind::Gossip,*a,(u64::from(a.0)<<32)|u64::from(b.0),u64::from(w.time.0),Odds::range(0,span)).value).expect("gossip jitter fits")};
                    (base+jitter,std::cmp::Reverse(*b))
                });
                let Some(b)=b else {break;};*capacity.get_mut(a).expect("attendee")-=1;*capacity.get_mut(&b).expect("attendee")-=1;pairs.insert(((*a).min(b),(*a).max(b)));
            }
        }
        for (a,b) in pairs {
            let event=w.record(Receipt::Conversation {speaker:a,partner:b},location);
            for (speaker,listener) in [(a,b),(b,a)].into_iter().filter(|_|exchange_facts) {
                let scorer=crate::topics::TopicScorer::new(&w.content,&contexts[&speaker]);let mut topics=originals[&speaker].clone();topics.sort_by_cached_key(|fact|(std::cmp::Reverse(scorer.score(&fact.key.into(),fact.value,fact.evidence.observed_at().unwrap_or(fact.learned))),fact.key));
                let share=w.players[speaker.index()].policy.share.clone();
                for fact in topics.into_iter().filter(|f| {
                    !crate::life::larder::withheld(&w.content,&share,f)
                }).take(usize::from(w.content.tuning.gossip_facts)).collect::<Vec<_>>() {w.tell_fact_with_cause(speaker,listener,fact,Some(event));}
            }
            w.relation_effect(a,b,RelRuleName::Conversation,event,None);w.relation_effect(b,a,RelRuleName::Conversation,event,None);
            w.exchange_news(a,b);
        }
        for player in attendees {
            #[cfg(feature = "memory-audit")] crate::memory::capture(w);
            let activity=w.players[player.index()].activity.take().expect("attended session");
            let p=&mut w.players[player.index()];crate::cognition_metrics::record_episode(&mut p.cognition,&activity,w.time,&p.mind,&w.content);
            #[cfg(feature = "memory-audit")] crate::memory::capture(w);
            let outcome=a2_protocol::ActionOutcome {action:activity.action.clone(),minutes:w.time.0-activity.started.0,encounters_won:0,damage_taken:0,remedies_used:0,col:0,xp:0,loot:Vec::new(),learned:Vec::new(),events:vec!["conversation".into()]};
            w.players[player.index()].last_outcome=Some(outcome);
            w.episode_ended(player,&activity,EpisodeEnd::Completed);
            w.players[player.index()].activity=None;w.players[player.index()].wake_gen+=1;let generation=w.players[player.index()].wake_gen;w.schedule(w.time,EventKind::Wake {player,generation});}
    }

    #[test]
    fn gossip_preserves_reference_receipts_beliefs_and_snapshot_with_sparse_attendees() {
        for seed in 1..=12 {
            for facts in [0,1,3] {
                let mut content=fixture().content.as_ref().clone();content.population.count=12;
                content.names=(0..12).map(|raw|format!("Player {raw}")).collect();content.tuning.gossip_facts=facts;
                let mut world=World::new(&content,&a2_battle::BattlePack::default(),seed);world.queue.clear();
                for player in &mut world.players {
                    player.beliefs.clear();player.policy.tavern_talk=((u64::from(player.id.0)+seed)%6) as u8;
                    player.policy.share=match player.id.0%3 {0=>ShareMode::Open,1=>ShareMode::Guarded,_=>ShareMode::Secretive};
                    player.relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId((player.id.0+2)%12),familiarity:Permille::new(300+player.id.0 as i32*10),trust:Signed::new(player.id.0 as i32*20),affinity:Signed::new(player.id.0 as i32*5),respect:Permille::ZERO,friend:player.id.0%2==0,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});
                    if player.id.0%3!=1 {player.activity=Some(Activity {id:EpisodeId(player.id.0),action:Action::HangOut {slot:0},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});}
                    player.beliefs.push(Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind:FactKindId(0),a:0,b:0},value:player.id.0 as i32+2,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
                    player.beliefs.push(Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind:FactKindId(1),a:player.id.0,b:0},value:player.id.0 as i32,confidence:Permille::new(700),source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
                }
                world.time=SimTime(60);let mut legacy=world.clone();
                reference_gossip(&mut legacy,LocationId(0),0);world.gossip(LocationId(0),0);
                assert_eq!(world.chronicle,legacy.chronicle,"seed {seed}, facts {facts}");
                assert_eq!(world.players,legacy.players,"seed {seed}, facts {facts}");
                assert_eq!(world.snapshot(),legacy.snapshot(),"seed {seed}, facts {facts}");
                assert_eq!(world.hash(),legacy.hash(),"seed {seed}, facts {facts}");
                let pairs:Vec<_>=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(a2_content::runtime::ChronicleName::Conversation)).map(|event|event.actors.clone()).collect();
                assert!(pairs.windows(2).all(|pair|pair[0]<pair[1]));
            }
        }
    }

    #[test]
    fn tavern_session_is_bulk_deterministic_and_wakes_each_attendee_once() {
        let mut w=fixture();for p in &mut w.players {p.policy.tavern_talk=2;p.beliefs.clear();p.activity=Some(Activity {id:EpisodeId(p.id.0),action:Action::HangOut {slot:0},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});}
        w.learn(PlayerId(0),belief(9,1000,Source::Observed));w.time=SimTime(60);let mut replay=w.clone();w.gossip(LocationId(0),0);replay.gossip(LocationId(0),0);assert_eq!(w.hash(),replay.hash());assert_eq!(w.queue.values().filter(|e|matches!(e,EventKind::Wake {..})).count(),3);assert!(w.players.iter().all(|p|p.activity.is_none()&&p.last_outcome.is_some()));
    }
    fn gossip_pair(share:ShareMode,friend:bool)->World {
        let mut w=fixture();for p in &mut w.players {p.beliefs.clear();p.policy.tavern_talk=1;}
        for player in [PlayerId(0),PlayerId(1)] {w.players[player.index()].activity=Some(Activity {id:EpisodeId(player.0),action:Action::HangOut {slot:0},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});}
        w.players[0].policy.share=share;w.players[2].body.location=LocationId(1);
        if friend {w.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});}w
    }

    fn charted_gossip_pair(share:ShareMode)->(World,FactKindId,FactKindId) {
        let mut world=gossip_pair(share,false);
        let content=std::sync::Arc::make_mut(&mut world.content);
        content.tuning.assumption_confidence=500;
        let exists=FactKindId(u16::try_from(content.facts.len()).unwrap());
        let route=FactKindId(exists.0+1);
        for (id,name,args,value,truth) in [(exists,"location-exists",vec![FactType::Location],FactType::Bool,"location-exists"),(route,"route",vec![FactType::Location,FactType::Location],FactType::Minutes,"route")] {
            content.facts.push(FactKindDef {id,name:name.into(),args,value,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:Some(truth.into()),track:false,floor:100,cap:16});
        }
        let edge=EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(1),minutes:20,hidden:true,encounter_rate:0,difficulty:0,opens:Opens::Always};
        content.edges.push(edge.clone());content.resolve_runtime().unwrap();
        world.chart_way(PlayerId(0),&edge);
        (world,exists,route)
    }

    #[test]
    fn gossip_hands_on_a_charted_route_without_charting_the_listeners_map() {
        let (mut world,exists,route)=charted_gossip_pair(ShareMode::Open);
        let key=FactKey {kind:route,a:0,b:1};
        assert!(world.players[0].beliefs.is_empty(),"seen routes and places are map knowledge");
        assert_eq!(crate::agent::travel_minutes(&world.observe(PlayerId(1)),&world.content,LocationId(1)),None);
        let listener_map=world.players[1].map.clone();
        world.time=SimTime(60);world.gossip(LocationId(0),0);
        let heard=world.players[1].beliefs.iter().find(|held|held.key==key).expect("the listener heard the charted route");
        assert_eq!((heard.value,heard.confidence.get(),heard.source.clone(),heard.hops),(20,540,Source::Told(PlayerId(0)),1));
        assert!(world.players[1].beliefs.iter().any(|held|held.key==FactKey {kind:exists,a:1,b:0}&&held.value==1));
        assert_eq!(world.players[1].map,listener_map,"hearsay stays a belief until seen");
        assert_eq!(crate::agent::travel_minutes(&world.observe(PlayerId(1)),&world.content,LocationId(1)),Some(20));
    }

    #[test]
    fn gossip_keeps_map_knowledge_subject_to_sharing_and_disabled_exchange() {
        for (share,facts) in [(ShareMode::Open,0),(ShareMode::Guarded,3),(ShareMode::Secretive,3)] {
            let (mut world,exists,route)=charted_gossip_pair(share);
            let content=std::sync::Arc::make_mut(&mut world.content);
            content.tuning.gossip_facts=facts;
            for kind in [exists,route] {content.facts[kind.index()].secrecy=Permille::new(300);}
            world.time=SimTime(60);world.gossip(LocationId(0),0);
            assert!(world.players[1].beliefs.is_empty(),"map knowledge obeys the same sharing limits as beliefs");
        }
    }

    #[test]
    fn gossip_does_not_tell_a_charted_barred_way_as_open() {
        let (mut world,_,route)=charted_gossip_pair(ShareMode::Open);
        let edge=&mut std::sync::Arc::make_mut(&mut world.content).edges[0];
        edge.opens=Opens::Fallen(BossId(0));let edge=edge.clone();
        world.chart_way(PlayerId(0),&edge);
        assert!(world.players[0].map.shut(edge.id));
        world.time=SimTime(60);world.gossip(LocationId(0),0);
        assert!(!world.players[1].beliefs.iter().any(|held|held.key==FactKey {kind:route,a:0,b:1}));
        assert_eq!(crate::agent::travel_minutes(&world.observe(PlayerId(1)),&world.content,LocationId(1)),None);
    }

    #[test]
    fn gossip_does_not_relay_a_route_learned_during_the_same_session() {
        let (mut world,_,route)=charted_gossip_pair(ShareMode::Open);
        world.players[2].body.location=LocationId(0);
        world.players[2].activity=Some(Activity {id:EpisodeId(2),action:Action::HangOut {slot:0},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});
        world.players[1].policy.tavern_talk=2;
        world.acquaint(PlayerId(0),PlayerId(1)).familiarity=Permille::ONE;
        world.time=SimTime(60);world.gossip(LocationId(0),0);
        let key=FactKey {kind:route,a:0,b:1};
        assert!(world.players[1].beliefs.iter().any(|held|held.key==key));
        assert!(!world.players[2].beliefs.iter().any(|held|held.key==key));
        let pairs:Vec<_>=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Conversation)).map(|event|event.actors.clone()).collect();
        assert_eq!(pairs,vec![vec![PlayerId(0),PlayerId(1)],vec![PlayerId(1),PlayerId(2)]]);
    }

    #[test]
    fn withheld_gossip_passes_no_facts_at_the_tavern_though_gossip_facts_stay_authored() {
        for withhold in [0,1] {
            let mut w=gossip_pair(ShareMode::Open,false);{let c=std::sync::Arc::make_mut(&mut w.content);assert!(c.tuning.gossip_facts>0);c.tuning.withhold_gossip=withhold;}
            w.learn(PlayerId(0),belief(9,1000,Source::Observed));w.time=SimTime(60);w.gossip(LocationId(0),0);
            assert_eq!(w.players[1].beliefs.is_empty(),withhold==1);
            assert!(w.players[0].relations.iter().any(|edge|edge.to==PlayerId(1)&&edge.familiarity.get()>0));
        }
    }
    #[test]
    fn disabled_gossip_keeps_tavern_contacts_without_transmitting_beliefs() {
        let mut w=gossip_pair(ShareMode::Open,false);std::sync::Arc::make_mut(&mut w.content).tuning.gossip_facts=0;
        std::sync::Arc::make_mut(&mut w.content).curves.retain(|curve|!curve.name.starts_with("gossip-"));w.learn(PlayerId(0),belief(9,1000,Source::Observed));
        let propagation=w.propagation.len();w.time=SimTime(60);w.gossip(LocationId(0),0);
        assert!(w.players[1].beliefs.is_empty());assert_eq!(w.propagation.len(),propagation);
        assert!(w.players[0].relations.iter().any(|edge|edge.to==PlayerId(1)&&edge.familiarity.get()>0));
        for id in [PlayerId(0),PlayerId(1)] {assert!(w.players[id.index()].activity.is_none());assert!(w.players[id.index()].last_outcome.is_some());}
        assert_eq!(w.queue.values().filter(|event|matches!(event,EventKind::Wake {..})).count(),2);
        w.tell_fact(PlayerId(0),PlayerId(1),belief(9,1000,Source::Observed));
        assert!(w.players[1].beliefs.iter().any(|held|held.value==9&&held.source==Source::Told(PlayerId(0))));
    }

    #[test]
    fn gossip_leaves_unused_speakers_unscored() {
        let mut w=gossip_pair(ShareMode::Open,false);
        for player in &mut w.players {player.policy.tavern_talk=0;}
        std::sync::Arc::make_mut(&mut w.content).curves.retain(|curve|!curve.name.starts_with("gossip-"));
        w.learn(PlayerId(0),belief(9,1000,Source::Observed));w.time=SimTime(60);
        let mut legacy=w.clone();reference_gossip(&mut legacy,LocationId(0),0);w.gossip(LocationId(0),0);
        assert_eq!(w.snapshot(),legacy.snapshot());assert_eq!(w.chronicle,legacy.chronicle);
        assert!(w.players[1].beliefs.is_empty());
    }
    #[test]
    fn gossip_uses_the_speakers_information_worth_and_personal_stakes() {
        for personal in [false,true] {
            let mut w=gossip_pair(ShareMode::Open,false);std::sync::Arc::make_mut(&mut w.content).tuning.gossip_facts=1;std::sync::Arc::make_mut(&mut w.content).facts[0].price=40;std::sync::Arc::make_mut(&mut w.content).facts[0].news=Permille::new(300);
            let alive=FactKindId(w.content.facts.len() as u16);std::sync::Arc::make_mut(&mut w.content).facts.push(FactKindDef {id:alive,name:"standing".into(),args:vec![FactType::Player],value:FactType::Bool,secrecy:Permille::ZERO,news:Permille::new(800),decay_per_day:0,price:0,lie_allowed:false,truth:None,track:false,floor:1,cap:40});std::sync::Arc::make_mut(&mut w.content).resolve_runtime().unwrap();
            let mut information=belief(7,1000,Source::Observed);information.key.a=1;w.learn(PlayerId(0),information);
            let mut status=belief(1,1000,Source::Observed);status.key=FactKey {kind:alive,a:2,b:0};w.learn(PlayerId(0),status);
            if personal {w.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(2),familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:false,last_contact:0,memories:vec![],seen:None,dead:false,occupation:None});}
            let mut private_listener=w.clone();private_listener.players[1].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(2),familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:true,last_contact:0,memories:vec![],seen:None,dead:false,occupation:None});
            w.time=SimTime(60);private_listener.time=w.time;w.gossip(LocationId(0),0);private_listener.gossip(LocationId(0),0);
            assert_eq!(w.players[1].beliefs.len(),1);assert_eq!(w.players[1].beliefs[0].key.kind,if personal{alive}else{FactKindId(0)});
            assert_eq!(w.players[1].beliefs,private_listener.players[1].beliefs);
        }
    }

    #[test]
    fn guarded_gossip_shares_below_secrecy_cutoff_and_friends_do_not_bypass_it() {
        for friend in [false,true] {let mut w=gossip_pair(ShareMode::Guarded,friend);std::sync::Arc::make_mut(&mut w.content).facts[0].secrecy=Permille::new(299);std::sync::Arc::make_mut(&mut w.content).facts[1].secrecy=Permille::new(300);w.learn(PlayerId(0),belief(7,1000,Source::Observed));let mut secret=belief(8,1000,Source::Observed);secret.key=FactKey {kind:FactKindId(1),a:2,b:0};w.learn(PlayerId(0),secret);w.time=SimTime(60);w.gossip(LocationId(0),0);assert!(w.players[1].beliefs.iter().any(|b|b.key.kind==FactKindId(0)&&b.value==7));assert!(!w.players[1].beliefs.iter().any(|b|b.key.kind==FactKindId(1)));}
    }
    #[test]
    fn secretive_gossip_shares_only_reputations_and_deaths_for_every_controller() {
        for controller in [Controller::Heuristic,Controller::External(0)] {let mut w=gossip_pair(ShareMode::Secretive,true);w.players[0].controller=controller;std::sync::Arc::make_mut(&mut w.content).tuning.gossip_facts=4;
            for (kind,a,value) in [(FactKindId(0),1,7),(FactKindId(1),2,-100)] {let mut fact=belief(value,1000,Source::Observed);fact.key=FactKey {kind,a,b:0};w.learn(PlayerId(0),fact);}
            // Both know the third, who is dead; only the speaker knows it, and where they were last seen.
            let known=w.acquaint(PlayerId(0),PlayerId(2));known.dead=true;known.seen=Some(a2_protocol::Sighting {at:LocationId(1),time:SimTime(30)});w.acquaint(PlayerId(1),PlayerId(2));
            w.time=SimTime(60);w.gossip(LocationId(0),0);
            assert_eq!(w.players[1].beliefs.iter().map(|b|(b.key,b.value)).collect::<Vec<_>>(),vec![(FactKey {kind:FactKindId(1),a:2,b:0},-100)]);
            let heard=w.players[1].relations.iter().find(|edge|edge.to==PlayerId(2)).unwrap();
            assert_eq!((heard.dead,heard.seen),(true,None),"a death is said, and nothing else of anyone");
            assert_eq!(w.players[1].relations.iter().find(|edge|edge.to==PlayerId(0)).unwrap().occupation,None);
        }
    }
    #[test]
    fn open_gossip_shares_held_secret_values_without_inventing_lies() {
        for controller in [Controller::Heuristic,Controller::External(0)] {let mut w=gossip_pair(ShareMode::Open,false);w.players[0].controller=controller;std::sync::Arc::make_mut(&mut w.content).facts[0].secrecy=Permille::ONE;w.learn(PlayerId(0),belief(9,1000,Source::Observed));w.time=SimTime(60);w.gossip(LocationId(0),0);assert_eq!(w.players[1].beliefs[0].value,9);assert_eq!(w.players[1].beliefs[0].source,Source::Told(PlayerId(0)));}
    }
    #[test]
    fn undelivered_commission_does_not_blame_smith_for_work_they_could_not_do() {
        let mut w=fixture();let item=w.players[0].weapon.unwrap();let temper=crate::tests::recipe(std::sync::Arc::make_mut(&mut w.content),SkillId(0),Station::Forge,Made::Tempering {plus:1,success:Permille::ONE});w.propose(PlayerId(0),PlayerId(1),Proposal::Commission {recipe:temper,item:Some(item),materials:Bundle {goods:Vec::new()},payment:Bundle {goods:Vec::new()},at:LocationId(1),window:window()},None).unwrap();reply_latest(&mut w,PlayerId(1));w.time=SimTime(100);w.deadline(CommitmentId(0));assert!(matches!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations[0].status,OStatus::Broken(_)));assert!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations[1..].iter().all(|o|o.status==OStatus::Void));assert_eq!(w.items[item.index()].owner,ItemOwner::Player(PlayerId(0)));
    }
    fn a_ready_commission_customer_waiting_for_an_absent_maker()->(World,CommitmentId,ItemId,Bundle,Window) {
        let (mut world,at,window,_)=known_help_recipient();let (customer,maker)=(PlayerId(1),PlayerId(0));
        let item=world.players[customer.index()].weapon.unwrap();let recipe=crate::tests::recipe(std::sync::Arc::make_mut(&mut world.content),SkillId(0),Station::Forge,Made::Tempering {plus:1,success:Permille::ONE});
        world.add_stock(customer,a2_base::Stock::Hide,4,Some(crate::ledger::Source::Birth)).unwrap();
        let materials=Bundle {goods:vec![Good::Stock {stock:a2_base::Stock::Hide,amount:4}]};let payment=Bundle {goods:vec![Good::Col {amount:80}]};
        world.propose(customer,maker,Proposal::Commission {recipe,item:Some(item),materials,payment,at,window:window.clone()},None).unwrap();reply_latest(&mut world,maker);
        let promise=world.standing.commitments.last().unwrap().id;let handover=match &world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations[0].duty {Duty::Give(bundle)=>bundle.clone(),_=>unreachable!()};
        world.players[maker.index()].body.location=world.content.locations.iter().find(|place|place.id!=at).unwrap().id;
        for minute in window.start.0..window.end.0 {
            world.move_clock(SimTime(minute));assert_eq!(world.players[customer.index()].body.location,at);world.validate_bundle(customer,&handover).unwrap();world.settle_commitments(customer);
            assert!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations.iter().all(|obligation|obligation.status==OStatus::Pending));
        }
        (world,promise,item,handover,window)
    }
    #[test]
    fn a_ready_commission_customer_is_not_blamed_when_the_maker_never_comes() {
        let (mut world,promise,item,handover,window)=a_ready_commission_customer_waiting_for_an_absent_maker();let (customer,maker)=(PlayerId(1),PlayerId(0));
        let before=(world.players[customer.index()].nerve.stress,world.players[customer.index()].renown.karma,world.players[customer.index()].wallet,world.players[maker.index()].wallet);let events=world.chronicle.len();
        let cause=world.content.stress_cause(a2_content::stats::StressCauseName::Betrayed).unwrap();let felt=mul_div(mul_div(i64::from(world.content.leisure.strain_of(cause)),world.rate(customer,Stat::StressGain),1000),world.rate(customer,Stat::StressGainFrom(cause)),1000);
        let disappointed=u16::try_from((i64::from(before.0)+felt).min(100)).unwrap();
        world.move_clock(window.end);world.deadline(promise);let duties=&world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations;
        assert_eq!(duties[0].status,OStatus::Void);assert_eq!(duties[1].status,OStatus::Broken(BreakReason::NoShow));assert_eq!(duties[2].status,OStatus::Void);assert_eq!(duties[3].status,OStatus::Void);
        assert_eq!((world.players[customer.index()].nerve.stress,world.players[customer.index()].renown.karma,world.players[customer.index()].wallet,world.players[maker.index()].wallet),(disappointed,before.1,before.2,before.3));
        assert_eq!(world.items[item.index()].owner,ItemOwner::Player(customer));world.validate_bundle(customer,&handover).unwrap();world.ledger.validate(&world.ledger_holdings()).unwrap();
        let broken=world.content.deeds.iter().find(|deed|deed.name=="broken-word").unwrap().id;assert_eq!(world.players[customer.index()].renown.deeds.get(broken.index()).copied().unwrap_or(0),0);
        let breaks:Vec<_>=world.chronicle.range(events..).filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::CommitmentBroken)).collect();
        assert_eq!(breaks.len(),1);assert_eq!(breaks[0].actors.first(),Some(&maker));assert_eq!(breaks[0].commitment,Some(promise));
        let strains:Vec<_>=world.chronicle.range(events..).filter(|event|world.content.chronicle_kinds[event.kind.index()].name=="nerve-strained"&&event.actors.first()==Some(&customer)).collect();
        assert_eq!(strains.len(),1);assert!(strains[0].reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Event(breaks[0].id)));
    }
    #[test]
    fn a_commission_customers_nerve_v_withdrawal_cannot_break_an_unearned_payment() {
        let (mut world,promise,item,handover,window)=a_ready_commission_customer_waiting_for_an_absent_maker();let (customer,maker)=(PlayerId(1),PlayerId(0));
        world.players[customer.index()].nerve.stress=97;
        // An unarmed repeat crossing still causes scalar withdrawal and its
        // recursive duty failure, without selecting another permanent gift.
        world.players[customer.index()].nerve.course.armed&=!(1<<4);
        assert_eq!(world.nerve_level(customer),4);assert!(!world.withdrawn(&world.players[customer.index()]));
        let wallets=(world.players[customer.index()].wallet,world.players[maker.index()].wallet);let events=world.chronicle.len();world.move_clock(window.end);world.deadline(promise);
        assert_eq!(world.nerve_level(customer),5);assert!(world.withdrawn(&world.players[customer.index()]));
        assert_eq!(world.standing.commitments.get(promise.index()).expect("commitment ID is valid").obligations.iter().map(|duty|duty.status.clone()).collect::<Vec<_>>(),vec![OStatus::Void,OStatus::Broken(BreakReason::NoShow),OStatus::Void,OStatus::Void]);
        assert_eq!((world.players[customer.index()].wallet,world.players[maker.index()].wallet),wallets);assert_eq!(world.items[item.index()].owner,ItemOwner::Player(customer));world.validate_bundle(customer,&handover).unwrap();world.ledger.validate(&world.ledger_holdings()).unwrap();
        let broken=world.content.deeds.iter().find(|deed|deed.name=="broken-word").unwrap().id;assert_eq!(world.players[customer.index()].renown.deeds.get(broken.index()).copied().unwrap_or(0),0);
        let breaks:Vec<_>=world.chronicle.range(events..).filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::CommitmentBroken)).collect();
        assert_eq!(breaks.len(),1);assert_eq!(breaks[0].actors.first(),Some(&maker));assert_eq!(breaks[0].commitment,Some(promise));
        let strain=world.chronicle.range(events..).find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::NerveStrained)&&event.actors.first()==Some(&customer)).unwrap();assert!(strain.reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Event(breaks[0].id)));
    }
    #[test]
    fn exchanges_conserve_money_and_finish_exactly_once_across_amounts() {
        for amount in (0..=300).step_by(13) {
            let mut w=fixture();w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount}]},want:Bundle {goods:Vec::new()},at:LocationId(0),window:window()},None).unwrap();reply_latest(&mut w,PlayerId(1));w.time=SimTime(10);w.settle_commitments(PlayerId(0));let terminal=w.standing.commitments.get(0).expect("commitment ID is valid").obligations.clone();w.time=SimTime(100);w.deadline(CommitmentId(0));assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations,terminal);assert_eq!(w.players[0].wallet,300-amount);assert_eq!(w.players[1].wallet,300+amount);w.queue.retain(|(time,_),_|*time>=w.time);w.validate_invariants().unwrap();
        }
    }

    #[test]
    fn a_kept_or_broken_word_cites_the_proposal_it_answers() {
        let mut w=fixture();w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(200),end:SimTime(300)}},None).unwrap();reply_latest(&mut w,PlayerId(1));
        let promise=w.standing.commitments.last().unwrap().id;
        let proposal=w.standing.commitments.get(promise.index()).expect("commitment ID is valid").receipt.expect("the proposal is the promise's first event");
        assert_eq!(w.content.runtime.chronicle_name(w.chronicle[proposal.index()].kind),Some(ChronicleName::CommitmentProposed));
        w.time=SimTime(250);
        w.terminal_obligation(promise,0,OStatus::Met);w.terminal_obligation(promise,1,OStatus::Broken(BreakReason::NoShow));
        for name in [ChronicleName::CommitmentKept,ChronicleName::CommitmentBroken] {
            let ended:Vec<_>=w.chronicle.iter().filter(|event|w.content.runtime.chronicle_name(event.kind)==Some(name)).collect();
            assert_eq!(ended.len(),1);
            assert!(ended[0].reasons.iter().any(|reason|reason.reference==a2_protocol::ReasonRef::Commitment(promise)),"{name:?} cites the promise's proposal");
        }
    }
    #[test]
    fn leaving_a_raid_cites_the_muster_that_formed_it() {
        let mut world=fixture();world.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(200),end:SimTime(300)}},None).unwrap();let signup=world.standing.commitments.get(0).expect("commitment ID is valid").id;
        let muster=world.record(Receipt::RaidFormed {raiders:vec![PlayerId(0),PlayerId(1)].into_iter().collect(),signup,size:2},LocationId(0));
        world.raids.push(Raid {id:RaidId(0),leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],active:true,muster:Some(muster),boss:BossId(0),loot_cursor:0});
        world.players[0].raid=Some(RaidId(0));world.players[1].raid=Some(RaidId(0));
        world.time=SimTime(10);world.leave_raid(PlayerId(1),RaidId(0));
        let left=world.chronicle.iter().find(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::RaidLeft)).unwrap();
        assert_eq!(left.reasons.iter().map(|reason|reason.reference.clone()).collect::<Vec<_>>(),vec![a2_protocol::ReasonRef::Event(muster)],"the muster is the one cause");
    }
    #[test]
    fn refusal_preserves_the_memory_and_original_break_event_as_reasons() {
        let mut w=fixture();w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(200),end:SimTime(300)}},None).unwrap();reply_latest(&mut w,PlayerId(1));let promise=w.standing.commitments.last().unwrap().id;let cause=w.record(Receipt::CommitmentBroken {breaker:PlayerId(0),wronged:vec![PlayerId(1)].into_iter().collect(),promise},LocationId(0));w.relation_effect(PlayerId(1),PlayerId(0),RelRuleName::CommitmentBroken,cause,None);
        w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();let message=*w.players[1].standing.inbox.last().unwrap();
        // The two are otherwise warm enough to meet, and the bar sits just above the score the memory leaves: the break decides the answer.
        w.players[1].relations.iter_mut().find(|edge|edge.to==PlayerId(0)).unwrap().affinity=a2_base::Signed::new(600);
        let scored=crate::agent::trace(&w.observe(PlayerId(1)),&w.content).proposals.last().unwrap().utility;
        std::sync::Arc::make_mut(&mut w.content).tuning.proposal_threshold=(scored+1).try_into().unwrap();
        w.reply(PlayerId(1),message,false).unwrap();
        let refusal=w.chronicle.iter().find(|e|w.content.chronicle_kinds[e.kind.index()].name=="commitment-refused").unwrap();assert!(refusal.reasons.iter().any(|r|matches!(r.reference,a2_protocol::ReasonRef::Memory {..})));assert!(refusal.reasons.iter().any(|r|r.reference==a2_protocol::ReasonRef::Event(cause)));
    }

    #[test]
    fn a_refusal_still_cites_what_a_memory_was_of_after_its_slot_is_reused() {
        let mut w=fixture();let (asker,refuser)=(PlayerId(0),PlayerId(1));
        w.propose(asker,refuser,Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(200),end:SimTime(300)}},None).unwrap();reply_latest(&mut w,refuser);let promise=w.standing.commitments.last().unwrap().id;
        let broke=|w:&mut World|{let event=w.record(Receipt::CommitmentBroken {breaker:asker,wronged:vec![refuser].into_iter().collect(),promise},LocationId(0));w.relation_effect(refuser,asker,RelRuleName::CommitmentBroken,event,None);event};
        let first=broke(&mut w);
        w.propose(asker,refuser,Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();let message=*w.players[refuser.index()].standing.inbox.last().unwrap();
        w.reply(refuser,message,false).unwrap();
        let refusal=w.chronicle.iter().rev().find(|e|w.content.chronicle_kinds[e.kind.index()].name=="commitment-refused").unwrap().id;
        let cited=|w:&World|w.chronicle[refusal.index()].reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(event)=>Some(event),_=>None}).collect::<Vec<_>>();
        // Nothing but the memory weighed against meeting, so the event it was of is the refusal's one cause, whether or not it decided the answer.
        assert_eq!(w.chronicle[refusal.index()].reasons.iter().filter(|reason|matches!(reason.reference,a2_protocol::ReasonRef::Memory {about,slot:0} if about==asker)).count(),1);
        assert_eq!(cited(&w),vec![first]);
        // Four more breaks fill the four slots and push the first one out: slot 0 now holds another event.
        let later:Vec<_>=(0..4).map(|_|broke(&mut w)).collect();
        let held:Vec<_>=w.players[refuser.index()].relations.iter().find(|tie|tie.to==asker).unwrap().memories.iter().map(|memory|memory.event).collect();
        assert_eq!(held,later);assert_ne!(held[0],first);
        assert_eq!(cited(&w),vec![first],"the record names the event, not the slot");
    }

    /// `hearer` hears of six deeds of `about` from the third person, each in its own talk.
    fn hears_of_deeds(world:&mut World,hearer:PlayerId,about:PlayerId,at:LocationId) {
        let kind=world.content.runtime.fact(FactName::Deed).unwrap();
        let deeds:Vec<_>=world.content.deeds.iter().map(|deed|deed.id).take(6).collect();
        for (count,deed) in deeds.iter().enumerate() {
            let talk=world.record(Receipt::Conversation {speaker:PlayerId(2),partner:hearer},at);
            world.learn_with_causes(hearer,Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:about.0,b:u32::from(deed.0)},value:i32::try_from(count).unwrap()+1,confidence:Permille::new(900),source:Source::Told(PlayerId(2)),hops:1,learned:world.time,contested:false},&[talk]);
        }
    }

    #[test]
    fn a_refusal_that_weighed_all_it_can_keeps_exactly_eight_causes() {
        let (mut world,at,window,_)=known_help_recipient();let (asker,refuser)=(PlayerId(0),PlayerId(1));
        hears_of_deeds(&mut world,refuser,asker,at);
        // Four broken promises fill what the refuser remembers of the asker, and the refuser is on a plan of their own.
        world.propose(asker,refuser,Proposal::Meet {at,window:window.clone()},None).unwrap();reply_latest(&mut world,refuser);let promise=world.standing.commitments.last().unwrap().id;
        for _ in 0..4 {let event=world.record(Receipt::CommitmentBroken {breaker:asker,wronged:vec![refuser].into_iter().collect(),promise},at);world.relation_effect(refuser,asker,RelRuleName::CommitmentBroken,event,None);}
        let adoption=world.record(Receipt::IntentionChange {planner:refuser,active:1,method:None},at);
        world.players[refuser.index()].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:a2_base::FixedVec::new(),last_step_at:SimTime::ZERO,assumptions:a2_base::FixedVec::new(),utility:0,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:a2_base::FixedVec::new()}).into();
        world.players[refuser.index()].mind.intention.record_adoption(adoption);
        world.propose(asker,refuser,Proposal::Meet {at,window:Window {start:window.end.plus_minutes(60),end:window.end.plus_minutes(120)}},None).unwrap();let message=*world.players[refuser.index()].standing.inbox.last().unwrap();
        world.reply(refuser,message,false).unwrap();
        let refusal=world.chronicle.iter().rev().find(|e|world.content.chronicle_kinds[e.kind.index()].name=="commitment-refused").unwrap();
        let cited:Vec<_>=refusal.reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(event)=>Some(event),_=>None}).collect();
        let kinds=|name:&str|cited.iter().filter(|event|world.content.chronicle_kinds[world.chronicle[event.index()].kind.index()].name==name).count();
        assert_eq!((cited.len(),kinds("commitment-broken"),kinds("fact-learned"),kinds("intention-change")),(8,4,3,1),"four memories, three learnings and the plan: the whole of what a refusal can cite");
    }

    #[test]
    fn a_refusal_cites_where_the_three_heaviest_beliefs_about_the_asker_were_learned() {
        let (mut world,at,window,_)=known_help_recipient();let (asker,refuser)=(PlayerId(0),PlayerId(1));
        hears_of_deeds(&mut world,refuser,asker,at);
        world.propose(asker,refuser,Proposal::Meet {at,window},None).unwrap();let message=*world.players[refuser.index()].standing.inbox.last().unwrap();
        world.reply(refuser,message,false).unwrap();
        let refusal=world.chronicle.iter().rev().find(|e|world.content.chronicle_kinds[e.kind.index()].name=="commitment-refused").unwrap();
        let mut weighed:Vec<(u32,FactKey)>=refusal.reasons.iter().filter_map(|reason|match &reason.reference {a2_protocol::ReasonRef::Belief(fact)=>Some((reason.weight.unsigned_abs(),FactKey::from(fact))),_=>None}).collect();
        assert!(weighed.len()>3,"more beliefs weighed than the answer names: {weighed:?}");
        weighed.sort_by_key(|(weight,key)|(std::cmp::Reverse(*weight),*key));
        let learned=|key:&FactKey|world.players[refuser.index()].beliefs.iter().find(|belief|belief.key==*key).unwrap().learned_event.expect("a followed kind records its learning");
        let cited:Vec<_>=refusal.reasons.iter().filter_map(|reason|match reason.reference {a2_protocol::ReasonRef::Event(event)=>Some(event),_=>None}).collect();
        assert_eq!(cited,weighed[..3].iter().map(|(_,key)|learned(key)).collect::<Vec<_>>(),"the three heaviest, heaviest first, ties to the lower fact");
        for (_,key) in &weighed[3..] {assert!(!cited.contains(&learned(key)),"a lighter belief is weighed and not cited");}
        assert!(cited.iter().all(|event|world.content.chronicle_kinds[world.chronicle[event.index()].kind.index()].name=="fact-learned"));
    }

    #[test]
    fn commitment_references_are_bounded_while_terminal_history_is_preserved() {
        let mut w=fixture();for _ in 0..8 {w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();}
        let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None),Err(Failure::InvalidParams));assert_eq!(w.snapshot(),before);
        w.time=SimTime(100);for raw in 0..8 {w.deadline(CommitmentId(raw));}w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(110),end:SimTime(120)}},None).unwrap();assert_eq!(w.standing.commitments.len(),9);assert_eq!(w.players[0].standing.commitments,vec![CommitmentId(8)]);assert_eq!(w.players[1].standing.commitments,vec![CommitmentId(8)]);
    }

    #[test]
    fn terminal_attendance_result_survives_compaction_while_referenced_by_current_intention() {
        for step in 0..3 {
            let mut w=fixture();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();for _ in 0..7 {w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();}
            w.time=SimTime(100);for raw in 0..8 {w.deadline(CommitmentId(raw));}assert!(w.raids.is_empty());assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").obligations[0].status,OStatus::Met);
            w.players[0].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step,steps:[a2_protocol::BoundStep::Attend {commitment:CommitmentId(0)},a2_protocol::BoundStep::Action(Action::Travel {to:LocationId(1)}),a2_protocol::BoundStep::Action(Action::FightBoss)].into(),last_step_at:w.time,assumptions:a2_base::FixedVec::new(),utility:1,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:a2_base::FixedVec::new()}).into();
            let next=Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(110),end:SimTime(120)}};w.propose(PlayerId(0),PlayerId(1),next.clone(),None).unwrap();assert_eq!(w.players[0].standing.commitments,vec![CommitmentId(0),CommitmentId(8)]);assert_eq!(w.players[1].standing.commitments,(1..9).map(CommitmentId).collect::<Vec<_>>());
            let view=w.observe(PlayerId(0));assert!(view.me.raid.is_none());assert_eq!(view.commitments.iter().find(|c|c.id==CommitmentId(0)).unwrap().state,a2_protocol::CommitmentState::Kept);assert_eq!(w.standing.commitments.len(),9);
            for _ in 0..6 {w.propose(PlayerId(0),PlayerId(1),next.clone(),None).unwrap();}assert_eq!(w.players[0].standing.commitments.len(),8);w.players[0].mind.intention=Default::default();w.propose(PlayerId(0),PlayerId(1),next,None).unwrap();assert_eq!(w.players[0].standing.commitments,(8..16).map(CommitmentId).collect::<Vec<_>>());assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);w.queue.retain(|(at,_),_|*at>=w.time);w.validate_invariants().unwrap();
        }
    }

    #[test]
    fn active_work_and_intention_referenced_terminal_results_share_the_reference_limit() {
        let mut w=fixture();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();let next=Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(110),end:SimTime(120)}};for _ in 0..7 {w.propose(PlayerId(0),PlayerId(1),next.clone(),None).unwrap();}
        w.time=SimTime(40);w.open_commitment(CommitmentId(0));assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);w.players[0].mind.intention=Some(a2_protocol::IntentionStatus {goal:0,method:MethodId(0),step:0,steps:[a2_protocol::BoundStep::Attend {commitment:CommitmentId(0)}].into(),last_step_at:w.time,assumptions:a2_base::FixedVec::new(),utility:1,started:SimTime::ZERO,protected_until:SimTime::ZERO,failures:0,reasons:a2_base::FixedVec::new()}).into();
        let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(1),next,None),Err(Failure::InvalidParams));assert_eq!(w.snapshot(),before);w.queue.retain(|(at,_),_|*at>=w.time);w.validate_invariants().unwrap();
    }

    #[test]
    fn receiver_capacity_is_checked_before_any_exchange_good_moves() {
        let mut w=fixture();w.players[0].inventory.insert(ItemKindId(1),1);w.players[1].inventory.insert(ItemKindId(1),u16::MAX-1);w.ledger.item_source(ItemKindId(1),crate::ledger::Source::Birth,u64::from(u16::MAX));
        w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give:Bundle {goods:vec![Good::Col {amount:10},Good::Items {kind:ItemKindId(1),qty:1}]},want:Bundle {goods:Vec::new()},at:LocationId(0),window:window()},None).unwrap();reply_latest(&mut w,PlayerId(1));w.players[1].inventory.insert(ItemKindId(1),u16::MAX);w.ledger.item_source(ItemKindId(1),crate::ledger::Source::Birth,1);w.time=SimTime(10);w.settle_commitments(PlayerId(0));assert_eq!(w.players[0].wallet,300);assert_eq!(w.players[1].wallet,300);assert_eq!(w.players[0].inventory[&ItemKindId(1)],1);assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Open);w.queue.retain(|(time,_),_|*time>=w.time);w.validate_invariants().unwrap();
    }

    #[test]
    fn simultaneous_exchange_frees_outgoing_capacity_before_receiving() {
        let mut w=fixture();for p in [PlayerId(0),PlayerId(1)] {w.players[p.index()].inventory.insert(ItemKindId(1),u16::MAX);w.ledger.item_source(ItemKindId(1),crate::ledger::Source::Birth,u64::from(u16::MAX));}
        let bundle=Bundle {goods:vec![Good::Items {kind:ItemKindId(1),qty:1}]};w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give:bundle.clone(),want:bundle,at:LocationId(0),window:window()},None).unwrap();reply_latest(&mut w,PlayerId(1));w.time=SimTime(10);w.settle_commitments(PlayerId(0));assert_eq!(w.players[0].inventory[&ItemKindId(1)],u16::MAX);assert_eq!(w.players[1].inventory[&ItemKindId(1)],u16::MAX);assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);w.queue.retain(|(time,_),_|*time>=w.time);w.validate_invariants().unwrap();
    }
    #[test]
    fn proposing_goods_to_full_receiver_fails_without_mutating() {
        let mut w=fixture();w.players[0].inventory.insert(ItemKindId(1),1);w.players[1].inventory.insert(ItemKindId(1),u16::MAX);let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give:Bundle {goods:vec![Good::Items {kind:ItemKindId(1),qty:1}]},want:Bundle {goods:Vec::new()},at:LocationId(0),window:window()},None),Err(Failure::InvalidParams));assert_eq!(w.snapshot(),before);
    }

    #[test]
    fn party_join_during_travel_waits_without_retroactive_travel_rewards() {
        let mut w=fixture();std::sync::Arc::make_mut(&mut w.content).edges.push(EdgeDef {id:EdgeId(0),from:LocationId(0),to:LocationId(1),minutes:60,hidden:false,encounter_rate:0,difficulty:0,opens:a2_content::Opens::Always});let chronicle_kind=ChronicleKindId(w.content.chronicle_kinds.len() as u16);std::sync::Arc::make_mut(&mut w.content).chronicle_kinds.push(ChronicleKindDef {id:chronicle_kind,name:"travel-arrived".into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema("travel-arrived"),consequences:crate::tests::shipped_consequences("travel-arrived")});std::sync::Arc::make_mut(&mut w.content).resolve_runtime().unwrap();
        w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Travel {to:LocationId(1)}});w.time=SimTime(10);w.join_party(PlayerId(0),PlayerId(2)).unwrap();
        assert_eq!(w.parties[0].members,vec![PlayerId(0),PlayerId(1)]);assert_eq!(w.players[2].party,None);assert!(matches!(w.players[2].activity.as_ref().map(|a|&a.action),Some(Action::Wait {..})));
        w.time=SimTime(60);w.complete_episode(PlayerId(0));assert_eq!(w.players[2].body.location,LocationId(0));assert!(w.players[2].last_outcome.as_ref().is_none_or(|o|!matches!(o.action,Action::Travel {..})));assert_eq!(w.parties[0].members,vec![PlayerId(0),PlayerId(1)]);
    }
    #[test]
    fn raid_suspends_existing_party_and_restores_it_on_dissolution() {
        let mut w=fixture();w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();w.propose(PlayerId(1),PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));w.time=SimTime(40);w.open_commitment(CommitmentId(0));
        assert_eq!(w.players[0].party,Some(PartyId(0)));assert_eq!(w.players[1].party,Some(PartyId(0)));assert!(w.parties[0].suspended);w.dissolve_raid(RaidId(0));assert!(!w.parties[0].suspended);assert!(w.raids[0].members.iter().all(|p|w.players[p.index()].raid.is_none()));assert_eq!(w.group_members(PlayerId(0)),vec![PlayerId(0),PlayerId(1)]);
    }
    #[test]
    fn a_raid_hunt_with_a_suspended_party_records_every_raider() {
        for (count,raid) in [(6u32,false),(3,true),(7,true),(48,true)] {
            let mut content=fixture().content.as_ref().clone();
            content.population.count=u16::try_from(count).unwrap();content.names=(0..count).map(|id|format!("Player {id}")).collect();
            for name in ["hunt","party-hunt"] {
                let id=ChronicleKindId(u16::try_from(content.chronicle_kinds.len()).unwrap());
                content.chronicle_kinds.push(ChronicleKindDef {id,name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});
            }
            let mut world=World::new(&content,&a2_battle::BattlePack::default(),1);world.queue.clear();
            world.join_party(PlayerId(0),PlayerId(1)).unwrap();
            if raid {
                world.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
                for raw in 1..count {
                    world.propose(PlayerId(raw),PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();
                    reply_latest(&mut world,PlayerId(0));
                }
                world.time=SimTime(40);world.open_commitment(CommitmentId(0));
                assert!(world.parties[0].suspended);
                assert_eq!(world.raids[0].members.len(),usize::try_from(count).unwrap());
            } else {
                for raw in 2..count {world.join_party(PlayerId(0),PlayerId(raw)).unwrap();}
                world.time=SimTime(40);
            }
            let content=std::sync::Arc::make_mut(&mut world.content);
            content.locations[0].safe=false;content.locations[0].encounter_table=Some(EncounterTableId(0));
            content.encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"quiet field".into(),groups:Vec::new()});
            content.resolve_runtime().unwrap();
            assert!(world.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Hunt {hours:1}}).action_failure.is_none());
            world.time=SimTime(100);world.complete_episode(PlayerId(0));
            let receipt=world.chronicle.iter().rev().find(|receipt|matches!(world.content.chronicle_kinds[receipt.kind.index()].name.as_str(),"party-hunt"|"hunt-episode")).unwrap();
            assert_eq!(world.content.chronicle_kinds[receipt.kind.index()].name,if raid {"hunt-episode"}else{"party-hunt"});
            assert_eq!(receipt.actors,(0..count).map(PlayerId).collect::<Vec<_>>());
            assert_eq!(world.parties[0].hunts,u32::from(!raid));
        }
    }
    #[test]
    fn absent_organizer_raid_uses_highest_peer_respect_then_lowest_id() {
        let mut w=fixture();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();for p in [PlayerId(1),PlayerId(2)] {w.propose(p,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}w.players[0].body.location=LocationId(1);w.players[1].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(2),familiarity:Permille::ZERO,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ONE,friend:false,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});w.time=SimTime(40);w.open_commitment(CommitmentId(0));assert_eq!(w.raids[0].leader,PlayerId(2));assert_eq!(w.raids[0].members,vec![PlayerId(1),PlayerId(2)]);
    }
    #[test]
    fn leaving_raid_below_minimum_dissolves_it_and_restores_parties() {
        let mut w=fixture();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();w.propose(PlayerId(1),PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));w.time=SimTime(40);w.open_commitment(CommitmentId(0));w.leave_party(PlayerId(1));assert!(!w.raids[0].active);assert!(w.players.iter().all(|p|p.raid.is_none()));
    }

    #[test]
    fn deferred_party_join_attaches_only_after_current_episode_and_accounts_wait() {
        let mut w=fixture();w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();assert!(w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());w.time=SimTime(10);w.join_party(PlayerId(0),PlayerId(2)).unwrap();assert_eq!(w.players[2].party,None);w.time=SimTime(60);w.complete_episode(PlayerId(0));assert_eq!(w.players[2].party,Some(PartyId(0)));assert_eq!(w.players[2].cognition.waking_minutes,50);assert_eq!(w.players[2].last_outcome.as_ref().unwrap().action,Action::Wait {minutes:50});assert!(w.parties[0].pending_members.is_empty());
    }
    #[test]
    fn a_message_does_not_wake_who_waits_to_join_a_party() {
        let mut w=fixture();w.announce_raid(PlayerId(2),BossId(0),LocationId(0),window()).unwrap();
        w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();
        w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});w.time=SimTime(10);
        w.join_party(PlayerId(0),PlayerId(2)).unwrap();assert!(w.waiting_to_join(PlayerId(2)));
        let generation=w.players[2].wake_gen;w.decision_queue.clear();
        w.send_proposal_message(PlayerId(1),PlayerId(2),CommitmentId(0));
        assert!(w.players[2].activity.is_some(),"the wait for the party goes on");
        assert_eq!(w.players[2].wake_gen,generation);
        assert!(w.decision_queue.is_empty());
        assert!(w.players[2].standing.inbox.len()==1,"the message waits to be read");
    }
    #[test]
    fn who_waits_to_join_a_party_is_read_from_the_listed_parties_as_from_them_all() {
        let scan=|w:&World,player:PlayerId|w.parties.iter().any(|party|party.pending_members.contains(&player));
        let agree=|w:&World|for raw in 0..3 {assert_eq!(w.waiting_to_join(PlayerId(raw)),scan(w,PlayerId(raw)),"player {raw}");};
        let mut w=fixture();agree(&w);
        w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();agree(&w);
        w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});w.time=SimTime(10);
        w.join_party(PlayerId(0),PlayerId(2)).unwrap();agree(&w);assert!(w.waiting_to_join(PlayerId(2)));
        // A restored world has listed nothing and reads every party.
        let restored=World::restore(&w.content,&a2_battle::BattlePack::default(),&w.snapshot()).unwrap();agree(&restored);assert!(restored.waiting_to_join(PlayerId(2)));
        w.time=SimTime(60);w.complete_episode(PlayerId(0));agree(&w);assert!(!w.waiting_to_join(PlayerId(2)));
    }
    #[test]
    fn repeated_join_at_episode_boundary_stays_pending_until_completion_without_roster_overlap() {
        let mut w=fixture();w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});w.time=SimTime(10);w.join_party(PlayerId(0),PlayerId(2)).unwrap();w.time=SimTime(60);w.join_party(PlayerId(0),PlayerId(2)).unwrap();
        assert_eq!(w.parties[0].members,vec![PlayerId(0),PlayerId(1)]);assert_eq!(w.parties[0].pending_members,vec![PlayerId(2)]);assert_eq!(w.players[2].party,None);w.queue.retain(|(at,_),_|*at>=w.time);w.validate_invariants().unwrap();w.complete_episode(PlayerId(0));assert_eq!(w.parties[0].members,vec![PlayerId(0),PlayerId(1),PlayerId(2)]);assert!(w.parties[0].pending_members.is_empty());assert_eq!(w.players[2].cognition.waking_minutes,50);w.validate_invariants().unwrap();
    }
    #[test]
    fn pending_recruit_is_released_when_last_party_member_dies_before_attachment() {
        let mut w=fixture();w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});w.time=SimTime(10);w.join_party(PlayerId(0),PlayerId(1)).unwrap();
        assert_eq!(w.parties[0].members,vec![PlayerId(0)]);assert_eq!(w.parties[0].pending_members,vec![PlayerId(1)]);assert_eq!(w.players[1].party,None);assert_eq!(w.players[1].activity.as_ref().unwrap().ends,SimTime(60));
        w.time=SimTime(60);let event=w.record(Receipt::Death {who:PlayerId(0),cause:DeathCause::Combatant(Combatant::Monster(MonsterId(0))),danger:None,believed_danger:None},LocationId(0));w.players[0].life=Life::Dead {at:w.time,event};w.players[0].body.hp=0;w.players[0].activity=None;let events=w.chronicle.len();let hp=w.players[1].body.hp;let xp=w.players[1].body.xp;
        assert!(w.activate_party_joins(PartyId(0)).is_empty());assert!(!w.parties[0].active);assert!(w.parties[0].members.is_empty());assert!(w.parties[0].pending_members.is_empty());assert_eq!(w.players[1].party,None);assert!(w.players[1].activity.is_none());assert_eq!(w.players[1].body.hp,hp);assert_eq!(w.players[1].body.xp,xp);assert_eq!(w.players[1].last_outcome.as_ref().unwrap().minutes,50);assert_eq!(w.players[1].cognition.waking_minutes,50);
        assert!(w.chronicle.range(events..).all(|event|w.content.chronicle_kinds[event.kind.index()].name!="party-formed"));assert!(w.queue.iter().any(|((at,_),event)|*at==w.time&&matches!(event,EventKind::Wake {player,generation} if *player==PlayerId(1)&&*generation==w.players[1].wake_gen)));w.queue.retain(|(at,_),_|*at>=w.time);w.validate_invariants().unwrap();
    }
    #[test]
    fn pending_recruit_attaches_to_living_successor_without_dead_party_actors() {
        let mut w=fixture();w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});w.time=SimTime(10);w.join_party(PlayerId(0),PlayerId(2)).unwrap();
        w.time=SimTime(60);let event=w.record(Receipt::Death {who:PlayerId(0),cause:DeathCause::Combatant(Combatant::Monster(MonsterId(0))),danger:None,believed_danger:None},LocationId(0));w.players[0].life=Life::Dead {at:w.time,event};w.players[0].body.hp=0;w.players[0].activity=None;w.players[1].activity=None;let events=w.chronicle.len();
        assert_eq!(w.activate_party_joins(PartyId(0)),vec![PlayerId(2)]);assert_eq!(w.parties[0].leader,PlayerId(1));assert_eq!(w.parties[0].members,vec![PlayerId(1),PlayerId(2)]);assert_eq!(w.players[2].party,Some(PartyId(0)));assert_eq!(w.players[2].last_outcome.as_ref().unwrap().action,Action::Wait {minutes:50});
        let formed=w.chronicle.range(events..).find(|event|w.content.chronicle_kinds[event.kind.index()].name=="party-formed").unwrap();assert_eq!(formed.actors,vec![PlayerId(1),PlayerId(2)]);w.queue.retain(|(at,_),_|*at>=w.time);w.validate_invariants().unwrap();
    }
    // A party that formed and was left again without doing anything is a different story from one that hunted
    // together, and a leaving that leaves one person alone ended the party where a leaving from three did not.
    #[test]
    fn a_party_left_records_the_hunts_it_made_and_whether_the_leaving_ended_it() {
        let left=|w:&World|{let event=w.chronicle.iter().rev().find(|event|w.content.chronicle_kinds[event.kind.index()].name=="party-left").unwrap();(event.actors.clone(),event.value,event.second)};
        let mut pair=fixture();pair.join_party(PlayerId(0),PlayerId(1)).unwrap();pair.leave_party(PlayerId(1));
        assert_eq!(left(&pair),(vec![PlayerId(1)],0,Some(1)),"a pair that never hunted came apart");
        let mut trio=fixture();trio.join_party(PlayerId(0),PlayerId(1)).unwrap();trio.join_party(PlayerId(0),PlayerId(2)).unwrap();
        let party=trio.players[0].party.unwrap();trio.parties[party.index()].hunts=3;
        trio.leave_party(PlayerId(2));
        assert_eq!(left(&trio),(vec![PlayerId(2)],3,Some(0)),"a party of three carried on, with the hunts it had made");
        trio.leave_party(PlayerId(1));
        assert_eq!(left(&trio),(vec![PlayerId(1)],3,Some(1)),"the second leaving left one alone");
    }
    #[test]
    fn departure_of_party_leader_transfers_episode_wake_to_remaining_member() {
        let mut w=fixture();w.join_party(PlayerId(0),PlayerId(1)).unwrap();w.queue.clear();w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}});w.time=SimTime(10);w.leave_party(PlayerId(0));assert_eq!(w.players[1].party,None);assert!(w.queue.iter().any(|((at,_),event)|*at==SimTime(60)&&matches!(event,EventKind::Wake {player,generation} if *player==PlayerId(1)&&*generation==w.players[1].wake_gen)));w.time=SimTime(60);w.complete_episode(PlayerId(1));assert!(w.players[1].activity.is_none());assert_eq!(w.players[1].cognition.waking_minutes,60);
    }
    #[test]
    fn idle_follower_wait_after_join_keeps_a_future_review_without_an_episode() {
        let mut world=native_fixture();world.propose(PlayerId(0),PlayerId(1),Proposal::PartyInvite,None).unwrap();
        let message=world.players[1].standing.inbox[0];
        let report=world.apply(PlayerId(1),a2_protocol::Turn {acts:vec![a2_protocol::Act::Reply {message,accept:true}],action:Action::Wait {minutes:60}});
        assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
        assert_eq!(world.players[1].party,world.players[0].party);assert!(world.players[1].activity.is_none());assert!(world.players[0].activity.is_none());
        assert!(world.queue.iter().any(|((at,_),event)|*at==SimTime(60)&&matches!(event,EventKind::Wake {player,generation} if *player==PlayerId(1)&&*generation==world.players[1].wake_gen)),"an idle follower needs a later review even though its wait is only an acknowledgement");
        let decisions=world.players[1].cognition.decisions;world.run_until(SimTime(60));
        assert!(world.players[1].cognition.decisions>decisions,"the retained wake must deliver an independent follower decision");
        if let Some(leader)=world.group_leader(PlayerId(1)).filter(|leader|*leader!=PlayerId(1))&&let Some(activity)=world.players[1].activity.as_ref() {
            assert_eq!(world.players[leader.index()].activity.as_ref().map(|shared|shared.id),Some(activity.id),"a follower's activity must still belong to its leader");
        }
    }
    #[test]
    fn idle_follower_review_replaces_generation_and_rejects_zero_wait() {
        let mut world=fixture();world.join_party(PlayerId(0),PlayerId(1)).unwrap();world.queue.clear();
        let prior=world.players[1].wake_gen;
        assert!(world.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:600}}).action_failure.is_none());
        let generation=world.players[1].wake_gen;assert!(generation>prior);
        assert!(world.queue.iter().any(|((at,_),event)|*at==SimTime(240)&&matches!(event,EventKind::Wake {player,generation:held} if *player==PlayerId(1)&&*held==generation)));
        assert_eq!(world.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:0}}).action_failure,Some(Failure::InvalidParams));
        assert_eq!(world.players[1].wake_gen,generation);assert!(world.players[1].activity.is_none());
        assert!(world.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:30}}).action_failure.is_none());
        assert!(world.players[1].wake_gen>generation);
        assert_eq!(world.queue.values().filter(|event|matches!(event,EventKind::Wake {player,generation} if *player==PlayerId(1)&&*generation==world.players[1].wake_gen)).count(),1);
    }
    #[test]
    fn joining_an_idle_leader_keeps_its_imminent_decision() {
        let mut world=native_fixture();let generation=world.players[0].wake_gen;
        world.schedule(SimTime(20),EventKind::Wake {player:PlayerId(0),generation});
        world.join_party(PlayerId(0),PlayerId(1)).unwrap();
        assert_eq!(world.players[0].wake_gen,generation);
        assert!(world.queue.iter().any(|((at,_),event)|*at==SimTime(20)&&matches!(event,EventKind::Wake {player,generation:held} if *player==PlayerId(0)&&*held==generation)));
        let decisions=world.players[0].cognition.decisions;world.run_until(SimTime(20));assert!(world.players[0].cognition.decisions>decisions);
    }
    #[test]
    fn raid_departure_outside_a_turn_retains_a_future_leaver_review() {
        let mut world=fixture();let raid=RaidId(0);
        world.raids.push(Raid {id:raid,leader:PlayerId(0),members:vec![PlayerId(0),PlayerId(1)],active:true,muster:None,boss:BossId(0),loot_cursor:0});
        for player in [PlayerId(0),PlayerId(1)] {world.players[player.index()].raid=Some(raid);}
        assert!(world.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        let peer_episode=world.players[0].activity.clone();world.time=SimTime(10);world.leave_raid(PlayerId(1),raid);
        assert_eq!(world.players[0].activity,peer_episode);assert!(world.players[1].activity.is_none());assert!(world.players[1].party.is_none());
        assert!(world.queue.iter().any(|((at,_),event)|*at>world.time&&*at<=SimTime(250)&&matches!(event,EventKind::Wake {player,generation} if *player==PlayerId(1)&&*generation==world.players[1].wake_gen)),"a raid leaver without a suspended party needs its own later review");
    }
    #[test]
    fn a_raid_that_breaks_up_in_the_lords_room_does_not_go_at_him_one_by_one() {
        let mut world=fixture();let raid=RaidId(0);
        std::sync::Arc::make_mut(&mut world.content).bosses[0].raid_min_size=3;
        let everyone=[PlayerId(0),PlayerId(1),PlayerId(2)];
        world.raids.push(Raid {id:raid,leader:PlayerId(0),members:everyone.to_vec(),active:true,muster:None,boss:BossId(0),loot_cursor:0});
        for player in everyone {
            world.players[player.index()].raid=Some(raid);world.players[player.index()].body.location=LocationId(1);
            world.players[player.index()].activity=Some(Activity {id:EpisodeId(0),action:Action::FightBoss,started:SimTime::ZERO,ends:SimTime(180),attribution:Default::default(),expedition:None});
        }
        world.time=SimTime(10);world.leave_raid(PlayerId(2),raid);
        assert!(!world.raids[0].active);
        for player in [PlayerId(0),PlayerId(1)] {
            assert!(world.players[player.index()].activity.is_none(),"{player:?} still makes ready to fight");
            assert!(world.queue.iter().any(|((at,_),event)|*at==world.time&&matches!(event,EventKind::Wake {player:who,generation} if *who==player&&*generation==world.players[player.index()].wake_gen)),"{player:?} thinks again at once");
        }
    }
    #[test]
    fn interrupting_shared_wait_then_losing_the_leader_releases_idle_actors() {
        let mut world=fixture();world.join_party(PlayerId(1),PlayerId(0)).unwrap();world.queue.clear();
        assert!(world.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        world.time=SimTime(10);world.propose(PlayerId(2),PlayerId(0),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();
        assert!(world.players[0].activity.is_none());assert!(world.players[1].activity.is_none());
        world.decision_queue.clear();world.leave_party(PlayerId(1));
        for player in [PlayerId(0),PlayerId(1)] {
            assert!(world.players[player.index()].activity.is_none());assert!(world.players[player.index()].party.is_none());
            assert!(world.queue.iter().any(|((at,_),event)|*at>world.time&&*at<=SimTime(250)&&matches!(event,EventKind::Wake {player:who,generation} if *who==player&&*generation==world.players[player.index()].wake_gen)),"departure must not orphan an idle actor {player:?}");
        }
    }
    #[test]
    fn departure_during_a_shared_episode_keeps_the_leaver_and_peer_live() {
        let mut world=fixture();world.join_party(PlayerId(0),PlayerId(1)).unwrap();world.queue.clear();
        assert!(world.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
        let leader_episode=world.players[0].activity.clone();world.time=SimTime(10);world.leave_party(PlayerId(1));
        assert_eq!(world.players[0].activity,leader_episode);assert!(world.players[1].activity.is_none());
        assert!(world.queue.iter().any(|((at,_),event)|*at==SimTime(60)&&matches!(event,EventKind::Wake {player,generation} if *player==PlayerId(0)&&*generation==world.players[0].wake_gen)));
        assert!(world.queue.iter().any(|((at,_),event)|*at>world.time&&*at<=SimTime(250)&&matches!(event,EventKind::Wake {player,generation} if *player==PlayerId(1)&&*generation==world.players[1].wake_gen)),"a callback can cancel the leaving actor's activity outside its own turn");
    }
    #[test]
    fn tuning_trace_accounts_interrupted_wait_once_at_actual_elapsed_time() {
        let mut world=fixture();world.players[1].activity=Some(Activity {id:EpisodeId(0),action:Action::Wait {minutes:60},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});
        world.enable_tuning_trace().unwrap();world.time=SimTime(10);world.finish_wait(PlayerId(1));world.finish_wait(PlayerId(1));
        let events=world.take_tuning_trace();let rows:Vec<_>=events.iter().filter(|event|matches!(event,crate::tuning_trace::TuningEvent::Episode {player:PlayerId(1),..})).collect();
        assert_eq!(rows.len(),1);assert!(matches!(rows[0],crate::tuning_trace::TuningEvent::Episode {start:SimTime(0),observed_from:SimTime(0),end:SimTime(10),end_reason:EpisodeEnd::Interrupted,..}));
    }
    #[test]
    fn proposal_interrupts_wait_with_elapsed_outcome_and_metrics() {
        let mut w=fixture();w.players[1].activity=Some(Activity {id:EpisodeId(0),action:Action::Wait {minutes:60},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});w.time=SimTime(10);w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();assert!(w.players[1].activity.is_none());assert_eq!(w.players[1].cognition.waking_minutes,10);assert_eq!(w.players[1].last_outcome.as_ref().unwrap().minutes,10);
    }
    #[test]
    fn proposal_interrupts_shared_wait_without_stranding_members_or_the_reply() {
        for recipient in [PlayerId(0),PlayerId(1)] {
            let mut w=fixture();w.join_party(PlayerId(1),PlayerId(0)).unwrap();w.queue.clear();
            assert!(w.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:60}}).action_failure.is_none());
            let generations=[w.players[0].wake_gen,w.players[1].wake_gen];w.time=SimTime(10);
            w.propose(PlayerId(2),recipient,Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();
            for raw in 0..2 {
                assert!(w.players[raw].activity.is_none(),"shared wait member {raw} remains active");
                assert_eq!(w.players[raw].cognition.waking_minutes,10);
                assert_eq!(w.players[raw].last_outcome.as_ref().unwrap().minutes,10);
                assert_eq!(w.players[raw].wake_gen,generations[raw]+1);
            }
            assert_eq!(w.decision_queue,vec![PlayerId(1),PlayerId(0)]);
            let message=w.players[recipient.index()].standing.inbox[0];
            for player in [PlayerId(1),PlayerId(0)] {
                assert_eq!(w.decision_queue.remove(0),player);
                let acts=if player==recipient {vec![a2_protocol::Act::Reply {message,accept:false}]}else{Vec::new()};
                let report=w.apply(player,a2_protocol::Turn {acts,action:Action::Wait {minutes:30}});
                assert!(report.act_failures.is_empty());assert!(report.action_failure.is_none());
            }
            assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Refused);assert!(w.standing.messages[message.index()].read);
            w.time=SimTime(40);w.complete_episode(PlayerId(1));
            for player in w.players.iter().take(2) {assert!(player.activity.is_none());assert_eq!(player.cognition.waking_minutes,40);}
            w.validate_invariants().unwrap();
        }
    }
    #[test]
    fn busy_solo_recipient_gets_party_request_and_joins_only_after_own_episode_completes() {
        for action in [Action::Rest {hours:1},Action::Hunt {hours:1}] {
            let mut w=fixture();std::sync::Arc::make_mut(&mut w.content).tuning.rest_full_hp_minutes=60;
            let name=if matches!(action,Action::Hunt {..}) {std::sync::Arc::make_mut(&mut w.content).locations[0].safe=false;std::sync::Arc::make_mut(&mut w.content).locations[0].encounter_table=Some(EncounterTableId(0));std::sync::Arc::make_mut(&mut w.content).encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"quiet field".into(),groups:Vec::new()});"hunt"}else{"rest"};
            let chronicle_kind=ChronicleKindId(w.content.chronicle_kinds.len() as u16);std::sync::Arc::make_mut(&mut w.content).chronicle_kinds.push(ChronicleKindDef {id:chronicle_kind,name:name.into(),significance:1,magnitude_curve:None,schema:crate::tests::shipped_schema(name),consequences:crate::tests::shipped_consequences(name)});std::sync::Arc::make_mut(&mut w.content).resolve_runtime().unwrap();
            assert!(w.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:action.clone()}).action_failure.is_none());let episode=w.players[1].activity.as_ref().unwrap().id;let generation=w.players[1].wake_gen;w.time=SimTime(10);
            w.propose(PlayerId(0),PlayerId(1),Proposal::PartyInvite,None).unwrap();let message=w.players[1].standing.inbox[0];assert_eq!(w.players[1].activity.as_ref().unwrap().id,episode);assert_eq!(w.players[1].wake_gen,generation);assert!(w.players[1].party.is_none());assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Proposed);
            let before=w.snapshot();assert_eq!(w.reply(PlayerId(1),message,true),Err(Failure::InvalidParams));assert_eq!(w.snapshot(),before);
            w.time=SimTime(60);w.complete_episode(PlayerId(1));assert!(w.players[1].activity.is_none());assert_eq!(w.players[1].last_outcome.as_ref().unwrap().action,action);assert_eq!(w.players[1].last_outcome.as_ref().unwrap().minutes,60);
            w.reply(PlayerId(1),message,true).unwrap();assert_eq!(w.players[0].party,w.players[1].party);assert_eq!(w.parties[0].members,vec![PlayerId(0),PlayerId(1)]);assert_eq!(w.standing.commitments.get(0).expect("commitment ID is valid").phase,CPhase::Closed);assert!(w.players[1].standing.inbox.is_empty());w.queue.retain(|(at,_),_|*at>=w.time);w.validate_invariants().unwrap();
        }
    }
    #[test]
    fn busy_recipient_party_request_keeps_life_location_group_and_capacity_guards() {
        let mut w=fixture();w.players[1].activity=Some(Activity {id:EpisodeId(0),action:Action::Rest {hours:1},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});w.players[1].body.location=LocationId(1);let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(1),Proposal::PartyInvite,None),Err(Failure::TargetUnavailable));assert_eq!(w.snapshot(),before);
        w.players[1].body.location=LocationId(0);w.players[1].life=Life::Dead {at:SimTime::ZERO,event:EventId(0)};let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(1),Proposal::PartyInvite,None),Err(Failure::TargetUnavailable));assert_eq!(w.snapshot(),before);
        let mut w=fixture();w.join_party(PlayerId(1),PlayerId(2)).unwrap();w.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:Action::Rest {hours:1}});let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(1),Proposal::PartyInvite,None),Err(Failure::PartyFull));assert_eq!(w.snapshot(),before);
        let mut w=fixture();w.announce_raid(PlayerId(1),BossId(0),LocationId(0),window()).unwrap();w.propose(PlayerId(2),PlayerId(1),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(1));w.time=SimTime(40);w.open_commitment(CommitmentId(0));w.apply(PlayerId(1),a2_protocol::Turn {acts:Vec::new(),action:Action::Rest {hours:1}});let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(1),Proposal::PartyInvite,None),Err(Failure::NotAtLocation));assert_eq!(w.snapshot(),before);
        let mut content=fixture().content.as_ref().clone();content.population.count=7;content.names=(0..7).map(|id|format!("Player {id}")).collect();let mut w=World::new(&content,&a2_battle::BattlePack::default(),1);w.queue.clear();for raw in 1..6 {w.join_party(PlayerId(0),PlayerId(raw)).unwrap();}w.apply(PlayerId(6),a2_protocol::Turn {acts:Vec::new(),action:Action::Rest {hours:1}});let before=w.snapshot();assert_eq!(w.propose(PlayerId(0),PlayerId(6),Proposal::PartyInvite,None),Err(Failure::PartyFull));assert_eq!(w.snapshot(),before);
    }

    #[test]
    fn material_truth_is_observed_from_local_hunting_and_exploration() {
        let mut w=fixture();let kind=FactKindId(w.content.facts.len() as u16);std::sync::Arc::make_mut(&mut w.content).facts.push(FactKindDef {id:kind,name:"zone-material".into(),args:vec![FactType::Location,FactType::Item],value:FactType::Yield,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:true,truth:Some("zone-material".into()),track:false,floor:100,cap:40});std::sync::Arc::make_mut(&mut w.content).resolve_runtime().unwrap();std::sync::Arc::make_mut(&mut w.content).locations[0].encounter_table=Some(EncounterTableId(0));std::sync::Arc::make_mut(&mut w.content).encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"local".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:1}]});std::sync::Arc::make_mut(&mut w.content).monsters.push(MonsterDef {id:MonsterId(0),name:"local monster".into(),level:1,col_min:0,col_max:0,drops:vec![DropDef {item:ItemKindId(1),chance:Permille::ONE,quantity:3}]});
        w.observe_facts(PlayerId(0));assert!(!w.players[0].beliefs.iter().any(|b|b.key.kind==kind));w.players[0].activity=Some(Activity {id:EpisodeId(0),action:Action::Hunt {hours:1},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});w.observe_facts(PlayerId(0));let learned=w.players[0].beliefs.iter().find(|b|b.key.kind==kind).unwrap();assert_eq!(learned.value,3);assert_eq!(learned.source,Source::Observed);assert!(!w.players[1].beliefs.iter().any(|b|b.key.kind==kind));
    }
    #[test]
    fn travel_does_not_leave_strangers_available_at_the_departure_town() {
        let mut w=fixture();w.players[0].activity=Some(Activity {id:EpisodeId(0),action:Action::Travel {to:LocationId(1)},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});assert!(!w.social_can_talk(PlayerId(0),PlayerId(1)));w.players[0].relations.push(Relationship {reliability:Default::default(),routine_kept:0,routine_broken: 0,presumed:Vec::new(),answers:Default::default(),fights:0,to:PlayerId(1),familiarity:Permille::ONE,trust:Signed::new(0),affinity:Signed::new(0),respect:Permille::ZERO,friend:true,last_contact:0,memories:Vec::new(),seen:None,dead:false,occupation:None});assert!(w.social_can_talk(PlayerId(0),PlayerId(1)));
    }

    #[test]
    fn formed_raid_leader_acts_first_without_losing_queued_member_acts() {
        let mut w=fixture();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();w.propose(PlayerId(1),PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));w.time=SimTime(40);w.open_commitment(CommitmentId(0));assert_eq!(w.decision_queue.remove(0),PlayerId(0));w.apply(PlayerId(0),a2_protocol::Turn {acts:Vec::new(),action:Action::Wait {minutes:30}});assert_eq!(w.decision_queue.remove(0),PlayerId(1));let report=w.apply(PlayerId(1),a2_protocol::Turn {acts:vec![a2_protocol::Act::LeaveParty],action:Action::Wait {minutes:30}});assert!(report.act_failures.is_empty());assert!(!w.raids[0].active);assert_eq!(w.players[1].raid,None);
    }

    #[test]
    fn refusal_journals_name_the_refuser_and_protect_their_private_reasoning() {
        let mut w=fixture();crate::tests::tell(&mut w,&[("commitment-refused","{refuser} refused {proposer}: {reasons}")]);w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:Window {start:SimTime(200),end:SimTime(300)}},None).unwrap();reply_latest(&mut w,PlayerId(1));let promise=w.standing.commitments.last().unwrap().id;let cause=w.record(Receipt::CommitmentBroken {breaker:PlayerId(0),wronged:vec![PlayerId(1)].into_iter().collect(),promise},LocationId(0));w.relation_effect(PlayerId(1),PlayerId(0),RelRuleName::CommitmentBroken,cause,None);w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();let message=*w.players[1].standing.inbox.last().unwrap();w.reply(PlayerId(1),message,false).unwrap();
        let refuser=w.journal(PlayerId(1)).into_iter().find(|event|w.content.chronicle_kinds[event.kind.index()].name=="commitment-refused").unwrap();let proposer=w.journal(PlayerId(0)).into_iter().find(|event|w.content.chronicle_kinds[event.kind.index()].name=="commitment-refused").unwrap();let expected=format!("{} refused {}:",w.player_name(PlayerId(1)),w.player_name(PlayerId(0)));assert!(refuser.text.starts_with(&expected));assert_eq!(proposer.text,expected.trim_end_matches(':'));assert!(refuser.reasons.iter().any(|r|matches!(r.reference,a2_protocol::ReasonRef::Memory {..})));assert!(proposer.reasons.is_empty());assert!(!proposer.text.contains("memory"));
    }

    #[test]
    fn zone_danger_is_the_worst_a_tenth_of_meetings_bring_with_packs_counted_and_no_remote_revelation() {
        let mut w=fixture();std::sync::Arc::make_mut(&mut w.content).locations[0].safe=false;std::sync::Arc::make_mut(&mut w.content).locations[0].level_max=3;std::sync::Arc::make_mut(&mut w.content).locations[0].encounter_table=Some(EncounterTableId(0));
        for (id,name,level) in [(MonsterId(0),"boar",1),(MonsterId(1),"wolf",3)] {std::sync::Arc::make_mut(&mut w.content).monsters.push(MonsterDef {id,name:name.into(),level,col_min:0,col_max:0,drops:Vec::new()});}
        std::sync::Arc::make_mut(&mut w.content).encounter_tables.push(EncounterTableDef {id:EncounterTableId(0),name:"mixed".into(),groups:vec![EncounterGroupDef {monster:MonsterId(0),count:1,weight:85},EncounterGroupDef {monster:MonsterId(1),count:10,weight:15}]});
        {let tuning=&mut std::sync::Arc::make_mut(&mut w.content).tuning;tuning.encounter_group_danger_after=2;tuning.encounter_group_danger_cap=1;}
        let key=FactKey {kind:FactKindId(0),a:0,b:0};assert_eq!(w.truth(&key),Some(4),"a pack of ten wolves at level 3 is met in fifteen meetings of a hundred");w.players[0].beliefs.clear();w.observe_facts(PlayerId(0));assert_eq!(w.players[0].beliefs.iter().find(|b|b.key==key).unwrap().value,4);
        std::sync::Arc::make_mut(&mut w.content).encounter_tables[0].groups[1].weight=5;assert_eq!(w.truth(&key),Some(1),"a pack met once in twenty meetings is not what the place is held to be");std::sync::Arc::make_mut(&mut w.content).encounter_tables[0].groups[1].weight=15;assert!(!w.players[0].beliefs.iter().any(|b|b.key.kind==FactKindId(0)&&b.key.a==1));
        std::sync::Arc::make_mut(&mut w.content).locations[0].safe=true;assert_eq!(w.truth(&key),Some(0));std::sync::Arc::make_mut(&mut w.content).locations[0].safe=false;std::sync::Arc::make_mut(&mut w.content).locations[0].encounter_table=None;assert_eq!(w.truth(&key),Some(0),"where nothing wanders nothing is met, whatever level the place is written for");
        std::sync::Arc::make_mut(&mut w.content).locations[0].encounter_table=Some(EncounterTableId(0));std::sync::Arc::make_mut(&mut w.content).retired.push(RetiredId::Monster(MonsterId(1)));std::sync::Arc::make_mut(&mut w.content).retired.sort();assert_eq!(w.truth(&key),Some(1));
    }

    fn exchange_at_next_minute(w:&mut World,give:Bundle,want:Bundle) {
        let start=w.time.plus_minutes(1);w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give,want,at:LocationId(0),window:Window {start,end:start.plus_minutes(30)}},None).unwrap();reply_latest(w,PlayerId(1));w.time=start;w.settle_commitments(PlayerId(0));
    }

    #[test]
    fn paid_knowledge_bundle_records_actual_payment_without_allocating_it_per_fact_or_guide() {
        let mut w=fixture();let first=FactKey {kind:FactKindId(0),a:0,b:0};let second=FactKey {kind:FactKindId(0),a:1,b:0};let mut known=belief(3,1000,Source::Observed);known.key=second;w.learn(PlayerId(0),known);
        std::sync::Arc::make_mut(&mut w.content).items.push(ItemKindDef {id:ItemKindId(2),name:"Guide".into(),kind:ItemKind::Guide, rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:10,sell_price:1, weapon_type: None, armor_slot:None});w.ledger.items.push(Default::default());let guide=w.create_item(ItemKindId(2),PlayerId(0), crate::ledger::Source::Birth);
        crate::tests::tell(&mut w,&[("fact-sold","{seller} sold information to {buyer} as part of an exchange paying {value} col."),("guide-sold","{seller} sold a guide to {buyer} as part of an exchange paying {value} col.")]);
        exchange_at_next_minute(&mut w,Bundle {goods:vec![Good::Fact {fact:first.into()},Good::Fact {fact:second.into()},Good::Item {item:guide},Good::Col {amount:2}]},Bundle {goods:vec![Good::Col {amount:5},Good::Col {amount:8}]});
        assert_eq!((w.players[0].wallet,w.players[1].wallet),(311,289));assert_eq!(w.items[guide.index()].owner,ItemOwner::Player(PlayerId(1)));assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,1);
        let events:Vec<_>=w.chronicle.iter().filter(|event|matches!(w.content.chronicle_kinds[event.kind.index()].name.as_str(),"fact-sold"|"guide-sold")).collect();assert_eq!(events.len(),3);assert!(events.iter().all(|event|event.value==13&&event.actors==vec![PlayerId(0),PlayerId(1)]&&event.commitment==Some(CommitmentId(0))));assert_eq!(events.iter().filter(|event|event.item==Some(guide)).count(),1);
        let sales:Vec<_>=w.journal(PlayerId(0)).into_iter().filter(|event|matches!(w.content.chronicle_kinds[event.kind.index()].name.as_str(),"fact-sold"|"guide-sold")).collect();assert_eq!(sales.len(),3);assert!(sales.iter().all(|event|event.text.contains("as part of an exchange paying 13 col")));
        let recorded=w.chronicle.len();w.settle_commitments(PlayerId(0));assert_eq!(w.chronicle.len(),recorded);w.queue.retain(|(at,_),_|*at>=w.time);w.validate_invariants().unwrap();
    }

    #[test]
    fn col_bundle_above_chronicle_range_is_rejected_atomically() {
        let mut w=fixture();w.players[1].wallet=i32::MAX as u32+1;w.money_initial=u64::from(w.players[0].wallet)+u64::from(w.players[1].wallet)+u64::from(w.players[2].wallet);w.ledger.money_sources[crate::ledger::MoneySource::Birth as usize]=w.money_initial;let before=w.snapshot();
        let proposal=Proposal::Exchange {give:Bundle {goods:vec![Good::Fact {fact:FactKey {kind:FactKindId(0),a:0,b:0}.into()}]},want:Bundle {goods:vec![Good::Col {amount:i32::MAX as u32},Good::Col {amount:1}]},at:LocationId(0),window:window()};
        assert_eq!(w.propose(PlayerId(0),PlayerId(1),proposal,None),Err(Failure::InvalidParams));assert_eq!(w.snapshot(),before);w.validate_invariants().unwrap();
    }

    #[test]
    fn paid_knowledge_sales_count_transactions_not_gifts_assets_or_failed_attempts_and_reset_by_week() {
        let mut w=fixture();let key=FactKey {kind:FactKindId(0),a:0,b:0};let second=FactKey {kind:FactKindId(0),a:1,b:0};let mut known=belief(3,1000,Source::Observed);known.key=second;w.learn(PlayerId(0),known);
        let fact=Good::Fact {fact:key.into()};exchange_at_next_minute(&mut w,Bundle {goods:vec![fact.clone()]},Bundle {goods:Vec::new()});assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,0);assert!(!w.chronicle.iter().any(|e|w.content.chronicle_kinds[e.kind.index()].name=="fact-sold"));
        std::sync::Arc::make_mut(&mut w.content).items.push(ItemKindDef {id:ItemKindId(2),name:"Guide".into(),kind:ItemKind::Guide, rarity:a2_content::ItemRarity::Common,attack:0,defense:0,per_plus:0,max_plus:0,durability:0,heal:0,buy_price:10,sell_price:1, weapon_type: None, armor_slot:None});w.ledger.items.push(Default::default());let gifted=w.create_item(ItemKindId(2),PlayerId(0), crate::ledger::Source::Birth);exchange_at_next_minute(&mut w,Bundle {goods:vec![Good::Item {item:gifted}]},Bundle {goods:vec![Good::Col {amount:0}]});assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,0);assert!(!w.chronicle.iter().any(|e|w.content.chronicle_kinds[e.kind.index()].name=="guide-sold"));let guide=w.create_item(ItemKindId(2),PlayerId(0), crate::ledger::Source::Birth);w.items[guide.index()].facts=w.players[0].beliefs.to_vec();
        exchange_at_next_minute(&mut w,Bundle {goods:vec![fact.clone(),Good::Fact {fact:second.into()},Good::Item {item:guide}]},Bundle {goods:vec![Good::Col {amount:10}]});assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,1);assert_eq!(w.observe(PlayerId(1)).me.knowledge_sales_this_week,0);assert_eq!(w.items[guide.index()].owner,ItemOwner::Player(PlayerId(1)));
        let start=w.time.plus_minutes(1);w.propose(PlayerId(0),PlayerId(1),Proposal::Exchange {give:Bundle {goods:vec![fact.clone()]},want:Bundle {goods:vec![Good::Col {amount:20}]},at:LocationId(0),window:Window {start,end:start.plus_minutes(30)}},None).unwrap();reply_latest(&mut w,PlayerId(1));let wallet=w.players[1].wallet;w.players[1].wallet=0;w.money_sinks+=u64::from(wallet);w.time=start;w.settle_commitments(PlayerId(0));assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,1);w.players[1].wallet=wallet;w.money_sinks-=u64::from(wallet);w.settle_commitments(PlayerId(0));assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,2);w.settle_commitments(PlayerId(0));assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,2);
        w.time=SimTime(7*a2_base::time::MINUTES_PER_DAY-a2_base::time::T0_MINUTE_OF_DAY);assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,0);exchange_at_next_minute(&mut w,Bundle {goods:vec![fact]},Bundle {goods:vec![Good::Col {amount:10}]});assert_eq!(w.observe(PlayerId(0)).me.knowledge_sales_this_week,1);
    }
    #[test]
    fn raid_diagnostics_distinguish_small_calls_absent_attendees_and_a_successful_successor() {
        use crate::instrumentation::{Stage,Reason as R};
        for case in 0..3 {
            let mut w=fixture();w.queue.clear();w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
            if case>0 {for who in [PlayerId(1),PlayerId(2)] {w.propose(who,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}}
            if case==1 {w.players[1].body.location=LocationId(1);w.players[2].body.location=LocationId(1);}
            if case==2 {w.players[0].body.location=LocationId(1);}
            w.time=SimTime(100);w.open_commitment(CommitmentId(0));
            let counts=w.tallies.boss(BossId(0),Stage::BossMuster);
            assert_eq!(counts.attempts,1);
            if case==0 {assert_eq!(counts.refused(R::TooFewSigned),1);}
            else if case==1 {assert_eq!(counts.refused(R::TooFewPresent),1);assert_eq!(w.tallies.boss(BossId(0),Stage::BossArrival).refused(R::Late),2);}
            else {assert_eq!(counts.passed,1);assert_ne!(w.raids[0].leader,PlayerId(0));assert_eq!(w.tallies.boss(BossId(0),Stage::BossCallerPresent).refused(R::CallerAbsent),1);}
            w.open_commitment(CommitmentId(0));w.deadline(CommitmentId(0));assert_eq!(w.tallies.boss(BossId(0),Stage::BossMuster),counts);
        }
    }
    #[test]
    fn a_muster_short_of_signatures_counts_who_met_the_ask_and_stayed_unsigned() {
        use crate::instrumentation::{Stage,Reason as R};
        // The caller and two others meet the ask, one of them in the caller's town; everyone else falls short of it.
        for (size,forms) in [(3,true),(4,false)] {
            let mut w=fixture();{let c=std::sync::Arc::make_mut(&mut w.content);c.bosses[0].raid_min_level=5;c.bosses[0].raid_min_size=size;}
            for p in w.players.iter_mut() {p.body.level=1;p.body.location=LocationId(0);}
            for who in [0,1,2] {w.players[who].body.level=5;}
            w.players[2].body.location=LocationId(1);
            w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
            w.time=SimTime(100);w.open_commitment(CommitmentId(0));
            assert_eq!(w.tallies.boss(BossId(0),Stage::BossMuster).refused(R::TooFewSigned),1);
            assert_eq!(w.tallies.boss(BossId(0),Stage::RosterUnsigned).passed,2);assert_eq!(w.tallies.boss(BossId(0),Stage::RosterUnsignedPresent).passed,1);
            let could=w.tallies.boss(BossId(0),Stage::RosterCouldForm);assert_eq!((could.attempts,could.passed),(1,u64::from(forms)));
        }
    }
    #[test]
    fn commitment_diagnostics_count_terminal_duties_once_when_a_meeting_is_kept_or_broken() {
        use crate::instrumentation::{Stage,Reason as R};
        for absent in [false,true] {
            let mut w=fixture();w.queue.clear();w.propose(PlayerId(0),PlayerId(1),Proposal::Meet {at:LocationId(0),window:window()},None).unwrap();reply_latest(&mut w,PlayerId(1));
            if absent {w.players[1].body.location=LocationId(1);}w.time=SimTime(100);w.deadline(CommitmentId(0));
            let counts=w.tallies.count(Stage::CommitmentOutcome);
            assert!(counts.passed>0);if absent {assert!(counts.refused(R::Late)>0);}else{assert!(counts.reasons.is_empty());}
            w.deadline(CommitmentId(0));assert_eq!(w.tallies.count(Stage::CommitmentOutcome),counts);
        }
    }

    #[test]
    fn packed_guarded_secrecy_threshold_changes_which_gossip_is_delivered() {
        let hears=|threshold:u16| {
            let mut world=gossip_pair(ShareMode::Guarded,false);
            let content=std::sync::Arc::make_mut(&mut world.content);
            content.world_physics.guarded_sharing_secrecy=threshold;content.facts[0].secrecy=Permille::new(350);
            world.learn(PlayerId(0),belief(9,1000,Source::Observed));world.time=SimTime(60);world.gossip(LocationId(0),0);
            world.players[1].beliefs.iter().any(|held|held.value==9)
        };
        assert!(!hears(300));assert!(hears(400));
    }

    #[test]
    fn packed_zero_gossip_jitter_pairs_equal_relationships_by_ascending_id() {
        for seed in 1..9 {
            let mut world=fixture();world.seed=seed;
            std::sync::Arc::make_mut(&mut world.content).world_physics.gossip_partner_jitter_span=0;
            for player in &mut world.players {
                player.relations.clear();player.beliefs.clear();player.policy.tavern_talk=1;
                player.activity=Some(Activity {id:EpisodeId(player.id.0),action:Action::HangOut {slot:0},started:SimTime::ZERO,ends:SimTime(60),attribution:Default::default(),expedition:None});
            }
            world.time=SimTime(60);world.gossip(LocationId(0),0);
            let pairs:Vec<_>=world.chronicle.iter().filter(|event|world.content.runtime.chronicle_name(event.kind)==Some(ChronicleName::Conversation)).map(|event|event.actors.clone()).collect();
            assert_eq!(pairs,vec![vec![PlayerId(0),PlayerId(1)]],"seed {seed}");
        }
    }

    #[test]
    fn answers_are_counted_per_class_as_the_proposer_saw_them_and_a_reply_never_received_counts_for_nothing() {
        use a2_protocol::{Answer,AnswerCount,ProposalClass};
        let mut w=fixture();let (asker,answerer,absent)=(PlayerId(0),PlayerId(1),PlayerId(2));
        for (from,to) in [(asker,answerer),(answerer,asker),(asker,absent),(absent,answerer)] {let at=w.ensure_relationship(from,to).unwrap();w.players[from.index()].relations[at].familiarity=Permille::ONE;}
        let counts=|w:&World,from:PlayerId,to:PlayerId|w.players[from.index()].relations.iter().find(|tie|tie.to==to).unwrap().answers;
        let meet=||Proposal::Meet {at:LocationId(0),window:window()};
        // An acceptance and a refusal of a practical proposal, and a refusal of a social one.
        w.propose(asker,answerer,meet(),None).unwrap();reply_latest(&mut w,answerer);
        w.propose(asker,answerer,meet(),None).unwrap();let message=*w.players[answerer.index()].standing.inbox.last().unwrap();w.reply(answerer,message,false).unwrap();
        w.propose(asker,answerer,Proposal::Friend,None).unwrap();let message=*w.players[answerer.index()].standing.inbox.last().unwrap();w.reply(answerer,message,false).unwrap();
        // One left until its window closed.
        w.propose(asker,absent,meet(),None).unwrap();let lapsing=CommitmentId(u32::try_from(w.standing.commitments.len()-1).unwrap());
        w.time=window().end;w.deadline(lapsing);
        let held=counts(&w,asker,answerer);
        assert_eq!(held.practical,AnswerCount {accepted:1,refused:1,unanswered:0});
        assert_eq!(held.social,AnswerCount {accepted:0,refused:1,unanswered:0});
        assert_eq!(counts(&w,asker,absent).practical,AnswerCount {accepted:0,refused:0,unanswered:1});
        assert_eq!([ProposalClass::Commercial,ProposalClass::Information,ProposalClass::Command].map(|class|*held.of(class)),[AnswerCount::default();3]);
        // Nobody answered the answerer: counts are of the proposer's own proposals.
        assert_eq!(counts(&w,answerer,asker),a2_protocol::Answers::default());
        // A proposer who is gone hears nothing: an answer to them, given or lapsed, counts for nothing.
        w.time=SimTime(0);w.propose(absent,answerer,meet(),None).unwrap();let message=*w.players[answerer.index()].standing.inbox.last().unwrap();
        w.players[absent.index()].life=crate::state::Life::Dead {at:SimTime(0),event:EventId(0)};
        w.reply(answerer,message,false).unwrap();
        assert_eq!(counts(&w,absent,answerer),a2_protocol::Answers::default());
        w.note_answer(absent,answerer,&meet(),Answer::Unanswered);assert_eq!(counts(&w,absent,answerer),a2_protocol::Answers::default());
        // Nor is anything counted against someone the proposer has no relationship with.
        let before=w.players[asker.index()].relations.clone();w.note_answer(asker,PlayerId(7),&meet(),Answer::Accepted);assert_eq!(w.players[asker.index()].relations,before);
        // The shared view shows the counts.
        assert_eq!(w.observe(asker).relationships.iter().find(|tie|tie.player==answerer).unwrap().answers,held);
    }

    #[test]
    fn a_raid_briefing_is_presumed_held_by_each_who_heard_and_told_it() {
        let mut w=fixture();let kind=FactKindId(w.content.facts.len() as u16);
        std::sync::Arc::make_mut(&mut w.content).facts.push(FactKindDef {id:kind,name:"boss-pattern".into(),args:vec![FactType::Boss,FactType::Phase],value:FactType::Pattern,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:true,floor:1,cap:256});std::sync::Arc::make_mut(&mut w.content).resolve_runtime().unwrap();
        for raw in 0..2 {std::sync::Arc::make_mut(&mut w.content).patterns.push(PatternDef {id:PatternId(raw),name:format!("Pattern {raw}")});}
        std::sync::Arc::make_mut(&mut w.content).bosses[0].phases.push(BossPhaseDef {below_hp:Permille::ONE,pattern:PatternId(0),hp:10});
        std::sync::Arc::make_mut(&mut w.content).tuning.presumed_limit=4;
        std::sync::Arc::make_mut(&mut w.content).tuning.pooled_muster_briefing=1;
        let key=FactKey {kind,a:0,b:1};
        let held=|value:i32|Belief {learned_event:None,evidence:Default::default(),key,value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false};
        w.learn(PlayerId(0),held(0));w.learn(PlayerId(1),held(1));
        // Two raiders know each other; the third is a stranger to both.
        for (a,b) in [(0,1),(1,0)] {w.ensure_relationship(PlayerId(a),PlayerId(b));}
        w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
        for player in [PlayerId(1),PlayerId(2)] {w.propose(player,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}
        w.time=SimTime(40);w.open_commitment(CommitmentId(0));
        assert_eq!(w.raids[0].members,vec![PlayerId(0),PlayerId(1),PlayerId(2)]);
        let presumed=|holder:usize,other:u32|w.players[holder].relations.iter().find(|tie|tie.to==PlayerId(other)).map(|tie|tie.presumed.iter().map(|entry|match &entry.what {a2_protocol::PresumedWhat::Fact {fact,value}=>(fact.a,fact.b,*value),_=>unreachable!()}).collect::<Vec<_>>());
        // Each is taken to hold the claim they told, whatever the other was told in return.
        assert_eq!((presumed(0,1),presumed(1,0)),(Some(vec![(0,1,1)]),Some(vec![(0,1,0)])));
        // Whoever held nothing was told both claims, and each of the two is taken to hold the one they told.
        assert_eq!((presumed(0,2),presumed(2,0),presumed(2,1),presumed(1,2)),(Some(vec![(0,1,0)]),Some(vec![(0,1,0)]),Some(vec![(0,1,1)]),Some(vec![(0,1,1)])));
    }

    /// A world that has a boss with three phases and the boss-pattern fact, and a raid called by
    /// person 0 that the other two have signed, not yet formed.
    fn called_raid(pooled:bool)->World {
        let mut w=native_fixture();let kind=FactKindId(w.content.facts.len() as u16);
        {let c=std::sync::Arc::make_mut(&mut w.content);
            c.facts.push(FactKindDef {id:kind,name:"boss-pattern".into(),args:vec![FactType::Boss,FactType::Phase],value:FactType::Pattern,secrecy:Permille::ZERO,news:Permille::ONE,decay_per_day:0,price:0,lie_allowed:false,truth:None,track:true,floor:1,cap:256});
            for raw in 0..3 {c.patterns.push(PatternDef {id:PatternId(raw),name:format!("Pattern {raw}")});c.bosses[0].phases.push(BossPhaseDef {below_hp:Permille::ONE,pattern:PatternId(raw),hp:10});}
            c.tuning.presumed_limit=4;c.tuning.pooled_muster_briefing=u16::from(pooled);c.resolve_runtime().unwrap();}
        for a in 0..3 {for b in 0..3 {if a!=b {w.ensure_relationship(PlayerId(a),PlayerId(b));}}}
        w.announce_raid(PlayerId(0),BossId(0),LocationId(0),window()).unwrap();
        for player in [PlayerId(1),PlayerId(2)] {w.propose(player,PlayerId(0),Proposal::RaidSignup {boss:BossId(0)},None).unwrap();reply_latest(&mut w,PlayerId(0));}
        w
    }
    fn hold_pattern(w:&mut World,player:u32,phase:u32,value:i32) {
        let kind=w.content.runtime.fact(FactName::BossPattern).unwrap();
        w.learn(PlayerId(player),Belief {learned_event:None,evidence:Default::default(),key:FactKey {kind,a:0,b:phase},value,confidence:Permille::ONE,source:Source::Observed,hops:0,learned:SimTime::ZERO,contested:false});
    }
    fn form(w:&mut World) {w.time=SimTime(40);w.open_commitment(CommitmentId(0));assert_eq!(w.raids.len(),1);}
    /// Each of these wakes in turn at the current instant, decides and has the turn applied.
    fn wake(w:&mut World,players:&[u32]) {
        for &player in players {let turn=crate::agent::decide(&w.observe(PlayerId(player)),&w.content);w.apply(PlayerId(player),turn);}
    }
    fn held_phases(w:&World,player:u32)->Vec<u32> {
        let kind=w.content.runtime.fact(FactName::BossPattern).unwrap();
        w.players[player as usize].beliefs.iter().filter(|belief|belief.key.kind==kind).map(|belief|belief.key.b).collect()
    }
    fn goes_in_knowing(w:&World,player:u32)->Vec<u16> {
        w.fighter_preparation(BossId(0),PlayerId(player),&w.raids[0].members).into_iter().map(|(phase,_,_)|phase).collect()
    }

    #[test]
    fn muster_tells_nothing_by_itself_and_each_fighter_goes_in_with_only_what_they_hold() {
        let mut w=called_raid(false);hold_pattern(&mut w,0,1,0);hold_pattern(&mut w,1,2,1);
        form(&mut w);
        assert_eq!((held_phases(&w,0),held_phases(&w,1),held_phases(&w,2)),(vec![1],vec![2],Vec::new()));
        assert_eq!((goes_in_knowing(&w,0),goes_in_knowing(&w,1),goes_in_knowing(&w,2)),(vec![1],vec![2],Vec::new()));
        assert_eq!(w.tallies.boss(BossId(0),crate::instrumentation::Stage::MusterBriefing).attempts,0);
    }

    #[test]
    fn the_same_muster_with_the_switch_pools_every_raiders_patterns_again() {
        let mut w=called_raid(true);hold_pattern(&mut w,0,1,0);hold_pattern(&mut w,1,2,1);
        form(&mut w);
        for player in 0..3 {assert_eq!(held_phases(&w,player),vec![1,2],"person {player} was told what the others held");}
        for player in 0..3 {assert_eq!(goes_in_knowing(&w,player),vec![1,2],"person {player} goes in with the group's plan");}
        assert_eq!(w.tallies.boss(BossId(0),crate::instrumentation::Stage::MusterBriefing).passed,4);
    }

    #[test]
    fn a_leader_tells_those_present_and_a_raider_tells_the_leader_what_the_leader_lacks() {
        let mut w=called_raid(false);hold_pattern(&mut w,0,1,0);hold_pattern(&mut w,1,2,1);
        form(&mut w);wake(&mut w,&[0,1,2]);
        // The leader briefed both raiders what the leader held; the raider's own phase went to the leader alone.
        assert_eq!(held_phases(&w,0),vec![1,2]);
        assert_eq!(held_phases(&w,1),vec![1,2]);
        assert_eq!(held_phases(&w,2),vec![1],"nobody told the third raider what the second held: the leader had briefed before hearing it");
        let belief=|player:usize,phase:u32|w.players[player].beliefs.iter().find(|belief|belief.key.b==phase&&belief.key.a==0&&w.content.runtime.fact_name(belief.key.kind)==Some(FactName::BossPattern)).unwrap();
        assert_eq!(belief(1,1).source,Source::Told(PlayerId(0)));assert_eq!(belief(0,2).source,Source::Told(PlayerId(1)));
        assert_eq!((goes_in_knowing(&w,2),goes_in_knowing(&w,0)),(vec![1],vec![1,2]));
    }

    #[test]
    fn a_raider_who_holds_a_pattern_the_leader_lacks_is_told_by_no_one_at_muster() {
        let mut w=called_raid(false);hold_pattern(&mut w,1,1,0);
        form(&mut w);wake(&mut w,&[0,1,2]);
        // The leader has nothing to tell, and the raider's pattern reaches the leader only.
        assert_eq!((held_phases(&w,0),held_phases(&w,1),held_phases(&w,2)),(vec![1],vec![1],Vec::new()));
        assert_eq!(goes_in_knowing(&w,2),Vec::<u16>::new(),"the third raider goes in without it");
        assert_eq!(goes_in_knowing(&w,1),vec![1]);
    }

    #[test]
    fn whoever_arrives_after_the_briefing_has_not_heard_it() {
        let mut w=called_raid(false);hold_pattern(&mut w,0,1,0);
        form(&mut w);
        // The third raider is away when the leader briefs the others, and meets them at the boss's door.
        w.players[2].body.location=LocationId(1);
        wake(&mut w,&[0,1]);
        assert_eq!((held_phases(&w,1),held_phases(&w,2)),(vec![1],Vec::new()));
        for player in 0..3 {w.players[player].body.location=LocationId(1);w.players[player].activity=None;}
        wake(&mut w,&[0,2]);
        assert_eq!(held_phases(&w,2),Vec::<u32>::new());assert_eq!(goes_in_knowing(&w,2),Vec::<u16>::new());
    }

    #[test]
    fn the_leaders_briefing_does_not_move_with_what_a_stranger_or_a_raider_holds() {
        // The leader holds nothing the others lack, so who else holds a pattern must not show in the leader's turn
        // at the muster, whether that person is outside the raid or in it and has not yet spoken.
        let leader=PlayerId(0);
        let base={let mut w=called_raid(false);hold_pattern(&mut w,0,1,0);form(&mut w);w};
        for holder in [1u32,2] {
            let mut mutated=base.clone();hold_pattern(&mut mutated,holder,2,1);hold_pattern(&mut mutated,holder,3,2);
            assert_eq!(base.observe(leader),mutated.observe(leader),"person {holder}: the leader's observation moved");
            let borrowed=|w:&World|crate::agent::decide_view(&w.observe_view_minding(leader,w.players[leader.index()].mind.status()),&w.content);
            assert_eq!(crate::agent::decide(&base.observe(leader),&base.content),crate::agent::decide(&mutated.observe(leader),&mutated.content),"person {holder}: the leader's turn moved");
            assert_eq!(borrowed(&base),borrowed(&mutated),"person {holder}: the leader's borrowed turn moved");
        }
    }

    fn presumed_facts_of(w:&World,holder:u32,other:u32)->Vec<(u32,i32)> {
        w.observe(PlayerId(holder)).relationships.iter().find(|tie|tie.player==PlayerId(other)).map_or(Vec::new(),|tie|tie.presumed.iter().filter_map(|held|match &held.what {a2_protocol::PresumedWhat::Fact {fact,value}=>Some((fact.b,*value)),_=>None}).collect())
    }

    #[test]
    fn a_leader_who_presumes_a_raider_knows_a_pattern_does_not_tell_them_and_the_raider_goes_in_without_it() {
        let mut w=called_raid(false);hold_pattern(&mut w,0,1,0);
        let kind=w.content.runtime.fact(FactName::BossPattern).unwrap();
        w.presume_told_fact(PlayerId(0),PlayerId(1),FactKey {kind,a:0,b:1},0);
        form(&mut w);wake(&mut w,&[0,1,2]);
        assert_eq!(held_phases(&w,1),Vec::<u32>::new(),"the leader took the second raider to know it already");
        assert_eq!(goes_in_knowing(&w,1),Vec::<u16>::new());
        assert_eq!(held_phases(&w,2),vec![1],"the third raider was told");
    }

    #[test]
    fn a_later_telling_changes_what_the_leader_presumes_and_so_what_they_tell() {
        let mut w=called_raid(false);hold_pattern(&mut w,0,1,0);
        let kind=w.content.runtime.fact(FactName::BossPattern).unwrap();
        // The leader took the raider to hold a different value than the leader now holds: it is told, and then presumed.
        w.presume_told_fact(PlayerId(0),PlayerId(1),FactKey {kind,a:0,b:1},2);
        form(&mut w);
        assert_eq!(presumed_facts_of(&w,0,1),vec![(1,2)]);
        wake(&mut w,&[0]);
        assert_eq!(held_phases(&w,1),vec![1]);
        assert_eq!(presumed_facts_of(&w,0,1),vec![(1,0)],"the telling replaced what the leader presumed");
        // A raider already presumed to hold it is not told again.
        let before=w.snapshot();wake(&mut w,&[0]);
        assert_eq!(presumed_facts_of(&w,0,1),vec![(1,0)]);assert_eq!(held_phases(&w,1),vec![1]);let _=before;
    }

    #[test]
    fn a_raider_does_not_tell_the_leader_what_they_presume_the_leader_holds() {
        let mut w=called_raid(false);hold_pattern(&mut w,1,2,1);
        let kind=w.content.runtime.fact(FactName::BossPattern).unwrap();
        w.presume_told_fact(PlayerId(1),PlayerId(0),FactKey {kind,a:0,b:2},1);
        form(&mut w);wake(&mut w,&[0,1]);
        assert_eq!(held_phases(&w,0),Vec::<u32>::new(),"the raider took the leader to hold it");
    }

    #[test]
    fn the_leaders_choice_to_tell_does_not_move_with_what_a_raider_really_holds() {
        let leader=PlayerId(0);
        let kind_of=|w:&World|w.content.runtime.fact(FactName::BossPattern).unwrap();
        let base={let mut w=called_raid(false);hold_pattern(&mut w,0,1,0);let kind=kind_of(&w);w.presume_told_fact(leader,PlayerId(1),FactKey {kind,a:0,b:1},0);form(&mut w);w};
        // The leader presumed the second raider held it; whether they really do, or hold another value, is not the leader's to know.
        for value in [0,2] {
            let mut mutated=base.clone();hold_pattern(&mut mutated,1,1,value);
            assert_eq!(base.observe(leader),mutated.observe(leader),"value {value}: the leader's observation moved");
            assert_eq!(crate::agent::decide(&base.observe(leader),&base.content),crate::agent::decide(&mutated.observe(leader),&mutated.content),"value {value}: the leader's turn moved");
        }
    }
}
