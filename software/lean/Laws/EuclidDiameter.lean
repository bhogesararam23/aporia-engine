/-
Euclid, Elements I, definition 17: a line through the centre of a circle reaches it on both sides, at exactly two points

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EuclidDiameter

/-- `2 solutions for x in [-3, 3], y in [-3, 3]` -/
def Rule1 (radius : ℝ) (slope : ℝ) : Prop :=
  {point : ℝ × ℝ | let x : ℝ := point.1; let y : ℝ := point.2; x ∈ Set.Icc (-3 : ℝ) 3 ∧ y ∈ Set.Icc (-3 : ℝ) 3 ∧ x ^ 2 + y ^ 2 = radius ^ 2 ∧ y = slope * x}.ncard = 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ radius ∈ Set.Icc (1 : ℝ) 2, ∀ slope ∈ Set.Icc (-3 : ℝ) 3, Rule1 radius slope

end Aporia.EuclidDiameter
