/-
Cournot's duopoly: when two firms sell to a market that takes 3 at a price of 0 and both sell 1, neither earns more with another amount

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CournotDuopoly

/-- `gain >= 0` -/
def Rule1 (quantity : ℝ) : Prop :=
  let price : ℝ := 3 - 1 - quantity
  let gain : ℝ := 1 - quantity * price
  gain ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ quantity ∈ Set.Icc (0 : ℝ) 3, Rule1 quantity

end Aporia.CournotDuopoly
