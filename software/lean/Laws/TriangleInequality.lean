/-
The triangle inequality, by Heron's formula: three lengths form a triangle exactly when s(s - a)(s - b)(s - c) is not negative

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TriangleInequality

/-- `area_squared >= 0` -/
def Rule1 (a : ℝ) (b : ℝ) : Prop :=
  let s : ℝ := (a + b + 1) / 2
  let area_squared : ℝ := s * (s - a) * (s - b) * (s - 1)
  area_squared ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (0 : ℝ) 1, ∀ b ∈ Set.Icc (0 : ℝ) 1, Rule1 a b

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0 0 1 (by norm_num))
      (.mul (.mul (.mul (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.sub (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.var 0))) (.sub (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.var 1))) (.sub (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.num 1 1 1 (by norm_num))))

theorem meaning1 (a : ℝ) (b : ℝ)
    (h : Checked1.Holds (values [a, b])) : Rule1 a b :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.mul (.mul (.mul (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.sub (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.var 0))) (.sub (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.var 1))) (.sub (.div (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 2 2 1 (by norm_num))) (.num 1 1 1 (by norm_num))))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (a : ℝ) (b : ℝ)
    (h : CheckedOpposite1.Holds (values [a, b])) : ¬ Rule1 a b :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_box : ∀ a ∈ Set.Icc (0.5 : ℝ) 1, ∀ b ∈ Set.Icc (0.5 : ℝ) 1, Rule1 a b := by
  intro a h1 b h2
  exact meaning1 a b <|
    Checked1.bySearch 3 (box := [side (5) (10) 10, side (5) (10) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

theorem broken1_box : ∀ a ∈ Set.Icc (0 : ℝ) 0.5, ∀ b ∈ Set.Icc (0 : ℝ) 0.25, ¬ Rule1 a b := by
  intro a h1 b h2
  exact meaningOpposite1 a b <|
    CheckedOpposite1.bySearch 1 (box := [side (00) (5) 10, side (000) (25) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.TriangleInequality
