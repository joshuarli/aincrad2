use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// Something the world keeps for each person, by id. The world owns the entries outright; a
/// company's copy of the world instead reads the minute-start entries it shares with every
/// other copy, and keeps its own copy of each entry it writes. With `allocation-audit` a
/// barrier plan learns where the simulation reaches outside the company it is running.
#[derive(Clone, Debug)]
pub struct ByPerson<T>(Table<T>);
#[derive(Clone, Debug)]
enum Table<T> {
    Owned(Vec<T>),
    Copied {shared: Arc<Vec<T>>, written: Vec<(usize, T)>},
}
impl<T> Default for ByPerson<T> { fn default() -> Self { Self(Table::Owned(Vec::new())) } }
impl<T: PartialEq> PartialEq for ByPerson<T> { fn eq(&self, other: &Self) -> bool { self.len() == other.len() && self.iter().eq(other.iter()) } }
impl<T: Eq> Eq for ByPerson<T> {}
impl<T> ByPerson<T> {
    pub fn len(&self) -> usize { match &self.0 { Table::Owned(entries) => entries.len(), Table::Copied {shared, ..} => shared.len() } }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    #[inline]
    pub fn get(&self, index: usize) -> Option<&T> {
        match &self.0 {
            Table::Owned(entries) => entries.get(index),
            Table::Copied {shared, written} => written.iter().find(|(at, _)| *at == index).map(|(_, entry)| entry).or_else(|| shared.get(index)),
        }
    }
    pub fn first(&self) -> Option<&T> { self.get(0) }
    pub fn last(&self) -> Option<&T> { self.len().checked_sub(1).and_then(|last| self.get(last)) }
    pub fn push(&mut self, entry: T) { self.owned("a person joins the world").push(entry); }
    pub fn pop(&mut self) -> Option<T> { self.owned("a person leaves the world").pop() }
    fn owned(&mut self, what: &str) -> &mut Vec<T> {
        match &mut self.0 { Table::Owned(entries) => entries, Table::Copied {..} => panic!("{what} only in the world itself, never in a company's copy") }
    }
    /// The bytes this table reserves for its entries, not counting what each entry holds.
    pub fn backing(&self) -> u64 {
        let bytes = match &self.0 {
            Table::Owned(entries) => entries.capacity() * size_of::<T>(),
            Table::Copied {shared, written} => shared.capacity() * size_of::<T>() + written.capacity() * size_of::<(usize, T)>(),
        };
        u64::try_from(bytes).expect("a table's backing fits u64")
    }
    /// The entries a copy wrote, by index, in the order it first wrote them.
    pub fn written(&self) -> &[(usize, T)] { match &self.0 { Table::Copied {written, ..} => written, Table::Owned(_) => &[] } }
    /// Takes the entries a company's copy wrote, leaving it with none. The barrier applies them
    /// to the table it was copied from, so an entry moves instead of being cloned again.
    pub fn take_written(&mut self) -> Vec<(usize, T)> { match &mut self.0 { Table::Copied {written, ..} => std::mem::take(written), Table::Owned(_) => Vec::new() } }
    /// Writes entries a company's copy made into this table, refusing an entry another company
    /// already wrote. The copy's entries are moved, not cloned.
    pub(crate) fn absorb(&mut self, written: Vec<(usize, T)>) -> Result<(),usize> {
        match &mut self.0 {
            Table::Copied {written: mine, ..} => {
                for (at, entry) in written {
                    if mine.iter().any(|(held, _)| *held == at) { return Err(at); }
                    mine.push((at, entry));
                }
            }
            Table::Owned(entries) => for (at, entry) in written {
                let Some(held) = entries.get_mut(at) else { return Err(at); };
                *held = entry;
            },
        }
        Ok(())
    }
    /// Whether this table already wrote an entry the other table wrote.
    pub(crate) fn conflicts(&self, other:&Self)->bool { other.written().iter().any(|(at,_)| self.written().iter().any(|(held,_)| held==at)) }
    /// The entries this table holds as its own: every entry of the world's table, and only
    /// those a copy wrote.
    pub fn own_mut(&mut self) -> impl Iterator<Item = &mut T> {
        let (owned, written) = match &mut self.0 { Table::Owned(entries) => (Some(entries), None), Table::Copied {written, ..} => (None, Some(written)) };
        owned.into_iter().flatten().chain(written.into_iter().flatten().map(|(_, entry)| entry))
    }
    #[cfg_attr(feature = "allocation-audit", track_caller)]
    pub fn iter(&self) -> Entries<'_, T> {
        #[cfg(feature = "allocation-audit")] crate::allocation::touch(u32::MAX, crate::allocation::Touch::Scan, std::panic::Location::caller());
        Entries {table: self, front: 0, back: self.len()}
    }
    #[cfg_attr(feature = "allocation-audit", track_caller)]
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        #[cfg(feature = "allocation-audit")] crate::allocation::touch(u32::MAX, crate::allocation::Touch::Scan, std::panic::Location::caller());
        self.owned("everyone is written").iter_mut()
    }
}
impl<T: Clone> ByPerson<T> {
    #[inline]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        match &mut self.0 {
            Table::Owned(entries) => entries.get_mut(index),
            Table::Copied {shared, written} => {
                let at = match written.iter().position(|(at, _)| *at == index) {
                    Some(at) => at,
                    None => { written.push((index, shared.get(index)?.clone())); written.len() - 1 }
                };
                Some(&mut written[at].1)
            }
        }
    }
    /// A company's copy of these entries: it shares every entry with this table and with every
    /// other copy until it writes them. The table itself becomes a copy over the same entries
    /// until `settle` takes them back.
    pub fn copy(&mut self) -> Self {
        if matches!(&self.0,Table::Copied {written,..} if !written.is_empty()) {
            self.0=Table::Owned(self.iter().cloned().collect());
        }
        if let Table::Owned(entries) = &mut self.0 { self.0 = Table::Copied {shared: Arc::new(std::mem::take(entries)), written: Vec::new()}; }
        match &self.0 { Table::Copied {shared, ..} => Self(Table::Copied {shared: Arc::clone(shared), written: Vec::new()}), Table::Owned(_) => unreachable!("the table was just shared") }
    }
    /// Owns the entries again once every copy is gone, with what this table wrote over them.
    pub fn settle(&mut self) {
        if matches!(&self.0, Table::Owned(_)) { return; }
        let Table::Copied {shared, written} = std::mem::replace(&mut self.0, Table::Owned(Vec::new())) else { return };
        let mut entries = Arc::try_unwrap(shared).unwrap_or_else(|_| panic!("a table settles only after its copies are gone"));
        for (at, entry) in written { entries[at] = entry; }
        self.0 = Table::Owned(entries);
    }
}
/// The entries of a table in order.
pub struct Entries<'a, T> {table: &'a ByPerson<T>, front: usize, back: usize}
impl<T> Clone for Entries<'_, T> { fn clone(&self) -> Self { Self {table: self.table, front: self.front, back: self.back} } }
impl<'a, T> Iterator for Entries<'a, T> {
    type Item = &'a T;
    #[inline]
    fn next(&mut self) -> Option<&'a T> {
        if self.front == self.back { return None; }
        self.front += 1;
        self.table.get(self.front - 1)
    }
    fn size_hint(&self) -> (usize, Option<usize>) { (self.back - self.front, Some(self.back - self.front)) }
    fn nth(&mut self, skip: usize) -> Option<&'a T> { self.front = self.front.saturating_add(skip).min(self.back); self.next() }
}
impl<T> DoubleEndedIterator for Entries<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back { return None; }
        self.back -= 1;
        self.table.get(self.back)
    }
}
impl<T> ExactSizeIterator for Entries<'_, T> {}
impl<T> std::iter::FusedIterator for Entries<'_, T> {}
impl<T> From<Vec<T>> for ByPerson<T> { fn from(entries: Vec<T>) -> Self { Self(Table::Owned(entries)) } }
impl<T> FromIterator<T> for ByPerson<T> { fn from_iter<I: IntoIterator<Item = T>>(entries: I) -> Self { Self(Table::Owned(entries.into_iter().collect())) } }
impl<T: Serialize> Serialize for ByPerson<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { serializer.collect_seq(self.iter()) }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for ByPerson<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { Vec::<T>::deserialize(deserializer).map(Self::from) }
}
impl<T> std::ops::Index<usize> for ByPerson<T> {
    type Output = T;
    #[cfg_attr(feature = "allocation-audit", track_caller)]
    #[inline]
    fn index(&self, index: usize) -> &T {
        #[cfg(feature = "allocation-audit")] crate::allocation::touch(u32::try_from(index).unwrap_or(u32::MAX), crate::allocation::Touch::Read, std::panic::Location::caller());
        match &self.0 {
            Table::Owned(entries) => &entries[index],
            Table::Copied {..} => self.get(index).unwrap_or_else(|| panic!("person {index} of {}", self.len())),
        }
    }
}
impl<T: Clone> std::ops::IndexMut<usize> for ByPerson<T> {
    #[cfg_attr(feature = "allocation-audit", track_caller)]
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut T {
        #[cfg(feature = "allocation-audit")] crate::allocation::touch(u32::try_from(index).unwrap_or(u32::MAX), crate::allocation::Touch::Write, std::panic::Location::caller());
        if let Table::Owned(entries) = &mut self.0 { return &mut entries[index]; }
        let len = self.len();
        self.get_mut(index).unwrap_or_else(|| panic!("person {index} of {len}"))
    }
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
impl<'a, T> IntoIterator for &'a ByPerson<T> { type Item = &'a T; type IntoIter = Entries<'a, T>; fn into_iter(self) -> Entries<'a, T> { Entries {table: self, front: 0, back: self.len()} } }
impl<'a, T> IntoIterator for &'a mut ByPerson<T> { type Item = &'a mut T; type IntoIter = std::slice::IterMut<'a, T>; fn into_iter(self) -> Self::IntoIter { self.owned("everyone is written").iter_mut() } }
impl<T: a2_base::ids::HoldsIds> a2_base::ids::HoldsIds for ByPerson<T> {
    fn rewrite_ids<R: a2_base::ids::Rewrite>(&mut self, rewrite: &R) { for entry in self.own_mut() { entry.rewrite_ids(rewrite); } }
}
