/-
The whole numbers of IEEE 754 binary64: x + 1 differs from x for every number; in binary64 only up to 2⁵³

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.LargestExactWholeNumber

/-- `step >= 1` -/
def Rule1 (exponent : ℕ) : Prop :=
  let x : ℝ := 1
  let x : ℝ := (fun x : ℝ =>
      let x : ℝ := x + x
      x)^[exponent] x
  let step : ℝ := x + 1 - x
  step ≥ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ exponent ∈ Set.Icc (40 : ℕ) 63, Rule1 exponent

/-- One round of the loop, for the checker. -/
noncomputable def Body1_2 : Step :=
  .seq (.set 1 (.add (.var 1) (.var 1)))
  (.skip)

theorem claim1 : ∀ exponent ∈ Set.Icc (40 : ℕ) 63, Rule1 exponent := by
  intro exponent h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.of (.var 0)) Body1_2)
      (.seq (.set 2 (.sub (.add (.var 1) (.num 1 1 1 (by norm_num))) (.var 1)))
      (.skip))),
     Rule.le
      (.num 1 1 1 (by norm_num))
      (.var 2)⟩
    (.cutWhole 0 51 (.cutWhole 0 45 (.cutWhole 0 42 (.cutWhole 0 41 (.cutWhole 0 40 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 44 (.cutWhole 0 43 (.leaf 6) (.leaf 6)) (.leaf 6))) (.cutWhole 0 48 (.cutWhole 0 47 (.cutWhole 0 46 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 50 (.cutWhole 0 49 (.leaf 6) (.leaf 6)) (.leaf 6)))) (.cutWhole 0 57 (.cutWhole 0 54 (.cutWhole 0 53 (.cutWhole 0 52 (.leaf 6) (.leaf 11)) (.leaf 11)) (.cutWhole 0 56 (.cutWhole 0 55 (.leaf 11) (.leaf 11)) (.leaf 11))) (.cutWhole 0 60 (.cutWhole 0 59 (.cutWhole 0 58 (.leaf 11) (.leaf 11)) (.leaf 11)) (.cutWhole 0 62 (.cutWhole 0 61 (.leaf 11) (.leaf 11)) (.leaf 11)))))
    (box := [side (40) (63) 1, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil)))
    (whole_nat exponent (whole_real (whole_real whole_nil)))
    (by decide +kernel)
  have x0_0 : values [(exponent : ℝ), 0, 0] 0 = (exponent : ℝ) := rfl
  generalize values [(exponent : ℝ), 0, 0] = w0 at h x0_0
  unfold Rule1
  obtain ⟨f, h⟩ := h.peel
  intro x
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (exponent : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = x := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.of (.var 0)) = exponent := by simp [Times.count, Ex.eval, x0_1, x1_1]
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun x : ℝ =>
        let x : ℝ := x + x
        x)
    (J := fun u s => u 0 = (exponent : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := x) ⟨x0_1, x1_1⟩
  have all : Step.exec (Step.loop (.of (.var 0)) Body1_2) w1 = (Step.exec Body1_2)^[exponent] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key exponent
  generalize (Step.exec Body1_2)^[exponent] w1 = w101 at h y0 y1
  clear all key count
  intro x
  have x0_101 : w101 0 = (exponent : ℝ) := y0
  have x1_101 : w101 1 = x := y1
  obtain ⟨f, h⟩ := h.peel
  intro step
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (exponent : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = x := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = step := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_102, x1_102, x2_102] using r.2.2

end Aporia.LargestExactWholeNumber
