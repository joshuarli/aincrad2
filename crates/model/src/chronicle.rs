use crate::state::ChronicleEvent;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::ops::{Index, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo};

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
    pub fn iter_mut(&mut self) -> std::iter::Chain<std::slice::IterMut<'_, ChronicleEvent>, std::slice::IterMut<'_, ChronicleEvent>> { self.kept.iter_mut().chain(self.recent.iter_mut()) }
    pub fn truncate(&mut self, len: usize) { self.recent.truncate(len.saturating_sub(self.first_recent)); }
    pub fn pop(&mut self) -> Option<ChronicleEvent> { self.recent.pop() }
    pub fn clear(&mut self) { *self = Self::default(); }
    /// The id of the first recent event that does not satisfy `before`, or the next id if all do. Events retired are not looked at.
    pub fn partition_point(&self, before: impl FnMut(&ChronicleEvent) -> bool) -> usize { self.first_recent + self.recent.partition_point(before) }
    pub fn insert(&mut self, index: usize, event: ChronicleEvent) { self.recent.insert(index - self.first_recent, event); }
    pub fn sort_by_key<K: Ord>(&mut self, key: impl FnMut(&ChronicleEvent) -> K) { self.recent.sort_by_key(key); }
    pub fn chunks(&self, size: usize) -> std::slice::Chunks<'_, ChronicleEvent> { self.recent.chunks(size) }

    /// Every event, as a slice by id. Panics once old events have been retired: nothing that needs the whole history can be answered then.
    pub fn all(&self) -> &[ChronicleEvent] {
        assert!(!self.is_retired(), "this chronicle retired its old events and holds only {} of {}", self.resident(), self.len());
        &self.recent
    }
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

    fn rebuilt(events: Vec<ChronicleEvent>) -> Self {
        let mut start = events.len();
        while start > 0 && (start == events.len() || events[start - 1].id.index() + 1 == events[start].id.index()) { start -= 1; }
        let first_recent = events.get(start).map_or(0, |event| event.id.index());
        if start == 0 { return Self { kept: Vec::new(), recent: events, first_recent, retired: Vec::new() }; }
        let mut kept = events;
        let recent = kept.split_off(start);
        Self { kept, recent, first_recent, retired: Vec::new() }
    }

    fn at(&self, index: usize) -> usize {
        index.checked_sub(self.first_recent).unwrap_or_else(|| panic!("event {index} was retired from the chronicle, which holds from {} on", self.first_recent))
    }
}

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
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { Vec::<ChronicleEvent>::deserialize(deserializer).map(Self::rebuilt) }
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
impl Index<Range<usize>> for ChronicleLog { type Output = [ChronicleEvent]; fn index(&self, range: Range<usize>) -> &[ChronicleEvent] { &self.recent[self.at(range.start)..self.at(range.end)] } }
impl Index<RangeFrom<usize>> for ChronicleLog { type Output = [ChronicleEvent]; fn index(&self, range: RangeFrom<usize>) -> &[ChronicleEvent] { &self.recent[self.at(range.start)..] } }
impl Index<RangeTo<usize>> for ChronicleLog { type Output = [ChronicleEvent]; fn index(&self, range: RangeTo<usize>) -> &[ChronicleEvent] { &self.recent[..self.at(range.end)] } }
impl Index<RangeInclusive<usize>> for ChronicleLog { type Output = [ChronicleEvent]; fn index(&self, range: RangeInclusive<usize>) -> &[ChronicleEvent] { &self.recent[self.at(*range.start())..=self.at(*range.end())] } }
impl Index<RangeFull> for ChronicleLog { type Output = [ChronicleEvent]; fn index(&self, _: RangeFull) -> &[ChronicleEvent] { self.all() } }
impl FromIterator<ChronicleEvent> for ChronicleLog { fn from_iter<I: IntoIterator<Item = ChronicleEvent>>(events: I) -> Self { Self::rebuilt(events.into_iter().collect()) } }
impl<'a> IntoIterator for &'a ChronicleLog {
    type Item = &'a ChronicleEvent;
    type IntoIter = Events<'a>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}
impl Extend<ChronicleEvent> for ChronicleLog { fn extend<I: IntoIterator<Item = ChronicleEvent>>(&mut self, events: I) { self.recent.extend(events); } }
impl From<Vec<ChronicleEvent>> for ChronicleLog { fn from(events: Vec<ChronicleEvent>) -> Self { Self::rebuilt(events) } }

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
        assert_eq!(log[6..8].iter().map(|event| event.id.0).collect::<Vec<_>>(), [6, 7]);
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
    #[should_panic(expected = "retired its old events")]
    fn the_whole_history_is_refused_once_part_of_it_is_gone() {
        let mut log = log(10);
        log.retire(6, |_| false);
        let _ = log.all();
    }

    #[test]
    fn a_log_that_retired_nothing_reads_as_the_plain_sequence_it_was() {
        let log = log(5);
        assert!(!log.is_retired());
        assert_eq!(log.all().len(), 5);
        assert_eq!(ChronicleLog::from(log.all().to_vec()), log);
    }
}
