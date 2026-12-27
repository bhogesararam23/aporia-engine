/-
Nicomachus' theorem: the first n cubes add up to the square of what the first n numbers add up to

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NicomachusTheorem

/-- `error <= 0` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let cubes : ℝ := 0
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let cubes : ℝ := state'.2
      let k : ℝ := k + 1
      let cubes : ℝ := cubes + k * k * k
      (k, cubes))^[n] (k, cubes)
  let k : ℝ := state'.1
  let cubes : ℝ := state'.2
  let sum : ℝ := (n : ℝ) * ((n : ℝ) + 1) / 2
  let error : ℝ := |cubes - sum * sum|
  error ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (0 : ℕ) 60, Rule1 n

end Aporia.NicomachusTheorem
