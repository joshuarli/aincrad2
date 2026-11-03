use std::collections::{BTreeMap, BTreeSet};
use std::iter::Peekable;
use std::ops::RangeBounds;
use std::sync::Arc;

use a2_base::SimTime;
use serde::{Deserialize, Serialize};

use crate::state::EventKind;

/// When an event is due and the sequence number that orders events due at once.
pub type Due = (SimTime, u64);

/// The world's scheduled events in the order they fall due. The world owns them outright; a
/// company's copy reads the minute-start events from a base it shares with every other copy,
/// and keeps the events it schedules and the base events it drops as its own.
#[derive(Clone, Debug, Default)]
pub struct EventQueue { base: Option<Arc<BTreeMap<Due, EventKind>>>, dropped: BTreeSet<Due>, own: BTreeMap<Due, EventKind> }
impl PartialEq for EventQueue { fn eq(&self, other: &Self) -> bool { self.len() == other.len() && self.iter().eq(other.iter()) } }
impl Eq for EventQueue {}

impl EventQueue {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.base.as_ref().map_or(0, |base| base.len() - self.dropped.len()) + self.own.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn insert(&mut self, due: Due, event: EventKind) -> Option<EventKind> {
        assert!(self.base.as_ref().is_none_or(|base| !base.contains_key(&due) || self.dropped.contains(&due)), "a copy schedules nothing at a time its base already holds");
        self.own.insert(due, event)
    }
    pub fn get(&self, due: &Due) -> Option<&EventKind> {
        self.own.get(due).or_else(|| self.base.as_ref().filter(|_| !self.dropped.contains(due)).and_then(|base| base.get(due)))
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&Due, &mut EventKind) -> bool) {
        self.own.retain(&mut keep);
        if let Some(base) = &self.base {
            for (due, event) in base.iter() {
                if !self.dropped.contains(due) && !keep(due, &mut event.clone()) { self.dropped.insert(*due); }
            }
        }
    }
    pub fn iter(&self) -> Events<'_, std::collections::btree_map::Iter<'_, Due, EventKind>> {
        Events {base: self.base.as_deref().map(|base| base.iter().peekable()), dropped: &self.dropped, own: self.own.iter().peekable()}
    }
    pub fn range(&self, dues: impl RangeBounds<Due> + Clone) -> Events<'_, std::collections::btree_map::Range<'_, Due, EventKind>> {
        Events {base: self.base.as_deref().map(|base| base.range(dues.clone()).peekable()), dropped: &self.dropped, own: self.own.range(dues).peekable()}
    }
    pub fn keys(&self) -> impl Iterator<Item = &Due> { self.iter().map(|(due, _)| due) }
    pub fn values(&self) -> impl Iterator<Item = &EventKind> { self.iter().map(|(_, event)| event) }
    pub fn first_key_value(&self) -> Option<(&Due, &EventKind)> { self.iter().next() }
    pub fn pop_first(&mut self) -> Option<(Due, EventKind)> {
        let Some(base) = &self.base else { return self.own.pop_first() };
        let (due, from_base) = match self.iter().next() { Some((due, _)) => (*due, !self.own.contains_key(due)), None => return None };
        if from_base { self.dropped.insert(due); return Some((due, base[&due].clone())); }
        self.own.remove(&due).map(|event| (due, event))
    }
    pub fn clear(&mut self) {
        assert!(self.base.is_none(), "a company's copy cannot clear the events it shares");
        self.own.clear();
    }
    /// A company's copy: it shares every scheduled event with this queue and every other copy.
    /// This queue reads the same base until `settle`.
    pub fn copy(&mut self) -> Self {
        if self.base.is_none() { self.base = Some(Arc::new(std::mem::take(&mut self.own))); }
        assert!(self.own.is_empty() && self.dropped.is_empty(), "a queue changes nothing of its own while it has copies");
        Self {base: self.base.clone(), dropped: BTreeSet::new(), own: BTreeMap::new()}
    }
    /// The bytes the queue's trees may hold, by the bound `memory` puts on a tree.
    pub fn backing(&self) -> u64 {
        crate::memory::tree_backing(&self.own) + self.base.as_deref().map_or(0, |base| crate::memory::tree_backing(base) + crate::memory::tree_set_backing(&self.dropped))
    }
    /// The events a copy scheduled, and the base events it dropped.
    pub fn changes(&self) -> (&BTreeMap<Due, EventKind>, &BTreeSet<Due>) { (&self.own, &self.dropped) }
    /// Owns its events again once every copy is gone, with what it scheduled and dropped itself.
    pub fn settle(&mut self) {
        let Some(base) = self.base.take() else { return };
        let mut events = Arc::try_unwrap(base).unwrap_or_else(|_| panic!("a queue settles only after its copies are gone"));
        for due in std::mem::take(&mut self.dropped) { events.remove(&due); }
        for (due, event) in std::mem::take(&mut self.own) { events.insert(due, event); }
        self.own = events;
    }
}

/// A queue's events in the order they fall due: its base's, less those dropped, merged with its own.
pub struct Events<'a, I: Iterator<Item = (&'a Due, &'a EventKind)>> {base: Option<Peekable<I>>, dropped: &'a BTreeSet<Due>, own: Peekable<I>}
impl<'a, I: Iterator<Item = (&'a Due, &'a EventKind)>> Iterator for Events<'a, I> {
    type Item = (&'a Due, &'a EventKind);
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let Some(base) = &mut self.base else { return self.own.next() };
        while base.peek().is_some_and(|(due, _)| self.dropped.contains(due)) { base.next(); }
        match (base.peek(), self.own.peek()) {
            (Some((from_base, _)), Some((own, _))) => if from_base < own { base.next() } else { self.own.next() },
            (Some(_), None) => base.next(),
            (None, _) => self.own.next(),
        }
    }
}
impl<'a, I: DoubleEndedIterator<Item = (&'a Due, &'a EventKind)>> DoubleEndedIterator for Events<'a, I> {
    fn next_back(&mut self) -> Option<Self::Item> {
        assert!(self.base.is_none(), "a copy's events are read forward");
        self.own.next_back()
    }
}
impl Serialize for EventQueue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.len()))?;
        for (due, event) in self.iter() { map.serialize_entry(due, event)?; }
        map.end()
    }
}
impl<'de> Deserialize<'de> for EventQueue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { BTreeMap::deserialize(deserializer).map(|own| Self {base: None, dropped: BTreeSet::new(), own}) }
}
impl FromIterator<(Due, EventKind)> for EventQueue {
    fn from_iter<I: IntoIterator<Item = (Due, EventKind)>>(events: I) -> Self { Self {base: None, dropped: BTreeSet::new(), own: events.into_iter().collect()} }
}
impl<'a> IntoIterator for &'a EventQueue {
    type Item = (&'a Due, &'a EventKind);
    type IntoIter = Events<'a, std::collections::btree_map::Iter<'a, Due, EventKind>>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_base::ids::PlayerId;

    fn wake(player: u32) -> EventKind { EventKind::Wake {player: PlayerId(player), generation: 0} }
    fn at(minute: u32, seq: u64) -> Due { (SimTime(minute), seq) }

    #[test]
    fn a_copy_schedules_and_drops_over_the_events_it_shares() {
        let mut world: EventQueue = [(at(5, 1), wake(0)), (at(7, 2), wake(1)), (at(9, 3), wake(2))].into_iter().collect();
        let before = world.clone();
        let mut copy = world.copy();
        copy.insert(at(6, 4), wake(3));
        copy.insert(at(9, 5), wake(4));
        copy.retain(|_, event| !matches!(event, EventKind::Wake {player: PlayerId(1), ..}));
        let dues = |queue: &EventQueue| queue.keys().copied().collect::<Vec<_>>();
        assert_eq!(dues(&copy), [at(5, 1), at(6, 4), at(9, 3), at(9, 5)]);
        assert_eq!(copy.len(), 4);
        assert_eq!(copy.get(&at(7, 2)), None);
        assert_eq!(copy.range(at(6, 0)..at(9, 4)).map(|(due, _)| *due).collect::<Vec<_>>(), [at(6, 4), at(9, 3)]);
        assert_eq!(copy.pop_first(), Some((at(5, 1), wake(0))));
        assert_eq!(copy.first_key_value(), Some((&at(6, 4), &wake(3))));
        assert_eq!(world, before, "a copy's changes stay in the copy");
        assert_eq!(postcard::to_allocvec(&copy).unwrap(), postcard::to_allocvec(&copy.iter().map(|(due, event)| (*due, event.clone())).collect::<BTreeMap<_, _>>()).unwrap());
        drop(copy);
        world.settle();
        assert_eq!(world, before);
        assert!(world.changes().1.is_empty());
    }
}
