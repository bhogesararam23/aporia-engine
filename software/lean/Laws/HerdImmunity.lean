/-
The threshold of Kermack and McKendrick: an infection dies out exactly when a share of at least 1 - 1/R₀ is immune

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HerdImmunity

/-- `each_infects <= 1` -/
def Rule1 (reproduction : ℝ) (immune : ℝ) : Prop :=
  let each_infects : ℝ := reproduction * (1 - immune)
  each_infects ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ reproduction ∈ Set.Icc (1 : ℝ) 6, ∀ immune ∈ Set.Icc (0 : ℝ) 1, Rule1 reproduction immune

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.var 0) (.sub (.num 1 1 1 (by norm_num)) (.var 1)))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (reproduction : ℝ) (immune : ℝ)
    (h : Checked1.Holds (values [reproduction, immune])) : Rule1 reproduction immune :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1 1 1 (by norm_num))
      (.mul (.var 0) (.sub (.num 1 1 1 (by norm_num)) (.var 1)))

theorem meaningOpposite1 (reproduction : ℝ) (immune : ℝ)
    (h : CheckedOpposite1.Holds (values [reproduction, immune])) : ¬ Rule1 reproduction immune :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_box : ∀ reproduction ∈ Set.Icc (1 : ℝ) 6, ∀ immune ∈ Set.Icc (0.875 : ℝ) 1, Rule1 reproduction immune := by
  intro reproduction h1 immune h2
  exact meaning1 reproduction immune <|
    Checked1.bySearch 0 (box := [side (1) (6) 1, side (875) (1000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

theorem broken1_box : ∀ reproduction ∈ Set.Icc (4 : ℝ) 6, ∀ immune ∈ Set.Icc (0 : ℝ) 0.5, ¬ Rule1 reproduction immune := by
  intro reproduction h1 immune h2
  exact meaningOpposite1 reproduction immune <|
    CheckedOpposite1.bySearch 0 (box := [side (4) (6) 1, side (00) (5) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.HerdImmunity
