//! What a campaign produces: the decisions it took, the findings it reports and the record of the run.

use super::config::Config;
use crate::plan::Family;
use aporia_boundary::Atlas;
use aporia_evidence::{Calibrator, ChannelCorrelation, Evidence};
use aporia_properties::Probes;
use aporia_runtime::observe::Records;
use aporia_store::{StoredFinding, label_text};

/// One recorded decision. "Search decisions must be inspectable" is a design principle of this
/// project, and without this log a reviewer cannot tell an adaptive search from a story told about
/// one afterwards.
#[derive(Clone, Debug)]
pub struct Decision {
    pub evaluation: u64,
    pub family: Family,
    pub cell: u32,
    pub risk: f64,
    /// Information credited to the family at the next refinement: new suspicious cells, tightened
    /// bands and newly resolved volume, in the units `Acquisition::credit` consumes.
    pub gain: f64,
    pub x: Vec<f64>,
}

/// A region the atlas called suspicious.
#[derive(Clone, Debug)]
pub struct Finding {
    /// The worst constituent cell, which is what the risk and the representative belong to.
    pub cell: u32,
    /// Every leaf folded into this finding. A merged claim still names the cells it was built from,
    /// so it can be checked against the evaluations that produced them.
    pub cells: Vec<u32>,
    /// The loud claims of this finding, used as the merge key (see `merge_findings`). Empty in a
    /// finished report: it is a bookkeeping field, not something a reader should mistake for evidence.
    pub signature: Vec<String>,
    pub bounds: Vec<[f64; 2]>,
    /// The worst evaluation actually inside the cell. A finding has to be reproducible from
    /// something that ran, not from the cell's geometry.
    pub representative: Vec<f64>,
    pub observation: u64,
    pub online_risk: f64,
    pub final_risk: f64,
    /// Evaluations across every constituent cell.
    pub samples: u32,
    pub evidence: Vec<Evidence>,
}

/// The result of a campaign.
#[derive(Debug)]
pub struct Campaign {
    pub model_name: String,
    pub config: Config,
    pub records: Records,
    pub probes: Probes,
    pub atlas: Atlas,
    /// Risk per record as the search saw it, in evaluation order.
    pub online_risk: Vec<f64>,
    /// Risk per record after the retrospective pass.
    pub final_risk: Vec<f64>,
    pub decisions: Vec<Decision>,
    pub evaluations: u64,
    pub instruction_steps: u64,
    pub calibrator: Calibrator,
    pub correlation: ChannelCorrelation,
    pub findings: Vec<Finding>,
    /// Record index of the first evaluation whose retrospective risk crossed the suspicious bar.
    ///
    /// Named for what it is: *flagged*, not *failed*. It says where the instrument first stopped
    /// being comfortable, which is a cost measurement — how long until the search has something to
    /// chase — and not a claim that the model is wrong at that point. The `sqrt` domain model is the
    /// case that made the distinction necessary: its output has an infinite slope exactly where it
    /// first becomes legal, so the loudest sensitivity reading in the whole experiment sits on the
    /// safe side of the boundary, and a field called `first_failure` would have reported that as a
    /// found fault. The benchmark's `first_true_failure`, measured against ground truth in
    /// `aporia-bench`, is the quantity the research question asks for.
    pub first_flagged: Option<usize>,
    pub evidence: Vec<Evidence>,
    /// How many executions each channel's measurements were applied to, indexed by
    /// [`aporia_evidence::Channel::index`]: every record for Physical, every probe pair for
    /// Sensitivity, pairs plus swaps for Behavioral, f32 re-runs for Numerical, reference
    /// evaluations for Differential.
    ///
    /// Counted where the work runs, so it is a fact about this campaign rather than about the
    /// configuration that was requested: a rate of zero, an execution path that cannot answer, and
    /// a channel that ran and stayed quiet are three different situations, and `applied = 0` is
    /// the first two while `applied > 0` with no readings is the third.
    pub applied: [u64; 5],
    /// Points that were drawn and not evaluated, because an assumption of the model is false there.
    pub redrawn: u64,
    /// Evidence items each channel computed, before the ablation mask dropped anything, indexed
    /// the same way. On a full arm this equals the channel's count in [`Self::evidence`]; on an
    /// ablated arm the gap between the two is what the mask removed, which is the difference
    /// between a channel that was silent here and a channel that was silenced here.
    pub computed: [u64; 5],
}

impl Campaign {
    /// The campaign's findings in the shape `aporia-store` writes to an archive.
    ///
    /// This is the one place that knows how a `Finding` becomes a stored record, because two callers
    /// used to assemble the same eleven fields themselves and only the benchmark's version could be
    /// trusted to agree with the command line's. Everything except `case` is a fact the campaign
    /// already holds: the label is the atlas's own verdict on the worst constituent cell, and a cell
    /// the atlas no longer has is reported as `UNKNOWN` rather than dropped, because a finding that
    /// cannot say what region it came from is not replayable.
    ///
    /// `case` is a closure because that field is the one thing a caller has to decide for itself. A
    /// minimised counterexample is a separate claim with its own oracle question,
    /// so a command that merely ran a campaign answers `None`, and a harness that verified a
    /// reduced case passes the description it verified.
    #[must_use]
    pub fn stored_findings(
        &self,
        mut case: impl FnMut(&Finding) -> Option<String>,
    ) -> Vec<StoredFinding> {
        self.findings
            .iter()
            .enumerate()
            .map(|(i, f)| StoredFinding {
                index: i as u64,
                cell: f.cell,
                bounds: f.bounds.clone(),
                representative: f.representative.clone(),
                observation: f.observation,
                online_risk: f.online_risk,
                final_risk: f.final_risk,
                samples: f.samples as u64,
                label: self
                    .atlas
                    .cell(f.cell)
                    .map_or("UNKNOWN", |c| label_text(c.label))
                    .to_string(),
                case: case(f),
                evidence: f.evidence.clone(),
                raw_evidence: Vec::new(),
            })
            .collect()
    }
}
