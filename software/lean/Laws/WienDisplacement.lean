/-
Wien's displacement law: a star below 3864 K shines brightest in light that no eye sees

Written by `aporia prove --lean`. `Rule1` is what the model's text says, line by line. A rule that needs a quotient by
0, the root of a negative number or the like does not hold.
-/
import Aporia

namespace Aporia.WienDisplacement

/-- `brightest <= 750 nm` -/
def Rule1 (temperature : ℝ) : Prop :=
  temperature ≠ 0 ∧
  let brightest : ℝ := 0.002897771955 / temperature
  brightest ≤ 0.00000075

/-- The statement that it holds for every input of the model. -/
def Claim1 : Prop :=
  ∀ temperature ∈ Set.Icc (2000 : ℝ) 10000, Rule1 temperature

/-- The rule, for the checker. -/
noncomputable abbrev Checked1 : Rule := Rule.le
      (.div (.num 0.002897771955 2897771955 1000000000000 (by norm_num)) (.var 0))
      (.num 0.00000075 75 100000000 (by norm_num))

theorem meaning1 (temperature : ℝ)
    (h : Checked1.Holds (values [temperature])) : Rule1 temperature :=
  ⟨h.1.2.2, h.2.2⟩

/-- The opposite of the rule, for the checker. -/
noncomputable abbrev CheckedOpposite1 : Rule := Rule.lt
      (.num 0.00000075 75 100000000 (by norm_num))
      (.div (.num 0.002897771955 2897771955 1000000000000 (by norm_num)) (.var 0))

theorem meaningOpposite1 (temperature : ℝ)
    (h : CheckedOpposite1.Holds (values [temperature])) : ¬ Rule1 temperature :=
  fun told => absurd told.2 (not_le.2 h.2.2)

theorem broken1_1 : ∀ temperature ∈ Set.Icc (2000 : ℝ) 3863.6, ¬ Rule1 temperature := by
  intro temperature h1
  exact meaningOpposite1 temperature <|
    CheckedOpposite1.bySearch 0 (box := [side (20000) (38636) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

theorem holds1_2 : ∀ temperature ∈ Set.Icc (3863.8 : ℝ) 10000, Rule1 temperature := by
  intro temperature h1
  exact meaning1 temperature <|
    Checked1.bySearch 0 (box := [side (38638) (100000) 10])
      (inside_cons (has_side (by norm_num) (le_trans (by norm_num) (h1.1)) (le_trans (h1.2) (by norm_num))) inside_nil)
      (whole_real whole_nil)
      (by decide +kernel)

end Aporia.WienDisplacement
