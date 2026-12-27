/-
The Gutenberg–Richter law: at most one earthquake a year is stronger than magnitude 8

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.GutenbergRichter

/-- `yearly <= 1` -/
def Rule1 (magnitude : ℝ) : Prop :=
  0 < (10 : ℝ) ∧
  let yearly : ℝ := (10 : ℝ) ^ (8 - magnitude : ℝ)
  yearly ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ magnitude ∈ Set.Icc (4 : ℝ) 10, Rule1 magnitude

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.rpow (.num 10 10 1 (by norm_num)) (.sub (.num 8 8 1 (by norm_num)) (.var 0)))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (magnitude : ℝ)
    (h : Checked1.Holds (values [magnitude])) : Rule1 magnitude :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1 1 1 (by norm_num))
      (.rpow (.num 10 10 1 (by norm_num)) (.sub (.num 8 8 1 (by norm_num)) (.var 0)))

theorem meaningOpposite1 (magnitude : ℝ)
    (h : CheckedOpposite1.Holds (values [magnitude])) : ¬ Rule1 magnitude :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ magnitude ∈ Set.Icc (4 : ℝ) 7.9999, ¬ Rule1 magnitude := by
  intro magnitude h1
  exact meaningOpposite1 magnitude <|
    CheckedOpposite1.bySearch 0 (box := [side (40000) (79999) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ magnitude ∈ Set.Icc (8.0001 : ℝ) 10, Rule1 magnitude := by
  intro magnitude h1
  exact meaning1 magnitude <|
    Checked1.bySearch 0 (box := [side (80001) (100000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.GutenbergRichter
