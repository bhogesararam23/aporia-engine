/-
The period-doubling of the logistic map: the fixed point 1 - 1/r of x → rx(1 - x) is stable exactly up to r = 3

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LogisticFixedPoint

/-- `slope >= -1` -/
def Rule1 (r : ℝ) : Prop :=
  r ≠ 0 ∧
  let fixed_point : ℝ := 1 - 1 / r
  let slope : ℝ := r * (1 - 2 * fixed_point)
  slope ≥ -1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ r ∈ Set.Icc (1 : ℝ) 4, Rule1 r

theorem broken1_1 : ∀ r ∈ Set.Icc (3.0001 : ℝ) 4, ¬ Rule1 r := by
  intro r h1 told
  have h : (Rule.lt
      (.mul (.var 0) (.sub (.num 1 1 1 (by norm_num)) (.mul (.num 2 2 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.var 0))))))
      (.neg (.num 1 1 1 (by norm_num)))).Holds (values [r]) :=
    Rule.byTree _
    (.cut 0 (385 * 2 ^ 121)
    (.cut 0 (3073 * 2 ^ 118)
    (.cut 0 (12289 * 2 ^ 116)
    (.cut 0 (24577 * 2 ^ 115)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (6145 * 2 ^ 117)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (769 * 2 ^ 120)
    (.cut 0 (1537 * 2 ^ 119)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (25 * 2 ^ 125)
    (.cut 0 (97 * 2 ^ 123)
    (.cut 0 (193 * 2 ^ 122)
    (.leaf 6)
    (.leaf 6))
    (.cut 0 (49 * 2 ^ 124)
    (.leaf 6)
    (.leaf 6)))
    (.cut 0 (7 * 2 ^ 127)
    (.cut 0 (13 * 2 ^ 126)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))))
    (box := [side (30001) (40000) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.LogisticFixedPoint
