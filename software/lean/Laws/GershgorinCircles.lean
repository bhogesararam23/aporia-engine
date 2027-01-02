/-
Gershgorin's circle theorem: a matrix whose diagonal entries exceed the rest of their row is never singular

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.GershgorinCircles

/-- `determinant > 0` -/
def Rule1 (a : ℝ) (b : ℝ) (c : ℝ) (d : ℝ) : Prop :=
  let determinant : ℝ := d * (d * d - c * c) - a * (a * d - c * b) + b * (a * c - d * b)
  determinant > 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (-1 : ℝ) 1, ∀ b ∈ Set.Icc (-1 : ℝ) 1, ∀ c ∈ Set.Icc (-1 : ℝ) 1, ∀ d ∈ Set.Icc (2.5 : ℝ) 4, Rule1 a b c d

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.num 0 0 1 (by norm_num))
      (.add (.sub (.mul (.var 3) (.sub (.mul (.var 3) (.var 3)) (.mul (.var 2) (.var 2)))) (.mul (.var 0) (.sub (.mul (.var 0) (.var 3)) (.mul (.var 2) (.var 1))))) (.mul (.var 1) (.sub (.mul (.var 0) (.var 2)) (.mul (.var 3) (.var 1)))))

theorem meaning1 (a : ℝ) (b : ℝ) (c : ℝ) (d : ℝ)
    (h : Checked1.Holds (values [a, b, c, d])) : Rule1 a b c d :=
  h.2.2

theorem claim1 : ∀ a ∈ Set.Icc (-1 : ℝ) 1, ∀ b ∈ Set.Icc (-1 : ℝ) 1, ∀ c ∈ Set.Icc (-1 : ℝ) 1, ∀ d ∈ Set.Icc (2.5 : ℝ) 4, Rule1 a b c d := by
  intro a h1 b h2 c h3 d h4
  exact meaning1 a b c d <|
    Checked1.bySearch 0 (box := [side (-1) (1) 1, side (-1) (1) 1, side (-1) (1) 1, side (25) (40) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h3.1)) (le_trans (h3.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h4.1)) (le_trans (h4.2) (by norm_num))) inside_nil))))
      (whole_real (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

end Aporia.GershgorinCircles
