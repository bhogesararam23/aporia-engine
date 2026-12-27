/-
Laws about sums, by induction over the number of rounds. The statements are those of the catalogue.
-/
import Laws.BernoulliInequality
import Laws.CassiniIdentity
import Laws.FermatLittleTheorem
import Laws.GaussSum
import Laws.GeometricSeries
import Laws.LargestExactWholeNumber
import Laws.LogisticGrowth
import Laws.NewtonRaphsonSquareRoot
import Laws.NicomachusTheorem

namespace Aporia

/-- What is true at the start and stays true in each round is true after any number of rounds. -/
theorem iterate_invariant {α : Type*} {g : α → α} {J : ℕ → α → Prop} {a : α} (h0 : J 0 a)
    (h : ∀ n b, J n b → J (n + 1) (g b)) (n : ℕ) : J n (g^[n] a) := by
  induction n with
  | zero => exact h0
  | succ n ih => rw [Function.iterate_succ_apply']; exact h n _ ih

theorem GaussSum.claim1 : GaussSum.Claim1 := by
  intro n _
  have key := iterate_invariant (g := fun s : ℝ × ℝ => (s.1 + 1, s.2 + (s.1 + 1)))
    (J := fun n s => s.1 = (n : ℝ) ∧ s.2 = (n : ℝ) * ((n : ℝ) + 1) / 2) (a := (0, 0)) (by simp)
    (by rintro m s ⟨h1, h2⟩; refine ⟨?_, ?_⟩ <;> simp only [h1, h2] <;> push_cast <;> ring) n
  show |((fun s : ℝ × ℝ => (s.1 + 1, s.2 + (s.1 + 1)))^[n] (0, 0)).2 - (n : ℝ) * ((n : ℝ) + 1) / 2| ≤ 0
  rw [key.2, sub_self, abs_zero]

theorem NicomachusTheorem.claim1 : NicomachusTheorem.Claim1 := by
  intro n _
  have key := iterate_invariant (g := fun s : ℝ × ℝ => (s.1 + 1, s.2 + (s.1 + 1) * (s.1 + 1) * (s.1 + 1)))
    (J := fun n s => s.1 = (n : ℝ) ∧ s.2 = ((n : ℝ) * ((n : ℝ) + 1) / 2) * ((n : ℝ) * ((n : ℝ) + 1) / 2))
    (a := (0, 0)) (by simp)
    (by rintro m s ⟨h1, h2⟩; refine ⟨?_, ?_⟩ <;> simp only [h1, h2] <;> push_cast <;> ring) n
  show |((fun s : ℝ × ℝ => (s.1 + 1, s.2 + (s.1 + 1) * (s.1 + 1) * (s.1 + 1)))^[n] (0, 0)).2 -
    ((n : ℝ) * ((n : ℝ) + 1) / 2) * ((n : ℝ) * ((n : ℝ) + 1) / 2)| ≤ 0
  rw [key.2, sub_self, abs_zero]

theorem GeometricSeries.claim1 : GeometricSeries.Claim1 := by
  intro r _ n _
  have key := iterate_invariant (g := fun s : ℝ × ℝ => (s.1 + s.2, s.2 * r))
    (J := fun _ s => s.1 * (1 - r) - (1 - s.2) = 0) (a := (0, 1)) (by simp)
    (by intro m s h; simp only; linear_combination h) n
  show |((fun s : ℝ × ℝ => (s.1 + s.2, s.2 * r))^[n] (0, 1)).1 * (1 - r) -
    (1 - ((fun s : ℝ × ℝ => (s.1 + s.2, s.2 * r))^[n] (0, 1)).2)| ≤ 0.000000000001
  rw [key, abs_zero]
  norm_num

theorem CassiniIdentity.claim1 : CassiniIdentity.Claim1 := by
  intro n _
  have key := iterate_invariant (g := fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))
    (J := fun _ s => s.2.1 * s.2.1 - s.2.1 * s.1 - s.1 * s.1 - s.2.2 = 0) (a := (0, 1, 1)) (by simp)
    (by intro m s h; simp only; linear_combination -h) n
  show |((fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))^[n] (0, 1, 1)).2.1 *
      ((fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))^[n] (0, 1, 1)).2.1 -
      ((fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))^[n] (0, 1, 1)).2.1 *
        ((fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))^[n] (0, 1, 1)).1 -
      ((fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))^[n] (0, 1, 1)).1 *
        ((fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))^[n] (0, 1, 1)).1 -
      ((fun s : ℝ × ℝ × ℝ => (s.2.1, s.1 + s.2.1, -s.2.2))^[n] (0, 1, 1)).2.2| ≤ 0
  rw [key, abs_zero]

theorem BernoulliInequality.claim1 : BernoulliInequality.Claim1 := by
  intro x hx n _
  have key := iterate_invariant (g := fun p : ℝ => p * (1 + x)) (J := fun n p => p = (1 + x) ^ n) (a := 1)
    (by simp) (by intro m p h; simp only [h, pow_succ]) n
  show 1 + (n : ℝ) * x ≤ (fun p : ℝ => p * (1 + x))^[n] 1
  rw [key]
  exact one_add_mul_le_pow (by linarith [hx.1]) n

/-- In the real numbers there is no largest one: the loop's result makes no difference. -/
theorem LargestExactWholeNumber.claim1 : LargestExactWholeNumber.Claim1 := by
  intro n _
  show (fun x : ℝ => x + x)^[n] 1 + 1 - (fun x : ℝ => x + x)^[n] 1 ≥ 1
  rw [add_sub_cancel_left]

theorem LogisticGrowth.claim1 : LogisticGrowth.Claim1 := by
  intro start hs rate hr
  have key := iterate_invariant (g := fun n : ℝ => n + rate * n * (1 - n)) (J := fun _ n => 0 ≤ n ∧ n ≤ 1) (a := start)
    ⟨by have := hs.1; norm_num at this; linarith, hs.2⟩
    (by
      rintro m n ⟨h0, h1⟩
      have p : 0 ≤ n * (1 - n) := mul_nonneg h0 (by linarith)
      have q : rate * (n * (1 - n)) ≤ 0.5 * (n * (1 - n)) := mul_le_mul_of_nonneg_right hr.2 p
      have r : 0 ≤ rate * (n * (1 - n)) := mul_nonneg hr.1 p
      constructor
      · simp only; nlinarith
      · simp only; norm_num at q; nlinarith [sq_nonneg (1 - n)]) 5
  exact key.2

/-- One step of Heron's iteration halves the distance to √2 at least, and from the second step on squares it. -/
theorem heron {x d : ℝ} (hx : 1 ≤ x) (hd : |x - √2| ≤ d) (h : d ≤ 2) :
    1 ≤ 0.5 * (x + 2 / x) ∧ |0.5 * (x + 2 / x) - √2| ≤ d ^ 2 / 2 := by
  have s : √2 * √2 = 2 := Real.mul_self_sqrt (by norm_num)
  have p : 0 < √2 := Real.sqrt_pos.2 (by norm_num)
  have s1 : 1 ≤ √2 := by nlinarith
  have x0 : 0 < x := by linarith
  have e : 0.5 * (x + 2 / x) - √2 = (x - √2) ^ 2 / (2 * x) := by
    field_simp
    nlinarith
  have q : (x - √2) ^ 2 ≤ d ^ 2 := by
    rw [← sq_abs (x - √2)]
    exact pow_le_pow_left₀ (abs_nonneg _) hd 2
  have b : 0 ≤ (x - √2) ^ 2 / (2 * x) := by positivity
  have c : (x - √2) ^ 2 / (2 * x) ≤ d ^ 2 / 2 := by
    rw [div_le_div_iff₀ (by positivity) (by norm_num)]
    nlinarith [sq_nonneg (x - √2), sq_nonneg d]
  constructor
  · linarith
  · rw [e, abs_of_nonneg b]; exact c

theorem NewtonRaphsonSquareRoot.claim1 : NewtonRaphsonSquareRoot.Claim1 := by
  intro start hs
  have s : √2 * √2 = 2 := Real.mul_self_sqrt (by norm_num)
  have p : 0 < √2 := Real.sqrt_pos.2 (by norm_num)
  have l : 1.41 ≤ √2 := by norm_num; nlinarith
  have u : √2 ≤ 1.42 := by norm_num; nlinarith
  have h0 : |start - √2| ≤ 1.6 := by
    rw [abs_le]; norm_num at l u ⊢; constructor <;> linarith [hs.1, hs.2]
  have s1 := heron hs.1 h0 (by norm_num)
  have d1 : |0.5 * (start + 2 / start) - √2| ≤ 0.8 := by
    have e : 0.5 * (start + 2 / start) - √2 = (start - √2) ^ 2 / (2 * start) := by
      have : 0 < start := by linarith [hs.1]
      field_simp
      nlinarith
    rw [e, abs_of_nonneg (by have := hs.1; positivity)]
    rw [div_le_iff₀ (by linarith [hs.1])]
    norm_num at l u ⊢
    nlinarith [hs.1, hs.2, mul_nonneg (sub_nonneg.2 hs.1) (sub_nonneg.2 hs.2)]
  have s2 := heron s1.1 d1 (by norm_num)
  have s3 := heron s2.1 s2.2 (by norm_num)
  have s4 := heron s3.1 s3.2 (by norm_num)
  have s5 := heron s4.1 s4.2 (by norm_num)
  have s6 := heron s5.1 s5.2 (by norm_num)
  refine ⟨?_, ?_⟩
  · intro round hr
    have pos : ∀ n : ℕ, 1 ≤ (fun x : ℝ => 0.5 * (x + 2 / x))^[n] start ∧
        |(fun x : ℝ => 0.5 * (x + 2 / x))^[n] start - √2| ≤ 2 := by
      intro n
      induction n with
      | zero => exact ⟨hs.1, h0.trans (by norm_num)⟩
      | succ n ih =>
        rw [Function.iterate_succ_apply']
        have k := heron ih.1 ih.2 le_rfl
        exact ⟨k.1, k.2.trans (by norm_num)⟩
    have := (pos round).1
    show (fun x : ℝ => 0.5 * (x + 2 / x))^[round] start ≠ 0
    linarith
  · show |0.5 * (0.5 * (0.5 * (0.5 * (0.5 * (0.5 * (start + 2 / start) + 2 / (0.5 * (start + 2 / start))) + 2 / _) + 2 / _) + 2 / _) + 2 / _) - √2| ≤ _
    refine s6.2.trans ?_
    norm_num

/-- The remainder of whole numbers is the one that is known for them. -/
theorem remainder_nat (x : ℕ) {p : ℕ} (hp : 0 < p) : remainder (x : ℝ) (p : ℝ) = ((x % p : ℕ) : ℝ) := by
  have h : (0 : ℝ) < p := by exact_mod_cast hp
  have f : ⌊(x : ℝ) / (p : ℝ)⌋ = ((x / p : ℕ) : ℤ) := by
    rw [Int.floor_eq_iff]
    constructor
    · rw [Int.cast_natCast]; exact Nat.cast_div_le
    · rw [Int.cast_natCast, div_lt_iff₀ h]
      have := Nat.lt_mul_div_succ x hp
      have k : (x : ℝ) < (p : ℝ) * ((x / p : ℕ) + 1) := by exact_mod_cast this
      linarith
  have k : ((x % p : ℕ) : ℝ) + (p : ℝ) * ((x / p : ℕ) : ℝ) = x := by exact_mod_cast Nat.mod_add_div x p
  unfold remainder
  rw [abs_of_pos h, f, Int.cast_natCast]
  linarith

/-- For all primes, though the claim names nine of them. -/
theorem fermat_little {p : ℕ} (prime : p.Prime) (a : ℕ) : FermatLittleTheorem.Rule1 p a := by
  haveI := Fact.mk prime
  have hp : (p : ℝ) ≠ 0 := by exact_mod_cast prime.ne_zero
  have key := iterate_invariant (g := fun q : ℝ => remainder (q * (a : ℝ)) (p : ℝ))
    (J := fun n q => q = ((a ^ n % p : ℕ) : ℝ)) (a := 1)
    (by simp [Nat.mod_eq_of_lt prime.one_lt])
    (by
      intro m q h
      simp only [h]
      rw [← Nat.cast_mul, remainder_nat _ prime.pos, pow_succ, Nat.mul_mod, Nat.mod_mod, ← Nat.mul_mod]) p
  refine ⟨fun _ _ => hp, hp, ?_⟩
  show |(fun q : ℝ => remainder (q * (a : ℝ)) (p : ℝ))^[p] 1 - remainder (a : ℝ) (p : ℝ)| ≤ 0
  have e : a ^ p % p = a % p := by
    have := (ZMod.natCast_eq_natCast_iff' (a ^ p) a p).1 (by push_cast; exact ZMod.pow_card _)
    exact this
  rw [key, remainder_nat a prime.pos, e, sub_self, abs_zero]

theorem FermatLittleTheorem.claim1 : FermatLittleTheorem.Claim1 := by
  intro p hp a _
  refine fermat_little ?_ a
  simp only [Set.mem_insert_iff, Set.mem_singleton_iff] at hp
  rcases hp with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> norm_num

end Aporia
