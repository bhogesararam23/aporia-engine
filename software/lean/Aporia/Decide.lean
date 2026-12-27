/-
Decide a rule for every input of a box: bound both sides, and where that does not settle it, cut the box in two.

`Rule.Holds` says what is proven: both sides exist, and the one is at most, or less than, the other. In Mathlib `x / 0`,
`√(-1)` and `log 0` are numbers. Here they are not, and a rule that needs one of them does not hold.
-/
import Aporia.Elementary

namespace Aporia

/-! ### Functions of the language that Mathlib has under no name of its own -/

/-- What is left of `a` when `|b|` is taken away as often as it goes, so that it is not negative. -/
noncomputable def remainder (a b : ℝ) : ℝ := a - |b| * ⌊a / |b|⌋

/-- The nearest whole number. A half goes away from 0. -/
noncomputable def nearest (x : ℝ) : ℝ := if 0 ≤ x then ⌊x + 1 / 2⌋ else ⌈x - 1 / 2⌉

/-- `base ^ exponent` modulo `modulus`, for whole numbers. -/
noncomputable def modularPower (base exponent modulus : ℝ) : ℝ :=
  ((⌊base⌋₊ ^ ⌊exponent⌋₊ % ⌊modulus⌋₊ : ℕ) : ℝ)

namespace Iv

/-- The remainder for a positive divisor that is one number, where the quotient is the same on the whole interval. -/
def rem (a b : Iv) : Option Iv :=
  if 0 < b.lo ∧ b.lo = b.hi ∧ a.lo / b.lo = a.hi / b.lo then
    some ⟨a.lo - a.lo / b.lo * b.lo, a.hi - a.lo / b.lo * b.lo⟩
  else none

theorem has_rem {a b c : Iv} {x y : ℝ} (hx : a.Has x) (hy : b.Has y) (h : a.rem b = some c) :
    y ≠ 0 ∧ c.Has (remainder x y) := by
  unfold rem at h
  split at h
  · rename_i hc
    obtain ⟨h0, h1, h2⟩ := hc
    cases h
    have hs := one_pos
    have hd : (0 : ℝ) < (b.lo : ℝ) := by exact_mod_cast h0
    obtain ⟨k1, k2⟩ := hy
    rw [← h1] at k2
    have e : y * one = b.lo := le_antisymm k2 k1
    have hy0 : 0 < y := (mul_pos_iff_of_pos_right hs).1 (by rw [e]; exact hd)
    set q := a.lo / b.lo with hq
    have l1 : (q : ℝ) * b.lo ≤ a.lo := by exact_mod_cast Int.ediv_mul_le a.lo h0.ne'
    have l2 : (a.hi : ℝ) < (q + 1) * b.lo := by
      have := Int.lt_ediv_add_one_mul_self a.hi h0
      rw [← h2] at this
      exact_mod_cast this
    have f : ⌊x / |y|⌋ = q := by
      rw [abs_of_pos hy0, Int.floor_eq_iff]
      constructor
      · rw [le_div_iff₀ hy0]
        have : (q : ℝ) * y * one ≤ x * one := by
          calc (q : ℝ) * y * one = q * (y * one) := by ring
            _ = q * b.lo := by rw [e]
            _ ≤ x * one := l1.trans hx.1
        exact le_of_mul_le_mul_right this hs
      · rw [div_lt_iff₀ hy0]
        have : x * one < ((q : ℝ) + 1) * y * one := by
          calc x * one ≤ a.hi := hx.2
            _ < (q + 1) * b.lo := l2
            _ = (q + 1) * (y * one) := by rw [e]
            _ = ((q : ℝ) + 1) * y * one := by ring
        exact lt_of_mul_lt_mul_right this hs.le
    refine ⟨hy0.ne', ?_⟩
    unfold remainder
    rw [f, abs_of_pos hy0]
    have m : (x - y * q) * one = x * one - q * b.lo := by rw [← e]; ring
    constructor
    · rw [m]; push_cast; linarith [hx.1]
    · rw [m]; push_cast; linarith [hx.2]
  · cases h

/-- The nearest whole number, or a bound that is one too wide where it depends on the place. -/
def round (a : Iv) : Iv :=
  let l := if 0 ≤ a.lo then (2 * a.lo + one) / (2 * one) else -((one - 2 * a.lo) / (2 * one))
  let h := if 0 ≤ a.hi then (2 * a.hi + one) / (2 * one) else -((one - 2 * a.hi) / (2 * one))
  ⟨l * one, h * one⟩

/-- `nearest` of a number of units. -/
theorem nearest_units (a : ℤ) : nearest ((a : ℝ) / one) =
    ((if 0 ≤ a then (2 * a + one) / (2 * one) else -((one - 2 * a) / (2 * one)) : ℤ) : ℝ) := by
  have hs := one_pos
  have hs' := one_pos'
  unfold nearest
  by_cases h : 0 ≤ a
  · have h' : 0 ≤ (a : ℝ) / one := div_nonneg (by exact_mod_cast h) hs.le
    rw [ite_eq_left h', ite_eq_left h]
    congr 1
    have e : (a : ℝ) / one + 1 / 2 = ((2 * a + one : ℤ) : ℝ) / ((2 * one : ℤ) : ℝ) := by
      push_cast; field_simp
    rw [e, Int.floor_eq_iff]
    have hd : (0 : ℝ) < ((2 * one : ℤ) : ℝ) := by push_cast; linarith
    have hd' : (0 : ℤ) < 2 * one := by linarith
    constructor
    · rw [le_div_iff₀ hd]; exact_mod_cast Int.ediv_mul_le _ hd'.ne'
    · rw [div_lt_iff₀ hd]; exact_mod_cast Int.lt_ediv_add_one_mul_self _ hd'
  · have h' : ¬ 0 ≤ (a : ℝ) / one := by
      have : (a : ℝ) < 0 := by exact_mod_cast not_le.1 h
      exact not_le.2 (div_neg_of_neg_of_pos this hs)
    rw [ite_eq_right h', ite_eq_right h]
    congr 1
    have e : (a : ℝ) / one - 1 / 2 = -(((one - 2 * a : ℤ) : ℝ) / ((2 * one : ℤ) : ℝ)) := by
      push_cast; field_simp; ring
    rw [e, Int.ceil_neg]
    congr 1
    rw [Int.floor_eq_iff]
    have hd : (0 : ℝ) < ((2 * one : ℤ) : ℝ) := by push_cast; linarith
    have hd' : (0 : ℤ) < 2 * one := by linarith
    constructor
    · rw [le_div_iff₀ hd]; exact_mod_cast Int.ediv_mul_le _ hd'.ne'
    · rw [div_lt_iff₀ hd]; exact_mod_cast Int.lt_ediv_add_one_mul_self _ hd'

theorem nearest_mono {x y : ℝ} (h : x ≤ y) : nearest x ≤ nearest y := by
  unfold nearest
  split <;> split
  · exact_mod_cast Int.floor_le_floor (by linarith)
  · linarith
  · rename_i hx hy
    have h1 : ⌈x - 1 / 2⌉ ≤ 0 := Int.ceil_le.2 (by push_cast; linarith [not_le.1 hx])
    have h2 : 0 ≤ ⌊y + 1 / 2⌋ := Int.le_floor.2 (by push_cast; linarith)
    exact_mod_cast h1.trans h2
  · exact_mod_cast Int.ceil_le_ceil (by linarith)

theorem has_round {a : Iv} {x : ℝ} (hx : a.Has x) : a.round.Has (nearest x) := by
  have hs := one_pos
  have l := nearest_mono ((div_le_iff₀ hs).2 hx.1)
  have h := nearest_mono ((le_div_iff₀ hs).2 hx.2)
  rw [nearest_units] at l h
  unfold Has Iv.round
  constructor
  · simp only; push_cast at l ⊢; exact mul_le_mul_of_nonneg_right l hs.le
  · simp only; push_cast at h ⊢; exact mul_le_mul_of_nonneg_right h hs.le

end Iv

/-- The formulas a rule is made of. -/
inductive Ex where
  /-- The number `x`, which is the whole number `n` over `d`. -/
  | num (x : ℝ) (n : ℤ) (d : ℕ) (h : 0 < d ∧ x = (n : ℝ) / (d : ℝ))
  | pi
  | var (i : ℕ)
  | add (a b : Ex)
  | sub (a b : Ex)
  | mul (a b : Ex)
  | div (a b : Ex)
  | rem (a b : Ex)
  | neg (a : Ex)
  | pow (a : Ex) (n : ℕ)
  /-- A power whose exponent is any number, of a positive number. -/
  | rpow (a b : Ex)
  | abs (a : Ex)
  | round (a : Ex)
  | min (a b : Ex)
  | max (a b : Ex)
  | sqrt (a : Ex)
  | exp (a : Ex)
  | log (a : Ex)
  | sin (a : Ex)
  | cos (a : Ex)
  | tan (a : Ex)
  /-- `if a ≤ b then x else y`. Only the side that is taken has to exist. -/
  | ifle (a b x y : Ex)
  /-- `if a < b then x else y` -/
  | iflt (a b x y : Ex)

namespace Ex

/-- The value for the inputs `v`. -/
noncomputable def eval (v : ℕ → ℝ) : Ex → ℝ
  | num x _ _ _ => x
  | pi => Real.pi
  | var i => v i
  | add a b => a.eval v + b.eval v
  | sub a b => a.eval v - b.eval v
  | mul a b => a.eval v * b.eval v
  | div a b => a.eval v / b.eval v
  | rem a b => remainder (a.eval v) (b.eval v)
  | neg a => -a.eval v
  | pow a n => a.eval v ^ n
  | rpow a b => a.eval v ^ b.eval v
  | abs a => |a.eval v|
  | round a => nearest (a.eval v)
  | min a b => Min.min (a.eval v) (b.eval v)
  | max a b => Max.max (a.eval v) (b.eval v)
  | sqrt a => √(a.eval v)
  | exp a => Real.exp (a.eval v)
  | log a => Real.log (a.eval v)
  | sin a => Real.sin (a.eval v)
  | cos a => Real.cos (a.eval v)
  | tan a => Real.tan (a.eval v)
  | ifle a b x y => if a.eval v ≤ b.eval v then x.eval v else y.eval v
  | iflt a b x y => if a.eval v < b.eval v then x.eval v else y.eval v

/-- Nothing in it is divided by 0, no root is taken of a negative number, and so on. -/
def Exists (v : ℕ → ℝ) : Ex → Prop
  | num _ _ _ _ => True
  | pi => True
  | var _ => True
  | add a b | sub a b | mul a b | min a b | max a b => a.Exists v ∧ b.Exists v
  | div a b | rem a b => a.Exists v ∧ b.Exists v ∧ b.eval v ≠ 0
  | rpow a b => a.Exists v ∧ b.Exists v ∧ 0 < a.eval v
  | neg a | pow a _ | abs a | round a | exp a | sin a | cos a => a.Exists v
  | sqrt a => a.Exists v ∧ 0 ≤ a.eval v
  | log a => a.Exists v ∧ 0 < a.eval v
  | tan a => a.Exists v ∧ Real.cos (a.eval v) ≠ 0
  | ifle a b x y =>
    a.Exists v ∧ b.Exists v ∧ (a.eval v ≤ b.eval v → x.Exists v) ∧ (¬ a.eval v ≤ b.eval v → y.Exists v)
  | iflt a b x y =>
    a.Exists v ∧ b.Exists v ∧ (a.eval v < b.eval v → x.Exists v) ∧ (¬ a.eval v < b.eval v → y.Exists v)

/-- Bounds of the value when each input is in its interval. -/
def bound (box : List Iv) : Ex → Option Iv
  | num _ n d _ => (Iv.ofRat n d).lit some
  | pi => some Iv.pi
  | var i => box[i]?
  | add a b => do ((← a.bound box).add (← b.bound box)).lit some
  | sub a b => do ((← a.bound box).sub (← b.bound box)).lit some
  | mul a b => do ((← a.bound box).mul (← b.bound box)).lit some
  | div a b => do ((← a.bound box).mul (← (← b.bound box).inv)).lit some
  | rem a b => do Iv.rem (← a.bound box) (← b.bound box)
  | neg a => do (← a.bound box).neg.lit some
  | pow a n => do ((← a.bound box).pow n).lit some
  | rpow a b => do ((← (← a.bound box).log).mul (← b.bound box)).exp
  | abs a => do (← a.bound box).abs.lit some
  | round a => do (← a.bound box).round.lit some
  | min a b => do ((← a.bound box).min' (← b.bound box)).lit some
  | max a b => do ((← a.bound box).max' (← b.bound box)).lit some
  | sqrt a => do (← a.bound box).sqrt
  | exp a => do (← a.bound box).exp
  | log a => do (← a.bound box).log
  | sin a => do (← (← a.bound box).cis).2.lit some
  | cos a => do (← (← a.bound box).cis).1.lit some
  | tan a => do
    let p ← (← a.bound box).cis
    (p.2.mul (← p.1.inv)).lit some
  | ifle a b x y => do
    let p ← a.bound box
    let q ← b.bound box
    if Iv.leb p.hi q.lo = true then x.bound box
    else if q.hi < p.lo then y.bound box
    else do ((← x.bound box).hull (← y.bound box)).lit some
  | iflt a b x y => do
    let p ← a.bound box
    let q ← b.bound box
    if p.hi < q.lo then x.bound box
    else if Iv.leb q.hi p.lo = true then y.bound box
    else do ((← x.bound box).hull (← y.bound box)).lit some

end Ex

/-- Each input is in its interval. -/
def Inside (box : List Iv) (v : ℕ → ℝ) : Prop := ∀ (i : ℕ) (a : Iv), box[i]? = some a → a.Has (v i)

theorem Ex.bound_sound {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) (e : Ex) :
    ∀ {b : Iv}, e.bound box = some b → e.Exists v ∧ b.Has (e.eval v) := by
  induction e with
  | num x n d hx =>
    intro b h
    simp only [Ex.bound, Iv.lit_eq, Option.some.injEq] at h
    subst h
    refine ⟨trivial, ?_⟩
    rw [Ex.eval, hx.2]
    exact Iv.has_ofRat n hx.1
  | pi => intro b h; simp only [Ex.bound, Iv.lit_eq, Option.some.injEq] at h; subst h; exact ⟨trivial, Iv.has_pi⟩
  | var i => intro b h; exact ⟨trivial, hv i b h⟩
  | add a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact ⟨⟨(iha hp).1, (ihb hq).1⟩, (iha hp).2.add (ihb hq).2⟩
  | sub a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact ⟨⟨(iha hp).1, (ihb hq).1⟩, (iha hp).2.sub (ihb hq).2⟩
  | mul a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact ⟨⟨(iha hp).1, (ihb hq).1⟩, (iha hp).2.mul (ihb hq).2⟩
  | div a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, r, hr, rfl⟩ := h
    have k := (ihb hq).2.inv hr
    refine ⟨⟨(iha hp).1, (ihb hq).1, k.1⟩, ?_⟩
    rw [Ex.eval, div_eq_mul_inv]
    exact (iha hp).2.mul k.2
  | rem a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨p, hp, q, hq, hr⟩ := h
    have k := Iv.has_rem (iha hp).2 (ihb hq).2 hr
    exact ⟨⟨(iha hp).1, (ihb hq).1, k.1⟩, k.2⟩
  | neg a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact ⟨(iha hp).1, (iha hp).2.neg⟩
  | pow a n iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact ⟨(iha hp).1, (iha hp).2.pow n⟩
  | rpow a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨p, hp, q, hq, r, hr, ht⟩ := h
    have k := (iha hp).2.log hq
    refine ⟨⟨(iha hp).1, (ihb hr).1, k.1⟩, ?_⟩
    rw [Ex.eval, Real.rpow_def_of_pos k.1]
    exact (k.2.mul (ihb hr).2).exp ht
  | abs a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact ⟨(iha hp).1, (iha hp).2.abs⟩
  | round a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact ⟨(iha hp).1, Iv.has_round (iha hp).2⟩
  | min a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact ⟨⟨(iha hp).1, (ihb hq).1⟩, (iha hp).2.min' (ihb hq).2⟩
  | max a b iha ihb =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact ⟨⟨(iha hp).1, (ihb hq).1⟩, (iha hp).2.max' (ihb hq).2⟩
  | sqrt a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨p, hp, hr⟩ := h
    have k := (iha hp).2.sqrt hr
    exact ⟨⟨(iha hp).1, k.1⟩, k.2⟩
  | exp a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨p, hp, hr⟩ := h
    exact ⟨(iha hp).1, (iha hp).2.exp hr⟩
  | log a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨p, hp, hr⟩ := h
    have k := (iha hp).2.log hr
    exact ⟨⟨(iha hp).1, k.1⟩, k.2⟩
  | sin a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact ⟨(iha hp).1, ((iha hp).2.cis hq).2⟩
  | cos a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact ⟨(iha hp).1, ((iha hp).2.cis hq).1⟩
  | tan a iha =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, r, hr, rfl⟩ := h
    have k := (iha hp).2.cis hq
    have m := k.1.inv hr
    refine ⟨⟨(iha hp).1, m.1⟩, ?_⟩
    rw [Ex.eval, Real.tan_eq_sin_div_cos, div_eq_mul_inv]
    exact k.2.mul m.2
  | ifle a b x y iha ihb ihx ihy =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨p, hp, q, hq, h⟩ := h
    have ka := iha hp
    have kb := ihb hq
    have hs := one_pos
    split at h
    · rename_i h1
      have t : a.eval v ≤ b.eval v := by
        have k : (p.hi : ℝ) ≤ q.lo := by exact_mod_cast (Iv.leb_iff _ _).1 h1
        exact le_of_mul_le_mul_right (ka.2.2.trans (k.trans kb.2.1)) hs
      have kx := ihx h
      refine ⟨⟨ka.1, kb.1, fun _ => kx.1, fun n => absurd t n⟩, ?_⟩
      rw [Ex.eval, ite_eq_left t]
      exact kx.2
    · split at h
      · rename_i h2
        have n : ¬ a.eval v ≤ b.eval v := by
          have k : (q.hi : ℝ) < p.lo := by exact_mod_cast h2
          exact not_le.2 (lt_of_mul_lt_mul_right (kb.2.2.trans_lt (k.trans_le ka.2.1)) hs.le)
        have ky := ihy h
        refine ⟨⟨ka.1, kb.1, fun t => absurd t n, fun _ => ky.1⟩, ?_⟩
        rw [Ex.eval, ite_eq_right n]
        exact ky.2
      · simp only [Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
        obtain ⟨r, hr, s, hs', rfl⟩ := h
        have kx := ihx hr
        have ky := ihy hs'
        refine ⟨⟨ka.1, kb.1, fun _ => kx.1, fun _ => ky.1⟩, ?_⟩
        by_cases t : a.eval v ≤ b.eval v
        · rw [Ex.eval, ite_eq_left t]; exact kx.2.hull_left
        · rw [Ex.eval, ite_eq_right t]; exact ky.2.hull_right
  | iflt a b x y iha ihb ihx ihy =>
    intro c h
    simp only [Ex.bound, Iv.lit_eq, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨p, hp, q, hq, h⟩ := h
    have ka := iha hp
    have kb := ihb hq
    have hs := one_pos
    split at h
    · rename_i h1
      have t : a.eval v < b.eval v := by
        have k : (p.hi : ℝ) < q.lo := by exact_mod_cast h1
        exact lt_of_mul_lt_mul_right (ka.2.2.trans_lt (k.trans_le kb.2.1)) hs.le
      have kx := ihx h
      refine ⟨⟨ka.1, kb.1, fun _ => kx.1, fun n => absurd t n⟩, ?_⟩
      rw [Ex.eval, ite_eq_left t]
      exact kx.2
    · split at h
      · rename_i h2
        have n : ¬ a.eval v < b.eval v := by
          have k : (q.hi : ℝ) ≤ p.lo := by exact_mod_cast (Iv.leb_iff _ _).1 h2
          exact not_lt.2 (le_of_mul_le_mul_right (kb.2.2.trans (k.trans ka.2.1)) hs)
        have ky := ihy h
        refine ⟨⟨ka.1, kb.1, fun t => absurd t n, fun _ => ky.1⟩, ?_⟩
        rw [Ex.eval, ite_eq_right n]
        exact ky.2
      · simp only [Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
        obtain ⟨r, hr, s, hs', rfl⟩ := h
        have kx := ihx hr
        have ky := ihy hs'
        refine ⟨⟨ka.1, kb.1, fun _ => kx.1, fun _ => ky.1⟩, ?_⟩
        by_cases t : a.eval v < b.eval v
        · rw [Ex.eval, ite_eq_left t]; exact kx.2.hull_left
        · rw [Ex.eval, ite_eq_right t]; exact ky.2.hull_right

/-! ### Rules -/

inductive Rule where
  | le (a b : Ex)
  | lt (a b : Ex)
  /-- That it exists is all that is asked. -/
  | finite (a : Ex)

/-- Both sides exist, and the comparison is true. -/
def Rule.Holds (v : ℕ → ℝ) : Rule → Prop
  | le a b => a.Exists v ∧ b.Exists v ∧ a.eval v ≤ b.eval v
  | lt a b => a.Exists v ∧ b.Exists v ∧ a.eval v < b.eval v
  | finite a => a.Exists v

/-- The rule on a whole box, from the bounds of its sides alone. -/
def Rule.onBox (r : Rule) (box : List Iv) : Bool :=
  match r with
  | .le a b =>
    match a.bound box, b.bound box with
    | some p, some q => Iv.leb p.hi q.lo
    | _, _ => false
  | .lt a b =>
    match a.bound box, b.bound box with
    | some p, some q => decide (p.hi < q.lo)
    | _, _ => false
  | .finite a => (a.bound box).isSome

theorem Rule.onBox_sound {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) (r : Rule) (h : r.onBox box = true) :
    r.Holds v := by
  have hs := one_pos
  cases r with
  | le a b =>
    simp only [Rule.onBox] at h
    split at h
    · rename_i p q hp hq
      have ha := a.bound_sound hv hp
      have hb := b.bound_sound hv hq
      have hc : (p.hi : ℝ) ≤ q.lo := by exact_mod_cast (Iv.leb_iff _ _).1 h
      exact ⟨ha.1, hb.1, le_of_mul_le_mul_right (ha.2.2.trans (hc.trans hb.2.1)) hs⟩
    · cases h
  | lt a b =>
    simp only [Rule.onBox] at h
    split at h
    · rename_i p q hp hq
      have ha := a.bound_sound hv hp
      have hb := b.bound_sound hv hq
      have hc : (p.hi : ℝ) < q.lo := by exact_mod_cast of_decide_eq_true h
      exact ⟨ha.1, hb.1, lt_of_mul_lt_mul_right (ha.2.2.trans_lt (hc.trans_le hb.2.1)) hs.le⟩
    · cases h
  | finite a =>
    simp only [Rule.onBox] at h
    obtain ⟨p, hp⟩ := Option.isSome_iff_exists.1 h
    exact (a.bound_sound hv hp).1

/-! ### Cutting -/

/-- The two halves of a box. -/
def lower (box : List Iv) (i : ℕ) (m : ℤ) : List Iv := box.modify i fun a => ⟨a.lo, m⟩
def upper (box : List Iv) (i : ℕ) (m : ℤ) : List Iv := box.modify i fun a => ⟨m, a.hi⟩

/-- One input gets another interval that still holds its value. -/
theorem inside_modify {box : List Iv} {v : ℕ → ℝ} {i : ℕ} {f : Iv → Iv} (hv : Inside box v)
    (hf : ∀ a : Iv, a.Has (v i) → (f a).Has (v i)) : Inside (box.modify i f) v := by
  intro j a ha
  rw [List.getElem?_modify] at ha
  cases hb : box[j]? with
  | none => simp [hb] at ha
  | some b =>
    by_cases e : i = j
    · subst e
      simp [hb] at ha
      subst ha
      exact hf b (hv i b hb)
    · simp [hb, e] at ha
      subst ha
      exact hv j b hb

theorem inside_cut {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) (i : ℕ) (m : ℤ) :
    Inside (lower box i m) v ∨ Inside (upper box i m) v := by
  rcases le_total (v i * one) m with h | h
  · exact Or.inl (inside_modify hv fun a ha => ⟨ha.1, h⟩)
  · exact Or.inr (inside_modify hv fun a ha => ⟨h, ha.2⟩)

/-- The widest input. -/
def widest : List Iv → ℕ
  | [] => 0
  | [_] => 0
  | a :: rest =>
    let j := widest rest
    match rest[j]? with
    | some b => if b.hi - b.lo ≤ a.hi - a.lo then 0 else j + 1
    | none => 0

def middleOf (box : List Iv) (i : ℕ) : ℤ :=
  match box[i]? with
  | some a => a.middle
  | none => 0

/-- The inputs that are whole numbers. -/
def Whole (whole : List Bool) (v : ℕ → ℝ) : Prop := ∀ i : ℕ, whole[i]? = some true → ∃ z : ℤ, v i = z

theorem inside_cut_whole {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) {i : ℕ} (hz : ∃ z : ℤ, v i = z) (m : ℤ) :
    Inside (lower box i (m * one)) v ∨ Inside (upper box i ((m + 1) * one)) v := by
  have hs := one_pos
  obtain ⟨z, hz⟩ := hz
  rcases le_or_gt z m with h | h
  · have h' : (z : ℝ) ≤ m := by exact_mod_cast h
    have k : v i * one ≤ ((m * one : ℤ) : ℝ) := by
      rw [hz]; push_cast; exact mul_le_mul_of_nonneg_right h' hs.le
    exact Or.inl (inside_modify hv fun a ha => ⟨ha.1, k⟩)
  · have h' : ((m : ℝ) + 1) ≤ z := by exact_mod_cast h
    have k : (((m + 1) * one : ℤ) : ℝ) ≤ v i * one := by
      rw [hz]; push_cast; exact mul_le_mul_of_nonneg_right h' hs.le
    exact Or.inr (inside_modify hv fun a ha => ⟨k, ha.2⟩)

/-- What follows, with every interval of the box worked out. -/
def litBox {α : Type*} : List Iv → (List Iv → α) → α
  | [], k => k []
  | a :: rest, k => a.lit fun a => litBox rest fun rest => k (a :: rest)

theorem litBox_eq {α : Type*} (box : List Iv) : ∀ k : List Iv → α, litBox box k = k box := by
  induction box with
  | nil => intro k; rfl
  | cons a rest ih => intro k; simp only [litBox, Iv.lit_eq, ih]

/-- Halve the widest input until `f` settles every part, at most `n` times in a row. A whole number is cut between two
whole numbers. -/
def search (f : List Iv → Bool) (whole : List Bool) : ℕ → List Iv → Bool
  | 0, box => f box
  | n + 1, box =>
    f box ||
      (let i := widest box
      if whole[i]? = some true then
        litInt (middleOf box i / one) fun m =>
          litBox (lower box i (m * one)) (search f whole n) && litBox (upper box i ((m + 1) * one)) (search f whole n)
      else
        litInt (middleOf box i) fun m =>
          litBox (lower box i m) (search f whole n) && litBox (upper box i m) (search f whole n))

theorem search_sound {f : List Iv → Bool} {whole : List Bool} {P : (ℕ → ℝ) → Prop}
    (hf : ∀ {box v}, Inside box v → Whole whole v → f box = true → P v) {v : ℕ → ℝ} (hw : Whole whole v) (n : ℕ) :
    ∀ {box : List Iv}, Inside box v → search f whole n box = true → P v := by
  induction n with
  | zero => intro box hv h; exact hf hv hw h
  | succ n ih =>
    intro box hv h
    simp only [search, Bool.or_eq_true, litInt_eq, litBox_eq] at h
    rcases h with h | h
    · exact hf hv hw h
    · split at h
      · rename_i hi
        rw [Bool.and_eq_true] at h
        rcases inside_cut_whole hv (hw _ hi) (middleOf box (widest box) / one) with k | k
        · exact ih k h.1
        · exact ih k h.2
      · rw [Bool.and_eq_true] at h
        rcases inside_cut hv (widest box) (middleOf box (widest box)) with k | k
        · exact ih k h.1
        · exact ih k h.2

/-! ### Inputs with their names -/

/-- The first input is the first number of the list, and so on. -/
def values (l : List ℝ) (i : ℕ) : ℝ := l.getD i 0

/-- The interval from `lo / d` to `hi / d`. -/
def side (lo hi : ℤ) (d : ℕ) : Iv := ⟨Iv.down (lo * one) d, Iv.up (hi * one) d⟩

theorem has_side {lo hi : ℤ} {d : ℕ} (hd : 0 < d) {x : ℝ} (h1 : (lo : ℝ) / d ≤ x) (h2 : x ≤ (hi : ℝ) / d) :
    (side lo hi d).Has x := by
  have hs := one_pos
  exact ⟨(Iv.has_ofRat lo hd).1.trans (mul_le_mul_of_nonneg_right h1 hs.le),
    (mul_le_mul_of_nonneg_right h2 hs.le).trans (Iv.has_ofRat hi hd).2⟩

theorem inside_nil : Inside [] (values []) := by
  intro i a h; simp at h

theorem inside_cons {a : Iv} {box : List Iv} {x : ℝ} {l : List ℝ} (h : a.Has x) (hl : Inside box (values l)) :
    Inside (a :: box) (values (x :: l)) := by
  intro i b hb
  cases i with
  | zero => simp at hb; subst hb; simpa [values] using h
  | succ i => simp at hb; simpa [values] using hl i b hb

theorem whole_nil : Whole [] (values []) := by
  intro i h; simp at h

theorem whole_nat (n : ℕ) {whole : List Bool} {l : List ℝ} (hl : Whole whole (values l)) :
    Whole (true :: whole) (values ((n : ℝ) :: l)) := by
  intro i h
  cases i with
  | zero => exact ⟨n, by simp [values]⟩
  | succ i => simp at h; simpa [values] using hl i h

theorem whole_real {x : ℝ} {whole : List Bool} {l : List ℝ} (hl : Whole whole (values l)) :
    Whole (false :: whole) (values (x :: l)) := by
  intro i h
  cases i with
  | zero => simp at h
  | succ i => simp at h; simpa [values] using hl i h

end Aporia
