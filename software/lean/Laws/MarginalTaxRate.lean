/-
The marginal tax rate: with rates of 0, 20 and 40% on the parts of an income a raise never leaves less than before

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MarginalTaxRate

/-- `after > before` -/
def Rule1 (income : ℝ) (raise : ℝ) : Prop :=
  let before : ℝ := income - (if income ≤ 10000 then 0 else if income ≤ 50000 then 0.2 * (income - 10000) else 8000 + 0.4 * (income - 50000))
  let after : ℝ := income + raise - (if income + raise ≤ 10000 then 0 else if income + raise ≤ 50000 then 0.2 * (income + raise - 10000) else 8000 + 0.4 * (income + raise - 50000))
  after > before

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ income ∈ Set.Icc (0 : ℝ) 100000, ∀ raise ∈ Set.Icc (1000 : ℝ) 20000, Rule1 income raise

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.lt
      (.sub (.var 0) (.ifle (.var 0) (.num 10000 10000 1 (by norm_num)) (.num 0 0 1 (by norm_num)) (.ifle (.var 0) (.num 50000 50000 1 (by norm_num)) (.mul (.num 0.2 2 10 (by norm_num)) (.sub (.var 0) (.num 10000 10000 1 (by norm_num)))) (.add (.num 8000 8000 1 (by norm_num)) (.mul (.num 0.4 4 10 (by norm_num)) (.sub (.var 0) (.num 50000 50000 1 (by norm_num))))))))
      (.sub (.add (.var 0) (.var 1)) (.ifle (.add (.var 0) (.var 1)) (.num 10000 10000 1 (by norm_num)) (.num 0 0 1 (by norm_num)) (.ifle (.add (.var 0) (.var 1)) (.num 50000 50000 1 (by norm_num)) (.mul (.num 0.2 2 10 (by norm_num)) (.sub (.add (.var 0) (.var 1)) (.num 10000 10000 1 (by norm_num)))) (.add (.num 8000 8000 1 (by norm_num)) (.mul (.num 0.4 4 10 (by norm_num)) (.sub (.add (.var 0) (.var 1)) (.num 50000 50000 1 (by norm_num))))))))

theorem meaning1 (income : ℝ) (raise : ℝ)
    (h : Checked1.Holds (values [income, raise])) : Rule1 income raise :=
  h.2.2

theorem claim1 : ∀ income ∈ Set.Icc (0 : ℝ) 100000, ∀ raise ∈ Set.Icc (1000 : ℝ) 20000, Rule1 income raise := by
  intro income h1 raise h2
  exact meaning1 income raise <|
    Checked1.bySearch 15 (box := [side (0) (100000) 1, side (1000) (20000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h2.1)) (le_trans (h2.2) (by norm_num))) inside_nil))
      (whole_real (whole_real whole_nil))
      (by decide +kernel)

end Aporia.MarginalTaxRate
