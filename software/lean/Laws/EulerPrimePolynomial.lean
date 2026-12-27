/-
Euler's polynomial for primes: n² + n + 41 is prime for every n below 40, and not for n = 40

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EulerPrimePolynomial

/-- `smallest >= 1` -/
def Rule1 (n : ℕ) : Prop :=
  let value : ℝ := (n : ℝ) * (n : ℝ) + (n : ℝ) + 41
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < 50,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let own : ℝ := min (max (divisor - value + 1) 0) 1
        let smallest : ℝ := min smallest (max (remainder value divisor) own)
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let own : ℝ := min (max (divisor - value + 1) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let own : ℝ := min (max (divisor - value + 1) 0) 1
      let smallest : ℝ := min smallest (max (remainder value divisor) own)
      (divisor, smallest))^[50] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  smallest ≥ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (0 : ℕ) 50, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_4 : Step :=
  .seq (.set 2 (.add (.var 2) (.num 1 1 1 (by norm_num))))
  (.seq (.set 4 (.min (.max (.add (.sub (.var 2) (.var 1)) (.num 1 1 1 (by norm_num))) (.num 0 0 1 (by norm_num))) (.num 1 1 1 (by norm_num))))
  (.seq (.set 3 (.min (.var 3) (.max (.rem (.var 1) (.var 2)) (.var 4))))
  (.skip)))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 (times1 : ℕ) : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix times1) Body1_4)
      (.skip)))),
     Rule.le
      (.num 1 1 1 (by norm_num))
      (.var 3)⟩

theorem meaning1 (times1 : ℕ) (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0]) (Program1 times1)) :
  let value : ℝ := (n : ℝ) * (n : ℝ) + (n : ℝ) + 41
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < times1,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let own : ℝ := min (max (divisor - value + 1) 0) 1
        let smallest : ℝ := min smallest (max (remainder value divisor) own)
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let own : ℝ := min (max (divisor - value + 1) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let own : ℝ := min (max (divisor - value + 1) 0) 1
      let smallest : ℝ := min smallest (max (remainder value divisor) own)
      (divisor, smallest))^[times1] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  smallest ≥ 1 := by
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro value
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = value := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = value := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = divisor := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w2 = w3 at h
  have x0_3 : w3 0 = (n : ℝ) := by rw [← hw]; exact x0_2
  have x1_3 : w3 1 = value := by rw [← hw]; exact x1_2
  have x2_3 : w3 2 = divisor := by rw [← hw]; exact x2_2
  have x3_3 : w3 3 = smallest := by
    rw [← hw]
    show Ex.eval w2 _ = _
    simp only [Ex.eval, x0_2, x1_2, x2_2] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w3 (.fix times1) = times1 := by rfl
  have key := iterate_same (f := Step.exec Body1_4)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let own : ℝ := min (max (divisor - value + 1) 0) 1
        let smallest : ℝ := min smallest (max (remainder value divisor) own)
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = value ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_4, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w3) (t := (divisor, smallest)) ⟨x0_3, x1_3, x2_3, x3_3⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_4)^[round] w3 = w4 at f y0 y1 y2 y3
    have x0_4 : w4 0 = (n : ℝ) := y0
    have x1_4 : w4 1 = value := y1
    intro divisor smallest
    have x2_4 : w4 2 = divisor := y2
    have x3_4 : w4 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w4 = w5 at g
    have x0_5 : w5 0 = (n : ℝ) := by rw [← hw]; exact x0_4
    have x1_5 : w5 1 = value := by rw [← hw]; exact x1_4
    have x3_5 : w5 3 = smallest := by rw [← hw]; exact x3_4
    have x2_5 : w5 2 = divisor := by
      rw [← hw]
      show Ex.eval w4 _ = _
      simp only [Ex.eval, x0_4, x1_4, x2_4, x3_4] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro own
    generalize hw : Step.exec (Step.set _ _) w5 = w6 at g
    have x0_6 : w6 0 = (n : ℝ) := by rw [← hw]; exact x0_5
    have x1_6 : w6 1 = value := by rw [← hw]; exact x1_5
    have x3_6 : w6 3 = smallest := by rw [← hw]; exact x3_5
    have x2_6 : w6 2 = divisor := by rw [← hw]; exact x2_5
    have x4_6 : w6 4 = own := by
      rw [← hw]
      show Ex.eval w5 _ = _
      simp only [Ex.eval, x0_5, x1_5, x3_5, x2_5] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_6, x1_6, x3_6, x2_6, x4_6] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix times1) Body1_4) w3 = (Step.exec Body1_4)^[times1] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key times1
  generalize (Step.exec Body1_4)^[times1] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

/-- The steps and at their end the opposite of the rule, for the checker. -/
noncomputable abbrev ProgramOpposite1 (times1 : ℕ) : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix times1) Body1_4)
      (.skip)))),
     Rule.lt
      (.var 3)
      (.num 1 1 1 (by norm_num))⟩

theorem meaningOpposite1 (times1 : ℕ) (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0]) (ProgramOpposite1 times1)) :
  let value : ℝ := (n : ℝ) * (n : ℝ) + (n : ℝ) + 41
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < times1,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let own : ℝ := min (max (divisor - value + 1) 0) 1
        let smallest : ℝ := min smallest (max (remainder value divisor) own)
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let own : ℝ := min (max (divisor - value + 1) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let own : ℝ := min (max (divisor - value + 1) 0) 1
      let smallest : ℝ := min smallest (max (remainder value divisor) own)
      (divisor, smallest))^[times1] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  smallest < 1 := by
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro value
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = value := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = value := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = divisor := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w2 = w3 at h
  have x0_3 : w3 0 = (n : ℝ) := by rw [← hw]; exact x0_2
  have x1_3 : w3 1 = value := by rw [← hw]; exact x1_2
  have x2_3 : w3 2 = divisor := by rw [← hw]; exact x2_2
  have x3_3 : w3 3 = smallest := by
    rw [← hw]
    show Ex.eval w2 _ = _
    simp only [Ex.eval, x0_2, x1_2, x2_2] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w3 (.fix times1) = times1 := by rfl
  have key := iterate_same (f := Step.exec Body1_4)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let own : ℝ := min (max (divisor - value + 1) 0) 1
        let smallest : ℝ := min smallest (max (remainder value divisor) own)
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = value ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_4, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w3) (t := (divisor, smallest)) ⟨x0_3, x1_3, x2_3, x3_3⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_4)^[round] w3 = w4 at f y0 y1 y2 y3
    have x0_4 : w4 0 = (n : ℝ) := y0
    have x1_4 : w4 1 = value := y1
    intro divisor smallest
    have x2_4 : w4 2 = divisor := y2
    have x3_4 : w4 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w4 = w5 at g
    have x0_5 : w5 0 = (n : ℝ) := by rw [← hw]; exact x0_4
    have x1_5 : w5 1 = value := by rw [← hw]; exact x1_4
    have x3_5 : w5 3 = smallest := by rw [← hw]; exact x3_4
    have x2_5 : w5 2 = divisor := by
      rw [← hw]
      show Ex.eval w4 _ = _
      simp only [Ex.eval, x0_4, x1_4, x2_4, x3_4] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro own
    generalize hw : Step.exec (Step.set _ _) w5 = w6 at g
    have x0_6 : w6 0 = (n : ℝ) := by rw [← hw]; exact x0_5
    have x1_6 : w6 1 = value := by rw [← hw]; exact x1_5
    have x3_6 : w6 3 = smallest := by rw [← hw]; exact x3_5
    have x2_6 : w6 2 = divisor := by rw [← hw]; exact x2_5
    have x4_6 : w6 4 = own := by
      rw [← hw]
      show Ex.eval w5 _ = _
      simp only [Ex.eval, x0_5, x1_5, x3_5, x2_5] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_6, x1_6, x3_6, x2_6, x4_6] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix times1) Body1_4) w3 = (Step.exec Body1_4)^[times1] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key times1
  generalize (Step.exec Body1_4)^[times1] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem holds1_1_part1 : ∀ n ∈ Set.Icc (0 : ℕ) 4, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (0) (4) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1_part2 : ∀ n ∈ Set.Icc (4 : ℕ) 9, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (4) (9) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1_part3 : ∀ n ∈ Set.Icc (9 : ℕ) 14, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (9) (14) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1_part4 : ∀ n ∈ Set.Icc (14 : ℕ) 19, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (14) (19) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1_part5 : ∀ n ∈ Set.Icc (19 : ℕ) 24, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (19) (24) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1_part6 : ∀ n ∈ Set.Icc (24 : ℕ) 29, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (24) (29) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1_part7 : ∀ n ∈ Set.Icc (29 : ℕ) 34, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (29) (34) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1_part8 : ∀ n ∈ Set.Icc (34 : ℕ) 39, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 3 (box := [side (34) (39) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem holds1_1 : ∀ n ∈ Set.Icc (0 : ℕ) 39, Rule1 n := by
  intro n h0
  rcases le_total n 4 with k1 | k1
  · exact holds1_1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 9 with k2 | k2
  · exact holds1_1_part2 n ⟨k1, k2⟩
  rcases le_total n 14 with k3 | k3
  · exact holds1_1_part3 n ⟨k2, k3⟩
  rcases le_total n 19 with k4 | k4
  · exact holds1_1_part4 n ⟨k3, k4⟩
  rcases le_total n 24 with k5 | k5
  · exact holds1_1_part5 n ⟨k4, k5⟩
  rcases le_total n 29 with k6 | k6
  · exact holds1_1_part6 n ⟨k5, k6⟩
  rcases le_total n 34 with k7 | k7
  · exact holds1_1_part7 n ⟨k6, k7⟩
  exact holds1_1_part8 n ⟨k7, h0.2⟩

theorem broken1_2 : ∀ n ∈ Set.Icc (40 : ℕ) 41, ¬ Rule1 n := by
  intro n h1
  have opposite := meaningOpposite1 50 n <|
    (ProgramOpposite1 50).bySearch 1 (box := [side (40) (41) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)
  exact fun told => absurd told.2 (not_le.2 opposite.2)

theorem holds1_3 : ∀ n ∈ Set.Icc (42 : ℕ) 43, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 1 (box := [side (42) (43) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem broken1_4 : ∀ n ∈ Set.Icc (44 : ℕ) 44, ¬ Rule1 n := by
  intro n h1
  have opposite := meaningOpposite1 50 n <|
    (ProgramOpposite1 50).bySearch 0 (box := [side (44) (44) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)
  exact fun told => absurd told.2 (not_le.2 opposite.2)

theorem holds1_5 : ∀ n ∈ Set.Icc (45 : ℕ) 48, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 2 (box := [side (45) (48) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

theorem broken1_6 : ∀ n ∈ Set.Icc (49 : ℕ) 49, ¬ Rule1 n := by
  intro n h1
  have opposite := meaningOpposite1 50 n <|
    (ProgramOpposite1 50).bySearch 0 (box := [side (49) (49) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)
  exact fun told => absurd told.2 (not_le.2 opposite.2)

theorem holds1_7 : ∀ n ∈ Set.Icc (50 : ℕ) 50, Rule1 n := by
  intro n h1
  exact meaning1 50 n <|
    (Program1 50).bySearch 0 (box := [side (50) (50) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
      (by decide +kernel)

end Aporia.EulerPrimePolynomial
