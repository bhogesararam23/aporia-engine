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

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.abs (.add (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 2 2 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 3 3 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 4 4 1 (by norm_num)))))))))))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (z : ℝ)
    (h : Checked1.Holds (values [z])) : Rule1 z :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1 1 1 (by norm_num))
      (.abs (.add (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 2 2 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.mul (.div (.var 0) (.num 3 3 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 4 4 1 (by norm_num)))))))))))

theorem meaningOpposite1 (z : ℝ)
    (h : CheckedOpposite1.Holds (values [z])) : ¬ Rule1 z :=
  fun told => absurd told (not_le.2 h.2.2)

theorem broken1_1 : ∀ z ∈ Set.Icc ((-4) : ℝ) (-2.7853), ¬ Rule1 z := by
  intro z h1
  exact meaningOpposite1 z <|
    CheckedOpposite1.bySearch 0 (box := [side (-40000) (-27853) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ z ∈ Set.Icc ((-2.7852) : ℝ) (-0.01), Rule1 z := by
  intro z h1
  exact meaning1 z <|
    Checked1.bySearch 3 (box := [side (-27852) (-100) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.RungeKuttaStability
