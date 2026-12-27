/-
The half-life of a drug: of coffee's caffeine, with a half-life of 5 hours, at most a quarter is left after 10 hours

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EliminationHalfLife

/-- `left <= 0.25` -/
def Rule1 (time : ℝ) : Prop :=
  let left : ℝ := Real.exp (-Real.log 2 * time / 5)
  left ≤ 0.25

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ time ∈ Set.Icc (0 : ℝ) 24, Rule1 time

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.exp (.div (.mul (.neg (.log (.num 2 2 1 (by norm_num)))) (.var 0)) (.num 5 5 1 (by norm_num))))
      (.num 0.25 25 100 (by norm_num))

theorem meaning1 (time : ℝ)
    (h : Checked1.Holds (values [time])) : Rule1 time :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.25 25 100 (by norm_num))
      (.exp (.div (.mul (.neg (.log (.num 2 2 1 (by norm_num)))) (.var 0)) (.num 5 5 1 (by norm_num))))

theorem meaningOpposite1 (time : ℝ)
    (h : CheckedOpposite1.Holds (values [time])) : ¬ Rule1 time :=
  fun told => absurd told (not_le.2 h.2.2)

theorem broken1_1 : ∀ time ∈ Set.Icc (0 : ℝ) 9.999, ¬ Rule1 time := by
  intro time h1
  exact meaningOpposite1 time <|
    CheckedOpposite1.bySearch 0 (box := [side (0000) (9999) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ time ∈ Set.Icc (10.001 : ℝ) 24, Rule1 time := by
  intro time h1
  exact meaning1 time <|
    Checked1.bySearch 0 (box := [side (10001) (24000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.EliminationHalfLife
