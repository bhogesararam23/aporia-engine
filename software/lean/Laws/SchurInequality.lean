/-
Schur's inequality: a(a - b)(a - c) + b(b - a)(b - c) + c(c - a)(c - b) is not negative

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SchurInequality

/-- `total >= 0` -/
def Rule1 (a : ℝ) (b : ℝ) (c : ℝ) : Prop :=
  let total : ℝ := a * (a - b) * (a - c) + b * (b - a) * (b - c) + c * (c - a) * (c - b)
  total ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Ici (0 : ℝ), ∀ b ∈ Set.Ici (0 : ℝ), ∀ c ∈ Set.Ici (0 : ℝ), (a ≥ b) → (b ≥ c) → Rule1 a b c

end Aporia.SchurInequality
