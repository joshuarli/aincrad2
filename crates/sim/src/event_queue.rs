use std::collections::{btree_map, BTreeMap};
use std::ops::RangeBounds;

use a2_base::SimTime;
use serde::{Deserialize, Serialize};

use crate::state::EventKind;

/// When an event is due and the sequence number that orders events due at once.
pub type Due = (SimTime, u64);

/// The world's scheduled events in the order they fall due.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventQueue(BTreeMap<Due, EventKind>);

impl EventQueue {
    pub fn new() -> Self { Self::default() }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn insert(&mut self, due: Due, event: EventKind) -> Option<EventKind> { self.0.insert(due, event) }
    pub fn get(&self, due: &Due) -> Option<&EventKind> { self.0.get(due) }
    pub fn retain(&mut self, keep: impl FnMut(&Due, &mut EventKind) -> bool) { self.0.retain(keep); }
    pub fn iter(&self) -> btree_map::Iter<'_, Due, EventKind> { self.0.iter() }
    pub fn range(&self, dues: impl RangeBounds<Due>) -> btree_map::Range<'_, Due, EventKind> { self.0.range(dues) }
    pub fn keys(&self) -> impl Iterator<Item = &Due> { self.0.keys() }
    pub fn values(&self) -> impl Iterator<Item = &EventKind> { self.0.values() }
    pub fn first_key_value(&self) -> Option<(&Due, &EventKind)> { self.0.first_key_value() }
    pub fn pop_first(&mut self) -> Option<(Due, EventKind)> { self.0.pop_first() }
    pub fn clear(&mut self) { self.0.clear(); }
    /// The bytes the queue's tree may hold, by the bound `memory` puts on a tree.
    pub fn backing(&self) -> u64 { crate::memory::tree_backing(&self.0) }
}
impl FromIterator<(Due, EventKind)> for EventQueue {
    fn from_iter<I: IntoIterator<Item = (Due, EventKind)>>(events: I) -> Self { Self(events.into_iter().collect()) }
}
impl<'a> IntoIterator for &'a EventQueue {
    type Item = (&'a Due, &'a EventKind);
    type IntoIter = btree_map::Iter<'a, Due, EventKind>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}
