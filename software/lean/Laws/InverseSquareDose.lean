/-
The inverse-square law of radiation dose: at 1 mSv per hour in 1 m, a limit of 20 µSv per hour is kept from 7.07 m on

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.InverseSquareDose

/-- `rate <= limit` -/
def Rule1 (distance : ℝ) : Prop :=
  let rate_at_one_metre : ℝ := 0.001
  let one : ℝ := 1
  let limit : ℝ := 0.00002
  distance ≠ 0 ∧
  let rate : ℝ := rate_at_one_metre * (one / distance) ^ 2
  rate ≤ limit

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ distance ∈ Set.Icc (1 : ℝ) 10, Rule1 distance

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 0.001 1 1000 (by norm_num)) (.pow (.div (.num 1 1 1 (by norm_num)) (.var 0)) 2))
      (.num 0.00002 2 100000 (by norm_num))

theorem meaning1 (distance : ℝ)
    (h : Checked1.Holds (values [distance])) : Rule1 distance :=
  ⟨h.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.00002 2 100000 (by norm_num))
      (.mul (.num 0.001 1 1000 (by norm_num)) (.pow (.div (.num 1 1 1 (by norm_num)) (.var 0)) 2))

theorem meaningOpposite1 (distance : ℝ)
    (h : CheckedOpposite1.Holds (values [distance])) : ¬ Rule1 distance :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ distance ∈ Set.Icc (1 : ℝ) 7.071, ¬ Rule1 distance := by
  intro distance h1
  exact meaningOpposite1 distance <|
    CheckedOpposite1.bySearch 0 (box := [side (1000) (7071) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ distance ∈ Set.Icc (7.0711 : ℝ) 10, Rule1 distance := by
  intro distance h1
  exact meaning1 distance <|
    Checked1.bySearch 0 (box := [side (70711) (100000) 10000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.InverseSquareDose
