//! The evaluator's output is pinned.
//!
//! Every output (as bits), every flag, the step count, every trace and every rule value, for every
//! measurable corpus entry, at every point of a fixed lattice, is folded into one SHA-256. Any change to
//! how a model is evaluated (an allocation removed, a batched or vectorised evaluator, a native kernel)
//! must leave this digest exactly where it is, or say loudly why it moved. A speed-up that changes one
//! bit of one answer is not a speed-up of this instrument.
//!
//! NaN is hashed as one pattern, not by its bits: which NaN `sqrt(-1)` is differs between x86 and ARM and is
//! not part of what this evaluator guarantees (see `bits`).
//!
//! When the semantics change on purpose, run with `APORIA_PRINT_DIGEST=1` to see the new value, and put
//! the reason in the commit message that updates it.

use aporia_bench::corpus::{self, Entry};
use aporia_bench::truth::index_point;
use aporia_ir::{Binop, Builtin, InstrKind, Model, Unop};
use aporia_runtime::{ExecConfig, FpMode, interp};
use aporia_store::digest::Sha256;
use std::fmt::Write as _;

/// Whether every operation in the model is one whose result IEEE 754 fixes to the last bit (`+ - * /`,
/// `sqrt`, `fma`, comparisons, rounding to an integer, `min`/`max`/`abs`/`clamp`). Those give the same
/// bits on every platform. `exp`, `ln`, the trigonometric functions, `pow`, `hypot` and `atan2` come from
/// the platform's maths library and are only as reproducible as it is, which the project says it has not
/// measured across platforms.
fn exactly_rounded(entry: &Entry, model: &Model) -> bool {
    // A constant the front end folds at compile time never reaches an instruction (`sin(0.5)` becomes a
    // literal computed with the platform's maths library), so the source is read as well as the
    // instructions: a model that names a transcendental function, or `^`, is not in the exact set. This
    // was found by CI: the first version looked only at instructions and differed on macOS and aarch64.
    const TRANSCENDENTAL: [&str; 15] = [
        "sin(", "cos(", "tan(", "asin(", "acos(", "atan(", "atan2(", "sinh(", "cosh(", "tanh(",
        "exp(", "ln(", "log", "cbrt(", "hypot(",
    ];
    if entry.source.contains('^')
        || TRANSCENDENTAL
            .iter()
            .any(|name| entry.source.contains(name))
    {
        return false;
    }
    model.instrs.iter().all(|instr| match &instr.kind {
        InstrKind::Bin { op, .. } => !matches!(op, Binop::Pow),
        InstrKind::Un { op, .. } => matches!(
            op,
            Unop::Neg
                | Unop::Abs
                | Unop::Sqrt
                | Unop::Floor
                | Unop::Ceil
                | Unop::Round
                | Unop::Trunc
                | Unop::Not
                | Unop::IsFinite
                | Unop::Cast(_)
        ),
        InstrKind::Call { builtin, .. } => {
            matches!(builtin, Builtin::Fma | Builtin::Clamp | Builtin::Lerp)
        }
        _ => true,
    })
}

/// The digest of the models whose arithmetic is exactly rounded: the same on every platform. Pinned
/// everywhere, so that a change to the evaluator is caught on all of them.
const PINNED_EXACT: &str = "848e2bf0d907274fa11ee398c4c0cc9380b5102bf678c010d21bda425c07ea8a";

/// The digest of every measurable model, including those that call the platform's maths library. Pinned
/// where it was recorded (x86-64 Linux) and not elsewhere, because another platform's `exp` may differ in
/// the last bit and that is not a change to this evaluator.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const PINNED_ALL: &str = "45b30c1812389a578884b4925f2df421bc8739ce989827138909bedb2868ef90";

/// A value's bits, with every NaN as one pattern. IEEE 754 does not say which NaN `sqrt(-1)` is: x86
/// gives the negative quiet NaN, ARM the positive one, so hashing the raw bits makes the digest depend on
/// the hardware and not on this evaluator (CI found it, on `analytic/sqrt_domain`). That a value is NaN
/// is what the evaluator guarantees, and what is hashed.
fn bits(value: f64) -> u64 {
    if value.is_nan() {
        0x7ff8_0000_0000_0000
    } else {
        value.to_bits()
    }
}

fn fold(
    entries: &[Entry],
    hasher: &mut Sha256,
    config: ExecConfig,
    per_axis: usize,
    exact_only: bool,
) -> u64 {
    let mut points = 0_u64;
    for entry in entries {
        if corpus::unmeasurable(entry).is_some() {
            continue;
        }
        let model = entry.model.as_ref().expect("measurable");
        if exact_only && !exactly_rounded(entry, model) {
            continue;
        }
        let total = per_axis
            .pow(u32::try_from(model.params.len()).unwrap_or(1))
            .min(4_096);
        hasher.update(entry.id().as_bytes());
        // The lattice, then a fixed pseudo-random walk over a much finer one, so the pinned set holds
        // the awkward interior points as well as the edges and midpoints.
        let fine: usize = 97;
        let fine_total = fine.checked_pow(u32::try_from(model.params.len()).unwrap_or(1));
        let mut state = 0x9e37_79b9_7f4a_7c15_u64 ^ entry.id().len() as u64;
        let mut walk = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let indices = (0..total).map(|index| (index, per_axis)).chain(
            (0..400).filter_map(|_| fine_total.map(|t| ((walk() % t as u64) as usize, fine))),
        );
        for (index, grid) in indices {
            let x = index_point(model, index, grid);
            let outcome = interp::run(model, &x, config);
            for value in &outcome.outputs {
                hasher.update(&bits(*value).to_le_bytes());
            }
            hasher.update(format!("{:?}", outcome.flags).as_bytes());
            hasher.update(&outcome.steps.to_le_bytes());
            for trace in &outcome.traces {
                hasher.update(&(trace.len() as u64).to_le_bytes());
                for value in trace {
                    hasher.update(&bits(*value).to_le_bytes());
                }
            }
            for (node, value) in &outcome.rule_values {
                hasher.update(&node.to_le_bytes());
                hasher.update(&bits(*value).to_le_bytes());
            }
            points += 1;
        }
    }
    points
}

/// One short digest per measurable entry, so a platform that disagrees names *which* model it
/// disagrees about, not just that the total moved.
fn per_entry(entries: &[Entry], exact_only: bool) -> String {
    let mut out = String::new();
    for entry in entries {
        let mut hasher = Sha256::new();
        let points = fold(
            std::slice::from_ref(entry),
            &mut hasher,
            ExecConfig::default(),
            9,
            exact_only,
        );
        if points == 0 {
            continue;
        }
        let mut hex = String::new();
        for byte in hasher.finish().iter().take(8) {
            let _ = write!(hex, "{byte:02x}");
        }
        let _ = writeln!(out, "  {} {hex}", entry.id());
    }
    out
}

fn digest_of(entries: &[Entry], exact_only: bool) -> (String, u64) {
    let mut hasher = Sha256::new();
    let mut points = 0;
    // Both precisions, because the reduced-precision path is a different code path with its own rounding.
    for fp in [FpMode::F64, FpMode::F32] {
        points += fold(
            entries,
            &mut hasher,
            ExecConfig::default().with_fp(fp),
            9,
            exact_only,
        );
    }
    let mut digest = String::new();
    for byte in hasher.finish() {
        let _ = write!(digest, "{byte:02x}");
    }
    (digest, points)
}

#[test]
fn the_evaluators_output_over_the_corpus_lattice_is_pinned() {
    let entries = corpus::load(&aporia_bench::corpus_root()).expect("the corpus loads");
    let (exact, exact_points) = digest_of(&entries, true);
    let (all, all_points) = digest_of(&entries, false);
    if std::env::var_os("APORIA_PRINT_DIGEST").is_some() {
        println!("exact {exact} over {exact_points} evaluations");
        println!("all {all} over {all_points} evaluations");
        println!("per entry (exact set, f64):\n{}", per_entry(&entries, true));
    }
    assert!(
        exact_points > 5_000,
        "the exact subset shrank to {exact_points} evaluations"
    );
    assert!(
        all_points > exact_points,
        "the full set must be larger than its exact subset"
    );
    assert_eq!(
        exact,
        PINNED_EXACT,
        "the answers of the exactly-rounded models moved over {exact_points} evaluations; if that was intended, see this file's header. Per entry (f64):\n{}",
        per_entry(&entries, true)
    );
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    assert_eq!(
        all, PINNED_ALL,
        "the evaluator's answers moved over {all_points} evaluations; if that was intended, see this file's header"
    );
    // Wherever the full digest is not pinned, it must at least be the same twice: nothing in the
    // evaluator may depend on anything but its inputs.
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    assert_eq!(all, digest_of(&entries, false).0);
}
