/-
Bounds of `exp`, `log`, `sin` and `cos`: Taylor's polynomial close to 0 with its remainder, and from there by
squaring and by doubling the angle.
-/
import Aporia.Interval

namespace Aporia
namespace Iv

/-! ### Small steps -/

/-- At least the absolute value of every number in the interval, in units. -/
def size (a : Iv) : ℤ := max (-a.lo) a.hi

theorem Has.size {a : Iv} {x : ℝ} (hx : a.Has x) : |x| * one ≤ a.size := by
  obtain ⟨h1, h2⟩ := hx
  unfold Iv.size
  push_cast
  rcases abs_cases x with ⟨e, _⟩ | ⟨e, _⟩ <;> rw [e]
  · exact h2.trans (le_max_right _ _)
  · refine le_trans ?_ (le_max_left _ _)
    linarith

/-- Room for a remainder of at most `r` units. -/
def widen (a : Iv) (r : ℤ) : Iv := ⟨a.lo - r, a.hi + r⟩

theorem Has.widen {a : Iv} {x y : ℝ} {r : ℤ} (hx : a.Has x) (h : |y - x| * one ≤ r) :
    (a.widen r).Has y := by
  obtain ⟨h1, h2⟩ := hx
  have hs := one_pos
  have k := abs_le.1 (le_refl |y - x|)
  have l1 : -|y - x| * one ≤ (y - x) * one := mul_le_mul_of_nonneg_right k.1 hs.le
  have l2 : (y - x) * one ≤ |y - x| * one := mul_le_mul_of_nonneg_right k.2 hs.le
  constructor <;> simp only [Iv.widen, Int.cast_sub, Int.cast_add] <;> nlinarith

/-- An interval divided by a whole number. -/
def divNat (a : Iv) (n : ℕ) : Iv := ⟨down a.lo n, up a.hi n⟩

theorem Has.divNat {a : Iv} {x : ℝ} (hx : a.Has x) {n : ℕ} (hn : 0 < n) : (a.divNat n).Has (x / n) := by
  have hn' : (0 : ℤ) < (n : ℤ) := by exact_mod_cast hn
  have hr : (0 : ℝ) < (n : ℝ) := by exact_mod_cast hn
  have h1 := down_le a.lo hn'
  have h2 := le_up a.hi hn'
  push_cast at h1 h2
  constructor
  · show ((down a.lo n : ℤ) : ℝ) ≤ _
    rw [div_mul_eq_mul_div, le_div_iff₀ hr]; exact h1.trans hx.1
  · show _ ≤ ((up a.hi n : ℤ) : ℝ)
    rw [div_mul_eq_mul_div, div_le_iff₀ hr]; exact hx.2.trans h2

/-- One end of an interval as an interval. -/
def at' (a : ℤ) : Iv := ⟨a, a⟩

theorem has_at (a : ℤ) : (at' a).Has ((a : ℝ) / one) := by
  have hs := one_pos
  constructor <;> simp only [at'] <;> rw [div_mul_cancel₀ _ hs.ne']

theorem has_unit : (at' one).Has 1 := by
  constructor <;> simp [at']

theorem has_zero : (at' 0).Has 0 := by
  constructor <;> simp [at']

/-- How often a number of units has to be halved to be below 2⁻⁶. -/
def halvings (a : ℤ) : ℕ := a.natAbs.log2 + 7 - 320

/-! ### The exponential function -/

/-- The first `n` terms of the series, and the next one. -/
def expSeries (x : Iv) : ℕ → Iv × Iv
  | 0 => (at' 0, at' one)
  | n + 1 =>
    let p := expSeries x n
    (p.1.add p.2).lit fun s => ((p.2.mul x).divNat (n + 1)).lit fun t => (s, t)

theorem has_expSeries {a : Iv} {x : ℝ} (hx : a.Has x) (n : ℕ) :
    (expSeries a n).1.Has (∑ m ∈ Finset.range n, x ^ m / (m.factorial : ℝ)) ∧
      (expSeries a n).2.Has (x ^ n / (n.factorial : ℝ)) := by
  induction n with
  | zero => simpa [expSeries] using ⟨has_zero, has_unit⟩
  | succ n ih =>
    simp only [expSeries, lit_eq]
    refine ⟨?_, ?_⟩
    · rw [Finset.sum_range_succ]
      exact ih.1.add ih.2
    · have h := (ih.2.mul hx).divNat (Nat.succ_pos n)
      have e : x ^ n / (n.factorial : ℝ) * x / ((n + 1 : ℕ) : ℝ) = x ^ (n + 1) / ((n + 1).factorial : ℝ) := by
        rw [Nat.factorial_succ, pow_succ, div_mul_eq_mul_div, div_div, Nat.cast_mul,
          mul_comm ((n + 1 : ℕ) : ℝ)]
      rw [← e]
      exact h

/-- `k` squarings. -/
def squares : ℕ → Iv → Iv
  | 0, a => a
  | k + 1, a => (a.mul a).lit (squares k)

theorem Has.squares {k : ℕ} : ∀ {a : Iv} {x : ℝ}, a.Has x → (a.squares k).Has (x ^ 2 ^ k) := by
  induction k with
  | zero => intro a x hx; simpa [Iv.squares] using hx
  | succ k ih =>
    intro a x hx
    simp only [Iv.squares, lit_eq]
    have h := ih (hx.mul hx)
    have e : (x * x) ^ 2 ^ k = x ^ 2 ^ (k + 1) := by
      rw [← sq, ← pow_mul, pow_succ, mul_comm]
    rwa [e] at h

/-- How many terms of a series are taken. -/
def terms : ℕ := 10

/-- Taylor's remainder is at most twice the first term that was left out. -/
theorem remainder_le {y : ℝ} (hy : 0 ≤ y) :
    y * ((terms.succ : ℝ) * ((terms.factorial : ℝ) * terms)⁻¹) ≤ 2 * (y / (terms.factorial : ℝ)) := by
  have hf : (0 : ℝ) < (terms.factorial : ℝ) := by exact_mod_cast terms.factorial_pos
  have h1 : ((terms.succ : ℕ) : ℝ) = 11 := by norm_num [terms]
  have h2 : ((terms : ℕ) : ℝ) = 10 := by norm_num [terms]
  rw [h1, h2]
  generalize (terms.factorial : ℝ) = f at hf ⊢
  have hz : 0 ≤ y / f := by positivity
  have e : y * (11 * (f * 10)⁻¹) = 11 / 10 * (y / f) := by field_simp
  rw [e]
  linarith

theorem abs_term (x : ℝ) : |x ^ terms / (terms.factorial : ℝ)| = |x| ^ terms / (terms.factorial : ℝ) := by
  rw [abs_div, abs_pow, Nat.abs_cast]

/-- `exp` of the number of `a` units. -/
def expAt (a : ℤ) : Option Iv :=
  let k := halvings a
  ((at' a).divNat (2 ^ k)).lit fun x =>
  let p := expSeries x terms
  if x.size ≤ one then (p.1.widen (2 * p.2.size)).lit fun b => some (b.squares k) else none

theorem has_expAt {a : ℤ} {b : Iv} (h : expAt a = some b) : b.Has (Real.exp ((a : ℝ) / one)) := by
  simp only [expAt, lit_eq] at h
  split at h
  · rename_i hc
    have h := Option.some.inj h
    subst h
    set k := halvings a
    have hs := one_pos
    have hx := (has_at a).divNat (show 0 < 2 ^ k by positivity)
    set x : ℝ := (a : ℝ) / one / ((2 ^ k : ℕ) : ℝ) with hxdef
    have hx1 : |x| ≤ 1 := by
      have h1 := hx.size
      have h2 : (((at' a).divNat (2 ^ k)).size : ℝ) ≤ one := by exact_mod_cast hc
      have h3 : |x| * one ≤ 1 * one := by linarith
      exact le_of_mul_le_mul_right h3 hs
    have hp := has_expSeries hx terms
    have hb := Real.exp_bound hx1 (show 0 < terms by decide)
    have hr := hp.2.size
    have hw : ((expSeries ((at' a).divNat (2 ^ k)) terms).1.widen
        (2 * (expSeries ((at' a).divNat (2 ^ k)) terms).2.size)).Has (Real.exp x) := by
      refine hp.1.widen ?_
      push_cast
      have e : |x| ^ terms * ((terms.succ : ℝ) / ((terms.factorial : ℝ) * terms)) ≤
          2 * |x ^ terms / (terms.factorial : ℝ)| := by
        rw [abs_term, div_eq_mul_inv ((terms.succ : ℕ) : ℝ)]
        exact remainder_le (pow_nonneg (abs_nonneg x) _)
      calc _ ≤ 2 * |x ^ terms / (terms.factorial : ℝ)| * one :=
            mul_le_mul_of_nonneg_right (hb.trans e) hs.le
        _ ≤ _ := by linarith
    have hq := hw.squares (k := k)
    have e : Real.exp x ^ 2 ^ k = Real.exp ((a : ℝ) / one) := by
      rw [← Real.exp_natCast_mul, hxdef]
      congr 1
      field_simp
    rwa [e] at hq
  · cases h

/-- `exp` rises, so its bounds are those at the ends. -/
def exp (a : Iv) : Option Iv :=
  match expAt a.lo, expAt a.hi with
  | some l, some h => some ⟨l.lo, h.hi⟩
  | _, _ => none

theorem Has.exp {a b : Iv} {x : ℝ} (hx : a.Has x) (h : a.exp = some b) : b.Has (Real.exp x) := by
  unfold Iv.exp at h
  split at h
  · rename_i l u hl hu
    cases h
    have hs := one_pos
    have k1 := (has_expAt hl).1
    have k2 := (has_expAt hu).2
    have m1 : Real.exp ((a.lo : ℝ) / one) ≤ Real.exp x :=
      Real.exp_le_exp.2 ((div_le_iff₀ hs).2 hx.1)
    have m2 : Real.exp x ≤ Real.exp ((a.hi : ℝ) / one) :=
      Real.exp_le_exp.2 ((le_div_iff₀ hs).2 hx.2)
    exact ⟨k1.trans (mul_le_mul_of_nonneg_right m1 hs.le),
      (mul_le_mul_of_nonneg_right m2 hs.le).trans k2⟩
  · cases h

/-! ### The logarithm -/

/-- Halley's iteration for `exp g = a`, which triples the digits at each step. Nothing depends on its being right: the result is checked. -/
def logStep (a : ℤ) : ℕ → ℤ → ℤ
  | 0, g => g
  | n + 1, g =>
    match expAt g with
    | some e => litInt (g + 2 * (a - e.lo) * one / (a + e.lo)) (logStep a n)
    | none => g

/-- About `log 2`, in units. -/
def log2Units : ℤ := 1480553391661173448385607439722553250922680800745876974795605978609098082859138712941075737848984

def logGuess (a : ℤ) : ℤ := logStep a 3 (((a.natAbs.log2 : ℤ) - 320) * log2Units + 747595462572318528838257597159343240110946582824828469481464562737776904023224192508036730427801)

/-- Room for what is rounded in the check. -/
def slack (a : ℤ) : ℤ := 1852673427797059126777135760139006525652319754650249024631321344126610074238976 + 1852673427797059126777135760139006525652319754650249024631321344126610074238976 * one / a

/-- The bounds are right because `exp` of them is on the right side. -/
def log (a : Iv) : Option Iv :=
  if 0 < a.lo then
    litInt (logGuess a.lo - slack a.lo) fun l => litInt (logGuess a.hi + slack a.hi) fun h =>
    match expAt l, expAt h with
    | some p, some q => if p.hi ≤ a.lo ∧ a.hi ≤ q.lo then some ⟨l, h⟩ else none
    | _, _ => none
  else none

theorem Has.log {a b : Iv} {x : ℝ} (hx : a.Has x) (h : a.log = some b) : 0 < x ∧ b.Has (Real.log x) := by
  unfold Iv.log at h
  split at h
  · rename_i hp
    have hs := one_pos
    have hpos : 0 < x := (hx.invPos hp).1
    simp only [litInt_eq] at h
    split at h
    · rename_i p q hl hh
      split at h
      · rename_i hc
        cases h
        have k1 := (has_expAt hl).2
        have k2 := (has_expAt hh).1
        have c1 : (p.hi : ℝ) ≤ a.lo := by exact_mod_cast hc.1
        have c2 : (a.hi : ℝ) ≤ q.lo := by exact_mod_cast hc.2
        refine ⟨hpos, ?_, ?_⟩
        · have : Real.exp (((logGuess a.lo - slack a.lo : ℤ) : ℝ) / one) ≤ x :=
            le_of_mul_le_mul_right (k1.trans (c1.trans hx.1)) hs
          exact (div_le_iff₀ hs).1 ((Real.le_log_iff_exp_le hpos).2 this)
        · have : x ≤ Real.exp (((logGuess a.hi + slack a.hi : ℤ) : ℝ) / one) :=
            le_of_mul_le_mul_right (hx.2.trans (c2.trans k2)) hs
          exact (le_div_iff₀ hs).1 ((Real.log_le_iff_le_exp hpos).2 this)
      · cases h
    · cases h
  · cases h

/-! ### Sine and cosine -/

/-- The first `n` terms of the series of `exp (x * I)` and the next one, each as a real and an imaginary part. -/
def cisSeries (x : Iv) : ℕ → (Iv × Iv) × (Iv × Iv)
  | 0 => ((at' 0, at' 0), (at' one, at' 0))
  | n + 1 =>
    let p := cisSeries x n
    (p.1.1.add p.2.1).lit fun a => (p.1.2.add p.2.2).lit fun b =>
      ((p.2.2.mul x).neg.divNat (n + 1)).lit fun c => ((p.2.1.mul x).divNat (n + 1)).lit fun d => ((a, b), (c, d))

/-- Both parts of a complex number. -/
def HasC (p : Iv × Iv) (z : ℂ) : Prop := p.1.Has z.re ∧ p.2.Has z.im

theorem has_cisSeries {a : Iv} {x : ℝ} (hx : a.Has x) (n : ℕ) :
    HasC (cisSeries a n).1 (∑ m ∈ Finset.range n, (x * Complex.I) ^ m / (m.factorial : ℂ)) ∧
      HasC (cisSeries a n).2 ((x * Complex.I) ^ n / (n.factorial : ℂ)) := by
  induction n with
  | zero => simpa [cisSeries, HasC] using ⟨has_zero, has_unit, has_zero⟩
  | succ n ih =>
    simp only [cisSeries, lit_eq]
    refine ⟨?_, ?_⟩
    · rw [Finset.sum_range_succ]
      exact ⟨by rw [Complex.add_re]; exact ih.1.1.add ih.2.1,
        by rw [Complex.add_im]; exact ih.1.2.add ih.2.2⟩
    · set t : ℂ := (x * Complex.I) ^ n / (n.factorial : ℂ) with ht
      have h3 : (x * Complex.I) ^ (n + 1) / ((n + 1).factorial : ℂ) =
          t * (x * Complex.I) / (((n + 1 : ℕ) : ℝ) : ℂ) := by
        rw [ht, Nat.factorial_succ, pow_succ, div_mul_eq_mul_div, div_div, Nat.cast_mul,
          mul_comm ((n + 1 : ℕ) : ℂ), Complex.ofReal_natCast]
      rw [h3]
      have re : (t * (x * Complex.I) / (((n + 1 : ℕ) : ℝ) : ℂ)).re = -(t.im * x) / ((n + 1 : ℕ) : ℝ) := by
        rw [Complex.div_ofReal_re]; congr 1; simp
      have im : (t * (x * Complex.I) / (((n + 1 : ℕ) : ℝ) : ℂ)).im = t.re * x / ((n + 1 : ℕ) : ℝ) := by
        rw [Complex.div_ofReal_im]; congr 1; simp
      refine ⟨?_, ?_⟩
      · rw [re]; exact (ih.2.2.mul hx).neg.divNat (Nat.succ_pos n)
      · rw [im]; exact (ih.2.1.mul hx).divNat (Nat.succ_pos n)

/-- `k` times twice the angle. -/
def doubles : ℕ → Iv × Iv → Iv × Iv
  | 0, p => p
  | k + 1, p =>
    ((p.1.mul p.1).sub (p.2.mul p.2)).lit fun c => ((p.1.mul p.2).add (p.1.mul p.2)).lit fun s => doubles k (c, s)

theorem has_doubles {k : ℕ} : ∀ {p : Iv × Iv} {x : ℝ}, p.1.Has (Real.cos x) → p.2.Has (Real.sin x) →
    (doubles k p).1.Has (Real.cos (2 ^ k * x)) ∧ (doubles k p).2.Has (Real.sin (2 ^ k * x)) := by
  induction k with
  | zero => intro p x hc hs; simpa [doubles] using ⟨hc, hs⟩
  | succ k ih =>
    intro p x hc hs
    have e : (2 : ℝ) ^ (k + 1) * x = 2 ^ k * (2 * x) := by ring
    rw [e]
    simp only [doubles, lit_eq]
    refine ih ?_ ?_
    · rw [Real.cos_two_mul', sq, sq]
      exact (hc.mul hc).sub (hs.mul hs)
    · rw [Real.sin_two_mul, show 2 * Real.sin x * Real.cos x =
        Real.cos x * Real.sin x + Real.cos x * Real.sin x by ring]
      exact (hc.mul hs).add (hc.mul hs)

/-- Cosine and sine of the number of `a` units. -/
def cisAt (a : ℤ) : Option (Iv × Iv) :=
  let k := halvings a
  ((at' a).divNat (2 ^ k)).lit fun x =>
  let p := cisSeries x terms
  litInt (2 * (p.2.1.size + p.2.2.size)) fun r =>
  if x.size ≤ one then some (doubles k (p.1.1.widen r, p.1.2.widen r)) else none

theorem has_cisAt {a : ℤ} {b : Iv × Iv} (h : cisAt a = some b) :
    b.1.Has (Real.cos ((a : ℝ) / one)) ∧ b.2.Has (Real.sin ((a : ℝ) / one)) := by
  simp only [cisAt, lit_eq, litInt_eq] at h
  split at h
  · rename_i hc
    have h := Option.some.inj h
    subst h
    set k := halvings a
    have hs := one_pos
    have hx := (has_at a).divNat (show 0 < 2 ^ k by positivity)
    set x : ℝ := (a : ℝ) / one / ((2 ^ k : ℕ) : ℝ) with hxdef
    have hx1 : ‖(x * Complex.I : ℂ)‖ ≤ 1 := by
      have h1 := hx.size
      have h2 : (((at' a).divNat (2 ^ k)).size : ℝ) ≤ one := by exact_mod_cast hc
      have h3 : |x| * one ≤ 1 * one := by linarith
      simpa using le_of_mul_le_mul_right h3 hs
    have hp := has_cisSeries hx terms
    set p := cisSeries ((at' a).divNat (2 ^ k)) terms
    have hb := Complex.exp_bound hx1 (show 0 < terms by decide)
    set t : ℂ := (x * Complex.I) ^ terms / (terms.factorial : ℂ) with ht
    have hn : ‖t‖ * one ≤ ((p.2.1.size + p.2.2.size : ℤ) : ℝ) := by
      push_cast
      have := mul_le_mul_of_nonneg_right (Complex.norm_le_abs_re_add_abs_im t) hs.le
      linarith [hp.2.1.size, hp.2.2.size]
    have e : ‖(x * Complex.I : ℂ)‖ ^ terms * ((terms.succ : ℝ) * ((terms.factorial : ℝ) * terms)⁻¹) ≤ 2 * ‖t‖ := by
      rw [ht, norm_div, norm_pow, Complex.norm_natCast]
      exact remainder_le (pow_nonneg (norm_nonneg _) _)
    have hz : ‖Complex.exp (x * Complex.I) - ∑ m ∈ Finset.range terms, (x * Complex.I) ^ m / (m.factorial : ℂ)‖ * one
        ≤ ((2 * (p.2.1.size + p.2.2.size) : ℤ) : ℝ) := by
      have := mul_le_mul_of_nonneg_right (hb.trans e) hs.le
      push_cast at hn ⊢
      linarith
    have wide : (p.1.1.widen (2 * (p.2.1.size + p.2.2.size))).Has (Real.cos x) ∧
        (p.1.2.widen (2 * (p.2.1.size + p.2.2.size))).Has (Real.sin x) := by
      constructor
      · refine hp.1.1.widen (le_trans (mul_le_mul_of_nonneg_right ?_ hs.le) hz)
        rw [← Complex.exp_ofReal_mul_I_re x, ← Complex.sub_re]
        exact Complex.abs_re_le_norm _
      · refine hp.1.2.widen (le_trans (mul_le_mul_of_nonneg_right ?_ hs.le) hz)
        rw [← Complex.exp_ofReal_mul_I_im x, ← Complex.sub_im]
        exact Complex.abs_im_le_norm _
    have hd := has_doubles (k := k) (p := (_, _)) wide.1 wide.2
    have e2 : (2 : ℝ) ^ k * x = (a : ℝ) / one := by
      rw [hxdef]; push_cast; field_simp
    rwa [e2] at hd
  · cases h

/-- Both change by at most as much as the angle. -/
theorem sin_near (x y : ℝ) : |Real.sin x - Real.sin y| ≤ |x - y| := by
  have h := Real.lipschitzWith_sin.dist_le_mul x y
  simpa [Real.dist_eq] using h

theorem cos_near (x y : ℝ) : |Real.cos x - Real.cos y| ≤ |x - y| := by
  have h := Real.lipschitzWith_cos.dist_le_mul x y
  simpa [Real.dist_eq] using h

def middle (a : Iv) : ℤ := (a.lo + a.hi) / 2

/-- How far the ends are from the middle. -/
def radius (a : Iv) : ℤ := max (a.hi - a.middle) (a.middle - a.lo)

theorem Has.radius {a : Iv} {x : ℝ} (hx : a.Has x) : |x - (a.middle : ℝ) / one| * one ≤ a.radius := by
  have hs := one_pos
  have e : |x - (a.middle : ℝ) / one| * one = |x * one - a.middle| := by
    rw [← abs_of_pos hs, ← abs_mul, abs_of_pos hs, sub_mul, div_mul_cancel₀ _ hs.ne']
  rw [e, abs_le]
  unfold Iv.radius
  push_cast
  constructor
  · have := le_max_right ((a.hi : ℝ) - a.middle) (a.middle - a.lo)
    linarith [hx.1]
  · have := le_max_left ((a.hi : ℝ) - a.middle) (a.middle - a.lo)
    linarith [hx.2]

def unitDisc : Iv := ⟨-one, one⟩

theorem has_unitDisc {x : ℝ} (h : |x| ≤ 1) : unitDisc.Has x := by
  have hs := one_pos
  have := abs_le.1 h
  constructor <;> simp only [unitDisc, Int.cast_neg] <;> nlinarith

/-- Cosine and sine on an interval, from its middle. -/
def cis (a : Iv) : Option (Iv × Iv) :=
  match litInt a.middle cisAt with
  | some p => some ((p.1.widen a.radius).meet unitDisc, (p.2.widen a.radius).meet unitDisc)
  | none => none

theorem Has.cis {a : Iv} {b : Iv × Iv} {x : ℝ} (hx : a.Has x) (h : a.cis = some b) :
    b.1.Has (Real.cos x) ∧ b.2.Has (Real.sin x) := by
  simp only [Iv.cis, litInt_eq] at h
  split at h
  · rename_i p hp
    cases h
    have hs := one_pos
    have k := has_cisAt hp
    have r := hx.radius
    exact ⟨(k.1.widen ((mul_le_mul_of_nonneg_right (cos_near _ _) hs.le).trans r)).meet
        (has_unitDisc (Real.abs_cos_le_one x)),
      (k.2.widen ((mul_le_mul_of_nonneg_right (sin_near _ _) hs.le).trans r)).meet
        (has_unitDisc (Real.abs_sin_le_one x))⟩
  · cases h

/-! ### The number π -/

def pi : Iv := ⟨down (314159265358979323846 * one) 100000000000000000000, up (314159265358979323847 * one) 100000000000000000000⟩

theorem has_pi : pi.Has Real.pi := by
  have hs := one_pos
  have h1 := down_le (314159265358979323846 * one) (show (0 : ℤ) < 100000000000000000000 by norm_num)
  have h2 := le_up (314159265358979323847 * one) (show (0 : ℤ) < 100000000000000000000 by norm_num)
  have p1 := Real.pi_gt_d20
  have p2 := Real.pi_lt_d20
  have q1 := mul_lt_mul_of_pos_right p1 hs
  have q2 := mul_lt_mul_of_pos_right p2 hs
  push_cast at h1 h2
  norm_num at q1 q2
  constructor
  · show ((down (314159265358979323846 * one) 100000000000000000000 : ℤ) : ℝ) ≤ _
    linarith
  · show _ ≤ ((up (314159265358979323847 * one) 100000000000000000000 : ℤ) : ℝ)
    linarith

end Iv
end Aporia
