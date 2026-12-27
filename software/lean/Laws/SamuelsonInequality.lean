/-
Samuelson's inequality: no value lies more than √(n - 1) standard deviations from the mean, here for three values

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SamuelsonInequality

/-- `gap >= 0` -/
def Rule1 (x : ℝ) (y : ℝ) (z : ℝ) : Prop :=
  let mean : ℝ := (x + y + z) / 3
  let variance : ℝ := ((x - mean) ^ 2 + (y - mean) ^ 2 + (z - mean) ^ 2) / 3
  let farthest : ℝ := z - mean
  let gap : ℝ := 2 * variance - farthest ^ 2
  gap ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (0 : ℝ) 1, ∀ y ∈ Set.Icc (1 : ℝ) 2, ∀ z ∈ Set.Icc (3 : ℝ) 4, Rule1 x y z

end Aporia.SamuelsonInequality
