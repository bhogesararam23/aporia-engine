/-
The Arrhenius equation: a reaction with 50 kJ/mol runs at least twice as fast as at 298.15 K from 308.6 K on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ArrheniusEquation

/-- `faster >= 2` -/
def Rule1 (temperature : ℝ) : Prop :=
  let activation_energy : ℝ := 50000
  let reference : ℝ := 298.15
  8.31446261815324 ≠ 0 ∧
  reference ≠ 0 ∧
  temperature ≠ 0 ∧
  let faster : ℝ := Real.exp (activation_energy / 8.31446261815324 * (1 / reference - 1 / temperature))
  faster ≥ 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ temperature ∈ Set.Icc (280 : ℝ) 350, Rule1 temperature

theorem broken1_1 : ∀ temperature ∈ Set.Icc (280 : ℝ) 308.76, ¬ Rule1 temperature := by
  intro temperature h1 told
  have h : (Rule.lt
      (.exp (.mul (.div (.num 50000 50000 1 (by norm_num)) (.num 8.31446261815324 831446261815324 100000000000000 (by norm_num))) (.sub (.div (.num 1 1 1 (by norm_num)) (.num 298.15 29815 100 (by norm_num))) (.div (.num 1 1 1 (by norm_num)) (.var 0)))))
      (.num 2 2 1 (by norm_num))).Holds (values [temperature]) :=
    Rule.byTree _
    (.cut 0 (1235 * 2 ^ 126)
    (.cut 0 (77 * 2 ^ 130)
    (.cut 0 (19 * 2 ^ 132)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (617 * 2 ^ 127)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (158085 * 2 ^ 119)
    (.cut 0 (39521 * 2 ^ 121)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (28000) (30876) 100])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2.2.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ temperature ∈ Set.Icc (308.761 : ℝ) 350, Rule1 temperature := by
  intro temperature h1
  have h : (Rule.le
      (.num 2 2 1 (by norm_num))
      (.exp (.mul (.div (.num 50000 50000 1 (by norm_num)) (.num 8.31446261815324 831446261815324 100000000000000 (by norm_num))) (.sub (.div (.num 1 1 1 (by norm_num)) (.num 298.15 29815 100 (by norm_num))) (.div (.num 1 1 1 (by norm_num)) (.var 0)))))).Holds (values [temperature]) :=
    Rule.byTree _
    (.cut 0 (2471 * 2 ^ 125)
    (.cut 0 (19761 * 2 ^ 122)
    (.cut 0 (79043 * 2 ^ 120)
    (.cut 0 (632343 * 2 ^ 117)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (4941 * 2 ^ 124)
    (.cut 0 (9881 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (39 * 2 ^ 131)
    (.cut 0 (155 * 2 ^ 129)
    (.cut 0 (309 * 2 ^ 128)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (5 * 2 ^ 134)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (308761) (350000) 1000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.1.2.2, h.2.1.2.1.2.2, h.2.1.2.2.2.2, h.2.2⟩

end Aporia.ArrheniusEquation
