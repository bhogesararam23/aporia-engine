/-
The Hardy–Weinberg law: never more than half of a population carries two different versions of a gene

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HardyWeinberg

/-- `mixed <= 0.5` -/
def Rule1 (p : ℝ) : Prop :=
  let mixed : ℝ := 2 * p * (1 - p)
  mixed ≤ 0.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ p ∈ Set.Icc (0 : ℝ) 1, Rule1 p

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.mul (.num 2 2 1 (by norm_num)) (.var 0)) (.sub (.num 1 1 1 (by norm_num)) (.var 0)))
      (.num 0.5 5 10 (by norm_num))

theorem meaning1 (p : ℝ)
    (h : Checked1.Holds (values [p])) : Rule1 p :=
  h.2.2

theorem claim1 : ∀ p ∈ Set.Icc (0 : ℝ) 1, Rule1 p := by
  intro p h1
  exact meaning1 p <|
    Checked1.bySearch 1 (box := [side (0) (1) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.HardyWeinberg
