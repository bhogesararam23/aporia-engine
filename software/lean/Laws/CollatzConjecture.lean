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

theorem claim1 : ∀ n ∈ Set.Icc (1 : ℕ) 100, Rule1 n := by
  intro n h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.mul (.var 0) (.num 1 1 1 (by norm_num))))
      (.seq (.set 2 (.mul (.var 0) (.num 1 1 1 (by norm_num))))
      (.seq (.loop (.fix 118) Body1_3)
      (.skip))),
     Rule.le
      (.var 2)
      (.num 1 1 1 (by norm_num))⟩
    (.cutWhole 0 50 (.cutWhole 0 25 (.cutWhole 0 13 (.cutWhole 0 7 (.cutWhole 0 4 (.cutWhole 0 2 (.cutWhole 0 1 (.leaf 6) (.leaf 6)) (.cutWhole 0 3 (.leaf 6) (.leaf 6))) (.cutWhole 0 6 (.cutWhole 0 5 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 10 (.cutWhole 0 9 (.cutWhole 0 8 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 12 (.cutWhole 0 11 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 19 (.cutWhole 0 16 (.cutWhole 0 15 (.cutWhole 0 14 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 18 (.cutWhole 0 17 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 22 (.cutWhole 0 21 (.cutWhole 0 20 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 24 (.cutWhole 0 23 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 38 (.cutWhole 0 32 (.cutWhole 0 29 (.cutWhole 0 27 (.cutWhole 0 26 (.leaf 6) (.leaf 6)) (.cutWhole 0 28 (.leaf 6) (.leaf 6))) (.cutWhole 0 31 (.cutWhole 0 30 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 35 (.cutWhole 0 34 (.cutWhole 0 33 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 37 (.cutWhole 0 36 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 44 (.cutWhole 0 41 (.cutWhole 0 40 (.cutWhole 0 39 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 43 (.cutWhole 0 42 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 47 (.cutWhole 0 46 (.cutWhole 0 45 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 49 (.cutWhole 0 48 (.leaf 6) (.leaf 6)) (.leaf 6)))))) (.cutWhole 0 75 (.cutWhole 0 63 (.cutWhole 0 57 (.cutWhole 0 54 (.cutWhole 0 52 (.cutWhole 0 51 (.leaf 6) (.leaf 6)) (.cutWhole 0 53 (.leaf 6) (.leaf 6))) (.cutWhole 0 56 (.cutWhole 0 55 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 60 (.cutWhole 0 59 (.cutWhole 0 58 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 62 (.cutWhole 0 61 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 69 (.cutWhole 0 66 (.cutWhole 0 65 (.cutWhole 0 64 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 68 (.cutWhole 0 67 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 72 (.cutWhole 0 71 (.cutWhole 0 70 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 74 (.cutWhole 0 73 (.leaf 6) (.leaf 6)) (.leaf 6))))) (.cutWhole 0 88 (.cutWhole 0 82 (.cutWhole 0 79 (.cutWhole 0 77 (.cutWhole 0 76 (.leaf 6) (.leaf 6)) (.cutWhole 0 78 (.leaf 6) (.leaf 6))) (.cutWhole 0 81 (.cutWhole 0 80 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 85 (.cutWhole 0 84 (.cutWhole 0 83 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 87 (.cutWhole 0 86 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 94 (.cutWhole 0 91 (.cutWhole 0 90 (.cutWhole 0 89 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 93 (.cutWhole 0 92 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 97 (.cutWhole 0 96 (.cutWhole 0 95 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 99 (.cutWhole 0 98 (.leaf 6) (.leaf 6)) (.leaf 6)))))))
    (box := [side (1) (100) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
    (whole_nat n (whole_real (whole_real (whole_real whole_nil))))
    (by decide +kernel)
  have x0_0 : values [(n : ℝ), 0, 0, 0] 0 = (n : ℝ) := rfl
  generalize values [(n : ℝ), 0, 0, 0] = w0 at h x0_0
  unfold Rule1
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
  have count : Times.count w2 (.fix 118) = 118 := by rfl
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
  have all : Step.exec (Step.loop (.fix 118) Body1_3) w2 = (Step.exec Body1_3)^[118] w2 := by
    show (Step.exec Body1_3)^[_] w2 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key 118
  generalize (Step.exec Body1_3)^[118] w2 = w102 at h y0 y1 y2
  clear all key count
  intro state'
  have x0_102 : w102 0 = (n : ℝ) := y0
  intro x lowest
  have x1_102 : w102 1 = x := y1
  have x2_102 : w102 2 = lowest := y2
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_102, x1_102, x2_102] using r.2.2

end Aporia.CollatzConjecture
