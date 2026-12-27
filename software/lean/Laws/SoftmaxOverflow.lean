/-
The overflow of the softmax function: e^x/(e^x + 1) is a number for every x; in binary64 the plain formula fails from 709.8 on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.SoftmaxOverflow

/-- `finite(share)` -/
def Rule1 (logit : ℝ) : Prop :=
  let largest : ℝ := Real.exp logit
  largest + 1 ≠ 0 ∧
  let share : ℝ := largest / (largest + 1)
  True

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ logit ∈ Set.Icc (0 : ℝ) 1000, Rule1 logit

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.finite
      (.div (.exp (.var 0)) (.add (.exp (.var 0)) (.num 1 1 1 (by norm_num))))

theorem meaning1 (logit : ℝ)
    (h : Checked1.Holds (values [logit])) : Rule1 logit :=
  ⟨h.2.2, trivial⟩

theorem claim1 : ∀ logit ∈ Set.Icc (0 : ℝ) 1000, Rule1 logit := by
  intro logit h1
  exact meaning1 logit <|
    Checked1.bySearch 0 (box := [side (0) (1000) 1])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.SoftmaxOverflow
