/-
Taylor's theorem with Lagrange's remainder: x - x³/6 differs from sin x by at most x⁵/120

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TaylorLagrange

/-- `error <= bound` -/
def Rule1 (x : ℝ) : Prop :=
  let error : ℝ := |Real.sin x - (x - x ^ 3 / 6)|
  let bound : ℝ := x ^ 5 / 120
  error ≤ bound

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (0.5 : ℝ) 3, Rule1 x

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.abs (.sub (.sin (.var 0)) (.sub (.var 0) (.div (.pow (.var 0) 3) (.num 6 6 1 (by norm_num))))))
      (.div (.pow (.var 0) 5) (.num 120 120 1 (by norm_num)))

theorem meaning1 (x : ℝ)
    (h : Checked1.Holds (values [x])) : Rule1 x :=
  h.2.2

theorem holds1_1 : ∀ x ∈ Set.Icc (1.5 : ℝ) 1.625, Rule1 x := by
  intro x h1
  exact meaning1 x <|
    Checked1.bySearch 4 (box := [side (1500) (1625) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part1 : ∀ x ∈ Set.Icc (1.625 : ℝ) 1.937, Rule1 x := by
  intro x h1
  exact meaning1 x <|
    Checked1.bySearch 5 (box := [side (1625) (1937) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2_part2 : ∀ x ∈ Set.Icc (1.937 : ℝ) 2.25, Rule1 x := by
  intro x h1
  exact meaning1 x <|
    Checked1.bySearch 4 (box := [side (1937) (2250) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ x ∈ Set.Icc (1.625 : ℝ) 2.25, Rule1 x := by
  intro x h0
  rcases le_total x 1.937 with k1 | k1
  · exact holds1_2_part1 x ⟨h0.1, k1⟩
  exact holds1_2_part2 x ⟨k1, h0.2⟩

theorem holds1_3 : ∀ x ∈ Set.Icc (2.25 : ℝ) 3, Rule1 x := by
  intro x h1
  exact meaning1 x <|
    Checked1.bySearch 4 (box := [side (225) (300) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.TaylorLagrange
