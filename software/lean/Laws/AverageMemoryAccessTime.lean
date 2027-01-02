/-
The average memory access time: a cache of 1 ns before a memory of 100 ns gives 3 ns or less while at most 2% of the accesses miss

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.AverageMemoryAccessTime

/-- `time <= 3 ns` -/
def Rule1 (missed : ℝ) : Prop :=
  let time : ℝ := 1 + missed * 100
  time ≤ 3

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ missed ∈ Set.Icc (0 : ℝ) 0.1, Rule1 missed

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.add (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.num 100 100 1 (by norm_num))))
      (.num 3 3 1 (by norm_num))

theorem meaning1 (missed : ℝ)
    (h : Checked1.Holds (values [missed])) : Rule1 missed :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 3 3 1 (by norm_num))
      (.add (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.num 100 100 1 (by norm_num))))

theorem meaningOpposite1 (missed : ℝ)
    (h : CheckedOpposite1.Holds (values [missed])) : ¬ Rule1 missed :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ missed ∈ Set.Icc (0 : ℝ) 0.01999, Rule1 missed := by
  intro missed h1
  exact meaning1 missed <|
    Checked1.bySearch 0 (box := [side (000000) (1999) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ missed ∈ Set.Icc (0.02001 : ℝ) 0.1, ¬ Rule1 missed := by
  intro missed h1
  exact meaningOpposite1 missed <|
    CheckedOpposite1.bySearch 0 (box := [side (2001) (10000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ missed ∈ Set.Icc (0 : ℝ) 0.1, (Rule1 missed ↔ missed ≤ 0.02) := by
  intro missed ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.AverageMemoryAccessTime
