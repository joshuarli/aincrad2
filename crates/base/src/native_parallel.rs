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
