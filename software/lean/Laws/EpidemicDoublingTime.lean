/-
The doubling time of an epidemic: cases that grow by a rate of at least 9.9% a day double within a week

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EpidemicDoublingTime

/-- `time <= 7 day` -/
def Rule1 (rate : ℝ) : Prop :=
  rate ≠ 0 ∧
  let time : ℝ := Real.log 2 / rate
  time ≤ 7

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ rate ∈ Set.Icc (0.01 : ℝ) 0.3, Rule1 rate

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.log (.num 2 2 1 (by norm_num))) (.var 0))
      (.num 7 7 1 (by norm_num))

theorem meaning1 (rate : ℝ)
    (h : Checked1.Holds (values [rate])) : Rule1 rate :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 7 7 1 (by norm_num))
      (.div (.log (.num 2 2 1 (by norm_num))) (.var 0))

theorem meaningOpposite1 (rate : ℝ)
    (h : CheckedOpposite1.Holds (values [rate])) : ¬ Rule1 rate :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ rate ∈ Set.Icc (0.01 : ℝ) 0.09902, ¬ Rule1 rate := by
  intro rate h1
  exact meaningOpposite1 rate <|
    CheckedOpposite1.bySearch 0 (box := [side (1000) (9902) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ rate ∈ Set.Icc (0.09903 : ℝ) 0.3, Rule1 rate := by
  intro rate h1
  exact meaning1 rate <|
    Checked1.bySearch 0 (box := [side (9903) (30000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.EpidemicDoublingTime
