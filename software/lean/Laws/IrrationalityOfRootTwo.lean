/-
The irrationality of √2: no fraction n/m has the square 2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.IrrationalityOfRootTwo

/-- `n^2 != 2*m^2` -/
def Rule1 (n : ℕ) (m : ℕ) : Prop :=
  (n : ℝ) ^ 2 < 2 * (m : ℝ) ^ 2 ∨ (n : ℝ) ^ 2 > 2 * (m : ℝ) ^ 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 200, ∀ m ∈ Set.Icc (1 : ℕ) 200, Rule1 n m

end Aporia.IrrationalityOfRootTwo
