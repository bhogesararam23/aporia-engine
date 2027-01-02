# The model language

A `.ap` file says three things: which quantities there are, how they are calculated, and what should be true. This page is
the whole language. Every example on it is run by [a test](../software/crates/aporia-cli/tests/language.rs), and the lists
of functions, units and constants are compared with those in the program, so the page cannot be out of date.

- [A model in five minutes](#a-model-in-five-minutes)
- [Quantities](#quantities) · [Units](#units) · [Formulas](#formulas) · [Functions](#functions)
- [Vectors, matrices and complex numbers](#vectors-matrices-and-complex-numbers)
- [Steps](#steps) · [Rules](#rules) · [Conditions](#conditions) · [Relations between runs](#relations-between-runs)
- [Another model in this one](#another-model-in-this-one)
- [Equations and differential equations](#equations-and-differential-equations)
- [A program of yours instead of formulas](#a-program-of-yours-instead-of-formulas)
- [What a number means](#what-a-number-means)
- [What cannot be written](#what-cannot-be-written)
- [Grammar](#grammar)

## A model in five minutes

How fast may a car drive so that it stops within 50 m? Write `stop.ap`:

```aporia broken
model stop "a car that reacts in one second stops within 50 m" {
  const gravity = 9.81 m/s^2

  input speed : km/h in [10, 120]
  input grip in [0.6, 0.8]            # 0.7 is a dry road

  let v = speed to m/s
  let distance = v * 1 s + v^2 / (2 * grip * gravity)

  require distance <= 50 m
}
```

- `const` is a number that does not vary, with its unit.
- `input` is a quantity that does, with the range you want to know about.
- `let` calculates something. Every `let` is a result, and is reported.
- `require` says what should be true.

`aporia prove stop.ap` answers for **every** speed and grip in these ranges, and not for samples. The rule is false for part of
them, and the answer says for which: that border is what one wanted to know. `aporia examine stop.ap` says the statement
back in words, with its units. `aporia run stop.ap` samples it, and works for models that cannot be proven.

Change the range to `[10, 60]` and it is proven:

```aporia proven
model stop "a car that reacts in one second stops within 50 m" {
  const gravity = 9.81 m/s^2
  input speed : km/h in [10, 60]
  input grip in [0.6, 0.8]
  let v = speed to m/s
  let distance = v * 1 s + v^2 / (2 * grip * gravity)
  require distance <= 50 m
}
```

**Something was not accepted?** The message says what to write instead. More models to start from: `aporia domains` lists
[153 laws](domains.md), and `aporia domains show NAME` prints one.

## Quantities

| line | what it is |
|---|---|
| `const g = 9.81 m/s^2` | a number that is known when the model is read. It is made of numbers and constants above it |
| `input x : m in [0, 5]` | varies between two ends, which both belong to the range |
| `input x : m in (0, 5]` | the same without the 0 |
| `input x : m in [0, inf)` | every number from zero on. `aporia prove` can answer for all of them; `aporia run` draws samples and needs an end |
| `input n : count in [1, 40]` | varies over the whole numbers |
| `input r in {0.5, 1, 2}` | takes one of a few values, at least two |
| `let y : m = 2 * x` | is calculated. The unit is optional, and is compared with the one that comes out |
| `state e = 1.0` | has a first value and is moved on by [steps](#steps) |

A text in quotes behind a line describes it. A comment begins with `#` or `//` and ends with the line; `/* … */` can be longer.
One statement per line, or several with `;` between them. A line goes on inside `(` and `[`, after an operator, and when the next line
begins with one:

```aporia proven
input x in [0, 1]
let y = (x + 1
         + x^2)
        / 3
require y <= 1
    and y >= 0
```

[`aporia fmt`](cli.md#aporia-fmt) puts spaces and indentation into one form.

**Names** are made of letters, digits and `_`. A Greek letter *is* the word for it: `θ` and `theta` are the same name, `Δt` is `Delta_t`,
`π` is `pi`. Letters of other scripts are refused, because some look like Latin ones. A dot stands only between
[another model](#another-model-in-this-one) and a name in it.

```aporia proven
input θ : rad in [0, π/2]
let Δ = sin(theta)² + cos(θ)²
require 0.99 ≤ Delta ≤ 1.01
```

A name of the model wins over a constant of the language: with `input e in [0, 1]`, `e` is that input and not Euler's number.

## Units

A quantity has its unit behind a colon, and a number has it behind itself: `9.81 m/s^2`, `4 J/(mol*K)`, `50 1/s`, `-5 km`. **Such a unit has
no space in it.** `2 m/s` is a speed, and `2 m / t` is a length divided by the quantity `t`. When a name behind the slash is a
unit and a quantity of the model at once, the line is refused.

Without a unit a quantity is a plain number. A plain number next to a quantity takes its unit: with `x : m`, `x + 3` adds three
metres.

**Different units do not mix.** `m + s` is refused, and so is `km + m`, which is the mistake one does not see. A conversion is
written with `to`, which binds less tightly than every operator:

```aporia proven
input a : km in [1, 2]
input b : m in [1, 2]
let sum = (a to m) + b
require sum >= 1001
```

```aporia refused mix km and m, a factor of 1000
input a : km in [1, 2]
input b : m in [1, 2]
let sum = a + b
```

In `v to m/s` with `v` in km/h the number is multiplied by 5 and divided by 18, so nothing is lost in the real numbers. A
*number* with a unit is counted in the unit of what it meets, so `require distance <= 5 km` is fine for a distance in metres.

`sin`, `exp`, `ln` and their like take a plain number or an angle in `rad`. For degrees write `sin(angle to rad)`; to take the
logarithm of a length, divide it by one: `ln(d / 1 m)`.

| | |
|---|---|
| base units | `m` `metre` `meter`, `kg` `kilogram`, `s` `second` `sec`, `A` `ampere` `amp`, `K` `kelvin`, `mol` `mole`, `cd` `candela` |
| units with names | `rad` `radian`, `sr` `steradian`, `Hz` `hertz`, `N` `newton`, `Pa` `pascal`, `J` `joule`, `W` `watt`, `C` `coulomb`, `V` `volt`, `F` `farad`, `Ohm` `ohm`, `S` `siemens`, `Wb` `weber`, `T` `tesla`, `H` `henry`, `lm` `lumen`, `lx` `lux`, `Bq` `becquerel`, `Gy` `gray`, `Sv` `sievert`, `kat` `katal` |
| length, volume | `km` `cm` `mm` `um` `nm` `au`, `L` `litre` `mL` |
| time | `ms` `us` `ns` `min` `h` `hr` `hour` `day`, `kHz` `MHz` `GHz` |
| mass, amount | `g` `gram` `mg` `ug` `t`, `mmol` `kmol` |
| force, pressure | `kN` `MN`, `hPa` `kPa` `MPa` `GPa` `bar` |
| energy, power | `kJ` `MJ` `GJ` `kWh` `eV` `keV` `MeV` `GeV`, `mW` `kW` `MW` `GW` |
| electricity | `mV` `kV`, `mA` `uA` `kA`, `kOhm` `MOhm`, `uF` `nF` `pF`, `mT` |
| plain numbers | `count`, `percent`, `deg` |

These are the International System of Units ([SI Brochure](https://www.bipm.org/en/publications/si-brochure), 9th edition) and what is
commonly used beside it. There are no degrees Celsius, because converting them needs an offset: work in kelvin.

## Formulas

From what binds most tightly to what binds least:

| | |
|---|---|
| `x ^ n` | a power, also written `x ** n` and `x²`. `2^3^2` is `2^(3^2)`, and `-x^2` is `-(x^2)` |
| `-x`, `not c` | |
| `x * y`, `x / y`, `x % y` | `/` always gives a real number: `1/3` is a third. `%` is the remainder that is never negative |
| `x + y`, `x - y` | |
| `x < y`, `<=`, `>`, `>=`, `==`, `!=`, `~` | `a < b <= c` is `a < b and b <= c`. `~` is "nearly equal" |
| `c and d`, then `c or d` | |
| `x to unit` | a conversion |

`if c then a else b` is a formula with cases. Its last part reaches as far as it can: put brackets around the whole. Only the case that
applies has to have a value, so this is defined everywhere:

```aporia proven
input x in [-1, 2]
let root = if x > 0 then sqrt(x) else 0
require root <= 1.5
```

Cases can follow each other:

```aporia proven
input income in [0, 200000]
let tax = if income <= 10000 then 0
          else if income <= 50000 then 0.2 * (income - 10000)
          else 8000 + 0.4 * (income - 50000)
require tax <= 0.4 * income
```

`sum(k in 1..10 : 1 / k^2)` and `product(k in 1..5 : k)` add and multiply over whole numbers, both ends included. They are written
out when the model is read, so their ends have to be known then, and a sum has at most 1000 terms.

```aporia proven
input r in [0, 0.5]
let series = sum(k in 0..5 : r^k)
let factorial = product(k in 1..5 : k)
require series <= 2
require 120 <= factorial <= 120
```

## Functions

| | |
|---|---|
| roots, powers | `sqrt(x)` `cbrt(x)` `pow(x, y)` `exp(x)` `ln(x)` `log2(x)` `log10(x)` `hypot(x, y)` |
| angles | `sin(x)` `cos(x)` `tan(x)` `asin(x)` `acos(x)` `atan(x)` `atan2(y, x)` `sinh(x)` `cosh(x)` `tanh(x)` |
| whole numbers | `floor(x)` `ceil(x)` `round(x)` `trunc(x)`, and `mod_pow(b, e, m)` for `b^e % m` |
| choosing | `abs(x)` `min(x, y)` `max(x, y)` `clamp(x, low, high)` |
| two in one step | `fma(x, y, z)` is `x*y + z` rounded once; `lerp(a, b, t)` is `a + (b - a)*t` |
| a condition | `finite(x)`: `x` is neither infinite nor "not a number" |

**Functions of your own** have arguments, with a unit where you want it checked:

```aporia proven
fn kinetic(m : kg, v : m/s) : J = m * v^2 / 2
input mass : kg in [800, 2000]
input speed : km/h in [0, 50]
let energy = kinetic(mass, speed to m/s)
require energy <= 200 kJ
```

A function sees its arguments and the constants above it, and no other quantity of the model: give it what it needs. It cannot
call itself. It is written out where it is called, so a proof is about the formula and never about a function that somebody
else might read differently.

**Constants** are `pi`, `tau`, `e`, `sqrt2` and `inf`. These bring their unit, and are exact by definition:

| name | value | unit |
|---|---|---|
| `caesium_frequency` | 9 192 631 770 | Hz |
| `speed_of_light` | 299 792 458 | m/s |
| `planck_constant` | 6.626 070 15 × 10⁻³⁴ | J s |
| `elementary_charge` | 1.602 176 634 × 10⁻¹⁹ | C |
| `boltzmann_constant` | 1.380 649 × 10⁻²³ | J/K |
| `avogadro_constant` | 6.022 140 76 × 10²³ | 1/mol |
| `luminous_efficacy` | 683 | lm/W |
| `reduced_planck_constant` | `planck_constant` / 2π | J s |
| `molar_gas_constant` | `avogadro_constant` × `boltzmann_constant` | J/(mol K) |
| `faraday_constant` | `avogadro_constant` × `elementary_charge` | C/mol |
| `stefan_boltzmann_constant` | 2π⁵k⁴ / (15h³c²) | W/(m² K⁴) |

Newton's constant of gravitation is measured and not exact, so a model writes the value it means.

## Vectors, matrices and complex numbers

Behind the colon of an input, a state, a `let` or an argument of a function can stand a shape:

```aporia proven
input x : vector 3 in [-1, 1]
input y : vector 3 in [-1, 1]
require dot(x, y)^2 <= dot(x, x) * dot(y, y)
```

| shape | what it is |
|---|---|
| `vector 3` | three numbers, `x[1]` to `x[3]`, and `[a, b, c]` written out |
| `matrix 2 by 3` | rows and columns, `A[2, 1]`, and `[[1, 0, 0], [0, 1, 0]]` written out row by row |
| `symmetric 3` | an input that is its own transpose: one value for each pair of entries |
| `complex`, `complex vector 2` | numbers with a real and an imaginary part |

A unit goes behind `of`, as in `input f : vector 3 of N in [-5, 5]`, and a range is for every entry. The sides are known when
the model is read, and are at most 16.

| | |
|---|---|
| `A * B`, `A * x`, `s * A`, `x / s`, `A ^ 3`, `x + y` | the algebra of matrices. `x * y` of two vectors is refused: say which product |
| `dot(x, y)`, `norm(x)`, `cross(x, y)` | the scalar product, which conjugates `x`; the length; and the vector product in three dimensions |
| `transpose(A)`, `dagger(A)` | the transpose, and the conjugate transpose |
| `det(A)`, `trace(A)`, `inverse(A)`, `identity(3)` | a determinant of at most 5 rows, an inverse of at most 4 |
| `positive_definite(A)`, `positive_semidefinite(A)` | conditions on a symmetric matrix, by Sylvester's criterion: its minors |
| `complex(a, b)`, `re(z)`, `im(z)`, `conj(z)`, `arg(z)` | and `abs(z)` and `exp(z)` of a complex number |

Each of them is **written out into its entries** before the model gets a meaning. `x : vector 3` is the inputs `x_1`, `x_2`,
`x_3`; `A[2, 1]` is `A_2_1`; a complex `z` is `z_re` and `z_im`. These are the names in a report, in a counterexample and in
the statement in Lean. So a proof about a matrix is a proof about its entries, and nothing has to be trusted about how a
matrix product is evaluated.

A rule with `==` is about every entry, and `!=` says that some entry differs. Vectors and complex numbers are not smaller or
larger than one another. `assume` takes a condition on a matrix:

```aporia proven
input a : matrix 2 by 2 in [-1, 1]
input v : vector 2 in [-1, 1]
require dot(a * v, a * v) <= trace(transpose(a) * a) * dot(v, v)
```

```aporia proven
input s : symmetric 2 in [-1, 1]
assume positive_definite(s)
require trace(s) > 0
```

```aporia proven
input z : complex in [-2, 2]
require re(z * conj(z)) >= 0
require im(z * conj(z)) == 0
```

The entries of a state take their new values at once, so `advance v = R * v` is about the old `v` on the right:

```aporia proven
state v : vector 2 = [1.0, 0.0]
loop 4 {
  advance v = [[0, -1], [1, 0]] * v
}
let length_squared = dot(v, v)
require length_squared == 1
```

```aporia refused is not multiplied by
input x : vector 3 in [0, 1]
let s = x * x
require s >= 0
```

## Steps

A simulation has a state, and a loop that moves it on:

```aporia proven
model bank "3% a year for 24 years doubles the money" {
  state money = 1.0
  loop year in 1..24 {
    let interest = 0.03 * money
    advance money = money + interest
    watch money
  }
  let end = money
  require end >= 2
}
```

- `loop 41 { … }` runs 41 times. `loop k in 1..n { … }` counts as well, both ends included, and `k` is known only inside.
- `advance` gives a state its next value. The lines run one after the other: a line below sees the new value.
- `let` inside a loop belongs to one round. `watch` records a value in each round, for `aporia run`.
- The number of rounds may be an input: with `input n : count in [1, 40]`, `loop n { … }`. A proof can then hold for every `n`, by
  mathematical induction.

There is no `while`. A loop whose length depends on what it calculates can run for ever, and no proof would follow it.

## Rules

| | |
|---|---|
| `require y <= 5 m` | one comparison with `<`, `<=`, `>`, `>=` |
| `require 0 <= y <= 5` | two of them, reported separately, as with `and` |
| `require y in [0, 5]` | the same |
| `require y == 3` | equal up to one part in a thousand million, or as `within 1e-6` says. `~` is the same |
| `require finite(y)` | `y` never becomes infinite or "not a number" |
| `require y < 1 or x > 3` | at least one of them, for every input |
| `require x > 3 implies y < 1` | the second wherever the first is true, and nothing elsewhere |
| `require n^2 != 2 * m^2` | never the same number |

A text behind a rule is its name in the report. A `require` before a loop is about the state as it is there.

`and`, `or`, `not ( … )` and `implies` can be put together. `implies` binds less than all of them, and `a implies b implies c` is
`a implies (b implies c)`. What stands behind it needs a value only where its premise is true:

```aporia proven
input x in [-1, 1]
require x > 0 implies ln(x) <= x - 1
```

- In such a rule `==` and `!=` mean exactly the same number and not nearly the same.
- A comparison with something that has no value is not true, and `!=` is no exception.
- A rule that amounts to several is reported as several: `x != 0 implies y > 1` is one for `x < 0` and one for `x > 0`.

## Conditions

`assume` says what is known about the inputs together. Every rule is then about those inputs only:

```aporia proven
model triangle "what stands under the root of Heron's formula is not negative" {
  input a : m in (0, inf)
  input b : m in (0, inf)
  input c : m in (0, inf)
  assume a <= b + c and b <= a + c and c <= a + b
  let s = (a + b + c) / 2
  require s * (s - a) * (s - b) * (s - c) >= 0
}
```

That is a statement about every triangle there is, and it is proven as one.

- An assumption is an inequality between formulas of the inputs, or several with `and`. It may use `let` lines above it that need
  no state. What is true of a *result* is a rule and not an assumption.
- It applies to the whole model, wherever it stands outside of a loop.
- What exists only because of it exists: with `assume x >= y` there is `sqrt(x - y)`, and with `assume x^2 + y^2 < 4` there is
  `1 / sqrt(4 - x^2 - y^2)`.
- `aporia run` draws again when a point does not meet it, and says how often.
- Where no input that meets all of them is found, the model is refused. Every rule about nothing is true.

```aporia refused an assumption is one inequality, or several joined
input x in [0, 1]
input y in [0, 1]
assume x <= y or x <= 0.5
require x * y <= 1
```

## Another model in this one

`use` brings in what another model defines, with the name of that model and a dot in front. A model is a function from its inputs to
its `let` lines, so each of these is a function here, with the inputs there as its arguments, in their order:

```text
model floor "a steel beam under a person bends by less than a 300th of its span" {
  use "parts/beam.ap"
  input span : m in [1, 4]
  let stiffness = (beam.steel to N/m^2) * (beam.second_moment(50 mm, 100 mm) to m^4)
  let sag = 1 kN * span^3 / (48 * stiffness)
  require sag <= span / 300
}
```

with `parts/beam.ap`:

```aporia
model beam "a beam of rectangular section" {
  const steel = 210 GPa
  input width : mm in [10, 200]
  input height : mm in [10, 400]
  let second_moment = width * height^3 / 12
}
```

- `use heron_formula` takes a law of the [catalogue](domains.md), by its name with `_`. `use "parts/beam.ap"` takes a file from the folder of
  the model or below it, and nothing else on the computer. The model in a file that is used has the name of the file.
- Constants, functions and `let` lines can be used. What comes out of a state or a loop cannot, because it is no formula.
- **Nothing that was proven there is taken over.** Its rules are about its ranges, and `beam.second_moment` can be called outside of them.
- What is used becomes part of the text that is archived and written into a certificate. When the file or the law changes later, an
  old result does not change with it.
- Other models can also stand behind the first one in the same file.

## Relations between runs

What should be true about two runs compared with each other is said with `check`. `aporia run` tests these; `aporia prove` does not
decide them.

```aporia
input speed : m/s in [1, 30]
input grip in [0.3, 0.9]
let distance = speed^2 / (2 * grip * 9.81 m/s^2)
check monotone_up(distance wrt speed)
check monotone_down(distance wrt grip)
check scales_as(distance wrt speed, 2)
```

| | |
|---|---|
| `monotone_up(y wrt x)`, `monotone_down(y wrt x)` | more of `x` never gives less, or more, of `y` |
| `scales_as(y wrt x, 2)` | twice the `x` gives four times the `y` |
| `symmetric(y wrt (a, b))` | exchanging the two inputs changes nothing |
| `conserved(name, 1e-6)` | what a loop records with `watch name = …` stays the same, up to this share |
| `lipschitz(y wrt x, 3)` | `y` never changes by more than three times as much as `x` |

## Equations and differential equations

`solve` asks how many numbers in a range solve an equation. It is a rule, and without `has` it asks for exactly one:

```aporia proven
input p in [-3, -2]
solve x in [-3, 3] : x^3 + p * x = 0.1 has 3 solutions
```

Where there is exactly one solution, the lines below can use its name. Here it is Kepler's equation, and the rule is that the
body is never behind where it would be on a circle:

```aporia proven
input mean : rad in [0, 3.14159265]
input e in [0, 0.99]
solve anomaly : rad in [0, 3.141592653589793] : anomaly - e * sin(anomaly) = mean
require anomaly >= mean
```

`run` finds the number by halving the step in which the sign changed, and has no value where there is not exactly one. A proof
is about the solution itself: an enclosure of it (Newton's method with intervals), and how it moves with each input (the
implicit function theorem). Where one side of the equation is an input, as `mean` is here, that input is read as the other
side, and `anomaly - mean` is `e * sin(anomaly)`. In Lean such a rule is about every number of the range that solves the
equation. Under `--reading binary64` such a rule is not asked about: how far the halving is from the solution is not bounded
yet.

Several unknowns, up to three, take as many equations. A line through the centre of a circle meets it twice:

```aporia proven
input slope in [-10, 10]
solve x in [-2, 2], y in [-2, 2] : x^2 + y^2 = 1, y = slope * x has 2 solutions
```

The names can be used below where there is one solution, as here for a chemical equilibrium of three species:

```aporia proven
input k in [1, 10]
input total_a in [0.5, 1]
input total_b in [0.5, 1]
solve a in [0, 1], b in [0, 1], ab in [0, 1] :
    a + ab = total_a,
    b + ab = total_b,
    ab = k * a * b
require ab <= total_a
```

`run` looks for the solutions by Newton's method from a grid of starting points, so it can miss one that no start leads to.
A proof does not: each solution is shut into a box that Krawczyk's operator maps into itself, which shows that there is
exactly one in it (Brouwer's fixed point theorem), and the rest of the range is cut until each piece is shown to have none.
Where two solutions meet, as for a line that touches the circle, that is not decided, and the report says for which inputs.

`flow` lets states follow a differential equation for a time. A proof is about the solution of the equation itself, and not about the
method that samples it:

```aporia proven
state height : m = 10
state speed : m/s = 0
flow 1 s in 200 steps {
  let pull = -9.81 m/s^2
  height' = speed
  speed' = pull
}
let end = height
require end in [5.09, 5.1]
```

## A program of yours instead of formulas

`output` names a quantity that a program calculates. The rest of the model stays the same, and
`aporia run model.ap --program "python3 beam.py"` asks the program ([protocol](adapter-protocol.md)):

```aporia
input load : N in [0, 1000]
output deflection : mm
require deflection <= 5
check monotone_up(deflection wrt load)
```

A model has either `output` lines or formulas of its own, not both.

## What a number means

A number in the text means the binary64 number nearest to it, in both readings of `aporia prove`: `0.1` is
0.1000000000000000055…. The first reading calculates with real numbers from there, the second as IEEE 754 binary64 does, and a
rule can be true in one and false in the other ([more](instrument.md#proofs-instead-of-samples)).

A number without a point is a whole number, and so is an input or a state of the unit `count`. `7 / 2` is 3.5 all the same. In a state
that begins with `1` only whole numbers fit: begin with `1.0` for real ones, unless the state has a unit.

## What cannot be written

Each of these is refused with a message:

- a vector or a matrix whose size is an input, and eigenvalues and decompositions of a matrix;
- probabilities of an input ([#253](https://github.com/bhogesararam23/aporia-engine/issues/253)).

## Grammar

Words in capitals are parts of the grammar, the others are written as they stand. `{ x }*` is any number of them, and `[ x ]` one or none.

```text
FILE      = MODEL { MODEL }*
MODEL     = model NAME [TEXT] "{" { LINE }* "}"
LINE      = use NAME | use TEXT
          | const NAME [: UNIT] = EXPR
          | fn NAME ( [ NAME [: TYPE] { , NAME [: TYPE] }* ] ) [: TYPE] = EXPR
          | input NAME [: TYPE] in RANGE [TEXT]
          | output NAME [: UNIT]
          | state NAME [: TYPE] = EXPR
          | let NAME [: TYPE] = EXPR
          | loop [ NAME in EXPR .. ] EXPR "{" { STEP }* "}"
          | flow EXPR [ in NUMBER steps ] "{" { let NAME = EXPR | NAME ' = EXPR }* "}"
          | ( require | assume ) RULE [ in ENDS ] [ within EXPR ] [TEXT]
          | solve UNKNOWN { , UNKNOWN }* : EXPR = EXPR { , EXPR = EXPR }* [ has NUMBER solutions ] [TEXT]
          | check NAME ( NAME [ wrt NAME | wrt "(" NAME , NAME ")" ] [ , EXPR ] ) [TEXT]
UNKNOWN   = NAME [: UNIT] in "[" EXPR , EXPR "]"
STEP      = let NAME [: TYPE] = EXPR | advance NAME = EXPR | watch [ NAME = ] EXPR | loop ...
TYPE      = UNIT | SHAPE [ of UNIT ]
SHAPE     = [ complex ] vector SIZE | [ complex ] matrix SIZE by SIZE | [ complex ] symmetric SIZE | complex
SIZE      = NUMBER | NAME
RULE      = EXPR { implies EXPR }*
RANGE     = ENDS | "{" EXPR { , EXPR }* "}"
ENDS      = ( "[" | "(" ) EXPR , EXPR ( "]" | ")" )
EXPR      = OR [ to UNIT ]
OR        = AND { or AND }*
AND       = COMPARE { and COMPARE }*
COMPARE   = SUM { ( < | <= | > | >= | == | != | ~ ) SUM }*
SUM       = PRODUCT { ( + | - ) PRODUCT }*
PRODUCT   = SIGNED { ( * | / | % ) SIGNED }*
SIGNED    = - SIGNED | not SIGNED | POWER
POWER     = ENTRY [ ^ SIGNED ]
ENTRY     = ATOM { "[" EXPR { , EXPR }* "]" }*
ATOM      = NUMBER [ UNIT ] | true | false | NAME | NAME ( EXPR { , EXPR }* ) | ( EXPR ) | "[" EXPR { , EXPR }* "]"
          | if OR then OR else OR
          | ( sum | product ) ( NAME in SUM .. SUM : EXPR )
UNIT      = a product of names of units with whole powers, such as kg*m/s^2 or J/(mol*K)
```
