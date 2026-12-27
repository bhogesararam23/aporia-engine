/-
The damping of a series circuit: a resistor, an inductor of 10 mH and a capacitor of 1 µF do not ring exactly from 200 Ω on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SeriesResonanceDamping

/-- `discriminant >= 0` -/
def Rule1 (resistance : ℝ) : Prop :=
  let inductance : ℝ := 0.01
  let capacitance : ℝ := 0.000001
  capacitance ≠ 0 ∧
  let discriminant : ℝ := resistance ^ 2 - 4 * inductance / capacitance
  discriminant ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ resistance ∈ Set.Icc (0 : ℝ) 1000, Rule1 resistance

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.pow (.var 0) 2) (.div (.mul (.num 4 4 1 (by norm_num)) (.num 0.01 1 100 (by norm_num))) (.num 0.000001 1 1000000 (by norm_num))))

theorem meaning1 (resistance : ℝ)
    (h : Checked1.Holds (values [resistance])) : Rule1 resistance :=
  ⟨h.2.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.pow (.var 0) 2) (.div (.mul (.num 4 4 1 (by norm_num)) (.num 0.01 1 100 (by norm_num))) (.num 0.000001 1 1000000 (by norm_num))))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (resistance : ℝ)
    (h : CheckedOpposite1.Holds (values [resistance])) : ¬ Rule1 resistance :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ resistance ∈ Set.Icc (0 : ℝ) 199.9, ¬ Rule1 resistance := by
  intro resistance h1
  exact meaningOpposite1 resistance <|
    CheckedOpposite1.bySearch 0 (box := [side (00) (1999) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ resistance ∈ Set.Icc (200.1 : ℝ) 1000, Rule1 resistance := by
  intro resistance h1
  exact meaning1 resistance <|
    Checked1.bySearch 0 (box := [side (2001) (10000) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.SeriesResonanceDamping
