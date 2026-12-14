//! Running independent, indexed work on several threads without changing the answer.
//!
//! The corpus gate walks lattices of up to millions of points, each evaluated independently of every
//! other. [`map_indexed`] splits such a walk into chunks, lets worker threads take chunks as they
//! become free, and puts the results back **in index order**, so the output is the same vector a serial
//! loop would have produced, bit for bit, whatever the thread count and however the scheduler ran. That
//! is the whole contract: parallelism here is a way of finishing sooner, never a way of getting a
//! different answer, and the tests compare it with the serial walk.
//!
//! Only the standard library is used (scoped threads and one atomic counter). The number of threads is
//! `APORIA_THREADS` if set (and at least 1), else what the machine reports; `1` runs on the calling
//! thread with no spawning at all.

use std::sync::atomic::{AtomicUsize, Ordering};

/// How many indices a worker takes at a time. Large enough that taking a chunk is cheap next to
/// evaluating it, small enough that the last chunks do not leave most threads idle.
const CHUNK: usize = 512;

/// Below this many items the cost of starting threads exceeds the work.
const SERIAL_BELOW: usize = 4 * CHUNK;

/// The worker count: `APORIA_THREADS` if it parses to at least one, else the available parallelism.
#[must_use]
pub fn threads() -> usize {
    std::env::var("APORIA_THREADS")
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|count| *count >= 1)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, std::num::NonZero::get))
}

/// `(0..total).map(f).collect()`, on up to [`threads`] threads, with the results in index order.
///
/// `f` must depend only on its index and on shared read-only state; it is called exactly once per index.
pub fn map_indexed<T: Send>(total: usize, f: &(dyn Fn(usize) -> T + Sync)) -> Vec<T> {
    map_indexed_with(total, threads(), f)
}

/// [`map_indexed`] with the worker count given, for tests that must not depend on the environment.
pub fn map_indexed_with<T: Send>(
    total: usize,
    workers: usize,
    f: &(dyn Fn(usize) -> T + Sync),
) -> Vec<T> {
    if workers <= 1 || total < SERIAL_BELOW {
        return (0..total).map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let mut chunks: Vec<(usize, Vec<T>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine: Vec<(usize, Vec<T>)> = Vec::new();
                    loop {
                        let start = next.fetch_add(CHUNK, Ordering::Relaxed);
                        if start >= total {
                            break;
                        }
                        let end = (start + CHUNK).min(total);
                        mine.push((start, (start..end).map(f).collect()));
                    }
                    mine
                })
            })
            .collect();
        handles
            .into_iter()
            // A worker that panicked would have panicked the serial loop too: propagate it.
            .flat_map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    chunks.sort_by_key(|(start, _)| *start);
    chunks.into_iter().flat_map(|(_, items)| items).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parallel_walk_is_the_serial_walk() {
        // A function whose value depends on the index in a way that exposes any reordering or loss.
        let f = |index: usize| index.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (index >> 3);
        for total in [
            0,
            1,
            7,
            SERIAL_BELOW - 1,
            SERIAL_BELOW,
            SERIAL_BELOW + 1,
            10_000,
            100_003,
        ] {
            let serial: Vec<usize> = (0..total).map(f).collect();
            for workers in [1, 2, 3, 8, 64] {
                assert_eq!(
                    map_indexed_with(total, workers, &f),
                    serial,
                    "{total} items on {workers} workers"
                );
            }
        }
    }

    #[test]
    fn every_index_is_visited_exactly_once() {
        let visits: Vec<AtomicUsize> = (0..50_000).map(|_| AtomicUsize::new(0)).collect();
        let counted = |index: usize| {
            visits[index].fetch_add(1, Ordering::Relaxed);
            index
        };
        let out = map_indexed_with(visits.len(), 8, &counted);
        assert_eq!(out.len(), visits.len());
        assert!(visits.iter().all(|seen| seen.load(Ordering::Relaxed) == 1));
    }

    #[test]
    fn a_worker_that_panics_panics_the_caller() {
        let result = std::panic::catch_unwind(|| {
            map_indexed_with(50_000, 4, &|index| {
                assert_ne!(index, 25_000, "boom");
                index
            })
        });
        assert!(result.is_err());
    }
}
