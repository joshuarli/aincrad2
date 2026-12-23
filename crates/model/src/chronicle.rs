use crate::pages::{Ledger, Page, Pages};
use crate::state::ChronicleEvent;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::ops::{Bound, Index, RangeBounds};
use std::sync::Arc;
use a2_base::{ids::{ChronicleKindId, EventId}, SimTime};

/// How many events a sealed segment, a frozen chunk and a stored chronicle frame hold, but for the last of a log.
pub const CHUNK_EVENTS: usize = 65_536;
const SEALED_COMPRESSION_LEVEL: i32 = 3;

/// Everything that happened, indexed by event id. A log keeps every event resident unless it was told to seal the old ones:
/// then all of them are held compressed, in order, and `held` reads them back, but the ones before `first_recent` that it
/// reads by reference are only those it was told to keep; the rest are counted by kind. A log loaded whole may instead hold
/// its events before `first_recent` in frozen chunks that the logs of earlier moments of the same run share.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct ChronicleLog {
    kept: Kept,
    recent: Vec<ChronicleEvent>,
    first_recent: usize,
    unresident: Vec<u64>,
    past: Past,
    pages: Pages,
}

/// The events before `first_recent` that stay to be read by reference. Few ask for any of them, so all but the last sleep in pages
/// between days; what finds one, its id, time and kind as it was sealed, is at hand.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
struct Kept { ids: Vec<EventId>, times: Vec<SimTime>, kinds: Vec<ChronicleKindId>, events: Ledger<ChronicleEvent> }
impl Kept {
    fn len(&self) -> usize { self.ids.len() }
    fn push(&mut self, event: ChronicleEvent) { self.ids.push(event.id); self.times.push(event.time); self.kinds.push(event.kind); self.events.push(event); }
    fn find(&self, index: usize) -> Option<usize> { self.ids.binary_search_by_key(&index, |id| id.index()).ok() }
    fn iter(&self) -> KeptEvents<'_> { KeptEvents { events: Some(&self.events), front: 0, back: self.len() } }
}
#[derive(Clone, Copy, Default)]
struct KeptEvents<'a> { events: Option<&'a Ledger<ChronicleEvent>>, front: usize, back: usize }
impl<'a> Iterator for KeptEvents<'a> {
    type Item = &'a ChronicleEvent;
    fn next(&mut self) -> Option<&'a ChronicleEvent> {
        if self.front == self.back { return None; }
        self.front += 1;
        self.events?.get(self.front - 1)
    }
    fn size_hint(&self) -> (usize, Option<usize>) { let len = self.back - self.front; (len, Some(len)) }
}
impl DoubleEndedIterator for KeptEvents<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back { return None; }
        self.back -= 1;
        self.events?.get(self.back)
    }
}
impl ExactSizeIterator for KeptEvents<'_> {}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
enum Past { #[default] Whole, Sealed(Vec<SealedSegment>), Frozen(Vec<Arc<[ChronicleEvent]>>) }

#[derive(Clone, PartialEq, Eq, Debug)]
struct SealedSegment { first: usize, events: usize, compressed: Page }
impl SealedSegment {
    fn seal(events: &[ChronicleEvent], pages: &Pages) -> Self {
        let raw = postcard::to_allocvec(events).expect("chronicle events serialize");
        let compressed = zstd::bulk::compress(&raw, SEALED_COMPRESSION_LEVEL).expect("chronicle events compress");
        Self { first: events[0].id.index(), events: events.len(), compressed: Page::new(compressed, pages) }
    }
    fn open(&self) -> Vec<ChronicleEvent> {
        let compressed = self.compressed.bytes();
        let size = zstd::decompressed_size(&compressed).expect("a sealed segment records its decompressed size");
        let size = usize::try_from(size).expect("a sealed segment's decompressed size fits in memory");
        let raw = crate::pages::unzip(&compressed, size);
        let events: Vec<ChronicleEvent> = postcard::from_bytes(&raw).expect("a sealed segment decodes");
        assert_eq!(events.len(), self.events, "a sealed segment holds what was sealed");
        events
    }
    fn end(&self) -> usize { self.first + self.events }
}

fn bounds(ids: impl RangeBounds<usize>, len: usize) -> (usize, usize) {
    let start = match ids.start_bound() { Bound::Included(&at) => at, Bound::Excluded(&at) => at + 1, Bound::Unbounded => 0 };
    let end = match ids.end_bound() { Bound::Included(&at) => at + 1, Bound::Excluded(&at) => at, Bound::Unbounded => len };
    assert!(start <= end && end <= len, "events {start}..{end} are not all recorded; the chronicle holds {len}");
    (start, end)
}

impl ChronicleLog {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.first_recent + self.recent.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn reserve_exact(&mut self, additional: usize) { self.recent.reserve_exact(additional); }
    pub fn push(&mut self, event: ChronicleEvent) { self.recent.push(event); }
    pub fn reader(&self) -> ChronicleReader<'_> { ChronicleReader { log: self, opened: None } }
    pub fn get(&self, index: usize) -> Option<&ChronicleEvent> {
        match index.checked_sub(self.first_recent) {
            Some(at) => self.recent.get(at),
            None => match &self.past {
                Past::Frozen(chunks) => Some(&chunks[index / CHUNK_EVENTS][index % CHUNK_EVENTS]),
                _ => self.kept.find(index).map(|at| &self.kept.events[at]),
            },
        }
    }
    /// When a resident event happened. It opens nothing, so it is what to ask of an event that may be old.
    pub fn time_of(&self, index: usize) -> Option<SimTime> {
        if index < self.first_recent && !matches!(self.past, Past::Frozen(_)) { return self.kept.find(index).map(|at| self.kept.times[at]); }
        self.get(index).map(|event| event.time)
    }
    pub fn last(&self) -> Option<&ChronicleEvent> { self.recent.last().or_else(|| match &self.past { Past::Frozen(chunks) => chunks.last().and_then(|chunk| chunk.last()), _ => None }) }
    pub fn last_mut(&mut self) -> Option<&mut ChronicleEvent> { self.thaw_last_if_tail_empty(); self.recent.last_mut() }
    pub fn iter(&self) -> Events<'_> { self.events(0, self.len()) }
    /// The events with ids in `ids`, in id order. Panics if the range reaches events that were sealed away or never recorded.
    pub fn range(&self, ids: impl RangeBounds<usize>) -> Events<'_> {
        let (start, end) = bounds(ids, self.len());
        if matches!(self.past, Past::Sealed(_)) { let _ = (self.at(start), self.at(end)); }
        self.events(start, end)
    }
    /// The resident events with ids from `from` on: every event, but for a sealed log only those after its sealed stretch.
    pub fn resident_from(&self, from: usize) -> Events<'_> {
        let start = if matches!(self.past, Past::Sealed(_)) { from.max(self.first_recent) } else { from };
        self.events(start.min(self.len()), self.len())
    }
    fn events(&self, start: usize, end: usize) -> Events<'_> {
        let tail = &self.recent[start.saturating_sub(self.first_recent).min(self.recent.len())..end.saturating_sub(self.first_recent).min(self.recent.len())];
        match &self.past {
            Past::Frozen(chunks) => Events { kept: KeptEvents::default(), frozen: Chunked::of(chunks, start.min(self.first_recent), end.min(self.first_recent)), recent: tail.iter(), before_done: false },
            _ if start == 0 && end == self.len() => Events { kept: self.kept.iter(), frozen: Chunked::default(), recent: self.recent.iter(), before_done: false },
            _ => Events { kept: KeptEvents::default(), frozen: Chunked::default(), recent: tail.iter(), before_done: false },
        }
    }
    /// The resident events of one kind, in id order. Where some are sealed, only pages that hold one of the kind are opened.
    pub fn of_kind(&self, kind: ChronicleKindId) -> impl DoubleEndedIterator<Item = &ChronicleEvent> {
        let kept = self.kept.kinds.iter().enumerate().filter(move |(_, held)| **held == kind).map(|(at, _)| &self.kept.events[at]);
        let rest = Events { kept: KeptEvents::default(), ..self.iter() };
        kept.chain(rest.filter(move |event| event.kind == kind))
    }
    /// How many events there are of each kind, by kind index.
    pub fn count_by_kind(&self) -> Vec<u64> {
        let mut counts = self.unresident.clone();
        let rest = Events { kept: KeptEvents::default(), ..self.iter() };
        for kind in self.kept.kinds.iter().copied().chain(rest.map(|event| event.kind)) {
            if counts.len() <= kind.index() { counts.resize(kind.index() + 1, 0); }
            counts[kind.index()] += 1;
        }
        counts
    }
    /// Puts the events kept from the sealed stretch to sleep, but for the last. Whoever reads one opens its page.
    pub fn rest(&mut self) { self.kept.events.rest(&self.pages); }
    /// The bytes in memory of the events held by reference.
    pub fn resident_bytes(&self) -> u64 {
        let beyond = |event: &ChronicleEvent| crate::vec_backing(&event.actors) + crate::vec_backing(&event.reasons);
        crate::vec_backing(&self.kept.ids) + crate::vec_backing(&self.kept.times) + crate::vec_backing(&self.kept.kinds) + self.kept.events.backing(beyond) + crate::vec_backing(&self.recent) + self.recent.iter().map(beyond).sum::<u64>()
    }
    /// Whether the first `len` events of both logs are recorded and the same.
    pub fn prefix_eq(&self, other: &Self, len: usize) -> bool { len <= self.len() && len <= other.len() && self.held(..len).eq(other.held(..len)) }
    /// The first `len` events as a log of their own, sharing this log's frozen chunks and sealed segments.
    pub fn prefix(&self, len: usize) -> Self {
        assert!(len <= self.len(), "a prefix of {len} events of a chronicle of {}", self.len());
        match &self.past {
            Past::Frozen(chunks) => {
                let whole = (len / CHUNK_EVENTS).min(chunks.len());
                let first_recent = whole * CHUNK_EVENTS;
                let recent = self.events(first_recent, len).cloned().collect();
                Self { first_recent, past: if whole == 0 { Past::Whole } else { Past::Frozen(chunks[..whole].to_vec()) }, ..Self::positional(recent) }
            }
            _ => self.held(..len).map(Cow::into_owned).collect(),
        }
    }
    /// Which log this is while it is borrowed: two logs alive at once never share one, and a log that grew has another.
    pub fn identity(&self) -> LogIdentity {
        let past = match &self.past { Past::Frozen(chunks) => chunks.as_ptr().cast(), Past::Sealed(segments) => segments.as_ptr().cast(), Past::Whole => std::ptr::null() };
        LogIdentity { kept: self.kept.ids.as_ptr(), recent: self.recent.as_ptr(), past, len: self.len() }
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut ChronicleEvent> { self.thaw(); self.kept.events.iter_mut().chain(self.recent.iter_mut()) }
    pub fn truncate(&mut self, len: usize) {
        if len >= self.first_recent { self.recent.truncate(len - self.first_recent); return; }
        match &mut self.past {
            Past::Frozen(chunks) => {
                let whole = len / CHUNK_EVENTS;
                self.recent = chunks[whole][..len % CHUNK_EVENTS].to_vec();
                chunks.truncate(whole);
                self.first_recent = whole * CHUNK_EVENTS;
                if whole == 0 { self.past = Past::Whole; }
            }
            _ => panic!("a chronicle cannot be cut back into its sealed stretch"),
        }
    }
    pub fn pop(&mut self) -> Option<ChronicleEvent> { self.thaw_last_if_tail_empty(); self.recent.pop() }
    pub fn clear(&mut self) { *self = Self::default(); }
    /// The id of the first resident event that does not satisfy `before`, or the next id if all do. Sealed events that are
    /// not resident are not looked at.
    pub fn partition_point(&self, mut before: impl FnMut(&ChronicleEvent) -> bool) -> usize { self.partition_by(&mut before) }
    fn partition_by(&self, before: &mut dyn FnMut(&ChronicleEvent) -> bool) -> usize {
        match &self.past {
            Past::Frozen(_) => {
                let (mut low, mut high) = (0, self.len());
                while low < high { let middle = low + (high - low) / 2; if before(&self[middle]) { low = middle + 1; } else { high = middle; } }
                low
            }
            _ => self.first_recent + self.recent.partition_point(before),
        }
    }
    pub fn insert(&mut self, index: usize, event: ChronicleEvent) { if index < self.first_recent { self.thaw(); } self.recent.insert(index - self.first_recent, event); }
    pub fn sort_by_key<K: Ord>(&mut self, key: impl FnMut(&ChronicleEvent) -> K) { self.thaw(); self.recent.sort_by_key(key); }

    /// Whether the events kept resident from the sealed stretch are in id order and from before the recent ones.
    pub fn kept_in_order(&self) -> bool { self.kept.ids.is_sorted_by(|one, next| one < next) && self.kept.ids.last().is_none_or(|last| last.index() < self.first_recent) }
    pub fn first_recent(&self) -> usize { self.first_recent }
    /// Whether some events are held only sealed, so that by-reference readers see just those kept resident.
    pub fn is_sealed(&self) -> bool { matches!(self.past, Past::Sealed(_)) && self.first_recent > 0 }
    /// The bytes of sealed stretches that are in memory.
    pub fn sealed_bytes(&self) -> usize { match &self.past { Past::Sealed(segments) => segments.iter().map(|segment| segment.compressed.resident()).sum(), _ => 0 } }
    /// Where sealed stretches are kept.
    pub fn pages(&self) -> &Pages { &self.pages }
    /// Keeps the sealed stretches, those there are and those to come, in `pages`.
    pub fn keep_in(&mut self, pages: &Pages) {
        self.pages = pages.clone();
        if let Past::Sealed(segments) = &mut self.past { for segment in segments { segment.compressed.put_away(pages); } }
    }

    /// Every event with an id in `ids`, in id order: resident ones borrowed, sealed ones decoded a segment at a time.
    pub fn held(&self, ids: impl RangeBounds<usize>) -> Held<'_> {
        let (start, end) = bounds(ids, self.len());
        let (segments, resident): (&[SealedSegment], Events<'_>) = match &self.past {
            Past::Sealed(segments) => (&segments[segments.partition_point(|segment| segment.end() <= start)..segments.partition_point(|segment| segment.first < end)], self.events(start.max(self.first_recent), end.max(self.first_recent))),
            _ => (&[], self.events(start, end)),
        };
        let sealed_end = if segments.is_empty() { start } else { end.min(self.first_recent) };
        let in_segments: usize = segments.iter().map(|segment| segment.end().min(sealed_end) - segment.first.max(start)).sum();
        let remaining = in_segments + resident.len();
        Held { segments: segments.iter(), opened: Vec::new().into_iter(), start, end: sealed_end, resident, remaining }
    }
    pub fn resident(&self) -> usize { match &self.past { Past::Frozen(_) => self.len(), _ => self.kept.len() + self.recent.len() } }
    /// How many sealed events of each kind are not resident, by kind index.
    pub fn unresident_by_kind(&self) -> &[u64] { &self.unresident }
    /// Makes every event resident again, as a log that never sealed.
    pub fn unseal(&mut self) {
        if !matches!(self.past, Past::Sealed(_)) { return; }
        let events = self.held(..).map(Cow::into_owned).collect();
        *self = Self { pages: std::mem::take(&mut self.pages), ..Self::positional(events) };
    }
    /// A log of `events`, dense from id zero, holding all but its last partial chunk in frozen chunks.
    pub fn frozen(chunks: impl IntoIterator<Item = Vec<ChronicleEvent>>) -> Self {
        let mut log = Self::default();
        let mut frozen = Vec::new();
        for chunk in chunks {
            assert!(log.recent.is_empty(), "only a log's last chunk may be partial");
            assert!(chunk.first().is_none_or(|event| event.id.index() == log.len()), "frozen chunks are dense from id zero");
            if chunk.len() == CHUNK_EVENTS { log.first_recent += CHUNK_EVENTS; frozen.push(Arc::from(chunk)); } else { log.recent = chunk; }
        }
        if !frozen.is_empty() { log.past = Past::Frozen(frozen); }
        log
    }

    /// Seals the events before id `upto`: all of them are held compressed, those `keep` accepts also stay resident, and the
    /// rest are counted by kind.
    pub fn seal(&mut self, upto: usize, keep: impl FnMut(&ChronicleEvent) -> bool) {
        if matches!(self.past, Past::Frozen(_)) { self.thaw(); }
        let cut = upto.checked_sub(self.first_recent).expect("sealing moves forward");
        assert!(cut <= self.recent.len(), "sealing up to an event that was never recorded");
        let mut segments = match std::mem::take(&mut self.past) { Past::Whole => Vec::new(), Past::Sealed(segments) => segments, Past::Frozen(_) => unreachable!("thawed above") };
        segments.extend(self.recent[..cut].chunks(CHUNK_EVENTS).map(|events| SealedSegment::seal(events, &self.pages)));
        self.past = Past::Sealed(segments);
        self.move_past(upto, keep);
        self.rest();
    }
    fn move_past(&mut self, upto: usize, mut keep: impl FnMut(&ChronicleEvent) -> bool) {
        let cut = upto - self.first_recent;
        for event in self.recent.drain(..cut) {
            if keep(&event) { self.kept.push(event); } else {
                let kind = event.kind.index();
                if self.unresident.len() <= kind { self.unresident.resize(kind + 1, 0); }
                self.unresident[kind] += 1;
            }
        }
        self.first_recent = upto;
        if self.recent.capacity() > 2 * self.recent.len().max(1024) { self.recent.shrink_to(self.recent.len() + self.recent.len() / 4); }
    }
    fn thaw(&mut self) {
        if let Past::Frozen(chunks) = std::mem::take(&mut self.past) {
            let mut events: Vec<ChronicleEvent> = chunks.iter().flat_map(|chunk| chunk.iter().cloned()).collect();
            events.append(&mut self.recent);
            *self = Self { pages: std::mem::take(&mut self.pages), ..Self::positional(events) };
        }
    }
    fn thaw_last_if_tail_empty(&mut self) {
        if !self.recent.is_empty() { return; }
        if let Past::Frozen(chunks) = &mut self.past && let Some(last) = chunks.pop() {
            self.recent = last.to_vec();
            self.first_recent -= CHUNK_EVENTS;
            if chunks.is_empty() { self.past = Past::Whole; }
        }
    }

    fn positional(events: Vec<ChronicleEvent>) -> Self { Self { kept: Kept::default(), recent: events, first_recent: 0, unresident: Vec::new(), past: Past::Whole, pages: Pages::default() } }

    fn at(&self, index: usize) -> usize {
        index.checked_sub(self.first_recent).unwrap_or_else(|| panic!("event {index} was sealed out of the chronicle's resident events, which holds from {} on", self.first_recent))
    }
}

/// Random access to all held events. At most one decoded sealed segment is cached;
/// eviction precedes decoding, which temporarily also holds that segment's serialized bytes.
pub struct ChronicleReader<'a> {
    log: &'a ChronicleLog,
    opened: Option<(usize, Vec<ChronicleEvent>)>,
}

impl ChronicleReader<'_> {
    pub fn get(&mut self, index: usize) -> Option<&ChronicleEvent> {
        if let Some(event) = self.log.get(index) { return Some(event); }
        let Past::Sealed(segments) = &self.log.past else { return None };
        if index >= self.log.first_recent { return None; }
        let at = segments.partition_point(|segment| segment.end() <= index);
        let segment = segments.get(at).filter(|segment| segment.first <= index)?;
        if self.opened.as_ref().is_none_or(|(first, _)| *first != segment.first) {
            self.opened = None;
            self.opened = Some((segment.first, segment.open()));
        }
        let (first, events) = self.opened.as_ref().unwrap();
        events.get(index - first)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LogIdentity { kept: *const EventId, recent: *const ChronicleEvent, past: *const u8, len: usize }

#[derive(Clone, Default)]
struct Chunked<'a> { chunks: std::slice::Iter<'a, Arc<[ChronicleEvent]>>, front: std::slice::Iter<'a, ChronicleEvent>, back: std::slice::Iter<'a, ChronicleEvent>, len: usize }
impl<'a> Chunked<'a> {
    fn of(chunks: &'a [Arc<[ChronicleEvent]>], start: usize, end: usize) -> Self {
        if start >= end { return Self::default(); }
        let (first, last) = (start / CHUNK_EVENTS, (end - 1) / CHUNK_EVENTS);
        let (from, to) = (start % CHUNK_EVENTS, (end - 1) % CHUNK_EVENTS + 1);
        if first == last { return Self { chunks: [].iter(), front: chunks[first][from..to].iter(), back: [].iter(), len: end - start }; }
        Self { chunks: chunks[first + 1..last].iter(), front: chunks[first][from..].iter(), back: chunks[last][..to].iter(), len: end - start }
    }
}
impl<'a> Iterator for Chunked<'a> {
    type Item = &'a ChronicleEvent;
    fn next(&mut self) -> Option<&'a ChronicleEvent> {
        loop {
            if let Some(event) = self.front.next() { self.len -= 1; return Some(event); }
            match self.chunks.next() { Some(chunk) => self.front = chunk.iter(), None => { let event = self.back.next(); if event.is_some() { self.len -= 1; } return event; } }
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) { (self.len, Some(self.len)) }
}
impl DoubleEndedIterator for Chunked<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(event) = self.back.next_back() { self.len -= 1; return Some(event); }
            match self.chunks.next_back() { Some(chunk) => self.back = chunk.iter(), None => { let event = self.front.next_back(); if event.is_some() { self.len -= 1; } return event; } }
        }
    }
}

/// The resident events of a log, in id order: those kept from a sealed stretch or held in frozen chunks, then the recent ones.
#[derive(Clone, Default)]
pub struct Events<'a> { kept: KeptEvents<'a>, frozen: Chunked<'a>, recent: std::slice::Iter<'a, ChronicleEvent>, before_done: bool }
impl<'a> Iterator for Events<'a> {
    type Item = &'a ChronicleEvent;
    fn next(&mut self) -> Option<&'a ChronicleEvent> {
        if !self.before_done {
            if let Some(event) = self.kept.next().or_else(|| self.frozen.next()) { return Some(event); }
            self.before_done = true;
        }
        self.recent.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) { let len = self.kept.len() + self.frozen.len + self.recent.len(); (len, Some(len)) }
}
impl DoubleEndedIterator for Events<'_> { fn next_back(&mut self) -> Option<Self::Item> { self.recent.next_back().or_else(|| self.frozen.next_back()).or_else(|| self.kept.next_back()) } }
impl ExactSizeIterator for Events<'_> {}

/// The events a log holds in a stretch of ids, sealed ones decoded a segment at a time.
#[derive(Clone)]
pub struct Held<'a> {
    segments: std::slice::Iter<'a, SealedSegment>,
    opened: std::vec::IntoIter<ChronicleEvent>,
    start: usize,
    end: usize,
    resident: Events<'a>,
    remaining: usize,
}
impl<'a> Iterator for Held<'a> {
    type Item = Cow<'a, ChronicleEvent>;
    fn next(&mut self) -> Option<Cow<'a, ChronicleEvent>> {
        let next = loop {
            if let Some(event) = self.opened.next() { break Some(Cow::Owned(event)); }
            let Some(segment) = self.segments.next() else { break self.resident.next().map(Cow::Borrowed) };
            let (from, to) = (self.start.max(segment.first) - segment.first, self.end.min(segment.end()) - segment.first);
            self.opened = Vec::new().into_iter();
            let mut events = segment.open();
            events.truncate(to);
            events.drain(..from);
            self.opened = events.into_iter();
        };
        if next.is_some() { self.remaining -= 1; }
        next
    }
    fn size_hint(&self) -> (usize, Option<usize>) { (self.remaining, Some(self.remaining)) }
}
impl ExactSizeIterator for Held<'_> {}

impl Serialize for ChronicleLog {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if a2_base::ids::events_held_walk() { return serializer.collect_seq(std::iter::empty::<&ChronicleEvent>()); }
        serializer.collect_seq(self.held(..))
    }
}
impl<'de> Deserialize<'de> for ChronicleLog {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { Vec::<ChronicleEvent>::deserialize(deserializer).map(Self::positional) }
}

impl Index<usize> for ChronicleLog {
    type Output = ChronicleEvent;
    fn index(&self, index: usize) -> &ChronicleEvent {
        self.get(index).unwrap_or_else(|| if index >= self.len() { panic!("event {index} was never recorded") } else { panic!("event {index} was sealed out of the chronicle's resident events, which holds from {} on", self.first_recent) })
    }
}
impl std::ops::IndexMut<usize> for ChronicleLog {
    fn index_mut(&mut self, index: usize) -> &mut ChronicleEvent {
        match index.checked_sub(self.first_recent) {
            Some(at) => &mut self.recent[at],
            None => match &mut self.past {
                Past::Frozen(chunks) => &mut Arc::make_mut(&mut chunks[index / CHUNK_EVENTS])[index % CHUNK_EVENTS],
                _ => { let at = self.kept.find(index).unwrap_or_else(|| panic!("event {index} was sealed out of the chronicle's resident events")); &mut self.kept.events[at] }
            },
        }
    }
}
impl FromIterator<ChronicleEvent> for ChronicleLog { fn from_iter<I: IntoIterator<Item = ChronicleEvent>>(events: I) -> Self { Self::positional(events.into_iter().collect()) } }
impl<'a> IntoIterator for &'a ChronicleLog {
    type Item = &'a ChronicleEvent;
    type IntoIter = Events<'a>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}
impl Extend<ChronicleEvent> for ChronicleLog { fn extend<I: IntoIterator<Item = ChronicleEvent>>(&mut self, events: I) { self.recent.extend(events); } }
impl From<Vec<ChronicleEvent>> for ChronicleLog { fn from(events: Vec<ChronicleEvent>) -> Self { Self::positional(events) } }

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::{ChronicleKindId, EventId, LocationId, PlayerId};
    use a2_base::SimTime;

    fn event(id: u32, kind: u16) -> ChronicleEvent {
        ChronicleEvent { id: EventId(id), time: SimTime(id * 10), kind: ChronicleKindId(kind), actors: vec![PlayerId(0)], location: LocationId(0), reasons: Vec::new(), item: None, commitment: None, fact: None, value: 0, second: None, expedition: None }
    }
    fn log(count: u32) -> ChronicleLog { (0..count).map(|id| event(id, u16::try_from(id % 2).unwrap())).collect() }

    fn compare_reader(log: &ChronicleLog, indices: &[usize]) {
        let held: Vec<_> = log.held(..).map(Cow::into_owned).collect();
        let mut reader = log.reader();
        for &index in indices { assert_eq!(reader.get(index), held.get(index), "index {index}"); }
    }

    #[test]
    fn sealed_bulk_frames_record_size_and_match_stream_decoding() {
        let large: Vec<u8> = (0..2_000_000u32).map(|value| (value.wrapping_mul(37) >> 7) as u8).collect();
        for raw in [&[][..], &b"chronicle"[..], large.as_slice()] {
            let compressed = zstd::bulk::compress(raw, SEALED_COMPRESSION_LEVEL).unwrap();
            assert_eq!(zstd::decompressed_size(&compressed), Some(u64::try_from(raw.len()).unwrap()));
            assert_eq!(zstd::zstd_safe::find_frame_compressed_size(&compressed).unwrap(), compressed.len());
            let bulk = zstd::bulk::decompress(&compressed, raw.len()).unwrap();
            assert_eq!(bulk, raw);
            assert_eq!(bulk, zstd::stream::decode_all(compressed.as_slice()).unwrap());
        }
    }

    #[test]
    fn sealed_frames_reject_missing_size_and_damaged_data() {
        let segment = SealedSegment::seal(&[event(0, 0), event(1, 1)], &Pages::default());
        let raw = zstd::stream::decode_all(&*segment.compressed.bytes()).unwrap();
        let sizeless = zstd::stream::encode_all(raw.as_slice(), SEALED_COMPRESSION_LEVEL).unwrap();
        assert_eq!(zstd::decompressed_size(&sizeless), None);
        assert_eq!(zstd::stream::decode_all(sizeless.as_slice()).unwrap(), raw);
        let open = |compressed: Vec<u8>| SealedSegment { compressed: Page::new(compressed, &Pages::default()), ..segment.clone() }.open();
        assert!(std::panic::catch_unwind(|| open(sizeless)).is_err());

        for end in 1..segment.compressed.resident() {
            let bytes = segment.compressed.bytes();
            let truncated = &bytes[..end];
            assert!(zstd::stream::decode_all(truncated).is_err(), "truncation at {end}");
            assert!(std::panic::catch_unwind(|| open(truncated.to_vec())).is_err(), "truncation at {end}");
        }
        let mut corrupt = segment.compressed.bytes().to_vec();
        corrupt[0] ^= 0xff;
        assert!(zstd::stream::decode_all(corrupt.as_slice()).is_err());
        assert!(std::panic::catch_unwind(|| open(corrupt)).is_err());
    }

    #[test]
    fn exact_first_frame_size_does_not_assume_concatenated_output_fits() {
        let first = zstd::bulk::compress(b"first", SEALED_COMPRESSION_LEVEL).unwrap();
        let second = zstd::bulk::compress(b"second", SEALED_COMPRESSION_LEVEL).unwrap();
        let mut joined = first.clone();
        joined.extend_from_slice(&second);
        let size = usize::try_from(zstd::decompressed_size(&joined).unwrap()).unwrap();
        assert_eq!(zstd::stream::decode_all(joined.as_slice()).unwrap(), b"firstsecond");
        assert!(zstd::bulk::decompress(&joined, size).is_err());
        joined.truncate(first.len());
        joined.extend_from_slice(&zstd::bulk::compress(b"", SEALED_COMPRESSION_LEVEL).unwrap());
        assert_eq!(zstd::bulk::decompress(&joined, size).unwrap(), zstd::stream::decode_all(joined.as_slice()).unwrap());
    }

    #[test]
    fn reader_follows_partial_sealed_boundaries_and_evicts() {
        let mut sealed = log(12);
        sealed.seal(4, |event| event.id == EventId(1));
        sealed.seal(9, |_| false);
        let held: Vec<_> = sealed.held(..).map(Cow::into_owned).collect();
        let mut reader = sealed.reader();
        for index in [0, 3, 1, 4, 8, 9, 12, usize::MAX, 2, 7, 0] {
            assert_eq!(reader.get(index), held.get(index), "index {index}");
            let expected = match index { 0 | 3 | 2 => Some(0), 4 | 8 | 9 | 12 | usize::MAX | 7 => Some(4), 1 => Some(0), _ => unreachable!() };
            assert_eq!(reader.opened.as_ref().map(|(first, _)| *first), expected);
        }
        compare_reader(&sealed, &(0..=sealed.len()).collect::<Vec<_>>());
        assert!(sealed.get(0).is_none());
        assert_eq!(sealed.iter().map(|event| event.id.0).collect::<Vec<_>>(), [1, 9, 10, 11]);
    }

    #[test]
    fn reader_matches_held_for_whole_and_frozen_logs() {
        let whole = log(u32::try_from(CHUNK_EVENTS + 3).unwrap());
        let events: Vec<_> = whole.iter().cloned().collect();
        let frozen = ChronicleLog::frozen(events.chunks(CHUNK_EVENTS).map(<[ChronicleEvent]>::to_vec));
        let indices = [0, CHUNK_EVENTS - 1, CHUNK_EVENTS, CHUNK_EVENTS + 2, CHUNK_EVENTS + 3, usize::MAX];
        compare_reader(&whole, &indices);
        compare_reader(&frozen, &indices);

    }

    #[test]
    fn a_sealed_log_reads_back_and_serializes_as_the_whole_log_it_was() {
        let whole = log(12);
        let mut sealed = log(12);
        sealed.seal(4, |event| event.id == EventId(1));
        sealed.seal(9, |_| false);
        assert_eq!((sealed.len(), sealed.first_recent(), sealed.resident()), (12, 9, 4));
        assert_eq!(sealed.iter().map(|event| event.id.0).collect::<Vec<_>>(), [1, 9, 10, 11]);
        let ids = |held: Held<'_>| held.map(|event| event.id.0).collect::<Vec<_>>();
        assert_eq!(ids(sealed.held(..)), (0..12).collect::<Vec<_>>());
        assert_eq!(ids(sealed.held(3..10)), [3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(sealed.held(2..6).len(), 4);
        assert!(sealed.held(..).zip(whole.iter()).all(|(read, was)| *read == *was));
        assert_eq!(postcard::to_allocvec(&sealed).unwrap(), postcard::to_allocvec(&whole).unwrap());
        let restored: ChronicleLog = postcard::from_bytes(&postcard::to_allocvec(&sealed).unwrap()).unwrap();
        assert_eq!(restored, whole);
        assert!(sealed.sealed_bytes() > 0);
        // Kept elsewhere, by a store given before one stretch and after another, it is the same log with none of them in memory.
        let store = Pages::new(crate::pages::tests::Shelf::with_room(usize::MAX));
        let mut away = log(12);
        away.seal(4, |event| event.id == EventId(1));
        away.keep_in(&store);
        away.seal(9, |_| false);
        assert_eq!(away.sealed_bytes(), 0);
        assert_eq!(away, sealed);
        assert_eq!(postcard::to_allocvec(&away).unwrap(), postcard::to_allocvec(&whole).unwrap());
        away.unseal();
        assert_eq!(away, whole);
        let mut unsealed = sealed.clone();
        unsealed.unseal();
        assert_eq!(unsealed, whole);
    }

    #[test]
    fn a_frozen_log_reads_and_serializes_as_the_whole_log_and_its_prefixes_share_chunks() {
        let count = u32::try_from(CHUNK_EVENTS * 2 + 10).unwrap();
        let whole = log(count);
        let events: Vec<ChronicleEvent> = whole.iter().cloned().collect();
        let frozen = ChronicleLog::frozen(events.chunks(CHUNK_EVENTS).map(<[ChronicleEvent]>::to_vec));
        assert_eq!((frozen.len(), frozen.first_recent(), frozen.resident()), (whole.len(), CHUNK_EVENTS * 2, whole.len()));
        assert!(!frozen.is_sealed());
        assert!(frozen.iter().eq(whole.iter()) && frozen.iter().rev().eq(whole.iter().rev()));
        let edge = CHUNK_EVENTS - 3..CHUNK_EVENTS * 2 + 4;
        assert!(frozen.range(edge.clone()).eq(whole.range(edge.clone())) && frozen.range(edge.clone()).len() == edge.len());
        assert_eq!(frozen.get(CHUNK_EVENTS + 5), whole.get(CHUNK_EVENTS + 5));
        assert_eq!(frozen.last(), whole.last());
        let half = u32::try_from(CHUNK_EVENTS + 7).unwrap();
        assert_eq!(frozen.partition_point(|event| event.id.0 < half), whole.partition_point(|event| event.id.0 < half));
        assert_eq!(postcard::to_allocvec(&frozen).unwrap(), postcard::to_allocvec(&whole).unwrap());
        assert!(frozen.held(..).zip(whole.iter()).all(|(read, was)| *read == *was));
        assert!(frozen.resident_from(5).eq(whole.range(5..)));
        let prefix = frozen.prefix(CHUNK_EVENTS + 9);
        assert!(prefix.iter().eq(whole.range(..CHUNK_EVENTS + 9)));
        let (Past::Frozen(shared), Past::Frozen(own)) = (&prefix.past, &frozen.past) else { panic!("both logs hold frozen chunks") };
        assert!(Arc::ptr_eq(&shared[0], &own[0]), "a prefix shares its whole chunks");
        let mut changed = prefix.clone();
        changed[3].value += 1;
        assert_eq!(prefix[3], whole[3], "a change to a shared chunk is the changer's own");
        let mut cut = frozen.clone();
        cut.truncate(CHUNK_EVENTS + 2);
        assert!(cut.iter().eq(whole.range(..CHUNK_EVENTS + 2)));
        let mut popped = ChronicleLog::frozen(events[..CHUNK_EVENTS].chunks(CHUNK_EVENTS).map(<[ChronicleEvent]>::to_vec));
        assert_eq!(popped.pop().map(|event| event.id.index()), Some(CHUNK_EVENTS - 1));
        assert_eq!(popped.len(), CHUNK_EVENTS - 1);
    }

    #[test]
    fn sealing_keeps_resident_what_it_is_told_counts_the_rest_and_leaves_ids_alone() {
        let mut log = log(10);
        log.seal(6, |event| event.id == EventId(2));
        assert_eq!((log.len(), log.first_recent(), log.resident()), (10, 6, 5));
        assert_eq!(log.iter().map(|event| event.id.0).collect::<Vec<_>>(), [2, 6, 7, 8, 9]);
        assert_eq!(log.get(2).map(|event| event.id), Some(EventId(2)));
        assert!(log.get(3).is_none() && log.get(10).is_none());
        assert_eq!(log[7].id, EventId(7));
        assert_eq!(log.unresident_by_kind(), [2, 3], "ids 0 and 4 are kind 0, ids 1, 3 and 5 are kind 1, id 2 was kept");
        assert_eq!(log.partition_point(|event| event.time.0 < 75), 8);
        assert_eq!(log.range(6..8).map(|event| event.id.0).collect::<Vec<_>>(), [6, 7]);
        log.push(event(10, 0));
        assert_eq!((log.len(), log.last().map(|event| event.id)), (11, Some(EventId(10))));
    }

    #[test]
    fn events_kept_from_a_sealed_stretch_sleep_until_one_is_read_and_say_when_they_were_without_waking() {
        let whole = log(9000);
        let mut sealed = whole.clone();
        sealed.seal(4000, |event| event.id.0.is_multiple_of(2) || event.id.0 < 3);
        sealed.seal(8000, |event| event.id.0.is_multiple_of(3));
        let open = |log: &ChronicleLog| log.kept.events.awake().count();
        assert!(sealed.kept.len() > 3000 && open(&sealed) < 2048, "{} of {} open", open(&sealed), sealed.kept.len());
        let resting = open(&sealed);
        for index in 0..whole.len() { assert!(sealed.time_of(index).is_none_or(|at| at == whole[index].time)); }
        assert_eq!((0..8000).filter(|index| sealed.time_of(*index).is_some()).count(), sealed.kept.len());
        assert_eq!(sealed.count_by_kind(), whole.count_by_kind());
        assert!(sealed.kept_in_order());
        assert_eq!(open(&sealed), resting, "none of that opens a page");
        for kind in 0..3 {
            let kind = ChronicleKindId(kind);
            let held: Vec<_> = sealed.iter().filter(|event| event.kind == kind).collect();
            assert_eq!(sealed.of_kind(kind).collect::<Vec<_>>(), held);
            assert_eq!(sealed.of_kind(kind).rev().collect::<Vec<_>>(), held.into_iter().rev().collect::<Vec<_>>());
        }
        assert!(sealed.iter().all(|event| *event == whole[event.id.index()]));
        assert_eq!(sealed.iter().len(), sealed.resident());
        assert_eq!((sealed[2].id, sealed.get(5)), (EventId(2), None));
        let bytes = sealed.resident_bytes();
        sealed.rest();
        assert!(open(&sealed) == resting && sealed.resident_bytes() < bytes);
        assert!(sealed.held(..).map(Cow::into_owned).eq(whole.iter().cloned()));
    }

    #[test]
    #[should_panic(expected = "event 3 was sealed")]
    fn a_sealed_event_is_not_read_as_something_else() {
        let mut log = log(10);
        log.seal(6, |_| false);
        let _ = &log[3];
    }

    #[test]
    fn a_range_reads_the_events_with_those_ids_either_way() {
        let mut log = log(10);
        log.seal(4, |_| false);
        fn ids<'a>(events: impl Iterator<Item = &'a ChronicleEvent>) -> Vec<usize> { events.map(|event| event.id.index()).collect() }
        assert_eq!(ids(log.range(6..9)), [6, 7, 8]);
        assert_eq!(ids(log.range(8..)), [8, 9]);
        assert_eq!(ids(log.range(4..=5).rev()), [5, 4]);
        assert!(log.range(10..).next().is_none());
    }

    #[test]
    #[should_panic(expected = "event 3 was sealed")]
    fn a_range_into_sealed_events_is_refused() {
        let mut log = log(10);
        log.seal(6, |_| false);
        let _ = log.range(3..8);
    }

    #[test]
    fn a_log_that_sealed_nothing_reads_as_the_plain_sequence_it_was() {
        let log = log(5);
        assert!(!log.is_sealed());
        assert_eq!(log.range(..).len(), 5);
        assert_eq!(ChronicleLog::from(log.iter().cloned().collect::<Vec<_>>()), log);
    }
}
