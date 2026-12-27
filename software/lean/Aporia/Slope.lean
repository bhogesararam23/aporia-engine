/-
Rules whose two sides come close. Where the difference of the two sides only rises, or only falls, along an input, it is
enough to look at one end of that input's interval. The slope is a formula too, and its bounds say which it is.
-/
import Aporia.Decide

namespace Aporia

/-- The inputs `v` with `x` in the place of number `i`. -/
def with' (v : ℕ → ℝ) (i : ℕ) (x : ℝ) : ℕ → ℝ := fun j => if j = i then x else v j

theorem with_self (v : ℕ → ℝ) (i : ℕ) : with' v i (v i) = v := by
  funext j; unfold with'; split
  · rename_i h; rw [h]
  · rfl

namespace Ex

def whole (n : ℕ) : Ex := .num (n : ℝ) n 1 (by constructor <;> simp)

/-- The derivative along input `i`, for formulas that have one. -/
def slope (i : ℕ) (box : List Iv) : Ex → Option Ex
  | num _ _ _ _ => some (whole 0)
  | pi => some (whole 0)
  | var j => some (if j = i then whole 1 else whole 0)
  | add a b => do return .add (← a.slope i box) (← b.slope i box)
  | sub a b => do return .sub (← a.slope i box) (← b.slope i box)
  | mul a b => do return .add (.mul (← a.slope i box) b) (.mul a (← b.slope i box))
  | div a b => do return .div (.sub (.mul (← a.slope i box) b) (.mul a (← b.slope i box))) (.pow b 2)
  | neg a => do return .neg (← a.slope i box)
  | pow a n => do return .mul (.mul (whole n) (.pow a (n - 1))) (← a.slope i box)
  | exp a => do return .mul (.exp a) (← a.slope i box)
  | log a => do return .div (← a.slope i box) a
  | sin a => do return .mul (.cos a) (← a.slope i box)
  | cos a => do return .mul (.neg (.sin a)) (← a.slope i box)
  | tan a => do return .mul (.div (whole 1) (.pow (.cos a) 2)) (← a.slope i box)
  | sqrt a => do return .div (← a.slope i box) (.mul (whole 2) (.sqrt a))
  | abs a => do
    let s ← a.bound box
    if 0 < s.lo then a.slope i box
    else if s.hi < 0 then return .neg (← a.slope i box)
    else none
  | rem _ _ | rpow _ _ | round _ | min _ _ | max _ _ | ifle _ _ _ _ | iflt _ _ _ _ => none

theorem slope_sound {i : ℕ} {v : ℕ → ℝ} {box : List Iv} (e : Ex) :
    ∀ {d : Ex} {t : ℝ}, Inside box (with' v i t) → e.slope i box = some d → d.Exists (with' v i t) →
      HasDerivAt (fun s => e.eval (with' v i s)) (d.eval (with' v i t)) t := by
  induction e with
  | num x n d hx =>
    intro d t _ h _
    simp only [slope, Option.some.injEq] at h; subst h
    simpa [Ex.eval, whole] using hasDerivAt_const t x
  | pi =>
    intro d t _ h _
    simp only [slope, Option.some.injEq] at h; subst h
    simpa [Ex.eval, whole] using hasDerivAt_const t Real.pi
  | var j =>
    intro d t _ h _
    simp only [slope, Option.some.injEq] at h; subst h
    by_cases e : j = i
    · simpa [Ex.eval, whole, with', e] using hasDerivAt_id' t
    · simpa [Ex.eval, whole, with', e] using hasDerivAt_const t (v j)
  | add a b iha ihb =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact (iha hin hp hd.1).add (ihb hin hq hd.2)
  | sub a b iha ihb =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact (iha hin hp hd.1).sub (ihb hin hq hd.2)
  | mul a b iha ihb =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    exact (iha hin hp hd.1.1).mul (ihb hin hq hd.2.2)
  | div a b iha ihb =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, q, hq, rfl⟩ := h
    have hb : b.eval (with' v i t) ≠ 0 := fun z => hd.2.2 (by simp [Ex.eval, z])
    exact (iha hin hp hd.1.1.1).div (ihb hin hq hd.1.2.2) hb
  | neg a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact (iha hin hp hd).neg
  | pow a n iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact (iha hin hp hd.2).pow n
  | exp a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact (iha hin hp hd.2).exp
  | log a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact (iha hin hp hd.1).log hd.2.2
  | sin a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact (iha hin hp hd.2).sin
  | cos a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    exact (iha hin hp hd.2).cos
  | tan a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    have hc : Real.cos (a.eval (with' v i t)) ≠ 0 := fun z => hd.1.2.2 (by simp [Ex.eval, z])
    have k := (Real.hasDerivAt_tan hc).comp t (iha hin hp hd.2)
    simpa [Ex.eval, whole, Function.comp_def] using k
  | sqrt a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨p, hp, rfl⟩ := h
    have hs : a.eval (with' v i t) ≠ 0 := fun z => hd.2.2 (by simp [Ex.eval, z])
    have k := (iha hin hp hd.1).sqrt hs
    simpa [Ex.eval, whole] using k
  | rem a b _ _ => intro d t _ h _; cases h
  | rpow a b _ _ => intro d t _ h _; cases h
  | abs a iha =>
    intro d t hin h hd
    simp only [slope, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨s, hs, h⟩ := h
    have k := (a.bound_sound hin hs).2
    have hone := one_pos
    split at h
    · rename_i hc
      have hc' : (0 : ℝ) < s.lo := by exact_mod_cast hc
      have pos : 0 < a.eval (with' v i t) := (mul_pos_iff_of_pos_right hone).1 (hc'.trans_le k.1)
      have m := (hasDerivAt_abs_pos pos).comp t (iha hin h hd)
      simpa [Ex.eval, Function.comp_def] using m
    · split at h
      · rename_i hc
        simp only [Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
        obtain ⟨p, hp, rfl⟩ := h
        have hc' : (s.hi : ℝ) < 0 := by exact_mod_cast hc
        have neg : a.eval (with' v i t) < 0 := by
          by_contra hn
          have := mul_nonneg (not_lt.1 hn) hone.le
          linarith [k.2]
        have m := (hasDerivAt_abs_neg neg).comp t (iha hin hp hd)
        simpa [Ex.eval, Function.comp_def] using m
      · cases h
  | round a _ => intro d t _ h _; cases h
  | min a b _ _ => intro d t _ h _; cases h
  | max a b _ _ => intro d t _ h _; cases h
  | ifle a b x y _ _ _ _ => intro d t _ h _; cases h
  | iflt a b x y _ _ _ _ => intro d t _ h _; cases h

end Ex

/-- A box with one input moved within its interval. -/
theorem inside_with {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) {i : ℕ} {x : ℝ}
    (h : ∀ a : Iv, box[i]? = some a → a.Has x) : Inside box (with' v i x) := by
  intro j a ha
  unfold with'
  split
  · rename_i e; subst e; exact h a ha
  · exact hv j a ha

/-- A box with one input held at one of its ends. -/
theorem inside_end {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) {i : ℕ} (m : ℤ) :
    Inside (box.set i (Iv.at' m)) (with' v i ((m : ℝ) / one)) := by
  intro j a ha
  rw [List.getElem?_set] at ha
  unfold with'
  by_cases e : i = j
  · subst e
    simp only [ite_true] at ha ⊢
    split at ha
    · simp only [Option.some.injEq] at ha; subst ha; exact Iv.has_at m
    · cases ha
  · rw [ite_eq_right e] at ha
    rw [ite_eq_right (Ne.symm e)]
    exact hv j a ha

/-- The two sides, the smaller one first. -/
def Rule.sides : Rule → Option (Ex × Ex)
  | .le a b => some (a, b)
  | .lt a b => some (a, b)
  | .finite _ => none

/-- The rule on a box, from one end of input `i`, where `f` settles it. -/
def Rule.fromEnd (r : Rule) (i : ℕ) (f : List Iv → Bool) (box : List Iv) : Bool :=
  match r.sides, box[i]? with
  | some (a, b), some side =>
    match (Ex.sub b a).slope i box with
    | some d =>
      match d.bound box with
      | some s =>
        ((Ex.sub b a).bound box).isSome &&
          ((decide (0 ≤ s.lo) && f (box.set i (Iv.at' side.lo))) ||
            (decide (s.hi ≤ 0) && f (box.set i (Iv.at' side.hi))))
      | none => false
    | none => false
  | _, _ => false

theorem Rule.holds_of {r : Rule} {a b : Ex} (hr : r.sides = some (a, b)) {v w : ℕ → ℝ} (hw : r.Holds w)
    (ha : a.Exists v) (hb : b.Exists v) (h : (Ex.sub b a).eval w ≤ (Ex.sub b a).eval v) : r.Holds v := by
  cases r with
  | le p q =>
    simp only [Rule.sides, Option.some.injEq, Prod.mk.injEq] at hr
    obtain ⟨rfl, rfl⟩ := hr
    simp only [Ex.eval] at h
    exact ⟨ha, hb, by linarith [hw.2.2]⟩
  | lt p q =>
    simp only [Rule.sides, Option.some.injEq, Prod.mk.injEq] at hr
    obtain ⟨rfl, rfl⟩ := hr
    simp only [Ex.eval] at h
    exact ⟨ha, hb, by linarith [hw.2.2]⟩
  | finite p => cases hr

theorem Rule.fromEnd_sound {r : Rule} {i : ℕ} {f : List Iv → Bool}
    (hf : ∀ {box v}, Inside box v → f box = true → r.Holds v) {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v)
    (h : r.fromEnd i f box = true) : r.Holds v := by
  unfold Rule.fromEnd at h
  split at h
  · rename_i a b side hr hside
    split at h
    · rename_i d hd
      split at h
      · rename_i s hs
        rw [Bool.and_eq_true] at h
        obtain ⟨he, h⟩ := h
        obtain ⟨c, hc⟩ := Option.isSome_iff_exists.1 he
        have ex := (Ex.bound_sound hv _ hc).1
        have hone := one_pos
        have hi := hv i side hside
        have l1 : (side.lo : ℝ) / one ≤ v i := (div_le_iff₀ hone).2 hi.1
        have l2 : v i ≤ (side.hi : ℝ) / one := (le_div_iff₀ hone).2 hi.2
        -- The slope exists on the whole interval, and has the sign of its bounds.
        have within : ∀ t ∈ Set.Icc ((side.lo : ℝ) / one) ((side.hi : ℝ) / one), Inside box (with' v i t) := by
          intro t ht
          refine inside_with hv ?_
          intro a ha
          rw [hside, Option.some.injEq] at ha
          subst ha
          exact ⟨(div_le_iff₀ hone).1 ht.1, (le_div_iff₀ hone).1 ht.2⟩
        have on : ∀ t ∈ Set.Icc ((side.lo : ℝ) / one) ((side.hi : ℝ) / one),
            d.Exists (with' v i t) ∧ s.Has (d.eval (with' v i t)) :=
          fun t ht => Ex.bound_sound (within t ht) d hs
        have der : ∀ t ∈ Set.Icc ((side.lo : ℝ) / one) ((side.hi : ℝ) / one),
            HasDerivAt (fun s => (Ex.sub b a).eval (with' v i s)) (d.eval (with' v i t)) t :=
          fun t ht => Ex.slope_sound _ (within t ht) hd (on t ht).1
        have cont : ContinuousOn (fun s => (Ex.sub b a).eval (with' v i s))
            (Set.Icc ((side.lo : ℝ) / one) ((side.hi : ℝ) / one)) :=
          fun t ht => (der t ht).continuousAt.continuousWithinAt
        have diff : DifferentiableOn ℝ (fun s => (Ex.sub b a).eval (with' v i s))
            (interior (Set.Icc ((side.lo : ℝ) / one) ((side.hi : ℝ) / one))) :=
          fun t ht => (der t (interior_subset ht)).differentiableAt.differentiableWithinAt
        rw [Bool.or_eq_true, Bool.and_eq_true, Bool.and_eq_true, decide_eq_true_eq, decide_eq_true_eq] at h
        rcases h with ⟨sign, h⟩ | ⟨sign, h⟩
        · have sign' : (0 : ℝ) ≤ s.lo := by exact_mod_cast sign
          have mono := monotoneOn_of_deriv_nonneg (convex_Icc _ _) cont diff (fun t ht => by
            rw [(der t (interior_subset ht)).deriv]
            exact nonneg_of_mul_nonneg_left (sign'.trans (on t (interior_subset ht)).2.1) hone)
          have k := mono ⟨le_refl _, l1.trans l2⟩ ⟨l1, l2⟩ l1
          simp only [with_self] at k
          exact Rule.holds_of hr (hf (inside_end hv side.lo) h) ex.2 ex.1 k
        · have sign' : (s.hi : ℝ) ≤ 0 := by exact_mod_cast sign
          have anti := antitoneOn_of_deriv_nonpos (convex_Icc _ _) cont diff (fun t ht => by
            rw [(der t (interior_subset ht)).deriv]
            have := (on t (interior_subset ht)).2.2.trans sign'
            by_contra hc
            exact absurd (mul_pos (not_le.1 hc) hone) (not_lt.2 this))
          have k := anti ⟨l1, l2⟩ ⟨l1.trans l2, le_refl _⟩ l2
          simp only [with_self] at k
          exact Rule.holds_of hr (hf (inside_end hv side.hi) h) ex.2 ex.1 k
      · cases h
    · cases h
  · cases h

/-- Bounds first, and then the ends of one input after the other. -/
def Rule.decide (r : Rule) : ℕ → List Iv → Bool
  | 0, box => r.onBox box
  | n + 1, box => r.onBox box || r.fromEnd (widest box) (r.decide n) box

theorem Rule.decide_sound (r : Rule) (n : ℕ) :
    ∀ {box : List Iv} {v : ℕ → ℝ}, Inside box v → r.decide n box = true → r.Holds v := by
  induction n with
  | zero => intro box v hv h; exact r.onBox_sound hv h
  | succ n ih =>
    intro box v hv h
    simp only [Rule.decide, Bool.or_eq_true] at h
    rcases h with h | h
    · exact r.onBox_sound hv h
    · exact Rule.fromEnd_sound (fun hv h => ih hv h) hv h

/-- What the checker accepts is true. It may halve the box `n` times in a row. -/
theorem Rule.bySearch (r : Rule) (n : ℕ) {box : List Iv} {whole : List Bool} {v : ℕ → ℝ} (hv : Inside box v)
    (hw : Whole whole v) (h : search (r.decide box.length) whole n box = true) : r.Holds v :=
  search_sound (P := r.Holds) (fun hv _ h => r.decide_sound _ hv h) hw n hv h

end Aporia
