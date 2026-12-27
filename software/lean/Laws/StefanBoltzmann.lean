/-
The Stefan–Boltzmann law: a black body radiates more than sunlight brings to the Earth (1361 W/m²) exactly above 393.6 K

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.StefanBoltzmann

/-- `radiated >= sunlight` -/
def Rule1 (temperature : ℝ) : Prop :=
  let sunlight : ℝ := 1361
  let radiated : ℝ := 5670374419184429e-23 * temperature ^ 4
  radiated ≥ sunlight

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ temperature ∈ Set.Icc (100 : ℝ) 500, Rule1 temperature

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 1361 1361 1 (by norm_num))
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.var 0) 4))

theorem meaning1 (temperature : ℝ)
    (h : Checked1.Holds (values [temperature])) : Rule1 temperature :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.mul (.num 5670374419184429e-23 5670374419184429 100000000000000000000000 (by norm_num)) (.pow (.var 0) 4))
      (.num 1361 1361 1 (by norm_num))

theorem meaningOpposite1 (temperature : ℝ)
    (h : CheckedOpposite1.Holds (values [temperature])) : ¬ Rule1 temperature :=
  fun told => absurd told (not_le.2 h.2.2)

theorem broken1_1 : ∀ temperature ∈ Set.Icc (100 : ℝ) 393.6, ¬ Rule1 temperature := by
  intro temperature h1
  exact meaningOpposite1 temperature <|
    CheckedOpposite1.bySearch 0 (box := [side (1000) (3936) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ temperature ∈ Set.Icc (393.61 : ℝ) 500, Rule1 temperature := by
  intro temperature h1
  exact meaning1 temperature <|
    Checked1.bySearch 0 (box := [side (39361) (50000) 100])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.StefanBoltzmann
