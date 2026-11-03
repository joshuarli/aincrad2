use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// A part of the world that a company's copy shares with the world and with every other copy
/// until it writes it; the first write copies it.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Shared<T>(Arc<T>);
impl<T: std::fmt::Debug> std::fmt::Debug for Shared<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { self.0.fmt(formatter) }
}
impl<T> std::ops::Deref for Shared<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T { &self.0 }
}
impl<T: Clone> std::ops::DerefMut for Shared<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T { Arc::make_mut(&mut self.0) }
}
impl<T> From<T> for Shared<T> { fn from(value: T) -> Self { Self(Arc::new(value)) } }
impl<T> Shared<T> {
    /// Whether a copy and the world still read this part from one place.
    pub fn shares(&self, other: &Self) -> bool { Arc::ptr_eq(&self.0, &other.0) }
}
impl<T: Clone> Shared<T> {
    /// The part itself, copied only if a copy of the world still shares it.
    pub fn into_inner(self) -> T { Arc::unwrap_or_clone(self.0) }
}
impl<T: FromIterator<I>, I> FromIterator<I> for Shared<T> { fn from_iter<A: IntoIterator<Item = I>>(items: A) -> Self { Self::from(T::from_iter(items)) } }
impl<T: Clone + IntoIterator> IntoIterator for Shared<T> {
    type Item = T::Item;
    type IntoIter = T::IntoIter;
    fn into_iter(self) -> T::IntoIter { self.into_inner().into_iter() }
}
impl<T: Serialize> Serialize for Shared<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { self.0.serialize(serializer) }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Shared<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { T::deserialize(deserializer).map(Self::from) }
}
impl<'a, T> IntoIterator for &'a Shared<T> where &'a T: IntoIterator {
    type Item = <&'a T as IntoIterator>::Item;
    type IntoIter = <&'a T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter { (&*self.0).into_iter() }
}
impl<'a, T: Clone> IntoIterator for &'a mut Shared<T> where &'a mut T: IntoIterator {
    type Item = <&'a mut T as IntoIterator>::Item;
    type IntoIter = <&'a mut T as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter { Arc::make_mut(&mut self.0).into_iter() }
}
impl<T: a2_base::ids::HoldsIds + Clone> a2_base::ids::HoldsIds for Shared<T> {
    fn rewrite_ids<R: a2_base::ids::Rewrite>(&mut self, rewrite: &R) { Arc::make_mut(&mut self.0).rewrite_ids(rewrite); }
}

/// A table a company's copy shares row by row: the first write to a row copies that row and
/// the list of rows, never the other rows.
#[derive(Clone, PartialEq, Eq)]
pub struct Rows<T>(Shared<Vec<Shared<T>>>);
impl<T> Default for Rows<T> { fn default() -> Self { Self(Shared::from(Vec::new())) } }
impl<T: std::fmt::Debug> std::fmt::Debug for Rows<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_list().entries(self.iter()).finish() }
}
impl<T> Rows<T> {
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator + Clone { self.0.iter().map(|row| &**row) }
    pub fn get(&self, at: usize) -> Option<&T> { self.0.get(at).map(|row| &**row) }
    pub fn first(&self) -> Option<&T> { self.get(0) }
    pub fn last(&self) -> Option<&T> { self.0.last().map(|row| &**row) }
    pub fn binary_search_by_key<K: Ord>(&self, key: &K, mut of: impl FnMut(&T) -> K) -> Result<usize, usize> { self.0.binary_search_by_key(key, |row| of(row)) }
    /// Whether a copy and the world still read this part from one place.
    pub fn shares(&self, other: &Self) -> bool { self.0.shares(&other.0) }
    /// Whether this row and that row of another table are still one row that neither copy wrote.
    pub fn shares_row(&self, at: usize, other: &Self, other_at: usize) -> bool { self.0[at].shares(&other.0[other_at]) }
    pub(crate) fn spine_capacity(&self) -> usize { self.0.capacity() }
}
impl<T: Clone> Rows<T> {
    pub fn get_mut(&mut self, at: usize) -> Option<&mut T> { self.0.get_mut(at).map(|row| &mut **row) }
    pub fn last_mut(&mut self) -> Option<&mut T> { self.0.last_mut().map(|row| &mut **row) }
    pub fn push(&mut self, row: T) { self.0.push(Shared::from(row)); }
    pub fn insert(&mut self, at: usize, row: T) { self.0.insert(at, Shared::from(row)); }
    /// Puts a row a copy holds at this place without copying it.
    pub fn set_shared(&mut self, at: usize, row: Shared<T>) { self.0[at] = row; }
    pub fn insert_shared(&mut self, at: usize, row: Shared<T>) { self.0.insert(at, row); }
    pub fn row(&self, at: usize) -> &Shared<T> { &self.0[at] }
    pub fn remove(&mut self, at: usize) -> T { self.0.remove(at).into_inner() }
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) { self.0.retain(|row| keep(row)); }
    pub fn reserve_exact(&mut self, more: usize) { self.0.reserve_exact(more); }
    pub fn into_inner(self) -> Vec<T> { self.0.into_inner().into_iter().map(Shared::into_inner).collect() }
}
impl<T> std::ops::Index<usize> for Rows<T> {
    type Output = T;
    fn index(&self, at: usize) -> &T { &self.0[at] }
}
impl<T: Clone> std::ops::IndexMut<usize> for Rows<T> {
    fn index_mut(&mut self, at: usize) -> &mut T { &mut self.0[at] }
}
impl<T> From<Vec<T>> for Rows<T> { fn from(rows: Vec<T>) -> Self { Self(Shared::from(rows.into_iter().map(Shared::from).collect::<Vec<_>>())) } }
impl<T> FromIterator<T> for Rows<T> { fn from_iter<A: IntoIterator<Item = T>>(rows: A) -> Self { Self::from(rows.into_iter().collect::<Vec<_>>()) } }
impl<'a, T> IntoIterator for &'a Rows<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Map<std::slice::Iter<'a, Shared<T>>, fn(&'a Shared<T>) -> &'a T>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter().map(|row| &**row) }
}
impl<T: Serialize> Serialize for Rows<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { serializer.collect_seq(self.iter()) }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Rows<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { Vec::<T>::deserialize(deserializer).map(Self::from) }
}
impl<T: a2_base::ids::HoldsIds + Clone> a2_base::ids::HoldsIds for Rows<T> {
    fn rewrite_ids<R: a2_base::ids::Rewrite>(&mut self, rewrite: &R) { for row in self.0.iter_mut() { row.rewrite_ids(rewrite); } }
}
