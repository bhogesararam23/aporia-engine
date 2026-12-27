/-
Hoeffding's inequality: n observations between 0 and 1 give a mean within ε in 95% of cases when 2·exp(-2nε²) is at most 0.05

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HoeffdingInequality

/-- `risk <= 0.05` -/
def Rule1 (observations : ℝ) (error : ℝ) : Prop :=
  let risk : ℝ := 2 * Real.exp (-2 * observations * error ^ 2)
  risk ≤ 0.05

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ observations ∈ Set.Icc (10 : ℝ) 1000, ∀ error ∈ Set.Icc (0.02 : ℝ) 0.2, Rule1 observations error

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 2 2 1 (by norm_num)) (.exp (.mul (.mul (.neg (.num 2 2 1 (by norm_num))) (.var 0)) (.pow (.var 1) 2))))
      (.num 0.05 5 100 (by norm_num))

theorem meaning1 (observations : ℝ) (error : ℝ)
    (h : Checked1.Holds (values [observations, error])) : Rule1 observations error :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.05 5 100 (by norm_num))
      (.mul (.num 2 2 1 (by norm_num)) (.exp (.mul (.mul (.neg (.num 2 2 1 (by norm_num))) (.var 0)) (.pow (.var 1) 2))))

theorem meaningOpposite1 (observations : ℝ) (error : ℝ)
    (h : CheckedOpposite1.Holds (values [observations, error])) : ¬ Rule1 observations error :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_box : ∀ observations ∈ Set.Icc (512 : ℝ) 1000, ∀ error ∈ Set.Icc (0.125 : ℝ) 0.2, Rule1 observations error := by
  intro observations h1 error h2
  exact meaning1 observations error <|
    Checked1.bySearch 0 (box := [side (512) (1000) 1, side (125) (200) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

theorem broken1_box : ∀ observations ∈ Set.Icc (10 : ℝ) 256, ∀ error ∈ Set.Icc (0.02 : ℝ) 0.0625, ¬ Rule1 observations error := by
  intro observations h1 error h2
  exact meaningOpposite1 observations error <|
    CheckedOpposite1.bySearch 0 (box := [side (10) (256) 1, side (200) (625) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.HoeffdingInequality
