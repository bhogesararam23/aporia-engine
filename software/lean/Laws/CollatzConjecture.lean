/-
The Collatz conjecture, for the first hundred numbers: halving an even number, and tripling an odd one and adding 1, reaches 1 within 118 steps

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CollatzConjecture

/-- `lowest <= 1` -/
def Rule1 (n : ℕ) : Prop :=
  let x : ℝ := (n : ℝ) * 1
  let lowest : ℝ := (n : ℝ) * 1
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let x : ℝ := state'.1
      let lowest : ℝ := state'.2
      let odd : ℝ := remainder x 2
      let x : ℝ := odd * (3 * x + 1) + (1 - odd) * x / 2
      let lowest : ℝ := min lowest x
      (x, lowest))^[118] (x, lowest)
  let x : ℝ := state'.1
  let lowest : ℝ := state'.2
  lowest ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 100, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 3 (.rem (.var 1) (.num 2 2 1 (by norm_num))))
  (.seq (.set 1 (.add (.mul (.var 3) (.add (.mul (.num 3 3 1 (by norm_num)) (.var 1)) (.num 1 1 1 (by norm_num)))) (.div (.mul (.sub (.num 1 1 1 (by norm_num)) (.var 3)) (.var 1)) (.num 2 2 1 (by norm_num)))))
  (.seq (.set 2 (.min (.var 2) (.var 1)))
  (.skip)))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 (times1 : ℕ) : Program :=
  ⟨.seq (.set 1 (.mul (.var 0) (.num 1 1 1 (by norm_num))))
      (.seq (.set 2 (.mul (.var 0) (.num 1 1 1 (by norm_num))))
      (.seq (.loop (.fix times1) Body1_3)
      (.skip))),
     Rule.le
      (.var 2)
      (.num 1 1 1 (by norm_num))⟩

theorem meaning1 (times1 : ℕ) (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0]) (Program1 times1)) :
  let x : ℝ := (n : ℝ) * 1
  let lowest : ℝ := (n : ℝ) * 1
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let x : ℝ := state'.1
      let lowest : ℝ := state'.2
      let odd : ℝ := remainder x 2
      let x : ℝ := odd * (3 * x + 1) + (1 - odd) * x / 2
      let lowest : ℝ := min lowest x
      (x, lowest))^[times1] (x, lowest)
  let x : ℝ := state'.1
  let lowest : ℝ := state'.2
  lowest ≤ 1 := by
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro x
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = x := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro lowest
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = x := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = lowest := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.fix times1) = times1 := by rfl
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let x : ℝ := state'.1
        let lowest : ℝ := state'.2
        let odd : ℝ := remainder x 2
        let x : ℝ := odd * (3 * x + 1) + (1 - odd) * x / 2
        let lowest : ℝ := min lowest x
        (x, lowest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (x, lowest)) ⟨x0_2, x1_2, x2_2⟩
  have all : Step.exec (Step.loop (.fix times1) Body1_3) w2 = (Step.exec Body1_3)^[times1] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key times1
  generalize (Step.exec Body1_3)^[times1] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro x lowest
  have x1_102 : w102 1 = x := y1
  have x2_102 : w102 2 = lowest := y2
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_102, x1_102, x2_102] using r.2.2

theorem claim1_part1 : ∀ n ∈ Set.Icc (1 : ℕ) 2, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (1) (2) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (2 : ℕ) 4, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (2) (4) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (4 : ℕ) 5, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (4) (5) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part4 : ∀ n ∈ Set.Icc (5 : ℕ) 7, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (5) (7) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part5 : ∀ n ∈ Set.Icc (7 : ℕ) 8, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (7) (8) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part6 : ∀ n ∈ Set.Icc (8 : ℕ) 10, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (8) (10) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part7 : ∀ n ∈ Set.Icc (10 : ℕ) 11, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (10) (11) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part8 : ∀ n ∈ Set.Icc (11 : ℕ) 13, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (11) (13) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part9 : ∀ n ∈ Set.Icc (13 : ℕ) 14, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (13) (14) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part10 : ∀ n ∈ Set.Icc (14 : ℕ) 16, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (14) (16) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part11 : ∀ n ∈ Set.Icc (16 : ℕ) 17, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (16) (17) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part12 : ∀ n ∈ Set.Icc (17 : ℕ) 19, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (17) (19) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part13 : ∀ n ∈ Set.Icc (19 : ℕ) 20, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (19) (20) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part14 : ∀ n ∈ Set.Icc (20 : ℕ) 22, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (20) (22) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part15 : ∀ n ∈ Set.Icc (22 : ℕ) 23, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (22) (23) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part16 : ∀ n ∈ Set.Icc (23 : ℕ) 25, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (23) (25) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part17 : ∀ n ∈ Set.Icc (25 : ℕ) 26, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (25) (26) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part18 : ∀ n ∈ Set.Icc (26 : ℕ) 28, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (26) (28) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part19 : ∀ n ∈ Set.Icc (28 : ℕ) 29, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (28) (29) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part20 : ∀ n ∈ Set.Icc (29 : ℕ) 31, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (29) (31) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part21 : ∀ n ∈ Set.Icc (31 : ℕ) 32, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (31) (32) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part22 : ∀ n ∈ Set.Icc (32 : ℕ) 34, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (32) (34) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part23 : ∀ n ∈ Set.Icc (34 : ℕ) 35, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (34) (35) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part24 : ∀ n ∈ Set.Icc (35 : ℕ) 37, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (35) (37) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part25 : ∀ n ∈ Set.Icc (37 : ℕ) 38, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (37) (38) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part26 : ∀ n ∈ Set.Icc (38 : ℕ) 40, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (38) (40) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part27 : ∀ n ∈ Set.Icc (40 : ℕ) 41, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (40) (41) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part28 : ∀ n ∈ Set.Icc (41 : ℕ) 43, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (41) (43) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part29 : ∀ n ∈ Set.Icc (43 : ℕ) 44, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (43) (44) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part30 : ∀ n ∈ Set.Icc (44 : ℕ) 46, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (44) (46) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part31 : ∀ n ∈ Set.Icc (46 : ℕ) 48, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (46) (48) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part32 : ∀ n ∈ Set.Icc (48 : ℕ) 50, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (48) (50) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part33 : ∀ n ∈ Set.Icc (50 : ℕ) 51, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (50) (51) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part34 : ∀ n ∈ Set.Icc (51 : ℕ) 53, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (51) (53) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part35 : ∀ n ∈ Set.Icc (53 : ℕ) 54, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (53) (54) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part36 : ∀ n ∈ Set.Icc (54 : ℕ) 56, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (54) (56) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part37 : ∀ n ∈ Set.Icc (56 : ℕ) 57, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (56) (57) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part38 : ∀ n ∈ Set.Icc (57 : ℕ) 59, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (57) (59) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part39 : ∀ n ∈ Set.Icc (59 : ℕ) 60, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (59) (60) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part40 : ∀ n ∈ Set.Icc (60 : ℕ) 62, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (60) (62) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part41 : ∀ n ∈ Set.Icc (62 : ℕ) 63, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (62) (63) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part42 : ∀ n ∈ Set.Icc (63 : ℕ) 65, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (63) (65) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part43 : ∀ n ∈ Set.Icc (65 : ℕ) 66, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (65) (66) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part44 : ∀ n ∈ Set.Icc (66 : ℕ) 68, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (66) (68) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part45 : ∀ n ∈ Set.Icc (68 : ℕ) 69, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (68) (69) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part46 : ∀ n ∈ Set.Icc (69 : ℕ) 71, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (69) (71) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part47 : ∀ n ∈ Set.Icc (71 : ℕ) 73, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (71) (73) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part48 : ∀ n ∈ Set.Icc (73 : ℕ) 75, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (73) (75) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part49 : ∀ n ∈ Set.Icc (75 : ℕ) 76, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (75) (76) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part50 : ∀ n ∈ Set.Icc (76 : ℕ) 78, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (76) (78) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part51 : ∀ n ∈ Set.Icc (78 : ℕ) 79, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (78) (79) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part52 : ∀ n ∈ Set.Icc (79 : ℕ) 81, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (79) (81) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part53 : ∀ n ∈ Set.Icc (81 : ℕ) 82, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (81) (82) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part54 : ∀ n ∈ Set.Icc (82 : ℕ) 84, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (82) (84) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part55 : ∀ n ∈ Set.Icc (84 : ℕ) 85, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (84) (85) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part56 : ∀ n ∈ Set.Icc (85 : ℕ) 87, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (85) (87) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part57 : ∀ n ∈ Set.Icc (87 : ℕ) 88, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (87) (88) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part58 : ∀ n ∈ Set.Icc (88 : ℕ) 90, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (88) (90) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part59 : ∀ n ∈ Set.Icc (90 : ℕ) 91, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (90) (91) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part60 : ∀ n ∈ Set.Icc (91 : ℕ) 93, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (91) (93) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part61 : ∀ n ∈ Set.Icc (93 : ℕ) 94, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 1 (box := [side (93) (94) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part62 : ∀ n ∈ Set.Icc (94 : ℕ) 96, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (94) (96) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part63 : ∀ n ∈ Set.Icc (96 : ℕ) 98, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (96) (98) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part64 : ∀ n ∈ Set.Icc (98 : ℕ) 100, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 2 (box := [side (98) (100) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 100, Rule1 n := by
  intro n h0
  rcases le_total n 2 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 4 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  rcases le_total n 5 with k3 | k3
  · exact claim1_part3 n ⟨k2, k3⟩
  rcases le_total n 7 with k4 | k4
  · exact claim1_part4 n ⟨k3, k4⟩
  rcases le_total n 8 with k5 | k5
  · exact claim1_part5 n ⟨k4, k5⟩
  rcases le_total n 10 with k6 | k6
  · exact claim1_part6 n ⟨k5, k6⟩
  rcases le_total n 11 with k7 | k7
  · exact claim1_part7 n ⟨k6, k7⟩
  rcases le_total n 13 with k8 | k8
  · exact claim1_part8 n ⟨k7, k8⟩
  rcases le_total n 14 with k9 | k9
  · exact claim1_part9 n ⟨k8, k9⟩
  rcases le_total n 16 with k10 | k10
  · exact claim1_part10 n ⟨k9, k10⟩
  rcases le_total n 17 with k11 | k11
  · exact claim1_part11 n ⟨k10, k11⟩
  rcases le_total n 19 with k12 | k12
  · exact claim1_part12 n ⟨k11, k12⟩
  rcases le_total n 20 with k13 | k13
  · exact claim1_part13 n ⟨k12, k13⟩
  rcases le_total n 22 with k14 | k14
  · exact claim1_part14 n ⟨k13, k14⟩
  rcases le_total n 23 with k15 | k15
  · exact claim1_part15 n ⟨k14, k15⟩
  rcases le_total n 25 with k16 | k16
  · exact claim1_part16 n ⟨k15, k16⟩
  rcases le_total n 26 with k17 | k17
  · exact claim1_part17 n ⟨k16, k17⟩
  rcases le_total n 28 with k18 | k18
  · exact claim1_part18 n ⟨k17, k18⟩
  rcases le_total n 29 with k19 | k19
  · exact claim1_part19 n ⟨k18, k19⟩
  rcases le_total n 31 with k20 | k20
  · exact claim1_part20 n ⟨k19, k20⟩
  rcases le_total n 32 with k21 | k21
  · exact claim1_part21 n ⟨k20, k21⟩
  rcases le_total n 34 with k22 | k22
  · exact claim1_part22 n ⟨k21, k22⟩
  rcases le_total n 35 with k23 | k23
  · exact claim1_part23 n ⟨k22, k23⟩
  rcases le_total n 37 with k24 | k24
  · exact claim1_part24 n ⟨k23, k24⟩
  rcases le_total n 38 with k25 | k25
  · exact claim1_part25 n ⟨k24, k25⟩
  rcases le_total n 40 with k26 | k26
  · exact claim1_part26 n ⟨k25, k26⟩
  rcases le_total n 41 with k27 | k27
  · exact claim1_part27 n ⟨k26, k27⟩
  rcases le_total n 43 with k28 | k28
  · exact claim1_part28 n ⟨k27, k28⟩
  rcases le_total n 44 with k29 | k29
  · exact claim1_part29 n ⟨k28, k29⟩
  rcases le_total n 46 with k30 | k30
  · exact claim1_part30 n ⟨k29, k30⟩
  rcases le_total n 48 with k31 | k31
  · exact claim1_part31 n ⟨k30, k31⟩
  rcases le_total n 50 with k32 | k32
  · exact claim1_part32 n ⟨k31, k32⟩
  rcases le_total n 51 with k33 | k33
  · exact claim1_part33 n ⟨k32, k33⟩
  rcases le_total n 53 with k34 | k34
  · exact claim1_part34 n ⟨k33, k34⟩
  rcases le_total n 54 with k35 | k35
  · exact claim1_part35 n ⟨k34, k35⟩
  rcases le_total n 56 with k36 | k36
  · exact claim1_part36 n ⟨k35, k36⟩
  rcases le_total n 57 with k37 | k37
  · exact claim1_part37 n ⟨k36, k37⟩
  rcases le_total n 59 with k38 | k38
  · exact claim1_part38 n ⟨k37, k38⟩
  rcases le_total n 60 with k39 | k39
  · exact claim1_part39 n ⟨k38, k39⟩
  rcases le_total n 62 with k40 | k40
  · exact claim1_part40 n ⟨k39, k40⟩
  rcases le_total n 63 with k41 | k41
  · exact claim1_part41 n ⟨k40, k41⟩
  rcases le_total n 65 with k42 | k42
  · exact claim1_part42 n ⟨k41, k42⟩
  rcases le_total n 66 with k43 | k43
  · exact claim1_part43 n ⟨k42, k43⟩
  rcases le_total n 68 with k44 | k44
  · exact claim1_part44 n ⟨k43, k44⟩
  rcases le_total n 69 with k45 | k45
  · exact claim1_part45 n ⟨k44, k45⟩
  rcases le_total n 71 with k46 | k46
  · exact claim1_part46 n ⟨k45, k46⟩
  rcases le_total n 73 with k47 | k47
  · exact claim1_part47 n ⟨k46, k47⟩
  rcases le_total n 75 with k48 | k48
  · exact claim1_part48 n ⟨k47, k48⟩
  rcases le_total n 76 with k49 | k49
  · exact claim1_part49 n ⟨k48, k49⟩
  rcases le_total n 78 with k50 | k50
  · exact claim1_part50 n ⟨k49, k50⟩
  rcases le_total n 79 with k51 | k51
  · exact claim1_part51 n ⟨k50, k51⟩
  rcases le_total n 81 with k52 | k52
  · exact claim1_part52 n ⟨k51, k52⟩
  rcases le_total n 82 with k53 | k53
  · exact claim1_part53 n ⟨k52, k53⟩
  rcases le_total n 84 with k54 | k54
  · exact claim1_part54 n ⟨k53, k54⟩
  rcases le_total n 85 with k55 | k55
  · exact claim1_part55 n ⟨k54, k55⟩
  rcases le_total n 87 with k56 | k56
  · exact claim1_part56 n ⟨k55, k56⟩
  rcases le_total n 88 with k57 | k57
  · exact claim1_part57 n ⟨k56, k57⟩
  rcases le_total n 90 with k58 | k58
  · exact claim1_part58 n ⟨k57, k58⟩
  rcases le_total n 91 with k59 | k59
  · exact claim1_part59 n ⟨k58, k59⟩
  rcases le_total n 93 with k60 | k60
  · exact claim1_part60 n ⟨k59, k60⟩
  rcases le_total n 94 with k61 | k61
  · exact claim1_part61 n ⟨k60, k61⟩
  rcases le_total n 96 with k62 | k62
  · exact claim1_part62 n ⟨k61, k62⟩
  rcases le_total n 98 with k63 | k63
  · exact claim1_part63 n ⟨k62, k63⟩
  exact claim1_part64 n ⟨k63, h0.2⟩

end Aporia.CollatzConjecture
