use crate::state::ChronicleEvent;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::ops::{Bound, Index, RangeBounds};
use std::sync::Arc;

/// How many events a sealed segment, a frozen chunk and a stored chronicle frame hold, but for the last of a log.
pub const CHUNK_EVENTS: usize = 65_536;
const SEALED_COMPRESSION_LEVEL: i32 = 3;

/// Everything that happened, indexed by event id. A log keeps every event resident unless it was told to seal the old ones:
/// then all of them are held compressed, in order, and `held` reads them back, but the ones before `first_recent` that it
/// reads by reference are only those it was told to keep; the rest are counted by kind. A log loaded whole may instead hold
/// its events before `first_recent` in frozen chunks that the logs of earlier moments of the same run share.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct ChronicleLog {
    kept: Vec<ChronicleEvent>,
    recent: Vec<ChronicleEvent>,
    first_recent: usize,
    unresident: Vec<u64>,
    past: Past,
}

#[derive(Clone, Default, PartialEq, Eq, Debug)]
enum Past { #[default] Whole, Sealed(Vec<SealedSegment>), Frozen(Vec<Arc<[ChronicleEvent]>>), Shared(Arc<ChronicleLog>) }

#[derive(Clone, PartialEq, Eq, Debug)]
struct SealedSegment { first: usize, events: usize, compressed: Arc<[u8]> }
impl SealedSegment {
    fn seal(events: &[ChronicleEvent]) -> Self {
        let raw = postcard::to_allocvec(events).expect("chronicle events serialize");
        let compressed = zstd::bulk::compress(&raw, SEALED_COMPRESSION_LEVEL).expect("chronicle events compress");
        Self { first: events[0].id.index(), events: events.len(), compressed: compressed.into() }
    }
    fn open(&self) -> Vec<ChronicleEvent> {
        let size = zstd::decompressed_size(&self.compressed).expect("a sealed segment records its decompressed size");
        let size = usize::try_from(size).expect("a sealed segment's decompressed size fits in memory");
        let raw = zstd::bulk::decompress(&self.compressed, size).expect("a sealed segment decompresses");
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
    /// An ordinal view of `held(..)`, including its segment gaps and excluding retained edits to sealed events.
    /// Construction opens each selected segment in traversal order and can panic wherever collecting `held(..)` would.
    pub fn positional_view(&self) -> ChroniclePositionalView<'_> { ChroniclePositionalView::new(self.held(..)) }
    /// The sequence and source semantics that `unseal(); iter()` would expose.
    /// A directly sealed log is reconstructed from held segments; all other logs,
    /// including shared logs over sealed bases, retain their actual resident traversal.
    pub fn unsealed_view(&self) -> UnsealedChronicleView<'_> {
        match self.past {
            Past::Sealed(_) => UnsealedChronicleView::Reconstructed(self.positional_view()),
            _ => UnsealedChronicleView::Resident(ChroniclePositionalView::from_resident(self.iter())),
        }
    }
    pub fn get(&self, index: usize) -> Option<&ChronicleEvent> {
        match index.checked_sub(self.first_recent) {
            Some(at) => self.recent.get(at),
            None => match &self.past {
                Past::Frozen(chunks) => Some(&chunks[index / CHUNK_EVENTS][index % CHUNK_EVENTS]),
                Past::Shared(base) => base.get(index),
                _ => self.kept.binary_search_by_key(&index, |event| event.id.index()).ok().map(|at| &self.kept[at]),
            },
        }
    }
    pub fn last(&self) -> Option<&ChronicleEvent> { self.recent.last().or_else(|| match &self.past { Past::Frozen(chunks) => chunks.last().and_then(|chunk| chunk.last()), Past::Shared(base) => base.last(), _ => None }) }
    pub fn last_mut(&mut self) -> Option<&mut ChronicleEvent> { self.thaw_last_if_tail_empty(); self.recent.last_mut() }
    pub fn iter(&self) -> Events<'_> { self.events(0, self.len()) }
    /// The events with ids in `ids`, in id order. Panics if the range reaches events that were sealed away or never recorded.
    pub fn range(&self, ids: impl RangeBounds<usize>) -> Events<'_> {
        let (start, end) = bounds(ids, self.len());
        if let Past::Shared(base) = &self.past { return self.over(base.range(start.min(self.first_recent)..end.min(self.first_recent)), start, end); }
        if matches!(self.past, Past::Sealed(_)) { let _ = (self.at(start), self.at(end)); }
        self.events(start, end)
    }
    /// The resident events with ids from `from` on: every event, but for a sealed log only those after its sealed stretch.
    pub fn resident_from(&self, from: usize) -> Events<'_> {
        if let Past::Shared(base) = &self.past { return self.over(base.resident_from(from.min(self.first_recent)), from.min(self.len()), self.len()); }
        let start = if matches!(self.past, Past::Sealed(_)) { from.max(self.first_recent) } else { from };
        self.events(start.min(self.len()), self.len())
    }
    fn events(&self, start: usize, end: usize) -> Events<'_> {
        let tail = &self.recent[start.saturating_sub(self.first_recent).min(self.recent.len())..end.saturating_sub(self.first_recent).min(self.recent.len())];
        match &self.past {
            Past::Frozen(chunks) => Events { kept: [].iter(), frozen: Chunked::of(chunks, start.min(self.first_recent), end.min(self.first_recent)), base: None, recent: tail.iter(), before_done: false },
            Past::Shared(base) => self.over(base.events(start.min(self.first_recent), end.min(self.first_recent)), start, end),
            _ if start == 0 && end == self.len() => Events { kept: self.kept.iter(), frozen: Chunked::default(), base: None, recent: self.recent.iter(), before_done: false },
            _ => Events { kept: [].iter(), frozen: Chunked::default(), base: None, recent: tail.iter(), before_done: false },
        }
    }
    fn over<'a>(&'a self, base: Events<'a>, start: usize, end: usize) -> Events<'a> {
        let tail = &self.recent[start.saturating_sub(self.first_recent).min(self.recent.len())..end.saturating_sub(self.first_recent).min(self.recent.len())];
        Events { kept: [].iter(), frozen: Chunked::default(), base: Some(Box::new(base)), recent: tail.iter(), before_done: false }
    }
    /// A company's copy of this log: it reads every event recorded so far from a base it shares
    /// with this log and every other copy, and records its own after them. This log reads the
    /// same base until `settle` takes it back.
    pub fn copy(&mut self) -> Self {
        if !matches!(self.past, Past::Shared(_)) {
            let base = Arc::new(std::mem::take(self));
            *self = Self { first_recent: base.len(), past: Past::Shared(base), ..Self::default() };
        }
        assert!(self.recent.is_empty(), "a log records nothing of its own while it has copies");
        let Past::Shared(base) = &self.past else { unreachable!("the log was just shared") };
        Self { first_recent: self.first_recent, past: Past::Shared(Arc::clone(base)), ..Self::default() }
    }
    /// The events a copy recorded after its base.
    pub fn recorded(&self) -> &[ChronicleEvent] { if matches!(self.past, Past::Shared(_)) { &self.recent } else { &[] } }
    /// The events a copy recorded after its base, for the barrier to place before merging them.
    pub fn recorded_mut(&mut self) -> &mut [ChronicleEvent] { if matches!(self.past, Past::Shared(_)) { &mut self.recent } else { &mut [] } }
    /// Owns its events again once every copy is gone, with the ones it recorded after the base.
    pub fn settle(&mut self) {
        let Past::Shared(base) = std::mem::take(&mut self.past) else { return };
        let mut log = Arc::try_unwrap(base).unwrap_or_else(|_| panic!("a log settles only after its copies are gone"));
        log.recent.append(&mut self.recent);
        *self = log;
    }
    /// This log as one that owns all its events, whether or not it shares a base.
    pub fn detached(&self) -> Self {
        let Past::Shared(base) = &self.past else { return self.clone() };
        let mut log = base.detached();
        log.recent.extend(self.recent.iter().cloned());
        log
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
                Self { kept: Vec::new(), recent, first_recent, unresident: Vec::new(), past: if whole == 0 { Past::Whole } else { Past::Frozen(chunks[..whole].to_vec()) } }
            }
            _ => self.held(..len).map(Cow::into_owned).collect(),
        }
    }
    /// Which log this is while it is borrowed: two logs alive at once never share one, and a log that grew has another.
    pub fn identity(&self) -> LogIdentity {
        let past = match &self.past { Past::Frozen(chunks) => chunks.as_ptr().cast(), Past::Sealed(segments) => segments.as_ptr().cast(), Past::Shared(base) => Arc::as_ptr(base).cast(), Past::Whole => std::ptr::null() };
        LogIdentity { kept: self.kept.as_ptr(), recent: self.recent.as_ptr(), past, len: self.len() }
    }
    pub fn iter_mut(&mut self) -> std::iter::Chain<std::slice::IterMut<'_, ChronicleEvent>, std::slice::IterMut<'_, ChronicleEvent>> { self.thaw(); self.kept.iter_mut().chain(self.recent.iter_mut()) }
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
            Past::Shared(_) => panic!("a company's copy cannot cut back into the events it shares"),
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
            Past::Shared(base) => {
                let point = base.partition_by(before);
                if point < self.first_recent { point } else { self.first_recent + self.recent.partition_point(before) }
            }
            _ => self.first_recent + self.recent.partition_point(before),
        }
    }
    pub fn insert(&mut self, index: usize, event: ChronicleEvent) { if index < self.first_recent { self.thaw(); } self.recent.insert(index - self.first_recent, event); }
    pub fn sort_by_key<K: Ord>(&mut self, key: impl FnMut(&ChronicleEvent) -> K) { self.thaw(); self.recent.sort_by_key(key); }

    /// Whether the events kept resident from the sealed stretch are in id order and from before the recent ones.
    pub fn kept_in_order(&self) -> bool { self.kept.windows(2).all(|pair| pair[0].id < pair[1].id) && self.kept.last().is_none_or(|last| last.id.index() < self.first_recent) }
    pub fn first_recent(&self) -> usize { self.first_recent }
    /// Whether some events are held only sealed, so that by-reference readers see just those kept resident.
    pub fn is_sealed(&self) -> bool { match &self.past { Past::Shared(base) => base.is_sealed(), past => matches!(past, Past::Sealed(_)) && self.first_recent > 0 } }
    pub fn sealed_bytes(&self) -> usize { match &self.past { Past::Sealed(segments) => segments.iter().map(|segment| segment.compressed.len()).sum(), Past::Shared(base) => base.sealed_bytes(), _ => 0 } }

    /// Every event with an id in `ids`, in id order: resident ones borrowed, sealed ones decoded a segment at a time.
    pub fn held(&self, ids: impl RangeBounds<usize>) -> Held<'_> {
        let (start, end) = bounds(ids, self.len());
        if let Past::Shared(base) = &self.past {
            let base = base.held(start.min(self.first_recent)..end.min(self.first_recent));
            let resident = self.over(Events::default(), start, end);
            let remaining = base.len() + resident.len();
            return Held { base: Some(Box::new(base)), segments: [].iter(), opened: Vec::new().into_iter(), start, end: start, resident, remaining };
        }
        let (segments, resident): (&[SealedSegment], Events<'_>) = match &self.past {
            Past::Sealed(segments) => (&segments[segments.partition_point(|segment| segment.end() <= start)..segments.partition_point(|segment| segment.first < end)], self.events(start.max(self.first_recent), end.max(self.first_recent))),
            _ => (&[], self.events(start, end)),
        };
        let sealed_end = if segments.is_empty() { start } else { end.min(self.first_recent) };
        let in_segments: usize = segments.iter().map(|segment| segment.end().min(sealed_end) - segment.first.max(start)).sum();
        let remaining = in_segments + resident.len();
        Held { base: None, segments: segments.iter(), opened: Vec::new().into_iter(), start, end: sealed_end, resident, remaining }
    }
    pub fn resident(&self) -> usize { match &self.past { Past::Frozen(_) => self.len(), Past::Shared(base) => base.resident() + self.recent.len(), _ => self.kept.len() + self.recent.len() } }
    /// How many sealed events of each kind are not resident, by kind index.
    pub fn unresident_by_kind(&self) -> &[u64] { match &self.past { Past::Shared(base) => base.unresident_by_kind(), _ => &self.unresident } }
    /// Makes every event resident again, as a log that never sealed.
    pub fn unseal(&mut self) {
        if !matches!(self.past, Past::Sealed(_)) { return; }
        let events = self.held(..).map(Cow::into_owned).collect();
        *self = Self::positional(events);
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
        let mut segments = match std::mem::take(&mut self.past) { Past::Whole => Vec::new(), Past::Sealed(segments) => segments, Past::Frozen(_) | Past::Shared(_) => unreachable!("thawed above") };
        segments.extend(self.recent[..cut].chunks(CHUNK_EVENTS).map(SealedSegment::seal));
        self.past = Past::Sealed(segments);
        self.move_past(upto, keep);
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
        assert!(!matches!(self.past, Past::Shared(_)), "a company's copy changes only the events it recorded");
        if let Past::Frozen(chunks) = std::mem::take(&mut self.past) {
            let mut events: Vec<ChronicleEvent> = chunks.iter().flat_map(|chunk| chunk.iter().cloned()).collect();
            events.append(&mut self.recent);
            *self = Self::positional(events);
        }
    }
    fn thaw_last_if_tail_empty(&mut self) {
        if !self.recent.is_empty() { return; }
        assert!(!matches!(self.past, Past::Shared(_)), "a company's copy changes only the events it recorded");
        if let Past::Frozen(chunks) = &mut self.past && let Some(last) = chunks.pop() {
            self.recent = last.to_vec();
            self.first_recent -= CHUNK_EVENTS;
            if chunks.is_empty() { self.past = Past::Whole; }
        }
    }

    fn positional(events: Vec<ChronicleEvent>) -> Self { Self { kept: Vec::new(), recent: events, first_recent: 0, unresident: Vec::new(), past: Past::Whole } }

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
        let mut log = self.log;
        let segment = loop {
            match &log.past {
                Past::Shared(base) if index < log.first_recent => log = base,
                Past::Sealed(segments) if index < log.first_recent => {
                    let at = segments.partition_point(|segment| segment.end() <= index);
                    break segments.get(at).filter(|segment| segment.first <= index);
                }
                _ => break None,
            }
        }?;
        if self.opened.as_ref().is_none_or(|(first, _)| *first != segment.first) {
            self.opened = None;
            self.opened = Some((segment.first, segment.open()));
        }
        let (first, events) = self.opened.as_ref().unwrap();
        events.get(index - first)
    }
}

/// Ordinal access to a chronicle traversal, retaining at most one decoded segment.
/// A held traversal opens every selected segment during construction, as collecting `held(..)` does.
pub struct ChroniclePositionalView<'a> {
    spans: Vec<PositionalSpan<'a>>,
    len: usize,
    opened: Option<(usize, Vec<ChronicleEvent>)>,
}

/// Whether literal unsealing reconstructs a log or leaves its resident traversal intact.
pub enum UnsealedChronicleView<'a> {
    Reconstructed(ChroniclePositionalView<'a>),
    Resident(ChroniclePositionalView<'a>),
}

struct PositionalSpan<'a> { end: usize, source: PositionalSource<'a> }
enum PositionalSource<'a> {
    Segment { segment: &'a SealedSegment, from: usize },
    Resident(&'a [ChronicleEvent]),
}

impl<'a> ChroniclePositionalView<'a> {
    fn new(held: Held<'a>) -> Self {
        let mut view = Self { spans: Vec::new(), len: 0, opened: None };
        view.append(held);
        view
    }

    fn from_resident(events: Events<'a>) -> Self {
        let mut view = Self { spans: Vec::new(), len: 0, opened: None };
        view.append_resident(events);
        view
    }

    fn append(&mut self, held: Held<'a>) {
        if let Some(base) = held.base { self.append(*base); }
        for segment in held.segments {
            let (from, to) = segment_offsets(segment, held.start, held.end);
            let mut events = segment.open();
            events.truncate(to);
            events.drain(..from);
            self.len += events.len();
            self.spans.push(PositionalSpan { end: self.len, source: PositionalSource::Segment { segment, from } });
        }
        self.append_resident(held.resident);
    }

    fn append_resident(&mut self, events: Events<'a>) {
        if !events.before_done {
            self.append_slice(events.kept.as_slice());
            self.append_slice(events.frozen.front.as_slice());
            for chunk in events.frozen.chunks { self.append_slice(chunk); }
            self.append_slice(events.frozen.back.as_slice());
            if let Some(base) = events.base { self.append_resident(*base); }
        }
        self.append_slice(events.recent.as_slice());
    }

    fn append_slice(&mut self, events: &'a [ChronicleEvent]) {
        if events.is_empty() { return; }
        self.len += events.len();
        self.spans.push(PositionalSpan { end: self.len, source: PositionalSource::Resident(events) });
    }

    /// Number of events yielded by the held traversal, which may differ from the log length.
    pub fn len(&self) -> usize { self.len }
    /// Whether the held traversal yields no events.
    pub fn is_empty(&self) -> bool { self.len == 0 }
    /// The event at a zero-based traversal ordinal, or `None` outside the traversal.
    pub fn get(&mut self, ordinal: usize) -> Option<&ChronicleEvent> {
        let at = self.spans.partition_point(|span| span.end <= ordinal);
        let span = self.spans.get(at)?;
        let offset = ordinal - if at == 0 { 0 } else { self.spans[at - 1].end };
        match &span.source {
            PositionalSource::Resident(events) => events.get(offset),
            PositionalSource::Segment { segment, from } => {
                if self.opened.as_ref().is_none_or(|(opened, _)| *opened != at) {
                    self.opened = None;
                    self.opened = Some((at, segment.open()));
                }
                self.opened.as_ref().unwrap().1.get(from + offset)
            }
        }
    }
}

/// A positional view whose cache can be read without replacing the view.
pub struct ChronicleViewCell<'a>(std::cell::RefCell<ChroniclePositionalView<'a>>);
/// An exclusive read of a positional view and its single-segment cache.
pub struct ChronicleViewGuard<'v, 'a>(std::cell::RefMut<'v, ChroniclePositionalView<'a>>);
impl<'a> ChronicleViewCell<'a> {
    /// Wraps a view for sequential access.
    pub fn new(view: ChroniclePositionalView<'a>) -> Self { Self(std::cell::RefCell::new(view)) }
    /// Borrows the cache for sequential access.
    pub fn borrow_mut(&self) -> ChronicleViewGuard<'_, 'a> { ChronicleViewGuard(self.0.borrow_mut()) }
    /// Number of events in the view.
    pub fn len(&self) -> usize { self.0.borrow().len() }
    /// Whether the view is empty.
    pub fn is_empty(&self) -> bool { self.0.borrow().is_empty() }
}
impl ChronicleViewGuard<'_, '_> {
    /// Number of events in the view.
    pub fn len(&self) -> usize { self.0.len() }
    /// Whether the view is empty.
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    /// Reads an event at a traversal ordinal, opening its segment if needed.
    pub fn get(&mut self, ordinal: usize) -> Option<&ChronicleEvent> { self.0.get(ordinal) }
    /// The same event, borrowed for as long as the borrow of the view it comes from.
    pub fn get_ref<'g>(&'g mut self, ordinal: usize) -> Option<&'g ChronicleEvent> {
        let inner: &'g mut ChroniclePositionalView<'_> = &mut *self.0;
        inner.get(ordinal)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LogIdentity { kept: *const ChronicleEvent, recent: *const ChronicleEvent, past: *const u8, len: usize }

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
pub struct Events<'a> { kept: std::slice::Iter<'a, ChronicleEvent>, frozen: Chunked<'a>, base: Option<Box<Events<'a>>>, recent: std::slice::Iter<'a, ChronicleEvent>, before_done: bool }
impl<'a> Iterator for Events<'a> {
    type Item = &'a ChronicleEvent;
    fn next(&mut self) -> Option<&'a ChronicleEvent> {
        if !self.before_done {
            if let Some(event) = self.kept.next().or_else(|| self.frozen.next()).or_else(|| self.base.as_mut().and_then(|base| base.next())) { return Some(event); }
            self.before_done = true;
        }
        self.recent.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) { let len = self.kept.len() + self.frozen.len + self.base.as_ref().map_or(0, |base| base.len()) + self.recent.len(); (len, Some(len)) }
}
impl DoubleEndedIterator for Events<'_> { fn next_back(&mut self) -> Option<Self::Item> { self.recent.next_back().or_else(|| self.base.as_mut().and_then(|base| base.next_back())).or_else(|| self.frozen.next_back()).or_else(|| self.kept.next_back()) } }
impl ExactSizeIterator for Events<'_> {}

/// The events a log holds in a stretch of ids, sealed ones decoded a segment at a time.
#[derive(Clone)]
pub struct Held<'a> {
    base: Option<Box<Held<'a>>>,
    segments: std::slice::Iter<'a, SealedSegment>,
    opened: std::vec::IntoIter<ChronicleEvent>,
    start: usize,
    end: usize,
    resident: Events<'a>,
    remaining: usize,
}
fn segment_offsets(segment: &SealedSegment, start: usize, end: usize) -> (usize, usize) {
    (start.max(segment.first) - segment.first, end.min(segment.end()) - segment.first)
}
impl<'a> Iterator for Held<'a> {
    type Item = Cow<'a, ChronicleEvent>;
    fn next(&mut self) -> Option<Cow<'a, ChronicleEvent>> {
        let next = loop {
            if let Some(event) = self.base.as_mut().and_then(|base| base.next()) { break Some(event); }
            if let Some(event) = self.opened.next() { break Some(Cow::Owned(event)); }
            let Some(segment) = self.segments.next() else { break self.resident.next().map(Cow::Borrowed) };
            let (from, to) = segment_offsets(segment, self.start, self.end);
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
                Past::Shared(_) => panic!("a company's copy changes only the events it recorded, not event {index}"),
                _ => { let at = self.kept.binary_search_by_key(&index, |event| event.id.index()).unwrap_or_else(|_| panic!("event {index} was sealed out of the chronicle's resident events")); &mut self.kept[at] }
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

    fn compare_positional(log: &ChronicleLog) {
        let expected: Vec<_> = log.held(..).map(Cow::into_owned).collect();
        let mut view = log.positional_view();
        assert_eq!(view.len(), expected.len());
        assert_eq!(view.is_empty(), expected.is_empty());
        for index in (0..=expected.len()).rev().chain(0..=expected.len()).chain([usize::MAX]) {
            assert_eq!(view.get(index), expected.get(index), "ordinal {index}");
        }
    }

    #[test]
    fn positional_view_matches_held_across_storage_and_partial_shared_boundaries() {
        compare_positional(&ChronicleLog::new());
        let whole: ChronicleLog = vec![event(9, 0), event(1, 1), event(1, 0), event(0, 1)].into();
        compare_positional(&whole);

        let events: Vec<_> = (0..u32::try_from(CHUNK_EVENTS + 2).unwrap()).map(|id| event(id, 0)).collect();
        let frozen = ChronicleLog::frozen(events.chunks(CHUNK_EVENTS).map(<[ChronicleEvent]>::to_vec));
        let mut view = frozen.positional_view();
        let expected: Vec<_> = frozen.held(..).map(Cow::into_owned).collect();
        assert_eq!(view.len(), expected.len());
        for index in [CHUNK_EVENTS + 1, 0, CHUNK_EVENTS - 1, CHUNK_EVENTS, CHUNK_EVENTS + 2] {
            assert_eq!(view.get(index), expected.get(index));
        }
        for (index, event) in expected.iter().enumerate() { assert_eq!(view.get(index), Some(event)); }
        let partial = ChronicleLog { first_recent: CHUNK_EVENTS - 2, past: Past::Shared(Arc::new(frozen)), recent: vec![event(3, 1)], ..ChronicleLog::default() };
        let expected: Vec<_> = partial.held(..).map(Cow::into_owned).collect();
        let mut view = partial.positional_view();
        assert_eq!(view.len(), expected.len());
        for index in [0, CHUNK_EVENTS - 3, CHUNK_EVENTS - 2, CHUNK_EVENTS - 1] { assert_eq!(view.get(index), expected.get(index)); }

        let mut sealed = log(12);
        sealed.seal(4, |event| event.id == EventId(1));
        sealed.seal(9, |_| false);
        sealed.kept[0].id = EventId(8);
        sealed.kept[0].value = 999;
        let snapshot = postcard::to_allocvec(&sealed).unwrap();
        compare_positional(&sealed);
        assert_ne!(sealed.reader().get(8), sealed.positional_view().get(8));
        assert_eq!(postcard::to_allocvec(&sealed).unwrap(), snapshot);
        let shared = ChronicleLog { first_recent: 6, past: Past::Shared(Arc::new(sealed)), recent: vec![event(44, 0), event(44, 1)], ..ChronicleLog::default() };
        let nested = ChronicleLog { first_recent: 7, past: Past::Shared(Arc::new(shared)), recent: vec![event(2, 0)], ..ChronicleLog::default() };
        compare_positional(&nested);
    }

    #[test]
    fn unsealed_view_matches_literal_unseal_for_nested_shared_and_gaps() {
        let mut sealed = log(12);
        sealed.seal(4, |event| event.id == EventId(1));
        sealed.seal(9, |_| false);
        sealed.kept[0].value = 999;
        let shared = ChronicleLog { first_recent: 6, past: Past::Shared(Arc::new(sealed.clone())), recent: vec![event(44, 0), event(44, 1)], ..ChronicleLog::default() };
        let nested = ChronicleLog { first_recent: 7, past: Past::Shared(Arc::new(shared.clone())), recent: vec![event(2, 0)], ..ChronicleLog::default() };
        for (log, reconstructs) in [(sealed, true), (shared, false), (nested, false), (log(4), false)] {
            let mut literal = log.clone();
            literal.unseal();
            let expected: Vec<_> = literal.iter().cloned().collect();
            let mut view = match log.unsealed_view() {
                UnsealedChronicleView::Reconstructed(view) => { assert!(reconstructs); view }
                UnsealedChronicleView::Resident(view) => { assert!(!reconstructs); view }
            };
            assert_eq!(view.len(), expected.len());
            for at in (0..=expected.len()).rev() { assert_eq!(view.get(at), expected.get(at)); }
        }
    }

    #[test]
    fn positional_view_matches_held_with_gaps_and_malformed_event_ids() {
        let segments = vec![
            SealedSegment::seal(&[event(0, 0), event(7, 1), event(7, 0)]),
            SealedSegment::seal(&[event(5, 0), event(2, 1), event(1, 0)]),
        ];
        let log = ChronicleLog { first_recent: 9, past: Past::Sealed(segments), recent: vec![event(0, 1)], ..ChronicleLog::default() };
        compare_positional(&log);
        let shared = ChronicleLog { first_recent: 7, past: Past::Shared(Arc::new(log)), recent: vec![event(99, 0)], ..ChronicleLog::default() };
        compare_positional(&shared);
        let missing = ChronicleLog { first_recent: 9, past: Past::Sealed(Vec::new()), recent: vec![event(40, 0)], ..ChronicleLog::default() };
        compare_positional(&missing);
    }

    #[test]
    fn positional_view_opens_every_selected_segment_in_held_order_and_evicts() {
        let mut log = log(10);
        log.seal(3, |_| false);
        log.seal(7, |_| false);
        let mut view = log.positional_view();
        assert!(view.opened.is_none());
        assert_eq!(view.get(0), Some(&event(0, 0)));
        assert_eq!(view.opened.as_ref().unwrap().1.len(), 3);
        assert_eq!(view.get(5), Some(&event(5, 1)));
        assert_eq!(view.opened.as_ref().unwrap().1.len(), 4);
        assert_eq!(view.get(0), Some(&event(0, 0)));
        assert_eq!(view.opened.as_ref().unwrap().1.len(), 3);
        let expected: Vec<_> = log.held(..).map(Cow::into_owned).collect();
        let mut random = 17usize;
        for _ in 0..100 {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let index = random % (expected.len() + 1);
            assert_eq!(view.get(index), expected.get(index));
        }

        let Past::Sealed(segments) = &mut log.past else { unreachable!() };
        segments[0].compressed = Arc::from(&b"bad"[..]);
        segments[1].events += 1;
        let panic_text = |failure: Box<dyn std::any::Any + Send>| failure.downcast_ref::<String>().cloned().or_else(|| failure.downcast_ref::<&str>().map(|text| (*text).to_owned())).unwrap();
        let held = std::panic::catch_unwind(|| log.held(..).map(Cow::into_owned).collect::<Vec<_>>()).unwrap_err();
        let view = std::panic::catch_unwind(|| { let _ = log.positional_view(); }).unwrap_err();
        let unsealed_view = std::panic::catch_unwind(|| { let _ = log.unsealed_view(); }).unwrap_err();
        let literal = std::panic::catch_unwind(|| { let mut literal = log.clone(); literal.unseal(); }).unwrap_err();
        let expected = panic_text(held);
        assert_eq!(expected, panic_text(view));
        assert_eq!(expected, panic_text(unsealed_view));
        assert_eq!(expected, panic_text(literal));
        let Past::Sealed(segments) = &mut log.past else { unreachable!() };
        segments[0] = SealedSegment::seal(&[event(0, 0), event(1, 1), event(2, 0)]);
        let held = std::panic::catch_unwind(|| log.held(..).map(Cow::into_owned).collect::<Vec<_>>()).unwrap_err();
        let view = std::panic::catch_unwind(|| { let _ = log.positional_view(); }).unwrap_err();
        let unsealed_view = std::panic::catch_unwind(|| { let _ = log.unsealed_view(); }).unwrap_err();
        let literal = std::panic::catch_unwind(|| { let mut literal = log.clone(); literal.unseal(); }).unwrap_err();
        let expected = panic_text(held);
        assert_eq!(expected, panic_text(view));
        assert_eq!(expected, panic_text(unsealed_view));
        assert_eq!(expected, panic_text(literal));
        let partial = ChronicleLog { first_recent: 3, past: Past::Shared(Arc::new(log)), recent: Vec::new(), ..ChronicleLog::default() };
        compare_positional(&partial);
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
        let segment = SealedSegment::seal(&[event(0, 0), event(1, 1)]);
        let raw = zstd::stream::decode_all(&*segment.compressed).unwrap();
        let sizeless = zstd::stream::encode_all(raw.as_slice(), SEALED_COMPRESSION_LEVEL).unwrap();
        assert_eq!(zstd::decompressed_size(&sizeless), None);
        assert_eq!(zstd::stream::decode_all(sizeless.as_slice()).unwrap(), raw);
        let open = |compressed: Vec<u8>| SealedSegment { compressed: compressed.into(), ..segment.clone() }.open();
        assert!(std::panic::catch_unwind(|| open(sizeless)).is_err());

        for end in 1..segment.compressed.len() {
            let truncated = &segment.compressed[..end];
            assert!(zstd::stream::decode_all(truncated).is_err(), "truncation at {end}");
            assert!(std::panic::catch_unwind(|| open(truncated.to_vec())).is_err(), "truncation at {end}");
        }
        let mut corrupt = segment.compressed.to_vec();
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
    fn reader_matches_held_for_whole_frozen_and_recursively_shared_logs() {
        let whole = log(u32::try_from(CHUNK_EVENTS + 3).unwrap());
        let events: Vec<_> = whole.iter().cloned().collect();
        let frozen = ChronicleLog::frozen(events.chunks(CHUNK_EVENTS).map(<[ChronicleEvent]>::to_vec));
        let indices = [0, CHUNK_EVENTS - 1, CHUNK_EVENTS, CHUNK_EVENTS + 2, CHUNK_EVENTS + 3, usize::MAX];
        compare_reader(&whole, &indices);
        compare_reader(&frozen, &indices);

        let mut base = log(10);
        base.seal(4, |event| event.id == EventId(1));
        base.seal(7, |_| false);
        let mut shared = base.copy();
        shared.push(event(10, 0));
        let nested = ChronicleLog { first_recent: shared.len(), past: Past::Shared(Arc::new(shared)), recent: vec![event(11, 1)], ..ChronicleLog::default() };
        compare_reader(&nested, &[0, 3, 4, 6, 7, 1, 9, 10, 11, 12, usize::MAX, 2]);
    }

    #[test]
    fn a_company_copy_reads_its_base_and_records_after_it() {
        let whole = log(14);
        for sealed in [false, true] {
            let mut world = log(10);
            if sealed { world.seal(4, |event| event.id == EventId(1)); }
            let before = world.detached();
            let mut copy = world.copy();
            let mut other = world.copy();
            copy.push(event(10, 0));
            copy.push(event(11, 1));
            other.push(event(10, 1));
            assert_eq!((copy.len(), other.len(), world.len()), (12, 11, 10));
            assert_eq!(copy.is_sealed(), sealed);
            assert_eq!(copy.recorded().iter().map(|event| event.id.0).collect::<Vec<_>>(), [10, 11]);
            assert_eq!(copy.get(11), whole.get(11));
            assert_eq!(copy.get(7), whole.get(7));
            assert_eq!(copy.last(), whole.get(11));
            assert_eq!(other.last().map(|event| event.kind), Some(ChronicleKindId(1)));
            assert!(copy.resident_from(6).eq(whole.range(6..12)));
            assert!(copy.range(5..11).eq(whole.range(5..11)) && copy.range(5..11).rev().eq(whole.range(5..11).rev()));
            assert_eq!(copy.partition_point(|event| event.id.0 < 11), 11);
            assert_eq!(copy.partition_point(|event| event.id.0 < 6), 6);
            assert!(copy.held(..).map(|event| event.id.0).eq(0..12));
            assert_eq!(postcard::to_allocvec(&copy).unwrap(), postcard::to_allocvec(&whole.prefix(12)).unwrap());
            assert_eq!(copy.detached().held(..).map(Cow::into_owned).collect::<Vec<_>>(), whole.held(..12).map(Cow::into_owned).collect::<Vec<_>>());
            assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { other.pop(); other.pop(); })).is_err(), "a copy changes only what it recorded");
            drop((copy, other));
            world.settle();
            assert_eq!(world, before, "a world whose copies are gone is the log it was");
        }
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
