/-
The repetition code: sending a bit three times and taking the majority helps exactly while fewer than half of the bits are flipped

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RepetitionCode

/-- `gain >= 0` -/
def Rule1 (flipped : ℝ) : Prop :=
  let wrong : ℝ := 3 * flipped ^ 2 * (1 - flipped) + flipped ^ 3
  let gain : ℝ := flipped - wrong
  gain ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ flipped ∈ Set.Icc (0 : ℝ) 1, Rule1 flipped

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.var 0) (.add (.mul (.mul (.num 3 3 1 (by norm_num)) (.pow (.var 0) 2)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.pow (.var 0) 3)))

theorem meaning1 (flipped : ℝ)
    (h : Checked1.Holds (values [flipped])) : Rule1 flipped :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.var 0) (.add (.mul (.mul (.num 3 3 1 (by norm_num)) (.pow (.var 0) 2)) (.sub (.num 1 1 1 (by norm_num)) (.var 0))) (.pow (.var 0) 3)))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (flipped : ℝ)
    (h : CheckedOpposite1.Holds (values [flipped])) : ¬ Rule1 flipped :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ flipped ∈ Set.Icc (0 : ℝ) 0.5, Rule1 flipped := by
  intro flipped h1
  exact meaning1 flipped <|
    Checked1.bySearch 4 (box := [side (00) (5) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ flipped ∈ Set.Icc (0.5001 : ℝ) 0.9999, ¬ Rule1 flipped := by
  intro flipped h1
  exact meaningOpposite1 flipped <|
    CheckedOpposite1.bySearch 4 (box := [side (5001) (9999) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.RepetitionCode
