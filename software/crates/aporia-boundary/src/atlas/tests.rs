
use super::*;
use aporia_ir::Dimension;
use aporia_ir::{NumType, Param, Ty};

fn model1d(lo: f64, hi: f64) -> Model {
    let mut m = Model::new("one");
    m.params.push(Param {
        name: "x".into(),
        ty: Ty {
            num: NumType::F64,
            dim: Dimension::dimensionless(),
        },
        domain: Domain::Interval { lo, hi },
        to_si: 1.0,
        doc: String::new(),
    });
    m
}

fn modelnd(n: usize) -> Model {
    let mut m = Model::new("many");
    for i in 0..n {
        m.params.push(Param {
            name: format!("p{i}"),
            ty: Ty {
                num: NumType::F64,
                dim: Dimension::dimensionless(),
            },
            domain: Domain::Interval {
                lo: -(i as f64 + 1.0),
                hi: i as f64 + 1.0,
            },
            to_si: 1.0,
            doc: String::new(),
        });
    }
    m
}

#[test]
fn a_new_atlas_is_one_unknown_cell() {
    let a = Atlas::new(&model1d(0.0, 1.0), Policy::default());
    assert_eq!(a.cells.len(), 1);
    assert_eq!(a.root().label, Label::Unknown);
    assert_eq!(a.coverage().unknown, 1.0);
    assert_eq!(a.coverage().resolved(), 0.0);
}

#[test]
fn samples_accumulate_into_cell_statistics() {
    let mut a = Atlas::new(&model1d(0.0, 1.0), Policy::default());
    a.record(&[0.1], 0.0, 0b1);
    a.record(&[0.9], 0.8, 0b10);
    let c = a.cell(0).unwrap();
    assert_eq!(c.samples, 2);
    assert!((c.mean_risk() - 0.4).abs() < 1e-12);
    assert!((c.risk_max - 0.8).abs() < 1e-12);
    assert_eq!(c.channels, 0b11);
}

#[test]
fn a_cell_needs_samples_before_it_can_be_trusted() {
    let p = Policy::default();
    let mut c = a_cell(vec![[0.0, 1.0]]);
    c.risk_max = 0.0;
    c.risk_sum = 0.0;
    c.samples = 1;
    assert_eq!(
        p.classify(&c),
        Label::Unknown,
        "one sample is not a verdict"
    );
    c.samples = 4;
    c.measured = 0b00010;
    assert_eq!(
        p.classify(&c),
        Label::Trusted,
        "a sensor looked, and found nothing: that is what TRUSTED means"
    );
    // The *evidence* mask earns nothing, and must not: a clean cell has no evidence by
    // definition, so judging trust on which channels spoke would leave every clean region of
    // every model UNKNOWN for the rest of the run.
    c.measured = 0;
    c.channels = 0b11111;
    assert_eq!(
        p.classify(&c),
        Label::Unknown,
        "a cell no sensor was applied to is not a trusted one, whatever it heard"
    );
}

#[test]
fn a_peak_failure_makes_a_cell_suspicious_even_when_averaged_away() {
    let p = Policy::default();
    let mut c = a_cell(vec![[0.0, 1.0]]);
    c.samples = 100;
    c.risk_sum = 0.1;
    c.risk_max = 0.9;
    // The peak has to belong to an evaluation, and a single loud channel is only a lead (see
    // [`Policy::suspicious_channels`]), so this cell's narrow failure is one two channels saw at
    // the same point: what the aggregate `risk_max` is standing in for.
    c.points = vec![Point {
        observation: 7,
        x: vec![0.42],
        risk: 0.9,
        channels: 0b10010,
        measured: 0b10010,
        fact: false,
    }];
    assert!(c.mean_risk() < p.suspicious_mean, "the mean looks calm");
    assert_eq!(p.classify(&c), Label::Suspicious);
}

#[test]
fn splitting_halves_the_longest_normalised_axis() {
    let mut a = Atlas::new(&model1d(0.0, 1.0), Policy::default());
    a.record(&[0.5], 0.9, 0b1);
    let children = a.split(0).expect("splits");
    assert_eq!(children.len(), 2);
    assert_eq!(a.cell(children[0]).unwrap().bounds[0], [0.0, 0.5]);
    assert_eq!(a.cell(children[1]).unwrap().bounds[0], [0.5, 1.0]);
    assert_eq!(a.cell(children[0]).unwrap().depth, 1);
    // An earlier contract ("a child starts with no evidence") is what broke the atlas: refining
    // then wiped every label, so a campaign could make itself entirely UNKNOWN by splitting.
    // The contract now is that measurements move to the child that contains them, which is why
    // the total across the two children has to equal what the parent saw.
    assert_eq!(a.cell(children[0]).unwrap().samples, 1);
    assert_eq!(
        children
            .iter()
            .map(|id| a.cell(*id).unwrap().samples)
            .sum::<u32>(),
        1,
        "a point must land in exactly one child"
    );
}

#[test]
fn an_unmeasurable_reading_is_never_reported_as_trusted() {
    // The trap: every comparison against NaN is false, so a cell whose `risk_sum` was poisoned by
    // one non-finite score failed the `flagged` test, passed the sample and channel tests, and fell
    // out of the bottom of `classify` as `Trusted` — a clean bill of health issued for want of
    // information. `fuse` keeps scores finite, so this is the guard for a caller that did not.
    let p = Policy::default();
    let mut c = a_cell(vec![[0.0, 1.0]]);
    c.samples = 8;
    c.measured = 0b11111;
    c.channels = 0b11111;
    c.risk_sum = 8.0 * 0.01;
    c.risk_max = 0.01;
    assert_eq!(p.classify(&c), Label::Trusted, "the clean case first");
    c.risk_sum = f64::NAN;
    assert_eq!(
        p.classify(&c),
        Label::Unknown,
        "a cell that cannot state its mean was called clean"
    );
    // The same through the atlas itself, because the label a reader sees is assigned by `relabel`
    // walking real recorded points.
    let mut a = Atlas::new(&model1d(0.0, 1.0), Policy::default());
    for i in 0..8 {
        a.record(&[i as f64 / 7.0], f64::NAN, 0b11111);
    }
    a.relabel();
    assert_eq!(
        a.cell(0).map(|c| c.label),
        Some(Label::Unknown),
        "the atlas trusted a domain it could not score"
    );
    // An infinite risk is a different thing: an extreme value, read as flagged.
    let mut c = a_cell(vec![[0.0, 1.0]]);
    c.samples = 8;
    c.measured = 0b11111;
    c.channels = 0b11111;
    c.risk_sum = f64::INFINITY;
    c.risk_max = f64::INFINITY;
    c.points = vec![Point {
        observation: 0,
        x: vec![0.5],
        risk: f64::INFINITY,
        channels: 0b11111,
        measured: 0b11111,
        fact: true,
    }];
    assert_eq!(
        p.classify(&c),
        Label::Suspicious,
        "an infinite risk is a loud one, not a missing one"
    );
}

#[test]
fn refinement_grows_the_atlas_only_around_interest() {
    let mut a = Atlas::new(
        &model1d(0.0, 1.0),
        Policy {
            min_samples: 1,
            ..Policy::default()
        },
    );
    for i in 0..8 {
        a.record(&[i as f64 / 7.0], if i > 5 { 0.9 } else { 0.0 }, 0b1);
    }
    a.relabel();
    let grown = a.refine();
    assert!(grown > 0, "the suspicious half must be split");
    assert!(a.leaves.len() > 1);
}

#[test]
fn one_channels_opinion_holds_a_cell_at_unknown_and_a_fact_does_not() {
    // The remaining false positives after every measurement fix were single-channel sensitivity
    // readings of regions that really are ill-conditioned and contain no defect. A loud
    // measurement is a lead; SUSPICIOUS is something else.
    let p = Policy::default();
    let mut c = a_cell(vec![[0.0, 1.0]]);
    c.samples = 6;
    c.risk_sum = 6.0 * 0.95;
    c.risk_max = 0.95;
    c.points = vec![Point {
        observation: 1,
        x: vec![0.5],
        risk: 0.95,
        channels: 0b10000,
        measured: 0b10000,
        fact: false,
    }];
    assert_eq!(
        p.classify(&c),
        Label::Unknown,
        "one channel at full strength is not a finding"
    );
    // Two channels agreeing about the same evaluation is a finding.
    c.points[0].channels = 0b10010;
    assert_eq!(p.classify(&c), Label::Suspicious);
    // And a fact clears the bar alone: a rule that fired is not an opinion.
    c.points[0].channels = 0b00010;
    c.points[0].fact = true;
    assert_eq!(
        p.classify(&c),
        Label::Suspicious,
        "a fired rule needs no second voice"
    );
    // Two channels that spoke about *different* evaluations do not corroborate each other.
    c.points[0].fact = false;
    c.points[0].channels = 0b00010;
    c.points.push(Point {
        observation: 2,
        x: vec![0.7],
        risk: 0.95,
        channels: 0b10000,
        measured: 0b10000,
        fact: false,
    });
    c.samples = 12;
    c.risk_sum = 12.0 * 0.95;
    assert_eq!(
        p.classify(&c),
        Label::Unknown,
        "the cell heard two channels, but never about the same evaluation"
    );
}

#[test]
fn a_single_point_does_not_drill_the_atlas_to_the_depth_limit() {
    // Measured, before the sample requirement was applied to every branch of `refine`: one
    // suspicious leaf was split anyway, so a single NaN drilled to `max_depth`, the atlas of a
    // one-dimensional model grew to 881 leaves holding one evaluation each at a 640 budget, no
    // leaf ever reached the four samples a TRUSTED needs, nothing was trusted, no two labelled
    // cells disagreed, and a model with one known boundary reported no band at all.
    let mut a = Atlas::new(&model1d(0.0, 1.0), Policy::default());
    // A NaN: an absolute fact, which is what makes it suspicious on one channel's word.
    a.record_point(Point {
        observation: 0,
        x: vec![0.9],
        risk: 1.0,
        channels: 0b00010,
        measured: 0b00010,
        fact: true,
    });
    a.relabel();
    let root = a.leaves[0];
    assert_eq!(
        a.cell(root).unwrap().label,
        Label::Suspicious,
        "one fact is still a fact: a label does not need four samples"
    );
    assert_eq!(
        a.refine(),
        0,
        "a cell measured once cannot be resolved by cutting it in half"
    );
    for i in 0..3 {
        a.record(&[0.85 + i as f64 * 0.01], 1.0, 0b1);
    }
    a.relabel();
    assert!(
        a.refine() > 0,
        "the same suspicious cell with enough samples is worth splitting"
    );
}

#[test]
fn refinement_stops_at_the_depth_limit() {
    let mut a = Atlas::new(
        &model1d(0.0, 1.0),
        Policy {
            max_depth: 1,
            min_samples: 1,
            ..Policy::default()
        },
    );
    for _ in 0..4 {
        a.record(&[0.5], 0.9, 0b1);
    }
    a.relabel();
    let first = a.refine();
    assert!(first > 0);
    let second = a.refine();
    assert_eq!(second, 0, "a leaf at max_depth must not keep splitting");
}

#[test]
fn a_boundary_between_two_labels_becomes_a_band() {
    let mut a = Atlas::new(
        &model1d(0.0, 1.0),
        Policy {
            min_samples: 1,
            // This test is about which pairs of cells make a band, not about how many channels a
            // label needs; the corroboration rule is exercised in
            // `one_channels_opinion_holds_a_cell_at_unknown_and_a_fact_does_not`.
            suspicious_channels: 1,
            ..Policy::default()
        },
    );
    for i in 0..4 {
        a.record(&[i as f64 / 3.0], 0.0, 0b1);
        a.record(&[0.6 + i as f64 / 10.0], 0.9, 0b1);
    }
    a.relabel();
    a.refine();
    // A split child begins with no evidence, so it has to be sampled again before it can
    // disagree with its neighbour. Refining without re-sampling gives empty cells, not a
    // boundary — which is the correct behaviour and easy to get wrong in a test.
    a.record(&[0.25], 0.0, 0b1);
    a.record(&[0.75], 0.9, 0b1);
    a.relabel();
    let bands = a.bands();
    assert!(
        !bands.is_empty(),
        "no band found, coverage {:?}",
        a.coverage()
    );
    assert_eq!(bands[0].axis, 0);
    assert!(bands[0].hi >= bands[0].lo);
    assert!(bands[0].contains(0.5), "band {:?}", bands[0]);
}

#[test]
fn a_band_shrinks_as_the_atlas_refines() {
    let truth = 0.55;
    let mut a = Atlas::new(
        &model1d(0.0, 1.0),
        Policy {
            min_samples: 1,
            // About partition resolution, not about how many channels a label needs.
            suspicious_channels: 1,
            ..Policy::default()
        },
    );
    let feed = |a: &mut Atlas, n: usize| {
        for i in 0..n {
            let x = i as f64 / (n - 1) as f64;
            a.record(&[x], if x >= truth { 0.9 } else { 0.0 }, 0b1);
        }
    };
    feed(&mut a, 8);
    a.relabel();
    a.refine();
    feed(&mut a, 8);
    a.relabel();
    let coarse = a
        .bands()
        .into_iter()
        .find(|b| b.axis == 0)
        .expect("one band");
    assert!(coarse.contains(truth), "the band lost the real transition");
    let mut width = coarse.width();
    for _ in 0..5 {
        a.refine();
        feed(&mut a, 16);
        a.relabel();
        let band = a
            .bands()
            .into_iter()
            .find(|b| b.axis == 0)
            .expect("still one band");
        assert!(band.contains(truth), "refinement lost the transition");
        width = band.width();
    }
    assert!(
        width <= coarse.width(),
        "refinement widened the band: {} -> {}",
        coarse.width(),
        width
    );
    // The facing edges are the tight claim, and they should close in on the truth.
    let band = a.bands().remove(0);
    assert!(
        band.facing[0] <= truth + 1e-9 && band.facing[1] >= truth - 1e-9,
        "facing edges {:?} do not bracket {truth}",
        band.facing
    );
}

#[test]
fn an_unexplored_axis_produces_no_boundary() {
    let mut a = Atlas::new(&model1d(0.0, 1.0), Policy::default());
    a.record(&[0.5], 0.0, 0b1);
    a.relabel();
    assert!(a.bands().is_empty());
}

#[test]
fn the_atlas_works_in_twelve_dimensions() {
    let m = modelnd(12);
    let mut a = Atlas::new(
        &m,
        Policy {
            min_samples: 1,
            ..Policy::default()
        },
    );
    let inside: Vec<f64> = (0..12).map(|i| (i as f64 + 1.0) * 0.1).collect();
    a.record(&inside, 0.8, 0b1);
    a.relabel();
    a.refine();
    assert!(a.leaves.len() > 1, "a 12-dimensional cell must still split");
    let csv = a.to_csv();
    assert!(csv.contains("lo11,hi11"), "{}", &csv[..csv.len().min(200)]);
}

#[test]
fn relative_size_partitions_the_space() {
    let mut a = Atlas::new(&model1d(0.0, 4.0), Policy::default());
    a.record(&[1.0], 0.0, 0b1);
    let kids = a.split(0).unwrap();
    let sum: f64 = kids
        .iter()
        .map(|id| a.cell(*id).unwrap().relative_size(a.root()))
        .sum();
    assert!((sum - 1.0).abs() < 1e-12, "{sum}");
}

#[test]
fn a_measurement_outside_every_leaf_is_counted_rather_than_absorbed() {
    // The failure this guards against was silent: before the count existed, a point that no leaf
    // contained was filed under cell 0, which after the first split is not a leaf at all, so the
    // measurement disappeared from `coverage().samples`, from the labels and from the findings while
    // the run went on reporting an atlas as if it had used every evaluation it had paid for.
    let mut a = Atlas::new(
        &model1d(0.0, 1.0),
        Policy {
            min_samples: 1,
            ..Policy::default()
        },
    );
    for x in [0.1, 0.3, 0.7, 0.9] {
        a.record(&[x], 0.9, 0b1);
    }
    a.relabel();
    a.refine();
    a.relabel();
    assert!(
        a.leaves.len() > 1,
        "this test needs a partition with more than one leaf"
    );
    assert_eq!(a.coverage().unplaced, 0, "every point above is inside");

    // A point outside the declared domain, and a coordinate that is not a number at all: both fall
    // in no leaf, and `contains` is false for NaN by comparison rather than by special case.
    a.record(&[1.5], 0.9, 0b1);
    a.record(&[f64::NAN], 0.9, 0b1);
    assert_eq!(a.coverage().unplaced, 2);
    // Counted, and still not part of any leaf's evidence: that is the whole point of the number.
    let placed: u32 = a
        .leaf_ids()
        .iter()
        .map(|id| a.cell(*id).map_or(0, |c| c.samples))
        .sum();
    assert_eq!(a.coverage().samples, placed);
    assert_eq!(
        a.coverage().samples,
        4,
        "the two stray points are not in it"
    );
}

#[test]
fn a_discrete_axis_is_bounded_in_the_values_its_points_carry() {
    // This asserted the opposite until the two spaces were found to disagree: the sampler hands
    // back an option value (`to_parameters` returns 8.0 for this domain), so a root bounded in
    // indices claimed `[0, 3]` while every point carried 1, 2, 4 or 8 -- and the points above 3
    // belonged to no leaf at all. Measured on a model with a four-way choice axis, 38 of 120
    // recorded evaluations were sitting in the root cell that had stopped being a leaf, so they
    // appeared in neither the labels nor the coverage nor a finding.
    let mut m = Model::new("choice");
    m.params.push(Param {
        name: "method".into(),
        ty: Ty {
            num: NumType::I64,
            dim: Dimension::dimensionless(),
        },
        domain: Domain::Choices(vec![1.0, 2.0, 4.0, 8.0]),
        to_si: 1.0,
        doc: String::new(),
    });
    let a = Atlas::new(&m, Policy::default());
    assert_eq!(
        a.root().bounds[0],
        [1.0, 8.0],
        "the axis is bounded where its points are"
    );
    // Every option is inside the partition, including the extremes, and a value between options --
    // what an axis probe produces -- is inside too rather than orphaned.
    for value in [1.0, 2.0, 4.0, 8.0, 3.5, 7.999_7] {
        assert!(
            a.root().contains(&[value]),
            "{value} falls outside the root cell"
        );
    }
    // And bisecting still terminates, which was the reason index space was chosen in the first
    // place. Value space keeps it: a numeric interval over discrete samples splits like any other.
    let mut a = Atlas::new(
        &m,
        Policy {
            min_samples: 1,
            ..Policy::default()
        },
    );
    for value in [1.0, 2.0, 4.0, 8.0] {
        a.record(&[value], if value > 3.0 { 0.9 } else { 0.05 }, 0b1);
    }
    a.relabel();
    a.refine();
    a.relabel();
    assert!(
        a.leaves.len() > 1,
        "refinement could not split a discrete axis"
    );
    let placed = a
        .leaf_ids()
        .iter()
        .filter(|id| a.cell(**id).is_some_and(|c| c.samples > 0))
        .count();
    assert!(placed > 0, "no leaf holds a measurement");
    assert_eq!(
        a.coverage().samples,
        4,
        "a recorded point fell out of the partition"
    );
}

#[test]
fn csv_has_one_row_per_leaf_and_names_the_bounds() {
    let mut a = Atlas::new(
        &model1d(0.0, 1.0),
        Policy {
            min_samples: 1,
            ..Policy::default()
        },
    );
    a.record(&[0.2], 0.9, 0b1);
    a.relabel();
    a.refine();
    let csv = a.to_csv();
    let rows: Vec<&str> = csv.lines().collect();
    assert!(rows[0].starts_with("cell,depth,label"), "{}", rows[0]);
    assert_eq!(rows.len() - 1, a.leaves.len());
}

#[test]
fn the_permitted_partition_is_the_tree_the_split_rule_builds() {
    // The claim a load-time reachability check rests on: this is the partition the atlas is
    // permitted to build, so a region none of these boxes can enclose is a region the atlas cannot
    // localise whatever the evidence says.
    let model = model1d(0.0, 1.0);
    let policy = Policy {
        max_depth: 3,
        ..Policy::default()
    };
    let cells = Atlas::permitted_partition(&model, policy).expect("depth 3 is inside the cap");
    // A full binary tree to depth d holds 2^(d+1) - 1 cells.
    assert_eq!(
        cells.len(),
        (1 << 4) - 1,
        "fifteen boxes, three levels of bisection"
    );
    assert!(
        cells.iter().all(|c| usize::from(c.depth) <= 3),
        "a permitted cell sits past the depth cap"
    );
    let root = &cells[0];
    assert_eq!(root.depth, 0);
    assert_eq!(root.bounds, vec![[0.0, 1.0]]);
    let deepest: Vec<&Cell> = cells.iter().filter(|c| c.depth == 3).collect();
    assert_eq!(deepest.len(), 8, "eight finest intervals");
    for cell in &deepest {
        assert!((cell.width(0) - 0.125).abs() < 1e-12, "{}", cell.width(0));
    }
    // And the finest level tiles the domain: no gap and no overlap, which is what "partition" means
    // and what a coverage fraction added over leaves relies on.
    let sum: f64 = deepest.iter().map(|c| c.relative_size(root)).sum::<f64>();
    assert!(
        (sum - 1.0).abs() < 1e-12,
        "the deepest cells cover {sum} of the domain"
    );
}

#[test]
fn the_permitted_partition_halves_the_longest_normalised_axis_and_pin_the_tie() {
    // Normalised, not raw: a model whose second axis is declared ten times wider than its first is
    // still bisected on the *first*, because both axes start at full extent and the tie goes to the
    // last maximum of `max_by`. That tie-break is not decoration — the reachability class of a
    // region depends on which axis is cut first, so a reader who wants to recompute a class needs
    // this exact behaviour, and this test is where it is written down.
    let mut model = Model::new("wide");
    for (name, lo, hi) in [("a", 0.0f64, 1.0f64), ("b", 0.0f64, 1000.0f64)] {
        model.params.push(Param {
            name: name.into(),
            ty: Ty {
                num: NumType::F64,
                dim: Dimension::dimensionless(),
            },
            domain: Domain::Interval { lo, hi },
            to_si: 1.0,
            doc: String::new(),
        });
    }
    let policy = Policy {
        max_depth: 2,
        ..Policy::default()
    };
    let cells = Atlas::permitted_partition(&model, policy).expect("depth 2 is small");
    let level1: Vec<&Cell> = cells.iter().filter(|c| c.depth == 1).collect();
    assert_eq!(level1.len(), 2);
    // The root's tie resolved to the second axis, so the first bisection halves `b` and leaves `a`.
    for cell in &level1 {
        assert_eq!(
            cell.bounds[0],
            [0.0, 1.0],
            "the tie did not fall on the second axis"
        );
        assert_eq!(
            cell.width(1),
            500.0,
            "the first split did not halve the second axis"
        );
    }
    // Its children, whose second axis is now at half extent and first axis still full, must be cut
    // on the *first* axis even though it is the narrower one in raw units: the rule is about how
    // much of each declared domain a cell still spans, not about how large the numbers are.
    let level2: Vec<&Cell> = cells.iter().filter(|c| c.depth == 2).collect();
    assert_eq!(level2.len(), 4);
    for cell in &level2 {
        assert_eq!(
            cell.width(0),
            0.5,
            "the second split did not halve the first axis"
        );
        assert_eq!(
            cell.width(1),
            500.0,
            "the second split moved the wrong axis"
        );
    }
    // Deterministic: the same model and policy enumerate the same boxes in the same order, twice.
    let again = Atlas::permitted_partition(&model, policy).expect("and again");
    assert_eq!(again.len(), cells.len());
    for (a, b) in again.iter().zip(&cells) {
        assert_eq!(a.bounds, b.bounds, "the enumeration is not deterministic");
        assert_eq!(a.depth, b.depth);
    }
}

#[test]
fn a_cell_that_cannot_be_bisected_ends_the_branch() {
    // A degenerate axis has no strictly interior midpoint, so `split` declines, and the permitted
    // partition is the root alone: exactly the atlas a run would be stuck with. A reachability
    // question about such a domain has to be answered from this, not from a lattice someone drew
    // somewhere else.
    let model = model1d(0.0, 0.0);
    let cells = Atlas::permitted_partition(&model, Policy::default()).expect("one cell is finite");
    assert_eq!(cells.len(), 1, "a point-sized domain cannot be subdivided");
    assert_eq!(cells[0].bounds, vec![[0.0, 0.0]]);
    // A choice axis holding one value is the same case in the other vocabulary.
    let mut discrete = Model::new("one-choice");
    discrete.params.push(Param {
        name: "method".into(),
        ty: Ty {
            num: NumType::I64,
            dim: Dimension::dimensionless(),
        },
        domain: Domain::Choices(vec![3.0, 3.0]),
        to_si: 1.0,
        doc: String::new(),
    });
    let cells =
        Atlas::permitted_partition(&discrete, Policy::default()).expect("one cell is finite");
    assert_eq!(
        cells.len(),
        1,
        "a choice set spanning nothing cannot be subdivided"
    );
}

#[test]
fn a_partition_too_deep_to_enumerate_is_refused_rather_than_run_out() {
    // The cap is the difference between a check that answers and a check that hangs. Depth 20 in one
    // dimension is 2,097,151 boxes, past the admitted ceiling, so the caller gets a refusal and a
    // reachability question it cannot answer — which the harness reports as a named failure instead
    // of as a verdict about the region.
    let model = model1d(0.0, 1.0);
    let deep = Policy {
        max_depth: 20,
        ..Policy::default()
    };
    assert_eq!(
        Atlas::permitted_partition(&model, deep),
        None,
        "the enumerator walked a tree it was never going to finish"
    );
    // And the frozen depth is four orders inside the cap, so this refusal is a guard and not a limit
    // anyone working here will meet.
    let frozen = Policy::default();
    let cells = Atlas::permitted_partition(&model, frozen).expect("the frozen depth enumerates");
    assert_eq!(cells.len(), (1 << 13) - 1, "8,191 boxes at depth 12");
    assert!(cells.len() < Atlas::PARTITION_CELL_CAP);
}

fn a_cell(bounds: Vec<[f64; 2]>) -> Cell {
    Cell {
        bounds,
        id: 0,
        depth: 0,
        samples: 0,
        risk_sum: 0.0,
        risk_max: 0.0,
        label: Label::Unknown,
        channels: 0,
        facts: 0,
        measured: 0,
        points: Vec::new(),
    }
}

/// Cells whose label every variant has to be able to state: the clean case, the under-sampled
/// case, the one-channel-silence case, the corroboration case, and the two ways a reading can
/// leave the real numbers without tripping the flag bar.
fn a_table() -> Vec<Cell> {
    let quiet = || {
        let mut c = a_cell(vec![[0.0, 1.0]]);
        c.samples = 8;
        c.measured = 0b11111;
        c.channels = 0;
        c.risk_sum = 8.0 * 0.01;
        c.risk_max = 0.01;
        c.points = (0..8)
            .map(|i| Point {
                observation: i,
                x: vec![0.1 * (f64::from(i as u32) + 1.0)],
                risk: 0.01,
                channels: 0b10,
                measured: 0b11111,
                fact: false,
            })
            .collect();
        c.recompute();
        c.label = Label::Unknown;
        c
    };
    let mut one_channel = quiet();
    for p in &mut one_channel.points {
        p.measured = 0b00010;
    }
    one_channel.recompute();
    let mut under_sampled = quiet();
    under_sampled.points.truncate(3);
    under_sampled.recompute();
    let mut negative_infinity = quiet();
    negative_infinity.points.push(Point {
        observation: 99,
        x: vec![0.5],
        risk: f64::NEG_INFINITY,
        channels: 0b10,
        measured: 0b11111,
        fact: false,
    });
    negative_infinity.recompute();
    let mut poisoned = quiet();
    poisoned.points.push(Point {
        observation: 98,
        x: vec![0.6],
        risk: f64::NAN,
        channels: 0b10,
        measured: 0b11111,
        fact: false,
    });
    poisoned.recompute();
    let mut loud = quiet();
    loud.points.push(Point {
        observation: 97,
        x: vec![0.7],
        risk: 0.95,
        channels: 0b10010,
        measured: 0b11111,
        fact: false,
    });
    loud.recompute();
    vec![
        quiet(),
        one_channel,
        under_sampled,
        negative_infinity,
        poisoned,
        loud,
    ]
}

#[test]
fn the_current_variant_is_the_committed_rule_and_not_a_restatement_of_it() {
    // The requirement E1.3b puts on this enum: naming today's rule must reproduce today's
    // numbers. Every cell in the table is classified twice — once by the plain default policy, as
    // it has been since before the variant existed, and once by `Trust::Current` through the new
    // path — and a difference is a changed measurement wearing an old name.
    let before = Policy {
        trust: Trust::Current,
        ..Policy::default()
    };
    let committed = Policy::default();
    assert_eq!(before, committed, "a default policy is the current variant");
    for cell in a_table() {
        assert_eq!(
            committed.classify(&cell),
            before.classify(&cell),
            "the variant path moved a label under the default variant"
        );
    }
    // The effective bar is the stricter of the two numbers, and under `Current` the variant adds
    // nothing to it: `min_channels` still means exactly what it meant.
    assert_eq!(committed.min_channels_required(), committed.min_channels);
    assert!(!committed.blocks_non_finite());
}

#[test]
fn a_variant_names_the_two_rules_that_can_stop_a_trusted_and_nothing_else() {
    let table = a_table();
    let clean = &table[0];
    assert_eq!(Policy::default().classify(clean), Label::Trusted);
    for variant in [
        Trust::MinChannelsTwo,
        Trust::NonFiniteBlocksTrust,
        Trust::BothRules,
    ] {
        let policy = variant.policy();
        // A leaf measured by five channels is unaffected by the channel floor, and a leaf whose
        // readings are all real is unaffected by the non-finite rule. Nothing here touches a
        // suspicious cell: the variants refuse trust, they do not manufacture evidence.
        assert_eq!(policy.classify(clean), Label::Trusted, "{variant:?}");
        assert_eq!(policy.classify(&table[5]), Label::Suspicious);
    }
    // The channel rule: one sensor's silence is enough for `Current` and not for the two variants
    // that ask for two.
    let one = &table[1];
    assert_eq!(one.measured.count_ones(), 1);
    assert_eq!(Policy::default().classify(one), Label::Trusted);
    for variant in [Trust::MinChannelsTwo, Trust::BothRules] {
        assert_eq!(
            variant.policy().classify(one),
            Label::Unknown,
            "{variant:?} should not trust a leaf one channel was applied to"
        );
    }
    for variant in [Trust::Current, Trust::NonFiniteBlocksTrust] {
        assert_eq!(variant.policy().classify(one), Label::Trusted);
    }
    // The non-finite rule, on the cell that is reachable rather than theoretical: a `-inf`
    // reading leaves `risk_max` at 0.01 because the fold starts there, keeps the mean below the
    // bar, and so was trusted — which is the mechanism 0029 named and 0038 found in the trace.
    let negative = &table[3];
    assert!(negative.points.iter().any(|p| !p.risk.is_finite()));
    assert!(
        negative.risk_max.is_finite(),
        "this test is about a leaf whose aggregates hide the reading"
    );
    assert_eq!(Policy::default().classify(negative), Label::Trusted);
    for variant in [Trust::NonFiniteBlocksTrust, Trust::BothRules] {
        assert_eq!(
            variant.policy().classify(negative),
            Label::Unknown,
            "{variant:?} should refuse to trust a leaf holding a non-real reading"
        );
    }
    // A NaN is already refused by the aggregate guard, so this variant adds no second route to the
    // same answer — stated because a reader would otherwise expect it to.
    assert_eq!(Policy::default().classify(&table[4]), Label::Unknown);
    assert_eq!(
        Trust::BothRules.policy().classify(&table[4]),
        Label::Unknown
    );
}

#[test]
fn a_non_finite_reading_is_counted_in_the_one_leaf_that_holds_it() {
    // E1.3b's third secondary metric is the count of non-real readings per row, because a variant
    // that refused trust in a leaf holding nothing non-finite refused it for some other reason.
    // The number has to come from the same partition the labels come from, so this builds one
    // rather than handing `classify` a cell it never saw.
    let mut a = Atlas::new(&model1d(0.0, 1.0), Policy::default());
    for i in 1..=2 {
        a.record(&[0.1 * f64::from(i)], 0.01, 0b11111);
    }
    for i in 6..=9 {
        a.record(&[0.1 * f64::from(i)], 0.01, 0b11111);
    }
    assert_eq!(
        a.non_finite_readings(),
        0,
        "a quiet partition has nothing to block"
    );
    let children = a.split(0).expect("the root splits in two");
    // `refine` does this bookkeeping; `split` on its own leaves the parent in the leaf list, and a
    // test that forgot it would be measuring a partition no run ever has.
    a.leaves = children.clone();
    assert_eq!(
        a.non_finite_readings(),
        0,
        "splitting moves readings between leaves, it does not create them"
    );
    let at = children[1] as usize;
    a.cells[at].points[0].risk = f64::NEG_INFINITY;
    a.cells[at].recompute();
    assert_eq!(
        a.non_finite_readings(),
        1,
        "one reading left the real numbers"
    );
    // The leaf the count names is the leaf the variant acts on, and the rule in force since 0036
    // does not act on it: the fold starts at zero and the mean is below the bar, so the aggregates
    // hide the reading and the cell was trusted.
    assert_eq!(Policy::default().classify(&a.cells[at]), Label::Trusted);
    assert_eq!(
        Trust::NonFiniteBlocksTrust.policy().classify(&a.cells[at]),
        Label::Unknown
    );
    // Refining carries the reading into the child that contains it and leaves the parent's copy
    // behind, so walking the leaves counts the evidence once where walking the cells would count it
    // once per generation that held it.
    let grandchildren = a.split(children[1]).expect("the poisoned leaf splits");
    a.leaves = vec![children[0], grandchildren[0], grandchildren[1]];
    assert_eq!(a.non_finite_readings(), 1, "one reading, in one leaf");
}

#[test]
fn a_trust_variant_has_one_name_and_refuses_a_fifth() {
    for variant in Trust::ALL {
        assert_eq!(Trust::parse(variant.name()), Some(variant));
    }
    // `names()` is derived from `name()` in the enum's own order rather than written out again
    // beside it, so a refusal can never list a vocabulary the parser has stopped accepting.
    assert_eq!(
        Trust::names().to_vec(),
        Trust::ALL.iter().map(|v| v.name()).collect::<Vec<_>>()
    );
    // One name per variant: two variants under one word would make an arm's identity a guess.
    let mut unique: Vec<&str> = Trust::names().to_vec();
    unique.sort_unstable();
    let count = unique.len();
    unique.dedup();
    assert_eq!(count, unique.len(), "two trust variants share a name");
    // The names a frozen protocol uses, spelled here once so a typo in a protocol file is a
    // refusal rather than a silently different experiment.
    assert_eq!(Trust::parse("current"), Some(Trust::Current));
    assert_eq!(Trust::parse("min-channels-2"), Some(Trust::MinChannelsTwo));
    assert_eq!(
        Trust::parse("non-finite-blocks-trust"),
        Some(Trust::NonFiniteBlocksTrust)
    );
    assert_eq!(Trust::parse("both-trust-rules"), Some(Trust::BothRules));
    for wrong in [
        "",
        "Current",
        "min_channels_2",
        "min-channels-3",
        "nonfinite-blocks-trust",
        "both",
        "trust-default",
    ] {
        assert_eq!(
            Trust::parse(wrong),
            None,
            "{wrong:?} is not in the vocabulary"
        );
    }
    // Four variants, and each is a different rule except where the conjunction is defined to
    // repeat one: two rules that each halve an over-claim are not one rule that halves it twice,
    // so `Both` is not derivable from the other two and stays its own name.
    assert_eq!(Trust::ALL.len(), 4);
    assert_eq!(
        Trust::BothRules.min_channels_floor(),
        Trust::MinChannelsTwo.min_channels_floor()
    );
    assert!(Trust::BothRules.blocks_non_finite());
}

#[test]
fn a_variant_never_reads_a_region_into_the_label() {
    // The prohibition E1.3b states as an instrument requirement: `classify` decides from cell
    // statistics. This asserts the shape of the thing rather than its behaviour, because a
    // `Cell` that gained a truth reference would pass every other test in this file and make the
    // experiment measure the answer key.
    let p = Policy::default();
    let c = a_cell(vec![[0.0, 1.0]]);
    let label: Label = p.classify(&c);
    let _ = label;
    // Every field a variant can consult is one the atlas maintains for its own reasons.
    let mut cell = c.clone();
    cell.samples = 4;
    cell.measured = 0b1;
    cell.risk_sum = 0.0;
    cell.risk_max = 0.0;
    assert_eq!(
        p.classify(&cell),
        Label::Trusted,
        "4 samples, 1 channel, quiet"
    );
    cell.points = vec![Point {
        observation: 0,
        x: vec![0.5],
        risk: 0.0,
        channels: 0,
        measured: 0b1,
        fact: false,
    }];
    assert_eq!(
        p.classify(&cell),
        Label::Trusted,
        "a point with no evidence in it does not change the answer"
    );
}

// ---- the resolution axis: what a leaf's *scale* has to do with before it is certified ----

/// Quiet evaluations spread over a model's space, so a partition can be built without any evidence
/// of a fault in it. `hot` indexes carry a risk high enough to make their cell suspicious, which is
/// how a test gets a partition that has actually split without resorting to the demand rule.
fn spread(model: &Model, count: usize, hot: bool) -> Vec<Point> {
    let spans: Vec<[f64; 2]> = model
        .params
        .iter()
        .map(|p| match &p.domain {
            Domain::Interval { lo, hi } => [*lo, *hi],
            Domain::Choices(v) => {
                let first = v.first().copied().unwrap_or(0.0);
                [
                    v.iter().fold(first, |acc, x| acc.min(*x)),
                    v.iter().fold(first, |acc, x| acc.max(*x)),
                ]
            }
        })
        .collect();
    (0..count)
        .map(|i| {
            // A van der Corput-ish walk: every axis gets a different irrational step, so the points
            // land in different cells rather than all on one line.
            let x: Vec<f64> = spans
                .iter()
                .enumerate()
                .map(|(a, [lo, hi])| {
                    let t = (i as f64 * (0.618_033_988_7 + a as f64 * 0.137)).fract();
                    lo + t * (hi - lo)
                })
                .collect();
            let risk = if hot && i % 7 == 0 { 0.9 } else { 0.0 };
            Point {
                observation: i as u64,
                x,
                risk,
                channels: 0b1,
                measured: 0b1,
                fact: false,
            }
        })
        .collect()
}

fn filled(model: &Model, policy: Policy, points: &[Point]) -> Atlas {
    let mut atlas = Atlas::new(model, policy);
    for p in points {
        atlas.record(&p.x, p.risk, p.measured);
    }
    atlas.relabel();
    atlas
}

/// The settling loop `aporia_search` runs once a campaign is over: label from the finished evidence,
/// then let the partition settle, then label again.
fn settle(mut atlas: Atlas, points: &[Point], rounds: usize) -> Atlas {
    atlas.remeasure(points);
    for _ in 0..rounds {
        if atlas.refine() == 0 {
            break;
        }
    }
    atlas.relabel();
    atlas
}

#[test]
fn a_quiet_leaf_too_coarse_to_certify_is_provisional_and_not_unknown() {
    let model = modelnd(2);
    let points = spread(&model, 20, false);

    // The committed semantics: sampled, measured, unflagged — and certified, whatever its size.
    let current = filled(&model, Policy::default(), &points);
    assert_eq!(current.root().label, Label::Trusted);

    // The withholding rule sees the same leaf, with the same statistics, and declines.
    let withheld = filled(
        &model,
        Policy {
            resolution: Resolution::Withhold,
            ..Policy::default()
        },
        &points,
    );
    assert_eq!(withheld.root().label, Label::Provisional);
    let coverage = withheld.coverage();
    assert_eq!(
        coverage.trusted, 0.0,
        "certification was withheld, not lost"
    );
    assert_eq!(coverage.unknown, 0.0, "and it did not become unmeasurable");
    assert_eq!(coverage.provisional, 1.0);
    // Neither resolved nor a gap in the evidence, which is the whole claim of the state.
    assert_eq!(coverage.resolved(), 0.0);
    assert_eq!(
        coverage.trusted + coverage.provisional + coverage.unknown + coverage.suspicious,
        1.0,
        "the four volumes are a partition of the domain"
    );
}

#[test]
fn withholding_certification_moves_no_cell_and_splits_no_leaf() {
    // The freeze's control claim: arms A and C differ only in what the atlas says about the cells it
    // already has. Without this, a fall in certified volume could be a fall in where the search went,
    // and the comparison would be about trajectories rather than about semantics.
    let model = modelnd(2);
    // Evidence that does split the partition, so "the same cells" is a non-trivial claim: some leaves
    // here are suspicious, their neighbours are not, and bands exist between them.
    let points = spread(&model, 64, true);
    let current = settle(Atlas::new(&model, Policy::default()), &points, 6);
    let withheld = settle(
        Atlas::new(
            &model,
            Policy {
                resolution: Resolution::Withhold,
                ..Policy::default()
            },
        ),
        &points,
        6,
    );

    assert!(
        current.cells.len() > 2,
        "this fixture was supposed to build a partition, not one leaf"
    );
    assert_eq!(
        current.cells.len(),
        withheld.cells.len(),
        "withholding certification changed the number of cells"
    );
    for (a, b) in current.cells.iter().zip(&withheld.cells) {
        assert_eq!(a.depth, b.depth, "a cell moved in depth: {:?}", a.bounds);
        assert_eq!(a.bounds, b.bounds, "a cell moved in space");
        assert_eq!(a.samples, b.samples);
        if a.label == Label::Trusted {
            assert_eq!(
                b.label,
                Label::Provisional,
                "a trusted cell did not become provisional: {:?}",
                b.bounds
            );
        } else {
            assert_eq!(
                a.label, b.label,
                "only the trusted cells were allowed to change their label"
            );
        }
    }
    // Suspicion and the bands between labelled cells are unchanged, because `Label::adjacency` puts
    // PROVISIONAL in the same class as TRUSTED: `bands` reports the same boundaries for both.
    assert_eq!(current.bands().len(), withheld.bands().len());
}

#[test]
fn demanding_resolution_buys_cells_and_pays_in_sample_starvation_at_low_budget() {
    // What the demand rule actually does to a quiet space, measured rather than argued: a split
    // shares the parent's samples out, so a leaf with four evaluations cuts itself into two leaves
    // that can no longer be trusted. Below roughly 4 x 2^8 evaluations a 2^-8 bar cannot be met at
    // all, and the certified volume becomes UNKNOWN instead of becoming finer.
    let model = modelnd(2);
    let coarse_policy = Policy {
        resolution: Resolution::Demand,
        ..Policy::default()
    };

    let thin = spread(&model, 128, false);
    let current_thin = settle(Atlas::new(&model, Policy::default()), &thin, 8);
    let demand_thin = settle(Atlas::new(&model, coarse_policy), &thin, 8);
    assert_eq!(
        current_thin.leaves.len(),
        1,
        "nothing asked the quiet root to split"
    );
    assert!(
        demand_thin.leaves.len() > 8,
        "the demand did not go looking: {} leaves",
        demand_thin.leaves.len()
    );
    let starved = demand_thin.coverage();
    assert_eq!(
        starved.trusted, 0.0,
        "every leaf it made was too thinly sampled"
    );
    assert_eq!(
        starved.unknown, 1.0,
        "and the whole domain became unmeasurable"
    );

    // The crossing the bar's arithmetic predicts: to certify at 2^-8 with a floor of four samples a
    // leaf, the space needs about 4 x 2^8 evaluations inside it. Same policy, same geometry, more
    // evidence, and the certified volume comes back at the resolution the bar asks for.
    let deep = spread(&model, 1024, false);
    let demand_deep = settle(Atlas::new(&model, coarse_policy), &deep, 8);
    let earned = demand_deep.coverage();
    // Not the whole domain: a leaf whose sample count is not a power of two splits into children
    // that fall under the floor together, so both go UNKNOWN and the recovery is partial. Measured
    // here at 0.6992 of the domain against 0.0 at 128 evaluations, which is the crossing this test
    // exists to pin -- its size is the fixture's arithmetic, not a number a report cites.
    assert!(
        earned.trusted > 0.5,
        "at 1024 evaluations the demand should certify most of the space, and trusted {} of it",
        earned.trusted
    );
    for id in demand_deep.leaf_ids() {
        let cell = demand_deep.cell(*id).expect("a leaf is a cell");
        if cell.label == Label::Trusted {
            assert!(
                !demand_deep.policy().coarse(cell),
                "a leaf trusted under the demand rule is still coarser than the bar: depth {}",
                cell.depth
            );
        }
    }
}

#[test]
fn the_coarse_test_and_the_root_relative_volume_agree_about_which_leaves_are_coarse() {
    // `Policy::coarse` reads a leaf's depth; the report reads its volume against the root. They have
    // to mean the same cell by "too coarse", because one hands out labels and the other prices them.
    // Evidence that does split the partition: a quiet atlas under the committed rule is one leaf,
    // and one leaf tests the agreement between two formulas for nothing.
    let model = modelnd(3);
    let mut atlas = Atlas::new(&model, Policy::default());
    for p in spread(&model, 64, true) {
        atlas.record(&p.x, p.risk, 0b1);
    }
    for _ in 0..6 {
        atlas.refine();
    }
    atlas.relabel();
    let policy = atlas.policy();
    let root = atlas.root().clone();
    assert!(
        atlas.leaves.len() > 8,
        "this fixture was supposed to make a deep partition and made {}",
        atlas.leaves.len()
    );
    for id in atlas.leaf_ids() {
        let cell = atlas.cell(*id).expect("a leaf is a cell");
        let by_depth = 0.5f64.powi(i32::from(cell.depth));
        let by_geometry = cell.relative_size(&root);
        assert!(
            (by_depth - by_geometry).abs() < 1e-12,
            "a leaf at depth {} holds {} of the domain by depth and {} by geometry",
            cell.depth,
            by_depth,
            by_geometry
        );
        assert_eq!(
            policy.coarse(cell),
            by_geometry > policy.certify_share,
            "the two definitions of coarse disagreed at depth {}",
            cell.depth
        );
    }
    // The bar is a power of two, so a leaf can sit on it exactly and the comparison is decidable
    // rather than a matter of how the division rounded.
    let on_the_bar = Policy::default().certify_share == 0.5f64.powi(8);
    assert!(on_the_bar, "the default certification bar is 2^-8 exactly");
}

#[test]
fn the_current_rule_is_inert_whatever_the_bar_says() {
    // A plan that names `Current` and a bar of 2^-4 must reproduce the committed measurements: the
    // bar is read by the two resolution rules and by nothing else, so an inert axis with a moved bar
    // is still the semantics every published row was labelled under.
    let model = modelnd(2);
    let points = spread(&model, 64, true);
    let committed = settle(Atlas::new(&model, Policy::default()), &points, 6);
    let moved_bar = settle(
        Atlas::new(
            &model,
            Policy {
                certify_share: 0.0625,
                ..Policy::default()
            },
        ),
        &points,
        6,
    );
    assert_eq!(committed.cells.len(), moved_bar.cells.len());
    for (a, b) in committed.cells.iter().zip(&moved_bar.cells) {
        assert_eq!(
            a.label, b.label,
            "{:?} changed under an inert axis",
            b.bounds
        );
        assert_eq!(a.bounds, b.bounds);
    }
    assert_eq!(moved_bar.coverage().provisional, 0.0);
}

/// A leaf of the given depth holding the given number of samples, with no evidence in it.
fn leaf(depth: u8, samples: u32) -> Cell {
    let mut cell = Cell {
        bounds: vec![[0.0, 1.0], [0.0, 1.0]],
        id: 1,
        depth,
        samples,
        risk_sum: 0.0,
        risk_max: 0.0,
        label: Label::Unknown,
        channels: 0,
        facts: 0,
        measured: 0b11111,
        points: (0..samples)
            .map(|at| Point {
                observation: u64::from(at),
                x: vec![0.5, 0.5],
                risk: 0.0,
                channels: 0,
                fact: false,
                measured: 0b11111,
            })
            .collect(),
    };
    cell.recompute();
    cell.label = Label::Unknown;
    cell
}

#[test]
fn the_size_criterion_is_the_committed_predicate_under_every_depth_and_sample_count() {
    // The whole claim that `Certify::Size` is inert, checked against `coarse` rather than asserted
    // beside it: if these two ever disagree, every published `coarse_certified_volume` and every
    // committed label is describing a rule the instrument no longer runs.
    let policy = Policy {
        resolution: Resolution::Withhold,
        ..Policy::default()
    };
    for depth in 0..=12u8 {
        for samples in [0u32, 1, 4, 16, 64, 1_024] {
            let cell = leaf(depth, samples);
            assert_eq!(
                policy.unsupported(&cell),
                policy.coarse(&cell),
                "size criterion disagreed with the committed predicate at depth {depth} with \
                     {samples} samples"
            );
        }
    }
}

#[test]
fn the_density_criterion_acts_where_evidence_and_scale_disagree() {
    // The default bar is `min_samples / certify_share` = 4 / 2⁻⁸ = 1024 evaluations per domain, so
    // a leaf at the bar holding exactly the floor passes both rules. Away from that corner the two
    // criteria separate, and each separation is the hypothesis one arm exists to test.
    let density = Policy {
        resolution: Resolution::Withhold,
        certify: Certify::Density,
        ..Policy::default()
    };
    assert_eq!(density.certify_density, 1_024.0);
    // Coarse and thinly measured: uncertifiable either way.
    assert!(density.unsupported(&leaf(4, 4)));
    assert!(density.coarse(&leaf(4, 4)));
    // On the bar with the floor of samples: both satisfied, which is the operating point the
    // default derives from, and the reason a difference between the arms is not a difference in
    // strictness.
    assert!(!density.unsupported(&leaf(8, 4)));
    assert!(!density.coarse(&leaf(8, 4)));
    // Coarse but densely measured: the size rule withholds and the density rule does not. This is
    // the space a resolution demand would go and look at for no reason — the leaf already holds as
    // much evidence per unit of domain as the bar asks for.
    assert!(density.coarse(&leaf(4, 64)));
    assert!(!density.unsupported(&leaf(4, 64)));
    // And the arithmetic that follows from stating the bar as `min_samples / certify_share`: the
    // density rule withholds a leaf at depth d only below 2^(10-d) samples, so it never withholds
    // anything the size rule would certify. It is a relaxation of the same claim, not a rival one,
    // and an experiment that compares them has to say which of the two it is asking about.
    assert!(!density.unsupported(&leaf(10, 4)));
    assert!(!density.unsupported(&leaf(12, 4)));
    assert!(!density.coarse(&leaf(12, 4)));
    // Given the sample floor — which `classify` applies before any scale question — the density
    // rule only ever withholds space the size rule withholds too. Four samples at depth d is
    // 4·2^d evaluations per domain, which reaches the 1024 bar at d = 8, the depth the size bar
    // sits at. Below the floor a leaf is UNKNOWN either way, so the sweep is restricted to the
    // sample counts a certification could actually be made on.
    for depth in 0..=12u8 {
        for samples in [4u32, 16, 64, 256, 1_024, 4_096] {
            let cell = leaf(depth, samples);
            if density.unsupported(&cell) {
                assert!(
                    density.coarse(&cell),
                    "density withheld a leaf at depth {depth} with {samples} samples that the \
                         size rule would have certified, which contradicts the bar's derivation"
                );
            }
        }
    }
    // A leaf with no samples fails the density rule by arithmetic, and is unreachable as a
    // certification either way because `classify` sends it to UNKNOWN on the sample floor first.
    assert!(density.unsupported(&leaf(10, 0)));
    assert_eq!(
        density.classify(&leaf(10, 0)),
        Label::Unknown,
        "the sample floor decides before any scale question is asked"
    );
}

#[test]
fn the_two_criteria_disagree_in_the_label_and_nowhere_else() {
    // Where the rules part: a coarse leaf that is well enough measured. Under the size rule it is
    // PROVISIONAL, under the density rule it is TRUSTED, and under `Current` both are TRUSTED — so
    // an arm that moved from one criterion to the other changed a claim and nothing else.
    let cell = leaf(4, 256);
    let size = Policy {
        resolution: Resolution::Withhold,
        certify: Certify::Size,
        ..Policy::default()
    };
    let density = Policy {
        resolution: Resolution::Withhold,
        certify: Certify::Density,
        ..Policy::default()
    };
    let inert = Policy::default();
    assert_eq!(size.classify(&cell), Label::Provisional);
    assert_eq!(density.classify(&cell), Label::Trusted);
    assert_eq!(inert.classify(&cell), Label::Trusted);
    // PROVISIONAL shares TRUSTED's adjacency, which is what keeps the partition — and therefore
    // where the sampler went — identical between the two arms.
    assert_eq!(
        Label::Provisional.adjacency(),
        Label::Trusted.adjacency(),
        "a withheld claim must not read as disagreement to the refinement rule"
    );
    // And a leaf the density rule does act on is one the size rule acts on too: the relaxation
    // goes one way, and the labels agree wherever both rules fire.
    let thin = leaf(4, 8);
    assert!(density.unsupported(&thin) && size.unsupported(&thin));
    assert_eq!(size.classify(&thin), density.classify(&thin));
}

#[test]
fn an_inert_resolution_leaves_the_labels_alone_whatever_the_criterion() {
    // Both criteria under `Current` must produce exactly the committed labels: the criterion is
    // read by the withhold and demand rules, and neither runs. A plan that named the density axis
    // and left the rule off would otherwise be a second semantics nobody asked for.
    let model = modelnd(2);
    let points = spread(&model, 64, true);
    let committed = settle(Atlas::new(&model, Policy::default()), &points, 6);
    for certify in Certify::ALL {
        let atlas = settle(
            Atlas::new(
                &model,
                Policy {
                    certify,
                    certify_density: 3.0,
                    ..Policy::default()
                },
            ),
            &points,
            6,
        );
        assert_eq!(atlas.cells.len(), committed.cells.len(), "{certify:?}");
        for (a, b) in committed.cells.iter().zip(&atlas.cells) {
            assert_eq!(a.label, b.label, "{certify:?} moved a label under Current");
            assert_eq!(a.bounds, b.bounds);
        }
        assert_eq!(atlas.coverage().provisional, 0.0, "{certify:?}");
    }
}

#[test]
fn withholding_on_density_relables_without_rearranging_the_partition() {
    // The property E1.4 needed of its size rule — an arm whose only difference is what it claims —
    // has to hold of the density rule too, or the two arms would be measuring different searches
    // and the comparison would be about point placement. Quiet points, so the cells reach a claim
    // rather than sitting in UNKNOWN, and enough of them that the coarse leaf the size rule
    // withholds clears the density bar: one leaf over the whole domain holding 6,000 evaluations is
    // 6,000 per domain against a bar of 1,024.
    let model = modelnd(2);
    let points = spread(&model, 6_000, false);
    let build = |certify| {
        settle(
            Atlas::new(
                &model,
                Policy {
                    resolution: Resolution::Withhold,
                    certify,
                    ..Policy::default()
                },
            ),
            &points,
            6,
        )
    };
    let size = build(Certify::Size);
    let density = build(Certify::Density);
    let by_bounds = |atlas: &Atlas| -> Vec<(Vec<[f64; 2]>, Label)> {
        atlas
            .leaf_ids()
            .iter()
            .map(|id| {
                let cell = atlas.cell(*id).expect("a leaf is a cell");
                (cell.bounds.clone(), cell.label)
            })
            .collect::<Vec<_>>()
    };
    let (a, b) = (by_bounds(&size), by_bounds(&density));
    assert_eq!(
        a.iter().map(|(bounds, _)| bounds).collect::<Vec<_>>(),
        b.iter().map(|(bounds, _)| bounds).collect::<Vec<_>>(),
        "two withholding arms that disagree about the criterion must still agree about the cells"
    );
    // The two arms have to disagree about a claim, and the direction is the one the arithmetic
    // predicts: the size rule withholds the coarse leaf and the density rule, satisfied by its
    // evaluations per domain, certifies it.
    assert!(
        a.iter().any(|(_, label)| *label == Label::Provisional),
        "the size arm made no withheld claim, so there is nothing for the density arm to \
             disagree about"
    );
    assert!(
        b.iter().any(|(_, label)| *label == Label::Trusted),
        "the density arm withheld everything the size arm withheld, so the two criteria are not \
             separable on this fixture"
    );
    // And they must actually disagree about something, or the second criterion measures nothing.
    assert_ne!(
        a.iter().map(|(_, label)| *label).collect::<Vec<_>>(),
        b.iter().map(|(_, label)| *label).collect::<Vec<_>>(),
        "no leaf changed its claim between the two criteria, so this fixture proves nothing"
    );
    // The volume the size rule withheld and the density rule did not is exactly the difference in
    // what the two arms claim, and it is not zero.
    assert!(size.coverage().trusted < density.coverage().trusted);
    assert!(size.coverage().provisional > density.coverage().provisional);
}
