/-
The rounding of IEEE 754 binary64: adding 0.1 again and again misses n/10 by less than one part in 10¹⁴ for a hundred steps

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SumOfTenths

/-- `error <= 0.0000000000001` -/
def Rule1 (n : ℕ) : Prop :=
  let sum : ℝ := 0
  let sum : ℝ := (fun sum : ℝ =>
      let sum : ℝ := sum + 0.1
      sum)^[n] sum
  let error : ℝ := |sum - (n : ℝ) / 10|
  error ≤ 1e-13

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 100, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_2 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 0.1 1 10 (by norm_num))))
  (.skip)

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_2)
      (.seq (.set 2 (.abs (.sub (.var 1) (.div (.var 0) (.num 10 10 1 (by norm_num))))))
      (.skip))),
     Rule.le
      (.var 2)
      (.num 1e-13 1 10000000000000 (by norm_num))⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0]) Program1) :
  let sum : ℝ := 0
  let sum : ℝ := (fun sum : ℝ =>
      let sum : ℝ := sum + 0.1
      sum)^[n] sum
  let error : ℝ := |sum - (n : ℝ) / 10|
  error ≤ 1e-13 := by
  have x0_0 : values [(n : ℝ), 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro sum
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = sum := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun sum : ℝ =>
        let sum : ℝ := sum + 0.1
        sum)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := sum) ⟨x0_1, x1_1⟩
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_2) w1 = (Step.exec Body1_2)^[n] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key n
  generalize (Step.exec Body1_2)^[n] w1 = w101 at h y0 y1
  clear all key count
  intro sum
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = sum := y1
  obtain ⟨f, h⟩ := h.peel
  intro error
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = sum := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = error := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_102, x1_102, x2_102] using r.2.2

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 100, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (1) (100) 1, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))
      (whole_nat n (whole_real (whole_real whole_nil)))
      (by decide +kernel)

end Aporia.SumOfTenths
