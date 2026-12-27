/-
The Hamming bound: r check bits can correct one flipped bit in m bits only when 2ʳ is at least m + r + 1

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HammingBound

/-- `room >= 0` -/
def Rule1 (data_bits : ℕ) (check_bits : ℕ) : Prop :=
  0 < (2 : ℝ) ∧
  let room : ℝ := (2 : ℝ) ^ ((check_bits : ℝ) : ℝ) - ((data_bits : ℝ) + (check_bits : ℝ) + 1)
  room ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ data_bits ∈ Set.Icc (1 : ℕ) 16, ∀ check_bits ∈ Set.Icc (1 : ℕ) 8, Rule1 data_bits check_bits

theorem holds1_box : ∀ data_bits ∈ Set.Icc (16 : ℕ) 16, ∀ check_bits ∈ Set.Icc (5 : ℕ) 8, Rule1 data_bits check_bits := by
  intro data_bits h1 check_bits h2
  have h : (Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.rpow (.num 2 2 1 (by norm_num)) (.var 1)) (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))))).Holds (values [(data_bits : ℝ), (check_bits : ℝ)]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (16) (16) 1, side (5) (8) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) inside_nil))
    (whole_nat data_bits (whole_nat check_bits whole_nil))
    (by decide +kernel)
  exact ⟨h.2.1.1.2.2, h.2.2⟩

theorem broken1_box : ∀ data_bits ∈ Set.Icc (16 : ℕ) 16, ∀ check_bits ∈ Set.Icc (1 : ℕ) 4, ¬ Rule1 data_bits check_bits := by
  intro data_bits h1 check_bits h2 told
  have h : (Rule.lt
      (.sub (.rpow (.num 2 2 1 (by norm_num)) (.var 1)) (.add (.add (.var 0) (.var 1)) (.num 1 1 1 (by norm_num))))
      (.num 0 0 1 (by norm_num))).Holds (values [(data_bits : ℝ), (check_bits : ℝ)]) :=
    Rule.byTree _
    (.leaf 6)
    (box := [side (16) (16) 1, side (1) (4) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) inside_nil))
    (whole_nat data_bits (whole_nat check_bits whole_nil))
    (by decide +kernel)
  exact absurd told.2 (not_le.2 h.2.2)

end Aporia.HammingBound
