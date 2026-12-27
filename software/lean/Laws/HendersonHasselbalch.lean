/-
The Henderson–Hasselbalch equation: an acetate buffer (pKa 4.76) stays between pH 3.76 and 5.76 while the ratio lies between 1/10 and 10

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.HendersonHasselbalch

/-- `abs(ph-4.76) <= 1` -/
def Rule1 (ratio : ℝ) : Prop :=
  0 < ratio ∧
  let ph : ℝ := 4.76 + Real.logb 10 ratio
  |ph - 4.76| ≤ 1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ ratio ∈ Set.Icc (0.01 : ℝ) 20, Rule1 ratio

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.abs (.sub (.add (.num 4.76 476 100 (by norm_num)) (.div (.log (.var 0)) (.log (.num 10 10 1 (by norm_num))))) (.num 4.76 476 100 (by norm_num))))
      (.num 1 1 1 (by norm_num))

theorem meaning1 (ratio : ℝ)
    (h : Checked1.Holds (values [ratio])) : Rule1 ratio :=
  ⟨h.1.1.2.1.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 1 1 1 (by norm_num))
      (.abs (.sub (.add (.num 4.76 476 100 (by norm_num)) (.div (.log (.var 0)) (.log (.num 10 10 1 (by norm_num))))) (.num 4.76 476 100 (by norm_num))))

theorem meaningOpposite1 (ratio : ℝ)
    (h : CheckedOpposite1.Holds (values [ratio])) : ¬ Rule1 ratio :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ ratio ∈ Set.Icc (0.01 : ℝ) 0.099, ¬ Rule1 ratio := by
  intro ratio h1
  exact meaningOpposite1 ratio <|
    CheckedOpposite1.bySearch 0 (box := [side (10) (99) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ ratio ∈ Set.Icc (0.102 : ℝ) 9.999, Rule1 ratio := by
  intro ratio h1
  exact meaning1 ratio <|
    Checked1.bySearch 0 (box := [side (102) (9999) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_3 : ∀ ratio ∈ Set.Icc (10.001 : ℝ) 20, ¬ Rule1 ratio := by
  intro ratio h1
  exact meaningOpposite1 ratio <|
    CheckedOpposite1.bySearch 0 (box := [side (10001) (20000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.HendersonHasselbalch
