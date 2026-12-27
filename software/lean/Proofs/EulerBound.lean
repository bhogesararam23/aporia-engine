/-
Euler's method for x' = -x with n steps, against exp(-1)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EulerBound

/-- `error <= 1/2*n` -/
def Rule1 (n : ℕ) : Prop :=
  let euler : ℝ := 1
  (∀ round < n,
    let euler : ℝ := (fun euler : ℝ =>
        let euler : ℝ := euler - euler / (n : ℝ)
        euler)^[round] euler
    (n : ℝ) ≠ 0) ∧
  let euler : ℝ := (fun euler : ℝ =>
      let euler : ℝ := euler - euler / (n : ℝ)
      euler)^[n] euler
  let exact : ℝ := Real.exp (-1)
  let error : ℝ := |euler - exact|
  2 * (n : ℝ) ≠ 0 ∧
  error ≤ 1 / (2 * (n : ℝ))

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 40, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_2 : Step :=
  .seq (.set 1 (.sub (.var 1) (.div (.var 1) (.var 0))))
  (.skip)

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_2)
      (.seq (.set 2 (.exp (.neg (.num 1 1 1 (by norm_num)))))
      (.seq (.set 3 (.abs (.sub (.var 1) (.var 2))))
      (.skip)))),
     Rule.le
      (.var 3)
      (.div (.num 1 1 1 (by norm_num)) (.mul (.num 2 2 1 (by norm_num)) (.var 0)))⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0]) Program1) :
  let euler : ℝ := 1
  (∀ round < n,
    let euler : ℝ := (fun euler : ℝ =>
        let euler : ℝ := euler - euler / (n : ℝ)
        euler)^[round] euler
    (n : ℝ) ≠ 0) ∧
  let euler : ℝ := (fun euler : ℝ =>
      let euler : ℝ := euler - euler / (n : ℝ)
      euler)^[n] euler
  let exact : ℝ := Real.exp (-1)
  let error : ℝ := |euler - exact|
  2 * (n : ℝ) ≠ 0 ∧
  error ≤ 1 / (2 * (n : ℝ)) := by
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro euler
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = euler := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun euler : ℝ =>
        let euler : ℝ := euler - euler / (n : ℝ)
        euler)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := euler) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below euler
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = euler := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_2) w1 = (Step.exec Body1_2)^[n] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key n
  generalize (Step.exec Body1_2)^[n] w1 = w101 at h y0 y1
  clear all key count
  intro euler
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = euler := y1
  obtain ⟨f, h⟩ := h.peel
  intro exact
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = euler := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = exact := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro error
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = euler := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = exact := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = error := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem claim1_part1 : ∀ n ∈ Set.Icc (1 : ℕ) 20, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 5 (box := [side (1) (20) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (20 : ℕ) 30, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 4 (box := [side (20) (30) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (30 : ℕ) 40, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 4 (box := [side (30) (40) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 40, Rule1 n := by
  intro n h0
  rcases le_total n 20 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 30 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  exact claim1_part3 n ⟨k2, h0.2⟩

end Aporia.EulerBound
