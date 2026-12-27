/-
The global error of Euler's method: after n steps of the length 1/n, Euler's method for u' = -u misses e⁻¹ by at most 1/(2n)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EulerMethodError

/-- `error <= 1/(2*n)` -/
def Rule1 (n : ℕ) : Prop :=
  let euler : ℝ := 1
  let exact : ℝ := 1
  (∀ round < n,
    let euler : ℝ := (fun euler : ℝ =>
        let euler : ℝ := euler - euler / (n : ℝ)
        euler)^[round] euler
    (n : ℝ) ≠ 0) ∧
  let euler : ℝ := (fun euler : ℝ =>
      let euler : ℝ := euler - euler / (n : ℝ)
      euler)^[n] euler
  ∀ exactAt : ℝ → ℝ,
  exactAt 0 = exact →
  (∀ t' ∈ Set.Icc (0 : ℝ) 1,
    let exact : ℝ := exactAt t'
    HasDerivWithinAt exactAt (-exact) (Set.Icc 0 1) t') →
  let exact : ℝ := exactAt 1
  let error : ℝ := |euler - exact|
  2 * (n : ℝ) ≠ 0 ∧
  error ≤ 1 / (2 * (n : ℝ))

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 40, Rule1 n

end Aporia.EulerMethodError
