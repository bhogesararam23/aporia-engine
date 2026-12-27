/-
Kelly's criterion: who wins 60% of even bets grows poorer all the same when more than 39% is staked each time

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.KellyCriterion

/-- `growth >= 0` -/
def Rule1 (staked : ℝ) : Prop :=
  0 < 1 + staked ∧
  0 < 1 - staked ∧
  let growth : ℝ := 0.6 * Real.log (1 + staked) + 0.4 * Real.log (1 - staked)
  growth ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ staked ∈ Set.Icc (0.01 : ℝ) 0.9, Rule1 staked

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0 0 1 (by norm_num))
      (.add (.mul (.num 0.6 6 10 (by norm_num)) (.log (.add (.num 1 1 1 (by norm_num)) (.var 0)))) (.mul (.num 0.4 4 10 (by norm_num)) (.log (.sub (.num 1 1 1 (by norm_num)) (.var 0)))))

theorem meaning1 (staked : ℝ)
    (h : Checked1.Holds (values [staked])) : Rule1 staked :=
  ⟨h.2.1.1.2.2, h.2.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.add (.mul (.num 0.6 6 10 (by norm_num)) (.log (.add (.num 1 1 1 (by norm_num)) (.var 0)))) (.mul (.num 0.4 4 10 (by norm_num)) (.log (.sub (.num 1 1 1 (by norm_num)) (.var 0)))))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (staked : ℝ)
    (h : CheckedOpposite1.Holds (values [staked])) : ¬ Rule1 staked :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ staked ∈ Set.Icc (0.01 : ℝ) 0.38939, Rule1 staked := by
  intro staked h1
  exact meaning1 staked <|
    Checked1.bySearch 4 (box := [side (1000) (38939) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ staked ∈ Set.Icc (0.3894 : ℝ) 0.9, ¬ Rule1 staked := by
  intro staked h1
  exact meaningOpposite1 staked <|
    CheckedOpposite1.bySearch 0 (box := [side (3894) (9000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.KellyCriterion
