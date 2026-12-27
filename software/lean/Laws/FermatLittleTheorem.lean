/-
Fermat's little theorem: a^p leaves the same remainder as a when it is divided by a prime p

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.FermatLittleTheorem

/-- `difference <= 0` -/
def Rule1 (p : ℕ) (a : ℕ) : Prop :=
  let power : ℝ := 1
  (∀ round < p,
    let power : ℝ := (fun power : ℝ =>
        let power : ℝ := remainder (power * (a : ℝ)) (p : ℝ)
        power)^[round] power
    (p : ℝ) ≠ 0) ∧
  let power : ℝ := (fun power : ℝ =>
      let power : ℝ := remainder (power * (a : ℝ)) (p : ℝ)
      power)^[p] power
  (p : ℝ) ≠ 0 ∧
  let difference : ℝ := |power - remainder (a : ℝ) (p : ℝ)|
  difference ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ p ∈ ({2, 3, 5, 7, 11, 13, 17, 19, 23} : Set ℕ), ∀ a ∈ Set.Icc (0 : ℕ) 25, Rule1 p a

end Aporia.FermatLittleTheorem
