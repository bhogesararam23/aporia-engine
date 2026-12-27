/-
The Beer–Lambert law: a dye of 5000 m²/mol in 1 cm lets at least 10% of the light through up to 0.02 mol/m³

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BeerLambert

/-- `transmitted >= 0.1` -/
def Rule1 (concentration : ℝ) : Prop :=
  let absorption : ℝ := 5000
  let path : ℝ := 0.01
  0 < (10 : ℝ) ∧
  let transmitted : ℝ := (10 : ℝ) ^ (-absorption * concentration * path : ℝ)
  transmitted ≥ 0.1

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ concentration ∈ Set.Icc (0 : ℝ) 0.1, Rule1 concentration

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 0.1 1 10 (by norm_num))
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.mul (.neg (.num 5000 5000 1 (by norm_num))) (.var 0)) (.num 0.01 1 100 (by norm_num))))

theorem meaning1 (concentration : ℝ)
    (h : Checked1.Holds (values [concentration])) : Rule1 concentration :=
  ⟨h.2.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.rpow (.num 10 10 1 (by norm_num)) (.mul (.mul (.neg (.num 5000 5000 1 (by norm_num))) (.var 0)) (.num 0.01 1 100 (by norm_num))))
      (.num 0.1 1 10 (by norm_num))

theorem meaningOpposite1 (concentration : ℝ)
    (h : CheckedOpposite1.Holds (values [concentration])) : ¬ Rule1 concentration :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ concentration ∈ Set.Icc (0 : ℝ) 0.01999, Rule1 concentration := by
  intro concentration h1
  exact meaning1 concentration <|
    Checked1.bySearch 0 (box := [side (000000) (1999) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ concentration ∈ Set.Icc (0.02001 : ℝ) 0.1, ¬ Rule1 concentration := by
  intro concentration h1
  exact meaningOpposite1 concentration <|
    CheckedOpposite1.bySearch 0 (box := [side (2001) (10000) 100000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.BeerLambert
