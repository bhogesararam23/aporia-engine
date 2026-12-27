/-
The period of a pendulum: let go at 90°, a pendulum of 1 m reaches its lowest point after 0.5921 s, 18% later than a small swing would

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PendulumPeriod

/-- `final >= 0` -/
def Rule1 (time : ℝ) : Prop :=
  let length : ℝ := 1
  let gravity : ℝ := 9.80665
  let angle : ℝ := Real.pi / 2
  let speed : ℝ := 0
  ∀ angleAt speedAt : ℝ → ℝ,
  angleAt 0 = angle →
  speedAt 0 = speed →
  (∀ t' ∈ Set.Icc (0 : ℝ) time,
    let angle : ℝ := angleAt t'
    let speed : ℝ := speedAt t'
    HasDerivWithinAt angleAt speed (Set.Icc 0 time) t' ∧
    HasDerivWithinAt speedAt (-gravity / length * Real.sin angle) (Set.Icc 0 time) t') →
  (∀ t' ∈ Set.Icc (0 : ℝ) time,
    let angle : ℝ := angleAt t'
    let speed : ℝ := speedAt t'
    length ≠ 0) ∧
  let angle : ℝ := angleAt time
  let speed : ℝ := speedAt time
  let final : ℝ := angle
  final ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ time ∈ Set.Icc (0.5 : ℝ) 0.7, Rule1 time

end Aporia.PendulumPeriod
