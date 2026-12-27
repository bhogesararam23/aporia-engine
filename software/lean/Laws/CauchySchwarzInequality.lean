/-
The Cauchy–Schwarz inequality: the square of a·c + b·d is at most (a² + b²)(c² + d²)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CauchySchwarzInequality

/-- `product <= lengths` -/
def Rule1 (a : ℝ) (b : ℝ) (c : ℝ) (d : ℝ) : Prop :=
  let product : ℝ := (a * c + b * d) ^ 2
  let lengths : ℝ := (a ^ 2 + b ^ 2) * (c ^ 2 + d ^ 2)
  product ≤ lengths

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (-1 : ℝ) 2, ∀ b ∈ Set.Icc (-3 : ℝ) 3, ∀ c ∈ Set.Icc (-1 : ℝ) 5, ∀ d ∈ Set.Icc (0 : ℝ) 2, Rule1 a b c d

end Aporia.CauchySchwarzInequality
