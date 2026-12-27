/-
Gauss's sum of the first n whole numbers: 1 + 2 + … + n is n(n + 1)/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.GaussSum

/-- `error <= 0` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sum : ℝ := 0
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + k
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  let error : ℝ := |sum - (n : ℝ) * ((n : ℝ) + 1) / 2|
  error ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (0 : ℕ) 300, Rule1 n

end Aporia.GaussSum
