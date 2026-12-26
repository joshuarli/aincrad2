//! Answers worked out once and kept until what they were worked out from is no longer so.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// One answer beside what it rests on, for a question many people ask of the same state. Whoever asks looks first whether what it
/// rests on still holds, and only works it out again where it does not, so a kept answer is always the one that would be found now.
/// It is derived: snapshots leave it out, comparisons ignore it, and a clone or a restored world starts without it.
pub(crate) struct Kept<From, Answer>(Mutex<Option<(From, Answer)>>);

impl<From, Answer: Clone> Kept<From, Answer> {
    /// The kept answer while `holds` says that what it rests on is still so; otherwise the one `work_out` finds, which is kept.
    pub(crate) fn answer(&self, holds: impl FnOnce(&From) -> bool, work_out: impl FnOnce() -> (From, Answer)) -> Answer {
        let mut kept = self.lock();
        if let Some((from, answer)) = kept.as_ref() && holds(from) { return answer.clone(); }
        let (from, answer) = work_out();
        *kept = Some((from, answer.clone()));
        answer
    }
    /// Something about the kept answer, if there is one, whether or not what it rests on still holds.
    pub(crate) fn kept<T>(&self, about: impl FnOnce(&Answer) -> T) -> Option<T> { self.lock().as_ref().map(|(_, answer)| about(answer)) }
    fn lock(&self) -> MutexGuard<'_, Option<(From, Answer)>> { self.0.lock().expect("a kept answer was being worked out when its asker panicked") }
}
impl<From, Answer> Default for Kept<From, Answer> { fn default() -> Self { Self(Mutex::new(None)) } }
impl<From, Answer> Clone for Kept<From, Answer> { fn clone(&self) -> Self { Self::default() } }
impl<From, Answer> PartialEq for Kept<From, Answer> { fn eq(&self, _other: &Self) -> bool { true } }
impl<From, Answer> Eq for Kept<From, Answer> {}
impl<From, Answer> std::fmt::Debug for Kept<From, Answer> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("Kept") } }

/// A bounded number of answers by number, each found at once. When it is full, the next answer takes the place of one that has not been
/// asked for since the places were last gone round. What may be kept here, and until when, is for its keeper to say.
pub(crate) struct KeptFew<Answer> { held: Vec<(usize, bool, Arc<Answer>)>, places: BTreeMap<usize, usize>, hand: usize }

impl<Answer> Default for KeptFew<Answer> { fn default() -> Self { Self { held: Vec::new(), places: BTreeMap::new(), hand: 0 } } }
impl<Answer> KeptFew<Answer> {
    #[cfg(any(test,feature="memory-audit"))]
    pub(crate) fn len(&self) -> usize { self.held.len() }
    pub(crate) fn get(&mut self, key: usize) -> Option<Arc<Answer>> {
        let (_, asked, answer) = &mut self.held[*self.places.get(&key)?];
        *asked = true;
        Some(Arc::clone(answer))
    }
    /// Keeps the answer to `key`, letting another go where there are `most` already.
    pub(crate) fn keep(&mut self, key: usize, answer: Arc<Answer>, most: usize) {
        assert!(most > 0, "there is room for one answer at least");
        if let Some(&place) = self.places.get(&key) { self.held[place] = (key, true, answer); return; }
        if self.held.len() < most { self.places.insert(key, self.held.len()); self.held.push((key, true, answer)); return; }
        loop {
            self.hand = if self.hand + 1 < self.held.len() { self.hand + 1 } else { 0 };
            let (gone, asked, _) = &mut self.held[self.hand];
            if std::mem::take(asked) { continue; }
            self.places.remove(gone);
            self.places.insert(key, self.hand);
            self.held[self.hand] = (key, true, answer);
            return;
        }
    }
    pub(crate) fn forget(&mut self, key: usize) {
        let Some(place) = self.places.remove(&key) else { return; };
        self.held.swap_remove(place);
        if let Some((moved, ..)) = self.held.get(place) { self.places.insert(*moved, place); }
    }
    /// Its own allocations and, by `of`, those of every answer.
    pub(crate) fn backing(&self, of: impl Fn(&Answer) -> u64) -> u64 {
        let shared = u64::try_from(std::mem::size_of::<Answer>() + 2 * std::mem::size_of::<usize>()).expect("an answer's size fits");
        crate::memory::vec_backing(&self.held) + crate::memory::tree_backing(&self.places) + self.held.iter().map(|(_, _, answer)| shared + of(answer)).sum::<u64>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn few_answers_are_kept_and_the_one_nobody_asks_for_goes_first() {
        let mut few = KeptFew::<u32>::default();
        for key in 0..3 { few.keep(key, Arc::new(key as u32 * 10), 3); }
        few.keep(3, Arc::new(30), 3);
        assert_eq!(few.len(), 3, "no more than it may hold");
        let left: Vec<usize> = (0..4).filter(|key| few.get(*key).is_some()).collect();
        assert_eq!(left.len(), 3);
        assert!(left.contains(&3));
        // All were just asked for but the one let in now, so after one round that round's first goes; whoever is asked for again stays.
        few.keep(9, Arc::new(90), 3);
        few.get(3);
        few.keep(10, Arc::new(100), 3);
        assert_eq!(few.get(10).as_deref(), Some(&100));
        few.keep(10, Arc::new(101), 3);
        assert_eq!((few.get(10).as_deref(), few.len()), (Some(&101), 3), "a second answer takes the place of the first");
        few.forget(10);
        few.forget(77);
        assert!(few.get(10).is_none());
        for (key, place) in few.places.clone() { assert_eq!(few.held[place].0, key); }
        assert_eq!(few.places.len(), few.len());
    }

    #[test]
    fn an_answer_is_worked_out_again_only_when_what_it_rests_on_has_changed() {
        let kept = Kept::<u32, u32>::default();
        let worked = std::cell::Cell::new(0);
        let ask = |state: u32| kept.answer(|from| *from == state, || { worked.set(worked.get() + 1); (state, state * 2) });
        assert_eq!([ask(3), ask(3), ask(4), ask(3)], [6, 6, 8, 6]);
        assert_eq!(worked.get(), 3);
        assert_eq!(kept.clone().answer(|_| true, || (0, 9)), 9, "a clone starts without it");
    }
}
