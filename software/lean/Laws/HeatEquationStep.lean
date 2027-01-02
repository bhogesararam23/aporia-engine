/-
Von Neumann's stability condition for the heat equation: the explicit scheme is stable for the shortest wave exactly when D·Δt/Δx² is at most 1/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HeatEquationStep

/-- `growth >= -1` -/
def Rule1 (step : ℝ) : Prop :=
  let diffusivity : ℝ := 0.0001
  let spacing : ℝ := 0.01
  spacing ^ 2 ≠ 0 ∧
  let ratio : ℝ := diffusivity * step / spacing ^ 2
  let growth : ℝ := 1 - 4 * ratio
  growth ≥ -1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ step ∈ Set.Icc (0 : ℝ) 1, Rule1 step

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.neg (.num 1 1 1 (by norm_num)))
      (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 4 4 1 (by norm_num)) (.div (.mul (.num 0.0001 1 10000 (by norm_num)) (.var 0)) (.pow (.num 0.01 1 100 (by norm_num)) 2))))

theorem meaning1 (step : ℝ)
    (h : Checked1.Holds (values [step])) : Rule1 step :=
  ⟨h.2.1.2.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 4 4 1 (by norm_num)) (.div (.mul (.num 0.0001 1 10000 (by norm_num)) (.var 0)) (.pow (.num 0.01 1 100 (by norm_num)) 2))))
      (.neg (.num 1 1 1 (by norm_num)))

theorem meaningOpposite1 (step : ℝ)
    (h : CheckedOpposite1.Holds (values [step])) : ¬ Rule1 step :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ step ∈ Set.Icc (0 : ℝ) 0.4999, Rule1 step := by
  intro step h1
  exact meaning1 step <|
    Checked1.bySearch 0 (box := [side (00000) (4999) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ step ∈ Set.Icc (0.5001 : ℝ) 1, ¬ Rule1 step := by
  intro step h1
  exact meaningOpposite1 step <|
    CheckedOpposite1.bySearch 0 (box := [side (5001) (10000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ step ∈ Set.Icc (0 : ℝ) 1, (Rule1 step ↔ step ≤ 0.5 * 0.01^2 / 0.0001) := by
  intro step ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.HeatEquationStep
