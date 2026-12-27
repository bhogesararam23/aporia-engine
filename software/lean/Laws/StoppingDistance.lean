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

theorem holds1_1 : ∀ speed ∈ Set.Icc (1 : ℝ) 20.22, Rule1 speed := by
  intro speed h1
  have h : (Rule.le
      (.add (.mul (.var 0) (.num 1 1 1 (by norm_num))) (.div (.pow (.var 0) 2) (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 0.7 7 10 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num)))))
      (.num 50 50 1 (by norm_num))).Holds (values [speed]) :=
    Rule.byTree _
    (.cut 0 (323 * 2 ^ 76)
    (.cut 0 (5 * 2 ^ 82)
    (.cut 0 (1 * 2 ^ 84)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (161 * 2 ^ 77)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (20705 * 2 ^ 70)
    (.cut 0 (647 * 2 ^ 75)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (82821 * 2 ^ 68)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (100) (2022) 100])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.2.2, h.2.2⟩

theorem broken1_2 : ∀ speed ∈ Set.Icc (20.221 : ℝ) 40, ¬ Rule1 speed := by
  intro speed h1 told
  have h : (Rule.lt
      (.num 50 50 1 (by norm_num))
      (.add (.mul (.var 0) (.num 1 1 1 (by norm_num))) (.div (.pow (.var 0) 2) (.mul (.mul (.num 2 2 1 (by norm_num)) (.num 0.7 7 10 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num)))))).Holds (values [speed]) :=
    Rule.byTree _
    (.cut 0 (41 * 2 ^ 79)
    (.cut 0 (1295 * 2 ^ 74)
    (.cut 0 (2589 * 2 ^ 73)
    (.cut 0 (5177 * 2 ^ 72)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (81 * 2 ^ 78)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (3 * 2 ^ 83)
    (.cut 0 (11 * 2 ^ 81)
    (.cut 0 (21 * 2 ^ 80)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 85)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (20221) (40000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.StoppingDistance
