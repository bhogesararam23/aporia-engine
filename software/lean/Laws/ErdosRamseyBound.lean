/-
Erdős's lower bound of a Ramsey number: chance alone colours the edges between 100 people so that no 10 of them all know, or all do not know, each other, and says nothing for 101

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.ErdosRamseyBound

/-- `expected < 1` -/
def Rule1 (people : ℕ) : Prop :=
  (0 + 1 : ℝ) ≠ 0 ∧
  (1 + 1 : ℝ) ≠ 0 ∧
  (2 + 1 : ℝ) ≠ 0 ∧
  (3 + 1 : ℝ) ≠ 0 ∧
  (4 + 1 : ℝ) ≠ 0 ∧
  (5 + 1 : ℝ) ≠ 0 ∧
  (6 + 1 : ℝ) ≠ 0 ∧
  (7 + 1 : ℝ) ≠ 0 ∧
  (8 + 1 : ℝ) ≠ 0 ∧
  (9 + 1 : ℝ) ≠ 0 ∧
  let groups : ℝ := ((people : ℝ) - 0) / (0 + 1) * (((people : ℝ) - 1) / (1 + 1)) * (((people : ℝ) - 2) / (2 + 1)) * (((people : ℝ) - 3) / (3 + 1)) * (((people : ℝ) - 4) / (4 + 1)) * (((people : ℝ) - 5) / (5 + 1)) * (((people : ℝ) - 6) / (6 + 1)) * (((people : ℝ) - 7) / (7 + 1)) * (((people : ℝ) - 8) / (8 + 1)) * (((people : ℝ) - 9) / (9 + 1))
  (2 ^ 44 : ℝ) ≠ 0 ∧
  let expected : ℝ := groups * (1 / 2 ^ 44)
  expected < 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ people ∈ Set.Icc (10 : ℕ) 200, Rule1 people

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.div (.sub (.var 0) (.num 0 0 1 (by norm_num))) (.add (.num 0 0 1 (by norm_num)) (.num 1 1 1 (by norm_num)))) (.div (.sub (.var 0) (.num 1 1 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 2 2 1 (by norm_num))) (.add (.num 2 2 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 3 3 1 (by norm_num))) (.add (.num 3 3 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 4 4 1 (by norm_num))) (.add (.num 4 4 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 5 5 1 (by norm_num))) (.add (.num 5 5 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 6 6 1 (by norm_num))) (.add (.num 6 6 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 7 7 1 (by norm_num))) (.add (.num 7 7 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 8 8 1 (by norm_num))) (.add (.num 8 8 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 9 9 1 (by norm_num))) (.add (.num 9 9 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.num 1 1 1 (by norm_num)) (.pow (.num 2 2 1 (by norm_num)) 44)))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (people : ℕ)
    (h : Checked1.Holds (values [(people : ℝ)])) : Rule1 people :=
  ⟨h.1.1.1.1.1.1.1.1.1.1.1.2.2, h.1.1.1.1.1.1.1.1.1.1.2.2.2, h.1.1.1.1.1.1.1.1.1.2.2.2, h.1.1.1.1.1.1.1.1.2.2.2, h.1.1.1.1.1.1.1.2.2.2, h.1.1.1.1.1.1.2.2.2, h.1.1.1.1.1.2.2.2, h.1.1.1.1.2.2.2, h.1.1.1.2.2.2, h.1.1.2.2.2, h.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.le
      (.num 1 1 1 (by norm_num))
      (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.mul (.div (.sub (.var 0) (.num 0 0 1 (by norm_num))) (.add (.num 0 0 1 (by norm_num)) (.num 1 1 1 (by norm_num)))) (.div (.sub (.var 0) (.num 1 1 1 (by norm_num))) (.add (.num 1 1 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 2 2 1 (by norm_num))) (.add (.num 2 2 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 3 3 1 (by norm_num))) (.add (.num 3 3 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 4 4 1 (by norm_num))) (.add (.num 4 4 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 5 5 1 (by norm_num))) (.add (.num 5 5 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 6 6 1 (by norm_num))) (.add (.num 6 6 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 7 7 1 (by norm_num))) (.add (.num 7 7 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 8 8 1 (by norm_num))) (.add (.num 8 8 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.sub (.var 0) (.num 9 9 1 (by norm_num))) (.add (.num 9 9 1 (by norm_num)) (.num 1 1 1 (by norm_num))))) (.div (.num 1 1 1 (by norm_num)) (.pow (.num 2 2 1 (by norm_num)) 44)))

theorem meaningOpposite1 (people : ℕ)
    (h : CheckedOpposite1.Holds (values [(people : ℝ)])) : ¬ Rule1 people :=
  fun told => absurd told.2.2.2.2.2.2.2.2.2.2.2 (not_lt.2 h.2.2)

theorem holds1_1 : ∀ people ∈ Set.Icc (10 : ℕ) 100, Rule1 people := by
  intro people h1
  exact meaning1 people <|
    Checked1.bySearch 0 (box := [side (10) (100) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat people whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ people ∈ Set.Icc (101 : ℕ) 200, ¬ Rule1 people := by
  intro people h1
  exact meaningOpposite1 people <|
    CheckedOpposite1.bySearch 0 (box := [side (101) (200) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (Nat.cast_le.2 h1.1)) (le_trans (Nat.cast_le.2 h1.2) (by norm_num))) inside_nil)
      (whole_nat people whole_nil)
      (by decide +kernel)

end Aporia.ErdosRamseyBound
