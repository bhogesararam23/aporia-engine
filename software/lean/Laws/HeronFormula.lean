/-
Heron's formula: what stands under its root is not negative for any three lengths of which none is longer than the other two together

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HeronFormula

/-- `s*(s-a)*(s-b)*(s-c) >= 0` -/
def Rule1 (a : ℝ) (b : ℝ) (c : ℝ) : Prop :=
  let s : ℝ := (a + b + c) / 2
  s * (s - a) * (s - b) * (s - c) ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Ioi (0 : ℝ), ∀ b ∈ Set.Ioi (0 : ℝ), ∀ c ∈ Set.Ioi (0 : ℝ), (a ≤ b + c) → (b ≤ a + c) → (c ≤ a + b) → Rule1 a b c

end Aporia.HeronFormula
