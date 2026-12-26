//! The enclosures against values that were calculated some other way.
//!
//! The numbers below come from Python's `decimal` with 80 digits: `exp` and `ln` are its own, the others
//! are series summed there. Each value is written as two binary64 numbers whose exact sum is the value
//! to about 32 digits, so "is it inside" can be asked far below the last digit of a single one.

#![allow(
    clippy::unreadable_literal,
    clippy::approx_constant,
    reason = "a table of calculated digits"
)]

use aporia_proof::{Interval, elementary as f};

type Function = fn(Interval) -> Interval;

/// The function, the argument, and the value as a sum of two numbers.
const VALUES: &[(&str, f64, f64, f64)] = &[
    ("exp", 1.0, 2.718281828459045, 1.4456468917292502e-16),
    ("exp", -1.0, 0.36787944117144233, -1.2428753672788363e-17),
    ("exp", 0.1, 1.1051709180756477, -8.149523913327619e-17),
    ("exp", -0.3, 0.7408182206817179, -1.805530505953e-18),
    ("exp", 5e-09, 1.000000005, 4.288735498005689e-17),
    ("exp", 17.25, 31015573.27448223, -7.551532368086927e-10),
    ("exp", -33.3, 3.4513877443742162e-15, 4.2123472891974585e-32),
    (
        "exp",
        300.7,
        3.911566412479153e+130,
        -2.2210200263893878e+114,
    ),
    ("exp", -700.1, 8.921404266525102e-305, -3.216e-321),
    (
        "exp",
        709.7,
        1.6549840276802644e+308,
        -4.1236453850611414e+291,
    ),
    ("ln", 2.0, 0.6931471805599453, 2.3190468138462996e-17),
    ("ln", 0.5, -0.6931471805599453, -2.3190468138462996e-17),
    ("ln", 0.1, -2.3025850929940455, -1.7150243628057985e-16),
    (
        "ln",
        1.0000001,
        9.999999505838704e-08,
        1.5249709528441489e-24,
    ),
    ("ln", 0.9999, -0.00010000500033334732, 4.110491732511812e-21),
    ("ln", 3e-300, -689.6769156095456, 3.55803606729799e-14),
    ("ln", 7.5e+200, 462.5319216193514, -6.382757810524808e-15),
    ("ln", 5e-320, -735.2178029785398, -1.1864181232543711e-14),
    (
        "ln",
        1.4142135623730951,
        0.3465735902799727,
        2.4442169414592898e-17,
    ),
    (
        "ln",
        123456.789,
        11.723646487185881,
        -4.1025541885795297e-16,
    ),
    ("log2", 3.0, 1.584962500721156, 1.0579781240112554e-16),
    ("log2", 0.1, -3.321928094887362, -8.607608910198627e-17),
    (
        "log2",
        10000000000.0,
        33.219280948873624,
        -1.0029177421267835e-15,
    ),
    ("log2", 1e-07, -23.253496664211536, -7.843277266911077e-16),
    ("log10", 2.0, 0.3010299956639812, -2.8037281277851704e-18),
    ("log10", 0.1, -1.0, 2.4108186663832177e-17),
    (
        "log10",
        12345.678,
        4.091514945509202,
        -4.244576402128554e-16,
    ),
    ("log10", 7e-09, -8.154901959985743, -1.0449792810021483e-16),
    ("sin", 0.1, 0.09983341664682815, 3.08001512929492e-18),
    ("sin", 1.0, 0.8414709848078965, 1.776845092935536e-18),
    ("sin", -2.5, -0.5984721441039565, 5.521403334082375e-17),
    ("sin", 3.0, 0.1411200080598672, 8.577269787017502e-18),
    (
        "sin",
        3.141592653589793,
        1.2246467991473532e-16,
        -2.99476980971834e-33,
    ),
    ("sin", 6.3, 0.016813900484349713, -9.350306376177053e-20),
    ("sin", 100.0, -0.5063656411097588, -3.050947053792115e-18),
    ("sin", -1000.5, -0.9952739571052135, -5.1293231726011145e-17),
    ("sin", 123456.7, -0.9993042698836204, 5.25847130950797e-18),
    ("sin", 1e-09, 1e-09, -1.6666666666666669e-28),
    ("cos", 0.1, 0.9950041652780258, -5.50210156918377e-17),
    ("cos", 1.0, 0.5403023058681398, -4.760954612604417e-17),
    ("cos", -2.5, -0.8011436155469337, -1.8674742705085553e-17),
    (
        "cos",
        1.5707963267948966,
        6.123233995736766e-17,
        -1.4973849048591698e-33,
    ),
    ("cos", 4.7, -0.01238866346289056, 8.343269805100501e-19),
    ("cos", 100.0, 0.8623188722876839, 4.334809858136501e-17),
    ("cos", -1000.5, 0.09710690144438526, 3.9534046844460945e-18),
    (
        "cos",
        123456.7,
        -0.03729579322610432,
        -1.894714492422098e-18,
    ),
    ("tan", 0.1, 0.10033467208545055, 1.5035002650032697e-18),
    ("tan", 1.0, 1.5574077246549023, -6.186464176037592e-17),
    ("tan", -1.5, -14.101419947171719, -6.270315165067482e-16),
    ("tan", 1.57, 1255.7655915007897, -4.905371300143858e-14),
    ("tan", 3.2, 0.058473854459578645, 1.1755704954367117e-18),
    ("tan", 100.0, -0.5872139151569291, 3.488284783926625e-17),
    ("atan", 0.1, 0.09966865249116204, -5.190520336352787e-18),
    ("atan", 0.7, 0.6107259643892086, 2.2418914462967458e-17),
    ("atan", 1.0, 0.7853981633974483, 3.061616997868383e-17),
    ("atan", 1.5, 0.982793723247329, 1.3903311031230998e-17),
    ("atan", -3.0, -1.2490457723982544, 2.196203799612311e-18),
    (
        "atan",
        1000000.0,
        1.5707953267948966,
        -2.0700964655603606e-17,
    ),
    ("atan", 1e-08, 1e-08, -3.3333333333333335e-25),
    ("asin", 0.1, 0.1001674211615598, 2.1219721077803427e-18),
    ("asin", -0.5, -0.5235987755982989, 5.360408832255455e-17),
    ("asin", 0.99999, 1.5663241871131188, 4.19575021548399e-17),
    (
        "asin",
        0.9999999999,
        1.5707821846586878,
        -8.907342810845866e-17,
    ),
    (
        "asin",
        1e-07,
        1.0000000000000017e-07,
        -5.3869007443623626e-24,
    ),
    ("acos", 0.1, 1.4706289056333368, 3.599216618329489e-18),
    ("acos", -0.5, 2.0943951023931957, -2.144163532902182e-16),
    (
        "acos",
        0.99999,
        0.0044721396817777506,
        1.9287956678287965e-19,
    ),
    (
        "acos",
        -0.99999,
        3.1371205139080156,
        -1.1885476281282376e-16,
    ),
    ("sinh", 0.1, 0.10016675001984403, 3.3613961287681504e-18),
    ("sinh", -2.0, -3.6268604078470186, -1.9291196578353674e-16),
    ("sinh", 20.0, 242582597.70489514, -7.865629467297586e-10),
    (
        "sinh",
        -300.0,
        -9.712131976206279e+129,
        -5.5715726850878496e+113,
    ),
    ("cosh", 0.1, 1.0050041680558035, 9.55546062395436e-17),
    ("cosh", -2.0, 3.7621956910836314, 7.146584908813439e-17),
    ("cosh", 20.0, 242582597.70489514, 1.2745906757087991e-09),
    (
        "cosh",
        300.0,
        9.712131976206279e+129,
        5.5715726850878496e+113,
    ),
    ("tanh", 0.1, 0.09966799462495582, 3.542433877641546e-18),
    ("tanh", -2.0, -0.9640275800758169, 1.9413550547557176e-17),
    ("tanh", 8.0, 0.9999997749296758, 4.556169644130666e-17),
    ("tanh", 0.001, 0.0009999996666668, 1.7800613799166557e-20),
    ("cbrt", 2.0, 1.2599210498948732, -2.589933375300507e-17),
    ("cbrt", 10.0, 2.154434690031884, -9.273902111110189e-17),
    ("cbrt", -0.1, -0.4641588833612779, 2.074809740501457e-17),
    (
        "cbrt",
        1e+100,
        2.1544346900318838e+33,
        -1.152413857452321e+17,
    ),
];

fn function(name: &str) -> Function {
    match name {
        "exp" => f::exp,
        "ln" => f::ln,
        "log2" => |x| f::log(x, 2.0),
        "log10" => |x| f::log(x, 10.0),
        "sin" => f::sin,
        "cos" => f::cos,
        "tan" => |x| f::tan(x).expect("no pole at this argument"),
        "atan" => f::atan,
        "asin" => f::asin,
        "acos" => f::acos,
        "sinh" => f::sinh,
        "cosh" => f::cosh,
        "tanh" => f::tanh,
        "cbrt" => f::cbrt,
        other => panic!("no function {other}"),
    }
}

#[test]
fn the_exact_value_lies_inside_and_the_interval_is_narrow() {
    for &(name, x, high, low) in VALUES {
        let got = function(name)(Interval::point(x));
        // `high + low` against an end point, without rounding: the difference to `high` is exact for
        // neighbours of it.
        assert!(
            got.lo - high <= low && low <= got.hi - high,
            "{name}({x}) = {high} + {low} is not in {got:?}"
        );
        let scale = high.abs().max(1e-300);
        // Near the ends of [-1, 1] the arc cosine is a difference of two close numbers.
        let wide = if name == "acos" || name == "asin" {
            1e-10
        } else {
            1e-13
        };
        assert!(
            got.width() / scale < wide || got.width() < 1e-15 || high.abs() < 1e-300,
            "{name}({x}): {got:?} is {} wide",
            got.width()
        );
    }
}

#[test]
fn between_the_end_points_nothing_escapes() {
    // Every function on a wide interval has to hold its values at a thousand points inside it.
    for &(name, x, _, _) in VALUES {
        if name == "tan" {
            continue;
        }
        let g = function(name);
        let reach = if name.starts_with("as") || name.starts_with("ac") {
            (1.0 - x.abs()) / 2.0
        } else {
            x.abs() * 0.4 + 0.01 * f64::from(u8::from(!matches!(name, "ln" | "log2" | "log10")))
        };
        let wide = Interval::new(x - reach, x + reach);
        let all = g(wide);
        for i in 0..=1000 {
            let at = (wide.lo + wide.width() * f64::from(i) / 1000.0).clamp(wide.lo, wide.hi);
            let here = g(Interval::point(at));
            assert!(
                all.lo <= here.hi && here.lo <= all.hi,
                "{name} on {wide:?} is {all:?}, but at {at} it is {here:?}"
            );
        }
    }
}

#[test]
fn turning_points_and_poles_are_seen() {
    let pi = std::f64::consts::PI;
    assert_eq!(f::sin(Interval::new(1.0, 2.0)).hi, 1.0);
    assert_eq!(f::cos(Interval::new(3.0, 3.3)).lo, -1.0);
    assert_eq!(f::sin(Interval::new(0.0, 7.0)), Interval::new(-1.0, 1.0));
    assert!(
        f::tan(Interval::new(1.0, 2.0)).is_none(),
        "a pole at half pi"
    );
    assert!(f::tan(Interval::new(2.0, 4.0)).is_some());
    assert_eq!(f::cosh(Interval::new(-1.0, 2.0)).lo, 1.0);
    assert!(
        f::sin(Interval::point(pi)).lo > 0.0,
        "binary64 pi is below pi"
    );
}

#[test]
fn whole_powers_know_their_sign() {
    let x = Interval::new(-2.0, 3.0);
    assert_eq!(f::powi(x, 2), Interval::new(0.0, 9.0));
    assert_eq!(f::powi(x, 3), Interval::new(-8.0, 27.0));
    assert_eq!(f::powi(x, 0), Interval::ONE);
    assert_eq!(f::cbrt(Interval::point(27.0)), Interval::point(3.0));
}
