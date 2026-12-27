/-
Cassini's identity for the Fibonacci numbers: F(n + 1)² - F(n + 1)·F(n) - F(n)² is 1 and -1 in turn

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CassiniIdentity

/-- `error <= 0` -/
def Rule1 (n : ℕ) : Prop :=
  let fibonacci : ℝ := 0
  let next : ℝ := 1
  let sign : ℝ := 1
  let state' : ℝ × ℝ × ℝ := (fun state' : ℝ × ℝ × ℝ =>
      let fibonacci : ℝ := state'.1
      let next : ℝ := state'.2.1
      let sign : ℝ := state'.2.2
      let after : ℝ := fibonacci + next
      let fibonacci : ℝ := next
      let next : ℝ := after
      let sign : ℝ := -sign
      (fibonacci, next, sign))^[n] (fibonacci, next, sign)
  let fibonacci : ℝ := state'.1
  let next : ℝ := state'.2.1
  let sign : ℝ := state'.2.2
  let error : ℝ := |next * next - next * fibonacci - fibonacci * fibonacci - sign|
  error ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (0 : ℕ) 30, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_4 : Step :=
  .seq (.set 4 (.add (.var 1) (.var 2)))
  (.seq (.set 1 (.var 2))
  (.seq (.set 2 (.var 4))
  (.seq (.set 3 (.neg (.var 3)))
  (.skip))))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_4)
      (.seq (.set 5 (.abs (.sub (.sub (.sub (.mul (.var 2) (.var 2)) (.mul (.var 2) (.var 1))) (.mul (.var 1) (.var 1))) (.var 3))))
      (.skip))))),
     Rule.le
      (.var 5)
      (.num 0 0 1 (by norm_num))⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0, 0]) Program1) :
  let fibonacci : ℝ := 0
  let next : ℝ := 1
  let sign : ℝ := 1
  let state' : ℝ × ℝ × ℝ := (fun state' : ℝ × ℝ × ℝ =>
      let fibonacci : ℝ := state'.1
      let next : ℝ := state'.2.1
      let sign : ℝ := state'.2.2
      let after : ℝ := fibonacci + next
      let fibonacci : ℝ := next
      let next : ℝ := after
      let sign : ℝ := -sign
      (fibonacci, next, sign))^[n] (fibonacci, next, sign)
  let fibonacci : ℝ := state'.1
  let next : ℝ := state'.2.1
  let sign : ℝ := state'.2.2
  let error : ℝ := |next * next - next * fibonacci - fibonacci * fibonacci - sign|
  error ≤ 0 := by
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro fibonacci
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = fibonacci := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro next
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = fibonacci := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = next := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro sign
  generalize hw : Step.exec (Step.set _ _) w2 = w3 at h
  have x0_3 : w3 0 = (n : ℝ) := by rw [← hw]; exact x0_2
  have x1_3 : w3 1 = fibonacci := by rw [← hw]; exact x1_2
  have x2_3 : w3 2 = next := by rw [← hw]; exact x2_2
  have x3_3 : w3 3 = sign := by
    rw [← hw]
    show Ex.eval w2 _ = _
    simp only [Ex.eval, x0_2, x1_2, x2_2] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w3 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_3, x1_3, x2_3, x3_3]
  have key := iterate_same (f := Step.exec Body1_4)
    (g := fun state' : ℝ × ℝ × ℝ =>
        let fibonacci : ℝ := state'.1
        let next : ℝ := state'.2.1
        let sign : ℝ := state'.2.2
        let after : ℝ := fibonacci + next
        let fibonacci : ℝ := next
        let next : ℝ := after
        let sign : ℝ := -sign
        (fibonacci, next, sign))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2.1 ∧ u 3 = s.2.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_4, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w3) (t := (fibonacci, next, sign)) ⟨x0_3, x1_3, x2_3, x3_3⟩
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_4) w3 = (Step.exec Body1_4)^[n] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key n
  generalize (Step.exec Body1_4)^[n] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  intro fibonacci next sign
  have x1_103 : w103 1 = fibonacci := y1
  have x2_103 : w103 2 = next := y2
  have x3_103 : w103 3 = sign := y3
  obtain ⟨f, h⟩ := h.peel
  intro error
  generalize hw : Step.exec (Step.set _ _) w103 = w104 at h
  have x0_104 : w104 0 = (n : ℝ) := by rw [← hw]; exact x0_103
  have x1_104 : w104 1 = fibonacci := by rw [← hw]; exact x1_103
  have x2_104 : w104 2 = next := by rw [← hw]; exact x2_103
  have x3_104 : w104 3 = sign := by rw [← hw]; exact x3_103
  have x5_104 : w104 5 = error := by
    rw [← hw]
    show Ex.eval w103 _ = _
    simp only [Ex.eval, x0_103, x1_103, x2_103, x3_103] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_104, x1_104, x2_104, x3_104, x5_104] using r.2.2

theorem claim1 : ∀ n ∈ Set.Icc (0 : ℕ) 30, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (0) (30) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil))))))
      (by decide +kernel)

end Aporia.CassiniIdentity
