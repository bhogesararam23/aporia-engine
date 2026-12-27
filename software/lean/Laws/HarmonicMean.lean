/-
The harmonic and the geometric mean: 2/(1/x + 1/y) is at most √(xy)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HarmonicMean

/-- `harmonic <= geometric` -/
def Rule1 (x : ℝ) (y : ℝ) : Prop :=
  x ≠ 0 ∧
  y ≠ 0 ∧
  1 / x + 1 / y ≠ 0 ∧
  let harmonic : ℝ := 2 / (1 / x + 1 / y)
  0 ≤ x * y ∧
  let geometric : ℝ := Real.sqrt (x * y)
  harmonic ≤ geometric

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Ioi (0 : ℝ), ∀ y ∈ Set.Ioi (0 : ℝ), Rule1 x y

end Aporia.HarmonicMean
