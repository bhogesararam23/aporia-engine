/-
Shannon's entropy of a coin: it is never more than one bit

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BinaryEntropy

/-- `entropy <= 1` -/
def Rule1 (p : ℝ) : Prop :=
  0 < p ∧
  0 < 1 - p ∧
  let entropy : ℝ := -p * Real.logb 2 p - (1 - p) * Real.logb 2 (1 - p)
  entropy ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ p ∈ Set.Icc (0.001 : ℝ) 0.999, Rule1 p

end Aporia.BinaryEntropy
