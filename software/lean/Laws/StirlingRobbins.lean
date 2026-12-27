/-
Stirling's formula with Robbins' bounds: ln n! lies between Stirling's value plus 1/(12n + 1) and plus 1/(12n)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.StirlingRobbins

/-- `rest < 1/12*n` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let log_factorial : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let log_factorial : ℝ := state'.2
        let k : ℝ := k + 1
        let log_factorial : ℝ := log_factorial + Real.log k
        (k, log_factorial))^[round] (k, log_factorial)
    let k : ℝ := state'.1
    let log_factorial : ℝ := state'.2
    let k : ℝ := k + 1
    0 < k) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let log_factorial : ℝ := state'.2
      let k : ℝ := k + 1
      let log_factorial : ℝ := log_factorial + Real.log k
      (k, log_factorial))^[n] (k, log_factorial)
  let k : ℝ := state'.1
  let log_factorial : ℝ := state'.2
  0 < 2 * Real.pi * (n : ℝ) ∧
  0 < (n : ℝ) ∧
  let stirling : ℝ := 0.5 * Real.log (2 * Real.pi * (n : ℝ)) + (n : ℝ) * Real.log (n : ℝ) - (n : ℝ)
  let rest : ℝ := log_factorial - stirling
  12 * (n : ℝ) ≠ 0 ∧
  rest < 1 / (12 * (n : ℝ))

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 60, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.log (.var 1))))
  (.skip))

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 60, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.seq (.set 3 (.sub (.add (.mul (.num 0.5 5 10 (by norm_num)) (.log (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.var 0)))) (.mul (.var 0) (.log (.var 0)))) (.var 0)))
      (.seq (.set 4 (.sub (.var 2) (.var 3)))
      (.skip))))),
     Rule.lt
      (.var 4)
      (.div (.num 1 1 1 (by norm_num)) (.mul (.num 12 12 1 (by norm_num)) (.var 0)))⟩
    (.cutWhole 0 30 (.cutWhole 0 15 (.cutWhole 0 8 (.cutWhole 0 4 (.cutWhole 0 2 (.cutWhole 0 1 (.leaf 6) (.leaf 6)) (.cutWhole 0 3 (.leaf 6) (.leaf 6))) (.cutWhole 0 6 (.cutWhole 0 5 (.leaf 6) (.leaf 6)) (.cutWhole 0 7 (.leaf 6) (.leaf 6)))) (.cutWhole 0 12 (.cutWhole 0 10 (.cutWhole 0 9 (.leaf 6) (.leaf 6)) (.cutWhole 0 11 (.leaf 6) (.leaf 6))) (.cutWhole 0 14 (.cutWhole 0 13 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 23 (.cutWhole 0 19 (.cutWhole 0 17 (.cutWhole 0 16 (.leaf 6) (.leaf 6)) (.cutWhole 0 18 (.leaf 6) (.leaf 6))) (.cutWhole 0 21 (.cutWhole 0 20 (.leaf 6) (.leaf 6)) (.cutWhole 0 22 (.leaf 6) (.leaf 6)))) (.cutWhole 0 27 (.cutWhole 0 25 (.cutWhole 0 24 (.leaf 6) (.leaf 6)) (.cutWhole 0 26 (.leaf 6) (.leaf 6))) (.cutWhole 0 29 (.cutWhole 0 28 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 45 (.cutWhole 0 38 (.cutWhole 0 34 (.cutWhole 0 32 (.cutWhole 0 31 (.leaf 6) (.leaf 6)) (.cutWhole 0 33 (.leaf 6) (.leaf 6))) (.cutWhole 0 36 (.cutWhole 0 35 (.leaf 6) (.leaf 6)) (.cutWhole 0 37 (.leaf 6) (.leaf 6)))) (.cutWhole 0 42 (.cutWhole 0 40 (.cutWhole 0 39 (.leaf 6) (.leaf 6)) (.cutWhole 0 41 (.leaf 6) (.leaf 6))) (.cutWhole 0 44 (.cutWhole 0 43 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 53 (.cutWhole 0 49 (.cutWhole 0 47 (.cutWhole 0 46 (.leaf 6) (.leaf 6)) (.cutWhole 0 48 (.leaf 6) (.leaf 6))) (.cutWhole 0 51 (.cutWhole 0 50 (.leaf 6) (.leaf 6)) (.cutWhole 0 52 (.leaf 6) (.leaf 6)))) (.cutWhole 0 57 (.cutWhole 0 55 (.cutWhole 0 54 (.leaf 6) (.leaf 6)) (.cutWhole 0 56 (.leaf 6) (.leaf 6))) (.cutWhole 0 59 (.cutWhole 0 58 (.leaf 6) (.leaf 6)) (.leaf 6))))))
    (box := [side (1) (60) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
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
  intro log_factorial
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = log_factorial := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let log_factorial : ℝ := state'.2
        let k : ℝ := k + 1
        let log_factorial : ℝ := log_factorial + Real.log k
        (k, log_factorial))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, log_factorial)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body1_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k log_factorial
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = log_factorial := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = log_factorial := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k log_factorial
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = log_factorial := y2
  obtain ⟨f, h⟩ := h.peel
  refine ⟨by simpa only [Ex.eval, x0_102, x1_102, x2_102] using f.1.1.2.2, ?_⟩
  refine ⟨by simpa only [Ex.eval, x0_102, x1_102, x2_102] using f.1.2.2.2, ?_⟩
  intro stirling
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = log_factorial := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = stirling := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro rest
  generalize hw : Step.exec (Step.set _ _) w103 = w104 at h
  have x0_104 : w104 0 = (n : ℝ) := by rw [← hw]; exact x0_103
  have x1_104 : w104 1 = k := by rw [← hw]; exact x1_103
  have x2_104 : w104 2 = log_factorial := by rw [← hw]; exact x2_103
  have x3_104 : w104 3 = stirling := by rw [← hw]; exact x3_103
  have x4_104 : w104 4 = rest := by
    rw [← hw]
    show Ex.eval w103 _ = _
    simp only [Ex.eval, x0_103, x1_103, x2_103, x3_103] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_104, x1_104, x2_104, x3_104, x4_104] using r.2.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_104, x1_104, x2_104, x3_104, x4_104] using r.2.2

/-- `rest > 1/12*n+1` -/
def Rule2 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let log_factorial : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let log_factorial : ℝ := state'.2
        let k : ℝ := k + 1
        let log_factorial : ℝ := log_factorial + Real.log k
        (k, log_factorial))^[round] (k, log_factorial)
    let k : ℝ := state'.1
    let log_factorial : ℝ := state'.2
    let k : ℝ := k + 1
    0 < k) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let log_factorial : ℝ := state'.2
      let k : ℝ := k + 1
      let log_factorial : ℝ := log_factorial + Real.log k
      (k, log_factorial))^[n] (k, log_factorial)
  let k : ℝ := state'.1
  let log_factorial : ℝ := state'.2
  0 < 2 * Real.pi * (n : ℝ) ∧
  0 < (n : ℝ) ∧
  let stirling : ℝ := 0.5 * Real.log (2 * Real.pi * (n : ℝ)) + (n : ℝ) * Real.log (n : ℝ) - (n : ℝ)
  let rest : ℝ := log_factorial - stirling
  12 * (n : ℝ) + 1 ≠ 0 ∧
  rest > 1 / (12 * (n : ℝ) + 1)

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 60, Rule2 n

/-- One round of the loop, for the checker. -/
noncomputable def Body2_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.log (.var 1))))
  (.skip))

theorem claim2 : ∀ n ∈ Set.Icc (1 : ℕ) 60, Rule2 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body2_3)
      (.seq (.set 3 (.sub (.add (.mul (.num 0.5 5 10 (by norm_num)) (.log (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.var 0)))) (.mul (.var 0) (.log (.var 0)))) (.var 0)))
      (.seq (.set 4 (.sub (.var 2) (.var 3)))
      (.skip))))),
     Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.add (.mul (.num 12 12 1 (by norm_num)) (.var 0)) (.num 1 1 1 (by norm_num))))
      (.var 4)⟩
    (.cutWhole 0 30 (.cutWhole 0 15 (.cutWhole 0 8 (.cutWhole 0 4 (.cutWhole 0 2 (.cutWhole 0 1 (.leaf 6) (.leaf 6)) (.cutWhole 0 3 (.leaf 6) (.leaf 6))) (.cutWhole 0 6 (.cutWhole 0 5 (.leaf 6) (.leaf 6)) (.cutWhole 0 7 (.leaf 6) (.leaf 6)))) (.cutWhole 0 12 (.cutWhole 0 10 (.cutWhole 0 9 (.leaf 6) (.leaf 6)) (.cutWhole 0 11 (.leaf 6) (.leaf 6))) (.cutWhole 0 14 (.cutWhole 0 13 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 23 (.cutWhole 0 19 (.cutWhole 0 17 (.cutWhole 0 16 (.leaf 6) (.leaf 6)) (.cutWhole 0 18 (.leaf 6) (.leaf 6))) (.cutWhole 0 21 (.cutWhole 0 20 (.leaf 6) (.leaf 6)) (.cutWhole 0 22 (.leaf 6) (.leaf 6)))) (.cutWhole 0 27 (.cutWhole 0 25 (.cutWhole 0 24 (.leaf 6) (.leaf 6)) (.cutWhole 0 26 (.leaf 6) (.leaf 6))) (.cutWhole 0 29 (.cutWhole 0 28 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 45 (.cutWhole 0 38 (.cutWhole 0 34 (.cutWhole 0 32 (.cutWhole 0 31 (.leaf 6) (.leaf 6)) (.cutWhole 0 33 (.leaf 6) (.leaf 6))) (.cutWhole 0 36 (.cutWhole 0 35 (.leaf 6) (.leaf 6)) (.cutWhole 0 37 (.leaf 6) (.leaf 6)))) (.cutWhole 0 42 (.cutWhole 0 40 (.cutWhole 0 39 (.leaf 6) (.leaf 6)) (.cutWhole 0 41 (.leaf 6) (.leaf 6))) (.cutWhole 0 44 (.cutWhole 0 43 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 53 (.cutWhole 0 49 (.cutWhole 0 47 (.cutWhole 0 46 (.leaf 6) (.leaf 6)) (.cutWhole 0 48 (.leaf 6) (.leaf 6))) (.cutWhole 0 51 (.cutWhole 0 50 (.leaf 6) (.leaf 6)) (.cutWhole 0 52 (.leaf 6) (.leaf 6)))) (.cutWhole 0 57 (.cutWhole 0 55 (.cutWhole 0 54 (.leaf 6) (.leaf 6)) (.cutWhole 0 56 (.leaf 6) (.leaf 6))) (.cutWhole 0 59 (.cutWhole 0 58 (.leaf 6) (.leaf 6)) (.leaf 6))))))
    (box := [side (1) (60) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule2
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
  intro log_factorial
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = log_factorial := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body2_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let log_factorial : ℝ := state'.2
        let k : ℝ := k + 1
        let log_factorial : ℝ := log_factorial + Real.log k
        (k, log_factorial))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body2_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, log_factorial)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body2_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k log_factorial
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = log_factorial := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = log_factorial := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body2_3) w2 = (Step.exec Body2_3)^[n] w2 := by
    show (Step.exec Body2_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body2_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k log_factorial
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = log_factorial := y2
  obtain ⟨f, h⟩ := h.peel
  refine ⟨by simpa only [Ex.eval, x0_102, x1_102, x2_102] using f.1.1.2.2, ?_⟩
  refine ⟨by simpa only [Ex.eval, x0_102, x1_102, x2_102] using f.1.2.2.2, ?_⟩
  intro stirling
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = log_factorial := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = stirling := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro rest
  generalize hw : Step.exec (Step.set _ _) w103 = w104 at h
  have x0_104 : w104 0 = (n : ℝ) := by rw [← hw]; exact x0_103
  have x1_104 : w104 1 = k := by rw [← hw]; exact x1_103
  have x2_104 : w104 2 = log_factorial := by rw [← hw]; exact x2_103
  have x3_104 : w104 3 = stirling := by rw [← hw]; exact x3_103
  have x4_104 : w104 4 = rest := by
    rw [← hw]
    show Ex.eval w103 _ = _
    simp only [Ex.eval, x0_103, x1_103, x2_103, x3_103] <;> rfl
  clear hw
  have r := h.2
  refine ⟨by simpa only [Ex.eval, Step.exec, x0_104, x1_104, x2_104, x3_104, x4_104] using r.1.2.2, ?_⟩
  simpa only [Ex.eval, Step.exec, x0_104, x1_104, x2_104, x3_104, x4_104] using r.2.2

end Aporia.StirlingRobbins
