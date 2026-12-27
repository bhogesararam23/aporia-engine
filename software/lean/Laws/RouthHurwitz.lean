/-
The Routh–Hurwitz criterion: s³ + as² + 4s + K, with a positive K, has all its roots in the left half-plane exactly when K is below 4a

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RouthHurwitz

/-- `margin > 0` -/
def Rule1 (a : ℝ) (gain : ℝ) : Prop :=
  let margin : ℝ := a * 4 - gain
  margin > 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (0 : ℝ) 1, ∀ gain ∈ Set.Icc (0 : ℝ) 4, Rule1 a gain

theorem holds1_box : ∀ a ∈ Set.Icc (0.75 : ℝ) 1, ∀ gain ∈ Set.Icc (0 : ℝ) 2, Rule1 a gain := by
  intro a h1 gain h2
  have h : (Rule.lt
      (.num 0 0 1 (by norm_num))
      (.sub (.mul (.var 0) (.num 4 4 1 (by norm_num))) (.var 1))).Holds (values [a, gain]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (75) (100) 100, side (0) (2) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact h.2.2

theorem broken1_box : ∀ a ∈ Set.Icc (0 : ℝ) 0.5, ∀ gain ∈ Set.Icc (2 : ℝ) 4, ¬ Rule1 a gain := by
  intro a h1 gain h2 told
  have h : (Rule.le
      (.sub (.mul (.var 0) (.num 4 4 1 (by norm_num))) (.var 1))
      (.num 0 0 1 (by norm_num))).Holds (values [a, gain]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (00) (5) 10, side (2) (4) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
    (whole_real (whole_real whole_nil))
    (by decide +kernel)
  exact absurd told (not_lt.2 h.2.2)

end Aporia.RouthHurwitz
