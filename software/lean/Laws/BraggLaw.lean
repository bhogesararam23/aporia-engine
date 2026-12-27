/-
Bragg's law: copper's X-rays of 0.154 nm are reflected by layers only when these lie at least 0.077 nm apart

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BraggLaw

/-- `sine <= 1` -/
def Rule1 (spacing : ℝ) : Prop :=
  2 * spacing ≠ 0 ∧
  let sine : ℝ := 0.154 / (2 * spacing)
  sine ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ spacing ∈ Set.Icc (0.05 : ℝ) 0.3, Rule1 spacing

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.num 0.154 154 1000 (by norm_num)) (.mul (.num 2 2 1 (by norm_num)) (.var 0)))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (spacing : ℝ)
    (h : Checked1.Holds (values [spacing])) : Rule1 spacing :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1 1 1 (by norm_num))
      (.div (.num 0.154 154 1000 (by norm_num)) (.mul (.num 2 2 1 (by norm_num)) (.var 0)))

theorem meaningOpposite1 (spacing : ℝ)
    (h : CheckedOpposite1.Holds (values [spacing])) : ¬ Rule1 spacing :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ spacing ∈ Set.Icc (0.05 : ℝ) 0.07699, ¬ Rule1 spacing := by
  intro spacing h1
  exact meaningOpposite1 spacing <|
    CheckedOpposite1.bySearch 0 (box := [side (5000) (7699) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ spacing ∈ Set.Icc (0.07701 : ℝ) 0.3, Rule1 spacing := by
  intro spacing h1
  exact meaning1 spacing <|
    Checked1.bySearch 0 (box := [side (7701) (30000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.BraggLaw
