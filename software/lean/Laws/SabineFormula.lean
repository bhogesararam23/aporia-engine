/-
Sabine's formula: a room of 200 m³ echoes for at most one second with 32.2 m² of absorbing surface

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SabineFormula

/-- `echo <= 1 s` -/
def Rule1 (absorbing : ℝ) : Prop :=
  absorbing ≠ 0 ∧
  let echo : ℝ := 0.161 * 200 / absorbing
  echo ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ absorbing ∈ Set.Icc (10 : ℝ) 60, Rule1 absorbing

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.mul (.num 0.161 161 1000 (by norm_num)) (.num 200 200 1 (by norm_num))) (.var 0))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (absorbing : ℝ)
    (h : Checked1.Holds (values [absorbing])) : Rule1 absorbing :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1 1 1 (by norm_num))
      (.div (.mul (.num 0.161 161 1000 (by norm_num)) (.num 200 200 1 (by norm_num))) (.var 0))

theorem meaningOpposite1 (absorbing : ℝ)
    (h : CheckedOpposite1.Holds (values [absorbing])) : ¬ Rule1 absorbing :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ absorbing ∈ Set.Icc (10 : ℝ) 32.199, ¬ Rule1 absorbing := by
  intro absorbing h1
  exact meaningOpposite1 absorbing <|
    CheckedOpposite1.bySearch 0 (box := [side (10000) (32199) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ absorbing ∈ Set.Icc (32.201 : ℝ) 60, Rule1 absorbing := by
  intro absorbing h1
  exact meaning1 absorbing <|
    Checked1.bySearch 0 (box := [side (32201) (60000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.SabineFormula
