/-
Fermat's primality test and its liars: that 2^(n - 1) leaves the remainder 1 does not prove that n is prime

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.FermatPseudoprimes

/-- `passes <= prime` -/
def Rule1 (n : ℕ) : Prop :=
  let power : ℝ := 1
  (∀ round < ⌊(n : ℝ) - 1⌋₊,
    let power : ℝ := (fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)^[round] power
    (n : ℝ) ≠ 0) ∧
  let power : ℝ := (fun power : ℝ =>
      let power : ℝ := remainder (power * 2) (n : ℝ)
      power)^[⌊(n : ℝ) - 1⌋₊] power
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < 24,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
      let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
      (divisor, smallest))^[24] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  let passes : ℝ := 1 - min |power - 1| 1
  let prime : ℝ := min smallest 1
  passes ≤ prime

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 600, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_2 : Step :=
  .seq (.set 1 (.rem (.mul (.var 1) (.num 2 2 1 (by norm_num))) (.var 0)))
  (.skip)

/-- One round of the loop, for the checker. -/
noncomputable def Body1_5 : Step :=
  .seq (.set 2 (.add (.var 2) (.num 1 1 1 (by norm_num))))
  (.seq (.set 4 (.min (.max (.sub (.var 0) (.var 2)) (.num 0 0 1 (by norm_num))) (.num 1 1 1 (by norm_num))))
  (.seq (.set 3 (.min (.var 3) (.max (.rem (.var 0) (.var 2)) (.sub (.num 1 1 1 (by norm_num)) (.var 4)))))
  (.skip)))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 (times1 : ℕ) : Program :=
  ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix times1) Body1_5)
      (.seq (.set 5 (.sub (.num 1 1 1 (by norm_num)) (.min (.abs (.sub (.var 1) (.num 1 1 1 (by norm_num)))) (.num 1 1 1 (by norm_num)))))
      (.seq (.set 6 (.min (.var 3) (.num 1 1 1 (by norm_num))))
      (.skip))))))),
     Rule.le
      (.var 5)
      (.var 6)⟩

theorem meaning1 (times1 : ℕ) (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0, 0, 0]) (Program1 times1)) :
  let power : ℝ := 1
  (∀ round < ⌊(n : ℝ) - 1⌋₊,
    let power : ℝ := (fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)^[round] power
    (n : ℝ) ≠ 0) ∧
  let power : ℝ := (fun power : ℝ =>
      let power : ℝ := remainder (power * 2) (n : ℝ)
      power)^[⌊(n : ℝ) - 1⌋₊] power
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < times1,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
      let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
      (divisor, smallest))^[times1] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  let passes : ℝ := 1 - min |power - 1| 1
  let prime : ℝ := min smallest 1
  passes ≤ prime := by
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro power
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = power := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) = ⌊(n : ℝ) - 1⌋₊ := by simp only [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := power) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below power
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = power := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2
  have all : Step.exec (Step.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2) w1 = (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key (⌊(n : ℝ) - 1⌋₊)
  generalize (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 = w101 at h y0 y1
  clear all key count
  intro power
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = power := y1
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = power := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = divisor := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = power := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = divisor := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = smallest := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w103 (.fix times1) = times1 := by rfl
  have key := iterate_same (f := Step.exec Body1_5)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = power ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_5, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w103) (t := (divisor, smallest)) ⟨x0_103, x1_103, x2_103, x3_103⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_5)^[round] w103 = w104 at f y0 y1 y2 y3
    have x0_104 : w104 0 = (n : ℝ) := y0
    have x1_104 : w104 1 = power := y1
    intro divisor smallest
    have x2_104 : w104 2 = divisor := y2
    have x3_104 : w104 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w104 = w105 at g
    have x0_105 : w105 0 = (n : ℝ) := by rw [← hw]; exact x0_104
    have x1_105 : w105 1 = power := by rw [← hw]; exact x1_104
    have x3_105 : w105 3 = smallest := by rw [← hw]; exact x3_104
    have x2_105 : w105 2 = divisor := by
      rw [← hw]
      show Ex.eval w104 _ = _
      simp only [Ex.eval, x0_104, x1_104, x2_104, x3_104] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro proper
    generalize hw : Step.exec (Step.set _ _) w105 = w106 at g
    have x0_106 : w106 0 = (n : ℝ) := by rw [← hw]; exact x0_105
    have x1_106 : w106 1 = power := by rw [← hw]; exact x1_105
    have x3_106 : w106 3 = smallest := by rw [← hw]; exact x3_105
    have x2_106 : w106 2 = divisor := by rw [← hw]; exact x2_105
    have x4_106 : w106 4 = proper := by
      rw [← hw]
      show Ex.eval w105 _ = _
      simp only [Ex.eval, x0_105, x1_105, x3_105, x2_105] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_106, x1_106, x3_106, x2_106, x4_106] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix times1) Body1_5) w103 = (Step.exec Body1_5)^[times1] w103 := by
    show (Step.exec Body1_5)^[_] w103 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key times1
  generalize (Step.exec Body1_5)^[times1] w103 = w203 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_203 : w203 0 = (n : ℝ) := y0
  have x1_203 : w203 1 = power := y1
  intro divisor smallest
  have x2_203 : w203 2 = divisor := y2
  have x3_203 : w203 3 = smallest := y3
  obtain ⟨f, h⟩ := h.peel
  intro passes
  generalize hw : Step.exec (Step.set _ _) w203 = w204 at h
  have x0_204 : w204 0 = (n : ℝ) := by rw [← hw]; exact x0_203
  have x1_204 : w204 1 = power := by rw [← hw]; exact x1_203
  have x2_204 : w204 2 = divisor := by rw [← hw]; exact x2_203
  have x3_204 : w204 3 = smallest := by rw [← hw]; exact x3_203
  have x5_204 : w204 5 = passes := by
    rw [← hw]
    show Ex.eval w203 _ = _
    simp only [Ex.eval, x0_203, x1_203, x2_203, x3_203] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro prime
  generalize hw : Step.exec (Step.set _ _) w204 = w205 at h
  have x0_205 : w205 0 = (n : ℝ) := by rw [← hw]; exact x0_204
  have x1_205 : w205 1 = power := by rw [← hw]; exact x1_204
  have x2_205 : w205 2 = divisor := by rw [← hw]; exact x2_204
  have x3_205 : w205 3 = smallest := by rw [← hw]; exact x3_204
  have x5_205 : w205 5 = passes := by rw [← hw]; exact x5_204
  have x6_205 : w205 6 = prime := by
    rw [← hw]
    show Ex.eval w204 _ = _
    simp only [Ex.eval, x0_204, x1_204, x2_204, x3_204, x5_204] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_205, x1_205, x2_205, x3_205, x5_205, x6_205] using r.2.2

/-- The steps and at their end the opposite of the rule, for the checker. -/
noncomputable abbrev ProgramOpposite1 (times1 : ℕ) : Program :=
  ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.set 3 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix times1) Body1_5)
      (.seq (.set 5 (.sub (.num 1 1 1 (by norm_num)) (.min (.abs (.sub (.var 1) (.num 1 1 1 (by norm_num)))) (.num 1 1 1 (by norm_num)))))
      (.seq (.set 6 (.min (.var 3) (.num 1 1 1 (by norm_num))))
      (.skip))))))),
     Rule.lt
      (.var 6)
      (.var 5)⟩

theorem meaningOpposite1 (times1 : ℕ) (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0, 0, 0, 0]) (ProgramOpposite1 times1)) :
  let power : ℝ := 1
  (∀ round < ⌊(n : ℝ) - 1⌋₊,
    let power : ℝ := (fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)^[round] power
    (n : ℝ) ≠ 0) ∧
  let power : ℝ := (fun power : ℝ =>
      let power : ℝ := remainder (power * 2) (n : ℝ)
      power)^[⌊(n : ℝ) - 1⌋₊] power
  let divisor : ℝ := 1
  let smallest : ℝ := 1
  (∀ round < times1,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))^[round] (divisor, smallest)
    let divisor : ℝ := state'.1
    let smallest : ℝ := state'.2
    let divisor : ℝ := divisor + 1
    let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
    divisor ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let divisor : ℝ := state'.1
      let smallest : ℝ := state'.2
      let divisor : ℝ := divisor + 1
      let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
      let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
      (divisor, smallest))^[times1] (divisor, smallest)
  let divisor : ℝ := state'.1
  let smallest : ℝ := state'.2
  let passes : ℝ := 1 - min |power - 1| 1
  let prime : ℝ := min smallest 1
  passes > prime := by
  have x0_0 : values [(n : ℝ), 0, 0, 0, 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0, 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro power
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (n : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = power := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) = ⌊(n : ℝ) - 1⌋₊ := by simp only [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun power : ℝ =>
        let power : ℝ := remainder (power * 2) (n : ℝ)
        power)
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := power) ⟨x0_1, x1_1⟩
  refine ⟨?_, ?_⟩
  · intro round below power
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1⟩ := key round
    generalize (Step.exec Body1_2)^[round] w1 = w2 at f y0 y1
    have x0_2 : w2 0 = (n : ℝ) := y0
    have x1_2 : w2 1 = power := y1
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_2, x1_2] using f.2.2
  have all : Step.exec (Step.loop (.of (.sub (.var 0) (.num 1 1 1 (by norm_num)))) Body1_2) w1 = (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key (⌊(n : ℝ) - 1⌋₊)
  generalize (Step.exec Body1_2)^[⌊(n : ℝ) - 1⌋₊] w1 = w101 at h y0 y1
  clear all key count
  intro power
  have x0_101 : w101 0 = (n : ℝ) := y0
  have x1_101 : w101 1 = power := y1
  obtain ⟨f, h⟩ := h.peel
  intro divisor
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (n : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = power := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = divisor := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro smallest
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = power := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = divisor := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = smallest := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w103 (.fix times1) = times1 := by rfl
  have key := iterate_same (f := Step.exec Body1_5)
    (g := fun state' : ℝ × ℝ =>
        let divisor : ℝ := state'.1
        let smallest : ℝ := state'.2
        let divisor : ℝ := divisor + 1
        let proper : ℝ := min (max ((n : ℝ) - divisor) 0) 1
        let smallest : ℝ := min smallest (max (remainder (n : ℝ) divisor) (1 - proper))
        (divisor, smallest))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = power ∧ u 2 = s.1 ∧ u 3 = s.2)
    (by
      rintro u s ⟨a0, a1, a2, a3⟩
      refine ⟨?_, ?_, ?_, ?_⟩ <;> simp [Body1_5, Step.exec, Ex.eval, a0, a1, a2, a3])
    (v := w103) (t := (divisor, smallest)) ⟨x0_103, x1_103, x2_103, x3_103⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2, y3⟩ := key round
    generalize (Step.exec Body1_5)^[round] w103 = w104 at f y0 y1 y2 y3
    have x0_104 : w104 0 = (n : ℝ) := y0
    have x1_104 : w104 1 = power := y1
    intro divisor smallest
    have x2_104 : w104 2 = divisor := y2
    have x3_104 : w104 3 = smallest := y3
    obtain ⟨f, g⟩ := f
    intro divisor
    generalize hw : Step.exec (Step.set _ _) w104 = w105 at g
    have x0_105 : w105 0 = (n : ℝ) := by rw [← hw]; exact x0_104
    have x1_105 : w105 1 = power := by rw [← hw]; exact x1_104
    have x3_105 : w105 3 = smallest := by rw [← hw]; exact x3_104
    have x2_105 : w105 2 = divisor := by
      rw [← hw]
      show Ex.eval w104 _ = _
      simp only [Ex.eval, x0_104, x1_104, x2_104, x3_104] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    intro proper
    generalize hw : Step.exec (Step.set _ _) w105 = w106 at g
    have x0_106 : w106 0 = (n : ℝ) := by rw [← hw]; exact x0_105
    have x1_106 : w106 1 = power := by rw [← hw]; exact x1_105
    have x3_106 : w106 3 = smallest := by rw [← hw]; exact x3_105
    have x2_106 : w106 2 = divisor := by rw [← hw]; exact x2_105
    have x4_106 : w106 4 = proper := by
      rw [← hw]
      show Ex.eval w105 _ = _
      simp only [Ex.eval, x0_105, x1_105, x3_105, x2_105] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_106, x1_106, x3_106, x2_106, x4_106] using f.2.1.2.2
  have all : Step.exec (Step.loop (.fix times1) Body1_5) w103 = (Step.exec Body1_5)^[times1] w103 := by
    show (Step.exec Body1_5)^[_] w103 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2, y3⟩ := key times1
  generalize (Step.exec Body1_5)^[times1] w103 = w203 at h y0 y1 y2 y3
  clear all key count
  intro state'
  have x0_203 : w203 0 = (n : ℝ) := y0
  have x1_203 : w203 1 = power := y1
  intro divisor smallest
  have x2_203 : w203 2 = divisor := y2
  have x3_203 : w203 3 = smallest := y3
  obtain ⟨f, h⟩ := h.peel
  intro passes
  generalize hw : Step.exec (Step.set _ _) w203 = w204 at h
  have x0_204 : w204 0 = (n : ℝ) := by rw [← hw]; exact x0_203
  have x1_204 : w204 1 = power := by rw [← hw]; exact x1_203
  have x2_204 : w204 2 = divisor := by rw [← hw]; exact x2_203
  have x3_204 : w204 3 = smallest := by rw [← hw]; exact x3_203
  have x5_204 : w204 5 = passes := by
    rw [← hw]
    show Ex.eval w203 _ = _
    simp only [Ex.eval, x0_203, x1_203, x2_203, x3_203] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro prime
  generalize hw : Step.exec (Step.set _ _) w204 = w205 at h
  have x0_205 : w205 0 = (n : ℝ) := by rw [← hw]; exact x0_204
  have x1_205 : w205 1 = power := by rw [← hw]; exact x1_204
  have x2_205 : w205 2 = divisor := by rw [← hw]; exact x2_204
  have x3_205 : w205 3 = smallest := by rw [← hw]; exact x3_204
  have x5_205 : w205 5 = passes := by rw [← hw]; exact x5_204
  have x6_205 : w205 6 = prime := by
    rw [← hw]
    show Ex.eval w204 _ = _
    simp only [Ex.eval, x0_204, x1_204, x2_204, x3_204, x5_204] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_205, x1_205, x2_205, x3_205, x5_205, x6_205] using r.2.2

theorem broken1_1 : ∀ n ∈ Set.Icc (341 : ℕ) 341, ¬ Rule1 n := by
  intro n h1
  have opposite := meaningOpposite1 24 n <|
    (ProgramOpposite1 24).bySearch 0 (box := [side (341) (341) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)
  exact fun told => absurd told.2.2 (not_le.2 opposite.2.2)

theorem broken1_2 : ∀ n ∈ Set.Icc (561 : ℕ) 561, ¬ Rule1 n := by
  intro n h1
  have opposite := meaningOpposite1 24 n <|
    (ProgramOpposite1 24).bySearch 0 (box := [side (561) (561) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)
  exact fun told => absurd told.2.2 (not_le.2 opposite.2.2)

theorem holds1_3_part1 : ∀ n ∈ Set.Icc (562 : ℕ) 563, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (562) (563) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part2 : ∀ n ∈ Set.Icc (563 : ℕ) 564, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (563) (564) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part3 : ∀ n ∈ Set.Icc (564 : ℕ) 565, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (564) (565) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part4 : ∀ n ∈ Set.Icc (565 : ℕ) 566, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (565) (566) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part5 : ∀ n ∈ Set.Icc (566 : ℕ) 567, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (566) (567) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part6 : ∀ n ∈ Set.Icc (567 : ℕ) 568, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (567) (568) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part7 : ∀ n ∈ Set.Icc (568 : ℕ) 569, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (568) (569) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part8 : ∀ n ∈ Set.Icc (569 : ℕ) 570, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (569) (570) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part9 : ∀ n ∈ Set.Icc (570 : ℕ) 571, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (570) (571) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part10 : ∀ n ∈ Set.Icc (571 : ℕ) 572, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (571) (572) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part11 : ∀ n ∈ Set.Icc (572 : ℕ) 573, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (572) (573) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part12 : ∀ n ∈ Set.Icc (573 : ℕ) 574, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (573) (574) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part13 : ∀ n ∈ Set.Icc (574 : ℕ) 575, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (574) (575) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part14 : ∀ n ∈ Set.Icc (575 : ℕ) 576, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (575) (576) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part15 : ∀ n ∈ Set.Icc (576 : ℕ) 577, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (576) (577) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part16 : ∀ n ∈ Set.Icc (577 : ℕ) 578, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (577) (578) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part17 : ∀ n ∈ Set.Icc (578 : ℕ) 579, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (578) (579) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part18 : ∀ n ∈ Set.Icc (579 : ℕ) 580, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (579) (580) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part19 : ∀ n ∈ Set.Icc (580 : ℕ) 581, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (580) (581) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part20 : ∀ n ∈ Set.Icc (581 : ℕ) 582, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (581) (582) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part21 : ∀ n ∈ Set.Icc (582 : ℕ) 583, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (582) (583) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part22 : ∀ n ∈ Set.Icc (583 : ℕ) 584, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (583) (584) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part23 : ∀ n ∈ Set.Icc (584 : ℕ) 585, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (584) (585) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part24 : ∀ n ∈ Set.Icc (585 : ℕ) 586, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (585) (586) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part25 : ∀ n ∈ Set.Icc (586 : ℕ) 587, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (586) (587) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part26 : ∀ n ∈ Set.Icc (587 : ℕ) 588, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (587) (588) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part27 : ∀ n ∈ Set.Icc (588 : ℕ) 589, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (588) (589) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part28 : ∀ n ∈ Set.Icc (589 : ℕ) 590, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (589) (590) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part29 : ∀ n ∈ Set.Icc (590 : ℕ) 591, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (590) (591) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part30 : ∀ n ∈ Set.Icc (591 : ℕ) 592, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (591) (592) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part31 : ∀ n ∈ Set.Icc (592 : ℕ) 593, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (592) (593) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part32 : ∀ n ∈ Set.Icc (593 : ℕ) 594, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (593) (594) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part33 : ∀ n ∈ Set.Icc (594 : ℕ) 595, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (594) (595) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part34 : ∀ n ∈ Set.Icc (595 : ℕ) 596, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (595) (596) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part35 : ∀ n ∈ Set.Icc (596 : ℕ) 597, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (596) (597) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part36 : ∀ n ∈ Set.Icc (597 : ℕ) 598, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (597) (598) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part37 : ∀ n ∈ Set.Icc (598 : ℕ) 599, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (598) (599) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part38 : ∀ n ∈ Set.Icc (599 : ℕ) 600, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 1 (box := [side (599) (600) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3 : ∀ n ∈ Set.Icc (562 : ℕ) 600, Rule1 n := by
  intro n h0
  rcases le_total n 563 with k1 | k1
  · exact holds1_3_part1 n ⟨h0.1, k1⟩
  rcases le_total n 564 with k2 | k2
  · exact holds1_3_part2 n ⟨k1, k2⟩
  rcases le_total n 565 with k3 | k3
  · exact holds1_3_part3 n ⟨k2, k3⟩
  rcases le_total n 566 with k4 | k4
  · exact holds1_3_part4 n ⟨k3, k4⟩
  rcases le_total n 567 with k5 | k5
  · exact holds1_3_part5 n ⟨k4, k5⟩
  rcases le_total n 568 with k6 | k6
  · exact holds1_3_part6 n ⟨k5, k6⟩
  rcases le_total n 569 with k7 | k7
  · exact holds1_3_part7 n ⟨k6, k7⟩
  rcases le_total n 570 with k8 | k8
  · exact holds1_3_part8 n ⟨k7, k8⟩
  rcases le_total n 571 with k9 | k9
  · exact holds1_3_part9 n ⟨k8, k9⟩
  rcases le_total n 572 with k10 | k10
  · exact holds1_3_part10 n ⟨k9, k10⟩
  rcases le_total n 573 with k11 | k11
  · exact holds1_3_part11 n ⟨k10, k11⟩
  rcases le_total n 574 with k12 | k12
  · exact holds1_3_part12 n ⟨k11, k12⟩
  rcases le_total n 575 with k13 | k13
  · exact holds1_3_part13 n ⟨k12, k13⟩
  rcases le_total n 576 with k14 | k14
  · exact holds1_3_part14 n ⟨k13, k14⟩
  rcases le_total n 577 with k15 | k15
  · exact holds1_3_part15 n ⟨k14, k15⟩
  rcases le_total n 578 with k16 | k16
  · exact holds1_3_part16 n ⟨k15, k16⟩
  rcases le_total n 579 with k17 | k17
  · exact holds1_3_part17 n ⟨k16, k17⟩
  rcases le_total n 580 with k18 | k18
  · exact holds1_3_part18 n ⟨k17, k18⟩
  rcases le_total n 581 with k19 | k19
  · exact holds1_3_part19 n ⟨k18, k19⟩
  rcases le_total n 582 with k20 | k20
  · exact holds1_3_part20 n ⟨k19, k20⟩
  rcases le_total n 583 with k21 | k21
  · exact holds1_3_part21 n ⟨k20, k21⟩
  rcases le_total n 584 with k22 | k22
  · exact holds1_3_part22 n ⟨k21, k22⟩
  rcases le_total n 585 with k23 | k23
  · exact holds1_3_part23 n ⟨k22, k23⟩
  rcases le_total n 586 with k24 | k24
  · exact holds1_3_part24 n ⟨k23, k24⟩
  rcases le_total n 587 with k25 | k25
  · exact holds1_3_part25 n ⟨k24, k25⟩
  rcases le_total n 588 with k26 | k26
  · exact holds1_3_part26 n ⟨k25, k26⟩
  rcases le_total n 589 with k27 | k27
  · exact holds1_3_part27 n ⟨k26, k27⟩
  rcases le_total n 590 with k28 | k28
  · exact holds1_3_part28 n ⟨k27, k28⟩
  rcases le_total n 591 with k29 | k29
  · exact holds1_3_part29 n ⟨k28, k29⟩
  rcases le_total n 592 with k30 | k30
  · exact holds1_3_part30 n ⟨k29, k30⟩
  rcases le_total n 593 with k31 | k31
  · exact holds1_3_part31 n ⟨k30, k31⟩
  rcases le_total n 594 with k32 | k32
  · exact holds1_3_part32 n ⟨k31, k32⟩
  rcases le_total n 595 with k33 | k33
  · exact holds1_3_part33 n ⟨k32, k33⟩
  rcases le_total n 596 with k34 | k34
  · exact holds1_3_part34 n ⟨k33, k34⟩
  rcases le_total n 597 with k35 | k35
  · exact holds1_3_part35 n ⟨k34, k35⟩
  rcases le_total n 598 with k36 | k36
  · exact holds1_3_part36 n ⟨k35, k36⟩
  rcases le_total n 599 with k37 | k37
  · exact holds1_3_part37 n ⟨k36, k37⟩
  exact holds1_3_part38 n ⟨k37, h0.2⟩

end Aporia.FermatPseudoprimes
