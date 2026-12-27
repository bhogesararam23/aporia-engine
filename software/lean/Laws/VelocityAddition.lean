/-
Einstein's addition of velocities: two speeds below that of light never add up to more than it

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.VelocityAddition

/-- `sum < 1` -/
def Rule1 (u : ℝ) (v : ℝ) : Prop :=
  1 + u * v ≠ 0 ∧
  let sum : ℝ := (u + v) / (1 + u * v)
  sum < 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ u ∈ Set.Icc (0 : ℝ) 0.99, ∀ v ∈ Set.Icc (0 : ℝ) 0.99, Rule1 u v

end Aporia.VelocityAddition
