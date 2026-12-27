/-
Verhulst's logistic growth: a population below what its habitat carries never grows past it in small steps

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LogisticGrowth

/-- `last <= 1` -/
def Rule1 (start : ℝ) (rate : ℝ) : Prop :=
  let n : ℝ := start
  let n : ℝ := (fun n : ℝ =>
      let n : ℝ := n + rate * n * (1 - n)
      n)^[5] n
  let last : ℝ := n
  last ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ start ∈ Set.Icc (0.01 : ℝ) 1, ∀ rate ∈ Set.Icc (0 : ℝ) 0.5, Rule1 start rate

end Aporia.LogisticGrowth
