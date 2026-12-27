/-
The number of real roots of a cubic: x³ + px + q = 0 has three different real solutions exactly when -4p³ - 27q² is positive

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CubicThreeSolutions

/-- `3 solutions for x in [-4, 4]` -/
def Rule1 (p : ℝ) (q : ℝ) : Prop :=
  {x : ℝ | x ∈ Set.Icc (-4 : ℝ) 4 ∧ x ^ 3 + p * x + q = 0}.ncard = 3

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ p ∈ Set.Icc (-3 : ℝ) 0, ∀ q ∈ Set.Icc (-2 : ℝ) 2, Rule1 p q

end Aporia.CubicThreeSolutions
