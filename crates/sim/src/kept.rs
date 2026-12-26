//! Answers worked out once and kept until what they were worked out from is no longer so.
use std::sync::{Mutex, MutexGuard};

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
    fn lock(&self) -> MutexGuard<'_, Option<(From, Answer)>> { self.0.lock().expect("a kept answer was being worked out when its asker panicked") }
}
impl<From, Answer> Default for Kept<From, Answer> { fn default() -> Self { Self(Mutex::new(None)) } }
impl<From, Answer> Clone for Kept<From, Answer> { fn clone(&self) -> Self { Self::default() } }
impl<From, Answer> PartialEq for Kept<From, Answer> { fn eq(&self, _other: &Self) -> bool { true } }
impl<From, Answer> Eq for Kept<From, Answer> {}
impl<From, Answer> std::fmt::Debug for Kept<From, Answer> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("Kept") } }

#[cfg(test)]
mod tests {
    use super::*;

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
