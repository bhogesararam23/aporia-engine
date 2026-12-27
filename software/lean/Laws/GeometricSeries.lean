/-
The geometric series: 1 + r + r² + … + rⁿ⁻¹ is (1 - rⁿ)/(1 - r)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.GeometricSeries

/-- `error <= 0.000000000001` -/
def Rule1 (r : ℝ) (n : ℕ) : Prop :=
  let power : ℝ := 1
  let sum : ℝ := 0
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let sum : ℝ := state'.1
      let power : ℝ := state'.2
      let sum : ℝ := sum + power
      let power : ℝ := power * r
      (sum, power))^[n] (sum, power)
  let sum : ℝ := state'.1
  let power : ℝ := state'.2
  let error : ℝ := |sum * (1 - r) - (1 - power)|
  error ≤ 0.000000000001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ r ∈ Set.Icc (0 : ℝ) 0.9, ∀ n ∈ Set.Icc (0 : ℕ) 30, Rule1 r n

end Aporia.GeometricSeries
