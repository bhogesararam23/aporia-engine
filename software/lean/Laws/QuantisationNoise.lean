/-
The quantisation noise of Bennett: a full sine wave stands at least 96 dB above the rounding noise from 16 bits on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.QuantisationNoise

/-- `ratio >= 96` -/
def Rule1 (bits : ℕ) : Prop :=
  0 < (2 : ℝ) ∧
  0 < (2 : ℝ) ^ ((bits : ℝ) : ℝ) * Real.sqrt 1.5 ∧
  let ratio : ℝ := 20 * Real.logb 10 ((2 : ℝ) ^ ((bits : ℝ) : ℝ) * Real.sqrt 1.5)
  ratio ≥ 96

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ bits ∈ Set.Icc (8 : ℕ) 24, Rule1 bits

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 96 96 1 (by norm_num))
      (.mul (.num 20 20 1 (by norm_num)) (.div (.log (.mul (.rpow (.num 2 2 1 (by norm_num)) (.var 0)) (.sqrt (.num 1.5 15 10 (by norm_num))))) (.log (.num 10 10 1 (by norm_num)))))

theorem meaning1 (bits : ℕ)
    (h : Checked1.Holds (values [(bits : ℝ)])) : Rule1 bits :=
  ⟨h.2.1.2.1.1.1.2.2, h.2.1.2.1.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.mul (.num 20 20 1 (by norm_num)) (.div (.log (.mul (.rpow (.num 2 2 1 (by norm_num)) (.var 0)) (.sqrt (.num 1.5 15 10 (by norm_num))))) (.log (.num 10 10 1 (by norm_num)))))
      (.num 96 96 1 (by norm_num))

theorem meaningOpposite1 (bits : ℕ)
    (h : CheckedOpposite1.Holds (values [(bits : ℝ)])) : ¬ Rule1 bits :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ bits ∈ Set.Icc (8 : ℕ) 15, ¬ Rule1 bits := by
  intro bits h1
  exact meaningOpposite1 bits <|
    CheckedOpposite1.bySearch 0 (box := [side (8) (15) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat bits whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ bits ∈ Set.Icc (16 : ℕ) 24, Rule1 bits := by
  intro bits h1
  exact meaning1 bits <|
    Checked1.bySearch 0 (box := [side (16) (24) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat bits whole_nil)
      (by decide +kernel)

end Aporia.QuantisationNoise
