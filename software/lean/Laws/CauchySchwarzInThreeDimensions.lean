/-
The Cauchy–Schwarz inequality in three dimensions: the square of the scalar product of two vectors is at most the product of the squares of their lengths

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CauchySchwarzInThreeDimensions

/-- `(x_1*y_1+x_2*y_2+x_3*y_3)^2 <= (x_1*x_1+x_2*x_2+x_3*x_3)*(y_1*y_1+y_2*y_2+y_3*y_3)` -/
def Rule1 (x_1 : ℝ) (x_2 : ℝ) (x_3 : ℝ) (y_1 : ℝ) (y_2 : ℝ) (y_3 : ℝ) : Prop :=
  (x_1 * y_1 + x_2 * y_2 + x_3 * y_3) ^ 2 ≤ (x_1 * x_1 + x_2 * x_2 + x_3 * x_3) * (y_1 * y_1 + y_2 * y_2 + y_3 * y_3)

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x_1 ∈ Set.Icc (-10 : ℝ) 10, ∀ x_2 ∈ Set.Icc (-10 : ℝ) 10, ∀ x_3 ∈ Set.Icc (-10 : ℝ) 10, ∀ y_1 ∈ Set.Icc (-10 : ℝ) 10, ∀ y_2 ∈ Set.Icc (-10 : ℝ) 10, ∀ y_3 ∈ Set.Icc (-10 : ℝ) 10, Rule1 x_1 x_2 x_3 y_1 y_2 y_3

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.pow (.add (.add (.mul (.var 0) (.var 3)) (.mul (.var 1) (.var 4))) (.mul (.var 2) (.var 5))) 2)
      (.mul (.add (.add (.mul (.var 0) (.var 0)) (.mul (.var 1) (.var 1))) (.mul (.var 2) (.var 2))) (.add (.add (.mul (.var 3) (.var 3)) (.mul (.var 4) (.var 4))) (.mul (.var 5) (.var 5))))

theorem meaning1 (x_1 : ℝ) (x_2 : ℝ) (x_3 : ℝ) (y_1 : ℝ) (y_2 : ℝ) (y_3 : ℝ)
    (h : Checked1.Holds (values [x_1, x_2, x_3, y_1, y_2, y_3])) : Rule1 x_1 x_2 x_3 y_1 y_2 y_3 :=
  h.2.2

theorem claim1 : ∀ x_1 ∈ Set.Icc (-10 : ℝ) 10, ∀ x_2 ∈ Set.Icc (-10 : ℝ) 10, ∀ x_3 ∈ Set.Icc (-10 : ℝ) 10, ∀ y_1 ∈ Set.Icc (-10 : ℝ) 10, ∀ y_2 ∈ Set.Icc (-10 : ℝ) 10, ∀ y_3 ∈ Set.Icc (-10 : ℝ) 10, Rule1 x_1 x_2 x_3 y_1 y_2 y_3 := by
  intro x_1 h1 x_2 h2 x_3 h3 y_1 h4 y_2 h5 y_3 h6
  simp only [Rule1]
  nlinarith [sq_nonneg ((1 : ℝ) * x_1 * y_3 + (-1 : ℝ) * x_3 * y_1), sq_nonneg ((-1 : ℝ) * x_1 * y_2 + (1 : ℝ) * x_2 * y_1), sq_nonneg ((1 : ℝ) * x_2 * y_3 + (-1 : ℝ) * x_3 * y_2)]

end Aporia.CauchySchwarzInThreeDimensions
