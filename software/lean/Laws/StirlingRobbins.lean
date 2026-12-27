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

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.seq (.set 3 (.sub (.add (.mul (.num 0.5 5 10 (by norm_num)) (.log (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.var 0)))) (.mul (.var 0) (.log (.var 0)))) (.var 0)))
      (.seq (.set 4 (.sub (.var 2) (.var 3)))
      (.skip))))),
     Rule.lt
      (.var 4)
      (.div (.num 1 1 1 (by norm_num)) (.mul (.num 12 12 1 (by norm_num)) (.var 0)))⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0]) Program1) :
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
  rest < 1 / (12 * (n : ℝ)) := by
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

theorem claim1_part1 : ∀ n ∈ Set.Icc (1 : ℕ) 8, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (1) (8) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (8 : ℕ) 15, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (8) (15) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (15 : ℕ) 18, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (15) (18) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part4 : ∀ n ∈ Set.Icc (18 : ℕ) 22, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (18) (22) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part5 : ∀ n ∈ Set.Icc (22 : ℕ) 24, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (22) (24) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part6 : ∀ n ∈ Set.Icc (24 : ℕ) 26, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (24) (26) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part7 : ∀ n ∈ Set.Icc (26 : ℕ) 28, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (26) (28) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part8 : ∀ n ∈ Set.Icc (28 : ℕ) 29, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (28) (29) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part9 : ∀ n ∈ Set.Icc (29 : ℕ) 30, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (29) (30) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part10 : ∀ n ∈ Set.Icc (30 : ℕ) 31, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (30) (31) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part11 : ∀ n ∈ Set.Icc (31 : ℕ) 32, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (31) (32) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part12 : ∀ n ∈ Set.Icc (32 : ℕ) 33, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (32) (33) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part13 : ∀ n ∈ Set.Icc (33 : ℕ) 34, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (33) (34) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part14 : ∀ n ∈ Set.Icc (34 : ℕ) 35, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (34) (35) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part15 : ∀ n ∈ Set.Icc (35 : ℕ) 36, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (35) (36) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part16 : ∀ n ∈ Set.Icc (36 : ℕ) 37, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (36) (37) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part17 : ∀ n ∈ Set.Icc (37 : ℕ) 38, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (37) (38) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part18 : ∀ n ∈ Set.Icc (38 : ℕ) 39, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (38) (39) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part19 : ∀ n ∈ Set.Icc (39 : ℕ) 40, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (39) (40) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part20 : ∀ n ∈ Set.Icc (40 : ℕ) 41, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (40) (41) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part21 : ∀ n ∈ Set.Icc (41 : ℕ) 42, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (41) (42) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part22 : ∀ n ∈ Set.Icc (42 : ℕ) 43, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (42) (43) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part23 : ∀ n ∈ Set.Icc (43 : ℕ) 44, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (43) (44) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part24 : ∀ n ∈ Set.Icc (44 : ℕ) 45, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (44) (45) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part25 : ∀ n ∈ Set.Icc (45 : ℕ) 46, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (45) (46) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part26 : ∀ n ∈ Set.Icc (46 : ℕ) 47, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (46) (47) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part27 : ∀ n ∈ Set.Icc (47 : ℕ) 48, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (47) (48) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part28 : ∀ n ∈ Set.Icc (48 : ℕ) 49, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (48) (49) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part29 : ∀ n ∈ Set.Icc (49 : ℕ) 50, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (49) (50) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part30 : ∀ n ∈ Set.Icc (50 : ℕ) 51, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (50) (51) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part31 : ∀ n ∈ Set.Icc (51 : ℕ) 52, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (51) (52) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part32 : ∀ n ∈ Set.Icc (52 : ℕ) 53, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (52) (53) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part33 : ∀ n ∈ Set.Icc (53 : ℕ) 54, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (53) (54) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part34 : ∀ n ∈ Set.Icc (54 : ℕ) 55, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (54) (55) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part35 : ∀ n ∈ Set.Icc (55 : ℕ) 56, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (55) (56) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part36 : ∀ n ∈ Set.Icc (56 : ℕ) 57, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (56) (57) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part37 : ∀ n ∈ Set.Icc (57 : ℕ) 58, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (57) (58) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part38 : ∀ n ∈ Set.Icc (58 : ℕ) 59, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (58) (59) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1_part39 : ∀ n ∈ Set.Icc (59 : ℕ) 60, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (59) (60) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 60, Rule1 n := by
  intro n h0
  rcases le_total n 8 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 15 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  rcases le_total n 18 with k3 | k3
  · exact claim1_part3 n ⟨k2, k3⟩
  rcases le_total n 22 with k4 | k4
  · exact claim1_part4 n ⟨k3, k4⟩
  rcases le_total n 24 with k5 | k5
  · exact claim1_part5 n ⟨k4, k5⟩
  rcases le_total n 26 with k6 | k6
  · exact claim1_part6 n ⟨k5, k6⟩
  rcases le_total n 28 with k7 | k7
  · exact claim1_part7 n ⟨k6, k7⟩
  rcases le_total n 29 with k8 | k8
  · exact claim1_part8 n ⟨k7, k8⟩
  rcases le_total n 30 with k9 | k9
  · exact claim1_part9 n ⟨k8, k9⟩
  rcases le_total n 31 with k10 | k10
  · exact claim1_part10 n ⟨k9, k10⟩
  rcases le_total n 32 with k11 | k11
  · exact claim1_part11 n ⟨k10, k11⟩
  rcases le_total n 33 with k12 | k12
  · exact claim1_part12 n ⟨k11, k12⟩
  rcases le_total n 34 with k13 | k13
  · exact claim1_part13 n ⟨k12, k13⟩
  rcases le_total n 35 with k14 | k14
  · exact claim1_part14 n ⟨k13, k14⟩
  rcases le_total n 36 with k15 | k15
  · exact claim1_part15 n ⟨k14, k15⟩
  rcases le_total n 37 with k16 | k16
  · exact claim1_part16 n ⟨k15, k16⟩
  rcases le_total n 38 with k17 | k17
  · exact claim1_part17 n ⟨k16, k17⟩
  rcases le_total n 39 with k18 | k18
  · exact claim1_part18 n ⟨k17, k18⟩
  rcases le_total n 40 with k19 | k19
  · exact claim1_part19 n ⟨k18, k19⟩
  rcases le_total n 41 with k20 | k20
  · exact claim1_part20 n ⟨k19, k20⟩
  rcases le_total n 42 with k21 | k21
  · exact claim1_part21 n ⟨k20, k21⟩
  rcases le_total n 43 with k22 | k22
  · exact claim1_part22 n ⟨k21, k22⟩
  rcases le_total n 44 with k23 | k23
  · exact claim1_part23 n ⟨k22, k23⟩
  rcases le_total n 45 with k24 | k24
  · exact claim1_part24 n ⟨k23, k24⟩
  rcases le_total n 46 with k25 | k25
  · exact claim1_part25 n ⟨k24, k25⟩
  rcases le_total n 47 with k26 | k26
  · exact claim1_part26 n ⟨k25, k26⟩
  rcases le_total n 48 with k27 | k27
  · exact claim1_part27 n ⟨k26, k27⟩
  rcases le_total n 49 with k28 | k28
  · exact claim1_part28 n ⟨k27, k28⟩
  rcases le_total n 50 with k29 | k29
  · exact claim1_part29 n ⟨k28, k29⟩
  rcases le_total n 51 with k30 | k30
  · exact claim1_part30 n ⟨k29, k30⟩
  rcases le_total n 52 with k31 | k31
  · exact claim1_part31 n ⟨k30, k31⟩
  rcases le_total n 53 with k32 | k32
  · exact claim1_part32 n ⟨k31, k32⟩
  rcases le_total n 54 with k33 | k33
  · exact claim1_part33 n ⟨k32, k33⟩
  rcases le_total n 55 with k34 | k34
  · exact claim1_part34 n ⟨k33, k34⟩
  rcases le_total n 56 with k35 | k35
  · exact claim1_part35 n ⟨k34, k35⟩
  rcases le_total n 57 with k36 | k36
  · exact claim1_part36 n ⟨k35, k36⟩
  rcases le_total n 58 with k37 | k37
  · exact claim1_part37 n ⟨k36, k37⟩
  rcases le_total n 59 with k38 | k38
  · exact claim1_part38 n ⟨k37, k38⟩
  exact claim1_part39 n ⟨k38, h0.2⟩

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

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program2 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body2_3)
      (.seq (.set 3 (.sub (.add (.mul (.num 0.5 5 10 (by norm_num)) (.log (.mul (.mul (.num 2 2 1 (by norm_num)) .pi) (.var 0)))) (.mul (.var 0) (.log (.var 0)))) (.var 0)))
      (.seq (.set 4 (.sub (.var 2) (.var 3)))
      (.skip))))),
     Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.add (.mul (.num 12 12 1 (by norm_num)) (.var 0)) (.num 1 1 1 (by norm_num))))
      (.var 4)⟩

theorem meaning2 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0]) Program2) :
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
  rest > 1 / (12 * (n : ℝ) + 1) := by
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

theorem claim2_part1 : ∀ n ∈ Set.Icc (1 : ℕ) 8, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (1) (8) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part2 : ∀ n ∈ Set.Icc (8 : ℕ) 15, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (8) (15) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part3 : ∀ n ∈ Set.Icc (15 : ℕ) 18, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (15) (18) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part4 : ∀ n ∈ Set.Icc (18 : ℕ) 22, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (18) (22) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part5 : ∀ n ∈ Set.Icc (22 : ℕ) 24, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (22) (24) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part6 : ∀ n ∈ Set.Icc (24 : ℕ) 26, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (24) (26) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part7 : ∀ n ∈ Set.Icc (26 : ℕ) 28, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (26) (28) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part8 : ∀ n ∈ Set.Icc (28 : ℕ) 29, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (28) (29) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part9 : ∀ n ∈ Set.Icc (29 : ℕ) 30, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (29) (30) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part10 : ∀ n ∈ Set.Icc (30 : ℕ) 31, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (30) (31) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part11 : ∀ n ∈ Set.Icc (31 : ℕ) 32, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (31) (32) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part12 : ∀ n ∈ Set.Icc (32 : ℕ) 33, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (32) (33) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part13 : ∀ n ∈ Set.Icc (33 : ℕ) 34, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (33) (34) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part14 : ∀ n ∈ Set.Icc (34 : ℕ) 35, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (34) (35) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part15 : ∀ n ∈ Set.Icc (35 : ℕ) 36, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (35) (36) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part16 : ∀ n ∈ Set.Icc (36 : ℕ) 37, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (36) (37) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part17 : ∀ n ∈ Set.Icc (37 : ℕ) 38, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (37) (38) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part18 : ∀ n ∈ Set.Icc (38 : ℕ) 39, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (38) (39) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part19 : ∀ n ∈ Set.Icc (39 : ℕ) 40, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (39) (40) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part20 : ∀ n ∈ Set.Icc (40 : ℕ) 41, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (40) (41) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part21 : ∀ n ∈ Set.Icc (41 : ℕ) 42, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (41) (42) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part22 : ∀ n ∈ Set.Icc (42 : ℕ) 43, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (42) (43) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part23 : ∀ n ∈ Set.Icc (43 : ℕ) 44, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (43) (44) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part24 : ∀ n ∈ Set.Icc (44 : ℕ) 45, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (44) (45) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part25 : ∀ n ∈ Set.Icc (45 : ℕ) 46, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (45) (46) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part26 : ∀ n ∈ Set.Icc (46 : ℕ) 47, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (46) (47) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part27 : ∀ n ∈ Set.Icc (47 : ℕ) 48, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (47) (48) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part28 : ∀ n ∈ Set.Icc (48 : ℕ) 49, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (48) (49) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part29 : ∀ n ∈ Set.Icc (49 : ℕ) 50, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (49) (50) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part30 : ∀ n ∈ Set.Icc (50 : ℕ) 51, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (50) (51) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part31 : ∀ n ∈ Set.Icc (51 : ℕ) 52, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (51) (52) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part32 : ∀ n ∈ Set.Icc (52 : ℕ) 53, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (52) (53) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part33 : ∀ n ∈ Set.Icc (53 : ℕ) 54, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (53) (54) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part34 : ∀ n ∈ Set.Icc (54 : ℕ) 55, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (54) (55) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part35 : ∀ n ∈ Set.Icc (55 : ℕ) 56, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (55) (56) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part36 : ∀ n ∈ Set.Icc (56 : ℕ) 57, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (56) (57) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part37 : ∀ n ∈ Set.Icc (57 : ℕ) 58, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (57) (58) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part38 : ∀ n ∈ Set.Icc (58 : ℕ) 59, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (58) (59) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2_part39 : ∀ n ∈ Set.Icc (59 : ℕ) 60, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (59) (60) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem claim2 : ∀ n ∈ Set.Icc (1 : ℕ) 60, Rule2 n := by
  intro n h0
  rcases le_total n 8 with k1 | k1
  · exact claim2_part1 n ⟨h0.1, k1⟩
  rcases le_total n 15 with k2 | k2
  · exact claim2_part2 n ⟨k1, k2⟩
  rcases le_total n 18 with k3 | k3
  · exact claim2_part3 n ⟨k2, k3⟩
  rcases le_total n 22 with k4 | k4
  · exact claim2_part4 n ⟨k3, k4⟩
  rcases le_total n 24 with k5 | k5
  · exact claim2_part5 n ⟨k4, k5⟩
  rcases le_total n 26 with k6 | k6
  · exact claim2_part6 n ⟨k5, k6⟩
  rcases le_total n 28 with k7 | k7
  · exact claim2_part7 n ⟨k6, k7⟩
  rcases le_total n 29 with k8 | k8
  · exact claim2_part8 n ⟨k7, k8⟩
  rcases le_total n 30 with k9 | k9
  · exact claim2_part9 n ⟨k8, k9⟩
  rcases le_total n 31 with k10 | k10
  · exact claim2_part10 n ⟨k9, k10⟩
  rcases le_total n 32 with k11 | k11
  · exact claim2_part11 n ⟨k10, k11⟩
  rcases le_total n 33 with k12 | k12
  · exact claim2_part12 n ⟨k11, k12⟩
  rcases le_total n 34 with k13 | k13
  · exact claim2_part13 n ⟨k12, k13⟩
  rcases le_total n 35 with k14 | k14
  · exact claim2_part14 n ⟨k13, k14⟩
  rcases le_total n 36 with k15 | k15
  · exact claim2_part15 n ⟨k14, k15⟩
  rcases le_total n 37 with k16 | k16
  · exact claim2_part16 n ⟨k15, k16⟩
  rcases le_total n 38 with k17 | k17
  · exact claim2_part17 n ⟨k16, k17⟩
  rcases le_total n 39 with k18 | k18
  · exact claim2_part18 n ⟨k17, k18⟩
  rcases le_total n 40 with k19 | k19
  · exact claim2_part19 n ⟨k18, k19⟩
  rcases le_total n 41 with k20 | k20
  · exact claim2_part20 n ⟨k19, k20⟩
  rcases le_total n 42 with k21 | k21
  · exact claim2_part21 n ⟨k20, k21⟩
  rcases le_total n 43 with k22 | k22
  · exact claim2_part22 n ⟨k21, k22⟩
  rcases le_total n 44 with k23 | k23
  · exact claim2_part23 n ⟨k22, k23⟩
  rcases le_total n 45 with k24 | k24
  · exact claim2_part24 n ⟨k23, k24⟩
  rcases le_total n 46 with k25 | k25
  · exact claim2_part25 n ⟨k24, k25⟩
  rcases le_total n 47 with k26 | k26
  · exact claim2_part26 n ⟨k25, k26⟩
  rcases le_total n 48 with k27 | k27
  · exact claim2_part27 n ⟨k26, k27⟩
  rcases le_total n 49 with k28 | k28
  · exact claim2_part28 n ⟨k27, k28⟩
  rcases le_total n 50 with k29 | k29
  · exact claim2_part29 n ⟨k28, k29⟩
  rcases le_total n 51 with k30 | k30
  · exact claim2_part30 n ⟨k29, k30⟩
  rcases le_total n 52 with k31 | k31
  · exact claim2_part31 n ⟨k30, k31⟩
  rcases le_total n 53 with k32 | k32
  · exact claim2_part32 n ⟨k31, k32⟩
  rcases le_total n 54 with k33 | k33
  · exact claim2_part33 n ⟨k32, k33⟩
  rcases le_total n 55 with k34 | k34
  · exact claim2_part34 n ⟨k33, k34⟩
  rcases le_total n 56 with k35 | k35
  · exact claim2_part35 n ⟨k34, k35⟩
  rcases le_total n 57 with k36 | k36
  · exact claim2_part36 n ⟨k35, k36⟩
  rcases le_total n 58 with k37 | k37
  · exact claim2_part37 n ⟨k36, k37⟩
  rcases le_total n 59 with k38 | k38
  · exact claim2_part38 n ⟨k37, k38⟩
  exact claim2_part39 n ⟨k38, h0.2⟩

end Aporia.StirlingRobbins
