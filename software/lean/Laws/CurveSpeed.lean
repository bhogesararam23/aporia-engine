/-
The limiting speed in a curve: a car holds a dry curve of 50 m radius up to 67 km/h

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CurveSpeed

/-- `needed <= 0.7*9.80665 m/s^2` -/
def Rule1 (speed : ℝ) : Prop :=
  let needed : ℝ := (speed * 5 / 18) ^ 2 / 50
  needed ≤ 0.7 * 9.80665

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (10 : ℝ) 110, Rule1 speed

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.pow (.div (.mul (.var 0) (.num 5 5 1 (by norm_num))) (.num 18 18 1 (by norm_num))) 2) (.num 50 50 1 (by norm_num)))
      (.mul (.num 0.7 7 10 (by norm_num)) (.num 9.80665 980665 100000 (by norm_num)))

theorem meaning1 (speed : ℝ)
    (h : Checked1.Holds (values [speed])) : Rule1 speed :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.mul (.num 0.7 7 10 (by norm_num)) (.num 9.80665 980665 100000 (by norm_num)))
      (.div (.pow (.div (.mul (.var 0) (.num 5 5 1 (by norm_num))) (.num 18 18 1 (by norm_num))) 2) (.num 50 50 1 (by norm_num)))

theorem meaningOpposite1 (speed : ℝ)
    (h : CheckedOpposite1.Holds (values [speed])) : ¬ Rule1 speed :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ speed ∈ Set.Icc (10 : ℝ) 66.69, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 0 (box := [side (1000) (6669) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ speed ∈ Set.Icc (66.7 : ℝ) 110, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 0 (box := [side (667) (1100) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.CurveSpeed
