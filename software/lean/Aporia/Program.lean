/-
Models with loops: a few assignments, some of them repeated, and a rule about what is there at the end.

The number of rounds is a number or a whole input. The checker carries out every round with bounds.
-/
import Aporia.Slope

namespace Aporia

/-- How often a loop runs: a number of times, or what a formula says, rounded down. -/
inductive Times where
  | fix (n : ℕ)
  | of (e : Ex)

noncomputable def Times.count (v : ℕ → ℝ) : Times → ℕ
  | fix n => n
  | of e => ⌊e.eval v⌋₊

/-- The number of rounds on a box, if it is the same for all of it. -/
def Times.known (box : List Iv) : Times → Option ℕ
  | fix n => some n
  | of e =>
    match e.bound box with
    | some a => if a.lo = a.hi ∧ 0 ≤ a.lo ∧ a.lo % one = 0 then some (a.lo / one).toNat else none
    | none => none

theorem Times.known_sound {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) {t : Times} {n : ℕ}
    (h : t.known box = some n) : t.count v = n := by
  cases t with
  | fix m => simpa [Times.known, Times.count] using h
  | of e =>
    simp only [Times.known] at h
    split at h
    · rename_i a ha
      split at h
      · rename_i hc
        obtain ⟨h1, h2, h3⟩ := hc
        simp only [Option.some.injEq] at h
        have hs := one_pos
        have k := (e.bound_sound hv ha).2
        have eq : e.eval v * one = a.lo := le_antisymm (by rw [h1]; exact k.2) k.1
        have hq : a.lo / one * one = a.lo := Int.ediv_mul_cancel (Int.dvd_of_emod_eq_zero h3)
        have hn : (0 : ℤ) ≤ a.lo / one := Int.ediv_nonneg h2 Iv.one_pos'.le
        have hw : e.eval v = ((a.lo / one : ℤ) : ℝ) := by
          have : e.eval v * one = ((a.lo / one : ℤ) : ℝ) * one := by rw [eq]; exact_mod_cast hq.symm
          exact mul_right_cancel₀ hs.ne' this
        have ht : ((a.lo / one).toNat : ℤ) = a.lo / one := Int.toNat_of_nonneg hn
        have hr : e.eval v = (n : ℝ) := by rw [hw, ← ht, h]; simp
        simp [Times.count, hr]
      · cases h
    · cases h

inductive Step where
  | skip
  /-- Slot `i` gets the value of the formula. -/
  | set (i : ℕ) (e : Ex)
  | seq (a b : Step)
  | loop (t : Times) (s : Step)

namespace Step

/-- The slots after the step. -/
noncomputable def exec : Step → (ℕ → ℝ) → ℕ → ℝ
  | skip, v => v
  | set i e, v => fun j => if j = i then e.eval v else v j
  | seq a b, v => b.exec (a.exec v)
  | loop t s, v => s.exec^[t.count v] v

/-- Every formula on the way exists. -/
def Fine : Step → (ℕ → ℝ) → Prop
  | skip, _ => True
  | set _ e, v => e.Exists v
  | seq a b, v => a.Fine v ∧ b.Fine (a.exec v)
  | loop t s, v => ∀ round < t.count v, s.Fine (s.exec^[round] v)

/-- `n` rounds of something that may fail. -/
def rounds (f : List Iv → Option (List Iv)) : ℕ → List Iv → Option (List Iv)
  | 0, box => some box
  | n + 1, box => do litBox (← f box) (rounds f n)

/-- The bounds after the step. -/
def run : Step → List Iv → Option (List Iv)
  | skip, box => some box
  | set i e, box => do return box.set i (← e.bound box)
  | seq a b, box => do litBox (← a.run box) b.run
  | loop t s, box => do rounds s.run (← t.known box) box

theorem rounds_sound {f : List Iv → Option (List Iv)} {g : (ℕ → ℝ) → ℕ → ℝ} {P : (ℕ → ℝ) → Prop}
    (hf : ∀ {box b v}, Inside box v → f box = some b → P v ∧ Inside b (g v)) (n : ℕ) :
    ∀ {box b v}, Inside box v → rounds f n box = some b →
      (∀ round < n, P (g^[round] v)) ∧ Inside b (g^[n] v) := by
  induction n with
  | zero =>
    intro box b v hv h
    simp only [rounds, Option.some.injEq] at h
    subst h
    exact ⟨fun r hr => absurd hr (Nat.not_lt_zero r), hv⟩
  | succ n ih =>
    intro box b v hv h
    simp only [rounds, Option.bind_eq_bind, Option.bind_eq_some_iff, litBox_eq] at h
    obtain ⟨c, hc, h⟩ := h
    have k := hf hv hc
    have m := ih k.2 h
    refine ⟨fun r hr => ?_, by simpa [Function.iterate_succ_apply] using m.2⟩
    cases r with
    | zero => exact k.1
    | succ r => rw [Function.iterate_succ_apply]; exact m.1 r (by omega)

theorem run_sound (s : Step) :
    ∀ {box b : List Iv} {v : ℕ → ℝ}, Inside box v → s.run box = some b → s.Fine v ∧ Inside b (s.exec v) := by
  induction s with
  | skip => intro box b v hv h; simp only [run, Option.some.injEq] at h; subst h; exact ⟨trivial, hv⟩
  | set i e =>
    intro box b v hv h
    simp only [run, Option.bind_eq_bind, Option.bind_eq_some_iff, Option.pure_def, Option.some.injEq] at h
    obtain ⟨a, ha, rfl⟩ := h
    have k := e.bound_sound hv ha
    refine ⟨k.1, ?_⟩
    intro j c hc
    rw [List.getElem?_set] at hc
    by_cases hij : i = j
    · subst hij
      simp only [ite_true] at hc
      split at hc
      · simp only [Option.some.injEq] at hc
        subst hc
        simpa [exec] using k.2
      · cases hc
    · rw [ite_eq_right hij] at hc
      simpa [exec, Ne.symm hij] using hv j c hc
  | seq p q ihp ihq =>
    intro box b v hv h
    simp only [run, Option.bind_eq_bind, Option.bind_eq_some_iff, litBox_eq] at h
    obtain ⟨c, hc, h⟩ := h
    have k := ihp hv hc
    have m := ihq k.2 h
    exact ⟨⟨k.1, m.1⟩, m.2⟩
  | loop t s ih =>
    intro box b v hv h
    simp only [run, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
    obtain ⟨n, hn, h⟩ := h
    have e := Times.known_sound hv hn
    have k := rounds_sound (P := s.Fine) (g := s.exec) (fun hv' h' => ih hv' h') n hv h
    simp only [Fine, exec, e]
    exact k

end Step

/-- Two iterations that keep step with each other. -/
theorem iterate_same {α β : Type*} {f : α → α} {g : β → β} {J : α → β → Prop} (h : ∀ w s, J w s → J (f w) (g s))
    {v : α} {t : β} (h0 : J v t) (n : ℕ) : J (f^[n] v) (g^[n] t) := by
  induction n with
  | zero => exact h0
  | succ n ih => rw [Function.iterate_succ_apply', Function.iterate_succ_apply']; exact h _ _ ih

/-- A rule about what is there after a step. -/
structure Program where
  step : Step
  rule : Rule

/-- Every formula on the way exists, and the rule holds at the end. -/
def Program.Holds (v : ℕ → ℝ) (p : Program) : Prop := p.step.Fine v ∧ p.rule.Holds (p.step.exec v)

/-- The first step, and what is left of the program after it. -/
theorem Program.Holds.peel {a b : Step} {r : Rule} {v : ℕ → ℝ} (h : Program.Holds v ⟨.seq a b, r⟩) :
    a.Fine v ∧ Program.Holds (a.exec v) ⟨b, r⟩ := ⟨h.1.1, h.1.2, h.2⟩

/-! ### All numbers of rounds at once

Where a loop runs `n` times for an input `n`, the states after 1, 2, 3, ... rounds are met one after the other. So the
rest of the program is looked at in passing, for each `n`, and nothing is carried out twice. -/

/-- The step gives no new value to slot `i`. -/
def Step.keeps (i : ℕ) : Step → Bool
  | .skip => true
  | .set j _ => decide (j ≠ i)
  | .seq a b => a.keeps i && b.keeps i
  | .loop _ s => s.keeps i

theorem Step.exec_keeps {i : ℕ} (s : Step) : ∀ {v : ℕ → ℝ}, s.keeps i = true → s.exec v i = v i := by
  induction s with
  | skip => intro v _; rfl
  | set j e =>
    intro v h
    simp only [Step.keeps, decide_eq_true_eq] at h
    simp [Step.exec, Ne.symm h]
  | seq a b iha ihb =>
    intro v h
    simp only [Step.keeps, Bool.and_eq_true] at h
    simp only [Step.exec]
    rw [ihb h.2, iha h.1]
  | loop t s ih =>
    intro v h
    simp only [Step.keeps] at h
    simp only [Step.exec]
    generalize t.count v = n
    induction n with
    | zero => rfl
    | succ n ihn => rw [Function.iterate_succ_apply', ih h, ihn]

/-- `n` as an interval. -/
def natural (n : ℕ) : Iv := Iv.at' (n * one)

theorem has_natural (n : ℕ) : (natural n).Has (n : ℝ) := by
  constructor <;> simp [natural, Iv.at']

/-- From the state after `k` rounds: the rest `g` is right for each number of rounds from `k` on, `m` of them. -/
def sweep (f : List Iv → Option (List Iv)) (g : List Iv → Bool) (i low : ℕ) : ℕ → ℕ → List Iv → Bool
  | 0, _, _ => true
  | m + 1, k, box =>
    (if low ≤ k then g (box.set i (natural k)) else true) &&
      (if m = 0 then true else
        match f box with
        | some c => litNat (k + 1) fun k => litBox c (sweep f g i low m k)
        | none => false)

theorem sweep_sound {s : Step} {g : List Iv → Bool} {i low : ℕ} {P Q : (ℕ → ℝ) → Prop} {n : ℕ}
    (hs : ∀ v, Q v → Q (s.exec v)) (hn : ∀ v, Q v → v i = n) (hlow : low ≤ n)
    (hg : ∀ {box v}, Inside box v → Q v → g box = true → P v) (m : ℕ) :
    ∀ {k : ℕ} {box : List Iv} {v : ℕ → ℝ}, Inside box v → Q v → k ≤ n → n < k + m →
      sweep s.run g i low m k box = true →
      (∀ round < n - k, s.Fine (s.exec^[round] v)) ∧ P (s.exec^[n - k] v) := by
  induction m with
  | zero => intro k box v _ _ h1 h2; omega
  | succ m ih =>
    intro k box v hv hq h1 h2 h
    simp only [sweep, Bool.and_eq_true, litBox_eq, litNat_eq] at h
    rcases Nat.eq_or_lt_of_le h1 with e | e
    · subst e
      rw [ite_eq_left hlow] at h
      have inside : Inside (box.set i (natural k)) v := by
        intro j a ha
        rw [List.getElem?_set] at ha
        by_cases hij : i = j
        · subst hij
          simp only [ite_true] at ha
          split at ha
          · simp only [Option.some.injEq] at ha; subst ha; rw [hn v hq]; exact has_natural k
          · cases ha
        · rw [ite_eq_right hij] at ha; exact hv j a ha
      simp only [Nat.sub_self]
      exact ⟨fun r hr => absurd hr (Nat.not_lt_zero r), hg inside hq h.1⟩
    · have hm : m ≠ 0 := by omega
      rw [ite_eq_right hm] at h
      have h := h.2
      split at h
      · rename_i c hc
        have r := s.run_sound hv hc
        have k' := ih r.2 (hs v hq) e (by omega) h
        have e' : n - k = (n - (k + 1)) + 1 := by omega
        rw [e']
        refine ⟨fun round hr => ?_, by rw [Function.iterate_succ_apply]; exact k'.2⟩
        cases round with
        | zero => exact r.1
        | succ round => rw [Function.iterate_succ_apply]; exact k'.1 round (by omega)
      · cases h

/-- A loop whose number of rounds is a whole input that is not the same on all of the box: the input, one round, the
least and the largest number. -/
def Step.open? (whole : List Bool) (box : List Iv) : Step → Option (ℕ × Step × ℕ × ℕ)
  | .loop (.of (.var i)) s =>
    match box[i]? with
    | some side =>
      if side.lo ≠ side.hi ∧ 0 ≤ side.lo ∧ whole[i]? = some true then
        some (i, s, (side.lo / one).toNat, (side.hi / one).toNat)
      else none
    | none => none
  | _ => none

theorem Step.open?_eq {whole : List Bool} {box : List Iv} {a s : Step} {i low high : ℕ}
    (h : a.open? whole box = some (i, s, low, high)) :
    a = .loop (.of (.var i)) s ∧ ∃ side : Iv, box[i]? = some side ∧ 0 ≤ side.lo ∧ whole[i]? = some true ∧
      low = (side.lo / one).toNat ∧ high = (side.hi / one).toNat := by
  unfold Step.open? at h
  split at h
  · split at h
    · rename_i side hside
      split at h
      · rename_i hc
        simp only [Option.some.injEq, Prod.mk.injEq] at h
        obtain ⟨rfl, rfl, rfl, rfl⟩ := h
        exact ⟨rfl, side, hside, hc.2.1, hc.2.2, rfl, rfl⟩
      · cases h
    · cases h
  · cases h

/-- Carry out the steps from left to right, a loop with an open number of rounds for all of them, and then look at the
rule. -/
def finish (whole : List Bool) (r : Rule) : Step → List Iv → Bool
  | .skip, box => r.onBox box
  | .set i e, box => match (Step.set i e).run box with
    | some b => r.onBox b
    | none => false
  | .loop t s, box => match (Step.loop t s).run box with
    | some b => r.onBox b
    | none => false
  | .seq a b, box =>
    whole.zipIdx.all (fun w => !w.1 || a.keeps w.2) &&
      match a.open? whole box with
      | some (i, s, low, high) => sweep s.run (finish whole r b) i low (high + 1) 0 box
      | none =>
        match a.run box with
        | some c => litBox c (finish whole r b)
        | none => false

theorem whole_kept {whole : List Bool} {v w : ℕ → ℝ} {f : ℕ → Bool} (hw : Whole whole v)
    (h : whole.zipIdx.all (fun w => !w.1 || f w.2) = true) (hf : ∀ i, f i = true → w i = v i) : Whole whole w := by
  intro i hi
  rw [List.all_eq_true] at h
  have m : (true, i) ∈ whole.zipIdx := by
    rw [List.mem_zipIdx_iff_getElem?]; exact hi
  have k := h _ m
  simp only [Bool.not_true, Bool.false_or] at k
  rw [hf i k]
  exact hw i hi

theorem finish_sound (whole : List Bool) (r : Rule) (s : Step) :
    ∀ {box : List Iv} {v : ℕ → ℝ}, Inside box v → Whole whole v → finish whole r s box = true →
      Program.Holds v ⟨s, r⟩ := by
  have plain : ∀ (s : Step) {box : List Iv} {v : ℕ → ℝ}, Inside box v →
      (match s.run box with | some b => r.onBox b | none => false) = true → Program.Holds v ⟨s, r⟩ := by
    intro s box v hv h
    split at h
    · rename_i b hb
      have k := s.run_sound hv hb
      exact ⟨k.1, r.onBox_sound k.2 h⟩
    · cases h
  induction s with
  | skip => intro box v hv _ h; exact ⟨trivial, r.onBox_sound hv h⟩
  | set i e => intro box v hv _ h; exact plain _ hv h
  | loop t s _ => intro box v hv _ h; exact plain _ hv h
  | seq a b _ ih =>
    intro box v hv hw h
    simp only [finish, Bool.and_eq_true, litBox_eq] at h
    obtain ⟨hk, h⟩ := h
    split at h
    · rename_i i s low high ho
      obtain ⟨rfl, side, hside, h0, hwi, rfl, rfl⟩ := Step.open?_eq ho
      have hone := one_pos
      have hi := hv i side hside
      obtain ⟨z, hz⟩ := hw i hwi
      rw [hz] at hi
      have lo : side.lo ≤ z * one := by exact_mod_cast hi.1
      have up : z * one ≤ side.hi := by exact_mod_cast hi.2
      have lo' : side.lo / one ≤ z := Int.ediv_le_of_le_mul Iv.one_pos' lo
      have up' : z ≤ side.hi / one := Int.le_ediv_of_mul_le Iv.one_pos' up
      have z0 : 0 ≤ z := (Int.ediv_nonneg h0 Iv.one_pos'.le).trans lo'
      have hn : v i = (z.toNat : ℝ) := by
        rw [hz]; exact_mod_cast (Int.toNat_of_nonneg z0).symm
      have count : Times.count v (.of (.var i)) = z.toNat := by simp [Times.count, Ex.eval, hn]
      have key := sweep_sound (P := fun v => Program.Holds v ⟨b, r⟩) (n := z.toNat)
        (Q := fun u => Whole whole u ∧ u i = (z.toNat : ℝ))
        (fun u hu => ⟨whole_kept hu.1 hk fun j hj => s.exec_keeps hj, by
          have := whole_kept (w := s.exec u) hu.1 hk fun j hj => s.exec_keeps hj
          rw [List.all_eq_true] at hk
          have m : (true, i) ∈ whole.zipIdx := by rw [List.mem_zipIdx_iff_getElem?]; exact hwi
          have k := hk _ m
          simp only [Bool.not_true, Bool.false_or] at k
          rw [s.exec_keeps k]; exact hu.2⟩)
        (fun u hu => hu.2) (by omega) (fun hv' hq h' => ih hv' hq.1 h') _ hv ⟨hw, hn⟩ (Nat.zero_le _) (by omega) h
      simp only [Nat.sub_zero] at key
      refine ⟨⟨?_, ?_⟩, ?_⟩
      · show ∀ round < Times.count v _, _
        rw [count]; exact key.1
      · show b.Fine (s.exec^[Times.count v _] v)
        rw [count]; exact key.2.1
      · show r.Holds (b.exec (s.exec^[Times.count v _] v))
        rw [count]; exact key.2.2
    · split at h
      · rename_i c hc
        have k := a.run_sound hv hc
        have m := ih k.2 (whole_kept hw hk fun i hi => a.exec_keeps hi) h
        exact ⟨⟨k.1, m.1⟩, m.2⟩
      · cases h

/-- What the checker accepts is true. It may halve the box `n` times in a row. -/
theorem Program.bySearch (p : Program) (n : ℕ) {box : List Iv} {whole : List Bool} {v : ℕ → ℝ} (hv : Inside box v)
    (hw : Whole whole v) (h : search (finish whole p.rule p.step) whole n box = true) : p.Holds v :=
  search_sound (P := fun v => p.Holds v) (fun hv hw h => finish_sound whole p.rule p.step hv hw h) hw n hv h

end Aporia
