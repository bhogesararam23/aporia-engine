/-
Euler's constant and the harmonic numbers: 1 + 1/2 + … + 1/n - ln n lies between 0.5772 and 1 and never falls below Euler's constant

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HarmonicNumbers

/-- `gap <= 1.000001` -/
def Rule1 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / k
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / k
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  0 < (n : ℝ) ∧
  let gap : ℝ := sum - Real.log (n : ℝ)
  gap ≤ 1.000001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n

/-- One round of the loop, for the checker. -/
noncomputable def Body1_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.div (.num 1 1 1 (by norm_num)) (.var 1))))
  (.skip))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program1 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_3)
      (.seq (.set 3 (.sub (.var 2) (.log (.var 0))))
      (.skip)))),
     Rule.le
      (.var 3)
      (.num 1.000001 1000001 1000000 (by norm_num))⟩

theorem meaning1 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0]) Program1) :
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / k
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / k
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  0 < (n : ℝ) ∧
  let gap : ℝ := sum - Real.log (n : ℝ)
  gap ≤ 1.000001 := by
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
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
  intro sum
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = sum := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body1_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / k
        (k, sum))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, sum)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body1_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k sum
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = sum := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = sum := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_3) w2 = (Step.exec Body1_3)^[n] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body1_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k sum
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = sum := y2
  obtain ⟨f, h⟩ := h.peel
  refine ⟨by simpa only [Ex.eval, x0_102, x1_102, x2_102] using f.2.2, ?_⟩
  intro gap
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = sum := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = gap := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem claim1_part1 : ∀ n ∈ Set.Icc (1 : ℕ) 19, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (1) (19) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part2 : ∀ n ∈ Set.Icc (19 : ℕ) 38, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (19) (38) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part3 : ∀ n ∈ Set.Icc (38 : ℕ) 56, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (38) (56) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part4 : ∀ n ∈ Set.Icc (56 : ℕ) 75, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (56) (75) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part5 : ∀ n ∈ Set.Icc (75 : ℕ) 93, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (75) (93) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part6 : ∀ n ∈ Set.Icc (93 : ℕ) 112, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (93) (112) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part7 : ∀ n ∈ Set.Icc (112 : ℕ) 131, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (112) (131) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part8 : ∀ n ∈ Set.Icc (131 : ℕ) 150, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (131) (150) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part9 : ∀ n ∈ Set.Icc (150 : ℕ) 168, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (150) (168) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part10 : ∀ n ∈ Set.Icc (168 : ℕ) 187, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (168) (187) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part11 : ∀ n ∈ Set.Icc (187 : ℕ) 206, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (187) (206) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part12 : ∀ n ∈ Set.Icc (206 : ℕ) 225, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (206) (225) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part13 : ∀ n ∈ Set.Icc (225 : ℕ) 243, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (225) (243) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part14 : ∀ n ∈ Set.Icc (243 : ℕ) 262, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (243) (262) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part15 : ∀ n ∈ Set.Icc (262 : ℕ) 281, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (262) (281) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1_part16 : ∀ n ∈ Set.Icc (281 : ℕ) 300, Rule1 n := by
  intro n h1
  exact meaning1 n <|
    Program1.bySearch 0 (box := [side (281) (300) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule1 n := by
  intro n h0
  rcases le_total n 19 with k1 | k1
  · exact claim1_part1 n ⟨h0.1, k1⟩
  rcases le_total n 38 with k2 | k2
  · exact claim1_part2 n ⟨k1, k2⟩
  rcases le_total n 56 with k3 | k3
  · exact claim1_part3 n ⟨k2, k3⟩
  rcases le_total n 75 with k4 | k4
  · exact claim1_part4 n ⟨k3, k4⟩
  rcases le_total n 93 with k5 | k5
  · exact claim1_part5 n ⟨k4, k5⟩
  rcases le_total n 112 with k6 | k6
  · exact claim1_part6 n ⟨k5, k6⟩
  rcases le_total n 131 with k7 | k7
  · exact claim1_part7 n ⟨k6, k7⟩
  rcases le_total n 150 with k8 | k8
  · exact claim1_part8 n ⟨k7, k8⟩
  rcases le_total n 168 with k9 | k9
  · exact claim1_part9 n ⟨k8, k9⟩
  rcases le_total n 187 with k10 | k10
  · exact claim1_part10 n ⟨k9, k10⟩
  rcases le_total n 206 with k11 | k11
  · exact claim1_part11 n ⟨k10, k11⟩
  rcases le_total n 225 with k12 | k12
  · exact claim1_part12 n ⟨k11, k12⟩
  rcases le_total n 243 with k13 | k13
  · exact claim1_part13 n ⟨k12, k13⟩
  rcases le_total n 262 with k14 | k14
  · exact claim1_part14 n ⟨k13, k14⟩
  rcases le_total n 281 with k15 | k15
  · exact claim1_part15 n ⟨k14, k15⟩
  exact claim1_part16 n ⟨k15, h0.2⟩

/-- `gap >= 0.5772156649` -/
def Rule2 (n : ℕ) : Prop :=
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / k
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / k
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  0 < (n : ℝ) ∧
  let gap : ℝ := sum - Real.log (n : ℝ)
  gap ≥ 0.5772156649

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule2 n

/-- One round of the loop, for the checker. -/
noncomputable def Body2_3 : Step :=
  .seq (.set 1 (.add (.var 1) (.num 1 1 1 (by norm_num))))
  (.seq (.set 2 (.add (.var 2) (.div (.num 1 1 1 (by norm_num)) (.var 1))))
  (.skip))

/-- The steps and at their end the rule, for the checker. -/
noncomputable abbrev Program2 : Program :=
  ⟨.seq (.set 1 (.num 0 0 1 (by norm_num)))
      (.seq (.set 2 (.num 0 0 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body2_3)
      (.seq (.set 3 (.sub (.var 2) (.log (.var 0))))
      (.skip)))),
     Rule.le
      (.num 0.5772156649 5772156649 10000000000 (by norm_num))
      (.var 3)⟩

theorem meaning2 (n : ℕ)
    (h : Program.Holds (values [(n : ℝ), 0, 0, 0]) Program2) :
  let k : ℝ := 0
  let sum : ℝ := 0
  (∀ round < n,
    let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / k
        (k, sum))^[round] (k, sum)
    let k : ℝ := state'.1
    let sum : ℝ := state'.2
    let k : ℝ := k + 1
    k ≠ 0) ∧
  let state' : ℝ × ℝ := (fun state' : ℝ × ℝ =>
      let k : ℝ := state'.1
      let sum : ℝ := state'.2
      let k : ℝ := k + 1
      let sum : ℝ := sum + 1 / k
      (k, sum))^[n] (k, sum)
  let k : ℝ := state'.1
  let sum : ℝ := state'.2
  0 < (n : ℝ) ∧
  let gap : ℝ := sum - Real.log (n : ℝ)
  gap ≥ 0.5772156649 := by
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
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
  intro sum
  generalize hw : Step.exec (Step.set _ _) w1 = w2 at h
  have x0_2 : w2 0 = (n : ℝ) := by rw [← hw]; exact x0_1
  have x1_2 : w2 1 = k := by rw [← hw]; exact x1_1
  have x2_2 : w2 2 = sum := by
    rw [← hw]
    show Ex.eval w1 _ = _
    simp only [Ex.eval, x0_1, x1_1] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w2 (.of (.var 0)) = n := by simp [Times.count, Ex.eval, x0_2, x1_2, x2_2]
  have key := iterate_same (f := Step.exec Body2_3)
    (g := fun state' : ℝ × ℝ =>
        let k : ℝ := state'.1
        let sum : ℝ := state'.2
        let k : ℝ := k + 1
        let sum : ℝ := sum + 1 / k
        (k, sum))
    (J := fun u s => u 0 = (n : ℝ) ∧ u 1 = s.1 ∧ u 2 = s.2)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body2_3, Step.exec, Ex.eval, a0, a1, a2])
    (v := w2) (t := (k, sum)) ⟨x0_2, x1_2, x2_2⟩
  refine ⟨?_, ?_⟩
  · intro round below state'
    have f := f round (by rw [count]; exact below)
    obtain ⟨y0, y1, y2⟩ := key round
    generalize (Step.exec Body2_3)^[round] w2 = w3 at f y0 y1 y2
    have x0_3 : w3 0 = (n : ℝ) := y0
    intro k sum
    have x1_3 : w3 1 = k := y1
    have x2_3 : w3 2 = sum := y2
    obtain ⟨f, g⟩ := f
    intro k
    generalize hw : Step.exec (Step.set _ _) w3 = w4 at g
    have x0_4 : w4 0 = (n : ℝ) := by rw [← hw]; exact x0_3
    have x2_4 : w4 2 = sum := by rw [← hw]; exact x2_3
    have x1_4 : w4 1 = k := by
      rw [← hw]
      show Ex.eval w3 _ = _
      simp only [Ex.eval, x0_3, x1_3, x2_3] <;> rfl
    clear hw
    have f := g
    obtain ⟨f, g⟩ := f
    simpa only [Ex.eval, x0_4, x2_4, x1_4] using f.2.2.2
  have all : Step.exec (Step.loop (.of (.var 0)) Body2_3) w2 = (Step.exec Body2_3)^[n] w2 := by
    show (Step.exec Body2_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key n
  generalize (Step.exec Body2_3)^[n] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro k sum
  have x1_102 : w102 1 = k := y1
  have x2_102 : w102 2 = sum := y2
  obtain ⟨f, h⟩ := h.peel
  refine ⟨by simpa only [Ex.eval, x0_102, x1_102, x2_102] using f.2.2, ?_⟩
  intro gap
  generalize hw : Step.exec (Step.set _ _) w102 = w103 at h
  have x0_103 : w103 0 = (n : ℝ) := by rw [← hw]; exact x0_102
  have x1_103 : w103 1 = k := by rw [← hw]; exact x1_102
  have x2_103 : w103 2 = sum := by rw [← hw]; exact x2_102
  have x3_103 : w103 3 = gap := by
    rw [← hw]
    show Ex.eval w102 _ = _
    simp only [Ex.eval, x0_102, x1_102, x2_102] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_103, x1_103, x2_103, x3_103] using r.2.2

theorem claim2_part1 : ∀ n ∈ Set.Icc (1 : ℕ) 19, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (1) (19) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part2 : ∀ n ∈ Set.Icc (19 : ℕ) 38, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (19) (38) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part3 : ∀ n ∈ Set.Icc (38 : ℕ) 56, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (38) (56) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part4 : ∀ n ∈ Set.Icc (56 : ℕ) 75, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (56) (75) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part5 : ∀ n ∈ Set.Icc (75 : ℕ) 93, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (75) (93) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part6 : ∀ n ∈ Set.Icc (93 : ℕ) 112, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (93) (112) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part7 : ∀ n ∈ Set.Icc (112 : ℕ) 131, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (112) (131) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part8 : ∀ n ∈ Set.Icc (131 : ℕ) 150, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (131) (150) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part9 : ∀ n ∈ Set.Icc (150 : ℕ) 168, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (150) (168) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part10 : ∀ n ∈ Set.Icc (168 : ℕ) 187, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (168) (187) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part11 : ∀ n ∈ Set.Icc (187 : ℕ) 206, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (187) (206) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part12 : ∀ n ∈ Set.Icc (206 : ℕ) 225, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (206) (225) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part13 : ∀ n ∈ Set.Icc (225 : ℕ) 243, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (225) (243) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part14 : ∀ n ∈ Set.Icc (243 : ℕ) 262, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (243) (262) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part15 : ∀ n ∈ Set.Icc (262 : ℕ) 281, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (262) (281) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2_part16 : ∀ n ∈ Set.Icc (281 : ℕ) 300, Rule2 n := by
  intro n h1
  exact meaning2 n <|
    Program2.bySearch 0 (box := [side (281) (300) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
      (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
      (by decide +kernel)

theorem claim2 : ∀ n ∈ Set.Icc (1 : ℕ) 300, Rule2 n := by
  intro n h0
  rcases le_total n 19 with k1 | k1
  · exact claim2_part1 n ⟨h0.1, k1⟩
  rcases le_total n 38 with k2 | k2
  · exact claim2_part2 n ⟨k1, k2⟩
  rcases le_total n 56 with k3 | k3
  · exact claim2_part3 n ⟨k2, k3⟩
  rcases le_total n 75 with k4 | k4
  · exact claim2_part4 n ⟨k3, k4⟩
  rcases le_total n 93 with k5 | k5
  · exact claim2_part5 n ⟨k4, k5⟩
  rcases le_total n 112 with k6 | k6
  · exact claim2_part6 n ⟨k5, k6⟩
  rcases le_total n 131 with k7 | k7
  · exact claim2_part7 n ⟨k6, k7⟩
  rcases le_total n 150 with k8 | k8
  · exact claim2_part8 n ⟨k7, k8⟩
  rcases le_total n 168 with k9 | k9
  · exact claim2_part9 n ⟨k8, k9⟩
  rcases le_total n 187 with k10 | k10
  · exact claim2_part10 n ⟨k9, k10⟩
  rcases le_total n 206 with k11 | k11
  · exact claim2_part11 n ⟨k10, k11⟩
  rcases le_total n 225 with k12 | k12
  · exact claim2_part12 n ⟨k11, k12⟩
  rcases le_total n 243 with k13 | k13
  · exact claim2_part13 n ⟨k12, k13⟩
  rcases le_total n 262 with k14 | k14
  · exact claim2_part14 n ⟨k13, k14⟩
  rcases le_total n 281 with k15 | k15
  · exact claim2_part15 n ⟨k14, k15⟩
  exact claim2_part16 n ⟨k15, h0.2⟩

end Aporia.HarmonicNumbers
