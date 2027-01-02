# Fields and laws

What the instrument can already say something certain about, by the proper name of each law. Every entry is a small
[model](instrument.md#a-model-looks-like-this) with a rule, and a test [proves](instrument.md#proofs-instead-of-samples)
for every input of its range where that rule holds. The answer is compared with what was worked out by hand.

```sh
aporia domains                       # the list
aporia domains show kepler-equation  # one law as a model, to start your own from
aporia domains prove geometry        # decide a field again, here and now
```

- **"Every input"** is meant literally, for the range in the file. It is a proof by interval arithmetic and not a proof in
  general: Fermat's little theorem is proven here for nine primes and 26 bases, not for all.
- **A share** says how much of the range satisfies the rule, and why it is that much. Finding such a border is what the
  instrument is for.
- **Both sides may be equal somewhere**, as in Bernoulli's inequality at x = 0. Those laws are proven by algebra and without a
  margin ([how](instrument.md#proofs-instead-of-samples)).
- Constants of nature that are not exact by definition carry their usual values, and the quantities are in SI units.

These are textbook laws with known answers, and they were chosen so that the instrument can be checked by them. A new
law needs one file and one entry in [`software/domains/index.json`](../software/domains/index.json).

<!-- laws -->

153 laws in 54 fields.

## Mathematics

| field | law | what it says | proven for |
|---|---|---|---|
| Number theory | [Gauss's sum of the first n whole numbers](../software/domains/number-theory/gauss-sum.ap) | 1 + 2 + … + n is n(n + 1)/2 | every input |
| Number theory | [Euler's polynomial for primes](../software/domains/number-theory/euler-prime-polynomial.ap) | n² + n + 41 is prime for every n below 40, and not for n = 40 | 92.16% of the inputs: 40² + 40 + 41 = 41²; of the 51 numbers 4 fail (trial division up to 51, the square root of the largest value) |
| Number theory | [Fermat's primality test and its liars](../software/domains/number-theory/fermat-pseudoprimes.ap) | that 2^(n - 1) leaves the remainder 1 does not prove that n is prime | 99.67% of the inputs: it is wrong for 341, 561 among the 598 numbers (3, 5, 7 … up to 600, against trial division up to 25) |
| Number theory | [The Collatz conjecture, for the first hundred numbers](../software/domains/number-theory/collatz-conjecture.ap) | halving an even number, and tripling an odd one and adding 1, reaches 1 within 118 steps | every input |
| Number theory | [Fermat's little theorem](../software/domains/number-theory/fermat-little-theorem.ap) | a^p leaves the same remainder as a when it is divided by a prime p | every input |
| Number theory | [Fermat's little theorem for a prime of 40 digits](../software/domains/number-theory/fermat-little-theorem-40-digits.ap) | a^(p - 1) leaves the remainder 1 when it is divided by the prime p = 10³⁹ + 3, for a from 2 to 60 | every input (in the real numbers; binary64 cannot hold the prime) |
| Number theory | [Nicomachus' theorem](../software/domains/number-theory/nicomachus-theorem.ap) | the first n cubes add up to the square of what the first n numbers add up to | every input |
| Number theory | [The irrationality of √2](../software/domains/number-theory/irrationality-of-root-two.ap) | no fraction n/m has the square 2 | every input (for n and m up to 200 by looking at all of them; Lean has it for every fraction) |
| Number theory | [Fermat's last theorem for cubes](../software/domains/number-theory/fermat-last-theorem-cubes.ap) | a³ + b³ is never c³ | every input (for a and b up to 30 by looking at all of them; Lean has it for every number) |
| Algebra | [The discriminant of a quadratic equation](../software/domains/algebra/quadratic-discriminant.ap) | x² + bx + c = 0 has a real solution exactly when b² - 4c is not negative | 33.33% of the inputs: the area below c = b²/4 is 4/3 of the 4 square units |
| Algebra | [Cardano's cubic and its discriminant](../software/domains/algebra/cubic-discriminant.ap) | x³ + px + q = 0 has three real solutions exactly when -4p³ - 27q² is not negative | 40.00% of the inputs: the area is 24/5 of the 12 square units |
| Algebra | [Motzkin's polynomial](../software/domains/algebra/motzkin-polynomial.ap) | x⁴y² + x²y⁴ - 3x²y² + 1 is never negative, although it is no sum of squares of polynomials | every input |
| Algebra | [The number of real roots of a cubic](../software/domains/algebra/cubic-three-solutions.ap) | x³ + px + q = 0 has three different real solutions exactly when -4p³ - 27q² is positive | 40.00% of the inputs: the same share as for the discriminant, counted on the equation itself |
| Linear algebra | [Sylvester's criterion](../software/domains/linear-algebra/sylvester-criterion.ap) | a symmetric matrix with diagonal 2, d and side entry a is positive definite exactly when 2d - a² is positive | 66.67% of the inputs: the area above d = a²/2 |
| Linear algebra | [Gershgorin's circle theorem](../software/domains/linear-algebra/gershgorin-circles.ap) | a matrix whose diagonal entries exceed the rest of their row is never singular | every input (for the symmetric matrix with diagonal d and side entries a, b and c) |
| Linear algebra | [The spectral radius and Jacobi's iteration](../software/domains/linear-algebra/jacobi-iteration.ap) | Jacobi's method for the matrix with rows (1, a) and (b, 1), neither of them negative, converges exactly when ab is less than 1 | 59.66% of the inputs: the area below ab = 1 is 1 + ln 4 of 4 |
| Linear algebra | [The Cauchy–Schwarz inequality in three dimensions](../software/domains/linear-algebra/cauchy-schwarz-in-three-dimensions.ap) | the square of the scalar product of two vectors is at most the product of the squares of their lengths | every input |
| Inequalities | [Bernoulli's inequality](../software/domains/inequalities/bernoulli-inequality.ap) | (1 + x)ⁿ is at least 1 + nx for every x of at least -1 and every whole n of at least 1 | every input |
| Inequalities | [Jordan's inequality](../software/domains/inequalities/jordan-inequality.ap) | sin x lies between 2x/π and x for x between 0 and π/2 | every input |
| Inequalities | [Young's inequality for products](../software/domains/inequalities/young-inequality.ap) | ab is at most a³/3 + b^(3/2)/(3/2) | every input |
| Inequalities | [The inequality of the arithmetic and the geometric mean](../software/domains/inequalities/inequality-of-means.ap) | x³ + y³ + z³ is at least 3xyz | every input |
| Inequalities | [The Cauchy–Schwarz inequality](../software/domains/inequalities/cauchy-schwarz-inequality.ap) | the square of a·c + b·d is at most (a² + b²)(c² + d²) | every input |
| Inequalities | [The harmonic and the geometric mean](../software/domains/inequalities/harmonic-mean.ap) | 2/(1/x + 1/y) is at most √(xy) | every input (for all positive numbers) |
| Inequalities | [Chebyshev's sum inequality](../software/domains/inequalities/chebyshev-sum-inequality.ap) | where two lists rise together, the mean of the products is at least the product of the means | every input (for two entries each, and all numbers from zero on) |
| Inequalities | [Nesbitt's inequality](../software/domains/inequalities/nesbitt-inequality.ap) | a/(b + c) + b/(a + c) + c/(a + b) is at least 3/2 | every input (for all positive numbers, the largest first) |
| Inequalities | [Schur's inequality](../software/domains/inequalities/schur-inequality.ap) | a(a - b)(a - c) + b(b - a)(b - c) + c(c - a)(c - b) is not negative | every input (for all numbers from zero on, the largest first) |
| Real analysis | [Taylor's theorem with Lagrange's remainder](../software/domains/real-analysis/taylor-lagrange.ap) | x - x³/6 differs from sin x by at most x⁵/120 | every input |
| Real analysis | [The tangent line of the logarithm](../software/domains/real-analysis/logarithm-tangent.ap) | ln(1 + x) is at most x | every input |
| Real analysis | [The geometric series](../software/domains/real-analysis/geometric-series.ap) | 1 + r + r² + … + rⁿ⁻¹ is (1 - rⁿ)/(1 - r) | every input (to within 10⁻¹², because the machine rounds) |
| Series | [Euler's sum of the inverse squares (the Basel problem)](../software/domains/series/basel-problem.ap) | 1 + 1/4 + 1/9 + … + 1/n² misses π²/6 by less than 1/n and by more than 1/(n + 1) | every input |
| Series | [Leibniz's series for π and his test for alternating series](../software/domains/series/leibniz-series.ap) | the sum 1 - 1/3 + 1/5 - … after n terms misses π/4 by less than the next term | every input |
| Series | [Euler's constant and the harmonic numbers](../software/domains/series/harmonic-numbers.ap) | 1 + 1/2 + … + 1/n - ln n lies between 0.5772 and 1 and never falls below Euler's constant | every input |
| Geometry | [The triangle inequality, by Heron's formula](../software/domains/geometry/triangle-inequality.ap) | three lengths form a triangle exactly when s(s - a)(s - b)(s - c) is not negative | 50.00% of the inputs: for a longest side of 1 the other two have to add up to at least 1 |
| Geometry | [The isoperimetric inequality](../software/domains/geometry/isoperimetric-inequality.ap) | of all shapes with one circumference the circle has the largest area: a rectangle always has less | every input |
| Geometry | [Archimedes' bounds for π](../software/domains/geometry/archimedes-pi.ap) | π lies between half the circumferences of the regular n-gons inside and around the unit circle | every input |
| Geometry | [The five Platonic solids](../software/domains/geometry/platonic-solids.ap) | p-sided faces, q at a corner, close to a solid exactly when 1/p + 1/q is more than 1/2 | 13.89% of the inputs: five of the 36 pairs: {3,3}, {3,4}, {3,5}, {4,3} and {5,3} |
| Geometry | [Heron's formula](../software/domains/geometry/heron-formula.ap) | what stands under its root is not negative for any three lengths of which none is longer than the other two together | every input (for every size: the sides have no upper bound) |
| Geometry | [Euclid's diameter](../software/domains/geometry/euclid-diameter.ap) | a line through the centre of a circle reaches it on both sides, at exactly two points, whatever the slope | every input |
| Combinatorics | [Stirling's formula with Robbins' bounds](../software/domains/combinatorics/stirling-robbins.ap) | ln n! lies between Stirling's value plus 1/(12n + 1) and plus 1/(12n) | every input |
| Combinatorics | [The factorial](../software/domains/combinatorics/factorial-overflow.ap) | n! is finite for every n; in IEEE 754 binary64 it overflows from 171! on | every input; in binary64 85.07% |
| Combinatorics | [Cassini's identity for the Fibonacci numbers](../software/domains/combinatorics/cassini-identity.ap) | F(n + 1)² - F(n + 1)·F(n) - F(n)² is 1 and -1 in turn | every input |
| Graph theory | [Euler's formula for planar graphs](../software/domains/graph-theory/euler-planar-graphs.ap) | a complete graph with n corners can be drawn without crossings only when n(n - 1)/2 is at most 3n - 6 | 20.00% of the inputs: among 3 to 12 corners only 3 and 4 |
| Graph theory | [Mantel's theorem](../software/domains/graph-theory/mantel-theorem.ap) | a graph without a triangle has at most n²/4 edges, which the one with two halves of a and b corners never passes | every input |
| Graph theory | [Erdős's lower bound of a Ramsey number](../software/domains/graph-theory/erdos-ramsey-bound.ap) | chance alone colours the edges between 100 people so that no 10 of them all know, or all do not know, each other, and says nothing for 101 | 47.64% of the inputs: C(100, 10) = 1.731·10¹³ is below 2⁴⁴ = 1.759·10¹³, and C(101, 10) is not |
| Probability | [The birthday problem](../software/domains/probability/birthday-problem.ap) | among 23 people it is more likely than not that two share a birthday | 56.00% of the inputs: from 23 on, which are 28 of the 50 numbers |
| Probability | [Bayes' theorem and the base rate](../software/domains/probability/bayes-theorem.ap) | a positive result of a test that is right in 99% of the ill and 95% of the healthy means illness only when more than 4.8% are ill | 75.96% of the inputs: the change is at a prevalence of 5/104 |
| Statistics | [Hoeffding's inequality](../software/domains/statistics/hoeffding-inequality.ap) | n observations between 0 and 1 give a mean within ε in 95% of cases when 2·exp(-2nε²) is at most 0.05 | 69.21% of the inputs: n has to be at least ln 40/(2ε²) |
| Statistics | [Samuelson's inequality](../software/domains/statistics/samuelson-inequality.ap) | no value lies more than √(n - 1) standard deviations from the mean, here for three values | every input |
| Optimisation | [The step limit of gradient descent](../software/domains/optimisation/gradient-descent-step.ap) | on a parabola of curvature L the method converges exactly when the step is below 2/L | 70.81% of the inputs: the area below 2/L |
| Optimisation | [The second-order condition for convexity](../software/domains/optimisation/second-order-convexity.ap) | ln(1 + eˣ), the softplus function, is convex: its second derivative is positive | every input |
| Dynamical systems | [The period-doubling of the logistic map](../software/domains/dynamical-systems/logistic-fixed-point.ap) | the fixed point 1 - 1/r of x → rx(1 - x) is stable exactly up to r = 3 | 66.67% of the inputs: the slope there is 2 - r |
| Dynamical systems | [The Mandelbrot set](../software/domains/dynamical-systems/mandelbrot-escape.ap) | for a c within 1/4 of zero the iteration z → z² + c never leaves the disc of radius 1/2 | every input (for the absolute values, which bound the complex numbers) |
| Dynamical systems | [Lyapunov's stability theorem](../software/domains/dynamical-systems/lyapunov-damped-oscillator.ap) | the energy of a damped oscillator never rises | every input |
| Numerical analysis | [The stability limit of Euler's method](../software/domains/numerical-analysis/forward-euler-stability.ap) | for u' = -λu the step may be at most 2/λ | 50.00% of the inputs: λ = 50 per second gives 0.04 s |
| Numerical analysis | [The stability limit of the classical Runge–Kutta method](../software/domains/numerical-analysis/runge-kutta-stability.ap) | for u' = -λu the step may be at most 2.7853/λ | 69.56% of the inputs: the real root of 1 + z + z²/2 + z³/6 + z⁴/24 = 1 is -2.785293563405282 |
| Numerical analysis | [The Courant–Friedrichs–Lewy condition](../software/domains/numerical-analysis/courant-friedrichs-lewy.ap) | the upwind scheme for a wave amplifies no component exactly when the Courant number is at most 1 | 66.44% of the inputs: in von Neumann's analysis the squared growth is 1 - 2c(1 - c)(1 - cos θ) |
| Numerical analysis | [Von Neumann's stability condition for the heat equation](../software/domains/numerical-analysis/heat-equation-step.ap) | the explicit scheme is stable for the shortest wave exactly when D·Δt/Δx² is at most 1/2 | 50.00% of the inputs: half of the range |
| Numerical analysis | [Heron's and Newton's iteration for a square root](../software/domains/numerical-analysis/newton-raphson-square-root.ap) | six steps from any start between 1 and 3 give √2 to within a millionth | every input |
| Numerical analysis | [Simpson's rule](../software/domains/numerical-analysis/simpson-rule.ap) | it integrates every cubic polynomial exactly | every input (ax³ + bx² + cx over [-1, 1], whose integral is 2b/3) |
| Numerical analysis | [The global error of Euler's method](../software/domains/numerical-analysis/euler-method-error.ap) | after n steps of the length 1/n, Euler's method for u' = -u misses e⁻¹ by at most 1/(2n) | every input |
| Game theory | [Cooperation in the repeated prisoner's dilemma](../software/domains/game-theory/repeated-prisoners-dilemma.ap) | the threat to stop cooperating works exactly when the future counts for at least (T - R)/(T - P) | 49.49% of the inputs: from (5 - 3)/(5 - 1) = 1/2 on |
| Game theory | [Vickrey's auction](../software/domains/game-theory/vickrey-auction.ap) | who pays the second highest bid does best to bid what the thing is worth | every input (in whole numbers, so that every case is looked at) |
| Game theory | [Cournot's duopoly](../software/domains/game-theory/cournot-duopoly.ap) | when two firms sell to a market that takes 3 at a price of 0 and both sell 1, neither earns more with another amount | every input |

## Computing and information

| field | law | what it says | proven for |
|---|---|---|---|
| Computer arithmetic | [The rounding of IEEE 754 binary64](../software/domains/computer-arithmetic/sum-of-tenths.ap) | adding 0.1 again and again misses n/10 by less than one part in 10¹⁴ for a hundred steps | every input |
| Computer arithmetic | [The whole numbers of IEEE 754 binary64](../software/domains/computer-arithmetic/largest-exact-whole-number.ap) | x + 1 differs from x for every number; in binary64 only up to 2⁵³ | every input; in binary64 54.17% |
| Information theory | [Shannon's entropy of a coin](../software/domains/information-theory/binary-entropy.ap) | it is never more than one bit | every input |
| Information theory | [The Shannon–Hartley theorem](../software/domains/information-theory/shannon-hartley.ap) | a line of 3 kHz carries more than 30 kbit/s only when the signal is over 1023 times stronger than the noise | 49.98% of the inputs: up to 2¹⁰ - 1 |
| Information theory | [Kraft's inequality](../software/domains/information-theory/kraft-inequality.ap) | a code with words of a, b and c bits, none of which begins another, exists unless two of them have one bit | 92.59% of the inputs: 2⁻ᵃ + 2⁻ᵇ + 2⁻ᶜ exceeds 1 in 16 of 216 cases (the next larger sum is 1 + 1/64, so the limit has a margin for the powers of binary64) |
| Coding theory | [The Hamming bound](../software/domains/coding-theory/hamming-bound.ap) | r check bits can correct one flipped bit in m bits only when 2ʳ is at least m + r + 1 | 62.50% of the inputs: 80 of the 128 pairs |
| Coding theory | [The Singleton bound](../software/domains/coding-theory/singleton-bound.ap) | a code of 255 symbols corrects 16 of them only when at most 223 carry data, which the Reed–Solomon code reaches | 43.64% of the inputs: 255 - k ≥ 32 |
| Coding theory | [The repetition code](../software/domains/coding-theory/repetition-code.ap) | sending a bit three times and taking the majority helps exactly while fewer than half of the bits are flipped | 50.00% of the inputs: p(1 - p)(1 - 2p) ≥ 0 |
| Cryptography | [The correctness of RSA](../software/domains/cryptography/rsa-round-trip.ap) | decrypting an encrypted message gives the message back | every input (with the modulus 33 = 3 · 11 and the exponents 3 and 7) |
| Cryptography | [The birthday attack](../software/domains/cryptography/birthday-attack.ap) | a hash of 64 bits has the same value for two of n messages with a chance of at most 1% up to 609 million messages | 60.85% of the inputs: n²/2⁶⁵ ≤ -ln 0.99 |
| Cryptography | [Exhaustive key search](../software/domains/cryptography/exhaustive-key-search.ap) | a million million guesses a second need longer than the age of the universe from 100 bits on | 78.11% of the inputs: 2⁹⁹ ≥ 4.36·10²⁹ |
| Signal processing | [The sampling theorem of Nyquist and Shannon](../software/domains/signal-processing/nyquist-shannon.ap) | a tone sampled 48 000 times a second keeps its frequency exactly up to 24 kHz | 60.00% of the inputs: half the sampling rate |
| Signal processing | [The quantisation noise of Bennett](../software/domains/signal-processing/quantisation-noise.ap) | a full sine wave stands at least 96 dB above the rounding noise from 16 bits on | 52.94% of the inputs: 6.02·16 + 1.76 = 98.1 |
| Signal processing | [The cut-off frequency of an RC filter](../software/domains/signal-processing/low-pass-cutoff.ap) | 1 kΩ and 100 nF let at least 1/√2 of a tone through up to 1592 Hz | 79.58% of the inputs: f = 1/(2πRC) |
| Machine learning | [The overflow of the softmax function](../software/domains/machine-learning/softmax-overflow.ap) | e^x/(e^x + 1) is a number for every x; in binary64 the plain formula fails from 709.8 on | every input; in binary64 70.98% |
| Machine learning | [The slope of the logistic function](../software/domains/machine-learning/logistic-slope.ap) | it is never more than 1/4, so each such layer makes a gradient at least four times smaller | every input |
| Computer architecture | [Amdahl's law](../software/domains/computer-architecture/amdahl-law.ap) | a program of which 95% runs in parallel is never 20 times as fast | every input |
| Computer architecture | [The average memory access time](../software/domains/computer-architecture/average-memory-access-time.ap) | a cache of 1 ns before a memory of 100 ns gives 3 ns or less while at most 2% of the accesses miss | 20.00% of the inputs: 1 + 100·0.02 = 3 |
| Computer architecture | [Gustafson's law](../software/domains/computer-architecture/gustafson-law.ap) | 64 processors do 60 times the work in the same time while at most 6.35% of it stays serial | 63.49% of the inputs: 64 - 63s ≥ 60 |
| Queueing theory | [The queue with one server (M/M/1)](../software/domains/queueing-theory/single-server-queue.ap) | on average at most nine wait or are served while the load is at most 90% | 90.91% of the inputs: ρ/(1 - ρ) = 9 |
| Queueing theory | [Little's law](../software/domains/queueing-theory/little-law.ap) | a shop in which people stay five minutes has at most ten inside while at most two arrive per minute | 50.00% of the inputs: L = λW |
| Queueing theory | [Erlang's loss formula](../software/domains/queueing-theory/erlang-b.ap) | ten telephone lines turn away at most 1% of the calls up to a load of 4.46 erlang | 38.46% of the inputs: B(4.4612, 10) = 0.01 |

## Physics

| field | law | what it says | proven for |
|---|---|---|---|
| Classical mechanics | [The small-angle approximation](../software/domains/classical-mechanics/small-angle-pendulum.ap) | replacing sin θ by θ is wrong by at most 1% up to 0.2446 rad (14°) | 23.65% of the inputs: the solution of θ = 1.01·sin θ |
| Classical mechanics | [Galileo's parabola of a projectile](../software/domains/classical-mechanics/projectile-range.ap) | the range is v² sin 2θ/g, and no angle beats 45° | every input |
| Classical mechanics | [Coulomb's law of friction](../software/domains/classical-mechanics/coulomb-friction.ap) | a block stays on a slope exactly while tan θ is at most the coefficient of friction | 38.64% of the inputs: arctan 0.5 = 0.4636 rad |
| Classical mechanics | [Conservation of energy in an elastic collision](../software/domains/classical-mechanics/elastic-collision.ap) | two bodies that keep their momentum and their energy leave with the speeds of Huygens' formulas | every input (to within one part in 10¹², because the machine rounds) |
| Classical mechanics | [The period of a pendulum](../software/domains/classical-mechanics/pendulum-period.ap) | let go at 90°, a pendulum of 1 m reaches its lowest point after 0.5921 s, 18% later than a small swing would | 46.03% of the inputs: 0.5921 s is K(sin 45°)·√(l/g), with the complete elliptic integral K = 1.854075 |
| Gravitation | [The escape velocity](../software/domains/gravitation/escape-velocity.ap) | a body leaves the Earth for good exactly from √(2GM/r) on, 11.18 km/s at the surface | 54.57% of the inputs: 11 179.9 m/s |
| Gravitation | [Kepler's equation](../software/domains/gravitation/kepler-equation.ap) | M = E - e·sin E has exactly one solution E for every mean anomaly M and every ellipse | every input |
| Gravitation | [Kepler's third law](../software/domains/gravitation/kepler-third-law.ap) | an orbit takes less than a sidereal day exactly below the geostationary radius of 42 164 km | 81.78% of the inputs: r³ = GM·(T/2π)² |
| Relativity | [Einstein's addition of velocities](../software/domains/relativity/velocity-addition.ap) | two speeds below that of light never add up to more than it | every input (speeds as shares of the speed of light) |
| Relativity | [The Lorentz factor and Newton's kinetic energy](../software/domains/relativity/newtonian-kinetic-energy.ap) | ½mv² is within 1% of the relativistic value up to 11.5% of the speed of light | 33.94% of the inputs: 34.60 million m/s |
| Quantum mechanics | [Planck's law and the Rayleigh–Jeans law](../software/domains/quantum-mechanics/planck-law.ap) | the classical energy of an oscillator is within 1% of Planck's only for photons far below kT | 11.66% of the inputs: hf below 0.0200 kT, at 300 K |
| Quantum mechanics | [Einstein's photoelectric equation](../software/domains/quantum-mechanics/photoelectric-effect.ap) | light frees electrons from sodium (2.28 eV) exactly above 551 THz | 64.10% of the inputs: the work function over Planck's constant |
| Quantum mechanics | [Rydberg's formula and the Balmer series](../software/domains/quantum-mechanics/balmer-series.ap) | seven lines of hydrogen that end on the second level are visible | 38.89% of the inputs: n = 3 to 9 of the 18 levels, between 380 and 750 nm |
| Nuclear physics | [The law of radioactive decay](../software/domains/nuclear-physics/radioactive-decay.ap) | at least a thousandth of the carbon-14 is left for 57 100 years, which is about the reach of radiocarbon dating | 71.38% of the inputs: 5730 years · log₂ 1000 = 57 104 years |
| Nuclear physics | [The inverse-square law of radiation dose](../software/domains/nuclear-physics/inverse-square-dose.ap) | at 1 mSv per hour in 1 m, a limit of 20 µSv per hour is kept from 7.07 m on | 32.54% of the inputs: √50 m |
| Thermodynamics | [Carnot's theorem](../software/domains/thermodynamics/carnot-efficiency.ap) | no engine between 500 K and 300 K turns more than 40% of the heat into work | 66.67% of the inputs: 1 - 300/500 |
| Thermodynamics | [Van der Waals' equation and the critical point](../software/domains/thermodynamics/van-der-waals.ap) | above the critical temperature the pressure always falls with the volume; below it there are unstable states | 86.35% of the inputs: T/Tc at least (3V - 1)²/(4V³), in units of the critical volume |
| Thermodynamics | [The Stefan–Boltzmann law](../software/domains/thermodynamics/stefan-boltzmann.ap) | a black body radiates more than sunlight brings to the Earth (1361 W/m²) exactly above 393.6 K | 26.60% of the inputs: (1361/σ)^¼ |
| Fluid dynamics | [Reynolds' criterion for laminar flow in a pipe](../software/domains/fluid-dynamics/reynolds-number.ap) | water in a pipe 2 cm wide flows in layers up to 11.5 cm/s | 23.09% of the inputs: a Reynolds number of 2300 |
| Fluid dynamics | [Bernoulli's equation and cavitation](../software/domains/fluid-dynamics/bernoulli-cavitation.ap) | water at 20 °C that flows at 2 m/s and atmospheric pressure boils in a throat where it reaches 14.2 m/s | 43.66% of the inputs: 14.224 m/s |
| Electromagnetism | [The damping of a series circuit](../software/domains/electromagnetism/series-resonance-damping.ap) | a resistor, an inductor of 10 mH and a capacitor of 1 µF do not ring exactly from 200 Ω on | 80.00% of the inputs: 2√(L/C) |
| Electromagnetism | [The skin effect](../software/domains/electromagnetism/skin-effect.ap) | an alternating current fills a copper wire of 1 mm radius only up to 4.26 kHz | 21.08% of the inputs: where √(ρ/πfμ₀) is 1 mm |
| Optics | [Snell's law and total reflection](../software/domains/optics/total-internal-reflection.ap) | light in glass (n = 1.5) leaves into air only up to 41.8° from the vertical | 46.48% of the inputs: arcsin(1/1.5) |
| Optics | [The Rayleigh criterion](../software/domains/optics/rayleigh-criterion.ap) | a telescope tells two stars one arcsecond apart in green light from 13.8 cm of aperture on | 87.03% of the inputs: 1.22 λ/θ |
| Acoustics | [Equal temperament](../software/domains/acoustics/equal-temperament.ap) | only the fourth and the fifth of the twelve steps come within 2 cents of a simple ratio 4/3 or 3/2 | 18.18% of the inputs: the steps 5 and 7 of the 11 between unison and octave |
| Acoustics | [The inverse distance law of sound](../software/domains/acoustics/sound-distance-law.ap) | a machine of 94 dB in one metre is below 60 dB from 50 m on | 50.39% of the inputs: r = 10^(34/20) |
| Acoustics | [Sabine's formula](../software/domains/acoustics/sabine-formula.ap) | a room of 200 m³ echoes for at most one second with 32.2 m² of absorbing surface | 55.60% of the inputs: T = 0.161 V/A |
| Acoustics | [Doppler's effect](../software/domains/acoustics/doppler-effect.ap) | an approaching siren sounds a semitone higher from 69 km/h on | 47.16% of the inputs: v = c(1 - 2^(-1/12)) |
| Astrophysics | [Wien's displacement law](../software/domains/astrophysics/wien-displacement.ap) | a star below 3864 K shines brightest in light that no eye sees | 76.70% of the inputs: T = b/750 nm |

## Chemistry and life

| field | law | what it says | proven for |
|---|---|---|---|
| Chemistry | [The Arrhenius equation](../software/domains/chemistry/arrhenius-equation.ap) | a reaction with 50 kJ/mol runs at least twice as fast as at 298.15 K from 308.6 K on | 58.91% of the inputs: a rise of 10.5 K, the chemist's rule of ten degrees |
| Chemistry | [The Henderson–Hasselbalch equation](../software/domains/chemistry/henderson-hasselbalch.ap) | an acetate buffer (pKa 4.76) stays between pH 3.76 and 5.76 while the ratio lies between 1/10 and 10 | 49.52% of the inputs: a ratio from 0.1 to 10 |
| Chemistry | [The Nernst equation](../software/domains/chemistry/nernst-equation.ap) | a copper–zinc cell gives at least 1.08 V while the zinc is at most 4.74 times as concentrated as the copper | 61.27% of the inputs: exp(2F · 0.02 V/(RT)) = 4.74 |
| Chemistry | [The Beer–Lambert law](../software/domains/chemistry/beer-lambert.ap) | a dye of 5000 m²/mol in 1 cm lets at least 10% of the light through up to 0.02 mol/m³ | 20.00% of the inputs: an absorbance of 1 |
| Chemistry | [Ostwald's dilution law](../software/domains/chemistry/ostwald-dilution.ap) | a weak acid in water dissociates to one degree and to no other: K = cα²/(1 - α) has one solution α | every input |
| Biochemistry | [The Michaelis–Menten equation](../software/domains/biochemistry/michaelis-menten.ap) | an enzyme works at 90% of its top speed from nine times the Michaelis constant on | 55.00% of the inputs: 9 Km |
| Biochemistry | [Hill's equation](../software/domains/biochemistry/hill-equation.ap) | haemoglobin is at least 90% full of oxygen from a pressure of 60.5 mmHg on | 49.53% of the inputs: p = 26.8·9^(1/2.7) (half full at 26.8 mmHg, with the exponent 2.7) |
| Genetics | [The Hardy–Weinberg law](../software/domains/genetics/hardy-weinberg.ap) | never more than half of a population carries two different versions of a gene | every input |
| Genetics | [Haldane's map function](../software/domains/genetics/haldane-map.ap) | two genes on one chromosome are separated in fewer than half of the offspring, however far apart they are | every input |
| Ecology | [Verhulst's logistic growth](../software/domains/ecology/logistic-growth.ap) | a population below what its habitat carries never grows past it in small steps | every input |
| Ecology | [The cycles of Lotka and Volterra](../software/domains/ecology/lotka-volterra.ap) | x - ln x + y - ln y does not change while hunters y and prey x follow their equations | every input |
| Epidemiology | [The threshold of Kermack and McKendrick](../software/domains/epidemiology/herd-immunity.ap) | an infection dies out exactly when a share of at least 1 - 1/R₀ is immune | 35.84% of the inputs: the area above 1 - 1/R₀ |
| Epidemiology | [The doubling time of an epidemic](../software/domains/epidemiology/epidemic-doubling-time.ap) | cases that grow by a rate of at least 9.9% a day double within a week | 69.30% of the inputs: r = ln 2/7 |
| Pharmacology | [The half-life of a drug](../software/domains/pharmacology/elimination-half-life.ap) | of coffee's caffeine, with a half-life of 5 hours, at most a quarter is left after 10 hours | 58.33% of the inputs: two halvings |

## Earth and climate

| field | law | what it says | proven for |
|---|---|---|---|
| Atmospheric science | [The barometric formula](../software/domains/atmospheric-science/barometric-formula.ap) | air at 288.15 K keeps at least half of its pressure up to 5846 m | 58.46% of the inputs: ln 2 · RT/(Mg) |
| Atmospheric science | [The Magnus formula and the dew point](../software/domains/atmospheric-science/magnus-dew-point.ap) | air of 20 °C that is half full of vapour gives dew on anything colder than 9.3 °C | 46.28% of the inputs: where the pressure has fallen to a half (temperatures in °C, as the formula has them) |
| Atmospheric science | [The dry adiabatic lapse rate](../software/domains/atmospheric-science/dry-adiabatic-lapse.ap) | dry air that rises from 20 °C at the ground reaches the freezing point after 2050 m | 51.24% of the inputs: h = 20 K·c/g |
| Climate science | [The equilibrium temperature of a planet](../software/domains/climate-science/planetary-equilibrium.ap) | without a greenhouse effect the Earth freezes for every albedo above 7.2% | 8.03% of the inputs: 4σT⁴ against 1361 W/m² |
| Climate science | [Arrhenius's greenhouse law](../software/domains/climate-science/carbon-dioxide-forcing.ap) | carbon dioxide alone adds at most 2.5 W/m² up to 444 parts per million | 58.72% of the inputs: C = 278·exp(2.5/5.35) (with the factor 5.35 W/m² of Myhre and others (1998)) |
| Seismology | [The moment magnitude of Hanks and Kanamori](../software/domains/seismology/moment-magnitude.ap) | one step of magnitude is about 32 times the energy, and two are exactly 1000 times | 75.00% of the inputs: from magnitude 6 on, against an earthquake of magnitude 4 |
| Seismology | [Omori's formula](../software/domains/seismology/omori-distance.ap) | an earthquake is within 100 km when its two waves arrive at most 11.9 s apart | 39.68% of the inputs: d = t·v₁v₂/(v₁ - v₂) |
| Seismology | [The Gutenberg–Richter law](../software/domains/seismology/gutenberg-richter.ap) | at most one earthquake a year is stronger than magnitude 8 | 33.33% of the inputs: 10^(8 - M) ≤ 1 |
| Geodesy | [The distance to the horizon](../software/domains/geodesy/horizon-distance.ap) | the short formula √(2Rh) is within 0.01% of the true distance up to 2549 m of height | 25.48% of the inputs: 2548.8 m |
| Geodesy | [The gravity formula of 1980](../software/domains/geodesy/somigliana-gravity.ap) | gravity reaches its standard value of 9.80665 m/s² at a latitude of 45.5° | 49.45% of the inputs: 9.780327(1 + 0.0053024 sin²φ - 0.0000058 sin²2φ) |
| Oceanography | [The speed of a long wave](../software/domains/oceanography/tsunami-speed.ap) | a tsunami runs at 200 m/s or faster where the sea is deeper than 4079 m | 49.63% of the inputs: h = v²/g |
| Hydrology | [Manning's formula](../software/domains/hydrology/manning-formula.ap) | water in a channel with a hydraulic radius of 1 m and a roughness of 0.03 flows at most 2 m/s up to a slope of 0.36% | 36.00% of the inputs: S = (0.03·2)² |

## Engineering and economics

| field | law | what it says | proven for |
|---|---|---|---|
| Control theory | [The Routh–Hurwitz criterion](../software/domains/control-theory/routh-hurwitz.ap) | s³ + as² + 4s + K, with a positive K, has all its roots in the left half-plane exactly when K is below 4a | 50.00% of the inputs: half of the range lies below K = 4a |
| Control theory | [The overshoot of a damped oscillator](../software/domains/control-theory/overshoot-damping.ap) | a loop goes at most 5% past its target from a damping ratio of 0.69 on | 26.24% of the inputs: ζ = ln 20/√(π² + ln² 20) |
| Solid mechanics | [Euler's critical load](../software/domains/solid-mechanics/euler-buckling.ap) | a steel rod 1 cm thick and 1 m long buckles under 969 N | 48.45% of the inputs: π²EI/L² |
| Solid mechanics | [The von Mises yield criterion](../software/domains/solid-mechanics/von-mises-criterion.ap) | steel of 250 MPa under tension and shear holds while √(σ² + 3τ²) stays below | 45.34% of the inputs: a quarter of an ellipse |
| Transport | [The stopping distance](../software/domains/transport/stopping-distance.ap) | a car on a dry road (friction 0.7) that reacts in one second stops within 50 m up to 73 km/h | 49.28% of the inputs: 20.220 m/s |
| Transport | [The limiting speed in a curve](../software/domains/transport/curve-speed.ap) | a car holds a dry curve of 50 m radius up to 67 km/h | 56.70% of the inputs: v = √(µgr) |
| Finance | [Compound interest and the rule of 72](../software/domains/finance/rule-of-72.ap) | 72 divided by the interest rate in percent gives the doubling time to within 4% between 4% and 15% a year | every input |
| Finance | [Kelly's criterion](../software/domains/finance/kelly-criterion.ap) | who wins 60% of even bets grows poorer all the same when more than 39% is staked each time | 42.63% of the inputs: 0.6 ln(1 + f) + 0.4 ln(1 - f) = 0 |
| Economics | [The price elasticity of demand](../software/domains/economics/price-elasticity.ap) | with a demand of 100 - 2p a higher price brings in more money exactly up to 25 | 50.00% of the inputs: where the elasticity is -1 |
| Economics | [The marginal tax rate](../software/domains/economics/marginal-tax-rate.ap) | with rates of 0, 20 and 40% on the parts of an income a raise never leaves less than before | every input |
| Aerospace | [Tsiolkovsky's rocket equation](../software/domains/aerospace/tsiolkovsky-rocket.ap) | one stage that burns hydrogen reaches an orbit only when it starts 8.5 times as heavy as it arrives | 64.06% of the inputs: exp(9.4/4.4) |
| Electrical engineering | [Joule's law on a power line](../software/domains/electrical-engineering/transmission-loss.ap) | 10 MW through 5 Ω lose at most 1% from 70.7 kV on | 68.05% of the inputs: U² = P·R/0.01 |
| Materials science | [Bragg's law](../software/domains/materials-science/bragg-law.ap) | copper's X-rays of 0.154 nm are reflected by layers only when these lie at least 0.077 nm apart | 89.20% of the inputs: sin θ = λ/2d ≤ 1 |

<!-- end -->

The [benchmark corpus](../software/benchmarks/README.md) is separate from this list. Its models are frozen, because
experiments were registered against them before they ran.
