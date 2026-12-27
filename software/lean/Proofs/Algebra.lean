/-
Laws whose two sides meet, so that no bounds are narrow enough: each is an algebraic identity with something that is not
negative. The statements are those of the catalogue.
-/
import Laws.BinaryEntropy
import Laws.CauchySchwarzInequality
import Laws.CournotDuopoly
import Laws.ElasticCollision
import Laws.FermatLittleTheorem40Digits
import Laws.InequalityOfMeans
import Laws.LogarithmTangent
import Laws.LogisticSlope
import Laws.LyapunovDampedOscillator
import Laws.MotzkinPolynomial
import Laws.ProjectileRange
import Laws.SamuelsonInequality
import Laws.SimpsonRule
import Laws.YoungInequality

namespace Aporia

theorem CauchySchwarzInequality.claim1 : CauchySchwarzInequality.Claim1 := by
  intro a _ b _ c _ d _
  show (a * c + b * d) ^ 2 ≤ (a ^ 2 + b ^ 2) * (c ^ 2 + d ^ 2)
  nlinarith [sq_nonneg (a * d - b * c)]


theorem CournotDuopoly.claim1 : CournotDuopoly.Claim1 := by
  intro q _
  show 1 - q * (3 - 1 - q) ≥ 0
  nlinarith [sq_nonneg (q - 1)]

/-- With `e = exp(-x)`: `4 e ≤ (1 + e)²`, because `(1 - e)²` is not negative. -/
theorem LogisticSlope.claim1 : LogisticSlope.Claim1 := by
  intro x _
  have he := Real.exp_pos (-x)
  have h : 0 < (1 + Real.exp (-x)) ^ 2 := by positivity
  show (1 + Real.exp (-x)) ^ 2 ≠ 0 ∧ Real.exp (-x) / (1 + Real.exp (-x)) ^ 2 ≤ 1 / 4
  refine ⟨h.ne', ?_⟩
  rw [div_le_div_iff₀ h (by norm_num)]
  nlinarith [sq_nonneg (1 - Real.exp (-x))]

theorem InequalityOfMeans.claim1 : InequalityOfMeans.Claim1 := by
  intro x hx y hy z hz
  show x ^ 3 + y ^ 3 + z ^ 3 - 3 * x * y * z ≥ 0
  have h : 0 ≤ x + y + z := by linarith [hx.1, hy.1, hz.1]
  nlinarith [mul_nonneg h (add_nonneg (add_nonneg (sq_nonneg (x - y)) (sq_nonneg (y - z))) (sq_nonneg (z - x)))]

/-- Motzkin's polynomial is no sum of squares, but its product with `(x² + y²)²` is one. -/
theorem MotzkinPolynomial.claim1 : MotzkinPolynomial.Claim1 := by
  intro x _ y _
  show x ^ 4 * y ^ 2 + x ^ 2 * y ^ 4 - 3 * x ^ 2 * y ^ 2 + 1 ≥ 0
  rcases eq_or_lt_of_le (show 0 ≤ x ^ 2 + y ^ 2 by positivity) with h | h
  · have hx : x ^ 2 = 0 := by nlinarith [sq_nonneg x, sq_nonneg y]
    have hx' : x = 0 := by simpa using hx
    rw [hx']
    norm_num
  · have e : (x ^ 4 * y ^ 2 + x ^ 2 * y ^ 4 - 3 * x ^ 2 * y ^ 2 + 1) * (x ^ 2 + y ^ 2) ^ 2 =
        (x * y) ^ 2 * (x ^ 2 + y ^ 2 + 1) * (x ^ 2 + y ^ 2 - 2) ^ 2 + (x ^ 2 - y ^ 2) ^ 2 := by ring
    have r : 0 ≤ (x * y) ^ 2 * (x ^ 2 + y ^ 2 + 1) * (x ^ 2 + y ^ 2 - 2) ^ 2 + (x ^ 2 - y ^ 2) ^ 2 := by positivity
    rw [← e] at r
    exact nonneg_of_mul_nonneg_left r (by positivity)

theorem SamuelsonInequality.claim1 : SamuelsonInequality.Claim1 := by
  intro x _ y _ z _
  show 2 * (((x - (x + y + z) / 3) ^ 2 + (y - (x + y + z) / 3) ^ 2 + (z - (x + y + z) / 3) ^ 2) / 3) -
    (z - (x + y + z) / 3) ^ 2 ≥ 0
  nlinarith [sq_nonneg (x - y)]


theorem YoungInequality.claim1 : YoungInequality.Claim1 := by
  intro a ha b hb
  refine ⟨hb.1, ?_⟩
  show a ^ 3 / 3 + b * Real.sqrt b / 1.5 - a * b ≥ 0
  have hs := Real.sqrt_nonneg b
  have e : b = Real.sqrt b ^ 2 := (Real.sq_sqrt hb.1).symm
  set s := Real.sqrt b
  have k : a ^ 3 / 3 + s ^ 2 * s / 1.5 - a * s ^ 2 = (a - s) ^ 2 * (a + 2 * s) / 3 := by ring
  rw [e, k]
  have := ha.1
  positivity


theorem ProjectileRange.claim1 : ProjectileRange.Claim1 := by
  intro speed _ angle _
  refine ⟨by norm_num, by norm_num, ?_⟩
  show speed ^ 2 * Real.sin (2 * angle) / 9.80665 ≤ speed ^ 2 / 9.80665
  have h := mul_le_mul_of_nonneg_left (Real.sin_le_one (2 * angle)) (sq_nonneg speed)
  rw [mul_one] at h
  exact div_le_div_of_nonneg_right h (by norm_num)

theorem ElasticCollision.claim1 : ElasticCollision.Claim1 := by
  intro m hm v hv
  have h : m + 1 ≠ 0 := by have := hm.1; intro e; linarith
  refine ⟨h, h, ?_⟩
  show |0.5 * m * ((m - 1) / (m + 1) * v) ^ 2 + 0.5 * 1 * (2 * m / (m + 1) * v) ^ 2 - 0.5 * m * v ^ 2| ≤
    0.5 * m * v ^ 2 * 0.000000000001
  have e : 0.5 * m * ((m - 1) / (m + 1) * v) ^ 2 + 0.5 * 1 * (2 * m / (m + 1) * v) ^ 2 - 0.5 * m * v ^ 2 = 0 := by
    field_simp
    ring
  rw [e, abs_zero]
  have := hm.1
  positivity

theorem BinaryEntropy.claim1 : BinaryEntropy.Claim1 := by
  intro p hp
  have h0 : 0 < p := by have := hp.1; norm_num at this; linarith
  have h1 : 0 < 1 - p := by have := hp.2; norm_num at this; linarith
  refine ⟨h0, h1, ?_⟩
  show -p * Real.logb 2 p - (1 - p) * Real.logb 2 (1 - p) ≤ 1
  have k := Real.binEntropy_le_log_two (p := p)
  have l : 0 < Real.log 2 := Real.log_pos (by norm_num)
  unfold Real.logb
  rw [Real.binEntropy_eq_negMulLog_add_negMulLog_one_sub, Real.negMulLog, Real.negMulLog] at k
  have e : -p * (Real.log p / Real.log 2) - (1 - p) * (Real.log (1 - p) / Real.log 2) =
      (-p * Real.log p + -(1 - p) * Real.log (1 - p)) / Real.log 2 := by ring
  rw [e, div_le_one l]
  exact k

theorem SimpsonRule.claim1 : SimpsonRule.Claim1 := by
  intro a _ b _ c _
  show |((-a + b - c) + 4 * 0 + (a + b + c)) / 3 - 2 * b / 3| ≤ 0.000000000001
  have e : ((-a + b - c) + 4 * 0 + (a + b + c)) / 3 - 2 * b / 3 = 0 := by ring
  rw [e, abs_zero]
  norm_num

theorem LyapunovDampedOscillator.claim1 : LyapunovDampedOscillator.Claim1 := by
  intro x _ v _
  show v * (-x - 0.3 * v) + x * v ≤ 0
  nlinarith [sq_nonneg v]

theorem LogarithmTangent.claim1 : LogarithmTangent.Claim1 := by
  intro x hx
  have h : 0 < 1 + x := by have := hx.1; norm_num at this; linarith
  refine ⟨h, ?_⟩
  show x - Real.log (1 + x) ≥ 0
  linarith [Real.log_le_sub_one_of_pos h]

/-- One step of repeated squaring: `a ^ n` modulo `m` from the binary digits of `n`, the highest first. -/
def powerModulo (a m : ℕ) : List Bool → ℕ → ℕ
  | [], r => r
  | b :: rest, r => powerModulo a m rest (if b then r * r % m * a % m else r * r % m)

theorem powerModulo_eq (a m : ℕ) (digits : List Bool) : ∀ (r e : ℕ), r % m = a ^ e % m →
    powerModulo a m digits r % m = a ^ (digits.foldl (fun n b => 2 * n + b.toNat) e) % m := by
  induction digits with
  | nil => intro r e h; exact h
  | cons b rest ih =>
    intro r e h
    simp only [powerModulo, List.foldl_cons]
    apply ih
    have q : r * r % m = a ^ (2 * e) % m := by
      rw [two_mul, pow_add, Nat.mul_mod, h, ← Nat.mul_mod]
    cases b with
    | false => simpa using q
    | true =>
      simp only [ite_true, Bool.toNat_true, pow_succ, Nat.mod_mod]
      rw [Nat.mul_mod, Nat.mod_mod, q, ← Nat.mul_mod]

/-- `10³⁹ + 2` in binary. -/
def digits : List Bool := (Nat.bits (10 ^ 39 + 2)).reverse

theorem FermatLittleTheorem40Digits.claim1 : FermatLittleTheorem40Digits.Claim1 := by
  intro a ha
  show |modularPower (a : ℝ) (10 ^ 39 + 3 - 1) (10 ^ 39 + 3) - 1| ≤ 0
  have e : (10 ^ 39 + 3 - 1 : ℝ) = ((10 ^ 39 + 2 : ℕ) : ℝ) := by norm_num
  have m : (10 ^ 39 + 3 : ℝ) = ((10 ^ 39 + 3 : ℕ) : ℝ) := by norm_num
  unfold modularPower
  rw [e, m, Nat.floor_natCast, Nat.floor_natCast, Nat.floor_natCast]
  have k : a ^ (10 ^ 39 + 2) % (10 ^ 39 + 3) = 1 := by
    have all : ∀ a ∈ Finset.Icc 2 60, powerModulo a (10 ^ 39 + 3) digits 1 % (10 ^ 39 + 3) = 1 := by decide +kernel
    have h := powerModulo_eq a (10 ^ 39 + 3) digits 1 0 (by simp)
    have d : digits.foldl (fun n b => 2 * n + b.toNat) 0 = 10 ^ 39 + 2 := by decide +kernel
    rw [d, all a (Finset.mem_Icc.2 ha)] at h
    exact h.symm
  rw [k]
  norm_num

end Aporia
