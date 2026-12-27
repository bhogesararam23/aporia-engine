/-
The period-doubling of the logistic map: the fixed point 1 - 1/r of x → rx(1 - x) is stable exactly up to r = 3

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LogisticFixedPoint

/-- `slope >= -1` -/
def Rule1 (r : ℝ) : Prop :=
  r ≠ 0 ∧
  let fixed_point : ℝ := 1 - 1 / r
  let slope : ℝ := r * (1 - 2 * fixed_point)
  slope ≥ -1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ r ∈ Set.Icc (1 : ℝ) 4, Rule1 r

theorem holds1_1 : ∀ r ∈ Set.Icc (1 : ℝ) 2.9998, Rule1 r := by
  intro r h1
  have h : (Rule.le
      (.neg (.num 1 1 1 (by norm_num)))
      (.mul (.var 0) (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 2 2 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.var 0))))))).Holds (values [r]) :=
    Rule.bySearch _ 0
    (box := [side (10000) (29998) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2.2.2.2.2, h.2.2⟩

theorem broken1_2 : ∀ r ∈ Set.Icc (3.0001 : ℝ) 4, ¬ Rule1 r := by
  intro r h1 told
  have h : (Rule.lt
      (.mul (.var 0) (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 2 2 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.var 0))))))
      (.neg (.num 1 1 1 (by norm_num)))).Holds (values [r]) :=
    Rule.bySearch _ 0
    (box := [side (30001) (40000) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.LogisticFixedPoint
