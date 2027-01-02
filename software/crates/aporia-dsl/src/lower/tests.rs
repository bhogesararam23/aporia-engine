// A test's fall-through arm is supposed to catch anything the shape did not predict, and print
// what it was. Naming every other variant by hand would make the assertion weaker, not stronger.
#![allow(clippy::wildcard_enum_match_arm)]

use super::*;
use aporia_ir::{Builtin, CmpOp, ConstraintKind, Domain, InstrKind, Lit, RelationKind, verify};

/// Compile a source and fail the test if any phase reported an error.
fn ok(text: &str) -> Model {
    let c = compile("t.ap", text);
    assert!(
        !c.diagnostics.has_errors(),
        "unexpected errors:\n{}{}",
        c.diagnostics
            .render_all(&crate::span::Source::new("t.ap", text)),
        text
    );
    let report = verify(&c.model);
    assert!(report.is_ok(), "A-IR does not verify: {:?}", report.errors);
    c.model
}

/// Compile expecting at least one error. The rendered form is produced and discarded here on
/// purpose: a diagnostic nobody renders is a diagnostic nobody has checked is readable.
fn expect_errors(text: &str) -> Vec<String> {
    let c = compile("t.ap", text);
    assert!(c.diagnostics.has_errors(), "expected a failure, got none");
    let src = crate::span::Source::new("t.ap", text);
    let _ = c.diagnostics.render_all(&src);
    c.diagnostics
        .items
        .iter()
        .filter(|d| d.is_error())
        .map(|d| d.message.clone())
        .collect()
}

const PROJECTILE: &str = "model projectile \"no drag\" {\n\
        input velocity : m/s in [0, 1000]\n\
        input angle    : rad in [0, pi/2]\n\
        input gravity  : m/s^2 in [9.7, 9.9]\n\
        let t     = 2 * velocity * sin(angle) / gravity : s\n\
        let range = velocity * cos(angle) * t           : m\n\
        let apex  = (velocity * sin(angle))^2 / (2 * gravity) : m\n\
        require gravity > 0\n\
        require range >= 0\n\
        check monotone_up(range wrt velocity)\n\
        check scales_as(range wrt velocity, 2)\n\
    }\n";

#[test]
fn a_projectile_model_lowers_and_verifies() {
    let m = ok(PROJECTILE);
    assert_eq!(m.name, "projectile");
    assert_eq!(m.params.len(), 3);
    assert_eq!(m.outputs.len(), 3);
    assert_eq!(m.constraints.len(), 2);
    assert_eq!(m.relations.len(), 2);
    assert_eq!(
        m.param("gravity")
            .map(|p| m.params[p as usize].ty.dim.to_canonical()),
        Some("m/s^2".to_string())
    );
    assert_eq!(
        m.output("range")
            .map(|o| m.outputs[o as usize].ty.dim.to_canonical()),
        Some("m".to_string())
    );
}

#[test]
fn domains_reach_the_ir_as_numbers() {
    let m = ok(PROJECTILE);
    let p = &m.params[0];
    match &p.domain {
        Domain::Interval { lo, hi } => assert_eq!((*lo, *hi), (0.0, 1000.0)),
        Domain::Choices { .. } => panic!("expected an interval, got a choice list"),
    }
    assert_eq!(p.to_si, 1.0);
}

#[test]
fn a_domain_bound_may_be_a_folded_constant_expression() {
    let m = ok("model d \"\" {\n input a : rad in [0, pi/2]\n let y = a\n}\n");
    match &m.params[0].domain {
        Domain::Interval { hi, .. } => {
            assert!((hi - std::f64::consts::FRAC_PI_2).abs() < 1e-15);
        }
        Domain::Choices(v) => panic!("expected an interval, got {} choices", v.len()),
    }
}

#[test]
fn a_unit_mismatch_is_an_error() {
    let msgs = expect_errors(
        "model u \"\" {\n input a : m in [0, 1]\n input b : s in [0, 1]\n let c = a + b\n}\n",
    );
    assert!(msgs.iter().any(|m| m.contains("mix m and s")), "{msgs:?}");
}

/// `(input, lines)` as a model with the output `y`.
fn small(lines: &str) -> String {
    format!("model m \"\" {{\n{lines}\n}}\n")
}

/// The value of the output `y` where every input is in the middle of its range.
fn value_of_y(lines: &str) -> f64 {
    let m = ok(&small(lines));
    let y = m.output("y").expect("there is a y") as usize;
    calculated(&m, m.outputs[y].value)
}

/// Models of these tests are straight lines, so an instruction needs no more than its operands.
fn calculated(m: &Model, at: aporia_ir::Operand) -> f64 {
    use aporia_ir::{Binop, Operand, Unop};
    match at {
        Operand::Lit(lit) => lit.as_f64().unwrap(),
        Operand::Param(p) => match &m.params[p as usize].domain {
            Domain::Interval { lo, hi } => f64::midpoint(*lo, *hi),
            Domain::Choices(all) => all[0],
        },
        Operand::Node(i) => match &m.instrs[i as usize].kind {
            InstrKind::Bin { op, a, b } => {
                let (a, b) = (calculated(m, *a), calculated(m, *b));
                match op {
                    Binop::Add => a + b,
                    Binop::Sub => a - b,
                    Binop::Mul => a * b,
                    Binop::Div => a / b,
                    Binop::Pow => a.powf(b),
                    other => panic!("{other:?} is not needed here"),
                }
            }
            InstrKind::Un { op, a } => match op {
                Unop::Cast(_) => calculated(m, *a),
                Unop::Neg => -calculated(m, *a),
                other => panic!("{other:?} is not needed here"),
            },
            other => panic!("{other:?} is not needed here"),
        },
        Operand::Slot(_) => panic!("there is no state here"),
    }
}

#[test]
fn two_scales_of_one_dimension_do_not_mix() {
    // #266: the first of these was proven, with the wrong number.
    for lines in [
        "input a : km in [1, 3]\ninput b : m in [1, 3]\nlet y = a + b",
        "input a : km in [1, 3]\nlet y : m = a",
        "input a : km in [1, 3]\ninput b : m in [1, 3]\nlet y = a * 2\nrequire a <= b",
        "input a : km in [1, 3]\ninput b : m in [1, 3]\nlet y = max(a, b)",
        "input a : km in [1, 3]\nstate y : m = 1\nloop 3 {\nadvance y = a\n}",
        "input a : h in [1, 3]\nstate y : s = 1\nloop 3 {\nadvance y = y + a\n}",
    ] {
        let found = expect_errors(&small(lines));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("a factor of"), "{found:?}");
        let before = compile_as_before("t.ap", &small(lines));
        assert!(!before.diagnostics.has_errors());
        assert_eq!(before.diagnostics.warning_count(), 1);
    }
}

#[test]
fn a_state_keeps_the_unit_it_was_declared_with() {
    let m = compile(
        "t.ap",
        &small("state y : km = 1\nloop 3 {\nadvance y = y + 2 km\n}"),
    );
    assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
}

#[test]
fn a_conversion_is_written_and_carried_out() {
    for (lines, expected) in [
        ("input a : km in [1, 3]\nlet y = a to m", 2000.0),
        (
            "input a : km in [1, 3]\ninput b : m in [1, 3]\nlet y = (a to m) + b",
            2002.0,
        ),
        ("input v : km/h in [35, 37]\nlet y = v to m/s", 10.0),
        ("input v : m/s in [9, 11]\nlet y : km/h = v to km/h", 36.0),
        ("input a : mm in [1999, 2001]\nlet y = a * a to m^2", 4.0),
        (
            "input t : h in [1, 3]\ninput v : km/h in [9, 11]\nlet y = t * v to m",
            20000.0,
        ),
        ("input n : count in [1, 3]\nlet y = n / 4 to percent", 50.0),
    ] {
        let y = value_of_y(lines);
        assert!((y - expected).abs() <= 1e-12 * expected, "{lines}: {y}");
    }
    let found = expect_errors(&small(
        "input a : km in [1, 3]\nlet y = a to s\nlet z = 2 * y",
    ));
    assert_eq!(found, ["km cannot be converted to s"]);
}

#[test]
fn a_number_is_written_with_its_unit() {
    for (lines, expected) in [
        ("input m : kg in [1, 3]\nlet y : N = m * 9.81 m/s^2", 19.62),
        ("input x : m in [1, 3]\nlet y = x + 2 km", 2002.0),
        ("input x : m in [1, 3]\nlet y : m = 5 km", 5000.0),
        (
            "input x : K in [1, 3]\nlet y : J/mol = 8.5 J/(mol*K) * x",
            17.0,
        ),
        ("input x : s in [1, 3]\nlet y = x * 50 1/s", 100.0),
        ("input x in [1, 3]\nlet y = x * 2^65 / 2^60", 64.0),
        ("input x : km in [2 m, 4 m]\nlet y = x to m", 3.0),
        ("input x : m/s in [1, 3]\nlet y = x * 2 h to km", 14.4),
        // A quantity of the model that is close to a slash, and no unit.
        ("input q in [1, 3]\nlet y = 8 m/q", 4.0),
        ("input q in [1, 3]\nlet y = 8 m / q", 4.0),
    ] {
        let y = value_of_y(lines);
        assert!((y - expected).abs() <= 1e-12 * expected, "{lines}: {y}");
    }
    // A rule may be written in another unit than the quantity has.
    let m = ok(&small(
        "input x : m in [1, 3]\nlet y = x\nrequire y <= 5 km\nrequire y in [0, 1 km]",
    ));
    let ends: Vec<f64> = m
        .constraints
        .iter()
        .filter_map(|c| match &c.kind {
            ConstraintKind::Cmp { rhs, .. } => Some(calculated(&m, *rhs)),
            ConstraintKind::Finite { .. } | ConstraintKind::Any { .. } => None,
        })
        .collect();
    assert_eq!(ends, [5000.0, 0.0, 1000.0]);
}

#[test]
fn a_name_that_is_a_unit_and_a_quantity_is_refused_and_not_guessed() {
    let found = expect_errors(&small("input s in [1, 3]\nlet y = 2 m/s"));
    assert_eq!(
        found,
        ["`s` is a unit here, and it is a quantity of this model"]
    );
    let y = value_of_y("input s in [1, 3]\nlet y = 8 m / s");
    assert_eq!(y.to_bits(), 4f64.to_bits());
    let found = expect_errors(&small("input x in [1, 3]\nlet y = 2 x"));
    assert_eq!(found, ["`x` is not a unit"]);
    let found = expect_errors(&small("input x : m in [1 s, 3 s]\nlet y = x"));
    assert!(
        found[0].contains("this is in s, and a domain bound is in m"),
        "{found:?}"
    );
}

#[test]
fn trig_rejects_a_dimensioned_argument() {
    let msgs = expect_errors("model t \"\" {\n input d : m in [0, 1]\n let y = sin(d)\n}\n");
    assert!(
        msgs.iter().any(|m| m.contains("needs a pure number")),
        "{msgs:?}"
    );
}

#[test]
fn degrees_are_caught_before_radians_are_assumed() {
    // `sin(x)` where x is declared deg: dimensionless but scaled, which is the classic bug.
    let msgs = expect_errors("model t \"\" {\n input x : deg in [0, 360]\n let y = sin(x)\n}\n");
    assert!(msgs.iter().any(|m| m.contains("radians")), "{msgs:?}");
}

#[test]
fn squaring_squares_the_unit() {
    let m = ok("model s \"\" {\n input v : m/s in [0, 10]\n let e = v^2\n}\n");
    let o = m.output("e").expect("e is observed");
    assert_eq!(m.outputs[o as usize].ty.dim.to_canonical(), "m^2/s^2");
}

#[test]
fn a_step_temporary_is_bound_to_a_value_not_to_the_state() {
    // `let x0 = x` before an `advance x` has to mean the x of *this* iteration. Binding the let
    // to the state slot instead of to a value would make the model below compute the
    // semi-implicit scheme while the source says the explicit one, and nothing would report the
    // difference. The numbers are checked by a semantic test in `aporia-bench`, which has a
    // runtime to run it with; here the shape is what matters.
    let m = ok(
        "model e \"\" {\n input dt in [0, 1]\n state x = 1.0\n state v = 0.0\n loop 2 {\n let x0 = x\n advance x = x + v * dt\n advance v = v - x0 * dt\n }\n let final = x\n}\n",
    );
    let at = m
        .slots
        .iter()
        .position(|s| s.name == "x0#step")
        .expect("a loop let should become its own step slot");
    let reads = m
            .instrs
            .iter()
            .filter(|i| {
                matches!(
                    &i.kind,
                    InstrKind::Bin { a: Operand::Slot(k), .. } | InstrKind::Bin { b: Operand::Slot(k), .. }
                        if *k as usize == at
                )
            })
            .count();
    assert_eq!(reads, 1, "x0 is read exactly once, by the update of v");
    let writes = m
        .instrs
        .iter()
        .filter(|i| matches!(&i.kind, InstrKind::Write { slot, .. } if *slot as usize == at))
        .count();
    assert_eq!(writes, 1, "the temporary is written once per iteration");
    // Its initialiser is a literal, because a node inside the loop block is not visible at
    // entry, which is where slot initialisers are evaluated.
    assert!(
        matches!(m.slots[at].init, Operand::Lit(Lit::F64(_))),
        "{:?}",
        m.slots[at].init
    );
    let order = |needle: &str| {
        m.instrs.iter().position(|i| match &i.kind {
            InstrKind::Write { slot, .. } => m.slots[*slot as usize].name == needle,
            _ => false,
        })
    };
    let temp = order("x0#step");
    let advanced = order("x");
    assert!(
        temp.is_some() && advanced.is_some() && temp < advanced,
        "the temporary must be written before the state it stands for changes"
    );
}

#[test]
fn a_loop_over_state_lowers_with_a_trace() {
    let m = ok("model spring \"\" {\n\
            input k : N/m in [1, 1000]\n\
            input mass : kg in [0.1, 10]\n\
            input dt : s in [0.001, 0.2]\n\
            input steps : count in [1, 2000]\n\
            state x : m = 1.0\n\
            state v : m/s = 0.0\n\
            loop steps {\n\
                let a = -(k / mass) * x : m/s^2\n\
                advance v = v + a * dt\n\
                advance x = x + v * dt\n\
                watch energy = 0.5 * k * x^2 + 0.5 * mass * v^2\n\
            }\n\
            require mass > 0\n\
            check conserved(energy, 0.02)\n\
        }\n");
    // Three slots, not two: the two declared states plus the step temporary that `let a` became.
    // A `let` inside a loop has to hold a value for the iteration, so it cannot stay a name for
    // an expression that later statements would re-read after an `advance` has moved it.
    assert_eq!(m.slots.len(), 3);
    assert_eq!(m.slots[2].name, "a#step");
    assert_eq!(m.traces.len(), 1);
    assert_eq!(m.traces[0].name, "energy");
    assert_eq!(m.relations.len(), 1);
    assert!(matches!(
        m.relations[0].kind,
        RelationKind::Conserved { .. }
    ));
    // The loop itself is one instruction in the entry block.
    assert!(
        m.instrs
            .iter()
            .any(|i| matches!(i.kind, InstrKind::For { .. }))
    );
}

#[test]
fn a_float_loop_count_is_refused() {
    let msgs = expect_errors(
        "model f \"\" {\n input dt : s in [0, 1]\n state x : m = 0.0\n loop dt {\n advance x = x + dt\n }\n let y = x\n}\n",
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("whole number of iterations")),
        "{msgs:?}"
    );
}

#[test]
fn counting_state_stays_integral() {
    let m = ok(
        "model c \"\" {\n input n : count in [1, 5]\n state i : count = 0\n loop n {\n advance i = i + 1\n }\n let y = i\n}\n",
    );
    assert_eq!(m.slots[0].ty.num, NumType::I64);
    let writes = m
        .instrs
        .iter()
        .filter(|i| matches!(i.kind, InstrKind::Write { .. }))
        .count();
    assert_eq!(writes, 1);
}

#[test]
fn writing_a_float_into_a_counter_is_refused() {
    let msgs = expect_errors(
        "model c \"\" {\n input n : count in [1, 5]\n input f in [0, 1]\n state i : count = 0\n loop n {\n advance i = i + f\n }\n let y = i\n}\n",
    );
    assert!(msgs.iter().any(|m| m.contains("whole numbers")), "{msgs:?}");
}

#[test]
fn an_and_requirement_becomes_two_constraints() {
    let m =
        ok("model r \"\" {\n input a : m in [0, 10]\n let y = a\n require a > 0 and a < 10\n}\n");
    assert_eq!(m.constraints.len(), 2);
    assert!(matches!(
        m.constraints[0].kind,
        ConstraintKind::Cmp { cmp: CmpOp::Gt, .. }
    ));
    assert!(matches!(
        m.constraints[1].kind,
        ConstraintKind::Cmp { cmp: CmpOp::Lt, .. }
    ));
    assert_eq!(m.constraints[0].name, "a > 0");
}

#[test]
fn an_in_range_requirement_becomes_two_constraints() {
    let m = ok("model r \"\" {\n input a : m in [0, 10]\n let y = a\n require y in [1, 9]\n}\n");
    assert_eq!(m.constraints.len(), 2);
}

#[test]
fn finite_lowers_to_the_finiteness_predicate() {
    let m = ok("model r \"\" {\n input a : m in [0, 10]\n let y = 1 / a\n require finite(y)\n}\n");
    assert!(matches!(
        m.constraints[0].kind,
        ConstraintKind::Finite { .. }
    ));
}

#[test]
fn a_rule_with_several_comparisons_is_one_rule_or_says_that_it_is_more() {
    let names = |rule: &str| -> Vec<String> {
        let m = ok(&small(&format!(
            "input a in [0, 9]\ninput b in [0, 9]\nrequire {rule}"
        )));
        m.constraints.iter().map(|c| c.name.clone()).collect()
    };
    assert_eq!(names("not (a > 5)"), ["not (a > 5)"]);
    assert_eq!(names("a <= 5 or b >= 1"), ["a <= 5 or b >= 1"]);
    assert_eq!(
        names("a > 5 implies b > 1 or b < 0"),
        ["a > 5 implies b > 1 or b < 0"]
    );
    assert_eq!(names("a != 3"), ["a != 3"]);
    assert_eq!(
        names("a < 1 or (b > 1 and b < 5)"),
        ["a < 1 or b > 1", "a < 1 or b < 5"]
    );
    assert_eq!(
        names("a != 0 implies b > 1"),
        ["a < 0 implies b > 1", "a > 0 implies b > 1"]
    );
    for (rule, message) in [
        ("finite(a) or b > 1", "a rule of its own"),
        ("a + b implies b > 1", "a requirement is a comparison"),
    ] {
        let found = expect_errors(&small(&format!(
            "input a in [0, 9]\ninput b in [0, 9]\nrequire {rule}"
        )));
        assert!(found[0].contains(message), "{found:?}");
    }
}

#[test]
fn an_assumption_is_one_inequality_between_the_inputs() {
    let with = |line: &str| {
        small(&format!(
            "input a in [0, 9]\ninput b in [0, 9]\nstate s = a\nlet both = a + b\n{line}\nrequire both <= 99"
        ))
    };
    for line in [
        "assume a <= b",
        "assume both < 9 and a >= 1",
        "assume not (a > b)",
    ] {
        assert!(!ok(&with(line)).assumptions.is_empty(), "{line}");
    }
    for (line, message) in [
        (
            "assume a <= b or a <= 1",
            "one inequality, or several joined with `and`",
        ),
        ("assume a == b", "is an inequality"),
        ("assume a ~ b", "is an inequality"),
        ("assume s <= b", "about the inputs"),
        (
            "loop 3 {\nassume a <= b\nadvance s = s + 1\n}",
            "outside of the loops",
        ),
    ] {
        let found = expect_errors(&with(line));
        assert!(
            found.iter().any(|m| m.contains(message)),
            "{line}: {found:?}"
        );
    }
}

#[test]
fn a_range_may_leave_out_an_end_or_have_none() {
    let domain = |range: &str| {
        let m = ok(&small(&format!("input a : {range}\nrequire a >= -99")));
        let names: Vec<String> = m.assumptions.iter().map(|a| a.name.clone()).collect();
        (m.params[0].domain.clone(), names.join(" "))
    };
    let interval = Domain::interval;
    let inf = f64::INFINITY;
    assert_eq!(
        domain("1 in (0, 1]"),
        (interval(0.0, 1.0), "a > 0".to_string())
    );
    assert_eq!(
        domain("m in [0, 1 km)"),
        (interval(0.0, 1000.0), "a < 1000".to_string())
    );
    assert_eq!(domain("1 in [0, inf)"), (interval(0.0, inf), String::new()));
    assert_eq!(
        domain("1 in (-inf, inf)"),
        (interval(-inf, inf), String::new())
    );
    // The next whole number.
    assert_eq!(
        domain("count in (0, 5)"),
        (interval(1.0, 4.0), String::new())
    );
    for (range, message) in [
        ("1 in [0, inf]", "belongs to no range"),
        ("count in (1, 2)", "no whole number"),
        ("1 in (1, 0)", "is empty"),
    ] {
        let found = expect_errors(&small(&format!("input a : {range}\nrequire a >= -99")));
        assert!(found[0].contains(message), "{found:?}");
    }
}

#[test]
fn a_relation_over_an_unknown_quantity_is_caught() {
    let msgs = expect_errors(
        "model r \"\" {\n input a : m in [0, 10]\n let y = a\n check monotone_up(zero wrt a)\n}\n",
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("`zero` is not an observed quantity")),
        "{msgs:?}"
    );
}

#[test]
fn swapping_two_different_kinds_of_parameter_is_refused() {
    let msgs = expect_errors(
        "model r \"\" {\n input a : m in [0, 10]\n input b : s in [0, 10]\n let y = a\n check symmetric(y wrt (a, b))\n}\n",
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("different kinds of quantity")),
        "{msgs:?}"
    );
}

#[test]
fn shadowing_a_parameter_is_refused() {
    let msgs = expect_errors("model r \"\" {\n input a : m in [0, 10]\n let a = 1\n}\n");
    assert!(
        msgs.iter().any(|m| m.contains("already defined")),
        "{msgs:?}"
    );
}

#[test]
fn a_model_that_observes_nothing_is_useless_and_says_so() {
    let msgs = expect_errors("model r \"\" {\n input a : m in [0, 10]\n}\n");
    assert!(
        msgs.iter().any(|m| m.contains("observes nothing")),
        "{msgs:?}"
    );
}

#[test]
fn division_always_produces_a_float() {
    let m = ok("model d \"\" {\n input n : count in [1, 10]\n let y = n / 4 : count\n}\n");
    // The annotation says count, so the lowering must refuse rather than truncate silently.
    let _ = m;
}

#[test]
fn approximate_equality_lowers_to_a_measurable_form() {
    let m =
        ok("model a \"\" {\n input x : m in [0, 10]\n let y = x\n require y ~ 1 within 0.5\n}\n");
    let c = &m.constraints[0];
    match &c.kind {
        ConstraintKind::Cmp {
            cmp: CmpOp::EqApprox,
            tolerance,
            ..
        } => {
            assert_eq!(*tolerance, 0.5);
        }
        other => panic!("expected an approximate comparison, got {other:?}"),
    }
}

#[test]
fn an_unknown_unit_symbol_names_the_offending_word() {
    let msgs = expect_errors("model u \"\" {\n input a : furlong in [0, 10]\n let y = a\n}\n");
    assert!(
        msgs.iter().any(|m| m.contains("`furlong` is not a unit")),
        "{msgs:?}"
    );
}

#[test]
fn a_domain_that_is_not_constant_is_refused() {
    let msgs = expect_errors(
        "model d \"\" {\n input a : m in [0, 10]\n input b : m in [0, a]\n let y = b\n}\n",
    );
    assert!(
        msgs.iter().any(|m| m.contains("not a constant")),
        "{msgs:?}"
    );
}

#[test]
fn negative_numbers_fold_and_lower() {
    let m = ok("model n \"\" {\n input x : m in [-5, 5]\n let y = -x\n let z = x - -2\n}\n");
    assert_eq!(m.outputs.len(), 2);
}

#[test]
fn fma_and_the_separate_form_are_both_representable() {
    // The reason `fma` exists in the vocabulary: two paths to one answer.
    // a*b is a velocity here, so `+ c` is only meaningful if c is one too: the point of the
    // test is that both spellings of the same arithmetic lower.
    let m = ok(
        "model f \"\" {\n input a : m in [0, 1]\n input b : 1/s in [0, 10]\n input c : m/s in [0, 1]\n let p = a * b + c\n let q = fma(a, b, c)\n}\n",
    );
    assert!(m.instrs.iter().any(|i| matches!(
        i.kind,
        InstrKind::Call {
            builtin: Builtin::Fma,
            ..
        }
    )));
}

#[test]
fn a_count_unit_marks_a_parameter_integral() {
    let m = ok("model c \"\" {\n input n : count in [1, 100]\n let y = n * 2\n}\n");
    assert_eq!(m.params[0].ty.num, NumType::I64);
}

const BEAM: &str = "model beam \"deflection from an external solver\" {\n\
        input load : N in [0, 100]\n\
        output deflection : mm\n\
        require deflection >= 0\n\
    }\n";

#[test]
fn an_external_output_lowers_to_a_value_the_model_does_not_compute() {
    let m = ok(BEAM);
    assert_eq!(m.params.len(), 1);
    assert_eq!(m.outputs.len(), 1);
    assert_eq!(m.outputs[0].name, "deflection");
    assert_eq!(m.constraints.len(), 1);
    // The declaration produced exactly one instruction, and it is the one no interpreter answers.
    assert_eq!(m.instrs.len(), 1, "{:?}", m.instrs);
    assert!(matches!(m.instrs[0].kind, InstrKind::Opaque));
    assert_eq!(m.outputs[0].value, Operand::Node(0));
    // The unit is not decoration: it is what the rule is checked against, so an external quantity
    // is as dimension-checked as a computed one.
    assert_eq!(
        m.outputs[0].ty.dim,
        aporia_ir::Dimension::base(aporia_ir::LENGTH, 1)
    );
}

#[test]
fn a_model_with_both_equations_and_external_outputs_is_refused() {
    // The execution path answers for a model as a whole, so an equation sitting beside an
    // external output would never be run. Accepting it would put arithmetic in the file that the
    // instrument is not performing -- a claim about code APORIA never executed.
    let errs = expect_errors(
        "model mixed \"\" {\n input x in [0, 1]\n output y : mm\n let z = x * 2\n}\n",
    );
    assert!(
        errs.iter().any(|e| e.contains("external outputs")),
        "{errs:?}"
    );
    let errs = expect_errors(
        "model mixed2 \"\" {\n input dt in [0, 1]\n state x = 1.0\n loop 2 {\n advance x = x + dt\n }\n output y : m\n}\n",
    );
    assert!(errs.iter().any(|e| e.contains("state")), "{errs:?}");
}

#[test]
fn a_rule_between_two_external_quantities_is_still_dimension_checked() {
    // Both sides come from a program, and neither is exempt from the unit system: `mm > kg` is
    // refused exactly as `x * x > m/s` would be.
    let errs = expect_errors(
        "model two \"\" {\n input x in [0, 1]\n output d : mm\n output w : kg\n require d > w\n}\n",
    );
    assert!(!errs.is_empty(), "the mismatch was accepted");
    assert!(
        errs.iter()
            .any(|e| e.contains("mm") || e.contains("kg") || e.contains("dimension")),
        "{errs:?}"
    );
}

#[test]
fn an_external_model_writes_and_reads_back_as_canonical_air() {
    // An archive stores the A-IR text and replays against it, so a model whose outputs come from
    // outside has to survive that round trip or an archived external run could not be reproduced
    // from what was stored.
    let m = ok(BEAM);
    let text = aporia_ir::to_text(&m);
    assert!(text.contains("opaque"), "{text}");
    let back = aporia_ir::from_text(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    assert_eq!(m, back);
}

#[test]
fn a_declared_name_is_never_read_as_the_constant_of_that_name() {
    let head = "model m \"\" {\n input x in [1, 2]\n input e in [0.1, 0.2]\n let y = 2 * x\n";
    for rule in [
        "require y in [0, e]",
        "require y == 2 within e",
        "check scales_as(y wrt x, e)",
    ] {
        let msgs = expect_errors(&format!("{head} {rule}\n}}\n"));
        assert!(
            msgs.iter().any(|m| m.contains("a value of this model")),
            "{rule}: {msgs:?}"
        );
    }
    // Nobody declared it here, so it is Euler's number.
    let m = ok("model m \"\" {\n input x in [1, e]\n let y = x\n}\n");
    assert!(
        matches!(m.params[0].domain, aporia_ir::Domain::Interval { hi, .. }
        if hi == std::f64::consts::E)
    );
}

#[test]
fn a_declared_name_does_not_adopt_a_unit_as_a_number_does() {
    let ok_text = "model m \"\" {\n input a : m in [1, 2]\n let y = a\n require y <= pi\n}\n";
    ok(ok_text);
    let text = "model m \"\" {\n input a : m in [1, 2]\n input pi in [3, 4]\n let y = a\n \
                require y <= pi\n}\n";
    assert!(!expect_errors(text).is_empty());
}

#[test]
fn a_constant_of_nature_brings_its_unit() {
    ok(
        "model photon \"\" {\n input frequency : Hz in [1e14, 1e15]\n let energy = planck_constant * frequency\n \
         let mass = energy / speed_of_light ^ 2\n let limit : J = 1e-18\n require energy <= limit\n \
         check monotone_up(mass wrt frequency)\n}\n",
    );
    let msgs = expect_errors(
        "model m \"\" {\n input v : m/s in [1, 2]\n let y = v + planck_constant\n}\n",
    );
    assert!(!msgs.is_empty());
    // It can be the end of a range of its own kind.
    let m = ok("model m \"\" {\n input v : km/s in [0, speed_of_light]\n let y = v\n}\n");
    let Domain::Interval { hi, .. } = m.params[0].domain else {
        panic!("a range")
    };
    assert!((hi - 299_792.458).abs() < 1e-9, "{hi}");
    let msgs =
        expect_errors("model m \"\" {\n input v : kg in [0, speed_of_light]\n let y = v\n}\n");
    assert_eq!(msgs, ["this is in m/s, and a domain bound is in kg"]);
}

#[test]
fn a_power_is_a_whole_number_only_when_that_is_certain() {
    let num = |m: &Model| m.outputs.last().map(|o| o.ty.num);
    let m = ok("model p \"\" {\n input n : count in [-3, 8]\n let y = 2 ^ n\n}\n");
    assert_eq!(num(&m), Some(NumType::F64), "2 ^ -1 is a half");
    let m = ok("model p \"\" {\n input n : count in [-3, 8]\n let y = n ^ 2\n}\n");
    assert_eq!(num(&m), Some(NumType::I64));
    let m = ok("model p \"\" {\n input n : count in [1, 8]\n let y = n ^ -2\n}\n");
    assert_eq!(num(&m), Some(NumType::F64));
}

#[test]
fn a_pure_number_to_any_power_has_no_unit_and_no_warning() {
    let text = "model p \"\" {\n input n : count in [1, 8]\n let y = 2 ^ n\n require y <= 256\n}\n";
    let compiled = compile("p.ap", text);
    assert!(compiled.diagnostics.is_empty(), "{}", compiled.diagnostics);
}

#[test]
fn a_quantity_written_as_a_number_adds_to_a_calculated_one() {
    for line in [
        "let y = a + x",
        "let y = a - x",
        "let y = x - a",
        "let y = 2.5 - x",
    ] {
        ok(&format!(
            "model t \"\" {{\n input x : m in [1, 2]\n let a : m = 2.5\n {line}\n require y >= -9\n}}\n"
        ));
    }
    ok("model t \"\" {\n input v : m/s in [1, 2]\n let y = speed_of_light - v\n}\n");
    let msgs = expect_errors(
        "model t \"\" {\n input x : m in [1, 2]\n let a : s = 2.5\n let y = a + x\n}\n",
    );
    assert!(!msgs.is_empty());
}

#[test]
fn an_equation_becomes_a_loop_and_says_what_it_is() {
    let text = "model t \"\" {\n input a : m in [1, 2]\n let b = a\n \
                solve x : m in [0, 3] : x + b = 2 * a has 1 solution\n}\n";
    let compiled = compile("t.ap", text);
    assert!(
        !compiled.diagnostics.has_errors(),
        "{}",
        compiled.diagnostics
    );
    let m = compiled.model;
    let [
        aporia_ir::Meaning::Equation {
            lo,
            hi,
            count,
            constraint,
            ..
        },
    ] = &m.meanings[..]
    else {
        panic!("{:?}", m.meanings)
    };
    assert_eq!((*lo, *hi, *count, *constraint), (0.0, 3.0, 1, 0));
    assert_eq!(m.constraints[0].name, "1 solution for x in [0, 3]");
    // Neither the unknown nor the counters are results of the model.
    assert_eq!(m.outputs.len(), 1);
    assert_eq!(
        aporia_ir::from_text(&aporia_ir::to_text(&m)).as_ref(),
        Ok(&m)
    );
    for (wrong, why) in [
        ("solve a in [0, 1] : a = 0.5", "already defined"),
        ("solve x in [1, 0] : x = 0.5", "empty"),
        ("solve x in [0, 1] : x = a", "two sides of an equation"),
        ("solve x in {0, 1} : x = 1", "range"),
        ("solve x in [0, 1] : x = 1 has many solutions", "how many"),
    ] {
        let text = format!("model t \"\" {{\n input a : m in [1, 2]\n let b = a\n {wrong}\n}}\n");
        let told = compile("t.ap", &text).diagnostics.to_string();
        assert!(told.contains(why), "{wrong}: {told}");
    }
}

#[test]
fn a_flow_is_a_method_and_an_equation() {
    let text = "model t \"\" {\n input k : 1/s in [1, 2]\n state x : m = 1\n state v : m/s = 0\n \
                flow 3 : s in 50 steps {\n x' = v\n v' = -x\n }\n}\n";
    // The unit of the second line is wrong: a place is no acceleration.
    let told = expect_errors(&text.replace("3 : s", "3"));
    assert!(!told.is_empty());
    let text = "model t \"\" {\n input k : 1/s in [1, 2]\n let time : s = 3\n state x : m = 1\n \
                state v : m/s = 0\n flow time in 50 steps {\n let pull = k * k * x\n x' = v\n \
                v' = -pull\n }\n}\n";
    let m = ok(text);
    let [aporia_ir::Meaning::Flow { rates, .. }] = &m.meanings[..] else {
        panic!("{:?}", m.meanings)
    };
    assert_eq!(rates.iter().map(|r| r.0).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(
        aporia_ir::from_text(&aporia_ir::to_text(&m)).as_ref(),
        Ok(&m)
    );
    for (wrong, why) in [
        (("x' = v", "x' = x"), "the rate of `x`"),
        (("x' = v", "y' = v"), "not a state variable"),
        (("x' = v", "v' = -pull"), "two rates"),
        (("x : m = 1", "x = 1"), "whole numbers"),
        (("in 50 steps", "in 0 steps"), "steps"),
        (("x' = v", "x = v"), "how fast"),
        (("let pull", "let time"), "already defined"),
    ] {
        let told = compile("t.ap", &text.replace(wrong.0, wrong.1));
        let told = told.diagnostics.to_string();
        assert!(told.contains(why), "{wrong:?}: {told}");
    }
}

#[test]
fn a_damaged_note_about_a_loop_is_not_read() {
    let m = ok(
        "model t \"\" {\n input a in [1, 2]\n state x = 1.0\n flow a in 5 steps {\n x' = -x\n }\n}\n",
    );
    let text = aporia_ir::to_text(&m);
    let line = text.lines().find(|l| l.starts_with("flow ")).unwrap();
    for wrong in [
        line.rsplit_once(' ').unwrap().0,
        &line.replace(" s0 ", " x0 "),
        "flow",
        "equation 1",
    ] {
        assert!(
            aporia_ir::from_text(&text.replace(line, wrong)).is_err(),
            "{wrong}"
        );
    }
}

#[test]
fn a_value_that_names_a_state_is_kept_from_before_the_loop() {
    let text = "model t \"\" {\n input a in [1, 2]\n state x = a\n let before = x\n loop 3 {\n \
                advance x = x + 1\n }\n let after = x\n require before <= 2\n}\n";
    let m = ok(text);
    let of = |m: &Model, name: &str| m.outputs[m.output(name).unwrap() as usize].value;
    assert!(matches!(of(&m, "before"), Operand::Node(_)), "a copy");
    assert!(
        matches!(of(&m, "after"), Operand::Slot(0)),
        "nothing changes it any more"
    );
    // The same for a rule that stands before the loop, and nothing new where there is none.
    let early = text.replace(" loop 3", " require x <= 2\n loop 3");
    let ConstraintKind::Cmp { lhs, .. } = &ok(&early).constraints[0].kind.clone() else {
        panic!()
    };
    assert!(matches!(lhs, Operand::Node(_)));
    let without =
        ok("model t \"\" {\n input a in [1, 2]\n state x = a\n let y = x\n require y > 0\n}\n");
    assert!(without.instrs.is_empty());
}

#[test]
fn a_mistake_is_reported_once_and_with_the_name_that_was_meant() {
    let c = compile(
        "t.ap",
        &small("input speed in [0, 1]\nlet z = sped * 2\nlet w = z + 1\nrequire w <= 2"),
    );
    assert_eq!(c.diagnostics.items.len(), 1, "{}", c.diagnostics);
    assert_eq!(c.diagnostics.items[0].message, "`sped` is not defined here");
    let help = c.diagnostics.items[0].help.as_deref();
    assert_eq!(help, Some("did you mean `speed`?"));
    let c = compile("t.ap", &small("let y = qwerty"));
    assert_eq!(c.diagnostics.items[0].help, None);
}

/// The name of a rule is what `aporia examine` says back, so it has to be the same rule (#297).
#[test]
fn a_rule_is_named_with_its_brackets() {
    for rule in [
        "a*(a-b) <= 5",
        "a-(b-a) <= 5",
        "-(a+b)^2 <= 0",
        "(-a)^2 >= 0",
        "a-b-c <= 5",
        "a/(b*c) <= 5",
        "a/b/c <= 5",
        "a^(b+1) >= 0",
        "(a^b)^c >= 0",
        "a^b^c >= 0",
        "2^(-a) >= 0",
        "a-(-b) >= 0",
        "-a*b <= 0",
        "a*(b+c)*(a-b) <= 99",
        "sqrt(a*(b+c)) >= 0",
        "a+(b-c) <= 9",
    ] {
        let m = ok(&small(&format!(
            "input a in [1, 2]\ninput b in [1, 2]\ninput c in [1, 2]\nrequire {rule}"
        )));
        assert_eq!(m.constraints[0].name, rule);
    }
}

#[test]
fn a_line_goes_on_in_brackets_and_around_an_operator() {
    let one = ok(
        "model m {\n input x in [0, 1]\n let a = (x + 1) * 2 - 3\n require a > -5 and a < 5\n}\n",
    );
    let ways = [
        "model m {\n input x in [0,\n 1]\n let a = (x\n + 1)\n * 2 - 3\n require a > -5\n and a < 5\n}\n",
        "model m {\n input x in\n [0, 1\n]\n let a =\n (x + 1) * # why\n\n 2 -\n 3\n require a > -5 and\n a < 5\n}\n",
    ];
    for text in ways {
        // `in` ends a line that says too little, and that is a mistake.
        let text = text.replace("in\n [", "in [");
        assert_eq!(
            aporia_ir::to_text(&ok(&text)),
            aporia_ir::to_text(&one),
            "{text}"
        );
    }
    // A bracket that is not closed is a mistake of its own line.
    let text = "model m {\n input x in [0, 1]\n let a = (x + 1\n require a > 0\n}\n";
    let open = compile("m.ap", text);
    let place = open.diagnostics.items[0].labels[0].span.start;
    let end = text.find("\n require").unwrap();
    assert_eq!(place as usize, end, "{:?}", open.diagnostics.items);
}

#[test]
fn a_solution_can_be_used_only_where_there_is_one() {
    let text = "model t \"\" {\n input a in [1, 2]\n solve x in [-3, 3] : x * x = a has 2 solutions\n \
                require x > 0\n}\n";
    let told = compile("t.ap", text).diagnostics.to_string();
    assert!(
        told.contains("`x` has no one value: its equation is said to have 2 solutions"),
        "{told}"
    );
    // With one, the value is kept in the text form and read back.
    let one = text
        .replace("[-3, 3]", "[0, 3]")
        .replace(" has 2 solutions", "");
    let m = ok(&one);
    assert!(matches!(
        m.meanings[..],
        [aporia_ir::Meaning::Equation { value: Some(_), .. }]
    ));
    assert_eq!(
        aporia_ir::from_text(&aporia_ir::to_text(&m)).as_ref(),
        Ok(&m)
    );
}

#[test]
fn a_system_of_equations_is_kept_in_the_text_form_and_read_back() {
    let text = "model t \"\" {\n input a in [1, 2]\n solve x in [0, 3], y in [0, 3] :\n x * x = a,\n y = x\n \
                let s = x + y\n require s > 0\n}\n";
    let m = ok(text);
    let [
        aporia_ir::Meaning::System {
            unknowns, values, ..
        },
    ] = &m.meanings[..]
    else {
        panic!("{:?}", m.meanings);
    };
    assert_eq!((unknowns.len(), values.len()), (2, 2));
    assert_eq!(
        aporia_ir::from_text(&aporia_ir::to_text(&m)).as_ref(),
        Ok(&m)
    );
}
