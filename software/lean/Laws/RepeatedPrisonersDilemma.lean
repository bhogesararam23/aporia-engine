/-
Cooperation in the repeated prisoner's dilemma: the threat to stop cooperating works exactly when the future counts for at least (T - R)/(T - P)

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RepeatedPrisonersDilemma

/-- `cooperate >= betray` -/
def Rule1 (discount : ℝ) : Prop :=
  1 - discount ≠ 0 ∧
  let cooperate : ℝ := 3 / (1 - discount)
  1 - discount ≠ 0 ∧
  let betray : ℝ := 5 + discount * 1 / (1 - discount)
  cooperate ≥ betray

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ discount ∈ Set.Icc (0 : ℝ) 0.99, Rule1 discount

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.add (.num 5 5 1 (by norm_num)) (.div (.mul (.var 0) (.num 1 1 1 (by norm_num))) (.sub (.num 1 1 1 (by norm_num)) (.var 0))))
      (.div (.num 3 3 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))

theorem meaning1 (discount : ℝ)
    (h : Checked1.Holds (values [discount])) : Rule1 discount :=
  ⟨h.2.1.2.2, h.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.num 3 3 1 (by norm_num)) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))
      (.add (.num 5 5 1 (by norm_num)) (.div (.mul (.var 0) (.num 1 1 1 (by norm_num))) (.sub (.num 1 1 1 (by norm_num)) (.var 0))))

theorem meaningOpposite1 (discount : ℝ)
    (h : CheckedOpposite1.Holds (values [discount])) : ¬ Rule1 discount :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ discount ∈ Set.Icc (0 : ℝ) 0.49999, ¬ Rule1 discount := by
  intro discount h1
  exact meaningOpposite1 discount <|
    CheckedOpposite1.bySearch 1 (box := [side (000000) (49999) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ discount ∈ Set.Icc (0.5 : ℝ) 0.99, Rule1 discount := by
  intro discount h1
  exact meaning1 discount <|
    Checked1.bySearch 5 (box := [side (50) (99) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.RepeatedPrisonersDilemma
