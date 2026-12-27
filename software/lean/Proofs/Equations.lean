/-
A differential equation: every function that starts at 1 and falls at the rate of its own value is `exp (-t)`, so the claim
about the solution is one about a number, which the checker decides (`Proofs/EulerBound.lean`, written by `aporia prove --lean`
from `Proofs/euler-bound.ap`).
-/
import Laws.EulerMethodError
import Proofs.EulerBound

namespace Aporia

theorem decay_at_one {f : ℝ → ℝ} (h0 : f 0 = 1)
    (h : ∀ t ∈ Set.Icc (0 : ℝ) 1, HasDerivWithinAt f (-f t) (Set.Icc 0 1) t) : f 1 = Real.exp (-1) := by
  have g : ∀ t ∈ Set.Icc (0 : ℝ) 1, HasDerivWithinAt (fun t => f t * Real.exp t) 0 (Set.Icc 0 1) t := by
    intro t ht
    have k := (h t ht).mul (Real.hasDerivAt_exp t).hasDerivWithinAt
    have e : -f t * Real.exp t + f t * Real.exp t = 0 := by ring
    rw [e] at k
    exact k
  have c := constant_of_derivWithin_zero (fun t ht => (g t ht).differentiableWithinAt)
    (fun t ht => (g t ⟨ht.1, ht.2.le⟩).derivWithin (uniqueDiffOn_Icc zero_lt_one t ⟨ht.1, ht.2.le⟩)) 1
    ⟨zero_le_one, le_rfl⟩
  simp only [h0, Real.exp_zero, mul_one] at c
  rw [Real.exp_neg]
  exact eq_inv_of_mul_eq_one_left c

theorem EulerMethodError.claim1 : EulerMethodError.Claim1 := by
  intro n hn
  have b := EulerBound.claim1 n hn
  refine ⟨b.1, ?_⟩
  intro euler exact start rates
  refine ⟨b.2.1, ?_⟩
  have e := decay_at_one start rates
  show |(fun x : ℝ => x - x / (n : ℝ))^[n] 1 - exact 1| ≤ 1 / (2 * (n : ℝ))
  rw [e]
  exact b.2.2

end Aporia
