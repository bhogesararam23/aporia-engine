/-
Sylvester's criterion: a symmetric matrix with diagonal 2, d and side entry a is positive definite exactly when 2d - a² is positive

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SylvesterCriterion

/-- `determinant > 0` -/
def Rule1 (a : ℝ) (d : ℝ) : Prop :=
  let determinant : ℝ := 2 * d - a * a
  determinant > 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (-2 : ℝ) 2, ∀ d ∈ Set.Icc (0 : ℝ) 2, Rule1 a d

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.num 0 0 1 (by norm_num))
      (.sub (.mul (.num 2 2 1 (by norm_num)) (.var 1)) (.mul (.var 0) (.var 0)))

theorem meaning1 (a : ℝ) (d : ℝ)
    (h : Checked1.Holds (values [a, d])) : Rule1 a d :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.le
      (.sub (.mul (.num 2 2 1 (by norm_num)) (.var 1)) (.mul (.var 0) (.var 0)))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (a : ℝ) (d : ℝ)
    (h : CheckedOpposite1.Holds (values [a, d])) : ¬ Rule1 a d :=
  fun told => absurd told (not_lt.2 h.2.2)

theorem holds1_box : ∀ a ∈ Set.Icc ((-1) : ℝ) 0, ∀ d ∈ Set.Icc (1 : ℝ) 2, Rule1 a d := by
  intro a h1 d h2
  exact meaning1 a d <|
    Checked1.bySearch 0 (box := [side (-1) (0) 1, side (1) (2) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

theorem broken1_box : ∀ a ∈ Set.Icc ((-2) : ℝ) (-1.5), ∀ d ∈ Set.Icc (0 : ℝ) 1, ¬ Rule1 a d := by
  intro a h1 d h2
  exact meaningOpposite1 a d <|
    CheckedOpposite1.bySearch 0 (box := [side (-20) (-15) 10, side (0) (1) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.SylvesterCriterion
