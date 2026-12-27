/-
Lyapunov's stability theorem: the energy of a damped oscillator never rises

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LyapunovDampedOscillator

/-- `power <= 0` -/
def Rule1 (position : ℝ) (velocity : ℝ) : Prop :=
  let damping : ℝ := 0.3
  let power : ℝ := velocity * (-position - damping * velocity) + position * velocity
  power ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ position ∈ Set.Icc (-1 : ℝ) 1, ∀ velocity ∈ Set.Icc (-1 : ℝ) 1, Rule1 position velocity

end Aporia.LyapunovDampedOscillator
