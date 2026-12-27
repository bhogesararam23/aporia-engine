/-
Nesbitt's inequality: a/(b + c) + b/(a + c) + c/(a + b) is at least 3/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NesbittInequality

/-- `total >= 3/2` -/
def Rule1 (a : ℝ) (b : ℝ) (c : ℝ) : Prop :=
  b + c ≠ 0 ∧
  a + c ≠ 0 ∧
  a + b ≠ 0 ∧
  let total : ℝ := a / (b + c) + b / (a + c) + c / (a + b)
  total ≥ 3 / 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Ioi (0 : ℝ), ∀ b ∈ Set.Ioi (0 : ℝ), ∀ c ∈ Set.Ioi (0 : ℝ), (a ≥ b) → (b ≥ c) → Rule1 a b c

end Aporia.NesbittInequality
