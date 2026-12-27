/-
Kraft's inequality: a code with words of a, b and c bits, none of which begins another, exists unless two of them have one bit

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.KraftInequality

/-- `used <= 1.001` -/
def Rule1 (a : ℕ) (b : ℕ) (c : ℕ) : Prop :=
  0 < (2 : ℝ) ∧
  (2 : ℝ) ^ ((a : ℝ) : ℝ) ≠ 0 ∧
  0 < (2 : ℝ) ∧
  (2 : ℝ) ^ ((b : ℝ) : ℝ) ≠ 0 ∧
  0 < (2 : ℝ) ∧
  (2 : ℝ) ^ ((c : ℝ) : ℝ) ≠ 0 ∧
  let used : ℝ := 1 / (2 : ℝ) ^ ((a : ℝ) : ℝ) + 1 / (2 : ℝ) ^ ((b : ℝ) : ℝ) + 1 / (2 : ℝ) ^ ((c : ℝ) : ℝ)
  used ≤ 1.001

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ a ∈ Set.Icc (1 : ℕ) 6, ∀ b ∈ Set.Icc (1 : ℕ) 6, ∀ c ∈ Set.Icc (1 : ℕ) 6, Rule1 a b c

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.add (.add (.div (.num 1 1 1 (by norm_num)) (.rpow (.num 2 2 1 (by norm_num)) (.var 0))) (.div (.num 1 1 1 (by norm_num)) (.rpow (.num 2 2 1 (by norm_num)) (.var 1)))) (.div (.num 1 1 1 (by norm_num)) (.rpow (.num 2 2 1 (by norm_num)) (.var 2))))
      (.num 1.001 1001 1000 (by norm_num))

theorem meaning1 (a : ℕ) (b : ℕ) (c : ℕ)
    (h : Checked1.Holds (values [(a : ℝ), (b : ℝ), (c : ℝ)])) : Rule1 a b c :=
  ⟨h.1.1.1.2.1.2.2, h.1.1.1.2.2, h.1.1.2.2.1.2.2, h.1.1.2.2.2, h.1.2.2.1.2.2, h.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1.001 1001 1000 (by norm_num))
      (.add (.add (.div (.num 1 1 1 (by norm_num)) (.rpow (.num 2 2 1 (by norm_num)) (.var 0))) (.div (.num 1 1 1 (by norm_num)) (.rpow (.num 2 2 1 (by norm_num)) (.var 1)))) (.div (.num 1 1 1 (by norm_num)) (.rpow (.num 2 2 1 (by norm_num)) (.var 2))))

theorem meaningOpposite1 (a : ℕ) (b : ℕ) (c : ℕ)
    (h : CheckedOpposite1.Holds (values [(a : ℝ), (b : ℝ), (c : ℝ)])) : ¬ Rule1 a b c :=
  fun told => absurd told.2.2.2.2.2.2 (not_le.2 h.2.2)

theorem holds1_box : ∀ a ∈ Set.Icc (3 : ℕ) 3, ∀ b ∈ Set.Icc (4 : ℕ) 6, ∀ c ∈ Set.Icc (1 : ℕ) 6, Rule1 a b c := by
  intro a h1 b h2 c h3
  exact meaning1 a b c <|
    Checked1.bySearch 0 (box := [side (3) (3) 1, side (4) (6) 1, side (1) (6) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h3.1)) (le_trans (Nat.cast_le.2 h3.2) (by norm_num))) inside_nil)))
      (whole_nat a (whole_nat b (whole_nat c whole_nil)))
      (by decide +kernel)

theorem broken1_box : ∀ a ∈ Set.Icc (1 : ℕ) 1, ∀ b ∈ Set.Icc (1 : ℕ) 1, ∀ c ∈ Set.Icc (1 : ℕ) 6, ¬ Rule1 a b c := by
  intro a h1 b h2 c h3
  exact meaningOpposite1 a b c <|
    CheckedOpposite1.bySearch 0 (box := [side (1) (1) 1, side (1) (1) 1, side (1) (6) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h2.1)) (le_trans (Nat.cast_le.2 h2.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h3.1)) (le_trans (Nat.cast_le.2 h3.2) (by norm_num))) inside_nil)))
      (whole_nat a (whole_nat b (whole_nat c whole_nil)))
      (by decide +kernel)

end Aporia.KraftInequality
