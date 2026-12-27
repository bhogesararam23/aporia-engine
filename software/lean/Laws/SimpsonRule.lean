/-
Simpson's rule: it integrates every cubic polynomial exactly

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SimpsonRule

/-- `error <= 0.000000000001` -/
def Rule1 (a : ℝ) (b : ℝ) (c : ℝ) : Prop :=
  let left : ℝ := -a + b - c
  let right : ℝ := a + b + c
  let simpson : ℝ := (left + 4 * 0 + right) / 3
  let error : ℝ := |simpson - 2 * b / 3|
  error ≤ 0.000000000001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (-1 : ℝ) 1, ∀ b ∈ Set.Icc (-1 : ℝ) 1, ∀ c ∈ Set.Icc (-1 : ℝ) 1, Rule1 a b c

theorem claim1 : ∀ a ∈ Set.Icc (-1 : ℝ) 1, ∀ b ∈ Set.Icc (-1 : ℝ) 1, ∀ c ∈ Set.Icc (-1 : ℝ) 1, Rule1 a b c := by
  intro a h1 b h2 c h3
  have h : (Rule.le
      (.abs (.sub (.div (.add (.add (.sub (.add (.neg (.var 0)) (.var 1)) (.var 2)) (.mul (.num 4 4 1 (by norm_num)) (.num 0 0 1 (by norm_num)))) (.add (.add (.var 0) (.var 1)) (.var 2))) (.num 3 3 1 (by norm_num))) (.div (.mul (.num 2 2 1 (by norm_num)) (.var 1)) (.num 3 3 1 (by norm_num)))))
      (.num 0.000000000001 1 1000000000000 (by norm_num))).Holds (values [a, b, c]) :=
    Rule.byTree _
    (.leaf 11)
    (box := [side (-1) (1) 1, side (-1) (1) 1, side (-1) (1) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h3.1)) (le_trans (h3.2) (by norm_num))) inside_nil)))
    (whole_real (whole_real (whole_real whole_nil)))
    (by decide +kernel)
  exact h.2.2

end Aporia.SimpsonRule
