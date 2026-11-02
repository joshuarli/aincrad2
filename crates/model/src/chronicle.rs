use crate::state::ChronicleEvent;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::ops::{Bound, Index, RangeBounds};
use std::sync::Arc;

pub const SEALED_SEGMENT_EVENTS: usize = 65_536;
const SEALED_COMPRESSION_LEVEL: i32 = 3;

/// Everything that happened, indexed by event id. A log keeps every event unless it was told to retire or seal the old ones:
/// then the ones before `first_recent` that it reads by reference are only those it was told to keep. Retired events are
/// counted by kind and gone; sealed events are also held compressed, in order, and `held` reads them back.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct ChronicleLog {
    kept: Vec<ChronicleEvent>,
    recent: Vec<ChronicleEvent>,
    first_recent: usize,
    retired: Vec<u64>,
    past: Past,
}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
enum Past { #[default] Whole, Retired, Sealed(Vec<SealedSegment>) }

#[derive(Clone, PartialEq, Eq, Debug)]
struct SealedSegment { first: usize, events: usize, compressed: Arc<[u8]> }
impl SealedSegment {
    fn seal(events: &[ChronicleEvent]) -> Self {
        let raw = postcard::to_allocvec(events).expect("chronicle events serialize");
        let compressed = zstd::bulk::compress(&raw, SEALED_COMPRESSION_LEVEL).expect("chronicle events compress");
        Self { first: events[0].id.index(), events: events.len(), compressed: compressed.into() }
    }
    fn open(&self) -> Vec<ChronicleEvent> {
        let raw = zstd::stream::decode_all(&*self.compressed).expect("a sealed segment decompresses");
        let events: Vec<ChronicleEvent> = postcard::from_bytes(&raw).expect("a sealed segment decodes");
        assert_eq!(events.len(), self.events, "a sealed segment holds what was sealed");
        events
    }
    fn end(&self) -> usize { self.first + self.events }
}

impl ChronicleLog {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.first_recent + self.recent.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn capacity(&self) -> usize { self.recent.capacity() }
    pub fn reserve_exact(&mut self, additional: usize) { self.recent.reserve_exact(additional); }
    pub fn push(&mut self, event: ChronicleEvent) { self.recent.push(event); }
    pub fn get(&self, index: usize) -> Option<&ChronicleEvent> {
        match index.checked_sub(self.first_recent) {
            Some(at) => self.recent.get(at),
            None => self.kept.binary_search_by_key(&index, |event| event.id.index()).ok().map(|at| &self.kept[at]),
        }
    }
    pub fn last(&self) -> Option<&ChronicleEvent> { self.recent.last() }
    pub fn last_mut(&mut self) -> Option<&mut ChronicleEvent> { self.recent.last_mut() }
    pub fn iter(&self) -> Events<'_> { Events { kept: self.kept.iter(), recent: self.recent.iter() } }
    /// The events with ids in `ids`, in id order. Panics if the range reaches events that were retired or never recorded.
    pub fn range(&self, ids: impl RangeBounds<usize>) -> Events<'_> {
        let start = match ids.start_bound() { Bound::Included(&at) => at, Bound::Excluded(&at) => at + 1, Bound::Unbounded => 0 };
        let end = match ids.end_bound() { Bound::Included(&at) => at + 1, Bound::Excluded(&at) => at, Bound::Unbounded => self.len() };
        assert!(start <= end && end <= self.len(), "events {start}..{end} are not all recorded; the chronicle holds {}", self.len());
        Events { kept: [].iter(), recent: self.recent[self.at(start)..self.at(end)].iter() }
    }
    /// Whether the first `len` events of both logs are recorded and the same.
    pub fn prefix_eq(&self, other: &Self, len: usize) -> bool { len <= self.len() && len <= other.len() && self.held(..len).eq(other.held(..len)) }
    /// Which log this is while it is borrowed: two logs alive at once never share one, and a log that grew has another.
    pub fn identity(&self) -> LogIdentity { LogIdentity { kept: self.kept.as_ptr(), recent: self.recent.as_ptr(), len: self.len() } }
    pub fn iter_mut(&mut self) -> std::iter::Chain<std::slice::IterMut<'_, ChronicleEvent>, std::slice::IterMut<'_, ChronicleEvent>> { self.kept.iter_mut().chain(self.recent.iter_mut()) }
    pub fn truncate(&mut self, len: usize) { self.recent.truncate(len.saturating_sub(self.first_recent)); }
    pub fn pop(&mut self) -> Option<ChronicleEvent> { self.recent.pop() }
    pub fn clear(&mut self) { *self = Self::default(); }
    /// The id of the first recent event that does not satisfy `before`, or the next id if all do. Events retired are not looked at.
    pub fn partition_point(&self, before: impl FnMut(&ChronicleEvent) -> bool) -> usize { self.first_recent + self.recent.partition_point(before) }
    pub fn insert(&mut self, index: usize, event: ChronicleEvent) { self.recent.insert(index - self.first_recent, event); }
    pub fn sort_by_key<K: Ord>(&mut self, key: impl FnMut(&ChronicleEvent) -> K) { self.recent.sort_by_key(key); }

    pub fn recent(&self) -> &[ChronicleEvent] { &self.recent }
    /// Whether the events kept from the retired stretch are in id order and from before the recent ones.
    pub fn kept_in_order(&self) -> bool { self.kept.windows(2).all(|pair| pair[0].id < pair[1].id) && self.kept.last().is_none_or(|last| last.id.index() < self.first_recent) }
    pub fn first_recent(&self) -> usize { self.first_recent }
    pub fn is_retired(&self) -> bool { self.first_recent > 0 }
    /// Whether the events before `first_recent` that were not kept are gone, so the whole history can no longer be read.
    pub fn dropped_events(&self) -> bool { matches!(self.past, Past::Retired) }
    pub fn sealed_bytes(&self) -> usize { match &self.past { Past::Sealed(segments) => segments.iter().map(|segment| segment.compressed.len()).sum(), _ => 0 } }

    /// Every event the log still holds with an id in `ids`, in id order: resident ones borrowed, sealed ones decoded a
    /// segment at a time. A log that retired events holds only those it kept of them.
    pub fn held(&self, ids: impl RangeBounds<usize>) -> Held<'_> {
        let start = match ids.start_bound() { Bound::Included(&at) => at, Bound::Excluded(&at) => at + 1, Bound::Unbounded => 0 };
        let end = match ids.end_bound() { Bound::Included(&at) => at + 1, Bound::Excluded(&at) => at, Bound::Unbounded => self.len() };
        assert!(start <= end && end <= self.len(), "events {start}..{end} are not all recorded; the chronicle holds {}", self.len());
        let recent = &self.recent[start.saturating_sub(self.first_recent).min(self.recent.len())..end.saturating_sub(self.first_recent).min(self.recent.len())];
        let (segments, kept): (&[SealedSegment], &[ChronicleEvent]) = match &self.past {
            Past::Sealed(segments) => (&segments[segments.partition_point(|segment| segment.end() <= start)..segments.partition_point(|segment| segment.first < end)], &[]),
            Past::Retired => (&[], &self.kept[self.kept.partition_point(|event| event.id.index() < start)..self.kept.partition_point(|event| event.id.index() < end)]),
            Past::Whole => (&[], &[]),
        };
        let sealed_end = end.min(self.first_recent);
        let in_segments: usize = segments.iter().map(|segment| segment.end().min(sealed_end) - segment.first.max(start)).sum();
        Held { segments: segments.iter(), opened: Vec::new().into_iter(), start, end: sealed_end, kept: kept.iter(), recent: recent.iter(), remaining: in_segments + kept.len() + recent.len() }
    }
    pub fn resident(&self) -> usize { self.kept.len() + self.recent.len() }
    /// How many events of each kind were retired and not kept, by kind index.
    pub fn retired_by_kind(&self) -> &[u64] { &self.retired }

    /// Retires the events before id `upto`: those `keep` accepts stay, in order, and the rest are counted by kind and dropped.
    pub fn retire(&mut self, upto: usize, keep: impl FnMut(&ChronicleEvent) -> bool) {
        match self.past { Past::Whole | Past::Retired => self.past = Past::Retired, Past::Sealed(_) => panic!("a chronicle that seals its past cannot also drop it") }
        self.move_past(upto, keep);
    }
    /// Seals the events before id `upto`: all of them are held compressed, those `keep` accepts also stay resident, and the
    /// rest are counted by kind as retired ones are.
    pub fn seal(&mut self, upto: usize, keep: impl FnMut(&ChronicleEvent) -> bool) {
        let cut = upto.checked_sub(self.first_recent).expect("sealing moves forward");
        assert!(cut <= self.recent.len(), "sealing up to an event that was never recorded");
        let mut segments = match std::mem::take(&mut self.past) { Past::Whole => Vec::new(), Past::Sealed(segments) => segments, Past::Retired => panic!("a chronicle that dropped its past cannot seal it") };
        segments.extend(self.recent[..cut].chunks(SEALED_SEGMENT_EVENTS).map(SealedSegment::seal));
        self.past = Past::Sealed(segments);
        self.move_past(upto, keep);
    }
    fn move_past(&mut self, upto: usize, mut keep: impl FnMut(&ChronicleEvent) -> bool) {
        let cut = upto.checked_sub(self.first_recent).expect("retiring moves forward");
        assert!(cut <= self.recent.len(), "retiring up to an event that was never recorded");
        for event in self.recent.drain(..cut) {
            if keep(&event) { self.kept.push(event); } else {
                let kind = event.kind.index();
                if self.retired.len() <= kind { self.retired.resize(kind + 1, 0); }
                self.retired[kind] += 1;
            }
        }
        self.first_recent = upto;
        if self.recent.capacity() > 2 * self.recent.len().max(1024) { self.recent.shrink_to(self.recent.len() + self.recent.len() / 4); }
    }

    fn positional(events: Vec<ChronicleEvent>) -> Self { Self { kept: Vec::new(), recent: events, first_recent: 0, retired: Vec::new(), past: Past::Whole } }

    fn at(&self, index: usize) -> usize {
        index.checked_sub(self.first_recent).unwrap_or_else(|| panic!("event {index} was retired from the chronicle, which holds from {} on", self.first_recent))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LogIdentity { kept: *const ChronicleEvent, recent: *const ChronicleEvent, len: usize }

/// The events a log holds, in id order: those kept from the retired stretch, then the recent ones.
#[derive(Clone)]
pub struct Events<'a> { kept: std::slice::Iter<'a, ChronicleEvent>, recent: std::slice::Iter<'a, ChronicleEvent> }
impl<'a> Iterator for Events<'a> {
    type Item = &'a ChronicleEvent;
    fn next(&mut self) -> Option<&'a ChronicleEvent> { self.kept.next().or_else(|| self.recent.next()) }
    fn size_hint(&self) -> (usize, Option<usize>) { let len = self.kept.len() + self.recent.len(); (len, Some(len)) }
}
impl DoubleEndedIterator for Events<'_> { fn next_back(&mut self) -> Option<Self::Item> { self.recent.next_back().or_else(|| self.kept.next_back()) } }
impl ExactSizeIterator for Events<'_> {}

/// The events a log holds in a stretch of ids, sealed ones decoded a segment at a time.
#[derive(Clone)]
pub struct Held<'a> {
    segments: std::slice::Iter<'a, SealedSegment>,
    opened: std::vec::IntoIter<ChronicleEvent>,
    start: usize,
    end: usize,
    kept: std::slice::Iter<'a, ChronicleEvent>,
    recent: std::slice::Iter<'a, ChronicleEvent>,
    remaining: usize,
}
impl<'a> Iterator for Held<'a> {
    type Item = Cow<'a, ChronicleEvent>;
    fn next(&mut self) -> Option<Cow<'a, ChronicleEvent>> {
        let next = loop {
            if let Some(event) = self.opened.next() { break Some(Cow::Owned(event)); }
            let Some(segment) = self.segments.next() else { break self.kept.next().or_else(|| self.recent.next()).map(Cow::Borrowed) };
            let (from, to) = (self.start.max(segment.first) - segment.first, self.end.min(segment.end()) - segment.first);
            let mut events = segment.open();
            events.truncate(to);
            self.opened = events.split_off(from).into_iter();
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
        self.get(index).unwrap_or_else(|| if index >= self.len() { panic!("event {index} was never recorded") } else { panic!("event {index} was retired from the chronicle, which holds from {} on", self.first_recent) })
    }
}
impl std::ops::IndexMut<usize> for ChronicleLog {
    fn index_mut(&mut self, index: usize) -> &mut ChronicleEvent {
        match index.checked_sub(self.first_recent) {
            Some(at) => &mut self.recent[at],
            None => { let at = self.kept.binary_search_by_key(&index, |event| event.id.index()).unwrap_or_else(|_| panic!("event {index} was retired from the chronicle")); &mut self.kept[at] }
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
        assert!(!sealed.dropped_events() && sealed.sealed_bytes() > 0);
    }

    #[test]
    #[should_panic(expected = "dropped its past cannot seal it")]
    fn a_log_that_dropped_events_cannot_seal_more() {
        let mut log = log(10);
        log.retire(3, |_| false);
        log.seal(6, |_| false);
    }

    #[test]
    fn retiring_keeps_what_it_is_told_counts_the_rest_and_leaves_ids_alone() {
        let mut log = log(10);
        log.retire(6, |event| event.id == EventId(2));
        assert_eq!((log.len(), log.first_recent(), log.resident()), (10, 6, 5));
        assert_eq!(log.iter().map(|event| event.id.0).collect::<Vec<_>>(), [2, 6, 7, 8, 9]);
        assert_eq!(log.get(2).map(|event| event.id), Some(EventId(2)));
        assert!(log.get(3).is_none() && log.get(10).is_none());
        assert_eq!(log[7].id, EventId(7));
        assert_eq!(log.retired_by_kind(), [2, 3], "ids 0 and 4 are kind 0, ids 1, 3 and 5 are kind 1, id 2 was kept");
        assert_eq!(log.partition_point(|event| event.time.0 < 75), 8);
        assert_eq!(log.range(6..8).map(|event| event.id.0).collect::<Vec<_>>(), [6, 7]);
        log.push(event(10, 0));
        assert_eq!((log.len(), log.last().map(|event| event.id)), (11, Some(EventId(10))));
    }

    #[test]
    #[should_panic(expected = "event 3 was retired")]
    fn a_retired_event_is_not_read_as_something_else() {
        let mut log = log(10);
        log.retire(6, |_| false);
        let _ = &log[3];
    }

    #[test]
    fn a_range_reads_the_events_with_those_ids_either_way() {
        let mut log = log(10);
        log.retire(4, |_| false);
        fn ids<'a>(events: impl Iterator<Item = &'a ChronicleEvent>) -> Vec<usize> { events.map(|event| event.id.index()).collect() }
        assert_eq!(ids(log.range(6..9)), [6, 7, 8]);
        assert_eq!(ids(log.range(8..)), [8, 9]);
        assert_eq!(ids(log.range(4..=5).rev()), [5, 4]);
        assert!(log.range(10..).next().is_none());
    }

    #[test]
    #[should_panic(expected = "event 3 was retired")]
    fn a_range_into_retired_events_is_refused() {
        let mut log = log(10);
        log.retire(6, |_| false);
        let _ = log.range(3..8);
    }

    #[test]
    fn a_log_that_retired_nothing_reads_as_the_plain_sequence_it_was() {
        let log = log(5);
        assert!(!log.is_retired());
        assert_eq!(log.range(..).len(), 5);
        assert_eq!(ChronicleLog::from(log.iter().cloned().collect::<Vec<_>>()), log);
    }
}
