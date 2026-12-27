/-
The slope of the logistic function: it is never more than 1/4, so each such layer makes a gradient at least four times smaller

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LogisticSlope

/-- `slope <= 1/4` -/
def Rule1 (x : ℝ) : Prop :=
  let e : ℝ := Real.exp (-x)
  (1 + e) ^ 2 ≠ 0 ∧
  let slope : ℝ := e / (1 + e) ^ 2
  slope ≤ 1 / 4

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (-20 : ℝ) 20, Rule1 x

end Aporia.LogisticSlope
