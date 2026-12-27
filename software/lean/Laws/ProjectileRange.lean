/-
Galileo's parabola of a projectile: the range is v² sin 2θ/g, and no angle beats 45°

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ProjectileRange

/-- `range <= farthest` -/
def Rule1 (speed : ℝ) (angle : ℝ) : Prop :=
  let gravity : ℝ := 9.80665
  gravity ≠ 0 ∧
  let range : ℝ := speed ^ 2 * Real.sin (2 * angle) / gravity
  gravity ≠ 0 ∧
  let farthest : ℝ := speed ^ 2 / gravity
  range ≤ farthest

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ speed ∈ Set.Icc (20 : ℝ) 50, ∀ angle ∈ Set.Icc (0 : ℝ) 1.57, Rule1 speed angle

end Aporia.ProjectileRange
