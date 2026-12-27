/-
The tangent line of the logarithm: ln(1 + x) is at most x

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LogarithmTangent

/-- `gap >= 0` -/
def Rule1 (x : ℝ) : Prop :=
  0 < 1 + x ∧
  let gap : ℝ := x - Real.log (1 + x)
  gap ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (-0.9 : ℝ) 10, Rule1 x

end Aporia.LogarithmTangent
