/-
Young's inequality for products: ab is at most a³/3 + b^(3/2)/(3/2)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.YoungInequality

/-- `gap >= 0` -/
def Rule1 (a : ℝ) (b : ℝ) : Prop :=
  0 ≤ b ∧
  let gap : ℝ := a ^ 3 / 3 + b * Real.sqrt b / 1.5 - a * b
  gap ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (0 : ℝ) 2, ∀ b ∈ Set.Icc (0 : ℝ) 4, Rule1 a b

end Aporia.YoungInequality
