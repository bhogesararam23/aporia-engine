/-
Fermat's last theorem for cubes: a³ + b³ is never c³

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.FermatLastTheoremCubes

/-- `a^3+b^3 != c^3` -/
def Rule1 (a : ℕ) (b : ℕ) (c : ℕ) : Prop :=
  (a : ℝ) ^ 3 + (b : ℝ) ^ 3 < (c : ℝ) ^ 3 ∨ (a : ℝ) ^ 3 + (b : ℝ) ^ 3 > (c : ℝ) ^ 3

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (1 : ℕ) 30, ∀ b ∈ Set.Icc (1 : ℕ) 30, ∀ c ∈ Set.Icc (1 : ℕ) 40, Rule1 a b c

end Aporia.FermatLastTheoremCubes
