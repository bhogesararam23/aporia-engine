/-
The Hardy–Weinberg law: never more than half of a population carries two different versions of a gene

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HardyWeinberg

/-- `mixed <= 0.5` -/
def Rule1 (p : ℝ) : Prop :=
  let mixed : ℝ := 2 * p * (1 - p)
  mixed ≤ 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ p ∈ Set.Icc (0 : ℝ) 1, Rule1 p

end Aporia.HardyWeinberg
