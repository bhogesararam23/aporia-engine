/-
Fermat's little theorem for a prime of 40 digits: a^(p - 1) leaves the remainder 1 when it is divided by the prime p = 10³⁹ + 3, for a from 2 to 60

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.FermatLittleTheorem40Digits

/-- `difference <= 0` -/
def Rule1 (a : ℕ) : Prop :=
  let p : ℝ := 10 ^ 39 + 3
  let difference : ℝ := |modularPower (a : ℝ) (p - 1) p - 1|
  difference ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (2 : ℕ) 60, Rule1 a

end Aporia.FermatLittleTheorem40Digits
