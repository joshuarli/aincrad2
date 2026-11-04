//! Bounded native workers for independent jobs, with results in input order.

use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

thread_local! { static WORKING: Cell<bool> = const { Cell::new(false) }; }

fn worker_count() -> usize {
    static WORKERS: OnceLock<usize> = OnceLock::new();
    *WORKERS.get_or_init(|| match std::env::var("A2_WORKERS") {
        Ok(value) => value.parse::<usize>().ok().filter(|workers| *workers > 0)
            .expect("A2_WORKERS must be a positive integer"),
        Err(std::env::VarError::NotPresent) => std::thread::available_parallelism()
            .expect("native worker availability").get().min(4),
        Err(error) => panic!("A2_WORKERS: {error}"),
    })
}

fn while_working<R>(operation: impl FnOnce() -> R) -> R {
    WORKING.with(|working| {
        struct Reset<'a> { working: &'a Cell<bool>, previous: bool }
        impl Drop for Reset<'_> { fn drop(&mut self) { self.working.set(self.previous); } }
        let previous = working.replace(true);
        let _reset = Reset { working, previous };
        operation()
    })
}

/// Evaluate independent jobs against shared inputs. Dynamic assignment balances
/// uneven jobs; collecting in input order keeps callers' error and mutation order
/// stable. Nested calls run serially to keep the worker bound.
pub fn map<T: Sync, R: Send>(inputs: &[T], operation: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let workers = if WORKING.get() { 1 } else { worker_count() };
    map_with_workers(inputs, &operation, workers)
}

/// Evaluate jobs with an explicit positive worker budget. Nested work stays on the
/// current worker, and results retain input order just as they do under `map`.
pub fn map_with_workers<T: Sync, R: Send>(inputs: &[T], operation: &(impl Fn(&T) -> R + Sync), workers: usize) -> Vec<R> {
    assert!(workers > 0, "native worker budget must be positive");
    let workers = if WORKING.get() { 1 } else { workers };
    let completed = fold_with_workers(inputs, &Vec::new, &|completed: &mut Vec<_>, index, input| {
        completed.push((index, operation(input)));
    }, workers);
    let mut ordered: Vec<Option<R>> = (0..inputs.len()).map(|_| None).collect();
    for (index, result) in completed.into_iter().flatten() { ordered[index] = Some(result); }
    ordered.into_iter().map(|result| result.expect("every native job completed")).collect()
}

/// Evaluate jobs that each take their input by value, so a job owns what it works on
/// without copying it. Results retain input order just as they do under `map`.
pub fn map_owned_with_workers<T: Send, R: Send>(inputs: Vec<T>, operation: &(impl Fn(T) -> R + Sync), workers: usize) -> Vec<R> {
    let slots: Vec<std::sync::Mutex<Option<T>>> = inputs.into_iter().map(|input| std::sync::Mutex::new(Some(input))).collect();
    map_with_workers(&slots, &|slot| operation(slot.lock().expect("an input slot is never poisoned").take().expect("each input is taken once")), workers)
}

/// Workers that stay up across many batches of owned jobs, so a caller that maps a small
/// batch often does not start threads for each one. The caller works through each batch
/// beside them, and results keep input order just as they do under `map`.
pub struct Crew<'a, T, R> {board: &'a Board<T, R>, operation: &'a (dyn Fn(T) -> R + Sync)}
struct Board<T, R> {state: std::sync::Mutex<Batch<T, R>>, posted: std::sync::Condvar, finished: std::sync::Condvar}
struct Batch<T, R> {jobs: std::collections::VecDeque<(usize, T)>, results: Vec<(usize, std::thread::Result<R>)>, closed: bool}
impl<T, R> Board<T, R> {
    fn lock(&self) -> std::sync::MutexGuard<'_, Batch<T, R>> { self.state.lock().expect("a crew's board is never poisoned") }
    fn take(&self, wait: bool) -> Option<(usize, T)> {
        let mut batch = self.lock();
        loop {
            if let Some(job) = batch.jobs.pop_front() { return Some(job); }
            if batch.closed || !wait { return None; }
            batch = self.posted.wait(batch).expect("a crew's board is never poisoned");
        }
    }
    fn finish(&self, index: usize, result: std::thread::Result<R>) {
        self.lock().results.push((index, result));
        self.finished.notify_one();
    }
}
fn work_job<T, R>(board: &Board<T, R>, operation: &(dyn Fn(T) -> R + Sync), (index, input): (usize, T)) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| while_working(|| operation(input))));
    board.finish(index, result);
}

/// Runs `body` with a crew of `workers` that runs `operation` on owned inputs; the crew's
/// threads end when `body` returns. One worker means the caller runs every job itself.
pub fn with_crew<T: Send, R: Send, O>(workers: usize, operation: &(impl Fn(T) -> R + Sync), body: impl FnOnce(&Crew<'_, T, R>) -> O) -> O {
    assert!(workers > 0, "native worker budget must be positive");
    let workers = if WORKING.get() { 1 } else { workers };
    let board = Board {state: std::sync::Mutex::new(Batch {jobs: std::collections::VecDeque::new(), results: Vec::new(), closed: false}), posted: std::sync::Condvar::new(), finished: std::sync::Condvar::new()};
    struct Close<'a, T, R>(&'a Board<T, R>);
    impl<T, R> Drop for Close<'_, T, R> { fn drop(&mut self) { self.0.lock().closed = true; self.0.posted.notify_all(); } }
    std::thread::scope(|scope| {
        let board = &board;
        let _close = Close(board);
        for _ in 1..workers {
            scope.spawn(move || { while let Some(job) = board.take(true) { work_job(board, operation, job); } });
        }
        body(&Crew {board, operation})
    })
}
impl<T, R> Crew<'_, T, R> {
    /// Runs every input as one job and returns the results in input order.
    pub fn map(&self, inputs: Vec<T>) -> Vec<R> {
        let count = inputs.len();
        {
            let mut batch = self.board.lock();
            let idle = batch.jobs.is_empty() && batch.results.is_empty();
            if !idle { drop(batch); panic!("a crew runs one batch at a time"); }
            batch.jobs.extend(inputs.into_iter().enumerate());
        }
        self.board.posted.notify_all();
        while let Some(job) = self.board.take(false) { work_job(self.board, self.operation, job); }
        let mut batch = self.board.lock();
        while batch.results.len() < count { batch = self.board.finished.wait(batch).expect("a crew's board is never poisoned"); }
        let mut results = std::mem::take(&mut batch.results);
        drop(batch);
        results.sort_unstable_by_key(|(index, _)| *index);
        results.into_iter().map(|(_, result)| result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect()
    }
}

/// Accumulate independent counters on each worker without keeping every job's
/// result. Only use operations whose aggregate is unchanged by grouping and order,
/// such as integer counts; worker assignment depends on which jobs finish first.
pub fn fold<T: Sync, R: Send>(inputs: &[T], initial: impl Fn() -> R + Sync, operation: impl Fn(&mut R, &T) + Sync) -> Vec<R> {
    let workers = if WORKING.get() { 1 } else { worker_count() };
    fold_with_workers(inputs, &initial, &|accumulated, _, input| operation(accumulated, input), workers)
}

fn fold_with_workers<T: Sync, R: Send>(inputs: &[T], initial: &(impl Fn() -> R + Sync), operation: &(impl Fn(&mut R, usize, &T) + Sync), workers: usize) -> Vec<R> {
    let workers = workers.min(inputs.len());
    if workers <= 1 {
        return while_working(|| {
            let mut accumulated = initial();
            for (index, input) in inputs.iter().enumerate() { operation(&mut accumulated, index, input); }
            vec![accumulated]
        });
    }
    let next = AtomicUsize::new(0);
    let work = || while_working(|| {
        let mut accumulated = initial();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(input) = inputs.get(index) else { break; };
            operation(&mut accumulated, index, input);
        }
        accumulated
    });
    std::thread::scope(|scope| {
        let handles: Vec<_> = (1..workers).map(|_| scope.spawn(work)).collect();
        let mut completed = vec![work()];
        for handle in handles { completed.push(handle.join().expect("native worker panicked")); }
        completed
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uneven_jobs_complete_once_and_keep_input_order() {
        let inputs: Vec<_> = (0..127).collect();
        let visits: Vec<_> = inputs.iter().map(|_| AtomicUsize::new(0)).collect();
        let output = map_with_workers(&inputs, &|&index| {
            visits[index].fetch_add(1, Ordering::Relaxed);
            for _ in 0..(127 - index) { std::thread::yield_now(); }
            index * 3
        }, 4);
        assert_eq!(output, inputs.iter().map(|index| index * 3).collect::<Vec<_>>());
        assert!(visits.iter().all(|visits| visits.load(Ordering::Relaxed) == 1));
    }

    #[test]
    fn owned_jobs_take_each_input_once_and_keep_input_order() {
        let inputs: Vec<String> = (0..127).map(|index| index.to_string()).collect();
        let output = map_owned_with_workers(inputs.clone(), &|input: String| {
            std::thread::yield_now();
            input + "!"
        }, 4);
        assert_eq!(output, inputs.iter().map(|input| format!("{input}!")).collect::<Vec<_>>());
    }

    #[test]
    fn a_crew_runs_batch_after_batch_in_input_order() {
        let operation = |input: String| { std::thread::yield_now(); input + "!" };
        with_crew(4, &operation, |crew| {
            for size in [0, 1, 3, 127] {
                let inputs: Vec<String> = (0..size).map(|index| index.to_string()).collect();
                assert_eq!(crew.map(inputs.clone()), inputs.iter().map(|input| format!("{input}!")).collect::<Vec<_>>());
            }
        });
    }

    #[test]
    fn a_job_that_panics_panics_its_caller_once_the_batch_is_done() {
        let finished = AtomicUsize::new(0);
        let operation = |input: usize| { assert_ne!(input, 5, "job five fails"); finished.fetch_add(1, Ordering::Relaxed); };
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| with_crew(4, &operation, |crew| crew.map((0..64).collect()))));
        assert!(caught.is_err());
        assert_eq!(finished.load(Ordering::Relaxed), 63);
    }

    #[test]
    fn nested_jobs_reuse_the_current_worker() {
        map_with_workers(&[1, 2, 3, 4], &|&value| {
            let thread = std::thread::current().id();
            assert_eq!(map(&[value, value + 1], |_| std::thread::current().id()), vec![thread; 2]);
            assert_eq!(map_with_workers(&[value; 128], &|_| {
                std::thread::yield_now();
                std::thread::current().id()
            }, 4), vec![thread; 128]);
        }, 4);
    }

    #[test]
    fn single_input_and_serial_outer_jobs_keep_nested_work_serial() {
        let nested = |_: &u32| {
            let thread = std::thread::current().id();
            assert!(WORKING.get());
            assert_eq!(map(&[1, 2, 3, 4], |_| std::thread::current().id()), vec![thread; 4]);
            assert!(WORKING.get());
        };
        map(&[1], nested);
        map_with_workers(&[1, 2], &nested, 1);
        fold(&[1], || (), |_, input| nested(input));
        assert!(!WORKING.get());
    }

    #[test]
    fn a_serial_panic_restores_the_previous_worker_marker() {
        for previous in [false, true] {
            WORKING.set(previous);
            assert!(std::panic::catch_unwind(|| map_with_workers(&[1], &|_| panic!("job failed"), 1)).is_err());
            assert_eq!(WORKING.get(), previous);
        }
        WORKING.set(false);
    }

    #[test]
    fn worker_counters_have_the_same_sum_as_serial_work() {
        let inputs: Vec<u32> = (1..=127).collect();
        let counters = fold_with_workers(&inputs, &|| 0u32, &|total, _, input| *total += input, 4);
        assert_eq!(counters.into_iter().sum::<u32>(), inputs.into_iter().sum::<u32>());
    }

    #[test]
    fn empty_and_serial_jobs_keep_the_same_contract() {
        assert_eq!(map_with_workers::<u32, u32>(&[], &|value| *value, 4), Vec::<u32>::new());
        assert_eq!(map_with_workers(&[3, 1, 2], &|value| value * 2, 1), vec![6, 2, 4]);
    }

    #[test]
    fn worker_panics_reach_the_caller() {
        assert!(std::panic::catch_unwind(|| map_with_workers(&[0, 1, 2], &|_| panic!("job failed"), 2)).is_err());
        assert!(!WORKING.get());
    }
}
