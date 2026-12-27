/-
The Magnus formula and the dew point: air of 20 °C that is half full of vapour gives dew on anything colder than 9.3 °C

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.MagnusDewPoint

/-- `room <= vapour` -/
def Rule1 (temperature : ℝ) : Prop :=
  (243.12 + 20 : ℝ) ≠ 0 ∧
  let vapour : ℝ := 611.2 * Real.exp (17.62 * 20 / (243.12 + 20)) / 2
  243.12 + temperature ≠ 0 ∧
  let room : ℝ := 611.2 * Real.exp (17.62 * temperature / (243.12 + temperature))
  room ≤ vapour

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ temperature ∈ Set.Icc (0 : ℝ) 20, Rule1 temperature

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.mul (.num 611.2 6112 10 (by norm_num)) (.exp (.div (.mul (.num 17.62 1762 100 (by norm_num)) (.var 0)) (.add (.num 243.12 24312 100 (by norm_num)) (.var 0)))))
      (.div (.mul (.num 611.2 6112 10 (by norm_num)) (.exp (.div (.mul (.num 17.62 1762 100 (by norm_num)) (.num 20 20 1 (by norm_num))) (.add (.num 243.12 24312 100 (by norm_num)) (.num 20 20 1 (by norm_num)))))) (.num 2 2 1 (by norm_num)))

theorem meaning1 (temperature : ℝ)
    (h : Checked1.Holds (values [temperature])) : Rule1 temperature :=
  ⟨h.2.1.1.2.2.2, h.1.2.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.div (.mul (.num 611.2 6112 10 (by norm_num)) (.exp (.div (.mul (.num 17.62 1762 100 (by norm_num)) (.num 20 20 1 (by norm_num))) (.add (.num 243.12 24312 100 (by norm_num)) (.num 20 20 1 (by norm_num)))))) (.num 2 2 1 (by norm_num)))
      (.mul (.num 611.2 6112 10 (by norm_num)) (.exp (.div (.mul (.num 17.62 1762 100 (by norm_num)) (.var 0)) (.add (.num 243.12 24312 100 (by norm_num)) (.var 0)))))

theorem meaningOpposite1 (temperature : ℝ)
    (h : CheckedOpposite1.Holds (values [temperature])) : ¬ Rule1 temperature :=
  fun told => absurd told.2.2 (not_le.2 h.2.2)

theorem holds1_1 : ∀ temperature ∈ Set.Icc (0 : ℝ) 9.255, Rule1 temperature := by
  intro temperature h1
  exact meaning1 temperature <|
    Checked1.bySearch 0 (box := [side (0000) (9255) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem broken1_2 : ∀ temperature ∈ Set.Icc (9.256 : ℝ) 20, ¬ Rule1 temperature := by
  intro temperature h1
  exact meaningOpposite1 temperature <|
    CheckedOpposite1.bySearch 0 (box := [side (9256) (20000) 1000])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.MagnusDewPoint
