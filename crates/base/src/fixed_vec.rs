//! Packed, bounded sequences whose elements live inside the owning value.
use std::fmt;
use std::ops::{Index, IndexMut, RangeFull};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde::de::{SeqAccess, Visitor};
use serde::ser::SerializeSeq;

/// The first `len` slots are occupied and every remaining slot is empty. Capacity
/// violations fail immediately; serialization contains the same sequence as a `Vec`.
#[derive(Clone, PartialEq, Eq)]
pub struct FixedVec<T, const N: usize> {
    slots: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> FixedVec<T, N> {
    pub fn new() -> Self { Self { slots: std::array::from_fn(|_| None), len: 0 } }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub const fn capacity(&self) -> usize { N }
    pub fn get(&self, index: usize) -> Option<&T> { self.slots.get(index).and_then(Option::as_ref) }
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> { self.slots.get_mut(index).and_then(Option::as_mut) }
    pub fn last(&self) -> Option<&T> { self.len.checked_sub(1).and_then(|index| self.get(index)) }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item=&T> + ExactSizeIterator + Clone { self.slots[..self.len].iter().map(|slot| slot.as_ref().expect("packed fixed vector")) }
    pub fn iter_mut(&mut self) -> impl DoubleEndedIterator<Item=&mut T> + ExactSizeIterator { self.slots[..self.len].iter_mut().map(|slot| slot.as_mut().expect("packed fixed vector")) }
    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        if self.len == N { return Err(value); }
        self.slots[self.len] = Some(value); self.len += 1; Ok(())
    }
    pub fn push(&mut self, value: T) { assert!(self.try_push(value).is_ok(), "fixed vector capacity exceeded"); }
    pub fn pop(&mut self) -> Option<T> {
        self.len = self.len.checked_sub(1)?; self.slots[self.len].take()
    }
    pub fn clear(&mut self) { self.truncate(0); }
    fn truncate(&mut self, len: usize) { while self.len > len { self.pop(); } }
    pub fn insert(&mut self, index: usize, value: T) {
        assert!(index <= self.len, "fixed vector insertion index out of bounds");
        assert!(self.len < N, "fixed vector capacity exceeded");
        for slot in (index..self.len).rev() { self.slots[slot+1] = self.slots[slot].take(); }
        self.slots[index] = Some(value); self.len += 1;
    }
    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "fixed vector removal index out of bounds");
        let value = self.slots[index].take().expect("packed fixed vector");
        for slot in index+1..self.len { self.slots[slot-1] = self.slots[slot].take(); }
        self.len -= 1; value
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        let mut index = 0;
        while index < self.len { if keep(&self[index]) { index += 1; } else { self.remove(index); } }
    }
    /// Move every element out while immediately restoring an empty packed sequence.
    pub fn drain(&mut self, _: RangeFull) -> impl DoubleEndedIterator<Item=T> + ExactSizeIterator {
        std::mem::take(self).into_iter()
    }
}
impl<T, const N: usize> Default for FixedVec<T,N> { fn default() -> Self { Self::new() } }
impl<T:fmt::Debug, const N: usize> fmt::Debug for FixedVec<T,N> { fn fmt(&self, f:&mut fmt::Formatter<'_>)->fmt::Result { f.debug_list().entries(self.iter()).finish() } }
impl<T, const N: usize> Index<usize> for FixedVec<T,N> { type Output=T; fn index(&self,index:usize)->&T { self.get(index).expect("fixed vector index out of bounds") } }
impl<T, const N: usize> IndexMut<usize> for FixedVec<T,N> { fn index_mut(&mut self,index:usize)->&mut T { self.get_mut(index).expect("fixed vector index out of bounds") } }
impl<T, const N: usize> Extend<T> for FixedVec<T,N> { fn extend<I:IntoIterator<Item=T>>(&mut self,items:I) { for item in items { self.push(item); } } }
impl<T, const N: usize> FromIterator<T> for FixedVec<T,N> { fn from_iter<I:IntoIterator<Item=T>>(items:I)->Self { let mut value=Self::new();value.extend(items);value } }
impl<T, const N: usize, const M:usize> From<[T;M]> for FixedVec<T,N> { fn from(items:[T;M])->Self { items.into_iter().collect() } }
impl<T, const N: usize> TryFrom<Vec<T>> for FixedVec<T,N> {
    type Error=Vec<T>;
    fn try_from(items:Vec<T>)->Result<Self,Self::Error> { if items.len()>N { Err(items) } else { Ok(items.into_iter().collect()) } }
}
impl<T, const N: usize> IntoIterator for FixedVec<T,N> {
    type Item=T;
    type IntoIter=std::iter::Map<std::iter::Take<std::array::IntoIter<Option<T>,N>>,fn(Option<T>)->T>;
    fn into_iter(self)->Self::IntoIter { self.slots.into_iter().take(self.len).map(|slot|slot.expect("packed fixed vector")) }
}
impl<'a,T,const N:usize> IntoIterator for &'a FixedVec<T,N> {
    type Item=&'a T;
    type IntoIter=std::iter::Map<std::slice::Iter<'a,Option<T>>,fn(&'a Option<T>)->&'a T>;
    fn into_iter(self)->Self::IntoIter { self.slots[..self.len].iter().map(|slot|slot.as_ref().expect("packed fixed vector")) }
}
impl<'a,T,const N:usize> IntoIterator for &'a mut FixedVec<T,N> {
    type Item=&'a mut T;
    type IntoIter=std::iter::Map<std::slice::IterMut<'a,Option<T>>,fn(&'a mut Option<T>)->&'a mut T>;
    fn into_iter(self)->Self::IntoIter { self.slots[..self.len].iter_mut().map(|slot|slot.as_mut().expect("packed fixed vector")) }
}
impl<T:Serialize,const N:usize> Serialize for FixedVec<T,N> {
    fn serialize<S:Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {
        let mut sequence=serializer.serialize_seq(Some(self.len))?;
        for value in self { sequence.serialize_element(value)?; }
        sequence.end()
    }
}
impl<'de,T:Deserialize<'de>,const N:usize> Deserialize<'de> for FixedVec<T,N> {
    fn deserialize<D:Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
        struct Sequence<T,const N:usize>(std::marker::PhantomData<T>);
        impl<'de,T:Deserialize<'de>,const N:usize> Visitor<'de> for Sequence<T,N> {
            type Value=FixedVec<T,N>;
            fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result { write!(f,"a sequence with at most {N} elements") }
            fn visit_seq<A:SeqAccess<'de>>(self,mut sequence:A)->Result<Self::Value,A::Error> {
                if sequence.size_hint().is_some_and(|len|len>N) {
                    return Err(serde::de::Error::custom("fixed vector capacity exceeded"));
                }
                let mut value=FixedVec::new();
                while let Some(item)=sequence.next_element()? {
                    value.try_push(item).map_err(|_|serde::de::Error::custom("fixed vector capacity exceeded"))?;
                }
                Ok(value)
            }
        }
        deserializer.deserialize_seq(Sequence::<T,N>(std::marker::PhantomData))
    }
}

#[cfg(test)]
mod tests {
    use super::FixedVec;
    #[test]
    fn edits_and_drain_preserve_order_and_capacity() {
        let mut values:FixedVec<_,3>=[1,3].into();values.insert(1,2);
        assert_eq!(values.try_push(4),Err(4));assert_eq!(values.remove(1),2);
        values.push(4);values.retain(|value|*value!=3);
        assert_eq!(values.iter().copied().collect::<Vec<_>>(),vec![1,4]);
        assert_eq!(values.drain(..).collect::<Vec<_>>(),vec![1,4]);assert!(values.is_empty());
        values.extend([5,6]);values.truncate(1);assert_eq!(values.pop(),Some(5));
        assert_eq!(FixedVec::<u8,0>::new().try_push(1),Err(1));
    }
    #[test]
    fn removed_and_remaining_values_drop_exactly_once() {
        struct Count(std::rc::Rc<std::cell::Cell<usize>>);
        impl Drop for Count {fn drop(&mut self){self.0.set(self.0.get()+1);}}
        let count=std::rc::Rc::new(std::cell::Cell::new(0));
        let mut values:FixedVec<_,3>=(0..3).map(|_|Count(count.clone())).collect();
        drop(values.remove(1));assert_eq!(count.get(),1);values.clear();assert_eq!(count.get(),3);
        values.extend((0..3).map(|_|Count(count.clone())));
        let mut drained=values.drain(..);drop(drained.next());assert_eq!(count.get(),4);
        drop(drained);assert_eq!(count.get(),6);assert!(values.is_empty());
        values.push(Count(count.clone()));drop(values);assert_eq!(count.get(),7);
    }
    #[test]
    fn an_oversized_vec_is_returned_intact() {
        assert_eq!(FixedVec::<_,2>::try_from(vec![1,2,3]),Err(vec![1,2,3]));
    }
    #[test]
    fn every_domain_capacity_accepts_its_boundary_without_losing_an_excess_value() {
        fn boundary<const N:usize>() {
            let items:Vec<_>=(0..N).collect();
            let mut values=FixedVec::<_,N>::try_from(items.clone()).unwrap();
            assert_eq!(values.iter().copied().collect::<Vec<_>>(),items);
            assert_eq!(values.try_push(N),Err(N));
            assert_eq!(values.iter().copied().collect::<Vec<_>>(),items);
            let excess:Vec<_>=(0..=N).collect();
            assert_eq!(FixedVec::<_,N>::try_from(excess.clone()),Err(excess));
        }
        boundary::<0>();boundary::<3>();boundary::<4>();boundary::<6>();boundary::<7>();
        boundary::<8>();boundary::<16>();boundary::<32>();boundary::<47>();
        boundary::<48>();boundary::<49>();boundary::<63>();boundary::<64>();
    }
    #[test]
    #[should_panic(expected="fixed vector capacity exceeded")]
    fn overflow_panics_instead_of_truncating() {let _:FixedVec<_,1>=[1,2].into();}
}

impl<T: crate::ids::HoldsIds, const N: usize> crate::ids::HoldsIds for FixedVec<T, N> {
    fn rewrite_ids<R: crate::ids::Rewrite>(&mut self, rewrite: &R) { self.slots.rewrite_ids(rewrite); }
}
