//! A measurement harness for the evaluator and the corpus gate: `cargo run --release -p aporia-bench
//! --example perf`.
//!
//! It exists so that a change made for speed is argued with numbers, and so that "where does the time
//! go" is answered by running it and not by guessing. Every workload is deterministic (the same points,
//! the same models), so two runs differ only by the machine and the code. It prints one
//! `metric <name> <value> <unit>` line each, which is easy to diff and to paste into
//! `documentation/performance.md`.
//!
//! What it measures:
//!
//! - `interp_*`: the interpreter alone, in evaluations per second, on a one-, a two- and a many-axis
//!   corpus model. This is the arithmetic and the dispatch and nothing else.
//! - `pipeline_*`: the interpreter plus what the corpus gate does with one point (an `Observation`, the
//!   rule check, the divergence check). The gap between this and `interp_*` is allocation and bookkeeping.
//! - `verify_grid_*`: the whole `bench verify` over the corpus, in seconds. This is the heavy command CI
//!   runs, nine times.
//!
//! Set `APORIA_PERF_QUICK=1` for a short run (a smoke test of the harness, not a measurement).

use aporia_bench::corpus::{self, Entry};
use aporia_bench::truth::index_point;
use aporia_runtime::{ExecConfig, interp};
use std::time::Instant;

fn pick(entries: &[Entry], axes: usize) -> &Entry {
    entries
        .iter()
        .find(|e| {
            corpus::unmeasurable(e).is_none()
                && e.model.as_ref().is_some_and(|m| m.params.len() == axes)
        })
        .unwrap_or_else(|| panic!("no measurable corpus entry with {axes} axes"))
}

fn rate(label: &str, entry: &Entry, evaluations: usize, full: bool) {
    let model = entry
        .model
        .as_ref()
        .expect("a measurable entry has a model");
    // A fixed lattice, walked cyclically, so every run sees the same points in the same order.
    let per_axis: usize = 31;
    let lattice = per_axis
        .pow(u32::try_from(model.params.len()).unwrap_or(1))
        .max(1);
    let points: Vec<Vec<f64>> = (0..lattice.min(8_192))
        .map(|i| index_point(model, i, per_axis))
        .collect();
    let config = ExecConfig::default();
    let mut sink = 0_u64;
    let started = Instant::now();
    for i in 0..evaluations {
        let x = &points[i % points.len()];
        if full {
            sink += u64::from(corpus::violates(model, x));
        } else {
            sink += interp::run(model, x, config).steps;
        }
    }
    let seconds = started.elapsed().as_secs_f64();
    println!(
        "metric {label}_{}_axes {:.0} evals_per_second",
        model.params.len(),
        evaluations as f64 / seconds
    );
    // Printed so the optimiser cannot discard the work, and so a change that alters the answer shows.
    println!("check {label}_{}_axes {sink}", model.params.len());
}

fn main() {
    let quick = std::env::var_os("APORIA_PERF_QUICK").is_some();
    let root = aporia_bench::corpus_root();
    let entries = corpus::load(&root).unwrap_or_else(|e| panic!("cannot load the corpus: {e}"));
    let n = if quick { 20_000 } else { 1_000_000 };
    for axes in [1, 2, 3] {
        rate("interp", pick(&entries, axes), n, false);
    }
    for axes in [1, 2, 3] {
        rate("pipeline", pick(&entries, axes), n / 2, true);
    }
    let grids: &[usize] = if quick { &[21] } else { &[51, 101] };
    for &grid in grids {
        let started = Instant::now();
        let problems = corpus::verify(&entries, grid);
        println!(
            "metric verify_grid_{grid} {:.3} seconds",
            started.elapsed().as_secs_f64()
        );
        println!("check verify_grid_{grid} problems={}", problems.len());
    }
}
