/-
Tsiolkovsky's rocket equation: one stage that burns hydrogen reaches an orbit only when it starts 8.5 times as heavy as it arrives

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.TsiolkovskyRocket

/-- `gained >= 9.4 km/s` -/
def Rule1 (ratio : ℝ) : Prop :=
  0 < ratio ∧
  let gained : ℝ := 4.4 * Real.log ratio
  gained ≥ 9.4

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ ratio ∈ Set.Icc (2 : ℝ) 20, Rule1 ratio

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 9.4 94 10 (by norm_num))
      (.mul (.num 4.4 44 10 (by norm_num)) (.log (.var 0)))

theorem meaning1 (ratio : ℝ)
    (h : Checked1.Holds (values [ratio])) : Rule1 ratio :=
  ⟨h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.mul (.num 4.4 44 10 (by norm_num)) (.log (.var 0)))
      (.num 9.4 94 10 (by norm_num))

theorem meaningOpposite1 (ratio : ℝ)
    (h : CheckedOpposite1.Holds (values [ratio])) : ¬ Rule1 ratio :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ ratio ∈ Set.Icc (2 : ℝ) 8.468, ¬ Rule1 ratio := by
  intro ratio h1
  exact meaningOpposite1 ratio <|
    CheckedOpposite1.bySearch 0 (box := [side (2000) (8468) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ ratio ∈ Set.Icc (8.469 : ℝ) 20, Rule1 ratio := by
  intro ratio h1
  exact meaning1 ratio <|
    Checked1.bySearch 0 (box := [side (8469) (20000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.TsiolkovskyRocket
