/-
The second-order condition for convexity: ln(1 + eˣ), the softplus function, is convex: its second derivative is positive

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SecondOrderConvexity

/-- `second_derivative > 0` -/
def Rule1 (x : ℝ) : Prop :=
  1 + Real.exp (-x) ≠ 0 ∧
  let sigmoid : ℝ := 1 / (1 + Real.exp (-x))
  let second_derivative : ℝ := sigmoid * (1 - sigmoid)
  second_derivative > 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (-30 : ℝ) 30, Rule1 x

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.num 0 0 1 (by norm_num))
      (.mul (.div (.num 1 1 1 (by norm_num)) (.add (.num 1 1 1 (by norm_num)) (.exp (.neg (.var 0))))) (.sub (.num 1 1 1 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.add (.num 1 1 1 (by norm_num)) (.exp (.neg (.var 0)))))))

theorem meaning1 (x : ℝ)
    (h : Checked1.Holds (values [x])) : Rule1 x :=
  ⟨h.2.1.1.2.2, h.2.2⟩

theorem claim1 : ∀ x ∈ Set.Icc (-30 : ℝ) 30, Rule1 x := by
  intro x h1
  exact meaning1 x <|
    Checked1.bySearch 0 (box := [side (-30) (30) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.SecondOrderConvexity
