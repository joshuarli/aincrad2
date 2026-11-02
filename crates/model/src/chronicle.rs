use crate::state::ChronicleEvent;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::ops::{Bound, Index, RangeBounds};

/// Everything that happened, indexed by event id. A log keeps every event unless it was told to retire the old ones: then
/// the ones before `first_recent` are only those it was told to keep, and the rest are counted by kind and gone.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct ChronicleLog {
    kept: Vec<ChronicleEvent>,
    recent: Vec<ChronicleEvent>,
    first_recent: usize,
    retired: Vec<u64>,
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
    pub fn prefix_eq(&self, other: &Self, len: usize) -> bool { len <= self.len() && len <= other.len() && self.range(..len).eq(other.range(..len)) }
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
    pub fn resident(&self) -> usize { self.kept.len() + self.recent.len() }
    /// How many events of each kind were retired and not kept, by kind index.
    pub fn retired_by_kind(&self) -> &[u64] { &self.retired }

    /// Retires the events before id `upto`: those `keep` accepts stay, in order, and the rest are counted by kind and dropped.
    pub fn retire(&mut self, upto: usize, mut keep: impl FnMut(&ChronicleEvent) -> bool) {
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

    fn positional(events: Vec<ChronicleEvent>) -> Self { Self { kept: Vec::new(), recent: events, first_recent: 0, retired: Vec::new() } }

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

impl Serialize for ChronicleLog {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if a2_base::ids::events_held_walk() { return serializer.collect_seq(std::iter::empty::<&ChronicleEvent>()); }
        serializer.collect_seq(self.iter())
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
