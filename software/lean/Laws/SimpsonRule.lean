/-
Simpson's rule: it integrates every cubic polynomial exactly

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SimpsonRule

/-- `error <= 0.000000000001` -/
def Rule1 (a : ℝ) (b : ℝ) (c : ℝ) : Prop :=
  let left : ℝ := -a + b - c
  let right : ℝ := a + b + c
  let simpson : ℝ := (left + 4 * 0 + right) / 3
  let error : ℝ := |simpson - 2 * b / 3|
  error ≤ 0.000000000001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (-1 : ℝ) 1, ∀ b ∈ Set.Icc (-1 : ℝ) 1, ∀ c ∈ Set.Icc (-1 : ℝ) 1, Rule1 a b c

end Aporia.SimpsonRule
