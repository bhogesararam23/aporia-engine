use super::*;
use crate::pair::Pair;
use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_runtime::interp::{Outcome, run};
use aporia_runtime::value::ExecConfig;

fn model(text: &str) -> Model {
    let c = compile("t.ap", text);
    assert!(!c.diagnostics.has_errors(), "{}\n{text}", c.diagnostics);
    c.model
}

fn record(model: &Model, id: u64, x: &[f64]) -> Observation {
    let o: Outcome = run(model, x, ExecConfig::default());
    Observation::new(id, x.to_vec(), &o)
}

fn dataset(model: &Model, xs: &[&[f64]]) -> Records {
    let mut r = Records::new();
    for (i, x) in xs.iter().enumerate() {
        r.push(record(model, i as u64, x));
    }
    r
}

#[test]
fn the_levels_sign_is_the_verdict_the_physical_channel_reports() {
    // The two read the same rules by different routes: `level` for a search that must not be given
    // fusion, `constraints` for the report. A point where they disagree about inside or outside
    // would mean the baseline and the instrument were never measuring the same region, and every
    // later comparison between them would be about two different questions.
    let m =
        model("model side \"\" {\n input x in [0.0, 10.0]\n let y = x - 4.0\n require y >= 0\n}\n");
    for i in 0..=20u64 {
        let x = (i as f64) / 2.0;
        let o = record(&m, i, &[x]);
        let fired = !constraints(&m, &o).is_empty();
        let l = level(&m, &o).expect("a declared comparison rule");
        assert_eq!(l < 0.0, fired, "x={x}: level {l}, channel fired {fired}");
    }
}

#[test]
fn a_point_that_stops_being_a_number_is_outside_the_level() {
    let m = model(
        "model root \"\" {\n input x in [0.0, 1.0]\n let y = sqrt(x - 0.4)\n require finite(y)\n}\n",
    );
    assert!(level(&m, &record(&m, 1, &[0.9])).expect("finite rule") > 0.0);
    assert!(level(&m, &record(&m, 2, &[0.1])).expect("finite rule") < 0.0);
}

#[test]
fn the_level_is_the_tightest_rule_rather_than_the_last_one() {
    let m = model(
        "model both \"\" {\n input x in [0.0, 10.0]\n let y = x - 2.0\n let z = 8.0 - x\n require y >= 0\n require z >= 0\n}\n",
    );
    for x in [0.0, 1.0, 9.0, 10.0] {
        let l = level(&m, &record(&m, 0, &[x])).expect("two rules");
        assert!(l < 0.0, "{x} is outside one of the two declared rules: {l}");
    }
    for x in [4.0, 5.0, 6.0] {
        let l = level(&m, &record(&m, 0, &[x])).expect("two rules");
        assert!(l > 0.0, "{x} satisfies both: {l}");
    }
}

#[test]
fn an_approximate_rule_levels_on_its_own_tolerance_band() {
    // `require y ~ 1 within 0.1` declares a band, not a line. A baseline that treated the centre as
    // the level would search for a transition the model never claimed.
    let m = model(
        "model near \"\" {\n input x in [0.0, 2.0]\n let y = x\n require y ~ 1.0 within 0.1\n}\n",
    );
    for x in [1.0, 1.05, 0.95] {
        let o = record(&m, 0, &[x]);
        assert!(level(&m, &o).expect("band") > 0.0, "{x} is inside the band");
        assert!(constraints(&m, &o).is_empty(), "{x} inside but reported");
    }
    for x in [1.2, 0.8] {
        let o = record(&m, 0, &[x]);
        assert!(
            level(&m, &o).expect("band") < 0.0,
            "{x} is outside the band"
        );
        assert!(!constraints(&m, &o).is_empty(), "{x} outside but silent");
    }
}

#[test]
fn a_model_that_declares_no_rule_has_no_level() {
    let m = model("model bare \"\" {\n input x in [0.0, 1.0]\n let y = x * x\n}\n");
    assert!(!declares_level(&m));
    assert_eq!(
        level(&m, &record(&m, 0, &[0.5])),
        None,
        "inventing a level here would be inventing a region"
    );
}

/// A reference reading built by hand, so the two flags can be set independently of the numbers.
fn reference(values: &[f64], steps: u64, budget_exceeded: bool) -> aporia_numerics::Reference {
    aporia_numerics::Reference {
        outputs: values
            .iter()
            .map(|v| aporia_numerics::Dd::from_f64(*v))
            .collect(),
        steps,
        budget_exceeded,
        non_finite: values.iter().any(|v| !v.is_finite()),
    }
}

#[test]
fn an_exhausted_reference_is_reported_as_not_compared() {
    // The reference stopped early, so its outputs are a truncated sum. Comparing that against a
    // finished runtime answer would manufacture either a loud disagreement or a clean bill, and
    // both would be claims about two programs that never both answered.
    let m = model("model part \"\" {\n input x in [0, 10]\n let y = x\n let z = x / 2\n}\n");
    let ev = against_reference(&m, &[7], &[1.0, 0.5], &reference(&[10.0, 5.0], 7, true));
    assert_eq!(
        ev.len(),
        m.outputs.len(),
        "every output was left un-compared"
    );
    for e in &ev {
        assert_eq!(e.channel, Channel::Differential);
        assert_eq!(
            e.magnitude, 0.0,
            "an unanswered question raises no risk: {e:?}"
        );
        assert!(!e.fixed, "not answering is not a fact against the model");
        assert!(e.detail.contains("not compared"), "{}", e.detail);
        assert!(!e.detail.contains("differs between paths"), "{}", e.detail);
    }
}

#[test]
fn one_path_leaving_the_reals_is_a_disagreement_rather_than_silence() {
    let m = model("model lone \"\" {\n input x in [0, 10]\n let y = x\n}\n");
    let ev = against_reference(&m, &[7], &[1.0], &reference(&[f64::NAN], 9, false));
    assert_eq!(
        ev.len(),
        1,
        "the pair was dropped, which reads as agreement"
    );
    assert_eq!(ev[0].channel, Channel::Differential);
    assert!(
        ev[0].fixed,
        "one program producing a number and the other not is a fact"
    );
    // Two programs that both fail to produce a number agree with each other, and divergence is
    // the physical channel's business — that pair stays skipped.
    assert!(
        against_reference(
            &m,
            &[7],
            &[f64::NAN],
            &reference(&[f64::INFINITY], 9, false)
        )
        .is_empty()
    );
}

#[test]
fn a_finished_reference_is_compared_exactly_as_it_was() {
    // The published ladder's differential readings came through this path. Nothing above may
    // change what a finite-versus-finite comparison says, so the distance, the channel and the
    // wording are checked to still be the ones that produced those numbers.
    let m = model("model same \"\" {\n input x in [0, 10]\n let y = x\n}\n");
    let ev = against_reference(&m, &[7], &[1.0], &reference(&[1.001], 9, false));
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].channel, Channel::Differential);
    assert!(
        (ev[0].magnitude - 0.001 / 1.001).abs() < 1e-12,
        "{:?}",
        ev[0].magnitude
    );
    assert!(
        ev[0].detail.contains("differs between paths"),
        "{}",
        ev[0].detail
    );
    assert!(!ev[0].fixed, "a distance is a measurement, not a fact");
    // Bit-level differences are not disagreement, flags or no flags.
    assert!(
        against_reference(
            &m,
            &[7],
            &[1.0],
            &reference(&[f64::from_bits(1.0f64.to_bits() + 1)], 9, false)
        )
        .is_empty()
    );
}

fn pairs(items: &[(u64, u64, u16)]) -> Probes {
    Probes {
        pairs: items
            .iter()
            .map(|(b, p, a)| Pair {
                base: *b,
                perturbed: *p,
                axis: *a,
            })
            .collect(),
        kinds: vec![crate::pair::ProbeKind::Targeted; items.len()],
        axis_step: vec![0.01],
        swaps: Vec::new(),
    }
}

#[test]
fn a_satisfied_rule_produces_nothing() {
    let m = model(
        "model p \"\" {\n input g : m/s^2 in [9.7, 9.9]\n let y = 1.0 / g\n require g > 0\n}\n",
    );
    let o = record(&m, 0, &[9.81]);
    assert!(constraints(&m, &o).is_empty());
}

#[test]
fn a_strict_rule_is_violated_on_its_own_bound() {
    // `require y < 4` does not hold at y = 4, but the distance to the bound is exactly zero there,
    // and a zero magnitude used to be discarded as "nothing fired". The rule has to fire, at a
    // magnitude that says it is as small as a violation can be, and the non-strict form of the same
    // rule has to stay quiet on the same point.
    let strict = model("model s \"\" {\n input x in [0, 8]\n let y = x\n require y < 4\n}\n");
    let at_bound = record(&strict, 0, &[4.0]);
    let ev = constraints(&strict, &at_bound);
    assert_eq!(ev.len(), 1, "the rule holds on its bound by `<`: {ev:?}");
    assert!(
        ev[0].magnitude > 0.0 && ev[0].magnitude <= 1e-12,
        "{}",
        ev[0].magnitude
    );
    assert!(ev[0].fixed, "a rule that fired is a fact");
    let just_inside = record(&strict, 1, &[3.999]);
    assert!(constraints(&strict, &just_inside).is_empty());

    let strict_above = model("model s \"\" {\n input x in [0, 8]\n let y = x\n require y > 4\n}\n");
    assert_eq!(
        constraints(&strict_above, &record(&strict_above, 0, &[4.0])).len(),
        1
    );

    let loose = model("model s \"\" {\n input x in [0, 8]\n let y = x\n require y <= 4\n}\n");
    assert!(constraints(&loose, &record(&loose, 0, &[4.0])).is_empty());
}

#[test]
fn a_violated_rule_reports_how_far_outside_it_the_model_is() {
    let m = model("model n \"\" {\n input x in [-10, 10]\n let y = x\n require y >= 0\n}\n");
    let bad = record(&m, 0, &[-3.0]);
    let ev = constraints(&m, &bad);
    assert_eq!(ev.len(), 1);
    assert!(
        (ev[0].magnitude - 3.0 / 3.0).abs() < 1e-12,
        "{}",
        ev[0].magnitude
    );
    assert_eq!(ev[0].channel, Channel::Physical);
    assert_eq!(ev[0].observations, vec![0]);
}

#[test]
fn a_rule_over_computed_values_is_evaluated_not_skipped() {
    // `require gap < bound` names two intermediate results and no output at all. Resolving rule
    // operands only through the output list made this rule invisible: nothing was reported, on
    // either side of the boundary, which is the worst kind of blindness because it looks like
    // agreement.
    let m = model(
        "model q \"\" {
 input b in [1, 10000]
 let s = b * b
 let gap = s - b * b
 let bound = 0.001
 require gap < bound
}
",
    );
    let nodes = m.rule_nodes();
    assert!(!nodes.is_empty(), "the rule should name computed operands");
    let good = record(&m, 0, &[2.0]);
    assert!(
        constraints(&m, &good).is_empty(),
        "gap is exactly zero, so the rule holds"
    );
    let bad = model(
        "model q2 \"\" {
 input b in [1, 10000]
 let gap = b - 100
 let bound = 5
 require gap < bound
}
",
    );
    let over = record(&bad, 1, &[9000.0]);
    let ev = constraints(&bad, &over);
    assert_eq!(ev.len(), 1, "a computed lhs must still be checked");
    assert_eq!(ev[0].channel, Channel::Physical);
}

#[test]
fn a_finite_rule_fires_on_nan_and_divergence_also_notices() {
    let m = model("model d \"\" {\n input x in [-4, 4]\n let y = sqrt(x)\n require finite(y)\n}\n");
    let o = record(&m, 5, &[-1.0]);
    assert_eq!(constraints(&m, &o).len(), 1);
    assert_eq!(divergence(&m, &o).len(), 1);
}

#[test]
fn an_evaluation_cut_off_at_the_step_budget_is_a_divergence_not_a_result() {
    let m = model("model s \"\" {\n input x in [0, 1]\n let y = x\n}\n");
    let mut o = record(&m, 0, &[0.5]);
    assert!(
        divergence(&m, &o).is_empty(),
        "a finished run has nothing to report"
    );
    o.flags.step_budget = true;
    let d = divergence(&m, &o);
    assert_eq!(d.len(), m.outputs.len());
    assert!(d.iter().all(|e| e.is_fixed() && e.strength == 1.0), "{d:?}");
    assert!(d[0].detail.contains("step budget"), "{}", d[0].detail);
}

#[test]
fn divergence_distinguishes_nan_from_infinity() {
    let m = model("model d \"\" {\n input x in [0, 4]\n let a = ln(x)\n let b = 1 / (x - 2)\n}\n");
    let o = record(&m, 0, &[0.0]);
    let d = divergence(&m, &o);
    assert!(d.iter().any(|e| e.detail.contains("infinite")));
}

#[test]
fn monotonicity_is_measured_over_pairs_not_points() {
    // y = x^2 is not increasing over [-5, 5]; the probe set straddles the turning point.
    let m = model(
        "model s \"\" {\n input x in [-5, 5]\n let y = x * x\n check monotone_up(y wrt x)\n}\n",
    );
    let r = dataset(
        &m,
        &[
            &[-4.0, 0.0, 0.0],
            &[-3.0, 0.0, 0.0],
            &[3.0, 0.0, 0.0],
            &[4.0, 0.0, 0.0],
        ],
    );
    let p = pairs(&[(0, 1, 0), (2, 3, 0)]);
    let ev = relations(&m, &r, &p);
    assert_eq!(ev.len(), 1, "{ev:?}");
    assert_eq!(ev[0].channel, Channel::Behavioral);
    assert!(ev[0].magnitude > 0.0);
}

#[test]
fn a_satisfied_monotonicity_produces_nothing() {
    let m = model(
        "model l \"\" {\n input x in [0, 5]\n let y = 2 * x\n check monotone_up(y wrt x)\n}\n",
    );
    let r = dataset(&m, &[&[0.0], &[1.0], &[2.0], &[3.0]]);
    assert!(relations(&m, &r, &pairs(&[(0, 1, 0), (1, 2, 0), (2, 3, 0)])).is_empty());
}

#[test]
fn a_scaling_relation_recovers_the_declared_exponent() {
    let m = model(
        "model q \"\" {\n input v : m/s in [1, 100]\n let y = v * v\n check scales_as(y wrt v, 2)\n}\n",
    );
    let r = dataset(&m, &[&[10.0], &[20.0], &[40.0]]);
    let ev = relations(&m, &r, &pairs(&[(0, 1, 0), (1, 2, 0)]));
    assert!(
        ev.is_empty(),
        "declared exponent matches: {:?}",
        ev.first().map(|e| &e.detail)
    );

    // The mutant case: the model really scales like v^3 while the declaration says 2.
    let m3 = model(
        "model q \"\" {\n input v : m/s in [1, 100]\n let y = v * v * v\n check scales_as(y wrt v, 2)\n}\n",
    );
    let r3 = dataset(&m3, &[&[10.0], &[20.0], &[40.0]]);
    let ev3 = relations(&m3, &r3, &pairs(&[(0, 1, 0), (1, 2, 0)]));
    assert_eq!(ev3.len(), 1);
    assert!(
        (ev3[0].magnitude - 1.0).abs() < 0.05,
        "{}",
        ev3[0].magnitude
    );
}

#[test]
fn a_conserved_trace_reports_its_drift() {
    let m = model(
        "model h \"\" {\n input dt in [0.001, 0.2]\n input steps : count in [1, 200]\n state x = 1.0\n state v = 0.0\n state e = 1.0\n loop steps {\n advance v = v - x * dt\n advance x = x + v * dt\n advance e = x * x + v * v\n watch e\n }\n let y = x\n check conserved(e, 0.001)\n}\n",
    );
    let r = dataset(&m, &[&[0.15, 50.0]]);
    let ev = relations(&m, &r, &Probes::new());
    assert_eq!(
        ev.len(),
        1,
        "explicit Euler does not conserve energy: {ev:?}"
    );
    assert!(ev[0].magnitude > 1.0);
    assert!(ev[0].detail.contains("drifted"), "{}", ev[0].detail);
}

#[test]
fn a_lipschitz_bound_is_checked_in_units_per_unit() {
    let m = model(
        "model k \"\" {\n input x in [0, 10]\n let y = 5 * x\n check lipschitz(y wrt x, 2)\n}\n",
    );
    let r = dataset(&m, &[&[1.0], &[1.02]]);
    let ev = relations(&m, &r, &pairs(&[(0, 1, 0)]));
    assert_eq!(ev.len(), 1);
    assert!((ev[0].magnitude - 2.5).abs() < 1e-9, "{}", ev[0].magnitude);
}

#[test]
fn a_symmetry_needs_a_deliberate_swap_and_says_so_without_one() {
    let m = model(
        "model z \"\" {\n input a in [0, 10]\n input b in [0, 10]\n let y = a + b\n check symmetric(y wrt (a, b))\n}\n",
    );
    let r = dataset(&m, &[&[1.0, 2.0], &[2.0, 1.0]]);
    // No swap probes recorded: the relation cannot be tested, and guessing would be dishonest.
    assert!(relations(&m, &r, &Probes::new()).is_empty());
    let mut p = Probes {
        pairs: Vec::new(),
        kinds: Vec::new(),
        axis_step: Vec::new(),
        swaps: vec![crate::pair::SwapProbe {
            base: 0,
            swapped: 1,
            pair: [0, 1],
        }],
    };
    assert!(
        relations(&m, &r, &p).is_empty(),
        "a real symmetry is not evidence"
    );
    let m2 = model(
        "model z \"\" {\n input a in [0, 10]\n input b in [0, 10]\n let y = 2 * a + b\n check symmetric(y wrt (a, b))\n}\n",
    );
    let r2 = dataset(&m2, &[&[1.0, 2.0], &[2.0, 1.0]]);
    p.swaps = vec![crate::pair::SwapProbe {
        base: 0,
        swapped: 1,
        pair: [0, 1],
    }];
    let ev = relations(&m2, &r2, &p);
    assert_eq!(ev.len(), 1, "an asymmetric model must be caught");
}

#[test]
fn sensitivity_compares_a_probe_with_the_model_s_own_ordinary_probe() {
    let m = model("model g \"\" {\n input x in [0.1, 10]\n let y = x * x\n}\n");
    // y moves about ten times faster near x = 10 than near x = 1, and the measurement is that
    // difference, not the size of the numbers involved.
    let r = dataset(&m, &[&[1.0], &[1.01], &[10.0], &[10.01]]);
    let ev = sensitivity(&r, &pairs(&[(0, 1, 0), (2, 3, 0)]));
    assert_eq!(
        ev.len(),
        1,
        "{:?}",
        ev.iter().map(|e| &e.detail).collect::<Vec<_>>()
    );
    // Only the steeper pair is above ordinary: slopes 2.01 and 20.01, their median 11.01, so the
    // ratio for the steep one is 1.82 and the shallow one reports nothing.
    assert_eq!(ev[0].channel, Channel::Sensitivity);
    assert!(
        ev[0].magnitude > 0.6 && ev[0].magnitude < 1.0,
        "{}",
        ev[0].magnitude
    );
    assert_eq!(
        ev[0].observations,
        vec![2, 3],
        "the finding belongs to the steep probe, not to every sample that was run"
    );
}

#[test]
fn a_uniformly_amplifying_linear_model_is_not_sensitive() {
    let m = model("model u \"\" {\n input x in [0.1, 10]\n let y = 7 * x\n}\n");
    let r = dataset(&m, &[&[2.0], &[2.02], &[9.0], &[9.02]]);
    assert!(sensitivity(&r, &pairs(&[(0, 1, 0), (2, 3, 0)])).is_empty());
}

#[test]
fn an_output_crossing_zero_at_its_ordinary_rate_is_not_an_amplification() {
    // y = x - 2 has one rate everywhere and passes through zero on the way. Measuring a move
    // against the *instantaneous* value of the output turned the neighbourhood of x = 2 into a
    // gain of hundreds, which is what made a correct projectile suspicious wherever its range
    // vanished. Measuring it against the model's own ordinary slope does not.
    let m = model("model z \"\" {\n input x in [0, 5]\n let y = x - 2\n}\n");
    let r = dataset(&m, &[&[2.0], &[2.001], &[0.1], &[0.2]]);
    let ev = sensitivity(&r, &pairs(&[(0, 1, 0), (2, 3, 0)]));
    assert!(
        ev.is_empty(),
        "{:?}",
        ev.iter().map(|e| &e.detail).collect::<Vec<_>>()
    );
}

#[test]
fn a_frozen_reference_answers_exactly_what_the_campaign_wide_pass_answered() {
    // The single-point query exists so a minimiser can ask about coordinates the search never
    // sampled. If it judged differently from the pass that produced the finding, "this point is
    // still suspicious" would be a different claim in the two places, and a verified
    // counterexample would not be the report's own counterexample. So: same data, same reference,
    // same item, field for field.
    let m = model("model g \"\" {\n input x in [0.1, 10]\n let y = x * x\n}\n");
    let r = dataset(&m, &[&[1.0], &[1.01], &[10.0], &[10.01]]);
    let p = pairs(&[(0, 1, 0), (2, 3, 0)]);
    let wide = sensitivity(&r, &p);
    let reference = slope_reference(&r, &p);
    let one = sensitivity_at(
        r.by_id(2).expect("the steep base was recorded"),
        &[(0, r.by_id(3).expect("the steep probe was recorded"))],
        &reference,
    );
    assert_eq!(
        one.len(),
        1,
        "{:?}",
        one.iter().map(|e| &e.detail).collect::<Vec<_>>()
    );
    assert_eq!(
        one[0], wide[0],
        "the two paths disagree about the same probe"
    );
    // And the shallow probe stays silent under both, so this is equality and not both of them
    // reporting the loudest thing in the set.
    assert!(
        sensitivity_at(
            r.by_id(0).expect("the shallow base was recorded"),
            &[(0, r.by_id(1).expect("the shallow probe was recorded"))],
            &reference
        )
        .is_empty()
    );
}

#[test]
fn a_point_that_was_never_probed_can_still_be_asked_about() {
    // The whole reason for freezing the reference: the candidate is not in the record set, so
    // nothing in the campaign describes it. x = 20 on y = x*x was never sampled, and its slope is
    // far above the ordinary one measured at x = 1.
    let m = model("model g \"\" {\n input x in [0.1, 30]\n let y = x * x\n}\n");
    let r = dataset(&m, &[&[1.0], &[1.01]]);
    let reference = slope_reference(&r, &pairs(&[(0, 1, 0)]));
    let base = record(&m, 100, &[20.0]);
    let moved = record(&m, 101, &[20.02]);
    let ev = sensitivity_at(&base, &[(0, &moved)], &reference);
    assert_eq!(
        ev.len(),
        1,
        "{:?}",
        ev.iter().map(|e| &e.detail).collect::<Vec<_>>()
    );
    assert_eq!(ev[0].observations, vec![100, 101]);
    // Slopes 40.02 near x = 20 against an ordinary 2.01: nineteen times the usual move.
    assert!(
        ev[0].magnitude > 15.0 && ev[0].magnitude < 20.0,
        "{}",
        ev[0].magnitude
    );
}

#[test]
fn a_point_with_no_reference_about_it_is_not_claimed_to_be_sensitive() {
    // Nothing was probed, so there is no ordinary slope, so the channel has no answer -- and the
    // honest answer is silence rather than "this point is fine". A minimiser reads the same
    // absence as "cannot reduce", never as "reduced".
    let m = model("model g \"\" {\n input x in [0.1, 10]\n let y = x * x\n}\n");
    let empty = slope_reference(&Records::new(), &pairs(&[]));
    assert!(empty.is_empty());
    let base = record(&m, 0, &[5.0]);
    let moved = record(&m, 1, &[5.01]);
    assert!(sensitivity_at(&base, &[(0, &moved)], &empty).is_empty());
}

#[test]
fn a_large_disagreement_with_the_reference_can_be_given_a_strength_calibration_cannot_erase() {
    use aporia_numerics::reference::evaluate;
    // Every comparison of this model disagrees by the same 100%, which a median-based scale
    // reads as "typical" and turns into strength 0. Past the precision gap the strength is a
    // property of the size, so it survives `Calibrator::apply`.
    let m = model("model c \"\" {\n input x in [0, 1]\n let s = (1.0e16 + x) - 1.0e16\n}\n");
    let reference = evaluate(&m, &[0.5], 1000);
    let plain = against_reference(&m, &[0], &[0.0], &reference);
    assert!(!plain.is_empty() && plain.iter().all(|e| !e.is_fixed()));
    let mut ev = fix_large_disagreements(plain);
    aporia_evidence::Calibrator::fit(ev.iter()).apply(&mut ev);
    assert!(
        ev.iter().all(|e| e.is_fixed() && e.strength > 0.99),
        "{ev:?}"
    );
    // A gap at the rounding level is left to calibration.
    let tiny = against_reference(&m, &[0], &[0.5], &evaluate(&m, &[0.5], 1000));
    assert!(fix_large_disagreements(tiny).iter().all(|e| !e.is_fixed()));
}

#[test]
fn disagreement_between_two_paths_becomes_evidence() {
    let m = model("model e \"\" {\n input x in [0, 10]\n let y = x\n}\n");
    let ev = differential(&m, &[0, 1], &[1.0, 2.0], &[1.0, 2.5]);
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].channel, Channel::Differential);
    assert!((ev[0].magnitude - 0.2).abs() < 1e-12);
    // Bit-level differences below a couple of ulps are not disagreement.
    assert!(differential(&m, &[0], &[1.0], &[f64::from_bits(1.0f64.to_bits() + 1)]).is_empty());
}

#[test]
fn a_non_finite_pair_is_left_to_the_divergence_channel() {
    let m = model("model f \"\" {\n input x in [0, 10]\n let y = x\n}\n");
    let both_inf = disagreement(
        &m,
        &[0],
        &[f64::INFINITY],
        &[f64::INFINITY],
        Channel::Numerical,
    );
    assert!(both_inf.is_empty());
    let one_inf = disagreement(&m, &[0], &[1.0], &[f64::INFINITY], Channel::Numerical);
    assert!(one_inf.is_empty());
}

#[test]
fn a_smooth_surface_is_not_read_as_a_discontinuity_through_one_axis() {
    // y = a * b * c is smooth everywhere and its projection onto any single axis is a family of
    // parabolas of wildly different heights: sorted by `a` alone, consecutive samples differ in
    // b and c too, and the "biggest step divided by the median step" sensor measured that
    // projection and called it a jump. The sensor is gone; the sharp features a real experiment
    // has are caught by probes, which move one parameter at a time, and by the declared bounds.
    let m = model(
        "model p \"\" {\n input a in [0, 10]\n input b in [0, 10]\n input c in [0, 10]\n let y = a * b * c\n}\n",
    );
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for i in 0..11 {
        for j in 0..11 {
            rows.push(vec![i as f64, j as f64, 3.0]);
        }
    }
    let refs: Vec<&[f64]> = rows.iter().map(std::vec::Vec::as_slice).collect();
    let r = dataset(&m, &refs);
    let ev = inferred_patterns(&m, &r, &Probes::new());
    assert!(
        !ev.iter().any(|e| e.detail.contains("jumps")),
        "{:?}",
        ev.iter().map(|e| &e.detail).collect::<Vec<_>>()
    );
    assert!(
        ev.iter().all(|e| !e.subject.key().contains("continuous")),
        "{:?}",
        ev.iter().map(|e| e.subject.key()).collect::<Vec<_>>()
    );
}

#[test]
fn a_claim_the_data_rejects_is_not_invented_and_then_broken() {
    // y = x * x over a domain either side of zero: half the probes fall, which is what a
    // parabola does, and a sensor that first fits "rising" to this data and then charges the
    // other half with violating it is reporting its own bad fit as a defect in the model.
    let m = model("model w \"\" {\n input x in [-3, 3]\n let y = x * x\n}\n");
    let xs: Vec<f64> = vec![-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0];
    let refs: Vec<&[f64]> = xs.iter().map(std::slice::from_ref).collect();
    let r = dataset(&m, &refs);
    let mut p = Probes::new();
    for i in 0..xs.len() - 1 {
        p.pairs.push(Pair {
            base: i as u64,
            perturbed: (i + 1) as u64,
            axis: 0,
        });
        p.kinds.push(crate::pair::ProbeKind::Targeted);
    }
    p.axis_step = vec![0.01];
    let ev = inferred_patterns(&m, &r, &p);
    assert!(
        !ev.iter().any(|e| e.subject.key().contains("monotone_up")),
        "{:?}",
        ev.iter().map(|e| &e.detail).collect::<Vec<_>>()
    );
}

#[test]
fn an_abrupt_reversal_inside_a_supported_claim_is_evidence() {
    // Rising, rising, rising, rising, and then one pair that falls by three times an ordinary
    // step: the relation is supported by the data everywhere except there, which is the shape of
    // something wrong rather than the shape of the model.
    let m = model("model w \"\" {\n input x in [1, 1.4]\n let y = x * x\n}\n");
    let r = dataset(&m, &[&[1.0], &[1.1], &[1.2], &[1.3], &[1.4]]);
    let p = pairs(&[(0, 1, 0), (1, 2, 0), (2, 3, 0), (3, 4, 0), (4, 0, 0)]);
    let ev = inferred_patterns(&m, &r, &p);
    let found = ev
        .iter()
        .find(|e| e.subject.key().contains("monotone_up"))
        .unwrap_or_else(|| {
            panic!(
                "no monotonicity evidence: {:?}",
                ev.iter().map(|e| &e.detail).collect::<Vec<_>>()
            )
        });
    assert!(found.magnitude > 1.0, "{}", found.magnitude);
    assert_eq!(
        found.observations,
        vec![0, 4],
        "named to the probe that reversed"
    );
}

#[test]
fn a_smooth_monotone_model_produces_no_inferred_violation() {
    let m = model("model s \"\" {\n input x in [0.1, 3]\n let y = ln(x)\n}\n");
    let xs: Vec<f64> = (0..7).map(|i| 0.2 + i as f64 * 0.4).collect();
    let refs: Vec<&[f64]> = xs.iter().map(std::slice::from_ref).collect();
    let r = dataset(&m, &refs);
    let mut p = Probes::new();
    for i in 0..xs.len() - 1 {
        p.pairs.push(Pair {
            base: i as u64,
            perturbed: (i + 1) as u64,
            axis: 0,
        });
        p.kinds.push(crate::pair::ProbeKind::Targeted);
    }
    let ev = inferred_patterns(&m, &r, &p);
    assert!(
        !ev.iter().any(|e| e.subject.key().contains("monotone_up")),
        "{:?}",
        ev.iter().map(|e| &e.detail).collect::<Vec<_>>()
    );
}

#[test]
fn a_nan_is_a_fact_and_not_a_relative_measurement() {
    // Even if every other finding in the experiment is a NaN, that is not evidence that NaN is
    // the expected outcome: the strength must stay at full.
    let m = model(
        "model n \"\" {
 input x in [-4, 4]
 let y = sqrt(x)
 require finite(y)
}
",
    );
    let ev = divergence(&m, &record(&m, 0, &[-1.0]));
    assert_eq!(ev.len(), 1);
    assert!(ev[0].is_fixed(), "{:?}", ev[0]);
    assert_eq!(ev[0].strength, 1.0);
}

#[test]
fn an_approximate_rule_uses_its_tolerance_as_the_scale() {
    let m = model("model a \"\" {\n input x in [0, 2]\n let y = x\n require y ~ 1 within 0.1\n}\n");
    let off = record(&m, 0, &[1.5]);
    let ev = constraints(&m, &off);
    assert_eq!(ev.len(), 1);
    assert!((ev[0].magnitude - 4.0).abs() < 1e-9, "{}", ev[0].magnitude);
    let near = record(&m, 1, &[1.05]);
    assert!(constraints(&m, &near).is_empty());
}

#[test]
fn an_integer_axis_is_not_probed_for_behavioural_patterns() {
    let m = model("model i \"\" {\n input n : count in [1, 10]\n let y = n * 2\n}\n");
    let r = dataset(&m, &[&[1.0], &[2.0], &[3.0]]);
    let p = pairs(&[(0, 1, 0), (1, 2, 0)]);
    assert!(
        !inferred_patterns(&m, &r, &p)
            .iter()
            .any(|e| matches!(e.subject, Subject::Pattern { param: 0, .. }))
    );
}

#[test]
fn probe_ids_are_collected_without_duplicates() {
    let p = pairs(&[(0, 1, 0), (1, 2, 0)]);
    let r = Records::new();
    let ids = observation_ids(&r, &p);
    assert_eq!(ids, vec![0, 1, 2]);
}
