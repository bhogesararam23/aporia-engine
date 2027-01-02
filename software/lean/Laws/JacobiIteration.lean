/-
The spectral radius and Jacobi's iteration: Jacobi's method for the matrix with rows (1, a) and (b, 1), neither of them negative, converges exactly when ab is less than 1

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.JacobiIteration

/-- `spectral_radius_squared < 1` -/
def Rule1 (a : ℝ) (b : ℝ) : Prop :=
  let spectral_radius_squared : ℝ := -(0 * 0 - -a * -b)
  spectral_radius_squared < 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (0 : ℝ) 2, ∀ b ∈ Set.Icc (0 : ℝ) 2, Rule1 a b

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.neg (.sub (.mul (.num 0 0 1 (by norm_num)) (.num 0 0 1 (by norm_num))) (.mul (.neg (.var 0)) (.neg (.var 1)))))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (a : ℝ) (b : ℝ)
    (h : Checked1.Holds (values [a, b])) : Rule1 a b :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.le
      (.num 1 1 1 (by norm_num))
      (.neg (.sub (.mul (.num 0 0 1 (by norm_num)) (.num 0 0 1 (by norm_num))) (.mul (.neg (.var 0)) (.neg (.var 1)))))

theorem meaningOpposite1 (a : ℝ) (b : ℝ)
    (h : CheckedOpposite1.Holds (values [a, b])) : ¬ Rule1 a b :=
  fun told => absurd told (not_lt.2 h.2.2)

theorem holds1_box : ∀ a ∈ Set.Icc (0 : ℝ) 0.25, ∀ b ∈ Set.Icc (0 : ℝ) 2, Rule1 a b := by
  intro a h1 b h2
  exact meaning1 a b <|
    Checked1.bySearch 0 (box := [side (000) (25) 100, side (0) (2) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

theorem broken1_box : ∀ a ∈ Set.Icc (1 : ℝ) 2, ∀ b ∈ Set.Icc (1 : ℝ) 2, ¬ Rule1 a b := by
  intro a h1 b h2
  exact meaningOpposite1 a b <|
    CheckedOpposite1.bySearch 0 (box := [side (1) (2) 1, side (1) (2) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.JacobiIteration
