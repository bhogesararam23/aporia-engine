//! The function vocabulary of the language.
//!
//! One table answers three questions — is this name a function, how many arguments does it take,
//! and can it be folded into a constant — so the parser, the checker and the lowering all agree
//! without repeating themselves.

use crate::units::Unit;
use aporia_ir::Dimension;

/// A builtin and how it is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Func {
    pub name: &'static str,
    pub arity: usize,
    /// True when the result is a pure function of its arguments with no dependence on the model's
    /// parameters, i.e. it may appear in a unit annotation or a domain bound.
    pub constant: bool,
    /// True when the result is a predicate rather than a number.
    pub predicate: bool,
}

pub const FUNCS: &[Func] = &[
    Func {
        name: "abs",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "sqrt",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "cbrt",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "exp",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "ln",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "log2",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "log10",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "sin",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "cos",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "tan",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "asin",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "acos",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "atan",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "sinh",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "cosh",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "tanh",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "floor",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "ceil",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "round",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "trunc",
        arity: 1,
        constant: true,
        predicate: false,
    },
    Func {
        name: "atan2",
        arity: 2,
        constant: true,
        predicate: false,
    },
    Func {
        name: "hypot",
        arity: 2,
        constant: true,
        predicate: false,
    },
    Func {
        name: "min",
        arity: 2,
        constant: true,
        predicate: false,
    },
    Func {
        name: "max",
        arity: 2,
        constant: true,
        predicate: false,
    },
    Func {
        name: "pow",
        arity: 2,
        constant: true,
        predicate: false,
    },
    Func {
        name: "clamp",
        arity: 3,
        constant: true,
        predicate: false,
    },
    Func {
        name: "lerp",
        arity: 3,
        constant: true,
        predicate: false,
    },
    Func {
        name: "mod_pow",
        arity: 3,
        constant: false,
        predicate: false,
    },
    // `fma` is in the vocabulary because a fused multiply-add is an independent numerical path,
    // not just a faster one: writing `fma(a, b, c)` next to `a*b + c` gives APORIA two ways to get
    // the same answer and therefore something to compare.
    Func {
        name: "fma",
        arity: 3,
        constant: true,
        predicate: false,
    },
    Func {
        name: "finite",
        arity: 1,
        constant: false,
        predicate: true,
    },
];

#[must_use]
pub fn lookup(name: &str) -> Option<&'static Func> {
    FUNCS.iter().find(|f| f.name == name)
}

/// What somebody probably meant who called a function that does not exist.
#[must_use]
pub fn meant(name: &str) -> Option<String> {
    let known = [
        (
            "log",
            "`ln` is the natural logarithm, and there are `log10` and `log2`",
        ),
        ("lg", "`log10` is the decimal logarithm"),
        ("lb", "`log2` is the binary logarithm"),
        ("arcsin", "`asin` is the inverse of the sine"),
        ("arccos", "`acos` is the inverse of the cosine"),
        ("arctan", "`atan` is the inverse of the tangent"),
        ("power", "a power is written `x ^ n`"),
        ("factorial", "n! is `product(k in 1..n : k)`"),
        ("mod", "the remainder is written `a % b`"),
        (
            "integral",
            "for a sum over steps use `sum` or `loop`; for a differential equation, `flow`",
        ),
        (
            "integrate",
            "for a sum over steps use `sum` or `loop`; for a differential equation, `flow`",
        ),
        (
            "select",
            "a formula with cases is written `if a < b then x else y`",
        ),
        (
            "if",
            "a formula with cases is written `if a < b then x else y`",
        ),
        (
            "norm",
            "`hypot(x, y)` is the length of a vector with two entries",
        ),
        ("sum", "a sum is written `sum(k in 1..10 : 1 / k^2)`"),
        ("product", "a product is written `product(k in 1..10 : k)`"),
    ];
    if let Some((_, help)) = known.iter().find(|k| k.0 == name) {
        return Some((*help).to_string());
    }
    let names = FUNCS.iter().map(|f| f.name);
    crate::lower::nearest(name, names).map(|near| format!("did you mean `{near}`?"))
}

#[must_use]
pub fn is_constant_callable(name: &str) -> bool {
    lookup(name).is_some_and(|f| f.constant)
}

/// Names that mean the same thing in every model that does not declare them itself.
pub const NAMED_CONSTANTS: &[(&str, f64)] = &[
    ("pi", std::f64::consts::PI),
    ("tau", std::f64::consts::TAU),
    ("e", std::f64::consts::E),
    ("sqrt2", std::f64::consts::SQRT_2),
    ("inf", f64::INFINITY),
];

/// A constant of nature: its name, its value in coherent SI units, and the whole exponents of its
/// dimension in metre, kilogram, second, ampere, kelvin, mole and candela.
type Physical = (&'static str, f64, [i8; 7]);

/// Constants of nature whose value is exact by definition.
///
/// The first seven define the International System of Units (SI Brochure, 9th edition, section 2.2);
/// the others follow from them. A constant that is measured, such as Newton's constant of
/// gravitation, has an uncertainty and is not here: a model writes the value it means.
pub const PHYSICAL_CONSTANTS: &[Physical] = &[
    // The hyperfine transition frequency of caesium 133.
    ("caesium_frequency", 9_192_631_770.0, [0, 0, -1, 0, 0, 0, 0]),
    ("speed_of_light", 299_792_458.0, [1, 0, -1, 0, 0, 0, 0]),
    ("planck_constant", 6.626_070_15e-34, [2, 1, -1, 0, 0, 0, 0]),
    (
        "elementary_charge",
        1.602_176_634e-19,
        [0, 0, 1, 1, 0, 0, 0],
    ),
    ("boltzmann_constant", 1.380_649e-23, [2, 1, -2, 0, -1, 0, 0]),
    ("avogadro_constant", 6.022_140_76e23, [0, 0, 0, 0, 0, -1, 0]),
    // Lumens per watt, for light of 540 THz.
    ("luminous_efficacy", 683.0, [-2, -1, 3, 0, 0, 0, 1]),
    // Planck's constant over 2 pi.
    (
        "reduced_planck_constant",
        1.054_571_817_646_156_5e-34,
        [2, 1, -1, 0, 0, 0, 0],
    ),
    // Avogadro's constant times Boltzmann's constant, and times the elementary charge.
    (
        "molar_gas_constant",
        8.314_462_618_153_24,
        [2, 1, -2, 0, -1, -1, 0],
    ),
    (
        "faraday_constant",
        96_485.332_123_310_01,
        [0, 0, 1, 1, 0, -1, 0],
    ),
    // 2 pi^5 k^4 / (15 h^3 c^2).
    (
        "stefan_boltzmann_constant",
        5.670_374_419_184_429e-8,
        [0, 1, -3, 0, -4, 0, 0],
    ),
];

/// A constant of nature, with its unit.
#[must_use]
pub fn physical_constant(name: &str) -> Option<(f64, Unit)> {
    let (_, value, exponents) = PHYSICAL_CONSTANTS.iter().find(|(n, ..)| *n == name)?;
    let doubled = exponents.map(|e| e * 2);
    Some((*value, Unit::si(Dimension::from_halves(doubled))))
}

#[must_use]
pub fn named_constant(name: &str) -> Option<f64> {
    NAMED_CONSTANTS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units;

    #[test]
    fn every_function_name_is_unique_and_usable() {
        for (i, a) in FUNCS.iter().enumerate() {
            assert_ne!(a.name, "", "a builtin needs a name");
            assert!(a.arity >= 1);
            for b in FUNCS.iter().skip(i + 1) {
                assert_ne!(a.name, b.name, "duplicate builtin");
            }
        }
    }

    #[test]
    fn the_constants_that_follow_from_others_are_what_they_follow_from() {
        let of = |name: &str| physical_constant(name).unwrap_or_else(|| panic!("{name}"));
        let near = |(a, u): (f64, Unit), (b, v): (f64, Unit), name: &str| {
            assert!(((a - b) / a).abs() < 1e-15, "{name}: {a} and {b}");
            assert_eq!(u.dim, v.dim, "{name}");
        };
        let times = |(a, u): (f64, Unit), (b, v): (f64, Unit)| (a * b, u.mul(&v));
        let (h, hu) = of("planck_constant");
        near(
            of("reduced_planck_constant"),
            (h / std::f64::consts::TAU, hu),
            "reduced",
        );
        let n = of("avogadro_constant");
        near(
            of("molar_gas_constant"),
            times(n, of("boltzmann_constant")),
            "gas",
        );
        near(
            of("faraday_constant"),
            times(n, of("elementary_charge")),
            "faraday",
        );
        let ((k, ku), (c, cu)) = (of("boltzmann_constant"), of("speed_of_light"));
        near(
            of("stefan_boltzmann_constant"),
            (
                2.0 * std::f64::consts::PI.powi(5) * k.powi(4) / (15.0 * h.powi(3) * c * c),
                ku.pow(4).div(&hu.pow(3).mul(&cu.pow(2))),
            ),
            "Stefan-Boltzmann",
        );
        // And the units are the ones they are usually written in.
        let unit = |name: &str| units::lookup(name).unwrap();
        assert_eq!(of("elementary_charge").1.dim, unit("C").dim);
        assert_eq!(of("planck_constant").1.dim, unit("J").mul(&unit("s")).dim);
        assert_eq!(
            of("luminous_efficacy").1.dim,
            unit("lm").div(&unit("W")).dim
        );
    }

    #[test]
    fn lookup_finds_and_rejects() {
        assert_eq!(lookup("sqrt").map(|f| f.arity), Some(1));
        assert_eq!(lookup("clamp").map(|f| f.arity), Some(3));
        assert!(lookup("numpy").is_none());
    }

    #[test]
    fn finite_is_a_predicate_and_not_foldable() {
        let f = lookup("finite").unwrap();
        assert!(f.predicate);
        assert!(!f.constant);
        assert!(!is_constant_callable("finite"));
        assert!(is_constant_callable("sin"));
    }

    #[test]
    fn named_constants_are_the_ones_a_model_would_expect() {
        assert_eq!(named_constant("pi"), Some(std::f64::consts::PI));
        assert_eq!(named_constant("gravity"), None);
    }
}
