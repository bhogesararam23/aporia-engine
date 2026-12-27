//! The driver: one loop that runs all four strategies, charges every evaluation against the budget and
//! hands the retrospective stage what it needs.

use super::acquire::{Frontier, Placed, choose_point, domain_of, meeting, perturb};
use super::config::Config;
use super::evidence::{
    channels_mask, credit_rounds, own_evidence, retrospective, subset_probes, subset_records,
};
use super::findings::collect_findings;
use super::outcome::{Campaign, Decision};
use crate::plan::{Acquisition, Family, Strategy};
use aporia_boundary::{Atlas, FACE_EPS};
use aporia_evidence::{Calibrator, Channel, ChannelCorrelation, Evidence, EvidenceSet, fuse};
use aporia_ir::{Model, RelationKind};
use aporia_numerics::Rng;
use aporia_properties::{Pair, Probes, constraints, divergence, level, sensitivity};
use aporia_runtime::observe::{Observation, Records};
use aporia_runtime::value::{ExecConfig, FpMode};
use aporia_runtime::{Executor, Interp};

/// Run a campaign to the configured budget, evaluating the model with the scalar interpreter.
///
/// This is [`run_with`] with the default execution path. A campaign over a program APORIA did not
/// parse calls `run_with` with its own [`Executor`] instead; nothing else about the driver differs,
/// which is the point — an external program has to earn the same sampling, the same evidence
/// channels and the same budget accounting or its results are not comparable with anyone else's.
#[must_use]
pub fn run(model: &Model, config: Config) -> Campaign {
    run_with(model, config, &mut Interp)
}

/// Run a campaign to the configured budget against an arbitrary execution path.
#[expect(
    clippy::too_many_lines,
    reason = "the driver is one straight pipeline: sample, evaluate, gather evidence, calibrate, \
              fuse, record, refine. Splitting it would spread one loop's state over six functions"
)]
#[must_use]
pub fn run_with(model: &Model, config: Config, engine: &mut dyn Executor) -> Campaign {
    let mut rng = Rng::seeded(config.seed);
    let mut acquisition = Acquisition::default();
    let mut atlas = Atlas::new(model, config.policy);
    let mut records = Records::new();
    let mut probes = Probes::new();
    let mut decisions: Vec<Decision> = Vec::new();
    // The level-set arm's steering state: the base points it placed, the level each one read, and the
    // leaves it has already cut. Kept out of the instrument — no other arm writes to it or reads it.
    let mut frontier = Frontier::default();
    let mut online_risk: Vec<f64> = Vec::new();
    let mut log: Vec<EvidenceSet> = Vec::new();
    let mut numerical_pairs: Vec<(u64, Vec<f64>)> = Vec::new();
    let mut calibrator = Calibrator::new();
    let mut correlation = ChannelCorrelation::none();
    let mut evaluations = 0u64;
    let mut steps = 0u64;
    // The per-channel counters the census reads: what each channel's machinery was applied to, and
    // what it computed before the silenced mask dropped anything. Counted here because this is
    // where the work happens — a census derived from the requested mask instead could not tell a
    // channel that never ran from one that ran and found nothing.
    let mut applied = [0u64; 5];
    let mut computed = [0u64; 5];

    let allowed: Vec<Family> = match config.strategy {
        Strategy::Random => vec![Family::Random],
        Strategy::Stratified => vec![Family::Coverage],
        Strategy::Adaptive => Family::ADAPTIVE.to_vec(),
        Strategy::LevelSet => vec![Family::LevelSet],
    };
    let at_f64 = ExecConfig {
        fp: FpMode::F64,
        max_steps: config.max_steps_per_evaluation,
    };
    let at_f32 = ExecConfig {
        fp: FpMode::F32,
        max_steps: config.max_steps_per_evaluation,
    };
    let mut last_credit = 0usize;
    let mut redrawn = 0u64;
    // The parameter pairs the author declared symmetric, collected once. A model that declares none
    // pays nothing for this machinery, which is why the rate below is on by default.
    let symmetric_pairs: Vec<[u16; 2]> = model
        .relations
        .iter()
        .filter_map(|r| match &r.kind {
            RelationKind::Symmetric { pair, .. } => Some(*pair),
            _ => None,
        })
        .collect();

    while evaluations < config.budget {
        let round = evaluations;
        let family = acquisition.choose(&allowed, &mut rng);
        let mut draw = |rng: &mut Rng| {
            choose_point(model, &atlas, family, &mut acquisition, rng, &mut frontier)
        };
        let Some((x, unit)) = meeting(model, &mut rng, &mut redrawn, &mut draw) else {
            // No input that the model is about was found. An empty campaign says so.
            break;
        };
        let (obs, cost) = eval(engine, model, &x, at_f64, evaluations);
        evaluations += 1;
        steps += cost;
        let id = records.push(obs);
        if matches!(family, Family::LevelSet) {
            // The one number this arm acts on, read straight off the model's declared rules and from
            // nothing else. Base points only: the probe stars belong to the instrument, which every arm
            // shares, and are not this strategy's business.
            let read = records.by_id(id).and_then(|o| level(model, o));
            frontier.placed.push(Placed {
                x: x.clone(),
                unit,
                level: read,
            });
        }
        online_risk.push(0.0);
        let mut group = vec![id];

        if config.probe_every > 0 && round.is_multiple_of(config.probe_every) {
            for axis in 0..model.params.len() {
                if evaluations >= config.budget {
                    break;
                }
                let Some((moved, step)) = perturb(model, &x, axis) else {
                    continue;
                };
                if !aporia_runtime::meets(model, &moved) {
                    continue;
                }
                let (o, c) = eval(engine, model, &moved, at_f64, evaluations);
                evaluations += 1;
                steps += c;
                let point_risk = {
                    let mut fresh: Vec<Evidence> = Vec::new();
                    fresh.extend(constraints(model, &o));
                    fresh.extend(divergence(model, &o));
                    calibrator.apply(&mut fresh);
                    fuse(&EvidenceSet { items: fresh }, &correlation).score
                };
                let pid = records.push(o);
                online_risk.push(point_risk);
                probes.pairs.push(Pair {
                    base: id,
                    perturbed: pid,
                    axis: axis as u16,
                });
                probes.kinds.push(aporia_properties::ProbeKind::Targeted);
                if probes.axis_step.len() <= axis {
                    probes.axis_step.resize(axis + 1, 0.0);
                }
                probes.axis_step[axis] = step;
                group.push(pid);
            }
        }

        // Declared symmetry is only testable by running the swapped point, so it is done deliberately
        // rather than left to two samples happening to land mirrored.
        if config.symmetric_every > 0
            && !symmetric_pairs.is_empty()
            && round.is_multiple_of(config.symmetric_every)
        {
            for &[a, b] in &symmetric_pairs {
                if evaluations >= config.budget {
                    break;
                }
                let mut swapped = x.clone();
                let (va, vb) = (swapped[a as usize], swapped[b as usize]);
                let (Some(da), Some(db)) = (domain_of(model, a), domain_of(model, b)) else {
                    continue;
                };
                // Interchangeable values need the same interval. The lowering has already rejected a
                // swap between different kinds of quantity, but the same kind is not the same box.
                if (da.0 - db.0).abs() > FACE_EPS || (da.1 - db.1).abs() > FACE_EPS {
                    continue;
                }
                // And each value has to land inside the other's declared domain, so the swapped point
                // is a legitimate execution of this model rather than a point nobody declared.
                if !(va >= db.0 && va <= db.1 && vb >= da.0 && vb <= da.1) {
                    continue;
                }
                swapped[a as usize] = vb;
                swapped[b as usize] = va;
                if !aporia_runtime::meets(model, &swapped) {
                    continue;
                }
                let (o, c) = eval(engine, model, &swapped, at_f64, evaluations);
                evaluations += 1;
                steps += c;
                let sid = records.push(o);
                online_risk.push(0.0);
                probes.swaps.push(aporia_properties::SwapProbe {
                    base: id,
                    swapped: sid,
                    pair: [a, b],
                });
            }
        }

        // Only worth buying if a second precision is a second path. An executor that ignores the
        // mode would return the same numbers, and recording that as agreement would be reporting the
        // repeatability of one implementation under the name of a conditioning signal.
        let probed_precision = config.numerical_every > 0
            && engine.varies_with_precision()
            && round.is_multiple_of(config.numerical_every);
        if probed_precision && evaluations < config.budget {
            let (o, c) = eval(engine, model, &x, at_f32, evaluations);
            evaluations += 1;
            steps += c;
            numerical_pairs.push((id, o.y.clone()));
            applied[Channel::Numerical.index()] += 1;
        }

        // Online evidence: everything knowable from this point and its probes.
        let mut fresh: Vec<Evidence> = Vec::new();
        if let Some(o) = records.by_id(id) {
            fresh.extend(constraints(model, o));
            fresh.extend(divergence(model, o));
            // Differential channel: the same point through an independent implementation. The
            // reference evaluator lives in another crate, repeats the arithmetic on purpose, and
            // works in double-double, so agreement between it and the runtime is evidence about the
            // model rather than evidence about shared code. Charged as the evaluation it costs: a
            // channel that gets something for free makes every later cost comparison dishonest.
            if config.differential_every > 0
                && engine.has_reference_path()
                && round.is_multiple_of(config.differential_every)
                && evaluations < config.budget
            {
                let reference = aporia_numerics::reference::evaluate(
                    model,
                    &x,
                    config.max_steps_per_evaluation,
                );
                evaluations += 1;
                steps += reference.steps;
                applied[Channel::Differential.index()] += 1;
                let readings = aporia_properties::against_reference(model, &[id], &o.y, &reference);
                fresh.extend(if config.absolute_differential {
                    aporia_properties::fix_large_disagreements(readings)
                } else {
                    readings
                });
            }
        }
        let subset = subset_records(&records, &group);
        let subset_probes = subset_probes(&probes, &group);
        fresh.extend(sensitivity(&subset, &subset_probes));
        for e in &fresh {
            computed[e.channel.index()] += 1;
        }
        // Ablation drops the readings here, before calibration: a channel that is silenced must not
        // be able to move the fitted scales or the measured correlation either, or the ablated arm
        // would still be graded by the evidence it was supposed to be without. The executions that
        // produced these items were charged above and stay charged — that is what makes the two arms
        // comparable on cost.
        fresh.retain(|e| !config.is_silenced(e.channel));
        calibrator.apply(&mut fresh);
        let risk = fuse(
            &EvidenceSet {
                items: fresh.clone(),
            },
            &correlation,
        )
        .score;
        // What the label of this cell will be judged against: which sensors were actually applied
        // here, as distinct from which ones had something to say. A clean point has nothing to say,
        // and a policy that demands a channel have spoken before calling a cell trusted can then
        // never call anything trusted.
        let mut measured = 1u8 << aporia_evidence::Channel::Physical.index();
        if group.len() > 1 {
            measured |= 1 << aporia_evidence::Channel::Sensitivity.index();
        }
        if probed_precision {
            measured |= 1 << aporia_evidence::Channel::Numerical.index();
        }
        // A silenced channel ran, and its evaluation was charged, but its readings were dropped above,
        // so it did not measure anything for this arm. Crediting it here would let the policy's
        // `min_channels` be satisfied by evidence the ablated run was not allowed to have.
        measured &= !config.silenced;
        atlas.record_point(aporia_boundary::Point {
            observation: 0,
            x: x.clone(),
            risk,
            channels: channels_mask(&fresh),
            measured,
            fact: fresh.iter().any(aporia_evidence::Evidence::is_fixed),
        });
        // The base point carries the group's risk, which is the number the search actually acted
        // on. Probes sit next to it with their own pointwise risk, so `online_risk[i]` always
        // describes `records.items[i]`.
        let slot = records
            .items
            .iter()
            .position(|o| o.id == id)
            .unwrap_or(online_risk.len());
        if slot < online_risk.len() {
            online_risk[slot] = risk;
        } else {
            online_risk.push(risk);
        }
        if !fresh.is_empty() {
            log.push(EvidenceSet { items: fresh });
        }

        decisions.push(Decision {
            evaluation: round,
            family,
            cell: atlas.locate(&x),
            risk,
            gain: 0.0,
            x,
        });

        if config.calibrate_every > 0 && evaluations.is_multiple_of(config.calibrate_every) {
            calibrator = Calibrator::fit_from(&log);
            correlation = ChannelCorrelation::estimate(&log);
        }
        if config.refine_every > 0 && evaluations.is_multiple_of(config.refine_every) {
            atlas.relabel();
            atlas.refine();
            atlas.relabel();
            credit_rounds(
                &mut acquisition,
                &mut decisions,
                &atlas,
                model,
                &mut last_credit,
            );
        }
    }

    atlas.relabel();
    atlas.refine();
    atlas.relabel();

    // ----------------------------------------------------------- retrospective pass
    let mut final_log = retrospective(model, &records, &probes, &numerical_pairs);
    // Counted before the mask applies below, for the same reason the online pass counts before its
    // retain: `computed` is what the channels had to say, and an ablated arm's own record of that
    // is the fact that separates "silenced" from "silent" on its entry.
    for set in &final_log {
        for e in &set.items {
            computed[e.channel.index()] += 1;
        }
    }
    if !log.is_empty() {
        final_log.extend(std::mem::take(&mut log));
    }
    // The same ablation applies to the population stage: the Behavioral relations and inferred
    // patterns are computed over the whole record set here, so filtering only the online pass would
    // leave the report labelled by evidence the arm was supposed to be without. Silencing also keeps
    // the fitted calibrator and correlation honest, because both are estimated from this log.
    for set in &mut final_log {
        set.items.retain(|e| !config.is_silenced(e.channel));
    }
    final_log.retain(|s| !s.items.is_empty());
    let calibrator = Calibrator::fit_from(&final_log);
    let correlation = ChannelCorrelation::estimate(&final_log);
    // Risk per record after the whole record set is available, together with the mask of channels
    // that were applied to it, so the atlas can be labelled from the report's evidence rather than
    // from the search's.
    let probed: std::collections::HashSet<u64> = probes
        .pairs
        .iter()
        .flat_map(|p| [p.base, p.perturbed])
        .collect();
    let precise: std::collections::HashSet<u64> =
        numerical_pairs.iter().map(|(id, _)| *id).collect();
    let mut final_risk: Vec<f64> = Vec::with_capacity(records.items.len());
    let mut points: Vec<aporia_boundary::Point> = Vec::with_capacity(records.items.len());
    for o in &records.items {
        let items = own_evidence(&final_log, o.id);
        let mut measured = 1u8 << aporia_evidence::Channel::Physical.index();
        if probed.contains(&o.id) {
            measured |= 1 << aporia_evidence::Channel::Behavioral.index();
            measured |= 1 << aporia_evidence::Channel::Sensitivity.index();
        }
        if precise.contains(&o.id) {
            measured |= 1 << aporia_evidence::Channel::Numerical.index();
        }
        measured &= !config.silenced;
        let mut scored = items.clone();
        calibrator.apply(&mut scored);
        let risk = fuse(&EvidenceSet { items: scored }, &correlation).score;
        final_risk.push(risk);
        points.push(aporia_boundary::Point {
            observation: o.id,
            x: o.x.clone(),
            risk,
            channels: channels_mask(&items),
            measured,
            fact: items.iter().any(aporia_evidence::Evidence::is_fixed),
        });
    }

    // Label the finished atlas with the finished evidence, then let it settle: a split after this
    // point re-arranges measurements that were already paid for, so resolution really does follow
    // evidence rather than following the budget. `refine` now requires four samples in a cell before
    // it will cut it, so this terminates on its own — each split halves the samples available to the
    // children, and the loop is bounded regardless.
    atlas.remeasure(&points);
    for _ in 0..8 {
        if atlas.refine() == 0 {
            break;
        }
    }
    atlas.relabel();

    let first_flagged = final_risk
        .iter()
        .position(|r| *r >= config.policy.suspicious_mean);
    let findings = collect_findings(
        &atlas,
        &records,
        &final_log,
        &final_risk,
        &online_risk,
        &calibrator,
    );
    // The channels that cost no extra evaluation are applied to material the campaign already
    // holds: every record for the pointwise checks, every probe comparison for the relation,
    // pattern and slope analyses.
    applied[Channel::Physical.index()] = records.items.len() as u64;
    applied[Channel::Sensitivity.index()] = probes.pairs.len() as u64;
    applied[Channel::Behavioral.index()] = (probes.pairs.len() + probes.swaps.len()) as u64;

    Campaign {
        model_name: model.name.clone(),
        config,
        records,
        probes,
        atlas,
        online_risk,
        final_risk,
        decisions,
        evaluations,
        instruction_steps: steps,
        calibrator,
        correlation,
        findings,
        first_flagged,
        evidence: final_log.into_iter().flat_map(|s| s.items).collect(),
        applied,
        computed,
        redrawn,
    }
}

pub(super) fn eval(
    engine: &mut dyn Executor,
    model: &Model,
    x: &[f64],
    cfg: ExecConfig,
    id: u64,
) -> (Observation, u64) {
    let outcome = engine.execute(model, x, cfg);
    let cost = outcome.steps;
    (Observation::new(id, x.to_vec(), &outcome), cost)
}
