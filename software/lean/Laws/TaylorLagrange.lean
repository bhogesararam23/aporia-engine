/-
Taylor's theorem with Lagrange's remainder: x - x³/6 differs from sin x by at most x⁵/120

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TaylorLagrange

/-- `error <= bound` -/
def Rule1 (x : ℝ) : Prop :=
  let error : ℝ := |Real.sin x - (x - x ^ 3 / 6)|
  let bound : ℝ := x ^ 5 / 120
  error ≤ bound

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (0.5 : ℝ) 3, Rule1 x

theorem claim1 : ∀ x ∈ Set.Icc (0.5 : ℝ) 3, Rule1 x := by
  intro x h1
  have h : (Rule.le
      (.abs (.sub (.sin (.var 0)) (.sub (.var 0) (.div (.pow (.var 0) 3) (.num 6 6 1 (by norm_num))))))
      (.div (.pow (.var 0) 5) (.num 120 120 1 (by norm_num)))).Holds (values [x]) :=
    Rule.bySearch _ 17
    (box := [side (5) (30) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

end Aporia.TaylorLagrange
