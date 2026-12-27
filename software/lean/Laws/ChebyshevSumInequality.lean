/-
Chebyshev's sum inequality: where two lists rise together, the mean of the products is at least the product of the means

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ChebyshevSumInequality

/-- `mean_of_products >= product_of_means` -/
def Rule1 (x : ℝ) (y : ℝ) (u : ℝ) (v : ℝ) : Prop :=
  let mean_of_products : ℝ := (x * u + y * v) / 2
  let product_of_means : ℝ := (x + y) / 2 * (u + v) / 2
  mean_of_products ≥ product_of_means

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Ici (0 : ℝ), ∀ y ∈ Set.Ici (0 : ℝ), ∀ u ∈ Set.Ici (0 : ℝ), ∀ v ∈ Set.Ici (0 : ℝ), (x ≤ y) → (u ≤ v) → Rule1 x y u v

end Aporia.ChebyshevSumInequality
