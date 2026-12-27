/-
Joule's law on a power line: 10 MW through 5 Ω lose at most 1% from 70.7 kV on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TransmissionLoss

/-- `lost <= 0.1 MW` -/
def Rule1 (voltage : ℝ) : Prop :=
  voltage ≠ 0 ∧
  let current : ℝ := 10 / voltage * 1000
  let lost : ℝ := current ^ 2 * 5 / 1000000
  lost ≤ 0.1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ voltage ∈ Set.Icc (10 : ℝ) 200, Rule1 voltage

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.mul (.pow (.mul (.div (.num 10 10 1 (by norm_num)) (.var 0)) (.num 1000 1000 1 (by norm_num))) 2) (.num 5 5 1 (by norm_num))) (.num 1000000 1000000 1 (by norm_num)))
      (.num 0.1 1 10 (by norm_num))

theorem meaning1 (voltage : ℝ)
    (h : Checked1.Holds (values [voltage])) : Rule1 voltage :=
  ⟨h.1.1.1.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.1 1 10 (by norm_num))
      (.div (.mul (.pow (.mul (.div (.num 10 10 1 (by norm_num)) (.var 0)) (.num 1000 1000 1 (by norm_num))) 2) (.num 5 5 1 (by norm_num))) (.num 1000000 1000000 1 (by norm_num)))

theorem meaningOpposite1 (voltage : ℝ)
    (h : CheckedOpposite1.Holds (values [voltage])) : ¬ Rule1 voltage :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ voltage ∈ Set.Icc (10 : ℝ) 70.71, ¬ Rule1 voltage := by
  intro voltage h1
  exact meaningOpposite1 voltage <|
    CheckedOpposite1.bySearch 0 (box := [side (1000) (7071) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ voltage ∈ Set.Icc (70.72 : ℝ) 200, Rule1 voltage := by
  intro voltage h1
  exact meaning1 voltage <|
    Checked1.bySearch 0 (box := [side (7072) (20000) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.TransmissionLoss
