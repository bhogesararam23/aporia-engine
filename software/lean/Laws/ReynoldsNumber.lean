/-
Reynolds' criterion for laminar flow in a pipe: water in a pipe 2 cm wide flows in layers up to 11.5 cm/s

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ReynoldsNumber

/-- `reynolds <= 2300` -/
def Rule1 (speed : ℝ) : Prop :=
  let density : ℝ := 998.2
  let viscosity : ℝ := 0.001002
  let diameter : ℝ := 0.02
  viscosity ≠ 0 ∧
  let reynolds : ℝ := density * speed * diameter / viscosity
  reynolds ≤ 2300

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (0 : ℝ) 0.5, Rule1 speed

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.mul (.mul (.num 998.2 9982 10 (by norm_num)) (.var 0)) (.num 0.02 2 100 (by norm_num))) (.num 0.001002 1002 1000000 (by norm_num)))
      (.num 2300 2300 1 (by norm_num))

theorem meaning1 (speed : ℝ)
    (h : Checked1.Holds (values [speed])) : Rule1 speed :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 2300 2300 1 (by norm_num))
      (.div (.mul (.mul (.num 998.2 9982 10 (by norm_num)) (.var 0)) (.num 0.02 2 100 (by norm_num))) (.num 0.001002 1002 1000000 (by norm_num)))

theorem meaningOpposite1 (speed : ℝ)
    (h : CheckedOpposite1.Holds (values [speed])) : ¬ Rule1 speed :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ speed ∈ Set.Icc (0 : ℝ) 0.11543, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 0 (box := [side (000000) (11543) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ speed ∈ Set.Icc (0.11544 : ℝ) 0.5, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 0 (box := [side (11544) (50000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ speed ∈ Set.Icc (0 : ℝ) 0.5, (Rule1 speed ↔ speed ≤ 2300 * 0.001002 / 0.02 / 998.2) := by
  intro speed ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.ReynoldsNumber
