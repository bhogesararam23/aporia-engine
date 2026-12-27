/-
Conservation of energy in an elastic collision: two bodies that keep their momentum and their energy leave with the speeds of Huygens' formulas

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ElasticCollision

/-- `change <= before*0.000000000001` -/
def Rule1 (m1 : ℝ) (v1 : ℝ) : Prop :=
  let m2 : ℝ := 1
  m1 + m2 ≠ 0 ∧
  let after1 : ℝ := (m1 - m2) / (m1 + m2) * v1
  m1 + m2 ≠ 0 ∧
  let after2 : ℝ := 2 * m1 / (m1 + m2) * v1
  let before : ℝ := 0.5 * m1 * v1 ^ 2
  let after : ℝ := 0.5 * m1 * after1 ^ 2 + 0.5 * m2 * after2 ^ 2
  let change : ℝ := |after - before|
  change ≤ before * 0.000000000001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ m1 ∈ Set.Icc (1 : ℝ) 2, ∀ v1 ∈ Set.Icc (1 : ℝ) 3, Rule1 m1 v1

end Aporia.ElasticCollision
