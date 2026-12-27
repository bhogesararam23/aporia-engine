/-
Bounds of real numbers, as whole numbers of units of 2⁻³²⁰.

Everything that is calculated here is calculated by Lean's kernel, on integers. The theorems say that a
bound that comes out holds for the real number.
-/
import Mathlib

namespace Aporia

/-- The number of units in 1: 2³²⁰. -/
def one : ℤ := 2135987035920910082395021706169552114602704522356652769947041607822219725780640550022962086936576

theorem one_pos : (0 : ℝ) < (one : ℝ) := by
  norm_num [one]

/-! ### Numbers that are worked out at once

Lean's kernel puts off a calculation until its result is looked at, and copies it to every place that wants it. These functions
look at a number, so that what follows gets the number and not the calculation. -/

def litNat {α : Type*} (n : ℕ) (k : ℕ → α) : α :=
  match n with
  | 0 => k 0
  | m + 1 => k (m + 1)

theorem litNat_eq {α : Type*} (n : ℕ) (k : ℕ → α) : litNat n k = k n := by cases n <;> rfl

def litInt {α : Type*} (z : ℤ) (k : ℤ → α) : α :=
  match z with
  | .ofNat n => litNat n fun n => k (.ofNat n)
  | .negSucc n => litNat n fun n => k (.negSucc n)

theorem litInt_eq {α : Type*} (z : ℤ) (k : ℤ → α) : litInt z k = k z := by
  cases z <;> simp [litInt, litNat_eq]

/-- An interval: its ends are `lo` and `hi` units. -/
structure Iv where
  lo : ℤ
  hi : ℤ
deriving DecidableEq, Repr

namespace Iv

/-- What follows, with the ends worked out. -/
def lit {α : Type*} (a : Iv) (k : Iv → α) : α := litInt a.lo fun l => litInt a.hi fun h => k ⟨l, h⟩

theorem lit_eq {α : Type*} (a : Iv) (k : Iv → α) : a.lit k = k a := by simp [lit, litInt_eq]

/-- The real number `x` lies in the interval. -/
def Has (i : Iv) (x : ℝ) : Prop :=
  (i.lo : ℝ) ≤ x * one ∧ x * one ≤ (i.hi : ℝ)

/-- The quotient, rounded down. -/
def down (a b : ℤ) : ℤ := a / b

/-- The quotient, rounded up. -/
def up (a b : ℤ) : ℤ := -(-a / b)

theorem down_le (a : ℤ) {b : ℤ} (hb : 0 < b) : (down a b : ℝ) * b ≤ a := by
  have h := Int.ediv_mul_le a hb.ne'
  unfold down
  exact_mod_cast h

theorem le_up (a : ℤ) {b : ℤ} (hb : 0 < b) : (a : ℝ) ≤ (up a b : ℝ) * b := by
  have h := Int.ediv_mul_le (-a) hb.ne'
  have h2 : a ≤ -(-a / b) * b := by linarith
  unfold up
  exact_mod_cast h2

theorem one_pos' : (0 : ℤ) < one := by norm_num [one]

/-! ### Numbers -/

/-- The quotient of a whole number and a positive one. -/
def ofRat (n : ℤ) (d : ℕ) : Iv := ⟨down (n * one) d, up (n * one) d⟩

theorem has_ofRat (n : ℤ) {d : ℕ} (hd : 0 < d) : (ofRat n d).Has ((n : ℝ) / d) := by
  have hd' : (0 : ℤ) < (d : ℤ) := by exact_mod_cast hd
  have hr : (0 : ℝ) < (d : ℝ) := by exact_mod_cast hd
  have h1 := down_le (n * one) hd'
  have h2 := le_up (n * one) hd'
  push_cast at h1 h2
  constructor
  · show ((down (n * one) d : ℤ) : ℝ) ≤ _
    rw [div_mul_eq_mul_div, le_div_iff₀ hr]; exact h1
  · show _ ≤ ((up (n * one) d : ℤ) : ℝ)
    rw [div_mul_eq_mul_div, div_le_iff₀ hr]; exact h2

/-! ### Sums -/

def add (a b : Iv) : Iv := ⟨a.lo + b.lo, a.hi + b.hi⟩

theorem Has.add {a b : Iv} {x y : ℝ} (hx : a.Has x) (hy : b.Has y) : (a.add b).Has (x + y) := by
  obtain ⟨h1, h2⟩ := hx
  obtain ⟨h3, h4⟩ := hy
  constructor <;> simp only [Iv.add, Int.cast_add, add_mul] <;> linarith

def neg (a : Iv) : Iv := ⟨-a.hi, -a.lo⟩

theorem Has.neg {a : Iv} {x : ℝ} (hx : a.Has x) : a.neg.Has (-x) := by
  obtain ⟨h1, h2⟩ := hx
  constructor <;> simp only [Iv.neg, Int.cast_neg, neg_mul] <;> linarith

def sub (a b : Iv) : Iv := a.add b.neg

theorem Has.sub {a b : Iv} {x y : ℝ} (hx : a.Has x) (hy : b.Has y) : (a.sub b).Has (x - y) := by
  rw [sub_eq_add_neg]; exact hx.add hy.neg

/-! ### Products -/

/-- What a product of two bounded numbers can be: its extremes are at corners. -/
theorem mul_between {a b c d x y : ℝ} (h1 : a ≤ x) (h2 : x ≤ b) (h3 : c ≤ y) (h4 : y ≤ d) :
    min (min (a * c) (a * d)) (min (b * c) (b * d)) ≤ x * y ∧
      x * y ≤ max (max (a * c) (a * d)) (max (b * c) (b * d)) := by
  have low : min (a * y) (b * y) ≤ x * y ∧ x * y ≤ max (a * y) (b * y) := by
    rcases le_total 0 y with hy | hy
    · exact ⟨(min_le_left _ _).trans (mul_le_mul_of_nonneg_right h1 hy),
        (mul_le_mul_of_nonneg_right h2 hy).trans (le_max_right _ _)⟩
    · exact ⟨(min_le_right _ _).trans (mul_le_mul_of_nonpos_right h2 hy),
        (mul_le_mul_of_nonpos_right h1 hy).trans (le_max_left _ _)⟩
  have side : ∀ t : ℝ, min (t * c) (t * d) ≤ t * y ∧ t * y ≤ max (t * c) (t * d) := by
    intro t
    rcases le_total 0 t with ht | ht
    · exact ⟨(min_le_left _ _).trans (mul_le_mul_of_nonneg_left h3 ht),
        (mul_le_mul_of_nonneg_left h4 ht).trans (le_max_right _ _)⟩
    · exact ⟨(min_le_right _ _).trans (mul_le_mul_of_nonpos_left h4 ht),
        (mul_le_mul_of_nonpos_left h3 ht).trans (le_max_left _ _)⟩
  exact ⟨(min_le_min (side a).1 (side b).1).trans low.1,
    low.2.trans (max_le_max (side a).2 (side b).2)⟩

/-- Whether `a ≤ b`, from the sign of the difference. -/
def leb (a b : ℤ) : Bool :=
  match b - a with
  | .ofNat _ => true
  | .negSucc _ => false

theorem leb_iff (a b : ℤ) : leb a b = true ↔ a ≤ b := by
  unfold leb
  split
  · rename_i n h
    simp only [true_iff]
    have : 0 ≤ b - a := by rw [h]; exact Int.natCast_nonneg n
    linarith
  · rename_i n h
    have : b - a < 0 := by rw [h]; exact Int.negSucc_lt_zero n
    simp only [Bool.false_eq_true, false_iff, not_le]
    linarith

def smaller (a b : ℤ) : ℤ := if leb a b = true then a else b
def larger (a b : ℤ) : ℤ := if leb a b = true then b else a

theorem smaller_eq (a b : ℤ) : smaller a b = min a b := by
  unfold smaller
  split
  · rename_i h; rw [min_eq_left ((leb_iff a b).1 h)]
  · rename_i h; rw [min_eq_right (le_of_lt (not_le.1 fun k => h ((leb_iff a b).2 k)))]

theorem larger_eq (a b : ℤ) : larger a b = max a b := by
  unfold larger
  split
  · rename_i h; rw [max_eq_right ((leb_iff a b).1 h)]
  · rename_i h; rw [max_eq_left (le_of_lt (not_le.1 fun k => h ((leb_iff a b).2 k)))]

def mul (a b : Iv) : Iv :=
  litInt (a.lo * b.lo) fun p => litInt (a.lo * b.hi) fun q => litInt (a.hi * b.lo) fun r => litInt (a.hi * b.hi) fun s =>
    ⟨down (smaller (smaller p q) (smaller r s)) one, up (larger (larger p q) (larger r s)) one⟩

theorem Has.mul {a b : Iv} {x y : ℝ} (hx : a.Has x) (hy : b.Has y) : (a.mul b).Has (x * y) := by
  obtain ⟨h1, h2⟩ := hx
  obtain ⟨h3, h4⟩ := hy
  have hs := one_pos
  have key := mul_between h1 h2 h3 h4
  have e : x * one * (y * one) = x * y * one * one := by ring
  rw [e] at key
  simp only [Iv.mul, litInt_eq, smaller_eq, larger_eq]
  constructor
  · have h := down_le (min (min (a.lo * b.lo) (a.lo * b.hi)) (min (a.hi * b.lo) (a.hi * b.hi))) one_pos'
    push_cast at h
    exact le_of_mul_le_mul_right (h.trans key.1) hs
  · have h := le_up (max (max (a.lo * b.lo) (a.lo * b.hi)) (max (a.hi * b.lo) (a.hi * b.hi))) one_pos'
    push_cast at h
    exact le_of_mul_le_mul_right (key.2.trans h) hs

/-! ### Quotients -/

/-- The reciprocal of a positive interval. -/
def invPos (a : Iv) : Iv := ⟨down (one * one) a.hi, up (one * one) a.lo⟩

theorem Has.invPos {a : Iv} {x : ℝ} (hx : a.Has x) (h : 0 < a.lo) : 0 < x ∧ a.invPos.Has x⁻¹ := by
  obtain ⟨h1, h2⟩ := hx
  have hs := one_pos
  have hl : (0 : ℝ) < (a.lo : ℝ) := by exact_mod_cast h
  have hxs : 0 < x * one := hl.trans_le h1
  have hpos : 0 < x := (mul_pos_iff_of_pos_right hs).1 hxs
  have hh : (0 : ℝ) < (a.hi : ℝ) := hxs.trans_le h2
  have hh' : 0 < a.hi := by exact_mod_cast hh
  refine ⟨hpos, ?_, ?_⟩
  · have k := down_le (one * one) hh'
    push_cast at k
    show ((down (one * one) a.hi : ℤ) : ℝ) ≤ x⁻¹ * one
    refine ((le_div_iff₀ hh).2 k).trans ?_
    rw [div_le_iff₀ hh]
    calc (one : ℝ) * one = x⁻¹ * one * (x * one) := by field_simp
      _ ≤ x⁻¹ * one * a.hi := by gcongr
  · have k := le_up (one * one) h
    push_cast at k
    show x⁻¹ * one ≤ ((up (one * one) a.lo : ℤ) : ℝ)
    refine le_trans ?_ ((div_le_iff₀ hl).2 k)
    rw [le_div_iff₀ hl]
    calc x⁻¹ * one * a.lo ≤ x⁻¹ * one * (x * one) := by gcongr
      _ = (one : ℝ) * one := by field_simp

/-- The reciprocal, where the interval does not hold 0. -/
def inv (a : Iv) : Option Iv :=
  if 0 < a.lo then some a.invPos else if a.hi < 0 then some a.neg.invPos.neg else none

theorem Has.inv {a b : Iv} {x : ℝ} (hx : a.Has x) (h : a.inv = some b) : x ≠ 0 ∧ b.Has x⁻¹ := by
  unfold Iv.inv at h
  split at h
  · rename_i hp
    cases h
    exact ⟨(hx.invPos hp).1.ne', (hx.invPos hp).2⟩
  · split at h
    · rename_i hn
      cases h
      have k := hx.neg.invPos (show 0 < a.neg.lo by simpa [Iv.neg] using hn)
      refine ⟨fun e => ?_, ?_⟩
      · rw [e] at k; simp at k
      · have := k.2.neg
        rwa [inv_neg, neg_neg] at this
    · cases h

/-! ### Absolute values, the smaller and the larger one -/

def abs (a : Iv) : Iv :=
  if 0 ≤ a.lo then a else if a.hi ≤ 0 then a.neg else ⟨0, max (-a.lo) a.hi⟩

theorem Has.abs {a : Iv} {x : ℝ} (hx : a.Has x) : a.abs.Has |x| := by
  have hs := one_pos
  unfold Iv.abs
  split
  · rename_i h
    have h' : (0 : ℝ) ≤ (a.lo : ℝ) := by exact_mod_cast h
    have : 0 ≤ x := nonneg_of_mul_nonneg_left (h'.trans hx.1) hs
    rwa [abs_of_nonneg this]
  · split
    · rename_i h
      have h' : (a.hi : ℝ) ≤ 0 := by exact_mod_cast h
      have : x ≤ 0 := by
        by_contra hc
        have := mul_pos (not_le.1 hc) hs
        linarith [hx.2]
      rw [abs_of_nonpos this]
      exact hx.neg
    · obtain ⟨h1, h2⟩ := hx
      constructor
      · simpa using mul_nonneg (abs_nonneg x) hs.le
      · show |x| * one ≤ ((max (-a.lo) a.hi : ℤ) : ℝ)
        push_cast
        rcases abs_cases x with ⟨e, _⟩ | ⟨e, _⟩ <;> rw [e]
        · exact h2.trans (le_max_right _ _)
        · refine le_trans ?_ (le_max_left _ _)
          linarith

def min' (a b : Iv) : Iv := ⟨min a.lo b.lo, min a.hi b.hi⟩

theorem Has.min' {a b : Iv} {x y : ℝ} (hx : a.Has x) (hy : b.Has y) : (a.min' b).Has (min x y) := by
  have hs := one_pos
  unfold Has Iv.min'
  rw [min_mul_of_nonneg _ _ hs.le]
  push_cast
  exact ⟨min_le_min hx.1 hy.1, min_le_min hx.2 hy.2⟩

/-- Whatever is in one of the two. -/
def hull (a b : Iv) : Iv := ⟨min a.lo b.lo, max a.hi b.hi⟩

theorem Has.hull_left {a b : Iv} {x : ℝ} (h : a.Has x) : (a.hull b).Has x :=
  ⟨le_trans (Int.cast_le.2 (min_le_left _ _)) h.1, h.2.trans (Int.cast_le.2 (le_max_left _ _))⟩

theorem Has.hull_right {a b : Iv} {x : ℝ} (h : b.Has x) : (a.hull b).Has x :=
  ⟨le_trans (Int.cast_le.2 (min_le_right _ _)) h.1, h.2.trans (Int.cast_le.2 (le_max_right _ _))⟩

def max' (a b : Iv) : Iv := ⟨max a.lo b.lo, max a.hi b.hi⟩

theorem Has.max' {a b : Iv} {x y : ℝ} (hx : a.Has x) (hy : b.Has y) : (a.max' b).Has (max x y) := by
  have hs := one_pos
  unfold Has Iv.max'
  rw [max_mul_of_nonneg _ _ hs.le]
  push_cast
  exact ⟨max_le_max hx.1 hy.1, max_le_max hx.2 hy.2⟩

/-- Two bounds of one number. -/
def meet (a b : Iv) : Iv := ⟨max a.lo b.lo, min a.hi b.hi⟩

theorem Has.meet {a b : Iv} {x : ℝ} (h : a.Has x) (h' : b.Has x) : (a.meet b).Has x := by
  unfold Has Iv.meet
  push_cast
  exact ⟨max_le h.1 h'.1, le_min h.2 h'.2⟩

/-! ### Whole powers -/

/-- The power of a number that is not negative. -/
def powPos (a : Iv) : ℕ → Iv
  | 0 => ⟨one, one⟩
  | n + 1 => ((powPos a n).mul a).lit id

theorem Has.powPos {a : Iv} {x : ℝ} (hx : a.Has x) (n : ℕ) : (a.powPos n).Has (x ^ n) := by
  induction n with
  | zero => simp [Iv.powPos, Has]
  | succ n ih => rw [pow_succ]; simp only [Iv.powPos, lit_eq, id]; exact ih.mul hx

/-- A power. An even one never goes below 0. -/
def pow (a : Iv) (n : ℕ) : Iv :=
  if n % 2 = 0 then a.abs.powPos n
  else if 0 ≤ a.lo then a.powPos n
  else if a.hi ≤ 0 then (a.neg.powPos n).neg
  else a.powPos n

theorem Has.pow {a : Iv} {x : ℝ} (hx : a.Has x) (n : ℕ) : (a.pow n).Has (x ^ n) := by
  unfold Iv.pow
  split
  · rename_i h
    have : x ^ n = |x| ^ n := by rw [(Nat.even_iff.2 h).pow_abs]
    rw [this]
    exact hx.abs.powPos n
  · rename_i h
    split
    · exact hx.powPos n
    · split
      · have : x ^ n = -(-x) ^ n := by
          rw [(Nat.odd_iff.2 (by omega)).neg_pow, neg_neg]
        rw [this]
        exact (hx.neg.powPos n).neg
      · exact hx.powPos n

/-! ### Square roots -/

/-- Newton's iteration for a whole square root. Nothing depends on its being right: the result is checked. -/
def rootStep : ℕ → ℕ → ℕ → ℕ
  | 0, _, g => g
  | k + 1, n, g => litNat ((g + n / g) / 2) (rootStep k n)

def rootGuess (n : ℕ) : ℕ := if n = 0 then 0 else rootStep 12 n (2 ^ (n.log2 / 2 + 1))

/-- The guess, or one less where it is too large. -/
def rootDown (n : ℕ) : ℕ := if rootGuess n * rootGuess n ≤ n then rootGuess n else rootGuess n - 1

def sqrt (a : Iv) : Option Iv :=
  litNat (rootDown (a.lo * one).toNat) fun l => litNat (rootGuess (a.hi * one).toNat + 1) fun h =>
  if 0 ≤ a.lo ∧ (l * l : ℤ) ≤ a.lo * one ∧ a.hi * one ≤ (h * h : ℤ) then some ⟨l, h⟩ else none

theorem has_root {l h : ℕ} {a : Iv} {x : ℝ} (hx : a.Has x) (h0 : 0 ≤ a.lo)
    (h1 : (l * l : ℤ) ≤ a.lo * one) (h2 : a.hi * one ≤ (h * h : ℤ)) :
    0 ≤ x ∧ (⟨l, h⟩ : Iv).Has √x := by
  have hs := one_pos
  have h0' : (0 : ℝ) ≤ (a.lo : ℝ) := by exact_mod_cast h0
  have hx0 : 0 ≤ x := nonneg_of_mul_nonneg_left (h0'.trans hx.1) hs
  have h1' : (l : ℝ) * l ≤ a.lo * one := by exact_mod_cast h1
  have h2' : (a.hi : ℝ) * one ≤ (h : ℝ) * h := by exact_mod_cast h2
  have e : √x * one = √(x * one * one) := by
    rw [mul_assoc, Real.sqrt_mul hx0, Real.sqrt_mul_self hs.le]
  refine ⟨hx0, ?_, ?_⟩
  · show ((l : ℤ) : ℝ) ≤ _
    rw [e]
    apply Real.le_sqrt_of_sq_le
    push_cast
    nlinarith [hx.1]
  · show _ ≤ ((h : ℤ) : ℝ)
    rw [e]
    push_cast
    apply Real.sqrt_le_iff.2
    exact ⟨Nat.cast_nonneg h, by nlinarith [hx.2]⟩

theorem Has.sqrt {a b : Iv} {x : ℝ} (hx : a.Has x) (h : a.sqrt = some b) : 0 ≤ x ∧ b.Has √x := by
  simp only [Iv.sqrt, litNat_eq] at h
  split at h
  · rename_i hc
    cases h
    exact has_root hx hc.1 hc.2.1 hc.2.2
  · cases h

end Iv
end Aporia
