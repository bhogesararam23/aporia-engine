/-
Omori's formula: an earthquake is within 100 km when its two waves arrive at most 11.9 s apart

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.OmoriDistance

/-- `distance <= 100 km` -/
def Rule1 (delay : ℝ) : Prop :=
  (6 - 3.5 : ℝ) ≠ 0 ∧
  let distance : ℝ := delay * 6 * 3.5 / (6 - 3.5)
  distance ≤ 100

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ delay ∈ Set.Icc (0 : ℝ) 30, Rule1 delay

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.mul (.mul (.var 0) (.num 6 6 1 (by norm_num))) (.num 3.5 35 10 (by norm_num))) (.sub (.num 6 6 1 (by norm_num)) (.num 3.5 35 10 (by norm_num))))
      (.num 100 100 1 (by norm_num))

theorem meaning1 (delay : ℝ)
    (h : Checked1.Holds (values [delay])) : Rule1 delay :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 100 100 1 (by norm_num))
      (.div (.mul (.mul (.var 0) (.num 6 6 1 (by norm_num))) (.num 3.5 35 10 (by norm_num))) (.sub (.num 6 6 1 (by norm_num)) (.num 3.5 35 10 (by norm_num))))

theorem meaningOpposite1 (delay : ℝ)
    (h : CheckedOpposite1.Holds (values [delay])) : ¬ Rule1 delay :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ delay ∈ Set.Icc (0 : ℝ) 11.904, Rule1 delay := by
  intro delay h1
  exact meaning1 delay <|
    Checked1.bySearch 0 (box := [side (0000) (11904) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ delay ∈ Set.Icc (11.905 : ℝ) 30, ¬ Rule1 delay := by
  intro delay h1
  exact meaningOpposite1 delay <|
    CheckedOpposite1.bySearch 0 (box := [side (11905) (30000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ delay ∈ Set.Icc (0 : ℝ) 30, (Rule1 delay ↔ delay ≤ 250 / 3.5 / 6) := by
  intro delay ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.OmoriDistance
