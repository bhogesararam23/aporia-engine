/-
Euler's sum of the inverse squares (the Basel problem): 1 + 1/4 + 1/9 + … + 1/n² misses π²/6 by less than 1/n and by more than 1/(n + 1)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BaselProblem

/-- `missing < 1/n` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k * k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / (k * k)
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  let missing : ℝ := Real.pi * Real.pi / 6 - sum
  (n : ℝ) ≠ 0 ∧
  missing < 1 / (n : ℝ)

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.div (.num 1 1 1 (by norm_num)) (.mul (.var 1) (.var 1)))))
  (.skip))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.seq (.set 3 (.sub (.div (.mul .pi .pi) (.num 6 6 1 (by norm_num))) (.var 2)))
      (.skip)))),
     Rule.lt
      (.var 3)
      (.div (.num 1 1 1 (by norm_num)) (.var 0))⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0]) Program1) :
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k * k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / (k * k)
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  let missing : ℝ := Real.pi * Real.pi / 6 - sum
  (n : ℝ) ≠ 0 ∧
  missing < 1 / (n : ℝ) := by
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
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
  intro sum
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = sum := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, sum)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body1_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k sum
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = sum := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = sum := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k sum
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = sum := y2
  obtain ⟨f, h⟩ := h.peel
  intro missing
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = sum := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = missing := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (1) (300) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

/-- `missing > 1/(n+1)` -/
def Rule2 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k * k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / (k * k)
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  let missing : ℝ := Real.pi * Real.pi / 6 - sum
  (n : ℝ) + 1 ≠ 0 ∧
  missing > 1 / ((n : ℝ) + 1)

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule2 n

/-- One round of the loop, for the checker. -/
noncomputable def Body2_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.div (.num 1 1 1 (by norm_num)) (.mul (.var 1) (.var 1)))))
  (.skip))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program2 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body2_3)
      (.seq (.set 3 (.sub (.div (.mul .pi .pi) (.num 6 6 1 (by norm_num))) (.var 2)))
      (.skip)))),
     Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.add (.var 0) (.num 1 1 1 (by norm_num))))
      (.var 3)⟩

theorem meaning2 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0]) Program2) :
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k * k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / (k * k)
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  let missing : ℝ := Real.pi * Real.pi / 6 - sum
  (n : ℝ) + 1 ≠ 0 ∧
  missing > 1 / ((n : ℝ) + 1) := by
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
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
  intro sum
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = sum := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body2_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / (k * k)
        (k, sum))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body2_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, sum)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body2_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k sum
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = sum := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = sum := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body2_3) w2 = (Step.exec Body2_3)^[n] w2 := by
    show (Step.exec Body2_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body2_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k sum
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = sum := y2
  obtain ⟨f, h⟩ := h.peel
  intro missing
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = sum := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = missing := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem claim2 : ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (1) (300) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

end Aporia.BaselProblem
