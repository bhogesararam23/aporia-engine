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

theorem claim1_part1 : ∀ n ∈ Set.Icc (1 : ℕ) 7, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (1) (7) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (7 : ℕ) 13, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (7) (13) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (13 : ℕ) 19, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (13) (19) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part4 : ∀ n ∈ Set.Icc (19 : ℕ) 25, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (19) (25) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part5 : ∀ n ∈ Set.Icc (25 : ℕ) 31, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (25) (31) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part6 : ∀ n ∈ Set.Icc (31 : ℕ) 37, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (31) (37) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part7 : ∀ n ∈ Set.Icc (37 : ℕ) 43, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (37) (43) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part8 : ∀ n ∈ Set.Icc (43 : ℕ) 50, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (43) (50) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part9 : ∀ n ∈ Set.Icc (50 : ℕ) 56, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (50) (56) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part10 : ∀ n ∈ Set.Icc (56 : ℕ) 62, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (56) (62) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part11 : ∀ n ∈ Set.Icc (62 : ℕ) 68, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (62) (68) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part12 : ∀ n ∈ Set.Icc (68 : ℕ) 75, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (68) (75) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part13 : ∀ n ∈ Set.Icc (75 : ℕ) 81, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (75) (81) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part14 : ∀ n ∈ Set.Icc (81 : ℕ) 87, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (81) (87) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part15 : ∀ n ∈ Set.Icc (87 : ℕ) 93, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (87) (93) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part16 : ∀ n ∈ Set.Icc (93 : ℕ) 100, Rule1 n := by
  intro n h1
  exact meaning1 118 n <|
    (Program1 118).bySearch 3 (box := [side (93) (100) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 100, Rule1 n := by
  intro n h0
  rcases le_total n 7 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 13 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  rcases le_total n 19 with k3 | k3
  · exact claim1_part3 n ⟨k2, k3⟩
  rcases le_total n 25 with k4 | k4
  · exact claim1_part4 n ⟨k3, k4⟩
  rcases le_total n 31 with k5 | k5
  · exact claim1_part5 n ⟨k4, k5⟩
  rcases le_total n 37 with k6 | k6
  · exact claim1_part6 n ⟨k5, k6⟩
  rcases le_total n 43 with k7 | k7
  · exact claim1_part7 n ⟨k6, k7⟩
  rcases le_total n 50 with k8 | k8
  · exact claim1_part8 n ⟨k7, k8⟩
  rcases le_total n 56 with k9 | k9
  · exact claim1_part9 n ⟨k8, k9⟩
  rcases le_total n 62 with k10 | k10
  · exact claim1_part10 n ⟨k9, k10⟩
  rcases le_total n 68 with k11 | k11
  · exact claim1_part11 n ⟨k10, k11⟩
  rcases le_total n 75 with k12 | k12
  · exact claim1_part12 n ⟨k11, k12⟩
  rcases le_total n 81 with k13 | k13
  · exact claim1_part13 n ⟨k12, k13⟩
  rcases le_total n 87 with k14 | k14
  · exact claim1_part14 n ⟨k13, k14⟩
  rcases le_total n 93 with k15 | k15
  · exact claim1_part15 n ⟨k14, k15⟩
  exact claim1_part16 n ⟨k15, h0.2⟩

end Aporia.CollatzConjecture
