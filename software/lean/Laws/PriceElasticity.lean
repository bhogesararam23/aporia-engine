/-
The price elasticity of demand: with a demand of 100 - 2p a higher price brings in more money exactly up to 25

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.PriceElasticity

/-- `marginal_revenue >= 0` -/
def Rule1 (price : ℝ) : Prop :=
  let marginal_revenue : ℝ := 100 - 4 * price
  marginal_revenue ≥ 0

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ price ∈ Set.Icc (0 : ℝ) 50, Rule1 price

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0 0 1 (by norm_num))
      (.sub (.num 100 100 1 (by norm_num)) (.mul (.num 4 4 1 (by norm_num)) (.var 0)))

theorem meaning1 (price : ℝ)
    (h : Checked1.Holds (values [price])) : Rule1 price :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.sub (.num 100 100 1 (by norm_num)) (.mul (.num 4 4 1 (by norm_num)) (.var 0)))
      (.num 0 0 1 (by norm_num))

theorem meaningOpposite1 (price : ℝ)
    (h : CheckedOpposite1.Holds (values [price])) : ¬ Rule1 price :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ price ∈ Set.Icc (0 : ℝ) 25, Rule1 price := by
  intro price h1
  exact meaning1 price <|
    Checked1.bySearch 0 (box := [side (0) (25) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ price ∈ Set.Icc (25.001 : ℝ) 50, ¬ Rule1 price := by
  intro price h1
  exact meaningOpposite1 price <|
    CheckedOpposite1.bySearch 0 (box := [side (25001) (50000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem exactly1 : ∀ price ∈ Set.Icc (0 : ℝ) 50, (Rule1 price ↔ price ≤ 25) := by
  intro price ⟨mem_lo1, mem_hi1⟩
  simp only [Rule1, abs_le, abs_lt, gt_iff_lt, ge_iff_le]
  try norm_num only at *
  constructor <;> intro told <;> (try casesm* _ ∧ _) <;> (repeat' apply And.intro) <;> first | linarith | norm_num

end Aporia.PriceElasticity
