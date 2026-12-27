/-
Bernoulli's inequality: (1 + x)ⁿ is at least 1 + nx for every x of at least -1 and every whole n of at least 1

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BernoulliInequality

/-- `power >= line` -/
def Rule1 (x : ℝ) (n : ℕ) : Prop :=
  let power : ℝ := 1
  let power : ℝ := (fun power : ℝ =>
      let power : ℝ := power * (1 + x)
      power)^[n] power
  let line : ℝ := 1 + (n : ℝ) * x
  power ≥ line

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ x ∈ Set.Icc (-1 : ℝ) 3, ∀ n ∈ Set.Icc (1 : ℕ) 12, Rule1 x n

end Aporia.BernoulliInequality
