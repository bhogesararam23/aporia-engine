/-
The barometric formula: air at 288.15 K keeps at least half of its pressure up to 5846 m

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BarometricFormula

/-- `share >= 0.5` -/
def Rule1 (height : ℝ) : Prop :=
  let molar_mass : ℝ := 0.0289644
  let gravity : ℝ := 9.80665
  let temperature : ℝ := 288.15
  8.31446261815324 * temperature ≠ 0 ∧
  let share : ℝ := Real.exp (-molar_mass * gravity * height / (8.31446261815324 * temperature))
  share ≥ 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ height ∈ Set.Icc (0 : ℝ) 10000, Rule1 height

theorem holds1_1 : ∀ height ∈ Set.Icc (0 : ℝ) 5846, Rule1 height := by
  intro height h1
  have h : (Rule.le
      (.num 0.5 5 10 (by norm_num))
      (.exp (.div (.mul (.mul (.neg (.num 0.0289644 289644 10000000 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num))) (.var 0)) (.mul (.num 8.31446261815324 831446261815324 100000000000000 (by norm_num)) (.num 288.15 28815 100 (by norm_num)))))).Holds (values [height]) :=
    Rule.byTree _
    (.cut 0 (45 * 2 ^ 135)
    (.cut 0 (5 * 2 ^ 138)
    (.cut 0 (1 * 2 ^ 140)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (11 * 2 ^ 137)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (365 * 2 ^ 132)
    (.cut 0 (91 * 2 ^ 134)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (1461 * 2 ^ 130)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (0) (5846) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ height ∈ Set.Icc (5847 : ℝ) 10000, ¬ Rule1 height := by
  intro height h1 told
  have h : (Rule.lt
      (.exp (.div (.mul (.mul (.neg (.num 0.0289644 289644 10000000 (by norm_num))) (.num 9.80665 980665 100000 (by norm_num))) (.var 0)) (.mul (.num 8.31446261815324 831446261815324 100000000000000 (by norm_num)) (.num 288.15 28815 100 (by norm_num)))))
      (.num 0.5 5 10 (by norm_num))).Holds (values [height]) :=
    Rule.byTree _
    (.cut 0 (23 * 2 ^ 136)
    (.cut 0 (183 * 2 ^ 133)
    (.cut 0 (731 * 2 ^ 131)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (3 * 2 ^ 139)
    (.leaf 6)
    (.leaf 6)))
    (box := [side (5847) (10000) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.BarometricFormula
