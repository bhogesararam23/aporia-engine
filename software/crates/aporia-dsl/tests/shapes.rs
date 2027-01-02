//! Vectors, matrices and complex numbers are written out into their entries (#252).

use aporia_dsl::lower::compile;
use aporia_ir::to_text;

fn model(body: &str) -> aporia_dsl::lower::Compiled {
    compile("m.ap", &format!("model m \"\" {{\n{body}\n}}\n"))
}

/// The instructions of a model that compiles.
fn compiled(body: &str) -> String {
    let out = model(body);
    assert!(!out.diagnostics.has_errors(), "{body}\n{}", out.diagnostics);
    to_text(&out.model)
        .lines()
        .filter(|l| !l.starts_with("doc"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A model with shapes, and the same model written by hand.
#[track_caller]
fn same(shaped: &str, written: &str) {
    assert_eq!(compiled(shaped), compiled(written), "{shaped}");
}

const XY: &str = "input x : vector 2 in [-1, 1]\ninput y : vector 2 in [-1, 1]\n";
const XY_BY_HAND: &str =
    "input x_1 in [-1, 1]\ninput x_2 in [-1, 1]\ninput y_1 in [-1, 1]\ninput y_2 in [-1, 1]\n";

#[test]
fn a_vector_is_its_entries() {
    for (shaped, written) in [
        ("let s = dot(x, y)", "let s = x_1 * y_1 + x_2 * y_2"),
        ("let n = norm(x)", "let n = sqrt(x_1 * x_1 + x_2 * x_2)"),
        ("let s = x[2] - y[1]", "let s = x_2 - y_1"),
        (
            "let z = 2 * x - y / 4",
            "let z_1 = 2 * x_1 - y_1 / 4\nlet z_2 = 2 * x_2 - y_2 / 4",
        ),
        (
            "let z = [x[1] + y[1], 0]",
            "let z_1 = x_1 + y_1\nlet z_2 = 0",
        ),
        ("let s = sum(k in 1..2 : x[k]^2)", "let s = x_1^2 + x_2^2"),
    ] {
        same(&format!("{XY}{shaped}"), &format!("{XY_BY_HAND}{written}"));
    }
}

#[test]
fn a_rule_about_vectors_is_a_rule_about_each_entry() {
    for (shaped, written) in [
        ("require x == x", "require x_1 == x_1\nrequire x_2 == x_2"),
        (
            "require x in [-1, 1]",
            "require x_1 in [-1, 1]\nrequire x_2 in [-1, 1]",
        ),
        (
            "require finite(x + y)",
            "require finite(x_1 + y_1)\nrequire finite(x_2 + y_2)",
        ),
        ("require x != y", "require x_1 != y_1 or x_2 != y_2"),
        (
            "require dot(x, y)^2 <= dot(x, x) * dot(y, y)",
            "require (x_1*y_1 + x_2*y_2)^2 <= (x_1*x_1 + x_2*x_2) * (y_1*y_1 + y_2*y_2)",
        ),
    ] {
        same(&format!("{XY}{shaped}"), &format!("{XY_BY_HAND}{written}"));
    }
}

#[test]
fn a_matrix_is_multiplied_row_by_column() {
    let a = "input a : matrix 2 by 2 in [-1, 1]\ninput v : vector 2 in [-1, 1]\n";
    let by_hand = "input a_1_1 in [-1, 1]\ninput a_1_2 in [-1, 1]\ninput a_2_1 in [-1, 1]\ninput a_2_2 in [-1, 1]\n\
                   input v_1 in [-1, 1]\ninput v_2 in [-1, 1]\n";
    for (shaped, written) in [
        (
            "let w = a * v",
            "let w_1 = a_1_1*v_1 + a_1_2*v_2\nlet w_2 = a_2_1*v_1 + a_2_2*v_2",
        ),
        (
            "let b = transpose(a) * [[1, 0], [0, 1]]",
            "let b_1_1 = a_1_1*1 + a_2_1*0\nlet b_1_2 = a_1_1*0 + a_2_1*1\n\
             let b_2_1 = a_1_2*1 + a_2_2*0\nlet b_2_2 = a_1_2*0 + a_2_2*1",
        ),
        ("let d = det(a)", "let d = a_1_1*a_2_2 - a_1_2*a_2_1"),
        ("let t = trace(a)", "let t = a_1_1 + a_2_2"),
        ("let t = a[2, 1]", "let t = a_2_1"),
        (
            "let w = a^2 * v",
            "let w_1 = (a_1_1*a_1_1 + a_1_2*a_2_1)*v_1 + (a_1_1*a_1_2 + a_1_2*a_2_2)*v_2\n\
             let w_2 = (a_2_1*a_1_1 + a_2_2*a_2_1)*v_1 + (a_2_1*a_1_2 + a_2_2*a_2_2)*v_2",
        ),
    ] {
        same(&format!("{a}{shaped}"), &format!("{by_hand}{written}"));
    }
}

#[test]
fn a_symmetric_matrix_has_one_input_for_both_sides_of_the_diagonal() {
    same(
        "input s : symmetric 2 in [-1, 1]\nassume positive_definite(s)\nrequire det(s) > 0",
        "input s_1_1 in [-1, 1]\ninput s_1_2 in [-1, 1]\ninput s_2_2 in [-1, 1]\n\
         assume s_1_1 > 0\nassume s_1_1*s_2_2 - s_1_2*s_1_2 > 0\nrequire s_1_1*s_2_2 - s_1_2*s_1_2 > 0",
    );
    same(
        "input s : symmetric 2 in [-1, 1]\nassume positive_semidefinite(s)\nrequire s[1, 2] == s[2, 1]",
        "input s_1_1 in [-1, 1]\ninput s_1_2 in [-1, 1]\ninput s_2_2 in [-1, 1]\n\
         assume s_1_1 >= 0\nassume s_2_2 >= 0\nassume s_1_1*s_2_2 - s_1_2*s_1_2 >= 0\nrequire s_1_2 == s_1_2",
    );
    // A product with its transpose is symmetric, whatever the order its terms were added in.
    let out = model(
        "input a : matrix 2 by 2 in [-1, 1]\nrequire positive_semidefinite(transpose(a) * a)",
    );
    assert!(!out.diagnostics.has_errors(), "{}", out.diagnostics);
}

#[test]
fn complex_numbers_are_two_real_ones() {
    let z = "input z : complex in [-1, 1]\ninput w : complex in [-1, 1]\n";
    let by_hand = "input z_re in [-1, 1]\ninput z_im in [-1, 1]\ninput w_re in [-1, 1]\ninput w_im in [-1, 1]\n";
    for (shaped, written) in [
        (
            "let p = z * w",
            "let p_re = z_re*w_re - z_im*w_im\nlet p_im = z_re*w_im + z_im*w_re",
        ),
        ("let m = abs(z)", "let m = hypot(z_re, z_im)"),
        ("let c = conj(z)", "let c_re = z_re\nlet c_im = -z_im"),
        ("let r = re(z) + im(w)", "let r = z_re + w_im"),
        ("let s = z + 1", "let s_re = z_re + 1\nlet s_im = z_im + 0"),
        (
            "let u = complex(1, z_re_2) ",
            "let u_re = 1\nlet u_im = z_re_2",
        ),
        (
            "let q = z / w",
            "let q_re = (z_re*w_re - z_im*(-w_im)) / (w_re*w_re + w_im*w_im)\n\
             let q_im = (z_re*(-w_im) + z_im*w_re) / (w_re*w_re + w_im*w_im)",
        ),
    ] {
        let extra = if shaped.contains("z_re_2") {
            "input z_re_2 in [0, 1]\n"
        } else {
            ""
        };
        same(
            &format!("{z}{extra}{shaped}"),
            &format!("{by_hand}{extra}{written}"),
        );
    }
    // `abs(z w) = abs(z) abs(w)` reads as it does on paper.
    let out = model(&format!(
        "{z}require abs(z * w) == abs(z) * abs(w) within 1e-9"
    ));
    assert!(!out.diagnostics.has_errors(), "{}", out.diagnostics);
}

#[test]
fn the_entries_of_a_state_take_their_new_values_at_once() {
    same(
        "state v : vector 2 = [1.0, 0.0]\nloop 3 {\n advance v = [[0, 1], [1, 0]] * v\n}\nlet a = v[1]",
        "state v_1 = 1.0\nstate v_2 = 0.0\nloop 3 {\n let v_1_new = 0*v_1 + 1*v_2\n let v_2_new = 1*v_1 + 0*v_2\n \
         advance v_1 = v_1_new\n advance v_2 = v_2_new\n}\nlet a = v_1",
    );
    // Entries that do not read one another need no temporaries.
    same(
        "state v : vector 2 = 1.0\nloop 3 {\n advance v = 2 * v\n}\nlet a = v[2]",
        "state v_1 = 1.0\nstate v_2 = 1.0\nloop 3 {\n advance v_1 = 2 * v_1\n advance v_2 = 2 * v_2\n}\nlet a = v_2",
    );
}

#[test]
fn units_go_with_every_entry() {
    same(
        "input f : vector 2 of N in [0, 1]\ninput d : vector 2 of m in [0, 1]\nlet w : J = dot(f, d)",
        "input f_1 : N in [0, 1]\ninput f_2 : N in [0, 1]\ninput d_1 : m in [0, 1]\ninput d_2 : m in [0, 1]\n\
         let w : J = f_1*d_1 + f_2*d_2",
    );
}

#[test]
fn a_function_takes_and_gives_shapes() {
    same(
        &format!("fn twice(v : vector 2) : vector 2 = 2 * v\n{XY}let s = dot(twice(x), y)"),
        &format!("{XY_BY_HAND}let s = (2*x_1)*y_1 + (2*x_2)*y_2"),
    );
}

#[test]
fn what_does_not_go_together_is_refused_with_one_message() {
    for (body, message) in [
        (
            "let s = x * y",
            "a vector of 2 is not multiplied by a vector of 2",
        ),
        ("let s = x + [1, 2, 3]", "do not go together"),
        ("let s = x[3]", "has no entry [3]"),
        ("require x <= y", "is not smaller or larger than"),
        ("let s : vector 3 = x", "is declared a vector of 3"),
        ("let s = norm(x) + x", "do not go together"),
        ("let s = sqrt(x)", "`sqrt` is about one real number"),
        ("let s = det(x)", "`det` is about a square matrix"),
        ("let x_1 = 3", "is taken"),
        ("let s = [x, 1]", "all numbers, or all rows of one length"),
        (
            "require positive_definite([[1, x[1]], [0, 1]])",
            "Sylvester",
        ),
    ] {
        let text = format!("{XY}{body}\nrequire x[1] == x[1]");
        let out = model(&text);
        let found = out.diagnostics.items;
        assert!(
            found
                .iter()
                .any(|d| d.is_error() && d.message.contains(message)),
            "{body}: {found:?}"
        );
        assert_eq!(
            found.iter().filter(|d| d.is_error()).count(),
            1,
            "{body}: {found:?}"
        );
    }
}
