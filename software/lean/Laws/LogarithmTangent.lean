/-
The tangent line of the logarithm: ln(1 + x) is at most x

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LogarithmTangent

/-- `gap >= 0` -/
def Rule1 (x : ℝ) : Prop :=
  0 < 1 + x ∧
  let gap : ℝ := x - Real.log (1 + x)
  gap ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (-0.9 : ℝ) 10, Rule1 x

theorem claim1 : ∀ x ∈ Set.Icc (-0.9 : ℝ) 10, Rule1 x := by
  intro x h1
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.var 0) (.log (.add (.num 1 1 1 (by norm_num)) (.var 0))))).Holds (values [x]) :=
    Rule.byTree _
    (.cut 0 (1 * 2 ^ 130)
    (.cut 0 (1 * 2 ^ 129)
    (.cut 0 (0 * 2 ^ 0)
    (.leaf 11)
    (.leaf 11))
    (.leaf 6))
    (.leaf 6))
    (box := [side (-9) (100) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.2, h.2.2⟩

end Aporia.LogarithmTangent
