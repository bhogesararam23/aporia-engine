/-
The Nernst equation: a copper–zinc cell gives at least 1.08 V while the zinc is at most 4.74 times as concentrated as the copper

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.NernstEquation

/-- `voltage >= needed` -/
def Rule1 (decades : ℝ) : Prop :=
  let temperature : ℝ := 298.15
  let standard : ℝ := 1.1
  0 < (10 : ℝ) ∧
  let ratio : ℝ := (10 : ℝ) ^ (decades : ℝ)
  (2 * 96485.33212331001 : ℝ) ≠ 0 ∧
  0 < ratio ∧
  let voltage : ℝ := standard - 8.31446261815324 * temperature / (2 * 96485.33212331001) * Real.log ratio
  let needed : ℝ := 1.08
  voltage ≥ needed

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ decades ∈ Set.Icc (-3 : ℝ) 3, Rule1 decades

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 1.08 108 100 (by norm_num))
      (.sub (.num 1.1 11 10 (by norm_num)) (.mul (.div (.mul (.num 8.31446261815324 831446261815324 100000000000000 (by norm_num)) (.num 298.15 29815 100 (by norm_num))) (.mul (.num 2 2 1 (by norm_num)) (.num 96485.33212331001 9648533212331001 100000000000 (by norm_num)))) (.log (.rpow (.num 10 10 1 (by norm_num)) (.var 0)))))

theorem meaning1 (decades : ℝ)
    (h : Checked1.Holds (values [decades])) : Rule1 decades :=
  ⟨h.2.1.2.2.1.2.2, h.2.1.2.1.2.2, h.2.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.num 1.1 11 10 (by norm_num)) (.mul (.div (.mul (.num 8.31446261815324 831446261815324 100000000000000 (by norm_num)) (.num 298.15 29815 100 (by norm_num))) (.mul (.num 2 2 1 (by norm_num)) (.num 96485.33212331001 9648533212331001 100000000000 (by norm_num)))) (.log (.rpow (.num 10 10 1 (by norm_num)) (.var 0)))))
      (.num 1.08 108 100 (by norm_num))

theorem meaningOpposite1 (decades : ℝ)
    (h : CheckedOpposite1.Holds (values [decades])) : ¬ Rule1 decades :=
  fun told => absurd told.2.2.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ decades ∈ Set.Icc ((-3) : ℝ) 0.6761, Rule1 decades := by
  intro decades h1
  exact meaning1 decades <|
    Checked1.bySearch 0 (box := [side (-30000) (6761) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ decades ∈ Set.Icc (0.6762 : ℝ) 3, ¬ Rule1 decades := by
  intro decades h1
  exact meaningOpposite1 decades <|
    CheckedOpposite1.bySearch 0 (box := [side (6762) (30000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.NernstEquation
