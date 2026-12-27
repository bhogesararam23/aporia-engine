/-
Ostwald's dilution law: a weak acid in water dissociates to one degree and to no other: K = cα²/(1 - α) has one solution α

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.OstwaldDilution

/-- `1 solution for degree in [0, 1]` -/
def Rule1 (constant : ℝ) (concentration : ℝ) : Prop :=
  {degree : ℝ | degree ∈ Set.Icc (0 : ℝ) 1 ∧ concentration * degree * degree = constant * (1 - degree)}.ncard = 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ constant ∈ Set.Icc (0.000001 : ℝ) 10, ∀ concentration ∈ Set.Icc (1 : ℝ) 1000, Rule1 constant concentration

end Aporia.OstwaldDilution
