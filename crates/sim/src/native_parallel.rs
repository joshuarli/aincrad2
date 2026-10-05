//! Bounded native workers for independent calculations and simulation runs.
use std::sync::OnceLock;

fn pool() -> &'static rayon::ThreadPool {
    static POOL: OnceLock<rayon::ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        let workers = match std::env::var("RAYON_NUM_THREADS") {
            Ok(value) => value.parse::<usize>().ok().filter(|workers| *workers > 0)
                .expect("RAYON_NUM_THREADS must be a positive integer"),
            Err(std::env::VarError::NotPresent) => std::thread::available_parallelism()
                .expect("native worker availability").get().min(4),
            Err(error) => panic!("RAYON_NUM_THREADS: {error}"),
        };
        rayon::ThreadPoolBuilder::new().num_threads(workers).build().expect("create native workers")
    })
}

/// Reuse a bounded worker pool across nested calculations. Callers must collect
/// results in input order and apply causal mutations serially.
pub fn with_workers<R: Send>(operation: impl FnOnce() -> R + Send) -> R {
    let pool = pool();
    if pool.current_thread_index().is_some() { operation() } else { pool.install(operation) }
}
