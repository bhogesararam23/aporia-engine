/-
The inequality of the arithmetic and the geometric mean: x³ + y³ + z³ is at least 3xyz

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.InequalityOfMeans

/-- `gap >= 0` -/
def Rule1 (x : ℝ) (y : ℝ) (z : ℝ) : Prop :=
  let gap : ℝ := x ^ 3 + y ^ 3 + z ^ 3 - 3 * x * y * z
  gap ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (0 : ℝ) 2, ∀ y ∈ Set.Icc (0 : ℝ) 3, ∀ z ∈ Set.Icc (0 : ℝ) 5, Rule1 x y z

end Aporia.InequalityOfMeans
