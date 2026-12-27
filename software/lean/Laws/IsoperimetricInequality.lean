/-
The isoperimetric inequality: of all shapes with one circumference the circle has the largest area: a rectangle always has less

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.IsoperimetricInequality

/-- `gap > 0` -/
def Rule1 (width : ℝ) (height : ℝ) : Prop :=
  let circumference : ℝ := 2 * (width + height)
  let area : ℝ := width * height
  let gap : ℝ := circumference ^ 2 - 4 * Real.pi * area
  gap > 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ width ∈ Set.Icc (0.1 : ℝ) 10, ∀ height ∈ Set.Icc (0.1 : ℝ) 10, Rule1 width height

end Aporia.IsoperimetricInequality
