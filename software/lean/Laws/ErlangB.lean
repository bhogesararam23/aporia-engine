/-
Erlang's loss formula: ten telephone lines turn away at most 1% of the calls up to a load of 4.46 erlang

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ErlangB

/-- `lost <= 0.01` -/
def Rule1 (load : ℝ) : Prop :=
  let blocked : ℝ := 1
  let k : ℝ := 1
  (∀ round < 10,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let blocked : ℝ := state'.1
        let k : ℝ := state'.2
        let blocked : ℝ := load * blocked / (k + load * blocked)
        let k : ℝ := k + 1
        (blocked, k))^[round] (blocked, k)
    let blocked : ℝ := state'.1
    let k : ℝ := state'.2
    k + load * blocked ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let blocked : ℝ := state'.1
      let k : ℝ := state'.2
      let blocked : ℝ := load * blocked / (k + load * blocked)
      let k : ℝ := k + 1
      (blocked, k))^[10] (blocked, k)
  let blocked : ℝ := state'.1
  let k : ℝ := state'.2
  let lost : ℝ := blocked
  lost ≤ 0.01

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ load ∈ Set.Icc (1 : ℝ) 10, Rule1 load

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 1 (.div (.mul (.var 0) (.var 1)) (.add (.var 2) (.mul (.var 0) (.var 1)))))
  (.seq (.set 2 (.add (.var 2) (.num 1 1 1 (by norm_num))))
  (.skip))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 (times1 : ℕ) : Program :=
  ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix times1) Body1_3)
      (.seq (.set 3 (.var 1))
      (.skip)))),
     Rule.le
      (.var 3)
      (.num 0.01 1 100 (by norm_num))⟩

theorem meaning1 (times1 : ℕ) (load : ℝ)
    (h : Program.Holds (values [load, 0, 0, 0]) (Program1 times1)) :
  let blocked : ℝ := 1
  let k : ℝ := 1
  (∀ round < times1,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let blocked : ℝ := state'.1
        let k : ℝ := state'.2
        let blocked : ℝ := load * blocked / (k + load * blocked)
        let k : ℝ := k + 1
        (blocked, k))^[round] (blocked, k)
    let blocked : ℝ := state'.1
    let k : ℝ := state'.2
    k + load * blocked ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let blocked : ℝ := state'.1
      let k : ℝ := state'.2
      let blocked : ℝ := load * blocked / (k + load * blocked)
      let k : ℝ := k + 1
      (blocked, k))^[times1] (blocked, k)
  let blocked : ℝ := state'.1
  let k : ℝ := state'.2
  let lost : ℝ := blocked
  lost ≤ 0.01 := by
  have x0_0 : values [load, 0, 0, 0] 0 = load := rfl
  generalize values [load, 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro blocked
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = load := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = blocked := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro k
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = load := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = blocked := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = k := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.fix times1) = times1 := by rfl
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let blocked : ℝ := state'.1
        let k : ℝ := state'.2
        let blocked : ℝ := load * blocked / (k + load * blocked)
        let k : ℝ := k + 1
        (blocked, k))
    (J := fun u s => u 0 = load ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (blocked, k)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body1_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = load := y0
    intro blocked k
    have x1_3 : w3 1 = blocked := y1
    have x2_3 : w3 2 = k := y2
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_3, x1_3, x2_3] using f.2.2
  have all : Step.exec (Step.loop (.fix times1) Body1_3) w2 = (Step.exec Body1_3)^[times1] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key times1
  generalize (Step.exec Body1_3)^[times1] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = load := y0
  intro blocked k
  have x1_102 : w102 1 = blocked := y1
  have x2_102 : w102 2 = k := y2
  obtain ⟨f, h⟩ := h.peel
  intro lost
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = load := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = blocked := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = k := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = lost := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

/-- The steps and at their end the opposite of the rule, for the checker. -/
noncomputable abbrev ProgramOpposite1 (times1 : ℕ) : Program :=
  ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix times1) Body1_3)
      (.seq (.set 3 (.var 1))
      (.skip)))),
     Rule.lt
      (.num 0.01 1 100 (by norm_num))
      (.var 3)⟩

theorem meaningOpposite1 (times1 : ℕ) (load : ℝ)
    (h : Program.Holds (values [load, 0, 0, 0]) (ProgramOpposite1 times1)) :
  let blocked : ℝ := 1
  let k : ℝ := 1
  (∀ round < times1,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let blocked : ℝ := state'.1
        let k : ℝ := state'.2
        let blocked : ℝ := load * blocked / (k + load * blocked)
        let k : ℝ := k + 1
        (blocked, k))^[round] (blocked, k)
    let blocked : ℝ := state'.1
    let k : ℝ := state'.2
    k + load * blocked ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let blocked : ℝ := state'.1
      let k : ℝ := state'.2
      let blocked : ℝ := load * blocked / (k + load * blocked)
      let k : ℝ := k + 1
      (blocked, k))^[times1] (blocked, k)
  let blocked : ℝ := state'.1
  let k : ℝ := state'.2
  let lost : ℝ := blocked
  lost > 0.01 := by
  have x0_0 : values [load, 0, 0, 0] 0 = load := rfl
  generalize values [load, 0, 0, 0] = w0 at h x0_0
  obtain ⟨f, h⟩ := h.peel
  intro blocked
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = load := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = blocked := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  intro k
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = load := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = blocked := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = k := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.fix times1) = times1 := by rfl
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let blocked : ℝ := state'.1
        let k : ℝ := state'.2
        let blocked : ℝ := load * blocked / (k + load * blocked)
        let k : ℝ := k + 1
        (blocked, k))
    (J := fun u s => u 0 = load ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (blocked, k)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body1_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = load := y0
    intro blocked k
    have x1_3 : w3 1 = blocked := y1
    have x2_3 : w3 2 = k := y2
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_3, x1_3, x2_3] using f.2.2
  have all : Step.exec (Step.loop (.fix times1) Body1_3) w2 = (Step.exec Body1_3)^[times1] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key times1
  generalize (Step.exec Body1_3)^[times1] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = load := y0
  intro blocked k
  have x1_102 : w102 1 = blocked := y1
  have x2_102 : w102 2 = k := y2
  obtain ⟨f, h⟩ := h.peel
  intro lost
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = load := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = blocked := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = k := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = lost := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem holds1_1 : ∀ load ∈ Set.Icc (1 : ℝ) 4.4611, Rule1 load := by
  intro load h1
  exact meaning1 10 load <|
    (Program1 10).bySearch 17 (box := [side (10000) (44611) 10000, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_real (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem broken1_2 : ∀ load ∈ Set.Icc (4.4612 : ℝ) 10, ¬ Rule1 load := by
  intro load h1
  have opposite := meaningOpposite1 10 load <|
    (ProgramOpposite1 10).bySearch 19 (box := [side (44612) (100000) 10000, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_real (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)
  exact fun told => absurd told.2 (not_le.2 opposite.2)

end Aporia.ErlangB
