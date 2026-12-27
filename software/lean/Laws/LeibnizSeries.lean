/-
Leibniz's series for π and his test for alternating series: the sum 1 - 1/3 + 1/5 - … after n terms misses π/4 by less than the next term

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LeibnizSeries

/-- `error < 1/(2*n+1)` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sign : ℝ := 1
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ × ℝ := (fun state' : ℝ × ℝ × ℝ =>
        let sum : ℝ := state'.1
        let sign : ℝ := state'.2.1
        let k : ℝ := state'.2.2
        let sum : ℝ := sum + sign / (2 * k + 1)
        let sign : ℝ := -sign
        let k : ℝ := k + 1
        (sum, sign, k))^[round] (sum, sign, k)
    let sum : ℝ := state'.1
    let sign : ℝ := state'.2.1
    let k : ℝ := state'.2.2
    2 * k + 1 ≠ 0) ∧
  let state' : ℝ × ℝ × ℝ := (fun state' : ℝ × ℝ × ℝ =>
      let sum : ℝ := state'.1
      let sign : ℝ := state'.2.1
      let k : ℝ := state'.2.2
      let sum : ℝ := sum + sign / (2 * k + 1)
      let sign : ℝ := -sign
      let k : ℝ := k + 1
      (sum, sign, k))^[n] (sum, sign, k)
  let sum : ℝ := state'.1
  let sign : ℝ := state'.2.1
  let k : ℝ := state'.2.2
  let error : ℝ := |sum - Real.pi / 4|
  2 * (n : ℝ) + 1 ≠ 0 ∧
  error < 1 / (2 * (n : ℝ) + 1)

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_4 : Step :=
  .seq (.set 3 (.add (.var 3) (.div (.var 2) (.add (.mul (.num 2 2 1 (by norm_num)) (.var 1)) (.num 1 1 1 (by norm_num))))))
  (.seq (.set 2 (.neg (.var 2)))
  (.seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.skip)))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_4)
      (.seq (.set 4 (.abs (.sub (.var 3) (.div .pi (.num 4 4 1 (by norm_num))))))
      (.skip))))),
     Rule.lt
      (.var 4)
      (.div (.num 1 1 1 (by norm_num)) (.add (.mul (.num 2 2 1 (by norm_num)) (.var 0)) (.num 1 1 1 (by norm_num))))⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0]) Program1) :
  let k : ℝ := 0
  let sign : ℝ := 1
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ × ℝ := (fun state' : ℝ × ℝ × ℝ =>
        let sum : ℝ := state'.1
        let sign : ℝ := state'.2.1
        let k : ℝ := state'.2.2
        let sum : ℝ := sum + sign / (2 * k + 1)
        let sign : ℝ := -sign
        let k : ℝ := k + 1
        (sum, sign, k))^[round] (sum, sign, k)
    let sum : ℝ := state'.1
    let sign : ℝ := state'.2.1
    let k : ℝ := state'.2.2
    2 * k + 1 ≠ 0) ∧
  let state' : ℝ × ℝ × ℝ := (fun state' : ℝ × ℝ × ℝ =>
      let sum : ℝ := state'.1
      let sign : ℝ := state'.2.1
      let k : ℝ := state'.2.2
      let sum : ℝ := sum + sign / (2 * k + 1)
      let sign : ℝ := -sign
      let k : ℝ := k + 1
      (sum, sign, k))^[n] (sum, sign, k)
  let sum : ℝ := state'.1
  let sign : ℝ := state'.2.1
  let k : ℝ := state'.2.2
  let error : ℝ := |sum - Real.pi / 4|
  2 * (n : ℝ) + 1 ≠ 0 ∧
  error < 1 / (2 * (n : ℝ) + 1) := by
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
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
  intro sign
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = sign := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro sum
  generalize hw : Step.exec (Step.set _ _) w2 = w3 at h
  have x0_3 : w3 0 = (n : ℝ) := by rw [← hw]; exact x0_2
  have x1_3 : w3 1 = k := by rw [← hw]; exact x1_2
  have x2_3 : w3 2 = sign := by rw [← hw]; exact x2_2
  have x3_3 : w3 3 = sum := by
    rw [← hw]
    show Ex.eval w2 _ = _
    simp only [Ex.eval, x0_2, x1_2, x2_2] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w3 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_3, x1_3, x2_3, x3_3]
  have key := iterate_same (f := Step.exec Body1_4)
    (g := fun state' : ℝ × ℝ × ℝ =>
        let sum : ℝ := state'.1
        let sign : ℝ := state'.2.1
        let k : ℝ := state'.2.2
        let sum : ℝ := sum + sign / (2 * k + 1)
        let sign : ℝ := -sign
        let k : ℝ := k + 1
        (sum, sign, k))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 3 = s.1 ∧ u 2 = s.2.1 ∧ u 1 = s.2.2)
    (by
      rintro u s ⟨a0, a3, a2, a1⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_4, Step.exec, Ex.eval, a0, a3, a2, a1])
    (v := w3) (t := (sum, sign, k)) ⟨x0_3, x3_3, x2_3, x1_3⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y3, y2, y1⟩ := key round
    generalize (Step.exec Body1_4)^[round] w3 = w4 at f y0 y3 y2 y1
    have x0_4 : w4 0 = (n : ℝ) := y0
    intro sum sign k
    have x3_4 : w4 3 = sum := y3
    have x2_4 : w4 2 = sign := y2
    have x1_4 : w4 1 = k := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x3_4, x2_4, x1_4] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_4) w3 = (Step.exec Body1_4)^[n] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y3, y2, y1⟩ := key n
  generalize (Step.exec Body1_4)^[n] w3 = w103 at h y0 y3 y2 y1
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  intro sum sign k
  have x3_103 : w103 3 = sum := y3
  have x2_103 : w103 2 = sign := y2
  have x1_103 : w103 1 = k := y1
  obtain ⟨f, h⟩ := h.peel
  intro error
  generalize hw : Step.exec (Step.set _ _) w103 = w104 at h
  have x0_104 : w104 0 = (n : ℝ) := by rw [← hw]; exact x0_103
  have x3_104 : w104 3 = sum := by rw [← hw]; exact x3_103
  have x2_104 : w104 2 = sign := by rw [← hw]; exact x2_103
  have x1_104 : w104 1 = k := by rw [← hw]; exact x1_103
  have x4_104 : w104 4 = error := by
    rw [← hw]
    show Ex.eval w103 _ = _
    simp only [Ex.eval, x0_103, x3_103, x2_103, x1_103] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_104, x3_104, x2_104, x1_104, x4_104] using r.2.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_104, x3_104, x2_104, x1_104, x4_104] using r.2.2

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (1) (300) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

end Aporia.LeibnizSeries
