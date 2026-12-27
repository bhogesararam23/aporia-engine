/-
The birthday problem: among 23 people it is more likely than not that two share a birthday

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BirthdayProblem

/-- `shared >= 0.5` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let different : ℝ := 1
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let different : ℝ := state'.1
      let k : ℝ := state'.2
      let different : ℝ := different * (1 - k / 365)
      let k : ℝ := k + 1
      (different, k))^[n] (different, k)
  let different : ℝ := state'.1
  let k : ℝ := state'.2
  let shared : ℝ := 1 - different
  shared ≥ 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 50, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 2 (.mul (.var 2) (.sub (.num 1 1 1 (by norm_num)) (.div (.var 1) (.num 365 365 1 (by norm_num))))))
  (.seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.skip))

/-- The opposite of `Rule1`, with everything it needs. -/
def Broken1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let different : ℝ := 1
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let different : ℝ := state'.1
      let k : ℝ := state'.2
      let different : ℝ := different * (1 - k / 365)
      let k : ℝ := k + 1
      (different, k))^[n] (different, k)
  let different : ℝ := state'.1
  let k : ℝ := state'.2
  let shared : ℝ := 1 - different
  shared < 0.5

theorem oppositebroken1_1 : ∀ n ∈ Set.Icc (1 : ℕ) 22, Broken1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.seq (.set 3 (.sub (.num 1 1 1 (by norm_num)) (.var 2)))
      (.skip)))),
     Rule.lt
      (.var 3)
      (.num 0.5 5 10 (by norm_num))⟩
    (.cutWhole 0 11 (.cutWhole 0 6 (.cutWhole 0 3 (.cutWhole 0 2 (.cutWhole 0 1 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 5 (.cutWhole 0 4 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 9 (.cutWhole 0 8 (.cutWhole 0 7 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 10 (.leaf 6) (.leaf 6)))) (.cutWhole 0 17 (.cutWhole 0 14 (.cutWhole 0 13 (.cutWhole 0 12 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 16 (.cutWhole 0 15 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 20 (.cutWhole 0 19 (.cutWhole 0 18 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 21 (.leaf 6) (.leaf 6)))))
    (box := [side (1) (22) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
    (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
  unfold Broken1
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
  intro different
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = different := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let different : ℝ := state'.1
        let k : ℝ := state'.2
        let different : ℝ := different * (1 - k / 365)
        let k : ℝ := k + 1
        (different, k))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 2 = s.1 ∧ u 1 = s.2)
    (by
      rintro u s ⟨a0, a2, a1⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a2, a1])
    (v := w2) (t := (different, k)) ⟨x0_2, x2_2, x1_2⟩
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y2, y1⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y2 y1
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro different k
  have x2_102 : w102 2 = different := y2
  have x1_102 : w102 1 = k := y1
  obtain ⟨f, h⟩ := h.peel
  intro shared
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x2_103 : w103 2 = different := by rw [← hw]; exact x2_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x3_103 : w103 3 = shared := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x2_102, x1_102] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x2_103, x1_103, x3_103] using r.2.2

theorem broken1_1 : ∀ n ∈ Set.Icc (1 : ℕ) 22, ¬ Rule1 n := by
  intro n h1 told
  exact absurd told (not_le.2 (oppositebroken1_1 _ h1))

theorem holds1_2 : ∀ n ∈ Set.Icc (23 : ℕ) 50, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.seq (.set 3 (.sub (.num 1 1 1 (by norm_num)) (.var 2)))
      (.skip)))),
     Rule.le
      (.num 0.5 5 10 (by norm_num))
      (.var 3)⟩
    (.cutWhole 0 36 (.cutWhole 0 29 (.cutWhole 0 26 (.cutWhole 0 24 (.cutWhole 0 23 (.leaf 6) (.leaf 6)) (.cutWhole 0 25 (.leaf 6) (.leaf 6))) (.cutWhole 0 28 (.cutWhole 0 27 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 33 (.cutWhole 0 31 (.cutWhole 0 30 (.leaf 6) (.leaf 6)) (.cutWhole 0 32 (.leaf 6) (.leaf 6))) (.cutWhole 0 35 (.cutWhole 0 34 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 43 (.cutWhole 0 40 (.cutWhole 0 38 (.cutWhole 0 37 (.leaf 6) (.leaf 6)) (.cutWhole 0 39 (.leaf 6) (.leaf 6))) (.cutWhole 0 42 (.cutWhole 0 41 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 47 (.cutWhole 0 45 (.cutWhole 0 44 (.leaf 6) (.leaf 6)) (.cutWhole 0 46 (.leaf 6) (.leaf 6))) (.cutWhole 0 49 (.cutWhole 0 48 (.leaf 6) (.leaf 6)) (.leaf 6)))))
    (box := [side (23) (50) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
    (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
  unfold Rule1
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
  intro different
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = different := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let different : ℝ := state'.1
        let k : ℝ := state'.2
        let different : ℝ := different * (1 - k / 365)
        let k : ℝ := k + 1
        (different, k))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 2 = s.1 ∧ u 1 = s.2)
    (by
      rintro u s ⟨a0, a2, a1⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a2, a1])
    (v := w2) (t := (different, k)) ⟨x0_2, x2_2, x1_2⟩
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y2, y1⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y2 y1
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro different k
  have x2_102 : w102 2 = different := y2
  have x1_102 : w102 1 = k := y1
  obtain ⟨f, h⟩ := h.peel
  intro shared
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x2_103 : w103 2 = different := by rw [← hw]; exact x2_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x3_103 : w103 3 = shared := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x2_102, x1_102] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x2_103, x1_103, x3_103] using r.2.2

end Aporia.BirthdayProblem
