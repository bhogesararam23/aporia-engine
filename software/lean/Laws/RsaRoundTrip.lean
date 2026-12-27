/-
The correctness of RSA: decrypting an encrypted message gives the message back

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RsaRoundTrip

/-- `error <= 0` -/
def Rule1 (message : ℕ) : Prop :=
  let cipher : ℝ := 1
  let cipher : ℝ := (fun cipher : ℝ =>
      let cipher : ℝ := remainder (cipher * (message : ℝ)) 33
      cipher)^[3] cipher
  let plain : ℝ := 1
  let plain : ℝ := (fun plain : ℝ =>
      let plain : ℝ := remainder (plain * cipher) 33
      plain)^[7] plain
  let error : ℝ := |plain - (message : ℝ)|
  error ≤ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ message ∈ Set.Icc (0 : ℕ) 32, Rule1 message

/-- One round of the loop, for the checker. -/
noncomputable def Body1_2 : Step :=
  .seq (.set 1 (.rem (.mul (.var 1) (.var 0)) (.num 33 33 1 (by norm_num))))
  (.skip)

/-- One round of the loop, for the checker. -/
noncomputable def Body1_4 : Step :=
  .seq (.set 2 (.rem (.mul (.var 2) (.var 1)) (.num 33 33 1 (by norm_num))))
  (.skip)

theorem claim1 : ∀ message ∈ Set.Icc (0 : ℕ) 32, Rule1 message := by
  intro message h1
  have h := Program.byTree
    ⟨.seq (.set 1 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 3) Body1_2)
      (.seq (.set 2 (.num 1 1 1 (by norm_num)))
      (.seq (.loop (.fix 7) Body1_4)
      (.seq (.set 3 (.abs (.sub (.var 2) (.var 0))))
      (.skip))))),
     Rule.le
      (.var 3)
      (.num 0 0 1 (by norm_num))⟩
    (.cutWhole 0 16 (.cutWhole 0 8 (.cutWhole 0 4 (.cutWhole 0 2 (.cutWhole 0 1 (.cutWhole 0 0 (.leaf 6) (.leaf 6)) (.leaf 6)) (.cutWhole 0 3 (.leaf 6) (.leaf 6))) (.cutWhole 0 6 (.cutWhole 0 5 (.leaf 6) (.leaf 6)) (.cutWhole 0 7 (.leaf 6) (.leaf 6)))) (.cutWhole 0 12 (.cutWhole 0 10 (.cutWhole 0 9 (.leaf 6) (.leaf 6)) (.cutWhole 0 11 (.leaf 6) (.leaf 6))) (.cutWhole 0 14 (.cutWhole 0 13 (.leaf 6) (.leaf 6)) (.cutWhole 0 15 (.leaf 6) (.leaf 6))))) (.cutWhole 0 24 (.cutWhole 0 20 (.cutWhole 0 18 (.cutWhole 0 17 (.leaf 6) (.leaf 6)) (.cutWhole 0 19 (.leaf 6) (.leaf 6))) (.cutWhole 0 22 (.cutWhole 0 21 (.leaf 6) (.leaf 6)) (.cutWhole 0 23 (.leaf 6) (.leaf 6)))) (.cutWhole 0 28 (.cutWhole 0 26 (.cutWhole 0 25 (.leaf 6) (.leaf 6)) (.cutWhole 0 27 (.leaf 6) (.leaf 6))) (.cutWhole 0 30 (.cutWhole 0 29 (.leaf 6) (.leaf 6)) (.cutWhole 0 31 (.leaf 6) (.leaf 6))))))
    (box := [side (0) (32) 1, Iv.at' 0, Iv.at' 0, Iv.at' 0])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons Iv.has_zero (inside_cons Iv.has_zero (inside_cons Iv.has_zero inside_nil))))
    (whole_nat message (whole_real (whole_real (whole_real whole_nil))))
    (by decide +kernel)
  have x0_0 : values [(message : ℝ), 0, 0, 0] 0 = (message : ℝ) := rfl
  generalize values [(message : ℝ), 0, 0, 0] = w0 at h x0_0
  unfold Rule1
  obtain ⟨f, h⟩ := h.peel
  intro cipher
  generalize hw : Step.exec (Step.set _ _) w0 = w1 at h
  have x0_1 : w1 0 = (message : ℝ) := by rw [← hw]; exact x0_0
  have x1_1 : w1 1 = cipher := by
    rw [← hw]
    show Ex.eval w0 _ = _
    simp only [Ex.eval, x0_0] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w1 (.fix 3) = 3 := by rfl
  have key := iterate_same (f := Step.exec Body1_2)
    (g := fun cipher : ℝ =>
        let cipher : ℝ := remainder (cipher * (message : ℝ)) 33
        cipher)
    (J := fun u s => u 0 = (message : ℝ) ∧ u 1 = s)
    (by
      rintro u s ⟨a0, a1⟩
      refine ⟨?_, ?_⟩ <;> simp [Body1_2, Step.exec, Ex.eval, a0, a1])
    (v := w1) (t := cipher) ⟨x0_1, x1_1⟩
  have all : Step.exec (Step.loop (.fix 3) Body1_2) w1 = (Step.exec Body1_2)^[3] w1 := by
    show (Step.exec Body1_2)^[_] w1 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1⟩ := key 3
  generalize (Step.exec Body1_2)^[3] w1 = w101 at h y0 y1
  clear all key count
  intro cipher
  have x0_101 : w101 0 = (message : ℝ) := y0
  have x1_101 : w101 1 = cipher := y1
  obtain ⟨f, h⟩ := h.peel
  intro plain
  generalize hw : Step.exec (Step.set _ _) w101 = w102 at h
  have x0_102 : w102 0 = (message : ℝ) := by rw [← hw]; exact x0_101
  have x1_102 : w102 1 = cipher := by rw [← hw]; exact x1_101
  have x2_102 : w102 2 = plain := by
    rw [← hw]
    show Ex.eval w101 _ = _
    simp only [Ex.eval, x0_101, x1_101] <;> rfl
  clear hw
  obtain ⟨f, h⟩ := h.peel
  have count : Times.count w102 (.fix 7) = 7 := by rfl
  have key := iterate_same (f := Step.exec Body1_4)
    (g := fun plain : ℝ =>
        let plain : ℝ := remainder (plain * cipher) 33
        plain)
    (J := fun u s => u 0 = (message : ℝ) ∧ u 1 = cipher ∧ u 2 = s)
    (by
      rintro u s ⟨a0, a1, a2⟩
      refine ⟨?_, ?_, ?_⟩ <;> simp [Body1_4, Step.exec, Ex.eval, a0, a1, a2])
    (v := w102) (t := plain) ⟨x0_102, x1_102, x2_102⟩
  have all : Step.exec (Step.loop (.fix 7) Body1_4) w102 = (Step.exec Body1_4)^[7] w102 := by
    show (Step.exec Body1_4)^[_] w102 = _
    rw [count]
  rw [all] at h
  obtain ⟨y0, y1, y2⟩ := key 7
  generalize (Step.exec Body1_4)^[7] w102 = w202 at h y0 y1 y2
  clear all key count
  intro plain
  have x0_202 : w202 0 = (message : ℝ) := y0
  have x1_202 : w202 1 = cipher := y1
  have x2_202 : w202 2 = plain := y2
  obtain ⟨f, h⟩ := h.peel
  intro error
  generalize hw : Step.exec (Step.set _ _) w202 = w203 at h
  have x0_203 : w203 0 = (message : ℝ) := by rw [← hw]; exact x0_202
  have x1_203 : w203 1 = cipher := by rw [← hw]; exact x1_202
  have x2_203 : w203 2 = plain := by rw [← hw]; exact x2_202
  have x3_203 : w203 3 = error := by
    rw [← hw]
    show Ex.eval w202 _ = _
    simp only [Ex.eval, x0_202, x1_202, x2_202] <;> rfl
  clear hw
  have r := h.2
  simpa only [Ex.eval, Step.exec, x0_203, x1_203, x2_203, x3_203] using r.2.2

end Aporia.RsaRoundTrip
