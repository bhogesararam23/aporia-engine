/-
The cycles of Lotka and Volterra: x - ln x + y - ln y does not change while hunters y and prey x follow their equations

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LotkaVolterra

/-- `change <= 0.001` -/
def Rule1 (prey : ℝ) : Prop :=
  let x : ℝ := prey
  let y : ℝ := 0.5
  0 < prey ∧
  let before : ℝ := prey - Real.log prey + 0.5 - Real.log 0.5
  ∀ xAt yAt : ℝ → ℝ,
  xAt 0 = x →
  yAt 0 = y →
  (∀ t' ∈ Set.Icc (0 : ℝ) 2,
    let x : ℝ := xAt t'
    let y : ℝ := yAt t'
    HasDerivWithinAt xAt (x * (1 - y)) (Set.Icc 0 2) t' ∧
    HasDerivWithinAt yAt (y * (x - 1)) (Set.Icc 0 2) t') →
  let x : ℝ := xAt 2
  let y : ℝ := yAt 2
  0 < x ∧
  0 < y ∧
  let after : ℝ := x - Real.log x + y - Real.log y
  let change : ℝ := |after - before|
  change ≤ 0.001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ prey ∈ Set.Icc (0.9 : ℝ) 1.1, Rule1 prey

end Aporia.LotkaVolterra
