/-
The whole numbers of IEEE 754 binary64: x + 1 differs from x for every number; in binary64 only up to 2⁵³

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LargestExactWholeNumber

/-- `step >= 1` -/
def Rule1 (exponent : ℕ) : Prop :=
  let x : ℝ := 1
  let x : ℝ := (fun x : ℝ =>
      let x : ℝ := x + x
      x)^[exponent] x
  let step : ℝ := x + 1 - x
  step ≥ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ exponent ∈ Set.Icc (40 : ℕ) 63, Rule1 exponent

end Aporia.LargestExactWholeNumber
