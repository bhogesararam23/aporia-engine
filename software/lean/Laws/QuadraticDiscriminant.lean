/-
The discriminant of a quadratic equation: x² + bx + c = 0 has a real solution exactly when b² - 4c is not negative

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.QuadraticDiscriminant

/-- `discriminant >= 0` -/
def Rule1 (b : ℝ) (c : ℝ) : Prop :=
  let discriminant : ℝ := b * b - 4 * c
  discriminant ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ b ∈ Set.Icc (-2 : ℝ) 2, ∀ c ∈ Set.Icc (0 : ℝ) 1, Rule1 b c

theorem holds1_box : ∀ b ∈ Set.Icc (1.5 : ℝ) 2, ∀ c ∈ Set.Icc (0 : ℝ) 0.5, Rule1 b c := by
  intro b h1 c h2
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.mul (.var 0) (.var 0)) (.mul (.num 4 4 1 (by norm_num)) (.var 1)))).Holds (values [b, c]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (15) (20) 10, side (00) (5) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact h.2.2

theorem broken1_box : ∀ b ∈ Set.Icc (0 : ℝ) 1, ∀ c ∈ Set.Icc (0.5 : ℝ) 1, ¬ Rule1 b c := by
  intro b h1 c h2 told
  have h : (Rule.lt
      (.sub (.mul (.var 0) (.var 0)) (.mul (.num 4 4 1 (by norm_num)) (.var 1)))
      (.num 0 0 1 (by norm_num))).Holds (values [b, c]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (0) (1) 1, side (5) (10) 10])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.QuadraticDiscriminant
