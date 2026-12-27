/-
The factorial: n! is finite for every n; in IEEE 754 binary64 it overflows from 171! on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.FactorialOverflow

/-- `finite(factorial)` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let factorial : ℝ := 1
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let factorial : ℝ := state'.2
      let k : ℝ := k + 1
      let factorial : ℝ := factorial * k
      (k, factorial))^[n] (k, factorial)
  let k : ℝ := state'.1
  let factorial : ℝ := state'.2
  True

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (0 : ℕ) 200, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.mul (.var 2) (.var 1)))
  (.skip))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.skip))),
     Rule.finite
      (.var 2)⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0]) Program1) :
  let k : ℝ := 0
  let factorial : ℝ := 1
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let factorial : ℝ := state'.2
      let k : ℝ := k + 1
      let factorial : ℝ := factorial * k
      (k, factorial))^[n] (k, factorial)
  let k : ℝ := state'.1
  let factorial : ℝ := state'.2
  True := by
  have x0_0 : values [(n : ℝ), 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro k
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = k := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro factorial
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = factorial := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let factorial : ℝ := state'.2
        let k : ℝ := k + 1
        let factorial : ℝ := factorial * k
        (k, factorial))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, factorial)) ⟨x0_2, x1_2, x2_2⟩
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k factorial
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = factorial := y2
  have r := h.2
  trivial

theorem claim1 : ∀ n ∈ Set.Icc (0 : ℕ) 200, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (0) (200) 1, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))
      (whole_nat n (whole_real (whole_real whole_nil)))
      (by decide +kernel)

end Aporia.FactorialOverflow
