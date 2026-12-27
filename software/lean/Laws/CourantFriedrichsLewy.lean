/-
The Courant–Friedrichs–Lewy condition: the upwind scheme for a wave amplifies no component exactly when the Courant number is at most 1

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CourantFriedrichsLewy

/-- `excess <= 0` -/
def Rule1 (courant : ℝ) (angle : ℝ) : Prop :=
  let excess : ℝ := -2 * courant * (1 - courant) * (1 - Real.cos angle)
  excess ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ courant ∈ Set.Icc (0.01 : ℝ) 1.5, ∀ angle ∈ Set.Icc (0.1 : ℝ) 3.14, Rule1 courant angle

theorem holds1_box : ∀ courant ∈ Set.Icc (0.01 : ℝ) 1, ∀ angle ∈ Set.Icc (0.1 : ℝ) 3.14, Rule1 courant angle := by
  intro courant h1 angle h2
  have h : (Rule.le
      (.mul (.mul (.mul (.neg (.num 2 2 1 (by norm_num))) (.var 0)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.sub (.num 1 1 1 (by norm_num)) (.cos (.var 1))))
      (.num 0 0 1 (by norm_num))).Holds (values [courant, angle]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (1) (100) 100, side (10) (314) 100])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact h.2.2

theorem broken1_box : ∀ courant ∈ Set.Icc (1.25 : ℝ) 1.5, ∀ angle ∈ Set.Icc (1 : ℝ) 2, ¬ Rule1 courant angle := by
  intro courant h1 angle h2 told
  have h : (Rule.lt
      (.num 0 0 1 (by norm_num))
      (.mul (.mul (.mul (.neg (.num 2 2 1 (by norm_num))) (.var 0)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.sub (.num 1 1 1 (by norm_num)) (.cos (.var 1))))).Holds (values [courant, angle]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (125) (150) 100, side (1) (2) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.CourantFriedrichsLewy
