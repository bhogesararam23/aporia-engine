/-
The Mandelbrot set: for a c within 1/4 of zero the iteration z → z² + c never leaves the disc of radius 1/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MandelbrotEscape

/-- `next <= 0.5` -/
def Rule1 (radius : ℝ) (c : ℝ) : Prop :=
  let next : ℝ := radius ^ 2 + c
  next ≤ 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ radius ∈ Set.Icc (0 : ℝ) 0.5, ∀ c ∈ Set.Icc (0 : ℝ) 0.25, Rule1 radius c

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.add (.pow (.var 0) 2) (.var 1))
      (.num 0.5 5 10 (by norm_num))

theorem meaning1 (radius : ℝ) (c : ℝ)
    (h : Checked1.Holds (values [radius, c])) : Rule1 radius c :=
  h.2.2

theorem claim1 : ∀ radius ∈ Set.Icc (0 : ℝ) 0.5, ∀ c ∈ Set.Icc (0 : ℝ) 0.25, Rule1 radius c := by
  intro radius h1 c h2
  exact meaning1 radius c <|
    Checked1.bySearch 0 (box := [side (00) (5) 10, side (000) (25) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.MandelbrotEscape
