//! Inequalities whose two sides meet, which no enclosure with a width can settle.

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_proof::{Limits, Method, Proof, Reading, prove};

fn model(text: &str) -> Model {
    let compiled = compile("test.ap", text);
    assert!(!compiled.diagnostics.has_errors(), "{text}");
    compiled.model
}

/// Prove one rule about some inputs, for the real numbers.
fn proof(inputs: &str, body: &str) -> Proof {
    let text = format!("model m \"\" {{\n {inputs}\n {body}\n}}\n");
    let limits = Limits {
        boxes: 300,
        ..Limits::default()
    };
    prove(&model(&text), 0, Reading::Exact, limits).expect("the domain is bounded")
}

const TWO: &str = "input a in [0, 2]\n input b in [0, 4]";
const THREE: &str = "input x in [0, 2]\n input y in [0, 3]\n input z in [0, 5]";

#[test]
fn a_square_that_is_hidden_in_a_polynomial() {
    // Bernoulli's inequality, for every exponent of the domain.
    let bernoulli = "let gap = (1 + x) ^ n - (1 + n * x)\n require gap >= 0";
    let inputs = "input x in [-1, 3]\n input n : count in [1, 30]";
    assert!(proof(inputs, bernoulli).everywhere());
    // Young's inequality with the exponents 3 and 3/2, where sqrt(b) takes the place of b.
    let young = "let gap = a ^ 3 / 3 + b * sqrt(b) / 1.5 - a * b\n require gap >= 0";
    let p = proof(TWO, young);
    // Neither 1/3 nor 1/1.5 is rounded here.
    assert!(p.everywhere(), "{p:?}");
    assert!(p.methods.contains(&Method::Square));
}

#[test]
fn what_is_false_by_very_little_is_not_proven() {
    let young = "let gap = a ^ 3 / 3 + b * sqrt(b) / 1.5 - a * b\n require gap >= 1e-12";
    let p = proof(TWO, young);
    assert!(!p.everywhere() && p.holds < 1.0);
    let strict = "let gap = (a - b) ^ 2\n require gap > 0";
    assert!(!proof(TWO, strict).everywhere(), "it is zero where a = b");
    let means = "let gap = x ^ 3 + y ^ 3 + z ^ 3 - 3.0000001 * x * y * z\n require gap >= 0";
    assert!(!proof(THREE, means).everywhere());
}

#[test]
fn sums_of_squares() {
    // The arithmetic and the geometric mean of three numbers.
    let means = "let gap = x ^ 3 + y ^ 3 + z ^ 3 - 3 * x * y * z\n require gap >= 0";
    let p = proof(THREE, means);
    assert!(p.everywhere() && p.methods.contains(&Method::SumOfSquares));
    // Motzkin's polynomial is no sum of squares. With the box as weights it is one.
    let motzkin = "let m = a^4 * b^2 + a^2 * b^4 - 3 * a^2 * b^2 + 1\n require m >= 0";
    assert!(proof("input a in [-2, 2]\n input b in [-2, 2]", motzkin).everywhere());
    // Schur's inequality, which is zero along x = y = z and at three more points of each scale.
    let schur = "let gap = x*(x-y)*(x-z) + y*(y-x)*(y-z) + z*(z-x)*(z-y)\n require gap >= 0";
    let cube = "input x in [0, 2]\n input y in [0, 2]\n input z in [0, 2]";
    let p = proof(cube, schur);
    assert!(p.broken == 0.0, "it is true, whether or not that is found");
}

#[test]
fn the_sign_of_a_derivative_in_which_terms_cancel() {
    // Shannon's entropy of a coin reaches one bit at 1/2 and nowhere else.
    let entropy = "let bits = -a * log2(a) - (1 - a) * log2(1 - a)\n require bits <= 1";
    let p = proof("input a in [0.001, 0.999]", entropy);
    assert!(p.everywhere(), "{:?}", p.reasons);
    assert!(p.methods.contains(&Method::Slope));
    let less = "let bits = -a * log2(a) - (1 - a) * log2(1 - a)\n require bits <= 0.9999999999";
    let p = proof("input a in [0.001, 0.999]", less);
    assert!(!p.everywhere() && p.broken > 0.0);
    // The tangent of the logarithm, which touches it at 1.
    let tangent = "let gap = a - 1 - ln(a)\n require gap >= 0";
    assert!(proof("input a in [0.1, 11]", tangent).everywhere());
}

#[test]
fn identities() {
    let circle = "let one = sin(a) ^ 2 + cos(a) ^ 2\n let off = abs(one - 1)\n require off <= 0";
    assert!(proof("input a in [0, 9]", circle).everywhere());
    let roots = "let off = abs(hypot(3 * a, 4 * a) - 5 * a)\n require off <= 0";
    assert!(proof("input a in [0, 9]", roots).everywhere());
    let thirds = "let off = abs((a / 3 + a / 6) * 2 - a)\n require off <= 0";
    assert!(proof("input a in [-9, 9]", thirds).everywhere());
    let order = "let most = max(a, b) + min(a, b) - a - b\n require most <= 0";
    assert!(proof(TWO, order).everywhere());
    // Lagrange's identity, which is what the Cauchy-Schwarz inequality rests on.
    let schwarz = "let gap = (a*a + b*b) * (c*c + d*d) - (a*c + b*d) ^ 2\n require gap >= 0";
    let four = "input a in [-1, 2]\n input b in [-3, 3]\n input c in [-1, 5]\n input d in [0, 2]";
    assert!(proof(four, schwarz).everywhere());
}

#[test]
fn a_root_of_a_function_has_a_derivative() {
    // sqrt(e^a) is e^(a/2), and so is its slope, times a half. It has to end, whatever it finds.
    let text = "let gap = sqrt(exp(a)) - 1 - a / 2\n require gap >= 0";
    let p = proof("input a in [-1, 2]", text);
    assert!(p.broken == 0.0 && p.holds > 0.9, "{p:?}");
}

#[test]
fn an_absolute_value_is_one_of_two_formulas() {
    let text = "let gap = abs(a - b) - abs(b - a)\n require gap <= 0";
    assert!(proof(TWO, text).everywhere());
    // The triangle inequality.
    let text = "let gap = abs(a - 1) + abs(1 - b) - abs(a - b)\n require gap >= 0";
    let p = proof(TWO, text);
    assert_eq!(p.broken, 0.0);
    let text = "let gap = abs(a - 1) + abs(1 - b) - abs(a - b)\n require gap > 0";
    assert!(!proof(TWO, text).everywhere());
}

/// Numbers that look random and are the same every time.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self, below: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33).cast_signed() % below
    }
}

#[test]
fn no_polynomial_is_given_a_sign_it_does_not_have() {
    // Products of small factors, some of them squared, so that many touch zero. On a grid of whole
    // numbers and halves their value is exact in binary64, and it must agree with what was proven.
    let mut numbers = Numbers(11);
    let (mut proven, mut decided) = (0, 0);
    for _ in 0..250 {
        let mut factors: Vec<([i64; 3], i64)> = Vec::new();
        for _ in 0..=numbers.next(3) {
            let line = [
                numbers.next(7) - 3,
                numbers.next(7) - 3,
                numbers.next(7) - 3,
            ];
            factors.push((line, 1 + numbers.next(3)));
        }
        let plus = numbers.next(3) - 1;
        let value = |x: f64, y: f64| -> f64 {
            let product: f64 = factors
                .iter()
                .map(|([a, b, c], n)| (*a as f64 * x + *b as f64 * y + *c as f64).powi(*n as i32))
                .product();
            product + plus as f64
        };
        let written: Vec<String> = factors
            .iter()
            .map(|([a, b, c], n)| format!("({a} * a + {b} * b + {c}) ^ {n}"))
            .collect();
        let op = [">=", ">", "<=", "<"][numbers.next(4) as usize];
        let body = format!(
            "let v = {} + {plus}\n require v {op} 0",
            written.join(" * ")
        );
        let p = proof("input a in [-2, 2]\n input b in [-1, 3]", &body);
        proven += usize::from(p.everywhere());
        decided += usize::from(p.holds + p.broken > 0.9);
        for i in 0..=16 {
            for j in 0..=16 {
                let (x, y) = (-2.0 + f64::from(i) / 4.0, -1.0 + f64::from(j) / 4.0);
                let v = value(x, y);
                let holds = match op {
                    ">=" => v >= 0.0,
                    ">" => v > 0.0,
                    "<=" => v <= 0.0,
                    _ => v < 0.0,
                };
                for part in &p.parts {
                    let inside = part.sides[0].range.contains(x) && part.sides[1].range.contains(y);
                    if inside && let Some(verdict) = part.verdict {
                        assert_eq!(verdict, holds, "{body} at ({x}, {y}) is {v}");
                    }
                }
            }
        }
    }
    assert!(
        proven > 10 && decided > 150,
        "{proven} were proven and {decided} decided, so little was tested"
    );
}
