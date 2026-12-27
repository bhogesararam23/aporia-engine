/-
Compound interest and the rule of 72: 72 divided by the interest rate in percent gives the doubling time to within 4% between 4% and 15% a year

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.RuleOf72

/-- `error <= 0.04` -/
def Rule1 (percentage : ℝ) : Prop :=
  0 < 1 + percentage / 100 ∧
  Real.log (1 + percentage / 100) ≠ 0 ∧
  let years : ℝ := Real.log 2 / Real.log (1 + percentage / 100)
  percentage ≠ 0 ∧
  let rule : ℝ := 72 / percentage
  years ≠ 0 ∧
  let error : ℝ := |rule - years| / years
  error ≤ 0.04

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ percentage ∈ Set.Icc (4 : ℝ) 15, Rule1 percentage

theorem claim1 : ∀ percentage ∈ Set.Icc (4 : ℝ) 15, Rule1 percentage := by
  intro percentage h1
  have h : (Rule.le
      (.div (.abs (.sub (.div (.num 72 72 1 (by norm_num)) (.var 0)) (.div (.log (.num 2 2 1 (by norm_num))) (.log (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 100 100 1 (by norm_num)))))))) (.div (.log (.num 2 2 1 (by norm_num))) (.log (.add (.num 1 1 1 (by norm_num)) (.div (.var 0) (.num 100 100 1 (by norm_num)))))))
      (.num 0.04 4 100 (by norm_num))).Holds (values [percentage]) :=
    Rule.byTree _
    (.cut 0 (1 * 2 ^ 131)
    (.cut 0 (3 * 2 ^ 129)
    (.cut 0 (5 * 2 ^ 128)
    (.cut 0 (9 * 2 ^ 127)
    (.cut 0 (17 * 2 ^ 126)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))
    (.cut 0 (11 * 2 ^ 127)
    (.leaf 11)
    (.leaf 11)))
    (.cut 0 (7 * 2 ^ 128)
    (.cut 0 (13 * 2 ^ 127)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11)))
    (.cut 0 (3 * 2 ^ 130)
    (.cut 0 (5 * 2 ^ 129)
    (.cut 0 (9 * 2 ^ 128)
    (.leaf 11)
    (.leaf 11))
    (.cut 0 (11 * 2 ^ 128)
    (.leaf 11)
    (.leaf 11)))
    (.cut 0 (7 * 2 ^ 129)
    (.cut 0 (13 * 2 ^ 128)
    (.leaf 11)
    (.leaf 11))
    (.leaf 11))))
    (box := [side (4) (15) 1])
    (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
    (whole_real whole_nil)
    (by decide +kernel)
  exact ⟨h.1.1.2.2.1.2, h.1.1.2.2.2, h.1.1.1.2.2, h.1.2.2, h.2.2⟩

end Aporia.RuleOf72
