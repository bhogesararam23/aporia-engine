/-
The stopping distance: a car on a dry road (friction 0.7) that reacts in one second stops within 50 m up to 73 km/h

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.StoppingDistance

/-- `distance <= available` -/
def Rule1 (speed : ℝ) : Prop :=
  let gravity : ℝ := 9.80665
  let reaction : ℝ := 1
  2 * 0.7 * gravity ≠ 0 ∧
  let distance : ℝ := speed * reaction + speed ^ 2 / (2 * 0.7 * gravity)
  let available : ℝ := 50
  distance ≤ available

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (1 : ℝ) 40, Rule1 speed

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.add (.mul (.var 0) (.num 1 1 1 (by norm_num))) (.div (.pow (.var 0) 2) (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 0.7 7 10 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num)))))
      (.num 50 50 1 (by norm_num))

theorem meaning1 (speed : ℝ)
    (h : Checked1.Holds (values [speed])) : Rule1 speed :=
  ⟨h.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 50 50 1 (by norm_num))
      (.add (.mul (.var 0) (.num 1 1 1 (by norm_num))) (.div (.pow (.var 0) 2) (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 0.7 7 10 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num)))))

theorem meaningOpposite1 (speed : ℝ)
    (h : CheckedOpposite1.Holds (values [speed])) : ¬ Rule1 speed :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ speed ∈ Set.Icc (1 : ℝ) 20.22, Rule1 speed := by
  intro speed h1
  exact meaning1 speed <|
    Checked1.bySearch 0 (box := [side (100) (2022) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ speed ∈ Set.Icc (20.221 : ℝ) 40, ¬ Rule1 speed := by
  intro speed h1
  exact meaningOpposite1 speed <|
    CheckedOpposite1.bySearch 0 (box := [side (20221) (40000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.StoppingDistance
