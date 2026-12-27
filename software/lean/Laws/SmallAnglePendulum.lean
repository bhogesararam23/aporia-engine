/-
The small-angle approximation: replacing sin θ by θ is wrong by at most 1% up to 0.2446 rad (14°)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SmallAnglePendulum

/-- `error <= 0.01` -/
def Rule1 (angle : ℝ) : Prop :=
  let exact : ℝ := Real.sin angle
  exact ≠ 0 ∧
  let error : ℝ := (angle - exact) / exact
  error ≤ 0.01

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ angle ∈ Set.Icc (0.01 : ℝ) 1, Rule1 angle

theorem holds1_1 : ∀ angle ∈ Set.Icc (0.01 : ℝ) 0.24409, Rule1 angle := by
  intro angle h1
  have h : (Rule.le
      (.div (.sub (.var 0) (.sin (.var 0))) (.sin (.var 0)))
      (.num 0.01 1 100 (by norm_num))).Holds (values [angle]) :=
    Rule.bySearch _ 12
    (box := [side (1000) (24409) 100000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ angle ∈ Set.Icc (0.2441 : ℝ) 1, ¬ Rule1 angle := by
  intro angle h1 told
  have h : (Rule.lt
      (.num 0.01 1 100 (by norm_num))
      (.div (.sub (.var 0) (.sin (.var 0))) (.sin (.var 0)))).Holds (values [angle]) :=
    Rule.bySearch _ 8
    (box := [side (2441) (10000) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.SmallAnglePendulum
