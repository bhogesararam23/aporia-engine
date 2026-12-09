use super::*;
use aporia_dsl::lower::compile;

fn model(src: &str) -> Model {
    let c = compile("t.ap", src);
    assert!(!c.diagnostics.has_errors(), "{}\n{src}", c.diagnostics);
    c.model
}

const SRC: &str =
    "model t \"\" {\n input x in [0, 10]\n input y in [0, 1]\n let z = x * y\n require z < 5\n}\n";

fn truth(regions: &str) -> Truth {
    let text = format!(
        r#"{{"schema":"aporia.truth/1","method":"analytic","fault":"x","regions":{regions},"boundaries":[]}}"#
    );
    Truth::from_json(&Json::parse(&text).unwrap()).unwrap()
}

/// The same reader entry point with a region that carves its envelope — the form E1.1 needs.
fn truth2(regions: &str) -> Truth {
    let text = format!(
        r#"{{"schema":"aporia.truth/2","method":"analytic","fault":"x","regions":{regions},"boundaries":[]}}"#
    );
    Truth::from_json(&Json::parse(&text).unwrap()).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_truth_file_without_a_method_is_refused_not_read_as_analytic() {
    // "analytic" is the strongest claim a ground truth makes. An entry that forgot the field must
    // not be handed it.
    let text = r#"{"schema":"aporia.truth/1","fault":"x","regions":[],"boundaries":[]}"#;
    let error = Truth::from_json(&Json::parse(text).unwrap()).expect_err("no method");
    assert!(error.contains("no `method`"), "{error}");
}

#[test]
fn a_declared_box_contains_exactly_its_own_points() {
    let m = model(SRC);
    let t = truth(r#"[{"reason":"r","axes":{"x":[6,10]}}]"#);
    assert!(t.contains(&m, &[7.0, 0.9]));
    assert!(!t.contains(&m, &[5.0, 0.9]));
    // An axis the region does not name is unconstrained, so y does not affect containment.
    assert!(t.contains(&m, &[7.0, 0.0]));
}

#[test]
fn volumes_are_measured_against_the_declared_domain() {
    let m = model(SRC);
    let t = truth(r#"[{"reason":"r","axes":{"x":[0,5]}}]"#);
    assert!((t.volume_fraction(&m, &t.regions[0]) - 0.5).abs() < 1e-12);
    let both =
        truth(r#"[{"reason":"a","axes":{"x":[0,2.5]}},{"reason":"b","axes":{"x":[5,7.5]}}]"#);
    assert!((both.total_fraction(&m) - 0.5).abs() < 1e-12);
}

#[test]
fn overlap_distinguishes_a_cell_inside_from_a_cell_straddling() {
    let m = model(SRC);
    let t = truth(r#"[{"reason":"r","axes":{"x":[4,6]}}]"#);
    assert!(t.overlaps(&m, &[[0.0, 10.0], [0.0, 1.0]]));
    assert_eq!(t.overlap_fraction(&m, &[[0.0, 10.0]]), 0.2);
    assert_eq!(t.overlap_fraction(&m, &[[5.0, 10.0]]), 0.2);
    assert_eq!(t.overlap_fraction(&m, &[[0.0, 5.0]]), 0.2);
    assert_eq!(t.overlap_fraction(&m, &[[6.0, 10.0]]), 0.0);
    assert_eq!(t.overlap_fraction(&m, &[[4.0, 6.0]]), 1.0);
}

#[test]
fn margin_grows_with_distance_from_the_nearest_region() {
    let m = model(SRC);
    let t = truth(r#"[{"reason":"r","axes":{"x":[4,6]}}]"#);
    assert_eq!(t.margin(&m, &[5.0, 0.5]), 0.0);
    assert!((t.margin(&m, &[2.0, 0.5]) - 0.2).abs() < 1e-12);
}

#[test]
fn a_grid_hits_the_boundaries_of_the_domain() {
    let m = model(SRC);
    let g = grid(&m, 5);
    assert_eq!(g.len(), 25);
    assert_eq!(g[0], vec![0.0, 0.0]);
    assert_eq!(g[24], vec![10.0, 1.0]);
    // The first axis moves fastest, so index 5 is the second step of the second axis with the
    // first back at its low edge.
    assert_eq!(g[5], vec![0.0, 0.25]);
}

#[test]
fn flags_are_read_and_an_unknown_schema_is_refused() {
    let t = truth(r"[]");
    assert!(!t.control);
    let with_flags = Json::parse(
            r#"{"schema":"aporia.truth/1","method":"static","fault":"unit","control":false,"static":true,"regions":[],"boundaries":[]}"#,
        )
        .unwrap();
    let t = Truth::from_json(&with_flags).unwrap();
    assert!(t.static_expected);
    assert_eq!(t.method, "static");
    let bad = Json::parse(r#"{"schema":"aporia.truth/3"}"#).unwrap();
    assert!(Truth::from_json(&bad).is_err());
}

#[test]
fn a_predicate_region_carves_its_envelope() {
    let m = model(SRC);
    // `x + y > 10` inside the full domain: a diagonal that no box on this model describes.
    let t = truth2(r#"[{"reason":"diagonal","axes":{"x":[0,10],"y":[0,1]},"where":"x + y > 10"}]"#);
    assert!(t.has_predicates());
    // Above the line, inside the envelope.
    assert!(t.contains(&m, &[9.5, 0.9]));
    // Below it — a point a box of the same envelope would have claimed.
    assert!(!t.contains(&m, &[1.0, 0.1]));
    // Outside the envelope, the predicate never gets to say yes.
    assert!(!t.contains(&m, &[20.0, 0.9]));
    assert_eq!(t.predicate_vars(), ["x".to_string(), "y".to_string()]);
}

#[test]
fn a_predicate_volume_is_smaller_than_its_envelope_and_stable() {
    let m = model(SRC);
    let t = truth2(r#"[{"reason":"diagonal","axes":{"x":[0,10],"y":[0,1]},"where":"x + y > 10"}]"#);
    let region = &t.regions[0];
    let box_only = truth(r#"[{"reason":"diagonal","axes":{"x":[0,10],"y":[0,1]}}]"#);
    let envelope = box_only.volume_fraction(&m, &box_only.regions[0]);
    let carved = t.volume_fraction(&m, region);
    assert!(
        (envelope - 1.0).abs() < 1e-12,
        "the envelope is the whole domain"
    );
    assert!(carved > 0.0 && carved < envelope, "{carved} of {envelope}");
    // Deterministic: the same lattice answers the same on every call, so no arm of a comparison
    // can be helped or hurt by when the measure was taken.
    assert_eq!(carved, t.volume_fraction(&m, region));
}

#[test]
fn a_predicate_overlap_keeps_the_boxes_meaning_of_a_fraction_of_the_cell() {
    let m = model(SRC);
    let t = truth2(r#"[{"reason":"half","axes":{"x":[0,10],"y":[0,1]},"where":"x + y > 10"}]"#);
    // The whole domain: the share inside the diagonal set, not the share of the envelope.
    let all = t.overlap_fraction(&m, &[[0.0, 10.0], [0.0, 1.0]]);
    assert!(all > 0.0 && all < 1.0, "{all}");
    // A cell entirely under the line overlaps nothing, even though its box touches the envelope.
    let under = t.overlap_fraction(&m, &[[0.0, 1.0], [0.0, 0.1]]);
    assert!(under < 0.05, "a cell below the diagonal reported {under}");
    // A cell the line cuts diagonally: `x + y > 10` over x in [9,10], y in [0.5,1] is true for
    // all of x > 9.5 and for a triangle of the rest, which is 3/4 of the cell. Worked out by hand,
    // because the claim worth pinning is that the sampled answer follows the shape and not the box.
    let cut = t.overlap_fraction(&m, &[[9.0, 10.0], [0.5, 1.0]]);
    assert!(
        (cut - 0.75).abs() < 0.03,
        "a cell straddling the diagonal reported {cut}, expected 0.75"
    );
    assert!(
        t.overlaps(&m, &[[0.0, 1.0], [0.0, 0.1]]),
        "the envelope test stays conservative"
    );
}

#[test]
fn a_predicate_that_cannot_say_is_refused_before_it_is_measured() {
    let m = model(SRC);
    // Undefined everywhere: a region that never answers must not be scored as an empty one.
    let nowhere =
        truth2(r#"[{"reason":"nan","axes":{"x":[0,10],"y":[0,1]},"where":"0 / (x - x) > 1"}]"#);
    assert!(nowhere.regions[0].undefined_in(&m, &[[0.0, 10.0], [0.0, 1.0]], 32));
    // A `0/0` sitting exactly on the envelope edge is *not* on the midpoint lattice — the sampling
    // deliberately never lands on an edge — which is why the verification grid asks the same
    // question at the points it does hit. (`1/0` would be infinity, which is a real answer.)
    let edge =
        truth2(r#"[{"reason":"pole","axes":{"x":[0,10],"y":[0,1]},"where":"0 / (y - 1.0) > 1"}]"#);
    assert!(
        !edge.regions[0].undefined_in(&m, &[[0.0, 10.0], [0.0, 1.0]], 32),
        "the measure lattice samples midpoints and must not pretend to have seen the edge"
    );
    assert!(
        edge.predicate_undefined_at(&m, &[0.0, 1.0]),
        "the grid, which does hit the edge, has to report the pole"
    );
    // A region that never divides by zero answers the same question honestly.
    let safe =
        truth2(r#"[{"reason":"pole","axes":{"x":[0,10],"y":[0,1]},"where":"x / (y + 1.0) > 1"}]"#);
    assert!(!safe.regions[0].undefined_in(&m, &[[0.0, 10.0], [0.0, 1.0]], 32));
    assert!(!safe.predicate_undefined_at(&m, &[0.0, 1.0]));
}

#[test]
fn a_where_under_the_box_schema_is_refused_not_read_as_its_envelope() {
    // The silent version of this bug would widen every curved region to its box and flatter all
    // nine metrics that read one, so the refusal has to be the reader's, not the audit's.
    let text = r#"{"schema":"aporia.truth/1","method":"analytic","fault":"x","regions":[{"reason":"r","axes":{"x":[0,10]},"where":"x > 5"}],"boundaries":[]}"#;
    let error = Truth::from_json(&Json::parse(text).unwrap())
        .expect_err("a truth/1 file cannot declare a predicate");
    assert!(error.contains("aporia.truth/2"), "{error}");
}

#[test]
fn a_predicate_region_without_an_envelope_is_refused() {
    // Without a box the measure would have no bounded lattice to sample.
    let text = r#"{"schema":"aporia.truth/2","method":"analytic","fault":"x","regions":[{"reason":"r","axes":{},"where":"x > 5"}],"boundaries":[]}"#;
    let error = Truth::from_json(&Json::parse(text).unwrap())
        .expect_err("an unbounded region is not declarable");
    assert!(error.contains("envelope"), "{error}");
}

#[test]
fn a_malformed_predicate_is_refused_with_the_region_named() {
    let text = r#"{"schema":"aporia.truth/2","method":"analytic","fault":"x","regions":[{"reason":"r","axes":{"x":[0,10]},"where":"sqrt(x) > 5"}],"boundaries":[]}"#;
    let error =
        Truth::from_json(&Json::parse(text).unwrap()).expect_err("no calls in this language");
    assert!(error.contains("region 0"), "{error}");
}

#[test]
fn a_missing_axis_envelope_is_refused_rather_than_defaulted() {
    // The old reader dropped a region whose `axes` was absent, silently shrinking the claim; the
    // count of declared regions is a metric input, so a dropped region is a changed experiment.
    let text = r#"{"schema":"aporia.truth/1","method":"analytic","fault":"x","regions":[{"reason":"r","boundaries":[]}],"boundaries":[]}"#;
    let error = Truth::from_json(&Json::parse(text).unwrap()).expect_err("a region needs its axes");
    assert!(error.contains("region 0"), "{error}");
}

#[test]
fn a_region_without_a_reason_is_refused() {
    // 0037's audit gate promised this one. A region whose author states no claim is a box that
    // will be scored as if it were an answer, so the reader refuses rather than defaulting it to
    // an empty string the report would print as nothing.
    let text = r#"{"schema":"aporia.truth/1","method":"analytic","fault":"x","regions":[{"axes":{"x":[0,10]}}],"boundaries":[]}"#;
    let error = Truth::from_json(&Json::parse(text).unwrap())
        .expect_err("a region without a reason declares nothing");
    assert!(error.contains("reason"), "{error}");
}

#[test]
fn a_non_finite_region_bound_is_refused() {
    // An open edge is not a bounded region: the lattice would have no span to divide, and the
    // unbounded domain's own refusal is a static entry's business, not a swept region's.
    for bound in ["\"Infinity\"", "\"-Infinity\"", "\"NaN\"", "1e999"] {
        let text = format!(
            r#"{{"schema":"aporia.truth/1","method":"analytic","fault":"x","regions":[{{"reason":"r","axes":{{"x":[0,{bound}]}}}}],"boundaries":[]}}"#
        );
        let error = Truth::from_json(&Json::parse(&text).unwrap())
            .err()
            .unwrap_or_else(|| panic!("{bound} was read as a region bound"));
        assert!(error.contains("not finite"), "{error}");
    }
}

#[test]
fn a_union_counts_two_regions_that_tile_a_cell_once_each() {
    let m = model(SRC);
    let tiled = truth(r#"[{"reason":"a","axes":{"x":[0,5]}},{"reason":"b","axes":{"x":[5,10]}}]"#);
    let domain = &[[0.0, 10.0], [0.0, 1.0]];
    // The whole cell is untrustworthy, because both halves are declared. The per-region maximum
    // that `localised` is decided on reports one tile of it, and keeps doing so: this is the
    // quantity a volume decomposition needs and that history does not use.
    assert_eq!(tiled.union_overlap(&m, domain), Some(1.0));
    assert_eq!(tiled.overlap_fraction(&m, domain), 0.5);
    // A leaf sitting wholly inside one of the tiles is fully untrustworthy too: the share is of the
    // cell, which is what makes the four label columns add up to the region instead of to a mean.
    assert_eq!(
        tiled.union_overlap(&m, &[[0.0, 5.0], [0.0, 1.0]]),
        Some(1.0)
    );
    assert_eq!(
        tiled.union_overlap(&m, &[[2.0, 7.0], [0.0, 1.0]]),
        Some(1.0)
    );
    assert_eq!(
        tiled.union_overlap(&m, &[[6.0, 8.0], [0.0, 1.0]]),
        Some(1.0)
    );
}

#[test]
fn overlapping_regions_are_counted_once_and_a_nested_one_adds_nothing() {
    let m = model(SRC);
    let domain = &[[0.0, 10.0], [0.0, 1.0]];
    let crossing =
        truth(r#"[{"reason":"a","axes":{"x":[2,8]}},{"reason":"b","axes":{"x":[4,10]}}]"#);
    // 2..8 union 4..10 is 2..10: eight tenths of the axis, not twelve tenths clamped to ten and not
    // the six tenths a maximum gives a cell that straddles the middle.
    assert_eq!(crossing.union_overlap(&m, domain), Some(0.8));
    assert_eq!(crossing.overlap_fraction(&m, domain), 0.6);
    let nested = truth(r#"[{"reason":"a","axes":{"x":[2,8]}},{"reason":"b","axes":{"x":[3,4]}}]"#);
    assert_eq!(nested.union_overlap(&m, domain), Some(0.6));
    // The order the declarations sit in cannot move the answer, so no entry's score depends on how
    // its truth file was typed.
    let flipped =
        truth(r#"[{"reason":"b","axes":{"x":[4,10]}},{"reason":"a","axes":{"x":[2,8]}}]"#);
    assert_eq!(
        flipped.union_overlap(&m, domain),
        crossing.union_overlap(&m, domain)
    );
}

#[test]
fn a_region_touching_a_cell_at_its_face_covers_none_of_it() {
    let m = model(SRC);
    let left = truth(r#"[{"reason":"a","axes":{"x":[0,5]}}]"#);
    // The envelope test is deliberately conservative — it says these two meet — and the measure
    // that follows it has to say the meeting has no extent.
    assert!(left.overlaps(&m, &[[5.0, 10.0], [0.0, 1.0]]));
    assert_eq!(
        left.union_overlap(&m, &[[5.0, 10.0], [0.0, 1.0]]),
        Some(0.0)
    );
    // A leaf with no extent of its own overlaps nothing, which is the convention the per-region
    // clip already keeps rather than a division that happens to land on zero.
    assert_eq!(left.union_overlap(&m, &[[5.0, 5.0], [0.0, 1.0]]), Some(0.0));
}

#[test]
fn a_union_of_one_box_is_the_box_it_was_always_measured_against() {
    let m = model(SRC);
    let one = truth(r#"[{"reason":"a","axes":{"x":[4,6]}}]"#);
    for cell in [
        vec![[0.0, 10.0], [0.0, 1.0]],
        vec![[4.0, 6.0], [0.0, 1.0]],
        vec![[5.0, 10.0], [0.0, 1.0]],
        vec![[6.0, 10.0], [0.0, 1.0]],
        vec![[3.0, 4.5], [0.0, 1.0]],
    ] {
        assert_eq!(
            one.union_overlap(&m, &cell),
            Some(one.overlap_fraction(&m, &cell)),
            "{cell:?}"
        );
    }
}

#[test]
fn a_region_naming_nothing_the_model_declares_covers_nothing() {
    let m = model(SRC);
    let nowhere = truth(r#"[{"reason":"a","axes":{"z":[0,10]}}]"#);
    // `clipped` treats an unresolved name as no constraint on that axis and refuses a region that
    // resolves nowhere, so the union has to agree: an unconstrained region would otherwise claim
    // the whole domain through a typo.
    assert_eq!(
        nowhere.union_overlap(&m, &[[0.0, 10.0], [0.0, 1.0]]),
        Some(0.0)
    );
}

#[test]
fn a_carved_union_is_sampled_and_answers_the_same_twice() {
    let m = model(SRC);
    let domain = &[[0.0, 10.0], [0.0, 1.0]];
    let diagonal = truth2(r#"[{"reason":"d","axes":{"x":[0,10],"y":[0,1]},"where":"x + y > 10"}]"#);
    let boxed = truth2(
        r#"[{"reason":"d","axes":{"x":[0,10],"y":[0,1]},"where":"x + y > 10"},
               {"reason":"b","axes":{"x":[0,2]}}]"#,
    );
    let carved = diagonal
        .union_overlap(&m, domain)
        .expect("a lattice this size is measured");
    assert!(carved > 0.0 && carved < 1.0, "{carved}");
    assert_eq!(
        Some(carved),
        diagonal.union_overlap(&m, domain),
        "not deterministic"
    );
    let with_box = boxed.union_overlap(&m, domain).expect("same lattice");
    // The box x in [0,2] lies under the diagonal everywhere, so the two are disjoint and the union
    // is their sum. The sum is not `carved + 0.2`: on the midpoint lattice a column counts only when
    // its centre is inside the bound, so six of thirty-two columns count, which is 0.1875. Stating
    // the lattice's own arithmetic here is the point — a carved region's union share is an estimate
    // with a declared resolution, and a test that asserted 0.2 would be asserting otherwise.
    let columns = 6.0f64 / LATTICE_PER_AXIS as f64;
    assert!(
        (with_box - (carved + columns)).abs() < 1e-12,
        "{with_box} against {carved} plus {columns}"
    );
    assert!(with_box > carved);
}

#[test]
fn a_decomposition_too_large_to_enumerate_is_refused_not_estimated() {
    // Two regions that each name all ten axes put four interior cuts on every one of them, so the
    // domain decomposes into five intervals to a power of ten — nine and a half million elementary
    // boxes, past the bound this build will spend on one cell's geometry.
    let m = model(
        "model wide \"\" {\n  input a in [0, 1]\n  input b in [0, 1]\n  input c in [0, 1]\n  \
             input d in [0, 1]\n  input e in [0, 1]\n  input f in [0, 1]\n  input g in [0, 1]\n  \
             input h in [0, 1]\n  input i in [0, 1]\n  input j in [0, 1]\n  let z = a + b + c + d + e \
             + f + g + h + i + j\n  require z < 5\n}\n",
    );
    let t = Truth::from_json(
        &Json::parse(&declared_boxes(m.params.len(), [0.1, 0.2, 0.3, 0.4])).unwrap(),
    )
    .unwrap();
    let cell: Vec<[f64; 2]> = (0..m.params.len()).map(|_| [0.0, 1.0]).collect();
    assert_eq!(t.union_overlap(&m, &cell), None, "the bound has to refuse");
    assert_eq!(
        t.union_overlap_at(&m, &cell, LATTICE_PER_AXIS),
        None,
        "and it refuses the same way whatever lattice is named, because a box union never samples"
    );
}

#[test]
fn a_four_dimensional_union_is_exact_rather_than_sampled() {
    // The same declaration on four axes is 625 elementary boxes, and two disjoint unit-cornered
    // boxes of side 0.1 cover exactly 2e-4 of the domain. Stating the number, rather than
    // "nonzero", is what says the decomposition sums extents instead of counting lattice points.
    let m = model(
        "model four \"\" {\n  input a in [0, 1]\n  input b in [0, 1]\n  input c in [0, 1]\n  \
             input d in [0, 1]\n  let z = a + b + c + d\n  require z < 2\n}\n",
    );
    let t = Truth::from_json(
        &Json::parse(&declared_boxes(m.params.len(), [0.1, 0.2, 0.3, 0.4])).unwrap(),
    )
    .unwrap();
    let cell: Vec<[f64; 2]> = (0..m.params.len()).map(|_| [0.0, 1.0]).collect();
    let share = t.union_overlap(&m, &cell).expect("measured");
    assert!((share - 0.0002).abs() < 1e-12, "{share}");
    // A leaf inside neither box is zero and not a refusal, and one inside both boxes' band is
    // exactly the part of them it holds.
    let outside: Vec<[f64; 2]> = (0..m.params.len()).map(|_| [0.5, 0.6]).collect();
    assert_eq!(t.union_overlap(&m, &outside), Some(0.0));
    let across: Vec<[f64; 2]> = (0..m.params.len()).map(|_| [0.15, 0.35]).collect();
    // 0.15..0.2 from the first box and 0.3..0.35 from the second: a side of 0.05 on every axis,
    // over a leaf of side 0.2.
    let share = t.union_overlap(&m, &across).expect("measured");
    let expected = 2.0 * (0.05f64).powi(4) / (0.2f64).powi(4);
    assert!(
        (share - expected).abs() < 1e-15,
        "{share} against {expected}"
    );
}

#[test]
fn a_domain_is_measured_in_the_bounds_the_atlas_partitions() {
    let m = model(SRC);
    assert_eq!(domain_bounds(&m), vec![[0.0, 10.0], [0.0, 1.0]]);
    let discrete = model(
        "model t \"\" {\n  input scheme in {1, 2, 4, 8}\n  let z = scheme\n  require z < 3\n}\n",
    );
    assert_eq!(domain_bounds(&discrete), vec![[1.0, 8.0]]);
    assert!((axis_width(&discrete, 0) - 7.0).abs() < 1e-12);
    let t = truth(r#"[{"reason":"r","axes":{"scheme":[4,8]}}]"#);
    // The same 4/7 the volume fraction gives, read off the union path instead of the envelope.
    let share = t
        .union_overlap(&discrete, &domain_bounds(&discrete))
        .expect("one axis, two cut points");
    assert!((share - 4.0 / 7.0).abs() < 1e-12, "{share}");
}

/// Two regions that each name the first `arity` axes (`a`, `b`, …), the first spanning
/// `bounds[0]..bounds[1]` and the second `bounds[2]..bounds[3]`, as a `/1` truth document.
fn declared_boxes(arity: usize, bounds: [f64; 4]) -> String {
    let names: Vec<String> = (0..arity)
        .map(|i| ((b'a' + i as u8) as char).to_string())
        .collect();
    let span = |lo: f64, hi: f64| {
        let parts: Vec<String> = names
            .iter()
            .map(|name| format!("\"{name}\":[{lo},{hi}]"))
            .collect();
        format!("{{{}}}", parts.join(","))
    };
    format!(
        r#"{{"schema":"aporia.truth/1","method":"analytic","fault":"x","regions":[{{"reason":"r1","axes":{}}},{{"reason":"r2","axes":{}}}]}}"#,
        span(bounds[0], bounds[1]),
        span(bounds[2], bounds[3])
    )
}

#[test]
fn a_discrete_axis_is_measured_in_the_space_the_atlas_partitions() {
    // The atlas bounds a Choices axis by its declared values and splits that span, so a region
    // bound and a cell bound have to be compared in the same space. Counting choices instead of
    // spanning them made every fraction on a discrete axis a ratio of a length to a number.
    let m = model(
        "model t \"\" {\n  input scheme in {1, 2, 4, 8}\n  input dt in [0, 1]\n  \
                       let z = scheme * dt\n  require z < 1\n}\n",
    );
    assert!(
        (axis_width(&m, 0) - 7.0).abs() < 1e-12,
        "1 through 8 spans 7"
    );
    let t = truth(r#"[{"reason":"r","axes":{"scheme":[4,8]}}]"#);
    // 4..8 over 1..8 is 4/7 of the axis, not 2 of 4 choices.
    assert!(
        (t.volume_fraction(&m, &t.regions[0]) - 4.0 / 7.0).abs() < 1e-12,
        "{}",
        t.volume_fraction(&m, &t.regions[0])
    );
}
