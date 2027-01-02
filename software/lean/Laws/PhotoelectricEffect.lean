/-
Einstein's photoelectric equation: light frees electrons from sodium (2.28 eV) exactly above 551 THz

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PhotoelectricEffect

/-- `kinetic_energy >= 0` -/
def Rule1 (frequency : ℝ) : Prop :=
  let voltage : ℝ := 2.28
  let work_function : ℝ := 1602176634e-28 * voltage
  let kinetic_energy : ℝ := 662607015e-42 * frequency - work_function
  kinetic_energy ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ frequency ∈ Set.Icc (3e14 : ℝ) 1e15, Rule1 frequency

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1602176634e-28 1602176634 10000000000000000000000000000 (by norm_num)) (.num 2.28 228 100 (by norm_num))))

theorem meaning1 (frequency : ℝ)
    (h : Checked1.Holds (values [frequency])) : Rule1 frequency :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.mul (.num 662607015e-42 662607015 1000000000000000000000000000000000000000000 (by norm_num)) (.var 0)) (.mul (.num 1602176634e-28 1602176634 10000000000000000000000000000 (by norm_num)) (.num 2.28 228 100 (by norm_num))))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (frequency : ℝ)
    (h : CheckedOpposite1.Holds (values [frequency])) : ¬ Rule1 frequency :=
  fun told => absurd told (not_le.2 h.2.2)

theorem broken1_1 : ∀ frequency ∈ Set.Icc (3e14 : ℝ) 551300000000000, ¬ Rule1 frequency := by
  intro frequency h1
  exact meaningOpposite1 frequency <|
    CheckedOpposite1.bySearch 0 (box := [side (300000000000000) (551300000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ frequency ∈ Set.Icc (551310000000000 : ℝ) 1e15, Rule1 frequency := by
  intro frequency h1
  exact meaning1 frequency <|
    Checked1.bySearch 0 (box := [side (551310000000000) (1000000000000000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ frequency ∈ Set.Icc (3e14 : ℝ) 1e15, (Rule1 frequency ↔ frequency ≥ 1.602176634e-19 * 2.28 / 6.62607015e-34) := by
  intro frequency ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.PhotoelectricEffect
