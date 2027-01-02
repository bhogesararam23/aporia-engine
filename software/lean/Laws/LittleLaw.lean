/-
Little's law: a shop in which people stay five minutes has at most ten inside while at most two arrive per minute

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LittleLaw

/-- `inside <= 10` -/
def Rule1 (arrivals : ℝ) : Prop :=
  let inside : ℝ := arrivals * 5
  inside ≤ 10

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ arrivals ∈ Set.Icc (0 : ℝ) 4, Rule1 arrivals

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.var 0) (.num 5 5 1 (by norm_num)))
      (.num 10 10 1 (by norm_num))

theorem meaning1 (arrivals : ℝ)
    (h : Checked1.Holds (values [arrivals])) : Rule1 arrivals :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 10 10 1 (by norm_num))
      (.mul (.var 0) (.num 5 5 1 (by norm_num)))

theorem meaningOpposite1 (arrivals : ℝ)
    (h : CheckedOpposite1.Holds (values [arrivals])) : ¬ Rule1 arrivals :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ arrivals ∈ Set.Icc (0 : ℝ) 2, Rule1 arrivals := by
  intro arrivals h1
  exact meaning1 arrivals <|
    Checked1.bySearch 0 (box := [side (0) (2) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ arrivals ∈ Set.Icc (2.0001 : ℝ) 4, ¬ Rule1 arrivals := by
  intro arrivals h1
  exact meaningOpposite1 arrivals <|
    CheckedOpposite1.bySearch 0 (box := [side (20001) (40000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ arrivals ∈ Set.Icc (0 : ℝ) 4, (Rule1 arrivals ↔ arrivals ≤ 2) := by
  intro arrivals ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.LittleLaw
