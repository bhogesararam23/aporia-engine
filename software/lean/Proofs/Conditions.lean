/-
Laws with a condition between their inputs, or without an end to a range. The checker of this project decides boxes, and
these are about more than a box, so each has a proof by hand.
-/
import Laws.ChebyshevSumInequality
import Laws.FermatLastTheoremCubes
import Laws.HarmonicMean
import Laws.HeronFormula
import Laws.IrrationalityOfRootTwo
import Laws.NesbittInequality
import Laws.SchurInequality
import Mathlib.NumberTheory.FLT.Three

namespace Aporia

/-- Half the circumference and what it is longer than each side by: four numbers that are not negative. -/
theorem HeronFormula.claim1 : HeronFormula.Claim1 := by
  intro a ha b hb c hc h1 h2 h3
  show (a + b + c) / 2 * ((a + b + c) / 2 - a) * ((a + b + c) / 2 - b) * ((a + b + c) / 2 - c) ≥ 0
  have ha' : 0 < a := ha
  have hb' : 0 < b := hb
  have hc' : 0 < c := hc
  have s0 : 0 ≤ (a + b + c) / 2 := by linarith
  have s1 : 0 ≤ (a + b + c) / 2 - a := by linarith
  have s2 : 0 ≤ (a + b + c) / 2 - b := by linarith
  have s3 : 0 ≤ (a + b + c) / 2 - c := by linarith
  exact mul_nonneg (mul_nonneg (mul_nonneg s0 s1) s2) s3

/-- `(2xy)² ≤ xy (x + y)²`, because `xy (x - y)²` is not negative. -/
theorem HarmonicMean.claim1 : HarmonicMean.Claim1 := by
  intro x hx y hy
  have hx' : 0 < x := hx
  have hy' : 0 < y := hy
  have h : 0 < 1 / x + 1 / y := by positivity
  have p : 0 < x * y := mul_pos hx' hy'
  have q : 0 < x + y := add_pos hx' hy'
  refine ⟨hx'.ne', hy'.ne', h.ne', p.le, ?_⟩
  show 2 / (1 / x + 1 / y) ≤ Real.sqrt (x * y)
  have e : 2 / (1 / x + 1 / y) = 2 * (x * y) / (x + y) := by
    rw [div_add_div _ _ hx'.ne' hy'.ne', div_div_eq_mul_div]
    congr 1
    ring
  rw [e]
  apply Real.le_sqrt_of_sq_le
  rw [div_pow, div_le_iff₀ (pow_pos q 2)]
  nlinarith [mul_nonneg p.le (sq_nonneg (x - y))]

theorem ChebyshevSumInequality.claim1 : ChebyshevSumInequality.Claim1 := by
  intro x _ y _ u _ v _ h1 h2
  show (x * u + y * v) / 2 ≥ (x + y) / 2 * (u + v) / 2
  nlinarith [mul_nonneg (sub_nonneg.2 h1) (sub_nonneg.2 h2)]

theorem NesbittInequality.claim1 : NesbittInequality.Claim1 := by
  intro a ha b hb c hc _ _
  have ha' : 0 < a := ha
  have hb' : 0 < b := hb
  have hc' : 0 < c := hc
  have p : 0 < b + c := add_pos hb' hc'
  have q : 0 < a + c := add_pos ha' hc'
  have r : 0 < a + b := add_pos ha' hb'
  refine ⟨p.ne', q.ne', r.ne', ?_⟩
  show a / (b + c) + b / (a + c) + c / (a + b) ≥ 3 / 2
  rw [ge_iff_le, div_add_div _ _ p.ne' q.ne', div_add_div _ _ (mul_pos p q).ne' r.ne',
    div_le_div_iff₀ (by norm_num) (mul_pos (mul_pos p q) r)]
  nlinarith [mul_nonneg r.le (sq_nonneg (a - b)), mul_nonneg p.le (sq_nonneg (b - c)),
    mul_nonneg q.le (sq_nonneg (a - c))]

theorem SchurInequality.claim1 : SchurInequality.Claim1 := by
  intro a ha b hb c hc h1 h2
  have ha' : 0 ≤ a := ha
  have hc' : 0 ≤ c := hc
  have k : 0 ≤ a + b - c := by linarith
  have m : 0 ≤ a - c := by linarith
  have n : 0 ≤ b - c := by linarith
  show a * (a - b) * (a - c) + b * (b - a) * (b - c) + c * (c - a) * (c - b) ≥ 0
  nlinarith [mul_nonneg (sq_nonneg (a - b)) k, mul_nonneg (mul_nonneg hc' m) n]

/-- For all whole numbers from 1 on, and not only for those of the catalogue. -/
theorem no_fraction_is_root_two (n m : ℕ) (hm : 1 ≤ m) : (n : ℝ) ^ 2 ≠ 2 * (m : ℝ) ^ 2 := by
  intro h
  have hm' : (0 : ℝ) < m := by exact_mod_cast hm
  have s : (Real.sqrt 2 * m) ^ 2 = (n : ℝ) ^ 2 := by
    rw [mul_pow, Real.sq_sqrt (by norm_num), h]
  have e : Real.sqrt 2 * m = n := by
    have h1 : 0 ≤ Real.sqrt 2 * m := by positivity
    have h2 : (0 : ℝ) ≤ n := by positivity
    calc Real.sqrt 2 * m = Real.sqrt ((Real.sqrt 2 * m) ^ 2) := (Real.sqrt_sq h1).symm
      _ = Real.sqrt ((n : ℝ) ^ 2) := by rw [s]
      _ = n := Real.sqrt_sq h2
  refine irrational_sqrt_two ⟨(n : ℚ) / m, ?_⟩
  push_cast
  rw [div_eq_iff hm'.ne', e]

theorem IrrationalityOfRootTwo.claim1 : IrrationalityOfRootTwo.Claim1 := by
  intro n _ m hm
  exact lt_or_gt_of_ne (no_fraction_is_root_two n m hm.1)

/-- Mathlib has the theorem for the exponent 3, by the way of Euler and Gauss. -/
theorem FermatLastTheoremCubes.claim1 : FermatLastTheoremCubes.Claim1 := by
  intro a ha b hb c hc
  have h : a ^ 3 + b ^ 3 ≠ c ^ 3 := fermatLastTheoremThree a b c
    (Nat.one_le_iff_ne_zero.1 ha.1) (Nat.one_le_iff_ne_zero.1 hb.1) (Nat.one_le_iff_ne_zero.1 hc.1)
  have h' : (a : ℝ) ^ 3 + (b : ℝ) ^ 3 ≠ (c : ℝ) ^ 3 := by exact_mod_cast h
  exact lt_or_gt_of_ne h'

end Aporia
