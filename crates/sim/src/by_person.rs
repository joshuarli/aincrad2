use std::ops::{Deref,DerefMut};
use serde::{Deserialize,Serialize};
use crate::copy_table::CopyTable;
pub use crate::copy_table::Entries;

/// A person-indexed table. Allocation auditing records reads, writes and scans of people.
#[derive(Clone,Debug)]
pub struct ByPerson<T>(CopyTable<T>);
impl<T> Default for ByPerson<T> {fn default()->Self {Self(CopyTable::default())}}
impl<T:PartialEq> PartialEq for ByPerson<T> {fn eq(&self,other:&Self)->bool {self.len()==other.len()&&self.iter().eq(other.iter())}}
impl<T:Eq> Eq for ByPerson<T> {}
impl<T> Deref for ByPerson<T> {type Target=CopyTable<T>;fn deref(&self)->&Self::Target {&self.0}}
impl<T> DerefMut for ByPerson<T> {fn deref_mut(&mut self)->&mut Self::Target {&mut self.0}}
impl<T> ByPerson<T> {
    #[cfg_attr(feature="allocation-audit",track_caller)]
    pub fn iter(&self)->Entries<'_,T> {
        #[cfg(feature="allocation-audit")] crate::allocation::touch(u32::MAX,crate::allocation::Touch::Scan,std::panic::Location::caller());
        self.0.iter()
    }
    #[cfg_attr(feature="allocation-audit",track_caller)]
    pub fn iter_mut(&mut self)->std::slice::IterMut<'_,T> {
        #[cfg(feature="allocation-audit")] crate::allocation::touch(u32::MAX,crate::allocation::Touch::Scan,std::panic::Location::caller());
        self.0.iter_mut()
    }
}
impl<T:Clone> ByPerson<T> {pub fn copy(&mut self)->Self {Self(self.0.copy())}}
impl<T> From<Vec<T>> for ByPerson<T> {fn from(entries:Vec<T>)->Self {Self(entries.into())}}
impl<T> FromIterator<T> for ByPerson<T> {fn from_iter<I:IntoIterator<Item=T>>(entries:I)->Self {Self(CopyTable::from_iter(entries))}}
impl<T:Serialize> Serialize for ByPerson<T> {
    fn serialize<S:serde::Serializer>(&self,serializer:S)->Result<S::Ok,S::Error> {serializer.collect_seq(self.iter())}
}
impl<'de,T:Deserialize<'de>> Deserialize<'de> for ByPerson<T> {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {Vec::<T>::deserialize(deserializer).map(Self::from)}
}
impl<T> std::ops::Index<usize> for ByPerson<T> {
    type Output=T;
    #[cfg_attr(feature="allocation-audit",track_caller)]
    #[inline]
    fn index(&self,index:usize)->&T {
        #[cfg(feature="allocation-audit")] crate::allocation::touch(u32::try_from(index).unwrap_or(u32::MAX),crate::allocation::Touch::Read,std::panic::Location::caller());
        &self.0[index]
    }
}
impl<T:Clone> std::ops::IndexMut<usize> for ByPerson<T> {
    #[cfg_attr(feature="allocation-audit",track_caller)]
    #[inline]
    fn index_mut(&mut self,index:usize)->&mut T {
        #[cfg(feature="allocation-audit")] crate::allocation::touch(u32::try_from(index).unwrap_or(u32::MAX),crate::allocation::Touch::Write,std::panic::Location::caller());
        &mut self.0[index]
    }
}
impl<'a,T> IntoIterator for &'a ByPerson<T> {type Item=&'a T;type IntoIter=Entries<'a,T>;fn into_iter(self)->Self::IntoIter {self.0.iter()}}
impl<'a,T> IntoIterator for &'a mut ByPerson<T> {type Item=&'a mut T;type IntoIter=std::slice::IterMut<'a,T>;fn into_iter(self)->Self::IntoIter {self.0.iter_mut()}}
impl<T:a2_base::ids::HoldsIds> a2_base::ids::HoldsIds for ByPerson<T> {
    fn rewrite_ids<R:a2_base::ids::Rewrite>(&mut self,rewrite:&R) {self.0.rewrite_ids(rewrite);}
}

#[cfg(test)]
mod tests {
    use super::ByPerson;

    #[test]
    fn a_later_copy_includes_writes_without_changing_earlier_copies() {
        let mut people=ByPerson::from(vec![10,20]);
        let earlier=people.copy();
        people[1]=30;
        let later=people.copy();
        assert_eq!(earlier[1],20);
        assert_eq!(later[1],30);
        assert_eq!(people[1],30);
        assert_eq!(postcard::to_allocvec(&later).unwrap(),postcard::to_allocvec(&vec![10,30]).unwrap());
    }

    #[test]
    fn settling_preserves_owned_entries_and_applies_copied_writes_once() {
        let mut people = ByPerson::from(vec![10, 20]);
        people.settle();
        assert_eq!(people.iter().copied().collect::<Vec<_>>(), vec![10, 20]);
        let copy = people.copy();
        people[1] = 30;
        drop(copy);
        people.settle();
        people.settle();
        assert_eq!(people.iter().copied().collect::<Vec<_>>(), vec![10, 30]);
    }
}
