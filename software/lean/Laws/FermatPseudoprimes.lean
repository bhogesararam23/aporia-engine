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

theorem holds1_1_part1 : ∀ n ∈ Set.Icc (3 : ℕ) 87, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 7 (box := [side (3) (87) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part2 : ∀ n ∈ Set.Icc (87 : ℕ) 129, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 6 (box := [side (87) (129) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part3 : ∀ n ∈ Set.Icc (129 : ℕ) 171, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 6 (box := [side (129) (171) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part4 : ∀ n ∈ Set.Icc (171 : ℕ) 192, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (171) (192) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part5 : ∀ n ∈ Set.Icc (192 : ℕ) 213, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (192) (213) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part6 : ∀ n ∈ Set.Icc (213 : ℕ) 234, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (213) (234) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part7 : ∀ n ∈ Set.Icc (234 : ℕ) 255, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (234) (255) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part8 : ∀ n ∈ Set.Icc (255 : ℕ) 276, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (255) (276) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part9 : ∀ n ∈ Set.Icc (276 : ℕ) 297, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (276) (297) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part10 : ∀ n ∈ Set.Icc (297 : ℕ) 318, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (297) (318) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1_part11 : ∀ n ∈ Set.Icc (318 : ℕ) 340, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 5 (box := [side (318) (340) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_1 : ∀ n ∈ Set.Icc (3 : ℕ) 340, Rule1 n := by
  intro n h0
  rcases le_total n 87 with k1 | k1
  · exact holds1_1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 129 with k2 | k2
  · exact holds1_1_part2 n ⟨k1, k2⟩
  rcases le_total n 171 with k3 | k3
  · exact holds1_1_part3 n ⟨k2, k3⟩
  rcases le_total n 192 with k4 | k4
  · exact holds1_1_part4 n ⟨k3, k4⟩
  rcases le_total n 213 with k5 | k5
  · exact holds1_1_part5 n ⟨k4, k5⟩
  rcases le_total n 234 with k6 | k6
  · exact holds1_1_part6 n ⟨k5, k6⟩
  rcases le_total n 255 with k7 | k7
  · exact holds1_1_part7 n ⟨k6, k7⟩
  rcases le_total n 276 with k8 | k8
  · exact holds1_1_part8 n ⟨k7, k8⟩
  rcases le_total n 297 with k9 | k9
  · exact holds1_1_part9 n ⟨k8, k9⟩
  rcases le_total n 318 with k10 | k10
  · exact holds1_1_part10 n ⟨k9, k10⟩
  exact holds1_1_part11 n ⟨k10, h0.2⟩

theorem broken1_2 : ∀ n ∈ Set.Icc (341 : ℕ) 341, ¬ Rule1 n := by
  intro n h1
  have opposite := meaningOpposite1 24 n <|
    (ProgramOpposite1 24).bySearch 0 (box := [side (341) (341) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)
  exact fun told => absurd told.2.2 (not_le.2 opposite.2.2)

theorem holds1_3_part1 : ∀ n ∈ Set.Icc (342 : ℕ) 355, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (342) (355) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part2 : ∀ n ∈ Set.Icc (355 : ℕ) 369, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (355) (369) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part3 : ∀ n ∈ Set.Icc (369 : ℕ) 382, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (369) (382) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part4 : ∀ n ∈ Set.Icc (382 : ℕ) 396, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (382) (396) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part5 : ∀ n ∈ Set.Icc (396 : ℕ) 409, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (396) (409) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part6 : ∀ n ∈ Set.Icc (409 : ℕ) 423, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (409) (423) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part7 : ∀ n ∈ Set.Icc (423 : ℕ) 437, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (423) (437) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part8 : ∀ n ∈ Set.Icc (437 : ℕ) 451, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (437) (451) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part9 : ∀ n ∈ Set.Icc (451 : ℕ) 464, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (451) (464) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part10 : ∀ n ∈ Set.Icc (464 : ℕ) 478, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (464) (478) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part11 : ∀ n ∈ Set.Icc (478 : ℕ) 491, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (478) (491) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part12 : ∀ n ∈ Set.Icc (491 : ℕ) 505, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (491) (505) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part13 : ∀ n ∈ Set.Icc (505 : ℕ) 518, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (505) (518) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part14 : ∀ n ∈ Set.Icc (518 : ℕ) 532, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (518) (532) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part15 : ∀ n ∈ Set.Icc (532 : ℕ) 546, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (532) (546) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3_part16 : ∀ n ∈ Set.Icc (546 : ℕ) 560, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (546) (560) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_3 : ∀ n ∈ Set.Icc (342 : ℕ) 560, Rule1 n := by
  intro n h0
  rcases le_total n 355 with k1 | k1
  · exact holds1_3_part1 n ⟨h0.1, k1⟩
  rcases le_total n 369 with k2 | k2
  · exact holds1_3_part2 n ⟨k1, k2⟩
  rcases le_total n 382 with k3 | k3
  · exact holds1_3_part3 n ⟨k2, k3⟩
  rcases le_total n 396 with k4 | k4
  · exact holds1_3_part4 n ⟨k3, k4⟩
  rcases le_total n 409 with k5 | k5
  · exact holds1_3_part5 n ⟨k4, k5⟩
  rcases le_total n 423 with k6 | k6
  · exact holds1_3_part6 n ⟨k5, k6⟩
  rcases le_total n 437 with k7 | k7
  · exact holds1_3_part7 n ⟨k6, k7⟩
  rcases le_total n 451 with k8 | k8
  · exact holds1_3_part8 n ⟨k7, k8⟩
  rcases le_total n 464 with k9 | k9
  · exact holds1_3_part9 n ⟨k8, k9⟩
  rcases le_total n 478 with k10 | k10
  · exact holds1_3_part10 n ⟨k9, k10⟩
  rcases le_total n 491 with k11 | k11
  · exact holds1_3_part11 n ⟨k10, k11⟩
  rcases le_total n 505 with k12 | k12
  · exact holds1_3_part12 n ⟨k11, k12⟩
  rcases le_total n 518 with k13 | k13
  · exact holds1_3_part13 n ⟨k12, k13⟩
  rcases le_total n 532 with k14 | k14
  · exact holds1_3_part14 n ⟨k13, k14⟩
  rcases le_total n 546 with k15 | k15
  · exact holds1_3_part15 n ⟨k14, k15⟩
  exact holds1_3_part16 n ⟨k15, h0.2⟩

theorem broken1_4 : ∀ n ∈ Set.Icc (561 : ℕ) 561, ¬ Rule1 n := by
  intro n h1
  have opposite := meaningOpposite1 24 n <|
    (ProgramOpposite1 24).bySearch 0 (box := [side (561) (561) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)
  exact fun told => absurd told.2.2 (not_le.2 opposite.2.2)

theorem holds1_5_part1 : ∀ n ∈ Set.Icc (562 : ℕ) 571, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (562) (571) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_5_part2 : ∀ n ∈ Set.Icc (571 : ℕ) 581, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (571) (581) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_5_part3 : ∀ n ∈ Set.Icc (581 : ℕ) 590, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (581) (590) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_5_part4 : ∀ n ∈ Set.Icc (590 : ℕ) 600, Rule1 n := by
  intro n h1
  exact meaning1 24 n <|
    (Program1 24).bySearch 4 (box := [side (590) (600) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))))))
      (whole_nat n (whole_real (whole_real (whole_real (whole_real (whole_real (whole_real whole_nil)))))))
      (by decide +kernel)

theorem holds1_5 : ∀ n ∈ Set.Icc (562 : ℕ) 600, Rule1 n := by
  intro n h0
  rcases le_total n 571 with k1 | k1
  · exact holds1_5_part1 n ⟨h0.1, k1⟩
  rcases le_total n 581 with k2 | k2
  · exact holds1_5_part2 n ⟨k1, k2⟩
  rcases le_total n 590 with k3 | k3
  · exact holds1_5_part3 n ⟨k2, k3⟩
  exact holds1_5_part4 n ⟨k3, h0.2⟩

end Aporia.FermatPseudoprimes
