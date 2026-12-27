/-
Motzkin's polynomial: x⁴y² + x²y⁴ - 3x²y² + 1 is never negative, although it is no sum of squares of polynomials

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MotzkinPolynomial

/-- `value >= 0` -/
def Rule1 (x : ℝ) (y : ℝ) : Prop :=
  let value : ℝ := x ^ 4 * y ^ 2 + x ^ 2 * y ^ 4 - 3 * x ^ 2 * y ^ 2 + 1
  value ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (-2 : ℝ) 2, ∀ y ∈ Set.Icc (-2 : ℝ) 2, Rule1 x y

end Aporia.MotzkinPolynomial
