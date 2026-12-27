/-
Bernoulli's equation and cavitation: water at 20 °C that flows at 2 m/s and atmospheric pressure boils in a throat where it reaches 14.2 m/s

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.BernoulliCavitation

/-- `throat_pressure >= vapour_pressure` -/
def Rule1 (throat_speed : ℝ) : Prop :=
  let density : ℝ := 998.2
  let pressure : ℝ := 101325
  let vapour_pressure : ℝ := 2339
  let speed : ℝ := 2
  let throat_pressure : ℝ := pressure + 0.5 * density * (speed ^ 2 - throat_speed ^ 2)
  throat_pressure ≥ vapour_pressure

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ throat_speed ∈ Set.Icc (2 : ℝ) 30, Rule1 throat_speed

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.num 2339 2339 1 (by norm_num))
      (.add (.num 101325 101325 1 (by norm_num)) (.mul (.mul (.num 0.5 5 10 (by norm_num)) (.num 998.2 9982 10 (by norm_num))) (.sub (.pow (.num 2 2 1 (by norm_num)) 2) (.pow (.var 0) 2))))

theorem meaning1 (throat_speed : ℝ)
    (h : Checked1.Holds (values [throat_speed])) : Rule1 throat_speed :=
  h.2.2

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.add (.num 101325 101325 1 (by norm_num)) (.mul (.mul (.num 0.5 5 10 (by norm_num)) (.num 998.2 9982 10 (by norm_num))) (.sub (.pow (.num 2 2 1 (by norm_num)) 2) (.pow (.var 0) 2))))
      (.num 2339 2339 1 (by norm_num))

theorem meaningOpposite1 (throat_speed : ℝ)
    (h : CheckedOpposite1.Holds (values [throat_speed])) : ¬ Rule1 throat_speed :=
  fun told => absurd told (not_le.2 h.2.2)

theorem holds1_1 : ∀ throat_speed ∈ Set.Icc (2 : ℝ) 14.224, Rule1 throat_speed := by
  intro throat_speed h1
  exact meaning1 throat_speed <|
    Checked1.bySearch 0 (box := [side (2000) (14224) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ throat_speed ∈ Set.Icc (14.225 : ℝ) 30, ¬ Rule1 throat_speed := by
  intro throat_speed h1
  exact meaningOpposite1 throat_speed <|
    CheckedOpposite1.bySearch 0 (box := [side (14225) (30000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.BernoulliCavitation
