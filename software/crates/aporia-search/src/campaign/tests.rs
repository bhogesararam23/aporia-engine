use super::findings::merge_findings;
use super::*;
use crate::plan::{Family, Strategy};
use aporia_boundary::Label;
use aporia_dsl::lower::compile;
use aporia_evidence::Channel;
use aporia_evidence::Evidence;
use aporia_ir::Model;
use aporia_runtime::interp::Outcome;
use aporia_runtime::value::ExecConfig;
use aporia_runtime::{Executor, Interp};
use aporia_store::Json;
use aporia_store::label_text;

fn model(text: &str) -> Model {
    let c = compile("t.ap", text);
    assert!(!c.diagnostics.has_errors(), "{}\n{text}", c.diagnostics);
    c.model
}

fn finding(cell: u32, bounds: &[[f64; 2]], keys: &[&str], risk: f64) -> Finding {
    Finding {
        cell,
        cells: vec![cell],
        signature: keys.iter().map(|k| (*k).to_string()).collect(),
        bounds: bounds.to_vec(),
        representative: vec![bounds[0][0]],
        observation: cell as u64,
        online_risk: risk,
        final_risk: risk,
        samples: 1,
        evidence: Vec::new(),
    }
}

#[test]
fn the_campaign_counts_what_ran_and_what_was_computed_per_channel() {
    // The cancellation makes f64 lose the `+ 1` while the double-double reference keeps it, so
    // this model certainly produces Physical (the rule fails) and Differential (the paths
    // disagree) readings; the f32 re-run agrees with f64 here, which is exactly the case
    // `applied` exists for — the channel ran and had nothing to say.
    let m = model(
        "model census_cancel \"\" {\n input x in [0, 100]\n let big = x * x * 1.0e16\n let y = (big + 1.0) - big\n require y > 0.5\n}\n",
    );
    let cfg = Config {
        budget: 200,
        probe_every: 2,
        numerical_every: 3,
        differential_every: 3,
        ..Config::default()
    };
    let c = run(&m, cfg);
    assert_eq!(
        c.applied[Channel::Physical.index()],
        c.records.len() as u64,
        "Physical is applied to every record"
    );
    assert_eq!(
        c.applied[Channel::Sensitivity.index()],
        c.probes.pairs.len() as u64
    );
    assert_eq!(
        c.applied[Channel::Behavioral.index()],
        (c.probes.pairs.len() + c.probes.swaps.len()) as u64
    );
    assert!(
        c.applied[Channel::Numerical.index()] > 0,
        "the f32 re-runs were never counted: {:?}",
        c.applied
    );
    assert!(
        c.applied[Channel::Differential.index()] > 0,
        "the reference evaluations were never counted: {:?}",
        c.applied
    );
    assert!(
        c.computed[Channel::Physical.index()] > 0,
        "the failing rule produced no Physical items"
    );
    assert!(
        c.computed[Channel::Differential.index()] > 0,
        "the two paths agreed exactly where they cannot: {:?}",
        c.computed
    );
    // Nothing is silenced, so what was computed is what the report holds, channel by channel.
    for ch in Channel::ALL {
        let readings = c.evidence.iter().filter(|e| e.channel == ch).count() as u64;
        assert_eq!(
            c.computed[ch.index()],
            readings,
            "{ch:?}: computed must equal the kept readings on a full run"
        );
    }
    // The rates off, and `applied` says so from the campaign's own records — a mask reading the
    // configuration could not tell this run from one whose execution path could not answer.
    let quiet = run(
        &m,
        Config {
            budget: 200,
            probe_every: 0,
            numerical_every: 0,
            differential_every: 0,
            ..Config::default()
        },
    );
    assert_eq!(quiet.applied[Channel::Sensitivity.index()], 0);
    assert_eq!(quiet.applied[Channel::Behavioral.index()], 0);
    assert_eq!(quiet.applied[Channel::Numerical.index()], 0);
    assert_eq!(quiet.applied[Channel::Differential.index()], 0);
    assert_eq!(
        quiet.applied[Channel::Physical.index()],
        quiet.records.len() as u64,
        "Physical applies to every record whatever the rates"
    );
}

#[test]
fn a_silenced_channel_is_computed_then_dropped_not_silent() {
    // `y = x*x` has slopes that grow along the axis, so Sensitivity certainly has something to
    // say. Silencing it must leave the record of *what it would have said* — `computed` — while
    // the readings it kept say nothing: that difference is the whole distinction between a
    // channel that was silent on this entry and one that was silenced by this arm.
    let m = model("model census_slope \"\" {\n input x in [0, 1]\n let y = x * x\n}\n");
    let cfg = || Config {
        budget: 240,
        probe_every: 2,
        ..Config::default()
    };
    let full = run(&m, cfg());
    assert!(
        full.computed[Channel::Sensitivity.index()] > 0,
        "the slope channel found nothing to say on y = x*x: {:?}",
        full.computed
    );
    let arm = run(&m, cfg().without(Channel::Sensitivity));
    assert!(
        arm.computed[Channel::Sensitivity.index()] > 0,
        "the silenced arm computed no Sensitivity items, so the mask changed the work rather \
             than the conclusions: {:?}",
        arm.computed
    );
    assert!(
        arm.evidence
            .iter()
            .all(|e| e.channel != Channel::Sensitivity),
        "a silenced channel kept readings"
    );
    // And on this model the quiet case is genuinely distinct: with no probes at all the
    // channel never ran, which `applied = 0` says and a silenced-but-run arm never says.
    let unprobed = run(
        &m,
        Config {
            budget: 240,
            probe_every: 0,
            ..Config::default()
        },
    );
    assert_eq!(unprobed.applied[Channel::Sensitivity.index()], 0);
}

#[test]
fn abutting_findings_about_the_same_claims_become_one_region() {
    let four = vec![
        finding(1, &[[0.0, 0.25]], &["P|require0"], 0.9),
        finding(2, &[[0.25, 0.5]], &["P|require0"], 0.8),
        finding(3, &[[0.5, 0.75]], &["P|require0"], 0.7),
        // A different claim is a different fault, even next door.
        finding(4, &[[0.75, 1.0]], &["S|o0~p0:slope"], 0.6),
    ];
    let merged = merge_findings(four);
    assert_eq!(
        merged.len(),
        2,
        "{:?}",
        merged.iter().map(|f| &f.bounds).collect::<Vec<_>>()
    );
    let wide = merged
        .iter()
        .find(|f| f.bounds[0] == [0.0, 0.75])
        .expect("the three halves of one claim");
    assert_eq!(
        wide.cells,
        vec![1, 2, 3],
        "every constituent is still named"
    );
    assert_eq!(
        wide.samples, 3,
        "the merged claim rests on three evaluations"
    );
    assert_eq!(wide.cell, 1, "the worst constituent keeps its identity");
    assert_eq!(wide.final_risk, 0.9);
}

#[test]
fn an_l_shape_is_not_reported_as_one_box() {
    // Two cells that touch on different axes in different places union to an L. Reporting that
    // as a bounds list would describe a region nothing was measured in, so it stays two.
    let two = vec![
        finding(1, &[[0.0, 0.5], [0.0, 1.0]], &["P|require0"], 0.9),
        finding(2, &[[0.5, 1.0], [1.0, 2.0]], &["P|require0"], 0.8),
    ];
    assert_eq!(merge_findings(two).len(), 2);
}

#[test]
fn a_declared_symmetry_is_swapped_executed_and_leaves_no_evidence() {
    // The whole point of this test is the wiring, not the arithmetic: `check symmetric` existed
    // as a relation kind, as a lowering, and as a measurement function, and no campaign ever
    // produced a `SwapProbe`, so the claim could be declared and silently never tested.
    let m = model(
        "model s \"\" {\n input a in [0, 10]\n input b in [0, 10]\n let y = a + b\n check symmetric(y wrt (a, b))\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 120,
            ..Config::default()
        },
    );
    assert!(
        !c.probes.swaps.is_empty(),
        "the campaign recorded no swap probes at all"
    );
    for s in &c.probes.swaps {
        assert_eq!(s.pair, [0, 1]);
        let (Some(base), Some(sw)) = (c.records.by_id(s.base), c.records.by_id(s.swapped)) else {
            panic!("a swap names executions that were never recorded: {s:?}");
        };
        // The swapped point is a real execution of real coordinates, mirrored on both axes.
        assert_eq!(base.x[0], sw.x[1], "the values were not exchanged");
        assert_eq!(base.x[1], sw.x[0]);
        for v in &sw.x {
            assert!(
                (0.0..=10.0).contains(v),
                "swapped point left the domain: {v}"
            );
        }
    }
    // a + b is symmetric, so testing it must produce nothing rather than something plausible.
    assert!(
        !c.evidence.iter().any(|e| e.detail.contains("were swapped")),
        "{:?}",
        c.evidence
            .iter()
            .filter(|e| e.detail.contains("swapped"))
            .map(|e| &e.detail)
            .collect::<Vec<_>>()
    );
    // Not even a small one: a `B` scale that is not the default is the calibration readout's way
    // of saying the Behavioral channel saw magnitude on a model whose declared symmetry holds.
    let behavioural: Vec<&Evidence> = c
        .evidence
        .iter()
        .filter(|e| e.channel == Channel::Behavioral)
        .collect();
    assert!(
        behavioural.is_empty(),
        "{:?}",
        behavioural
            .iter()
            .map(|e| (e.subject.key(), e.magnitude, e.detail.clone()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn round_off_in_a_true_symmetry_is_measured_and_stays_round_off() {
    // `check symmetric` is a statement about the mathematics, but a swap compares two
    // *executions*. `0.3 * turns_a * turns_b` is left-associated, so the base runs (0.3*a)*b and
    // the swap runs (0.3*b)*a, and those round differently at isolated points: measured here at a
    // budget of 640, 159 of the 160 swaps came back bit-identical and one came back 1.1677e-16
    // apart. The property that matters is that a last-ulp artifact is reported as a last-ulp
    // artifact rather than becoming suspicion, so this test pins both halves of that.
    let m = model(
        "model coupled_coils \"\" {\n  input turns_a : count in [1, 40]\n  input turns_b : count in [1, 40]\n  let self_term = 0.5 * (turns_a * turns_a + turns_b * turns_b)\n  let mutual = 0.3 * turns_a * turns_b\n  let reactance = self_term + mutual\n  require reactance > 0\n  check symmetric(reactance wrt (turns_a, turns_b))\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 640,
            ..Config::default()
        },
    );
    assert!(
        !c.probes.swaps.is_empty(),
        "the control was never actually swapped"
    );
    let behavioural: Vec<&Evidence> = c
        .evidence
        .iter()
        .filter(|e| e.channel == Channel::Behavioral)
        .collect();
    for e in &behavioural {
        assert!(
            e.magnitude < 1e-9,
            "a symmetry artifact was reported at {:e}, which is not round-off",
            e.magnitude
        );
    }
    assert!(
        c.findings.is_empty(),
        "{:?}",
        c.findings.first().map(|f| &f.evidence)
    );
    assert_eq!(
        c.atlas
            .leaf_ids()
            .iter()
            .filter(|id| c
                .atlas
                .cell(**id)
                .is_some_and(|x| x.label == Label::Suspicious))
            .count(),
        0,
        "round-off was promoted to suspicion"
    );
}

#[test]
fn an_asymmetric_model_is_caught_by_the_swapped_execution() {
    let m = model(
        "model t \"\" {\n input a in [0, 10]\n input b in [0, 10]\n let y = 2 * a + b\n check symmetric(y wrt (a, b))\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 120,
            ..Config::default()
        },
    );
    let hits: Vec<&Evidence> = c
        .evidence
        .iter()
        .filter(|e| e.detail.contains("were swapped"))
        .collect();
    assert!(!hits.is_empty(), "the asymmetry was never measured");
    for h in &hits {
        assert_eq!(h.channel, aporia_evidence::Channel::Behavioral);
        assert_eq!(h.observations.len(), 2, "a swap compares two executions");
        assert!(
            c.records.by_id(h.observations[0]).is_some()
                && c.records.by_id(h.observations[1]).is_some(),
            "the evidence names executions that never ran"
        );
    }
    // One item per swapped base point, not one for the whole experiment: the first commit of
    // this path produced a single item and hid every other point where the relation held.
    assert_eq!(hits.len(), c.probes.swaps.len());
}

#[test]
fn swapped_executions_are_paid_for_out_of_the_budget() {
    let m = model(
        "model u \"\" {\n input a in [0, 10]\n input b in [0, 10]\n let y = a * b\n check symmetric(y wrt (a, b))\n}\n",
    );
    let off = run(
        &m,
        Config {
            budget: 120,
            symmetric_every: 0,
            probe_every: 0,
            calibrate_every: 1_000,
            refine_every: 1_000,
            ..Config::default()
        },
    );
    let on = run(
        &m,
        Config {
            budget: 120,
            symmetric_every: 1,
            probe_every: 0,
            calibrate_every: 1_000,
            refine_every: 1_000,
            ..Config::default()
        },
    );
    assert!(
        off.probes.swaps.is_empty(),
        "a rate of 0 must not swap anything"
    );
    // The first version of this assertion checked `on.evaluations > off.evaluations`, which told
    // me nothing about charging: the budget is a cap, so both runs stop at 120 and the extra
    // evaluations are paid for by *displacing* other work rather than by exceeding the total.
    // The observable consequence of that is the decision log -- one entry per base point -- and
    // a swapped base point leaves less budget for the next one.
    assert_eq!(on.evaluations, off.evaluations, "both runs fill the cap");
    assert!(
        on.decisions.len() < off.decisions.len(),
        "swaps cost nothing: {} base points with them, {} without",
        on.decisions.len(),
        off.decisions.len()
    );
    assert_eq!(
        on.records.len() as u64,
        on.evaluations,
        "every charged evaluation has to be a recorded execution"
    );
    assert!(
        on.evaluations <= 120,
        "the budget was overspent: {}",
        on.evaluations
    );
}

#[test]
fn a_model_that_declares_no_symmetry_pays_for_none() {
    let m = model(
        "model v \"\" {\n input a in [0, 10]\n input b in [0, 10]\n let y = a + b\n require y >= 0\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 120,
            probe_every: 0,
            ..Config::default()
        },
    );
    assert!(c.probes.swaps.is_empty(), "nothing was declared");
    // 120 evaluations, one record each: the symmetry machinery is not charged to a model that
    // does not ask for it.
    assert_eq!(c.records.len() as u64, c.evaluations);
}

#[test]
fn a_clean_model_finds_nothing() {
    let m = model("model ok \"\" {\n input x in [0, 1]\n let y = x * x\n require y >= 0\n}\n");
    let c = run(
        &m,
        Config {
            budget: 300,
            ..Config::default()
        },
    );
    assert!(
        c.findings.is_empty(),
        "{:?}",
        c.findings.first().map(|f| &f.evidence)
    );
    assert!(c.evaluations >= 250, "spent only {}", c.evaluations);
    assert_eq!(c.first_flagged, None);
}

#[test]
fn the_reported_atlas_carries_the_report_risk_not_the_search_risk() {
    // A declared `check` is tested over the whole record set, so it does not exist while the
    // search is running. It has to reach the map the reader is handed: before
    // `Atlas::remeasure`, cell labels came from online evidence only, so a model whose only
    // problem is a failed declared relation could finish with an entirely TRUSTED atlas sitting
    // next to an evidence list that said otherwise.
    let m = model(
        "model q \"\" {\n input x in [-1, 1]\n let y = x * x\n check monotone_up(y wrt x)\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 240,
            ..Config::default()
        },
    );
    let reported = c
        .atlas
        .cells
        .iter()
        .fold(0.0f64, |a, cell| a.max(cell.risk_max));
    let expected = c.final_risk.iter().fold(0.0f64, |a, r| a.max(*r));
    assert!(
        (reported - expected).abs() < 1e-12,
        "the atlas maxes at {reported} while the report maxes at {expected}"
    );
    assert!(
        c.evidence
            .iter()
            .any(|e| e.channel == aporia_evidence::Channel::Behavioral),
        "this example stopped exercising the retrospective pass"
    );
}

#[test]
fn a_sharp_failure_is_found_and_the_band_contains_it() {
    let m = model(
        "model b \"\" {\n input x in [0.0, 1.0]\n let y = sqrt(x - 0.4)\n require finite(y)\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 1200,
            ..Config::default()
        },
    );
    assert!(!c.findings.is_empty(), "coverage {:?}", c.atlas.coverage());
    let f = &c.findings[0];
    assert!(
        f.representative[0] < 0.4,
        "representative {:?}",
        f.representative
    );
    let band = c
        .atlas
        .bands()
        .into_iter()
        .find(|b| b.axis == 0)
        .expect("a band along the only axis");
    assert!(band.contains(0.4), "band {band:?} misses the transition");
}

#[test]
fn every_strategy_spends_the_budget_it_is_given() {
    let m = model(
        "model c \"\" {\n input x in [0, 1]\n input y in [0, 1]\n let z = x / (y + 0.001)\n require finite(z)\n}\n",
    );
    for s in Strategy::ALL {
        let c = run(
            &m,
            Config {
                budget: 240,
                strategy: s,
                ..Config::default()
            },
        );
        assert!(c.evaluations <= 240, "{s:?} overspent: {}", c.evaluations);
        assert!(c.evaluations >= 200, "{s:?} underspent: {}", c.evaluations);
        assert_eq!(c.records.len() as u64, c.evaluations);
        assert_eq!(c.online_risk.len(), c.records.len());
        assert_eq!(c.final_risk.len(), c.records.len());
        if s != Strategy::Random {
            assert!(!c.probes.pairs.is_empty(), "{s:?} never probed");
        }
    }
}

#[test]
fn decisions_are_logged_and_name_the_family_that_acted() {
    let m = model("model d \"\" {\n input x in [0, 1]\n let y = 1 / x\n require finite(y)\n}\n");
    let c = run(
        &m,
        Config {
            budget: 160,
            probe_every: 0,
            ..Config::default()
        },
    );
    assert!(!c.decisions.is_empty());
    assert!(c.decisions.iter().all(|d| (0.0..=1.0).contains(&d.risk)));
    let families: Vec<Family> = c.decisions.iter().map(|d| d.family).collect();
    assert!(families.contains(&Family::Coverage), "{families:?}");
}

#[test]
fn a_replay_of_a_seed_reproduces_the_whole_campaign() {
    let m = model(
        "model s \"\" {\n input x in [0, 1]\n input y in [0, 1]\n let z = sqrt(x - y)\n require finite(z)\n}\n",
    );
    let cfg = || Config {
        budget: 400,
        seed: 17,
        ..Config::default()
    };
    let a = run(&m, cfg());
    let b = run(&m, cfg());
    assert_eq!(a.evaluations, b.evaluations);
    assert_eq!(a.records.len(), b.records.len());
    let bits = |v: &[f64]| v.iter().map(|f| f.to_bits()).collect::<Vec<u64>>();
    for (x, y) in a.records.items.iter().zip(b.records.items.iter()) {
        assert_eq!(bits(&x.x), bits(&y.x));
        assert_eq!(bits(&x.y), bits(&y.y));
    }
    assert_eq!(bits(&a.online_risk), bits(&b.online_risk));
    assert_eq!(a.atlas.coverage().cells, b.atlas.coverage().cells);
}

#[test]
fn probes_stay_inside_the_declared_domain() {
    let m = model("model p \"\" {\n input x in [0, 1]\n let y = x\n}\n");
    for x in [0.0, 1e-9, 0.5, 1.0] {
        let (moved, step) = perturb(&m, &[x], 0).expect("a probe on the only axis");
        assert!((0.0..=1.0).contains(&moved[0]), "{x} -> {moved:?}");
        assert!(step > 0.0 && step < 1.0, "{step}");
    }
}

#[test]
fn turning_probing_off_costs_exactly_one_evaluation_per_round() {
    let m = model(
        "model n \"\" {\n input x in [0, 1]\n input y in [0, 1]\n let z = x + y\n require finite(z)\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 100,
            probe_every: 0,
            numerical_every: 0,
            strategy: Strategy::Random,
            ..Config::default()
        },
    );
    assert_eq!(c.evaluations, 100);
    assert!(c.probes.pairs.is_empty());
}

#[test]
fn the_numerical_channel_only_appears_when_it_was_paid_for() {
    let m = model("model q \"\" {\n input x in [0, 1]\n let y = x + 1e-8\n}\n");
    let off = run(
        &m,
        Config {
            budget: 120,
            numerical_every: 0,
            ..Config::default()
        },
    );
    assert!(!off.evidence.iter().any(|e| e.channel == Channel::Numerical));
    let on = run(
        &m,
        Config {
            budget: 120,
            numerical_every: 1,
            ..Config::default()
        },
    );
    assert!(
        on.evidence.iter().any(|e| e.channel == Channel::Numerical),
        "f32 vs f64 produced nothing"
    );
}

#[test]
fn a_config_describes_itself_exactly_enough_to_replay() {
    let config = Config::default().json();
    assert_eq!(
        config.get("strategy").and_then(Json::as_str),
        Some("adaptive"),
        "{config:?}"
    );
    assert!(
        config
            .get("atlas")
            .is_some_and(|a| a.get("suspicious_mean").is_some()),
        "the labelling thresholds are part of what the run was: {config:?}"
    );
    assert_eq!(
        config.get("budget").and_then(Json::as_u64),
        Some(4000),
        "{config:?}"
    );
    // The step guard is the field this record existed without, and the one an archive's `exec`
    // block repeats: a run cut off at two million steps is not the run allowed twenty.
    assert_eq!(
        config
            .get("max_steps_per_evaluation")
            .and_then(Json::as_u64),
        Some(20_000_000),
        "{config:?}"
    );
    // Every rate that costs evaluations is named, or a reader cannot tell a channel that found
    // nothing from a channel that was never asked.
    for rate in [
        "probe_every",
        "calibrate_every",
        "numerical_every",
        "differential_every",
        "symmetric_every",
        "refine_every",
    ] {
        assert!(
            config.get(rate).is_some(),
            "{rate} is missing from the recorded configuration"
        );
    }
}

#[test]
fn the_recorded_configuration_names_the_trust_rule_it_labelled_under() {
    // An archive whose atlas block says `min_channels: 1` about a run labelled under a rule that
    // demands two describes the caller's floor and hides the measurement. Both numbers are
    // recorded, plus the name of the rule that decides which of the two was applied.
    let atlas = Config::default()
        .json()
        .get("atlas")
        .cloned()
        .expect("the default configuration records its atlas policy");
    assert_eq!(atlas.get("trust").and_then(Json::as_str), Some("current"));
    assert_eq!(
        atlas.get("min_channels").and_then(Json::as_u64),
        atlas.get("min_channels_required").and_then(Json::as_u64),
        "the current variant applies the declared floor and nothing else"
    );
    assert_eq!(
        atlas.get("blocks_non_finite").and_then(Json::as_bool),
        Some(false)
    );
    // `Config::trust` reads the policy rather than carrying a second copy of the variant, so a
    // configuration cannot state one rule and label under another.
    let cfg = Config {
        policy: aporia_boundary::Trust::BothRules.policy(),
        ..Config::default()
    };
    assert_eq!(cfg.trust(), aporia_boundary::Trust::BothRules);
    let atlas = cfg
        .json()
        .get("atlas")
        .cloned()
        .expect("a variant configuration records its atlas policy");
    assert_eq!(
        atlas.get("trust").and_then(Json::as_str),
        Some("both-trust-rules")
    );
    assert_eq!(atlas.get("min_channels").and_then(Json::as_u64), Some(1));
    assert_eq!(
        atlas.get("min_channels_required").and_then(Json::as_u64),
        Some(2)
    );
    assert_eq!(
        atlas.get("blocks_non_finite").and_then(Json::as_bool),
        Some(true)
    );
}

#[test]
fn first_flagged_is_an_index_and_the_unsafe_side_is_flagged_too() {
    let m = model(
        "model f \"\" {\n input x in [0, 1]\n let y = sqrt(x - 0.5)\n require finite(y)\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 400,
            strategy: Strategy::Stratified,
            ..Config::default()
        },
    );
    let bar = c.config.policy.suspicious_mean;
    let i = c
        .first_flagged
        .expect("a deterministic sweep crosses the boundary");
    assert!(i < c.records.len(), "index {i} out of range");
    assert!(
        c.final_risk[i] >= bar,
        "flagged record {} has risk {}, below the bar",
        c.records.items[i].id,
        c.final_risk[i]
    );
    // The claim that matters is not which record was flagged first — an infinite slope at the
    // edge of a square root is the loudest signal in this model and it sits on the legal side —
    // but that the illegal side is flagged at all.
    assert!(
        c.final_risk
            .iter()
            .enumerate()
            .any(|(j, r)| *r >= bar && c.records.items[j].x[0] < 0.5),
        "nothing on the NaN side of the boundary was flagged"
    );
}

#[test]
fn calibration_and_correlation_are_recorded_for_the_report() {
    let m = model(
        "model k \"\" {\n input x in [0, 1]\n let y = sqrt(x - 0.5)\n require finite(y)\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 300,
            ..Config::default()
        },
    );
    let text = c.calibrator.describe();
    assert!(text.contains('B') && text.contains('P'), "{text}");
    assert!(c.correlation.samples() >= 3 || c.evidence.is_empty());
}

/// A campaign that flags something, at a budget small enough for three tests to share.
fn flagged() -> Campaign {
    let m = model(
        "model s \"\" {\n input x in [0, 1]\n let y = sqrt(x - 0.5)\n require finite(y)\n}\n",
    );
    let c = run(
        &m,
        Config {
            budget: 400,
            strategy: Strategy::Stratified,
            ..Config::default()
        },
    );
    assert!(
        !c.findings.is_empty(),
        "the model the storage tests rely on stopped producing findings"
    );
    c
}

#[test]
fn stored_findings_carry_what_the_campaign_knows_and_nothing_else() {
    let c = flagged();
    let stored = c.stored_findings(|_| None);
    assert_eq!(stored.len(), c.findings.len());
    for (i, (s, f)) in stored.iter().zip(&c.findings).enumerate() {
        assert_eq!(s.index, i as u64, "the index is the report position");
        assert_eq!(s.cell, f.cell);
        assert_eq!(s.bounds, f.bounds);
        assert_eq!(s.representative, f.representative);
        assert_eq!(s.observation, f.observation);
        assert_eq!(s.online_risk, f.online_risk);
        assert_eq!(s.final_risk, f.final_risk);
        assert_eq!(s.samples, f.samples as u64);
        assert!(
            s.case.is_none(),
            "a caller that ran no minimiser stores no case"
        );
        // The label is read back out of the atlas rather than re-derived, which is what keeps the
        // archive's claim about a region in step with the map that region was drawn on.
        let label = c
            .atlas
            .cell(f.cell)
            .map_or("UNKNOWN", |cell| label_text(cell.label));
        assert_eq!(s.label, label);
    }
}

#[test]
fn a_finding_whose_cell_the_atlas_lost_is_stored_as_unknown_not_dropped() {
    let mut c = flagged();
    c.findings
        .push(finding(u32::MAX, &[[0.0, 1.0]], &["phantom"], 0.8));
    let stored = c.stored_findings(|_| None);
    let last = stored.last().expect("the fabricated finding is stored");
    assert_eq!(last.label, "UNKNOWN");
    assert_eq!(last.cell, u32::MAX);
}

#[test]
fn two_callers_of_the_construction_differ_only_in_the_case_they_verified() {
    // The shape of this test is the point: a report and a benchmark harness used to write these
    // fields separately, and the only difference that is supposed to exist between them is the
    // counterexample each was entitled to claim.
    let c = flagged();
    let plain = c.stored_findings(|_| None);
    let reduced = c.stored_findings(|f| Some(format!("x = {}", f.representative[0])));
    assert_eq!(plain.len(), reduced.len());
    for (a, b) in plain.iter().zip(&reduced) {
        assert_eq!(a.case, None);
        assert!(b.case.is_some(), "the caller asked for a case per finding");
        let mut agreed = b.clone();
        agreed.case = None;
        assert_eq!(
            *a, agreed,
            "one campaign produced two different stored findings for cell c{}",
            a.cell
        );
    }
}

/// An execution path that answers a different question than the model's A-IR does. `y = x - 7`
/// is what this "program" computes; the model text says `x * x`, which is why the pair of tests
/// below is informative rather than decorative.
struct Linear {
    calls: usize,
    varies: bool,
    reference: bool,
}

impl Executor for Linear {
    fn execute(&mut self, model: &Model, x: &[f64], _cfg: ExecConfig) -> Outcome {
        self.calls += 1;
        Outcome {
            outputs: x
                .iter()
                .map(|v| v - 7.0)
                .take(model.outputs.len())
                .collect::<Vec<_>>(),
            traces: vec![Vec::new(); model.traces.len()],
            flags: aporia_runtime::value::Flags::default(),
            steps: 0,
            rule_values: Vec::new(),
        }
    }

    fn varies_with_precision(&self) -> bool {
        self.varies
    }

    fn has_reference_path(&self) -> bool {
        self.reference
    }
}

fn square_model() -> Model {
    model("model s \"\" {\n input x in [0, 10]\n let y = x * x\n require y >= 0\n}\n")
}

#[test]
fn the_default_path_is_bit_for_bit_the_interpreter() {
    // Every published number was produced by `run`. If delegating to `run_with` changed the
    // sampling or the accounting by one evaluation, the ladder would silently describe a
    // different driver, so this is checked as equality of the report's own quantities.
    let m = square_model();
    let cfg = Config {
        budget: 240,
        numerical_every: 7,
        differential_every: 11,
        ..Config::default()
    };
    let a = run(&m, cfg.clone());
    let b = run_with(&m, cfg, &mut Interp);
    assert_eq!(a.evaluations, b.evaluations);
    assert_eq!(a.instruction_steps, b.instruction_steps);
    assert_eq!(a.records.len(), b.records.len());
    assert_eq!(a.decisions.len(), b.decisions.len());
    assert_eq!(a.final_risk, b.final_risk);
    assert_eq!(a.findings.len(), b.findings.len());
}

#[test]
fn a_foreign_execution_path_changes_what_the_atlas_says() {
    // The seam is real only if the driver follows it. The same model text, the same seed and the
    // same budget: interpreted, `y = x*x` is never negative and the campaign reports nothing;
    // executed by a program that computes `x - 7`, seven tenths of the domain violates the
    // author's own rule and the campaign has to say so. If the driver had slipped back to the
    // interpreter, this test would fail by reporting a clean map.
    let m = square_model();
    let interpreted = run(
        &m,
        Config {
            budget: 240,
            ..Config::default()
        },
    );
    assert!(
        interpreted.findings.is_empty(),
        "the interpreter path changed"
    );
    let mut engine = Linear {
        calls: 0,
        varies: false,
        reference: false,
    };
    let adapted = run_with(
        &m,
        Config {
            budget: 240,
            ..Config::default()
        },
        &mut engine,
    );
    assert!(
        !adapted.findings.is_empty(),
        "the campaign ignored the executor it was given"
    );
    assert!(
        adapted
            .evidence
            .iter()
            .any(|e| e.channel == Channel::Physical && e.detail.contains("violated")),
        "{:?}",
        adapted
            .evidence
            .iter()
            .map(|e| &e.detail)
            .collect::<Vec<_>>()
    );
    // Every charged evaluation went through the adapter, and only through it: the interpreter was
    // never asked, which is what makes the reported cost honest.
    assert_eq!(engine.calls as u64, adapted.evaluations);
    assert_eq!(adapted.records.len() as u64, adapted.evaluations);
    // A program that counts its work in APORIA's units is the only source of `steps`, and this
    // one does not have any, so the campaign must report 0 rather than borrow the interpreter's.
    assert_eq!(adapted.instruction_steps, 0);
}

#[test]
fn probes_that_cannot_answer_are_not_bought() {
    // Numerical and Differential cost evaluations, and an executor that cannot vary its precision
    // or produce an independent implementation has nothing to say through them. With the rates
    // turned up, an A-IR path spends budget on the extra runs and a foreign path does not: the
    // difference is exactly the probes, and the campaign's decision log shows it.
    let m = square_model();
    let mut quiet = Linear {
        calls: 0,
        varies: false,
        reference: false,
    };
    let foreign = run_with(
        &m,
        Config {
            budget: 200,
            numerical_every: 1,
            differential_every: 1,
            probe_every: 0,
            symmetric_every: 0,
            ..Config::default()
        },
        &mut quiet,
    );
    let interpreted = run(
        &m,
        Config {
            budget: 200,
            numerical_every: 1,
            differential_every: 1,
            probe_every: 0,
            symmetric_every: 0,
            ..Config::default()
        },
    );
    // The foreign path used its whole budget on points of the model, so nothing was spent
    // re-running the same path at another precision.
    assert_eq!(foreign.records.len() as u64, foreign.evaluations);
    assert_eq!(foreign.evaluations, 200);
    assert!(
        !foreign
            .evidence
            .iter()
            .any(|e| e.channel == Channel::Numerical || e.channel == Channel::Differential),
        "a channel that cannot answer was still reported"
    );
    // The interpreted path, with the same budget and rates, spends part of it on probes: fewer
    // placed points, and both channels present.
    assert!(
        interpreted.evaluations == 200,
        "the budget is a cap on both paths"
    );
    assert!(
        (interpreted.records.len() as u64) < interpreted.evaluations,
        "the interpreter should have paid for precision and reference runs"
    );
    assert!(
        interpreted
            .evidence
            .iter()
            .any(|e| e.channel == Channel::Numerical),
        "the capability that exists should still be used"
    );
}

#[test]
fn the_same_seed_and_executor_answer_the_same_twice() {
    let m = square_model();
    let mut first = Linear {
        calls: 0,
        varies: false,
        reference: false,
    };
    let mut second = Linear {
        calls: 0,
        varies: false,
        reference: false,
    };
    let cfg = || Config {
        budget: 160,
        ..Config::default()
    };
    let a = run_with(&m, cfg(), &mut first);
    let b = run_with(&m, cfg(), &mut second);
    assert_eq!(a.final_risk, b.final_risk);
    assert_eq!(a.decisions.len(), b.decisions.len());
    assert_eq!(a.findings.len(), b.findings.len());
    assert_eq!(first.calls, second.calls);
}

/// An in-process stand-in for a program: a beam that deflects backwards beyond 60 N. Declared at
/// module level because a type defined in the middle of a test body reads as an accident.
struct Solver;

impl Executor for Solver {
    fn execute(&mut self, _model: &Model, x: &[f64], _cfg: ExecConfig) -> Outcome {
        let load = x.first().copied().unwrap_or(0.0);
        let deflection = if load > 60.0 { -1.4 } else { 2.1 };
        Outcome {
            outputs: vec![deflection],
            traces: Vec::new(),
            flags: aporia_runtime::value::Flags::default(),
            steps: 0,
            rule_values: Vec::new(),
        }
    }

    fn varies_with_precision(&self) -> bool {
        false
    }

    fn has_reference_path(&self) -> bool {
        false
    }
}

#[test]
fn a_model_declared_external_is_analysed_through_the_program_it_names() {
    // The claim of the whole input boundary in one test: a `.ap` file that declares `output`
    // instead of equations, lowered by the real front end, sampled by the real campaign driver and
    // executed by an in-process program. Nothing about the analysis is special-cased for foreign
    // models -- same acquisition, same rules, same budget accounting -- because if the adapter
    // path got its own weaker analysis, the instrument would stop being one instrument.
    //
    // The program is a beam whose deflection goes negative beyond 60 N of load. The model's own
    // rule says that is not allowed, so the atlas has to find the region, and the region is the
    // program's behaviour, not anything the A-IR computes.
    let m = model(
        "model beam \"\" {\n input load : N in [0, 100]\n output deflection : mm\n require deflection >= 0\n}\n",
    );
    assert!(
        aporia_runtime::needs_adapter(&m),
        "a declared-external model must not be interpretable"
    );

    let adapted = run_with(
        &m,
        Config {
            budget: 240,
            probe_every: 0,
            symmetric_every: 0,
            ..Config::default()
        },
        &mut Solver,
    );
    assert!(
        !adapted.findings.is_empty(),
        "the campaign found nothing wrong with a beam that deflects backwards"
    );
    assert!(
        adapted
            .evidence
            .iter()
            .any(|e| e.channel == Channel::Physical && e.detail.contains("deflection")),
        "{:?}",
        adapted
            .evidence
            .iter()
            .map(|e| e.detail.clone())
            .collect::<Vec<_>>()
    );
    // Part of the space is flagged and part is not: an external model is analysed, not simply
    // refused. The suspicious share should sit near the share of the domain past 60 N.
    let suspicious = adapted.atlas.coverage().suspicious;
    assert!(
        suspicious > 0.0 && suspicious < 0.95,
        "suspicious volume {suspicious} does not look like a region"
    );
    assert!(
        adapted.atlas.coverage().trusted > 0.0,
        "nothing was trusted, so the map says only 'external program'"
    );
    // And the rule oracle still works on it, because a violated rule is violated wherever it
    // fires -- which is what the counterexample minimiser needs from an adapter run.
    let violated = adapted
        .findings
        .iter()
        .any(|f| f.evidence.iter().any(|e| e.channel == Channel::Physical));
    assert!(violated, "no finding was attributed to the model's rule");
}
