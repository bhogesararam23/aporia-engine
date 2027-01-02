/-
The dry adiabatic lapse rate: dry air that rises from 20 °C at the ground reaches the freezing point after 2050 m

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.DryAdiabaticLapse

/-- `temperature >= 273.15 K` -/
def Rule1 (height : ℝ) : Prop :=
  let temperature : ℝ := 293.15 - height * 1000 * 9.80665 / 1005
  temperature ≥ 273.15

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ height ∈ Set.Icc (0 : ℝ) 4, Rule1 height

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 273.15 27315 100 (by norm_num))
      (.sub (.num 293.15 29315 100 (by norm_num)) (.div (.mul (.mul (.var 0) (.num 1000 1000 1 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num))) (.num 1005 1005 1 (by norm_num))))

theorem meaning1 (height : ℝ)
    (h : Checked1.Holds (values [height])) : Rule1 height :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.num 293.15 29315 100 (by norm_num)) (.div (.mul (.mul (.var 0) (.num 1000 1000 1 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num))) (.num 1005 1005 1 (by norm_num))))
      (.num 273.15 27315 100 (by norm_num))

theorem meaningOpposite1 (height : ℝ)
    (h : CheckedOpposite1.Holds (values [height])) : ¬ Rule1 height :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ height ∈ Set.Icc (0 : ℝ) 2.0496, Rule1 height := by
  intro height h1
  exact meaning1 height <|
    Checked1.bySearch 0 (box := [side (00000) (20496) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ height ∈ Set.Icc (2.0497 : ℝ) 4, ¬ Rule1 height := by
  intro height h1
  exact meaningOpposite1 height <|
    CheckedOpposite1.bySearch 0 (box := [side (20497) (40000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ height ∈ Set.Icc (0 : ℝ) 4, (Rule1 height ↔ height ≤ 20100 / 9.80665 / 1000) := by
  intro height ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.DryAdiabaticLapse
