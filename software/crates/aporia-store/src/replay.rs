//! Replay: running the archive again and checking it gives the same numbers.
//!
//! This is the claim APORIA has to be able to make. A finding is only reproducible if re-executing
//! the recorded inputs on the recorded A-IR produces the *same bits*, not approximately the same
//! numbers — a one-ulp difference is exactly what the differential channel is built to notice. So
//! outputs, traces, raised flags and instruction-step counts are compared as bit patterns and
//! integers, with one deliberate exception: any NaN matches any NaN. IEEE 754 does not say which
//! sign or payload an invalid operation produces, and processors disagree (`sqrt(-1)` is
//! `0xfff8…` on x86 and `0x7ff8…` on Arm), so an archive written on one would otherwise fail to
//! reproduce on the other for a reason that is not the arithmetic. That a value is NaN is still
//! compared, and the `invalid_domain` and `nan` flags are compared exactly.
//!
//! Replay happens at the A-IR level rather than from the model source, for two reasons: an adapter
//! that handed APORIA a program has no `.ap` file to give back, and the IR is the thing that was
//! actually executed. The manifest's digest of `model.ap` is what connects the IR back to source.

use crate::StoreError;
use crate::store::Loaded;
use aporia_ir::{Model, from_text};
use aporia_runtime::{ExecConfig, interp};
use std::path::Path;

/// One stored execution whose rerun differed.
#[derive(Clone, Debug, PartialEq)]
pub struct Mismatch {
    pub observation: u64,
    pub field: &'static str,
    pub expected: String,
    pub found: String,
}

/// The result of replaying an experiment.
#[derive(Clone, Debug)]
pub struct Replay {
    pub total: u64,
    pub matched: u64,
    pub mismatches: Vec<Mismatch>,
    /// Problems found in the archive itself — a file that no longer matches its recorded digest.
    pub integrity: Vec<String>,
    /// True only when every execution reproduced and the archive is intact.
    pub reproduced: bool,
}

impl Replay {
    /// One-line text a report or a CLI can print, worded so a partial pass cannot read as a pass.
    #[must_use]
    pub fn summary(&self) -> String {
        if !self.integrity.is_empty() {
            return format!(
                "REPLAY BLOCKED: {} integrity problem(s), first: {}",
                self.integrity.len(),
                self.integrity[0]
            );
        }
        format!(
            "replayed {}/{} executions identically{}",
            self.matched,
            self.total,
            if self.mismatches.is_empty() {
                String::new()
            } else {
                format!(", {} differed", self.mismatches.len())
            }
        )
    }
}

/// Re-execute every recorded point and compare, bit for bit.
#[must_use]
pub fn replay(model: &Model, loaded_records: &aporia_runtime::Records, cfg: ExecConfig) -> Replay {
    let mut mismatches = Vec::new();
    let mut matched = 0u64;
    for o in &loaded_records.items {
        let outcome = interp::run(model, &o.x, cfg);
        let mut local: Vec<Mismatch> = Vec::new();
        if outcome.outputs.len() == o.y.len() {
            for (i, (found, expected)) in outcome.outputs.iter().zip(&o.y).enumerate() {
                if !same_output(*found, *expected) {
                    local.push(Mismatch {
                        observation: o.id,
                        field: "output",
                        expected: format!("#{i} {}", bit_text(*expected)),
                        found: format!("#{i} {}", bit_text(*found)),
                    });
                }
            }
        } else {
            // A different output count means the archive and the IR disagree about what the model
            // computes, which is a single structural mismatch rather than one per output.
            local.push(Mismatch {
                observation: o.id,
                field: "outputs",
                expected: o.y.len().to_string(),
                found: outcome.outputs.len().to_string(),
            });
        }
        let found_flags = outcome.flags.to_bits();
        if found_flags != o.flags.to_bits() {
            local.push(Mismatch {
                observation: o.id,
                field: "flags",
                expected: format!("{:08b}", o.flags.to_bits()),
                found: format!("{found_flags:08b}"),
            });
        }
        if outcome.steps != o.steps {
            local.push(Mismatch {
                observation: o.id,
                field: "steps",
                expected: o.steps.to_string(),
                found: outcome.steps.to_string(),
            });
        }
        if !same_traces(&outcome.traces, &o.traces) {
            local.push(Mismatch {
                observation: o.id,
                field: "traces",
                expected: describe_series(&o.traces),
                found: describe_series(&outcome.traces),
            });
        }
        if local.is_empty() {
            matched += 1;
        } else {
            mismatches.extend(local);
        }
    }
    let total = loaded_records.items.len() as u64;
    let reproduced = total > 0 && mismatches.is_empty();
    Replay {
        total,
        matched,
        mismatches,
        integrity: Vec::new(),
        reproduced,
    }
}

/// Open a directory and replay it: digest check, IR parse, re-execution.
pub fn replay_dir(root: &Path) -> Result<Replay, StoreError> {
    let loaded = Loaded::open(root)?;
    replay_loaded(&loaded)
}

/// Replay from something already read, so a caller can inspect the archive first.
pub fn replay_loaded(loaded: &Loaded) -> Result<Replay, StoreError> {
    let integrity = loaded.integrity_problems();
    if !integrity.is_empty() {
        return Ok(Replay {
            total: loaded.records.items.len() as u64,
            matched: 0,
            mismatches: Vec::new(),
            integrity,
            reproduced: false,
        });
    }
    let model = from_text(&loaded.air_text)
        .map_err(|e| StoreError::Format(format!("the stored A-IR does not parse: {e}")))?;
    let cfg = ExecConfig {
        fp: match loaded.manifest.exec_fp.as_str() {
            "f32" => aporia_runtime::FpMode::F32,
            _ => aporia_runtime::FpMode::F64,
        },
        max_steps: loaded.manifest.exec_max_steps,
    };
    let mut replay = replay(&model, &loaded.records, cfg);
    replay.reproduced = replay.reproduced && replay.integrity.is_empty();
    Ok(replay)
}

/// Bit-identical, except that every NaN equals every other NaN (see the module note).
fn same_output(found: f64, expected: f64) -> bool {
    found.to_bits() == expected.to_bits() || (found.is_nan() && expected.is_nan())
}

/// Traces compare as numbers (so `0.0` and `-0.0` agree, as they always did), with NaN equal to NaN.
fn same_traces(found: &[Vec<f64>], expected: &[Vec<f64>]) -> bool {
    found.len() == expected.len()
        && found.iter().zip(expected).all(|(a, b)| {
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|(x, y)| x == y || (x.is_nan() && y.is_nan()))
        })
}

fn bit_text(v: f64) -> String {
    format!("{v} (bits {:016x})", v.to_bits())
}

fn describe_series(series: &[Vec<f64>]) -> String {
    series
        .iter()
        .map(|s| format!("{} points", s.len()))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_nan_matches_any_nan_and_nothing_else_does() {
        let negative = f64::from_bits(0xfff8_0000_0000_0000);
        let positive = f64::from_bits(0x7ff8_0000_0000_0000);
        assert!(negative.is_nan() && positive.is_nan());
        assert!(same_output(negative, positive));
        assert!(same_output(1.5, 1.5));
        assert!(!same_output(1.5, f64::from_bits(1.5f64.to_bits() + 1)));
        assert!(!same_output(f64::NAN, 1.0));
        // Zero keeps its sign in the outputs, which are compared as bits.
        assert!(!same_output(0.0, -0.0));
        assert!(same_traces(&[vec![negative, 1.0]], &[vec![positive, 1.0]]));
        assert!(!same_traces(&[vec![1.0]], &[vec![2.0]]));
        assert!(!same_traces(&[vec![1.0]], &[vec![1.0, 1.0]]));
    }

    #[test]
    fn an_archive_written_with_the_other_architectures_nan_still_reproduces() {
        // The committed archive was written on x86, where `sqrt` of a negative is the NaN with the
        // sign bit set. Flip every stored NaN to the other sign, as an Arm machine would have
        // written it, and the replay on this machine must still reproduce it.
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../aporia-cli/tests/fixtures/archive-sqrt_domain");
        let mut loaded = Loaded::open(&dir).expect("the committed archive opens");
        let mut flipped = 0;
        for record in &mut loaded.records.items {
            for y in &mut record.y {
                if y.is_nan() {
                    *y = f64::from_bits(y.to_bits() ^ (1 << 63));
                    flipped += 1;
                }
            }
        }
        assert!(flipped > 0, "the fixture no longer contains a NaN output");
        let replayed = replay_loaded(&loaded).expect("replays");
        assert!(replayed.reproduced, "{}", replayed.summary());
    }
}
