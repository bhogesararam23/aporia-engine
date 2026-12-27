/-
Cardano's cubic and its discriminant: x³ + px + q = 0 has three real solutions exactly when -4p³ - 27q² is not negative

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CubicDiscriminant

/-- `discriminant >= 0` -/
def Rule1 (p : ℝ) (q : ℝ) : Prop :=
  let discriminant : ℝ := -4 * p ^ 3 - 27 * q ^ 2
  discriminant ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ p ∈ Set.Icc (-3 : ℝ) 0, ∀ q ∈ Set.Icc (-2 : ℝ) 2, Rule1 p q

theorem holds1_box : ∀ p ∈ Set.Icc ((-3) : ℝ) (-2), ∀ q ∈ Set.Icc (0 : ℝ) 1, Rule1 p q := by
  intro p h1 q h2
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.mul (.neg (.num 4 4 1 (by norm_num))) (.pow (.var 0) 3)) (.mul (.num 27 27 1 (by norm_num)) (.pow (.var 1) 2)))).Holds (values [p, q]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (-3) (-2) 1, side (0) (1) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact h.2.2

theorem broken1_box : ∀ p ∈ Set.Icc ((-1) : ℝ) 0, ∀ q ∈ Set.Icc (1 : ℝ) 2, ¬ Rule1 p q := by
  intro p h1 q h2 told
  have h : (Rule.lt
      (.sub (.mul (.neg (.num 4 4 1 (by norm_num))) (.pow (.var 0) 3)) (.mul (.num 27 27 1 (by norm_num)) (.pow (.var 1) 2)))
      (.num 0 0 1 (by norm_num))).Holds (values [p, q]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (-1) (0) 1, side (1) (2) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact absurd told (not_le.2 h.2.2)

end Aporia.CubicDiscriminant
