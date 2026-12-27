/-
The cut-off frequency of an RC filter: 1 kΩ and 100 nF let at least 1/√2 of a tone through up to 1592 Hz

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LowPassCutoff

/-- `gain >= sqrt(0.5)` -/
def Rule1 (tone : ℝ) : Prop :=
  let turn : ℝ := 2 * Real.pi * tone * 1 * 100 / 1000000
  0 ≤ 1 + turn ^ 2 ∧
  Real.sqrt (1 + turn ^ 2) ≠ 0 ∧
  let gain : ℝ := 1 / Real.sqrt (1 + turn ^ 2)
  gain ≥ Real.sqrt 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ tone ∈ Set.Icc (0 : ℝ) 2000, Rule1 tone

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.sqrt (.num 0.5 5 10 (by norm_num)))
      (.div (.num 1 1 1 (by norm_num)) (.sqrt (.add (.num 1 1 1 (by norm_num)) (.pow (.div (.mul (.mul (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.var 0)) (.num 1 1 1 (by norm_num))) (.num 100 100 1 (by norm_num))) (.num 1000000 1000000 1 (by norm_num))) 2))))

theorem meaning1 (tone : ℝ)
    (h : Checked1.Holds (values [tone])) : Rule1 tone :=
  ⟨h.2.1.2.1.2, h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.sqrt (.add (.num 1 1 1 (by norm_num)) (.pow (.div (.mul (.mul (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.var 0)) (.num 1 1 1 (by norm_num))) (.num 100 100 1 (by norm_num))) (.num 1000000 1000000 1 (by norm_num))) 2))))
      (.sqrt (.num 0.5 5 10 (by norm_num)))

theorem meaningOpposite1 (tone : ℝ)
    (h : CheckedOpposite1.Holds (values [tone])) : ¬ Rule1 tone :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ tone ∈ Set.Icc (0 : ℝ) 1591.5, Rule1 tone := by
  intro tone h1
  exact meaning1 tone <|
    Checked1.bySearch 0 (box := [side (00) (15915) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ tone ∈ Set.Icc (1591.6 : ℝ) 2000, ¬ Rule1 tone := by
  intro tone h1
  exact meaningOpposite1 tone <|
    CheckedOpposite1.bySearch 0 (box := [side (15916) (20000) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.LowPassCutoff
