/-
Arrhenius's greenhouse law: carbon dioxide alone adds at most 2.5 W/m² up to 444 parts per million

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.CarbonDioxideForcing

/-- `forcing <= 2.5 W/m^2` -/
def Rule1 (parts : ℝ) : Prop :=
  0 < parts / 278 ∧
  let forcing : ℝ := 5.35 * Real.log (parts / 278)
  forcing ≤ 2.5

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ parts ∈ Set.Icc (278 : ℝ) 560, Rule1 parts

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 5.35 535 100 (by norm_num)) (.log (.div (.var 0) (.num 278 278 1 (by norm_num)))))
      (.num 2.5 25 10 (by norm_num))

theorem meaning1 (parts : ℝ)
    (h : Checked1.Holds (values [parts])) : Rule1 parts :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 2.5 25 10 (by norm_num))
      (.mul (.num 5.35 535 100 (by norm_num)) (.log (.div (.var 0) (.num 278 278 1 (by norm_num)))))

theorem meaningOpposite1 (parts : ℝ)
    (h : CheckedOpposite1.Holds (values [parts])) : ¬ Rule1 parts :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ parts ∈ Set.Icc (278 : ℝ) 443.59, Rule1 parts := by
  intro parts h1
  exact meaning1 parts <|
    Checked1.bySearch 0 (box := [side (27800) (44359) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ parts ∈ Set.Icc (443.6 : ℝ) 560, ¬ Rule1 parts := by
  intro parts h1
  exact meaningOpposite1 parts <|
    CheckedOpposite1.bySearch 0 (box := [side (4436) (5600) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.CarbonDioxideForcing
