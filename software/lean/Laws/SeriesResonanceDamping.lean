/-
The damping of a series circuit: a resistor, an inductor of 10 mH and a capacitor of 1 µF do not ring exactly from 200 Ω on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SeriesResonanceDamping

/-- `discriminant >= 0` -/
def Rule1 (resistance : ℝ) : Prop :=
  let inductance : ℝ := 0.01
  let capacitance : ℝ := 0.000001
  capacitance ≠ 0 ∧
  let discriminant : ℝ := resistance ^ 2 - 4 * inductance / capacitance
  discriminant ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ resistance ∈ Set.Icc (0 : ℝ) 1000, Rule1 resistance

theorem broken1_1 : ∀ resistance ∈ Set.Icc (0 : ℝ) 192, ¬ Rule1 resistance := by
  intro resistance h1 told
  have h : (Rule.lt
      (.sub (.pow (.var 0) 2) (.div (.mul (.num 4 4 1 (by norm_num)) (.num 0.01 1 100 (by norm_num))) (.num 0.000001 1 1000000 (by norm_num))))
      (.num 0 0 1 (by norm_num))).Holds (values [resistance]) :=
    Rule.byTree _
    (.cut 0 (1 * 2 ^ 135)
    (.leaf 6)
    (.leaf 6))
    (box := [side (0) (192) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ resistance ∈ Set.Icc (200.1 : ℝ) 1000, Rule1 resistance := by
  intro resistance h1
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.pow (.var 0) 2) (.div (.mul (.num 4 4 1 (by norm_num)) (.num 0.01 1 100 (by norm_num))) (.num 0.000001 1 1000000 (by norm_num))))).Holds (values [resistance]) :=
    Rule.byTree _
    (.cut 0 (51 * 2 ^ 130)
    (.cut 0 (401 * 2 ^ 127)
    (.cut 0 (801 * 2 ^ 126)
    (.cut 0 (1601 * 2 ^ 125)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (101 * 2 ^ 129)
    (.cut 0 (201 * 2 ^ 128)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 136)
    (.cut 0 (7 * 2 ^ 133)
    (.cut 0 (13 * 2 ^ 132)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (1 * 2 ^ 137)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (2001) (10000) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2.2, h.2.2⟩

end Aporia.SeriesResonanceDamping
