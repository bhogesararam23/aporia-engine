/-
Manning's formula: water in a channel with a hydraulic radius of 1 m and a roughness of 0.03 flows at most 2 m/s up to a slope of 0.36%

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ManningFormula

/-- `speed <= 2` -/
def Rule1 (slope : ℝ) : Prop :=
  0 ≤ slope ∧
  let speed : ℝ := 1 / 0.03 * Real.sqrt slope
  speed ≤ 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ slope ∈ Set.Icc (0 : ℝ) 0.01, Rule1 slope

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.div (.num 1 1 1 (by norm_num)) (.num 0.03 3 100 (by norm_num))) (.sqrt (.var 0)))
      (.num 2 2 1 (by norm_num))

theorem meaning1 (slope : ℝ)
    (h : Checked1.Holds (values [slope])) : Rule1 slope :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 2 2 1 (by norm_num))
      (.mul (.div (.num 1 1 1 (by norm_num)) (.num 0.03 3 100 (by norm_num))) (.sqrt (.var 0)))

theorem meaningOpposite1 (slope : ℝ)
    (h : CheckedOpposite1.Holds (values [slope])) : ¬ Rule1 slope :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ slope ∈ Set.Icc (0 : ℝ) 0.003599, Rule1 slope := by
  intro slope h1
  exact meaning1 slope <|
    Checked1.bySearch 0 (box := [side (0000000) (3599) 1000000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ slope ∈ Set.Icc (0.003601 : ℝ) 0.01, ¬ Rule1 slope := by
  intro slope h1
  exact meaningOpposite1 slope <|
    CheckedOpposite1.bySearch 0 (box := [side (3601) (10000) 1000000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.ManningFormula
