//! Every word that the language knows, how it is used, and what it means in one sentence. An editor shows them.

/// What kind of word it is, which an editor shows in different colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// It begins a line.
    Statement,
    /// It stands inside of one.
    Part,
    Function,
}

#[derive(Clone, Copy, Debug)]
pub struct Word {
    pub word: &'static str,
    pub role: Role,
    pub form: &'static str,
    pub meaning: &'static str,
}

const fn word(word: &'static str, role: Role, form: &'static str, meaning: &'static str) -> Word {
    Word {
        word,
        role,
        form,
        meaning,
    }
}

use Role::{Function, Part, Statement};

#[rustfmt::skip]
pub const WORDS: &[Word] = &[
    word("model", Statement, "model name \"what it is about\" { ... }", "A model: quantities, how they are calculated, and what should be true."),
    word("input", Statement, "input x : m in [0, 5]", "A quantity that varies, with its unit and its range."),
    word("output", Statement, "output y : m", "A quantity that a program outside calculates."),
    word("state", Statement, "state x : m = 1.0", "A quantity with a first value that steps move on."),
    word("const", Statement, "const g = 9.81 m/s^2", "A number that is known when the model is read."),
    word("fn", Statement, "fn area(w : m, h : m) : m^2 = w * h", "A function. It sees its arguments and the constants above it."),
    word("use", Statement, "use heron_formula", "The constants, functions and `let` lines of a law of the catalogue, or of a file beside this one."),
    word("let", Statement, "let y = 2 * x", "Calculates something. Every one of them is a result."),
    word("assume", Statement, "assume a <= b + c", "What the rules may take for granted: they are about the inputs for which it is true."),
    word("require", Statement, "require y <= 50 m", "What should be true for every input."),
    word("solve", Statement, "solve x in [0, 2] : x^2 = a", "A number that an equation determines."),
    word("loop", Statement, "loop k in 1..n { ... }", "Steps that are carried out one after another."),
    word("advance", Statement, "advance x = x + v * dt", "Gives a state its next value, inside of a loop."),
    word("watch", Statement, "watch x", "Records a value in every round of a loop."),
    word("flow", Statement, "flow 10 s { x' = v }", "Moves states along a differential equation."),
    word("check", Statement, "check even(x wrt t)", "A relation between two runs of the model, for `aporia run`."),
    word("in", Part, "in [0, 1]", "The range of a quantity."),
    word("wrt", Part, "wrt x", "With respect to an input."),
    word("within", Part, "require a == b within 1e-6", "How far the two sides may differ."),
    word("has", Part, "has 2 solutions", "How many solutions an equation has."),
    word("solutions", Part, "has 2 solutions", "How many solutions an equation has."),
    word("solution", Part, "has 1 solution", "How many solutions an equation has."),
    word("steps", Part, "flow 10 s in 100 steps { ... }", "How many steps `aporia run` takes."),
    word("to", Part, "speed to m/s", "The same quantity in another unit."),
    word("if", Part, "if x > 0 then a else b", "A formula with cases. Only the case that applies has to have a value."),
    word("then", Part, "if x > 0 then a else b", "A formula with cases. Only the case that applies has to have a value."),
    word("else", Part, "if x > 0 then a else b", "A formula with cases. Only the case that applies has to have a value."),
    word("and", Part, "a < b and b < c", "Both are true."),
    word("or", Part, "a < b or b < c", "One of them is true, or both."),
    word("not", Part, "not a < b", "It is false."),
    word("implies", Part, "x > 0 implies ln(x) <= x - 1", "Where the first is true, the second is. Where it is not, the second needs no value."),
    word("true", Part, "true", "What is always so."),
    word("false", Part, "false", "What is never so."),
    word("sum", Function, "sum(k in 1..10 : 1 / k^2)", "Adds over whole numbers, both ends included."),
    word("product", Function, "product(k in 1..5 : k)", "Multiplies over whole numbers, both ends included."),
    word("abs", Function, "abs(x)", "The size of x without its sign."),
    word("sqrt", Function, "sqrt(x)", "The square root. It exists for x >= 0."),
    word("cbrt", Function, "cbrt(x)", "The cube root."),
    word("exp", Function, "exp(x)", "e to the power of x."),
    word("ln", Function, "ln(x)", "The natural logarithm. It exists for x > 0."),
    word("log2", Function, "log2(x)", "The logarithm to the base 2. It exists for x > 0."),
    word("log10", Function, "log10(x)", "The logarithm to the base 10. It exists for x > 0."),
    word("sin", Function, "sin(x)", "The sine of an angle in `rad`."),
    word("cos", Function, "cos(x)", "The cosine of an angle in `rad`."),
    word("tan", Function, "tan(x)", "The tangent of an angle in `rad`."),
    word("asin", Function, "asin(x)", "The angle whose sine is x. It exists for -1 <= x <= 1."),
    word("acos", Function, "acos(x)", "The angle whose cosine is x. It exists for -1 <= x <= 1."),
    word("atan", Function, "atan(x)", "The angle whose tangent is x."),
    word("sinh", Function, "sinh(x)", "The hyperbolic sine."),
    word("cosh", Function, "cosh(x)", "The hyperbolic cosine."),
    word("tanh", Function, "tanh(x)", "The hyperbolic tangent."),
    word("floor", Function, "floor(x)", "The largest whole number that is not above x."),
    word("ceil", Function, "ceil(x)", "The smallest whole number that is not below x."),
    word("round", Function, "round(x)", "The nearest whole number. Halves are rounded away from zero."),
    word("trunc", Function, "trunc(x)", "x without what stands behind the point."),
    word("atan2", Function, "atan2(y, x)", "The angle of the point (x, y)."),
    word("hypot", Function, "hypot(x, y)", "The length of a vector with two entries."),
    word("min", Function, "min(x, y)", "The smaller of the two."),
    word("max", Function, "max(x, y)", "The larger of the two."),
    word("pow", Function, "pow(x, y)", "x to the power of y, as `x ^ y`."),
    word("clamp", Function, "clamp(x, low, high)", "x, or the end of the range that it is beyond."),
    word("lerp", Function, "lerp(a, b, t)", "a + (b - a) * t."),
    word("mod_pow", Function, "mod_pow(b, e, m)", "The remainder of b^e divided by m, for whole numbers."),
    word("fma", Function, "fma(x, y, z)", "x * y + z, rounded once."),
    word("finite", Function, "finite(x)", "Whether x is a number, and neither infinite nor undefined."),
];

#[must_use]
pub fn lookup(name: &str) -> Option<&'static Word> {
    WORDS.iter().find(|w| w.word == name)
}

#[cfg(test)]
mod tests {
    use super::{Role, WORDS, lookup};
    use crate::builtins::FUNCS;
    use crate::token::Keyword;

    #[test]
    fn every_function_and_every_keyword_is_explained() {
        for f in FUNCS {
            let word = lookup(f.name).expect(f.name);
            assert_eq!(word.role, Role::Function, "{}", f.name);
            let arguments = word.form.matches(',').count() + 1;
            assert_eq!(arguments, f.arity, "{}", word.form);
        }
        for (at, word) in WORDS.iter().enumerate() {
            assert!(word.meaning.ends_with('.'), "{}", word.word);
            assert!(word.form.contains(word.word), "{}", word.word);
            assert!(
                WORDS[..at].iter().all(|w| w.word != word.word),
                "twice: {}",
                word.word
            );
            let known = crate::builtins::lookup(word.word).is_some()
                || Keyword::from_word(word.word).is_some()
                || include_str!("parser.rs").contains(&format!("\"{}\"", word.word))
                || include_str!("expand.rs").contains(&format!("\"{}\"", word.word));
            assert!(known, "`{}` is no word of the language", word.word);
        }
        // Whatever the lexer takes for a keyword.
        let text = include_str!("token.rs");
        for line in text.lines().filter(|l| l.contains("=> Self::")) {
            let Some(word) = line.split('"').nth(1) else {
                continue;
            };
            assert!(lookup(word).is_some(), "{word} is not explained");
        }
    }
}
