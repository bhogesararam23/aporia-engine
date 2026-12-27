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

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.num 0 0 1 (by norm_num))
      (.sub (.pow (.mul (.num 2 2 1 (by norm_num)) (.add (.var 0) (.var 1))) 2) (.mul (.mul (.num 4 4 1 (by norm_num)) .pi) (.mul (.var 0) (.var 1))))

theorem meaning1 (width : ℝ) (height : ℝ)
    (h : Checked1.Holds (values [width, height])) : Rule1 width height :=
  h.2.2

theorem claim1 : ∀ width ∈ Set.Icc (0.1 : ℝ) 10, ∀ height ∈ Set.Icc (0.1 : ℝ) 10, Rule1 width height := by
  intro width h1 height h2
  exact meaning1 width height <|
    Checked1.bySearch 18 (box := [side (1) (100) 10, side (1) (100) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.IsoperimetricInequality
