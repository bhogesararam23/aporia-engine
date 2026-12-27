/-
Models with loops: a few assignments, some of them repeated, and a rule about what is there at the end.

The number of rounds is a number or a whole input. The checker carries out every round with bounds.
-/
import Aporia.Decide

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
  | n + 1, box => do rounds f n (← f box)

/-- The bounds after the step. -/
def run : Step → List Iv → Option (List Iv)
  | skip, box => some box
  | set i e, box => do return box.set i (← e.bound box)
  | seq a b, box => do b.run (← a.run box)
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
    simp only [rounds, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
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
    simp only [run, Option.bind_eq_bind, Option.bind_eq_some_iff] at h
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

def Program.onBox (p : Program) (box : List Iv) : Bool :=
  match p.step.run box with
  | some b => p.rule.onBox b
  | none => false

theorem Program.onBox_sound {box : List Iv} {v : ℕ → ℝ} (hv : Inside box v) (p : Program) (h : p.onBox box = true) :
    p.Holds v := by
  unfold Program.onBox at h
  split at h
  · rename_i b hb
    have k := p.step.run_sound hv hb
    exact ⟨k.1, p.rule.onBox_sound k.2 h⟩
  · cases h

/-- What the checker accepts is true. -/
theorem Program.byTree (p : Program) (t : Tree) {box : List Iv} {whole : List Bool} {v : ℕ → ℝ} (hv : Inside box v)
    (hw : Whole whole v) (h : t.check p.onBox whole box = true) : p.Holds v :=
  t.check_sound (P := fun v => p.Holds v) (fun hv h => p.onBox_sound hv h) hv hw h

end Aporia
