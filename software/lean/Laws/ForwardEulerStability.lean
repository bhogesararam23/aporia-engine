/-
The stability limit of Euler's method: for u' = -λu the step may be at most 2/λ

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ForwardEulerStability

/-- `growth <= 1` -/
def Rule1 (step : ℝ) : Prop :=
  let rate : ℝ := 50
  let growth : ℝ := |1 - rate * step|
  growth ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ step ∈ Set.Icc (0 : ℝ) 0.08, Rule1 step

theorem holds1_1 : ∀ step ∈ Set.Icc (0 : ℝ) 0.039999, Rule1 step := by
  intro step h1
  have h : (Rule.le
      (.abs (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 50 50 1 (by norm_num)) (.var 0))))
      (.num 1 1 1 (by norm_num))).Holds (values [step]) :=
    Rule.byTree _
    (.cut 0 (327 * 2 ^ 115)
    (.cut 0 (81 * 2 ^ 117)
    (.cut 0 (5 * 2 ^ 121)
    (.cut 0 (1 * 2 ^ 123)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (163 * 2 ^ 116)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (2621 * 2 ^ 112)
    (.cut 0 (655 * 2 ^ 114)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (10485 * 2 ^ 110)
    (.leaf 6)
    (.leaf 6))))
    (box := [side (0000000) (39999) 1000000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

theorem broken1_2 : ∀ step ∈ Set.Icc (0.040001 : ℝ) 0.08, ¬ Rule1 step := by
  intro step h1 told
  have h : (Rule.lt
      (.num 1 1 1 (by norm_num))
      (.abs (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 50 50 1 (by norm_num)) (.var 0))))).Holds (values [step]) :=
    Rule.byTree _
    (.cut 0 (11 * 2 ^ 120)
    (.cut 0 (41 * 2 ^ 118)
    (.cut 0 (1311 * 2 ^ 113)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (21 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (1 * 2 ^ 124)
    (.cut 0 (3 * 2 ^ 122)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (40001) (80000) 1000000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.ForwardEulerStability
