/-
Kepler's equation: M = E - e·sin E has exactly one solution E for every mean anomaly M and every ellipse

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.KeplerEquation

/-- `1 solution for anomaly in [0, 6.283185307179586]` -/
def Rule1 (mean : ℝ) (eccentricity : ℝ) : Prop :=
  {anomaly : ℝ | anomaly ∈ Set.Icc (0 : ℝ) 6.283185307179586 ∧ anomaly - eccentricity * Real.sin anomaly = mean}.ncard = 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ mean ∈ Set.Icc (0 : ℝ) 6.283185307179586, ∀ eccentricity ∈ Set.Icc (0 : ℝ) 0.99, Rule1 mean eccentricity

/-- `mean <= 3.14159265 implies anomaly >= mean` -/
def Rule2 (mean : ℝ) (eccentricity : ℝ) : Prop :=
  ∀ anomaly ∈ Set.Icc (0 : ℝ) 6.283185307179586, anomaly - eccentricity * Real.sin anomaly = mean →
  (mean ≤ 3.14159265 → anomaly ≥ mean)

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ mean ∈ Set.Icc (0 : ℝ) 6.283185307179586, ∀ eccentricity ∈ Set.Icc (0 : ℝ) 0.99, Rule2 mean eccentricity

end Aporia.KeplerEquation
