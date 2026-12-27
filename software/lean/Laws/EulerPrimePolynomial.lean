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

/-- The opposite of `Rule1`, with everything it needs. -/
def Broken1 (n : ℕ) : Prop :=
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
  smallest < 1

/-- The steps and the rule at their end, for the checker. -/
noncomputable def Program_holds1_1 : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 50) Body1_4)
      (.skip)))),
     Rule.le
      (.num 1 1 1 (by norm_num))
      (.var 3)⟩

theorem checked_holds1_1 :
    search (finish [true, false, false, false, false] Program_holds1_1.rule Program_holds1_1.step) [true, false, false, false, false] 6
      [side (0) (39) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0] = true := by
  decide +kernel

theorem holds1_1 : ∀ n ∈ Set.Icc (0 : ℕ) 39, Rule1 n := by
  intro n h1
  have h := Program_holds1_1.bySearch 6
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    checked_holds1_1
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule1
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
  have count : Times.count w3 (.fix 50) = 50 := by rfl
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
  have all : Step.exec (Step.loop (.fix 50) Body1_4) w3 = (Step.exec Body1_4)^[50] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 50
  generalize (Step.exec Body1_4)^[50] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

/-- The steps and the rule at their end, for the checker. -/
noncomputable def Program_oppositebroken1_2 : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 50) Body1_4)
      (.skip)))),
     Rule.lt
      (.var 3)
      (.num 1 1 1 (by norm_num))⟩

theorem checked_oppositebroken1_2 :
    search (finish [true, false, false, false, false] Program_oppositebroken1_2.rule Program_oppositebroken1_2.step) [true, false, false, false, false] 1
      [side (40) (41) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0] = true := by
  decide +kernel

theorem oppositebroken1_2 : ∀ n ∈ Set.Icc (40 : ℕ) 41, Broken1 n := by
  intro n h1
  have h := Program_oppositebroken1_2.bySearch 1
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    checked_oppositebroken1_2
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Broken1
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
  have count : Times.count w3 (.fix 50) = 50 := by rfl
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
  have all : Step.exec (Step.loop (.fix 50) Body1_4) w3 = (Step.exec Body1_4)^[50] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 50
  generalize (Step.exec Body1_4)^[50] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem broken1_2 : ∀ n ∈ Set.Icc (40 : ℕ) 41, ¬ Rule1 n := by
  intro n h1 told
  exact absurd told.2 (not_le.2 (oppositebroken1_2 _ h1).2)

/-- The steps and the rule at their end, for the checker. -/
noncomputable def Program_holds1_3 : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 50) Body1_4)
      (.skip)))),
     Rule.le
      (.num 1 1 1 (by norm_num))
      (.var 3)⟩

theorem checked_holds1_3 :
    search (finish [true, false, false, false, false] Program_holds1_3.rule Program_holds1_3.step) [true, false, false, false, false] 1
      [side (42) (43) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0] = true := by
  decide +kernel

theorem holds1_3 : ∀ n ∈ Set.Icc (42 : ℕ) 43, Rule1 n := by
  intro n h1
  have h := Program_holds1_3.bySearch 1
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    checked_holds1_3
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule1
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
  have count : Times.count w3 (.fix 50) = 50 := by rfl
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
  have all : Step.exec (Step.loop (.fix 50) Body1_4) w3 = (Step.exec Body1_4)^[50] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 50
  generalize (Step.exec Body1_4)^[50] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

/-- The steps and the rule at their end, for the checker. -/
noncomputable def Program_oppositebroken1_4 : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 50) Body1_4)
      (.skip)))),
     Rule.lt
      (.var 3)
      (.num 1 1 1 (by norm_num))⟩

theorem checked_oppositebroken1_4 :
    search (finish [true, false, false, false, false] Program_oppositebroken1_4.rule Program_oppositebroken1_4.step) [true, false, false, false, false] 0
      [side (44) (44) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0] = true := by
  decide +kernel

theorem oppositebroken1_4 : ∀ n ∈ Set.Icc (44 : ℕ) 44, Broken1 n := by
  intro n h1
  have h := Program_oppositebroken1_4.bySearch 0
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    checked_oppositebroken1_4
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Broken1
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
  have count : Times.count w3 (.fix 50) = 50 := by rfl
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
  have all : Step.exec (Step.loop (.fix 50) Body1_4) w3 = (Step.exec Body1_4)^[50] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 50
  generalize (Step.exec Body1_4)^[50] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem broken1_4 : ∀ n ∈ Set.Icc (44 : ℕ) 44, ¬ Rule1 n := by
  intro n h1 told
  exact absurd told.2 (not_le.2 (oppositebroken1_4 _ h1).2)

/-- The steps and the rule at their end, for the checker. -/
noncomputable def Program_holds1_5 : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 50) Body1_4)
      (.skip)))),
     Rule.le
      (.num 1 1 1 (by norm_num))
      (.var 3)⟩

theorem checked_holds1_5 :
    search (finish [true, false, false, false, false] Program_holds1_5.rule Program_holds1_5.step) [true, false, false, false, false] 2
      [side (45) (48) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0] = true := by
  decide +kernel

theorem holds1_5 : ∀ n ∈ Set.Icc (45 : ℕ) 48, Rule1 n := by
  intro n h1
  have h := Program_holds1_5.bySearch 2
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    checked_holds1_5
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule1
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
  have count : Times.count w3 (.fix 50) = 50 := by rfl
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
  have all : Step.exec (Step.loop (.fix 50) Body1_4) w3 = (Step.exec Body1_4)^[50] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 50
  generalize (Step.exec Body1_4)^[50] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

/-- The steps and the rule at their end, for the checker. -/
noncomputable def Program_oppositebroken1_6 : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 50) Body1_4)
      (.skip)))),
     Rule.lt
      (.var 3)
      (.num 1 1 1 (by norm_num))⟩

theorem checked_oppositebroken1_6 :
    search (finish [true, false, false, false, false] Program_oppositebroken1_6.rule Program_oppositebroken1_6.step) [true, false, false, false, false] 0
      [side (49) (49) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0] = true := by
  decide +kernel

theorem oppositebroken1_6 : ∀ n ∈ Set.Icc (49 : ℕ) 49, Broken1 n := by
  intro n h1
  have h := Program_oppositebroken1_6.bySearch 0
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    checked_oppositebroken1_6
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Broken1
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
  have count : Times.count w3 (.fix 50) = 50 := by rfl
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
  have all : Step.exec (Step.loop (.fix 50) Body1_4) w3 = (Step.exec Body1_4)^[50] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 50
  generalize (Step.exec Body1_4)^[50] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem broken1_6 : ∀ n ∈ Set.Icc (49 : ℕ) 49, ¬ Rule1 n := by
  intro n h1 told
  exact absurd told.2 (not_le.2 (oppositebroken1_6 _ h1).2)

/-- The steps and the rule at their end, for the checker. -/
noncomputable def Program_holds1_7 : Program :=
  ⟨.seq (.set 1 (.add (.add (.mul (.var 0) (.var 0)) (.var 0)) (.num 41 41 1 (by norm_num))))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 50) Body1_4)
      (.skip)))),
     Rule.le
      (.num 1 1 1 (by norm_num))
      (.var 3)⟩

theorem checked_holds1_7 :
    search (finish [true, false, false, false, false] Program_holds1_7.rule Program_holds1_7.step) [true, false, false, false, false] 0
      [side (50) (50) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0] = true := by
  decide +kernel

theorem holds1_7 : ∀ n ∈ Set.Icc (50 : ℕ) 50, Rule1 n := by
  intro n h1
  have h := Program_holds1_7.bySearch 0
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))
    (whole_nat n (whole_real (whole_real (whole_real (whole_real whole_nil)))))
    checked_holds1_7
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0] = w0 at h x0_0
  unfold Rule1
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
  have count : Times.count w3 (.fix 50) = 50 := by rfl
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
  have all : Step.exec (Step.loop (.fix 50) Body1_4) w3 = (Step.exec Body1_4)^[50] w3 := by
    show (Step.exec Body1_4)^[_] w3 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key 50
  generalize (Step.exec Body1_4)^[50] w3 = w103 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_103 : w103 0 = (n : ℝ) := y0
  have x1_103 : w103 1 = value := y1
  intro divisor smallest
  have x2_103 : w103 2 = divisor := y2
  have x3_103 : w103 3 = smallest := y3
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

end Aporia.EulerPrimePolynomial
