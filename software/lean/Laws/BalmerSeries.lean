/-
Rydberg's formula and the Balmer series: seven lines of hydrogen that end on the second level are visible

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BalmerSeries

/-- `wavelength >= shortest` -/
def Rule1 (n : ℕ) : Prop :=
  let rydberg : ℝ := 10973731.568157
  (n : ℝ) * (n : ℝ) ≠ 0 ∧
  rydberg * (0.25 - 1 / ((n : ℝ) * (n : ℝ))) ≠ 0 ∧
  let wavelength : ℝ := 1 / (rydberg * (0.25 - 1 / ((n : ℝ) * (n : ℝ))))
  let shortest : ℝ := 0.00000038
  wavelength ≥ shortest

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 20, Rule1 n

theorem holds1_1 : ∀ n ∈ Set.Icc (3 : ℕ) 9, Rule1 n := by
  intro n h1
  have h : (Rule.le
      (.num 0.00000038 38 100000000 (by norm_num))
      (.div (.num 1 1 1 (by norm_num)) (.mul (.num 10973731.568157 10973731568157 1000000 (by norm_num)) (.sub (.num 0.25 25 100 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.var 0))))))).Holds (values [(n : ℝ)]) :=
    Rule.byTree _
    (.cutWhole 0 7 (.leaf 6) (.leaf 6))
    (box := [side (3) (9) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat n whole_nil)
    (by decide +kernel)
  exact ⟨h.2.1.2.1.2.2.2.2, h.2.1.2.2, h.2.2⟩

theorem broken1_2 : ∀ n ∈ Set.Icc (10 : ℕ) 20, ¬ Rule1 n := by
  intro n h1 told
  have h : (Rule.lt
      (.div (.num 1 1 1 (by norm_num)) (.mul (.num 10973731.568157 10973731568157 1000000 (by norm_num)) (.sub (.num 0.25 25 100 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.var 0))))))
      (.num 0.00000038 38 100000000 (by norm_num))).Holds (values [(n : ℝ)]) :=
    Rule.byTree _
    (.cutWhole 0 11 (.leaf 6) (.leaf 6))
    (box := [side (10) (20) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat n whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

/-- `wavelength <= longest` -/
def Rule2 (n : ℕ) : Prop :=
  let rydberg : ℝ := 10973731.568157
  (n : ℝ) * (n : ℝ) ≠ 0 ∧
  rydberg * (0.25 - 1 / ((n : ℝ) * (n : ℝ))) ≠ 0 ∧
  let wavelength : ℝ := 1 / (rydberg * (0.25 - 1 / ((n : ℝ) * (n : ℝ))))
  let longest : ℝ := 0.00000075
  wavelength ≤ longest

/-- The statement that it holds for every input of the model. -/
def Claim2 : Prop :=
  ∀ n ∈ Set.Icc (3 : ℕ) 20, Rule2 n

theorem claim2 : ∀ n ∈ Set.Icc (3 : ℕ) 20, Rule2 n := by
  intro n h1
  have h : (Rule.le
      (.div (.num 1 1 1 (by norm_num)) (.mul (.num 10973731.568157 10973731568157 1000000 (by norm_num)) (.sub (.num 0.25 25 100 (by norm_num)) (.div (.num 1 1 1 (by norm_num)) (.mul (.var 0) (.var 0))))))
      (.num 0.00000075 75 100000000 (by norm_num))).Holds (values [(n : ℝ)]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (3) (20) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat n whole_nil)
    (by decide +kernel)
  exact ⟨h.1.2.1.2.2.2.2, h.1.2.2, h.2.2⟩

end Aporia.BalmerSeries
