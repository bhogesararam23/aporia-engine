/-
Heron's and Newton's iteration for a square root: six steps from any start between 1 and 3 give √2 to within a millionth

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NewtonRaphsonSquareRoot

/-- `error <= 0.000001` -/
def Rule1 (start : ℝ) : Prop :=
  let x : ℝ := start
  (∀ round < 6,
    let x : ℝ := (fun x : ℝ =>
        let x : ℝ := 0.5 * (x + 2 / x)
        x)^[round] x
    x ≠ 0) ∧
  let x : ℝ := (fun x : ℝ =>
      let x : ℝ := 0.5 * (x + 2 / x)
      x)^[6] x
  let error : ℝ := |x - Real.sqrt 2|
  error ≤ 0.000001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ start ∈ Set.Icc (1 : ℝ) 3, Rule1 start

end Aporia.NewtonRaphsonSquareRoot
