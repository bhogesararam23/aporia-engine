/-
Snell's law and total reflection: light in glass (n = 1.5) leaves into air only up to 41.8° from the vertical

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TotalInternalReflection

/-- `sine_outside <= 1` -/
def Rule1 (angle : ℝ) : Prop :=
  let sine_outside : ℝ := 1.5 * Real.sin angle
  sine_outside ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ angle ∈ Set.Icc (0 : ℝ) 1.57, Rule1 angle

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 1.5 15 10 (by norm_num)) (.sin (.var 0)))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (angle : ℝ)
    (h : Checked1.Holds (values [angle])) : Rule1 angle :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1 1 1 (by norm_num))
      (.mul (.num 1.5 15 10 (by norm_num)) (.sin (.var 0)))

theorem meaningOpposite1 (angle : ℝ)
    (h : CheckedOpposite1.Holds (values [angle])) : ¬ Rule1 angle :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ angle ∈ Set.Icc (0 : ℝ) 0.7297, Rule1 angle := by
  intro angle h1
  exact meaning1 angle <|
    Checked1.bySearch 0 (box := [side (00000) (7297) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ angle ∈ Set.Icc (0.7298 : ℝ) 1.57, ¬ Rule1 angle := by
  intro angle h1
  exact meaningOpposite1 angle <|
    CheckedOpposite1.bySearch 1 (box := [side (7298) (15700) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.TotalInternalReflection
