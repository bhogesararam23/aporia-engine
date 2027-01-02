/-
Gustafson's law: 64 processors do 60 times the work in the same time while at most 6.35% of it stays serial

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.GustafsonLaw

/-- `speedup >= 60` -/
def Rule1 (serial : ℝ) : Prop :=
  let speedup : ℝ := 64 - serial * (64 - 1)
  speedup ≥ 60

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ serial ∈ Set.Icc (0 : ℝ) 0.1, Rule1 serial

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 60 60 1 (by norm_num))
      (.sub (.num 64 64 1 (by norm_num)) (.mul (.var 0) (.sub (.num 64 64 1 (by norm_num)) (.num 1 1 1 (by norm_num)))))

theorem meaning1 (serial : ℝ)
    (h : Checked1.Holds (values [serial])) : Rule1 serial :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.num 64 64 1 (by norm_num)) (.mul (.var 0) (.sub (.num 64 64 1 (by norm_num)) (.num 1 1 1 (by norm_num)))))
      (.num 60 60 1 (by norm_num))

theorem meaningOpposite1 (serial : ℝ)
    (h : CheckedOpposite1.Holds (values [serial])) : ¬ Rule1 serial :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ serial ∈ Set.Icc (0 : ℝ) 0.06349, Rule1 serial := by
  intro serial h1
  exact meaning1 serial <|
    Checked1.bySearch 0 (box := [side (000000) (6349) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ serial ∈ Set.Icc (0.0635 : ℝ) 0.1, ¬ Rule1 serial := by
  intro serial h1
  exact meaningOpposite1 serial <|
    CheckedOpposite1.bySearch 0 (box := [side (635) (1000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ serial ∈ Set.Icc (0 : ℝ) 0.1, (Rule1 serial ↔ serial ≤ 4 / 63) := by
  intro serial ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.GustafsonLaw
