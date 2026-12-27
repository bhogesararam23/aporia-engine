/-
The stability limit of the classical Runge–Kutta method: for u' = -λu the step may be at most 2.7853/λ

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RungeKuttaStability

/-- `abs(growth) <= 1` -/
def Rule1 (z : ℝ) : Prop :=
  let growth : ℝ := 1 + z * (1 + z / 2 * (1 + z / 3 * (1 + z / 4)))
  |growth| ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ z ∈ Set.Icc (-4 : ℝ) (-0.01), Rule1 z

theorem broken1_1 : ∀ z ∈ Set.Icc ((-4) : ℝ) (-2.7853), ¬ Rule1 z := by
  intro z h1 told
  have h : (Rule.lt
      (.num 1 1 1 (by norm_num))
      (.abs (.add (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 2 2 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 3 3 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 4 4 1 (by norm_num)))))))))))).Holds (values [z]) :=
    Rule.byTree _
    (.cut 0 (-1427 * 2 ^ 119)
    (.cut 0 (-45 * 2 ^ 124)
    (.cut 0 (-23 * 2 ^ 125)
    (.cut 0 (-3 * 2 ^ 128)
    (.leaf 11)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (-357 * 2 ^ 121)
    (.cut 0 (-179 * 2 ^ 122)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6)))
    (.cut 0 (-11409 * 2 ^ 116)
    (.cut 0 (-5705 * 2 ^ 117)
    (.cut 0 (-2853 * 2 ^ 118)
    (.leaf 6)
    (.leaf 6))
    (.leaf 6))
    (.cut 0 (-91269 * 2 ^ 113)
    (.cut 0 (-45635 * 2 ^ 114)
    (.leaf 6)
    (.leaf 6))
    (.leaf 11))))
    (box := [side (-40000) (-27853) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

theorem holds1_2 : ∀ z ∈ Set.Icc ((-2.7852) : ℝ) (-0.01), Rule1 z := by
  intro z h1
  have h : (Rule.le
      (.abs (.add (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 2 2 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 3 3 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 4 4 1 (by norm_num)))))))))))
      (.num 1 1 1 (by norm_num))).Holds (values [z]) :=
    Rule.byTree _
    (.cut 0 (-11 * 2 ^ 126)
    (.cut 0 (-89 * 2 ^ 123)
    (.cut 0 (-713 * 2 ^ 120)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (.cut 0 (-1 * 2 ^ 129)
    (.cut 0 (-5 * 2 ^ 127)
    (.leaf 11)
    (.leaf 6))
    (.leaf 6)))
    (box := [side (-27852) (-100) 10000])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact h.2.2

end Aporia.RungeKuttaStability
