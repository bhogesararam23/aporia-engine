/-
Exhaustive key search: a million million guesses a second need longer than the age of the universe from 100 bits on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ExhaustiveKeySearch

/-- `time >= 436000000000000000 s` -/
def Rule1 (bits : ℕ) : Prop :=
  0 < (2 : ℝ) ∧
  let time : ℝ := (2 : ℝ) ^ ((bits : ℝ) - 1 : ℝ) / 1000000000000
  time ≥ 436e15

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ bits ∈ Set.Icc (56 : ℕ) 256, Rule1 bits

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 436e15 436000000000000000 1 (by norm_num))
      (.div (.rpow (.num 2 2 1 (by norm_num)) (.sub (.var 0) (.num 1 1 1 (by norm_num)))) (.num 1000000000000 1000000000000 1 (by norm_num)))

theorem meaning1 (bits : ℕ)
    (h : Checked1.Holds (values [(bits : ℝ)])) : Rule1 bits :=
  ⟨h.2.1.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.rpow (.num 2 2 1 (by norm_num)) (.sub (.var 0) (.num 1 1 1 (by norm_num)))) (.num 1000000000000 1000000000000 1 (by norm_num)))
      (.num 436e15 436000000000000000 1 (by norm_num))

theorem meaningOpposite1 (bits : ℕ)
    (h : CheckedOpposite1.Holds (values [(bits : ℝ)])) : ¬ Rule1 bits :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ bits ∈ Set.Icc (56 : ℕ) 99, ¬ Rule1 bits := by
  intro bits h1
  exact meaningOpposite1 bits <|
    CheckedOpposite1.bySearch 0 (box := [side (56) (99) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat bits whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ bits ∈ Set.Icc (100 : ℕ) 256, Rule1 bits := by
  intro bits h1
  exact meaning1 bits <|
    Checked1.bySearch 0 (box := [side (100) (256) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat bits whole_nil)
      (by decide +kernel)

end Aporia.ExhaustiveKeySearch
