/-
The step limit of gradient descent: on a parabola of curvature L the method converges exactly when the step is below 2/L

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.GradientDescentStep

/-- `factor < 2` -/
def Rule1 (curvature : ℝ) (step : ℝ) : Prop :=
  let factor : ℝ := curvature * step
  factor < 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ curvature ∈ Set.Icc (1 : ℝ) 5, ∀ step ∈ Set.Icc (0 : ℝ) 1, Rule1 curvature step

theorem holds1_box : ∀ curvature ∈ Set.Icc (1 : ℝ) 5, ∀ step ∈ Set.Icc (0 : ℝ) 0.25, Rule1 curvature step := by
  intro curvature h1 step h2
  have h : (Rule.lt
      (.mul (.var 0) (.var 1))
      (.num 2 2 1 (by norm_num))).Holds (values [curvature, step]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (1) (5) 1, side (000) (25) 100])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact h.2.2

theorem broken1_box : ∀ curvature ∈ Set.Icc (4 : ℝ) 5, ∀ step ∈ Set.Icc (0.5 : ℝ) 1, ¬ Rule1 curvature step := by
  intro curvature h1 step h2 told
  have h : (Rule.le
      (.num 2 2 1 (by norm_num))
      (.mul (.var 0) (.var 1))).Holds (values [curvature, step]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (4) (5) 1, side (5) (10) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact absurd told (not_lt.2 h.2.2)

end Aporia.GradientDescentStep
