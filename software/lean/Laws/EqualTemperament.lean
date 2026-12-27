/-
Equal temperament: only the fourth and the fifth of the twelve steps come within 2 cents of a simple ratio 4/3 or 3/2

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.EqualTemperament

/-- `error <= 2` -/
def Rule1 (step : ℕ) : Prop :=
  let cents : ℝ := 100 * (step : ℝ)
  0 < (4 / 3 : ℝ) ∧
  let from_fourth : ℝ := |cents - 1200 * Real.logb 2 (4 / 3)|
  0 < (3 / 2 : ℝ) ∧
  let from_fifth : ℝ := |cents - 1200 * Real.logb 2 (3 / 2)|
  let error : ℝ := min from_fourth from_fifth
  error ≤ 2

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ step ∈ Set.Icc (1 : ℕ) 11, Rule1 step

theorem broken1_1 : ∀ step ∈ Set.Icc (1 : ℕ) 4, ¬ Rule1 step := by
  intro step h1 told
  have h : (Rule.lt
      (.num 2 2 1 (by norm_num))
      (.min (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 4 4 1 (by norm_num)) (.num 3 3 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))) (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 3 3 1 (by norm_num)) (.num 2 2 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))))).Holds (values [(step : ℝ)]) :=
    Rule.byTree _
    (.cutWhole 0 3 (.leaf 6) (.leaf 6))
    (box := [side (1) (4) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat step whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

theorem holds1_2 : ∀ step ∈ Set.Icc (5 : ℕ) 5, Rule1 step := by
  intro step h1
  have h : (Rule.le
      (.min (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 4 4 1 (by norm_num)) (.num 3 3 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))) (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 3 3 1 (by norm_num)) (.num 2 2 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))))
      (.num 2 2 1 (by norm_num))).Holds (values [(step : ℝ)]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (5) (5) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat step whole_nil)
    (by decide +kernel)
  exact ⟨h.1.1.2.2.1.2, h.1.2.2.2.1.2, h.2.2⟩

theorem broken1_3 : ∀ step ∈ Set.Icc (6 : ℕ) 6, ¬ Rule1 step := by
  intro step h1 told
  have h : (Rule.lt
      (.num 2 2 1 (by norm_num))
      (.min (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 4 4 1 (by norm_num)) (.num 3 3 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))) (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 3 3 1 (by norm_num)) (.num 2 2 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))))).Holds (values [(step : ℝ)]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (6) (6) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat step whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

theorem holds1_4 : ∀ step ∈ Set.Icc (7 : ℕ) 7, Rule1 step := by
  intro step h1
  have h : (Rule.le
      (.min (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 4 4 1 (by norm_num)) (.num 3 3 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))) (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 3 3 1 (by norm_num)) (.num 2 2 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))))
      (.num 2 2 1 (by norm_num))).Holds (values [(step : ℝ)]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (7) (7) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat step whole_nil)
    (by decide +kernel)
  exact ⟨h.1.1.2.2.1.2, h.1.2.2.2.1.2, h.2.2⟩

theorem broken1_5 : ∀ step ∈ Set.Icc (8 : ℕ) 11, ¬ Rule1 step := by
  intro step h1 told
  have h : (Rule.lt
      (.num 2 2 1 (by norm_num))
      (.min (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 4 4 1 (by norm_num)) (.num 3 3 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))) (.abs (.sub (.mul (.num 100 100 1 (by norm_num)) (.var 0)) (.mul (.num 1200 1200 1 (by norm_num)) (.div (.log (.div (.num 3 3 1 (by norm_num)) (.num 2 2 1 (by norm_num)))) (.log (.num 2 2 1 (by norm_num))))))))).Holds (values [(step : ℝ)]) :=
    Rule.byTree _
    (.cutWhole 0 9 (.cutWhole 0 8 (.leaf 6) (.leaf 6)) (.leaf 6))
    (box := [side (8) (11) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
    (whole_nat step whole_nil)
    (by decide +kernel)
  exact absurd told.2.2 (not_le.2 h.2.2)

end Aporia.EqualTemperament
