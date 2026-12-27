/-
Euler's formula for planar graphs: a complete graph with n corners can be drawn without crossings only when n(n - 1)/2 is at most 3n - 6

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EulerPlanarGraphs

/-- `edges <= most` -/
def Rule1 (corners : ℕ) : Prop :=
  let edges : ℝ := (corners : ℝ) * ((corners : ℝ) - 1) / 2
  let most : ℝ := 3 * (corners : ℝ) - 6
  edges ≤ most

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ corners ∈ Set.Icc (3 : ℕ) 12, Rule1 corners

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.mul (.var 0) (.sub (.var 0) (.num 1 1 1 (by norm_num)))) (.num 2 2 1 (by norm_num)))
      (.sub (.mul (.num 3 3 1 (by norm_num)) (.var 0)) (.num 6 6 1 (by norm_num)))

theorem meaning1 (corners : ℕ)
    (h : Checked1.Holds (values [(corners : ℝ)])) : Rule1 corners :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.mul (.num 3 3 1 (by norm_num)) (.var 0)) (.num 6 6 1 (by norm_num)))
      (.div (.mul (.var 0) (.sub (.var 0) (.num 1 1 1 (by norm_num)))) (.num 2 2 1 (by norm_num)))

theorem meaningOpposite1 (corners : ℕ)
    (h : CheckedOpposite1.Holds (values [(corners : ℝ)])) : ¬ Rule1 corners :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ corners ∈ Set.Icc (3 : ℕ) 4, Rule1 corners := by
  intro corners h1
  exact meaning1 corners <|
    Checked1.bySearch 1 (box := [side (3) (4) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat corners whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ corners ∈ Set.Icc (5 : ℕ) 12, ¬ Rule1 corners := by
  intro corners h1
  exact meaningOpposite1 corners <|
    CheckedOpposite1.bySearch 0 (box := [side (5) (12) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat corners whole_nil)
      (by decide +kernel)

end Aporia.EulerPlanarGraphs
